//! Named BD-050 unit tests for §7.5 NL-1…NL-14, INV-CLAIM-5 (244), cap minting,
//! and provenance spill at 65 edges.

use fforest_core::authz::{
    BasketSide, Label, LabelTier, LicenceSet, LicenceTier, LicenceTierKey, OcapEntry,
    PossessionMode, StatutoryFlag, SubjectScope,
};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, AoaId, BaselineId, BasketId, BranchRef, BranchSpec,
    CalibRecordId, CardId, CodeClassId, CodeId, Digest32, DrawId, DrawKey, EstimatorId,
    FamilyDigest, HostId, HumanActId, InterventionId, MethodEditionId, NationId, PolicyDigest,
    Principal, RealizationSpaceId, RegionId, Sha256, SubjectRef, TenantId, TruthCommitment, Url,
    VintageSplitId, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::lift::hash::DomainHasher;
use fforest_core::refusal::{REF_104, REF_113, REF_114, REF_122, REF_244, Refusal};
use fforest_core::snapshot::DocRef;
use fforest_core::time::{ForestTime, SeasonMask, TimeInterval};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardForm, CardSupport, Color, ConversionCard,
    EvidenceClass, ExactQty, Interval, MeasUnit, MeasurandId, QuantityKind, RuleEditionId,
    ValidityBox,
};

use super::*;
use crate::claim::assess::{
    AssessAt, AssessEvidence, CalibEvidenceKind, CalibrationEvidence, ClaimAssessment, StateFacts,
    VerifiedHumanAct, assess, claim_scope,
};
use crate::claim::calibration::CalibrationFlag;
use crate::claim::interval::{ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope};
use crate::claim::representation::Representation;
use crate::claim::state::{AbsenceClass, KnowledgeState};
use crate::claim::support::SpatialSupport;
use crate::claim::tests::sample_draft;
use crate::claim::{Claim, EdgeKind, TransformCap};
use crate::measurand::MeasurandFamily;

fn u(id: u32) -> MeasUnit {
    MeasUnit(id)
}

fn at_time(micros: i64) -> AssessAt {
    AssessAt {
        as_of: ForestTime::from_micros(micros),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(Digest32([0x11; 32])),
    }
}

fn neutral_facts() -> StateFacts {
    StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: None,
        source_revised: false,
        conflicted: false,
        straddles: false,
    }
}

fn real_world(tenant: &str) -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new(tenant).unwrap(),
    }
}

fn shadow_world(tenant: &str) -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new(tenant).unwrap(),
    }
}

fn sim_world(world_tag: &str, seed_byte: u8) -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32::derive("BD050-TEST/world", world_tag.as_bytes())),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([seed_byte; 32])),
            Digest32([seed_byte.wrapping_add(1); 32]),
            vec![],
            HostId::new("host-1").unwrap(),
        )
        .unwrap(),
    }
}

fn replay_world(at_us: i64, witness: Option<Digest32>) -> WorldKind {
    WorldKind::Replay {
        as_of: AnchorRef::new(AnchorPoint::new(
            ForestTime::from_micros(at_us),
            Anchor::new(vec![]).unwrap(),
            witness,
        )),
    }
}

fn default_verb(world: WorldKind) -> VerbScope {
    VerbScope {
        world,
        tenant: None,
        scope: Digest32([0xAA; 32]),
    }
}

fn make_enclosure(lo: i128, hi: i128, unit: MeasUnit) -> ClaimInterval {
    ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(lo, 0, unit),
            hi: ExactQty::new(hi, 0, unit),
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
    .unwrap()
}

fn make_partial_id(lo: i128, hi: i128, unit: MeasUnit) -> ClaimInterval {
    ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(lo, 0, unit),
            hi: ExactQty::new(hi, 0, unit),
        },
        IntervalKind::PartialIdentification,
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
    .unwrap()
}

fn range_box(axis_name: &str, lo: i128, hi: i128, unit: MeasUnit) -> ValidityBox {
    let m = MeasurandId::new(
        QuantityKind::Length,
        MethodEditionId::new(axis_name).unwrap(),
        BasisSet::new(),
    )
    .unwrap();
    ValidityBox::new(vec![(
        AxisKey::Measurand(m),
        AxisBound::Range {
            lo: ExactQty::new(lo, 0, unit),
            hi: ExactQty::new(hi, 0, unit),
        },
    )])
    .unwrap()
}

#[allow(clippy::too_many_arguments)]
fn make_leaf_full(
    tag: u8,
    world: WorldKind,
    family: MeasurandFamily,
    class: EvidenceClass,
    enclosure_certified: bool,
    validity: ValidityBox,
    confidentiality: Label,
    repr: Representation,
    absence: Option<AbsenceClass>,
    cal: &[CalibrationEvidence],
    facts: &StateFacts,
    at: AssessAt,
) -> (Claim, ClaimAssessment) {
    let mut draft = sample_draft(u(11));
    draft.world = world;
    draft.subject = SubjectRef(Digest32([tag; 32]));
    draft.family = family;
    draft.validity = validity;
    draft.confidentiality = confidentiality;
    draft.repr = repr;
    draft.absence = absence;
    let cap = TransformCap::derived(draft.provenance.transform(), class, enclosure_certified);
    let claim = Claim::new(draft, &[], cap).unwrap();
    // Scope-match any test calibration certificates to this leaf claim if their scope is zero.
    let scope = claim_scope(&claim);
    let scoped_cal: Vec<CalibrationEvidence> = cal
        .iter()
        .map(|ev| {
            if ev.scope() == Digest32([0; 32]) {
                CalibrationEvidence::for_test(
                    ev.record(),
                    ev.kind(),
                    scope,
                    ev.segment(),
                    ev.baseline(),
                    ev.split(),
                    ev.certificate(),
                )
            } else {
                ev.clone()
            }
        })
        .collect();
    let assessment = assess(
        &claim,
        at,
        &[],
        &AssessEvidence {
            calibration: &scoped_cal,
            acts: &[],
            facts,
        },
    )
    .unwrap();
    (claim, assessment)
}

fn leaf_verified(tag: u8, at: AssessAt) -> (Claim, ClaimAssessment) {
    make_leaf_full(
        tag,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Measured,
        true,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[],
        &neutral_facts(),
        at,
    )
}

fn leaf_validated(
    tag: u8,
    regime: ValidityBox,
    cert_byte: u8,
    at: AssessAt,
) -> (Claim, ClaimAssessment) {
    let cert = CalibrationEvidence::for_test(
        CalibRecordId(Digest32([cert_byte; 32])),
        CalibEvidenceKind::WithinToleranceCert,
        Digest32([0; 32]),
        Digest32([1; 32]),
        None,
        None,
        Some(Digest32([cert_byte; 32])),
    );
    make_leaf_full(
        tag,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::ModelledCalibrated,
        false,
        regime,
        Label::public(),
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[cert],
        &neutral_facts(),
        at,
    )
}

fn leaf_estimated(tag: u8, class: EvidenceClass, at: AssessAt) -> (Claim, ClaimAssessment) {
    make_leaf_full(
        tag,
        real_world("syn-north"),
        MeasurandFamily::World,
        class,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[],
        &neutral_facts(),
        at,
    )
}

fn base_spec(claim: &Claim) -> DeriveSpec {
    DeriveSpec {
        subject: claim.subject,
        measurand: claim.measurand.clone(),
        family: claim.family.clone(),
        qty: claim.qty.clone(),
        support: claim.support.clone(),
        additivity: claim.additivity.clone(),
        repr: claim.repr.clone(),
        epistemic: claim.epistemic,
        absence: None,
        uu: claim.uu.clone(),
        validity: claim.validity.clone(),
        origin: claim.origin.clone(),
        forecast: None,
        time: claim.time.clone(),
        determinism: DeterminismClass::Exact,
        supersedes: None,
        docs: vec![],
    }
}

fn sample_transform(kind: TransformKind, enc: Option<Interval<ExactQty>>) -> Transform {
    let digest = match &kind {
        TransformKind::ConversionCard(c) => c.card_ref().0,
        _ => Digest32([0x77; 32]),
    };
    Transform {
        digest,
        kind,
        estimator: None,
        fallback: None,
        certified_enclosure: enc,
    }
}

fn sample_card(evidence: EvidenceClass) -> ConversionCard {
    let bases: BasisSet = [BasisTag::Solid, BasisTag::InsideBark].into_iter().collect();
    let from = MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("fia.v1").unwrap(),
        bases.clone(),
    )
    .unwrap();
    let to = MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("fia.v2").unwrap(),
        bases,
    )
    .unwrap();
    ConversionCard::new(
        CardId::new("card-derive-test").unwrap(),
        from,
        to,
        CardSupport {
            species_group: CodeId::new("pine").unwrap(),
            product: None,
            region: RegionId::new("us-se").unwrap(),
            diameter_class: None,
            season: SeasonMask::ALL_YEAR,
            mill: None,
        },
        CardForm::Constant(ExactQty::new(2, 0, u(21))),
        None,
        evidence,
        ValidityBox::new(vec![(
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes([CodeId::new("pine").unwrap()].into_iter().collect()),
        )])
        .unwrap(),
        DocRef::ReferenceOnly {
            sha256: Sha256([0x12; 32]),
            locator: Url::parse("urn:test:derive-card").unwrap(),
            licence: LicenceTier::T1PublicDomain,
        },
    )
    .unwrap()
}

// -----------------------------------------------------------------------------
// NL-1 Colour composition & ValidityBox intersection
// -----------------------------------------------------------------------------

#[test]
fn nl1_weakest_colour() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let enc = Interval::new_exact(ExactQty::new(10, 0, u(11)), ExactQty::new(20, 0, u(11))).unwrap();

    let v1 = leaf_verified(1, at.clone());
    let v2 = leaf_verified(2, at.clone());
    let val1 = leaf_validated(3, range_box("dbh", 10, 40, u(5)), 0xA1, at.clone());
    let val2 = leaf_validated(4, range_box("dbh", 20, 50, u(5)), 0xA2, at.clone());
    let est1 = leaf_estimated(5, EvidenceClass::ModelledUncalibrated, at.clone());
    let est2 = leaf_estimated(6, EvidenceClass::Assumed, at.clone());

    type LeafPair<'a> = (&'a (Claim, ClaimAssessment), &'a (Claim, ClaimAssessment), u8);
    let pairs: [LeafPair<'_>; 9] = [
        (&v1, &v2, 3),     // Verified + Verified -> Verified (rank 3)
        (&v1, &val1, 2),   // Verified + Validated -> Validated (rank 2)
        (&v1, &est1, 1),   // Verified + Estimated -> Estimated (rank 1)
        (&val1, &v2, 2),   // Validated + Verified -> Validated
        (&val1, &val2, 2), // Validated + Validated (overlap) -> Validated
        (&val1, &est1, 1), // Validated + Estimated -> Estimated
        (&est1, &v2, 1),   // Estimated + Verified -> Estimated
        (&est1, &val2, 1), // Estimated + Validated -> Estimated
        (&est1, &est2, 1), // Estimated + Estimated -> Estimated
    ];

    for (idx, (a, b, expected_rank)) in pairs.iter().enumerate() {
        let out = derive(
            base_spec(&a.0),
            &[
                DeriveInput::new(&a.0, &a.1, EdgeKind::Value),
                DeriveInput::new(&b.0, &b.1, EdgeKind::Value),
            ],
            &sample_transform(TransformKind::Preserve, Some(enc)),
            &default_verb(real_world("syn-north")),
            &[],
            &ctx,
        )
        .unwrap();
        assert_eq!(
            out.assessment.color().rank(),
            *expected_rank,
            "pair #{idx} failed NL-1 rank"
        );
        assert!(out.assessment.color().rank() <= a.1.color().rank());
        assert!(out.assessment.color().rank() <= b.1.color().rank());
    }
}

#[test]
fn nl1_verified_needs_certified_enclosure() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let v1 = leaf_verified(10, at.clone());
    let v2 = leaf_verified(11, at);

    // Without certified_enclosure -> degrades to Estimated{"composed", None}.
    let out_none = derive(
        base_spec(&v1.0),
        &[
            DeriveInput::new(&v1.0, &v1.1, EdgeKind::Value),
            DeriveInput::new(&v2.0, &v2.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert!(!out_none.claim.enclosure_certified());
    assert_eq!(
        out_none.assessment.color(),
        &Color::Estimated {
            estimator: EstimatorId::new("composed").unwrap(),
            dispersion: None,
        }
    );

    // With certified_enclosure -> stays Verified over that enclosure.
    let enc = Interval::new_exact(ExactQty::new(20, 0, u(11)), ExactQty::new(40, 0, u(11))).unwrap();
    let out_some = derive(
        base_spec(&v1.0),
        &[
            DeriveInput::new(&v1.0, &v1.1, EdgeKind::Value),
            DeriveInput::new(&v2.0, &v2.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, Some(enc)),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert!(out_some.claim.enclosure_certified());
    assert_eq!(out_some.assessment.color(), &Color::Verified { enclosure: enc });
}

#[test]
fn nl1_validated_regime_intersection() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let a = leaf_validated(12, range_box("dbh", 10, 35, u(5)), 0xB1, at.clone());
    let b = leaf_validated(13, range_box("dbh", 20, 50, u(5)), 0xB2, at);
    let out = derive(
        base_spec(&a.0),
        &[
            DeriveInput::new(&a.0, &a.1, EdgeKind::Value),
            DeriveInput::new(&b.0, &b.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    match out.assessment.color() {
        Color::Validated { regime, .. } => {
            assert_eq!(*regime, range_box("dbh", 20, 35, u(5)));
        }
        other => panic!("expected Validated intersection, got {other:?}"),
    }
}

#[test]
fn nl1_disjoint_regimes_estimated_composed() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let a = leaf_validated(14, range_box("dbh", 10, 20, u(5)), 0xB3, at.clone());
    let b = leaf_validated(15, range_box("dbh", 30, 40, u(5)), 0xB4, at);
    let out = derive(
        base_spec(&a.0),
        &[
            DeriveInput::new(&a.0, &a.1, EdgeKind::Value),
            DeriveInput::new(&b.0, &b.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(
        out.assessment.color(),
        &Color::Estimated {
            estimator: EstimatorId::new("composed").unwrap(),
            dispersion: None,
        }
    );
}

#[test]
fn nl1_estimated_uses_transform_estimator() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let a = leaf_estimated(16, EvidenceClass::ModelledUncalibrated, at.clone());
    let b = leaf_verified(17, at);

    let mut t = sample_transform(TransformKind::DesignEstimator, None);
    t.estimator = Some(EstimatorId::new("horvitz-thompson.v1").unwrap());
    let out = derive(
        base_spec(&a.0),
        &[
            DeriveInput::new(&a.0, &a.1, EdgeKind::Value),
            DeriveInput::new(&b.0, &b.1, EdgeKind::Value),
        ],
        &t,
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(
        out.assessment.color(),
        &Color::Estimated {
            estimator: EstimatorId::new("horvitz-thompson.v1").unwrap(),
            dispersion: None,
        }
    );
}

#[test]
fn nl1_validated_from_certificate() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let cert_a = Digest32([0x31; 32]);
    let cert_b = Digest32([0x19; 32]);
    let regime_a = ValidityBox::new(vec![
        (
            AxisKey::Code(CodeClassId::new("population").unwrap()),
            AxisBound::Codes(
                [CodeId::new("us-se").unwrap(), CodeId::new("us-nw").unwrap()]
                    .into_iter()
                    .collect(),
            ),
        ),
        (
            AxisKey::Measurand(
                MeasurandId::new(
                    QuantityKind::Time,
                    MethodEditionId::new("horizon-yr").unwrap(),
                    BasisSet::new(),
                )
                .unwrap(),
            ),
            AxisBound::Range {
                lo: ExactQty::new(1, 0, u(21)),
                hi: ExactQty::new(10, 0, u(21)),
            },
        ),
    ])
    .unwrap();
    let regime_b = ValidityBox::new(vec![
        (
            AxisKey::Code(CodeClassId::new("population").unwrap()),
            AxisBound::Codes([CodeId::new("us-se").unwrap()].into_iter().collect()),
        ),
        (
            AxisKey::Measurand(
                MeasurandId::new(
                    QuantityKind::Time,
                    MethodEditionId::new("horizon-yr").unwrap(),
                    BasisSet::new(),
                )
                .unwrap(),
            ),
            AxisBound::Range {
                lo: ExactQty::new(3, 0, u(21)),
                hi: ExactQty::new(15, 0, u(21)),
            },
        ),
    ])
    .unwrap();
    let a = leaf_validated(18, regime_a, 0x31, at.clone());
    let b = leaf_validated(19, regime_b, 0x19, at);
    assert!(matches!(a.1.color(), Color::Validated { dataset, .. } if *dataset == cert_a));
    assert!(matches!(b.1.color(), Color::Validated { dataset, .. } if *dataset == cert_b));

    let out = derive(
        base_spec(&a.0),
        &[
            DeriveInput::new(&a.0, &a.1, EdgeKind::Value),
            DeriveInput::new(&b.0, &b.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();

    // Expected dataset = derive_key("FMT-ASSESS-1/color-dataset") over ascending [cert_b, cert_a].
    let mut h = DomainHasher::new("FMT-ASSESS-1/color-dataset");
    h.update(&cert_b.0);
    h.update(&cert_a.0);
    let expected_ds = Digest32(*h.finalize().as_bytes());
    match out.assessment.color() {
        Color::Validated { regime, dataset } => {
            assert_eq!(*dataset, expected_ds);
            assert_eq!(regime.axes().len(), 2);
        }
        other => panic!("expected Validated, got {other:?}"),
    }
}

#[test]
fn nl1_color_dataset_golden() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let d1 = Digest32([0x10; 32]);
    let d2 = Digest32([0x20; 32]);
    let box_ = range_box("dbh", 5, 50, u(5));
    let a = leaf_validated(20, box_.clone(), 0x20, at.clone());
    let b = leaf_validated(21, box_.clone(), 0x10, at.clone());
    let c = leaf_validated(22, box_, 0x20, at); // duplicate dataset 0x20

    let out = derive(
        base_spec(&a.0),
        &[
            DeriveInput::new(&a.0, &a.1, EdgeKind::Value),
            DeriveInput::new(&b.0, &b.1, EdgeKind::Value),
            DeriveInput::new(&c.0, &c.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();

    let mut hasher = DomainHasher::new("FMT-ASSESS-1/color-dataset");
    hasher.update(&d1.0);
    hasher.update(&d2.0);
    let expected = Digest32(*hasher.finalize().as_bytes());
    assert!(matches!(
        out.assessment.color(),
        Color::Validated { dataset, .. } if *dataset == expected
    ));
}

#[test]
fn validity_box_intersection() {
    let a = ValidityBox::new(vec![
        (
            AxisKey::Measurand(
                MeasurandId::new(
                    QuantityKind::Length,
                    MethodEditionId::new("dbh").unwrap(),
                    BasisSet::new(),
                )
                .unwrap(),
            ),
            AxisBound::Range {
                lo: ExactQty::new(10, 0, u(5)),
                hi: ExactQty::new(30, 0, u(5)),
            },
        ),
        (
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes(
                [CodeId::new("pine").unwrap(), CodeId::new("oak").unwrap()]
                    .into_iter()
                    .collect(),
            ),
        ),
    ])
    .unwrap();
    let b = ValidityBox::new(vec![
        (
            AxisKey::Measurand(
                MeasurandId::new(
                    QuantityKind::Length,
                    MethodEditionId::new("dbh").unwrap(),
                    BasisSet::new(),
                )
                .unwrap(),
            ),
            AxisBound::Range {
                lo: ExactQty::new(20, 0, u(5)),
                hi: ExactQty::new(40, 0, u(5)),
            },
        ),
        (
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes(
                [CodeId::new("pine").unwrap(), CodeId::new("fir").unwrap()]
                    .into_iter()
                    .collect(),
            ),
        ),
        (
            AxisKey::Code(CodeClassId::new("region").unwrap()),
            AxisBound::Codes([CodeId::new("us-se").unwrap()].into_iter().collect()),
        ),
    ])
    .unwrap();
    let inter = a.intersection(&b).unwrap().unwrap();
    assert_eq!(inter.axes().len(), 3);

    // Disjoint shared axis -> empty box (None).
    let disjoint = ValidityBox::new(vec![(
        AxisKey::Code(CodeClassId::new("species").unwrap()),
        AxisBound::Codes([CodeId::new("birch").unwrap()].into_iter().collect()),
    )])
    .unwrap();
    assert_eq!(a.intersection(&disjoint).unwrap(), None);
}

// -----------------------------------------------------------------------------
// NL-2 Class meet & TransformCap minting
// -----------------------------------------------------------------------------

#[test]
fn nl2_meet_value_selection() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let measured = leaf_verified(23, at.clone());
    let assertion = leaf_estimated(24, EvidenceClass::Assertion, at);

    // Audit edge with Assertion does NOT lower Measured/Derived.
    let with_audit = derive(
        base_spec(&measured.0),
        &[
            DeriveInput::new(&measured.0, &measured.1, EdgeKind::Value),
            DeriveInput::new(&assertion.0, &assertion.1, EdgeKind::Audit),
        ],
        &sample_transform(TransformKind::DesignEstimator, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(with_audit.claim.evidence(), &EvidenceClass::Derived);

    // Selection edge with Assertion DOES lower class to Assertion.
    let with_sel = derive(
        base_spec(&measured.0),
        &[
            DeriveInput::new(&measured.0, &measured.1, EdgeKind::Value),
            DeriveInput::new(&assertion.0, &assertion.1, EdgeKind::Selection),
        ],
        &sample_transform(TransformKind::DesignEstimator, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(with_sel.claim.evidence(), &EvidenceClass::Assertion);
}

#[test]
fn nl2_transferred_distinct_aoa() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let aoa_a = AoaId(Digest32([0x0A; 32]));
    let aoa_b = AoaId(Digest32([0x0B; 32]));
    let ta1 = leaf_estimated(25, EvidenceClass::Transferred { aoa: aoa_a }, at.clone());
    let ta2 = leaf_estimated(26, EvidenceClass::Transferred { aoa: aoa_a }, at.clone());
    let tb = leaf_estimated(27, EvidenceClass::Transferred { aoa: aoa_b }, at);

    let same = derive(
        base_spec(&ta1.0),
        &[
            DeriveInput::new(&ta1.0, &ta1.1, EdgeKind::Value),
            DeriveInput::new(&ta2.0, &ta2.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(
        same.claim.evidence(),
        &EvidenceClass::Transferred { aoa: aoa_a }
    );

    let diff = derive(
        base_spec(&ta1.0),
        &[
            DeriveInput::new(&ta1.0, &ta1.1, EdgeKind::Value),
            DeriveInput::new(&tb.0, &tb.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(diff.claim.evidence(), &EvidenceClass::ModelledUncalibrated);
}

#[test]
fn cap_conversion_card() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_verified(28, at);
    let card = sample_card(EvidenceClass::ModelledCalibrated);
    let out = derive(
        base_spec(&inp.0),
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::ConversionCard(card.clone()), None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out.claim.evidence(), &EvidenceClass::ModelledCalibrated);
    assert_eq!(out.claim.provenance.transform(), card.card_ref().0);
}

#[test]
fn cap_exact_renderer_no_ceiling() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_verified(29, at);
    let rule = RuleEditionId("contract.v1".into());
    let mut spec = base_spec(&inp.0);
    spec.family = MeasurandFamily::Contract { rule: rule.clone() };
    let out = derive(
        spec,
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::ExactRenderer { rule }, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out.claim.evidence(), &EvidenceClass::Measured);
}

#[test]
fn cap_design_estimator_derived() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_verified(30, at);
    let out = derive(
        base_spec(&inp.0),
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::DesignEstimator, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out.claim.evidence(), &EvidenceClass::Derived);
}

#[test]
fn cap_model_kernel_calibrated() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_verified(31, at);
    let spec = base_spec(&inp.0);
    let scope = claim_scope_parts(spec.forecast, &spec.family, &spec.measurand, spec.subject);

    // Without calibration evidence -> ModelledUncalibrated.
    let uncal = derive(
        spec.clone(),
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::ModelKernel { calibration: None }, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(uncal.claim.evidence(), &EvidenceClass::ModelledUncalibrated);

    // With in-scope WithinToleranceCert -> ModelledCalibrated.
    let cert = CalibrationEvidence::for_test(
        CalibRecordId(Digest32([0x55; 32])),
        CalibEvidenceKind::WithinToleranceCert,
        scope,
        Digest32([0x11; 32]),
        None,
        None,
        Some(Digest32([0x66; 32])),
    );
    let cal = derive(
        spec,
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(
            TransformKind::ModelKernel {
                calibration: Some(cert),
            },
            None,
        ),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(cal.claim.evidence(), &EvidenceClass::ModelledCalibrated);
}

#[test]
fn cap_causal_randomized_derived() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_verified(32, at);
    let record = Digest32([0xC1; 32]);
    let mut spec = base_spec(&inp.0);
    spec.family = MeasurandFamily::PopulationEffect { evidence: record };
    let out = derive(
        spec,
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(
            TransformKind::CausalRecord {
                record,
                design: DesignKind::Randomized,
            },
            None,
        ),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out.claim.evidence(), &EvidenceClass::Derived);
}

#[test]
fn cap_causal_non_randomized_modelled_uncalibrated() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_verified(33, at);
    let record = Digest32([0xC2; 32]);
    for design in [DesignKind::Observational, DesignKind::QuasiExperimental] {
        let mut spec = base_spec(&inp.0);
        spec.family = MeasurandFamily::PopulationEffect { evidence: record };
        let out = derive(
            spec,
            &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
            &sample_transform(TransformKind::CausalRecord { record, design }, None),
            &default_verb(real_world("syn-north")),
            &[],
            &ctx,
        )
        .unwrap();
        assert_eq!(out.claim.evidence(), &EvidenceClass::ModelledUncalibrated);
    }
}

#[test]
fn cap_sealed_branch_real_individual_le_elicited() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let branch = BranchRef::of(&BranchSpec {
        world: WorldId(Digest32([0x01; 32])),
        at: ForestTime::from_micros(1_700_000_000_000_000),
        intervention: InterventionId(Digest32([0x02; 32])),
        draw: DrawKey(Digest32([0x03; 32])),
    });

    // Real individual Counterfactual stays <= Elicited.
    let real_in = leaf_verified(34, at.clone());
    let mut real_spec = base_spec(&real_in.0);
    real_spec.family = MeasurandFamily::Counterfactual { branch };
    let real_out = derive(
        real_spec,
        &[DeriveInput::new(&real_in.0, &real_in.1, EdgeKind::Value)],
        &sample_transform(TransformKind::SealedBranch { branch }, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(real_out.claim.evidence(), &EvidenceClass::Elicited);

    // Sim SealedWorld Counterfactual gets Derived.
    let sw = sim_world("W-1", 0x44);
    let sim_in = make_leaf_full(
        35,
        sw.clone(),
        MeasurandFamily::World,
        EvidenceClass::Measured,
        true,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[],
        &facts,
        at,
    );
    let mut sim_spec = base_spec(&sim_in.0);
    sim_spec.family = MeasurandFamily::Counterfactual { branch };
    sim_spec.support.space = SpatialSupport::SealedWorld {
        family: FamilyDigest(Digest32([0x44; 32])),
        draw: DrawId(Digest32([0x99; 32])),
    };
    let sim_out = derive(
        sim_spec,
        &[DeriveInput::new(&sim_in.0, &sim_in.1, EdgeKind::Value)],
        &sample_transform(TransformKind::SealedBranch { branch }, None),
        &default_verb(sw),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(sim_out.claim.evidence(), &EvidenceClass::Derived);
}

#[test]
fn transform_digest_equals_provenance() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_verified(36, at);
    let mut t = sample_transform(TransformKind::DesignEstimator, None);
    t.digest = Digest32([0x5A; 32]);
    let out = derive(
        base_spec(&inp.0),
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &t,
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out.claim.provenance.transform(), Digest32([0x5A; 32]));
}

#[test]
fn cap_enclosure_mark() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_verified(37, at);
    let enc = Interval::new_exact(ExactQty::new(10, 0, u(11)), ExactQty::new(20, 0, u(11))).unwrap();

    let with_enc = derive(
        base_spec(&inp.0),
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::Preserve, Some(enc)),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert!(with_enc.claim.enclosure_certified());

    let without_enc = derive(
        base_spec(&inp.0),
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert!(!without_enc.claim.enclosure_certified());
}

#[test]
fn derive_only_caller_of_claim_new() {
    // Production source check (zero std::fs, check-caps clean): no production
    // module outside `derive.rs` invokes `Claim::new(` to construct derived claims.
    let prod_files: [(&str, &str); 16] = [
        ("lib.rs", include_str!("../lib.rs")),
        ("claim.rs", include_str!("../claim.rs")),
        ("claim/assess.rs", include_str!("../claim/assess.rs")),
        ("claim/calibration.rs", include_str!("../claim/calibration.rs")),
        ("claim/card.rs", include_str!("../claim/card.rs")),
        ("claim/codec.rs", include_str!("../claim/codec.rs")),
        ("claim/color.rs", include_str!("../claim/color.rs")),
        ("claim/conservation.rs", include_str!("../claim/conservation.rs")),
        ("claim/evidence.rs", include_str!("../claim/evidence.rs")),
        ("claim/interval.rs", include_str!("../claim/interval.rs")),
        ("claim/map.rs", include_str!("../claim/map.rs")),
        ("claim/provenance.rs", include_str!("../claim/provenance.rs")),
        ("claim/representation.rs", include_str!("../claim/representation.rs")),
        ("claim/state.rs", include_str!("../claim/state.rs")),
        ("claim/support.rs", include_str!("../claim/support.rs")),
        ("units_json.rs", include_str!("../units_json.rs")),
    ];
    for (name, src) in prod_files {
        let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
        let non_doc: String = prod
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !non_doc.contains("Claim::new("),
            "production code in {name} must not call Claim::new directly; route derived claims through derive::derive"
        );
    }
    let derive_prod = include_str!("../derive.rs")
        .split("#[cfg(test)]")
        .next()
        .unwrap();
    assert!(derive_prod.contains("Claim::new("));
}

// -----------------------------------------------------------------------------
// NL-3 Attestation authority only + scope check
// -----------------------------------------------------------------------------

#[test]
fn nl3_attestation_authority_only() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_estimated(38, EvidenceClass::Assertion, at);
    let verb = default_verb(real_world("syn-north"));
    let act = VerifiedHumanAct::for_test(
        HumanActId(Digest32([0x91; 32])),
        Principal::Baseline {
            id: BaselineId::new("signer-1").unwrap(),
        },
        verb.scope,
    );

    let without = derive(
        base_spec(&inp.0),
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::Preserve, None),
        &verb,
        &[],
        &ctx,
    )
    .unwrap();
    let with = derive(
        base_spec(&inp.0),
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::Preserve, None),
        &verb,
        std::slice::from_ref(&act),
        &ctx,
    )
    .unwrap();

    assert_eq!(with.claim.evidence(), without.claim.evidence());
    assert_eq!(with.assessment.color(), without.assessment.color());
    assert!(!without.assessment.authority().attested);
    assert!(with.assessment.authority().attested);
    assert_eq!(with.assessment.authority().attestations, vec![act.act()]);
}

#[test]
fn nl3_act_scope_checked() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_verified(39, at);
    let verb = default_verb(real_world("syn-north"));
    let wrong_scope_act = VerifiedHumanAct::for_test(
        HumanActId(Digest32([0x92; 32])),
        Principal::Baseline {
            id: BaselineId::new("signer-2").unwrap(),
        },
        Digest32([0xFF; 32]), // != verb.scope (0xAA)
    );
    let out = derive(
        base_spec(&inp.0),
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::Preserve, None),
        &verb,
        &[wrong_scope_act],
        &ctx,
    )
    .unwrap();
    assert!(!out.assessment.authority().attested);
    assert!(out.assessment.authority().attestations.is_empty());
    assert!(out.claim.provenance.human_acts().is_empty());
}

// -----------------------------------------------------------------------------
// NL-4 Calibration inheritance (Contract only)
// -----------------------------------------------------------------------------

#[test]
fn nl4_non_contract_starts_uncalibrated() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let val = leaf_validated(40, range_box("dbh", 10, 40, u(5)), 0xC1, at);
    assert!(val
        .1
        .calibration()
        .iter()
        .any(|f| matches!(f, CalibrationFlag::WithinTolerance(_))));

    let out = derive(
        base_spec(&val.0),
        &[DeriveInput::new(&val.0, &val.1, EdgeKind::Value)],
        &sample_transform(TransformKind::DesignEstimator, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out.assessment.calibration(), &[CalibrationFlag::Uncalibrated]);
}

#[test]
fn nl4_contract_calibration_meet() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let rule = RuleEditionId("contract.v1".into());

    // Common WithinTolerance -> Contract inherits both records.
    let v1 = leaf_validated(41, range_box("dbh", 10, 40, u(5)), 0xD1, at.clone());
    let v2 = leaf_validated(42, range_box("dbh", 10, 40, u(5)), 0xD2, at.clone());
    let mut spec = base_spec(&v1.0);
    spec.family = MeasurandFamily::Contract { rule: rule.clone() };
    let out_common = derive(
        spec.clone(),
        &[
            DeriveInput::new(&v1.0, &v1.1, EdgeKind::Value),
            DeriveInput::new(&v2.0, &v2.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::ExactRenderer { rule: rule.clone() }, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(
        out_common.assessment.calibration(),
        &[
            CalibrationFlag::WithinTolerance(CalibRecordId(Digest32([0xD1; 32]))),
            CalibrationFlag::WithinTolerance(CalibRecordId(Digest32([0xD2; 32]))),
        ]
    );

    // DriftAlarm on any input absorbs into DriftAlarm.
    let alarm_ev = CalibrationEvidence::for_test(
        CalibRecordId(Digest32([0xD9; 32])),
        CalibEvidenceKind::DriftAlarm,
        Digest32([0; 32]),
        Digest32([1; 32]),
        None,
        None,
        None,
    );
    let alarmed = make_leaf_full(
        43,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::ModelledUncalibrated,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[alarm_ev],
        &facts,
        at.clone(),
    );
    let out_alarm = derive(
        spec.clone(),
        &[
            DeriveInput::new(&v1.0, &v1.1, EdgeKind::Value),
            DeriveInput::new(&alarmed.0, &alarmed.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::ExactRenderer { rule: rule.clone() }, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(
        out_alarm.assessment.calibration(),
        &[CalibrationFlag::DriftAlarm(CalibRecordId(Digest32([0xD9; 32])))]
    );

    // Uncalibrated + WithinTolerance -> Uncalibrated.
    let uncal = leaf_estimated(44, EvidenceClass::Derived, at);
    let out_uncal = derive(
        spec,
        &[
            DeriveInput::new(&v1.0, &v1.1, EdgeKind::Value),
            DeriveInput::new(&uncal.0, &uncal.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::ExactRenderer { rule }, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(
        out_uncal.assessment.calibration(),
        &[CalibrationFlag::Uncalibrated]
    );
}

// -----------------------------------------------------------------------------
// NL-5 KnowledgeState no-upgrade
// -----------------------------------------------------------------------------

#[test]
fn nl5_no_upgrade() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let known = leaf_verified(45, at.clone());

    let mut red_facts = neutral_facts();
    red_facts.rows = RowState::Redacted;
    let redacted = make_leaf_full(
        46,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Measured,
        true,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[],
        &red_facts,
        at.clone(),
    );
    let out_red = derive(
        base_spec(&known.0),
        &[
            DeriveInput::new(&known.0, &known.1, EdgeKind::Value),
            DeriveInput::new(&redacted.0, &redacted.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out_red.assessment.state(), KnowledgeState::Redacted);

    // Stale ∧ Conflicted -> Stale (precedence: Stale > Conflicted).
    let mut stale_facts = neutral_facts();
    stale_facts.source_revised = true;
    let stale = make_leaf_full(
        47,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Measured,
        true,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[],
        &stale_facts,
        at.clone(),
    );
    let mut conf_facts = neutral_facts();
    conf_facts.conflicted = true;
    let conflicted = make_leaf_full(
        48,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Measured,
        true,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[],
        &conf_facts,
        at,
    );
    let out_sc = derive(
        base_spec(&stale.0),
        &[
            DeriveInput::new(&stale.0, &stale.1, EdgeKind::Value),
            DeriveInput::new(&conflicted.0, &conflicted.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out_sc.assessment.state(), KnowledgeState::Stale);
}

// -----------------------------------------------------------------------------
// NL-6 Refused absorbing unless declared fallback
// -----------------------------------------------------------------------------

#[test]
fn nl6_refused_absorbing() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let ok_in = leaf_verified(49, at.clone());
    let ref_val = Refusal::at(REF_104, "test.unidentified").unwrap();
    let refused_in = make_leaf_full(
        50,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Refused(ref_val.clone()),
        None,
        &[],
        &facts,
        at,
    );
    let out = derive(
        base_spec(&ok_in.0), // caller tries to pass non-Refused Interval
        &[
            DeriveInput::new(&ok_in.0, &ok_in.1, EdgeKind::Value),
            DeriveInput::new(&refused_in.0, &refused_in.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out.claim.repr, Representation::Refused(ref_val));
    assert_eq!(out.assessment.state(), KnowledgeState::Unknown);
}

#[test]
fn nl6_declared_fallback_manski() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let ref_val = Refusal::at(REF_104, "absence.unrecorded").unwrap();
    let a4_in = make_leaf_full(
        51,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Refused(ref_val),
        Some(AbsenceClass::A4),
        &[],
        &facts,
        at,
    );
    let mut spec = base_spec(&a4_in.0);
    spec.absence = Some(AbsenceClass::A4);
    spec.repr = Representation::Interval(make_partial_id(0, 1, u(11)));
    let mut t = sample_transform(TransformKind::Preserve, None);
    t.fallback = Some(IdentificationFallback::ManskiBounds);

    let out = derive(
        spec,
        &[DeriveInput::new(&a4_in.0, &a4_in.1, EdgeKind::Value)],
        &t,
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    match &out.claim.repr {
        Representation::Interval(iv) => {
            assert_eq!(iv.kind(), IntervalKind::PartialIdentification);
            assert!(iv.level().is_none());
        }
        other => panic!("expected PartialIdentification interval, got {other:?}"),
    }
    assert_eq!(out.assessment.state(), KnowledgeState::Unknown);
}

#[test]
fn nl6_declared_fallback_partial_identification() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let ref_val = Refusal::at(REF_104, "causal.partial").unwrap();
    let refused_in = make_leaf_full(
        52,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Refused(ref_val),
        None,
        &[],
        &facts,
        at,
    );
    let mut t = sample_transform(TransformKind::Preserve, None);
    t.fallback = Some(IdentificationFallback::PartialIdentification);

    // Passing a non-PartialIdentification interval is refused (110).
    let mut bad_spec = base_spec(&refused_in.0);
    bad_spec.repr = Representation::Interval(make_enclosure(0, 10, u(11)));
    assert_eq!(
        derive(
            bad_spec,
            &[DeriveInput::new(&refused_in.0, &refused_in.1, EdgeKind::Value)],
            &t,
            &default_verb(real_world("syn-north")),
            &[],
            &ctx,
        )
        .unwrap_err()
        .code()
        .0,
        110
    );

    // Passing PartialIdentification interval succeeds and stays Unknown.
    let mut ok_spec = base_spec(&refused_in.0);
    ok_spec.repr = Representation::Interval(make_partial_id(2, 8, u(11)));
    let out = derive(
        ok_spec,
        &[DeriveInput::new(&refused_in.0, &refused_in.1, EdgeKind::Value)],
        &t,
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert!(matches!(
        &out.claim.repr,
        Representation::Interval(iv) if iv.kind() == IntervalKind::PartialIdentification
    ));
    assert_eq!(out.assessment.state(), KnowledgeState::Unknown);
}

// -----------------------------------------------------------------------------
// NL-7 & NL-14 Confidentiality join including Audit; no declassification
// -----------------------------------------------------------------------------

#[test]
fn nl7_confidentiality_join_includes_audit() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let pub_in = leaf_verified(53, at.clone());
    let mut mnpi_label = Label::public();
    mnpi_label.tier = LabelTier::Mnpi;
    mnpi_label.tenants.insert(TenantId::new("secret-co").unwrap());
    let audit_mnpi = make_leaf_full(
        54,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Assertion,
        false,
        ValidityBox::new(vec![]).unwrap(),
        mnpi_label,
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[],
        &facts,
        at,
    );

    let out = derive(
        base_spec(&pub_in.0),
        &[
            DeriveInput::new(&pub_in.0, &pub_in.1, EdgeKind::Value),
            DeriveInput::new(&audit_mnpi.0, &audit_mnpi.1, EdgeKind::Audit),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out.claim.confidentiality.tier, LabelTier::Mnpi);
    assert!(out
        .claim
        .confidentiality
        .tenants
        .contains(&TenantId::new("secret-co").unwrap()));
    assert_eq!(out.assessment.state(), KnowledgeState::Redacted);
    // Audit did not lower evidence class.
    assert_eq!(out.claim.evidence(), &EvidenceClass::Measured);
}

#[test]
fn nl14_no_declassify() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let mut lbl = Label::public();
    lbl.tier = LabelTier::Venture;
    let ocap = OcapEntry {
        nation: NationId::new("nation-1").unwrap(),
        agreement: Some(Digest32([0x44; 32])),
        mode: PossessionMode::Custodial,
        scope: SubjectScope::default(),
        rights: ["sovereign".to_string()].into_iter().collect(),
    };
    lbl.ocap.insert(ocap.clone());
    lbl.statutory.insert(StatutoryFlag::FiaTpoProtected);
    lbl.basket_sides
        .insert((BasketId::new("basket-1").unwrap(), BasketSide::Buy));
    let t3_licences = LicenceSet {
        tiers: [LicenceTierKey::T3].into_iter().collect(),
        sources: Default::default(),
    };
    lbl.licences = t3_licences.clone();

    let restricted = make_leaf_full(
        55,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        lbl,
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[],
        &facts,
        at.clone(),
    );
    let public_in = leaf_verified(56, at);
    let out = derive(
        base_spec(&public_in.0),
        &[
            DeriveInput::new(&public_in.0, &public_in.1, EdgeKind::Value),
            DeriveInput::new(&restricted.0, &restricted.1, EdgeKind::Audit),
        ],
        &sample_transform(TransformKind::DesignEstimator, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert!(out.claim.confidentiality.ocap.contains(&ocap));
    assert!(out
        .claim
        .confidentiality
        .statutory
        .contains(&StatutoryFlag::FiaTpoProtected));
    assert_eq!(out.claim.confidentiality.licences, t3_licences);
}

// -----------------------------------------------------------------------------
// NL-9 Family transform table & INV-CLAIM-4
// -----------------------------------------------------------------------------

#[test]
fn nl9_family_change_requires_transform_113() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let world_in = leaf_verified(57, at);
    let mut spec = base_spec(&world_in.0);
    spec.family = MeasurandFamily::Contract {
        rule: RuleEditionId("sale.v1".into()),
    };
    let err = derive(
        spec,
        &[DeriveInput::new(&world_in.0, &world_in.1, EdgeKind::Value)],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_113);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn nl9_individual_unobserved_never_world() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let branch = BranchRef(Digest32([0xAB; 32]));
    let cf_in = make_leaf_full(
        58,
        real_world("syn-north"),
        MeasurandFamily::Counterfactual { branch },
        EvidenceClass::Elicited,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Interval(make_enclosure(10, 20, u(11))),
        None,
        &[],
        &facts,
        at,
    );
    let mut spec = base_spec(&cf_in.0);
    spec.family = MeasurandFamily::World;
    for kind in [
        TransformKind::Preserve,
        TransformKind::ExactRenderer {
            rule: RuleEditionId("r1".into()),
        },
        TransformKind::SealedBranch { branch },
        TransformKind::CausalRecord {
            record: Digest32([1; 32]),
            design: DesignKind::Randomized,
        },
        TransformKind::ConversionCard(sample_card(EvidenceClass::Derived)),
    ] {
        let err = derive(
            spec.clone(),
            &[DeriveInput::new(&cf_in.0, &cf_in.1, EdgeKind::Value)],
            &sample_transform(kind, None),
            &default_verb(real_world("syn-north")),
            &[],
            &ctx,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_113);
    }
}

#[test]
fn nl9_transform_table() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let rule = RuleEditionId("r1".into());
    let branch = BranchRef(Digest32([0xBB; 32]));
    let rec = Digest32([0xCC; 32]);
    let w_in = leaf_verified(59, at.clone());

    // 1. World -> Contract via ExactRenderer OK.
    let mut s_con = base_spec(&w_in.0);
    s_con.family = MeasurandFamily::Contract { rule: rule.clone() };
    let con_out = derive(
        s_con,
        &[DeriveInput::new(&w_in.0, &w_in.1, EdgeKind::Value)],
        &sample_transform(TransformKind::ExactRenderer { rule: rule.clone() }, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(con_out.claim.family, MeasurandFamily::Contract { rule: rule.clone() });

    // 2. Contract -> Contract via ExactRenderer OK.
    let rule2 = RuleEditionId("r2".into());
    let mut s_con2 = base_spec(&con_out.claim);
    s_con2.family = MeasurandFamily::Contract { rule: rule2.clone() };
    assert!(derive(
        s_con2,
        &[DeriveInput::new(&con_out.claim, &con_out.assessment, EdgeKind::Value)],
        &sample_transform(TransformKind::ExactRenderer { rule: rule2 }, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .is_ok());

    // 3. World -> PopulationEffect via CausalRecord OK; Contract -> PopulationEffect 113.
    let mut s_pop = base_spec(&w_in.0);
    s_pop.family = MeasurandFamily::PopulationEffect { evidence: rec };
    assert!(derive(
        s_pop.clone(),
        &[DeriveInput::new(&w_in.0, &w_in.1, EdgeKind::Value)],
        &sample_transform(
            TransformKind::CausalRecord {
                record: rec,
                design: DesignKind::Randomized
            },
            None
        ),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .is_ok());
    assert_eq!(
        derive(
            s_pop,
            &[DeriveInput::new(&con_out.claim, &con_out.assessment, EdgeKind::Value)],
            &sample_transform(
                TransformKind::CausalRecord {
                    record: rec,
                    design: DesignKind::Randomized
                },
                None
            ),
            &default_verb(real_world("syn-north")),
            &[],
            &ctx,
        )
        .unwrap_err()
        .code(),
        REF_113
    );

    // 4. World -> ModelContrast via SealedBranch OK; ConversionCard keeps family, rejects change.
    let mut s_mc = base_spec(&w_in.0);
    s_mc.family = MeasurandFamily::ModelContrast { branch };
    assert!(derive(
        s_mc.clone(),
        &[DeriveInput::new(&w_in.0, &w_in.1, EdgeKind::Value)],
        &sample_transform(TransformKind::SealedBranch { branch }, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .is_ok());
    assert_eq!(
        derive(
            s_mc,
            &[DeriveInput::new(&w_in.0, &w_in.1, EdgeKind::Value)],
            &sample_transform(
                TransformKind::ConversionCard(sample_card(EvidenceClass::Derived)),
                None
            ),
            &default_verb(real_world("syn-north")),
            &[],
            &ctx,
        )
        .unwrap_err()
        .code(),
        REF_113
    );
}

// -----------------------------------------------------------------------------
// NL-10 World/scope join table (FFOREST-REF-114)
// -----------------------------------------------------------------------------

#[test]
fn nl10_world_table() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };

    // Four lawful rows:
    for (idx, w) in [
        real_world("ten-a"),
        shadow_world("ten-a"),
        sim_world("W-1", 0x11),
        replay_world(500, Some(Digest32([0x22; 32]))),
    ]
    .into_iter()
    .enumerate()
    {
        let a = make_leaf_full(
            60 + idx as u8,
            w.clone(),
            MeasurandFamily::World,
            EvidenceClass::Derived,
            false,
            ValidityBox::new(vec![]).unwrap(),
            Label::public(),
            Representation::Interval(make_enclosure(10, 20, u(11))),
            None,
            &[],
            &facts,
            at.clone(),
        );
        let b = make_leaf_full(
            70 + idx as u8,
            w.clone(),
            MeasurandFamily::World,
            EvidenceClass::Derived,
            false,
            ValidityBox::new(vec![]).unwrap(),
            Label::public(),
            Representation::Interval(make_enclosure(10, 20, u(11))),
            None,
            &[],
            &facts,
            at.clone(),
        );
        let out = derive(
            base_spec(&a.0),
            &[
                DeriveInput::new(&a.0, &a.1, EdgeKind::Value),
                DeriveInput::new(&b.0, &b.1, EdgeKind::Value),
            ],
            &sample_transform(TransformKind::Preserve, None),
            &default_verb(w.clone()),
            &[],
            &ctx,
        )
        .unwrap();
        assert_eq!(out.claim.world, w);
    }

    // Five refusing rows (each REF_114, exit 3):
    let mismatches: [(WorldKind, WorldKind, &str); 5] = [
        (real_world("ten-a"), shadow_world("ten-a"), "world.kind"),
        (real_world("ten-a"), real_world("ten-b"), "world.tenant"),
        (sim_world("W-1", 0x11), sim_world("W-2", 0x11), "world.instance"),
        (sim_world("W-1", 0x11), sim_world("W-1", 0x22), "world.instance"),
        (
            replay_world(500, Some(Digest32([0x22; 32]))),
            replay_world(500, Some(Digest32([0x33; 32]))),
            "world.instance",
        ),
    ];
    for (idx, (wa, wb, expected_where)) in mismatches.into_iter().enumerate() {
        let a = make_leaf_full(
            80 + idx as u8,
            wa.clone(),
            MeasurandFamily::World,
            EvidenceClass::Derived,
            false,
            ValidityBox::new(vec![]).unwrap(),
            Label::public(),
            Representation::Interval(make_enclosure(10, 20, u(11))),
            None,
            &[],
            &facts,
            at.clone(),
        );
        let b = make_leaf_full(
            90 + idx as u8,
            wb,
            MeasurandFamily::World,
            EvidenceClass::Derived,
            false,
            ValidityBox::new(vec![]).unwrap(),
            Label::public(),
            Representation::Interval(make_enclosure(10, 20, u(11))),
            None,
            &[],
            &facts,
            at.clone(),
        );
        let err = derive(
            base_spec(&a.0),
            &[
                DeriveInput::new(&a.0, &a.1, EdgeKind::Value),
                DeriveInput::new(&b.0, &b.1, EdgeKind::Value),
            ],
            &sample_transform(TransformKind::Preserve, None),
            &default_verb(wa),
            &[],
            &ctx,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_114);
        assert_eq!(err.exit().0, 3);
        assert_eq!(err.where_().as_str(), expected_where);
    }
}

// -----------------------------------------------------------------------------
// NL-11 Absence preservation, NL-12 Hindcast, NL-13 Card meet
// -----------------------------------------------------------------------------

#[test]
fn nl11_a0_a1_not_absent() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    for abs in [AbsenceClass::A0, AbsenceClass::A1] {
        let inp = make_leaf_full(
            100,
            real_world("syn-north"),
            MeasurandFamily::World,
            EvidenceClass::Derived,
            false,
            ValidityBox::new(vec![]).unwrap(),
            Label::public(),
            Representation::Interval(make_enclosure(0, 1, u(11))),
            Some(abs),
            &[],
            &facts,
            at.clone(),
        );
        assert_eq!(inp.1.state(), KnowledgeState::NotObservable);

        // Attempting to relabel A0/A1 as A2 (absent) refuses 122.
        let mut bad_spec = base_spec(&inp.0);
        bad_spec.absence = Some(AbsenceClass::A2);
        let err = derive(
            bad_spec,
            &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
            &sample_transform(TransformKind::Preserve, None),
            &default_verb(real_world("syn-north")),
            &[],
            &ctx,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_122);

        // Keeping A0/A1 keeps state NotObservable (never numeric).
        let mut ok_spec = base_spec(&inp.0);
        ok_spec.absence = Some(abs);
        let out = derive(
            ok_spec,
            &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
            &sample_transform(TransformKind::Preserve, None),
            &default_verb(real_world("syn-north")),
            &[],
            &ctx,
        )
        .unwrap();
        assert_eq!(out.assessment.state(), KnowledgeState::NotObservable);
        assert!(!out.assessment.state().permits_number());
    }
}

#[test]
fn nl11_a2_historical_after_expiry() {
    let expiry = ForestTime::from_micros(1_700_000_000_000_000);
    let before = at_time(1_699_999_999_999_999);
    let after = at_time(1_700_000_000_000_000);
    let mut facts = neutral_facts();
    facts.expires = Some(expiry);

    let a2_before = make_leaf_full(
        101,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Interval(make_enclosure(0, 1, u(11))),
        Some(AbsenceClass::A2),
        &[],
        &facts,
        before.clone(),
    );
    assert_eq!(a2_before.1.state(), KnowledgeState::Estimated);

    // At expiry, re-assessing the identical immutable claim yields Stale while ClaimId is unchanged.
    let a2_after_assess = assess(
        &a2_before.0,
        after.clone(),
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    assert_eq!(a2_after_assess.state(), KnowledgeState::Stale);
    assert_eq!(a2_after_assess.claim(), a2_before.0.id);

    // Derived claim at `after` preserves Stale state and retains historical A2 input in provenance.
    let mut spec = base_spec(&a2_before.0);
    spec.absence = Some(AbsenceClass::A2);
    let out = derive(
        spec,
        &[DeriveInput::new(&a2_before.0, &a2_after_assess, EdgeKind::Value)],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &AssessmentContext {
            at: after,
            facts: &facts,
            own_calibration: &[],
        },
    )
    .unwrap();
    assert_eq!(out.assessment.state(), KnowledgeState::Stale);
    assert_eq!(out.claim.absence, Some(AbsenceClass::A2));
}

#[test]
fn nl12_hindcast_only() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let inp = leaf_verified(102, at.clone());
    let spec = base_spec(&inp.0);
    let scope = claim_scope_parts(spec.forecast, &spec.family, &spec.measurand, spec.subject);
    let rec = CalibRecordId(Digest32([0xE1; 32]));
    let split = VintageSplitId(Digest32([0xE2; 32]));
    let hind = CalibrationEvidence::for_test(
        rec,
        CalibEvidenceKind::Hindcast,
        scope,
        Digest32([1; 32]),
        None,
        Some(split),
        None,
    );
    let spoofed_cert = CalibrationEvidence::for_test(
        rec,
        CalibEvidenceKind::WithinToleranceCert,
        scope,
        Digest32([1; 32]),
        None,
        None,
        Some(Digest32([0xE3; 32])),
    );
    let out = derive(
        spec,
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::DesignEstimator, None),
        &default_verb(real_world("syn-north")),
        &[],
        &AssessmentContext {
            at,
            facts: &facts,
            own_calibration: &[hind, spoofed_cert],
        },
    )
    .unwrap();
    assert_eq!(
        out.assessment.calibration(),
        &[CalibrationFlag::HindcastOnly { split }]
    );
}

#[test]
fn nl12_within_tolerance_needs_prospective() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let inp = leaf_verified(103, at.clone());
    let spec = base_spec(&inp.0);
    let scope = claim_scope_parts(spec.forecast, &spec.family, &spec.measurand, spec.subject);
    let rec = CalibRecordId(Digest32([0xE4; 32]));
    let prosp = CalibrationEvidence::for_test(
        rec,
        CalibEvidenceKind::WithinToleranceCert,
        scope,
        Digest32([1; 32]),
        None,
        None,
        Some(Digest32([0xE5; 32])),
    );
    let out = derive(
        spec,
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::DesignEstimator, None),
        &default_verb(real_world("syn-north")),
        &[],
        &AssessmentContext {
            at,
            facts: &facts,
            own_calibration: &[prosp],
        },
    )
    .unwrap();
    assert_eq!(
        out.assessment.calibration(),
        &[CalibrationFlag::WithinTolerance(rec)]
    );
}

#[test]
fn nl13_card_meet() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let inp = leaf_estimated(104, EvidenceClass::Derived, at);
    let card = sample_card(EvidenceClass::Assumed);
    let out = derive(
        base_spec(&inp.0),
        &[DeriveInput::new(&inp.0, &inp.1, EdgeKind::Value)],
        &sample_transform(TransformKind::ConversionCard(card.clone()), None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(
        out.claim.evidence(),
        &crate::claim::evidence::meet(inp.0.evidence(), card.evidence())
    );
    assert_eq!(out.claim.provenance.transform(), card.card_ref().0);
    assert!(out.claim.provenance.docs().contains(card.source()));
}

// -----------------------------------------------------------------------------
// INV-CLAIM-5 Ensemble space & index r alignment (FFOREST-REF-244)
// -----------------------------------------------------------------------------

#[test]
fn inv_claim_5_shared_space() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let space = RealizationSpaceId(Digest32([0x51; 32]));
    let a = make_leaf_full(
        105,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Ensemble {
            space,
            artifact: Digest32([0x01; 32]),
        },
        None,
        &[],
        &facts,
        at.clone(),
    );
    let b = make_leaf_full(
        106,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Ensemble {
            space,
            artifact: Digest32([0x02; 32]),
        },
        None,
        &[],
        &facts,
        at,
    );
    let indices = [0_u64, 1, 2, 3];
    let out = derive(
        base_spec(&a.0),
        &[
            DeriveInput::new(&a.0, &a.1, EdgeKind::Value).with_indices(&indices),
            DeriveInput::new(&b.0, &b.1, EdgeKind::Value).with_indices(&indices),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert!(matches!(
        out.claim.repr,
        Representation::Ensemble { space: s, .. } if s == space
    ));
}

#[test]
fn inv_claim_5_cross_space_244() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let space_a = RealizationSpaceId(Digest32([0x5A; 32]));
    let space_b = RealizationSpaceId(Digest32([0x5B; 32]));
    let a = make_leaf_full(
        107,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Ensemble {
            space: space_a,
            artifact: Digest32([0x01; 32]),
        },
        None,
        &[],
        &facts,
        at.clone(),
    );
    let b = make_leaf_full(
        108,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Ensemble {
            space: space_b,
            artifact: Digest32([0x02; 32]),
        },
        None,
        &[],
        &facts,
        at,
    );
    let err = derive(
        base_spec(&a.0),
        &[
            DeriveInput::new(&a.0, &a.1, EdgeKind::Value),
            DeriveInput::new(&b.0, &b.1, EdgeKind::Value),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_244);
    assert_eq!(err.exit().0, 3);
    assert!(err.fix_hint().contains(&space_a.0.to_hex()));
    assert!(err.fix_hint().contains(&space_b.0.to_hex()));
    assert!(err.fix_hint().contains("r=0"));
}

#[test]
fn inv_claim_5_misaligned_r_244() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let space = RealizationSpaceId(Digest32([0x5C; 32]));
    let a = make_leaf_full(
        109,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Ensemble {
            space,
            artifact: Digest32([0x01; 32]),
        },
        None,
        &[],
        &facts,
        at.clone(),
    );
    let b = make_leaf_full(
        110,
        real_world("syn-north"),
        MeasurandFamily::World,
        EvidenceClass::Derived,
        false,
        ValidityBox::new(vec![]).unwrap(),
        Label::public(),
        Representation::Ensemble {
            space,
            artifact: Digest32([0x02; 32]),
        },
        None,
        &[],
        &facts,
        at,
    );
    let idx_a = [0_u64, 1, 2, 3, 4];
    let idx_b = [0_u64, 1, 2, 5, 4]; // first misaligned at r=3
    let err = derive(
        base_spec(&a.0),
        &[
            DeriveInput::new(&a.0, &a.1, EdgeKind::Value).with_indices(&idx_a),
            DeriveInput::new(&b.0, &b.1, EdgeKind::Value).with_indices(&idx_b),
        ],
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_244);
    assert_eq!(err.exit().0, 3);
    assert!(err.fix_hint().contains(&space.0.to_hex()));
    assert!(err.fix_hint().contains("r=3"));
}

// -----------------------------------------------------------------------------
// Provenance spill threshold: 64 inline vs 65 CAS-spilled sorted
// -----------------------------------------------------------------------------

#[test]
fn provenance_spill_at_65() {
    let at = at_time(1_700_000_000_000_000);
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: at.clone(),
        facts: &facts,
        own_calibration: &[],
    };
    let leaves: Vec<(Claim, ClaimAssessment)> =
        (0..65u8).map(|i| leaf_verified(i + 1, at.clone())).collect();

    // 64 inputs -> inline, cas_edges is None, provenance_spill is None.
    let in64: Vec<DeriveInput<'_>> = leaves[..64]
        .iter()
        .map(|(c, a)| DeriveInput::new(c, a, EdgeKind::Value))
        .collect();
    let out64 = derive(
        base_spec(&leaves[0].0),
        &in64,
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert_eq!(out64.claim.provenance.inline_edges().len(), 64);
    assert!(out64.claim.provenance.cas_edges().is_none());
    assert!(out64.provenance_spill.is_none());

    // 65 inputs -> spilled to CAS, inline empty, cas_edges Some, spill payload resolves sorted.
    let in65: Vec<DeriveInput<'_>> = leaves
        .iter()
        .map(|(c, a)| DeriveInput::new(c, a, EdgeKind::Value))
        .collect();
    let out65 = derive(
        base_spec(&leaves[0].0),
        &in65,
        &sample_transform(TransformKind::Preserve, None),
        &default_verb(real_world("syn-north")),
        &[],
        &ctx,
    )
    .unwrap();
    assert!(out65.claim.provenance.inline_edges().is_empty());
    assert!(out65.claim.provenance.cas_edges().is_some());
    let spill = out65.provenance_spill.as_deref().expect("spill bytes");
    assert_eq!(spill.len(), 65 * 33);
    let resolved = out65.claim.provenance.resolve(Some(spill)).unwrap();
    assert_eq!(resolved.edges().len(), 65);
    for w in resolved.edges().windows(2) {
        assert!(w[0].encode() < w[1].encode());
    }
}
