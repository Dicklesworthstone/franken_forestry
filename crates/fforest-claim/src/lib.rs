#![forbid(unsafe_code)]
//! Pure epistemic kernels: immutable content-addressed claims, FMT-CLAIM-1/2
//! binary codecs, evidence meets, typed intervals, state assessment,
//! contract calibration inheritance, and exact negative-survey inference.
//!
//! No operation reads a ledger, a clock, files, network, environment or
//! external randomness, or certifies an input.
pub mod absence;
pub mod claim;
pub mod measurand;
pub mod uu;

pub use claim::{Claim, ClaimCard, ClaimDraft, EpistemicStatus, EvidenceClass, TransformCap};
pub use uu::UuTerm;
