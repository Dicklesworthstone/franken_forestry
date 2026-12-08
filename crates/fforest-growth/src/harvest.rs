//! Physical thinning and final-harvest removals from packed stand records.
//!
//! This kernel implements a supplied cutting prescription at a supplied boundary.
//! It does not decide legality, admit a treatment-response card, calculate timber
//! volume or post inventory. The caller owns the actual calendar, authorization,
//! source admission and event history. A record digest detects a changed opening;
//! it is not an event ledger and cannot prevent replay of a no-op.

use crate::projection::StepContext;
use crate::state::{SlabError, TreeRecord, WorldTreeSlab};
use fforest_core::canonical::Canonical;
use fforest_core::ids::{Digest32, WorldKind};
use fforest_core::lift::hash::ContentHash;
use fforest_core::time::GrowthCalendar;

mod quantify;
pub use quantify::{ExactHarvestUse, HarvestUseError};

const BA_FACTOR: f64 = std::f64::consts::PI / 576.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResidualTarget {
    TreesPerAcre(f64),
    BasalAreaFt2Ac(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HarvestPrescription {
    /// Remove smaller diameters first, breaking equal-DBH ties by ascending ID.
    /// A target at or above the opening stock is a no-op. A partial last cohort
    /// rounds residual TPA downward to f32 and reports the storage effect.
    FromBelow { target: ResidualTarget },
    /// Apply the same removal share to every cohort; 0..=1000.
    Proportional { removal_permille: u16 },
    /// Retain this share of each cohort; 0 is a complete final harvest.
    FinalHarvest { retention_permille: u16 },
}

/// A required caller declaration, not a legality receipt or computed waste flow.
/// Removed records include their whole stems; product/tops accounting is separate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WasteDisposition {
    LeaveOnSite,
    LopAndScatter,
    PileAndBurn,
    BiomassChip,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HarvestLimits {
    pub max_records: usize,
}

impl Default for HarvestLimits {
    fn default() -> Self {
        Self {
            max_records: 100_000,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HarvestRequest {
    /// `from` is the supplied harvest boundary, and remains unchanged by a cut.
    pub context: StepContext,
    pub prescription: HarvestPrescription,
    pub waste: WasteDisposition,
    /// Supplied source identity, retained without an authenticity claim.
    pub source: Digest32,
    pub limits: HarvestLimits,
}

#[derive(Debug, Eq, PartialEq)]
pub enum HarvestError {
    UnknownStand,
    InvalidContext,
    ContextMismatch,
    OpeningChanged,
    InvalidTarget,
    InvalidShare(u16),
    ResourceLimit { records: usize, limit: usize },
    Storage(SlabError),
}

/// One harvested cohort, with its original geometry and categorical metadata.
/// `opening.tpa` is the opening density, not the removal density. Removed TPA is
/// calculated in f64 from the two stored f32 endpoints, never rounded back to f32.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemovedTree {
    pub opening: TreeRecord,
    pub residual_tpa: f32,
    pub removed_tpa: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HarvestPackingAdjustment {
    pub rec_id: u32,
    /// Stored residual minus requested residual, in trees/ac.
    pub tpa: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HarvestSummary {
    pub opening_tpa: f64,
    pub removed_tpa: f64,
    pub residual_tpa: f64,
    pub opening_ba_ft2_ac: f64,
    pub removed_ba_ft2_ac: f64,
    pub residual_ba_ft2_ac: f64,
    /// Stored-minus-requested residual; separate from actual physical removals.
    pub tpa_rounding: f64,
    pub ba_rounding_ft2_ac: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HarvestReport {
    pub context: StepContext,
    pub prescription: HarvestPrescription,
    pub waste: WasteDisposition,
    pub source: Digest32,
    pub opening: ContentHash,
    pub closing: ContentHash,
    pub summary: HarvestSummary,
    /// Canonical record order. Zero removals are omitted.
    pub removals: Vec<RemovedTree>,
    /// Nonzero storage adjustments, including cohorts with no actual removal.
    pub packing: Vec<HarvestPackingAdjustment>,
}

/// An immutable physical-removal receipt created only by a successful slab commit.
///
/// Consumers can inspect the retained report or discard this wrapper, but cannot
/// turn a caller-constructed report into proof that this kernel committed a cut.
/// This is an in-process construction guarantee, not a durable event, authority
/// check, or permission to ingest the same removal into more than one history.
///
/// ```compile_fail
/// use fforest_growth::harvest::CommittedHarvest;
/// let forged = CommittedHarvest { report: todo!() };
/// ```
#[derive(Debug, PartialEq)]
pub struct CommittedHarvest {
    report: HarvestReport,
}

impl CommittedHarvest {
    pub fn report(&self) -> &HarvestReport {
        &self.report
    }

    /// Recover the editable report. It cannot be wrapped again by a caller.
    pub fn into_report(self) -> HarvestReport {
        self.report
    }
}

/// The staged records and report cannot be edited between preparation and commit.
#[derive(Debug)]
pub struct PreparedHarvest {
    report: HarvestReport,
    records: Vec<TreeRecord>,
}

impl PreparedHarvest {
    pub fn preview(&self) -> &HarvestReport {
        &self.report
    }

    /// Commit a cut and retain a constructor-private receipt for downstream
    /// merchandising. An error returns no receipt and changes no slab records.
    pub fn commit_receipt(
        self,
        slab: &mut WorldTreeSlab,
        context: &StepContext,
    ) -> Result<CommittedHarvest, HarvestError> {
        self.commit(slab, context)
            .map(|report| CommittedHarvest { report })
    }

    /// Commit only against the same supplied context and exact opening records.
    /// The slab has no world/date metadata of its own; callers carry context from
    /// one operation to the next. Consuming this object is not a global replay guard.
    pub fn commit(
        self,
        slab: &mut WorldTreeSlab,
        context: &StepContext,
    ) -> Result<HarvestReport, HarvestError> {
        if context != &self.report.context {
            return Err(HarvestError::ContextMismatch);
        }
        match slab.replace_records(&context.list, self.report.opening, self.records) {
            Ok(_) => Ok(self.report),
            Err(SlabError::OpeningChanged(_)) => Err(HarvestError::OpeningChanged),
            Err(SlabError::UnknownList(_)) => Err(HarvestError::UnknownStand),
            Err(e) => Err(HarvestError::Storage(e)),
        }
    }
}

/// Stage a cutting prescription without mutating the slab. Storage and output
/// work are bounded by the affected list, independently of all other stands.
pub fn prepare_harvest(
    slab: &WorldTreeSlab,
    request: HarvestRequest,
) -> Result<PreparedHarvest, HarvestError> {
    WorldKind::from_value(&request.context.world.to_value())
        .map_err(|_| HarvestError::InvalidContext)?;
    GrowthCalendar::from_value(&request.context.calendar.to_value())
        .map_err(|_| HarvestError::InvalidContext)?;
    validate_prescription(request.prescription)?;
    let stand = slab
        .stand(&request.context.list)
        .ok_or(HarvestError::UnknownStand)?;
    let count = stand.record_ids().len();
    if count > request.limits.max_records {
        return Err(HarvestError::ResourceLimit {
            records: count,
            limit: request.limits.max_records,
        });
    }
    let opening = stand.record_digest();
    let mut records: Vec<_> = stand.records().collect();
    let requested = residuals(&records, request.prescription);
    let mut totals = Totals::default();
    let mut removals = Vec::new();
    let mut packing = Vec::new();
    for (record, requested_tpa) in records.iter_mut().zip(requested) {
        let original = *record;
        record.tpa = match request.prescription {
            HarvestPrescription::FromBelow { .. } => floor_f32(requested_tpa),
            _ => requested_tpa as f32,
        };
        let open = f64::from(original.tpa);
        let residual = f64::from(record.tpa);
        let removed = open - residual;
        let rounding = residual - requested_tpa;
        let dbh = f64::from(record.dbh_in);
        let area = BA_FACTOR * dbh * dbh;
        totals.opening_tpa.add(open);
        totals.removed_tpa.add(removed);
        totals.residual_tpa.add(residual);
        totals.opening_ba.add(area * open);
        totals.removed_ba.add(area * removed);
        totals.residual_ba.add(area * residual);
        totals.tpa_rounding.add(rounding);
        totals.ba_rounding.add(area * rounding);
        if removed > 0. {
            removals.push(RemovedTree {
                opening: original,
                residual_tpa: record.tpa,
                removed_tpa: removed,
            });
        }
        if rounding != 0. {
            packing.push(HarvestPackingAdjustment {
                rec_id: record.rec_id,
                tpa: rounding,
            });
        }
    }
    Ok(PreparedHarvest {
        report: HarvestReport {
            context: request.context,
            prescription: request.prescription,
            waste: request.waste,
            source: request.source,
            opening,
            closing: TreeRecord::slice_digest(&records),
            summary: totals.finish(),
            removals,
            packing,
        },
        records,
    })
}

fn validate_prescription(prescription: HarvestPrescription) -> Result<(), HarvestError> {
    match prescription {
        HarvestPrescription::FromBelow { target } => {
            let (ResidualTarget::TreesPerAcre(value) | ResidualTarget::BasalAreaFt2Ac(value)) =
                target;
            if !value.is_finite() || value < 0. {
                return Err(HarvestError::InvalidTarget);
            }
        }
        HarvestPrescription::Proportional {
            removal_permille: value,
        }
        | HarvestPrescription::FinalHarvest {
            retention_permille: value,
        } => {
            if value > 1000 {
                return Err(HarvestError::InvalidShare(value));
            }
        }
    }
    Ok(())
}

fn residuals(records: &[TreeRecord], prescription: HarvestPrescription) -> Vec<f64> {
    let target = match prescription {
        HarvestPrescription::FromBelow { target } => target,
        HarvestPrescription::Proportional { removal_permille } => {
            return proportional(records, 1000 - removal_permille);
        }
        HarvestPrescription::FinalHarvest { retention_permille } => {
            return proportional(records, retention_permille);
        }
    };
    let (value, basal_area) = match target {
        ResidualTarget::TreesPerAcre(value) => (value, false),
        ResidualTarget::BasalAreaFt2Ac(value) => (value, true),
    };
    let coefficient = |record: &TreeRecord| {
        if basal_area {
            let dbh = f64::from(record.dbh_in);
            BA_FACTOR * dbh * dbh
        } else {
            1.
        }
    };
    let mut opening = Sum::default();
    for record in records {
        opening.add(coefficient(record) * f64::from(record.tpa));
    }
    if value >= opening.total() {
        return records.iter().map(|r| f64::from(r.tpa)).collect();
    }
    let mut retained = vec![0.; records.len()];
    let mut order: Vec<_> = (0..records.len()).collect();
    order.sort_unstable_by(|&a, &b| {
        records[a]
            .dbh_in
            .total_cmp(&records[b].dbh_in)
            .then(records[a].rec_id.cmp(&records[b].rec_id))
    });
    // Fill the residual from the largest trees. This is the reverse of removing
    // from below, without losing a small residual to `large opening - removal`.
    // Once the budget is met, smaller zero-DBH cohorts are removed as well.
    let mut remaining = Sum::default();
    remaining.add(value);
    for &i in order.iter().rev() {
        let budget = remaining.total();
        if budget <= 0. {
            break;
        }
        let row = &records[i];
        let factor = coefficient(row);
        let quantity = factor * f64::from(row.tpa);
        if quantity <= budget {
            retained[i] = f64::from(row.tpa);
            remaining.add(-quantity);
        } else {
            // quantity > budget > 0 proves factor > 0, including BA targets
            // on stands that also contain zero-diameter records.
            retained[i] = (budget / factor).min(f64::from(row.tpa));
            break;
        }
    }
    retained
}

fn proportional(records: &[TreeRecord], retention_permille: u16) -> Vec<f64> {
    records
        .iter()
        .map(|r| f64::from(r.tpa) * f64::from(retention_permille) / 1000.)
        .collect()
}

fn floor_f32(value: f64) -> f32 {
    let rounded = value as f32;
    if f64::from(rounded) > value {
        f32::from_bits(rounded.to_bits() - 1)
    } else {
        rounded
    }
}

#[derive(Default)]
struct Sum {
    high: f64,
    low: f64,
}

impl Sum {
    fn add(&mut self, value: f64) {
        let next = self.high + value;
        self.low += if self.high.abs() >= value.abs() {
            (self.high - next) + value
        } else {
            (value - next) + self.high
        };
        self.high = next;
    }

    fn total(&self) -> f64 {
        self.high + self.low
    }
}

#[derive(Default)]
struct Totals {
    opening_tpa: Sum,
    removed_tpa: Sum,
    residual_tpa: Sum,
    opening_ba: Sum,
    removed_ba: Sum,
    residual_ba: Sum,
    tpa_rounding: Sum,
    ba_rounding: Sum,
}

impl Totals {
    fn finish(self) -> HarvestSummary {
        HarvestSummary {
            opening_tpa: self.opening_tpa.total(),
            removed_tpa: self.removed_tpa.total(),
            residual_tpa: self.residual_tpa.total(),
            opening_ba_ft2_ac: self.opening_ba.total(),
            removed_ba_ft2_ac: self.removed_ba.total(),
            residual_ba_ft2_ac: self.residual_ba.total(),
            tpa_rounding: self.tpa_rounding.total(),
            ba_rounding_ft2_ac: self.ba_rounding.total(),
        }
    }
}
