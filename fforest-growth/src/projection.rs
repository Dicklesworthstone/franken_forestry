//! Read-only partial-cycle projection of caller-supplied five-year model terms (ADR-GROW-07).

use crate::state::{StandView, TreeListKey, WorldTreeSlab};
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
    /// FFOREST-REF-702, five-year member has no declared partial-cycle law.
    PartialCycleUndeclared,
    RecordRosterMismatch,
    InvalidTerm(u32, &'static str),
    OutsideSlabRange(u32, &'static str),
}

/// Immutable terms bound to the model, world, date, list and exact opening records.
pub struct BoundFiveYearTerms {
    member: MemberId,
    law: Option<PartialCycleLaw>,
    context: StepContext,
    opening: ContentHash,
    rows: Vec<FiveYearTerms>,
}

impl BoundFiveYearTerms {
    pub fn bind(
        slab: &WorldTreeSlab,
        context: StepContext,
        member: MemberId,
        law: Option<PartialCycleLaw>,
        mut rows: Vec<FiveYearTerms>,
    ) -> Result<Self, ProjectionError> {
        WorldKind::from_value(&context.world.to_value()).map_err(|_| ProjectionError::InvalidContext)?;
        GrowthCalendar::from_value(&context.calendar.to_value()).map_err(|_| ProjectionError::InvalidContext)?;
        MemberId::new(member.as_str()).map_err(|_| ProjectionError::InvalidContext)?;
        let stand = slab.stand(&context.list).ok_or(ProjectionError::UnknownStand)?;
        rows.sort_unstable_by_key(|row| row.rec_id);
        if stand.record_ids().iter().copied().ne(rows.iter().map(|row| row.rec_id)) {
            return Err(ProjectionError::RecordRosterMismatch);
        }
        for row in &rows {
            for (field, value) in [("dds_in2", row.dds_in2), ("height_increment_ft", row.height_increment_ft)] {
                if !value.is_finite() || value < 0.0 {
                    return Err(ProjectionError::InvalidTerm(row.rec_id, field));
                }
            }
            if !(row.bark_ratio > 0.0 && row.bark_ratio <= 1.0) {
                return Err(ProjectionError::InvalidTerm(row.rec_id, "bark_ratio"));
            }
            if !(0.0..=1.0).contains(&row.mortality_probability) {
                return Err(ProjectionError::InvalidTerm(row.rec_id, "mortality_probability"));
            }
        }
        Ok(Self { member, law, context, opening: stand.record_digest(), rows })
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
        let stand = slab.stand(&context.list).ok_or(ProjectionError::UnknownStand)?;
        if stand.record_digest() != self.opening {
            return Err(ProjectionError::OpeningChanged);
        }
        let mut trees = Vec::with_capacity(self.rows.len());
        for (i, row) in self.rows.iter().enumerate() {
            trees.push(project_tree(&stand, i, row, years)?);
        }
        Ok(StandProjection {
            member: self.member.clone(),
            context: context.clone(),
            opening: self.opening,
            years,
            trees,
        })
    }
}

#[derive(Debug, PartialEq)]
pub struct StandProjection {
    pub member: MemberId,
    pub context: StepContext,
    pub opening: ContentHash,
    pub years: u8,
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

fn project_tree(
    stand: &StandView<'_>,
    i: usize,
    row: &FiveYearTerms,
    years: u8,
) -> Result<ProjectedTree, ProjectionError> {
    let tau = f64::from(years) / 5.;
    let dbh = f64::from(stand.diameters_in()[i]);
    let ratio = f64::from(row.bark_ratio);
    let dib = dbh * ratio;
    let dds = f64::from(row.dds_in2);
    // Rationalizing sqrt(DIB² + DDS) - DIB avoids cancellation at small increments.
    let dg5 = if dds == 0. { 0. } else { dds / ((dib * dib + dds).sqrt() + dib) };
    let dbh_in = dbh + tau * dg5 / ratio;
    let ht_ft = f64::from(stand.heights_ft()[i]) + tau * f64::from(row.height_increment_ft);
    for (field, value) in [("dbh_in", dbh_in), ("ht_ft", ht_ft)] {
        if value > f64::from(f32::MAX) {
            return Err(ProjectionError::OutsideSlabRange(row.rec_id, field));
        }
    }
    let p5 = row.mortality_probability;
    let opening_tpa = f64::from(stand.trees_per_acre()[i]);
    let (surviving_tpa, mortality_tpa) = if years == 5 || p5 == 1. {
        (opening_tpa * (1. - p5), opening_tpa * p5)
    } else if p5 <= f64::EPSILON / 2. {
        // First-order loss has sub-ULP relative error here. Apply the time
        // fraction to stock first: multiplying a subnormal p5 by tau can
        // otherwise erase a representable stand-level loss.
        {
            let loss = (opening_tpa * tau) * p5;
            (opening_tpa - loss, loss)
        }
    } else {
        let log_survival = tau * (-p5).ln_1p();
        (opening_tpa * log_survival.exp(), opening_tpa * -log_survival.exp_m1())
    };
    Ok(ProjectedTree {
        rec_id: row.rec_id,
        dbh_in,
        ht_ft,
        surviving_tpa,
        mortality_tpa,
    })
}
