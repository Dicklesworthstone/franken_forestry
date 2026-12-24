//! §10.9 Layer-T `GATE-CAL-01` gate-row verification, alias enforcement (`GATE-GYM-RESTORE-01`),
//! `FFOREST_GATE_MEASURE` builder/validator, and BD-270 revalidation integration (`BD-293`,
//! `t-layer` feature, `B3D-WP-00-12`, `B3D-WP-00-15`, `B3D-WP-08-02`, `B3D-WP-08-55`,
//! `B3D-WP-08-82`, `B3D-WP-08-83`, `B3D-WP-08-84`, `B3D-WP-08-85`).
//!
//! Pure Layer T helper: zero `fforest-ledger` imports in library code (`B3D-WP-08-94`).

use crate::forecast::cal::{CalCampaignResult, CalRunPlan, GATE_CAL_M1_SCOPE};
use crate::forecast::cal_eval::{Cal01Result, cal01_tally};
use crate::gates::GateRegistry;
use fforest_core::assurance::{ClaimType, GateDef, GateRun};
use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::{Digest32, GateId, Milestone, SectionRef};
use fforest_core::refusal::{REF_218, REF_240, Refusal};
use fforest_core::units::Ratio;

/// Canonical gate id in `registries/gates.toml`.
pub const GATE_CAL_01_ID: &str = "GATE-CAL-01";
/// Registered alias id with zero independent runs (`§10.9`, `§27.20`).
pub const GATE_GYM_RESTORE_01_ID: &str = "GATE-GYM-RESTORE-01";
/// Plan bead id required in `GateMeasurementRecord.bead` (`B3D-WP-00-15`).
pub const BD_293_PLAN_ID: &str = "BD-293";
/// Canonical `B3D-WP-08-85` threshold string.
pub const CAL01_THRESHOLD_B3D: &str =
    "per CalChallenge 375 <= S <= 425 and S′ <= 349 at R = 500; all three";

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("owned refusal 240")
}

/// Construct the canonical `B3D-WP-08-85` `GATE-CAL-01` row with its M1 run slot.
pub fn canonical_cal01_gate_def() -> GateDef {
    let r = |n: i64, d: i64| Ratio::new(n, d).expect("valid Ratio");
    GateDef {
        id: GateId::new(GATE_CAL_01_ID).expect("id"),
        claim: ClaimType::KnownAnswer,
        owner: SectionRef("10.9".to_owned()),
        threshold: CAL01_THRESHOLD_B3D.to_owned(),
        alias_of: None,
        arms: vec![],
        alpha: None,
        operating_curve: vec![
            (
                "stack 0.80, foil 0.65, independent legs".to_owned(),
                r(957, 1000),
            ),
            ("stack 0.80, foil 0.62".to_owned(), r(987, 1000)),
            ("stack 0.80, foil 0.66".to_owned(), r(112, 125)),
            ("stack 0.80, foil 0.70".to_owned(), r(27, 250)),
            ("union bound, foil 0.65".to_owned(), r(239, 250)),
            ("stack 0.70, per challenge".to_owned(), r(77, 10000)),
        ],
        runs: vec![GateRun {
            milestone: Milestone::M1,
            scope: GATE_CAL_M1_SCOPE.to_owned(),
            applicability: None,
        }],
    }
}

/// Construct the canonical `GATE-GYM-RESTORE-01` alias row (`alias_of = "GATE-CAL-01"`, no runs).
pub fn canonical_gym_restore_alias_def() -> GateDef {
    GateDef {
        id: GateId::new(GATE_GYM_RESTORE_01_ID).expect("id"),
        claim: ClaimType::KnownAnswer,
        owner: SectionRef("27.20".to_owned()),
        threshold: "Alias of GATE-CAL-01 (§10.9); no real-world calibration wording".to_owned(),
        alias_of: Some(GateId::new(GATE_CAL_01_ID).expect("owner")),
        arms: vec![],
        alpha: None,
        operating_curve: vec![],
        runs: vec![],
    }
}

/// Verify the seeded `GATE-CAL-01` row in `registries/gates.toml` (`B3D-WP-08-02`).
pub fn verify_cal01_seeded_row(gates_toml_bytes: &[u8]) -> Result<GateDef, Refusal> {
    let reg = GateRegistry::parse("registries/gates.toml", gates_toml_bytes)?;
    let id = GateId::new(GATE_CAL_01_ID).map_err(|_| r240("gates.cal01.id"))?;
    let row = reg
        .get(&id)
        .ok_or_else(|| r240("gates.cal01.missing"))?
        .clone();
    if row.claim != ClaimType::KnownAnswer
        || row.owner.as_str() != "10.9"
        || !row.arms.is_empty()
        || row.alpha.is_some()
        || row.alias_of.is_some()
    {
        return Err(r240("gates.cal01.seeded_mismatch"));
    }
    Ok(row)
}

/// Verify that `GATE-CAL-01` and its `(M1, sim:analog-sabinepine-01)` run slot are frozen in
/// `reg` with expected definition digest BEFORE any execution (`§36.1`, lesson L8).
pub fn verify_cal01_frozen_before_run(
    reg: &GateRegistry,
    expected_def_digest: Digest32,
) -> Result<GateDef, Refusal> {
    let id = GateId::new(GATE_CAL_01_ID).map_err(|_| r240("gates.cal01.id"))?;
    let row = reg
        .get(&id)
        .ok_or_else(|| r240("gates.cal01.missing_row"))?
        .clone();
    if row.alias_of.is_some() {
        return Err(r240("gates.cal01.alias_prohibited"));
    }
    let has_slot = row
        .runs
        .iter()
        .any(|r| r.milestone == Milestone::M1 && r.scope == GATE_CAL_M1_SCOPE);
    if !has_slot {
        return Err(r240("gates.cal01.missing_m1_slot"));
    }
    let actual_def = row
        .definition_digest()
        .map_err(|_| r240("gates.cal01.def_digest"))?;
    if actual_def != expected_def_digest {
        return Err(r240("gates.cal01.def_digest_mismatch"));
    }
    Ok(row)
}

/// Enforce alias prohibition: recording under an alias (`GATE-GYM-RESTORE-01`) always refuses
/// `FFOREST-REF-240` (exit 8) and writes nothing.
pub fn check_recordable_gate(reg: &GateRegistry, gate_id: &GateId) -> Result<GateDef, Refusal> {
    let row = reg
        .get(gate_id)
        .ok_or_else(|| r240("gates.cal01.unknown_gate"))?
        .clone();
    if row.alias_of.is_some() || row.runs.is_empty() {
        return Err(r240("gates.cal01.alias_has_no_run"));
    }
    Ok(row)
}

/// Verify a frozen `FMT-CALPLAN-1` plan against `expected_plan_digest` and evaluate `campaign`
/// (`218` on plan mismatch, stops before producing any record).
pub fn evaluate_cal01_handoff(
    plan_p8: &[u8],
    expected_plan_digest: Digest32,
    campaign: Option<&CalCampaignResult>,
) -> Result<(CalRunPlan, Cal01Result), Refusal> {
    let plan = CalRunPlan::verify_frozen(plan_p8, expected_plan_digest)?;
    if let Some(res) = campaign
        && res.plan != expected_plan_digest
    {
        return Err(r218("gates.cal01.handoff_plan_mismatch"));
    }
    let tally = cal01_tally(&plan, campaign)?;
    Ok((plan, tally))
}

/// Build the canonical P-8 `FFOREST_GATE_MEASURE` object (`B3D-WP-00-12`, `B3D-WP-08-82`,
/// `B3D-WP-08-85`) for `GATE-CAL-01`.
pub fn build_cal01_measure_doc(
    plan: &CalRunPlan,
    tally: &Cal01Result,
    inputs: &[String],
    realized_core_h: &str,
    controls: &[Value],
) -> Vec<u8> {
    let thr = plan.thresholds();
    let thresholds = Value::Array(vec![
        Value::Array(vec![Value::str("s_lo"), Value::str(thr.s_lo.to_string())]),
        Value::Array(vec![Value::str("s_hi"), Value::str(thr.s_hi.to_string())]),
        Value::Array(vec![
            Value::str("foil_max"),
            Value::str(thr.foil_max.to_string()),
        ]),
        Value::Array(vec![
            Value::str("worlds_per_challenge"),
            Value::str(plan.worlds_per_challenge().to_string()),
        ]),
    ]);

    let mut results = Vec::new();
    for (idx, ch) in tally.challenges.iter().enumerate() {
        let name = match idx {
            0 => "mortality",
            1 => "haul_shock",
            _ => "mill_closure",
        };
        let stack_met = ch.s >= thr.s_lo && ch.s <= thr.s_hi;
        let foil_met = ch.s_foil <= thr.foil_max;
        results.push(Value::Array(vec![
            Value::str(format!("{name}_s")),
            Value::str(ch.s.to_string()),
            Value::Bool(stack_met),
        ]));
        results.push(Value::Array(vec![
            Value::str(format!("{name}_foil")),
            Value::str(ch.s_foil.to_string()),
            Value::Bool(foil_met),
        ]));
        results.push(Value::Array(vec![
            Value::str(format!("{name}_paired_gap")),
            Value::str(ch.paired_gap.to_string()),
            Value::Bool(true),
        ]));
        let stack_slots = ch
            .stack_slot_coverage
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let foil_slots = ch
            .foil_slot_coverage
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        results.push(Value::Array(vec![
            Value::str(format!("{name}_stack_24slots")),
            Value::str(stack_slots),
            Value::Bool(true),
        ]));
        results.push(Value::Array(vec![
            Value::str(format!("{name}_foil_24slots")),
            Value::str(foil_slots),
            Value::Bool(true),
        ]));
        let hist_str = ch
            .latency_histogram
            .iter()
            .map(|(k, v)| format!("{k}:{v}"))
            .collect::<Vec<_>>()
            .join(",");
        results.push(Value::Array(vec![
            Value::str(format!("{name}_latency_hist")),
            Value::str(hist_str),
            Value::Bool(true),
        ]));
    }
    results.push(Value::Array(vec![
        Value::str("realized_worlds"),
        Value::str(tally.realized_worlds.to_string()),
        Value::Bool(!tally.incomplete),
    ]));
    results.push(Value::Array(vec![
        Value::str("realized_core_h"),
        Value::str(realized_core_h),
        Value::Bool(true),
    ]));
    results.push(Value::Array(vec![
        Value::str("quote_core_h"),
        Value::str(plan.budget().quote_core_h.to_string()),
        Value::Bool(true),
    ]));

    let doc = obj([
        ("controls", Value::Array(controls.to_vec())),
        (
            "inputs",
            Value::Array(inputs.iter().map(Value::str).collect()),
        ),
        ("n", Value::Int(i128::from(plan.challenge_worlds()))),
        ("n_eff", Value::Null),
        ("results", Value::Array(results)),
        ("synthetic", Value::Bool(true)),
        ("thresholds", thresholds),
    ]);
    canonical::encode(&doc).expect("cal01 measure doc P-8")
}

/// Validate a P-8 `FFOREST_GATE_MEASURE` document for `GATE-CAL-01`; empty, missing, or
/// non-canonical bytes refuse `FFOREST-REF-240` (exit 8) (`B3D-WP-00-12`).
pub fn validate_cal01_measure_doc(bytes: &[u8]) -> Result<Value, Refusal> {
    if bytes.is_empty() {
        return Err(r240("gates.cal01.measure.empty"));
    }
    let val = canonical::decode(bytes).map_err(|_| r240("gates.cal01.measure.p8"))?;
    canonical::require_fields(
        &val,
        &[
            "controls",
            "inputs",
            "n",
            "n_eff",
            "results",
            "synthetic",
            "thresholds",
        ],
    )
    .map_err(|_| r240("gates.cal01.measure.fields"))?;
    let reencoded = canonical::encode(&val).map_err(|_| r240("gates.cal01.measure.reencode"))?;
    if reencoded.as_slice() != bytes {
        return Err(r240("gates.cal01.measure.noncanonical"));
    }
    if val.get("synthetic") != Some(&Value::Bool(true)) {
        return Err(r240("gates.cal01.measure.synthetic_required"));
    }
    if val.get("n_eff") != Some(&Value::Null) {
        return Err(r240("gates.cal01.measure.n_eff_must_be_null"));
    }
    Ok(val)
}

/// CLI entrypoint for `examples/cal01_probe.rs` (`e2e/wp08_gate_cal01.sh`, Layer T).
pub fn run_cal01_probe_cli() -> i32 {
    use crate::forecast::cal::{
        CalCampaignKind, CalChallenge, CalWorldRow, calibration_suite_digests,
    };
    use fforest_core::ids::{FamilyDigest, LandbaseId, WorldId};

    let make_plan = || {
        let lb = LandbaseId(Digest32([0x11; 32]));
        let fam = FamilyDigest(Digest32([0x22; 32]));
        let mem = Digest32([0x33; 32]);
        CalRunPlan::design_v1(lb, fam, mem, calibration_suite_digests(lb, fam, mem))
    };
    let build_campaign = |plan: &CalRunPlan, s: [u32; 3], foil: [u32; 3]| {
        let challenges = [
            CalChallenge::Mortality {
                hazard: Ratio::new(2, 1).expect("2/1"),
            },
            CalChallenge::HaulShock {
                cost: Ratio::new(5, 4).expect("5/4"),
            },
            CalChallenge::MillClosure,
        ];
        let mut rows = Vec::with_capacity(1500);
        let mut wid = 0u32;
        for (ci, &ch) in challenges.iter().enumerate() {
            for i in 0..500u32 {
                let j = 13 + (i % 12);
                let mut stack = Vec::with_capacity(24);
                let mut fvec = Vec::with_capacity(24);
                for t in 0..24u32 {
                    let is_j = t + 1 == j;
                    let sc = !is_j || i < s[ci];
                    let fc = !is_j || i < foil[ci];
                    stack.push(if sc {
                        (5.0, 15.0, true)
                    } else {
                        (11.0, 20.0, false)
                    });
                    fvec.push(if fc {
                        (5.0, 15.0, true)
                    } else {
                        (11.0, 20.0, false)
                    });
                }
                let mut b = [0u8; 32];
                b[0..4].copy_from_slice(&wid.to_le_bytes());
                b[4] = 0xC1;
                rows.push(CalWorldRow {
                    world: WorldId(Digest32(b)),
                    challenge: Some(ch),
                    j: Some(j),
                    stack,
                    foil: fvec,
                    realized: vec![10.0; 24],
                    pit: vec![0.5; 24],
                    true_width: vec![10.0; 24],
                    missing: vec![false; 24],
                    first_alarm: vec![],
                });
                wid += 1;
            }
        }
        CalCampaignResult {
            plan: plan.digest(),
            kind: CalCampaignKind::Challenge,
            transcript: Digest32([0x55; 32]),
            rows,
            stated: vec![
                ("mortality_s".into(), u64::from(s[0])),
                ("mortality_foil".into(), u64::from(foil[0])),
                ("haul_shock_s".into(), u64::from(s[1])),
                ("haul_shock_foil".into(), u64::from(foil[1])),
                ("mill_closure_s".into(), u64::from(s[2])),
                ("mill_closure_foil".into(), u64::from(foil[2])),
            ],
        }
    };

    let step = std::env::args().nth(1).unwrap_or_default();
    let plan = make_plan();
    let plan_bytes = plan.p8_bytes();
    let plan_digest = plan.digest();

    match step.as_str() {
        "pass" => {
            let camp = build_campaign(&plan, [400, 410, 395], [320, 330, 300]);
            match evaluate_cal01_handoff(&plan_bytes, plan_digest, Some(&camp)) {
                Ok((p, res)) => {
                    let doc =
                        build_cal01_measure_doc(&p, &res, &["Cargo.lock".into()], "41.8", &[]);
                    if validate_cal01_measure_doc(&doc).is_err() {
                        return 8;
                    }
                    println!(
                        "{{\"ok\":true,\"step\":\"pass\",\"verdict\":\"{}\",\"realized_worlds\":{}}}",
                        res.verdict.as_str(),
                        res.realized_worlds
                    );
                    0
                }
                Err(e) => {
                    println!("{{\"ok\":false,\"refusal\":\"{}\"}}", e.code());
                    i32::from(e.exit().0)
                }
            }
        }
        "band_low" => {
            let camp = build_campaign(&plan, [374, 400, 400], [320, 320, 320]);
            let (_, res) =
                evaluate_cal01_handoff(&plan_bytes, plan_digest, Some(&camp)).expect("tally");
            println!(
                "{{\"ok\":true,\"step\":\"band_low\",\"verdict\":\"{}\",\"mortality_s\":{}}}",
                res.verdict.as_str(),
                res.challenges[0].s
            );
            0
        }
        "foil_high" => {
            let camp = build_campaign(&plan, [400, 400, 400], [350, 320, 320]);
            let (_, res) =
                evaluate_cal01_handoff(&plan_bytes, plan_digest, Some(&camp)).expect("tally");
            println!(
                "{{\"ok\":true,\"step\":\"foil_high\",\"verdict\":\"{}\",\"mortality_foil\":{}}}",
                res.verdict.as_str(),
                res.challenges[0].s_foil
            );
            0
        }
        "missing" => {
            let mut camp = build_campaign(&plan, [400, 400, 400], [320, 320, 320]);
            let mut m = vec![false; 48];
            m[24 + 16] = true;
            camp.rows[0].missing = m;
            let (_, res) =
                evaluate_cal01_handoff(&plan_bytes, plan_digest, Some(&camp)).expect("tally");
            println!(
                "{{\"ok\":true,\"step\":\"missing\",\"verdict\":\"{}\",\"any_missing\":{}}}",
                res.verdict.as_str(),
                res.any_missing
            );
            0
        }
        "tampered" => {
            let mut camp = build_campaign(&plan, [400, 400, 400], [320, 320, 320]);
            camp.stated[0] = ("mortality_s".into(), 401);
            match evaluate_cal01_handoff(&plan_bytes, plan_digest, Some(&camp)) {
                Ok(_) => 8,
                Err(e) => {
                    println!(
                        "{{\"ok\":false,\"step\":\"tampered\",\"refusal\":\"{}\",\"exit\":{}}}",
                        e.code(),
                        e.exit().0
                    );
                    i32::from(e.exit().0)
                }
            }
        }
        "alias" => {
            let reg = GateRegistry::from_rows(vec![
                canonical_cal01_gate_def(),
                canonical_gym_restore_alias_def(),
            ])
            .expect("reg");
            let alias_id = GateId::new(GATE_GYM_RESTORE_01_ID).expect("alias");
            match check_recordable_gate(&reg, &alias_id) {
                Ok(_) => 8,
                Err(e) => {
                    println!(
                        "{{\"ok\":false,\"step\":\"alias\",\"refusal\":\"{}\",\"exit\":{}}}",
                        e.code(),
                        e.exit().0
                    );
                    i32::from(e.exit().0)
                }
            }
        }
        _ => {
            eprintln!("unknown step: {step}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::cal::{
        CalCampaignKind, CalChallenge, CalWorldRow, calibration_suite_digests,
    };
    use crate::gates::{ExportRecordMeta, FallbackStatus, GateEvidence, revalidate_record};
    use fforest_core::assurance::{
        FMT_GATEREC_DOMAIN, GateMeasurementRecord, GitObjectId, Verdict,
    };
    use fforest_core::canonical::Canonical;
    use fforest_core::ids::{BeadId, FamilyDigest, GateRecordId, HostId, KillId, LandbaseId, WorldId};
    use fforest_core::lift::hash::hash_bytes;
    use fforest_core::refusal::{REF_218, REF_240, REF_259};
    use fforest_core::sha256::sha256;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    struct MemGateEvidence {
        records: BTreeMap<GateRecordId, (Vec<u8>, Option<ExportRecordMeta>)>,
        blobs: BTreeMap<(String, String), Vec<u8>>,
        commit: GitObjectId,
        tree: GitObjectId,
        gates_toml: Vec<u8>,
    }

    impl GateEvidence for MemGateEvidence {
        fn record_bytes(
            &self,
            id: GateRecordId,
        ) -> Result<(Vec<u8>, Option<ExportRecordMeta>), Refusal> {
            self.records
                .get(&id)
                .cloned()
                .ok_or_else(|| r240("gates.cal01.test.record_missing"))
        }
        fn blob_bytes(&self, gate: &GateId, name_hex: &str) -> Result<Vec<u8>, Refusal> {
            self.blobs
                .get(&(gate.as_str().to_owned(), name_hex.to_owned()))
                .cloned()
                .ok_or_else(|| r240("gates.cal01.test.blob_missing"))
        }
        fn commit_tree(&self, commit: &GitObjectId) -> Result<GitObjectId, Refusal> {
            if commit == &self.commit {
                Ok(self.tree)
            } else {
                Err(r240("gates.cal01.test.commit"))
            }
        }
        fn gates_toml_at_commit(&self, commit: &GitObjectId) -> Result<Vec<u8>, Refusal> {
            if commit == &self.commit {
                Ok(self.gates_toml.clone())
            } else {
                Err(r240("gates.cal01.test.toml"))
            }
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
            self.records.keys().copied().collect()
        }
        fn addenda_for(&self, _gate: &GateId, _prior: GateRecordId) -> Vec<(Digest32, Vec<u8>)> {
            vec![]
        }
        fn kill_exports(&self, _kill: &KillId) -> Vec<(Digest32, String, String, Vec<u8>)> {
            vec![]
        }
        fn kill_support_bytes(&self, _kill: &KillId, _digest: Digest32) -> Result<Vec<u8>, Refusal> {
            Err(r240("gates.cal01.test.kill_support"))
        }
        fn decision_bytes(&self, _digest: Digest32) -> Result<Vec<u8>, Refusal> {
            Err(r240("gates.cal01.test.decision"))
        }
        fn fallback_status(&self, _kill: &KillId, _disposition: Digest32) -> FallbackStatus {
            FallbackStatus::default()
        }
        fn advcase_bytes(&self, _key: &str) -> Result<Vec<u8>, Refusal> {
            Err(r240("gates.cal01.test.advcase"))
        }
    }

    fn sample_plan() -> CalRunPlan {
        let lb = LandbaseId(Digest32([0x11; 32]));
        let fam = FamilyDigest(Digest32([0x22; 32]));
        let mem = Digest32([0x33; 32]);
        CalRunPlan::design_v1(lb, fam, mem, calibration_suite_digests(lb, fam, mem))
    }

    fn build_fixture_evidence(claim: ClaimType) -> (MemGateEvidence, GateRegistry, GateRecordId) {
        let mut row = canonical_cal01_gate_def();
        row.claim = claim;
        let alias = canonical_gym_restore_alias_def();
        let toml_str = format!(
            "[[gate]]\nid = \"{}\"\nclaim = \"{}\"\nowner = \"{}\"\nthreshold = \"{}\"\narms = []\noperating_curve = [[\"stack 0.80, foil 0.65, independent legs\", \"957/1000\"], [\"stack 0.80, foil 0.62\", \"987/1000\"], [\"stack 0.80, foil 0.66\", \"112/125\"], [\"stack 0.80, foil 0.70\", \"27/250\"], [\"union bound, foil 0.65\", \"239/250\"], [\"stack 0.70, per challenge\", \"77/10000\"]]\n[[gate.runs]]\nmilestone = \"M1\"\nscope = \"{}\"\n[[gate]]\nid = \"{}\"\nclaim = \"KnownAnswer\"\nowner = \"27.20\"\nthreshold = \"{}\"\nalias_of = \"{}\"\narms = []\noperating_curve = []\n",
            row.id.as_str(),
            match claim {
                ClaimType::KnownAnswer => "KnownAnswer",
                ClaimType::Reconciliation => "Reconciliation",
                _ => "KnownAnswer",
            },
            row.owner.as_str(),
            row.threshold,
            GATE_CAL_M1_SCOPE,
            alias.id.as_str(),
            alias.threshold,
            GATE_CAL_01_ID
        );
        let toml_bytes = toml_str.into_bytes();
        let reg = GateRegistry::parse("registries/gates.toml", &toml_bytes).expect("parse toml");
        let def_row = reg
            .get(&GateId::new(GATE_CAL_01_ID).expect("id"))
            .expect("row");
        let def_digest = def_row.definition_digest().expect("def digest");

        let lock_bytes = b"fixture-cargo-lock-bd293".to_vec();
        let lock_b3 = Digest32(hash_bytes(&lock_bytes).0);
        let lock_sha = sha256(&lock_bytes);

        let argv = vec![
            "cargo".to_owned(),
            "test".to_owned(),
            "--locked".to_owned(),
            "-p".to_owned(),
            "fforest-verify".to_owned(),
            "--release".to_owned(),
            "--features".to_owned(),
            "t-layer".to_owned(),
            "--test".to_owned(),
            "gate_cal_01".to_owned(),
        ];
        let exec_blob = canonical::encode(&Value::Array(vec![
            Value::str("execution"),
            Value::Array(argv.iter().map(Value::str).collect()),
            Value::Int(0),
            Value::str("6f6b"),
            Value::str(""),
        ]))
        .expect("exec");
        let outputs_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &exec_blob);

        let domain_hex = Digest32([0xab; 32]).to_hex();
        let proof_hex = Digest32([0xcd; 32]).to_hex();
        let meas_blob = canonical::encode(&Value::Array(vec![
            Value::str("measurements"),
            Value::Array(vec![Value::Array(vec![
                Value::str("Cargo.lock"),
                lock_b3.to_value(),
            ])]),
            Value::Array(vec![
                Value::Array(vec![Value::str("s_lo"), Value::str("375")]),
                Value::Array(vec![Value::str("s_hi"), Value::str("425")]),
                Value::Array(vec![Value::str("foil_max"), Value::str("349")]),
            ]),
            Value::Array(vec![]),
            Value::Array(vec![
                Value::Array(vec![
                    Value::str("advcase_domain"),
                    Value::str(&domain_hex),
                    Value::Bool(true),
                ]),
                Value::Array(vec![
                    Value::str("advcase_witness"),
                    Value::str(format!("proof:{proof_hex}")),
                    Value::Bool(true),
                ]),
                Value::Array(vec![
                    Value::str("mortality_s"),
                    Value::str("400"),
                    Value::Bool(true),
                ]),
            ]),
        ]))
        .expect("meas");
        let meas_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &meas_blob);

        let commit = GitObjectId::parse(&"a".repeat(40)).expect("commit");
        let tree = GitObjectId::parse(&"b".repeat(40)).expect("tree");
        let rec = GateMeasurementRecord {
            gate: GateId::new(GATE_CAL_01_ID).expect("id"),
            definition: def_digest,
            scope: GATE_CAL_M1_SCOPE.to_owned(),
            milestone: Milestone::M1,
            run: 1,
            alpha_run: None,
            command: argv,
            exit_code: 0,
            inputs: vec![lock_b3],
            outputs: outputs_digest,
            commit,
            tree,
            xtask_sha256: sha256(b"xtask-fixture"),
            cargo_lock_sha256: lock_sha,
            host: HostId::new("ci-linux-x86_64").expect("host"),
            measurements: meas_digest,
            n: 1500,
            n_eff: None,
            synthetic: true,
            verdict: Verdict::Pass,
            applicability_evidence: None,
            dispositions: vec![],
            bead: BeadId::new(BD_293_PLAN_ID).expect("bead"),
        };
        let raw = rec.to_p8().expect("rec p8");
        let rec_id = GateMeasurementRecord::id_of_bytes(&raw);

        let mut records = BTreeMap::new();
        records.insert(
            rec_id,
            (
                raw,
                Some(ExportRecordMeta {
                    dir_gate: GATE_CAL_01_ID.to_owned(),
                    file_digest: rec_id.to_hex(),
                }),
            ),
        );
        let mut blobs = BTreeMap::new();
        blobs.insert((GATE_CAL_01_ID.to_owned(), lock_b3.to_hex()), lock_bytes);
        blobs.insert(
            (GATE_CAL_01_ID.to_owned(), outputs_digest.to_hex()),
            exec_blob,
        );
        blobs.insert((GATE_CAL_01_ID.to_owned(), meas_digest.to_hex()), meas_blob);

        (
            MemGateEvidence {
                records,
                blobs,
                commit,
                tree,
                gates_toml: toml_bytes,
            },
            reg,
            rec_id,
        )
    }

    #[test]
    fn cal01_rows_frozen_before_run() {
        // Real repo registries/gates.toml has the seeded GATE-CAL-01 row.
        let repo_toml = std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registries/gates.toml"),
        )
        .expect("read gates.toml");
        let seeded = verify_cal01_seeded_row(&repo_toml).expect("seeded row");
        assert_eq!(seeded.claim, ClaimType::KnownAnswer);

        // Missing run slot refuses 240.
        let seeded_reg = GateRegistry::parse("registries/gates.toml", &repo_toml).expect("reg");
        assert_eq!(
            verify_cal01_frozen_before_run(&seeded_reg, seeded.definition_digest().expect("d"))
                .unwrap_err()
                .code(),
            REF_240
        );

        // Frozen row with (M1, sim:analog-sabinepine-01) and matching digest passes; changed digest refuses 240.
        let (_, reg, _) = build_fixture_evidence(ClaimType::KnownAnswer);
        let row = reg
            .get(&GateId::new(GATE_CAL_01_ID).expect("id"))
            .expect("row");
        let good_d = row.definition_digest().expect("d");
        verify_cal01_frozen_before_run(&reg, good_d).expect("frozen ok");
        assert_eq!(
            verify_cal01_frozen_before_run(&reg, Digest32([0xff; 32]))
                .unwrap_err()
                .code(),
            REF_240
        );
    }

    #[test]
    fn cal01_missing_measure_doc_240() {
        let err = validate_cal01_measure_doc(b"").expect_err("empty doc refuses 240");
        assert_eq!(err.code(), REF_240);
        assert_eq!(err.exit().0, 8);

        let err2 =
            validate_cal01_measure_doc(b"{ \"bad\": 1 }").expect_err("noncanonical refuses 240");
        assert_eq!(err2.code(), REF_240);

        let plan = sample_plan();
        let tally = cal01_tally(&plan, None).expect("unrun");
        let doc = build_cal01_measure_doc(&plan, &tally, &["Cargo.lock".into()], "0.0", &[]);
        validate_cal01_measure_doc(&doc).expect("canonical measure doc valid");
    }

    #[test]
    fn cal01_alias_has_no_run() {
        let (_, reg, _) = build_fixture_evidence(ClaimType::KnownAnswer);
        let alias_id = GateId::new(GATE_GYM_RESTORE_01_ID).expect("alias id");
        let alias_row = reg.get(&alias_id).expect("alias row");
        assert_eq!(
            alias_row.alias_of.as_ref().map(|g| g.as_str()),
            Some(GATE_CAL_01_ID)
        );
        assert!(alias_row.runs.is_empty());
        let err = check_recordable_gate(&reg, &alias_id).expect_err("alias cannot run");
        assert_eq!(err.code(), REF_240);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn cal01_record_revalidates() {
        let (ev, reg, rec_id) = build_fixture_evidence(ClaimType::KnownAnswer);
        let verified = revalidate_record(&ev, &reg, rec_id).expect("revalidates ok");
        assert_eq!(verified.record.verdict, Verdict::Pass);
        assert_eq!(verified.record.n, 1500);
        assert_eq!(verified.record.n_eff, None);
        assert!(verified.record.synthetic);

        // Flip 1 byte in exported record -> 240/218 rejected.
        let mut ev_rec = MemGateEvidence {
            records: ev.records.clone(),
            blobs: ev.blobs.clone(),
            commit: ev.commit,
            tree: ev.tree,
            gates_toml: ev.gates_toml.clone(),
        };
        ev_rec.records.get_mut(&rec_id).expect("r").0[1] ^= 0x01;
        assert!(revalidate_record(&ev_rec, &reg, rec_id).is_err());

        // Flip 1 byte in execution blob -> 240.
        let mut ev_exec = MemGateEvidence {
            records: ev.records.clone(),
            blobs: ev.blobs.clone(),
            commit: ev.commit,
            tree: ev.tree,
            gates_toml: ev.gates_toml.clone(),
        };
        let out_k = (GATE_CAL_01_ID.to_owned(), verified.record.outputs.to_hex());
        ev_exec.blobs.get_mut(&out_k).expect("b")[0] ^= 0x01;
        assert_eq!(
            revalidate_record(&ev_exec, &reg, rec_id).unwrap_err().code(),
            REF_240
        );

        // Flip 1 byte in measurement blob -> 240.
        let mut ev_meas = MemGateEvidence {
            records: ev.records,
            blobs: ev.blobs,
            commit: ev.commit,
            tree: ev.tree,
            gates_toml: ev.gates_toml,
        };
        let meas_k = (
            GATE_CAL_01_ID.to_owned(),
            verified.record.measurements.to_hex(),
        );
        ev_meas.blobs.get_mut(&meas_k).expect("m")[0] ^= 0x01;
        assert_eq!(
            revalidate_record(&ev_meas, &reg, rec_id).unwrap_err().code(),
            REF_240
        );
    }

    #[test]
    fn cal01_synthetic_knownanswer_ok() {
        let (ev_ka, reg_ka, id_ka) = build_fixture_evidence(ClaimType::KnownAnswer);
        revalidate_record(&ev_ka, &reg_ka, id_ka).expect("synthetic KnownAnswer passes");

        let (ev_rec, reg_rec, id_rec) = build_fixture_evidence(ClaimType::Reconciliation);
        let err = revalidate_record(&ev_rec, &reg_rec, id_rec)
            .expect_err("synthetic Reconciliation refuses 259");
        assert_eq!(err.code(), REF_259);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn cal01_plan_mismatch_stops() {
        let plan = sample_plan();
        let bytes = plan.p8_bytes();
        let bad_campaign = CalCampaignResult {
            plan: Digest32([0xee; 32]),
            kind: CalCampaignKind::Challenge,
            transcript: Digest32([0x55; 32]),
            rows: vec![CalWorldRow {
                world: WorldId(Digest32([1; 32])),
                challenge: Some(CalChallenge::MillClosure),
                j: Some(15),
                stack: vec![(5.0, 15.0, true); 24],
                foil: vec![(5.0, 15.0, true); 24],
                realized: vec![10.0; 24],
                pit: vec![0.5; 24],
                true_width: vec![10.0; 24],
                missing: vec![false; 24],
                first_alarm: vec![],
            }],
            stated: vec![],
        };
        let err = evaluate_cal01_handoff(&bytes, plan.digest(), Some(&bad_campaign))
            .expect_err("mismatched plan refuses 218");
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }
}
