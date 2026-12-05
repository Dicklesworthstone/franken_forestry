//! Bounded direct provenance and verified edge payloads (§7.4, BD-044).
//!
//! A stored node contains at most 64 inline edges, or a CAS root for its edge
//! payload. Decoding that node checks its shape, not the referenced CAS data.
//! `resolve` authenticates supplied payload bytes and returns the complete,
//! canonical edge roster. S1 owns storage and claim-record lookup; this module
//! does no I/O and does not certify human-act or document references.

use super::evidence::EdgeKind;
use fforest_core::canonical::{self, Canonical, Error, Value, obj, require_fields};
use fforest_core::cas::{self, CasError};
use fforest_core::ids::{ClaimId, Digest32, DocRef, HumanActId};
use fforest_core::refusal::{REF_110, REF_218, Refusal};
use std::{borrow::Cow, fmt};

pub const INLINE_EDGE_LIMIT: usize = 64;
pub const EDGE_BYTES: usize = 33;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProvenanceError {
    Canonical(Error),
    Cas(CasError),
    EdgeLength {
        bytes: usize,
    },
    UnknownEdgeKind {
        tag: u8,
    },
    DuplicateEdge {
        at: usize,
    },
    OutOfOrder {
        at: usize,
    },
    TooManyInline {
        count: usize,
    },
    MixedStorage,
    MissingSpill,
    UnexpectedSpill,
    SpillTooSmall {
        count: usize,
    },
    SpillDigest {
        expected: Digest32,
        actual: Digest32,
    },
    LengthOverflow,
}
impl From<Error> for ProvenanceError {
    fn from(value: Error) -> Self {
        Self::Canonical(value)
    }
}
impl From<CasError> for ProvenanceError {
    fn from(value: CasError) -> Self {
        Self::Cas(value)
    }
}
impl fmt::Display for ProvenanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Canonical(e) => e.fmt(f),
            Self::Cas(e) => e.fmt(f),
            Self::EdgeLength { bytes } => write!(f, "invalid provenance edge byte length {bytes}"),
            Self::UnknownEdgeKind { tag } => write!(f, "unknown provenance edge tag {tag}"),
            Self::DuplicateEdge { at } => write!(f, "duplicate provenance edge at {at}"),
            Self::OutOfOrder { at } => write!(f, "provenance edges are not canonical at {at}"),
            Self::TooManyInline { count } => write!(
                f,
                "{count} edges exceed the inline limit {INLINE_EDGE_LIMIT}"
            ),
            Self::MixedStorage => {
                f.write_str("provenance cannot contain both inline and spilled edges")
            }
            Self::MissingSpill => f.write_str("the referenced provenance edge payload is required"),
            Self::UnexpectedSpill => {
                f.write_str("inline provenance must not receive a spill payload")
            }
            Self::SpillTooSmall { count } => write!(f, "{count} edges must be stored inline"),
            Self::SpillDigest { expected, actual } => write!(
                f,
                "provenance payload addresses {actual}, expected {expected}"
            ),
            Self::LengthOverflow => f.write_str("provenance payload length exceeds usize"),
        }
    }
}
impl std::error::Error for ProvenanceError {}
impl ProvenanceError {
    /// Malformed persisted provenance is a canonical-data failure.
    pub const fn code(&self) -> u16 {
        218
    }
    pub fn to_refusal(&self) -> Refusal {
        Refusal::at(REF_218, "claim.provenance").expect("fixed provenance integrity refusal")
    }
    /// A caller constructing a node from verb arguments reports shape errors
    /// as usage failures instead of mislabelling them as corrupted storage.
    pub fn usage_refusal(&self) -> Refusal {
        Refusal::at(REF_110, "claim.provenance").expect("fixed provenance argument refusal")
    }
}

/// One direct input edge. Its canonical record is the raw 32-byte ClaimId
/// followed by the declaration-order tag: Value=0, Selection=1, Audit=2.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProvenanceEdge {
    pub input: ClaimId,
    pub kind: EdgeKind,
}

impl ProvenanceEdge {
    pub fn encode(self) -> [u8; EDGE_BYTES] {
        let mut bytes = [0; EDGE_BYTES];
        bytes[..32].copy_from_slice(&self.input.0.0);
        bytes[32] = match self.kind {
            EdgeKind::Value => 0,
            EdgeKind::Selection => 1,
            EdgeKind::Audit => 2,
        };
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, ProvenanceError> {
        if bytes.len() != EDGE_BYTES {
            return Err(ProvenanceError::EdgeLength { bytes: bytes.len() });
        }
        let kind = match bytes[32] {
            0 => EdgeKind::Value,
            1 => EdgeKind::Selection,
            2 => EdgeKind::Audit,
            tag => return Err(ProvenanceError::UnknownEdgeKind { tag }),
        };
        Ok(Self {
            input: ClaimId(Digest32(
                bytes[..32].try_into().expect("checked digest width"),
            )),
            kind,
        })
    }
}

impl Canonical for ProvenanceEdge {
    fn to_value(&self) -> Value {
        let kind = match self.kind {
            EdgeKind::Value => "Value",
            EdgeKind::Selection => "Selection",
            EdgeKind::Audit => "Audit",
        };
        obj([("input", self.input.to_value()), ("kind", Value::str(kind))])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["input", "kind"])?;
        let kind = match value.get("kind").and_then(Value::as_str) {
            Some("Value") => EdgeKind::Value,
            Some("Selection") => EdgeKind::Selection,
            Some("Audit") => EdgeKind::Audit,
            _ => return Err(Error::new(0, "unknown provenance EdgeKind")),
        };
        Ok(Self {
            input: ClaimId::from_value(value.get("input").expect("checked field"))?,
            kind,
        })
    }
}

fn check_next(
    previous: ProvenanceEdge,
    next: ProvenanceEdge,
    at: usize,
) -> Result<(), ProvenanceError> {
    if previous == next {
        return Err(ProvenanceError::DuplicateEdge { at });
    }
    if previous.encode() > next.encode() {
        return Err(ProvenanceError::OutOfOrder { at });
    }
    Ok(())
}

fn check_edges(edges: &[ProvenanceEdge]) -> Result<(), ProvenanceError> {
    for (at, pair) in edges.windows(2).enumerate() {
        check_next(pair[0], pair[1], at + 1)?;
    }
    Ok(())
}

/// Encode an already sorted, unique edge roster. It never silently repairs
/// a persisted roster's order or drops a duplicate.
pub fn encode_edges(edges: &[ProvenanceEdge]) -> Result<Vec<u8>, ProvenanceError> {
    check_edges(edges)?;
    let size = edges
        .len()
        .checked_mul(EDGE_BYTES)
        .ok_or(ProvenanceError::LengthOverflow)?;
    let mut payload = Vec::with_capacity(size);
    for edge in edges {
        payload.extend_from_slice(&edge.encode());
    }
    Ok(payload)
}

/// The payload has no independent count field: its size determines the count.
/// Check every record before allocating the returned roster. Callers bound
/// total input bytes at their I/O boundary.
pub fn decode_edges(payload: &[u8]) -> Result<Vec<ProvenanceEdge>, ProvenanceError> {
    if !payload.len().is_multiple_of(EDGE_BYTES) {
        return Err(ProvenanceError::EdgeLength {
            bytes: payload.len(),
        });
    }
    let mut previous = None;
    for (at, bytes) in payload.as_chunks::<EDGE_BYTES>().0.iter().enumerate() {
        let next = ProvenanceEdge::decode(bytes.as_slice())?;
        if let Some(prior) = previous {
            check_next(prior, next, at)?;
        }
        previous = Some(next);
    }
    Ok(payload
        .as_chunks::<EDGE_BYTES>()
        .0
        .iter()
        .map(|bytes| {
            ProvenanceEdge::decode(bytes.as_slice()).expect("records validated before allocation")
        })
        .collect())
}

/// FMT-CAS-1 over the exact concatenation of the canonical 33-byte records.
pub fn cas_edges_root(edges: &[ProvenanceEdge]) -> Result<Digest32, ProvenanceError> {
    Ok(cas::root(&encode_edges(edges)?)?)
}

/// Immutable stored metadata. Only `resolve` exposes a complete edge roster;
/// `inline_edges` is explicitly the bounded inline part of the stored form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProvenanceNode {
    edges: Vec<ProvenanceEdge>,
    cas_edges: Option<Digest32>,
    transform: Digest32,
    human_acts: Vec<HumanActId>,
    docs: Vec<DocRef>,
}

/// A node and the payload S1 must retain before committing a spilled node.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedProvenance {
    node: ProvenanceNode,
    spill: Option<Vec<u8>>,
}
impl PreparedProvenance {
    pub fn node(&self) -> &ProvenanceNode {
        &self.node
    }
    pub fn spill_payload(&self) -> Option<&[u8]> {
        self.spill.as_deref()
    }
    pub fn into_parts(self) -> (ProvenanceNode, Option<Vec<u8>>) {
        (self.node, self.spill)
    }
    pub fn resolve(&self) -> Result<ResolvedProvenance<'_>, ProvenanceError> {
        self.node.resolve(self.spill_payload())
    }
}

/// The complete checked direct-input roster, borrowed for inline nodes and
/// owned after decoding a spill. Referenced ClaimIds still need their caller's
/// claim-store lookup; this proves edge bytes and storage form only.
#[derive(Clone, Debug)]
pub struct ResolvedProvenance<'a> {
    node: &'a ProvenanceNode,
    edges: Cow<'a, [ProvenanceEdge]>,
}
impl ResolvedProvenance<'_> {
    pub fn node(&self) -> &ProvenanceNode {
        self.node
    }
    pub fn edges(&self) -> &[ProvenanceEdge] {
        &self.edges
    }
    /// Value and Selection both influence evidence. Audit remains present in
    /// `edges()` so a confidentiality join cannot discard it accidentally.
    pub fn class_inputs(&self) -> impl Iterator<Item = &ProvenanceEdge> {
        self.edges
            .iter()
            .filter(|edge| edge.kind != EdgeKind::Audit)
    }
}

impl ProvenanceNode {
    /// Sort direct input edges by their 33-byte canonical records, reject
    /// duplicate edges, and spill precisely when the roster exceeds 64.
    pub fn from_edges(
        mut edges: Vec<ProvenanceEdge>,
        transform: Digest32,
        human_acts: Vec<HumanActId>,
        docs: Vec<DocRef>,
    ) -> Result<PreparedProvenance, ProvenanceError> {
        edges.sort_unstable_by_key(|edge| edge.encode());
        check_edges(&edges)?;
        let (inline, cas_edges, spill) = if edges.len() > INLINE_EDGE_LIMIT {
            let payload = encode_edges(&edges)?;
            let root = cas::root(&payload)?;
            (Vec::new(), Some(root), Some(payload))
        } else {
            (edges, None, None)
        };
        let node = Self {
            edges: inline,
            cas_edges,
            transform,
            human_acts,
            docs,
        };
        node.check_shape()?;
        Ok(PreparedProvenance { node, spill })
    }

    pub(crate) fn from_decoded_parts(
        edges: Vec<ProvenanceEdge>,
        cas_edges: Option<Digest32>,
        transform: Digest32,
        human_acts: Vec<HumanActId>,
        docs: Vec<DocRef>,
    ) -> Result<Self, ProvenanceError> {
        let node = Self {
            edges,
            cas_edges,
            transform,
            human_acts,
            docs,
        };
        node.check_shape()?;
        Ok(node)
    }

    pub fn inline_edges(&self) -> &[ProvenanceEdge] {
        &self.edges
    }
    pub fn cas_edges(&self) -> Option<Digest32> {
        self.cas_edges
    }
    pub fn transform(&self) -> Digest32 {
        self.transform
    }
    pub fn human_acts(&self) -> &[HumanActId] {
        &self.human_acts
    }
    pub fn docs(&self) -> &[DocRef] {
        &self.docs
    }

    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::to_bytes(self).expect("immutable provenance node was shape-checked")
    }

    /// Decode the stored node shape. A CAS reference is unresolved metadata
    /// until `resolve` checks its supplied payload; no CAS lookup is implicit.
    pub fn from_p8(bytes: &[u8]) -> Result<Self, ProvenanceError> {
        Ok(canonical::from_bytes(bytes)?)
    }

    pub fn resolve<'a>(
        &'a self,
        spill_payload: Option<&[u8]>,
    ) -> Result<ResolvedProvenance<'a>, ProvenanceError> {
        let edges = match (self.cas_edges, spill_payload) {
            (None, None) => Cow::Borrowed(self.edges.as_slice()),
            (None, Some(_)) => return Err(ProvenanceError::UnexpectedSpill),
            (Some(_), None) => return Err(ProvenanceError::MissingSpill),
            (Some(expected), Some(payload)) => {
                if payload.len() % EDGE_BYTES != 0 {
                    return Err(ProvenanceError::EdgeLength {
                        bytes: payload.len(),
                    });
                }
                let count = payload.len() / EDGE_BYTES;
                if count <= INLINE_EDGE_LIMIT {
                    return Err(ProvenanceError::SpillTooSmall { count });
                }
                let actual = cas::root(payload)?;
                if actual != expected {
                    return Err(ProvenanceError::SpillDigest { expected, actual });
                }
                Cow::Owned(decode_edges(payload)?)
            }
        };
        Ok(ResolvedProvenance { node: self, edges })
    }

    fn check_shape(&self) -> Result<(), ProvenanceError> {
        if self.cas_edges.is_some() && !self.edges.is_empty() {
            return Err(ProvenanceError::MixedStorage);
        }
        if self.edges.len() > INLINE_EDGE_LIMIT {
            return Err(ProvenanceError::TooManyInline {
                count: self.edges.len(),
            });
        }
        check_edges(&self.edges)?;
        canonical::to_bytes(&self.human_acts)?;
        canonical::to_bytes(&self.docs)?;
        Ok(())
    }
}

impl Canonical for ProvenanceNode {
    fn to_value(&self) -> Value {
        obj([
            ("edges", self.edges.to_value()),
            ("cas_edges", self.cas_edges.to_value()),
            ("transform", self.transform.to_value()),
            ("human_acts", self.human_acts.to_value()),
            ("docs", self.docs.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &["edges", "cas_edges", "transform", "human_acts", "docs"],
        )?;
        let edges = value.get("edges").expect("checked field");
        let rows = edges
            .as_array()
            .ok_or_else(|| Error::new(0, "provenance edges must be an array"))?;
        if rows.len() > INLINE_EDGE_LIMIT {
            return Err(Error::new(0, "provenance exceeds the inline edge limit"));
        }
        let node = Self {
            edges: Vec::<ProvenanceEdge>::from_value(edges)?,
            cas_edges: Option::<Digest32>::from_value(
                value.get("cas_edges").expect("checked field"),
            )?,
            transform: Digest32::from_value(value.get("transform").expect("checked field"))?,
            human_acts: Vec::<HumanActId>::from_value(
                value.get("human_acts").expect("checked field"),
            )?,
            docs: Vec::<DocRef>::from_value(value.get("docs").expect("checked field"))?,
        };
        node.check_shape()
            .map_err(|e| Error::new(0, e.to_string()))?;
        Ok(node)
    }
}

#[cfg(test)]
mod tests;
