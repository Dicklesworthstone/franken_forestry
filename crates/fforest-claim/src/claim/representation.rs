//! Checked claim representations and categorical membership (§7.4, BD-044).
//!
//! These are the representation DTOs, not a complete FMT-CLAIM body. They do
//! not certify a forecast, admit physical units or compute an assessment.
//! Category decoding requires the same caller-owned class table as construction;
//! there is deliberately no context-free `Canonical` decoder for a category.

use super::interval::{ClaimInterval, IntervalError};
use fforest_core::canonical::{self, Canonical, Error, Value, obj, require_fields, variant};
use fforest_core::ids::{CodeClassId, CodeId, Digest32, ProjectionPolicyId, RealizationSpaceId};
use fforest_core::refusal::{REF_110, REF_218, Refusal};
use fforest_core::units::{DistSpec, DistSpecError, ExactQty, MeasUnit};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Structural errors are 218 at a byte boundary and 110 at a verb-argument
/// boundary. Neither error path changes an interval kind or invents a code.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClaimShapeError {
    Canonical(Error),
    Interval(IntervalError),
    DuplicateCodeClass(CodeClassId),
    UnknownCodeClass(CodeClassId),
    CodeOutsideClass {
        class: CodeClassId,
        code: CodeId,
    },
    InvalidDistribution(DistSpecError),
    QuantileProbability {
        at: usize,
    },
    QuantileOrder {
        at: usize,
    },
    NonFiniteQuantile {
        at: usize,
    },
    DecreasingQuantile {
        at: usize,
    },
    WrongUnit {
        expected: MeasUnit,
        actual: MeasUnit,
    },
}

impl From<Error> for ClaimShapeError {
    fn from(value: Error) -> Self {
        Self::Canonical(value)
    }
}
impl From<IntervalError> for ClaimShapeError {
    fn from(value: IntervalError) -> Self {
        Self::Interval(value)
    }
}
impl fmt::Display for ClaimShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Canonical(e) => e.fmt(f),
            Self::Interval(e) => e.fmt(f),
            Self::DuplicateCodeClass(id) => write!(f, "duplicate code class {}", id.0),
            Self::UnknownCodeClass(id) => write!(f, "unknown code class {}", id.0),
            Self::CodeOutsideClass { class, code } => {
                write!(f, "code {} does not belong to class {}", code.0, class.0)
            }
            Self::InvalidDistribution(e) => e.fmt(f),
            Self::QuantileProbability { at } => {
                write!(
                    f,
                    "quantile {at} probability must be finite and strictly inside (0,1)"
                )
            }
            Self::QuantileOrder { at } => {
                write!(f, "quantile {at} probability must be strictly ascending")
            }
            Self::NonFiniteQuantile { at } => write!(f, "quantile {at} value must be finite"),
            Self::DecreasingQuantile { at } => {
                write!(f, "quantile {at} value must be non-decreasing")
            }
            Self::WrongUnit { expected, actual } => write!(
                f,
                "representation unit {} differs from claim unit {}",
                actual.0, expected.0
            ),
        }
    }
}
impl std::error::Error for ClaimShapeError {}

impl ClaimShapeError {
    pub fn data_refusal(&self) -> Refusal {
        Refusal::at(REF_218, "claim.representation").expect("fixed canonical-data refusal")
    }
    pub fn usage_refusal(&self) -> Refusal {
        Refusal::at(REF_110, "claim.representation").expect("fixed argument-shape refusal")
    }
}

/// Caller-supplied categorical vocabulary. The plan defines no global code
/// registry; the caller must select the table appropriate to the input.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CodeClassTable {
    classes: BTreeMap<CodeClassId, BTreeSet<CodeId>>,
}

impl CodeClassTable {
    pub fn new(rows: Vec<(CodeClassId, BTreeSet<CodeId>)>) -> Result<Self, ClaimShapeError> {
        let mut classes = BTreeMap::new();
        for (class, codes) in rows {
            canonical::to_bytes(&class)?;
            canonical::to_bytes(&codes)?;
            if classes.contains_key(&class) {
                return Err(ClaimShapeError::DuplicateCodeClass(class));
            }
            classes.insert(class, codes);
        }
        Ok(Self { classes })
    }

    pub fn codes(&self, class: &CodeClassId) -> Option<&BTreeSet<CodeId>> {
        self.classes.get(class)
    }

    pub fn contains(&self, class: &CodeClassId, code: &CodeId) -> bool {
        self.codes(class).is_some_and(|codes| codes.contains(code))
    }
}

/// A category preserves its class and code; it has no numeric or probability
/// accessor and no numeric conversion (INV-CLAIM-3).
///
/// ```compile_fail
/// use fforest_claim::claim::representation::CodeClass;
/// fn number(code: CodeClass) -> f64 { code.into() }
/// ```
/// ```compile_fail
/// use fforest_claim::claim::representation::CodeClass;
/// fn probability(code: CodeClass) -> f64 { code.probability() }
/// ```
/// ```compile_fail
/// use fforest_claim::claim::representation::CodeClass;
/// fn number(code: CodeClass) -> f64 { code.as_f64() }
/// ```
/// ```compile_fail
/// use fforest_claim::claim::representation::CodeClass;
/// use fforest_core::units::Ratio;
/// fn ratio(code: CodeClass) -> Ratio { Ratio::from(code) }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodeClass {
    class: CodeClassId,
    code: CodeId,
}

impl CodeClass {
    pub fn new(
        class: CodeClassId,
        code: CodeId,
        table: &CodeClassTable,
    ) -> Result<Self, ClaimShapeError> {
        canonical::to_bytes(&class)?;
        canonical::to_bytes(&code)?;
        let codes = table
            .codes(&class)
            .ok_or_else(|| ClaimShapeError::UnknownCodeClass(class.clone()))?;
        if !codes.contains(&code) {
            return Err(ClaimShapeError::CodeOutsideClass { class, code });
        }
        Ok(Self { class, code })
    }

    pub fn class(&self) -> &CodeClassId {
        &self.class
    }
    pub fn code(&self) -> &CodeId {
        &self.code
    }

    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::encode(&self.to_value()).expect("checked immutable category")
    }

    pub fn from_p8(bytes: &[u8], table: &CodeClassTable) -> Result<Self, Refusal> {
        let decode = || -> Result<Self, ClaimShapeError> {
            let value = Self::from_value(&canonical::decode(bytes)?, table)?;
            if value.p8_bytes() != bytes {
                return Err(Error::new(0, "non-canonical category representation").into());
            }
            Ok(value)
        };
        decode().map_err(|e| e.data_refusal())
    }

    fn to_value(&self) -> Value {
        obj([
            ("class", self.class.to_value()),
            ("code", self.code.to_value()),
        ])
    }

    fn from_value(value: &Value, table: &CodeClassTable) -> Result<Self, ClaimShapeError> {
        require_fields(value, &["class", "code"])?;
        Self::new(
            CodeClassId::from_value(value.get("class").expect("checked field"))?,
            CodeId::from_value(value.get("code").expect("checked field"))?,
            table,
        )
    }
}

/// The seven representation forms of §7.4. Shape validation does not turn a
/// statistical summary into a calibrated law or read an ensemble artifact.
///
/// A `Representation::Category` cannot be converted into a probability or
/// numeric value (INV-CLAIM-3):
///
/// ```compile_fail
/// use fforest_claim::claim::representation::{CodeClass, Representation};
/// fn as_prob(r: Representation) -> f64 {
///     match r {
///         Representation::Category(cc) => {
///             let p: f64 = cc.into();
///             p
///         }
///         _ => 0.0,
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Representation {
    Closed(DistSpec),
    Ensemble {
        space: RealizationSpaceId,
        artifact: Digest32,
    },
    Quantiles(Vec<(f64, f64)>),
    Interval(ClaimInterval),
    Category(CodeClass),
    Projected {
        value: ExactQty,
        policy: ProjectionPolicyId,
    },
    Refused(Refusal),
}

impl Representation {
    /// Recheck public enum payloads before use or persistence. Quantile
    /// cardinality or sufficiency for a forecast remains its admission rule;
    /// this DTO applies the plan's probability, finiteness and ordering rules.
    pub fn check(&self) -> Result<(), ClaimShapeError> {
        match self {
            Self::Closed(spec) => {
                spec.check().map_err(ClaimShapeError::InvalidDistribution)?;
                canonical::to_bytes(spec)?;
            }
            Self::Quantiles(points) => {
                for (at, &(p, x)) in points.iter().enumerate() {
                    if !p.is_finite() || !(0.0 < p && p < 1.0) {
                        return Err(ClaimShapeError::QuantileProbability { at });
                    }
                    if !x.is_finite() {
                        return Err(ClaimShapeError::NonFiniteQuantile { at });
                    }
                    if at > 0 {
                        if p <= points[at - 1].0 {
                            return Err(ClaimShapeError::QuantileOrder { at });
                        }
                        if x < points[at - 1].1 {
                            return Err(ClaimShapeError::DecreasingQuantile { at });
                        }
                    }
                }
            }
            Self::Interval(interval) => {
                canonical::to_bytes(interval)?;
            }
            Self::Projected { value, .. } => {
                canonical::to_bytes(value)?;
            }
            Self::Refused(refusal) => {
                canonical::to_bytes(refusal)?;
            }
            Self::Ensemble { .. } | Self::Category(_) => (),
        }
        Ok(())
    }

    /// Match every explicit quantity unit to the surrounding claim unit.
    /// Floating distribution parameters and quantile values receive their
    /// unit from that surrounding context; this performs no unit conversion.
    pub fn check_unit(&self, expected: MeasUnit) -> Result<(), ClaimShapeError> {
        self.check()?;
        let unit = match self {
            Self::Closed(DistSpec::Dirac { at, .. }) => Some(at.unit),
            Self::Interval(interval) => Some(interval.unit()),
            Self::Projected { value, .. } => Some(value.unit),
            _ => None,
        };
        if let Some(actual) = unit.filter(|u| *u != expected) {
            return Err(ClaimShapeError::WrongUnit { expected, actual });
        }
        Ok(())
    }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, ClaimShapeError> {
        self.check()?;
        Ok(canonical::encode(&self.to_value())?)
    }

    /// Checked P-8 canonical [`Value`] representation for embedding inside
    /// higher-layer P-8 formats such as `FMT-FCST-2` (BD-277).
    pub fn to_canonical_value(&self) -> Result<Value, ClaimShapeError> {
        self.check()?;
        Ok(self.to_value())
    }

    /// Decode a [`Representation`] from a parsed P-8 [`Value`], verifying
    /// `Category` membership against `table`.
    pub fn from_canonical_value(
        value: &Value,
        table: &CodeClassTable,
    ) -> Result<Self, ClaimShapeError> {
        Self::from_value(value, table)
    }

    /// Decode structural data, checking Category membership against the
    /// supplied table. Call `check_unit` when attaching it to a claim.
    /// This P-8 view is not the FMT-CLAIM-1/2 binary body codec.
    pub fn from_p8(bytes: &[u8], table: &CodeClassTable) -> Result<Self, Refusal> {
        let decode = || -> Result<Self, ClaimShapeError> {
            let value = Self::from_value(&canonical::decode(bytes)?, table)?;
            if value.p8_bytes()? != bytes {
                return Err(Error::new(0, "non-canonical representation DTO").into());
            }
            Ok(value)
        };
        decode().map_err(|e| e.data_refusal())
    }

    fn to_value(&self) -> Value {
        match self {
            Self::Closed(spec) => variant("Closed", spec.to_value()),
            Self::Ensemble { space, artifact } => variant(
                "Ensemble",
                obj([
                    ("space", space.to_value()),
                    ("artifact", artifact.to_value()),
                ]),
            ),
            Self::Quantiles(points) => variant(
                "Quantiles",
                Value::Array(
                    points
                        .iter()
                        .map(|(probability, value)| {
                            Value::Array(vec![probability.to_value(), value.to_value()])
                        })
                        .collect(),
                ),
            ),
            Self::Interval(interval) => variant("Interval", interval.to_value()),
            Self::Category(code) => variant("Category", code.to_value()),
            Self::Projected { value, policy } => variant(
                "Projected",
                obj([("value", value.to_value()), ("policy", policy.to_value())]),
            ),
            Self::Refused(refusal) => variant("Refused", refusal.to_value()),
        }
    }

    fn from_value(value: &Value, table: &CodeClassTable) -> Result<Self, ClaimShapeError> {
        let fields = value
            .as_object()
            .filter(|v| v.len() == 1)
            .ok_or_else(|| Error::new(0, "Representation needs one variant"))?;
        let (tag, p) = &fields[0];
        let result = match tag.as_str() {
            "Closed" => Self::Closed(DistSpec::from_value(p)?),
            "Ensemble" => {
                require_fields(p, &["space", "artifact"])?;
                Self::Ensemble {
                    space: RealizationSpaceId::from_value(p.get("space").expect("checked field"))?,
                    artifact: Digest32::from_value(p.get("artifact").expect("checked field"))?,
                }
            }
            "Quantiles" => {
                let rows = p
                    .as_array()
                    .ok_or_else(|| Error::new(0, "quantiles must be an array"))?;
                let points = rows
                    .iter()
                    .map(|row| {
                        let pair =
                            row.as_array()
                                .filter(|pair| pair.len() == 2)
                                .ok_or_else(|| {
                                    Error::new(0, "quantile must be a probability/value pair")
                                })?;
                        Ok((f64::from_value(&pair[0])?, f64::from_value(&pair[1])?))
                    })
                    .collect::<Result<Vec<_>, Error>>()?;
                Self::Quantiles(points)
            }
            "Interval" => Self::Interval(ClaimInterval::from_value(p)?),
            "Category" => Self::Category(CodeClass::from_value(p, table)?),
            "Projected" => {
                require_fields(p, &["value", "policy"])?;
                Self::Projected {
                    value: ExactQty::from_value(p.get("value").expect("checked field"))?,
                    policy: ProjectionPolicyId::from_value(
                        p.get("policy").expect("checked field"),
                    )?,
                }
            }
            "Refused" => Self::Refused(Refusal::from_value(p)?),
            _ => return Err(Error::new(0, "unknown Representation variant").into()),
        };
        result.check()?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests;
