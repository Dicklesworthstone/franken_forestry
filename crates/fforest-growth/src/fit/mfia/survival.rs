//! M-FIA cloglog mortality with explicit independent censoring.
use super::super::MortalityEstimand;
use super::joint::CountyBlock;
use super::linear::{self, Observation, Response};
use super::terms::Predictors;
use super::{ExposureYears, MfiaDesign, Regression, Selection, TREE_TERMS, TreeTerms, bad};
use fforest_core::kernelctl::{KernelCtl, KernelStop, WorkMeter};
use fforest_core::lift::det;

#[derive(Clone, Debug, PartialEq)]
pub struct CloglogMortality {
    fit: Regression,
    selection: Selection,
    missing_status: usize,
    missing_predictors: usize,
}

pub(super) fn independent_censoring() -> MortalityEstimand {
    MortalityEstimand::IndependentCensoring {
        assumption:
            "Removal and death times are independent given the recorded initial predictors.".into(),
    }
}

impl CloglogMortality {
    pub fn fit(&self) -> &Regression {
        &self.fit
    }

    /// The point prediction for each held stem is its probability of
    /// dying over the full REMPER. Its loss uses the actual censoring.
    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    pub fn missing_status(&self) -> usize {
        self.missing_status
    }
    pub fn missing_predictors(&self) -> usize {
        self.missing_predictors
    }

    pub fn estimand(&self) -> MortalityEstimand {
        independent_censoring()
    }

    /// Annual log hazard, before applying elapsed exposure.
    pub fn log_hazard(&self, tree: TreeTerms<'_>) -> Result<f64, KernelStop> {
        self.fit.linear(Predictors::Tree(tree))
    }

    pub fn probability(
        &self,
        tree: TreeTerms<'_>,
        years: ExposureYears,
    ) -> Result<f64, KernelStop> {
        let years = years.0;
        if !years.is_finite() || years < 0. {
            return Err(bad("growth.mfia.mortality_years").into());
        }
        let eta = self.log_hazard(tree)?;
        if years == 0. {
            return Ok(0.);
        }
        Ok(-det::expm1(-det::exp(eta + det::ln(years))))
    }
}

impl MfiaDesign {
    /// Use the same known-predictor roster for every trial. Stems with a
    /// death interval contribute S(lo)-S(hi). Removals contribute survival
    /// to removal, or survival to half the period for unknown timing.
    pub fn fit_mortality(&self, ctl: &KernelCtl<'_>) -> Result<CloglogMortality, KernelStop> {
        Ok(self.mortality_with_meter(&mut ctl.meter())?.0)
    }

    pub(super) fn mortality_with_meter(
        &self,
        meter: &mut WorkMeter<'_>,
    ) -> Result<(CloglogMortality, CountyBlock), KernelStop> {
        meter.checkpoint()?;
        let rows: Vec<_> = self
            .stems
            .iter()
            .map(|s| Observation {
                id: s.id,
                input: Predictors::Tree(TreeTerms::from(s)),
                response: Response::Mortality {
                    years: s.remper_y,
                    censoring: s.censoring,
                },
                stems: 1,
            })
            .collect();
        let (fit, selection, block) = linear::select(&rows, &TREE_TERMS, meter)?;
        Ok((
            CloglogMortality {
                fit,
                selection,
                missing_status: self.support.missing_status,
                missing_predictors: self.support.excluded_mortality,
            },
            block,
        ))
    }
}
