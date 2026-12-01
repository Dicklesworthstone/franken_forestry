//! Shared world identity and sealed commitments (§28.2).
//!
//! These are pure identity DTOs. Authority verification and effect release
//! remain owned by their corresponding admission boundaries.
pub use crate::data_contract::{BanReason, IsolationBoundary, LicenceTier, LicenceTierKey};
pub use crate::ids::{ClassCommitment, TruthCommitment, WorldKind};
