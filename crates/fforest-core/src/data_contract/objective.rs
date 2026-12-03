//! §20.8 S0 objective and risk DTOs, including `RiskPreference` (BD-700;
//! B3D-WP-01b-23, B3D-WP-07a-84).
//!
//! Pure wire DTOs with strict P-8 codecs and objective compatibility checks
//! (105 `BasisMismatch` for mismatched amount or denominator variants, 117
//! `DiscountBasisMismatch` for any other `ObjectiveUnit` difference).

use crate::{
    canonical::{self, Canonical, Error, Value, obj, require_fields, unit_variant, variant},
    ids::{Digest32, WeightsDigest},
    money::{Money, MoneyBasis},
    refusal::{REF_105, REF_115, REF_116, REF_117, Refusal},
    time::ForestTime,
    units::{ExactQty, Interval, Ratio},
};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MandateKind {
    Reit,
    Timo,
    Family,
    Crown,
    Asset,
}

impl MandateKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reit => "Reit",
            Self::Timo => "Timo",
            Self::Family => "Family",
            Self::Crown => "Crown",
            Self::Asset => "Asset",
        }
    }
}

impl Canonical for MandateKind {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        match v.as_str() {
            Some("Reit") => Ok(Self::Reit),
            Some("Timo") => Ok(Self::Timo),
            Some("Family") => Ok(Self::Family),
            Some("Crown") => Ok(Self::Crown),
            Some("Asset") => Ok(Self::Asset),
            _ => Err(Error::new(0, "unknown MandateKind")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectiveDenominator {
    AggregateEquity,
    InitialCohortShare {
        ref_shares: ExactQty,
        split_factor: Ratio,
    },
    PerAcre {
        acres: ExactQty,
    },
    ReturnRatio,
}

impl ObjectiveDenominator {
    fn kind_tag(&self) -> &'static str {
        match self {
            Self::AggregateEquity => "AggregateEquity",
            Self::InitialCohortShare { .. } => "InitialCohortShare",
            Self::PerAcre { .. } => "PerAcre",
            Self::ReturnRatio => "ReturnRatio",
        }
    }
}

impl Canonical for ObjectiveDenominator {
    fn to_value(&self) -> Value {
        match self {
            Self::AggregateEquity => unit_variant("AggregateEquity"),
            Self::InitialCohortShare {
                ref_shares,
                split_factor,
            } => variant(
                "InitialCohortShare",
                obj([
                    ("ref_shares", ref_shares.to_value()),
                    ("split_factor", split_factor.to_value()),
                ]),
            ),
            Self::PerAcre { acres } => variant("PerAcre", obj([("acres", acres.to_value())])),
            Self::ReturnRatio => unit_variant("ReturnRatio"),
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        if let Some(s) = v.as_str() {
            return match s {
                "AggregateEquity" => Ok(Self::AggregateEquity),
                "ReturnRatio" => Ok(Self::ReturnRatio),
                _ => Err(Error::new(0, "unknown ObjectiveDenominator unit variant")),
            };
        }
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "ObjectiveDenominator requires one variant"))?;
        match fields[0].0.as_str() {
            "InitialCohortShare" => {
                let p = &fields[0].1;
                require_fields(p, &["ref_shares", "split_factor"])?;
                Ok(Self::InitialCohortShare {
                    ref_shares: ExactQty::from_value(p.get("ref_shares").expect("checked"))?,
                    split_factor: Ratio::from_value(p.get("split_factor").expect("checked"))?,
                })
            }
            "PerAcre" => {
                let p = &fields[0].1;
                require_fields(p, &["acres"])?;
                Ok(Self::PerAcre {
                    acres: ExactQty::from_value(p.get("acres").expect("checked"))?,
                })
            }
            _ => Err(Error::new(0, "unknown ObjectiveDenominator variant")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectiveUnit {
    pub mandate: MandateKind,
    pub horizon: Interval<ForestTime>,
    pub basis: MoneyBasis,
    pub denominator: ObjectiveDenominator,
}

impl ObjectiveUnit {
    fn locator_tag(&self) -> String {
        let basis_hex = match self.basis.id() {
            Ok(id) => id.0.to_hex()[..12].to_owned(),
            Err(_) => "invalid_basis".to_owned(),
        };
        let denom_tag = match self.denominator {
            ObjectiveDenominator::AggregateEquity => "AggregateEquity".to_owned(),
            ObjectiveDenominator::ReturnRatio => "ReturnRatio".to_owned(),
            ObjectiveDenominator::InitialCohortShare {
                ref_shares,
                split_factor,
            } => format!(
                "InitialCohortShare(ref_shares={}e-{}u{},split_factor={})",
                ref_shares.mantissa, ref_shares.scale, ref_shares.unit.0, split_factor
            ),
            ObjectiveDenominator::PerAcre { acres } => format!(
                "PerAcre(acres={}e-{}u{})",
                acres.mantissa, acres.scale, acres.unit.0
            ),
        };
        format!(
            "{}_{}_{}_{}_{}",
            self.mandate.as_str(),
            self.horizon.lo().as_micros(),
            self.horizon.hi().as_micros(),
            basis_hex,
            denom_tag
        )
    }
}

impl Canonical for ObjectiveUnit {
    fn to_value(&self) -> Value {
        obj([
            ("basis", self.basis.to_value()),
            ("denominator", self.denominator.to_value()),
            ("horizon", self.horizon.to_value()),
            ("mandate", self.mandate.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["basis", "denominator", "horizon", "mandate"])?;
        Ok(Self {
            mandate: MandateKind::from_value(v.get("mandate").expect("checked"))?,
            horizon: Interval::<ForestTime>::from_value(v.get("horizon").expect("checked"))?,
            basis: MoneyBasis::from_value(v.get("basis").expect("checked"))?,
            denominator: ObjectiveDenominator::from_value(
                v.get("denominator").expect("checked"),
            )?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObjectiveAmount {
    Currency(Money),
    RatioVal(Ratio),
}

impl ObjectiveAmount {
    fn kind_tag(&self) -> &'static str {
        match self {
            Self::Currency(_) => "Currency",
            Self::RatioVal(_) => "RatioVal",
        }
    }
}

impl Canonical for ObjectiveAmount {
    fn to_value(&self) -> Value {
        match self {
            Self::Currency(m) => variant("Currency", m.to_value()),
            Self::RatioVal(r) => variant("RatioVal", r.to_value()),
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "ObjectiveAmount requires one variant"))?;
        match fields[0].0.as_str() {
            "Currency" => Ok(Self::Currency(Money::from_value(&fields[0].1)?)),
            "RatioVal" => Ok(Self::RatioVal(Ratio::from_value(&fields[0].1)?)),
            _ => Err(Error::new(0, "unknown ObjectiveAmount variant")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectiveValue {
    pub amount: ObjectiveAmount,
    pub unit: ObjectiveUnit,
}

impl ObjectiveValue {
    /// B3D-WP-01b-23 compatibility gate:
    /// - 105 `BasisMismatch` runs FIRST when `ObjectiveAmount` variant differs
    ///   (`Currency` vs `RatioVal`) or `ObjectiveDenominator` variant differs.
    /// - 117 `DiscountBasisMismatch` runs when both variants match but any
    ///   other `ObjectiveUnit` field (`mandate`, `horizon`, `basis`, or
    ///   denominator parameter) differs, showing both units in the locator.
    pub fn check_compatible(&self, other: &Self) -> Result<(), Refusal> {
        if self.amount.kind_tag() != other.amount.kind_tag() {
            return Err(Refusal::at(
                REF_105,
                format!(
                    "objective.amount.lhs={}.rhs={}",
                    self.amount.kind_tag(),
                    other.amount.kind_tag()
                ),
            )
            .expect("fixed basis mismatch refusal"));
        }
        if self.unit.denominator.kind_tag() != other.unit.denominator.kind_tag() {
            return Err(Refusal::at(
                REF_105,
                format!(
                    "objective.denominator.lhs={}.rhs={}",
                    self.unit.denominator.kind_tag(),
                    other.unit.denominator.kind_tag()
                ),
            )
            .expect("fixed basis mismatch refusal"));
        }
        if self.unit != other.unit {
            return Err(Refusal::at(
                REF_117,
                format!(
                    "objective.unit.lhs={}.rhs={}",
                    self.unit.locator_tag(),
                    other.unit.locator_tag()
                ),
            )
            .expect("fixed discount basis mismatch refusal"));
        }
        Ok(())
    }

    /// Compare two compatible `ObjectiveValue`s under B3D-WP-01b-23 and G-MONEY.
    pub fn compare(&self, other: &Self) -> Result<Ordering, Refusal> {
        self.check_compatible(other)?;
        match (&self.amount, &other.amount) {
            (ObjectiveAmount::Currency(a), ObjectiveAmount::Currency(b)) => {
                if a.unit.code != b.unit.code {
                    return Err(Refusal::at(REF_116, "objective.currency")
                        .expect("fixed currency mismatch refusal"));
                }
                if a.unit != b.unit || a.basis != b.basis {
                    return Err(Refusal::at(REF_115, "objective.money_basis")
                        .expect("fixed money basis refusal"));
                }
                Ok(a.mantissa.cmp(&b.mantissa))
            }
            (ObjectiveAmount::RatioVal(a), ObjectiveAmount::RatioVal(b)) => Ok(a.cmp(b)),
            _ => unreachable!("checked above"),
        }
    }
}

impl Canonical for ObjectiveValue {
    fn to_value(&self) -> Value {
        obj([
            ("amount", self.amount.to_value()),
            ("unit", self.unit.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["amount", "unit"])?;
        Ok(Self {
            amount: ObjectiveAmount::from_value(v.get("amount").expect("checked"))?,
            unit: ObjectiveUnit::from_value(v.get("unit").expect("checked"))?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RiskBudget {
    pub alpha: Ratio,
    pub max_loss: ObjectiveValue,
    pub cohort_ref_shares: Option<ExactQty>,
}

/// Compatibility alias (§20.8). Mismatched `ObjectiveUnit` refuses 105/117.
pub type CvarLimit = RiskBudget;

impl Canonical for RiskBudget {
    fn to_value(&self) -> Value {
        obj([
            ("alpha", self.alpha.to_value()),
            ("cohort_ref_shares", self.cohort_ref_shares.to_value()),
            ("max_loss", self.max_loss.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["alpha", "cohort_ref_shares", "max_loss"])?;
        Ok(Self {
            alpha: Ratio::from_value(v.get("alpha").expect("checked"))?,
            max_loss: ObjectiveValue::from_value(v.get("max_loss").expect("checked"))?,
            cohort_ref_shares: Option::<ExactQty>::from_value(
                v.get("cohort_ref_shares").expect("checked"),
            )?,
        })
    }
}

/// Owner's risk preference (§1.4, ADR-GYM-07, §20.8; B3D-WP-07a-84).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiskPreference {
    MinimaxVsStatusQuo,
    WeightedFamily {
        weights: WeightsDigest,
        grant: Digest32,
    },
}

impl RiskPreference {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, Error> {
        canonical::to_bytes(self)
    }
}

impl Canonical for RiskPreference {
    fn to_value(&self) -> Value {
        match self {
            Self::MinimaxVsStatusQuo => unit_variant("MinimaxVsStatusQuo"),
            Self::WeightedFamily { weights, grant } => variant(
                "WeightedFamily",
                obj([
                    ("grant", grant.to_value()),
                    ("weights", weights.to_value()),
                ]),
            ),
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        if v.as_str() == Some("MinimaxVsStatusQuo") {
            return Ok(Self::MinimaxVsStatusQuo);
        }
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "RiskPreference requires one variant"))?;
        match fields[0].0.as_str() {
            "WeightedFamily" => {
                let p = &fields[0].1;
                require_fields(p, &["grant", "weights"])?;
                Ok(Self::WeightedFamily {
                    weights: WeightsDigest::from_value(p.get("weights").expect("checked"))?,
                    grant: Digest32::from_value(p.get("grant").expect("checked"))?,
                })
            }
            _ => Err(Error::new(0, "unknown RiskPreference variant")),
        }
    }
}
