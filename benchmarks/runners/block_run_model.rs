use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};

const SCALE: u32 = 4096;
const MAX_BLOCK: usize = 128 << 20;

#[derive(Clone, Copy)]
enum Profile {
    Base,
    Front,
    Large,
    Additive,
    Interaction,
    Mixture,
    ChoiceBase,
    ChoiceTensor,
    SymbolCounts,
    SymbolClasses,
    LengthBase,
    LengthTensor,
    AllAdditive,
    CalibrationScalar,
    CalibrationChain,
    ContextIndependent,
    ContextAdaptive,
    ContextChain,
    SupportAdaptive,
    SupportAllAdditive,
    SupportChain,
    ThirdFixed,
    ThirdSmooth,
    ThirdChain,
    LocalResidualChain,
    LocalResidualScalar,
    GeometryFixed,
    GeometrySmooth,
    GeometryChain,
    OddsFixed,
    OddsDirect,
    OddsSmooth,
    OddsChain,
    ExtendedChain,
    MediumFields,
    CompactFields,
    RecordFields,
    LagFields,
    FourSymbols,
    MovingStride,
    CallTargets,
    CalibratedLean,
    CalibratedWrap,
    Lean,
    LeanWrapped,
    Prefix,
    Wrapped,
    Fields,
    WrappedFields,
    SplitJoint,
    RankMass,
    RankSwitch,
    WideJoint,
    WideProduct,
    MixJoint,
    Raster,
    MixProduct,
    ExtendedSmooth,
    SuccessorChain,
    SuccessorSmooth,
    PooledJoint,
    PooledProduct,
    JointTable,
    JointProduct,
    LengthCache,
    TrustDiscount,
    TrustChain,
    TrustSmooth,
    TimescaleChain,
    TimescaleSmooth,
    AlphabetChain,
    AlphabetSmooth,
    RunSiteChain,
    RunSiteSmooth,
}

impl Profile {
    fn parse(name: &str) -> Result<Self, &'static str> {
        match name {
            "TBR1" => Ok(Self::Base),
            "TBR3" => Ok(Self::Front),
            "TCD9" => Ok(Self::OddsDirect),
            "TCF9" => Ok(Self::OddsFixed),
            "TCS9" => Ok(Self::OddsSmooth),
            "RBC1" => Ok(Self::Raster),
            "LMP2" => Ok(Self::WideProduct),
            "FLD1" => Ok(Self::Fields),
            "FLW1" => Ok(Self::WrappedFields),
            "PWR1" => Ok(Self::Wrapped),
            "QD12" => Ok(Self::FourSymbols),
            "LG32" => Ok(Self::LagFields),
            "RF18" => Ok(Self::RecordFields),
            "SF11" => Ok(Self::CompactFields),
            "MF12" => Ok(Self::MediumFields),
            "CT12" => Ok(Self::CallTargets),
            "MS12" => Ok(Self::MovingStride),
            "FC12" => Ok(Self::CalibratedLean),
            "FW12" => Ok(Self::CalibratedWrap),
            "LA12" => Ok(Self::Lean),
            "LW12" => Ok(Self::LeanWrapped),
            "PFX1" => Ok(Self::Prefix),
            "RMG0" => Ok(Self::RankSwitch),
            "RMA0" => Ok(Self::RankMass),
            "RSJ1" => Ok(Self::SplitJoint),
            "LMJ2" => Ok(Self::WideJoint),
            "LMJ1" => Ok(Self::MixJoint),
            "LMP1" => Ok(Self::MixProduct),
            "XGC1" => Ok(Self::ExtendedChain),
            "XGS1" => Ok(Self::ExtendedSmooth),
            "SGC1" => Ok(Self::SuccessorChain),
            "SGS1" => Ok(Self::SuccessorSmooth),
            "PJC1" => Ok(Self::PooledJoint),
            "PJP1" => Ok(Self::PooledProduct),
            "JAC1" => Ok(Self::JointTable),
            "JAP1" => Ok(Self::JointProduct),
            "ELS1" => Ok(Self::LengthCache),
            "ATD1" => Ok(Self::TrustDiscount),
            "ATC1" => Ok(Self::TrustChain),
            "ATS1" => Ok(Self::TrustSmooth),
            "MSC1" => Ok(Self::TimescaleChain),
            "MSS1" => Ok(Self::TimescaleSmooth),
            "ALC1" => Ok(Self::AlphabetChain),
            "ALS1" => Ok(Self::AlphabetSmooth),
            "RLC1" | "RRC1" => Ok(Self::RunSiteChain),
            "RLS1" | "RRS1" => Ok(Self::RunSiteSmooth),
            "TCH9" => Ok(Self::OddsChain),
            "TGF8" => Ok(Self::GeometryFixed),
            "TGS8" => Ok(Self::GeometrySmooth),
            "TGH8" => Ok(Self::GeometryChain),
            "TRH7" => Ok(Self::LocalResidualChain),
            "TRS7" => Ok(Self::LocalResidualScalar),
            "TTF6" => Ok(Self::ThirdFixed),
            "TTS6" => Ok(Self::ThirdSmooth),
            "TTH6" => Ok(Self::ThirdChain),
            "TKO5" => Ok(Self::SupportAllAdditive),
            "TKA5" => Ok(Self::SupportAdaptive),
            "TKH5" => Ok(Self::SupportChain),
            "TCI4" => Ok(Self::ContextIndependent),
            "TCA4" => Ok(Self::ContextAdaptive),
            "TCX4" => Ok(Self::ContextChain),
            "TCS3" => Ok(Self::CalibrationScalar),
            "TCH3" => Ok(Self::CalibrationChain),
            "TLB0" => Ok(Self::AllAdditive),
            "TLA2" => Ok(Self::LengthBase),
            "TLT2" => Ok(Self::LengthTensor),
            "TCB2" => Ok(Self::SymbolCounts),
            "TCF2" => Ok(Self::SymbolClasses),
            "TCA1" => Ok(Self::ChoiceBase),
            "TCT1" => Ok(Self::ChoiceTensor),
            "TBM9" => Ok(Self::Mixture),
            "TBA8" => Ok(Self::Additive),
            "TBT8" => Ok(Self::Interaction),
            "TBR4" => Ok(Self::Large),
            _ => Err("unsupported run model profile"),
        }
    }

    fn inner_profile(self) -> Self {
        match self {
            Self::ThirdFixed
            | Self::ThirdSmooth
            | Self::ThirdChain
            | Self::LocalResidualChain
            | Self::GeometryFixed
            | Self::GeometrySmooth
            | Self::GeometryChain
            | Self::OddsDirect
            | Self::OddsFixed
            | Self::OddsSmooth
            | Self::TimescaleChain
            | Self::Raster
            | Self::MixJoint
            | Self::MixProduct
            | Self::ExtendedChain
            | Self::ExtendedSmooth
            | Self::SuccessorChain
            | Self::SuccessorSmooth
            | Self::PooledJoint
            | Self::PooledProduct
            | Self::JointTable
            | Self::JointProduct
            | Self::LengthCache
            | Self::TrustDiscount
            | Self::TrustChain
            | Self::TrustSmooth
            | Self::TimescaleSmooth
            | Self::AlphabetChain
            | Self::AlphabetSmooth
            | Self::RunSiteChain
            | Self::RunSiteSmooth
            | Self::OddsChain
            | Self::LocalResidualScalar => Self::SupportAdaptive,
            other => other,
        }
    }

    fn predictor(self) -> Self {
        match self {
            Self::WideJoint | Self::RankSwitch | Self::RankMass | Self::SplitJoint => {
                Self::MixJoint
            }
            Self::WideProduct => Self::MixProduct,
            _ => self,
        }
    }

    fn max_block(self) -> usize {
        if matches!(self, Self::FourSymbols) {
            return 1 << 23;
        }
        if matches!(
            self,
            Self::MovingStride
                | Self::CallTargets
                | Self::MediumFields
                | Self::CompactFields
                | Self::RecordFields
        ) {
            return 1 << 22;
        }
        if matches!(
            self,
            Self::CalibratedLean
                | Self::CalibratedWrap
                | Self::Lean
                | Self::LeanWrapped
                | Self::Prefix
                | Self::Wrapped
                | Self::Fields
                | Self::LagFields
                | Self::WrappedFields
        ) {
            return 1 << 20;
        }
        if matches!(
            self,
            Self::WideJoint
                | Self::WideProduct
                | Self::RankSwitch
                | Self::RankMass
                | Self::SplitJoint
        ) {
            return 200_000_000;
        }
        if matches!(
            self,
            Self::Large
                | Self::Additive
                | Self::Interaction
                | Self::Mixture
                | Self::ChoiceBase
                | Self::ChoiceTensor
                | Self::SymbolCounts
                | Self::SymbolClasses
                | Self::LengthBase
                | Self::LengthTensor
                | Self::AllAdditive
                | Self::CalibrationScalar
                | Self::CalibrationChain
                | Self::ContextIndependent
                | Self::ContextAdaptive
                | Self::ContextChain
                | Self::SupportAllAdditive
                | Self::SupportAdaptive
                | Self::SupportChain
                | Self::ThirdFixed
                | Self::ThirdSmooth
                | Self::ThirdChain
                | Self::LocalResidualChain
                | Self::LocalResidualScalar
                | Self::GeometryFixed
                | Self::GeometrySmooth
                | Self::GeometryChain
                | Self::OddsDirect
                | Self::OddsFixed
                | Self::OddsSmooth
                | Self::TimescaleChain
                | Self::Raster
                | Self::MixJoint
                | Self::MixProduct
                | Self::ExtendedChain
                | Self::ExtendedSmooth
                | Self::SuccessorChain
                | Self::SuccessorSmooth
                | Self::PooledJoint
                | Self::PooledProduct
                | Self::JointTable
                | Self::JointProduct
                | Self::LengthCache
                | Self::TrustDiscount
                | Self::TrustChain
                | Self::TrustSmooth
                | Self::TimescaleSmooth
                | Self::AlphabetChain
                | Self::AlphabetSmooth
                | Self::RunSiteChain
                | Self::RunSiteSmooth
                | Self::OddsChain
        ) {
            MAX_BLOCK
        } else {
            MAX_BLOCK / 2
        }
    }
}

struct FrontContexts {
    magnitude: Vec<(u16, u8)>,
    residual: Vec<(u16, u8)>,
}
const HALF: u64 = 1 << 31;
const QUARTER: u64 = HALF / 2;

trait Bits {
    #[cfg(disagreement_probe)]
    fn begin_rank(&mut self, _front: u8, _older: u8, _first: bool) {}
    #[cfg(disagreement_probe)]
    fn end_rank(&mut self, _symbol: u8, _length: usize) {}
    #[cfg(disagreement_probe)]
    fn end_length(&mut self, _symbol: u8, _length: usize) {}
    fn split(&mut self, _left: u8, _right: u8, _depth: usize) {}
    fn completed(&mut self, _rank: usize, _length: usize, _byte: u8) {}
    fn fine_history(
        &mut self,
        _family: usize,
        _group: usize,
        _front: usize,
        recent: usize,
    ) -> usize {
        recent
    }
    fn weight_history(&mut self, _family: usize, _group: usize, recent: usize) -> usize {
        recent
    }
    fn observe_site(&mut self, _group: usize, _front: usize, _rare: bool) {}
    fn order_inputs(&mut self, _freq: [u16; 3], _support: usize, _family: usize) {}
    fn context(&mut self, _tag: usize, _front: u8, _older: u8, _third: u8, _geometry: usize) {}
    fn bit(&mut self, probability: &mut u16, expected: bool) -> bool;
}

#[derive(Clone, Copy)]
struct Lane {
    low: u64,
    high: u64,
    weight: u64,
    bias: i32,
}

struct ExtraContext {
    geometry_counts: Option<Vec<[u8; 2]>>,
    counts: Vec<[u8; 2]>,
    weights: [u64; 256],
    profile: Profile,
}

impl ExtraContext {
    fn bit<B: Bits>(&mut self, raw: &mut B, key: u64, tag: usize, p: u16, expected: bool) -> bool {
        let row = &mut self.counts[(key.wrapping_mul(11400714819323198485) >> 44) as usize];
        let support = match u16::from(row[0]) + u16::from(row[1]) {
            0..=3 => 0,
            4..=15 => 1,
            16..=63 => 2,
            _ => 3,
        };
        let w = &mut self.weights[support * 64 + (tag >> 8) * 16 + usize::from(p >> 8)];
        let base = u64::from(p);
        let local = if let Some(counts) = &self.geometry_counts {
            let prefix = ((key >> 8).wrapping_mul(11400714819323198485) >> 44) as usize;
            ContextSwitch::emission(counts[prefix], base)
        } else {
            base
        };
        let deep = ContextSwitch::emission(*row, local);
        let bit = mixture_bit(self.profile, raw, w, base, deep, expected);
        if let Some(counts) = &mut self.geometry_counts {
            let prefix = ((key >> 8).wrapping_mul(11400714819323198485) >> 44) as usize;
            observe_count(&mut counts[prefix], bit);
        }
        observe_count(row, bit);
        bit
    }
}

fn mixture_bit<B: Bits>(
    profile: Profile,
    raw: &mut B,
    w: &mut u64,
    base: u64,
    expert: u64,
    expected: bool,
) -> bool {
    let mut frequency = (((65536 - *w) * base + *w * expert + 32768) / 65536) as u16;
    let bit = raw.bit(&mut frequency, expected);
    if !matches!(
        profile,
        Profile::ThirdFixed | Profile::GeometryFixed | Profile::OddsFixed
    ) {
        let likelihood = |x| if bit { 4096 - x } else { x };
        let mass = *w * likelihood(expert);
        let posterior = 128 + 65280 * mass / ((65536 - *w) * likelihood(base) + mass);
        *w = if matches!(
            profile,
            Profile::ThirdSmooth
                | Profile::GeometrySmooth
                | Profile::OddsSmooth
                | Profile::AlphabetSmooth
                | Profile::RunSiteSmooth
        ) {
            (31 * *w + posterior + 16) / 32
        } else {
            posterior
        };
    }
    bit
}

fn observe_count(row: &mut [u8; 2], bit: bool) {
    row[usize::from(bit)] += 1;
    if u16::from(row[0]) + u16::from(row[1]) >= 192 {
        row[0] /= 2;
        row[1] /= 2;
    }
}

struct LocalResidual {
    rows: Vec<(u64, u32)>,
    clock: u64,
    scalar: bool,
}

impl LocalResidual {
    fn bit<B: Bits>(&mut self, raw: &mut B, key: usize, p: u16, expected: bool) -> bool {
        let (previous, stored) = &mut self.rows[key];
        let gap = (self.clock - *previous).min(4096);
        let w = ((4096 - gap) * u64::from(*stored) + gap * 32768 + 2048) / 4096;
        let base = u64::from(p);
        let half = 3 * base.min(4096 - base) / 4;
        let (low, high) = (base - half, base + half);
        let prediction = ((65536 - w) * low + w * high + 32768) / 65536;
        let mut frequency = prediction as u16;
        let bit = raw.bit(&mut frequency, expected);
        *stored = if self.scalar {
            let error = if bit { 0 } else { 4096 } - prediction as i64;
            (w as i64 + 4 * error).clamp(512, 65024) as u32
        } else {
            let obs = |q| if bit { 4096 - q } else { q };
            let mass = w * obs(high);
            (512 + 64512 * mass / ((65536 - w) * obs(low) + mass)) as u32
        };
        *previous = self.clock;
        self.clock += 1;
        bit
    }
}

#[derive(Clone, Copy, Default)]
struct FrequencyRow {
    expected: u32,
    observed: u32,
}

impl FrequencyRow {
    fn predict(&self, x: u64) -> u64 {
        let denom = u64::from(self.expected) + 32768;
        ((x * (u64::from(self.observed) + 32768) + denom / 2) / denom).clamp(1, 4095)
    }

    fn observe(&mut self, x: u32, rare: bool) {
        let event = u32::from(rare) * 4096;
        if self.expected + x > 4194304 || self.observed + event > 4194304 {
            self.expected /= 2;
            self.observed /= 2;
        }
        self.expected += x;
        self.observed += event;
    }
}

struct FrequencyCalibration {
    run_sites: Option<Vec<u8>>,
    coarse: [FrequencyRow; 104],
    fine: Vec<FrequencyRow>,
    weights: [u64; 416],
    history: [usize; 4],
    profile: Profile,
}

impl FrequencyCalibration {
    fn bit<B: Bits>(
        &mut self,
        raw: &mut B,
        family: usize,
        front: usize,
        p: u16,
        expected: bool,
    ) -> bool {
        let u = u64::from(p.min(4096 - p));
        let k = u.ilog2();
        let bin = 2 * k as usize + ((2 * (u - (1 << k))) >> k) as usize;
        let group = family * 26 + bin;
        let lane = group * 4 + raw.weight_history(family, group, self.history[family]);
        let coarse = &mut self.coarse[group];
        let site = self
            .run_sites
            .as_mut()
            .filter(|_| family == 2)
            .map(|rows| &mut rows[bin * 256 + front]);
        let slot = if let Some(last) = site.as_deref() {
            2 * (self.history[family] & 1) + usize::from(*last)
        } else {
            raw.fine_history(family, group, front, self.history[family])
        };
        let fine = &mut self.fine[(group * 4 + slot) * 256 + front];
        let local = coarse.predict(u);
        let adjusted = fine.predict(local);
        let q = if p > 2048 { 4096 - adjusted } else { adjusted };
        let w = &mut self.weights[lane];
        let bit = if matches!(self.profile, Profile::OddsDirect) {
            let mut frequency = q as u16;
            raw.bit(&mut frequency, expected)
        } else {
            mixture_bit(self.profile, raw, w, u64::from(p), q, expected)
        };
        let rare = bit == (p > 2048);
        if let Some(last) = site {
            *last = u8::from(rare);
        }
        raw.observe_site(group, front, rare);
        coarse.observe(u as u32, rare);
        fine.observe(local as u32, rare);
        self.history[family] = (2 * self.history[family] + usize::from(rare)) & 3;
        bit
    }
}

struct ContextSwitch {
    calibration: Option<FrequencyCalibration>,
    residual: Option<LocalResidual>,
    third: Option<ExtraContext>,
    short: Vec<[u8; 2]>,
    pair: Vec<[u8; 2]>,
    weights: Vec<[u64; 2]>,
    site: [usize; 5],
    profile: Profile,
}

impl ContextSwitch {
    fn new(profile: Profile) -> Self {
        Self {
            calibration: matches!(
                profile,
                Profile::OddsDirect
                    | Profile::OddsFixed
                    | Profile::OddsChain
                    | Profile::OddsSmooth
                    | Profile::TimescaleChain
                    | Profile::MixJoint
                    | Profile::MixProduct
                    | Profile::ExtendedChain
                    | Profile::ExtendedSmooth
                    | Profile::SuccessorChain
                    | Profile::SuccessorSmooth
                    | Profile::PooledJoint
                    | Profile::PooledProduct
                    | Profile::JointTable
                    | Profile::JointProduct
                    | Profile::LengthCache
                    | Profile::TrustDiscount
                    | Profile::TrustChain
                    | Profile::TrustSmooth
                    | Profile::TimescaleSmooth
                    | Profile::AlphabetChain
                    | Profile::RunSiteChain
                    | Profile::AlphabetSmooth
                    | Profile::RunSiteSmooth
            )
            .then(|| FrequencyCalibration {
                run_sites: matches!(
                    profile,
                    Profile::TimescaleChain
                        | Profile::MixJoint
                        | Profile::MixProduct
                        | Profile::ExtendedChain
                        | Profile::ExtendedSmooth
                        | Profile::SuccessorChain
                        | Profile::SuccessorSmooth
                        | Profile::PooledJoint
                        | Profile::PooledProduct
                        | Profile::JointTable
                        | Profile::JointProduct
                        | Profile::LengthCache
                        | Profile::TrustDiscount
                        | Profile::TrustChain
                        | Profile::TrustSmooth
                        | Profile::TimescaleSmooth
                        | Profile::AlphabetChain
                        | Profile::RunSiteChain
                        | Profile::AlphabetSmooth
                        | Profile::RunSiteSmooth
                )
                .then(|| vec![0; 26 * 256]),
                coarse: [FrequencyRow::default(); 104],
                fine: vec![FrequencyRow::default(); 416 * 256],
                weights: [32768; 416],
                history: [0; 4],
                profile,
            }),
            residual: matches!(
                profile,
                Profile::LocalResidualChain | Profile::LocalResidualScalar
            )
            .then(|| LocalResidual {
                rows: vec![(0, 32768); 1 << 20],
                clock: 1,
                scalar: matches!(profile, Profile::LocalResidualScalar),
            }),
            short: vec![[0; 2]; 1 << 18],
            pair: vec![[0; 2]; 1 << 20],
            weights: vec![
                [16384; 2];
                if matches!(
                    profile.inner_profile(),
                    Profile::SupportAllAdditive | Profile::SupportAdaptive | Profile::SupportChain
                ) {
                    256
                } else {
                    64
                }
            ],
            site: [0; 5],
            third: matches!(
                profile,
                Profile::ThirdFixed
                    | Profile::ThirdSmooth
                    | Profile::ThirdChain
                    | Profile::GeometryFixed
                    | Profile::GeometrySmooth
                    | Profile::GeometryChain
            )
            .then(|| ExtraContext {
                geometry_counts: matches!(
                    profile,
                    Profile::GeometryFixed | Profile::GeometrySmooth | Profile::GeometryChain
                )
                .then(|| vec![[0; 2]; 1 << 20]),
                counts: vec![[0; 2]; 1 << 20],
                weights: [32768; 256],
                profile,
            }),
            profile: profile.inner_profile(),
        }
    }

    fn emission(row: [u8; 2], prior: u64) -> u64 {
        let zeros = u64::from(row[0]);
        ((4096 * zeros + 16 * prior) / (16 + zeros + u64::from(row[1]))).clamp(1, 4095)
    }

    fn bit<B: Bits>(&mut self, raw: &mut B, p: &mut u16, expected: bool) -> bool {
        let [tag, front, older, third, geometry] = self.site;
        let short = &mut self.short[tag * 256 + front];
        let key = ((tag as u32 * 256 + front as u32) * 256 + older as u32).wrapping_mul(2654435761);
        let pair = &mut self.pair[(key >> 12) as usize];
        let base = u64::from(*p);
        let local = Self::emission(*short, base);
        let deep = Self::emission(*pair, local);
        let support = if matches!(
            self.profile,
            Profile::SupportAllAdditive | Profile::SupportAdaptive | Profile::SupportChain
        ) {
            match u16::from(pair[0]) + u16::from(pair[1]) {
                0..=3 => 0,
                4..=15 => 1,
                16..=63 => 2,
                _ => 3,
            }
        } else {
            0
        };
        let w = &mut self.weights[support * 64 + (tag >> 8) * 16 + (base as usize >> 8)];
        let wb = 65536 - w[0] - w[1];
        let mut mixed = ((wb * base + w[0] * local + w[1] * deep + 32768) / 65536) as u16;
        raw.order_inputs([base as u16, local as u16, deep as u16], support, tag >> 9);
        let bit = if let Some(model) = &mut self.third {
            let prefix = tag as u64 * 256 + front as u64;
            let key = if model.geometry_counts.is_some() {
                (prefix * 16 + geometry as u64) * 256 + older as u64
            } else {
                (prefix * 256 + older as u64) * 256 + third as u64
            };
            model.bit(raw, key, tag, mixed, expected)
        } else if let Some(model) = &mut self.calibration {
            model.bit(raw, tag >> 8, front, mixed, expected)
        } else if let Some(model) = &mut self.residual {
            model.bit(raw, (key >> 12) as usize, mixed, expected)
        } else {
            raw.bit(&mut mixed, expected)
        };
        if !matches!(self.profile, Profile::ContextIndependent) {
            let obs = |q| if bit { 4096 - q } else { q };
            let a = w[0] * obs(local);
            let b = w[1] * obs(deep);
            let sum = wb * obs(base) + a + b;
            if matches!(
                self.profile,
                Profile::SupportAllAdditive | Profile::SupportAdaptive | Profile::ContextAdaptive
            ) {
                // Smooth responsibilities for 32 observations and retain a common prior.
                for (weight, mass) in w.iter_mut().zip([a, b]) {
                    let target = 64 + 65280 * mass / sum;
                    *weight = (31 * *weight + target + 16) / 32;
                }
            } else {
                w[0] = 64 + 65280 * a / sum;
                w[1] = 64 + 65280 * b / sum;
            }
        }
        observe_count(short, bit);
        observe_count(pair, bit);
        adapt(p, bit);
        bit
    }
}

mod prefix_mix;
mod quad;
mod run_alphabet;
mod run_length_cache;
mod run_mix;
mod run_timescales;

struct Calibrated<B> {
    cache: Option<Box<run_length_cache::LengthCache>>,
    scales: Option<Box<run_timescales::Timescales>>,
    alphabet: Option<Box<run_alphabet::RunAlphabet>>,
    contexts: Option<ContextSwitch>,
    raw: B,
    lanes: Option<Box<[Lane; 64]>>,
    chain: bool,
    length: bool,
}

impl<B: Bits> Calibrated<B> {
    fn new(raw: B, profile: Profile) -> Self {
        let lanes = matches!(
            profile,
            Profile::CalibrationScalar | Profile::CalibrationChain
        )
        .then(|| {
            Box::new(
                [Lane {
                    low: 16384,
                    high: 16384,
                    weight: 32768,
                    bias: 0,
                }; 64],
            )
        });
        Self {
            cache: matches!(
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
                    | Profile::LengthCache
            )
            .then(|| Box::new(run_length_cache::LengthCache::new())),
            scales: matches!(
                profile,
                Profile::TimescaleChain
                    | Profile::MixJoint
                    | Profile::MixProduct
                    | Profile::ExtendedChain
                    | Profile::ExtendedSmooth
                    | Profile::SuccessorChain
                    | Profile::SuccessorSmooth
                    | Profile::PooledJoint
                    | Profile::PooledProduct
                    | Profile::JointTable
                    | Profile::JointProduct
                    | Profile::LengthCache
                    | Profile::TrustDiscount
                    | Profile::TrustChain
                    | Profile::TrustSmooth
                    | Profile::TimescaleSmooth
            )
            .then(|| Box::new(run_timescales::Timescales::new(profile))),
            alphabet: matches!(profile, Profile::AlphabetChain | Profile::AlphabetSmooth)
                .then(|| Box::new(run_alphabet::RunAlphabet::new())),
            contexts: matches!(
                profile.inner_profile(),
                Profile::ContextIndependent
                    | Profile::ContextAdaptive
                    | Profile::ContextChain
                    | Profile::SupportAllAdditive
                    | Profile::SupportAdaptive
                    | Profile::SupportChain
            )
            .then(|| ContextSwitch::new(profile)),
            raw,
            lanes,
            chain: matches!(profile, Profile::CalibrationChain),
            length: false,
        }
    }
}

impl<B: Bits> Bits for Calibrated<B> {
    fn split(&mut self, l: u8, r: u8, d: usize) {
        self.raw.split(l, r, d);
    }
    fn context(&mut self, tag: usize, front: u8, older: u8, third: u8, geometry: usize) {
        self.raw.context(tag, front, older, third, geometry);
        if let Some(model) = &mut self.contexts {
            model.site = [
                tag,
                usize::from(front),
                usize::from(older),
                usize::from(third),
                geometry,
            ];
        }
    }
    fn bit(&mut self, general: &mut u16, expected: bool) -> bool {
        if let Some(model) = &mut self.contexts {
            if let Some(cache) = self.cache.as_mut().filter(|c| c.active) {
                return model.bit(
                    &mut run_length_cache::LengthBits {
                        model: cache,
                        raw: &mut self.raw,
                    },
                    general,
                    expected,
                );
            }
            if let Some(model_scales) = self.scales.as_mut().filter(|s| s.active) {
                return model.bit(
                    &mut run_timescales::TimescaleBits {
                        model: model_scales,
                        raw: &mut self.raw,
                    },
                    general,
                    expected,
                );
            }
            if let Some(alphabet) = self.alphabet.as_mut().filter(|a| a.active()) {
                return model.bit(
                    &mut run_alphabet::AlphabetBits {
                        model: alphabet,
                        raw: &mut self.raw,
                    },
                    general,
                    expected,
                );
            }
            return model.bit(&mut self.raw, general, expected);
        }
        let Some(lanes) = &mut self.lanes else {
            return self.raw.bit(general, expected);
        };
        let p = u64::from(*general);
        let lane = &mut lanes[usize::from(self.length) * 32 + usize::from(*general) / 128];
        let d = p.min(4096 - p) / 4;
        let mid = 65536 - lane.low - lane.high;
        let q = if self.chain {
            (lane.low * (p - d) + mid * p + lane.high * (p + d) + 32768) / 65536
        } else {
            (p as i32 + lane.bias.clamp(-(d as i32), d as i32)) as u64
        };
        let mut mixed = ((lane.weight * q + (65536 - lane.weight) * p + 32768) / 65536) as u16;
        let bit = self.raw.bit(&mut mixed, expected);
        let observed = |v: u64| if bit { 4096 - v } else { v };
        let mass = lane.weight * observed(q);
        let total = mass + (65536 - lane.weight) * observed(p);
        lane.weight = ((65536 * mass + total / 2) / total).clamp(1, 65535);
        if self.chain {
            let low = lane.low * observed(p - d);
            let high = lane.high * observed(p + d);
            let norm = low + mid * observed(p) + high;
            lane.low = 128 + 65024 * low / norm;
            lane.high = 128 + 65024 * high / norm;
        } else {
            let residual = if bit { 0 } else { 4096 } - p as i32;
            lane.bias += (residual - lane.bias) / 32;
        }
        adapt(general, bit);
        bit
    }
}

fn adapt(probability: &mut u16, bit: bool) {
    let value = u32::from(*probability);
    let next = if bit {
        value - (value >> 5).max(1)
    } else {
        value + ((SCALE - value) >> 5).max(1)
    };
    *probability = next.clamp(1, SCALE - 1) as u16;
}

struct Encoder {
    low: u64,
    high: u64,
    pending: usize,
    bytes: Vec<u8>,
    byte: u8,
    used: u8,
}

impl Encoder {
    fn new() -> Self {
        Self {
            low: 0,
            high: u32::MAX as u64,
            pending: 0,
            bytes: Vec::new(),
            byte: 0,
            used: 0,
        }
    }

    fn emit(&mut self, bit: bool) {
        self.byte = (self.byte << 1) | u8::from(bit);
        self.used += 1;
        if self.used == 8 {
            self.bytes.push(self.byte);
            self.used = 0;
            self.byte = 0;
        }
    }

    fn emit_pending(&mut self, bit: bool) {
        self.emit(bit);
        for _ in 0..self.pending {
            self.emit(!bit);
        }
        self.pending = 0;
    }

    fn finish(mut self) -> Vec<u8> {
        self.pending += 1;
        self.emit_pending(self.low >= QUARTER);
        if self.used != 0 {
            self.bytes.push(self.byte << (8 - self.used));
        }
        self.bytes
    }
}

impl Bits for Encoder {
    fn bit(&mut self, probability: &mut u16, bit: bool) -> bool {
        let middle = self.low + (((self.high - self.low + 1) * u64::from(*probability)) >> 12);
        if bit {
            self.low = middle;
        } else {
            self.high = middle - 1;
        }
        loop {
            let shift = if self.high < HALF {
                self.emit_pending(false);
                0
            } else if self.low >= HALF {
                self.emit_pending(true);
                HALF
            } else if self.low >= QUARTER && self.high < HALF + QUARTER {
                self.pending += 1;
                QUARTER
            } else {
                break;
            };
            self.low = (self.low - shift) << 1;
            self.high = ((self.high - shift) << 1) | 1;
        }
        adapt(probability, bit);
        bit
    }
}

struct Decoder<'a> {
    low: u64,
    high: u64,
    value: u64,
    source: &'a [u8],
    at: usize,
}

impl<'a> Decoder<'a> {
    fn new(source: &'a [u8]) -> Self {
        let mut reader = Self {
            low: 0,
            high: u32::MAX as u64,
            value: 0,
            source,
            at: 0,
        };
        for _ in 0..32 {
            reader.value = (reader.value << 1) | reader.read();
        }
        reader
    }

    fn read(&mut self) -> u64 {
        let result = self
            .source
            .get(self.at / 8)
            .map_or(0, |byte| (byte >> (7 - self.at % 8)) & 1);
        self.at += 1;
        u64::from(result)
    }
}

impl Bits for Decoder<'_> {
    fn bit(&mut self, probability: &mut u16, _: bool) -> bool {
        let middle = self.low + (((self.high - self.low + 1) * u64::from(*probability)) >> 12);
        let bit = self.value >= middle;
        if bit {
            self.low = middle;
        } else {
            self.high = middle - 1;
        }
        loop {
            let shift = if self.high < HALF {
                0
            } else if self.low >= HALF {
                HALF
            } else if self.low >= QUARTER && self.high < HALF + QUARTER {
                QUARTER
            } else {
                break;
            };
            self.low = (self.low - shift) << 1;
            self.high = ((self.high - shift) << 1) | 1;
            self.value = ((self.value - shift) << 1) | self.read();
        }
        adapt(probability, bit);
        bit
    }
}

const INITIAL: u16 = (SCALE / 2) as u16;

fn blend_bit(
    coder: &mut impl Bits,
    general: &mut u16,
    specific: &mut (u16, u8),
    expected: bool,
) -> bool {
    let weight = u32::from(specific.1);
    let mut probability =
        ((u32::from(*general) * (64 - weight) + u32::from(specific.0) * weight) >> 6) as u16;
    let bit = coder.bit(&mut probability, expected);
    adapt(general, bit);
    adapt(&mut specific.0, bit);
    specific.1 = (specific.1 + 1).min(32);
    bit
}

struct ReturnModel {
    dense: Vec<[u16; 2]>,
    front_bias: Vec<i32>,
    older_bias: Vec<i32>,
    front_core: Vec<[i32; 4]>,
    older_core: Vec<[i32; 4]>,
    interaction: bool,
}

impl ReturnModel {
    fn new(interaction: bool) -> Self {
        Self {
            dense: vec![[0; 2]; 64 * 64 * 16],
            front_bias: vec![0; 64 * 16],
            older_bias: vec![0; 64],
            front_core: vec![[0; 4]; 64 * 16],
            older_core: (0..64u32)
                .map(|i| {
                    std::array::from_fn(|k| {
                        let h = (i + 1).wrapping_mul(2654435761).rotate_left(7 * k as u32);
                        if h >> 31 == 0 { -64 } else { 64 }
                    })
                })
                .collect(),
            interaction,
        }
    }

    fn predict(&self, general: u16, front: usize, older: usize) -> (i32, u16) {
        let row = self.dense[front * 64 + older];
        let left = self.front_core[front];
        let right = self.older_core[older];
        let product = if self.interaction {
            left.iter().zip(right).map(|(a, b)| a * b).sum::<i32>() / 64
        } else {
            0
        };
        let prior =
            (i32::from(general) + self.front_bias[front] + self.older_bias[older] + product)
                .clamp(1, 4095);
        let p = ((16 * prior + i32::from(row[0]) * 4096) / (16 + i32::from(row[0] + row[1])))
            .clamp(1, 4095) as u16;
        (prior, p)
    }

    fn observe(&mut self, front: usize, older: usize, prior: i32, bit: bool) {
        let row = &mut self.dense[front * 64 + older];
        let left = self.front_core[front];
        let right = self.older_core[older];
        let error = if bit { -prior } else { 4096 - prior };
        self.front_bias[front] = (self.front_bias[front] + error / 64).clamp(-2048, 2048);
        self.older_bias[older] = (self.older_bias[older] + error / 128).clamp(-2048, 2048);
        if self.interaction {
            for k in 0..4 {
                self.front_core[front][k] = (left[k] + error * right[k] / 16384).clamp(-256, 256);
                self.older_core[older][k] = (right[k] + error * left[k] / 32768).clamp(-256, 256);
            }
        }
        row[usize::from(bit)] += 1;
        if row[0] + row[1] >= 256 {
            row[0] /= 2;
            row[1] /= 2;
        }
    }
}

#[derive(Clone, Copy, Default)]
struct ClassRow {
    counts: [[u16; 16]; 2],
    total: u16,
}

// RFC 0420. Only the compact research build reserves row zero.
#[cfg(not(compact_choice))]
struct PairRows(Vec<ClassRow>);

#[cfg(not(compact_choice))]
impl PairRows {
    fn new() -> Self {
        Self(vec![ClassRow::default(); 65536])
    }
    fn get(&self, key: usize) -> &ClassRow {
        &self.0[key]
    }
    fn touch(&mut self, key: usize) -> &mut ClassRow {
        &mut self.0[key]
    }
}

#[cfg(compact_choice)]
struct PairRows {
    ids: Vec<u32>,
    rows: Vec<ClassRow>,
}

#[cfg(compact_choice)]
impl PairRows {
    fn new() -> Self {
        let mut rows = Vec::with_capacity(65537);
        rows.push(ClassRow::default());
        Self {
            ids: vec![0; 65536],
            rows,
        }
    }
    fn get(&self, key: usize) -> &ClassRow {
        &self.rows[self.ids[key] as usize]
    }
    fn touch(&mut self, key: usize) -> &mut ClassRow {
        if self.ids[key] == 0 {
            self.rows.push(ClassRow::default());
            self.ids[key] = (self.rows.len() - 1) as u32;
        }
        let i = self.ids[key] as usize;
        &mut self.rows[i]
    }
}

#[test]
fn choice_rows_cover_every_key() {
    let mut p = PairRows::new();
    for k in (0..65536).rev() {
        assert_eq!(p.get(k).total, 0);
        p.touch(k).total = k as u16;
    }
    #[cfg(compact_choice)]
    {
        assert_eq!(p.rows.len(), 65537);
        assert_eq!(p.rows[0].total, 0);
    }
    for k in 0..65536 {
        assert_eq!(p.get(k).total, k as u16);
    }
    let mut m = SymbolCounts::new(true);
    for _ in 0..10000 {
        m.observe(1, 2, 3);
    }
    let row = m.pairs.as_ref().unwrap().get(258);
    assert_eq!(row.total, 1808);
    assert_eq!(row.counts[1][3], 1808);
}

struct SymbolCounts {
    symbols: Vec<[u16; 256]>,
    marginals: Vec<ClassRow>,
    pairs: Option<PairRows>,
}

impl ClassRow {
    fn record(&mut self, byte: usize) {
        self.total += 1;
        self.counts[0][byte >> 4] += 1;
        self.counts[1][byte & 15] += 1;
    }
}

impl SymbolCounts {
    fn new(classes: bool) -> Self {
        Self {
            symbols: vec![[0; 256]; 256],
            marginals: vec![ClassRow::default(); 256],
            pairs: classes.then(PairRows::new),
        }
    }

    fn observe(&mut self, f: usize, o: usize, c: usize) {
        let row = &mut self.symbols[f];
        if self.marginals[f].total == 8192 {
            let m = &mut self.marginals[f];
            *m = ClassRow::default();
            for (byte, x) in row.iter_mut().enumerate() {
                *x /= 2;
                m.total += *x;
                m.counts[0][byte >> 4] += *x;
                m.counts[1][byte & 15] += *x;
            }
        }
        row[c] += 1;
        self.marginals[f].record(c);
        if let Some(pairs) = &mut self.pairs {
            let row = pairs.touch(f * 256 + o);
            if row.total == 2048 {
                row.total /= 2;
                for x in row.counts.iter_mut().flatten() {
                    *x /= 2;
                }
            }
            row.record(c);
        }
    }

    fn score(&self, f: usize, o: usize, c: usize) -> u64 {
        let base = u64::from(self.symbols[f][c]) + 1;
        let Some(pairs) = &self.pairs else {
            return base * 65536;
        };
        let m = &self.marginals[f];
        let row = pairs.get(f * 256 + o);
        let ratio = |axis: usize, group: usize| {
            let marginal = u64::from(m.counts[axis][group]) + 16;
            let evidence = u64::from(row.counts[axis][group]) * (u64::from(m.total) + 256);
            (evidence + 32 * marginal) * 32768 / ((u64::from(row.total) + 32) * marginal)
        };
        base * (ratio(0, c >> 4) + ratio(1, c & 15))
    }
}

struct RankChoice {
    front_bias: Vec<i32>,
    older_bias: Vec<i32>,
    history: Vec<[i32; 4]>,
    symbol: Vec<[i32; 4]>,
    tensor: bool,
    symbols: Option<SymbolCounts>,
}

impl RankChoice {
    fn new(profile: Profile) -> Self {
        let tensor = matches!(profile, Profile::ChoiceTensor);
        let allocate = tensor || !cfg!(compact_choice);
        Self {
            front_bias: vec![0; 65536],
            older_bias: vec![0; 65536],
            history: vec![[0; 4]; if allocate { 65536 } else { 0 }],
            symbol: (0..if allocate { 256u32 } else { 0 })
                .map(|i| {
                    std::array::from_fn(|k| {
                        let h = (i + 1).wrapping_mul(2654435761).rotate_left(7 * k as u32);
                        if h >> 31 == 0 { -64 } else { 64 }
                    })
                })
                .collect(),
            symbols: matches!(profile, Profile::SymbolCounts | Profile::SymbolClasses)
                .then(|| SymbolCounts::new(matches!(profile, Profile::SymbolClasses))),
            tensor,
        }
    }

    fn bit(
        &mut self,
        coder: &mut impl Bits,
        general: &mut u16,
        history: [u8; 2],
        candidates: [u8; 2],
        expected: bool,
    ) -> bool {
        let [f, o] = history.map(usize::from);
        let [a, b] = candidates.map(usize::from);

        let mut correction = self.front_bias[f * 256 + a] - self.front_bias[f * 256 + b]
            + self.older_bias[o * 256 + a]
            - self.older_bias[o * 256 + b];
        if self.tensor {
            let row = &self.history[f * 256 + o];
            correction += (0..4)
                .map(|k| row[k] * (self.symbol[a][k] - self.symbol[b][k]))
                .sum::<i32>()
                / 64;
        }
        let prior = (i32::from(*general) + correction).clamp(1, 4095);
        let mut p = if let Some(symbols) = &self.symbols {
            let left = symbols.score(f, o, a);
            let right = symbols.score(f, o, b);
            ((prior as u64 + 4096 * left / (left + right)) / 2).clamp(1, 4095) as u16
        } else {
            prior as u16
        };
        let bit = coder.bit(&mut p, expected);
        let error = if bit { -prior } else { 4096 - prior };
        if a != b {
            for (table, offset, rate) in [
                (&mut self.front_bias, f * 256, 64),
                (&mut self.older_bias, o * 256, 128),
            ] {
                table[offset + a] = (table[offset + a] + error / rate).clamp(-2048, 2048);
                table[offset + b] = (table[offset + b] - error / rate).clamp(-2048, 2048);
            }
            if self.tensor {
                let row = &mut self.history[f * 256 + o];
                for (k, h) in row.iter_mut().enumerate() {
                    let step = error * *h / 32768;
                    *h = (*h + error * (self.symbol[a][k] - self.symbol[b][k]) / 32768)
                        .clamp(-256, 256);
                    self.symbol[a][k] = (self.symbol[a][k] + step).clamp(-256, 256);
                    self.symbol[b][k] = (self.symbol[b][k] - step).clamp(-256, 256);
                }
            }
        }
        adapt(general, bit);
        bit
    }
}

struct ExpertPair {
    model: ReturnModel,
    additive: Option<ReturnModel>,
    weight: u64,
}

impl ExpertPair {
    fn new(interaction: bool, mixture: bool) -> Self {
        Self {
            model: ReturnModel::new(interaction),
            additive: mixture.then(|| ReturnModel::new(false)),
            weight: 32768,
        }
    }

    fn bit(
        &mut self,
        coder: &mut impl Bits,
        general: &mut u16,
        [i, o]: [usize; 2],
        expected: bool,
        temper: bool,
    ) -> bool {
        let temper = |p: u16| if temper { (p + *general) / 2 } else { p };
        let (prior, raw) = self.model.predict(*general, i, o);
        let tensor = temper(raw);
        let bit = if let Some(additive) = &mut self.additive {
            let (base_prior, raw_base) = additive.predict(*general, i, o);
            let base = temper(raw_base);
            let tw = self.weight;
            let aw = 65536 - tw;
            let mut p = ((tw * u64::from(tensor) + aw * u64::from(base) + 32768) / 65536) as u16;
            let bit = coder.bit(&mut p, expected);
            let likelihood = |p: u16| u64::from(if bit { 4096 - p } else { p });
            let evidence = tw * likelihood(tensor);
            let total = evidence + aw * likelihood(base);
            self.weight = ((65536 * evidence + total / 2) / total).clamp(1, 65535);
            additive.observe(i, o, base_prior, bit);
            bit
        } else {
            let mut p = tensor;
            coder.bit(&mut p, expected)
        };
        self.model.observe(i, o, prior, bit);
        adapt(general, bit);
        bit
    }
}

struct Runs {
    choice: Option<RankChoice>,
    first: bool,
    returns: Option<ExpertPair>,
    lengths: Vec<ExpertPair>,
    previous_length: [u8; 256],
    rank_magnitude: Vec<u16>,
    rank_bits: Vec<u16>,
    front: Option<FrontContexts>,
    length_cap: usize,
    length_magnitude: Vec<u16>,
    length_bits: Vec<u16>,
    order: [u8; 256],
    rank_log: usize,
    length_log: usize,
}

impl Runs {
    fn new(profile: Profile) -> Self {
        let profile = profile.inner_profile();
        let profile = if matches!(profile, Profile::SupportAllAdditive) {
            Profile::AllAdditive
        } else if matches!(
            profile,
            Profile::CalibrationScalar
                | Profile::CalibrationChain
                | Profile::ContextIndependent
                | Profile::ContextAdaptive
                | Profile::ContextChain
                | Profile::SupportAdaptive
                | Profile::SupportChain
        ) {
            Profile::LengthTensor
        } else {
            profile
        };
        let all_additive = matches!(profile, Profile::AllAdditive);
        let lengths = match profile {
            Profile::LengthBase | Profile::LengthTensor | Profile::AllAdditive => (0..3)
                .map(|_| {
                    let tensor = matches!(profile, Profile::LengthTensor);
                    ExpertPair::new(tensor, tensor)
                })
                .collect(),
            _ => Vec::new(),
        };
        let profile = if all_additive {
            Profile::SymbolCounts
        } else if lengths.is_empty() {
            profile
        } else {
            Profile::SymbolClasses
        };
        let length_cap = profile.max_block().ilog2() as usize;
        let width = length_cap + 1;
        Self {
            first: true,
            choice: matches!(
                profile,
                Profile::ChoiceBase
                    | Profile::ChoiceTensor
                    | Profile::SymbolCounts
                    | Profile::SymbolClasses
            )
            .then(|| RankChoice::new(profile)),
            lengths,
            previous_length: [0; 256],
            returns: match profile {
                Profile::Base | Profile::Front | Profile::Large => None,
                Profile::Additive => Some(ExpertPair::new(false, false)),
                _ if all_additive => Some(ExpertPair::new(false, false)),
                Profile::Interaction => Some(ExpertPair::new(true, false)),
                _ => Some(ExpertPair::new(true, true)),
            },
            rank_magnitude: vec![INITIAL; 9 * 8 * 9],
            rank_bits: vec![INITIAL; 9 * 8 * 512],
            front: matches!(profile, Profile::Front).then(|| FrontContexts {
                magnitude: vec![(INITIAL, 0); 256 * 9 * 8 * 9],
                residual: vec![(INITIAL, 0); 256 * 9 * 8 * 512],
            }),
            length_cap,
            length_magnitude: vec![INITIAL; 256 * 9 * 4 * width],
            length_bits: vec![INITIAL; 256 * 9 * width * width],
            order: std::array::from_fn(|i| i as u8),
            rank_log: 0,
            length_log: 0,
        }
    }

    fn rank(&mut self, coder: &mut impl Bits, value: usize) -> usize {
        let log = value.ilog2() as usize;
        let context = self.rank_log * 8 + self.length_log.min(7);
        let front = usize::from(self.order[0]) * 9 * 8 + context;
        let mut level = 0;
        while level < 8 {
            coder.context(
                level,
                self.order[0],
                self.order[1],
                self.order[2],
                self.rank_log.min(3) * 4 + self.length_log.min(3),
            );
            let mid = (2usize << level) - usize::from(self.first);
            coder.split(
                self.order[(mid - 1).min(255)],
                self.order[mid.min(255)],
                level,
            );
            let general = &mut self.rank_magnitude[context * 9 + level];
            let bit = if let Some(model) = self.returns.as_mut().filter(|_| level == 0) {
                let state = self.rank_log.min(3) * 4 + self.length_log.min(3);
                let i = usize::from(self.order[0] & 63) * 16 + state;
                let o = usize::from(self.order[1] & 63);
                model.bit(coder, general, [i, o], level < log, false)
            } else if let Some(model) = &mut self.front {
                blend_bit(
                    coder,
                    general,
                    &mut model.magnitude[front * 9 + level],
                    level < log,
                )
            } else {
                coder.bit(general, level < log)
            };
            if !bit {
                break;
            }
            level += 1;
        }
        let mut prefix = 1;
        for shift in (0..level).rev() {
            coder.context(
                256 + (prefix & 255),
                self.order[0],
                self.order[1],
                self.order[2],
                self.rank_log.min(3) * 4 + self.length_log.min(3),
            );
            let mid = ((2 * prefix + 1) << shift) - usize::from(self.first);
            coder.split(
                self.order[(mid - 1).min(255)],
                self.order[mid.min(255)],
                shift,
            );
            let general = &mut self.rank_bits[context * 512 + prefix];
            let expected = value & (1 << shift) != 0;
            let bit = if let Some(model) = self.choice.as_mut().filter(|_| shift == 0) {
                let rank = 2 * prefix - usize::from(self.first);
                let choices = [self.order[rank.min(255)], self.order[(rank + 1).min(255)]];
                model.bit(
                    coder,
                    general,
                    [self.order[0], self.order[1]],
                    choices,
                    expected,
                )
            } else if let Some(model) = &mut self.front {
                blend_bit(
                    coder,
                    general,
                    &mut model.residual[front * 512 + prefix],
                    expected,
                )
            } else {
                coder.bit(general, expected)
            };
            prefix = prefix * 2 + usize::from(bit);
        }
        self.first = false;
        self.rank_log = level;
        prefix
    }

    fn symbol(&mut self, rank: usize) -> u8 {
        let byte = self.order[rank];
        if let Some(symbols) = self
            .choice
            .as_mut()
            .and_then(|choice| choice.symbols.as_mut())
        {
            symbols.observe(
                self.order[0] as usize,
                self.order[1] as usize,
                byte as usize,
            );
        }
        self.order.copy_within(..rank, 1);
        self.order[0] = byte;
        byte
    }

    fn length(&mut self, coder: &mut impl Bits, value: usize, byte: u8) -> usize {
        let log = value.ilog2() as usize;
        let context = usize::from(byte) * 9 + self.rank_log;
        let width = self.length_cap + 1;
        let mag = (context * 4 + self.length_log.min(3)) * width;
        let mut level = 0;
        while level < self.length_cap {
            coder.context(
                512 + level,
                byte,
                self.order[1],
                self.order[2],
                self.rank_log.min(3) * 4 + self.length_log.min(3),
            );
            let general = &mut self.length_magnitude[mag + level];
            let bit = if let Some(model) = self.lengths.get_mut(level) {
                let state = usize::from(self.previous_length[usize::from(byte)].min(3)) * 4
                    + self.length_log.min(3);
                model.bit(
                    coder,
                    general,
                    [
                        usize::from(byte & 63) * 16 + state,
                        usize::from(self.order[1] & 63),
                    ],
                    level < log,
                    true,
                )
            } else {
                coder.bit(general, level < log)
            };
            if !bit {
                break;
            }
            level += 1;
        }
        let mut result = 1;
        for shift in (0..level).rev() {
            coder.context(
                768 + (result & 255),
                byte,
                self.order[1],
                self.order[2],
                self.rank_log.min(3) * 4 + self.length_log.min(3),
            );
            let bit = coder.bit(
                &mut self.length_bits[(context * width + level) * width + shift],
                value & (1 << shift) != 0,
            );
            result = result * 2 + usize::from(bit);
        }
        self.previous_length[usize::from(byte)] = level as u8;
        self.length_log = level;
        result
    }
}

fn encode(
    input: &[u8],
    profile: Profile,
    trace: Option<&mut Vec<u8>>,
) -> Result<Vec<u8>, &'static str> {
    Ok(match profile {
        Profile::LagFields => prefix_mix::encode_lags(input),
        Profile::RecordFields => prefix_mix::encode_records(input),
        Profile::CompactFields => prefix_mix::encode_compact(input),
        Profile::FourSymbols => return quad::encode(input),
        Profile::CallTargets => prefix_mix::encode_rows::<true>(input),
        Profile::MovingStride => prefix_mix::encode_rows::<false>(input),
        Profile::CalibratedLean => prefix_mix::encode::<true, true>(input),
        Profile::Lean => prefix_mix::encode::<false, true>(input),
        Profile::Prefix => prefix_mix::encode::<false, false>(input),
        Profile::Fields | Profile::MediumFields => prefix_mix::encode::<true, false>(input),
        Profile::CalibratedWrap => prefix_mix::wrap::encode::<true, true>(input),
        Profile::LeanWrapped => prefix_mix::wrap::encode::<false, true>(input),
        Profile::Wrapped => prefix_mix::wrap::encode::<false, false>(input),
        Profile::WrappedFields => prefix_mix::wrap::encode::<true, false>(input),
        _ => {
            let method = profile;
            let profile = method.predictor();
            if matches!(profile, Profile::Raster) {
                return Ok(run_mix::encode_rows(input));
            }
            let mut coder = Calibrated::new(run_mix::Wrapper::new(Encoder::new(), method), profile);
            encode_runs(input, profile, trace, &mut coder);
            coder.raw.raw.finish()
        }
    })
}

fn encode_runs<B: Bits>(
    input: &[u8],
    profile: Profile,
    mut trace: Option<&mut Vec<u8>>,
    coder: &mut Calibrated<B>,
) {
    let mut model = Runs::new(profile);
    let mut at = 0;
    let mut previous_runs = 0;
    while let Some(&symbol) = input.get(at) {
        let length = input[at..]
            .iter()
            .take_while(|&&byte| byte == symbol)
            .count();
        let rank = model
            .order
            .iter()
            .position(|&byte| byte == symbol)
            .expect("permutation");
        if let Some(output) = &mut trace {
            if previous_runs >= 2 {
                let context = model.rank_log * 8 + model.length_log.min(7);
                let state = model.rank_log.min(3) * 4 + model.length_log.min(3);
                let front = u32::from(model.order[0] & 63);
                let older = u32::from(model.order[1] & 63);
                let probability = u32::from(model.rank_magnitude[context * 9]);
                let event = front
                    | (older << 6)
                    | ((state as u32) << 12)
                    | (probability << 16)
                    | (u32::from(rank > 1) << 28);
                output.extend_from_slice(&event.to_le_bytes());
            }
            previous_runs += 1;
        }
        if let Some(s) = &mut coder.scales {
            s.begin(&model.order);
        }
        if let Some(a) = &mut coder.alphabet {
            a.begin(&model.order);
        }
        coder.length = false;
        #[cfg(disagreement_probe)]
        coder
            .raw
            .begin_rank(model.order[0], model.order[1], at == 0);
        model.rank(coder, rank + usize::from(at == 0));
        #[cfg(disagreement_probe)]
        coder.raw.end_rank(symbol, length);
        model.symbol(rank);
        if let Some(s) = &mut coder.scales {
            s.end(symbol);
        }
        if let Some(a) = &mut coder.alphabet {
            a.end(symbol);
        }
        if let Some(cache) = &mut coder.cache {
            cache.begin(symbol, model.length_cap);
        }
        coder.length = true;
        model.length(coder, length, symbol);
        #[cfg(disagreement_probe)]
        coder.raw.end_length(symbol, length);
        if let Some(cache) = &mut coder.cache {
            cache.end(length);
        }
        coder.raw.completed(rank, length, symbol);
        at += length;
    }
}

fn decode(input: &[u8], size: usize, profile: Profile) -> Result<Vec<u8>, &'static str> {
    match profile {
        Profile::LagFields => return prefix_mix::decode_lags(input, size),
        Profile::RecordFields => return prefix_mix::decode_records(input, size),
        Profile::CompactFields => return prefix_mix::decode_compact(input, size),
        Profile::FourSymbols => return quad::decode(input, size),
        Profile::CallTargets => return prefix_mix::decode_rows::<true>(input, size),
        Profile::MovingStride => return prefix_mix::decode_rows::<false>(input, size),
        Profile::CalibratedLean => return prefix_mix::decode::<true, true>(input, size),
        Profile::Lean => return prefix_mix::decode::<false, true>(input, size),
        Profile::Prefix => return prefix_mix::decode::<false, false>(input, size),
        Profile::Fields | Profile::MediumFields => {
            return prefix_mix::decode::<true, false>(input, size);
        }
        Profile::CalibratedWrap => return prefix_mix::wrap::decode::<true, true>(input, size),
        Profile::LeanWrapped => return prefix_mix::wrap::decode::<false, true>(input, size),
        Profile::Wrapped => return prefix_mix::wrap::decode::<false, false>(input, size),
        Profile::WrappedFields => return prefix_mix::wrap::decode::<true, false>(input, size),
        _ => (),
    }
    let method = profile;
    let profile = method.predictor();
    if matches!(profile, Profile::Raster) {
        return run_mix::decode_rows(input, size);
    }
    let mut coder = Calibrated::new(run_mix::Wrapper::new(Decoder::new(input), method), profile);
    let mut model = Runs::new(profile);
    let mut output = Vec::with_capacity(size);
    while output.len() != size {
        if let Some(s) = &mut coder.scales {
            s.begin(&model.order);
        }
        if let Some(a) = &mut coder.alphabet {
            a.begin(&model.order);
        }
        coder.length = false;
        let rank = model.rank(&mut coder, 1) - usize::from(output.is_empty());
        if rank >= 256 {
            return Err("invalid run rank");
        }
        let symbol = model.symbol(rank);
        if let Some(s) = &mut coder.scales {
            s.end(symbol);
        }
        if let Some(a) = &mut coder.alphabet {
            a.end(symbol);
        }
        if let Some(cache) = &mut coder.cache {
            cache.begin(symbol, model.length_cap);
        }
        coder.length = true;
        let length = model.length(&mut coder, 1, symbol);
        if length > size - output.len() {
            return Err("invalid run length");
        }
        if let Some(cache) = &mut coder.cache {
            cache.end(length);
        }
        coder.raw.completed(rank, length, symbol);
        output.resize(output.len() + length, symbol);
    }
    if coder.raw.raw.at > input.len() * 8 + 30 {
        return Err("truncated range stream");
    }
    Ok(output)
}

#[cfg(disagreement_probe)]
#[path = "disagreement_probe.rs"]
mod disagreement_probe;

#[cfg(disagreement_probe)]
mod rank_probe;

mod small_frame;
mod small_sort;
mod token_sort;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.first().is_some_and(|op| op.starts_with("token-")) {
        return token_sort::run(&args);
    }
    #[cfg(disagreement_probe)]
    if let [mode, input] = args.as_slice() {
        if let Some(method) = mode.strip_prefix("score-rank-") {
            return rank_probe::run(input, method);
        }
        if let Some(selector) = mode.strip_prefix("score-history-smooth-") {
            return disagreement_probe::history_run(input, selector, false, true);
        }
        if let Some(selector) = mode.strip_prefix("score-history-") {
            return disagreement_probe::history_run(input, selector, false, false);
        }
        for (prefix, smooth) in [
            ("score-weight-chain-", false),
            ("score-weight-smooth-", true),
        ] {
            if let Some(selector) = mode.strip_prefix(prefix) {
                return disagreement_probe::history_run(input, selector, true, smooth);
            }
        }
        if mode == "score-disagreement" || mode == "score-disagreement-32" {
            return disagreement_probe::run(input, mode == "score-disagreement-32");
        }
    }
    match args.as_slice() {
        [op, src, dst]
            if matches!(
                op.as_str(),
                "small-pack"
                    | "small-mix"
                    | "small-sort"
                    | "small-columns"
                    | "small-slim"
                    | "small-mass"
                    | "small-paired"
                    | "small-medium"
                    | "small-retain"
                    | "small-tiny"
                    | "small-assoc"
                    | "small-prose"
                    | "small-cache"
                    | "small-light"
            ) =>
        {
            return save(dst, &small_frame::run(src, None, op)?);
        }
        [op, src, dst, limit] if op == "small-unpack" => {
            return save(dst, &small_frame::run(src, Some(limit.parse()?), op)?);
        }
        _ => {}
    }
    let slice = match args.as_slice() {
        [op, src, offset, length, size] if op == "decode-rmg-slice" => {
            Some((src, offset, length, size, false))
        }
        [op, src, offset, size] if op == "encode-rmg-slice" => {
            Some((src, offset, size, size, true))
        }
        _ => None,
    };
    if let Some((src, offset, length, size, encoding)) = slice {
        use std::io::{Read, Seek, SeekFrom};
        let size: usize = size.parse()?;
        let length: usize = length.parse()?;
        let offset: u64 = offset.parse()?;
        if !(1..=125_000_000).contains(&size) || !(1..=2 * size + 8).contains(&length) {
            return Err("invalid piece size".into());
        }
        let mut f = File::open(src)?;
        if offset.checked_add(length as u64).ok_or("offset overflow")? > f.metadata()?.len() {
            return Err("truncated piece".into());
        }
        f.seek(SeekFrom::Start(offset))?;
        let mut input = vec![0; length];
        f.read_exact(&mut input)?;
        let result = if encoding {
            encode(&input, Profile::RankSwitch, None)?
        } else {
            let result = decode(&input, size, Profile::RankSwitch)?;
            if result.len() != size {
                return Err("invalid piece output".into());
            }
            result
        };
        let mut out = std::io::stdout().lock();
        out.write_all(&result)?;
        out.flush()?;
        return Ok(());
    }
    let limit = match args.as_slice() {
        [mode, _, _, _, profile] if mode == "decode" => {
            Profile::parse(profile)?.max_block().max(MAX_BLOCK)
        }
        [mode, _, _, profile] if mode == "encode" => {
            Profile::parse(profile)?.max_block().max(MAX_BLOCK)
        }
        _ => MAX_BLOCK,
    };
    if args.len() < 3 || fs::metadata(&args[1])?.len() > 2 * limit as u64 + 8 {
        return Err("invalid run input extent".into());
    }
    let input = fs::read(&args[1])?;
    let result = match args.as_slice() {
        [mode, _, _, profile] if mode == "encode" => {
            let profile = Profile::parse(profile)?;
            if input.len() > profile.max_block() {
                return Err("invalid run input extent".into());
            }
            encode(&input, profile, None)?
        }
        [mode, _, _] if mode == "trace-rank" && input.len() <= Profile::Large.max_block() => {
            let mut trace = Vec::new();
            encode(&input, Profile::Large, Some(&mut trace))?;
            trace
        }
        [mode, _, _, size, profile] if mode == "decode" => {
            let profile = Profile::parse(profile)?;
            let size: usize = size.parse()?;
            if size > profile.max_block() {
                return Err("invalid run output extent".into());
            }
            decode(&input, size, profile)?
        }
        _ => {
            return Err(
                "expected encode INPUT OUTPUT PROFILE, decode INPUT OUTPUT SIZE PROFILE, or trace-rank INPUT OUTPUT".into(),
            );
        }
    };
    save(&args[2], &result)
}

fn save(path: &str, result: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut output = BufWriter::new(File::options().write(true).create_new(true).open(path)?);
    output.write_all(result)?;
    output.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Profile, decode, encode};

    #[test]
    fn interval_correction_vectors() {
        let input = b"abracadabra! abracadabra!";
        for (profile, payload) in [
            (
                Profile::SplitJoint,
                &[
                    248, 242, 230, 143, 94, 234, 52, 141, 141, 91, 46, 62, 209, 203, 71, 105, 128,
                ][..],
            ),
            (
                Profile::RankMass,
                &[
                    248, 242, 204, 152, 18, 150, 62, 3, 149, 21, 252, 252, 233, 226, 139, 129,
                ][..],
            ),
            (
                Profile::RankSwitch,
                &[
                    248, 242, 205, 179, 129, 5, 64, 75, 113, 242, 230, 187, 187, 167, 169, 175, 128,
                ][..],
            ),
        ] {
            assert_eq!(decode(payload, input.len(), profile).unwrap(), input);
            assert_eq!(encode(input, profile, None).unwrap(), payload);
        }
    }

    #[test]
    fn sort_extent_only_changes_block_boundaries() {
        let data: Vec<_> = (0..10000).map(|i| ((i * 11) ^ (i / 17)) as u8).collect();
        for (wide, normal) in [
            (Profile::WideJoint, Profile::MixJoint),
            (Profile::WideProduct, Profile::MixProduct),
        ] {
            assert_eq!(wide.max_block(), 200_000_000);
            assert_eq!(normal.max_block(), 128 << 20);
            let payload = encode(&data, wide, None).unwrap();
            assert_eq!(payload, encode(&data, normal, None).unwrap());
            assert_eq!(decode(&payload, data.len(), wide).unwrap(), data);
        }
    }

    #[test]
    fn calibration_predictions_match_the_rfc_0119_trace() {
        use super::{Bits, Calibrated};

        struct Trace(u64);
        impl Bits for Trace {
            fn bit(&mut self, p: &mut u16, expected: bool) -> bool {
                self.0 = (self.0 ^ u64::from(*p)).wrapping_mul(0x100000001b3);
                expected
            }
        }

        for (profile, digest) in [
            (Profile::OddsFixed, 0x70334d2e3af27c2a),
            (Profile::OddsDirect, 0xd99fa5957172c647),
            (Profile::OddsSmooth, 0x6bc59afa7d36f95d),
            (Profile::OddsChain, 0x0204de7d5f9499c1),
        ] {
            let layer = Calibrated::new(Trace(0), profile);
            let mut model = layer.contexts.unwrap().calibration.unwrap();
            let mut trace = Trace(0xcbf29ce484222325);
            for i in 0..4096 {
                let p = [512, 3584, 768, 3328, 2048, 1, 4095, 600][i % 8];
                let bit = (17 * i + i / 23) % 11 < 4;
                assert_eq!(model.bit(&mut trace, 1, 65 + i / 13 % 2, p, bit), bit);
            }
            assert_eq!(trace.0, digest);
        }
    }

    #[test]
    fn frequency_calibration_starts_neutral_and_halves_both_masses() {
        let mut row = super::FrequencyRow::default();
        for p in [1, 2, 1024, 2048, 4095] {
            assert_eq!(row.predict(p), p);
        }
        row.expected = 4194303;
        row.observed = 32769;
        row.observe(2, true);
        assert_eq!((row.expected, row.observed), (2097153, 20480));
        row.expected = 65537;
        row.observed = 4194304;
        row.observe(1, true);
        assert_eq!((row.expected, row.observed), (32769, 2101248));
        assert_eq!(row.predict(2048), 4095);
    }

    #[test]
    fn calibration_chain_decodes_rfc_0113_vector() {
        let sorted = b"FEDDCCCCBBBBBBBBAAAAAAAAAAAAAAAA";
        let payload = [
            0xfb, 0x3f, 0x95, 0xd9, 0x82, 0x4d, 0xee, 0x79, 0x03, 0xf8, 0x80, 0x08, 0x52,
        ];
        assert_eq!(
            decode(&payload, sorted.len(), Profile::CalibrationChain).unwrap(),
            sorted
        );
    }

    #[test]
    fn chain_remembers_observations_in_their_own_bin_and_family() {
        #[derive(Default)]
        struct Probe(u16);
        impl super::Bits for Probe {
            fn bit(&mut self, probability: &mut u16, expected: bool) -> bool {
                self.0 = *probability;
                expected
            }
        }
        use super::{Bits, Calibrated};
        let mut coder = Calibrated::new(Probe::default(), Profile::CalibrationChain);
        for i in 0..32 {
            let mut p = 2048;
            coder.bit(&mut p, false);
            if i == 0 {
                assert_eq!(coder.raw.0, 2048);
            }
        }
        assert!(coder.raw.0 > 2048);
        let mut p = 1024;
        coder.bit(&mut p, false);
        assert_eq!(coder.raw.0, 1024);
        coder.length = true;
        let mut p = 2048;
        coder.bit(&mut p, false);
        assert_eq!(coder.raw.0, 2048);
    }

    #[test]
    fn recurrent_profiles_agree_across_count_rescaling() {
        let mut runs = Vec::new();
        for i in 0..12000 {
            runs.extend(std::iter::repeat_n(65, 1 + i % 7));
            let symbol = 66 + if i % 7 == 0 { 0 } else { (i % 13) as u8 };
            runs.extend(std::iter::repeat_n(symbol, 1 + i % 3));
        }
        for (profile, expected) in [
            (Profile::AllAdditive, 0x122b5f9cb47d67a1),
            (Profile::SymbolClasses, 0x3d6607e7c7574fe9),
            (Profile::LengthTensor, 0x55f75d6b1f9b9874),
            (Profile::ContextIndependent, 0x050612e607ca416a),
            (Profile::ContextAdaptive, 0xffc585435ba2881a),
            (Profile::ContextChain, 0xb0411a3100e288a5),
            (Profile::SupportAllAdditive, 0x5b7d87ac6c0d559e),
            (Profile::ThirdChain, 0xffbb4d7565916c86),
            (Profile::ThirdFixed, 0x028a5d2400fe9396),
            (Profile::ThirdSmooth, 0xfa8b085b3011ea3a),
            (Profile::LocalResidualChain, 0x449fd3dff5b9dec3),
            (Profile::LocalResidualScalar, 0xf419f1b3f0423362),
            (Profile::GeometryFixed, 0x7e126b2d1c2ec87d),
            (Profile::GeometrySmooth, 0xcce20e9558fd42b2),
            (Profile::GeometryChain, 0xa9d4491ac43ccacd),
            (Profile::OddsDirect, 0x6603ab5e480c7641),
            (Profile::OddsFixed, 0x31960b3930a79b6d),
            (Profile::OddsSmooth, 0x10b624da68909806),
            (Profile::OddsChain, 0x45aba85baab4f1a5),
            (Profile::RunSiteChain, 0x9f9a7afc6df2ce54),
            (Profile::RunSiteSmooth, 0xab3c664484faaab0),
            (Profile::AlphabetChain, 0x6c4087aed738f225),
            (Profile::AlphabetSmooth, 0xe558b66a1d9cdd95),
            (Profile::SupportAdaptive, 0xb5f2411450093ce2),
            (Profile::SupportChain, 0xc6e0e24b9027261b),
        ] {
            let payload = encode(&runs, profile, None).unwrap();
            let digest = payload.iter().fold(0xcbf29ce484222325u64, |h, &b| {
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
            });
            assert_eq!(digest, expected);
            assert_eq!(decode(&payload, runs.len(), profile).unwrap(), runs);
        }
    }

    #[test]
    fn mixture_decodes_rfc_0109_vector() {
        let sorted = b"FEDDCCCCBBBBBBBBAAAAAAAAAAAAAAAA";
        let payload = [
            0xfc, 0x3b, 0xf0, 0xcf, 0xb7, 0x7b, 0x60, 0x56, 0x2c, 0xf8, 0x42, 0xf7, 0x22,
        ];
        assert_eq!(
            decode(&payload, sorted.len(), Profile::Mixture).unwrap(),
            sorted
        );
    }

    #[test]
    fn trace_records_the_older_run_without_changing_the_payload() {
        let input = b"ABAC";
        let mut trace = Vec::new();
        let payload = encode(input, Profile::Large, Some(&mut trace)).unwrap();
        assert_eq!(payload, encode(input, Profile::Large, None).unwrap());
        assert_eq!(trace.len(), 8);
        let first = u32::from_le_bytes(trace[..4].try_into().unwrap());
        let second = u32::from_le_bytes(trace[4..].try_into().unwrap());
        assert_eq!(first & 63, u32::from(b'B' & 63));
        assert_eq!((first >> 6) & 63, u32::from(b'A' & 63));
        assert_eq!(first >> 28, 0);
        assert_eq!(second & 63, u32::from(b'A' & 63));
        assert_eq!((second >> 6) & 63, u32::from(b'B' & 63));
        assert_eq!(second >> 28, 1);
    }

    #[test]
    fn run_profiles_restore_edge_symbols_and_long_runs() {
        let mut input = vec![255; 37];
        input.extend(0..=255);
        input.extend([0; 257]);
        input.extend([255, 0, 0, 0]);
        for profile in [
            Profile::Base,
            Profile::Front,
            Profile::Large,
            Profile::Additive,
            Profile::Interaction,
            Profile::Mixture,
            Profile::ChoiceBase,
            Profile::ChoiceTensor,
            Profile::SymbolCounts,
            Profile::SymbolClasses,
            Profile::LengthBase,
            Profile::LengthTensor,
            Profile::AllAdditive,
            Profile::CalibrationScalar,
            Profile::CalibrationChain,
            Profile::ContextIndependent,
            Profile::ContextAdaptive,
            Profile::ContextChain,
            Profile::SupportAllAdditive,
            Profile::SupportAdaptive,
            Profile::SupportChain,
            Profile::ThirdFixed,
            Profile::ThirdSmooth,
            Profile::ThirdChain,
            Profile::LocalResidualChain,
            Profile::LocalResidualScalar,
            Profile::GeometryFixed,
            Profile::GeometrySmooth,
            Profile::GeometryChain,
            Profile::OddsDirect,
            Profile::OddsFixed,
            Profile::OddsSmooth,
            Profile::OddsChain,
            Profile::SplitJoint,
            Profile::RankMass,
            Profile::RankSwitch,
            Profile::MixJoint,
            Profile::MixProduct,
            Profile::ExtendedChain,
            Profile::ExtendedSmooth,
            Profile::SuccessorChain,
            Profile::SuccessorSmooth,
            Profile::PooledJoint,
            Profile::PooledProduct,
            Profile::JointTable,
            Profile::JointProduct,
            Profile::LengthCache,
            Profile::TrustDiscount,
            Profile::TrustChain,
            Profile::TrustSmooth,
            Profile::TimescaleChain,
            Profile::TimescaleSmooth,
            Profile::AlphabetChain,
            Profile::AlphabetSmooth,
            Profile::RunSiteChain,
            Profile::RunSiteSmooth,
        ] {
            let payload = encode(&input, profile, None).unwrap();
            assert_eq!(decode(&payload, input.len(), profile).unwrap(), input);
            assert!(decode(&[], input.len(), profile).is_err());
        }
    }
}
