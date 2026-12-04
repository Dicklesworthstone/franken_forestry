use std::collections::{BTreeMap, BTreeSet};

use fforest_core::authz::Label;
use fforest_core::canonical::Value;
use fforest_core::data_contract::{LicenceTier, RowState};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, AoaId, BaselineId, CELL_CLAIM, CodeClassId, CodeId, Digest32,
    DocRef, FamilyDigest, HostId, HumanActId, LandbaseId, MethodEditionId, PolicyDigest, Principal,
    ProjectionPolicyId, Sha256, SourceId, StandId, SubjectRef, TenantId, TruthCommitment, Url,
    WorldId, WorldKind, load_id_rows,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_105, Refusal};
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
    VintageRef,
};
use fforest_core::units::{
    BasisSet, BasisTag, DistSpec, EvidenceClass, ExactQty, Interval, MeasUnit, MeasurandId,
    QtySpec, QuantityKind, Ratio, RuleEditionId, ValidityBox,
};

use crate::claim::assess::{AssessAt, AssessEvidence, StateFacts, VerifiedHumanAct, assess};
use crate::claim::guard::{Grade, disclosure, disclosure_assessed, render_with_grade};
use crate::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use crate::claim::provenance::{ProvenanceEdge, ProvenanceNode};
use crate::claim::representation::{CodeClass, CodeClassTable, Representation};
use crate::claim::state::{AbsenceClass, KnowledgeState};
use crate::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use crate::claim::{Claim, ClaimDraft, EdgeKind, EpistemicStatus, TransformCap};
use crate::guards::read::{
    AoaSource, AoaVerdict, ClaimUse, ConflictVerdict, JointErrorLaw, NORMAL_Z_95, Rendered,
    SourceSelection, WorldRoster, check_aoa, check_independence, check_world,
    gaussian_false_conflict_rate, joint_difference, parse_world_id, render_value, require_number,
};
use crate::measurand::MeasurandFamily;

const IDS_TOML: &str = include_str!("../../../../../registries/ids.toml");

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn t0() -> ForestTime {
    ForestTime::from_micros(1_700_000_000_000_000)
}

fn t1() -> ForestTime {
    ForestTime::from_micros(1_700_086_400_000_000)
}

fn real_world(slug: &str) -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new(slug).unwrap(),
    }
}

fn shadow_world(slug: &str) -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new(slug).unwrap(),
    }
}

fn sim_world(w: u8, tr_seed: u8) -> WorldKind {
    WorldKind::Sim {
        world: WorldId(d(w)),
        truth: TruthCommitment::new(
            FamilyDigest(d(tr_seed)),
            d(tr_seed.wrapping_add(1)),
            vec![],
            HostId::new("sealer-1").unwrap(),
        )
        .unwrap(),
    }
}

fn replay_world(at_us: i64, witness: Option<u8>) -> WorldKind {
    WorldKind::Replay {
        as_of: AnchorRef::new(AnchorPoint::new(
            ForestTime::from_micros(at_us),
            Anchor::new(vec![(CELL_CLAIM, 1, d(0x01))]).unwrap(),
            witness.map(d),
        )),
    }
}

fn iv_meta() -> IntervalMetadata {
    IntervalMetadata {
        target: d(1),
        population: d(2),
        horizon: TimeInterval::new(t0(), t1()).unwrap(),
        conditioning: d(3),
        method: d(4),
        scope: IntervalScope::Marginal,
    }
}

fn base_draft(
    world: WorldKind,
    kind: QuantityKind,
    unit: MeasUnit,
    repr: Representation,
) -> ClaimDraft {
    let mut bases = BasisSet::new();
    if kind == QuantityKind::Mass {
        bases.insert(BasisTag::OvenDry);
    }
    let meas = MeasurandId {
        kind,
        method: MethodEditionId::new("guard-test-v1").unwrap(),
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
    ClaimDraft {
        world,
        subject: SubjectRef(d(0x10)),
        measurand: meas,
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit,
            bases,
            scale: Some(0),
        },
        support: Support {
            landbase: Some(LandbaseId(d(0x20))),
            space: SpatialSupport::Stand(StandId::new("stand-a").unwrap()),
            time: TemporalSupport::Instant(t0()),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance: node,
        provenance_spill: spill,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("guard-test").unwrap(),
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
    }
}

fn make_claim_with(
    world: WorldKind,
    kind: QuantityKind,
    unit: MeasUnit,
    repr: Representation,
    ev: EvidenceClass,
    enc: bool,
) -> Claim {
    let draft = base_draft(world, kind, unit, repr);
    let tf = draft.provenance.transform();
    Claim::new(draft, &[], TransformCap::derived(tf, ev, enc)).unwrap()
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

fn value_has_number(v: &Value) -> bool {
    match v {
        Value::Int(_) | Value::BigInt(_) | Value::BigUInt(_) | Value::Float(_) => true,
        Value::Array(items) => items.iter().any(value_has_number),
        Value::Object(entries) => entries.iter().any(|(_, x)| value_has_number(x)),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// G-EXEC and 211 tests
// ---------------------------------------------------------------------------

#[test]
fn g_exec_renders_state() {
    let w = real_world("ten-a");
    let proj = Representation::Projected {
        value: ExactQty::new(1_000, 0, MeasUnit(11)),
        policy: ProjectionPolicyId(d(0x31)),
    };

    // Known -> Value(ClaimCard)
    let c_known = make_claim_with(
        w.clone(),
        QuantityKind::Mass,
        MeasUnit(11),
        proj.clone(),
        EvidenceClass::Measured,
        true,
    );
    let a_known = assess(
        &c_known,
        at_now(),
        &[],
        &AssessEvidence {
            facts: &clean_facts(),
            calibration: &[],
            acts: &[],
        },
    )
    .unwrap();
    assert_eq!(a_known.state(), KnowledgeState::Known);
    assert!(matches!(render_value(&c_known, &a_known), Rendered::Value(_)));

    // Estimated -> Value(ClaimCard)
    let c_est = make_claim_with(
        w.clone(),
        QuantityKind::Mass,
        MeasUnit(11),
        proj.clone(),
        EvidenceClass::Measured,
        false,
    );
    let a_est = assess(
        &c_est,
        at_now(),
        &[],
        &AssessEvidence {
            facts: &clean_facts(),
            calibration: &[],
            acts: &[],
        },
    )
    .unwrap();
    assert_eq!(a_est.state(), KnowledgeState::Estimated);
    assert!(matches!(render_value(&c_est, &a_est), Rendered::Value(_)));

    // Refused representation -> Rendered::Refused carrying original refusal
    let carried = Refusal::at(REF_105, "guard.refused_fixture").unwrap();
    let c_ref = make_claim_with(
        w.clone(),
        QuantityKind::Mass,
        MeasUnit(11),
        Representation::Refused(carried.clone()),
        EvidenceClass::Measured,
        false,
    );
    let a_ref = assess(
        &c_ref,
        at_now(),
        &[],
        &AssessEvidence {
            facts: &clean_facts(),
            calibration: &[],
            acts: &[],
        },
    )
    .unwrap();
    assert_eq!(render_value(&c_ref, &a_ref), Rendered::Refused(carried));

    // All seven non-usable states: render state name and ZERO numeric fields.
    let cases: [(&str, KnowledgeState, Claim, StateFacts); 7] = [
        (
            "unknown",
            KnowledgeState::Unknown,
            make_claim_with(
                w.clone(),
                QuantityKind::Mass,
                MeasUnit(11),
                Representation::Interval(
                    ClaimInterval::new(
                        IntervalEnds::Closed {
                            lo: ExactQty::new(10, 0, MeasUnit(11)),
                            hi: ExactQty::new(90, 0, MeasUnit(11)),
                        },
                        IntervalKind::PartialIdentification,
                        None,
                        iv_meta(),
                        MeasUnit(11),
                    )
                    .unwrap(),
                ),
                EvidenceClass::Measured,
                false,
            ),
            clean_facts(),
        ),
        (
            "conflicted",
            KnowledgeState::Conflicted,
            c_known.clone(),
            StateFacts {
                conflicted: true,
                ..clean_facts()
            },
        ),
        (
            "stale",
            KnowledgeState::Stale,
            c_known.clone(),
            StateFacts {
                expires: Some(t0()),
                ..clean_facts()
            },
        ),
        (
            "not_observable",
            KnowledgeState::NotObservable,
            c_known.clone(),
            StateFacts {
                rows: RowState::NotObservable,
                ..clean_facts()
            },
        ),
        (
            "redacted",
            KnowledgeState::Redacted,
            c_known.clone(),
            StateFacts {
                rows: RowState::Redacted,
                ..clean_facts()
            },
        ),
        (
            "indeterminate",
            KnowledgeState::Indeterminate,
            c_known.clone(),
            StateFacts {
                straddles: true,
                ..clean_facts()
            },
        ),
        (
            "not_applicable",
            KnowledgeState::NotApplicable,
            c_known.clone(),
            StateFacts {
                applicable: false,
                ..clean_facts()
            },
        ),
    ];

    for (expected_name, expected_state, claim, facts) in cases {
        let a = assess(
            &claim,
            at_now(),
            &[],
            &AssessEvidence {
                facts: &facts,
                calibration: &[],
                acts: &[],
            },
        )
        .unwrap();
        assert_eq!(a.state(), expected_state);
        let r = render_value(&claim, &a);
        assert_eq!(r, Rendered::State(expected_state));
        let v = r.to_value();
        assert_eq!(v.get("state").and_then(Value::as_str), Some(expected_name));
        assert!(!value_has_number(&v), "numeric field leaked for {expected_name}");
    }
}

#[test]
fn refusal_211_only_when_number_demanded() {
    let mut draft = base_draft(
        real_world("ten-a"),
        QuantityKind::Dimensionless,
        MeasUnit(21),
        Representation::Projected {
            value: ExactQty::new(0, 0, MeasUnit(21)),
            policy: ProjectionPolicyId(d(0x31)),
        },
    );
    draft.absence = Some(AbsenceClass::A0);
    let tf = draft.provenance.transform();
    let claim = Claim::new(draft, &[], TransformCap::derived(tf, EvidenceClass::Measured, false)).unwrap();
    let assessment = assess(
        &claim,
        at_now(),
        &[],
        &AssessEvidence {
            facts: &clean_facts(),
            calibration: &[],
            acts: &[],
        },
    )
    .unwrap();
    assert_eq!(assessment.state(), KnowledgeState::NotObservable);

    // Normal G-EXEC render shows state without refusing.
    assert_eq!(
        render_value(&claim, &assessment),
        Rendered::State(KnowledgeState::NotObservable)
    );

    // Number-demanding read refuses 211 (exit 3) naming the observing effort.
    let err = require_number(
        &claim,
        &assessment,
        "survey_stand_q080",
        "county_total",
        "check_cruise",
    )
    .unwrap_err();
    assert_eq!(err.code().0, 211);
    assert_eq!(err.exit().0, 3);
    assert!(err.fix_hint().contains("survey_stand_q080"));
}

// ---------------------------------------------------------------------------
// G-AOA tests (B3D-WP-01b-08)
// ---------------------------------------------------------------------------

struct FixedAoa(AoaVerdict);
impl AoaSource for FixedAoa {
    fn verdict(&self, _aoa: AoaId) -> AoaVerdict {
        self.0
    }
}

fn transferred_prob_claim() -> Claim {
    make_claim_with(
        real_world("ten-a"),
        QuantityKind::Dimensionless,
        MeasUnit(21),
        Representation::Closed(DistSpec::Bernoulli {
            p: Ratio::new(3, 10).unwrap(),
        }),
        EvidenceClass::Transferred {
            aoa: AoaId(d(0x55)),
        },
        false,
    )
}

#[test]
fn g_aoa_no_source_212() {
    let c = transferred_prob_claim();
    let err = check_aoa(&c, None).unwrap_err();
    assert_eq!(err.code().0, 212);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn g_aoa_outside_212() {
    let c = transferred_prob_claim();
    let src = FixedAoa(AoaVerdict::Outside);
    let err = check_aoa(&c, Some(&src)).unwrap_err();
    assert_eq!(err.code().0, 212);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn g_aoa_no_train_212() {
    let c = transferred_prob_claim();
    let src = FixedAoa(AoaVerdict::NoTrain);
    let err = check_aoa(&c, Some(&src)).unwrap_err();
    assert_eq!(err.code().0, 212);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn g_aoa_inside_passes() {
    let c = transferred_prob_claim();
    let src = FixedAoa(AoaVerdict::Inside);
    assert!(check_aoa(&c, Some(&src)).is_ok());
}

#[test]
fn g_aoa_only_transferred_absolute_probability() {
    // 1. Measured absolute probability is NOT subject to G-AOA.
    let measured_prob = make_claim_with(
        real_world("ten-a"),
        QuantityKind::Dimensionless,
        MeasUnit(21),
        Representation::Closed(DistSpec::Bernoulli {
            p: Ratio::new(3, 10).unwrap(),
        }),
        EvidenceClass::Measured,
        false,
    );
    assert!(check_aoa(&measured_prob, None).is_ok());

    // 2. Transferred physical mass (not a probability) is NOT subject to G-AOA.
    let transferred_mass = make_claim_with(
        real_world("ten-a"),
        QuantityKind::Mass,
        MeasUnit(11),
        Representation::Projected {
            value: ExactQty::new(120, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        EvidenceClass::Transferred {
            aoa: AoaId(d(0x55)),
        },
        false,
    );
    assert!(check_aoa(&transferred_mass, None).is_ok());

    // 3. Transferred categorical claim is NOT subject to G-AOA.
    let cls = CodeClassId::new("cover").unwrap();
    let code = CodeId::new("pine").unwrap();
    let table = CodeClassTable::new(vec![(cls.clone(), BTreeSet::from([code.clone()]))]).unwrap();
    let transferred_cat = make_claim_with(
        real_world("ten-a"),
        QuantityKind::Dimensionless,
        MeasUnit(21),
        Representation::Category(CodeClass::new(cls, code, &table).unwrap()),
        EvidenceClass::Transferred {
            aoa: AoaId(d(0x55)),
        },
        false,
    );
    assert!(check_aoa(&transferred_cat, None).is_ok());
}

// ---------------------------------------------------------------------------
// G-WORLD tests (NL-10, B3D-FINAL-02, CLI world ids)
// ---------------------------------------------------------------------------

fn world_claim(w: WorldKind) -> Claim {
    make_claim_with(
        w,
        QuantityKind::Mass,
        MeasUnit(11),
        Representation::Projected {
            value: ExactQty::new(50, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        EvidenceClass::Measured,
        true,
    )
}

#[test]
fn g_world_kind_114() {
    let c = world_claim(sim_world(1, 2));
    let err = check_world(&c, &real_world("ten-a"), ClaimUse::Combined).unwrap_err();
    assert_eq!(err.code().0, 114);
    assert_eq!(err.exit().0, 3);
    assert_eq!(err.where_().as_str(), "world.kind");

    let c_sh = world_claim(shadow_world("ten-a"));
    let err2 = check_world(&c_sh, &real_world("ten-a"), ClaimUse::Combined).unwrap_err();
    assert_eq!(err2.code().0, 114);
    assert_eq!(err2.where_().as_str(), "world.kind");
}

#[test]
fn g_world_instance_114() {
    // Two Sim WorldIds
    let c_sim = world_claim(sim_world(1, 2));
    let err_w = check_world(&c_sim, &sim_world(9, 2), ClaimUse::Combined).unwrap_err();
    assert_eq!(err_w.code().0, 114);
    assert_eq!(err_w.exit().0, 3);
    assert_eq!(err_w.where_().as_str(), "world.instance");

    // Two Sim TruthCommitments
    let err_tr = check_world(&c_sim, &sim_world(1, 9), ClaimUse::Combined).unwrap_err();
    assert_eq!(err_tr.code().0, 114);
    assert_eq!(err_tr.where_().as_str(), "world.instance");

    // Two Replay AnchorRefs differing only in witness
    let c_rep = world_claim(replay_world(100, Some(1)));
    let err_rep = check_world(&c_rep, &replay_world(100, Some(2)), ClaimUse::Combined).unwrap_err();
    assert_eq!(err_rep.code().0, 114);
    assert_eq!(err_rep.exit().0, 3);
    assert_eq!(err_rep.where_().as_str(), "world.instance");
}

#[test]
fn g_world_tenant_114() {
    let c_real = world_claim(real_world("ten-a"));
    let err_r = check_world(&c_real, &real_world("ten-b"), ClaimUse::Combined).unwrap_err();
    assert_eq!(err_r.code().0, 114);
    assert_eq!(err_r.exit().0, 3);
    assert_eq!(err_r.where_().as_str(), "world.tenant");

    let c_sh = world_claim(shadow_world("ten-a"));
    let err_s = check_world(&c_sh, &shadow_world("ten-b"), ClaimUse::Combined).unwrap_err();
    assert_eq!(err_s.code().0, 114);
    assert_eq!(err_s.exit().0, 3);
    assert_eq!(err_s.where_().as_str(), "world.tenant");
}

#[test]
fn g_world_same_passes() {
    for w in [
        sim_world(1, 2),
        replay_world(100, Some(3)),
        shadow_world("ten-a"),
        real_world("ten-a"),
    ] {
        let c = world_claim(w.clone());
        assert!(check_world(&c, &w, ClaimUse::Combined).is_ok());
    }
}

#[test]
fn cited_claimref_not_a_join() {
    let c_real_pub = world_claim(real_world("public"));
    let sim = sim_world(1, 2);
    // B3D-FINAL-02: citation is not a G-WORLD join.
    assert!(check_world(&c_real_pub, &sim, ClaimUse::CitedOnly).is_ok());
    // Same pair with Combined refuses 114 (world.kind).
    let err = check_world(&c_real_pub, &sim, ClaimUse::Combined).unwrap_err();
    assert_eq!(err.code().0, 114);
    assert_eq!(err.where_().as_str(), "world.kind");
}

#[test]
fn g_world_cli_ids() {
    let rows = load_id_rows(IDS_TOML).unwrap();
    let w_id = WorldId(d(0xab));
    let truth = TruthCommitment::new(
        FamilyDigest(d(1)),
        d(2),
        vec![],
        HostId::new("sealer-1").unwrap(),
    )
    .unwrap();
    let anchor_ref = AnchorRef::new(AnchorPoint::new(
        t0(),
        Anchor::new(vec![(CELL_CLAIM, 5, d(0xcd))]).unwrap(),
        Some(d(0xef)),
    ));
    let roster = WorldRoster {
        sim: vec![(w_id, truth.clone())],
        replay: vec![anchor_ref.clone()],
    };

    let sim_str = format!("sim:W-{}", w_id.0.to_hex());
    assert_eq!(
        parse_world_id(&sim_str, &rows, &roster).unwrap(),
        WorldKind::Sim {
            world: w_id,
            truth
        }
    );

    assert_eq!(
        parse_world_id("real:TEN-alpha", &rows, &roster).unwrap(),
        WorldKind::Real {
            tenant: TenantId::new("alpha").unwrap()
        }
    );

    let sh_syn = format!("shadow:syn-W-{}", &w_id.0.to_hex()[..16]);
    assert_eq!(
        parse_world_id(&sh_syn, &rows, &roster).unwrap(),
        WorldKind::Shadow {
            tenant: TenantId::new(format!("syn-{}", &w_id.0.to_hex()[..16])).unwrap()
        }
    );

    let rep_str = format!("replay:{}", anchor_ref.anchor().digest().to_hex());
    assert_eq!(
        parse_world_id(&rep_str, &rows, &roster).unwrap(),
        WorldKind::Replay { as_of: anchor_ref }
    );

    // Wrong prefix (TEN- where W- is expected) -> 110 (exit 2)
    let err = parse_world_id("sim:TEN-alpha", &rows, &roster).unwrap_err();
    assert_eq!(err.code().0, 110);
    assert_eq!(err.exit().0, 2);

    // Wrong prefix (W- where TEN- is expected) -> 110 (exit 2)
    let err2 = parse_world_id(&format!("real:W-{}", w_id.0.to_hex()), &rows, &roster).unwrap_err();
    assert_eq!(err2.code().0, 110);
    assert_eq!(err2.exit().0, 2);
}

// ---------------------------------------------------------------------------
// G-DISC tests (B3D-WP-01b-10, FFOREST-REF-234)
// ---------------------------------------------------------------------------

fn make_attested_claim(
    ev: EvidenceClass,
    inputs: &[(&Claim, EdgeKind)],
    attested: bool,
) -> (Claim, crate::claim::assess::ClaimAssessment) {
    let tf = d(0x77);
    let edges: Vec<ProvenanceEdge> = inputs
        .iter()
        .map(|(c, k)| ProvenanceEdge {
            input: c.id,
            kind: *k,
        })
        .collect();
    let act_id = HumanActId(d(0xee));
    let human_acts = if attested { vec![act_id] } else { vec![] };
    let prov = ProvenanceNode::from_edges(edges, tf, human_acts, vec![]).unwrap();
    let (node, spill) = prov.into_parts();
    let mut draft = base_draft(
        real_world("ten-a"),
        QuantityKind::Mass,
        MeasUnit(11),
        Representation::Projected {
            value: ExactQty::new(500, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
    );
    draft.provenance = node;
    draft.provenance_spill = spill;
    let parent_refs: Vec<&Claim> = inputs.iter().map(|(c, _)| *c).collect();
    let claim = Claim::new(draft, &parent_refs, TransformCap::derived(tf, ev, true)).unwrap();

    let acts = if attested {
        vec![VerifiedHumanAct::for_test(
            act_id,
            Principal::Baseline {
                id: BaselineId::new("forester-of-record").unwrap(),
            },
            crate::claim::assess::claim_scope(&claim),
        )]
    } else {
        vec![]
    };
    let assessment = assess(
        &claim,
        at_now(),
        &[],
        &AssessEvidence {
            facts: &clean_facts(),
            calibration: &[],
            acts: &acts,
        },
    )
    .unwrap();
    (claim, assessment)
}

#[test]
fn g_disc_assertion_ancestor_234() {
    let (leaf_assert, _) = make_attested_claim(EvidenceClass::Assertion, &[], true);
    let (mid, _) = make_attested_claim(
        EvidenceClass::Derived,
        &[(&leaf_assert, EdgeKind::Value)],
        true,
    );
    let (top, top_a) = make_attested_claim(
        EvidenceClass::Derived,
        &[(&mid, EdgeKind::Value)],
        true,
    );
    let map = BTreeMap::from([(leaf_assert.id, &leaf_assert), (mid.id, &mid)]);

    let err = disclosure(&top).unwrap_err();
    assert_eq!(err.code().0, 234);
    assert_eq!(err.exit().0, 3);

    let err2 = disclosure_assessed(&top, &top_a, &map).unwrap_err();
    assert_eq!(err2.code().0, 234);
    assert_eq!(err2.exit().0, 3);
}

#[test]
fn g_disc_assumed_ancestor_234() {
    let (leaf_assumed, _) = make_attested_claim(EvidenceClass::Assumed, &[], true);
    let (top, top_a) = make_attested_claim(
        EvidenceClass::Derived,
        &[(&leaf_assumed, EdgeKind::Selection)],
        true,
    );
    let map = BTreeMap::from([(leaf_assumed.id, &leaf_assumed)]);

    let err = disclosure(&top).unwrap_err();
    assert_eq!(err.code().0, 234);
    assert_eq!(err.exit().0, 3);

    let err2 = disclosure_assessed(&top, &top_a, &map).unwrap_err();
    assert_eq!(err2.code().0, 234);
    assert_eq!(err2.exit().0, 3);
}

#[test]
fn g_disc_audit_only_assertion_passes() {
    let (leaf_measured, _) = make_attested_claim(EvidenceClass::Measured, &[], true);
    let (leaf_assert, _) = make_attested_claim(EvidenceClass::Assertion, &[], false);
    let (top, top_a) = make_attested_claim(
        EvidenceClass::Derived,
        &[
            (&leaf_measured, EdgeKind::Value),
            (&leaf_assert, EdgeKind::Audit),
        ],
        true,
    );
    let map = BTreeMap::from([
        (leaf_measured.id, &leaf_measured),
        (leaf_assert.id, &leaf_assert),
    ]);
    assert!(disclosure(&top).is_ok());
    assert!(disclosure_assessed(&top, &top_a, &map).is_ok());
}

#[test]
fn g_disc_missing_attested_234() {
    let (claim, assessment) = make_attested_claim(EvidenceClass::Measured, &[], false);
    let err = disclosure(&claim).unwrap_err();
    assert_eq!(err.code().0, 234);
    assert_eq!(err.exit().0, 3);

    let err2 = disclosure_assessed(&claim, &assessment, &BTreeMap::new()).unwrap_err();
    assert_eq!(err2.code().0, 234);
    assert_eq!(err2.exit().0, 3);
}

#[test]
fn g_disc_attested_measured_passes() {
    let (claim, assessment) = make_attested_claim(EvidenceClass::Measured, &[], true);
    assert!(disclosure(&claim).is_ok());
    assert!(disclosure_assessed(&claim, &assessment, &BTreeMap::new()).is_ok());
}

#[test]
fn g_disc_render_calls_guard() {
    let (unattested, unattested_a) = make_attested_claim(EvidenceClass::Measured, &[], false);
    let empty = BTreeMap::new();
    // Standard grade succeeds via G-EXEC.
    assert!(render_with_grade(&unattested, &unattested_a, Grade::Standard, &empty).is_ok());
    // Disclosure grade refuses 234 before writing output.
    let err = render_with_grade(&unattested, &unattested_a, Grade::Disclosure, &empty).unwrap_err();
    assert_eq!(err.code().0, 234);
    assert_eq!(err.exit().0, 3);

    // Attested measured claim succeeds at Disclosure grade.
    let (attested, attested_a) = make_attested_claim(EvidenceClass::Measured, &[], true);
    assert!(render_with_grade(&attested, &attested_a, Grade::Disclosure, &empty).is_ok());
}

// ---------------------------------------------------------------------------
// Read refusals and their §7.5 moves (104, 210, 211, 213, 215, 216)
// ---------------------------------------------------------------------------

#[test]
fn fix_names_move_104() {
    let r = Refusal::non_identifiable("check_cruise").unwrap();
    assert_eq!(r.code().0, 104);
    assert_eq!(r.exit().0, 3);
    assert!(r.fix_hint().contains("check_cruise"));
}

#[test]
fn fix_names_move_210() {
    let r = Refusal::domain_range_edge("moisture_wet", "0.0", "0.95").unwrap();
    assert_eq!(r.code().0, 210);
    assert_eq!(r.exit().0, 3);
    assert!(r.fix_hint().contains("moisture_wet"));
    assert!(r.fix_hint().contains("[0.0, 0.95]"));
}

#[test]
fn fix_names_move_211() {
    let r = Refusal::not_observable("line_transect_q085").unwrap();
    assert_eq!(r.code().0, 211);
    assert_eq!(r.exit().0, 3);
    assert!(r.fix_hint().contains("line_transect_q085"));
}

#[test]
fn fix_names_move_213() {
    let r = Refusal::calibration_required("growth_se_lane", 3).unwrap();
    assert_eq!(r.code().0, 213);
    assert_eq!(r.exit().0, 3);
    assert!(r.fix_hint().contains("growth_se_lane"));
    assert!(r.fix_hint().contains("3"));
}

#[test]
fn fix_names_move_215() {
    let a = d(0x11);
    let b = d(0x22);
    let r = Refusal::conflicted_sources(a, b).unwrap();
    assert_eq!(r.code().0, 215);
    assert_eq!(r.exit().0, 3);
    assert!(r.fix_hint().contains(&a.to_hex()));
    assert!(r.fix_hint().contains(&b.to_hex()));
    assert!(r.fix_hint().contains("reconciliation"));
}

#[test]
fn fix_names_move_216() {
    let r = Refusal::redacted_input("county_published_total").unwrap();
    assert_eq!(r.code().0, 216);
    assert_eq!(r.exit().0, 3);
    assert!(r.fix_hint().contains("county_published_total"));
}

// ---------------------------------------------------------------------------
// Reconciliation guards: ADR-CLAIM-05 independence (236) & ADR-CLAIM-09 (215)
// ---------------------------------------------------------------------------

fn claim_with_doc_and_source(
    doc_byte: u8,
    source_slug: &str,
    ev: EvidenceClass,
    parents: &[(&Claim, EdgeKind)],
) -> Claim {
    let tf = d(0x88);
    let doc = DocRef::ReferenceOnly {
        sha256: Sha256([doc_byte; 32]),
        locator: Url::parse(&format!("urn:doc:{doc_byte}")).unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    let edges: Vec<ProvenanceEdge> = parents
        .iter()
        .map(|(c, k)| ProvenanceEdge {
            input: c.id,
            kind: *k,
        })
        .collect();
    let prov = ProvenanceNode::from_edges(edges, tf, vec![], vec![doc]).unwrap();
    let (node, spill) = prov.into_parts();
    let mut draft = base_draft(
        real_world("ten-a"),
        QuantityKind::Mass,
        MeasUnit(11),
        Representation::Projected {
            value: ExactQty::new(1_000, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
    );
    draft.time.vintage = Some(VintageRef {
        source: SourceId::new(source_slug).unwrap(),
        tag: "2026Q1".into(),
    });
    draft.provenance = node;
    draft.provenance_spill = spill;
    let refs: Vec<&Claim> = parents.iter().map(|(c, _)| *c).collect();
    Claim::new(draft, &refs, TransformCap::derived(tf, ev, true)).unwrap()
}

fn reg_rule() -> SourceSelection {
    SourceSelection::RegisteredRule {
        rule: RuleEditionId("reconcile.indep.v1".into()),
    }
}

#[test]
fn independence_own_source_236() {
    let a = claim_with_doc_and_source(1, "src-a", EvidenceClass::Assertion, &[]);
    let err = check_independence(&a, &a, &BTreeMap::new(), &reg_rule(), None, None).unwrap_err();
    assert_eq!(err.code().0, 236);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn independence_dependent_s_236() {
    let a = claim_with_doc_and_source(1, "src-a", EvidenceClass::Assertion, &[]);
    let s = claim_with_doc_and_source(2, "src-b", EvidenceClass::Measured, &[]);
    let sel = SourceSelection::AssertionSession { session: d(0x42) };
    let err = check_independence(&a, &s, &BTreeMap::new(), &sel, None, None).unwrap_err();
    assert_eq!(err.code().0, 236);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn independence_shared_root_236() {
    let root = claim_with_doc_and_source(9, "src-root", EvidenceClass::Measured, &[]);
    let a = claim_with_doc_and_source(
        1,
        "src-a",
        EvidenceClass::Assertion,
        &[(&root, EdgeKind::Value)],
    );
    let s = claim_with_doc_and_source(
        2,
        "src-s",
        EvidenceClass::Derived,
        &[(&root, EdgeKind::Selection)],
    );
    let graph = BTreeMap::from([(root.id, &root)]);
    let err = check_independence(&a, &s, &graph, &reg_rule(), None, None).unwrap_err();
    assert_eq!(err.code().0, 236);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn independence_disjoint_roots_passes() {
    let r_a = claim_with_doc_and_source(10, "src-root-a", EvidenceClass::Measured, &[]);
    let r_s = claim_with_doc_and_source(20, "src-root-s", EvidenceClass::Measured, &[]);
    let a = claim_with_doc_and_source(
        11,
        "src-a",
        EvidenceClass::Assertion,
        &[(&r_a, EdgeKind::Value)],
    );
    let s = claim_with_doc_and_source(
        21,
        "src-s",
        EvidenceClass::Derived,
        &[(&r_s, EdgeKind::Value)],
    );
    let graph = BTreeMap::from([(r_a.id, &r_a), (r_s.id, &r_s)]);
    assert!(check_independence(&a, &s, &graph, &reg_rule(), None, None).is_ok());
}

fn enclosure_claim(lo: i128, hi: i128) -> Claim {
    make_claim_with(
        real_world("ten-a"),
        QuantityKind::Mass,
        MeasUnit(11),
        Representation::Interval(
            ClaimInterval::new(
                IntervalEnds::Closed {
                    lo: ExactQty::new(lo, 0, MeasUnit(11)),
                    hi: ExactQty::new(hi, 0, MeasUnit(11)),
                },
                IntervalKind::Enclosure,
                None,
                iv_meta(),
                MeasUnit(11),
            )
            .unwrap(),
        ),
        EvidenceClass::Measured,
        true,
    )
}

fn point_claim(val: i128, ev: EvidenceClass) -> Claim {
    make_claim_with(
        real_world("ten-a"),
        QuantityKind::Mass,
        MeasUnit(11),
        Representation::Projected {
            value: ExactQty::new(val, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        ev,
        false,
    )
}

#[test]
fn joint_difference_enclosure_exclusion_215() {
    let a = enclosure_claim(970, 1_030);
    let b = enclosure_claim(1_040, 1_120);
    let verdict = joint_difference(&a, &b, &JointErrorLaw::EnclosureOnly).unwrap();
    let ConflictVerdict::Conflict(refusal) = verdict else {
        panic!("expected 215 conflict, got {verdict:?}");
    };
    assert_eq!(refusal.code().0, 215);
    assert_eq!(refusal.exit().0, 3);
    assert!(refusal.fix_hint().contains(&a.id.0.to_hex()));
    assert!(refusal.fix_hint().contains(&b.id.0.to_hex()));
}

#[test]
fn joint_difference_acceptance_region_215() {
    let a = point_claim(1_000, EvidenceClass::Measured);
    let b = point_claim(1_055, EvidenceClass::Measured);
    let law = JointErrorLaw::RegisteredRegion {
        lo: -50.0,
        hi: 50.0,
    };
    let ConflictVerdict::Conflict(r) = joint_difference(&a, &b, &law).unwrap() else {
        panic!("expected 215");
    };
    assert_eq!(r.code().0, 215);
    assert_eq!(r.exit().0, 3);
}

#[test]
fn joint_difference_enclosure_70t() {
    // ADR-CLAIM-09 KAT: at 1,000 t, 30/40 t enclosures conflict ABOVE 70 t.
    let a = enclosure_claim(970, 1_030);
    // Difference = 70 t: [1030, 1110] touches [970, 1030] at 1030 -> difference contains 0.
    let b_70 = enclosure_claim(1_030, 1_110);
    let ok = joint_difference(&a, &b_70, &JointErrorLaw::EnclosureOnly).unwrap();
    assert!(matches!(ok, ConflictVerdict::Consistent { .. }));

    // Difference = 71 t: [1031, 1111] excludes 0 -> 215 conflict.
    let b_71 = enclosure_claim(1_031, 1_111);
    let ConflictVerdict::Conflict(r) =
        joint_difference(&a, &b_71, &JointErrorLaw::EnclosureOnly).unwrap()
    else {
        panic!("71 t enclosure difference must conflict with 215");
    };
    assert_eq!(r.code().0, 215);
    assert_eq!(r.exit().0, 3);
}

#[test]
fn joint_difference_gaussian_threshold_50t() {
    // Independent Gaussian 95% margins of 30 t and 40 t -> threshold = sqrt(30^2 + 40^2) = 50 t.
    let sigma_a = 30.0 / NORMAL_Z_95;
    let sigma_b = 40.0 / NORMAL_Z_95;
    let law = JointErrorLaw::JointGaussian {
        sigma_a,
        sigma_b,
        cov_ab: 0.0,
        z_alpha: NORMAL_Z_95,
    };
    let a = point_claim(1_000, EvidenceClass::Measured);
    let b_49 = point_claim(1_049, EvidenceClass::Measured);
    let b_51 = point_claim(1_051, EvidenceClass::Measured);

    let ok = joint_difference(&a, &b_49, &law).unwrap();
    let ConflictVerdict::Consistent {
        acceptance_region: Some((lo, hi)),
        ..
    } = ok
    else {
        panic!("expected Consistent at 49 t");
    };
    assert!((hi - 50.0).abs() < 1e-9, "expected 50 t threshold, got {hi}");
    assert!((lo + 50.0).abs() < 1e-9);

    let ConflictVerdict::Conflict(r) = joint_difference(&a, &b_51, &law).unwrap() else {
        panic!("expected 215 at 51 t");
    };
    assert_eq!(r.code().0, 215);
}

#[test]
fn joint_difference_false_conflict_0_6pct() {
    // At 70 t with independent 95% margins of 30/40 t (50 t 95% diff margin),
    // two-sided false conflict rate is ≈ 0.006 (0.6%).
    let sigma_a = 30.0 / NORMAL_Z_95;
    let sigma_b = 40.0 / NORMAL_Z_95;
    let law = JointErrorLaw::JointGaussian {
        sigma_a,
        sigma_b,
        cov_ab: 0.0,
        z_alpha: NORMAL_Z_95,
    };
    let p = gaussian_false_conflict_rate(ExactQty::new(70, 0, MeasUnit(1)), &law).unwrap();
    assert!(
        (p - 0.00607).abs() < 0.0005,
        "expected ~0.6% false conflict rate at 70 t, got {p}"
    );
}

#[test]
fn joint_difference_shared_error() {
    // Positive covariance (shared allometric/weather error) shrinks Var(a - b) = σ_a² + σ_b² - 2cov.
    let sigma_a = 30.0 / NORMAL_Z_95;
    let sigma_b = 40.0 / NORMAL_Z_95;
    let cov_pos = 0.8 * sigma_a * sigma_b;
    let a = point_claim(1_000, EvidenceClass::Measured);
    let b = point_claim(1_035, EvidenceClass::Measured);

    // Independent (cov=0): 35 t < 50 t -> Consistent.
    let indep = JointErrorLaw::JointGaussian {
        sigma_a,
        sigma_b,
        cov_ab: 0.0,
        z_alpha: NORMAL_Z_95,
    };
    assert!(matches!(
        joint_difference(&a, &b, &indep).unwrap(),
        ConflictVerdict::Consistent { .. }
    ));

    // Shared error (cov>0): threshold drops below 35 t -> Conflict 215!
    let shared = JointErrorLaw::JointGaussian {
        sigma_a,
        sigma_b,
        cov_ab: cov_pos,
        z_alpha: NORMAL_Z_95,
    };
    let ConflictVerdict::Conflict(r) = joint_difference(&a, &b, &shared).unwrap() else {
        panic!("positive covariance must trigger 215 at 35 t");
    };
    assert_eq!(r.code().0, 215);
}

#[test]
fn joint_difference_anticorrelated() {
    // Negative covariance widens Var(a - b) = σ_a² + σ_b² - 2cov > σ_a² + σ_b².
    let sigma_a = 30.0 / NORMAL_Z_95;
    let sigma_b = 40.0 / NORMAL_Z_95;
    let cov_neg = -0.8 * sigma_a * sigma_b;
    let a = point_claim(1_000, EvidenceClass::Measured);
    let b = point_claim(1_060, EvidenceClass::Measured);

    // Independent: 60 t > 50 t -> Conflict 215.
    let indep = JointErrorLaw::JointGaussian {
        sigma_a,
        sigma_b,
        cov_ab: 0.0,
        z_alpha: NORMAL_Z_95,
    };
    assert!(matches!(
        joint_difference(&a, &b, &indep).unwrap(),
        ConflictVerdict::Conflict(_)
    ));

    // Anticorrelated: threshold widens past 60 t -> Consistent!
    let anti = JointErrorLaw::JointGaussian {
        sigma_a,
        sigma_b,
        cov_ab: cov_neg,
        z_alpha: NORMAL_Z_95,
    };
    assert!(matches!(
        joint_difference(&a, &b, &anti).unwrap(),
        ConflictVerdict::Consistent { .. }
    ));
}

#[test]
fn joint_difference_skew() {
    // Strongly right-skewed paired error draws: negative tail tight (-15), positive tail wide (+80).
    let mut draws = Vec::with_capacity(200);
    for i in 0..200 {
        let u = (i as f64) / 199.0;
        let e = -15.0 + 95.0 * u * u * u;
        draws.push(e);
    }
    let law = JointErrorLaw::PairedDraws {
        error_diffs: draws,
        alpha: 0.05,
    };
    let a = point_claim(1_000, EvidenceClass::Measured);
    // a - b = +30 lies inside skewed acceptance region -> Consistent.
    let b_pos_ok = point_claim(970, EvidenceClass::Measured);
    assert!(matches!(
        joint_difference(&a, &b_pos_ok, &law).unwrap(),
        ConflictVerdict::Consistent { .. }
    ));
    // a - b = -30 violates tight left tail (-15) -> Conflict 215!
    let b_neg_conflict = point_claim(1_030, EvidenceClass::Measured);
    let ConflictVerdict::Conflict(r) = joint_difference(&a, &b_neg_conflict, &law).unwrap() else {
        panic!("skewed left tail must refuse 215 at -30");
    };
    assert_eq!(r.code().0, 215);
}

#[test]
fn joint_difference_heteroscedastic() {
    // Heteroscedastic error scales with magnitude: at 100 t, margin is 5 t; at 10,000 t, margin is 500 t.
    let low_law = JointErrorLaw::JointGaussian {
        sigma_a: 3.0 / NORMAL_Z_95,
        sigma_b: 4.0 / NORMAL_Z_95,
        cov_ab: 0.0,
        z_alpha: NORMAL_Z_95,
    };
    let high_law = JointErrorLaw::JointGaussian {
        sigma_a: 300.0 / NORMAL_Z_95,
        sigma_b: 400.0 / NORMAL_Z_95,
        cov_ab: 0.0,
        z_alpha: NORMAL_Z_95,
    };
    // Same 10 t gap conflicts at low volume (100 vs 110) but is consistent at high volume (10,000 vs 10,010).
    let a_lo = point_claim(100, EvidenceClass::Measured);
    let b_lo = point_claim(110, EvidenceClass::Measured);
    assert!(matches!(
        joint_difference(&a_lo, &b_lo, &low_law).unwrap(),
        ConflictVerdict::Conflict(_)
    ));

    let a_hi = point_claim(10_000, EvidenceClass::Measured);
    let b_hi = point_claim(10_010, EvidenceClass::Measured);
    assert!(matches!(
        joint_difference(&a_hi, &b_hi, &high_law).unwrap(),
        ConflictVerdict::Consistent { .. }
    ));
}

#[test]
fn unquantified_assertion_unvalidated() {
    let a = point_claim(1_000, EvidenceClass::Assertion);
    let b = point_claim(1_250, EvidenceClass::Measured);
    // Unquantified law stays Unvalidated (neither Consistent nor Conflict).
    let v1 = joint_difference(&a, &b, &JointErrorLaw::Unquantified).unwrap();
    assert!(matches!(v1, ConflictVerdict::Unvalidated { .. }));
    // Bare point assertion under EnclosureOnly also stays Unvalidated.
    let v2 = joint_difference(&a, &b, &JointErrorLaw::EnclosureOnly).unwrap();
    assert!(matches!(v2, ConflictVerdict::Unvalidated { .. }));
}
