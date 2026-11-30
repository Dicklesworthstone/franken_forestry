//! Exact, explicit validity domains for empirical cards and model regimes.
//!
//! Every declared axis is mandatory. An omitted axis is not zero and cannot
//! establish applicability; an empty box is the unconstrained domain (cards
//! separately require at least one axis). Bounds never convert units.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::{ExactQty, MeasurandId};
use crate::canonical::{Canonical, Error, Value, obj, require_fields, variant};
use crate::ids::{CodeClassId, CodeId};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum AxisKey {
    Measurand(MeasurandId),
    Code(CodeClassId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AxisBound {
    Range { lo: ExactQty, hi: ExactQty },
    Codes(BTreeSet<CodeId>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AxisValue {
    Quantity(ExactQty),
    Code(CodeId),
}

pub type BoxPoint = BTreeMap<AxisKey, AxisValue>;

/// Bounds are immutable, ordered and unique by axis identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidityBox {
    axes: Vec<(AxisKey, AxisBound)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BoxError {
    DuplicateAxis { axis: AxisKey },
    InvalidAxis { axis: AxisKey },
    KindMismatch { axis: AxisKey },
    UnitMismatch { axis: AxisKey },
    InvertedRange { axis: AxisKey },
    EmptyCodes { axis: AxisKey },
    InvalidCode { axis: AxisKey, code: CodeId },
}

impl fmt::Display for BoxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid validity box: {self:?}")
    }
}
impl std::error::Error for BoxError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AxisFailureKind {
    Missing,
    Outside,
}

/// A pure domain result. The consuming claim/card boundary turns it into
/// FFOREST-REF-210 and a domain locator; this type grants no evidence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AxisFailure {
    pub axis: AxisKey,
    pub kind: AxisFailureKind,
}

impl ValidityBox {
    pub fn new(mut axes: Vec<(AxisKey, AxisBound)>) -> Result<Self, BoxError> {
        axes.sort_by(|a, b| a.0.cmp(&b.0));
        if let Some(rows) = axes.windows(2).find(|rows| rows[0].0 == rows[1].0) {
            return Err(BoxError::DuplicateAxis {
                axis: rows[0].0.clone(),
            });
        }
        for (axis, bound) in &axes {
            AxisKey::from_value(&axis.to_value())
                .map_err(|_| BoxError::InvalidAxis { axis: axis.clone() })?;
            match (axis, bound) {
                (AxisKey::Measurand(_), AxisBound::Range { lo, hi }) => {
                    let ordering = lo
                        .cmp_value(hi)
                        .map_err(|_| BoxError::UnitMismatch { axis: axis.clone() })?;
                    if ordering == Ordering::Greater {
                        return Err(BoxError::InvertedRange { axis: axis.clone() });
                    }
                }
                (AxisKey::Code(_), AxisBound::Codes(codes)) => {
                    if codes.is_empty() {
                        return Err(BoxError::EmptyCodes { axis: axis.clone() });
                    }
                    for code in codes {
                        CodeId::from_value(&code.to_value()).map_err(|_| {
                            BoxError::InvalidCode {
                                axis: axis.clone(),
                                code: code.clone(),
                            }
                        })?;
                    }
                }
                _ => return Err(BoxError::KindMismatch { axis: axis.clone() }),
            }
        }
        Ok(Self { axes })
    }

    pub fn axes(&self) -> &[(AxisKey, AxisBound)] {
        &self.axes
    }

    /// Check all declared axes, in canonical axis order. Extra point axes are
    /// irrelevant. A wrong value kind or unit is outside, never coerced.
    pub fn check(&self, point: &BoxPoint) -> Result<(), AxisFailure> {
        for (axis, bound) in &self.axes {
            let value = point.get(axis).ok_or_else(|| AxisFailure {
                axis: axis.clone(),
                kind: AxisFailureKind::Missing,
            })?;
            let inside = match (bound, value) {
                (AxisBound::Range { lo, hi }, AxisValue::Quantity(value)) => {
                    matches!(lo.cmp_value(value), Ok(Ordering::Less | Ordering::Equal))
                        && matches!(hi.cmp_value(value), Ok(Ordering::Greater | Ordering::Equal))
                }
                (AxisBound::Codes(codes), AxisValue::Code(value)) => codes.contains(value),
                _ => false,
            };
            if !inside {
                return Err(AxisFailure {
                    axis: axis.clone(),
                    kind: AxisFailureKind::Outside,
                });
            }
        }
        Ok(())
    }

    /// Intersect all constraints. `None` is an empty domain, distinct from an
    /// unconstrained box. Disjoint axis sets preserve both sets of constraints.
    /// A shared numeric axis with different unit IDs is an error: applicability
    /// cannot infer a conversion merely from a matching measurand name.
    pub fn intersection(&self, other: &Self) -> Result<Option<Self>, BoxError> {
        let mut result: BTreeMap<AxisKey, AxisBound> = self.axes.iter().cloned().collect();
        for (axis, right) in &other.axes {
            let Some(left) = result.get(axis) else {
                result.insert(axis.clone(), right.clone());
                continue;
            };
            let intersected = match (left, right) {
                (AxisBound::Range { lo: a, hi: b }, AxisBound::Range { lo: c, hi: d }) => {
                    let compare = |x: &ExactQty, y: &ExactQty| {
                        x.cmp_value(y)
                            .map_err(|_| BoxError::UnitMismatch { axis: axis.clone() })
                    };
                    let lo = match compare(a, c)? {
                        Ordering::Less => *c,
                        Ordering::Greater => *a,
                        Ordering::Equal => stable_equal(*a, *c),
                    };
                    let hi = match compare(b, d)? {
                        Ordering::Less => *b,
                        Ordering::Greater => *d,
                        Ordering::Equal => stable_equal(*b, *d),
                    };
                    if compare(&lo, &hi)? == Ordering::Greater {
                        return Ok(None);
                    }
                    AxisBound::Range { lo, hi }
                }
                (AxisBound::Codes(a), AxisBound::Codes(b)) => {
                    let codes: BTreeSet<_> = a.intersection(b).cloned().collect();
                    if codes.is_empty() {
                        return Ok(None);
                    }
                    AxisBound::Codes(codes)
                }
                _ => return Err(BoxError::KindMismatch { axis: axis.clone() }),
            };
            result.insert(axis.clone(), intersected);
        }
        Self::new(result.into_iter().collect()).map(Some)
    }
}

// Numeric equality does not erase a declared scale. Pick an existing endpoint
// deterministically so exchanging operands cannot change intersection bytes.
fn stable_equal(a: ExactQty, b: ExactQty) -> ExactQty {
    if (a.scale, a.mantissa) <= (b.scale, b.mantissa) {
        a
    } else {
        b
    }
}

impl Canonical for AxisKey {
    fn to_value(&self) -> Value {
        match self {
            Self::Measurand(value) => variant("Measurand", value.to_value()),
            Self::Code(value) => variant("Code", value.to_value()),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let fields = value
            .as_object()
            .filter(|v| v.len() == 1)
            .ok_or_else(|| Error::new(0, "AxisKey must be a one-key variant object"))?;
        match fields[0].0.as_str() {
            "Measurand" => MeasurandId::from_value(&fields[0].1).map(Self::Measurand),
            "Code" => CodeClassId::from_value(&fields[0].1).map(Self::Code),
            _ => Err(Error::new(0, "unknown AxisKey variant")),
        }
    }
}

impl Canonical for AxisBound {
    fn to_value(&self) -> Value {
        match self {
            Self::Range { lo, hi } => {
                variant("Range", obj([("lo", lo.to_value()), ("hi", hi.to_value())]))
            }
            Self::Codes(codes) => variant("Codes", codes.to_value()),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let fields = value
            .as_object()
            .filter(|v| v.len() == 1)
            .ok_or_else(|| Error::new(0, "AxisBound must be a one-key variant object"))?;
        match fields[0].0.as_str() {
            "Range" => {
                let fields = &fields[0].1;
                require_fields(fields, &["lo", "hi"])?;
                let lo = ExactQty::from_value(fields.get("lo").expect("validated field set"))?;
                let hi = ExactQty::from_value(fields.get("hi").expect("validated field set"))?;
                if !matches!(lo.cmp_value(&hi), Ok(Ordering::Less | Ordering::Equal)) {
                    return Err(Error::new(
                        0,
                        "AxisBound endpoints must be ordered in one unit",
                    ));
                }
                Ok(Self::Range { lo, hi })
            }
            "Codes" => {
                let codes = BTreeSet::<CodeId>::from_value(&fields[0].1)?;
                if codes.is_empty() {
                    return Err(Error::new(0, "AxisBound codes cannot be empty"));
                }
                Ok(Self::Codes(codes))
            }
            _ => Err(Error::new(0, "unknown AxisBound variant")),
        }
    }
}

impl Canonical for ValidityBox {
    fn to_value(&self) -> Value {
        obj([(
            "axes",
            Value::Array(
                self.axes
                    .iter()
                    .map(|(axis, bound)| Value::Array(vec![axis.to_value(), bound.to_value()]))
                    .collect(),
            ),
        )])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["axes"])?;
        let rows = value
            .get("axes")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "ValidityBox axes must be an array"))?;
        let mut axes = Vec::with_capacity(rows.len());
        for row in rows {
            let pair = row
                .as_array()
                .filter(|row| row.len() == 2)
                .ok_or_else(|| Error::new(0, "ValidityBox axis must be a (key, bound) pair"))?;
            let axis = AxisKey::from_value(&pair[0])?;
            let bound = AxisBound::from_value(&pair[1])?;
            axes.push((axis, bound));
        }
        if axes.windows(2).any(|row| row[0].0 >= row[1].0) {
            return Err(Error::new(
                0,
                "ValidityBox axes must be unique and in canonical order",
            ));
        }
        Self::new(axes).map_err(|e| Error::new(0, e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::{from_bytes, to_bytes};
    use crate::ids::MethodEditionId;
    use crate::units::{MeasUnit, QuantityKind};

    fn numeric() -> AxisKey {
        AxisKey::Measurand(
            MeasurandId::new(
                QuantityKind::Length,
                MethodEditionId("diameter-v1".into()),
                BTreeSet::new(),
            )
            .unwrap(),
        )
    }
    fn category() -> AxisKey {
        AxisKey::Code(CodeClassId("species".into()))
    }
    fn qty(mantissa: i128, scale: u8) -> ExactQty {
        ExactQty::new(mantissa, scale, MeasUnit(5))
    }
    fn codes(values: &[&str]) -> AxisBound {
        AxisBound::Codes(values.iter().map(|value| CodeId((*value).into())).collect())
    }
    fn range(lo: ExactQty, hi: ExactQty) -> ValidityBox {
        ValidityBox::new(vec![(numeric(), AxisBound::Range { lo, hi })]).unwrap()
    }

    #[test]
    fn constructors_sort_axes_and_refuse_every_invalid_shape() {
        let rows = vec![
            (category(), codes(&["pine"])),
            (
                numeric(),
                AxisBound::Range {
                    lo: qty(10, 1),
                    hi: qty(2, 0),
                },
            ),
        ];
        let b = ValidityBox::new(rows).unwrap();
        assert_eq!(b.axes()[0].0, numeric());
        assert_eq!(
            ValidityBox::new(vec![
                (category(), codes(&["pine"])),
                (category(), codes(&["oak"]))
            ]),
            Err(BoxError::DuplicateAxis { axis: category() })
        );
        assert_eq!(
            ValidityBox::new(vec![(
                numeric(),
                AxisBound::Range {
                    lo: qty(2, 0),
                    hi: qty(10, 1)
                }
            )]),
            Err(BoxError::InvertedRange { axis: numeric() })
        );
        assert_eq!(
            ValidityBox::new(vec![(
                numeric(),
                AxisBound::Range {
                    lo: qty(0, 0),
                    hi: ExactQty::new(2, 0, MeasUnit(2))
                }
            )]),
            Err(BoxError::UnitMismatch { axis: numeric() })
        );
        assert_eq!(
            ValidityBox::new(vec![(category(), codes(&[]))]),
            Err(BoxError::EmptyCodes { axis: category() })
        );
        assert_eq!(
            ValidityBox::new(vec![(numeric(), codes(&["pine"]))]),
            Err(BoxError::KindMismatch { axis: numeric() })
        );
        assert_eq!(
            ValidityBox::new(vec![(
                category(),
                AxisBound::Range {
                    lo: qty(0, 0),
                    hi: qty(1, 0)
                }
            )]),
            Err(BoxError::KindMismatch { axis: category() })
        );
        assert!(matches!(
            ValidityBox::new(vec![(category(), codes(&[" pine"]))]),
            Err(BoxError::InvalidCode { .. })
        ));
        assert!(
            ValidityBox::new(vec![])
                .unwrap()
                .check(&BoxPoint::new())
                .is_ok()
        );
    }

    #[test]
    fn all_declared_axes_are_required_and_endpoints_are_inclusive() {
        let b = ValidityBox::new(vec![
            (
                numeric(),
                AxisBound::Range {
                    lo: qty(1, 0),
                    hi: qty(2, 0),
                },
            ),
            (category(), codes(&["pine"])),
        ])
        .unwrap();
        let mut point = BoxPoint::new();
        assert_eq!(
            b.check(&point),
            Err(AxisFailure {
                axis: numeric(),
                kind: AxisFailureKind::Missing
            })
        );
        point.insert(numeric(), AxisValue::Quantity(qty(15, 1)));
        assert_eq!(
            b.check(&point),
            Err(AxisFailure {
                axis: category(),
                kind: AxisFailureKind::Missing
            })
        );
        point.insert(category(), AxisValue::Code(CodeId("pine".into())));
        for value in [qty(1, 0), qty(10, 1), qty(2, 0), qty(200, 2)] {
            point.insert(numeric(), AxisValue::Quantity(value));
            assert!(b.check(&point).is_ok());
        }
        for value in [qty(999, 3), qty(2001, 3), ExactQty::new(1, 0, MeasUnit(2))] {
            point.insert(numeric(), AxisValue::Quantity(value));
            assert_eq!(
                b.check(&point),
                Err(AxisFailure {
                    axis: numeric(),
                    kind: AxisFailureKind::Outside
                })
            );
        }
        point.insert(numeric(), AxisValue::Code(CodeId("pine".into())));
        assert_eq!(b.check(&point).unwrap_err().kind, AxisFailureKind::Outside);
        point.insert(numeric(), AxisValue::Quantity(qty(1, 0)));
        point.insert(category(), AxisValue::Code(CodeId("oak".into())));
        assert_eq!(
            b.check(&point),
            Err(AxisFailure {
                axis: category(),
                kind: AxisFailureKind::Outside
            })
        );
    }

    #[test]
    fn exact_comparison_handles_full_mantissas_and_scales() {
        let b = range(qty(i128::MIN, 0), qty(i128::MAX, u8::MAX));
        for value in [
            qty(i128::MIN, 0),
            qty(0, 0),
            qty(1, u8::MAX),
            qty(i128::MAX, u8::MAX),
        ] {
            assert!(
                b.check(&[(numeric(), AxisValue::Quantity(value))].into())
                    .is_ok()
            );
        }
        assert!(
            b.check(&[(numeric(), AxisValue::Quantity(qty(1, 0)))].into())
                .is_err()
        );
        let negative = range(qty(-20, 1), qty(-1, 0));
        assert!(
            negative
                .check(&[(numeric(), AxisValue::Quantity(qty(-15, 1)))].into())
                .is_ok()
        );
    }

    #[test]
    fn intersections_keep_all_axes_and_distinguish_empty_from_unconstrained() {
        let a = range(qty(1, 0), qty(3, 0));
        let b = range(qty(20, 1), qty(4, 0));
        let expected = range(qty(20, 1), qty(3, 0));
        assert_eq!(a.intersection(&b).unwrap(), Some(expected.clone()));
        assert_eq!(b.intersection(&a).unwrap(), Some(expected));
        assert_eq!(a.intersection(&a).unwrap(), Some(a.clone()));
        assert_eq!(a.intersection(&range(qty(4, 0), qty(5, 0))).unwrap(), None);
        assert_eq!(
            a.intersection(&range(qty(30, 1), qty(5, 0))).unwrap(),
            Some(range(qty(30, 1), qty(3, 0)))
        );
        let categorical = ValidityBox::new(vec![(category(), codes(&["oak", "pine"]))]).unwrap();
        let joined = a.intersection(&categorical).unwrap().unwrap();
        assert_eq!(joined.axes().len(), 2);
        assert_eq!(
            joined
                .intersection(&ValidityBox::new(vec![(category(), codes(&["pine"]))]).unwrap())
                .unwrap()
                .unwrap()
                .axes()[1]
                .1,
            codes(&["pine"])
        );
        assert_eq!(
            categorical
                .intersection(&ValidityBox::new(vec![(category(), codes(&["fir"]))]).unwrap())
                .unwrap(),
            None
        );
        let unconstrained = ValidityBox::new(vec![]).unwrap();
        assert_eq!(
            unconstrained.intersection(&unconstrained).unwrap(),
            Some(unconstrained.clone())
        );
        assert_eq!(unconstrained.intersection(&a).unwrap(), Some(a));
    }

    #[test]
    fn intersection_is_byte_commutative_for_equal_values_with_different_scales() {
        let a = range(qty(1, 0), qty(20, 1));
        let b = range(qty(10, 1), qty(2, 0));
        let left = a.intersection(&b).unwrap().unwrap();
        let right = b.intersection(&a).unwrap().unwrap();
        assert_eq!(to_bytes(&left).unwrap(), to_bytes(&right).unwrap());
        assert_eq!(left, range(qty(1, 0), qty(2, 0)));
        let mismatch = ValidityBox::new(vec![(
            numeric(),
            AxisBound::Range {
                lo: ExactQty::new(1, 0, MeasUnit(2)),
                hi: ExactQty::new(2, 0, MeasUnit(2)),
            },
        )])
        .unwrap();
        assert_eq!(
            a.intersection(&mismatch),
            Err(BoxError::UnitMismatch { axis: numeric() })
        );
    }

    #[test]
    fn validity_canonical_golden_and_malformed_order() {
        let b = ValidityBox::new(vec![(category(), codes(&["oak", "pine"]))]).unwrap();
        let golden = br#"{"axes":[[{"Code":"species"},{"Codes":["oak","pine"]}]]}"#;
        assert_eq!(to_bytes(&b).unwrap(), golden);
        assert_eq!(from_bytes::<ValidityBox>(golden).unwrap(), b);
        let both = b
            .intersection(&range(qty(0, 0), qty(1, 0)))
            .unwrap()
            .unwrap();
        assert_eq!(
            from_bytes::<ValidityBox>(&to_bytes(&both).unwrap()).unwrap(),
            both
        );
        for wire in [
            r#"{"axes":[[{"Code":"species"},{"Codes":[]}]]}"#,
            r#"{"axes":[[{"Code":"species"},{"Codes":["pine","oak"]}]]}"#,
            r#"{"axes":[[{"Code":"z"},{"Codes":["pine"]}],[{"Code":"a"},{"Codes":["pine"]}]]}"#,
            r#"{"axes":[[{"Code":"a"},{"Codes":["pine"]}],[{"Code":"a"},{"Codes":["pine"]}]]}"#,
            r#"{"axes":[],"extra":null}"#,
        ] {
            assert_eq!(
                from_bytes::<ValidityBox>(wire.as_bytes())
                    .unwrap_err()
                    .code(),
                218
            );
        }
    }

    #[test]
    fn intersection_membership_matches_conjunction_on_generated_domains() {
        for lo_a in -3..3 {
            for hi_a in lo_a..3 {
                for lo_b in -3..3 {
                    for hi_b in lo_b..3 {
                        let a = range(qty(lo_a, 0), qty(hi_a, 0));
                        let b = range(qty(lo_b * 10, 1), qty(hi_b * 10, 1));
                        let intersection = a.intersection(&b).unwrap();
                        assert_eq!(intersection, b.intersection(&a).unwrap());
                        for value in -40..40 {
                            let point = [(numeric(), AxisValue::Quantity(qty(value, 1)))].into();
                            assert_eq!(
                                intersection
                                    .as_ref()
                                    .is_some_and(|both| both.check(&point).is_ok()),
                                a.check(&point).is_ok() && b.check(&point).is_ok()
                            );
                        }
                    }
                }
            }
        }
    }
}
