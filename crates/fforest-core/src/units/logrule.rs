//! Pure S0 log-rule renderer status and fail-closed `OPEN-UNIT-1` boundary
//! (§8.4, §8.7, BD-036; B3D-WP-01a-06, -28, -29, -33, -34).
//!
//! Under `OPEN-UNIT-1` Branch B (`default governs (not decided)`), no log-rule
//! table is pinned: [`renderer_status`] returns [`RendererStatus::Unpinned`] for
//! every label-only or unpinned edition, and [`render`] refuses
//! `FFOREST-REF-109` (`UnregisteredConversion`, exit 3) without attempting any
//! arithmetic. The App. D.11 Doyle formula `BF = (D − 4)²·L/16` is a
//! cross-check only and is never enabled as a renderer known answer unless
//! owner `§33` pins it as the table.

use super::{ExactQty, LogRule, LogScaleBoardFeet, MerchSpecId, RuleEditionId, UnitRegistry};
use crate::ids::Sha256;
use crate::refusal::{REF_106, REF_109, Refusal};

/// Small-end log diameter (inches) and length (feet) (§D.11 `D`, `L`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LogDims {
    pub small_end_diameter_in: ExactQty,
    pub length_ft: ExactQty,
}

/// Pin state of a `[[rule_edition]]` row in `UnitRegistry` (B3D-WP-01a-28, -33).
///
/// An edition is [`RendererStatus::Pinned`] iff its `[[rule_edition]]` row
/// carries `sha256`; a label-only row (or absent edition) is
/// [`RendererStatus::Unpinned`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RendererStatus {
    Pinned { sha256: Sha256 },
    Unpinned,
}

/// Report whether `edition` carries a pinned table SHA-256 in `reg`.
pub fn renderer_status(edition: &RuleEditionId, reg: &UnitRegistry) -> RendererStatus {
    match reg.rule_edition(edition).and_then(|row| row.sha256) {
        Some(sha256) => RendererStatus::Pinned { sha256 },
        None => RendererStatus::Unpinned,
    }
}

/// Render log dimensions under `edition` and `merch` for log-rule family `R`.
///
/// - If `edition` is registered for a different log-rule family than `R::FAMILY`,
///   refuses `FFOREST-REF-106` (`LogRuleMix`, exit 3).
/// - Under `OPEN-UNIT-1` Branch B (every unpinned or label-only edition, and
///   any edition lacking a compiled-in verified table), refuses
///   `FFOREST-REF-109` (`UnregisteredConversion`, exit 3) naming the family and
///   edition in `where_`, citing `OPEN-UNIT-1` and imported claims in
///   `fix_hint`, and carrying row 109's `fforest units cards` command template.
///   No arithmetic is attempted.
pub fn render<R: LogRule>(
    edition: &RuleEditionId,
    _merch: &MerchSpecId,
    _log: &LogDims,
    reg: &UnitRegistry,
) -> Result<LogScaleBoardFeet<R>, Refusal> {
    if let Some(row) = reg.rule_edition(edition) {
        if row.family != R::FAMILY {
            return Err(
                Refusal::at(REF_106, format!("units.logrule.family.{}.{}", R::FAMILY, row.family))
                    .expect("registered 106 refusal"),
            );
        }
    }
    // Under OPEN-UNIT-1 Branch B (default governs, not decided), no log-rule
    // tables are compiled into S0. Refuse 109 fail-closed without attempting
    // any arithmetic (including the App. D.11 Doyle formula).
    Err(
        Refusal::unpinned_log_rule(R::FAMILY, &edition.0)
            .unwrap_or_else(|_| Refusal::at(REF_109, "units.logrule.unpinned").expect("fixed 109")),
    )
}

#[cfg(test)]
mod tests;
