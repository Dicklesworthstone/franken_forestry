#![forbid(unsafe_code)]
//! Pure epistemic kernels: immutable content-addressed claims, FMT-CLAIM-1/2
//! binary codecs, evidence meets, typed intervals, state assessment,
//! contract calibration inheritance, and exact negative-survey inference.
//!
//! No operation reads a ledger, a clock, files, network, environment or
//! external randomness, or certifies an input.
pub mod absence;
pub mod claim;
pub mod derive;
pub mod envelope_summary;
pub mod guards;
pub mod measurand;
pub mod read;
pub mod robust;
pub mod units_json;
pub mod uu;

#[cfg(test)]
mod gate_claim_01;

pub use claim::{
    AssessAt, AssessEvidence, Authority, CalibEvidenceKind, CalibrationEvidence, CalibrationFlag,
    Claim, ClaimAssessment, ClaimCard, ClaimDraft, Color, EpistemicStatus, EvidenceClass,
    KnowledgeState, MapOutcome, MapRequest, NotCalibReason, StateFacts, TransformCap,
    VerifiedHumanAct, assess, claim_scope, map, map_edition, map_registered, map_request,
    map_with_context, units_map_json, units_map_request_json,
};
pub use derive::{
    AssessmentContext, DeriveInput, DeriveSpec, Derived, DesignKind, IdentificationFallback,
    Transform, TransformKind, VerbScope, check_ensemble_join, check_world_join, derive,
};
pub use envelope_summary::{
    CalCertScope, CalibKind, CeilingId, DISCLAIMER, EpistemicFold, FLAG_KEYS, FamilyKind,
    FoldInputs, NoClaimAllowlist, NoClaimFlags, NoClaimPhrase, NoClaimTemplate, NonDecisionReason,
    QuarantinedFlagViolation, SealerState, SystemText, TextSegment, UuKind, check_received_flags,
    check_received_flags_quarantined, claim_required_cal_scope, lint_template, lint_text,
    summarize, summarize_checked, summarize_for_scope,
};
pub use guards::{
    AncestorRoots, AoaSource, AoaVerdict, ClaimUse, ConflictVerdict, DecisionUse, DocDigest,
    JointErrorLaw, NORMAL_Z_95, Rendered, SourceSelection, WorldRoster, check_aoa,
    check_independence, check_uu, check_uu_with_verbs, check_world, collect_value_selection_roots,
    gaussian_false_conflict_rate, is_absolute_probability, joint_difference, normal_two_sided_p,
    parse_world_id, render_value, require_number,
};
pub use read::{
    View, claim_absence_json, claim_refclass_list_json, claim_refclass_show_json, claim_show_json,
    claim_support_check_json, claim_support_show_json, parse_view_flag,
};
pub use robust::{
    AffineTerm, AffineTotal, BoundingCase, CheckedProof, ContrastProvenanceInputs, ContrastRequest,
    CoverBox, DecisionRobustness, EndpointChoice, ExactBoxInterval, ExpressionTerm,
    FMT_ROBUST_1_DOMAIN, FMT_ROBUST_1_EXPRESSION_DOMAIN, FMT_ROBUST_1_JOINT_DOMAIN,
    FMT_ROBUST_1_PROOF_DOMAIN, FiniteMember, JointBoxDomain, NormalizedContrast,
    NormalizedExpression, Preferred, RobustnessOutcome, VerifiedRobustness, bound_contrast,
    bound_contrast_finite, bound_contrast_over_boxes, claim_finite_enclosure, compute_box_proof,
    derive_contrast_claim, normalize_contrast, verify_robustness, verify_robustness_bytes,
};
pub use units_json::{
    CalendarShowRef, CardSupportFilter, units_calendar_show_json, units_cards_json,
    units_money_rate_show_json, units_money_show_json, units_show_json, units_time_show_json,
};
pub use uu::{
    FloorTable, RefClassLoadError, RefClassRegistry, RefClassRow, UuFloorRow, UuTerm,
    catch_all_debit, refclass_list_json, refclass_show_json,
};
