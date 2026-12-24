//! Ordered forestry moment monitors (partial BD-274, §10.6).
//!
//! The caller freezes and admits the study, null proof, forecast roster and
//! update calendar before supplying outcomes. This kernel checks their explicit
//! contract and folds one complete block at a time. A proof-backed label records
//! caller admission; it neither authenticates documents nor mints calibration,
//! skill, authority, or a gate certificate. Monitor state is rebuilt by folding
//! the original inputs, never by decoding a saved numerical state.

use super::eproc::BettingEProcess;
use crate::scores::{
    ForecastRaceUnit, MAX_RACE_SLOTS, RaceEstimand, RaceInput, RaceResult, ScoreError,
};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{Digest32, ForecastId};
use fforest_core::lift::det;
use fforest_core::snapshot::DocRef;
use fforest_core::units::Ratio;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MonitorKind {
    Coverage,
    Race,
    Cusum,
    SequentialPit,
    Aoa,
    Staleness,
    Conformal,
    Drift,
}

impl Canonical for MonitorKind {
    fn to_value(&self) -> Value {
        Value::str(kind_name(*self))
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        match value.as_str() {
            Some("Coverage") => Ok(Self::Coverage),
            Some("Race") => Ok(Self::Race),
            Some("Cusum") => Ok(Self::Cusum),
            Some("SequentialPit") => Ok(Self::SequentialPit),
            Some("Aoa") => Ok(Self::Aoa),
            Some("Staleness") => Ok(Self::Staleness),
            Some("Conformal") => Ok(Self::Conformal),
            Some("Drift") => Ok(Self::Drift),
            _ => Err(canonical::Error::new(0, "unknown monitor kind")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NullBasis {
    RankExchangeability,
    ConditionalMoments,
    Diagnostic,
}

/// FMT-NULL-1. Document digests name caller-retained, pre-outcome evidence.
/// Monitors consume and validate this DTO, so later caller edits cannot rearm or
/// change an existing path. The order_and_scope field binds the complete study
/// record, including its race estimand, weights, spans, roster and update order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NullContract {
    pub monitor: MonitorKind,
    pub basis: NullBasis,
    pub order_and_scope: Digest32,
    pub filtration: Digest32,
    pub predictable_bets: Digest32,
    pub moment_or_exchangeability: Digest32,
    pub missingness: Digest32,
    pub randomization: Digest32,
    pub dependence: Digest32,
    pub validity_review: Option<DocRef>,
    pub alpha: Option<Ratio>,
}

impl NullContract {
    pub fn validate(&self) -> Result<(), MonitorError> {
        match (self.basis, self.alpha) {
            (NullBasis::Diagnostic, None) => Ok(()),
            (NullBasis::Diagnostic, Some(_)) => Err(MonitorError::InvalidContract(
                "a diagnostic contract must have null alpha",
            )),
            (_, Some(alpha)) if alpha > Ratio::ZERO && alpha < Ratio::ONE => Ok(()),
            _ => Err(MonitorError::InvalidContract(
                "an inferential contract needs alpha strictly inside (0,1)",
            )),
        }
    }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        self.validate()
            .map_err(|error| canonical::Error::new(0, error.to_string()))?;
        canonical::to_bytes(self)
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, canonical::Error> {
        canonical::from_bytes(bytes)
    }

    pub fn digest(&self) -> Result<Digest32, canonical::Error> {
        Ok(Digest32::derive("FMT-NULL-1", &self.p8_bytes()?))
    }
}

impl Canonical for NullContract {
    fn to_value(&self) -> Value {
        Value::object([
            ("monitor", Value::str(kind_name(self.monitor))),
            ("basis", Value::str(basis_name(self.basis))),
            ("order_and_scope", self.order_and_scope.to_value()),
            ("filtration", self.filtration.to_value()),
            ("predictable_bets", self.predictable_bets.to_value()),
            (
                "moment_or_exchangeability",
                self.moment_or_exchangeability.to_value(),
            ),
            ("missingness", self.missingness.to_value()),
            ("randomization", self.randomization.to_value()),
            ("dependence", self.dependence.to_value()),
            ("validity_review", self.validity_review.to_value()),
            ("alpha", self.alpha.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        let expected = [
            "alpha",
            "basis",
            "dependence",
            "filtration",
            "missingness",
            "moment_or_exchangeability",
            "monitor",
            "order_and_scope",
            "predictable_bets",
            "randomization",
            "validity_review",
        ];
        let fields = value
            .as_object()
            .ok_or_else(|| canonical::Error::new(0, "NullContract must be an object"))?;
        let mut actual: Vec<_> = fields.iter().map(|(key, _)| key.as_str()).collect();
        actual.sort_unstable();
        if actual != expected {
            return Err(canonical::Error::new(0, "incorrect NullContract field set"));
        }
        let monitor = match read::<String>(value, "monitor")?.as_str() {
            "Coverage" => MonitorKind::Coverage,
            "Race" => MonitorKind::Race,
            "Cusum" => MonitorKind::Cusum,
            "SequentialPit" => MonitorKind::SequentialPit,
            "Aoa" => MonitorKind::Aoa,
            "Staleness" => MonitorKind::Staleness,
            "Conformal" => MonitorKind::Conformal,
            "Drift" => MonitorKind::Drift,
            _ => return Err(canonical::Error::new(0, "unknown monitor kind")),
        };
        let basis = match read::<String>(value, "basis")?.as_str() {
            "RankExchangeability" => NullBasis::RankExchangeability,
            "ConditionalMoments" => NullBasis::ConditionalMoments,
            "Diagnostic" => NullBasis::Diagnostic,
            _ => return Err(canonical::Error::new(0, "unknown null basis")),
        };
        let result = Self {
            monitor,
            basis,
            order_and_scope: read(value, "order_and_scope")?,
            filtration: read(value, "filtration")?,
            predictable_bets: read(value, "predictable_bets")?,
            moment_or_exchangeability: read(value, "moment_or_exchangeability")?,
            missingness: read(value, "missingness")?,
            randomization: read(value, "randomization")?,
            dependence: read(value, "dependence")?,
            validity_review: read(value, "validity_review")?,
            alpha: read(value, "alpha")?,
        };
        result
            .validate()
            .map_err(|error| canonical::Error::new(0, error.to_string()))?;
        Ok(result)
    }
}

fn read<T: Canonical>(value: &Value, name: &str) -> Result<T, canonical::Error> {
    T::from_value(
        value
            .get(name)
            .ok_or_else(|| canonical::Error::new(0, "missing null field"))?,
    )
}

fn kind_name(kind: MonitorKind) -> &'static str {
    match kind {
        MonitorKind::Coverage => "Coverage",
        MonitorKind::Race => "Race",
        MonitorKind::Cusum => "Cusum",
        MonitorKind::SequentialPit => "SequentialPit",
        MonitorKind::Aoa => "Aoa",
        MonitorKind::Staleness => "Staleness",
        MonitorKind::Conformal => "Conformal",
        MonitorKind::Drift => "Drift",
    }
}

fn basis_name(basis: NullBasis) -> &'static str {
    match basis {
        NullBasis::RankExchangeability => "RankExchangeability",
        NullBasis::ConditionalMoments => "ConditionalMoments",
        NullBasis::Diagnostic => "Diagnostic",
    }
}

/// Explicit caller decision. A document reference alone cannot admit a proof.
/// The reviewer/driver must independently verify the conditional null and bind
/// that decision to these exact contract bytes before requesting ProofBacked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofAdmission {
    DiagnosticOnly,
    ReviewedConditionalMoments { contract: Digest32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathValidity {
    Diagnostic,
    /// Caller-admitted conditional proof; not a kernel-issued certificate.
    ProofBacked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MonitorError {
    InvalidContract(&'static str),
    Canonical(canonical::Error),
    WrongMonitor,
    AdmissionMismatch,
    MissingReview,
    UnsupportedBasis,
    InvalidMean,
    UnrepresentableProbability,
    Ordinal { expected: u32, found: u32 },
    OrdinalExhausted,
    EstimandMismatch,
    InvalidInput(&'static str),
    ArithmeticOverflow,
    Score(ScoreError),
    NonFiniteState,
}

impl fmt::Display for MonitorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidContract(why) => write!(f, "invalid null contract: {why}"),
            Self::Canonical(error) => fmt::Display::fmt(error, f),
            Self::WrongMonitor => f.write_str("null contract names a different monitor"),
            Self::AdmissionMismatch => {
                f.write_str("proof admission names a different contract digest")
            }
            Self::MissingReview => {
                f.write_str("proof admission requires a retained validity review")
            }
            Self::UnsupportedBasis => {
                f.write_str("moment monitor requires conditional-moment admission")
            }
            Self::InvalidMean => {
                f.write_str("block null mean must lie strictly inside (0,1)")
            }
            Self::UnrepresentableProbability => {
                f.write_str("probability projects to a forbidden binary64 endpoint")
            }
            Self::Ordinal { expected, found } => {
                write!(f, "expected update ordinal {expected}, found {found}")
            }
            Self::OrdinalExhausted => f.write_str("monitor update ordinal exhausted"),
            Self::EstimandMismatch => f.write_str("race estimand differs from its frozen monitor"),
            Self::InvalidInput(why) => write!(f, "invalid monitor input: {why}"),
            Self::ArithmeticOverflow => {
                f.write_str("block arithmetic exceeds its exact representation")
            }
            Self::Score(error) => fmt::Display::fmt(error, f),
            Self::NonFiniteState => f.write_str("monitor fold would produce non-finite state"),
        }
    }
}

impl std::error::Error for MonitorError {}

impl From<canonical::Error> for MonitorError {
    fn from(value: canonical::Error) -> Self {
        Self::Canonical(value)
    }
}
impl From<ScoreError> for MonitorError {
    fn from(value: ScoreError) -> Self {
        Self::Score(value)
    }
}

#[derive(Clone, Debug)]
struct Path {
    contract: NullContract,
    digest: Digest32,
    validity: PathValidity,
    log_threshold: Option<f64>,
    next: u32,
    first_crossing: Option<u32>,
}

/// A numerical path step, retaining the frozen contract and caller admission.
/// A crossing stays recorded after wealth falls. There is no implicit rearm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MonitorStep {
    pub ordinal: u32,
    pub contract: Digest32,
    pub validity: PathValidity,
    pub log_e: f64,
    pub first_crossing: Option<u32>,
}

impl MonitorStep {
    /// May overflow to infinity; use log_e for long paths and comparisons.
    pub fn e_value(self) -> f64 {
        det::exp(self.log_e)
    }

    /// A numerical crossing with explicit caller proof admission. This is not
    /// calibration evidence, a skill claim, or an authority token.
    pub fn proof_backed_crossing(self) -> bool {
        self.validity == PathValidity::ProofBacked && self.first_crossing.is_some()
    }
}

impl Path {
    fn new(
        contract: NullContract,
        kind: MonitorKind,
        admission: ProofAdmission,
    ) -> Result<Self, MonitorError> {
        Self::new_with_multiplier(contract, kind, admission, 1.0)
    }

    fn new_with_multiplier(
        contract: NullContract,
        kind: MonitorKind,
        admission: ProofAdmission,
        threshold_multiplier: f64,
    ) -> Result<Self, MonitorError> {
        contract.validate()?;
        if contract.monitor != kind {
            return Err(MonitorError::WrongMonitor);
        }
        if !threshold_multiplier.is_finite() || threshold_multiplier < 1.0 {
            return Err(MonitorError::InvalidInput(
                "threshold multiplier must be finite and >= 1",
            ));
        }
        let digest = contract.digest()?;
        let validity = match admission {
            ProofAdmission::DiagnosticOnly => PathValidity::Diagnostic,
            ProofAdmission::ReviewedConditionalMoments { contract: admitted } => {
                if admitted != digest {
                    return Err(MonitorError::AdmissionMismatch);
                }
                if contract.basis != NullBasis::ConditionalMoments {
                    return Err(MonitorError::UnsupportedBasis);
                }
                if contract.validity_review.is_none() {
                    return Err(MonitorError::MissingReview);
                }
                PathValidity::ProofBacked
            }
        };
        let log_threshold = contract
            .alpha
            .map(|alpha| interior_probability(alpha, false))
            .transpose()?
            .map(|alpha| det::ln(threshold_multiplier) - det::ln(alpha));
        Ok(Self {
            contract,
            digest,
            validity,
            log_threshold,
            next: 0,
            first_crossing: None,
        })
    }

    fn check_ordinal(&self, ordinal: u32) -> Result<(), MonitorError> {
        if ordinal != self.next {
            return Err(MonitorError::Ordinal {
                expected: self.next,
                found: ordinal,
            });
        }
        self.next
            .checked_add(1)
            .ok_or(MonitorError::OrdinalExhausted)?;
        Ok(())
    }

    fn finish(&mut self, log_e: f64) -> Result<MonitorStep, MonitorError> {
        if !log_e.is_finite() {
            return Err(MonitorError::NonFiniteState);
        }
        let ordinal = self.next;
        let next = self.next.checked_add(1).ok_or(MonitorError::OrdinalExhausted)?;
        if self.first_crossing.is_none()
            && self.log_threshold.is_some_and(|threshold| log_e >= threshold)
        {
            self.first_crossing = Some(ordinal);
        }
        self.next = next;
        Ok(MonitorStep {
            ordinal,
            contract: self.digest,
            validity: self.validity,
            log_e,
            first_crossing: self.first_crossing,
        })
    }
}

fn interior_probability(value: Ratio, upward: bool) -> Result<f64, MonitorError> {
    let scalar = project_probability(value, upward)?;
    if !(scalar > 0.0 && scalar < 1.0) {
        return Err(MonitorError::UnrepresentableProbability);
    }
    Ok(scalar)
}

// Exact integer cross-products direct the scalar projection. A nonzero Ratio
// in [0,1] is at least 1/u64::MAX, hence normal binary64; the products fit in
// 117 bits. Rounded numerator/denominator casts may err by more than one ulp,
// so check each candidate instead of blindly widening a single division.
// Observations project down, each arm's null mean projects up, and alpha down.
// This preserves the direction of the supplied conditional-moment inequalities;
// the lifted floating wealth/log calculation is not an outward-certified proof.
fn project_probability(value: Ratio, upward: bool) -> Result<f64, MonitorError> {
    if value < Ratio::ZERO || value > Ratio::ONE {
        return Err(MonitorError::InvalidInput("probability lies outside [0,1]"));
    }
    if value == Ratio::ZERO {
        return Ok(0.0);
    }
    if value == Ratio::ONE {
        return Ok(1.0);
    }
    let mut scalar = value.as_f64();
    for _ in 0..8 {
        let bits = scalar.to_bits();
        let mantissa = u128::from((bits & ((1_u64 << 52) - 1)) | (1_u64 << 52));
        let shift = (1075 - ((bits >> 52) & 0x7ff)) as u32;
        let left = mantissa * u128::from(value.den());
        let right = u128::try_from(value.num())
            .ok()
            .and_then(|num| {
                1_u128
                    .checked_shl(shift)
                    .and_then(|power| num.checked_mul(power))
            })
            .ok_or(MonitorError::ArithmeticOverflow)?;
        if (upward && left >= right) || (!upward && left <= right) {
            return Ok(scalar);
        }
        scalar = if upward {
            scalar.next_up()
        } else {
            scalar.next_down()
        };
    }
    Err(MonitorError::ArithmeticOverflow)
}

#[derive(Clone, Debug)]
pub struct PairwiseRace {
    path: Path,
    estimand: RaceEstimand,
    proc: BettingEProcess,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaceStep {
    pub input: RaceInput,
    /// Explicit binary64 projection consumed by the lifted moment kernel.
    pub scalar_x: f64,
    pub monitor: MonitorStep,
}

impl PairwiseRace {
    pub fn new(
        contract: NullContract,
        estimand: RaceEstimand,
        admission: ProofAdmission,
    ) -> Result<Self, MonitorError> {
        Ok(Self {
            path: Path::new(contract, MonitorKind::Race, admission)?,
            estimand,
            proc: BettingEProcess::new(0.5),
        })
    }

    pub fn contract(&self) -> &NullContract {
        &self.path.contract
    }
    pub fn next_ordinal(&self) -> u32 {
        self.path.next
    }
    pub fn log_e_value(&self) -> f64 {
        self.proc.log_e_value()
    }
    pub fn first_crossing(&self) -> Option<u32> {
        self.path.first_crossing
    }

    /// Fold an already scored complete unit. The caller binds the unit and its
    /// forecasts to the contract's study; this API checks arithmetic shape and
    /// estimand, not the unavailable study/ledger admission evidence.
    pub fn advance(&mut self, ordinal: u32, input: RaceInput) -> Result<RaceStep, MonitorError> {
        self.path.check_ordinal(ordinal)?;
        if input.estimand != self.estimand {
            return Err(MonitorError::EstimandMismatch);
        }
        let count = input
            .resolved
            .checked_add(input.missing)
            .and_then(|n| n.checked_add(input.void))
            .and_then(|n| n.checked_add(input.redacted));
        if input.slots == 0 || input.slots > MAX_RACE_SLOTS || count != Some(input.slots) {
            return Err(MonitorError::InvalidInput(
                "race counts do not cover the complete nonempty roster",
            ));
        }
        if input.x < Ratio::ZERO || input.x > Ratio::ONE {
            return Err(MonitorError::InvalidInput("race x lies outside [0,1]"));
        }
        if input.resolved == 0 && input.x != Ratio::ZERO {
            return Err(MonitorError::InvalidInput(
                "an entirely unresolved race unit must have x=0",
            ));
        }
        let scalar_x = project_probability(input.x, false)?;
        let mut proc = self.proc.clone();
        let log_e = proc.observe(scalar_x);
        let monitor = self.path.finish(log_e)?;
        self.proc = proc;
        Ok(RaceStep {
            input,
            scalar_x,
            monitor,
        })
    }

    /// Compute both losses from the frozen pair and the same raw outcome,
    /// preserving all Missing/Void/Redacted slots, before advancing once.
    pub fn advance_forecasts(
        &mut self,
        ordinal: u32,
        unit: &ForecastRaceUnit,
        outcomes: Vec<(ForecastId, RaceResult)>,
    ) -> Result<RaceStep, MonitorError> {
        self.path.check_ordinal(ordinal)?;
        let input = unit.evaluate(outcomes)?;
        self.advance(ordinal, input)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockObservation {
    Resolved(Ratio),
    Missing,
    Void,
    Redacted,
}

/// Complete frozen block roster. IDs fix the arithmetic order and ensure an
/// omitted, repeated or substituted forecast cannot quietly change the mean.
#[derive(Clone, Debug)]
pub struct BlockRoster {
    slots: Vec<(ForecastId, Ratio)>,
    weight: Ratio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockInput {
    x_up: Ratio,
    x_down: Ratio,
    slots: usize,
    resolved: usize,
    missing: usize,
    void: usize,
    redacted: usize,
}

impl BlockInput {
    pub fn x_up(self) -> Ratio {
        self.x_up
    }
    pub fn x_down(self) -> Ratio {
        self.x_down
    }
    pub fn slots(self) -> usize {
        self.slots
    }
    pub fn resolved(self) -> usize {
        self.resolved
    }
    pub fn missing(self) -> usize {
        self.missing
    }
    pub fn void(self) -> usize {
        self.void
    }
    pub fn redacted(self) -> usize {
        self.redacted
    }
}

impl BlockRoster {
    pub fn freeze(mut slots: Vec<(ForecastId, Ratio)>) -> Result<Self, MonitorError> {
        if slots.is_empty() || slots.len() > MAX_RACE_SLOTS {
            return Err(MonitorError::InvalidInput(
                "block roster is empty or exceeds its slot limit",
            ));
        }
        slots.sort_unstable_by_key(|slot| slot.0);
        if slots.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(MonitorError::InvalidInput(
                "duplicate forecast ID in block roster",
            ));
        }
        let mut weight = Ratio::ZERO;
        for &(_, w) in &slots {
            if w <= Ratio::ZERO {
                return Err(MonitorError::InvalidInput("block weights must be positive"));
            }
            weight = weight
                .checked_add(w)
                .ok_or(MonitorError::ArithmeticOverflow)?;
        }
        Ok(Self { slots, weight })
    }

    pub fn evaluate(
        &self,
        mut observations: Vec<(ForecastId, BlockObservation)>,
    ) -> Result<BlockInput, MonitorError> {
        if observations.len() != self.slots.len() {
            return Err(MonitorError::InvalidInput(
                "block observations differ from frozen roster",
            ));
        }
        observations.sort_unstable_by_key(|row| row.0);
        let mut result = BlockInput {
            x_up: Ratio::ZERO,
            x_down: Ratio::ZERO,
            slots: self.slots.len(),
            resolved: 0,
            missing: 0,
            void: 0,
            redacted: 0,
        };
        for (&(expected, weight), (id, observation)) in self.slots.iter().zip(observations) {
            if id != expected {
                return Err(MonitorError::InvalidInput(
                    "block observations differ from frozen roster",
                ));
            }
            match observation {
                BlockObservation::Resolved(value) => {
                    if value < Ratio::ZERO || value > Ratio::ONE {
                        return Err(MonitorError::InvalidInput(
                            "block observation lies outside [0,1]",
                        ));
                    }
                    let complement = Ratio::ONE
                        .checked_sub(value)
                        .ok_or(MonitorError::ArithmeticOverflow)?;
                    result.x_up = result
                        .x_up
                        .checked_add(
                            weight
                                .checked_mul(value)
                                .ok_or(MonitorError::ArithmeticOverflow)?,
                        )
                        .ok_or(MonitorError::ArithmeticOverflow)?;
                    result.x_down = result
                        .x_down
                        .checked_add(
                            weight
                                .checked_mul(complement)
                                .ok_or(MonitorError::ArithmeticOverflow)?,
                        )
                        .ok_or(MonitorError::ArithmeticOverflow)?;
                    result.resolved += 1;
                }
                BlockObservation::Missing => result.missing += 1,
                BlockObservation::Void => result.void += 1,
                BlockObservation::Redacted => result.redacted += 1,
            }
        }
        result.x_up = result
            .x_up
            .checked_div(self.weight)
            .ok_or(MonitorError::ArithmeticOverflow)?;
        result.x_down = result
            .x_down
            .checked_div(self.weight)
            .ok_or(MonitorError::ArithmeticOverflow)?;
        Ok(result)
    }
}

#[derive(Clone, Debug)]
pub struct BlockPair {
    path: Path,
    mean: Ratio,
    up: BettingEProcess,
    down: BettingEProcess,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockStep {
    pub input: BlockInput,
    pub scalar_up: f64,
    pub scalar_down: f64,
    pub log_up: f64,
    pub log_down: f64,
    pub monitor: MonitorStep,
}

impl BlockPair {
    /// Two-sided coverage mean test. The down null is 1-m, not m. Other
    /// monitor kinds require their own aggregation and error allocation.
    pub fn new(
        mean: Ratio,
        contract: NullContract,
        admission: ProofAdmission,
    ) -> Result<Self, MonitorError> {
        Self::new_for_kind(MonitorKind::Coverage, mean, contract, admission, 1.0)
    }

    /// Construct a two-sided `BlockPair` for a named monitor kind with an explicit
    /// threshold multiplier (e.g., `2.0` for `SequentialPit` so each of `loc`/`disp`
    /// alarms at `2/alpha = 200` at `alpha = 1/100`).
    pub(crate) fn new_for_kind(
        kind: MonitorKind,
        mean: Ratio,
        contract: NullContract,
        admission: ProofAdmission,
        threshold_multiplier: f64,
    ) -> Result<Self, MonitorError> {
        if mean <= Ratio::ZERO || mean >= Ratio::ONE {
            return Err(MonitorError::InvalidMean);
        }
        let m = interior_probability(mean, true)?;
        let complement = Ratio::ONE
            .checked_sub(mean)
            .ok_or(MonitorError::ArithmeticOverflow)?;
        let down = interior_probability(complement, true)?;
        Ok(Self {
            path: Path::new_with_multiplier(contract, kind, admission, threshold_multiplier)?,
            mean,
            up: BettingEProcess::new(m),
            down: BettingEProcess::new(down),
        })
    }

    pub fn contract(&self) -> &NullContract {
        &self.path.contract
    }
    pub fn validity(&self) -> PathValidity {
        self.path.validity
    }
    pub fn mean(&self) -> Ratio {
        self.mean
    }
    pub fn next_ordinal(&self) -> u32 {
        self.path.next
    }
    pub fn first_crossing(&self) -> Option<u32> {
        self.path.first_crossing
    }
    pub fn log_e_value(&self) -> f64 {
        log_mean(self.up.log_e_value(), self.down.log_e_value())
    }
    pub fn log_up(&self) -> f64 {
        self.up.log_e_value()
    }
    pub fn log_down(&self) -> f64 {
        self.down.log_e_value()
    }

    pub fn advance(&mut self, ordinal: u32, input: BlockInput) -> Result<BlockStep, MonitorError> {
        self.path.check_ordinal(ordinal)?;
        let scalar_up = project_probability(input.x_up, false)?;
        let scalar_down = project_probability(input.x_down, false)?;
        let mut up = self.up.clone();
        let mut down = self.down.clone();
        let log_up = up.observe(scalar_up);
        let log_down = down.observe(scalar_down);
        let monitor = self.path.finish(log_mean(log_up, log_down))?;
        self.up = up;
        self.down = down;
        Ok(BlockStep {
            input,
            scalar_up,
            scalar_down,
            log_up,
            log_down,
            monitor,
        })
    }

    /// Advance a `BlockPair` from checked `[0, 1]` scalar means (used by `SequentialPit`,
    /// where `u_i` and `4(u_i - 1/2)^2` are binary64 randomized PIT values).
    pub(crate) fn advance_scalars(
        &mut self,
        ordinal: u32,
        scalar_up: f64,
        scalar_down: f64,
    ) -> Result<(f64, f64, MonitorStep), MonitorError> {
        self.path.check_ordinal(ordinal)?;
        if !scalar_up.is_finite()
            || !scalar_down.is_finite()
            || !(0.0..=1.0).contains(&scalar_up)
            || !(0.0..=1.0).contains(&scalar_down)
        {
            return Err(MonitorError::InvalidInput(
                "block scalar inputs must lie in [0,1]",
            ));
        }
        let mut up = self.up.clone();
        let mut down = self.down.clone();
        let log_up = up.observe(scalar_up);
        let log_down = down.observe(scalar_down);
        let monitor = self.path.finish(log_mean(log_up, log_down))?;
        self.up = up;
        self.down = down;
        Ok((log_up, log_down, monitor))
    }
}

pub(crate) fn log_mean(a: f64, b: f64) -> f64 {
    let hi = a.max(b);
    let lo = a.min(b);
    hi + det::ln((1.0 + det::exp(lo - hi)) * 0.5)
}
