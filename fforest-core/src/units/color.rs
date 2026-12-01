//! Data-only colour projections from §8.4. A decoded colour is not a checked
//! assessment, calibration certificate, or permission to render a claim.

use super::{DistSpec, ExactQty, Interval, ValidityBox};
use crate::canonical::{Canonical, Error, Value, obj, require_fields, variant};
use crate::ids::{Digest32, EstimatorId};

/// The three separate guarantees described by NL-1. There is deliberately no
/// `Ord`: a higher rank alone says nothing about scope or applicability.
#[derive(Clone, Debug, PartialEq)]
pub enum Color {
    Verified {
        enclosure: Interval<ExactQty>,
    },
    Validated {
        regime: ValidityBox,
        dataset: Digest32,
    },
    Estimated {
        estimator: EstimatorId,
        /// `None` means unbounded, not zero uncertainty.
        dispersion: Option<DistSpec>,
    },
}

impl Color {
    /// Check DTO shape, including publicly constructible estimator IDs and
    /// distribution parameters. This does not authenticate the named evidence.
    pub fn check(&self) -> Result<(), Error> {
        if let Self::Estimated {
            estimator,
            dispersion,
        } = self
        {
            EstimatorId::new(estimator.as_str())
                .map_err(|_| Error::new(0, "invalid colour estimator identity"))?;
            if let Some(distribution) = dispersion {
                distribution
                    .check()
                    .map_err(|e| Error::new(0, format!("invalid colour dispersion: {e}")))?;
            }
        }
        Ok(())
    }

    /// NL-1 rank for checking that composition never improves a guarantee.
    pub const fn rank(&self) -> u8 {
        match self {
            Self::Verified { .. } => 3,
            Self::Validated { .. } => 2,
            Self::Estimated { .. } => 1,
        }
    }
}

impl Canonical for Color {
    fn to_value(&self) -> Value {
        match self {
            Self::Verified { enclosure } => {
                variant("Verified", obj([("enclosure", enclosure.to_value())]))
            }
            Self::Validated { regime, dataset } => variant(
                "Validated",
                obj([
                    ("regime", regime.to_value()),
                    ("dataset", dataset.to_value()),
                ]),
            ),
            Self::Estimated {
                estimator,
                dispersion,
            } => variant(
                "Estimated",
                obj([
                    ("estimator", estimator.to_value()),
                    ("dispersion", dispersion.to_value()),
                ]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let variants = value
            .as_object()
            .filter(|fields| fields.len() == 1)
            .ok_or_else(|| Error::new(0, "Color needs one variant"))?;
        let (name, fields) = &variants[0];
        let read = |key| fields.get(key).expect("checked colour field set");
        let result = match name.as_str() {
            "Verified" => {
                require_fields(fields, &["enclosure"])?;
                Self::Verified {
                    enclosure: Interval::<ExactQty>::from_value(read("enclosure"))?,
                }
            }
            "Validated" => {
                require_fields(fields, &["regime", "dataset"])?;
                Self::Validated {
                    regime: ValidityBox::from_value(read("regime"))?,
                    dataset: Digest32::from_value(read("dataset"))?,
                }
            }
            "Estimated" => {
                require_fields(fields, &["estimator", "dispersion"])?;
                Self::Estimated {
                    estimator: EstimatorId::from_value(read("estimator"))?,
                    dispersion: Option::<DistSpec>::from_value(read("dispersion"))?,
                }
            }
            _ => return Err(Error::new(0, "unknown Color variant")),
        };
        result.check()?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical;
    use crate::units::MeasUnit;

    #[test]
    fn all_colours_round_trip_without_conferring_evidence() {
        let colors = [
            Color::Verified {
                enclosure: Interval::new_exact(
                    ExactQty::new(-10, 1, MeasUnit(1)),
                    ExactQty::new(20, 1, MeasUnit(1)),
                )
                .unwrap(),
            },
            Color::Validated {
                regime: ValidityBox::new(vec![]).unwrap(),
                dataset: Digest32([1; 32]),
            },
            Color::Estimated {
                estimator: EstimatorId::new("model.v1").unwrap(),
                dispersion: Some(DistSpec::Normal { mu: 10.0, sd: 2.0 }),
            },
            Color::Estimated {
                estimator: EstimatorId::new("composed").unwrap(),
                dispersion: None,
            },
        ];
        for value in colors {
            let bytes = canonical::to_bytes(&value).unwrap();
            assert_eq!(canonical::from_bytes::<Color>(&bytes).unwrap(), value);
        }
        assert_eq!(
            canonical::to_bytes(&Color::Estimated {
                estimator: EstimatorId::new("composed").unwrap(),
                dispersion: None,
            })
            .unwrap(),
            br#"{"Estimated":{"dispersion":null,"estimator":"composed"}}"#
        );
    }

    #[test]
    fn decoding_and_encoding_reject_malformed_guarantees() {
        for bytes in [
            br#"{"Estimated":{"estimator":"m"}}"#.as_slice(),
            br#"{"Estimated":{"dispersion":null,"estimator":" "}}"#,
            br#"{"Verified":{"enclosure":{"hi":{"mantissa":0,"scale":0,"unit":1},"lo":{"mantissa":1,"scale":0,"unit":1}}}}"#,
            br#"{"Validated":{"dataset":"00","regime":[]}}"#,
            br#"{"Guaranteed":{}}"#,
        ] {
            assert!(canonical::from_bytes::<Color>(bytes).is_err());
        }
        for value in [
            Color::Estimated {
                estimator: EstimatorId("bad\n".to_owned()),
                dispersion: None,
            },
            Color::Estimated {
                estimator: EstimatorId::new("m").unwrap(),
                dispersion: Some(DistSpec::Normal { mu: 0.0, sd: -1.0 }),
            },
        ] {
            assert!(canonical::to_bytes(&value).is_err());
            assert!(value.check().is_err());
        }
    }
}
