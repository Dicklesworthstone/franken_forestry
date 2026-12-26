//! Forward evaluation of supplied site-conditioned growth equations (partial BD-169).
//!
//! A species row evaluates five-year inside-bark DDS, Wykoff height increment
//! and an annual cloglog mortality hazard on the actual opening tree list.
//! The caller supplies the parameter draw and incorporates the fixed site
//! covariates into each intercept. This does not estimate or authenticate a fit.

mod contract;
pub mod ff_fallback;
pub mod three_pg_lite;
pub use contract::{
    AxisMember, AxisSelection, CoherenceBundle, CoherenceMode, DataLineage, DdsChain, DdsIn2,
    FamilyError, FluxAxis, FormLineage, GrowthFamily, GrowthKernelRow, GrowthModel, K_BA,
    MortalityProb, PairedValidity, PartialCycleLaw, SelectionContext, SiteDraw,
    SpatialLogResidual, SpatialResidualSpec, StepBoxCheck, StepOverride, StepRefusal,
    ValidityReport, WorldDraw, axis_support, check_kernel_determinism, paired_validity,
    parse_kernel_rows, spatial_factor, stand_metrics_from_stand, stand_metrics_from_view,
    step_checked, step_checked_with_box, step_selection, validate_growth_kernel_rows,
};

use crate::projection::{
    BoundFiveYearTerms, MemberTerms, MortalityLaw, ProjectionError, StepContext,
    inside_bark_increment,
};
use crate::state::{StandView, TreeRecord, WorldTreeSlab};
use fforest_core::ids::MemberId;
use fforest_core::lift::det;
use std::collections::BTreeMap;

/// Opening-tree effects after conditioning the intercept on site, eco unit and
/// water. Crown ratio is a fraction, DBH in inches, BA and larger BA in ft²/ac.
/// A zero coefficient omits its predictor (including otherwise undefined logs).
#[derive(Clone, Copy, Debug, Default)]
pub struct TreeEquation {
    pub intercept: f64,
    pub log_dbh: f64,
    pub dbh_squared: f64,
    pub log_crown_fraction: f64,
    pub relative_height: f64,
    pub basal_area: f64,
    pub larger_basal_area: f64,
}

impl TreeEquation {
    fn finite(self) -> bool {
        [self.intercept, self.log_dbh, self.dbh_squared, self.log_crown_fraction,
         self.relative_height, self.basal_area, self.larger_basal_area]
            .iter().all(|v| v.is_finite())
    }

    fn evaluate(self, tree: TreeRecord, dominant_height: f64, ba: f64, bal: f64) -> Result<f64, ModelError> {
        let d = f64::from(tree.dbh_in);
        let mut value = self.intercept + self.dbh_squared * d * d
            + self.basal_area * ba + self.larger_basal_area * bal;
        if self.log_dbh != 0.0 {
            if d == 0.0 { return Err(ModelError::UndefinedPredictor(tree.rec_id, "log_dbh")); }
            value += self.log_dbh * det::ln(d);
        }
        if self.log_crown_fraction != 0.0 {
            if tree.cr_pct == 0 { return Err(ModelError::UndefinedPredictor(tree.rec_id, "log_crown_fraction")); }
            value += self.log_crown_fraction * det::ln(f64::from(tree.cr_pct) / 100.0);
        }
        if self.relative_height != 0.0 {
            if dominant_height == 0.0 { return Err(ModelError::UndefinedPredictor(tree.rec_id, "relative_height")); }
            value += self.relative_height * (f64::from(tree.ht_ft) / dominant_height);
        }
        if !value.is_finite() { return Err(ModelError::NumericRange(tree.rec_id, "linear_predictor")); }
        Ok(value)
    }
}

/// Site-conditioned coefficients and inclusive opening support limits. Diameter
/// growth is exp(log_dds) for this draw. Wykoff height is 4.5 + exp(b0 + b1/(D+1)).
#[derive(Clone, Copy, Debug)]
pub struct SpeciesGrowth {
    pub species: u16,
    pub bark_ratio: f32,
    pub dbh_in: [f32; 2],
    pub stand_ba_ft2_ac: [f64; 2],
    pub log_dds: TreeEquation,
    pub log_annual_hazard: TreeEquation,
    pub height_b0: f64,
    pub height_b1: f64,
}

#[derive(Debug, PartialEq)]
pub enum ModelError {
    DuplicateSpecies(u16),
    InvalidCoefficients(u16),
    MissingSpecies { record: u32, species: u16 },
    OutsideSupport(u32, &'static str),
    UndefinedPredictor(u32, &'static str),
    NumericRange(u32, &'static str),
    Projection(ProjectionError),
}

/// Reusable equations for one caller-selected site. Every live species needs
/// its own supplied row; all species participate in competition.
pub struct SiteGrowthModel {
    member: MemberId,
    species: BTreeMap<u16, SpeciesGrowth>,
}

impl SiteGrowthModel {
    pub fn new(member: MemberId, rows: Vec<SpeciesGrowth>) -> Result<Self, ModelError> {
        let mut species = BTreeMap::new();
        for row in rows {
            if !(row.bark_ratio > 0.0 && row.bark_ratio <= 1.0)
                || !(row.dbh_in[0] >= 0.0 && row.dbh_in[0] <= row.dbh_in[1] && row.dbh_in[1].is_finite())
                || !(row.stand_ba_ft2_ac[0] >= 0.0 && row.stand_ba_ft2_ac[0] <= row.stand_ba_ft2_ac[1]
                    && row.stand_ba_ft2_ac[1].is_finite())
                || !row.log_dds.finite() || !row.log_annual_hazard.finite()
                || !row.height_b0.is_finite() || !row.height_b1.is_finite() || row.height_b1 > 0.0
            {
                return Err(ModelError::InvalidCoefficients(row.species));
            }
            if species.insert(row.species, row).is_some() {
                return Err(ModelError::DuplicateSpecies(row.species));
            }
        }
        Ok(Self { member, species })
    }

    /// Call at each boundary, after harvest. The result feeds the same project,
    /// advance, batch, regime and annual-cycle paths as supplied record terms.
    pub fn bind(&self, slab: &WorldTreeSlab, context: &StepContext) -> Result<BoundFiveYearTerms, ModelError> {
        let stand = slab.stand(&context.list).ok_or(ModelError::Projection(ProjectionError::UnknownStand))?;
        let order = stand.descending_size();
        let density = stand.density_in_order(&order);
        let top_height = dominant_height(&stand, &order);
        let mut rows = Vec::with_capacity(order.len());
        for (tree, bal) in stand.records().zip(density.larger_basal_area_ft2_ac) {
            // Zero-density placeholders left by harvest have no biological flows.
            if tree.tpa == 0.0 {
                rows.push(MemberTerms { rec_id: tree.rec_id, bark_ratio: 1.0, dds_in2: 0.0,
                    height_increment_ft: 0.0, mortality: MortalityLaw::AnnualHazard(0.0) });
                continue;
            }
            let row = self.species.get(&tree.species).ok_or(ModelError::MissingSpecies {
                record: tree.rec_id, species: tree.species
            })?;
            rows.push(row.terms(tree, top_height, density.basal_area_ft2_ac, bal)?);
        }
        BoundFiveYearTerms::bind_rows(slab, context.clone(), self.member.clone(),
            Some(PartialCycleLaw::CompoundSurvivalLinearIncrements), rows).map_err(ModelError::Projection)
    }
}

// TPA-weighted mean height of the 40 largest live trees/ac (all if fewer).
// At the cutoff diameter every tied cohort contributes the same fraction.
fn dominant_height(stand: &StandView<'_>, order: &[usize]) -> f64 {
    let diameters = stand.diameters_in();
    let mut height_sum = 0.0;
    let mut selected: f64 = 0.0;
    for group in order.chunk_by(|&i, &j| diameters[i] == diameters[j]) {
        let mut tpa = 0.0;
        let mut weighted_height = 0.0;
        for &i in group {
            let count = f64::from(stand.trees_per_acre()[i]);
            tpa += count;
            weighted_height += count * f64::from(stand.heights_ft()[i]);
        }
        if tpa > 0.0 {
            let count = tpa.min(40.0 - selected);
            height_sum += (weighted_height / tpa) * count;
            selected += count;
        }
        if selected >= 40.0 { break; }
    }
    if selected > 0.0 { height_sum / selected } else { 0.0 }
}

impl SpeciesGrowth {
    fn terms(&self, tree: TreeRecord, top: f64, ba: f64, bal: f64) -> Result<MemberTerms, ModelError> {
        if !(self.dbh_in[0]..=self.dbh_in[1]).contains(&tree.dbh_in) {
            return Err(ModelError::OutsideSupport(tree.rec_id, "dbh_in"));
        }
        if !(self.stand_ba_ft2_ac[0]..=self.stand_ba_ft2_ac[1]).contains(&ba) {
            return Err(ModelError::OutsideSupport(tree.rec_id, "stand_ba_ft2_ac"));
        }
        let dds = det::exp(self.log_dds.evaluate(tree, top, ba, bal)?) as f32;
        let rate = det::exp(self.log_annual_hazard.evaluate(tree, top, ba, bal)?);
        if !(dds.is_finite() && dds > 0.0) { return Err(ModelError::NumericRange(tree.rec_id, "dds_in2")); }
        if !(rate.is_finite() && rate > 0.0) { return Err(ModelError::NumericRange(tree.rec_id, "annual_hazard")); }
        let ratio = f64::from(self.bark_ratio);
        let d = f64::from(tree.dbh_in);
        let increment = inside_bark_increment(d, ratio, f64::from(dds)) / ratio;
        let ending = d + 1.0 + increment;
        // H(D+increment) - H(D), avoiding cancellation in both differences.
        let log_delta = (-self.height_b1 / (d + 1.0)) * (increment / ending);
        let height = if self.height_b1 == 0.0 { 0.0 } else {
            det::exp(self.height_b0 + self.height_b1 / ending) * -det::expm1(-log_delta)
        };
        let packed_height = height as f32;
        if !packed_height.is_finite() || (packed_height == 0.0 && self.height_b1 != 0.0) {
            return Err(ModelError::NumericRange(tree.rec_id, "height_increment_ft"));
        }
        Ok(MemberTerms { rec_id: tree.rec_id, dds_in2: dds, bark_ratio: self.bark_ratio,
            height_increment_ft: packed_height, mortality: MortalityLaw::AnnualHazard(rate) })
    }
}
