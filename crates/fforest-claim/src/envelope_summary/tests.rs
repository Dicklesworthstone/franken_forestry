use std::collections::BTreeSet;

use fforest_core::authz::Label;
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, AoaId, BaselineId, CELL_CLAIM, CalibRecordId, CodeClassId, CodeId, Digest32,
    FamilyDigest, HostId, JustificationId, LandbaseId, MethodEditionId, PolicyDigest, Principal,
    ProjectionPolicyId, RefClassId, StandId, SubjectRef, TenantId, TruthCommitment, VerbId,
    WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, Color, EvidenceClass, ExactQty, FamilyKind, FlipBound,
    FlipMargin, Interval, MeasUnit, MeasurandId, QtySpec, QuantityKind, Ratio, RuleEditionId,
    ValidityBox,
};

use crate::claim::assess::{
    AssessAt, AssessEvidence, CalibEvidenceKind, CalibrationEvidence, ClaimAssessment, StateFacts,
    assess, claim_scope,
};
use crate::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use crate::claim::provenance::ProvenanceNode;
use crate::claim::representation::Representation;
use crate::claim::state::{AbsenceClass, KnowledgeState};
use crate::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use crate::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use crate::envelope_summary::{
    BANNED_ENTRIES, CalCertScope, CalibKind, CeilingId, DISCLAIMER, FLAG_KEYS, FoldInputs,
    NoClaimAllowlist, NoClaimFlags, NoClaimPhrase, NoClaimTemplate, NonDecisionReason, SealerState,
    SystemText, TextSegment, UuKind, check_received_flags, check_received_flags_quarantined,
    claim_required_cal_scope, lint_template, lint_text, summarize, summarize_for_scope,
};
use crate::measurand::MeasurandFamily;
use crate::uu::UuTerm;

const ALLOWLIST_TOML: &[u8] = include_bytes!("../../../../registries/noclaim_allowlist.toml");

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn t0() -> ForestTime {
    ForestTime::from_micros(1_700_000_000_000_000)
}

fn t1() -> ForestTime {
    ForestTime::from_micros(1_700_086_400_000_000)
}

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("ten-a").unwrap(),
    }
}

fn sim_world() -> WorldKind {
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
}

fn clean_facts() -> StateFacts {
    StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: Some(LandbaseId(d(0x20))),
        source_revised: false,
        conflicted: false,
        straddles: false,
    }
}

fn at_now() -> AssessAt {
    AssessAt {
        as_of: t0(),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(d(0x90)),
    }
}

#[allow(clippy::too_many_arguments)]
fn make_claim_full(
    world: WorldKind,
    ev: EvidenceClass,
    enc: bool,
    family: MeasurandFamily,
    uu: Option<UuTerm>,
    absence: Option<AbsenceClass>,
    repr: Representation,
    validity: ValidityBox,
    facts: StateFacts,
    with_wt_cert: bool,
) -> (Claim, ClaimAssessment) {
    let mut bases = BasisSet::new();
    bases.insert(BasisTag::OvenDry);
    let meas = MeasurandId {
        kind: QuantityKind::Mass,
        method: MethodEditionId::new("env-test-v1").unwrap(),
        bases: bases.clone(),
    };
    let tf = d(0x41);
    let prov = ProvenanceNode::from_edges(vec![], tf, vec![], vec![]).unwrap();
    let (node, spill) = prov.into_parts();
    let tb = TimeBounds::new(
        t0(),
        t0(),
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let draft = ClaimDraft {
        world,
        subject: SubjectRef(d(0x10)),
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
            time: TemporalSupport::Instant(t0()),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence,
        uu,
        validity,
        provenance: node,
        provenance_spill: spill,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("env-test").unwrap(),
        },
        forecast: None,
        time: TemporalStamp {
            valid: Interval::new(t0(), t1()).unwrap(),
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
    let calib = if with_wt_cert {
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
        at_now(),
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

fn proj_repr(v: i128) -> Representation {
    Representation::Projected {
        value: ExactQty::new(v, 0, MeasUnit(11)),
        policy: ProjectionPolicyId(d(0x31)),
    }
}

fn good_uu() -> Option<UuTerm> {
    Some(UuTerm::CatchAll {
        h0: Ratio::new(1, 10).unwrap(),
    })
}

fn flip_uu() -> Option<UuTerm> {
    Some(UuTerm::FlipMargin(FlipMargin::new(
        d(0x99),
        ExactQty::new(15, 0, MeasUnit(11)),
        FlipBound::Bounded {
            ceiling: ExactQty::new(100, 0, MeasUnit(11)),
            source: fforest_core::ids::DocRef::ReferenceOnly {
                sha256: fforest_core::ids::Sha256([0x11; 32]),
                locator: fforest_core::ids::Url::parse("urn:test:flip").unwrap(),
                licence: fforest_core::data_contract::LicenceTier::T1PublicDomain,
            },
        },
    )))
}

fn good_inputs(scope: CalCertScope) -> FoldInputs {
    FoldInputs {
        active_ceiling: CeilingId::new("M2").unwrap(),
        ceiling_allows: Some(true),
        within_tolerance: Some(scope),
        sealer: Some(SealerState::Separated),
    }
}

// ---------------------------------------------------------------------------
// Fold tests
// ---------------------------------------------------------------------------

#[test]
fn fold_weakest_class_meet() {
    let (c1, a1) = make_claim_full(
        real_world(),
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        false,
    );
    let (c2, a2) = make_claim_full(
        real_world(),
        EvidenceClass::Transferred { aoa: AoaId(d(1)) },
        false,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(200),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        false,
    );
    let (c3, a3) = make_claim_full(
        real_world(),
        EvidenceClass::Transferred { aoa: AoaId(d(2)) },
        false,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(300),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        false,
    );
    let inputs = FoldInputs {
        active_ceiling: CeilingId::new("M0").unwrap(),
        ceiling_allows: Some(true),
        within_tolerance: None,
        sealer: Some(SealerState::Separated),
    };
    let fold = summarize(&[(&c1, &a1), (&c2, &a2), (&c3, &a3)], &real_world(), &inputs);
    assert_eq!(fold.weakest_class, EvidenceClass::ModelledUncalibrated);
}

#[test]
fn fold_weakest_color_composition() {
    let (c_ver, a_ver) = make_claim_full(
        real_world(),
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        false,
    );
    let (c_est, a_est) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        false,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(200),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        false,
    );
    let inputs = FoldInputs {
        active_ceiling: CeilingId::new("M0").unwrap(),
        ceiling_allows: Some(true),
        within_tolerance: None,
        sealer: Some(SealerState::Separated),
    };
    let f1 = summarize(&[(&c_ver, &a_ver)], &real_world(), &inputs);
    assert!(matches!(f1.weakest_color, Some(Color::Verified { .. })));

    let f2 = summarize(&[(&c_ver, &a_ver), (&c_est, &a_est)], &real_world(), &inputs);
    assert!(matches!(f2.weakest_color, Some(Color::Estimated { .. })));

    // Two Validated claims with disjoint validity boxes degrade to Estimated.
    let v1 = ValidityBox::new(vec![(
        AxisKey::Code(CodeClassId::new("region").unwrap()),
        AxisBound::Codes(BTreeSet::from([CodeId::new("se").unwrap()])),
    )])
    .unwrap();
    let v2 = ValidityBox::new(vec![(
        AxisKey::Code(CodeClassId::new("region").unwrap()),
        AxisBound::Codes(BTreeSet::from([CodeId::new("pnw").unwrap()])),
    )])
    .unwrap();
    let (cv1, av1) = make_claim_full(
        real_world(),
        EvidenceClass::Measured,
        false,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(10),
        v1,
        clean_facts(),
        true,
    );
    let (cv2, av2) = make_claim_full(
        real_world(),
        EvidenceClass::Measured,
        false,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(20),
        v2,
        clean_facts(),
        true,
    );
    assert!(matches!(av1.color(), Color::Validated { .. }));
    assert!(matches!(av2.color(), Color::Validated { .. }));
    let fd = summarize(&[(&cv1, &av1), (&cv2, &av2)], &real_world(), &inputs);
    assert!(matches!(fd.weakest_color, Some(Color::Estimated { .. })));
}

#[test]
fn fold_states_never_upgrade() {
    let (c_known, a_known) = make_claim_full(
        real_world(),
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        false,
    );
    let (c_stale, a_stale) = make_claim_full(
        real_world(),
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        StateFacts {
            expires: Some(t0()),
            ..clean_facts()
        },
        false,
    );
    let inputs = good_inputs(claim_required_cal_scope(&c_known));
    let fold = summarize(&[(&c_known, &a_known), (&c_stale, &a_stale)], &real_world(), &inputs);
    assert_eq!(fold.states, vec![KnowledgeState::Known, KnowledgeState::Stale]);
    assert!(!fold.decision_grade);
    assert!(fold.non_decision_reasons.contains(&NonDecisionReason::StateNotUsable));
}

#[test]
fn fold_lists_dedup_sorted() {
    let (c1, a1) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        false,
        MeasurandFamily::Contract {
            rule: RuleEditionId("r1".into()),
        },
        flip_uu(),
        Some(AbsenceClass::A2),
        proj_repr(10),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        false,
    );
    let (c2, a2) = make_claim_full(
        real_world(),
        EvidenceClass::Measured,
        true,
        MeasurandFamily::World,
        Some(UuTerm::RefClass {
            class: RefClassId::new("rc-1").unwrap(),
            eps: Ratio::new(1, 10).unwrap(),
        }),
        Some(AbsenceClass::A0),
        proj_repr(20),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        false,
    );
    let inputs = FoldInputs {
        active_ceiling: CeilingId::new("M0").unwrap(),
        ceiling_allows: Some(true),
        within_tolerance: None,
        sealer: Some(SealerState::Separated),
    };
    let f_ab = summarize(&[(&c1, &a1), (&c2, &a2), (&c1, &a1)], &real_world(), &inputs);
    let f_ba = summarize(&[(&c2, &a2), (&c1, &a1)], &real_world(), &inputs);
    assert_eq!(f_ab.uu, vec![UuKind::RefClass, UuKind::FlipMargin]);
    assert_eq!(f_ab.families, vec![FamilyKind::World, FamilyKind::Contract]);
    assert_eq!(f_ab.absence, vec![AbsenceClass::A0, AbsenceClass::A2]);
    assert_eq!(f_ab.calibration, vec![CalibKind::Uncalibrated]);
    assert_eq!(f_ab.to_env_json(), f_ba.to_env_json());
}

#[test]
fn empty_data_not_decision_grade() {
    let inputs = FoldInputs {
        active_ceiling: CeilingId::new("M0").unwrap(),
        ceiling_allows: Some(true),
        within_tolerance: Some(CalCertScope(d(1))),
        sealer: Some(SealerState::Separated),
    };
    let fold = summarize(&[], &real_world(), &inputs);
    assert!(!fold.decision_grade);
    assert_eq!(fold.non_decision_reasons, vec![NonDecisionReason::EmptyData]);
    assert_eq!(fold.weakest_class, EvidenceClass::Assertion);
    assert_eq!(fold.weakest_color, None);
    assert!(fold.states.is_empty());
}

#[test]
fn fold_no_ceiling_verdict_above_ceiling() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let inputs = FoldInputs {
        active_ceiling: CeilingId::new("M1").unwrap(),
        ceiling_allows: None,
        within_tolerance: Some(claim_required_cal_scope(&c)),
        sealer: Some(SealerState::Separated),
    };
    let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
    assert!(!fold.decision_grade);
    assert_eq!(fold.non_decision_reasons, vec![NonDecisionReason::AboveCeiling]);
}

#[test]
fn fold_no_certificate_no_within_tolerance() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let inputs = FoldInputs {
        active_ceiling: CeilingId::new("M1").unwrap(),
        ceiling_allows: Some(true),
        within_tolerance: None,
        sealer: Some(SealerState::Separated),
    };
    let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
    assert!(!fold.decision_grade);
    assert!(!fold.calibration.contains(&CalibKind::WithinTolerance));
    assert_eq!(
        fold.non_decision_reasons,
        vec![NonDecisionReason::CalibrationInadmissible]
    );
}

#[test]
fn fold_no_sealer_unsealed() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let inputs = FoldInputs {
        active_ceiling: CeilingId::new("M1").unwrap(),
        ceiling_allows: Some(true),
        within_tolerance: Some(claim_required_cal_scope(&c)),
        sealer: None,
    };
    let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
    assert!(!fold.decision_grade);
    assert_eq!(fold.non_decision_reasons, vec![NonDecisionReason::Unsealed]);
}

#[test]
fn fold_sealer_absent_unsealed() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let inputs = FoldInputs {
        active_ceiling: CeilingId::new("M1").unwrap(),
        ceiling_allows: Some(true),
        within_tolerance: Some(claim_required_cal_scope(&c)),
        sealer: Some(SealerState::Absent),
    };
    let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
    assert!(!fold.decision_grade);
    assert_eq!(fold.non_decision_reasons, vec![NonDecisionReason::Unsealed]);
}

#[test]
fn fold_sealer_separated_ok() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let inputs = good_inputs(claim_required_cal_scope(&c));
    let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
    assert!(fold.decision_grade);
    assert!(fold.non_decision_reasons.is_empty());
}

#[test]
fn epistemic_fold_key_order() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let fold = summarize(&[(&c, &a)], &real_world(), &good_inputs(claim_required_cal_scope(&c)));
    let json = String::from_utf8(fold.to_env_json()).unwrap();
    let expected_keys = [
        "\"decision_grade\":",
        "\"active_claim_ceiling\":",
        "\"non_decision_reasons\":",
        "\"weakest_class\":",
        "\"weakest_color\":",
        "\"states\":",
        "\"uu\":",
        "\"calibration\":",
        "\"families\":",
        "\"absence\":",
    ];
    let mut prev = 0usize;
    for k in expected_keys {
        let idx = json.find(k).expect(k);
        assert!(idx >= prev, "key {k} out of §11.4 order in {json}");
        prev = idx + k.len();
    }
    assert!(!json.contains("\"provenance\""));
}

#[test]
fn decision_grade_all_conditions() {
    for uu in [
        Some(UuTerm::RefClass {
            class: RefClassId::new("rc-1").unwrap(),
            eps: Ratio::new(1, 10).unwrap(),
        }),
        good_uu(),
        flip_uu(),
    ] {
        let (c, a) = make_claim_full(
            real_world(),
            EvidenceClass::Derived,
            true,
            MeasurandFamily::World,
            uu,
            None,
            proj_repr(100),
            ValidityBox::new(vec![]).unwrap(),
            clean_facts(),
            true,
        );
        let fold = summarize(&[(&c, &a)], &real_world(), &good_inputs(claim_required_cal_scope(&c)));
        assert!(fold.decision_grade, "expected decision_grade=true: {fold:?}");
        assert!(fold.non_decision_reasons.is_empty());
    }
}

#[test]
fn world_not_real() {
    let (c, a) = make_claim_full(
        sim_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let fold = summarize(&[(&c, &a)], &sim_world(), &good_inputs(claim_required_cal_scope(&c)));
    assert!(!fold.decision_grade);
    assert_eq!(fold.non_decision_reasons, vec![NonDecisionReason::WorldNotReal]);
}

#[test]
fn state_not_usable() {
    let pi_repr = Representation::Interval(
        ClaimInterval::new(
            IntervalEnds::Closed {
                lo: ExactQty::new(10, 0, MeasUnit(11)),
                hi: ExactQty::new(20, 0, MeasUnit(11)),
            },
            IntervalKind::PartialIdentification,
            None,
            IntervalMetadata {
                target: d(1),
                population: d(2),
                horizon: TimeInterval::new(t0(), t1()).unwrap(),
                conditioning: d(3),
                method: d(4),
                scope: IntervalScope::Marginal,
            },
            MeasUnit(11),
        )
        .unwrap(),
    );
    let cases: [(KnowledgeState, Representation, StateFacts); 7] = [
        (KnowledgeState::Unknown, pi_repr, clean_facts()),
        (
            KnowledgeState::Conflicted,
            proj_repr(100),
            StateFacts {
                conflicted: true,
                ..clean_facts()
            },
        ),
        (
            KnowledgeState::Stale,
            proj_repr(100),
            StateFacts {
                expires: Some(t0()),
                ..clean_facts()
            },
        ),
        (
            KnowledgeState::NotObservable,
            proj_repr(100),
            StateFacts {
                rows: RowState::NotObservable,
                ..clean_facts()
            },
        ),
        (
            KnowledgeState::Redacted,
            proj_repr(100),
            StateFacts {
                rows: RowState::Redacted,
                ..clean_facts()
            },
        ),
        (
            KnowledgeState::Indeterminate,
            proj_repr(100),
            StateFacts {
                straddles: true,
                ..clean_facts()
            },
        ),
        (
            KnowledgeState::NotApplicable,
            proj_repr(100),
            StateFacts {
                applicable: false,
                ..clean_facts()
            },
        ),
    ];
    for (st, repr, facts) in cases {
        let (c, a) = make_claim_full(
            real_world(),
            EvidenceClass::Derived,
            true,
            MeasurandFamily::World,
            good_uu(),
            None,
            repr,
            ValidityBox::new(vec![]).unwrap(),
            facts,
            true,
        );
        assert_eq!(a.state(), st);
        let fold = summarize(&[(&c, &a)], &real_world(), &good_inputs(claim_required_cal_scope(&c)));
        assert!(!fold.decision_grade);
        assert_eq!(
            fold.non_decision_reasons,
            vec![NonDecisionReason::StateNotUsable],
            "for state {st:?}"
        );
    }
}

#[test]
fn uu_missing() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        None,
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let fold = summarize(&[(&c, &a)], &real_world(), &good_inputs(claim_required_cal_scope(&c)));
    assert!(!fold.decision_grade);
    assert_eq!(fold.non_decision_reasons, vec![NonDecisionReason::UuMissing]);
}

#[test]
fn class_too_weak() {
    for ev in [EvidenceClass::Assumed, EvidenceClass::Assertion] {
        let (c, a) = make_claim_full(
            real_world(),
            ev,
            true,
            MeasurandFamily::World,
            good_uu(),
            None,
            proj_repr(100),
            ValidityBox::new(vec![]).unwrap(),
            clean_facts(),
            true,
        );
        let fold = summarize(&[(&c, &a)], &real_world(), &good_inputs(claim_required_cal_scope(&c)));
        assert!(!fold.decision_grade);
        assert_eq!(fold.non_decision_reasons, vec![NonDecisionReason::ClassTooWeak]);
    }
}

#[test]
fn calibration_inadmissible() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let wrong = CalCertScope(d(0xff));
    let fold = summarize(&[(&c, &a)], &real_world(), &good_inputs(wrong));
    assert!(!fold.decision_grade);
    assert_eq!(
        fold.non_decision_reasons,
        vec![NonDecisionReason::CalibrationInadmissible]
    );
}

#[test]
fn above_ceiling() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let mut inputs = good_inputs(claim_required_cal_scope(&c));
    inputs.ceiling_allows = Some(false);
    let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
    assert!(!fold.decision_grade);
    assert_eq!(fold.non_decision_reasons, vec![NonDecisionReason::AboveCeiling]);
}

#[test]
fn above_ceiling_missing_row_denies() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let mut inputs = good_inputs(claim_required_cal_scope(&c));
    inputs.ceiling_allows = None;
    let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
    assert!(!fold.decision_grade);
    assert_eq!(fold.non_decision_reasons, vec![NonDecisionReason::AboveCeiling]);
}

#[test]
fn unsealed() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let mut inputs = good_inputs(claim_required_cal_scope(&c));
    inputs.sealer = Some(SealerState::Absent);
    let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
    assert!(!fold.decision_grade);
    assert_eq!(fold.non_decision_reasons, vec![NonDecisionReason::Unsealed]);
}

#[test]
fn multiple_failures_all_listed() {
    let (c, a) = make_claim_full(
        sim_world(),
        EvidenceClass::Assertion,
        false,
        MeasurandFamily::World,
        None,
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        StateFacts {
            expires: Some(t0()),
            ..clean_facts()
        },
        false,
    );
    let inputs = FoldInputs {
        active_ceiling: CeilingId::new("M0").unwrap(),
        ceiling_allows: None,
        within_tolerance: None,
        sealer: None,
    };
    let fold = summarize(&[(&c, &a)], &sim_world(), &inputs);
    assert!(!fold.decision_grade);
    assert_eq!(
        fold.non_decision_reasons,
        vec![
            NonDecisionReason::WorldNotReal,
            NonDecisionReason::StateNotUsable,
            NonDecisionReason::UuMissing,
            NonDecisionReason::ClassTooWeak,
            NonDecisionReason::CalibrationInadmissible,
            NonDecisionReason::AboveCeiling,
            NonDecisionReason::Unsealed,
        ]
    );
}

#[test]
fn within_tolerance_scope_with_flipmargin() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        flip_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let req = claim_required_cal_scope(&c);

    // Wrong metric / population / horizon -> CalibrationInadmissible even with FlipMargin.
    let wrong_metric = CalCertScope::compute(c.time.valid, &[d(0x99)], c.subject.0, d(1));
    let f_bad = summarize(&[(&c, &a)], &real_world(), &good_inputs(wrong_metric));
    assert!(!f_bad.decision_grade);
    assert_eq!(
        f_bad.non_decision_reasons,
        vec![NonDecisionReason::CalibrationInadmissible]
    );

    // Matching scope -> passes!
    let f_ok = summarize(&[(&c, &a)], &real_world(), &good_inputs(req));
    assert!(f_ok.decision_grade);
    assert!(f_ok.non_decision_reasons.is_empty());
}

#[test]
fn within_tolerance_cal_cert_scope_digest() {
    let h1 = Interval::new(t0(), t1()).unwrap();
    let h2 = Interval::new(t0(), ForestTime::from_micros(1_700_172_800_000_000)).unwrap();
    let m1 = d(0x11);
    let m2 = d(0x22);
    let pop1 = d(0x33);
    let pop2 = d(0x34);
    let seg1 = d(0x44);
    let seg2 = d(0x45);

    let s_ab = CalCertScope::compute(h1, &[m1, m2], pop1, seg1);
    let s_ba = CalCertScope::compute(h1, &[m2, m1], pop1, seg1);
    assert_eq!(s_ab, s_ba, "metrics order must be ascending-canonical");

    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        good_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    // Reordered metrics pass.
    let ok = summarize_for_scope(&[(&c, &a)], &real_world(), &good_inputs(s_ba), s_ab);
    assert!(ok.decision_grade);

    // Changing horizon, metric, population, segment, or passing a subset fails.
    for diff in [
        CalCertScope::compute(h2, &[m1, m2], pop1, seg1),
        CalCertScope::compute(h1, &[m1, d(0x99)], pop1, seg1),
        CalCertScope::compute(h1, &[m1, m2], pop2, seg1),
        CalCertScope::compute(h1, &[m1, m2], pop1, seg2),
        CalCertScope::compute(h1, &[m1], pop1, seg1), // subset does NOT match!
    ] {
        assert_ne!(diff, s_ab);
        let bad = summarize_for_scope(&[(&c, &a)], &real_world(), &good_inputs(diff), s_ab);
        assert!(!bad.decision_grade);
        assert_eq!(
            bad.non_decision_reasons,
            vec![NonDecisionReason::CalibrationInadmissible]
        );
    }
}

#[test]
fn example_29_6_epistemic() {
    let (c, a) = make_claim_full(
        sim_world(),
        EvidenceClass::ModelledUncalibrated,
        false,
        MeasurandFamily::World,
        flip_uu(),
        None,
        proj_repr(100),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        false,
    );
    let inputs = FoldInputs {
        active_ceiling: CeilingId::new("M2").unwrap(),
        ceiling_allows: Some(true),
        within_tolerance: Some(claim_required_cal_scope(&c)),
        sealer: Some(SealerState::Separated),
    };
    let fold = summarize(&[(&c, &a)], &sim_world(), &inputs);
    let got = String::from_utf8(fold.to_env_json()).unwrap();
    let expected = r#"{"decision_grade":false,"active_claim_ceiling":"M2","non_decision_reasons":["world_not_real"],"weakest_class":"ModelledUncalibrated","weakest_color":"Estimated","states":["estimated"],"uu":["FlipMargin"],"calibration":["Uncalibrated"],"families":["World"],"absence":[]}"#;
    assert_eq!(got, expected);
}

// ---------------------------------------------------------------------------
// NoClaimFlags & G-ENV-1 (233) tests
// ---------------------------------------------------------------------------

#[test]
fn noclaim_flags_six_false() {
    assert_eq!(std::mem::size_of::<NoClaimFlags>(), 0);
    let bytes = NoClaimFlags.encode_json();
    let expected = br#"{"execution_authorized":false,"regulatory_compliance_claim":false,"certification_conformance_claim":false,"carbon_verification_claim":false,"consultation_adequacy_claim":false,"inventory_disclosure_claim":false}"#;
    assert_eq!(bytes, expected);
    assert_eq!(check_received_flags(&bytes).unwrap(), NoClaimFlags);
}

#[test]
fn noclaim_flags_true_233() {
    let base = String::from_utf8(NoClaimFlags.encode_json()).unwrap();
    // Each of the six keys flipped to true -> 233, exit 8, quarantined.
    for key in FLAG_KEYS {
        let bad = base.replace(&format!("\"{key}\":false"), &format!("\"{key}\":true"));
        let err = check_received_flags_quarantined(bad.as_bytes()).unwrap_err();
        assert!(err.quarantined);
        assert_eq!(err.refusal.code().0, 233);
        assert_eq!(err.refusal.exit().0, 8);
    }
    // Missing key, extra key, non-boolean -> 233, exit 8, quarantined.
    for bad in [
        r#"{"execution_authorized":false}"#,
        r#"{"execution_authorized":false,"regulatory_compliance_claim":false,"certification_conformance_claim":false,"carbon_verification_claim":false,"consultation_adequacy_claim":false,"inventory_disclosure_claim":false,"appraisal_claim":false}"#,
        r#"{"execution_authorized":0,"regulatory_compliance_claim":false,"certification_conformance_claim":false,"carbon_verification_claim":false,"consultation_adequacy_claim":false,"inventory_disclosure_claim":false}"#,
    ] {
        let err = check_received_flags_quarantined(bad.as_bytes()).unwrap_err();
        assert!(err.quarantined);
        assert_eq!(err.refusal.code().0, 233);
        assert_eq!(err.refusal.exit().0, 8);
    }
}

#[test]
fn disclaimer_exact_text() {
    assert_eq!(
        DISCLAIMER,
        "This output makes no execution authorization, regulatory compliance, certification conformance, carbon verification, consultation adequacy or inventory disclosure claim."
    );
}

// ---------------------------------------------------------------------------
// G-NOCLAIM-1 (491) tests
// ---------------------------------------------------------------------------

#[test]
fn g_noclaim_planted_words_491() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    for (entry, _) in BANNED_ENTRIES {
        let variants = [
            entry.to_lowercase(),
            entry.to_uppercase(),
            format!(
                "{}{}",
                entry.chars().next().unwrap().to_uppercase(),
                &entry[1..]
            ),
        ];
        for v in variants {
            let copy = format!("Stand summary indicates {v} status.");
            let err = lint_text(&SystemText::plain(&copy), &allowlist).unwrap_err();
            assert_eq!(err.code().0, 491, "copy={copy}");
            assert_eq!(err.exit().0, 3);

            let tpl = NoClaimTemplate::new(VerbId("claim show".into()), copy.clone());
            let err_t = lint_template(&tpl, &allowlist).unwrap_err();
            assert_eq!(err_t.code().0, 491, "tpl={copy}");
            assert_eq!(err_t.exit().0, 3);
        }
    }
}

#[test]
fn g_noclaim_whole_word() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    let ok_text = SystemText::plain("Additionally, verifiedness metrics show further detail.");
    assert!(lint_text(&ok_text, &allowlist).is_ok());
}

#[test]
fn g_noclaim_unicode_hyphen_491() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    // U+2011 non-breaking hyphen and U+2010 hyphen both match `fire-safe`.
    for sep in ['\u{002D}', '\u{2010}', '\u{2011}'] {
        let s = format!("Unit treated as fire{sep}safe.");
        let err = lint_text(&SystemText::plain(&s), &allowlist).unwrap_err();
        assert_eq!(err.code().0, 491);
        assert_eq!(err.exit().0, 3);
    }
}

#[test]
fn g_noclaim_whitespace_run_491() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    let err = lint_text(&SystemText::plain("Stand is low   risk today."), &allowlist).unwrap_err();
    assert_eq!(err.code().0, 491);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn g_noclaim_case_fold_491() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    for s in [
        "CERTIFIED timber stock.",
        "Estimated Fair Market Value is $1M.",
    ] {
        let err = lint_text(&SystemText::plain(s), &allowlist).unwrap_err();
        assert_eq!(err.code().0, 491);
        assert_eq!(err.exit().0, 3);
    }
}

#[test]
fn g_noclaim_identifier_segment_exempt() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    let text = SystemText::from_segments(vec![
        TextSegment::SystemText("Policy label "),
        TextSegment::Identifier("Compliant"),
        TextSegment::SystemText(" recorded."),
    ]);
    assert!(lint_text(&text, &allowlist).is_ok());
}

#[test]
fn g_noclaim_quoted_payload_segment_exempt() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    let text = SystemText::from_segments(vec![
        TextSegment::SystemText("Attributed note: "),
        TextSegment::UntrustedPayload("Seller wrote fair market value and certified"),
        TextSegment::AssertionPayload("Broker called stand fire-safe and compliant"),
    ]);
    assert!(lint_text(&text, &allowlist).is_ok());
}

#[test]
fn g_noclaim_quotes_in_system_text_491() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    // Quotation marks inside SystemText exempt NOTHING (B3D-WP-01b-13).
    let text = SystemText::plain("System says \"compliant\" stand.");
    let err = lint_text(&text, &allowlist).unwrap_err();
    assert_eq!(err.code().0, 491);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn g_noclaim_exempt_flags_disclaimer() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    let mut segs: Vec<TextSegment<'_>> = FLAG_KEYS.iter().map(|k| TextSegment::FlagKey(k)).collect();
    segs.push(TextSegment::Disclaimer(DISCLAIMER));
    assert!(lint_text(&SystemText::from_segments(segs), &allowlist).is_ok());

    // Seeded templates in registries/noclaim_allowlist.toml all pass lint_template.
    for tpl in &allowlist.templates {
        assert!(lint_template(tpl, &allowlist).is_ok());
    }
}

#[test]
fn g_noclaim_exempt_phrase_rows() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    assert!(
        lint_text(
            &SystemText::plain("Ledger digest verified and replay matched."),
            &allowlist
        )
        .is_ok()
    );
    // Longest-first masking: if both "digest verified" and a longer phrase exist, longest masks first.
    let mut custom = allowlist.clone();
    custom.phrases.push(NoClaimPhrase {
        phrase: "anchor digest verified".into(),
        technical_object: "FMT-ANCHOR-1 digest".into(),
        rationale: "longest-first test".into(),
    });
    assert!(
        lint_text(
            &SystemText::plain("Ledger anchor digest verified cleanly."),
            &custom
        )
        .is_ok()
    );
    // Un-exempted standalone "verified" still fails 491.
    assert_eq!(
        lint_text(&SystemText::plain("Credits verified today."), &allowlist)
            .unwrap_err()
            .code()
            .0,
        491
    );
}

#[test]
fn g_noclaim_allowlist_toml_subset() {
    let allowlist = NoClaimAllowlist::load(ALLOWLIST_TOML).unwrap();
    assert!(allowlist.phrases.len() >= 2);
    assert!(!allowlist.templates.is_empty());
    // Inline table outside §30.6 TOML subset refuses 527 (exit 8).
    let bad_toml = br#"phrase = [{ phrase = "digest verified", technical_object = "hash", rationale = "ok" }]"#;
    let err = NoClaimAllowlist::load(bad_toml).unwrap_err();
    assert_eq!(err.code().0, 527);
    assert_eq!(err.exit().0, 8);
}

#[test]
fn noclaim_template_digest_golden() {
    let verb = VerbId("claim show".into());
    let digest = NoClaimTemplate::compute_digest(&verb, DISCLAIMER);
    assert_eq!(
        digest.to_hex(),
        "0932567e8fdf90c99efdff7180a3662d15f1fa75cec9b744eaa25c5b01dd2640"
    );
}

#[test]
fn sole_owner_noclaim_flags_in_claim_crate() {
    // Structural check: `NoClaimFlags` is zero-sized and carries no fields.
    assert_eq!(std::mem::size_of::<NoClaimFlags>(), 0);
}

#[test]
fn not_decision_relevant_uu_is_admissible() {
    let (c, a) = make_claim_full(
        real_world(),
        EvidenceClass::Derived,
        true,
        MeasurandFamily::World,
        Some(UuTerm::NotDecisionRelevant {
            why: JustificationId(d(0xab)),
        }),
        None,
        proj_repr(10),
        ValidityBox::new(vec![]).unwrap(),
        clean_facts(),
        true,
    );
    let fold = summarize(&[(&c, &a)], &real_world(), &good_inputs(claim_required_cal_scope(&c)));
    assert!(fold.decision_grade);
    assert_eq!(fold.uu, vec![UuKind::NotDecisionRelevant]);
}
