//! FS-04 / FS-05 fit-contract data types and pure estimation engine (`§14.1`, `§14.4`, `§14.8`,
//! `INV-GROW-18`, `ADR-GROW-06`, `ADR-GROW-07`, `BD-150`, `BD-167`).
//!
//! Strictly I/O-free (`xtask check-caps` rule `fit_no_io`, `B3D-WP-05a-05`): no item here may
//! reference `std::{fs,net,env,io,process}`, expose `std::path::{Path,PathBuf}` in a public
//! signature, or import `fforest-ingest`. Compiled S0 [`fforest_core::data_contract::FiaPairCorpus`]
//! values are supplied in memory by the caller.

pub mod candidate;
pub mod cluster;
pub mod contract;
pub mod design;
pub mod eiv;
mod math;
pub mod mfia;
pub mod mortality;
pub mod population;
pub mod recovery;

pub use design::check_holdout_lineage;

use fforest_core::canonical::{
    Canonical, Error, Value, obj, require_fields, unit_variant, variant,
};
use fforest_core::units::{Interval, QtyValue};

fn read_field<T: Canonical>(value: &Value, key: &str) -> Result<T, Error> {
    let field = value
        .get(key)
        .ok_or_else(|| Error::new(0, format!("missing field `{key}`")))?;
    T::from_value(field)
}

/// How mortality censoring enters a growth fit (§14.4, FS-04).
#[derive(Clone, Debug, PartialEq)]
pub enum MortalityEstimand {
    IndependentCensoring { assumption: String },
    CompetingRiskHarvest,
    SensitivityBand { corr_range: Interval },
}

impl Canonical for MortalityEstimand {
    fn to_value(&self) -> Value {
        match self {
            Self::IndependentCensoring { assumption } => variant(
                "IndependentCensoring",
                obj([("assumption", Value::str(assumption.as_str()))]),
            ),
            Self::CompetingRiskHarvest => unit_variant("CompetingRiskHarvest"),
            Self::SensitivityBand { corr_range } => variant(
                "SensitivityBand",
                obj([("corr_range", corr_range.to_value())]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if let Some("CompetingRiskHarvest") = value.as_str() {
            return Ok(Self::CompetingRiskHarvest);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid MortalityEstimand variant"))?;
        match fields[0].0.as_str() {
            "IndependentCensoring" => {
                require_fields(&fields[0].1, &["assumption"])?;
                Ok(Self::IndependentCensoring {
                    assumption: read_field(&fields[0].1, "assumption")?,
                })
            }
            "CompetingRiskHarvest" => Ok(Self::CompetingRiskHarvest),
            "SensitivityBand" => {
                require_fields(&fields[0].1, &["corr_range"])?;
                let corr_range: Interval = read_field(&fields[0].1, "corr_range")?;
                if !corr_range.lo().is_finite() || !corr_range.hi().is_finite() {
                    return Err(Error::new(0, "corr_range must be finite"));
                }
                Ok(Self::SensitivityBand { corr_range })
            }
            _ => Err(Error::new(0, "unknown MortalityEstimand variant")),
        }
    }
}

/// Target diameter-increment estimand (§14.4, INV-GROW-18).
#[derive(Clone, Debug, PartialEq)]
pub enum GrowthEstimand {
    SurvivorConditional,
    JointCohortSurvival,
    /// `floor` is in inches (a diameter increment; checked by `BD-167`, B3D-WP-05a-03).
    NormalizedTruncated { floor: QtyValue },
}

impl Canonical for GrowthEstimand {
    fn to_value(&self) -> Value {
        match self {
            Self::SurvivorConditional => unit_variant("SurvivorConditional"),
            Self::JointCohortSurvival => unit_variant("JointCohortSurvival"),
            Self::NormalizedTruncated { floor } => {
                variant("NormalizedTruncated", obj([("floor", floor.to_value())]))
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if let Some(s) = value.as_str() {
            return match s {
                "SurvivorConditional" => Ok(Self::SurvivorConditional),
                "JointCohortSurvival" => Ok(Self::JointCohortSurvival),
                _ => Err(Error::new(0, "unknown GrowthEstimand variant")),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid GrowthEstimand variant"))?;
        match fields[0].0.as_str() {
            "SurvivorConditional" => Ok(Self::SurvivorConditional),
            "JointCohortSurvival" => Ok(Self::JointCohortSurvival),
            "NormalizedTruncated" => {
                require_fields(&fields[0].1, &["floor"])?;
                Ok(Self::NormalizedTruncated {
                    floor: read_field(&fields[0].1, "floor")?,
                })
            }
            _ => Err(Error::new(0, "unknown GrowthEstimand variant")),
        }
    }
}

/// Statistical estimator addressing measurement error and nonpositive observed increments
/// (§14.4, FS-04, INV-GROW-18).
#[derive(Clone, Debug, PartialEq)]
pub enum GrowthEstimatorKind {
    /// `meas_sd` and `rounding` are in inches (checked by `BD-167`).
    LatentEndpointEiv {
        meas_sd: QtyValue,
        rounding: QtyValue,
    },
    /// `meas_sd` and `rounding` are in inches (checked by `BD-167`).
    HurdleCensoredEiv {
        meas_sd: QtyValue,
        rounding: QtyValue,
    },
    NormalizedTruncatedLik,
    /// Negative-control foil only; refused outside testpit by `BD-167` (INV-GROW-18).
    PositiveOnlyFoil,
}

impl Canonical for GrowthEstimatorKind {
    fn to_value(&self) -> Value {
        match self {
            Self::LatentEndpointEiv { meas_sd, rounding } => variant(
                "LatentEndpointEiv",
                obj([
                    ("meas_sd", meas_sd.to_value()),
                    ("rounding", rounding.to_value()),
                ]),
            ),
            Self::HurdleCensoredEiv { meas_sd, rounding } => variant(
                "HurdleCensoredEiv",
                obj([
                    ("meas_sd", meas_sd.to_value()),
                    ("rounding", rounding.to_value()),
                ]),
            ),
            Self::NormalizedTruncatedLik => unit_variant("NormalizedTruncatedLik"),
            Self::PositiveOnlyFoil => unit_variant("PositiveOnlyFoil"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if let Some(s) = value.as_str() {
            return match s {
                "NormalizedTruncatedLik" => Ok(Self::NormalizedTruncatedLik),
                "PositiveOnlyFoil" => Ok(Self::PositiveOnlyFoil),
                _ => Err(Error::new(0, "unknown GrowthEstimatorKind variant")),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid GrowthEstimatorKind variant"))?;
        match fields[0].0.as_str() {
            "LatentEndpointEiv" => {
                require_fields(&fields[0].1, &["meas_sd", "rounding"])?;
                Ok(Self::LatentEndpointEiv {
                    meas_sd: read_field(&fields[0].1, "meas_sd")?,
                    rounding: read_field(&fields[0].1, "rounding")?,
                })
            }
            "HurdleCensoredEiv" => {
                require_fields(&fields[0].1, &["meas_sd", "rounding"])?;
                Ok(Self::HurdleCensoredEiv {
                    meas_sd: read_field(&fields[0].1, "meas_sd")?,
                    rounding: read_field(&fields[0].1, "rounding")?,
                })
            }
            "NormalizedTruncatedLik" => Ok(Self::NormalizedTruncatedLik),
            "PositiveOnlyFoil" => Ok(Self::PositiveOnlyFoil),
            _ => Err(Error::new(0, "unknown GrowthEstimatorKind variant")),
        }
    }
}

/// Handling of remeasurement height-protocol changes across a paired observation (FS-05; §14.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HeightChangeRule {
    ExplicitCovariate,
    SeparateStratum,
    ExcludeAndCount,
}

impl HeightChangeRule {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ExplicitCovariate => "ExplicitCovariate",
            Self::SeparateStratum => "SeparateStratum",
            Self::ExcludeAndCount => "ExcludeAndCount",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "ExplicitCovariate" => Some(Self::ExplicitCovariate),
            "SeparateStratum" => Some(Self::SeparateStratum),
            "ExcludeAndCount" => Some(Self::ExcludeAndCount),
            _ => None,
        }
    }
}

impl Canonical for HeightChangeRule {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| Error::new(0, "unknown HeightChangeRule"))
    }
}

/// Declared estimation contract carried by fitted growth cards (§14.4, INV-GROW-18, BD-150).
#[derive(Clone, Debug, PartialEq)]
pub struct GrowthFitContract {
    pub estimand: GrowthEstimand,
    pub mortality_estimand: MortalityEstimand,
    pub estimator: GrowthEstimatorKind,
    pub includes_nonpositive: bool,
    pub height_change_rule: HeightChangeRule,
}

impl Canonical for GrowthFitContract {
    fn to_value(&self) -> Value {
        obj([
            ("estimand", self.estimand.to_value()),
            ("estimator", self.estimator.to_value()),
            ("height_change_rule", self.height_change_rule.to_value()),
            ("includes_nonpositive", self.includes_nonpositive.to_value()),
            ("mortality_estimand", self.mortality_estimand.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "estimand",
                "estimator",
                "height_change_rule",
                "includes_nonpositive",
                "mortality_estimand",
            ],
        )?;
        Ok(Self {
            estimand: read_field(value, "estimand")?,
            mortality_estimand: read_field(value, "mortality_estimand")?,
            estimator: read_field(value, "estimator")?,
            includes_nonpositive: read_field(value, "includes_nonpositive")?,
            height_change_rule: read_field(value, "height_change_rule")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::canonical::{from_bytes, to_bytes};
    use fforest_core::units::BasisSet;

    fn inches(v: f64) -> QtyValue {
        QtyValue {
            v,
            unit: fforest_core::data_contract::FIA_UNIT_INCHES,
            bases: BasisSet::new(),
        }
    }

    #[test]
    fn fit_contract_types_construct() {
        let estimands = [
            GrowthEstimand::SurvivorConditional,
            GrowthEstimand::JointCohortSurvival,
            GrowthEstimand::NormalizedTruncated {
                floor: inches(0.1),
            },
        ];
        let mortalities = [
            MortalityEstimand::IndependentCensoring {
                assumption: "non-informative plot drop".to_owned(),
            },
            MortalityEstimand::CompetingRiskHarvest,
            MortalityEstimand::SensitivityBand {
                corr_range: Interval::new(-0.4, 0.4).unwrap(),
            },
        ];
        let estimators = [
            GrowthEstimatorKind::LatentEndpointEiv {
                meas_sd: inches(0.08),
                rounding: inches(0.1),
            },
            GrowthEstimatorKind::HurdleCensoredEiv {
                meas_sd: inches(0.08),
                rounding: inches(0.1),
            },
            GrowthEstimatorKind::NormalizedTruncatedLik,
            GrowthEstimatorKind::PositiveOnlyFoil,
        ];
        let rules = [
            HeightChangeRule::ExplicitCovariate,
            HeightChangeRule::SeparateStratum,
            HeightChangeRule::ExcludeAndCount,
        ];

        for (i, estimator) in estimators.into_iter().enumerate() {
            let contract = GrowthFitContract {
                estimand: estimands[i % estimands.len()].clone(),
                mortality_estimand: mortalities[i % mortalities.len()].clone(),
                estimator,
                includes_nonpositive: i < 2,
                height_change_rule: rules[i % rules.len()],
            };
            let bytes = to_bytes(&contract).unwrap();
            let decoded: GrowthFitContract = from_bytes(&bytes).unwrap();
            assert_eq!(decoded, contract);
        }
    }
}
