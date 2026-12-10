//! Pure K1 proper scoring rules for growth skill evaluation (`BD-172`, `B3D-WP-05b-03`, App. D.7).
//!
//! Computes closed-form CRPS and MAE for Normal and Normal-mixture predictive laws using only
//! pinned deterministic math (`fforest_core::lift::det::{erf, exp, sqrt}`), with zero K4
//! `fforest-verify` import (`§31.5`, `FFOREST-REF-524`) and zero bare-float `pub fn` parameters.
//!
//! - Normal CRPS: `σ · [z(2Φ(z) − 1) + 2φ(z) − 1/√π]`, `z = (y − μ)/σ` (Dirac limit `|μ − y|` at `σ = 0`).
//! - Normal-mixture CRPS: `Σᵢ wᵢ A(y − μᵢ, σᵢ²) − ½ Σᵢ Σⱼ wᵢ wⱼ A(μᵢ − μⱼ, σᵢ² + σⱼ²)` with
//!   `A(m, s²) = 2s φ(m/s) + m(2Φ(m/s) − 1)` (at `s² = 0`, `A(m, 0) = |m|`, reproducing App. D.7's
//!   discrete ensemble formula `E|X − y| − ½ E|X − X′|`).
//! - MAE: `|E[X] − y|` with the predictive mean as point forecast.

use super::contrast::{canon_f64, ref_218};
use super::measurements::exact_qty_to_f64;
use fforest_core::lift::det;
use fforest_core::refusal::Refusal;
use fforest_core::units::{ExactQty, QtyValue, Ratio};

/// Precomputed `1 / sqrt(2 * PI)` for standard Normal PDF `φ(z)`.
const INV_SQRT_2PI: f64 = 0.398_942_280_401_432_7;
/// Exact `1 / sqrt(PI) = (2 / sqrt(PI)) / 2` for closed-form Normal CRPS.
const INV_SQRT_PI: f64 = 0.5 * std::f64::consts::FRAC_2_SQRT_PI;
/// Precomputed `1 / sqrt(2)` for standard Normal CDF `Φ(z) = 0.5 * (1 + erf(z / sqrt(2)))`.
const INV_SQRT_2: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// Tolerance for verifying mixture weights sum to 1.
const WEIGHT_SUM_TOL: f64 = 1e-9;

/// Finite scalar forecast or observation value (typed wrapper avoiding bare-float `pub fn` params).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScalarValue(f64);

impl ScalarValue {
    #[allow(clippy::result_large_err)]
    pub(crate) fn from_f64_checked(value: f64) -> Result<Self, Refusal> {
        if !value.is_finite() {
            return Err(ref_218("growth.score.nonfinite_scalar"));
        }
        Ok(Self(canon_f64(value)))
    }

    #[allow(clippy::result_large_err)]
    pub fn from_exact(qty: ExactQty) -> Result<Self, Refusal> {
        Self::from_f64_checked(exact_qty_to_f64(qty, "score_scalar")?)
    }

    #[allow(clippy::result_large_err)]
    pub fn from_ratio(ratio: Ratio) -> Result<Self, Refusal> {
        Self::from_f64_checked(ratio.as_f64())
    }

    #[allow(clippy::result_large_err)]
    pub fn from_qty_value(qty: &QtyValue) -> Result<Self, Refusal> {
        Self::from_f64_checked(qty.v)
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

/// Finite non-negative predictive standard deviation (`0.0` represents a Dirac point mass).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NonNegativeScale(f64);

impl NonNegativeScale {
    /// Exact zero standard deviation (`σ = 0`, Dirac point mass).
    pub const ZERO: Self = Self(0.0);

    #[allow(clippy::result_large_err)]
    pub(crate) fn from_f64_checked(value: f64) -> Result<Self, Refusal> {
        if !value.is_finite() || value < 0.0 {
            return Err(ref_218("growth.score.negative_or_nonfinite_scale"));
        }
        Ok(Self(canon_f64(value)))
    }

    #[allow(clippy::result_large_err)]
    pub fn from_exact(qty: ExactQty) -> Result<Self, Refusal> {
        Self::from_f64_checked(exact_qty_to_f64(qty, "score_scale")?)
    }

    #[allow(clippy::result_large_err)]
    pub fn from_ratio(ratio: Ratio) -> Result<Self, Refusal> {
        Self::from_f64_checked(ratio.as_f64())
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

/// Finite non-negative mixture component weight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NonNegativeWeight(f64);

impl NonNegativeWeight {
    #[allow(clippy::result_large_err)]
    pub(crate) fn from_f64_checked(value: f64) -> Result<Self, Refusal> {
        if !value.is_finite() || value < 0.0 {
            return Err(ref_218("growth.score.negative_or_nonfinite_weight"));
        }
        Ok(Self(canon_f64(value)))
    }

    #[allow(clippy::result_large_err)]
    pub fn from_exact(qty: ExactQty) -> Result<Self, Refusal> {
        Self::from_f64_checked(exact_qty_to_f64(qty, "score_weight")?)
    }

    #[allow(clippy::result_large_err)]
    pub fn from_ratio(ratio: Ratio) -> Result<Self, Refusal> {
        Self::from_f64_checked(ratio.as_f64())
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

/// One Normal predictive distribution `N(mean, sd^2)` (`sd = 0` is a Dirac point mass at `mean`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NormalLaw {
    pub mean: ScalarValue,
    pub sd: NonNegativeScale,
}

impl NormalLaw {
    pub const fn new(mean: ScalarValue, sd: NonNegativeScale) -> Self {
        Self { mean, sd }
    }

    /// Dirac point mass at `mean` (`σ = 0`).
    pub const fn dirac(mean: ScalarValue) -> Self {
        Self {
            mean,
            sd: NonNegativeScale::ZERO,
        }
    }
}

/// One weighted Normal component `(weight, N(mean, sd^2))` of a [`NormalMixture`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeightedNormal {
    pub weight: NonNegativeWeight,
    pub law: NormalLaw,
}

impl WeightedNormal {
    pub const fn new(weight: NonNegativeWeight, law: NormalLaw) -> Self {
        Self { weight, law }
    }
}

/// Validated finite Normal mixture `Σ_i w_i N(μ_i, σ_i^2)` (`Σ_i w_i = 1`).
#[derive(Clone, Debug, PartialEq)]
pub struct NormalMixture {
    components: Vec<WeightedNormal>,
}

impl NormalMixture {
    /// Construct a validated Normal mixture requiring non-empty components and `Σ w_i ≈ 1`.
    #[allow(clippy::result_large_err)]
    pub fn new(components: Vec<WeightedNormal>) -> Result<Self, Refusal> {
        if components.is_empty() {
            return Err(ref_218("growth.score.empty_mixture"));
        }
        let mut sum = 0.0;
        for c in &components {
            sum += c.weight.get();
        }
        if !sum.is_finite() || (sum - 1.0).abs() > WEIGHT_SUM_TOL {
            return Err(ref_218("growth.score.mixture_weights_not_normalized"));
        }
        Ok(Self { components })
    }

    pub fn components(&self) -> &[WeightedNormal] {
        &self.components
    }

    /// Predictive mean `E[X] = Σ_i w_i μ_i`.
    pub fn predictive_mean(&self) -> ScalarValue {
        let mut mu = 0.0;
        for c in &self.components {
            mu += c.weight.get() * c.law.mean.get();
        }
        ScalarValue(canon_f64(mu))
    }
}

/// Standard Normal PDF `φ(z) = exp(-z^2 / 2) / sqrt(2π)` via `lift::det::exp`.
pub(crate) fn std_normal_pdf(z: f64) -> f64 {
    if z.abs() > 38.0 {
        return 0.0;
    }
    canon_f64(INV_SQRT_2PI * det::exp(-0.5 * z * z))
}

/// Standard Normal CDF `Φ(z) = 0.5 * (1 + erf(z / sqrt(2)))` via `lift::det::erf`.
pub(crate) fn std_normal_cdf(z: f64) -> f64 {
    if z > 38.0 {
        return 1.0;
    }
    if z < -38.0 {
        return 0.0;
    }
    canon_f64(0.5 * (1.0 + det::erf(z * INV_SQRT_2)))
}

/// Helper `2 Φ(z) - 1 = erf(z / sqrt(2))` avoiding cancellation near `z = 0`.
#[inline]
fn two_phi_minus_one(z: f64) -> f64 {
    if z > 38.0 {
        return 1.0;
    }
    if z < -38.0 {
        return -1.0;
    }
    det::erf(z * INV_SQRT_2)
}

/// Closed-form expected absolute value `A(m, s^2) = E|N(m, s^2)| = 2s φ(m/s) + m (2Φ(m/s) − 1)`.
///
/// At `variance == 0.0` (exact Dirac limit), returns `|m|`.
#[inline]
fn expected_abs_normal(m: f64, variance: f64) -> f64 {
    if variance <= 0.0 {
        return m.abs();
    }
    let s = det::sqrt(variance);
    let z = m / s;
    2.0 * s * std_normal_pdf(z) + m * two_phi_minus_one(z)
}

/// Closed-form Normal CRPS (`B3D-WP-05b-03`):
/// `σ · [z (2Φ(z) − 1) + 2φ(z) − 1/√π]`, `z = (y − μ)/σ` (and `|y − μ|` at `σ = 0`).
#[allow(clippy::result_large_err)]
pub fn crps_normal(law: NormalLaw, obs: ScalarValue) -> Result<f64, Refusal> {
    let mu = law.mean.get();
    let sigma = law.sd.get();
    let y = obs.get();
    let val = if sigma == 0.0 {
        (y - mu).abs()
    } else {
        let z = (y - mu) / sigma;
        let bracket = z * two_phi_minus_one(z) + 2.0 * std_normal_pdf(z) - INV_SQRT_PI;
        // Clamp tiny negative floating-point rounding near 0 (CRPS >= 0 always).
        (sigma * bracket).max(0.0)
    };
    if !val.is_finite() {
        return Err(ref_218("growth.score.nonfinite_crps"));
    }
    Ok(canon_f64(val))
}

/// Closed-form Normal-mixture CRPS (`B3D-WP-05b-03`, Grimit et al. 2006):
/// `Σᵢ wᵢ A(y − μᵢ, σᵢ²) − ½ Σᵢ Σⱼ wᵢ wⱼ A(μᵢ − μⱼ, σᵢ² + σⱼ²)`.
#[allow(clippy::result_large_err)]
pub fn crps_normal_mixture(mix: &NormalMixture, obs: ScalarValue) -> Result<f64, Refusal> {
    let y = obs.get();
    let comps = mix.components();
    let mut term1 = 0.0;
    for ci in comps {
        let wi = ci.weight.get();
        let si = ci.law.sd.get();
        term1 += wi * expected_abs_normal(y - ci.law.mean.get(), si * si);
    }
    let mut term2 = 0.0;
    for ci in comps {
        let wi = ci.weight.get();
        let mui = ci.law.mean.get();
        let vi = ci.law.sd.get() * ci.law.sd.get();
        for cj in comps {
            let wj = cj.weight.get();
            let vj = cj.law.sd.get() * cj.law.sd.get();
            term2 += wi * wj * expected_abs_normal(mui - cj.law.mean.get(), vi + vj);
        }
    }
    let val = (term1 - 0.5 * term2).max(0.0);
    if !val.is_finite() {
        return Err(ref_218("growth.score.nonfinite_mixture_crps"));
    }
    Ok(canon_f64(val))
}

/// Mean absolute error `|point − y|` (`B3D-WP-05b-03`).
pub fn mae(point: ScalarValue, obs: ScalarValue) -> f64 {
    canon_f64((point.get() - obs.get()).abs())
}

/// MAE of a [`NormalMixture`] using its predictive mean `E[X]` as the point forecast
/// (`B3D-WP-05b-03`).
pub fn mae_normal_mixture(mix: &NormalMixture, obs: ScalarValue) -> f64 {
    mae(mix.predictive_mean(), obs)
}

/// Deterministic bisection quantile of a [`NormalMixture`] at rational probability `q ∈ (0, 1)`
/// (matches `planning/repro/r9_P3A_checks.py` row 11 for `BD-846` / `BD-173` reuse).
#[allow(clippy::result_large_err)]
pub fn normal_mixture_quantile(mix: &NormalMixture, q: Ratio) -> Result<f64, Refusal> {
    let q_f = q.as_f64();
    if !q_f.is_finite() || q_f <= 0.0 || q_f >= 1.0 {
        return Err(ref_218("growth.score.quantile_out_of_open_unit_interval"));
    }
    let comps = mix.components();
    let mut min_mu = f64::INFINITY;
    let mut max_mu = f64::NEG_INFINITY;
    let mut max_sd = 0.0_f64;
    for c in comps {
        let m = c.law.mean.get();
        let s = c.law.sd.get();
        if m < min_mu {
            min_mu = m;
        }
        if m > max_mu {
            max_mu = m;
        }
        if s > max_sd {
            max_sd = s;
        }
    }
    let span = (10.0 * max_sd).max(1.0);
    let mut lo = min_mu - span;
    let mut hi = max_mu + span;
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        let mut cdf = 0.0;
        for c in comps {
            let s = c.law.sd.get();
            let p = if s == 0.0 {
                if mid >= c.law.mean.get() { 1.0 } else { 0.0 }
            } else {
                std_normal_cdf((mid - c.law.mean.get()) / s)
            };
            cdf += c.weight.get() * p;
        }
        if cdf < q_f {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(canon_f64(0.5 * (lo + hi)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::canonical::{self, Value};
    use std::str::FromStr;

    const APP_D7_PARITY_JSON: &[u8] = include_bytes!("../../tests/fixtures/skill/crps_kat.json");

    fn sv(x: f64) -> ScalarValue {
        ScalarValue::from_f64_checked(x).unwrap()
    }

    fn sc(x: f64) -> NonNegativeScale {
        NonNegativeScale::from_f64_checked(x).unwrap()
    }

    fn wt(x: f64) -> NonNegativeWeight {
        NonNegativeWeight::from_f64_checked(x).unwrap()
    }

    /// Composite Simpson quadrature of `∫ (F(x) - 1{x >= y})^2 dx` over `[lo, hi]` for independent
    /// verification of closed-form Normal and Normal-mixture CRPS.
    fn crps_quadrature<F: Fn(f64) -> f64>(cdf: F, y: f64, lo: f64, hi: f64, panels: usize) -> f64 {
        let half = panels / 2;
        let simpson = |a: f64, b: f64, n: usize, above: bool| -> f64 {
            let h = (b - a) / (n as f64);
            let f = |x: f64| {
                let d = cdf(x) - if above { 1.0 } else { 0.0 };
                d * d
            };
            let mut sum = f(a) + f(b);
            for i in 1..n {
                let x = a + (i as f64) * h;
                sum += if i % 2 == 0 { 2.0 } else { 4.0 } * f(x);
            }
            sum * h / 3.0
        };
        simpson(lo, y, half, false) + simpson(y, hi, half, true)
    }

    #[test]
    fn crps_normal_closed_form_kat() {
        // Verify closed-form Normal CRPS against high-precision composite Simpson quadrature over
        // a grid of (mu, sigma, y) triples, plus exact analytical identity CRPS(N(0,1), 0) = (2/sqrt(2pi) - 1/sqrt(pi)).
        let expected_std_0 = 2.0 * INV_SQRT_2PI - INV_SQRT_PI;
        let got_std_0 = crps_normal(NormalLaw::new(sv(0.0), sc(1.0)), sv(0.0)).unwrap();
        assert!((got_std_0 - expected_std_0).abs() < 1e-14);

        for (mu, sigma, y) in [
            (0.0, 1.0, 0.0),
            (0.0, 1.0, 1.5),
            (-2.5, 0.75, -1.0),
            (10.0, 3.2, 6.4),
            (4.0, 0.25, 5.2),
        ] {
            let got = crps_normal(NormalLaw::new(sv(mu), sc(sigma)), sv(y)).unwrap();
            let lo = mu.min(y) - 12.0 * sigma;
            let hi = mu.max(y) + 12.0 * sigma;
            let quad = crps_quadrature(|x| std_normal_cdf((x - mu) / sigma), y, lo, hi, 4000);
            assert!(
                (got - quad).abs() < 1e-10,
                "mu={mu} sigma={sigma} y={y}: got={got} quad={quad}"
            );
        }
    }

    #[test]
    fn crps_mixture_closed_form_kat() {
        // One-component mixture must match crps_normal.
        let single = NormalMixture::new(vec![WeightedNormal::new(
            wt(1.0),
            NormalLaw::new(sv(1.25), sc(2.5)),
        )])
        .unwrap();
        let single_mix = crps_normal_mixture(&single, sv(-0.75)).unwrap();
        let single_norm = crps_normal(NormalLaw::new(sv(1.25), sc(2.5)), sv(-0.75)).unwrap();
        assert!((single_mix - single_norm).abs() < 1e-14);

        // Two- and three-component Normal mixtures verified against independent quadrature.
        let mixtures = vec![
            (vec![(0.880_797_077_977_882_3, 0.0, 1.0), (0.119_202_922_022_117_69, 2.0, 1.0)], 0.7),
            (vec![(0.25, -3.0, 0.8), (0.50, 1.0, 1.6), (0.25, 4.5, 0.9)], 2.2),
            (vec![(0.4, 5.0, 2.0), (0.6, 5.0, 0.5)], 3.1),
        ];
        for (spec, y) in mixtures {
            let comps: Vec<WeightedNormal> = spec
                .iter()
                .map(|&(w, m, s)| WeightedNormal::new(wt(w), NormalLaw::new(sv(m), sc(s))))
                .collect();
            let mix = NormalMixture::new(comps).unwrap();
            let got = crps_normal_mixture(&mix, sv(y)).unwrap();
            let quad = crps_quadrature(
                |x| {
                    spec.iter()
                        .map(|&(w, m, s)| w * std_normal_cdf((x - m) / s))
                        .sum()
                },
                y,
                -25.0,
                30.0,
                6000,
            );
            assert!(
                (got - quad).abs() < 1e-9,
                "y={y}: got={got} quad={quad}"
            );
        }

        // Also verify row 11 of planning/repro/r9_P3A_checks.py (Normal mixture 80% interval KAT).
        let w1 = 1.0 / (1.0 + det::exp(-2.0));
        let row11_mix = NormalMixture::new(vec![
            WeightedNormal::new(wt(w1), NormalLaw::new(sv(0.0), sc(1.0))),
            WeightedNormal::new(wt(1.0 - w1), NormalLaw::new(sv(2.0), sc(1.0))),
        ])
        .unwrap();
        let q10 = normal_mixture_quantile(&row11_mix, Ratio::new(1, 10).unwrap()).unwrap();
        let q90 = normal_mixture_quantile(&row11_mix, Ratio::new(9, 10).unwrap()).unwrap();
        assert!((q10 - (-1.2084)).abs() < 5e-5, "q10={q10}");
        assert!((q90 - 1.8060).abs() < 5e-5, "q90={q90}");
    }

    #[test]
    fn crps_app_d7_parity_bytes() {
        // Exact byte-copied App. D.7 KAT fixture shared with K4 fforest-verify::scores (no Cargo
        // edge to K4): every discrete/Dirac case matches its exact rational CRPS, and the sigma -> 0
        // limit of Normal CRPS converges to |at - y|.
        let raw = APP_D7_PARITY_JSON
            .strip_suffix(b"\n")
            .unwrap_or(APP_D7_PARITY_JSON);
        let doc = canonical::decode(raw).expect("valid parity fixture P-8 JSON");
        let cases = doc
            .get("cases")
            .and_then(Value::as_array)
            .expect("cases array");
        assert_eq!(cases.len(), 5);
        for case in cases {
            let name = case.get("name").and_then(Value::as_str).unwrap();
            let y_r = Ratio::from_str(case.get("y").and_then(Value::as_str).unwrap()).unwrap();
            let expected_r =
                Ratio::from_str(case.get("crps").and_then(Value::as_str).unwrap()).unwrap();
            let atoms = case.get("atoms").and_then(Value::as_array).unwrap();
            let comps: Vec<WeightedNormal> = atoms
                .iter()
                .map(|pair| {
                    let p = pair.as_array().unwrap();
                    let loc = Ratio::from_str(p[0].as_str().unwrap()).unwrap();
                    let w = Ratio::from_str(p[1].as_str().unwrap()).unwrap();
                    WeightedNormal::new(
                        NonNegativeWeight::from_ratio(w).unwrap(),
                        NormalLaw::dirac(ScalarValue::from_ratio(loc).unwrap()),
                    )
                })
                .collect();
            let mix = NormalMixture::new(comps).unwrap();
            let got = crps_normal_mixture(&mix, ScalarValue::from_ratio(y_r).unwrap()).unwrap();
            assert!(
                (got - expected_r.as_f64()).abs() < 1e-13,
                "parity case {name}: got={got} expected={}",
                expected_r.as_f64()
            );
        }

        // Point mass limit: sigma = 0 gives exact |at - y|, and sigma = 1e-10 converges to |at - y|.
        let exact_dirac = crps_normal(NormalLaw::dirac(sv(12.0)), sv(9.0)).unwrap();
        assert_eq!(exact_dirac, 3.0);
        let limit_dirac = crps_normal(NormalLaw::new(sv(12.0), sc(1e-10)), sv(9.0)).unwrap();
        assert!((limit_dirac - 3.0).abs() < 1e-9);
    }

    #[test]
    fn mae_uses_predictive_mean() {
        // Predictive mean of 0.25 * N(-2, 0.5^2) + 0.75 * N(6, 3.0^2) is 0.25*(-2) + 0.75*6 = 4.0.
        // Note the mixture median != 4.0, verifying MAE uses E[X] = 4.0, not the median.
        let mix = NormalMixture::new(vec![
            WeightedNormal::new(wt(0.25), NormalLaw::new(sv(-2.0), sc(0.5))),
            WeightedNormal::new(wt(0.75), NormalLaw::new(sv(6.0), sc(3.0))),
        ])
        .unwrap();
        assert!((mix.predictive_mean().get() - 4.0).abs() < 1e-14);
        assert!((mae_normal_mixture(&mix, sv(1.5)) - 2.5).abs() < 1e-14);
        assert!((mae(sv(4.0), sv(1.5)) - 2.5).abs() < 1e-14);
    }
}
