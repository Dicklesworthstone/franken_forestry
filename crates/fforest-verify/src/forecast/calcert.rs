//! §10.6 / §10.8 `FMT-CALCERT-1` `CalibrationCertificate` and `CalibrationMetric` K4 codec,
//! Hoeffding worst-case-missingness confidence-region evaluation, `CalCertScope` derivation,
//! and `ValidationOnly` (181) / unallocated-anytime (230) guards (`BD-283`, `B3D-WP-08-01`,
//! `B3D-WP-08-48`, `B3D-WP-08-49`, `B3D-WP-08-50`, `B3D-LEAD-22f`).
//!
//! Pure K4 kernel: zero ledger, zero clocks, zero filesystem/network/environment I/O, zero
//! bare `f64` parameters in `pub fn` (`INV-CX-1`, `INV-UNIT-1`).

use crate::forecast::SegmentKey;
use crate::forecast::investigation::refusal_validation_only_181;
use crate::forecast::study::{MetricStatistic, StudyPurpose, TestRegime};
use fforest_claim::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use fforest_claim::envelope_summary::CalCertScope;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{Anchor, Digest32, StudyId};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_110, REF_218, REF_230, Refusal};
use fforest_core::time::{ForestTime, TimeInterval};
use fforest_core::units::{ExactQty, MeasUnit, Ratio};
use std::cmp::Ordering;

/// BLAKE3 derive_key context for `FMT-CALCERT-1` certificates (§10.6, `B3D-WP-08-48`).
pub const FORMAT_CALCERT: &str = "FMT-CALCERT-1";
/// BLAKE3 derive_key context for `MetricStatistic` digests (`B3D-WP-08-49`).
pub const FORMAT_CALCERT_METRIC: &str = "FMT-CALCERT-1/metric";
/// BLAKE3 derive_key context for `CalCertScope` digests (`B3D-WP-08-48`, shared with BD-052).
pub const FORMAT_CALCERT_SCOPE: &str = "FMT-CALCERT-1/scope";
/// BLAKE3 derive_key context for v2 `SegmentKey` digests (`B3D-WP-08-48`).
pub const FORMAT_SEGMENT_V2: &str = "FMT-FCST-2/segment";
/// BLAKE3 derive_key context for Hoeffding fixed-n design method digests.
pub const FORMAT_CALCERT_DESIGN: &str = "FMT-CALCERT-1/design";
/// BLAKE3 derive_key context for missingness rule + counts digests.
pub const FORMAT_CALCERT_MISSINGNESS: &str = "FMT-CALCERT-1/missingness";

const REGION_SCALE: u8 = 6;
const REGION_SCALE_FACTOR: f64 = 1_000_000.0;

fn r110(loc: &str) -> Refusal {
    Refusal::at(REF_110, loc).expect("owned refusal 110")
}

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn r230(loc: &str) -> Refusal {
    Refusal::at(REF_230, loc).expect("owned refusal 230")
}

/// One registered metric entry inside a `FMT-CALCERT-1` [`CalibrationCertificate`] (§10.6).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalibrationMetric {
    pub metric: Digest32,
    pub acceptable: IntervalEnds,
    pub region: ClaimInterval,
}

impl Canonical for CalibrationMetric {
    fn to_value(&self) -> Value {
        obj([
            ("acceptable", self.acceptable.to_value()),
            ("metric", self.metric.to_value()),
            ("region", self.region.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["acceptable", "metric", "region"])?;
        Ok(Self {
            metric: Digest32::from_value(value.get("metric").expect("checked"))?,
            acceptable: IntervalEnds::from_value(value.get("acceptable").expect("checked"))?,
            region: ClaimInterval::from_value(value.get("region").expect("checked"))?,
        })
    }
}

/// §10.6 `FMT-CALCERT-1` calibration certificate (`P-8 JSON v1`, `BLAKE3 derive_key("FMT-CALCERT-1")`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalibrationCertificate {
    pub study: StudyId,
    pub segment: SegmentKey,
    pub anchor: Anchor,
    pub population: Digest32,
    pub missingness: Digest32,
    pub design: Digest32,
    pub period: TimeInterval,
    pub horizon: TimeInterval,
    pub expires_at: ForestTime,
    pub alpha: Ratio,
    /// One entry per registered metric, in registered order.
    pub metrics: Vec<CalibrationMetric>,
}

impl Canonical for CalibrationCertificate {
    fn to_value(&self) -> Value {
        obj([
            ("alpha", self.alpha.to_value()),
            ("anchor", self.anchor.to_value()),
            ("design", self.design.to_value()),
            ("expires_at", self.expires_at.to_value()),
            ("horizon", self.horizon.to_value()),
            (
                "metrics",
                Value::Array(self.metrics.iter().map(|m| m.to_value()).collect()),
            ),
            ("missingness", self.missingness.to_value()),
            ("period", self.period.to_value()),
            ("population", self.population.to_value()),
            ("segment", self.segment.to_value()),
            ("study", self.study.to_value()),
            ("version", 1u16.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "alpha",
                "anchor",
                "design",
                "expires_at",
                "horizon",
                "metrics",
                "missingness",
                "period",
                "population",
                "segment",
                "study",
                "version",
            ],
        )?;
        let ver = u16::from_value(value.get("version").expect("checked"))?;
        if ver != 1 {
            return Err(CanonicalError::new(
                0,
                "CalibrationCertificate requires version 1",
            ));
        }
        let metrics_arr = value
            .get("metrics")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "metrics must be an array"))?;
        let mut metrics = Vec::with_capacity(metrics_arr.len());
        for m in metrics_arr {
            metrics.push(CalibrationMetric::from_value(m)?);
        }
        Ok(Self {
            study: StudyId::from_value(value.get("study").expect("checked"))?,
            segment: SegmentKey::from_value(value.get("segment").expect("checked"))?,
            anchor: Anchor::from_value(value.get("anchor").expect("checked"))?,
            population: Digest32::from_value(value.get("population").expect("checked"))?,
            missingness: Digest32::from_value(value.get("missingness").expect("checked"))?,
            design: Digest32::from_value(value.get("design").expect("checked"))?,
            period: TimeInterval::from_value(value.get("period").expect("checked"))?,
            horizon: TimeInterval::from_value(value.get("horizon").expect("checked"))?,
            expires_at: ForestTime::from_value(value.get("expires_at").expect("checked"))?,
            alpha: Ratio::from_value(value.get("alpha").expect("checked"))?,
            metrics,
        })
    }
}

/// Encode a [`CalibrationCertificate`] into canonical P-8 `FMT-CALCERT-1` bytes.
pub fn encode(c: &CalibrationCertificate) -> Result<Vec<u8>, Refusal> {
    if c.metrics.is_empty() {
        return Err(r218("forecast.calcert.empty_metrics"));
    }
    if c.alpha <= Ratio::ZERO || c.alpha >= Ratio::ONE {
        return Err(r218("forecast.calcert.alpha_range"));
    }
    let expected_exp = compute_expires_at(c.period, c.horizon)?;
    if c.expires_at != expected_exp {
        return Err(r218("forecast.calcert.expires_at_mismatch"));
    }
    canonical::encode(&c.to_value()).map_err(|_| r218("forecast.calcert.encode"))
}

/// Strictly decode canonical P-8 `FMT-CALCERT-1` bytes (`218` on noncanonical/malformed).
pub fn decode(bytes: &[u8]) -> Result<CalibrationCertificate, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| r218("forecast.calcert.decode"))?;
    let cert =
        CalibrationCertificate::from_value(&val).map_err(|_| r218("forecast.calcert.schema"))?;
    let reencoded = encode(&cert)?;
    if reencoded != bytes {
        return Err(r218("forecast.calcert.noncanonical"));
    }
    Ok(cert)
}

/// Compute `BLAKE3 derive_key("FMT-CALCERT-1")` over canonical certificate P-8 bytes.
pub fn cert_digest(c: &CalibrationCertificate) -> Result<Digest32, Refusal> {
    let bytes = encode(c)?;
    Ok(Digest32::derive(FORMAT_CALCERT, &bytes))
}

/// Compute `BLAKE3 derive_key("FMT-FCST-2/segment")` over a `SegmentKey`'s canonical P-8 bytes.
pub fn segment_digest(segment: &SegmentKey) -> Result<Digest32, Refusal> {
    let bytes = segment
        .p8_bytes()
        .map_err(|_| r218("forecast.calcert.segment_encode"))?;
    Ok(Digest32::derive(FORMAT_SEGMENT_V2, &bytes))
}

/// Compute `CalCertScope` = `derive_key("FMT-CALCERT-1/scope")` over canonical P-8
/// `{horizon, metrics (ascending), population, segment}`, delegating directly to BD-052's
/// `CalCertScope::compute_interval` (`B3D-WP-01b-12`, `B3D-WP-08-48`).
pub fn cal_cert_scope(c: &CalibrationCertificate) -> Result<CalCertScope, Refusal> {
    let metrics: Vec<Digest32> = c.metrics.iter().map(|m| m.metric).collect();
    let seg_dig = segment_digest(&c.segment)?;
    Ok(CalCertScope::compute_interval(
        c.horizon,
        &metrics,
        c.population,
        seg_dig,
    ))
}

/// Compute `expires_at = period.end + (horizon.end - horizon.start)` (`B3D-WP-08-48`).
pub fn compute_expires_at(
    period: TimeInterval,
    horizon: TimeInterval,
) -> Result<ForestTime, Refusal> {
    let span = horizon
        .end()
        .checked_since(horizon.start())
        .ok_or_else(|| r218("forecast.calcert.horizon_span_overflow"))?;
    period
        .end()
        .checked_add_micros(span)
        .ok_or_else(|| r218("forecast.calcert.expires_at_overflow"))
}

/// §10.8 fixed-`n` Hoeffding radius `sqrt(ln(2 * m / alpha) / (2 * n))` built solely on L-02 `det`.
pub fn hoeffding_radius(
    total_units: u64,
    metric_count: usize,
    alpha: Ratio,
) -> Result<f64, Refusal> {
    if total_units == 0 || metric_count == 0 || alpha <= Ratio::ZERO || alpha >= Ratio::ONE {
        return Err(r110("forecast.calcert.hoeffding_args"));
    }
    let two_m_over_alpha = (2.0 * (metric_count as f64)) / alpha.as_f64();
    let r = det::sqrt(det::ln(two_m_over_alpha) / (2.0 * (total_units as f64)));
    if !r.is_finite() || r < 0.0 {
        return Err(r218("forecast.calcert.hoeffding_nonfinite"));
    }
    Ok(r)
}

/// Supported M1 region designs (`BD-283` Scope E item 6 + `B3D-WP-08-50`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CertDesign {
    /// Fixed-`n` simultaneous Hoeffding confidence region across all `m` metrics.
    /// For an `AnytimeValid` study with `repeated_looks > 1`, `looks_allocated` MUST be `Some(k)`
    /// (`k >= repeated_looks`, dividing `alpha` across looks), else `FFOREST-REF-230`.
    HoeffdingFixedN {
        looks_allocated: Option<u32>,
    },
    /// Separately valid anytime confidence sequence (M1: unsupported -> `Pending`, never `230`).
    AnytimeRegion {
        name: String,
    },
    /// Any other region method (M1: unsupported -> `Pending`).
    UnsupportedMethod {
        name: String,
    },
}

impl CertDesign {
    pub fn digest(&self, m: usize, repeated_looks: u32) -> Digest32 {
        let val = match self {
            Self::HoeffdingFixedN { looks_allocated } => obj([
                ("looks_allocated", looks_allocated.to_value()),
                ("m", (m as u64).to_value()),
                ("method", Value::str("HoeffdingFixedN")),
                ("repeated_looks", repeated_looks.to_value()),
            ]),
            Self::AnytimeRegion { name } => obj([
                ("m", (m as u64).to_value()),
                ("method", Value::str("AnytimeRegion")),
                ("name", Value::str(name.as_str())),
                ("repeated_looks", repeated_looks.to_value()),
            ]),
            Self::UnsupportedMethod { name } => obj([
                ("m", (m as u64).to_value()),
                ("method", Value::str("Unsupported")),
                ("name", Value::str(name.as_str())),
                ("repeated_looks", repeated_looks.to_value()),
            ]),
        };
        let bytes = canonical::encode(&val).expect("CertDesign P-8 is infallible");
        Digest32::derive(FORMAT_CALCERT_DESIGN, &bytes)
    }
}

/// Missingness handling rule frozen with the study (`BD-283` Scope E item 5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MissingnessRule {
    /// Worst-case `[0, 1]` bounds: missing units set to 0 for lower mean and 1 for upper mean.
    WorstCaseBounds,
    /// Any unsupported rule (e.g. mean imputation or drop-missing) stays `Pending`.
    Unsupported(String),
}

/// Reason a calibration certificate stays `Pending` (never committed to `CELL-FCST`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PendingReason {
    UnsupportedMethod(String),
    UnsupportedMissingness(String),
    UnsupportedDomain(String),
    NoMetrics,
    ZeroUnits,
}

/// Outcome of pure K4 `FMT-CALCERT-1` certificate evaluation (`BD-283`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CertOutcome {
    Issued(Box<CalibrationCertificate>),
    NotWithinTolerance { metric: Digest32 },
    Pending { reason: PendingReason },
}

/// Per-metric empirical summary over `[0, 1]`-scaled units (`Coverage`, `NormalizedWidth`,
/// `SubgroupCoverage`).
#[derive(Clone, Debug, PartialEq)]
pub struct MetricObservation {
    pub statistic: MetricStatistic,
    pub acceptable: IntervalEnds,
    /// Total frozen due units `n = resolved + missing`.
    pub total_units: u64,
    /// Unresolved units (`Missing`/`Void`/`Redacted`), bounded at `0` (low) and `1` (high).
    pub missing_units: u64,
    /// Sum of observed `[0, 1]` values over the `total_units - missing_units` resolved units.
    pub resolved_sum: f64,
    pub target: Digest32,
    pub conditioning: Digest32,
}

/// Inputs to pure K4 [`evaluate`] (`BD-283` Scope E).
#[derive(Clone, Debug, PartialEq)]
pub struct CertInputs {
    pub study: StudyId,
    pub purpose: StudyPurpose,
    pub regime: TestRegime,
    pub segment: SegmentKey,
    pub anchor: Anchor,
    pub population: Digest32,
    pub period: TimeInterval,
    pub horizon: TimeInterval,
    pub alpha: Ratio,
    pub design: CertDesign,
    pub missingness_rule: MissingnessRule,
    /// Whether the study's domain is bounded (required if any metric is `NormalizedWidth`).
    pub bounded_domain: bool,
    /// Number of repeated looks in an `AnytimeValid` study (1 for single fixed-n evaluation).
    pub repeated_looks: u32,
    pub observations: Vec<MetricObservation>,
}

/// Exact structural ordering of two same-unit `ExactQty` values (no binary64 conversion).
fn cmp_exact_decimal(a: ExactQty, b: ExactQty) -> Ordering {
    match a.mantissa.signum().cmp(&b.mantissa.signum()) {
        Ordering::Equal => {}
        other => return other,
    }
    if a.mantissa == 0 {
        return Ordering::Equal;
    }
    let left = a.mantissa.unsigned_abs().to_string();
    let right = b.mantissa.unsigned_abs().to_string();
    let mag =
        (left.len() as i16 - i16::from(a.scale)).cmp(&(right.len() as i16 - i16::from(b.scale)));
    let mag = if mag == Ordering::Equal {
        let n = left.len().max(right.len());
        left.bytes()
            .chain(std::iter::repeat(b'0'))
            .take(n)
            .cmp(right.bytes().chain(std::iter::repeat(b'0')).take(n))
    } else {
        mag
    };
    if a.mantissa < 0 { mag.reverse() } else { mag }
}

fn ends_unit(ends: IntervalEnds) -> MeasUnit {
    match ends {
        IntervalEnds::Closed { lo, .. } | IntervalEnds::Lower(lo) | IntervalEnds::Upper(lo) => {
            lo.unit
        }
    }
}

/// Outward-rounded `[lo, hi]` conversion to `ExactQty` at 6 decimal places (`floor` for `lo`,
/// `ceil` for `hi`) so discretization can NEVER shrink a confidence region into tolerance.
fn outward_exact_bounds(lo: f64, hi: f64, unit: MeasUnit) -> (ExactQty, ExactQty) {
    let lo_clamped = lo.clamp(0.0, 1.0);
    let hi_clamped = hi.clamp(0.0, 1.0);
    let lo_m = (lo_clamped * REGION_SCALE_FACTOR).floor() as i128;
    let hi_m = (hi_clamped * REGION_SCALE_FACTOR).ceil() as i128;
    let hi_m = hi_m.max(lo_m).min(1_000_000);
    (
        ExactQty::new(lo_m.max(0), REGION_SCALE, unit),
        ExactQty::new(hi_m, REGION_SCALE, unit),
    )
}

/// Closed-ends inclusive subset test: `region ⊆ acceptable` (`B3D-WP-08-49`).
pub fn region_within_acceptable(
    region: IntervalEnds,
    acceptable: IntervalEnds,
) -> Result<bool, Refusal> {
    let (r_lo, r_hi) = match region {
        IntervalEnds::Closed { lo, hi } => (lo, hi),
        _ => return Err(r218("forecast.calcert.region_must_be_closed")),
    };
    let a_unit = ends_unit(acceptable);
    if r_lo.unit != a_unit || r_hi.unit != a_unit {
        return Err(r218("forecast.calcert.unit_mismatch"));
    }
    Ok(match acceptable {
        IntervalEnds::Closed { lo, hi } => {
            cmp_exact_decimal(r_lo, lo) != Ordering::Less
                && cmp_exact_decimal(r_hi, hi) != Ordering::Greater
        }
        IntervalEnds::Lower(lo) => cmp_exact_decimal(r_lo, lo) != Ordering::Less,
        IntervalEnds::Upper(hi) => cmp_exact_decimal(r_hi, hi) != Ordering::Greater,
    })
}

fn missingness_digest(inputs: &CertInputs) -> Digest32 {
    let counts: Vec<Value> = inputs
        .observations
        .iter()
        .map(|o| {
            obj([
                ("metric", o.statistic.digest().to_value()),
                ("missing_units", o.missing_units.to_value()),
                ("total_units", o.total_units.to_value()),
            ])
        })
        .collect();
    let rule = match &inputs.missingness_rule {
        MissingnessRule::WorstCaseBounds => "WorstCaseBounds",
        MissingnessRule::Unsupported(s) => s.as_str(),
    };
    let val = obj([
        ("counts", Value::Array(counts)),
        ("rule", Value::str(rule)),
    ]);
    let bytes = canonical::encode(&val).expect("missingness digest P-8 encodes");
    Digest32::derive(FORMAT_CALCERT_MISSINGNESS, &bytes)
}

/// Pure K4 §10.8 `FMT-CALCERT-1` certificate evaluator (`BD-283`).
///
/// Order of checks:
/// 1. `StudyPurpose::ValidationOnly` refuses `181` (exit 3) BEFORE reading any score (`B3D-LEAD-22f`).
/// 2. `TestRegime::AnytimeValid` + `HoeffdingFixedN` over repeated looks (`repeated_looks > 1`)
///    without α-allocation refuses `FFOREST-REF-230` (exit 3; `B3D-WP-08-50`).
/// 3. Unsupported missingness rule, unsupported design method (including M1 `AnytimeRegion`),
///    unbounded domain on `NormalizedWidth`, empty metrics, or zero units returns `Pending`.
/// 4. Computes worst-case `[low - r, high + r] ∩ [0, 1]` confidence region per metric.
/// 5. If ANY metric's region is not wholly inside `acceptable` (closed ends inclusive), returns
///    `NotWithinTolerance { metric }`.
/// 6. Otherwise returns `Issued(CalibrationCertificate)` with `expires_at = period.end + |horizon|`.
pub fn evaluate(inputs: &CertInputs) -> Result<CertOutcome, Refusal> {
    // 1. ValidationOnly studies get no certificate before any score is read (B3D-LEAD-22f).
    if inputs.purpose == StudyPurpose::ValidationOnly {
        return Err(refusal_validation_only_181("forecast.calcert.validation_only"));
    }

    // 2. Mixed-regime check for HoeffdingFixedN over repeated looks of an AnytimeValid study (230).
    let effective_alpha = match &inputs.design {
        CertDesign::HoeffdingFixedN { looks_allocated } => {
            if inputs.regime == TestRegime::AnytimeValid && inputs.repeated_looks > 1 {
                match looks_allocated {
                    Some(k) if *k >= inputs.repeated_looks => {
                        let k_ratio = Ratio::new(i64::from(*k), 1)
                            .map_err(|_| r218("forecast.calcert.looks_ratio"))?;
                        inputs
                            .alpha
                            .checked_div(k_ratio)
                            .ok_or_else(|| r218("forecast.calcert.alpha_div"))?
                    }
                    _ => {
                        return Err(r230("forecast.calcert.fixed_n_over_anytime_unallocated"));
                    }
                }
            } else {
                inputs.alpha
            }
        }
        CertDesign::AnytimeRegion { name } => {
            return Ok(CertOutcome::Pending {
                reason: PendingReason::UnsupportedMethod(format!(
                    "method AnytimeRegion({name}) unsupported at M1"
                )),
            });
        }
        CertDesign::UnsupportedMethod { name } => {
            return Ok(CertOutcome::Pending {
                reason: PendingReason::UnsupportedMethod(format!("method {name} unsupported")),
            });
        }
    };

    // 3. Missingness rule & structural checks -> Pending when unsupported.
    if let MissingnessRule::Unsupported(rule) = &inputs.missingness_rule {
        return Ok(CertOutcome::Pending {
            reason: PendingReason::UnsupportedMissingness(format!(
                "missingness rule {rule} unsupported"
            )),
        });
    }
    if inputs.observations.is_empty() {
        return Ok(CertOutcome::Pending {
            reason: PendingReason::NoMetrics,
        });
    }
    if !inputs.bounded_domain
        && inputs
            .observations
            .iter()
            .any(|o| matches!(o.statistic, MetricStatistic::NormalizedWidth))
    {
        return Ok(CertOutcome::Pending {
            reason: PendingReason::UnsupportedDomain(
                "NormalizedWidth requires a bounded study domain".to_owned(),
            ),
        });
    }
    if effective_alpha <= Ratio::ZERO || effective_alpha >= Ratio::ONE {
        return Err(r110("forecast.calcert.alpha_range"));
    }

    let m = inputs.observations.len();
    let design_dig = inputs.design.digest(m, inputs.repeated_looks.max(1));
    let miss_dig = missingness_digest(inputs);
    let expires_at = compute_expires_at(inputs.period, inputs.horizon)?;
    let family_dig = Digest32::derive(
        FORMAT_CALCERT_SCOPE,
        &inputs
            .observations
            .iter()
            .flat_map(|o| o.statistic.digest().0)
            .collect::<Vec<u8>>(),
    );
    let level = Ratio::ONE
        .checked_sub(effective_alpha)
        .ok_or_else(|| r218("forecast.calcert.level"))?;

    let mut cert_metrics = Vec::with_capacity(m);
    for obs in &inputs.observations {
        if obs.total_units == 0 {
            return Ok(CertOutcome::Pending {
                reason: PendingReason::ZeroUnits,
            });
        }
        if obs.missing_units > obs.total_units {
            return Err(r218("forecast.calcert.missing_exceeds_total"));
        }
        let resolved = obs.total_units - obs.missing_units;
        if !obs.resolved_sum.is_finite()
            || obs.resolved_sum < 0.0
            || obs.resolved_sum > (resolved as f64) + 1.0e-9
        {
            return Err(r218("forecast.calcert.resolved_sum_bounds"));
        }
        let n_f = obs.total_units as f64;
        let low_mean = obs.resolved_sum / n_f;
        let high_mean = (obs.resolved_sum + (obs.missing_units as f64)) / n_f;
        let r = hoeffding_radius(obs.total_units, m, effective_alpha)?;
        let unit = ends_unit(obs.acceptable);
        let (reg_lo, reg_hi) = outward_exact_bounds(low_mean - r, high_mean + r, unit);
        let reg_ends = IntervalEnds::Closed {
            lo: reg_lo,
            hi: reg_hi,
        };
        let metric_dig = obs.statistic.digest();
        if !region_within_acceptable(reg_ends, obs.acceptable)? {
            return Ok(CertOutcome::NotWithinTolerance { metric: metric_dig });
        }
        let region = ClaimInterval::new(
            reg_ends,
            IntervalKind::Confidence,
            Some(level),
            IntervalMetadata {
                target: obs.target,
                population: inputs.population,
                horizon: inputs.horizon,
                conditioning: obs.conditioning,
                method: design_dig,
                scope: IntervalScope::Simultaneous { family: family_dig },
            },
            unit,
        )
        .map_err(|_| r218("forecast.calcert.region_build"))?;

        cert_metrics.push(CalibrationMetric {
            metric: metric_dig,
            acceptable: obs.acceptable,
            region,
        });
    }

    Ok(CertOutcome::Issued(Box::new(CalibrationCertificate {
        study: inputs.study,
        segment: inputs.segment.clone(),
        anchor: inputs.anchor.clone(),
        population: inputs.population,
        missingness: miss_dig,
        design: design_dig,
        period: inputs.period,
        horizon: inputs.horizon,
        expires_at,
        alpha: effective_alpha,
        metrics: cert_metrics,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::CorrectionTag;
    use fforest_core::ids::{LaneId, MethodEditionId, RegionId};
    use fforest_core::time::Days;
    use fforest_core::units::{BasisSet, FamilyKind, MeasurandId, QuantityKind};

    fn ts(days: i64) -> ForestTime {
        ForestTime::from_micros(days * 86_400_000_000)
    }

    fn q(num_millionths: i128) -> ExactQty {
        ExactQty::new(num_millionths, 6, MeasUnit(0))
    }

    fn band(lo_pct: i128, hi_pct: i128) -> IntervalEnds {
        IntervalEnds::Closed {
            lo: ExactQty::new(lo_pct, 2, MeasUnit(0)),
            hi: ExactQty::new(hi_pct, 2, MeasUnit(0)),
        }
    }

    fn sample_segment() -> SegmentKey {
        SegmentKey {
            family: FamilyKind::World,
            estimand: MeasurandId::new(
                QuantityKind::Price,
                MethodEditionId::new("ttpt-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
            lane: LaneId::new("ttpt.pine_saw").unwrap(),
            region: RegionId::new("us-south").unwrap(),
            horizon: Days(90),
            procedure: Digest32([0x44; 32]),
            correction: CorrectionTag::Raw,
        }
    }

    fn base_inputs(obs: Vec<MetricObservation>) -> CertInputs {
        CertInputs {
            study: StudyId(Digest32([0x11; 32])),
            purpose: StudyPurpose::Calibration,
            regime: TestRegime::FixedN,
            segment: sample_segment(),
            anchor: Anchor::new(vec![]).unwrap(),
            population: Digest32([0x22; 32]),
            period: TimeInterval::new(ts(0), ts(365)).unwrap(),
            horizon: TimeInterval::new(ts(365), ts(455)).unwrap(),
            alpha: Ratio::new(1, 20).unwrap(),
            design: CertDesign::HoeffdingFixedN {
                looks_allocated: None,
            },
            missingness_rule: MissingnessRule::WorstCaseBounds,
            bounded_domain: true,
            repeated_looks: 1,
            observations: obs,
        }
    }

    fn cov_obs(total: u64, missing: u64, covered: f64) -> MetricObservation {
        MetricObservation {
            statistic: MetricStatistic::Coverage {
                level: Ratio::new(4, 5).unwrap(),
            },
            acceptable: band(75, 85),
            total_units: total,
            missing_units: missing,
            resolved_sum: covered,
            target: Digest32([0xA1; 32]),
            conditioning: Digest32([0xB1; 32]),
        }
    }

    fn width_obs(total: u64, missing: u64, width_sum: f64) -> MetricObservation {
        MetricObservation {
            statistic: MetricStatistic::NormalizedWidth,
            acceptable: band(10, 40),
            total_units: total,
            missing_units: missing,
            resolved_sum: width_sum,
            target: Digest32([0xA2; 32]),
            conditioning: Digest32([0xB2; 32]),
        }
    }

    fn subgroup_obs(total: u64, missing: u64, covered: f64) -> MetricObservation {
        MetricObservation {
            statistic: MetricStatistic::SubgroupCoverage {
                level: Ratio::new(4, 5).unwrap(),
                subgroup: "coastal-plain".to_owned(),
            },
            acceptable: band(75, 85),
            total_units: total,
            missing_units: missing,
            resolved_sum: covered,
            target: Digest32([0xA3; 32]),
            conditioning: Digest32([0xB3; 32]),
        }
    }

    #[test]
    fn hoeffding_radius_kats() {
        let a = Ratio::new(1, 20).unwrap();
        assert!((hoeffding_radius(24, 2, a).unwrap() - 0.302_146).abs() < 1e-6);
        assert!((hoeffding_radius(34, 2, a).unwrap() - 0.253_853).abs() < 1e-6);
        assert!((hoeffding_radius(877, 2, a).unwrap() - 0.049_983).abs() < 1e-6);
        assert!((hoeffding_radius(2000, 2, a).unwrap() - 0.033_098).abs() < 1e-6);
    }

    #[test]
    fn calcert_positive_stable() {
        // Positive fixture: n=2000, 20 missing, 1584 covered -> low=0.792, high=0.802,
        // region [0.758901, 0.835099] subset [0.75, 0.85]; width mean ~0.25 inside [0.10, 0.40].
        let inp = base_inputs(vec![cov_obs(2000, 20, 1584.0), width_obs(2000, 20, 495.0)]);
        let CertOutcome::Issued(cert) = evaluate(&inp).unwrap() else {
            panic!("positive fixture must issue certificate");
        };
        assert_eq!(cert.metrics.len(), 2);
        assert_eq!(cert.expires_at, ts(455));
    }

    #[test]
    fn calcert_undercoverage() {
        // Under fixture: 1148 covered -> region [0.540901, 0.617099] outside [0.75, 0.85].
        let inp = base_inputs(vec![cov_obs(2000, 20, 1148.0), width_obs(2000, 20, 495.0)]);
        assert_eq!(
            evaluate(&inp).unwrap(),
            CertOutcome::NotWithinTolerance {
                metric: MetricStatistic::Coverage {
                    level: Ratio::new(4, 5).unwrap()
                }
                .digest()
            }
        );
    }

    #[test]
    fn calcert_quiet_short_path() {
        // Short quiet path: n=24, r=0.302146 -> region wider than [0.75, 0.85] -> no certificate.
        let inp = base_inputs(vec![cov_obs(24, 0, 19.0), width_obs(24, 0, 6.0)]);
        assert_eq!(
            evaluate(&inp).unwrap(),
            CertOutcome::NotWithinTolerance {
                metric: MetricStatistic::Coverage {
                    level: Ratio::new(4, 5).unwrap()
                }
                .digest()
            }
        );
    }

    #[test]
    fn calcert_excess_width() {
        // Over-coverage (0.97) with NormalizedWidth outside [0.10, 0.40].
        let mut cov = cov_obs(2000, 0, 1940.0);
        cov.acceptable = band(75, 100);
        let inp = base_inputs(vec![cov, width_obs(2000, 0, 1500.0)]);
        assert_eq!(
            evaluate(&inp).unwrap(),
            CertOutcome::NotWithinTolerance {
                metric: MetricStatistic::NormalizedWidth.digest()
            }
        );
    }

    #[test]
    fn calcert_subgroup_hidden() {
        // Marginal coverage inside [0.75, 0.85], subgroup coverage outside [0.75, 0.85].
        let inp = base_inputs(vec![
            cov_obs(2000, 20, 1584.0),
            subgroup_obs(2000, 20, 1100.0),
        ]);
        assert_eq!(
            evaluate(&inp).unwrap(),
            CertOutcome::NotWithinTolerance {
                metric: MetricStatistic::SubgroupCoverage {
                    level: Ratio::new(4, 5).unwrap(),
                    subgroup: "coastal-plain".to_owned(),
                }
                .digest()
            }
        );
    }

    #[test]
    fn calcert_missing_worst_case() {
        // n=2000, 100 missing, 1540 covered -> naive mean imputation (1540/1900 = 0.8105) would
        // sit well inside [0.75, 0.85], but worst-case high = 1640/2000 = 0.820 + 0.0331 = 0.8531 > 0.85!
        let inp = base_inputs(vec![cov_obs(2000, 100, 1540.0), width_obs(2000, 0, 500.0)]);
        assert_eq!(
            evaluate(&inp).unwrap(),
            CertOutcome::NotWithinTolerance {
                metric: MetricStatistic::Coverage {
                    level: Ratio::new(4, 5).unwrap()
                }
                .digest()
            }
        );
    }

    #[test]
    fn calcert_unsupported_method_pending() {
        let mut inp = base_inputs(vec![cov_obs(2000, 20, 1584.0), width_obs(2000, 20, 495.0)]);
        inp.design = CertDesign::UnsupportedMethod {
            name: "bootstrap-percentile".to_owned(),
        };
        assert!(matches!(
            evaluate(&inp).unwrap(),
            CertOutcome::Pending {
                reason: PendingReason::UnsupportedMethod(_)
            }
        ));

        let mut inp2 = base_inputs(vec![cov_obs(2000, 20, 1584.0), width_obs(2000, 20, 495.0)]);
        inp2.missingness_rule = MissingnessRule::Unsupported("drop-missing".to_owned());
        assert!(matches!(
            evaluate(&inp2).unwrap(),
            CertOutcome::Pending {
                reason: PendingReason::UnsupportedMissingness(_)
            }
        ));
    }

    #[test]
    fn calcert_golden() {
        let inp = base_inputs(vec![cov_obs(2000, 20, 1584.0), width_obs(2000, 20, 495.0)]);
        let CertOutcome::Issued(cert) = evaluate(&inp).unwrap() else {
            panic!("must issue");
        };
        let bytes = encode(&cert).unwrap();
        let decoded = decode(&bytes).unwrap();
        assert_eq!(decoded, *cert);
        let d1 = cert_digest(&cert).unwrap();
        assert_eq!(d1, Digest32::derive(FORMAT_CALCERT, &bytes));

        // Changing population or missingness changes the digest.
        let mut cert_pop = (*cert).clone();
        cert_pop.population = Digest32([0x99; 32]);
        assert_ne!(cert_digest(&cert_pop).unwrap(), d1);

        let mut cert_miss = (*cert).clone();
        cert_miss.missingness = Digest32([0x88; 32]);
        assert_ne!(cert_digest(&cert_miss).unwrap(), d1);
    }

    #[test]
    fn calcert_metric_digest_and_scope() {
        let m_cov = MetricStatistic::Coverage {
            level: Ratio::new(4, 5).unwrap(),
        };
        let m_wid = MetricStatistic::NormalizedWidth;
        assert_eq!(
            m_cov.digest(),
            Digest32::derive(
                FORMAT_CALCERT_METRIC,
                &canonical::encode(&m_cov.to_value()).unwrap()
            )
        );
        let inp = base_inputs(vec![cov_obs(2000, 20, 1584.0), width_obs(2000, 20, 495.0)]);
        let CertOutcome::Issued(cert) = evaluate(&inp).unwrap() else {
            panic!("must issue");
        };
        let scope = cal_cert_scope(&cert).unwrap();
        let expected = CalCertScope::compute_interval(
            cert.horizon,
            &[m_wid.digest(), m_cov.digest()],
            cert.population,
            segment_digest(&cert.segment).unwrap(),
        );
        assert_eq!(scope, expected, "CalCertScope sorts metrics ascending");
    }

    #[test]
    fn calcert_closed_ends_inclusive() {
        let ends = IntervalEnds::Closed {
            lo: q(750_000),
            hi: q(850_000),
        };
        assert!(region_within_acceptable(ends, band(75, 85)).unwrap());
        let outside = IntervalEnds::Closed {
            lo: q(749_999),
            hi: q(850_000),
        };
        assert!(!region_within_acceptable(outside, band(75, 85)).unwrap());
    }

    #[test]
    fn calcert_expires_at() {
        let p = TimeInterval::new(ts(100), ts(200)).unwrap();
        let h = TimeInterval::new(ts(200), ts(290)).unwrap();
        assert_eq!(compute_expires_at(p, h).unwrap(), ts(290));
    }

    #[test]
    fn calcert_validation_only_study_181() {
        // ValidationOnly refuses 181 (exit 3) BEFORE reading any score (even with invalid/empty obs!).
        let mut inp = base_inputs(vec![]);
        inp.purpose = StudyPurpose::ValidationOnly;
        let err = evaluate(&inp).unwrap_err();
        assert_eq!(err.exit().0, 3);
        assert!(err.where_().as_str().contains("ref181"));

        // Same positive observations with Calibration purpose issues cleanly.
        let ok_inp = base_inputs(vec![cov_obs(2000, 20, 1584.0), width_obs(2000, 20, 495.0)]);
        assert!(matches!(evaluate(&ok_inp).unwrap(), CertOutcome::Issued(_)));
    }

    #[test]
    fn fixed_n_cert_on_anytime_study_230() {
        // Fixed-n Hoeffding over 4 repeated looks of an AnytimeValid study with no alpha allocation refuses 230!
        let mut inp = base_inputs(vec![cov_obs(2000, 20, 1584.0), width_obs(2000, 20, 495.0)]);
        inp.regime = TestRegime::AnytimeValid;
        inp.repeated_looks = 4;
        inp.design = CertDesign::HoeffdingFixedN {
            looks_allocated: None,
        };
        let err = evaluate(&inp).unwrap_err();
        assert_eq!(err.code(), REF_230);
        assert_eq!(err.exit().0, 3);

        // With alpha allocated across the 4 looks (4 looks -> alpha/4), evaluation proceeds cleanly.
        inp.design = CertDesign::HoeffdingFixedN {
            looks_allocated: Some(4),
        };
        assert!(matches!(evaluate(&inp).unwrap(), CertOutcome::Issued(_)));
    }
}
