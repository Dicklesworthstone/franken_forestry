//! `BD-886` (§14.8, §17.4, §27.14): `KILL-GROW-COST` M1 evaluation in exact `i128` rationals,
//! `[U]` bucking-rate accounting, `BD-157` stem-set & host matching, `B3D-WP-06b-107` outcome
//! mapping, and `B3D-WP-06b-01` §36.1 unarmed-kill `KillAssessment` + decision-entry exporter.
//!
//! Pure clock-free Layer-T module (no `std::time::Instant` here; timing lives in testpit /
//! probe harnesses per `INV-CX-1`). Reuses `BD-270`'s `validate_decision_entry` and
//! `revalidate_kill_export`.

use std::fs;
use std::path::{Path, PathBuf};

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::evidence_outcome::{EvidenceOutcome, KILL_ASSESSMENT_DOMAIN, KillAssessment};
use fforest_core::ids::{Digest32, GateRecordId, KillId, Principal};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{REF_218, REF_240, Refusal};
use fforest_core::time::CivilDate;

use crate::gates::validate_decision_entry;

/// Exact §27.14 / §14.8 reference constants (`BD-886`).
pub const REF_N_WORLDS: i128 = 475;
pub const REF_CONDITIONS: i128 = 4;
pub const REF_ARMS: i128 = 6;
pub const REF_WORLD_ARMS: i128 = REF_N_WORLDS * REF_CONDITIONS * REF_ARMS; // 11_400
pub const REF_M_TUPLES: i128 = REF_N_WORLDS * REF_CONDITIONS; // 1_900
pub const REF_STANDS: i128 = 2_500;
pub const REF_RECORDS: i128 = 200;
pub const REF_H_MAX: i128 = 43;

/// `t_step = S * R * H_max * c_rec = 21_500_000 * c_rec`.
pub const T_STEP_COEFF: i128 = REF_STANDS * REF_RECORDS * REF_H_MAX; // 21_500_000
/// `t_buck = S * R * 1.5 * (43 / 30) * c_buck = 1_075_000 * c_buck` (`[U]` rate = 1.5/record/30y).
pub const T_BUCK_COEFF: i128 = 1_075_000;
/// `t_table` growth-stepping coefficient: `975 * 200 * 60 = 11_700_000`.
pub const T_TABLE_STEP_COEFF: i128 = 975 * REF_RECORDS * 60;
/// `t_table` price-shared growth-stepping coefficient: `195 * 200 * 60 = 2_340_000`.
pub const T_TABLE_STEP_PRICE_SHARED_COEFF: i128 = 195 * REF_RECORDS * 60;
/// `t_table` bucking coefficient: `975 * 200 * 9 = 1_755_000`.
pub const T_TABLE_BUCK_COEFF: i128 = 975 * REF_RECORDS * 9;

/// Exact unrounded `W_request` cap: `2 * 49_020 = 98_040 core-s` (`27.2333... core-h`, §27.20).
pub const CAP_EXACT_CORE_S: i128 = 98_040;
/// Printed rounded 27.23 core-h cap in core-s (`27.23 * 3600 = 98_028`), kept only to assert
/// distinction in tests (`BD-886`).
pub const CAP_PRINTED_27_23_CORE_S: i128 = 98_028;

/// `[U]` label required on the 1.5 buckings/record per 30 y rate (`B3D-WP-06b-14 (3)`).
pub const BUCKING_RATE_U_LABEL: &str = "1.5 buckings/record per 30 y [U]";

/// Required `reentry` string when the M0 `BD-157` `c_rec` record is absent (`B3D-WP-06b-107`).
pub const MISSING_CREC_REENTRY: &str = "c_rec record filed";

/// Required fallback disposition when `KILL-GROW-COST` fires (`B3D-WP-06b-14 (4)`).
pub const FIRED_DISPOSITION_TEXT: &str =
    "diameter-class compression (H-B2-C) for confirmation worlds, keeping tree lists at stand tier and for bucking";

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_240(locator: &str) -> Refusal {
    Refusal::at(REF_240, locator).expect("registered REF_240")
}

// ----------------------------------------------------------------------------- Exact i128 rational

/// Overflow-safe exact rational `num / den` (`den > 0`, reduced by GCD).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExactRat {
    pub num: i128,
    pub den: i128,
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl ExactRat {
    pub fn new(num: i128, den: i128) -> Result<Self, Refusal> {
        if den == 0 {
            return Err(ref_218("gates.kill_grow_cost.rat.zero_den"));
        }
        let (n, d) = if den < 0 { (-num, -den) } else { (num, den) };
        let g = gcd_u128(n.unsigned_abs(), d.unsigned_abs()) as i128;
        Ok(Self {
            num: n / g,
            den: d / g,
        })
    }

    pub const fn from_int(n: i128) -> Self {
        Self { num: n, den: 1 }
    }

    /// Seconds from exact integer nanoseconds (`ns / 10^9`).
    pub fn from_nanos(ns: i128) -> Self {
        Self::new(ns, 1_000_000_000).expect("1e9 != 0")
    }

    /// Seconds from exact integer picoseconds (`ps / 10^12`).
    pub fn from_picos(ps: i128) -> Self {
        Self::new(ps, 1_000_000_000_000).expect("1e12 != 0")
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, Refusal> {
        let num = self
            .num
            .checked_mul(rhs.den)
            .and_then(|a| rhs.num.checked_mul(self.den).and_then(|b| a.checked_add(b)))
            .ok_or_else(|| ref_218("gates.kill_grow_cost.rat.add_overflow"))?;
        let den = self
            .den
            .checked_mul(rhs.den)
            .ok_or_else(|| ref_218("gates.kill_grow_cost.rat.add_den_overflow"))?;
        Self::new(num, den)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, Refusal> {
        self.checked_add(Self {
            num: -rhs.num,
            den: rhs.den,
        })
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, Refusal> {
        let g1 = gcd_u128(self.num.unsigned_abs(), rhs.den.unsigned_abs()) as i128;
        let g2 = gcd_u128(rhs.num.unsigned_abs(), self.den.unsigned_abs()) as i128;
        let num = (self.num / g1)
            .checked_mul(rhs.num / g2)
            .ok_or_else(|| ref_218("gates.kill_grow_cost.rat.mul_overflow"))?;
        let den = (self.den / g2)
            .checked_mul(rhs.den / g1)
            .ok_or_else(|| ref_218("gates.kill_grow_cost.rat.mul_den_overflow"))?;
        Self::new(num, den)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, Refusal> {
        if rhs.num == 0 {
            return Err(ref_218("gates.kill_grow_cost.rat.div_zero"));
        }
        self.checked_mul(Self {
            num: rhs.den,
            den: rhs.num,
        })
    }

    pub fn gt(self, rhs: Self) -> bool {
        self.num * rhs.den > rhs.num * self.den
    }

    pub fn to_f64(self) -> f64 {
        (self.num as f64) / (self.den as f64)
    }

    /// Format as `"num/den"` exact rational string.
    pub fn to_rat_string(self) -> String {
        format!("{}/{}", self.num, self.den)
    }

    /// Half-up decimal formatting to `dp` fractional digits (exact on non-negative rationals).
    pub fn format_decimal(self, dp: u32) -> String {
        let neg = self.num < 0;
        let num = self.num.unsigned_abs();
        let den = self.den.unsigned_abs();
        let scale = 10u128.pow(dp);
        let scaled = (num * scale + den / 2) / den;
        let whole = scaled / scale;
        let frac = scaled % scale;
        let sign = if neg && scaled != 0 { "-" } else { "" };
        if dp == 0 {
            format!("{sign}{whole}")
        } else {
            format!("{sign}{whole}.{frac:0width$}", width = dp as usize)
        }
    }
}

// ----------------------------------------------------------------------------- Exact formulas

/// Exact §14.4 `t_step = 21_500_000 * c_rec` core-s.
pub fn t_step_core_s(c_rec_s: ExactRat) -> Result<ExactRat, Refusal> {
    c_rec_s.checked_mul(ExactRat::from_int(T_STEP_COEFF))
}

/// Exact §14.4 `t_buck = 1_075_000 * c_buck` core-s (`[U]` rate: 1.5 buckings/record/30 y at H=43).
pub fn t_buck_core_s(c_buck_s: ExactRat) -> Result<ExactRat, Refusal> {
    c_buck_s.checked_mul(ExactRat::from_int(T_BUCK_COEFF))
}

/// Exact §14.4 `t_table` core-s over the 975-cell V_cont grid (unshared or price-shared stepping).
pub fn t_table_core_s(
    c_rec_s: ExactRat,
    c_buck_s: ExactRat,
    price_shared_stepping: bool,
) -> Result<ExactRat, Refusal> {
    let step_coeff = if price_shared_stepping {
        T_TABLE_STEP_PRICE_SHARED_COEFF
    } else {
        T_TABLE_STEP_COEFF
    };
    let step_term = c_rec_s.checked_mul(ExactRat::from_int(step_coeff))?;
    let buck_term = c_buck_s.checked_mul(ExactRat::from_int(T_TABLE_BUCK_COEFF))?;
    step_term.checked_add(buck_term)
}

/// Exact §27.14 `W_request` in core-s at `n = 475` (`world_arms = 11,400`, `M = 1,900`,
/// `t_score = t_fixed = 0`) with overhead fraction `d` (e.g. `1/10` or `1/20`).
pub fn w_request_core_s(
    c_rec_s: ExactRat,
    c_buck_s: ExactRat,
    d: ExactRat,
    t_table_override_s: Option<ExactRat>,
) -> Result<ExactRat, Refusal> {
    let t_step = t_step_core_s(c_rec_s)?;
    let t_buck = t_buck_core_s(c_buck_s)?;
    let t_table = match t_table_override_s {
        Some(t) => t,
        None => t_table_core_s(c_rec_s, c_buck_s, false)?,
    };
    let one_plus_d = ExactRat::from_int(1).checked_add(d)?;
    let arms_term = t_step
        .checked_add(t_buck)?
        .checked_mul(ExactRat::from_int(REF_WORLD_ARMS))?
        .checked_mul(one_plus_d)?;
    let table_term = t_table.checked_mul(ExactRat::from_int(REF_M_TUPLES))?;
    arms_term.checked_add(table_term)
}

/// Exact `c_rec` firing cutoff in nanoseconds for a given `c_buck_s`, overhead `d`, and cap in
/// core-s (`CAP_EXACT_CORE_S = 98_040`, or `CAP_PRINTED_27_23_CORE_S = 98_028` for comparison).
pub fn c_rec_cutoff_ns(
    c_buck_s: ExactRat,
    d: ExactRat,
    cap_core_s: i128,
) -> Result<ExactRat, Refusal> {
    let one_plus_d = ExactRat::from_int(1).checked_add(d)?;
    let rec_coeff = ExactRat::from_int(REF_WORLD_ARMS * T_STEP_COEFF)
        .checked_mul(one_plus_d)?
        .checked_add(ExactRat::from_int(REF_M_TUPLES * T_TABLE_STEP_COEFF))?;
    let buck_coeff = ExactRat::from_int(REF_WORLD_ARMS * T_BUCK_COEFF)
        .checked_mul(one_plus_d)?
        .checked_add(ExactRat::from_int(REF_M_TUPLES * T_TABLE_BUCK_COEFF))?;
    let rem = ExactRat::from_int(cap_core_s).checked_sub(buck_coeff.checked_mul(c_buck_s)?)?;
    let cutoff_s = rem.checked_div(rec_coeff)?;
    cutoff_s.checked_mul(ExactRat::from_int(1_000_000_000))
}

/// Exact evaluation summary for `KILL-GROW-COST` M1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostEvaluation {
    pub c_rec_s: ExactRat,
    pub c_buck_s: ExactRat,
    pub d: ExactRat,
    pub t_step_s: ExactRat,
    pub t_buck_s: ExactRat,
    pub t_table_s: ExactRat,
    pub w_request_s: ExactRat,
    pub w_request_core_h: ExactRat,
    pub cap_s: i128,
    pub fired: bool,
    pub outcome: EvidenceOutcome,
    pub reentry: Option<String>,
}

/// Evaluate `W_request` against the exact unrounded `98_040 core-s` cap (`BD-886`, `B3D-WP-06b-107`).
pub fn evaluate_w_request(
    c_rec_s: ExactRat,
    c_buck_s: ExactRat,
    d: ExactRat,
    t_table_override_s: Option<ExactRat>,
) -> Result<CostEvaluation, Refusal> {
    let t_step_s = t_step_core_s(c_rec_s)?;
    let t_buck_s = t_buck_core_s(c_buck_s)?;
    let t_table_s = match t_table_override_s {
        Some(t) => t,
        None => t_table_core_s(c_rec_s, c_buck_s, false)?,
    };
    let w_request_s = w_request_core_s(c_rec_s, c_buck_s, d, Some(t_table_s))?;
    let w_request_core_h = w_request_s.checked_div(ExactRat::from_int(3600))?;
    let fired = w_request_s.gt(ExactRat::from_int(CAP_EXACT_CORE_S));
    let outcome = if fired {
        EvidenceOutcome::ConfirmedHarmful
    } else {
        EvidenceOutcome::ConfirmedUseful
    };
    Ok(CostEvaluation {
        c_rec_s,
        c_buck_s,
        d,
        t_step_s,
        t_buck_s,
        t_table_s,
        w_request_s,
        w_request_core_h,
        cap_s: CAP_EXACT_CORE_S,
        fired,
        outcome,
        reentry: None,
    })
}

// ----------------------------------------------------------------------------- Host, stem-set & unarmed export

/// Provenance bound from `BD-157`'s `GATE-GROW-COST-01a` record (`B3D-WP-06b-14`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bd157RecordRef {
    pub record_id: GateRecordId,
    pub host_id: String,
    pub stem_set_digest: Digest32,
    pub c_rec_s: ExactRat,
}

/// Inputs for writing the M1 `KILL-GROW-COST` unarmed `KillAssessment` and §36.1 decision entry
/// (`B3D-WP-06b-01`, `B3D-WP-06b-14`, `B3D-WP-06b-107`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillGrowCostInput {
    pub date: CivilDate,
    pub run_host_id: String,
    pub toolchain: String,
    pub build_digest: Digest32,
    pub timed_stem_set_bytes: Vec<u8>,
    pub grid_digest: Digest32,
    pub dp_digest: Digest32,
    pub c_buck_s: ExactRat,
    pub t_table_measured_s: Option<ExactRat>,
    pub bd157_record: Option<Bd157RecordRef>,
    pub author: Principal,
}

/// Exported unarmed-kill files (`B3D-WP-06b-01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillGrowCostExport {
    pub evaluation: Option<CostEvaluation>,
    pub outcome: EvidenceOutcome,
    pub reentry: Option<String>,
    pub evidence_bytes: Vec<u8>,
    pub evidence_root: Digest32,
    pub decision_bytes: Vec<u8>,
    pub decision_root: Digest32,
    pub decision_path: PathBuf,
    pub assessment: KillAssessment,
    pub assessment_bytes: Vec<u8>,
    pub assessment_digest: Digest32,
    pub assessment_path: PathBuf,
}

/// Verify stem-set digest and host equality, evaluate `W_request`, and export the append-only
/// unarmed `KillAssessment` + §36.1 decision entry under `root` (`B3D-WP-06b-01`, `B3D-WP-06b-107`).
///
/// - If `bd157_record` is `Some` and `run_host_id != bd157.host_id`: refuses `FFOREST-REF-240`
///   and writes NO `KillAssessment` or decision entry (`B3D-WP-06b-107`).
/// - If `bd157_record` is `Some` and `plain_blake3(timed_stem_set_bytes) != bd157.stem_set_digest`:
///   refuses `FFOREST-REF-218` (`B3D-WP-06b-14 (1)`).
/// - If `bd157_record` is `None`: logs `BlockedByData` with `reentry = Some("c_rec record filed")`.
pub fn evaluate_and_export_kill_grow_cost(
    root: &Path,
    input: &KillGrowCostInput,
) -> Result<KillGrowCostExport, Refusal> {
    let timed_stem_digest = Digest32(hash_bytes(&input.timed_stem_set_bytes).0);
    let d = ExactRat::new(1, 10)?;

    let (evaluation, outcome, reentry, bd157_id_str) = match &input.bd157_record {
        Some(bd157) => {
            if input.run_host_id != bd157.host_id {
                return Err(ref_240(
                    "gates.kill_grow_cost.host_mismatch_retime_on_one_host",
                ));
            }
            if timed_stem_digest != bd157.stem_set_digest {
                return Err(ref_218("gates.kill_grow_cost.stem_set_digest_mismatch"));
            }
            let eval = evaluate_w_request(
                bd157.c_rec_s,
                input.c_buck_s,
                d,
                input.t_table_measured_s,
            )?;
            let oc = eval.outcome;
            let re = eval.reentry.clone();
            (Some(eval), oc, re, bd157.record_id.to_hex())
        }
        None => (
            None,
            EvidenceOutcome::BlockedByData,
            Some(MISSING_CREC_REENTRY.to_owned()),
            "missing".to_owned(),
        ),
    };

    // 1. Canonical P-8 evidence object (measurement terms + [U] label + input digests).
    let t_buck = t_buck_core_s(input.c_buck_s)?;
    let mut support_inputs = vec![
        input.build_digest,
        timed_stem_digest,
        input.grid_digest,
        input.dp_digest,
    ];
    if let Some(bd157) = &input.bd157_record {
        support_inputs.push(bd157.record_id);
    }
    support_inputs.sort();
    support_inputs.dedup();
    let measurements_val = obj([
        ("bucking_rate_label", Value::str(BUCKING_RATE_U_LABEL)),
        ("c_buck_s", Value::str(input.c_buck_s.to_rat_string())),
        (
            "c_rec_s",
            match &evaluation {
                Some(e) => Value::str(e.c_rec_s.to_rat_string()),
                None => Value::Null,
            },
        ),
        ("cap_core_s", Value::Int(CAP_EXACT_CORE_S)),
        ("t_buck_s", Value::str(t_buck.to_rat_string())),
        (
            "t_table_s",
            match &evaluation {
                Some(e) => Value::str(e.t_table_s.to_rat_string()),
                None => Value::Null,
            },
        ),
        (
            "w_request_s",
            match &evaluation {
                Some(e) => Value::str(e.w_request_s.to_rat_string()),
                None => Value::Null,
            },
        ),
    ]);
    let evidence_val = obj([
        ("bd157_gate_record_id", Value::str(bd157_id_str.as_str())),
        ("bucking_rate_label", Value::str(BUCKING_RATE_U_LABEL)),
        ("build_digest", input.build_digest.to_value()),
        ("c_buck_s", Value::str(input.c_buck_s.to_rat_string())),
        (
            "c_rec_s",
            match &evaluation {
                Some(e) => Value::str(e.c_rec_s.to_rat_string()),
                None => Value::Null,
            },
        ),
        ("cap_core_s", Value::Int(CAP_EXACT_CORE_S)),
        ("dp_digest", input.dp_digest.to_value()),
        (
            "fired",
            match &evaluation {
                Some(e) => Value::Bool(e.fired),
                None => Value::Null,
            },
        ),
        ("grid_digest", input.grid_digest.to_value()),
        ("host_id", Value::str(input.run_host_id.as_str())),
        (
            "inputs",
            Value::Array(support_inputs.iter().map(Canonical::to_value).collect()),
        ),
        ("kind", Value::str("kill-grow-cost-m1-evidence")),
        ("measurements", measurements_val),
        ("stem_set_digest", timed_stem_digest.to_value()),
        ("t_buck_s", Value::str(t_buck.to_rat_string())),
        (
            "t_table_s",
            match &evaluation {
                Some(e) => Value::str(e.t_table_s.to_rat_string()),
                None => Value::Null,
            },
        ),
        ("toolchain", Value::str(input.toolchain.as_str())),
        (
            "w_request_core_h",
            match &evaluation {
                Some(e) => Value::str(e.w_request_core_h.format_decimal(2)),
                None => Value::Null,
            },
        ),
        (
            "w_request_s",
            match &evaluation {
                Some(e) => Value::str(e.w_request_s.to_rat_string()),
                None => Value::Null,
            },
        ),
    ]);
    let evidence_bytes = canonical::encode(&evidence_val)
        .map_err(|_| ref_240("gates.kill_grow_cost.evidence_encode"))?;
    let evidence_root = Digest32(hash_bytes(&evidence_bytes).0);

    // 2. Canonical §36.1 8-field decision entry validated via BD-270 `validate_decision_entry`.
    let mut input_digests = vec![
        evidence_root,
        input.build_digest,
        timed_stem_digest,
        input.grid_digest,
        input.dp_digest,
    ];
    if let Some(bd157) = &input.bd157_record {
        input_digests.push(bd157.record_id);
    }
    input_digests.sort();
    input_digests.dedup();

    let outcome_text = match &evaluation {
        Some(e) if e.fired => format!(
            "FIRED ({FIRED_DISPOSITION_TEXT}); host={}; toolchain={}; rate={BUCKING_RATE_U_LABEL}; c_rec={} s; c_buck={} s; t_buck={} s; t_table={} s; W={} s ({} core-h) > cap {} s; bd157={}",
            input.run_host_id,
            input.toolchain,
            e.c_rec_s.to_rat_string(),
            e.c_buck_s.to_rat_string(),
            e.t_buck_s.to_rat_string(),
            e.t_table_s.to_rat_string(),
            e.w_request_s.to_rat_string(),
            e.w_request_core_h.format_decimal(2),
            e.cap_s,
            bd157_id_str,
        ),
        Some(e) => format!(
            "HELD; host={}; toolchain={}; rate={BUCKING_RATE_U_LABEL}; c_rec={} s; c_buck={} s; t_buck={} s; t_table={} s; W={} s ({} core-h) <= cap {} s; bd157={}",
            input.run_host_id,
            input.toolchain,
            e.c_rec_s.to_rat_string(),
            e.c_buck_s.to_rat_string(),
            e.t_buck_s.to_rat_string(),
            e.t_table_s.to_rat_string(),
            e.w_request_s.to_rat_string(),
            e.w_request_core_h.format_decimal(2),
            e.cap_s,
            bd157_id_str,
        ),
        None => format!(
            "BLOCKED_BY_DATA ({MISSING_CREC_REENTRY}); host={}; toolchain={}; rate={BUCKING_RATE_U_LABEL}; c_buck={} s; t_buck={} s",
            input.run_host_id,
            input.toolchain,
            input.c_buck_s.to_rat_string(),
            t_buck.to_rat_string(),
        ),
    };

    let decision_id = format!("{}-kill-grow-cost-m1", input.date);
    let decision_val = obj([
        ("author", input.author.to_value()),
        ("bead", Value::str("BD-886")),
        ("date", Value::str(input.date.to_string())),
        ("id", Value::str(decision_id.as_str())),
        (
            "inputs",
            Value::Array(input_digests.iter().map(Canonical::to_value).collect()),
        ),
        ("outcome", Value::str(outcome_text)),
        ("subject", Value::str("KILL-GROW-COST")),
        ("supersedes", Value::Null),
    ]);
    let decision_bytes = canonical::encode(&decision_val)
        .map_err(|_| ref_240("gates.kill_grow_cost.decision_encode"))?;
    let _ = validate_decision_entry(&decision_bytes)?;
    let decision_root = Digest32(hash_bytes(&decision_bytes).0);

    // 3. Unarmed KillAssessment (`B3D-WP-06b-01`).
    let assessment = KillAssessment {
        kill: KillId::new("KILL-GROW-COST").expect("registered kill id"),
        outcome,
        material_band: None,
        additional_evidence_cost: None,
        research_option_value: None,
        reentry: reentry
            .as_ref()
            .map(|s| Digest32::derive(KILL_ASSESSMENT_DOMAIN, s.as_bytes())),
        support: evidence_root,
        disposition: decision_root,
    };
    let assessment_bytes = canonical::to_bytes(&assessment)
        .map_err(|_| ref_240("gates.kill_grow_cost.assessment_encode"))?;
    let assessment_digest = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &assessment_bytes);

    let decision_path = root
        .join("docs/delivery/decisions")
        .join(format!("{decision_id}.json"));
    let assessment_path = root
        .join("docs/delivery/kills/KILL-GROW-COST")
        .join(format!("{}.json", assessment_digest.to_hex()));

    if let Some(parent) = decision_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|_| ref_240("gates.kill_grow_cost.mkdir_decisions"))?;
    }
    if let Some(parent) = assessment_path.parent() {
        fs::create_dir_all(parent).map_err(|_| ref_240("gates.kill_grow_cost.mkdir_kills"))?;
    }
    if decision_path.exists() {
        let existing = fs::read(&decision_path)
            .map_err(|_| ref_240("gates.kill_grow_cost.read_existing_decision"))?;
        if existing != decision_bytes {
            return Err(ref_240("gates.kill_grow_cost.decision_append_only"));
        }
    } else {
        fs::write(&decision_path, &decision_bytes)
            .map_err(|_| ref_240("gates.kill_grow_cost.write_decision"))?;
    }
    if assessment_path.exists() {
        let existing = fs::read(&assessment_path)
            .map_err(|_| ref_240("gates.kill_grow_cost.read_existing_assessment"))?;
        if existing != assessment_bytes {
            return Err(ref_240("gates.kill_grow_cost.assessment_append_only"));
        }
    } else {
        fs::write(&assessment_path, &assessment_bytes)
            .map_err(|_| ref_240("gates.kill_grow_cost.write_assessment"))?;
    }

    Ok(KillGrowCostExport {
        evaluation,
        outcome,
        reentry,
        evidence_bytes,
        evidence_root,
        decision_bytes,
        decision_root,
        decision_path,
        assessment,
        assessment_bytes,
        assessment_digest,
        assessment_path,
    })
}

/// CLI entrypoint for `examples/kill_grow_cost_probe.rs` (`e2e/kill_grow_cost_m1.sh`, Layer T).
pub fn run_kill_grow_cost_probe_cli() -> i32 {
    use crate::gates::GateScratchDir;
    use fforest_core::ids::{PersonId, RoleId};

    let args: Vec<String> = std::env::args().skip(1).collect();
    let step = args.first().map(String::as_str).unwrap_or("");
    let c_buck = ExactRat::from_nanos(2_000);
    let c_rec = ExactRat::from_nanos(100);
    let d_10 = ExactRat::new(1, 10).expect("1/10");
    let stem_bytes = b"[{\"stem_id\":1,\"dbh_in\":12.4}]".to_vec();
    let bd157_id = Digest32::derive("bd886/fixture/bd157", b"cost-01a-fixture");

    match step {
        "c_buck" => {
            println!(
                "{{\"ok\":true,\"c_buck_us\":\"{}\",\"c_buck_s\":\"{}\"}}",
                c_buck
                    .checked_mul(ExactRat::from_int(1_000_000))
                    .expect("us")
                    .format_decimal(3),
                c_buck.to_rat_string()
            );
            0
        }
        "t_table" => {
            let t_unshared = t_table_core_s(c_rec, c_buck, false).expect("unshared");
            let t_shared = t_table_core_s(c_rec, c_buck, true).expect("shared");
            println!(
                "{{\"ok\":true,\"t_table_s\":\"{}\",\"t_table_shared_s\":\"{}\"}}",
                t_unshared.format_decimal(2),
                t_shared.format_decimal(3)
            );
            0
        }
        "c_rec_record" => {
            println!(
                "{{\"ok\":true,\"bd157_gate_record_id\":\"{}\",\"c_rec_ns\":100}}",
                bd157_id.to_hex()
            );
            0
        }
        "w_request" => {
            let eval = evaluate_w_request(c_rec, c_buck, d_10, None).expect("eval");
            let cut = c_rec_cutoff_ns(c_buck, d_10, CAP_EXACT_CORE_S).expect("cut");
            println!(
                "{{\"ok\":true,\"w_request_s\":\"{}\",\"w_request_core_h\":\"{}\",\"cutoff_ns\":\"{}\",\"cap_s\":{}}}",
                eval.w_request_s.to_rat_string(),
                eval.w_request_core_h.format_decimal(2),
                cut.format_decimal(1),
                eval.cap_s
            );
            0
        }
        "decision" => {
            let eval = evaluate_w_request(c_rec, c_buck, d_10, None).expect("eval");
            println!(
                "{{\"ok\":true,\"fired\":{},\"outcome\":\"{:?}\"}}",
                eval.fired, eval.outcome
            );
            0
        }
        "entry" => {
            let scratch = GateScratchDir::new("bd886_probe_entry").expect("scratch");
            let input = KillGrowCostInput {
                date: CivilDate::new(2026, 12, 24).expect("date"),
                run_host_id: "ref-host-36c-v1".to_owned(),
                toolchain: "rustc 1.100.0-nightly".to_owned(),
                build_digest: Digest32([0x11; 32]),
                timed_stem_set_bytes: stem_bytes.clone(),
                grid_digest: Digest32([0x22; 32]),
                dp_digest: Digest32([0x33; 32]),
                c_buck_s: c_buck,
                t_table_measured_s: None,
                bd157_record: Some(Bd157RecordRef {
                    record_id: bd157_id,
                    host_id: "ref-host-36c-v1".to_owned(),
                    stem_set_digest: Digest32(hash_bytes(&stem_bytes).0),
                    c_rec_s: c_rec,
                }),
                author: Principal::Human {
                    person: PersonId::new("growth-maintainer").expect("person"),
                    role: RoleId::new("maintainer").expect("role"),
                },
            };
            let exp = evaluate_and_export_kill_grow_cost(scratch.path(), &input).expect("export");
            let entry_exists =
                exp.decision_path.is_file() && exp.assessment_path.is_file();
            println!(
                "{{\"ok\":{},\"decision_root\":\"{}\",\"assessment_digest\":\"{}\"}}",
                entry_exists,
                exp.decision_root.to_hex(),
                exp.assessment_digest.to_hex()
            );
            if entry_exists { 0 } else { 8 }
        }
        _ => {
            eprintln!("unknown step: {step}");
            2
        }
    }
}

// ----------------------------------------------------------------------------- Unit tests (BD-886)

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::gates::{
        ExportRecordMeta, FallbackStatus, GateEvidence, GateRegistry, GateScratchDir,
        revalidate_kill_export,
    };
    use fforest_core::assurance::GitObjectId;
    use fforest_core::ids::{GateId, GateRecordId, Milestone, PersonId, RoleId};
    use std::collections::BTreeMap;

    struct MemKillEvidence {
        kill_exports: Vec<(Digest32, String, String, Vec<u8>)>,
        support_by_digest: BTreeMap<Digest32, Vec<u8>>,
        decision_by_digest: BTreeMap<Digest32, Vec<u8>>,
    }

    impl GateEvidence for MemKillEvidence {
        fn record_bytes(
            &self,
            _id: GateRecordId,
        ) -> Result<(Vec<u8>, Option<ExportRecordMeta>), Refusal> {
            Err(ref_240("unused"))
        }
        fn blob_bytes(&self, _gate: &GateId, _name_hex: &str) -> Result<Vec<u8>, Refusal> {
            Err(ref_240("unused"))
        }
        fn commit_tree(&self, _commit: &GitObjectId) -> Result<GitObjectId, Refusal> {
            Err(ref_240("unused"))
        }
        fn gates_toml_at_commit(&self, _commit: &GitObjectId) -> Result<Vec<u8>, Refusal> {
            Err(ref_240("unused"))
        }
        fn exported_runs_for(
            &self,
            _gate: &GateId,
            _milestone: Milestone,
            _scope: &str,
        ) -> Vec<(u32, GateRecordId)> {
            vec![]
        }
        fn all_record_ids(&self) -> Vec<GateRecordId> {
            vec![]
        }
        fn addenda_for(&self, _gate: &GateId, _prior: GateRecordId) -> Vec<(Digest32, Vec<u8>)> {
            vec![]
        }
        fn kill_exports(&self, _kill: &KillId) -> Vec<(Digest32, String, String, Vec<u8>)> {
            self.kill_exports.clone()
        }
        fn kill_support_bytes(&self, _kill: &KillId, digest: Digest32) -> Result<Vec<u8>, Refusal> {
            self.support_by_digest
                .get(&digest)
                .cloned()
                .ok_or_else(|| ref_240("test.mem_evidence.support_missing"))
        }
        fn decision_bytes(&self, digest: Digest32) -> Result<Vec<u8>, Refusal> {
            self.decision_by_digest
                .get(&digest)
                .cloned()
                .ok_or_else(|| ref_240("test.mem_evidence.decision_missing"))
        }
        fn fallback_status(&self, _kill: &KillId, _disposition: Digest32) -> FallbackStatus {
            FallbackStatus::default()
        }
        fn advcase_bytes(&self, _key: &str) -> Result<Vec<u8>, Refusal> {
            Err(ref_240("unused"))
        }
    }

    fn human() -> Principal {
        Principal::Human {
            person: PersonId::new("growth-maintainer").expect("person"),
            role: RoleId::new("maintainer").expect("role"),
        }
    }

    fn sample_input(bd157: Option<Bd157RecordRef>, c_buck_ns: i128) -> KillGrowCostInput {
        KillGrowCostInput {
            date: CivilDate::new(2026, 12, 24).expect("date"),
            run_host_id: "ref-host-36c-v1".to_owned(),
            toolchain: "rustc 1.100.0-nightly".to_owned(),
            build_digest: Digest32([0x11; 32]),
            timed_stem_set_bytes: b"[{\"stem_id\":1,\"dbh_in\":12.4}]".to_vec(),
            grid_digest: Digest32([0x22; 32]),
            dp_digest: Digest32([0x33; 32]),
            c_buck_s: ExactRat::from_nanos(c_buck_ns),
            t_table_measured_s: None,
            bd157_record: bd157,
            author: human(),
        }
    }

    #[test]
    fn kill_grow_cost_inequality_exact() {
        let c_buck = ExactRat::from_nanos(2_000); // 2.0 us
        let d_10 = ExactRat::new(1, 10).expect("1/10");
        let d_05 = ExactRat::new(1, 20).expect("1/20");

        // W(c_rec = 100 ns) = 62,814 s -> 17.45 core-h at 2 dp.
        let eval_100 =
            evaluate_w_request(ExactRat::from_nanos(100), c_buck, d_10, None).expect("eval");
        assert_eq!(eval_100.w_request_s, ExactRat::from_int(62_814));
        assert_eq!(eval_100.w_request_core_h.format_decimal(2), "17.45");
        assert!(!eval_100.fired);

        // Exact unrounded cap cutoffs: 220.7 ns (d=0.10) and 234.8 ns (d=0.05).
        let cut_10_exact = c_rec_cutoff_ns(c_buck, d_10, CAP_EXACT_CORE_S).expect("cut10");
        let cut_05_exact = c_rec_cutoff_ns(c_buck, d_05, CAP_EXACT_CORE_S).expect("cut05");
        assert_eq!(cut_10_exact.format_decimal(1), "220.7");
        assert_eq!(cut_10_exact.format_decimal(2), "220.70");
        assert_eq!(cut_05_exact.format_decimal(1), "234.8");
        assert_eq!(cut_05_exact.format_decimal(2), "234.76");

        // Printed 27.23 cap cutoffs (220.66 and 234.72) must be strictly distinct.
        let cut_10_printed =
            c_rec_cutoff_ns(c_buck, d_10, CAP_PRINTED_27_23_CORE_S).expect("cut10p");
        let cut_05_printed =
            c_rec_cutoff_ns(c_buck, d_05, CAP_PRINTED_27_23_CORE_S).expect("cut05p");
        assert_eq!(cut_10_printed.format_decimal(2), "220.66");
        assert_eq!(cut_05_printed.format_decimal(2), "234.72");
        assert_ne!(cut_10_exact, cut_10_printed);
        assert_ne!(cut_05_exact, cut_05_printed);
    }

    #[test]
    fn kill_grow_cost_fires_above_cap() {
        let c_buck = ExactRat::from_nanos(2_000);
        let d = ExactRat::new(1, 10).expect("1/10");
        let at_220 =
            evaluate_w_request(ExactRat::from_nanos(220), c_buck, d, None).expect("220ns");
        let at_221 =
            evaluate_w_request(ExactRat::from_nanos(221), c_buck, d, None).expect("221ns");
        assert!(!at_220.fired, "220 ns must hold");
        assert!(at_221.fired, "221 ns must fire");
    }

    #[test]
    fn kill_grow_cost_t_table_formula() {
        let c_rec = ExactRat::from_nanos(100);
        let c_buck = ExactRat::from_nanos(2_000);
        let unshared = t_table_core_s(c_rec, c_buck, false).expect("unshared");
        let shared = t_table_core_s(c_rec, c_buck, true).expect("shared");
        assert_eq!(unshared, ExactRat::new(468, 100).expect("4.68"));
        assert_eq!(shared, ExactRat::new(3744, 1000).expect("3.744"));
    }

    #[test]
    fn kill_grow_cost_t_buck_from_u_rate() {
        let c_buck = ExactRat::from_nanos(2_000);
        let tb = t_buck_core_s(c_buck).expect("t_buck");
        assert_eq!(tb, ExactRat::new(215, 100).expect("2.15 s"));

        let scratch = GateScratchDir::new("bd886_urate").expect("scratch");
        let stem_bytes = b"[{\"stem_id\":1,\"dbh_in\":12.4}]".to_vec();
        let bd157 = Bd157RecordRef {
            record_id: Digest32([0x44; 32]),
            host_id: "ref-host-36c-v1".to_owned(),
            stem_set_digest: Digest32(hash_bytes(&stem_bytes).0),
            c_rec_s: ExactRat::from_nanos(100),
        };
        let exp =
            evaluate_and_export_kill_grow_cost(scratch.path(), &sample_input(Some(bd157), 2_000))
                .expect("export");
        let text = String::from_utf8(exp.decision_bytes).expect("utf8");
        assert!(text.contains(BUCKING_RATE_U_LABEL));
    }

    #[test]
    fn kill_grow_cost_entry_fields() {
        let scratch = GateScratchDir::new("bd886_fields").expect("scratch");
        let stem_bytes = b"[{\"stem_id\":1,\"dbh_in\":12.4}]".to_vec();
        let bd157_id = Digest32([0x55; 32]);
        let bd157 = Bd157RecordRef {
            record_id: bd157_id,
            host_id: "ref-host-36c-v1".to_owned(),
            stem_set_digest: Digest32(hash_bytes(&stem_bytes).0),
            c_rec_s: ExactRat::from_nanos(100),
        };
        let inp = sample_input(Some(bd157), 2_000);
        let exp = evaluate_and_export_kill_grow_cost(scratch.path(), &inp).expect("export");
        let dec_text = String::from_utf8(exp.decision_bytes.clone()).expect("utf8");
        assert!(dec_text.contains("ref-host-36c-v1"));
        assert!(dec_text.contains("rustc 1.100.0-nightly"));
        assert!(dec_text.contains(BUCKING_RATE_U_LABEL));
        assert!(dec_text.contains(&bd157_id.to_hex()));
        assert!(dec_text.contains(&inp.grid_digest.to_hex()));
        assert!(dec_text.contains(&inp.dp_digest.to_hex()));
        assert!(dec_text.contains(&Digest32(hash_bytes(&stem_bytes).0).to_hex()));
        assert!(dec_text.contains("98040"));
    }

    #[test]
    fn kill_grow_cost_stem_set_matches_bd157() {
        let scratch = GateScratchDir::new("bd886_stem").expect("scratch");
        let bd157 = Bd157RecordRef {
            record_id: Digest32([0x44; 32]),
            host_id: "ref-host-36c-v1".to_owned(),
            stem_set_digest: Digest32([0xEE; 32]), // wrong stem-set digest
            c_rec_s: ExactRat::from_nanos(100),
        };
        let err =
            evaluate_and_export_kill_grow_cost(scratch.path(), &sample_input(Some(bd157), 2_000))
                .expect_err("mismatched stem set must refuse 218");
        assert_eq!(err.code(), REF_218);
    }

    #[test]
    fn kill_grow_cost_same_host_as_bd157() {
        let scratch = GateScratchDir::new("bd886_host").expect("scratch");
        let stem_bytes = b"[{\"stem_id\":1,\"dbh_in\":12.4}]".to_vec();
        let bd157 = Bd157RecordRef {
            record_id: Digest32([0x44; 32]),
            host_id: "other-host-different-cpu".to_owned(),
            stem_set_digest: Digest32(hash_bytes(&stem_bytes).0),
            c_rec_s: ExactRat::from_nanos(100),
        };
        let err =
            evaluate_and_export_kill_grow_cost(scratch.path(), &sample_input(Some(bd157), 2_000))
                .expect_err("host mismatch must refuse 240");
        assert_eq!(err.code(), REF_240);
        // Must write NO KillAssessment on host mismatch (B3D-WP-06b-107).
        assert!(!scratch.path().join("docs/delivery/kills").exists());
    }

    #[test]
    fn kill_grow_cost_outcome_mapping() {
        let scratch = GateScratchDir::new("bd886_outcomes").expect("scratch");
        let stem_bytes = b"[{\"stem_id\":1,\"dbh_in\":12.4}]".to_vec();
        let stem_dig = Digest32(hash_bytes(&stem_bytes).0);

        // Held -> ConfirmedUseful, reentry = None
        let held = evaluate_and_export_kill_grow_cost(
            &scratch.path().join("held"),
            &sample_input(
                Some(Bd157RecordRef {
                    record_id: Digest32([0x44; 32]),
                    host_id: "ref-host-36c-v1".to_owned(),
                    stem_set_digest: stem_dig,
                    c_rec_s: ExactRat::from_nanos(100),
                }),
                2_000,
            ),
        )
        .expect("held");
        assert_eq!(held.outcome, EvidenceOutcome::ConfirmedUseful);
        assert_eq!(held.reentry, None);

        // Fired -> ConfirmedHarmful, reentry = None
        let fired = evaluate_and_export_kill_grow_cost(
            &scratch.path().join("fired"),
            &sample_input(
                Some(Bd157RecordRef {
                    record_id: Digest32([0x44; 32]),
                    host_id: "ref-host-36c-v1".to_owned(),
                    stem_set_digest: stem_dig,
                    c_rec_s: ExactRat::from_nanos(250),
                }),
                2_000,
            ),
        )
        .expect("fired");
        assert_eq!(fired.outcome, EvidenceOutcome::ConfirmedHarmful);
        assert_eq!(fired.reentry, None);

        // Missing BD-157 c_rec record -> BlockedByData, reentry = "c_rec record filed"
        let missing = evaluate_and_export_kill_grow_cost(
            &scratch.path().join("missing"),
            &sample_input(None, 2_000),
        )
        .expect("missing");
        assert_eq!(missing.outcome, EvidenceOutcome::BlockedByData);
        assert_eq!(missing.reentry.as_deref(), Some(MISSING_CREC_REENTRY));
    }

    #[test]
    fn kill_grow_cost_kill_assessment_unarmed_form() {
        let scratch = GateScratchDir::new("bd886_unarmed").expect("scratch");
        let stem_bytes = b"[{\"stem_id\":1,\"dbh_in\":12.4}]".to_vec();
        let bd157 = Bd157RecordRef {
            record_id: Digest32([0x44; 32]),
            host_id: "ref-host-36c-v1".to_owned(),
            stem_set_digest: Digest32(hash_bytes(&stem_bytes).0),
            c_rec_s: ExactRat::from_nanos(100),
        };
        let exp =
            evaluate_and_export_kill_grow_cost(scratch.path(), &sample_input(Some(bd157), 2_000))
                .expect("export");

        assert_eq!(exp.assessment.material_band, None);
        assert_eq!(exp.assessment.additional_evidence_cost, None);
        assert_eq!(exp.assessment.research_option_value, None);
        assert_eq!(exp.assessment.reentry, None);
        assert_eq!(exp.assessment.support, exp.evidence_root);
        assert_eq!(exp.assessment.disposition, exp.decision_root);
        assert!(exp.assessment_path.ends_with(format!(
            "docs/delivery/kills/KILL-GROW-COST/{}.json",
            exp.assessment_digest.to_hex()
        )));
        assert!(exp.assessment_path.is_file());
        assert!(exp.decision_path.is_file());

        // Revalidate through BD-270 `revalidate_kill_export` against an empty/unarmed registry!
        let mut support_by_digest = BTreeMap::new();
        support_by_digest.insert(exp.evidence_root, exp.evidence_bytes.clone());
        let mut decision_by_digest = BTreeMap::new();
        decision_by_digest.insert(exp.decision_root, exp.decision_bytes.clone());
        let ev = MemKillEvidence {
            kill_exports: vec![(
                exp.assessment_digest,
                "KILL-GROW-COST".to_owned(),
                exp.assessment_digest.to_hex(),
                exp.assessment_bytes.clone(),
            )],
            support_by_digest,
            decision_by_digest,
        };
        let defs = GateRegistry::from_rows(vec![]).expect("empty defs");
        let kill_id = KillId::new("KILL-GROW-COST").expect("kill");
        let verified = revalidate_kill_export(&ev, &defs, &kill_id, exp.assessment_digest)
            .expect("BD-270 revalidate_kill_export accepts unarmed KILL-GROW-COST");
        assert_eq!(verified.kill, kill_id);
        assert_eq!(verified.outcome, EvidenceOutcome::ConfirmedUseful);
    }

    #[test]
    fn kill_grow_cost_dp_clock_free() {
        // Verify this exact-rational evaluator module contains zero wall/monotonic clock calls.
        let src = include_str!("kill_grow_cost.rs");
        let code_only: String = src
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!code_only.contains(concat!("Instant", "::now")));
        assert!(!code_only.contains(concat!("SystemTime", "::now")));
    }
}
