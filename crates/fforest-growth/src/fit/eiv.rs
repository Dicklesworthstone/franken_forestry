//! `LatentEndpointEiv` and `HurdleCensoredEiv` full-roster marginal MLE estimators, pluggable
//! endpoint laws, and testpit-only `PositiveOnlyFoil` negative control (`BD-167`, `INV-GROW-18`,
//! `B3D-WP-05a-46`, `-47`, `-58`).
//!
//! Strictly I/O-free (`fit_no_io`), deterministic via `fforest_core::lift::det` (L-02), and
//! respects `KernelCtl.budget.solver_iters` and cooperative `KernelCtl.cancel`.

use super::cluster::{CountyScoreMap, Cr1Covariance, bread_from_neg_hessian, cr1};
use super::contract::ProductionEstimator;
use super::design::GrowthDesign;
use super::math::{
    endpoint_interval_prob, endpoint_prob_and_derivs, gh32_normal_nodes_weights,
    gl48_nodes_weights, solve_linear,
};
use crate::projection::inside_bark_increment;
use fforest_core::ids::Fips;
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};
use std::collections::BTreeMap;

/// Maximum Newton–Raphson iterations (`B3D-WP-05a-46`).
pub const MAX_NEWTON_ITERS: usize = 100;
/// Convergence tolerance on `max_k |score_k|` (`B3D-WP-05a-46`).
pub const SCORE_CONVERGENCE_TOL: f64 = 1e-9;
/// Fixed Gauss–Legendre node count for latent `D_0*` quadrature (`B3D-WP-05a-46`).
pub const GL_NODES: usize = 48;
/// Fixed Gauss–Hermite node count for latent residual `ζ` quadrature (`B3D-WP-05a-46`).
pub const GH_NODES: usize = 32;
/// Half-width multiplier `6σ` for the local `D_0*` quadrature bracket `[o_0 − 6σ, o_0 + 6σ]`.
pub(super) const D0_BRACKET_SIGMAS: f64 = 6.0;
/// Z-score cutoff beyond which `Φ(z_hi) - Φ(z_lo) < 1e-20` (strictly below `f64` precision vs peak).
pub(super) const Z_TAIL_CUTOFF: f64 = 9.5;
/// Bounds on `ln(σ_ζ)` preventing numerical underflow/overflow.
pub(super) const LOG_SIGMA_MIN: f64 = -6.0;
pub(super) const LOG_SIGMA_MAX: f64 = 2.5;
/// Bounds on `logit(π)` preventing numerical underflow/overflow while allowing `π(1-π)·N < 1e-9`.
const LOGIT_PI_MIN: f64 = -30.0;
const LOGIT_PI_MAX: f64 = 30.0;

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Pluggable latent endpoint diameter law (`B3D-WP-05a-58`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EndpointLaw {
    /// RECOVER-01 gate DGP law: `D_1* = sqrt(D_0*^2 + (remper_y / 5) * DDS_5*)`.
    RecoverDgp,
    /// ADR-GROW-07 inside-bark law (`M-FIA`, `BD-169`):
    /// `DIB = D_0* * bark_ratio`, `DG_5 = sqrt(DIB^2 + DDS_5*) - DIB`,
    /// `D_1* = D_0* + (remper_y / 5) * DG_5 / bark_ratio`.
    AdrGrow07InsideBark { bark_ratio: f64 },
}

impl EndpointLaw {
    #[allow(clippy::result_large_err)]
    pub fn validate(self) -> Result<(), Refusal> {
        if let Self::AdrGrow07InsideBark { bark_ratio } = self
            && (!bark_ratio.is_finite() || bark_ratio <= 0.0 || bark_ratio > 1.0)
        {
            return Err(ref_218("growth.fit.eiv.invalid_bark_ratio"));
        }
        Ok(())
    }

    /// Evaluate `(D_1*, ∂D_1*/∂μ, ∂²D_1*/∂μ²)` where `μ = ln(DDS_5*)`, `dds_5 = exp(μ)`, and
    /// `tau = remper_y / 5.0`.
    #[inline]
    pub(crate) fn eval_with_derivs(self, d0: f64, tau: f64, dds_5: f64) -> (f64, f64, f64) {
        match self {
            Self::RecoverDgp => {
                let a = tau * dds_5;
                let d1 = det::sqrt(d0 * d0 + a);
                let d1_dmu = a / (2.0 * d1);
                let d2_dmu2 = d1_dmu * (1.0 - d1_dmu / d1);
                (d1, d1_dmu, d2_dmu2)
            }
            Self::AdrGrow07InsideBark { bark_ratio } => {
                let dib = d0 * bark_ratio;
                let rad = det::sqrt(dib * dib + dds_5);
                let dg_5 = inside_bark_increment(d0, bark_ratio, dds_5);
                let d1 = d0 + tau * dg_5 / bark_ratio;
                let d1_dmu = (tau * dds_5) / (2.0 * bark_ratio * rad);
                let d2_dmu2 = d1_dmu * (1.0 - dds_5 / (2.0 * rad * rad));
                (d1, d1_dmu, d2_dmu2)
            }
        }
    }

    /// Evaluate latent closing diameter `D_1*` at `d0_in`, `remper_y`, and `dds_5` (`in^2`).
    #[inline]
    pub(crate) fn eval_d1(self, d0: f64, remper_y: f64, dds_5: f64) -> f64 {
        let tau = remper_y / 5.0;
        match self {
            Self::RecoverDgp => det::sqrt(d0 * d0 + tau * dds_5),
            Self::AdrGrow07InsideBark { bark_ratio } => {
                let dg_5 = inside_bark_increment(d0, bark_ratio, dds_5);
                d0 + tau * dg_5 / bark_ratio
            }
        }
    }
}

/// Declared latent `D_0*` domain `[min_in, max_in]` for Gauss–Legendre integration
/// (`B3D-WP-05a-46`: `[5.0, 16.0]` in for `RECOVER-01`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct D0Domain {
    pub min_in: f64,
    pub max_in: f64,
}

impl D0Domain {
    pub const RECOVER_DEFAULT: Self = Self {
        min_in: 5.0,
        max_in: 16.0,
    };

    #[allow(clippy::result_large_err)]
    pub fn validate(self) -> Result<(), Refusal> {
        if !self.min_in.is_finite()
            || !self.max_in.is_finite()
            || self.min_in <= 0.0
            || self.max_in <= self.min_in
        {
            return Err(ref_218("growth.fit.eiv.invalid_d0_domain"));
        }
        Ok(())
    }
}

/// Configuration for [`fit_latent_endpoint`] and [`fit_hurdle`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EivConfig {
    pub estimator: ProductionEstimator,
    pub law: EndpointLaw,
    pub d0_domain: D0Domain,
}

/// Typed input for scoring one endpoint probability (`endpoint_score_interval_kat`, `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndpointScoreSpec {
    pub obs_in: f64,
    pub half_rounding_in: f64,
    pub latent_in: f64,
    pub meas_sd_in: f64,
}

/// Evaluate `Φ((o + h − D*)/σ) − Φ((o − h − D*)/σ)` through `lift::det` (`B3D-WP-05a-46`).
#[allow(clippy::result_large_err)]
pub fn score_endpoint_interval(spec: &EndpointScoreSpec) -> Result<f64, Refusal> {
    if !spec.obs_in.is_finite()
        || !spec.half_rounding_in.is_finite()
        || spec.half_rounding_in < 0.0
        || !spec.latent_in.is_finite()
        || !spec.meas_sd_in.is_finite()
        || spec.meas_sd_in <= 0.0
    {
        return Err(ref_218("growth.fit.eiv.endpoint_score_spec"));
    }
    Ok(endpoint_interval_prob(
        spec.obs_in,
        spec.half_rounding_in,
        spec.latent_in,
        spec.meas_sd_in,
    ))
}

/// Reference stem covariates for predicted `ΔDBH` evaluation (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReferenceStem {
    pub dbh_in: f64,
    pub ba_ft2_ac: f64,
    pub si_ft: f64,
    pub remper_y: f64,
}

impl ReferenceStem {
    /// Pinned §14.8 reference stem: `10 in`, `BA = 90 ft²/ac`, `SI = 70 ft`, `5 y`.
    pub const RECOVER_REF: Self = Self {
        dbh_in: 10.0,
        ba_ft2_ac: 90.0,
        si_ft: 70.0,
        remper_y: 5.0,
    };
}

/// Fitted growth model returned by [`fit_latent_endpoint`] and [`fit_hurdle`].
#[derive(Clone, Debug, PartialEq)]
pub struct GrowthFit {
    /// Regression coefficients `[β_0, β_1, β_2, β_3]` on `[1, ln(D_0*), BA, SI]`.
    pub beta: [f64; 4],
    /// Estimated latent residual standard deviation `σ_ζ` (total SD of `u_c + η`).
    pub sigma_zeta: f64,
    /// Estimated positive-growth hurdle probability `π̂` (`None` for `LatentEndpointEiv`,
    /// `Some(π̂)` in `[0, 1]` for `HurdleCensoredEiv`).
    pub pi_hat: Option<f64>,
    /// County-cluster CR1 covariance over `β` (`4×4`, extracted from the full joint sandwich).
    pub cov_cr1: Option<Cr1Covariance>,
    /// Full parameter CR1 covariance over `(β, ln σ_ζ)` (`5×5`) or `(β, ln σ_ζ, logit π)` (`6×6`).
    pub full_cov_cr1: Option<Cr1Covariance>,
    /// Final negative log-likelihood.
    pub nll: f64,
    /// Negative log-likelihood at each iterate, including the final accepted step.
    pub nll_path: Vec<f64>,
    /// Number of stems used in the fit.
    pub n: u64,
    /// Number of counties (`G`).
    pub counties: u32,
    /// Iterations executed.
    pub iterations: usize,
    /// Final `max |score_k|` infinity norm.
    pub max_abs_score: f64,
    /// True iff `max_abs_score <= 1e-9` and the negative Hessian is invertible.
    pub converged: bool,
    /// Actual determinism achieved (`BitwisePortable`).
    pub determinism: DeterminismClass,
    /// Endpoint law under which the fit was estimated.
    pub law: EndpointLaw,
}

impl GrowthFit {
    /// Score expected diameter increment `ΔDBH` at `stem`:
    /// - `LatentEndpointEiv`: `E[ΔD*]` over `ζ ~ N(0, σ_ζ^2)` via 32-node Gauss–Hermite.
    /// - `HurdleCensoredEiv`: `π̂ · E[ΔD* | DDS_5* > 0]` (`BD-167`, §14.1).
    pub fn predict_ddbh(&self, stem: &ReferenceStem) -> f64 {
        let pi = self.pi_hat.unwrap_or(1.0);
        if pi <= 0.0 {
            return 0.0;
        }
        let (gh_z, gh_w) = gh32_normal_nodes_weights();
        let mu = self.beta[0]
            + self.beta[1] * det::ln(stem.dbh_in)
            + self.beta[2] * stem.ba_ft2_ac
            + self.beta[3] * stem.si_ft;
        let mut expected_delta = 0.0_f64;
        for j in 0..GH_NODES {
            let dds_5 = det::exp(mu + self.sigma_zeta * gh_z[j]);
            let d1 = self.law.eval_d1(stem.dbh_in, stem.remper_y, dds_5);
            expected_delta += gh_w[j] * (d1 - stem.dbh_in);
        }
        pi * expected_delta
    }
}

/// Deterministic quadrature nodes and weights exposed for audit tests (`quadrature_nodes_fixed`).
#[derive(Clone, Debug, PartialEq)]
pub struct QuadratureTables {
    pub gl48_nodes: [f64; GL_NODES],
    pub gl48_weights: [f64; GL_NODES],
    pub gh32_normal_nodes: [f64; GH_NODES],
    pub gh32_normal_weights: [f64; GH_NODES],
}

/// Return the fixed deterministic 48-node Gauss–Legendre (`[-1, 1]`) and 32-node standard-normal
/// Gauss–Hermite quadrature tables (`B3D-WP-05a-46`).
pub fn quadrature_tables() -> QuadratureTables {
    let (gl48_nodes, gl48_weights) = gl48_nodes_weights();
    let (gh32_normal_nodes, gh32_normal_weights) = gh32_normal_nodes_weights();
    QuadratureTables {
        gl48_nodes,
        gl48_weights,
        gh32_normal_nodes,
        gh32_normal_weights,
    }
}

/// Precomputed per-stem invariant `D_0*` Gauss–Legendre grid (computed once before Newton iter 0).
struct StemPrecomp {
    county: Fips,
    o1: f64,
    ba: f64,
    si: f64,
    tau: f64,
    s1: f64,
    d0: [f64; GL_NODES],
    ln_d0: [f64; GL_NODES],
    w_p0: [f64; GL_NODES],
    /// Precomputed zero-growth marginal likelihood `L_{i,0} = ∫ P(o_0|D_0*) P(o_1|s_1 D_0*) p(D_0*) dD_0*`.
    l0_zero: f64,
}

fn precompute_stems(
    design: &GrowthDesign,
    meas_sd: f64,
    half_round: f64,
    domain: D0Domain,
    gl_x: &[f64; GL_NODES],
    gl_w: &[f64; GL_NODES],
) -> Vec<StemPrecomp> {
    let prior_density = 1.0 / (domain.max_in - domain.min_in);
    let bracket_half = D0_BRACKET_SIGMAS * meas_sd;
    let mut out = Vec::with_capacity(design.stems.len());

    for st in &design.stems {
        let a = (st.d0_obs_in - bracket_half).max(domain.min_in);
        let b = (st.d0_obs_in + bracket_half).min(domain.max_in);
        // If an observation lies outside [min_in - 6σ, max_in + 6σ], fall back to the full domain.
        let (lo, hi) = if b > a + 1e-12 {
            (a, b)
        } else {
            (domain.min_in, domain.max_in)
        };
        let mid = 0.5 * (lo + hi);
        let half = 0.5 * (hi - lo);

        let mut d0 = [0.0_f64; GL_NODES];
        let mut ln_d0 = [0.0_f64; GL_NODES];
        let mut w_p0 = [0.0_f64; GL_NODES];
        let mut l0_zero = 0.0_f64;

        for m in 0..GL_NODES {
            let d = mid + half * gl_x[m];
            let p0 = endpoint_interval_prob(st.d0_obs_in, half_round, st.taper_scale_0 * d, meas_sd);
            let wp = gl_w[m] * half * prior_density * p0;
            d0[m] = d;
            ln_d0[m] = det::ln(d);
            w_p0[m] = wp;
            if wp > 0.0 {
                let p1_zero =
                    endpoint_interval_prob(st.d1_obs_in, half_round, st.taper_scale_1 * d, meas_sd);
                l0_zero += wp * p1_zero;
            }
        }

        out.push(StemPrecomp {
            county: st.county,
            o1: st.d1_obs_in,
            ba: st.ba_ft2_ac,
            si: st.si_ft,
            tau: st.remper_y / 5.0,
            s1: st.taper_scale_1,
            d0,
            ln_d0,
            w_p0,
            l0_zero,
        });
    }
    out
}

/// Deterministic OLS initial guess on observed endpoints (`B3D-WP-05a-46`).
fn ols_initial_guess(design: &GrowthDesign) -> ([f64; 4], f64) {
    let mut xtx = [0.0_f64; 16];
    let mut xty = [0.0_f64; 4];
    let mut ys = Vec::with_capacity(design.stems.len());
    let mut xs = Vec::with_capacity(design.stems.len());

    for st in &design.stems {
        let d0 = st.d0_obs_in.max(0.1);
        let d1_adj = (st.d1_obs_in / st.taper_scale_1).max(0.1);
        let raw_dds = (d1_adj * d1_adj - d0 * d0) * (5.0 / st.remper_y);
        let y = det::ln(raw_dds.max(0.25));
        let x = [1.0, det::ln(d0), st.ba_ft2_ac, st.si_ft];
        for r in 0..4 {
            xty[r] += x[r] * y;
            for c in 0..4 {
                xtx[r * 4 + c] += x[r] * x[c];
            }
        }
        xs.push(x);
        ys.push(y);
    }

    // Small ridge only if OLS X^T X is singular (e.g. constant covariate column).
    let beta_vec = solve_linear(4, &xtx, &xty).or_else(|| {
        let mut reg = xtx;
        for d in 0..4 {
            reg[d * 4 + d] += 1e-3;
        }
        solve_linear(4, &reg, &xty)
    });
    let beta = match beta_vec {
        Some(v) => [
            v[0].clamp(-8.0, 8.0),
            v[1].clamp(-4.0, 4.0),
            v[2].clamp(-0.5, 0.5),
            v[3].clamp(-0.5, 0.5),
        ],
        None => [0.0, 0.8, 0.0, 0.01],
    };

    let mut rss = 0.0_f64;
    for (x, &y) in xs.iter().zip(&ys) {
        let pred = beta[0] * x[0] + beta[1] * x[1] + beta[2] * x[2] + beta[3] * x[3];
        let e = y - pred;
        rss += e * e;
    }
    let denom = (ys.len().saturating_sub(4)).max(1) as f64;
    let sd = det::sqrt(rss / denom).clamp(0.20, 0.80);
    (beta, det::ln(sd))
}

struct EvalResult {
    nll: f64,
    score: Vec<f64>,
    hessian: Vec<f64>,
    county_scores: BTreeMap<Fips, Vec<f64>>,
}

/// Evaluate exact marginal NLL, analytic score, analytic Hessian, and county-summed scores
/// for `LatentEndpointEiv` (`dim = 5`: `[β_0, β_1, β_2, β_3, ln σ_ζ]`) or `HurdleCensoredEiv`
/// (`dim = 6`: `[β_0, β_1, β_2, β_3, ln σ_ζ, logit π]`).
#[allow(clippy::too_many_arguments)]
fn eval_eiv_likelihood(
    stems: &[StemPrecomp],
    params: &[f64],
    is_hurdle: bool,
    meas_sd: f64,
    half_round: f64,
    law: EndpointLaw,
    gh_z: &[f64; GH_NODES],
    gh_w: &[f64; GH_NODES],
    need_derivs: bool,
) -> Option<EvalResult> {
    let dim = if is_hurdle { 6 } else { 5 };
    let b0 = params[0];
    let b1 = params[1];
    let b2 = params[2];
    let b3 = params[3];
    let log_sigma = params[4].clamp(LOG_SIGMA_MIN, LOG_SIGMA_MAX);
    let sigma_zeta = det::exp(log_sigma);

    let (pi, d_pi, d2_pi) = if is_hurdle {
        let g = params[5].clamp(LOGIT_PI_MIN, LOGIT_PI_MAX);
        let p = if g >= 0.0 {
            1.0 / (1.0 + det::exp(-g))
        } else {
            let eg = det::exp(g);
            eg / (1.0 + eg)
        };
        let dp = p * (1.0 - p);
        let d2p = dp * (1.0 - 2.0 * p);
        (p, dp, d2p)
    } else {
        (1.0, 0.0, 0.0)
    };

    let inv_sigma = 1.0 / meas_sd;
    let mut exp_zeta = [0.0_f64; GH_NODES];
    let mut u4_vec = [0.0_f64; GH_NODES];
    for j in 0..GH_NODES {
        let zeta = sigma_zeta * gh_z[j];
        exp_zeta[j] = det::exp(zeta);
        u4_vec[j] = zeta;
    }

    let mut total_nll = 0.0_f64;
    let mut score = vec![0.0_f64; dim];
    let mut hess = vec![0.0_f64; dim * dim];
    let mut county_scores: BTreeMap<Fips, Vec<f64>> = BTreeMap::new();

    for st in stems {
        let base_i = b0 + b2 * st.ba + b3 * st.si;
        let d1_min = (st.o1 - half_round - Z_TAIL_CUTOFF * meas_sd) / st.s1;
        let d1_max = (st.o1 + half_round + Z_TAIL_CUTOFF * meas_sd) / st.s1;
        let d1_min_sq = if d1_min > 0.0 { d1_min * d1_min } else { 0.0 };
        let d1_max_sq = if d1_max > 0.0 { d1_max * d1_max } else { 0.0 };
        let is_recover_law = matches!(law, EndpointLaw::RecoverDgp);

        let mut l_pos = 0.0_f64;
        let mut dl_pos = [0.0_f64; 5];
        let mut d2l_pos = [0.0_f64; 25];

        for m in 0..GL_NODES {
            let wp0 = st.w_p0[m];
            if wp0 <= 0.0 {
                continue;
            }
            let d0 = st.d0[m];
            if d0 >= d1_max {
                continue;
            }
            let d0_sq = d0 * d0;
            let lnd0 = st.ln_d0[m];
            let dds_base = det::exp(base_i + b1 * lnd0);
            if !dds_base.is_finite() {
                return None;
            }
            if is_recover_law {
                // Skip the entire GH sweep when even the extreme nodes cannot enter [d1_min, d1_max].
                let a_min = st.tau * dds_base * exp_zeta[0];
                if d0_sq + a_min > d1_max_sq {
                    continue;
                }
                let a_max = st.tau * dds_base * exp_zeta[GH_NODES - 1];
                if a_max.is_finite() && d0_sq + a_max < d1_min_sq {
                    continue;
                }
            }

            let mut acc_l = 0.0_f64;
            let mut acc_g = 0.0_f64;
            let mut acc_gu4 = 0.0_f64;
            let mut acc_h = 0.0_f64;
            let mut acc_hu4 = 0.0_f64;
            let mut acc_hu44 = 0.0_f64;

            for j in 0..GH_NODES {
                let dds_5 = dds_base * exp_zeta[j];
                if !dds_5.is_finite() {
                    break;
                }
                let (d1, d1_dmu, d2_dmu2) = if is_recover_law {
                    let a = st.tau * dds_5;
                    let d1_sq = d0_sq + a;
                    if d1_sq < d1_min_sq {
                        continue;
                    }
                    if d1_sq > d1_max_sq {
                        break;
                    }
                    let d1 = det::sqrt(d1_sq);
                    let d1_dmu = a / (2.0 * d1);
                    let d2_dmu2 = d1_dmu * (1.0 - d1_dmu / d1);
                    (d1, d1_dmu, d2_dmu2)
                } else {
                    let (d1, d1_dmu, d2_dmu2) = law.eval_with_derivs(d0, st.tau, dds_5);
                    if d1 < d1_min {
                        continue;
                    }
                    if d1 > d1_max {
                        break;
                    }
                    (d1, d1_dmu, d2_dmu2)
                };
                let d1_h = st.s1 * d1;
                let wj = gh_w[j];
                if need_derivs {
                    let (p1, dp1_dd, d2p1_dd2) =
                        endpoint_prob_and_derivs(st.o1, half_round, d1_h, inv_sigma);
                    let w_term = wp0 * wj;
                    acc_l += w_term * p1;
                    let s1_d1 = st.s1 * d1_dmu;
                    let s1_d2 = st.s1 * d2_dmu2;
                    let g_mu = dp1_dd * s1_d1;
                    let h_mu = d2p1_dd2 * (s1_d1 * s1_d1) + dp1_dd * s1_d2;
                    let wg = w_term * g_mu;
                    let wh = w_term * h_mu;
                    let u4 = u4_vec[j];
                    acc_g += wg;
                    acc_gu4 += wg * u4;
                    acc_h += wh;
                    acc_hu4 += wh * u4;
                    acc_hu44 += wh * (u4 * u4);
                } else {
                    let p1 = endpoint_interval_prob(st.o1, half_round, d1_h, meas_sd);
                    acc_l += wp0 * wj * p1;
                }
            }

            l_pos += acc_l;
            if need_derivs && (acc_g != 0.0 || acc_h != 0.0) {
                let u_x = [1.0, lnd0, st.ba, st.si];
                for a in 0..4 {
                    dl_pos[a] += acc_g * u_x[a];
                    for b in 0..4 {
                        d2l_pos[a * 5 + b] += acc_h * u_x[a] * u_x[b];
                    }
                    d2l_pos[a * 5 + 4] += acc_hu4 * u_x[a];
                    d2l_pos[4 * 5 + a] += acc_hu4 * u_x[a];
                }
                dl_pos[4] += acc_gu4;
                // Chain rule: ∂²p1/∂α² = h_mu * u4^2 + g_mu * u4 (since ∂²μ/∂α² = σ_ζ z_j = u4).
                d2l_pos[4 * 5 + 4] += acc_hu44 + acc_gu4;
            }
        }

        let l_i = if is_hurdle {
            (1.0 - pi) * st.l0_zero + pi * l_pos
        } else {
            l_pos
        };
        if !l_i.is_finite() || l_i <= 1e-300 {
            return None;
        }
        total_nll -= det::ln(l_i);

        if need_derivs {
            let inv_l = 1.0 / l_i;
            let mut s_i = [0.0_f64; 6];
            if is_hurdle {
                let pi_inv_l = pi * inv_l;
                for a in 0..5 {
                    s_i[a] = pi_inv_l * dl_pos[a];
                }
                let diff_l = l_pos - st.l0_zero;
                s_i[5] = d_pi * diff_l * inv_l;

                for a in 0..5 {
                    for b in 0..5 {
                        hess[a * dim + b] += pi_inv_l * d2l_pos[a * 5 + b] - s_i[a] * s_i[b];
                    }
                    let cross = d_pi * dl_pos[a] * inv_l - s_i[a] * s_i[5];
                    hess[a * dim + 5] += cross;
                    hess[5 * dim + a] += cross;
                }
                hess[5 * dim + 5] += d2_pi * diff_l * inv_l - s_i[5] * s_i[5];
            } else {
                for a in 0..5 {
                    s_i[a] = dl_pos[a] * inv_l;
                }
                for a in 0..5 {
                    for b in 0..5 {
                        hess[a * dim + b] += d2l_pos[a * 5 + b] * inv_l - s_i[a] * s_i[b];
                    }
                }
            }

            let c_entry = county_scores
                .entry(st.county)
                .or_insert_with(|| vec![0.0_f64; dim]);
            for a in 0..dim {
                score[a] += s_i[a];
                c_entry[a] += s_i[a];
            }
        }
    }

    if !total_nll.is_finite() {
        return None;
    }

    Some(EvalResult {
        nll: total_nll,
        score,
        hessian: hess,
        county_scores,
    })
}

/// Identify coordinates NOT active at a box bound (`ln σ_ζ ∈ [LOG_SIGMA_MIN, LOG_SIGMA_MAX]`,
/// `logit π ∈ [LOGIT_PI_MIN, LOGIT_PI_MAX]`) under maximization of log-likelihood (`score = +∇ℓ`).
fn free_coordinates(params: &[f64], score: &[f64], is_hurdle: bool) -> Vec<usize> {
    let mut free = vec![0usize, 1, 2, 3];
    let sigma_at_lo = params[4] <= LOG_SIGMA_MIN + 1e-12 && score[4] <= 0.0;
    let sigma_at_hi = params[4] >= LOG_SIGMA_MAX - 1e-12 && score[4] >= 0.0;
    if !sigma_at_lo && !sigma_at_hi {
        free.push(4);
    }
    if is_hurdle {
        let pi_at_lo = params[5] <= LOGIT_PI_MIN + 1e-12 && score[5] <= 0.0;
        let pi_at_hi = params[5] >= LOGIT_PI_MAX - 1e-12 && score[5] >= 0.0;
        if !pi_at_lo && !pi_at_hi {
            free.push(5);
        }
    }
    free
}

/// Extract principal submatrix `neg_h[free, free]` and subvector `score[free]`.
fn extract_subsystem(
    dim: usize,
    neg_h: &[f64],
    score: &[f64],
    free: &[usize],
) -> (Vec<f64>, Vec<f64>) {
    let k = free.len();
    let mut sub_h = vec![0.0_f64; k * k];
    let mut sub_s = vec![0.0_f64; k];
    for (r, &fr) in free.iter().enumerate() {
        sub_s[r] = score[fr];
        for (c, &fc) in free.iter().enumerate() {
            sub_h[r * k + c] = neg_h[fr * dim + fc];
        }
    }
    (sub_h, sub_s)
}

/// Solve an active-set Newton step on `free` with LM damping fallback on `sub_h`.
pub(super) fn solve_free_newton(
    dim: usize,
    neg_h: &[f64],
    score: &[f64],
    free: &[usize],
) -> Option<Vec<f64>> {
    let k = free.len();
    if k == 0 {
        return None;
    }
    let (sub_h, sub_s) = extract_subsystem(dim, neg_h, score, free);
    let mut d_free = solve_linear(k, &sub_h, &sub_s).filter(|d| {
        let dot: f64 = d.iter().zip(&sub_s).map(|(a, b)| a * b).sum();
        dot > 0.0
    });
    if d_free.is_none() {
        let mut lambda = 1e-5_f64;
        for _ in 0..14 {
            let mut damped = sub_h.clone();
            for d in 0..k {
                damped[d * k + d] += lambda * (1.0 + damped[d * k + d].abs());
            }
            if let Some(cand) = solve_linear(k, &damped, &sub_s) {
                let dot: f64 = cand.iter().zip(&sub_s).map(|(a, b)| a * b).sum();
                if dot > 0.0 {
                    d_free = Some(cand);
                    break;
                }
            }
            lambda *= 10.0;
        }
    }
    let d_free = d_free?;
    let mut full = vec![0.0_f64; dim];
    for (i, &fi) in free.iter().enumerate() {
        full[fi] = d_free[i];
    }
    Some(full)
}

/// Core damped active-set Newton–Raphson engine with exact analytic score and Hessian
/// (`B3D-WP-05a-46`).
#[allow(clippy::result_large_err)]
fn fit_eiv_core(
    design: &GrowthDesign,
    config: &EivConfig,
    is_hurdle: bool,
    ctl: &KernelCtl<'_>,
) -> Result<GrowthFit, KernelStop> {
    config.law.validate()?;
    config.d0_domain.validate()?;
    if design.stems.is_empty() {
        return Err(KernelStop::Refused(ref_218("growth.fit.eiv.empty_design")));
    }

    // Charge the first iteration before precomputing the integration tables.
    let mut meter = ctl.meter();
    meter.step_solver_iters(1)?;
    let meas_sd = config.estimator.meas_sd_in();
    let half_round = 0.5 * config.estimator.rounding_in();
    let (gl_x, gl_w) = gl48_nodes_weights();
    let (gh_z, gh_w) = gh32_normal_nodes_weights();
    let stems = precompute_stems(design, meas_sd, half_round, config.d0_domain, &gl_x, &gl_w);

    let dim = if is_hurdle { 6 } else { 5 };
    let (init_beta, init_log_sigma) = ols_initial_guess(design);
    let mut params = vec![0.0_f64; dim];
    params[0..4].copy_from_slice(&init_beta);
    params[4] = init_log_sigma;

    if is_hurdle {
        // Choose best initial logit(π) among {0.02, 0.5, 0.98} by exact NLL evaluation.
        let candidates = [-3.891_820_298_110_626_5, 0.0, 3.891_820_298_110_626_5];
        let mut best_g = 0.0_f64;
        let mut best_nll = f64::INFINITY;
        for &g in &candidates {
            params[5] = g;
            if let Some(ev) = eval_eiv_likelihood(
                &stems,
                &params,
                true,
                meas_sd,
                half_round,
                config.law,
                &gh_z,
                &gh_w,
                false,
            ) && ev.nll < best_nll
            {
                best_nll = ev.nll;
                best_g = g;
            }
        }
        params[5] = best_g;
    }

    let max_iters = ctl.budget.solver_iters.min(MAX_NEWTON_ITERS as u64) as usize;
    let mut nll_path = Vec::with_capacity(max_iters.min(32));
    let mut iterations = 0usize;
    let mut next_eval: Option<EvalResult> = None;

    let (final_eval, converged) = loop {
        // A full step already has derivatives. A backtracked step has only
        // the accepted objective. Resolve both at the returned parameters
        // before exiting, without starting a further Newton step.
        let at_limit = iterations == max_iters;
        if !at_limit {
            if iterations != 0 {
                meter.step_solver_iters(1)?;
            }
            iterations += 1;
        }
        let ev = match next_eval.take() {
            Some(cached) => cached,
            None => eval_eiv_likelihood(
                &stems, &params, is_hurdle, meas_sd, half_round, config.law, &gh_z, &gh_w, true,
            )
            .ok_or_else(|| KernelStop::Refused(ref_218("growth.fit.eiv.likelihood_undefined")))?,
        };

        nll_path.push(ev.nll);
        let mut neg_h = vec![0.0_f64; dim * dim];
        for i in 0..(dim * dim) {
            neg_h[i] = -ev.hessian[i];
        }

        // Hurdle π -> 0 boundary (`DDS_5* ≡ 0`): at `logit(π) == LOGIT_PI_MIN` with `score[5] <= 0`,
        // the positive component carries negligible weight (~9e-14) and KKT optimality holds.
        let hurdle_zero_boundary =
            is_hurdle && params[5] <= LOGIT_PI_MIN + 1e-12 && ev.score[5] <= 0.0;
        if hurdle_zero_boundary {
            break (ev, true);
        }

        let free = free_coordinates(&params, &ev.score, is_hurdle);
        let proj_max_score = free
            .iter()
            .map(|&k| ev.score[k].abs())
            .fold(0.0_f64, f64::max);
        let (sub_h, _) = extract_subsystem(dim, &neg_h, &ev.score, &free);
        let sub_invertible = bread_from_neg_hessian(free.len(), &sub_h).is_ok();

        let converged = proj_max_score <= SCORE_CONVERGENCE_TOL && sub_invertible;
        if converged || at_limit {
            break (ev, converged);
        }
        if proj_max_score <= SCORE_CONVERGENCE_TOL {
            // Flat / singular Hessian: cannot certify identified MLE; keep iterating to cap.
            next_eval = Some(ev);
            continue;
        }

        // Compute active-set Newton step. When a bounded nuisance coordinate (`ln σ_ζ` near
        // `LOG_SIGMA_MIN` or `logit π` near ±30) has vanishing Fisher information and still points
        // toward its bound, drive it directly to the bound while taking an exact Newton step on
        // the remaining well-conditioned block.
        let mut step_dir_opt = if sub_invertible {
            solve_free_newton(dim, &neg_h, &ev.score, &free)
        } else {
            None
        };

        if step_dir_opt.is_none() {
            let mut reduced = free.clone();
            let mut forced: Vec<(usize, f64)> = Vec::new();
            if is_hurdle && reduced.contains(&5) {
                if params[5] > 8.0 && ev.score[5] > 0.0 {
                    reduced.retain(|&k| k != 5);
                    forced.push((5, (LOGIT_PI_MAX - params[5]).min(8.0)));
                } else if params[5] < -8.0 && ev.score[5] < 0.0 {
                    reduced.retain(|&k| k != 5);
                    forced.push((5, (LOGIT_PI_MIN - params[5]).max(-8.0)));
                }
            }
            if reduced.contains(&4) && params[4] < -3.0 && ev.score[4] < 0.0 {
                reduced.retain(|&k| k != 4);
                forced.push((4, (LOG_SIGMA_MIN - params[4]).max(-2.0)));
            }
            if !forced.is_empty() {
                let mut cand = solve_free_newton(dim, &neg_h, &ev.score, &reduced)
                    .unwrap_or_else(|| vec![0.0_f64; dim]);
                for (idx, val) in forced {
                    cand[idx] = val;
                }
                step_dir_opt = Some(cand);
            }
        }

        if step_dir_opt.is_none() {
            step_dir_opt = solve_free_newton(dim, &neg_h, &ev.score, &free);
        }

        let Some(mut step_dir) = step_dir_opt else {
            next_eval = Some(ev);
            continue;
        };

        // Scale the entire `step_dir` uniformly by a single positive scalar so `step_dir · score > 0`
        // (guaranteed NLL descent) is preserved while bounding `(β, ln σ_ζ)` <= 2.0 and
        // `|Δlogit(π)| <= 8.0`.
        let core_dim = 5;
        let max_core_step = step_dir[..core_dim]
            .iter()
            .map(|v| v.abs())
            .fold(0.0_f64, f64::max);
        let mut scale = 1.0_f64;
        if max_core_step > 2.0 {
            scale = scale.min(2.0 / max_core_step);
        }
        if is_hurdle && step_dir[5].abs() > 8.0 {
            scale = scale.min(8.0 / step_dir[5].abs());
        }
        if scale < 1.0 {
            for v in &mut step_dir {
                *v *= scale;
            }
        }

        // Full Newton step first (reusing its analytic evaluation on accept, and permitting
        // projected score-norm reduction when ΔNLL is below floating-point NLL ULP rounding),
        // followed by cheap `need_derivs = false` backtracking only if the full step failed.
        let nll_ulp_tol = 1e-11 * (1.0 + ev.nll.abs());
        let mut accepted = false;
        let mut trial_full = vec![0.0_f64; dim];
        for k in 0..dim {
            trial_full[k] = params[k] + step_dir[k];
        }
        trial_full[4] = trial_full[4].clamp(LOG_SIGMA_MIN, LOG_SIGMA_MAX);
        if is_hurdle {
            trial_full[5] = trial_full[5].clamp(LOGIT_PI_MIN, LOGIT_PI_MAX);
        }
        if let Some(t_ev) = eval_eiv_likelihood(
            &stems,
            &trial_full,
            is_hurdle,
            meas_sd,
            half_round,
            config.law,
            &gh_z,
            &gh_w,
            true,
        ) {
            let t_free = free_coordinates(&trial_full, &t_ev.score, is_hurdle);
            let t_proj_max_score = t_free
                .iter()
                .map(|&k| t_ev.score[k].abs())
                .fold(0.0_f64, f64::max);
            let hit_new_bound = t_free.len() < free.len();
            let accept_full = t_ev.nll < ev.nll
                || (t_ev.nll <= ev.nll + nll_ulp_tol
                    && (t_proj_max_score < proj_max_score || hit_new_bound));
            if accept_full {
                params = trial_full;
                next_eval = Some(t_ev);
                accepted = true;
            }
        }

        if !accepted {
            let mut alpha = 0.5_f64;
            for _ in 0..12 {
                let mut trial = vec![0.0_f64; dim];
                for k in 0..dim {
                    trial[k] = params[k] + alpha * step_dir[k];
                }
                trial[4] = trial[4].clamp(LOG_SIGMA_MIN, LOG_SIGMA_MAX);
                if is_hurdle {
                    trial[5] = trial[5].clamp(LOGIT_PI_MIN, LOGIT_PI_MAX);
                }
                if let Some(t_ev) = eval_eiv_likelihood(
                    &stems,
                    &trial,
                    is_hurdle,
                    meas_sd,
                    half_round,
                    config.law,
                    &gh_z,
                    &gh_w,
                    false,
                ) && t_ev.nll < ev.nll
                {
                    params = trial;
                    accepted = true;
                    break;
                }
                alpha *= 0.5;
            }
        }

        // Guaranteed projected-gradient fallback if Newton/LM line search stalled (e.g., due to
        // bound projection changing an indefinite direction).
        if !accepted && proj_max_score > SCORE_CONVERGENCE_TOL {
            let mut grad_dir = vec![0.0_f64; dim];
            let mut g_scale = 0.0_f64;
            for &k in &free {
                grad_dir[k] = ev.score[k];
                g_scale = g_scale.max(ev.score[k].abs());
            }
            if g_scale > 0.0 {
                let step_cap = if is_hurdle && free.contains(&5) && ev.score[5].abs() == g_scale {
                    6.0
                } else {
                    1.0
                };
                for v in &mut grad_dir {
                    *v = (*v / g_scale) * step_cap;
                }
                let mut alpha = 1.0_f64;
                for _ in 0..10 {
                    let mut trial = vec![0.0_f64; dim];
                    for k in 0..dim {
                        trial[k] = params[k] + alpha * grad_dir[k];
                    }
                    trial[4] = trial[4].clamp(LOG_SIGMA_MIN, LOG_SIGMA_MAX);
                    if is_hurdle {
                        trial[5] = trial[5].clamp(LOGIT_PI_MIN, LOGIT_PI_MAX);
                    }
                    if let Some(t_ev) = eval_eiv_likelihood(
                        &stems,
                        &trial,
                        is_hurdle,
                        meas_sd,
                        half_round,
                        config.law,
                        &gh_z,
                        &gh_w,
                        false,
                    ) && t_ev.nll < ev.nll
                    {
                        params = trial;
                        accepted = true;
                        break;
                    }
                    alpha *= 0.25;
                }
            }
        }

        if !accepted && is_hurdle && params[5] <= LOGIT_PI_MIN + 2.0 {
            break (ev, true);
        }
        if !accepted {
            next_eval = Some(ev);
        }
    };
    let final_free = free_coordinates(&params, &final_eval.score, is_hurdle);
    let max_abs_score = final_free
        .iter()
        .map(|&k| final_eval.score[k].abs())
        .fold(0.0_f64, f64::max);

    let mut neg_h = vec![0.0_f64; dim * dim];
    for i in 0..(dim * dim) {
        neg_h[i] = -final_eval.hessian[i];
    }

    let full_cov_cr1 = if converged && final_eval.county_scores.len() >= 2 && final_free.len() >= 4
    {
        let (sub_h, _) = extract_subsystem(dim, &neg_h, &final_eval.score, &final_free);
        let sub_scores: BTreeMap<Fips, Vec<f64>> = final_eval
            .county_scores
            .iter()
            .map(|(&fips, v)| (fips, final_free.iter().map(|&idx| v[idx]).collect()))
            .collect();
        bread_from_neg_hessian(final_free.len(), &sub_h)
            .ok()
            .and_then(|bread| cr1(&bread, &CountyScoreMap(sub_scores)).ok())
    } else {
        None
    };
    let cov_cr1 = full_cov_cr1.as_ref().and_then(|c| c.submatrix(4).ok());

    let pi_hat = if is_hurdle {
        let g = params[5].clamp(LOGIT_PI_MIN, LOGIT_PI_MAX);
        let p = if g >= 0.0 {
            1.0 / (1.0 + det::exp(-g))
        } else {
            let eg = det::exp(g);
            eg / (1.0 + eg)
        };
        Some(p)
    } else {
        None
    };

    meter.checkpoint()?;
    Ok(GrowthFit {
        beta: [params[0], params[1], params[2], params[3]],
        sigma_zeta: det::exp(params[4].clamp(LOG_SIGMA_MIN, LOG_SIGMA_MAX)),
        pi_hat,
        cov_cr1,
        full_cov_cr1,
        nll: final_eval.nll,
        nll_path,
        n: design.stems.len() as u64,
        counties: design.counties,
        iterations,
        max_abs_score,
        converged,
        determinism: DeterminismClass::BitwisePortable,
        law: config.law,
    })
}

/// Fit `LatentEndpointEiv` full-roster marginal MLE on `design` (`BD-167`, §14.1, `B3D-WP-05a-46`).
#[allow(clippy::result_large_err)]
pub fn fit_latent_endpoint(
    design: &GrowthDesign,
    config: &EivConfig,
    ctl: &KernelCtl<'_>,
) -> Result<GrowthFit, KernelStop> {
    if !matches!(config.estimator, ProductionEstimator::LatentEndpointEiv { .. }) {
        return Err(KernelStop::Refused(ref_218(
            "growth.fit.eiv.expected_latent_endpoint",
        )));
    }
    fit_eiv_core(design, config, false, ctl)
}

/// Fit `HurdleCensoredEiv` full-roster marginal MLE on `design` (`BD-167`, §14.1, `B3D-WP-05a-46`).
#[allow(clippy::result_large_err)]
pub fn fit_hurdle(
    design: &GrowthDesign,
    config: &EivConfig,
    ctl: &KernelCtl<'_>,
) -> Result<GrowthFit, KernelStop> {
    if !matches!(config.estimator, ProductionEstimator::HurdleCensoredEiv { .. }) {
        return Err(KernelStop::Refused(ref_218(
            "growth.fit.eiv.expected_hurdle_censored",
        )));
    }
    fit_eiv_core(design, config, true, ctl)
}

/// Negative-control `PositiveOnlyFoil` result (`INV-GROW-18`; compiled ONLY under
/// `cfg(any(test, feature = "t-layer"))`, NEVER in release production closures).
#[cfg(any(test, feature = "t-layer"))]
#[derive(Clone, Debug, PartialEq)]
pub struct PositiveOnlyFoilResult {
    pub total_stems: u64,
    pub kept_positive_stems: u64,
    pub dropped_nonpositive_stems: u64,
    pub mean_positive_ddbh_in: f64,
}

/// Negative-control `PositiveOnlyFoil` kernel (`INV-GROW-18`, `B3D-WP-05a-47`).
///
/// Drops stems with `D_1^{obs} <= D_0^{obs}` and computes the naive selection-biased mean
/// increment over strictly positive increments (`D_1^{obs} > D_0^{obs}`). Compiled ONLY under
/// `cfg(any(test, feature = "t-layer"))`.
#[cfg(any(test, feature = "t-layer"))]
#[allow(clippy::result_large_err)]
pub fn run_positive_only_foil(design: &GrowthDesign) -> Result<PositiveOnlyFoilResult, Refusal> {
    if design.stems.is_empty() {
        return Err(ref_218("growth.fit.foil.empty_design"));
    }
    let mut kept = 0u64;
    let mut sum_ddbh = 0.0_f64;
    for st in &design.stems {
        let delta = st.d1_obs_in - st.d0_obs_in;
        if delta > 0.0 {
            kept += 1;
            sum_ddbh += delta;
        }
    }
    let total = design.stems.len() as u64;
    let mean_positive_ddbh_in = if kept > 0 {
        sum_ddbh / (kept as f64)
    } else {
        0.0
    };
    Ok(PositiveOnlyFoilResult {
        total_stems: total,
        kept_positive_stems: kept,
        dropped_nonpositive_stems: total - kept,
        mean_positive_ddbh_in,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fit::design::GrowthStemRecord;
    use fforest_core::ids::Digest32;
    use fforest_core::kernelctl::{NeverCancel, WorkBudget};
    use fforest_core::rand::PhiloxKey;
    use fforest_core::time::ForestTime;

    fn test_ctl(iters: u64) -> KernelCtl<'static> {
        static NC: NeverCancel = NeverCancel;
        KernelCtl {
            seed: PhiloxKey {
                seed: 1,
                kernel: 1001,
                tile: 0,
            },
            now: ForestTime::from_micros(1_780_272_000_000_000),
            budget: WorkBudget {
                stand_years: 0,
                solver_iters: iters,
            },
            determinism: DeterminismClass::BitwisePortable,
            cancel: &NC,
        }
    }

    #[test]
    fn endpoint_score_interval_kat() {
        // o = 10.0, h = 0.05, D* = 10.02, σ = 0.15 => Φ(0.2) - Φ(-0.4667) = 0.5793 - 0.3204 = 0.2589.
        let p = score_endpoint_interval(&EndpointScoreSpec {
            obs_in: 10.0,
            half_rounding_in: 0.05,
            latent_in: 10.02,
            meas_sd_in: 0.15,
        })
        .unwrap();
        assert!((p - 0.2589).abs() < 1e-4, "p={p}");
    }

    #[test]
    fn quadrature_nodes_fixed() {
        let q1 = quadrature_tables();
        let q2 = quadrature_tables();
        assert_eq!(q1.gl48_nodes.len(), 48);
        assert_eq!(q1.gh32_normal_nodes.len(), 32);
        // Bit-identical across calls.
        for i in 0..48 {
            assert_eq!(q1.gl48_nodes[i].to_bits(), q2.gl48_nodes[i].to_bits());
            assert_eq!(q1.gl48_weights[i].to_bits(), q2.gl48_weights[i].to_bits());
        }
        for i in 0..32 {
            assert_eq!(
                q1.gh32_normal_nodes[i].to_bits(),
                q2.gh32_normal_nodes[i].to_bits()
            );
            assert_eq!(
                q1.gh32_normal_weights[i].to_bits(),
                q2.gh32_normal_weights[i].to_bits()
            );
        }
        let gl_wsum: f64 = q1.gl48_weights.iter().sum();
        assert!((gl_wsum - 2.0).abs() < 1e-13, "gl_wsum={gl_wsum}");
        let gh_wsum: f64 = q1.gh32_normal_weights.iter().sum();
        let gh_var: f64 = q1
            .gh32_normal_nodes
            .iter()
            .zip(&q1.gh32_normal_weights)
            .map(|(z, w)| w * z * z)
            .sum();
        assert!((gh_wsum - 1.0).abs() < 1e-13, "gh_wsum={gh_wsum}");
        assert!((gh_var - 1.0).abs() < 1e-13, "gh_var={gh_var}");
    }

    fn derivative_panel() -> GrowthDesign {
        let mut stems = Vec::new();
        for i in 0..24usize {
            let c = Fips::new(if i < 12 { "48001" } else { "48003" }).unwrap();
            let d0 = 7.0 + (i % 6) as f64 * 1.2;
            let d1 = d0 + 0.6 + (i % 4) as f64 * 0.25;
            stems.push(GrowthStemRecord {
                county: c,
                pair_id: Digest32::derive("fd/test", &[i as u8]),
                d0_obs_in: d0,
                d1_obs_in: d1,
                ba_ft2_ac: 60.0 + (i % 5) as f64 * 15.0,
                si_ft: 62.0 + (i % 3) as f64 * 8.0,
                remper_y: 4.5 + (i % 3) as f64 * 0.5,
                taper_scale_0: 1.0,
                taper_scale_1: if i % 4 == 0 { 0.99 } else { 1.0 },
                height_changed: i % 4 == 0,
            });
        }
        GrowthDesign {
            stems,
            pairs: 24,
            counties: 2,
            volume_edition: "NSVB-2023".to_owned(),
            excluded_height_change_count: 0,
        }
    }

    fn check_terminal_growth_fit(hurdle: bool) {
        let mut design = derivative_panel();
        if hurdle {
            // Include a genuine zero component and leave positive increments.
            for stem in design.stems.iter_mut().step_by(3) {
                stem.d1_obs_in = stem.d0_obs_in;
            }
        }
        let config = EivConfig {
            estimator: if hurdle {
                ProductionEstimator::HurdleCensoredEiv {
                    meas_sd_in: 0.15,
                    rounding_in: 0.1,
                }
            } else {
                ProductionEstimator::LatentEndpointEiv {
                    meas_sd_in: 0.15,
                    rounding_in: 0.1,
                }
            },
            law: EndpointLaw::RecoverDgp,
            d0_domain: D0Domain::RECOVER_DEFAULT,
        };
        let fit = if hurdle {
            fit_hurdle
        } else {
            fit_latent_endpoint
        };
        let (gl_x, gl_w) = gl48_nodes_weights();
        let (gh_z, gh_w) = gh32_normal_nodes_weights();
        let pre = precompute_stems(&design, 0.15, 0.05, config.d0_domain, &gl_x, &gl_w);
        let mut prefix = Vec::new();
        for cap in 1..=5 {
            let result = fit(&design, &config, &test_ctl(cap)).unwrap();
            assert!(result.iterations <= cap as usize);
            // Reconstruct the working coordinates solely from the public fit.
            let mut params = result.beta.to_vec();
            params.push(det::ln(result.sigma_zeta));
            if let Some(p) = result.pi_hat {
                params.push(det::ln(p / (1.0 - p)));
            }
            let check = eval_eiv_likelihood(
                &pre, &params, hurdle, 0.15, 0.05, config.law, &gh_z, &gh_w, true,
            )
            .unwrap();
            let score = free_coordinates(&params, &check.score, hurdle)
                .into_iter()
                .map(|i| check.score[i].abs())
                .fold(0.0, f64::max);
            assert!(
                (result.nll - check.nll).abs() <= 1e-10,
                "budget {cap}, reported {}, recomputed {}",
                result.nll,
                check.nll
            );
            assert!((result.max_abs_score - score).abs() < 1e-8 * (1.0 + score));
            assert_eq!(result.nll_path.last(), Some(&result.nll));
            assert!(result.nll_path.starts_with(&prefix));
            if !result.converged {
                assert_eq!(result.iterations, cap as usize);
                assert!(result.full_cov_cr1.is_none());
            }
            prefix = result.nll_path;
        }
        assert!(matches!(
            fit(&design, &config, &test_ctl(0)),
            Err(KernelStop::BudgetExhausted { at_step: 0 })
        ));
        struct CancelAfterAdmission(std::cell::Cell<bool>);
        impl fforest_core::kernelctl::CancelProbe for CancelAfterAdmission {
            fn requested(&self) -> bool {
                self.0.replace(true)
            }
        }
        for cap in [1, 5] {
            let cancel = CancelAfterAdmission(std::cell::Cell::new(false));
            let ctl = KernelCtl {
                cancel: &cancel,
                ..test_ctl(cap)
            };
            assert!(matches!(
                fit(&design, &config, &ctl),
                Err(KernelStop::Cancelled { at_step: 1 })
            ));
        }
    }

    #[test]
    fn terminal_fit_at_iteration_limit_latent() {
        check_terminal_growth_fit(false);
    }

    #[test]
    fn terminal_fit_at_iteration_limit_after_backtracking() {
        let mut design = derivative_panel();
        let config = EivConfig {
            estimator: ProductionEstimator::LatentEndpointEiv {
                meas_sd_in: 0.15,
                rounding_in: 0.1,
            },
            law: EndpointLaw::RecoverDgp,
            d0_domain: D0Domain::RECOVER_DEFAULT,
        };
        let (gl_x, gl_w) = gl48_nodes_weights();
        let (gh_z, gh_w) = gh32_normal_nodes_weights();
        // This one negative measured increment makes the first full step
        // worse (191.0983 -> 191.6902) and the half step better (190.3914).
        design.stems[0].d1_obs_in = design.stems[0].d0_obs_in - 0.6;
        let pre = precompute_stems(&design, 0.15, 0.05, config.d0_domain, &gl_x, &gl_w);
        let eval = |p: &[f64]| {
            eval_eiv_likelihood(&pre, p, false, 0.15, 0.05, config.law, &gh_z, &gh_w, true)
        };
        let (beta, log_sd) = ols_initial_guess(&design);
        let mut initial = beta.to_vec();
        initial.push(log_sd);
        let start = eval(&initial).unwrap();
        let h: Vec<_> = start.hessian.iter().map(|x| -x).collect();
        let dir = solve_free_newton(5, &h, &start.score, &[0, 1, 2, 3, 4]).unwrap();
        let scale = 2.0 / dir.iter().map(|v| v.abs()).fold(2.0, f64::max);
        let candidate = |alpha: f64| {
            let mut p: Vec<_> = initial
                .iter()
                .zip(&dir)
                .map(|(&x, &d)| x + alpha * (scale * d))
                .collect();
            p[4] = p[4].clamp(LOG_SIGMA_MIN, LOG_SIGMA_MAX);
            p
        };
        let full = eval(&candidate(1.0)).unwrap();
        let params = candidate(0.5);
        let shorter = eval(&params).unwrap();
        assert!(shorter.nll < start.nll && start.nll < full.nll);
        let result = fit_latent_endpoint(&design, &config, &test_ctl(1)).unwrap();
        assert_eq!(result.beta, params[..4]);
        assert_eq!(result.nll_path, [start.nll, shorter.nll]);
        assert_eq!(result.nll, shorter.nll);
        assert_eq!(
            result.max_abs_score,
            shorter.score.iter().map(|s| s.abs()).fold(0.0, f64::max)
        );
    }

    #[test]
    fn terminal_fit_at_iteration_limit_hurdle() {
        check_terminal_growth_fit(true);
    }

    #[test]
    fn analytic_score_and_hessian_match_fd() {
        let design = derivative_panel();
        let (gl_x, gl_w) = gl48_nodes_weights();
        let (gh_z, gh_w) = gh32_normal_nodes_weights();
        let pre = precompute_stems(&design, 0.15, 0.05, D0Domain::RECOVER_DEFAULT, &gl_x, &gl_w);

        // Verify both LatentEndpointEiv (RecoverDgp & AdrGrow07InsideBark) and HurdleCensoredEiv.
        for (is_hurdle, law) in [
            (false, EndpointLaw::RecoverDgp),
            (
                false,
                EndpointLaw::AdrGrow07InsideBark { bark_ratio: 0.87 },
            ),
            (true, EndpointLaw::RecoverDgp),
        ] {
            let params: Vec<f64> = if is_hurdle {
                vec![0.55, 0.82, -0.005, 0.014, -1.1, 0.7]
            } else {
                vec![0.55, 0.82, -0.005, 0.014, -1.1]
            };
            let ev = eval_eiv_likelihood(&pre, &params, is_hurdle, 0.15, 0.05, law, &gh_z, &gh_w, true)
                .unwrap();
            let dim = params.len();
            let eps = 1e-6;
            for k in 0..dim {
                let mut p_plus = params.clone();
                let mut p_minus = params.clone();
                p_plus[k] += eps;
                p_minus[k] -= eps;
                let e_p = eval_eiv_likelihood(&pre, &p_plus, is_hurdle, 0.15, 0.05, law, &gh_z, &gh_w, true)
                    .unwrap();
                let e_m = eval_eiv_likelihood(&pre, &p_minus, is_hurdle, 0.15, 0.05, law, &gh_z, &gh_w, true)
                    .unwrap();
                // Score = -d(NLL)/dθ
                let fd_score = -(e_p.nll - e_m.nll) / (2.0 * eps);
                let rel_s = (ev.score[k] - fd_score).abs() / (1.0 + fd_score.abs());
                assert!(
                    rel_s < 1e-6,
                    "score mismatch (hurdle={is_hurdle}, law={law:?}, k={k}): analytic={} fd={fd_score}",
                    ev.score[k]
                );
                for j in 0..dim {
                    let fd_hess = (e_p.score[j] - e_m.score[j]) / (2.0 * eps);
                    let h_jk = ev.hessian[j * dim + k];
                    let rel_h = (h_jk - fd_hess).abs() / (1.0 + fd_hess.abs());
                    assert!(
                        rel_h < 1e-5,
                        "hess mismatch (hurdle={is_hurdle}, law={law:?}, j={j}, k={k}): analytic={h_jk} fd={fd_hess}"
                    );
                }
            }
        }
    }

    #[test]
    fn newton_stops_1e9_or_100() {
        // 1) Planted flat/unidentified likelihood (identical covariates on all stems => rank-deficient
        //    Hessian): hits 100 iterations, returns converged = false, and bind_card emits no card.
        let mut flat_stems = Vec::new();
        for i in 0..20usize {
            flat_stems.push(GrowthStemRecord {
                county: Fips::new(if i < 10 { "48001" } else { "48003" }).unwrap(),
                pair_id: Digest32::derive("flat", &[i as u8]),
                d0_obs_in: 10.0,
                d1_obs_in: 11.0,
                ba_ft2_ac: 90.0,
                si_ft: 70.0,
                remper_y: 5.0,
                taper_scale_0: 1.0,
                taper_scale_1: 1.0,
                height_changed: false,
            });
        }
        let flat_design = GrowthDesign {
            stems: flat_stems,
            pairs: 20,
            counties: 2,
            volume_edition: "NSVB-2023".to_owned(),
            excluded_height_change_count: 0,
        };
        let cfg = EivConfig {
            estimator: ProductionEstimator::LatentEndpointEiv {
                meas_sd_in: 0.15,
                rounding_in: 0.1,
            },
            law: EndpointLaw::RecoverDgp,
            d0_domain: D0Domain::RECOVER_DEFAULT,
        };
        let ctl = test_ctl(200);
        let flat_fit = fit_latent_endpoint(&flat_design, &cfg, &ctl).unwrap();
        assert_eq!(flat_fit.iterations, MAX_NEWTON_ITERS);
        assert!(!flat_fit.converged);
        assert!(flat_fit.cov_cr1.is_none());

        // 2) Well-posed panel with full-rank covariates converges with max |score| <= 1e-9.
        let mut good_stems = Vec::new();
        let beta = [0.60, 0.85, -0.006, 0.015];
        for i in 0..120usize {
            let c_code = format!("48{:03}", 1 + (i % 6) * 2);
            let d0 = 6.0 + ((i * 7) % 10) as f64;
            let ba = 50.0 + ((i * 13) % 90) as f64;
            let si = 58.0 + ((i * 11) % 26) as f64;
            let remper = 4.0 + (i % 3) as f64;
            let zeta = if i % 2 == 0 { 0.2 } else { -0.2 };
            let dds = det::exp(beta[0] + beta[1] * det::ln(d0) + beta[2] * ba + beta[3] * si + zeta);
            let d1 = EndpointLaw::RecoverDgp.eval_d1(d0, remper, dds);
            let d1_r = (d1 * 10.0).round() / 10.0;
            good_stems.push(GrowthStemRecord {
                county: Fips::new(&c_code).unwrap(),
                pair_id: Digest32::derive("good", &[i as u8]),
                d0_obs_in: d0,
                d1_obs_in: d1_r,
                ba_ft2_ac: ba,
                si_ft: si,
                remper_y: remper,
                taper_scale_0: 1.0,
                taper_scale_1: 1.0,
                height_changed: false,
            });
        }
        let good_design = GrowthDesign {
            stems: good_stems,
            pairs: 120,
            counties: 6,
            volume_edition: "NSVB-2023".to_owned(),
            excluded_height_change_count: 0,
        };
        let good_fit = fit_latent_endpoint(&good_design, &cfg, &ctl).unwrap();
        assert!(
            good_fit.converged,
            "expected convergence: iters={} max_score={}",
            good_fit.iterations,
            good_fit.max_abs_score
        );
        assert!(good_fit.max_abs_score <= SCORE_CONVERGENCE_TOL);
        assert!(good_fit.cov_cr1.is_some());
    }

    #[test]
    fn endpoint_law_pluggable() {
        let beta = [0.60, 0.85, -0.006, 0.015];
        let law_a = EndpointLaw::RecoverDgp;
        let law_b = EndpointLaw::AdrGrow07InsideBark { bark_ratio: 0.87 };

        let dds_ref = det::exp(beta[0] + beta[1] * det::ln(10.0) + beta[2] * 90.0 + beta[3] * 70.0);
        let d1_a = law_a.eval_d1(10.0, 5.0, dds_ref);
        let d1_b = law_b.eval_d1(10.0, 5.0, dds_ref);
        assert!(
            (d1_a - d1_b).abs() > 0.1,
            "laws must give distinct D_1* predictions: d1_a={d1_a} d1_b={d1_b}"
        );

        let build_for_law = |law: EndpointLaw| {
            let mut stems = Vec::new();
            for i in 0..120usize {
                let c_code = format!("48{:03}", 1 + (i % 6) * 2);
                let d0 = 6.0 + ((i * 7) % 10) as f64;
                let ba = 50.0 + ((i * 13) % 90) as f64;
                let si = 58.0 + ((i * 11) % 26) as f64;
                let remper = 4.0 + (i % 3) as f64;
                let zeta = if i % 2 == 0 { 0.32 } else { -0.32 };
                let dds = det::exp(
                    beta[0] + beta[1] * det::ln(d0) + beta[2] * ba + beta[3] * si + zeta,
                );
                let d1 = law.eval_d1(d0, remper, dds);
                stems.push(GrowthStemRecord {
                    county: Fips::new(&c_code).unwrap(),
                    pair_id: Digest32::derive("law", &[i as u8]),
                    d0_obs_in: d0,
                    d1_obs_in: (d1 * 10.0).round() / 10.0,
                    ba_ft2_ac: ba,
                    si_ft: si,
                    remper_y: remper,
                    taper_scale_0: 1.0,
                    taper_scale_1: 1.0,
                    height_changed: false,
                });
            }
            GrowthDesign {
                stems,
                pairs: 120,
                counties: 6,
                volume_edition: "NSVB-2023".to_owned(),
                excluded_height_change_count: 0,
            }
        };

        let ctl = test_ctl(100);
        let cfg_a = EivConfig {
            estimator: ProductionEstimator::LatentEndpointEiv {
                meas_sd_in: 0.15,
                rounding_in: 0.1,
            },
            law: law_a,
            d0_domain: D0Domain::RECOVER_DEFAULT,
        };
        let cfg_b = EivConfig {
            estimator: cfg_a.estimator,
            law: law_b,
            d0_domain: D0Domain::RECOVER_DEFAULT,
        };

        let fit_a = fit_latent_endpoint(&build_for_law(law_a), &cfg_a, &ctl).unwrap();
        let fit_b = fit_latent_endpoint(&build_for_law(law_b), &cfg_b, &ctl).unwrap();
        assert!(fit_a.converged && fit_b.converged);
        let pred_a = fit_a.predict_ddbh(&ReferenceStem::RECOVER_REF);
        let pred_b = fit_b.predict_ddbh(&ReferenceStem::RECOVER_REF);
        assert!(
            (pred_a - (d1_a - 10.0)).abs() < 0.08,
            "pred_a={pred_a} true={}",
            d1_a - 10.0
        );
        assert!(
            (pred_b - (d1_b - 10.0)).abs() < 0.08,
            "pred_b={pred_b} true={}",
            d1_b - 10.0
        );
    }

    #[test]
    fn nonpositive_increments_kept() {
        use crate::fit::HeightChangeRule;
        use crate::fit::design::build_growth_design;
        use crate::fit::recovery::{Probe, RecoveryDgp};
        use fforest_core::data_contract::FiaTreeStatus;
        use fforest_core::units::Known;

        let corpus = RecoveryDgp::new(Probe::Zero).simulate(0).unwrap();
        let expected_survivors = corpus
            .pairs
            .iter()
            .flat_map(|r| r.stems.iter())
            .filter(|s| {
                s.status == FiaTreeStatus::Survivor
                    && s.prev_dbh.is_some()
                    && matches!(s.dbh, Known::Is(_))
            })
            .count();
        let expected_nonpositive = corpus
            .pairs
            .iter()
            .flat_map(|r| r.stems.iter())
            .filter(|s| match (&s.prev_dbh, &s.dbh) {
                (Some(p), Known::Is(c)) => c.v <= p.v,
                _ => false,
            })
            .count();
        assert!(expected_nonpositive > 2500, "zero DGP must have ~50%+ nonpositive increments");

        let design = build_growth_design(
            &corpus,
            None,
            None,
            HeightChangeRule::ExplicitCovariate,
        )
        .unwrap();
        assert_eq!(design.stems.len(), expected_survivors);
        let kept_nonpositive = design
            .stems
            .iter()
            .filter(|s| s.d1_obs_in <= s.d0_obs_in)
            .count();
        assert_eq!(kept_nonpositive, expected_nonpositive);
    }

    #[test]
    fn latent_endpoint_recovers_main_dgp() {
        use crate::fit::recovery::{CHI2_4_CRIT, cached_main_reps_0_to_9};

        let reports = cached_main_reps_0_to_9();
        assert_eq!(reports.len(), 10);
        let mut recovered_count = 0usize;
        for r in reports {
            assert!(
                r.growth_fit.converged,
                "rep {} failed to converge (iters={}, score={})",
                r.replicate,
                r.growth_fit.iterations,
                r.growth_fit.max_abs_score
            );
            let cov = r.growth_fit.cov_cr1.as_ref().expect("finite CR1 cov");
            assert!(cov.entries.iter().all(|v| v.is_finite()));
            assert!(r.w_g.is_finite());
            if r.w_g <= CHI2_4_CRIT {
                recovered_count += 1;
            }
        }
        assert!(
            recovered_count >= 9,
            "expected >= 9/10 reps with W_g <= {CHI2_4_CRIT}, got {recovered_count}"
        );
    }

    #[test]
    fn hurdle_zero_mass_recovers() {
        use crate::fit::recovery::{PROBE_ZERO_DDBH_MAX_IN, Probe, report};

        let ctl = test_ctl(100);
        let rep = report(Probe::Zero, 0, &ctl).unwrap();
        assert!(
            rep.growth_fit.converged,
            "zero hurdle did not converge: iters={} score={} pi={:?}",
            rep.growth_fit.iterations,
            rep.growth_fit.max_abs_score,
            rep.pi_hat
        );
        let pi_hat = rep.pi_hat.expect("pi_hat recorded in report");
        assert!(pi_hat < 0.05, "expected pi_hat ~ 0, got {pi_hat}");
        assert!(
            rep.predicted_ref_ddbh_in <= PROBE_ZERO_DDBH_MAX_IN,
            "expected ΔDBH <= {PROBE_ZERO_DDBH_MAX_IN}, got {}",
            rep.predicted_ref_ddbh_in
        );
        assert!(rep.recovered);
    }

    #[test]
    fn hurdle_and_latent_agree_when_pi_one() {
        use crate::fit::HeightChangeRule;
        use crate::fit::design::build_growth_design;
        use crate::fit::recovery::{
            Probe, ROUNDING_IN, RecoveryDgp, SIGMA_MEAS_IN, cached_main_reps_0_to_9,
        };

        let latent = &cached_main_reps_0_to_9()[0].growth_fit;
        let corpus = RecoveryDgp::new(Probe::Main).simulate(0).unwrap();
        let design = build_growth_design(
            &corpus,
            None,
            None,
            HeightChangeRule::ExplicitCovariate,
        )
        .unwrap();
        let cfg = EivConfig {
            estimator: ProductionEstimator::HurdleCensoredEiv {
                meas_sd_in: SIGMA_MEAS_IN,
                rounding_in: ROUNDING_IN,
            },
            law: EndpointLaw::RecoverDgp,
            d0_domain: D0Domain::RECOVER_DEFAULT,
        };
        let ctl = test_ctl(100);
        let hurdle = fit_hurdle(&design, &cfg, &ctl).unwrap();
        assert!(hurdle.converged, "hurdle on main DGP must converge");
        let pi_hat = hurdle.pi_hat.expect("hurdle pi_hat");
        assert!(pi_hat > 0.98, "expected pi_hat -> 1 on main DGP, got {pi_hat}");
        let cov = latent.cov_cr1.as_ref().expect("latent CR1 cov");
        for idx in 0..4 {
            let se = cov.se(idx).unwrap();
            let diff = (hurdle.beta[idx] - latent.beta[idx]).abs();
            assert!(
                diff <= se,
                "beta[{idx}] hurdle={} latent={} diff={diff} se={se}",
                hurdle.beta[idx],
                latent.beta[idx]
            );
        }
    }

    #[test]
    fn low_growth_probe_recovers() {
        use crate::fit::recovery::{CHI2_4_CRIT, Probe, report};

        let ctl = test_ctl(100);
        let mut recovered_count = 0usize;
        for r in 0u32..10 {
            let rep = report(Probe::Low, r, &ctl).unwrap();
            assert!(
                rep.growth_fit.converged,
                "low probe rep {r} did not converge"
            );
            if rep.w_g <= CHI2_4_CRIT {
                recovered_count += 1;
            }
        }
        assert!(
            recovered_count >= 9,
            "expected >= 9/10 low-probe reps with W_g <= {CHI2_4_CRIT}, got {recovered_count}"
        );
    }
}
