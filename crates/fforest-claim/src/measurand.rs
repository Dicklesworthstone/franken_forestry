//! Measurand families and scoped causal admission (§7.4, BD-046).
//!
//! These pure checks distinguish observations, rule outputs, population effects
//! and unrealized alternatives. They do not mint a Claim, authenticate a study
//! or grant authority. In particular a causal family transform needs the result
//! of [`causal::admit`], not just a digest of an unchecked study record.

pub mod causal;
mod codec;

use crate::claim::calibration::{self, CalibrationFlag, NotCalibReason};
use crate::claim::evidence;
use crate::claim::support::{SpatialSupport, Support};
use fforest_core::canonical;
use fforest_core::ids::{BranchRef, Digest32, WorldKind};
use fforest_core::refusal::{REF_104, REF_105, REF_113, REF_114, REF_218, Refusal, RefusalCode};
use fforest_core::units::{
    ConversionCard, EditionMix, EvidenceClass, MappingIndex, MeasurandId, RuleEditionId,
    check_edition_mix,
};

/// One family per quantity. Branches contain only a commitment, never a draw key.
///
/// ```compile_fail
/// use fforest_claim::measurand::MeasurandFamily;
/// use fforest_core::ids::{BranchRef, Digest32, DrawKey};
/// let family = MeasurandFamily::Counterfactual {
///     branch: BranchRef(Digest32([1; 32])), draw: DrawKey(Digest32([2; 32])),
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MeasurandFamily {
    World,
    Contract { rule: RuleEditionId },
    Counterfactual { branch: BranchRef },
    PopulationEffect { evidence: Digest32 },
    ModelContrast { branch: BranchRef },
}

/// A transform's family authority only. Renderer registration, card application
/// and branch opening remain the caller's separate obligations. A causal
/// transform carries a checked scope result so unidentifiable records cannot
/// bypass the admission rules merely by being hashed.
#[derive(Clone, Debug)]
pub enum FamilyTransform<'a> {
    Renderer { rule: &'a RuleEditionId },
    Card(&'a ConversionCard),
    Causal(&'a causal::CausalAdmission),
    Branch(BranchRef),
}

/// Apply exactly the NL-9 table. Keeping the identical family needs no
/// transform; every actual change into World refuses. A card never changes
/// family, even when its measurement conversion is otherwise lawful.
pub fn change_family(
    from: &MeasurandFamily,
    to: &MeasurandFamily,
    via: Option<FamilyTransform<'_>>,
) -> Result<(), Refusal> {
    validate_family(from)?;
    validate_family(to)?;
    let allowed = match via {
        None => from == to,
        Some(FamilyTransform::Card(_)) => from == to,
        Some(FamilyTransform::Renderer { rule }) => {
            canonical::to_bytes(rule).map_err(|_| refusal(REF_218, "family.renderer.rule"))?;
            matches!(
                from,
                MeasurandFamily::World | MeasurandFamily::Contract { .. }
            ) && matches!(to, MeasurandFamily::Contract { rule: target } if target == rule)
        }
        Some(FamilyTransform::Causal(admitted)) => {
            matches!(from, MeasurandFamily::World)
                && matches!(to, MeasurandFamily::PopulationEffect { evidence } if *evidence == admitted.evidence_id())
        }
        Some(FamilyTransform::Branch(branch)) => {
            matches!(
                from,
                MeasurandFamily::World | MeasurandFamily::ModelContrast { .. }
            ) && matches!(to,
                    MeasurandFamily::Counterfactual { branch: target }
                    | MeasurandFamily::ModelContrast { branch: target } if *target == branch)
        }
    };
    if allowed {
        Ok(())
    } else {
        Err(refusal(REF_113, "family.transform"))
    }
}

/// Check family and edition compatibility without executing a conversion.
/// The returned `Mapped` reference still requires its registered card to be
/// applied; this function never interprets an edition mapping as arithmetic.
pub fn check_mix(
    a: (&MeasurandFamily, &MeasurandId),
    b: (&MeasurandFamily, &MeasurandId),
    renderer: Option<&RuleEditionId>,
    mappings: &MappingIndex,
) -> Result<EditionMix, Refusal> {
    validate_family(a.0)?;
    validate_family(b.0)?;
    let edition = check_edition_mix(a.1, b.1, mappings)?;
    if a.1.kind != b.1.kind || a.1.bases != b.1.bases {
        return Err(refusal(REF_105, "family.mix.measurand"));
    }
    if a.0 != b.0 {
        let rule = renderer.ok_or_else(|| refusal(REF_113, "family.mix.renderer"))?;
        let target = MeasurandFamily::Contract { rule: rule.clone() };
        change_family(a.0, &target, Some(FamilyTransform::Renderer { rule }))?;
        change_family(b.0, &target, Some(FamilyTransform::Renderer { rule }))?;
    }
    Ok(edition)
}

/// The maximum family class, not a newly earned class. Input/transform meets,
/// calibration and provenance remain mandatory at the future Claim boundary.
pub fn family_cap(family: &MeasurandFamily, support: &Support) -> EvidenceClass {
    let sealed = matches!(support.space, SpatialSupport::SealedWorld { .. });
    match family {
        MeasurandFamily::World | MeasurandFamily::Contract { .. } => EvidenceClass::Measured,
        MeasurandFamily::PopulationEffect { .. } => EvidenceClass::Derived,
        MeasurandFamily::Counterfactual { .. } if !sealed => EvidenceClass::Elicited,
        MeasurandFamily::Counterfactual { .. } | MeasurandFamily::ModelContrast { .. }
            if sealed =>
        {
            EvidenceClass::Derived
        }
        MeasurandFamily::ModelContrast { .. } => EvidenceClass::ModelledCalibrated,
        MeasurandFamily::Counterfactual { .. } => EvidenceClass::Elicited,
    }
}

/// INV-CLAIM-4 over explicit facts. Population scope is admitted separately by
/// `causal::admit`; its evidence identity must match this family's record. This
/// check does not establish that geometric support belongs to that population.
pub fn check_construction(
    family: &MeasurandFamily,
    support: &Support,
    world: &WorldKind,
    class: &EvidenceClass,
    causal: Option<&causal::CausalAdmission>,
) -> Result<(), Refusal> {
    validate_family(family)?;
    support.validate()?;
    canonical::to_bytes(world).map_err(|_| refusal(REF_218, "family.world"))?;
    if let SpatialSupport::SealedWorld {
        family: support_family,
        ..
    } = support.space
    {
        match world {
            WorldKind::Sim { truth, .. } if truth.family() == support_family => (),
            _ => return Err(refusal(REF_114, "family.support.sealed-world")),
        }
    }
    if matches!(family, MeasurandFamily::Counterfactual { .. })
        && !matches!(support.space, SpatialSupport::SealedWorld { .. })
        && !matches!(
            class,
            EvidenceClass::Elicited | EvidenceClass::Assumed | EvidenceClass::Assertion
        )
    {
        return Err(refusal(
            REF_104,
            "family.counterfactual.requires-elicited-flip-margin-or-population-effect",
        ));
    }
    let cap = match family {
        MeasurandFamily::PopulationEffect { evidence } => {
            let admission = causal
                .filter(|a| a.evidence_id() == *evidence)
                .ok_or_else(|| refusal(REF_104, "family.population-effect.admission"))?;
            admission.ceiling().clone()
        }
        _ => family_cap(family, support),
    };
    if evidence::meet(class, &cap) != *class {
        let location = if matches!(family, MeasurandFamily::Counterfactual { .. }) {
            "family.counterfactual.requires-elicited-flip-margin-or-population-effect"
        } else {
            "family.evidence-ceiling"
        };
        return Err(refusal(REF_104, location));
    }
    Ok(())
}

/// Keep each calibration roster paired with the class of that same input.
pub struct ContractInput<'a> {
    pub class: &'a EvidenceClass,
    pub calibration: &'a [CalibrationFlag],
}

/// NL-4's Contract-only inheritance. An empty roster supplies no evidence:
/// it produces Assertion/Uncalibrated, not a measured or calibrated leaf.
pub fn contract_inherit(inputs: &[ContractInput<'_>]) -> (EvidenceClass, Vec<CalibrationFlag>) {
    let class = evidence::meet_all(inputs.iter().map(|input| input.class))
        .unwrap_or(EvidenceClass::Assertion);
    let flags: Vec<_> = inputs.iter().map(|input| input.calibration).collect();
    (class, calibration::meet(&flags))
}

pub fn counterfactual_calibration() -> [CalibrationFlag; 1] {
    [CalibrationFlag::NotCalibratable {
        reason: NotCalibReason::NeverObserved,
    }]
}

fn validate_family(family: &MeasurandFamily) -> Result<(), Refusal> {
    canonical::to_bytes(family)
        .map(|_| ())
        .map_err(|_| refusal(REF_218, "family"))
}

pub(super) fn refusal(code: RefusalCode, location: impl Into<String>) -> Refusal {
    Refusal::at(code, location).expect("registered family code and checked locator")
}

#[cfg(test)]
mod props;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod test_support;
