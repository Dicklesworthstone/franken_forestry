//! Exact negative-survey inference and separate clearance (§7.4, BD-047).
//! Geometry, observation-model admission and calendars remain the caller's
//! responsibility. No historical posterior is erased when clearance expires.

use crate::claim::interval::{ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata};
use crate::claim::representation::Representation;
use crate::claim::state::AbsenceClass;
use crate::claim::support::{Support, SupportAtoms};
use fforest_core::canonical::{self, Canonical, Error, Value, obj, require_fields};
use fforest_core::ids::{CellId, Digest32};
use fforest_core::refusal::{REF_122, REF_218, Refusal, RefusalCode};
use fforest_core::time::{ForestTime, GrowthCalendar, TimeInterval};
use fforest_core::units::{DecayLaw, ExactQty, Interval, Known, MeasUnit, Ratio};
use std::{collections::BTreeMap, fmt};

/// Dimensionless unit `1` in `registries/units.toml`.
pub const DIMENSIONLESS_UNIT: MeasUnit = MeasUnit(21);

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AbsenceError {
    Probability { field: &'static str },
    UninformativeSensitivity,
    ImpossibleObservation,
    ArithmeticOverflow,
    JointLawMissing { group: Digest32 },
    DuplicateJointLaw { group: Digest32 },
    InconsistentGroup { group: Digest32 },
    UnsupportedExtent,
    InvalidCoverage,
    InsufficientCoverage,
    InsufficientSensitivity,
    Expired,
    SurveyNotComplete,
    InvalidExpiry,
    PositiveDetection,
    ModelDigestMismatch,
    UnknownCoverage,
}
impl AbsenceError {
    pub const fn code(&self) -> RefusalCode {
        RefusalCode(122)
    }

    pub fn locator(&self) -> String {
        match self {
            Self::Probability { field } => format!("absence/probability/{field}"),
            Self::UninformativeSensitivity => "absence/uninformative_sensitivity".into(),
            Self::ImpossibleObservation => "absence/impossible_observation".into(),
            Self::ArithmeticOverflow => "absence/overflow".into(),
            Self::JointLawMissing { group } => format!("absence/joint_law_missing/{group}"),
            Self::DuplicateJointLaw { group } => format!("absence/duplicate_joint_law/{group}"),
            Self::InconsistentGroup { group } => format!("absence/inconsistent_group/{group}"),
            Self::UnsupportedExtent => "absence/unsupported_extent".into(),
            Self::InvalidCoverage => "absence/invalid_coverage".into(),
            Self::InsufficientCoverage => "absence/insufficient_coverage".into(),
            Self::InsufficientSensitivity => "absence/insufficient_sensitivity".into(),
            Self::Expired => "absence/expired".into(),
            Self::SurveyNotComplete => "absence/survey_not_complete".into(),
            Self::InvalidExpiry => "absence/invalid_expiry".into(),
            Self::PositiveDetection => "absence/positive_detection".into(),
            Self::ModelDigestMismatch => "absence/model_digest_mismatch".into(),
            Self::UnknownCoverage => "absence/unknown_coverage".into(),
        }
    }

    pub fn to_refusal(&self) -> Refusal {
        Refusal::at(REF_122, self.locator()).expect("registered G-ABS 122 locator")
    }
}
impl From<AbsenceError> for Refusal {
    fn from(value: AbsenceError) -> Self {
        value.to_refusal()
    }
}
impl fmt::Display for AbsenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Probability{field}=>write!(f,"{field} must be an exact probability in [0,1]"),
            Self::UninformativeSensitivity=>f.write_str("A1 sensitivity supplies no admitted negative likelihood; record a qualified survey"),
            Self::ImpossibleObservation=>f.write_str("the declared negative observation has zero probability; reconcile the observation model"),
            Self::ArithmeticOverflow=>f.write_str("exact survey arithmetic exceeds its bounded representation; review over-precise inputs"),
            Self::JointLawMissing{group}=>write!(f,"repeat group {group} needs a registered joint observation law"),
            Self::DuplicateJointLaw{group}=>write!(f,"repeat group {group} has duplicate joint observation laws"),
            Self::InconsistentGroup{group}=>write!(f,"repeat group {group} contains differing detection or false-positive rates"),
            Self::UnsupportedExtent=>f.write_str("survey extent or season does not support this request; survey the requested footprint"),
            Self::InvalidCoverage=>f.write_str("coverage needs a nonzero unit area and a surveyed area no larger than that unit"),
            Self::InsufficientCoverage=>f.write_str("survey coverage is below the policy minimum; survey the remaining footprint"),
            Self::InsufficientSensitivity=>f.write_str("survey sensitivity is below q_min; use a more sensitive survey"),
            Self::Expired=>f.write_str("clearance has expired; resurvey before clearance can be renewed"),
            Self::SurveyNotComplete=>f.write_str("clearance cannot use a survey whose observation window has not ended"),
            Self::InvalidExpiry=>f.write_str("clearance expiry must follow the observation window"),
            Self::PositiveDetection=>f.write_str("a positive detection cannot establish absence clearance"),
            Self::ModelDigestMismatch=>f.write_str("observation model digest does not match SurveyLikelihood.observation_model"),
            Self::UnknownCoverage=>f.write_str("integer cm^2 coverage atoms are unknown; unknown coverage never clears"),
        }
    }
}
impl std::error::Error for AbsenceError {}

fn probability(p: Ratio, field: &'static str) -> Result<(), AbsenceError> {
    if (Ratio::ZERO..=Ratio::ONE).contains(&p) {
        Ok(())
    } else {
        Err(AbsenceError::Probability { field })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObservationModel {
    pub q: Ratio,
    pub f: Ratio,
    pub correlated_group: Option<Digest32>,
}
impl ObservationModel {
    pub fn new(
        q: Ratio,
        f: Ratio,
        correlated_group: Option<Digest32>,
    ) -> Result<Self, AbsenceError> {
        let m = Self {
            q,
            f,
            correlated_group,
        };
        m.check()?;
        Ok(m)
    }
    pub fn check(&self) -> Result<(), AbsenceError> {
        probability(self.q, "q")?;
        probability(self.f, "f")
    }
    pub fn digest(&self) -> Result<Digest32, Error> {
        Ok(Digest32::derive(
            "FMT-SURVEYLIK-1/observation",
            &canonical::to_bytes(self)?,
        ))
    }
}
impl Canonical for ObservationModel {
    fn to_value(&self) -> Value {
        obj([
            ("q", self.q.to_value()),
            ("f", self.f.to_value()),
            ("correlated_group", self.correlated_group.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["q", "f", "correlated_group"])?;
        Self::new(
            Ratio::from_value(v.get("q").expect("checked field"))?,
            Ratio::from_value(v.get("f").expect("checked field"))?,
            Option::<Digest32>::from_value(v.get("correlated_group").expect("checked field"))?,
        )
        .map_err(|e| Error::new(0, e.to_string()))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OccupancyTransition {
    pub colonization: Interval<Ratio>,
    pub extinction: Interval<Ratio>,
}
impl OccupancyTransition {
    pub fn check(&self) -> Result<(), AbsenceError> {
        for p in [self.colonization.lo(), self.colonization.hi()] {
            probability(*p, "colonization")?;
        }
        for p in [self.extinction.lo(), self.extinction.hi()] {
            probability(*p, "extinction")?;
        }
        Ok(())
    }
    pub fn digest(&self) -> Result<Digest32, Error> {
        Ok(Digest32::derive(
            "FMT-SURVEYLIK-1/transition",
            &canonical::to_bytes(self)?,
        ))
    }
}
impl Canonical for OccupancyTransition {
    fn to_value(&self) -> Value {
        obj([
            ("colonization", self.colonization.to_value()),
            ("extinction", self.extinction.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["colonization", "extinction"])?;
        let t = Self {
            colonization: Interval::<Ratio>::from_value(
                v.get("colonization").expect("checked field"),
            )?,
            extinction: Interval::<Ratio>::from_value(v.get("extinction").expect("checked field"))?,
        };
        t.check().map_err(|e| Error::new(0, e.to_string()))?;
        Ok(t)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JointLaw {
    PerfectDependence,
    Independent,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JointLawRow {
    pub group: Digest32,
    pub law: JointLaw,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// Bayes odds are kept as an integer pair. Cross-cancel ALL factors before
// multiplying; this avoids overflowing a Ratio merely because an intermediate
// likelihood has a denominator larger than the final posterior's denominator.
fn update_odds(
    present: u128,
    absent: u128,
    m: &ObservationModel,
) -> Result<(u128, u128), AbsenceError> {
    m.check()?;
    if m.q == Ratio::ZERO {
        return Err(AbsenceError::UninformativeSensitivity);
    }
    let mut n = [
        present,
        u128::from(m.q.den()) - m.q.num() as u128,
        u128::from(m.f.den()),
    ];
    let mut d = [
        absent,
        u128::from(m.f.den()) - m.f.num() as u128,
        u128::from(m.q.den()),
    ];
    let nzero = n.contains(&0);
    let dzero = d.contains(&0);
    match (nzero, dzero) {
        (true, true) => return Err(AbsenceError::ImpossibleObservation),
        (true, false) => return Ok((0, 1)),
        (false, true) => return Ok((1, 0)),
        _ => (),
    }
    for a in &mut n {
        for b in &mut d {
            let g = gcd(*a, *b);
            *a /= g;
            *b /= g;
        }
    }
    let product = |xs: [u128; 3]| {
        xs.into_iter()
            .try_fold(1u128, |a, b| a.checked_mul(b))
            .ok_or(AbsenceError::ArithmeticOverflow)
    };
    Ok((product(n)?, product(d)?))
}
fn normalize(present: u128, absent: u128) -> Result<Ratio, AbsenceError> {
    let sum = present
        .checked_add(absent)
        .ok_or(AbsenceError::ArithmeticOverflow)?;
    if sum == 0 {
        return Err(AbsenceError::ImpossibleObservation);
    }
    let g = gcd(present, sum);
    let num = i64::try_from(present / g).map_err(|_| AbsenceError::ArithmeticOverflow)?;
    let den = u64::try_from(sum / g).map_err(|_| AbsenceError::ArithmeticOverflow)?;
    Ratio::from_parts(num, den).map_err(|_| AbsenceError::ArithmeticOverflow)
}

pub fn posterior_after_negative(prior: Ratio, m: &ObservationModel) -> Result<Ratio, AbsenceError> {
    probability(prior, "prior")?;
    let (n, d) = update_odds(
        prior.num() as u128,
        u128::from(prior.den()) - prior.num() as u128,
        m,
    )?;
    normalize(n, d)
}

/// Visit-group laws are supplied by the caller's registered model. A tagged
/// group without a law is refused, including a group with only one retained
/// visit; production callers must not infer independence from repeated rows.
pub fn posterior_repeats(
    prior: Ratio,
    visits: &[ObservationModel],
    joint: &[JointLawRow],
) -> Result<Ratio, AbsenceError> {
    probability(prior, "prior")?;
    let mut laws = BTreeMap::new();
    for row in joint {
        if laws.insert(row.group, row.law).is_some() {
            return Err(AbsenceError::DuplicateJointLaw { group: row.group });
        }
    }
    let mut seen = BTreeMap::new();
    let mut selected = Vec::new();
    // Validate the complete roster before doing arithmetic. A contradictory
    // model must not disappear because an earlier visit made p=0 or p=1.
    for m in visits {
        m.check()?;
        if m.q == Ratio::ZERO {
            return Err(AbsenceError::UninformativeSensitivity);
        }
        if let Some(group) = m.correlated_group {
            let law = *laws
                .get(&group)
                .ok_or(AbsenceError::JointLawMissing { group })?;
            if let Some((q, f)) = seen.insert(group, (m.q, m.f)) {
                if (q, f) != (m.q, m.f) {
                    return Err(AbsenceError::InconsistentGroup { group });
                }
                if law == JointLaw::PerfectDependence {
                    continue;
                }
            }
        }
        selected.push(m);
    }
    let mut n = prior.num() as u128;
    let mut d = u128::from(prior.den()) - n;
    for m in selected {
        (n, d) = update_odds(n, d, m)?;
    }
    normalize(n, d)
}

pub fn propagate(p: Ratio, extinction: Ratio, colonization: Ratio) -> Result<Ratio, AbsenceError> {
    for (value, name) in [
        (p, "occupancy"),
        (extinction, "extinction"),
        (colonization, "colonization"),
    ] {
        probability(value, name)?;
    }
    // A two-term exact convex combination; no platform floating arithmetic.
    let complement = |x| {
        Ratio::ONE
            .checked_sub(x)
            .ok_or(AbsenceError::ArithmeticOverflow)
    };
    let survival = complement(extinction)?;
    if survival == colonization {
        return Ok(colonization);
    }
    let stays = p
        .checked_mul(survival)
        .ok_or(AbsenceError::ArithmeticOverflow)?;
    let arrives = complement(p)?
        .checked_mul(colonization)
        .ok_or(AbsenceError::ArithmeticOverflow)?;
    stays
        .checked_add(arrives)
        .ok_or(AbsenceError::ArithmeticOverflow)
}

/// Bounds on current occupancy. No transition model means [0,1], not the
/// historical posterior carried forward as a point or decayed to zero.
pub fn present_occupancy(
    p: Ratio,
    transition: Option<&OccupancyTransition>,
) -> Result<Interval<Ratio>, AbsenceError> {
    probability(p, "occupancy")?;
    match transition {
        None => Ok(Interval::new(Ratio::ZERO, Ratio::ONE).expect("ordered probabilities")),
        Some(t) => {
            t.check()?;
            let lo = propagate(p, *t.extinction.hi(), *t.colonization.lo())?;
            let hi = propagate(p, *t.extinction.lo(), *t.colonization.hi())?;
            Ok(Interval::new(lo, hi).expect("monotone convex combination"))
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SurveyObservation {
    NoDetection,
    SubThresholdDetection,
}
#[derive(Clone, Debug)]
pub struct EffortFacts {
    pub in_extent: bool,
    pub in_season: bool,
    pub effort_recorded: bool,
    pub q_detect: Option<Ratio>,
    pub observation: SurveyObservation,
}
/// Classify one already split footprint. The spatial caller must first split
/// partial-unit surveys; this scalar function cannot certify an unsurveyed area.
pub fn classify(f: &EffortFacts) -> Result<AbsenceClass, AbsenceError> {
    if let Some(q) = f.q_detect {
        probability(q, "q_detect")?;
    }
    if !f.in_extent {
        return Ok(AbsenceClass::A0);
    }
    if !f.effort_recorded {
        return Ok(AbsenceClass::A4);
    }
    if f.observation == SurveyObservation::SubThresholdDetection {
        return Ok(AbsenceClass::A3);
    }
    if !f.in_season || f.q_detect.is_none_or(|q| q == Ratio::ZERO) {
        return Ok(AbsenceClass::A1);
    }
    Ok(AbsenceClass::A2)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClearancePolicy {
    pub q_min: Ratio,
    pub min_coverage: Ratio,
    pub decay: DecayLaw,
}
impl ClearancePolicy {
    pub fn new(q_min: Ratio, min_coverage: Ratio, decay: DecayLaw) -> Result<Self, AbsenceError> {
        let c = Self {
            q_min,
            min_coverage,
            decay,
        };
        c.check()?;
        Ok(c)
    }
    pub fn with_default_q_min(min_coverage: Ratio, decay: DecayLaw) -> Result<Self, AbsenceError> {
        let c = Self {
            q_min: Ratio::new(1, 2).expect("constant"),
            min_coverage,
            decay,
        };
        c.check()?;
        Ok(c)
    }
    pub fn check(&self) -> Result<(), AbsenceError> {
        probability(self.q_min, "q_min")?;
        probability(self.min_coverage, "min_coverage")
    }
}

impl Canonical for ClearancePolicy {
    fn to_value(&self) -> Value {
        obj([
            ("decay", self.decay.to_value()),
            ("min_coverage", self.min_coverage.to_value()),
            ("q_min", self.q_min.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["decay", "min_coverage", "q_min"])?;
        Self::new(
            Ratio::from_value(v.get("q_min").expect("checked field"))?,
            Ratio::from_value(v.get("min_coverage").expect("checked field"))?,
            DecayLaw::from_value(v.get("decay").expect("checked field"))?,
        )
        .map_err(|e| Error::new(0, e.to_string()))
    }
}

/// Strict P-8 decoder for [`ClearancePolicy`] (refuses 218 if `min_coverage` is missing or invalid).
pub fn decode_clearance_policy(bytes: &[u8]) -> Result<ClearancePolicy, Refusal> {
    canonical::from_bytes::<ClearancePolicy>(bytes)
        .map_err(|_| Refusal::at(REF_218, "absence.clearance_policy").expect("registered 218"))
}

/// FMT-SURVEYLIK-1 negative-survey likelihood record (§7.4, BD-047).
/// Historical likelihood and footprint survive unchanged after clearance expiry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SurveyLikelihood {
    observed: TimeInterval,
    footprint: Support,
    effort: Digest32,
    observation_model: Digest32,
    transition_model: Option<Digest32>,
    clearance_expires: ForestTime,
}

impl SurveyLikelihood {
    pub fn new(
        observed: TimeInterval,
        footprint: Support,
        effort: Digest32,
        observation_model: Digest32,
        transition_model: Option<Digest32>,
        clearance_expires: ForestTime,
    ) -> Result<Self, Refusal> {
        if clearance_expires <= observed.end() {
            return Err(AbsenceError::InvalidExpiry.to_refusal());
        }
        canonical::to_bytes(&footprint)
            .map_err(|_| Refusal::at(REF_218, "surveylik.footprint").expect("registered 218"))?;
        Ok(Self {
            observed,
            footprint,
            effort,
            observation_model,
            transition_model,
            clearance_expires,
        })
    }

    pub const fn observed(&self) -> TimeInterval {
        self.observed
    }
    pub fn footprint(&self) -> &Support {
        &self.footprint
    }
    pub const fn effort(&self) -> Digest32 {
        self.effort
    }
    pub const fn observation_model(&self) -> Digest32 {
        self.observation_model
    }
    pub const fn transition_model(&self) -> Option<Digest32> {
        self.transition_model
    }
    pub const fn clearance_expires(&self) -> ForestTime {
        self.clearance_expires
    }
}

impl Canonical for SurveyLikelihood {
    fn to_value(&self) -> Value {
        obj([
            ("clearance_expires", self.clearance_expires.to_value()),
            ("effort", self.effort.to_value()),
            ("footprint", self.footprint.to_value()),
            ("observation_model", self.observation_model.to_value()),
            ("observed", self.observed.to_value()),
            ("transition_model", self.transition_model.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "clearance_expires",
                "effort",
                "footprint",
                "observation_model",
                "observed",
                "transition_model",
            ],
        )?;
        let observed = TimeInterval::from_value(v.get("observed").expect("checked field"))?;
        let footprint = Support::from_value(v.get("footprint").expect("checked field"))?;
        let effort = Digest32::from_value(v.get("effort").expect("checked field"))?;
        let observation_model =
            Digest32::from_value(v.get("observation_model").expect("checked field"))?;
        let transition_model =
            Option::<Digest32>::from_value(v.get("transition_model").expect("checked field"))?;
        let clearance_expires =
            ForestTime::from_value(v.get("clearance_expires").expect("checked field"))?;
        if clearance_expires <= observed.end() {
            return Err(Error::new(
                0,
                "SurveyLikelihood clearance_expires must be strictly after observed.end",
            ));
        }
        Ok(Self {
            observed,
            footprint,
            effort,
            observation_model,
            transition_model,
            clearance_expires,
        })
    }
}

/// FMT-SURVEYLIK-1 P-8 JSON v1 codec and digest (`BLAKE3 derive_key("FMT-SURVEYLIK-1")`).
pub mod surveylik {
    use super::*;

    pub fn encode(s: &SurveyLikelihood) -> Vec<u8> {
        canonical::to_bytes(s).expect("validated SurveyLikelihood encodes canonically")
    }

    pub fn decode(bytes: &[u8]) -> Result<SurveyLikelihood, Refusal> {
        canonical::from_bytes::<SurveyLikelihood>(bytes)
            .map_err(|_| Refusal::at(REF_218, "surveylik.decode").expect("registered 218"))
    }

    pub fn digest(s: &SurveyLikelihood) -> Digest32 {
        Digest32::derive("FMT-SURVEYLIK-1", &encode(s))
    }
}

/// Default operational clearance expiry (B3D-WP-01a-54 (3), OPEN-CLAIM-1 / OPEN-RISK-2):
/// the first `GrowthCalendar::year_boundary` midnight UTC strictly after `observed.end()`.
pub fn default_expiry(observed: &TimeInterval, cal: &GrowthCalendar) -> Result<ForestTime, Refusal> {
    let (end_date, _) = observed.end().to_civil();
    let this_year_boundary = cal.year_boundary().in_year(end_date.year());
    let this_year_time = ForestTime::from_civil(this_year_boundary, 0)
        .ok_or_else(|| AbsenceError::InvalidExpiry.to_refusal())?;
    if this_year_time > observed.end() {
        return Ok(this_year_time);
    }
    let next_year = end_date
        .year()
        .checked_add(1)
        .ok_or_else(|| AbsenceError::InvalidExpiry.to_refusal())?;
    let next_year_boundary = cal.year_boundary().in_year(next_year);
    ForestTime::from_civil(next_year_boundary, 0)
        .ok_or_else(|| AbsenceError::InvalidExpiry.to_refusal())
}

/// Manski [0, 1] partial-identification occupancy interval for A4 or no-transition occupancy
/// (B3D-WP-01a-74 (1), B3D-WP-01a-54 (2)): `PartialIdentification`, `Closed { 0, 1 }` in
/// dimensionless unit `1` (`MeasUnit(21)`), `level: None`.
pub fn a4_occupancy_interval(meta: IntervalMetadata) -> Result<ClaimInterval, Refusal> {
    ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(0, 0, DIMENSIONLESS_UNIT),
            hi: ExactQty::new(1, 0, DIMENSIONLESS_UNIT),
        },
        IntervalKind::PartialIdentification,
        None,
        meta,
        DIMENSIONLESS_UNIT,
    )
    .map_err(|_| Refusal::at(REF_218, "absence.a4_interval").expect("registered 218"))
}

/// A4 occupancy claim representation (`Representation::Interval` of `a4_occupancy_interval`).
pub fn a4_occupancy_representation(meta: IntervalMetadata) -> Result<Representation, Refusal> {
    Ok(Representation::Interval(a4_occupancy_interval(meta)?))
}

fn ratio_to_outward_exact(r: Ratio, ceil: bool) -> ExactQty {
    if r == Ratio::ZERO {
        return ExactQty::new(0, 0, DIMENSIONLESS_UNIT);
    }
    if r == Ratio::ONE {
        return ExactQty::new(1, 0, DIMENSIONLESS_UNIT);
    }
    const SCALE: u8 = 9;
    const FACTOR: u128 = 1_000_000_000;
    let num = u128::try_from(r.num()).expect("probability in [0, 1]");
    let den = u128::from(r.den());
    let scaled = num * FACTOR;
    let m = if ceil {
        scaled.div_ceil(den)
    } else {
        scaled / den
    };
    ExactQty::new(m as i128, SCALE, DIMENSIONLESS_UNIT)
}

/// Build the `ClaimInterval` for present occupancy given survey-time posterior `p`
/// and optional `OccupancyTransition`. With `None`, returns `PartialIdentification`
/// `Closed { 0, 1 }` in unit `1` (`MeasUnit(21)`) with `level: None` (B3D-WP-01a-54 (2)).
pub fn present_occupancy_interval(
    p: Ratio,
    transition: Option<&OccupancyTransition>,
    meta: IntervalMetadata,
) -> Result<ClaimInterval, Refusal> {
    let bounds = present_occupancy(p, transition).map_err(|e| e.to_refusal())?;
    let lo = ratio_to_outward_exact(*bounds.lo(), false);
    let hi = ratio_to_outward_exact(*bounds.hi(), true);
    ClaimInterval::new(
        IntervalEnds::Closed { lo, hi },
        IntervalKind::PartialIdentification,
        None,
        meta,
        DIMENSIONLESS_UNIT,
    )
    .map_err(|_| Refusal::at(REF_218, "absence.present_occupancy_interval").expect("registered 218"))
}

type AtomCounts = (BTreeMap<(CellId, u16), u32>, u64);

fn collect_atoms(
    atoms: &dyn SupportAtoms,
    support: &Support,
) -> Result<AtomCounts, Refusal> {
    let Some(landbase) = support.landbase else {
        return Err(AbsenceError::UnsupportedExtent.to_refusal());
    };
    let Known::Is(rows) = atoms.atoms(landbase, &support.space, &support.time) else {
        return Err(AbsenceError::UnknownCoverage.to_refusal());
    };
    let mut map = BTreeMap::new();
    let mut total = 0_u64;
    for (cell, idx, area) in rows {
        if map.insert((cell, idx), area).is_some() {
            return Err(AbsenceError::InvalidCoverage.to_refusal());
        }
        total = total
            .checked_add(u64::from(area))
            .ok_or_else(|| AbsenceError::ArithmeticOverflow.to_refusal())?;
    }
    Ok((map, total))
}

/// Split a partial-unit negative survey by exact integer cm² atoms (B3 §21.5):
/// returns the surveyed partition classified by `facts` (e.g. `A2`) and the
/// unsurveyed remainder classified `A0`, each with its exact integer cm² area.
pub fn classify_partial_unit(
    facts: &EffortFacts,
    surveyed: &Support,
    unit: &Support,
    remainder: &Support,
    atoms: &dyn SupportAtoms,
) -> Result<Vec<(Support, AbsenceClass, u64)>, Refusal> {
    if unit.landbase.is_none()
        || surveyed.landbase != unit.landbase
        || remainder.landbase != unit.landbase
    {
        return Err(AbsenceError::UnsupportedExtent.to_refusal());
    }
    let (unit_map, unit_area) = collect_atoms(atoms, unit)?;
    let (surv_map, surv_area) = collect_atoms(atoms, surveyed)?;
    let (rem_map, rem_area) = collect_atoms(atoms, remainder)?;
    if unit_area == 0 {
        return Err(AbsenceError::InvalidCoverage.to_refusal());
    }
    // Verify surveyed and remainder are disjoint and partition unit exactly.
    for (key, area) in &surv_map {
        if rem_map.contains_key(key) || unit_map.get(key) != Some(area) {
            return Err(AbsenceError::InvalidCoverage.to_refusal());
        }
    }
    for (key, area) in &rem_map {
        if unit_map.get(key) != Some(area) {
            return Err(AbsenceError::InvalidCoverage.to_refusal());
        }
    }
    if surv_map.len() + rem_map.len() != unit_map.len()
        || surv_area.checked_add(rem_area) != Some(unit_area)
    {
        return Err(AbsenceError::InvalidCoverage.to_refusal());
    }
    let surveyed_class = classify(facts).map_err(|e| e.to_refusal())?;
    let mut out = Vec::new();
    if surv_area > 0 {
        out.push((surveyed.clone(), surveyed_class, surv_area));
    }
    if rem_area > 0 {
        out.push((remainder.clone(), AbsenceClass::A0, rem_area));
    }
    Ok(out)
}

/// Full G-ABS (FFOREST-REF-122) clearance check binding `SurveyLikelihood`,
/// `ObservationModel`, `ClearancePolicy`, target `unit`, decision time `at`,
/// season match, observation kind, and exact `SupportAtoms` integer cm² coverage.
#[allow(clippy::too_many_arguments)]
pub fn clearance_survey(
    s: &SurveyLikelihood,
    m: &ObservationModel,
    c: &ClearancePolicy,
    unit: &Support,
    at: ForestTime,
    in_season: bool,
    observation: SurveyObservation,
    atoms: &dyn SupportAtoms,
) -> Result<ClearanceOk, Refusal> {
    m.check().map_err(|e| e.to_refusal())?;
    c.check().map_err(|e| e.to_refusal())?;
    let expected_digest = m
        .digest()
        .map_err(|_| AbsenceError::ModelDigestMismatch.to_refusal())?;
    if s.observation_model() != expected_digest {
        return Err(AbsenceError::ModelDigestMismatch.to_refusal());
    }
    if !in_season || s.footprint().landbase != unit.landbase {
        return Err(AbsenceError::UnsupportedExtent.to_refusal());
    }
    let (unit_map, unit_area) = collect_atoms(atoms, unit)?;
    let (surv_map, _) = collect_atoms(atoms, s.footprint())?;
    if unit_area == 0 {
        return Err(AbsenceError::InvalidCoverage.to_refusal());
    }
    let mut overlap_cm2 = 0_u64;
    for (key, unit_atom_area) in &unit_map {
        if let Some(surv_atom_area) = surv_map.get(key) {
            if surv_atom_area != unit_atom_area {
                return Err(AbsenceError::InvalidCoverage.to_refusal());
            }
            overlap_cm2 = overlap_cm2
                .checked_add(u64::from(*unit_atom_area))
                .ok_or_else(|| AbsenceError::ArithmeticOverflow.to_refusal())?;
        }
    }
    if overlap_cm2 == 0 {
        return Err(AbsenceError::UnsupportedExtent.to_refusal());
    }
    let coverage = Coverage::new(overlap_cm2, unit_area).map_err(|e| e.to_refusal())?;
    let facts = ClearanceFacts {
        observed: s.observed(),
        clearance_expires: s.clearance_expires(),
        extent_and_season_match: in_season && overlap_cm2 > 0,
        observation,
        coverage,
    };
    clearance(&facts, m, c, at).map_err(|e| e.to_refusal())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Coverage {
    surveyed_cm2: u64,
    unit_cm2: u64,
}
impl Coverage {
    pub fn new(surveyed_cm2: u64, unit_cm2: u64) -> Result<Self, AbsenceError> {
        if unit_cm2 == 0 || surveyed_cm2 > unit_cm2 {
            Err(AbsenceError::InvalidCoverage)
        } else {
            Ok(Self {
                surveyed_cm2,
                unit_cm2,
            })
        }
    }
    pub fn fraction(self) -> Result<Ratio, AbsenceError> {
        let g = gcd(self.surveyed_cm2.into(), self.unit_cm2.into());
        Ratio::from_parts(
            i64::try_from(u128::from(self.surveyed_cm2) / g)
                .map_err(|_| AbsenceError::ArithmeticOverflow)?,
            (u128::from(self.unit_cm2) / g) as u64,
        )
        .map_err(|_| AbsenceError::ArithmeticOverflow)
    }
}

/// Projection of the future SupportAtoms/SurveyLikelihood checks. The caller
/// computes coverage from matching grid/landbase atoms and a calendar-bound
/// expiry. It must not infer coverage from a count of observations.
#[derive(Clone, Debug)]
pub struct ClearanceFacts {
    pub observed: TimeInterval,
    pub clearance_expires: ForestTime,
    pub extent_and_season_match: bool,
    pub observation: SurveyObservation,
    pub coverage: Coverage,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClearanceOk {
    at: ForestTime,
    expires: ForestTime,
    coverage: Ratio,
    q: Ratio,
}
impl ClearanceOk {
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn expires(&self) -> ForestTime {
        self.expires
    }
    pub fn coverage(&self) -> Ratio {
        self.coverage
    }
    pub fn sensitivity(&self) -> Ratio {
        self.q
    }
}

pub fn clearance(
    facts: &ClearanceFacts,
    m: &ObservationModel,
    c: &ClearancePolicy,
    at: ForestTime,
) -> Result<ClearanceOk, AbsenceError> {
    m.check()?;
    c.check()?;
    if !facts.extent_and_season_match {
        return Err(AbsenceError::UnsupportedExtent);
    }
    if facts.observation != SurveyObservation::NoDetection {
        return Err(AbsenceError::PositiveDetection);
    }
    if m.q == Ratio::ONE && m.f == Ratio::ONE {
        return Err(AbsenceError::ImpossibleObservation);
    }
    // Until the spatial/admitted joint-law lane is available, a correlated
    // survey cannot obtain clearance by going through a single-visit shortcut.
    if let Some(group) = m.correlated_group {
        return Err(AbsenceError::JointLawMissing { group });
    }
    if facts.clearance_expires <= facts.observed.end() {
        return Err(AbsenceError::InvalidExpiry);
    }
    if at < facts.observed.end() {
        return Err(AbsenceError::SurveyNotComplete);
    }
    if at >= facts.clearance_expires {
        return Err(AbsenceError::Expired);
    }
    if m.q == Ratio::ZERO || m.q < c.q_min {
        return Err(AbsenceError::InsufficientSensitivity);
    }
    let coverage = facts.coverage.fraction()?;
    if coverage == Ratio::ZERO || coverage < c.min_coverage {
        return Err(AbsenceError::InsufficientCoverage);
    }
    Ok(ClearanceOk {
        at,
        expires: facts.clearance_expires,
        coverage,
        q: m.q,
    })
}

#[cfg(test)]
mod props;
#[cfg(test)]
mod tests;
