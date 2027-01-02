//! RFC 0170. Four-way wavelet tree for large inverse sorts.
use super::{Read, Result, Seek, Write, restore};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

// 256 leaves and (256 - 1) / 3 internal nodes. Child indices below
// 256 are byte values. Internal nodes follow in construction order.
const NODES: usize = 85;
// RFC 0311. The dense build stores a checkpoint every 512 digits.
const PAGE_WORDS: usize = if cfg!(dense_index) { 16 } else { 6 };
struct Tree {
    children: [[usize; 4]; NODES],
    sizes: [usize; NODES],
    paths: [Vec<(usize, usize)>; 256],
}

impl Tree {
    fn new(freq: &[usize; 256]) -> Self {
        let mut heap = BinaryHeap::new();
        for (c, &n) in freq.iter().enumerate() {
            heap.push(Reverse((n, c)));
        }
        let mut sizes = [0; NODES];
        let mut children = [[0; 4]; NODES];
        let mut parent = [(0, 0); 256 + NODES];
        for i in 0..NODES {
            for digit in 0..4 {
                // The heap always contains 256 - 3*i entries before this group.
                let Reverse((weight, child)) = heap.pop().expect("fixed four-way tree");
                children[i][digit] = child;
                parent[child] = (i, digit);
                sizes[i] += weight;
            }
            heap.push(Reverse((sizes[i], 256 + i)));
        }
        let paths = std::array::from_fn(|mut c| {
            let mut path = Vec::new();
            while c != 256 + NODES - 1 {
                let (node, digit) = parent[c];
                path.push((node, digit));
                c = 256 + node;
            }
            path
        });
        Self {
            children,
            sizes,
            paths,
        }
    }
    fn bytes<const W: usize>(&self) -> usize {
        self.sizes
            .iter()
            .map(|n| n.div_ceil(W * 32) * std::mem::size_of::<Page<W>>())
            .sum()
    }
}

struct Page<const W: usize> {
    before: [u32; 4],
    words: [u64; W],
}

impl<const W: usize> Page<W> {
    fn lookup(&self, i: usize) -> (usize, usize) {
        let word = self.words[i / 32];
        let shift = 2 * (i % 32);
        let digit = (word >> shift) & 3;
        let mask = 0x5555_5555_5555_5555;
        let hits = |v: u64| {
            let x = v ^ (mask * digit);
            !(x | (x >> 1)) & mask
        };
        let mut count =
            self.before[digit as usize] + (hits(word) & ((1u64 << shift) - 1)).count_ones();
        if W == 16 && cfg!(fixed_dense) {
            // RFC 0423. Word 15 can never precede the target word.
            // A fixed reduction lets the compiler vectorize the counts.
            for j in 0..15 {
                count += hits(self.words[j]).count_ones() * u32::from(j < i / 32);
            }
        } else {
            for &v in &self.words[..i / 32] {
                count += hits(v).count_ones();
            }
        }
        (digit as usize, count as usize)
    }
}

pub(super) enum Storage<'a> {
    Serial,
    Split(&'a mut std::fs::File),
    Reuse(&'a mut std::fs::File),
}

fn indexed<const W: usize>(
    mut input: impl Read,
    out: impl Seek + Write,
    n: usize,
    primary: usize,
    tree: Tree,
    mut freq: [usize; 256],
    mut buf: Vec<u8>,
    storage: Storage<'_>,
) -> Result<()> {
    let mut base = [0; 256];
    let mut total = 1;
    for (offset, &count) in base.iter_mut().zip(&freq) {
        *offset = total;
        total += count;
    }
    let width = 32 * W;
    let mut levels: [Vec<Page<W>>; NODES] =
        std::array::from_fn(|i| Vec::with_capacity(tree.sizes[i].div_ceil(width)));
    let mut counts = [[0u32; 4]; NODES];
    let mut used = [0; NODES];
    let mut remaining = n;
    while remaining > 0 {
        let size = buf.len().min(remaining);
        input.read_exact(&mut buf[..size])?;
        for &c in &buf[..size] {
            let c = usize::from(c);
            freq[c] = freq[c].checked_sub(1).ok_or("changed input")?;
            for &(node, digit) in &tree.paths[c] {
                let j = used[node] % width;
                if j == 0 {
                    levels[node].push(Page {
                        before: counts[node],
                        words: [0; W],
                    });
                }
                levels[node][used[node] / width].words[j / 32] |= (digit as u64) << (2 * (j % 32));
                counts[node][digit] += 1;
                used[node] += 1;
            }
        }
        remaining -= size;
    }
    drop(input);
    let lookup = |mut i: usize| {
        let mut id = 256 + NODES - 1;
        while id >= 256 {
            let node = id - 256;
            let (digit, rank) = levels[node][i / width].lookup(i % width);
            id = tree.children[node][digit];
            i = rank;
        }
        (id, base[id] + i)
    };
    let mut out = out;
    let (scratch, reuse) = match storage {
        Storage::Serial => (None, false),
        Storage::Split(file) => (Some(file), false),
        Storage::Reuse(file) => {
            file.rewind()?;
            (Some(file), true)
        }
    };
    if let Some(file) = scratch {
        if tree.bytes::<W>() <= super::WORK - 8_000_000 {
            return interleave(out, file, n, primary, &levels, &tree, &base, reuse);
        }
        if reuse {
            // The serial fallback writes one contiguous logical range.
            write_range(&mut out, 0, n)?;
            return restore(file, n, primary, buf, lookup);
        }
    }
    restore(out, n, primary, buf, lookup)
}

fn write_range(out: &mut impl Write, offset: usize, len: usize) -> Result<()> {
    out.write_all(&u32::try_from(offset)?.to_le_bytes())?;
    out.write_all(&u32::try_from(len)?.to_le_bytes())?;
    Ok(())
}

// Check this before emitting a large transform too. The BWT preserves
// the byte histogram, so we can bound decoder storage before sorting.
pub(super) fn fits(freq: &[usize; 256]) -> bool {
    Tree::new(freq).bytes::<40>() <= super::WORK
}

pub(super) fn inverse(
    mut input: impl Read + Seek,
    out: impl Seek + Write,
    n: usize,
    primary: usize,
    storage: Storage<'_>,
) -> Result<()> {
    let mut freq = [0usize; 256];
    let mut buf = vec![0; 1 << 20];
    let mut remaining = n;
    while remaining > 0 {
        let size = buf.len().min(remaining);
        input.read_exact(&mut buf[..size])?;
        for &c in &buf[..size] {
            freq[c as usize] += 1;
        }
        remaining -= size;
    }
    input.rewind()?;
    let tree = Tree::new(&freq);
    if tree.bytes::<PAGE_WORDS>() <= super::WORK {
        indexed::<PAGE_WORDS>(input, out, n, primary, tree, freq, buf, storage)
    } else if tree.bytes::<40>() <= super::WORK {
        indexed::<40>(input, out, n, primary, tree, freq, buf, storage)
    } else {
        Err("inverse index exceeds process budget".into())
    }
}

const STRIDE: usize = 65536;
const LANES: usize = 16;
const CHUNK: usize = 32768;

#[derive(Default)]
struct Fragment {
    next: Option<usize>,
    blocks: Vec<(usize, usize)>,
}

// The LF path visits each sampled row once. Process the fragments in
// arbitrary order, then use their terminal rows to recover stream order.
fn interleave<const W: usize>(
    mut out: impl Seek + Write,
    scratch: &mut (impl Read + Write + Seek),
    n: usize,
    primary: usize,
    levels: &[Vec<Page<W>>; NODES],
    tree: &Tree,
    base: &[usize; 256],
    reuse: bool,
) -> Result<()> {
    use std::io::SeekFrom;
    let mut parts: Vec<_> = (0..=n / STRIDE).map(|_| Fragment::default()).collect();
    let mut starts = (0..parts.len()).filter(|&j| j * STRIDE != primary);
    let mut active = LANES;
    let mut node = [256 + NODES - 1; LANES];
    let mut index = [0; LANES];
    let mut current = [0; LANES];
    let mut buffers: [Vec<u8>; LANES] = std::array::from_fn(|_| Vec::with_capacity(CHUNK));
    let mut written = 0;
    let mut remaining = n;
    for lane in 0..LANES {
        if let Some(j) = starts.next() {
            current[lane] = j;
            let row = j * STRIDE;
            index[lane] = row - usize::from(row > primary);
        } else {
            active = lane;
            break;
        }
    }
    while active != 0 {
        // Issue independent page lookups before consuming the next level.
        for lane in 0..active {
            let id = node[lane] - 256;
            let i = index[lane];
            let (digit, rank) = levels[id][i / (32 * W)].lookup(i % (32 * W));
            node[lane] = tree.children[id][digit];
            index[lane] = rank;
        }
        for lane in (0..active).rev() {
            let c = node[lane];
            if c >= 256 {
                continue;
            }
            remaining = remaining.checked_sub(1).ok_or("excess inverse path")?;
            let mut row = base[c] + index[lane];
            let cut = row == primary || row % STRIDE == 0;
            let bytes = &mut buffers[lane];
            bytes.push(c as u8);
            if cut || bytes.len() == CHUNK {
                bytes.reverse();
                scratch.write_all(bytes)?;
                parts[current[lane]].blocks.push((written, bytes.len()));
                written += bytes.len();
                bytes.clear();
            }
            if cut {
                parts[current[lane]].next = Some(row);
                if let Some(j) = starts.next() {
                    current[lane] = j;
                    row = j * STRIDE;
                } else {
                    active -= 1;
                    node.swap(lane, active);
                    index.swap(lane, active);
                    current.swap(lane, active);
                    buffers.swap(lane, active);
                    continue;
                }
            }
            node[lane] = 256 + NODES - 1;
            index[lane] = row - usize::from(row > primary);
        }
    }
    if remaining != 0 {
        return Err("incomplete inverse path".into());
    }
    let mut row = 0;
    let mut end = n;
    let mut buf = vec![0; CHUNK];
    let mut ranges = Vec::new();
    while row != primary {
        let part = &mut parts[row / STRIDE];
        row = part.next.take().ok_or("repeated inverse cut")?;
        for &(offset, len) in &part.blocks {
            end = end.checked_sub(len).ok_or("invalid fragment extent")?;
            if reuse {
                ranges.push((offset, len));
                continue;
            }
            scratch.seek(SeekFrom::Start(offset as u64))?;
            scratch.read_exact(&mut buf[..len])?;
            out.seek(SeekFrom::Start(end as u64))?;
            out.write_all(&buf[..len])?;
        }
    }
    if end != 0 {
        return Err("disconnected inverse path".into());
    }
    // Each chunk already has forward byte order. Reverse only their sequence.
    for (offset, len) in ranges.into_iter().rev() {
        write_range(&mut out, offset, len)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    #[test]
    fn dense_page_ranks_include_only_prior_digits() {
        let mut page = Page::<16> {
            before: [0, 31, 1024, 500_000_000],
            words: [0; 16],
        };
        let mut counts = page.before;
        for i in 0..512 {
            let digit = (i ^ (i >> 5)) & 3;
            page.words[i / 32] |= (digit as u64) << (2 * (i % 32));
        }
        // Populate later words too, so counting past the target is observable.
        for i in 0..512 {
            let digit = (i ^ (i >> 5)) & 3;
            assert_eq!(page.lookup(i), (digit, counts[digit] as usize));
            counts[digit] += 1;
        }
    }

    #[test]
    fn bounded_for_full_uniform_input() {
        let t = Tree::new(&[3_906_250; 256]);
        assert_eq!(t.sizes.iter().sum::<usize>(), 4_000_000_000);
        assert!(t.bytes::<6>() > t.bytes::<16>());
        assert!(t.bytes::<16>() > 1_050_000_000);
        assert!(!fits(&[3_906_250; 256]));
        assert!(fits(&[3_515_625; 256]));
    }

    fn check<const W: usize>(data: &[u8], sorted: &[u8], primary: usize) {
        let mut freq = [0; 256];
        for &c in sorted {
            freq[c as usize] += 1;
        }
        let mut out = Cursor::new(Vec::new());
        indexed::<W>(
            sorted,
            &mut out,
            data.len(),
            primary,
            Tree::new(&freq),
            freq,
            vec![0; 997],
            Storage::Serial,
        )
        .unwrap();
        assert_eq!(out.into_inner(), data);
    }

    #[test]
    fn all_page_sizes_restore_skew_and_full_alphabet() {
        for data in [
            vec![0; 401],
            (0..40000u32)
                .map(|i| (i.wrapping_mul(2654435761) >> 24) as u8)
                .collect(),
            b"Mississippi".repeat(377),
        ] {
            let mut sorted = Vec::new();
            let primary = super::super::sort(&data, &mut sorted).unwrap();
            check::<6>(&data, &sorted, primary);
            check::<16>(&data, &sorted, primary);
            check::<40>(&data, &sorted, primary);
            let mut restored = Cursor::new(Vec::new());
            inverse(
                Cursor::new(&sorted),
                &mut restored,
                data.len(),
                primary,
                Storage::Serial,
            )
            .unwrap();
            assert_eq!(restored.into_inner(), data);
        }
        assert!(
            inverse(
                Cursor::new([0, 0]),
                Cursor::new(Vec::new()),
                2,
                1,
                Storage::Serial
            )
            .is_err()
        );
    }
}
