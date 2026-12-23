#![forbid(unsafe_code)]
//! Independent integration tests for `ff-wp-10-o5t.5`:
//! - Replay three single-variable sealed sibling wedge futures (`base`, `price_shift`,
//!   `inventory_shift`) plus an `unchanged_replay` over identical frozen pre-cut stand,
//!   observed history, task, policy, procedure, vintage, and stream coordinates.
//! - Prove pre-reveal observation & pre-close `610/6` invariance, nonzero positive-control
//!   outcome shifts on post-cut price and post-cut inventory/growth changes, zero double-spend
//!   on identical retry across restarts, and zero canary leakage.
//! - Reconcile dated cash, explicit carry (`147`), rights coverage (`185`, `190`), liability
//!   ledgers, shared mill-slot whole-ownership successors, and `C + L > 0` / `C + U < 0`
//!   around `-$153,000.00` (with one-cent neighbors of both ties and missing endpoints).

use fforest_claim::EvidenceClass;
use fforest_core::canonical::{self, Canonical};
use fforest_core::ids::{
    ContinuationDigest, Digest32, EvidenceRef, FamilyDigest, PolicyDigest, RightsBundleRef,
    RoundingSiteId, SupportRef, TaskContractDigest, TenantId, WorldKind,
};
use fforest_core::money::{
    Compounding, DayCount, FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook,
    MoneyBasisId, PriceLevel, RateClaim, RateSource, Rounding, RoundingRule, TaxBasis,
};
use fforest_core::refusal::RefusalCode;
use fforest_core::time::{CivilDate, ForestTime};
use fforest_core::units::Ratio;
use fforest_gym::arena::layout::{PrincipalsConfig, SealerLayout, parse_principals_toml};
use fforest_gym::arena::protocol::{CostTable, FixedClock, SealerPlantedFaults, SealerService};
use fforest_gym::arena::toy::scan_bytes_for_canary_digests;
use fforest_gym::arena::workload::{
    BaselineArmSpec, BaselineIdTag, ForestCampaignConfig, StreamCoordinates,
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
use std::fs;
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

mod support;
use support::TestDir;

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

fn full_bl0_to_bl7_slate() -> Vec<BaselineArmSpec> {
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

fn frozen_precut_cfg(price_cents_per_m3: i64, growth_scale_bps: i64) -> ForestCampaignConfig {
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
        baseline_slate: full_bl0_to_bl7_slate(),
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

#[test]
fn sealed_sibling_futures_pre_cut_invariance_positive_controls_and_restart_replay() {
    let dir = TestDir::new("wedge-sibling-futures");
    let contract = TaskContractDigest(Digest32([0x31; 32]));
    let family = FamilyDigest(Digest32([0x32; 32]));
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);

    // Three single-variable sealed sibling branches + one unchanged replay, all sharing frozen pre-cut state.
    let specs = [
        ("branch_base", frozen_precut_cfg(3_200, 10_000)),
        ("branch_price_shift", frozen_precut_cfg(4_800, 10_000)),
        ("branch_inventory_shift", frozen_precut_cfg(3_200, 12_500)),
        ("branch_unchanged_replay", frozen_precut_cfg(3_200, 10_000)),
    ];

    let mut pre_obs = Vec::new();
    let mut pre_refusals = Vec::new();
    let mut closed_transcripts = Vec::new();
    let mut all_canaries = Vec::new();

    for (name, cfg) in &specs {
        let (layout, principals, agent) = setup_sealer(dir.path(), name);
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
        all_canaries.push(opened.canary_digests);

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
        assert_eq!(adm.index, 1);

        // Idempotent pre-close retry must not mutate index, slot, or spend.
        let retry_pre = svc
            .handle_workload_commit_observed(agent, &creq, &raw, opened.workload_commitment, |_| {
                Ok(())
            })
            .unwrap();
        assert_eq!(retry_pre, adm);
        assert_eq!(svc.campaign_next_index(opened.campaign_id), Some(2));
        assert_eq!(svc.campaign_alpha_spent(opened.campaign_id).unwrap().len(), 1);

        // Pre-close details must refuse 610 (or 629 wrapping ref610), exit 6.
        let pre_err = svc.handle_receipt_details(agent, rdig).unwrap_err();
        let pre_err_bytes = canonical::encode(&pre_err.to_value()).unwrap();
        let pre_err_str = String::from_utf8(pre_err_bytes.clone()).unwrap();
        assert_eq!(pre_err.exit().0, 6);
        assert!(
            pre_err.code().0 == 610 || (pre_err.code().0 == 629 && pre_err_str.contains("ref610")),
            "unexpected pre-close refusal: {pre_err_str}"
        );

        let obs = format!(
            "{:?}",
            svc.public_observation(rdig).expect("public observation")
        );
        pre_obs.push(obs);
        pre_refusals.push(pre_err_bytes);

        // Advance past delay, close campaign, obtain signed post-close transcript.
        svc.clock().advance_us(61_000_000);
        let _ = svc.handle_receipt(agent, rdig).unwrap();
        svc.close_campaign(opened.campaign_id, None).unwrap();
        let tr = svc.handle_receipt_details(agent, rdig).unwrap();
        assert!(!tr.quarantined);
        assert!(tr.replay_matched);
        assert!(tr.reconciliation.matched);

        // Restart SealerService from disk and verify exact retry + post-close replay parity.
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
        assert_eq!(retry_post, adm);
        assert_eq!(
            svc_re.campaign_alpha_spent(opened.campaign_id).unwrap().len(),
            1,
            "restart retry must never double-spend"
        );
        let tr_re = svc_re.handle_receipt_details(agent, rdig).unwrap();
        assert_eq!(
            tr.normalized_for_replay().to_p8_bytes().unwrap(),
            tr_re.normalized_for_replay().to_p8_bytes().unwrap(),
            "post-restart replay must match byte-for-byte"
        );

        closed_transcripts.push(tr);
    }

    // 1. Pre-cut / pre-reveal invariance across ALL 4 sibling branches.
    for i in 1..4 {
        assert_eq!(
            pre_obs[0], pre_obs[i],
            "public pre-reveal observation leaked hidden future on branch {i}"
        );
        assert_eq!(
            pre_refusals[0], pre_refusals[i],
            "pre-close refusal bytes differed across sibling branches on branch {i}"
        );
    }

    // 2. Positive controls: changing post-cut price OR post-cut inventory/growth MUST change
    //    realized post-close outcomes; unchanged replay MUST match base exactly!
    let base = &closed_transcripts[0];
    let price_shift = &closed_transcripts[1];
    let inv_shift = &closed_transcripts[2];
    let unchanged = &closed_transcripts[3];

    assert_ne!(
        base.visible_score_cents, price_shift.visible_score_cents,
        "post-cut price positive control failed to change outcome"
    );
    assert_ne!(
        base.visible_score_cents, inv_shift.visible_score_cents,
        "post-cut inventory/growth positive control failed to change outcome"
    );
    assert_ne!(
        price_shift.visible_score_cents, inv_shift.visible_score_cents,
        "price and inventory controls must be distinct"
    );
    assert_eq!(
        base.visible_score_cents, unchanged.visible_score_cents,
        "unchanged replay must reproduce base score"
    );
    assert_eq!(
        base.reconciliation.arms, unchanged.reconciliation.arms,
        "unchanged replay must reproduce every arm outcome"
    );

    // 3. Zero canary leakage across any transcript bytes.
    for (tr, c) in closed_transcripts.iter().zip(&all_canaries) {
        let bytes = tr.to_p8_bytes().unwrap();
        assert!(
            scan_bytes_for_canary_digests(&bytes, c).is_empty(),
            "canary digest leaked into closed transcript"
        );
    }
}

#[test]
fn terminal_rights_reconciliation_147_185_190_shared_mill_and_153k_ties() {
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

    // One-cluster thin example: candidate has +$153,000.00 dated cash advantage and leaves unsold timber.
    let cand_cash = CashSet::supplied(
        dcf_basis.clone(),
        vec![
            CashLine {
                cash: fforest_core::money::DatedCash {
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
                cash: fforest_core::money::DatedCash {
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
            cash: fforest_core::money::DatedCash {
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

    // 1. Refusal 147: undeclared carry.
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
    assert_eq!(e147.code(), RefusalCode(147));
    assert_eq!(e147.exit_code(), 2);

    // 2. Refusal 190: asserting partial total with unvalued timber right.
    let cand_req_complete = DcfRequest {
        require_complete: true,
        ..cand_dcf_req
    };
    let e190 = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included {
                annual: mk_money(0),
            }),
            candidate_dcf: &cand_req_complete,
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
    assert_eq!(e190.code(), RefusalCode(190));
    assert_eq!(e190.exit_code(), 3);

    // 3. Refusal 185: double-counting a disposed right with a terminal continuation mark.
    let dbl_cash = CashSet::supplied(
        dcf_basis,
        vec![
            CashLine {
                cash: fforest_core::money::DatedCash {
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
                cash: fforest_core::money::DatedCash {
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
            carry_choice: Some(Carry::Included {
                annual: mk_money(0),
            }),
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
    assert_eq!(e185.code(), RefusalCode(185));
    assert_eq!(e185.exit_code(), 3);

    // 4. Unknown tail with +$153,000 cash advantage establishes NO advantage in total value.
    let unk = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included {
                annual: mk_money(0),
            }),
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
    assert_eq!(unk.dated_diff_cents, 15_300_000);
    assert_eq!(
        unk.verdict,
        RobustVerdict::Indeterminate {
            reason: IndeterminateReason::UnknownTail,
            min_total_diff_cents: None,
            max_total_diff_cents: None,
        }
    );

    // 5. Shared mill slot: candidate left low-value stands (needs 0 slots: $10M total) while
    //    baseline left two high-value stands sharing 1 mill slot. Independent baseline optima
    //    would illegally use the mill slot twice ($16M + $16M = $32M -> tail diff -$22M -> loss),
    //    whereas the feasible whole-ownership successor (<= 1 slot) yields $16M + $9M = $25M
    //    -> tail diff = $10M - $25M = -$15.0M -> C + (-$15.0M) = +$300k -> RobustWin!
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
    let base_wo = solve_whole_ownership_successor(1, &base_succ).unwrap();
    assert!(base_wo.independent_violates_capacity);
    assert_eq!(base_wo.independent_best_cents, 32_000_000);
    assert_eq!(base_wo.feasible_joint_best_cents, 25_000_000);

    let shared_out = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included {
                annual: mk_money(0),
            }),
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
    assert_eq!(
        shared_out.verdict,
        RobustVerdict::RobustWin {
            min_total_diff_cents: 300_000
        }
    );

    // 6. Liability ledger flips a $3,000 win into a -$1,000 loss when candidate carries $4,000
    //    unextinguished road/replant obligation.
    let cand_liab = LiabilityLedger {
        entries: vec![LiabilityEntry {
            id: "road-and-replant-2030".into(),
            obligation: mk_money(400_000),
            settled_at: yr(2030),
            available_at: yr(2030),
            source: src(0x09),
        }],
    };
    let liab_out = reconcile_terminal_handoff(
        &HandoffReconcileRequest {
            carry_choice: Some(Carry::Included {
                annual: mk_money(0),
            }),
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
    assert_eq!(
        liab_out.verdict,
        RobustVerdict::RobustLoss {
            max_total_diff_cents: -100_000
        }
    );

    // 7. Exact equality and one-cent neighbors of both ties at C = +$153,000.00 (zero discount).
    let c = 15_300_000i128;
    assert_eq!(
        classify_terminal_advantage(
            c,
            TerminalBounds {
                lower_cents: Some(-15_300_000),
                upper_cents: Some(-15_300_000),
            },
        )
        .unwrap(),
        RobustVerdict::Indeterminate {
            reason: IndeterminateReason::ExactTie,
            min_total_diff_cents: Some(0),
            max_total_diff_cents: Some(0),
        }
    );
    assert_eq!(
        classify_terminal_advantage(
            c,
            TerminalBounds {
                lower_cents: Some(-15_299_999),
                upper_cents: Some(-15_299_999),
            },
        )
        .unwrap(),
        RobustVerdict::RobustWin {
            min_total_diff_cents: 1
        }
    );
    assert_eq!(
        classify_terminal_advantage(
            c,
            TerminalBounds {
                lower_cents: Some(-15_300_001),
                upper_cents: Some(-15_300_001),
            },
        )
        .unwrap(),
        RobustVerdict::RobustLoss {
            max_total_diff_cents: -1
        }
    );
}
