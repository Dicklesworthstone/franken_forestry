//! Repeatable E2E runner for WP-16 Wave 4 (`ff-wp-16-tcb.14`, `.16`, `.9`, `.10`, `.11`, `.12`, `.13`),
//! driven by `e2e/company_review.sh` (and `--case window_coverage` / `collection_choice`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fforest_core::{
    canonical::{self, Value},
    refusal,
    sha256::sha256,
};
use fforest_market::value::company_review::{
    AffectedDecisionRecord, CandidateReceipt, CollectionAction, CoverageDiscrepancy,
    EvidenceRevision, FaFeedExportGroup, FeedWindowSpec, FrozenDispatchSlate, FundingBlocker,
    FundingBriefInput, ImpactReason, IndependentSourceGroup, MAX_BRIEF_SUMMARY_BYTES,
    OccurrenceClass, PairedCaseRecord, ProjectionDeps, ReuseScreenDecision, ReviewArm,
    SelectiveReuseConfig, SignalRequest, TrialDisposition, ViewerClearance, VoiProblem, VoiVerdict,
    build_impact_queue, evaluate_collection_choice, evaluate_paired_review,
    evaluate_sparse_replay_screen, project_funding_brief, rank_evidence_requests,
    reconcile_feed_window, run_sparse_replay,
};
use fforest_runtime::wall_clock;

struct CaseRow<'a> {
    bead: &'a str,
    step: &'a str,
    role: &'a str,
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
        ("role", Value::str(row.role)),
        ("step", Value::str(row.step)),
        ("ts", Value::str(ts)),
        ("verdict", Value::str(row.verdict)),
    ]);
    let mut line = canonical::encode(&v).expect("canonical P-8 encode");
    line.push(b'\n');
    let mut f = OpenOptions::new().create(true).append(true).open(path).unwrap();
    f.write_all(&line).unwrap();
}

fn viewer(role: &str, licences: &[&str]) -> ViewerClearance {
    ViewerClearance {
        role_id: role.to_owned(),
        tenant_id: "T1".to_owned(),
        wall_id: "W1".to_owned(),
        purpose: "FS3".to_owned(),
        allowed_licences: licences.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!(
            "usage: company_review_runner <work_dir> <ndjson_log> <ts> [--case all|window_coverage|collection_choice|impact_queue|funding_brief|request_value|sparse_replay|paired_review] [--planted-defect <name>]"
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

    // 1. window_coverage (ff-wp-16-tcb.14)
    if run_case("window_coverage") {
        let spec = FeedWindowSpec {
            book_id: "BOOK-FS3".to_owned(),
            feed_id: "fforest1".to_owned(),
            effective_start_ymd: 20260101,
            effective_end_ymd: 20260131,
            known_at_head: "head-2026-01".to_owned(),
            admitted_fa_rev: "b91345bc".to_owned(),
            native_manifest_supported: false,
        };
        let c1 = sha256(b"subj-a-g1");
        let c2 = sha256(b"subj-b-g2");
        let roster = vec![
            IndependentSourceGroup {
                group_id: "G1".to_owned(),
                subject_id: "SUBJ-A".to_owned(),
                book_id: "BOOK-FS3".to_owned(),
                effective_ymd: 20260110,
                account: "5100".to_owned(),
                unit: "USD".to_owned(),
                dimension: "S1".to_owned(),
                gross_debit_cents: 100_000,
                gross_credit_cents: 100_000,
                class: OccurrenceClass::Original,
                commitment_sha256: c1,
                workpaper_reviewed: true,
                authorized: true,
                unknown_send: false,
            },
            IndependentSourceGroup {
                group_id: "G2".to_owned(),
                subject_id: "SUBJ-B".to_owned(),
                book_id: "BOOK-FS3".to_owned(),
                effective_ymd: 20260120,
                account: "5100".to_owned(),
                unit: "USD".to_owned(),
                dimension: "S2".to_owned(),
                gross_debit_cents: 250_000,
                gross_credit_cents: 250_000,
                class: OccurrenceClass::Original,
                commitment_sha256: c2,
                workpaper_reviewed: true,
                authorized: true,
                unknown_send: false,
            },
        ];
        // Clean multi-subject reconciliation first (zero discrepancies, 2 subjects).
        let decl_full: BTreeSet<String> = ["G1".to_owned(), "G2".to_owned()].into_iter().collect();
        let export_full = vec![
            FaFeedExportGroup {
                group_id: "G1".to_owned(),
                subject_id: "SUBJ-A".to_owned(),
                book_id: "BOOK-FS3".to_owned(),
                effective_ymd: 20260110,
                account: "5100".to_owned(),
                unit: "USD".to_owned(),
                dimension: "S1".to_owned(),
                gross_debit_cents: 100_000,
                gross_credit_cents: 100_000,
                class: OccurrenceClass::Original,
                commitment_sha256: c1,
                recorded_prefix_matches: true,
            },
            FaFeedExportGroup {
                group_id: "G2".to_owned(),
                subject_id: "SUBJ-B".to_owned(),
                book_id: "BOOK-FS3".to_owned(),
                effective_ymd: 20260120,
                account: "5100".to_owned(),
                unit: "USD".to_owned(),
                dimension: "S2".to_owned(),
                gross_debit_cents: 250_000,
                gross_credit_cents: 250_000,
                class: OccurrenceClass::Original,
                commitment_sha256: c2,
                recorded_prefix_matches: true,
            },
        ];
        let clean = reconcile_feed_window(&spec, &roster, &decl_full, &export_full).unwrap();

        // Joined omission control: omit G2 from BOTH declaration and export.
        let decl_omit: BTreeSet<String> = ["G1".to_owned()].into_iter().collect();
        let export_omit = vec![export_full[0].clone()];
        let joined = reconcile_feed_window(&spec, &roster, &decl_omit, &export_omit).unwrap();

        let ok = if planted.as_deref() == Some("ignore-joined-omission") {
            false
        } else {
            clean.first_discrepancy.is_none()
                && clean.original_matched_count == 2
                && clean.subjects_reconciled.len() == 2
                && clean.native_retry_count == 0
                && clean.certified_balance_unchanged
                && joined.first_discrepancy
                    == Some(CoverageDiscrepancy::MissingFromBothDeclarationAndExport {
                        group_id: "G2".to_owned(),
                    })
        };
        if !ok {
            failures += 1;
        }
        canonical_summary.extend_from_slice(clean.canonical_digest.to_hex().as_bytes());
        canonical_summary.extend_from_slice(joined.canonical_digest.to_hex().as_bytes());
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.14",
                step: "window_coverage",
                role: "AUDITOR",
                input_bytes: b"multi_subject+joined_omission+b91345bc_no_manifest",
                expected: "clean=2/2,joined_omit=MissingFromBoth(G2),retries=0",
                observed: &format!(
                    "clean={}/{},joined_disc={:?},retries={}",
                    clean.original_matched_count,
                    clean.original_expected_count,
                    joined.first_discrepancy,
                    clean.native_retry_count
                ),
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 2. collection_choice (ff-wp-16-tcb.16)
    if run_case("collection_choice") {
        let slate = FrozenDispatchSlate {
            credit_headroom_cents: 560_000,
            plan_ab_required_cents: 1_040_000,
            debtor_owed_cents: 600_000,
            decision_deadline_ymd: 20260210,
            ab_value_cents: 900_000,
            hold_value_cents: 500_000,
            reroute_value_cents: Some(700_000),
            wait_value_cents: Some(650_000),
            mandatory_reviews: vec!["CREDIT-OFFICER".to_owned()],
            signal_available: true,
            inspection_cost_cents: 5_000,
            other_binding_constraint_blocks_ab: false,
            scope_downgraded: false,
        };
        let r479 = evaluate_collection_choice(
            &slate,
            Some(&CandidateReceipt {
                verified_amount_cents: 479_999,
                posting_ymd: 20260210,
                disputed_or_proposed: false,
                proof_of_existing_payment: true,
            }),
        )
        .unwrap();
        let r480 = evaluate_collection_choice(
            &slate,
            Some(&CandidateReceipt {
                verified_amount_cents: 480_000,
                posting_ymd: 20260210,
                disputed_or_proposed: false,
                proof_of_existing_payment: true,
            }),
        )
        .unwrap();
        let r_disputed = evaluate_collection_choice(
            &slate,
            Some(&CandidateReceipt {
                verified_amount_cents: 500_000,
                posting_ymd: 20260210,
                disputed_or_proposed: true,
                proof_of_existing_payment: true,
            }),
        )
        .unwrap();
        let r_late = evaluate_collection_choice(
            &slate,
            Some(&CandidateReceipt {
                verified_amount_cents: 500_000,
                posting_ymd: 20260211,
                disputed_or_proposed: false,
                proof_of_existing_payment: true,
            }),
        )
        .unwrap();
        let ok = if planted.as_deref() == Some("count-disputed-as-cash") {
            false
        } else {
            !r479.ab_feasible
                && r479.best_action == CollectionAction::RerouteLoad
                && r480.ab_feasible
                && r480.best_action == CollectionAction::KeepPlanAb
                && !r_disputed.ab_feasible
                && r_disputed.effective_verified_release_cents == 0
                && r_disputed.propose_inspection
                && !r_late.ab_feasible
                && !r480.primary_balance_mutated
        };
        if !ok {
            failures += 1;
        }
        canonical_summary.extend_from_slice(b"collection=479999:reroute,480000:ab,disputed:0,late:0");
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.16",
                step: "collection_choice",
                role: "DISPATCH-CFO",
                input_bytes: b"headroom=560000,need=1040000,test=479999/480000/disputed/late",
                expected: "479999=reroute,480000=keep_ab,disputed=0+inspect,late=0",
                observed: &format!(
                    "479={},480={},disputed_cash={},late_ab={}",
                    r479.best_action.as_str(),
                    r480.best_action.as_str(),
                    r_disputed.effective_verified_release_cents,
                    r_late.ab_feasible
                ),
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 3. impact_queue (ff-wp-16-tcb.9)
    if run_case("impact_queue") {
        let v_cfo = viewer("CFO", &["L1", "L2"]);
        let rev = EvidenceRevision {
            occurrence_id: "OCC-1".to_owned(),
            alias_name: Some("OCC-1-ALIAS".to_owned()),
            revision_id: "R2".to_owned(),
            tenant_id: "T1".to_owned(),
            wall_id: "W1".to_owned(),
            purpose: "FS3".to_owned(),
            licence: "L1".to_owned(),
            old_amount_cents: 100_000,
            new_amount_cents: 100_000,
            old_due_ymd: 20260315,
            new_due_ymd: 20260310,
            backdated_void: false,
            ancestry_complete: true,
            erased: false,
            protected_payload: Some("SECRET-T3-CANARY".to_owned()),
        };
        let dec = AffectedDecisionRecord {
            decision_id: "PLAN-BREACH".to_owned(),
            source_occurrence_ids: vec!["OCC-1".to_owned()],
            tenant_id: "T1".to_owned(),
            wall_id: "W1".to_owned(),
            purpose: "FS3".to_owned(),
            licence: "L1".to_owned(),
            old_rank_winner: "H1".to_owned(),
            new_rank_winner: "H1".to_owned(),
            old_floor_headroom_cents: 50_000,
            new_floor_headroom_cents: -10_000,
            deadline_ymd: 20260310,
            required_review_role: "TREASURY".to_owned(),
            stale_parent: false,
            slate_comparable: true,
        };
        let q1 = build_impact_queue(&v_cfo, &[rev.clone(), rev.clone()], std::slice::from_ref(&dec));
        let q2 = build_impact_queue(&v_cfo, &[rev], &[dec]);
        let ok = q1.canonical_digest == q2.canonical_digest
            && q1.duplicate_deliveries_grouped == 1
            && q1.items.len() == 1
            && q1.items[0].new_floor_breach
            && !q1.items[0].ranking_changed
            && q1.items[0].reason == ImpactReason::Changed;
        if !ok {
            failures += 1;
        }
        canonical_summary.extend_from_slice(q1.canonical_digest.to_hex().as_bytes());
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.9",
                step: "impact_queue",
                role: "CFO",
                input_bytes: b"date_only_shift_unchanged_rank_new_floor_breach",
                expected: "digest_eq,dup=1,breach=true,rank_changed=false",
                observed: &format!(
                    "dup={},breach={},rank_changed={}",
                    q1.duplicate_deliveries_grouped,
                    q1.items[0].new_floor_breach,
                    q1.items[0].ranking_changed
                ),
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 4. funding_brief (ff-wp-16-tcb.10)
    if run_case("funding_brief") {
        let inp = FundingBriefInput {
            viewer: viewer("ANALYST-L1", &["L1"]),
            card_id: "CARD-E2E".to_owned(),
            charter_active: true,
            second_human_available: false,
            diff_base_authorized: false,
            prior_cut_diff: Some("SECRET-PRIOR-DIFF".to_owned()),
            delegation_refusal_305: true,
            program_winner_id: Some("A".to_owned()),
            card_winner_id: Some("B".to_owned()),
            blockers: vec![FundingBlocker {
                blocker_id: "BLK-1".to_owned(),
                failure_ymd: 20260310,
                amount_cents: 80_000,
                affected_choice: "HARVEST-1".to_owned(),
                expiry_ymd: 20260315,
                required_release_path: "DUAL-HUMAN".to_owned(),
                tenant_id: "T1".to_owned(),
                wall_id: "W1".to_owned(),
                purpose: "FS3".to_owned(),
                licence: "L1".to_owned(),
                restricted_locator: Some("restricted://hidden".to_owned()),
                is_certified: true,
                is_forced: true,
            }],
            detail_ref: "brief://detail/card-e2e".to_owned(),
            extra_narrative: "🌲".repeat(1_200),
        };
        let cli_proj = project_funding_brief(&inp).unwrap();
        let mcp_proj = project_funding_brief(&inp).unwrap();
        let ok = cli_proj.canonical_digest == mcp_proj.canonical_digest
            && cli_proj.clipped
            && cli_proj.blocked
            && cli_proj.summary_bytes <= MAX_BRIEF_SUMMARY_BYTES
            && cli_proj.summary_utf8.contains("BLOCKED")
            && !cli_proj.summary_utf8.contains("SECRET-PRIOR-DIFF")
            && !cli_proj.summary_utf8.contains("restricted://hidden");
        if !ok {
            failures += 1;
        }
        canonical_summary.extend_from_slice(cli_proj.canonical_digest.to_hex().as_bytes());
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.10",
                step: "funding_brief",
                role: "ANALYST-L1",
                input_bytes: b"4096_multibyte_clip+305+divergent_ids+redaction",
                expected: "cli==mcp,clipped=true,blocked=true,bytes<=4096,redacted",
                observed: &format!(
                    "bytes={},clipped={},blocked={}",
                    cli_proj.summary_bytes, cli_proj.clipped, cli_proj.blocked
                ),
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 5. request_value (ff-wp-16-tcb.11)
    if run_case("request_value") {
        let p = VoiProblem {
            problem_id: "VOI-E2E".to_owned(),
            act_now_value_cents: 10,
            wait_value_cents: 12,
            budget_cents: 10,
            decision_deadline_ymd: 20260301,
            authority_evidence_missing: false,
            requests: vec![
                SignalRequest {
                    request_id: "SIG-13".to_owned(),
                    gross_value_after_signal_cents: 13,
                    direct_cost_cents: 2,
                    delay_cost_cents: 0,
                    arrival_ymd: 20260301,
                    quote_expired: false,
                    likelihood_available: true,
                    tail_available: true,
                    unit_consistent: true,
                    post_cut_visibility_violation: planted.as_deref() == Some("post-cut-108"),
                    uncertainty_half_width_cents: 0,
                },
                SignalRequest {
                    request_id: "SIG-16".to_owned(),
                    gross_value_after_signal_cents: 16,
                    direct_cost_cents: 2,
                    delay_cost_cents: 0,
                    arrival_ymd: 20260301,
                    quote_expired: false,
                    likelihood_available: true,
                    tail_available: true,
                    unit_consistent: true,
                    post_cut_visibility_violation: false,
                    uncertainty_half_width_cents: 0,
                },
            ],
        };
        let res = rank_evidence_requests(&p);
        let ok = res.as_ref().is_ok_and(|r| {
            r.verdict
                == VoiVerdict::ProposeExperiment {
                    request_id: "SIG-16".to_owned(),
                    net_advantage_cents: 2,
                }
        });
        if !ok {
            failures += 1;
        }
        let obs = match &res {
            Ok(r) => {
                canonical_summary.extend_from_slice(r.canonical_digest.to_hex().as_bytes());
                format!("{:?}", r.verdict)
            }
            Err(e) if e.code() == refusal::REF_108 => "refuse:108".to_owned(),
            Err(e) => format!("err:{}", e.code().0),
        };
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.11",
                step: "request_value",
                role: "CFO",
                input_bytes: b"act=10,wait=12,sig13-2=11,sig16-2=14",
                expected: "ProposeExperiment(SIG-16,+2)",
                observed: &obs,
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 6. sparse_replay (ff-wp-16-tcb.12)
    if run_case("sparse_replay") {
        let mut inputs = BTreeMap::new();
        for k in 0..8 {
            inputs.insert(format!("stand_{k}"), 100 + k);
        }
        let deps = ProjectionDeps {
            code_version: "v1".to_owned(),
            rules_edition: "r1".to_owned(),
            pin_digest: "p1".to_owned(),
            units_edition: "u1".to_owned(),
            chronology_cut: 20260131,
            scenario_seed: 7,
            parent_digest: "par1".to_owned(),
            clearance_scope: "T1:W1:FS3".to_owned(),
            dependency_complete: true,
            revoked: false,
            inputs,
        };
        let cold = run_sparse_replay(SelectiveReuseConfig::default(), &deps, None).unwrap();
        let mut sparse = deps.clone();
        sparse.inputs.insert("stand_2".to_owned(), 777);
        let mut cache = cold.updated_cache.clone();
        if planted.as_deref() == Some("stale-cache-218") {
            cache.key_outputs.insert("stand_0".to_owned(), -42);
        }
        let res = run_sparse_replay(SelectiveReuseConfig { enabled: true }, &sparse, Some(&cache));
        let screen = evaluate_sparse_replay_screen(20, 0, 1000, 700, 1000, 1050, true);
        let ok = !SelectiveReuseConfig::default().enabled
            && res.as_ref().is_ok_and(|o| o.cache_hits == 7 && o.cache_misses == 1)
            && screen == ReuseScreenDecision::Retain;
        if !ok {
            failures += 1;
        }
        let obs = match &res {
            Ok(o) => {
                canonical_summary.extend_from_slice(o.canonical_digest.to_hex().as_bytes());
                format!("hits={},misses={},screen={:?}", o.cache_hits, o.cache_misses, screen)
            }
            Err(e) if e.code() == refusal::REF_218 => "refuse:218".to_owned(),
            Err(e) => format!("err:{}", e.code().0),
        };
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.12",
                step: "sparse_replay",
                role: "SYSTEM",
                input_bytes: b"8_keys_1_edit_default_off+stale_control",
                expected: "hits=7,misses=1,default_off,screen=Retain",
                observed: &obs,
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    // 7. paired_review (ff-wp-16-tcb.13)
    if run_case("paired_review") {
        let mut recs = Vec::new();
        let mut roster = BTreeSet::new();
        for k in 0..24 {
            let cid = format!("C-{k:02}");
            let tid = format!("T-{}", k % 6);
            roster.insert(cid.clone());
            recs.push(PairedCaseRecord {
                case_id: cid.clone(),
                template_id: tid.clone(),
                role_id: "CFO".to_owned(),
                arm: ReviewArm::FullSeparate,
                timed_out: false,
                crashed: false,
                budget_active_ms: 10_000,
                observed_active_ms: 5_000,
                total_cost_cents: 1_000,
                rework_cost_cents: 0,
                correct_decision: true,
                missed_blocker: false,
                unauthorized_disclosure: false,
                skipped_review: false,
                external_action: false,
                human_consented_observation: false,
            });
            recs.push(PairedCaseRecord {
                case_id: cid,
                template_id: tid,
                role_id: "CFO".to_owned(),
                arm: ReviewArm::Assisted,
                timed_out: false,
                crashed: false,
                budget_active_ms: 10_000,
                observed_active_ms: 3_000,
                total_cost_cents: 900,
                rework_cost_cents: 0,
                correct_decision: true,
                missed_blocker: false,
                unauthorized_disclosure: false,
                skipped_review: false,
                external_action: false,
                human_consented_observation: false,
            });
        }
        if planted.as_deref() == Some("omit-hard-case") {
            recs.pop();
        }
        let res = evaluate_paired_review(&recs, &roster, true);
        let ok = res.as_ref().is_ok_and(|r| {
            r.paired_cases_count == 24
                && r.distinct_templates_count == 6
                && matches!(r.disposition, TrialDisposition::WithholdBenefitClaim { .. })
        });
        if !ok {
            failures += 1;
        }
        let obs = match &res {
            Ok(r) => {
                canonical_summary.extend_from_slice(r.canonical_digest.to_hex().as_bytes());
                format!(
                    "cases={},templates={},disp={:?}",
                    r.paired_cases_count, r.distinct_templates_count, r.disposition
                )
            }
            Err(e) if e.code() == refusal::REF_218 => "refuse:218".to_owned(),
            Err(e) => format!("err:{}", e.code().0),
        };
        log_row(
            &ndjson_log,
            ts,
            &CaseRow {
                bead: "ff-wp-16-tcb.13",
                step: "paired_review",
                role: "EVALUATOR",
                input_bytes: b"24_cases_6_templates_scripted_withhold",
                expected: "24_cases,6_templates,WithholdBenefitClaim",
                observed: &obs,
                verdict: if ok { "pass" } else { "fail" },
                exit_code: if ok { 0 } else { 8 },
                elapsed_ms: now_us().saturating_sub(t0) / 1_000,
            },
        );
    }

    if failures > 0 {
        eprintln!("FAIL: company_review ({failures} case failure(s))");
        return ExitCode::from(8);
    }
    println!("CANONICAL_DIGEST={}", sha256(&canonical_summary).to_hex());
    ExitCode::SUCCESS
}
