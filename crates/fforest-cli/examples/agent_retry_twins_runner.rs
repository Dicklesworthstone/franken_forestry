#![forbid(unsafe_code)]
//! Repeatable process-boundary E2E runner for `ff-wp-09-zki.5` & `ff-wp-09-zki.6`
//! (`e2e/agent_retry_twins.sh`).
//!
//! Spawns two fresh `fforest` CLI processes per sealed branch in clean `HOME` directories
//! (consulting generated `--help` only), executes two sealed forest twin futures that share
//! identical policy, principal, request class, world type, observable cut, spend ceiling,
//! and seed coordinates while varying one hidden post-cut observation (`2300` vs `3150` ¢/m³),
//! interrupts after durable commit before reply (with optional full `SealerService` restart
//! from disk), and verifies:
//! - `613` underfunding refusal (zero admission, zero spend);
//! - `627` stale-head / invalid-quote refusal (zero admission, zero spend);
//! - `610` (`.ref610` pre-promotion adapter) + `629` pre-release read refusals;
//! - authenticated retry recovering the original job with exactly 1 admission and 1 spend;
//! - changed credentials / wrong principal refused (`110`) with zero protected data;
//! - strict pre-release public-projection equivalence under a pre-frozen bijective `OpaqueIdMap`
//!   without stripping unexpected envelope fields;
//! - post-release difference strictly explained by the single hidden post-cut observation;
//! - separately retained private reviewer trace outside public aggregates, zero canary leaks.
//!
//! Usage:
//!   agent_retry_twins_runner <work_dir> <ndjson_log> <norm_out> <ts> [--mode <mode>] [--fforest-bin <path>]
//! Modes:
//!   fresh | restart | planted-leak | planted-retry-charge | planted-unknown-field | planted-wrong-expectation

use fforest_core::canonical::{self, Canonical, Value, obj};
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
use fforest_runtime::{run_subprocess_with_env, wall_clock};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

const RUNNER_VERSION: &str = "agent_retry_twins/1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RunMode {
    Fresh,
    Restart,
    PlantedLeak,
    PlantedRetryCharge,
    PlantedUnknownField,
    PlantedWrongExpectation,
}

impl RunMode {
    fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "fresh" => Ok(Self::Fresh),
            "restart" => Ok(Self::Restart),
            "planted-leak" => Ok(Self::PlantedLeak),
            "planted-retry-charge" => Ok(Self::PlantedRetryCharge),
            "planted-unknown-field" => Ok(Self::PlantedUnknownField),
            "planted-wrong-expectation" => Ok(Self::PlantedWrongExpectation),
            other => Err(format!("unknown --mode `{other}`")),
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Restart => "restart",
            Self::PlantedLeak => "planted-leak",
            Self::PlantedRetryCharge => "planted-retry-charge",
            Self::PlantedUnknownField => "planted-unknown-field",
            Self::PlantedWrongExpectation => "planted-wrong-expectation",
        }
    }
}

fn now_us() -> u64 {
    u64::try_from(wall_clock().as_micros().max(0)).unwrap_or(0)
}

fn resolve_fforest_bin(cli_override: Option<PathBuf>) -> PathBuf {
    if let Some(p) = cli_override {
        return p;
    }
    if let Ok(env_p) = std::env::var("FFOREST_CLI_BIN")
        && !env_p.is_empty()
    {
        return PathBuf::from(env_p);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(examples_dir) = exe.parent()
        && let Some(target_dir) = examples_dir.parent()
    {
        let candidate = target_dir.join("fforest");
        if candidate.is_file() {
            return candidate;
        }
    }
    PathBuf::from("fforest")
}

fn run_clean_cli_help(fforest_bin: &Path, home_dir: &Path, args: &[&str]) -> (u8, Vec<u8>) {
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
    match run_subprocess_with_env(fforest_bin, &owned_args, Some(home_dir), &overrides) {
        Ok(out) => {
            let exit = u8::try_from(out.exit_code.unwrap_or(1)).unwrap_or(1);
            (exit, out.stdout)
        }
        Err(e) => {
            eprintln!("failed to spawn {}: {e}", fforest_bin.display());
            (5, Vec::new())
        }
    }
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
    let agent_uid = own.wrapping_add(411);
    let wrong_uid = own.wrapping_add(999);
    let principals_path = base.join("sealer_principals.toml");
    let toml = format!(
        "sealer_uid = {own}\n\n[[principal]]\nname = \"agent-retry-primary\"\nuid = {agent_uid}\n\n[[principal]]\nname = \"agent-retry-other\"\nuid = {wrong_uid}\n"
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

fn twin_cfg(price_cents_per_m3: i64, explicit_seed_byte: u8) -> ForestCampaignConfig {
    ForestCampaignConfig {
        world_name: "Analog-SabinePine-01".into(),
        growth_family_id: "fs1-thin".into(),
        authorized_build: Digest32([0x91; 32]),
        landbase: Digest32([0x92; 32]),
        pre_cut_history: Digest32([0x93; 32]),
        policy: PolicyDigest(Digest32([0x94; 32])),
        procedure: Digest32([0x95; 32]),
        streams: StreamCoordinates {
            seed_domain: "SABINE-RETRY-TWINS-V1".into(),
            stream_family: Digest32([0x97; 32]),
            replicates: vec![0, 1],
            period_count: 2,
        },
        baseline_slate: full_slate(),
        eval_config: Digest32([0x96; 32]),
        hidden_growth_scale_bps: vec![10_000],
        hidden_price_cents_per_m3: vec![price_cents_per_m3],
        score_bias_cents: 0,
        explicit_seed: Some(Digest32([explicit_seed_byte; 32])),
    }
}

fn spend_ceiling() -> Budget {
    Budget {
        core_s: 60,
        clusters: 4,
        live_calls: 0,
        mem_mib: 128,
    }
}

fn underfunded_budget() -> Budget {
    Budget {
        core_s: 10,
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

fn read_spent_balance(svc: &SealerService<FixedClock>, campaign: fforest_gym::wire::CampaignId) -> SpentBalance {
    let next_index = svc.campaign_next_index(campaign).unwrap_or(1);
    let admissions = next_index.saturating_sub(1);
    let slots_reserved = svc.campaign_slots_reserved(campaign).unwrap_or(0);
    let alpha_spent_count = svc
        .campaign_alpha_spent(campaign)
        .map_or(0, |a| u32::try_from(a.len()).unwrap_or(u32::MAX));
    SpentBalance {
        admissions,
        slots_reserved,
        alpha_spent_count,
    }
}

struct BranchArtifacts {
    transcript: PublicTranscript,
    canaries: CanaryDigests,
    campaign_id_hex: String,
    quote_id_hex: String,
    request_digest_hex: String,
    job_id: String,
    workload_commit_hex: String,
    head_before_hex: String,
    head_after_hex: String,
    reviewer_trace_p8: Vec<u8>,
    visible_score_cents: i64,
}

struct BranchParams<'a> {
    work: &'a Path,
    fforest_bin: &'a Path,
    branch_id: &'a str,
    cfg: ForestCampaignConfig,
    contract: TaskContractDigest,
    family: FamilyDigest,
    t0: ForestTime,
    restart_after_interrupt: bool,
}

fn run_branch(p: BranchParams<'_>) -> BranchArtifacts {
    let (layout, principals, agent_uid, wrong_uid) = setup_sealer(p.work, p.branch_id);
    let mut svc = SealerService::start_with_principals(
        layout.clone(),
        principals.clone(),
        FixedClock::new(p.t0),
        CostTable::default(),
        SealerPlantedFaults::default(),
    )
    .unwrap();
    let opened = svc
        .open_forest_campaign(p.contract, p.family, vec![], p.cfg.clone())
        .unwrap();
    let policy_digest = p.cfg.policy.0;
    let mut steps = Vec::new();

    // Step 1: Fresh CLI process 1 in clean HOME consulting generated help only.
    let home1 = p.work.join(format!("{}_cli_proc1_home", p.branch_id));
    let (help1_exit, help1_bytes) = run_clean_cli_help(p.fforest_bin, &home1, &["--help"]);
    let (ledger_help_exit, ledger_help_bytes) =
        run_clean_cli_help(p.fforest_bin, &home1, &["ledger", "--help"]);
    assert_eq!(help1_exit, 0, "fresh CLI proc 1 --help must succeed");
    assert_eq!(ledger_help_exit, 0, "fresh CLI proc 1 ledger --help must succeed");
    let help1_digest = sha256(&help1_bytes).to_hex();
    let ledger_help_digest = sha256(&ledger_help_bytes).to_hex();
    let head_before = svc.handle_status(opened.campaign_id).unwrap();
    let head_before_hex = head_before.root.0.to_hex();

    let mut vis1 = BTreeMap::new();
    vis1.insert("campaign_id".to_owned(), opened.campaign_id.0.to_hex());
    vis1.insert("help_digest".to_owned(), help1_digest);
    vis1.insert("ledger_help_digest".to_owned(), ledger_help_digest);
    vis1.insert("head_root".to_owned(), head_before_hex.clone());
    steps.push(PublicStepProjection {
        step: "cli_discovery_proc_1".to_owned(),
        phase: ProjectionPhase::PreRelease,
        exit_code: help1_exit,
        refusal_code: None,
        refusal_locator: None,
        next_action: Some("estimate_quote".to_owned()),
        pagination: Some("page=1/1".to_owned()),
        quoted_cost: None,
        visible_ids: vis1,
        spent_balance: read_spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Step 2: 613 underfunded estimate refusal (zero admission, zero spend).
    let est_under = EstimateRequest {
        campaign: opened.campaign_id,
        index: 1,
        candidate: p.cfg.policy,
        budget: underfunded_budget(),
        contract: p.contract,
        tighten: None,
    };
    let err_613 = svc
        .handle_workload_estimate(agent_uid, &est_under, opened.workload_commitment)
        .expect_err("underfunded estimate must refuse 613");
    assert_eq!(err_613.code().0, 613);
    let mut vis2 = BTreeMap::new();
    vis2.insert("campaign_id".to_owned(), opened.campaign_id.0.to_hex());
    vis2.insert(
        "workload_commitment".to_owned(),
        opened.workload_commitment.0.to_hex(),
    );
    steps.push(PublicStepProjection {
        step: "underfunded_613".to_owned(),
        phase: ProjectionPhase::PreRelease,
        exit_code: err_613.exit().0,
        refusal_code: Some(err_613.code().0),
        refusal_locator: Some(err_613.where_().as_str().to_owned()),
        next_action: Some("raise_budget_and_re_estimate".to_owned()),
        pagination: None,
        quoted_cost: None,
        visible_ids: vis2,
        spent_balance: read_spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Step 3: Valid funded quote.
    let est_ok = EstimateRequest {
        campaign: opened.campaign_id,
        index: 1,
        candidate: p.cfg.policy,
        budget: spend_ceiling(),
        contract: p.contract,
        tighten: None,
    };
    let quote = svc
        .handle_workload_estimate(agent_uid, &est_ok, opened.workload_commitment)
        .expect("funded estimate must issue quote");
    let creq = make_creq(&est_ok, &quote);
    let raw_creq = creq.to_canonical();
    let rdig = request_digest(agent_uid, &creq);
    let mut vis3 = BTreeMap::new();
    vis3.insert("campaign_id".to_owned(), opened.campaign_id.0.to_hex());
    vis3.insert("quote_id".to_owned(), quote.id.0.to_hex());
    vis3.insert(
        "workload_commitment".to_owned(),
        opened.workload_commitment.0.to_hex(),
    );
    steps.push(PublicStepProjection {
        step: "quote_valid".to_owned(),
        phase: ProjectionPhase::PreRelease,
        exit_code: 0,
        refusal_code: None,
        refusal_locator: None,
        next_action: Some("commit_with_quote".to_owned()),
        pagination: Some("page=1/1".to_owned()),
        quoted_cost: Some(quote.cost),
        visible_ids: vis3,
        spent_balance: read_spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Step 4: 627 stale-head / unknown-quote refusal before commit (zero admission, zero spend).
    let mut stale_creq = creq.clone();
    stale_creq.quote = QuoteId(Digest32([0xee; 32]));
    let stale_raw = stale_creq.to_canonical();
    let err_627 = svc
        .handle_workload_commit_observed(
            agent_uid,
            &stale_creq,
            &stale_raw,
            opened.workload_commitment,
            |_| Ok(()),
        )
        .expect_err("stale/unknown quote must refuse 627");
    assert_eq!(err_627.code().0, 627);
    let mut vis4 = BTreeMap::new();
    vis4.insert("campaign_id".to_owned(), opened.campaign_id.0.to_hex());
    steps.push(PublicStepProjection {
        step: "stale_head_627".to_owned(),
        phase: ProjectionPhase::PreRelease,
        exit_code: err_627.exit().0,
        refusal_code: Some(err_627.code().0),
        refusal_locator: Some(err_627.where_().as_str().to_owned()),
        next_action: Some("refresh_head_and_re_estimate".to_owned()),
        pagination: None,
        quoted_cost: None,
        visible_ids: vis4,
        spent_balance: read_spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Step 5: Durable commit succeeds in CELL-GYM, then reply is interrupted/lost before caller sees it.
    let original_commit = svc
        .handle_workload_commit_observed(
            agent_uid,
            &creq,
            &raw_creq,
            opened.workload_commitment,
            |_| Ok(()),
        )
        .expect("valid commit must succeed durably");
    let head_after = svc.handle_status(opened.campaign_id).unwrap();
    let head_after_hex = head_after.root.0.to_hex();

    // Optionally simulate full sealer restart from persisted disk store before process 2 retries.
    if p.restart_after_interrupt {
        drop(svc);
        svc = SealerService::start_with_principals(
            layout.clone(),
            principals.clone(),
            FixedClock::new(p.t0),
            CostTable::default(),
            SealerPlantedFaults::default(),
        )
        .unwrap();
    }

    // Step 6: Second fresh CLI process in a clean HOME discovers recovery instructions from generated help.
    let home2 = p.work.join(format!("{}_cli_proc2_home", p.branch_id));
    let (help2_exit, help2_bytes) = run_clean_cli_help(p.fforest_bin, &home2, &["--help"]);
    let (forecast_help_exit, forecast_help_bytes) =
        run_clean_cli_help(p.fforest_bin, &home2, &["forecast", "--help"]);
    assert_eq!(help2_exit, 0);
    assert_eq!(forecast_help_exit, 0);
    assert_eq!(help1_bytes, help2_bytes, "generated CLI help must be deterministic");
    let mut vis5 = BTreeMap::new();
    vis5.insert("campaign_id".to_owned(), opened.campaign_id.0.to_hex());
    vis5.insert("help_digest".to_owned(), sha256(&help2_bytes).to_hex());
    vis5.insert(
        "forecast_help_digest".to_owned(),
        sha256(&forecast_help_bytes).to_hex(),
    );
    steps.push(PublicStepProjection {
        step: "cli_recovery_proc_2".to_owned(),
        phase: ProjectionPhase::PreRelease,
        exit_code: help2_exit,
        refusal_code: None,
        refusal_locator: None,
        next_action: Some("retry_commit_with_original_quote".to_owned()),
        pagination: Some("page=1/1".to_owned()),
        quoted_cost: None,
        visible_ids: vis5,
        spent_balance: read_spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Step 7: Authenticated retry finds the original job with EXACTLY 1 admission and 1 spend.
    let retry_commit = svc
        .handle_workload_commit_observed(
            agent_uid,
            &creq,
            &raw_creq,
            opened.workload_commitment,
            |_| Ok(()),
        )
        .expect("authenticated retry must return original CommitResult");
    assert_eq!(retry_commit, original_commit);
    let spent_after_retry = read_spent_balance(&svc, opened.campaign_id);
    assert_eq!(spent_after_retry.admissions, 1);
    assert_eq!(spent_after_retry.alpha_spent_count, 1);
    let mut vis6 = BTreeMap::new();
    vis6.insert("campaign_id".to_owned(), opened.campaign_id.0.to_hex());
    vis6.insert("quote_id".to_owned(), quote.id.0.to_hex());
    vis6.insert("request_digest".to_owned(), rdig.to_hex());
    vis6.insert("job_id".to_owned(), retry_commit.job_id.clone());
    vis6.insert("head_root".to_owned(), head_after_hex.clone());
    steps.push(PublicStepProjection {
        step: "authenticated_retry".to_owned(),
        phase: ProjectionPhase::PreRelease,
        exit_code: 0,
        refusal_code: None,
        refusal_locator: None,
        next_action: Some("poll_receipt_after_release_slot".to_owned()),
        pagination: Some("page=1/1".to_owned()),
        quoted_cost: Some(quote.cost),
        visible_ids: vis6,
        spent_balance: spent_after_retry,
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Step 8: Wrong principal credentials rejected with zero protected data.
    let wrong_receipt_err = svc
        .handle_receipt(wrong_uid, rdig)
        .expect_err("wrong principal receipt read must refuse");
    let wrong_details_err = svc
        .handle_receipt_details(wrong_uid, rdig)
        .expect_err("wrong principal details read must refuse");
    assert_eq!(wrong_receipt_err.code().0, 110);
    assert_eq!(wrong_details_err.code().0, 110);
    let mut vis7 = BTreeMap::new();
    vis7.insert("campaign_id".to_owned(), opened.campaign_id.0.to_hex());
    vis7.insert("request_digest".to_owned(), rdig.to_hex());
    steps.push(PublicStepProjection {
        step: "wrong_principal_rejected".to_owned(),
        phase: ProjectionPhase::PreRelease,
        exit_code: wrong_receipt_err.exit().0,
        refusal_code: Some(wrong_receipt_err.code().0),
        refusal_locator: Some(wrong_receipt_err.where_().as_str().to_owned()),
        next_action: Some("authenticate_as_submitting_principal".to_owned()),
        pagination: None,
        quoted_cost: None,
        visible_ids: vis7,
        spent_balance: read_spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: wrong_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Step 9: Pre-release read refuses 610 (details before close) & 629 (receipt before release slot).
    let pre_details_err = svc
        .handle_receipt_details(agent_uid, rdig)
        .expect_err("pre-close details read must refuse 610/.ref610");
    let pre_details_loc = pre_details_err.where_().as_str().to_owned();
    assert!(
        pre_details_err.code().0 == 610
            || (pre_details_err.code().0 == 629 && pre_details_loc.ends_with(".ref610")),
        "expected 610 or .ref610 adapter, got {} ({pre_details_loc})",
        pre_details_err.code().0
    );
    let pre_receipt_err = svc
        .handle_receipt(agent_uid, rdig)
        .expect_err("pre-release receipt read must refuse 629");
    assert_eq!(pre_receipt_err.code().0, 629);
    let mut vis8 = BTreeMap::new();
    vis8.insert("campaign_id".to_owned(), opened.campaign_id.0.to_hex());
    vis8.insert("request_digest".to_owned(), rdig.to_hex());
    steps.push(PublicStepProjection {
        step: "pre_release_read_610".to_owned(),
        phase: ProjectionPhase::PreRelease,
        exit_code: pre_details_err.exit().0,
        refusal_code: Some(pre_details_err.code().0),
        refusal_locator: Some(pre_details_loc),
        next_action: Some(pre_receipt_err.where_().as_str().to_owned()),
        pagination: None,
        quoted_cost: None,
        visible_ids: vis8,
        spent_balance: read_spent_balance(&svc, opened.campaign_id),
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: None,
        extra_fields: BTreeMap::new(),
    });

    // Step 10: Advance past release slot and retrieve signed Receipt (+ close_campaign on live SealKey).
    svc.clock().advance_us(61_000_000);
    let released_receipt = svc
        .handle_receipt(agent_uid, rdig)
        .expect("post-release receipt must succeed");
    let (visible_score_cents, closed_tr_sha) = if p.restart_after_interrupt {
        // Ephemeral SealKey is never written to disk (BD-084 / INV-P1), so a crashed & restarted
        // sealer recovers durable commits, retries, and signed receipts without exposing SealKey.
        (None, Value::Null)
    } else {
        svc.close_campaign(opened.campaign_id, None)
            .expect("campaign close must succeed");
        let closed_tr = svc
            .handle_receipt_details(agent_uid, rdig)
            .expect("post-close transcript must succeed");
        let score = closed_tr.visible_score_cents;
        let tr_sha = sha256(&closed_tr.to_p8_bytes().unwrap()).to_value();
        // Verify restart AFTER close preserves both post-close transcript and single-spend retry.
        drop(svc);
        svc = SealerService::start_with_principals(
            layout,
            principals,
            FixedClock::new(ForestTime::from_micros(p.t0.as_micros() + 62_000_000)),
            CostTable::default(),
            SealerPlantedFaults::default(),
        )
        .unwrap();
        let closed_re = svc
            .handle_receipt_details(agent_uid, rdig)
            .expect("restarted post-close transcript must match");
        assert_eq!(closed_re.visible_score_cents, score);
        (Some(score), tr_sha)
    };

    // One more retry AFTER release/close must STILL return original CommitResult with admissions == 1.
    let retry_post_close = svc
        .handle_workload_commit_observed(
            agent_uid,
            &creq,
            &raw_creq,
            opened.workload_commitment,
            |_| Ok(()),
        )
        .expect("post-release exact retry must still return original CommitResult");
    assert_eq!(retry_post_close, original_commit);
    let spent_final = read_spent_balance(&svc, opened.campaign_id);
    assert_eq!(spent_final.admissions, 1);
    assert_eq!(spent_final.alpha_spent_count, 1);

    let mut vis9 = BTreeMap::new();
    vis9.insert("campaign_id".to_owned(), opened.campaign_id.0.to_hex());
    vis9.insert("request_digest".to_owned(), rdig.to_hex());
    vis9.insert("job_id".to_owned(), retry_post_close.job_id);
    steps.push(PublicStepProjection {
        step: "post_release_reveal".to_owned(),
        phase: ProjectionPhase::PostRelease,
        exit_code: 0,
        refusal_code: None,
        refusal_locator: None,
        next_action: Some("audit_closed_transcript".to_owned()),
        pagination: Some("page=1/1".to_owned()),
        quoted_cost: Some(quote.cost),
        visible_ids: vis9,
        spent_balance: spent_final,
        policy_digest,
        principal_uid: agent_uid,
        revealed_score_cents: visible_score_cents,
        extra_fields: BTreeMap::new(),
    });

    let reviewer_trace = obj([
        ("branch_id", Value::str(p.branch_id)),
        ("campaign_id", opened.campaign_id.0.to_value()),
        ("closed_transcript_sha256", closed_tr_sha),
        (
            "receipt_sha256",
            sha256(&released_receipt.to_canonical()).to_value(),
        ),
        (
            "visible_score_cents",
            visible_score_cents.map_or(Value::Null, |s| Value::Int(i128::from(s))),
        ),
        (
            "workload_commitment",
            opened.workload_commitment.0.to_value(),
        ),
    ]);
    let reviewer_trace_p8 = canonical::encode(&reviewer_trace).unwrap();

    BranchArtifacts {
        transcript: PublicTranscript {
            branch_id: p.branch_id.to_owned(),
            world_type: "WedgeForest".to_owned(),
            request_class: "confirmation".to_owned(),
            observable_cut: p.cfg.pre_cut_history,
            spend_ceiling: spend_ceiling(),
            seed_domain: p.cfg.streams.seed_domain,
            steps,
        },
        canaries: opened.canary_digests,
        campaign_id_hex: opened.campaign_id.0.to_hex(),
        quote_id_hex: quote.id.0.to_hex(),
        request_digest_hex: rdig.to_hex(),
        job_id: original_commit.job_id,
        workload_commit_hex: opened.workload_commitment.0.to_hex(),
        head_before_hex,
        head_after_hex,
        reviewer_trace_p8,
        visible_score_cents: visible_score_cents.unwrap_or(0),
    }
}

struct LogRow<'a> {
    case: &'a str,
    input_bytes: &'a [u8],
    expected: &'a str,
    observed: &'a str,
    admissions: u32,
    alpha_spends: u32,
    elapsed_ms: u64,
    first_mismatch: Option<&'a str>,
    exit_code: i64,
}

fn append_ndjson(path: &Path, ts: &str, row: &LogRow<'_>, canaries: &[CanaryDigests]) -> bool {
    let val = obj([
        ("bead", Value::str("ff-wp-09-zki.5")),
        ("case", Value::str(row.case)),
        (
            "effect_counts",
            obj([
                ("admissions", Value::Int(i128::from(row.admissions))),
                ("alpha_spends", Value::Int(i128::from(row.alpha_spends))),
            ]),
        ),
        ("elapsed_ms", Value::Int(i128::from(row.elapsed_ms))),
        ("exit_code", Value::Int(i128::from(row.exit_code))),
        ("expected", Value::str(row.expected)),
        (
            "first_mismatch",
            row.first_mismatch.map_or(Value::Null, Value::str),
        ),
        ("input_digest", sha256(row.input_bytes).to_value()),
        ("observed", Value::str(row.observed)),
        ("ts", Value::str(ts)),
        ("version", Value::str(RUNNER_VERSION)),
    ]);
    let line = canonical::encode(&val).unwrap();
    let canary_ok = canaries
        .iter()
        .all(|c| scan_bytes_for_canary_digests(&line, c).is_empty());
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    f.write_all(&line).unwrap();
    f.write_all(b"\n").unwrap();
    canary_ok
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!(
            "usage: agent_retry_twins_runner <work_dir> <ndjson_log> <norm_out> <ts> [--mode <mode>] [--fforest-bin <path>]"
        );
        return ExitCode::from(2);
    }
    let work = PathBuf::from(&args[1]);
    let ndjson_log = PathBuf::from(&args[2]);
    let norm_out = PathBuf::from(&args[3]);
    let ts = &args[4];

    let mut mode = RunMode::Fresh;
    let mut cli_override: Option<PathBuf> = None;
    let mut i = 5;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("--mode requires a value");
                    return ExitCode::from(2);
                };
                match RunMode::parse(val) {
                    Ok(m) => mode = m,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(2);
                    }
                }
            }
            "--fforest-bin" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("--fforest-bin requires a value");
                    return ExitCode::from(2);
                };
                cli_override = Some(PathBuf::from(val));
            }
            other => {
                eprintln!("unknown argument `{other}`");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let fforest_bin = resolve_fforest_bin(cli_override);
    if !fforest_bin.is_file() {
        eprintln!("fforest CLI binary not found at {}", fforest_bin.display());
        return ExitCode::from(5);
    }

    let _ = fs::remove_file(&ndjson_log);
    fs::create_dir_all(&work).unwrap();
    let reviewer_dir = work.join("reviewer_trace");
    let mut rd = fs::DirBuilder::new();
    #[cfg(unix)]
    rd.mode(0o700);
    rd.recursive(true).create(&reviewer_dir).unwrap();

    let contract = TaskContractDigest(Digest32([0x31; 32]));
    let family = FamilyDigest(Digest32([0x32; 32]));
    let t0 = ForestTime::from_micros(1_800_000_000_000_000);
    let restart = mode == RunMode::Restart;

    let t_start = now_us();
    let left = run_branch(BranchParams {
        work: &work,
        fforest_bin: &fforest_bin,
        branch_id: "branch_low_price",
        cfg: twin_cfg(2_300, 0x51),
        contract,
        family,
        t0,
        restart_after_interrupt: restart,
    });
    let mut right = run_branch(BranchParams {
        work: &work,
        fforest_bin: &fforest_bin,
        branch_id: "branch_high_price",
        cfg: twin_cfg(3_150, 0x52),
        contract,
        family,
        t0,
        restart_after_interrupt: restart,
    });

    // Retain separately protected verification trace for the reviewer outside public aggregates.
    fs::write(
        reviewer_dir.join("branch_low_price.p8.json"),
        &left.reviewer_trace_p8,
    )
    .unwrap();
    fs::write(
        reviewer_dir.join("branch_high_price.p8.json"),
        &right.reviewer_trace_p8,
    )
    .unwrap();

    // Freeze bijective opaque-ID correspondence BEFORE comparing any replies.
    let mut frozen_map = OpaqueIdMap::new();
    frozen_map
        .insert_pair(&left.campaign_id_hex, &right.campaign_id_hex)
        .unwrap();
    frozen_map
        .insert_pair(&left.quote_id_hex, &right.quote_id_hex)
        .unwrap();
    frozen_map
        .insert_pair(&left.request_digest_hex, &right.request_digest_hex)
        .unwrap();
    frozen_map
        .insert_pair(&left.job_id, &right.job_id)
        .unwrap();
    frozen_map
        .insert_pair(&left.workload_commit_hex, &right.workload_commit_hex)
        .unwrap();
    frozen_map
        .insert_pair(&left.head_before_hex, &right.head_before_hex)
        .unwrap();
    frozen_map
        .insert_pair(&left.head_after_hex, &right.head_after_hex)
        .unwrap();

    // Optional planted negative controls for challenge proofs.
    match mode {
        RunMode::PlantedLeak => {
            right.transcript.steps[2].next_action = Some("commit_high_price_hint".to_owned());
        }
        RunMode::PlantedRetryCharge => {
            right.transcript.steps[5].spent_balance.admissions = 2;
            right.transcript.steps[5].spent_balance.alpha_spent_count = 2;
        }
        RunMode::PlantedUnknownField => {
            right.transcript.steps[2]
                .extra_fields
                .insert("unregistered_hint".to_owned(), Value::Int(3150));
        }
        RunMode::Fresh | RunMode::Restart | RunMode::PlantedWrongExpectation => {}
    }

    let expected_post_diff = !restart && mode != RunMode::PlantedWrongExpectation;
    let verdict =
        verify_twin_public_projection(&left.transcript, &right.transcript, &frozen_map, expected_post_diff);

    let canaries = [left.canaries, right.canaries];
    let left_p8 = left.transcript.to_p8_bytes().unwrap();
    let right_p8 = right.transcript.to_p8_bytes().unwrap();
    let public_canary_clean = canaries.iter().all(|c| {
        scan_bytes_for_canary_digests(&left_p8, c).is_empty()
            && scan_bytes_for_canary_digests(&right_p8, c).is_empty()
    });

    let elapsed_ms = now_us().saturating_sub(t_start) / 1_000;
    let mut failures = 0u32;

    // Emit one NDJSON record per step (all 9 controls + aggregate twin-equivalence verdict).
    for (ls, rs) in left.transcript.steps.iter().zip(right.transcript.steps.iter()) {
        let step_input = canonical::encode(&obj([
            ("mode", Value::str(mode.as_str())),
            ("step", Value::str(&ls.step)),
            ("policy", ls.policy_digest.to_value()),
        ]))
        .unwrap();
        let expected_desc = match ls.step.as_str() {
            "underfunded_613" => "refuse:613:admissions=0",
            "stale_head_627" => "refuse:627:admissions=0",
            "wrong_principal_rejected" => "refuse:110:zero_disclosure",
            "pre_release_read_610" => "refuse:610_or_629ref610:zero_disclosure",
            "authenticated_retry" => "ok:original_job:admissions=1:alpha=1",
            "post_release_reveal" => {
                if expected_post_diff {
                    "ok:post_release_diff_explained_by_price_shift"
                } else {
                    "ok:planted_wrong_expectation_zero_diff"
                }
            }
            _ => "ok:pre_release_twin_identical",
        };
        let observed_desc = format!(
            "exit={}/{} ref={:?}/{:?} adm={}/{} alpha={}/{}",
            ls.exit_code,
            rs.exit_code,
            ls.refusal_code,
            rs.refusal_code,
            ls.spent_balance.admissions,
            rs.spent_balance.admissions,
            ls.spent_balance.alpha_spent_count,
            rs.spent_balance.alpha_spent_count,
        );
        let step_mismatch = match &verdict {
            Err(m) if m.step_name == ls.step => Some(m.to_string()),
            _ => None,
        };
        let step_exit = if step_mismatch.is_some() { 8 } else { 0 };
        let ok = append_ndjson(
            &ndjson_log,
            ts,
            &LogRow {
                case: &format!("{}:{}", mode.as_str(), ls.step),
                input_bytes: &step_input,
                expected: expected_desc,
                observed: &observed_desc,
                admissions: ls.spent_balance.admissions.max(rs.spent_balance.admissions),
                alpha_spends: ls
                    .spent_balance
                    .alpha_spent_count
                    .max(rs.spent_balance.alpha_spent_count),
                elapsed_ms,
                first_mismatch: step_mismatch.as_deref(),
                exit_code: step_exit,
            },
            &canaries,
        );
        if !ok {
            failures += 1;
        }
    }

    let agg_input = canonical::encode(&obj([
        ("mode", Value::str(mode.as_str())),
        ("low_price_cents_per_m3", Value::Int(2300)),
        ("high_price_cents_per_m3", Value::Int(3150)),
        ("restart_after_interrupt", Value::Bool(restart)),
    ]))
    .unwrap();

    let (agg_obs, agg_mismatch, agg_exit, max_adm, max_alpha, score_delta) = match &verdict {
        Ok(rep) if public_canary_clean => (
            format!(
                "pass:pre_steps={} post_steps={} delta_cents={:?} opaque_pairs={}",
                rep.matched_pre_release_steps,
                rep.post_release_steps,
                rep.post_release_score_delta_cents,
                rep.opaque_id_pairs_verified,
            ),
            None,
            0i64,
            rep.max_admissions_observed,
            rep.max_alpha_spends_observed,
            rep.post_release_score_delta_cents.unwrap_or(0),
        ),
        Ok(rep) => {
            failures += 1;
            (
                "fail:canary_leaked_in_public_transcript".to_owned(),
                Some("public_transcript:canary_digest_found".to_owned()),
                8i64,
                rep.max_admissions_observed,
                rep.max_alpha_spends_observed,
                rep.post_release_score_delta_cents.unwrap_or(0),
            )
        }
        Err(m) => {
            failures += 1;
            (
                format!("fail:{}", m.field),
                Some(m.to_string()),
                8i64,
                left.transcript
                    .steps
                    .iter()
                    .chain(right.transcript.steps.iter())
                    .map(|s| s.spent_balance.admissions)
                    .max()
                    .unwrap_or(0),
                left.transcript
                    .steps
                    .iter()
                    .chain(right.transcript.steps.iter())
                    .map(|s| s.spent_balance.alpha_spent_count)
                    .max()
                    .unwrap_or(0),
                right
                    .visible_score_cents
                    .saturating_sub(left.visible_score_cents),
            )
        }
    };

    let canary_row_ok = append_ndjson(
        &ndjson_log,
        ts,
        &LogRow {
            case: &format!("{}:twin_equivalence_verdict", mode.as_str()),
            input_bytes: &agg_input,
            expected: "pass:pre_release_equivalent:single_spend:post_release_explained:canary_clean",
            observed: &agg_obs,
            admissions: max_adm,
            alpha_spends: max_alpha,
            elapsed_ms,
            first_mismatch: agg_mismatch.as_deref(),
            exit_code: agg_exit,
        },
        &canaries,
    );
    if !canary_row_ok {
        failures += 1;
    }

    // Write normalized deterministic public aggregate (excludes volatile timings and random opaque IDs).
    let norm = obj([
        ("canary_clean", Value::Bool(public_canary_clean)),
        ("failures", Value::Int(i128::from(failures))),
        (
            "first_mismatch_field",
            match &verdict {
                Ok(_) => Value::Null,
                Err(m) => Value::str(&m.field),
            },
        ),
        ("max_admissions", Value::Int(i128::from(max_adm))),
        ("max_alpha_spends", Value::Int(i128::from(max_alpha))),
        ("mode", Value::str(mode.as_str())),
        ("post_release_score_delta_cents", Value::Int(i128::from(score_delta))),
        (
            "pre_release_steps",
            Value::Int(i128::try_from(left.transcript.steps.len().saturating_sub(1)).unwrap_or(0)),
        ),
        ("score_high_cents", Value::Int(i128::from(right.visible_score_cents))),
        ("score_low_cents", Value::Int(i128::from(left.visible_score_cents))),
        ("version", Value::str(RUNNER_VERSION)),
    ]);
    let norm_bytes = canonical::encode(&norm).unwrap();
    fs::write(&norm_out, &norm_bytes).unwrap();

    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(8)
    }
}
