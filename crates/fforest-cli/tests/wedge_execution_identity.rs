//! Independent execution-identity verification oracle and negative-control suite
//! (`ff-wp-10-o5t.16`, `ff-wp-10-o5t.17`).
//!
//! This test crate sits outside `fforest_gym::arena` (cannot access `SealedTruth::mint`/`open`)
//! and independently derives expected commitments, verifies Ed25519 attestations, reconciles the
//! exact `BL-0..BL-7` arm multiset, and rejects authentic toy receipts with the exact same
//! visible wedge score as well as every planted substitution, duplicate-arm swap, and capacity
//! interruption.

#![forbid(unsafe_code)]

use fforest_core::canonical::{self, Canonical};
use fforest_core::ids::{ControllerDigest, Digest32, FamilyDigest, PolicyDigest, TaskContractDigest};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::time::ForestTime;
use fforest_gym::arena::crypto::verify_ed25519;
use fforest_gym::arena::layout::{PrincipalsConfig, SealerLayout, parse_principals_toml};
use fforest_gym::arena::protocol::{
    CostTable, FixedClock, SealerPlantedFaults, SealerService,
};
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
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

struct ScratchRoot(PathBuf);

impl ScratchRoot {
    fn new(label: &str) -> Self {
        let mut db = fs::DirBuilder::new();
        #[cfg(unix)]
        db.mode(0o700);
        let tmp = std::env::temp_dir();
        let mut seq = 0u64;
        loop {
            let p = tmp.join(format!("ff-wedge-id-{}-{seq}-{label}", std::process::id()));
            match db.create(&p) {
                Ok(()) => return Self(p),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => seq += 1,
                Err(e) => panic!("cannot create {}: {e}", p.display()),
            }
        }
    }
}

impl Drop for ScratchRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct SealerFixture {
    _root: ScratchRoot,
    layout: SealerLayout,
    principals: PrincipalsConfig,
    agent_uid: u32,
}

impl SealerFixture {
    fn new(label: &str) -> Self {
        let root = ScratchRoot::new(label);
        let store = root.0.join("store");
        let scratch = root.0.join("scratch");
        let sock = root.0.join("sock");
        let mut db = fs::DirBuilder::new();
        #[cfg(unix)]
        db.mode(0o700);
        db.create(&store).unwrap();
        db.create(&scratch).unwrap();
        let mut db_sock = fs::DirBuilder::new();
        #[cfg(unix)]
        db_sock.mode(0o750);
        db_sock.create(&sock).unwrap();

        let own = fforest_gym::peer::own_uid();
        let agent_uid = own.wrapping_add(201);
        let principals_path = root.0.join("sealer_principals.toml");
        let toml = format!(
            "sealer_uid = {own}\n\n[[principal]]\nname = \"wedge-agent\"\nuid = {agent_uid}\n"
        );
        fs::write(&principals_path, &toml).unwrap();
        let principals = parse_principals_toml("sealer_principals.toml", toml.as_bytes()).unwrap();
        let mut layout = SealerLayout::under_root(own, &root.0);
        layout.store_dir = store;
        layout.scratch_dir = scratch;
        layout.set_sock_dir(sock);
        layout.principals_path = principals_path;
        Self {
            _root: root,
            layout,
            principals,
            agent_uid,
        }
    }

    fn start(&self, now_us: i64) -> SealerService<FixedClock> {
        SealerService::start_with_principals(
            self.layout.clone(),
            self.principals.clone(),
            FixedClock::new(ForestTime::from_micros(now_us)),
            CostTable::default(),
            SealerPlantedFaults::default(),
        )
        .unwrap()
    }

    /// Snapshot sorted `(relative_path, blake3_digest)` inventory of `store_dir` to prove
    /// zero-effect preflight refusals touch nothing on disk.
    fn store_inventory(&self) -> Vec<(String, Digest32)> {
        fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Digest32)>) {
            let mut entries: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap()).collect();
            entries.sort_by_key(|e| e.file_name());
            for entry in entries {
                let p = entry.path();
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
                if p.is_dir() {
                    walk(root, &p, out);
                } else {
                    let bytes = fs::read(&p).unwrap();
                    out.push((rel, Digest32(hash_bytes(&bytes).0)));
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.layout.store_dir, &self.layout.store_dir, &mut out);
        out
    }
}

fn frozen_wedge_slate() -> Vec<BaselineArmSpec> {
    vec![
        BaselineArmSpec {
            id: BaselineIdTag::Bl0,
            implementation: Digest32([0x10; 32]),
            multiplicity: 1,
        },
        BaselineArmSpec {
            id: BaselineIdTag::Bl1,
            implementation: Digest32([0x11; 32]),
            multiplicity: 1,
        },
        BaselineArmSpec {
            id: BaselineIdTag::Bl2,
            implementation: Digest32([0x12; 32]),
            multiplicity: 2,
        },
        BaselineArmSpec {
            id: BaselineIdTag::Bl3,
            implementation: Digest32([0x13; 32]),
            multiplicity: 1,
        },
        BaselineArmSpec {
            id: BaselineIdTag::Bl4,
            implementation: Digest32([0x14; 32]),
            multiplicity: 1,
        },
        BaselineArmSpec {
            id: BaselineIdTag::Bl5,
            implementation: Digest32([0x15; 32]),
            multiplicity: 1,
        },
        BaselineArmSpec {
            id: BaselineIdTag::Bl6,
            implementation: Digest32([0x16; 32]),
            multiplicity: 1,
        },
        BaselineArmSpec {
            id: BaselineIdTag::Bl7,
            implementation: Digest32([0x17; 32]),
            multiplicity: 1,
        },
    ]
}

fn base_forest_config(seed_byte: u8) -> ForestCampaignConfig {
    ForestCampaignConfig {
        world_name: "Analog-SabinePine-01".to_owned(),
        growth_family_id: "fs1-thin".to_owned(),
        authorized_build: Digest32([0xaa; 32]),
        landbase: Digest32([0xbb; 32]),
        pre_cut_history: Digest32([0xcc; 32]),
        policy: PolicyDigest(Digest32([0x55; 32])),
        procedure: Digest32([0xdd; 32]),
        streams: StreamCoordinates {
            seed_domain: "WEDGE-SABINE-SIBLING-V1".to_owned(),
            stream_family: Digest32([0xee; 32]),
            replicates: vec![0, 1],
            period_count: 2,
        },
        baseline_slate: frozen_wedge_slate(),
        eval_config: Digest32([0x77; 32]),
        hidden_growth_scale_bps: vec![10_200],
        hidden_price_cents_per_m3: vec![3_500],
        score_bias_cents: 0,
        explicit_seed: Some(Digest32([seed_byte; 32])),
    }
}

fn powered_budget() -> Budget {
    Budget {
        core_s: 60,
        clusters: 4,
        live_calls: 0,
        mem_mib: 128,
    }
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

/// Independent verification oracle — does NOT share `SealerService` decision logic or call
/// `ExecutionWorkloadSpec::commitment()` or `reconcile_arm_slate()`.
///
/// Independently constructs the frozen expected commitment from raw P-8 bytes, checks BOTH
/// Ed25519 signatures, verifies `WedgeForest` / `Analog-SabinePine-01` / `fs1-thin`, and
/// independently verifies exact `(BaselineIdTag, implementation_digest)` multiplicities.
fn independent_verify_wedge_transcript(
    transcript: &ClosedExecutionTranscript,
    expected_frozen_spec: &ExecutionWorkloadSpec,
    sealer_attestation_pub: &[u8; 32],
) -> Result<(), String> {
    // 1. Independently compute expected workload commitment from canonical P-8 bytes.
    let frozen_bytes = canonical::encode(&expected_frozen_spec.to_value())
        .map_err(|e| format!("oracle.encode_frozen: {e}"))?;
    let expected_commit = WorkloadCommitment(Digest32::derive(CTX_WORKLOAD_COMMITMENT, &frozen_bytes));

    // 2. Independently verify Ed25519 signature on ClosedExecutionTranscript.
    let mut tr_msg = Vec::from(SIGN_PREFIX_CLOSED_TRANSCRIPT);
    tr_msg.extend_from_slice(&transcript.unsigned_payload_bytes());
    if !verify_ed25519(sealer_attestation_pub, &tr_msg, &transcript.attestation_sig.0) {
        return Err("oracle.invalid_transcript_signature".to_owned());
    }

    // 3. Independently verify Ed25519 signature on embedded FMT-RECEIPT-1 Receipt.
    let receipt = transcript
        .decode_receipt()
        .map_err(|e| format!("oracle.decode_receipt: {e}"))?;
    let rec_msg = attestation_signing_bytes(&receipt);
    if !verify_ed25519(sealer_attestation_pub, &rec_msg, &receipt.sealer.sig.0) {
        return Err("oracle.invalid_receipt_signature".to_owned());
    }

    // 4. Reject non-WedgeForest kinds (including authentic M0 ToyM0 receipts with same score!).
    if transcript.executed_spec.kind != WorkloadKind::WedgeForest {
        return Err(format!(
            "oracle.wrong_workload_kind:{}",
            transcript.executed_spec.kind.as_str()
        ));
    }
    if transcript.executed_spec.world_name != "Analog-SabinePine-01" {
        return Err(format!(
            "oracle.wrong_world:{}",
            transcript.executed_spec.world_name
        ));
    }
    if transcript.executed_spec.growth_family_id != "fs1-thin" {
        return Err(format!(
            "oracle.wrong_growth_family:{}",
            transcript.executed_spec.growth_family_id
        ));
    }

    // 5. Independently verify reconstructed & admitted commitments and ReceiptCore.executed join.
    let observed_spec_bytes = canonical::encode(&transcript.executed_spec.to_value())
        .map_err(|e| format!("oracle.encode_obs: {e}"))?;
    let recomputed_obs =
        WorkloadCommitment(Digest32::derive(CTX_WORKLOAD_COMMITMENT, &observed_spec_bytes));
    if recomputed_obs != expected_commit {
        return Err("oracle.executed_spec_mismatch".to_owned());
    }
    if transcript.reconstructed_commitment != expected_commit {
        return Err("oracle.reconstructed_commitment_mismatch".to_owned());
    }
    if transcript.admitted_commitment != expected_commit {
        return Err("oracle.admitted_commitment_mismatch".to_owned());
    }
    if receipt.core.executed != ControllerDigest(expected_commit.0) {
        return Err("oracle.receipt_core_executed_mismatch".to_owned());
    }

    // 6. Reject quarantined, failed-replay, or non-Promote receipts.
    if transcript.quarantined || transcript.failure_evidence.is_some() {
        return Err(format!(
            "oracle.quarantined:{:?}",
            transcript.failure_evidence
        ));
    }
    if !transcript.replay_matched {
        return Err("oracle.replay_not_matched".to_owned());
    }
    if receipt.core.disposition != Disposition::Promote {
        return Err("oracle.disposition_not_promote".to_owned());
    }
    if transcript.steps_executed == 0 {
        return Err("oracle.zero_steps_executed".to_owned());
    }

    // 7. Independently verify exact arm multiset `(BaselineIdTag, implementation) -> count`.
    let mut expected_counts: BTreeMap<(BaselineIdTag, Digest32), u32> = BTreeMap::new();
    for arm in &expected_frozen_spec.baseline_slate {
        *expected_counts
            .entry((arm.id, arm.implementation))
            .or_insert(0) += arm.multiplicity;
    }
    let mut observed_counts: BTreeMap<(BaselineIdTag, Digest32), u32> = BTreeMap::new();
    for row in &transcript.reconciliation.arms {
        if !row.completed || row.failure_code.is_some() || row.steps_executed == 0 {
            return Err(format!("oracle.incomplete_arm:{}", row.id.as_str()));
        }
        *observed_counts
            .entry((row.id, row.implementation))
            .or_insert(0) += 1;
    }
    if observed_counts != expected_counts {
        return Err("oracle.arm_multiset_mismatch".to_owned());
    }
    Ok(())
}

#[test]
fn authentic_toy_receipt_with_identical_wedge_score_is_rejected() {
    let f_forest = SealerFixture::new("clean-forest");
    let mut svc_forest = f_forest.start(1_700_000_000_000_000);
    let contract = TaskContractDigest(Digest32([0x21; 32]));
    let family = FamilyDigest(Digest32([0x22; 32]));
    let cfg = base_forest_config(0x31);
    let opened_f = svc_forest
        .open_forest_campaign(contract, family, vec![], cfg.clone())
        .unwrap();

    let est_f = EstimateRequest {
        campaign: opened_f.campaign_id,
        index: 1,
        candidate: cfg.policy,
        budget: powered_budget(),
        contract,
        tighten: None,
    };
    let q_f = svc_forest
        .handle_workload_estimate(f_forest.agent_uid, &est_f, opened_f.workload_commitment)
        .unwrap();
    let creq_f = make_creq(&est_f, &q_f);
    let raw_f = creq_f.to_canonical();
    let rdig_f = request_digest(f_forest.agent_uid, &creq_f);
    let res_f = svc_forest
        .handle_workload_commit_observed(
            f_forest.agent_uid,
            &creq_f,
            &raw_f,
            opened_f.workload_commitment,
            |_| Ok(()),
        )
        .unwrap();
    assert_eq!(res_f.index, 1);

    // Pre-close details MUST refuse exit-6 (FFOREST-REF-610 once owned, or M0 adapter 629/.ref610).
    let pre_err = svc_forest
        .handle_receipt_details(f_forest.agent_uid, rdig_f)
        .unwrap_err();
    let pre_json = String::from_utf8(canonical::encode(&pre_err.to_value()).unwrap()).unwrap();
    assert!(
        pre_err.code().0 == 610 || (pre_err.code().0 == 629 && pre_json.contains("ref610")),
        "expected pre-close 610 or 629/ref610 refusal, got {pre_json}"
    );
    assert_eq!(pre_err.exit().0, 6);

    // Release receipt after budget deadline, then close campaign to authorize transcript details.
    svc_forest.clock().advance_us(61_000_000);
    let _rec_f = svc_forest.handle_receipt(f_forest.agent_uid, rdig_f).unwrap();
    svc_forest.close_campaign(opened_f.campaign_id, None).unwrap();
    let tr_forest = svc_forest
        .handle_receipt_details(f_forest.agent_uid, rdig_f)
        .unwrap();

    // Independent oracle ACCEPTS clean forest control, and ZERO canaries leak into transcript!
    independent_verify_wedge_transcript(
        &tr_forest,
        &opened_f.authorized_spec,
        &opened_f.published_keys.attestation_public_key,
    )
    .expect("clean wedge forest control must pass independent oracle");
    assert!(
        scan_bytes_for_canary_digests(&tr_forest.to_p8_bytes().unwrap(), &opened_f.canary_digests)
            .is_empty()
    );
    assert!(tr_forest.steps_executed >= 9);
    assert_eq!(tr_forest.reconciliation.expected_total_arms, 9);
    assert_eq!(tr_forest.reconciliation.completed_arms, 9);
    assert_eq!(tr_forest.reconciliation.failed_arms, 0);

    // Now build an AUTHENTIC, validly signed M0 ToyM0 execution with the EXACT SAME visible wedge score!
    let f_toy = SealerFixture::new("score-matched-toy");
    let mut svc_toy = f_toy.start(1_700_000_000_000_000);
    let opened_t = svc_toy
        .open_campaign(contract, family, vec![], vec![10, 20, 30], vec![0, 1], Some(Digest32([0x31; 32])))
        .unwrap();
    svc_toy.set_toy_visible_score(opened_t.campaign_id, tr_forest.visible_score_cents);
    let est_t = EstimateRequest {
        campaign: opened_t.campaign_id,
        index: 1,
        candidate: cfg.policy,
        budget: powered_budget(),
        contract,
        tighten: None,
    };
    let q_t = svc_toy.handle_estimate(f_toy.agent_uid, &est_t).unwrap();
    let creq_t = make_creq(&est_t, &q_t);
    let raw_t = creq_t.to_canonical();
    let rdig_t = request_digest(f_toy.agent_uid, &creq_t);
    svc_toy
        .handle_commit_observed(f_toy.agent_uid, &creq_t, &raw_t, |_| Ok(()))
        .unwrap();
    svc_toy.clock().advance_us(61_000_000);
    let _rec_t = svc_toy.handle_receipt(f_toy.agent_uid, rdig_t).unwrap();
    svc_toy.close_campaign(opened_t.campaign_id, None).unwrap();
    let tr_toy = svc_toy
        .handle_receipt_details(f_toy.agent_uid, rdig_t)
        .unwrap();

    // Exact visible score matches byte-for-byte, AND Ed25519 signatures are valid...
    assert_eq!(tr_toy.visible_score_cents, tr_forest.visible_score_cents);
    assert!(verify_ed25519(
        &opened_t.published_keys.attestation_public_key,
        &tr_toy.signing_bytes(),
        &tr_toy.attestation_sig.0
    ));
    // ...YET independent oracle MUST REJECT the authentic toy receipt!
    let reject_err = independent_verify_wedge_transcript(
        &tr_toy,
        &opened_f.authorized_spec,
        &opened_t.published_keys.attestation_public_key,
    )
    .unwrap_err();
    assert!(
        reject_err.contains("oracle.wrong_workload_kind:ToyM0"),
        "expected ToyM0 rejection, got {reject_err}"
    );
}

#[test]
fn planted_post_admission_defects_preserve_spend_quarantine_and_fail_oracle() {
    let contract = TaskContractDigest(Digest32([0x41; 32]));
    let family = FamilyDigest(Digest32([0x42; 32]));
    let cases: [(&str, PostAdmissionFault); 6] = [
        ("swap-world", PostAdmissionFault::SwapWorldName("Wrong-World-99".into())),
        (
            "swap-baseline-impl",
            PostAdmissionFault::SwapBaselineImpl {
                id: BaselineIdTag::Bl6,
                wrong_impl: Digest32([0xfe; 32]),
            },
        ),
        ("swap-history-cut", PostAdmissionFault::SwapHistoryCut(Digest32([0xfd; 32]))),
        (
            "swap-seed-coords",
            PostAdmissionFault::SwapSeedCoordinates("WRONG-SEED-DOMAIN".into()),
        ),
        (
            "missing-arm-dup",
            PostAdmissionFault::ReplaceMissingArmWithDuplicate {
                drop_id: BaselineIdTag::Bl3,
                dup_id: BaselineIdTag::Bl2,
            },
        ),
        (
            "capacity-interrupt",
            PostAdmissionFault::CapacityLimitInterruption { fail_after_arms: 4 },
        ),
    ];

    for (idx, (label, fault)) in cases.into_iter().enumerate() {
        let fix = SealerFixture::new(label);
        let mut svc = fix.start(1_700_000_000_000_000);
        svc.set_post_admission_fault(fault.clone());
        let cfg = base_forest_config(0x50 + idx as u8);
        let opened = svc
            .open_forest_campaign(contract, family, vec![], cfg.clone())
            .unwrap();
        let est = EstimateRequest {
            campaign: opened.campaign_id,
            index: 1,
            candidate: cfg.policy,
            budget: powered_budget(),
            contract,
            tighten: None,
        };
        let q = svc
            .handle_workload_estimate(fix.agent_uid, &est, opened.workload_commitment)
            .unwrap();
        let creq = make_creq(&est, &q);
        let raw = creq.to_canonical();
        let rdig = request_digest(fix.agent_uid, &creq);
        let res = svc
            .handle_workload_commit_observed(
                fix.agent_uid,
                &creq,
                &raw,
                opened.workload_commitment,
                |_| Ok(()),
            )
            .unwrap();
        // Spend IS preserved (exactly 1 admission, 1 alpha spend, 4 slots reserved; no auto-retry).
        assert_eq!(svc.campaign_next_index(opened.campaign_id), Some(2), "{label}");
        assert_eq!(svc.campaign_alpha_spent(opened.campaign_id).unwrap().len(), 1, "{label}");
        assert_eq!(svc.campaign_slots_reserved(opened.campaign_id), Some(4), "{label}");
        // Retrying the exact request returns the same quarantined job without spending twice.
        let retry = svc
            .handle_workload_commit_observed(
                fix.agent_uid,
                &creq,
                &raw,
                opened.workload_commitment,
                |_| Ok(()),
            )
            .unwrap();
        assert_eq!(retry, res, "{label}");
        assert_eq!(svc.campaign_next_index(opened.campaign_id), Some(2), "{label}");

        svc.clock().advance_us(61_000_000);
        let receipt = svc.handle_receipt(fix.agent_uid, rdig).unwrap();
        if matches!(fault, PostAdmissionFault::CapacityLimitInterruption { .. }) {
            assert_eq!(receipt.core.disposition, Disposition::BudgetExhausted, "{label}");
        } else {
            assert!(
                matches!(receipt.core.disposition, Disposition::Ineligible(_)),
                "{label}: expected Ineligible disposition, got {:?}",
                receipt.core.disposition
            );
        }

        svc.close_campaign(opened.campaign_id, None).unwrap();
        let tr = svc.handle_receipt_details(fix.agent_uid, rdig).unwrap();
        assert!(tr.quarantined, "{label} must be quarantined");
        assert!(tr.failure_evidence.is_some(), "{label} must retain immutable failure evidence");
        if matches!(fault, PostAdmissionFault::ReplaceMissingArmWithDuplicate { .. }) {
            // Total completed count stayed 9, yet reconciliation caught missing BL-3 & extra BL-2!
            assert_eq!(tr.reconciliation.completed_arms, 9);
            assert_eq!(tr.reconciliation.expected_total_arms, 9);
            assert!(!tr.reconciliation.matched);
            assert!(tr.reconciliation.missing_identities.iter().any(|m| m.id == BaselineIdTag::Bl3));
            assert!(tr.reconciliation.extra_identities.iter().any(|e| e.id == BaselineIdTag::Bl2));
        }
        if matches!(fault, PostAdmissionFault::CapacityLimitInterruption { .. }) {
            assert_eq!(tr.reconciliation.completed_arms, 4);
            assert_eq!(tr.reconciliation.failed_arms, 5);
        }

        let oracle_err = independent_verify_wedge_transcript(
            &tr,
            &opened.authorized_spec,
            &opened.published_keys.attestation_public_key,
        )
        .unwrap_err();
        assert!(!oracle_err.is_empty(), "{label} must be rejected by independent oracle");
    }
}

#[test]
fn preflight_zero_spend_restart_recovery_and_sibling_non_leakage() {
    let contract = TaskContractDigest(Digest32([0x61; 32]));
    let family = FamilyDigest(Digest32([0x62; 32]));

    // 1. Preflight mismatches (wrong workload commitment, underfunded 613, moved head 627) spend ZERO
    //    and leave the sealer store inventory completely unchanged!
    let fix = SealerFixture::new("preflight-restart");
    let mut svc = fix.start(1_700_000_000_000_000);
    let cfg = base_forest_config(0x71);
    let opened = svc
        .open_forest_campaign(contract, family, vec![], cfg.clone())
        .unwrap();
    let inv_before = fix.store_inventory();

    let est_ok = EstimateRequest {
        campaign: opened.campaign_id,
        index: 1,
        candidate: cfg.policy,
        budget: powered_budget(),
        contract,
        tighten: None,
    };
    let wrong_commit = WorkloadCommitment(Digest32([0x99; 32]));
    let err_wrong = svc
        .handle_workload_estimate(fix.agent_uid, &est_ok, wrong_commit)
        .unwrap_err();
    assert_eq!(err_wrong.code().0, 627);
    assert_eq!(err_wrong.exit().0, 6);

    let mut est_under = est_ok.clone();
    est_under.budget.core_s = 1;
    let err_under = svc
        .handle_workload_estimate(fix.agent_uid, &est_under, opened.workload_commitment)
        .unwrap_err();
    assert_eq!(err_under.code().0, 613);
    assert_eq!(err_under.exit().0, 3);

    // Issue valid quote q1, then try committing with wrong commitment (627, zero spend).
    let q1 = svc
        .handle_workload_estimate(fix.agent_uid, &est_ok, opened.workload_commitment)
        .unwrap();
    let creq1 = make_creq(&est_ok, &q1);
    let raw1 = creq1.to_canonical();
    let err_commit_wrong = svc
        .handle_workload_commit_observed(fix.agent_uid, &creq1, &raw1, wrong_commit, |_| Ok(()))
        .unwrap_err();
    assert_eq!(err_commit_wrong.code().0, 627);
    assert_eq!(svc.campaign_next_index(opened.campaign_id), Some(1));
    assert_eq!(svc.campaign_alpha_spent(opened.campaign_id).unwrap().len(), 0);
    assert_eq!(fix.store_inventory(), inv_before);

    // Issue a second distinct quote q2 (different budget) at the same head, commit q1, then try q2 against the moved head -> 627 zero extra spend!
    let mut est_stale = est_ok.clone();
    est_stale.budget.core_s += 1;
    let q2 = svc
        .handle_workload_estimate(fix.agent_uid, &est_stale, opened.workload_commitment)
        .unwrap();
    let res1 = svc
        .handle_workload_commit_observed(
            fix.agent_uid,
            &creq1,
            &raw1,
            opened.workload_commitment,
            |_| Ok(()),
        )
        .unwrap();
    let inv_after_commit = fix.store_inventory();
    let creq2 = make_creq(&est_stale, &q2);
    let raw2 = creq2.to_canonical();
    let err_moved = svc
        .handle_workload_commit_observed(
            fix.agent_uid,
            &creq2,
            &raw2,
            opened.workload_commitment,
            |_| Ok(()),
        )
        .unwrap_err();
    assert_eq!(err_moved.code().0, 627);
    assert_eq!(svc.campaign_next_index(opened.campaign_id), Some(2));
    assert_eq!(svc.campaign_alpha_spent(opened.campaign_id).unwrap().len(), 1);
    assert_eq!(fix.store_inventory(), inv_after_commit);

    // Close campaign, fetch transcript T1, then DROP service and RESTART from disk!
    let rdig1 = request_digest(fix.agent_uid, &creq1);
    svc.clock().advance_us(61_000_000);
    let rec1 = svc.handle_receipt(fix.agent_uid, rdig1).unwrap();
    svc.close_campaign(opened.campaign_id, None).unwrap();
    let tr1 = svc.handle_receipt_details(fix.agent_uid, rdig1).unwrap();
    drop(svc);

    let mut restarted = fix.start(1_700_000_062_000_000);
    // Exact authenticated resubmission AFTER restart and AFTER disclosure returns original job with ZERO double spend!
    let retry_after_restart = restarted
        .handle_workload_commit_observed(
            fix.agent_uid,
            &creq1,
            &raw1,
            opened.workload_commitment,
            |_| Ok(()),
        )
        .unwrap();
    assert_eq!(retry_after_restart, res1);
    assert_eq!(restarted.campaign_next_index(opened.campaign_id), Some(2));
    assert_eq!(
        restarted.campaign_alpha_spent(opened.campaign_id).unwrap().len(),
        1
    );
    let rec2 = restarted.handle_receipt(fix.agent_uid, rdig1).unwrap();
    assert_eq!(rec2.to_canonical(), rec1.to_canonical());
    let tr2 = restarted.handle_receipt_details(fix.agent_uid, rdig1).unwrap();
    assert_eq!(
        tr2.normalized_for_replay().to_p8_bytes().unwrap(),
        tr1.normalized_for_replay().to_p8_bytes().unwrap()
    );

    // 2. Sibling sealed futures non-leakage: two different hidden futures with identical public
    //    inputs produce IDENTICAL pre-close public observations, refusal fields, and response sizes!
    let mut cfg_a = base_forest_config(0x81);
    cfg_a.hidden_growth_scale_bps = vec![9_000];
    cfg_a.hidden_price_cents_per_m3 = vec![2_400];
    let mut cfg_b = base_forest_config(0x81);
    cfg_b.hidden_growth_scale_bps = vec![12_500];
    cfg_b.hidden_price_cents_per_m3 = vec![4_900];

    let fix_a = SealerFixture::new("sibling-a");
    let fix_b = SealerFixture::new("sibling-b");
    let mut svc_a = fix_a.start(1_700_000_000_000_000);
    let mut svc_b = fix_b.start(1_700_000_000_000_000);
    let open_a = svc_a.open_forest_campaign(contract, family, vec![], cfg_a.clone()).unwrap();
    let open_b = svc_b.open_forest_campaign(contract, family, vec![], cfg_b.clone()).unwrap();

    let est_a = EstimateRequest {
        campaign: open_a.campaign_id,
        index: 1,
        candidate: cfg_a.policy,
        budget: powered_budget(),
        contract,
        tighten: None,
    };
    let est_b = EstimateRequest {
        campaign: open_b.campaign_id,
        index: 1,
        candidate: cfg_b.policy,
        budget: powered_budget(),
        contract,
        tighten: None,
    };
    let qa = svc_a.handle_workload_estimate(fix_a.agent_uid, &est_a, open_a.workload_commitment).unwrap();
    let qb = svc_b.handle_workload_estimate(fix_b.agent_uid, &est_b, open_b.workload_commitment).unwrap();
    let creq_a = make_creq(&est_a, &qa);
    let creq_b = make_creq(&est_b, &qb);
    svc_a
        .handle_workload_commit_observed(fix_a.agent_uid, &creq_a, &creq_a.to_canonical(), open_a.workload_commitment, |_| Ok(()))
        .unwrap();
    svc_b
        .handle_workload_commit_observed(fix_b.agent_uid, &creq_b, &creq_b.to_canonical(), open_b.workload_commitment, |_| Ok(()))
        .unwrap();
    let rd_a = request_digest(fix_a.agent_uid, &creq_a);
    let rd_b = request_digest(fix_b.agent_uid, &creq_b);

    // Pre-release 629 refusal & pre-close 610 refusal & PublicObservation MUST be identical!
    let r629_a = svc_a.handle_receipt(fix_a.agent_uid, rd_a).unwrap_err();
    let r629_b = svc_b.handle_receipt(fix_b.agent_uid, rd_b).unwrap_err();
    assert_eq!(canonical::encode(&r629_a.to_value()).unwrap(), canonical::encode(&r629_b.to_value()).unwrap());
    let r610_a = svc_a.handle_receipt_details(fix_a.agent_uid, rd_a).unwrap_err();
    let r610_b = svc_b.handle_receipt_details(fix_b.agent_uid, rd_b).unwrap_err();
    assert_eq!(canonical::encode(&r610_a.to_value()).unwrap(), canonical::encode(&r610_b.to_value()).unwrap());
    assert_eq!(svc_a.public_observation(rd_a), svc_b.public_observation(rd_b));

    // After authorized close, revealed scores reflect the different hidden futures cleanly.
    svc_a.clock().advance_us(61_000_000);
    svc_b.clock().advance_us(61_000_000);
    svc_a.close_campaign(open_a.campaign_id, None).unwrap();
    svc_b.close_campaign(open_b.campaign_id, None).unwrap();
    let tra = svc_a.handle_receipt_details(fix_a.agent_uid, rd_a).unwrap();
    let trb = svc_b.handle_receipt_details(fix_b.agent_uid, rd_b).unwrap();
    assert_ne!(tra.visible_score_cents, trb.visible_score_cents);
}
