//! Disclosure-grade export guard G-DISC (`FFOREST-REF-234`, exit 3; §7.5,
//! B3D-WP-01b-10, BD-051).
//!
//! Any caller producing a disclosure-grade export (`Grade::Disclosure`) must
//! call [`disclosure`] (and [`disclosure_assessed`] / [`render_with_grade`]
//! when a computed [`ClaimAssessment`] and ancestor graph are available) before
//! writing output.
//!
//! Rules (B3D-WP-01b-10):
//! - "Inputs" means the claim and its transitive `Value` and `Selection`
//!   ancestors; `Audit`-only ancestors are excluded (matching NL-2 and
//!   ADR-CLAIM-05).
//! - Refuses `FFOREST-REF-234` (exit 3) if the claim or any transitive
//!   `Value`/`Selection` ancestor has class `Assertion` or `Assumed`, or if no
//!   `Attested` record exists for the claim (`Authority.attested == false` /
//!   missing `HumanAct` attestation; NL-3).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::ids::ClaimId;
use fforest_core::refusal::{REF_110, REF_234, Refusal};
use fforest_core::units::EvidenceClass;

use super::assess::ClaimAssessment;
use super::{Claim, EdgeKind};
use crate::guards::read::{Rendered, render_value};

/// Requested export grade for a claim render (B3D-WP-01b-10).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Grade {
    /// Ordinary decision/inspection render governed by G-EXEC.
    Standard,
    /// Disclosure-grade export: must pass G-DISC (`claim::guard::disclosure`)
    /// before any output bytes are emitted.
    Disclosure,
}

fn is_disqualifying_class(class: &EvidenceClass) -> bool {
    matches!(class, EvidenceClass::Assertion | EvidenceClass::Assumed)
}

/// Decided G-DISC entry point (`claim::guard::disclosure(&Claim) -> Result<(), Refusal>`;
/// §7.5, B3D-WP-01b-10).
///
/// Checks integrity (`Claim::verify`), rejects `Assertion` or `Assumed`
/// evidence (which by NL-2 also covers any transitive `Value` or `Selection`
/// ancestor while excluding `Audit`-only ancestors), and requires at least one
/// recorded `HumanAct` attestation on the claim (`provenance.human_acts()`).
pub fn disclosure(claim: &Claim) -> Result<(), Refusal> {
    claim.verify()?;
    if is_disqualifying_class(claim.evidence()) {
        return Err(
            Refusal::at(REF_234, "guard.disclosure.evidence").expect("registered 234 refusal"),
        );
    }
    if claim.provenance.human_acts().is_empty() {
        return Err(
            Refusal::at(REF_234, "guard.disclosure.missing_attested")
                .expect("registered 234 refusal"),
        );
    }
    Ok(())
}

/// Full G-DISC check over a claim, its computed [`ClaimAssessment`] (verifying
/// `Authority.attested` from `VerifiedHumanAct`, NL-3), and an optional
/// resolved ancestor table walking transitive `Value` and `Selection` edges
/// (excluding `Audit`-only ancestors).
pub fn disclosure_assessed(
    claim: &Claim,
    assessment: &ClaimAssessment,
    ancestors: &BTreeMap<ClaimId, &Claim>,
) -> Result<(), Refusal> {
    claim.verify()?;
    if assessment.claim() != claim.id {
        return Err(
            Refusal::at(REF_110, "guard.disclosure.assessment_mismatch")
                .expect("registered 110 refusal"),
        );
    }
    if is_disqualifying_class(claim.evidence()) {
        return Err(
            Refusal::at(REF_234, "guard.disclosure.evidence").expect("registered 234 refusal"),
        );
    }

    // Walk transitive Value and Selection ancestors only (Audit-only excluded).
    let mut visited = BTreeSet::new();
    let mut stack: Vec<&Claim> = vec![claim];
    while let Some(node) = stack.pop() {
        if !visited.insert(node.id) {
            continue;
        }
        if is_disqualifying_class(node.evidence()) {
            return Err(
                Refusal::at(REF_234, "guard.disclosure.ancestor_evidence")
                    .expect("registered 234 refusal"),
            );
        }
        for edge in node.provenance.inline_edges() {
            if edge.kind == EdgeKind::Audit {
                continue;
            }
            if let Some(parent) = ancestors.get(&edge.input) {
                stack.push(parent);
            }
        }
    }

    if !assessment.authority().attested {
        return Err(
            Refusal::at(REF_234, "guard.disclosure.missing_attested")
                .expect("registered 234 refusal"),
        );
    }
    Ok(())
}

/// Render a claim under a requested [`Grade`].
///
/// Any `Grade::Disclosure` render invokes [`disclosure`] and checks verified
/// `Authority.attested` before producing output (B3D-WP-01b-10), failing with
/// `FFOREST-REF-234` (exit 3) if disqualified.
pub fn render_with_grade(
    claim: &Claim,
    assessment: &ClaimAssessment,
    grade: Grade,
    ancestors: &BTreeMap<ClaimId, &Claim>,
) -> Result<Rendered, Refusal> {
    if assessment.claim() != claim.id {
        return Err(
            Refusal::at(REF_110, "guard.render.assessment_mismatch")
                .expect("registered 110 refusal"),
        );
    }
    if grade == Grade::Disclosure {
        disclosure(claim)?;
        disclosure_assessed(claim, assessment, ancestors)?;
    }
    Ok(render_value(claim, assessment))
}
