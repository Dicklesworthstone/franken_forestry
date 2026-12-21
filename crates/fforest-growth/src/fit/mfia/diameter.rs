//! Survivor growth on the latent diameter scale. The caller supplies an
//! externally reviewed protocol. These functions cannot approve a source,
//! consult quarantine, grant a gate or issue a card.
mod likelihood;
mod newton;
#[cfg(test)]
pub(super) mod tests;

use super::cv;
use super::joint::CountyBlock;
use super::terms::Predictors;
use super::{
    DiameterShock, ExposureYears, MfiaDesign, Regression, Selection, TREE_TERMS, TreeTerms, bad,
};
use crate::fit::cluster::Cr1Covariance;
use crate::fit::contract;
use crate::fit::eiv::{D0Domain, EivConfig, EndpointLaw, quadrature_tables};
use crate::fit::{GrowthEstimand, GrowthEstimatorKind, GrowthFitContract, HeightChangeRule};
use fforest_core::data_contract::FIA_UNIT_INCHES;
use fforest_core::ids::{Digest32, Fips, SourceRef};
use fforest_core::kernelctl::{KernelCtl, KernelStop, WorkMeter};
use fforest_core::lift::det;
use fforest_core::units::QtyValue;
use std::collections::BTreeSet;

/// Filed values, with one reference for each. No measurement defaults.
/// The bark ratio uses the same precision as the projection interface.
#[derive(Clone, Debug, PartialEq)]
pub struct DiameterProtocol {
    pub meas_sd: QtyValue,
    pub qa_source: SourceRef,
    pub bark_ratio: f32,
    pub bark_source: SourceRef,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SurvivorGrowth {
    protocol: DiameterProtocol,
    contract: GrowthFitContract,
    domain: D0Domain,
    fit: Regression,
    selection: Selection,
    log_sigma_zeta: f64,
    full_covariance: Cr1Covariance,
    nonpositive: usize,
    excluded: usize,
}

impl DiameterProtocol {
    fn checked(&self, domain: D0Domain) -> Result<(GrowthFitContract, EivConfig), KernelStop> {
        if self.qa_source.0 == Digest32::default()
            || self.bark_source.0 == Digest32::default()
            || !self.meas_sd.bases.is_empty()
        {
            return Err(bad("growth.mfia.protocol").into());
        }
        let law = EndpointLaw::AdrGrow07InsideBark {
            bark_ratio: f64::from(self.bark_ratio),
        };
        law.validate()?;
        domain.validate()?;
        let contract = GrowthFitContract {
            estimand: GrowthEstimand::SurvivorConditional,
            mortality_estimand: super::survival::independent_censoring(),
            includes_nonpositive: true,
            // The design already refuses other measurement-height protocols.
            height_change_rule: HeightChangeRule::ExcludeAndCount,
            estimator: GrowthEstimatorKind::LatentEndpointEiv {
                meas_sd: self.meas_sd.clone(),
                rounding: QtyValue {
                    v: 0.1,
                    unit: FIA_UNIT_INCHES,
                    bases: Default::default(),
                },
            },
        };
        let estimator = contract::check(&contract)?.estimator;
        Ok((
            contract,
            EivConfig {
                estimator,
                law,
                d0_domain: domain,
            },
        ))
    }
}

impl SurvivorGrowth {
    pub fn protocol(&self) -> &DiameterProtocol {
        &self.protocol
    }
    pub fn contract(&self) -> &GrowthFitContract {
        &self.contract
    }
    pub fn domain(&self) -> D0Domain {
        self.domain
    }
    pub fn fit(&self) -> &Regression {
        &self.fit
    }
    pub fn sigma_zeta(&self) -> f64 {
        det::exp(self.log_sigma_zeta)
    }
    pub(super) fn log_sigma_zeta(&self) -> f64 {
        self.log_sigma_zeta
    }
    /// County CR1 over coefficients in reported units, then ln(sigma_zeta).
    pub fn joint_covariance(&self) -> &Cr1Covariance {
        &self.full_covariance
    }
    pub fn nonpositive(&self) -> usize {
        self.nonpositive
    }
    pub fn missing_predictors(&self) -> usize {
        self.excluded
    }
    /// Held point predictions are outside-bark increments, in inches,
    /// for each stem's elapsed time. Loss integrates both measurements.
    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Expected outside-bark diameter increment conditional on survival.
    pub fn increment_in(
        &self,
        tree: TreeTerms<'_>,
        remper_y: ExposureYears,
    ) -> Result<f64, KernelStop> {
        let eta = self.fit.linear(Predictors::Tree(tree))?;
        let law = EndpointLaw::AdrGrow07InsideBark {
            bark_ratio: f64::from(self.protocol.bark_ratio),
        };
        expected_increment(tree.dbh_in, remper_y.0, eta, self.sigma_zeta(), law)
    }

    /// Squared inside-bark increment for one standardized normal draw over
    /// a five-year period. Partial periods scale diameter, not this value.
    pub fn dds5_in2(&self, tree: TreeTerms<'_>, z: DiameterShock) -> Result<f64, KernelStop> {
        let eta = self.fit.linear(Predictors::Tree(tree))?;
        let dds = det::exp(eta + self.sigma_zeta() * z.0);
        if !dds.is_finite() || dds <= 0. {
            return Err(invalid());
        }
        Ok(dds)
    }
}

fn invalid() -> KernelStop {
    bad("growth.mfia.diameter").into()
}

fn expected_increment(
    dbh_in: f64,
    period: f64,
    eta: f64,
    sigma: f64,
    law: EndpointLaw,
) -> Result<f64, KernelStop> {
    if !period.is_finite() || period < 0. {
        return Err(invalid());
    }
    if period == 0. {
        return Ok(0.);
    }
    let q = quadrature_tables();
    let mut increment = 0.;
    for (z, w) in q.gh32_normal_nodes.into_iter().zip(q.gh32_normal_weights) {
        let dds = det::exp(eta + sigma * z);
        if !dds.is_finite() || dds <= 0. {
            return Err(invalid());
        }
        increment += w * (law.eval_d1(dbh_in, period, dds) - dbh_in);
    }
    if !increment.is_finite() || increment < 0. {
        return Err(invalid());
    }
    Ok(increment)
}

impl MfiaDesign {
    /// Previous live DBH extrema precede missing-predictor and status
    /// exclusions. Relearn the bounds on the training side of each fold.
    fn domain_without(&self, held: &BTreeSet<Fips>) -> Result<D0Domain, KernelStop> {
        self.initial_by_county
            .iter()
            .filter(|(c, _)| !held.contains(*c))
            .map(|(_, r)| D0Domain {
                min_in: r.0,
                max_in: r.1,
            })
            .reduce(|a, b| D0Domain {
                min_in: a.min_in.min(b.min_in),
                max_in: a.max_in.max(b.max_in),
            })
            .ok_or_else(invalid)
    }

    pub fn fit_growth(
        &self,
        protocol: Option<&DiameterProtocol>,
        ctl: &KernelCtl<'_>,
    ) -> Result<SurvivorGrowth, KernelStop> {
        Ok(self.growth_with_meter(protocol, &mut ctl.meter())?.0)
    }

    pub(super) fn growth_with_meter(
        &self,
        protocol: Option<&DiameterProtocol>,
        meter: &mut WorkMeter<'_>,
    ) -> Result<(SurvivorGrowth, CountyBlock), KernelStop> {
        meter.checkpoint()?;
        let protocol = protocol.ok_or_else(|| bad("growth.mfia.no_measurement_protocol"))?;
        let domain = self.domain_without(&BTreeSet::new())?;
        let (contract, config) = protocol.checked(domain)?;
        let rows: Vec<_> = self.growth().collect();
        let ids: Vec<_> = rows.iter().map(|r| r.id).collect();
        let selection = cv::forward(&ids, &TREE_TERMS, meter, |terms, fold, meter| {
            let held = fold.test.iter().map(|&i| ids[i].county).collect();
            let d0_domain = self.domain_without(&held)?;
            d0_domain.validate()?;
            let cfg = EivConfig {
                d0_domain,
                ..config
            };
            let model = newton::fit(&rows, &fold.train, terms, cfg, meter, false)?;
            fold.test
                .iter()
                .map(|&i| model.held(rows[i], cfg))
                .collect()
        })?;
        let all: Vec<_> = (0..rows.len()).collect();
        let model = newton::fit(&rows, &all, &selection.terms(), config, meter, true)?;
        let block = model.block.ok_or_else(invalid)?;
        let full_covariance = block.covariance()?;
        let fit = Regression {
            covariance: full_covariance.submatrix(model.beta.len())?,
            columns: model.columns,
            coefficients: model.beta,
            observations: rows.len(),
            iterations: model.iterations,
            max_abs_score: model.max_score,
        };
        meter.checkpoint()?;
        Ok((
            SurvivorGrowth {
                protocol: protocol.clone(),
                contract,
                domain,
                fit,
                selection,
                full_covariance,
                log_sigma_zeta: model.log_sigma,
                nonpositive: self.support.nonpositive_increments,
                excluded: self.support.excluded_growth,
            },
            block,
        ))
    }
}
