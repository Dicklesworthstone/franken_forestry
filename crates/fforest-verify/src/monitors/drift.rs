//! Sequential randomized drift ranks (ADR-FCST-08, partial BD-650).
//!
//! This is a fresh-stream, rank-only kernel. It never calls the lifted frozen-
//! reference drift rule. The driver freezes the fit, score, order, null proof,
//! missingness rule and alpha allocation before outcomes; authenticates the
//! review and independent live entropy; and commits the settlement, audit and
//! protected CAS material together. A caller-admitted proof is not a kernel-
//! issued calibration certificate, authority token or statistical proof.
//!
//! Replay checks supplied bytes; it cannot establish their random independence.
//! Philox fixtures always remain diagnostic. Rearming requires a new instance,
//! registration, epoch and separately charged allocation at the driver boundary.

use super::forestry::{MonitorKind, NullBasis, NullContract};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::ids::{Digest32, StudyId};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::units::{Interval, Ratio};
use std::cmp::Ordering;
use std::fmt;

pub const MAX_OBSERVATIONS: u32 = 65_536;
pub const MAX_UPDATES: u32 = 1_000_000;
pub const MAX_WORDS_PER_DRAW: usize = 4_096;
pub const MAX_RANK_WORK: u64 = 1 << 28;
pub const MAX_MATERIAL_WORDS: u64 = 1 << 22;
pub const MAX_AUDIT_BYTES: usize = 1_024;

/// Runtime capacity is frozen per instance and never changes the rank law.
/// rank_comparisons charges both < and <= for every predecessor in a fold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriftLimits {
    pub observations: u32,
    pub updates: u32,
    pub words_per_draw: usize,
    pub rank_comparisons: u64,
    pub material_words: u64,
}
impl Default for DriftLimits {
    fn default() -> Self {
        Self {
            observations: MAX_OBSERVATIONS,
            updates: MAX_UPDATES,
            words_per_draw: 64,
            rank_comparisons: 1 << 24,
            material_words: 1 << 20,
        }
    }
}
impl DriftLimits {
    fn validate(self) -> Result<(), DriftError> {
        if self.observations == 0
            || self.observations > MAX_OBSERVATIONS
            || self.updates == 0
            || self.updates > MAX_UPDATES
            || self.words_per_draw == 0
            || self.words_per_draw > MAX_WORDS_PER_DRAW
            || self.rank_comparisons > MAX_RANK_WORK
            || self.material_words > MAX_MATERIAL_WORDS
        {
            return Err(DriftError::InvalidInput("invalid drift resource limits"));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandomnessKind {
    /// Caller attests to independent unbiased live words under the admitted proof.
    IndependentEntropy,
    /// Deterministic replay exercises the generator, never admits live inference.
    PhiloxFixture,
}

/// The monitor digest is the driver's FMT-RANKAUDIT-1/monitor hash over the
/// canonical Drift MonitorKey. The segment is its FMT-FCST-2/segment digest.
/// This kernel binds those references but does not synthesize a SegmentKey.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriftRegistration {
    pub study: StudyId,
    pub segment: Digest32,
    pub monitor: Digest32,
    pub epoch: u32,
    pub first_ordinal: u32,
    pub alpha: Ratio,
    pub allocation: Digest32,
    pub randomness: RandomnessKind,
}
impl DriftRegistration {
    /// Bind caller admission and replay to the exact epoch, stream and contract.
    /// This local binding is not a replacement for the plan's MonitorKey format.
    pub fn binding(&self, contract: &NullContract) -> Result<Digest32, DriftError> {
        contract
            .validate()
            .map_err(|_| DriftError::InvalidInput("invalid null contract"))?;
        if contract.monitor != MonitorKind::Drift {
            return Err(DriftError::InvalidInput("contract must name Drift"));
        }
        if self.alpha <= Ratio::ZERO || self.alpha >= Ratio::ONE {
            return Err(DriftError::InvalidInput("alpha must lie strictly inside (0,1)"));
        }
        match contract.basis {
            NullBasis::RankExchangeability if contract.alpha == Some(self.alpha) => {}
            NullBasis::Diagnostic => {}
            NullBasis::RankExchangeability => {
                return Err(DriftError::InvalidInput("registration alpha differs from contract"));
            }
            NullBasis::ConditionalMoments => return Err(DriftError::UnsupportedBasis),
        }
        let wire = Value::object([
            ("version", 1_u32.to_value()),
            ("study", self.study.to_value()),
            ("segment", self.segment.to_value()),
            ("monitor", self.monitor.to_value()),
            ("epoch", self.epoch.to_value()),
            ("first_ordinal", self.first_ordinal.to_value()),
            ("alpha", self.alpha.to_value()),
            ("allocation", self.allocation.to_value()),
            ("contract", contract.digest()?.to_value()),
            (
                "randomness",
                Value::str(match self.randomness {
                    RandomnessKind::IndependentEntropy => "IndependentEntropy",
                    RandomnessKind::PhiloxFixture => "PhiloxFixture",
                }),
            ),
        ]);
        Ok(Digest32::derive(
            "FFOREST-DRIFT-REGISTRATION-1",
            &canonical::encode(&wire)?,
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionAdmission {
    StopAtMissingness,
    /// Separate caller admission to the contract's frozen selection proof.
    Reviewed { missingness: Digest32 },
}

/// A retained review document alone does not admit an exchangeability proof.
/// The caller must verify the rank-only filtration, frozen procedure, unbiased
/// entropy and all dependence assumptions before supplying this admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RankProofAdmission {
    DiagnosticOnly,
    ReviewedExchangeability {
        registration: Digest32,
        selection: SelectionAdmission,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticReason {
    NoAdmission,
    DiagnosticContract,
    FixtureRandomness,
    Missingness,
    MissingAudit,
    MissingMaterial,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriftValidity {
    /// Explicit caller admission, with a verified audited prefix.
    ProofBacked,
    Diagnostic(DiagnosticReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DriftError {
    InvalidInput(&'static str),
    ResourceLimit(&'static str),
    EntropyExhausted,
    UnsupportedBasis,
    AdmissionMismatch,
    MissingReview,
    Ordinal { expected: Option<u32>, found: u32 },
    Canonical(canonical::Error),
    ReplayDivergence(&'static str),
}
impl DriftError {
    /// Only wire integrity and replay errors have a format refusal here.
    pub const fn code(&self) -> Option<u16> {
        match self {
            Self::Canonical(_) => Some(218),
            Self::ReplayDivergence(_) => Some(219),
            _ => None,
        }
    }
    pub fn to_refusal(
        &self,
        where_: impl Into<String>,
    ) -> Result<Option<fforest_core::refusal::Refusal>, fforest_core::refusal::RefusalError> {
        use fforest_core::refusal::{REF_218, REF_219, Refusal};
        match self.code() {
            Some(218) => Refusal::at(REF_218, where_).map(Some),
            Some(219) => Refusal::at(REF_219, where_).map(Some),
            _ => Ok(None),
        }
    }
}
impl fmt::Display for DriftError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(s) => write!(f, "invalid drift input: {s}"),
            Self::ResourceLimit(s) => write!(f, "drift resource limit: {s}"),
            Self::EntropyExhausted => f.write_str("drift rank draw exhausted its supplied words"),
            Self::UnsupportedBasis => f.write_str("drift requires rank exchangeability or a diagnostic contract"),
            Self::AdmissionMismatch => f.write_str("rank proof admission differs from registration or selection proof"),
            Self::MissingReview => f.write_str("rank proof admission requires a retained validity review"),
            Self::Ordinal { expected, found } => write!(f, "expected drift ordinal {expected:?}, found {found}"),
            Self::Canonical(e) => fmt::Display::fmt(e, f),
            Self::ReplayDivergence(s) => write!(f, "FFOREST-REF-219 ReplayDivergence: {s}"),
        }
    }
}
impl std::error::Error for DriftError {}
impl From<canonical::Error> for DriftError {
    fn from(value: canonical::Error) -> Self {
        Self::Canonical(value)
    }
}

/// FMT-RANKAUDIT-1, version 1. Public fields are checked on both encode and decode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RankAudit {
    pub settlement: Digest32,
    pub monitor: Digest32,
    pub epoch: u32,
    pub ordinal: u32,
    pub n: u32,
    pub lo: u32,
    pub hi: u32,
    pub rank: u32,
    pub random_material: Digest32,
}
impl RankAudit {
    fn validate(&self) -> Result<(), canonical::Error> {
        if self.lo == 0 || self.lo > self.rank || self.rank > self.hi || self.hi > self.n {
            return Err(canonical::Error::new(0, "invalid insertion rank or tie range"));
        }
        Ok(())
    }
    pub fn p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::to_bytes(self)
    }
    pub fn from_p8(bytes: &[u8]) -> Result<Self, canonical::Error> {
        if bytes.len() > MAX_AUDIT_BYTES {
            return Err(canonical::Error::new(0, "RankAudit exceeds its wire size bound"));
        }
        canonical::from_bytes(bytes)
    }
    pub fn digest(&self) -> Result<Digest32, canonical::Error> {
        Ok(Digest32::derive("FMT-RANKAUDIT-1", &self.p8_bytes()?))
    }
}
impl Canonical for RankAudit {
    fn to_value(&self) -> Value {
        Value::object([
            ("version", 1_u32.to_value()),
            ("settlement", self.settlement.to_value()),
            ("monitor", self.monitor.to_value()),
            ("epoch", self.epoch.to_value()),
            ("ordinal", self.ordinal.to_value()),
            ("n", self.n.to_value()),
            ("lo", self.lo.to_value()),
            ("hi", self.hi.to_value()),
            ("rank", self.rank.to_value()),
            ("random_material", self.random_material.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        let expected = [
            "epoch", "hi", "lo", "monitor", "n", "ordinal", "random_material", "rank",
            "settlement", "version",
        ];
        let fields = value
            .as_object()
            .ok_or_else(|| canonical::Error::new(0, "RankAudit must be an object"))?;
        let mut actual: Vec<_> = fields.iter().map(|(k, _)| k.as_str()).collect();
        actual.sort_unstable();
        if actual != expected || read::<u32>(value, "version")? != 1 {
            return Err(canonical::Error::new(0, "incorrect RankAudit field set or version"));
        }
        let audit = Self {
            settlement: read(value, "settlement")?,
            monitor: read(value, "monitor")?,
            epoch: read(value, "epoch")?,
            ordinal: read(value, "ordinal")?,
            n: read(value, "n")?,
            lo: read(value, "lo")?,
            hi: read(value, "hi")?,
            rank: read(value, "rank")?,
            random_material: read(value, "random_material")?,
        };
        audit.validate()?;
        Ok(audit)
    }
}
fn read<T: Canonical>(value: &Value, name: &str) -> Result<T, canonical::Error> {
    T::from_value(value.get(name).ok_or_else(|| canonical::Error::new(0, "missing rank-audit field"))?)
}

/// Ordered little-endian material, including every rejected word.
pub fn material_blob(words: &[u64]) -> Result<Vec<u8>, DriftError> {
    if words.len() > MAX_WORDS_PER_DRAW {
        return Err(DriftError::ResourceLimit("too many random words"));
    }
    let mut bytes = Vec::with_capacity(words.len() * 8);
    for word in words {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    Ok(bytes)
}
pub fn material_words(bytes: &[u8]) -> Result<Vec<u64>, DriftError> {
    if bytes.len() > MAX_WORDS_PER_DRAW * 8 {
        return Err(DriftError::ResourceLimit("random material is too large"));
    }
    if bytes.len() % 8 != 0 {
        return Err(DriftError::InvalidInput("random material is not a sequence of u64 words"));
    }
    Ok(bytes
        .chunks_exact(8)
        .map(|word| u64::from_le_bytes(word.try_into().expect("eight-byte chunk")))
        .collect())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankDraw {
    pub rank: u32,
    pub consumed: Vec<u64>,
}
/// Bounded rejection sampling, including one word for singleton ranges.
/// Words after the first accepted one are not consumed.
pub fn draw_rank(
    lo: u32,
    hi: u32,
    words: &mut dyn Iterator<Item = u64>,
    limit: usize,
) -> Result<RankDraw, DriftError> {
    if lo == 0 || lo > hi {
        return Err(DriftError::InvalidInput("invalid draw range"));
    }
    if limit == 0 || limit > MAX_WORDS_PER_DRAW {
        return Err(DriftError::ResourceLimit("invalid rank draw word limit"));
    }
    let k = u64::from(hi) - u64::from(lo) + 1;
    let full = 1_u128 << 64;
    let cutoff = full - full % u128::from(k);
    let mut consumed = Vec::new();
    for _ in 0..limit {
        let word = words.next().ok_or(DriftError::EntropyExhausted)?;
        consumed.push(word);
        if u128::from(word) < cutoff {
            return Ok(RankDraw {
                rank: lo + (word % k) as u32,
                consumed,
            });
        }
    }
    Err(DriftError::ResourceLimit("rank draw rejection budget exhausted"))
}

/// Counter layout from B3D-WP-08-28. This is reproducibility, not live entropy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixtureKey {
    pub seed: u64,
    pub tile: u32,
    pub kernel: u32,
}
impl FixtureKey {
    pub fn word(self, index: u64) -> u64 {
        let out = philox4x32_10(
            [index as u32, (index >> 32) as u32, self.tile, self.kernel],
            [self.seed as u32, (self.seed >> 32) as u32],
        );
        u64::from(out[0]) | (u64::from(out[1]) << 32)
    }
}
pub fn fixture_key(
    study: StudyId,
    segment: Digest32,
    epoch: u32,
    ordinal: u32,
) -> Result<FixtureKey, canonical::Error> {
    let input = Value::Array(vec![
        study.to_value(),
        segment.to_value(),
        epoch.to_value(),
        ordinal.to_value(),
        Value::str("drift-rank"),
    ]);
    let digest = Digest32::derive("FFOREST-PHILOX-1/fixture", &canonical::encode(&input)?);
    Ok(FixtureKey {
        seed: u64::from_le_bytes(digest.0[..8].try_into().expect("eight-byte seed")),
        tile: u32::from_le_bytes(digest.0[8..12].try_into().expect("four-byte tile")),
        kernel: 0,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DriftObservation {
    Residual(f64),
    Missing,
    Void,
    Redacted,
}
/// In-memory replay inputs. Expected settlement and registration are independent
/// of the audit fields; the driver supplies them from its frozen settlement log.
/// Missing audits/material are represented explicitly, never dropped.
#[derive(Clone, Debug, PartialEq)]
pub struct DriftRecord {
    pub registration: Digest32,
    pub ordinal: u32,
    pub settlement: Digest32,
    pub observation: DriftObservation,
    pub rank: Option<u32>,
    pub audit: Option<RankAudit>,
    pub material: Option<Vec<u8>>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RankStep {
    pub n: u32,
    pub lo: u32,
    pub hi: u32,
    pub rank: u32,
    pub u: Interval<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DriftStep {
    pub record: DriftRecord,
    pub rank: Option<RankStep>,
    pub up: Interval<f64>,
    pub down: Interval<f64>,
    pub mean: Interval<f64>,
    pub validity: DriftValidity,
    pub first_crossing: Option<u32>,
    /// Sticky valid-prefix alarm; a later diagnostic suffix cannot erase it.
    pub first_proof_backed_crossing: Option<u32>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriftCrossing {
    pub registration: Digest32,
    pub study: StudyId,
    pub segment: Digest32,
    pub monitor: Digest32,
    pub epoch: u32,
    pub ordinal: u32,
}

/// No state decoder or warm-start constructor: rebuild by replaying the inputs.
#[derive(Clone, Debug)]
pub struct DriftMonitor {
    registration: DriftRegistration,
    contract: NullContract,
    binding: Digest32,
    selection: SelectionAdmission,
    limits: DriftLimits,
    residuals: Vec<f64>,
    up: Interval<f64>,
    down: Interval<f64>,
    threshold: f64,
    validity: DriftValidity,
    next: Option<u32>,
    updates: u32,
    rank_work: u64,
    word_count: u64,
    first_crossing: Option<u32>,
    first_proof_backed_crossing: Option<u32>,
    last: Option<DriftStep>,
}
impl DriftMonitor {
    pub fn new(
        registration: DriftRegistration,
        contract: NullContract,
        admission: RankProofAdmission,
        limits: DriftLimits,
    ) -> Result<Self, DriftError> {
        limits.validate()?;
        let binding = registration.binding(&contract)?;
        let (mut validity, selection) = match admission {
            RankProofAdmission::DiagnosticOnly => (
                DriftValidity::Diagnostic(DiagnosticReason::NoAdmission),
                SelectionAdmission::StopAtMissingness,
            ),
            RankProofAdmission::ReviewedExchangeability { registration: admitted, selection } => {
                if admitted != binding {
                    return Err(DriftError::AdmissionMismatch);
                }
                if contract.basis != NullBasis::RankExchangeability {
                    return Err(DriftError::UnsupportedBasis);
                }
                if contract.validity_review.is_none() {
                    return Err(DriftError::MissingReview);
                }
                if let SelectionAdmission::Reviewed { missingness } = selection {
                    if missingness != contract.missingness {
                        return Err(DriftError::AdmissionMismatch);
                    }
                }
                (DriftValidity::ProofBacked, selection)
            }
        };
        if contract.basis == NullBasis::Diagnostic {
            validity = DriftValidity::Diagnostic(DiagnosticReason::DiagnosticContract);
        }
        if registration.randomness == RandomnessKind::PhiloxFixture {
            validity = DriftValidity::Diagnostic(DiagnosticReason::FixtureRandomness);
        }
        let threshold = *ratio_enclosure(registration.alpha.den(), registration.alpha.num() as u64).hi();
        Ok(Self {
            next: Some(registration.first_ordinal),
            registration,
            contract,
            binding,
            selection,
            limits,
            residuals: Vec::new(),
            up: interval(1.0, 1.0),
            down: interval(1.0, 1.0),
            threshold,
            validity,
            updates: 0,
            rank_work: 0,
            word_count: 0,
            first_crossing: None,
            first_proof_backed_crossing: None,
            last: None,
        })
    }
    pub fn registration(&self) -> DriftRegistration { self.registration }
    pub fn contract(&self) -> &NullContract { &self.contract }
    pub fn binding(&self) -> Digest32 { self.binding }
    pub fn next_ordinal(&self) -> Option<u32> { self.next }
    pub fn residuals(&self) -> &[f64] { &self.residuals }
    pub fn validity(&self) -> DriftValidity { self.validity }
    pub fn up(&self) -> Interval<f64> { self.up }
    pub fn down(&self) -> Interval<f64> { self.down }
    pub fn mean(&self) -> Interval<f64> { mean_enclosure(self.up, self.down) }
    pub fn threshold(&self) -> f64 { self.threshold }
    pub fn first_crossing(&self) -> Option<u32> { self.first_crossing }
    pub fn first_proof_backed_crossing(&self) -> Option<u32> { self.first_proof_backed_crossing }
    pub fn crossed(&self) -> bool { self.first_crossing.is_some() }

    /// Return only the admitted historical prefix in the requested segment/epoch.
    /// An alarm first reached after downgrade is never returned.
    pub fn proof_backed_crossing_for(&self, segment: Digest32, epoch: u32) -> Option<DriftCrossing> {
        if segment != self.registration.segment || epoch != self.registration.epoch {
            return None;
        }
        self.first_proof_backed_crossing.map(|ordinal| DriftCrossing {
            registration: self.binding,
            study: self.registration.study,
            segment,
            monitor: self.registration.monitor,
            epoch,
            ordinal,
        })
    }

    fn check_ordinal(&self, ordinal: u32) -> Result<(), DriftError> {
        if self.next != Some(ordinal) {
            return Err(DriftError::Ordinal { expected: self.next, found: ordinal });
        }
        if self.updates >= self.limits.updates {
            return Err(DriftError::ResourceLimit("update count"));
        }
        Ok(())
    }
    pub fn tie_range(&self, value: f64) -> Result<(u32, u32, u32), DriftError> {
        if !value.is_finite() {
            return Err(DriftError::InvalidInput("residual must be finite"));
        }
        if self.residuals.len() >= self.limits.observations as usize {
            return Err(DriftError::ResourceLimit("residual count"));
        }
        let work = 2 * self.residuals.len() as u64;
        if self.rank_work + work > self.limits.rank_comparisons {
            return Err(DriftError::ResourceLimit("rank comparisons"));
        }
        let mut lo = 1;
        let mut hi = 1;
        for &old in &self.residuals {
            lo += u32::from(old < value);
            hi += u32::from(old <= value);
        }
        Ok((self.residuals.len() as u32 + 1, lo, hi))
    }

    /// Accept an exact consumed word sequence. Unused trailing words refuse.
    /// Immediate retries must supply identical inputs and return the same step;
    /// a changed settlement, residual or word refuses 219 without mutation.
    /// The driver retains this material before attempting its durable commit.
    pub fn advance(
        &mut self,
        ordinal: u32,
        settlement: Digest32,
        observation: DriftObservation,
        words: &[u64],
    ) -> Result<DriftStep, DriftError> {
        if let Some(last) = &self.last {
            if last.record.ordinal == ordinal {
                let expected_material = if matches!(observation, DriftObservation::Residual(_)) {
                    Some(material_blob(words)?)
                } else {
                    if !words.is_empty() {
                        return Err(DriftError::ReplayDivergence("absent observation gained random words"));
                    }
                    None
                };
                if last.record.settlement != settlement
                    || last.record.observation != observation
                    || last.record.material != expected_material
                {
                    return Err(DriftError::ReplayDivergence("changed input on retry"));
                }
                return Ok(last.clone());
            }
        }
        self.check_ordinal(ordinal)?;
        let (rank, audit, material) = match observation {
            DriftObservation::Residual(value) => {
                let (n, lo, hi) = self.tie_range(value)?;
                if words.len() > self.limits.words_per_draw {
                    return Err(DriftError::ResourceLimit("rank draw words"));
                }
                let draw = draw_rank(lo, hi, &mut words.iter().copied(), self.limits.words_per_draw)?;
                if draw.consumed.len() != words.len() {
                    return Err(DriftError::InvalidInput("unused trailing random words"));
                }
                let material = material_blob(words)?;
                let root = cas::root(&material)
                    .map_err(|_| DriftError::InvalidInput("invalid CAS random material"))?;
                (
                    Some(draw.rank),
                    Some(RankAudit {
                        settlement,
                        monitor: self.registration.monitor,
                        epoch: self.registration.epoch,
                        ordinal,
                        n,
                        lo,
                        hi,
                        rank: draw.rank,
                        random_material: root,
                    }),
                    Some(material),
                )
            }
            _ => {
                if !words.is_empty() {
                    return Err(DriftError::InvalidInput("absent observations cannot consume random words"));
                }
                (None, None, None)
            }
        };
        self.apply_record(&DriftRecord {
            registration: self.binding,
            ordinal,
            settlement,
            observation,
            rank,
            audit,
            material,
        }, audit.map(|a| (a.n, a.lo, a.hi)))
    }

    /// Validate all supplied evidence before changing any state. Missing evidence
    /// is diagnostic; evidence that contradicts the expected input refuses 219.
    pub fn replay_record(&mut self, record: &DriftRecord) -> Result<DriftStep, DriftError> {
        self.apply_record(record, None)
    }

    fn apply_record(
        &mut self,
        record: &DriftRecord,
        prepared_range: Option<(u32, u32, u32)>,
    ) -> Result<DriftStep, DriftError> {
        if record.registration != self.binding {
            return Err(DriftError::ReplayDivergence("registration binding differs"));
        }
        if let Some(last) = &self.last {
            if last.record.ordinal == record.ordinal {
                return if last.record == *record {
                    Ok(last.clone())
                } else {
                    Err(DriftError::ReplayDivergence("changed replay on retry"))
                };
            }
        }
        self.check_ordinal(record.ordinal)?;
        let mut validity = self.validity;
        let mut words_used = 0_u64;
        let mut rank_work = 0_u64;
        let mut new_residual = None;
        let (rank_step, up, down) = match record.observation {
            DriftObservation::Residual(value) => {
                let (n, lo, hi) = match prepared_range {
                    Some(range) => range,
                    None => self.tie_range(value)?,
                };
                let rank = record.rank
                    .ok_or(DriftError::ReplayDivergence("residual has no recorded rank"))?;
                if rank < lo || rank > hi {
                    return Err(DriftError::ReplayDivergence("recorded rank is outside recomputed tie range"));
                }
                if let Some(audit) = record.audit {
                    if audit.validate().is_err()
                        || audit.settlement != record.settlement
                        || audit.monitor != self.registration.monitor
                        || audit.epoch != self.registration.epoch
                        || audit.ordinal != record.ordinal
                        || (audit.n, audit.lo, audit.hi, audit.rank) != (n, lo, hi, rank)
                    {
                        return Err(DriftError::ReplayDivergence("rank audit differs from stream or settlement"));
                    }
                } else {
                    downgrade(&mut validity, DiagnosticReason::MissingAudit);
                }
                if let Some(material) = &record.material {
                    if material.len() > self.limits.words_per_draw * 8 {
                        return Err(DriftError::ResourceLimit("rank material words"));
                    }
                    let words = material_words(material)
                        .map_err(|_| DriftError::ReplayDivergence("malformed random material"))?;
                    if self.registration.randomness == RandomnessKind::PhiloxFixture {
                        let key = fixture_key(
                            self.registration.study,
                            self.registration.segment,
                            self.registration.epoch,
                            record.ordinal,
                        )?;
                        if words.iter().enumerate().any(|(i, word)| *word != key.word(i as u64)) {
                            return Err(DriftError::ReplayDivergence("fixture words differ from their keyed stream"));
                        }
                    }
                    let draw = draw_rank(lo, hi, &mut words.iter().copied(), self.limits.words_per_draw)
                        .map_err(|_| DriftError::ReplayDivergence("random draw cannot be replayed"))?;
                    if draw.rank != rank || draw.consumed.len() != words.len() {
                        return Err(DriftError::ReplayDivergence("random draw or consumed length differs"));
                    }
                    if let Some(audit) = record.audit {
                        let root = cas::root(material)
                            .map_err(|_| DriftError::ReplayDivergence("invalid CAS random material"))?;
                        if root != audit.random_material {
                            return Err(DriftError::ReplayDivergence("random material root differs"));
                        }
                    }
                    words_used = words.len() as u64;
                } else {
                    downgrade(&mut validity, DiagnosticReason::MissingMaterial);
                }
                let n64 = u64::from(n);
                let r64 = u64::from(rank);
                let u = ratio_enclosure(2 * r64 - 1, 2 * n64);
                // Exact integer forms avoid cancellation in 1 +/- (u - 1/2).
                let up_factor = ratio_enclosure(n64 + 2 * r64 - 1, 2 * n64);
                let down_factor = ratio_enclosure(3 * n64 - 2 * r64 + 1, 2 * n64);
                rank_work = 2 * self.residuals.len() as u64;
                new_residual = Some(if value == 0.0 { 0.0 } else { value });
                (
                    Some(RankStep { n, lo, hi, rank, u }),
                    positive_product(self.up, up_factor),
                    positive_product(self.down, down_factor),
                )
            }
            _ => {
                if record.rank.is_some() || record.audit.is_some() || record.material.is_some() {
                    return Err(DriftError::ReplayDivergence("absent observation carries rank evidence"));
                }
                if self.selection == SelectionAdmission::StopAtMissingness {
                    downgrade(&mut validity, DiagnosticReason::Missingness);
                }
                (None, self.up, self.down)
            }
        };
        if self.word_count + words_used > self.limits.material_words {
            return Err(DriftError::ResourceLimit("total random material words"));
        }
        let mean = mean_enclosure(up, down);
        let crosses = *mean.lo() >= self.threshold;
        let first_crossing = self.first_crossing.or(crosses.then_some(record.ordinal));
        let first_proof_backed_crossing = self.first_proof_backed_crossing.or(
            (crosses && validity == DriftValidity::ProofBacked).then_some(record.ordinal),
        );
        let step = DriftStep {
            record: record.clone(),
            rank: rank_step,
            up,
            down,
            mean,
            validity,
            first_crossing,
            first_proof_backed_crossing,
        };
        // Everything above is validation or local arithmetic. Commit only here.
        if let Some(value) = new_residual {
            self.residuals.push(value);
        }
        self.up = up;
        self.down = down;
        self.validity = validity;
        self.next = record.ordinal.checked_add(1);
        self.updates += 1;
        self.rank_work += rank_work;
        self.word_count += words_used;
        self.first_crossing = first_crossing;
        self.first_proof_backed_crossing = first_proof_backed_crossing;
        self.last = Some(step.clone());
        Ok(step)
    }
}

#[derive(Clone, Debug)]
pub struct DriftReplay {
    pub monitor: DriftMonitor,
    pub steps: Vec<DriftStep>,
}
pub fn replay(
    registration: DriftRegistration,
    contract: NullContract,
    admission: RankProofAdmission,
    limits: DriftLimits,
    records: &[DriftRecord],
) -> Result<DriftReplay, DriftError> {
    if records.len() > limits.updates as usize {
        return Err(DriftError::ResourceLimit("replay update count"));
    }
    let mut monitor = DriftMonitor::new(registration, contract, admission, limits)?;
    let mut steps = Vec::with_capacity(records.len());
    for record in records {
        // A whole-stream log has one entry per ordinal. Immediate API retries
        // are idempotent, but duplicates/gaps must not become extra log entries.
        if monitor.next_ordinal() != Some(record.ordinal) {
            return Err(DriftError::ReplayDivergence("replay order has a duplicate or gap"));
        }
        steps.push(monitor.replay_record(record)?);
    }
    Ok(DriftReplay { monitor, steps })
}

fn downgrade(validity: &mut DriftValidity, why: DiagnosticReason) {
    if *validity == DriftValidity::ProofBacked {
        *validity = DriftValidity::Diagnostic(why);
    }
}
fn interval(lo: f64, hi: f64) -> Interval<f64> {
    Interval::new(lo, hi).expect("ordered nonnegative arithmetic enclosure")
}
fn down_nonnegative(x: f64) -> f64 {
    // next_down(infinity) is MAX; next_down(0) is negative and clipped to zero.
    x.next_down().max(0.0)
}
fn positive_product(a: Interval<f64>, b: Interval<f64>) -> Interval<f64> {
    if *b.lo() == 1.0 && *b.hi() == 1.0 {
        return a;
    }
    let lo = down_nonnegative(*a.lo() * *b.lo());
    let hi = (*a.hi() * *b.hi()).next_up();
    // Overflow widens to [MAX, +inf], never to an infinite lower bound.
    // Underflow widens to [0, MIN_SUBNORMAL], never claims positive mass zero.
    interval(lo, hi)
}
fn mean_enclosure(a: Interval<f64>, b: Interval<f64>) -> Interval<f64> {
    // Scale before addition to avoid an overflowing intermediate sum.
    let alo = down_nonnegative(*a.lo() * 0.5);
    let blo = down_nonnegative(*b.lo() * 0.5);
    let ahi = (*a.hi() * 0.5).next_up();
    let bhi = (*b.hi() * 0.5).next_up();
    interval(down_nonnegative(alo + blo), (ahi + bhi).next_up())
}

/// Enclose a positive ratio with exact integer comparison of its nearby f64.
/// The current uses have n,d <= u64::MAX and ratio in [2^-33,2^64].
fn ratio_enclosure(n: u64, d: u64) -> Interval<f64> {
    debug_assert!(n > 0 && d > 0);
    let q = n as f64 / d as f64;
    match compare_float_ratio(q, n, d) {
        Some(Ordering::Equal) => return interval(q, q),
        Some(Ordering::Less) => {
            let mut hi = q;
            // Casting both integer inputs can move the quotient a few ulps.
            for _ in 0..8 {
                hi = hi.next_up();
                match compare_float_ratio(hi, n, d) {
                    Some(Ordering::Equal | Ordering::Greater) => return interval(q, hi),
                    Some(Ordering::Less) => {}
                    None => break,
                }
            }
        }
        Some(Ordering::Greater) => {
            let mut lo = q;
            for _ in 0..8 {
                lo = lo.next_down();
                match compare_float_ratio(lo, n, d) {
                    Some(Ordering::Equal | Ordering::Less) => return interval(lo, q),
                    Some(Ordering::Greater) => {}
                    None => break,
                }
            }
        }
        None => {}
    }
    // Fully conservative fallback, including rounded u64 conversions.
    let nlo = (n as f64).next_down();
    let nhi = (n as f64).next_up();
    let dlo = (d as f64).next_down();
    let dhi = (d as f64).next_up();
    interval(down_nonnegative(nlo / dhi), (nhi / dlo).next_up())
}
fn compare_float_ratio(x: f64, n: u64, d: u64) -> Option<Ordering> {
    if !x.is_finite() || x <= 0.0 {
        return None;
    }
    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    if exponent == 0 {
        return None;
    }
    let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    let power = exponent - 1023 - 52;
    let mut left = u128::from(significand).checked_mul(u128::from(d))?;
    let mut right = u128::from(n);
    if power >= 0 {
        left = left.checked_mul(1_u128.checked_shl(power as u32)?)?;
    } else {
        right = right.checked_mul(1_u128.checked_shl((-power) as u32)?)?;
    }
    Some(left.cmp(&right))
}
