//! §10.5 lane power arithmetic, §10.9 capped-bet sensitivities, F-pivot archive ρ bound,
//! and G-FCST-3 (`FFOREST-REF-226`) raw-`n` lane admission (`BD-283`, `B3D-WP-08-03`,
//! `B3D-WP-08-46`, `B3D-WP-08-66`, `B3D-WP-08-80`).
//!
//! Pure K4 kernel: `std`, `fforest_core`, and `crate::forecast::study` only. Zero clocks, zero
//! filesystem/network/environment I/O, zero `fforest-ledger` imports (`INV-CX-1`), and zero
//! bare `f64` parameters in `pub fn` (`INV-UNIT-1`, `xtask check-claims`).
//!
//! Every normal CDF/quantile, incomplete beta quantile, log-gamma, and Box-Muller draw is built
//! exclusively on L-02 `fforest_core::lift::det` and L-03 `fforest_core::rand::PhiloxKey`.

use crate::forecast::live_report::projected_date_string;
use crate::forecast::study::{StudyRecord, UpdateDesign};
use fforest_core::lift::det;
use fforest_core::rand::{PhiloxKey, draw};
use fforest_core::refusal::{REF_110, REF_218, REF_226, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::Ratio;

const SQRT_2: f64 = core::f64::consts::SQRT_2;
const SQRT_2PI: f64 = 2.506_628_274_631_000_7;
const TWO_PI: f64 = core::f64::consts::TAU;
const INV_2_53: f64 = 1.0 / 9_007_199_254_740_992.0;

/// Standardized score-difference effect size `delta = E[d] / SD[d]` per independent resolution.
/// No real-world value of `delta` is claimed; callers supply explicit planning values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectSize(pub f64);

/// One-sided significance level `alpha` in `(0, 1)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SigLevel(pub f64);

/// Target statistical power `1 - beta` in `(0, 1)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TargetPower(pub f64);

/// Intra-cluster correlation `rho` in `[0, 1)` for Kish planning arithmetic and quarter intercepts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntraClusterRho(pub f64);

/// Observed balanced-archive between/within mean-square F-ratio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FStat(pub f64);

/// Lower-tail quantile `F_{0.05}(df1, df2)` of the F-distribution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FQuantile(pub f64);

/// Poisson catastrophe rate ratio `lambda_1 / lambda_0 > 1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RateRatio(pub f64);

/// Loss span expressed in standard deviations of score differences (`s / SD[d]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpanSd(pub f64);

/// E-value crossing threshold (e.g. `40.0 = 1 / 0.025` for `alpha_1 = 0.025`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThresholdE(pub f64);

/// Kish effective sample size — explicitly diagnostic only (`ADR-FCST-05`, never admits a lane).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiagnosticNEff {
    pub value: f64,
    pub diagnostic_only: bool,
}

/// Balanced historical archive summary used by `required_n` (`GATE-FCST-03`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArchiveStats {
    pub f_observed: f64,
    pub quarters: u32,
    pub per_quarter: u32,
    /// Optional explicit lower 5% F-quantile override; when `None`, computed deterministically
    /// from `F(quarters - 1, quarters * (per_quarter - 1))`.
    pub q05: Option<f64>,
    pub runs: u32,
    pub max_sales: u32,
    pub threshold: f64,
    pub key: PhiloxKey,
}

/// Configuration for the §10.9 capped-bet power simulator (`r4_p2_checks.py` `trial`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BetSim {
    pub delta: f64,
    pub rho: f64,
    pub block: u16,
    pub span_sd: f64,
    pub refuse: bool,
    pub max_sales: u32,
    pub threshold: f64,
    pub runs: u32,
    pub key: PhiloxKey,
}

/// Inputs to G-FCST-3 lane admission (`BD-283`, `B3D-WP-08-46`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PowerAdmission {
    /// Raw settled count (NOT `n_eff`, NOT update count; `INV-FCST-3`).
    pub raw_n: u64,
    /// Frozen design requirement from `StudyRecord.power.map(|p| p.n_req)`.
    /// `None` keeps the study descriptive (`OPEN-FCST-2` fail-closed default).
    pub n_req: Option<u32>,
    /// Diagnostic Kish `n_eff` shown in the 226 message only.
    pub n_eff: f64,
    /// Last committed resolution cut used to project the expected admission date.
    pub last_cut: ForestTime,
    /// Expected settled resolutions per year (`Ratio::ZERO` yields `"projected unknown"`).
    pub rate_per_year: Ratio,
}

/// Structured G-FCST-3 (`FFOREST-REF-226`) refusal payload matching `B3D-WP-08-46`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PowerRefusalDetail {
    pub what: String,
    pub fix_hint: String,
    pub refusal: Refusal,
}

fn r110(loc: &str) -> Refusal {
    Refusal::at(REF_110, loc).expect("owned refusal 110")
}

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

// ------------------------------------------------------------------------------------------------
// Deterministic L-02 Special Functions (Normal CDF / InvCDF, Lanczos ln_gamma, Incomplete Beta)
// ------------------------------------------------------------------------------------------------

/// Standard normal CDF built exclusively on L-02 `det::erfc` and `det::sqrt`.
pub(crate) fn normal_cdf_raw(z: f64) -> f64 {
    0.5 * det::erfc(-z / SQRT_2)
}

/// Deterministic standard normal quantile `Phi^{-1}(p)` using Acklam's rational approximation
/// plus two Newton/Halley polish steps over L-02 `det::{erfc, exp, ln, sqrt}` (`< 1e-14` error).
pub(crate) fn normal_inv_cdf_raw(p: f64) -> Result<f64, Refusal> {
    if !p.is_finite() || p <= 0.0 || p >= 1.0 {
        return Err(r110("forecast.power.normal_inv_cdf.range"));
    }
    const A: [f64; 6] = [
        -3.969_683_028_665_376e+01,
        2.209_460_984_245_205e+02,
        -2.759_285_104_469_687e+02,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e+01,
        2.506_628_277_459_239e+00,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e+01,
        1.615_858_368_580_409e+02,
        -1.556_989_798_598_866e+02,
        6.680_131_188_771_972e+01,
        -1.328_068_155_288_572e+01,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-03,
        -3.223_964_580_411_365e-01,
        -2.400_758_277_161_838e+00,
        -2.549_732_539_343_734e+00,
        4.374_664_141_464_968e+00,
        2.938_163_982_698_783e+00,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-03,
        3.224_671_290_700_398e-01,
        2.445_134_137_142_996e+00,
        3.754_408_661_907_416e+00,
    ];
    const P_LOW: f64 = 0.024_25;
    const P_HIGH: f64 = 1.0 - P_LOW;

    let mut x = if p < P_LOW {
        let q = det::sqrt(-2.0 * det::ln(p));
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = det::sqrt(-2.0 * det::ln(1.0 - p));
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };

    // Two Halley refinement steps using exact L-02 det::erfc and det::exp.
    for _ in 0..2 {
        let err = normal_cdf_raw(x) - p;
        let pdf = det::exp(-0.5 * x * x) / SQRT_2PI;
        if pdf <= 0.0 || !pdf.is_finite() {
            break;
        }
        let u = err / pdf;
        x -= u / (1.0 + 0.5 * x * u);
    }
    Ok(x)
}

/// Deterministic Lanczos `ln(Gamma(z))` for `z > 0` using only L-02 `det::ln`.
pub(crate) fn ln_gamma(z: f64) -> f64 {
    // Godfrey / Spouge / Lanczos g=7, n=9 coefficients (accurate to ~1e-15).
    const COEFFS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    let z = z - 1.0;
    let mut x = COEFFS[0];
    for (idx, &c) in COEFFS.iter().enumerate().skip(1) {
        x += c / (z + idx as f64);
    }
    let t = z + 7.5;
    0.5 * det::ln(TWO_PI) + (z + 0.5) * det::ln(t) - t + det::ln(x)
}

/// Regularized incomplete beta function `I_x(a, b)` via modified Lentz continued fraction
/// using only L-02 `det::{ln, exp}`.
fn reg_incomplete_beta(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let ln_bt = ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * det::ln(x) + b * det::ln(1.0 - x);
    let bt = det::exp(ln_bt);
    if x < (a + 1.0) / (a + b + 2.0) {
        bt * betacf(a, b, x) / a
    } else {
        1.0 - bt * betacf(b, a, 1.0 - x) / b
    }
}

fn betacf(a: f64, b: f64, x: f64) -> f64 {
    const MAX_ITER: usize = 300;
    const EPS: f64 = 3.0e-15;
    const FPMIN: f64 = 1.0e-300;
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0_f64;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=MAX_ITER {
        let mf = m as f64;
        let m2 = 2.0 * mf;
        let aa = mf * (b - mf) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + mf) * (qab + mf) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < EPS {
            break;
        }
    }
    h
}

/// Deterministic lower-tail F-distribution quantile `F_{alpha}(df1, df2)` built solely on L-02 `det`.
pub fn f_quantile_lower(df1: u32, df2: u32, alpha: SigLevel) -> Result<FQuantile, Refusal> {
    if df1 == 0 || df2 == 0 || !alpha.0.is_finite() || alpha.0 <= 0.0 || alpha.0 >= 1.0 {
        return Err(r110("forecast.power.f_quantile_lower.args"));
    }
    let a = 0.5 * f64::from(df1);
    let b = 0.5 * f64::from(df2);
    let mut lo = 0.0_f64;
    let mut hi = 1.0_f64;
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if reg_incomplete_beta(mid, a, b) < alpha.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let z = 0.5 * (lo + hi);
    if z >= 1.0 {
        return Err(r218("forecast.power.f_quantile_lower.overflow"));
    }
    let f = (f64::from(df2) / f64::from(df1)) * (z / (1.0 - z));
    Ok(FQuantile(f))
}

/// Exact log-scale binomial tail `P(X >= k | X ~ Bin(n, p))` using L-02 `det::{ln, exp}`.
fn binom_tail_ge(n: u32, k: u32, p: f64) -> f64 {
    if k == 0 {
        return 1.0;
    }
    if k > n {
        return 0.0;
    }
    if p <= 0.0 {
        return 0.0;
    }
    if p >= 1.0 {
        return 1.0;
    }
    let ln_n_fact = ln_gamma(f64::from(n) + 1.0);
    let ln_p = det::ln(p);
    let ln_1mp = det::ln(1.0 - p);
    let mut sum = 0.0_f64;
    for j in k..=n {
        let ln_pmf = ln_n_fact
            - ln_gamma(f64::from(j) + 1.0)
            - ln_gamma(f64::from(n - j) + 1.0)
            + f64::from(j) * ln_p
            + f64::from(n - j) * ln_1mp;
        sum += det::exp(ln_pmf);
    }
    sum.clamp(0.0, 1.0)
}

// ------------------------------------------------------------------------------------------------
// §10.5 Lane Power Arithmetic (K4 `power`)
// ------------------------------------------------------------------------------------------------

/// Fixed-`n` independent resolutions required for a one-sided paired z-test:
/// `ceil(((z_{1 - alpha} + z_{power}) / delta)^2)`.
pub fn fixed_n_required(
    delta: EffectSize,
    alpha: SigLevel,
    power: TargetPower,
) -> Result<u64, Refusal> {
    if !delta.0.is_finite() || delta.0 <= 0.0 {
        return Err(r110("forecast.power.fixed_n.delta"));
    }
    let z = normal_inv_cdf_raw(1.0 - alpha.0)? + normal_inv_cdf_raw(power.0)?;
    let n = (z / delta.0) * (z / delta.0);
    if !n.is_finite() || n > (u64::MAX as f64) {
        return Err(r218("forecast.power.fixed_n.overflow"));
    }
    Ok(n.ceil() as u64)
}

/// Minimum detectable standardized effect at `n` independent resolutions:
/// `(z_{1 - alpha} + z_{power}) / sqrt(n)`.
pub fn mde(n: u64, alpha: SigLevel, power: TargetPower) -> Result<f64, Refusal> {
    if n == 0 {
        return Err(r110("forecast.power.mde.zero_n"));
    }
    let z = normal_inv_cdf_raw(1.0 - alpha.0)? + normal_inv_cdf_raw(power.0)?;
    Ok(z / det::sqrt(n as f64))
}

/// §10.5 Kish design-effect effective sample size: `periods * m / (1 + (m - 1) * rho)`.
///
/// Planning arithmetic and diagnostic display only (`ADR-FCST-05`): never admits a lane.
pub fn n_eff(
    periods: u32,
    m: u32,
    rho: IntraClusterRho,
) -> Result<DiagnosticNEff, Refusal> {
    if periods == 0 || m == 0 || !rho.0.is_finite() || rho.0 < 0.0 || rho.0 >= 1.0 {
        return Err(r110("forecast.power.n_eff.args"));
    }
    let denom = 1.0 + f64::from(m - 1) * rho.0;
    Ok(DiagnosticNEff {
        value: (f64::from(periods) * f64::from(m)) / denom,
        diagnostic_only: true,
    })
}

/// Diagnostic Kish effective sample size from total plots and design effect `total / deff`.
pub fn n_eff_from_deff(total: u32, deff: Ratio) -> Result<DiagnosticNEff, Refusal> {
    if total == 0 || deff <= Ratio::ZERO {
        return Err(r110("forecast.power.n_eff_from_deff.args"));
    }
    Ok(DiagnosticNEff {
        value: f64::from(total) / deff.as_f64(),
        diagnostic_only: true,
    })
}

/// One-sided exact binomial interval-coverage alarm power (`H0: coverage >= nominal`).
///
/// Rejects when misses `X >= c`, where `c` is the smallest `k` with
/// `P(X >= k | p = 1 - nominal) <= alpha`. Returns `(power_at_truth, c)`.
pub fn coverage_alarm_power(
    n: u32,
    nominal: Ratio,
    truth: Ratio,
    alpha: SigLevel,
) -> Result<(f64, u32), Refusal> {
    if n == 0
        || nominal <= Ratio::ZERO
        || nominal >= Ratio::ONE
        || truth <= Ratio::ZERO
        || truth >= Ratio::ONE
        || !alpha.0.is_finite()
        || alpha.0 <= 0.0
        || alpha.0 >= 1.0
    {
        return Err(r110("forecast.power.coverage_alarm.args"));
    }
    let p_null = 1.0 - nominal.as_f64();
    let p_true = 1.0 - truth.as_f64();
    let mut crit: Option<u32> = None;
    for k in 0..=n {
        if binom_tail_ge(n, k, p_null) <= alpha.0 {
            crit = Some(k);
            break;
        }
    }
    let Some(c) = crit else {
        return Err(r218("forecast.power.coverage_alarm.no_rejection_region"));
    };
    Ok((binom_tail_ge(n, c, p_true), c))
}

/// Sample-size inflation factor under `alpha_i = alpha / (i * (i + 1))` spending (`§10.5`):
/// `((z_{1 - alpha_i} + z_{power}) / (z_{1 - alpha} + z_{power}))^2`.
pub fn alpha_spending_inflation(
    i: u32,
    alpha: SigLevel,
    power: TargetPower,
) -> Result<f64, Refusal> {
    if i == 0 {
        return Err(r110("forecast.power.alpha_spending.zero_i"));
    }
    let denom = f64::from(i) * f64::from(i.checked_add(1).ok_or_else(|| r218("forecast.power.i_overflow"))?);
    let alpha_i = alpha.0 / denom;
    let zb = normal_inv_cdf_raw(power.0)?;
    let num = normal_inv_cdf_raw(1.0 - alpha_i)? + zb;
    let base = normal_inv_cdf_raw(1.0 - alpha.0)? + zb;
    Ok((num / base) * (num / base))
}

/// Expected events under `H0` needed to detect a Poisson catastrophe rate ratio
/// `mu0 = (z / (2 * (sqrt(rate_ratio) - 1)))^2` (`§10.5`).
pub fn catastrophe_events(
    rate_ratio: RateRatio,
    alpha: SigLevel,
    power: TargetPower,
) -> Result<f64, Refusal> {
    if !rate_ratio.0.is_finite() || rate_ratio.0 <= 1.0 {
        return Err(r110("forecast.power.catastrophe.rate_ratio"));
    }
    let z = normal_inv_cdf_raw(1.0 - alpha.0)? + normal_inv_cdf_raw(power.0)?;
    let step = 2.0 * (det::sqrt(rate_ratio.0) - 1.0);
    let r = z / step;
    Ok(r * r)
}

/// §10.9 F-pivot upper intra-cluster correlation bound on a balanced archive:
/// `A = max(0, F / F_{0.05} - 1)`, `rho_upper = A / (per_quarter + A)`.
pub fn archive_rho_bound(
    f_observed: FStat,
    quarters: u32,
    per_quarter: u32,
    q05: FQuantile,
) -> Result<f64, Refusal> {
    if quarters < 2
        || per_quarter < 2
        || !f_observed.0.is_finite()
        || f_observed.0 < 0.0
        || !q05.0.is_finite()
        || q05.0 <= 0.0
    {
        return Err(r110("forecast.power.archive_rho_bound.args"));
    }
    let a = (f_observed.0 / q05.0 - 1.0).max(0.0);
    Ok(a / (f64::from(per_quarter) + a))
}

/// Maximum possible wealth of a quarter-only capped bet (`m = 1/2`, cap `1.5`, first bet `lambda = 0`):
/// `1.5^(updates - 1)` for `updates >= 1`.
pub fn quarter_only_max_wealth(updates: u32) -> f64 {
    if updates <= 1 {
        return 1.0;
    }
    let mut w = 1.0_f64;
    for _ in 1..updates {
        w *= 1.5;
    }
    w
}

/// First quarter-only update at which maximum wealth `1.5^(q - 1)` reaches `threshold`.
pub fn quarter_only_first_possible_crossing(threshold: ThresholdE) -> Result<u32, Refusal> {
    if !threshold.0.is_finite() || threshold.0 <= 1.0 {
        return Err(r110("forecast.power.quarter_crossing.threshold"));
    }
    let mut w = 1.0_f64;
    for q in 1..=10_000u32 {
        if w >= threshold.0 {
            return Ok(q);
        }
        w *= 1.5;
    }
    Err(r218("forecast.power.quarter_crossing.overflow"))
}

/// Analytic probability of at least one `|d| > span_sd` breach across `sales` independent
/// `N(delta, 1)` draws (`r4_p2_checks.py`: `0.727` at 3 SD, `delta = 0.2`, 400 sales).
pub fn gaussian_breach_prob(
    span_sd: SpanSd,
    delta: EffectSize,
    sales: u32,
) -> Result<f64, Refusal> {
    if !span_sd.0.is_finite() || span_sd.0 <= 0.0 || !delta.0.is_finite() {
        return Err(r110("forecast.power.gaussian_breach.args"));
    }
    let tail = 0.5
        * (det::erfc((span_sd.0 - delta.0) / SQRT_2)
            + det::erfc((span_sd.0 + delta.0) / SQRT_2));
    let keep = (1.0 - tail).clamp(0.0, 1.0);
    // Exact deterministic exponentiation by squaring (no platform powi/powf).
    let mut acc = 1.0_f64;
    let mut base = keep;
    let mut exp = sales;
    while exp > 0 {
        if exp & 1 == 1 {
            acc *= base;
        }
        base *= base;
        exp >>= 1;
    }
    Ok((1.0 - acc).clamp(0.0, 1.0))
}

/// Month projection from `start_week` for `sales` raw resolutions at `rate_per_year`:
/// `sales * 12 / rate_per_year + start_week * 7 / 30.4375`.
pub fn month_projection(
    sales: u32,
    rate_per_year: Ratio,
    start_week: u32,
) -> Result<f64, Refusal> {
    if rate_per_year <= Ratio::ZERO {
        return Err(r110("forecast.power.month_projection.zero_rate"));
    }
    Ok(f64::from(sales) * 12.0 / rate_per_year.as_f64() + f64::from(start_week) * 7.0 / 30.4375)
}

// ------------------------------------------------------------------------------------------------
// §10.9 Capped-Bet Power Simulator (`BetSim`, `n80`, `required_n`)
// ------------------------------------------------------------------------------------------------

struct PhiloxNormalStream {
    key: PhiloxKey,
    counter: u64,
    spare: Option<f64>,
}

impl PhiloxNormalStream {
    fn new(base: PhiloxKey, run_index: u32) -> Self {
        let key = PhiloxKey {
            seed: base.seed.wrapping_add(u64::from(run_index).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
            kernel: base.kernel,
            tile: base.tile.wrapping_add(run_index),
        };
        Self {
            key,
            counter: 0,
            spare: None,
        }
    }

    fn next_normal(&mut self) -> f64 {
        if let Some(z) = self.spare.take() {
            return z;
        }
        let w = draw(&self.key, self.counter);
        self.counter = self.counter.wrapping_add(1);
        let bits1 = (u64::from(w[0]) | (u64::from(w[1]) << 32)) >> 11;
        let bits2 = (u64::from(w[2]) | (u64::from(w[3]) << 32)) >> 11;
        let u1 = (bits1 as f64 + 0.5) * INV_2_53;
        let u2 = (bits2 as f64 + 0.5) * INV_2_53;
        let r = det::sqrt(-2.0 * det::ln(u1));
        let (s, c) = det::sin_cos(TWO_PI * u2);
        self.spare = Some(r * s);
        r * c
    }
}

/// Compute the 80th-percentile first-crossing raw sale count (`n80`) under the §10.6 capped
/// `BettingEProcess` (`m = 1/2`, cap `1`, pseudo-observation `(1/2, 1/4)`, 72-sale quarters)
/// using L-03 Philox + L-02 deterministic Box-Muller normals.
pub fn n80(sim: &BetSim) -> Option<u32> {
    if sim.runs == 0
        || sim.block == 0
        || sim.max_sales == 0
        || !sim.delta.is_finite()
        || !sim.rho.is_finite()
        || !(0.0..1.0).contains(&sim.rho)
        || !sim.span_sd.is_finite()
        || sim.span_sd <= 0.0
        || !sim.threshold.is_finite()
        || sim.threshold <= 1.0
    {
        return None;
    }
    let quarter_sd = det::sqrt(sim.rho);
    let sale_sd = det::sqrt(1.0 - sim.rho);
    let block_u32 = u32::from(sim.block);
    let funding = 0.5 / (f64::from(block_u32) * sim.span_sd);
    let mut hits: Vec<u32> = Vec::with_capacity(sim.runs as usize);

    for run in 0..sim.runs {
        let mut rng = PhiloxNormalStream::new(sim.key, run);
        let mut total = 0.5_f64;
        let mut squares = 0.25_f64;
        let mut wealth = 1.0_f64;
        let mut center = sim.delta;
        let mut sold = 0u32;
        while sold < sim.max_sales {
            if sold.is_multiple_of(72) {
                center = if sim.rho > 0.0 {
                    sim.delta + quarter_sd * rng.next_normal()
                } else {
                    sim.delta
                };
            }
            let mut sum_d = 0.0_f64;
            let mut breached = false;
            for _ in 0..sim.block {
                let d = center + sale_sd * rng.next_normal();
                if sim.refuse && d.abs() > sim.span_sd {
                    breached = true;
                }
                sum_d += d.clamp(-sim.span_sd, sim.span_sd);
            }
            if breached {
                break;
            }
            let x = 0.5 + funding * sum_d;
            let count = f64::from(sold / block_u32 + 1);
            let mean = total / count;
            let var = (squares / count - mean * mean).max(1.0e-4);
            let stake = ((mean - 0.5) / var).clamp(0.0, 1.0);
            wealth *= 1.0 + stake * (x - 0.5);
            total += x;
            squares += x * x;
            sold = sold.saturating_add(block_u32);
            if wealth >= sim.threshold {
                hits.push(sold);
                break;
            }
        }
    }

    let need = (4 * sim.runs as usize) / 5;
    if hits.len() < need || need == 0 {
        return None;
    }
    hits.sort_unstable();
    Some(hits[(4 * sim.runs as usize - 1) / 5])
}

/// Compute `GATE-FCST-03` required raw settled count `n_req` from a study's design and balanced
/// archive statistics at the archive's 95% upper `rho` limit (`BD-283`, `B3D-WP-08-46`).
pub fn required_n(design: &StudyRecord, archive: &ArchiveStats) -> Result<u32, Refusal> {
    let df1 = archive
        .quarters
        .checked_sub(1)
        .filter(|&d| d > 0)
        .ok_or_else(|| r110("forecast.power.required_n.quarters"))?;
    let df2 = archive
        .per_quarter
        .checked_sub(1)
        .and_then(|m| archive.quarters.checked_mul(m))
        .filter(|&d| d > 0)
        .ok_or_else(|| r110("forecast.power.required_n.per_quarter"))?;
    let q05 = match archive.q05 {
        Some(q) => FQuantile(q),
        None => f_quantile_lower(df1, df2, SigLevel(0.05))?,
    };
    let rho_upper = archive_rho_bound(
        FStat(archive.f_observed),
        archive.quarters,
        archive.per_quarter,
        q05,
    )?;

    let block = match design.design {
        UpdateDesign::SubQuarterSlice { m_b } => m_b,
        UpdateDesign::QuarterMerge => u16::try_from(archive.per_quarter.clamp(1, u32::from(u16::MAX)))
            .unwrap_or(1),
        UpdateDesign::FixedEpisodePeriods => 1,
    };

    let (delta, span_sd, missing_frac, refused_frac) = match design.power {
        Some(p) => {
            let delta = p.delta.as_f64();
            let sd = p.sd_d.as_f64();
            let span_sd = match design.scoring {
                crate::scores::ScoringRule::Crps {
                    span: crate::scores::Span::Constant(s),
                    ..
                }
                | crate::scores::ScoringRule::Brier {
                    span: crate::scores::Span::Constant(s),
                    ..
                }
                | crate::scores::ScoringRule::AuctionOutcome {
                    span: crate::scores::Span::Constant(s),
                    ..
                } if sd > 0.0 => s.value() / sd,
                _ => 5.0,
            };
            (delta, span_sd, p.missing.as_f64(), p.refused.as_f64())
        }
        None => (0.2, 5.0, 0.0, 0.0),
    };

    let sim = BetSim {
        delta,
        rho: rho_upper,
        block,
        span_sd,
        refuse: true,
        max_sales: archive.max_sales,
        threshold: archive.threshold,
        runs: archive.runs,
        key: archive.key,
    };
    let base_n = n80(&sim).ok_or_else(|| {
        Refusal::at(REF_226, "forecast.power.required_n.unachievable").expect("owned 226")
    })?;
    let loss_frac = (missing_frac + refused_frac).clamp(0.0, 0.99);
    let adjusted = (f64::from(base_n) / (1.0 - loss_frac)).ceil();
    if !adjusted.is_finite() || adjusted > f64::from(u32::MAX) {
        return Err(r218("forecast.power.required_n.overflow"));
    }
    Ok(adjusted as u32)
}

// ------------------------------------------------------------------------------------------------
// G-FCST-3 Admission (`FFOREST-REF-226`, `B3D-WP-08-46`)
// ------------------------------------------------------------------------------------------------

/// Evaluate G-FCST-3 raw-`n` lane admission (`BD-283`, `B3D-WP-08-46`).
///
/// - `n_req = None` (`StudyRecord.power = None`, `OPEN-FCST-2` default): refuses `FFOREST-REF-226`.
/// - `raw_n < n_req`: refuses `FFOREST-REF-226` with:
///   - `what = "raw n=<n> < n_req=<n_req>; n_eff=<x> (diagnostic)"`
///   - `fix_hint = "projected <YYYY-MM-DD>"` or `"projected unknown"` when `rate_per_year == 0`.
/// - `raw_n >= n_req`: admits (`Ok(())`), regardless of diagnostic `n_eff`.
pub fn admit_detailed(a: &PowerAdmission) -> Result<(), PowerRefusalDetail> {
    let raw_n_u32 = u32::try_from(a.raw_n).unwrap_or(u32::MAX);
    let n_eff_str = if a.n_eff.is_finite() && a.n_eff >= 0.0 {
        format!("{:.1}", a.n_eff)
    } else {
        "na".to_owned()
    };
    let Some(n_req) = a.n_req else {
        let loc = format!("forecast.226/n={raw_n_u32}/n_req=none/n_eff={n_eff_str}/proj=unknown");
        let refusal = Refusal::at(REF_226, loc).expect("owned refusal 226");
        return Err(PowerRefusalDetail {
            what: refusal.what().to_owned(),
            fix_hint: refusal.fix_hint().to_owned(),
            refusal,
        });
    };
    if a.raw_n >= u64::from(n_req) {
        return Ok(());
    }
    let proj = if a.rate_per_year <= Ratio::ZERO {
        "unknown".to_owned()
    } else {
        projected_date_string(raw_n_u32, n_req, a.last_cut, Some(a.rate_per_year))
    };
    let loc = format!("forecast.226/n={raw_n_u32}/n_req={n_req}/n_eff={n_eff_str}/proj={proj}");
    let refusal = Refusal::at(REF_226, loc).expect("owned refusal 226");
    Err(PowerRefusalDetail {
        what: refusal.what().to_owned(),
        fix_hint: refusal.fix_hint().to_owned(),
        refusal,
    })
}

/// Evaluate G-FCST-3 admission returning the spine [`Refusal`] directly (`226`, exit 3).
pub fn admit(a: &PowerAdmission) -> Result<(), Refusal> {
    admit_detailed(a).map_err(|d| d.refusal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monitors::eproc::BettingEProcess;

    #[test]
    fn power_kat_fixed_n() {
        let alpha = SigLevel(0.05);
        let power = TargetPower(0.80);
        let z = normal_inv_cdf_raw(0.95).unwrap() + normal_inv_cdf_raw(0.80).unwrap();
        assert!((z * z - 6.18).abs() <= 0.005, "(z+z)^2={}", z * z);
        assert_eq!(fixed_n_required(EffectSize(0.1), alpha, power).unwrap(), 619);
        assert_eq!(fixed_n_required(EffectSize(0.2), alpha, power).unwrap(), 155);
        assert_eq!(fixed_n_required(EffectSize(0.3), alpha, power).unwrap(), 69);
        assert_eq!(fixed_n_required(EffectSize(0.5), alpha, power).unwrap(), 25);
    }

    #[test]
    fn power_kat_mde() {
        let alpha = SigLevel(0.05);
        let power = TargetPower(0.80);
        for (n, want) in [
            (12u64, 0.72_f64),
            (20, 0.56),
            (50, 0.35),
            (100, 0.25),
            (400, 0.12),
            (290, 0.15),
        ] {
            let got = mde(n, alpha, power).unwrap();
            assert!((got - want).abs() <= 0.005, "n={n}: got={got} want={want}");
        }
    }

    #[test]
    fn power_kat_n_eff() {
        // TTPT 10 periods x 5 at rho = 0, 0.5, 0.8 -> 50, 16.7, 11.9
        let t0 = n_eff(10, 5, IntraClusterRho(0.0)).unwrap();
        let t5 = n_eff(10, 5, IntraClusterRho(0.5)).unwrap();
        let t8 = n_eff(10, 5, IntraClusterRho(0.8)).unwrap();
        assert!(t0.diagnostic_only && t5.diagnostic_only && t8.diagnostic_only);
        assert!((t0.value - 50.0).abs() < 1e-9);
        assert!((t5.value - 16.7).abs() < 0.05);
        assert!((t8.value - 11.9).abs() < 0.05);

        // LDAF 7 q x 5 at rho = 0 -> 35; 6 q x 5 at rho = 0.8 -> 7.1
        let l0 = n_eff(7, 5, IntraClusterRho(0.0)).unwrap();
        let l8 = n_eff(6, 5, IntraClusterRho(0.8)).unwrap();
        assert!(l0.diagnostic_only && l8.diagnostic_only);
        assert!((l0.value - 35.0).abs() < 1e-9);
        assert!((l8.value - 7.1).abs() < 0.05);

        // FIA 950 / 2 -> 475
        let fia = n_eff_from_deff(950, Ratio::new(2, 1).unwrap()).unwrap();
        assert!(fia.diagnostic_only);
        assert!((fia.value - 475.0).abs() < 1e-9);
    }

    #[test]
    fn power_kat_coverage_alarm() {
        let nom = Ratio::new(4, 5).unwrap();
        let tru = Ratio::new(58, 100).unwrap();
        let alpha = SigLevel(0.05);
        let (p12, _) = coverage_alarm_power(12, nom, tru, alpha).unwrap();
        let (p24, _) = coverage_alarm_power(24, nom, tru, alpha).unwrap();
        assert!((p12 - 0.39).abs() <= 0.01, "n=12 power={p12}");
        assert!((p24 - 0.74).abs() <= 0.01, "n=24 power={p24}");
        for n in 34..=200 {
            let (pn, _) = coverage_alarm_power(n, nom, tru, alpha).unwrap();
            assert!(pn >= 0.83, "n={n} power={pn} < 0.83");
        }
    }

    #[test]
    fn power_kat_alpha_spending() {
        let alpha = SigLevel(0.05);
        let power = TargetPower(0.80);
        for (i, want) in [(1u32, 1.27_f64), (5, 2.31), (10, 2.80)] {
            let got = alpha_spending_inflation(i, alpha, power).unwrap();
            assert!((got - want).abs() <= 0.01, "i={i}: got={got} want={want}");
        }
    }

    #[test]
    fn power_kat_catastrophe() {
        let mu0 = catastrophe_events(RateRatio(2.0), SigLevel(0.05), TargetPower(0.80)).unwrap();
        assert!((mu0 - 9.009).abs() <= 0.05, "mu0={mu0}");
        let unit_years = (mu0 / 0.01).round();
        assert!((unit_years - 901.0).abs() <= 1.0, "unit_years={unit_years}");
    }

    #[test]
    fn power_kat_first_lambda_zero() {
        let mut proc = BettingEProcess::new(0.5);
        let log_e = proc.observe(0.95);
        assert_eq!(log_e, 0.0, "first bet lambda is 0 so log_e stays 0");
        assert_eq!(proc.log_e_value(), 0.0);
        assert_eq!(det::exp(log_e), 1.0);
    }

    #[test]
    fn power_kat_quarter_only_no_crossing() {
        let w8 = quarter_only_max_wealth(8);
        assert!((w8 - 17.085_937_5).abs() < 1e-6);
        assert!((w8 - 17.1).abs() < 0.05);
        assert!(w8 < 40.0);
        let first_q = quarter_only_first_possible_crossing(ThresholdE(40.0)).unwrap();
        assert_eq!(first_q, 11);
    }

    #[test]
    fn power_kat_two_sale_refusal_546_570() {
        let key0 = PhiloxKey {
            seed: 283,
            kernel: 0x2830_0001,
            tile: 0,
        };
        let n_zero = n80(&BetSim {
            delta: 0.2,
            rho: 0.0,
            block: 2,
            span_sd: 5.0,
            refuse: true,
            max_sales: 1200,
            threshold: 40.0,
            runs: 6000,
            key: key0,
        })
        .expect("n80 at rho=0");
        assert!(
            n_zero.abs_diff(546) <= 16,
            "refuse 2x5 rho=0 n80={n_zero} outside 546 +- 16"
        );

        let key_rho = PhiloxKey {
            seed: 283,
            kernel: 0x2830_0002,
            tile: 0,
        };
        let n_rho = n80(&BetSim {
            delta: 0.2,
            rho: 0.0068,
            block: 2,
            span_sd: 5.0,
            refuse: true,
            max_sales: 1200,
            threshold: 40.0,
            runs: 6000,
            key: key_rho,
        })
        .expect("n80 at rho=0.0068");
        assert!(
            n_rho.abs_diff(570) <= 18,
            "refuse 2x5 rho=0.0068 n80={n_rho} outside 570 +- 18"
        );
    }

    #[test]
    fn power_kat_clip_sensitivities() {
        for (idx, (block, target, tol)) in [(1u16, 329u32, 12u32), (2, 394, 14), (4, 624, 24)]
            .into_iter()
            .enumerate()
        {
            let got = n80(&BetSim {
                delta: 0.2,
                rho: 0.0,
                block,
                span_sd: 3.0,
                refuse: false,
                max_sales: 1200,
                threshold: 40.0,
                runs: 6000,
                key: PhiloxKey {
                    seed: 283,
                    kernel: 0x2830_0010 + idx as u32,
                    tile: 0,
                },
            })
            .expect("clip n80");
            assert!(
                got.abs_diff(target) <= tol,
                "clip {block}x3 n80={got} outside {target} +- {tol}"
            );
        }
    }

    #[test]
    fn power_kat_breach_0727() {
        let p = gaussian_breach_prob(SpanSd(3.0), EffectSize(0.2), 400).unwrap();
        assert!((p - 0.727).abs() <= 0.0005, "breach_prob={p}");
    }

    #[test]
    fn power_kat_archive_rho_bound() {
        let q40 = f_quantile_lower(39, 40 * 71, SigLevel(0.05)).unwrap();
        let rho40 = archive_rho_bound(FStat(1.0), 40, 72, q40).unwrap();
        assert!(
            (rho40 - 0.0072).abs() <= 0.00015,
            "40q rho_upper={rho40}"
        );

        let q50 = f_quantile_lower(49, 50 * 71, SigLevel(0.05)).unwrap();
        let rho50 = archive_rho_bound(FStat(1.0), 50, 72, q50).unwrap();
        assert!(
            (rho50 - 0.0062).abs() <= 0.00015,
            "50q rho_upper={rho50}"
        );
    }

    #[test]
    fn power_kat_month_projection() {
        // rate = 143 * 12 / 9 + 100 = 872 / 3 ~= 290.6667 sales/yr
        let rate = Ratio::new(872, 3).unwrap();
        for (sales, want) in [(394u32, 16.7_f64), (546, 23.0), (570, 24.0)] {
            let got = month_projection(sales, rate, 2).unwrap();
            assert!((got - want).abs() <= 0.1, "sales={sales}: got={got} want={want}");
        }
    }
}
