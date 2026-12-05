//! Projection and atomic advancement from supplied five-year model terms (ADR-GROW-07).

use crate::state::{SlabError, StandView, TreeListKey, TreeRecord, WorldTreeSlab};
use fforest_core::canonical::Canonical;
use fforest_core::ids::{LandbaseId, MemberId, WorldKind};
use fforest_core::lift::hash::ContentHash;
use fforest_core::time::{ForestTime, GrowthCalendar};

/// The caller identifies the calendar boundary and measurement world of the opening stand.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StepContext {
    pub world: WorldKind,
    pub landbase: LandbaseId,
    pub calendar: GrowthCalendar,
    pub from: ForestTime,
    pub list: TreeListKey,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PartialCycleLaw {
    CompoundSurvivalLinearIncrements,
}

/// Inputs evaluated by one member for the opening state, after applicable treatments.
/// Diameter growth is a squared *inside-bark* diameter increment (square inches).
#[derive(Clone, Copy, Debug)]
pub struct FiveYearTerms {
    pub rec_id: u32,
    pub dds_in2: f32,
    pub bark_ratio: f32,
    pub height_increment_ft: f32,
    pub mortality_probability: f64,
}

#[derive(Debug, Eq, PartialEq)]
pub enum ProjectionError {
    UnknownStand,
    InvalidContext,
    ContextMismatch,
    OpeningChanged,
    InvalidYears,
    InvalidEndBoundary,
    /// FFOREST-REF-702, five-year member has no declared partial-cycle law.
    PartialCycleUndeclared,
    RecordRosterMismatch,
    InvalidTerm(u32, &'static str),
    OutsideSlabRange(u32, &'static str),
    Storage(SlabError),
}

/// Immutable terms bound to the model, world, date, list and exact opening records.
pub struct BoundFiveYearTerms {
    member: MemberId,
    law: Option<PartialCycleLaw>,
    context: StepContext,
    opening: ContentHash,
    rows: Vec<MemberTerms>,
}

pub(crate) struct MemberTerms {
    pub rec_id: u32,
    pub dds_in2: f32,
    pub bark_ratio: f32,
    pub height_increment_ft: f32,
    pub mortality: MortalityLaw,
}

#[derive(Clone, Copy)]
pub(crate) enum MortalityLaw {
    FiveYearProbability(f64),
    AnnualHazard(f64),
}

impl BoundFiveYearTerms {
    pub fn bind(
        slab: &WorldTreeSlab,
        context: StepContext,
        member: MemberId,
        law: Option<PartialCycleLaw>,
        rows: Vec<FiveYearTerms>,
    ) -> Result<Self, ProjectionError> {
        let rows = rows.into_iter().map(|r| MemberTerms {
            rec_id: r.rec_id,
            dds_in2: r.dds_in2,
            bark_ratio: r.bark_ratio,
            height_increment_ft: r.height_increment_ft,
            mortality: MortalityLaw::FiveYearProbability(r.mortality_probability),
        }).collect();
        Self::bind_rows(slab, context, member, law, rows)
    }

    pub(crate) fn bind_rows(
        slab: &WorldTreeSlab,
        context: StepContext,
        member: MemberId,
        law: Option<PartialCycleLaw>,
        mut rows: Vec<MemberTerms>,
    ) -> Result<Self, ProjectionError> {
        WorldKind::from_value(&context.world.to_value())
            .map_err(|_| ProjectionError::InvalidContext)?;
        GrowthCalendar::from_value(&context.calendar.to_value())
            .map_err(|_| ProjectionError::InvalidContext)?;
        MemberId::new(member.as_str()).map_err(|_| ProjectionError::InvalidContext)?;
        let stand = slab
            .stand(&context.list)
            .ok_or(ProjectionError::UnknownStand)?;
        rows.sort_unstable_by_key(|row| row.rec_id);
        if stand
            .record_ids()
            .iter()
            .copied()
            .ne(rows.iter().map(|row| row.rec_id))
        {
            return Err(ProjectionError::RecordRosterMismatch);
        }
        for row in &rows {
            if let MortalityLaw::AnnualHazard(rate) = row.mortality
                && (!rate.is_finite() || rate < 0.0)
            {
                return Err(ProjectionError::InvalidTerm(row.rec_id, "annual_hazard"));
            }
            for (field, value) in [
                ("dds_in2", row.dds_in2),
                ("height_increment_ft", row.height_increment_ft),
            ] {
                if !value.is_finite() || value < 0.0 {
                    return Err(ProjectionError::InvalidTerm(row.rec_id, field));
                }
            }
            if !(row.bark_ratio > 0.0 && row.bark_ratio <= 1.0) {
                return Err(ProjectionError::InvalidTerm(row.rec_id, "bark_ratio"));
            }
            if let MortalityLaw::FiveYearProbability(p5) = row.mortality
                && !(0.0..=1.0).contains(&p5)
            {
                return Err(ProjectionError::InvalidTerm(
                    row.rec_id,
                    "mortality_probability",
                ));
            }
        }
        Ok(Self {
            member,
            law,
            context,
            opening: stand.record_digest(),
            rows,
        })
    }

    /// Evaluate at 1–5 whole growth years from the bound opening. Subsequent annual
    /// steps require a fresh opening and recomputed member terms.
    pub fn project(
        &self,
        slab: &WorldTreeSlab,
        context: &StepContext,
        years: u8,
    ) -> Result<StandProjection, ProjectionError> {
        if !(1..=5).contains(&years) {
            return Err(ProjectionError::InvalidYears);
        }
        if context != &self.context {
            return Err(ProjectionError::ContextMismatch);
        }
        if years < 5 && self.law.is_none() {
            return Err(ProjectionError::PartialCycleUndeclared);
        }
        let stand = slab
            .stand(&context.list)
            .ok_or(ProjectionError::UnknownStand)?;
        if stand.record_digest() != self.opening {
            return Err(ProjectionError::OpeningChanged);
        }
        let mut trees = Vec::with_capacity(self.rows.len());
        let mut totals = StandTotals::default();
        for (i, row) in self.rows.iter().enumerate() {
            trees.push(project_tree(&stand, i, row, years, &mut totals)?);
        }
        Ok(StandProjection {
            member: self.member.clone(),
            context: context.clone(),
            opening: self.opening,
            years,
            summary: totals.finish(),
            trees,
        })
    }

    /// Project and commit one stand, retaining record identity and all metadata.
    ///
    /// `to` is the caller's actual ending growth boundary. It must follow `from`;
    /// this kernel does not equate a growth year with 365 days or establish that
    /// the supplied dates span `years` site-calendar years. Callers retain the
    /// returned context and bind freshly evaluated terms before the next step.
    ///
    /// The slab stores f32 while the member projection uses f64. Storage effects
    /// are reported separately from the biological flows. All validation and
    /// packing finishes before mutation. The public, mutable `StandProjection`
    /// is never accepted as an input to this commit.
    pub fn advance(
        &self,
        slab: &mut WorldTreeSlab,
        context: &StepContext,
        years: u8,
        to: ForestTime,
    ) -> Result<StandAdvance, ProjectionError> {
        if to <= context.from {
            return Err(ProjectionError::InvalidEndBoundary);
        }
        let projection = self.project(slab, context, years)?;
        let PackedProjection {
            records,
            storage,
            packing,
        } = pack_projection(slab, &projection)?;
        let closing = slab
            .replace_records(&context.list, self.opening, records)
            .map_err(ProjectionError::Storage)?;
        let mut closing_context = context.clone();
        closing_context.from = to;
        Ok(StandAdvance {
            projection,
            closing_context,
            closing,
            storage,
            packing,
        })
    }
}

/// Shared by single-stand and atomic batch advancement. This is deliberately
/// crate-private: mutable public reports are never accepted as commit inputs.
pub(crate) struct PackedProjection {
    pub records: Vec<TreeRecord>,
    pub storage: StandStorageSummary,
    pub packing: Vec<TreePackingAdjustment>,
}

pub(crate) fn pack_projection(
    slab: &WorldTreeSlab,
    projection: &StandProjection,
) -> Result<PackedProjection, ProjectionError> {
    let stand = slab
        .stand(&projection.context.list)
        .ok_or(ProjectionError::UnknownStand)?;
    if stand.record_digest() != projection.opening {
        return Err(ProjectionError::OpeningChanged);
    }
    if stand
        .record_ids()
        .iter()
        .copied()
        .ne(projection.trees.iter().map(|tree| tree.rec_id))
    {
        return Err(ProjectionError::RecordRosterMismatch);
    }
    let mut records = Vec::with_capacity(projection.trees.len());
    let mut packing = Vec::with_capacity(projection.trees.len());
    let mut stored_tpa = Sum::default();
    let mut stored_ba = Sum::default();
    let mut tpa_rounding = Sum::default();
    let mut ba_rounding = Sum::default();
    for (mut record, tree) in stand.records().zip(&projection.trees) {
        record.dbh_in = tree.dbh_in as f32;
        record.ht_ft = tree.ht_ft as f32;
        record.tpa = tree.surviving_tpa as f32;
        let dbh = f64::from(record.dbh_in);
        let tpa = f64::from(record.tpa);
        let adjustment = TreePackingAdjustment {
            rec_id: record.rec_id,
            dbh_in: dbh - tree.dbh_in,
            ht_ft: f64::from(record.ht_ft) - tree.ht_ft,
            tpa: tpa - tree.surviving_tpa,
        };
        const K: f64 = std::f64::consts::PI / 576.;
        stored_tpa.add(tpa);
        stored_ba.add(K * dbh * dbh * tpa);
        tpa_rounding.add(adjustment.tpa);
        // Difference of squares preserves a small packing effect that a
        // subtraction of two stand-scale basal areas could lose.
        ba_rounding.add(K * adjustment.dbh_in * (dbh + tree.dbh_in) * tree.surviving_tpa);
        ba_rounding.add(K * dbh * dbh * adjustment.tpa);
        records.push(record);
        packing.push(adjustment);
    }
    Ok(PackedProjection {
        records,
        storage: StandStorageSummary {
            closing_tpa: stored_tpa.total(),
            closing_ba_ft2_ac: stored_ba.total(),
            tpa_rounding: tpa_rounding.total(),
            ba_rounding_ft2_ac: ba_rounding.total(),
        },
        packing,
    })
}

#[derive(Debug, PartialEq)]
pub struct StandAdvance {
    /// The unrounded, conditional biological estimate.
    pub projection: StandProjection,
    pub closing_context: StepContext,
    pub closing: ContentHash,
    pub storage: StandStorageSummary,
    /// Signed f32-minus-f64 changes in canonical record order.
    pub packing: Vec<TreePackingAdjustment>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandStorageSummary {
    pub closing_tpa: f64,
    pub closing_ba_ft2_ac: f64,
    pub tpa_rounding: f64,
    pub ba_rounding_ft2_ac: f64,
}

/// Signed storage effects, in inches, feet and trees/ac; never biological flows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreePackingAdjustment {
    pub rec_id: u32,
    pub dbh_in: f64,
    pub ht_ft: f64,
    pub tpa: f64,
}

#[derive(Debug, PartialEq)]
pub struct StandProjection {
    pub member: MemberId,
    pub context: StepContext,
    pub opening: ContentHash,
    pub years: u8,
    pub summary: StandStepSummary,
    pub trees: Vec<ProjectedTree>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectedTree {
    pub rec_id: u32,
    pub dbh_in: f64,
    pub ht_ft: f64,
    pub surviving_tpa: f64,
    pub mortality_tpa: f64,
}

/// Expected tree density (trees/ac) and outside-bark basal area (ft²/ac).
/// Gross growth applies to all opening trees. Mortality removes basal area at
/// the projected diameter; closing is the basal area of surviving trees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StandStepSummary {
    pub opening_tpa: f64,
    pub mortality_tpa: f64,
    pub closing_tpa: f64,
    pub opening_ba_ft2_ac: f64,
    pub gross_growth_ba_ft2_ac: f64,
    pub mortality_ba_ft2_ac: f64,
    pub closing_ba_ft2_ac: f64,
}

// Neumaier summation retains small cohorts between much larger contributions.
// Sums and the per-record arithmetic are finite for the slab's f32/u32 bounds.
#[derive(Default)]
struct Sum {
    high: f64,
    low: f64,
}

impl Sum {
    fn add(&mut self, x: f64) {
        let next = self.high + x;
        self.low += if self.high.abs() >= x.abs() {
            (self.high - next) + x
        } else {
            (x - next) + self.high
        };
        self.high = next;
    }

    fn total(self) -> f64 {
        self.high + self.low
    }
}

#[derive(Default)]
struct StandTotals {
    opening_tpa: Sum,
    mortality_tpa: Sum,
    closing_tpa: Sum,
    opening_ba: Sum,
    gross_growth_ba: Sum,
    mortality_ba: Sum,
    closing_ba: Sum,
}

impl StandTotals {
    fn finish(self) -> StandStepSummary {
        StandStepSummary {
            opening_tpa: self.opening_tpa.total(),
            mortality_tpa: self.mortality_tpa.total(),
            closing_tpa: self.closing_tpa.total(),
            opening_ba_ft2_ac: self.opening_ba.total(),
            gross_growth_ba_ft2_ac: self.gross_growth_ba.total(),
            mortality_ba_ft2_ac: self.mortality_ba.total(),
            closing_ba_ft2_ac: self.closing_ba.total(),
        }
    }
}

/// Five-year inside-bark diameter increment from squared inside-bark growth.
pub(crate) fn inside_bark_increment(dbh: f64, ratio: f64, dds: f64) -> f64 {
    let dib = dbh * ratio;
    if dds == 0. {
        0.
    } else {
        dds / ((dib * dib + dds).sqrt() + dib)
    }
}

fn project_tree(
    stand: &StandView<'_>,
    i: usize,
    row: &MemberTerms,
    years: u8,
    totals: &mut StandTotals,
) -> Result<ProjectedTree, ProjectionError> {
    let tau = f64::from(years) / 5.;
    let dbh = f64::from(stand.diameters_in()[i]);
    let ratio = f64::from(row.bark_ratio);
    let diameter_growth = tau * inside_bark_increment(dbh, ratio, f64::from(row.dds_in2)) / ratio;
    let dbh_in = dbh + diameter_growth;
    let ht_ft = f64::from(stand.heights_ft()[i]) + tau * f64::from(row.height_increment_ft);
    for (field, value) in [("dbh_in", dbh_in), ("ht_ft", ht_ft)] {
        if value > f64::from(f32::MAX) {
            return Err(ProjectionError::OutsideSlabRange(row.rec_id, field));
        }
    }
    let opening_tpa = f64::from(stand.trees_per_acre()[i]);
    let (survival, mortality, tiny) = match row.mortality {
        MortalityLaw::AnnualHazard(rate) => {
            // Preserve survivors when the implied five-year death probability rounds to one.
            let log_survival = -f64::from(years) * rate;
            (log_survival.exp(), -log_survival.exp_m1(), false)
        }
        MortalityLaw::FiveYearProbability(p5) => {
            let tiny = years < 5 && p5 <= f64::EPSILON / 2.;
            if years == 5 || p5 == 1. || tiny {
                (1. - p5, p5, tiny)
            } else {
                let log_survival = tau * (-p5).ln_1p();
                (log_survival.exp(), -log_survival.exp_m1(), false)
            }
        }
    };
    let split = |stock: f64| {
        if tiny {
            // Scale the stock first to keep representable losses even for
            // subnormal p5. The first-order error here is below one ULP.
            let loss = (stock * tau) * mortality;
            (stock - loss, loss)
        } else {
            (stock * survival, stock * mortality)
        }
    };
    let (surviving_tpa, mortality_tpa) = split(opening_tpa);
    const BA_FACTOR: f64 = std::f64::consts::PI / 576.;
    let opening_ba = BA_FACTOR * dbh * dbh * opening_tpa;
    // Difference of squares, retaining a positive DDS smaller than a DBH ULP.
    let growth_ba = BA_FACTOR * diameter_growth * (2. * dbh + diameter_growth) * opening_tpa;
    let grown_ba = BA_FACTOR * dbh_in * dbh_in * opening_tpa;
    let (closing_ba, mortality_ba) = split(grown_ba);
    totals.opening_tpa.add(opening_tpa);
    totals.mortality_tpa.add(mortality_tpa);
    totals.closing_tpa.add(surviving_tpa);
    totals.opening_ba.add(opening_ba);
    totals.gross_growth_ba.add(growth_ba);
    totals.mortality_ba.add(mortality_ba);
    totals.closing_ba.add(closing_ba);
    Ok(ProjectedTree {
        rec_id: row.rec_id,
        dbh_in,
        ht_ft,
        surviving_tpa,
        mortality_tpa,
    })
}
