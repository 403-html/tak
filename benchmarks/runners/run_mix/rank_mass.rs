//! RFC 0171. Split the support of each predictor over the live MTF ranks.
use super::{Bits, estimate, logistic, train};
mod switch;
use switch::Switch;

const WINDOWS: [usize; 8] = [4, 16, 64, 256, 1024, 4096, 16384, 65536];
const MASK: usize = 65535;
const WIDTH: usize = 52;
// RFC 0297. Four histories have byte keys, four add a four-bit suffix.
const ROWS: usize = 4 * 256 + 4 * 4096;
const fn context_base(history: usize) -> usize {
    if history < 4 {
        history * 256
    } else {
        1024 + (history - 4) * 4096
    }
}

pub(super) struct RankMass {
    switch: Option<Box<Switch>>,
    weights: Vec<[i32; WIDTH]>,
    order: [u8; 256],
    visits: [[usize; 4]; 256],
    ring: Vec<u8>,
    runs: usize,
    freq: [[u32; 8]; 256],
    pairs: Vec<[u32; 4]>,
    pair_total: [[u32; 4]; 256],
    contexts: [usize; 8],
    conditional: Vec<u32>,
    totals: Vec<u32>,
    lo: usize,
    hi: usize,
    remaining: [u32; 20],
}

impl RankMass {
    pub(super) fn new(switch: bool) -> Self {
        let mut row = [0; WIDTH];
        row[0] = 65536;
        Self {
            switch: switch.then(|| Box::new(Switch::new())),
            weights: vec![row; 32],
            order: std::array::from_fn(|i| i as u8),
            visits: [[0; 4]; 256],
            ring: vec![0; MASK + 1],
            runs: 0,
            freq: [[0; 8]; 256],
            pairs: vec![[0; 4]; 65536],
            pair_total: [[0; 4]; 256],
            contexts: std::array::from_fn(context_base),
            conditional: vec![0; ROWS * 256],
            totals: vec![0; ROWS],
            lo: 1,
            hi: 256,
            remaining: [0; 20],
        }
    }

    pub(super) fn observe(&mut self, rank: usize, symbol: u8, len: usize) {
        let s = symbol as usize;
        let f = self.order[0] as usize;
        for (i, n) in [64, 1024, 32768, usize::MAX].into_iter().enumerate() {
            if self.runs > 0 {
                self.pairs[f * 256 + s][i] += 1;
                self.pair_total[f][i] += 1;
            }
            if self.runs > n {
                let old = self.ring[(self.runs - n - 1) & MASK] as usize;
                let next = self.ring[(self.runs - n) & MASK] as usize;
                self.pairs[old * 256 + next][i] -= 1;
                self.pair_total[old][i] -= 1;
            }
        }
        // The first observation trains the all-zero initial contexts.
        for &key in &self.contexts {
            self.conditional[256 * key + s] += 1;
            self.totals[key] += 1;
        }
        let g = rank.max(1).ilog2().min(3) as usize * 4 + len.ilog2().min(3) as usize;
        let keys = [
            f,
            self.order[1] as usize,
            self.order[2] as usize,
            self.order[3] as usize,
            s * 16 + g,
            f * 16 + g,
            s * 16 + (f >> 4),
            s * 16 + (f & 15),
        ];
        self.contexts = std::array::from_fn(|i| context_base(i) + keys[i]);
        if let Some(model) = &mut self.switch {
            model.observe(s, len);
        }
        self.visits[s].rotate_right(1);
        self.visits[s][0] = self.runs + 1;
        self.order.copy_within(..rank, 1);
        self.order[0] = symbol;
        for (i, n) in WINDOWS.into_iter().enumerate() {
            if self.runs >= n {
                self.freq[self.ring[(self.runs - n) & MASK] as usize][i] -= 1;
            }
            self.freq[s][i] += 1;
        }
        self.ring[self.runs & MASK] = symbol;
        self.runs += 1;
        // The current symbol cannot start the next run. Adjacent pairs
        // already exclude this diagonal. Other histories may contain it.
        self.lo = 1;
        self.hi = 256;
        self.remaining[8..12].copy_from_slice(&self.pair_total[s]);
        for (i, n) in WINDOWS.into_iter().enumerate() {
            self.remaining[i] = n.min(self.runs) as u32 - self.freq[s][i];
            let key = self.contexts[i];
            self.remaining[12 + i] = self.totals[key] - self.conditional[256 * key + s];
        }
    }

    fn left(&self, mid: usize) -> [u32; 20] {
        let mut result = [0; 20];
        let f = self.order[0] as usize;
        for &symbol in &self.order[self.lo..mid] {
            let s = symbol as usize;
            for i in 0..8 {
                result[i] += self.freq[s][i];
                result[12 + i] += self.conditional[256 * self.contexts[i] + s];
            }
            for i in 0..4 {
                result[8 + i] += self.pairs[256 * f + s][i];
            }
        }
        result
    }

    pub(super) fn predict(
        &mut self,
        raw: &mut impl Bits,
        expected: bool,
        site: [usize; 5],
        split: [usize; 3],
        base: [i32; 20],
        log: &[i32],
        inv: &[u16],
    ) -> bool {
        let [tag, f, o, t, _] = site;
        let [a, b, d] = if tag < 512 { split } else { [f, o, 0] };
        let age = |s: usize, k: usize| (1 + self.runs - self.visits[s][k]).ilog2() as i32;
        let mut x = [0; WIDTH];
        x[..20].copy_from_slice(&base);
        for k in 0..4 {
            x[40 + k] = 128 * (age(b, k) - age(a, k));
        }
        x[44..].copy_from_slice(
            &[
                age(t, 0) - age(o, 0),
                age(f, 1) - age(f, 0),
                age(o, 1) - age(o, 0),
                age(t, 1) - age(t, 0),
                age(f, 3) - age(f, 1),
                age(o, 3) - age(o, 1),
                age(b, 1) - age(b, 0),
                age(a, 1) - age(a, 0),
            ]
            .map(|v| 128 * v),
        );
        let group = match tag {
            0..256 => tag.min(7),
            256..512 => 8 + d.min(7),
            _ => 8 * (tag / 256) + (tag % 256).min(7),
        };
        let rank = tag < 512 && self.runs != 0;
        // Invalid all-one magnitudes can reach an empty interval.
        // Leave it empty until the outer rank validator rejects the code.
        let mid = if tag < 256 {
            (2 * self.lo).min(self.hi)
        } else {
            (self.lo + self.hi) / 2
        };
        let left = if rank { self.left(mid) } else { [0; 20] };
        if rank {
            for i in 0..20 {
                let odds = (4096 * u64::from(left[i]) + 2048) / (u64::from(self.remaining[i]) + 1);
                x[i + 20] = log[odds as usize] / 2;
            }
        }
        let bit = if let Some(model) = &mut self.switch {
            let q = estimate(&self.weights[group], &x, inv);
            let bit = model.code(raw, expected, site, [a, b], group, &x, q, inv);
            train(&mut self.weights[group], &x, q, bit);
            bit
        } else {
            logistic(raw, expected, x, &mut self.weights[group], inv)
        };
        if !rank {
            return bit;
        }
        if bit {
            self.lo = mid;
            for (n, v) in self.remaining.iter_mut().zip(left) {
                *n -= v;
            }
        } else {
            self.hi = mid;
            self.remaining = left;
        }
        bit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disjoint_context_rows_include_first_and_last_keys() {
        let mut m = RankMass::new(true);
        let mut end = 0;
        for i in 0..8 {
            assert_eq!(m.contexts[i], end);
            end += if i < 4 { 256 } else { 4096 };
        }
        assert_eq!(end, m.totals.len());
        assert_eq!(256 * end, m.conditional.len());

        // The first observation trains eight distinct zero-key rows.
        m.observe(255, 255, 8);
        for i in 0..8 {
            let row = context_base(i);
            assert_eq!(m.totals[row], 1);
            assert_eq!(m.conditional[256 * row + 255], 1);
        }
        assert_eq!(m.contexts[4], context_base(5) - 1);
        m.observe(1, 0, 1);
        assert_eq!(m.totals[context_base(5) - 1], 1);
        assert_eq!(m.totals[context_base(5)], 1);
    }

    #[test]
    fn interval_totals_survive_ring_wrap() {
        let mut m = RankMass::new(false);
        for i in 0..=70000 {
            let rank = 1 + (i * 137) % 255;
            m.observe(rank, m.order[rank], i % 17 + 1);
            if i % 1024 == 0 || i >= 69999 {
                assert_eq!(m.left(256), m.remaining);
                for (j, &n) in WINDOWS.iter().enumerate() {
                    assert_eq!(
                        m.freq.iter().map(|r| r[j]).sum::<u32>() as usize,
                        n.min(i + 1)
                    );
                }
            }
        }
    }
}
