//! RFC 0154. Estimate the long-window distribution conditioned on the front byte.
use super::Q;

pub(super) struct Cache {
    counts: Vec<u16>,
    totals: [u16; 256],
    diversity: [u16; 256],
    history: Vec<u16>,
    visits: usize,
    previous: Option<u8>,
    prefix: [u16; 257],
    used: usize,
    trust: u64,
    backoff: u64,
    pub(super) mass: u64,
    smooth: bool,
}

impl Cache {
    pub(super) fn new(smooth: bool, capacity: usize) -> Self {
        Self {
            counts: vec![0; 65536],
            totals: [0; 256],
            diversity: [0; 256],
            history: vec![0; capacity],
            visits: 0,
            previous: None,
            prefix: [0; 257],
            used: 0,
            trust: Q / 2,
            backoff: 0,
            mass: 0,
            smooth,
        }
    }
    pub(super) fn begin(&mut self, order: &[u8; 256], used: usize, long: u64) {
        let front = usize::from(order[0]);
        let n = u64::from(self.totals[front]);
        let d = u64::from(self.diversity[front]);
        self.mass = if n == 0 {
            0
        } else {
            long * self.trust * n / (Q * (n + d))
        };
        self.backoff = if long == self.mass {
            self.trust
        } else {
            (long * self.trust - Q * self.mass) / (long - self.mass)
        };
        // Older transitions can predict ranks outside the 256-run alphabet.
        self.used = if self.history.len() > 256 {
            order.len()
        } else {
            used
        };
        if self.mass != 0 {
            let row = &self.counts[front * 256..(front + 1) * 256];
            for (i, &byte) in order[..self.used].iter().enumerate() {
                self.prefix[i + 1] = self.prefix[i] + row[usize::from(byte)];
                if self.prefix[i + 1] == self.totals[front] {
                    self.used = i + 1;
                    break;
                }
            }
        }
    }
    pub(super) fn frequency(&self, lo: usize, mid: usize, hi: usize, base: u16) -> u64 {
        if self.mass == 0 {
            return u64::from(base);
        }
        let start = self.prefix[lo.min(self.used)];
        let n = u64::from(self.prefix[hi.min(self.used)] - start);
        if n == 0 {
            return u64::from(base);
        }
        let z = u64::from(self.prefix[mid.min(self.used)] - start);
        (4096 * z + n / 2) / n
    }
    pub(super) fn end(&mut self, symbol: u8, active: bool, long: u64) {
        if active {
            let posterior =
                self.mass + ((long - self.mass) * self.backoff + (Q - long) * self.trust) / Q;
            let next = 128 + 65280 * posterior / Q;
            self.trust = if self.smooth {
                (31 * self.trust + next + 16) / 32
            } else {
                next
            };
        }
        if let Some(front) = self.previous.replace(symbol) {
            let key = u16::from_be_bytes([front, symbol]);
            let slot = self.visits % self.history.len();
            if self.visits >= self.history.len() {
                let old = usize::from(self.history[slot]);
                self.counts[old] -= 1;
                self.totals[old / 256] -= 1;
                self.diversity[old / 256] -= u16::from(self.counts[old] == 0);
            }
            self.history[slot] = key;
            self.diversity[usize::from(front)] += u16::from(self.counts[usize::from(key)] == 0);
            self.totals[usize::from(front)] += 1;
            self.counts[usize::from(key)] += 1;
            self.visits += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extended_window_keeps_older_successors_until_eviction() {
        let mut cache = Cache::new(false, 4096);
        cache.end(0, false, 0);
        cache.end(255, false, 0);
        for i in 1..4096 {
            cache.end(1 + (i % 2) as u8, false, 0);
        }
        let order = std::array::from_fn(|i| i as u8);
        cache.begin(&order, 3, Q / 2);
        assert_eq!(cache.mass, Q / 8);
        assert_eq!(cache.frequency(1, 128, 256, 2048), 0);
        cache.end(0, false, 0);
        cache.begin(&order, 3, Q / 2);
        assert_eq!(cache.mass, 0);
        assert_eq!(cache.frequency(1, 128, 256, 2048), 2048);
    }
}
