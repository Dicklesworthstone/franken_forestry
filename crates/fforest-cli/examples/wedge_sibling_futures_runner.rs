#![forbid(unsafe_code)]
//! Repeatable 14-step E2E runner for `ff-wp-10-o5t.5` (`e2e/wedge_sibling_futures.sh`).
//!
//! Runs three single-variable sealed sibling futures (`branch_base`, `branch_price_shift`,
//! `branch_inventory_shift`) plus `branch_unchanged_replay` in isolated scratch directories
//! (zero production spend, BD-342 `i=1` untouched), verifies pre-cut invariance, positive
//! controls, zero double-spend on restart/retry, zero canary leakage, and exercises real
//! `fforest-market::value::reconcile` (`147`, `185`, `190`, shared mill capacity, liability
//! ledger, unknown tail, `-$153,000.00` ties and one-cent neighbors).
//!
//! Usage: `wedge_sibling_futures_runner <work_dir> <ndjson_log> <norm_out> <ts>`

use fforest_claim::EvidenceClass;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{
    ContinuationDigest, Digest32, EvidenceRef, FamilyDigest, PolicyDigest, RightsBundleRef,
    RoundingSiteId, SupportRef, TaskContractDigest, TenantId, WorldKind,
};
use fforest_core::money::{
    Compounding, DatedCash, DayCount, FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis,
    MoneyBasisBook, MoneyBasisId, PriceLevel, RateClaim, RateSource, Rounding, RoundingRule,
    TaxBasis,
};
use fforest_core::refusal::RefusalCode;
use fforest_core::sha256::sha256;
use fforest_core::time::{CivilDate, ForestTime};
use fforest_core::units::Ratio;
use fforest_gym::arena::layout::{PrincipalsConfig, SealerLayout, parse_principals_toml};
use fforest_gym::arena::protocol::{CostTable, FixedClock, SealerPlantedFaults, SealerService};
use fforest_gym::arena::toy::{CanaryDigests, scan_bytes_for_canary_digests};
use fforest_gym::arena::workload::{
    BaselineArmSpec, BaselineIdTag, ClosedExecutionTranscript, ForestCampaignConfig,
    StreamCoordinates,
};
use fforest_gym::wire::{
    Budget, ConfirmationRequest, EstimateRequest, Quote, request_digest,
};
use fforest_market::value::dcf::{
    CarryTreatment, CashLine, CashPurpose, CashSet, CashTag, DcfBasis, DcfRequest, TerminalMark,
    ValueSource,
};
use fforest_market::value::reconcile::{
    HandoffReconcileRequest, IndeterminateReason, LiabilityEntry, LiabilityLedger, RobustVerdict,
    StandSuccessorOption, StandSuccessorSet, TerminalBounds, classify_terminal_advantage,
    reconcile_terminal_handoff, solve_whole_ownership_successor,
};
use fforest_market::value::{Carry, CashBasis};
use fforest_runtime::wall_clock;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

const PAIR_ID: &str = "fixture-pair-sabine-o5t5-v1";

fn setup_sealer(root: &Path, name: &str) -> (SealerLayout, PrincipalsConfig, u32) {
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
    let agent_uid = own.wrapping_add(301);
    let principals_path = base.join("sealer_principals.toml");
    let toml = format!(
        "sealer_uid = {own}\n\n[[principal]]\nname = \"wedge-o5t5\"\nuid = {agent_uid}\n"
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

fn frozen_cfg(price_cents_per_m3: i64, growth_scale_bps: i64) -> ForestCampaignConfig {
    ForestCampaignConfig {
        world_name: "Analog-SabinePine-01".into(),
        growth_family_id: "fs1-thin".into(),
        authorized_build: Digest32([0x91; 32]),
        landbase: Digest32([0x92; 32]),
        pre_cut_history: Digest32([0x93; 32]),
        policy: PolicyDigest(Digest32([0x94; 32])),
        procedure: Digest32([0x95; 32]),
        streams: StreamCoordinates {
            seed_domain: "SABINE-O5T5-VINTAGE-2026Q1".into(),
            stream_family: Digest32([0x97; 32]),
            replicates: vec![0, 1],
            period_count: 2,
        },
        baseline_slate: full_slate(),
        eval_config: Digest32([0x96; 32]),
        hidden_growth_scale_bps: vec![growth_scale_bps],
        hidden_price_cents_per_m3: vec![price_cents_per_m3],
        score_bias_cents: 0,
        explicit_seed: Some(Digest32([0x55; 32])),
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
        contract: est.contract,
        tighten: est.tighten.clone(),
        quote: q.id,
    }
}

fn now_us() -> u64 {
    u64::try_from(wall_clock().as_micros().max(0)).unwrap_or(0)
}

fn peak_rss_kb() -> u64 {
    if let Ok(text) = fs::read_to_string("/proc/self/status") {
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("VmHWM:") {
                let num = rest.split_whitespace().next().unwrap_or("0");
                if let Ok(kb) = num.parse::<u64>() {
                    return kb;
                }
            }
        }
    }
    0
}

struct StepEntry<'a> {
    branch: &'a str,
    expected: &'a str,
    actual: &'a str,
    input_bytes: &'a [u8],
    receipt_bytes: Option<&'a [u8]>,
    status: &'a str,
    exit: i64,
    wall_ms: u64,
    ok: bool,
}

struct NdjsonLog<'a> {
    path: &'a Path,
    ts: &'a str,
    canaries: Vec<CanaryDigests>,
    failures: u32,
}

impl<'a> NdjsonLog<'a> {
    fn record(&mut self, e: StepEntry<'_>) {
        if !e.ok {
            self.failures += 1;
        }
        let receipt_hash = e
            .receipt_bytes
            .map_or(Value::Null, |b| sha256(b).to_value());
        let row = obj([
            ("actual", Value::str(e.actual)),
            ("bead", Value::str("ff-wp-10-o5t.5")),
            ("branch", Value::str(e.branch)),
            ("exit", Value::Int(i128::from(e.exit))),
            ("expected", Value::str(e.expected)),
            ("input_sha256", sha256(e.input_bytes).to_value()),
            ("pair_id", Value::str(PAIR_ID)),
            ("peak_rss_kb", Value::Int(i128::from(peak_rss_kb()))),
            ("receipt_sha256", receipt_hash),
            ("status", Value::str(e.status)),
            ("ts", Value::str(self.ts)),
            ("verdict", Value::str(if e.ok { "pass" } else { "fail" })),
            ("wall_ms", Value::Int(i128::from(e.wall_ms))),
        ]);
        let line = canonical::encode(&row).unwrap();
        for c in &self.canaries {
            if !scan_bytes_for_canary_digests(&line, c).is_empty() {
                self.failures += 1;
            }
        }
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.path)
            .unwrap();
        f.write_all(&line).unwrap();
        f.write_all(b"\n").unwrap();
    }
}

struct BranchRun {
    pre_obs_bytes: Vec<u8>,
    pre_refusal_bytes: Vec<u8>,
    pre_retry_ok: bool,
    post_retry_ok: bool,
    restart_norm_eq: bool,
    spends_after_restart: usize,
    canary_clean: bool,
    transcript: ClosedExecutionTranscript,
    canaries: CanaryDigests,
    wall_ms: u64,
}

fn run_sealed_branch(
    work: &Path,
    name: &str,
    cfg: &ForestCampaignConfig,
    contract: TaskContractDigest,
    family: FamilyDigest,
    t0: ForestTime,
) -> BranchRun {
    let start_us = now_us();
    let (layout, principals, agent) = setup_sealer(work, name);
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
    let est = EstimateRequest {
        campaign: opened.campaign_id,
        index: 1,
        candidate: cfg.policy,
        budget: powered_budget(),
        contract,
        tighten: None,
    };
    let q = svc
        .handle_workload_estimate(agent, &est, opened.workload_commitment)
        .unwrap();
    let creq = make_creq(&est, &q);
    let raw = creq.to_canonical();
    let rdig = request_digest(agent, &creq);
    let adm = svc
        .handle_workload_commit_observed(agent, &creq, &raw, opened.workload_commitment, |_| {
            Ok(())
        })
        .unwrap();
    let retry_pre = svc
        .handle_workload_commit_observed(agent, &creq, &raw, opened.workload_commitment, |_| {
            Ok(())
        })
        .unwrap();
    let pre_retry_ok = retry_pre == adm
        && svc.campaign_next_index(opened.campaign_id) == Some(2)
        && svc.campaign_alpha_spent(opened.campaign_id).unwrap().len() == 1;

    let pre_err = svc.handle_receipt_details(agent, rdig).unwrap_err();
    let pre_refusal_bytes = canonical::encode(&pre_err.to_value()).unwrap();
    let obs = svc.public_observation(rdig).unwrap();
    let pre_obs_bytes = format!("{obs:?}").into_bytes();

    svc.clock().advance_us(61_000_000);
    let _ = svc.handle_receipt(agent, rdig).unwrap();
    svc.close_campaign(opened.campaign_id, None).unwrap();
    let tr = svc.handle_receipt_details(agent, rdig).unwrap();

    drop(svc);
    let mut svc_re = SealerService::start_with_principals(
        layout,
        principals,
        FixedClock::new(ForestTime::from_micros(t0.as_micros() + 62_000_000)),
        CostTable::default(),
        SealerPlantedFaults::default(),
    )
    .unwrap();
    let retry_post = svc_re
        .handle_workload_commit_observed(agent, &creq, &raw, opened.workload_commitment, |_| {
            Ok(())
        })
        .unwrap();
    let spends_after_restart = svc_re
        .campaign_alpha_spent(opened.campaign_id)
        .unwrap()
        .len();
    let post_retry_ok = retry_post == adm && spends_after_restart == 1;
    let tr_re = svc_re.handle_receipt_details(agent, rdig).unwrap();
    let restart_norm_eq = tr.normalized_for_replay().to_p8_bytes().unwrap()
        == tr_re.normalized_for_replay().to_p8_bytes().unwrap();
    let canary_clean = scan_bytes_for_canary_digests(&tr.to_p8_bytes().unwrap(), &opened.canary_digests)
        .is_empty();
    let end_us = now_us();
    let wall_ms = end_us.saturating_sub(start_us) / 1_000;

    BranchRun {
        pre_obs_bytes,
        pre_refusal_bytes,
        pre_retry_ok,
        post_retry_ok,
        restart_norm_eq,
        spends_after_restart,
        canary_clean,
        transcript: tr,
        canaries: opened.canary_digests,
        wall_ms,
    }
}

fn usd_env() -> (MoneyBasisBook, FaUnitScales, FaUnitRef, MoneyBasisId, Rounding) {
    let unit = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let units = FaUnitScales::from_rows([(unit.clone(), 2)]).unwrap();
    let basis = MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    };
    let mut bases = MoneyBasisBook::default();
    let basis_id = bases.intern(basis).unwrap();
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("o5t5-reconcile").unwrap(),
    };
    (bases, units, unit, basis_id, rounding)
}

fn yr(y: i32) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(y, 1, 1).unwrap(), 0).unwrap()
}

fn src(b: u8) -> ValueSource {
    ValueSource {
        reference: EvidenceRef {
            digest: Digest32([b; 32]),
        },
        class: EvidenceClass::Derived,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 4 {
        eprintln!(
            "usage: wedge_sibling_futures_runner <work_dir> <ndjson_log> <norm_out> <ts>"
        );
        return ExitCode::from(2);
    }
    let work = PathBuf::from(&args[0]);
    let log_path = PathBuf::from(&args[1]);
    let norm_out = PathBuf::from(&args[2]);
    let ts = &args[3];
    let contract = TaskContractDigest(Digest32([0x31; 32]));
    let family = FamilyDigest(Digest32([0x32; 32]));
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);

    let cfg_base = frozen_cfg(3_200, 10_000);
    let cfg_price = frozen_cfg(4_800, 10_000);
    let cfg_inv = frozen_cfg(3_200, 12_500);

    let r_base = run_sealed_branch(&work, "branch_base", &cfg_base, contract, family, t0);
    let r_price = run_sealed_branch(&work, "branch_price_shift", &cfg_price, contract, family, t0);
    let r_inv = run_sealed_branch(&work, "branch_inventory_shift", &cfg_inv, contract, family, t0);
    let r_replay = run_sealed_branch(
        &work,
        "branch_unchanged_replay",
        &cfg_base,
        contract,
        family,
        t0,
    );

    let mut log = NdjsonLog {
        path: &log_path,
        ts,
        canaries: vec![r_base.canaries, r_price.canaries, r_inv.canaries, r_replay.canaries],
        failures: 0,
    };

    // Step 1: pre_cut_invariance_and_preclose_610
    let inv_obs_eq = r_base.pre_obs_bytes == r_price.pre_obs_bytes
        && r_base.pre_obs_bytes == r_inv.pre_obs_bytes
        && r_base.pre_obs_bytes == r_replay.pre_obs_bytes;
    let inv_ref_eq = r_base.pre_refusal_bytes == r_price.pre_refusal_bytes
        && r_base.pre_refusal_bytes == r_inv.pre_refusal_bytes
        && r_base.pre_refusal_bytes == r_replay.pre_refusal_bytes;
    let all_canaries_clean =
        r_base.canary_clean && r_price.canary_clean && r_inv.canary_clean && r_replay.canary_clean;
    let ok1 = inv_obs_eq && inv_ref_eq && all_canaries_clean;
    log.record(StepEntry {
        branch: "pre_cut_invariance_and_preclose_610",
        expected: "obs_eq=true ref_eq=true canaries_clean=true",
        actual: &format!(
            "obs_eq={inv_obs_eq} ref_eq={inv_ref_eq} canaries_clean={all_canaries_clean}"
        ),
        input_bytes: &r_base.pre_obs_bytes,
        receipt_bytes: Some(&r_base.pre_refusal_bytes),
        status: if ok1 { "invariant" } else { "leaked" },
        exit: 0,
        wall_ms: r_base.wall_ms,
        ok: ok1,
    });

    // Step 2: positive_control_price_shift_changes_outcome
    let price_changed =
        r_price.transcript.visible_score_cents != r_base.transcript.visible_score_cents
            && r_price.transcript.receipt_bytes_hex != r_base.transcript.receipt_bytes_hex
            && !r_price.transcript.quarantined
            && r_price.transcript.replay_matched;
    log.record(StepEntry {
        branch: "positive_control_price_shift_changes_outcome",
        expected: "changed_outcome=true quarantined=false replay_matched=true",
        actual: &format!(
            "base={} price={} changed={price_changed}",
            r_base.transcript.visible_score_cents, r_price.transcript.visible_score_cents
        ),
        input_bytes: b"price_shift_control",
        receipt_bytes: Some(r_price.transcript.receipt_bytes_hex.as_bytes()),
        status: if price_changed { "changed" } else { "uninformative" },
        exit: 0,
        wall_ms: r_price.wall_ms,
        ok: price_changed,
    });

    // Step 3: positive_control_inventory_shift_changes_outcome
    let inv_changed =
        r_inv.transcript.visible_score_cents != r_base.transcript.visible_score_cents
            && r_inv.transcript.visible_score_cents != r_price.transcript.visible_score_cents
            && r_inv.transcript.receipt_bytes_hex != r_base.transcript.receipt_bytes_hex
            && !r_inv.transcript.quarantined
            && r_inv.transcript.replay_matched;
    log.record(StepEntry {
        branch: "positive_control_inventory_shift_changes_outcome",
        expected: "changed_outcome=true distinct_from_price=true",
        actual: &format!(
            "base={} inv={} changed={inv_changed}",
            r_base.transcript.visible_score_cents, r_inv.transcript.visible_score_cents
        ),
        input_bytes: b"inventory_shift_control",
        receipt_bytes: Some(r_inv.transcript.receipt_bytes_hex.as_bytes()),
        status: if inv_changed { "changed" } else { "uninformative" },
        exit: 0,
        wall_ms: r_inv.wall_ms,
        ok: inv_changed,
    });

    // Step 4: unchanged_replay_and_idempotent_retry
    let ok4 = r_base.pre_retry_ok
        && r_base.post_retry_ok
        && r_base.restart_norm_eq
        && r_replay.pre_retry_ok
        && r_replay.post_retry_ok
        && r_replay.restart_norm_eq
        && r_base.transcript.visible_score_cents == r_replay.transcript.visible_score_cents
        && r_base.transcript.reconciliation.arms == r_replay.transcript.reconciliation.arms;
    log.record(StepEntry {
        branch: "unchanged_replay_and_idempotent_retry",
        expected: "score_eq=true arms_eq=true spends=1 restart_eq=true",
        actual: &format!(
            "score_eq={} arms_eq={} spends={} restart_eq={}",
            r_base.transcript.visible_score_cents == r_replay.transcript.visible_score_cents,
            r_base.transcript.reconciliation.arms == r_replay.transcript.reconciliation.arms,
            r_replay.spends_after_restart,
            r_replay.restart_norm_eq
        ),
        input_bytes: b"unchanged_replay",
        receipt_bytes: Some(r_replay.transcript.receipt_bytes_hex.as_bytes()),
        status: if ok4 { "replayed" } else { "mismatch" },
        exit: 0,
        wall_ms: r_replay.wall_ms,
        ok: ok4,
    });

    // Terminal-rights & shared-capacity reconciliation environment.
    let (bases, units, unit, basis_id, rounding) = usd_env();
    let rate = RateClaim {
        value: Ratio::new(0, 1).unwrap(),
        compounding: Compounding::Annual,
        day_count: DayCount::Act365Fixed,
        basis: basis_id,
        valuation_at: yr(2029),
        source: RateSource::OwnerHurdle,
    };
    let rate_src = src(0x01);
    let r_land = RightsBundleRef(Digest32([0xa1; 32]));
    let r_timber = RightsBundleRef(Digest32([0xa2; 32]));
    let rights = [r_land, r_timber];
    let mk_money = |cents: i128| {
        Money::from_minor_units(cents, unit.clone(), basis_id, &bases, &units).unwrap()
    };
    let dcf_basis = DcfBasis {
        world: WorldKind::Shadow {
            tenant: TenantId::new("sabine-o5t5").unwrap(),
        },
        cash: CashBasis {
            support: SupportRef(Digest32([0x50; 32])),
            per: None,
        },
        unit: unit.clone(),
        money: basis_id,
    };
    let cand_cash = CashSet::supplied(
        dcf_basis.clone(),
        vec![
            CashLine {
                cash: DatedCash {
                    amount: mk_money(15_300_000),
                    settlement_at: yr(2029),
                },
                available_at: yr(2029),
                source: src(0x02),
                tag: CashTag::Realized {
                    occurrence: Digest32([0x61; 32]),
                },
                purpose: CashPurpose::Operating,
            },
            CashLine {
                cash: DatedCash {
                    amount: mk_money(0),
                    settlement_at: yr(2029),
                },
                available_at: yr(2029),
                source: src(0x03),
                tag: CashTag::Realized {
                    occurrence: Digest32([0x62; 32]),
                },
                purpose: CashPurpose::Carry,
            },
        ],
    );
    let base_cash = CashSet::supplied(
        dcf_basis.clone(),
        vec![CashLine {
            cash: DatedCash {
                amount: mk_money(0),
                settlement_at: yr(2029),
            },
            available_at: yr(2029),
            source: src(0x04),
            tag: CashTag::Realized {
                occurrence: Digest32([0x63; 32]),
            },
            purpose: CashPurpose::Carry,
        }],
    );
    let empty_liab = LiabilityLedger::default();
    let base_dcf_req = DcfRequest {
        cash: &base_cash,
        rights: &rights,
        terminal: &[],
        carry: CarryTreatment::Included,
        rate: &rate,
        rate_source: &rate_src,
        rate_available_at: yr(2029),
        horizon_end: yr(2030),
        as_known_at: yr(2030),
        require_complete: false,
    };
    let cand_dcf_req = DcfRequest {
        cash: &cand_cash,
        ..base_dcf_req
    };

    // Step 5: refusal_147_undeclared_carry
    let s5 = now_us();
    let e147 = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: None,
            candidate_dcf: &cand_dcf_req,
            baseline_dcf: &base_dcf_req,
            candidate_liabilities: &empty_liab,
            baseline_liabilities: &empty_liab,
            terminal_bounds_override: None,
            shared_capacity_units: None,
            candidate_successors: None,
            baseline_successors: None,
        },
        &bases,
        &units,
        &rounding,
        20_000,
    )
    .unwrap_err();
    let ok5 = e147.code() == RefusalCode(147) && e147.exit_code() == 2;
    log.record(StepEntry {
        branch: "refusal_147_undeclared_carry",
        expected: "147/2",
        actual: &format!("{}/{}", e147.code().0, e147.exit_code()),
        input_bytes: b"carry=None",
        receipt_bytes: None,
        status: "refused",
        exit: i64::from(e147.exit_code()),
        wall_ms: now_us().saturating_sub(s5) / 1_000,
        ok: ok5,
    });

    // Step 6: refusal_185_terminal_double_count
    let s6 = now_us();
    let dbl_cash = CashSet::supplied(
        dcf_basis.clone(),
        vec![
            CashLine {
                cash: DatedCash {
                    amount: mk_money(15_300_000),
                    settlement_at: yr(2029),
                },
                available_at: yr(2029),
                source: src(0x05),
                tag: CashTag::Realized {
                    occurrence: Digest32([0x64; 32]),
                },
                purpose: CashPurpose::Disposal {
                    rights: vec![r_timber],
                },
            },
            CashLine {
                cash: DatedCash {
                    amount: mk_money(0),
                    settlement_at: yr(2029),
                },
                available_at: yr(2029),
                source: src(0x06),
                tag: CashTag::Realized {
                    occurrence: Digest32([0x65; 32]),
                },
                purpose: CashPurpose::Carry,
            },
        ],
    );
    let dbl_term = [TerminalMark {
        rights: vec![r_timber],
        at: yr(2030),
        amount: mk_money(5_000_000),
        continuation: ContinuationDigest(Digest32([0x71; 32])),
        draw: None,
        carry: CarryTreatment::Included,
        available_at: yr(2030),
        source: src(0x07),
    }];
    let dbl_req = DcfRequest {
        cash: &dbl_cash,
        terminal: &dbl_term,
        require_complete: false,
        ..cand_dcf_req
    };
    let e185 = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included { annual: mk_money(0) }),
            candidate_dcf: &dbl_req,
            baseline_dcf: &base_dcf_req,
            candidate_liabilities: &empty_liab,
            baseline_liabilities: &empty_liab,
            terminal_bounds_override: None,
            shared_capacity_units: None,
            candidate_successors: None,
            baseline_successors: None,
        },
        &bases,
        &units,
        &rounding,
        20_000,
    )
    .unwrap_err();
    let ok6 = e185.code() == RefusalCode(185) && e185.exit_code() == 3;
    log.record(StepEntry {
        branch: "refusal_185_terminal_double_count",
        expected: "185/3",
        actual: &format!("{}/{}", e185.code().0, e185.exit_code()),
        input_bytes: b"double_count_r_timber",
        receipt_bytes: None,
        status: "refused",
        exit: i64::from(e185.exit_code()),
        wall_ms: now_us().saturating_sub(s6) / 1_000,
        ok: ok6,
    });

    // Step 7: refusal_190_partial_value_as_total
    let s7 = now_us();
    let req_complete = DcfRequest {
        require_complete: true,
        ..cand_dcf_req
    };
    let e190 = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included { annual: mk_money(0) }),
            candidate_dcf: &req_complete,
            baseline_dcf: &base_dcf_req,
            candidate_liabilities: &empty_liab,
            baseline_liabilities: &empty_liab,
            terminal_bounds_override: None,
            shared_capacity_units: None,
            candidate_successors: None,
            baseline_successors: None,
        },
        &bases,
        &units,
        &rounding,
        20_000,
    )
    .unwrap_err();
    let ok7 = e190.code() == RefusalCode(190) && e190.exit_code() == 3;
    log.record(StepEntry {
        branch: "refusal_190_partial_value_as_total",
        expected: "190/3",
        actual: &format!("{}/{}", e190.code().0, e190.exit_code()),
        input_bytes: b"partial_as_total",
        receipt_bytes: None,
        status: "refused",
        exit: i64::from(e190.exit_code()),
        wall_ms: now_us().saturating_sub(s7) / 1_000,
        ok: ok7,
    });

    // Step 8: shared_mill_slot_forbids_double_use
    let s8 = now_us();
    let cand_succ = vec![
        StandSuccessorSet {
            stand_id: "sabine-north".into(),
            options: vec![StandSuccessorOption {
                action_id: "hold_thinned".into(),
                mill_units_used: 0,
                value_cents_at_ref: 5_000_000,
            }],
        },
        StandSuccessorSet {
            stand_id: "sabine-south".into(),
            options: vec![StandSuccessorOption {
                action_id: "hold_thinned".into(),
                mill_units_used: 0,
                value_cents_at_ref: 5_000_000,
            }],
        },
    ];
    let base_succ = vec![
        StandSuccessorSet {
            stand_id: "sabine-north".into(),
            options: vec![
                StandSuccessorOption {
                    action_id: "mill_slot_cut".into(),
                    mill_units_used: 1,
                    value_cents_at_ref: 16_000_000,
                },
                StandSuccessorOption {
                    action_id: "defer_no_slot".into(),
                    mill_units_used: 0,
                    value_cents_at_ref: 9_000_000,
                },
            ],
        },
        StandSuccessorSet {
            stand_id: "sabine-south".into(),
            options: vec![
                StandSuccessorOption {
                    action_id: "mill_slot_cut".into(),
                    mill_units_used: 1,
                    value_cents_at_ref: 16_000_000,
                },
                StandSuccessorOption {
                    action_id: "defer_no_slot".into(),
                    mill_units_used: 0,
                    value_cents_at_ref: 9_000_000,
                },
            ],
        },
    ];
    let wo_base = solve_whole_ownership_successor(1, &base_succ).unwrap();
    let shared_rec = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included { annual: mk_money(0) }),
            candidate_dcf: &cand_dcf_req,
            baseline_dcf: &base_dcf_req,
            candidate_liabilities: &empty_liab,
            baseline_liabilities: &empty_liab,
            terminal_bounds_override: None,
            shared_capacity_units: Some(1),
            candidate_successors: Some(&cand_succ),
            baseline_successors: Some(&base_succ),
        },
        &bases,
        &units,
        &rounding,
        20_000,
    )
    .unwrap();
    let ok8 = wo_base.independent_violates_capacity
        && wo_base.independent_best_cents == 32_000_000
        && wo_base.feasible_joint_best_cents == 25_000_000
        && shared_rec.verdict
            == RobustVerdict::RobustWin {
                min_total_diff_cents: 300_000,
            };
    log.record(StepEntry {
        branch: "shared_mill_slot_forbids_double_use",
        expected: "indep=32000000(violates) joint=25000000 verdict=robust_win(+300000)",
        actual: &format!(
            "indep={}(violates={}) joint={} verdict={}",
            wo_base.independent_best_cents,
            wo_base.independent_violates_capacity,
            wo_base.feasible_joint_best_cents,
            shared_rec.verdict.label()
        ),
        input_bytes: b"shared_mill_slot_cap_1",
        receipt_bytes: Some(&shared_rec.p8_bytes),
        status: "reconciled",
        exit: 0,
        wall_ms: now_us().saturating_sub(s8) / 1_000,
        ok: ok8,
    });

    // Step 9: liability_ledger_deduction
    let s9 = now_us();
    let cand_liab = LiabilityLedger {
        entries: vec![LiabilityEntry {
            id: "road-and-replant-2030".into(),
            obligation: mk_money(400_000),
            settled_at: yr(2030),
            available_at: yr(2030),
            source: src(0x09),
        }],
    };
    let liab_rec = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included { annual: mk_money(0) }),
            candidate_dcf: &cand_dcf_req,
            baseline_dcf: &base_dcf_req,
            candidate_liabilities: &cand_liab,
            baseline_liabilities: &empty_liab,
            terminal_bounds_override: None,
            shared_capacity_units: Some(1),
            candidate_successors: Some(&cand_succ),
            baseline_successors: Some(&base_succ),
        },
        &bases,
        &units,
        &rounding,
        20_000,
    )
    .unwrap();
    let ok9 = liab_rec.dated_diff_cents == 14_900_000
        && liab_rec.verdict
            == RobustVerdict::RobustLoss {
                max_total_diff_cents: -100_000,
            };
    log.record(StepEntry {
        branch: "liability_ledger_deduction",
        expected: "dated_diff=14900000 verdict=robust_loss(-100000)",
        actual: &format!(
            "dated_diff={} verdict={}",
            liab_rec.dated_diff_cents,
            liab_rec.verdict.label()
        ),
        input_bytes: b"liability_400000",
        receipt_bytes: Some(&liab_rec.p8_bytes),
        status: "reconciled",
        exit: 0,
        wall_ms: now_us().saturating_sub(s9) / 1_000,
        ok: ok9,
    });

    // Step 10: thin_153k_unknown_tail_stays_unknown
    let s10 = now_us();
    let unk_rec = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included { annual: mk_money(0) }),
            candidate_dcf: &cand_dcf_req,
            baseline_dcf: &base_dcf_req,
            candidate_liabilities: &empty_liab,
            baseline_liabilities: &empty_liab,
            terminal_bounds_override: None,
            shared_capacity_units: None,
            candidate_successors: None,
            baseline_successors: None,
        },
        &bases,
        &units,
        &rounding,
        20_000,
    )
    .unwrap();
    let ok10 = unk_rec.dated_diff_cents == 15_300_000
        && unk_rec.verdict
            == RobustVerdict::Indeterminate {
                reason: IndeterminateReason::UnknownTail,
                min_total_diff_cents: None,
                max_total_diff_cents: None,
            };
    log.record(StepEntry {
        branch: "thin_153k_unknown_tail_stays_unknown",
        expected: "indeterminate(unknown_tail)",
        actual: unk_rec.verdict.label(),
        input_bytes: b"c=15300000 tail=(None,None)",
        receipt_bytes: Some(&unk_rec.p8_bytes),
        status: "unknown_tail",
        exit: 0,
        wall_ms: now_us().saturating_sub(s10) / 1_000,
        ok: ok10,
    });

    // Step 11: thin_153k_lower_tie_and_one_cent_neighbors
    let s11 = now_us();
    let c = 15_300_000i128;
    let lo_below = classify_terminal_advantage(
        c,
        TerminalBounds {
            lower_cents: Some(-15_300_001),
            upper_cents: Some(-15_299_999),
        },
    )
    .unwrap();
    let lo_tie = classify_terminal_advantage(
        c,
        TerminalBounds {
            lower_cents: Some(-15_300_000),
            upper_cents: Some(-15_300_000),
        },
    )
    .unwrap();
    let lo_above = classify_terminal_advantage(
        c,
        TerminalBounds {
            lower_cents: Some(-15_299_999),
            upper_cents: Some(-15_299_999),
        },
    )
    .unwrap();
    let ok11 = matches!(
        lo_below,
        RobustVerdict::Indeterminate {
            reason: IndeterminateReason::StraddlesZero,
            ..
        }
    ) && matches!(
        lo_tie,
        RobustVerdict::Indeterminate {
            reason: IndeterminateReason::ExactTie,
            ..
        }
    ) && lo_above
        == RobustVerdict::RobustWin {
            min_total_diff_cents: 1,
        };
    log.record(StepEntry {
        branch: "thin_153k_lower_tie_and_one_cent_neighbors",
        expected: "straddle,tie,robust_win(+1)",
        actual: &format!(
            "{},{},{}",
            lo_below.label(),
            lo_tie.label(),
            lo_above.label()
        ),
        input_bytes: b"lower_tie_neighbors",
        receipt_bytes: None,
        status: "classified",
        exit: 0,
        wall_ms: now_us().saturating_sub(s11) / 1_000,
        ok: ok11,
    });

    // Step 12: thin_153k_upper_tie_and_one_cent_neighbors
    let s12 = now_us();
    let hi_below = classify_terminal_advantage(
        c,
        TerminalBounds {
            lower_cents: Some(-15_300_002),
            upper_cents: Some(-15_300_001),
        },
    )
    .unwrap();
    let hi_tie = classify_terminal_advantage(
        c,
        TerminalBounds {
            lower_cents: Some(-15_300_002),
            upper_cents: Some(-15_300_000),
        },
    )
    .unwrap();
    let hi_above = classify_terminal_advantage(
        c,
        TerminalBounds {
            lower_cents: Some(-15_300_002),
            upper_cents: Some(-15_299_999),
        },
    )
    .unwrap();
    let ok12 = hi_below
        == RobustVerdict::RobustLoss {
            max_total_diff_cents: -1,
        }
        && matches!(
            hi_tie,
            RobustVerdict::Indeterminate {
                reason: IndeterminateReason::ExactTie,
                ..
            }
        )
        && matches!(
            hi_above,
            RobustVerdict::Indeterminate {
                reason: IndeterminateReason::StraddlesZero,
                ..
            }
        );
    log.record(StepEntry {
        branch: "thin_153k_upper_tie_and_one_cent_neighbors",
        expected: "robust_loss(-1),tie,straddle",
        actual: &format!(
            "{},{},{}",
            hi_below.label(),
            hi_tie.label(),
            hi_above.label()
        ),
        input_bytes: b"upper_tie_neighbors",
        receipt_bytes: None,
        status: "classified",
        exit: 0,
        wall_ms: now_us().saturating_sub(s12) / 1_000,
        ok: ok12,
    });

    // Step 13: missing_one_endpoint_preserves_unknown
    let s13 = now_us();
    let m_up = classify_terminal_advantage(
        c,
        TerminalBounds {
            lower_cents: Some(-15_300_000),
            upper_cents: None,
        },
    )
    .unwrap();
    let m_lo = classify_terminal_advantage(
        c,
        TerminalBounds {
            lower_cents: None,
            upper_cents: Some(-15_300_000),
        },
    )
    .unwrap();
    let one_win = classify_terminal_advantage(
        c,
        TerminalBounds {
            lower_cents: Some(-15_299_999),
            upper_cents: None,
        },
    )
    .unwrap();
    let one_loss = classify_terminal_advantage(
        c,
        TerminalBounds {
            lower_cents: None,
            upper_cents: Some(-15_300_001),
        },
    )
    .unwrap();
    let ok13 = matches!(
        m_up,
        RobustVerdict::Indeterminate {
            reason: IndeterminateReason::MissingUpperBound,
            ..
        }
    ) && matches!(
        m_lo,
        RobustVerdict::Indeterminate {
            reason: IndeterminateReason::MissingLowerBound,
            ..
        }
    ) && one_win.is_robust_win()
        && one_loss.is_robust_loss();
    log.record(StepEntry {
        branch: "missing_one_endpoint_preserves_unknown",
        expected: "missing_upper,missing_lower,robust_win,robust_loss",
        actual: &format!(
            "{},{},{},{}",
            m_up.label(),
            m_lo.label(),
            one_win.label(),
            one_loss.label()
        ),
        input_bytes: b"missing_endpoints",
        receipt_bytes: None,
        status: "classified",
        exit: 0,
        wall_ms: now_us().saturating_sub(s13) / 1_000,
        ok: ok13,
    });

    // Step 14: end_to_end_sealed_branches_reconciled
    let s14 = now_us();
    let mk_branch_cash = |score: i64, occ_byte: u8| {
        CashSet::supplied(
            dcf_basis.clone(),
            vec![
                CashLine {
                    cash: DatedCash {
                        amount: mk_money(i128::from(score)),
                        settlement_at: yr(2029),
                    },
                    available_at: yr(2029),
                    source: src(occ_byte),
                    tag: CashTag::Realized {
                        occurrence: Digest32([occ_byte; 32]),
                    },
                    purpose: CashPurpose::Operating,
                },
                CashLine {
                    cash: DatedCash {
                        amount: mk_money(0),
                        settlement_at: yr(2029),
                    },
                    available_at: yr(2029),
                    source: src(occ_byte.wrapping_add(1)),
                    tag: CashTag::Realized {
                        occurrence: Digest32([occ_byte.wrapping_add(1); 32]),
                    },
                    purpose: CashPurpose::Carry,
                },
            ],
        )
    };
    let branch_base_cash = mk_branch_cash(r_base.transcript.visible_score_cents, 0x81);
    let branch_price_cash = mk_branch_cash(r_price.transcript.visible_score_cents, 0x83);
    let branch_inv_cash = mk_branch_cash(r_inv.transcript.visible_score_cents, 0x85);
    let req_b = DcfRequest {
        cash: &branch_base_cash,
        ..base_dcf_req
    };
    let req_p = DcfRequest {
        cash: &branch_price_cash,
        ..base_dcf_req
    };
    let req_i = DcfRequest {
        cash: &branch_inv_cash,
        ..base_dcf_req
    };
    let rec_price_vs_base = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included { annual: mk_money(0) }),
            candidate_dcf: &req_p,
            baseline_dcf: &req_b,
            candidate_liabilities: &empty_liab,
            baseline_liabilities: &empty_liab,
            terminal_bounds_override: None,
            shared_capacity_units: None,
            candidate_successors: None,
            baseline_successors: None,
        },
        &bases,
        &units,
        &rounding,
        20_000,
    )
    .unwrap();
    let rec_inv_vs_base = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included { annual: mk_money(0) }),
            candidate_dcf: &req_i,
            baseline_dcf: &req_b,
            candidate_liabilities: &empty_liab,
            baseline_liabilities: &empty_liab,
            terminal_bounds_override: None,
            shared_capacity_units: None,
            candidate_successors: None,
            baseline_successors: None,
        },
        &bases,
        &units,
        &rounding,
        20_000,
    )
    .unwrap();
    let ok14 = rec_price_vs_base.dated_diff_cents != 0
        && rec_inv_vs_base.dated_diff_cents != 0
        && rec_price_vs_base.verdict
            == RobustVerdict::Indeterminate {
                reason: IndeterminateReason::UnknownTail,
                min_total_diff_cents: None,
                max_total_diff_cents: None,
            }
        && rec_inv_vs_base.verdict
            == RobustVerdict::Indeterminate {
                reason: IndeterminateReason::UnknownTail,
                min_total_diff_cents: None,
                max_total_diff_cents: None,
            };
    log.record(StepEntry {
        branch: "end_to_end_sealed_branches_reconciled",
        expected: "nonzero_dated_diffs unknown_tails_preserved",
        actual: &format!(
            "price_diff={} inv_diff={}",
            rec_price_vs_base.dated_diff_cents, rec_inv_vs_base.dated_diff_cents
        ),
        input_bytes: &rec_price_vs_base.p8_bytes,
        receipt_bytes: Some(&rec_inv_vs_base.p8_bytes),
        status: "reconciled",
        exit: 0,
        wall_ms: now_us().saturating_sub(s14) / 1_000,
        ok: ok14,
    });

    // Normalized deterministic output (excludes volatile timings, RSS, per-run random sealer keys/sigs)
    // so both repeat runs AND cross-host runs (Linux x86_64 vs Darwin aarch64) match byte-for-byte!
    let norm = obj([
        ("base_score_cents", Value::Int(i128::from(r_base.transcript.visible_score_cents))),
        ("inv_diff_cents", Value::Int(rec_inv_vs_base.dated_diff_cents)),
        ("inv_reconcile_digest", rec_inv_vs_base.digest.to_value()),
        ("inv_score_cents", Value::Int(i128::from(r_inv.transcript.visible_score_cents))),
        ("liab_reconcile_digest", liab_rec.digest.to_value()),
        ("pair_id", Value::str(PAIR_ID)),
        ("price_diff_cents", Value::Int(rec_price_vs_base.dated_diff_cents)),
        ("price_reconcile_digest", rec_price_vs_base.digest.to_value()),
        ("price_score_cents", Value::Int(i128::from(r_price.transcript.visible_score_cents))),
        ("replay_score_cents", Value::Int(i128::from(r_replay.transcript.visible_score_cents))),
        ("shared_reconcile_digest", shared_rec.digest.to_value()),
        ("unk_reconcile_digest", unk_rec.digest.to_value()),
    ]);
    let norm_bytes = canonical::encode(&norm).unwrap();
    for c in &log.canaries {
        if !scan_bytes_for_canary_digests(&norm_bytes, c).is_empty() {
            log.failures += 1;
        }
    }
    fs::write(&norm_out, &norm_bytes).unwrap();

    if log.failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
