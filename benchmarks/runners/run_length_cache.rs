//! RFC 0145. Predict a run length from earlier occurrences of its byte.
use super::{Bits, adapt};

const Q: u64 = 65536;

#[derive(Clone, Copy)]
struct History {
    ring: [usize; 16],
    visits: usize,
    hot: u64,
}

pub(super) struct LengthCache {
    history: Box<[History; 256]>,
    symbol: usize,
    samples: [usize; 16],
    count: usize,
    lo: usize,
    hi: usize,
    limit: usize,
    magnitude: bool,
    initial: u64,
    mass: u64,
    pub(super) active: bool,
}

impl LengthCache {
    pub(super) fn new() -> Self {
        Self {
            history: Box::new(
                [History {
                    ring: [0; 16],
                    visits: 0,
                    hot: Q / 2,
                }; 256],
            ),
            symbol: 0,
            samples: [0; 16],
            count: 0,
            lo: 1,
            hi: 2,
            limit: 0,
            magnitude: true,
            initial: 0,
            mass: 0,
            active: false,
        }
    }

    pub(super) fn begin(&mut self, symbol: u8, cap: usize) {
        self.symbol = usize::from(symbol);
        let lane = &self.history[self.symbol];
        self.samples = lane.ring;
        self.count = lane.visits.min(16);
        let values = &mut self.samples[..self.count];
        values.sort_unstable();
        let distinct =
            usize::from(!values.is_empty()) + values.windows(2).filter(|v| v[0] != v[1]).count();
        self.initial = if values.is_empty() {
            0
        } else {
            3 * lane.hot * self.count as u64 / (4 * (self.count + distinct) as u64)
        };
        self.mass = self.initial;
        self.lo = 1;
        self.limit = 1 << cap;
        self.hi = 2 * self.limit;
        self.magnitude = true;
        self.active = true;
    }

    pub(super) fn end(&mut self, length: usize) {
        let lane = &mut self.history[self.symbol];
        let base_hot = Q * (lane.hot - self.initial) / (Q - self.initial);
        let posterior = self.mass + (Q - self.mass) * base_hot / Q;
        let next = 128 + 65280 * posterior / Q;
        lane.hot = (31 * lane.hot + next + 16) / 32;
        lane.ring[lane.visits % 16] = length;
        lane.visits += 1;
        self.active = false;
    }
}

pub(super) struct LengthBits<'a, B> {
    pub(super) model: &'a mut LengthCache,
    pub(super) raw: &'a mut B,
}

impl<B: Bits> Bits for LengthBits<'_, B> {
    fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
        let m = &mut self.model;
        if m.mass == 0 || m.count == 0 {
            m.mass = 0;
            return self.raw.bit(p, expected);
        }
        let mid = if m.magnitude {
            2 * m.lo
        } else {
            (m.lo + m.hi) / 2
        };
        let zeros = m.samples[..m.count].partition_point(|&x| x < mid);
        let n = m.count as u64;
        let total = (Q - m.mass) * u64::from(*p) * n + 4096 * m.mass * zeros as u64;
        let mut mixed = ((total + Q * n / 2) / (Q * n)).clamp(1, 4095) as u16;
        let bit = self.raw.bit(&mut mixed, expected);
        let observed = if bit {
            m.lo = mid;
            if m.lo == m.limit {
                m.magnitude = false;
            }
            m.samples.copy_within(zeros..m.count, 0);
            m.count -= zeros;
            4096 * Q * n - total
        } else {
            m.magnitude = false;
            m.hi = mid;
            m.count = zeros;
            total
        };
        m.mass = (4096 * Q * m.mass * m.count as u64 / observed).min(Q - 1);
        adapt(p, bit);
        bit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_length_frequencies_match_enumerated_paths() {
        struct Trace(u64);
        impl Bits for Trace {
            fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
                self.0 = (self.0 ^ u64::from(*p)).wrapping_mul(0x100000001b3);
                expected
            }
        }
        let mut model = LengthCache::new();
        let mut trace = Trace(0xcbf29ce484222325);
        for i in 0..512usize {
            let length = 1 + ((i % 13).pow(2) + 11 * (i / 31)) % 127;
            model.begin((i % 3) as u8, 6);
            let level = length.ilog2();
            let path = std::iter::repeat_n(true, level as usize)
                .chain((level < 6).then_some(false))
                .chain((0..level).rev().map(|j| (length >> j) & 1 != 0));
            for (j, bit) in path.enumerate() {
                let mut p = (1 + (137 * i + 503 * j) % 4095) as u16;
                LengthBits {
                    model: &mut model,
                    raw: &mut trace,
                }
                .bit(&mut p, bit);
            }
            model.end(length);
        }
        assert_eq!(trace.0, 0xbef7c41de1a34676);
    }
}
