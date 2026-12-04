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
pub mod guards;
pub mod measurand;
pub mod units_json;
pub mod uu;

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
pub use guards::{DecisionUse, check_uu, check_uu_with_verbs};
pub use units_json::{
    CalendarShowRef, CardSupportFilter, units_calendar_show_json, units_cards_json,
    units_money_rate_show_json, units_money_show_json, units_show_json, units_time_show_json,
};
pub use uu::{
    FloorTable, RefClassLoadError, RefClassRegistry, RefClassRow, UuFloorRow, UuTerm,
    catch_all_debit, refclass_list_json, refclass_show_json,
};
