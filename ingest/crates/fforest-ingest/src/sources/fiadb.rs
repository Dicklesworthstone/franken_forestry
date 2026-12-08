//! EVALID-aware FIADB reader and `MODIFIED_DATE` snapshot guard (`BD-100`, §33.5,
//! `G-DATA-VINT`, `INV-DATA-5`, ADR-DATA-04, ADR-DATA-10, B3D-WP-03-55, -87).
//!
//! Confinement invariants:
//! - Lives strictly inside `fforest-ingest::sources` (so `fsqlite = "=0.5.1"`, once admitted on
//!   `BD-091`, plugs into [`crate::sources::TableReader`] without leaking into sibling modules
//!   or any `main`-workspace crate).
//! - Never reads wall-clock or monotonic system timers directly (§30.11 planted CI negative).
//! - Never opens a newer or "latest" mirrored member when the pinned `snapshot_sha256` is absent
//!   (`FFOREST-REF-267`, verified via per-member open counters).
//! - Never infers `volume_edition` from column values: `modified_date` comes from the admitted
//!   `DataSourceRecord.vintage_tag` and `volume_edition` comes from the FIADB `FMT-DIALECT-1`
//!   row's volume/biomass/carbon `qty` column `method` (`B3D-WP-03-87`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use fforest_core::canonical::{self, Value, obj};
use fforest_core::data_contract::{
    DataSourceRecord, EmittedCell, EmittedRow, MirrorReceipt, QuarantineReport, RowState,
    Untrusted, ValidationCorpusManifest, encode,
};
use fforest_core::ids::Sha256;
use fforest_core::refusal::{
    REF_113, REF_218, REF_257, REF_258, REF_261, REF_267, REF_270, Refusal, RefusalCode,
};
use fforest_core::sha256::sha256;
use fforest_core::units::QuantityKind;

use crate::confidentiality::{JoinSpec, check_join};
use crate::dialects::{ColumnRole, DialectColumn, DialectRow};
use crate::mirror::IngestCasStore;
use crate::quarantine::{CellOutcome, verify_conservation};
use crate::sources::{SqlValue, TableData, TableReader, read_table};

pub use super::fiadb_week1::{
    AdmittedFiadbRelease, FIADB_WEEK1_STATES, FiadbManifestEntry, FiadbWeek1AdmissionReport,
    HELD_FIADB_CONSUMERS, OPEN_DATA_1_PREDICATE_SQL, OpenData1QueryLogArtifact,
    OpenData1StateInput, PopEvalLagRow, ProvisionalStateCounts, SqliteEngineMetadata,
    StateTableReaders, admit_fiadb_week1, canonical_fiadb_source_rows, classify_fiadb_source_key,
    cross_check_popeval_digest, fiadb_mvc_tier_for_state, fiadb_week1_sources_toml,
    run_and_log_open_data_1_query, verify_open_data_1_manifest,
};

/// Registered FIA evaluation types (§14.1 population parity).
pub const VALID_EVAL_TYPS: [&str; 4] = ["EXPCURR", "EXPGROW", "EXPMORT", "EXPREMV"];

/// Committed `registries/dialects.toml` dialect IDs authored by `BD-100`.
pub const FIADB_DIALECT_IDS: [&str; 9] = [
    "fia.fiadb.pop_eval.v2023nsvb",
    "fia.fiadb.pop_eval_typ.v2023nsvb",
    "fia.fiadb.pop_estn_unit.v2023nsvb",
    "fia.fiadb.pop_stratum.v2023nsvb",
    "fia.fiadb.pop_plot_stratum_assgn.v2023nsvb",
    "fia.fiadb.plot.v2023nsvb",
    "fia.fiadb.cond.v2023nsvb",
    "fia.fiadb.tree.v2023nsvb",
    "fia.fiadb.tree_grm_component.v2023nsvb",
];

fn ref_at(code: RefusalCode, loc: &str) -> Refusal {
    Refusal::at(code, loc).expect("owned refusal code with valid locator")
}

fn is_nonempty_trimmed(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && !s.eq_ignore_ascii_case("latest")
}

/// Extract the unique `method` `MethodEditionId` across all `Volume`, `Mass`, and `Carbon`
/// `qty` columns of a FIADB `FMT-DIALECT-1` row (`B3D-WP-03-87`).
///
/// - No volume/biomass/carbon `qty` column → `FFOREST-REF-258` (`SnapshotUnpinned`, exit 6).
/// - Two conflicting methods inside one row → `FFOREST-REF-113` (`MeasurandFamilyMix`, exit 3).
pub fn volume_edition_from_dialect(dialect: &DialectRow) -> Result<String, Refusal> {
    let mut editions: BTreeSet<String> = BTreeSet::new();
    for col in &dialect.columns {
        if let ColumnRole::Qty(spec) = &col.role
            && matches!(
                spec.kind,
                QuantityKind::Volume | QuantityKind::Mass | QuantityKind::Carbon
            )
        {
            editions.insert(spec.method.as_str().to_owned());
        }
    }
    match editions.len() {
        0 => Err(ref_at(REF_258, "ingest.sources.fiadb.missing_volume_method")),
        1 => Ok(editions.into_iter().next().expect("checked len == 1")),
        _ => Err(ref_at(REF_113, "ingest.sources.fiadb.mixed_dialect_methods")),
    }
}

/// One pin for one state's FIADB snapshot (`B3D-WP-03-01`, `-87`).
///
/// `modified_date` comes from the admitted state FIADB `DataSourceRecord.vintage_tag` (the
/// Week-1 `release`, `B3D-WP-03-53`), and `volume_edition` comes from the FIADB dialect row's
/// volume/biomass `qty`-column `method`. `SourceRow` gains no field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FiadbPin {
    pub source_id: String,
    pub snapshot_sha256: Option<Sha256>,
    pub modified_date: Option<String>,
    pub volume_edition: Option<String>,
}

impl FiadbPin {
    /// Build a pin from an admitted state FIADB [`DataSourceRecord`] and its `TREE` (or volume)
    /// [`DialectRow`] per `B3D-WP-03-87`. Refuses `FFOREST-REF-258` (exit 6, reworded §33.6 hint)
    /// if `vintage_tag`, member `snapshot_sha256`, or the dialect row's volume `method` is absent.
    pub fn from_admitted(
        record: &DataSourceRecord,
        member_sha256: Option<Sha256>,
        volume_dialect: &DialectRow,
    ) -> Result<Self, Refusal> {
        let sha = member_sha256.unwrap_or(record.content_sha256);
        let mod_date = if is_nonempty_trimmed(&record.vintage_tag) {
            record.vintage_tag.clone()
        } else {
            return Err(ref_at(REF_258, "ingest.sources.fiadb.missing_vintage_tag"));
        };
        let vol_ed = volume_edition_from_dialect(volume_dialect)?;
        Ok(Self {
            source_id: record.source_id.clone(),
            snapshot_sha256: Some(sha),
            modified_date: Some(mod_date),
            volume_edition: Some(vol_ed),
        })
    }

    /// Validate that required pin fields are present (`REF_258`, exit 6).
    pub fn require_pinned(
        &self,
        require_volume_edition: bool,
    ) -> Result<(Sha256, &str, Option<&str>), Refusal> {
        if !is_nonempty_trimmed(&self.source_id) {
            return Err(ref_at(REF_258, "ingest.sources.fiadb.empty_source_id"));
        }
        let Some(sha) = self.snapshot_sha256 else {
            return Err(ref_at(REF_258, "ingest.sources.fiadb.missing_snapshot_sha256"));
        };
        let Some(mod_date) = self.modified_date.as_deref().filter(|s| is_nonempty_trimmed(s)) else {
            return Err(ref_at(REF_258, "ingest.sources.fiadb.missing_modified_date"));
        };
        let vol_ed = self
            .volume_edition
            .as_deref()
            .filter(|s| is_nonempty_trimmed(s));
        if require_volume_edition && vol_ed.is_none() {
            return Err(ref_at(REF_258, "ingest.sources.fiadb.missing_volume_edition"));
        }
        Ok((sha, mod_date, vol_ed))
    }
}

/// Explicit single-evaluation selector (§14.1: one `EVALID` per evaluation type).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvalSelect {
    pub evalid: u32,
    pub eval_typ: String,
}

impl EvalSelect {
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.evalid == 0 || !VALID_EVAL_TYPS.contains(&self.eval_typ.as_str()) {
            return Err(ref_at(REF_257, "ingest.sources.fiadb.invalid_eval_select"));
        }
        Ok(())
    }
}

/// EVALID-pinned FIADB query (`BD-100`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FiadbQuery {
    pub pin: FiadbPin,
    /// Required single evaluation; `None` refuses `FFOREST-REF-257` (exit 3).
    pub select: Option<EvalSelect>,
    /// Any additional evaluations attempted in one join; non-empty refuses `FFOREST-REF-257`.
    pub extra_evalids: Vec<u32>,
    /// Domain label (e.g., `"planted_loblolly"`).
    pub domain: String,
    /// When true (default for TREE/GRM queries), `pin.volume_edition` is required (`REF_258`).
    pub reads_volume_biomass: bool,
}

/// Quarantined output returned by [`query`] with bound vintage/edition metadata and
/// `report.transferred == false` on the direct `sources` reader path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FiadbRows {
    pub evalid: u32,
    pub eval_typ: String,
    pub modified_date: String,
    pub volume_edition: String,
    pub snapshot_sha256: Sha256,
    /// Sorted assigned eligible `PLOT.CN` values (includes plots with zero TREE rows, §14.1).
    pub plot_cns: Vec<String>,
    pub report: QuarantineReport,
    pub rows: Vec<EmittedRow>,
}

/// Separate record emitted when a later FIADB publication changes `MODIFIED_DATE` or content
/// SHA-256 for the same source/EVALID (`FFOREST-REF-270`, ADR-DATA-04).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct VintageRevision {
    pub source_id: String,
    pub evalid: u32,
    pub first_modified_date: String,
    pub first_snapshot_sha256: Sha256,
    pub revised_modified_date: String,
    pub revised_snapshot_sha256: Sha256,
}

impl VintageRevision {
    /// Emit the paired `FFOREST-REF-270` (`VintageRevisionConflict`, exit 6) refusal.
    pub fn to_refusal(&self) -> Refusal {
        ref_at(REF_270, "ingest.sources.fiadb.vintage_revision_conflict")
    }
}

/// Canonical P-8 in-memory FIADB table snapshot (used for deterministic hashing and unit
/// verification until `fsqlite = "=0.5.1"` lock admission lands on `BD-091`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SnapshotDatabase {
    pub tables: BTreeMap<String, TableData>,
}

impl SnapshotDatabase {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_table(&mut self, name: impl Into<String>, columns: Vec<&str>, rows: Vec<Vec<SqlValue>>) {
        self.tables.insert(
            name.into(),
            TableData {
                columns: columns.into_iter().map(str::to_owned).collect(),
                rows,
            },
        );
    }

    /// Encode this table snapshot to canonical P-8 JSON bytes for SHA-256 content addressing.
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        let mut table_entries = Vec::with_capacity(self.tables.len());
        for (name, td) in &self.tables {
            let cols = Value::Array(td.columns.iter().map(Value::str).collect());
            let mut row_vals = Vec::with_capacity(td.rows.len());
            for row in &td.rows {
                let mut cell_vals = Vec::with_capacity(row.len());
                for cell in row {
                    cell_vals.push(sql_value_to_p8(cell));
                }
                row_vals.push(Value::Array(cell_vals));
            }
            table_entries.push((
                name.as_str(),
                obj([("columns", cols), ("rows", Value::Array(row_vals))]),
            ));
        }
        canonical::encode(&obj(table_entries))
            .map_err(|_| ref_at(REF_218, "ingest.sources.fiadb.snapshot_encode"))
    }

    /// Decode canonical P-8 bytes produced by [`Self::to_p8_bytes`].
    pub fn from_p8_bytes(raw: &[u8]) -> Result<Self, Refusal> {
        let root = canonical::decode(raw)
            .map_err(|_| ref_at(REF_218, "ingest.sources.fiadb.snapshot_decode"))?;
        let Value::Object(entries) = root else {
            return Err(ref_at(REF_218, "ingest.sources.fiadb.snapshot_root"));
        };
        let mut tables = BTreeMap::new();
        for (name, val) in entries {
            let Some(Value::Array(raw_cols)) = val.get("columns") else {
                return Err(ref_at(REF_218, "ingest.sources.fiadb.snapshot_columns"));
            };
            let mut columns = Vec::with_capacity(raw_cols.len());
            for c in raw_cols {
                let Some(s) = c.as_str() else {
                    return Err(ref_at(REF_218, "ingest.sources.fiadb.snapshot_col_name"));
                };
                columns.push(s.to_owned());
            }
            let Some(Value::Array(raw_rows)) = val.get("rows") else {
                return Err(ref_at(REF_218, "ingest.sources.fiadb.snapshot_rows"));
            };
            let mut rows = Vec::with_capacity(raw_rows.len());
            for r in raw_rows {
                let Value::Array(raw_cells) = r else {
                    return Err(ref_at(REF_218, "ingest.sources.fiadb.snapshot_row"));
                };
                if raw_cells.len() != columns.len() {
                    return Err(ref_at(REF_218, "ingest.sources.fiadb.snapshot_row_width"));
                }
                let mut cells = Vec::with_capacity(raw_cells.len());
                for c in raw_cells {
                    cells.push(sql_value_from_p8(c)?);
                }
                rows.push(cells);
            }
            tables.insert(name, TableData { columns, rows });
        }
        Ok(Self { tables })
    }
}

impl TableReader for SnapshotDatabase {
    fn read_table(&self, table: &str) -> Result<TableData, Refusal> {
        self.tables
            .get(table)
            .cloned()
            .ok_or_else(|| ref_at(REF_218, "ingest.sources.fiadb.missing_table"))
    }
}

fn sql_value_to_p8(val: &SqlValue) -> Value {
    match val {
        SqlValue::Null => Value::Null,
        SqlValue::Integer(n) => obj([("I", Value::Int(i128::from(*n)))]),
        SqlValue::RealBits(bits) => obj([("R", Value::str(format!("{bits:016x}")))]),
        SqlValue::Text(s) => obj([("T", Value::str(s))]),
        SqlValue::Blob(b) => obj([("B", Value::str(hex_encode(b)))]),
    }
}

fn sql_value_from_p8(val: &Value) -> Result<SqlValue, Refusal> {
    if matches!(val, Value::Null) {
        return Ok(SqlValue::Null);
    }
    let Value::Object(pairs) = val else {
        return Err(ref_at(REF_218, "ingest.sources.fiadb.cell_type"));
    };
    let [(tag, inner)] = pairs.as_slice() else {
        return Err(ref_at(REF_218, "ingest.sources.fiadb.cell_arity"));
    };
    match (tag.as_str(), inner) {
        ("I", Value::Int(n)) => i64::try_from(*n)
            .map(SqlValue::Integer)
            .map_err(|_| ref_at(REF_218, "ingest.sources.fiadb.cell_i64")),
        ("R", Value::Str(h)) if h.len() == 16 => u64::from_str_radix(h, 16)
            .map(SqlValue::RealBits)
            .map_err(|_| ref_at(REF_218, "ingest.sources.fiadb.cell_real")),
        ("T", Value::Str(s)) => Ok(SqlValue::Text(s.clone())),
        ("B", Value::Str(h)) => hex_decode(h)
            .map(SqlValue::Blob)
            .ok_or_else(|| ref_at(REF_218, "ingest.sources.fiadb.cell_blob")),
        _ => Err(ref_at(REF_218, "ingest.sources.fiadb.cell_tag")),
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn hex_decode(raw: &str) -> Option<Vec<u8>> {
    let b = raw.as_bytes();
    if !b.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(b.len() / 2);
    for pair in b.as_chunks::<2>().0 {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Some(out)
}

fn hex_nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

enum MemberStorage {
    Inline(Vec<u8>),
    File(PathBuf),
}

struct RegisteredMember {
    source_id: String,
    member_name: String,
    expected_sha256: Sha256,
    storage: MemberStorage,
    opens: AtomicU64,
}

/// Content-addressed mirror index keyed strictly by `(source_id, expected_sha256)`.
///
/// Tracks per-member open counts so tests can prove a newer release is **never** opened when
/// a pinned release is absent (`INV-DATA-6`, `ADR-DATA-10`).
#[derive(Default)]
pub struct MirrorIndex {
    members: Vec<RegisteredMember>,
}

impl MirrorIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register raw in-memory bytes under `(source_id, member_name, expected_sha256)`.
    pub fn register_bytes(
        &mut self,
        source_id: impl Into<String>,
        member_name: impl Into<String>,
        expected_sha256: Sha256,
        bytes: Vec<u8>,
    ) {
        self.members.push(RegisteredMember {
            source_id: source_id.into(),
            member_name: member_name.into(),
            expected_sha256,
            storage: MemberStorage::Inline(bytes),
            opens: AtomicU64::new(0),
        });
    }

    /// Register a mirrored file path under `(source_id, member_name, expected_sha256)`.
    pub fn register_file(
        &mut self,
        source_id: impl Into<String>,
        member_name: impl Into<String>,
        expected_sha256: Sha256,
        path: PathBuf,
    ) {
        self.members.push(RegisteredMember {
            source_id: source_id.into(),
            member_name: member_name.into(),
            expected_sha256,
            storage: MemberStorage::File(path),
            opens: AtomicU64::new(0),
        });
    }

    /// Number of times `expected_sha256` was opened from disk or memory.
    pub fn open_count(&self, expected_sha256: Sha256) -> u64 {
        self.members
            .iter()
            .filter(|m| m.expected_sha256 == expected_sha256)
            .map(|m| m.opens.load(Ordering::Relaxed))
            .sum()
    }

    /// Remove a registered entry by `expected_sha256` (e.g., to test `no_latest_substitution_267`).
    pub fn remove_member(&mut self, expected_sha256: Sha256) -> bool {
        let before = self.members.len();
        self.members.retain(|m| m.expected_sha256 != expected_sha256);
        self.members.len() != before
    }

    /// Read the exact pinned member bytes, verifying `sha256(&bytes) == expected_sha256`.
    /// Never opens or substitutes any other member of `source_id`.
    pub fn read_exact(
        &self,
        source_id: &str,
        expected_sha256: Sha256,
    ) -> Result<(String, Vec<u8>), Refusal> {
        let Some(entry) = self
            .members
            .iter()
            .find(|m| m.source_id == source_id && m.expected_sha256 == expected_sha256)
        else {
            return Err(ref_at(REF_267, "ingest.sources.fiadb.missing_pinned_member"));
        };
        entry.opens.fetch_add(1, Ordering::Relaxed);
        let bytes = match &entry.storage {
            MemberStorage::Inline(b) => b.clone(),
            MemberStorage::File(p) => fs::read(p)
                .map_err(|_| ref_at(REF_267, "ingest.sources.fiadb.missing_pinned_file"))?,
        };
        let actual = sha256(&bytes);
        if actual != expected_sha256 {
            return Err(ref_at(REF_218, "ingest.sources.fiadb.member_digest_mismatch"));
        }
        Ok((entry.member_name.clone(), bytes))
    }
}

/// Verified handle over one pinned FIADB snapshot member.
pub struct FiadbHandle {
    pub pin: FiadbPin,
    pub member_name: String,
    pub snapshot_sha256: Sha256,
    pub modified_date: String,
    pub volume_edition: Option<String>,
    pub raw_len: u64,
    reader: SnapshotDatabase,
}

impl FiadbHandle {
    pub fn reader(&self) -> &dyn TableReader {
        &self.reader
    }
}

/// Open the exact mirrored member pinned by `pin` (`REF_258` incomplete pin, `REF_267` absent
/// member with zero reads of any newer member, `REF_218` SHA-256 mismatch or corrupt bytes).
pub fn open_pinned(pin: &FiadbPin, mirror: &MirrorIndex) -> Result<FiadbHandle, Refusal> {
    let (sha, mod_date, vol_ed) = pin.require_pinned(false)?;
    let (member_name, raw) = mirror.read_exact(&pin.source_id, sha)?;
    let raw_len = raw.len() as u64;
    let reader = SnapshotDatabase::from_p8_bytes(&raw)?;
    Ok(FiadbHandle {
        pin: pin.clone(),
        member_name,
        snapshot_sha256: sha,
        modified_date: mod_date.to_owned(),
        volume_edition: vol_ed.map(str::to_owned),
        raw_len,
        reader,
    })
}

/// Convenience wrapper deriving [`FiadbPin`] from an admitted [`DataSourceRecord`] (`vintage_tag`)
/// and its FIADB volume [`DialectRow`] (`method`, `B3D-WP-03-87`), then opening the pinned member.
pub fn open_pinned_from_admitted(
    record: &DataSourceRecord,
    member_sha256: Option<Sha256>,
    volume_dialect: &DialectRow,
    mirror: &MirrorIndex,
) -> Result<FiadbHandle, Refusal> {
    let pin = FiadbPin::from_admitted(record, member_sha256, volume_dialect)?;
    open_pinned(&pin, mirror)
}

/// Map one owned [`SqlValue`] (direct `sources` / `fsqlite` path) to a [`CellOutcome`] matching
/// [`sqlite_literal_cell_reader`] bit for bit (`B3D-WP-03-55`).
pub fn sql_value_to_cell(
    col: &DialectColumn,
    val: &SqlValue,
    _row: &DialectRow,
    record_num: u64,
) -> Result<CellOutcome, Refusal> {
    if matches!(val, SqlValue::Null) {
        return Ok(CellOutcome::NotObservable);
    }
    match &col.role {
        ColumnRole::Id => match val.as_id_string() {
            Some(s) => Ok(CellOutcome::Emitted(EmittedCell::Id(s))),
            None => Err(ref_at(
                REF_261,
                &format!("ingest.sources.fiadb.bad_id.row_{record_num}"),
            )),
        },
        ColumnRole::Time => match val.as_id_string() {
            Some(s) => Ok(CellOutcome::Emitted(EmittedCell::Time(s))),
            None => Err(ref_at(
                REF_261,
                &format!("ingest.sources.fiadb.bad_time.row_{record_num}"),
            )),
        },
        ColumnRole::Text => match val.as_id_string() {
            Some(s) => Ok(CellOutcome::Emitted(EmittedCell::Text(Untrusted(s)))),
            None => Err(ref_at(
                REF_261,
                &format!("ingest.sources.fiadb.bad_text.row_{record_num}"),
            )),
        },
        ColumnRole::Bytes => match val {
            SqlValue::Blob(b) => Ok(CellOutcome::Emitted(EmittedCell::Bytes(b.clone()))),
            _ => Err(ref_at(
                REF_261,
                &format!("ingest.sources.fiadb.bad_blob.row_{record_num}"),
            )),
        },
        ColumnRole::Qty(_) => match val {
            SqlValue::RealBits(bits) => {
                let f = f64::from_bits(*bits);
                if !f.is_finite() {
                    return Err(ref_at(
                        REF_261,
                        &format!("ingest.sources.fiadb.nonfinite_real.row_{record_num}"),
                    ));
                }
                Ok(CellOutcome::Emitted(EmittedCell::Real(*bits)))
            }
            SqlValue::Integer(n) => {
                let f = *n as f64;
                Ok(CellOutcome::Emitted(EmittedCell::Real(f.to_bits())))
            }
            _ => Err(ref_at(
                REF_261,
                &format!("ingest.sources.fiadb.bad_qty.row_{record_num}"),
            )),
        },
        ColumnRole::Pii => Err(ref_at(
            REF_261,
            &format!("ingest.sources.fiadb.pii_not_stripped.row_{record_num}"),
        )),
    }
}

/// Format an owned [`SqlValue`] as a §30.11 SQLite literal string (for parity testing between
/// `sources::read_table` and the `BD-905` `sqlite-literal` export path).
pub fn format_sqlite_literal(val: &SqlValue) -> String {
    match val {
        SqlValue::Null => "NULL".to_owned(),
        SqlValue::Integer(n) => n.to_string(),
        SqlValue::RealBits(bits) => {
            let f = f64::from_bits(*bits);
            format!("{f:?}")
        }
        SqlValue::Text(s) => format!("'{}'", s.replace('\'', "''")),
        SqlValue::Blob(b) => format!("X'{}'", hex_encode(b).to_ascii_uppercase()),
    }
}

/// Parse one §30.11 SQLite literal cell string for `BD-097`'s [`crate::quarantine::CellReaderFn`]
/// hook (`cells = "sqlite-literal"`), producing bit-identical [`EmittedCell`]s to
/// [`sql_value_to_cell`].
pub fn sqlite_literal_cell_reader(
    col: &DialectColumn,
    raw_cell: &str,
    row: &DialectRow,
    record_num: u64,
) -> Result<CellOutcome, Refusal> {
    let trimmed = raw_cell.trim();
    if row.suppressed.contains(trimmed) {
        return Ok(CellOutcome::Redacted);
    }
    if row.absence.contains(trimmed) {
        return Ok(CellOutcome::NotObservable);
    }
    let val = if let Some(inner) = trimmed
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
    {
        SqlValue::Text(inner.replace("''", "'"))
    } else if let Some(hex_body) = trimmed
        .strip_prefix("X'")
        .or_else(|| trimmed.strip_prefix("x'"))
        .and_then(|s| s.strip_suffix('\''))
    {
        let bytes = hex_decode(hex_body).ok_or_else(|| {
            ref_at(
                REF_261,
                &format!("ingest.sources.fiadb.bad_hex_literal.row_{record_num}"),
            )
        })?;
        SqlValue::Blob(bytes)
    } else if let Ok(i) = trimmed.parse::<i64>() {
        SqlValue::Integer(i)
    } else if let Ok(f) = trimmed.parse::<f64>() {
        if !f.is_finite() {
            return Err(ref_at(
                REF_261,
                &format!("ingest.sources.fiadb.nonfinite_literal.row_{record_num}"),
            ));
        }
        SqlValue::RealBits(f.to_bits())
    } else {
        SqlValue::Text(trimmed.to_owned())
    };
    sql_value_to_cell(col, &val, row, record_num)
}

/// Execute an EVALID-pinned FIADB query (`§14.1` join path:
/// `POP_EVAL -> POP_EVAL_TYP -> POP_ESTN_UNIT -> POP_STRATUM -> POP_PLOT_STRATUM_ASSGN -> PLOT -> COND / TREE`).
///
/// On a `POP_EVAL.MODIFIED_DATE` mismatch, returns `Err((REF_258, Some(VintageRevision)))` so
/// callers record the separate revision alongside the pin refusal.
pub fn query_with_revision(
    h: &FiadbHandle,
    q: &FiadbQuery,
    tree_dialect: &DialectRow,
) -> Result<FiadbRows, (Refusal, Option<Box<VintageRevision>>)> {
    // 1. Validate pin completeness and agreement with handle (REF_258, exit 6).
    let (q_sha, q_mod_date, q_vol_ed) = q
        .pin
        .require_pinned(q.reads_volume_biomass)
        .map_err(|r| (r, None))?;
    if q.pin.source_id != h.pin.source_id || q_sha != h.snapshot_sha256 {
        return Err((
            ref_at(REF_258, "ingest.sources.fiadb.handle_pin_mismatch"),
            None,
        ));
    }
    let vol_edition = match (q_vol_ed, h.volume_edition.as_deref()) {
        (Some(a), Some(b)) if a != b => {
            return Err((
                ref_at(REF_113, "ingest.sources.fiadb.handle_edition_mismatch"),
                None,
            ));
        }
        (Some(a), _) => a.to_owned(),
        (None, Some(b)) => b.to_owned(),
        (None, None) => {
            if q.reads_volume_biomass {
                return Err((
                    ref_at(REF_258, "ingest.sources.fiadb.missing_volume_edition"),
                    None,
                ));
            }
            String::new()
        }
    };
    if q.reads_volume_biomass {
        let dialect_ed = volume_edition_from_dialect(tree_dialect).map_err(|r| (r, None))?;
        if dialect_ed != vol_edition {
            return Err((
                ref_at(REF_113, "ingest.sources.fiadb.dialect_edition_mismatch"),
                None,
            ));
        }
    }

    // 2. Require exactly one explicit EVALID (REF_257, exit 3).
    let Some(select) = &q.select else {
        return Err((ref_at(REF_257, "ingest.sources.fiadb.missing_evalid"), None));
    };
    select.validate().map_err(|r| (r, None))?;
    if q.extra_evalids.iter().any(|&id| id != select.evalid) {
        return Err((ref_at(REF_257, "ingest.sources.fiadb.mixed_evalid_query"), None));
    }
    let target_evalid = select.evalid;

    // 3. Verify POP_EVAL has target EVALID and pinned MODIFIED_DATE (REF_258 + VintageRevision).
    let pop_eval = read_table(h.reader(), "POP_EVAL").map_err(|r| (r, None))?;
    let mut eval_cns: BTreeSet<String> = BTreeSet::new();
    for r in pop_eval.row_maps() {
        let Some(ev) = r.get("EVALID").and_then(|v| v.as_i64()).and_then(|n| u32::try_from(n).ok())
        else {
            continue;
        };
        if ev != target_evalid {
            continue;
        }
        let actual_mod = r
            .get("MODIFIED_DATE")
            .and_then(|v| v.as_id_string())
            .unwrap_or_default();
        if actual_mod != q_mod_date {
            let rev = VintageRevision {
                source_id: q.pin.source_id.clone(),
                evalid: target_evalid,
                first_modified_date: q_mod_date.to_owned(),
                first_snapshot_sha256: q_sha,
                revised_modified_date: actual_mod,
                revised_snapshot_sha256: h.snapshot_sha256,
            };
            return Err((
                ref_at(REF_258, "ingest.sources.fiadb.modified_date_mismatch"),
                Some(Box::new(rev)),
            ));
        }
        if let Some(cn) = r.get("CN").and_then(|v| v.as_id_string()) {
            eval_cns.insert(cn);
        }
    }
    if eval_cns.is_empty() {
        return Err((ref_at(REF_257, "ingest.sources.fiadb.unknown_evalid"), None));
    }

    // 4. Verify POP_EVAL_TYP matches eval_typ for EVAL_CN.
    let pop_eval_typ = read_table(h.reader(), "POP_EVAL_TYP").map_err(|r| (r, None))?;
    let typ_matches = pop_eval_typ.row_maps().into_iter().any(|r| {
        let cn_ok = r
            .get("EVAL_CN")
            .and_then(|v| v.as_id_string())
            .is_some_and(|cn| eval_cns.contains(&cn));
        let typ_ok = r
            .get("EVAL_TYP")
            .and_then(|v| v.as_text())
            .is_some_and(|t| t == select.eval_typ);
        cn_ok && typ_ok
    });
    if !typ_matches {
        return Err((ref_at(REF_257, "ingest.sources.fiadb.eval_typ_mismatch"), None));
    }

    // 5. Traverse POP_ESTN_UNIT -> POP_STRATUM -> POP_PLOT_STRATUM_ASSGN, verifying single EVALID.
    let estn_unit = read_table(h.reader(), "POP_ESTN_UNIT").map_err(|r| (r, None))?;
    let estn_cns: BTreeSet<String> = estn_unit
        .row_maps()
        .into_iter()
        .filter(|r| {
            r.get("EVAL_CN")
                .and_then(|v| v.as_id_string())
                .is_some_and(|cn| eval_cns.contains(&cn))
        })
        .filter_map(|r| r.get("CN").and_then(|v| v.as_id_string()))
        .collect();

    let stratum = read_table(h.reader(), "POP_STRATUM").map_err(|r| (r, None))?;
    let mut stratum_cns: BTreeSet<String> = BTreeSet::new();
    for r in stratum.row_maps() {
        let in_unit = r
            .get("ESTN_UNIT_CN")
            .and_then(|v| v.as_id_string())
            .is_some_and(|cn| estn_cns.contains(&cn));
        if !in_unit {
            continue;
        }
        if let Some(ev) = r
            .get("EVALID")
            .and_then(|v| v.as_i64())
            .and_then(|n| u32::try_from(n).ok())
            && ev != target_evalid
        {
            return Err((ref_at(REF_257, "ingest.sources.fiadb.stratum_evalid_mix"), None));
        }
        if let Some(cn) = r.get("CN").and_then(|v| v.as_id_string()) {
            stratum_cns.insert(cn);
        }
    }

    let assgn = read_table(h.reader(), "POP_PLOT_STRATUM_ASSGN").map_err(|r| (r, None))?;
    let mut assigned_plots: BTreeSet<String> = BTreeSet::new();
    for r in assgn.row_maps() {
        let in_stratum = r
            .get("STRATUM_CN")
            .and_then(|v| v.as_id_string())
            .is_some_and(|cn| stratum_cns.contains(&cn));
        if !in_stratum {
            continue;
        }
        let Some(ev) = r
            .get("EVALID")
            .and_then(|v| v.as_i64())
            .and_then(|n| u32::try_from(n).ok())
        else {
            return Err((ref_at(REF_257, "ingest.sources.fiadb.assgn_missing_evalid"), None));
        };
        if ev != target_evalid {
            return Err((ref_at(REF_257, "ingest.sources.fiadb.assgn_evalid_mix"), None));
        }
        if let Some(plt_cn) = r.get("PLT_CN").and_then(|v| v.as_id_string()) {
            assigned_plots.insert(plt_cn);
        }
    }

    // 6. Filter PLOT (LAT/LON are never emitted) and keyed COND / TREE rows; keep all assigned plots.
    let plot_table = read_table(h.reader(), "PLOT").map_err(|r| (r, None))?;
    let valid_plots: BTreeSet<String> = plot_table
        .row_maps()
        .into_iter()
        .filter_map(|r| r.get("CN").and_then(|v| v.as_id_string()))
        .filter(|cn| assigned_plots.contains(cn))
        .collect();
    let plot_cns: Vec<String> = valid_plots.iter().cloned().collect();

    let cond_table = read_table(h.reader(), "COND").map_err(|r| (r, None))?;
    let valid_conds: BTreeSet<(String, String)> = cond_table
        .row_maps()
        .into_iter()
        .filter_map(|r| {
            let plt = r.get("PLT_CN")?.as_id_string()?;
            let cid = r.get("CONDID")?.as_id_string()?;
            if valid_plots.contains(&plt) {
                Some((plt, cid))
            } else {
                None
            }
        })
        .collect();

    let tree_table = read_table(h.reader(), "TREE").map_err(|r| (r, None))?;
    let mut matched_trees: Vec<(String, String, BTreeMap<String, SqlValue>)> = Vec::new();
    for raw_row in &tree_table.rows {
        let map: BTreeMap<String, SqlValue> = tree_table
            .columns
            .iter()
            .zip(raw_row.iter())
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let Some(plt_cn) = map.get("PLT_CN").and_then(SqlValue::as_id_string) else {
            continue;
        };
        if !valid_plots.contains(&plt_cn) {
            continue;
        }
        if let Some(cid) = map.get("CONDID").and_then(SqlValue::as_id_string)
            && !valid_conds.is_empty()
            && !valid_conds.contains(&(plt_cn.clone(), cid))
        {
            continue;
        }
        let tre_cn = map
            .get("CN")
            .and_then(SqlValue::as_id_string)
            .unwrap_or_default();
        matched_trees.push((plt_cn, tre_cn, map));
    }

    // Deterministic sort by (PLOT.CN, TREE.CN) for permutation invariance.
    matched_trees.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    if h.raw_len > tree_dialect.max_bytes || matched_trees.len() as u64 > tree_dialect.max_rows {
        return Err((ref_at(REF_261, "ingest.sources.fiadb.exceeds_dialect_caps"), None));
    }

    // 7. Emit FMT-DATASRC-1 EmittedRows matching BD-097 quarantine rules (transferred = false).
    let mut emitted_rows = Vec::with_capacity(matched_trees.len());
    let mut rows_emitted = 0u64;
    let mut rows_redacted = 0u64;
    let mut rows_not_observable = 0u64;

    for (idx, (_, _, row_map)) in matched_trees.into_iter().enumerate() {
        let record_num = idx as u64 + 1;
        let mut cells = Vec::new();
        let mut saw_redacted = false;
        let mut saw_not_observable = false;

        for col in &tree_dialect.columns {
            if matches!(col.role, ColumnRole::Pii) {
                continue;
            }
            let val = row_map.get(&col.source).unwrap_or(&SqlValue::Null);
            match sql_value_to_cell(col, val, tree_dialect, record_num).map_err(|r| (r, None))? {
                CellOutcome::Emitted(cell) => cells.push(cell),
                CellOutcome::Redacted => {
                    saw_redacted = true;
                    cells.push(EmittedCell::Qty(None));
                }
                CellOutcome::NotObservable => {
                    saw_not_observable = true;
                    cells.push(EmittedCell::Qty(None));
                }
            }
        }

        let state = if saw_redacted {
            rows_redacted += 1;
            RowState::Redacted
        } else if saw_not_observable {
            rows_not_observable += 1;
            RowState::NotObservable
        } else {
            rows_emitted += 1;
            RowState::Emitted
        };

        emitted_rows.push(EmittedRow {
            row: record_num,
            state,
            cells,
        });
    }

    let p8_rows = encode(&emitted_rows).map_err(|r| (r, None))?;
    let cas_digest = IngestCasStore::compute_root(&p8_rows).map_err(|r| (r, None))?;
    let report = QuarantineReport {
        source_id: q.pin.source_id.clone(),
        dialect_id: tree_dialect.dialect_id.clone(),
        vendor: tree_dialect.vendor.clone(),
        version: tree_dialect.version.clone(),
        input_sha256: h.snapshot_sha256,
        max_bytes: tree_dialect.max_bytes,
        max_rows: tree_dialect.max_rows,
        rows_read: emitted_rows.len() as u64,
        rows_emitted,
        rows_redacted,
        rows_not_observable,
        rows_dropped: 0,
        notices: Vec::new(),
        pii_tokens_detected: 0,
        cas_digest,
        stderr_digest: None,
        transferred: false,
    };
    verify_conservation(&report, &emitted_rows).map_err(|r| (r, None))?;

    Ok(FiadbRows {
        evalid: target_evalid,
        eval_typ: select.eval_typ.clone(),
        modified_date: q_mod_date.to_owned(),
        volume_edition: vol_edition,
        snapshot_sha256: h.snapshot_sha256,
        plot_cns,
        report,
        rows: emitted_rows,
    })
}

/// Standard [`query`] wrapper discarding the optional `VintageRevision` detail.
pub fn query(
    h: &FiadbHandle,
    q: &FiadbQuery,
    tree_dialect: &DialectRow,
) -> Result<FiadbRows, Refusal> {
    query_with_revision(h, q, tree_dialect).map_err(|(r, _)| r)
}

/// Refuse `FFOREST-REF-113` (`MeasurandFamilyMix`, exit 3) if two or more FIADB pins carry
/// different `volume_edition` tags (e.g., NSVB vs CRM), or `REF_258` if any pin omits it.
pub fn check_same_volume_edition(pins: &[&FiadbPin]) -> Result<String, Refusal> {
    let mut editions: BTreeSet<String> = BTreeSet::new();
    for pin in pins {
        let (_, _, vol) = pin.require_pinned(true)?;
        editions.insert(vol.expect("checked required").to_owned());
    }
    match editions.len() {
        0 => Err(ref_at(REF_258, "ingest.sources.fiadb.empty_pin_set")),
        1 => Ok(editions.into_iter().next().expect("checked len == 1")),
        _ => Err(ref_at(REF_113, "ingest.sources.fiadb.mixed_volume_editions")),
    }
}

/// Combine FIADB estimate rows from multiple query slices, refusing `FFOREST-REF-113` on mixed
/// `volume_edition` (NSVB vs CRM) and `FFOREST-REF-257` on cross-`EVALID` summing within the same
/// evaluation type.
pub fn combine_estimates(parts: &[&FiadbRows]) -> Result<Vec<EmittedRow>, Refusal> {
    let mut editions: BTreeSet<&str> = BTreeSet::new();
    let mut evalid_by_typ: BTreeMap<&str, u32> = BTreeMap::new();
    let mut combined = Vec::new();
    for part in parts {
        if !is_nonempty_trimmed(&part.volume_edition) {
            return Err(ref_at(REF_258, "ingest.sources.fiadb.combine_missing_edition"));
        }
        editions.insert(part.volume_edition.as_str());
        if editions.len() > 1 {
            return Err(ref_at(REF_113, "ingest.sources.fiadb.combine_mixed_editions"));
        }
        if let Some(&prev_ev) = evalid_by_typ.get(part.eval_typ.as_str())
            && prev_ev != part.evalid
        {
            return Err(ref_at(REF_257, "ingest.sources.fiadb.combine_mixed_evalids"));
        }
        evalid_by_typ.insert(part.eval_typ.as_str(), part.evalid);
        combined.extend(part.rows.iter().cloned());
    }
    Ok(combined)
}

/// Detect whether a newly mirrored [`MirrorReceipt`] represents a revision of `first` for
/// `evalid` (changed `MODIFIED_DATE` or changed content SHA-256).
///
/// Returns `Some((VintageRevision, REF_270))` when a revision occurred; the bound first release
/// stays the value of record and is never overwritten (`ADR-DATA-04`).
pub fn check_revision(
    first: &FiadbPin,
    evalid: u32,
    candidate: &MirrorReceipt,
    candidate_modified_date: &str,
    member_name: Option<&str>,
) -> Option<(VintageRevision, Refusal)> {
    if candidate.source_id != first.source_id {
        return None;
    }
    let first_sha = first.snapshot_sha256?;
    let first_mod = first.modified_date.as_deref()?;
    let candidate_sha = match member_name {
        Some(name) => candidate
            .members
            .iter()
            .find(|(m, _)| m == name)
            .map(|(_, s)| *s)
            .unwrap_or(candidate.content_sha256),
        None => candidate
            .members
            .first()
            .map(|(_, s)| *s)
            .unwrap_or(candidate.content_sha256),
    };
    if candidate_sha == first_sha && candidate_modified_date == first_mod {
        return None;
    }
    let rev = VintageRevision {
        source_id: first.source_id.clone(),
        evalid,
        first_modified_date: first_mod.to_owned(),
        first_snapshot_sha256: first_sha,
        revised_modified_date: candidate_modified_date.to_owned(),
        revised_snapshot_sha256: candidate_sha,
    };
    let refusal = rev.to_refusal();
    Some((rev, refusal))
}

/// Enforce `BD-095` statutory confidentiality (`FFOREST-REF-252`) against external de-fuzz joins.
pub fn check_no_defuzz_join(spec: &JoinSpec) -> Result<(), Refusal> {
    check_join(spec)
}

/// True when `source_id` names a FIADB state database source (`fia.fiadb.*` or `usfs.fiadb.*`).
pub fn is_fiadb_source_id(source_id: &str) -> bool {
    let lower = source_id.to_ascii_lowercase();
    lower
        .split(['.', '_', '-', '/'])
        .any(|seg| seg == "fiadb")
}

/// Per-source entry returned by [`audit_evalid`] (sorted by `source_id`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvalidAuditEntry {
    pub source_id: String,
    pub snapshot_sha256: Sha256,
    pub modified_date: String,
    pub volume_edition: String,
    pub evalids: Vec<u32>,
    pub revisions: Vec<VintageRevision>,
}

/// Deterministic `EVALID` / `MODIFIED_DATE` / edition audit summary backing
/// `fforest data corpus audit --manifest <p> --check-evalid`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EvalidAudit {
    pub corpus_id: String,
    pub entries: Vec<EvalidAuditEntry>,
}

/// Lightweight manifest-only pin check for `corpus-audit --check-evalid`: verifies every FIADB
/// source present in `manifest.sources` carries a concrete `vintage_tag` (not empty or `"latest"`),
/// refusing `FFOREST-REF-258` otherwise.
pub fn check_manifest_fiadb_pins(manifest: &ValidationCorpusManifest) -> Result<(), Refusal> {
    for src in &manifest.sources {
        if is_fiadb_source_id(&src.source_id) && !is_nonempty_trimmed(&src.vintage_tag) {
            return Err(ref_at(REF_258, "ingest.sources.fiadb.audit.unpinned_vintage"));
        }
    }
    Ok(())
}

/// Audit every FIADB source in `manifest`, returning pinned EVALIDs, `MODIFIED_DATE` (`vintage_tag`),
/// `volume_edition`, and recorded [`VintageRevision`]s sorted strictly by `source_id`.
pub fn audit_evalid(
    manifest: &ValidationCorpusManifest,
    evalids_by_source: &BTreeMap<String, Vec<u32>>,
    volume_editions: &BTreeMap<String, String>,
    revisions: &[VintageRevision],
) -> Result<EvalidAudit, Refusal> {
    let mut entries = Vec::new();
    for src in &manifest.sources {
        if !is_fiadb_source_id(&src.source_id) {
            continue;
        }
        if !is_nonempty_trimmed(&src.vintage_tag) {
            return Err(ref_at(REF_258, "ingest.sources.fiadb.audit.missing_modified_date"));
        }
        let Some(vol_ed) = volume_editions
            .get(&src.source_id)
            .filter(|s| is_nonempty_trimmed(s))
        else {
            return Err(ref_at(REF_258, "ingest.sources.fiadb.audit.missing_volume_edition"));
        };
        let mut evalids = evalids_by_source
            .get(&src.source_id)
            .cloned()
            .unwrap_or_default();
        evalids.sort_unstable();
        evalids.dedup();
        if evalids.is_empty() || evalids.contains(&0) {
            return Err(ref_at(REF_257, "ingest.sources.fiadb.audit.missing_evalid"));
        }
        let mut src_revs: Vec<VintageRevision> = revisions
            .iter()
            .filter(|r| r.source_id == src.source_id)
            .cloned()
            .collect();
        src_revs.sort();
        entries.push(EvalidAuditEntry {
            source_id: src.source_id.clone(),
            snapshot_sha256: src.content_sha256,
            modified_date: src.vintage_tag.clone(),
            volume_edition: vol_ed.clone(),
            evalids,
            revisions: src_revs,
        });
    }
    entries.sort_by(|a, b| a.source_id.cmp(&b.source_id));
    Ok(EvalidAudit {
        corpus_id: manifest.corpus_id.clone(),
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialects::{DialectRegistry, parse_bytes};
    use crate::quarantine::{
        CellReaderRegistry, ImportQuarantineRegion, QuarantineContext, register_cell_reader,
        run as run_quarantine,
    };
    use fforest_core::authz::{Label, StatutoryFlag};
    use fforest_core::data_contract::{LicenceSet, LicenceTier, MvcTier};
    use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
    use fforest_core::units::UnitRegistry;

    const REPO_DIALECTS: &[u8] = include_bytes!("../../../../../registries/dialects.toml");
    const EVALID_A: u32 = 482023;
    const EVALID_B: u32 = 482024;
    const MOD_V1: &str = "2024-09-15";
    const MOD_V2: &str = "2025-03-01";
    const VOL_NSVB: &str = "fia.nsvb.vol.2023";
    const VOL_CRM: &str = "fia.crm.vol.2009";

    fn load_repo_dialects() -> DialectRegistry {
        let units = UnitRegistry::embedded().expect("embedded units");
        parse_bytes("registries/dialects.toml", REPO_DIALECTS, &units)
            .expect("committed dialects.toml must parse cleanly")
    }

    fn tree_dialect(reg: &DialectRegistry) -> DialectRow {
        reg.get("fia.fiadb.tree.v2023nsvb")
            .expect("TREE dialect row")
            .clone()
    }

    fn t_bounds() -> TimeBounds {
        let t = ForestTime::from_micros(1_700_000_000_000_000);
        TimeBounds::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .expect("bounds")
    }

    /// Build synthetic `fiadb_mini` with two evaluations (`EVALID_A` -> plots P1, P2; `EVALID_B` ->
    /// plots P2, P3 sharing P2; P2 has zero trees if `include_zero_tree_plot` is desired).
    fn build_mini_db(mod_date_a: &str, vol_t1: f64) -> SnapshotDatabase {
        let mut db = SnapshotDatabase::new();
        db.insert_table(
            "POP_EVAL",
            vec!["CN", "EVAL_GRP_CN", "EVALID", "STATECD", "EVAL_DESCR", "START_INVYR", "END_INVYR", "MODIFIED_DATE"],
            vec![
                vec![
                    SqlValue::Text("EV_A".into()),
                    SqlValue::Text("EG_1".into()),
                    SqlValue::Integer(i64::from(EVALID_A)),
                    SqlValue::Integer(48),
                    SqlValue::Text("TX 2023 EXPCURR".into()),
                    SqlValue::Integer(2019),
                    SqlValue::Integer(2023),
                    SqlValue::Text(mod_date_a.into()),
                ],
                vec![
                    SqlValue::Text("EV_B".into()),
                    SqlValue::Text("EG_2".into()),
                    SqlValue::Integer(i64::from(EVALID_B)),
                    SqlValue::Integer(48),
                    SqlValue::Text("TX 2024 EXPCURR".into()),
                    SqlValue::Integer(2020),
                    SqlValue::Integer(2024),
                    SqlValue::Text("2025-01-10".into()),
                ],
            ],
        );
        db.insert_table(
            "POP_EVAL_TYP",
            vec!["CN", "EVAL_CN", "EVAL_TYP"],
            vec![
                vec![SqlValue::Text("ET_A".into()), SqlValue::Text("EV_A".into()), SqlValue::Text("EXPCURR".into())],
                vec![SqlValue::Text("ET_B".into()), SqlValue::Text("EV_B".into()), SqlValue::Text("EXPCURR".into())],
            ],
        );
        db.insert_table(
            "POP_ESTN_UNIT",
            vec!["CN", "EVAL_CN", "ESTN_UNIT", "AREA_USED"],
            vec![
                vec![SqlValue::Text("EU_A".into()), SqlValue::Text("EV_A".into()), SqlValue::Integer(1), SqlValue::RealBits(12000.0f64.to_bits())],
                vec![SqlValue::Text("EU_B".into()), SqlValue::Text("EV_B".into()), SqlValue::Integer(1), SqlValue::RealBits(12500.0f64.to_bits())],
            ],
        );
        db.insert_table(
            "POP_STRATUM",
            vec!["CN", "ESTN_UNIT_CN", "EVALID", "STRATUMCD", "EXPNS", "ADJ_FACTOR_SUBP", "ADJ_FACTOR_MICR", "ADJ_FACTOR_MACR"],
            vec![
                vec![
                    SqlValue::Text("ST_A".into()),
                    SqlValue::Text("EU_A".into()),
                    SqlValue::Integer(i64::from(EVALID_A)),
                    SqlValue::Integer(1),
                    SqlValue::RealBits(6000.0f64.to_bits()),
                    SqlValue::RealBits(1.0f64.to_bits()),
                    SqlValue::RealBits(1.0f64.to_bits()),
                    SqlValue::RealBits(1.0f64.to_bits()),
                ],
                vec![
                    SqlValue::Text("ST_B".into()),
                    SqlValue::Text("EU_B".into()),
                    SqlValue::Integer(i64::from(EVALID_B)),
                    SqlValue::Integer(1),
                    SqlValue::RealBits(6250.0f64.to_bits()),
                    SqlValue::RealBits(1.0f64.to_bits()),
                    SqlValue::RealBits(1.0f64.to_bits()),
                    SqlValue::RealBits(1.0f64.to_bits()),
                ],
            ],
        );
        db.insert_table(
            "POP_PLOT_STRATUM_ASSGN",
            vec!["CN", "STRATUM_CN", "PLT_CN", "EVALID", "STATECD", "INVYR"],
            vec![
                vec![SqlValue::Text("A1".into()), SqlValue::Text("ST_A".into()), SqlValue::Text("P1".into()), SqlValue::Integer(i64::from(EVALID_A)), SqlValue::Integer(48), SqlValue::Integer(2022)],
                vec![SqlValue::Text("A2".into()), SqlValue::Text("ST_A".into()), SqlValue::Text("P2".into()), SqlValue::Integer(i64::from(EVALID_A)), SqlValue::Integer(48), SqlValue::Integer(2023)],
                vec![SqlValue::Text("B1".into()), SqlValue::Text("ST_B".into()), SqlValue::Text("P2".into()), SqlValue::Integer(i64::from(EVALID_B)), SqlValue::Integer(48), SqlValue::Integer(2023)],
                vec![SqlValue::Text("B2".into()), SqlValue::Text("ST_B".into()), SqlValue::Text("P3".into()), SqlValue::Integer(i64::from(EVALID_B)), SqlValue::Integer(48), SqlValue::Integer(2024)],
            ],
        );
        db.insert_table(
            "PLOT",
            vec!["CN", "PREV_PLT_CN", "STATECD", "UNITCD", "COUNTYCD", "PLOT", "INVYR", "MEASYEAR", "MEASMON", "MEASDAY", "PLOT_STATUS_CD", "REMPER", "LAT", "LON"],
            vec![
                vec![SqlValue::Text("P1".into()), SqlValue::Null, SqlValue::Integer(48), SqlValue::Integer(1), SqlValue::Integer(403), SqlValue::Integer(101), SqlValue::Integer(2022), SqlValue::Integer(2022), SqlValue::Integer(5), SqlValue::Integer(10), SqlValue::Integer(1), SqlValue::RealBits(5.2f64.to_bits()), SqlValue::RealBits(31.3f64.to_bits()), SqlValue::RealBits((-93.8f64).to_bits())],
                vec![SqlValue::Text("P2".into()), SqlValue::Null, SqlValue::Integer(48), SqlValue::Integer(1), SqlValue::Integer(403), SqlValue::Integer(102), SqlValue::Integer(2023), SqlValue::Integer(2023), SqlValue::Integer(6), SqlValue::Integer(12), SqlValue::Integer(1), SqlValue::RealBits(5.0f64.to_bits()), SqlValue::RealBits(31.4f64.to_bits()), SqlValue::RealBits((-93.7f64).to_bits())],
                vec![SqlValue::Text("P3".into()), SqlValue::Null, SqlValue::Integer(48), SqlValue::Integer(1), SqlValue::Integer(403), SqlValue::Integer(103), SqlValue::Integer(2024), SqlValue::Integer(2024), SqlValue::Integer(4), SqlValue::Integer(20), SqlValue::Integer(1), SqlValue::RealBits(5.1f64.to_bits()), SqlValue::RealBits(31.5f64.to_bits()), SqlValue::RealBits((-93.6f64).to_bits())],
            ],
        );
        db.insert_table(
            "COND",
            vec!["CN", "PLT_CN", "CONDID", "COND_STATUS_CD", "STDORGCD", "FORTYPCD", "OWNGRPCD", "STDAGE", "SITECLCD", "CONDPROP_UNADJ", "BALIVE"],
            vec![
                vec![SqlValue::Text("C1".into()), SqlValue::Text("P1".into()), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(161), SqlValue::Integer(40), SqlValue::Integer(22), SqlValue::Integer(3), SqlValue::RealBits(1.0f64.to_bits()), SqlValue::RealBits(95.0f64.to_bits())],
                vec![SqlValue::Text("C2".into()), SqlValue::Text("P2".into()), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(161), SqlValue::Integer(40), SqlValue::Integer(18), SqlValue::Integer(3), SqlValue::RealBits(1.0f64.to_bits()), SqlValue::RealBits(80.0f64.to_bits())],
                vec![SqlValue::Text("C3".into()), SqlValue::Text("P3".into()), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(161), SqlValue::Integer(40), SqlValue::Integer(25), SqlValue::Integer(2), SqlValue::RealBits(1.0f64.to_bits()), SqlValue::RealBits(110.0f64.to_bits())],
            ],
        );
        db.insert_table(
            "TREE",
            vec!["CN", "PLT_CN", "PREV_TRE_CN", "CONDID", "SUBP", "TREE", "STATUSCD", "SPCD", "DIA", "HT", "TPA_UNADJ", "VOLCFNET", "DRYBIO_AG", "CARBON_AG"],
            vec![
                vec![SqlValue::Text("T1".into()), SqlValue::Text("P1".into()), SqlValue::Null, SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(131), SqlValue::RealBits(11.4f64.to_bits()), SqlValue::RealBits(68.0f64.to_bits()), SqlValue::RealBits(6.018046f64.to_bits()), SqlValue::RealBits(vol_t1.to_bits()), SqlValue::RealBits(612.5f64.to_bits()), SqlValue::RealBits(306.25f64.to_bits())],
                vec![SqlValue::Text("T2".into()), SqlValue::Text("P2".into()), SqlValue::Text("T2_PREV".into()), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(2), SqlValue::Integer(1), SqlValue::Integer(131), SqlValue::RealBits(9.8f64.to_bits()), SqlValue::RealBits(61.0f64.to_bits()), SqlValue::RealBits(6.018046f64.to_bits()), SqlValue::RealBits(14.25f64.to_bits()), SqlValue::RealBits(410.0f64.to_bits()), SqlValue::RealBits(205.0f64.to_bits())],
                vec![SqlValue::Text("T3".into()), SqlValue::Text("P3".into()), SqlValue::Null, SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(131), SqlValue::RealBits(13.1f64.to_bits()), SqlValue::RealBits(74.0f64.to_bits()), SqlValue::RealBits(6.018046f64.to_bits()), SqlValue::RealBits(29.75f64.to_bits()), SqlValue::RealBits(880.0f64.to_bits()), SqlValue::RealBits(440.0f64.to_bits())],
            ],
        );
        db
    }

    fn make_record(source_id: &str, sha: Sha256, vintage_tag: &str) -> DataSourceRecord {
        let mut confidentiality = Label::public();
        confidentiality
            .statutory
            .insert(StatutoryFlag::FiaTpoProtected);
        DataSourceRecord {
            source_id: source_id.to_owned(),
            canonical_url: "https://apps.fs.usda.gov/fia/datamart/".to_owned(),
            retrieved: t_bounds(),
            content_sha256: sha,
            terms_url: "https://www.fs.usda.gov/terms".to_owned(),
            terms_sha256: sha256(b"usfs-t1-terms"),
            vintage_tag: vintage_tag.to_owned(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T1PublicDomain,
            confidentiality,
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fia.fiadb.tree.v2023nsvb".to_owned(),
        }
    }

    fn fixture_mirror(db: &SnapshotDatabase) -> (MirrorIndex, Sha256, FiadbPin) {
        let raw = db.to_p8_bytes().expect("encode db");
        let sha = sha256(&raw);
        let mut mirror = MirrorIndex::new();
        mirror.register_bytes("fia.fiadb.tx", "SQLite_FIADB_TX.db", sha, raw);
        let pin = FiadbPin {
            source_id: "fia.fiadb.tx".to_owned(),
            snapshot_sha256: Some(sha),
            modified_date: Some(MOD_V1.to_owned()),
            volume_edition: Some(VOL_NSVB.to_owned()),
        };
        (mirror, sha, pin)
    }

    #[test]
    fn committed_dialects_toml_loads_all_nine_fiadb_rows() {
        let reg = load_repo_dialects();
        for id in FIADB_DIALECT_IDS {
            let row = reg.get(id).unwrap_or_else(|| panic!("missing dialect row {id}"));
            assert_eq!(row.cells.as_str(), "sqlite-literal");
            assert!(row.absence.contains("NULL"));
            assert!(row.max_bytes > 0 && row.max_rows > 0);
        }
        assert_eq!(
            volume_edition_from_dialect(&tree_dialect(&reg)).expect("vol ed"),
            VOL_NSVB
        );
    }

    #[test]
    fn one_evalid_ok() {
        let reg = load_repo_dialects();
        let td = tree_dialect(&reg);
        let (mirror, sha, pin) = fixture_mirror(&build_mini_db(MOD_V1, 21.5));
        let h = open_pinned(&pin, &mirror).expect("open");
        let res = query(
            &h,
            &FiadbQuery {
                pin,
                select: Some(EvalSelect {
                    evalid: EVALID_A,
                    eval_typ: "EXPCURR".into(),
                }),
                extra_evalids: vec![],
                domain: "planted_loblolly".into(),
                reads_volume_biomass: true,
            },
            &td,
        )
        .expect("query EVALID A");

        assert_eq!(res.evalid, EVALID_A);
        assert_eq!(res.modified_date, MOD_V1);
        assert_eq!(res.volume_edition, VOL_NSVB);
        assert_eq!(res.snapshot_sha256, sha);
        assert_eq!(res.plot_cns, vec!["P1", "P2"]);
        assert_eq!(res.rows.len(), 2);
        assert!(!res.report.transferred);
        assert_eq!(res.report.rows_dropped, 0);
        // Only T1 (P1) and T2 (P2) emitted; T3 (P3, EVALID_B only) excluded.
        assert_eq!(res.rows[0].cells[0], EmittedCell::Id("T1".into()));
        assert_eq!(res.rows[1].cells[0], EmittedCell::Id("T2".into()));
    }

    #[test]
    fn missing_evalid_257() {
        let reg = load_repo_dialects();
        let td = tree_dialect(&reg);
        let (mirror, _, pin) = fixture_mirror(&build_mini_db(MOD_V1, 21.5));
        let h = open_pinned(&pin, &mirror).expect("open");
        let err = query(
            &h,
            &FiadbQuery {
                pin,
                select: None,
                extra_evalids: vec![],
                domain: "planted_loblolly".into(),
                reads_volume_biomass: true,
            },
            &td,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_257);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn mixed_evalid_257() {
        let reg = load_repo_dialects();
        let td = tree_dialect(&reg);
        let (mirror, _, pin) = fixture_mirror(&build_mini_db(MOD_V1, 21.5));
        let h = open_pinned(&pin, &mirror).expect("open");

        // Direct multi-EVALID query refuses 257 (exit 3) with zero partial rows.
        let err = query(
            &h,
            &FiadbQuery {
                pin: pin.clone(),
                select: Some(EvalSelect {
                    evalid: EVALID_A,
                    eval_typ: "EXPCURR".into(),
                }),
                extra_evalids: vec![EVALID_B],
                domain: "planted_loblolly".into(),
                reads_volume_biomass: true,
            },
            &td,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_257);
        assert_eq!(err.exit().0, 3);

        // Combining outputs from EVALID_A and EVALID_B under EXPCURR also refuses 257.
        let ra = query(
            &h,
            &FiadbQuery {
                pin: pin.clone(),
                select: Some(EvalSelect {
                    evalid: EVALID_A,
                    eval_typ: "EXPCURR".into(),
                }),
                extra_evalids: vec![],
                domain: "planted_loblolly".into(),
                reads_volume_biomass: true,
            },
            &td,
        )
        .expect("A");
        let mut pin_b = pin;
        pin_b.modified_date = Some("2025-01-10".into());
        let rb = query(
            &h,
            &FiadbQuery {
                pin: pin_b,
                select: Some(EvalSelect {
                    evalid: EVALID_B,
                    eval_typ: "EXPCURR".into(),
                }),
                extra_evalids: vec![],
                domain: "planted_loblolly".into(),
                reads_volume_biomass: true,
            },
            &td,
        )
        .expect("B");
        assert_eq!(combine_estimates(&[&ra, &rb]).unwrap_err().code(), REF_257);
    }

    #[test]
    fn missing_pin_258() {
        let (mirror, sha, _) = fixture_mirror(&build_mini_db(MOD_V1, 21.5));

        let no_sha = FiadbPin {
            source_id: "fia.fiadb.tx".into(),
            snapshot_sha256: None,
            modified_date: Some(MOD_V1.into()),
            volume_edition: Some(VOL_NSVB.into()),
        };
        let e1 = open_pinned(&no_sha, &mirror).err().expect("missing sha");
        assert_eq!(e1.code(), REF_258);
        assert_eq!(e1.exit().0, 6);

        let no_date = FiadbPin {
            source_id: "fia.fiadb.tx".into(),
            snapshot_sha256: Some(sha),
            modified_date: None,
            volume_edition: Some(VOL_NSVB.into()),
        };
        let e2 = open_pinned(&no_date, &mirror).err().expect("missing date");
        assert_eq!(e2.code(), REF_258);
        assert_eq!(e2.exit().0, 6);
    }

    #[test]
    fn pin_from_vintage_tag_and_dialect_method() {
        let reg = load_repo_dialects();
        let td = tree_dialect(&reg);
        let (mirror, sha, _) = fixture_mirror(&build_mini_db(MOD_V1, 21.5));
        let rec = make_record("fia.fiadb.tx", sha, MOD_V1);

        let handle = open_pinned_from_admitted(&rec, Some(sha), &td, &mirror).expect("open");
        assert_eq!(handle.modified_date, MOD_V1);
        assert_eq!(handle.volume_edition.as_deref(), Some(VOL_NSVB));

        // Removing volume/biomass qty columns leaves no method -> REF_258 with reworded hint.
        let mut stripped_dialect = td.clone();
        stripped_dialect.columns.retain(|c| {
            !matches!(
                &c.role,
                ColumnRole::Qty(spec)
                    if matches!(
                        spec.kind,
                        QuantityKind::Volume | QuantityKind::Mass | QuantityKind::Carbon
                    )
            )
        });
        let err_method = open_pinned_from_admitted(&rec, Some(sha), &stripped_dialect, &mirror)
            .err()
            .expect("missing volume method must refuse 258");
        assert_eq!(err_method.code(), REF_258);
        assert_eq!(err_method.exit().0, 6);
        assert!(err_method.fix_hint().contains("vintage_tag"));
        assert!(err_method.fix_hint().contains("method"));

        // Missing admitted vintage_tag -> REF_258 with same reworded hint.
        let empty_vint = make_record("fia.fiadb.tx", sha, "");
        let err_vint = open_pinned_from_admitted(&empty_vint, Some(sha), &td, &mirror)
            .err()
            .expect("empty vintage_tag must refuse 258");
        assert_eq!(err_vint.code(), REF_258);
        assert_eq!(err_vint.exit().0, 6);
        assert!(err_vint.fix_hint().contains("vintage_tag"));
    }

    #[test]
    fn modified_date_mismatch_258() {
        let reg = load_repo_dialects();
        let td = tree_dialect(&reg);
        let (mirror, sha, mut pin) = fixture_mirror(&build_mini_db(MOD_V2, 21.5));
        pin.modified_date = Some(MOD_V1.into());
        let h = open_pinned(&pin, &mirror).expect("open bytes matching sha");
        let (err, rev) = query_with_revision(
            &h,
            &FiadbQuery {
                pin,
                select: Some(EvalSelect {
                    evalid: EVALID_A,
                    eval_typ: "EXPCURR".into(),
                }),
                extra_evalids: vec![],
                domain: "planted_loblolly".into(),
                reads_volume_biomass: true,
            },
            &td,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_258);
        assert_eq!(err.exit().0, 6);
        let rev = rev.expect("revision detail emitted");
        assert_eq!(rev.first_modified_date, MOD_V1);
        assert_eq!(rev.revised_modified_date, MOD_V2);
        assert_eq!(rev.first_snapshot_sha256, sha);
    }

    #[test]
    fn revision_recorded_270() {
        let reg = load_repo_dialects();
        let td = tree_dialect(&reg);
        let db1 = build_mini_db(MOD_V1, 21.5);
        let (mut mirror, sha1, pin1) = fixture_mirror(&db1);

        let q1 = FiadbQuery {
            pin: pin1.clone(),
            select: Some(EvalSelect {
                evalid: EVALID_A,
                eval_typ: "EXPCURR".into(),
            }),
            extra_evalids: vec![],
            domain: "planted_loblolly".into(),
            reads_volume_biomass: true,
        };
        let before = query(&open_pinned(&pin1, &mirror).unwrap(), &q1, &td).unwrap();
        let before_bytes = encode(&before.rows).unwrap();

        // Add second revised release of EVALID A (new MODIFIED_DATE, revised VOLCFNET).
        let db2 = build_mini_db(MOD_V2, 24.75);
        let raw2 = db2.to_p8_bytes().unwrap();
        let sha2 = sha256(&raw2);
        mirror.register_bytes("fia.fiadb.tx", "SQLite_FIADB_TX.db", sha2, raw2.clone());

        let rcpt2 = MirrorReceipt {
            source_id: "fia.fiadb.tx".into(),
            tool: "curl".into(),
            argv: vec!["curl".into()],
            http_status: 200,
            headers_sha256: sha256(b"hdr"),
            body_bytes: raw2.len() as u64,
            content_sha256: sha2,
            terms_sha256: sha256(b"terms"),
            members: vec![("SQLite_FIADB_TX.db".into(), sha2)],
            retrieved: t_bounds(),
        };
        let (rev, r270) =
            check_revision(&pin1, EVALID_A, &rcpt2, MOD_V2, Some("SQLite_FIADB_TX.db"))
                .expect("revision detected");
        assert_eq!(r270.code(), REF_270);
        assert_eq!(r270.exit().0, 6);
        assert_eq!(rev.first_modified_date, MOD_V1);
        assert_eq!(rev.revised_modified_date, MOD_V2);
        assert_eq!(rev.first_snapshot_sha256, sha1);
        assert_eq!(rev.revised_snapshot_sha256, sha2);

        // First release remains byte-identical after revised release is registered.
        let after = query(&open_pinned(&pin1, &mirror).unwrap(), &q1, &td).unwrap();
        assert_eq!(encode(&after.rows).unwrap(), before_bytes);
        assert_eq!(after.report.cas_digest, before.report.cas_digest);
    }

    #[test]
    fn mixed_nsvb_editions_113() {
        let sha_a = sha256(b"nsvb");
        let sha_b = sha256(b"crm");
        let pin_nsvb = FiadbPin {
            source_id: "fia.fiadb.tx".into(),
            snapshot_sha256: Some(sha_a),
            modified_date: Some(MOD_V1.into()),
            volume_edition: Some(VOL_NSVB.into()),
        };
        let pin_crm = FiadbPin {
            source_id: "fia.fiadb.tx".into(),
            snapshot_sha256: Some(sha_b),
            modified_date: Some("2022-05-01".into()),
            volume_edition: Some(VOL_CRM.into()),
        };
        let err = check_same_volume_edition(&[&pin_nsvb, &pin_crm]).unwrap_err();
        assert_eq!(err.code(), REF_113);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn no_latest_substitution_267() {
        let db1 = build_mini_db(MOD_V1, 21.5);
        let (mut mirror, sha1, pin1) = fixture_mirror(&db1);
        let raw2 = build_mini_db(MOD_V2, 25.0).to_p8_bytes().unwrap();
        let sha2 = sha256(&raw2);
        mirror.register_bytes("fia.fiadb.tx", "SQLite_FIADB_TX.db", sha2, raw2);

        assert!(mirror.remove_member(sha1));
        let err = open_pinned(&pin1, &mirror)
            .err()
            .expect("absent pinned member refuses 267");
        assert_eq!(err.code(), REF_267);
        assert_eq!(err.exit().0, 8);
        assert_eq!(
            mirror.open_count(sha2),
            0,
            "newer release must NEVER be opened as a stand-in"
        );
    }

    #[test]
    fn tampered_member_218() {
        let mut raw = build_mini_db(MOD_V1, 21.5).to_p8_bytes().unwrap();
        let expected_sha = sha256(&raw);
        raw[0] ^= 0x01;
        let mut mirror = MirrorIndex::new();
        mirror.register_bytes("fia.fiadb.tx", "SQLite_FIADB_TX.db", expected_sha, raw);
        let pin = FiadbPin {
            source_id: "fia.fiadb.tx".into(),
            snapshot_sha256: Some(expected_sha),
            modified_date: Some(MOD_V1.into()),
            volume_edition: Some(VOL_NSVB.into()),
        };
        let err = open_pinned(&pin, &mirror)
            .err()
            .expect("tampered byte refuses 218");
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn dialect_rows_both_paths() {
        let reg = load_repo_dialects();
        let td = tree_dialect(&reg);
        let db = build_mini_db(MOD_V1, 21.375);
        let (mirror, _, pin) = fixture_mirror(&db);
        let h = open_pinned(&pin, &mirror).unwrap();
        let direct = query(
            &h,
            &FiadbQuery {
                pin,
                select: Some(EvalSelect {
                    evalid: EVALID_A,
                    eval_typ: "EXPCURR".into(),
                }),
                extra_evalids: vec![],
                domain: "planted_loblolly".into(),
                reads_volume_biomass: true,
            },
            &td,
        )
        .unwrap();
        assert!(!direct.report.transferred);

        // Render the exact same two TREE rows (T1, T2) in §30.11 sqlite-literal CSV and read
        // through BD-097's ImportQuarantineRegion cell-reader hook (transferred = true).
        let tree_tbl = db.read_table("TREE").unwrap();
        let mut csv = td
            .columns
            .iter()
            .map(|c| c.source.as_str())
            .collect::<Vec<_>>()
            .join(",");
        csv.push('\n');
        for row in &tree_tbl.rows[..2] {
            let line = row
                .iter()
                .map(format_sqlite_literal)
                .collect::<Vec<_>>()
                .join(",");
            csv.push_str(&line);
            csv.push('\n');
        }

        let tmp = std::env::temp_dir().join(format!(
            "fforest_fiadb_parity_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let csv_path = tmp.join("tree.csv");
        fs::write(&csv_path, csv.as_bytes()).unwrap();

        let cas = IngestCasStore::new(tmp.join("cas"));
        let mut readers = CellReaderRegistry::default();
        register_cell_reader(&mut readers, "sqlite-literal", true, sqlite_literal_cell_reader);
        let region = ImportQuarantineRegion::from_dialect(&td);
        let ctx = QuarantineContext {
            dialects: &reg,
            vendor: &td.vendor,
            version: &td.version,
            notices: Vec::new(),
            dictionary: None,
            cas: &cas,
            readers: &readers,
            dry_run: true,
            stderr_digest: None,
        };
        let (lit_report, lit_rows) =
            run_quarantine(&region, &csv_path, "fia.fiadb.tx", &ctx).expect("sqlite-literal path");
        assert!(lit_report.transferred);
        assert_eq!(encode(&lit_rows).unwrap(), encode(&direct.rows).unwrap());
        assert_eq!(lit_report.cas_digest, direct.report.cas_digest);
        // Verify NULL in PREV_TRE_CN of T1 mapped to Qty(None) and Real bits match.
        assert_eq!(direct.rows[0].cells[2], EmittedCell::Qty(None));
        assert_eq!(
            direct.rows[0].cells[11],
            EmittedCell::Real(21.375f64.to_bits())
        );

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn audit_evalid_lists_pins() {
        let sha_tx = sha256(b"tx-fiadb");
        let sha_la = sha256(b"la-fiadb");
        let sha_tx_v2 = sha256(b"tx-fiadb-v2");
        let manifest = ValidationCorpusManifest {
            corpus_id: "mvc0-2026-12-07".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: true,
            // Deliberately unsorted to verify output sorts strictly by source_id.
            sources: vec![
                make_record("fia.fiadb.tx", sha_tx, MOD_V1),
                make_record("fia.fiadb.la", sha_la, "2024-08-01"),
            ],
            licences: LicenceSet::empty(),
            notice_bundle_sha256: None,
            compiled_landbase_digests: vec![],
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: vec![],
        };
        let evalids = BTreeMap::from([
            ("fia.fiadb.tx".into(), vec![482024, 482023]),
            ("fia.fiadb.la".into(), vec![222023]),
        ]);
        let editions = BTreeMap::from([
            ("fia.fiadb.tx".into(), VOL_NSVB.into()),
            ("fia.fiadb.la".into(), VOL_NSVB.into()),
        ]);
        let revs = vec![VintageRevision {
            source_id: "fia.fiadb.tx".into(),
            evalid: 482023,
            first_modified_date: MOD_V1.into(),
            first_snapshot_sha256: sha_tx,
            revised_modified_date: MOD_V2.into(),
            revised_snapshot_sha256: sha_tx_v2,
        }];
        let audit = audit_evalid(&manifest, &evalids, &editions, &revs).expect("audit");
        assert_eq!(audit.entries.len(), 2);
        assert_eq!(audit.entries[0].source_id, "fia.fiadb.la");
        assert_eq!(audit.entries[0].evalids, vec![222023]);
        assert!(audit.entries[0].revisions.is_empty());
        assert_eq!(audit.entries[1].source_id, "fia.fiadb.tx");
        assert_eq!(audit.entries[1].evalids, vec![482023, 482024]);
        assert_eq!(audit.entries[1].modified_date, MOD_V1);
        assert_eq!(audit.entries[1].volume_edition, VOL_NSVB);
        assert_eq!(audit.entries[1].revisions.len(), 1);
    }

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    #[test]
    fn prop_single_evalid_closure() {
        let reg = load_repo_dialects();
        let td = tree_dialect(&reg);
        let mut rng = 0x5eed_f1ad_u64;

        for _ in 0..64 {
            let mut db = build_mini_db(MOD_V1, 20.0);
            let mut assgn_rows = Vec::new();
            let mut plot_rows = Vec::new();
            let mut cond_rows = Vec::new();
            let mut tree_rows = Vec::new();
            let mut want_a = BTreeSet::new();

            for i in 0..12u32 {
                let pcn = format!("P{i:02}");
                plot_rows.push(vec![
                    SqlValue::Text(pcn.clone()), SqlValue::Null, SqlValue::Integer(48),
                    SqlValue::Integer(1), SqlValue::Integer(403), SqlValue::Integer(i64::from(i)),
                    SqlValue::Integer(2023), SqlValue::Integer(2023), SqlValue::Integer(5),
                    SqlValue::Integer(1), SqlValue::Integer(1),
                    SqlValue::RealBits(5.0f64.to_bits()), SqlValue::Null, SqlValue::Null,
                ]);
                cond_rows.push(vec![
                    SqlValue::Text(format!("C{i:02}")), SqlValue::Text(pcn.clone()),
                    SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(1),
                    SqlValue::Integer(161), SqlValue::Integer(40), SqlValue::Integer(20),
                    SqlValue::Integer(3), SqlValue::RealBits(1.0f64.to_bits()),
                    SqlValue::RealBits(90.0f64.to_bits()),
                ]);
                tree_rows.push(vec![
                    SqlValue::Text(format!("T{i:02}")), SqlValue::Text(pcn.clone()),
                    SqlValue::Null, SqlValue::Integer(1), SqlValue::Integer(1),
                    SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Integer(131),
                    SqlValue::RealBits(10.0f64.to_bits()), SqlValue::RealBits(60.0f64.to_bits()),
                    SqlValue::RealBits(6.0f64.to_bits()), SqlValue::RealBits(15.0f64.to_bits()),
                    SqlValue::RealBits(400.0f64.to_bits()), SqlValue::RealBits(200.0f64.to_bits()),
                ]);
                let bits = splitmix64(&mut rng) % 4;
                if (bits & 1) != 0 {
                    want_a.insert(pcn.clone());
                    assgn_rows.push(vec![
                        SqlValue::Text(format!("AA{i}")), SqlValue::Text("ST_A".into()),
                        SqlValue::Text(pcn.clone()), SqlValue::Integer(i64::from(EVALID_A)),
                        SqlValue::Integer(48), SqlValue::Integer(2023),
                    ]);
                }
                if (bits & 2) != 0 {
                    assgn_rows.push(vec![
                        SqlValue::Text(format!("BB{i}")), SqlValue::Text("ST_B".into()),
                        SqlValue::Text(pcn), SqlValue::Integer(i64::from(EVALID_B)),
                        SqlValue::Integer(48), SqlValue::Integer(2024),
                    ]);
                }
            }
            db.tables.get_mut("POP_PLOT_STRATUM_ASSGN").unwrap().rows = assgn_rows;
            db.tables.get_mut("PLOT").unwrap().rows = plot_rows;
            db.tables.get_mut("COND").unwrap().rows = cond_rows;
            db.tables.get_mut("TREE").unwrap().rows = tree_rows;

            let (mirror, _, pin) = fixture_mirror(&db);
            let res = query(
                &open_pinned(&pin, &mirror).unwrap(),
                &FiadbQuery {
                    pin,
                    select: Some(EvalSelect {
                        evalid: EVALID_A,
                        eval_typ: "EXPCURR".into(),
                    }),
                    extra_evalids: vec![],
                    domain: "planted_loblolly".into(),
                    reads_volume_biomass: true,
                },
                &td,
            )
            .unwrap();
            let got: BTreeSet<String> = res.plot_cns.into_iter().collect();
            assert_eq!(got, want_a);
            assert_eq!(res.rows.len(), want_a.len());
            for row in &res.rows {
                let EmittedCell::Id(plt) = &row.cells[1] else {
                    panic!("expected PLT_CN Id");
                };
                assert!(want_a.contains(plt));
            }
        }
    }

    #[test]
    fn prop_revision_never_rewrites() {
        let reg = load_repo_dialects();
        let td = tree_dialect(&reg);
        let (mut mirror, _, pin1) = fixture_mirror(&build_mini_db(MOD_V1, 19.25));
        let q1 = FiadbQuery {
            pin: pin1.clone(),
            select: Some(EvalSelect {
                evalid: EVALID_A,
                eval_typ: "EXPCURR".into(),
            }),
            extra_evalids: vec![],
            domain: "planted_loblolly".into(),
            reads_volume_biomass: true,
        };
        let baseline = encode(&query(&open_pinned(&pin1, &mirror).unwrap(), &q1, &td).unwrap().rows).unwrap();
        for rev in 1..=16u32 {
            let later = build_mini_db(&format!("2025-01-{rev:02}"), 19.25 + f64::from(rev))
                .to_p8_bytes()
                .unwrap();
            let sha = sha256(&later);
            mirror.register_bytes("fia.fiadb.tx", "SQLite_FIADB_TX.db", sha, later);
            let now_bytes = encode(&query(&open_pinned(&pin1, &mirror).unwrap(), &q1, &td).unwrap().rows).unwrap();
            assert_eq!(now_bytes, baseline);
            assert_eq!(mirror.open_count(sha), 0);
        }
    }

    #[test]
    fn prop_permutation_invariant() {
        let reg = load_repo_dialects();
        let td = tree_dialect(&reg);
        let base_db = build_mini_db(MOD_V1, 21.5);
        let (base_mirror, _, base_pin) = fixture_mirror(&base_db);
        let base_res = query(
            &open_pinned(&base_pin, &base_mirror).unwrap(),
            &FiadbQuery {
                pin: base_pin,
                select: Some(EvalSelect {
                    evalid: EVALID_A,
                    eval_typ: "EXPCURR".into(),
                }),
                extra_evalids: vec![],
                domain: "planted_loblolly".into(),
                reads_volume_biomass: true,
            },
            &td,
        )
        .unwrap();
        let base_bytes = encode(&base_res.rows).unwrap();

        let mut rng = 0x5eed_cafe_u64;
        for _ in 0..32 {
            let mut perm_db = base_db.clone();
            for tbl in perm_db.tables.values_mut() {
                let n = tbl.rows.len();
                for i in (1..n).rev() {
                    let j = (splitmix64(&mut rng) as usize) % (i + 1);
                    tbl.rows.swap(i, j);
                }
            }
            let (m, _, p) = fixture_mirror(&perm_db);
            let r = query(
                &open_pinned(&p, &m).unwrap(),
                &FiadbQuery {
                    pin: p,
                    select: Some(EvalSelect {
                        evalid: EVALID_A,
                        eval_typ: "EXPCURR".into(),
                    }),
                    extra_evalids: vec![],
                    domain: "planted_loblolly".into(),
                    reads_volume_biomass: true,
                },
                &td,
            )
            .unwrap();
            assert_eq!(encode(&r.rows).unwrap(), base_bytes);
            assert_eq!(r.report.cas_digest, base_res.report.cas_digest);
        }
    }

    // ---- BD-099 Week-1 FIADB admission & OPEN-DATA-1 logged query tests ----
    #[test]
    fn admits_seven_states() {
        crate::sources::fiadb_week1::test_impl::admits_seven_states();
    }
    #[test]
    fn pending_state_268() {
        crate::sources::fiadb_week1::test_impl::pending_state_268();
    }
    #[test]
    fn no_refetch_of_captured() {
        crate::sources::fiadb_week1::test_impl::no_refetch_of_captured();
    }
    #[test]
    fn mvc_tier_by_state() {
        crate::sources::fiadb_week1::test_impl::mvc_tier_by_state();
    }
    #[test]
    fn products_split_by_method() {
        crate::sources::fiadb_week1::test_impl::products_split_by_method();
    }
    #[test]
    fn tamper_218() {
        crate::sources::fiadb_week1::test_impl::tamper_218();
    }
    #[test]
    fn query_log_binds_inputs() {
        crate::sources::fiadb_week1::test_impl::query_log_binds_inputs();
    }
    #[test]
    fn source_rows_added() {
        crate::sources::fiadb_week1::test_impl::source_rows_added();
    }
    #[test]
    fn popeval_csv_matches_member() {
        crate::sources::fiadb_week1::test_impl::popeval_csv_matches_member();
    }
    #[test]
    fn same_table_note_from_rationale() {
        crate::sources::fiadb_week1::test_impl::same_table_note_from_rationale();
    }
    #[test]
    fn url_unverified_pending() {
        crate::sources::fiadb_week1::test_impl::url_unverified_pending();
    }
    #[test]
    fn protected_in_custody() {
        crate::sources::fiadb_week1::test_impl::protected_in_custody();
    }
    #[test]
    fn query_log_states_predicate() {
        crate::sources::fiadb_week1::test_impl::query_log_states_predicate();
    }
    #[test]
    fn query_single_evalid() {
        crate::sources::fiadb_week1::test_impl::query_single_evalid();
    }
    #[test]
    fn prop_week1_admission_idempotent() {
        crate::sources::fiadb_week1::test_impl::prop_week1_admission_idempotent();
    }
    #[test]
    fn prop_week1_counts_order_invariant() {
        crate::sources::fiadb_week1::test_impl::prop_week1_counts_order_invariant();
    }
}
