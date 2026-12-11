//! RFC 0135 rank prediction from two causal local alphabets.
use super::{Bits, Profile, adapt};

const Q: u64 = 65536;

struct Counts<const N: usize> {
    ring: [u8; N],
    counts: [u16; 256],
    prefix: [u16; 257],
    cursor: usize,
    distinct: usize,
}

impl<const N: usize> Counts<N> {
    fn new() -> Self {
        Self {
            ring: [0; N],
            counts: [0; 256],
            prefix: [0; 257],
            cursor: 0,
            distinct: 0,
        }
    }
    fn begin(&mut self, order: &[u8; 256]) {
        for (i, &symbol) in order[..self.distinct].iter().enumerate() {
            self.prefix[i + 1] = self.prefix[i] + self.counts[usize::from(symbol)];
        }
    }
    fn frequency(&self, lo: usize, mid: usize, hi: usize, base: u16) -> u64 {
        let start = self.prefix[lo.min(self.distinct)];
        let total = u64::from(self.prefix[hi.min(self.distinct)] - start);
        if total == 0 {
            return u64::from(base);
        }
        let left = u64::from(self.prefix[mid.min(self.distinct)] - start);
        (4096 * left + total / 2) / total
    }
    fn observe(&mut self, symbol: u8) {
        let slot = self.cursor % N;
        if self.cursor >= N {
            let count = &mut self.counts[usize::from(self.ring[slot])];
            *count -= 1;
            self.distinct -= usize::from(*count == 0);
        }
        let count = &mut self.counts[usize::from(symbol)];
        self.distinct += usize::from(*count == 0);
        *count += 1;
        self.ring[slot] = symbol;
        self.cursor += 1;
    }
}

pub(super) struct Timescales {
    short: Counts<16>,
    long: Counts<256>,
    weights: [u64; 256],
    front: usize,
    pub(super) active: bool,
    smooth: bool,
    hot: Option<Box<[u64; 256]>>,
    smooth_hot: bool,
    discount: bool,
    base_split: [u64; 2],
    mass: [u64; 2],
    lo: usize,
    hi: usize,
    magnitude: bool,
}

impl Timescales {
    pub(super) fn new(profile: Profile) -> Self {
        Self {
            short: Counts::new(),
            long: Counts::new(),
            weights: [Q / 2; 256],
            front: 0,
            smooth: matches!(profile, Profile::TimescaleSmooth),
            hot: matches!(
                profile,
                Profile::LengthCache
                    | Profile::TrustDiscount
                    | Profile::TrustChain
                    | Profile::TrustSmooth
            )
            .then(|| Box::new([Q / 2; 256])),
            smooth_hot: matches!(
                profile,
                Profile::TrustSmooth | Profile::LengthCache | Profile::TrustDiscount
            ),
            discount: matches!(profile, Profile::LengthCache | Profile::TrustDiscount),
            base_split: [1, 1],
            active: false,
            mass: [0; 2],
            lo: 1,
            hi: 256,
            magnitude: true,
        }
    }
    pub(super) fn begin(&mut self, order: &[u8; 256]) {
        self.active = self.short.distinct > 1;
        if !self.active {
            return;
        }
        self.front = usize::from(order[0]);
        let w = self.weights[self.front];
        let rate = self
            .hot
            .as_ref()
            .map_or(3 * Q / 8, |h| 3 * h[self.front] / 4);
        self.mass = [rate * (Q - w) / Q, rate * w / Q];
        if self.discount {
            let count = self.short.counts[self.front];
            let n = self.short.cursor.min(16) as u64 - u64::from(count);
            let d = self.short.distinct as u64 - u64::from(count != 0);
            let base = Q - self.mass[0] - self.mass[1];
            self.mass[0] = self.mass[0] * n / (n + d);
            self.base_split = [base, Q - self.mass[0] - self.mass[1]];
        }
        self.lo = 1;
        self.hi = 256;
        self.magnitude = true;
        self.short.begin(order);
        self.long.begin(order);
    }
    pub(super) fn end(&mut self, symbol: u8) {
        if self.active {
            let w = &mut self.weights[self.front];
            let base = Q - self.mass[0] - self.mass[1];
            let base = if self.discount {
                base * self.base_split[0] / self.base_split[1]
            } else {
                base
            };
            if let Some(hot) = &mut self.hot {
                let h = &mut hot[self.front];
                let base_hot = Q * *h / (4 * Q - 3 * *h);
                let posterior = Q - base + base * base_hot / Q;
                let next = 128 + 65280 * posterior / Q;
                *h = if self.smooth_hot {
                    (31 * *h + next + 16) / 32
                } else {
                    next
                };
            }
            let posterior = self.mass[1] + base * *w / Q;
            let next = 128 + 65280 * posterior / Q;
            *w = if self.smooth {
                (31 * *w + next + 16) / 32
            } else {
                next
            };
        }
        self.active = false;
        self.short.observe(symbol);
        self.long.observe(symbol);
    }
}

pub(super) struct TimescaleBits<'a, B> {
    pub(super) model: &'a mut Timescales,
    pub(super) raw: &'a mut B,
}
impl<B: Bits> Bits for TimescaleBits<'_, B> {
    fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
        let a = &mut self.model;
        let [short, long] = a.mass;
        if short + long == 0 {
            return self.raw.bit(p, expected);
        }
        let mid = if a.magnitude {
            2 * a.lo
        } else {
            (a.lo + a.hi) / 2
        };
        let s = a.short.frequency(a.lo, mid, a.hi, *p);
        let l = a.long.frequency(a.lo, mid, a.hi, *p);
        let total = (Q - short - long) * u64::from(*p) + short * s + long * l;
        let mut mixed = ((total + Q / 2) / Q).clamp(1, 4095) as u16;
        let bit = self.raw.bit(&mut mixed, expected);
        let (s, l, total) = if bit {
            a.lo = mid;
            (4096 - s, 4096 - l, 4096 * Q - total)
        } else {
            a.hi = mid;
            a.magnitude = false;
            (s, l, total)
        };
        // Reserve a positive base mass. Even an out-of-alphabet rank is decodable.
        a.mass[0] = (Q * short * s / total).min(Q - 1);
        a.mass[1] = (Q * long * l / total).min(Q - 1 - a.mass[0]);
        adapt(p, bit);
        bit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integer_frequencies_match_the_independent_rank_path_trace() {
        struct Trace(u64);
        impl Bits for Trace {
            fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
                self.0 = (self.0 ^ u64::from(*p)).wrapping_mul(0x100000001b3);
                expected
            }
        }
        for (profile, digest) in [
            (Profile::TimescaleChain, 0xc2ad20c06a8a92cb),
            (Profile::TimescaleSmooth, 0xdaafb2973f43842f),
            (Profile::TrustDiscount, 0x3e4262acb5b7b702),
            (Profile::TrustChain, 0xf130bf9ab70cbe9e),
            (Profile::TrustSmooth, 0x18fd447a9b0c6469),
        ] {
            let mut trace = Trace(0xcbf29ce484222325);
            let mut a = Timescales::new(profile);
            let mut order = std::array::from_fn(|i| i as u8);
            for i in 0..512 {
                let mut symbol = ((i / 9 + i % 5 * 11) % 37) as u8;
                if symbol == order[0] {
                    symbol = (symbol + 1) % 37;
                }
                let rank = order.iter().position(|&s| s == symbol).unwrap();
                let value = rank + usize::from(i == 0);
                let level = value.ilog2();
                let path = std::iter::repeat_n(true, level as usize)
                    .chain((level < 8).then_some(false))
                    .chain((0..level).rev().map(|b| (value >> b) & 1 != 0));
                a.begin(&order);
                for (j, bit) in path.enumerate() {
                    let mut p = (1 + (137 * i + 503 * j) % 4095) as u16;
                    if a.active {
                        TimescaleBits {
                            model: &mut a,
                            raw: &mut trace,
                        }
                        .bit(&mut p, bit);
                    } else {
                        trace.bit(&mut p, bit);
                    }
                }
                order[..=rank].rotate_right(1);
                a.end(symbol);
            }
            assert_eq!(trace.0, digest);
        }
    }
}
