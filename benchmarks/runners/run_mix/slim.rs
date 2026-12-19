//! RFC 0248. Four small counters supplement the TBR1 run prior.
use super::super::Runs;
use super::{Bits, Profile, adapt, estimate, logistic, odds_tables};

struct Slim<'a, B> {
    raw: &'a mut B,
    tag: usize,
    front: usize,
    older: usize,
    pos: usize,
    last: [usize; 256],
    length: [usize; 256],
    counts: Vec<[u8; 2]>,
    weights: [[i32; 6]; 32],
    odds: Vec<i32>,
    log: Vec<i32>,
    inv: Vec<u16>,
}

fn table(log: &[i32], offset: usize) -> Vec<i32> {
    (0..65536)
        .map(|k| log[(4096 * (k & 255) + offset) / ((k & 255) + (k >> 8) + 1)])
        .collect()
}

impl<B: Bits> Bits for Slim<'_, B> {
    fn context(&mut self, tag: usize, f: u8, o: u8, _t: u8, _g: usize) {
        self.tag = tag;
        self.front = f as usize;
        self.older = o as usize;
    }
    fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
        let f = self.front;
        let age = (1 + self.pos - self.last[f]).ilog2() as usize;
        let len = (1 + self.length[f]).ilog2() as usize;
        let mut x = [self.log[*p as usize], 256, 0, 0, 0, 0];
        let mut ids = [0; 4];
        for (i, key) in [0, f, self.older, 32 * age + len].into_iter().enumerate() {
            let a = ((self.tag * 4 + i) as u32).wrapping_mul(0x9e3779b9) ^ key as u32;
            let j = (a.wrapping_mul(0x85ebca6b) >> 16) as usize;
            ids[i] = j;
            x[i + 2] = self.odds[u16::from_le_bytes(self.counts[j]) as usize];
        }
        let group = self.tag / 256 * 8 + (self.tag % 256).min(7);
        let bit = logistic(self.raw, expected, x, &mut self.weights[group], &self.inv);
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

pub(in super::super) fn runs<const ENCODE: bool>(
    raw: &mut impl Bits,
    data: &mut [u8],
) -> Result<(), &'static str> {
    let (log, inv) = odds_tables();
    let mut slim = Slim {
        raw,
        tag: 0,
        front: 0,
        older: 0,
        pos: 0,
        last: [0; 256],
        length: [0; 256],
        counts: vec![[0; 2]; 65536],
        weights: [[65536, 0, 0, 0, 0, 0]; 32],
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
