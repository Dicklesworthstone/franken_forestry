#![forbid(unsafe_code)]
//! Pure epistemic kernels: evidence meets, typed intervals, state assessment,
//! contract calibration inheritance and exact negative-survey inference.
//!
//! These are composable parts of §7, not a complete Claim/FMT-CLAIM-2 store.
//! No operation reads a ledger, a clock or external data, or certifies an input.
pub mod absence;
pub mod claim;
pub mod measurand;

pub use claim::EvidenceClass;
