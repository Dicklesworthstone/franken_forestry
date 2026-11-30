//! Exact negative-survey inference and separate clearance (§7.4, BD-047).
//! Geometry, observation-model admission and calendars remain the caller's
//! responsibility. No historical posterior is erased when clearance expires.

use crate::claim::state::AbsenceClass;
use fforest_core::canonical::{self, Canonical, Error, Value, obj, require_fields};
use fforest_core::ids::Digest32;
use fforest_core::refusal::RefusalCode;
use fforest_core::time::{ForestTime, TimeInterval};
use fforest_core::units::{DecayLaw, Interval, Ratio};
use std::{collections::BTreeMap, fmt};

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
}
impl AbsenceError {
    pub const fn code(&self) -> RefusalCode {
        RefusalCode(122)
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
mod tests {
    use super::*;
    fn r(n: i64, d: i64) -> Ratio {
        Ratio::new(n, d).unwrap()
    }
    fn m(q: Ratio) -> ObservationModel {
        ObservationModel::new(q, Ratio::ZERO, None).unwrap()
    }
    #[test]
    fn known_answers_are_exact_not_rounded() {
        assert_eq!(
            posterior_after_negative(r(1, 2), &m(r(2, 5))).unwrap(),
            r(3, 8)
        );
        let past = posterior_after_negative(r(3, 10), &m(r(4, 5))).unwrap();
        assert_eq!(past, r(3, 38));
        assert_eq!(propagate(past, Ratio::ZERO, r(1, 5)).unwrap(), r(5, 19));
        assert_eq!(
            present_occupancy(past, None).unwrap().into_endpoints(),
            (Ratio::ZERO, Ratio::ONE)
        );
    }
    #[test]
    fn repeat_visits_need_the_declared_joint_law() {
        let group = Digest32([1; 32]);
        let mut a = m(r(2, 5));
        a.correlated_group = Some(group);
        let visits = [a.clone(), a];
        assert_eq!(
            posterior_repeats(r(1, 2), &visits, &[]),
            Err(AbsenceError::JointLawMissing { group })
        );
        assert_eq!(
            posterior_repeats(
                r(1, 2),
                &visits,
                &[JointLawRow {
                    group,
                    law: JointLaw::PerfectDependence
                }]
            )
            .unwrap(),
            r(3, 8)
        );
        assert_eq!(
            posterior_repeats(
                r(1, 2),
                &visits,
                &[JointLawRow {
                    group,
                    law: JointLaw::Independent
                }]
            )
            .unwrap(),
            r(9, 34)
        );
        let mut bad = visits.clone();
        bad[1].f = r(1, 10);
        assert!(matches!(
            posterior_repeats(
                r(1, 2),
                &bad,
                &[JointLawRow {
                    group,
                    law: JointLaw::Independent
                }]
            ),
            Err(AbsenceError::InconsistentGroup { .. })
        ));
    }
    #[test]
    fn impossible_observations_and_uninformative_surveys_are_not_zero() {
        assert_eq!(
            posterior_after_negative(Ratio::ONE, &m(Ratio::ONE)),
            Err(AbsenceError::ImpossibleObservation)
        );
        assert_eq!(
            posterior_after_negative(r(1, 2), &m(Ratio::ZERO)),
            Err(AbsenceError::UninformativeSensitivity)
        );
        assert_eq!(
            posterior_after_negative(r(1, 2), &m(Ratio::ONE)).unwrap(),
            Ratio::ZERO
        );
        assert!(ObservationModel::new(r(3, 2), Ratio::ZERO, None).is_err());
    }
    #[test]
    fn exact_odds_cancel_before_bounded_storage() {
        let model = ObservationModel::new(r(1, i64::MAX), r(1, i64::MAX), None).unwrap();
        assert_eq!(posterior_after_negative(r(1, 2), &model).unwrap(), r(1, 2));
        for a in 0..=5 {
            for q in 1..=5 {
                for f in 0..=5 {
                    let pn = a * (5 - q);
                    let an = (5 - a) * (5 - f);
                    let got = posterior_after_negative(
                        r(a, 5),
                        &ObservationModel::new(r(q, 5), r(f, 5), None).unwrap(),
                    );
                    if pn + an == 0 {
                        assert_eq!(got, Err(AbsenceError::ImpossibleObservation));
                    } else {
                        assert_eq!(got.unwrap(), r(pn, pn + an));
                    }
                }
            }
        }
    }
    #[test]
    fn transition_bounds_enclose_every_parameter_corner() {
        let t = OccupancyTransition {
            colonization: Interval::new(r(1, 10), r(2, 5)).unwrap(),
            extinction: Interval::new(r(1, 20), r(1, 4)).unwrap(),
        };
        let bounds = present_occupancy(r(3, 8), Some(&t)).unwrap();
        for e in [*t.extinction.lo(), *t.extinction.hi()] {
            for c in [*t.colonization.lo(), *t.colonization.hi()] {
                assert!(bounds.contains(&propagate(r(3, 8), e, c).unwrap()));
            }
        }
        assert_ne!(t.digest().unwrap(), m(r(3, 8)).digest().unwrap());
        // The final result is simple even though multiplying the intermediate
        // probability denominator by two would overflow Ratio storage.
        assert_eq!(
            propagate(Ratio::from_parts(1, u64::MAX).unwrap(), r(1, 2), r(1, 2)).unwrap(),
            r(1, 2)
        );
    }

    #[test]
    fn clearance_refuses_future_positive_impossible_and_uncovered_surveys() {
        let policy =
            ClearancePolicy::with_default_q_min(Ratio::ZERO, DecayLaw::StepAfterSeasons(1))
                .unwrap();
        let mut facts = ClearanceFacts {
            observed: TimeInterval::new(ForestTime::from_micros(1), ForestTime::from_micros(2))
                .unwrap(),
            clearance_expires: ForestTime::from_micros(10),
            extent_and_season_match: true,
            observation: SurveyObservation::NoDetection,
            coverage: Coverage::new(1, 1).unwrap(),
        };
        assert_eq!(
            clearance(&facts, &m(r(4, 5)), &policy, ForestTime::from_micros(1)),
            Err(AbsenceError::SurveyNotComplete)
        );
        facts.observation = SurveyObservation::SubThresholdDetection;
        assert_eq!(
            clearance(&facts, &m(r(4, 5)), &policy, ForestTime::from_micros(2)),
            Err(AbsenceError::PositiveDetection)
        );
        facts.observation = SurveyObservation::NoDetection;
        let impossible = ObservationModel::new(Ratio::ONE, Ratio::ONE, None).unwrap();
        assert_eq!(
            clearance(&facts, &impossible, &policy, ForestTime::from_micros(2)),
            Err(AbsenceError::ImpossibleObservation)
        );
        facts.coverage = Coverage::new(0, 1).unwrap();
        assert_eq!(
            clearance(&facts, &m(r(4, 5)), &policy, ForestTime::from_micros(2)),
            Err(AbsenceError::InsufficientCoverage)
        );
    }

    #[test]
    fn observation_codec_is_strict_and_binding() {
        let first = m(r(2, 5));
        let bytes = canonical::to_bytes(&first).unwrap();
        assert_eq!(
            canonical::from_bytes::<ObservationModel>(&bytes).unwrap(),
            first
        );
        assert_ne!(first.digest().unwrap(), m(r(3, 5)).digest().unwrap());
        assert!(
            canonical::from_bytes::<ObservationModel>(
                br#"{"correlated_group":null,"f":"0/1","q":"2/4"}"#
            )
            .is_err()
        );
        let invalid = ObservationModel {
            q: r(2, 1),
            f: Ratio::ZERO,
            correlated_group: None,
        };
        assert!(canonical::to_bytes(&invalid).is_err());
    }
    #[test]
    fn low_sensitivity_informs_belief_but_never_clears() {
        let model = m(r(2, 5));
        let past = posterior_after_negative(r(1, 2), &model).unwrap();
        let policy =
            ClearancePolicy::with_default_q_min(Ratio::ONE, DecayLaw::StepAfterSeasons(1)).unwrap();
        let mut facts = ClearanceFacts {
            observed: TimeInterval::new(ForestTime::from_micros(1), ForestTime::from_micros(2))
                .unwrap(),
            clearance_expires: ForestTime::from_micros(10),
            extent_and_season_match: true,
            observation: SurveyObservation::NoDetection,
            coverage: Coverage::new(1, 1).unwrap(),
        };
        assert_eq!(
            clearance(&facts, &model, &policy, ForestTime::from_micros(3)),
            Err(AbsenceError::InsufficientSensitivity)
        );
        assert!(clearance(&facts, &m(r(1, 2)), &policy, ForestTime::from_micros(3)).is_ok());
        assert_eq!(
            clearance(&facts, &m(r(1, 2)), &policy, ForestTime::from_micros(10)),
            Err(AbsenceError::Expired)
        );
        assert_eq!(past, r(3, 8));
        facts.coverage = Coverage::new(9, 10).unwrap();
        assert_eq!(
            clearance(&facts, &m(r(1, 2)), &policy, ForestTime::from_micros(3)),
            Err(AbsenceError::InsufficientCoverage)
        );
    }
    #[test]
    fn classify_missing_effort_and_unknown_sensitivity_conservatively() {
        let mut f = EffortFacts {
            in_extent: false,
            in_season: true,
            effort_recorded: true,
            q_detect: Some(r(4, 5)),
            observation: SurveyObservation::NoDetection,
        };
        assert_eq!(classify(&f).unwrap(), AbsenceClass::A0);
        f.in_extent = true;
        f.q_detect = None;
        assert_eq!(classify(&f).unwrap(), AbsenceClass::A1);
        f.q_detect = Some(r(4, 5));
        assert_eq!(classify(&f).unwrap(), AbsenceClass::A2);
        f.effort_recorded = false;
        assert_eq!(classify(&f).unwrap(), AbsenceClass::A4);
        f.effort_recorded = true;
        f.observation = SurveyObservation::SubThresholdDetection;
        assert_eq!(classify(&f).unwrap(), AbsenceClass::A3);
    }
}
