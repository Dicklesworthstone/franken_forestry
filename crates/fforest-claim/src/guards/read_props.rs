//! Philox4x32-10 property tests for §7.5 claim-read guards (`guards::read_props`,
//! BD-051).
//!
//! Verifies:
//! 1. `check_world(claim, verb_world, ClaimUse::Combined)` passes iff the NL-10
//!    world-join table says the worlds are identical (`world.join(verb) == Some(_)`),
//!    and `ClaimUse::CitedOnly` always passes.
//! 2. `render_value(claim, assessment)` NEVER emits a numeric `Value(ClaimCard)`
//!    unless `assessment.state()` is `Known` or `Estimated` and the
//!    representation is not `Refused` (INV-CLAIM-3 rendering side).

use fforest_core::authz::{Label, LabelTier};
use fforest_core::canonical::Value;
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, BaselineId, CELL_CLAIM, Digest32, FamilyDigest, HostId,
    LandbaseId, MethodEditionId, PolicyDigest, Principal, ProjectionPolicyId, StandId, SubjectRef,
    TenantId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::{REF_105, Refusal};
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    BasisSet, BasisTag, EvidenceClass, ExactQty, Interval, MeasUnit, MeasurandId, QtySpec,
    QuantityKind, ValidityBox,
};

use crate::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use crate::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use crate::claim::provenance::ProvenanceNode;
use crate::claim::representation::Representation;
use crate::claim::state::{AbsenceClass, KnowledgeState};
use crate::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use crate::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use crate::guards::read::{ClaimUse, Rendered, check_world, render_value};
use crate::measurand::MeasurandFamily;

struct PhiloxStream {
    key: [u32; 2],
    counter: u64,
}

impl PhiloxStream {
    fn new(k0: u32, k1: u32) -> Self {
        Self {
            key: [k0, k1],
            counter: 0,
        }
    }

    fn next(&mut self) -> [u32; 4] {
        let lo = self.counter as u32;
        let hi = (self.counter >> 32) as u32;
        self.counter += 1;
        philox4x32_10([lo, hi, 0, 0], self.key)
    }
}

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn world_from_tag(tag: u32) -> WorldKind {
    let tenants = ["ten-a", "ten-b", "ten-c"];
    match tag % 12 {
        0..=2 => WorldKind::Real {
            tenant: TenantId::new(tenants[(tag % 3) as usize]).unwrap(),
        },
        3..=5 => WorldKind::Shadow {
            tenant: TenantId::new(tenants[(tag % 3) as usize]).unwrap(),
        },
        6..=8 => {
            let s = (tag % 3) as u8 + 1;
            WorldKind::Sim {
                world: WorldId(d(s)),
                truth: TruthCommitment::new(
                    FamilyDigest(d(s)),
                    d(s + 10),
                    vec![],
                    HostId::new("sealer-1").unwrap(),
                )
                .unwrap(),
            }
        }
        _ => {
            let r = (tag % 3) as u8 + 1;
            WorldKind::Replay {
                as_of: AnchorRef::new(AnchorPoint::new(
                    ForestTime::from_micros(1_700_000_000_000_000 + i64::from(r) * 1_000),
                    Anchor::new(vec![]).unwrap(),
                    Some(d(r)),
                )),
            }
        }
    }
}

fn make_claim(world: WorldKind, repr: Representation, absence: Option<AbsenceClass>, label: Label) -> Claim {
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    let mut bases = BasisSet::new();
    bases.insert(BasisTag::OvenDry);
    let meas = MeasurandId {
        kind: QuantityKind::Mass,
        method: MethodEditionId::new("prop-v1").unwrap(),
        bases: bases.clone(),
    };
    let tf = d(0x44);
    let prov = ProvenanceNode::from_edges(vec![], tf, vec![], vec![]).unwrap();
    let (node, spill) = prov.into_parts();
    let tb = TimeBounds::new(
        t0,
        t0,
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let draft = ClaimDraft {
        world,
        subject: SubjectRef(d(0x11)),
        measurand: meas,
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: MeasUnit(11),
            bases,
            scale: Some(0),
        },
        support: Support {
            landbase: Some(LandbaseId(d(0x22))),
            space: SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
            time: TemporalSupport::Instant(t0),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence,
        uu: None,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance: node,
        provenance_spill: spill,
        confidentiality: label,
        origin: Principal::Baseline {
            id: BaselineId::new("prop").unwrap(),
        },
        forecast: None,
        time: TemporalStamp {
            valid: Interval::new(t0, t1).unwrap(),
            collected: None,
            available: tb,
            recorded: RecordRef {
                cell: CELL_CLAIM,
                seq: 1,
                at: tb,
            },
            vintage: None,
        },
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    Claim::new(draft, &[], TransformCap::derived(tf, EvidenceClass::Measured, true)).unwrap()
}

fn value_contains_any_number(v: &Value) -> bool {
    match v {
        Value::Int(_) | Value::BigInt(_) | Value::BigUInt(_) | Value::Float(_) => true,
        Value::Array(items) => items.iter().any(value_contains_any_number),
        Value::Object(entries) => entries.iter().any(|(_, x)| value_contains_any_number(x)),
        Value::Null | Value::Bool(_) | Value::Str(_) => false,
    }
}

#[test]
fn check_world_matches_nl10_table_prop() {
    let mut rng = PhiloxStream::new(0x0051_0001, 0xA11C_E051);
    let repr = Representation::Projected {
        value: ExactQty::new(100, 0, MeasUnit(11)),
        policy: ProjectionPolicyId(d(0x33)),
    };
    for _ in 0..2_000 {
        let [w1, w2, _, _] = rng.next();
        let claim_world = world_from_tag(w1);
        let verb_world = world_from_tag(w2);
        let claim = make_claim(claim_world.clone(), repr.clone(), None, Label::public());

        // B3D-FINAL-02: CitedOnly never fires 114.
        assert!(check_world(&claim, &verb_world, ClaimUse::CitedOnly).is_ok());

        // Combined passes iff NL-10 join succeeds (identical worlds).
        let expected_ok = claim_world.join(&verb_world).is_some();
        let res = check_world(&claim, &verb_world, ClaimUse::Combined);
        assert_eq!(res.is_ok(), expected_ok);
        if let Err(refusal) = res {
            assert_eq!(refusal.code().0, 114);
            assert_eq!(refusal.exit().0, 3);
            let loc = refusal.where_().as_str();
            assert!(
                matches!(loc, "world.kind" | "world.instance" | "world.tenant"),
                "unexpected locator {loc}"
            );
        }
    }
}

#[test]
fn render_value_never_emits_number_unless_known_or_estimated_prop() {
    let mut rng = PhiloxStream::new(0x0051_0002, 0xB0B0_0051);
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    let at = AssessAt {
        as_of: t0,
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(d(0x99)),
    };
    let world = WorldKind::Real {
        tenant: TenantId::new("ten-a").unwrap(),
    };
    for _ in 0..2_000 {
        let [r0, r1, r2, _] = rng.next();
        let repr = match r0 % 4 {
            0 => Representation::Projected {
                value: ExactQty::new(1_000 + i128::from(r0 % 500), 0, MeasUnit(11)),
                policy: ProjectionPolicyId(d(0x33)),
            },
            1 => Representation::Interval(
                ClaimInterval::new(
                    IntervalEnds::Closed {
                        lo: ExactQty::new(900, 0, MeasUnit(11)),
                        hi: ExactQty::new(1100, 0, MeasUnit(11)),
                    },
                    IntervalKind::Enclosure,
                    None,
                    IntervalMetadata {
                        target: d(1),
                        population: d(2),
                        horizon: TimeInterval::new(t0, t1).unwrap(),
                        conditioning: d(3),
                        method: d(4),
                        scope: IntervalScope::Marginal,
                    },
                    MeasUnit(11),
                )
                .unwrap(),
            ),
            2 => Representation::Interval(
                ClaimInterval::new(
                    IntervalEnds::Closed {
                        lo: ExactQty::new(0, 0, MeasUnit(11)),
                        hi: ExactQty::new(100, 0, MeasUnit(11)),
                    },
                    IntervalKind::PartialIdentification,
                    None,
                    IntervalMetadata {
                        target: d(1),
                        population: d(2),
                        horizon: TimeInterval::new(t0, t1).unwrap(),
                        conditioning: d(3),
                        method: d(4),
                        scope: IntervalScope::Marginal,
                    },
                    MeasUnit(11),
                )
                .unwrap(),
            ),
            _ => Representation::Refused(Refusal::at(REF_105, "prop.refused").unwrap()),
        };

        let absence = match r1 % 6 {
            0 => None,
            1 => Some(AbsenceClass::A0),
            2 => Some(AbsenceClass::A1),
            3 => Some(AbsenceClass::A2),
            4 => Some(AbsenceClass::A3),
            _ => Some(AbsenceClass::A4),
        };
        let label = if (r1 >> 4) & 1 == 1 {
            let mut l = Label::public();
            l.tier = LabelTier::Mnpi;
            l
        } else {
            Label::public()
        };
        let is_refused_repr = matches!(repr, Representation::Refused(_));
        let claim = make_claim(world.clone(), repr, absence, label);

        let facts = StateFacts {
            rows: match r2 % 3 {
                0 => RowState::Emitted,
                1 => RowState::NotObservable,
                _ => RowState::Redacted,
            },
            applicable: (r2 >> 3) & 1 == 1,
            expires: if (r2 >> 4) & 1 == 1 {
                Some(t0)
            } else {
                None
            },
            landbase: Some(LandbaseId(d(0x22))),
            source_revised: (r2 >> 5) & 1 == 1,
            conflicted: (r2 >> 6) & 1 == 1,
            straddles: (r2 >> 7) & 1 == 1,
        };
        let ev = AssessEvidence {
            facts: &facts,
            calibration: &[],
            acts: &[],
        };
        let assessment = assess(&claim, at.clone(), &[], &ev).unwrap();
        let rendered = render_value(&claim, &assessment);

        if is_refused_repr {
            assert!(matches!(rendered, Rendered::Refused(_)));
        } else if matches!(
            assessment.state(),
            KnowledgeState::Known | KnowledgeState::Estimated
        ) {
            assert!(matches!(rendered, Rendered::Value(_)));
        } else {
            let Rendered::State(st) = &rendered else {
                panic!("non-usable state {:?} rendered as {:?}", assessment.state(), rendered);
            };
            assert_eq!(*st, assessment.state());
            let val = rendered.to_value();
            assert!(
                !value_contains_any_number(&val),
                "G-EXEC leaked numeric field for non-usable state {:?}: {val:?}",
                st
            );
        }
    }
}
