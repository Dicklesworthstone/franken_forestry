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
pub mod logrule;
mod validity;
pub use import::{ImportedQty, MissingDecl, Unregistered};
pub use application::{
    CardApplyError, CardBinding, CardBook, CardEvaluation, MeasuredQty, MemCardBook, apply_card,
    binary64 as exact_binary64, check_registered,
};
pub use application_interval::{CardIntervalEvaluation, CardIntervalExport, apply_card_interval};
pub use boardfeet::{
    BoardFeetError, DimensionBasis, LogScaleBoardFeet, LumberBoardFeet, SolidVolume,
};
pub use cards::{CardError, CardForm, CardSupport, ConversionCard, MeasurandMapping, ProductClass};
pub use color::Color;
pub use evidence::{
    DecayLaw, DistSpec, DistSpecError, EvidenceClass, FamilyKind, FlipBound, FlipMargin, NotStated,
};
pub use known::{Known, UnknownWhy};
pub use logrule::{LogDims, RendererStatus, render as render_log_rule, renderer_status};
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
mod apply_card_props {
    use super::*;
    use crate::ids::{CardId, CodeClassId, CodeId, MethodEditionId, RegionId, Sha256, Url};
    use crate::lift::philox::philox4x32_10;
    use crate::money::wide::WorkBudget;
    use crate::snapshot::DocRef;
    use crate::time::SeasonMask;

    #[test]
    fn segmentwise_monotone_and_exact_at_knots() {
        let registry = UnitRegistry::embedded().unwrap();
        let u = MeasUnit(21);
        let d = crate::ids::Digest32::derive("WP01-TEST/apply_card", b"");
        let key = [
            u32::from_le_bytes([d.0[0], d.0[1], d.0[2], d.0[3]]),
            u32::from_le_bytes([d.0[4], d.0[5], d.0[6], d.0[7]]),
        ];
        let mut ctr = 0u64;
        let mut next = || {
            let block = philox4x32_10([ctr as u32, (ctr >> 32) as u32, 0, 0], key);
            ctr += 1;
            block
        };
        let m_from = MeasurandId::new(
            QuantityKind::Dimensionless,
            MethodEditionId::new("prop.from").unwrap(),
            BasisSet::new(),
        )
        .unwrap();
        let m_to = MeasurandId::new(
            QuantityKind::Dimensionless,
            MethodEditionId::new("prop.to").unwrap(),
            BasisSet::new(),
        )
        .unwrap();
        let support = CardSupport {
            species_group: CodeId::new("pine").unwrap(),
            product: None,
            region: RegionId::new("us-se").unwrap(),
            diameter_class: None,
            season: SeasonMask::ALL_YEAR,
            mill: None,
        };
        let other = ValidityBox::new(vec![(
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes([CodeId::new("pine").unwrap()].into_iter().collect()),
        )])
        .unwrap();
        let doc = DocRef::ReferenceOnly {
            sha256: Sha256([0x33; 32]),
            locator: Url::parse("urn:test:prop-card").unwrap(),
            licence: crate::data_contract::LicenceTier::T1PublicDomain,
        };
        for case_i in 0..256 {
            let mut x = -50_i128;
            let mut rows = Vec::new();
            for _ in 0..6 {
                let blk = next();
                x += i128::from(blk[0] % 15 + 1);
                let y = i128::from(blk[1] % 1001) - 500;
                rows.push((ExactQty::new(x, 0, u), ExactQty::new(y, 0, u)));
            }
            let card = ConversionCard::new(
                CardId::new(format!("prop-{case_i}")).unwrap(),
                m_from.clone(),
                m_to.clone(),
                support.clone(),
                CardForm::Table(rows.clone()),
                None,
                EvidenceClass::Derived,
                other.clone(),
                doc.clone(),
            )
            .unwrap();
            let binding = CardBinding::new(&card, u, u, &registry).unwrap();
            let mut book = MemCardBook::new();
            book.insert(card.clone());
            let eval = |n: i64, den: u64| {
                let q = MeasuredQty::from_ratio(
                    Ratio::from_parts(n, den).unwrap(),
                    u,
                    m_from.clone(),
                    &registry,
                )
                .unwrap();
                apply_card(&card, &q, &binding, &book, &mut WorkBudget::default())
                    .unwrap()
                    .quantity()
                    .ratio()
                    .unwrap()
            };
            for &(kx, ky) in &rows {
                assert_eq!(
                    eval(kx.mantissa as i64, 1),
                    Ratio::from_parts(ky.mantissa as i64, 1).unwrap()
                );
            }
            for seg in rows.windows(2) {
                let (x0, y0) = (seg[0].0.mantissa, seg[0].1.mantissa);
                let (x1, y1) = (seg[1].0.mantissa, seg[1].1.mantissa);
                let mut prev = Ratio::from_parts(y0 as i64, 1).unwrap();
                for k in 1..=4 {
                    let cur = eval((4 * x0 + k * (x1 - x0)) as i64, 4);
                    if y1 >= y0 {
                        assert!(cur >= prev);
                    } else {
                        assert!(cur <= prev);
                    }
                    prev = cur;
                }
            }
        }
    }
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
    #[test]
    fn family_kind_tags_and_roundtrip() {
        use crate::canonical::{from_bytes, to_bytes};
        for fk in FamilyKind::ALL {
            let bytes = to_bytes(&fk).unwrap();
            assert_eq!(from_bytes::<FamilyKind>(&bytes).unwrap(), fk);
        }
        assert!(from_bytes::<FamilyKind>(br#""UnknownFamily""#).is_err());
    }
}
