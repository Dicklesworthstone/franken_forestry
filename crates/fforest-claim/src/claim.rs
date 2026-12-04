//! K0 rules from §7.4–7.5: immutable content-addressed `Claim`, `TransformCap`,
//! `ClaimCard`, FMT-CLAIM-1/2 codecs, evidence meets, typed intervals, state
//! assessment, contract calibration inheritance, provenance, and support.
//!
//! An evidence label is not measurement authority.

pub mod assess;
pub mod calibration;
pub mod card;
pub mod codec;
pub mod color;
pub mod conservation;
pub mod evidence;
pub mod guard;
pub mod interval;
pub mod map;
pub mod provenance;
pub mod representation;
pub mod state;
pub mod support;

pub use assess::{
    AssessAt, AssessEvidence, Authority, CalibEvidenceKind, CalibrationEvidence, ClaimAssessment,
    StateFacts, VerifiedHumanAct, assess, claim_scope,
};
pub use calibration::{CalibrationFlag, NotCalibReason};
pub use card::ClaimCard;
pub use color::Color;
pub use evidence::EdgeKind;
pub use fforest_core::units::EvidenceClass;
pub use guard::{Grade, disclosure, disclosure_assessed, render_with_grade};
pub use interval::{ClaimInterval, IntervalEnds, IntervalKind, IntervalScope};
pub use map::{
    MapOutcome, MapRequest, map, map_edition, map_registered, map_request, map_with_context,
    units_map_json, units_map_request_json,
};
pub use provenance::{
    PreparedProvenance, ProvenanceEdge, ProvenanceError, ProvenanceNode, ResolvedProvenance,
};
pub use representation::{ClaimShapeError, CodeClass, CodeClassTable, Representation};
pub use state::{AbsenceClass, KnowledgeState};
pub use support::{Additivity, Support};

use crate::measurand::MeasurandFamily;
use crate::uu::UuTerm;
use fforest_core::authz::Label;
use fforest_core::ids::{ClaimId, Digest32, ForecastRef, Principal, SubjectRef, WorldKind};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_110, REF_218, Refusal};
use fforest_core::time::TemporalStamp;
use fforest_core::units::{MeasurandId, QtySpec, ValidityBox};
use std::collections::{BTreeMap, BTreeSet};

/// Epistemic status of a claim (§7.4).
///
/// Declaration-order FMT-CLAIM-2 tags: `KnownKnown = 0`, `KnownUnknown = 1`,
/// `Unmodelled = 2`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EpistemicStatus {
    KnownKnown,
    KnownUnknown,
    Unmodelled,
}

/// Capability token authorising a transform's evidence ceiling and leaf
/// enclosure certification mark (B3D-WP-01a-55, B3D-WP-01a-70).
///
/// The only public constructor is [`TransformCap::assertion`], which caps
/// evidence at `Assertion` and sets `enclosure_certified = false`.
///
/// Struct literals and `TransformCap::leaf` are unreachable from downstream
/// crates:
///
/// ```compile_fail
/// use fforest_claim::claim::TransformCap;
/// use fforest_core::ids::Digest32;
/// use fforest_core::units::EvidenceClass;
/// let _ = TransformCap {
///     transform: Digest32([0; 32]),
///     ceiling: EvidenceClass::Measured,
///     enclosure_certified: true,
/// };
/// ```
///
/// ```compile_fail
/// use fforest_claim::claim::TransformCap;
/// use fforest_core::ids::Digest32;
/// use fforest_core::units::EvidenceClass;
/// let _ = TransformCap::leaf(Digest32([0; 32]), EvidenceClass::Measured, true);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransformCap {
    transform: Digest32,
    ceiling: EvidenceClass,
    enclosure_certified: bool,
}

impl TransformCap {
    /// The single public capability mint: bottom ceiling (`Assertion`) and
    /// `enclosure_certified = false`.
    pub fn assertion(transform: Digest32) -> Self {
        Self {
            transform,
            ceiling: EvidenceClass::Assertion,
            enclosure_certified: false,
        }
    }

    /// Crate-private capability mint for BD-050 `derive` and in-crate tests.
    #[allow(dead_code)]
    pub(crate) fn derived(
        transform: Digest32,
        ceiling: EvidenceClass,
        enclosure_certified: bool,
    ) -> Self {
        Self {
            transform,
            ceiling,
            enclosure_certified,
        }
    }

    /// Leaf capability constructor (B3D-WP-01a-55, B3D-WP-01a-70). Remains
    /// crate-private until WP-02/WP-03 ingest/ledger leaf callers land under
    /// `xtask check-caps` enforcement.
    #[allow(dead_code)]
    pub(crate) fn leaf(
        transform: Digest32,
        ceiling: EvidenceClass,
        enclosure_certified: bool,
    ) -> Self {
        Self {
            transform,
            ceiling,
            enclosure_certified,
        }
    }

    pub const fn transform(&self) -> Digest32 {
        self.transform
    }

    pub fn ceiling(&self) -> &EvidenceClass {
        &self.ceiling
    }

    pub const fn enclosure_certified(&self) -> bool {
        self.enclosure_certified
    }
}

/// Caller-supplied fields for [`Claim::new`]. `id`, `evidence` and
/// `enclosure_certified` are derived by the constructor and never supplied by
/// callers.
///
/// For claims with more than 64 direct inputs (`provenance.cas_edges().is_some()`),
/// attach the canonical spill payload in `provenance_spill` so `Claim::new` can
/// authenticate the complete input roster against `cas_edges` before computing
/// NL-2 evidence.
#[derive(Clone, Debug, PartialEq)]
pub struct ClaimDraft {
    pub world: WorldKind,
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
    pub provenance: ProvenanceNode,
    pub provenance_spill: Option<Vec<u8>>,
    pub confidentiality: Label,
    pub origin: Principal,
    pub forecast: Option<ForecastRef>,
    pub time: TemporalStamp,
    pub determinism: DeterminismClass,
    pub supersedes: Option<ClaimId>,
}

/// Immutable, content-addressed claim body (plan §7.4, FMT-CLAIM-2).
///
/// `Claim::new` is the only constructor; `supersedes` is the only change path.
/// `Claim` exposes no `&mut self` method, no setter and no `with_*` builder.
/// Encoding re-derives `id` from the canonical body and refuses 218 if any
/// public field was mutated locally after construction.
///
/// Struct literals cannot construct a `Claim`:
///
/// ```compile_fail
/// use fforest_claim::claim::Claim;
/// fn forge(c: Claim) -> Claim {
///     Claim { ..c }
/// }
/// ```
///
/// Private evidence fields cannot be overwritten:
///
/// ```compile_fail
/// use fforest_claim::claim::{Claim, EvidenceClass};
/// fn launder(c: &mut Claim) {
///     c.evidence = EvidenceClass::Measured;
/// }
/// ```
///
/// ```compile_fail
/// use fforest_claim::claim::Claim;
/// fn forge_enclosure(c: &mut Claim) {
///     c.enclosure_certified = true;
/// }
/// ```
///
/// No mutable setter exists:
///
/// ```compile_fail
/// use fforest_claim::claim::Claim;
/// use fforest_core::units::QtySpec;
/// fn edit(c: &mut Claim, qty: QtySpec) {
///     c.set_qty(qty);
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    pub id: ClaimId,
    pub world: WorldKind,
    pub subject: SubjectRef,
    pub measurand: MeasurandId,
    pub family: MeasurandFamily,
    pub qty: QtySpec,
    pub support: Support,
    pub additivity: Additivity,
    pub repr: Representation,
    pub epistemic: EpistemicStatus,
    evidence: EvidenceClass,
    enclosure_certified: bool,
    pub absence: Option<AbsenceClass>,
    pub uu: Option<UuTerm>,
    pub validity: ValidityBox,
    pub provenance: ProvenanceNode,
    pub confidentiality: Label,
    pub origin: Principal,
    pub forecast: Option<ForecastRef>,
    pub time: TemporalStamp,
    pub determinism: DeterminismClass,
    pub supersedes: Option<ClaimId>,
}

impl Claim {
    /// Construct a canonical `Claim` (FMT-CLAIM-2), deriving `evidence` from
    /// NL-2 (`meet(meet_all(Value|Selection inputs), cap.ceiling)` or
    /// `cap.ceiling` for leaves), copying `enclosure_certified` from `cap`,
    /// validating all fields, and deriving `id` over the canonical body.
    pub fn new(draft: ClaimDraft, inputs: &[&Claim], cap: TransformCap) -> Result<Self, Refusal> {
        if cap.transform() != draft.provenance.transform() {
            return Err(
                Refusal::at(REF_110, "claim.cap.transform").expect("fixed usage refusal")
            );
        }

        let resolved = draft
            .provenance
            .resolve(draft.provenance_spill.as_deref())
            .map_err(|e| e.usage_refusal())?;

        let mut edge_ids = BTreeSet::new();
        for edge in resolved.edges() {
            edge_ids.insert(edge.input);
        }

        let mut input_map: BTreeMap<ClaimId, &Claim> = BTreeMap::new();
        for &input in inputs {
            input.verify()?;
            if !edge_ids.contains(&input.id) {
                return Err(
                    Refusal::at(REF_110, "claim.inputs.unknown_edge").expect("fixed usage refusal")
                );
            }
            if let Some(prev) = input_map.insert(input.id, input)
                && prev != input
            {
                return Err(Refusal::at(REF_110, "claim.inputs.duplicate")
                    .expect("fixed usage refusal"));
            }
        }

        let mut class_inputs = Vec::new();
        for edge in resolved.class_inputs() {
            let Some(&input) = input_map.get(&edge.input) else {
                return Err(
                    Refusal::at(REF_110, "claim.inputs.missing_edge").expect("fixed usage refusal")
                );
            };
            class_inputs.push((edge.kind, input.evidence()));
        }

        let evidence = evidence::compose(class_inputs, cap.ceiling());
        let enclosure_certified = cap.enclosure_certified();

        draft
            .repr
            .check_unit(draft.qty.unit)
            .map_err(|e| e.usage_refusal())?;

        let mut claim = Self {
            id: ClaimId(Digest32([0; 32])),
            world: draft.world,
            subject: draft.subject,
            measurand: draft.measurand,
            family: draft.family,
            qty: draft.qty,
            support: draft.support,
            additivity: draft.additivity,
            repr: draft.repr,
            epistemic: draft.epistemic,
            evidence,
            enclosure_certified,
            absence: draft.absence,
            uu: draft.uu,
            validity: draft.validity,
            provenance: draft.provenance,
            confidentiality: draft.confidentiality,
            origin: draft.origin,
            forecast: draft.forecast,
            time: draft.time,
            determinism: draft.determinism,
            supersedes: draft.supersedes,
        };

        let body = codec::encode_v2_body(&claim).map_err(|_| {
            Refusal::at(REF_110, "claim.draft.shape").expect("fixed usage refusal")
        })?;
        claim.id = codec::claim_id_v2(&body);
        Ok(claim)
    }

    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }

    pub const fn enclosure_certified(&self) -> bool {
        self.enclosure_certified
    }

    /// Re-validate every field and verify that `self.id` still matches the
    /// BLAKE3 derive-key digest of the canonical FMT-CLAIM-2 body.
    pub fn verify(&self) -> Result<(), Refusal> {
        let body = codec::encode_v2_body(self)?;
        let derived = codec::claim_id_v2(&body);
        if derived != self.id {
            return Err(
                Refusal::at(REF_218, "claim.id.mismatch").expect("fixed digest-mismatch refusal")
            );
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_decoded(
        id: ClaimId,
        world: WorldKind,
        subject: SubjectRef,
        measurand: MeasurandId,
        family: MeasurandFamily,
        qty: QtySpec,
        support: Support,
        additivity: Additivity,
        repr: Representation,
        epistemic: EpistemicStatus,
        evidence: EvidenceClass,
        enclosure_certified: bool,
        absence: Option<AbsenceClass>,
        uu: Option<UuTerm>,
        validity: ValidityBox,
        provenance: ProvenanceNode,
        confidentiality: Label,
        origin: Principal,
        forecast: Option<ForecastRef>,
        time: TemporalStamp,
        determinism: DeterminismClass,
        supersedes: Option<ClaimId>,
    ) -> Self {
        Self {
            id,
            world,
            subject,
            measurand,
            family,
            qty,
            support,
            additivity,
            repr,
            epistemic,
            evidence,
            enclosure_certified,
            absence,
            uu,
            validity,
            provenance,
            confidentiality,
            origin,
            forecast,
            time,
            determinism,
            supersedes,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::claim::interval::{IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope};
    use crate::claim::support::{ExtBy, SpatialSupport, Support, TemporalSupport};
    use fforest_core::ids::{
        AoaId, BaselineId, CELL_CLAIM, MethodEditionId, StandId, TenantId,
    };
    use fforest_core::time::{
        ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
    };
    use fforest_core::units::{
        BasisSet, BasisTag, ExactQty, Interval, MeasUnit, QuantityKind, ValidityBox,
    };

    pub(crate) fn sample_draft(unit: MeasUnit) -> ClaimDraft {
        let transform = Digest32([0x42; 32]);
        let prep = ProvenanceNode::from_edges(vec![], transform, vec![], vec![]).unwrap();
        let (provenance, provenance_spill) = prep.into_parts();
        let bases: BasisSet = [BasisTag::Solid, BasisTag::InsideBark].into_iter().collect();
        let valid = Interval::new(
            ForestTime::from_micros(1_700_000_000_000_000),
            ForestTime::from_micros(1_700_086_400_000_000),
        )
        .unwrap();
        let bounds = TimeBounds::new(
            ForestTime::from_micros(1_700_000_000_000_000),
            ForestTime::from_micros(1_700_000_100_000_000),
            TimeEvidence {
                source: TimeSource::Publisher,
                receipt: None,
            },
        )
        .unwrap();
        let interval = ClaimInterval::new(
            IntervalEnds::Closed {
                lo: ExactQty::new(1180, 0, unit),
                hi: ExactQty::new(1240, 0, unit),
            },
            IntervalKind::Enclosure,
            None,
            IntervalMetadata {
                target: Digest32([1; 32]),
                population: Digest32([2; 32]),
                horizon: TimeInterval::new(
                    ForestTime::from_micros(100),
                    ForestTime::from_micros(200),
                )
                .unwrap(),
                conditioning: Digest32([3; 32]),
                method: Digest32([4; 32]),
                scope: IntervalScope::Marginal,
            },
            unit,
        )
        .unwrap();

        ClaimDraft {
            world: WorldKind::Real {
                tenant: TenantId::new("syn-north").unwrap(),
            },
            subject: SubjectRef(Digest32([0x10; 32])),
            measurand: MeasurandId::new(
                QuantityKind::Volume,
                MethodEditionId::new("fia.v1").unwrap(),
                bases.clone(),
            )
            .unwrap(),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit,
                bases,
                scale: Some(0),
            },
            support: Support {
                landbase: None,
                space: SpatialSupport::Stand(StandId::new("stand-S").unwrap()),
                time: TemporalSupport::Instant(ForestTime::from_micros(1_700_000_000_000_000)),
                cluster: None,
            },
            additivity: Additivity::Extensive { by: ExtBy::Volume },
            repr: Representation::Interval(interval),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: None,
            validity: ValidityBox::new(vec![]).unwrap(),
            provenance,
            provenance_spill,
            confidentiality: Label::public(),
            origin: Principal::Baseline {
                id: BaselineId::new("base-1").unwrap(),
            },
            forecast: None,
            time: TemporalStamp {
                valid,
                collected: None,
                available: bounds,
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: 1,
                    at: bounds,
                },
                vintage: None,
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        }
    }

    fn make_leaf(tag: u8, ceiling: EvidenceClass, enc: bool) -> Claim {
        let mut draft = sample_draft(MeasUnit(11));
        draft.subject = SubjectRef(Digest32([tag; 32]));
        let cap = TransformCap::derived(draft.provenance.transform(), ceiling, enc);
        Claim::new(draft, &[], cap).unwrap()
    }

    #[test]
    fn new_sets_evidence_from_inputs() {
        let measured = make_leaf(1, EvidenceClass::Measured, true);
        let derived_in = make_leaf(2, EvidenceClass::Derived, false);
        let assertion_audit = make_leaf(3, EvidenceClass::Assertion, false);

        let transform = Digest32([0x77; 32]);
        let prep = ProvenanceNode::from_edges(
            vec![
                ProvenanceEdge {
                    input: measured.id,
                    kind: EdgeKind::Value,
                },
                ProvenanceEdge {
                    input: derived_in.id,
                    kind: EdgeKind::Selection,
                },
                ProvenanceEdge {
                    input: assertion_audit.id,
                    kind: EdgeKind::Audit,
                },
            ],
            transform,
            vec![],
            vec![],
        )
        .unwrap();
        let (prov, spill) = prep.into_parts();
        let mut draft = sample_draft(MeasUnit(11));
        draft.provenance = prov;
        draft.provenance_spill = spill;

        let cap = TransformCap::derived(transform, EvidenceClass::Derived, false);
        let out = Claim::new(draft, &[&measured, &derived_in, &assertion_audit], cap).unwrap();
        assert_eq!(out.evidence(), &EvidenceClass::Derived);
    }

    #[test]
    fn new_rejects_inputs_not_in_edges() {
        let stray = make_leaf(9, EvidenceClass::Measured, false);
        let draft = sample_draft(MeasUnit(11));
        let cap = TransformCap::assertion(draft.provenance.transform());
        let err = Claim::new(draft, &[&stray], cap).unwrap_err();
        assert_eq!(err.code().0, 110);
    }

    #[test]
    fn cap_transform_must_match_provenance() {
        let draft = sample_draft(MeasUnit(11));
        let wrong_cap = TransformCap::assertion(Digest32([0xFF; 32]));
        let err = Claim::new(draft, &[], wrong_cap).unwrap_err();
        assert_eq!(err.code().0, 110);
    }

    #[test]
    fn leaf_evidence_is_ceiling() {
        let draft_a = sample_draft(MeasUnit(11));
        let cap_a = TransformCap::assertion(draft_a.provenance.transform());
        let c_a = Claim::new(draft_a, &[], cap_a).unwrap();
        assert_eq!(c_a.evidence(), &EvidenceClass::Assertion);
        assert!(!c_a.enclosure_certified());

        let draft_m = sample_draft(MeasUnit(11));
        let cap_m = TransformCap::derived(
            draft_m.provenance.transform(),
            EvidenceClass::Measured,
            true,
        );
        let c_m = Claim::new(draft_m, &[], cap_m).unwrap();
        assert_eq!(c_m.evidence(), &EvidenceClass::Measured);
        assert!(c_m.enclosure_certified());
    }

    #[test]
    fn ceiling_caps_meet() {
        let measured = make_leaf(10, EvidenceClass::Measured, true);
        let transform = Digest32([0x55; 32]);
        let prep = ProvenanceNode::from_edges(
            vec![ProvenanceEdge {
                input: measured.id,
                kind: EdgeKind::Value,
            }],
            transform,
            vec![],
            vec![],
        )
        .unwrap();
        let (prov, spill) = prep.into_parts();
        let mut draft = sample_draft(MeasUnit(11));
        draft.provenance = prov;
        draft.provenance_spill = spill;

        let cap = TransformCap::derived(transform, EvidenceClass::ModelledUncalibrated, false);
        let out = Claim::new(draft, &[&measured], cap).unwrap();
        assert_eq!(out.evidence(), &EvidenceClass::ModelledUncalibrated);
    }

    #[test]
    fn transferred_inputs_meet_mu() {
        let ta = make_leaf(
            11,
            EvidenceClass::Transferred {
                aoa: AoaId(Digest32([0x0A; 32])),
            },
            false,
        );
        let tb = make_leaf(
            12,
            EvidenceClass::Transferred {
                aoa: AoaId(Digest32([0x0B; 32])),
            },
            false,
        );
        let transform = Digest32([0x66; 32]);
        let prep = ProvenanceNode::from_edges(
            vec![
                ProvenanceEdge {
                    input: ta.id,
                    kind: EdgeKind::Value,
                },
                ProvenanceEdge {
                    input: tb.id,
                    kind: EdgeKind::Value,
                },
            ],
            transform,
            vec![],
            vec![],
        )
        .unwrap();
        let (prov, spill) = prep.into_parts();
        let mut draft = sample_draft(MeasUnit(11));
        draft.provenance = prov;
        draft.provenance_spill = spill;

        let cap = TransformCap::derived(transform, EvidenceClass::Measured, false);
        let out = Claim::new(draft, &[&ta, &tb], cap).unwrap();
        assert_eq!(out.evidence(), &EvidenceClass::ModelledUncalibrated);
    }

    #[test]
    fn enclosure_mark_copied() {
        let d0 = sample_draft(MeasUnit(11));
        let ca = Claim::new(d0, &[], TransformCap::assertion(Digest32([0x42; 32]))).unwrap();
        assert!(!ca.enclosure_certified());

        let c_false = make_leaf(20, EvidenceClass::Measured, false);
        let c_true = make_leaf(20, EvidenceClass::Measured, true);
        assert!(!c_false.enclosure_certified());
        assert!(c_true.enclosure_certified());
        assert_ne!(c_false.id, c_true.id);

        let b_false = codec::encode_v2(&c_false).unwrap();
        let b_true = codec::encode_v2(&c_true).unwrap();
        assert_eq!(b_false.len(), b_true.len());
        let diffs: Vec<usize> = b_false
            .iter()
            .zip(b_true.iter())
            .enumerate()
            .filter_map(|(i, (a, b))| (a != b).then_some(i))
            .collect();
        assert_eq!(diffs.len(), 1);
        let idx = diffs[0];
        assert_eq!(b_false[idx], 0);
        assert_eq!(b_true[idx], 1);
        // Immediately preceded by `EvidenceClass::Measured` tag `0`.
        assert_eq!(b_false[idx - 1], 0);
    }

    #[test]
    fn supersede_creates_new_id() {
        let old = make_leaf(30, EvidenceClass::Measured, true);
        let old_id = old.id;
        let old_bytes = codec::encode_v2(&old).unwrap();

        let mut next_draft = sample_draft(MeasUnit(11));
        next_draft.subject = SubjectRef(Digest32([30; 32]));
        next_draft.supersedes = Some(old_id);
        let cap = TransformCap::derived(
            next_draft.provenance.transform(),
            EvidenceClass::Measured,
            true,
        );
        let newer = Claim::new(next_draft, &[], cap).unwrap();

        assert_eq!(old.id, old_id);
        assert_eq!(codec::encode_v2(&old).unwrap(), old_bytes);
        assert_eq!(newer.supersedes, Some(old_id));
        assert_ne!(newer.id, old.id);
    }

    #[test]
    fn local_mutation_fails_encode_218() {
        let mut c = make_leaf(40, EvidenceClass::Measured, true);
        c.subject = SubjectRef(Digest32([41; 32]));
        assert_eq!(c.verify().unwrap_err().code().0, 218);
        assert_eq!(codec::encode_v2(&c).unwrap_err().code().0, 218);
    }

    #[test]
    fn no_mut_self_api() {
        let src = include_str!("claim.rs");
        // Ignore everything inside `#[cfg(test)]` at the bottom of the file.
        let prod = src
            .split("#[cfg(test)]")
            .next()
            .expect("claim.rs has production code");
        let mut cursor = prod;
        let mut impl_blocks = 0usize;
        while let Some(pos) = cursor.find("impl Claim ") {
            let after = &cursor[pos..];
            let open = after.find('{').expect("impl Claim block has opening brace");
            let mut depth = 0usize;
            let mut end = open;
            for (i, ch) in after[open..].char_indices() {
                match ch {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            end = open + i + 1;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let block = &after[..end];
            assert!(
                !block.contains("&mut self"),
                "impl Claim must have no &mut self"
            );
            assert!(
                !block.contains("pub fn set_"),
                "impl Claim must have no pub fn set_*"
            );
            assert!(
                !block.contains("pub fn with_"),
                "impl Claim must have no pub fn with_*"
            );
            impl_blocks += 1;
            cursor = &after[end..];
        }
        assert!(impl_blocks >= 1, "expected at least one impl Claim block");
    }
}

#[cfg(test)]
mod map_props;
#[cfg(test)]
pub mod nl_props;
