//! Philox4x32-10 property tests for INV-ENV-2 (`envelope_summary::fold_props`,
//! BD-052):
//! - `weakest_class <=` every claim's class (under NL-2 meet: `meet(weakest, c) == weakest`);
//! - `weakest_color.rank() <=` every claim's colour rank;
//! - removing a claim never lowers `weakest_class` (`meet(after, before) == before`);
//! - adding a claim never turns `decision_grade` from `false` to `true` unless
//!   `EmptyData` was the sole failing condition;
//! - `decision_grade == non_decision_reasons.is_empty()`;
//! - permuting `data` leaves `EpistemicFold::to_env_json()` byte-identical.

use fforest_core::authz::Label;
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, AoaId, BaselineId, CELL_CLAIM, CalibRecordId, Digest32, FamilyDigest, HostId,
    LandbaseId, MethodEditionId, PolicyDigest, Principal, ProjectionPolicyId, StandId, SubjectRef,
    TenantId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource,
};
use fforest_core::units::{
    BasisSet, BasisTag, EvidenceClass, ExactQty, Interval, MeasUnit, MeasurandId, QtySpec,
    QuantityKind, Ratio, RuleEditionId, ValidityBox,
};

use crate::claim::assess::{
    AssessAt, AssessEvidence, CalibEvidenceKind, CalibrationEvidence, ClaimAssessment, StateFacts,
    assess, claim_scope,
};
use crate::claim::color;
use crate::claim::evidence;
use crate::claim::provenance::ProvenanceNode;
use crate::claim::representation::Representation;
use crate::claim::state::AbsenceClass;
use crate::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use crate::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use crate::envelope_summary::{
    CalCertScope, CeilingId, FoldInputs, NonDecisionReason, SealerState, summarize_for_scope,
};
use crate::measurand::MeasurandFamily;
use crate::uu::UuTerm;

struct Philox {
    key: [u32; 2],
    counter: u64,
}

impl Philox {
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

fn make_random_claim(seed: [u32; 4]) -> (Claim, ClaimAssessment) {
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    let tb = TimeBounds::new(
        t0,
        t0,
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let mut bases = BasisSet::new();
    bases.insert(BasisTag::OvenDry);
    let meas = MeasurandId {
        kind: QuantityKind::Mass,
        method: MethodEditionId::new("fold-prop-v1").unwrap(),
        bases: bases.clone(),
    };
    let ev = match seed[0] % 8 {
        0 => EvidenceClass::Measured,
        1 => EvidenceClass::Derived,
        2 => EvidenceClass::ModelledCalibrated,
        3 => EvidenceClass::ModelledUncalibrated,
        4 => EvidenceClass::Transferred {
            aoa: AoaId(d(((seed[0] >> 4) % 3) as u8 + 1)),
        },
        5 => EvidenceClass::Elicited,
        6 => EvidenceClass::Assumed,
        _ => EvidenceClass::Assertion,
    };
    let enc = (seed[0] >> 8) & 1 == 1;
    let family = match seed[1] % 3 {
        0 => MeasurandFamily::World,
        1 => MeasurandFamily::Contract {
            rule: RuleEditionId("r1".into()),
        },
        _ => MeasurandFamily::PopulationEffect { evidence: d(2) },
    };
    let uu = match (seed[1] >> 4) % 3 {
        0 => None,
        1 => Some(UuTerm::CatchAll {
            h0: Ratio::new(1, 10).unwrap(),
        }),
        _ => Some(UuTerm::CatchAll {
            h0: Ratio::new(1, 50).unwrap(), // below floor -> UuMissing
        }),
    };
    let absence = match (seed[1] >> 8) % 4 {
        0 => None,
        1 => Some(AbsenceClass::A0),
        2 => Some(AbsenceClass::A2),
        _ => Some(AbsenceClass::A3),
    };
    let tf = d((seed[2] & 0xff) as u8);
    let prov = ProvenanceNode::from_edges(vec![], tf, vec![], vec![]).unwrap();
    let (node, spill) = prov.into_parts();
    let draft = ClaimDraft {
        world: WorldKind::Real {
            tenant: TenantId::new("ten-a").unwrap(),
        },
        subject: SubjectRef(d(((seed[2] >> 8) & 0xff) as u8)),
        measurand: meas,
        family,
        qty: QtySpec {
            unit: MeasUnit(11),
            bases,
            scale: Some(0),
        },
        support: Support {
            landbase: Some(LandbaseId(d(0x20))),
            space: SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
            time: TemporalSupport::Instant(t0),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr: Representation::Projected {
            value: ExactQty::new(100 + i128::from(seed[3] % 900), 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        epistemic: EpistemicStatus::KnownKnown,
        absence,
        uu,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance: node,
        provenance_spill: spill,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("fold-prop").unwrap(),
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
    let claim = Claim::new(draft, &[], TransformCap::derived(tf, ev, enc)).unwrap();
    let facts = StateFacts {
        rows: if (seed[2] >> 16).is_multiple_of(5) {
            RowState::NotObservable
        } else {
            RowState::Emitted
        },
        applicable: true,
        expires: if (seed[2] >> 20).is_multiple_of(5) {
            Some(t0)
        } else {
            None
        },
        landbase: Some(LandbaseId(d(0x20))),
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let calib = if (seed[2] >> 24) & 1 == 1 {
        vec![CalibrationEvidence::for_test(
            CalibRecordId(d(0x71)),
            CalibEvidenceKind::WithinToleranceCert,
            claim_scope(&claim),
            d(0x72),
            None,
            None,
            Some(d(0x73)),
        )]
    } else {
        vec![]
    };
    let assessment = assess(
        &claim,
        AssessAt {
            as_of: t0,
            anchor: Anchor::new(vec![]).unwrap(),
            policy: PolicyDigest(d(0x90)),
        },
        &[],
        &AssessEvidence {
            facts: &facts,
            calibration: &calib,
            acts: &[],
        },
    )
    .unwrap();
    (claim, assessment)
}

#[test]
fn inv_env_2_fold_never_overstates_and_permutation_invariant() {
    let mut rng = Philox::new(0x0052_0001, 0xE11F_0052);
    let req_scope = CalCertScope(d(0x55));

    for _ in 0..500 {
        let [meta, _, _, _] = rng.next();
        let n = (meta % 6) as usize;
        let world = if (meta >> 4) & 1 == 0 {
            WorldKind::Real {
                tenant: TenantId::new("ten-a").unwrap(),
            }
        } else {
            WorldKind::Sim {
                world: WorldId(d(1)),
                truth: TruthCommitment::new(
                    FamilyDigest(d(2)),
                    d(3),
                    vec![],
                    HostId::new("sealer-1").unwrap(),
                )
                .unwrap(),
            }
        };
        let inputs = FoldInputs {
            active_ceiling: CeilingId::new("M2").unwrap(),
            ceiling_allows: match (meta >> 8) % 3 {
                0 => Some(true),
                1 => Some(false),
                _ => None,
            },
            within_tolerance: if (meta >> 12) & 1 == 0 {
                Some(req_scope)
            } else {
                None
            },
            sealer: match (meta >> 16) % 3 {
                0 => Some(SealerState::Separated),
                1 => Some(SealerState::Absent),
                _ => None,
            },
        };

        let items: Vec<(Claim, ClaimAssessment)> = (0..n)
            .map(|_| make_random_claim(rng.next()))
            .collect();
        let refs: Vec<(&Claim, &ClaimAssessment)> = items.iter().map(|(c, a)| (c, a)).collect();

        let fold = summarize_for_scope(&refs, &world, &inputs, req_scope);

        // 1. decision_grade iff non_decision_reasons is empty.
        assert_eq!(fold.decision_grade, fold.non_decision_reasons.is_empty());

        // 2. weakest_class <= every claim's class; weakest_color <= every colour.
        for (c, a) in &refs {
            assert_eq!(
                evidence::meet(&fold.weakest_class, c.evidence()),
                fold.weakest_class,
                "weakest_class overstated claim evidence"
            );
            let wc = fold.weakest_color.as_ref().expect("non-empty has color");
            assert!(
                color::rank(wc) <= color::rank(a.color()),
                "weakest_color overstated claim color"
            );
        }

        // 3. Removing a claim never lowers weakest_class.
        if refs.len() >= 2 {
            let sub = summarize_for_scope(&refs[..refs.len() - 1], &world, &inputs, req_scope);
            assert_eq!(
                evidence::meet(&sub.weakest_class, &fold.weakest_class),
                fold.weakest_class,
                "removing a claim lowered weakest_class"
            );
            // 4. Adding a claim never turns decision_grade from false to true unless EmptyData was sole reason.
            if !sub.decision_grade && sub.non_decision_reasons != vec![NonDecisionReason::EmptyData] {
                assert!(
                    !fold.decision_grade,
                    "adding a claim flipped decision_grade from false to true"
                );
            }
        }

        // 5. Permuting `data` leaves EpistemicFold byte-identical.
        if refs.len() >= 2 {
            let mut rev = refs.clone();
            rev.reverse();
            let fold_rev = summarize_for_scope(&rev, &world, &inputs, req_scope);
            assert_eq!(
                fold.to_env_json(),
                fold_rev.to_env_json(),
                "permuting data changed EpistemicFold bytes"
            );
        }
    }
}
