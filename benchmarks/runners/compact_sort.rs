//! RFCs 0161 and 0170. Bounded suffix batches and inverse BWT indexes.
mod global_rank;
mod packed_sort;
use std::error::Error;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};

const LIMIT: usize = 1_000_000_000;
// Reserve 41 MB for fixed buffers, allocator overhead and the process.
const WORK: usize = 959_000_000;
const BATCH: usize = 120_000_000;
const KEYS: usize = 256 * 257;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn sort(data: &[u8], out: impl Write) -> Result<usize> {
    let n = data.len();
    if !(1..=900_000_000).contains(&n) {
        return Err("invalid transform length".into());
    }
    let batch = BATCH.min((WORK - n) / 4);
    sort_batch(data, out, batch)
}
fn sort_batch(data: &[u8], mut out: impl Write, batch: usize) -> Result<usize> {
    let n = data.len();
    let key =
        |i: usize| 257 * usize::from(data[i]) + data.get(i + 1).map_or(0, |&v| 1 + usize::from(v));
    let mut counts = vec![0usize; KEYS];
    for i in 0..n {
        counts[key(i)] += 1;
    }

    let mut order = vec![0u32; n.min(batch)];
    let (mut start, mut done, mut primary) = (0, 0, 0);
    out.write_all(&[data[n - 1]])?;
    while start < KEYS {
        // Split a heavy pair by its third symbol. End of input sorts first.
        if counts[start] > batch {
            let mut sub = [0usize; 257];
            let third = |i: usize| data.get(i + 2).map_or(0, |&v| 1 + usize::from(v));
            for i in 0..n {
                if key(i) == start {
                    sub[third(i)] += 1;
                }
            }
            if sub.iter().any(|&v| v > batch) {
                return Err("suffix bucket exceeds encoder budget".into());
            }
            let mut first = 0;
            while first < 257 {
                let mut last = first;
                let mut len = 0;
                while last < 257 && len + sub[last] <= batch {
                    len += sub[last];
                    last += 1;
                }
                let mut at = 0;
                for i in 0..n {
                    if key(i) == start && (first..last).contains(&third(i)) {
                        order[at] = i as u32;
                        at += 1;
                    }
                }
                emit(&mut order[..len], data, &mut done, &mut primary, &mut out)?;
                first = last;
            }
            start += 1;
            continue;
        }
        let mut end = start;
        let mut used = 0;
        while end < KEYS && used + counts[end] <= order.len() {
            used += counts[end];
            counts[end] = used;
            end += 1;
        }
        for i in 0..n {
            let k = key(i);
            if (start..end).contains(&k) {
                counts[k] -= 1;
                order[counts[k]] = i as u32;
            }
        }
        for k in start..end {
            let stop = if k + 1 == end { used } else { counts[k + 1] };
            let group = &mut order[counts[k]..stop];
            emit(group, data, &mut done, &mut primary, &mut out)?;
        }
        start = end;
    }
    out.flush()?;
    Ok(primary)
}

fn emit(
    group: &mut [u32],
    data: &[u8],
    done: &mut usize,
    primary: &mut usize,
    out: &mut impl Write,
) -> Result<()> {
    group.sort_unstable_by(|&a, &b| data[a as usize..].cmp(&data[b as usize..]));
    for &pos in group.iter() {
        *done += 1;
        if pos == 0 {
            *primary = *done;
        } else {
            out.write_all(&[data[pos as usize - 1]])?;
        }
    }
    Ok(())
}

const WIDTH: usize = 160;
#[derive(Clone, Default)]
struct Page {
    before: [u32; 16],
    words: [u64; WIDTH / 16],
}
#[derive(Default)]
struct Level {
    pages: Vec<Page>,
    counts: [u32; 16],
    len: usize,
}
impl Level {
    fn push(&mut self, c: usize) {
        let j = self.len % WIDTH;
        if j == 0 {
            self.pages.push(Page {
                before: self.counts,
                ..Page::default()
            });
        }
        self.pages[self.len / WIDTH].words[j / 16] |= (c as u64) << (4 * (j % 16));
        self.counts[c] += 1;
        self.len += 1;
    }
    fn lookup(&self, i: usize) -> (usize, usize) {
        let page = &self.pages[i / WIDTH];
        let j = i % WIDTH;
        let word = page.words[j / 16];
        let shift = 4 * (j % 16);
        let c = (word >> shift) & 15;
        let ones = 0x1111_1111_1111_1111u64;
        let hits = |v: u64| {
            let x = v ^ (c * ones);
            let y = x | (x >> 2);
            !(y | (y >> 1)) & ones
        };
        let mut rank = page.before[c as usize] + (hits(word) & ((1u64 << shift) - 1)).count_ones();
        for &v in &page.words[..j / 16] {
            rank += hits(v).count_ones();
        }
        (c as usize, rank as usize)
    }
}
fn inverse(
    mut input: impl Read + Seek,
    out: impl Seek + Write,
    n: usize,
    primary: usize,
) -> Result<()> {
    if !(1..=LIMIT).contains(&n) || !(1..=n).contains(&primary) {
        return Err("invalid inverse extent".into());
    }
    if n > 500_000_000 {
        return global_rank::inverse(input, out, n, primary, global_rank::Storage::Serial);
    }
    let mut high = Level::default();
    high.pages.reserve_exact(n.div_ceil(WIDTH));
    let mut low: [Level; 16] = std::array::from_fn(|_| Level::default());
    let mut buf = vec![0; 1 << 20];
    // Reserve the exact per-symbol page counts to avoid geometric allocation growth.
    for pass in 0..2 {
        input.rewind()?;
        let mut remaining = n;
        while remaining > 0 {
            let size = buf.len().min(remaining);
            input.read_exact(&mut buf[..size])?;
            for &c in &buf[..size] {
                let h = usize::from(c >> 4);
                if pass == 0 {
                    high.push(h);
                } else {
                    if low[h].len >= high.counts[h] as usize {
                        return Err("changed input".into());
                    }
                    low[h].push(usize::from(c & 15));
                }
            }
            remaining -= size;
        }
        if pass == 0 {
            for (row, &count) in low.iter_mut().zip(&high.counts) {
                row.pages.reserve_exact((count as usize).div_ceil(WIDTH));
            }
        }
    }
    let mut base = [0; 256];
    let mut total = 1;
    for (slot, &count) in base.iter_mut().zip(low.iter().flat_map(|x| &x.counts)) {
        *slot = total;
        total += count as usize;
    }
    restore(out, n, primary, buf, |i| {
        let (h, j) = high.lookup(i);
        let (l, rank) = low[h].lookup(j);
        let c = h * 16 + l;
        (c, base[c] + rank)
    })
}
fn restore(
    mut out: impl Seek + Write,
    n: usize,
    primary: usize,
    mut buf: Vec<u8>,
    lookup: impl Fn(usize) -> (usize, usize),
) -> Result<()> {
    let mut row = 0;
    let mut end = n;
    while end > 0 {
        let start = end.saturating_sub(buf.len());
        for byte in buf[..end - start].iter_mut().rev() {
            if row == primary {
                return Err("short inverse cycle".into());
            }
            let (c, next) = lookup(row - usize::from(row > primary));
            *byte = c as u8;
            row = next;
        }
        out.seek(SeekFrom::Start(start as u64))?;
        out.write_all(&buf[..end - start])?;
        end = start;
    }
    if row != primary {
        return Err("invalid inverse cycle".into());
    }
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (mode, source, target, rest) = match args.as_slice() {
        [op, src] if op == "sort-consume" => ("sort", src, None, &args[2..]),
        [op, src, dst, rest @ ..] => (op.as_str(), src, Some(dst), rest),
        _ => return Err("missing sort arguments".into()),
    };
    // Only the explicit consume command may overwrite its private work file.
    let input = File::options()
        .read(true)
        .write(mode == "inverse-consume")
        .open(source)?;
    let n = usize::try_from(input.metadata()?.len())?;
    if !(1..=LIMIT).contains(&n) {
        return Err("invalid sort extent".into());
    }
    // Both forward sorts finish reading before their first write. Open a
    // separate file description so the write position starts at byte zero.
    let output = match target {
        Some(path) => File::create_new(path)?,
        None => File::options().write(true).open(source)?,
    };
    match (mode, rest) {
        (mode @ ("sort" | "packed"), []) if mode == "packed" || n > 900_000_000 => println!(
            "{}",
            packed_sort::sort(BufReader::new(input), n, BufWriter::new(output))?
        ),
        ("sort", []) => {
            let mut data = vec![0; n];
            input.take(n as u64).read_exact(&mut data)?;
            println!("{}", sort(&data, BufWriter::new(output))?);
        }
        ("inverse-consume", [p]) => {
            let primary = p.parse()?;
            if !(1..=n).contains(&primary) {
                return Err("invalid transform index".into());
            }
            let mut work = input.try_clone()?;
            let mut plan = BufWriter::new(output);
            global_rank::inverse(
                BufReader::new(input),
                &mut plan,
                n,
                primary,
                global_rank::Storage::Reuse(&mut work),
            )?;
            plan.flush()?;
        }
        ("inverse-split", [p, tmp]) => {
            let primary = p.parse()?;
            if !(1..=n).contains(&primary) {
                return Err("invalid transform index".into());
            }
            let mut scratch = File::options()
                .create_new(true)
                .write(true)
                .read(true)
                .open(tmp)?;
            let result = global_rank::inverse(
                BufReader::new(input),
                output,
                n,
                primary,
                global_rank::Storage::Split(&mut scratch),
            );
            drop(scratch);
            std::fs::remove_file(tmp)?;
            result?;
        }
        ("inverse", [p]) => inverse(BufReader::new(input), output, n, p.parse()?)?,
        _ => return Err("invalid transform mode".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn ranks_match_explicit_counts_across_page_edges() {
        let mut level = Level::default();
        let mut counts = [0; 16];
        for i in 0..8192 {
            let digit = ((i * 71) ^ (i / 31)) % 16;
            level.push(digit);
            assert_eq!(level.lookup(i), (digit, counts[digit]));
            counts[digit] += 1;
        }
    }

    #[test]
    fn suffix_order_matches_independent_reference() {
        for data in [
            b"banana".to_vec(),
            vec![0],
            vec![255; 321],
            (0..4097).map(|i| ((i * 37) ^ (i >> 3)) as u8).collect(),
        ] {
            let mut offsets: Vec<_> = (0..=data.len()).collect();
            offsets.sort_by_key(|&i| &data[i..]);
            let expected: Vec<_> = offsets
                .iter()
                .filter(|&&i| i != 0)
                .map(|i| data[i - 1])
                .collect();
            let mut sorted = Vec::new();
            let primary = sort(&data, &mut sorted).unwrap();
            assert_eq!(offsets[primary], 0);
            assert_eq!(sorted, expected);
            let mut packed = Vec::new();
            assert_eq!(
                packed_sort::sort(&data[..], data.len(), &mut packed).unwrap(),
                primary
            );
            assert_eq!(packed, expected);
            let mut original = Cursor::new(Vec::new());
            inverse(Cursor::new(&sorted), &mut original, data.len(), primary).unwrap();
            assert_eq!(original.into_inner(), data);
        }
    }

    #[test]
    fn split_heavy_pairs_and_reject_oversized_triples() {
        let mut data = Vec::new();
        for c in 1..=100 {
            data.extend([0, 0, c]);
        }
        data.extend([0, 0]);
        let mut expected = Vec::new();
        let mut actual = Vec::new();
        assert_eq!(
            sort(&data, &mut expected).unwrap(),
            sort_batch(&data, &mut actual, 8).unwrap()
        );
        assert_eq!(actual, expected);
        assert!(sort_batch(&[0; 32], Vec::new(), 8).is_err());
    }

    #[test]
    fn invalid_cycle_and_limits_fail() {
        for (size, primary) in [(0, 0), (2, 0), (2, 3), (2, 1), (3, 2), (LIMIT + 1, 1)] {
            assert!(inverse(Cursor::new([0, 0]), Cursor::new(Vec::new()), size, primary).is_err());
        }
    }
}
