//! Repeatable E2E runner for FS-3 company tier & capital feedback
//! (`ff-wp-16-tcb.1`..`.8`, `.15`, driven by `e2e/fs3_company.sh`).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fforest_core::{
    canonical::{self, Value},
    ids::Digest32,
    refusal,
    sha256::sha256,
    units::Ratio,
};
use fforest_market::value::company::{
    BalanceAuthorityCert, BuyerCreditState, BuyerReceiptEvent, CapitalAlternative,
    ChoiceAlignment, ChoiceCandidate, CompanyCloseSnapshot, DatedCashFlow, DebtTranche,
    EntityCashBalance, LenderCovenantTest, MonthlyCloseInput, ObligationOccurrence,
    OpeningCashBinding, ReitPeriodInput, ReportPurpose, StabilityBand,
    classify_resample_stability, compare_capital_alternatives, deduct_obligations_once,
    evaluate_joint_shock_headroom, evaluate_lender_calendar, evaluate_reit_period,
    project_spendable_opening_cash, reconcile_buyer_receipt, reconcile_choice_identity,
    reconcile_monthly_close, refusal_matches_semantic,
};
use fforest_runtime::wall_clock;

struct CaseRow<'a> {
    bead: &'a str,
    step: &'a str,
    input_bytes: &'a [u8],
    expected: &'a str,
    observed: &'a str,
    verdict: &'a str,
    exit_code: i64,
    elapsed_ms: u64,
}

fn now_us() -> u64 {
    u64::try_from(wall_clock().as_micros().max(0)).unwrap_or(0)
}

fn log_row(path: &Path, ts: &str, row: &CaseRow<'_>) {
    let v = canonical::obj([
        ("bead", Value::str(row.bead)),
        ("elapsed_ms", Value::Int(i128::from(row.elapsed_ms))),
        ("exit_code", Value::Int(i128::from(row.exit_code))),
        ("expected", Value::str(row.expected)),
        ("input_sha256", Value::str(sha256(row.input_bytes).to_hex())),
        ("observed", Value::str(row.observed)),
        ("step", Value::str(row.step)),
        ("ts", Value::str(ts)),
        ("verdict", Value::str(row.verdict)),
    ]);
    let mut line = canonical::encode(&v).expect("canonical P-8 encode");
    line.push(b'\n');
    let mut f = OpenOptions::new().create(true).append(true).open(path).unwrap();
    f.write_all(&line).unwrap();
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!(
            "usage: fs3_company_runner <work_dir> <ndjson_log> <ts> [--case all|opening_cash|obligations|operating_costs|debt_service|alternatives|joint_recourse|choice_identity|full_close|shared_buyer_limit] [--planted-defect <name>]"
        );
        return ExitCode::from(2);
    }
    let work_dir = PathBuf::from(&args[1]);
    let ndjson_log = PathBuf::from(&args[2]);
    let ts = &args[3];
    let mut selected_case = "all".to_owned();
    let mut planted: Option<String> = None;

    let mut i = 4;
    while i < args.len() {
        match args[i].as_str() {
            "--case" if i + 1 < args.len() => {
                selected_case = args[i + 1].clone();
                i += 2;
            }
            "--planted-defect" if i + 1 < args.len() => {
                planted = Some(args[i + 1].clone());
                i += 2;
            }
            _ => i += 1,
        }
    }

    if let Some(p) = ndjson_log.parent() {
        let _ = fs::create_dir_all(p);
    }
    let _ = fs::create_dir_all(&work_dir);

    let t0 = now_us();
    let mut failures = 0u32;
    let mut canonical_summary: Vec<u8> = Vec::new();
    let run_case = |name: &str| selected_case == "all" || selected_case == name;

    // 1. opening_cash (ff-wp-16-tcb.1)
    if run_case("opening_cash") {
        let head = Digest32::derive("FS3-E2E-HEAD", b"head-2026-01");
        let graph = Digest32::derive("FS3-E2E-GRAPH", b"graph-v1");
        let cert = BalanceAuthorityCert {
            report_digest: sha256(b"fa-certified-2026-01"),
            pin_id: "PIN-01".to_owned(),
            book_id: "BOOK-FS3".to_owned(),
            book_head: head,
            as_of_ymd: 20260131,
            rules_edition: "fa-v1".to_owned(),
            period_id: "2026-01".to_owned(),
            account_population_digest: Digest32::derive("FS3-POP", b"pop-1"),
            currency_version: "USD-v1".to_owned(),
            entity_graph_digest: graph,
            consolidation_policy: "strict-transfer".to_owned(),
            purpose: if planted.as_deref() == Some("wrong-purpose-cert") {
                ReportPurpose::PostingPlanCertOnly
            } else {
                ReportPurpose::BalanceSheetCertified
            },
            superseded_by: None,
            not_booked_sensitivity: false,
        };
        let binding = OpeningCashBinding {
            primary_entity_id: "ENT-MAIN".to_owned(),
            expected_book_head: head,
            expected_as_of_ymd: 20260131,
            expected_period_id: "2026-01".to_owned(),
            expected_currency_version: "USD-v1".to_owned(),
            expected_entity_graph_digest: graph,
            historical_replay: false,
        };
        let balances = vec![
            EntityCashBalance {
                entity_id: "ENT-MAIN".to_owned(),
                confirmed_cents: 1_000,
                restricted_cents: 200,
                eliminated_cents: 0,
                unresolved_cents: 0,
                transfer_permitted_to_primary: true,
            },
            EntityCashBalance {
                entity_id: "ENT-SUB".to_owned(),
                confirmed_cents: 400,
                restricted_cents: 0,
                eliminated_cents: 0,
                unresolved_cents: 0,
                transfer_permitted_to_primary: false,
            },
        ];
        let res = project_spendable_opening_cash(Some(&cert), &balances, &binding);
        let ok = res
            .as_ref()
            .is_ok_and(|p| p.spendable_opening_cents == 800 && p.non_transferable_subsidiary_cents == 400);
        if !ok {
            failures += 1;
        } else if let Ok(ref p) = res {
            canonical_summary.extend_from_slice(p.binding_digest.to_hex().as_bytes());
        }
        let obs = match &res {
            Ok(p) => format!("spendable={},non_xfer={}", p.spendable_opening_cents, p.non_transferable_subsidiary_cents),
            Err(e) if refusal_matches_semantic(e, 501) => "refuse:501".to_owned(),
            Err(e) => format!("err:{}", e.code().0),
        };
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.1",
                step: "opening_cash",
                input_bytes: b"confirmed=1000,restricted=200,sub=400(no_xfer)",
                expected: "spendable=800,non_xfer=400",
                observed: &obs,
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 2. obligations (ff-wp-16-tcb.2)
    if run_case("obligations") {
        let sched = deduct_obligations_once(
            800,
            &[
                ObligationOccurrence {
                    occurrence_id: "JOB-1".to_owned(),
                    due_ymd: 20260215,
                    total_contract_cents: 100,
                    settled_in_opening_cents: 40,
                    open_invoice_cents: 60,
                    pending_attempt_cents: 60,
                    reserved_exposure_cents: 60,
                    unresolved_unknown_cents: 0,
                    committed_operating: true,
                },
                ObligationOccurrence {
                    occurrence_id: "JOB-1".to_owned(),
                    due_ymd: 20260215,
                    total_contract_cents: 100,
                    settled_in_opening_cents: 40,
                    open_invoice_cents: 60,
                    pending_attempt_cents: 60,
                    reserved_exposure_cents: 60,
                    unresolved_unknown_cents: 0,
                    committed_operating: true,
                },
                ObligationOccurrence {
                    occurrence_id: "JOB-2".to_owned(),
                    due_ymd: 20260220,
                    total_contract_cents: 60,
                    settled_in_opening_cents: 0,
                    open_invoice_cents: 60,
                    pending_attempt_cents: 0,
                    reserved_exposure_cents: 60,
                    unresolved_unknown_cents: 0,
                    committed_operating: true,
                },
            ],
        )
        .unwrap();
        let ok = sched.total_deducted_once_cents == 120 && sched.available_for_new_work_cents == 680;
        if !ok {
            failures += 1;
        }
        canonical_summary.extend_from_slice(format!("ob={}:{}", sched.total_deducted_once_cents, sched.available_for_new_work_cents).as_bytes());
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.2",
                step: "obligations",
                input_bytes: b"opening=800,job1=100(paid40),job2=60",
                expected: "deducted=120,avail=680",
                observed: &format!("deducted={},avail={}", sched.total_deducted_once_cents, sched.available_for_new_work_cents),
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 3. operating_costs (ff-wp-16-tcb.3)
    if run_case("operating_costs") {
        let rep = reconcile_monthly_close(&MonthlyCloseInput {
            period_id: "2026-01".to_owned(),
            basis_id: "GAAP-TIMBER-V1".to_owned(),
            kpi_window_id: "2026-Q1".to_owned(),
            workpaper_approved: true,
            harvest_cash_cents: 1_000,
            inventory_change_cents: -1_000,
            ebitda_cents: 50_000_000,
            working_capital_delta_cents: -2_000_000,
            interest_and_tax_cents: 4_000_000,
            maintenance_capex_cents: 6_000_000,
            growth_capex_cents: 4_000_000,
            reserve_holdback_cents: 4_000_000,
            distribution_paid_cents: 25_000_000,
            recurring_operating_cost_cents: 12_000_000,
            one_off_cost_cents: 1_500_000,
        })
        .unwrap();
        let ok = rep.harvest_value_residual_cents == 0
            && rep.operating_cash_cents == 44_000_000
            && rep.free_cash_cents == 34_000_000
            && rep.distributable_cash_cents == 30_000_000;
        if !ok {
            failures += 1;
        }
        canonical_summary.extend_from_slice(rep.digest.to_hex().as_bytes());
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.3",
                step: "operating_costs",
                input_bytes: b"ebitda=500k,harvest=+10/-10",
                expected: "resid=0,op=440k,fcf=340k,dist=300k",
                observed: &format!(
                    "resid={},op={},fcf={},dist={}",
                    rep.harvest_value_residual_cents,
                    rep.operating_cash_cents,
                    rep.free_cash_cents,
                    rep.distributable_cash_cents
                ),
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 4. debt_service (ff-wp-16-tcb.4)
    if run_case("debt_service") {
        let tranches = vec![DebtTranche {
            tranche_id: "TERM-1".to_owned(),
            principal_cents: 1_000,
            maturity_ymd: 20300101,
            undrawn_limit_cents: 0,
            draw_authorized: false,
        }];
        let test = LenderCovenantTest {
            test_id: "COV-DATE".to_owned(),
            tranche_id: if planted.as_deref() == Some("missing-tranche-191") {
                "MISSING-TRANCHE".to_owned()
            } else {
                "TERM-1".to_owned()
            },
            ymd: 20260310,
            min_cash_cents: 30,
            max_debt_to_ebitda: None,
            min_interest_coverage: None,
            period_ebitda_cents: None,
            period_interest_cents: None,
        };
        let res = evaluate_lender_calendar(
            100,
            &tranches,
            &[
                DatedCashFlow { ymd: 20260310, delta_cents: -80, label: "due".to_owned() },
                DatedCashFlow { ymd: 20260311, delta_cents: 50, label: "late_rcpt".to_owned() },
            ],
            &[test],
        );
        let ok = res.as_ref().is_ok_and(|r| {
            r.ending_cash_cents == 70
                && !r.evaluations[0].passed
                && r.evaluations[0].cash_headroom_cents == -10
        });
        if !ok {
            failures += 1;
        }
        let obs = match &res {
            Ok(r) => format!(
                "ending={},headroom={},passed={}",
                r.ending_cash_cents, r.evaluations[0].cash_headroom_cents, r.evaluations[0].passed
            ),
            Err(e) if refusal_matches_semantic(e, 191) => "refuse:191".to_owned(),
            Err(e) => format!("err:{}", e.code().0),
        };
        canonical_summary.extend_from_slice(obs.as_bytes());
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.4",
                step: "debt_service",
                input_bytes: b"open=100,due=80,floor=30,late_rcpt=50",
                expected: "ending=70,headroom=-10,passed=false",
                observed: &obs,
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 5. alternatives (ff-wp-16-tcb.5)
    if run_case("alternatives") {
        let cmp = compare_capital_alternatives(
            500_000_000,
            20260630,
            &["S1"],
            &[
                CapitalAlternative {
                    alt_id: "TIMELY-SALE".to_owned(),
                    stand_prescriptions: vec![("S1".to_owned(), "RX-1".to_owned())],
                    cash_flows: vec![(20260630, -800_000_000), (20260630, 400_000_000)],
                    utility_units: 8,
                    financing_liability_or_dilution_cents: 0,
                    is_financing_only: false,
                    qoe_class1_blocked: false,
                    encumbered_rights: false,
                },
                CapitalAlternative {
                    alt_id: "LATE-SALE".to_owned(),
                    stand_prescriptions: vec![("S1".to_owned(), "RX-2".to_owned())],
                    cash_flows: vec![(20260630, -800_000_000), (20260701, 400_000_000)],
                    utility_units: 8,
                    financing_liability_or_dilution_cents: 0,
                    is_financing_only: false,
                    qoe_class1_blocked: false,
                    encumbered_rights: false,
                },
            ],
        )
        .unwrap();
        let ok = cmp.winning_alt_id.as_deref() == Some("TIMELY-SALE")
            && cmp.winning_utility_units == Some(8)
            && !cmp.evaluated[1].feasible;
        if !ok {
            failures += 1;
        }
        canonical_summary.extend_from_slice(b"alt=TIMELY-SALE:8");
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.5",
                step: "alternatives",
                input_bytes: b"budget=5m,acq=8m(U10),sale=4m(U-2)",
                expected: "winner=TIMELY-SALE,U=8,late=infeasible",
                observed: &format!(
                    "winner={:?},U={:?},late_feasible={}",
                    cmp.winning_alt_id, cmp.winning_utility_units, cmp.evaluated[1].feasible
                ),
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 6. joint_recourse (ff-wp-16-tcb.6)
    if run_case("joint_recourse") {
        let j = evaluate_joint_shock_headroom(10, 6, 6);
        let s799 = classify_resample_stability(799, 1000).unwrap();
        let s800 = classify_resample_stability(800, 1000).unwrap();
        let ok = j.rate_only_passes
            && j.operating_only_passes
            && !j.joint_passes
            && j.joint_headroom_cents == -2
            && s799 == StabilityBand::Fragile
            && s800 == StabilityBand::Stable;
        if !ok {
            failures += 1;
        }
        canonical_summary.extend_from_slice(b"joint=-2,799=fragile,800=stable");
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.6",
                step: "joint_recourse",
                input_bytes: b"slack=10,rate=6,op=6,resamples=1000",
                expected: "joint=-2(breach),799=fragile,800=stable",
                observed: &format!(
                    "joint={},rate_ok={},op_ok={},799={:?},800={:?}",
                    j.joint_headroom_cents, j.rate_only_passes, j.operating_only_passes, s799, s800
                ),
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 7. choice_identity (ff-wp-16-tcb.7)
    if run_case("choice_identity") {
        let third = Ratio::new(1, 3).unwrap();
        let two_thirds = Ratio::new(2, 3).unwrap();
        let mut proj = reconcile_choice_identity(
            &[
                ChoiceCandidate {
                    candidate_id: "A".to_owned(),
                    world_payoffs: vec![Ratio::ZERO, Ratio::ONE, Ratio::new(3, 1).unwrap()],
                },
                ChoiceCandidate {
                    candidate_id: "B".to_owned(),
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
        if planted.as_deref() == Some("swap-stability-label") {
            proj.decision_card_winner_id = proj.program_winner_id.clone();
        }
        let ok = proj.program_winner_id.as_deref() == Some("A")
            && proj.decision_card_winner_id.as_deref() == Some("B")
            && proj.alignment == ChoiceAlignment::DivergentOnTie
            && proj.single_identity_handoff_withheld;
        if !ok {
            failures += 1;
        }
        canonical_summary.extend_from_slice(b"choice=prog:A,card:B,withheld");
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.7",
                step: "choice_identity",
                input_bytes: b"A=(0,1,3),B=(0,2,2),alpha=2/3",
                expected: "prog=A,card=B,divergent_withheld",
                observed: &format!(
                    "prog={:?},card={:?},withheld={}",
                    proj.program_winner_id,
                    proj.decision_card_winner_id,
                    proj.single_identity_handoff_withheld
                ),
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 8. full_close (ff-wp-16-tcb.8): REIT NAV + restart snapshot invariance
    if run_case("full_close") {
        let paid9 = evaluate_reit_period(&ReitPeriodInput {
            starting_nav_cents: 10_000,
            operating_cash_cents: 1_000,
            distribution_paid_cents: 900,
            fair_equity_issue_cents: 2_000,
            share_split_factor: 2,
            debt_proceeds_cents: 3_000,
            debt_liability_added_cents: 3_000,
        })
        .unwrap();
        let paid0 = evaluate_reit_period(&ReitPeriodInput {
            starting_nav_cents: 10_000,
            operating_cash_cents: 1_000,
            distribution_paid_cents: 0,
            fair_equity_issue_cents: 0,
            share_split_factor: 1,
            debt_proceeds_cents: 0,
            debt_liability_added_cents: 0,
        })
        .unwrap();
        let snap = CompanyCloseSnapshot {
            period_id: "2026-02".to_owned(),
            cut_digest: sha256(b"cut-post-correction"),
            opening_spendable_cents: 800,
            ending_nav_cents: paid9.ending_nav_cents,
            adopted_correction_cents: -50,
            prior_card_digest: sha256(b"prior-card-preserved"),
        };
        let (bytes, digest) = snap.to_snapshot_bytes();
        let snap_path = work_dir.join("fs3_close.p8.json");
        fs::write(&snap_path, &bytes).unwrap();
        let reloaded = fs::read(&snap_path).unwrap();
        let snap_ok = snap.verify_snapshot_bytes(&reloaded, digest).is_ok();
        let ok = paid9.ending_nav_cents == 10_100
            && paid9.initial_cohort_total_value_cents == 11_000
            && paid0.initial_cohort_total_value_cents == 11_000
            && paid9.wealth_created_by_financing_cents == 0
            && snap_ok;
        if !ok {
            failures += 1;
        }
        canonical_summary.extend_from_slice(digest.to_hex().as_bytes());
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.8",
                step: "full_close",
                input_bytes: &reloaded,
                expected: "nav=10100,total=11000,paid0=11000,snap_ok",
                observed: &format!(
                    "nav={},total={},paid0={},snap_ok={}",
                    paid9.ending_nav_cents,
                    paid9.initial_cohort_total_value_cents,
                    paid0.initial_cohort_total_value_cents,
                    snap_ok
                ),
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 9. shared_buyer_limit (ff-wp-16-tcb.15)
    if run_case("shared_buyer_limit") {
        let buyer = BuyerCreditState {
            debtor_id: "PAYER-P".to_owned(),
            company_id: "CO-1".to_owned(),
            shared_limit_cents: 1_000_000,
            opening_open_invoices_cents: 600_000,
            other_business_exposure_cents: 200_000,
            unresolved_allocation: false,
        };
        let beneficiary = if planted.as_deref() == Some("cross-company-offset") {
            "CO-OTHER"
        } else {
            "CO-1"
        };
        let r1 = reconcile_buyer_receipt(
            &buyer,
            &BuyerReceiptEvent {
                occurrence_id: "REC-480K".to_owned(),
                payer_debtor_id: "PAYER-P".to_owned(),
                beneficiary_company_id: beneficiary.to_owned(),
                amount_cents: 480_000,
                already_in_next_opening: false,
            },
        );
        let r2 = reconcile_buyer_receipt(
            &buyer,
            &BuyerReceiptEvent {
                occurrence_id: "REC-480K".to_owned(),
                payer_debtor_id: "PAYER-P".to_owned(),
                beneficiary_company_id: beneficiary.to_owned(),
                amount_cents: 480_000,
                already_in_next_opening: true,
            },
        );
        let ok = r1.as_ref().is_ok_and(|x| {
            x.credit_headroom_freed_cents == 480_000
                && x.incremental_cash_added_cents == 480_000
                && x.remaining_credit_headroom_cents == 680_000
        }) && r2.as_ref().is_ok_and(|x| x.incremental_cash_added_cents == 0);
        if !ok {
            failures += 1;
        }
        let obs = match (&r1, &r2) {
            (Ok(a), Ok(b)) => format!(
                "freed={},cash1={},cash2={}",
                a.credit_headroom_freed_cents,
                a.incremental_cash_added_cents,
                b.incremental_cash_added_cents
            ),
            (Err(e), _) if e.code() == refusal::REF_308 => "refuse:308".to_owned(),
            _ => "fail".to_owned(),
        };
        canonical_summary.extend_from_slice(obs.as_bytes());
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.15",
                step: "shared_buyer_limit",
                input_bytes: b"payer=P,receipt=480000c",
                expected: "freed=480000,cash1=480000,cash2=0",
                observed: &obs,
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    if failures > 0 {
        eprintln!("FAIL: fs3_company ({failures} case failure(s))");
        return ExitCode::from(8);
    }
    println!("CANONICAL_DIGEST={}", sha256(&canonical_summary).to_hex());
    ExitCode::SUCCESS
}
