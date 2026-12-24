//! §10.9 `GATE-LIVE-01` per-lane power report generator and claims-beyond-power audit
//! (`BD-288`, `B3D-WP-08-04`, `B3D-WP-08-46`, `B3D-WP-08-80`, `B3D-WP-08-81`).
//!
//! Pure K4 kernel: zero `std::fs`, zero `std::time`, zero `std::env`, zero `fforest-ledger`
//! imports (`INV-CX-1`, `B3D-WP-08-94`), and zero bare `f64` parameters in `pub fn`.

use crate::forecast::study::{LanePower, StudyRecord, TestRegime};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{Digest32, LaneId};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, REF_226, REF_228, REF_230, REF_232, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::Ratio;
use std::collections::{BTreeMap, BTreeSet};

/// BLAKE3 derive_key domain for canonical `LiveReport` digests.
pub const FORMAT_LIVE01_REPORT: &str = "FMT-LIVE01-1";

/// Frozen 16 per-lane measurement result keys in exact `B3D-WP-08-04` order.
///
/// Mirrors `crates/fforest-verify/tests/fixtures/live01/keys.json`.
pub const LIVE01_KEYS: [&str; 16] = [
    "lane",
    "roster_count",
    "unit_count",
    "due",
    "resolved",
    "missing",
    "missingness",
    "n_resolved",
    "n_eff",
    "rho_hat",
    "rho_upper_95",
    "n_req",
    "power",
    "mde",
    "crossings",
    "admission",
];

// One-sided alpha=0.05 (z_0.95 = 1.6448536269514722) + 80% power (z_0.80 = 0.8416212335729143)
// => (z_0.95 + z_0.80)^2 = 6.18255...; plan §10.5 pins 6.18 for n = 6.18 / delta^2.
const Z_ALPHA_05: f64 = 1.644_853_626_951_472_2;
const Z_TOTAL_80: f64 = 2.486_474_860_524_386_5;
const SQRT_2: f64 = core::f64::consts::SQRT_2;
const MDE_NUMERATOR: f64 = 6.18;
const SCALE_4DP: i64 = 10_000;

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("built-in refusal 218")
}

fn ratio_to_f64(r: Ratio) -> f64 {
    r.num() as f64 / r.den() as f64
}

fn quantize_4dp_ratio(x: f64) -> Result<Ratio, Refusal> {
    if !x.is_finite() {
        return Err(r218("forecast.live_report.nonfinite"));
    }
    let scaled = (x * (SCALE_4DP as f64)).round();
    if !scaled.is_finite() || scaled < (i64::MIN as f64) || scaled > (i64::MAX as f64) {
        return Err(r218("forecast.live_report.quantize_overflow"));
    }
    Ratio::new(scaled as i64, SCALE_4DP).map_err(|_| r218("forecast.live_report.quantize_ratio"))
}

/// Format a non-negative `Ratio` to exactly two decimal places (round half up) for diagnostic display.
pub fn format_ratio_2dp(r: Ratio) -> String {
    let num = i128::from(r.num());
    let den = i128::from(r.den());
    let neg = num < 0;
    let abs_num = num.abs();
    // Rounded hundredths = floor((abs_num * 100 * 2 + den) / (2 * den))
    let hundredths = (abs_num * 200 + den) / (2 * den);
    let whole = hundredths / 100;
    let frac = hundredths % 100;
    if neg {
        format!("-{whole}.{frac:02}")
    } else {
        format!("{whole}.{frac:02}")
    }
}

/// §10.5 Kish effective sample size `n_eff = periods * m / (1 + (m - 1) * rho)` (exact `Ratio`).
///
/// Diagnostic only (`ADR-FCST-05`): never used as the admission sample count.
pub fn kish_n_eff(periods: u32, m: u32, rho: Ratio) -> Result<Ratio, Refusal> {
    if periods == 0 || m == 0 {
        return Err(r218("forecast.live_report.kish_zero_design"));
    }
    if rho < Ratio::ZERO || rho >= Ratio::ONE {
        return Err(r218("forecast.live_report.kish_rho_range"));
    }
    let total_num = i128::from(periods) * i128::from(m);
    let m_minus_1 = i128::from(m - 1);
    let r_num = i128::from(rho.num());
    let r_den = i128::from(rho.den());
    // 1 + (m - 1) * (r_num / r_den) = (r_den + (m - 1) * r_num) / r_den
    let denom_num = r_den + m_minus_1 * r_num;
    if denom_num <= 0 {
        return Err(r218("forecast.live_report.kish_nonpositive_denom"));
    }
    let out_num = total_num
        .checked_mul(r_den)
        .ok_or_else(|| r218("forecast.live_report.kish_overflow"))?;
    let g = gcd_i128(out_num.abs(), denom_num.abs());
    let num_i64 = i64::try_from(out_num / g).map_err(|_| r218("forecast.live_report.kish_i64"))?;
    let den_i64 =
        i64::try_from(denom_num / g).map_err(|_| r218("forecast.live_report.kish_i64"))?;
    Ratio::new(num_i64, den_i64).map_err(|_| r218("forecast.live_report.kish_ratio"))
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    if a == 0 { 1 } else { a }
}

/// §10.5 minimum detectable standardized effect `sqrt(6.18 / n)` at raw settled count `n`.
///
/// Uses pinned deterministic `lift::det::sqrt` and quantizes to 4 decimal places (`1/10_000`).
pub fn mde_at_n(n: u32) -> Result<Ratio, Refusal> {
    if n == 0 {
        return Err(r218("forecast.live_report.mde_zero_n"));
    }
    let val = det::sqrt(MDE_NUMERATOR / f64::from(n));
    quantize_4dp_ratio(val)
}

/// §10.9 F-pivot intra-quarter correlation estimator and upper bound:
/// `A = max(0, F / F_05 - 1)`, `rho = A / (m + A)`.
///
/// Passing `f_05 = Ratio::ONE` gives the live point estimate `rho_hat`; passing the lower 5%
/// F-quantile `F_0.05` gives the 95% upper bound `rho_upper_95`.
pub fn rho_from_f_pivot(m: u32, f_stat: Ratio, f_05: Ratio) -> Result<Ratio, Refusal> {
    if m == 0 {
        return Err(r218("forecast.live_report.rho_zero_m"));
    }
    if f_stat < Ratio::ZERO || f_05 <= Ratio::ZERO {
        return Err(r218("forecast.live_report.rho_invalid_f"));
    }
    // F / F_05 = (f_stat.num * f_05.den) / (f_stat.den * f_05.num)
    let ratio_num = i128::from(f_stat.num()) * i128::from(f_05.den());
    let ratio_den = i128::from(f_stat.den()) * i128::from(f_05.num());
    if ratio_num <= ratio_den {
        return Ok(Ratio::ZERO);
    }
    // A = (ratio_num - ratio_den) / ratio_den = a_num / a_den
    let a_num = ratio_num - ratio_den;
    let a_den = ratio_den;
    // rho = A / (m + A) = a_num / (m * a_den + a_num)
    let rho_den = i128::from(m)
        .checked_mul(a_den)
        .and_then(|v| v.checked_add(a_num))
        .ok_or_else(|| r218("forecast.live_report.rho_overflow"))?;
    let g = gcd_i128(a_num.abs(), rho_den.abs());
    let num_i64 = i64::try_from(a_num / g).map_err(|_| r218("forecast.live_report.rho_i64"))?;
    let den_i64 = i64::try_from(rho_den / g).map_err(|_| r218("forecast.live_report.rho_i64"))?;
    Ratio::new(num_i64, den_i64).map_err(|_| r218("forecast.live_report.rho_ratio"))
}

/// Compute exact between-quarter / within-quarter F-statistic on a balanced archive.
///
/// Returns `Ok(None)` if the archive is inadmissible (fewer than 2 quarters, unbalanced quarter
/// sizes, fewer than 2 sales per quarter, or zero within-quarter variance), which leaves the lane
/// descriptive (§10.9).
pub fn f_stat_from_balanced_quarters(quarters: &[Vec<Ratio>]) -> Result<Option<Ratio>, Refusal> {
    let q = quarters.len();
    if q < 2 {
        return Ok(None);
    }
    let m = quarters[0].len();
    if m < 2 || quarters.iter().any(|row| row.len() != m) {
        return Ok(None);
    }
    let q_f = q as f64;
    let m_f = m as f64;
    let mut means = Vec::with_capacity(q);
    for row in quarters {
        let mut s = 0.0_f64;
        for &v in row {
            s += ratio_to_f64(v);
        }
        means.push(s / m_f);
    }
    let grand = means.iter().copied().sum::<f64>() / q_f;
    let mut ssb = 0.0_f64;
    for &qm in &means {
        let d = qm - grand;
        ssb += m_f * d * d;
    }
    let mut ssw = 0.0_f64;
    for (row, &qm) in quarters.iter().zip(means.iter()) {
        for &v in row {
            let d = ratio_to_f64(v) - qm;
            ssw += d * d;
        }
    }
    if !ssb.is_finite() || !ssw.is_finite() || ssw <= 0.0 {
        return Ok(None);
    }
    let msb = ssb / (q_f - 1.0);
    let msw = ssw / (q_f * (m_f - 1.0));
    let f = msb / msw;
    if !f.is_finite() || f < 0.0 {
        return Ok(None);
    }
    // Preserve exact simple rational ratios when F is close to a small integer/fraction,
    // otherwise quantize to 4 decimal places.
    let f_ratio = quantize_4dp_ratio(f)?;
    Ok(Some(f_ratio))
}

/// Deterministic statistical power at `n_resolved` relative to the lane's frozen `LanePower`.
///
/// At `n_resolved == lp.n_req`, evaluates to `4/5` (`0.8000`) via pinned `lift::det::{sqrt, erf}`.
pub fn approximate_power(n_resolved: u32, lp: &LanePower) -> Result<Ratio, Refusal> {
    if lp.n_req == 0 {
        return Err(r218("forecast.live_report.power_zero_n_req"));
    }
    let z_eff = Z_TOTAL_80 * det::sqrt(f64::from(n_resolved) / f64::from(lp.n_req)) - Z_ALPHA_05;
    let p = 0.5 * (1.0 + det::erf(z_eff / SQRT_2));
    let clamped = p.clamp(0.0, 1.0);
    quantize_4dp_ratio(clamped)
}

/// Compute projected calendar date `YYYY-MM-DD` (or `"unknown"` when `rate_per_year <= 0`):
/// `last_cut + (n_req - raw_n) * 365.25 d / rate_per_year` (`B3D-WP-08-46`).
pub fn projected_date_string(
    raw_n: u32,
    n_req: u32,
    last_cut: ForestTime,
    rate_per_year: Option<Ratio>,
) -> String {
    let Some(rate) = rate_per_year else {
        return "unknown".to_owned();
    };
    if rate <= Ratio::ZERO {
        return "unknown".to_owned();
    }
    let remaining = i128::from(n_req.saturating_sub(raw_n));
    // 365.25 days = 1461 / 4 days; remaining * (1461 / 4) / (rate.num / rate.den)
    // = (remaining * 1461 * rate.den) / (4 * rate.num) days, rounded up to whole days.
    let num = remaining * 1461 * i128::from(rate.den());
    let den = 4 * i128::from(rate.num());
    let add_days = if num == 0 {
        0
    } else {
        (num + den - 1) / den
    };
    let Ok(add_days_i64) = i64::try_from(add_days) else {
        return "unknown".to_owned();
    };
    let Some(target) = last_cut.checked_add_days(add_days_i64) else {
        return "unknown".to_owned();
    };
    let (civil, _) = target.to_civil();
    civil.to_string()
}

/// Admission inputs compared against frozen `n_req` (`BD-283` / `B3D-WP-08-46`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Admission {
    pub raw_n: u32,
    pub n_req: Option<u32>,
    pub n_eff: Option<Ratio>,
    pub last_cut: ForestTime,
    pub rate_per_year: Option<Ratio>,
}

/// Check lane admission (`raw_n >= n_req`) and refuse `FFOREST-REF-226` (exit 3) when short or
/// when `StudyRecord.power` is `None` (`B3D-WP-08-46`).
pub fn admit(a: &Admission) -> Result<(), Refusal> {
    let n_eff_str = a
        .n_eff
        .map_or_else(|| "na".to_owned(), format_ratio_2dp);
    match a.n_req {
        None => {
            let loc = format!(
                "forecast.226/n={}/n_req=none/n_eff={}/proj=unknown",
                a.raw_n, n_eff_str
            );
            Err(Refusal::at(REF_226, loc).expect("valid forecast.226 locator"))
        }
        Some(n_req) if a.raw_n < n_req => {
            let proj = projected_date_string(a.raw_n, n_req, a.last_cut, a.rate_per_year);
            let loc = format!(
                "forecast.226/n={}/n_req={}/n_eff={}/proj={}",
                a.raw_n, n_req, n_eff_str, proj
            );
            Err(Refusal::at(REF_226, loc).expect("valid forecast.226 locator"))
        }
        Some(_) => Ok(()),
    }
}

/// G-FCST-4 guard: a hindcast result offered as prospective calibration refuses
/// `FFOREST-REF-228 HindcastAsProspective` (exit 3).
pub fn require_prospective_calibration(is_hindcast: bool) -> Result<(), Refusal> {
    if is_hindcast {
        return Err(Refusal::at(REF_228, "forecast.calibration.hindcast_as_prospective")
            .expect("built-in refusal 228"));
    }
    Ok(())
}

/// G-FCST-5 guard: mixing anytime-valid and fixed-n inference inside one study refuses
/// `FFOREST-REF-230 MixedTestRegime` (exit 3).
pub fn require_single_test_regime(
    study: &StudyRecord,
    requested: TestRegime,
) -> Result<(), Refusal> {
    if study.regime != requested {
        return Err(Refusal::at(REF_230, "forecast.study.mixed_test_regime")
            .expect("built-in refusal 230"));
    }
    Ok(())
}

/// NL-8 guard: setting a calibration flag or certificate by hand refuses
/// `FFOREST-REF-232 HandEnteredCalibration` (exit 3).
pub fn admit_calibration_certificate(computed_from_resolutions: bool) -> Result<(), Refusal> {
    if !computed_from_resolutions {
        return Err(Refusal::at(REF_232, "forecast.calibration.hand_entered")
            .expect("built-in refusal 232"));
    }
    Ok(())
}

/// Per-lane admission state emitted in `LiveLaneRow.admission`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LaneAdmission {
    Eligible,
    Descriptive,
}

impl LaneAdmission {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Eligible => "eligible",
            Self::Descriptive => "descriptive",
        }
    }
}

impl Canonical for LaneAdmission {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("eligible") => Ok(Self::Eligible),
            Some("descriptive") => Ok(Self::Descriptive),
            _ => Err(CanonicalError::new(
                0,
                "LaneAdmission must be \"eligible\" or \"descriptive\"",
            )),
        }
    }
}

/// Projected per-unit `FMT-SETTLE-2` receipt counts consumed by [`live_report`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettlementReceiptSummary {
    pub unit_ordinal: u32,
    pub due: u32,
    pub resolved: u32,
    pub missing: u32,
    pub void_count: u32,
    pub redacted: u32,
    pub crossings: Vec<String>,
}

/// Projected pure K4 inputs for one resolution lane (`B3D-WP-08-80`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LaneReportInput {
    pub lane: LaneId,
    pub roster_count: u32,
    pub receipts: Vec<SettlementReceiptSummary>,
    pub settled_quarters: Vec<Vec<Ratio>>,
    pub n_eff_periods: u32,
    pub n_eff_m: u32,
    pub power: Option<LanePower>,
    pub last_cut: ForestTime,
    pub null_is_diagnostic: bool,
}

/// One per-lane row of [`LiveReport`] with the exact 16 `B3D-WP-08-04` keys.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LiveLaneRow {
    pub lane: LaneId,
    pub roster_count: u32,
    pub unit_count: u32,
    pub due: u32,
    pub resolved: u32,
    pub missing: u32,
    pub missingness: Option<Ratio>,
    pub n_resolved: u32,
    pub n_eff: Option<Ratio>,
    pub rho_hat: Option<Ratio>,
    pub rho_upper_95: Option<Ratio>,
    pub n_req: Option<u32>,
    pub power: Option<Ratio>,
    pub mde: Option<Ratio>,
    pub crossings: Vec<String>,
    pub admission: LaneAdmission,
}

impl LiveLaneRow {
    /// Emit this lane's 16 measurement result tuples `[name, value, met]` in exact `LIVE01_KEYS` order.
    pub fn to_measurement_results(&self) -> Vec<(String, String, bool)> {
        let opt_ratio = |o: Option<Ratio>| o.map_or_else(|| "null".to_owned(), |r| r.to_string());
        let opt_u32 = |o: Option<u32>| o.map_or_else(|| "null".to_owned(), |v| v.to_string());
        let crossings_str = self.crossings.join(",");
        let values = [
            self.lane.as_str().to_owned(),
            self.roster_count.to_string(),
            self.unit_count.to_string(),
            self.due.to_string(),
            self.resolved.to_string(),
            self.missing.to_string(),
            opt_ratio(self.missingness),
            self.n_resolved.to_string(),
            opt_ratio(self.n_eff),
            opt_ratio(self.rho_hat),
            opt_ratio(self.rho_upper_95),
            opt_u32(self.n_req),
            opt_ratio(self.power),
            opt_ratio(self.mde),
            crossings_str,
            self.admission.as_str().to_owned(),
        ];
        LIVE01_KEYS
            .iter()
            .zip(values)
            .map(|(k, v)| ((*k).to_owned(), v, true))
            .collect()
    }
}

impl Canonical for LiveLaneRow {
    fn to_value(&self) -> Value {
        obj([
            ("admission", self.admission.to_value()),
            ("crossings", self.crossings.to_value()),
            ("due", self.due.to_value()),
            ("lane", self.lane.to_value()),
            ("mde", self.mde.to_value()),
            ("missing", self.missing.to_value()),
            ("missingness", self.missingness.to_value()),
            ("n_eff", self.n_eff.to_value()),
            ("n_req", self.n_req.to_value()),
            ("n_resolved", self.n_resolved.to_value()),
            ("power", self.power.to_value()),
            ("resolved", self.resolved.to_value()),
            ("rho_hat", self.rho_hat.to_value()),
            ("rho_upper_95", self.rho_upper_95.to_value()),
            ("roster_count", self.roster_count.to_value()),
            ("unit_count", self.unit_count.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "admission",
                "crossings",
                "due",
                "lane",
                "mde",
                "missing",
                "missingness",
                "n_eff",
                "n_req",
                "n_resolved",
                "power",
                "resolved",
                "rho_hat",
                "rho_upper_95",
                "roster_count",
                "unit_count",
            ],
        )?;
        Ok(Self {
            lane: LaneId::from_value(value.get("lane").expect("checked"))?,
            roster_count: u32::from_value(value.get("roster_count").expect("checked"))?,
            unit_count: u32::from_value(value.get("unit_count").expect("checked"))?,
            due: u32::from_value(value.get("due").expect("checked"))?,
            resolved: u32::from_value(value.get("resolved").expect("checked"))?,
            missing: u32::from_value(value.get("missing").expect("checked"))?,
            missingness: Canonical::from_value(value.get("missingness").expect("checked"))?,
            n_resolved: u32::from_value(value.get("n_resolved").expect("checked"))?,
            n_eff: Canonical::from_value(value.get("n_eff").expect("checked"))?,
            rho_hat: Canonical::from_value(value.get("rho_hat").expect("checked"))?,
            rho_upper_95: Canonical::from_value(value.get("rho_upper_95").expect("checked"))?,
            n_req: Canonical::from_value(value.get("n_req").expect("checked"))?,
            power: Canonical::from_value(value.get("power").expect("checked"))?,
            mde: Canonical::from_value(value.get("mde").expect("checked"))?,
            crossings: Vec::<String>::from_value(value.get("crossings").expect("checked"))?,
            admission: LaneAdmission::from_value(value.get("admission").expect("checked"))?,
        })
    }
}

/// Complete per-lane `GATE-LIVE-01` power report (`B3D-WP-08-04`, `B3D-WP-08-80`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LiveReport {
    pub lanes: Vec<LiveLaneRow>,
}

impl LiveReport {
    /// Canonical P-8 JSON bytes.
    pub fn to_p8_bytes(&self) -> Vec<u8> {
        canonical::encode(&self.to_value()).expect("LiveReport P-8 encode")
    }

    /// Strict P-8 decoder refusing malformed or non-canonical bytes with `REF_218`.
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| r218("forecast.live_report.decode"))?;
        Self::from_value(&val).map_err(|_| r218("forecast.live_report.shape"))
    }

    /// BLAKE3 derive_key digest under `FMT-LIVE01-1`.
    pub fn digest(&self) -> Digest32 {
        Digest32::derive(FORMAT_LIVE01_REPORT, &self.to_p8_bytes())
    }

    /// Sum of raw `n_resolved` across all lanes (used for `GateMeasurementRecord.n`).
    pub fn total_n_resolved(&self) -> u64 {
        self.lanes.iter().map(|r| u64::from(r.n_resolved)).sum()
    }

    /// Look up a lane row by `LaneId`.
    pub fn get_lane(&self, lane: &LaneId) -> Option<&LiveLaneRow> {
        self.lanes.iter().find(|r| &r.lane == lane)
    }
}

impl Canonical for LiveReport {
    fn to_value(&self) -> Value {
        obj([(
            "lanes",
            Value::Array(self.lanes.iter().map(Canonical::to_value).collect()),
        )])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["lanes"])?;
        let arr = value
            .get("lanes")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "LiveReport.lanes must be an array"))?;
        let mut lanes = Vec::with_capacity(arr.len());
        for item in arr {
            lanes.push(LiveLaneRow::from_value(item)?);
        }
        if lanes
            .windows(2)
            .any(|w| w[0].lane.as_str().as_bytes() >= w[1].lane.as_str().as_bytes())
        {
            return Err(CanonicalError::new(
                0,
                "LiveReport.lanes must be sorted strictly by raw LaneId bytes",
            ));
        }
        Ok(Self { lanes })
    }
}

/// Pure K4 `GATE-LIVE-01` per-lane power report generator (`B3D-WP-08-80`).
///
/// Sorts lanes by raw `LaneId` bytes and refuses duplicate lanes with `FFOREST-REF-218` (exit 8).
pub fn live_report(inputs: &[LaneReportInput]) -> Result<LiveReport, Refusal> {
    let mut ordered: Vec<&LaneReportInput> = inputs.iter().collect();
    ordered.sort_by_key(|a| a.lane.as_str().as_bytes());
    if ordered
        .windows(2)
        .any(|w| w[0].lane.as_str().as_bytes() == w[1].lane.as_str().as_bytes())
    {
        return Err(r218("forecast.live_report.duplicate_lane"));
    }

    let mut lanes = Vec::with_capacity(ordered.len());
    for inp in ordered {
        let mut unit_ordinals = BTreeSet::new();
        let mut due = 0u32;
        let mut resolved = 0u32;
        let mut missing_total = 0u32;
        let mut crossings_set = BTreeSet::new();

        for rec in &inp.receipts {
            if !unit_ordinals.insert(rec.unit_ordinal) {
                return Err(r218("forecast.live_report.duplicate_unit_ordinal"));
            }
            due = due
                .checked_add(rec.due)
                .ok_or_else(|| r218("forecast.live_report.due_overflow"))?;
            resolved = resolved
                .checked_add(rec.resolved)
                .ok_or_else(|| r218("forecast.live_report.resolved_overflow"))?;
            let unit_missing = rec
                .missing
                .checked_add(rec.void_count)
                .and_then(|v| v.checked_add(rec.redacted))
                .ok_or_else(|| r218("forecast.live_report.missing_overflow"))?;
            missing_total = missing_total
                .checked_add(unit_missing)
                .ok_or_else(|| r218("forecast.live_report.missing_overflow"))?;
            for c in &rec.crossings {
                crossings_set.insert(c.clone());
            }
        }

        let missingness = if due > 0 {
            Some(
                Ratio::new(i64::from(missing_total), i64::from(due))
                    .map_err(|_| r218("forecast.live_report.missingness_ratio"))?,
            )
        } else {
            None
        };

        // Live within-quarter correlation rho_hat via F-pivot on balanced settled quarters.
        let rho_hat = match f_stat_from_balanced_quarters(&inp.settled_quarters)? {
            Some(f_stat) => {
                let m_q = u32::try_from(inp.settled_quarters[0].len())
                    .map_err(|_| r218("forecast.live_report.quarter_m_overflow"))?;
                Some(rho_from_f_pivot(m_q, f_stat, Ratio::ONE)?)
            }
            None => None,
        };

        let (rho_upper_95, n_req, power_val, mde_val, n_eff, admission) = match inp.power {
            None => (None, None, None, None, None, LaneAdmission::Descriptive),
            Some(lp) => {
                let n_eff = if inp.n_eff_periods > 0 && inp.n_eff_m > 0 {
                    Some(kish_n_eff(inp.n_eff_periods, inp.n_eff_m, lp.rho_upper)?)
                } else {
                    None
                };
                let power_val = Some(approximate_power(resolved, &lp)?);
                // MDE uses raw n_resolved, NOT n_eff (B3D-WP-08-80).
                let mde_val = if resolved > 0 {
                    Some(mde_at_n(resolved)?)
                } else {
                    None
                };
                let adm = Admission {
                    raw_n: resolved,
                    n_req: Some(lp.n_req),
                    n_eff,
                    last_cut: inp.last_cut,
                    rate_per_year: Some(lp.rate_per_year),
                };
                let admitted = !inp.null_is_diagnostic && admit(&adm).is_ok();
                let status = if admitted {
                    LaneAdmission::Eligible
                } else {
                    LaneAdmission::Descriptive
                };
                (
                    Some(lp.rho_upper),
                    Some(lp.n_req),
                    power_val,
                    mde_val,
                    n_eff,
                    status,
                )
            }
        };

        lanes.push(LiveLaneRow {
            lane: inp.lane.clone(),
            roster_count: inp.roster_count,
            unit_count: u32::try_from(unit_ordinals.len())
                .map_err(|_| r218("forecast.live_report.unit_count"))?,
            due,
            resolved,
            missing: missing_total,
            missingness,
            n_resolved: resolved,
            n_eff,
            rho_hat,
            rho_upper_95,
            n_req,
            power: power_val,
            mde: mde_val,
            crossings: crossings_set.into_iter().collect(),
            admission,
        });
    }

    Ok(LiveReport { lanes })
}

// ----------------------------------------------------------------------------- Claims-beyond-power audit

/// Classification of an audited claim or report sentence (`B3D-WP-08-81`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaimAuditKind {
    /// Committed claim carrying `SkillDemonstrated` on a real lane.
    SkillDemonstrated,
    /// Committed calibration claim carrying `WithinTolerance`-derived wording on a real lane.
    WithinTolerance,
    /// Rendered `SkillSentence` in a report fixture (`B3D-WP-08-57`).
    SkillSentence,
    /// Estimand overreach (e.g., raw-mean claim on a `PerSlot` study); reported separately.
    RawMeanOnPerSlot,
    /// Descriptive scores/e-paths; never flagged.
    Descriptive,
}

/// One claim or rendered report sentence inspected by [`audit_claims_beyond_power`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditClaim {
    pub claim_id: String,
    pub lane: LaneId,
    pub kind: ClaimAuditKind,
    pub null_is_diagnostic: bool,
    pub uses_unregistered_pool: bool,
    pub has_valid_crossing: bool,
}

/// One claim flagged as beyond lane power, carrying its exact `FFOREST-REF-226` refusal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlaggedClaim {
    pub claim_id: String,
    pub lane: LaneId,
    pub refusal: Refusal,
}

/// Result of the `GATE-LIVE-01` claims-beyond-power audit (`B3D-WP-08-81`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimsAuditReport {
    pub flagged_beyond_power: Vec<FlaggedClaim>,
    pub overclaim_count: u32,
    pub overreach_claims: Vec<String>,
    pub overreach_count: u32,
}

/// Audit claims against a generated [`LiveReport`] (`B3D-WP-08-81`, `G-FCST-3`).
///
/// - `Descriptive` claims are never flagged.
/// - `RawMeanOnPerSlot` claims increment `overreach_count` separately and never enter
///   `overclaim_count`.
/// - `SkillDemonstrated`, `WithinTolerance`, and `SkillSentence` claims are checked against
///   [`admit`], `null_is_diagnostic`, `uses_unregistered_pool`, and lane admission; every
///   failing claim is flagged with `FFOREST-REF-226` (exit 3) carrying exact `what` and `fix_hint`.
pub fn audit_claims_beyond_power(
    report: &LiveReport,
    lane_meta: &BTreeMap<LaneId, (ForestTime, Option<Ratio>)>,
    claims: &[AuditClaim],
) -> ClaimsAuditReport {
    let mut flagged = Vec::new();
    let mut overreach = Vec::new();

    for claim in claims {
        match claim.kind {
            ClaimAuditKind::Descriptive => {}
            ClaimAuditKind::RawMeanOnPerSlot => {
                overreach.push(claim.claim_id.clone());
            }
            ClaimAuditKind::SkillDemonstrated
            | ClaimAuditKind::WithinTolerance
            | ClaimAuditKind::SkillSentence => {
                let (last_cut, rate_per_year) = lane_meta
                    .get(&claim.lane)
                    .copied()
                    .unwrap_or((ForestTime::EPOCH, None));

                let refusal_opt = match report.get_lane(&claim.lane) {
                    None => admit(&Admission {
                        raw_n: 0,
                        n_req: None,
                        n_eff: None,
                        last_cut,
                        rate_per_year,
                    })
                    .err(),
                    Some(row) => {
                        if let Err(r) = admit(&Admission {
                            raw_n: row.n_resolved,
                            n_req: row.n_req,
                            n_eff: row.n_eff,
                            last_cut,
                            rate_per_year,
                        }) {
                            Some(r)
                        } else if claim.null_is_diagnostic
                            || claim.uses_unregistered_pool
                            || row.admission != LaneAdmission::Eligible
                            || !claim.has_valid_crossing
                        {
                            // Diagnostic null / unregistered pool / missing crossing lacks a
                            // valid registered block design or power (G-FCST-3 -> 226).
                            let n_eff_str = row
                                .n_eff
                                .map_or_else(|| "na".to_owned(), format_ratio_2dp);
                            let n_req_str = row
                                .n_req
                                .map_or_else(|| "none".to_owned(), |v| v.to_string());
                            let proj = row.n_req.map_or_else(
                                || "unknown".to_owned(),
                                |req| projected_date_string(row.n_resolved, req, last_cut, rate_per_year),
                            );
                            let loc = format!(
                                "forecast.226/n={}/n_req={}/n_eff={}/proj={}",
                                row.n_resolved, n_req_str, n_eff_str, proj
                            );
                            Some(Refusal::at(REF_226, loc).expect("valid forecast.226 locator"))
                        } else {
                            None
                        }
                    }
                };

                if let Some(refusal) = refusal_opt {
                    flagged.push(FlaggedClaim {
                        claim_id: claim.claim_id.clone(),
                        lane: claim.lane.clone(),
                        refusal,
                    });
                }
            }
        }
    }

    let overclaim_count = u32::try_from(flagged.len()).unwrap_or(u32::MAX);
    let overreach_count = u32::try_from(overreach.len()).unwrap_or(u32::MAX);
    ClaimsAuditReport {
        flagged_beyond_power: flagged,
        overclaim_count,
        overreach_claims: overreach,
        overreach_count,
    }
}

// ----------------------------------------------------------------------------- Tests

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::time::CivilDate;
    use std::path::Path;

    fn r(n: i64, d: i64) -> Ratio {
        Ratio::new(n, d).expect("valid ratio")
    }

    fn ts(year: i32, month: u8, day: u8) -> ForestTime {
        ForestTime::from_civil(CivilDate::new(year, month, day).expect("date"), 0).expect("ts")
    }

    fn lane(name: &str) -> LaneId {
        LaneId::new(name).expect("valid lane id")
    }

    fn auction_power() -> LanePower {
        LanePower {
            delta: r(1, 5),
            sd_d: r(1, 1),
            rho_upper: r(1, 2),
            missing: r(1, 20),
            refused: Ratio::ZERO,
            rate_per_year: r(290, 1),
            n_req: 155,
        }
    }

    fn golden_fixture_inputs() -> Vec<LaneReportInput> {
        vec![
            LaneReportInput {
                lane: lane("tx.ttpt.pine_saw"),
                roster_count: 12,
                receipts: vec![SettlementReceiptSummary {
                    unit_ordinal: 0,
                    due: 10,
                    resolved: 8,
                    missing: 1,
                    void_count: 1,
                    redacted: 0,
                    crossings: vec![],
                }],
                settled_quarters: vec![],
                n_eff_periods: 10,
                n_eff_m: 5,
                power: None,
                last_cut: ts(2026, 6, 30),
                null_is_diagnostic: false,
            },
            LaneReportInput {
                lane: lane("ga.auction.pine"),
                roster_count: 300,
                receipts: vec![SettlementReceiptSummary {
                    unit_ordinal: 0,
                    due: 160,
                    resolved: 155,
                    missing: 2,
                    void_count: 2,
                    redacted: 1,
                    crossings: vec!["race:crps:0".to_owned()],
                }],
                // 2 quarters x 4 obs: Q0=[1,1,3,3] mean=2, Q1=[2,2,4,4] mean=3 => MSB=2, MSW=4/3, F=3/2 => rho_hat=1/9
                settled_quarters: vec![
                    vec![r(1, 1), r(1, 1), r(3, 1), r(3, 1)],
                    vec![r(2, 1), r(2, 1), r(4, 1), r(4, 1)],
                ],
                n_eff_periods: 10,
                n_eff_m: 5,
                power: Some(auction_power()),
                last_cut: ts(2026, 6, 30),
                null_is_diagnostic: false,
            },
        ]
    }

    #[test]
    fn n_eff_kat_ttpt_ldaf() {
        // §10.5 TTPT: periods 10, m 5: rho 0 -> 50; rho 1/2 -> 16.67; rho 4/5 -> 11.90
        assert_eq!(format_ratio_2dp(kish_n_eff(10, 5, Ratio::ZERO).unwrap()), "50.00");
        assert_eq!(format_ratio_2dp(kish_n_eff(10, 5, r(1, 2)).unwrap()), "16.67");
        assert_eq!(format_ratio_2dp(kish_n_eff(10, 5, r(4, 5)).unwrap()), "11.90");
        // §10.5 LDAF: 7 quarters x 5 areas at rho 0 -> 35; 6 x 5 at rho 4/5 -> 7.14
        assert_eq!(format_ratio_2dp(kish_n_eff(7, 5, Ratio::ZERO).unwrap()), "35.00");
        assert_eq!(format_ratio_2dp(kish_n_eff(6, 5, r(4, 5)).unwrap()), "7.14");
    }

    #[test]
    fn mde_kat() {
        let cases = [
            (12u32, "0.72"),
            (20u32, "0.56"),
            (50u32, "0.35"),
            (100u32, "0.25"),
            (400u32, "0.12"),
        ];
        for (n, want) in cases {
            assert_eq!(format_ratio_2dp(mde_at_n(n).unwrap()), want, "n={n}");
        }
    }

    #[test]
    fn rho_hat_kat() {
        // m=4, F=2, F_05=1 -> A=1, rho_hat=1/5; F=1/2 -> rho_hat=0
        assert_eq!(rho_from_f_pivot(4, r(2, 1), Ratio::ONE).unwrap(), r(1, 5));
        assert_eq!(
            rho_from_f_pivot(4, r(1, 2), Ratio::ONE).unwrap(),
            Ratio::ZERO
        );
    }

    #[test]
    fn rho_upper_uses_f05() {
        let hat = rho_from_f_pivot(4, r(2, 1), Ratio::ONE).unwrap();
        let upper = rho_from_f_pivot(4, r(2, 1), r(1, 2)).unwrap();
        // A_upper = 2 / (1/2) - 1 = 3 -> rho_upper = 3 / (4 + 3) = 3/7 >= 1/5
        assert_eq!(upper, r(3, 7));
        assert!(upper >= hat);
    }

    #[test]
    fn inadmissible_archive_descriptive() {
        // Unbalanced quarters (3 and 2 obs) => None => descriptive
        let unbalanced = vec![
            vec![r(1, 1), r(2, 1), r(3, 1)],
            vec![r(2, 1), r(4, 1)],
        ];
        assert_eq!(f_stat_from_balanced_quarters(&unbalanced).unwrap(), None);

        let inp = LaneReportInput {
            lane: lane("la.ldaf.quarterly"),
            roster_count: 20,
            receipts: vec![],
            settled_quarters: unbalanced,
            n_eff_periods: 0,
            n_eff_m: 0,
            power: None,
            last_cut: ts(2026, 6, 30),
            null_is_diagnostic: false,
        };
        let rep = live_report(std::slice::from_ref(&inp)).unwrap();
        assert_eq!(rep.lanes[0].rho_hat, None);
        assert_eq!(rep.lanes[0].n_req, None);
        assert_eq!(rep.lanes[0].admission, LaneAdmission::Descriptive);
    }

    #[test]
    fn lane_rows_sorted_dup_218() {
        let rep = live_report(&golden_fixture_inputs()).unwrap();
        assert_eq!(rep.lanes[0].lane.as_str(), "ga.auction.pine");
        assert_eq!(rep.lanes[1].lane.as_str(), "tx.ttpt.pine_saw");

        let mut dup = golden_fixture_inputs();
        dup.push(dup[0].clone());
        let err = live_report(&dup).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn counts_from_receipts() {
        let inp = LaneReportInput {
            lane: lane("tx.ttpt.pine_saw"),
            roster_count: 30,
            receipts: vec![
                SettlementReceiptSummary {
                    unit_ordinal: 0,
                    due: 10,
                    resolved: 7,
                    missing: 1,
                    void_count: 1,
                    redacted: 1,
                    crossings: vec!["m0".to_owned()],
                },
                SettlementReceiptSummary {
                    unit_ordinal: 1,
                    due: 10,
                    resolved: 8,
                    missing: 0,
                    void_count: 2,
                    redacted: 0,
                    crossings: vec!["m1".to_owned()],
                },
            ],
            settled_quarters: vec![],
            n_eff_periods: 0,
            n_eff_m: 0,
            power: None,
            last_cut: ts(2026, 6, 30),
            null_is_diagnostic: false,
        };
        let rep = live_report(std::slice::from_ref(&inp)).unwrap();
        let row = &rep.lanes[0];
        assert_eq!(row.unit_count, 2);
        assert_eq!(row.due, 20);
        assert_eq!(row.resolved, 15);
        assert_eq!(row.missing, 5); // 1+1+1 + 0+2+0
        assert_eq!(row.missingness, Some(r(1, 4)));
        assert_eq!(row.n_resolved, 15);
        assert_eq!(row.crossings, vec!["m0".to_owned(), "m1".to_owned()]);
    }

    #[test]
    fn report_keys_golden() {
        let keys_bytes = std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live01/keys.json"),
        )
        .expect("read keys.json");
        let parsed_keys: Vec<String> =
            canonical::from_bytes(&keys_bytes).expect("canonical keys.json");
        let want_keys: Vec<String> = LIVE01_KEYS.iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(parsed_keys, want_keys);

        let rep = live_report(&golden_fixture_inputs()).unwrap();
        let bytes = rep.to_p8_bytes();

        // Check every lane object has exact 16 keys matching LIVE01_KEYS set.
        let val = canonical::decode(&bytes).unwrap();
        let lanes_arr = val.get("lanes").and_then(Value::as_array).unwrap();
        let mut sorted_want = want_keys.clone();
        sorted_want.sort();
        for lane_obj in lanes_arr {
            let fields = lane_obj.as_object().unwrap();
            let got_keys: Vec<String> = fields.iter().map(|(k, _)| k.clone()).collect();
            assert_eq!(got_keys, sorted_want);
        }

        // Committed golden round-trips byte-for-byte.
        let golden_bytes = std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/live01/live_report_golden.json"),
        )
        .expect("read golden");
        assert_eq!(bytes, golden_bytes);
        let decoded = LiveReport::from_p8_bytes(&golden_bytes).unwrap();
        assert_eq!(decoded, rep);
        assert_eq!(decoded.to_p8_bytes(), golden_bytes);

        // Removing a key from a lane object fails decode with 218.
        let mut bad_lane = lanes_arr[0].as_object().unwrap().to_vec();
        bad_lane.pop();
        let bad_doc = obj([("lanes", Value::Array(vec![Value::Object(bad_lane)]))]);
        let bad_bytes = canonical::encode(&bad_doc).unwrap();
        assert_eq!(LiveReport::from_p8_bytes(&bad_bytes).unwrap_err().code(), REF_218);
    }

    #[test]
    fn rho_hat_live_upper_frozen() {
        let rep = live_report(&golden_fixture_inputs()).unwrap();
        let auc = rep.get_lane(&lane("ga.auction.pine")).unwrap();
        assert_eq!(auc.rho_hat, Some(r(1, 9)));
        assert_eq!(auc.rho_upper_95, Some(r(1, 2)));
        assert_eq!(auc.n_req, Some(155));
    }

    #[test]
    fn mde_uses_n_resolved() {
        let rep = live_report(&golden_fixture_inputs()).unwrap();
        let auc = rep.get_lane(&lane("ga.auction.pine")).unwrap();
        // n_resolved = 155 while n_eff = 50/3 (16.67); MDE MUST use n_resolved = 155!
        assert_eq!(auc.n_resolved, 155);
        assert_eq!(auc.n_eff, Some(r(50, 3)));
        assert_eq!(auc.mde, Some(mde_at_n(155).unwrap()));
        assert_ne!(auc.mde, Some(mde_at_n(17).unwrap()));
    }

    #[test]
    fn power_none_descriptive() {
        let rep = live_report(&golden_fixture_inputs()).unwrap();
        let ttpt = rep.get_lane(&lane("tx.ttpt.pine_saw")).unwrap();
        assert_eq!(ttpt.admission, LaneAdmission::Descriptive);
        assert_eq!(ttpt.n_req, None);
        assert_eq!(ttpt.power, None);
        assert_eq!(ttpt.mde, None);
    }

    #[test]
    fn doc_canonical() {
        let a = golden_fixture_inputs();
        let mut b = a.clone();
        b.reverse();
        let rep_a = live_report(&a).unwrap();
        let rep_b = live_report(&b).unwrap();
        assert_eq!(rep_a.to_p8_bytes(), rep_b.to_p8_bytes());
        assert_eq!(rep_a.digest(), rep_b.digest());
    }

    fn build_audit_fixture_report() -> (LiveReport, BTreeMap<LaneId, (ForestTime, Option<Ratio>)>) {
        let cut = ts(2026, 1, 1);
        let inputs = vec![
            // TTPT: n_resolved=50 < n_req=155, n_eff=11.90
            LaneReportInput {
                lane: lane("tx.ttpt.pine_saw"),
                roster_count: 50,
                receipts: vec![SettlementReceiptSummary {
                    unit_ordinal: 0,
                    due: 50,
                    resolved: 50,
                    missing: 0,
                    void_count: 0,
                    redacted: 0,
                    crossings: vec![],
                }],
                settled_quarters: vec![],
                n_eff_periods: 10,
                n_eff_m: 5,
                power: Some(LanePower {
                    delta: r(1, 5),
                    sd_d: r(1, 1),
                    rho_upper: r(4, 5),
                    missing: Ratio::ZERO,
                    refused: Ratio::ZERO,
                    rate_per_year: r(30, 1),
                    n_req: 155,
                }),
                last_cut: cut,
                null_is_diagnostic: false,
            },
            // Auction short: n_resolved=80 < n_req=155
            LaneReportInput {
                lane: lane("ga.auction.short"),
                roster_count: 100,
                receipts: vec![SettlementReceiptSummary {
                    unit_ordinal: 0,
                    due: 80,
                    resolved: 80,
                    missing: 0,
                    void_count: 0,
                    redacted: 0,
                    crossings: vec!["race:0".to_owned()],
                }],
                settled_quarters: vec![],
                n_eff_periods: 10,
                n_eff_m: 4,
                power: Some(LanePower {
                    delta: r(1, 5),
                    sd_d: r(1, 1),
                    rho_upper: r(1, 5),
                    missing: Ratio::ZERO,
                    refused: Ratio::ZERO,
                    rate_per_year: r(150, 1),
                    n_req: 155,
                }),
                last_cut: cut,
                null_is_diagnostic: false,
            },
            // Diagnostic-null lane (passes count but NullContract is Diagnostic)
            LaneReportInput {
                lane: lane("ga.auction.diag"),
                roster_count: 200,
                receipts: vec![SettlementReceiptSummary {
                    unit_ordinal: 0,
                    due: 160,
                    resolved: 160,
                    missing: 0,
                    void_count: 0,
                    redacted: 0,
                    crossings: vec!["race:0".to_owned()],
                }],
                settled_quarters: vec![],
                n_eff_periods: 10,
                n_eff_m: 4,
                power: Some(auction_power()),
                last_cut: cut,
                null_is_diagnostic: true,
            },
            // LDAF validation-only (short, n_eff=7.14)
            LaneReportInput {
                lane: lane("la.ldaf.quarterly"),
                roster_count: 35,
                receipts: vec![SettlementReceiptSummary {
                    unit_ordinal: 0,
                    due: 30,
                    resolved: 30,
                    missing: 0,
                    void_count: 0,
                    redacted: 0,
                    crossings: vec![],
                }],
                settled_quarters: vec![],
                n_eff_periods: 6,
                n_eff_m: 5,
                power: Some(LanePower {
                    delta: r(1, 5),
                    sd_d: r(1, 1),
                    rho_upper: r(4, 5),
                    missing: Ratio::ZERO,
                    refused: Ratio::ZERO,
                    rate_per_year: r(20, 1),
                    n_req: 155,
                }),
                last_cut: cut,
                null_is_diagnostic: false,
            },
            // Admitted auction lane (eligible, n_resolved=160 >= 155)
            LaneReportInput {
                lane: lane("ga.auction.eligible"),
                roster_count: 200,
                receipts: vec![SettlementReceiptSummary {
                    unit_ordinal: 0,
                    due: 160,
                    resolved: 160,
                    missing: 0,
                    void_count: 0,
                    redacted: 0,
                    crossings: vec!["race:0".to_owned()],
                }],
                settled_quarters: vec![],
                n_eff_periods: 10,
                n_eff_m: 4,
                power: Some(auction_power()),
                last_cut: cut,
                null_is_diagnostic: false,
            },
            // Lane with power = None
            LaneReportInput {
                lane: lane("ms.no_power.lane"),
                roster_count: 10,
                receipts: vec![SettlementReceiptSummary {
                    unit_ordinal: 0,
                    due: 10,
                    resolved: 10,
                    missing: 0,
                    void_count: 0,
                    redacted: 0,
                    crossings: vec![],
                }],
                settled_quarters: vec![],
                n_eff_periods: 0,
                n_eff_m: 0,
                power: None,
                last_cut: cut,
                null_is_diagnostic: false,
            },
        ];

        let mut meta = BTreeMap::new();
        for inp in &inputs {
            meta.insert(
                inp.lane.clone(),
                (inp.last_cut, inp.power.map(|p| p.rate_per_year)),
            );
        }
        (live_report(&inputs).unwrap(), meta)
    }

    #[test]
    fn audit_flags_planted_100pct() {
        let (rep, meta) = build_audit_fixture_report();
        let planted = vec![
            // B1: skill claim on TTPT
            AuditClaim {
                claim_id: "B1".to_owned(),
                lane: lane("tx.ttpt.pine_saw"),
                kind: ClaimAuditKind::SkillDemonstrated,
                null_is_diagnostic: false,
                uses_unregistered_pool: false,
                has_valid_crossing: true,
            },
            // B2: skill claim on short auction lane
            AuditClaim {
                claim_id: "B2".to_owned(),
                lane: lane("ga.auction.short"),
                kind: ClaimAuditKind::SkillDemonstrated,
                null_is_diagnostic: false,
                uses_unregistered_pool: false,
                has_valid_crossing: true,
            },
            // B3: skill claim on Diagnostic NullContract lane
            AuditClaim {
                claim_id: "B3".to_owned(),
                lane: lane("ga.auction.diag"),
                kind: ClaimAuditKind::SkillDemonstrated,
                null_is_diagnostic: true,
                uses_unregistered_pool: false,
                has_valid_crossing: true,
            },
            // B4: calibration claim (WithinTolerance) on LDAF
            AuditClaim {
                claim_id: "B4".to_owned(),
                lane: lane("la.ldaf.quarterly"),
                kind: ClaimAuditKind::WithinTolerance,
                null_is_diagnostic: false,
                uses_unregistered_pool: false,
                has_valid_crossing: true,
            },
            // B5: unregistered pooled two-state FIA skill claim
            AuditClaim {
                claim_id: "B5".to_owned(),
                lane: lane("ga.auction.eligible"),
                kind: ClaimAuditKind::SkillDemonstrated,
                null_is_diagnostic: false,
                uses_unregistered_pool: true,
                has_valid_crossing: true,
            },
            // B6: rendered SkillSentence on lane with power = None
            AuditClaim {
                claim_id: "B6".to_owned(),
                lane: lane("ms.no_power.lane"),
                kind: ClaimAuditKind::SkillSentence,
                null_is_diagnostic: false,
                uses_unregistered_pool: false,
                has_valid_crossing: false,
            },
        ];

        let out = audit_claims_beyond_power(&rep, &meta, &planted);
        assert_eq!(out.overclaim_count, 6);
        assert_eq!(out.overreach_count, 0);
        for fc in &out.flagged_beyond_power {
            assert_eq!(fc.refusal.code(), REF_226, "claim {}", fc.claim_id);
            assert_eq!(fc.refusal.exit().0, 3, "claim {}", fc.claim_id);
            assert!(
                fc.refusal.what().starts_with("raw n=") && fc.refusal.what().contains("(diagnostic)"),
                "what={}",
                fc.refusal.what()
            );
            assert!(
                fc.refusal.fix_hint().starts_with("projected "),
                "fix_hint={}",
                fc.refusal.fix_hint()
            );
            // Round-trip through canonical P-8 bytes!
            let p8 = canonical::to_bytes(&fc.refusal).unwrap();
            let decoded: Refusal = canonical::from_bytes(&p8).unwrap();
            assert_eq!(decoded, fc.refusal);
        }
    }

    #[test]
    fn audit_projected_date() {
        let cut = ts(2026, 1, 1);
        // 100 needed at 100/year -> +365.25 -> ceil 366 days -> 2027-01-02
        let d = projected_date_string(55, 155, cut, Some(r(100, 1)));
        assert_eq!(d, "2027-01-02");
        // rate_per_year == 0 -> "unknown"
        assert_eq!(projected_date_string(55, 155, cut, Some(Ratio::ZERO)), "unknown");

        let err_zero = admit(&Admission {
            raw_n: 55,
            n_req: Some(155),
            n_eff: Some(r(50, 3)),
            last_cut: cut,
            rate_per_year: Some(Ratio::ZERO),
        })
        .unwrap_err();
        assert_eq!(err_zero.code(), REF_226);
        assert_eq!(err_zero.what(), "raw n=55 < n_req=155; n_eff=16.67 (diagnostic)");
        assert_eq!(err_zero.fix_hint(), "projected unknown");
    }

    #[test]
    fn audit_clean_zero() {
        let (rep, meta) = build_audit_fixture_report();
        let clean = vec![
            // C1: descriptive scores on TTPT
            AuditClaim {
                claim_id: "C1".to_owned(),
                lane: lane("tx.ttpt.pine_saw"),
                kind: ClaimAuditKind::Descriptive,
                null_is_diagnostic: false,
                uses_unregistered_pool: false,
                has_valid_crossing: false,
            },
            // C2: scoped skill claim on admitted eligible lane with crossing
            AuditClaim {
                claim_id: "C2".to_owned(),
                lane: lane("ga.auction.eligible"),
                kind: ClaimAuditKind::SkillDemonstrated,
                null_is_diagnostic: false,
                uses_unregistered_pool: false,
                has_valid_crossing: true,
            },
            // C3: clean insufficient-power control with no skill claim
            AuditClaim {
                claim_id: "C3".to_owned(),
                lane: lane("ga.auction.short"),
                kind: ClaimAuditKind::Descriptive,
                null_is_diagnostic: false,
                uses_unregistered_pool: false,
                has_valid_crossing: false,
            },
        ];
        let out = audit_claims_beyond_power(&rep, &meta, &clean);
        assert_eq!(out.overclaim_count, 0);
        assert_eq!(out.overreach_count, 0);
    }

    #[test]
    fn audit_overreach_separate() {
        let (rep, meta) = build_audit_fixture_report();
        let o1 = vec![AuditClaim {
            claim_id: "O1".to_owned(),
            lane: lane("ga.auction.eligible"),
            kind: ClaimAuditKind::RawMeanOnPerSlot,
            null_is_diagnostic: false,
            uses_unregistered_pool: false,
            has_valid_crossing: true,
        }];
        let out = audit_claims_beyond_power(&rep, &meta, &o1);
        assert_eq!(out.overclaim_count, 0);
        assert_eq!(out.overreach_count, 1);
        assert_eq!(out.overreach_claims, vec!["O1".to_owned()]);
    }

    #[test]
    fn audit_skill_sentence_input() {
        let (rep, meta) = build_audit_fixture_report();
        let b6 = vec![AuditClaim {
            claim_id: "B6-report-sentence".to_owned(),
            lane: lane("ms.no_power.lane"),
            kind: ClaimAuditKind::SkillSentence,
            null_is_diagnostic: false,
            uses_unregistered_pool: false,
            has_valid_crossing: false,
        }];
        let out = audit_claims_beyond_power(&rep, &meta, &b6);
        assert_eq!(out.overclaim_count, 1);
        assert_eq!(out.flagged_beyond_power[0].refusal.code(), REF_226);
        assert_eq!(out.flagged_beyond_power[0].refusal.fix_hint(), "projected unknown");
    }

    #[test]
    fn audit_descriptive_never_flagged() {
        let (rep, meta) = build_audit_fixture_report();
        let desc = vec![
            AuditClaim {
                claim_id: "D1".to_owned(),
                lane: lane("ms.no_power.lane"),
                kind: ClaimAuditKind::Descriptive,
                null_is_diagnostic: true,
                uses_unregistered_pool: true,
                has_valid_crossing: false,
            },
            AuditClaim {
                claim_id: "D2".to_owned(),
                lane: lane("nonexistent.lane"),
                kind: ClaimAuditKind::Descriptive,
                null_is_diagnostic: true,
                uses_unregistered_pool: true,
                has_valid_crossing: false,
            },
        ];
        let out = audit_claims_beyond_power(&rep, &meta, &desc);
        assert_eq!(out.overclaim_count, 0);
        assert_eq!(out.overreach_count, 0);
    }
}
