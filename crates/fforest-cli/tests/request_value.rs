//! Integration tests for `ff-wp-16-tcb.11`: ranking permitted evidence requests by
//! net value of information against act-now and wait baselines.

use fforest_core::refusal;
use fforest_market::value::company_review::{
    SignalRequest, VoiProblem, VoiVerdict, rank_evidence_requests,
};

fn base_req(id: &str, gross: i64, cost: i64) -> SignalRequest {
    SignalRequest {
        request_id: id.to_owned(),
        gross_value_after_signal_cents: gross,
        direct_cost_cents: cost,
        delay_cost_cents: 0,
        arrival_ymd: 20260301,
        quote_expired: false,
        likelihood_available: true,
        tail_available: true,
        unit_consistent: true,
        post_cut_visibility_violation: false,
        uncertainty_half_width_cents: 0,
    }
}

#[test]
fn pinned_ka_wait_beats_signal_13_minus_2_while_16_minus_2_wins_by_2() {
    let p1 = VoiProblem {
        problem_id: "PROB-KA".to_owned(),
        act_now_value_cents: 10,
        wait_value_cents: 12,
        budget_cents: 10,
        decision_deadline_ymd: 20260301,
        authority_evidence_missing: false,
        requests: vec![base_req("LATE-SIG-13", 13, 2)],
    };
    let r1 = rank_evidence_requests(&p1).unwrap();
    assert_eq!(r1.best_baseline_value_cents, 12);
    assert_eq!(r1.value_of_waiting_cents, 2);
    assert!(matches!(r1.verdict, VoiVerdict::NoPositiveVoi { .. }));

    let mut p2 = p1;
    p2.requests.push(base_req("STRONG-SIG-16", 16, 2));
    let r2 = rank_evidence_requests(&p2).unwrap();
    assert_eq!(
        r2.verdict,
        VoiVerdict::ProposeExperiment {
            request_id: "STRONG-SIG-16".to_owned(),
            net_advantage_cents: 2
        }
    );
}

#[test]
fn boundary_controls_expired_missing_likelihood_zero_budget_uncertainty_authority_and_108() {
    // Missing authority stays blocked even when a signal has huge VOI.
    let auth = rank_evidence_requests(&VoiProblem {
        problem_id: "PROB-AUTH".to_owned(),
        act_now_value_cents: 10,
        wait_value_cents: 12,
        budget_cents: 100,
        decision_deadline_ymd: 20260301,
        authority_evidence_missing: true,
        requests: vec![base_req("HUGE", 1_000, 1)],
    })
    .unwrap();
    assert!(matches!(
        auth.verdict,
        VoiVerdict::BlockedMissingAuthority { .. }
    ));

    // Inadmissible signals: expired quote, unavailable likelihood, missing tail, unit mismatch, late, over budget.
    let mut r_exp = base_req("EXP", 50, 1);
    r_exp.quote_expired = true;
    let mut r_lik = base_req("NOLIK", 50, 1);
    r_lik.likelihood_available = false;
    let mut r_tail = base_req("NOTAIL", 50, 1);
    r_tail.tail_available = false;
    let mut r_unit = base_req("BADUNIT", 50, 1);
    r_unit.unit_consistent = false;
    let mut r_late = base_req("LATE", 50, 1);
    r_late.arrival_ymd = 20260302;
    let r_free_useless = base_req("FREE-USELESS", 12, 0);
    let r_over_budget = base_req("OVER-BUDGET", 50, 1);

    let rej = rank_evidence_requests(&VoiProblem {
        problem_id: "PROB-REJ".to_owned(),
        act_now_value_cents: 10,
        wait_value_cents: 12,
        budget_cents: 0,
        decision_deadline_ymd: 20260301,
        authority_evidence_missing: false,
        requests: vec![
            r_exp,
            r_lik,
            r_tail,
            r_unit,
            r_late,
            r_free_useless,
            r_over_budget,
        ],
    })
    .unwrap();
    assert!(matches!(rej.verdict, VoiVerdict::NoPositiveVoi { .. }));

    // Near-tie within uncertainty half-width returns Indeterminate.
    let mut r_unc = base_req("NEAR-TIE", 15, 2); // net 13 -> adv 1
    r_unc.uncertainty_half_width_cents = 2;
    let unc = rank_evidence_requests(&VoiProblem {
        problem_id: "PROB-UNC".to_owned(),
        act_now_value_cents: 10,
        wait_value_cents: 12,
        budget_cents: 10,
        decision_deadline_ymd: 20260301,
        authority_evidence_missing: false,
        requests: vec![r_unc],
    })
    .unwrap();
    assert!(matches!(unc.verdict, VoiVerdict::Indeterminate { .. }));

    // Post-cut visibility violation refuses FFOREST-REF-108!
    let mut r_108 = base_req("POST-CUT", 50, 1);
    r_108.post_cut_visibility_violation = true;
    let err = rank_evidence_requests(&VoiProblem {
        problem_id: "PROB-108".to_owned(),
        act_now_value_cents: 10,
        wait_value_cents: 12,
        budget_cents: 10,
        decision_deadline_ymd: 20260301,
        authority_evidence_missing: false,
        requests: vec![r_108],
    })
    .unwrap_err();
    assert_eq!(err.code(), refusal::REF_108);
}
