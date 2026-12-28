//! RFC 0174. Two posterior updates per bit, with no side information.
use super::{Bits, WIDTH, estimate, train};

const EXTENDED: usize = WIDTH + 12;
struct Lane {
    general: [i32; EXTENDED],
    by_geometry: [[i32; EXTENDED]; 16],
    inner: u64,
    outer: u64,
}
pub(super) struct Switch {
    #[cfg(decision_cost)]
    costs: Vec<[u32; 4097]>,
    #[cfg(expert_envelope)]
    tally: [[u64; 4097]; 3],
    lanes: Vec<Lane>,
    lengths: [[i32; 4]; 256],
}

fn mix(h: u64, a: u16, b: u16) -> u16 {
    ((h * u64::from(a) + (65536 - h) * u64::from(b) + 32768) >> 16) as u16
}
fn posterior(h: u64, a: u16, b: u16, bit: bool) -> u64 {
    let mass = |v: u16| {
        if bit {
            4096 - u64::from(v)
        } else {
            u64::from(v)
        }
    };
    let left = h * mass(a);
    16 + 65504 * left / (left + (65536 - h) * mass(b))
}

impl Switch {
    pub(super) fn new() -> Self {
        let mut row = [0; EXTENDED];
        row[0] = 65536;
        Self {
            #[cfg(decision_cost)]
            costs: vec![[0; 4097]; 32],
            #[cfg(expert_envelope)]
            tally: [[0; 4097]; 3],
            lanes: (0..32)
                .map(|_| Lane {
                    general: row,
                    by_geometry: [row; 16],
                    inner: 32768,
                    outer: 32768,
                })
                .collect(),
            lengths: [[0; 4]; 256],
        }
    }

    pub(super) fn observe(&mut self, s: usize, len: usize) {
        let v = len as u64 + 1;
        let k = v.ilog2();
        self.lengths[s].rotate_right(1);
        self.lengths[s][0] = 96 * k as i32 + ((v << 6) >> k) as i32 - 64;
    }

    pub(super) fn code(
        &mut self,
        raw: &mut impl Bits,
        expected: bool,
        site: [usize; 5],
        boundary: [usize; 2],
        group: usize,
        base: &[i32; WIDTH],
        plain: u16,
        inv: &[u16],
    ) -> bool {
        let [_, f, o, t, g] = site;
        let [a, b] = boundary;
        let mut x = [0; EXTENDED];
        x[..40].copy_from_slice(&base[..40]);
        x[52..].copy_from_slice(&base[40..]);
        for i in 0..4 {
            x[40 + i] = self.lengths[a][i] - self.lengths[b][i];
        }
        x[44..48].copy_from_slice(&self.lengths[f]);
        x[48..50].copy_from_slice(&self.lengths[o][..2]);
        x[50..52].copy_from_slice(&self.lengths[t][..2]);
        let lane = &mut self.lanes[group];
        let local = &mut lane.by_geometry[g];
        let general = estimate(&lane.general, &x, inv);
        let specialized = estimate(local, &x, inv);
        let pair = mix(lane.inner, general, plain);
        let p = mix(lane.outer, pair, specialized);
        let bit = raw.bit(&mut { p }, expected);
        #[cfg(decision_cost)]
        {
            // RFC 0304. Count only the final probability of the decoded outcome.
            let mass = if bit { 4096 - p } else { p };
            self.costs[group][usize::from(mass)] += 1;
        }
        // RFC 0275. Only inspect the outcome after the real coder commits it.
        #[cfg(expert_envelope)]
        {
            let mass = |v: u16| if bit { 4096 - v } else { v };
            let observed = [
                mass(p),
                mass(pair).max(mass(specialized)),
                mass(general).max(mass(plain)).max(mass(specialized)),
            ];
            for (row, v) in self.tally.iter_mut().zip(observed) {
                row[v as usize] += 1;
            }
        }
        lane.inner = posterior(lane.inner, general, plain, bit);
        lane.outer = posterior(lane.outer, pair, specialized, bit);
        train(&mut lane.general, &x, general, bit);
        train(local, &x, specialized, bit);
        bit
    }
}

// Report ideal costs for the actual predictor, the better outer branch,
// and the best individual expert. Only the first predictor is causal.
#[cfg(any(expert_envelope, decision_cost))]
impl Drop for Switch {
    fn drop(&mut self) {
        #[cfg(expert_envelope)]
        for row in &self.tally {
            assert_eq!(row[0], 0);
            let bits: f64 = row
                .iter()
                .enumerate()
                .skip(1)
                .map(|(i, &n)| n as f64 * (12.0 - (i as f64).log2()))
                .sum();
            eprintln!("{} {:.7}", row.iter().sum::<u64>(), bits);
        }
        #[cfg(decision_cost)]
        for (group, row) in self.costs.iter().enumerate() {
            assert_eq!(row[0], 0);
            let bits: f64 = row
                .iter()
                .enumerate()
                .skip(1)
                .map(|(i, &n)| f64::from(n) * (12.0 - (i as f64).log2()))
                .sum();
            eprintln!(
                "{} {} {:.8}",
                group,
                row.iter().map(|&x| u64::from(x)).sum::<u64>(),
                bits
            );
        }
    }
}
