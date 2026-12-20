//! Stack the four estimating equations on the union of training counties.
//! Separate point estimates still have correlated sampling error.
use super::{
    CloglogMortality, DiameterProtocol, MfiaDesign, MfiaForm, PoissonIngrowth, SurvivorGrowth,
    Wykoff, bad,
};
use crate::fit::cluster::{CountyScoreMap, Cr1Covariance, Matrix, bread_from_neg_hessian, cr1};
use fforest_core::kernelctl::{KernelCtl, KernelStop};

/// Final refit in the scaled coordinates used for Newton. Keep this
/// private and short-lived. Only the covariance leaves the fitter.
pub(super) struct CountyBlock {
    bread: Matrix,
    scores: CountyScoreMap,
    scales: Vec<f64>,
}

fn invalid() -> KernelStop {
    bad("growth.mfia.joint_shape").into()
}

impl CountyBlock {
    pub(super) fn new(
        info: &[f64],
        scores: CountyScoreMap,
        scales: &[f64],
    ) -> Result<Self, KernelStop> {
        let dim = scales.len();
        if dim == 0
            || dim.checked_mul(dim) != Some(info.len())
            || !scales.iter().all(|s| s.is_finite() && *s > 0.)
            || scores.0.len() < 2
            || scores
                .0
                .values()
                .any(|s| s.len() != dim || !s.iter().all(|v| v.is_finite()))
        {
            return Err(invalid());
        }
        Ok(Self {
            bread: bread_from_neg_hessian(dim, info)?,
            scores,
            scales: scales.to_vec(),
        })
    }

    pub(super) fn covariance(&self) -> Result<Cr1Covariance, KernelStop> {
        let mut cov = cr1(&self.bread, &self.scores)?;
        for (i, v) in cov.entries.iter_mut().enumerate() {
            let scale = self.scales[i / cov.dim] * self.scales[i % cov.dim];
            if !scale.is_finite() || scale == 0. {
                return Err(invalid());
            }
            *v /= scale;
        }
        Ok(cov.validated()?)
    }

    /// The Hessian is block diagonal because the parameters are disjoint.
    /// A missing county contributes zeros for that equation alone. The
    /// outer products and G/(G-1) correction use the *joined* roster.
    pub(super) fn stack(blocks: &[Self]) -> Result<Cr1Covariance, KernelStop> {
        let scales: Vec<_> = blocks
            .iter()
            .flat_map(|b| b.scales.iter().copied())
            .collect();
        let dim = scales.len();
        let mut entries = vec![0.; dim.checked_mul(dim).ok_or_else(invalid)?];
        let mut scores = CountyScoreMap::default();
        let mut offset = 0;
        for block in blocks {
            let width = block.bread.dim;
            for (i, row) in block.bread.entries.chunks_exact(width).enumerate() {
                let start = (offset + i) * dim + offset;
                entries[start..start + width].copy_from_slice(row);
            }
            for (&county, score) in &block.scores.0 {
                let dst = scores.0.entry(county).or_insert_with(|| vec![0.; dim]);
                dst[offset..offset + width].copy_from_slice(score);
            }
            offset += width;
        }
        Self {
            bread: Matrix { dim, entries },
            scores,
            scales,
        }
        .covariance()
    }
}

/// The estimates and county covariance of one complete training run.
/// Intercepts and slopes use the predictors' original units. The diameter
/// block ends with the fitted log SD. See [`MfiaForm::widths`].
#[derive(Clone, Debug, PartialEq)]
pub struct MfiaFit {
    diameter: SurvivorGrowth,
    height: Wykoff,
    mortality: CloglogMortality,
    ingrowth: PoissonIngrowth,
    form: MfiaForm,
    params: Vec<f64>,
    covariance: Cr1Covariance,
    solver_iters: u64,
}

impl MfiaFit {
    pub fn diameter(&self) -> &SurvivorGrowth {
        &self.diameter
    }
    pub fn height(&self) -> &Wykoff {
        &self.height
    }
    pub fn mortality(&self) -> &CloglogMortality {
        &self.mortality
    }
    pub fn ingrowth(&self) -> &PoissonIngrowth {
        &self.ingrowth
    }
    pub fn form(&self) -> &MfiaForm {
        &self.form
    }
    pub fn params(&self) -> &[f64] {
        &self.params
    }
    pub fn covariance(&self) -> &Cr1Covariance {
        &self.covariance
    }
    pub fn solver_iters(&self) -> u64 {
        self.solver_iters
    }
}

impl MfiaDesign {
    /// Fit all four equations from this one design. Every fold, trial
    /// and training refit spends from the same solver budget.
    pub fn fit(
        &self,
        protocol: Option<&DiameterProtocol>,
        ctl: &KernelCtl<'_>,
    ) -> Result<MfiaFit, KernelStop> {
        let mut meter = ctl.meter();
        let (diameter, d) = self.growth_with_meter(protocol, &mut meter)?;
        let (height, h) = self.height_with_meter(&mut meter)?;
        let (mortality, m) = self.mortality_with_meter(&mut meter)?;
        let (ingrowth, i) = self.ingrowth_with_meter(&mut meter)?;
        meter.checkpoint()?;
        let form = MfiaForm::from_fits(&diameter, &height, &mortality, &ingrowth)?;
        let mut params = diameter.fit().coefficients.clone();
        params.push(diameter.log_sigma_zeta());
        for r in [height.fit(), mortality.fit(), ingrowth.fit()] {
            params.extend_from_slice(&r.coefficients);
        }
        let blocks = [d, h, m, i];
        if blocks.each_ref().map(|b| b.bread.dim) != form.widths() {
            return Err(invalid());
        }
        let covariance = CountyBlock::stack(&blocks)?;
        meter.checkpoint()?;
        Ok(MfiaFit {
            diameter,
            height,
            mortality,
            ingrowth,
            form,
            params,
            covariance,
            solver_iters: ctl.budget.solver_iters - meter.remaining().solver_iters,
        })
    }
}
