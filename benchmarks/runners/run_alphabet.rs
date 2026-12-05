//! RFC 0131 local alphabet mixture. All state resets at a block boundary.
use super::{Bits, adapt};

const Q: u64 = 65536;

const RECIPROCAL: [u64; 65] = {
    let mut table = [0; 65];
    let mut n = 1;
    while n <= 64 {
        table[n] = (1_u64 << 32).div_ceil(n as u64);
        n += 1;
    }
    table
};

pub(super) struct RunAlphabet {
    ring: [u8; 64],
    counts: [u8; 256],
    cursor: usize,
    distinct: usize,
    weights: [u64; 256],
    front: usize,
    prefix: [u8; 65],
    low: usize,
    high: usize,
    magnitude: bool,
    active: bool,
    responsibility: u64,
}

impl RunAlphabet {
    pub(super) fn new() -> Self {
        Self {
            ring: [0; 64],
            counts: [0; 256],
            cursor: 0,
            distinct: 0,
            weights: [Q / 2; 256],
            front: 0,
            prefix: [0; 65],
            low: 1,
            high: 256,
            magnitude: true,
            active: false,
            responsibility: 0,
        }
    }

    pub(super) fn active(&self) -> bool {
        self.active
    }

    pub(super) fn begin(&mut self, order: &[u8; 256]) {
        self.front = usize::from(order[0]);
        self.active = self.distinct > 1;
        if !self.active {
            return;
        }
        // Every symbol still present in the ring precedes all absent symbols in MTF order.
        for (i, &symbol) in order[..self.distinct].iter().enumerate() {
            self.prefix[i + 1] = self.prefix[i] + self.counts[usize::from(symbol)];
        }
        self.low = 1;
        self.high = 256;
        self.magnitude = true;
        self.responsibility = 3 * self.weights[self.front] / 4;
    }

    pub(super) fn end(&mut self, symbol: u8) {
        if self.active {
            let w = &mut self.weights[self.front];
            let base_hot = Q * *w / (4 * Q - 3 * *w);
            let posterior = self.responsibility + (Q - self.responsibility) * base_hot / Q;
            *w = (31 * *w + 128 + 65280 * posterior / Q + 16) / 32;
        }
        self.active = false;
        let slot = self.cursor % 64;
        if self.cursor >= 64 {
            let count = &mut self.counts[usize::from(self.ring[slot])];
            *count -= 1;
            self.distinct -= usize::from(*count == 0);
        }
        self.ring[slot] = symbol;
        let count = &mut self.counts[usize::from(symbol)];
        self.distinct += usize::from(*count == 0);
        *count += 1;
        self.cursor += 1;
    }
}

pub(super) struct AlphabetBits<'a, B> {
    pub(super) model: &'a mut RunAlphabet,
    pub(super) raw: &'a mut B,
}

impl<B: Bits> Bits for AlphabetBits<'_, B> {
    fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
        let a = &mut self.model;
        if a.responsibility == 0 {
            return self.raw.bit(p, expected);
        }
        let mid = if a.magnitude {
            2 * a.low
        } else {
            (a.low + a.high) / 2
        };
        let cum = |index: usize| u64::from(a.prefix[index.min(a.distinct)]);
        let n = cum(a.high) - cum(a.low);
        if n == 0 {
            a.responsibility = 0;
            return self.raw.bit(p, expected);
        }
        let z = cum(mid) - cum(a.low);
        let v = a.responsibility;
        let d = Q * n;
        let m = (Q - v) * u64::from(*p) * n + 4096 * v * z;
        let x = (m + d / 2) >> 16;
        let mut mixed = ((x * RECIPROCAL[n as usize]) >> 32).clamp(1, 4095) as u16;
        let bit = self.raw.bit(&mut mixed, expected);
        let (h, c) = if bit {
            a.low = mid;
            (4096 * d - m, n - z)
        } else {
            a.magnitude = false;
            a.high = mid;
            (m, z)
        };
        a.responsibility = ((Q * 4096 * v * c + h / 2) / h).min(Q - 1);
        adapt(p, bit);
        bit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Observe;
    impl Bits for Observe {
        fn bit(&mut self, _: &mut u16, expected: bool) -> bool {
            expected
        }
    }

    #[test]
    fn integer_frequencies_match_the_independent_rank_path_trace() {
        struct Trace(u64);
        impl Bits for Trace {
            fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
                self.0 = (self.0 ^ u64::from(*p)).wrapping_mul(0x100000001b3);
                expected
            }
        }
        let mut trace = Trace(0xcbf29ce484222325);
        let mut a = RunAlphabet::new();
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
                if a.active() {
                    AlphabetBits {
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
        assert_eq!(trace.0, 0x64f1179f8336a134);
    }

    #[test]
    fn zero_mass_branch_recovers_the_base_prediction() {
        let mut a = RunAlphabet::new();
        for &s in b"ababa" {
            a.end(s);
        }
        let mut order = std::array::from_fn(|i| i as u8);
        order.swap(0, usize::from(b'a'));
        order.swap(1, usize::from(b'b'));
        a.begin(&order);
        let mut bits = AlphabetBits {
            model: &mut a,
            raw: &mut Observe,
        };
        assert!(bits.bit(&mut 2048, true));
        assert_eq!(bits.model.responsibility, 0);
        bits.model.end(b'c');
        assert!(!bits.model.active());
        assert_eq!(bits.model.distinct, 3);
    }
}
