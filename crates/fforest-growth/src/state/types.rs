//! Additional §14.4 growth-state DTOs, aliases, and validation rules (BD-150; B3D-LEAD-21e,
//! B3D-WP-05a-01, -06, -07, -66, -100).

use super::slab::{PackedOrigin, TreeOrigin};
use crate::cards::TreatmentKind;
use fforest_core::canonical::{
    self, Canonical, Error, Value, obj, require_fields, unit_variant, variant,
};
use fforest_core::data_contract::{
    DbhProtocol, EcoUnitCode, FvsSnEcoUnit, PackedDamage, SpeciesCode,
};
use fforest_core::ids::{CardRef, ClaimRef, ClimateDrawRef, Digest32, RealizationIdx, StandId};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{Known, QtyValue, Ratio, UnknownWhy};
use std::cmp::Ordering;
use std::fmt;

/// Vacant-slot sentinel `rec_id` (`B3D-WP-05a-07`). Only appears after all live records in a slice.
pub const VACANT_REC_ID: u32 = u32::MAX;
/// Maximum valid cohort-batch `rec_id` (`(year - 1900) * 2^16 + i`, `year - 1900 <= 0x3FFF`;
/// `B3D-WP-05a-07`). Strictly below [`VACANT_REC_ID`].
pub const MAX_REC_ID: u32 = 0x3FFF_FFFF;
/// Maximum number of records in a single entry-year batch (`2^16 = 65_536`).
pub const MAX_BATCH_SIZE: usize = 65_536;
/// Base year for `PackedOrigin` and `rec_id_for` (`1900..=18283`).
pub const ORIGIN_BASE_YEAR: u16 = 1900;
/// Maximum encodable calendar year (`1900 + 0x3FFF = 18283`).
pub const ORIGIN_MAX_YEAR: u16 = 1900 + 0x3FFF;

/// Default trailing vacant capacity per stand slice: `max(1, floor(live / 8))`
/// (`B3D-WP-05a-07`: 80 -> 10, 3 -> 1, 0 -> 1).
pub const fn default_slack(live: usize) -> usize {
    let eighth = live / 8;
    if eighth == 0 { 1 } else { eighth }
}

/// Stateless logical record identifier rule (`B3D-WP-05a-07`):
/// `rec_id = (year - 1900) * 2^16 + i`, where `year` is in `1900..=18283` and `i` is the 0-based
/// index in that year's canonically sorted batch.
pub fn rec_id_for(year: u16, i: u16) -> Result<u32, StateError> {
    if !(ORIGIN_BASE_YEAR..=ORIGIN_MAX_YEAR).contains(&year) {
        return Err(StateError::YearOutOfRange(year));
    }
    let y = u32::from(year - ORIGIN_BASE_YEAR);
    let id = (y << 16) | u32::from(i);
    debug_assert!(id <= MAX_REC_ID);
    Ok(id)
}

/// Checked variant accepting a `usize` batch index, rejecting batches with `> 65_536` records
/// (`B3D-WP-05a-07`).
pub fn rec_id_for_index(year: u16, i: usize) -> Result<u32, StateError> {
    let idx = u16::try_from(i).map_err(|_| StateError::BatchTooLarge(i + 1))?;
    rec_id_for(year, idx)
}

/// Packed defect code (`2 B`; meaning supplied by the defect card; §14.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackedDefect(pub u16);

/// Named growth-model variant identifier (§14.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Variant(pub String);

impl Canonical for Variant {
    fn to_value(&self) -> Value {
        Value::str(self.0.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        value
            .as_str()
            .filter(|s| !s.is_empty())
            .map(|s| Self(s.to_owned()))
            .ok_or_else(|| Error::new(0, "Variant must be a non-empty string"))
    }
}

/// 32-byte seed root for keyed Philox streams (§14.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SeedRoot(pub [u8; 32]);

impl Canonical for SeedRoot {
    fn to_value(&self) -> Value {
        canonical::hex_bytes(&self.0)
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let bytes = canonical::read_hex_bytes(value)?;
        let arr: [u8; 32] = bytes
            .try_into()
            .map_err(|_| Error::new(0, "SeedRoot requires 32 bytes"))?;
        Ok(Self(arr))
    }
}

pub type FormSpecHash = Digest32;
pub type PopEvalHash = Digest32;
pub type EvalSetHash = Digest32;
pub type Weight = Ratio;
pub type SealedMemberHash = Digest32;
pub type ContentHash = Digest32;

/// Canonical tree-list key in `(r, j, stand)` order, comparing `stand` by raw UTF-8 bytes
/// (`"a10" < "a9"`; INV-GROW-17, BD-150).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ListKey {
    pub r: RealizationIdx,
    pub j: u8,
    pub stand: StandId,
}

impl Ord for ListKey {
    fn cmp(&self, other: &Self) -> Ordering {
        self.r
            .0
            .cmp(&other.r.0)
            .then_with(|| self.j.cmp(&other.j))
            .then_with(|| self.stand.as_str().as_bytes().cmp(other.stand.as_str().as_bytes()))
    }
}

impl PartialOrd for ListKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// SoA buffer of new or input tree records, merged into a `WorldTreeSlab` by `rebuild`
/// (§14.4, ADR-GROW-12, BD-150).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordStage {
    pub rec_id: Vec<u32>,
    pub species: Vec<SpeciesCode>,
    pub origin: Vec<PackedOrigin>,
    pub dbh_in: Vec<f32>,
    pub ht_ft: Vec<f32>,
    pub tpa: Vec<f32>,
    pub cr_pct: Vec<u8>,
    pub defect: Vec<PackedDefect>,
    pub damage: Vec<PackedDamage>,
}

/// One typed tree record appended to a [`RecordStage`] (`INV-UNIT-1`, §14.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StagedRecord {
    pub rec_id: u32,
    pub species: SpeciesCode,
    pub origin: PackedOrigin,
    pub dbh_in: f32,
    pub ht_ft: f32,
    pub tpa: f32,
    pub cr_pct: u8,
    pub defect: PackedDefect,
    pub damage: PackedDamage,
}

impl RecordStage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(n: usize) -> Self {
        Self {
            rec_id: Vec::with_capacity(n),
            species: Vec::with_capacity(n),
            origin: Vec::with_capacity(n),
            dbh_in: Vec::with_capacity(n),
            ht_ft: Vec::with_capacity(n),
            tpa: Vec::with_capacity(n),
            cr_pct: Vec::with_capacity(n),
            defect: Vec::with_capacity(n),
            damage: Vec::with_capacity(n),
        }
    }

    pub fn len(&self) -> usize {
        self.rec_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rec_id.is_empty()
    }

    pub fn columns_aligned(&self) -> bool {
        let n = self.rec_id.len();
        self.species.len() == n
            && self.origin.len() == n
            && self.dbh_in.len() == n
            && self.ht_ft.len() == n
            && self.tpa.len() == n
            && self.cr_pct.len() == n
            && self.defect.len() == n
            && self.damage.len() == n
    }

    pub fn push(&mut self, record: StagedRecord) {
        self.rec_id.push(record.rec_id);
        self.species.push(record.species);
        self.origin.push(record.origin);
        self.dbh_in.push(record.dbh_in);
        self.ht_ft.push(record.ht_ft);
        self.tpa.push(record.tpa);
        self.cr_pct.push(record.cr_pct);
        self.defect.push(record.defect);
        self.damage.push(record.damage);
    }

    /// Sort staged records into canonical entry-batch order `(origin tag, cohort year, species,
    /// dbh_in bits)` and assign fresh `rec_id_for_index(year, i)` identifiers (`B3D-WP-05a-07`).
    pub fn assign_batch_rec_ids(&mut self, year: u16) -> Result<(), StateError> {
        if !self.columns_aligned() {
            return Err(StateError::ColumnLengthMismatch);
        }
        let n = self.len();
        if n > MAX_BATCH_SIZE {
            return Err(StateError::BatchTooLarge(n));
        }
        if !(ORIGIN_BASE_YEAR..=ORIGIN_MAX_YEAR).contains(&year) {
            return Err(StateError::YearOutOfRange(year));
        }
        for i in 0..n {
            for (field, v) in [
                ("dbh_in", self.dbh_in[i]),
                ("ht_ft", self.ht_ft[i]),
                ("tpa", self.tpa[i]),
            ] {
                if !v.is_finite() {
                    return Err(StateError::NonFiniteValue {
                        list: 0,
                        rec_id: self.rec_id[i],
                        field,
                    });
                }
                if v < 0.0 {
                    return Err(StateError::NegativeValue {
                        list: 0,
                        rec_id: self.rec_id[i],
                        field,
                    });
                }
            }
            if self.cr_pct[i] > 100 {
                return Err(StateError::InvalidCrownRatio {
                    list: 0,
                    rec_id: self.rec_id[i],
                    cr_pct: self.cr_pct[i],
                });
            }
            if self.origin[i].tag_bits() == 3 {
                return Err(StateError::InvalidOriginTag(self.origin[i].raw()));
            }
        }
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&i| {
            let dbh = canon_f32(self.dbh_in[i]);
            (
                self.origin[i].tag_bits(),
                self.origin[i].cohort(),
                self.species[i].0,
                dbh.to_bits(),
            )
        });
        let mut sorted = Self::with_capacity(n);
        for (pos, idx) in order.into_iter().enumerate() {
            let id = rec_id_for_index(year, pos)?;
            sorted.push(StagedRecord {
                rec_id: id,
                species: self.species[idx],
                origin: self.origin[idx],
                dbh_in: canon_f32(self.dbh_in[idx]),
                ht_ft: canon_f32(self.ht_ft[idx]),
                tpa: canon_f32(self.tpa[idx]),
                cr_pct: self.cr_pct[idx],
                defect: self.defect[idx],
                damage: self.damage[idx],
            });
        }
        *self = sorted;
        Ok(())
    }

    pub fn clear(&mut self) {
        self.rec_id.clear();
        self.species.clear();
        self.origin.clear();
        self.dbh_in.clear();
        self.ht_ft.clear();
        self.tpa.clear();
        self.cr_pct.clear();
        self.defect.clear();
        self.damage.clear();
    }
}

/// Typed validation errors for `BD-150` `WorldTreeSlab` / `rec_id_for` / `Period` helpers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateError {
    NonCanonicalListOrder {
        prev: ListKey,
        next: ListKey,
    },
    DuplicateListKey(ListKey),
    NonCanonicalRecordOrder {
        list: usize,
        prev: u32,
        next: u32,
    },
    DuplicateRecordId {
        list: usize,
        rec_id: u32,
    },
    ReservedVacantRecId {
        list: usize,
    },
    ColumnLengthMismatch,
    NonFiniteValue {
        list: usize,
        rec_id: u32,
        field: &'static str,
    },
    NegativeValue {
        list: usize,
        rec_id: u32,
        field: &'static str,
    },
    InvalidCrownRatio {
        list: usize,
        rec_id: u32,
        cr_pct: u8,
    },
    InvalidOriginTag(u16),
    BatchTooLarge(usize),
    YearOutOfRange(u16),
    InvalidPeriodYears(u8),
    UnknownListIndex(u32),
    RecordCountOverflow,
}

impl StateError {
    /// Convert any structural state violation into catalogue-backed `FFOREST-REF-218` (exit 8).
    pub fn to_refusal(&self) -> Refusal {
        let loc = match self {
            Self::NonCanonicalListOrder { .. } => "growth.state.list_order",
            Self::DuplicateListKey(_) => "growth.state.duplicate_list",
            Self::NonCanonicalRecordOrder { .. } => "growth.state.record_order",
            Self::DuplicateRecordId { .. } => "growth.state.duplicate_record",
            Self::ReservedVacantRecId { .. } => "growth.state.reserved_rec_id",
            Self::ColumnLengthMismatch => "growth.state.column_lengths",
            Self::NonFiniteValue { .. } => "growth.state.nonfinite",
            Self::NegativeValue { .. } => "growth.state.negative",
            Self::InvalidCrownRatio { .. } => "growth.state.crown_ratio",
            Self::InvalidOriginTag(_) => "growth.state.origin_tag",
            Self::BatchTooLarge(_) => "growth.state.batch_size",
            Self::YearOutOfRange(_) => "growth.state.year_range",
            Self::InvalidPeriodYears(_) => "growth.state.period_years",
            Self::UnknownListIndex(_) => "growth.state.list_index",
            Self::RecordCountOverflow => "growth.state.record_overflow",
        };
        Refusal::at(REF_218, loc).expect("registered REF_218")
    }
}

impl fmt::Display for StateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for StateError {}

/// Planting stock class (moved from §15.4 K2 into K1 `fforest-growth::state` per
/// `B3D-LEAD-21e` so `TreatmentHistory` and `PlantingSpec` stay layer-clean).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StockClass {
    BareRootOpenPollinated,
    BareRootCmc,
    ContainerizedVarietal,
    NaturalSeedling,
}

impl StockClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BareRootOpenPollinated => "BareRootOpenPollinated",
            Self::BareRootCmc => "BareRootCmc",
            Self::ContainerizedVarietal => "ContainerizedVarietal",
            Self::NaturalSeedling => "NaturalSeedling",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "BareRootOpenPollinated" => Some(Self::BareRootOpenPollinated),
            "BareRootCmc" => Some(Self::BareRootCmc),
            "ContainerizedVarietal" => Some(Self::ContainerizedVarietal),
            "NaturalSeedling" => Some(Self::NaturalSeedling),
            _ => None,
        }
    }
}

impl Canonical for StockClass {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| Error::new(0, "unknown StockClass"))
    }
}

/// One stand treatment history entry (`B3D-LEAD-21e`).
pub type TreatmentHistoryEntry = (
    ForestTime,
    TreatmentKind,
    Option<QtyValue>,
    Option<(SpeciesCode, StockClass)>,
);

/// Ordered stand treatment history (`B3D-LEAD-21e`).
///
/// The fourth tuple element `Option<(SpeciesCode, StockClass)>` may be `Some(..)` **only** when
/// the `TreatmentKind` is `TreatmentKind::PlantingDensity`; any other kind with `Some(..)`
/// refuses `FFOREST-REF-218` at construction and at decode.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreatmentHistory(pub Vec<TreatmentHistoryEntry>);

impl TreatmentHistory {
    /// Construct and validate all entries (`FFOREST-REF-218` on `Some` stock for non-planting).
    #[allow(clippy::result_large_err)]
    pub fn new(entries: Vec<TreatmentHistoryEntry>) -> Result<Self, Refusal> {
        let hist = Self(entries);
        hist.validate()?;
        Ok(hist)
    }

    /// Push a validated entry (`FFOREST-REF-218` if stock is supplied for non-planting or dose
    /// is non-finite).
    #[allow(clippy::result_large_err)]
    pub fn push(&mut self, entry: TreatmentHistoryEntry) -> Result<(), Refusal> {
        validate_history_entry(&entry)?;
        self.0.push(entry);
        Ok(())
    }

    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        for entry in &self.0 {
            validate_history_entry(entry)?;
        }
        Ok(())
    }
}

#[allow(clippy::result_large_err)]
fn validate_history_entry(entry: &TreatmentHistoryEntry) -> Result<(), Refusal> {
    if let Some(ref dose) = entry.2
        && !dose.v.is_finite()
    {
        return Err(
            Refusal::at(REF_218, "growth.state.treatment_history.dose_nonfinite")
                .expect("registered REF_218"),
        );
    }
    if entry.3.is_some() && entry.1 != TreatmentKind::PlantingDensity {
        return Err(
            Refusal::at(REF_218, "growth.state.treatment_history.stock_on_non_plant")
                .expect("registered REF_218"),
        );
    }
    Ok(())
}

impl Canonical for TreatmentHistory {
    fn to_value(&self) -> Value {
        let rows = self
            .0
            .iter()
            .map(|(at, kind, dose, planting)| {
                let dose_v = match dose {
                    Some(q) => q.to_value(),
                    None => Value::Null,
                };
                let plant_v = match planting {
                    Some((sp, sc)) => Value::Array(vec![sp.to_value(), sc.to_value()]),
                    None => Value::Null,
                };
                Value::Array(vec![at.to_value(), kind.to_value(), dose_v, plant_v])
            })
            .collect();
        Value::Array(rows)
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let arr = value
            .as_array()
            .ok_or_else(|| Error::new(0, "TreatmentHistory must be an array"))?;
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            let tuple = item
                .as_array()
                .filter(|t| t.len() == 4)
                .ok_or_else(|| Error::new(0, "TreatmentHistory entry must have 4 elements"))?;
            let at = ForestTime::from_value(&tuple[0])?;
            let kind = TreatmentKind::from_value(&tuple[1])?;
            let dose = if matches!(tuple[2], Value::Null) {
                None
            } else {
                Some(QtyValue::from_value(&tuple[2])?)
            };
            let planting = if matches!(tuple[3], Value::Null) {
                None
            } else {
                let pair = tuple[3]
                    .as_array()
                    .filter(|p| p.len() == 2)
                    .ok_or_else(|| Error::new(0, "planting element must be [species, stock]"))?;
                Some((
                    SpeciesCode::from_value(&pair[0])?,
                    StockClass::from_value(&pair[1])?,
                ))
            };
            out.push((at, kind, dose, planting));
        }
        Self::new(out).map_err(|_| {
            Error::new(
                0,
                "TreatmentHistory stock element requires TreatmentKind::PlantingDensity",
            )
        })
    }
}

/// Stand site draw attached to [`StandMeta`] (§14.4; `B3D-WP-05a-66`, `B3D-WP-05a-100`).
/// Re-exported from `fforest-growth::families`.
#[derive(Clone, Debug, PartialEq)]
pub struct SiteDraw {
    pub site_index: ClaimRef,
    pub site_index_ft: Known<f32>,
    pub slope_permille: u16,
    pub slope_cos_aspect_permille: i16,
    pub slope_sin_aspect_permille: i16,
    pub eco_unit: Known<EcoUnitCode>,
    pub fvs_sn_eco_unit: Known<FvsSnEcoUnit>,
}

fn known_f32_to_value(k: &Known<f32>) -> Value {
    match k {
        Known::Is(v) => variant("Is", f64::from(canon_f32(*v)).to_value()),
        Known::Unknown(why) => variant("Unknown", why.to_value()),
    }
}

fn known_f32_from_value(value: &Value) -> Result<Known<f32>, Error> {
    let fields = value
        .as_object()
        .filter(|f| f.len() == 1)
        .ok_or_else(|| Error::new(0, "Known<f32> needs one variant"))?;
    match fields[0].0.as_str() {
        "Is" => {
            let v = f64::from_value(&fields[0].1)?;
            if !v.is_finite() {
                return Err(Error::new(0, "site_index_ft must be finite"));
            }
            let f = v as f32;
            if !f.is_finite() {
                return Err(Error::new(0, "site_index_ft overflows f32"));
            }
            Ok(Known::Is(canon_f32(f)))
        }
        "Unknown" => Ok(Known::Unknown(UnknownWhy::from_value(&fields[0].1)?)),
        _ => Err(Error::new(0, "unknown Known<f32> variant")),
    }
}

fn known_fvs_eco_to_value(k: &Known<FvsSnEcoUnit>) -> Value {
    match k {
        Known::Is(u) => variant("Is", Value::str(u.0.as_str())),
        Known::Unknown(why) => variant("Unknown", why.to_value()),
    }
}

fn known_fvs_eco_from_value(value: &Value) -> Result<Known<FvsSnEcoUnit>, Error> {
    let fields = value
        .as_object()
        .filter(|f| f.len() == 1)
        .ok_or_else(|| Error::new(0, "Known<FvsSnEcoUnit> needs one variant"))?;
    match fields[0].0.as_str() {
        "Is" => {
            let s = fields[0]
                .1
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| Error::new(0, "FvsSnEcoUnit must be a non-empty string"))?;
            Ok(Known::Is(FvsSnEcoUnit(s.to_owned())))
        }
        "Unknown" => Ok(Known::Unknown(UnknownWhy::from_value(&fields[0].1)?)),
        _ => Err(Error::new(0, "unknown Known<FvsSnEcoUnit> variant")),
    }
}

fn read_field<T: Canonical>(value: &Value, key: &str) -> Result<T, Error> {
    let field = value
        .get(key)
        .ok_or_else(|| Error::new(0, format!("missing field `{key}`")))?;
    T::from_value(field)
}

impl Canonical for SiteDraw {
    fn to_value(&self) -> Value {
        obj([
            ("eco_unit", self.eco_unit.to_value()),
            (
                "fvs_sn_eco_unit",
                known_fvs_eco_to_value(&self.fvs_sn_eco_unit),
            ),
            ("site_index", self.site_index.to_value()),
            ("site_index_ft", known_f32_to_value(&self.site_index_ft)),
            (
                "slope_cos_aspect_permille",
                self.slope_cos_aspect_permille.to_value(),
            ),
            ("slope_permille", self.slope_permille.to_value()),
            (
                "slope_sin_aspect_permille",
                self.slope_sin_aspect_permille.to_value(),
            ),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "eco_unit",
                "fvs_sn_eco_unit",
                "site_index",
                "site_index_ft",
                "slope_cos_aspect_permille",
                "slope_permille",
                "slope_sin_aspect_permille",
            ],
        )?;
        Ok(Self {
            site_index: read_field(value, "site_index")?,
            site_index_ft: known_f32_from_value(value.get("site_index_ft").expect("required"))?,
            slope_permille: read_field(value, "slope_permille")?,
            slope_cos_aspect_permille: read_field(value, "slope_cos_aspect_permille")?,
            slope_sin_aspect_permille: read_field(value, "slope_sin_aspect_permille")?,
            eco_unit: read_field(value, "eco_unit")?,
            fvs_sn_eco_unit: known_fvs_eco_from_value(
                value.get("fvs_sn_eco_unit").expect("required"),
            )?,
        })
    }
}

/// Per-list stand metadata held beside the 10-buffer `WorldTreeSlab` (§14.4, BD-150).
#[derive(Clone, Debug, PartialEq)]
pub struct StandMeta {
    pub stand: StandId,
    pub at: ForestTime,
    pub site: SiteDraw,
    pub dbh_protocol: DbhProtocol,
    pub history: TreatmentHistory,
}

impl StandMeta {
    /// Validate invariants (`site_index_ft` finite if `Is`, `history` stock only on planting).
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        if let Known::Is(si) = self.site.site_index_ft
            && !si.is_finite()
        {
            return Err(
                Refusal::at(REF_218, "growth.state.stand_meta.site_index_nonfinite")
                    .expect("registered REF_218"),
            );
        }
        self.history.validate()
    }

    /// Encode to canonical P-8 JSON v1 bytes (`FFOREST-REF-218` on invalid history/non-finite).
    #[allow(clippy::result_large_err)]
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        self.validate()?;
        canonical::to_bytes(self)
            .map_err(|_| Refusal::at(REF_218, "growth.state.stand_meta.encode").expect("218"))
    }

    /// Decode and validate from canonical P-8 JSON v1 bytes (`FFOREST-REF-218`).
    #[allow(clippy::result_large_err)]
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        canonical::from_bytes(bytes)
            .map_err(|_| Refusal::at(REF_218, "growth.state.stand_meta.decode").expect("218"))
    }

    /// Canonical BLAKE3 `derive_key("StandMeta")` digest over P-8 JSON v1 bytes
    /// (`B3D-WP-05a-06`).
    #[allow(clippy::result_large_err)]
    pub fn try_digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive("StandMeta", &self.to_p8_bytes()?))
    }

    /// Canonical BLAKE3 `derive_key("StandMeta")` digest (panics only if invalid floats were
    /// mutated directly without calling [`Self::validate`]).
    pub fn digest(&self) -> Digest32 {
        self.try_digest()
            .expect("StandMeta must be valid to compute digest")
    }
}

impl Canonical for StandMeta {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("dbh_protocol", self.dbh_protocol.to_value()),
            ("history", self.history.to_value()),
            ("site", self.site.to_value()),
            ("stand", self.stand.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &["at", "dbh_protocol", "history", "site", "stand"],
        )?;
        let meta = Self {
            stand: read_field(value, "stand")?,
            at: read_field(value, "at")?,
            site: read_field(value, "site")?,
            dbh_protocol: read_field(value, "dbh_protocol")?,
            history: read_field(value, "history")?,
        };
        meta.validate()
            .map_err(|_| Error::new(0, "invalid StandMeta"))?;
        Ok(meta)
    }
}

/// Growth step period in years (`1..=5`; §14.4, BD-150).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Period {
    pub from: ForestTime,
    pub years: u8,
}

impl Period {
    pub fn new(from: ForestTime, years: u8) -> Result<Self, StateError> {
        if !(1..=5).contains(&years) {
            return Err(StateError::InvalidPeriodYears(years));
        }
        Ok(Self { from, years })
    }
}

impl Canonical for Period {
    fn to_value(&self) -> Value {
        obj([
            ("from", self.from.to_value()),
            ("years", self.years.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["from", "years"])?;
        let from = ForestTime::from_value(value.get("from").expect("required"))?;
        let years = u8::from_value(value.get("years").expect("required"))?;
        Self::new(from, years).map_err(|_| Error::new(0, "Period.years must be in 1..=5"))
    }
}

/// Environmental climate draw bound to a growth [`Period`] (§14.4, §21).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EnvPeriod {
    pub period: Period,
    pub climate: ClimateDrawRef,
}

/// Relative per-realization observation bias draws (§14.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObsBiasDraw {
    pub cruiser: f32,
    pub scale_mc: f32,
    pub lidar: f32,
}

impl Default for ObsBiasDraw {
    fn default() -> Self {
        Self {
            cruiser: 1.0,
            scale_mc: 1.0,
            lidar: 1.0,
        }
    }
}

impl Canonical for ObsBiasDraw {
    fn to_value(&self) -> Value {
        obj([
            ("cruiser", f64::from(canon_f32(self.cruiser)).to_value()),
            ("lidar", f64::from(canon_f32(self.lidar)).to_value()),
            ("scale_mc", f64::from(canon_f32(self.scale_mc)).to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["cruiser", "lidar", "scale_mc"])?;
        let read_f = |k: &str| -> Result<f32, Error> {
            let v = f64::from_value(value.get(k).expect("required"))?;
            if !v.is_finite() {
                return Err(Error::new(0, format!("ObsBiasDraw.{k} must be finite")));
            }
            let f = v as f32;
            if !f.is_finite() {
                return Err(Error::new(0, format!("ObsBiasDraw.{k} overflows f32")));
            }
            Ok(canon_f32(f))
        };
        Ok(Self {
            cruiser: read_f("cruiser")?,
            scale_mc: read_f("scale_mc")?,
            lidar: read_f("lidar")?,
        })
    }
}

/// Inventory measurement sampling design (§14.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Design {
    Cruise {
        prism_baf: Option<f32>,
        plot_ac: Option<f32>,
        points: u16,
    },
    Lidar,
    Scale,
    Stems,
    TreeMapPrior,
    TreatmentRecord,
}

impl Canonical for Design {
    fn to_value(&self) -> Value {
        match self {
            Self::Cruise {
                prism_baf,
                plot_ac,
                points,
            } => variant(
                "Cruise",
                obj([
                    (
                        "plot_ac",
                        plot_ac.map_or(Value::Null, |v| f64::from(canon_f32(v)).to_value()),
                    ),
                    ("points", points.to_value()),
                    (
                        "prism_baf",
                        prism_baf.map_or(Value::Null, |v| f64::from(canon_f32(v)).to_value()),
                    ),
                ]),
            ),
            Self::Lidar => unit_variant("Lidar"),
            Self::Scale => unit_variant("Scale"),
            Self::Stems => unit_variant("Stems"),
            Self::TreeMapPrior => unit_variant("TreeMapPrior"),
            Self::TreatmentRecord => unit_variant("TreatmentRecord"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if let Some(s) = value.as_str() {
            return match s {
                "Lidar" => Ok(Self::Lidar),
                "Scale" => Ok(Self::Scale),
                "Stems" => Ok(Self::Stems),
                "TreeMapPrior" => Ok(Self::TreeMapPrior),
                "TreatmentRecord" => Ok(Self::TreatmentRecord),
                _ => Err(Error::new(0, "unknown Design variant")),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid Design variant"))?;
        match fields[0].0.as_str() {
            "Cruise" => {
                let p = &fields[0].1;
                require_fields(p, &["plot_ac", "points", "prism_baf"])?;
                let opt_f = |k: &str| -> Result<Option<f32>, Error> {
                    let v = p.get(k).expect("required");
                    if matches!(v, Value::Null) {
                        return Ok(None);
                    }
                    let d = f64::from_value(v)?;
                    if !d.is_finite() {
                        return Err(Error::new(0, format!("Design.Cruise.{k} must be finite")));
                    }
                    let f = d as f32;
                    if !f.is_finite() {
                        return Err(Error::new(0, format!("Design.Cruise.{k} overflows f32")));
                    }
                    Ok(Some(canon_f32(f)))
                };
                Ok(Self::Cruise {
                    prism_baf: opt_f("prism_baf")?,
                    plot_ac: opt_f("plot_ac")?,
                    points: read_field(p, "points")?,
                })
            }
            "Lidar" => Ok(Self::Lidar),
            "Scale" => Ok(Self::Scale),
            "Stems" => Ok(Self::Stems),
            "TreeMapPrior" => Ok(Self::TreeMapPrior),
            "TreatmentRecord" => Ok(Self::TreatmentRecord),
            _ => Err(Error::new(0, "unknown Design variant")),
        }
    }
}

/// Particle index within a realization (`§14.7`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ParticleIdx {
    pub r: RealizationIdx,
    pub v: u8,
}

/// Zero-copy mutable borrow of one live stand slice for a growth step (`§14.4`, BD-150).
///
/// Slice lengths are fixed within a step; new cohorts append to `staged` and are merged by
/// `WorldTreeSlab::rebuild`.
pub struct StandViewMut<'a> {
    pub meta: &'a mut StandMeta,
    pub rec_id: &'a [u32],
    pub species: &'a [SpeciesCode],
    pub origin: &'a [PackedOrigin],
    pub dbh_in: &'a mut [f32],
    pub ht_ft: &'a mut [f32],
    pub tpa: &'a mut [f32],
    pub cr_pct: &'a mut [u8],
    pub defect: &'a mut [PackedDefect],
    pub damage: &'a mut [PackedDamage],
    pub staged: &'a mut RecordStage,
}

impl StandViewMut<'_> {
    pub fn len(&self) -> usize {
        self.rec_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rec_id.is_empty()
    }
}

/// Stem profile handle passed to §17 bucking (§14.4, BD-150).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StemProfileRef {
    pub stand: StandId,
    pub rec: u32,
    pub r: RealizationIdx,
    pub j: u8,
    pub taper: CardRef,
    pub defect: CardRef,
}

pub(crate) fn canon_f32(v: f32) -> f32 {
    if v == 0.0 { 0.0 } else { v }
}

pub(crate) fn packed_origin_tag(origin: TreeOrigin) -> u16 {
    match origin {
        TreeOrigin::Planted => 0,
        TreeOrigin::Natural => 1,
        TreeOrigin::Ingrowth => 2,
    }
}
