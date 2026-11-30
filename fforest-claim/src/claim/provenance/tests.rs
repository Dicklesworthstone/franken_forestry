use super::*;
use crate::claim::evidence;
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{Sha256, Url};
use fforest_core::units::EvidenceClass;

fn edge(index: u32, kind: EdgeKind) -> ProvenanceEdge {
    let mut bytes = [0; 32];
    bytes[..4].copy_from_slice(&index.to_be_bytes());
    ProvenanceEdge {
        input: ClaimId(Digest32(bytes)),
        kind,
    }
}

fn roster(count: usize) -> Vec<ProvenanceEdge> {
    (0..count)
        .map(|i| edge(i as u32, EdgeKind::Value))
        .collect()
}

fn prepare(edges: Vec<ProvenanceEdge>) -> PreparedProvenance {
    ProvenanceNode::from_edges(edges, Digest32([9; 32]), Vec::new(), Vec::new()).unwrap()
}

fn stored_node(edges: &[ProvenanceEdge], root: Option<Digest32>) -> Vec<u8> {
    canonical::encode(&obj([
        ("edges", edges.to_vec().to_value()),
        ("cas_edges", root.to_value()),
        ("transform", Digest32([9; 32]).to_value()),
        ("human_acts", Value::Array(Vec::new())),
        ("docs", Value::Array(Vec::new())),
    ]))
    .unwrap()
}

fn stored_spill(payload: &[u8]) -> ProvenanceNode {
    ProvenanceNode::from_p8(&stored_node(&[], Some(cas::root(payload).unwrap()))).unwrap()
}

fn raw_payload(edges: &[ProvenanceEdge]) -> Vec<u8> {
    edges.iter().flat_map(|e| e.encode()).collect()
}

#[test]
fn edge_binary_records_pin_raw_id_and_declaration_order_tags() {
    for (tag, kind) in [
        (0, EdgeKind::Value),
        (1, EdgeKind::Selection),
        (2, EdgeKind::Audit),
    ] {
        let e = ProvenanceEdge {
            input: ClaimId(Digest32([0xa5; 32])),
            kind,
        };
        let mut golden = [0xa5; 33];
        golden[32] = tag;
        assert_eq!(e.encode(), golden);
        assert_eq!(ProvenanceEdge::decode(&golden).unwrap(), e);
        assert_eq!(
            canonical::from_bytes::<ProvenanceEdge>(&canonical::to_bytes(&e).unwrap()).unwrap(),
            e
        );
    }
    assert_eq!(
        ProvenanceEdge::decode(&[0; 32]),
        Err(ProvenanceError::EdgeLength { bytes: 32 })
    );
    assert_eq!(
        ProvenanceEdge::decode(&[0; 34]),
        Err(ProvenanceError::EdgeLength { bytes: 34 })
    );
    let mut bad_tag = [0; 33];
    bad_tag[32] = 3;
    assert_eq!(
        ProvenanceEdge::decode(&bad_tag),
        Err(ProvenanceError::UnknownEdgeKind { tag: 3 })
    );
}

#[test]
fn edge_rosters_require_canonical_order_and_reject_duplicates() {
    let a = edge(1, EdgeKind::Value);
    let b = edge(1, EdgeKind::Selection);
    let c = edge(1, EdgeKind::Audit);
    let d = edge(2, EdgeKind::Value);
    assert_eq!(
        decode_edges(&encode_edges(&[a, b, c, d]).unwrap()).unwrap(),
        vec![a, b, c, d]
    );
    for (edges, error) in [
        (vec![a, a], ProvenanceError::DuplicateEdge { at: 1 }),
        (vec![b, a], ProvenanceError::OutOfOrder { at: 1 }),
        (vec![d, c], ProvenanceError::OutOfOrder { at: 1 }),
    ] {
        assert_eq!(encode_edges(&edges), Err(error.clone()));
        assert_eq!(decode_edges(&raw_payload(&edges)), Err(error));
    }
    assert_eq!(
        decode_edges(&[0; 34]),
        Err(ProvenanceError::EdgeLength { bytes: 34 })
    );
    assert_eq!(encode_edges(&[]).unwrap(), Vec::<u8>::new());
    assert_eq!(decode_edges(&[]).unwrap(), Vec::<ProvenanceEdge>::new());
}

#[test]
fn node_canonicalizes_input_order_but_never_drops_duplicate_edges() {
    let expected = vec![
        edge(1, EdgeKind::Value),
        edge(1, EdgeKind::Selection),
        edge(1, EdgeKind::Audit),
        edge(2, EdgeKind::Value),
    ];
    let mut shuffled = expected.clone();
    shuffled.swap(0, 3);
    shuffled.swap(1, 2);
    let prepared = prepare(shuffled);
    assert_eq!(prepared.resolve().unwrap().edges(), expected);
    assert_eq!(prepared, prepare(expected));
    assert!(matches!(
        ProvenanceNode::from_edges(
            vec![edge(1, EdgeKind::Audit); 2],
            Digest32([9; 32]),
            Vec::new(),
            Vec::new()
        ),
        Err(ProvenanceError::DuplicateEdge { .. })
    ));
    let error = ProvenanceError::DuplicateEdge { at: 1 };
    assert_eq!(error.usage_refusal().code().0, 110);
    assert_eq!(error.usage_refusal().exit().0, 2);
}

#[test]
fn empty_sixty_four_and_sixty_five_pin_the_storage_boundary() {
    for count in [0, 1, 64, 65] {
        let input = roster(count);
        let prepared = prepare(input.clone());
        if count <= 64 {
            assert_eq!(prepared.node().inline_edges(), input);
            assert!(prepared.node().cas_edges().is_none());
            assert!(prepared.spill_payload().is_none());
        } else {
            assert!(prepared.node().inline_edges().is_empty());
            assert!(prepared.node().cas_edges().is_some());
            assert_eq!(prepared.spill_payload().unwrap().len(), count * 33);
        }
        assert_eq!(prepared.resolve().unwrap().edges(), input);
        let decoded = ProvenanceNode::from_p8(&prepared.node().p8_bytes()).unwrap();
        assert_eq!(decoded, *prepared.node());
        assert_eq!(
            decoded.resolve(prepared.spill_payload()).unwrap().edges(),
            input
        );
    }
}

#[test]
fn spill_root_matches_independent_cas_framing_of_exact_records() {
    let edges = roster(65);
    let prepared = prepare(edges.clone());
    let payload = prepared.spill_payload().unwrap();
    // Independent framing oracle: one leaf, then level=1, little-endian
    // payload length and the raw leaf digest. No edge-count prefix exists.
    let mut expected_payload = Vec::new();
    for index in 0_u32..65 {
        let mut bytes = [0; 33];
        bytes[..4].copy_from_slice(&index.to_be_bytes());
        expected_payload.extend_from_slice(&bytes);
    }
    assert_eq!(payload, expected_payload);
    let leaf = Digest32::derive("FMT-CAS-1/leaf", &expected_payload);
    let mut node = vec![1];
    node.extend_from_slice(&(65_u64 * 33).to_le_bytes());
    node.extend_from_slice(&leaf.0);
    let expected_root = Digest32::derive("FMT-CAS-1/node", &node);
    assert_eq!(prepared.node().cas_edges(), Some(expected_root));
    assert_eq!(cas_edges_root(&edges).unwrap(), expected_root);
    assert_ne!(expected_root, Digest32::derive("FMT-CAS-1/leaf", payload));
}

#[test]
fn prepared_parts_can_be_persisted_then_authenticated_on_read() {
    let prepared = prepare(roster(90));
    let (node, spill) = prepared.into_parts();
    let stored = node.p8_bytes();
    let decoded = ProvenanceNode::from_p8(&stored).unwrap();
    assert_eq!(
        decoded.resolve(None).unwrap_err(),
        ProvenanceError::MissingSpill
    );
    let resolved = decoded.resolve(spill.as_deref()).unwrap();
    assert_eq!(resolved.node(), &decoded);
    assert_eq!(resolved.edges(), roster(90));
    let inline = prepare(roster(64));
    assert_eq!(
        inline.node().resolve(Some(&[])).unwrap_err(),
        ProvenanceError::UnexpectedSpill
    );
}

#[test]
fn tampered_spill_never_exposes_an_authenticated_roster() {
    let prepared = prepare(roster(65));
    let mut tampered = prepared.spill_payload().unwrap().to_vec();
    tampered[31] ^= 1;
    assert!(matches!(
        prepared.node().resolve(Some(&tampered)),
        Err(ProvenanceError::SpillDigest { .. })
    ));
    tampered.pop();
    assert!(matches!(
        prepared.node().resolve(Some(&tampered)),
        Err(ProvenanceError::EdgeLength { .. })
    ));
}

#[test]
fn a_matching_cas_root_does_not_excuse_invalid_edge_semantics() {
    let mut duplicate = roster(65);
    duplicate[1] = duplicate[0];
    let payload = raw_payload(&duplicate);
    assert_eq!(
        stored_spill(&payload).resolve(Some(&payload)).unwrap_err(),
        ProvenanceError::DuplicateEdge { at: 1 }
    );

    let mut disorder = roster(65);
    disorder.swap(10, 11);
    let payload = raw_payload(&disorder);
    assert_eq!(
        stored_spill(&payload).resolve(Some(&payload)).unwrap_err(),
        ProvenanceError::OutOfOrder { at: 11 }
    );

    let mut unknown_tag = raw_payload(&roster(65));
    unknown_tag[32] = 255;
    assert_eq!(
        stored_spill(&unknown_tag)
            .resolve(Some(&unknown_tag))
            .unwrap_err(),
        ProvenanceError::UnknownEdgeKind { tag: 255 }
    );
}

#[test]
fn small_spill_payload_is_refused_even_when_its_cas_root_matches() {
    for count in [0, 1, 64] {
        let payload = encode_edges(&roster(count)).unwrap();
        let node = stored_spill(&payload);
        assert_eq!(
            node.resolve(Some(&payload)).unwrap_err(),
            ProvenanceError::SpillTooSmall { count }
        );
    }
}

#[test]
fn decoder_rejects_mixed_overlong_duplicate_and_unsorted_inline_forms() {
    let invalid = [
        stored_node(&roster(1), Some(Digest32([8; 32]))),
        stored_node(&roster(65), None),
        stored_node(&[edge(0, EdgeKind::Value); 2], None),
        stored_node(&[edge(1, EdgeKind::Value), edge(0, EdgeKind::Value)], None),
    ];
    for bytes in invalid {
        let error = ProvenanceNode::from_p8(&bytes).unwrap_err();
        assert_eq!(error.code(), 218);
        assert_eq!(error.to_refusal().code().0, 218);
        assert_eq!(error.to_refusal().exit().0, 8);
    }
}

#[test]
fn p8_empty_node_has_a_stable_complete_golden() {
    let prepared =
        ProvenanceNode::from_edges(Vec::new(), Digest32([0; 32]), Vec::new(), Vec::new()).unwrap();
    let golden = br#"{"cas_edges":null,"docs":[],"edges":[],"human_acts":[],"transform":"0000000000000000000000000000000000000000000000000000000000000000"}"#;
    assert_eq!(prepared.node().p8_bytes(), golden);
    assert_eq!(ProvenanceNode::from_p8(golden).unwrap(), *prepared.node());
}

#[test]
fn human_acts_and_document_references_preserve_order_and_duplicates() {
    let acts = vec![
        HumanActId(Digest32([2; 32])),
        HumanActId(Digest32([1; 32])),
        HumanActId(Digest32([2; 32])),
    ];
    let stored = DocRef::Stored {
        cas: Digest32([5; 32]),
        locator: Url::parse("https://example.org/stored").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    let external = DocRef::ReferenceOnly {
        sha256: Sha256([6; 32]),
        locator: Url::parse("https://example.org/reference").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    let docs = vec![external, stored.clone(), stored];
    let prepared =
        ProvenanceNode::from_edges(roster(1), Digest32([7; 32]), acts.clone(), docs.clone())
            .unwrap();
    let decoded = ProvenanceNode::from_p8(&prepared.node().p8_bytes()).unwrap();
    assert_eq!(decoded.transform(), Digest32([7; 32]));
    assert_eq!(decoded.human_acts(), acts);
    assert_eq!(decoded.docs(), docs);
}

#[test]
fn audit_edges_remain_available_for_labels_without_lowering_evidence() {
    let prepared = prepare(vec![
        edge(2, EdgeKind::Audit),
        edge(1, EdgeKind::Selection),
        edge(0, EdgeKind::Value),
    ]);
    let resolved = prepared.resolve().unwrap();
    assert_eq!(resolved.edges().len(), 3);
    assert_eq!(
        resolved.class_inputs().map(|e| e.kind).collect::<Vec<_>>(),
        vec![EdgeKind::Value, EdgeKind::Selection]
    );
    let classes = [
        EvidenceClass::ModelledCalibrated,
        EvidenceClass::Assumed,
        EvidenceClass::Assertion,
    ];
    let result = evidence::compose(
        resolved
            .edges()
            .iter()
            .zip(&classes)
            .map(|(edge, class)| (edge.kind, class)),
        &EvidenceClass::ModelledCalibrated,
    );
    assert_eq!(result, EvidenceClass::Assumed);
}

#[test]
fn byte_mutations_and_truncations_cannot_escape_canonical_decoding() {
    let prepared = prepare(vec![edge(1, EdgeKind::Selection)]);
    let bytes = prepared.node().p8_bytes();
    for at in 0..bytes.len() {
        for replacement in [0, b' ', b'"', b'}', b'0', 0xff] {
            let mut candidate = bytes.clone();
            candidate[at] = replacement;
            if let Ok(decoded) = ProvenanceNode::from_p8(&candidate) {
                assert_eq!(decoded.p8_bytes(), candidate);
                assert!(decoded.resolve(None).is_ok());
            }
        }
        assert!(ProvenanceNode::from_p8(&bytes[..at]).is_err());
    }
}
