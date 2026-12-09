//! Flat §14.4 growth-card DTOs (BD-150 `TreatmentKind` and BD-151 validity/response cards;
//! LEAD DECISION B3D-WP-05a-02).
//!
//! Strictly K0-bound: imports only `fforest-core` and `std::collections::BTreeSet`, never any
//! sibling `fforest-growth` module, so the M2 split to `fforest-cards` (`BD-781`) is a file move
//! (`xtask check-layers`, `FFOREST-REF-524`).

use fforest_core::canonical::{
    self, Canonical, Error, Value, obj, require_fields, unit_variant, variant,
};
use fforest_core::ids::{Digest32, MemberId, SourceRef, SupportRef};
use fforest_core::refusal::{REF_105, REF_109, REF_218, Refusal};
use fforest_core::units::{EvidenceClass, Interval, Known, QtyValue};
use std::collections::BTreeSet;

fn canon_f32(v: f32) -> f32 {
    if v == 0.0 { 0.0 } else { v }
}

fn f32_to_value(v: f32) -> Value {
    f64::from(canon_f32(v)).to_value()
}

fn f32_from_value(value: &Value, label: &str) -> Result<f32, Error> {
    let raw = f64::from_value(value)?;
    if !raw.is_finite() {
        return Err(Error::new(0, format!("{label} must be finite")));
    }
    let narrowed = raw as f32;
    if !narrowed.is_finite() {
        return Err(Error::new(0, format!("{label} overflows f32")));
    }
    Ok(canon_f32(narrowed))
}

fn read_field<T: Canonical>(value: &Value, key: &str) -> Result<T, Error> {
    let field = value
        .get(key)
        .ok_or_else(|| Error::new(0, format!("missing field `{key}`")))?;
    T::from_value(field)
}

fn read_opt<T: Canonical>(value: &Value, key: &str) -> Result<Option<T>, Error> {
    let field = value
        .get(key)
        .ok_or_else(|| Error::new(0, format!("missing field `{key}`")))?;
    if matches!(field, Value::Null) {
        Ok(None)
    } else {
        Ok(Some(T::from_value(field)?))
    }
}

fn opt_to_value<T: Canonical>(opt: &Option<T>) -> Value {
    match opt {
        Some(v) => v.to_value(),
        None => Value::Null,
    }
}

fn read_interval_finite(value: &Value, key: &str) -> Result<Interval, Error> {
    let interval: Interval = read_field(value, key)?;
    if !interval.lo().is_finite() || !interval.hi().is_finite() {
        return Err(Error::new(0, format!("{key} interval must be finite")));
    }
    Ok(interval)
}

fn refusal_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Silvicultural treatment categories (§14.4, BD-150; 8 `FluxAxis::Response` axes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TreatmentKind {
    SitePrep,
    Herbicide,
    FertilizeNP,
    Genetics,
    PlantingDensity,
    Thin,
    Prune,
    FuelTreat,
}

impl TreatmentKind {
    /// All eight treatments in canonical discriminant order (INV-GROW-10).
    pub const ALL: [Self; 8] = [
        Self::SitePrep,
        Self::Herbicide,
        Self::FertilizeNP,
        Self::Genetics,
        Self::PlantingDensity,
        Self::Thin,
        Self::Prune,
        Self::FuelTreat,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SitePrep => "SitePrep",
            Self::Herbicide => "Herbicide",
            Self::FertilizeNP => "FertilizeNP",
            Self::Genetics => "Genetics",
            Self::PlantingDensity => "PlantingDensity",
            Self::Thin => "Thin",
            Self::Prune => "Prune",
            Self::FuelTreat => "FuelTreat",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "SitePrep" => Some(Self::SitePrep),
            "Herbicide" => Some(Self::Herbicide),
            "FertilizeNP" => Some(Self::FertilizeNP),
            "Genetics" => Some(Self::Genetics),
            "PlantingDensity" => Some(Self::PlantingDensity),
            "Thin" => Some(Self::Thin),
            "Prune" => Some(Self::Prune),
            "FuelTreat" => Some(Self::FuelTreat),
            _ => None,
        }
    }
}

impl Canonical for TreatmentKind {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| Error::new(0, "unknown TreatmentKind"))
    }
}

/// Set of admitted climate class labels (§14.4, BD-151).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClimateClassSet(pub BTreeSet<String>);

impl ClimateClassSet {
    pub fn contains(&self, class: &str) -> bool {
        self.0.contains(class)
    }
}

impl Canonical for ClimateClassSet {
    fn to_value(&self) -> Value {
        Value::Array(self.0.iter().map(|s| Value::str(s.as_str())).collect())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let arr = value
            .as_array()
            .ok_or_else(|| Error::new(0, "ClimateClassSet must be an array"))?;
        let mut set = BTreeSet::new();
        let mut prev: Option<&str> = None;
        for item in arr {
            let s = item
                .as_str()
                .ok_or_else(|| Error::new(0, "ClimateClassSet element must be a string"))?;
            if let Some(p) = prev
                && s.as_bytes() <= p.as_bytes()
            {
                return Err(Error::new(
                    0,
                    "ClimateClassSet elements must be strictly sorted and unique",
                ));
            }
            prev = Some(s);
            set.insert(s.to_owned());
        }
        Ok(Self(set))
    }
}

/// Set of admitted silvicultural regime class labels (§14.4, BD-151).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegimeClassSet(pub BTreeSet<String>);

impl RegimeClassSet {
    pub fn contains(&self, class: &str) -> bool {
        self.0.contains(class)
    }
}

impl Canonical for RegimeClassSet {
    fn to_value(&self) -> Value {
        Value::Array(self.0.iter().map(|s| Value::str(s.as_str())).collect())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let arr = value
            .as_array()
            .ok_or_else(|| Error::new(0, "RegimeClassSet must be an array"))?;
        let mut set = BTreeSet::new();
        let mut prev: Option<&str> = None;
        for item in arr {
            let s = item
                .as_str()
                .ok_or_else(|| Error::new(0, "RegimeClassSet element must be a string"))?;
            if let Some(p) = prev
                && s.as_bytes() <= p.as_bytes()
            {
                return Err(Error::new(
                    0,
                    "RegimeClassSet elements must be strictly sorted and unique",
                ));
            }
            prev = Some(s);
            set.insert(s.to_owned());
        }
        Ok(Self(set))
    }
}

/// Effective pre- or post-removal stand basal area and point basal area larger than focal tree
/// (ft²/ac; `ADR-GROW-11`, `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectiveDensity {
    pub ba_ft2_ac: f64,
    pub pbal_ft2_ac: f64,
}

/// Sorted observed 1 ft²/ac cells for `(pre - post effective BA, pre - post effective PBAL)`
/// floored toward negative infinity (§14.4, ADR-GROW-11, OPEN-GROW-17, BD-151).
///
/// An empty `bins` vector leaves every removal out of box (OPEN-GROW-17 default).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseSupport {
    pub bins: Vec<(i32, i32)>,
    pub fit: Digest32,
}

impl ReleaseSupport {
    /// Construct and verify strictly ascending unique `(delta_ba_bin, delta_pbal_bin)` cells.
    #[allow(clippy::result_large_err)]
    pub fn new(bins: Vec<(i32, i32)>, fit: Digest32) -> Result<Self, Refusal> {
        if bins.windows(2).any(|w| w[0] >= w[1]) {
            return Err(refusal_218("growth.cards.release_support.bins_order"));
        }
        Ok(Self { bins, fit })
    }

    /// Empty release support (every removal is out of box; OPEN-GROW-17).
    pub const fn empty(fit: Digest32) -> Self {
        Self {
            bins: Vec::new(),
            fit,
        }
    }

    /// Map pre- and post-removal effective densities to their integer 1 ft²/ac bin,
    /// flooring each difference toward negative infinity. Returns `None` on non-finite or
    /// out-of-`i32`-range differences.
    pub fn floor_cell(pre: EffectiveDensity, post: EffectiveDensity) -> Option<(i32, i32)> {
        let d_ba = pre.ba_ft2_ac - post.ba_ft2_ac;
        let d_pbal = pre.pbal_ft2_ac - post.pbal_ft2_ac;
        if !d_ba.is_finite() || !d_pbal.is_finite() {
            return None;
        }
        let b_ba = d_ba.floor();
        let b_pbal = d_pbal.floor();
        let lo = f64::from(i32::MIN);
        let hi = f64::from(i32::MAX);
        if b_ba < lo || b_ba > hi || b_pbal < lo || b_pbal > hi {
            return None;
        }
        Some((b_ba as i32, b_pbal as i32))
    }

    /// True iff `bins` is non-empty and contains the floored `(ΔBA, ΔPBAL)` cell.
    ///
    /// Uses binary search when `bins` is sorted (the invariant enforced by [`Self::new`] and
    /// [`Canonical::from_value`]). Unsorted manually mutated vectors return `false` rather than
    /// accepting an unvalidated support cell.
    pub fn contains(&self, pre: EffectiveDensity, post: EffectiveDensity) -> bool {
        if self.bins.is_empty() || self.bins.windows(2).any(|w| w[0] >= w[1]) {
            return false;
        }
        let Some(cell) = Self::floor_cell(pre, post) else {
            return false;
        };
        self.bins.binary_search(&cell).is_ok()
    }
}

impl Canonical for ReleaseSupport {
    fn to_value(&self) -> Value {
        let bins = Value::Array(
            self.bins
                .iter()
                .map(|&(ba, pbal)| Value::Array(vec![ba.to_value(), pbal.to_value()]))
                .collect(),
        );
        obj([("bins", bins), ("fit", self.fit.to_value())])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["bins", "fit"])?;
        let raw_bins = value
            .get("bins")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "ReleaseSupport.bins must be an array"))?;
        let mut bins = Vec::with_capacity(raw_bins.len());
        for entry in raw_bins {
            let pair = entry
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| Error::new(0, "ReleaseSupport bin must be a 2-element array"))?;
            bins.push((i32::from_value(&pair[0])?, i32::from_value(&pair[1])?));
        }
        let fit = read_field(value, "fit")?;
        Self::new(bins, fit)
            .map_err(|_| Error::new(0, "ReleaseSupport.bins must be strictly sorted and unique"))
    }
}

/// Stand summary metrics checked against [`GrowthValidity`] (BD-151, B3D-WP-05a-11).
#[derive(Clone, Debug, PartialEq)]
pub struct StandMetrics {
    pub site_index_ft: Known<f32>,
    /// Calendar year of `StandMeta.at` minus earliest live `Planted` or `Natural` cohort year
    /// (`Ingrowth` excluded). `None` when no live `Planted`/`Natural` record is present.
    pub age_y: Option<u16>,
    pub max_dbh_in: f32,
    pub ba_ft2_ac: f64,
    /// App. D.11 Reineke SDI: `TPA * (QMD / 10)^1.605`.
    pub sdi: f64,
    pub regime_class: String,
    pub climate_class: String,
}

/// Specific boundary violated by a [`GrowthValidity`] check (INV-GROW-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BoxEdge {
    SiteIndexUnknown,
    SiteIndex,
    AgeMissing,
    Age,
    DbhMax,
    BasalArea,
    SdiMax,
    RegimeClass,
    ClimateClass,
    ReleaseCell,
}

/// Explicit validity box guarding growth lifts, refits, and response cards (§14.4, INV-GROW-4,
/// ADR-GROW-11, BD-151).
#[derive(Clone, Debug, PartialEq)]
pub struct GrowthValidity {
    pub site_index: Interval,
    pub age_y: Interval,
    pub dbh_in_max: f32,
    pub ba_ft2_ac: Interval,
    pub sdi_max: f32,
    pub release: ReleaseSupport,
    pub regimes: RegimeClassSet,
    pub climate: ClimateClassSet,
    pub support: SupportRef,
}

impl GrowthValidity {
    /// Validate that all numeric bounds are finite and `release.bins` is strictly sorted.
    pub fn validate(&self) -> Result<(), Refusal> {
        let intervals_ok = self.site_index.lo().is_finite()
            && self.site_index.hi().is_finite()
            && self.age_y.lo().is_finite()
            && self.age_y.hi().is_finite()
            && self.ba_ft2_ac.lo().is_finite()
            && self.ba_ft2_ac.hi().is_finite();
        if !intervals_ok
            || !self.dbh_in_max.is_finite()
            || self.dbh_in_max < 0.0
            || !self.sdi_max.is_finite()
            || self.sdi_max < 0.0
        {
            return Err(refusal_218("growth.cards.validity.bounds"));
        }
        if self.release.bins.windows(2).any(|w| w[0] >= w[1]) {
            return Err(refusal_218("growth.cards.validity.release_bins_order"));
        }
        Ok(())
    }

    /// Check all state dimensions in closed-interval / ceiling / set order (INV-GROW-4).
    pub fn state_in_box(&self, m: &StandMetrics) -> Result<(), BoxEdge> {
        let si = match m.site_index_ft {
            Known::Is(v) if v.is_finite() => f64::from(v),
            Known::Is(_) => return Err(BoxEdge::SiteIndex),
            Known::Unknown(_) => return Err(BoxEdge::SiteIndexUnknown),
        };
        if !self.site_index.lo().is_finite()
            || !self.site_index.hi().is_finite()
            || !self.site_index.contains(&si)
        {
            return Err(BoxEdge::SiteIndex);
        }
        let Some(age) = m.age_y else {
            return Err(BoxEdge::AgeMissing);
        };
        let age_f = f64::from(age);
        if !self.age_y.lo().is_finite()
            || !self.age_y.hi().is_finite()
            || !self.age_y.contains(&age_f)
        {
            return Err(BoxEdge::Age);
        }
        if !m.max_dbh_in.is_finite()
            || !self.dbh_in_max.is_finite()
            || m.max_dbh_in > self.dbh_in_max
        {
            return Err(BoxEdge::DbhMax);
        }
        if !m.ba_ft2_ac.is_finite()
            || !self.ba_ft2_ac.lo().is_finite()
            || !self.ba_ft2_ac.hi().is_finite()
            || !self.ba_ft2_ac.contains(&m.ba_ft2_ac)
        {
            return Err(BoxEdge::BasalArea);
        }
        if !m.sdi.is_finite() || !self.sdi_max.is_finite() || m.sdi > f64::from(self.sdi_max) {
            return Err(BoxEdge::SdiMax);
        }
        if !self.regimes.contains(&m.regime_class) {
            return Err(BoxEdge::RegimeClass);
        }
        if !self.climate.contains(&m.climate_class) {
            return Err(BoxEdge::ClimateClass);
        }
        Ok(())
    }

    /// Check joint `(ΔBA, ΔPBAL)` release cell for a removal step (ADR-GROW-11).
    pub fn removal_in_box(
        &self,
        pre: EffectiveDensity,
        post: EffectiveDensity,
    ) -> Result<(), BoxEdge> {
        if self.release.contains(pre, post) {
            Ok(())
        } else {
            Err(BoxEdge::ReleaseCell)
        }
    }
}

impl Canonical for GrowthValidity {
    fn to_value(&self) -> Value {
        obj([
            ("age_y", self.age_y.to_value()),
            ("ba_ft2_ac", self.ba_ft2_ac.to_value()),
            ("climate", self.climate.to_value()),
            ("dbh_in_max", f32_to_value(self.dbh_in_max)),
            ("regimes", self.regimes.to_value()),
            ("release", self.release.to_value()),
            ("sdi_max", f32_to_value(self.sdi_max)),
            ("site_index", self.site_index.to_value()),
            ("support", self.support.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "age_y",
                "ba_ft2_ac",
                "climate",
                "dbh_in_max",
                "regimes",
                "release",
                "sdi_max",
                "site_index",
                "support",
            ],
        )?;
        let out = Self {
            site_index: read_interval_finite(value, "site_index")?,
            age_y: read_interval_finite(value, "age_y")?,
            dbh_in_max: f32_from_value(
                value.get("dbh_in_max").expect("required"),
                "GrowthValidity.dbh_in_max",
            )?,
            ba_ft2_ac: read_interval_finite(value, "ba_ft2_ac")?,
            sdi_max: f32_from_value(
                value.get("sdi_max").expect("required"),
                "GrowthValidity.sdi_max",
            )?,
            release: read_field(value, "release")?,
            regimes: read_field(value, "regimes")?,
            climate: read_field(value, "climate")?,
            support: read_field(value, "support")?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid GrowthValidity bounds"))?;
        Ok(out)
    }
}

/// Causal estimand of a treatment response card (FS-10 no double-counting; §14.4, BD-151).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ResponseTarget {
    TotalEffect,
    ResidualOverReference { ref_model: MemberId },
}

impl Canonical for ResponseTarget {
    fn to_value(&self) -> Value {
        match self {
            Self::TotalEffect => unit_variant("TotalEffect"),
            Self::ResidualOverReference { ref_model } => variant(
                "ResidualOverReference",
                obj([("ref_model", ref_model.to_value())]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if let Some("TotalEffect") = value.as_str() {
            return Ok(Self::TotalEffect);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid ResponseTarget variant"))?;
        match fields[0].0.as_str() {
            "TotalEffect" => Ok(Self::TotalEffect),
            "ResidualOverReference" => {
                require_fields(&fields[0].1, &["ref_model"])?;
                Ok(Self::ResidualOverReference {
                    ref_model: read_field(&fields[0].1, "ref_model")?,
                })
            }
            _ => Err(Error::new(0, "unknown ResponseTarget variant")),
        }
    }
}

/// How multiple active treatments compose (FS-10; §14.4, BD-151).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum InteractionRule {
    JointCalibrated { combo: Vec<TreatmentKind> },
    AdditiveBand,
    UnidentifiedBand,
}

impl Canonical for InteractionRule {
    fn to_value(&self) -> Value {
        match self {
            Self::JointCalibrated { combo } => variant(
                "JointCalibrated",
                obj([(
                    "combo",
                    Value::Array(combo.iter().map(Canonical::to_value).collect()),
                )]),
            ),
            Self::AdditiveBand => unit_variant("AdditiveBand"),
            Self::UnidentifiedBand => unit_variant("UnidentifiedBand"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if let Some(s) = value.as_str() {
            return match s {
                "AdditiveBand" => Ok(Self::AdditiveBand),
                "UnidentifiedBand" => Ok(Self::UnidentifiedBand),
                _ => Err(Error::new(0, "unknown InteractionRule variant")),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid InteractionRule variant"))?;
        match fields[0].0.as_str() {
            "JointCalibrated" => {
                require_fields(&fields[0].1, &["combo"])?;
                let raw = fields[0]
                    .1
                    .get("combo")
                    .and_then(Value::as_array)
                    .ok_or_else(|| Error::new(0, "combo must be an array"))?;
                let combo = raw
                    .iter()
                    .map(TreatmentKind::from_value)
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Self::JointCalibrated { combo })
            }
            "AdditiveBand" => Ok(Self::AdditiveBand),
            "UnidentifiedBand" => Ok(Self::UnidentifiedBand),
            _ => Err(Error::new(0, "unknown InteractionRule variant")),
        }
    }
}

/// Stand-level disaggregation verification metric (INV-GROW-6, B3D-WP-05a-13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StandResponseMetric {
    BaIncrementRatio,
    TopHeightRatio,
    SurvivingTpaRatio,
    SdiMaxRatio,
}

impl StandResponseMetric {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BaIncrementRatio => "BaIncrementRatio",
            Self::TopHeightRatio => "TopHeightRatio",
            Self::SurvivingTpaRatio => "SurvivingTpaRatio",
            Self::SdiMaxRatio => "SdiMaxRatio",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "BaIncrementRatio" => Some(Self::BaIncrementRatio),
            "TopHeightRatio" => Some(Self::TopHeightRatio),
            "SurvivingTpaRatio" => Some(Self::SurvivingTpaRatio),
            "SdiMaxRatio" => Some(Self::SdiMaxRatio),
            _ => None,
        }
    }
}

impl Canonical for StandResponseMetric {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| Error::new(0, "unknown StandResponseMetric"))
    }
}

/// Stand-level treated-over-untreated ratio band when a card was fitted by a stand-level model
/// (INV-GROW-6, B3D-WP-05a-13).
#[derive(Clone, Debug, PartialEq)]
pub struct StandLevelResponse {
    pub metric: StandResponseMetric,
    pub band: Interval,
}

impl Canonical for StandLevelResponse {
    fn to_value(&self) -> Value {
        obj([
            ("band", self.band.to_value()),
            ("metric", self.metric.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["band", "metric"])?;
        Ok(Self {
            metric: read_field(value, "metric")?,
            band: read_interval_finite(value, "band")?,
        })
    }
}

/// Functional shape of a treatment response card (§14.4, BD-151).
#[derive(Clone, Debug, PartialEq)]
pub enum ResponseForm {
    DdsMultiplierPath(Vec<(u16, f32)>),
    HtMultiplierPath(Vec<(u16, f32)>),
    SiteIndexShift(f32),
    SurvivalShift(f32),
    MaxDensityShift(f32),
    WoodQualityShift {
        density_rel: f32,
        taper_rel: f32,
        branch_index: f32,
    },
}

impl ResponseForm {
    /// Expected [`StandResponseMetric`] when a card is fitted at stand level (B3D-WP-05a-13).
    /// `WoodQualityShift` takes `None`.
    pub const fn expected_stand_metric(&self) -> Option<StandResponseMetric> {
        match self {
            Self::DdsMultiplierPath(_) => Some(StandResponseMetric::BaIncrementRatio),
            Self::HtMultiplierPath(_) | Self::SiteIndexShift(_) => {
                Some(StandResponseMetric::TopHeightRatio)
            }
            Self::SurvivalShift(_) => Some(StandResponseMetric::SurvivingTpaRatio),
            Self::MaxDensityShift(_) => Some(StandResponseMetric::SdiMaxRatio),
            Self::WoodQualityShift { .. } => None,
        }
    }

    fn all_finite(&self) -> bool {
        match self {
            Self::DdsMultiplierPath(pts) | Self::HtMultiplierPath(pts) => {
                pts.iter().all(|(_, v)| v.is_finite())
            }
            Self::SiteIndexShift(v) | Self::SurvivalShift(v) | Self::MaxDensityShift(v) => {
                v.is_finite()
            }
            Self::WoodQualityShift {
                density_rel,
                taper_rel,
                branch_index,
            } => density_rel.is_finite() && taper_rel.is_finite() && branch_index.is_finite(),
        }
    }
}

fn path_to_value(pts: &[(u16, f32)]) -> Value {
    Value::Array(
        pts.iter()
            .map(|&(y, m)| Value::Array(vec![y.to_value(), f32_to_value(m)]))
            .collect(),
    )
}

fn path_from_value(value: &Value, label: &str) -> Result<Vec<(u16, f32)>, Error> {
    let arr = value
        .as_array()
        .ok_or_else(|| Error::new(0, format!("{label} must be an array")))?;
    let mut out = Vec::with_capacity(arr.len());
    for entry in arr {
        let pair = entry
            .as_array()
            .filter(|a| a.len() == 2)
            .ok_or_else(|| Error::new(0, format!("{label} point must be a 2-element array")))?;
        out.push((
            u16::from_value(&pair[0])?,
            f32_from_value(&pair[1], label)?,
        ));
    }
    Ok(out)
}

impl Canonical for ResponseForm {
    fn to_value(&self) -> Value {
        match self {
            Self::DdsMultiplierPath(pts) => variant("DdsMultiplierPath", path_to_value(pts)),
            Self::HtMultiplierPath(pts) => variant("HtMultiplierPath", path_to_value(pts)),
            Self::SiteIndexShift(v) => variant("SiteIndexShift", f32_to_value(*v)),
            Self::SurvivalShift(v) => variant("SurvivalShift", f32_to_value(*v)),
            Self::MaxDensityShift(v) => variant("MaxDensityShift", f32_to_value(*v)),
            Self::WoodQualityShift {
                density_rel,
                taper_rel,
                branch_index,
            } => variant(
                "WoodQualityShift",
                obj([
                    ("branch_index", f32_to_value(*branch_index)),
                    ("density_rel", f32_to_value(*density_rel)),
                    ("taper_rel", f32_to_value(*taper_rel)),
                ]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid ResponseForm variant"))?;
        let payload = &fields[0].1;
        match fields[0].0.as_str() {
            "DdsMultiplierPath" => Ok(Self::DdsMultiplierPath(path_from_value(
                payload,
                "DdsMultiplierPath",
            )?)),
            "HtMultiplierPath" => Ok(Self::HtMultiplierPath(path_from_value(
                payload,
                "HtMultiplierPath",
            )?)),
            "SiteIndexShift" => Ok(Self::SiteIndexShift(f32_from_value(
                payload,
                "SiteIndexShift",
            )?)),
            "SurvivalShift" => Ok(Self::SurvivalShift(f32_from_value(
                payload,
                "SurvivalShift",
            )?)),
            "MaxDensityShift" => Ok(Self::MaxDensityShift(f32_from_value(
                payload,
                "MaxDensityShift",
            )?)),
            "WoodQualityShift" => {
                require_fields(payload, &["branch_index", "density_rel", "taper_rel"])?;
                Ok(Self::WoodQualityShift {
                    density_rel: f32_from_value(
                        payload.get("density_rel").expect("required"),
                        "density_rel",
                    )?,
                    taper_rel: f32_from_value(
                        payload.get("taper_rel").expect("required"),
                        "taper_rel",
                    )?,
                    branch_index: f32_from_value(
                        payload.get("branch_index").expect("required"),
                        "branch_index",
                    )?,
                })
            }
            _ => Err(Error::new(0, "unknown ResponseForm variant")),
        }
    }
}

/// Treatment response card data DTO (§14.4, FS-10, INV-GROW-6, BD-151).
#[derive(Clone, Debug, PartialEq)]
pub struct ResponseCard {
    pub treatment: TreatmentKind,
    pub target: ResponseTarget,
    pub dose: Option<QtyValue>,
    pub interaction: InteractionRule,
    pub form: ResponseForm,
    pub band: Interval,
    pub duration_y: u16,
    pub quality_cov: Option<Digest32>,
    pub validity: GrowthValidity,
    pub source: SourceRef,
    pub evidence: EvidenceClass,
    pub stand_level: Option<StandLevelResponse>,
}

impl ResponseCard {
    /// Validate construction invariants (B3D-WP-05a-13 metric pairing, finite parameters/bounds),
    /// refusing `FFOREST-REF-218` (exit 8) on any mismatch.
    #[allow(clippy::too_many_arguments, clippy::result_large_err)]
    pub fn new(
        treatment: TreatmentKind,
        target: ResponseTarget,
        dose: Option<QtyValue>,
        interaction: InteractionRule,
        form: ResponseForm,
        band: Interval,
        duration_y: u16,
        quality_cov: Option<Digest32>,
        validity: GrowthValidity,
        source: SourceRef,
        evidence: EvidenceClass,
        stand_level: Option<StandLevelResponse>,
    ) -> Result<Self, Refusal> {
        let card = Self {
            treatment,
            target,
            dose,
            interaction,
            form,
            band,
            duration_y,
            quality_cov,
            validity,
            source,
            evidence,
            stand_level,
        };
        card.validate()?;
        Ok(card)
    }

    /// Validate all structural invariants of this response card (`FFOREST-REF-218`).
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        if !self.form.all_finite() || !self.band.lo().is_finite() || !self.band.hi().is_finite() {
            return Err(refusal_218("growth.cards.response_card.nonfinite"));
        }
        if let Some(ref dose) = self.dose
            && !dose.v.is_finite()
        {
            return Err(refusal_218("growth.cards.response_card.dose_nonfinite"));
        }
        self.validity.validate()?;
        if let Some(ref sl) = self.stand_level {
            if !sl.band.lo().is_finite() || !sl.band.hi().is_finite() {
                return Err(refusal_218(
                    "growth.cards.response_card.stand_level_nonfinite",
                ));
            }
            match self.form.expected_stand_metric() {
                Some(expected) if sl.metric == expected => {}
                _ => {
                    return Err(refusal_218(
                        "growth.cards.response_card.stand_level_metric_mismatch",
                    ));
                }
            }
        }
        Ok(())
    }

    /// Verify that a supplied dose uses the card's declared dose unit without converting it
    /// (B3D-WP-05a-03). Refuses `FFOREST-REF-109` on unit mismatch or absent card dose unit,
    /// `FFOREST-REF-105` on basis mismatch, and `FFOREST-REF-218` on non-finite values.
    #[allow(clippy::result_large_err)]
    pub fn check_dose(&self, dose: &QtyValue) -> Result<(), Refusal> {
        if !dose.v.is_finite() {
            return Err(refusal_218("growth.cards.response_card.dose_nonfinite"));
        }
        let Some(ref declared) = self.dose else {
            return Err(Refusal::at(REF_109, "growth.cards.response_card.dose_undeclared")
                .expect("registered REF_109"));
        };
        if dose.unit != declared.unit {
            return Err(Refusal::at(REF_109, "growth.cards.response_card.dose_unit_mismatch")
                .expect("registered REF_109"));
        }
        if dose.bases != declared.bases {
            return Err(Refusal::at(REF_105, "growth.cards.response_card.dose_basis_mismatch")
                .expect("registered REF_105"));
        }
        Ok(())
    }

    /// Encode this response card to canonical P-8 JSON bytes.
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::to_bytes(self)
    }

    /// Decode and validate a response card from canonical P-8 JSON bytes (`FFOREST-REF-218`).
    #[allow(clippy::result_large_err)]
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        canonical::from_bytes(bytes)
            .map_err(|_| refusal_218("growth.cards.response_card.decode"))
    }
}

impl Canonical for ResponseCard {
    fn to_value(&self) -> Value {
        obj([
            ("band", self.band.to_value()),
            ("dose", opt_to_value(&self.dose)),
            ("duration_y", self.duration_y.to_value()),
            ("evidence", self.evidence.to_value()),
            ("form", self.form.to_value()),
            ("interaction", self.interaction.to_value()),
            ("quality_cov", opt_to_value(&self.quality_cov)),
            ("source", self.source.to_value()),
            ("stand_level", opt_to_value(&self.stand_level)),
            ("target", self.target.to_value()),
            ("treatment", self.treatment.to_value()),
            ("validity", self.validity.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "band",
                "dose",
                "duration_y",
                "evidence",
                "form",
                "interaction",
                "quality_cov",
                "source",
                "stand_level",
                "target",
                "treatment",
                "validity",
            ],
        )?;
        let card = Self {
            treatment: read_field(value, "treatment")?,
            target: read_field(value, "target")?,
            dose: read_opt(value, "dose")?,
            interaction: read_field(value, "interaction")?,
            form: read_field(value, "form")?,
            band: read_interval_finite(value, "band")?,
            duration_y: read_field(value, "duration_y")?,
            quality_cov: read_opt(value, "quality_cov")?,
            validity: read_field(value, "validity")?,
            source: read_field(value, "source")?,
            evidence: read_field(value, "evidence")?,
            stand_level: read_opt(value, "stand_level")?,
        };
        card.validate()
            .map_err(|_| Error::new(0, "invalid ResponseCard"))?;
        Ok(card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::units::{BasisSet, MeasUnit};

    fn sample_validity() -> GrowthValidity {
        let fit = Digest32::derive("test/release-fit", b"sample");
        let support = SupportRef(Digest32::derive("test/support", b"sample"));
        GrowthValidity {
            site_index: Interval::new(50.0, 90.0).unwrap(),
            age_y: Interval::new(5.0, 60.0).unwrap(),
            dbh_in_max: 28.0,
            ba_ft2_ac: Interval::new(40.0, 180.0).unwrap(),
            sdi_max: 450.0,
            release: ReleaseSupport::new(vec![(10, 5), (12, -1)], fit).unwrap(),
            regimes: RegimeClassSet(BTreeSet::from(["planted-pine".to_owned()])),
            climate: ClimateClassSet(BTreeSet::from(["gulf-coastal-plain".to_owned()])),
            support,
        }
    }

    #[test]
    fn growth_validity_flat_dto() {
        let v = sample_validity();
        let bytes = canonical::to_bytes(&v).unwrap();
        let decoded: GrowthValidity = canonical::from_bytes(&bytes).unwrap();
        assert_eq!(decoded, v);

        let card = ResponseCard::new(
            TreatmentKind::FertilizeNP,
            ResponseTarget::ResidualOverReference {
                ref_model: MemberId::new("fvs-sn-lift").unwrap(),
            },
            Some(QtyValue {
                v: 200.0,
                unit: MeasUnit(101),
                bases: BasisSet::new(),
            }),
            InteractionRule::JointCalibrated {
                combo: vec![TreatmentKind::FertilizeNP, TreatmentKind::Herbicide],
            },
            ResponseForm::DdsMultiplierPath(vec![(1, 1.25), (5, 1.10)]),
            Interval::new(1.05, 1.40).unwrap(),
            8,
            Some(Digest32::derive("test/qcov", b"sample")),
            v,
            SourceRef(Digest32::derive("test/source", b"sample")),
            EvidenceClass::ModelledCalibrated,
            Some(StandLevelResponse {
                metric: StandResponseMetric::BaIncrementRatio,
                band: Interval::new(1.10, 1.35).unwrap(),
            }),
        )
        .unwrap();
        let cbytes = card.to_p8_bytes().unwrap();
        assert_eq!(ResponseCard::from_p8_bytes(&cbytes).unwrap(), card);
    }

    #[test]
    fn stand_level_metric_matches_form() {
        let legal = [
            (
                ResponseForm::DdsMultiplierPath(vec![(1, 1.1)]),
                Some(StandResponseMetric::BaIncrementRatio),
            ),
            (
                ResponseForm::HtMultiplierPath(vec![(1, 1.05)]),
                Some(StandResponseMetric::TopHeightRatio),
            ),
            (
                ResponseForm::SiteIndexShift(3.5),
                Some(StandResponseMetric::TopHeightRatio),
            ),
            (
                ResponseForm::SurvivalShift(0.02),
                Some(StandResponseMetric::SurvivingTpaRatio),
            ),
            (
                ResponseForm::MaxDensityShift(15.0),
                Some(StandResponseMetric::SdiMaxRatio),
            ),
            (
                ResponseForm::WoodQualityShift {
                    density_rel: 0.98,
                    taper_rel: 1.01,
                    branch_index: 1.05,
                },
                None,
            ),
        ];
        for (form, metric) in legal {
            let sl = metric.map(|m| StandLevelResponse {
                metric: m,
                band: Interval::new(0.9, 1.2).unwrap(),
            });
            ResponseCard::new(
                TreatmentKind::FertilizeNP,
                ResponseTarget::TotalEffect,
                None,
                InteractionRule::AdditiveBand,
                form,
                Interval::new(0.9, 1.2).unwrap(),
                5,
                None,
                sample_validity(),
                SourceRef(Digest32::derive("test/src", b"ok")),
                EvidenceClass::ModelledCalibrated,
                sl,
            )
            .expect("legal (form, metric) pair");
        }

        // DdsMultiplierPath with TopHeightRatio refuses 218.
        let bad_dds = ResponseCard::new(
            TreatmentKind::FertilizeNP,
            ResponseTarget::TotalEffect,
            None,
            InteractionRule::AdditiveBand,
            ResponseForm::DdsMultiplierPath(vec![(1, 1.1)]),
            Interval::new(1.0, 1.2).unwrap(),
            5,
            None,
            sample_validity(),
            SourceRef(Digest32::derive("test/src", b"bad1")),
            EvidenceClass::ModelledCalibrated,
            Some(StandLevelResponse {
                metric: StandResponseMetric::TopHeightRatio,
                band: Interval::new(1.0, 1.2).unwrap(),
            }),
        )
        .unwrap_err();
        assert_eq!(bad_dds.code(), REF_218);
        assert_eq!(bad_dds.exit().0, 8);

        // WoodQualityShift with Some(..) refuses 218.
        let bad_wq = ResponseCard::new(
            TreatmentKind::Prune,
            ResponseTarget::TotalEffect,
            None,
            InteractionRule::UnidentifiedBand,
            ResponseForm::WoodQualityShift {
                density_rel: 1.02,
                taper_rel: 1.0,
                branch_index: 0.85,
            },
            Interval::new(0.8, 1.1).unwrap(),
            10,
            None,
            sample_validity(),
            SourceRef(Digest32::derive("test/src", b"bad2")),
            EvidenceClass::ModelledCalibrated,
            Some(StandLevelResponse {
                metric: StandResponseMetric::BaIncrementRatio,
                band: Interval::new(0.95, 1.05).unwrap(),
            }),
        )
        .unwrap_err();
        assert_eq!(bad_wq.code(), REF_218);
        assert_eq!(bad_wq.exit().0, 8);
    }

    #[test]
    fn response_card_dose_other_unit_109() {
        let lb_per_ac = MeasUnit(1001);
        let kg_per_ha = MeasUnit(1002);
        let card = ResponseCard::new(
            TreatmentKind::FertilizeNP,
            ResponseTarget::TotalEffect,
            Some(QtyValue {
                v: 200.0,
                unit: lb_per_ac,
                bases: BasisSet::new(),
            }),
            InteractionRule::AdditiveBand,
            ResponseForm::DdsMultiplierPath(vec![(1, 1.2)]),
            Interval::new(1.05, 1.35).unwrap(),
            8,
            None,
            sample_validity(),
            SourceRef(Digest32::derive("test/src", b"dose")),
            EvidenceClass::ModelledCalibrated,
            None,
        )
        .unwrap();
        let same_unit = QtyValue {
            v: 150.0,
            unit: lb_per_ac,
            bases: BasisSet::new(),
        };
        assert!(card.check_dose(&same_unit).is_ok());

        let other_unit = QtyValue {
            v: 224.17,
            unit: kg_per_ha,
            bases: BasisSet::new(),
        };
        let err = card.check_dose(&other_unit).unwrap_err();
        assert_eq!(err.code(), REF_109);
        assert_eq!(err.exit().0, 3);
    }
}
