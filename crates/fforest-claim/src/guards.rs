//! Claim-level epistemic guards (§7.5).
//!
//! Currently houses `G-UU` (`guards::uu`, BD-048, FFOREST-REF-490).

pub mod uu;
#[cfg(test)]
pub mod uu_props;

pub use uu::{DecisionUse, check_uu, check_uu_with_verbs};
