//! Integration tests for FS-3 company tier and capital feedback (`ff-wp-16-tcb.1`..`.8`, `.15`).

use fforest_core::{ids::Digest32, refusal, sha256::sha256, units::Ratio};
use fforest_market::value::company::{
    BalanceAuthorityCert, BuyerCreditState, BuyerReceiptEvent, CapitalAlternative,
    ChoiceAlignment, ChoiceCandidate, CompanyCloseSnapshot, DebtTranche,
    EntityCashBalance, LenderCovenantTest, MonthlyCloseInput, ObligationOccurrence,
    OpeningCashBinding, ReitPeriodInput, ReportPurpose, StabilityBand,
    classify_resample_stability, compare_capital_alternatives, deduct_obligations_once,
    evaluate_joint_shock_headroom, evaluate_lender_calendar, evaluate_reit_period,
    exact_static_cvar, project_spendable_opening_cash, reconcile_buyer_receipt,
    reconcile_choice_identity, reconcile_monthly_close, refusal_matches_semantic,
};

#[test]
fn opening_cash_blocks_stale_superseded_and_non_balance_certs_while_allowing_historical_replay() {
    let head = Digest32::derive("FS3-HEAD", b"h1");
    let graph = Digest32::derive("FS3-GRAPH", b"g1");
    let mut cert = BalanceAuthorityCert {
        report_digest: sha256(b"rep-1"),
        pin_id: "PIN-A".to_owned(),
        book_id: "BOOK-MAIN".to_owned(),
        book_head: head,
        as_of_ymd: 20260131,
        rules_edition: "fa-v1".to_owned(),
        period_id: "2026-01".to_owned(),
        account_population_digest: Digest32::derive("FS3-POP", b"p1"),
        currency_version: "USD-v1".to_owned(),
        entity_graph_digest: graph,
        consolidation_policy: "strict".to_owned(),
        purpose: ReportPurpose::BalanceSheetCertified,
        superseded_by: Some(Digest32::derive("FS3-HEAD", b"h2")),
        not_booked_sensitivity: false,
    };
    let balances = vec![EntityCashBalance {
        entity_id: "CO-A".to_owned(),
        confirmed_cents: 1_000,
        restricted_cents: 200,
        eliminated_cents: 0,
        unresolved_cents: 50,
        transfer_permitted_to_primary: true,
    }];
    let mut binding = OpeningCashBinding {
        primary_entity_id: "CO-A".to_owned(),
        expected_book_head: head,
        expected_as_of_ymd: 20260131,
        expected_period_id: "2026-01".to_owned(),
        expected_currency_version: "USD-v1".to_owned(),
        expected_entity_graph_digest: graph,
        historical_replay: false,
    };

    // Superseded cert refuses 214 for current planning, succeeds for historical replay.
    assert_eq!(
        project_spendable_opening_cash(Some(&cert), &balances, &binding)
            .unwrap_err()
            .code(),
        refusal::REF_214
    );
    binding.historical_replay = true;
    let hist = project_spendable_opening_cash(Some(&cert), &balances, &binding).unwrap();
    assert_eq!(hist.spendable_opening_cents, 800);
    assert_eq!(hist.unresolved_cents, 50);

    // EntryRefOnly and CommittedOnly never certify a balance (501/.ref501).
    cert.superseded_by = None;
    binding.historical_replay = false;
    for bad_purpose in [
        ReportPurpose::PostingPlanCertOnly,
        ReportPurpose::EntryRefOnly,
        ReportPurpose::CommittedOnly,
    ] {
        cert.purpose = bad_purpose;
        let err = project_spendable_opening_cash(Some(&cert), &balances, &binding).unwrap_err();
        assert!(refusal_matches_semantic(&err, 501));
    }
}

#[test]
fn obligations_retains_unknown_exposure_and_close_refuses_unapproved_workpaper() {
    let sched = deduct_obligations_once(
        800,
        &[ObligationOccurrence {
            occurrence_id: "OCC-UNK".to_owned(),
            due_ymd: 20260210,
            total_contract_cents: 50,
            settled_in_opening_cents: 0,
            open_invoice_cents: 50,
            pending_attempt_cents: 0,
            reserved_exposure_cents: 50,
            unresolved_unknown_cents: 75,
            committed_operating: true,
        }],
    )
    .unwrap();
    assert_eq!(sched.retained_unknown_exposure_cents, 75);
    assert_eq!(sched.available_for_new_work_cents, 725);

    let err = reconcile_monthly_close(&MonthlyCloseInput {
        period_id: "2026-01".to_owned(),
        basis_id: "GAAP".to_owned(),
        kpi_window_id: "Q1".to_owned(),
        workpaper_approved: false,
        harvest_cash_cents: 1_000,
        inventory_change_cents: -1_000,
        ebitda_cents: 50_000_000,
        working_capital_delta_cents: 0,
        interest_and_tax_cents: 0,
        maintenance_capex_cents: 0,
        growth_capex_cents: 0,
        reserve_holdback_cents: 0,
        distribution_paid_cents: 0,
        recurring_operating_cost_cents: 0,
        one_off_cost_cents: 0,
    })
    .unwrap_err();
    assert_eq!(err.code(), refusal::REF_218);
}

#[test]
fn lender_calendar_fails_unavailable_ratios_and_alternatives_enforce_185_191_198() {
    let tranche = DebtTranche {
        tranche_id: "REV-1".to_owned(),
        principal_cents: 1_000,
        maturity_ymd: 20291231,
        undrawn_limit_cents: 500,
        draw_authorized: false,
    };
    let rep = evaluate_lender_calendar(
        500,
        &[tranche],
        &[],
        &[LenderCovenantTest {
            test_id: "COV-UNAVAIL".to_owned(),
            tranche_id: "REV-1".to_owned(),
            ymd: 20260630,
            min_cash_cents: 100,
            max_debt_to_ebitda: Some(Ratio::new(4, 1).unwrap()),
            min_interest_coverage: None,
            period_ebitda_cents: None, // unavailable ratio cannot pass!
            period_interest_cents: None,
        }],
    )
    .unwrap();
    assert!(!rep.evaluations[0].passed);
    assert_eq!(rep.first_breach_test_id.as_deref(), Some("COV-UNAVAIL"));

    // Double-used stand refuses 185.
    let dup = compare_capital_alternatives(
        100,
        20260630,
        &["S1"],
        &[CapitalAlternative {
            alt_id: "BAD-DUP".to_owned(),
            stand_prescriptions: vec![
                ("S1".to_owned(), "RX-1".to_owned()),
                ("S1".to_owned(), "RX-2".to_owned()),
            ],
            cash_flows: vec![],
            utility_units: 10,
            financing_liability_or_dilution_cents: 0,
            is_financing_only: false,
            qoe_class1_blocked: false,
            encumbered_rights: false,
        }],
    )
    .unwrap_err();
    assert!(refusal_matches_semantic(&dup, 185));

    // Class-1 QoE block refuses 198/.ref198; unpriced financing proceeds refuses 191/.ref191.
    let qoe = compare_capital_alternatives(
        100,
        20260630,
        &["S1"],
        &[CapitalAlternative {
            alt_id: "BAD-QOE".to_owned(),
            stand_prescriptions: vec![("S1".to_owned(), "RX-1".to_owned())],
            cash_flows: vec![],
            utility_units: 10,
            financing_liability_or_dilution_cents: 0,
            is_financing_only: false,
            qoe_class1_blocked: true,
            encumbered_rights: false,
        }],
    )
    .unwrap_err();
    assert!(refusal_matches_semantic(&qoe, 198));

    let free_fin = compare_capital_alternatives(
        100,
        20260630,
        &["S1"],
        &[CapitalAlternative {
            alt_id: "BAD-FIN".to_owned(),
            stand_prescriptions: vec![("S1".to_owned(), "RX-1".to_owned())],
            cash_flows: vec![(20260630, 500)],
            utility_units: 10,
            financing_liability_or_dilution_cents: 0,
            is_financing_only: true,
            qoe_class1_blocked: false,
            encumbered_rights: false,
        }],
    )
    .unwrap_err();
    assert!(refusal_matches_semantic(&free_fin, 191));
}

#[test]
fn cvar_allows_negative_zeta_choice_identity_handles_reversed_ids_and_buyer_refuses_cross_offset() {
    // All negative losses -> CVaR must be negative (allowing negative zeta).
    let half = Ratio::new(1, 2).unwrap();
    let neg_cvar = exact_static_cvar(
        &[Ratio::new(-5, 1).unwrap(), Ratio::new(-2, 1).unwrap()],
        &[half, half],
        half,
    )
    .unwrap();
    assert_eq!(neg_cvar, Ratio::new(-2, 1).unwrap());

    // Reversed candidate IDs on tie: if B is renamed "A_DOM" and A is renamed "Z_LOSER",
    // BOTH CapitalProgram and DecisionCard agree on "A_DOM" (ordinary agreement case).
    let third = Ratio::new(1, 3).unwrap();
    let two_thirds = Ratio::new(2, 3).unwrap();
    let agree = reconcile_choice_identity(
        &[
            ChoiceCandidate {
                candidate_id: "Z_LOSER".to_owned(),
                world_payoffs: vec![Ratio::ZERO, Ratio::ONE, Ratio::new(3, 1).unwrap()],
            },
            ChoiceCandidate {
                candidate_id: "A_DOM".to_owned(),
                world_payoffs: vec![
                    Ratio::ZERO,
                    Ratio::new(2, 1).unwrap(),
                    Ratio::new(2, 1).unwrap(),
                ],
            },
        ],
        &[third, third, third],
        Ratio::ONE,
        two_thirds,
        Ratio::ONE,
    )
    .unwrap();
    assert_eq!(agree.alignment, ChoiceAlignment::Agree);
    assert!(!agree.single_identity_handoff_withheld);
    assert_eq!(agree.program_winner_id.as_deref(), Some("A_DOM"));
    assert_eq!(agree.decision_card_winner_id.as_deref(), Some("A_DOM"));

    // Snapshot round-trip integrity and tamper refusal (218).
    let snap = CompanyCloseSnapshot {
        period_id: "2026-02".to_owned(),
        cut_digest: sha256(b"cut-2"),
        opening_spendable_cents: 800,
        ending_nav_cents: 10_100,
        adopted_correction_cents: -120,
        prior_card_digest: sha256(b"card-1"),
    };
    let (bytes, digest) = snap.to_snapshot_bytes();
    snap.verify_snapshot_bytes(&bytes, digest).unwrap();
    let mut bad = bytes.clone();
    bad[0] ^= 0xFF;
    assert_eq!(snap.verify_snapshot_bytes(&bad, digest).unwrap_err().code(), refusal::REF_218);

    // Cross-company offset refuses 308; unresolved allocation refuses 218.
    let buyer = BuyerCreditState {
        debtor_id: "PAYER-P".to_owned(),
        company_id: "CO-A".to_owned(),
        shared_limit_cents: 1_000_000,
        opening_open_invoices_cents: 600_000,
        other_business_exposure_cents: 100_000,
        unresolved_allocation: false,
    };
    let cross = reconcile_buyer_receipt(
        &buyer,
        &BuyerReceiptEvent {
            occurrence_id: "REC-X".to_owned(),
            payer_debtor_id: "PAYER-P".to_owned(),
            beneficiary_company_id: "CO-B".to_owned(),
            amount_cents: 480_000,
            already_in_next_opening: false,
        },
    )
    .unwrap_err();
    assert_eq!(cross.code(), refusal::REF_308);

    let mut unres_buyer = buyer;
    unres_buyer.unresolved_allocation = true;
    let unres = reconcile_buyer_receipt(
        &unres_buyer,
        &BuyerReceiptEvent {
            occurrence_id: "REC-U".to_owned(),
            payer_debtor_id: "PAYER-P".to_owned(),
            beneficiary_company_id: "CO-A".to_owned(),
            amount_cents: 100_000,
            already_in_next_opening: false,
        },
    )
    .unwrap_err();
    assert_eq!(unres.code(), refusal::REF_218);

    // Exercise helper imports cleanly.
    let _ = evaluate_joint_shock_headroom(10, 6, 6);
    assert_eq!(classify_resample_stability(800, 1000).unwrap(), StabilityBand::Stable);
    let _ = evaluate_reit_period(&ReitPeriodInput {
        starting_nav_cents: 10_000,
        operating_cash_cents: 1_000,
        distribution_paid_cents: 900,
        fair_equity_issue_cents: 0,
        share_split_factor: 1,
        debt_proceeds_cents: 0,
        debt_liability_added_cents: 0,
    })
    .unwrap();
}
