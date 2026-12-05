//! Single §7.5 derivation engine enforcing NL-1…NL-14 and INV-CLAIM-5 (BD-050).
//!
//! Every derived `Claim` and its computed `ClaimAssessment` are produced through
//! [`derive`], which is the sole derivation caller of [`Claim::new`]:
//!
//! - **NL-1**: colour composes via [`crate::claim::color::compose_all`] over Value and
//!   Selection inputs, never above the weakest; `Verified` requires `certified_enclosure`;
//!   `Validated` intersects regimes and hashes sorted deduplicated datasets under
//!   `FMT-ASSESS-1/color-dataset`, degrading empty intersections to unbounded
//!   `Estimated { estimator: "composed", dispersion: None }`.
//! - **NL-2**: evidence class is `meet(Value|Selection inputs) ∧ cap.ceiling`; `Audit`
//!   edges never raise or lower class; distinct `Transferred { aoa }` meet at
//!   `ModelledUncalibrated`.
//! - **NL-3**: attestation reads only [`VerifiedHumanAct`] values whose `scope` equals
//!   `verb.scope`, appending to `Authority` only and never changing class or colour.
//! - **NL-4**: only `MeasurandFamily::Contract` inherits the §7.4 calibration meet over
//!   NL-2 inputs; all other derived claims start from their own resolved outcomes
//!   (initially `[CalibrationFlag::Uncalibrated]`).
//! - **NL-5**: knowledge states never upgrade under conjunction (`Redacted > NotApplicable
//!   > NotObservable > Stale > Conflicted > Indeterminate > Unknown > Estimated > Known`).
//! - **NL-6**: `Representation::Refused` is absorbing unless `Transform.fallback` declares
//!   [`IdentificationFallback::ManskiBounds`] or
//!   [`IdentificationFallback::PartialIdentification`], which requires a
//!   `PartialIdentification` interval (never a `Known` or `Estimated` number).
//! - **NL-7 & NL-14**: confidentiality is `Label::join` over ALL edges (including `Audit`
//!   and spilled `cas_edges`); OCAP, licence and statutory tags never declassify.
//! - **NL-8**: no parameter accepts a hand-entered `CalibrationFlag`.
//! - **NL-9**: family changes obey the §7.4 transform table (else `FFOREST-REF-113`);
//!   no transform turns a non-`World` family into `World`.
//! - **NL-10**: world/scope join requires identical world variant, instance/anchor and
//!   tenant matching `verb` (else `FFOREST-REF-114` at `world.kind`/`world.instance`/`world.tenant`).
//! - **NL-11**: A0/A1 inputs never become absent (`A2`/`A3`) or numeric; A2 remains
//!   historical evidence after clearance expiry.
//! - **NL-12**: hindcast calibration evidence yields `HindcastOnly`; `WithinTolerance`
//!   requires prospective evidence.
//! - **NL-13**: `TransformKind::ConversionCard` caps class at `card.evidence()` and keys
//!   `provenance.transform` by `card.card_ref().0`.
//! - **INV-CLAIM-5**: ensemble inputs must share `RealizationSpaceId` and aligned indices
//!   `r` (else `FFOREST-REF-244`, exit 3, naming both space IDs and the first misaligned `r`).

use std::collections::BTreeSet;

use fforest_core::authz::Label;
use fforest_core::ids::{
    BranchRef, CalibRecordId, ClaimId, Digest32, DocRef, EstimatorId, ForecastRef, HumanActId,
    Principal, RealizationSpaceId, SubjectRef, TenantId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_104, REF_110, REF_113, REF_114, REF_122, Refusal};
use fforest_core::time::TemporalStamp;
use fforest_core::units::{
    ConversionCard, EvidenceClass, ExactQty, Interval, MeasurandId, QtySpec, RuleEditionId,
    ValidityBox,
};

use crate::claim::assess::{
    AssessAt, AssessEvidence, CalibEvidenceKind, CalibrationEvidence, ClaimAssessment, StateFacts,
    VerifiedHumanAct, assess_derived, claim_scope_parts,
};
use crate::claim::interval::IntervalKind;
use crate::claim::provenance::{ProvenanceEdge, ProvenanceNode};
use crate::claim::representation::Representation;
use crate::claim::state::AbsenceClass;
use crate::claim::support::{Additivity, SpatialSupport, Support};
use crate::claim::{Claim, ClaimDraft, EdgeKind, EpistemicStatus, TransformCap};
use crate::measurand::causal::Assignment;
use crate::measurand::{self, FamilyTransform, MeasurandFamily};
use crate::uu::UuTerm;

/// One direct input to [`derive`]: a checked claim, its dated assessment at the
/// same `(as_of, anchor, policy)` tuple, its provenance [`EdgeKind`], and
/// optional realization index vector `r` for `Representation::Ensemble` alignment
/// checks (INV-CLAIM-5).
#[derive(Clone, Copy, Debug)]
pub struct DeriveInput<'a> {
    pub claim: &'a Claim,
    pub assessment: &'a ClaimAssessment,
    pub edge: EdgeKind,
    pub ensemble_indices: Option<&'a [u64]>,
}

impl<'a> DeriveInput<'a> {
    pub const fn new(
        claim: &'a Claim,
        assessment: &'a ClaimAssessment,
        edge: EdgeKind,
    ) -> Self {
        Self {
            claim,
            assessment,
            edge,
            ensemble_indices: None,
        }
    }

    pub const fn with_indices(mut self, indices: &'a [u64]) -> Self {
        self.ensemble_indices = Some(indices);
        self
    }
}

/// Resolved world and attestation scope of the consuming verb (NL-3, NL-10).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerbScope {
    pub world: WorldKind,
    pub tenant: Option<TenantId>,
    pub scope: Digest32,
}

/// Causal study design class for [`TransformKind::CausalRecord`] (B3D-WP-01b-29).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DesignKind {
    Randomized,
    Observational,
    QuasiExperimental,
}

impl DesignKind {
    pub const fn from_assignment(assignment: &Assignment) -> Self {
        match assignment {
            Assignment::Randomized { .. } => Self::Randomized,
            Assignment::Observational { .. } => Self::Observational,
        }
    }
}

/// Transform authority kind governing cap minting (B3D-WP-01a-55) and NL-9
/// family transitions (B3D-WP-01a-52).
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum TransformKind {
    /// Empirical conversion card: ceiling `card.evidence()`, `transform = card.card_ref().0` (NL-13).
    ConversionCard(ConversionCard),
    /// Pinned Contract renderer or exact deterministic transform: no ceiling (`Measured`).
    ExactRenderer { rule: RuleEditionId },
    /// Design-based statistical estimator: ceiling `Derived`.
    DesignEstimator,
    /// Model kernel: `ModelledCalibrated` iff in-scope unsuspended `WithinToleranceCert`, else `ModelledUncalibrated`.
    ModelKernel {
        calibration: Option<CalibrationEvidence>,
    },
    /// Admitted FMT-CAUSAL-1 record: `Derived` on `Randomized`, else `ModelledUncalibrated` (B3D-WP-01b-29).
    CausalRecord {
        record: Digest32,
        design: DesignKind,
    },
    /// Sealed simulation or counterfactual branch: `Derived` on `SealedWorld`; Real individual `Counterfactual` ≤ `Elicited`.
    SealedBranch { branch: BranchRef },
    /// Family-preserving exact combination: no ceiling (`Measured`), output is meet of inputs.
    Preserve,
}

/// Declared identification fallback overriding NL-6 `Refused` absorption
/// (B3D-WP-01b-29, B3D-LEAD-06). Always yields `IntervalKind::PartialIdentification`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdentificationFallback {
    ManskiBounds,
    PartialIdentification,
}

/// Registered derivation transform metadata passed to [`derive`].
#[derive(Clone, Debug, PartialEq)]
pub struct Transform {
    pub digest: Digest32,
    pub kind: TransformKind,
    pub estimator: Option<EstimatorId>,
    pub fallback: Option<IdentificationFallback>,
    pub certified_enclosure: Option<Interval<ExactQty>>,
}

/// Non-protected output specification supplied to [`derive`].
///
/// Protected epistemic fields (`id`, `world`, `evidence`, `enclosure_certified`,
/// `provenance`, `confidentiality`, `color`, `state`, `calibration`, `authority`)
/// are deliberately absent and always derived by [`derive`].
#[derive(Clone, Debug, PartialEq)]
pub struct DeriveSpec {
    pub subject: SubjectRef,
    pub measurand: MeasurandId,
    pub family: MeasurandFamily,
    pub qty: QtySpec,
    pub support: Support,
    pub additivity: Additivity,
    pub repr: Representation,
    pub epistemic: EpistemicStatus,
    pub absence: Option<AbsenceClass>,
    pub uu: Option<UuTerm>,
    pub validity: ValidityBox,
    pub origin: Principal,
    pub forecast: Option<ForecastRef>,
    pub time: TemporalStamp,
    pub determinism: DeterminismClass,
    pub supersedes: Option<ClaimId>,
    pub docs: Vec<DocRef>,
}

/// Dated assessment context for [`derive`] (INV-CLAIM-3, NL-8).
///
/// Own calibration evidence accepts only capability-minted [`CalibrationEvidence`]
/// DTOs, never raw [`crate::claim::CalibrationFlag`] values (NL-8):
///
/// ```compile_fail
/// use fforest_claim::claim::{AssessAt, CalibrationFlag, StateFacts};
/// use fforest_claim::derive::AssessmentContext;
/// use fforest_core::data_contract::RowState;
/// use fforest_core::ids::{Anchor, CalibRecordId, Digest32, PolicyDigest};
/// use fforest_core::time::ForestTime;
///
/// let flags = [CalibrationFlag::WithinTolerance(CalibRecordId(Digest32([1; 32])))];
/// let facts = StateFacts {
///     rows: RowState::Emitted,
///     applicable: true,
///     expires: None,
///     landbase: None,
///     source_revised: false,
///     conflicted: false,
///     straddles: false,
/// };
/// let _ctx = AssessmentContext {
///     at: AssessAt {
///         as_of: ForestTime::from_micros(0),
///         anchor: Anchor::new(vec![]).unwrap(),
///         policy: PolicyDigest(Digest32([0; 32])),
///     },
///     facts: &facts,
///     own_calibration: &flags,
/// };
/// ```
#[derive(Clone, Debug)]
pub struct AssessmentContext<'a> {
    pub at: AssessAt,
    pub facts: &'a StateFacts,
    pub own_calibration: &'a [CalibrationEvidence],
}

/// Output of [`derive`]: the immutable derived [`Claim`], its dated
/// [`ClaimAssessment`], and any CAS spill bytes (`> 64` direct edges) for S1
/// persistence.
#[derive(Clone, Debug, PartialEq)]
pub struct Derived {
    pub claim: Claim,
    pub assessment: ClaimAssessment,
    pub provenance_spill: Option<Vec<u8>>,
}

/// Shared NL-10 world join check (§7.5; consumed by both [`derive`] and BD-051's
/// `check_world`).
///
/// Returns `FFOREST-REF-114` (exit 3) naming the failing dimension in `where_`:
/// - `world.kind`: differing `WorldKind` variants (e.g., `Real` vs `Shadow`, `Sim` vs `Real`).
/// - `world.tenant`: `Real` or `Shadow` with differing `TenantId`.
/// - `world.instance`: `Sim` with differing `WorldId` or `TruthCommitment`, or
///   `Replay` with differing `AnchorRef` (including `at`, `anchor`, or `witness`).
pub fn check_world_join(a: &WorldKind, b: &WorldKind) -> Result<WorldKind, Refusal> {
    match (a, b) {
        (WorldKind::Real { tenant: t1 }, WorldKind::Real { tenant: t2 })
        | (WorldKind::Shadow { tenant: t1 }, WorldKind::Shadow { tenant: t2 }) => {
            if t1 == t2 {
                Ok(a.clone())
            } else {
                Err(Refusal::at(REF_114, "world.tenant").expect("fixed 114 refusal"))
            }
        }
        (
            WorldKind::Sim {
                world: w1,
                truth: tr1,
            },
            WorldKind::Sim {
                world: w2,
                truth: tr2,
            },
        ) => {
            if w1 == w2 && tr1 == tr2 {
                Ok(a.clone())
            } else {
                Err(Refusal::at(REF_114, "world.instance").expect("fixed 114 refusal"))
            }
        }
        (WorldKind::Replay { as_of: a1 }, WorldKind::Replay { as_of: a2 }) => {
            if a1 == a2 {
                Ok(a.clone())
            } else {
                Err(Refusal::at(REF_114, "world.instance").expect("fixed 114 refusal"))
            }
        }
        _ => Err(Refusal::at(REF_114, "world.kind").expect("fixed 114 refusal")),
    }
}

fn check_verb_scope(verb: &VerbScope) -> Result<(), Refusal> {
    if let Some(ref vt) = verb.tenant {
        match &verb.world {
            WorldKind::Real { tenant } | WorldKind::Shadow { tenant } if tenant == vt => {}
            _ => {
                return Err(Refusal::at(REF_114, "world.tenant").expect("fixed 114 refusal"));
            }
        }
    }
    Ok(())
}

/// Shared INV-CLAIM-5 ensemble alignment check: every `Representation::Ensemble`
/// Value/Selection input must share the same `RealizationSpaceId` and aligned
/// realization indices `r`; otherwise refuses `FFOREST-REF-244` (exit 3), naming
/// both space IDs and the first misaligned `r`.
pub fn check_ensemble_join(inputs: &[DeriveInput<'_>]) -> Result<(), Refusal> {
    let mut first: Option<(RealizationSpaceId, Option<&[u64]>)> = None;
    for inp in inputs {
        if inp.edge == EdgeKind::Audit {
            continue;
        }
        if let Representation::Ensemble { space, .. } = inp.claim.repr {
            match first {
                None => {
                    // Check internal monotonicity/alignment if explicit indices given.
                    if let Some(idx) = inp.ensemble_indices {
                        for win in idx.windows(2) {
                            if win[0] >= win[1] {
                                return Err(Refusal::ensemble_space_mismatch(
                                    space,
                                    space,
                                    win[1].min(win[0]),
                                )
                                .expect("fixed 244 refusal"));
                            }
                        }
                    }
                    first = Some((space, inp.ensemble_indices));
                }
                Some((space0, idx0)) => {
                    if space != space0 {
                        let first_r = match (idx0, inp.ensemble_indices) {
                            (Some(a), Some(b)) => first_misaligned_index(a, b).unwrap_or(0),
                            (Some(a), None) => a.first().copied().unwrap_or(0),
                            (None, Some(b)) => b.first().copied().unwrap_or(0),
                            (None, None) => 0,
                        };
                        return Err(Refusal::ensemble_space_mismatch(space0, space, first_r)
                            .expect("fixed 244 refusal"));
                    }
                    if let (Some(a), Some(b)) = (idx0, inp.ensemble_indices)
                        && let Some(r) = first_misaligned_index(a, b)
                    {
                        return Err(
                            Refusal::ensemble_space_mismatch(space0, space, r)
                                .expect("fixed 244 refusal"),
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

fn first_misaligned_index(a: &[u64], b: &[u64]) -> Option<u64> {
    let min_len = a.len().min(b.len());
    for i in 0..min_len {
        if a[i] != b[i] {
            return Some(a[i].min(b[i]));
        }
    }
    if a.len() != b.len() {
        if a.len() > min_len {
            Some(a[min_len])
        } else {
            Some(b[min_len])
        }
    } else {
        None
    }
}

/// The single §7.5 derivation entry point enforcing NL-1…NL-14 and INV-CLAIM-5.
///
/// Attestations accept only capability-minted [`VerifiedHumanAct`] DTOs; a bare
/// `HumanActId` cannot be passed (NL-3):
///
/// ```compile_fail
/// use fforest_claim::derive::{AssessmentContext, DeriveInput, DeriveSpec, Transform, VerbScope, derive};
/// use fforest_core::ids::{Digest32, HumanActId};
///
/// fn launder_act(
///     spec: DeriveSpec,
///     inputs: &[DeriveInput<'_>],
///     t: &Transform,
///     verb: &VerbScope,
///     ctx: &AssessmentContext<'_>,
/// ) {
///     let raw = [HumanActId(Digest32([7; 32]))];
///     let _ = derive(spec, inputs, t, verb, &raw, ctx);
/// }
/// ```
///
/// Calibration scores cannot be hand-entered via `derive` (NL-8):
///
/// ```compile_fail
/// use fforest_claim::claim::CalibrationFlag;
/// use fforest_claim::derive::{AssessmentContext, DeriveInput, DeriveSpec, Transform, VerbScope, derive};
/// use fforest_core::ids::{CalibRecordId, Digest32};
///
/// fn hand_enter_calib(
///     spec: DeriveSpec,
///     inputs: &[DeriveInput<'_>],
///     t: &Transform,
///     verb: &VerbScope,
///     ctx: &AssessmentContext<'_>,
/// ) {
///     let flag = CalibrationFlag::WithinTolerance(CalibRecordId(Digest32([1; 32])));
///     let _ = derive(spec, inputs, t, verb, &[], ctx, &[flag]);
/// }
/// ```
pub fn derive(
    spec: DeriveSpec,
    inputs: &[DeriveInput<'_>],
    t: &Transform,
    verb: &VerbScope,
    attestations: &[VerifiedHumanAct],
    ctx: &AssessmentContext<'_>,
) -> Result<Derived, Refusal> {
    if inputs.is_empty() {
        return Err(Refusal::at(REF_110, "derive.inputs.empty").expect("fixed 110 refusal"));
    }

    // Validate verb scope and every input claim/assessment binding.
    check_verb_scope(verb)?;
    for inp in inputs {
        inp.claim.verify()?;
        if inp.assessment.claim() != inp.claim.id {
            return Err(
                Refusal::at(REF_110, "derive.input.assessment_claim").expect("fixed 110 refusal")
            );
        }
        if inp.assessment.as_of() != ctx.at.as_of
            || inp.assessment.anchor() != &ctx.at.anchor
            || inp.assessment.policy() != ctx.at.policy
        {
            return Err(
                Refusal::at(REF_110, "derive.input.context_mismatch").expect("fixed 110 refusal")
            );
        }
    }

    // NL-10: match every input's world to the verb world and to each other.
    let mut world = verb.world.clone();
    for inp in inputs {
        world = check_world_join(&world, &inp.claim.world)?;
    }

    // INV-CLAIM-5: ensemble joins require shared RealizationSpaceId and aligned r.
    check_ensemble_join(inputs)?;

    // NL-7 & NL-14: confidentiality is Label::join over ALL edges (including Audit).
    let mut confidentiality = Label::public();
    for inp in inputs {
        confidentiality = confidentiality
            .join(&inp.claim.confidentiality)
            .map_err(|_| {
                Refusal::at(REF_110, "derive.confidentiality.licence").expect("fixed 110 refusal")
            })?;
    }

    // NL-9: check family transitions for every Value/Selection input against the §7.4 table.
    let vs_inputs: Vec<&DeriveInput<'_>> = inputs
        .iter()
        .filter(|i| i.edge != EdgeKind::Audit)
        .collect();
    if vs_inputs.is_empty() {
        return Err(
            Refusal::at(REF_110, "derive.inputs.no_value_or_selection").expect("fixed 110 refusal")
        );
    }

    for inp in &vs_inputs {
        check_family_transition(&inp.claim.family, &spec.family, &t.kind)?;
    }

    // INV-CLAIM-4 sealed-world spatial support vs WorldKind::Sim family match.
    if let SpatialSupport::SealedWorld {
        family: support_family,
        ..
    } = spec.support.space
    {
        match &world {
            WorldKind::Sim { truth, .. } if truth.family() == support_family => {}
            _ => {
                return Err(
                    Refusal::at(REF_114, "family.support.sealed-world").expect("fixed 114 refusal")
                );
            }
        }
    }

    // NL-11: A0/A1 inputs never become absent (A2) or detected (A3).
    let has_unobservable_absence = vs_inputs
        .iter()
        .any(|i| matches!(i.claim.absence, Some(AbsenceClass::A0 | AbsenceClass::A1)));
    if has_unobservable_absence
        && matches!(spec.absence, Some(AbsenceClass::A2 | AbsenceClass::A3))
    {
        return Err(
            Refusal::at(REF_122, "absence/uninformative_sensitivity").expect("fixed 122 refusal")
        );
    }

    // NL-6: Refused is absorbing unless a declared IdentificationFallback applies.
    let first_refused = vs_inputs.iter().find_map(|i| match &i.claim.repr {
        Representation::Refused(r) => Some(r.clone()),
        _ => None,
    });
    let repr = match (first_refused, t.fallback) {
        (Some(refusal), None) => Representation::Refused(refusal),
        (
            Some(_),
            Some(
                IdentificationFallback::ManskiBounds
                | IdentificationFallback::PartialIdentification,
            ),
        ) => match &spec.repr {
            Representation::Interval(iv)
                if iv.kind() == IntervalKind::PartialIdentification && iv.level().is_none() =>
            {
                spec.repr.clone()
            }
            _ => {
                return Err(Refusal::at(
                    REF_110,
                    "derive.fallback.requires_partial_identification",
                )
                .expect("fixed 110 refusal"));
            }
        },
        (None, _) => spec.repr.clone(),
    };

    // Determine target calibration scope for ModelKernel cap check (B3D-WP-01a-49).
    let target_scope = claim_scope_parts(
        spec.forecast,
        &spec.family,
        &spec.measurand,
        spec.subject,
    );
    let alarmed_scopes: BTreeSet<Digest32> = ctx
        .own_calibration
        .iter()
        .filter(|e| e.kind() == CalibEvidenceKind::DriftAlarm)
        .map(|e| e.scope())
        .collect();
    let hindcast_records: BTreeSet<CalibRecordId> = ctx
        .own_calibration
        .iter()
        .filter(|e| e.kind() == CalibEvidenceKind::Hindcast)
        .map(|e| e.record())
        .collect();

    // Mint TransformCap strictly per TransformKind (B3D-WP-01a-55, B3D-WP-01a-70).
    let (transform_digest, ceiling, unstated_card) = match &t.kind {
        TransformKind::ConversionCard(card) => {
            let card_ref = card.card_ref().0;
            if t.digest != card_ref {
                return Err(
                    Refusal::at(REF_110, "derive.transform.card_ref").expect("fixed 110 refusal")
                );
            }
            (card_ref, card.evidence().clone(), card.dispersion().is_none())
        }
        TransformKind::ExactRenderer { .. } => (t.digest, EvidenceClass::Measured, false),
        TransformKind::DesignEstimator => (t.digest, EvidenceClass::Derived, false),
        TransformKind::ModelKernel { calibration } => {
            let zero = CalibRecordId(Digest32([0; 32]));
            let calibrated = calibration.as_ref().is_some_and(|ev| {
                ev.kind() == CalibEvidenceKind::WithinToleranceCert
                    && ev.record() != zero
                    && ev.scope() == target_scope
                    && ev.certificate().is_some()
                    && !alarmed_scopes.contains(&ev.scope())
                    && !hindcast_records.contains(&ev.record())
            });
            let ceil = if calibrated {
                EvidenceClass::ModelledCalibrated
            } else {
                EvidenceClass::ModelledUncalibrated
            };
            (t.digest, ceil, false)
        }
        TransformKind::CausalRecord { design, .. } => {
            let ceil = match design {
                DesignKind::Randomized => EvidenceClass::Derived,
                DesignKind::Observational | DesignKind::QuasiExperimental => {
                    EvidenceClass::ModelledUncalibrated
                }
            };
            (t.digest, ceil, false)
        }
        TransformKind::SealedBranch { .. } => {
            let sealed = matches!(spec.support.space, SpatialSupport::SealedWorld { .. });
            let ceil = if sealed {
                EvidenceClass::Derived
            } else if matches!(spec.family, MeasurandFamily::Counterfactual { .. }) {
                EvidenceClass::Elicited
            } else {
                EvidenceClass::ModelledCalibrated
            };
            (t.digest, ceil, false)
        }
        TransformKind::Preserve => (t.digest, EvidenceClass::Measured, false),
    };

    // Enforce INV-CLAIM-4 ceiling on Real individual Counterfactual (<= Elicited).
    let ceiling = if matches!(spec.family, MeasurandFamily::Counterfactual { .. })
        && !matches!(spec.support.space, SpatialSupport::SealedWorld { .. })
    {
        crate::claim::evidence::meet(&ceiling, &EvidenceClass::Elicited)
    } else {
        ceiling
    };

    let enclosure_certified = !unstated_card && t.certified_enclosure.is_some();
    let cap = TransformCap::derived(transform_digest, ceiling, enclosure_certified);

    // NL-3: accept only VerifiedHumanAct values matching verb.scope (B3D-WP-02b-26).
    let matched_acts: Vec<VerifiedHumanAct> = attestations
        .iter()
        .filter(|act| act.scope() == verb.scope)
        .cloned()
        .collect();
    let human_act_ids: Vec<HumanActId> = matched_acts
        .iter()
        .map(|a| a.act())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    // Assemble sorted unique direct provenance edges (spilling to CAS past 64).
    let edges: Vec<ProvenanceEdge> = inputs
        .iter()
        .map(|i| ProvenanceEdge {
            input: i.claim.id,
            kind: i.edge,
        })
        .collect();
    let mut docs = spec.docs;
    if let TransformKind::ConversionCard(card) = &t.kind {
        let src = card.source().clone();
        if !docs.contains(&src) {
            docs.push(src);
        }
    }
    let prepared = ProvenanceNode::from_edges(edges, cap.transform(), human_act_ids, docs)
        .map_err(|e| e.usage_refusal())?;
    let (provenance, provenance_spill) = prepared.into_parts();

    let draft = ClaimDraft {
        world,
        subject: spec.subject,
        measurand: spec.measurand,
        family: spec.family,
        qty: spec.qty,
        support: spec.support,
        additivity: spec.additivity,
        repr,
        epistemic: spec.epistemic,
        absence: spec.absence,
        uu: spec.uu,
        validity: spec.validity,
        provenance,
        provenance_spill: provenance_spill.clone(),
        confidentiality,
        origin: spec.origin,
        forecast: spec.forecast,
        time: spec.time,
        determinism: spec.determinism,
        supersedes: spec.supersedes,
    };

    let input_claims: Vec<&Claim> = inputs.iter().map(|i| i.claim).collect();
    let claim = Claim::new(draft, &input_claims, cap)?;

    // Check INV-CLAIM-4 on the constructed Real Counterfactual class (never above Elicited).
    if matches!(claim.family, MeasurandFamily::Counterfactual { .. })
        && !matches!(claim.support.space, SpatialSupport::SealedWorld { .. })
        && !matches!(
            claim.evidence(),
            EvidenceClass::Elicited | EvidenceClass::Assumed | EvidenceClass::Assertion
        )
    {
        return Err(Refusal::at(
            REF_104,
            "family.counterfactual.requires-elicited-flip-margin-or-population-effect",
        )
        .expect("fixed 104 refusal"));
    }

    // Compute dated ClaimAssessment via the sole assessment engine (INV-CLAIM-3).
    // NL-1 colour and NL-4 Contract calibration meet use Value/Selection inputs;
    // NL-5 state conjunction uses all inputs.
    let vs_assessments: Vec<&ClaimAssessment> = vs_inputs.iter().map(|i| i.assessment).collect();
    let all_assessments: Vec<&ClaimAssessment> = inputs.iter().map(|i| i.assessment).collect();

    let assessment = assess_derived(
        &claim,
        ctx.at.clone(),
        &vs_assessments,
        &all_assessments,
        &AssessEvidence {
            calibration: ctx.own_calibration,
            acts: &matched_acts,
            facts: ctx.facts,
        },
        t.estimator.clone(),
        t.certified_enclosure,
        unstated_card,
    )?;

    Ok(Derived {
        claim,
        assessment,
        provenance_spill,
    })
}

fn check_family_transition(
    from: &MeasurandFamily,
    to: &MeasurandFamily,
    kind: &TransformKind,
) -> Result<(), Refusal> {
    match kind {
        TransformKind::ExactRenderer { rule } => {
            measurand::change_family(from, to, Some(FamilyTransform::Renderer { rule }))
        }
        TransformKind::ConversionCard(card) => {
            measurand::change_family(from, to, Some(FamilyTransform::Card(card)))
        }
        TransformKind::CausalRecord { record, .. } => {
            let allowed = matches!(from, MeasurandFamily::World)
                && matches!(to, MeasurandFamily::PopulationEffect { evidence } if evidence == record);
            if allowed {
                Ok(())
            } else {
                Err(Refusal::at(REF_113, "family.transform").expect("fixed 113 refusal"))
            }
        }
        TransformKind::SealedBranch { branch } => {
            measurand::change_family(from, to, Some(FamilyTransform::Branch(*branch)))
        }
        TransformKind::Preserve
        | TransformKind::DesignEstimator
        | TransformKind::ModelKernel { .. } => measurand::change_family(from, to, None),
    }
}

#[cfg(test)]
mod tests;
