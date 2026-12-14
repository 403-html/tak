//! RFC 0170. Four-way wavelet tree for large inverse sorts.
use super::{Read, Result, Seek, Write, restore};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

// 256 leaves and (256 - 1) / 3 internal nodes. Child indices below
// 256 are byte values. Internal nodes follow in construction order.
const NODES: usize = 85;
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
        for &v in &self.words[..i / 32] {
            count += hits(v).count_ones();
        }
        (digit as usize, count as usize)
    }
}

fn indexed<const W: usize>(
    mut input: impl Read,
    out: impl Seek + Write,
    n: usize,
    primary: usize,
    tree: Tree,
    mut freq: [usize; 256],
    mut buf: Vec<u8>,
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
    restore(out, n, primary, buf, |mut i| {
        let mut id = 256 + NODES - 1;
        while id >= 256 {
            let node = id - 256;
            let (digit, rank) = levels[node][i / width].lookup(i % width);
            id = tree.children[node][digit];
            i = rank;
        }
        (id, base[id] + i)
    })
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
    if tree.bytes::<6>() <= super::WORK {
        indexed::<6>(input, out, n, primary, tree, freq, buf)
    } else if tree.bytes::<40>() <= super::WORK {
        indexed::<40>(input, out, n, primary, tree, freq, buf)
    } else {
        Err("inverse index exceeds process budget".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    #[test]
    fn bounded_for_full_uniform_input() {
        let t = Tree::new(&[3_906_250; 256]);
        assert_eq!(t.sizes.iter().sum::<usize>(), 4_000_000_000);
        assert!(t.bytes::<6>() > 1_050_000_000);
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
        )
        .unwrap();
        assert_eq!(out.into_inner(), data);
    }

    #[test]
    fn both_page_sizes_restore_skew_and_full_alphabet() {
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
            check::<40>(&data, &sorted, primary);
            let mut restored = Cursor::new(Vec::new());
            inverse(Cursor::new(&sorted), &mut restored, data.len(), primary).unwrap();
            assert_eq!(restored.into_inner(), data);
        }
        assert!(inverse(Cursor::new([0, 0]), Cursor::new(Vec::new()), 2, 1).is_err());
    }
}
