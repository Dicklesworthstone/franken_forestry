//! In-memory M-FIA design (§14.1, BD-169). FMT-FIAPAIR-1 describes current
//! conditions. The caller must still have the previous visit, condition links
//! and the sampled plot basis of each initial stem. These additional inputs are
//! never a new wire format and never contain source plot or tree keys.

mod baseline;
mod calibration;
mod cv;
mod diameter;
mod form;
mod joint;
mod lineage;
mod linear;
mod measurements;
mod models;
mod project;
mod roster;
mod survival;
mod terms;
#[cfg(test)]
mod tests;

pub use crate::state::DbhIn;
pub use baseline::{Baseline, PlotBasis, PreviousCondition, PreviousVisit, Publication};
pub use calibration::{MfiaCalibration, MfiaCandidate};
pub use cv::{FOLDS, HeldPrediction, PathStep, Selection, county_folds};
pub use diameter::{DiameterProtocol, SurvivorGrowth};
use fforest_core::data_contract::{
    CensoringRecord, EcoUnitCode, EvalType, FiaHoldoutManifest, FiaPairCorpus, StateCode,
};
use fforest_core::ids::{Digest32, Fips, Sha256};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::ForestTime;
pub use form::MfiaForm;
pub use joint::MfiaFit;
pub use linear::Regression;
pub use models::{Entrants, PoissonIngrowth, SUBPLOT_TPA, Wykoff};
pub use project::{MfiaCycle, MfiaForecast, MfiaOpening, MfiaStemChange};
use std::collections::{BTreeMap, BTreeSet};
pub use survival::CloglogMortality;
pub use terms::{CONDITION_TERMS, Columns, EcoCoding, HEIGHT_TERMS, TREE_TERMS, Term, TreeTerms};

fn bad(where_: &str) -> Refusal {
    Refusal::at(REF_218, where_).expect("registered integrity refusal")
}

/// Site index in feet at the reference age. The opening requires a positive value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiteIndexFt(pub f64);

/// Exposure in years, including fractional remeasurement intervals and
/// scaled hazard exposures. A zero interval is valid for survival and
/// diameter change. A count model needs positive exposure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExposureYears(pub f64);

/// Fraction of a sampled subplot occupied by this condition, in `(0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConditionShare(pub f64);

/// Standard normal variate before multiplication by the fitted log residual SD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiameterShock(pub f64);

/// A measured site on the preceding visit and the subsequent county weather.
#[derive(Clone, Debug, PartialEq)]
pub struct SiteTerms {
    pub slope: f64,
    pub slope_cos_aspect: f64,
    pub slope_sin_aspect: f64,
    /// None is a separate ecological level, including for prediction.
    pub eco: Option<EcoUnitCode>,
    pub water_mm_y: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConditionTerms {
    pub site: SiteTerms,
    pub si_ft: f64,
    pub ba_ft2_ac: f64,
}

/// One previous condition can have several descendants. Its identity, exposure
/// and initial competition occur once, regardless of that split.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConditionId {
    pub county: Fips,
    pub pair_id: Digest32,
    pub previous_id: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IngrowthObservation {
    pub id: ConditionId,
    /// Count used for training-fold ecological pooling, never an outcome.
    pub initial_loblolly: usize,
    pub terms: ConditionTerms,
    pub exposure_y: f64,
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeightObservation {
    pub id: ConditionId,
    pub site: SiteTerms,
    pub site_tree: bool,
    pub dbh_in: f64,
    pub height_ft: f64,
}

/// Common known-predictor roster. Deaths and removals contribute to
/// mortality. Survivors also supply a second diameter, including declines.
#[derive(Clone, Debug, PartialEq)]
pub struct StemObservation {
    pub id: ConditionId,
    pub condition: ConditionTerms,
    pub remper_y: f64,
    pub initial_dbh_in: f64,
    pub final_dbh_in: Option<f64>,
    pub ln_crown_fraction: f64,
    pub relht: f64,
    pub pbal_ft2_ac: f64,
    pub censoring: CensoringRecord,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Support {
    pub previous_conditions: usize,
    pub eligible_conditions: usize,
    pub new_conditions: usize,
    pub initial_all_species: usize,
    pub initial_loblolly: usize,
    pub missing_status: usize,
    /// Missing candidates on initially live loblolly of known status.
    pub excluded_mortality: usize,
    /// Subset of excluded_mortality with a second live observation.
    pub excluded_growth: usize,
    pub excluded_ingrowth_conditions: usize,
    pub excluded_heights: usize,
    pub nonpositive_increments: usize,
}

/// Validated inputs for separate per-submodel selection. No fitted card or
/// production authority is inferred from a well-formed design.
#[derive(Clone, Debug, PartialEq)]
pub struct MfiaDesign {
    snapshot: Sha256,
    evalids: Vec<(StateCode, EvalType, u32)>,
    volume_edition: String,
    lineages: BTreeSet<Digest32>,
    holdout: Digest32,
    pairs: usize,
    cut: ForestTime,
    stems: Vec<StemObservation>,
    ingrowth: Vec<IngrowthObservation>,
    entrant_dbh_in: Vec<f64>,
    heights: Vec<HeightObservation>,
    initial_by_county: BTreeMap<Fips, (f64, f64)>,
    support: Support,
}

impl MfiaDesign {
    /// Publications are the selected training rows of the evaluation receipt.
    /// This verifies their exact correspondence and cut. Authenticating the
    /// receipt and selecting the latest edition remain the caller's tasks.
    #[allow(clippy::result_large_err)]
    pub fn build(
        train: &FiaPairCorpus,
        manifest: &FiaHoldoutManifest,
        publications: &[Publication],
        baselines: &[Baseline],
    ) -> Result<Self, Refusal> {
        super::check_holdout_lineage(train, manifest)?;
        baseline::check_publications(train, publications)?;
        let mut evalids = train.evalids.clone();
        evalids.sort_unstable();
        let mut result = Self {
            snapshot: train.snapshot_sha256,
            evalids,
            volume_edition: train.volume_edition.clone(),
            lineages: train.pairs.iter().map(|p| p.lineage).collect(),
            holdout: train.holdout,
            pairs: train.pairs.len(),
            cut: train.as_of,
            stems: Vec::new(),
            ingrowth: Vec::new(),
            entrant_dbh_in: Vec::new(),
            heights: Vec::new(),
            initial_by_county: BTreeMap::new(),
            support: Support::default(),
        };
        let mut pairs: Vec<_> = train.pairs.iter().collect();
        pairs.sort_unstable_by_key(|row| (row.county, row.id));
        let index = baseline::index(baselines, pairs.len())?;
        for row in pairs {
            let linked = index
                .get(&row.id)
                .ok_or_else(|| bad("growth.mfia.missing_baseline"))?;
            baseline::collect(linked, row, &mut result)?;
        }
        result.entrant_dbh_in.sort_unstable_by(f64::total_cmp);
        Ok(result)
    }

    pub fn support(&self) -> &Support {
        &self.support
    }

    pub fn mortality(&self) -> &[StemObservation] {
        &self.stems
    }

    pub fn growth(&self) -> impl Iterator<Item = &StemObservation> {
        self.stems.iter().filter(|s| s.final_dbh_in.is_some())
    }

    pub fn ingrowth(&self) -> &[IngrowthObservation] {
        &self.ingrowth
    }

    pub fn heights(&self) -> &[HeightObservation] {
        &self.heights
    }

    /// Includes initially live loblolly before exclusions for missing predictors.
    pub fn initial_range_in(&self) -> Option<(f64, f64)> {
        self.initial_by_county
            .values()
            .copied()
            .reduce(|(a, b), (c, d)| (a.min(c), b.max(d)))
    }

    pub fn median_entrant_dbh_in(&self) -> Option<f64> {
        let n = self.entrant_dbh_in.len();
        (n > 0).then(|| self.entrant_dbh_in[(n - 1) / 2].midpoint(self.entrant_dbh_in[n / 2]))
    }
}
