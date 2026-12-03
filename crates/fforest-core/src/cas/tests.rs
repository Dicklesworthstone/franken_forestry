use super::*;

fn memory_plan(bytes: &[u8]) -> (BuildPlan, BTreeMap<Digest32, Vec<u8>>) {
    let mut builder = Builder::new();
    let mut objects = BTreeMap::new();
    for chunk in bytes.chunks(CHUNK_SIZE) {
        let digest = builder.push_leaf(chunk).unwrap();
        objects.insert(digest, chunk.to_vec());
    }
    let plan = builder.finish().unwrap();
    for node in &plan.nodes {
        objects.insert(node.digest, node.bytes.clone());
    }
    (plan, objects)
}

fn load(
    objects: &BTreeMap<Digest32, Vec<u8>>,
    id: Digest32,
    max: usize,
) -> Result<Vec<u8>, &'static str> {
    let bytes = objects.get(&id).ok_or("missing")?;
    if bytes.len() > max {
        return Err("oversized");
    }
    Ok(bytes.clone())
}

#[test]
fn all_five_normative_zero_payload_goldens() {
    let cases = [
        (
            0,
            "299109d14365c27f34dcef9501631fdc3f6c8a9cfc06b62e67ca789468bda43d",
        ),
        (
            1,
            "a6f97302a5c93efe4df75f1988b951537022c17b3cd8b7685023f53e5467570b",
        ),
        (
            CHUNK_SIZE as u64,
            "b54eedea1b9f54ac167f710017b0f12c6704fe928e491753bfd76293867fd097",
        ),
        (
            CHUNK_SIZE as u64 + 1,
            "0f4eb5848b4648240006754cc9203d52abf4df3c95a0c54e46affa5a2759fc5b",
        ),
        (
            104_857_600,
            "d37aa69ac31ed3512003c7b9a385e43f2303095020ef2d96aca246e5928c9e7f",
        ),
    ];
    let full_leaf = leaf_digest(&vec![0; CHUNK_SIZE]).unwrap();
    for (len, expected) in cases {
        let mut builder = Builder::new();
        for _ in 0..len / CHUNK_SIZE as u64 {
            builder.push_leaf_ref(full_leaf, CHUNK_SIZE as u64).unwrap();
        }
        let remainder = len % CHUNK_SIZE as u64;
        if remainder != 0 {
            builder.push_leaf(&vec![0; remainder as usize]).unwrap();
        }
        let plan = builder.finish().unwrap();
        assert_eq!(plan.object.len, len);
        assert_eq!(plan.object.root.to_string(), expected);
    }
}

#[test]
fn five_golden_roots() {
    let small_cases = [
        (
            0usize,
            "299109d14365c27f34dcef9501631fdc3f6c8a9cfc06b62e67ca789468bda43d",
        ),
        (
            1,
            "a6f97302a5c93efe4df75f1988b951537022c17b3cd8b7685023f53e5467570b",
        ),
        (
            CHUNK_SIZE,
            "b54eedea1b9f54ac167f710017b0f12c6704fe928e491753bfd76293867fd097",
        ),
        (
            CHUNK_SIZE + 1,
            "0f4eb5848b4648240006754cc9203d52abf4df3c95a0c54e46affa5a2759fc5b",
        ),
    ];
    for (len, expected) in small_cases {
        let payload = vec![0u8; len];
        assert_eq!(root(&payload).unwrap().to_string(), expected);
    }
    // 100 MiB all-zero root through Builder + direct root() agreement.
    let hundred_mib = vec![0u8; 104_857_600];
    assert_eq!(
        root(&hundred_mib).unwrap().to_string(),
        "d37aa69ac31ed3512003c7b9a385e43f2303095020ef2d96aca246e5928c9e7f"
    );

    // 65-edge provenance spill payload = 65 * 33 = 2,145 B -> one leaf under level-1 parent.
    let spill = vec![0xA5u8; 65 * 33];
    let (plan, _) = memory_plan(&spill);
    assert_eq!(plan.object.len, 2_145);
    assert_eq!(plan.object.chunks.len(), 1);
    assert_eq!(plan.nodes.len(), 1);
    let root_node = Node::decode(&plan.nodes[0].bytes).unwrap();
    assert_eq!(root_node.level(), 1);
    assert_eq!(root_node.len(), 2_145);
    assert_eq!(root_node.children(), &[plan.object.chunks[0]]);
    assert_eq!(root(&spill).unwrap(), plan.object.root);
}

#[test]
fn empty_and_single_leaf_have_exact_unwrapped_node_bodies() {
    let empty = Builder::new().finish().unwrap();
    assert_eq!(empty.nodes.len(), 1);
    assert_eq!(empty.nodes[0].bytes, vec![0; 9]);
    let (one, _) = memory_plan(b"\0");
    let mut expected = vec![1, 1, 0, 0, 0, 0, 0, 0, 0];
    expected.extend_from_slice(&leaf_digest(b"\0").unwrap().0);
    assert_eq!(one.nodes[0].bytes, expected);
    assert_ne!(one.object.root, one.object.chunks[0]);
}

fn reference_plan(count: usize) -> BuildPlan {
    let mut builder = Builder::new();
    for i in 0..count {
        let mut digest = [0u8; 32];
        digest[..8].copy_from_slice(&(i as u64).to_le_bytes());
        builder
            .push_leaf_ref(Digest32(digest), CHUNK_SIZE as u64)
            .unwrap();
    }
    builder.finish().unwrap()
}

#[test]
fn fanout_boundary_retains_singleton_rightmost_group() {
    let sixteen = reference_plan(16);
    assert_eq!(sixteen.nodes.len(), 1);
    assert_eq!(sixteen.nodes[0].bytes.len(), 521);
    let seventeen = reference_plan(17);
    assert_eq!(seventeen.nodes.len(), 3);
    assert_eq!(
        seventeen
            .nodes
            .iter()
            .map(|n| n.bytes.len())
            .collect::<Vec<_>>(),
        [521, 41, 73]
    );
    let parent = Node::decode(&seventeen.nodes[2].bytes).unwrap();
    assert_eq!(parent.level(), 2);
    assert_eq!(parent.len(), CHUNK_SIZE as u64 * 17);
    assert_eq!(
        parent.children(),
        &[seventeen.nodes[0].digest, seventeen.nodes[1].digest]
    );
    let right = Node::decode(&seventeen.nodes[1].bytes).unwrap();
    assert_eq!(right.children(), &seventeen.object.chunks[16..]);
}

#[test]
fn multi_level_rightmost_singleton_is_not_collapsed() {
    let plan = reference_plan(257);
    assert_eq!(plan.nodes.len(), 17 + 2 + 1);
    assert_eq!(Node::decode(&plan.nodes[16].bytes).unwrap().level(), 1);
    assert_eq!(
        Node::decode(&plan.nodes[16].bytes)
            .unwrap()
            .children()
            .len(),
        1
    );
    assert_eq!(Node::decode(&plan.nodes[18].bytes).unwrap().level(), 2);
    assert_eq!(
        Node::decode(&plan.nodes[18].bytes)
            .unwrap()
            .children()
            .len(),
        1
    );
    assert_eq!(Node::decode(&plan.nodes[19].bytes).unwrap().level(), 3);
}

#[test]
fn short_leaf_must_end_the_stream_and_lengths_are_bounded() {
    assert!(leaf_digest(&[]).is_err());
    assert!(leaf_digest(&vec![0; CHUNK_SIZE + 1]).is_err());
    let mut builder = Builder::new();
    builder.push_leaf(b"x").unwrap();
    assert_eq!(builder.push_leaf(b"y"), Err(CasError::NonFinalShortLeaf));
    assert!(Builder::new().push_leaf_ref(Digest32([0; 32]), 0).is_err());
    assert!(
        Builder::new()
            .push_leaf_ref(Digest32([0; 32]), CHUNK_SIZE as u64 + 1)
            .is_err()
    );
}

#[test]
fn node_decoder_rejects_bad_shape_level_count_and_length() {
    let id = Digest32([3; 32]);
    for bytes in [vec![], vec![0; 8], vec![0; 10], vec![0; MAX_NODE_SIZE + 1]] {
        assert!(Node::decode(&bytes).is_err());
    }
    assert!(Node::new(0, 1, vec![]).is_err());
    assert!(Node::new(0, 0, vec![id]).is_err());
    assert!(Node::new(1, 0, vec![]).is_err());
    assert!(Node::new(12, 1, vec![id]).is_err());
    assert!(Node::new(1, CHUNK_SIZE as u64 + 1, vec![id]).is_err());
    assert!(Node::new(1, 1, vec![id, id]).is_err());
    assert_eq!(root_level(u64::MAX), MAX_LEVEL);
    let valid = Node::new(MAX_LEVEL, u64::MAX, vec![id; 4]).unwrap();
    assert_eq!(Node::decode(&valid.encode()).unwrap(), valid);
}

#[test]
fn full_validation_returns_payload_and_gc_addresses() {
    let payload = vec![23; CHUNK_SIZE * 2];
    let (plan, objects) = memory_plan(&payload);
    let (tree, bytes) = read_tree(plan.object.root, payload.len() as u64, |id, max| {
        load(&objects, id, max)
    })
    .unwrap();
    assert_eq!(bytes, payload);
    assert_eq!(tree.object, plan.object);
    assert_eq!(tree.objects.len(), 2); // one repeated leaf, one parent
    assert_eq!(tree.object.chunks.len(), 2);
    let mut calls = 0;
    verify_tree(plan.object.root, u64::MAX, |id, max| {
        calls += 1;
        load(&objects, id, max)
    })
    .unwrap();
    assert_eq!(calls, 2);
}

#[test]
fn each_single_bit_corruption_of_small_tree_refuses_without_payload() {
    let (plan, objects) = memory_plan(b"example payload");
    for (id, body) in &objects {
        for offset in 0..body.len() {
            for bit in 0..8 {
                let mut broken = objects.clone();
                broken.get_mut(id).unwrap()[offset] ^= 1 << bit;
                assert!(
                    read_tree(plan.object.root, 100, |key, max| load(&broken, key, max)).is_err()
                );
            }
        }
    }
}

#[test]
fn correct_hash_cannot_hide_wrong_levels_or_subtree_lengths() {
    let (plan, mut objects) = memory_plan(b"x");
    let excessive = Node::new(3, 1, vec![plan.object.root]).unwrap();
    let excessive_id = excessive.digest();
    objects.insert(excessive_id, excessive.encode());
    assert!(matches!(
        verify_tree(excessive_id, 100, |id, max| load(&objects, id, max)),
        Err(VerifyError::Integrity(CasError::Node(_)))
    ));
    // Minimal level-2 root, but level-1 children claim too little payload.
    let parent = Node::new(2, CHUNK_SIZE as u64 * 16 + 1, vec![plan.object.root; 2]).unwrap();
    objects.insert(parent.digest(), parent.encode());
    assert!(matches!(
        verify_tree(parent.digest(), u64::MAX, |id, max| load(&objects, id, max)),
        Err(VerifyError::Integrity(CasError::LengthMismatch { .. }))
    ));
}

#[test]
fn reordered_short_leaf_and_wrong_child_level_are_rejected() {
    let small = leaf_digest(b"x").unwrap();
    let full_bytes = vec![0; CHUNK_SIZE];
    let full = leaf_digest(&full_bytes).unwrap();
    let parent = Node::new(1, CHUNK_SIZE as u64 + 1, vec![small, full]).unwrap();
    let objects = BTreeMap::from([
        (small, b"x".to_vec()),
        (full, full_bytes),
        (parent.digest(), parent.encode()),
    ]);
    assert!(verify_tree(parent.digest(), u64::MAX, |id, max| load(&objects, id, max)).is_err());
    // Root is canonically level 3, but directly cites a level-1 child.
    let low = Node::new(1, 1, vec![small]).unwrap();
    let high = Node::new(3, CHUNK_SIZE as u64 * 256 + 1, vec![low.digest(); 2]).unwrap();
    let objects = BTreeMap::from([(low.digest(), low.encode()), (high.digest(), high.encode())]);
    assert!(matches!(
        verify_tree(high.digest(), u64::MAX, |id, max| load(&objects, id, max)),
        Err(VerifyError::Integrity(CasError::Node(_)))
    ));
}

#[test]
fn budget_refusal_happens_before_reading_any_descendant() {
    let (plan, objects) = memory_plan(b"abc");
    let mut calls = 0;
    let result = read_tree(plan.object.root, 2, |id, max| {
        calls += 1;
        load(&objects, id, max)
    });
    assert!(matches!(
        result,
        Err(VerifyError::PayloadLimit { len: 3, limit: 2 })
    ));
    assert_eq!(calls, 1);
}

#[test]
fn missing_or_oversized_objects_cannot_yield_partial_data() {
    let (plan, mut objects) = memory_plan(b"hello");
    objects.remove(&plan.object.chunks[0]);
    assert!(matches!(
        read_tree(plan.object.root, 5, |id, max| load(&objects, id, max)),
        Err(VerifyError::Load("missing"))
    ));
    let result = verify_tree::<(), _>(plan.object.root, 5, |_, _| Ok(vec![0; MAX_NODE_SIZE + 1]));
    assert!(matches!(result, Err(VerifyError::Integrity(_))));
}
