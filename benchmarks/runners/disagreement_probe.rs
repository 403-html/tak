//! Offline scorer. The codec's regular build does not compile this module.
use super::{Bits, Calibrated, MAX_BLOCK, Profile, adapt, encode_runs};
use std::hint::black_box;
use std::time::Instant;

const LANES: usize = 2 * 4 * 4 * 4 * 3;
const SCALE: u32 = 4096;
const REPLAY_EVENTS: usize = 65536;

fn predict(w: u32, p: u32, q: u32) -> u32 {
    ((SCALE - w) * p + w * q + 2048) >> 12
}

fn posterior(w: u32, p: u32, q: u32) -> u32 {
    let mass = w * q;
    (4096u64 * u64::from(mass) / u64::from((4096 - w) * p + mass)) as u32
}

fn transition(v: u32) -> u32 {
    8 + ((4080 * v) >> 12)
}

fn likelihood(p: u32, bit: bool) -> u32 {
    if bit { SCALE - p } else { p }
}

#[derive(Default)]
struct Bucket {
    events: u64,
    loss: [f64; 6],
}

struct Probe {
    inputs: [u16; 3],
    support: usize,
    family: usize,
    winner: [usize; 2],
    recent_wins: Option<[[u32; 3]; 2]>,
    errors: [usize; 2],
    weights: Vec<[u32; 3]>,
    pooled: u32,
    buckets: [Bucket; 6],
    log_loss: Vec<f64>,
    sample: Vec<[u32; 3]>,
}

impl Bits for Probe {
    fn order_inputs(&mut self, freq: [u16; 3], support: usize, family: usize) {
        self.inputs = freq;
        self.support = support;
        self.family = family;
    }

    fn bit(&mut self, frequency: &mut u16, bit: bool) -> bool {
        let p = u32::from(*frequency);
        let q = u32::from(self.inputs[self.winner[self.family]]);
        let spread = self.inputs.iter().max().unwrap() - self.inputs.iter().min().unwrap();
        let band = match spread {
            0..=128 => 0,
            129..=511 => 1,
            _ => 2,
        };
        let confidence = (p.min(SCALE - p) as usize / 512).min(3);
        let lane = (((self.family * 4 + self.support) * 4 + confidence) * 4
            + self.errors[self.family])
            * 3
            + band;
        let w = &mut self.weights[lane];
        let estimates = [
            p,
            predict(2048, p, q),
            predict(self.pooled, p, q),
            predict(w[0], p, q),
            predict(w[1], p, q),
            predict(w[2], p, q),
        ];
        let bucket = &mut self.buckets[self.family * 3 + band];
        bucket.events += 1;
        for (sum, prediction) in bucket.loss.iter_mut().zip(estimates) {
            *sum += self.log_loss[likelihood(prediction, bit) as usize];
        }
        let a = likelihood(p, bit);
        let b = likelihood(q, bit);
        if self.sample.len() < REPLAY_EVENTS {
            self.sample.push([w[0], a, b]);
        }
        self.pooled = transition(posterior(self.pooled, a, b));
        w[0] = transition(posterior(w[0], a, b));
        w[1] = (31 * w[1] + transition(posterior(w[1], a, b)) + 16) / 32;
        let step = 32 * (b as i32 - a as i32) / likelihood(estimates[5], bit) as i32;
        w[2] = (w[2] as i32 + step).clamp(8, 4088) as u32;
        let mut winner = 0;
        for i in 1..3 {
            if likelihood(u32::from(self.inputs[i]), bit)
                > likelihood(u32::from(self.inputs[winner]), bit)
            {
                winner = i;
            }
        }
        if let Some(histories) = &mut self.recent_wins {
            let history = &mut histories[self.family];
            for (i, wins) in history.iter_mut().enumerate() {
                *wins = (*wins << 1) | u32::from(i == winner);
            }
            winner = 0;
            for i in 1..3 {
                if history[i].count_ones() > history[winner].count_ones() {
                    winner = i;
                }
            }
        }
        self.winner[self.family] = winner;
        self.errors[self.family] =
            (2 * self.errors[self.family] + usize::from(bit != (p < 2048))) & 3;
        adapt(frequency, bit);
        bit
    }
}

fn replay(sample: &[[u32; 3]]) {
    let table: Vec<_> = (0..=SCALE).map(transition).collect();
    let mut reference = None;
    for round in 0..6 {
        for pos in 0..3 {
            let mode = (round + pos) % 3;
            let mut cache = [([0; 3], 0); 1024];
            let mut hits = 0;
            let mut sum = 0u64;
            let start = Instant::now();
            for &key @ [w, a, b] in black_box(sample) {
                let v = match mode {
                    0 => transition(posterior(w, a, b)),
                    1 => table[posterior(w, a, b) as usize],
                    _ => {
                        let slot = &mut cache[((w * 31 + a) * 31 + b) as usize % 1024];
                        if slot.0 == key {
                            hits += 1;
                            slot.1
                        } else {
                            let value = transition(posterior(w, a, b));
                            *slot = (key, value);
                            value
                        }
                    }
                };
                sum += u64::from(v);
            }
            let ns = start.elapsed().as_nanos();
            assert_eq!(*reference.get_or_insert(sum), sum);
            println!(
                "replay\t{round}\t{mode}\t{}\t{hits}\t{ns}\t{sum}",
                sample.len()
            );
        }
    }
}

pub(super) fn run(path: &str, window: bool) -> Result<(), Box<dyn std::error::Error>> {
    if std::fs::metadata(path)?.len() > MAX_BLOCK as u64 {
        return Err("probe requires one sorted block".into());
    }
    let input = std::fs::read(path)?;
    let probe = Probe {
        inputs: [0; 3],
        support: 0,
        family: 0,
        winner: [0; 2],
        recent_wins: window.then_some([[0; 3]; 2]),
        errors: [0; 2],
        weights: vec![[2048; 3]; LANES],
        pooled: 2048,
        buckets: Default::default(),
        log_loss: (0..SCALE).map(|p| -(f64::from(p) / 4096.).log2()).collect(),
        sample: Vec::with_capacity(REPLAY_EVENTS),
    };
    let profile = Profile::OddsChain;
    let mut coder = Calibrated::new(probe, profile);
    encode_runs(&input, profile, None, &mut coder);
    for (i, b) in coder.raw.buckets.iter().enumerate() {
        print!("loss\t{}\t{}\t{}", i / 3, i % 3, b.events);
        for sum in b.loss {
            print!("\t{sum:.9}")
        }
        println!();
    }
    replay(&coder.raw.sample);
    Ok(())
}

enum HistorySelector {
    Recent,
    Pooled,
    Rotation(Vec<u8>),
    Split(Vec<u8>),
    Delayed([u32; 4]),
}

struct HistoryScore {
    weight_only: bool,
    selector: HistorySelector,
    family: usize,
    loss: [f64; 4],
    events: [u64; 4],
    costs: Vec<f64>,
}

impl HistoryScore {
    fn select(&mut self, family: usize, site: usize, recent: usize) -> usize {
        match &mut self.selector {
            HistorySelector::Recent => recent,
            HistorySelector::Split(rows) => (recent & 1) * 2 + usize::from(rows[site]),
            HistorySelector::Pooled => 0,
            HistorySelector::Rotation(rows) => {
                let w = &mut rows[site];
                let slot = *w;
                *w = (slot + 1) & 3;
                usize::from(slot)
            }
            HistorySelector::Delayed(register) => {
                register[family] = (register[family] << 1) | (recent as u32 & 1);
                ((register[family] >> 16) & 3) as usize
            }
        }
    }
}

impl Bits for HistoryScore {
    fn fine_history(&mut self, family: usize, group: usize, front: usize, recent: usize) -> usize {
        self.family = family;
        if self.weight_only {
            recent
        } else {
            self.select(family, group * 256 + front, recent)
        }
    }
    fn observe_site(&mut self, group: usize, front: usize, rare: bool) {
        if let HistorySelector::Split(rows) = &mut self.selector {
            rows[group * 256 + front] = u8::from(rare);
        }
    }
    fn weight_history(&mut self, family: usize, group: usize, recent: usize) -> usize {
        if self.weight_only {
            self.select(family, group, recent)
        } else {
            recent
        }
    }
    fn bit(&mut self, frequency: &mut u16, bit: bool) -> bool {
        self.loss[self.family] += self.costs[likelihood(u32::from(*frequency), bit) as usize];
        self.events[self.family] += 1;
        adapt(frequency, bit);
        bit
    }
}

pub(super) fn history_run(
    path: &str,
    mode: &str,
    weight_only: bool,
    smooth: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if std::fs::metadata(path)?.len() > MAX_BLOCK as u64 {
        return Err("expected one sorted block".into());
    }
    let selector = match mode {
        "recent" => HistorySelector::Recent,
        "pooled" => HistorySelector::Pooled,
        "split" if !weight_only => HistorySelector::Split(vec![0; 104 * 256]),
        "rotation" => HistorySelector::Rotation(vec![0; if weight_only { 104 } else { 104 * 256 }]),
        "delayed" => HistorySelector::Delayed([0; 4]),
        _ => return Err("unknown history selector".into()),
    };
    let score = HistoryScore {
        weight_only,
        selector,
        family: 0,
        loss: [0.; 4],
        events: [0; 4],
        costs: (0..SCALE).map(|p| -(f64::from(p) / 4096.).log2()).collect(),
    };
    let profile = if smooth {
        Profile::OddsSmooth
    } else {
        Profile::OddsChain
    };
    let mut coder = Calibrated::new(score, profile);
    encode_runs(&std::fs::read(path)?, profile, None, &mut coder);
    for f in 0..4 {
        println!(
            "history\t{mode}\t{f}\t{}\t{:.9}",
            coder.raw.events[f], coder.raw.loss[f]
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_observations_preserve_the_posterior_before_transition() {
        for w in 8..=4088 {
            for p in [1, 23, 2048, 4095] {
                assert_eq!(predict(w, p, p), p);
                assert_eq!(posterior(w, p, p), w);
            }
            assert!((8..=4088).contains(&transition(w)));
        }
    }

    #[test]
    fn contraction_matches_two_explicit_state_masses() {
        for w in [8, 1024, 2048, 3072, 4088] {
            for (p, q) in [(1, 4095), (4095, 1), (1024, 3072)] {
                let left = u64::from((4096 - w) * p);
                let right = u64::from(w * q);
                assert_eq!(u64::from(predict(w, p, q)), (left + right + 2048) / 4096);
                assert_eq!(u64::from(posterior(w, p, q)), 4096 * right / (left + right));
            }
        }
    }
    #[test]
    fn delayed_history_counts_family_visits_and_rotation_counts_site_visits() {
        let mut scorer = HistoryScore {
            weight_only: false,
            selector: HistorySelector::Delayed([0; 4]),
            family: 0,
            events: [0; 4],
            loss: [0.; 4],
            costs: Vec::new(),
        };
        for visit in 0..20 {
            let recent = [1, 3, 2, 0][visit % 4];
            let slot = scorer.fine_history(0, 0, 65, recent);
            assert_eq!(
                slot,
                if visit < 16 {
                    0
                } else {
                    [1, 3, 2, 0][visit - 16]
                }
            );
            assert_eq!(scorer.fine_history(1, 26, 65, 0), 0);
        }
        scorer.selector = HistorySelector::Split(vec![0; 104 * 256]);
        assert_eq!(scorer.fine_history(0, 0, 65, 3), 2);
        scorer.observe_site(0, 65, true);
        assert_eq!(scorer.fine_history(0, 0, 66, 0), 0);
        assert_eq!(scorer.fine_history(1, 26, 65, 0), 0);
        assert_eq!(scorer.fine_history(0, 0, 65, 0), 1);
        scorer.observe_site(0, 65, false);
        assert_eq!(scorer.fine_history(0, 0, 65, 1), 2);
        scorer.selector = HistorySelector::Rotation(vec![0; 104 * 256]);
        for visit in 0..9 {
            assert_eq!(scorer.fine_history(0, 0, 65, 3), visit % 4);
        }
        assert_eq!(scorer.fine_history(0, 0, 66, 3), 0);
    }
    #[test]
    fn weight_rotation_preserves_the_fine_slot_and_counts_each_decision_once() {
        let mut scorer = HistoryScore {
            weight_only: true,
            selector: HistorySelector::Rotation(vec![0; 104]),
            family: 0,
            loss: [0.; 4],
            events: [0; 4],
            costs: Vec::new(),
        };
        for visit in 0..9 {
            assert_eq!(scorer.weight_history(1, 26, 2), visit % 4);
            assert_eq!(scorer.fine_history(1, 26, visit, 2), 2);
        }
        assert_eq!(scorer.weight_history(1, 27, 2), 0);
    }
}
