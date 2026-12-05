//! Offline full-rank likelihood-ratio experiments from RFCs 0126–0130.
use super::{Bits, Calibrated, MAX_BLOCK, Profile, adapt, encode_runs};
const RUN_RING: usize = 1 << 20;
const RUN_SLOTS: usize = 1 << 18;

struct RunMatch {
    symbols: Vec<u8>,
    positions: Vec<(u32, u32)>,
    cursor: u32,
    key: u32,
    source: Option<u32>,
    streak: usize,
    extend: bool,
    track_streak: bool,
}

impl RunMatch {
    fn new(extend: bool, track_streak: bool) -> Self {
        Self {
            symbols: vec![0; RUN_RING],
            positions: vec![(0, u32::MAX); RUN_SLOTS],
            cursor: 0,
            key: 0,
            source: None,
            streak: 0,
            extend,
            track_streak,
        }
    }

    fn predict(&mut self) -> Option<u8> {
        if self.cursor < 4 {
            return None;
        }
        let index = (self.key.wrapping_mul(2654435761) >> 14) as usize;
        let entry = &mut self.positions[index];
        if self.source.is_none()
            && entry.0 == self.key
            && entry.1 < self.cursor
            && self.cursor - entry.1 <= RUN_RING as u32
        {
            self.source = Some(entry.1);
        }
        *entry = (self.key, self.cursor);
        self.source.map(|p| self.symbols[p as usize % RUN_RING])
    }

    fn observe(&mut self, symbol: u8) {
        let hit = self
            .source
            .is_some_and(|p| self.symbols[p as usize % RUN_RING] == symbol);
        if self.extend && hit {
            self.source = self.source.map(|p| p + 1);
        } else {
            self.source = None;
        }
        self.streak = if hit && self.track_streak {
            (self.streak + 1).min(3)
        } else {
            0
        };
        self.symbols[self.cursor as usize % RUN_RING] = symbol;
        self.key = (self.key << 8) | u32::from(symbol);
        self.cursor += 1;
    }
}

struct LocalAlphabet {
    ring: [u8; 64],
    counts: [u8; 256],
    cursor: usize,
}

impl LocalAlphabet {
    fn observe(&mut self, symbol: u8) {
        let slot = self.cursor % 64;
        if self.cursor >= 64 {
            self.counts[usize::from(self.ring[slot])] -= 1;
        }
        self.ring[slot] = symbol;
        self.counts[usize::from(symbol)] += 1;
        self.cursor += 1;
    }
}

enum Source {
    Pair(Vec<Option<u8>>),
    Match {
        matcher: RunMatch,
        candidate: Option<u8>,
    },
    Alphabet(Box<LocalAlphabet>),
}

struct SuccessorScore {
    source: Source,
    rates: Option<[f64; 4]>,
    scalar_excess: f64,
    weights: Vec<[f64; 2]>,
    site: Option<usize>,
    probability: f64,
    visits: u64,
    hits: u64,
    excess_bits: [f64; 3],
}

impl Bits for SuccessorScore {
    fn begin_rank(&mut self, front: u8, older: u8, first: bool) {
        let front = usize::from(front);
        self.site = match &mut self.source {
            Source::Pair(_) => (!first).then_some(front * 256 + usize::from(older)),
            Source::Match { matcher, candidate } => {
                *candidate = matcher.predict();
                candidate.map(|_| matcher.streak)
            }
            Source::Alphabet(a) => {
                (a.cursor.min(64) > usize::from(a.counts[front])).then_some(front)
            }
        };
        self.probability = 1.0;
    }

    fn bit(&mut self, frequency: &mut u16, bit: bool) -> bool {
        if self.site.is_some() {
            self.probability *=
                f64::from(if bit { 4096 - *frequency } else { *frequency }) / 4096.0;
        }
        adapt(frequency, bit);
        bit
    }

    fn end_rank(&mut self, symbol: u8) {
        let point_mass = |s: u8| f64::from(u8::from(s == symbol));
        let mass = match &mut self.source {
            Source::Pair(last) => self
                .site
                .and_then(|site| last[site].replace(symbol))
                .map(point_mass),
            Source::Match { matcher, candidate } => {
                matcher.observe(symbol);
                candidate.take().map(point_mass)
            }
            Source::Alphabet(a) => {
                let p = self.site.map(|front| {
                    f64::from(a.counts[usize::from(symbol)])
                        / (a.cursor.min(64) - usize::from(a.counts[front])) as f64
                });
                a.observe(symbol);
                p
            }
        };
        let (Some(site), Some(mass)) = (self.site.take(), mass) else {
            return;
        };
        self.visits += 1;
        self.hits += u64::from(mass > 0.0);
        let copied = mass / self.probability;
        let (cold, hot) = if let Some(rates) = &mut self.rates {
            let a = rates[site];
            let ratio = |rate: f64| (1.0 - rate) + rate * copied;
            self.scalar_excess -= ratio(a).log2();
            rates[site] =
                ((63.0 * a + a * copied / ratio(a)) / 64.0).clamp(1.0 / 4096.0, 4095.0 / 4096.0);
            (ratio(a / 4.0), ratio((4.0 * a).min(4095.0 / 4096.0)))
        } else if !matches!(self.source, Source::Pair(_)) {
            (1.0, (1.0 + 3.0 * copied) / 4.0)
        } else {
            ((63.0 + copied) / 64.0, (1.0 + copied) / 2.0)
        };
        let weights = &mut self.weights[site];
        for (i, w) in [weights[0], weights[1], 0.5].into_iter().enumerate() {
            let ratio = (1.0 - w) * cold + w * hot;
            self.excess_bits[i] -= ratio.log2();
            let next = (1.0 + 510.0 * w * hot / ratio) / 512.0;
            match i {
                0 => weights[0] = next,
                1 => weights[1] = (31.0 * w + next) / 32.0,
                _ => {}
            }
        }
    }
}

pub(super) fn run(path: &str, mode: &str) -> Result<(), Box<dyn std::error::Error>> {
    if std::fs::metadata(path)?.len() > MAX_BLOCK as u64 {
        return Err("expected one sorted block".into());
    }
    let (source, lanes) = match mode {
        "successor" => (Source::Pair(vec![None; 65536]), 65536),
        "lookup" | "lookup-streak" | "extend" | "calibrated" => (
            Source::Match {
                matcher: RunMatch::new(matches!(mode, "extend" | "calibrated"), mode != "lookup"),
                candidate: None,
            },
            4,
        ),
        "alphabet" => (
            Source::Alphabet(Box::new(LocalAlphabet {
                ring: [0; 64],
                counts: [0; 256],
                cursor: 0,
            })),
            256,
        ),
        _ => return Err("unsupported rank probe".into()),
    };
    let calibrated = mode == "calibrated";
    let score = SuccessorScore {
        source,
        rates: calibrated.then_some([0.125; 4]),
        scalar_excess: 0.0,
        weights: vec![[0.5; 2]; lanes],
        site: None,
        probability: 1.0,
        visits: 0,
        hits: 0,
        excess_bits: [0.0; 3],
    };
    let profile = Profile::RunSiteChain;
    let mut coder = Calibrated::new(score, profile);
    encode_runs(&std::fs::read(path)?, profile, None, &mut coder);
    let s = coder.raw;
    println!(
        "successor\t{}\t{}\t{:.9}\t{:.9}\t{:.9}",
        s.visits, s.hits, s.excess_bits[0], s.excess_bits[1], s.excess_bits[2]
    );
    if calibrated {
        println!("scalar\t{:.9}", s.scalar_excess);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuation_reads_history_before_overwriting_the_ring() {
        let mut m = RunMatch::new(true, true);
        for &s in b"abcdxabcd" {
            assert_eq!(m.predict(), None);
            m.observe(s);
        }
        assert_eq!(m.predict(), Some(b'x'));
        m.observe(b'x');
        assert_eq!(m.streak, 1);
        assert_eq!(m.predict(), Some(b'a'));
        m.observe(b'y');
        assert_eq!(m.streak, 0);
        assert_eq!(m.source, None);
    }

    #[test]
    fn alphabet_evicts_the_oldest_occurrence() {
        let mut a = LocalAlphabet {
            counts: [0; 256],
            ring: [0; 64],
            cursor: 0,
        };
        for s in 0..64 {
            a.observe(s);
        }
        a.observe(63);
        assert_eq!(a.counts[0], 0);
        assert_eq!(a.counts[63], 2);
        assert_eq!(a.counts.iter().map(|&n| usize::from(n)).sum::<usize>(), 64);
    }
}
