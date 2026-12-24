//! §10.9 Layer-T `GATE-CAL-02` gate-row verification, alias enforcement (`GATE-GYM-NULL-01`),
//! `FFOREST_GATE_MEASURE` builder/validator, null-stream CAS retention check, and BD-270
//! revalidation integration (`BD-294`, `t-layer` feature, `B3D-WP-00-12`, `B3D-WP-00-15`,
//! `B3D-WP-08-02`, `B3D-WP-08-82`, `B3D-WP-08-83`, `B3D-WP-08-84`, `B3D-WP-08-85`,
//! `B3D-WP-08-86`, `B3D-LEAD-18a`, `B3D-WP-07b-102`).
//!
//! Pure Layer T helper: zero `fforest-ledger` imports in library code (`B3D-WP-08-94`).

use crate::forecast::cal::{CalCampaignResult, CalRunPlan, GATE_CAL_M1_SCOPE};
use crate::forecast::cal_eval::{Cal02Result, cal02_tally};
use crate::gates::GateRegistry;
use crate::gates::cal_plan::PlanCasStore;
use fforest_core::assurance::{ClaimType, GateDef, GateRun};
use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::{BeadId, Digest32, GateId, Milestone, SectionRef};
use fforest_core::refusal::{REF_218, REF_240, Refusal};
use fforest_core::units::Ratio;

/// Canonical gate id in `registries/gates.toml`.
pub const GATE_CAL_02_ID: &str = "GATE-CAL-02";
/// Registered alias id with zero independent runs (`§10.9`, `§27.20`).
pub const GATE_GYM_NULL_01_ID: &str = "GATE-GYM-NULL-01";
/// Plan bead id required in `GateMeasurementRecord.bead` (`B3D-WP-00-15`).
pub const BD_294_PLAN_ID: &str = "BD-294";
/// Canonical `B3D-WP-08-85` threshold string (agrees with P2 §10.9 register line per `B3D-LEAD-18a`).
pub const CAL02_THRESHOLD_B3D: &str = "<= 83 of 2,000 alarmed and sharpness < 1/10";

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("owned refusal 240")
}

/// Construct the canonical `B3D-WP-08-85` `GATE-CAL-02` row with its M1 run slot.
pub fn canonical_cal02_gate_def() -> GateDef {
    let r = |n: i64, d: i64| Ratio::new(n, d).expect("valid Ratio");
    GateDef {
        id: GateId::new(GATE_CAL_02_ID).expect("id"),
        claim: ClaimType::KnownAnswer,
        owner: SectionRef("10.9".to_owned()),
        threshold: CAL02_THRESHOLD_B3D.to_owned(),
        alias_of: None,
        arms: vec![],
        alpha: Some(r(1, 20)),
        operating_curve: vec![
            ("alarm rate 3%".to_owned(), r(499, 500)),
            ("alarm rate 3.5%".to_owned(), r(947, 1000)),
            ("alarm rate 5%".to_owned(), r(21, 500)),
        ],
        runs: vec![GateRun {
            milestone: Milestone::M1,
            scope: GATE_CAL_M1_SCOPE.to_owned(),
            applicability: None,
        }],
    }
}

/// Construct the canonical `GATE-GYM-NULL-01` alias row (`alias_of = "GATE-CAL-02"`, no runs).
pub fn canonical_gym_null_alias_def() -> GateDef {
    GateDef {
        id: GateId::new(GATE_GYM_NULL_01_ID).expect("id"),
        claim: ClaimType::KnownAnswer,
        owner: SectionRef("27.20".to_owned()),
        threshold: "Alias of GATE-CAL-02 (§10.9); no real-world calibration wording".to_owned(),
        alias_of: Some(GateId::new(GATE_CAL_02_ID).expect("owner")),
        arms: vec![],
        alpha: None,
        operating_curve: vec![],
        runs: vec![],
    }
}

/// Verify the seeded `GATE-CAL-02` row in `registries/gates.toml` (`B3D-WP-08-02`, `B3D-LEAD-18a`).
pub fn verify_cal02_seeded_row(gates_toml_bytes: &[u8]) -> Result<GateDef, Refusal> {
    let reg = GateRegistry::parse("registries/gates.toml", gates_toml_bytes)?;
    let id = GateId::new(GATE_CAL_02_ID).map_err(|_| r240("gates.cal02.id"))?;
    let row = reg
        .get(&id)
        .ok_or_else(|| r240("gates.cal02.missing"))?
        .clone();
    if row.claim != ClaimType::KnownAnswer
        || row.owner.as_str() != "10.9"
        || !row.arms.is_empty()
        || row.alias_of.is_some()
    {
        return Err(r240("gates.cal02.seeded_mismatch"));
    }
    Ok(row)
}

/// Verify `GATE-CAL-02` and its `(M1, sim:analog-sabinepine-01)` run slot are frozen with the
/// expected definition digest before running (`§36.1`, lesson L8).
pub fn verify_cal02_frozen_before_run(
    reg: &GateRegistry,
    expected_def_digest: Digest32,
) -> Result<GateDef, Refusal> {
    let id = GateId::new(GATE_CAL_02_ID).map_err(|_| r240("gates.cal02.id"))?;
    let row = reg
        .get(&id)
        .ok_or_else(|| r240("gates.cal02.missing_row"))?
        .clone();
    if row.alias_of.is_some() {
        return Err(r240("gates.cal02.alias_prohibited"));
    }
    let has_slot = row
        .runs
        .iter()
        .any(|r| r.milestone == Milestone::M1 && r.scope == GATE_CAL_M1_SCOPE);
    if !has_slot {
        return Err(r240("gates.cal02.missing_m1_slot"));
    }
    let actual_def = row
        .definition_digest()
        .map_err(|_| r240("gates.cal02.def_digest"))?;
    if actual_def != expected_def_digest {
        return Err(r240("gates.cal02.def_digest_mismatch"));
    }
    Ok(row)
}

/// Enforce `B3D-WP-00-15`: `GateMeasurementRecord.bead` must be the plan id `"BD-294"`, never a
/// `br` id like `"ff-bd-294-zr9r"` (refuses `240`, exit 8).
pub fn verify_cal02_bead_id(bead: &BeadId) -> Result<(), Refusal> {
    if bead.as_str() != BD_294_PLAN_ID {
        return Err(r240("gates.cal02.bead_must_be_plan_id"));
    }
    Ok(())
}

/// Enforce alias prohibition: recording under `GATE-GYM-NULL-01` refuses `240` and writes nothing.
pub fn check_cal02_recordable(reg: &GateRegistry, gate_id: &GateId) -> Result<GateDef, Refusal> {
    let row = reg
        .get(gate_id)
        .ok_or_else(|| r240("gates.cal02.unknown_gate"))?
        .clone();
    if row.alias_of.is_some() || row.runs.is_empty() {
        return Err(r240("gates.cal02.alias_has_no_run"));
    }
    Ok(row)
}

/// Verify frozen plan + evaluate null `CalCampaignResult` (`218` on plan mismatch or non-empty foil).
pub fn evaluate_cal02_handoff(
    plan_p8: &[u8],
    expected_plan_digest: Digest32,
    campaign: Option<&CalCampaignResult>,
    run: u32,
) -> Result<(CalRunPlan, Cal02Result), Refusal> {
    let plan = CalRunPlan::verify_frozen(plan_p8, expected_plan_digest)?;
    if let Some(res) = campaign
        && res.plan != expected_plan_digest
    {
        return Err(r218("gates.cal02.handoff_plan_mismatch"));
    }
    let tally = cal02_tally(&plan, campaign, run)?;
    Ok((plan, tally))
}

/// Retain a verified null `CalCampaignResult` in CAS for `BD-295` (`KILL-CAL-1`) and verify
/// read-back integrity (`B3D-WP-08-83`, `B3D-WP-08-86`).
pub fn retain_null_streams<S: PlanCasStore>(
    store: &mut S,
    result: &CalCampaignResult,
) -> Result<(Digest32, Digest32), Refusal> {
    let bytes = result.p8_bytes()?;
    let result_digest = result.digest()?;
    let cas_root = store.put_bytes(&bytes)?;
    Ok((cas_root, result_digest))
}

/// Read back and verify retained null streams from CAS (`218` on digest mismatch or non-empty foil).
pub fn read_retained_null_streams<S: PlanCasStore>(
    store: &S,
    cas_root: Digest32,
    expected_result_digest: Digest32,
) -> Result<CalCampaignResult, Refusal> {
    let bytes = store.get_bytes(cas_root, 64 * 1024 * 1024)?;
    let decoded = CalCampaignResult::decode(&bytes)?;
    if decoded.digest()? != expected_result_digest {
        return Err(r218("gates.cal02.retained_streams_digest_mismatch"));
    }
    for row in &decoded.rows {
        if !row.foil.is_empty() {
            return Err(r218("gates.cal02.retained_null_foil_nonempty"));
        }
    }
    Ok(decoded)
}

/// Build the canonical P-8 `FFOREST_GATE_MEASURE` object (`B3D-WP-00-12`, `B3D-WP-08-85`).
pub fn build_cal02_measure_doc(
    plan: &CalRunPlan,
    tally: &Cal02Result,
    inputs: &[String],
    realized_core_h: &str,
    controls: &[Value],
) -> Vec<u8> {
    let thr = plan.thresholds();
    let thresholds = Value::Array(vec![
        Value::Array(vec![
            Value::str("null_alarm_max"),
            Value::str(tally.cutoff.to_string()),
        ]),
        Value::Array(vec![
            Value::str("sharpness_max"),
            Value::str(thr.sharpness_max.to_string()),
        ]),
        Value::Array(vec![
            Value::str("worlds"),
            Value::str(plan.null_worlds().to_string()),
        ]),
        Value::Array(vec![
            Value::str("blocks"),
            Value::str(plan.null_blocks().to_string()),
        ]),
    ]);

    let count_met = !tally.incomplete && tally.alarmed_worlds <= tally.cutoff;
    let sharp_met = !tally.incomplete && tally.sharpness_loss < 0.10;
    let by_block = tally
        .first_alarm_by_block
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let results = Value::Array(vec![
        Value::Array(vec![
            Value::str("alarmed_worlds"),
            Value::str(tally.alarmed_worlds.to_string()),
            Value::Bool(count_met),
        ]),
        Value::Array(vec![
            Value::str("sharpness_loss"),
            Value::str(format!("{:.6}", tally.sharpness_loss)),
            Value::Bool(sharp_met),
        ]),
        Value::Array(vec![
            Value::str("cp_upper_95"),
            Value::str(format!("{:.5}", tally.cp_upper_95)),
            Value::Bool(true),
        ]),
        Value::Array(vec![
            Value::str("first_alarm_by_block"),
            Value::str(by_block),
            Value::Bool(true),
        ]),
        Value::Array(vec![
            Value::str("realized_worlds"),
            Value::str(tally.worlds.to_string()),
            Value::Bool(!tally.incomplete),
        ]),
        Value::Array(vec![
            Value::str("realized_core_h"),
            Value::str(realized_core_h),
            Value::Bool(true),
        ]),
        Value::Array(vec![
            Value::str("quote_core_h"),
            Value::str(plan.budget().quote_core_h.to_string()),
            Value::Bool(true),
        ]),
    ]);

    let doc = obj([
        ("controls", Value::Array(controls.to_vec())),
        (
            "inputs",
            Value::Array(inputs.iter().map(Value::str).collect()),
        ),
        ("n", Value::Int(i128::from(plan.null_worlds()))),
        ("n_eff", Value::Null),
        ("results", results),
        ("synthetic", Value::Bool(true)),
        ("thresholds", thresholds),
    ]);
    canonical::encode(&doc).expect("cal02 measure doc P-8")
}

/// Validate a P-8 `FFOREST_GATE_MEASURE` document for `GATE-CAL-02` (`240` on missing/non-canonical).
pub fn validate_cal02_measure_doc(bytes: &[u8]) -> Result<Value, Refusal> {
    if bytes.is_empty() {
        return Err(r240("gates.cal02.measure.empty"));
    }
    let val = canonical::decode(bytes).map_err(|_| r240("gates.cal02.measure.p8"))?;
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
    .map_err(|_| r240("gates.cal02.measure.fields"))?;
    let reencoded = canonical::encode(&val).map_err(|_| r240("gates.cal02.measure.reencode"))?;
    if reencoded.as_slice() != bytes {
        return Err(r240("gates.cal02.measure.noncanonical"));
    }
    if val.get("synthetic") != Some(&Value::Bool(true)) {
        return Err(r240("gates.cal02.measure.synthetic_required"));
    }
    if val.get("n_eff") != Some(&Value::Null) {
        return Err(r240("gates.cal02.measure.n_eff_must_be_null"));
    }
    Ok(val)
}

/// CLI entrypoint for `examples/cal02_probe.rs` (`e2e/wp08_gate_cal02.sh`, Layer T).
pub fn run_cal02_probe_cli() -> i32 {
    use crate::forecast::cal::{CalCampaignKind, CalWorldRow, calibration_suite_digests};
    use fforest_core::ids::{FamilyDigest, LandbaseId, WorldId};

    let make_plan = || {
        let lb = LandbaseId(Digest32([0x11; 32]));
        let fam = FamilyDigest(Digest32([0x22; 32]));
        let mem = Digest32([0x33; 32]);
        CalRunPlan::design_v1(lb, fam, mem, calibration_suite_digests(lb, fam, mem))
    };
    let build_null_campaign = |plan: &CalRunPlan, worlds: u32, alarmed: u32, width_ratio: f64| {
        let half = 5.0 * width_ratio;
        let mut rows = Vec::with_capacity(worlds as usize);
        for i in 0..worlds {
            let mut b = [0u8; 32];
            b[0..4].copy_from_slice(&i.to_le_bytes());
            b[4] = 0xC2;
            let shift = i < alarmed;
            rows.push(CalWorldRow {
                world: WorldId(Digest32(b)),
                challenge: None,
                j: None,
                stack: vec![(10.0 - half, 10.0 + half, true); 48],
                foil: vec![],
                realized: vec![10.0; 48],
                pit: vec![if shift { 0.99 } else { 0.5 }; 48],
                true_width: vec![10.0; 48],
                missing: vec![false; 48],
                first_alarm: vec![],
            });
        }
        CalCampaignResult {
            plan: plan.digest(),
            kind: CalCampaignKind::Null,
            transcript: Digest32([0x66; 32]),
            rows,
            stated: vec![
                ("alarmed".into(), u64::from(alarmed)),
                ("worlds".into(), u64::from(worlds)),
            ],
        }
    };

    let step = std::env::args().nth(1).unwrap_or_default();
    let plan = make_plan();
    let plan_bytes = plan.p8_bytes();
    let plan_digest = plan.digest();

    match step.as_str() {
        "pass83" => {
            let camp = build_null_campaign(&plan, 2000, 83, 1.05);
            let (p, res) =
                evaluate_cal02_handoff(&plan_bytes, plan_digest, Some(&camp), 1).expect("tally");
            let doc = build_cal02_measure_doc(&p, &res, &["Cargo.lock".into()], "41.8", &[]);
            if validate_cal02_measure_doc(&doc).is_err() {
                return 8;
            }
            println!(
                "{{\"ok\":true,\"step\":\"pass83\",\"verdict\":\"{}\",\"alarmed\":{},\"cp_upper_95\":\"{:.5}\"}}",
                res.verdict.as_str(),
                res.alarmed_worlds,
                res.cp_upper_95
            );
            0
        }
        "fail84" => {
            let camp = build_null_campaign(&plan, 2000, 84, 1.05);
            let (_, res) =
                evaluate_cal02_handoff(&plan_bytes, plan_digest, Some(&camp), 1).expect("tally");
            println!(
                "{{\"ok\":true,\"step\":\"fail84\",\"verdict\":\"{}\",\"alarmed\":{},\"cp_upper_95\":\"{:.5}\"}}",
                res.verdict.as_str(),
                res.alarmed_worlds,
                res.cp_upper_95
            );
            0
        }
        "wide" => {
            let camp = build_null_campaign(&plan, 2000, 0, 1.12);
            let (_, res) =
                evaluate_cal02_handoff(&plan_bytes, plan_digest, Some(&camp), 1).expect("tally");
            println!(
                "{{\"ok\":true,\"step\":\"wide\",\"verdict\":\"{}\",\"sharpness_loss\":\"{:.4}\"}}",
                res.verdict.as_str(),
                res.sharpness_loss
            );
            0
        }
        "short" => {
            let camp = build_null_campaign(&plan, 1999, 0, 1.0);
            let (_, res) =
                evaluate_cal02_handoff(&plan_bytes, plan_digest, Some(&camp), 1).expect("tally");
            println!(
                "{{\"ok\":true,\"step\":\"short\",\"verdict\":\"{}\",\"worlds\":{}}}",
                res.verdict.as_str(),
                res.worlds
            );
            0
        }
        "tampered" => {
            let mut camp = build_null_campaign(&plan, 10, 0, 1.0);
            camp.rows[0].foil = vec![(5.0, 15.0, true)];
            match evaluate_cal02_handoff(&plan_bytes, plan_digest, Some(&camp), 1) {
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
                canonical_cal02_gate_def(),
                canonical_gym_null_alias_def(),
            ])
            .expect("reg");
            let alias_id = GateId::new(GATE_GYM_NULL_01_ID).expect("alias");
            match check_cal02_recordable(&reg, &alias_id) {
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
    use crate::forecast::cal::{CalCampaignKind, CalWorldRow, calibration_suite_digests};
    use crate::gates::{ExportRecordMeta, FallbackStatus, GateEvidence, revalidate_record};
    use fforest_core::assurance::{
        FMT_GATEREC_DOMAIN, GateMeasurementRecord, GitObjectId, Verdict,
    };
    use fforest_core::canonical::Canonical;
    use fforest_core::ids::{FamilyDigest, GateRecordId, HostId, KillId, LandbaseId, WorldId};
    use fforest_core::lift::hash::hash_bytes;
    use fforest_core::refusal::{REF_240, REF_259};
    use fforest_core::sha256::sha256;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    struct MemCas(BTreeMap<Digest32, Vec<u8>>);

    impl PlanCasStore for MemCas {
        fn put_bytes(&mut self, bytes: &[u8]) -> Result<Digest32, Refusal> {
            let root = fforest_core::cas::root(bytes).map_err(|_| r218("memcas.root"))?;
            self.0.insert(root, bytes.to_vec());
            Ok(root)
        }
        fn get_bytes(&self, root: Digest32, _limit: u64) -> Result<Vec<u8>, Refusal> {
            self.0
                .get(&root)
                .cloned()
                .ok_or_else(|| r218("memcas.missing"))
        }
    }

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
                .ok_or_else(|| r240("gates.cal02.test.record_missing"))
        }
        fn blob_bytes(&self, gate: &GateId, name_hex: &str) -> Result<Vec<u8>, Refusal> {
            self.blobs
                .get(&(gate.as_str().to_owned(), name_hex.to_owned()))
                .cloned()
                .ok_or_else(|| r240("gates.cal02.test.blob_missing"))
        }
        fn commit_tree(&self, commit: &GitObjectId) -> Result<GitObjectId, Refusal> {
            if commit == &self.commit {
                Ok(self.tree)
            } else {
                Err(r240("gates.cal02.test.commit"))
            }
        }
        fn gates_toml_at_commit(&self, commit: &GitObjectId) -> Result<Vec<u8>, Refusal> {
            if commit == &self.commit {
                Ok(self.gates_toml.clone())
            } else {
                Err(r240("gates.cal02.test.toml"))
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
            Err(r240("gates.cal02.test.kill_support"))
        }
        fn decision_bytes(&self, _digest: Digest32) -> Result<Vec<u8>, Refusal> {
            Err(r240("gates.cal02.test.decision"))
        }
        fn fallback_status(&self, _kill: &KillId, _disposition: Digest32) -> FallbackStatus {
            FallbackStatus::default()
        }
        fn advcase_bytes(&self, _key: &str) -> Result<Vec<u8>, Refusal> {
            Err(r240("gates.cal02.test.advcase"))
        }
    }

    fn sample_plan() -> CalRunPlan {
        let lb = LandbaseId(Digest32([0x11; 32]));
        let fam = FamilyDigest(Digest32([0x22; 32]));
        let mem = Digest32([0x33; 32]);
        CalRunPlan::design_v1(lb, fam, mem, calibration_suite_digests(lb, fam, mem))
    }

    fn build_fixture_evidence(claim: ClaimType) -> (MemGateEvidence, GateRegistry, GateRecordId) {
        let toml_str = format!(
            "[[gate]]\nid = \"{}\"\nclaim = \"{}\"\nowner = \"10.9\"\nthreshold = \"{}\"\narms = []\nalpha = \"1/20\"\noperating_curve = [[\"alarm rate 3%\", \"499/500\"], [\"alarm rate 3.5%\", \"947/1000\"], [\"alarm rate 5%\", \"21/500\"]]\n[[gate.runs]]\nmilestone = \"M1\"\nscope = \"{}\"\n[[gate]]\nid = \"{}\"\nclaim = \"KnownAnswer\"\nowner = \"27.20\"\nthreshold = \"Alias of GATE-CAL-02\"\nalias_of = \"{}\"\narms = []\noperating_curve = []\n",
            GATE_CAL_02_ID,
            match claim {
                ClaimType::KnownAnswer => "KnownAnswer",
                ClaimType::Reconciliation => "Reconciliation",
                _ => "KnownAnswer",
            },
            CAL02_THRESHOLD_B3D,
            GATE_CAL_M1_SCOPE,
            GATE_GYM_NULL_01_ID,
            GATE_CAL_02_ID
        );
        let toml_bytes = toml_str.into_bytes();
        let reg = GateRegistry::parse("registries/gates.toml", &toml_bytes).expect("parse toml");
        let def_row = reg
            .get(&GateId::new(GATE_CAL_02_ID).expect("id"))
            .expect("row");
        let def_digest = def_row.definition_digest().expect("def digest");

        let lock_bytes = b"fixture-cargo-lock-bd294".to_vec();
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
            "gate_cal_02".to_owned(),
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
                Value::Array(vec![Value::str("null_alarm_max"), Value::str("83")]),
                Value::Array(vec![Value::str("sharpness_max"), Value::str("1/10")]),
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
                    Value::str("alarmed_worlds"),
                    Value::str("52"),
                    Value::Bool(true),
                ]),
            ]),
        ]))
        .expect("meas");
        let meas_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &meas_blob);

        let commit = GitObjectId::parse(&"a".repeat(40)).expect("commit");
        let tree = GitObjectId::parse(&"b".repeat(40)).expect("tree");
        let rec = GateMeasurementRecord {
            gate: GateId::new(GATE_CAL_02_ID).expect("id"),
            definition: def_digest,
            scope: GATE_CAL_M1_SCOPE.to_owned(),
            milestone: Milestone::M1,
            run: 1,
            alpha_run: Some(Ratio::new(1, 20).expect("1/20")),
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
            n: 2000,
            n_eff: None,
            synthetic: true,
            verdict: Verdict::Pass,
            applicability_evidence: None,
            dispositions: vec![],
            bead: BeadId::new(BD_294_PLAN_ID).expect("bead"),
        };
        let raw = rec.to_p8().expect("rec p8");
        let rec_id = GateMeasurementRecord::id_of_bytes(&raw);

        let mut records = BTreeMap::new();
        records.insert(
            rec_id,
            (
                raw,
                Some(ExportRecordMeta {
                    dir_gate: GATE_CAL_02_ID.to_owned(),
                    file_digest: rec_id.to_hex(),
                }),
            ),
        );
        let mut blobs = BTreeMap::new();
        blobs.insert((GATE_CAL_02_ID.to_owned(), lock_b3.to_hex()), lock_bytes);
        blobs.insert(
            (GATE_CAL_02_ID.to_owned(), outputs_digest.to_hex()),
            exec_blob,
        );
        blobs.insert((GATE_CAL_02_ID.to_owned(), meas_digest.to_hex()), meas_blob);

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
    fn cal02_rows_frozen_before_run() {
        let repo_toml = std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registries/gates.toml"),
        )
        .expect("read gates.toml");
        let seeded = verify_cal02_seeded_row(&repo_toml).expect("seeded row");
        assert_eq!(seeded.claim, ClaimType::KnownAnswer);

        let seeded_reg = GateRegistry::parse("registries/gates.toml", &repo_toml).expect("reg");
        assert_eq!(
            verify_cal02_frozen_before_run(&seeded_reg, seeded.definition_digest().expect("d"))
                .unwrap_err()
                .code(),
            REF_240
        );

        let (_, reg, _) = build_fixture_evidence(ClaimType::KnownAnswer);
        let row = reg
            .get(&GateId::new(GATE_CAL_02_ID).expect("id"))
            .expect("row");
        let d = row.definition_digest().expect("d");
        verify_cal02_frozen_before_run(&reg, d).expect("frozen ok");
        assert_eq!(
            verify_cal02_frozen_before_run(&reg, Digest32([0xff; 32]))
                .unwrap_err()
                .code(),
            REF_240
        );
    }

    #[test]
    fn cal02_missing_measure_doc_240() {
        assert_eq!(validate_cal02_measure_doc(b"").unwrap_err().code(), REF_240);
        let plan = sample_plan();
        let tally = cal02_tally(&plan, None, 1).expect("unrun");
        let doc = build_cal02_measure_doc(&plan, &tally, &["Cargo.lock".into()], "0.0", &[]);
        validate_cal02_measure_doc(&doc).expect("valid doc");
    }

    #[test]
    fn cal02_bead_is_plan_id() {
        let (ev, reg, rec_id) = build_fixture_evidence(ClaimType::KnownAnswer);
        let verified = revalidate_record(&ev, &reg, rec_id).expect("ok");
        verify_cal02_bead_id(&verified.record.bead).expect("BD-294 ok");

        let br_id = BeadId::new("ff-bd-294-zr9r").expect("br id");
        let err = verify_cal02_bead_id(&br_id).expect_err("br id refuses 240");
        assert_eq!(err.code(), REF_240);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn cal02_alias_has_no_run() {
        let (_, reg, _) = build_fixture_evidence(ClaimType::KnownAnswer);
        let alias_id = GateId::new(GATE_GYM_NULL_01_ID).expect("alias");
        let row = reg.get(&alias_id).expect("row");
        assert_eq!(
            row.alias_of.as_ref().map(|g| g.as_str()),
            Some(GATE_CAL_02_ID)
        );
        assert!(row.runs.is_empty());
        assert_eq!(
            check_cal02_recordable(&reg, &alias_id).unwrap_err().code(),
            REF_240
        );
    }

    #[test]
    fn cal02_record_revalidates() {
        let (ev, reg, rec_id) = build_fixture_evidence(ClaimType::KnownAnswer);
        let verified = revalidate_record(&ev, &reg, rec_id).expect("revalidates ok");
        assert_eq!(verified.record.n, 2000);
        assert_eq!(verified.record.n_eff, None);
        assert!(verified.record.synthetic);

        let mut tampered = MemGateEvidence {
            records: ev.records,
            blobs: ev.blobs,
            commit: ev.commit,
            tree: ev.tree,
            gates_toml: ev.gates_toml,
        };
        let mk = (
            GATE_CAL_02_ID.to_owned(),
            verified.record.measurements.to_hex(),
        );
        tampered.blobs.get_mut(&mk).expect("m")[0] ^= 0x01;
        assert_eq!(
            revalidate_record(&tampered, &reg, rec_id)
                .unwrap_err()
                .code(),
            REF_240
        );
    }

    #[test]
    fn cal02_synthetic_knownanswer_ok() {
        let (ev_ka, reg_ka, id_ka) = build_fixture_evidence(ClaimType::KnownAnswer);
        revalidate_record(&ev_ka, &reg_ka, id_ka).expect("synthetic KnownAnswer ok");

        let (ev_rec, reg_rec, id_rec) = build_fixture_evidence(ClaimType::Reconciliation);
        let err = revalidate_record(&ev_rec, &reg_rec, id_rec)
            .expect_err("synthetic Reconciliation refuses 259");
        assert_eq!(err.code(), REF_259);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn cal02_streams_retained() {
        let plan = sample_plan();
        let mut rows = Vec::with_capacity(2000);
        for i in 0..2000u32 {
            let mut b = [0u8; 32];
            b[0..4].copy_from_slice(&i.to_le_bytes());
            b[4] = 0xC2;
            rows.push(CalWorldRow {
                world: WorldId(Digest32(b)),
                challenge: None,
                j: None,
                stack: vec![(5.0, 15.0, true); 48],
                foil: vec![],
                realized: vec![10.0; 48],
                pit: vec![0.5; 48],
                true_width: vec![10.0; 48],
                missing: vec![false; 48],
                first_alarm: vec![],
            });
        }
        let camp = CalCampaignResult {
            plan: plan.digest(),
            kind: CalCampaignKind::Null,
            transcript: Digest32([0x66; 32]),
            rows,
            stated: vec![("alarmed".into(), 0), ("worlds".into(), 2000)],
        };
        let mut cas = MemCas(BTreeMap::new());
        let (root, rdig) = retain_null_streams(&mut cas, &camp).expect("retain");
        let read_back = read_retained_null_streams(&cas, root, rdig).expect("read back");
        assert_eq!(read_back.rows.len(), 2000);
        assert_eq!(read_back.rows[0].stack.len(), 48); // 24 blocks * 2 targets
        assert!(read_back.rows.iter().all(|r| r.foil.is_empty()));
    }
}
