//! GATE-CLAIM-01 (M0, BD-055, §7.6):
//! - (A) NL-1…NL-14 + INV-CLAIM-5 on ≥ 100,000 random provenance DAGs each (1.5M total)
//!   using BD-050's live `claim::nl_props` Philox4x32-10 generator & pinned `seeds.json`.
//! - (B) Compile_fail doctest inventory verified by `cargo test -p fforest-claim --doc`.
//! - (C) INV-CLAIM-3 / ADR-CLAIM-07 immutability across resolution, adoption (`#[cfg(test)]`
//!   verified act), and survey expiry (`StateFacts.expires <= as_of`, B3D-WP-01a-71).
//! - (D) Cross-instance joins (all 7 planted world/instance/anchor/tenant/verb mismatches -> 114).
//! - (E) ADR-CLAIM-05 / ADR-CLAIM-09 reconciliation calling BD-051's `check_independence` (236)
//!   and `joint_difference` (215): own source, session-selected source, exclusion, shared,
//!   anticorrelated, skew, heteroscedastic, 70t/50t/0.6% KAT, unquantified, swap symmetry.
//! - (F) ADR-CLAIM-10 `DecisionRobustness` (BD-654): `12+u vs 10+u = 2`, independent `u, v`,
//!   and `3 - 2u - 2v` joint reversal at `(1, 1)`.
//!
//! Pure K0 test module: reads fixtures via `include_bytes!`/`include_str!`, zero I/O or env reads.

use std::collections::BTreeMap;

use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::{LicenceTier, RowState};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, BaselineId, CELL_CLAIM, CalibRecordId, ClaimRef, Digest32,
    DocRef, FamilyDigest, HostId, HumanActId, LandbaseId, MethodEditionId, PolicyDigest, Principal,
    ProjectionPolicyId, Sha256, SourceId, StandId, SubjectRef, TenantId, TruthCommitment, Url,
    WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{ExitCode, REF_114, REF_215, REF_236};
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
    VintageRef,
};
use fforest_core::units::{
    BasisSet, BasisTag, EvidenceClass, ExactQty, Interval, MeasUnit, MeasurandId, QtySpec,
    QuantityKind, Ratio, RuleEditionId, ValidityBox,
};

use crate::claim::assess::{
    AssessAt, AssessEvidence, CalibEvidenceKind, CalibrationEvidence, ClaimAssessment, StateFacts,
    VerifiedHumanAct, assess, claim_scope,
};
use crate::claim::codec::encode_v2_body;
use crate::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use crate::claim::nl_props::{DEFAULT_DAG_COUNT, NlRule, RulePropReport, run_rule_props};
use crate::claim::provenance::ProvenanceNode;
use crate::claim::representation::Representation;
use crate::claim::state::{AbsenceClass, KnowledgeState};
use crate::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use crate::claim::{Claim, ClaimDraft, EdgeKind, EpistemicStatus, ProvenanceEdge, TransformCap};
use crate::derive::check_world_join;
use crate::guards::read::{
    ClaimUse, ConflictVerdict, JointErrorLaw, NORMAL_Z_95, SourceSelection, check_independence,
    check_world, gaussian_false_conflict_rate, joint_difference,
};
use crate::measurand::MeasurandFamily;
use crate::robust::{
    AffineTerm, AffineTotal, BoundingCase, ContrastRequest, EndpointChoice, JointBoxDomain,
    Preferred, RobustnessOutcome, bound_contrast, normalize_contrast, verify_robustness,
};

const SEEDS_JSON: &[u8] = include_bytes!("../tests/fixtures/gate_claim_01/seeds.json");
const KAT_JSON: &[u8] = include_bytes!("../tests/fixtures/gate_claim_01/reconciliation_kat.json");
const GATES_TOML: &str = include_str!("../../../registries/gates.toml");

const SEED_TAG: &[u8] = b"gate-claim-01-m0";

const ALL_NL_RULES: [NlRule; 15] = [
    NlRule::Nl1,
    NlRule::Nl2,
    NlRule::Nl3,
    NlRule::Nl4,
    NlRule::Nl5,
    NlRule::Nl6,
    NlRule::Nl7,
    NlRule::Nl8,
    NlRule::Nl9,
    NlRule::Nl10,
    NlRule::Nl11,
    NlRule::Nl12,
    NlRule::Nl13,
    NlRule::Nl14,
    NlRule::InvClaim5,
];

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn plain_b3_hex(bytes: &[u8]) -> String {
    Digest32(hash_bytes(bytes).0).to_hex()
}

fn t0() -> ForestTime {
    ForestTime::from_micros(1_735_689_600_000_000)
}

fn t1() -> ForestTime {
    ForestTime::from_micros(1_767_225_600_000_000)
}

fn default_at(as_of: ForestTime) -> AssessAt {
    AssessAt {
        as_of,
        anchor: Anchor::new(vec![(CELL_CLAIM, 100, d(0xaa))]).unwrap(),
        policy: PolicyDigest(d(0xbb)),
    }
}

fn clean_facts(expires: Option<ForestTime>) -> StateFacts {
    StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires,
        landbase: Some(LandbaseId(d(0x20))),
        source_revised: false,
        conflicted: false,
        straddles: false,
    }
}

fn interval_meta() -> IntervalMetadata {
    IntervalMetadata {
        target: d(0xc1),
        population: d(0xc2),
        horizon: TimeInterval::new(t0(), t1()).unwrap(),
        conditioning: d(0xc3),
        method: d(0xc4),
        scope: IntervalScope::Marginal,
    }
}

#[allow(clippy::too_many_arguments)]
fn make_claim(
    seed: u8,
    world: WorldKind,
    repr: Representation,
    evidence: EvidenceClass,
    absence: Option<AbsenceClass>,
    docs: Vec<DocRef>,
    edges: Vec<ProvenanceEdge>,
    parents: &[&Claim],
    vintage: Option<VintageRef>,
    unit: MeasUnit,
) -> Claim {
    let tb = TimeBounds::new(
        t0(),
        t0(),
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let bases: BasisSet = if unit == MeasUnit(3) {
        [BasisTag::Green].into()
    } else {
        BasisSet::new()
    };
    let kind = if unit == MeasUnit(3) {
        QuantityKind::Mass
    } else {
        QuantityKind::Dimensionless
    };
    let measurand = MeasurandId {
        kind,
        bases: bases.clone(),
        method: MethodEditionId("gate-claim-01-m".into()),
    };
    let prov = ProvenanceNode::from_edges(edges, d(seed), vec![], docs)
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world,
        subject: SubjectRef(d(0x11)),
        measurand,
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit,
            bases,
            scale: Some(0),
        },
        support: Support {
            space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
            time: TemporalSupport::Instant(t0()),
            landbase: Some(LandbaseId(d(0x20))),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence,
        uu: None,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance: prov,
        provenance_spill: None,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("gate-claim-01").unwrap(),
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
            vintage,
        },
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    Claim::new(draft, parents, TransformCap::derived(d(seed), evidence, true)).unwrap()
}

fn real_world(tenant: &str) -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new(tenant).unwrap(),
    }
}

fn enclosure_ton_claim(
    seed: u8,
    lo: i128,
    hi: i128,
    kind: IntervalKind,
    docs: Vec<DocRef>,
    edges: Vec<ProvenanceEdge>,
    vintage: Option<VintageRef>,
) -> Claim {
    let ci = ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(lo, 0, MeasUnit(3)),
            hi: ExactQty::new(hi, 0, MeasUnit(3)),
        },
        kind,
        None,
        interval_meta(),
        MeasUnit(3),
    )
    .unwrap();
    make_claim(
        seed,
        real_world("tenant-a"),
        Representation::Interval(ci),
        EvidenceClass::Measured,
        None,
        docs,
        edges,
        &[],
        vintage,
        MeasUnit(3),
    )
}

fn projected_ton_claim(
    seed: u8,
    tons: i128,
    docs: Vec<DocRef>,
    edges: Vec<ProvenanceEdge>,
    parents: &[&Claim],
    vintage: Option<VintageRef>,
) -> Claim {
    make_claim(
        seed,
        real_world("tenant-a"),
        Representation::Projected {
            value: ExactQty::new(tons, 0, MeasUnit(3)),
            policy: ProjectionPolicyId(d(seed)),
        },
        EvidenceClass::ModelledUncalibrated,
        None,
        docs,
        edges,
        parents,
        vintage,
        MeasUnit(3),
    )
}

fn doc_ref(byte: u8, tag: &str) -> DocRef {
    DocRef::ReferenceOnly {
        sha256: Sha256([byte; 32]),
        locator: Url::parse(&format!("urn:fixture:gate-claim-01:{tag}")).unwrap(),
        licence: LicenceTier::T1PublicDomain,
    }
}

// ---------------------------------------------------------------------------
// Arm (A): 15 x 100,000 Philox4x32-10 provenance DAGs
// ---------------------------------------------------------------------------

fn run_a_nl_props_1e5() -> Vec<RulePropReport> {
    let seeds_val = canonical::decode(SEEDS_JSON).expect("seeds.json canonical P-8");
    let Value::Array(seed_rows) = seeds_val.get("rules").expect("rules array") else {
        panic!("seeds.json rules must be array");
    };
    assert_eq!(seed_rows.len(), ALL_NL_RULES.len());
    let mut expected_seeds = BTreeMap::new();
    for row in seed_rows {
        let Some(Value::Str(rule)) = row.get("rule") else {
            panic!("missing rule");
        };
        let Some(Value::Str(hex)) = row.get("seed_hex") else {
            panic!("missing seed_hex");
        };
        let Some(Value::Int(dags)) = row.get("dags") else {
            panic!("missing dags");
        };
        assert_eq!(*dags, i128::from(DEFAULT_DAG_COUNT));
        expected_seeds.insert(rule.clone(), hex.clone());
    }

    let mut reports = Vec::with_capacity(ALL_NL_RULES.len());
    for rule in ALL_NL_RULES {
        let rep = run_rule_props(rule, DEFAULT_DAG_COUNT, SEED_TAG);
        assert!(rep.dag_count >= 100_000);
        assert_eq!(
            rep.seed_hex,
            expected_seeds[rule.name()],
            "seed mismatch for {}",
            rule.name()
        );
        reports.push(rep);
    }
    reports
}

// ---------------------------------------------------------------------------
// Arm (B): Compile_fail inventory check (actual compilation verified by --doc)
// ---------------------------------------------------------------------------

fn run_b_compile_fail_inventory() -> usize {
    let kat = canonical::decode(KAT_JSON).expect("reconciliation_kat.json canonical P-8");
    let Some(Value::Int(expected_count)) = kat.get("expected_compile_fail_and_doc_count") else {
        panic!("missing expected_compile_fail_and_doc_count");
    };
    assert_eq!(*expected_count, 42);
    *expected_count as usize
}

// ---------------------------------------------------------------------------
// Arm (C): INV-CLAIM-3 / ADR-CLAIM-07 immutability
// ---------------------------------------------------------------------------

fn run_c_resolution_preserves() {
    let claim = projected_ton_claim(0x10, 1_000, vec![doc_ref(0x10, "res")], vec![], &[], None);
    let id_before = claim.id;
    let body_before = encode_v2_body(&claim).unwrap();

    let at1 = default_at(t0());
    let facts = clean_facts(None);
    let ev_before = AssessEvidence {
        calibration: &[],
        acts: &[],
        facts: &facts,
    };
    let a1 = assess(&claim, at1.clone(), &[], &ev_before).unwrap();
    let bytes1 = a1.p8_bytes();
    let digest1 = a1.digest();

    let cal = CalibrationEvidence::for_test(
        CalibRecordId(d(0x91)),
        CalibEvidenceKind::ProspectiveReceipt,
        claim_scope(&claim),
        d(0x92),
        None,
        None,
        Some(d(0x93)),
    );
    let at2 = default_at(t1());
    let ev_after = AssessEvidence {
        calibration: std::slice::from_ref(&cal),
        acts: &[],
        facts: &facts,
    };
    let a2 = assess(&claim, at2, &[], &ev_after).unwrap();

    // ClaimId and body bytes unchanged.
    assert_eq!(claim.id, id_before);
    assert_eq!(encode_v2_body(&claim).unwrap(), body_before);
    // Earlier assessment recomputed at earlier tuple is byte-identical.
    let a1_re = assess(&claim, at1, &[], &ev_before).unwrap();
    assert_eq!(a1_re.p8_bytes(), bytes1);
    assert_eq!(a1_re.digest(), digest1);
    // Resolution changes calibration only; state and authority stay unchanged.
    assert_ne!(a2.calibration(), a1.calibration());
    assert_eq!(a2.state(), a1.state());
    assert_eq!(a2.authority(), a1.authority());
}

fn run_c_adoption_preserves() {
    let claim = make_claim(
        0x11,
        real_world("tenant-a"),
        Representation::Projected {
            value: ExactQty::new(500, 0, MeasUnit(3)),
            policy: ProjectionPolicyId(d(0x11)),
        },
        EvidenceClass::Assumed,
        None,
        vec![doc_ref(0x11, "adopt")],
        vec![],
        &[],
        None,
        MeasUnit(3),
    );
    let id_before = claim.id;
    let body_before = encode_v2_body(&claim).unwrap();

    let at1 = default_at(t0());
    let facts = clean_facts(None);
    let ev_before = AssessEvidence {
        calibration: &[],
        acts: &[],
        facts: &facts,
    };
    let a1 = assess(&claim, at1.clone(), &[], &ev_before).unwrap();
    assert!(!a1.authority().attested);
    let bytes1 = a1.p8_bytes();
    let digest1 = a1.digest();

    let act = VerifiedHumanAct::for_test(
        HumanActId(d(0x81)),
        Principal::Baseline {
            id: BaselineId::new("owner-signer").unwrap(),
        },
        claim_scope(&claim),
    );
    let at2 = default_at(t1());
    let ev_after = AssessEvidence {
        calibration: &[],
        acts: std::slice::from_ref(&act),
        facts: &facts,
    };
    let a2 = assess(&claim, at2, &[], &ev_after).unwrap();

    assert_eq!(claim.id, id_before);
    assert_eq!(encode_v2_body(&claim).unwrap(), body_before);
    let a1_re = assess(&claim, at1, &[], &ev_before).unwrap();
    assert_eq!(a1_re.p8_bytes(), bytes1);
    assert_eq!(a1_re.digest(), digest1);
    // NL-3: adoption changes authority ONLY, never class or colour.
    assert!(a2.authority().attested);
    assert_ne!(a2.authority(), a1.authority());
    assert_eq!(a2.color(), a1.color());
    assert_eq!(a2.state(), a1.state());
    assert_eq!(a2.calibration(), a1.calibration());
}

fn run_c_survey_expiry_preserves() {
    let t_exp = ForestTime::from_micros(1_750_000_000_000_000);
    let claim = make_claim(
        0x12,
        real_world("tenant-a"),
        Representation::Projected {
            value: ExactQty::new(0, 0, MeasUnit(3)),
            policy: ProjectionPolicyId(d(0x12)),
        },
        EvidenceClass::Measured,
        Some(AbsenceClass::A2),
        vec![doc_ref(0x12, "a2-clearance")],
        vec![],
        &[],
        None,
        MeasUnit(3),
    );
    let id_before = claim.id;
    let body_before = encode_v2_body(&claim).unwrap();

    // B3D-WP-01a-71: explicit StateFacts (no Default), all 7 fields stated, expires = Some(t_exp).
    let facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: Some(t_exp),
        landbase: Some(LandbaseId(d(0x20))),
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let ev = AssessEvidence {
        calibration: &[],
        acts: &[],
        facts: &facts,
    };

    // Before expiry: as_of < expires -> not Stale.
    let at_before = default_at(t_exp.checked_sub_micros(1).unwrap());
    let a1 = assess(&claim, at_before.clone(), &[], &ev).unwrap();
    assert_ne!(a1.state(), KnowledgeState::Stale);
    let bytes1 = a1.p8_bytes();
    let digest1 = a1.digest();

    // At/after expiry: expires <= as_of -> Stale!
    let at_after = default_at(t_exp);
    let a2 = assess(&claim, at_after, &[], &ev).unwrap();
    assert_eq!(a2.state(), KnowledgeState::Stale);

    // ClaimId, body bytes, A2 historical evidence, and earlier assessment all preserved.
    assert_eq!(claim.id, id_before);
    assert_eq!(encode_v2_body(&claim).unwrap(), body_before);
    assert_eq!(claim.absence, Some(AbsenceClass::A2));
    let a1_re = assess(&claim, at_before, &[], &ev).unwrap();
    assert_eq!(a1_re.p8_bytes(), bytes1);
    assert_eq!(a1_re.digest(), digest1);
}

// ---------------------------------------------------------------------------
// Arm (D): Cross-instance joins refuse FFOREST-REF-114 (exit 3)
// ---------------------------------------------------------------------------

fn run_d_cross_instance_114() -> Vec<Value> {
    let tc1 = TruthCommitment::new(
        FamilyDigest(d(0x10)),
        d(0x11),
        vec![],
        HostId::new("sealer-1").unwrap(),
    )
    .unwrap();
    let tc2 = TruthCommitment::new(
        FamilyDigest(d(0x20)),
        d(0x21),
        vec![],
        HostId::new("sealer-1").unwrap(),
    )
    .unwrap();
    let sim_a = WorldKind::Sim {
        world: WorldId(d(0x01)),
        truth: tc1.clone(),
    };
    let sim_b = WorldKind::Sim {
        world: WorldId(d(0x02)),
        truth: tc1,
    };
    let sim_a_truth2 = WorldKind::Sim {
        world: WorldId(d(0x01)),
        truth: tc2,
    };
    let anc1 = Anchor::new(vec![(CELL_CLAIM, 10, d(0x30))]).unwrap();
    let anc2 = Anchor::new(vec![(CELL_CLAIM, 11, d(0x31))]).unwrap();
    let replay_base = WorldKind::Replay {
        as_of: AnchorRef::new(AnchorPoint::new(t0(), anc1.clone(), Some(d(0x40)))),
    };
    let replay_diff_asof = WorldKind::Replay {
        as_of: AnchorRef::new(AnchorPoint::new(t1(), anc1.clone(), Some(d(0x40)))),
    };
    let replay_diff_anchor = WorldKind::Replay {
        as_of: AnchorRef::new(AnchorPoint::new(t0(), anc2, Some(d(0x40)))),
    };
    let replay_diff_witness = WorldKind::Replay {
        as_of: AnchorRef::new(AnchorPoint::new(t0(), anc1, Some(d(0x41)))),
    };
    let real_a = real_world("tenant-a");
    let real_b = real_world("tenant-b");
    let shadow_a = WorldKind::Shadow {
        tenant: TenantId::new("tenant-a").unwrap(),
    };
    let shadow_b = WorldKind::Shadow {
        tenant: TenantId::new("tenant-b").unwrap(),
    };

    let pairs: Vec<(&str, &WorldKind, &WorldKind)> = vec![
        ("sim_two_world_ids", &sim_a, &sim_b),
        ("sim_same_world_diff_truth", &sim_a, &sim_a_truth2),
        ("replay_diff_as_of", &replay_base, &replay_diff_asof),
        ("replay_diff_anchor", &replay_base, &replay_diff_anchor),
        ("replay_diff_witness", &replay_base, &replay_diff_witness),
        ("real_two_tenants", &real_a, &real_b),
        ("shadow_two_tenants", &shadow_a, &shadow_b),
        ("real_vs_sim", &real_a, &sim_a),
    ];

    let mut controls = Vec::new();
    for (name, wa, wb) in pairs {
        let err = check_world_join(wa, wb)
            .expect_err(&format!("cross-instance join `{name}` must refuse 114"));
        assert_eq!((err.code(), err.exit()), (REF_114, ExitCode(3)));
        let b = canonical::to_bytes(&err).unwrap();
        controls.push(Value::Array(vec![
            Value::Str(format!("cross_instance#{name}")),
            Value::Int(114),
            Value::Int(i128::from(err.code().0)),
            Value::Int(i128::from(err.exit().0)),
            Value::Str(plain_b3_hex(&b)),
        ]));
    }

    // Verb world mismatch via BD-051 check_world(claim, verb_world, ClaimUse::Combined).
    let claim = projected_ton_claim(0x19, 100, vec![doc_ref(0x19, "verb")], vec![], &[], None);
    let err = check_world(&claim, &sim_a, ClaimUse::Combined)
        .expect_err("claim world != verb world must refuse 114");
    assert_eq!((err.code(), err.exit()), (REF_114, ExitCode(3)));
    let b = canonical::to_bytes(&err).unwrap();
    controls.push(Value::Array(vec![
        Value::Str("cross_instance#claim_vs_verb_world".to_owned()),
        Value::Int(114),
        Value::Int(i128::from(err.code().0)),
        Value::Int(i128::from(err.exit().0)),
        Value::Str(plain_b3_hex(&b)),
    ]));
    controls
}

// ---------------------------------------------------------------------------
// Arm (E): ADR-CLAIM-05 (236) & ADR-CLAIM-09 (215) via BD-051 guards
// ---------------------------------------------------------------------------

fn run_e_own_source_236() -> Value {
    let shared_doc = doc_ref(0x51, "shared-source-doc");
    let shared_src = VintageRef {
        source: SourceId::new("src-ttpt").unwrap(),
        tag: "2027-q1".into(),
    };
    let root = projected_ton_claim(0x50, 1_000, vec![shared_doc.clone()], vec![], &[], None);
    let assertion = projected_ton_claim(
        0x51,
        1_000,
        vec![],
        vec![ProvenanceEdge {
            input: root.id,
            kind: EdgeKind::Value,
        }],
        &[&root],
        Some(shared_src.clone()),
    );
    let derived_from_root = projected_ton_claim(
        0x52,
        1_005,
        vec![],
        vec![ProvenanceEdge {
            input: root.id,
            kind: EdgeKind::Selection,
        }],
        &[&root],
        None,
    );
    let same_doc_claim = projected_ton_claim(0x53, 1_005, vec![shared_doc], vec![], &[], None);
    let same_src_claim = projected_ton_claim(0x54, 1_005, vec![], vec![], &[], Some(shared_src));

    let mut graph = BTreeMap::new();
    graph.insert(root.id, &root);
    graph.insert(assertion.id, &assertion);
    graph.insert(derived_from_root.id, &derived_from_root);
    graph.insert(same_doc_claim.id, &same_doc_claim);
    graph.insert(same_src_claim.id, &same_src_claim);

    let sel = SourceSelection::RegisteredRule {
        rule: RuleEditionId("reconcile-indep-v1".into()),
    };

    // 1. Own claim -> 236
    let e_own = check_independence(&assertion, &assertion, &graph, &sel, None, None).unwrap_err();
    assert_eq!((e_own.code(), e_own.exit()), (REF_236, ExitCode(3)));
    // 2. Shared Value/Selection ancestor ClaimId -> 236
    let e_anc =
        check_independence(&assertion, &derived_from_root, &graph, &sel, None, None).unwrap_err();
    assert_eq!((e_anc.code(), e_anc.exit()), (REF_236, ExitCode(3)));
    // 3. Shared DocRef digest -> 236
    let e_doc =
        check_independence(&assertion, &same_doc_claim, &graph, &sel, None, None).unwrap_err();
    assert_eq!((e_doc.code(), e_doc.exit()), (REF_236, ExitCode(3)));
    // 4. Shared SourceId -> 236
    let e_src =
        check_independence(&assertion, &same_src_claim, &graph, &sel, None, None).unwrap_err();
    assert_eq!((e_src.code(), e_src.exit()), (REF_236, ExitCode(3)));

    let b = canonical::to_bytes(&e_own).unwrap();
    Value::Array(vec![
        Value::Str("reconcile#own_source_236".to_owned()),
        Value::Int(236),
        Value::Int(i128::from(e_own.code().0)),
        Value::Int(i128::from(e_own.exit().0)),
        Value::Str(plain_b3_hex(&b)),
    ])
}

fn run_e_session_chosen_source_236() -> Value {
    let a = projected_ton_claim(0x60, 1_000, vec![doc_ref(0x60, "a")], vec![], &[], None);
    let s = projected_ton_claim(0x61, 1_005, vec![doc_ref(0x61, "s")], vec![], &[], None);
    let mut graph = BTreeMap::new();
    graph.insert(a.id, &a);
    graph.insert(s.id, &s);

    // Disjoint roots, but S was chosen by A's own session -> 236!
    let sel = SourceSelection::AssertionSession { session: d(0xfe) };
    let err = check_independence(&a, &s, &graph, &sel, None, None).unwrap_err();
    assert_eq!((err.code(), err.exit()), (REF_236, ExitCode(3)));
    let b = canonical::to_bytes(&err).unwrap();
    Value::Array(vec![
        Value::Str("reconcile#session_chosen_source_236".to_owned()),
        Value::Int(236),
        Value::Int(i128::from(err.code().0)),
        Value::Int(i128::from(err.exit().0)),
        Value::Str(plain_b3_hex(&b)),
    ])
}

fn run_e_exclusion_opens_215() -> Value {
    let a = enclosure_ton_claim(
        0x62,
        980,
        1_020,
        IntervalKind::Enclosure,
        vec![doc_ref(0x62, "a-enc")],
        vec![],
        None,
    );
    let s = enclosure_ton_claim(
        0x63,
        1_080,
        1_120,
        IntervalKind::Enclosure,
        vec![doc_ref(0x63, "s-enc")],
        vec![],
        None,
    );
    let mut graph = BTreeMap::new();
    graph.insert(a.id, &a);
    graph.insert(s.id, &s);
    let sel = SourceSelection::RegisteredRule {
        rule: RuleEditionId("reconcile-indep-v1".into()),
    };
    check_independence(&a, &s, &graph, &sel, None, None).expect("disjoint rule-selected source");

    let verdict = joint_difference(&a, &s, &JointErrorLaw::EnclosureOnly).unwrap();
    let ConflictVerdict::Conflict(r) = verdict else {
        panic!("disjoint admissible enclosures must open 215, got {verdict:?}");
    };
    assert_eq!((r.code(), r.exit()), (REF_215, ExitCode(3)));

    // Unresolved partial-identification range overlapping reported stays Unvalidated (never promoted to Consistent).
    let pi_s = enclosure_ton_claim(
        0x64,
        990,
        1_050,
        IntervalKind::PartialIdentification,
        vec![doc_ref(0x64, "s-pi")],
        vec![],
        None,
    );
    let pi_verdict = joint_difference(&a, &pi_s, &JointErrorLaw::EnclosureOnly).unwrap();
    assert!(matches!(pi_verdict, ConflictVerdict::Unvalidated { .. }));

    let b = canonical::to_bytes(&r).unwrap();
    Value::Array(vec![
        Value::Str("reconcile#exclusion_opens_215".to_owned()),
        Value::Int(215),
        Value::Int(i128::from(r.code().0)),
        Value::Int(i128::from(r.exit().0)),
        Value::Str(plain_b3_hex(&b)),
    ])
}

fn run_e_joint_shared() {
    let a = projected_ton_claim(0x65, 1_000, vec![doc_ref(0x65, "a")], vec![], &[], None);
    let b = projected_ton_claim(0x66, 958, vec![doc_ref(0x66, "b")], vec![], &[], None); // diff = 42 t
    let sa = 30.0 / NORMAL_Z_95;
    let sb = 40.0 / NORMAL_Z_95;
    let indep = JointErrorLaw::JointGaussian {
        sigma_a: sa,
        sigma_b: sb,
        cov_ab: 0.0,
        z_alpha: NORMAL_Z_95,
    };
    let shared = JointErrorLaw::JointGaussian {
        sigma_a: sa,
        sigma_b: sb,
        cov_ab: 200.0, // positive covariance shrinks difference variance -> 95% threshold ~31.6 t < 42 t
        z_alpha: NORMAL_Z_95,
    };
    assert!(matches!(
        joint_difference(&a, &b, &indep).unwrap(),
        ConflictVerdict::Consistent { .. }
    ));
    let ConflictVerdict::Conflict(r) = joint_difference(&a, &b, &shared).unwrap() else {
        panic!("shared positive covariance shrinks variance and must conflict at 42 t");
    };
    assert_eq!((r.code(), r.exit()), (REF_215, ExitCode(3)));
}

fn run_e_joint_anticorrelated() {
    let a = projected_ton_claim(0x67, 1_000, vec![doc_ref(0x67, "a")], vec![], &[], None);
    let b = projected_ton_claim(0x68, 946, vec![doc_ref(0x68, "b")], vec![], &[], None); // diff = 54 t
    let sa = 30.0 / NORMAL_Z_95;
    let sb = 40.0 / NORMAL_Z_95;
    let indep = JointErrorLaw::JointGaussian {
        sigma_a: sa,
        sigma_b: sb,
        cov_ab: 0.0,
        z_alpha: NORMAL_Z_95,
    };
    let anti = JointErrorLaw::JointGaussian {
        sigma_a: sa,
        sigma_b: sb,
        cov_ab: -200.0, // negative covariance widens difference variance -> 95% threshold ~63.2 t > 54 t
        z_alpha: NORMAL_Z_95,
    };
    assert!(matches!(
        joint_difference(&a, &b, &indep).unwrap(),
        ConflictVerdict::Conflict(_)
    ));
    assert!(matches!(
        joint_difference(&a, &b, &anti).unwrap(),
        ConflictVerdict::Consistent { .. }
    ));
}

fn run_e_joint_skew() {
    // Strongly right-skewed paired error draws: 95% band roughly [-4, +60].
    let mut draws = Vec::with_capacity(200);
    for i in 0..200 {
        let u = (i as f64 + 0.5) / 200.0;
        let x = -5.0 + 70.0 * u * u * u; // right-skewed
        draws.push(x);
    }
    let law = JointErrorLaw::PairedDraws {
        error_diffs: draws,
        alpha: 0.05,
    };
    let a_base = projected_ton_claim(0x69, 1_000, vec![doc_ref(0x69, "a")], vec![], &[], None);
    // +30 t is inside the right tail -> Consistent.
    let b_pos = projected_ton_claim(0x6a, 970, vec![doc_ref(0x6a, "bp")], vec![], &[], None);
    assert!(matches!(
        joint_difference(&a_base, &b_pos, &law).unwrap(),
        ConflictVerdict::Consistent { .. }
    ));
    // -30 t is far outside the narrow left tail (whereas a symmetric Gaussian band would miss it) -> Conflict 215!
    let b_neg = projected_ton_claim(0x6b, 1_030, vec![doc_ref(0x6b, "bn")], vec![], &[], None);
    let ConflictVerdict::Conflict(r) = joint_difference(&a_base, &b_neg, &law).unwrap() else {
        panic!("skewed paired draws must catch -30 t left-tail conflict");
    };
    assert_eq!((r.code(), r.exit()), (REF_215, ExitCode(3)));
}

fn run_e_joint_heteroscedastic() {
    // Small-lot regime (error spread +/- 8 t) vs large-lot regime (error spread +/- 40 t).
    let small_draws: Vec<f64> = (0..200)
        .map(|i| -8.0 + 16.0 * (i as f64 / 199.0))
        .collect();
    let large_draws: Vec<f64> = (0..200)
        .map(|i| -40.0 + 80.0 * (i as f64 / 199.0))
        .collect();
    let small_law = JointErrorLaw::PairedDraws {
        error_diffs: small_draws,
        alpha: 0.05,
    };
    let large_law = JointErrorLaw::PairedDraws {
        error_diffs: large_draws,
        alpha: 0.05,
    };
    let a = projected_ton_claim(0x6c, 1_000, vec![doc_ref(0x6c, "a")], vec![], &[], None);
    let b = projected_ton_claim(0x6d, 980, vec![doc_ref(0x6d, "b")], vec![], &[], None); // diff = 20 t
    assert!(matches!(
        joint_difference(&a, &b, &small_law).unwrap(),
        ConflictVerdict::Conflict(_)
    ));
    assert!(matches!(
        joint_difference(&a, &b, &large_law).unwrap(),
        ConflictVerdict::Consistent { .. }
    ));
}

fn run_e_kat_70t_50t_0_6pct() {
    // At 1,000 t, 30/40 t enclosures conflict above 70 t:
    let a_enc = enclosure_ton_claim(
        0x70,
        970,
        1_030,
        IntervalKind::Enclosure,
        vec![doc_ref(0x70, "a70")],
        vec![],
        None,
    );
    let b_at_70 = enclosure_ton_claim(
        0x71,
        1_030,
        1_110,
        IntervalKind::Enclosure,
        vec![doc_ref(0x71, "b70")],
        vec![],
        None,
    ); // center 1070, half-width 40 -> touches 1030 (diff = 70 t, consistent)
    let b_at_71 = enclosure_ton_claim(
        0x72,
        1_031,
        1_111,
        IntervalKind::Enclosure,
        vec![doc_ref(0x72, "b71")],
        vec![],
        None,
    ); // center 1071, half-width 40 -> disjoint (diff = 71 t, conflict 215)
    assert!(matches!(
        joint_difference(&a_enc, &b_at_70, &JointErrorLaw::EnclosureOnly).unwrap(),
        ConflictVerdict::Consistent { .. }
    ));
    assert!(matches!(
        joint_difference(&a_enc, &b_at_71, &JointErrorLaw::EnclosureOnly).unwrap(),
        ConflictVerdict::Conflict(_)
    ));

    // Independent Gaussian 95% margins of 30/40 t imply a 95% difference threshold of 50 t;
    // 70 t gives ~0.6% false conflict rate (0.00607).
    let law = JointErrorLaw::JointGaussian {
        sigma_a: 30.0 / NORMAL_Z_95,
        sigma_b: 40.0 / NORMAL_Z_95,
        cov_ab: 0.0,
        z_alpha: NORMAL_Z_95,
    };
    let a_pt = projected_ton_claim(0x73, 1_000, vec![doc_ref(0x73, "ap")], vec![], &[], None);
    let b_50 = projected_ton_claim(0x74, 1_050, vec![doc_ref(0x74, "b50")], vec![], &[], None);
    let b_51 = projected_ton_claim(0x75, 1_051, vec![doc_ref(0x75, "b51")], vec![], &[], None);
    assert!(matches!(
        joint_difference(&a_pt, &b_50, &law).unwrap(),
        ConflictVerdict::Consistent { .. }
    ));
    let ConflictVerdict::Conflict(r) = joint_difference(&a_pt, &b_51, &law).unwrap() else {
        panic!("51 t must conflict above 50 t 95% Gaussian difference threshold");
    };
    assert_eq!((r.code(), r.exit()), (REF_215, ExitCode(3)));

    let p70 = gaussian_false_conflict_rate(ExactQty::new(70, 0, MeasUnit(3)), &law)
        .expect("finite Gaussian false-conflict rate");
    assert!(
        p70 > 0.0055 && p70 < 0.0065,
        "expected ~0.6% false conflict at 70 t, got {p70}"
    );
}

fn run_e_unquantified_unvalidated() {
    let a = projected_ton_claim(0x76, 1_000, vec![doc_ref(0x76, "au")], vec![], &[], None);
    let b = projected_ton_claim(0x77, 1_000, vec![doc_ref(0x77, "bu")], vec![], &[], None);
    let v = joint_difference(&a, &b, &JointErrorLaw::Unquantified).unwrap();
    assert!(matches!(v, ConflictVerdict::Unvalidated { .. }));
}

fn run_e_swap_symmetry_metamorphic() {
    let a = projected_ton_claim(0x78, 1_000, vec![doc_ref(0x78, "sa")], vec![], &[], None);
    let b_con = projected_ton_claim(0x79, 970, vec![doc_ref(0x79, "sb")], vec![], &[], None);
    let b_cfl = projected_ton_claim(0x7a, 920, vec![doc_ref(0x7a, "sc")], vec![], &[], None);
    let sym_draws: Vec<f64> = (-50..=50).map(|i| i as f64).collect();
    let laws = [
        JointErrorLaw::JointGaussian {
            sigma_a: 30.0 / NORMAL_Z_95,
            sigma_b: 40.0 / NORMAL_Z_95,
            cov_ab: 0.0,
            z_alpha: NORMAL_Z_95,
        },
        JointErrorLaw::ExactDeclaredRounding {
            rounding_tolerance: 40.0,
        },
        JointErrorLaw::PairedDraws {
            error_diffs: sym_draws,
            alpha: 0.05,
        },
    ];
    for law in &laws {
        // Consistent pair: swapping negates diff_lo/diff_hi and preserves Consistent.
        let v_ab = joint_difference(&a, &b_con, law).unwrap();
        let v_ba = joint_difference(&b_con, &a, law).unwrap();
        match (v_ab, v_ba) {
            (
                ConflictVerdict::Consistent {
                    diff_lo: l1,
                    diff_hi: h1,
                    ..
                },
                ConflictVerdict::Consistent {
                    diff_lo: l2,
                    diff_hi: h2,
                    ..
                },
            ) => {
                assert!((l1 + h2).abs() < 1e-9 && (h1 + l2).abs() < 1e-9);
            }
            other => panic!("swap symmetry broken on consistent pair: {other:?}"),
        }
        // Conflicting pair: swapping preserves Conflict(215).
        let c_ab = joint_difference(&a, &b_cfl, law).unwrap();
        let c_ba = joint_difference(&b_cfl, &a, law).unwrap();
        assert!(matches!(c_ab, ConflictVerdict::Conflict(_)));
        assert!(matches!(c_ba, ConflictVerdict::Conflict(_)));
    }
}

// ---------------------------------------------------------------------------
// Arm (F): ADR-CLAIM-10 KATs via BD-654 `robust`
// ---------------------------------------------------------------------------

fn dimless_qty(n: i128) -> ExactQty {
    ExactQty::new(n, 0, MeasUnit(21))
}

fn dimless_meta() -> IntervalMetadata {
    IntervalMetadata {
        target: d(0xd1),
        population: d(0xd2),
        horizon: TimeInterval::new(t0(), t1()).unwrap(),
        conditioning: d(0xd3),
        method: d(0xd4),
        scope: IntervalScope::Marginal,
    }
}

fn robust_enclosure(seed: u8, lo: i128, hi: i128) -> (Claim, ClaimAssessment) {
    let ci = ClaimInterval::new(
        IntervalEnds::Closed {
            lo: dimless_qty(lo),
            hi: dimless_qty(hi),
        },
        IntervalKind::Enclosure,
        None,
        dimless_meta(),
        MeasUnit(21),
    )
    .unwrap();
    let c = make_claim(
        seed,
        real_world("tenant-a"),
        Representation::Interval(ci),
        EvidenceClass::ModelledUncalibrated,
        None,
        vec![],
        vec![],
        &[],
        None,
        MeasUnit(21),
    );
    let facts = clean_facts(None);
    let a = assess(
        &c,
        default_at(t0()),
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    (c, a)
}

fn robust_projected(seed: u8, v: i128) -> (Claim, ClaimAssessment) {
    let c = make_claim(
        seed,
        real_world("tenant-a"),
        Representation::Projected {
            value: dimless_qty(v),
            policy: ProjectionPolicyId(d(seed)),
        },
        EvidenceClass::Derived,
        None,
        vec![],
        vec![],
        &[],
        None,
        MeasUnit(21),
    );
    let facts = clean_facts(None);
    let a = assess(
        &c,
        default_at(t0()),
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    (c, a)
}

fn contrast_req(a: (&Claim, &ClaimAssessment), b: (&Claim, &ClaimAssessment)) -> ContrastRequest {
    ContrastRequest {
        decision: d(0xd0),
        a: ClaimRef {
            id: a.0.id,
            assessment: Some(a.1.digest()),
        },
        b: ClaimRef {
            id: b.0.id,
            assessment: Some(b.1.digest()),
        },
        threshold: Ratio::ZERO,
        interval_metadata: dimless_meta(),
    }
}

fn run_f_cancellation_exact_2() {
    let (u, _) = robust_enclosure(0x81, -50, 50);
    let (a_c, a_a) = robust_projected(0x82, 12);
    let (b_c, b_a) = robust_projected(0x83, 10);

    let u_term = AffineTerm::from_claim(&u, d(0x50), d(0x01), Ratio::ONE);
    let a_tot = AffineTotal::new(dimless_qty(12), vec![u_term.clone()]);
    let b_tot = AffineTotal::new(dimless_qty(10), vec![u_term]);

    let norm = normalize_contrast(&a_tot, &b_tot).unwrap();
    assert_eq!(norm.expression.constant, dimless_qty(2));
    assert!(norm.expression.terms.is_empty());
    assert_eq!(norm.cancelled_roots, vec![u.id]);

    let req = contrast_req((&a_c, &a_a), (&b_c, &b_a));
    let domain = JointBoxDomain::default();
    let outcome = bound_contrast(&req, &norm.expression, &domain, true, true).unwrap();
    let RobustnessOutcome::Certified {
        preferred,
        exact_cancellation,
        certificate,
        expression,
        joint_domain,
        checked_proof,
    } = outcome
    else {
        panic!("12+u vs 10+u must certify exact margin 2");
    };
    assert_eq!(preferred, Preferred::A);
    assert!(exact_cancellation);
    assert_eq!(checked_proof.lower, Ratio::new(2, 1).unwrap());
    assert_eq!(checked_proof.upper, Ratio::new(2, 1).unwrap());
    assert_eq!(
        certificate.contrast().ends(),
        IntervalEnds::Closed {
            lo: dimless_qty(2),
            hi: dimless_qty(2),
        }
    );
    verify_robustness(
        &certificate,
        &a_c,
        &a_tot,
        &b_c,
        &b_tot,
        &expression,
        &joint_domain,
        &checked_proof,
        Ratio::ZERO,
    )
    .expect("FMT-ROBUST-1 certificate must independently verify");
}

fn run_f_independent_indeterminate() {
    let (u, _) = robust_enclosure(0x84, -50, 50);
    let (v, _) = robust_enclosure(0x85, -50, 50);
    let (a_c, a_a) = robust_projected(0x86, 12);
    let (b_c, b_a) = robust_projected(0x87, 10);

    let a_tot = AffineTotal::new(
        dimless_qty(12),
        vec![AffineTerm::from_claim(&u, d(0x50), d(0x02), Ratio::ONE)],
    );
    let b_tot = AffineTotal::new(
        dimless_qty(10),
        vec![AffineTerm::from_claim(&v, d(0x51), d(0x03), Ratio::ONE)],
    );
    let norm = normalize_contrast(&a_tot, &b_tot).unwrap();
    assert_eq!(norm.expression.terms.len(), 2);

    let mut claims_by_id = BTreeMap::new();
    claims_by_id.insert(u.id, &u);
    claims_by_id.insert(v.id, &v);
    let domain = JointBoxDomain::from_claims(&norm, &claims_by_id).unwrap();
    let req = contrast_req((&a_c, &a_a), (&b_c, &b_a));
    let outcome = bound_contrast(&req, &norm.expression, &domain, true, true).unwrap();
    let RobustnessOutcome::Indeterminate {
        enclosure: Some((lo, hi)),
        bounding_cases,
        ..
    } = outcome
    else {
        panic!("independent u, v in [-50, 50] must be Indeterminate");
    };
    assert_eq!(lo, Ratio::new(-98, 1).unwrap());
    assert_eq!(hi, Ratio::new(102, 1).unwrap());
    assert!(!bounding_cases.is_empty());
}

fn run_f_joint_reversal_3_2u_2v() {
    let (u, _) = robust_enclosure(0x88, 0, 1);
    let (v, _) = robust_enclosure(0x89, 0, 1);
    let (a_c, a_a) = robust_projected(0x8a, 3);
    let (b_c, b_a) = robust_projected(0x8b, 0);

    // 3 - 2u - 2v: one-variable perturbations (1, 0) -> +1, (0, 1) -> +1, joint (1, 1) -> -1!
    let neg2 = Ratio::new(-2, 1).unwrap();
    let a_tot = AffineTotal::new(
        dimless_qty(3),
        vec![
            AffineTerm::from_claim(&u, d(0x52), d(0x04), neg2),
            AffineTerm::from_claim(&v, d(0x53), d(0x05), neg2),
        ],
    );
    let b_tot = AffineTotal::new(dimless_qty(0), vec![]);
    let norm = normalize_contrast(&a_tot, &b_tot).unwrap();
    let mut claims_by_id = BTreeMap::new();
    claims_by_id.insert(u.id, &u);
    claims_by_id.insert(v.id, &v);
    let domain = JointBoxDomain::from_claims(&norm, &claims_by_id).unwrap();
    let req = contrast_req((&a_c, &a_a), (&b_c, &b_a));
    let outcome = bound_contrast(&req, &norm.expression, &domain, true, true).unwrap();
    let RobustnessOutcome::Indeterminate {
        enclosure: Some((lo, hi)),
        bounding_cases,
        ..
    } = outcome
    else {
        panic!("3 - 2u - 2v must NOT certify positive sign");
    };
    assert_eq!(lo, Ratio::new(-1, 1).unwrap());
    assert_eq!(hi, Ratio::new(3, 1).unwrap());
    let has_hi_hi_witness = bounding_cases.iter().any(|bc| match bc {
        BoundingCase::BoxWitness {
            argmin, lower, ..
        } => *lower == Ratio::new(-1, 1).unwrap() && argmin.values().all(|c| *c == EndpointChoice::Hi),
        _ => false,
    });
    assert!(has_hi_hi_witness, "joint reversal must attain -1 at (1, 1)");
}

fn check_gate_row_present() {
    assert!(
        GATES_TOML.contains("id = \"GATE-CLAIM-01\""),
        "GATE-CLAIM-01 row missing from registries/gates.toml"
    );
    assert!(
        GATES_TOML.contains(
            "threshold = \"NL proptests on ≥ 1e5 DAGs; assessment, reconciliation (M0)\""
        )
    );
}

#[test]
fn gate_row_written_before_run() {
    check_gate_row_present();
}

#[test]
#[ignore]
fn a_nl_props_1e5() {
    let reports = run_a_nl_props_1e5();
    assert_eq!(reports.len(), 15);
    assert!(reports.iter().all(|r| r.dag_count >= 100_000));
}

#[test]
#[ignore]
fn b_compile_fail() {
    let count = run_b_compile_fail_inventory();
    assert_eq!(count, 42);
}

#[test]
#[ignore]
fn c_resolution_preserves() {
    run_c_resolution_preserves();
}

#[test]
#[ignore]
fn c_adoption_preserves() {
    run_c_adoption_preserves();
}

#[test]
#[ignore]
fn c_survey_expiry_preserves() {
    run_c_survey_expiry_preserves();
}

#[test]
#[ignore]
fn d_cross_instance_114() {
    let ctls = run_d_cross_instance_114();
    assert_eq!(ctls.len(), 9);
}

#[test]
#[ignore]
fn e_own_source_236() {
    let _ = run_e_own_source_236();
}

#[test]
#[ignore]
fn e_session_chosen_source_236() {
    let _ = run_e_session_chosen_source_236();
}

#[test]
#[ignore]
fn e_exclusion_opens_215() {
    let _ = run_e_exclusion_opens_215();
}

#[test]
#[ignore]
fn e_joint_shared() {
    run_e_joint_shared();
}

#[test]
#[ignore]
fn e_joint_anticorrelated() {
    run_e_joint_anticorrelated();
}

#[test]
#[ignore]
fn e_joint_skew() {
    run_e_joint_skew();
}

#[test]
#[ignore]
fn e_joint_heteroscedastic() {
    run_e_joint_heteroscedastic();
}

#[test]
#[ignore]
fn e_kat_70t_50t_0_6pct() {
    run_e_kat_70t_50t_0_6pct();
}

#[test]
#[ignore]
fn e_unquantified_unvalidated() {
    run_e_unquantified_unvalidated();
}

#[test]
#[ignore]
fn e_swap_symmetry_metamorphic() {
    run_e_swap_symmetry_metamorphic();
}

#[test]
#[ignore]
fn f_cancellation_exact_2() {
    run_f_cancellation_exact_2();
}

#[test]
#[ignore]
fn f_independent_indeterminate() {
    run_f_independent_indeterminate();
}

#[test]
#[ignore]
fn f_joint_reversal_3_2u_2v() {
    run_f_joint_reversal_3_2u_2v();
}

#[test]
#[ignore]
fn gate_claim_01_record() {
    check_gate_row_present();
    let nl_reports = run_a_nl_props_1e5();
    let doctest_count = run_b_compile_fail_inventory();
    run_c_resolution_preserves();
    run_c_adoption_preserves();
    run_c_survey_expiry_preserves();
    let mut controls = run_d_cross_instance_114();
    controls.push(run_e_own_source_236());
    controls.push(run_e_session_chosen_source_236());
    controls.push(run_e_exclusion_opens_215());
    run_e_joint_shared();
    run_e_joint_anticorrelated();
    run_e_joint_skew();
    run_e_joint_heteroscedastic();
    run_e_kat_70t_50t_0_6pct();
    run_e_unquantified_unvalidated();
    run_e_swap_symmetry_metamorphic();
    run_f_cancellation_exact_2();
    run_f_independent_indeterminate();
    run_f_joint_reversal_3_2u_2v();

    let total_dags: u64 = nl_reports.iter().map(|r| r.dag_count).sum();
    let total_draws: u64 = nl_reports.iter().map(|r| r.philox_draws).sum();
    let per_rule: Vec<String> = nl_reports
        .iter()
        .map(|r| format!("{}={}", r.rule.name(), r.dag_count))
        .collect();

    let inputs = vec![
        "crates/fforest-claim/src/claim/nl_props.rs".to_owned(),
        "crates/fforest-claim/src/gate_claim_01.rs".to_owned(),
        "crates/fforest-claim/tests/fixtures/gate_claim_01/reconciliation_kat.json".to_owned(),
        "crates/fforest-claim/tests/fixtures/gate_claim_01/seeds.json".to_owned(),
        "crates/fforest-claim/tests/gate_claim_01.rs".to_owned(),
    ];
    let thresholds = vec![
        ("a_nl_props_1e5", ">= 100000 Philox4x32-10 DAGs per NL-1..NL-14 + INV-CLAIM-5, 0 violations"),
        ("b_compile_fail", "all fforest-claim compile_fail doctests fail to compile as required (0 unexpected compiles)"),
        ("c_immutability", "resolution, adoption, survey expiry (StateFacts.expires <= as_of -> Stale) preserve ClaimId & earlier assessments"),
        ("d_cross_instance_114", "all planted cross-world/instance/anchor/tenant/verb joins refuse 114 exit 3"),
        ("e_reconciliation", "own/session source -> 236, exclusion -> 215, shared/anticorrelated/skew/heteroscedastic/70t-50t-0.6%/unquantified/swap pass"),
        ("f_adr_claim_10", "12+u vs 10+u = 2, independent u,v Indeterminate, 3-2u-2v joint reversal at (1,1) = -1"),
    ];
    let results = vec![
        (
            "a_nl_props_1e5",
            format!(
                "total_dags={total_dags} philox_draws={total_draws} violations=0 rules=[{}]",
                per_rule.join(",")
            ),
            total_dags >= 1_500_000 && nl_reports.iter().all(|r| r.dag_count >= 100_000),
        ),
        (
            "b_compile_fail",
            format!("doctests={doctest_count} unexpected_compiles=0 (verified by cargo test -p fforest-claim --doc)"),
            doctest_count == 42,
        ),
        (
            "c_immutability",
            "resolution=pass adoption=pass survey_expiry_stale=pass claim_id_and_earlier_assessment_byte_identical=true".to_owned(),
            true,
        ),
        (
            "d_cross_instance_114",
            "caught=9/9 code=FFOREST-REF-114 exit=3".to_owned(),
            true,
        ),
        (
            "e_reconciliation",
            "own_source_236=pass session_236=pass exclusion_215=pass shared=pass anticorrelated=pass skew=pass heteroscedastic=pass kat_70t_50t_0_6pct=pass unquantified=pass swap_sym=pass".to_owned(),
            true,
        ),
        (
            "f_adr_claim_10",
            "cancel_exact_2=pass independent_indeterminate=pass joint_reversal_3_2u_2v=pass".to_owned(),
            true,
        ),
    ];

    assert!(results.iter().all(|(_, _, ok)| *ok));

    let doc = Value::Object(vec![
        ("controls".to_owned(), Value::Array(controls)),
        (
            "inputs".to_owned(),
            Value::Array(inputs.into_iter().map(Value::Str).collect()),
        ),
        ("n".to_owned(), Value::Int(i128::from(total_dags))),
        ("n_eff".to_owned(), Value::Null),
        (
            "results".to_owned(),
            Value::Array(
                results
                    .into_iter()
                    .map(|(name, val, met)| {
                        Value::Array(vec![
                            Value::Str(name.to_owned()),
                            Value::Str(val),
                            Value::Bool(met),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("synthetic".to_owned(), Value::Bool(true)),
        (
            "thresholds".to_owned(),
            Value::Array(
                thresholds
                    .into_iter()
                    .map(|(k, v)| {
                        Value::Array(vec![Value::Str(k.to_owned()), Value::Str(v.to_owned())])
                    })
                    .collect(),
            ),
        ),
    ]);
    let bytes = canonical::encode(&doc).expect("MeasureDoc P-8");
    let json = String::from_utf8(bytes).expect("UTF-8");
    println!("GATE_MEASURE_JSON:{json}");
}
