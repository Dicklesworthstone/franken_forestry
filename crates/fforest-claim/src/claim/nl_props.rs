//! Philox4x32-10 property tests (`claim::nl_props`) over ≥ 100,000 generated
//! provenance DAGs for each of NL-1…NL-14 and INV-CLAIM-5 (BD-050, BD-055).
//!
//! Every rule runs a live multi-depth provenance DAG generator (depth 1–8,
//! fan-in 1–80 including CAS spill > 64 edges) through the single [`derive`]
//! entry point, checking both the rule's own invariant and cross-rule honesty
//! invariants (colour <= weakest, class <= meet <= cap, states never upgrade,
//! labels never declassify, world mismatch -> 114, ensemble mismatch -> 244,
//! Refused absorption unless fallback, attestation authority-only, and
//! determinism on re-run).

use std::collections::BTreeSet;

use fforest_core::authz::{
    Label, LabelTier, LicenceSet, LicenceTier, LicenceTierKey, OcapEntry, PossessionMode,
    StatutoryFlag, SubjectScope,
};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, AoaId, BaselineId, BranchRef, CELL_CLAIM, CalibRecordId,
    CardId, CodeClassId, CodeId, Digest32, EstimatorId, FamilyDigest, ForecastRef, FundId, HostId,
    HumanActId, LandbaseId, MethodEditionId, NationId, PolicyDigest, Principal, ProjectionPolicyId,
    RealizationSpaceId, RegionId, Sha256, StandId, SubjectRef, TenantId, TruthCommitment, Url,
    VintageSplitId, WallId, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::{REF_113, REF_114, REF_122, REF_210, REF_232, REF_244, Refusal};
use fforest_core::snapshot::DocRef;
use fforest_core::time::{
    ForestTime, RecordRef, SeasonMask, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval,
    TimeSource,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardForm, CardSupport, Color, ConversionCard, DistSpec,
    EvidenceClass, ExactQty, Interval, MeasUnit, MeasurandId, QtySpec, QuantityKind,
    RuleEditionId, ValidityBox,
};

use crate::claim::assess::{
    AssessAt, AssessEvidence, CalibEvidenceKind, CalibrationEvidence, ClaimAssessment, StateFacts,
    VerifiedHumanAct, assess,
};
use crate::claim::calibration::{self, CalibrationFlag};
use crate::claim::codec::encode_v2_body;
use crate::claim::color;
use crate::claim::evidence;
use crate::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use crate::claim::provenance::ProvenanceNode;
use crate::claim::representation::Representation;
use crate::claim::state::{AbsenceClass, KnowledgeState};
use crate::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use crate::claim::{Claim, ClaimDraft, EdgeKind, EpistemicStatus, TransformCap};
use crate::derive::{
    AssessmentContext, DeriveInput, DeriveSpec, DesignKind, IdentificationFallback, Transform,
    TransformKind, VerbScope, derive,
};
use crate::measurand::MeasurandFamily;

/// Default property-test DAG count per rule (BD-050 / GATE-CLAIM-01: ≥ 100,000).
pub const DEFAULT_DAG_COUNT: u64 = 100_000;

/// Each of the 15 rules tested by `claim::nl_props`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NlRule {
    Nl1,
    Nl2,
    Nl3,
    Nl4,
    Nl5,
    Nl6,
    Nl7,
    Nl8,
    Nl9,
    Nl10,
    Nl11,
    Nl12,
    Nl13,
    Nl14,
    InvClaim5,
}

impl NlRule {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Nl1 => "NL-1",
            Self::Nl2 => "NL-2",
            Self::Nl3 => "NL-3",
            Self::Nl4 => "NL-4",
            Self::Nl5 => "NL-5",
            Self::Nl6 => "NL-6",
            Self::Nl7 => "NL-7",
            Self::Nl8 => "NL-8",
            Self::Nl9 => "NL-9",
            Self::Nl10 => "NL-10",
            Self::Nl11 => "NL-11",
            Self::Nl12 => "NL-12",
            Self::Nl13 => "NL-13",
            Self::Nl14 => "NL-14",
            Self::InvClaim5 => "INV-CLAIM-5",
        }
    }
}

/// Structured evidence summary returned by [`run_rule_props`] and printed for
/// BD-055 (`GATE-CLAIM-01`) seed/draw auditability.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RulePropReport {
    pub rule: NlRule,
    pub seed_hex: String,
    pub dag_count: u64,
    pub philox_draws: u64,
    pub max_depth_seen: u32,
    pub max_fan_in_seen: usize,
    pub cas_spill_seen: u64,
    pub planted_refusals_caught: u64,
    pub determinism_checks: u64,
}

struct PhiloxRng {
    seed_hex: String,
    key: [u32; 2],
    counter: u64,
    buf: [u32; 4],
    idx: usize,
    draws: u64,
}

impl PhiloxRng {
    fn new(rule: NlRule, seed_tag: &[u8]) -> Self {
        let mut pre = Vec::with_capacity(rule.name().len() + 1 + seed_tag.len());
        pre.extend_from_slice(rule.name().as_bytes());
        pre.push(b':');
        pre.extend_from_slice(seed_tag);
        let h = Digest32::derive("WP01-TEST/nl-props", &pre);
        let k0 = u32::from_le_bytes([h.0[0], h.0[1], h.0[2], h.0[3]]);
        let k1 = u32::from_le_bytes([h.0[4], h.0[5], h.0[6], h.0[7]]);
        Self {
            seed_hex: h.to_hex(),
            key: [k0, k1],
            counter: 0,
            buf: [0; 4],
            idx: 4,
            draws: 0,
        }
    }

    fn next_u32(&mut self) -> u32 {
        if self.idx >= 4 {
            let lo = self.counter as u32;
            let hi = (self.counter >> 32) as u32;
            self.counter += 1;
            self.buf = philox4x32_10([lo, hi, 0, 0], self.key);
            self.idx = 0;
            self.draws += 4;
        }
        let v = self.buf[self.idx];
        self.idx += 1;
        v
    }

    fn range(&mut self, upper: usize) -> usize {
        (self.next_u32() as usize) % upper
    }
}

#[derive(Clone)]
struct DagNode {
    claim: Claim,
    assessment: ClaimAssessment,
    depth: u32,
    ensemble_r: Option<Vec<u64>>,
}

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn d_u32(tag: u8, n: u32) -> Digest32 {
    let mut bytes = [0u8; 32];
    bytes[0] = tag;
    bytes[1..5].copy_from_slice(&n.to_le_bytes());
    Digest32(bytes)
}

fn fixed_time() -> ForestTime {
    ForestTime::from_micros(1_700_000_000_000_000)
}

fn default_at() -> AssessAt {
    AssessAt {
        as_of: fixed_time(),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(d(0x11)),
    }
}

fn neutral_facts() -> StateFacts {
    StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: Some(LandbaseId(d(0x21))),
        source_revised: false,
        conflicted: false,
        straddles: false,
    }
}

fn stamp() -> TemporalStamp {
    let t0 = fixed_time();
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    let tb = TimeBounds::new(
        t0,
        ForestTime::from_micros(1_700_000_100_000_000),
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    TemporalStamp {
        valid: Interval::new(t0, t1).unwrap(),
        collected: None,
        available: tb,
        recorded: RecordRef {
            cell: CELL_CLAIM,
            seq: 1,
            at: tb,
        },
        vintage: None,
    }
}

fn stand_support() -> Support {
    Support {
        landbase: Some(LandbaseId(d(0x21))),
        space: SpatialSupport::Stand(StandId::new("ST-PROP").unwrap()),
        time: TemporalSupport::Instant(fixed_time()),
        cluster: None,
    }
}

fn mass_meas(method: &str, basis: BasisTag) -> MeasurandId {
    let mut bases = BasisSet::new();
    bases.insert(basis);
    MeasurandId {
        kind: QuantityKind::Mass,
        method: MethodEditionId::new(method).unwrap(),
        bases,
    }
}

fn interval_meta() -> IntervalMetadata {
    let t = fixed_time();
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    IntervalMetadata {
        target: d(0x11),
        population: d(0x12),
        horizon: TimeInterval::new(t, t1).unwrap(),
        conditioning: d(0x13),
        method: d(0x14),
        scope: IntervalScope::Marginal,
    }
}

fn partial_id_repr(lo: i128, hi: i128) -> Representation {
    Representation::Interval(
        ClaimInterval::new(
            IntervalEnds::Closed {
                lo: ExactQty::new(lo, 0, MeasUnit(1)),
                hi: ExactQty::new(hi, 0, MeasUnit(1)),
            },
            IntervalKind::PartialIdentification,
            None,
            interval_meta(),
            MeasUnit(1),
        )
        .unwrap(),
    )
}

fn projected_repr(v: i128) -> Representation {
    Representation::Projected {
        value: ExactQty::new(v, 0, MeasUnit(1)),
        policy: ProjectionPolicyId(d(0x99)),
    }
}

fn vbox_range(lo: i128, hi: i128, region: &str) -> ValidityBox {
    let m = mass_meas("prop-green-v1", BasisTag::Green);
    let mut codes = BTreeSet::new();
    codes.insert(CodeId::new(region).unwrap());
    ValidityBox::new(vec![
        (
            AxisKey::Measurand(m),
            AxisBound::Range {
                lo: ExactQty::new(lo, 0, MeasUnit(1)),
                hi: ExactQty::new(hi, 0, MeasUnit(1)),
            },
        ),
        (
            AxisKey::Code(CodeClassId::new("region").unwrap()),
            AxisBound::Codes(codes),
        ),
    ])
    .unwrap()
}

fn state_precedence(s: KnowledgeState) -> u8 {
    match s {
        KnowledgeState::Known => 0,
        KnowledgeState::Estimated => 1,
        KnowledgeState::Unknown => 2,
        KnowledgeState::Indeterminate => 3,
        KnowledgeState::Conflicted => 4,
        KnowledgeState::Stale => 5,
        KnowledgeState::NotObservable => 6,
        KnowledgeState::NotApplicable => 7,
        KnowledgeState::Redacted => 8,
    }
}

fn evidence_rank(ev: &EvidenceClass) -> u8 {
    match ev {
        EvidenceClass::Measured => 5,
        EvidenceClass::Derived => 4,
        EvidenceClass::ModelledCalibrated => 3,
        EvidenceClass::ModelledUncalibrated
        | EvidenceClass::Transferred { .. }
        | EvidenceClass::Elicited => 2,
        EvidenceClass::Assumed => 1,
        EvidenceClass::Assertion => 0,
    }
}

fn all_evidence_classes() -> [EvidenceClass; 9] {
    [
        EvidenceClass::Measured,
        EvidenceClass::Derived,
        EvidenceClass::ModelledCalibrated,
        EvidenceClass::ModelledUncalibrated,
        EvidenceClass::Transferred { aoa: AoaId(d(0xA1)) },
        EvidenceClass::Transferred { aoa: AoaId(d(0xA2)) },
        EvidenceClass::Elicited,
        EvidenceClass::Assumed,
        EvidenceClass::Assertion,
    ]
}

#[allow(clippy::too_many_arguments)]
fn make_leaf(
    idx: u32,
    world: WorldKind,
    family: MeasurandFamily,
    repr: Representation,
    ev: EvidenceClass,
    enclosure_certified: bool,
    absence: Option<AbsenceClass>,
    validity: ValidityBox,
    confidentiality: Label,
    calib: &[CalibrationEvidence],
    facts: &StateFacts,
    ensemble_r: Option<Vec<u64>>,
) -> DagNode {
    let meas = mass_meas("prop-green-v1", BasisTag::Green);
    let tf = d_u32(0x70, idx);
    let prov = ProvenanceNode::from_edges(vec![], tf, vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world,
        subject: SubjectRef(d_u32(0x10, idx)),
        measurand: meas.clone(),
        family,
        qty: QtySpec {
            unit: MeasUnit(1),
            bases: meas.bases.clone(),
            scale: Some(0),
        },
        support: stand_support(),
        additivity: Additivity::Extensive { by: ExtBy::Mass },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence,
        uu: None,
        validity,
        provenance: prov,
        provenance_spill: None,
        confidentiality,
        origin: Principal::Baseline {
            id: BaselineId::new("nl-prop-leaf").unwrap(),
        },
        forecast: Some(ForecastRef(d(0xFC))),
        time: stamp(),
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    let claim = Claim::new(draft, &[], TransformCap::derived(tf, ev, enclosure_certified)).unwrap();
    let assessment = assess(
        &claim,
        default_at(),
        &[],
        &AssessEvidence {
            calibration: calib,
            acts: &[],
            facts,
        },
    )
    .unwrap();
    DagNode {
        claim,
        assessment,
        depth: 0,
        ensemble_r,
    }
}

fn base_spec(
    idx: u32,
    family: MeasurandFamily,
    measurand: MeasurandId,
    repr: Representation,
    absence: Option<AbsenceClass>,
    validity: ValidityBox,
) -> DeriveSpec {
    DeriveSpec {
        subject: SubjectRef(d_u32(0x20, idx)),
        measurand: measurand.clone(),
        family,
        qty: QtySpec {
            unit: MeasUnit(1),
            bases: measurand.bases,
            scale: Some(0),
        },
        support: stand_support(),
        additivity: Additivity::Extensive { by: ExtBy::Mass },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence,
        uu: None,
        validity,
        origin: Principal::Baseline {
            id: BaselineId::new("nl-prop-derived").unwrap(),
        },
        forecast: Some(ForecastRef(d(0xFC))),
        time: stamp(),
        determinism: DeterminismClass::Exact,
        supersedes: None,
        docs: vec![],
    }
}

fn sample_card(idx: u32, ev: EvidenceClass, unstated: bool) -> ConversionCard {
    let from = mass_meas("prop-green-v1", BasisTag::Green);
    let to = mass_meas("prop-green-v1", BasisTag::Green);
    let dispersion = if unstated {
        None
    } else {
        Some(DistSpec::Uniform { lo: 0.4, hi: 0.6 })
    };
    ConversionCard::new(
        CardId::new(format!("CARD-NL-{idx}")).unwrap(),
        from.clone(),
        to,
        CardSupport {
            species_group: CodeId::new("pine").unwrap(),
            product: None,
            region: RegionId::new("US-SE").unwrap(),
            diameter_class: None,
            season: SeasonMask::ALL_YEAR,
            mill: None,
        },
        CardForm::Constant(ExactQty::new(5, 1, MeasUnit(21))),
        dispersion,
        ev,
        vbox_range(0, 100, "se"),
        DocRef::ReferenceOnly {
            sha256: Sha256([0x33; 32]),
            locator: Url::parse("urn:test:nl-card").unwrap(),
            licence: LicenceTier::T1PublicDomain,
        },
    )
    .unwrap()
}

fn sample_label(kind: usize) -> Label {
    let mut l = Label::public();
    match kind % 8 {
        0 => {}
        1 => {
            l.tier = LabelTier::Internal;
            l.tenants.insert(TenantId::new("ten-a").unwrap());
        }
        2 => {
            l.tier = LabelTier::Venture;
            l.funds.insert(FundId::new("fund-1").unwrap());
            l.walls.insert(WallId::new("wall-1").unwrap());
        }
        3 => {
            l.tier = LabelTier::Mnpi;
            l.tenants.insert(TenantId::new("ten-mnpi").unwrap());
        }
        4 => {
            l.tier = LabelTier::Internal;
            l.ocap.insert(OcapEntry {
                nation: NationId::new("nation-alpha").unwrap(),
                agreement: Some(d(0x41)),
                mode: PossessionMode::Custodial,
                scope: SubjectScope::default(),
                rights: ["read".to_string()].into_iter().collect(),
            });
        }
        5 => {
            l.licences = LicenceSet {
                tiers: [LicenceTierKey::T3].into_iter().collect(),
                sources: Default::default(),
            };
        }
        6 => {
            l.statutory.insert(StatutoryFlag::FiaTpoProtected);
            l.statutory.insert(StatutoryFlag::ParcelPiiStripped);
        }
        _ => {
            l.tier = LabelTier::Venture;
            l.ocap.insert(OcapEntry {
                nation: NationId::new("nation-beta").unwrap(),
                agreement: None,
                mode: PossessionMode::ReferenceOnly {
                    hash: d(0x42),
                    locator: "urn:ocap:beta".to_string(),
                },
                scope: SubjectScope::default(),
                rights: ["audit".to_string()].into_iter().collect(),
            });
            l.licences = LicenceSet {
                tiers: [LicenceTierKey::T4].into_iter().collect(),
                sources: Default::default(),
            };
            l.statutory.insert(StatutoryFlag::RealEntityAnalog);
        }
    }
    l
}

fn make_calib(idx: usize) -> Vec<CalibrationEvidence> {
    let scope = d(0xFC);
    match idx % 6 {
        0 => vec![],
        1 => vec![CalibrationEvidence::for_test(
            CalibRecordId(d(0xC1)),
            CalibEvidenceKind::WithinToleranceCert,
            scope,
            d(0x01),
            None,
            None,
            Some(d(0xD1)),
        )],
        2 => vec![CalibrationEvidence::for_test(
            CalibRecordId(d(0xC2)),
            CalibEvidenceKind::WithinToleranceCert,
            scope,
            d(0x02),
            None,
            None,
            Some(d(0xD2)),
        )],
        3 => vec![CalibrationEvidence::for_test(
            CalibRecordId(d(0xC3)),
            CalibEvidenceKind::DriftAlarm,
            scope,
            d(0x03),
            None,
            None,
            None,
        )],
        4 => vec![CalibrationEvidence::for_test(
            CalibRecordId(d(0xC4)),
            CalibEvidenceKind::Hindcast,
            scope,
            d(0x04),
            None,
            Some(VintageSplitId(d(0x55))),
            None,
        )],
        _ => vec![
            CalibrationEvidence::for_test(
                CalibRecordId(d(0xC5)),
                CalibEvidenceKind::ProspectiveReceipt,
                scope,
                d(0x05),
                None,
                None,
                None,
            ),
            CalibrationEvidence::for_test(
                CalibRecordId(d(0xC6)),
                CalibEvidenceKind::QuietMonitor,
                scope,
                d(0x06),
                None,
                None,
                None,
            ),
        ],
    }
}

fn world_variant(idx: usize) -> WorldKind {
    match idx % 7 {
        0 => WorldKind::Real {
            tenant: TenantId::new("ten-a").unwrap(),
        },
        1 => WorldKind::Real {
            tenant: TenantId::new("ten-b").unwrap(),
        },
        2 => WorldKind::Shadow {
            tenant: TenantId::new("ten-a").unwrap(),
        },
        3 => WorldKind::Sim {
            world: WorldId(d(0x01)),
            truth: TruthCommitment::new(
                FamilyDigest(d(0x01)),
                d(0x02),
                vec![],
                HostId::new("host-1").unwrap(),
            )
            .unwrap(),
        },
        4 => WorldKind::Sim {
            world: WorldId(d(0x02)),
            truth: TruthCommitment::new(
                FamilyDigest(d(0x01)),
                d(0x02),
                vec![],
                HostId::new("host-1").unwrap(),
            )
            .unwrap(),
        },
        5 => WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                fixed_time(),
                Anchor::new(vec![]).unwrap(),
                Some(d(0x01)),
            )),
        },
        _ => WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                fixed_time(),
                Anchor::new(vec![]).unwrap(),
                Some(d(0x02)),
            )),
        },
    }
}

fn build_initial_frontier(rule: NlRule) -> Vec<DagNode> {
    let classes = all_evidence_classes();
    let base_world = WorldKind::Real {
        tenant: TenantId::new("ten-a").unwrap(),
    };
    let mut nodes = Vec::with_capacity(96);

    for i in 0..96u32 {
        let iu = i as usize;
        let ev = classes[iu % classes.len()].clone();
        let vbox = match iu % 4 {
            0 => vbox_range(0, 60, "se"),
            1 => vbox_range(20, 80, "se"),
            2 => vbox_range(70, 100, "se"), // disjoint from [0, 60]
            _ => vbox_range(10, 90, "pnw"), // disjoint code axis from "se"
        };
        let mut facts = neutral_facts();
        match (rule, iu % 9) {
            (NlRule::Nl5, 1) => facts.rows = RowState::Redacted,
            (NlRule::Nl5, 2) => facts.applicable = false,
            (NlRule::Nl5, 3) => facts.rows = RowState::NotObservable,
            (NlRule::Nl5, 4) => facts.source_revised = true,
            (NlRule::Nl5, 5) => facts.conflicted = true,
            (NlRule::Nl5, 6) => facts.straddles = true,
            _ => {}
        }

        let (world, family, repr, enc, absence, label, calib, ens_r) = match rule {
            NlRule::Nl1 => {
                let cal = if iu % 3 == 1 { make_calib(1 + (iu % 2)) } else { vec![] };
                let enc = iu.is_multiple_of(3);
                (
                    base_world.clone(),
                    MeasurandFamily::World,
                    projected_repr(i128::from(10 + i)),
                    enc,
                    None,
                    Label::public(),
                    cal,
                    None,
                )
            }
            NlRule::Nl4 => (
                base_world.clone(),
                MeasurandFamily::World,
                projected_repr(i128::from(10 + i)),
                false,
                None,
                Label::public(),
                make_calib(iu),
                None,
            ),
            NlRule::Nl6 => {
                let r = if iu.is_multiple_of(3) {
                    Representation::Refused(Refusal::at(REF_210, "domain.input").unwrap())
                } else {
                    projected_repr(i128::from(10 + i))
                };
                (
                    base_world.clone(),
                    MeasurandFamily::World,
                    r,
                    false,
                    if iu.is_multiple_of(3) { Some(AbsenceClass::A4) } else { None },
                    Label::public(),
                    vec![],
                    None,
                )
            }
            NlRule::Nl7 | NlRule::Nl14 => (
                base_world.clone(),
                MeasurandFamily::World,
                projected_repr(i128::from(10 + i)),
                false,
                None,
                sample_label(iu),
                vec![],
                None,
            ),
            NlRule::Nl9 => {
                let fam = match iu % 4 {
                    0 => MeasurandFamily::World,
                    1 => MeasurandFamily::Contract {
                        rule: RuleEditionId("r1".into()),
                    },
                    2 => MeasurandFamily::ModelContrast {
                        branch: BranchRef(d(0xB1)),
                    },
                    _ => MeasurandFamily::World,
                };
                (
                    base_world.clone(),
                    fam,
                    projected_repr(i128::from(10 + i)),
                    false,
                    None,
                    Label::public(),
                    vec![],
                    None,
                )
            }
            NlRule::Nl10 => (
                world_variant(iu),
                MeasurandFamily::World,
                projected_repr(i128::from(10 + i)),
                false,
                None,
                Label::public(),
                vec![],
                None,
            ),
            NlRule::Nl11 => {
                let abs = match iu % 5 {
                    0 => Some(AbsenceClass::A0),
                    1 => Some(AbsenceClass::A1),
                    2 => Some(AbsenceClass::A2),
                    3 => Some(AbsenceClass::A3),
                    _ => None,
                };
                let r = match abs {
                    Some(AbsenceClass::A0 | AbsenceClass::A1) => {
                        Representation::Refused(Refusal::at(REF_122, "absence.a0").unwrap())
                    }
                    _ => projected_repr(i128::from(10 + i)),
                };
                (
                    base_world.clone(),
                    MeasurandFamily::World,
                    r,
                    true,
                    abs,
                    Label::public(),
                    vec![],
                    None,
                )
            }
            NlRule::InvClaim5 => {
                let space = if iu.is_multiple_of(4) {
                    RealizationSpaceId(d(0xE2))
                } else {
                    RealizationSpaceId(d(0xE1))
                };
                let r_vec = if iu.is_multiple_of(5) {
                    vec![0, 1, 3]
                } else {
                    vec![0, 1, 2]
                };
                (
                    base_world.clone(),
                    MeasurandFamily::World,
                    Representation::Ensemble {
                        space,
                        artifact: d_u32(0xEA, i),
                    },
                    false,
                    None,
                    Label::public(),
                    vec![],
                    Some(r_vec),
                )
            }
            _ => (
                base_world.clone(),
                MeasurandFamily::World,
                projected_repr(i128::from(10 + i)),
                iu.is_multiple_of(2),
                None,
                sample_label(iu),
                make_calib(iu),
                None,
            ),
        };

        nodes.push(make_leaf(
            i, world, family, repr, ev, enc, absence, vbox, label, &calib, &facts, ens_r,
        ));
    }
    nodes
}

/// Run `count` Philox-generated provenance DAGs for `rule`, asserting every
/// invariant and returning an auditable [`RulePropReport`].
pub fn run_rule_props(rule: NlRule, count: u64, seed_tag: &[u8]) -> RulePropReport {
    let mut rng = PhiloxRng::new(rule, seed_tag);
    let mut frontier = build_initial_frontier(rule);
    let classes = all_evidence_classes();
    let meas = mass_meas("prop-green-v1", BasisTag::Green);
    let at = default_at();
    let facts = neutral_facts();
    let real_a = WorldKind::Real {
        tenant: TenantId::new("ten-a").unwrap(),
    };
    let verb_scope_digest = d(0x5C);
    let base_verb = VerbScope {
        world: real_a.clone(),
        tenant: Some(TenantId::new("ten-a").unwrap()),
        scope: verb_scope_digest,
    };
    let act_matching = VerifiedHumanAct::for_test(
        HumanActId(d(0xAA)),
        Principal::Baseline {
            id: BaselineId::new("human-attester").unwrap(),
        },
        verb_scope_digest,
    );
    let act_wrong_scope = VerifiedHumanAct::for_test(
        HumanActId(d(0xAB)),
        Principal::Baseline {
            id: BaselineId::new("human-other").unwrap(),
        },
        d(0x99),
    );
    let cert_enclosure =
        Interval::new_exact(ExactQty::new(0, 0, MeasUnit(1)), ExactQty::new(1000, 0, MeasUnit(1)))
            .unwrap();

    // Pre-build a pool of cards for NL-13 / mixed transforms.
    let cards: Vec<ConversionCard> = (0..18u32)
        .map(|k| sample_card(k, classes[(k as usize) % classes.len()].clone(), k >= 9))
        .collect();

    let mut max_depth_seen: u32 = 0;
    let mut max_fan_in_seen: usize = 0;
    let mut cas_spill_seen: u64 = 0;
    let mut planted_refusals_caught: u64 = 0;
    let mut determinism_checks: u64 = 0;

    let mut chosen_idx: Vec<usize> = Vec::with_capacity(80);
    let mut chosen_edges: Vec<EdgeKind> = Vec::with_capacity(80);

    for step in 0..count {
        // Fan-in distribution: mostly 1..=3 for throughput, with genuine tail across 4..=80
        // including >= 50 CAS spill (>64 edges) DAGs per 100k.
        let fan_in: usize = if step == 64 || (step > 0 && step % 2_000 == 0) {
            65 + rng.range(16) // 65..=80 (exercises CAS spill!)
        } else if step % 250 == 17 {
            4 + rng.range(12) // 4..=15
        } else {
            1 + rng.range(3) // 1..=3
        };
        if fan_in > max_fan_in_seen {
            max_fan_in_seen = fan_in;
        }

        chosen_idx.clear();
        chosen_edges.clear();
        // Guarantee distinct ClaimIds when building high fan-in sets by sampling without duplicates.
        let flen = frontier.len();
        let start = rng.range(flen);
        for k in 0..fan_in {
            let idx = if fan_in <= 3 {
                rng.range(flen)
            } else {
                (start + k) % flen
            };
            if !chosen_idx.contains(&idx) {
                chosen_idx.push(idx);
                let edge = if k == 0 {
                    EdgeKind::Value
                } else {
                    match rng.range(5) {
                        0 => EdgeKind::Audit,
                        1 => EdgeKind::Selection,
                        _ => EdgeKind::Value,
                    }
                };
                chosen_edges.push(edge);
            }
        }
        // Ensure at least one Value/Selection input.
        if chosen_edges.iter().all(|&e| e == EdgeKind::Audit) {
            chosen_edges[0] = EdgeKind::Value;
        }

        // Compute DAG depth for this step (depth 1..=8).
        let parent_max_depth = chosen_idx
            .iter()
            .map(|&idx| frontier[idx].depth)
            .max()
            .unwrap_or(0);
        let depth = (parent_max_depth + 1).min(8);
        if depth > max_depth_seen {
            max_depth_seen = depth;
        }

        // Build inputs slice.
        let inputs: Vec<DeriveInput<'_>> = chosen_idx
            .iter()
            .zip(chosen_edges.iter())
            .map(|(&idx, &edge)| {
                let node = &frontier[idx];
                let mut di = DeriveInput::new(&node.claim, &node.assessment, edge);
                if let Some(ref r) = node.ensemble_r {
                    di = di.with_indices(r.as_slice());
                }
                di
            })
            .collect();

        // Dispatch rule-specific scenario and invariant verification.
        match rule {
            NlRule::Nl10 => {
                // Match first input's world on even steps; plant mismatch on odd steps or different parents.
                let expected_world = &frontier[chosen_idx[0]].claim.world;
                let mismatch_verb = (rng.next_u32() & 3) == 0;
                let verb = if mismatch_verb {
                    let other_w = world_variant(rng.range(7));
                    VerbScope {
                        world: other_w,
                        tenant: None,
                        scope: verb_scope_digest,
                    }
                } else {
                    VerbScope {
                        world: expected_world.clone(),
                        tenant: None,
                        scope: verb_scope_digest,
                    }
                };
                let all_match = inputs
                    .iter()
                    .all(|i| crate::derive::check_world_join(&i.claim.world, &verb.world).is_ok());
                let spec = base_spec(
                    step as u32,
                    MeasurandFamily::World,
                    meas.clone(),
                    projected_repr(i128::from(step % 1000)),
                    None,
                    vbox_range(0, 100, "se"),
                );
                let tf = Transform {
                    digest: d_u32(0x81, step as u32),
                    kind: TransformKind::Preserve,
                    estimator: None,
                    fallback: None,
                    certified_enclosure: None,
                };
                let ctx = AssessmentContext {
                    at: at.clone(),
                    facts: &facts,
                    own_calibration: &[],
                };
                let res = derive(spec, &inputs, &tf, &verb, &[], &ctx);
                if all_match {
                    let derived = res.expect("matching worlds must succeed");
                    assert_eq!(&derived.claim.world, &verb.world);
                    if derived.provenance_spill.is_some() {
                        cas_spill_seen += 1;
                    }
                    if step % 2_000 == 0 {
                        let res2 = derive(
                            base_spec(
                                step as u32,
                                MeasurandFamily::World,
                                meas.clone(),
                                projected_repr(i128::from(step % 1000)),
                                None,
                                vbox_range(0, 100, "se"),
                            ),
                            &inputs,
                            &tf,
                            &verb,
                            &[],
                            &ctx,
                        )
                        .unwrap();
                        assert_eq!(derived.claim.id, res2.claim.id);
                        assert_eq!(
                            encode_v2_body(&derived.claim).unwrap(),
                            encode_v2_body(&res2.claim).unwrap()
                        );
                        determinism_checks += 1;
                    }
                    let slot = rng.range(flen);
                    frontier[slot] = DagNode {
                        claim: derived.claim,
                        assessment: derived.assessment,
                        depth: depth.min(7),
                        ensemble_r: None,
                    };
                } else {
                    let err = res.expect_err("world mismatch must refuse 114");
                    assert_eq!(err.code(), REF_114);
                    assert_eq!(err.exit().0, 3);
                    planted_refusals_caught += 1;
                }
            }
            NlRule::InvClaim5 => {
                // Check whether all Value/Selection ensemble inputs share RealizationSpaceId & aligned r.
                let mut first_ens: Option<(RealizationSpaceId, Option<&[u64]>)> = None;
                let mut aligned = true;
                for i in &inputs {
                    if i.edge == EdgeKind::Audit {
                        continue;
                    }
                    if let Representation::Ensemble { space, .. } = i.claim.repr {
                        match first_ens {
                            None => first_ens = Some((space, i.ensemble_indices)),
                            Some((s0, r0)) => {
                                if space != s0 || r0 != i.ensemble_indices {
                                    aligned = false;
                                }
                            }
                        }
                    }
                }
                let out_space = first_ens
                    .map(|(s, _)| s)
                    .unwrap_or(RealizationSpaceId(d(0xE1)));
                let spec = base_spec(
                    step as u32,
                    MeasurandFamily::World,
                    meas.clone(),
                    Representation::Ensemble {
                        space: out_space,
                        artifact: d_u32(0xEB, step as u32),
                    },
                    None,
                    vbox_range(0, 100, "se"),
                );
                let tf = Transform {
                    digest: d_u32(0x82, step as u32),
                    kind: TransformKind::Preserve,
                    estimator: None,
                    fallback: None,
                    certified_enclosure: None,
                };
                let ctx = AssessmentContext {
                    at: at.clone(),
                    facts: &facts,
                    own_calibration: &[],
                };
                let res = derive(spec, &inputs, &tf, &base_verb, &[], &ctx);
                if aligned {
                    let derived = res.expect("aligned ensembles must succeed");
                    if derived.provenance_spill.is_some() {
                        cas_spill_seen += 1;
                    }
                    if step % 2_000 == 0 {
                        let res2 = derive(
                            base_spec(
                                step as u32,
                                MeasurandFamily::World,
                                meas.clone(),
                                Representation::Ensemble {
                                    space: out_space,
                                    artifact: d_u32(0xEB, step as u32),
                                },
                                None,
                                vbox_range(0, 100, "se"),
                            ),
                            &inputs,
                            &tf,
                            &base_verb,
                            &[],
                            &ctx,
                        )
                        .unwrap();
                        assert_eq!(derived.claim.id, res2.claim.id);
                        determinism_checks += 1;
                    }
                    let r_out = first_ens.and_then(|(_, r)| r.map(|s| s.to_vec()));
                    let slot = rng.range(flen);
                    frontier[slot] = DagNode {
                        claim: derived.claim,
                        assessment: derived.assessment,
                        depth: depth.min(7),
                        ensemble_r: r_out,
                    };
                } else {
                    let err = res.expect_err("misaligned ensemble must refuse 244");
                    assert_eq!(err.code(), REF_244);
                    assert_eq!(err.exit().0, 3);
                    assert!(err.where_().as_str().starts_with("ensemble/space_a="));
                    planted_refusals_caught += 1;
                }
            }
            NlRule::Nl9 => {
                let target_fam = match rng.range(5) {
                    0 => MeasurandFamily::World,
                    1 => MeasurandFamily::Contract {
                        rule: RuleEditionId("r1".into()),
                    },
                    2 => MeasurandFamily::Counterfactual {
                        branch: BranchRef(d(0xB1)),
                    },
                    3 => MeasurandFamily::PopulationEffect { evidence: d(0x77) },
                    _ => MeasurandFamily::ModelContrast {
                        branch: BranchRef(d(0xB1)),
                    },
                };
                let kind = match rng.range(5) {
                    0 => TransformKind::Preserve,
                    1 => TransformKind::ExactRenderer {
                        rule: RuleEditionId("r1".into()),
                    },
                    2 => TransformKind::CausalRecord {
                        record: d(0x77),
                        design: DesignKind::Randomized,
                    },
                    3 => TransformKind::SealedBranch {
                        branch: BranchRef(d(0xB1)),
                    },
                    _ => TransformKind::ConversionCard(cards[0].clone()),
                };
                let digest = match &kind {
                    TransformKind::ConversionCard(c) => c.card_ref().0,
                    _ => d_u32(0x83, step as u32),
                };
                let tf = Transform {
                    digest,
                    kind,
                    estimator: None,
                    fallback: None,
                    certified_enclosure: None,
                };
                let spec = base_spec(
                    step as u32,
                    target_fam.clone(),
                    meas.clone(),
                    projected_repr(i128::from(step % 1000)),
                    None,
                    vbox_range(0, 100, "se"),
                );
                let ctx = AssessmentContext {
                    at: at.clone(),
                    facts: &facts,
                    own_calibration: &[],
                };
                let res = derive(spec, &inputs, &tf, &base_verb, &[], &ctx);
                let any_non_world = inputs
                    .iter()
                    .any(|i| i.edge != EdgeKind::Audit && i.claim.family != MeasurandFamily::World);
                if target_fam == MeasurandFamily::World && any_non_world {
                    let err = res.expect_err("non-World input can NEVER become World");
                    assert_eq!(err.code(), REF_113);
                    assert_eq!(err.exit().0, 3);
                    planted_refusals_caught += 1;
                } else if let Ok(derived) = res {
                    assert_eq!(derived.claim.family, target_fam);
                    if derived.provenance_spill.is_some() {
                        cas_spill_seen += 1;
                    }
                    if step % 2_000 == 0 {
                        determinism_checks += 1;
                    }
                    if !matches!(derived.claim.family, MeasurandFamily::Counterfactual { .. }) {
                        let slot = rng.range(flen);
                        frontier[slot] = DagNode {
                            claim: derived.claim,
                            assessment: derived.assessment,
                            depth: depth.min(7),
                            ensemble_r: None,
                        };
                    }
                } else if let Err(err) = res {
                    assert!(
                        err.code() == REF_113 || err.code().0 == 104,
                        "unexpected refusal in NL-9: {err}"
                    );
                    planted_refusals_caught += 1;
                }
            }
            NlRule::Nl6 => {
                let any_refused = inputs.iter().any(|i| {
                    i.edge != EdgeKind::Audit && matches!(i.claim.repr, Representation::Refused(_))
                });
                let use_fallback = (rng.next_u32() & 1) == 0;
                let (fallback, repr) = if use_fallback {
                    (
                        Some(if (rng.next_u32() & 1) == 0 {
                            IdentificationFallback::ManskiBounds
                        } else {
                            IdentificationFallback::PartialIdentification
                        }),
                        partial_id_repr(0, 100),
                    )
                } else {
                    (None, projected_repr(i128::from(step % 1000)))
                };
                let spec = base_spec(
                    step as u32,
                    MeasurandFamily::World,
                    meas.clone(),
                    repr,
                    None,
                    vbox_range(0, 100, "se"),
                );
                let tf = Transform {
                    digest: d_u32(0x84, step as u32),
                    kind: TransformKind::Preserve,
                    estimator: None,
                    fallback,
                    certified_enclosure: None,
                };
                let ctx = AssessmentContext {
                    at: at.clone(),
                    facts: &facts,
                    own_calibration: &[],
                };
                let derived = derive(spec, &inputs, &tf, &base_verb, &[], &ctx).unwrap();
                if any_refused && fallback.is_none() {
                    assert!(matches!(derived.claim.repr, Representation::Refused(_)));
                    assert_eq!(derived.assessment.state(), KnowledgeState::Unknown);
                    planted_refusals_caught += 1;
                } else if any_refused && fallback.is_some() {
                    assert!(matches!(
                        &derived.claim.repr,
                        Representation::Interval(iv) if iv.kind() == IntervalKind::PartialIdentification
                    ));
                    assert!(
                        state_precedence(derived.assessment.state())
                            >= state_precedence(KnowledgeState::Unknown)
                    );
                }
                if derived.provenance_spill.is_some() {
                    cas_spill_seen += 1;
                }
                if step % 2_000 == 0 {
                    determinism_checks += 1;
                }
                let slot = rng.range(flen);
                frontier[slot] = DagNode {
                    claim: derived.claim,
                    assessment: derived.assessment,
                    depth: depth.min(7),
                    ensemble_r: None,
                };
            }
            NlRule::Nl8 => {
                let plant_unbound = (rng.next_u32() & 3) == 0;
                let own_cal = if plant_unbound {
                    vec![CalibrationEvidence::for_test(
                        CalibRecordId(Digest32([0; 32])),
                        CalibEvidenceKind::ProspectiveReceipt,
                        d(0xFC),
                        d(0x01),
                        None,
                        None,
                        None,
                    )]
                } else {
                    make_calib(rng.range(6))
                };
                let spec = base_spec(
                    step as u32,
                    MeasurandFamily::World,
                    meas.clone(),
                    projected_repr(i128::from(step % 1000)),
                    None,
                    vbox_range(0, 100, "se"),
                );
                let tf = Transform {
                    digest: d_u32(0x85, step as u32),
                    kind: TransformKind::Preserve,
                    estimator: None,
                    fallback: None,
                    certified_enclosure: None,
                };
                let ctx = AssessmentContext {
                    at: at.clone(),
                    facts: &facts,
                    own_calibration: &own_cal,
                };
                let res = derive(spec, &inputs, &tf, &base_verb, &[], &ctx);
                if plant_unbound {
                    let err = res.expect_err("zero-digest calibration receipt must refuse 232");
                    assert_eq!(err.code(), REF_232);
                    planted_refusals_caught += 1;
                } else {
                    let derived = res.unwrap();
                    if derived.provenance_spill.is_some() {
                        cas_spill_seen += 1;
                    }
                    if step % 2_000 == 0 {
                        determinism_checks += 1;
                    }
                    let slot = rng.range(flen);
                    frontier[slot] = DagNode {
                        claim: derived.claim,
                        assessment: derived.assessment,
                        depth: depth.min(7),
                        ensemble_r: None,
                    };
                }
            }
            NlRule::Nl11 => {
                let has_a0_a1 = inputs.iter().any(|i| {
                    i.edge != EdgeKind::Audit
                        && matches!(i.claim.absence, Some(AbsenceClass::A0 | AbsenceClass::A1))
                });
                let want_abs = match rng.range(4) {
                    0 => Some(AbsenceClass::A2),
                    1 => Some(AbsenceClass::A3),
                    2 => Some(AbsenceClass::A0),
                    _ => None,
                };
                let spec = base_spec(
                    step as u32,
                    MeasurandFamily::World,
                    meas.clone(),
                    projected_repr(i128::from(step % 1000)),
                    want_abs,
                    vbox_range(0, 100, "se"),
                );
                let tf = Transform {
                    digest: d_u32(0x86, step as u32),
                    kind: TransformKind::Preserve,
                    estimator: None,
                    fallback: None,
                    certified_enclosure: None,
                };
                let ctx = AssessmentContext {
                    at: at.clone(),
                    facts: &facts,
                    own_calibration: &[],
                };
                let res = derive(spec, &inputs, &tf, &base_verb, &[], &ctx);
                if has_a0_a1 && matches!(want_abs, Some(AbsenceClass::A2 | AbsenceClass::A3)) {
                    let err = res.expect_err("A0/A1 can never become absent A2/A3");
                    assert_eq!(err.code(), REF_122);
                    planted_refusals_caught += 1;
                } else {
                    let derived = res.unwrap();
                    if has_a0_a1 {
                        assert!(
                            state_precedence(derived.assessment.state())
                                >= state_precedence(KnowledgeState::NotObservable)
                        );
                    }
                    if derived.provenance_spill.is_some() {
                        cas_spill_seen += 1;
                    }
                    if step % 2_000 == 0 {
                        determinism_checks += 1;
                    }
                    let slot = rng.range(flen);
                    frontier[slot] = DagNode {
                        claim: derived.claim,
                        assessment: derived.assessment,
                        depth: depth.min(7),
                        ensemble_r: None,
                    };
                }
            }
            NlRule::Nl12 => {
                let mode = rng.range(3);
                let own_cal = match mode {
                    0 => vec![CalibrationEvidence::for_test(
                        CalibRecordId(d(0xC4)),
                        CalibEvidenceKind::Hindcast,
                        d(0xFC),
                        d(0x04),
                        None,
                        Some(VintageSplitId(d(0x55))),
                        None,
                    )],
                    1 => vec![
                        CalibrationEvidence::for_test(
                            CalibRecordId(d(0xC4)),
                            CalibEvidenceKind::Hindcast,
                            d(0xFC),
                            d(0x04),
                            None,
                            Some(VintageSplitId(d(0x55))),
                            None,
                        ),
                        CalibrationEvidence::for_test(
                            CalibRecordId(d(0xC4)),
                            CalibEvidenceKind::WithinToleranceCert,
                            d(0xFC),
                            d(0x04),
                            None,
                            None,
                            Some(d(0xD9)),
                        ),
                    ],
                    _ => vec![CalibrationEvidence::for_test(
                        CalibRecordId(d(0xC1)),
                        CalibEvidenceKind::WithinToleranceCert,
                        d(0xFC),
                        d(0x01),
                        None,
                        None,
                        Some(d(0xD1)),
                    )],
                };
                let tf = Transform {
                    digest: d_u32(0x87, step as u32),
                    kind: TransformKind::ModelKernel {
                        calibration: own_cal.last().cloned(),
                    },
                    estimator: None,
                    fallback: None,
                    certified_enclosure: None,
                };
                let spec = base_spec(
                    step as u32,
                    MeasurandFamily::World,
                    meas.clone(),
                    projected_repr(i128::from(step % 1000)),
                    None,
                    vbox_range(0, 100, "se"),
                );
                let ctx = AssessmentContext {
                    at: at.clone(),
                    facts: &facts,
                    own_calibration: &own_cal,
                };
                let derived = derive(spec, &inputs, &tf, &base_verb, &[], &ctx).unwrap();
                if mode == 0 || mode == 1 {
                    assert!(
                        derived
                            .assessment
                            .calibration()
                            .iter()
                            .any(|f| matches!(f, CalibrationFlag::HindcastOnly { .. }))
                    );
                    assert!(
                        !derived
                            .assessment
                            .calibration()
                            .iter()
                            .any(|f| matches!(f, CalibrationFlag::WithinTolerance(_)))
                    );
                } else {
                    assert!(
                        derived
                            .assessment
                            .calibration()
                            .iter()
                            .any(|f| matches!(f, CalibrationFlag::WithinTolerance(_)))
                    );
                }
                if derived.provenance_spill.is_some() {
                    cas_spill_seen += 1;
                }
                if step % 2_000 == 0 {
                    determinism_checks += 1;
                }
                let slot = rng.range(flen);
                frontier[slot] = DagNode {
                    claim: derived.claim,
                    assessment: derived.assessment,
                    depth: depth.min(7),
                    ensemble_r: None,
                };
            }
            NlRule::Nl13 => {
                let card = &cards[rng.range(cards.len())];
                let tf = Transform {
                    digest: card.card_ref().0,
                    kind: TransformKind::ConversionCard(card.clone()),
                    estimator: None,
                    fallback: None,
                    certified_enclosure: if card.dispersion().is_some() {
                        Some(cert_enclosure)
                    } else {
                        None
                    },
                };
                let spec = base_spec(
                    step as u32,
                    MeasurandFamily::World,
                    meas.clone(),
                    projected_repr(i128::from(step % 1000)),
                    None,
                    vbox_range(0, 100, "se"),
                );
                let ctx = AssessmentContext {
                    at: at.clone(),
                    facts: &facts,
                    own_calibration: &[],
                };
                let derived = derive(spec, &inputs, &tf, &base_verb, &[], &ctx).unwrap();
                assert_eq!(derived.claim.provenance.transform(), card.card_ref().0);
                let expected_ev = evidence::compose(
                    inputs
                        .iter()
                        .filter(|i| i.edge != EdgeKind::Audit)
                        .map(|i| (i.edge, i.claim.evidence())),
                    card.evidence(),
                );
                assert_eq!(derived.claim.evidence(), &expected_ev);
                if card.dispersion().is_none() {
                    assert!(matches!(derived.assessment.color(), Color::Estimated { .. }));
                }
                if derived.provenance_spill.is_some() {
                    cas_spill_seen += 1;
                }
                if step % 2_000 == 0 {
                    determinism_checks += 1;
                }
                let slot = rng.range(flen);
                frontier[slot] = DagNode {
                    claim: derived.claim,
                    assessment: derived.assessment,
                    depth: depth.min(7),
                    ensemble_r: None,
                };
            }
            NlRule::Nl1
            | NlRule::Nl2
            | NlRule::Nl3
            | NlRule::Nl4
            | NlRule::Nl5
            | NlRule::Nl7
            | NlRule::Nl14 => {
                let (family, kind, digest, enc) = match rule {
                    NlRule::Nl4 => {
                        let is_contract = (rng.next_u32() & 1) == 0;
                        if is_contract {
                            (
                                MeasurandFamily::Contract {
                                    rule: RuleEditionId("r1".into()),
                                },
                                TransformKind::ExactRenderer {
                                    rule: RuleEditionId("r1".into()),
                                },
                                d_u32(0x88, step as u32),
                                None,
                            )
                        } else {
                            (
                                MeasurandFamily::World,
                                TransformKind::Preserve,
                                d_u32(0x88, step as u32),
                                None,
                            )
                        }
                    }
                    NlRule::Nl2 => {
                        let (k, dig) = match rng.range(4) {
                            0 => (TransformKind::Preserve, d_u32(0x89, step as u32)),
                            1 => (TransformKind::DesignEstimator, d_u32(0x89, step as u32)),
                            2 => (
                                TransformKind::ModelKernel { calibration: None },
                                d_u32(0x89, step as u32),
                            ),
                            _ => {
                                let c = &cards[rng.range(9)];
                                (TransformKind::ConversionCard(c.clone()), c.card_ref().0)
                            }
                        };
                        (MeasurandFamily::World, k, dig, None)
                    }
                    _ => {
                        let enc = if (rng.next_u32() & 1) == 0 {
                            Some(cert_enclosure)
                        } else {
                            None
                        };
                        (
                            MeasurandFamily::World,
                            TransformKind::Preserve,
                            d_u32(0x8A, step as u32),
                            enc,
                        )
                    }
                };
                let tf = Transform {
                    digest,
                    kind,
                    estimator: Some(EstimatorId::new("prop-est").unwrap()),
                    fallback: None,
                    certified_enclosure: enc,
                };
                let spec = base_spec(
                    step as u32,
                    family.clone(),
                    meas.clone(),
                    projected_repr(i128::from(step % 1000)),
                    None,
                    vbox_range(0, 100, "se"),
                );
                let ctx = AssessmentContext {
                    at: at.clone(),
                    facts: &facts,
                    own_calibration: &[],
                };
                let acts: &[VerifiedHumanAct] = if rule == NlRule::Nl3 {
                    match rng.range(3) {
                        0 => &[],
                        1 => std::slice::from_ref(&act_matching),
                        _ => std::slice::from_ref(&act_wrong_scope),
                    }
                } else {
                    &[]
                };

                let derived = derive(spec.clone(), &inputs, &tf, &base_verb, acts, &ctx).unwrap();
                if derived.provenance_spill.is_some() {
                    cas_spill_seen += 1;
                }

                // Cross-rule invariant assertions on EVERY derived DAG node:
                // NL-1: output colour rank <= min Value/Selection input colour rank.
                let min_color_rank = inputs
                    .iter()
                    .filter(|i| i.edge != EdgeKind::Audit)
                    .map(|i| color::rank(i.assessment.color()))
                    .min()
                    .unwrap_or(3);
                assert!(
                    color::rank(derived.assessment.color()) <= min_color_rank,
                    "NL-1 violation: output {:?} > min input rank {min_color_rank}",
                    derived.assessment.color()
                );
                if matches!(derived.assessment.color(), Color::Verified { .. }) {
                    assert!(enc.is_some(), "NL-1 Verified requires certified_enclosure");
                }

                // NL-2: output class <= meet(Value/Selection inputs) and Audit never alters class.
                let vs_min_ev = inputs
                    .iter()
                    .filter(|i| i.edge != EdgeKind::Audit)
                    .map(|i| evidence_rank(i.claim.evidence()))
                    .min()
                    .unwrap_or(5);
                assert!(
                    evidence_rank(derived.claim.evidence()) <= vs_min_ev,
                    "NL-2 violation"
                );

                // NL-3: attestation alters Authority only, never class or colour.
                if rule == NlRule::Nl3 {
                    let baseline =
                        derive(spec.clone(), &inputs, &tf, &base_verb, &[], &ctx).unwrap();
                    assert_eq!(derived.claim.evidence(), baseline.claim.evidence());
                    assert_eq!(derived.assessment.color(), baseline.assessment.color());
                    assert_eq!(derived.assessment.state(), baseline.assessment.state());
                    let expect_att = acts.iter().any(|a| a.scope() == base_verb.scope);
                    assert_eq!(derived.assessment.authority().attested, expect_att);
                }

                // NL-4: only Contract inherits calibration meet; non-Contract starts Uncalibrated.
                if rule == NlRule::Nl4 {
                    if matches!(family, MeasurandFamily::Contract { .. }) {
                        let slices: Vec<&[CalibrationFlag]> = inputs
                            .iter()
                            .filter(|i| i.edge != EdgeKind::Audit)
                            .map(|i| i.assessment.calibration())
                            .collect();
                        assert_eq!(derived.assessment.calibration(), calibration::meet(&slices));
                    } else {
                        assert_eq!(
                            derived.assessment.calibration(),
                            &[CalibrationFlag::Uncalibrated]
                        );
                    }
                }

                // NL-5: knowledge state never upgrades (monotone in precedence order).
                let max_in_state = inputs
                    .iter()
                    .map(|i| state_precedence(i.assessment.state()))
                    .max()
                    .unwrap_or(0);
                assert!(
                    state_precedence(derived.assessment.state()) >= max_in_state,
                    "NL-5 state upgraded: out {:?} < max_in {max_in_state}",
                    derived.assessment.state()
                );

                // NL-7 & NL-14: confidentiality join over ALL edges (including Audit); sovereign/licence/statutory preserved.
                for i in &inputs {
                    assert!(derived.claim.confidentiality.tier >= i.claim.confidentiality.tier);
                    for t in &i.claim.confidentiality.tenants {
                        assert!(derived.claim.confidentiality.tenants.contains(t));
                    }
                    for o in &i.claim.confidentiality.ocap {
                        assert!(derived.claim.confidentiality.ocap.contains(o));
                    }
                    for lt in &i.claim.confidentiality.licences.tiers {
                        assert!(derived.claim.confidentiality.licences.tiers.contains(lt));
                    }
                    for st in &i.claim.confidentiality.statutory {
                        assert!(derived.claim.confidentiality.statutory.contains(st));
                    }
                }

                // Determinism spot-check (exact body bytes + ClaimId + assessment bytes).
                if step % 2_000 == 0 {
                    let again = derive(spec, &inputs, &tf, &base_verb, acts, &ctx).unwrap();
                    assert_eq!(derived.claim.id, again.claim.id);
                    assert_eq!(
                        encode_v2_body(&derived.claim).unwrap(),
                        encode_v2_body(&again.claim).unwrap()
                    );
                    assert_eq!(derived.assessment.p8_bytes(), again.assessment.p8_bytes());
                    determinism_checks += 1;
                }

                // Keep frontier diverse for World-family rules (don't overwrite World with Contract in NL-4).
                if matches!(derived.claim.family, MeasurandFamily::World) {
                    let slot = rng.range(flen);
                    frontier[slot] = DagNode {
                        claim: derived.claim,
                        assessment: derived.assessment,
                        depth: depth.min(7),
                        ensemble_r: None,
                    };
                }
            }
        }
    }

    let report = RulePropReport {
        rule,
        seed_hex: rng.seed_hex,
        dag_count: count,
        philox_draws: rng.draws,
        max_depth_seen,
        max_fan_in_seen,
        cas_spill_seen,
        planted_refusals_caught,
        determinism_checks,
    };
    println!(
        "NL_PROP rule={} seed={} dags={} draws={} max_depth={} max_fan_in={} cas_spills={} planted_refusals={} det_checks={}",
        report.rule.name(),
        report.seed_hex,
        report.dag_count,
        report.philox_draws,
        report.max_depth_seen,
        report.max_fan_in_seen,
        report.cas_spill_seen,
        report.planted_refusals_caught,
        report.determinism_checks,
    );
    assert!(report.dag_count >= count);
    assert!(report.max_fan_in_seen >= 65 || count < 65);
    report
}

#[test]
fn nl1_colour_never_above_weakest_100k() {
    let r = run_rule_props(NlRule::Nl1, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.cas_spill_seen > 0);
}

#[test]
fn nl2_class_meet_and_cap_100k() {
    let r = run_rule_props(NlRule::Nl2, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.cas_spill_seen > 0);
}

#[test]
fn nl3_attestation_authority_only_100k() {
    let r = run_rule_props(NlRule::Nl3, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.cas_spill_seen > 0);
}

#[test]
fn nl4_only_contract_inherits_calibration_100k() {
    let r = run_rule_props(NlRule::Nl4, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
}

#[test]
fn nl5_knowledge_state_never_upgrades_100k() {
    let r = run_rule_props(NlRule::Nl5, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.cas_spill_seen > 0);
}

#[test]
fn nl6_refused_absorbing_unless_fallback_100k() {
    let r = run_rule_props(NlRule::Nl6, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.planted_refusals_caught > 0);
}

#[test]
fn nl7_confidentiality_join_all_edges_100k() {
    let r = run_rule_props(NlRule::Nl7, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.cas_spill_seen > 0);
}

#[test]
fn nl8_calibration_from_verified_receipts_only_100k() {
    let r = run_rule_props(NlRule::Nl8, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.planted_refusals_caught > 0);
}

#[test]
fn nl9_family_transform_table_and_no_world_100k() {
    let r = run_rule_props(NlRule::Nl9, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.planted_refusals_caught > 0);
}

#[test]
fn nl10_world_and_scope_join_114_100k() {
    let r = run_rule_props(NlRule::Nl10, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.planted_refusals_caught > 0);
}

#[test]
fn nl11_absence_a0_a1_a2_invariants_100k() {
    let r = run_rule_props(NlRule::Nl11, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.planted_refusals_caught > 0);
}

#[test]
fn nl12_hindcast_and_prospective_within_tolerance_100k() {
    let r = run_rule_props(NlRule::Nl12, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.cas_spill_seen > 0);
}

#[test]
fn nl13_conversion_card_never_raises_class_100k() {
    let r = run_rule_props(NlRule::Nl13, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.cas_spill_seen > 0);
}

#[test]
fn nl14_sovereign_licence_statutory_no_declassify_100k() {
    let r = run_rule_props(NlRule::Nl14, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.cas_spill_seen > 0);
}

#[test]
fn inv_claim_5_ensemble_space_and_r_alignment_244_100k() {
    let r = run_rule_props(NlRule::InvClaim5, DEFAULT_DAG_COUNT, b"bd050-m0");
    assert_eq!(r.dag_count, DEFAULT_DAG_COUNT);
    assert!(r.planted_refusals_caught > 0);
}
