//! FS-05 cloglog mortality MLE with `ln(exposure)` offset, per-stem `at_risk_y`/`CensoringRecord`
//! likelihood contributions, `MortalityEstimand` enforcement, and CR1 county-cluster SEs
//! (`BD-167`, §14.1, `B3D-WP-05a-46`, `-56`).

use super::MortalityEstimand;
use super::cluster::{CountyScoreMap, Cr1Covariance, bread_from_neg_hessian, cr1};
use super::contract::ProductionMortalityEstimand;
use super::design::{MortalityDesign, MortalityStemRecord};
use super::eiv::{MAX_NEWTON_ITERS, SCORE_CONVERGENCE_TOL};
use super::math::solve_linear;
use fforest_core::data_contract::CensoringRecord;
use fforest_core::ids::Fips;
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::units::Ratio;
use std::collections::BTreeMap;

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Typed input for computing cloglog survival `S(t) = (1 - p_annual)^t = exp(-λ t)` (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnualSurvivalSpec {
    pub annual_mort_prob: f64,
    pub exposure_y: f64,
}

/// Evaluate `S(t) = exp(-(-ln(1 - p_annual)) * t)` through `lift::det` (`B3D-WP-05a-56`).
#[allow(clippy::result_large_err)]
pub fn survival_for_exposure(spec: &AnnualSurvivalSpec) -> Result<f64, Refusal> {
    if !spec.annual_mort_prob.is_finite()
        || spec.annual_mort_prob < 0.0
        || spec.annual_mort_prob >= 1.0
        || !spec.exposure_y.is_finite()
        || spec.exposure_y < 0.0
    {
        return Err(ref_218("growth.fit.mortality.annual_survival_spec"));
    }
    // Recover the subtraction residual. For p below half an ulp the rounded
    // survival is one, but its log still contributes -p per year.
    let p = spec.annual_mort_prob;
    let q = 1.0 - p;
    let log_survival = det::ln(q) + ((1.0 - q) - p) / q;
    Ok(det::exp(log_survival * spec.exposure_y))
}

// Compute the width before rounding either endpoint. Both numerators are
// nonnegative and every cross product fits in u128, even if the difference
// would not fit the stored Ratio type.
fn interval_width(lo: Ratio, hi: Ratio) -> Option<f64> {
    if lo < Ratio::ZERO || hi <= lo || hi.as_f64() <= lo.as_f64() {
        return None;
    }
    let num = (hi.num() as u128) * u128::from(lo.den()) - (lo.num() as u128) * u128::from(hi.den());
    let den = u128::from(hi.den()) * u128::from(lo.den());
    Some(num as f64 / den as f64)
}

/// Typed input for computing one stem's likelihood contribution under `IndependentCensoring`
/// (`B3D-WP-05a-56`, `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StemContributionSpec {
    /// Linear predictor `η = x β` (so annual hazard `λ = exp(η)` and `S(t) = exp(-λ t)`).
    pub linear_pred: f64,
    pub at_risk_lo_y: f64,
    pub at_risk_hi_y: f64,
    pub censoring: CensoringRecord,
}

/// Evaluate one stem's probability contribution under `IndependentCensoring`:
/// - `Uncensored` -> `Some(S(at_risk_hi_y))`
/// - `TimedRemoval { removal_y }` -> `Some(S(removal_y))`
/// - `UntimedRemoval` -> `Some(S((at_risk_lo_y + at_risk_hi_y) / 2))`
/// - `IntervalDetected { lo_y, hi_y }` -> `Some(S(lo_y) - S(hi_y))`
/// - `MissingStatus` -> `None` (excluded and counted)
#[allow(clippy::result_large_err)]
pub fn stem_likelihood_contribution(spec: &StemContributionSpec) -> Result<Option<f64>, Refusal> {
    if !spec.linear_pred.is_finite()
        || !spec.at_risk_lo_y.is_finite()
        || !spec.at_risk_hi_y.is_finite()
        || spec.at_risk_lo_y < 0.0
        || spec.at_risk_hi_y < spec.at_risk_lo_y
    {
        return Err(ref_218("growth.fit.mortality.stem_contrib_spec"));
    }
    let lam = det::exp(spec.linear_pred);
    let hazard = |t: f64| {
        if t == 0.0 {
            0.0
        } else if lam.is_normal() {
            lam * t
        } else {
            // The product can be representable even if exp(eta) is not.
            det::exp(spec.linear_pred + det::ln(t))
        }
    };
    match spec.censoring {
        CensoringRecord::Uncensored => Ok(Some(det::exp(-hazard(spec.at_risk_hi_y)))),
        CensoringRecord::TimedRemoval { removal_y } => {
            let t = removal_y.as_f64();
            if t < spec.at_risk_lo_y || t > spec.at_risk_hi_y {
                return Err(ref_218("growth.fit.mortality.timed_removal_y"));
            }
            Ok(Some(det::exp(-hazard(t))))
        }
        CensoringRecord::UntimedRemoval => {
            let mid = spec.at_risk_lo_y.midpoint(spec.at_risk_hi_y);
            Ok(Some(det::exp(-hazard(mid))))
        }
        CensoringRecord::IntervalDetected { lo_y, hi_y } => {
            let lo = lo_y.as_f64();
            if lo < spec.at_risk_lo_y || hi_y.as_f64() > spec.at_risk_hi_y {
                return Err(ref_218("growth.fit.mortality.interval_detected_bounds"));
            }
            let width = interval_width(lo_y, hi_y)
                .ok_or_else(|| ref_218("growth.fit.mortality.interval_detected_bounds"))?;
            // S(lo) * (1 - exp(-lambda * width)) retains very small events.
            Ok(Some(det::exp(-hazard(lo)) * -det::expm1(-hazard(width))))
        }
        CensoringRecord::MissingStatus => Ok(None),
    }
}

/// Fitted cloglog mortality model returned by [`fit_cloglog`].
#[derive(Clone, Debug, PartialEq)]
pub struct MortalityFit {
    /// Regression coefficients `[α_0, α_1, α_2]` on `[1, D_0^{obs}, BA]`.
    pub alpha: [f64; 3],
    /// County-cluster CR1 sandwich covariance (`3×3`).
    pub cov_cr1: Option<Cr1Covariance>,
    /// Declared mortality estimand (`IndependentCensoring` in production).
    pub estimand: MortalityEstimand,
    /// Final negative log-likelihood.
    pub nll: f64,
    /// Negative log-likelihood at each iterate, including the final accepted step.
    pub nll_path: Vec<f64>,
    /// Number of stems included in likelihood (excluding `MissingStatus`).
    pub n: u64,
    /// Number of excluded `MissingStatus` stems.
    pub missing_status_count: u64,
    /// Number of counties (`G`).
    pub counties: u32,
    /// Iterations executed.
    pub iterations: usize,
    /// Final `max |score_k|`.
    pub max_abs_score: f64,
    /// True iff `max_abs_score <= 1e-9` and `-H` is invertible.
    pub converged: bool,
    /// Actual determinism achieved (`BitwisePortable`).
    pub determinism: DeterminismClass,
}

/// Evaluate exact stem log-likelihood, `∂ℓ/∂η`, and `∂²ℓ/∂η²` for one stem under
/// `IndependentCensoring` (`B3D-WP-05a-56`).
#[inline]
pub(super) fn eval_stem_loglik(
    eta: f64,
    at_risk_lo_y: f64,
    at_risk_hi_y: f64,
    censoring: CensoringRecord,
) -> Option<(f64, f64, f64)> {
    if !eta.is_finite() || eta > 30.0 || eta < -40.0 {
        return None;
    }
    let lam = det::exp(eta);
    match censoring {
        CensoringRecord::Uncensored => {
            let lt = lam * at_risk_hi_y;
            Some((-lt, -lt, -lt))
        }
        CensoringRecord::TimedRemoval { removal_y } => {
            let t = removal_y.as_f64();
            if !t.is_finite() || t < 0.0 {
                return None;
            }
            let lt = lam * t;
            Some((-lt, -lt, -lt))
        }
        CensoringRecord::UntimedRemoval => {
            let t_mid = at_risk_lo_y.midpoint(at_risk_hi_y);
            let lt = lam * t_mid;
            Some((-lt, -lt, -lt))
        }
        CensoringRecord::IntervalDetected { lo_y, hi_y } => {
            let lo = lo_y.as_f64();
            let delta = interval_width(lo_y, hi_y)?;
            let a = lam * delta;
            if !a.is_finite() || a <= 0.0 {
                return None;
            }
            // Stable `ln(1 - exp(-a))`, `u = a / expm1(a)`, and `du/dη = u * (1 - a - u)`.
            let one_minus_exp_neg_a = -det::expm1(-a);
            if one_minus_exp_neg_a <= 0.0 || !one_minus_exp_neg_a.is_finite() {
                return None;
            }
            let ll = -lam * lo + det::ln(one_minus_exp_neg_a);
            let (u, du) = if a < 1e-4 {
                // Differentiate the series directly. 1 - a - u cancels
                // when u rounds to one, erasing the leading curvature.
                (1.0 - 0.5 * a + (a * a) / 12.0, a * (-0.5 + a / 6.0))
            } else {
                let u = if a > 40.0 {
                    a * det::exp(-a)
                } else {
                    a / det::expm1(a)
                };
                (u, u * (1.0 - a - u))
            };
            let g = -lam * lo + u;
            let h = -lam * lo + du;
            Some((ll, g, h))
        }
        CensoringRecord::MissingStatus => None,
    }
}

struct MortEval {
    nll: f64,
    score: [f64; 3],
    hessian: [f64; 9],
    county_scores: BTreeMap<Fips, Vec<f64>>,
    used_stems: u64,
}

fn eval_cloglog_all(design: &MortalityDesign, alpha: &[f64; 3]) -> Option<MortEval> {
    let mut nll = 0.0_f64;
    let mut score = [0.0_f64; 3];
    let mut hess = [0.0_f64; 9];
    let mut county_scores: BTreeMap<Fips, Vec<f64>> = BTreeMap::new();
    let mut used = 0u64;

    for st in &design.stems {
        if matches!(st.censoring, CensoringRecord::MissingStatus) {
            continue;
        }
        let x = [1.0, st.d0_obs_in, st.ba_ft2_ac];
        let eta = alpha[0] * x[0] + alpha[1] * x[1] + alpha[2] * x[2];
        let (ll, g, h) = eval_stem_loglik(eta, st.at_risk_lo_y, st.at_risk_hi_y, st.censoring)?;
        nll -= ll;
        used += 1;

        let c_entry = county_scores
            .entry(st.county)
            .or_insert_with(|| vec![0.0_f64; 3]);
        for r in 0..3 {
            let sr = g * x[r];
            score[r] += sr;
            c_entry[r] += sr;
            for c in 0..3 {
                hess[r * 3 + c] += h * x[r] * x[c];
            }
        }
    }

    if used == 0 || !nll.is_finite() || score.iter().chain(&hess).any(|x| !x.is_finite()) {
        return None;
    }

    Some(MortEval {
        nll,
        score,
        hessian: hess,
        county_scores,
        used_stems: used,
    })
}

// Public designs can be supplied without going through the corpus builder.
fn valid_stem(st: &MortalityStemRecord) -> bool {
    let (lo, hi, period) = (st.at_risk_lo_y, st.at_risk_hi_y, st.remper_y);
    if !period.is_finite() || period <= 0.0 || !(0.0 <= lo && lo <= hi && hi <= period) {
        return false;
    }
    if !matches!(st.censoring, CensoringRecord::MissingStatus)
        && (!st.d0_obs_in.is_finite()
            || st.d0_obs_in <= 0.0
            || !st.ba_ft2_ac.is_finite()
            || st.ba_ft2_ac < 0.0)
    {
        return false;
    }
    match st.censoring {
        CensoringRecord::Uncensored => lo == period && hi == period,
        CensoringRecord::TimedRemoval { removal_y } => {
            lo > 0.0 && lo == hi && lo == removal_y.as_f64()
        }
        CensoringRecord::UntimedRemoval | CensoringRecord::MissingStatus => {
            lo == 0.0 && hi == period
        }
        CensoringRecord::IntervalDetected { lo_y, hi_y } => {
            lo == lo_y.as_f64() && hi == hi_y.as_f64() && interval_width(lo_y, hi_y).is_some()
        }
    }
}

/// Fit cloglog mortality MLE with `ln(exposure)` offset on `design` (`BD-167`, §14.1,
/// `B3D-WP-05a-46`, `-56`).
///
/// Refuses `FFOREST-REF-218` if `estimand` is not `MortalityEstimand::IndependentCensoring`
/// (with nonempty assumption) or if `design` has no usable stems.
#[allow(clippy::result_large_err)]
pub fn fit_cloglog(
    design: &MortalityDesign,
    estimand: &MortalityEstimand,
    ctl: &KernelCtl<'_>,
) -> Result<MortalityFit, KernelStop> {
    let _checked = ProductionMortalityEstimand::from_estimand(estimand)?;
    if design.stems.is_empty() {
        return Err(KernelStop::Refused(ref_218(
            "growth.fit.mortality.empty_design",
        )));
    }

    let mut meter = ctl.meter();
    meter.step_solver_iters(1)?;
    // Initialize α_0 from overall empirical annual hazard rate, α_1 = 0, α_2 = 0.
    let mut deaths = 0.0_f64;
    let mut total_exp = 0.0_f64;
    let mut missing_status_count = design.missing_status_count;
    for st in &design.stems {
        if !valid_stem(st) {
            return Err(ref_218("growth.fit.mortality.invalid_stem").into());
        }
        match st.censoring {
            CensoringRecord::IntervalDetected { lo_y, hi_y } => {
                deaths += 1.0;
                total_exp += 0.5 * (lo_y.as_f64() + hi_y.as_f64()).max(0.5);
            }
            CensoringRecord::Uncensored => {
                total_exp += st.at_risk_hi_y;
            }
            CensoringRecord::TimedRemoval { removal_y } => {
                total_exp += removal_y.as_f64();
            }
            CensoringRecord::UntimedRemoval => {
                total_exp += st.at_risk_lo_y.midpoint(st.at_risk_hi_y);
            }
            CensoringRecord::MissingStatus => {
                missing_status_count = missing_status_count
                    .checked_add(1)
                    .ok_or_else(|| ref_218("growth.fit.mortality.missing_count_overflow"))?;
            }
        }
    }
    if !total_exp.is_finite() {
        return Err(ref_218("growth.fit.mortality.exposure_overflow").into());
    }
    let init_rate = ((deaths + 0.5) / (total_exp + 1.0)).clamp(1e-5, 0.5);
    let mut alpha = [det::ln(init_rate), 0.0, 0.0];

    let max_iters = ctl.budget.solver_iters.min(MAX_NEWTON_ITERS as u64) as usize;
    let mut nll_path = Vec::with_capacity(max_iters.min(32));
    let mut iterations = 0usize;
    // Keep the evaluation and coefficients together, even on the last
    // permitted step. The final convergence check makes no proposal.
    let mut ev = eval_cloglog_all(design, &alpha).ok_or_else(|| {
        KernelStop::Refused(ref_218("growth.fit.mortality.likelihood_undefined"))
    })?;
    if ev.county_scores.len() != design.counties as usize {
        return Err(ref_218("growth.fit.mortality.inconsistent_counties").into());
    }
    let converged = loop {
        let at_limit = iterations == max_iters;
        if !at_limit {
            if iterations != 0 {
                meter.step_solver_iters(1)?;
            }
            iterations += 1;
        }
        nll_path.push(ev.nll);
        let max_score = ev
            .score
            .iter()
            .map(|v| v.abs())
            .fold(0.0_f64, f64::max);

        let mut neg_h = [0.0_f64; 9];
        for i in 0..9 {
            neg_h[i] = -ev.hessian[i];
        }

        let converged =
            max_score <= SCORE_CONVERGENCE_TOL && bread_from_neg_hessian(3, &neg_h).is_ok();
        if converged || at_limit {
            break converged;
        }
        if max_score <= SCORE_CONVERGENCE_TOL {
            continue;
        }

        let mut delta = solve_linear(3, &neg_h, &ev.score).filter(|d| {
            let dot: f64 = d.iter().zip(&ev.score).map(|(a, b)| a * b).sum();
            dot > 0.0
        });
        if delta.is_none() {
            let mut lambda = 1e-6_f64;
            for _ in 0..14 {
                let mut damped = neg_h;
                for d in 0..3 {
                    damped[d * 3 + d] += lambda * (1.0 + damped[d * 3 + d].abs());
                }
                if let Some(cand) = solve_linear(3, &damped, &ev.score) {
                    let dot: f64 = cand.iter().zip(&ev.score).map(|(a, b)| a * b).sum();
                    if dot > 0.0 {
                        delta = Some(cand);
                        break;
                    }
                }
                lambda *= 10.0;
            }
        }
        let Some(mut step_dir) = delta else {
            continue;
        };
        let max_step = step_dir
            .iter()
            .map(|v| v.abs())
            .fold(0.0_f64, f64::max);
        if max_step > 3.0 {
            let s = 3.0 / max_step;
            for v in &mut step_dir {
                *v *= s;
            }
        }

        let nll_ulp_tol = 1e-11 * (1.0 + ev.nll.abs());
        let mut step = 1.0_f64;
        for ls_idx in 0..16 {
            let trial = [
                alpha[0] + step * step_dir[0],
                alpha[1] + step * step_dir[1],
                alpha[2] + step * step_dir[2],
            ];
            if let Some(t_ev) = eval_cloglog_all(design, &trial) {
                let t_max_score = t_ev
                    .score
                    .iter()
                    .map(|v| v.abs())
                    .fold(0.0_f64, f64::max);
                let accept = t_ev.nll < ev.nll
                    || (ls_idx == 0
                        && t_ev.nll <= ev.nll + nll_ulp_tol
                        && t_max_score < max_score);
                if accept {
                    alpha = trial;
                    ev = t_ev;
                    break;
                }
            }
            step *= 0.5;
        }
    };
    let final_eval = ev;
    let max_abs_score = final_eval
        .score
        .iter()
        .map(|v| v.abs())
        .fold(0.0_f64, f64::max);
    let mut neg_h = [0.0_f64; 9];
    for i in 0..9 {
        neg_h[i] = -final_eval.hessian[i];
    }
    let cov_cr1 = if converged && final_eval.county_scores.len() >= 2 {
        bread_from_neg_hessian(3, &neg_h)
            .ok()
            .and_then(|bread| cr1(&bread, &CountyScoreMap(final_eval.county_scores)).ok())
    } else {
        None
    };

    meter.checkpoint()?;
    Ok(MortalityFit {
        alpha,
        cov_cr1,
        estimand: estimand.clone(),
        nll: final_eval.nll,
        nll_path,
        n: final_eval.used_stems,
        missing_status_count,
        counties: design.counties,
        iterations,
        max_abs_score,
        converged,
        determinism: DeterminismClass::BitwisePortable,
    })
}

#[cfg(test)]
mod tests {
    mod limits;

    use super::*;
    use fforest_core::ids::Digest32;
    use fforest_core::kernelctl::{NeverCancel, WorkBudget};
    use fforest_core::rand::PhiloxKey;
    use fforest_core::time::ForestTime;
    use fforest_core::units::Interval;

    fn test_ctl() -> KernelCtl<'static> {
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
                solver_iters: 100,
            },
            determinism: DeterminismClass::BitwisePortable,
            cancel: &NC,
        }
    }

    fn indep() -> MortalityEstimand {
        MortalityEstimand::IndependentCensoring {
            assumption: "non-informative harvest removal".to_owned(),
        }
    }

    #[test]
    fn survival_remper_7_1_kat() {
        // Annual p = 0.10 and exposure 7.1 => S = 0.9^7.1 = 0.473284 ± 1e-6.
        let s = survival_for_exposure(&AnnualSurvivalSpec {
            annual_mort_prob: 0.10,
            exposure_y: 7.1,
        })
        .unwrap();
        assert!((s - 0.473284).abs() < 1e-6, "s={s}");
    }

    #[test]
    fn untimed_removal_contribution() {
        // UntimedRemoval over at_risk_y [0, 5] contributes S(2.5); at annual p = 0.10 => 0.768433.
        let eta = det::ln(-det::ln(0.9));
        let contrib = stem_likelihood_contribution(&StemContributionSpec {
            linear_pred: eta,
            at_risk_lo_y: 0.0,
            at_risk_hi_y: 5.0,
            censoring: CensoringRecord::UntimedRemoval,
        })
        .unwrap()
        .unwrap();
        assert!((contrib - 0.768433).abs() < 1e-6, "contrib={contrib}");
    }

    #[test]
    fn censoring_contributions_by_variant() {
        let eta = det::ln(-det::ln(0.9)); // S(t) = 0.9^t
        let s = |t: f64| 0.9_f64.powf(t);

        let id = stem_likelihood_contribution(&StemContributionSpec {
            linear_pred: eta,
            at_risk_lo_y: 0.0,
            at_risk_hi_y: 5.0,
            censoring: CensoringRecord::IntervalDetected {
                lo_y: Ratio::new(2, 1).unwrap(),
                hi_y: Ratio::new(3, 1).unwrap(),
            },
        })
        .unwrap()
        .unwrap();
        assert!((id - (s(2.0) - s(3.0))).abs() < 1e-12);

        let tr = stem_likelihood_contribution(&StemContributionSpec {
            linear_pred: eta,
            at_risk_lo_y: 1.0,
            at_risk_hi_y: 1.0,
            censoring: CensoringRecord::TimedRemoval {
                removal_y: Ratio::new(1, 1).unwrap(),
            },
        })
        .unwrap()
        .unwrap();
        assert!((tr - s(1.0)).abs() < 1e-12);

        let unc = stem_likelihood_contribution(&StemContributionSpec {
            linear_pred: eta,
            at_risk_lo_y: 5.0,
            at_risk_hi_y: 5.0,
            censoring: CensoringRecord::Uncensored,
        })
        .unwrap()
        .unwrap();
        assert!((unc - s(5.0)).abs() < 1e-12);

        let miss = stem_likelihood_contribution(&StemContributionSpec {
            linear_pred: eta,
            at_risk_lo_y: 0.0,
            at_risk_hi_y: 5.0,
            censoring: CensoringRecord::MissingStatus,
        })
        .unwrap();
        assert!(miss.is_none());
    }

    #[test]
    fn exposure_1y_vs_5y_timed() {
        let eta = det::ln(-det::ln(0.9));
        let c1 = stem_likelihood_contribution(&StemContributionSpec {
            linear_pred: eta,
            at_risk_lo_y: 1.0,
            at_risk_hi_y: 1.0,
            censoring: CensoringRecord::TimedRemoval {
                removal_y: Ratio::new(1, 1).unwrap(),
            },
        })
        .unwrap()
        .unwrap();
        let c5 = stem_likelihood_contribution(&StemContributionSpec {
            linear_pred: eta,
            at_risk_lo_y: 5.0,
            at_risk_hi_y: 5.0,
            censoring: CensoringRecord::Uncensored,
        })
        .unwrap()
        .unwrap();
        assert!((c1 - c5).abs() > 0.25, "c1={c1} c5={c5}");

        // Swapping which stems have 1y TimedRemoval vs 5y Uncensored changes β̂.
        let build_panel = |swap: bool| {
            let mut stems = Vec::new();
            for i in 0..80usize {
                let county = Fips::new(if i % 2 == 0 { "48001" } else { "48003" }).unwrap();
                let large = i < 40;
                let d0 = if large { 14.0 } else { 6.0 };
                let ba = 60.0 + ((i * 7) % 80) as f64;
                let is_dead = i % 5 == 0;
                let (lo, hi, censoring) = if is_dead {
                    (
                        0.0,
                        5.0,
                        CensoringRecord::IntervalDetected {
                            lo_y: Ratio::new(0, 1).unwrap(),
                            hi_y: Ratio::new(5, 1).unwrap(),
                        },
                    )
                } else {
                    let timed_1y = if swap { !large } else { large };
                    if timed_1y {
                        (
                            1.0,
                            1.0,
                            CensoringRecord::TimedRemoval {
                                removal_y: Ratio::new(1, 1).unwrap(),
                            },
                        )
                    } else {
                        (5.0, 5.0, CensoringRecord::Uncensored)
                    }
                };
                stems.push(MortalityStemRecord {
                    county,
                    pair_id: Digest32::derive("exp/swap", &[i as u8]),
                    d0_obs_in: d0,
                    ba_ft2_ac: ba,
                    remper_y: 5.0,
                    at_risk_lo_y: lo,
                    at_risk_hi_y: hi,
                    censoring,
                });
            }
            // Add 2 MissingStatus stems to verify counting & exclusion.
            stems.push(MortalityStemRecord {
                county: Fips::new("48001").unwrap(),
                pair_id: Digest32::derive("exp/miss", b"1"),
                d0_obs_in: 10.0,
                ba_ft2_ac: 90.0,
                remper_y: 5.0,
                at_risk_lo_y: 0.0,
                at_risk_hi_y: 5.0,
                censoring: CensoringRecord::MissingStatus,
            });
            MortalityDesign {
                stems,
                pairs: 81,
                counties: 2,
                missing_status_count: 0,
                volume_edition: "NSVB-2023".to_owned(),
            }
        };

        let ctl = test_ctl();
        let f_a = fit_cloglog(&build_panel(false), &indep(), &ctl).unwrap();
        let f_b = fit_cloglog(&build_panel(true), &indep(), &ctl).unwrap();
        assert!(f_a.converged && f_b.converged);
        assert_eq!(f_a.missing_status_count, 1);
        assert_eq!(f_a.n, 80);
        assert!(
            (f_a.alpha[1] - f_b.alpha[1]).abs() > 0.05,
            "swapping 1y/5y exposures must shift α_1: a={:?} b={:?}",
            f_a.alpha,
            f_b.alpha
        );
    }

    fn estimand_panel() -> MortalityDesign {
        let mut stems = Vec::new();
        for i in 0..30usize {
            stems.push(MortalityStemRecord {
                county: Fips::new(if i < 15 { "48001" } else { "48003" }).unwrap(),
                pair_id: Digest32::derive("est", &[i as u8]),
                d0_obs_in: 7.0 + (i % 8) as f64,
                ba_ft2_ac: 60.0 + (i % 5) as f64 * 15.0,
                remper_y: 5.0,
                at_risk_lo_y: if i % 6 == 0 { 0.0 } else { 5.0 },
                at_risk_hi_y: 5.0,
                censoring: if i % 6 == 0 {
                    CensoringRecord::IntervalDetected {
                        lo_y: Ratio::new(0, 1).unwrap(),
                        hi_y: Ratio::new(5, 1).unwrap(),
                    }
                } else {
                    CensoringRecord::Uncensored
                },
            });
        }
        MortalityDesign {
            stems,
            pairs: 30,
            counties: 2,
            missing_status_count: 0,
            volume_edition: "NSVB-2023".to_owned(),
        }
    }

    #[test]
    fn terminal_fit_at_iteration_limit_cloglog() {
        let design = estimand_panel();
        let mut ctl = test_ctl();
        let mut prefix = Vec::new();
        for cap in 1..=6 {
            ctl.budget.solver_iters = cap;
            let result = fit_cloglog(&design, &indep(), &ctl).unwrap();
            let check = eval_cloglog_all(&design, &result.alpha).unwrap();
            assert_eq!(result.nll, check.nll, "budget {cap}");
            assert_eq!(
                result.max_abs_score,
                check.score.iter().map(|s| s.abs()).fold(0.0, f64::max)
            );
            assert_eq!(result.nll_path.last(), Some(&result.nll));
            assert!(result.nll_path.starts_with(&prefix));
            assert!(result.iterations <= cap as usize);
            if !result.converged {
                assert_eq!(result.iterations, cap as usize);
                assert!(result.cov_cr1.is_none());
            }
            prefix = result.nll_path;
        }
        ctl.budget.solver_iters = 0;
        assert!(matches!(
            fit_cloglog(&design, &indep(), &ctl),
            Err(KernelStop::BudgetExhausted { at_step: 0 })
        ));
        struct AlreadyCancelled;
        impl fforest_core::kernelctl::CancelProbe for AlreadyCancelled {
            fn requested(&self) -> bool {
                true
            }
        }
        ctl.cancel = &AlreadyCancelled;
        assert!(matches!(
            fit_cloglog(&design, &indep(), &ctl),
            Err(KernelStop::Cancelled { at_step: 0 })
        ));
    }

    #[test]
    fn mortality_estimand_declared() {
        let design = estimand_panel();
        let ctl = test_ctl();

        // Production admits IndependentCensoring and records it on MortalityFit.
        let est = indep();
        let fit = fit_cloglog(&design, &est, &ctl).unwrap();
        assert_eq!(fit.estimand, est);
        assert!(fit.converged);

        // CompetingRiskHarvest and SensitivityBand are refused 218 in production.
        let err1 = fit_cloglog(&design, &MortalityEstimand::CompetingRiskHarvest, &ctl)
            .unwrap_err();
        assert!(matches!(err1, KernelStop::Refused(r) if r.code() == REF_218));
        let err2 = fit_cloglog(
            &design,
            &MortalityEstimand::SensitivityBand {
                corr_range: Interval::new(-0.3, 0.3).unwrap(),
            },
            &ctl,
        )
        .unwrap_err();
        assert!(matches!(err2, KernelStop::Refused(r) if r.code() == REF_218));
    }

    #[test]
    fn cloglog_offset_recovers_main_dgp() {
        use crate::fit::recovery::{CHI2_3_CRIT, cached_main_reps_0_to_9};

        let reports = cached_main_reps_0_to_9();
        assert_eq!(reports.len(), 10);
        let mut recovered_count = 0usize;
        for r in reports {
            let mf = r.mortality_fit.as_ref().expect("mortality fit");
            assert!(mf.converged, "mortality rep {} did not converge", r.replicate);
            assert!(r.w_m.is_finite());
            if r.w_m <= CHI2_3_CRIT {
                recovered_count += 1;
            }
        }
        assert!(
            recovered_count >= 9,
            "expected >= 9/10 reps with W_m <= {CHI2_3_CRIT}, got {recovered_count}"
        );
    }
}
