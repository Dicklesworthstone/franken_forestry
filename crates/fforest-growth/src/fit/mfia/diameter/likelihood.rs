//! Marginal likelihood for one stem. Given its latent opening diameter,
//! only two columns vary across Legendre nodes (log diameter and its
//! square). Accumulate derivatives in these coordinates, the constant
//! part of the predictor, and log residual spread. This avoids a dense
//! matrix for every one of the 48 × 32 node pairs.
use super::invalid;
use crate::fit::eiv::{
    D0_BRACKET_SIGMAS, EivConfig, GH_NODES, GL_NODES, QuadratureTables, Z_TAIL_CUTOFF,
};
use crate::fit::math::{endpoint_interval_prob, endpoint_prob_and_derivs};
use crate::fit::mfia::StemObservation;
use fforest_core::kernelctl::KernelStop;
use fforest_core::lift::det;

#[derive(Clone, Copy, Default)]
struct Node {
    d0: f64,
    ln_d0: f64,
    weight: f64,
}

pub(super) struct Grid<'a> {
    pub stem: &'a StemObservation,
    pub closing: f64,
    cfg: EivConfig,
    nodes: [Node; GL_NODES],
}

pub(super) struct Shocks {
    factors: [f64; GH_NODES],
    offsets: [f64; GH_NODES],
}

impl Shocks {
    pub(super) fn new(sigma: f64, q: &QuadratureTables) -> Self {
        let offsets = q.gh32_normal_nodes.map(|z| sigma * z);
        Self {
            factors: offsets.map(det::exp),
            offsets,
        }
    }
}

#[derive(Default)]
pub(super) struct Derivatives {
    pub nll: f64,
    pub score: [f64; 4],
    pub information: [[f64; 4]; 4],
}

impl<'a> Grid<'a> {
    pub(super) fn new(
        stem: &'a StemObservation,
        cfg: EivConfig,
        q: &QuadratureTables,
    ) -> Result<Self, KernelStop> {
        let domain = cfg.d0_domain;
        let sd = cfg.estimator.meas_sd_in();
        let half = 0.5 * cfg.estimator.rounding_in();
        let opening = stem.initial_dbh_in;
        let closing = stem.final_dbh_in.ok_or_else(invalid)?;
        let min = (opening - D0_BRACKET_SIGMAS * sd).max(domain.min_in);
        let max = (opening + D0_BRACKET_SIGMAS * sd).min(domain.max_in);
        if !(max > min
            && closing.is_finite()
            && closing > 0.
            && stem.remper_y > 0.
            && stem.remper_y.is_finite())
        {
            return Err(bad_grid());
        }
        let mid = min.midpoint(max);
        let width = (max - min) * 0.5;
        let prior = width / (domain.max_in - domain.min_in);
        let mut nodes = [Node::default(); GL_NODES];
        for (k, node) in nodes.iter_mut().enumerate() {
            let d0 = mid + width * q.gl48_nodes[k];
            if !(min..=max).contains(&d0) {
                return Err(bad_grid());
            }
            let weight = prior * q.gl48_weights[k] * endpoint_interval_prob(opening, half, d0, sd);
            *node = Node {
                d0,
                ln_d0: det::ln(d0),
                weight,
            };
        }
        Ok(Self {
            stem,
            closing,
            cfg,
            nodes,
        })
    }

    #[cfg(test)]
    pub(super) fn opening_nodes(&self) -> impl Iterator<Item = f64> + '_ {
        self.nodes.iter().map(|n| n.d0)
    }

    /// Columns of the small derivative block are constant, ln D, D², ln σ.
    pub(super) fn evaluate(
        &self,
        eta: [f64; 3],
        shocks: &Shocks,
        q: &QuadratureTables,
    ) -> Option<Derivatives> {
        let sd = self.cfg.estimator.meas_sd_in();
        let half = 0.5 * self.cfg.estimator.rounding_in();
        let tau = self.stem.remper_y / 5.;
        let lo = self.closing - half - Z_TAIL_CUTOFF * sd;
        let hi = self.closing + half + Z_TAIL_CUTOFF * sd;
        let mut likelihood = 0.;
        let mut out = Derivatives::default();
        for node in &self.nodes {
            if node.weight == 0. {
                continue;
            }
            let d = node.d0;
            let x = [1., node.ln_d0, d * d];
            let dds = det::exp(eta[0] + eta[1] * x[1] + eta[2] * x[2]);
            if !dds.is_finite() || dds <= 0. {
                return None;
            }
            let (mut g, mut h, mut g_sigma, mut cross, mut h_sigma) = (0., 0., 0., 0., 0.);
            for j in 0..GH_NODES {
                let (end, d1, d2) = self
                    .cfg
                    .law
                    .eval_with_derivs(d, tau, dds * shocks.factors[j]);
                if end < lo {
                    continue;
                }
                // Positive duration and ordered GH nodes give increasing endpoints.
                if end > hi {
                    break;
                }
                let (p, dp, d2p) = endpoint_prob_and_derivs(self.closing, half, end, 1. / sd);
                let w = node.weight * q.gh32_normal_weights[j];
                likelihood += w * p;
                let first = w * dp * d1;
                let second = w * (d2p * d1 * d1 + dp * d2);
                let u = shocks.offsets[j];
                g += first;
                h += second;
                g_sigma += first * u;
                cross += second * u;
                // d²(σ z)/d(ln σ)² is σ z, not zero.
                h_sigma += second * u * u + first * u;
            }
            for (k, &v) in x.iter().enumerate() {
                out.score[k] += g * v;
                for (l, &z) in x.iter().enumerate() {
                    out.information[k][l] += h * v * z;
                }
                out.information[k][3] += cross * v;
                out.information[3][k] += cross * v;
            }
            out.score[3] += g_sigma;
            out.information[3][3] += h_sigma;
        }
        if !likelihood.is_finite() || likelihood <= 1e-300 {
            return None;
        }
        out.nll = -det::ln(likelihood);
        for s in &mut out.score {
            *s /= likelihood;
        }
        for (i, row) in out.information.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                *v = out.score[i] * out.score[j] - *v / likelihood;
                if !v.is_finite() {
                    return None;
                }
            }
        }
        Some(out)
    }
}

fn bad_grid() -> KernelStop {
    crate::fit::mfia::bad("growth.mfia.diameter_bounds").into()
}
