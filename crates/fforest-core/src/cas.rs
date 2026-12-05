//! Pure FMT-CAS-1 framing and validation (BD-061, plan section 12.4).
//!
//! Payloads use raw 4 MiB leaves and fanout-16 nodes. A node is its level,
//! little-endian u64 payload length and ordered child digests, without a count.
//! Even one leaf has a level-1 parent. The empty root is nine zero bytes.
//! The resolver's byte limit lets each closure reject oversized objects before
//! allocating. This module owns no filesystem, clock, environment or runtime.

use crate::ids::Digest32;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const CHUNK_SIZE: usize = 4_194_304;
pub const FANOUT: usize = 16;
pub const HEADER_SIZE: usize = 9;
pub const MAX_NODE_SIZE: usize = HEADER_SIZE + 32 * FANOUT;
pub const MAX_LEVEL: u8 = 11;
pub const LEAF_CONTEXT: &str = "FMT-CAS-1/leaf";
pub const NODE_CONTEXT: &str = "FMT-CAS-1/node";

/// A derived view, not an admission token. The chunk list preserves payload order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CasObject {
    pub root: Digest32,
    pub len: u64,
    pub chunks: Vec<Digest32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CasError {
    Node(&'static str),
    LeafLength(usize),
    NonFinalShortLeaf,
    DigestMismatch {
        expected: Digest32,
        actual: Digest32,
    },
    LengthMismatch {
        expected: u64,
        actual: u64,
    },
    LengthOverflow,
}
impl CasError {
    pub const fn code(&self) -> u16 {
        218
    }
    pub const fn exit_code(&self) -> u8 {
        8
    }
    pub fn to_refusal(
        &self,
        where_: impl Into<String>,
    ) -> Result<crate::refusal::Refusal, crate::refusal::RefusalError> {
        crate::refusal::Refusal::at(crate::refusal::REF_218, where_)
    }
}
impl fmt::Display for CasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FFOREST-REF-218 DigestMismatch: ")?;
        match self {
            Self::Node(reason) => write!(f, "invalid CAS node: {reason}"),
            Self::LeafLength(len) => write!(f, "CAS leaf length {len} is outside 1..={CHUNK_SIZE}"),
            Self::NonFinalShortLeaf => f.write_str("a short CAS leaf must be the final leaf"),
            Self::DigestMismatch { expected, actual } => {
                write!(f, "CAS address {expected} contains {actual}")
            }
            Self::LengthMismatch { expected, actual } => {
                write!(f, "CAS subtree length {actual}, expected {expected}")
            }
            Self::LengthOverflow => f.write_str("CAS payload length exceeds u64"),
        }
    }
}
impl std::error::Error for CasError {}

/// Resource limits are distinct from malformed data. The caller chooses its
/// budget; no smaller maximum is added to the persisted format.
#[derive(Debug)]
pub enum VerifyError<E> {
    Integrity(CasError),
    Load(E),
    PayloadLimit { len: u64, limit: u64 },
}
impl<E> From<CasError> for VerifyError<E> {
    fn from(value: CasError) -> Self {
        Self::Integrity(value)
    }
}
impl<E: fmt::Display> fmt::Display for VerifyError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integrity(e) => e.fmt(f),
            Self::Load(e) => write!(f, "cannot read CAS object: {e}"),
            Self::PayloadLimit { len, limit } => {
                write!(f, "CAS payload {len} exceeds caller budget {limit}")
            }
        }
    }
}
impl<E: std::error::Error + 'static> std::error::Error for VerifyError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Integrity(e) => Some(e),
            Self::Load(e) => Some(e),
            Self::PayloadLimit { .. } => None,
        }
    }
}

/// A locally checked node. Full verification also checks each child and the
/// root's minimum height; an intermediate rightmost node can have one child.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    level: u8,
    len: u64,
    children: Vec<Digest32>,
}
impl Node {
    pub fn new(level: u8, len: u64, children: Vec<Digest32>) -> Result<Self, CasError> {
        if level == 0 {
            if len != 0 || !children.is_empty() {
                return Err(CasError::Node("level zero is only the empty root"));
            }
        } else {
            if level > MAX_LEVEL {
                return Err(CasError::Node("level cannot address a u64 payload"));
            }
            if len == 0 {
                return Err(CasError::Node("nonempty levels require a positive length"));
            }
            let expected = u128::from(len).div_ceil(capacity(level - 1));
            if expected == 0 || expected > FANOUT as u128 || children.len() as u128 != expected {
                return Err(CasError::Node(
                    "child count does not match level and payload length",
                ));
            }
        }
        Ok(Self {
            level,
            len,
            children,
        })
    }
    pub const fn level(&self) -> u8 {
        self.level
    }
    pub const fn len(&self) -> u64 {
        self.len
    }
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn children(&self) -> &[Digest32] {
        &self.children
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER_SIZE + 32 * self.children.len());
        bytes.push(self.level);
        bytes.extend_from_slice(&self.len.to_le_bytes());
        for child in &self.children {
            bytes.extend_from_slice(&child.0);
        }
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, CasError> {
        if bytes.len() < HEADER_SIZE || bytes.len() > MAX_NODE_SIZE {
            return Err(CasError::Node("body length is outside the node bounds"));
        }
        if !(bytes.len() - HEADER_SIZE).is_multiple_of(32) {
            return Err(CasError::Node(
                "body has a truncated digest or trailing bytes",
            ));
        }
        let len = u64::from_le_bytes(bytes[1..9].try_into().expect("checked header"));
        let children = bytes[9..]
            .as_chunks::<32>()
            .0
            .iter()
            .map(|chunk| Digest32(*chunk))
            .collect();
        Self::new(bytes[0], len, children)
    }
    pub fn digest(&self) -> Digest32 {
        node_digest(&self.encode())
    }
}

fn capacity(level: u8) -> u128 {
    // Called only after the level bound is checked; level 0 is one leaf.
    CHUNK_SIZE as u128 * (FANOUT as u128).pow(u32::from(level))
}

pub fn root_level(len: u64) -> u8 {
    if len == 0 {
        return 0;
    }
    let mut level = 1;
    while u128::from(len) > capacity(level) {
        level += 1;
    }
    level
}

pub fn leaf_digest(bytes: &[u8]) -> Result<Digest32, CasError> {
    if bytes.is_empty() || bytes.len() > CHUNK_SIZE {
        return Err(CasError::LeafLength(bytes.len()));
    }
    Ok(Digest32::derive(LEAF_CONTEXT, bytes))
}
pub fn node_digest(bytes: &[u8]) -> Digest32 {
    Digest32::derive(NODE_CONTEXT, bytes)
}

pub fn verify_leaf(expected: Digest32, bytes: &[u8]) -> Result<(), CasError> {
    let actual = leaf_digest(bytes)?;
    if actual != expected {
        return Err(CasError::DigestMismatch { expected, actual });
    }
    Ok(())
}
pub fn verify_node(expected: Digest32, bytes: &[u8]) -> Result<Node, CasError> {
    // Bounds and shape before hashing any untrusted oversized buffer.
    let node = Node::decode(bytes)?;
    let actual = node_digest(bytes);
    if actual != expected {
        return Err(CasError::DigestMismatch { expected, actual });
    }
    Ok(node)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedNode {
    pub digest: Digest32,
    pub bytes: Vec<u8>,
}
/// Nodes are in increasing level order, with the root last. Leaves are supplied
/// separately so a writer need retain only one 4 MiB buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildPlan {
    pub object: CasObject,
    pub nodes: Vec<EncodedNode>,
}

#[derive(Clone, Debug, Default)]
pub struct Builder {
    leaves: Vec<(Digest32, u64)>,
    len: u64,
    short: bool,
}
impl Builder {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push_leaf(&mut self, bytes: &[u8]) -> Result<Digest32, CasError> {
        let digest = leaf_digest(bytes)?;
        self.push_leaf_ref(digest, bytes.len() as u64)?;
        Ok(digest)
    }
    /// Admit only the length/position of an already addressed leaf. This does
    /// not prove its bytes exist; the resolver verifies that at the read boundary.
    pub fn push_leaf_ref(&mut self, digest: Digest32, len: u64) -> Result<(), CasError> {
        if len == 0 || len > CHUNK_SIZE as u64 {
            return Err(CasError::LeafLength(
                usize::try_from(len).unwrap_or(usize::MAX),
            ));
        }
        if self.short {
            return Err(CasError::NonFinalShortLeaf);
        }
        let total = self.len.checked_add(len).ok_or(CasError::LengthOverflow)?;
        self.leaves.push((digest, len));
        self.len = total;
        self.short = len < CHUNK_SIZE as u64;
        Ok(())
    }
    pub const fn len(&self) -> u64 {
        self.len
    }
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn finish(self) -> Result<BuildPlan, CasError> {
        let chunks = self.leaves.iter().map(|(id, _)| *id).collect();
        let mut nodes = Vec::new();
        let mut current = self.leaves;
        if current.is_empty() {
            let bytes = Node::new(0, 0, Vec::new())?.encode();
            let digest = node_digest(&bytes);
            nodes.push(EncodedNode { digest, bytes });
            return Ok(BuildPlan {
                object: CasObject {
                    root: digest,
                    len: 0,
                    chunks,
                },
                nodes,
            });
        }
        let mut level = 1;
        loop {
            let mut next = Vec::with_capacity(current.len().div_ceil(FANOUT));
            for group in current.chunks(FANOUT) {
                let len = group
                    .iter()
                    .try_fold(0u64, |sum, (_, len)| sum.checked_add(*len))
                    .ok_or(CasError::LengthOverflow)?;
                let node = Node::new(level, len, group.iter().map(|(id, _)| *id).collect())?;
                let bytes = node.encode();
                let digest = node_digest(&bytes);
                nodes.push(EncodedNode { digest, bytes });
                next.push((digest, len));
            }
            if next.len() == 1 {
                return Ok(BuildPlan {
                    object: CasObject {
                        root: next[0].0,
                        len: self.len,
                        chunks,
                    },
                    nodes,
                });
            }
            current = next;
            level += 1;
        }
    }
}

pub fn root(payload: &[u8]) -> Result<Digest32, CasError> {
    let mut builder = Builder::new();
    for chunk in payload.chunks(CHUNK_SIZE) {
        builder.push_leaf(chunk)?;
    }
    Ok(builder.finish()?.object.root)
}

/// Verified logical object and the unique addresses GC must retain. Repeated
/// leaf references remain repeated in object.chunks but occur once in objects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedTree {
    pub object: CasObject,
    pub objects: BTreeSet<Digest32>,
}

/// The resolver must return the entire object, refusing a body larger than
/// max_bytes before allocating it. No verified payload is returned on failure.
pub fn verify_tree<E, F>(
    root: Digest32,
    max_payload_len: u64,
    resolver: F,
) -> Result<VerifiedTree, VerifyError<E>>
where
    F: FnMut(Digest32, usize) -> Result<Vec<u8>, E>,
{
    walk(root, max_payload_len, resolver, None).map(|(tree, _)| tree)
}

/// Collect a bounded payload privately and return it only after the complete
/// tree verifies. The caller's limit is also capped by this target's usize.
pub fn read_tree<E, F>(
    root: Digest32,
    max_payload_len: u64,
    resolver: F,
) -> Result<(VerifiedTree, Vec<u8>), VerifyError<E>>
where
    F: FnMut(Digest32, usize) -> Result<Vec<u8>, E>,
{
    let limit = max_payload_len.min(usize::MAX as u64);
    walk(root, limit, resolver, Some(0..limit))
}

/// Verify the entire object while collecting at most `length` bytes starting
/// at `offset`. A read that reaches or starts beyond EOF is short. The root's
/// full payload length remains subject to `max_payload_len` even for an empty
/// window. The returned metadata describes the complete object.
pub fn read_tree_range<E, F>(
    root: Digest32,
    max_payload_len: u64,
    offset: u64,
    length: usize,
    resolver: F,
) -> Result<(VerifiedTree, Vec<u8>), VerifyError<E>>
where
    F: FnMut(Digest32, usize) -> Result<Vec<u8>, E>,
{
    let end = offset.saturating_add(length as u64);
    walk(root, max_payload_len, resolver, Some(offset..end))
}

struct Walker<F> {
    resolver: F,
    window: Option<std::ops::Range<u64>>,
    position: u64,
    payload: Vec<u8>,
    chunks: Vec<Digest32>,
    objects: BTreeSet<Digest32>,
    nodes: BTreeMap<Digest32, Node>,
    leaf_lengths: BTreeMap<Digest32, u64>,
    last_leaf: Option<(Digest32, Vec<u8>)>,
}

fn walk<E, F>(
    root: Digest32,
    limit: u64,
    mut resolver: F,
    window: Option<std::ops::Range<u64>>,
) -> Result<(VerifiedTree, Vec<u8>), VerifyError<E>>
where
    F: FnMut(Digest32, usize) -> Result<Vec<u8>, E>,
{
    let bytes = resolver(root, MAX_NODE_SIZE).map_err(VerifyError::Load)?;
    let node = verify_node(root, &bytes)?;
    if node.len > limit {
        return Err(VerifyError::PayloadLimit {
            len: node.len,
            limit,
        });
    }
    if node.level != root_level(node.len) {
        return Err(CasError::Node("root has a nonminimal level").into());
    }
    let leaf_count = node.len.div_ceil(CHUNK_SIZE as u64);
    if usize::try_from(leaf_count).is_err() {
        return Err(VerifyError::PayloadLimit {
            len: node.len,
            limit: usize::MAX as u64,
        });
    }
    let mut walker = Walker {
        resolver,
        window,
        position: 0,
        payload: Vec::new(),
        chunks: Vec::new(),
        objects: BTreeSet::new(),
        nodes: BTreeMap::new(),
        leaf_lengths: BTreeMap::new(),
        last_leaf: None,
    };
    walker.nodes.insert(root, node.clone());
    walker.visit_node(root, node.level, node.len)?;
    if walker.chunks.len() as u64 != leaf_count {
        return Err(CasError::Node("tree leaf count differs from payload length").into());
    }
    let object = CasObject {
        root,
        len: node.len,
        chunks: walker.chunks,
    };
    Ok((
        VerifiedTree {
            object,
            objects: walker.objects,
        },
        walker.payload,
    ))
}

impl<F> Walker<F> {
    fn visit_node<E>(&mut self, id: Digest32, level: u8, len: u64) -> Result<(), VerifyError<E>>
    where
        F: FnMut(Digest32, usize) -> Result<Vec<u8>, E>,
    {
        let node = if let Some(node) = self.nodes.get(&id) {
            node.clone()
        } else {
            let bytes = (self.resolver)(id, MAX_NODE_SIZE).map_err(VerifyError::Load)?;
            let node = verify_node(id, &bytes)?;
            self.nodes.insert(id, node.clone());
            node
        };
        self.objects.insert(id);
        if node.level != level {
            return Err(CasError::Node("child level must be parent level minus one").into());
        }
        if node.len != len {
            return Err(CasError::LengthMismatch {
                expected: len,
                actual: node.len,
            }
            .into());
        }
        if level == 0 {
            return Ok(());
        }
        let cap = capacity(level - 1);
        let mut remaining = u128::from(len);
        for child in node.children {
            let child_len = remaining.min(cap) as u64;
            remaining -= u128::from(child_len);
            if level == 1 {
                self.visit_leaf(child, child_len)?;
            } else {
                self.visit_node(child, level - 1, child_len)?;
            }
        }
        if remaining != 0 {
            return Err(CasError::Node("children do not cover the node length").into());
        }
        Ok(())
    }

    fn visit_leaf<E>(&mut self, id: Digest32, len: u64) -> Result<(), VerifyError<E>>
    where
        F: FnMut(Digest32, usize) -> Result<Vec<u8>, E>,
    {
        // Each occurrence advances the logical position, including repeated
        // children. Local slice bounds fit usize because a leaf fits CHUNK_SIZE.
        let start = self.position;
        self.position += len;
        let slice = self.window.as_ref().and_then(|window| {
            let lo = window.start.max(start);
            let hi = window.end.min(self.position);
            (lo < hi).then(|| (lo - start) as usize..(hi - start) as usize)
        });
        self.objects.insert(id);
        if let Some(previous) = self.leaf_lengths.get(&id) {
            if *previous != len {
                return Err(CasError::LengthMismatch {
                    expected: len,
                    actual: *previous,
                }
                .into());
            }
            if slice.is_none() {
                self.chunks.push(id);
                return Ok(());
            }
        }
        if let (Some(slice), Some((last_id, bytes))) = (&slice, &self.last_leaf)
            && *last_id == id
        {
            self.payload.extend_from_slice(&bytes[slice.clone()]);
            self.chunks.push(id);
            return Ok(());
        }
        let bytes = (self.resolver)(id, len as usize).map_err(VerifyError::Load)?;
        verify_leaf(id, &bytes)?;
        if bytes.len() as u64 != len {
            return Err(CasError::LengthMismatch {
                expected: len,
                actual: bytes.len() as u64,
            }
            .into());
        }
        self.leaf_lengths.insert(id, len);
        if let Some(slice) = slice {
            self.payload.extend_from_slice(&bytes[slice]);
            self.last_leaf = Some((id, bytes));
        }
        self.chunks.push(id);
        Ok(())
    }
}

#[cfg(test)]
#[path = "cas/tests.rs"]
mod tests;
