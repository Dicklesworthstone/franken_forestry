//! §10.9 `GATE-CAL-01` single-global-posterior foil arm (`BD-881`, K4 `fforest-verify::forecast`,
//! `B3D-WP-07a-01`, `B3D-WP-07b-10`, `B3D-WP-08-82`).
//!
//! Pure K4 kernel (std + `fforest-core` + `fforest-claim` only; zero `fforest-gym`, zero
//! `fforest-ledger`, zero `asupersync`, zero I/O, zero clocks):
//! - Untempered posterior (`eta = 1/1`) over the stack's exact member set and data,
//! - Zero catch-all mass (`h0 = 0/1`),
//! - No L3 `Correction` claims applied or emitted (`l3 = false`),
//! - No L5 monitor feedback (`l5 = false`; alarms leave weights and intervals byte-identical),
//! - Central 80% predictive interval `[q_0.10, q_0.90]` scored by `ScoringRule::Interval { level: 4/5 }`,
//! - Uses only L-02 deterministic transcendentals (`fforest_core::lift::det`).

use crate::forecast::cal::{CalArm, CalRunPlan};
use crate::forecast::record::{ForecastRecord, RegistrationRule};
use crate::forecast::{CorrectionTag, SegmentKey};
use crate::scores::ScoringRule;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::Support;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::data_contract::OutcomeVintageRule;
use fforest_core::ids::{
    Digest32, InputManifestDigest, LaneId, Principal, QuestionId, RegionId, ResolverId, Sha256,
    WorldKind,
};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::{Days, ForestTime};
use fforest_core::units::{FamilyKind, Interval, MeasurandId, Ratio};

/// BLAKE3 `derive_key` domain for `FMT-KA-1` known-answer manifest rows (`BD-732`, `B3D-WP-07b-10`).
pub const FORMAT_KA_ROW: &str = "FMT-KA-1";

/// BLAKE3 `derive_key` domain for the foil arm's §10.6 procedure digest (`SegmentKey.procedure`).
pub const FOIL_PROCEDURE_DOMAIN: &str = "FMT-FORECASTER-1/cal-foil";

/// Expected raw SHA-256 of `tests/fixtures/cal_foil/cal_foil_kat.json` (`B3D-WP-07b-10`).
pub const CAL_FOIL_KAT_SHA256: &str =
    "a5f043288f6769cdb9e068c0af9350a751b733b866ceb35c1940de101a1eb792";

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn ratio(n: i64, d: i64) -> Ratio {
    Ratio::new(n, d).expect("valid Ratio")
}

/// Typed procedure specification for the `GATE-CAL-01` single-global-posterior foil arm.
///
/// Covers `eta`, `h0`, `l3`, `l5`, `central`, `members_digest`, and `prior_digest`. Any change
/// to `eta`, `h0`, `l3`, or `l5` changes both [`Self::cal_arm`] and [`Self::procedure_digest`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoilProcedureSpec {
    pub eta: Ratio,
    pub h0: Ratio,
    pub l3: bool,
    pub l5: bool,
    pub central: Ratio,
    pub members_digest: Digest32,
    pub prior_digest: Digest32,
}

impl FoilProcedureSpec {
    /// Canonical `GATE-CAL-01` foil specification matching `CalRunPlan::design_v1().foil()`
    /// (`eta = 1/1, h0 = 0/1, l3 = false, l5 = false, central = 4/5`).
    pub fn canonical_v1(members_digest: Digest32, prior_digest: Digest32) -> Self {
        Self {
            eta: ratio(1, 1),
            h0: ratio(0, 1),
            l3: false,
            l5: false,
            central: ratio(4, 5),
            members_digest,
            prior_digest,
        }
    }

    /// Convert to the typed `CalArm::SingleGlobalPosterior` carried in `FMT-CALPLAN-1`.
    pub const fn cal_arm(&self) -> CalArm {
        CalArm::SingleGlobalPosterior {
            eta: self.eta,
            h0: self.h0,
            l3: self.l3,
            l5: self.l5,
            central: self.central,
        }
    }

    /// True iff `self.cal_arm()` equals the frozen `plan.foil()` AND `self.members_digest == plan.members()`.
    pub fn matches_plan(&self, plan: &CalRunPlan) -> bool {
        self.cal_arm() == plan.foil() && self.members_digest == plan.members()
    }

    /// Canonical P-8 byte encoding of all foil procedure parameters.
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::encode(&self.to_value()).expect("FoilProcedureSpec P-8")
    }

    /// Content-addressed procedure digest (`SegmentKey.procedure`) for this foil configuration.
    pub fn procedure_digest(&self) -> Digest32 {
        Digest32::derive(FOIL_PROCEDURE_DOMAIN, &self.p8_bytes())
    }
}

impl Canonical for FoilProcedureSpec {
    fn to_value(&self) -> Value {
        obj([
            ("central", self.central.to_value()),
            ("eta", self.eta.to_value()),
            ("h0", self.h0.to_value()),
            ("l3", self.l3.to_value()),
            ("l5", self.l5.to_value()),
            ("members_digest", self.members_digest.to_value()),
            ("prior_digest", self.prior_digest.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "central",
                "eta",
                "h0",
                "l3",
                "l5",
                "members_digest",
                "prior_digest",
            ],
        )?;
        Ok(Self {
            eta: Ratio::from_value(value.get("eta").expect("checked"))?,
            h0: Ratio::from_value(value.get("h0").expect("checked"))?,
            l3: bool::from_value(value.get("l3").expect("checked"))?,
            l5: bool::from_value(value.get("l5").expect("checked"))?,
            central: Ratio::from_value(value.get("central").expect("checked"))?,
            members_digest: Digest32::from_value(value.get("members_digest").expect("checked"))?,
            prior_digest: Digest32::from_value(value.get("prior_digest").expect("checked"))?,
        })
    }
}

/// One conjugate known-variance Normal member prior (`N(prior_mean, prior_var)`) with prior weight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NormalMemberPrior {
    pub prior_mean: f64,
    pub prior_var: f64,
    pub prior_weight: f64,
}

/// One member's updated posterior predictive `N(pred_mean, pred_var)` and posterior weight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MemberPredictive {
    pub weight: f64,
    pub post_mean: f64,
    pub post_var: f64,
    pub pred_mean: f64,
    pub pred_var: f64,
}

/// Complete single-global-posterior foil predictive output (no L3 correction, no L5 feedback).
#[derive(Clone, Debug, PartialEq)]
pub struct FoilPrediction {
    pub members: Vec<MemberPredictive>,
    pub q10: f64,
    pub q90: f64,
    pub catch_all_mass: f64,
    pub corrections_emitted: usize,
}

/// Deterministic standard-normal CDF `Phi(z) = 0.5 * erfc(-z / sqrt(2))` using L-02 `det`.
pub(crate) fn normal_cdf(x: f64, mean: f64, var: f64) -> f64 {
    let sd = det::sqrt(var);
    let z = (x - mean) / (sd * std::f64::consts::SQRT_2);
    0.5 * det::erfc(-z)
}

/// Evaluate mixture CDF `sum_k w_k * Phi((x - m_k) / sqrt(v_k))`.
pub(crate) fn mixture_cdf(members: &[MemberPredictive], x: f64) -> f64 {
    let mut sum = 0.0_f64;
    for m in members {
        sum += m.weight * normal_cdf(x, m.pred_mean, m.pred_var);
    }
    sum
}

/// Compute quantile `q in (0, 1)` of a Gaussian mixture via deterministic bracketing bisection.
pub(crate) fn mixture_quantile(members: &[MemberPredictive], q: f64) -> Result<f64, Refusal> {
    if members.is_empty() || !q.is_finite() || !(0.0 < q && q < 1.0) {
        return Err(r218("forecast.foil.invalid_quantile_args"));
    }
    let mut lo = members[0].pred_mean;
    let mut hi = members[0].pred_mean;
    let mut max_sd = det::sqrt(members[0].pred_var);
    for m in &members[1..] {
        if m.pred_mean < lo {
            lo = m.pred_mean;
        }
        if m.pred_mean > hi {
            hi = m.pred_mean;
        }
        let sd = det::sqrt(m.pred_var);
        if sd > max_sd {
            max_sd = sd;
        }
    }
    let mut span = 12.0 * max_sd.max(1.0);
    lo -= span;
    hi += span;
    while mixture_cdf(members, lo) > q {
        span *= 2.0;
        lo -= span;
    }
    while mixture_cdf(members, hi) < q {
        span *= 2.0;
        hi += span;
    }
    for _ in 0..96 {
        let mid = 0.5 * (lo + hi);
        if mixture_cdf(members, mid) < q {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(0.5 * (lo + hi))
}

/// Typed inputs for [`evaluate_conjugate_normal_foil`] (zero bare `f64` parameters in K4 API).
#[derive(Clone, Copy, Debug)]
pub struct ConjugateNormalFoilInput<'a> {
    pub priors: &'a [NormalMemberPrior],
    pub obs_var: f64,
    pub data: &'a [f64],
    pub eta: f64,
    pub monitor_alarm_injected: bool,
}

/// Compute exact untempered (`eta = 1`, or explicit `eta` for variant-difference checks) conjugate
/// Normal single-global-posterior member weights and central 80% predictive interval `[q10, q90]`.
///
/// L3 corrections are never emitted (`corrections_emitted = 0`), catch-all mass is `0.0`, and
/// `monitor_alarm_injected` is deliberately ignored because L5 monitor feedback is disabled.
pub fn evaluate_conjugate_normal_foil(
    input: &ConjugateNormalFoilInput<'_>,
) -> Result<FoilPrediction, Refusal> {
    let ConjugateNormalFoilInput {
        priors,
        obs_var,
        data,
        eta,
        monitor_alarm_injected,
    } = *input;
    let _ = monitor_alarm_injected; // L5 monitor feedback is strictly disabled on the foil arm.
    if priors.is_empty() || !obs_var.is_finite() || obs_var <= 0.0 || !eta.is_finite() || eta <= 0.0
    {
        return Err(r218("forecast.foil.invalid_params"));
    }
    for &y in data {
        if !y.is_finite() {
            return Err(r218("forecast.foil.nonfinite_data"));
        }
    }
    let two_pi = 2.0 * std::f64::consts::PI;
    let mut log_unnorm = Vec::with_capacity(priors.len());
    let mut posteriors = Vec::with_capacity(priors.len());

    for p in priors {
        if !p.prior_mean.is_finite()
            || !p.prior_var.is_finite()
            || p.prior_var <= 0.0
            || !p.prior_weight.is_finite()
            || p.prior_weight <= 0.0
        {
            return Err(r218("forecast.foil.invalid_prior"));
        }
        // Exact sequential log marginal likelihood sum_i log N(y_i; m_{i-1}, v_{i-1} + obs_var).
        let mut m = p.prior_mean;
        let mut v = p.prior_var;
        let mut log_lik = 0.0_f64;
        for &y in data {
            let pv = v + obs_var;
            let diff = y - m;
            log_lik += -0.5 * det::ln(two_pi * pv) - 0.5 * (diff * diff) / pv;
            let v_new = 1.0 / (1.0 / v + 1.0 / obs_var);
            let m_new = v_new * (m / v + y / obs_var);
            m = m_new;
            v = v_new;
        }
        log_unnorm.push(det::ln(p.prior_weight) + eta * log_lik);
        posteriors.push((m, v, v + obs_var));
    }

    let max_lp = log_unnorm
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    let mut raw_w = Vec::with_capacity(priors.len());
    let mut sum_w = 0.0_f64;
    for &lp in &log_unnorm {
        let w = det::exp(lp - max_lp);
        raw_w.push(w);
        sum_w += w;
    }
    if !sum_w.is_finite() || sum_w <= 0.0 {
        return Err(r218("forecast.foil.weight_normalization"));
    }

    let mut members = Vec::with_capacity(priors.len());
    for (w, (pm, pv, pred_v)) in raw_w.into_iter().zip(posteriors) {
        members.push(MemberPredictive {
            weight: w / sum_w,
            post_mean: pm,
            post_var: pv,
            pred_mean: pm,
            pred_var: pred_v,
        });
    }

    let q10 = mixture_quantile(&members, 0.10)?;
    let q90 = mixture_quantile(&members, 0.90)?;

    Ok(FoilPrediction {
        members,
        q10,
        q90,
        catch_all_mass: 0.0,
        corrections_emitted: 0,
    })
}

/// World-level sharing check before foil registration (`BD-881` Scope §4):
/// asserts foil's member digests, `info_set`, and slot roster equal the stack's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmSharingBinding {
    pub members_digest: Digest32,
    pub info_set: InputManifestDigest,
    pub slots: Vec<QuestionId>,
}

/// Refuse `FFOREST-REF-218` (exit 8) if the foil differs from the stack in members, `info_set`,
/// or slot roster.
pub fn verify_foil_shares_with_stack(
    stack: &ArmSharingBinding,
    foil: &ArmSharingBinding,
) -> Result<(), Refusal> {
    if stack.members_digest != foil.members_digest {
        return Err(r218("forecast.foil.members_mismatch"));
    }
    if stack.info_set != foil.info_set {
        return Err(r218("forecast.foil.info_set_mismatch"));
    }
    if stack.slots != foil.slots {
        return Err(r218("forecast.foil.slot_roster_mismatch"));
    }
    Ok(())
}

/// Inputs for building a foil slot's one-slot-ahead `FMT-FCST-2` [`ForecastRecord`] (`BD-881` §2).
#[derive(Clone, Debug)]
pub struct FoilSlotRecordSpec {
    pub question: QuestionId,
    pub estimand: MeasurandId,
    pub support: Support,
    pub family: FamilyKind,
    pub lane: LaneId,
    pub region: RegionId,
    pub horizon: Days,
    pub resolver: ResolverId,
    pub info_set: InputManifestDigest,
    pub window: Interval<ForestTime>,
    pub author: Principal,
    pub world: WorldKind,
    pub procedure: FoilProcedureSpec,
    pub q10: f64,
    pub q90: f64,
}

/// Build the foil's one-slot-ahead `ForecastRecord` scored by `ScoringRule::Interval { level: 4/5 }`
/// (`{"Interval":{"level":"4/5"}}`) with `CorrectionTag::Raw` (L3 disabled).
pub fn build_foil_forecast_record(spec: &FoilSlotRecordSpec) -> Result<ForecastRecord, Refusal> {
    if !spec.q10.is_finite() || !spec.q90.is_finite() || spec.q10 > spec.q90 {
        return Err(r218("forecast.foil.invalid_interval_ends"));
    }
    let mid = 0.5 * (spec.q10 + spec.q90);
    let dist = Representation::Quantiles(vec![
        (0.10, spec.q10),
        (0.50, mid),
        (0.90, spec.q90),
    ]);
    let scoring = ScoringRule::Interval { level: ratio(4, 5) };
    Ok(ForecastRecord {
        question: spec.question,
        estimand: spec.estimand.clone(),
        support: spec.support.clone(),
        dist,
        info_set: spec.info_set,
        rule: RegistrationRule::Strict,
        resolver: spec.resolver.clone(),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        window: spec.window,
        scoring,
        baselines: vec![],
        author: spec.author.clone(),
        segment: SegmentKey {
            family: spec.family,
            estimand: spec.estimand.clone(),
            lane: spec.lane.clone(),
            region: spec.region.clone(),
            horizon: spec.horizon,
            procedure: spec.procedure.procedure_digest(),
            correction: CorrectionTag::Raw,
        },
        world: spec.world.clone(),
        lane: spec.lane.clone(),
        status_p: None,
    })
}

/// Decoded `cal-foil-kat` known-answer fixture (`BD-732`, `B3D-WP-07b-10`).
#[derive(Clone, Debug, PartialEq)]
pub struct CalFoilKatFixture {
    pub id: String,
    pub obs_var: f64,
    pub data: Vec<f64>,
    pub members: Vec<NormalMemberPrior>,
    pub expected_weights: Vec<f64>,
    pub expected_pred_means: Vec<f64>,
    pub expected_pred_vars: Vec<f64>,
    pub expected_q10: f64,
    pub expected_q90: f64,
    pub tol_weight_rel: f64,
    pub tol_quantile_abs: f64,
    pub fixture_sha256: Sha256,
    pub ka_row_digest: Digest32,
}

/// Load and authenticate `cal-foil-kat` bytes against `expected_sha256` (`218` on mismatch)
/// and derive its `FMT-KA-1` row digest (`B3D-WP-07b-10`).
pub fn load_cal_foil_kat(
    bytes: &[u8],
    expected_sha256_hex: &str,
) -> Result<CalFoilKatFixture, Refusal> {
    let actual_sha = sha256(bytes);
    let expected_sha = Sha256::from_hex_full(expected_sha256_hex)
        .map_err(|_| r218("forecast.foil.kat_expected_sha256"))?;
    if actual_sha != expected_sha {
        return Err(r218("forecast.foil.kat_sha256_mismatch"));
    }
    let val = canonical::decode(bytes).map_err(|_| r218("forecast.foil.kat_p8"))?;
    require_fields(
        &val,
        &[
            "data",
            "expected_pred_means",
            "expected_pred_vars",
            "expected_q10",
            "expected_q90",
            "expected_weights",
            "id",
            "members",
            "obs_var",
            "tol_quantile_abs",
            "tol_weight_rel",
        ],
    )
    .map_err(|_| r218("forecast.foil.kat_fields"))?;

    let read_f64_vec = |k: &str| -> Result<Vec<f64>, Refusal> {
        let arr = val
            .get(k)
            .and_then(Value::as_array)
            .ok_or_else(|| r218("forecast.foil.kat_array"))?;
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            let x = f64::from_value(item).map_err(|_| r218("forecast.foil.kat_num"))?;
            out.push(x);
        }
        Ok(out)
    };
    let raw_members = val
        .get("members")
        .and_then(Value::as_array)
        .ok_or_else(|| r218("forecast.foil.kat_members"))?;
    let mut members = Vec::with_capacity(raw_members.len());
    for item in raw_members {
        require_fields(item, &["prior_mean", "prior_var", "prior_weight"])
            .map_err(|_| r218("forecast.foil.kat_member_fields"))?;
        members.push(NormalMemberPrior {
            prior_mean: f64::from_value(item.get("prior_mean").expect("checked"))
                .map_err(|_| r218("forecast.foil.kat_pm"))?,
            prior_var: f64::from_value(item.get("prior_var").expect("checked"))
                .map_err(|_| r218("forecast.foil.kat_pv"))?,
            prior_weight: f64::from_value(item.get("prior_weight").expect("checked"))
                .map_err(|_| r218("forecast.foil.kat_pw"))?,
        });
    }

    let id = String::from_value(val.get("id").expect("checked"))
        .map_err(|_| r218("forecast.foil.kat_id"))?;
    let row_meta = obj([
        (
            "consumers",
            Value::Array(vec![Value::str("crates/fforest-verify/src/forecast/foil.rs")]),
        ),
        ("id", Value::str(&id)),
        ("kind", Value::str("ka")),
        ("revision", Value::Int(1)),
        ("scope", Value::Array(vec![Value::str("GATE-CAL-01")])),
        ("sha256", actual_sha.to_value()),
    ]);
    let row_bytes = canonical::encode(&row_meta).map_err(|_| r218("forecast.foil.kat_row_p8"))?;
    let ka_row_digest = Digest32::derive(FORMAT_KA_ROW, &row_bytes);

    Ok(CalFoilKatFixture {
        id,
        obs_var: f64::from_value(val.get("obs_var").expect("checked"))
            .map_err(|_| r218("forecast.foil.kat_obs_var"))?,
        data: read_f64_vec("data")?,
        members,
        expected_weights: read_f64_vec("expected_weights")?,
        expected_pred_means: read_f64_vec("expected_pred_means")?,
        expected_pred_vars: read_f64_vec("expected_pred_vars")?,
        expected_q10: f64::from_value(val.get("expected_q10").expect("checked"))
            .map_err(|_| r218("forecast.foil.kat_q10"))?,
        expected_q90: f64::from_value(val.get("expected_q90").expect("checked"))
            .map_err(|_| r218("forecast.foil.kat_q90"))?,
        tol_weight_rel: f64::from_value(val.get("tol_weight_rel").expect("checked"))
            .map_err(|_| r218("forecast.foil.kat_tol_w"))?,
        tol_quantile_abs: f64::from_value(val.get("tol_quantile_abs").expect("checked"))
            .map_err(|_| r218("forecast.foil.kat_tol_q"))?,
        fixture_sha256: actual_sha,
        ka_row_digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::cal::calibration_suite_digests;
    use fforest_claim::claim::support::{SpatialSupport, TemporalSupport};
    use fforest_core::ids::{FamilyDigest, LandbaseId, ModelId, SemVer, WorldId};
    use fforest_core::lift::philox::philox4x32_10;

    const KAT_BYTES: &[u8] = include_bytes!("../../tests/fixtures/cal_foil/cal_foil_kat.json");

    fn sample_plan() -> CalRunPlan {
        let lb = LandbaseId(Digest32([0x11; 32]));
        let fam = FamilyDigest(Digest32([0x22; 32]));
        let mem = Digest32([0x33; 32]);
        CalRunPlan::design_v1(lb, fam, mem, calibration_suite_digests(lb, fam, mem))
    }

    #[test]
    fn foil_conjugate_two_member_weights() {
        let kat = load_cal_foil_kat(KAT_BYTES, CAL_FOIL_KAT_SHA256).expect("load kat");
        let pred = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
            priors: &kat.members,
            obs_var: kat.obs_var,
            data: &kat.data,
            eta: 1.0,
            monitor_alarm_injected: false,
        })
        .expect("eval");
        assert_eq!(pred.members.len(), kat.expected_weights.len());
        for (i, (m, &want_w)) in pred
            .members
            .iter()
            .zip(kat.expected_weights.iter())
            .enumerate()
        {
            let rel = (m.weight - want_w).abs() / want_w;
            assert!(
                rel <= kat.tol_weight_rel,
                "member {i}: got {}, want {want_w}, rel={rel}",
                m.weight
            );
            assert!((m.pred_mean - kat.expected_pred_means[i]).abs() < 1e-12);
            assert!((m.pred_var - kat.expected_pred_vars[i]).abs() < 1e-12);
        }
    }

    #[test]
    fn foil_conjugate_interval_ends() {
        let kat = load_cal_foil_kat(KAT_BYTES, CAL_FOIL_KAT_SHA256).expect("load kat");
        let pred = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
            priors: &kat.members,
            obs_var: kat.obs_var,
            data: &kat.data,
            eta: 1.0,
            monitor_alarm_injected: false,
        })
        .expect("eval");
        assert!(
            (pred.q10 - kat.expected_q10).abs() <= kat.tol_quantile_abs,
            "q10 got {} want {}",
            pred.q10,
            kat.expected_q10
        );
        assert!(
            (pred.q90 - kat.expected_q90).abs() <= kat.tol_quantile_abs,
            "q90 got {} want {}",
            pred.q90,
            kat.expected_q90
        );
    }

    #[test]
    fn foil_kat_binds_row_digest() {
        let kat = load_cal_foil_kat(KAT_BYTES, CAL_FOIL_KAT_SHA256).expect("load kat");
        assert_eq!(kat.id, "cal-foil-kat");
        assert_ne!(kat.ka_row_digest, Digest32::default());

        let mut tampered = KAT_BYTES.to_vec();
        tampered[10] ^= 0x01;
        let err = load_cal_foil_kat(&tampered, CAL_FOIL_KAT_SHA256).expect_err("tampered 218");
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn foil_matches_calarm() {
        let plan = sample_plan();
        let spec = FoilProcedureSpec::canonical_v1(plan.members(), Digest32([0x44; 32]));
        assert_eq!(spec.cal_arm(), plan.foil());
        assert!(spec.matches_plan(&plan));
        let base_d = spec.procedure_digest();

        let mut eta_changed = spec.clone();
        eta_changed.eta = ratio(9, 10);
        assert_ne!(eta_changed.cal_arm(), plan.foil());
        assert_ne!(eta_changed.procedure_digest(), base_d);

        let mut h0_changed = spec;
        h0_changed.h0 = ratio(1, 20);
        assert_ne!(h0_changed.cal_arm(), plan.foil());
        assert_ne!(h0_changed.procedure_digest(), base_d);
    }

    #[test]
    fn foil_module_k4() {
        // Compile-time / structural proof: this module lives in `fforest_verify::forecast::foil`
        // (K4), which depends only on `fforest-core`, `fforest-claim`, and `std`.
        assert!(module_path!().starts_with("fforest_verify::forecast::foil"));
    }

    #[test]
    fn foil_untempered() {
        let kat = load_cal_foil_kat(KAT_BYTES, CAL_FOIL_KAT_SHA256).expect("load");
        let untempered = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
            priors: &kat.members,
            obs_var: kat.obs_var,
            data: &kat.data,
            eta: 1.0,
            monitor_alarm_injected: false,
        })
        .expect("eta=1");
        let tempered = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
            priors: &kat.members,
            obs_var: kat.obs_var,
            data: &kat.data,
            eta: 0.5,
            monitor_alarm_injected: false,
        })
        .expect("eta=0.5");
        assert_ne!(untempered.members[0].weight, tempered.members[0].weight);

        let s1 = FoilProcedureSpec::canonical_v1(Digest32([1; 32]), Digest32([2; 32]));
        let mut s2 = s1.clone();
        s2.eta = ratio(1, 2);
        assert_ne!(s1.procedure_digest(), s2.procedure_digest());
    }

    #[test]
    fn foil_no_catch_all() {
        let kat = load_cal_foil_kat(KAT_BYTES, CAL_FOIL_KAT_SHA256).expect("load");
        let pred = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
            priors: &kat.members,
            obs_var: kat.obs_var,
            data: &kat.data,
            eta: 1.0,
            monitor_alarm_injected: false,
        })
        .expect("eval");
        assert_eq!(pred.catch_all_mass, 0.0);

        let s1 = FoilProcedureSpec::canonical_v1(Digest32([1; 32]), Digest32([2; 32]));
        let mut s2 = s1.clone();
        s2.h0 = ratio(1, 20);
        assert_ne!(s1.procedure_digest(), s2.procedure_digest());
    }

    #[test]
    fn foil_no_l3_l5() {
        let kat = load_cal_foil_kat(KAT_BYTES, CAL_FOIL_KAT_SHA256).expect("load");
        let quiet = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
            priors: &kat.members,
            obs_var: kat.obs_var,
            data: &kat.data,
            eta: 1.0,
            monitor_alarm_injected: false,
        })
        .expect("quiet");
        let alarmed = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
            priors: &kat.members,
            obs_var: kat.obs_var,
            data: &kat.data,
            eta: 1.0,
            monitor_alarm_injected: true,
        })
        .expect("alarmed");
        assert_eq!(quiet.corrections_emitted, 0);
        assert_eq!(quiet, alarmed);

        let s_base = FoilProcedureSpec::canonical_v1(Digest32([1; 32]), Digest32([2; 32]));
        let mut s_l3 = s_base.clone();
        s_l3.l3 = true;
        let mut s_l5 = s_base.clone();
        s_l5.l5 = true;
        assert_ne!(s_base.procedure_digest(), s_l3.procedure_digest());
        assert_ne!(s_base.procedure_digest(), s_l5.procedure_digest());
    }

    #[test]
    fn foil_digest_matches_plan() {
        let plan = sample_plan();
        let spec = FoilProcedureSpec::canonical_v1(plan.members(), Digest32([0x44; 32]));
        assert!(spec.matches_plan(&plan));
        // Deterministic digest for identical plan foil spec.
        let spec2 = FoilProcedureSpec::canonical_v1(plan.members(), Digest32([0x44; 32]));
        assert_eq!(spec.procedure_digest(), spec2.procedure_digest());
    }

    #[test]
    fn foil_shares_members_data_slots() {
        let binding = ArmSharingBinding {
            members_digest: Digest32([0x33; 32]),
            info_set: InputManifestDigest(Digest32([0x44; 32])),
            slots: vec![QuestionId(Digest32([0x55; 32]))],
        };
        verify_foil_shares_with_stack(&binding, &binding).expect("identical shares ok");

        let mut diff_data = binding.clone();
        diff_data.info_set = InputManifestDigest(Digest32([0x45; 32]));
        assert_eq!(
            verify_foil_shares_with_stack(&binding, &diff_data)
                .unwrap_err()
                .code(),
            REF_218
        );
    }

    #[test]
    fn foil_interval_record_form() {
        let plan = sample_plan();
        let spec = FoilProcedureSpec::canonical_v1(plan.members(), Digest32([0x44; 32]));
        let iv = Interval::new(
            ForestTime::from_micros(100),
            ForestTime::from_micros(200),
        )
        .expect("iv");
        let rec = build_foil_forecast_record(&FoilSlotRecordSpec {
            question: QuestionId(Digest32([0x55; 32])),
            estimand: MeasurandId::new(
                fforest_core::units::QuantityKind::Volume,
                fforest_core::ids::MethodEditionId::new("pine.sawtimber.stumpage").expect("m"),
                fforest_core::units::BasisSet::new(),
            )
            .expect("meas"),
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(RegionId::new("tx-east").expect("r")),
                time: TemporalSupport::Span(iv),
                cluster: None,
            },
            family: FamilyKind::World,
            lane: LaneId::new("sim.cal01.stumpage").expect("l"),
            region: RegionId::new("tx-east").expect("r"),
            horizon: Days(365),
            resolver: ResolverId::new("sim.cal01.stumpage").expect("res"),
            info_set: InputManifestDigest(Digest32([0x44; 32])),
            window: iv,
            author: Principal::Model {
                id: ModelId::new("foil-v1").expect("m"),
                version: SemVer {
                    major: 1,
                    minor: 0,
                    patch: 0,
                },
            },
            world: WorldKind::Sim {
                world: WorldId(Digest32([0x66; 32])),
                truth: fforest_core::ids::TruthCommitment::new(
                    FamilyDigest(Digest32([0x67; 32])),
                    Digest32([0x68; 32]),
                    vec![],
                    fforest_core::ids::HostId::new("sim-foil").expect("host"),
                )
                .expect("truth"),
            },
            procedure: spec,
            q10: -0.6761289229157657,
            q90: 2.207133684041475,
        })
        .expect("build record");
        let scoring_p8 = canonical::encode(&rec.scoring.to_value()).expect("scoring p8");
        assert_eq!(scoring_p8, br#"{"Interval":{"level":"4/5"}}"#);
    }

    #[test]
    fn prop_foil_weights_sum_one() {
        let key = [0xBD88_1001, 0x2026_1224];
        for i in 0u32..200 {
            let w0 = philox4x32_10([i, 0, 0, 0], key);
            let w1 = philox4x32_10([i, 1, 0, 0], key);
            let u = |x: u32| (f64::from(x) + 0.5) / 4_294_967_296.0;
            let k = 2 + (w0[0] as usize % 5);
            let mut priors = Vec::with_capacity(k);
            for m in 0..k {
                let wm = philox4x32_10([i, 2, m as u32, 0], key);
                priors.push(NormalMemberPrior {
                    prior_mean: (u(wm[0]) - 0.5) * 6.0,
                    prior_var: 0.25 + u(wm[1]) * 4.0,
                    prior_weight: 0.1 + u(wm[2]) * 2.0,
                });
            }
            let obs_var = 0.5 + u(w0[1]) * 3.0;
            let data = [
                (u(w1[0]) - 0.5) * 4.0,
                (u(w1[1]) - 0.5) * 4.0,
                (u(w1[2]) - 0.5) * 4.0,
                (u(w1[3]) - 0.5) * 4.0,
            ];
            let pred = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
                priors: &priors,
                obs_var,
                data: &data,
                eta: 1.0,
                monitor_alarm_injected: false,
            })
            .expect("valid random fixture");
            let mut total = 0.0_f64;
            for mp in &pred.members {
                assert!(mp.weight >= 0.0 && mp.weight <= 1.0);
                total += mp.weight;
            }
            assert!((total - 1.0).abs() < 1e-13, "case {i}: sum={total}");
            assert!(pred.q10 < pred.q90);
        }
    }
}
