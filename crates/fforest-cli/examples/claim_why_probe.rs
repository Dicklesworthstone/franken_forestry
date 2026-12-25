#![forbid(unsafe_code)]
//! `BD-311` E2E probe for `e2e/claim_why.sh` (`fforest claim why` & `fforest claim trace`).

use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use fforest_claim::claim::codec::{
    DecodedClaim, decode as decode_claim, encode_absence_class, encode_provenance_node,
    encode_uu_term, encode_v2, encode_validity_box,
};
use fforest_claim::claim::evidence::{EdgeKind, meet as nl2_meet};
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{
    Additivity, Claim, ClaimDraft, EpistemicStatus, ProvenanceEdge, ProvenanceNode, TransformCap,
};
use fforest_claim::measurand::MeasurandFamily;
use fforest_claim::uu::UuTerm;
use fforest_cli::claim_why::{
    ClaimTraceRequest, MemClaimDagStore, StoredClaimNode, execute_claim_trace, execute_claim_why,
};
use fforest_cli::envelope::{AnchorView, CursorStore};
use fforest_cli::next_actions::{Clearance, NextActionRegistry};
use fforest_core::authz::Label;
use fforest_core::data_contract::{LicenceTier, RowState};
use fforest_core::ids::{
    Anchor, AoaId, BuildDigest, CELL_CLAIM, ClaimId, Digest32, DocRef, FamilyDigest, HostId,
    LandbaseId, MethodEditionId, PersonId, PolicyDigest, Principal, RegionId, RoleId, Sha256,
    SubjectRef, TruthCommitment, Url, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::Milestone;
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource,
};
use fforest_core::units::{
    BasisSet, DistSpec, EvidenceClass, ExactQty, FlipBound, FlipMargin, Interval, MeasUnit,
    MeasurandId, QtySpec, QuantityKind, Ratio, ValidityBox,
};
use std::collections::BTreeMap;
use std::process::ExitCode;

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x51; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x52; 32])),
            Digest32([0x53; 32]),
            vec![],
            HostId("sealer-1".to_owned()),
        )
        .expect("truth"),
    }
}

fn ts(secs: i64) -> ForestTime {
    ForestTime::from_micros(secs * 1_000_000)
}

fn mk_node(
    seed: u8,
    edges: Vec<ProvenanceEdge>,
    inputs: &[&Claim],
    class: EvidenceClass,
    docs: Vec<DocRef>,
    uu: Option<UuTerm>,
) -> (StoredClaimNode, Option<Vec<u8>>) {
    let transform = Digest32::derive("bd311/probe/transform", &[seed]);
    let (provenance, spill) = ProvenanceNode::from_edges(edges, transform, vec![], docs)
        .expect("prov")
        .into_parts();
    let tb = TimeBounds::new(
        ts(1_767_225_600),
        ts(1_767_225_600),
        TimeEvidence {
            source: TimeSource::Mirror,
            receipt: None,
        },
    )
    .expect("tb");
    let draft = ClaimDraft {
        world: sim_world(),
        subject: SubjectRef(Digest32([seed; 32])),
        measurand: MeasurandId::new(
            QuantityKind::Volume,
            MethodEditionId::new("pine.sawtimber.stumpage").expect("m"),
            BasisSet::new(),
        )
        .expect("meas"),
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: MeasUnit(0),
            bases: BasisSet::new(),
            scale: Some(2),
        },
        support: Support {
            landbase: Some(LandbaseId(Digest32([1; 32]))),
            space: SpatialSupport::Region(RegionId::new("tx-east").expect("r")),
            time: TemporalSupport::Span(Interval::new(ts(100), ts(200)).expect("iv")),
            cluster: None,
        },
        additivity: Additivity::NonAdditive { rule: None },
        repr: Representation::Closed(DistSpec::Bernoulli {
            p: Ratio::new(7, 10).expect("p"),
        }),
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu,
        validity: ValidityBox::new(vec![]).expect("vb"),
        provenance,
        provenance_spill: spill.clone(),
        confidentiality: Label::public(),
        origin: Principal::Human {
            person: PersonId::new("alice").expect("p"),
            role: RoleId::new("owner").expect("r"),
        },
        forecast: None,
        time: TemporalStamp {
            valid: Interval::new(ts(100), ts(200)).expect("iv"),
            collected: None,
            available: tb,
            recorded: RecordRef {
                cell: CELL_CLAIM,
                seq: u64::from(seed) + 1,
                at: tb,
            },
            vintage: None,
        },
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    let mut target = class;
    let by_id: BTreeMap<ClaimId, &Claim> = inputs.iter().map(|c| (c.id, *c)).collect();
    let resolved = draft
        .provenance
        .resolve(draft.provenance_spill.as_deref())
        .expect("resolve prov");
    for edge in resolved.edges() {
        if edge.kind != EdgeKind::Audit {
            let inp = by_id.get(&edge.input).expect("input present");
            target = nl2_meet(&target, inp.evidence());
        }
    }
    let base = Claim::new(draft, inputs, TransformCap::assertion(transform)).expect("claim");
    let claim = if target == EvidenceClass::Assertion {
        base
    } else {
        let mut bytes = encode_v2(&base).expect("encode_v2");
        let mut needle = vec![0u8, 7u8, 0u8];
        match base.absence {
            None => needle.push(0),
            Some(a) => {
                needle.push(1);
                needle.extend_from_slice(&encode_absence_class(a));
            }
        }
        match &base.uu {
            None => needle.push(0),
            Some(u) => {
                needle.push(1);
                needle.extend_from_slice(&encode_uu_term(u).expect("uu"));
            }
        }
        needle.extend_from_slice(&encode_validity_box(&base.validity).expect("vb"));
        needle.extend_from_slice(&encode_provenance_node(&base.provenance).expect("prov"));
        let pos = bytes
            .windows(needle.len())
            .position(|w| w == needle.as_slice())
            .expect("locate evidence tag in FMT-CLAIM-2");
        let mut replacement = Vec::new();
        match &target {
            EvidenceClass::Measured => replacement.push(0),
            EvidenceClass::Derived => replacement.push(1),
            EvidenceClass::ModelledCalibrated => replacement.push(2),
            EvidenceClass::ModelledUncalibrated => replacement.push(3),
            EvidenceClass::Transferred { aoa } => {
                replacement.push(4);
                replacement.extend_from_slice(&aoa.0.0);
            }
            EvidenceClass::Elicited => replacement.push(5),
            EvidenceClass::Assumed => replacement.push(6),
            EvidenceClass::Assertion => replacement.push(7),
        }
        bytes.splice(pos + 1..pos + 2, replacement);
        match decode_claim(&bytes).expect("decode stored FMT-CLAIM-2") {
            DecodedClaim::V2(c) => {
                assert_eq!(c.evidence(), &target);
                c
            }
            DecodedClaim::V1(_) => unreachable!("v2 claim"),
        }
    };
    let facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: None,
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let assessment = assess(
        &claim,
        AssessAt {
            as_of: ts(1_767_225_700),
            anchor: Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x99; 32]))]).expect("anchor"),
            policy: PolicyDigest(Digest32([0xee; 32])),
        },
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .expect("assess");
    (
        StoredClaimNode {
            claim,
            assessment,
            producers: vec![],
        },
        spill,
    )
}

fn three_level() -> (MemClaimDagStore, ClaimId) {
    let mut store = MemClaimDagStore::default();
    let doc_t1 = DocRef::Stored {
        cas: Digest32([0xa1; 32]),
        locator: Url::parse("urn:fforest:scale-ticket:001").expect("url"),
        licence: LicenceTier::T1PublicDomain,
    };
    let doc_ref = DocRef::ReferenceOnly {
        sha256: Sha256([0xc1; 32]),
        locator: Url::parse("urn:fforest:treemap:aoa").expect("url"),
        licence: LicenceTier::T1PublicDomain,
    };
    let (c0a, s0a) = mk_node(1, vec![], &[], EvidenceClass::Measured, vec![doc_t1], None);
    let (c0b, s0b) = mk_node(2, vec![], &[], EvidenceClass::Assumed, vec![], None);
    let (c0c, s0c) = mk_node(
        3,
        vec![],
        &[],
        EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0xaa; 32])),
        },
        vec![doc_ref],
        None,
    );
    let (c1, s1) = mk_node(
        4,
        vec![
            ProvenanceEdge {
                input: c0a.claim.id,
                kind: EdgeKind::Value,
            },
            ProvenanceEdge {
                input: c0b.claim.id,
                kind: EdgeKind::Value,
            },
        ],
        &[&c0a.claim, &c0b.claim],
        EvidenceClass::Derived,
        vec![],
        None,
    );
    let (c2, s2) = mk_node(
        5,
        vec![
            ProvenanceEdge {
                input: c1.claim.id,
                kind: EdgeKind::Value,
            },
            ProvenanceEdge {
                input: c0c.claim.id,
                kind: EdgeKind::Selection,
            },
            ProvenanceEdge {
                input: c0a.claim.id,
                kind: EdgeKind::Audit,
            },
        ],
        &[&c1.claim, &c0c.claim, &c0a.claim],
        EvidenceClass::Derived,
        vec![],
        None,
    );
    let fm = FlipMargin::new(
        Digest32([0x71; 32]),
        ExactQty::new(20, 2, MeasUnit(0)),
        FlipBound::Unbounded,
    );
    let (c3, s3) = mk_node(
        6,
        vec![ProvenanceEdge {
            input: c2.claim.id,
            kind: EdgeKind::Value,
        }],
        &[&c2.claim],
        EvidenceClass::Derived,
        vec![],
        Some(UuTerm::FlipMargin(fm)),
    );
    let root_id = c3.claim.id;
    store.insert_claim(c0a, s0a);
    store.insert_claim(c0b, s0b);
    store.insert_claim(c0c, s0c);
    store.insert_claim(c1, s1);
    store.insert_claim(c2, s2);
    store.insert_claim(c3, s3);
    (store, root_id)
}

fn wide_fixture() -> (MemClaimDagStore, ClaimId) {
    let mut store = MemClaimDagStore::default();
    let mut leaves = Vec::new();
    for i in 0u8..65 {
        let (n, sp) = mk_node(100 + i, vec![], &[], EvidenceClass::Measured, vec![], None);
        let id = n.claim.id;
        store.insert_claim(n, sp);
        leaves.push(id);
    }
    let edges: Vec<ProvenanceEdge> = leaves
        .iter()
        .map(|&id| ProvenanceEdge {
            input: id,
            kind: EdgeKind::Value,
        })
        .collect();
    let refs: Vec<&Claim> = leaves
        .iter()
        .map(|id| &store.claims.get(id).expect("leaf").claim)
        .collect();
    let (root, sp) = mk_node(200, edges, &refs, EvidenceClass::Derived, vec![], None);
    let rid = root.claim.id;
    store.insert_claim(root, sp);
    (store, rid)
}

fn main() -> ExitCode {
    let step = std::env::args().nth(1).unwrap_or_default();
    let cells = Anchor::new(vec![(CELL_CLAIM, 6, Digest32([0x44; 32]))]).expect("anchor");
    let anchor = AnchorView {
        as_of: ts(1_767_225_700),
        build: BuildDigest(Digest32([0xbb; 32])),
        cells,
        data_hash: Digest32([0x44; 32]),
        freshness: "current".to_owned(),
        stale_parents: vec![],
    };
    let reg = NextActionRegistry::new(vec![], Milestone::M1);

    match step.as_str() {
        "why" => {
            let (store, root) = three_level();
            let env = execute_claim_why(
                &format!("C-{}", root.0.to_hex()),
                &sim_world(),
                anchor,
                &Clearance::public(),
                &reg,
                &store,
            )
            .expect("why");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::SUCCESS
        }
        "trace" => {
            let (store, root) = three_level();
            let mut cursors = CursorStore::default();
            let env = execute_claim_trace(
                &ClaimTraceRequest {
                    raw_id: format!("C-{}", root.0.to_hex()),
                    world: sim_world(),
                    anchor,
                    build: BuildDigest(Digest32([0xbb; 32])),
                    view_digest: Digest32([0x11; 32]),
                    budget_bytes: 32_768,
                    resume_cursor: None,
                },
                &Clearance::public(),
                &store,
                &mut cursors,
            )
            .expect("trace");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::SUCCESS
        }
        "wrong-kind" => {
            let (store, _) = three_level();
            match execute_claim_why(
                "FC-1111111111111111111111111111111111111111111111111111111111111111",
                &sim_world(),
                anchor,
                &Clearance::public(),
                &reg,
                &store,
            ) {
                Ok(_) => ExitCode::from(8),
                Err(e) => {
                    println!(
                        "{{\"ok\":false,\"code\":\"{}\",\"exit\":{},\"what\":\"{}\"}}",
                        e.code(),
                        e.exit().0,
                        e.what()
                    );
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "absent" => {
            let (store, _) = three_level();
            match execute_claim_why(
                "C-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                &sim_world(),
                anchor,
                &Clearance::public(),
                &reg,
                &store,
            ) {
                Ok(_) => ExitCode::from(8),
                Err(e) => {
                    let fix = e.fix_cmd().map(|c| c.verb.as_str()).unwrap_or("");
                    println!(
                        "{{\"ok\":false,\"code\":\"{}\",\"exit\":{},\"fix_verb\":\"{}\"}}",
                        e.code(),
                        e.exit().0,
                        fix
                    );
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "wide" => {
            let (store, root) = wide_fixture();
            let mut cursors = CursorStore::default();
            let env = execute_claim_trace(
                &ClaimTraceRequest {
                    raw_id: format!("C-{}", root.0.to_hex()),
                    world: sim_world(),
                    anchor,
                    build: BuildDigest(Digest32([0xbb; 32])),
                    view_digest: Digest32([0x11; 32]),
                    budget_bytes: 65_536,
                    resume_cursor: None,
                },
                &Clearance::public(),
                &store,
                &mut cursors,
            )
            .expect("wide");
            let count = env.pagination.as_ref().map_or(0, |p| p.total);
            println!("{{\"ok\":true,\"wide_total\":{count}}}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown step: {step}");
            ExitCode::from(2)
        }
    }
}
