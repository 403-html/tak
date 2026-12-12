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

// Each row stores cold-short, cold-long, hot-short and hot-long mass.
struct Joint {
    lanes: Vec<[u64; 4]>,
    base: [u64; 4],
    project: bool,
}

impl Joint {
    fn begin(&mut self, front: usize, n: u64, d: u64) -> [u64; 2] {
        self.base = self.lanes[front % self.lanes.len()];
        let short = 3 * self.base[2] * n / (4 * (n + d));
        let long = 3 * self.base[3] / 4;
        self.base[2] -= short;
        self.base[3] -= long;
        [short, long]
    }

    fn end(&mut self, front: usize, local: [u64; 2]) {
        let index = front % self.lanes.len();
        let lane = &mut self.lanes[index];
        let old_hot = lane[2] + lane[3];
        let prior: u64 = self.base.iter().sum();
        let rest = Q - local[0] - local[1];
        // Differences of cumulative shares sum to rest, even at the endpoints.
        let mut sum = 0;
        let mut assigned = 0;
        for (cell, prior_cell) in lane.iter_mut().zip(self.base) {
            sum += prior_cell;
            let cumulative = rest * sum / prior;
            *cell = cumulative - assigned;
            assigned = cumulative;
        }
        lane[2] += local[0];
        lane[3] += local[1];
        for (a, b) in [(0, 1), (2, 3), (0, 2), (1, 3)] {
            let sum = lane[a] + lane[b];
            lane[a] = (511 * lane[a] + lane[b] + 256) / 512;
            lane[b] = sum - lane[a];
        }
        let hot = lane[2] + lane[3];
        let long = lane[1] + lane[3];
        let target = (31 * old_hot + hot + 16) / 32;
        let both = if self.project {
            (target * long + Q / 2) / Q
        } else if target > hot {
            lane[3] + ((target - hot) * lane[1] + (Q - hot) / 2) / (Q - hot)
        } else if target < hot {
            lane[3] - ((hot - target) * lane[3] + hot / 2) / hot
        } else {
            lane[3]
        };
        *lane = [Q - target - (long - both), long - both, target - both, both];
    }
}

mod successor;

pub(super) struct Timescales {
    successor: Option<Box<successor::Cache>>,
    short: Counts<16>,
    long: Counts<256>,
    joint: Option<Box<Joint>>,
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
            successor: match profile {
                Profile::MixJoint
                | Profile::MixProduct
                | Profile::ExtendedChain
                | Profile::ExtendedSmooth => Some(Box::new(successor::Cache::new(
                    matches!(profile, Profile::ExtendedSmooth),
                    4096,
                ))),
                Profile::SuccessorChain | Profile::SuccessorSmooth => Some(Box::new(
                    successor::Cache::new(matches!(profile, Profile::SuccessorSmooth), 256),
                )),
                _ => None,
            },
            short: Counts::new(),
            long: Counts::new(),
            joint: matches!(
                profile,
                Profile::MixJoint
                    | Profile::MixProduct
                    | Profile::ExtendedChain
                    | Profile::ExtendedSmooth
                    | Profile::SuccessorChain
                    | Profile::SuccessorSmooth
                    | Profile::PooledJoint
                    | Profile::PooledProduct
                    | Profile::JointTable
                    | Profile::JointProduct
            )
            .then(|| {
                Box::new(Joint {
                    lanes: vec![
                        [Q / 4; 4];
                        if matches!(
                            profile,
                            Profile::MixJoint
                                | Profile::MixProduct
                                | Profile::ExtendedChain
                                | Profile::ExtendedSmooth
                                | Profile::SuccessorChain
                                | Profile::SuccessorSmooth
                                | Profile::PooledJoint
                                | Profile::PooledProduct
                        ) {
                            1
                        } else {
                            256
                        }
                    ],
                    base: [0; 4],
                    project: matches!(
                        profile,
                        Profile::MixProduct | Profile::JointProduct | Profile::PooledProduct
                    ),
                })
            }),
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
        if let Some(joint) = &mut self.joint {
            let count = self.short.counts[self.front];
            self.mass = joint.begin(
                self.front,
                self.short.cursor.min(16) as u64 - u64::from(count),
                self.short.distinct as u64 - u64::from(count != 0),
            );
        } else if self.discount {
            let count = self.short.counts[self.front];
            let n = self.short.cursor.min(16) as u64 - u64::from(count);
            let d = self.short.distinct as u64 - u64::from(count != 0);
            let base = Q - self.mass[0] - self.mass[1];
            self.mass[0] = self.mass[0] * n / (n + d);
            self.base_split = [base, Q - self.mass[0] - self.mass[1]];
        }
        if let Some(cache) = &mut self.successor {
            cache.begin(order, self.long.distinct, self.mass[1]);
        }
        self.lo = 1;
        self.hi = 256;
        self.magnitude = true;
        self.short.begin(order);
        self.long.begin(order);
    }
    pub(super) fn end(&mut self, symbol: u8) {
        if let Some(joint) = self.joint.as_mut().filter(|_| self.active) {
            joint.end(self.front, self.mass);
        } else if self.active {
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
        if let Some(cache) = &mut self.successor {
            cache.end(symbol, self.active, self.mass[1]);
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
        let (conditional, c) = a.successor.as_ref().map_or((0, 0), |cache| {
            (cache.mass, cache.frequency(a.lo, mid, a.hi, *p))
        });
        let total = (Q - short - long) * u64::from(*p)
            + short * s
            + (long - conditional) * l
            + conditional * c;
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
        a.mass[1] = (Q * (long - conditional) * l / total).min(Q - 1 - a.mass[0]);
        if let Some(cache) = &mut a.successor {
            let observed = if bit { 4096 - c } else { c };
            cache.mass = (Q * conditional * observed / total).min(Q - 1 - a.mass[0] - a.mass[1]);
            a.mass[1] += cache.mass;
        }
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
            (Profile::JointTable, 0x784db05664fbe05b),
            (Profile::JointProduct, 0x34534ad6c5b4124a),
            (Profile::PooledJoint, 0xbaeef9e0cd2c1030),
            (Profile::ExtendedChain, 0x49b74b8fbac1bc03),
            (Profile::ExtendedSmooth, 0x52e11e1e77451c55),
            (Profile::SuccessorChain, 0x30381aa360d98046),
            (Profile::SuccessorSmooth, 0x16c0d7b445221bcb),
            (Profile::PooledProduct, 0xb3963585a275ca4a),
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
