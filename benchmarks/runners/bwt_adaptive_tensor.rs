//! Integer prequential scorer for RFC 0107. Input words come from trace-rank.

use std::io::{BufReader, Read};

const RANK: usize = 4;
const Q: u64 = 1 << 20;
const CREDIT: u32 = 256;

struct Categorical<const N: usize> {
    counts: Vec<u32>,
    total: u32,
}

impl<const N: usize> Categorical<N> {
    fn new() -> Self {
        Self {
            counts: vec![0; N],
            total: 0,
        }
    }

    fn frequency(&self, value: usize, component: usize, seeded: bool) -> u64 {
        // Add deterministic asymmetric priors to the context factors only.
        let prior = 8 + 24 * u32::from(seeded && value % RANK == component);
        let prior_total = 8 * N + if seeded { 24 * N / RANK } else { 0 };
        (u64::from(self.counts[value] + prior) * Q / (u64::from(self.total) + prior_total as u64))
            .max(1)
    }

    fn update(&mut self, value: usize, amount: u32) {
        self.counts[value] += amount;
        self.total += amount;
    }

    fn decay(&mut self) {
        self.total = 0;
        for count in &mut self.counts {
            *count /= 2;
            self.total += *count;
        }
    }
}

struct Event {
    front: usize,
    older: usize,
    state: usize,
    baseline: u64,
    bit: usize,
}

impl Event {
    fn from_word(word: u32) -> Result<Self, &'static str> {
        let baseline = u64::from((word >> 16) & 4095);
        let bit = (word >> 28) as usize;
        if baseline == 0 || bit > 1 {
            return Err("invalid rank event");
        }
        Ok(Self {
            front: (word & 63) as usize,
            older: ((word >> 6) & 63) as usize,
            state: ((word >> 12) & 15) as usize,
            baseline,
            bit,
        })
    }
}

struct Component {
    front: Categorical<64>,
    older: Categorical<64>,
    state: Categorical<16>,
    outcome: Categorical<2>,
}

impl Component {
    fn new() -> Self {
        Self {
            front: Categorical::new(),
            older: Categorical::new(),
            state: Categorical::new(),
            outcome: Categorical::new(),
        }
    }
}

struct Tensor {
    components: [Component; RANK],
    older: bool,
}

impl Tensor {
    fn new(older: bool) -> Self {
        Self {
            components: std::array::from_fn(|_| Component::new()),
            older,
        }
    }

    fn predict_and_update(&mut self, event: &Event) -> u64 {
        let mut observed = [0; RANK];
        let mut zero = 0;
        let mut total = 0;
        for (index, c) in self.components.iter().enumerate() {
            let front = c.front.frequency(event.front, index, true);
            let state = c.state.frequency(event.state, index, true);
            let older = if self.older {
                c.older.frequency(event.older, index, true)
            } else {
                Q
            };
            // A component receives at most 256 credits per event. With
            // halving every 4096 events its total stays below 2^21.
            // The common normalization for mixture weights cancels.
            let weight = u64::from(c.outcome.total + 256);
            let context = ((front * state * older) / Q).max(1) * weight;
            let probability_zero = c.outcome.frequency(0, index, false);
            total += context;
            zero += u128::from(context) * u128::from(probability_zero);
            let bit_probability = if event.bit == 0 {
                probability_zero
            } else {
                Q - probability_zero
            };
            observed[index] = u128::from(context) * u128::from(bit_probability);
        }
        let probability = ((zero * 4096) / (u128::from(total) * u128::from(Q))) as u64;
        let evidence: u128 = observed.iter().sum();
        let mut cumulative = 0;
        let mut previous = 0;
        for (c, weight) in self.components.iter_mut().zip(observed) {
            cumulative += weight;
            let rounded = (cumulative * u128::from(CREDIT) / evidence) as u32;
            let credit = rounded - previous;
            c.front.update(event.front, credit);
            if self.older {
                c.older.update(event.older, credit);
            }
            c.state.update(event.state, credit);
            c.outcome.update(event.bit, credit);
            previous = rounded;
        }
        probability.clamp(1, 4095)
    }

    fn decay(&mut self) {
        for c in &mut self.components {
            c.front.decay();
            c.older.decay();
            c.state.decay();
            c.outcome.decay();
        }
    }
}

fn update_counts(counts: &mut [u16; 2], bit: usize) {
    counts[bit] += 1;
    if counts[0] + counts[1] >= 256 {
        counts[0] /= 2;
        counts[1] /= 2;
    }
}

fn loss(zero: u64, bit: usize, costs: &[f64]) -> f64 {
    costs[if bit == 0 { zero } else { 4096 - zero } as usize]
}

fn blend(a: u64, b: u64) -> u64 {
    ((7 * a + b) / 8).clamp(1, 4095)
}

fn score(mut reader: impl Read) -> Result<(u64, [f64; 5]), Box<dyn std::error::Error>> {
    let costs: Vec<_> = (0..4096).map(|p| 12.0 - f64::from(p).log2()).collect();
    let mut short = vec![[0; 2]; 64 * 16];
    let mut dense = vec![[0; 2]; 64 * 64 * 16];
    let mut tensor_short = Tensor::new(false);
    let mut tensor = Tensor::new(true);
    let mut scores = [0.0; 5];
    let mut count = 0u64;
    let mut word = [0; 4];
    while reader.read(&mut word[..1])? != 0 {
        reader.read_exact(&mut word[1..])?;
        let event = Event::from_word(u32::from_le_bytes(word))?;
        let short_row = &mut short[event.front * 16 + event.state];
        let dense_row = &mut dense[(event.front * 64 + event.older) * 16 + event.state];
        let p_short =
            (u64::from(short_row[0]) + 1) * 4096 / (u64::from(short_row[0] + short_row[1]) + 2);
        let p_dense = (u64::from(dense_row[0]) * 4096 + 16 * p_short)
            / (u64::from(dense_row[0] + dense_row[1]) + 16);
        let predictions = [
            event.baseline,
            blend(event.baseline, p_short),
            blend(event.baseline, p_dense),
            blend(event.baseline, tensor_short.predict_and_update(&event)),
            blend(event.baseline, tensor.predict_and_update(&event)),
        ];
        for (sum, p) in scores.iter_mut().zip(predictions) {
            *sum += loss(p, event.bit, &costs);
        }
        update_counts(short_row, event.bit);
        update_counts(dense_row, event.bit);
        count += 1;
        if count % 4096 == 0 {
            tensor_short.decay();
            tensor.decay();
        }
    }
    Ok((count, scores))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected TRACE")?;
    let (events, scores) = score(BufReader::new(std::fs::File::open(path)?))?;
    print!("{events}");
    for bits in scores {
        print!("\t{bits:.6}");
    }
    println!();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Event, Tensor, blend, score};

    #[test]
    fn blend_preserves_positive_frequencies_at_the_boundaries() {
        assert_eq!(blend(1, 0), 1);
        assert_eq!(blend(4095, 4096), 4095);
    }

    #[test]
    fn rejects_invalid_and_truncated_streams() {
        assert!(score([0u8, 0].as_slice()).is_err());
        assert!(score([0u8; 4].as_slice()).is_err());
    }

    #[test]
    fn adaptation_is_deterministic_and_learns_repeated_outcomes() {
        let mut a = Tensor::new(true);
        let mut b = Tensor::new(true);
        let event = Event::from_word((2048 << 16) | 63).unwrap();
        assert_eq!(a.predict_and_update(&event), 2048);
        assert_eq!(b.predict_and_update(&event), 2048);
        for _ in 0..8192 {
            assert_eq!(a.predict_and_update(&event), b.predict_and_update(&event));
        }
        a.decay();
        assert!(a.predict_and_update(&event) > 4000);
    }
}
