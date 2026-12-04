//! Public-boundary integration harness for GATE-CLAIM-01 (M0, BD-055, §7.6).
//!
//! Verifies all public-API arms (survey expiry, cross-instance 114, ADR-CLAIM-05/09
//! reconciliation via BD-051 guards, ADR-CLAIM-10 via BD-654 `robust`, and gate row
//! presence) from outside `fforest-claim`. The `#[cfg(test)]` 1.5M-DAG `nl_props`
//! generator and `#[cfg(test)]` verified-act/calibration M0 immutability arms run
//! alongside in `fforest_claim::gate_claim_01`.

use std::collections::BTreeMap;

use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use fforest_claim::claim::codec::encode_v2;
use fforest_claim::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::state::{AbsenceClass, KnowledgeState};
use fforest_claim::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::derive::check_world_join;
use fforest_claim::guards::read::{
    ClaimUse, ConflictVerdict, JointErrorLaw, NORMAL_Z_95, SourceSelection, check_independence,
    check_world, gaussian_false_conflict_rate, joint_difference,
};
use fforest_claim::measurand::MeasurandFamily;
use fforest_claim::robust::{
    AffineTerm, AffineTotal, BoundingCase, ContrastRequest, EndpointChoice, JointBoxDomain,
    Preferred, RobustnessOutcome, bound_contrast, normalize_contrast, verify_robustness,
};
use fforest_core::authz::Label;
use fforest_core::canonical;
use fforest_core::data_contract::{LicenceTier, RowState};
use fforest_core::ids::{
    Anchor, BaselineId, CELL_CLAIM, ClaimRef, Digest32, DocRef, FamilyDigest, HostId, LandbaseId,
    MethodEditionId, PolicyDigest, Principal, ProjectionPolicyId, Sha256, StandId, SubjectRef,
    TenantId, TruthCommitment, Url, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{ExitCode, REF_114, REF_215, REF_236};
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    BasisSet, BasisTag, ExactQty, Interval, MeasUnit, MeasurandId, QtySpec, QuantityKind, Ratio,
    RuleEditionId, ValidityBox,
};

const GATES_TOML: &str = include_str!("../../../registries/gates.toml");
const SEEDS_JSON: &[u8] = include_bytes!("fixtures/gate_claim_01/seeds.json");
const KAT_JSON: &[u8] = include_bytes!("fixtures/gate_claim_01/reconciliation_kat.json");

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}
fn t0() -> ForestTime {
    ForestTime::from_micros(1_735_689_600_000_000)
}
fn t1() -> ForestTime {
    ForestTime::from_micros(1_767_225_600_000_000)
}
fn real_a() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("tenant-a").unwrap(),
    }
}
fn doc_ref(byte: u8) -> DocRef {
    DocRef::ReferenceOnly {
        sha256: Sha256([byte; 32]),
        locator: Url::parse(&format!("urn:fixture:gate-claim-01:ext-{byte}")).unwrap(),
        licence: LicenceTier::T1PublicDomain,
    }
}

fn ton_claim(seed: u8, tons: i128, absence: Option<AbsenceClass>) -> Claim {
    let tb = TimeBounds::new(
        t0(),
        t0(),
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let bases: BasisSet = [BasisTag::Green].into();
    let measurand = MeasurandId {
        kind: QuantityKind::Mass,
        bases: bases.clone(),
        method: MethodEditionId("gate-claim-01-ext".into()),
    };
    let prov = ProvenanceNode::from_edges(vec![], d(seed), vec![], vec![doc_ref(seed)])
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world: real_a(),
        subject: SubjectRef(d(0x11)),
        measurand,
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: MeasUnit(3),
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
        repr: Representation::Projected {
            value: ExactQty::new(tons, 0, MeasUnit(3)),
            policy: ProjectionPolicyId(d(seed)),
        },
        epistemic: EpistemicStatus::KnownKnown,
        absence,
        uu: None,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance: prov,
        provenance_spill: None,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("gate-claim-01-ext").unwrap(),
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
    Claim::new(draft, &[], TransformCap::assertion(d(seed))).unwrap()
}

#[test]
fn gate_row_written_before_run() {
    assert!(GATES_TOML.contains("id = \"GATE-CLAIM-01\""));
    assert!(
        GATES_TOML.contains(
            "threshold = \"NL proptests on ≥ 1e5 DAGs; assessment, reconciliation (M0)\""
        )
    );
    let s = canonical::decode(SEEDS_JSON).expect("seeds.json P-8");
    assert_eq!(canonical::encode(&s).unwrap(), SEEDS_JSON);
    let k = canonical::decode(KAT_JSON).expect("reconciliation_kat.json P-8");
    assert_eq!(canonical::encode(&k).unwrap(), KAT_JSON);
}

#[test]
#[ignore]
fn public_api_boundary_arms_pass() {
    // 1. Survey expiry (B3D-WP-01a-71) via public assess() + explicit StateFacts.
    let t_exp = ForestTime::from_micros(1_750_000_000_000_000);
    let c_a2 = ton_claim(0x21, 0, Some(AbsenceClass::A2));
    let id0 = c_a2.id;
    let body0 = encode_v2(&c_a2).unwrap();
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
    let at_before = AssessAt {
        as_of: t_exp.checked_sub_micros(1).unwrap(),
        anchor: Anchor::new(vec![(CELL_CLAIM, 100, d(0xaa))]).unwrap(),
        policy: PolicyDigest(d(0xbb)),
    };
    let at_after = AssessAt {
        as_of: t_exp,
        anchor: Anchor::new(vec![(CELL_CLAIM, 100, d(0xaa))]).unwrap(),
        policy: PolicyDigest(d(0xbb)),
    };
    let a1 = assess(&c_a2, at_before.clone(), &[], &ev).unwrap();
    let a2 = assess(&c_a2, at_after, &[], &ev).unwrap();
    assert_ne!(a1.state(), KnowledgeState::Stale);
    assert_eq!(a2.state(), KnowledgeState::Stale);
    assert_eq!(c_a2.id, id0);
    assert_eq!(encode_v2(&c_a2).unwrap(), body0);
    assert_eq!(assess(&c_a2, at_before, &[], &ev).unwrap().p8_bytes(), a1.p8_bytes());

    // 2. Cross-instance 114 via public check_world_join and check_world.
    let tc = TruthCommitment::new(
        FamilyDigest(d(0x02)),
        d(0x03),
        vec![],
        HostId::new("sealer-1").unwrap(),
    )
    .unwrap();
    let sim = WorldKind::Sim {
        world: WorldId(d(0x01)),
        truth: tc,
    };
    assert_eq!(check_world_join(&real_a(), &sim).unwrap_err().code(), REF_114);
    assert_eq!(
        check_world(&c_a2, &sim, ClaimUse::Combined).unwrap_err().code(),
        REF_114
    );

    // 3. Reconciliation 236 & 215 + 70t/50t/0.6% KAT via public BD-051 guards.
    let ca = ton_claim(0x30, 1_000, None);
    let cb = ton_claim(0x31, 1_051, None);
    let mut graph = BTreeMap::new();
    graph.insert(ca.id, &ca);
    graph.insert(cb.id, &cb);
    let rule_sel = SourceSelection::RegisteredRule {
        rule: RuleEditionId("indep-v1".into()),
    };
    assert_eq!(
        check_independence(&ca, &ca, &graph, &rule_sel, None, None).unwrap_err().code(),
        REF_236
    );
    check_independence(&ca, &cb, &graph, &rule_sel, None, None).unwrap();
    let law = JointErrorLaw::JointGaussian {
        sigma_a: 30.0 / NORMAL_Z_95,
        sigma_b: 40.0 / NORMAL_Z_95,
        cov_ab: 0.0,
        z_alpha: NORMAL_Z_95,
    };
    let ConflictVerdict::Conflict(r215) = joint_difference(&ca, &cb, &law).unwrap() else {
        panic!("expected 215 conflict at 51 t > 50 t");
    };
    assert_eq!((r215.code(), r215.exit()), (REF_215, ExitCode(3)));
    let p70 = gaussian_false_conflict_rate(ExactQty::new(70, 0, MeasUnit(3)), &law).unwrap();
    assert!(p70 > 0.0055 && p70 < 0.0065);

    // 4. ADR-CLAIM-10 cancellation & joint reversal via public BD-654 robust API.
    let meta = IntervalMetadata {
        target: d(0xd1),
        population: d(0xd2),
        horizon: TimeInterval::new(t0(), t1()).unwrap(),
        conditioning: d(0xd3),
        method: d(0xd4),
        scope: IntervalScope::Marginal,
    };
    let mk_iv = |seed: u8, lo: i128, hi: i128| {
        let tb = TimeBounds::new(
            t0(),
            t0(),
            TimeEvidence {
                source: TimeSource::Publisher,
                receipt: None,
            },
        )
        .unwrap();
        let ci = ClaimInterval::new(
            IntervalEnds::Closed {
                lo: ExactQty::new(lo, 0, MeasUnit(21)),
                hi: ExactQty::new(hi, 0, MeasUnit(21)),
            },
            IntervalKind::Enclosure,
            None,
            meta.clone(),
            MeasUnit(21),
        )
        .unwrap();
        let prov = ProvenanceNode::from_edges(vec![], d(seed), vec![], vec![])
            .unwrap()
            .into_parts()
            .0;
        let draft = ClaimDraft {
            world: real_a(),
            subject: SubjectRef(d(0x11)),
            measurand: MeasurandId {
                kind: QuantityKind::Dimensionless,
                bases: BasisSet::new(),
                method: MethodEditionId("ext-robust".into()),
            },
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: MeasUnit(21),
                bases: BasisSet::new(),
                scale: Some(0),
            },
            support: Support {
                space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
                time: TemporalSupport::Instant(t0()),
                landbase: Some(LandbaseId(d(0x20))),
                cluster: None,
            },
            additivity: Additivity::Extensive { by: ExtBy::Area },
            repr: Representation::Interval(ci),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: None,
            validity: ValidityBox::new(vec![]).unwrap(),
            provenance: prov,
            provenance_spill: None,
            confidentiality: Label::public(),
            origin: Principal::Baseline {
                id: BaselineId::new("ext-robust").unwrap(),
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
        Claim::new(draft, &[], TransformCap::assertion(d(seed))).unwrap()
    };
    let u = mk_iv(0x90, 0, 1);
    let v = mk_iv(0x91, 0, 1);
    let q = |n: i128| ExactQty::new(n, 0, MeasUnit(21));
    let u_term = AffineTerm::from_claim(&u, d(0x50), d(0x01), Ratio::ONE);
    let a_tot_c = AffineTotal::new(q(12), vec![u_term.clone()]);
    let b_tot_c = AffineTotal::new(q(10), vec![u_term]);
    let norm_c = normalize_contrast(&a_tot_c, &b_tot_c).unwrap();
    let req = ContrastRequest {
        decision: d(0xd0),
        a: ClaimRef {
            id: ca.id,
            assessment: None,
        },
        b: ClaimRef {
            id: cb.id,
            assessment: None,
        },
        threshold: Ratio::ZERO,
        interval_metadata: meta,
    };
    let RobustnessOutcome::Certified {
        preferred,
        exact_cancellation,
        certificate,
        expression,
        joint_domain,
        checked_proof,
    } = bound_contrast(&req, &norm_c.expression, &JointBoxDomain::default(), true, true).unwrap()
    else {
        panic!("expected exact cancellation");
    };
    assert_eq!(preferred, Preferred::A);
    assert!(exact_cancellation);
    verify_robustness(
        &certificate,
        &ca,
        &a_tot_c,
        &cb,
        &b_tot_c,
        &expression,
        &joint_domain,
        &checked_proof,
        Ratio::ZERO,
    )
    .unwrap();

    // 3 - 2u - 2v reversal at (1, 1) = -1.
    let neg2 = Ratio::new(-2, 1).unwrap();
    let norm_r = normalize_contrast(
        &AffineTotal::new(
            q(3),
            vec![
                AffineTerm::from_claim(&u, d(0x52), d(0x04), neg2),
                AffineTerm::from_claim(&v, d(0x53), d(0x05), neg2),
            ],
        ),
        &AffineTotal::new(q(0), vec![]),
    )
    .unwrap();
    let mut claims_by_id = BTreeMap::new();
    claims_by_id.insert(u.id, &u);
    claims_by_id.insert(v.id, &v);
    let dom = JointBoxDomain::from_claims(&norm_r, &claims_by_id).unwrap();
    let RobustnessOutcome::Indeterminate {
        enclosure: Some((lo, hi)),
        bounding_cases,
        ..
    } = bound_contrast(&req, &norm_r.expression, &dom, true, true).unwrap()
    else {
        panic!("3 - 2u - 2v must be Indeterminate");
    };
    assert_eq!(lo, Ratio::new(-1, 1).unwrap());
    assert_eq!(hi, Ratio::new(3, 1).unwrap());
    assert!(bounding_cases.iter().any(|bc| match bc {
        BoundingCase::BoxWitness { argmin, lower, .. } => {
            *lower == Ratio::new(-1, 1).unwrap() && argmin.values().all(|c| *c == EndpointChoice::Hi)
        }
        _ => false,
    }));
}
