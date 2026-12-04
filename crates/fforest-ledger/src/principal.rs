//! Execution-principal index projection (`ADR-LEDGER-05`, BD-065; built on BD-064's `CellProjection`).
//!
//! Keeps exact `LedgerRecord.author` attribution (including `Principal::Agent.session`) queryable
//! separately from procedure-keyed `SegmentKey` evidence. Display names are never used as keys,
//! and v1 `LegacyAuthorSegment` bodies are never indexed under `SegmentKey`.
//!
//! This is a disposable in-memory projection (INV-LEDGER-3): drop-and-rebuild at any anchor is
//! byte-identical, every answer carries its `Anchor` and `WorldKind`, and projections are never
//! consulted as commit authority.

use crate::ledger::{LedgerRecord, RecordKind, record_digest};
use crate::projection::{Anchored, CellProjection, Projection, ProjectionError};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{Digest32, LedgerCell, Principal, SessionId};
use fforest_verify::forecast::{SegmentKey, StoredSegment};
use std::collections::BTreeMap;

const KIND_NAMES: [&str; 10] = [
    "ClaimCommit",
    "Supersede",
    "Registration",
    "Resolution",
    "HumanAct",
    "Witness",
    "Amend",
    "Investigation",
    "Settlement",
    "SnapshotImport",
];

fn encode_kind(kind: RecordKind) -> Value {
    match kind {
        RecordKind::ClaimCommit => Value::str(KIND_NAMES[0]),
        RecordKind::Supersede => Value::str(KIND_NAMES[1]),
        RecordKind::Registration => Value::str(KIND_NAMES[2]),
        RecordKind::Resolution => Value::str(KIND_NAMES[3]),
        RecordKind::HumanAct => Value::str(KIND_NAMES[4]),
        RecordKind::Witness => Value::str(KIND_NAMES[5]),
        RecordKind::Amend => Value::str(KIND_NAMES[6]),
        RecordKind::Investigation => Value::str(KIND_NAMES[7]),
        RecordKind::Settlement => Value::str(KIND_NAMES[8]),
        RecordKind::SnapshotImport => Value::str(KIND_NAMES[9]),
        RecordKind::Custom(n) => Value::object([("Custom", n.to_value())]),
    }
}

fn decode_kind(value: &Value) -> Result<RecordKind, canonical::Error> {
    if let Some(name) = value.as_str() {
        return match name {
            "ClaimCommit" => Ok(RecordKind::ClaimCommit),
            "Supersede" => Ok(RecordKind::Supersede),
            "Registration" => Ok(RecordKind::Registration),
            "Resolution" => Ok(RecordKind::Resolution),
            "HumanAct" => Ok(RecordKind::HumanAct),
            "Witness" => Ok(RecordKind::Witness),
            "Amend" => Ok(RecordKind::Amend),
            "Investigation" => Ok(RecordKind::Investigation),
            "Settlement" => Ok(RecordKind::Settlement),
            "SnapshotImport" => Ok(RecordKind::SnapshotImport),
            _ => Err(canonical::Error::new(
                0,
                format!("unknown record kind `{name}`"),
            )),
        };
    }
    canonical::require_fields(value, &["Custom"])?;
    let n = u16::from_value(value.get("Custom").expect("checked"))?;
    Ok(RecordKind::Custom(n))
}

fn extract_v2_segment(body: &[u8]) -> Option<SegmentKey> {
    let val = canonical::decode(body).ok()?;
    if let Ok(StoredSegment::V2(key)) = StoredSegment::from_value(&val) {
        return Some(key);
    }
    if let Some(seg) = val.get("segment")
        && let Ok(key) = SegmentKey::from_value(seg)
    {
        return Some(key);
    }
    SegmentKey::from_value(&val).ok()
}

/// One cell-local record attribution entry captured by [`ExecutionPrincipalIndex`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrincipalEntry {
    pub seq: u64,
    pub record: Digest32,
    pub kind: RecordKind,
    pub author: Option<Principal>,
    pub segment: Option<SegmentKey>,
}

impl Canonical for PrincipalEntry {
    fn to_value(&self) -> Value {
        Value::object([
            (
                "author",
                self.author
                    .as_ref()
                    .map_or(Value::Null, Canonical::to_value),
            ),
            ("kind", encode_kind(self.kind)),
            ("record", self.record.to_value()),
            (
                "segment",
                self.segment
                    .as_ref()
                    .map_or(Value::Null, Canonical::to_value),
            ),
            ("seq", self.seq.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        canonical::require_fields(value, &["author", "kind", "record", "segment", "seq"])?;
        let seq = u64::from_value(value.get("seq").expect("checked"))?;
        let record = Digest32::from_value(value.get("record").expect("checked"))?;
        let kind = decode_kind(value.get("kind").expect("checked"))?;
        let author = match value.get("author").expect("checked") {
            Value::Null => None,
            other => Some(Principal::from_value(other)?),
        };
        let segment = match value.get("segment").expect("checked") {
            Value::Null => None,
            other => Some(SegmentKey::from_value(other)?),
        };
        Ok(Self {
            seq,
            record,
            kind,
            author,
            segment,
        })
    }
}

/// Per-cell state of [`ExecutionPrincipalIndex`].
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExecutionPrincipalState {
    last_seq: u64,
    entries: Vec<PrincipalEntry>,
}

impl ExecutionPrincipalState {
    pub fn last_seq(&self) -> u64 {
        self.last_seq
    }

    pub fn entries(&self) -> &[PrincipalEntry] {
        &self.entries
    }
}

impl Canonical for ExecutionPrincipalState {
    fn to_value(&self) -> Value {
        Value::object([
            (
                "entries",
                Value::Array(self.entries.iter().map(Canonical::to_value).collect()),
            ),
            ("last_seq", self.last_seq.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        canonical::require_fields(value, &["entries", "last_seq"])?;
        let last_seq = u64::from_value(value.get("last_seq").expect("checked"))?;
        let raw_entries = value
            .get("entries")
            .and_then(Value::as_array)
            .ok_or_else(|| canonical::Error::new(0, "entries must be an array"))?;
        let mut entries = Vec::with_capacity(raw_entries.len());
        for (idx, item) in raw_entries.iter().enumerate() {
            let entry = PrincipalEntry::from_value(item)?;
            if entry.seq != idx as u64 + 1 {
                return Err(canonical::Error::new(
                    0,
                    "execution principal entries must be 1-based consecutive sequences",
                ));
            }
            entries.push(entry);
        }
        if entries.len() as u64 != last_seq {
            return Err(canonical::Error::new(
                0,
                "execution principal entry count disagrees with last_seq",
            ));
        }
        Ok(Self { last_seq, entries })
    }
}

/// Projection of `LedgerRecord.author` and optional v2 `SegmentKey` (BD-065, INV-LEDGER-3).
pub struct ExecutionPrincipalIndex;

impl CellProjection for ExecutionPrincipalIndex {
    type State = ExecutionPrincipalState;
    const NAME: &'static str = "execution-principals/v1";

    fn initial(_cell: LedgerCell) -> Self::State {
        ExecutionPrincipalState::default()
    }

    fn apply(
        state: &mut Self::State,
        record: &LedgerRecord,
        body: &[u8],
    ) -> Result<(), ProjectionError> {
        if state.last_seq.checked_add(1) != Some(record.seq) {
            return Err(ProjectionError::Reducer(
                "nonconsecutive cell sequence".into(),
            ));
        }
        let digest = record_digest(record).map_err(crate::ledger::store::StoreError::from)?;
        let segment = extract_v2_segment(body);
        state.entries.push(PrincipalEntry {
            seq: record.seq,
            record: digest,
            kind: record.kind,
            author: record.author.clone(),
            segment,
        });
        state.last_seq = record.seq;
        Ok(())
    }
}

/// Record attribution row returned by [`ExecutionPrincipalIndex`] queries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndexedRecord {
    pub cell: LedgerCell,
    pub seq: u64,
    pub record: Digest32,
    pub kind: RecordKind,
    pub author: Option<Principal>,
}

/// Records and distinct exact principals observed under one procedure [`SegmentKey`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentAttendance {
    pub records: Vec<IndexedRecord>,
    pub principals: Vec<Principal>,
}

/// Query all records authored by an exact `Principal` (matching every variant field including
/// `Agent.session`, never display name alone).
pub fn query_by_principal(
    projection: &Projection<ExecutionPrincipalIndex>,
    target: &Principal,
) -> Anchored<Vec<IndexedRecord>> {
    projection.query(|cells| {
        let mut out = Vec::new();
        for (&cell, state) in cells {
            for e in state.entries() {
                if e.author.as_ref() == Some(target) {
                    out.push(IndexedRecord {
                        cell,
                        seq: e.seq,
                        record: e.record,
                        kind: e.kind,
                        author: e.author.clone(),
                    });
                }
            }
        }
        out
    })
}

/// Query all records authored by an `Agent` with exact `SessionId`.
pub fn query_by_session(
    projection: &Projection<ExecutionPrincipalIndex>,
    session: &SessionId,
) -> Anchored<Vec<IndexedRecord>> {
    projection.query(|cells| {
        let mut out = Vec::new();
        for (&cell, state) in cells {
            for e in state.entries() {
                if let Some(Principal::Agent { session: s, .. }) = &e.author
                    && s == session
                {
                    out.push(IndexedRecord {
                        cell,
                        seq: e.seq,
                        record: e.record,
                        kind: e.kind,
                        author: e.author.clone(),
                    });
                }
            }
        }
        out
    })
}

/// Query all records and their distinct exact `Principal`s under one procedure [`SegmentKey`].
pub fn query_by_segment(
    projection: &Projection<ExecutionPrincipalIndex>,
    segment: &SegmentKey,
) -> Anchored<SegmentAttendance> {
    projection.query(|cells| {
        let mut records = Vec::new();
        let mut distinct: BTreeMap<Vec<u8>, Principal> = BTreeMap::new();
        for (&cell, state) in cells {
            for e in state.entries() {
                if e.segment.as_ref() == Some(segment) {
                    records.push(IndexedRecord {
                        cell,
                        seq: e.seq,
                        record: e.record,
                        kind: e.kind,
                        author: e.author.clone(),
                    });
                    if let Some(author) = &e.author
                        && let Ok(key) = canonical::encode(&author.to_value())
                    {
                        distinct.entry(key).or_insert_with(|| author.clone());
                    }
                }
            }
        }
        SegmentAttendance {
            records,
            principals: distinct.into_values().collect(),
        }
    })
}

/// Query every attributable (`author.is_some()`) record at the projection's anchor.
pub fn query_all_attributable(
    projection: &Projection<ExecutionPrincipalIndex>,
) -> Anchored<Vec<IndexedRecord>> {
    projection.query(|cells| {
        let mut out = Vec::new();
        for (&cell, state) in cells {
            for e in state.entries() {
                if e.author.is_some() {
                    out.push(IndexedRecord {
                        cell,
                        seq: e.seq,
                        record: e.record,
                        kind: e.kind,
                        author: e.author.clone(),
                    });
                }
            }
        }
        out
    })
}

#[cfg(test)]
#[path = "principal/tests.rs"]
mod tests;
