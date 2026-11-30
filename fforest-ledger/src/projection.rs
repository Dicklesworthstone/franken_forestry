//! Disposable, anchored ledger views (BD-064, INV-LEDGER-3).
//!
//! Each cell is reduced independently in sequence order. Queries may combine
//! the resulting ordered cell states, but reducers never observe another
//! cell's partial state. This makes incremental advance equivalent to a
//! rebuild even when a lower-numbered cell receives records after a higher
//! numbered cell. Wall-clock times do not order records across cells.
//!
//! The only constructor reads retained journals and verified CAS bodies.
//! Exported P-8 bytes are a derived view, not an importable source of authority.
//! Dropping a projection discards memory only; this module never writes or
//! removes any file. Domain commit guards must still read the ledger.

use crate::cas::{CasStore, StoreError as CasError};
use crate::ledger::store::{CellJournal, StoreError, StoreOptions};
use crate::ledger::{LedgerRecord, RecordKind, record_digest};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{Anchor, CELL_EVID, Digest32, LedgerCell, WorldKind};
use fforest_core::refusal::RefusalCode;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum ProjectionError {
    Journal(StoreError),
    Cas(CasError),
    Canonical(canonical::Error),
    /// An advance must retain every old cell at the same or a later sequence.
    Regression {
        cell: LedgerCell,
    },
    /// A different directory or complete world identity needs a fresh build.
    SourceMismatch,
    RecordLimit {
        requested: u64,
        limit: u64,
    },
    Reducer(String),
}

impl ProjectionError {
    pub fn code(&self) -> Option<RefusalCode> {
        match self {
            Self::Journal(error) => error.code(),
            Self::Cas(error) => error.code().map(RefusalCode),
            Self::Canonical(error) => Some(RefusalCode(error.code())),
            Self::Regression { .. }
            | Self::SourceMismatch
            | Self::RecordLimit { .. }
            | Self::Reducer(_) => None,
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Journal(error) => error.exit_code(),
            Self::Cas(error) => error.exit_code(),
            Self::Canonical(error) => error.exit_code(),
            Self::RecordLimit { .. } => 4,
            Self::Regression { .. } | Self::SourceMismatch | Self::Reducer(_) => 2,
        }
    }
}

impl fmt::Display for ProjectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Journal(error) => error.fmt(f),
            Self::Cas(error) => error.fmt(f),
            Self::Canonical(error) => error.fmt(f),
            Self::Regression { cell } => {
                write!(
                    f,
                    "projection advance removes or rewinds cell {}",
                    cell.get()
                )
            }
            Self::SourceMismatch => {
                f.write_str("projection source directory or world differs; rebuild explicitly")
            }
            Self::RecordLimit { requested, limit } => {
                write!(
                    f,
                    "projection requests {requested} records; caller limit is {limit}"
                )
            }
            Self::Reducer(message) => write!(f, "projection reducer: {message}"),
        }
    }
}

impl std::error::Error for ProjectionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Journal(error) => Some(error),
            Self::Cas(error) => Some(error),
            Self::Canonical(error) => Some(error),
            _ => None,
        }
    }
}

impl From<StoreError> for ProjectionError {
    fn from(error: StoreError) -> Self {
        Self::Journal(error)
    }
}
impl From<CasError> for ProjectionError {
    fn from(error: CasError) -> Self {
        Self::Cas(error)
    }
}
impl From<canonical::Error> for ProjectionError {
    fn from(error: canonical::Error) -> Self {
        Self::Canonical(error)
    }
}

/// Caller budgets, separate from the persisted formats. The requested anchor's
/// total sequence count is checked before journal reads. The journal reader
/// also validates later committed history when reading an older prefix;
/// `max_records` bounds the projection's input, not that retained-history scan.
#[derive(Clone, Copy, Debug)]
pub struct ProjectionLimits {
    pub max_records: u64,
    pub max_record_bytes: usize,
    pub max_body_bytes: u64,
}

impl Default for ProjectionLimits {
    fn default() -> Self {
        Self {
            max_records: 1_000_000,
            max_record_bytes: 16 * 1024 * 1024,
            max_body_bytes: 16 * 1024 * 1024,
        }
    }
}

/// A read-only source. No storage-admission assertion or writer capability is
/// accepted here, including on filesystems that cannot admit ledger writes.
pub struct ProjectionSource {
    base: PathBuf,
    world: WorldKind,
    limits: ProjectionLimits,
    cas: CasStore,
}

impl ProjectionSource {
    pub fn open(
        base: impl AsRef<Path>,
        world: WorldKind,
        limits: ProjectionLimits,
    ) -> Result<Self, ProjectionError> {
        let journal = CellJournal::open(base, CELL_EVID, world.clone(), StoreOptions::default())?;
        let base = journal.base().to_owned();
        let cas = CasStore::open(&base)?;
        Ok(Self {
            base,
            world,
            limits,
            cas,
        })
    }

    fn journal(&self, cell: LedgerCell) -> Result<CellJournal, ProjectionError> {
        Ok(CellJournal::open(
            &self.base,
            cell,
            self.world.clone(),
            StoreOptions {
                max_record_bytes: self.limits.max_record_bytes,
                max_cas_payload_len: self.limits.max_body_bytes,
                ..StoreOptions::default()
            },
        )?)
    }

    fn records(
        &self,
        anchor: &Anchor,
    ) -> Result<BTreeMap<LedgerCell, Vec<LedgerRecord>>, ProjectionError> {
        anchor.rows().iter().try_fold(0u64, |sum, row| {
            sum.checked_add(row.1)
                .filter(|&n| n <= self.limits.max_records)
                .ok_or(ProjectionError::RecordLimit {
                    requested: sum.saturating_add(row.1),
                    limit: self.limits.max_records,
                })
        })?;
        let mut records = BTreeMap::new();
        for &(cell, seq, digest) in anchor.rows() {
            records.insert(cell, self.journal(cell)?.records_through(seq, digest)?);
        }
        Ok(records)
    }
}

/// A deterministic reduction of one cell's complete prefix. `State::clone`
/// must make an independent value; shared interior mutation would defeat
/// transactional publication. `apply` must depend only on these inputs, and
/// must not read clocks, ambient files, randomness, or mutable global state.
///
/// Bodies are returned only after the CAS verifies the entire payload. Cell
/// states may be combined through [`Projection::query`] after the transition.
pub trait CellProjection {
    type State: Clone + Canonical;
    const NAME: &'static str;

    fn initial(cell: LedgerCell) -> Self::State;
    fn apply(
        state: &mut Self::State,
        record: &LedgerRecord,
        body: &[u8],
    ) -> Result<(), ProjectionError>;
}

/// A query answer with the complete world identity and exact high-water mark.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Anchored<T> {
    pub value: T,
    pub anchor: Anchor,
    pub world: WorldKind,
}

pub struct Projection<P: CellProjection> {
    base: PathBuf,
    world: WorldKind,
    anchor: Anchor,
    states: BTreeMap<LedgerCell, P::State>,
    marker: PhantomData<P>,
}

impl<P: CellProjection> Projection<P> {
    pub fn build(source: &ProjectionSource, anchor: &Anchor) -> Result<Self, ProjectionError> {
        let mut projection = Self {
            base: source.base.clone(),
            world: source.world.clone(),
            anchor: Anchor::default(),
            states: BTreeMap::new(),
            marker: PhantomData,
        };
        projection.advance(source, anchor)?;
        Ok(projection)
    }

    pub fn anchor(&self) -> &Anchor {
        &self.anchor
    }

    /// The closure receives the ordered, immutable states. Its answer always
    /// travels with the anchor; a projection never returns an unmarked value.
    pub fn query<T>(
        &self,
        query: impl FnOnce(&BTreeMap<LedgerCell, P::State>) -> T,
    ) -> Anchored<T> {
        Anchored {
            value: query(&self.states),
            anchor: self.anchor.clone(),
            world: self.world.clone(),
        }
    }

    /// Advance only after validating the new anchor, retained old identities,
    /// and every body used by this view. Reducer/CAS/serialization failures
    /// leave the published state and anchor untouched. Epoch-only takeovers
    /// leave the anchor and state unchanged after retained-chain validation.
    pub fn advance(
        &mut self,
        source: &ProjectionSource,
        next: &Anchor,
    ) -> Result<(), ProjectionError> {
        if self.base != source.base || self.world != source.world {
            return Err(ProjectionError::SourceMismatch);
        }
        for &(cell, seq, _) in self.anchor.rows() {
            if next.seq_of(cell).is_none_or(|row| row.0 < seq) {
                return Err(ProjectionError::Regression { cell });
            }
        }
        let histories = source.records(next)?;
        let mut candidate = self.states.clone();
        let mut verified = BTreeSet::new();
        for (&cell, records) in &histories {
            let old = self.anchor.seq_of(cell);
            let old_seq = old.map_or(0, |row| row.0);
            if let Some((seq, expected)) = old {
                let actual = if seq == 0 {
                    Digest32([0; 32])
                } else {
                    record_digest(&records[(seq - 1) as usize]).map_err(StoreError::from)?
                };
                if actual != expected {
                    return Err(StoreError::refused(
                        218,
                        8,
                        format!(
                            "projection's retained prefix changed in cell {}",
                            cell.get()
                        ),
                    )
                    .into());
                }
            }
            let state = candidate.entry(cell).or_insert_with(|| P::initial(cell));
            for record in records {
                if record.seq <= old_seq {
                    // Retained bodies remain inputs to the cached state. A
                    // missing old input must not let advance succeed when a
                    // scratch rebuild would fail at the same anchor.
                    if verified.insert(record.body) {
                        source
                            .cas
                            .verify(record.body, source.limits.max_body_bytes)?;
                    }
                } else {
                    let body = source.cas.get(record.body, source.limits.max_body_bytes)?;
                    verified.insert(record.body);
                    P::apply(state, record, &body)?;
                }
            }
        }
        // Validate each state before exposing any part of the transition.
        let _ = state_bytes::<P>(&self.world, next, &candidate)?;
        self.states = candidate;
        self.anchor = next.clone();
        Ok(())
    }

    /// Rebuild at any retained anchor, including an earlier one. The previous
    /// view remains available if validation or reduction fails.
    pub fn rebuild(
        &mut self,
        source: &ProjectionSource,
        anchor: &Anchor,
    ) -> Result<(), ProjectionError> {
        if self.base != source.base || self.world != source.world {
            return Err(ProjectionError::SourceMismatch);
        }
        let rebuilt = Self::build(source, anchor)?;
        *self = rebuilt;
        Ok(())
    }

    /// Canonical P-8 v1 of {version, projection, world, anchor, cells}. These
    /// bytes are disposable exports, never imported as validated state.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, ProjectionError> {
        state_bytes::<P>(&self.world, &self.anchor, &self.states)
    }
}

fn state_bytes<P: CellProjection>(
    world: &WorldKind,
    anchor: &Anchor,
    states: &BTreeMap<LedgerCell, P::State>,
) -> Result<Vec<u8>, ProjectionError> {
    let mut cells = Vec::with_capacity(states.len());
    for (cell, state) in states {
        let value = state.to_value();
        P::State::from_value(&value)?;
        cells.push(Value::object([("cell", cell.to_value()), ("state", value)]));
    }
    Ok(canonical::encode(&Value::object([
        ("version", Value::Int(1)),
        ("projection", Value::str(P::NAME)),
        ("world", world.to_value()),
        ("anchor", anchor.to_value()),
        ("cells", Value::Array(cells)),
    ]))?)
}

/// Record-kind count index. Custom numbers retain their distinct identities.
pub struct RecordKindIndex;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RecordCounts {
    last_seq: u64,
    counts: BTreeMap<(u8, u16), u64>,
}

impl RecordCounts {
    pub fn last_seq(&self) -> u64 {
        self.last_seq
    }

    pub fn count(&self, kind: RecordKind) -> u64 {
        self.counts.get(&kind_key(kind)).copied().unwrap_or(0)
    }
}

impl CellProjection for RecordKindIndex {
    type State = RecordCounts;
    const NAME: &'static str = "record-kinds/v1";

    fn initial(_: LedgerCell) -> RecordCounts {
        RecordCounts::default()
    }

    fn apply(
        state: &mut RecordCounts,
        record: &LedgerRecord,
        _: &[u8],
    ) -> Result<(), ProjectionError> {
        if state.last_seq.checked_add(1) != Some(record.seq) {
            return Err(ProjectionError::Reducer(
                "nonconsecutive cell sequence".into(),
            ));
        }
        let count = state.counts.entry(kind_key(record.kind)).or_default();
        *count = count
            .checked_add(1)
            .ok_or_else(|| ProjectionError::Reducer("record count overflow".into()))?;
        state.last_seq = record.seq;
        Ok(())
    }
}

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

fn kind_key(kind: RecordKind) -> (u8, u16) {
    match kind {
        RecordKind::ClaimCommit => (0, 0),
        RecordKind::Supersede => (1, 0),
        RecordKind::Registration => (2, 0),
        RecordKind::Resolution => (3, 0),
        RecordKind::HumanAct => (4, 0),
        RecordKind::Witness => (5, 0),
        RecordKind::Amend => (6, 0),
        RecordKind::Investigation => (7, 0),
        RecordKind::Settlement => (8, 0),
        RecordKind::SnapshotImport => (9, 0),
        RecordKind::Custom(number) => (10, number),
    }
}

impl Canonical for RecordCounts {
    fn to_value(&self) -> Value {
        Value::object([
            ("last_seq", self.last_seq.to_value()),
            (
                "kinds",
                Value::Array(
                    self.counts
                        .iter()
                        .map(|(&(tag, number), count)| {
                            let kind = if tag == 10 {
                                Value::object([("Custom", number.to_value())])
                            } else {
                                Value::str(KIND_NAMES[usize::from(tag)])
                            };
                            Value::object([("kind", kind), ("count", count.to_value())])
                        })
                        .collect(),
                ),
            ),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        canonical::require_fields(value, &["last_seq", "kinds"])?;
        let last_seq = u64::from_value(value.get("last_seq").expect("checked fields"))?;
        let kinds = value
            .get("kinds")
            .and_then(Value::as_array)
            .ok_or_else(|| canonical::Error::new(0, "record counts require a kinds array"))?;
        let mut counts = BTreeMap::new();
        let mut previous = None;
        let mut total = 0u64;
        for row in kinds {
            canonical::require_fields(row, &["kind", "count"])?;
            let kind = row.get("kind").expect("checked fields");
            let key = if let Some(name) = kind.as_str() {
                let tag = KIND_NAMES
                    .iter()
                    .position(|&known| known == name)
                    .ok_or_else(|| canonical::Error::new(0, "unknown record kind"))?;
                (tag as u8, 0)
            } else {
                canonical::require_fields(kind, &["Custom"])?;
                (
                    10,
                    u16::from_value(kind.get("Custom").expect("checked fields"))?,
                )
            };
            let count = u64::from_value(row.get("count").expect("checked fields"))?;
            if count == 0 || previous.is_some_and(|old| old >= key) {
                return Err(canonical::Error::new(
                    0,
                    "record counts must be positive, sorted and unique",
                ));
            }
            total = total
                .checked_add(count)
                .ok_or_else(|| canonical::Error::new(0, "record count overflow"))?;
            counts.insert(key, count);
            previous = Some(key);
        }
        if total != last_seq {
            return Err(canonical::Error::new(
                0,
                "record counts disagree with last sequence",
            ));
        }
        Ok(Self { last_seq, counts })
    }
}

#[cfg(test)]
mod tests;
