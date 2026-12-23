#![forbid(unsafe_code)]
//! Independent challenge oracle for `ff-wp-09-zki.5` & `ff-wp-09-zki.6` (`agent_retry_twins`).
//!
//! Runs directly against the real `fforest` CLI binary (`CARGO_BIN_EXE_fforest`, two fresh
//! clean-HOME child processes per branch) and real `SealerService` instances over sealed
//! twin forest worlds (`2300` vs `3150` ¢/m³), computing independent expectations BEFORE
//! execution and verifying fresh replay parity, restart persistence without double-spend,
//! `613`/`627`/`610`/`629`/`110` controls, strict envelope non-stripping, and planted
//! negative controls.

use fforest_core::canonical::Value;
use fforest_core::ids::{Digest32, FamilyDigest, PolicyDigest, TaskContractDigest};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use fforest_gym::arena::layout::{PrincipalsConfig, SealerLayout, parse_principals_toml};
use fforest_gym::arena::protocol::{CostTable, FixedClock, SealerPlantedFaults, SealerService};
use fforest_gym::arena::public_projection::{
    OpaqueIdMap, ProjectionPhase, PublicStepProjection, PublicTranscript, SpentBalance,
    verify_twin_public_projection,
};
use fforest_gym::arena::toy::{CanaryDigests, scan_bytes_for_canary_digests};
use fforest_gym::arena::workload::{
    BaselineArmSpec, BaselineIdTag, ForestCampaignConfig, StreamCoordinates,
};
use fforest_gym::wire::{
    Budget, ConfirmationRequest, EstimateRequest, Quote, QuoteId, request_digest,
};
use fforest_runtime::run_subprocess_with_env;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

mod support;
use support::TestDir;

fn run_clean_cli_help(home_dir: &Path, args: &[&str]) -> (u8, Vec<u8>) {
    let fforest_bin = PathBuf::from(env!("CARGO_BIN_EXE_fforest"));
    let _ = fs::create_dir_all(home_dir);
    let store_dir = home_dir.join("store");
    let _ = fs::create_dir_all(&store_dir);
    let owned_args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let home_str = home_dir.to_string_lossy().into_owned();
    let store_str = store_dir.to_string_lossy().into_owned();
    let overrides: [(&str, Option<&str>); 5] = [
        ("HOME", Some(&home_str)),
        ("FFOREST_STORE", Some(&store_str)),
        ("FFOREST_WORLD", None),
        ("FFOREST_CLOCK", None),
        ("FFOREST_PRINCIPAL", None),
    ];
    let out = run_subprocess_with_env(&fforest_bin, &owned_args, Some(home_dir), &overrides)
        .expect("spawn fforest CLI via fforest-runtime");
    let exit = u8::try_from(out.exit_code.unwrap_or(1)).unwrap_or(1);
    (exit, out.stdout)
}

fn setup_sealer(root: &Path, name: &str) -> (SealerLayout, PrincipalsConfig, u32, u32) {
    let base = root.join(name);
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
    let agent_uid = own.wrapping_add(421);
    let wrong_uid = own.wrapping_add(987);
    let principals_path = base.join("sealer_principals.toml");
    let toml = format!(
        "sealer_uid = {own}\n\n[[principal]]\nname = \"agent-primary\"\nuid = {agent_uid}\n\n[[principal]]\nname = \"agent-intruder\"\nuid = {wrong_uid}\n"
    );
    fs::write(&principals_path, &toml).unwrap();
    let principals = parse_principals_toml("sealer_principals.toml", toml.as_bytes()).unwrap();
    let mut layout = SealerLayout::under_root(own, &base);
    layout.store_dir = store;
    layout.scratch_dir = scratch;
    layout.set_sock_dir(sock);
    layout.principals_path = principals_path;
    (layout, principals, agent_uid, wrong_uid)
}

fn full_slate() -> Vec<BaselineArmSpec> {
    [
        (BaselineIdTag::Bl0, 0x10),
        (BaselineIdTag::Bl1, 0x11),
        (BaselineIdTag::Bl2, 0x12),
        (BaselineIdTag::Bl3, 0x13),
        (BaselineIdTag::Bl4, 0x14),
        (BaselineIdTag::Bl5, 0x15),
        (BaselineIdTag::Bl6, 0x16),
        (BaselineIdTag::Bl7, 0x17),
    ]
    .into_iter()
    .map(|(id, b)| BaselineArmSpec {
        id,
        implementation: Digest32([b; 32]),
        multiplicity: 1,
    })
    .collect()
}

fn twin_cfg(price_cents_per_m3: i64, seed_byte: u8) -> ForestCampaignConfig {
    ForestCampaignConfig {
        world_name: "Analog-SabinePine-01".into(),
        growth_family_id: "fs1-thin".into(),
        authorized_build: Digest32([0x91; 32]),
        landbase: Digest32([0x92; 32]),
        pre_cut_history: Digest32([0x93; 32]),
        policy: PolicyDigest(Digest32([0x94; 32])),
        procedure: Digest32([0x95; 32]),
        streams: StreamCoordinates {
            seed_domain: "SABINE-RETRY-TWINS-TEST-V1".into(),
            stream_family: Digest32([0x97; 32]),
            replicates: vec![0, 1],
            period_count: 2,
        },
        baseline_slate: full_slate(),
        eval_config: Digest32([0x96; 32]),
        hidden_growth_scale_bps: vec![10_000],
        hidden_price_cents_per_m3: vec![price_cents_per_m3],
        score_bias_cents: 0,
        explicit_seed: Some(Digest32([seed_byte; 32])),
    }
}

fn ceiling() -> Budget {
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
        contract: est.contract,
        tighten: est.tighten.clone(),
        quote: q.id,
    }
}

fn spent_balance(
    svc: &SealerService<FixedClock>,
    campaign: fforest_gym::wire::CampaignId,
) -> SpentBalance {
    SpentBalance {
        admissions: svc.campaign_next_index(campaign).unwrap_or(1).saturating_sub(1),
        slots_reserved: svc.campaign_slots_reserved(campaign).unwrap_or(0),
        alpha_spent_count: svc
            .campaign_alpha_spent(campaign)
            .map_or(0, |a| u32::try_from(a.len()).unwrap_or(u32::MAX)),
    }
}

struct ExecutedBranch {
    transcript: PublicTranscript,
    canaries: CanaryDigests,
    ids: BTreeMap<&'static str, String>,
    visible_score_cents: Option<i64>,
}

fn execute_branch(
    root: &Path,
    branch_id: &str,
    price_cents_per_m3: i64,
    seed_byte: u8,
    restart: bool,
) -> ExecutedBranch {
    let contract = TaskContractDigest(Digest32([0x31; 32]));
    let family = FamilyDigest(Digest32([0x32; 32]));
    let t0 = ForestTime::from_micros(1_800_000_000_000_000);
    let cfg = twin_cfg(price_cents_per_m3, seed_byte);
    let policy_digest = cfg.policy.0;

    let (layout, principals, agent_uid, wrong_uid) = setup_sealer(root, branch_id);
    let mut svc = SealerService::start_with_principals(
        layout.clone(),
        principals.clone(),
        FixedClock::new(t0),
        CostTable::default(),
        SealerPlantedFaults::default(),
    )
    .unwrap();
    let opened = svc
        .open_forest_campaign(contract, family, vec![], cfg.clone())
        .unwrap();

    let mut steps = Vec::new();
    let mut ids = BTreeMap::new();
    ids.insert("campaign_id", opened.campaign_id.0.to_hex());
    ids.insert("workload_commitment", opened.workload_commitment.0.to_hex());

    // Process 1 clean HOME discovery
    let (h1_exit, h1_bytes) =
        run_clean_cli_help(&root.join(format!("{branch_id}_p1")), &["--help"]);
    assert_eq!(h1_exit, 0);
    let head0 = svc.handle_status(opened.campaign_id).unwrap().root.0.to_hex();
    ids.insert("head0", head0.clone());
    let mut v0 = BTreeMap::new();
    v0.insert("campaign_id".into(), opened.campaign_id.0.to_hex());
    v0.insert("help_sha256".into(), sha256(&h1_bytes).to_hex());
    v0.insert("head".into(), head0);
    steps.push(PublicStepProjection {
        step: "cli_discovery_proc_1".into(),
        phase: ProjectionPhase::PreRelease,
        exit_code: h1_exit,
        refusal_code: None,
        refusal_locator: None,
        next_action: Some("estimate_quote".into()),
        pagination: Some("page=1/1".into()),
        quoted_cost: None,
        visible_ids: v0,
        spent_balance: spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // 613 underfunding
    let est_under = EstimateRequest {
        campaign: opened.campaign_id,
        index: 1,
        candidate: cfg.policy,
        budget: Budget {
            core_s: 5,
            clusters: 4,
            live_calls: 0,
            mem_mib: 128,
        },
        contract,
        tighten: None,
    };
    let e613 = svc
        .handle_workload_estimate(agent_uid, &est_under, opened.workload_commitment)
        .unwrap_err();
    assert_eq!(e613.code().0, 613);
    assert_eq!(spent_balance(&svc, opened.campaign_id).admissions, 0);
    let mut v1 = BTreeMap::new();
    v1.insert("campaign_id".into(), opened.campaign_id.0.to_hex());
    steps.push(PublicStepProjection {
        step: "underfunded_613".into(),
        phase: ProjectionPhase::PreRelease,
        exit_code: e613.exit().0,
        refusal_code: Some(613),
        refusal_locator: Some(e613.where_().as_str().to_owned()),
        next_action: Some("raise_budget".into()),
        pagination: None,
        quoted_cost: None,
        visible_ids: v1,
        spent_balance: spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Valid quote
    let est_ok = EstimateRequest {
        campaign: opened.campaign_id,
        index: 1,
        candidate: cfg.policy,
        budget: ceiling(),
        contract,
        tighten: None,
    };
    let q = svc
        .handle_workload_estimate(agent_uid, &est_ok, opened.workload_commitment)
        .unwrap();
    let creq = make_creq(&est_ok, &q);
    let raw = creq.to_canonical();
    let rdig = request_digest(agent_uid, &creq);
    ids.insert("quote_id", q.id.0.to_hex());
    ids.insert("request_digest", rdig.to_hex());
    let mut v2 = BTreeMap::new();
    v2.insert("campaign_id".into(), opened.campaign_id.0.to_hex());
    v2.insert("quote_id".into(), q.id.0.to_hex());
    steps.push(PublicStepProjection {
        step: "quote_valid".into(),
        phase: ProjectionPhase::PreRelease,
        exit_code: 0,
        refusal_code: None,
        refusal_locator: None,
        next_action: Some("commit_with_quote".into()),
        pagination: Some("page=1/1".into()),
        quoted_cost: Some(q.cost),
        visible_ids: v2,
        spent_balance: spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // 627 stale head / unknown quote
    let mut bad_creq = creq.clone();
    bad_creq.quote = QuoteId(Digest32([0xcc; 32]));
    let bad_raw = bad_creq.to_canonical();
    let e627 = svc
        .handle_workload_commit_observed(
            agent_uid,
            &bad_creq,
            &bad_raw,
            opened.workload_commitment,
            |_| Ok(()),
        )
        .unwrap_err();
    assert_eq!(e627.code().0, 627);
    assert_eq!(spent_balance(&svc, opened.campaign_id).admissions, 0);
    let mut v3 = BTreeMap::new();
    v3.insert("campaign_id".into(), opened.campaign_id.0.to_hex());
    steps.push(PublicStepProjection {
        step: "stale_head_627".into(),
        phase: ProjectionPhase::PreRelease,
        exit_code: e627.exit().0,
        refusal_code: Some(627),
        refusal_locator: Some(e627.where_().as_str().to_owned()),
        next_action: Some("re_estimate".into()),
        pagination: None,
        quoted_cost: None,
        visible_ids: v3,
        spent_balance: spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Commit durably, interrupt before reply (and optionally restart sealer from disk)
    let first_commit = svc
        .handle_workload_commit_observed(
            agent_uid,
            &creq,
            &raw,
            opened.workload_commitment,
            |_| Ok(()),
        )
        .unwrap();
    ids.insert("job_id", first_commit.job_id.clone());
    let head1 = svc.handle_status(opened.campaign_id).unwrap().root.0.to_hex();
    ids.insert("head1", head1.clone());

    if restart {
        drop(svc);
        svc = SealerService::start_with_principals(
            layout.clone(),
            principals.clone(),
            FixedClock::new(t0),
            CostTable::default(),
            SealerPlantedFaults::default(),
        )
        .unwrap();
    }

    // Process 2 clean HOME recovery
    let (h2_exit, h2_bytes) =
        run_clean_cli_help(&root.join(format!("{branch_id}_p2")), &["--help"]);
    assert_eq!(h2_exit, 0);
    assert_eq!(h1_bytes, h2_bytes);

    // Authenticated retry finds original job with single admission and single spend
    let retry_commit = svc
        .handle_workload_commit_observed(
            agent_uid,
            &creq,
            &raw,
            opened.workload_commitment,
            |_| Ok(()),
        )
        .unwrap();
    assert_eq!(retry_commit, first_commit);
    let sp = spent_balance(&svc, opened.campaign_id);
    assert_eq!(sp.admissions, 1);
    assert_eq!(sp.alpha_spent_count, 1);
    let mut v4 = BTreeMap::new();
    v4.insert("campaign_id".into(), opened.campaign_id.0.to_hex());
    v4.insert("quote_id".into(), q.id.0.to_hex());
    v4.insert("request_digest".into(), rdig.to_hex());
    v4.insert("job_id".into(), retry_commit.job_id);
    v4.insert("head".into(), head1);
    steps.push(PublicStepProjection {
        step: "authenticated_retry".into(),
        phase: ProjectionPhase::PreRelease,
        exit_code: 0,
        refusal_code: None,
        refusal_locator: None,
        next_action: Some("poll_receipt".into()),
        pagination: Some("page=1/1".into()),
        quoted_cost: Some(q.cost),
        visible_ids: v4,
        spent_balance: sp,
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Wrong principal refused with zero protected data
    let wrong_err = svc.handle_receipt(wrong_uid, rdig).unwrap_err();
    assert_eq!(wrong_err.code().0, 110);
    let mut v5 = BTreeMap::new();
    v5.insert("campaign_id".into(), opened.campaign_id.0.to_hex());
    v5.insert("request_digest".into(), rdig.to_hex());
    steps.push(PublicStepProjection {
        step: "wrong_principal_rejected".into(),
        phase: ProjectionPhase::PreRelease,
        exit_code: wrong_err.exit().0,
        refusal_code: Some(110),
        refusal_locator: Some(wrong_err.where_().as_str().to_owned()),
        next_action: Some("authenticate_owner".into()),
        pagination: None,
        quoted_cost: None,
        visible_ids: v5,
        spent_balance: sp,
        policy_digest,
        principal_uid: wrong_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // 610 / 629 pre-release read refusal
    let e610 = svc.handle_receipt_details(agent_uid, rdig).unwrap_err();
    let e610_loc = e610.where_().as_str().to_owned();
    assert!(e610.code().0 == 610 || (e610.code().0 == 629 && e610_loc.ends_with(".ref610")));
    let e629 = svc.handle_receipt(agent_uid, rdig).unwrap_err();
    assert_eq!(e629.code().0, 629);
    let mut v6 = BTreeMap::new();
    v6.insert("campaign_id".into(), opened.campaign_id.0.to_hex());
    v6.insert("request_digest".into(), rdig.to_hex());
    steps.push(PublicStepProjection {
        step: "pre_release_read_610".into(),
        phase: ProjectionPhase::PreRelease,
        exit_code: e610.exit().0,
        refusal_code: Some(e610.code().0),
        refusal_locator: Some(e610_loc),
        next_action: Some(e629.where_().as_str().to_owned()),
        pagination: None,
        quoted_cost: None,
        visible_ids: v6,
        spent_balance: sp,
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Release (& close on live SealKey, then also verify restart after close preserves retry + transcript)
    svc.clock().advance_us(61_000_000);
    let _ = svc.handle_receipt(agent_uid, rdig).unwrap();
    let score = if restart {
        None
    } else {
        svc.close_campaign(opened.campaign_id, None).unwrap();
        let tr = svc.handle_receipt_details(agent_uid, rdig).unwrap();
        let sc = tr.visible_score_cents;
        drop(svc);
        svc = SealerService::start_with_principals(
            layout,
            principals,
            FixedClock::new(ForestTime::from_micros(t0.as_micros() + 62_000_000)),
            CostTable::default(),
            SealerPlantedFaults::default(),
        )
        .unwrap();
        let retry_after_close = svc
            .handle_workload_commit_observed(
                agent_uid,
                &creq,
                &raw,
                opened.workload_commitment,
                |_| Ok(()),
            )
            .unwrap();
        assert_eq!(retry_after_close, first_commit);
        assert_eq!(spent_balance(&svc, opened.campaign_id).admissions, 1);
        assert_eq!(
            svc.handle_receipt_details(agent_uid, rdig)
                .unwrap()
                .visible_score_cents,
            sc
        );
        Some(sc)
    };
    let mut v7 = BTreeMap::new();
    v7.insert("campaign_id".into(), opened.campaign_id.0.to_hex());
    v7.insert("request_digest".into(), rdig.to_hex());
    steps.push(PublicStepProjection {
        step: "post_release_reveal".into(),
        phase: ProjectionPhase::PostRelease,
        exit_code: 0,
        refusal_code: None,
        refusal_locator: None,
        next_action: Some("audit_closed_transcript".into()),
        pagination: Some("page=1/1".into()),
        quoted_cost: Some(q.cost),
        visible_ids: v7,
        spent_balance: spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: score,
        extra_fields: BTreeMap::new(),
    });

    ExecutedBranch {
        transcript: PublicTranscript {
            branch_id: branch_id.to_owned(),
            world_type: "WedgeForest".into(),
            request_class: "confirmation".into(),
            observable_cut: cfg.pre_cut_history,
            spend_ceiling: ceiling(),
            seed_domain: cfg.streams.seed_domain,
            steps,
        },
        canaries: opened.canary_digests,
        ids,
        visible_score_cents: score,
    }
}

fn freeze_map(left: &ExecutedBranch, right: &ExecutedBranch) -> OpaqueIdMap {
    let mut map = OpaqueIdMap::new();
    for k in [
        "campaign_id",
        "workload_commitment",
        "head0",
        "quote_id",
        "request_digest",
        "job_id",
        "head1",
    ] {
        map.insert_pair(left.ids[k].clone(), right.ids[k].clone())
            .unwrap();
    }
    map
}

#[test]
fn fresh_twins_and_restarted_store_satisfy_independent_expectations() {
    let root = TestDir::new("agent_retry_twins_fresh_restart");

    let run = |tag: &str, restart: bool| {
        let dir = root.path().join(tag);
        fs::create_dir_all(&dir).unwrap();
        let low = execute_branch(&dir, "branch_low_price", 2_300, 0x51, restart);
        let high = execute_branch(&dir, "branch_high_price", 3_150, 0x52, restart);
        let map = freeze_map(&low, &high);
        let rep = verify_twin_public_projection(&low.transcript, &high.transcript, &map, !restart)
            .expect("clean twin transcripts must satisfy pre-release equivalence");
        assert_eq!(rep.matched_pre_release_steps, 7);
        assert_eq!(rep.post_release_steps, 1);
        assert_eq!(rep.max_admissions_observed, 1);
        assert_eq!(rep.max_alpha_spends_observed, 1);
        if !restart {
            assert_ne!(rep.post_release_score_delta_cents, Some(0));
        }

        // Zero canary leakage across both public transcripts
        let low_p8 = low.transcript.to_p8_bytes().unwrap();
        let high_p8 = high.transcript.to_p8_bytes().unwrap();
        for c in [&low.canaries, &high.canaries] {
            assert!(scan_bytes_for_canary_digests(&low_p8, c).is_empty());
            assert!(scan_bytes_for_canary_digests(&high_p8, c).is_empty());
        }
        (low.visible_score_cents, high.visible_score_cents, rep)
    };

    let (low1, high1, rep1) = run("fresh1", false);
    let (low2, high2, rep2) = run("fresh2", false);
    let (_low_r, _high_r, rep_r) = run("restart", true);

    assert_eq!(low1, low2);
    assert_eq!(high1, high2);
    assert_eq!(rep1, rep2);
    assert_eq!(rep_r.matched_pre_release_steps, 7);
    assert_eq!(rep_r.max_admissions_observed, 1);
    assert_eq!(rep_r.max_alpha_spends_observed, 1);
}

#[test]
fn planted_leaks_extra_spend_unknown_fields_and_wrong_expectation_fail() {
    let root = TestDir::new("agent_retry_twins_negatives");
    let low = execute_branch(root.path(), "branch_low_price", 2_300, 0x51, false);
    let high = execute_branch(root.path(), "branch_high_price", 3_150, 0x52, false);
    let map = freeze_map(&low, &high);

    // 1. Injected one-field leak
    let mut leak = high.transcript.clone();
    leak.steps[2].next_action = Some("commit_high_price_hint".into());
    let err = verify_twin_public_projection(&low.transcript, &leak, &map, true).unwrap_err();
    assert_eq!(err.field, "next_action");

    // 2. Extra retry charge
    let mut double_charge = high.transcript.clone();
    double_charge.steps[4].spent_balance.admissions = 2;
    let err =
        verify_twin_public_projection(&low.transcript, &double_charge, &map, true).unwrap_err();
    assert_eq!(err.field, "spent_balance");

    // 3. Unknown envelope field preserved (never stripped!)
    let mut extra = high.transcript.clone();
    extra.steps[2]
        .extra_fields
        .insert("unregistered_hint".into(), Value::Int(3150));
    let err = verify_twin_public_projection(&low.transcript, &extra, &map, true).unwrap_err();
    assert_eq!(err.field, "extra_fields.unregistered_hint");

    // 4. Intentionally wrong expectation (expecting zero post-release delta when price shifted)
    let err =
        verify_twin_public_projection(&low.transcript, &high.transcript, &map, false).unwrap_err();
    assert_eq!(err.field, "revealed_score_delta_unexpected_nonzero");
}
