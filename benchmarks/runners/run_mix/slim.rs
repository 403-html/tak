//! RFC 0248. Four small counters supplement the TBR1 run prior.
use super::super::Runs;
use super::{Bits, Profile, adapt, estimate, logistic, odds_tables};

struct Slim<'a, B, const N: usize> {
    raw: &'a mut B,
    tag: usize,
    front: usize,
    older: usize,
    pos: usize,
    last: [usize; 256],
    length: [usize; 256],
    counts: Vec<[u8; 2]>,
    sides: [usize; 2],
    mass: Option<Box<Mass>>,
    weights: [[i32; N]; 32],
    odds: Vec<i32>,
    log: Vec<i32>,
    inv: Vec<u16>,
}

fn table(log: &[i32], offset: usize) -> Vec<i32> {
    (0..65536)
        .map(|k| log[(4096 * (k & 255) + offset) / ((k & 255) + (k >> 8) + 1)])
        .collect()
}

impl<B: Bits, const N: usize> Bits for Slim<'_, B, N> {
    fn split(&mut self, l: u8, r: u8, _depth: usize) {
        self.sides = [l as usize, r as usize];
    }
    fn context(&mut self, tag: usize, f: u8, o: u8, _t: u8, _g: usize) {
        self.tag = tag;
        self.front = f as usize;
        self.older = o as usize;
    }
    fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
        let f = self.front;
        let age = (1 + self.pos - self.last[f]).ilog2() as usize;
        let len = (1 + self.length[f]).ilog2() as usize;
        let mut x = [0; N];
        x[0] = self.log[*p as usize];
        x[1] = 256;
        let mut ids = [0; 4];
        for (i, key) in [0, f, self.older, 32 * age + len].into_iter().enumerate() {
            let a = ((self.tag * 4 + i) as u32).wrapping_mul(0x9e3779b9) ^ key as u32;
            let j = (a.wrapping_mul(0x85ebca6b) >> 16) as usize;
            ids[i] = j;
            x[i + 2] = self.odds[u16::from_le_bytes(self.counts[j]) as usize];
        }
        let group = self.tag / 256 * 8 + (self.tag % 256).min(7);
        let mut predict = |x| logistic(self.raw, expected, x, &mut self.weights[group], &self.inv);
        let bit = if let Some(mass) = &mut self.mass {
            let [a, b] = if self.tag < 512 {
                self.sides
            } else {
                [self.front, self.older]
            };
            let age = |i: usize| (self.pos + 1 - self.last[i]).ilog2() as i32;
            let size = |i: usize| (self.length[i] + 1).ilog2() as i32;
            x[10] = 128 * (age(b) - age(a));
            x[11] = 128 * (size(a) - size(b));
            if self.tag < 512 && mass.n > 0 {
                let (mid, left) = mass.split(self.tag);
                for i in 0..4 {
                    // A 1 MiB block has at most 2^20 - 1 adjacent pairs.
                    let q = (left[i] * 4096 + 2048) / (mass.totals[i] + 1);
                    x[6 + i] = self.log[q as usize] / 2;
                }
                let bit = predict(x);
                mass.narrow(mid, left, bit);
                bit
            } else {
                predict(x)
            }
        } else {
            predict(x)
        };
        let i = usize::from(bit);
        for j in ids {
            let c = &mut self.counts[j];
            if c[i] == 255 {
                *c = c.map(|v| v.div_ceil(2));
            }
            c[i] += 1;
            if c[1 - i] > 5 {
                c[1 - i] = 3 + c[1 - i] / 2;
            }
        }
        adapt(p, bit);
        bit
    }
}

pub(in super::super) fn runs<const ENCODE: bool, const N: usize>(
    raw: &mut impl Bits,
    data: &mut [u8],
) -> Result<(), &'static str> {
    let (log, inv) = odds_tables();
    const {
        assert!(N == 6 || N == 12);
    }
    let mut initial = [0; N];
    initial[0] = 65536;
    let mut slim = Slim {
        raw,
        tag: 0,
        front: 0,
        older: 0,
        pos: 0,
        last: [0; 256],
        length: [0; 256],
        counts: vec![[0; 2]; 65536],
        sides: [0; 2],
        mass: (N == 12).then(|| Box::new(Mass::new())),
        weights: [initial; 32],
        odds: table(&log, 1024),
        log,
        inv,
    };
    let mut model = Runs::new(Profile::Base);
    while slim.pos < data.len() {
        let rest = &mut data[slim.pos..];
        let first = usize::from(slim.pos == 0);
        let (rank, len) = if ENCODE {
            let rank = model
                .order
                .iter()
                .position(|&b| b == rest[0])
                .ok_or("invalid permutation")?;
            (
                rank + first,
                rest.iter().take_while(|&&b| b == rest[0]).count(),
            )
        } else {
            (1, 1)
        };
        let rank = model.rank(&mut slim, rank) - first;
        if rank >= 256 {
            return Err("invalid run rank");
        }
        let symbol = model.symbol(rank);
        let length = model.length(&mut slim, len, symbol);
        if length > rest.len() {
            return Err("invalid run length");
        }
        if !ENCODE {
            rest[..length].fill(symbol);
        }
        if let Some(m) = &mut slim.mass {
            m.add(rank, symbol);
        }
        slim.pos += length;
        slim.last[symbol as usize] = slim.pos;
        slim.length[symbol as usize] = length;
    }
    Ok(())
}

pub(in super::super) fn binary(raw: &mut impl Bits, data: &mut [u8]) {
    let (log, inv) = odds_tables();
    let mut counts = vec![[0u8; 2]; 1 << 21];
    let odds = table(&log, 2048);
    let mut weights = [[16384, 16384, 16384, 16384, 16384, 4096, 4096, 4096]; 8];
    let mut history = 0u32;
    for byte in data {
        let mut prefix = 1u32;
        let keys = [
            0,
            history & 255,
            history & 65535,
            history & 16777215,
            history,
            history & 65280,
            history & 0xff000000,
            history & 0xff00ff,
        ];
        for (k, w) in weights.iter_mut().enumerate() {
            let mut x = [0; 8];
            let mut ids = [0; 8];
            for (i, key) in keys.into_iter().enumerate() {
                let j = (((key.wrapping_mul(0x9e3779b9) ^ (prefix * 8 + i as u32))
                    .wrapping_mul(0x85ebca6b))
                    >> 11) as usize;
                ids[i] = j;
                x[i] = odds[u16::from_le_bytes(counts[j]) as usize];
            }
            let q = estimate(w, &x, &inv);
            let bit = raw.bit(&mut { q }, *byte & (128 >> k) != 0);
            let err = if bit { 0 } else { 4096 } - q as i32;
            for (a, b) in w.iter_mut().zip(x) {
                *a = (*a + err * b / 4096).clamp(-262144, 262144);
            }
            for j in ids {
                let c = &mut counts[j];
                let i = bit as usize;
                c[i] = c[i].saturating_add(1);
                if c[1 - i] > 5 {
                    c[1 - i] = 5 + (c[1 - i] - 5) / 8;
                }
            }
            prefix = prefix * 2 + bit as u32;
        }
        *byte = prefix as u8;
        history = history << 8 | u32::from(*byte);
    }
}
pub(in super::super) fn spatial(raw: &mut impl super::Bits, data: &mut [u8], stride: usize) {
    let mut counts = [[0u16; 2]; 1024];
    let mut past = 0;
    for i in 0..data.len() {
        let window = |lag: usize| {
            (0..3).fold(0usize, |v, j| {
                (v << 8)
                    | usize::from(
                        data.get((i + j).wrapping_sub(lag + 1))
                            .copied()
                            .unwrap_or(0),
                    )
            })
        };
        let near = window(stride);
        let far = window(2 * stride);
        for k in (0..8).rev() {
            let key = (past & 7) | (((near >> (6 + k)) & 31) << 3) | (((far >> (8 + k)) & 3) << 8);
            let c = &mut counts[key];
            let [a, b] = c.map(u32::from);
            let p = ((4096 * a + 2048) / (a + b + 1)).clamp(1, 4095) as u16;
            let bit = raw.bit(&mut { p }, data[i] & (1 << k) != 0) as usize;
            if c[bit] == 4095 {
                *c = c.map(|v| v.div_ceil(2));
            }
            c[bit] += 1;
            past = (past << 1) | bit;
        }
        data[i] = past as u8;
    }
}

// RFC 0249. Local windows and one conditional successor table.
const WINDOWS: [usize; 3] = [16, 256, 4096];
struct Mass {
    order: [u8; 256],
    n: usize,
    ring: [u8; 4096],
    freq: [[u32; 3]; 256],
    pairs: Vec<u32>,
    sum: [u32; 256],
    lo: usize,
    hi: usize,
    totals: [u32; 4],
}
impl Mass {
    // At every rank bit totals cover exactly order[lo..hi].
    fn split(&self, tag: usize) -> (usize, [u32; 4]) {
        let mid = if tag < 256 {
            (2 * self.lo).min(self.hi)
        } else {
            (self.lo + self.hi) / 2
        };
        let mut left = [0; 4];
        let base = 256 * self.order[0] as usize;
        for &b in &self.order[self.lo..mid] {
            for (count, v) in left.iter_mut().zip(self.freq[b as usize]) {
                *count += v;
            }
            left[3] += self.pairs[base + b as usize];
        }
        (mid, left)
    }
    fn narrow(&mut self, mid: usize, left: [u32; 4], right: bool) {
        if right {
            self.lo = mid;
            for (total, v) in self.totals.iter_mut().zip(left) {
                *total -= v;
            }
        } else {
            self.hi = mid;
            self.totals = left;
        }
    }

    fn new() -> Self {
        Self {
            order: std::array::from_fn(|i| i as u8),
            n: 0,
            ring: [0; 4096],
            freq: [[0; 3]; 256],
            pairs: vec![0; 65536],
            sum: [0; 256],
            lo: 1,
            hi: 256,
            totals: [0; 4],
        }
    }
    fn add(&mut self, rank: usize, symbol: u8) {
        let s = symbol as usize;
        let f = self.order[0] as usize;
        if self.n != 0 {
            self.pairs[256 * f + s] += 1;
            self.sum[f] += 1;
        }
        // Adjacent runs never repeat. Only the window counts need
        // to exclude the new front from the next rank distribution.
        self.totals[3] = self.sum[s];
        for (i, w) in WINDOWS.into_iter().enumerate() {
            if self.n >= w {
                self.freq[self.ring[(self.n - w) & 4095] as usize][i] -= 1;
            }
            self.freq[s][i] += 1;
            self.totals[i] = (self.n + 1).min(w) as u32 - self.freq[s][i];
        }
        self.ring[self.n & 4095] = symbol;
        self.n += 1;
        self.lo = 1;
        self.hi = 256;
        self.order.copy_within(..rank, 1);
        self.order[0] = symbol;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mass_matches_history_after_wrap() {
        let mut m = Mass::new();
        let mut history = Vec::new();
        for n in 0..8200 {
            let rank = 1 + (n * 17 + n / 11) % 31;
            let symbol = m.order[rank];
            m.add(rank, symbol);
            history.push(symbol);
            if !matches!(n, 15 | 255 | 4095 | 4096 | 8199) {
                continue;
            }
            let support = |symbols: &[u8]| {
                let mut counts = [0; 4];
                for (i, w) in WINDOWS.into_iter().enumerate() {
                    counts[i] = history
                        .iter()
                        .rev()
                        .take(w)
                        .filter(|b| symbols.contains(b))
                        .count() as u32;
                }
                counts[3] = history
                    .windows(2)
                    .filter(|p| p[0] == symbol && symbols.contains(&p[1]))
                    .count() as u32;
                counts
            };
            for tag in [0, 1, 2, 3, 257, 258] {
                assert_eq!(m.totals, support(&m.order[m.lo..m.hi]));
                let (mid, left) = m.split(tag);
                assert_eq!(left, support(&m.order[m.lo..mid]));
                m.narrow(mid, left, tag < 3 || tag == 257);
            }
            assert_eq!(m.totals, support(&m.order[m.lo..m.hi]));
        }
    }
}
