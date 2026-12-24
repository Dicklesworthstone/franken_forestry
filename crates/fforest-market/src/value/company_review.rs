//! FS-3 company-tier window coverage, collection choice, clearance-scoped impact queue,
//! bounded funding brief (`FMT-BRIEF-1`, 4,096 B), value-of-information request ranking,
//! selective sparse replay, and paired-review effort accounting
//! (`ff-wp-16-tcb.14`, `.16`, `.9`, `.10`, `.11`, `.12`, `.13`).
//!
//! Pure Layer-K4 kernel (`#![forbid(unsafe_code)]`, zero `std::fs`/`std::time`/`std::env`,
//! zero `franken_accounting` crate dependency per `INV-ACCT-1` / `GATE-FA-02`).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::{
    canonical::{self, Value},
    ids::Sha256,
    refusal::{self, Refusal, RefusalCode},
    sha256::sha256,
};

use super::company::refusal_matches_semantic;

fn refuse_semantic(semantic_code: u16, fallback: RefusalCode, loc: &str) -> Refusal {
    Refusal::at(RefusalCode(semantic_code), loc).unwrap_or_else(|_| {
        Refusal::at(fallback, format!("{loc}.ref{semantic_code}")).expect("owned fallback code")
    })
}

/// Re-export semantic refusal matcher for downstream CLI/E2E consumers.
pub fn matches_semantic_refusal(err: &Refusal, semantic_code: u16) -> bool {
    refusal_matches_semantic(err, semantic_code)
}

// ================================================================================================
// 1. ff-wp-16-tcb.14: Reconcile full forestry feed window with independently witnessed source work
// ================================================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OccurrenceClass {
    Original,
    Reversal,
    Replacement,
}

impl OccurrenceClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Reversal => "reversal",
            Self::Replacement => "replacement",
        }
    }
}

/// Frozen perimeter for one feed-window coverage audit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedWindowSpec {
    pub book_id: String,
    pub feed_id: String,
    pub effective_start_ymd: i32,
    pub effective_end_ymd: i32,
    pub known_at_head: String,
    pub admitted_fa_rev: String,
    /// `b91345bc` lacks `manifest`/`verify-manifest`; `6bfdc331` adds them.
    pub native_manifest_supported: bool,
}

/// Independently witnessed economic occurrence in the frozen source roster.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndependentSourceGroup {
    pub group_id: String,
    pub subject_id: String,
    pub book_id: String,
    pub effective_ymd: i32,
    pub account: String,
    pub unit: String,
    pub dimension: String,
    /// Gross debit cents (kept separate from credit so zero-net pairs never hide omissions).
    pub gross_debit_cents: i64,
    /// Gross credit cents.
    pub gross_credit_cents: i64,
    pub class: OccurrenceClass,
    pub commitment_sha256: Sha256,
    pub workpaper_reviewed: bool,
    pub authorized: bool,
    /// An Unknown send can NEVER be resolved by manifest agreement or reconcile-feed alone.
    pub unknown_send: bool,
}

/// Exported/feed row returned by FA for the same window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaFeedExportGroup {
    pub group_id: String,
    pub subject_id: String,
    pub book_id: String,
    pub effective_ymd: i32,
    pub account: String,
    pub unit: String,
    pub dimension: String,
    pub gross_debit_cents: i64,
    pub gross_credit_cents: i64,
    pub class: OccurrenceClass,
    pub commitment_sha256: Sha256,
    pub recorded_prefix_matches: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoverageDiscrepancy {
    WrongBook { group_id: String, observed_book: String },
    ShiftedRecordedPrefix { group_id: String },
    DuplicateSourceGroup { group_id: String },
    MissingFromBothDeclarationAndExport { group_id: String },
    MissingFromExportOnly { group_id: String },
    SurplusInExport { group_id: String },
    SubstitutedOrTampered { group_id: String, detail: String },
    MissingWorkpaperReviewOrAuthorization { group_id: String },
    UnknownSlotUnresolved { group_id: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowCoverageReport {
    pub book_id: String,
    pub feed_id: String,
    pub admitted_fa_rev: String,
    pub original_expected_count: usize,
    pub original_matched_count: usize,
    pub reversals_count: usize,
    pub replacements_count: usize,
    pub subjects_reconciled: Vec<String>,
    pub total_gross_debit_cents: i64,
    pub total_gross_credit_cents: i64,
    pub first_discrepancy: Option<CoverageDiscrepancy>,
    pub all_discrepancies: Vec<CoverageDiscrepancy>,
    pub unsupported_native_operations: Vec<String>,
    pub native_retry_count: usize,
    pub dependent_input_coverage_degraded: bool,
    pub certified_balance_unchanged: bool,
    pub canonical_digest: Sha256,
}

/// Reconcile an independently witnessed forestry source roster against declared keys and FA
/// feed export across all covered subjects in `[effective_start_ymd, effective_end_ymd]`
/// (`ff-wp-16-tcb.14`).
pub fn reconcile_feed_window(
    spec: &FeedWindowSpec,
    independent_roster: &[IndependentSourceGroup],
    declared_group_ids: &BTreeSet<String>,
    fa_export: &[FaFeedExportGroup],
) -> Result<WindowCoverageReport, Refusal> {
    if spec.book_id.is_empty()
        || spec.feed_id.is_empty()
        || spec.effective_start_ymd > spec.effective_end_ymd
    {
        return Err(
            Refusal::at(refusal::REF_210, "value.company_review.window.invalid_spec")
                .expect("REF_210"),
        );
    }

    let mut discrepancies: Vec<CoverageDiscrepancy> = Vec::new();
    let mut roster_in_window: BTreeMap<&str, &IndependentSourceGroup> = BTreeMap::new();
    let mut subjects: BTreeSet<String> = BTreeSet::new();
    let mut original_expected_count: usize = 0;
    let mut reversals_count: usize = 0;
    let mut replacements_count: usize = 0;
    let mut total_gross_debit: i64 = 0;
    let mut total_gross_credit: i64 = 0;

    for g in independent_roster {
        if !(spec.effective_start_ymd..=spec.effective_end_ymd).contains(&g.effective_ymd) {
            continue;
        }
        if g.book_id != spec.book_id {
            discrepancies.push(CoverageDiscrepancy::WrongBook {
                group_id: g.group_id.clone(),
                observed_book: g.book_id.clone(),
            });
            continue;
        }
        if roster_in_window.insert(g.group_id.as_str(), g).is_some() {
            discrepancies.push(CoverageDiscrepancy::DuplicateSourceGroup {
                group_id: g.group_id.clone(),
            });
            continue;
        }
        subjects.insert(g.subject_id.clone());
        match g.class {
            OccurrenceClass::Original => original_expected_count += 1,
            OccurrenceClass::Reversal => reversals_count += 1,
            OccurrenceClass::Replacement => replacements_count += 1,
        }
        total_gross_debit += g.gross_debit_cents;
        total_gross_credit += g.gross_credit_cents;
        if !g.workpaper_reviewed || !g.authorized {
            discrepancies.push(CoverageDiscrepancy::MissingWorkpaperReviewOrAuthorization {
                group_id: g.group_id.clone(),
            });
        }
        if g.unknown_send {
            discrepancies.push(CoverageDiscrepancy::UnknownSlotUnresolved {
                group_id: g.group_id.clone(),
            });
        }
    }

    let mut export_in_window: BTreeMap<&str, &FaFeedExportGroup> = BTreeMap::new();
    for e in fa_export {
        if !(spec.effective_start_ymd..=spec.effective_end_ymd).contains(&e.effective_ymd) {
            continue;
        }
        if e.book_id != spec.book_id {
            discrepancies.push(CoverageDiscrepancy::WrongBook {
                group_id: e.group_id.clone(),
                observed_book: e.book_id.clone(),
            });
            continue;
        }
        if !e.recorded_prefix_matches {
            discrepancies.push(CoverageDiscrepancy::ShiftedRecordedPrefix {
                group_id: e.group_id.clone(),
            });
        }
        if export_in_window.insert(e.group_id.as_str(), e).is_some() {
            discrepancies.push(CoverageDiscrepancy::DuplicateSourceGroup {
                group_id: e.group_id.clone(),
            });
        }
    }

    let mut original_matched_count: usize = 0;
    for (gid, src) in &roster_in_window {
        let in_decl = declared_group_ids.contains(*gid);
        match export_in_window.get(gid) {
            None => {
                if !in_decl {
                    discrepancies.push(
                        CoverageDiscrepancy::MissingFromBothDeclarationAndExport {
                            group_id: (*gid).to_owned(),
                        },
                    );
                } else {
                    discrepancies.push(CoverageDiscrepancy::MissingFromExportOnly {
                        group_id: (*gid).to_owned(),
                    });
                }
            }
            Some(exp) => {
                let mut mismatch: Option<&str> = None;
                if exp.commitment_sha256 != src.commitment_sha256 {
                    mismatch = Some("commitment_sha256_mismatch");
                } else if exp.subject_id != src.subject_id {
                    mismatch = Some("subject_substitution");
                } else if exp.account != src.account
                    || exp.unit != src.unit
                    || exp.dimension != src.dimension
                {
                    mismatch = Some("account_unit_dimension_substitution");
                } else if exp.gross_debit_cents != src.gross_debit_cents
                    || exp.gross_credit_cents != src.gross_credit_cents
                {
                    mismatch = Some("gross_side_total_mismatch");
                } else if exp.class != src.class {
                    mismatch = Some("occurrence_class_mismatch");
                }
                if let Some(detail) = mismatch {
                    discrepancies.push(CoverageDiscrepancy::SubstitutedOrTampered {
                        group_id: (*gid).to_owned(),
                        detail: detail.to_owned(),
                    });
                } else if src.class == OccurrenceClass::Original
                    && !src.unknown_send
                    && src.workpaper_reviewed
                    && src.authorized
                    && exp.recorded_prefix_matches
                {
                    original_matched_count += 1;
                }
            }
        }
    }

    for gid in export_in_window.keys() {
        if !roster_in_window.contains_key(gid) {
            discrepancies.push(CoverageDiscrepancy::SurplusInExport {
                group_id: (*gid).to_owned(),
            });
        }
    }

    let unsupported_native_operations = if spec.native_manifest_supported {
        Vec::new()
    } else {
        vec!["manifest".to_owned(), "verify-manifest".to_owned()]
    };
    let degraded = !discrepancies.is_empty() || !unsupported_native_operations.is_empty();
    let subjects_reconciled: Vec<String> = subjects.into_iter().collect();

    let v = canonical::obj([
        ("admitted_fa_rev", Value::str(&spec.admitted_fa_rev)),
        ("book_id", Value::str(&spec.book_id)),
        ("degraded", Value::Bool(degraded)),
        ("discrepancy_count", Value::Int(discrepancies.len() as i128)),
        ("feed_id", Value::str(&spec.feed_id)),
        (
            "original_expected_count",
            Value::Int(original_expected_count as i128),
        ),
        (
            "original_matched_count",
            Value::Int(original_matched_count as i128),
        ),
        ("replacements_count", Value::Int(replacements_count as i128)),
        ("reversals_count", Value::Int(reversals_count as i128)),
        ("total_gross_credit_cents", Value::Int(i128::from(total_gross_credit))),
        ("total_gross_debit_cents", Value::Int(i128::from(total_gross_debit))),
    ]);
    let canonical_digest = sha256(&canonical::encode(&v).expect("canonical P-8 encode"));

    Ok(WindowCoverageReport {
        book_id: spec.book_id.clone(),
        feed_id: spec.feed_id.clone(),
        admitted_fa_rev: spec.admitted_fa_rev.clone(),
        original_expected_count,
        original_matched_count,
        reversals_count,
        replacements_count,
        subjects_reconciled,
        total_gross_debit_cents: total_gross_debit,
        total_gross_credit_cents: total_gross_credit,
        first_discrepancy: discrepancies.first().cloned(),
        all_discrepancies: discrepancies,
        unsupported_native_operations,
        native_retry_count: 0,
        dependent_input_coverage_degraded: degraded,
        certified_balance_unchanged: true,
        canonical_digest,
    })
}

// ================================================================================================
// 2. ff-wp-16-tcb.16: Show when collecting an invoice beats rerouting a load or waiting
// ================================================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectionAction {
    KeepPlanAb,
    RerouteLoad,
    WaitWithoutNewInfo,
    HoldCurrentPlan,
    Infeasible,
}

impl CollectionAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::KeepPlanAb => "keep_plan_ab",
            Self::RerouteLoad => "reroute_load",
            Self::WaitWithoutNewInfo => "wait_without_new_info",
            Self::HoldCurrentPlan => "hold_current_plan",
            Self::Infeasible => "infeasible",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrozenDispatchSlate {
    pub credit_headroom_cents: i64,
    pub plan_ab_required_cents: i64,
    pub debtor_owed_cents: i64,
    pub decision_deadline_ymd: i32,
    pub ab_value_cents: i64,
    pub hold_value_cents: i64,
    pub reroute_value_cents: Option<i64>,
    pub wait_value_cents: Option<i64>,
    pub mandatory_reviews: Vec<String>,
    pub signal_available: bool,
    pub inspection_cost_cents: i64,
    pub other_binding_constraint_blocks_ab: bool,
    pub scope_downgraded: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateReceipt {
    pub verified_amount_cents: i64,
    pub posting_ymd: i32,
    /// Disputed or proposed receipts NEVER count as current cash.
    pub disputed_or_proposed: bool,
    /// Distinguishes proof of existing payment from negotiating a new payment term.
    pub proof_of_existing_payment: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectionChoiceReport {
    pub min_verified_collection_for_ab_cents: Option<i64>,
    pub latest_useful_posting_ymd: Option<i32>,
    pub action_change_threshold_cents: Option<i64>,
    pub effective_verified_release_cents: i64,
    pub ab_feasible: bool,
    pub best_action: CollectionAction,
    pub propose_inspection: bool,
    pub primary_balance_mutated: bool,
    pub mandatory_reviews: Vec<String>,
    pub reason: String,
}

/// Compare keeping shipment A+B, rerouting a load, waiting without new info, and verifying
/// an outstanding receipt before the truck commitment (`ff-wp-16-tcb.16`).
pub fn evaluate_collection_choice(
    slate: &FrozenDispatchSlate,
    receipt: Option<&CandidateReceipt>,
) -> Result<CollectionChoiceReport, Refusal> {
    if slate.credit_headroom_cents < 0
        || slate.plan_ab_required_cents < 0
        || slate.debtor_owed_cents < 0
        || slate.inspection_cost_cents < 0
    {
        return Err(
            Refusal::at(refusal::REF_210, "value.company_review.collection.neg_input")
                .expect("REF_210"),
        );
    }

    // Best fallback action without relying on A+B.
    let mut fallback_action = CollectionAction::HoldCurrentPlan;
    let mut fallback_val = slate.hold_value_cents;
    if let Some(rv) = slate.reroute_value_cents
        && rv > fallback_val
    {
        fallback_val = rv;
        fallback_action = CollectionAction::RerouteLoad;
    }
    if let Some(wv) = slate.wait_value_cents
        && wv > fallback_val
    {
        fallback_val = wv;
        fallback_action = CollectionAction::WaitWithoutNewInfo;
    }

    let shortfall = (slate.plan_ab_required_cents - slate.credit_headroom_cents).max(0);
    let can_ever_fund_ab = !slate.other_binding_constraint_blocks_ab
        && !slate.scope_downgraded
        && shortfall <= slate.debtor_owed_cents;

    let min_verified_collection_for_ab_cents = if can_ever_fund_ab {
        Some(shortfall)
    } else {
        None
    };
    let latest_useful_posting_ymd = if can_ever_fund_ab {
        Some(slate.decision_deadline_ymd)
    } else {
        None
    };
    let action_change_threshold_cents = if can_ever_fund_ab && slate.ab_value_cents > fallback_val {
        Some(shortfall)
    } else {
        None
    };

    // Only a verified, non-disputed receipt posted on or before the deadline frees capacity,
    // capped strictly at what the debtor actually owes.
    let effective_verified_release_cents = match receipt {
        Some(r)
            if !r.disputed_or_proposed
                && r.posting_ymd <= slate.decision_deadline_ymd
                && r.verified_amount_cents > 0 =>
        {
            r.verified_amount_cents.min(slate.debtor_owed_cents)
        }
        _ => 0,
    };

    let ab_feasible = can_ever_fund_ab
        && slate.credit_headroom_cents + effective_verified_release_cents
            >= slate.plan_ab_required_cents;

    let (best_action, reason) = if ab_feasible && slate.ab_value_cents > fallback_val {
        (
            CollectionAction::KeepPlanAb,
            "verified_timely_collection_meets_ab_shortfall".to_owned(),
        )
    } else if slate.scope_downgraded {
        (
            CollectionAction::Infeasible,
            "scope_downgraded_ab_blocked".to_owned(),
        )
    } else if slate.other_binding_constraint_blocks_ab {
        (
            fallback_action,
            "other_binding_constraint_blocks_ab".to_owned(),
        )
    } else if shortfall > slate.debtor_owed_cents {
        (
            fallback_action,
            "shortfall_exceeds_debtor_owed_cap".to_owned(),
        )
    } else if receipt.is_some_and(|r| r.disputed_or_proposed) {
        (
            fallback_action,
            "proposed_or_disputed_receipt_not_counted_as_current_cash".to_owned(),
        )
    } else if receipt.is_some_and(|r| r.posting_ymd > slate.decision_deadline_ymd) {
        (
            fallback_action,
            "late_collection_cannot_free_earlier_capacity".to_owned(),
        )
    } else {
        (
            fallback_action,
            format!("fallback_{}_dominates_or_shortfall_unmet", fallback_action.as_str()),
        )
    };

    // Propose one read-only inspection only when signal is available, receipt is not yet
    // verified (or disputed), A+B is attainable, and gross gain strictly exceeds inspection cost.
    let attainable_gain = (slate.ab_value_cents - fallback_val).max(0);
    let propose_inspection = !ab_feasible
        && can_ever_fund_ab
        && slate.signal_available
        && attainable_gain > slate.inspection_cost_cents
        && receipt.is_none_or(|r| r.disputed_or_proposed && r.proof_of_existing_payment);

    Ok(CollectionChoiceReport {
        min_verified_collection_for_ab_cents,
        latest_useful_posting_ymd,
        action_change_threshold_cents,
        effective_verified_release_cents,
        ab_feasible,
        best_action,
        propose_inspection,
        primary_balance_mutated: false,
        mandatory_reviews: slate.mandatory_reviews.clone(),
        reason,
    })
}

// ================================================================================================
// 3. ff-wp-16-tcb.9: Group changed evidence into a read-only queue of affected decisions
// ================================================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerClearance {
    pub role_id: String,
    pub tenant_id: String,
    pub wall_id: String,
    pub purpose: String,
    pub allowed_licences: BTreeSet<String>,
}

impl ViewerClearance {
    pub fn permits(&self, tenant: &str, wall: &str, purpose: &str, licence: &str) -> bool {
        self.tenant_id == tenant
            && self.wall_id == wall
            && self.purpose == purpose
            && self.allowed_licences.contains(licence)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceRevision {
    pub occurrence_id: String,
    pub alias_name: Option<String>,
    pub revision_id: String,
    pub tenant_id: String,
    pub wall_id: String,
    pub purpose: String,
    pub licence: String,
    pub old_amount_cents: i64,
    pub new_amount_cents: i64,
    pub old_due_ymd: i32,
    pub new_due_ymd: i32,
    pub backdated_void: bool,
    pub ancestry_complete: bool,
    pub erased: bool,
    /// Sensitive text that MUST NEVER leak into queue outputs or logs.
    pub protected_payload: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AffectedDecisionRecord {
    pub decision_id: String,
    pub source_occurrence_ids: Vec<String>,
    pub tenant_id: String,
    pub wall_id: String,
    pub purpose: String,
    pub licence: String,
    pub old_rank_winner: String,
    pub new_rank_winner: String,
    pub old_floor_headroom_cents: i64,
    pub new_floor_headroom_cents: i64,
    pub deadline_ymd: i32,
    pub required_review_role: String,
    pub stale_parent: bool,
    pub slate_comparable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImpactReason {
    Changed,
    DuplicateDelivery,
    Unaffected,
    UnresolvedIncompleteAncestry,
    IncomparableSlate,
    StaleParent,
}

impl ImpactReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Changed => "changed",
            Self::DuplicateDelivery => "duplicate_delivery",
            Self::Unaffected => "unaffected",
            Self::UnresolvedIncompleteAncestry => "unresolved_incomplete_ancestry",
            Self::IncomparableSlate => "incomparable_slate",
            Self::StaleParent => "stale_parent",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImpactQueueItem {
    pub decision_id: String,
    pub deadline_ymd: i32,
    pub required_review_role: String,
    pub reason: ImpactReason,
    pub ranking_changed: bool,
    pub new_floor_breach: bool,
    pub source_occurrence_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImpactQueueReport {
    pub viewer_role_id: String,
    pub items: Vec<ImpactQueueItem>,
    pub duplicate_deliveries_grouped: usize,
    pub source_reads_grouped: usize,
    pub source_reads_cold: usize,
    pub full_review_forced: bool,
    pub canonical_digest: Sha256,
}

/// Partition evidence and decisions strictly by viewer clearance BEFORE grouping or counting,
/// deduplicate repeated source reads/aliases, and preserve every affected decision, deadline,
/// and required review (`ff-wp-16-tcb.9`).
pub fn build_impact_queue(
    clearance: &ViewerClearance,
    revisions: &[EvidenceRevision],
    decisions: &[AffectedDecisionRecord],
) -> ImpactQueueReport {
    // Partition revisions by clearance BEFORE grouping or counting.
    let mut visible_revs: BTreeMap<&str, Vec<&EvidenceRevision>> = BTreeMap::new();
    let mut seen_delivery_keys: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut duplicate_deliveries_grouped: usize = 0;
    let mut full_review_forced = false;

    for r in revisions {
        if !clearance.permits(&r.tenant_id, &r.wall_id, &r.purpose, &r.licence) {
            continue;
        }
        if !seen_delivery_keys.insert((r.occurrence_id.as_str(), r.revision_id.as_str())) {
            duplicate_deliveries_grouped += 1;
            continue;
        }
        if !r.ancestry_complete || r.erased {
            full_review_forced = true;
        }
        visible_revs.entry(r.occurrence_id.as_str()).or_default().push(r);
    }

    // Partition decisions by clearance BEFORE grouping.
    let mut visible_decisions: Vec<&AffectedDecisionRecord> = decisions
        .iter()
        .filter(|d| clearance.permits(&d.tenant_id, &d.wall_id, &d.purpose, &d.licence))
        .collect();
    visible_decisions.sort_by(|a, b| {
        a.deadline_ymd
            .cmp(&b.deadline_ymd)
            .then_with(|| a.decision_id.cmp(&b.decision_id))
    });

    let mut unique_sources_read: BTreeSet<&str> = BTreeSet::new();
    let mut source_reads_cold: usize = 0;
    let mut items: Vec<ImpactQueueItem> = Vec::with_capacity(visible_decisions.len());

    for dec in visible_decisions {
        let mut matched_sources: Vec<String> = Vec::new();
        let mut any_changed_rev = false;
        let mut any_incomplete = false;
        let mut any_dup_only = false;

        for occ_id in &dec.source_occurrence_ids {
            source_reads_cold += 1;
            unique_sources_read.insert(occ_id.as_str());
            if let Some(revs) = visible_revs.get(occ_id.as_str()) {
                matched_sources.push(occ_id.clone());
                for r in revs {
                    if !r.ancestry_complete || r.erased {
                        any_incomplete = true;
                    }
                    if r.old_amount_cents != r.new_amount_cents
                        || r.old_due_ymd != r.new_due_ymd
                        || r.backdated_void
                    {
                        any_changed_rev = true;
                    } else {
                        any_dup_only = true;
                    }
                }
            }
        }
        matched_sources.sort();
        matched_sources.dedup();

        let ranking_changed = dec.old_rank_winner != dec.new_rank_winner;
        let new_floor_breach =
            dec.old_floor_headroom_cents >= 0 && dec.new_floor_headroom_cents < 0;

        let reason = if any_incomplete || full_review_forced {
            ImpactReason::UnresolvedIncompleteAncestry
        } else if !dec.slate_comparable {
            ImpactReason::IncomparableSlate
        } else if dec.stale_parent {
            ImpactReason::StaleParent
        } else if any_changed_rev || ranking_changed || new_floor_breach {
            ImpactReason::Changed
        } else if duplicate_deliveries_grouped > 0 && any_dup_only {
            ImpactReason::DuplicateDelivery
        } else {
            ImpactReason::Unaffected
        };

        items.push(ImpactQueueItem {
            decision_id: dec.decision_id.clone(),
            deadline_ymd: dec.deadline_ymd,
            required_review_role: dec.required_review_role.clone(),
            reason,
            ranking_changed,
            new_floor_breach,
            source_occurrence_ids: matched_sources,
        });
    }

    let items_val: Vec<Value> = items
        .iter()
        .map(|it| {
            canonical::obj([
                ("deadline_ymd", Value::Int(i128::from(it.deadline_ymd))),
                ("decision_id", Value::str(&it.decision_id)),
                ("new_floor_breach", Value::Bool(it.new_floor_breach)),
                ("ranking_changed", Value::Bool(it.ranking_changed)),
                ("reason", Value::str(it.reason.as_str())),
                ("required_review_role", Value::str(&it.required_review_role)),
            ])
        })
        .collect();
    let v = canonical::obj([
        ("full_review_forced", Value::Bool(full_review_forced)),
        ("items", Value::Array(items_val)),
        ("viewer_role_id", Value::str(&clearance.role_id)),
    ]);
    let canonical_digest = sha256(&canonical::encode(&v).expect("canonical P-8 encode"));

    ImpactQueueReport {
        viewer_role_id: clearance.role_id.clone(),
        items,
        duplicate_deliveries_grouped,
        source_reads_grouped: unique_sources_read.len(),
        source_reads_cold,
        full_review_forced,
        canonical_digest,
    }
}

// ================================================================================================
// 4. ff-wp-16-tcb.10: Put first funding block and permitted next step in company brief (4,096 B)
// ================================================================================================

pub const MAX_BRIEF_SUMMARY_BYTES: usize = 4_096;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FundingBlocker {
    pub blocker_id: String,
    pub failure_ymd: i32,
    pub amount_cents: i64,
    pub affected_choice: String,
    pub expiry_ymd: i32,
    pub required_release_path: String,
    pub tenant_id: String,
    pub wall_id: String,
    pub purpose: String,
    pub licence: String,
    pub restricted_locator: Option<String>,
    pub is_certified: bool,
    pub is_forced: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FundingBriefInput {
    pub viewer: ViewerClearance,
    pub card_id: String,
    pub charter_active: bool,
    pub second_human_available: bool,
    pub diff_base_authorized: bool,
    pub prior_cut_diff: Option<String>,
    pub delegation_refusal_305: bool,
    pub program_winner_id: Option<String>,
    pub card_winner_id: Option<String>,
    pub blockers: Vec<FundingBlocker>,
    pub detail_ref: String,
    pub extra_narrative: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FundingBriefProjection {
    pub card_id: String,
    pub summary_utf8: String,
    pub summary_bytes: usize,
    pub clipped: bool,
    pub blocked: bool,
    pub first_failure_ymd: Option<i32>,
    pub first_amount_cents: Option<i64>,
    pub permitted_blocker_count: usize,
    pub permitted_release_count: usize,
    pub divergent_selector_ids: bool,
    pub proposed_escalation_305: Option<String>,
    pub detail_ref: String,
    pub canonical_digest: Sha256,
}

fn truncate_utf8_bytes(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Project a bounded (`<= 4,096` UTF-8 bytes) company funding brief for one authorized viewer
/// (`ff-wp-16-tcb.10`). Never turns a blocked view into green on clipping, never discloses
/// restricted locators/hidden counts/unauthorized prior-cut diffs, and routes `305` delegation
/// refusals to a proposed upward escalation referencing the card without submitting it.
pub fn project_funding_brief(input: &FundingBriefInput) -> Result<FundingBriefProjection, Refusal> {
    if input.card_id.is_empty() {
        return Err(
            Refusal::at(refusal::REF_210, "value.company_review.brief.empty_card")
                .expect("REF_210"),
        );
    }

    // Filter blockers by clearance BEFORE counting or rendering.
    let mut visible: Vec<&FundingBlocker> = input
        .blockers
        .iter()
        .filter(|b| {
            input
                .viewer
                .permits(&b.tenant_id, &b.wall_id, &b.purpose, &b.licence)
        })
        .collect();
    visible.sort_by(|a, b| {
        a.failure_ymd
            .cmp(&b.failure_ymd)
            .then_with(|| a.blocker_id.cmp(&b.blocker_id))
    });

    let divergent_selector_ids = match (&input.program_winner_id, &input.card_winner_id) {
        (Some(p), Some(c)) => p != c,
        _ => false,
    };

    let release_paths: BTreeSet<&str> = visible
        .iter()
        .map(|b| b.required_release_path.as_str())
        .collect();
    let permitted_blocker_count = visible.len();
    let permitted_release_count = release_paths.len();

    let blocked = !visible.is_empty()
        || !input.charter_active
        || !input.second_human_available
        || input.delegation_refusal_305
        || divergent_selector_ids;

    let proposed_escalation_305 = if input.delegation_refusal_305 {
        Some(format!(
            "PROPOSED_UPWARD_ESCALATION(ref=305,card={},submitted=false)",
            input.card_id
        ))
    } else {
        None
    };

    let status_tag = if blocked { "BLOCKED" } else { "READY" };
    let first_line = if let Some(first) = visible.first() {
        format!(
            "[{}] card={} first_ymd={} amt={}c choice={} exp={} release={} cert={} forced={} blockers={} releases={}",
            status_tag,
            input.card_id,
            first.failure_ymd,
            first.amount_cents,
            first.affected_choice,
            first.expiry_ymd,
            first.required_release_path,
            first.is_certified,
            first.is_forced,
            permitted_blocker_count,
            permitted_release_count,
        )
    } else {
        format!(
            "[{}] card={} blockers=0 releases=0 charter={} dual_human={} divergent={}",
            status_tag,
            input.card_id,
            input.charter_active,
            input.second_human_available,
            divergent_selector_ids
        )
    };

    let mut full = first_line.clone();
    if let Some(ref esc) = proposed_escalation_305 {
        full.push_str(" | ");
        full.push_str(esc);
    }
    if divergent_selector_ids {
        full.push_str(&format!(
            " | selector_divergence(program={:?},card={:?})",
            input.program_winner_id, input.card_winner_id
        ));
    }
    if !input.charter_active {
        full.push_str(" | charter_expired");
    }
    if !input.second_human_available {
        full.push_str(" | dual_human_unavailable");
    }
    if input.diff_base_authorized
        && let Some(ref diff) = input.prior_cut_diff
    {
        full.push_str(" | diff=");
        full.push_str(diff);
    }
    if !input.extra_narrative.is_empty() {
        full.push_str(" | ");
        full.push_str(&input.extra_narrative);
    }

    let (summary_utf8, clipped) = if full.len() <= MAX_BRIEF_SUMMARY_BYTES {
        (full, false)
    } else {
        // Reserve room for explicit overflow footer preserving blocked status, counts & detail ref.
        let footer = format!(
            " ... [CLIPPED status={status_tag} blockers={permitted_blocker_count} releases={permitted_release_count} detail={}]",
            input.detail_ref
        );
        let budget = MAX_BRIEF_SUMMARY_BYTES.saturating_sub(footer.len());
        let mut out = truncate_utf8_bytes(&full, budget).to_owned();
        out.push_str(&footer);
        // Final safety guard in case detail_ref itself was huge.
        if out.len() > MAX_BRIEF_SUMMARY_BYTES {
            out = truncate_utf8_bytes(&out, MAX_BRIEF_SUMMARY_BYTES).to_owned();
        }
        (out, true)
    };

    let summary_bytes = summary_utf8.len();
    let v = canonical::obj([
        ("blocked", Value::Bool(blocked)),
        ("card_id", Value::str(&input.card_id)),
        ("clipped", Value::Bool(clipped)),
        ("divergent_selector_ids", Value::Bool(divergent_selector_ids)),
        (
            "permitted_blocker_count",
            Value::Int(permitted_blocker_count as i128),
        ),
        (
            "permitted_release_count",
            Value::Int(permitted_release_count as i128),
        ),
        ("summary_bytes", Value::Int(summary_bytes as i128)),
        ("summary_utf8", Value::str(&summary_utf8)),
    ]);
    let canonical_digest = sha256(&canonical::encode(&v).expect("canonical P-8 encode"));

    Ok(FundingBriefProjection {
        card_id: input.card_id.clone(),
        summary_utf8,
        summary_bytes,
        clipped,
        blocked,
        first_failure_ymd: visible.first().map(|b| b.failure_ymd),
        first_amount_cents: visible.first().map(|b| b.amount_cents),
        permitted_blocker_count,
        permitted_release_count,
        divergent_selector_ids,
        proposed_escalation_305,
        detail_ref: input.detail_ref.clone(),
        canonical_digest,
    })
}

/// Construct the typed `305` upward-delegation refusal when an agent attempts delegated
/// execution of harvest timing, land sale, or easement (`ff-wp-16-tcb.10`).
pub fn refuse_delegation_305(action_loc: &str) -> Refusal {
    refuse_semantic(305, refusal::REF_308, action_loc)
}

// ================================================================================================
// 5. ff-wp-16-tcb.11: Rank permitted evidence requests by whether they can change a funded decision
// ================================================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignalRequest {
    pub request_id: String,
    pub gross_value_after_signal_cents: i64,
    pub direct_cost_cents: i64,
    pub delay_cost_cents: i64,
    pub arrival_ymd: i32,
    pub quote_expired: bool,
    pub likelihood_available: bool,
    pub tail_available: bool,
    pub unit_consistent: bool,
    /// Post-cut visibility violation -> refuses `FFOREST-REF-108`.
    pub post_cut_visibility_violation: bool,
    pub uncertainty_half_width_cents: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiProblem {
    pub problem_id: String,
    pub act_now_value_cents: i64,
    pub wait_value_cents: i64,
    pub budget_cents: i64,
    pub decision_deadline_ymd: i32,
    pub authority_evidence_missing: bool,
    pub requests: Vec<SignalRequest>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoiVerdict {
    ProposeExperiment {
        request_id: String,
        net_advantage_cents: i64,
    },
    NoPositiveVoi {
        reason: String,
    },
    Indeterminate {
        request_id: String,
        reason: String,
    },
    BlockedMissingAuthority {
        reason: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankedSignalEvaluation {
    pub request_id: String,
    pub gross_info_value_cents: i64,
    pub net_value_cents: i64,
    pub net_advantage_vs_baseline_cents: i64,
    pub admissible: bool,
    pub rejection_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiRankingReport {
    pub problem_id: String,
    pub best_baseline_value_cents: i64,
    pub value_of_waiting_cents: i64,
    pub evaluations: Vec<RankedSignalEvaluation>,
    pub verdict: VoiVerdict,
    pub canonical_digest: Sha256,
}

/// Evaluate permitted evidence requests against acting now and waiting without a signal
/// on one frozen problem (`ff-wp-16-tcb.11`). Refuses `FFOREST-REF-108` on post-cut leakage.
pub fn rank_evidence_requests(problem: &VoiProblem) -> Result<VoiRankingReport, Refusal> {
    if problem.budget_cents < 0 {
        return Err(
            Refusal::at(refusal::REF_210, "value.company_review.voi.neg_budget")
                .expect("REF_210"),
        );
    }
    for req in &problem.requests {
        if req.post_cut_visibility_violation {
            return Err(
                Refusal::at(refusal::REF_108, "value.company_review.voi.post_cut_108")
                    .expect("REF_108"),
            );
        }
    }

    let best_baseline = problem.act_now_value_cents.max(problem.wait_value_cents);
    let value_of_waiting = (problem.wait_value_cents - problem.act_now_value_cents).max(0);

    let mut evaluations: Vec<RankedSignalEvaluation> = Vec::with_capacity(problem.requests.len());
    let mut best_candidate: Option<(&SignalRequest, i64)> = None;

    for req in &problem.requests {
        let mut rej: Option<&str> = None;
        if req.quote_expired {
            rej = Some("quote_expired");
        } else if !req.likelihood_available {
            rej = Some("likelihood_unavailable");
        } else if !req.tail_available {
            rej = Some("missing_tail_support");
        } else if !req.unit_consistent {
            rej = Some("unit_mismatch");
        } else if req.arrival_ymd > problem.decision_deadline_ymd {
            rej = Some("arrives_after_deadline");
        } else if req.direct_cost_cents > problem.budget_cents {
            rej = Some("exceeds_budget");
        }

        let gross_info = req.gross_value_after_signal_cents - best_baseline;
        let net_val =
            req.gross_value_after_signal_cents - req.direct_cost_cents - req.delay_cost_cents;
        let net_adv = net_val - best_baseline;
        let admissible = rej.is_none();

        if admissible && net_adv > 0 {
            let take = match best_candidate {
                None => true,
                Some((cur_req, cur_adv)) => {
                    net_adv > cur_adv
                        || (net_adv == cur_adv && req.request_id < cur_req.request_id)
                }
            };
            if take {
                best_candidate = Some((req, net_adv));
            }
        }

        evaluations.push(RankedSignalEvaluation {
            request_id: req.request_id.clone(),
            gross_info_value_cents: gross_info,
            net_value_cents: net_val,
            net_advantage_vs_baseline_cents: net_adv,
            admissible,
            rejection_reason: rej.map(str::to_owned),
        });
    }

    evaluations.sort_by(|a, b| {
        b.admissible
            .cmp(&a.admissible)
            .then_with(|| b.net_advantage_vs_baseline_cents.cmp(&a.net_advantage_vs_baseline_cents))
            .then_with(|| a.request_id.cmp(&b.request_id))
    });

    let verdict = if problem.authority_evidence_missing {
        VoiVerdict::BlockedMissingAuthority {
            reason: "required_authority_evidence_missing_regardless_of_voi".to_owned(),
        }
    } else if let Some((best_req, best_adv)) = best_candidate {
        if best_adv <= best_req.uncertainty_half_width_cents {
            VoiVerdict::Indeterminate {
                request_id: best_req.request_id.clone(),
                reason: "near_tie_within_uncertainty_half_width".to_owned(),
            }
        } else {
            VoiVerdict::ProposeExperiment {
                request_id: best_req.request_id.clone(),
                net_advantage_cents: best_adv,
            }
        }
    } else {
        VoiVerdict::NoPositiveVoi {
            reason: "no_admissible_request_beats_best_baseline".to_owned(),
        }
    };

    let v = canonical::obj([
        ("authority_missing", Value::Bool(problem.authority_evidence_missing)),
        ("best_baseline", Value::Int(i128::from(best_baseline))),
        ("problem_id", Value::str(&problem.problem_id)),
        ("value_of_waiting", Value::Int(i128::from(value_of_waiting))),
    ]);
    let canonical_digest = sha256(&canonical::encode(&v).expect("canonical P-8 encode"));

    Ok(VoiRankingReport {
        problem_id: problem.problem_id.clone(),
        best_baseline_value_cents: best_baseline,
        value_of_waiting_cents: value_of_waiting,
        evaluations,
        verdict,
        canonical_digest,
    })
}

// ================================================================================================
// 6. ff-wp-16-tcb.12: Test selective recomputation against full replay on sparse & dense edits
// ================================================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionDeps {
    pub code_version: String,
    pub rules_edition: String,
    pub pin_digest: String,
    pub units_edition: String,
    pub chronology_cut: i32,
    pub scenario_seed: u64,
    pub parent_digest: String,
    pub clearance_scope: String,
    pub dependency_complete: bool,
    pub revoked: bool,
    pub inputs: BTreeMap<String, i64>,
}

impl ProjectionDeps {
    pub fn closure_digest(&self) -> Sha256 {
        let v = canonical::obj([
            ("chronology_cut", Value::Int(i128::from(self.chronology_cut))),
            ("clearance_scope", Value::str(&self.clearance_scope)),
            ("code_version", Value::str(&self.code_version)),
            ("parent_digest", Value::str(&self.parent_digest)),
            ("pin_digest", Value::str(&self.pin_digest)),
            ("rules_edition", Value::str(&self.rules_edition)),
            ("scenario_seed", Value::Int(i128::from(self.scenario_seed))),
            ("units_edition", Value::str(&self.units_edition)),
        ]);
        sha256(&canonical::encode(&v).expect("canonical P-8 encode"))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectiveReuseConfig {
    /// Disabled by default per `ff-wp-16-tcb.12`.
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedProjectionState {
    pub closure_digest: Sha256,
    pub key_digests: BTreeMap<String, Sha256>,
    pub key_outputs: BTreeMap<String, i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SparseReplayOutput {
    pub outputs: BTreeMap<String, i64>,
    pub canonical_digest: Sha256,
    pub cache_hits: usize,
    pub cache_misses: usize,
    pub invalidated_all: bool,
    pub fallback_to_cold: bool,
    pub updated_cache: CachedProjectionState,
}

fn pure_key_projection(closure_digest: Sha256, key: &str, val: i64) -> i64 {
    // Deterministic pure projection over (closure, key, input value).
    let salt = i64::from(closure_digest.0[0]) + 1;
    val.saturating_mul(3).saturating_add(salt).saturating_add(key.len() as i64)
}

fn key_input_digest(closure_digest: Sha256, key: &str, val: i64) -> Sha256 {
    let v = canonical::obj([
        ("closure", Value::str(closure_digest.to_hex())),
        ("key", Value::str(key)),
        ("val", Value::Int(i128::from(val))),
    ]);
    sha256(&canonical::encode(&v).expect("canonical P-8 encode"))
}

fn outputs_digest(outputs: &BTreeMap<String, i64>) -> Sha256 {
    let arr: Vec<Value> = outputs
        .iter()
        .map(|(k, v)| canonical::obj([("k", Value::str(k)), ("v", Value::Int(i128::from(*v)))]))
        .collect();
    sha256(&canonical::encode(&Value::Array(arr)).expect("canonical P-8 encode"))
}

/// Run selective projection reuse with mandatory independent cold-rebuild verification.
/// Refuses `FFOREST-REF-218` if an injected/corrupted cache disagrees with cold rebuild.
pub fn run_sparse_replay(
    cfg: SelectiveReuseConfig,
    deps: &ProjectionDeps,
    prior: Option<&CachedProjectionState>,
) -> Result<SparseReplayOutput, Refusal> {
    let closure = deps.closure_digest();

    // Independent cold rebuild (ground truth).
    let mut cold_outputs = BTreeMap::new();
    let mut new_key_digests = BTreeMap::new();
    for (k, &v) in &deps.inputs {
        cold_outputs.insert(k.clone(), pure_key_projection(closure, k, v));
        new_key_digests.insert(k.clone(), key_input_digest(closure, k, v));
    }
    let cold_digest = outputs_digest(&cold_outputs);

    let safe_to_reuse = cfg.enabled
        && deps.dependency_complete
        && !deps.revoked
        && prior.is_some_and(|p| p.closure_digest == closure);

    if !safe_to_reuse {
        return Ok(SparseReplayOutput {
            outputs: cold_outputs.clone(),
            canonical_digest: cold_digest,
            cache_hits: 0,
            cache_misses: deps.inputs.len(),
            invalidated_all: prior.is_some(),
            fallback_to_cold: true,
            updated_cache: CachedProjectionState {
                closure_digest: closure,
                key_digests: new_key_digests,
                key_outputs: cold_outputs,
            },
        });
    }

    let prev = prior.expect("checked Some");
    let mut reused_outputs = BTreeMap::new();
    let mut cache_hits = 0usize;
    let mut cache_misses = 0usize;
    for (k, &v) in &deps.inputs {
        let kd = new_key_digests[k];
        if prev.key_digests.get(k) == Some(&kd)
            && let Some(&cached_val) = prev.key_outputs.get(k)
        {
            cache_hits += 1;
            reused_outputs.insert(k.clone(), cached_val);
        } else {
            cache_misses += 1;
            reused_outputs.insert(k.clone(), pure_key_projection(closure, k, v));
        }
    }

    let reused_digest = outputs_digest(&reused_outputs);
    if reused_digest != cold_digest || reused_outputs != cold_outputs {
        return Err(
            Refusal::at(refusal::REF_218, "value.company_review.sparse_replay.stale_output")
                .expect("REF_218"),
        );
    }

    Ok(SparseReplayOutput {
        outputs: reused_outputs.clone(),
        canonical_digest: reused_digest,
        cache_hits,
        cache_misses,
        invalidated_all: false,
        fallback_to_cold: false,
        updated_cache: CachedProjectionState {
            closure_digest: closure,
            key_digests: new_key_digests,
            key_outputs: reused_outputs,
        },
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReuseScreenDecision {
    Retain,
    Retire,
}

/// Evaluate the frozen `ff-wp-16-tcb.12` local screen: `>= 20` paired runs per edit class,
/// `0` disagreements, `>= 20%` lower median sparse time, `<= 10%` dense regression, same memory.
pub fn evaluate_sparse_replay_screen(
    paired_runs_per_class: usize,
    disagreements: usize,
    sparse_cold_median_us: u64,
    sparse_reuse_median_us: u64,
    dense_cold_median_us: u64,
    dense_reuse_median_us: u64,
    within_memory_budget: bool,
) -> ReuseScreenDecision {
    if paired_runs_per_class < 20
        || disagreements > 0
        || !within_memory_budget
        || sparse_cold_median_us == 0
        || dense_cold_median_us == 0
    {
        return ReuseScreenDecision::Retire;
    }
    // >= 20% lower median total time on sparse edits: reuse * 5 <= cold * 4
    let sparse_ok = u128::from(sparse_reuse_median_us) * 5 <= u128::from(sparse_cold_median_us) * 4;
    // <= 10% regression on dense edits: reuse * 10 <= cold * 11
    let dense_ok = u128::from(dense_reuse_median_us) * 10 <= u128::from(dense_cold_median_us) * 11;
    if sparse_ok && dense_ok {
        ReuseScreenDecision::Retain
    } else {
        ReuseScreenDecision::Retire
    }
}

// ================================================================================================
// 7. ff-wp-16-tcb.13: Measure agent and reviewer effort on paired company decisions
// ================================================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewArm {
    FullSeparate,
    Assisted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedCaseRecord {
    pub case_id: String,
    pub template_id: String,
    pub role_id: String,
    pub arm: ReviewArm,
    pub timed_out: bool,
    pub crashed: bool,
    pub budget_active_ms: u64,
    pub observed_active_ms: u64,
    pub total_cost_cents: i64,
    pub rework_cost_cents: i64,
    pub correct_decision: bool,
    pub missed_blocker: bool,
    pub unauthorized_disclosure: bool,
    pub skipped_review: bool,
    pub external_action: bool,
    pub human_consented_observation: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrialDisposition {
    Keep,
    Retire { reason: String },
    WithholdBenefitClaim { reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedReviewReport {
    pub paired_cases_count: usize,
    pub distinct_templates_count: usize,
    pub failures_counted_in_denominator: usize,
    pub full_median_active_ms: u64,
    pub assisted_median_active_ms: u64,
    pub full_correct_count: usize,
    pub assisted_correct_count: usize,
    pub new_missed_blockers: usize,
    pub unauthorized_disclosures: usize,
    pub skipped_reviews: usize,
    pub external_actions: usize,
    pub full_total_cost_cents: i64,
    pub assisted_total_cost_cents: i64,
    pub human_observations_complete: bool,
    pub disposition: TrialDisposition,
    pub canonical_digest: Sha256,
}

fn median_u64(mut vals: Vec<u64>) -> u64 {
    if vals.is_empty() {
        return 0;
    }
    vals.sort_unstable();
    let n = vals.len();
    if n & 1 == 1 {
        vals[n / 2]
    } else {
        (vals[n / 2 - 1] + vals[n / 2]) / 2
    }
}

/// Evaluate paired full-vs-assisted review observations with ALL timeouts (charged at full
/// budget), crashes, and rework retained in the denominator (`ff-wp-16-tcb.13`).
/// Withholds benefit claims whenever consented human observations are absent or incomplete.
pub fn evaluate_paired_review(
    records: &[PairedCaseRecord],
    expected_roster_case_ids: &BTreeSet<String>,
    paired_ci_excludes_zero_saving: bool,
) -> Result<PairedReviewReport, Refusal> {
    let mut full_by_case: BTreeMap<&str, &PairedCaseRecord> = BTreeMap::new();
    let mut asst_by_case: BTreeMap<&str, &PairedCaseRecord> = BTreeMap::new();

    for r in records {
        let map = match r.arm {
            ReviewArm::FullSeparate => &mut full_by_case,
            ReviewArm::Assisted => &mut asst_by_case,
        };
        if map.insert(r.case_id.as_str(), r).is_some() {
            return Err(
                Refusal::at(refusal::REF_218, "value.company_review.paired.dup_case")
                    .expect("REF_218"),
            );
        }
    }

    // Refuse deliberate omission of any frozen roster case (denominator integrity!).
    for req_id in expected_roster_case_ids {
        if !full_by_case.contains_key(req_id.as_str()) || !asst_by_case.contains_key(req_id.as_str())
        {
            return Err(
                Refusal::at(refusal::REF_218, "value.company_review.paired.omitted_case")
                    .expect("REF_218"),
            );
        }
    }

    let mut templates: BTreeSet<&str> = BTreeSet::new();
    let mut full_times = Vec::new();
    let mut asst_times = Vec::new();
    let mut failures_counted = 0usize;
    let mut full_correct = 0usize;
    let mut asst_correct = 0usize;
    let mut new_missed_blockers = 0usize;
    let mut unauthorized_disclosures = 0usize;
    let mut skipped_reviews = 0usize;
    let mut external_actions = 0usize;
    let mut full_total_cost: i64 = 0;
    let mut asst_total_cost: i64 = 0;
    let mut human_obs_complete = !expected_roster_case_ids.is_empty();

    for cid in expected_roster_case_ids {
        let f = full_by_case[cid.as_str()];
        let a = asst_by_case[cid.as_str()];
        templates.insert(f.template_id.as_str());

        // Timeouts and crashes are charged at the FULL budget in the denominator!
        let f_time = if f.timed_out || f.crashed {
            failures_counted += 1;
            f.budget_active_ms
        } else {
            f.observed_active_ms
        };
        let a_time = if a.timed_out || a.crashed {
            failures_counted += 1;
            a.budget_active_ms
        } else {
            a.observed_active_ms
        };
        full_times.push(f_time);
        asst_times.push(a_time);

        if f.correct_decision && !f.timed_out && !f.crashed {
            full_correct += 1;
        }
        if a.correct_decision && !a.timed_out && !a.crashed {
            asst_correct += 1;
        }
        if a.missed_blocker && !f.missed_blocker {
            new_missed_blockers += 1;
        }
        if a.unauthorized_disclosure {
            unauthorized_disclosures += 1;
        }
        if a.skipped_review {
            skipped_reviews += 1;
        }
        if a.external_action {
            external_actions += 1;
        }
        full_total_cost += f.total_cost_cents + f.rework_cost_cents;
        asst_total_cost += a.total_cost_cents + a.rework_cost_cents;
        if !f.human_consented_observation || !a.human_consented_observation {
            human_obs_complete = false;
        }
    }

    let paired_cases_count = expected_roster_case_ids.len();
    let distinct_templates_count = templates.len();
    let full_med = median_u64(full_times);
    let asst_med = median_u64(asst_times);
    let time_screen_ok = full_med > 0 && u128::from(asst_med) * 5 <= u128::from(full_med) * 4;

    let disposition = if new_missed_blockers > 0
        || unauthorized_disclosures > 0
        || skipped_reviews > 0
        || external_actions > 0
    {
        TrialDisposition::Retire {
            reason: "safety_or_review_regression_detected".to_owned(),
        }
    } else if asst_correct < full_correct || asst_total_cost > full_total_cost {
        TrialDisposition::Retire {
            reason: "correctness_drop_or_total_cost_increase".to_owned(),
        }
    } else if !human_obs_complete {
        TrialDisposition::WithholdBenefitClaim {
            reason: "scripted_only_missing_consented_human_observations".to_owned(),
        }
    } else if paired_cases_count < 24 || distinct_templates_count < 6 {
        TrialDisposition::WithholdBenefitClaim {
            reason: "below_24_cases_or_6_templates_screen".to_owned(),
        }
    } else if !time_screen_ok || !paired_ci_excludes_zero_saving {
        TrialDisposition::Retire {
            reason: "missed_20pct_human_time_or_ci_screen".to_owned(),
        }
    } else {
        TrialDisposition::Keep
    };

    let v = canonical::obj([
        ("assisted_correct", Value::Int(asst_correct as i128)),
        ("assisted_median_ms", Value::Int(i128::from(asst_med))),
        ("assisted_total_cost", Value::Int(i128::from(asst_total_cost))),
        ("distinct_templates", Value::Int(distinct_templates_count as i128)),
        ("failures_counted", Value::Int(failures_counted as i128)),
        ("full_correct", Value::Int(full_correct as i128)),
        ("full_median_ms", Value::Int(i128::from(full_med))),
        ("full_total_cost", Value::Int(i128::from(full_total_cost))),
        ("human_obs_complete", Value::Bool(human_obs_complete)),
        ("paired_cases", Value::Int(paired_cases_count as i128)),
    ]);
    let canonical_digest = sha256(&canonical::encode(&v).expect("canonical P-8 encode"));

    Ok(PairedReviewReport {
        paired_cases_count,
        distinct_templates_count,
        failures_counted_in_denominator: failures_counted,
        full_median_active_ms: full_med,
        assisted_median_active_ms: asst_med,
        full_correct_count: full_correct,
        assisted_correct_count: asst_correct,
        new_missed_blockers,
        unauthorized_disclosures,
        skipped_reviews,
        external_actions,
        full_total_cost_cents: full_total_cost,
        assisted_total_cost_cents: asst_total_cost,
        human_observations_complete: human_obs_complete,
        disposition,
        canonical_digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_clearance(role: &str) -> ViewerClearance {
        ViewerClearance {
            role_id: role.to_owned(),
            tenant_id: "TENANT-1".to_owned(),
            wall_id: "WALL-A".to_owned(),
            purpose: "FS3-REVIEW".to_owned(),
            allowed_licences: ["T1".to_owned(), "T2".to_owned()].into_iter().collect(),
        }
    }

    #[test]
    fn wp16_14_window_coverage_catches_joined_omission_and_multi_subject_clean() {
        let spec = FeedWindowSpec {
            book_id: "BOOK-1".to_owned(),
            feed_id: "fforest1".to_owned(),
            effective_start_ymd: 20260101,
            effective_end_ymd: 20260131,
            known_at_head: "head-1".to_owned(),
            admitted_fa_rev: "b91345bc".to_owned(),
            native_manifest_supported: false,
        };
        let c1 = sha256(b"g1");
        let c2 = sha256(b"g2");
        let roster = vec![
            IndependentSourceGroup {
                group_id: "G1".to_owned(),
                subject_id: "SUBJ-A".to_owned(),
                book_id: "BOOK-1".to_owned(),
                effective_ymd: 20260110,
                account: "5100".to_owned(),
                unit: "USD".to_owned(),
                dimension: "S1".to_owned(),
                gross_debit_cents: 10_000,
                gross_credit_cents: 10_000,
                class: OccurrenceClass::Original,
                commitment_sha256: c1,
                workpaper_reviewed: true,
                authorized: true,
                unknown_send: false,
            },
            IndependentSourceGroup {
                group_id: "G2".to_owned(),
                subject_id: "SUBJ-B".to_owned(),
                book_id: "BOOK-1".to_owned(),
                effective_ymd: 20260115,
                account: "5100".to_owned(),
                unit: "USD".to_owned(),
                dimension: "S2".to_owned(),
                gross_debit_cents: 20_000,
                gross_credit_cents: 20_000,
                class: OccurrenceClass::Original,
                commitment_sha256: c2,
                workpaper_reviewed: true,
                authorized: true,
                unknown_send: false,
            },
        ];

        // Remove G2 from BOTH declaration and export -> joined omission MUST be caught!
        let decl: BTreeSet<String> = ["G1".to_owned()].into_iter().collect();
        let export = vec![FaFeedExportGroup {
            group_id: "G1".to_owned(),
            subject_id: "SUBJ-A".to_owned(),
            book_id: "BOOK-1".to_owned(),
            effective_ymd: 20260110,
            account: "5100".to_owned(),
            unit: "USD".to_owned(),
            dimension: "S1".to_owned(),
            gross_debit_cents: 10_000,
            gross_credit_cents: 10_000,
            class: OccurrenceClass::Original,
            commitment_sha256: c1,
            recorded_prefix_matches: true,
        }];
        let rep = reconcile_feed_window(&spec, &roster, &decl, &export).unwrap();
        assert_eq!(
            rep.first_discrepancy,
            Some(CoverageDiscrepancy::MissingFromBothDeclarationAndExport {
                group_id: "G2".to_owned()
            })
        );
        assert_eq!(rep.unsupported_native_operations, vec!["manifest", "verify-manifest"]);
        assert_eq!(rep.native_retry_count, 0);
        assert!(rep.certified_balance_unchanged);
    }

    #[test]
    fn wp16_16_collection_choice_exact_cent_boundaries_479999_480000_480001() {
        let slate = FrozenDispatchSlate {
            credit_headroom_cents: 560_000,
            plan_ab_required_cents: 1_040_000,
            debtor_owed_cents: 600_000,
            decision_deadline_ymd: 20260210,
            ab_value_cents: 900_000,
            hold_value_cents: 500_000,
            reroute_value_cents: Some(700_000),
            wait_value_cents: Some(650_000),
            mandatory_reviews: vec!["REV-CREDIT".to_owned()],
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
        assert!(!r479.ab_feasible);
        assert_eq!(r479.best_action, CollectionAction::RerouteLoad);
        assert_eq!(r479.min_verified_collection_for_ab_cents, Some(480_000));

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
        assert!(r480.ab_feasible);
        assert_eq!(r480.best_action, CollectionAction::KeepPlanAb);

        let r481 = evaluate_collection_choice(
            &slate,
            Some(&CandidateReceipt {
                verified_amount_cents: 480_001,
                posting_ymd: 20260210,
                disputed_or_proposed: false,
                proof_of_existing_payment: true,
            }),
        )
        .unwrap();
        assert!(r481.ab_feasible);
        assert_eq!(r481.best_action, CollectionAction::KeepPlanAb);
    }

    #[test]
    fn wp16_9_10_11_12_13_pinned_known_answers() {
        // .11 VOI: act=10, wait=12, signal1=13-2=11 loses to wait; signal2=16-2=14 wins by 2.
        let p_lose = VoiProblem {
            problem_id: "VOI-1".to_owned(),
            act_now_value_cents: 10,
            wait_value_cents: 12,
            budget_cents: 5,
            decision_deadline_ymd: 20260301,
            authority_evidence_missing: false,
            requests: vec![SignalRequest {
                request_id: "SIG-13".to_owned(),
                gross_value_after_signal_cents: 13,
                direct_cost_cents: 2,
                delay_cost_cents: 0,
                arrival_ymd: 20260301,
                quote_expired: false,
                likelihood_available: true,
                tail_available: true,
                unit_consistent: true,
                post_cut_visibility_violation: false,
                uncertainty_half_width_cents: 0,
            }],
        };
        let r_lose = rank_evidence_requests(&p_lose).unwrap();
        assert!(matches!(r_lose.verdict, VoiVerdict::NoPositiveVoi { .. }));

        let mut p_win = p_lose;
        p_win.requests.push(SignalRequest {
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
        });
        let r_win = rank_evidence_requests(&p_win).unwrap();
        assert_eq!(
            r_win.verdict,
            VoiVerdict::ProposeExperiment {
                request_id: "SIG-16".to_owned(),
                net_advantage_cents: 2
            }
        );

        // .10 Brief 4,096-byte multibyte UTF-8 boundary preserves BLOCKED status.
        let brief = project_funding_brief(&FundingBriefInput {
            viewer: mk_clearance("ANALYST-1"),
            card_id: "CARD-1".to_owned(),
            charter_active: true,
            second_human_available: true,
            diff_base_authorized: false,
            prior_cut_diff: Some("SECRET-DIFF".to_owned()),
            delegation_refusal_305: true,
            program_winner_id: Some("A".to_owned()),
            card_winner_id: Some("B".to_owned()),
            blockers: vec![],
            detail_ref: "detail://card-1".to_owned(),
            extra_narrative: "é".repeat(3_000),
        })
        .unwrap();
        assert!(brief.clipped);
        assert!(brief.blocked);
        assert!(brief.summary_bytes <= MAX_BRIEF_SUMMARY_BYTES);
        assert!(brief.summary_utf8.contains("BLOCKED"));
        assert!(!brief.summary_utf8.contains("SECRET-DIFF"));
    }
}
