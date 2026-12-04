//! Basis-aware physical quantities and exact arithmetic (BD-032/033).
//! Typed floating-point values use SI storage. Empirical conversions require
//! explicit conversion cards; no physical volume is assigned to log scale.
mod application;
mod application_interval;
mod boardfeet;
mod bound;
mod cards;
mod color;
mod evidence;
mod exact;
mod import;
mod known;
mod validity;
pub use import::{ImportedQty, MissingDecl, Unregistered};
pub use application::{
    CardApplyError, CardBinding, CardBook, CardEvaluation, MeasuredQty, apply_card,
    check_registered,
};
pub use application_interval::{CardIntervalEvaluation, CardIntervalExport, apply_card_interval};
pub use boardfeet::{
    BoardFeetError, DimensionBasis, LogScaleBoardFeet, LumberBoardFeet, SolidVolume,
};
pub use cards::{CardError, CardForm, CardSupport, ConversionCard, MeasurandMapping, ProductClass};
pub use color::Color;
pub use evidence::{
    DecayLaw, DistSpec, DistSpecError, EvidenceClass, FlipBound, FlipMargin, NotStated,
};
pub use known::{Known, UnknownWhy};
pub use validity::{
    AxisBound, AxisFailure, AxisFailureKind, AxisKey, AxisValue, BoxError, BoxPoint, ValidityBox,
};
mod measurand;
pub use bound::ExactValue;
pub use measurand::{EditionMix, MappingIndex, MappingKey, MeasurandId, check_edition_mix};
mod qty;
mod ratio;
mod wide;
pub use exact::{ExactConversion, ExactQty};
mod unit_registry;
pub use unit_registry::{
    ConstantRow, MerchSpecRow, RuleEditionRow, UnitRegistry, UnitRow, UnitsRegistryError,
};
pub mod moisture;
pub use qty::*;
pub use ratio::Ratio;
use std::{collections::BTreeSet, fmt, str::FromStr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitsError {
    ZeroDenominator,
    Overflow,
    NonCanonicalRatio,
    NonFinite,
    InvalidInterval,
    BasisMismatch,
    LogRuleMix,
    UndeclaredUnitOrBasis,
    UnregisteredConversion,
    InvalidBasisTag,
    Domain(&'static str),
    UndeclaredRounding,
}
impl UnitsError {
    pub const fn code(&self) -> Option<crate::refusal::RefusalCode> {
        use crate::refusal::RefusalCode;
        match self {
            Self::NonCanonicalRatio | Self::NonFinite => Some(RefusalCode(218)),
            Self::BasisMismatch => Some(RefusalCode(105)),
            Self::LogRuleMix => Some(RefusalCode(106)),
            Self::UndeclaredUnitOrBasis | Self::InvalidBasisTag => Some(RefusalCode(107)),
            Self::UnregisteredConversion => Some(RefusalCode(109)),
            Self::UndeclaredRounding => Some(RefusalCode(121)),
            Self::Domain(_) => Some(RefusalCode(210)),
            Self::ZeroDenominator | Self::Overflow | Self::InvalidInterval => None,
        }
    }
}
impl fmt::Display for UnitsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDenominator => f.write_str("a rational denominator must be nonzero"),
            Self::Overflow => f.write_str("quantity exceeds its bounded representation"),
            Self::NonCanonicalRatio => {
                f.write_str("ratio must be a lowest-terms num/den string with positive denominator")
            }
            Self::NonFinite => f.write_str("quantity must be finite"),
            Self::InvalidInterval => {
                f.write_str("interval endpoints must be ordered and comparable")
            }
            Self::BasisMismatch => f.write_str(
                "dimension or basis mismatch; use an explicit moisture law or conversion card",
            ),
            Self::LogRuleMix => f.write_str(
                "log-rule editions or merchandising specifications differ; use an explicit conversion card",
            ),
            Self::UndeclaredUnitOrBasis => {
                f.write_str("unit or measurement basis has not been declared")
            }
            Self::UnregisteredConversion => {
                f.write_str("an explicit registered conversion or conversion card is required")
            }
            Self::InvalidBasisTag => f.write_str("unknown or malformed measurement-basis tag"),
            Self::Domain(axis) => write!(f, "outside the admitted domain at {axis}"),
            Self::UndeclaredRounding => {
                f.write_str("declare a rounding rule, target scale and recording site")
            }
        }
    }
}
impl std::error::Error for UnitsError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval<T = f64> {
    lo: T,
    hi: T,
}
impl<T: PartialOrd> Interval<T> {
    pub fn new(lo: T, hi: T) -> Result<Self, UnitsError> {
        if !matches!(
            lo.partial_cmp(&hi),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        ) {
            return Err(UnitsError::InvalidInterval);
        }
        Ok(Self { lo, hi })
    }
    pub fn contains(&self, v: &T) -> bool {
        v >= &self.lo && v <= &self.hi
    }
}
impl<T> Interval<T> {
    pub const fn lo(&self) -> &T {
        &self.lo
    }
    pub const fn hi(&self) -> &T {
        &self.hi
    }
    pub fn into_endpoints(self) -> (T, T) {
        (self.lo, self.hi)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeasUnit(pub u32);
macro_rules! kinds {
    ($($k:ident),+$(,)?)=>{
        #[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash)]
        pub enum QuantityKind{$($k),+}
        impl QuantityKind {
            pub const ALL:&'static [Self]=&[$(Self::$k),+];
            pub const fn as_str(self)->&'static str {match self {$(Self::$k=>stringify!($k)),+}}
        }
        impl FromStr for QuantityKind {
            type Err=UnitsError;
            fn from_str(s:&str)->Result<Self,Self::Err> {match s {$(stringify!($k)=>Ok(Self::$k)),+,_=>Err(UnitsError::UndeclaredUnitOrBasis)}}
        }
    }
}
kinds!(
    Mass,
    Volume,
    Area,
    Length,
    Density,
    Moisture,
    Energy,
    Price,
    Rate,
    Count,
    LogScaleBoardFeet,
    LumberBoardFeet,
    Carbon,
    Stress,
    Force,
    EnergyDensity,
    SpecificHeat,
    ThermalConductivity,
    Temperature,
    InvTemp,
    InvTemp2,
    Time,
    HeatFlux,
    Diffusivity,
    SpecificEnergy,
    MolarEnergy,
    InvTime,
    Speed,
    Dimensionless
);
impl fmt::Display for QuantityKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RuleEditionId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MerchSpecId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BasisTag {
    Green,
    OvenDry,
    AtMoisture,
    WetBasis,
    DryBasis,
    SgBasic,
    SgAtMoisture,
    SgOvenDryVolume,
    InsideBark,
    OutsideBark,
    Solid,
    Stacked,
    Merch(MerchSpecId),
    Rule(RuleEditionId),
}
pub type BasisSet = BTreeSet<BasisTag>;
impl BasisTag {
    pub fn parse(s: &str) -> Result<Self, UnitsError> {
        s.parse()
    }
}
impl FromStr for BasisTag {
    type Err = UnitsError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "Green" => Self::Green,
            "OvenDry" => Self::OvenDry,
            "AtMoisture" => Self::AtMoisture,
            "WetBasis" => Self::WetBasis,
            "DryBasis" => Self::DryBasis,
            "SgBasic" => Self::SgBasic,
            "SgAtMoisture" => Self::SgAtMoisture,
            "SgOvenDryVolume" => Self::SgOvenDryVolume,
            "InsideBark" => Self::InsideBark,
            "OutsideBark" => Self::OutsideBark,
            "Solid" => Self::Solid,
            "Stacked" => Self::Stacked,
            _ => {
                let (family, id) = s.split_once(':').ok_or(UnitsError::InvalidBasisTag)?;
                if !valid_key(id) {
                    return Err(UnitsError::InvalidBasisTag);
                }
                match family {
                    "Merch" => Self::Merch(MerchSpecId(id.to_owned())),
                    "Rule" => Self::Rule(RuleEditionId(id.to_owned())),
                    _ => return Err(UnitsError::InvalidBasisTag),
                }
            }
        })
    }
}
pub(super) fn valid_key(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && !s.chars().any(char::is_control)
}
impl fmt::Display for BasisTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Merch(id) => write!(f, "Merch:{}", id.0),
            Self::Rule(id) => write!(f, "Rule:{}", id.0),
            other => write!(f, "{other:?}"),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MassBasis {
    Green,
    OvenDry,
    AtMoisture { mc: crate::ids::ClaimId },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoistureBasis {
    WetBasis,
    DryBasis,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SgBasis {
    Basic,
    AtMoisture { mc: Ratio },
    OvenDryVolume,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeKind {
    Solid,
    Stacked,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tags_and_order_are_stable() {
        assert_eq!(QuantityKind::ALL.len(), 29);
        for k in QuantityKind::ALL {
            assert_eq!(k.to_string().parse::<QuantityKind>(), Ok(*k));
        }
        let set: BasisSet = ["Rule:doyle.v1", "OvenDry", "Merch:logs.16ft", "Green"]
            .into_iter()
            .map(|s| s.parse().unwrap())
            .collect();
        assert_eq!(
            set.iter().map(ToString::to_string).collect::<Vec<_>>(),
            ["Green", "OvenDry", "Merch:logs.16ft", "Rule:doyle.v1"]
        );
        for bad in ["green", "Rule:", "Merch: a", "Rule:a\n", "unknown"] {
            assert!(BasisTag::parse(bad).is_err());
        }
    }
    #[test]
    fn interval_checks_order_and_nan() {
        assert!(Interval::new(2, 1).is_err());
        assert!(Interval::new(f64::NAN, 1.0).is_err());
        assert!(Interval::new(1.0, f64::NAN).is_err());
        assert!(Interval::new(1, 1).unwrap().contains(&1));
    }
    #[test]
    fn decay_law_variants() {
        use crate::canonical::{from_bytes, to_bytes};
        use crate::time::Days;
        for law in [
            DecayLaw::StepAfterSeasons(0),
            DecayLaw::StepAfterSeasons(1),
            DecayLaw::StepAfterSeasons(3),
            DecayLaw::LinearToZero(Days(0)),
            DecayLaw::LinearToZero(Days(90)),
        ] {
            let bytes = to_bytes(&law).unwrap();
            assert_eq!(from_bytes::<DecayLaw>(&bytes).unwrap(), law);
        }
        assert!(from_bytes::<DecayLaw>(br#"{"Exponential":1}"#).is_err());
        assert!(from_bytes::<DecayLaw>(br#"{"StepAfterSeasons":-1}"#).is_err());
    }
}
