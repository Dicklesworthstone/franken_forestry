//! §15.4 regime specification, observable trigger vocabulary, and receipt-gated cash admission
//! (`BD-180`, `ADR-REG-02`, `ADR-REG-05`, `INV-REG-1`, `INV-REG-2`, `INV-REG-3`, `B3D-WP-01a-18`,
//! `B3D-WP-05a-03`, `B3D-WP-05a-73`, `B3D-WP-05b-23`, `B3D-WP-05b-24`, `B3D-LEAD-13b`,
//! `B3D-LEAD-21e`).
//!
//! Pure K2 module: imports S0 `RuleId` from `fforest-core::ids`, `StockClass` from
//! `fforest-growth::state`, `SpeciesCode` and fixed unit constants from
//! `fforest-core::data_contract`, and `PhysicalCurrency` from `fforest-growth::inventory`.
//! Never redefines `RuleId`, `ElicitationRecord`, or `StockClass`, and never imports K4 `value`.

use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields, unit_variant, variant,
};
use fforest_core::data_contract::{
    FIA_UNIT_INCHES, FIA_UNIT_SQFT_PER_ACRE, FIA_UNIT_TREES_PER_ACRE, SpeciesCode,
};
use fforest_core::ids::{
    Digest32, EvaluatorId, QuantityId, RegimeColumnRef, RegimeId, RuleId, SeriesId,
};
use fforest_core::refusal::{REF_142, REF_218, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, Interval, MeasUnit, QtyValue, RuleEditionId};
use fforest_growth::inventory::contrast::PhysicalCurrency;
use fforest_growth::state::StockClass;
use std::sync::OnceLock;

/// Domain separation label for [`RegimeId`] over P-8 `RegimeSpec` without `id` (`B3D-WP-01a-18`).
pub const REGIME_ID_DOMAIN: &str = "RegimeId";

/// Closed M0–M1 observable stand-quantity identifiers (`B3D-WP-05b-23`).
pub const QTY_BA_FT2_AC: &str = "ba_ft2_ac";
pub const QTY_TPA: &str = "tpa";
pub const QTY_QMD_IN: &str = "qmd_in";
pub const QTY_SDI_REINEKE: &str = "sdi_reineke";

/// Fixed unit IDs matching `registries/units.toml` row 7 (inches) and `BD-700` compound FIA units
/// (`FIA_UNIT_TREES_PER_ACRE`, `FIA_UNIT_SQFT_PER_ACRE`).
pub const UNIT_INCHES: MeasUnit = FIA_UNIT_INCHES;
pub const UNIT_TREES_PER_ACRE: MeasUnit = FIA_UNIT_TREES_PER_ACRE;
pub const UNIT_SQFT_PER_ACRE: MeasUnit = FIA_UNIT_SQFT_PER_ACRE;

fn ref_142(locator: &str) -> Refusal {
    Refusal::at(REF_142, locator).expect("registered REF_142")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

pub(crate) fn read_field<T: Canonical>(value: &Value, key: &str) -> Result<T, CanonicalError> {
    let field = value
        .get(key)
        .ok_or_else(|| CanonicalError::new(0, format!("missing field `{key}`")))?;
    T::from_value(field)
}

/// Site preparation treatment class (§15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SitePrepKind {
    MechanicalBed,
    ShearPile,
    Rip,
    ChemicalOnly,
    PrescribedBurn,
    None,
}

impl SitePrepKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MechanicalBed => "MechanicalBed",
            Self::ShearPile => "ShearPile",
            Self::Rip => "Rip",
            Self::ChemicalOnly => "ChemicalOnly",
            Self::PrescribedBurn => "PrescribedBurn",
            Self::None => "None",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "MechanicalBed" => Some(Self::MechanicalBed),
            "ShearPile" => Some(Self::ShearPile),
            "Rip" => Some(Self::Rip),
            "ChemicalOnly" => Some(Self::ChemicalOnly),
            "PrescribedBurn" => Some(Self::PrescribedBurn),
            "None" => Some(Self::None),
            _ => None,
        }
    }
}

impl Canonical for SitePrepKind {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown SitePrepKind"))
    }
}

/// Herbicide treatment class (§15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HerbicideKind {
    SitePrepBroadcast,
    HerbaceousBand,
    WoodyRelease,
}

impl HerbicideKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SitePrepBroadcast => "SitePrepBroadcast",
            Self::HerbaceousBand => "HerbaceousBand",
            Self::WoodyRelease => "WoodyRelease",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "SitePrepBroadcast" => Some(Self::SitePrepBroadcast),
            "HerbaceousBand" => Some(Self::HerbaceousBand),
            "WoodyRelease" => Some(Self::WoodyRelease),
            _ => None,
        }
    }
}

impl Canonical for HerbicideKind {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown HerbicideKind"))
    }
}

/// Thinning method class (§15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ThinKind {
    Row,
    FromBelow,
    RowPlusFromBelow,
    Free,
    CommercialSelection,
}

impl ThinKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Row => "Row",
            Self::FromBelow => "FromBelow",
            Self::RowPlusFromBelow => "RowPlusFromBelow",
            Self::Free => "Free",
            Self::CommercialSelection => "CommercialSelection",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "Row" => Some(Self::Row),
            "FromBelow" => Some(Self::FromBelow),
            "RowPlusFromBelow" => Some(Self::RowPlusFromBelow),
            "Free" => Some(Self::Free),
            "CommercialSelection" => Some(Self::CommercialSelection),
            _ => None,
        }
    }
}

impl Canonical for ThinKind {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown ThinKind"))
    }
}

/// Target stand density or removal share for [`Action::Thin`] (§15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ThinTarget {
    ResidualBaFt2Ac(u16),
    ResidualTpa(u16),
    ResidualSdi(u16),
    RemovalSharePermille(u16),
}

impl Canonical for ThinTarget {
    fn to_value(&self) -> Value {
        match self {
            Self::ResidualBaFt2Ac(v) => variant("ResidualBaFt2Ac", v.to_value()),
            Self::ResidualTpa(v) => variant("ResidualTpa", v.to_value()),
            Self::ResidualSdi(v) => variant("ResidualSdi", v.to_value()),
            Self::RemovalSharePermille(v) => variant("RemovalSharePermille", v.to_value()),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid ThinTarget variant"))?;
        match fields[0].0.as_str() {
            "ResidualBaFt2Ac" => Ok(Self::ResidualBaFt2Ac(u16::from_value(&fields[0].1)?)),
            "ResidualTpa" => Ok(Self::ResidualTpa(u16::from_value(&fields[0].1)?)),
            "ResidualSdi" => Ok(Self::ResidualSdi(u16::from_value(&fields[0].1)?)),
            "RemovalSharePermille" => {
                Ok(Self::RemovalSharePermille(u16::from_value(&fields[0].1)?))
            }
            _ => Err(CanonicalError::new(0, "unknown ThinTarget variant")),
        }
    }
}

/// Inclusive stand-age window in years (§15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AgeWindow {
    pub min_y: u16,
    pub max_y: u16,
}

impl AgeWindow {
    #[allow(clippy::result_large_err)]
    pub fn new(min_y: u16, max_y: u16) -> Result<Self, Refusal> {
        if min_y > max_y {
            return Err(ref_218("regime.age_window.inverted"));
        }
        Ok(Self { min_y, max_y })
    }

    pub const fn contains(self, age_y: u16) -> bool {
        age_y >= self.min_y && age_y <= self.max_y
    }
}

impl Canonical for AgeWindow {
    fn to_value(&self) -> Value {
        obj([
            ("max_y", self.max_y.to_value()),
            ("min_y", self.min_y.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["max_y", "min_y"])?;
        Ok(Self {
            min_y: read_field(value, "min_y")?,
            max_y: read_field(value, "max_y")?,
        })
    }
}

/// Comparison operator for [`Trigger::Observed`] (§15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cmp {
    Lt,
    Le,
    Eq,
    Ge,
    Gt,
}

impl Cmp {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lt => "Lt",
            Self::Le => "Le",
            Self::Eq => "Eq",
            Self::Ge => "Ge",
            Self::Gt => "Gt",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "Lt" => Some(Self::Lt),
            "Le" => Some(Self::Le),
            "Eq" => Some(Self::Eq),
            "Ge" => Some(Self::Ge),
            "Gt" => Some(Self::Gt),
            _ => None,
        }
    }

    /// Evaluate `observed <op> threshold` requiring matching units and finite values.
    #[allow(clippy::result_large_err)]
    pub fn eval_qty(self, observed: &QtyValue, threshold: &QtyValue) -> Result<bool, Refusal> {
        if !observed.v.is_finite() || !threshold.v.is_finite() {
            return Err(ref_218("regime.cmp.nonfinite_qty"));
        }
        if observed.unit != threshold.unit || observed.bases != threshold.bases {
            return Err(ref_218("regime.cmp.unit_or_basis_mismatch"));
        }
        Ok(match self {
            Self::Lt => observed.v < threshold.v,
            Self::Le => observed.v <= threshold.v,
            Self::Eq => observed.v == threshold.v,
            Self::Ge => observed.v >= threshold.v,
            Self::Gt => observed.v > threshold.v,
        })
    }
}

impl Canonical for Cmp {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown Cmp"))
    }
}

/// Harvest residue/waste disposition policy (§15.4, `INV-REG-3`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WastePolicy {
    LeaveOnSite,
    LopAndScatter,
    PileAndBurn,
    BiomassChip,
}

impl WastePolicy {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LeaveOnSite => "LeaveOnSite",
            Self::LopAndScatter => "LopAndScatter",
            Self::PileAndBurn => "PileAndBurn",
            Self::BiomassChip => "BiomassChip",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "LeaveOnSite" => Some(Self::LeaveOnSite),
            "LopAndScatter" => Some(Self::LopAndScatter),
            "PileAndBurn" => Some(Self::PileAndBurn),
            "BiomassChip" => Some(Self::BiomassChip),
            _ => None,
        }
    }
}

impl Canonical for WastePolicy {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown WastePolicy"))
    }
}

/// Regeneration method following harvest (§15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RegenMethod {
    Plant,
    NaturalSeedTree,
    NaturalShelterwood,
    Coppice,
}

impl RegenMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plant => "Plant",
            Self::NaturalSeedTree => "NaturalSeedTree",
            Self::NaturalShelterwood => "NaturalShelterwood",
            Self::Coppice => "Coppice",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "Plant" => Some(Self::Plant),
            "NaturalSeedTree" => Some(Self::NaturalSeedTree),
            "NaturalShelterwood" => Some(Self::NaturalShelterwood),
            "Coppice" => Some(Self::Coppice),
            _ => None,
        }
    }
}

impl Canonical for RegenMethod {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown RegenMethod"))
    }
}

/// Retention class (§15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RetentionKind {
    Dispersed,
    Aggregated,
    RipSmzBuffer,
    WildlifeSnags,
}

impl RetentionKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dispersed => "Dispersed",
            Self::Aggregated => "Aggregated",
            Self::RipSmzBuffer => "RipSmzBuffer",
            Self::WildlifeSnags => "WildlifeSnags",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "Dispersed" => Some(Self::Dispersed),
            "Aggregated" => Some(Self::Aggregated),
            "RipSmzBuffer" => Some(Self::RipSmzBuffer),
            "WildlifeSnags" => Some(Self::WildlifeSnags),
            _ => None,
        }
    }
}

impl Canonical for RetentionKind {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown RetentionKind"))
    }
}

/// Actor-accessible observation source class (§15.4, `INV-REG-2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ObsSource {
    CruisePlot,
    LidarAba,
    ScaleTicket,
    HarvesterStems,
    MarketObservation,
    AerialSurvey,
}

impl ObsSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CruisePlot => "CruisePlot",
            Self::LidarAba => "LidarAba",
            Self::ScaleTicket => "ScaleTicket",
            Self::HarvesterStems => "HarvesterStems",
            Self::MarketObservation => "MarketObservation",
            Self::AerialSurvey => "AerialSurvey",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "CruisePlot" => Some(Self::CruisePlot),
            "LidarAba" => Some(Self::LidarAba),
            "ScaleTicket" => Some(Self::ScaleTicket),
            "HarvesterStems" => Some(Self::HarvesterStems),
            "MarketObservation" => Some(Self::MarketObservation),
            "AerialSurvey" => Some(Self::AerialSurvey),
            _ => None,
        }
    }
}

impl Canonical for ObsSource {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown ObsSource"))
    }
}

/// One row of the closed M0–M1 stand observable trigger table (`B3D-WP-05b-23`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedQuantity {
    pub id: QuantityId,
    pub unit: MeasUnit,
    pub sources: Vec<ObsSource>,
}

impl Canonical for ObservedQuantity {
    fn to_value(&self) -> Value {
        obj([
            ("id", self.id.to_value()),
            ("sources", self.sources.to_value()),
            ("unit", self.unit.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["id", "sources", "unit"])?;
        Ok(Self {
            id: read_field(value, "id")?,
            unit: read_field(value, "unit")?,
            sources: read_field(value, "sources")?,
        })
    }
}

/// Frozen closed vocabulary of admitted stand observables at M0–M1 (`B3D-WP-05b-23`).
pub fn observed_quantities() -> &'static [ObservedQuantity] {
    static TABLE: OnceLock<[ObservedQuantity; 4]> = OnceLock::new();
    TABLE.get_or_init(|| {
        [
            ObservedQuantity {
                id: QuantityId::new(QTY_BA_FT2_AC).expect("valid QuantityId"),
                unit: UNIT_SQFT_PER_ACRE,
                sources: vec![ObsSource::CruisePlot],
            },
            ObservedQuantity {
                id: QuantityId::new(QTY_TPA).expect("valid QuantityId"),
                unit: UNIT_TREES_PER_ACRE,
                sources: vec![ObsSource::CruisePlot],
            },
            ObservedQuantity {
                id: QuantityId::new(QTY_QMD_IN).expect("valid QuantityId"),
                unit: UNIT_INCHES,
                sources: vec![ObsSource::CruisePlot],
            },
            ObservedQuantity {
                id: QuantityId::new(QTY_SDI_REINEKE).expect("valid QuantityId"),
                unit: UNIT_TREES_PER_ACRE,
                sources: vec![ObsSource::CruisePlot],
            },
        ]
    })
}

/// Look up an observable quantity in the closed M0–M1 vocabulary (`B3D-WP-05b-23`).
pub fn observed_quantity(id: &QuantityId) -> Option<&'static ObservedQuantity> {
    observed_quantities().iter().find(|row| row.id == *id)
}

/// Validate a [`Trigger::Observed`] tuple against `B3D-WP-05b-23` (`REF_142`) and `B3D-LEAD-13b`
/// (`REF_218`).
#[allow(clippy::result_large_err)]
pub fn validate_observed_trigger(
    quantity: &QuantityId,
    at: &QtyValue,
    source: ObsSource,
    max_vintage_d: u32,
) -> Result<(), Refusal> {
    let Some(row) = observed_quantity(quantity) else {
        return Err(ref_142("regime.trigger.unknown_quantity"));
    };
    if !row.sources.contains(&source) {
        return Err(ref_142("regime.trigger.unsupported_obs_source"));
    }
    if max_vintage_d == 0 {
        return Err(ref_142("regime.trigger.zero_max_vintage"));
    }
    if !at.v.is_finite() || at.unit != row.unit {
        return Err(ref_218("regime.trigger.observed_at_wrong_unit"));
    }
    Ok(())
}

/// Validate a [`Trigger`] for actor observability (`REF_142`) and unit/interval integrity
/// (`REF_218`).
#[allow(clippy::result_large_err)]
pub fn validate_trigger(trigger: &Trigger) -> Result<(), Refusal> {
    match trigger {
        Trigger::Age(_) | Trigger::Date(_) => Ok(()),
        Trigger::Observed {
            quantity,
            op: _,
            at,
            source,
            max_vintage_d,
        } => validate_observed_trigger(quantity, at, *source, *max_vintage_d),
        Trigger::PriceBand { series, band } => {
            let s = series.as_str();
            if s.starts_with("truth:") || s.starts_with("sealed:") {
                return Err(ref_142("regime.trigger.price_band_sealed_truth"));
            }
            if !band.lo().is_finite() || !band.hi().is_finite() {
                return Err(ref_218("regime.trigger.price_band_nonfinite"));
            }
            Ok(())
        }
    }
}

/// Step trigger condition (§15.4, `INV-REG-2`, `B3D-WP-05b-23`, `B3D-LEAD-13b`).
#[derive(Clone, Debug, PartialEq)]
pub enum Trigger {
    Age(u16),
    Date(ForestTime),
    Observed {
        quantity: QuantityId,
        op: Cmp,
        at: QtyValue,
        source: ObsSource,
        max_vintage_d: u32,
    },
    PriceBand {
        series: SeriesId,
        band: Interval<f64>,
    },
}

impl Trigger {
    /// Checked constructor for [`Trigger::Observed`]: refuses `FFOREST-REF-142` for any unknown
    /// `QuantityId`, unsupported `ObsSource`, or zero `max_vintage_d`, and refuses
    /// `FFOREST-REF-218` when `at` has a wrong unit or non-finite value.
    #[allow(clippy::result_large_err)]
    pub fn observed(
        quantity: QuantityId,
        op: Cmp,
        at: QtyValue,
        source: ObsSource,
        max_vintage_d: u32,
    ) -> Result<Self, Refusal> {
        validate_observed_trigger(&quantity, &at, source, max_vintage_d)?;
        Ok(Self::Observed {
            quantity,
            op,
            at,
            source,
            max_vintage_d,
        })
    }

    /// Evaluate a [`Trigger::Observed`] against a measured stand value (`B3D-LEAD-13b`).
    #[allow(clippy::result_large_err)]
    pub fn fires_on_observation(&self, observed: &QtyValue) -> Result<bool, Refusal> {
        match self {
            Self::Observed {
                quantity,
                op,
                at,
                source,
                max_vintage_d,
            } => {
                validate_observed_trigger(quantity, at, *source, *max_vintage_d)?;
                op.eval_qty(observed, at)
            }
            _ => Err(ref_218("regime.trigger.not_observed")),
        }
    }
}

impl Canonical for Trigger {
    fn to_value(&self) -> Value {
        match self {
            Self::Age(age) => variant("Age", age.to_value()),
            Self::Date(dt) => variant("Date", dt.to_value()),
            Self::Observed {
                quantity,
                op,
                at,
                source,
                max_vintage_d,
            } => variant(
                "Observed",
                obj([
                    ("at", at.to_value()),
                    ("max_vintage_d", max_vintage_d.to_value()),
                    ("op", op.to_value()),
                    ("quantity", quantity.to_value()),
                    ("source", source.to_value()),
                ]),
            ),
            Self::PriceBand { series, band } => variant(
                "PriceBand",
                obj([("band", band.to_value()), ("series", series.to_value())]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid Trigger variant"))?;
        match fields[0].0.as_str() {
            "Age" => Ok(Self::Age(u16::from_value(&fields[0].1)?)),
            "Date" => Ok(Self::Date(ForestTime::from_value(&fields[0].1)?)),
            "Observed" => {
                require_fields(
                    &fields[0].1,
                    &["at", "max_vintage_d", "op", "quantity", "source"],
                )?;
                let quantity: QuantityId = read_field(&fields[0].1, "quantity")?;
                let op: Cmp = read_field(&fields[0].1, "op")?;
                let at: QtyValue = read_field(&fields[0].1, "at")?;
                let source: ObsSource = read_field(&fields[0].1, "source")?;
                let max_vintage_d: u32 = read_field(&fields[0].1, "max_vintage_d")?;
                validate_observed_trigger(&quantity, &at, source, max_vintage_d)
                    .map_err(|r| CanonicalError::new(0, format!("invalid Observed trigger: {}", r.code())))?;
                Ok(Self::Observed {
                    quantity,
                    op,
                    at,
                    source,
                    max_vintage_d,
                })
            }
            "PriceBand" => {
                require_fields(&fields[0].1, &["band", "series"])?;
                let series: SeriesId = read_field(&fields[0].1, "series")?;
                let band: Interval<f64> = read_field(&fields[0].1, "band")?;
                let trig = Self::PriceBand { series, band };
                validate_trigger(&trig)
                    .map_err(|r| CanonicalError::new(0, format!("invalid PriceBand trigger: {}", r.code())))?;
                Ok(trig)
            }
            _ => Err(CanonicalError::new(0, "unknown Trigger variant")),
        }
    }
}

/// Stand silvicultural or management action (§15.4, `B3D-WP-05b-24`, `B3D-LEAD-21e`).
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    SitePrep {
        kind: SitePrepKind,
    },
    /// Plants exactly one species (`B3D-WP-05b-24`); mixed plantings use one `Plant` per species.
    Plant {
        species: SpeciesCode,
        tpa: u16,
        stock: StockClass,
    },
    Herbicide {
        kind: HerbicideKind,
    },
    Fertilize {
        n_lb_ac: u16,
        p_lb_ac: u16,
    },
    Thin {
        kind: ThinKind,
        target: ThinTarget,
        window: AgeWindow,
    },
    Prune {
        lift_ft: u8,
    },
    Defer {
        until: Trigger,
    },
    /// Final harvest; `waste` is required (`Some(_)`) for legality (`FFOREST-REF-144` when `None`).
    FinalHarvest {
        window: AgeWindow,
        waste: Option<WastePolicy>,
    },
    Regenerate {
        method: RegenMethod,
        within_d: u32,
    },
    Retain {
        share_permille: u16,
        kind: RetentionKind,
    },
}

impl Canonical for Action {
    fn to_value(&self) -> Value {
        match self {
            Self::SitePrep { kind } => variant("SitePrep", obj([("kind", kind.to_value())])),
            Self::Plant {
                species,
                tpa,
                stock,
            } => variant(
                "Plant",
                obj([
                    ("species", species.to_value()),
                    ("stock", stock.to_value()),
                    ("tpa", tpa.to_value()),
                ]),
            ),
            Self::Herbicide { kind } => variant("Herbicide", obj([("kind", kind.to_value())])),
            Self::Fertilize { n_lb_ac, p_lb_ac } => variant(
                "Fertilize",
                obj([
                    ("n_lb_ac", n_lb_ac.to_value()),
                    ("p_lb_ac", p_lb_ac.to_value()),
                ]),
            ),
            Self::Thin {
                kind,
                target,
                window,
            } => variant(
                "Thin",
                obj([
                    ("kind", kind.to_value()),
                    ("target", target.to_value()),
                    ("window", window.to_value()),
                ]),
            ),
            Self::Prune { lift_ft } => variant("Prune", obj([("lift_ft", lift_ft.to_value())])),
            Self::Defer { until } => variant("Defer", obj([("until", until.to_value())])),
            Self::FinalHarvest { window, waste } => variant(
                "FinalHarvest",
                obj([
                    (
                        "waste",
                        match waste {
                            Some(w) => w.to_value(),
                            None => Value::Null,
                        },
                    ),
                    ("window", window.to_value()),
                ]),
            ),
            Self::Regenerate { method, within_d } => variant(
                "Regenerate",
                obj([
                    ("method", method.to_value()),
                    ("within_d", within_d.to_value()),
                ]),
            ),
            Self::Retain {
                share_permille,
                kind,
            } => variant(
                "Retain",
                obj([
                    ("kind", kind.to_value()),
                    ("share_permille", share_permille.to_value()),
                ]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid Action variant"))?;
        match fields[0].0.as_str() {
            "SitePrep" => {
                require_fields(&fields[0].1, &["kind"])?;
                Ok(Self::SitePrep {
                    kind: read_field(&fields[0].1, "kind")?,
                })
            }
            "Plant" => {
                require_fields(&fields[0].1, &["species", "stock", "tpa"])?;
                Ok(Self::Plant {
                    species: read_field(&fields[0].1, "species")?,
                    tpa: read_field(&fields[0].1, "tpa")?,
                    stock: read_field(&fields[0].1, "stock")?,
                })
            }
            "Herbicide" => {
                require_fields(&fields[0].1, &["kind"])?;
                Ok(Self::Herbicide {
                    kind: read_field(&fields[0].1, "kind")?,
                })
            }
            "Fertilize" => {
                require_fields(&fields[0].1, &["n_lb_ac", "p_lb_ac"])?;
                Ok(Self::Fertilize {
                    n_lb_ac: read_field(&fields[0].1, "n_lb_ac")?,
                    p_lb_ac: read_field(&fields[0].1, "p_lb_ac")?,
                })
            }
            "Thin" => {
                require_fields(&fields[0].1, &["kind", "target", "window"])?;
                Ok(Self::Thin {
                    kind: read_field(&fields[0].1, "kind")?,
                    target: read_field(&fields[0].1, "target")?,
                    window: read_field(&fields[0].1, "window")?,
                })
            }
            "Prune" => {
                require_fields(&fields[0].1, &["lift_ft"])?;
                Ok(Self::Prune {
                    lift_ft: read_field(&fields[0].1, "lift_ft")?,
                })
            }
            "Defer" => {
                require_fields(&fields[0].1, &["until"])?;
                Ok(Self::Defer {
                    until: read_field(&fields[0].1, "until")?,
                })
            }
            "FinalHarvest" => {
                require_fields(&fields[0].1, &["waste", "window"])?;
                let waste_val = fields[0].1.get("waste").expect("required");
                let waste = if matches!(waste_val, Value::Null) {
                    None
                } else {
                    Some(WastePolicy::from_value(waste_val)?)
                };
                Ok(Self::FinalHarvest {
                    window: read_field(&fields[0].1, "window")?,
                    waste,
                })
            }
            "Regenerate" => {
                require_fields(&fields[0].1, &["method", "within_d"])?;
                Ok(Self::Regenerate {
                    method: read_field(&fields[0].1, "method")?,
                    within_d: read_field(&fields[0].1, "within_d")?,
                })
            }
            "Retain" => {
                require_fields(&fields[0].1, &["kind", "share_permille"])?;
                Ok(Self::Retain {
                    share_permille: read_field(&fields[0].1, "share_permille")?,
                    kind: read_field(&fields[0].1, "kind")?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown Action variant")),
        }
    }
}

/// Dated executed regime event (§15.4).
#[derive(Clone, Debug, PartialEq)]
pub struct RegimeEvent {
    pub at: ForestTime,
    pub step_idx: u8,
    pub action: Action,
}

impl Canonical for RegimeEvent {
    fn to_value(&self) -> Value {
        obj([
            ("action", self.action.to_value()),
            ("at", self.at.to_value()),
            ("step_idx", self.step_idx.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["action", "at", "step_idx"])?;
        Ok(Self {
            at: read_field(value, "at")?,
            step_idx: read_field(value, "step_idx")?,
            action: read_field(value, "action")?,
        })
    }
}

/// Successor-regime trigger (§15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SuccessorTrigger {
    EndOfHorizon,
    AfterFinalHarvest { regen_within_d: u32 },
    MandatorySalvage,
}

impl Canonical for SuccessorTrigger {
    fn to_value(&self) -> Value {
        match self {
            Self::EndOfHorizon => unit_variant("EndOfHorizon"),
            Self::AfterFinalHarvest { regen_within_d } => variant(
                "AfterFinalHarvest",
                obj([("regen_within_d", regen_within_d.to_value())]),
            ),
            Self::MandatorySalvage => unit_variant("MandatorySalvage"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if let Some(s) = value.as_str() {
            return match s {
                "EndOfHorizon" => Ok(Self::EndOfHorizon),
                "MandatorySalvage" => Ok(Self::MandatorySalvage),
                _ => Err(CanonicalError::new(0, "unknown SuccessorTrigger variant")),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid SuccessorTrigger variant"))?;
        match fields[0].0.as_str() {
            "AfterFinalHarvest" => {
                require_fields(&fields[0].1, &["regen_within_d"])?;
                Ok(Self::AfterFinalHarvest {
                    regen_within_d: read_field(&fields[0].1, "regen_within_d")?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown SuccessorTrigger variant")),
        }
    }
}

/// Signed direction tag (§15.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Sign {
    Positive,
    Negative,
    Zero,
}

impl Sign {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Positive => "Positive",
            Self::Negative => "Negative",
            Self::Zero => "Zero",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "Positive" => Some(Self::Positive),
            "Negative" => Some(Self::Negative),
            "Zero" => Some(Self::Zero),
            _ => None,
        }
    }
}

impl Canonical for Sign {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown Sign"))
    }
}

/// Evaluation currency for a regime (§15.4): either a physical currency from §14.4 or an opaque
/// evaluator ID (never naming any §19–§20 value type).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RegimeCurrency {
    Physical(PhysicalCurrency),
    Evaluated { evaluator: EvaluatorId },
}

impl Canonical for RegimeCurrency {
    fn to_value(&self) -> Value {
        match self {
            Self::Physical(c) => variant("Physical", c.to_value()),
            Self::Evaluated { evaluator } => {
                variant("Evaluated", obj([("evaluator", evaluator.to_value())]))
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid RegimeCurrency variant"))?;
        match fields[0].0.as_str() {
            "Physical" => Ok(Self::Physical(PhysicalCurrency::from_value(&fields[0].1)?)),
            "Evaluated" => {
                require_fields(&fields[0].1, &["evaluator"])?;
                Ok(Self::Evaluated {
                    evaluator: read_field(&fields[0].1, "evaluator")?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown RegimeCurrency variant")),
        }
    }
}

/// Regime specification (§15.4, `FMT-REGIME-1`).
///
/// `id` is `Digest32::derive("RegimeId", &p8_without_id)` (`B3D-WP-01a-18`).
#[derive(Clone, Debug, PartialEq)]
pub struct RegimeSpec {
    pub id: RegimeId,
    pub steps: Vec<(Trigger, Action)>,
    pub edition: RuleEditionId,
    pub currency: RegimeCurrency,
    pub continuation: Digest32,
}

impl RegimeSpec {
    /// Compute the canonical [`RegimeId`] strictly excluding `id` (`B3D-WP-01a-18`).
    #[allow(clippy::result_large_err)]
    pub fn compute_id(
        steps: &[(Trigger, Action)],
        edition: &RuleEditionId,
        currency: RegimeCurrency,
        continuation: Digest32,
    ) -> Result<RegimeId, Refusal> {
        let steps_val = Value::Array(
            steps
                .iter()
                .map(|(t, a)| Value::Array(vec![t.to_value(), a.to_value()]))
                .collect(),
        );
        let body = obj([
            ("continuation", continuation.to_value()),
            ("currency", currency.to_value()),
            ("edition", edition.to_value()),
            ("steps", steps_val),
        ]);
        let bytes = canonical::encode(&body).map_err(|_| ref_218("regime.spec.id_encode"))?;
        Ok(RegimeId(Digest32::derive(REGIME_ID_DOMAIN, &bytes)))
    }

    /// Construct a [`RegimeSpec`] with its canonical content-addressed [`RegimeId`].
    #[allow(clippy::result_large_err)]
    pub fn new(
        steps: Vec<(Trigger, Action)>,
        edition: RuleEditionId,
        currency: RegimeCurrency,
        continuation: Digest32,
    ) -> Result<Self, Refusal> {
        let id = Self::compute_id(&steps, &edition, currency, continuation)?;
        Ok(Self {
            id,
            steps,
            edition,
            currency,
            continuation,
        })
    }

    /// Recompute [`RegimeId`] from this spec's fields (ignoring `self.id`).
    #[allow(clippy::result_large_err)]
    pub fn recomputed_id(&self) -> Result<RegimeId, Refusal> {
        Self::compute_id(&self.steps, &self.edition, self.currency, self.continuation)
    }
}

impl Canonical for RegimeSpec {
    fn to_value(&self) -> Value {
        let steps_val = Value::Array(
            self.steps
                .iter()
                .map(|(t, a)| Value::Array(vec![t.to_value(), a.to_value()]))
                .collect(),
        );
        obj([
            ("continuation", self.continuation.to_value()),
            ("currency", self.currency.to_value()),
            ("edition", self.edition.to_value()),
            ("id", self.id.to_value()),
            ("steps", steps_val),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["continuation", "currency", "edition", "id", "steps"])?;
        let steps_arr = value
            .get("steps")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "RegimeSpec.steps must be array"))?;
        let mut steps = Vec::with_capacity(steps_arr.len());
        for entry in steps_arr {
            let pair = entry
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "RegimeSpec step must be [Trigger, Action]"))?;
            let trig = Trigger::from_value(&pair[0])?;
            let act = Action::from_value(&pair[1])?;
            steps.push((trig, act));
        }
        Ok(Self {
            id: read_field(value, "id")?,
            steps,
            edition: read_field(value, "edition")?,
            currency: read_field(value, "currency")?,
            continuation: read_field(value, "continuation")?,
        })
    }
}

/// Admitted legality receipt (§15.4, `INV-REG-1`, `B3D-WP-05b-13`).
///
/// The private `evidence` field ensures external callers cannot forge a receipt without passing
/// [`crate::regime::legality::check`] (or decoding a persisted `FMT-REGIME-1` receipt).
///
/// ```compile_fail
/// use fforest_core::ids::{Digest32, RegimeId};
/// use fforest_core::units::{EvidenceClass, RuleEditionId};
/// use fforest_market::regime::LegalityReceipt;
///
/// let _forged = LegalityReceipt {
///     spec: RegimeId(Digest32([0u8; 32])),
///     edition: RuleEditionId("sim:gulf-south-default:v1".into()),
///     checks: Digest32([0u8; 32]),
///     evidence: EvidenceClass::Assumed,
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalityReceipt {
    pub spec: RegimeId,
    pub edition: RuleEditionId,
    pub checks: Digest32,
    evidence: EvidenceClass,
}

impl LegalityReceipt {
    pub(crate) fn new_admitted(
        spec: RegimeId,
        edition: RuleEditionId,
        checks: Digest32,
        evidence: EvidenceClass,
    ) -> Self {
        Self {
            spec,
            edition,
            checks,
            evidence,
        }
    }

    /// Evidence class of the edition that backed this legality receipt (`EvidenceClass::Assumed`
    /// for synthetic Sim editions per `B3D-WP-05b-13`).
    pub fn evidence(&self) -> EvidenceClass {
        self.evidence.clone()
    }
}

impl Canonical for LegalityReceipt {
    fn to_value(&self) -> Value {
        obj([
            ("checks", self.checks.to_value()),
            ("edition", self.edition.to_value()),
            ("evidence", self.evidence.to_value()),
            ("spec", self.spec.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["checks", "edition", "evidence", "spec"])?;
        Ok(Self {
            spec: read_field(value, "spec")?,
            edition: read_field(value, "edition")?,
            checks: read_field(value, "checks")?,
            evidence: read_field(value, "evidence")?,
        })
    }
}

/// Receipt-gated cash-line admission witness enforcing `INV-REG-1` (`legality_receipt_precedes_cash`):
/// no regime cash line can be constructed without first obtaining a [`LegalityReceipt`].
///
/// ```compile_fail
/// use fforest_core::ids::{Digest32, RegimeId};
/// use fforest_core::time::ForestTime;
/// use fforest_market::regime::{AdmittedRegimeCashLine, Sign};
/// use std::str::FromStr;
///
/// let _forged = AdmittedRegimeCashLine {
///     spec: RegimeId(Digest32([0u8; 32])),
///     receipt_checks: Digest32([0u8; 32]),
///     at: ForestTime::from_str("2030-01-01T00:00:00.000000Z").unwrap(),
///     step_idx: 0,
///     sign: Sign::Positive,
///     label: "unadmitted".into(),
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmittedRegimeCashLine {
    spec: RegimeId,
    receipt_checks: Digest32,
    at: ForestTime,
    step_idx: u8,
    sign: Sign,
    label: String,
}

impl AdmittedRegimeCashLine {
    /// Admit a cash line strictly after legality checking (`INV-REG-1`).
    #[allow(clippy::result_large_err)]
    pub fn admit(
        receipt: &LegalityReceipt,
        at: ForestTime,
        step_idx: u8,
        sign: Sign,
        label: String,
    ) -> Result<Self, Refusal> {
        if label.is_empty() {
            return Err(ref_218("regime.cash_line.empty_label"));
        }
        Ok(Self {
            spec: receipt.spec,
            receipt_checks: receipt.checks,
            at,
            step_idx,
            sign,
            label,
        })
    }

    pub const fn spec(&self) -> RegimeId {
        self.spec
    }

    pub const fn receipt_checks(&self) -> Digest32 {
        self.receipt_checks
    }

    pub const fn at(&self) -> ForestTime {
        self.at
    }

    pub const fn step_idx(&self) -> u8 {
        self.step_idx
    }

    pub const fn sign(&self) -> Sign {
        self.sign
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

/// Persisted `FMT-REGIME-1` column-digest record linking a checked `RegimeSpec`, its
/// `LegalityReceipt` digest, and the compiled `RegimeColumnRef` (`BD-180` / `BD-181`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegimeColumnDigest {
    pub spec: RegimeId,
    pub edition: RuleEditionId,
    pub receipt: Digest32,
    pub column: RegimeColumnRef,
}

impl Canonical for RegimeColumnDigest {
    fn to_value(&self) -> Value {
        obj([
            ("column", self.column.to_value()),
            ("edition", self.edition.to_value()),
            ("receipt", self.receipt.to_value()),
            ("spec", self.spec.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["column", "edition", "receipt", "spec"])?;
        Ok(Self {
            spec: read_field(value, "spec")?,
            edition: read_field(value, "edition")?,
            receipt: read_field(value, "receipt")?,
            column: read_field(value, "column")?,
        })
    }
}

/// Compile-time witness tying S0 [`RuleId`] (`fforest_core::ids::RuleId`, `B3D-WP-05a-73`) into
/// `fforest-market::regime` without redefining it locally.
pub type RegimeRuleId = RuleId;
