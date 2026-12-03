//! Typed regions preserve target, coverage semantics and one-sidedness
//! (ADR-CLAIM-08). These are interval DTO bytes, not a FMT-CLAIM body.
use fforest_core::canonical::{Canonical, Error, Value, obj, require_fields, variant};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_110, REF_218, Refusal};
use fforest_core::time::TimeInterval;
use fforest_core::units::{ExactQty, MeasUnit, Ratio};
use std::{cmp::Ordering, fmt};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntervalKind {
    Enclosure,
    PartialIdentification,
    Confidence,
    Prediction,
    Credible,
    JointRegion,
}
impl IntervalKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Enclosure => "Enclosure",
            Self::PartialIdentification => "PartialIdentification",
            Self::Confidence => "Confidence",
            Self::Prediction => "Prediction",
            Self::Credible => "Credible",
            Self::JointRegion => "JointRegion",
        }
    }
    fn needs_level(self) -> bool {
        !matches!(self, Self::Enclosure | Self::PartialIdentification)
    }
}
impl Canonical for IntervalKind {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        match v.as_str() {
            Some("Enclosure") => Ok(Self::Enclosure),
            Some("PartialIdentification") => Ok(Self::PartialIdentification),
            Some("Confidence") => Ok(Self::Confidence),
            Some("Prediction") => Ok(Self::Prediction),
            Some("Credible") => Ok(Self::Credible),
            Some("JointRegion") => Ok(Self::JointRegion),
            _ => Err(Error::new(0, "unknown IntervalKind")),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntervalEnds {
    Closed { lo: ExactQty, hi: ExactQty },
    Lower(ExactQty),
    Upper(ExactQty),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntervalScope {
    Marginal,
    Simultaneous { family: Digest32 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntervalMetadata {
    pub target: Digest32,
    pub population: Digest32,
    pub horizon: TimeInterval,
    pub conditioning: Digest32,
    pub method: Digest32,
    pub scope: IntervalScope,
}

/// Typed, purpose-preserving interval region (ADR-CLAIM-08).
///
/// No conversion exists between interval kinds: a Confidence interval cannot be
/// relabelled or coerced into a Prediction interval.
///
/// ```compile_fail
/// use fforest_claim::claim::ClaimInterval;
/// fn coerce(conf_interval: ClaimInterval) -> ClaimInterval {
///     let p: ClaimInterval = conf_interval.into_prediction();
///     p
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimInterval {
    ends: IntervalEnds,
    kind: IntervalKind,
    level: Option<Ratio>,
    metadata: IntervalMetadata,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntervalError {
    WrongUnit,
    Inverted,
    MissingOrInvalidLevel,
    UnexpectedLevel,
    KindMismatch {
        expected: IntervalKind,
        actual: IntervalKind,
    },
}
impl fmt::Display for IntervalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongUnit => f.write_str("region endpoints must use the claim unit"),
            Self::Inverted => f.write_str("region lower endpoint exceeds its upper endpoint"),
            Self::MissingOrInvalidLevel => {
                f.write_str("sampling region requires a level strictly between 0 and 1")
            }
            Self::UnexpectedLevel => {
                f.write_str("enclosures and identified sets carry no probability level")
            }
            Self::KindMismatch { expected, actual } => write!(
                f,
                "{} cannot be used as {}",
                actual.as_str(),
                expected.as_str()
            ),
        }
    }
}
impl std::error::Error for IntervalError {}

impl IntervalError {
    pub fn data_refusal(&self) -> Refusal {
        Refusal::at(REF_218, "claim.interval").expect("fixed canonical-data refusal")
    }
    pub fn usage_refusal(&self) -> Refusal {
        Refusal::at(REF_110, "claim.interval").expect("fixed argument-shape refusal")
    }
}

impl ClaimInterval {
    pub fn new(
        ends: IntervalEnds,
        kind: IntervalKind,
        level: Option<Ratio>,
        metadata: IntervalMetadata,
        unit: MeasUnit,
    ) -> Result<Self, IntervalError> {
        match ends {
            IntervalEnds::Closed { lo, hi } => {
                if lo.unit != unit || hi.unit != unit {
                    return Err(IntervalError::WrongUnit);
                }
                if compare_decimal(lo, hi) == Ordering::Greater {
                    return Err(IntervalError::Inverted);
                }
            }
            IntervalEnds::Lower(v) | IntervalEnds::Upper(v) if v.unit != unit => {
                return Err(IntervalError::WrongUnit);
            }
            _ => (),
        }
        if kind.needs_level() {
            if !level.is_some_and(|r| r > Ratio::ZERO && r < Ratio::ONE) {
                return Err(IntervalError::MissingOrInvalidLevel);
            }
        } else if level.is_some() {
            return Err(IntervalError::UnexpectedLevel);
        }
        Ok(Self {
            ends,
            kind,
            level,
            metadata,
        })
    }
    pub fn ends(&self) -> IntervalEnds {
        self.ends
    }
    pub fn kind(&self) -> IntervalKind {
        self.kind
    }
    pub fn level(&self) -> Option<Ratio> {
        self.level
    }
    pub fn metadata(&self) -> &IntervalMetadata {
        &self.metadata
    }
    pub fn target(&self) -> Digest32 {
        self.metadata.target
    }
    pub fn population(&self) -> Digest32 {
        self.metadata.population
    }
    pub fn horizon(&self) -> TimeInterval {
        self.metadata.horizon
    }
    pub fn conditioning(&self) -> Digest32 {
        self.metadata.conditioning
    }
    pub fn method(&self) -> Digest32 {
        self.metadata.method
    }
    pub fn scope(&self) -> IntervalScope {
        self.metadata.scope
    }
    pub fn unit(&self) -> MeasUnit {
        match self.ends {
            IntervalEnds::Closed { lo, .. } | IntervalEnds::Lower(lo) | IntervalEnds::Upper(lo) => {
                lo.unit
            }
        }
    }
    /// Exact decimal membership test in the interval's unit; one-sided variants
    /// extend to ±∞.
    pub fn contains(&self, value: ExactQty) -> Result<bool, IntervalError> {
        if value.unit != self.unit() {
            return Err(IntervalError::WrongUnit);
        }
        Ok(match self.ends {
            IntervalEnds::Closed { lo, hi } => {
                compare_decimal(lo, value) != Ordering::Greater
                    && compare_decimal(value, hi) != Ordering::Greater
            }
            IntervalEnds::Lower(lo) => compare_decimal(lo, value) != Ordering::Greater,
            IntervalEnds::Upper(hi) => compare_decimal(value, hi) != Ordering::Greater,
        })
    }
    pub fn require(&self, expected: IntervalKind) -> Result<&Self, IntervalError> {
        if self.kind == expected {
            Ok(self)
        } else {
            Err(IntervalError::KindMismatch {
                expected,
                actual: self.kind,
            })
        }
    }
    pub fn require_refusal(&self, expected: IntervalKind) -> Result<&Self, Refusal> {
        self.require(expected).map_err(|e| e.usage_refusal())
    }
}

// Structural ordering of raw same-unit decimal endpoints only, not physical
// arithmetic or unit admission. Lexicographic significands avoid overflow at
// i128 extrema and scale 255, with no conversion through floating point.
pub(crate) fn compare_decimal(a: ExactQty, b: ExactQty) -> Ordering {
    match a.mantissa.signum().cmp(&b.mantissa.signum()) {
        Ordering::Equal => (),
        other => return other,
    }
    if a.mantissa == 0 {
        return Ordering::Equal;
    }
    let left = a.mantissa.unsigned_abs().to_string();
    let right = b.mantissa.unsigned_abs().to_string();
    let magnitude =
        (left.len() as i16 - i16::from(a.scale)).cmp(&(right.len() as i16 - i16::from(b.scale)));
    let magnitude = if magnitude == Ordering::Equal {
        let n = left.len().max(right.len());
        left.bytes()
            .chain(std::iter::repeat(b'0'))
            .take(n)
            .cmp(right.bytes().chain(std::iter::repeat(b'0')).take(n))
    } else {
        magnitude
    };
    if a.mantissa < 0 {
        magnitude.reverse()
    } else {
        magnitude
    }
}

impl Canonical for IntervalEnds {
    fn to_value(&self) -> Value {
        match self {
            Self::Closed { lo, hi } => variant(
                "Closed",
                obj([("lo", lo.to_value()), ("hi", hi.to_value())]),
            ),
            Self::Lower(q) => variant("Lower", q.to_value()),
            Self::Upper(q) => variant("Upper", q.to_value()),
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        let x = v
            .as_object()
            .filter(|v| v.len() == 1)
            .ok_or_else(|| Error::new(0, "IntervalEnds needs one variant"))?;
        match x[0].0.as_str() {
            "Lower" => Ok(Self::Lower(ExactQty::from_value(&x[0].1)?)),
            "Upper" => Ok(Self::Upper(ExactQty::from_value(&x[0].1)?)),
            "Closed" => {
                require_fields(&x[0].1, &["lo", "hi"])?;
                Ok(Self::Closed {
                    lo: ExactQty::from_value(x[0].1.get("lo").expect("checked field"))?,
                    hi: ExactQty::from_value(x[0].1.get("hi").expect("checked field"))?,
                })
            }
            _ => Err(Error::new(0, "unknown IntervalEnds")),
        }
    }
}
impl Canonical for IntervalScope {
    fn to_value(&self) -> Value {
        match self {
            Self::Marginal => Value::str("Marginal"),
            Self::Simultaneous { family } => {
                variant("Simultaneous", obj([("family", family.to_value())]))
            }
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        if v.as_str() == Some("Marginal") {
            return Ok(Self::Marginal);
        }
        require_fields(v, &["Simultaneous"])?;
        let p = v.get("Simultaneous").expect("checked field");
        require_fields(p, &["family"])?;
        Ok(Self::Simultaneous {
            family: Digest32::from_value(p.get("family").expect("checked field"))?,
        })
    }
}
impl Canonical for ClaimInterval {
    fn to_value(&self) -> Value {
        obj([
            ("ends", self.ends.to_value()),
            ("kind", self.kind.to_value()),
            ("level", self.level.to_value()),
            ("target", self.metadata.target.to_value()),
            ("population", self.metadata.population.to_value()),
            ("horizon", self.metadata.horizon.to_value()),
            ("conditioning", self.metadata.conditioning.to_value()),
            ("method", self.metadata.method.to_value()),
            ("scope", self.metadata.scope.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "ends",
                "kind",
                "level",
                "target",
                "population",
                "horizon",
                "conditioning",
                "method",
                "scope",
            ],
        )?;
        let f = |name| v.get(name).expect("checked field");
        let ends = IntervalEnds::from_value(f("ends"))?;
        let unit = match ends {
            IntervalEnds::Closed { lo, .. } | IntervalEnds::Lower(lo) | IntervalEnds::Upper(lo) => {
                lo.unit
            }
        };
        Self::new(
            ends,
            IntervalKind::from_value(f("kind"))?,
            Option::<Ratio>::from_value(f("level"))?,
            IntervalMetadata {
                target: Digest32::from_value(f("target"))?,
                population: Digest32::from_value(f("population"))?,
                horizon: TimeInterval::from_value(f("horizon"))?,
                conditioning: Digest32::from_value(f("conditioning"))?,
                method: Digest32::from_value(f("method"))?,
                scope: IntervalScope::from_value(f("scope"))?,
            },
            unit,
        )
        .map_err(|e| Error::new(0, e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::{canonical, time::ForestTime};
    fn meta() -> IntervalMetadata {
        IntervalMetadata {
            target: Digest32([1; 32]),
            population: Digest32([2; 32]),
            horizon: TimeInterval::new(ForestTime::from_micros(0), ForestTime::from_micros(1))
                .unwrap(),
            conditioning: Digest32([3; 32]),
            method: Digest32([4; 32]),
            scope: IntervalScope::Marginal,
        }
    }
    fn q(n: i128, s: u8) -> ExactQty {
        ExactQty::new(n, s, MeasUnit(1))
    }
    #[test]
    fn interval_semantics_cannot_be_relabelled() {
        let ci = ClaimInterval::new(
            IntervalEnds::Closed {
                lo: q(90, 0),
                hi: q(110, 0),
            },
            IntervalKind::Confidence,
            Some(Ratio::new(19, 20).unwrap()),
            meta(),
            MeasUnit(1),
        )
        .unwrap();
        assert!(ci.require(IntervalKind::Prediction).is_err());
        let bytes = canonical::to_bytes(&ci).unwrap();
        assert_eq!(canonical::from_bytes::<ClaimInterval>(&bytes).unwrap(), ci);
        assert!(
            ClaimInterval::new(
                ci.ends(),
                IntervalKind::PartialIdentification,
                ci.level(),
                meta(),
                MeasUnit(1)
            )
            .is_err()
        );
        assert!(
            ClaimInterval::new(
                ci.ends(),
                IntervalKind::Prediction,
                None,
                meta(),
                MeasUnit(1)
            )
            .is_err()
        );
    }
    #[test]
    fn decimal_order_is_exact_at_extremes_and_different_scales() {
        assert_eq!(compare_decimal(q(10, 1), q(1, 0)), Ordering::Equal);
        assert_eq!(
            compare_decimal(q(i128::MIN, 0), q(i128::MAX, 0)),
            Ordering::Less
        );
        assert_eq!(compare_decimal(q(1, 255), q(1, 254)), Ordering::Less);
        assert_eq!(compare_decimal(q(-1, 255), q(-1, 254)), Ordering::Greater);
        assert_eq!(compare_decimal(q(999, 2), q(1, 0)), Ordering::Greater);
        for a in -30..=30 {
            for b in -30..=30 {
                for s in 0..=3 {
                    assert_eq!(
                        compare_decimal(q(a, s), q(b, 0)),
                        a.cmp(&(b * 10i128.pow(s as u32)))
                    );
                }
            }
        }
    }
    #[test]
    fn one_sided_limits_and_units_are_preserved() {
        let c = ClaimInterval::new(
            IntervalEnds::Lower(q(0, 0)),
            IntervalKind::Enclosure,
            None,
            meta(),
            MeasUnit(1),
        )
        .unwrap();
        assert_eq!(
            canonical::from_bytes::<ClaimInterval>(&canonical::to_bytes(&c).unwrap())
                .unwrap()
                .ends(),
            c.ends()
        );
        assert!(ClaimInterval::new(c.ends(), c.kind(), None, meta(), MeasUnit(2)).is_err());
        assert!(
            ClaimInterval::new(
                IntervalEnds::Closed {
                    lo: q(2, 0),
                    hi: q(1, 0)
                },
                c.kind(),
                None,
                meta(),
                MeasUnit(1)
            )
            .is_err()
        );
    }

    #[test]
    fn closed_requires_ordered_ends() {
        assert!(
            ClaimInterval::new(
                IntervalEnds::Closed {
                    lo: q(10, 0),
                    hi: q(10, 0),
                },
                IntervalKind::Enclosure,
                None,
                meta(),
                MeasUnit(1),
            )
            .is_ok()
        );
        assert_eq!(
            ClaimInterval::new(
                IntervalEnds::Closed {
                    lo: q(11, 0),
                    hi: q(10, 0),
                },
                IntervalKind::Enclosure,
                None,
                meta(),
                MeasUnit(1),
            ),
            Err(IntervalError::Inverted)
        );
    }

    #[test]
    fn ends_must_be_in_claim_unit() {
        let wrong = ExactQty::new(10, 0, MeasUnit(2));
        for ends in [
            IntervalEnds::Closed { lo: wrong, hi: q(20, 0) },
            IntervalEnds::Closed { lo: q(5, 0), hi: wrong },
            IntervalEnds::Lower(wrong),
            IntervalEnds::Upper(wrong),
        ] {
            assert_eq!(
                ClaimInterval::new(ends, IntervalKind::Enclosure, None, meta(), MeasUnit(1)),
                Err(IntervalError::WrongUnit)
            );
        }
    }

    #[test]
    fn one_sided_extend_to_infinity() {
        let lo = ClaimInterval::new(
            IntervalEnds::Lower(q(5, 0)),
            IntervalKind::Enclosure,
            None,
            meta(),
            MeasUnit(1),
        )
        .unwrap();
        assert_eq!(lo.contains(q(1_000_000_000, 0)), Ok(true));
        assert_eq!(lo.contains(q(5, 0)), Ok(true));
        assert_eq!(lo.contains(q(4, 0)), Ok(false));

        let hi = ClaimInterval::new(
            IntervalEnds::Upper(q(5, 0)),
            IntervalKind::Enclosure,
            None,
            meta(),
            MeasUnit(1),
        )
        .unwrap();
        assert_eq!(hi.contains(q(-1_000_000_000, 0)), Ok(true));
        assert_eq!(hi.contains(q(5, 0)), Ok(true));
        assert_eq!(hi.contains(q(6, 0)), Ok(false));
    }

    #[test]
    fn confidence_needs_level_in_open_unit_interval() {
        let ends = IntervalEnds::Closed {
            lo: q(1, 0),
            hi: q(2, 0),
        };
        for bad in [None, Some(Ratio::ZERO), Some(Ratio::ONE)] {
            assert_eq!(
                ClaimInterval::new(ends, IntervalKind::Confidence, bad, meta(), MeasUnit(1)),
                Err(IntervalError::MissingOrInvalidLevel)
            );
        }
        assert!(
            ClaimInterval::new(
                ends,
                IntervalKind::Confidence,
                Some(Ratio::new(4, 5).unwrap()),
                meta(),
                MeasUnit(1),
            )
            .is_ok()
        );
    }

    #[test]
    fn enclosure_rejects_level() {
        let ends = IntervalEnds::Closed {
            lo: q(1180, 0),
            hi: q(1240, 0),
        };
        assert_eq!(
            ClaimInterval::new(
                ends,
                IntervalKind::Enclosure,
                Some(Ratio::new(4, 5).unwrap()),
                meta(),
                MeasUnit(1),
            ),
            Err(IntervalError::UnexpectedLevel)
        );
    }

    #[test]
    fn manski_partial_identification_rejects_level() {
        let ends = IntervalEnds::Closed {
            lo: q(0, 0),
            hi: q(100, 0),
        };
        assert_eq!(
            ClaimInterval::new(
                ends,
                IntervalKind::PartialIdentification,
                Some(Ratio::new(19, 20).unwrap()),
                meta(),
                MeasUnit(1),
            ),
            Err(IntervalError::UnexpectedLevel)
        );
        assert!(
            ClaimInterval::new(
                ends,
                IntervalKind::PartialIdentification,
                None,
                meta(),
                MeasUnit(1),
            )
            .is_ok()
        );
    }

    #[test]
    fn joint_region_needs_level() {
        let ends = IntervalEnds::Closed {
            lo: q(10, 0),
            hi: q(20, 0),
        };
        assert_eq!(
            ClaimInterval::new(ends, IntervalKind::JointRegion, None, meta(), MeasUnit(1)),
            Err(IntervalError::MissingOrInvalidLevel)
        );
        assert_eq!(
            ClaimInterval::new(
                ends,
                IntervalKind::JointRegion,
                Some(Ratio::ONE),
                meta(),
                MeasUnit(1),
            ),
            Err(IntervalError::MissingOrInvalidLevel)
        );
        assert!(
            ClaimInterval::new(
                ends,
                IntervalKind::JointRegion,
                Some(Ratio::new(19, 20).unwrap()),
                meta(),
                MeasUnit(1),
            )
            .is_ok()
        );
    }

    #[test]
    fn shape_error_codes() {
        use crate::claim::representation::ClaimShapeError;
        let err = ClaimInterval::new(
            IntervalEnds::Closed {
                lo: q(20, 0),
                hi: q(10, 0),
            },
            IntervalKind::Enclosure,
            None,
            meta(),
            MeasUnit(1),
        )
        .unwrap_err();
        let shape: ClaimShapeError = err.into();
        let data = shape.data_refusal();
        let usage = shape.usage_refusal();
        assert_eq!(data.code().0, 218);
        assert_eq!(data.exit().0, 8);
        assert_eq!(usage.code().0, 110);
        assert_eq!(usage.exit().0, 2);
    }

    #[test]
    fn quantiles_rules() {
        use crate::claim::representation::Representation;
        assert!(
            Representation::Quantiles(vec![(0.1, 1.0), (0.5, 1.0), (0.9, 3.0)])
                .check()
                .is_ok()
        );
        for bad in [
            vec![(0.5, 1.0), (0.5, 2.0)],
            vec![(0.6, 1.0), (0.5, 2.0)],
            vec![(0.0, 1.0)],
            vec![(1.0, 1.0)],
            vec![(0.1, 3.0), (0.9, 2.0)],
        ] {
            assert!(Representation::Quantiles(bad).check().is_err());
        }
    }

    #[test]
    fn code_class_table_membership() {
        use crate::claim::representation::{CodeClass, CodeClassTable};
        use fforest_core::ids::{CodeClassId, CodeId};
        use std::collections::BTreeSet;

        let cls = CodeClassId::new("site_class").unwrap();
        let ok_code = CodeId::new("I").unwrap();
        let bad_code = CodeId::new("IX").unwrap();
        let other_cls = CodeClassId::new("hazard").unwrap();
        let table =
            CodeClassTable::new(vec![(cls.clone(), BTreeSet::from([ok_code.clone()]))]).unwrap();
        assert!(CodeClass::new(cls.clone(), ok_code.clone(), &table).is_ok());

        let unknown_cls = CodeClass::new(other_cls, ok_code, &table).unwrap_err();
        assert_eq!(unknown_cls.data_refusal().code().0, 218);
        assert_eq!(unknown_cls.usage_refusal().code().0, 110);

        let outside = CodeClass::new(cls, bad_code, &table).unwrap_err();
        assert_eq!(outside.data_refusal().code().0, 218);
        assert_eq!(outside.usage_refusal().code().0, 110);
    }

    #[test]
    fn require_rejects_confidence_as_prediction() {
        let all = [
            (IntervalKind::Enclosure, None),
            (IntervalKind::PartialIdentification, None),
            (IntervalKind::Confidence, Some(Ratio::new(4, 5).unwrap())),
            (IntervalKind::Prediction, Some(Ratio::new(4, 5).unwrap())),
            (IntervalKind::Credible, Some(Ratio::new(4, 5).unwrap())),
            (IntervalKind::JointRegion, Some(Ratio::new(4, 5).unwrap())),
        ];
        for (kind, level) in all {
            let iv = ClaimInterval::new(
                IntervalEnds::Closed {
                    lo: q(1, 0),
                    hi: q(2, 0),
                },
                kind,
                level,
                meta(),
                MeasUnit(1),
            )
            .unwrap();
            for (wanted, _) in all {
                if kind == wanted {
                    assert_eq!(iv.require(wanted), Ok(&iv));
                } else {
                    assert_eq!(
                        iv.require(wanted),
                        Err(IntervalError::KindMismatch {
                            expected: wanted,
                            actual: kind,
                        })
                    );
                }
            }
        }
    }
}
