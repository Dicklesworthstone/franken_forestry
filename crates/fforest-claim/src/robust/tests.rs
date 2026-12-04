use std::collections::BTreeMap;

use fforest_core::authz::{Label, LabelTier};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, BaselineId, CELL_CLAIM, ClaimId, ClaimRef, Digest32, LandbaseId, MethodEditionId,
    PolicyDigest, Principal, ProjectionPolicyId, StandId, SubjectRef, TenantId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{ExitCode, REF_218};
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    BasisSet, BasisTag, EvidenceClass, ExactQty, FlipBound, FlipMargin, Interval, MeasUnit,
    MeasurandId, QtySpec, QuantityKind, Ratio, ValidityBox,
};

use super::*;
use crate::claim::assess::{AssessAt, AssessEvidence, ClaimAssessment, StateFacts, assess};
use crate::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use crate::claim::provenance::ProvenanceNode;
use crate::claim::representation::Representation;
use crate::claim::state::KnowledgeState;
use crate::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use crate::claim::{Claim, ClaimDraft, EdgeKind, EpistemicStatus, TransformCap};
use crate::derive::VerbScope;
use crate::measurand::MeasurandFamily;

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn r(n: i64, den: i64) -> Ratio {
    Ratio::new(n, den).unwrap()
}

fn qty(m: i128) -> ExactQty {
    ExactQty::new(m, 0, MeasUnit(21))
}

fn t0() -> ForestTime {
    ForestTime::from_micros(1_700_000_000_000_000)
}

fn t1() -> ForestTime {
    ForestTime::from_micros(1_700_086_400_000_000)
}

fn horizon() -> TimeInterval {
    TimeInterval::new(t0(), t1()).unwrap()
}

fn default_support() -> Support {
    Support {
        space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
        time: TemporalSupport::Instant(t0()),
        landbase: Some(LandbaseId(d(0x21))),
        cluster: None,
    }
}

fn default_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("tenant-a").unwrap(),
    }
}

fn default_meta() -> IntervalMetadata {
    IntervalMetadata {
        target: d(0xc1),
        population: d(0xc2),
        horizon: horizon(),
        conditioning: d(0xc3),
        method: d(0xc4),
        scope: IntervalScope::Marginal,
    }
}

fn default_at() -> AssessAt {
    AssessAt {
        as_of: t0(),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(d(0x90)),
    }
}

fn clean_facts() -> StateFacts {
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

fn make_claim_with_repr(
    seed: u8,
    repr: Representation,
    conf: Label,
    evidence: EvidenceClass,
) -> (Claim, ClaimAssessment) {
    let tb = TimeBounds::new(
        t0(),
        ForestTime::from_micros(1_700_000_100_000_000),
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let prov = ProvenanceNode::from_edges(vec![], d(seed), vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world: default_world(),
        subject: SubjectRef(d(seed)),
        measurand: MeasurandId {
            kind: QuantityKind::Dimensionless,
            bases: BasisSet::new(),
            method: MethodEditionId::new("robust-test-v1").unwrap(),
        },
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: MeasUnit(21),
            bases: BasisSet::new(),
            scale: Some(0),
        },
        support: default_support(),
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance: prov,
        provenance_spill: None,
        confidentiality: conf,
        origin: Principal::Baseline {
            id: BaselineId::new("robust-test").unwrap(),
        },
        forecast: None,
        time: TemporalStamp {
            valid: Interval::new(t0(), t1()).unwrap(),
            collected: None,
            available: tb,
            recorded: RecordRef {
                cell: CELL_CLAIM,
                seq: u64::from(seed),
                at: tb,
            },
            vintage: None,
        },
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    let claim = Claim::new(draft, &[], TransformCap::derived(d(seed), evidence, true)).unwrap();
    let assessment = assess(
        &claim,
        default_at(),
        &[],
        &AssessEvidence {
            facts: &clean_facts(),
            calibration: &[],
            acts: &[],
        },
    )
    .unwrap();
    (claim, assessment)
}

fn enclosure_claim(seed: u8, lo: i128, hi: i128, conf: Label) -> (Claim, ClaimAssessment) {
    let ci = ClaimInterval::new(
        IntervalEnds::Closed {
            lo: qty(lo),
            hi: qty(hi),
        },
        IntervalKind::Enclosure,
        None,
        default_meta(),
        MeasUnit(21),
    )
    .unwrap();
    make_claim_with_repr(
        seed,
        Representation::Interval(ci),
        conf,
        EvidenceClass::ModelledUncalibrated,
    )
}

fn projected_claim(seed: u8, v: i128) -> (Claim, ClaimAssessment) {
    make_claim_with_repr(
        seed,
        Representation::Projected {
            value: qty(v),
            policy: ProjectionPolicyId(d(seed)),
        },
        Label::public(),
        EvidenceClass::Derived,
    )
}

fn term_for_claim(c: &Claim, coef: Ratio, expr_id: u8) -> AffineTerm {
    AffineTerm::from_claim(c, d(0x50), d(expr_id), coef)
}

fn simple_req(a: (&Claim, &ClaimAssessment), b: (&Claim, &ClaimAssessment)) -> ContrastRequest {
    ContrastRequest {
        decision: d(0xa0),
        a: ClaimRef {
            id: a.0.id,
            assessment: Some(a.1.digest()),
        },
        b: ClaimRef {
            id: b.0.id,
            assessment: Some(b.1.digest()),
        },
        threshold: Ratio::ZERO,
        interval_metadata: default_meta(),
    }
}

// ---------------------------------------------------------------------------
// Cancellation tests
// ---------------------------------------------------------------------------

#[test]
fn same_latent_cancels_exact_2() {
    let (u_claim, u_assess) = enclosure_claim(0x11, -50, 50, Label::public());
    let (a_claim, a_assess) = projected_claim(0x21, 12);
    let (b_claim, b_assess) = projected_claim(0x22, 10);

    let u_term = term_for_claim(&u_claim, Ratio::ONE, 0x01);
    let a_total = AffineTotal::new(qty(12), vec![u_term.clone()]);
    let b_total = AffineTotal::new(qty(10), vec![u_term]);

    let norm = normalize_contrast(&a_total, &b_total).unwrap();
    assert_eq!(norm.expression.constant, qty(2));
    assert!(norm.expression.terms.is_empty());
    assert!(norm.retained_roots.is_empty());
    assert_eq!(norm.cancelled_roots, vec![u_claim.id]);

    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let domain = JointBoxDomain::default();
    let outcome = bound_contrast(&req, &norm.expression, &domain, true, true).unwrap();
    let RobustnessOutcome::Certified {
        preferred,
        exact_cancellation,
        certificate,
        expression,
        joint_domain,
        checked_proof,
    } = &outcome
    else {
        panic!("expected Certified exact cancellation");
    };
    assert_eq!(*preferred, Preferred::A);
    assert!(*exact_cancellation);
    assert_eq!(checked_proof.lower, r(2, 1));
    assert_eq!(checked_proof.upper, r(2, 1));
    assert_eq!(
        certificate.contrast().ends(),
        IntervalEnds::Closed {
            lo: qty(2),
            hi: qty(2),
        }
    );

    // Derive contrast claim: cancelled `u` MUST remain an Audit input.
    let derived = derive_contrast_claim(
        &norm,
        &outcome,
        &ContrastProvenanceInputs {
            a_claim: &a_claim,
            a_assessment: &a_assess,
            b_claim: &b_claim,
            b_assessment: &b_assess,
            dep_roots: &[(&u_claim, &u_assess)],
            selection_inputs: &[],
            verb: VerbScope {
                world: default_world(),
                tenant: Some(TenantId::new("tenant-a").unwrap()),
                scope: d(0x01),
            },
            at: default_at(),
            base_facts: clean_facts(),
            transform_id: d(0xf0),
        },
    )
    .unwrap();
    let resolved = derived.claim.provenance.resolve(None).unwrap();
    assert!(
        resolved
            .edges()
            .iter()
            .any(|e| e.input == u_claim.id && e.kind == EdgeKind::Audit),
        "cancelled root u must remain an Audit input"
    );

    // Independent verifier accepts the exact cancellation certificate.
    let verified = verify_robustness(
        certificate,
        &a_claim,
        &a_total,
        &b_claim,
        &b_total,
        expression,
        joint_domain,
        checked_proof,
        Ratio::ZERO,
    )
    .unwrap();
    assert_eq!(verified.preferred, Preferred::A);
    assert!(verified.exact_cancellation);
    assert_eq!(verified.lower, r(2, 1));
    assert_eq!(verified.upper, r(2, 1));
}

#[test]
fn coincident_distinct_values_do_not_cancel() {
    // Two independent claims with identical numeric enclosure [0, 5] NEVER cancel.
    let (u_claim, _) = enclosure_claim(0x11, 0, 5, Label::public());
    let (v_claim, _) = enclosure_claim(0x12, 0, 5, Label::public());
    assert_ne!(u_claim.id, v_claim.id);

    let a_total = AffineTotal::new(qty(12), vec![term_for_claim(&u_claim, Ratio::ONE, 0x01)]);
    let b_total = AffineTotal::new(qty(10), vec![term_for_claim(&v_claim, Ratio::ONE, 0x01)]);
    let norm = normalize_contrast(&a_total, &b_total).unwrap();
    assert_eq!(norm.expression.terms.len(), 2);
    assert!(norm.cancelled_roots.is_empty());

    let (a_claim, a_assess) = projected_claim(0x21, 12);
    let (b_claim, b_assess) = projected_claim(0x22, 10);
    let mut claims_by_id = BTreeMap::new();
    claims_by_id.insert(u_claim.id, &u_claim);
    claims_by_id.insert(v_claim.id, &v_claim);
    let domain = JointBoxDomain::from_claims(&norm, &claims_by_id).unwrap();

    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let outcome = bound_contrast(&req, &norm.expression, &domain, true, true).unwrap();
    match outcome {
        RobustnessOutcome::Indeterminate {
            enclosure: Some((lo, hi)),
            bounding_cases,
            ..
        } => {
            // (12 + u) - (10 + v) = 2 + u - v over [0,5]^2 spans [-3, 7].
            assert_eq!(lo, r(-3, 1));
            assert_eq!(hi, r(7, 1));
            assert!(!bounding_cases.is_empty());
        }
        other => panic!("expected Indeterminate [-3, 7], got {other:?}"),
    }
}

#[test]
fn zero_coefficient_requires_identity_checks() {
    let (u_claim, _) = enclosure_claim(0x11, 0, 10, Label::public());
    let base_term = term_for_claim(&u_claim, Ratio::ONE, 0x01);

    // 1. Units differ
    let mut diff_unit = base_term.clone();
    diff_unit.unit = MeasUnit(11);
    let norm_unit = normalize_contrast(
        &AffineTotal::new(qty(12), vec![base_term.clone()]),
        &AffineTotal::new(qty(10), vec![diff_unit]),
    )
    .unwrap();
    assert_eq!(norm_unit.expression.terms.len(), 2);
    assert!(norm_unit.cancelled_roots.is_empty());

    // 2. World differs (NL-10)
    let mut diff_world = base_term.clone();
    diff_world.world = WorldKind::Real {
        tenant: TenantId::new("tenant-b").unwrap(),
    };
    let norm_world = normalize_contrast(
        &AffineTotal::new(qty(12), vec![base_term.clone()]),
        &AffineTotal::new(qty(10), vec![diff_world]),
    )
    .unwrap();
    assert_eq!(norm_world.expression.terms.len(), 2);
    assert!(norm_world.cancelled_roots.is_empty());

    // 3. Support differs
    let mut diff_support = base_term.clone();
    diff_support.support = Support {
        space: SpatialSupport::Stand(StandId::new("ST-2").unwrap()),
        time: TemporalSupport::Instant(t0()),
        landbase: Some(LandbaseId(d(0x21))),
        cluster: None,
    };
    let norm_support = normalize_contrast(
        &AffineTotal::new(qty(12), vec![base_term.clone()]),
        &AffineTotal::new(qty(10), vec![diff_support]),
    )
    .unwrap();
    assert_eq!(norm_support.expression.terms.len(), 2);
    assert!(norm_support.cancelled_roots.is_empty());

    // 4. Timing differs
    let mut diff_timing = base_term.clone();
    diff_timing.timing = TimeInterval::new(
        t0(),
        ForestTime::from_micros(1_700_172_800_000_000),
    )
    .unwrap();
    let norm_timing = normalize_contrast(
        &AffineTotal::new(qty(12), vec![base_term.clone()]),
        &AffineTotal::new(qty(10), vec![diff_timing]),
    )
    .unwrap();
    assert_eq!(norm_timing.expression.terms.len(), 2);
    assert!(norm_timing.cancelled_roots.is_empty());

    // 5. Expression identity differs
    let mut diff_expr = base_term.clone();
    diff_expr.expression_id = d(0x02);
    let norm_expr = normalize_contrast(
        &AffineTotal::new(qty(12), vec![base_term.clone()]),
        &AffineTotal::new(qty(10), vec![diff_expr]),
    )
    .unwrap();
    assert_eq!(norm_expr.expression.terms.len(), 2);
    assert!(norm_expr.cancelled_roots.is_empty());

    // Bonus: Basis differs
    let mut diff_basis = base_term.clone();
    diff_basis.bases = [BasisTag::Green].into();
    let norm_basis = normalize_contrast(
        &AffineTotal::new(qty(12), vec![base_term]),
        &AffineTotal::new(qty(10), vec![diff_basis]),
    )
    .unwrap();
    assert_eq!(norm_basis.expression.terms.len(), 2);
}

// ---------------------------------------------------------------------------
// Joint bounds tests
// ---------------------------------------------------------------------------

#[test]
fn independent_uv_can_reverse() {
    let (u_claim, _) = enclosure_claim(0x11, 0, 4, Label::public());
    let (v_claim, _) = enclosure_claim(0x12, 0, 4, Label::public());
    let (a_claim, a_assess) = projected_claim(0x21, 12);
    let (b_claim, b_assess) = projected_claim(0x22, 10);

    let a_total = AffineTotal::new(qty(12), vec![term_for_claim(&u_claim, Ratio::ONE, 1)]);
    let b_total = AffineTotal::new(qty(10), vec![term_for_claim(&v_claim, Ratio::ONE, 1)]);
    let norm = normalize_contrast(&a_total, &b_total).unwrap();
    let mut by_id = BTreeMap::new();
    by_id.insert(u_claim.id, &u_claim);
    by_id.insert(v_claim.id, &v_claim);
    let domain = JointBoxDomain::from_claims(&norm, &by_id).unwrap();

    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let out = bound_contrast(&req, &norm.expression, &domain, true, true).unwrap();
    match out {
        RobustnessOutcome::Indeterminate {
            enclosure: Some((lo, hi)),
            bounding_cases,
            ..
        } => {
            assert!(lo < Ratio::ZERO && hi > Ratio::ZERO, "0 must lie inside [{lo}, {hi}]");
            assert_eq!(lo, r(-2, 1));
            assert_eq!(hi, r(6, 1));
            assert_eq!(bounding_cases.len(), 1);
        }
        other => panic!("expected Indeterminate, got {other:?}"),
    }
}

#[test]
fn joint_adverse_defeats_one_at_a_time() {
    // ADR-CLAIM-10 KAT: `3 - 2u - 2v` on [0, 1]^2.
    // One-variable perturbations from (0,0):
    //   at (1,0) -> 3 - 2(1) - 2(0) = +1 > 0
    //   at (0,1) -> 3 - 2(0) - 2(1) = +1 > 0
    // Joint corner (1,1) -> 3 - 2(1) - 2(1) = -1 < 0 -> MUST NOT certify!
    let (u_claim, _) = enclosure_claim(0x11, 0, 1, Label::public());
    let (v_claim, _) = enclosure_claim(0x12, 0, 1, Label::public());
    let (a_claim, a_assess) = projected_claim(0x21, 3);
    let (b_claim, b_assess) = projected_claim(0x22, 0);

    let a_total = AffineTotal::new(qty(3), vec![]);
    let b_total = AffineTotal::new(
        qty(0),
        vec![
            term_for_claim(&u_claim, r(2, 1), 1),
            term_for_claim(&v_claim, r(2, 1), 1),
        ],
    );
    let norm = normalize_contrast(&a_total, &b_total).unwrap();

    // Verify 1D one-at-a-time checks both look positive:
    let mut pt10 = BTreeMap::new();
    pt10.insert(u_claim.id.0, qty(1));
    pt10.insert(v_claim.id.0, qty(0));
    assert_eq!(norm.expression.eval_point_exact(&pt10).unwrap(), r(1, 1));

    let mut pt01 = BTreeMap::new();
    pt01.insert(u_claim.id.0, qty(0));
    pt01.insert(v_claim.id.0, qty(1));
    assert_eq!(norm.expression.eval_point_exact(&pt01).unwrap(), r(1, 1));

    // Joint box proof finds corner (1,1) = -1 and refuses to certify.
    let mut by_id = BTreeMap::new();
    by_id.insert(u_claim.id, &u_claim);
    by_id.insert(v_claim.id, &v_claim);
    let domain = JointBoxDomain::from_claims(&norm, &by_id).unwrap();

    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let out = bound_contrast(&req, &norm.expression, &domain, true, true).unwrap();
    match out {
        RobustnessOutcome::Indeterminate {
            enclosure: Some((lo, hi)),
            bounding_cases,
            checked_proof: Some(proof),
            ..
        } => {
            assert_eq!(lo, r(-1, 1));
            assert_eq!(hi, r(3, 1));
            assert_eq!(proof.argmin[&u_claim.id.0], EndpointChoice::Hi);
            assert_eq!(proof.argmin[&v_claim.id.0], EndpointChoice::Hi);
            assert_eq!(proof.argmax[&u_claim.id.0], EndpointChoice::Lo);
            assert_eq!(proof.argmax[&v_claim.id.0], EndpointChoice::Lo);
            assert!(!bounding_cases.is_empty());
        }
        other => panic!("expected Indeterminate with corner (1,1) -> -1, got {other:?}"),
    }
}

#[test]
fn finite_domain_enumeration() {
    let (u_claim, _) = enclosure_claim(0x11, 0, 10, Label::public());
    let (a_claim, a_assess) = projected_claim(0x21, 5);
    let (b_claim, b_assess) = projected_claim(0x22, 0);

    // Contrast = 5 - u; enumerated 3-member joint domain u in {1, 2, 3} -> {4, 3, 2} > 0.
    let norm = normalize_contrast(
        &AffineTotal::new(qty(5), vec![]),
        &AffineTotal::new(qty(0), vec![term_for_claim(&u_claim, Ratio::ONE, 1)]),
    )
    .unwrap();
    let members: Vec<FiniteMember> = [1_i128, 2, 3]
        .into_iter()
        .map(|u| {
            let mut values = BTreeMap::new();
            values.insert(u_claim.id.0, qty(u));
            FiniteMember {
                values,
                a_feasible: true,
                b_feasible: true,
            }
        })
        .collect();
    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let out = bound_contrast_finite(&req, &norm.expression, &members).unwrap();
    match out {
        RobustnessOutcome::Certified {
            preferred,
            checked_proof,
            certificate,
            ..
        } => {
            assert_eq!(preferred, Preferred::A);
            assert_eq!(checked_proof.lower, r(2, 1));
            assert_eq!(checked_proof.upper, r(4, 1));
            assert_eq!(
                certificate.contrast().ends(),
                IntervalEnds::Closed {
                    lo: qty(2),
                    hi: qty(4),
                }
            );
        }
        other => panic!("expected Certified on finite domain, got {other:?}"),
    }
}

#[test]
fn box_cover_outward() {
    let (u_claim, _) = enclosure_claim(0x11, 0, 2, Label::public());
    let (a_claim, a_assess) = projected_claim(0x21, 10);
    let (b_claim, b_assess) = projected_claim(0x22, 0);

    // Contrast = 10 - 1/3 * u over two sub-boxes [0, 1] and [1, 2].
    // Exact values lie in [28/3, 10]; outward rounding gives lo <= 28/3, hi >= 10.
    let norm = normalize_contrast(
        &AffineTotal::new(qty(10), vec![]),
        &AffineTotal::new(qty(0), vec![term_for_claim(&u_claim, r(1, 3), 1)]),
    )
    .unwrap();
    let make_box = |lo: i128, hi: i128| {
        let mut bounds = BTreeMap::new();
        bounds.insert(u_claim.id.0, ExactBoxInterval::new(qty(lo), qty(hi)).unwrap());
        CoverBox {
            domain: JointBoxDomain::new(bounds).unwrap(),
            a_feasible: true,
            b_feasible: true,
        }
    };
    let cover = vec![make_box(0, 1), make_box(1, 2)];
    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let out = bound_contrast_over_boxes(&req, &norm.expression, &cover).unwrap();
    let RobustnessOutcome::Certified {
        preferred,
        certificate,
        checked_proof,
        ..
    } = out
    else {
        panic!("expected Certified on box cover");
    };
    assert_eq!(preferred, Preferred::A);
    assert_eq!(checked_proof.lower, r(28, 3));
    assert_eq!(checked_proof.upper, r(10, 1));
    let IntervalEnds::Closed { lo, hi } = certificate.contrast().ends() else {
        panic!("expected Closed contrast");
    };
    // Verify outward containment: lo <= 28/3 = 9.333333333333... and hi >= 10.
    assert_eq!(lo, ExactQty::new(9_333_333_333_333, 12, MeasUnit(21)));
    assert_eq!(hi, qty(10));
    // Every exact point value in {0, 1, 2} lies inside [lo, hi].
    let mut work = WorkBudget::default();
    let lo_w = exact_qty_to_wide(lo, &mut work).unwrap();
    let hi_w = exact_qty_to_wide(hi, &mut work).unwrap();
    for u in [0_i128, 1, 2] {
        let mut pt = BTreeMap::new();
        pt.insert(u_claim.id.0, qty(u));
        let val = WideFrac::from_ratio(norm.expression.eval_point_exact(&pt).unwrap());
        assert_ne!(lo_w.cmp(&val, &mut work).unwrap(), Ordering::Greater);
        assert_ne!(hi_w.cmp(&val, &mut work).unwrap(), Ordering::Less);
    }
}

#[test]
fn infeasible_alternative_not_certified() {
    let (u_claim, _) = enclosure_claim(0x11, 0, 1, Label::public());
    let (a_claim, a_assess) = projected_claim(0x21, 100);
    let (b_claim, b_assess) = projected_claim(0x22, 0);
    let norm = normalize_contrast(
        &AffineTotal::new(qty(100), vec![]),
        &AffineTotal::new(qty(0), vec![term_for_claim(&u_claim, Ratio::ONE, 1)]),
    )
    .unwrap();
    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));

    // Finite domain: member 1 has a_feasible = false -> MUST NOT certify even though 100 - u > 0.
    let mut m0 = BTreeMap::new();
    m0.insert(u_claim.id.0, qty(0));
    let mut m1 = BTreeMap::new();
    m1.insert(u_claim.id.0, qty(1));
    let members = vec![
        FiniteMember {
            values: m0,
            a_feasible: true,
            b_feasible: true,
        },
        FiniteMember {
            values: m1,
            a_feasible: false,
            b_feasible: true,
        },
    ];
    let out_fin = bound_contrast_finite(&req, &norm.expression, &members).unwrap();
    assert!(matches!(
        out_fin,
        RobustnessOutcome::Indeterminate {
            ref bounding_cases,
            ..
        } if bounding_cases.iter().any(|c| matches!(
            c,
            BoundingCase::FiniteMemberWitness {
                member_index: 1,
                a_feasible: false,
                ..
            }
        ))
    ));

    // Box domain: b_feasible = false -> MUST NOT certify.
    let mut bounds = BTreeMap::new();
    bounds.insert(u_claim.id.0, ExactBoxInterval::new(qty(0), qty(1)).unwrap());
    let domain = JointBoxDomain::new(bounds).unwrap();
    let out_box = bound_contrast(&req, &norm.expression, &domain, true, false).unwrap();
    assert!(matches!(
        out_box,
        RobustnessOutcome::Indeterminate {
            ref bounding_cases,
            ..
        } if matches!(
            bounding_cases.as_slice(),
            [BoundingCase::InfeasibleBox { b_feasible: false, .. }]
        )
    ));
}

// ---------------------------------------------------------------------------
// Provenance tests
// ---------------------------------------------------------------------------

#[test]
fn totals_untouched() {
    let (u_claim, u_assess) = enclosure_claim(0x11, -10, 10, Label::public());
    let (a_claim, a_assess) = projected_claim(0x21, 12);
    let (b_claim, b_assess) = projected_claim(0x22, 10);
    let a_bytes_before = crate::claim::codec::encode_v2(&a_claim).unwrap();
    let b_bytes_before = crate::claim::codec::encode_v2(&b_claim).unwrap();
    let a_assess_before = a_assess.p8_bytes();
    let b_assess_before = b_assess.p8_bytes();

    let u_term = term_for_claim(&u_claim, Ratio::ONE, 1);
    let norm = normalize_contrast(
        &AffineTotal::new(qty(12), vec![u_term.clone()]),
        &AffineTotal::new(qty(10), vec![u_term]),
    )
    .unwrap();
    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let out = bound_contrast(&req, &norm.expression, &JointBoxDomain::default(), true, true)
        .unwrap();
    let _derived = derive_contrast_claim(
        &norm,
        &out,
        &ContrastProvenanceInputs {
            a_claim: &a_claim,
            a_assessment: &a_assess,
            b_claim: &b_claim,
            b_assessment: &b_assess,
            dep_roots: &[(&u_claim, &u_assess)],
            selection_inputs: &[],
            verb: VerbScope {
                world: default_world(),
                tenant: Some(TenantId::new("tenant-a").unwrap()),
                scope: d(0x01),
            },
            at: default_at(),
            base_facts: clean_facts(),
            transform_id: d(0xf0),
        },
    )
    .unwrap();

    assert_eq!(crate::claim::codec::encode_v2(&a_claim).unwrap(), a_bytes_before);
    assert_eq!(crate::claim::codec::encode_v2(&b_claim).unwrap(), b_bytes_before);
    assert_eq!(a_assess.p8_bytes(), a_assess_before);
    assert_eq!(b_assess.p8_bytes(), b_assess_before);
}

#[test]
fn selection_edges_retained() {
    let (u_claim, u_assess) = enclosure_claim(0x11, -10, 10, Label::public());
    let (sel_a, sel_a_assess) = projected_claim(0x31, 1);
    let (sel_b, sel_b_assess) = projected_claim(0x32, 2);
    let (a_claim, a_assess) = projected_claim(0x21, 12);
    let (b_claim, b_assess) = projected_claim(0x22, 10);

    let u_term = term_for_claim(&u_claim, Ratio::ONE, 1);
    let norm = normalize_contrast(
        &AffineTotal::new(qty(12), vec![u_term.clone()]),
        &AffineTotal::new(qty(10), vec![u_term]),
    )
    .unwrap();
    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let out = bound_contrast(&req, &norm.expression, &JointBoxDomain::default(), true, true)
        .unwrap();
    let derived = derive_contrast_claim(
        &norm,
        &out,
        &ContrastProvenanceInputs {
            a_claim: &a_claim,
            a_assessment: &a_assess,
            b_claim: &b_claim,
            b_assessment: &b_assess,
            dep_roots: &[(&u_claim, &u_assess)],
            selection_inputs: &[(&sel_a, &sel_a_assess), (&sel_b, &sel_b_assess)],
            verb: VerbScope {
                world: default_world(),
                tenant: Some(TenantId::new("tenant-a").unwrap()),
                scope: d(0x01),
            },
            at: default_at(),
            base_facts: clean_facts(),
            transform_id: d(0xf0),
        },
    )
    .unwrap();
    let resolved = derived.claim.provenance.resolve(None).unwrap();
    assert!(resolved
        .edges()
        .iter()
        .any(|e| e.input == sel_a.id && e.kind == EdgeKind::Selection));
    assert!(resolved
        .edges()
        .iter()
        .any(|e| e.input == sel_b.id && e.kind == EdgeKind::Selection));
}

#[test]
fn confidentiality_join() {
    let mut mnpi = Label::public();
    mnpi.tier = LabelTier::Mnpi;
    let (u_claim, u_assess) = enclosure_claim(0x11, -10, 10, mnpi);
    let (a_claim, a_assess) = projected_claim(0x21, 12);
    let (b_claim, b_assess) = projected_claim(0x22, 10);

    let u_term = term_for_claim(&u_claim, Ratio::ONE, 1);
    let norm = normalize_contrast(
        &AffineTotal::new(qty(12), vec![u_term.clone()]),
        &AffineTotal::new(qty(10), vec![u_term]),
    )
    .unwrap();
    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let out = bound_contrast(&req, &norm.expression, &JointBoxDomain::default(), true, true)
        .unwrap();
    let derived = derive_contrast_claim(
        &norm,
        &out,
        &ContrastProvenanceInputs {
            a_claim: &a_claim,
            a_assessment: &a_assess,
            b_claim: &b_claim,
            b_assessment: &b_assess,
            dep_roots: &[(&u_claim, &u_assess)],
            selection_inputs: &[],
            verb: VerbScope {
                world: default_world(),
                tenant: Some(TenantId::new("tenant-a").unwrap()),
                scope: d(0x01),
            },
            at: default_at(),
            base_facts: clean_facts(),
            transform_id: d(0xf0),
        },
    )
    .unwrap();
    // NL-7: Mnpi tier on a cancelled Audit root MUST still reach the contrast claim!
    assert_eq!(derived.claim.confidentiality.tier, LabelTier::Mnpi);
}

// ---------------------------------------------------------------------------
// Record, object goldens & verifier tests
// ---------------------------------------------------------------------------

#[test]
fn no_probability_fields() {
    let expr = NormalizedExpression {
        constant: qty(2),
        terms: vec![],
    };
    let req = ContrastRequest {
        decision: d(0xa0),
        a: ClaimRef {
            id: ClaimId(d(0xa1)),
            assessment: Some(d(0xa2)),
        },
        b: ClaimRef {
            id: ClaimId(d(0xb1)),
            assessment: Some(d(0xb2)),
        },
        threshold: Ratio::ZERO,
        interval_metadata: default_meta(),
    };
    let RobustnessOutcome::Certified { certificate, .. } =
        bound_contrast(&req, &expr, &JointBoxDomain::default(), true, true).unwrap()
    else {
        panic!("expected Certified");
    };
    assert_eq!(certificate.contrast().kind(), IntervalKind::Enclosure);
    assert_eq!(certificate.contrast().level(), None);
    let json = String::from_utf8(certificate.p8_bytes().unwrap()).unwrap();
    assert!(!json.contains("probability"));
    assert!(!json.contains("calibration"));
    assert!(json.contains("\"level\":null"));
}

#[test]
fn fmt_robust_1_golden() {
    let expr = NormalizedExpression {
        constant: qty(2),
        terms: vec![],
    };
    let req = ContrastRequest {
        decision: d(0xa0),
        a: ClaimRef {
            id: ClaimId(d(0xa1)),
            assessment: Some(d(0xa2)),
        },
        b: ClaimRef {
            id: ClaimId(d(0xb1)),
            assessment: Some(d(0xb2)),
        },
        threshold: Ratio::ZERO,
        interval_metadata: default_meta(),
    };
    let RobustnessOutcome::Certified { certificate, .. } =
        bound_contrast(&req, &expr, &JointBoxDomain::default(), true, true).unwrap()
    else {
        panic!("expected Certified");
    };
    let bytes = certificate.p8_bytes().unwrap();
    // Independently computed with external `/opt/homebrew/bin/b3sum --derive-key FMT-ROBUST-1`.
    assert_eq!(
        certificate.digest().unwrap().to_hex(),
        "2dc758577f3b2be57a72175627f0ea3db6d906299c0b7dd2cbc9a6993f31a262"
    );
    assert_eq!(DecisionRobustness::from_p8_bytes(&bytes).unwrap(), certificate);
}

#[test]
fn object_goldens() {
    // Fixture 1: 12+u vs 10+u -> constant 2, empty terms, empty box, lower=upper=2/1.
    let e1 = NormalizedExpression {
        constant: qty(2),
        terms: vec![],
    };
    let d1 = JointBoxDomain::default();
    let p1 = compute_box_proof(&e1, &d1).unwrap().unwrap();
    assert_eq!(
        String::from_utf8(e1.p8_bytes().unwrap()).unwrap(),
        r#"{"constant":{"mantissa":"2","scale":0,"unit":21},"terms":[]}"#
    );
    assert_eq!(
        e1.digest().unwrap().to_hex(),
        "833f7d08354f9d2cea31e148d6e6019f58191dde48e6629449791eda2267c540"
    );
    assert_eq!(String::from_utf8(d1.p8_bytes().unwrap()).unwrap(), "{}");
    assert_eq!(
        d1.digest().unwrap().to_hex(),
        "2e14a530a61eb47dda4a2988d0ae8de9fd951634070238526e2af596d96df1c4"
    );
    assert_eq!(
        String::from_utf8(p1.p8_bytes().unwrap()).unwrap(),
        r#"{"argmax":{},"argmin":{},"lower":"2/1","upper":"2/1"}"#
    );
    assert_eq!(
        p1.digest().unwrap().to_hex(),
        "157ca083ca7f48c4dcefadbb932c975f9385d10963dc94fe724192ca37572ff0"
    );

    // Fixture 2: 3 - 2u - 2v on [0, 1]^2 (u = 0x11..11, v = 0x22..22, sorted ascending).
    let u = d(0x11);
    let v = d(0x22);
    let e2 = NormalizedExpression {
        constant: qty(3),
        terms: vec![
            ExpressionTerm {
                coef: r(-2, 1),
                dep: u,
            },
            ExpressionTerm {
                coef: r(-2, 1),
                dep: v,
            },
        ],
    };
    let mut bounds = BTreeMap::new();
    bounds.insert(u, ExactBoxInterval::new(qty(0), qty(1)).unwrap());
    bounds.insert(v, ExactBoxInterval::new(qty(0), qty(1)).unwrap());
    let d2 = JointBoxDomain::new(bounds).unwrap();
    let p2 = compute_box_proof(&e2, &d2).unwrap().unwrap();
    assert_eq!(
        e2.digest().unwrap().to_hex(),
        "fa5d87a9f0a1ee7b1000832a77561fd4a4931d81809f9576f7a5cfd0460a3621"
    );
    assert_eq!(
        d2.digest().unwrap().to_hex(),
        "f8b27ef7b4180f4aa26bd5303432611ad42b67fa60229b5f0338624950eb3cd3"
    );
    assert_eq!(
        p2.digest().unwrap().to_hex(),
        "3007cfa5be1a5f4c49f35b9afa952d83716f7a3d732bbbd7b77b9a7658d8a973"
    );
}

#[test]
fn box_affine_exact() {
    let u = d(0x11);
    let v = d(0x22);
    let expr = NormalizedExpression {
        constant: qty(3),
        terms: vec![
            ExpressionTerm {
                coef: r(-2, 1),
                dep: u,
            },
            ExpressionTerm {
                coef: r(-2, 1),
                dep: v,
            },
        ],
    };
    let mut bounds = BTreeMap::new();
    bounds.insert(u, ExactBoxInterval::new(qty(0), qty(1)).unwrap());
    bounds.insert(v, ExactBoxInterval::new(qty(0), qty(1)).unwrap());
    let dom = JointBoxDomain::new(bounds).unwrap();
    let proof = compute_box_proof(&expr, &dom).unwrap().unwrap();
    assert_eq!(proof.lower, r(-1, 1));
    assert_eq!(proof.upper, r(3, 1));
    assert_eq!(proof.argmin[&u], EndpointChoice::Hi);
    assert_eq!(proof.argmin[&v], EndpointChoice::Hi);
    assert_eq!(proof.argmax[&u], EndpointChoice::Lo);
    assert_eq!(proof.argmax[&v], EndpointChoice::Lo);
}

fn certified_fixture() -> (
    Claim,
    AffineTotal,
    Claim,
    AffineTotal,
    DecisionRobustness,
    NormalizedExpression,
    JointBoxDomain,
    CheckedProof,
) {
    // 10 - u on u in [0, 2] -> [8, 10] > 0.
    let (u_claim, _) = enclosure_claim(0x11, 0, 2, Label::public());
    let (a_claim, a_assess) = projected_claim(0x21, 10);
    let (b_claim, b_assess) = projected_claim(0x22, 0);
    let a_total = AffineTotal::new(qty(10), vec![]);
    let b_total = AffineTotal::new(qty(0), vec![term_for_claim(&u_claim, Ratio::ONE, 1)]);
    let norm = normalize_contrast(&a_total, &b_total).unwrap();
    let mut by_id = BTreeMap::new();
    by_id.insert(u_claim.id, &u_claim);
    let dom = JointBoxDomain::from_claims(&norm, &by_id).unwrap();
    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let RobustnessOutcome::Certified {
        certificate,
        expression,
        joint_domain,
        checked_proof,
        ..
    } = bound_contrast(&req, &norm.expression, &dom, true, true).unwrap()
    else {
        panic!("expected Certified");
    };
    (
        a_claim,
        a_total,
        b_claim,
        b_total,
        certificate,
        expression,
        joint_domain,
        checked_proof,
    )
}

#[test]
fn verify_recomputes() {
    let (a_claim, a_total, b_claim, b_total, cert, expr, dom, proof) = certified_fixture();
    // Clean verification succeeds.
    assert!(verify_robustness(
        &cert,
        &a_claim,
        &a_total,
        &b_claim,
        &b_total,
        &expr,
        &dom,
        &proof,
        Ratio::ZERO,
    )
    .is_ok());

    // Tampered contrast in cert bytes refuses 218 exit 8.
    let cert_json = String::from_utf8(cert.p8_bytes().unwrap()).unwrap();
    let tampered_cert = cert_json.replace("\"mantissa\":\"8\"", "\"mantissa\":\"9\"");
    let err = verify_robustness_bytes(
        tampered_cert.as_bytes(),
        &a_claim,
        &a_total,
        &b_claim,
        &b_total,
        &expr.p8_bytes().unwrap(),
        &dom.p8_bytes().unwrap(),
        &proof.p8_bytes().unwrap(),
        Ratio::ZERO,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit(), ExitCode(8));

    // Tampered expression (even if cert digest updated to match) refuses 218 because re-normalization disagrees.
    let mut bad_expr = expr.clone();
    bad_expr.constant = qty(11);
    let mut bad_cert = cert.clone();
    bad_cert.expression = bad_expr.digest().unwrap();
    let err2 = verify_robustness(
        &bad_cert,
        &a_claim,
        &a_total,
        &b_claim,
        &b_total,
        &bad_expr,
        &dom,
        &proof,
        Ratio::ZERO,
    )
    .unwrap_err();
    assert_eq!(err2.code(), REF_218);
    assert_eq!(err2.exit(), ExitCode(8));
}

#[test]
fn proof_not_recomputing_218() {
    let (a_claim, a_total, b_claim, b_total, mut cert, expr, dom, mut proof) = certified_fixture();
    // Shift lower by 1/100 (8 -> 801/100) and update cert digest so only recomputation catches it.
    proof.lower = r(801, 100);
    cert.checked_proof = proof.digest().unwrap();
    let err = verify_robustness(
        &cert,
        &a_claim,
        &a_total,
        &b_claim,
        &b_total,
        &expr,
        &dom,
        &proof,
        Ratio::ZERO,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit(), ExitCode(8));
}

#[test]
fn proof_wrong_argmin_218() {
    let (a_claim, a_total, b_claim, b_total, mut cert, expr, dom, mut proof) = certified_fixture();
    // Coef is -1, so minimizing end MUST be Hi; flip to Lo!
    let dep = expr.terms[0].dep;
    proof.argmin.insert(dep, EndpointChoice::Lo);
    cert.checked_proof = proof.digest().unwrap();
    let err = verify_robustness(
        &cert,
        &a_claim,
        &a_total,
        &b_claim,
        &b_total,
        &expr,
        &dom,
        &proof,
        Ratio::ZERO,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit(), ExitCode(8));
}

#[test]
fn object_digest_mismatch_218() {
    let (a_claim, a_total, b_claim, b_total, mut cert, expr, dom, proof) = certified_fixture();
    cert.joint_domain = d(0xfe);
    let err = verify_robustness(
        &cert,
        &a_claim,
        &a_total,
        &b_claim,
        &b_total,
        &expr,
        &dom,
        &proof,
        Ratio::ZERO,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit(), ExitCode(8));
}

#[test]
fn object_noncanonical_218() {
    let u = d(0x11).to_hex();
    let v = d(0x22).to_hex();

    // 1. Unsorted terms (v before u) -> 218 exit 8.
    let unsorted = format!(
        r#"{{"constant":{{"mantissa":"3","scale":0,"unit":21}},"terms":[{{"coef":"-2/1","dep":"{v}"}},{{"coef":"-2/1","dep":"{u}"}}]}}"#
    );
    let err_unsorted = NormalizedExpression::from_p8_bytes(unsorted.as_bytes()).unwrap_err();
    assert_eq!(err_unsorted.code(), REF_218);
    assert_eq!(err_unsorted.exit(), ExitCode(8));

    // 2. Duplicate dep -> 218 exit 8.
    let dup = format!(
        r#"{{"constant":{{"mantissa":"3","scale":0,"unit":21}},"terms":[{{"coef":"-2/1","dep":"{u}"}},{{"coef":"-1/1","dep":"{u}"}}]}}"#
    );
    let err_dup = NormalizedExpression::from_p8_bytes(dup.as_bytes()).unwrap_err();
    assert_eq!(err_dup.code(), REF_218);
    assert_eq!(err_dup.exit(), ExitCode(8));

    // 3. Non-P-8 whitespace / key order -> 218 exit 8.
    let pretty = "{\n  \"terms\": [],\n  \"constant\": {\"mantissa\": \"2\", \"scale\": 0, \"unit\": 21}\n}";
    let err_pretty = NormalizedExpression::from_p8_bytes(pretty.as_bytes()).unwrap_err();
    assert_eq!(err_pretty.code(), REF_218);
    assert_eq!(err_pretty.exit(), ExitCode(8));
}

#[test]
fn unbounded_dep_indeterminate() {
    // Dependency with one-sided Lower interval has no finite closed enclosure.
    let one_sided = ClaimInterval::new(
        IntervalEnds::Lower(qty(0)),
        IntervalKind::Enclosure,
        None,
        default_meta(),
        MeasUnit(21),
    )
    .unwrap();
    let (u_claim, _) = make_claim_with_repr(
        0x11,
        Representation::Interval(one_sided),
        Label::public(),
        EvidenceClass::ModelledUncalibrated,
    );
    assert!(claim_finite_enclosure(&u_claim).is_none());

    let (a_claim, a_assess) = projected_claim(0x21, 10);
    let (b_claim, b_assess) = projected_claim(0x22, 0);
    let norm = normalize_contrast(
        &AffineTotal::new(qty(10), vec![]),
        &AffineTotal::new(qty(0), vec![term_for_claim(&u_claim, Ratio::ONE, 1)]),
    )
    .unwrap();
    let mut by_id = BTreeMap::new();
    by_id.insert(u_claim.id, &u_claim);
    assert!(JointBoxDomain::from_claims(&norm, &by_id).is_none());

    // Passing empty domain to bound_contrast returns Ok(Indeterminate), NEVER a refusal and NEVER Certified.
    let req = simple_req((&a_claim, &a_assess), (&b_claim, &b_assess));
    let out = bound_contrast(&req, &norm.expression, &JointBoxDomain::default(), true, true)
        .unwrap();
    match &out {
        RobustnessOutcome::Indeterminate {
            enclosure: None,
            bounding_cases,
            checked_proof: None,
            ..
        } => {
            assert_eq!(
                bounding_cases,
                &vec![BoundingCase::UnboundedDependency { dep: u_claim.id.0 }]
            );
        }
        other => panic!("expected Indeterminate with UnboundedDependency, got {other:?}"),
    }

    // Derived contrast claim gets KnowledgeState::Indeterminate (via straddles=true).
    let (u_c, u_a) = (u_claim, assess(
        &make_claim_with_repr(
            0x11,
            Representation::Interval(
                ClaimInterval::new(
                    IntervalEnds::Lower(qty(0)),
                    IntervalKind::Enclosure,
                    None,
                    default_meta(),
                    MeasUnit(21),
                )
                .unwrap(),
            ),
            Label::public(),
            EvidenceClass::ModelledUncalibrated,
        )
        .0,
        default_at(),
        &[],
        &AssessEvidence {
            facts: &clean_facts(),
            calibration: &[],
            acts: &[],
        },
    )
    .unwrap());
    let derived = derive_contrast_claim(
        &norm,
        &out,
        &ContrastProvenanceInputs {
            a_claim: &a_claim,
            a_assessment: &a_assess,
            b_claim: &b_claim,
            b_assessment: &b_assess,
            dep_roots: &[(&u_c, &u_a)],
            selection_inputs: &[],
            verb: VerbScope {
                world: default_world(),
                tenant: Some(TenantId::new("tenant-a").unwrap()),
                scope: d(0x01),
            },
            at: default_at(),
            base_facts: clean_facts(),
            transform_id: d(0xf0),
        },
    )
    .unwrap();
    assert_eq!(derived.assessment.state(), KnowledgeState::Indeterminate);
}

#[test]
fn flipbound_joint_addresses_cert() {
    let (_, _, _, _, cert, _, _, _) = certified_fixture();
    let digest = cert.digest().unwrap();
    let flip = FlipMargin::new(cert.decision(), qty(8), FlipBound::Joint { proof: digest });
    match flip.bound() {
        FlipBound::Joint { proof } => assert_eq!(*proof, digest),
        other => panic!("expected FlipBound::Joint, got {other:?}"),
    }
}
