//! RFC 0157. Integer logistic correction of the final zero frequency.
use super::{Bits, Profile, adapt};
mod rank_mass;
pub(super) mod slim;
use rank_mass::RankMass;
pub(super) struct Wrapper<B> {
    pub raw: B,
    mix: Option<Box<Mix>>,
}
impl<B> Wrapper<B> {
    pub fn new(raw: B, method: Profile) -> Self {
        let profile = method.predictor();
        let mass = matches!(method, Profile::RankMass | Profile::RankSwitch);
        let split = mass || matches!(method, Profile::SplitJoint);
        Self {
            raw,
            mix: matches!(profile, Profile::MixJoint | Profile::MixProduct).then(|| {
                let mut mix = Mix::new(split);
                mix.mass =
                    mass.then(|| Box::new(RankMass::new(matches!(method, Profile::RankSwitch))));
                Box::new(mix)
            }),
        }
    }
}
impl<B: Bits> Bits for Wrapper<B> {
    fn context(&mut self, tag: usize, f: u8, o: u8, t: u8, g: usize) {
        if let Some(m) = &mut self.mix {
            m.site = [tag, f as usize, o as usize, t as usize, g];
        }
    }
    fn split(&mut self, l: u8, r: u8, d: usize) {
        if let Some(m) = &mut self.mix {
            m.split = [l as usize, r as usize, d];
        }
    }
    fn completed(&mut self, r: usize, l: usize, b: u8) {
        if let Some(m) = &mut self.mix {
            if let Some(state) = &mut m.mass {
                state.observe(r, b, l);
            }
            m.pos += l;
            m.last[b as usize] = m.pos;
            m.length[b as usize] = l;
            m.history = (m.history << 6)
                | ((r + 1).ilog2().min(7) as usize * 8 + l.ilog2().min(7) as usize);
        }
    }
    fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
        let Some(m) = &mut self.mix else {
            return self.raw.bit(p, expected);
        };
        let bit = m.code(&mut self.raw, *p, expected);
        adapt(p, bit);
        bit
    }
}
const N: usize = 20;
struct Mix {
    odds: Vec<i16>,
    mass: Option<Box<RankMass>>,
    site: [usize; 5],
    pos: usize,
    last: [usize; 256],
    length: [usize; 256],
    conditioned: bool,
    history: usize,
    split: [usize; 3],
    counts: Vec<[u8; 2]>,
    weights: Vec<[i32; N]>,
    log: Vec<i32>,
    inv: Vec<u16>,
}
/// Eight fractional bits from normalized repeated squaring.
fn log2(n: u32) -> i32 {
    let k = n.ilog2();
    let mut x = (n as u64) << (30 - k);
    let mut y = k as i32;
    for _ in 0..8 {
        x = (x * x) >> 30;
        y *= 2;
        if x >= 1 << 31 {
            x >>= 1;
            y += 1;
        }
    }
    y
}
/// RFC 0157 integer log odds and inverse, shared with direct prefix prediction.
pub(super) fn odds_tables() -> (Vec<i32>, Vec<u16>) {
    let log: Vec<_> = (0..4096u32)
        .map(|p| log2(p.max(1)) - log2(4096 - p))
        .collect();
    let mut i = 1;
    let inv = (-3072..=3072)
        .map(|x| {
            while i < 4095 && log[i] + log[i + 1] < 2 * x {
                i += 1;
            }
            i as u16
        })
        .collect();
    (log, inv)
}

impl Mix {
    fn new(conditioned: bool) -> Self {
        let (log, inv) = odds_tables();
        let mut w = [0; N];
        w[0] = 65536;
        Self {
            // RFC 0305. Low byte counts zeros, high byte counts ones.
            // Every log entry fits in i16. Keep colliding updates sequential.
            odds: (0..65536)
                .map(|k: usize| {
                    let (a, b) = (k & 255, k >> 8);
                    log[(4096 * a + 1024) / (a + b + 1)] as i16
                })
                .collect(),
            mass: None,
            conditioned,
            site: [0; 5],
            pos: 0,
            last: [0; 256],
            length: [0; 256],
            history: 0,
            split: [0; 3],
            counts: vec![[0; 2]; 1 << 20],
            weights: vec![w; 32],
            log,
            inv,
        }
    }
    fn code(&mut self, raw: &mut impl Bits, p: u16, expected: bool) -> bool {
        let [tag, f, o, _t, g] = self.site;
        let h = self.history;
        let gap = (self.pos - self.last[f] + 1).ilog2() as usize;
        let l = (self.length[f] + 1).ilog2() as usize;
        let old = (self.pos - self.last[o] + 1).ilog2() as usize;
        let [a, b, d] = if tag < 512 { self.split } else { [f, o, g] };
        let age = |x: usize| (1 + self.pos - self.last[x]).ilog2() as usize;
        let size = |x: usize| (1 + self.length[x]).ilog2() as usize;
        let x = age(a);
        let y = age(b);
        let keys = [
            0,
            f,
            f * 256 + o,
            o,
            g,
            h & 4095,
            h & 262143,
            f * 16 + g,
            gap * 32 + l,
            old * 16 + g,
            d,
            d * 32 + y,
            x * 32 + y,
            size(a) * 32 + size(b),
            d * 256 + a,
            d * 256 + b,
            d * 16 + g,
            d * 64 + (h & 63),
        ];
        if self.conditioned {
            self.predict(raw, p, expected, tag, keys)
        } else {
            self.predict(
                raw,
                p,
                expected,
                tag,
                std::array::from_fn::<_, 10, _>(|i| keys[i]),
            )
        }
    }
    fn predict<const K: usize>(
        &mut self,
        raw: &mut impl Bits,
        p: u16,
        expected: bool,
        tag: usize,
        keys: [usize; K],
    ) -> bool {
        let mut x = [0; N];
        x[0] = self.log[p as usize];
        x[1] = 256;
        // Hash collisions share counts. Read all predictors before updating any.
        let mut idx = [0; K];
        for (i, key) in keys.into_iter().enumerate() {
            let a =
                ((tag * K.next_power_of_two() + i) as u32).wrapping_mul(0x9e3779b9) ^ (key as u32);
            let j = (a.wrapping_mul(0x85ebca6b) >> 12) as usize;
            idx[i] = j;
            let k = u16::from_le_bytes(self.counts[j]);
            x[i + 2] = i32::from(self.odds[k as usize]);
        }
        let group = (tag / 256) * 8 + (tag % 256).min(7);
        let bit = if let Some(m) = &mut self.mass {
            m.predict(
                raw, expected, self.site, self.split, x, &self.log, &self.inv,
            )
        } else {
            logistic(raw, expected, x, &mut self.weights[group], &self.inv)
        };
        for j in idx {
            let row = &mut self.counts[j];
            let i = usize::from(bit);
            if row[i] == 255 {
                *row = row.map(|v| v.div_ceil(2));
            }
            row[i] += 1;
            if row[1 - i] > 5 {
                row[1 - i] = 3 + row[1 - i] / 2;
            }
        }

        bit
    }
}

fn logistic<const M: usize>(
    raw: &mut impl Bits,
    expected: bool,
    x: [i32; M],
    w: &mut [i32; M],
    inv: &[u16],
) -> bool {
    let q = estimate(w, &x, inv);
    let bit = raw.bit(&mut { q }, expected);
    train(w, &x, q, bit);
    bit
}

fn estimate<const M: usize>(w: &[i32; M], x: &[i32; M], inv: &[u16]) -> u16 {
    let score = w
        .iter()
        .zip(x)
        .map(|(&a, &b)| i64::from(a) * i64::from(b))
        .sum::<i64>();
    inv[((score >> 16) + 3072).clamp(0, 6144) as usize]
}
fn train<const M: usize>(w: &mut [i32; M], x: &[i32; M], q: u16, bit: bool) {
    let err = if bit { 0 } else { 4096 } - i32::from(q);
    for (a, &b) in w.iter_mut().zip(x) {
        *a = (*a + err * b / 16384).clamp(-262144, 262144);
    }
}

fn rows(raw: &mut impl Bits, data: &mut [u8], stride: usize) {
    let mut m = Mix::new(false);
    let mut left = 0usize;
    for i in 0..data.len() {
        // Three packed bytes center a seven-bit window even across byte edges.
        let window = |d: usize| {
            let mut v = 0usize;
            for k in 0..3 {
                v = (v << 8)
                    | usize::from(
                        data.get((i + k).wrapping_sub(d * stride + 1))
                            .copied()
                            .unwrap_or(0),
                    );
            }
            v
        };
        let (a, b, c) = (window(1), window(2), window(3));
        let mut byte = 0;
        for j in (0..8).rev() {
            let u = a >> (j + 8);
            let v = b >> (j + 8);
            let x = (a >> (j + 5)) & 127;
            let y = (b >> (j + 5)) & 127;
            let z = (c >> (j + 5)) & 127;
            let keys = [
                left & 15,
                u & 1,
                (left & 3) * 8 + ((x >> 2) & 7),
                (left & 7) * 32 + ((x >> 1) & 31),
                (left & 3) * 64 + ((x >> 2) & 7) * 8 + ((y >> 2) & 7),
                (left & 7) * 1024 + ((x >> 1) & 31) * 32 + ((y >> 1) & 31),
                (left & 31) * 128 + x,
                x * 128 + y,
                (left & 3) * 512 + ((x >> 2) & 7) * 64 + ((y >> 2) & 7) * 8 + ((z >> 2) & 7),
                (u & 3) * 16 + (v & 3) * 4 + (left & 3),
            ];
            let tag = ((left & 1) * 4 + ((x >> 2) & 3)) * 256;
            let bit = m.predict(
                raw,
                2048,
                data[i] & (1 << j) != 0,
                tag % 1024 + tag / 1024,
                keys,
            );
            left = (left << 1) | usize::from(bit);
            byte = (byte << 1) | u8::from(bit);
        }
        data[i] = byte;
    }
}
pub(super) fn encode_rows(input: &[u8]) -> Vec<u8> {
    let stride = (8..=512usize)
        .min_by_key(|&d| {
            (512..input.len())
                .step_by((input.len() / 8192).max(1))
                .map(|i| (input[i] ^ input[i - d]).count_ones())
                .sum::<u32>()
        })
        .unwrap_or(8);
    let mut raw = super::Encoder::new();
    rows(&mut raw, &mut input.to_vec(), stride);
    let mut out = (stride as u16).to_le_bytes().to_vec();
    out.extend(raw.finish());
    out
}
pub(super) fn decode_rows(input: &[u8], size: usize) -> Result<Vec<u8>, &'static str> {
    let [lo, hi, rest @ ..] = input else {
        return Err("missing row stride");
    };
    let stride = u16::from_le_bytes([*lo, *hi]) as usize;
    if !(8..=512).contains(&stride) || rest.is_empty() {
        return Err("invalid row stream");
    }
    let mut raw = super::Decoder::new(rest);
    let mut out = vec![0; size];
    rows(&mut raw, &mut out, stride);
    if raw.at > rest.len() * 8 + 30 {
        return Err("truncated row stream");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn count_odds_match_integer_division() {
        let model = Mix::new(true);
        for a in 0..=u8::MAX {
            for b in 0..=u8::MAX {
                let key = usize::from(u16::from_le_bytes([a, b]));
                let [a, b] = [a, b].map(u32::from);
                let idx = (4096 * a + 1024) / (a + b + 1);
                assert_eq!(i32::from(model.odds[key]), model.log[idx as usize]);
            }
        }
    }

    #[test]
    fn independent_logistic_trace() {
        struct Trace(u64);
        impl Bits for Trace {
            fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
                self.0 = (self.0 ^ u64::from(*p)).wrapping_mul(0x100000001b3);
                expected
            }
        }
        let mut m = Mix::new(false);
        let mut trace = Trace(0xcbf29ce484222325);
        for i in 0..4096 {
            let p = [1, 2048, 769, 4095, 3821, 2043, 1917, 375][i % 8];
            let keys: [usize; 10] = std::array::from_fn(|j| i / (j + 1) % 5);
            m.predict(&mut trace, p, (13 * i + i / 27) % 17 < 6, 513, keys);
        }
        assert_eq!(trace.0, 0xc253bbe9adca5283);
    }

    #[test]
    fn spacing_and_limits() {
        let data: Vec<_> = (0..4096).map(|i| (i % 37) as u8).collect();
        let mut bytes = encode_rows(&data);
        assert_eq!(&bytes[..2], &37u16.to_le_bytes());
        assert_eq!(decode_rows(&bytes, data.len()).unwrap(), data);
        for bad in [0u16, 7, 513, u16::MAX] {
            bytes[..2].copy_from_slice(&bad.to_le_bytes());
            assert!(decode_rows(&bytes, data.len()).is_err());
        }
        assert!(decode_rows(&[8, 0], 1).is_err());
        assert!(decode_rows(&[8, 0, 1], 4096).is_err());
    }
    #[test]
    fn frequency_inverse_is_monotone_and_in_range() {
        let m = Mix::new(false);
        assert_eq!((m.inv[0], m.inv[3072], m.inv[6144]), (1, 2048, 4095));
        assert!(m.inv.windows(2).all(|p| p[0] <= p[1]));
        assert!(m.log.windows(2).all(|p| p[0] <= p[1]));
    }
}
