//! RFC 0196. Encoder-only compact input for the global suffix sort.
use super::{KEYS, Read, Result, Write};
use std::cmp::Ordering;

use super::WORK;
const MIN_BATCH: usize = 6_000_000;
const MAX_BATCH: usize = 40_000_000;

struct Packed {
    groups: Vec<[u8; 7]>,
    literals: Vec<[u8; 8]>,
    len: usize,
}

impl Packed {
    fn read(mut src: impl Read, len: usize, work: usize) -> Result<Self> {
        let n = len.div_ceil(8);
        let budget = work
            .checked_sub(7 * n + 8 * MIN_BATCH)
            .ok_or("packed input too large")?;
        let limit = (budget / 8).min(n);
        let mut literals = Vec::with_capacity(limit);
        let mut groups = Vec::with_capacity(n);
        let mut buf = [0; 8];
        for i in 0..n {
            let count = (len - i * 8).min(8);
            buf[count..].fill(0);
            src.read_exact(&mut buf[..count])?;
            if buf.iter().all(|&b| b < 127) {
                let value = buf.iter().fold(0u64, |v, &b| (v << 7) | u64::from(b));
                groups.push(value.to_be_bytes()[1..].try_into()?);
            } else {
                if literals.len() == limit {
                    return Err("packed literal budget exceeded".into());
                }
                let mut group = [0; 7];
                group[0] = 255;
                group[3..].copy_from_slice(&(literals.len() as u32).to_be_bytes());
                groups.push(group);
                literals.push(buf);
            }
        }
        literals.shrink_to_fit();
        Ok(Self {
            groups,
            literals,
            len,
        })
    }
    #[inline]
    fn word(&self, i: usize) -> u64 {
        let [a, b, c, d, e, f, g] = self.groups[i];
        if a == 255 {
            u64::from_be_bytes(self.literals[u32::from_be_bytes([d, e, f, g]) as usize])
        } else {
            let x = u64::from_be_bytes([0, a, b, c, d, e, f, g]);
            let mut v = 0;
            for k in 0..8 {
                v |= ((x >> (7 * k)) & 127) << (8 * k);
            }
            v
        }
    }
    #[inline]
    fn suffix(&self, i: usize) -> u64 {
        let at = i / 8;
        let shift = (i % 8) * 8;
        let mut word = self.word(at) << shift;
        if shift != 0 && at + 1 < self.groups.len() {
            word |= self.word(at + 1) >> (64 - shift);
        }
        word
    }
    #[inline]
    fn packed(&self, pos: usize) -> Option<u64> {
        let at = pos / 8;
        let [a, b, c, d, e, f, g] = self.groups[at];
        let [h, i, j, k, l, m, n] = self.groups.get(at + 1).copied().unwrap_or_default();
        if a == 255 || h == 255 {
            return None;
        }
        let shift = (pos % 8) * 7;
        let x = u64::from_be_bytes([a, b, c, d, e, f, g, 0]);
        let y = u64::from_be_bytes([0, h, i, j, k, l, m, n]);
        Some(((x << shift) >> 8) | (y >> (56 - shift)))
    }

    fn compare(&self, mut a: usize, mut b: usize) -> Ordering {
        while a < self.len && b < self.len {
            let cmp = match (self.packed(a), self.packed(b)) {
                (Some(x), Some(y)) => x.cmp(&y),
                _ => self.suffix(a).cmp(&self.suffix(b)),
            };
            if cmp != Ordering::Equal {
                return cmp;
            }
            a += 8;
            b += 8;
        }
        b.cmp(&a)
    }
    fn scan(&self, range: std::ops::Range<usize>, mut visit: impl FnMut(usize, usize, u32)) {
        let lo = range.start / 257;
        let hi = (range.end - 1) / 257;
        const ONE: u64 = 0x0101010101010101;
        const TOP: u64 = 128 * ONE;
        let low = (128 - lo.min(128) as u64) * ONE;
        let high = (127 - hi.min(127) as u64) * ONE;
        let mut next = self.word(0);
        for at in 0..self.groups.len() {
            let word = next;
            next = if at + 1 < self.groups.len() {
                self.word(at + 1)
            } else {
                0
            };
            // Add within each low seven-bit lane. A carry into the
            // eighth bit means that byte meets the lower threshold.
            if hi < 128 {
                let x = word & !TOP;
                if ((x + low) & !(x + high) & !word & TOP) == 0 {
                    continue;
                }
            }
            let mut window = (u128::from(word) << 64) | u128::from(next);
            for j in 0..8 {
                let i = at * 8 + j;
                if i == self.len {
                    return;
                }
                let first = (window >> 120) as usize;
                let second = if i + 1 == self.len {
                    0
                } else {
                    ((window >> 112) & 255) as usize + 1
                };
                visit(i, first * 257 + second, (window >> 80) as u32);
                window <<= 8;
            }
        }
    }
    fn emit(
        &self,
        order: &mut [u64],
        done: &mut usize,
        primary: &mut usize,
        out: &mut impl Write,
    ) -> Result<()> {
        order.sort_unstable();
        for group in order.chunk_by_mut(|a, b| *a >> 32 == *b >> 32) {
            if group.len() > 1 {
                group.sort_unstable_by(|a, b| {
                    self.compare((*a as u32) as usize + 6, (*b as u32) as usize + 6)
                });
            }
            for &mut record in group {
                let pos = record as u32 as usize;
                *done += 1;
                if pos == 0 {
                    *primary = *done;
                } else {
                    let i = pos - 1;
                    out.write_all(&[self.word(i / 8).to_be_bytes()[i % 8]])?;
                }
            }
        }
        Ok(())
    }
    fn sort(&self, mut out: impl Write, batch: usize) -> Result<usize> {
        let mut counts = vec![0usize; KEYS];
        self.scan(0..KEYS, |_, k, _| counts[k] += 1);
        let freq = std::array::from_fn(|b| counts[257 * b..257 * (b + 1)].iter().sum());
        if !super::global_rank::fits(&freq) {
            return Err("inverse index exceeds process budget".into());
        }
        let mut order = vec![0u64; batch.min(self.len)];
        let mut start = 0;
        let mut done = 0;
        let mut primary = 0;
        out.write_all(&[self.word((self.len - 1) / 8).to_be_bytes()[(self.len - 1) % 8]])?;
        while start < KEYS {
            if counts[start] > batch {
                let mut sub = vec![0usize; 65536];
                self.scan(start..start + 1, |_, k, tail| {
                    if k == start {
                        sub[(tail >> 16) as usize] += 1;
                    }
                });
                if sub.iter().any(|&v| v > batch) {
                    return Err("packed suffix bucket exceeds budget".into());
                }
                let mut first = 0;
                while first < sub.len() {
                    let mut end = first;
                    let mut used = 0;
                    while end < sub.len() && used + sub[end] <= batch {
                        used += sub[end];
                        end += 1;
                    }
                    let mut at = 0;
                    self.scan(start..start + 1, |pos, k, tail| {
                        if k == start && (first..end).contains(&((tail >> 16) as usize)) {
                            order[at] = (u64::from(tail) << 32) | pos as u64;
                            at += 1;
                        }
                    });
                    self.emit(&mut order[..used], &mut done, &mut primary, &mut out)?;
                    first = end;
                }
                start += 1;
                continue;
            }
            let mut used = 0;
            let mut end = start;
            while end < KEYS && used + counts[end] <= batch {
                used += counts[end];
                counts[end] = used;
                end += 1;
            }
            self.scan(start..end, |pos, k, tail| {
                if (start..end).contains(&k) {
                    counts[k] -= 1;
                    order[counts[k]] = (u64::from(tail) << 32) | pos as u64;
                }
            });
            for k in start..end {
                let stop = if k + 1 == end { used } else { counts[k + 1] };
                self.emit(
                    &mut order[counts[k]..stop],
                    &mut done,
                    &mut primary,
                    &mut out,
                )?;
            }
            start = end;
        }
        out.flush()?;
        Ok(primary)
    }
}
pub(super) fn sort(input: impl Read, len: usize, out: impl Write) -> Result<usize> {
    let data = Packed::read(input, len, WORK)?;
    let batch = (WORK - 7 * data.groups.capacity() - 8 * data.literals.capacity()) / 8;
    data.sort(out, batch.min(MAX_BATCH))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escaped_and_partial_words() {
        let data = [
            0, 1, 126, 0, 124, 3, 7, 5, 127, 255, 1, 0, 128, 9, 65, 66, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0,
        ];
        for n in 1..=data.len() {
            let input = &data[..n];
            let packed = Packed::read(input, n, WORK).unwrap();
            for a in 0..n {
                for b in 0..n {
                    assert_eq!(packed.compare(a, b), input[a..].cmp(&input[b..]));
                }
            }
        }
        assert!(Packed::read(&data[..], data.len() + 1, WORK).is_err());
        assert!(Packed::read(&data[..], data.len(), 8 * MIN_BATCH + 28).is_err());
    }
    #[test]
    fn split_pairs_and_reject_oversized_groups() {
        let data: Vec<_> = (0..64).flat_map(|i| [65, 65, i, 255]).collect();
        let mut expected = Vec::new();
        let mut actual = Vec::new();
        let packed = Packed::read(&data[..], data.len(), WORK).unwrap();
        assert_eq!(
            packed.sort(&mut actual, 8).unwrap(),
            super::super::sort(&data, &mut expected).unwrap()
        );
        assert_eq!(actual, expected);
        assert!(
            Packed::read(&[0; 32][..], 32, WORK)
                .unwrap()
                .sort(Vec::new(), 8)
                .is_err()
        );
    }
}
