//! Integration tests for `ff-wp-16-tcb.13`: paired review effort measurement with full
//! failure/timeout denominators and honest benefit withholding on scripted-only runs.

use std::collections::BTreeSet;

use fforest_core::refusal;
use fforest_market::value::company_review::{
    PairedCaseRecord, ReviewArm, TrialDisposition, evaluate_paired_review,
};

fn build_24_paired_records(human_consented: bool, asst_ms: u64) -> (Vec<PairedCaseRecord>, BTreeSet<String>) {
    let mut recs = Vec::new();
    let mut roster = BTreeSet::new();
    for i in 0..24 {
        let cid = format!("CASE-{i:02}");
        let tid = format!("TPL-{}", i % 6);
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
            human_consented_observation: human_consented,
        });
        recs.push(PairedCaseRecord {
            case_id: cid,
            template_id: tid,
            role_id: "CFO".to_owned(),
            arm: ReviewArm::Assisted,
            timed_out: false,
            crashed: false,
            budget_active_ms: 10_000,
            observed_active_ms: asst_ms,
            total_cost_cents: 900,
            rework_cost_cents: 0,
            correct_decision: true,
            missed_blocker: false,
            unauthorized_disclosure: false,
            skipped_review: false,
            external_action: false,
            human_consented_observation: human_consented,
        });
    }
    (recs, roster)
}

#[test]
fn scripted_trials_withhold_benefit_claim_and_omitted_case_refuses_218() {
    // Scripted-only (human_consented = false) MUST withhold benefit claims even with fast median!
    let (scripted, roster) = build_24_paired_records(false, 2_000);
    let rep = evaluate_paired_review(&scripted, &roster, true).unwrap();
    assert_eq!(rep.paired_cases_count, 24);
    assert_eq!(rep.distinct_templates_count, 6);
    assert!(!rep.human_observations_complete);
    assert!(matches!(
        rep.disposition,
        TrialDisposition::WithholdBenefitClaim { .. }
    ));

    // Deliberately dropping a hard case from the records refuses 218!
    let mut dropped = scripted;
    dropped.pop();
    let err = evaluate_paired_review(&dropped, &roster, true).unwrap_err();
    assert_eq!(err.code(), refusal::REF_218);
}

#[test]
fn timeout_charged_at_full_budget_missed_blocker_retires_and_consented_passing_keeps() {
    let (mut recs, roster) = build_24_paired_records(true, 3_500); // 30% faster
    let keep = evaluate_paired_review(&recs, &roster, true).unwrap();
    assert_eq!(keep.disposition, TrialDisposition::Keep);

    // Timeout on assisted arm counts in denominator at full 10,000 ms budget AND lowers correctness -> Retire!
    recs[1].timed_out = true;
    recs[1].observed_active_ms = 500; // ignored because timed_out -> charged 10,000!
    let timed = evaluate_paired_review(&recs, &roster, true).unwrap();
    assert_eq!(timed.failures_counted_in_denominator, 1);
    assert_eq!(timed.assisted_correct_count, 23);
    assert!(matches!(timed.disposition, TrialDisposition::Retire { .. }));

    // New missed blocker on assisted arm immediately retires!
    let (mut recs2, roster2) = build_24_paired_records(true, 3_000);
    recs2[1].missed_blocker = true;
    let blk = evaluate_paired_review(&recs2, &roster2, true).unwrap();
    assert_eq!(blk.new_missed_blockers, 1);
    assert!(matches!(blk.disposition, TrialDisposition::Retire { .. }));
}
