#![forbid(unsafe_code)]
//! Standalone runner for `e2e/wedge_execution_identity.sh` (`ff-wp-10-o5t.16`, `ff-wp-10-o5t.17`).
//!
//! Runs the complete ordered challenge in a caller-supplied isolated root directory, verifies
//! every positive and negative control using an independent oracle, emits structured NDJSON
//! (`ts`, `bead`, `step`, `input_sha256`, `expected`, `observed`, `verdict`, `exit_code`), and
//! writes the normalized canonical transcript (excluding documented volatile timings only) so
//! repeat runs can be compared byte-for-byte.

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{ControllerDigest, Digest32, FamilyDigest, PolicyDigest, TaskContractDigest};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use fforest_gym::arena::crypto::verify_ed25519;
use fforest_gym::arena::layout::{PrincipalsConfig, SealerLayout, parse_principals_toml};
use fforest_gym::arena::protocol::{CostTable, FixedClock, SealerPlantedFaults, SealerService};
use fforest_gym::arena::toy::scan_bytes_for_canary_digests;
use fforest_gym::arena::workload::{
    BaselineArmSpec, BaselineIdTag, CTX_WORKLOAD_COMMITMENT, ClosedExecutionTranscript,
    ExecutionWorkloadSpec, ForestCampaignConfig, PostAdmissionFault, SIGN_PREFIX_CLOSED_TRANSCRIPT,
    StreamCoordinates, WorkloadCommitment, WorkloadKind,
};
use fforest_gym::wire::{
    Budget, ConfirmationRequest, Disposition, EstimateRequest, Quote, attestation_signing_bytes,
    request_digest,
};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

fn setup_sealer_dir(root: &Path, label: &str) -> (SealerLayout, PrincipalsConfig, u32) {
    let base = root.join(label);
    let _ = fs::remove_dir_all(&base);
    let store = base.join("store");
    let scratch = base.join("scratch");
    let sock = base.join("sock");
    let mut db = fs::DirBuilder::new();
    #[cfg(unix)]
    db.mode(0o700);
    db.recursive(true).create(&store).unwrap();
    db.create(&scratch).unwrap();
    let mut dbs = fs::DirBuilder::new();
    #[cfg(unix)]
    dbs.mode(0o750);
    dbs.create(&sock).unwrap();

    let own = fforest_gym::peer::own_uid();
    let agent_uid = own.wrapping_add(301);
    let principals_path = base.join("sealer_principals.toml");
    let toml = format!(
        "sealer_uid = {own}\n\n[[principal]]\nname = \"wedge-e2e\"\nuid = {agent_uid}\n"
    );
    fs::write(&principals_path, &toml).unwrap();
    let principals = parse_principals_toml("sealer_principals.toml", toml.as_bytes()).unwrap();
    let mut layout = SealerLayout::under_root(own, &base);
    layout.store_dir = store;
    layout.scratch_dir = scratch;
    layout.set_sock_dir(sock);
    layout.principals_path = principals_path;
    (layout, principals, agent_uid)
}

fn store_inventory_hash(store_dir: &Path) -> Digest32 {
    fn walk(root: &Path, dir: &Path, buf: &mut Vec<u8>) {
        let mut entries: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap()).collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let p = entry.path();
            let rel = p.strip_prefix(root).unwrap().to_string_lossy();
            buf.extend_from_slice(rel.as_bytes());
            buf.push(0);
            if p.is_dir() {
                walk(root, &p, buf);
            } else {
                let bytes = fs::read(&p).unwrap();
                buf.extend_from_slice(&hash_bytes(&bytes).0);
            }
        }
    }
    let mut buf = Vec::new();
    walk(store_dir, store_dir, &mut buf);
    Digest32(hash_bytes(&buf).0)
}

fn frozen_slate() -> Vec<BaselineArmSpec> {
    vec![
        BaselineArmSpec { id: BaselineIdTag::Bl0, implementation: Digest32([0x10; 32]), multiplicity: 1 },
        BaselineArmSpec { id: BaselineIdTag::Bl1, implementation: Digest32([0x11; 32]), multiplicity: 1 },
        BaselineArmSpec { id: BaselineIdTag::Bl2, implementation: Digest32([0x12; 32]), multiplicity: 2 },
        BaselineArmSpec { id: BaselineIdTag::Bl3, implementation: Digest32([0x13; 32]), multiplicity: 1 },
        BaselineArmSpec { id: BaselineIdTag::Bl4, implementation: Digest32([0x14; 32]), multiplicity: 1 },
        BaselineArmSpec { id: BaselineIdTag::Bl5, implementation: Digest32([0x15; 32]), multiplicity: 1 },
        BaselineArmSpec { id: BaselineIdTag::Bl6, implementation: Digest32([0x16; 32]), multiplicity: 1 },
        BaselineArmSpec { id: BaselineIdTag::Bl7, implementation: Digest32([0x17; 32]), multiplicity: 1 },
    ]
}

fn base_cfg() -> ForestCampaignConfig {
    ForestCampaignConfig {
        world_name: "Analog-SabinePine-01".to_owned(),
        growth_family_id: "fs1-thin".to_owned(),
        authorized_build: Digest32([0xaa; 32]),
        landbase: Digest32([0xbb; 32]),
        pre_cut_history: Digest32([0xcc; 32]),
        policy: PolicyDigest(Digest32([0x55; 32])),
        procedure: Digest32([0xdd; 32]),
        streams: StreamCoordinates {
            seed_domain: "WEDGE-SABINE-E2E-V1".to_owned(),
            stream_family: Digest32([0xee; 32]),
            replicates: vec![0, 1],
            period_count: 2,
        },
        baseline_slate: frozen_slate(),
        eval_config: Digest32([0x77; 32]),
        hidden_growth_scale_bps: vec![10_200],
        hidden_price_cents_per_m3: vec![3_500],
        score_bias_cents: 0,
        explicit_seed: Some(Digest32([0x31; 32])),
    }
}

fn powered_budget() -> Budget {
    Budget { core_s: 60, clusters: 4, live_calls: 0, mem_mib: 128 }
}

fn make_creq(est: &EstimateRequest, q: &Quote) -> ConfirmationRequest {
    ConfirmationRequest {
        campaign: est.campaign,
        index: q.index,
        candidate: est.candidate,
        budget: est.budget,
        quote: q.id,
        contract: est.contract,
        tighten: est.tighten.clone(),
    }
}

fn independent_oracle(
    tr: &ClosedExecutionTranscript,
    expected_spec: &ExecutionWorkloadSpec,
    pub_key: &[u8; 32],
) -> Result<(), String> {
    let frozen_bytes = canonical::encode(&expected_spec.to_value()).map_err(|e| e.to_string())?;
    let expected_commit = WorkloadCommitment(Digest32::derive(CTX_WORKLOAD_COMMITMENT, &frozen_bytes));
    let mut tr_msg = Vec::from(SIGN_PREFIX_CLOSED_TRANSCRIPT);
    tr_msg.extend_from_slice(&tr.unsigned_payload_bytes());
    if !verify_ed25519(pub_key, &tr_msg, &tr.attestation_sig.0) {
        return Err("invalid_transcript_sig".into());
    }
    let receipt = tr.decode_receipt().map_err(|e| e.to_string())?;
    if !verify_ed25519(pub_key, &attestation_signing_bytes(&receipt), &receipt.sealer.sig.0) {
        return Err("invalid_receipt_sig".into());
    }
    if tr.executed_spec.kind != WorkloadKind::WedgeForest {
        return Err(format!("wrong_kind:{}", tr.executed_spec.kind.as_str()));
    }
    if tr.executed_spec.world_name != "Analog-SabinePine-01" || tr.executed_spec.growth_family_id != "fs1-thin" {
        return Err("wrong_world_or_family".into());
    }
    let obs_bytes = canonical::encode(&tr.executed_spec.to_value()).map_err(|e| e.to_string())?;
    let obs_commit = WorkloadCommitment(Digest32::derive(CTX_WORKLOAD_COMMITMENT, &obs_bytes));
    if obs_commit != expected_commit
        || tr.reconstructed_commitment != expected_commit
        || tr.admitted_commitment != expected_commit
        || receipt.core.executed != ControllerDigest(expected_commit.0)
    {
        return Err("commitment_mismatch".into());
    }
    if tr.quarantined || tr.failure_evidence.is_some() || !tr.replay_matched || receipt.core.disposition != Disposition::Promote {
        return Err("quarantined_or_abstained".into());
    }
    let mut exp = BTreeMap::new();
    for a in &expected_spec.baseline_slate {
        *exp.entry((a.id, a.implementation)).or_insert(0u32) += a.multiplicity;
    }
    let mut got = BTreeMap::new();
    for r in &tr.reconciliation.arms {
        if !r.completed || r.failure_code.is_some() || r.steps_executed == 0 {
            return Err(format!("incomplete_arm:{}", r.id.as_str()));
        }
        *got.entry((r.id, r.implementation)).or_insert(0u32) += 1;
    }
    if got != exp {
        return Err("arm_multiset_mismatch".into());
    }
    Ok(())
}

struct NdjsonLogger<'a> {
    log_path: &'a Path,
    ts: &'a str,
}

impl<'a> NdjsonLogger<'a> {
    fn record(
        &self,
        step: &str,
        input_bytes: &[u8],
        expected: &str,
        observed: &str,
        ok: bool,
        exit_code: i64,
    ) {
        let row = obj([
            ("bead", Value::str("ff-wp-10-o5t.17")),
            ("exit_code", Value::Int(i128::from(exit_code))),
            ("expected", Value::str(expected)),
            ("input_sha256", sha256(input_bytes).to_value()),
            ("observed", Value::str(observed)),
            ("step", Value::str(step)),
            ("ts", Value::str(self.ts)),
            ("verdict", Value::str(if ok { "pass" } else { "fail" })),
        ]);
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.log_path)
            .unwrap();
        let line = canonical::encode(&row).unwrap();
        f.write_all(&line).unwrap();
        f.write_all(b"\n").unwrap();
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 4 {
        eprintln!("usage: wedge_execution_identity_runner <work_dir> <ndjson_log> <norm_out> <ts>");
        return ExitCode::from(2);
    }
    let work = PathBuf::from(&args[0]);
    let log_path = PathBuf::from(&args[1]);
    let norm_out = PathBuf::from(&args[2]);
    let ts = &args[3];
    let log = NdjsonLogger {
        log_path: &log_path,
        ts,
    };
    let contract = TaskContractDigest(Digest32([0x21; 32]));
    let family = FamilyDigest(Digest32([0x22; 32]));
    let mut failures = 0u32;

    // Step 1: Clean WedgeForest control + pre-close 610 + canary check.
    let (layout_f, principals_f, agent_f) = setup_sealer_dir(&work, "clean_forest");
    let mut svc_f = SealerService::start_with_principals(
        layout_f.clone(),
        principals_f.clone(),
        FixedClock::new(ForestTime::from_micros(1_700_000_000_000_000)),
        CostTable::default(),
        SealerPlantedFaults::default(),
    )
    .unwrap();
    let cfg = base_cfg();
    let open_f = svc_f.open_forest_campaign(contract, family, vec![], cfg.clone()).unwrap();
    let inv0 = store_inventory_hash(&layout_f.store_dir);

    let est_f = EstimateRequest {
        campaign: open_f.campaign_id,
        index: 1,
        candidate: cfg.policy,
        budget: powered_budget(),
        contract,
        tighten: None,
    };

    // Step 1: preflight_underfunded_613 (zero spend, unchanged store)
    let mut est_under = est_f.clone();
    est_under.budget.core_s = 1;
    let err_613 = svc_f.handle_workload_estimate(agent_f, &est_under, open_f.workload_commitment).unwrap_err();
    let ok1 = err_613.code().0 == 613 && err_613.exit().0 == 3 && store_inventory_hash(&layout_f.store_dir) == inv0;
    if !ok1 { failures += 1; }
    log.record("preflight_underfunded_613", b"underfunded", "613/3 zero-spend", &format!("{}/{}", err_613.code().0, err_613.exit().0), ok1, i64::from(err_613.exit().0));

    // Step 2: preflight_wrong_commitment_627 (zero spend, unchanged store)
    let err_627 = svc_f.handle_workload_estimate(agent_f, &est_f, WorkloadCommitment(Digest32([0x99; 32]))).unwrap_err();
    let ok2 = err_627.code().0 == 627 && err_627.exit().0 == 6 && store_inventory_hash(&layout_f.store_dir) == inv0;
    if !ok2 { failures += 1; }
    log.record("preflight_wrong_commitment_627", b"wrong-commit", "627/6 zero-spend", &format!("{}/{}", err_627.code().0, err_627.exit().0), ok2, i64::from(err_627.exit().0));

    // Step 3: clean_forest_admit_and_preclose_610
    let q1 = svc_f.handle_workload_estimate(agent_f, &est_f, open_f.workload_commitment).unwrap();
    let mut est_stale = est_f.clone();
    est_stale.budget.core_s += 1;
    let q_stale = svc_f.handle_workload_estimate(agent_f, &est_stale, open_f.workload_commitment).unwrap();
    let creq1 = make_creq(&est_f, &q1);
    let raw1 = creq1.to_canonical();
    let rdig1 = request_digest(agent_f, &creq1);
    let res1 = svc_f.handle_workload_commit_observed(agent_f, &creq1, &raw1, open_f.workload_commitment, |_| Ok(())).unwrap();
    let pre_610 = svc_f.handle_receipt_details(agent_f, rdig1).unwrap_err();
    let pre_610_json = String::from_utf8(canonical::encode(&pre_610.to_value()).unwrap()).unwrap();
    let pre_code_ok =
        pre_610.code().0 == 610 || (pre_610.code().0 == 629 && pre_610_json.contains("ref610"));
    let ok3 = res1.index == 1 && pre_code_ok && pre_610.exit().0 == 6;
    if !ok3 { failures += 1; }
    log.record("clean_forest_admit_and_preclose_610", &raw1, "admit=1 preclose=610_or_629ref610/6", &format!("admit={} preclose={}/{}", res1.index, pre_610.code().0, pre_610.exit().0), ok3, 0);

    // Step 4: moved_head_refused_627 (zero extra spend, unchanged store)
    let inv_after_admit = store_inventory_hash(&layout_f.store_dir);
    let creq_stale = make_creq(&est_stale, &q_stale);
    let err_moved = svc_f.handle_workload_commit_observed(agent_f, &creq_stale, &creq_stale.to_canonical(), open_f.workload_commitment, |_| Ok(())).unwrap_err();
    let ok4 = err_moved.code().0 == 627 && svc_f.campaign_next_index(open_f.campaign_id) == Some(2) && store_inventory_hash(&layout_f.store_dir) == inv_after_admit;
    if !ok4 { failures += 1; }
    log.record("moved_head_refused_627", &creq_stale.to_canonical(), "627/6 no-extra-spend", &format!("{}/{}", err_moved.code().0, err_moved.exit().0), ok4, i64::from(err_moved.exit().0));

    // Step 5: clean_forest_oracle_accept
    svc_f.clock().advance_us(61_000_000);
    let _ = svc_f.handle_receipt(agent_f, rdig1).unwrap();
    svc_f.close_campaign(open_f.campaign_id, None).unwrap();
    let tr_f = svc_f.handle_receipt_details(agent_f, rdig1).unwrap();
    let oracle_f = independent_oracle(&tr_f, &open_f.authorized_spec, &open_f.published_keys.attestation_public_key);
    let canaries_f = scan_bytes_for_canary_digests(&tr_f.to_p8_bytes().unwrap(), &open_f.canary_digests);
    let ok5 = oracle_f.is_ok() && canaries_f.is_empty();
    if !ok5 { failures += 1; }
    log.record("clean_forest_oracle_accept", &tr_f.unsigned_payload_bytes(), "accept canaries=0", &format!("oracle={:?} canaries={}", oracle_f, canaries_f.len()), ok5, 0);

    // Step 6: restart_and_post_disclosure_retry (zero double spend + byte-identical normalized transcript)
    drop(svc_f);
    let mut svc_re = SealerService::start_with_principals(
        layout_f,
        principals_f,
        FixedClock::new(ForestTime::from_micros(1_700_000_062_000_000)),
        CostTable::default(),
        SealerPlantedFaults::default(),
    )
    .unwrap();
    let retry_res = svc_re.handle_workload_commit_observed(agent_f, &creq1, &raw1, open_f.workload_commitment, |_| Ok(())).unwrap();
    let tr_re = svc_re.handle_receipt_details(agent_f, rdig1).unwrap();
    let norm_a = tr_f.normalized_for_replay().to_p8_bytes().unwrap();
    let norm_b = tr_re.normalized_for_replay().to_p8_bytes().unwrap();
    let ok6 = retry_res == res1 && svc_re.campaign_alpha_spent(open_f.campaign_id).unwrap().len() == 1 && norm_a == norm_b;
    if !ok6 { failures += 1; }
    log.record("restart_and_post_disclosure_retry", &norm_a, "retry=orig spends=1 norm_eq=true", &format!("retry_eq={} spends={} norm_eq={}", retry_res == res1, svc_re.campaign_alpha_spent(open_f.campaign_id).unwrap().len(), norm_a == norm_b), ok6, 0);

    // Step 7: authentic_toy_same_score_rejected
    let (layout_t, principals_t, agent_t) = setup_sealer_dir(&work, "toy_same_score");
    let mut svc_t = SealerService::start_with_principals(
        layout_t, principals_t, FixedClock::new(ForestTime::from_micros(1_700_000_000_000_000)), CostTable::default(), SealerPlantedFaults::default(),
    ).unwrap();
    let open_t = svc_t.open_campaign(contract, family, vec![], vec![10, 20], vec![0, 1], Some(Digest32([0x31; 32]))).unwrap();
    svc_t.set_toy_visible_score(open_t.campaign_id, tr_f.visible_score_cents);
    let est_t = EstimateRequest { campaign: open_t.campaign_id, index: 1, candidate: cfg.policy, budget: powered_budget(), contract, tighten: None };
    let q_t = svc_t.handle_estimate(agent_t, &est_t).unwrap();
    let creq_t = make_creq(&est_t, &q_t);
    let rdig_t = request_digest(agent_t, &creq_t);
    svc_t.handle_commit_observed(agent_t, &creq_t, &creq_t.to_canonical(), |_| Ok(())).unwrap();
    svc_t.clock().advance_us(61_000_000);
    svc_t.close_campaign(open_t.campaign_id, None).unwrap();
    let tr_t = svc_t.handle_receipt_details(agent_t, rdig_t).unwrap();
    let toy_err = independent_oracle(&tr_t, &open_f.authorized_spec, &open_t.published_keys.attestation_public_key).unwrap_err();
    let ok7 = tr_t.visible_score_cents == tr_f.visible_score_cents && toy_err == "wrong_kind:ToyM0";
    if !ok7 { failures += 1; }
    log.record("authentic_toy_same_score_rejected", &tr_t.unsigned_payload_bytes(), "same_score reject=wrong_kind:ToyM0", &format!("same_score={} reject={toy_err}", tr_t.visible_score_cents == tr_f.visible_score_cents), ok7, 0);

    // Steps 8-13: All 6 planted post-admission defects caught & quarantined with spend preserved!
    let faults: [(&str, PostAdmissionFault); 6] = [
        ("defect_swap_world", PostAdmissionFault::SwapWorldName("Wrong-World".into())),
        ("defect_swap_baseline_impl", PostAdmissionFault::SwapBaselineImpl { id: BaselineIdTag::Bl6, wrong_impl: Digest32([0xfe; 32]) }),
        ("defect_swap_history_cut", PostAdmissionFault::SwapHistoryCut(Digest32([0xfd; 32]))),
        ("defect_swap_seed_coords", PostAdmissionFault::SwapSeedCoordinates("WRONG-SEED".into())),
        ("defect_missing_arm_dup", PostAdmissionFault::ReplaceMissingArmWithDuplicate { drop_id: BaselineIdTag::Bl3, dup_id: BaselineIdTag::Bl2 }),
        ("defect_capacity_interrupt", PostAdmissionFault::CapacityLimitInterruption { fail_after_arms: 4 }),
    ];
    for (step_name, fault) in faults {
        let (l, p, a) = setup_sealer_dir(&work, step_name);
        let mut s = SealerService::start_with_principals(
            l, p, FixedClock::new(ForestTime::from_micros(1_700_000_000_000_000)), CostTable::default(), SealerPlantedFaults::default(),
        ).unwrap();
        s.set_post_admission_fault(fault);
        let o = s.open_forest_campaign(contract, family, vec![], cfg.clone()).unwrap();
        let e = EstimateRequest { campaign: o.campaign_id, index: 1, candidate: cfg.policy, budget: powered_budget(), contract, tighten: None };
        let q = s.handle_workload_estimate(a, &e, o.workload_commitment).unwrap();
        let c = make_creq(&e, &q);
        let rd = request_digest(a, &c);
        s.handle_workload_commit_observed(a, &c, &c.to_canonical(), o.workload_commitment, |_| Ok(())).unwrap();
        s.clock().advance_us(61_000_000);
        s.close_campaign(o.campaign_id, None).unwrap();
        let tr = s.handle_receipt_details(a, rd).unwrap();
        let rej = independent_oracle(&tr, &o.authorized_spec, &o.published_keys.attestation_public_key);
        let spends = s.campaign_alpha_spent(o.campaign_id).unwrap().len();
        let ok = tr.quarantined && spends == 1 && rej.is_err();
        if !ok { failures += 1; }
        log.record(step_name, &tr.unsigned_payload_bytes(), "quarantined spends=1 oracle=reject", &format!("quarantined={} spends={spends} oracle={rej:?}", tr.quarantined), ok, 0);
    }

    // Step 14: sibling_futures_public_invariance
    let (la, pa, aa) = setup_sealer_dir(&work, "sib_a");
    let (lb, pb, ab) = setup_sealer_dir(&work, "sib_b");
    let mut sa = SealerService::start_with_principals(la, pa, FixedClock::new(ForestTime::from_micros(1_700_000_000_000_000)), CostTable::default(), SealerPlantedFaults::default()).unwrap();
    let mut sb = SealerService::start_with_principals(lb, pb, FixedClock::new(ForestTime::from_micros(1_700_000_000_000_000)), CostTable::default(), SealerPlantedFaults::default()).unwrap();
    let mut ca = cfg.clone();
    ca.hidden_growth_scale_bps = vec![9_000];
    ca.hidden_price_cents_per_m3 = vec![2_400];
    let mut cb = cfg.clone();
    cb.hidden_growth_scale_bps = vec![12_500];
    cb.hidden_price_cents_per_m3 = vec![4_900];
    let oa = sa.open_forest_campaign(contract, family, vec![], ca).unwrap();
    let ob = sb.open_forest_campaign(contract, family, vec![], cb).unwrap();
    let ea = EstimateRequest { campaign: oa.campaign_id, index: 1, candidate: cfg.policy, budget: powered_budget(), contract, tighten: None };
    let eb = EstimateRequest { campaign: ob.campaign_id, index: 1, candidate: cfg.policy, budget: powered_budget(), contract, tighten: None };
    let qa = sa.handle_workload_estimate(aa, &ea, oa.workload_commitment).unwrap();
    let qb = sb.handle_workload_estimate(ab, &eb, ob.workload_commitment).unwrap();
    let cra = make_creq(&ea, &qa);
    let crb = make_creq(&eb, &qb);
    sa.handle_workload_commit_observed(aa, &cra, &cra.to_canonical(), oa.workload_commitment, |_| Ok(())).unwrap();
    sb.handle_workload_commit_observed(ab, &crb, &crb.to_canonical(), ob.workload_commitment, |_| Ok(())).unwrap();
    let rda = request_digest(aa, &cra);
    let rdb = request_digest(ab, &crb);
    let obs_eq = sa.public_observation(rda) == sb.public_observation(rdb);
    let ref_eq = canonical::encode(&sa.handle_receipt_details(aa, rda).unwrap_err().to_value()).unwrap()
        == canonical::encode(&sb.handle_receipt_details(ab, rdb).unwrap_err().to_value()).unwrap();
    let ok14 = obs_eq && ref_eq;
    if !ok14 { failures += 1; }
    log.record("sibling_futures_public_invariance", b"sibling-futures", "obs_eq=true ref_eq=true", &format!("obs_eq={obs_eq} ref_eq={ref_eq}"), ok14, 0);

    // Emit normalized deterministic summary (excludes per-run random sealer keys/sig/timings,
    // preserving exact deterministic workload execution outputs for repeat-run parity!).
    let norm_doc = obj([
        ("completed_arms", tr_f.reconciliation.completed_arms.to_value()),
        ("expected_arms", tr_f.reconciliation.expected_total_arms.to_value()),
        ("failed_arms", tr_f.reconciliation.failed_arms.to_value()),
        ("growth_family", tr_f.executed_spec.growth_family_id.to_value()),
        ("kind", tr_f.executed_spec.kind.to_value()),
        ("quarantined", Value::Bool(tr_f.quarantined)),
        ("replay_matched", Value::Bool(tr_f.replay_matched)),
        ("steps_executed", tr_f.steps_executed.to_value()),
        ("visible_score_cents", Value::Int(i128::from(tr_f.visible_score_cents))),
        ("world_name", tr_f.executed_spec.world_name.to_value()),
    ]);
    fs::write(&norm_out, canonical::encode(&norm_doc).unwrap()).unwrap();

    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
