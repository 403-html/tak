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

    fn end_rank(&mut self, symbol: u8, _length: usize) {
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

struct Window<const N: usize> {
    counts: [u16; 256],
    ring: [u8; N],
    cursor: usize,
    distinct: usize,
    stamps: [u64; 256],
}

impl<const N: usize> Window<N> {
    fn new() -> Self {
        Self {
            counts: [0; 256],
            ring: [0; N],
            cursor: 0,
            distinct: 0,
            stamps: [0; 256],
        }
    }

    fn emission(&self, front: usize, symbol: u8, base: f64) -> f64 {
        let eligible = self.cursor.min(N) - usize::from(self.counts[front]);
        if eligible == 0 {
            return 1.0;
        }
        let mass = f64::from(self.counts[usize::from(symbol)]) / eligible as f64;
        (5.0 + 3.0 * mass / base) / 8.0
    }

    fn linear(&self, front: usize, symbol: u8, base: f64) -> f64 {
        let m = self.cursor.min(N) as u64;
        let offset = self.cursor as u64 - m;
        let weight = |s| self.stamps[s] - offset * u64::from(self.counts[s]);
        let eligible = m * (m + 1) / 2 - weight(front);
        if eligible == 0 {
            1.0
        } else {
            weight(usize::from(symbol)) as f64 / (eligible as f64 * base)
        }
    }

    fn discounted(&self, front: usize, ratio: f64) -> f64 {
        let n = self.cursor.min(N) - usize::from(self.counts[front]);
        let d = self.distinct - usize::from(self.counts[front] != 0);
        if n == 0 {
            1.0
        } else {
            (n as f64 * ratio + d as f64) / (n + d) as f64
        }
    }

    fn observe(&mut self, symbol: u8) {
        let slot = self.cursor % N;
        if self.cursor >= N {
            let old = &mut self.counts[usize::from(self.ring[slot])];
            self.stamps[usize::from(self.ring[slot])] -= (self.cursor - N + 1) as u64;
            *old -= 1;
            self.distinct -= usize::from(*old == 0);
        }
        self.stamps[usize::from(symbol)] += (self.cursor + 1) as u64;
        self.ring[slot] = symbol;
        self.distinct += usize::from(self.counts[usize::from(symbol)] == 0);
        self.counts[usize::from(symbol)] += 1;
        self.cursor += 1;
    }
}

struct Timescales {
    short: Window<16>,
    long: Window<256>,
    weights: [[f64; 2]; 256],
    front: Option<usize>,
    probability: f64,
    excess: [f64; 5],
    trust: [[[f64; 2]; 2]; 256],
    trust_loss: [f64; 2],
    simplex: Option<Box<Simplex>>,
    persistence: Option<Box<Persistence>>,
    joint: Option<Box<Joint>>,
    sharing: Option<Box<Sharing>>,
    recency: Option<Recency>,
    successor_distribution: Option<Box<SuccessorDistribution>>,
    discount_short: bool,
    discount_long: bool,
    events: u64,
}

fn update_trust(h: f64, w: f64, short: f64, long: f64, smooth: bool) -> (f64, f64, f64) {
    let local = (1.0 - w) * short + w * long;
    let rate = 0.75 * h;
    let ratio = 1.0 - rate + rate * local;
    let transition = |p: f64| (1.0 + 510.0 * p) / 512.0;
    let hot = transition(h * (0.25 + 0.75 * local) / ratio);
    let next = if smooth { (31.0 * h + hot) / 32.0 } else { hot };
    (
        next,
        transition(w * (1.0 - rate + rate * long) / ratio),
        -ratio.log2(),
    )
}

struct Persistence {
    hot: [[f64; 256]; 2],
    long: [f64; 256],
    simplex: [Simplex; 2],
    loss: f64,
    repeated: bool,
}

struct Joint {
    lanes: [[[f64; 4]; 2]; 256],
    loss: [f64; 2],
    dependent: u64,
}

impl Joint {
    fn observe(&mut self, front: usize, short: f64, long: f64) {
        let emission = [1.0, 1.0, 0.25 + 0.75 * short, 0.25 + 0.75 * long];
        for (i, lane) in self.lanes[front].iter_mut().enumerate() {
            let old_hot = lane[2] + lane[3];
            let evidence: f64 = lane.iter().zip(emission).map(|(p, e)| p * e).sum();
            self.loss[i] -= evidence.log2();
            if update_joint(lane, emission, evidence, old_hot, i == 0) {
                self.dependent += 1;
            }
        }
    }
}

fn update_joint(
    lane: &mut [f64; 4],
    emission: [f64; 4],
    evidence: f64,
    old_hot: f64,
    project: bool,
) -> bool {
    let mut dependent = false;
    for (p, e) in lane.iter_mut().zip(emission) {
        *p *= e / evidence;
    }
    if project && (lane[0] * lane[3] - lane[1] * lane[2]).abs() > 0.000001 {
        dependent = true;
    }
    for axis in [1, 2] {
        let prior = *lane;
        for (j, p) in lane.iter_mut().enumerate() {
            *p = (511.0 * prior[j] + prior[j ^ axis]) / 512.0;
        }
    }
    let hot = lane[2] + lane[3];
    let long = lane[1] + lane[3];
    let target = (31.0 * old_hot + hot) / 32.0;
    if project {
        *lane = [
            (1.0 - target) * (1.0 - long),
            (1.0 - target) * long,
            target * (1.0 - long),
            target * long,
        ];
    } else {
        let donor = if hot > target { 2 } else { 0 };
        let fraction = (hot - target).abs() / if donor == 2 { hot } else { 1.0 - hot };
        for column in 0..2 {
            let change = lane[donor + column] * fraction;
            lane[donor + column] -= change;
            lane[(2 - donor) + column] += change;
        }
    }
    dependent
}

struct Sharing {
    locals: [[[f64; 4]; 256]; 4],
    recent: [[[f64; 4]; 64]; 4],
    cursor: usize,
    loss: [f64; 4],
}

impl Sharing {
    fn observe(&mut self, front: usize, s: f64, l: f64) {
        let emission = [1.0, 1.0, 0.25 + 0.75 * s, 0.25 + 0.75 * l];
        for i in 0..4 {
            let lag = if i == 2 { 64 } else { 1 };
            let shared = self.recent[i][(self.cursor + 64 - lag) % 64];
            let lane = &mut self.locals[i][front];
            for (p, q) in lane.iter_mut().zip(shared) {
                *p = if i == 1 { q } else { 0.75 * *p + 0.25 * q };
            }
            let evidence: f64 = lane.iter().zip(emission).map(|(p, e)| p * e).sum();
            self.loss[i] -= evidence.log2();
            update_joint(lane, emission, evidence, lane[2] + lane[3], i == 3);
            self.recent[i][self.cursor % 64] = *lane;
        }
        self.cursor += 1;
    }
}

struct Recency {
    lanes: [[[f64; 4]; 2]; 4],
    loss: [[f64; 2]; 4],
}

impl Recency {
    fn observe(&mut self, short: [f64; 2], long: [f64; 2]) {
        for i in 0..4 {
            let emission = [
                1.0,
                1.0,
                0.25 + 0.75 * short[i & 1],
                0.25 + 0.75 * long[i / 2],
            ];
            for (j, lane) in self.lanes[i].iter_mut().enumerate() {
                let evidence: f64 = lane.iter().zip(emission).map(|(p, e)| p * e).sum();
                self.loss[i][j] -= evidence.log2();
                update_joint(lane, emission, evidence, lane[2] + lane[3], j == 1);
            }
        }
    }
}

struct SuccessorGate {
    weights: [[f64; 256]; 4],
    lanes: [[f64; 4]; 4],
    loss: [f64; 4],
}

impl SuccessorGate {
    fn observe(&mut self, front: usize, short: f64, long: f64, conditional: f64) {
        for i in 0..4 {
            let z = &mut self.weights[i][if i < 2 { front } else { 0 }];
            let lane = &mut self.lanes[i];
            let fixed = lane[0] + lane[1] + lane[2] * (0.25 + 0.75 * short) + 0.25 * lane[3];
            let conditional_evidence = fixed + 0.75 * lane[3] * conditional;
            let mixed = (1.0 - *z) * long + *z * conditional;
            let evidence = fixed + 0.75 * lane[3] * mixed;
            self.loss[i] -= evidence.log2();
            let next = (1.0 + 510.0 * *z * conditional_evidence / evidence) / 512.0;
            *z = if i % 2 == 0 {
                next
            } else {
                (31.0 * *z + next) / 32.0
            };
            update_joint(
                lane,
                [1.0, 1.0, 0.25 + 0.75 * short, 0.25 + 0.75 * mixed],
                evidence,
                lane[2] + lane[3],
                false,
            );
        }
    }
}

struct SuccessorDistribution {
    gate: Option<Box<SuccessorGate>>,
    counts: Vec<u16>,
    totals: [u16; 256],
    distinct: [u16; 256],
    ring: Vec<usize>,
    per_front: Option<[usize; 256]>,
    cursor: usize,
    lanes: [[[f64; 4]; 2]; 3],
    loss: [[f64; 2]; 3],
}

impl SuccessorDistribution {
    fn observe(&mut self, front: usize, symbol: u8, base: f64, short: f64, long: f64) {
        let key = front * 256 + usize::from(symbol);
        let n = f64::from(self.totals[front]);
        let d = f64::from(self.distinct[front]);
        let conditional = if n == 0.0 {
            long
        } else {
            (f64::from(self.counts[key]) / base + d * long) / (n + d)
        };
        if let Some(gate) = &mut self.gate {
            gate.observe(front, short, long, conditional);
        }
        for (i, ratio) in [long, conditional, (conditional + long) / 2.0]
            .into_iter()
            .enumerate()
        {
            let emission = [1.0, 1.0, 0.25 + 0.75 * short, 0.25 + 0.75 * ratio];
            for (j, lane) in self.lanes[i].iter_mut().enumerate() {
                let evidence: f64 = lane.iter().zip(emission).map(|(p, e)| p * e).sum();
                self.loss[i][j] -= evidence.log2();
                update_joint(lane, emission, evidence, lane[2] + lane[3], j == 1);
            }
        }
        let (slot, evict) = if let Some(visits) = &mut self.per_front {
            let at = visits[front];
            visits[front] += 1;
            (front * 16 + at % 16, at >= 16)
        } else {
            (
                self.cursor % self.ring.len(),
                self.cursor >= self.ring.len(),
            )
        };
        if evict {
            let old = self.ring[slot];
            self.counts[old] -= 1;
            self.totals[old / 256] -= 1;
            self.distinct[old / 256] -= u16::from(self.counts[old] == 0);
        }
        self.ring[slot] = key;
        self.distinct[front] += u16::from(self.counts[key] == 0);
        self.counts[key] += 1;
        self.totals[front] += 1;
        self.cursor += 1;
    }
}

const PRIOR: [f64; 3] = [0.625, 0.1875, 0.1875];

struct Simplex {
    weights: [[[f64; 3]; 2]; 256],
    loss: [f64; 2],
}

impl Simplex {
    fn observe(&mut self, front: usize, emission: [f64; 3]) {
        for (i, weights) in self.weights[front].iter_mut().enumerate() {
            let ratio: f64 = weights.iter().zip(emission).map(|(w, e)| w * e).sum();
            self.loss[i] -= ratio.log2();
            for ((w, e), prior) in weights.iter_mut().zip(emission).zip(PRIOR) {
                let posterior = *w * e / ratio;
                let update = if i == 0 {
                    posterior
                } else {
                    (31.0 * *w + posterior) / 32.0
                };
                *w = (255.0 * update + prior) / 256.0;
            }
        }
    }
}

impl Bits for Timescales {
    fn begin_rank(&mut self, front: u8, _: u8, first: bool) {
        self.front = (!first).then_some(usize::from(front));
        self.probability = 1.0;
    }
    fn bit(&mut self, p: &mut u16, bit: bool) -> bool {
        if self.front.is_some() {
            self.probability *= f64::from(if bit { 4096 - *p } else { *p }) / 4096.0;
        }
        adapt(p, bit);
        bit
    }
    fn end_rank(&mut self, symbol: u8, length: usize) {
        if let Some(front) = self.front.take() {
            let short = self.short.emission(front, symbol, self.probability);
            let long = self.long.emission(front, symbol, self.probability);
            // The fixed-trust emissions contain 5/8 base probability.
            let (s, l) = ((8.0 * short - 5.0) / 3.0, (8.0 * long - 5.0) / 3.0);
            let s = if self.discount_short {
                self.short.discounted(front, s)
            } else {
                s
            };
            let l = if self.discount_long {
                self.long.discounted(front, l)
            } else {
                l
            };
            if let Some(model) = &mut self.successor_distribution {
                model.observe(front, symbol, self.probability, s, l);
            }
            if let Some(model) = &mut self.recency {
                model.observe(
                    [
                        s,
                        self.short
                            .discounted(front, self.short.linear(front, symbol, self.probability)),
                    ],
                    [l, self.long.linear(front, symbol, self.probability)],
                );
            }
            if let Some(model) = &mut self.sharing {
                model.observe(front, s, l);
            }
            if let Some(model) = &mut self.joint {
                model.observe(front, s, l);
            }
            if let Some(model) = &mut self.simplex {
                model.observe(front, [1.0, s, l]);
            }
            if let Some(model) = &mut self.persistence {
                let lane = usize::from(model.repeated);
                let hot = &mut model.hot[lane][front];
                let long = &mut model.long[front];
                let (h, w, loss) = update_trust(*hot, *long, s, l, true);
                *hot = h;
                *long = w;
                model.loss += loss;
                model.simplex[lane].observe(front, [1.0, s, l]);
            }
            for (i, state) in self.trust[front].iter_mut().enumerate() {
                let (h, w, loss) = update_trust(state[0], state[1], s, l, i == 1);
                *state = [h, w];
                self.trust_loss[i] += loss;
            }
            let weights = &mut self.weights[front];
            for (i, w) in weights.iter_mut().enumerate() {
                let ratio = (1.0 - *w) * short + *w * long;
                self.excess[i] -= ratio.log2();
                let posterior = (1.0 + 510.0 * *w * long / ratio) / 512.0;
                *w = if i == 0 {
                    posterior
                } else {
                    (31.0 * *w + posterior) / 32.0
                };
            }
            for (sum, ratio) in self.excess[2..]
                .iter_mut()
                .zip([short, long, (short + long) / 2.0])
            {
                *sum -= ratio.log2();
            }
            self.events += 1;
        }
        if let Some(model) = &mut self.persistence {
            model.repeated = length > 1;
        }
        self.short.observe(symbol);
        self.long.observe(symbol);
    }
}

struct MagnitudeRegime {
    prior: [f64; 3],
    weights: [f64; 3],
    loss: [f64; 3],
    remaining: usize,
    cap: usize,
    runs: u64,
}

impl Bits for MagnitudeRegime {
    fn end_rank(&mut self, _: u8, _: usize) {
        self.remaining = self.cap;
        self.weights = self.prior;
    }
    fn bit(&mut self, p: &mut u16, bit: bool) -> bool {
        if self.remaining > 0 {
            let base = f64::from(*p) / 4096.0;
            let short = 2.0 * base / (1.0 + base);
            let long = base / (2.0 - base);
            let obs = |x| if bit { 1.0 - x } else { x };
            for (i, w) in self.weights.iter_mut().enumerate() {
                let prob = *w * obs(short) + (1.0 - *w) * obs(long);
                self.loss[i] -= (prob / obs(base)).log2();
                *w = *w * obs(short) / prob;
            }
            self.remaining = if bit { self.remaining - 1 } else { 0 };
        }
        adapt(p, bit);
        bit
    }
    fn end_length(&mut self, _: u8, _: usize) {
        self.remaining = 0;
        let transition = |w| (1.0 + 510.0 * w) / 512.0;
        self.prior[0] = transition(self.weights[0]);
        self.prior[2] = (31.0 * self.prior[2] + transition(self.weights[2])) / 32.0;
        self.runs += 1;
    }
}

#[derive(Clone, Copy)]
struct LengthHistory {
    ring: [usize; 16],
    visits: usize,
    distinct: usize,
    weights: [f64; 2],
}

struct LengthProbe {
    lanes: Box<[LengthHistory; 256]>,
    probability: Option<f64>,
    loss: [f64; 3],
    events: u64,
}

impl Bits for LengthProbe {
    fn end_rank(&mut self, _: u8, _: usize) {
        self.probability = Some(1.0);
    }

    fn bit(&mut self, p: &mut u16, bit: bool) -> bool {
        if let Some(prob) = &mut self.probability {
            *prob *= f64::from(if bit { 4096 - *p } else { *p }) / 4096.0;
        }
        adapt(p, bit);
        bit
    }

    fn end_length(&mut self, symbol: u8, length: usize) {
        let p = self.probability.take().expect("length start");
        let lane = &mut self.lanes[usize::from(symbol)];
        let n = lane.visits.min(16);
        let history = &lane.ring[..n];
        let k = history.iter().filter(|&&v| v == length).count();
        let local = if n == 0 {
            1.0
        } else {
            (k as f64 / p + lane.distinct as f64) / (n + lane.distinct) as f64
        };
        let hot = (1.0 + 3.0 * local) / 4.0;
        for (i, w) in [lane.weights[0], lane.weights[1], 0.5]
            .into_iter()
            .enumerate()
        {
            let ratio = 1.0 - w + w * hot;
            self.loss[i] -= ratio.log2();
            let next = (1.0 + 510.0 * w * hot / ratio) / 512.0;
            match i {
                0 => lane.weights[0] = next,
                1 => lane.weights[1] = (31.0 * w + next) / 32.0,
                _ => {}
            }
        }
        let slot = lane.visits % 16;
        let old = lane.ring[slot];
        lane.distinct += usize::from(k == 0);
        lane.ring[slot] = length;
        if n == 16 && !lane.ring.contains(&old) {
            lane.distinct -= 1;
        }
        lane.visits += 1;
        self.events += 1;
    }
}

pub(super) fn run(path: &str, mode: &str) -> Result<(), Box<dyn std::error::Error>> {
    if std::fs::metadata(path)?.len() > MAX_BLOCK as u64 {
        return Err("expected one sorted block".into());
    }
    if mode == "magnitude-regime" {
        let profile = Profile::PooledJoint;
        let score = MagnitudeRegime {
            prior: [0.5; 3],
            weights: [0.5; 3],
            loss: [0.0; 3],
            remaining: 0,
            cap: super::Runs::new(profile).length_cap,
            runs: 0,
        };
        let mut coder = Calibrated::new(score, profile);
        encode_runs(&std::fs::read(path)?, profile, None, &mut coder);
        print!("{mode}\t{}", coder.raw.runs);
        for bits in coder.raw.loss {
            print!("\t{bits:.9}");
        }
        println!();
        return Ok(());
    }
    if mode == "exact-length" {
        let score = LengthProbe {
            lanes: Box::new(
                [LengthHistory {
                    ring: [0; 16],
                    visits: 0,
                    distinct: 0,
                    weights: [0.5; 2],
                }; 256],
            ),
            probability: None,
            loss: [0.0; 3],
            events: 0,
        };
        let profile = Profile::TrustSmooth;
        let mut coder = Calibrated::new(score, profile);
        encode_runs(&std::fs::read(path)?, profile, None, &mut coder);
        print!("{mode}\t{}", coder.raw.events);
        for bits in coder.raw.loss {
            print!("\t{bits:.9}");
        }
        println!();
        return Ok(());
    }
    if matches!(
        mode,
        "timescales"
            | "trust"
            | "simplex"
            | "persistence"
            | "escape"
            | "short-escape"
            | "joint"
            | "sharing"
            | "recency"
            | "successor-distribution"
            | "successor-gate"
            | "horizon"
            | "per-front"
    ) {
        let score = Timescales {
            short: Window::new(),
            long: Window::new(),
            weights: [[0.5; 2]; 256],
            front: None,
            probability: 1.0,
            excess: [0.0; 5],
            trust: [[[0.5; 2]; 2]; 256],
            trust_loss: [0.0; 2],
            persistence: (mode == "persistence").then(|| {
                Box::new(Persistence {
                    hot: [[0.5; 256]; 2],
                    long: [0.5; 256],
                    simplex: std::array::from_fn(|_| Simplex {
                        weights: [[PRIOR; 2]; 256],
                        loss: [0.0; 2],
                    }),
                    loss: 0.0,
                    repeated: false,
                })
            }),
            successor_distribution: matches!(
                mode,
                "successor-distribution" | "successor-gate" | "horizon" | "per-front"
            )
            .then(|| {
                Box::new(SuccessorDistribution {
                    gate: (mode != "successor-distribution").then(|| {
                        Box::new(SuccessorGate {
                            weights: [[0.5; 256]; 4],
                            lanes: [[0.25; 4]; 4],
                            loss: [0.0; 4],
                        })
                    }),
                    counts: vec![0; 65536],
                    totals: [0; 256],
                    distinct: [0; 256],
                    ring: vec![
                        0;
                        if matches!(mode, "horizon" | "per-front") {
                            4096
                        } else {
                            256
                        }
                    ],
                    per_front: (mode == "per-front").then_some([0; 256]),
                    cursor: 0,
                    lanes: [[[0.25; 4]; 2]; 3],
                    loss: [[0.0; 2]; 3],
                })
            }),
            recency: (mode == "recency").then_some(Recency {
                lanes: [[[0.25; 4]; 2]; 4],
                loss: [[0.0; 2]; 4],
            }),
            sharing: (mode == "sharing").then(|| {
                Box::new(Sharing {
                    locals: [[[0.25; 4]; 256]; 4],
                    recent: [[[0.25; 4]; 64]; 4],
                    cursor: 0,
                    loss: [0.0; 4],
                })
            }),
            joint: matches!(
                mode,
                "joint"
                    | "sharing"
                    | "recency"
                    | "successor-distribution"
                    | "successor-gate"
                    | "horizon"
                    | "per-front"
            )
            .then(|| {
                Box::new(Joint {
                    lanes: [[[0.25; 4]; 2]; 256],
                    loss: [0.0; 2],
                    dependent: 0,
                })
            }),
            discount_short: matches!(
                mode,
                "escape"
                    | "short-escape"
                    | "joint"
                    | "sharing"
                    | "recency"
                    | "successor-distribution"
                    | "successor-gate"
                    | "horizon"
                    | "per-front"
            ),
            discount_long: mode == "escape",
            simplex: matches!(mode, "simplex" | "escape" | "short-escape").then(|| {
                Box::new(Simplex {
                    weights: [[PRIOR; 2]; 256],
                    loss: [0.0; 2],
                })
            }),
            events: 0,
        };
        let profile = Profile::RunSiteChain;
        let mut coder = Calibrated::new(score, profile);
        encode_runs(&std::fs::read(path)?, profile, None, &mut coder);
        print!("{mode}\t{}", coder.raw.events);
        for bits in coder.raw.excess {
            print!("\t{bits:.9}");
        }
        if mode != "timescales" {
            for bits in coder.raw.trust_loss {
                print!("\t{bits:.9}");
            }
        }
        if let Some(model) = coder.raw.joint {
            print!(
                "\t{:.9}\t{:.9}\t{}",
                model.loss[0], model.loss[1], model.dependent
            );
        }
        if let Some(model) = coder.raw.successor_distribution {
            for loss in model.loss.into_iter().flatten() {
                print!("\t{loss:.9}");
            }
            if let Some(gate) = model.gate {
                for loss in gate.loss {
                    print!("\t{loss:.9}");
                }
            }
        }
        if let Some(model) = coder.raw.recency {
            for bits in model.loss.into_iter().flatten() {
                print!("\t{bits:.9}");
            }
        }
        if let Some(model) = coder.raw.sharing {
            for loss in model.loss {
                print!("\t{loss:.9}");
            }
        }
        if let Some(model) = coder.raw.persistence {
            print!(
                "\t{:.9}\t{:.9}",
                model.loss,
                model.simplex[0].loss[1] + model.simplex[1].loss[1]
            );
        }
        if let Some(model) = coder.raw.simplex {
            for bits in model.loss {
                print!("\t{bits:.9}");
            }
        }
        println!();
        return Ok(());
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
    fn short_window_drops_a_symbol_that_the_long_window_still_predicts() {
        let mut short = Window::<16>::new();
        let mut long = Window::<256>::new();
        for symbol in std::iter::once(2).chain([0, 1].into_iter().cycle().take(16)) {
            short.observe(symbol);
            long.observe(symbol);
        }
        // Exclude the current front (1). Only the long window still has symbol 2.
        assert_eq!(short.emission(1, 2, 0.125), 5.0 / 8.0);
        assert_eq!(
            long.emission(1, 2, 0.125),
            (5.0 + 3.0 * (1.0 / 9.0) / 0.125) / 8.0
        );
        assert_eq!(Window::<16>::new().emission(1, 2, 0.125), 1.0);
    }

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
