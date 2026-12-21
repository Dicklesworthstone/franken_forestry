//! Wykoff height and count-based ingrowth on their separate rosters.
use super::joint::CountyBlock;
use super::linear::{self, Observation, Response};
use super::terms::Predictors;
use super::{
    CONDITION_TERMS, ConditionShare, ConditionTerms, DbhIn, ExposureYears, HEIGHT_TERMS,
    MfiaDesign, Regression, Selection, SiteTerms, bad,
};
use fforest_core::kernelctl::{KernelCtl, KernelStop, WorkMeter};
use fforest_core::lift::det;

pub const SUBPLOT_TPA: f64 = 6.018_046;

#[derive(Clone, Debug, PartialEq)]
pub struct Wykoff {
    fit: Regression,
}

impl Wykoff {
    pub fn fit(&self) -> &Regression {
        &self.fit
    }

    /// Estimate height in feet from outside-bark diameter in inches.
    ///
    /// ```compile_fail,E0308
    /// use fforest_growth::fit::mfia::{SiteIndexFt, SiteTerms, Wykoff};
    /// fn wrong_measurement(model: &Wykoff, site: &SiteTerms) {
    ///     let _ = model.height_ft(site, SiteIndexFt(65.0));
    /// }
    /// ```
    pub fn height_ft(&self, site: &SiteTerms, dbh_in: DbhIn) -> Result<f64, KernelStop> {
        let eta = self.fit.linear(Predictors::Height(site, dbh_in.0))?;
        let h = 4.5 + det::exp(eta);
        if !h.is_finite() || h <= 4.5 {
            return Err(bad("growth.mfia.height").into());
        }
        Ok(h)
    }

    pub fn increment_ft(
        &self,
        site: &SiteTerms,
        initial_dbh_in: DbhIn,
        final_dbh_in: DbhIn,
    ) -> Result<f64, KernelStop> {
        Ok(self.height_ft(site, final_dbh_in)? - self.height_ft(site, initial_dbh_in)?)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PoissonIngrowth {
    fit: Regression,
    selection: Selection,
    median_dbh_in: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entrants {
    pub expected_subplot_count: f64,
    pub dbh_in: f64,
    pub tpa_per_tree: f64,
}

impl PoissonIngrowth {
    pub fn fit(&self) -> &Regression {
        &self.fit
    }
    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Predicted count on the sampled share. The per-tree expansion is
    /// separate from both the model offset and any stand-level aggregation.
    ///
    /// ```compile_fail,E0308
    /// use fforest_growth::fit::mfia::{ConditionShare, ConditionTerms, ExposureYears, PoissonIngrowth};
    /// fn swapped(model: &PoissonIngrowth, terms: &ConditionTerms) {
    ///     let _ = model.predict(terms, ConditionShare(0.5), ExposureYears(0.25));
    /// }
    /// ```
    pub fn predict(
        &self,
        terms: &ConditionTerms,
        remper_y: ExposureYears,
        condprop: ConditionShare,
    ) -> Result<Entrants, KernelStop> {
        let remper_y = remper_y.0;
        let condprop = condprop.0;
        if !(remper_y.is_finite()
            && remper_y > 0.
            && condprop > 0.
            && condprop <= 1.
            && terms.ba_ft2_ac.is_finite()
            && terms.ba_ft2_ac >= 0.0
            && terms.si_ft.is_finite()
            && terms.si_ft > 0.0)
        {
            return Err(bad("growth.mfia.ingrowth_exposure").into());
        }
        let log_rate = self.fit.linear(Predictors::Condition(terms))?;
        let expected_subplot_count = det::exp(log_rate + det::ln(remper_y * condprop));
        if !expected_subplot_count.is_finite() || expected_subplot_count <= 0. {
            return Err(bad("growth.mfia.ingrowth_prediction").into());
        }
        Ok(Entrants {
            expected_subplot_count,
            dbh_in: self.median_dbh_in,
            tpa_per_tree: SUBPLOT_TPA,
        })
    }
}

impl MfiaDesign {
    /// Equal-weight least squares on ln(height in feet - 4.5). The
    /// transformed model is linear, including its reciprocal-diameter term.
    pub fn fit_height(&self, ctl: &KernelCtl<'_>) -> Result<Wykoff, KernelStop> {
        Ok(self.height_with_meter(&mut ctl.meter())?.0)
    }

    pub(super) fn height_with_meter(
        &self,
        meter: &mut WorkMeter<'_>,
    ) -> Result<(Wykoff, CountyBlock), KernelStop> {
        meter.checkpoint()?;
        let rows: Vec<_> = self
            .heights
            .iter()
            .map(|h| Observation {
                id: h.id,
                input: Predictors::Height(&h.site, h.dbh_in),
                response: Response::LogHeight(det::ln(h.height_ft - 4.5)),
                stems: 1,
            })
            .collect();
        let (fit, block) = linear::fit(&rows, &HEIGHT_TERMS, meter)?;
        Ok((Wykoff { fit }, block))
    }

    /// Fit a full forward path on the seven condition terms and refit
    /// the selected model on the training cut. One meter covers every fit.
    pub fn fit_ingrowth(&self, ctl: &KernelCtl<'_>) -> Result<PoissonIngrowth, KernelStop> {
        Ok(self.ingrowth_with_meter(&mut ctl.meter())?.0)
    }

    pub(super) fn ingrowth_with_meter(
        &self,
        meter: &mut WorkMeter<'_>,
    ) -> Result<(PoissonIngrowth, CountyBlock), KernelStop> {
        meter.checkpoint()?;
        let median_dbh_in = self
            .median_entrant_dbh_in()
            .ok_or_else(|| bad("growth.mfia.no_entrants"))?;
        let rows: Vec<_> = self
            .ingrowth
            .iter()
            .map(|c| Observation {
                id: c.id,
                input: Predictors::Condition(&c.terms),
                response: Response::Count {
                    y: c.count as f64,
                    log_exposure: det::ln(c.exposure_y),
                    log_factorial: (2..=c.count).map(|n| det::ln(n as f64)).sum(),
                },
                stems: c.initial_loblolly,
            })
            .collect();
        let (fit, selection, block) = linear::select(&rows, &CONDITION_TERMS, meter)?;
        Ok((
            PoissonIngrowth {
                fit,
                selection,
                median_dbh_in,
            },
            block,
        ))
    }
}
