//! First-year establishment of supplied planting cohorts (BD-155).
//!
//! This is an age-one establishment operation, not a time-zero planting model.
//! The caller supplies a prior planting event and the later establishment
//! boundary. First-year survival is applied once when survivors enter the slab;
//! subsequent growth starts at that later boundary. Existing trees must already
//! have been advanced there by the caller. No biological coefficient, site-zone
//! mapping, treatment authority or source admission is inferred here.

use crate::projection::StepContext;
use crate::state::{PackedOrigin, SlabError, TreeOrigin, TreeRecord, WorldTreeSlab};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, StandId, WorldKind};
use fforest_core::lift::hash::{ContentHash, hash_domain};
use fforest_core::time::{CivilDate, ForestTime, GrowthCalendar};
use fforest_core::units::EvidenceClass;
use std::collections::{BTreeMap, BTreeSet};

const RECORDS_PER_YEAR: usize = 65_536;
const FIRST_COHORT_YEAR: i32 = 1900;
const COHORT_YEARS: i32 = 1 << 14;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum StockClass {
    BareRootOpenPollinated,
    BareRootCmc,
    ContainerizedVarietal,
    NaturalSeedling,
}

impl StockClass {
    fn label(self) -> &'static str {
        match self {
            Self::BareRootOpenPollinated => "BareRootOpenPollinated",
            Self::BareRootCmc => "BareRootCmc",
            Self::ContainerizedVarietal => "ContainerizedVarietal",
            Self::NaturalSeedling => "NaturalSeedling",
        }
    }
}

/// Retained input declarations, not authenticated evidence or admitted Claims.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantingEvidence {
    pub source: Digest32,
    pub class: EvidenceClass,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpeciesGroup {
    pub name: String,
    pub species: Vec<u16>,
}

/// Supplied age-one stock geometry and establishment survival. A stock-specific
/// row overrides the `None` fallback for the same species group and site prep.
#[derive(Clone, Debug, PartialEq)]
pub struct SurvivalRow {
    pub group: String,
    pub site_prep: String,
    pub stock: Option<StockClass>,
    pub first_year_survival: f64,
    pub stock_dbh_in: f32,
    pub stock_ht_ft: f32,
    pub stock_cr_pct: u8,
}

type SurvivalKey = (String, String, Option<StockClass>);

/// Validated, immutable in-process table. The full growth-card file reader and
/// validity/calibration admission are separate work. Every supplied row is
/// checked, including rows unused by the next planting.
#[derive(Clone, Debug)]
pub struct SurvivalTable {
    species_groups: BTreeMap<u16, String>,
    grouped: bool,
    rows: BTreeMap<SurvivalKey, SurvivalRow>,
    evidence: PlantingEvidence,
    digest: ContentHash,
}

impl SurvivalTable {
    /// With no groups, row keys are canonical decimal species codes. With
    /// groups, every species needs an explicit membership; no other group's
    /// survival is borrowed to fill a gap.
    pub fn new(
        evidence: PlantingEvidence,
        groups: Vec<SpeciesGroup>,
        rows: Vec<SurvivalRow>,
    ) -> Result<Self, PlantingError> {
        if rows.is_empty() {
            return Err(PlantingError::MalformedTable("no survival rows"));
        }
        let grouped = !groups.is_empty();
        let mut group_rows = BTreeMap::new();
        let mut species_groups = BTreeMap::new();
        for mut group in groups {
            if !valid_label(&group.name) || group.species.is_empty() {
                return Err(PlantingError::MalformedTable("empty or invalid species group"));
            }
            group.species.sort_unstable();
            for &species in &group.species {
                if species_groups.insert(species, group.name.clone()).is_some() {
                    return Err(PlantingError::AmbiguousSpecies(species));
                }
            }
            if group_rows.insert(group.name, group.species).is_some() {
                return Err(PlantingError::MalformedTable("duplicate species group"));
            }
        }
        let mut validated = BTreeMap::new();
        for mut row in rows {
            if !valid_label(&row.group) || !valid_label(&row.site_prep) {
                return Err(PlantingError::MalformedTable("invalid survival row key"));
            }
            if grouped {
                if !group_rows.contains_key(&row.group) {
                    return Err(PlantingError::MalformedTable("row names an undeclared group"));
                }
            } else if row.group.parse::<u16>().ok().is_none_or(|sp| sp.to_string() != row.group) {
                return Err(PlantingError::MalformedTable("ungrouped key is not a species code"));
            }
            if !(0.0..=1.0).contains(&row.first_year_survival) {
                return Err(PlantingError::InvalidSurvivalValue("first_year_survival"));
            }
            for (field, value) in [
                ("stock_dbh_in", row.stock_dbh_in),
                ("stock_ht_ft", row.stock_ht_ft),
            ] {
                if !value.is_finite() || value < 0.0 {
                    return Err(PlantingError::InvalidSurvivalValue(field));
                }
            }
            if row.stock_cr_pct > 100 {
                return Err(PlantingError::InvalidSurvivalValue("stock_cr_pct"));
            }
            if row.first_year_survival == 0.0 { row.first_year_survival = 0.0; }
            if row.stock_dbh_in == 0.0 { row.stock_dbh_in = 0.0; }
            if row.stock_ht_ft == 0.0 { row.stock_ht_ft = 0.0; }
            let key = (row.group.clone(), row.site_prep.clone(), row.stock);
            if validated.insert(key.clone(), row).is_some() {
                return Err(PlantingError::DuplicateSurvivalRow(key));
            }
        }
        let table = obj([
            ("version", 1u8.to_value()),
            ("evidence", evidence_value(&evidence)),
            ("groups", Value::Array(group_rows.iter().map(|(name, species)| obj([
                ("name", name.to_value()),
                ("species", Value::Array(species.iter().map(Canonical::to_value).collect())),
            ])).collect())),
            ("rows", Value::Array(validated.values().map(row_value).collect())),
        ]);
        let digest = local_digest("FFOREST-GROWTH-SURVIVAL-TABLE-1", &table)?;
        Ok(Self { species_groups, grouped, rows: validated, evidence, digest })
    }

    pub fn digest(&self) -> ContentHash { self.digest }
    pub fn evidence(&self) -> &PlantingEvidence { &self.evidence }

    fn select(&self, species: u16, site_prep: &str, stock: StockClass) -> Result<&SurvivalRow, PlantingError> {
        let missing = || PlantingError::NoResponseCard { species, site_prep: site_prep.into(), stock };
        let group = if self.grouped {
            self.species_groups.get(&species).cloned().ok_or_else(missing)?
        } else { species.to_string() };
        self.rows.get(&(group.clone(), site_prep.into(), Some(stock)))
            .or_else(|| self.rows.get(&(group, site_prep.into(), None)))
            .ok_or_else(missing)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlantingEntry {
    /// Stable index of the original Plant action; duplicate indexes are errors.
    pub step_idx: u32,
    pub species: u16,
    /// Original planting dose, in trees/ac, before establishment survival.
    pub trees_per_acre: f64,
    pub stock: StockClass,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlantingSpec {
    pub entries: Vec<PlantingEntry>,
    /// Supplied latest applicable site-prep class, or the explicit string "None".
    pub site_prep: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlantingLimits {
    pub max_cohorts: usize,
    pub max_stand_records: usize,
    /// Adding cohorts rebuilds the slab; bound that complete allocation too.
    pub max_world_records: usize,
}

impl Default for PlantingLimits {
    fn default() -> Self {
        Self { max_cohorts: RECORDS_PER_YEAR, max_stand_records: 100_000, max_world_records: 50_000_000 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlantingRequest {
    /// Opening at the later, age-one establishment boundary. Existing trees
    /// must already be at this boundary; this operation never advances them.
    pub context: StepContext,
    pub event: Digest32,
    pub evidence: PlantingEvidence,
    /// Earlier intervention instant. Must strictly precede `context.from`.
    pub planted_at: ForestTime,
    /// Caller-resolved site civil dates, on consecutive growth-year boundaries.
    /// Mapping these dates to the instants requires the caller's site calendar;
    /// UTC dates and 365-day years are not substituted for that mapping.
    pub planted_on: CivilDate,
    pub established_on: CivilDate,
    pub spec: PlantingSpec,
    pub limits: PlantingLimits,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EstablishedCohort {
    pub entry: PlantingEntry,
    pub survival: SurvivalRow,
    pub record: TreeRecord,
    pub establishment_loss_tpa: f64,
    pub expected_surviving_tpa: f64,
    /// Stored f32 density minus unrounded expected survivors, in trees/ac.
    pub packing_tpa: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlantingSummary {
    pub planted_tpa: f64,
    pub establishment_loss_tpa: f64,
    pub expected_surviving_tpa: f64,
    pub stored_surviving_tpa: f64,
    pub packing_tpa: f64,
    pub added_ba_ft2_ac: f64,
}

#[derive(Debug, PartialEq)]
pub struct PlantingReport {
    pub request: PlantingRequest,
    pub survival_table: ContentHash,
    pub survival_evidence: PlantingEvidence,
    pub input_digest: ContentHash,
    pub opening: ContentHash,
    pub closing: ContentHash,
    pub summary: PlantingSummary,
    /// Canonical record order; separate actions remain separate cohorts.
    pub cohorts: Vec<EstablishedCohort>,
}

#[derive(Debug)]
pub struct PreparedPlanting {
    report: PlantingReport,
    records: Vec<TreeRecord>,
}

impl PreparedPlanting {
    pub fn preview(&self) -> &PlantingReport { &self.report }

    /// Internal all-stand transaction seam. Every batch member is checked on
    /// the same retained-tree closing world before one combined slab rebuild.
    pub(crate) fn into_batch_parts(
        self,
        slab: &WorldTreeSlab,
        context: &StepContext,
        total_new_records: usize,
    ) -> Result<(PlantingReport, Vec<TreeRecord>), PlantingError> {
        if context != &self.report.request.context { return Err(PlantingError::ContextMismatch); }
        let stand = slab.stand(&context.list).ok_or(PlantingError::UnknownStand)?;
        if stand.record_digest() != self.report.opening { return Err(PlantingError::OpeningChanged); }
        if total_new_records < self.records.len() {
            return Err(PlantingError::ResourceLimit {
                resource: "batch additions", requested: self.records.len(), limit: total_new_records,
            });
        }
        check_world_limit(slab, total_new_records, self.report.request.limits.max_world_records)?;
        Ok((self.report, self.records))
    }

    /// Refuses a changed context or opening. The retained record IDs enforce
    /// one cohort batch per list and entry year, even if survival was zero.
    /// This is not a global event ledger: callers retain event identity and
    /// chronology across imported/rebuilt states and different entry years.
    pub fn commit(self, slab: &mut WorldTreeSlab, context: &StepContext) -> Result<PlantingReport, PlantingError> {
        if context != &self.report.request.context { return Err(PlantingError::ContextMismatch); }
        let stand = slab.stand(&context.list).ok_or(PlantingError::UnknownStand)?;
        if stand.record_digest() != self.report.opening { return Err(PlantingError::OpeningChanged); }
        // Another stand may have acquired cohorts after preparation.
        check_world_limit(slab, self.records.len(), self.report.request.limits.max_world_records)?;
        slab.add_records(vec![(context.list.clone(), self.records)]).map_err(PlantingError::Storage)?;
        Ok(self.report)
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum PlantingError {
    UnknownStand,
    InvalidContext,
    ContextMismatch,
    OpeningChanged,
    InvalidEstablishmentBoundary,
    YearOutOfRange(i32),
    TooManyCohorts(usize),
    EmptyPlanting,
    InvalidSitePrep,
    DuplicateAction(u32),
    InvalidDose(u32),
    ExistingBatch(u16),
    MalformedTable(&'static str),
    AmbiguousSpecies(u16),
    DuplicateSurvivalRow(SurvivalKey),
    InvalidSurvivalValue(&'static str),
    /// NoResponseCard, plan refusal 143; never use another species' row.
    NoResponseCard { species: u16, site_prep: String, stock: StockClass },
    ResourceLimit { resource: &'static str, requested: usize, limit: usize },
    AuditEncoding,
    Storage(SlabError),
}

/// BD-155 record namespace: (entry year - 1900) * 2^16 + batch index.
pub fn record_id_for(year: u16, index: usize) -> Result<u32, PlantingError> {
    let offset = cohort_offset(i32::from(year))?;
    if index >= RECORDS_PER_YEAR { return Err(PlantingError::TooManyCohorts(index.saturating_add(1))); }
    Ok((u32::from(offset) << 16) | index as u32)
}

/// Stage a first-year establishment result, leaving the slab unchanged. The
/// supplied table is applied only to the new cohorts. Prior zero-density
/// records remain present and cannot be resurrected or reuse their identity.
pub fn prepare_planting(
    slab: &WorldTreeSlab,
    mut request: PlantingRequest,
    survival: &SurvivalTable,
) -> Result<PreparedPlanting, PlantingError> {
    WorldKind::from_value(&request.context.world.to_value()).map_err(|_| PlantingError::InvalidContext)?;
    GrowthCalendar::from_value(&request.context.calendar.to_value()).map_err(|_| PlantingError::InvalidContext)?;
    StandId::new(request.context.list.stand.as_str()).map_err(|_| PlantingError::InvalidContext)?;
    let planted_year = request.planted_on.year();
    let entry_year = request.established_on.year();
    let boundary = request.context.calendar.year_boundary();
    if request.planted_at >= request.context.from
        || planted_year.checked_add(1) != Some(entry_year)
        || request.planted_on != boundary.in_year(planted_year)
        || request.established_on != boundary.in_year(entry_year)
    { return Err(PlantingError::InvalidEstablishmentBoundary); }
    let planted_cohort = cohort_offset(planted_year)?;
    let entry_cohort = cohort_offset(entry_year)?;
    let entry_year = entry_year as u16;
    let count = request.spec.entries.len();
    if count == 0 { return Err(PlantingError::EmptyPlanting); }
    if count > RECORDS_PER_YEAR { return Err(PlantingError::TooManyCohorts(count)); }
    check_limit("cohorts", count, request.limits.max_cohorts)?;
    if !valid_label(&request.spec.site_prep) { return Err(PlantingError::InvalidSitePrep); }
    let stand = slab.stand(&request.context.list).ok_or(PlantingError::UnknownStand)?;
    let next_count = stand.record_ids().len().checked_add(count).ok_or(PlantingError::TooManyCohorts(count))?;
    check_limit("stand records", next_count, request.limits.max_stand_records)?;
    check_world_limit(slab, count, request.limits.max_world_records)?;
    if stand.record_ids().iter().any(|id| id >> 16 == u32::from(entry_cohort)) {
        return Err(PlantingError::ExistingBatch(entry_year));
    }
    let mut actions = BTreeSet::new();
    for entry in &mut request.spec.entries {
        if !actions.insert(entry.step_idx) { return Err(PlantingError::DuplicateAction(entry.step_idx)); }
        if !entry.trees_per_acre.is_finite() || entry.trees_per_acre < 0.0
            || entry.trees_per_acre > f64::from(f32::MAX)
        { return Err(PlantingError::InvalidDose(entry.step_idx)); }
        if entry.trees_per_acre == 0.0 { entry.trees_per_acre = 0.0; }
    }
    request.spec.entries.sort_unstable_by_key(|entry| (entry.species, entry.step_idx));
    let mut cohorts = Vec::with_capacity(count);
    for entry in &request.spec.entries {
        let row = survival.select(entry.species, &request.spec.site_prep, entry.stock)?;
        let expected = entry.trees_per_acre * row.first_year_survival;
        let tpa = expected as f32;
        cohorts.push(EstablishedCohort {
            entry: entry.clone(),
            survival: row.clone(),
            record: TreeRecord {
                rec_id: 0, // Assigned after canonical batch ordering below.
                species: entry.species,
                origin: PackedOrigin::new(TreeOrigin::Planted, planted_cohort).map_err(PlantingError::Storage)?,
                dbh_in: row.stock_dbh_in,
                ht_ft: row.stock_ht_ft,
                tpa,
                cr_pct: row.stock_cr_pct,
                defect: 0,
                damage: 0,
            },
            establishment_loss_tpa: entry.trees_per_acre * (1.0 - row.first_year_survival),
            expected_surviving_tpa: expected,
            packing_tpa: f64::from(tpa) - expected,
        });
    }
    // Origin and cohort year are common to this batch. Stable action identity
    // breaks ties when species and DBH bits are equal, never input ordering.
    cohorts.sort_unstable_by_key(|c| (c.record.species, c.record.dbh_in.to_bits(), c.entry.step_idx));
    for (i, cohort) in cohorts.iter_mut().enumerate() { cohort.record.rec_id = record_id_for(entry_year, i)?; }
    let records: Vec<_> = cohorts.iter().map(|c| c.record).collect();
    let opening = stand.record_digest();
    let mut combined: Vec<_> = stand.records().chain(records.iter().copied()).collect();
    combined.sort_unstable_by_key(|row| row.rec_id);
    let closing = TreeRecord::slice_digest(&combined);
    let input_digest = local_digest("FFOREST-GROWTH-PLANTING-INPUT-1", &obj([
        ("request", request_value(&request)),
        ("survival_table", Digest32(survival.digest.0).to_value()),
        ("opening", Digest32(opening.0).to_value()),
    ]))?;
    let summary = summarize(&cohorts);
    Ok(PreparedPlanting { report: PlantingReport {
        request, survival_table: survival.digest, survival_evidence: survival.evidence.clone(),
        input_digest, opening, closing, summary, cohorts,
    }, records })
}

fn cohort_offset(year: i32) -> Result<u16, PlantingError> {
    if !(FIRST_COHORT_YEAR..FIRST_COHORT_YEAR + COHORT_YEARS).contains(&year) {
        return Err(PlantingError::YearOutOfRange(year));
    }
    Ok((year - FIRST_COHORT_YEAR) as u16)
}

fn valid_label(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

fn check_limit(resource: &'static str, requested: usize, limit: usize) -> Result<(), PlantingError> {
    if requested > limit { return Err(PlantingError::ResourceLimit { resource, requested, limit }); }
    Ok(())
}

fn check_world_limit(slab: &WorldTreeSlab, additions: usize, limit: usize) -> Result<(), PlantingError> {
    let mut count = additions;
    for key in slab.keys() {
        count = count.checked_add(slab.stand(key).expect("listed stand").record_ids().len())
            .ok_or(PlantingError::ResourceLimit { resource: "world records", requested: usize::MAX, limit })?;
    }
    check_limit("world records", count, limit)
}

// Compensated canonical-order sums preserve small cohorts beside larger ones.
#[derive(Default)]
struct Sum { high: f64, low: f64 }
impl Sum {
    fn add(&mut self, value: f64) {
        let next = self.high + value;
        self.low += if self.high.abs() >= value.abs() {
            (self.high - next) + value
        } else { (value - next) + self.high };
        self.high = next;
    }
    fn total(self) -> f64 { self.high + self.low }
}

fn summarize(cohorts: &[EstablishedCohort]) -> PlantingSummary {
    let (mut planted, mut loss, mut expected, mut stored, mut packing, mut ba) =
        (Sum::default(), Sum::default(), Sum::default(), Sum::default(), Sum::default(), Sum::default());
    for cohort in cohorts {
        planted.add(cohort.entry.trees_per_acre);
        loss.add(cohort.establishment_loss_tpa);
        expected.add(cohort.expected_surviving_tpa);
        stored.add(f64::from(cohort.record.tpa));
        packing.add(cohort.packing_tpa);
        let dbh = f64::from(cohort.record.dbh_in);
        ba.add(std::f64::consts::PI / 576.0 * dbh * dbh * f64::from(cohort.record.tpa));
    }
    PlantingSummary { planted_tpa: planted.total(), establishment_loss_tpa: loss.total(),
        expected_surviving_tpa: expected.total(), stored_surviving_tpa: stored.total(),
        packing_tpa: packing.total(), added_ba_ft2_ac: ba.total() }
}

fn evidence_value(evidence: &PlantingEvidence) -> Value {
    obj([("source", evidence.source.to_value()), ("class", evidence.class.to_value())])
}

fn row_value(row: &SurvivalRow) -> Value {
    obj([
        ("group", row.group.to_value()), ("site_prep", row.site_prep.to_value()),
        ("stock", row.stock.map_or(Value::Null, |stock| Value::str(stock.label()))),
        ("first_year_survival", row.first_year_survival.to_value()),
        ("stock_dbh_in", f64::from(row.stock_dbh_in).to_value()),
        ("stock_ht_ft", f64::from(row.stock_ht_ft).to_value()),
        ("stock_cr_pct", row.stock_cr_pct.to_value()),
    ])
}

fn request_value(request: &PlantingRequest) -> Value {
    let context = &request.context;
    obj([
        ("version", 1u8.to_value()),
        ("context", obj([
            ("world", context.world.to_value()), ("landbase", context.landbase.to_value()),
            ("calendar", context.calendar.to_value()), ("at", context.from.to_value()),
            ("stand", context.list.stand.to_value()), ("realization", context.list.realization.to_value()),
            ("particle", context.list.particle.to_value()),
        ])),
        ("event", request.event.to_value()), ("evidence", evidence_value(&request.evidence)),
        ("planted_at", request.planted_at.to_value()),
        ("planted_on", request.planted_on.to_value()), ("established_on", request.established_on.to_value()),
        ("site_prep", request.spec.site_prep.to_value()),
        ("entries", Value::Array(request.spec.entries.iter().map(|e| obj([
            ("step_idx", e.step_idx.to_value()), ("species", e.species.to_value()),
            ("trees_per_acre", e.trees_per_acre.to_value()), ("stock", Value::str(e.stock.label())),
        ])).collect())),
        ("limits", obj([
            ("max_cohorts", (request.limits.max_cohorts as u64).to_value()),
            ("max_stand_records", (request.limits.max_stand_records as u64).to_value()),
            ("max_world_records", (request.limits.max_world_records as u64).to_value()),
        ])),
    ])
}

fn local_digest(domain: &'static str, value: &Value) -> Result<ContentHash, PlantingError> {
    let bytes = canonical::encode(value).map_err(|_| PlantingError::AuditEncoding)?;
    Ok(hash_domain(domain, &bytes))
}
