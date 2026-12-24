//! Integration tests for `ff-wp-16-tcb.9`: clearance-scoped impact queue of affected decisions.

use fforest_market::value::company_review::{
    AffectedDecisionRecord, EvidenceRevision, ImpactReason, ViewerClearance, build_impact_queue,
};

fn clearance(role: &str, tenant: &str, wall: &str, purpose: &str, licences: &[&str]) -> ViewerClearance {
    ViewerClearance {
        role_id: role.to_owned(),
        tenant_id: tenant.to_owned(),
        wall_id: wall.to_owned(),
        purpose: purpose.to_owned(),
        allowed_licences: licences.iter().map(|s| (*s).to_owned()).collect(),
    }
}

#[test]
fn date_only_correction_with_unchanged_ranking_and_new_floor_breach_groups_reads() {
    let viewer = clearance("CFO-REVIEW", "T1", "W1", "FS3", &["L1", "L2"]);
    let rev = EvidenceRevision {
        occurrence_id: "OCC-DATE-SHIFT".to_owned(),
        alias_name: Some("OCC-ALIAS-A".to_owned()),
        revision_id: "R2".to_owned(),
        tenant_id: "T1".to_owned(),
        wall_id: "W1".to_owned(),
        purpose: "FS3".to_owned(),
        licence: "L1".to_owned(),
        old_amount_cents: 100_000,
        new_amount_cents: 100_000, // identical amount!
        old_due_ymd: 20260315,
        new_due_ymd: 20260310, // date-only shift!
        backdated_void: false,
        ancestry_complete: true,
        erased: false,
        protected_payload: Some("CANARY-PROTECTED-VALUE".to_owned()),
    };
    let secret_rev = EvidenceRevision {
        occurrence_id: "OCC-OTHER-TENANT".to_owned(),
        alias_name: None,
        revision_id: "R1".to_owned(),
        tenant_id: "T2-SECRET".to_owned(),
        wall_id: "W1".to_owned(),
        purpose: "FS3".to_owned(),
        licence: "L1".to_owned(),
        old_amount_cents: 1,
        new_amount_cents: 2,
        old_due_ymd: 20260301,
        new_due_ymd: 20260302,
        backdated_void: false,
        ancestry_complete: false, // must NOT poison T1's full_review_forced!
        erased: false,
        protected_payload: Some("CROSS-TENANT-SECRET".to_owned()),
    };
    let decisions = vec![
        AffectedDecisionRecord {
            decision_id: "PLAN-1".to_owned(),
            source_occurrence_ids: vec!["OCC-DATE-SHIFT".to_owned()],
            tenant_id: "T1".to_owned(),
            wall_id: "W1".to_owned(),
            purpose: "FS3".to_owned(),
            licence: "L1".to_owned(),
            old_rank_winner: "H1".to_owned(),
            new_rank_winner: "H1".to_owned(), // unchanged ranking!
            old_floor_headroom_cents: 50_000,
            new_floor_headroom_cents: -10_000, // new floor breach!
            deadline_ymd: 20260310,
            required_review_role: "TREASURY".to_owned(),
            stale_parent: false,
            slate_comparable: true,
        },
        AffectedDecisionRecord {
            decision_id: "PLAN-2".to_owned(),
            source_occurrence_ids: vec!["OCC-DATE-SHIFT".to_owned()],
            tenant_id: "T1".to_owned(),
            wall_id: "W1".to_owned(),
            purpose: "FS3".to_owned(),
            licence: "L1".to_owned(),
            old_rank_winner: "H2".to_owned(),
            new_rank_winner: "H2".to_owned(),
            old_floor_headroom_cents: 200_000,
            new_floor_headroom_cents: 200_000,
            deadline_ymd: 20260312,
            required_review_role: "OPERATIONS".to_owned(),
            stale_parent: false,
            slate_comparable: true,
        },
        AffectedDecisionRecord {
            decision_id: "PLAN-3".to_owned(),
            source_occurrence_ids: vec!["OCC-DATE-SHIFT".to_owned()],
            tenant_id: "T1".to_owned(),
            wall_id: "W1".to_owned(),
            purpose: "FS3".to_owned(),
            licence: "L1".to_owned(),
            old_rank_winner: "H3".to_owned(),
            new_rank_winner: "H3".to_owned(),
            old_floor_headroom_cents: 100_000,
            new_floor_headroom_cents: 100_000,
            deadline_ymd: 20260315,
            required_review_role: "LEGAL".to_owned(),
            stale_parent: true,
            slate_comparable: true,
        },
    ];

    // Include duplicate delivery of the same revision.
    let rep1 = build_impact_queue(&viewer, &[rev.clone(), rev.clone(), secret_rev.clone()], &decisions);
    let rep2 = build_impact_queue(&viewer, &[rev, secret_rev], &decisions);

    assert_eq!(rep1.canonical_digest, rep2.canonical_digest);
    assert!(!rep1.full_review_forced);
    assert_eq!(rep1.duplicate_deliveries_grouped, 1);
    assert_eq!(rep1.source_reads_grouped, 1);
    assert_eq!(rep1.source_reads_cold, 3);
    assert_eq!(rep1.items.len(), 3);
    assert_eq!(rep1.items[0].decision_id, "PLAN-1");
    assert!(!rep1.items[0].ranking_changed);
    assert!(rep1.items[0].new_floor_breach);
    assert_eq!(rep1.items[0].reason, ImpactReason::Changed);
    assert_eq!(rep1.items[2].reason, ImpactReason::StaleParent);
}

#[test]
fn backdated_void_erased_evidence_and_incomparable_slate_force_safe_review() {
    let viewer = clearance("AUDITOR", "T1", "W1", "FS3", &["L1"]);
    let erased = EvidenceRevision {
        occurrence_id: "OCC-ERASED".to_owned(),
        alias_name: None,
        revision_id: "R9".to_owned(),
        tenant_id: "T1".to_owned(),
        wall_id: "W1".to_owned(),
        purpose: "FS3".to_owned(),
        licence: "L1".to_owned(),
        old_amount_cents: 500,
        new_amount_cents: 0,
        old_due_ymd: 20260110,
        new_due_ymd: 20260110,
        backdated_void: true,
        ancestry_complete: false,
        erased: true,
        protected_payload: None,
    };
    let dec = AffectedDecisionRecord {
        decision_id: "PLAN-X".to_owned(),
        source_occurrence_ids: vec!["OCC-ERASED".to_owned()],
        tenant_id: "T1".to_owned(),
        wall_id: "W1".to_owned(),
        purpose: "FS3".to_owned(),
        licence: "L1".to_owned(),
        old_rank_winner: "A".to_owned(),
        new_rank_winner: "A".to_owned(),
        old_floor_headroom_cents: 100,
        new_floor_headroom_cents: 100,
        deadline_ymd: 20260201,
        required_review_role: "BOARD".to_owned(),
        stale_parent: false,
        slate_comparable: false,
    };
    let rep = build_impact_queue(&viewer, &[erased], &[dec]);
    assert!(rep.full_review_forced);
    assert_eq!(rep.items[0].reason, ImpactReason::UnresolvedIncompleteAncestry);
}
