//! Data-only unknown-unknown term declarations (§7.4, BD-044; B3D-WP-01a-40, -47).
//!
//! All constructor checks, flip-margin rules, catch-all floor enforcement, and
//! the FMT-REFCLASS-1 registry belong to BD-048. Every variant here is data-only
//! with its FMT-CLAIM-2 declaration-order tag.

use fforest_core::ids::{JustificationId, RefClassId};
use fforest_core::units::{FlipMargin, Ratio};

/// Unknown-unknown accounting term (plan §7.4, data-only in BD-044).
///
/// Declaration-order FMT-CLAIM-2 tags:
/// - `0`: `RefClass`
/// - `1`: `CatchAll`
/// - `2`: `FlipMargin`
/// - `3`: `NotDecisionRelevant`
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UuTerm {
    RefClass { class: RefClassId, eps: Ratio },
    CatchAll { h0: Ratio },
    FlipMargin(FlipMargin),
    NotDecisionRelevant { why: JustificationId },
}
