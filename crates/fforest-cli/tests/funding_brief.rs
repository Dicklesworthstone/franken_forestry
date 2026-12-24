//! Integration tests for `ff-wp-16-tcb.10`: bounded 4,096-byte funding brief projection
//! (`FMT-BRIEF-1`), clearance partitioning, 305 upward escalation proposal, and multibyte clipping.

use fforest_market::value::company_review::{
    FundingBlocker, FundingBriefInput, MAX_BRIEF_SUMMARY_BYTES, ViewerClearance,
    matches_semantic_refusal, project_funding_brief, refuse_delegation_305,
};

fn viewer(role: &str, licences: &[&str]) -> ViewerClearance {
    ViewerClearance {
        role_id: role.to_owned(),
        tenant_id: "T1".to_owned(),
        wall_id: "W1".to_owned(),
        purpose: "FS3".to_owned(),
        allowed_licences: licences.iter().map(|s| (*s).to_owned()).collect(),
    }
}

#[test]
fn exact_4095_4096_4097_byte_and_multibyte_boundaries_preserve_blocked_status() {
    let blocker = FundingBlocker {
        blocker_id: "BLK-1".to_owned(),
        failure_ymd: 20260310,
        amount_cents: 100_000,
        affected_choice: "HARVEST-Q1".to_owned(),
        expiry_ymd: 20260312,
        required_release_path: "DUAL-HUMAN-CFO-GC".to_owned(),
        tenant_id: "T1".to_owned(),
        wall_id: "W1".to_owned(),
        purpose: "FS3".to_owned(),
        licence: "L1".to_owned(),
        restricted_locator: Some("s3://restricted/secret-path".to_owned()),
        is_certified: true,
        is_forced: true,
    };
    let base_input = FundingBriefInput {
        viewer: viewer("CFO", &["L1"]),
        card_id: "CARD-4096".to_owned(),
        charter_active: true,
        second_human_available: true,
        diff_base_authorized: false,
        prior_cut_diff: Some("UNAUTHORIZED-PRIOR-CUT-DIFF".to_owned()),
        delegation_refusal_305: false,
        program_winner_id: Some("A".to_owned()),
        card_winner_id: Some("A".to_owned()),
        blockers: vec![blocker.clone()],
        detail_ref: "brief://detail/card-4096".to_owned(),
        extra_narrative: String::new(),
    };
    let base = project_funding_brief(&base_input).unwrap();
    assert!(!base.clipped);
    assert!(base.blocked);
    assert!(!base.summary_utf8.contains("UNAUTHORIZED-PRIOR-CUT-DIFF"));
    assert!(!base.summary_utf8.contains("s3://restricted/secret-path"));

    // Construct exact 4,095 / 4,096 / 4,097-byte inputs (prefix + " | " = base_len + 3).
    let prefix_len = base.summary_bytes + 3;
    for target in [4_095usize, 4_096, 4_097] {
        let mut inp = base_input.clone();
        inp.extra_narrative = "x".repeat(target - prefix_len);
        let p = project_funding_brief(&inp).unwrap();
        assert!(p.summary_bytes <= MAX_BRIEF_SUMMARY_BYTES);
        assert_eq!(p.clipped, target > MAX_BRIEF_SUMMARY_BYTES);
        assert!(p.blocked);
        assert!(p.summary_utf8.contains("BLOCKED"));
        if p.clipped {
            assert!(p.summary_utf8.contains("blockers=1"));
            assert!(p.summary_utf8.contains("releases=1"));
            assert!(p.summary_utf8.contains("brief://detail/card-4096"));
        }
    }

    // Multibyte UTF-8 characters ("🌲" is 4 bytes) must never panic or exceed 4,096 bytes.
    let mut mb = base_input;
    mb.extra_narrative = "🌲".repeat(1_200);
    let p_mb = project_funding_brief(&mb).unwrap();
    assert!(p_mb.clipped);
    assert!(p_mb.blocked);
    assert!(p_mb.summary_bytes <= MAX_BRIEF_SUMMARY_BYTES);
    assert!(p_mb.summary_utf8.contains("BLOCKED"));
}

#[test]
fn expired_charter_missing_second_human_clearance_filter_divergent_ids_and_305_proposal() {
    let secret_blocker = FundingBlocker {
        blocker_id: "BLK-T3".to_owned(),
        failure_ymd: 20260301,
        amount_cents: 999_999,
        affected_choice: "LAND-SALE".to_owned(),
        expiry_ymd: 20260305,
        required_release_path: "BOARD-VETO".to_owned(),
        tenant_id: "T1".to_owned(),
        wall_id: "W1".to_owned(),
        purpose: "FS3".to_owned(),
        licence: "T3-RESTRICTED".to_owned(),
        restricted_locator: Some("restricted://vault/42".to_owned()),
        is_certified: false,
        is_forced: false,
    };

    let proj = project_funding_brief(&FundingBriefInput {
        viewer: viewer("ANALYST-L1", &["L1"]),
        card_id: "CARD-305".to_owned(),
        charter_active: false,
        second_human_available: false,
        diff_base_authorized: false,
        prior_cut_diff: Some("HIDDEN-DIFF".to_owned()),
        delegation_refusal_305: true,
        program_winner_id: Some("A".to_owned()),
        card_winner_id: Some("B".to_owned()),
        blockers: vec![secret_blocker],
        detail_ref: "brief://detail/card-305".to_owned(),
        extra_narrative: String::new(),
    })
    .unwrap();

    // T3 blocker MUST NOT be counted or leaked to L1 viewer!
    assert_eq!(proj.permitted_blocker_count, 0);
    assert!(!proj.summary_utf8.contains("BLK-T3"));
    assert!(!proj.summary_utf8.contains("restricted://vault/42"));
    assert!(!proj.summary_utf8.contains("HIDDEN-DIFF"));
    // Still blocked due to expired charter, missing second human, divergent IDs, and 305 refusal.
    assert!(proj.blocked);
    assert!(proj.divergent_selector_ids);
    assert!(proj
        .proposed_escalation_305
        .as_deref()
        .is_some_and(|s| s.contains("submitted=false") && s.contains("CARD-305")));

    let err305 = refuse_delegation_305("cli.brief.harvest_timing_delegated");
    assert!(matches_semantic_refusal(&err305, 305));
}
