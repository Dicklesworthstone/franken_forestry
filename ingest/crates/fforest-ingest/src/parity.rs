//! §30.11 `GATE-INT-FSQL-02` parity evaluator, `FF-ORA-SQLITE3` pin verifier, budget/kill
//! state machine, `FMT-ORACLE-1` fixture `MANIFEST.json` builder/verifier, and run-slot
//! registration validator (`BD-113`; `B3D-WP-03-15`, `-25`, `-26`, `-32`, `-51`, `-59`, `-67`,
//! `B3D-WP-03F-12`, `B3D-WP-00F-2`, `B3D-WP-00F-a`, `B3D-WP-08-14`).
//!
//! Confinement invariants:
//! - Reads every candidate table (FIADB and GeoPackage alike) strictly through
//!   [`crate::sources::read_table`] (`B3D-WP-03-25`); zero direct SQLite engine paths exist here.
//! - Zero OS subprocess spawning (`check-caps`): `sqlite3` version and `ieee754_to_blob(0.1)`
//!   probes flow through [`Sqlite3Probe`].
//! - Zero wall-clock or monotonic timer reads.
//! - Never writes canonical `franken-stack.lock`, `registries/gates.toml`, or
//!   `docs/delivery/gates/GATE-INT-FSQL-02/` records while pinned binary/captures are absent.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use fforest_core::assurance::{
    FMT_ORACLE_DOMAIN, GateDef, GateRun, OracleCaptureRecord, Verdict, check_gate_registry,
    oracle_inputs_digest, oracle_outputs_digest, parse_gates_toml,
};
use fforest_core::canonical::{self, Canonical, Value, obj, require_fields};
use fforest_core::ids::{Digest32, HostId, Milestone, Sha256};
use fforest_core::refusal::{REF_218, REF_240, REF_526, REF_527, REF_553, Refusal};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::sha256::sha256;

use crate::sources::fsql02::{
    FSQL02_IEEE754_PROBE_EXPECTED, filter_in_scope_tables, hash_table_data,
};
use crate::sources::{TableReader, read_table};

/// Canonical `franken-stack.lock` row identifier for the pinned `sqlite3` CLI (`B3D-WP-03-59`).
pub const FF_ORA_SQLITE3_ID: &str = "FF-ORA-SQLITE3";

/// Canonical gate identifier in `registries/gates.toml`.
pub const GATE_INT_FSQL_02_ID: &str = "GATE-INT-FSQL-02";

/// Canonical kill identifier armed by `GATE-INT-FSQL-02` (`B3D-WP-03F-12`).
pub const KILL_SUB_FSQL_ID: &str = "KILL-SUB-FSQL";

/// Standing M0 run-slot scope string (`B3D-LEAD-09 (3)`).
pub const M0_DEFAULT_SCOPE: &str = "GATE-INT-FSQL-02 M0 TX LA GPKG";

/// Default per-file reader wall-time budget: 30 minutes (`1_800_000` ms; `B3D-WP-03-15`).
pub const DEFAULT_WALL_BUDGET_MS: u64 = 30 * 60 * 1_000;

/// Default per-file reader peak RSS budget: 8 GiB (`8_388_608` KiB; `B3D-WP-03-15`).
pub const DEFAULT_PEAK_RSS_BUDGET_KIB: u64 = 8 * 1024 * 1024;

/// BLAKE3 `derive_key` domain for `KillAssessment` P-8 digests (§36.1).
pub const KILL_ASSESSMENT_DOMAIN: &str = "FMT-GATEREC-1/kill-assessment";

fn ref_218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn ref_240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("owned refusal 240")
}

fn ref_526(loc: &str) -> Refusal {
    Refusal::at(REF_526, loc).expect("owned refusal 526")
}

fn ref_527(loc: &str) -> Refusal {
    Refusal::at(REF_527, loc).expect("owned refusal 527")
}

fn ref_553(loc: &str) -> Refusal {
    Refusal::at(REF_553, loc).expect("owned refusal 553")
}

/// Pinned `FF-ORA-SQLITE3` row representation matching `FMT-STACK-1` `Posture::Oracle`,
/// `closure = "None"`, `pin = Tool { ver, sum }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sqlite3PinRow {
    pub id: String,
    pub ver: String,
    pub sum: Option<Sha256>,
    pub confined_to: Vec<String>,
}

impl Sqlite3PinRow {
    /// Construct a standard `FF-ORA-SQLITE3` row with canonical confinement list.
    pub fn new(ver: impl Into<String>, sum: Option<Sha256>) -> Self {
        Self {
            id: FF_ORA_SQLITE3_ID.to_owned(),
            ver: ver.into(),
            sum,
            confined_to: vec!["fixtures".to_owned(), "ingest runners".to_owned()],
        }
    }

    /// Canonical P-8 digest of this pin row (`derive_key("FMT-STACK-1/tool")`).
    pub fn digest(&self) -> Digest32 {
        let sum_val = match self.sum {
            Some(s) => s.to_value(),
            None => Value::Null,
        };
        let v = obj([
            ("confined_to", self.confined_to.to_value()),
            ("id", self.id.to_value()),
            ("sum", sum_val),
            ("ver", self.ver.to_value()),
        ]);
        let bytes = canonical::encode(&v).expect("valid Sqlite3PinRow P-8");
        Digest32::derive("FMT-STACK-1/tool", &bytes)
    }
}

/// Render an `FF-ORA-SQLITE3` `[[foundation]]` stanza in the §30.6 TOML subset.
pub fn render_sqlite3_pin_toml(row: &Sqlite3PinRow) -> String {
    let mut out = String::new();
    out.push_str("[[foundation]]\n");
    out.push_str(&format!("id = \"{}\"\n", escape_toml_str(&row.id)));
    out.push_str("posture = \"Oracle\"\n");
    out.push_str("closure = \"None\"\n");
    out.push_str("confined_to = [");
    for (idx, item) in row.confined_to.iter().enumerate() {
        if idx > 0 {
            out.push_str(", ");
        }
        out.push('"');
        out.push_str(&escape_toml_str(item));
        out.push('"');
    }
    out.push_str("]\n");
    out.push_str("[foundation.pin]\n");
    out.push_str("kind = \"Tool\"\n");
    out.push_str(&format!("ver = \"{}\"\n", escape_toml_str(&row.ver)));
    if let Some(sum) = row.sum {
        out.push_str(&format!("sum = \"{sum}\"\n"));
    }
    out
}

fn escape_toml_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

/// Locate and decode the `FF-ORA-SQLITE3` row from `franken-stack.lock` bytes (§30.6 TOML subset).
/// Returns `Ok(None)` when the lock file contains no `FF-ORA-SQLITE3` row yet.
pub fn parse_sqlite3_pin_row(lock_toml: &[u8]) -> Result<Option<Sqlite3PinRow>, Refusal> {
    let doc = registry::parse("franken-stack.lock", lock_toml)
        .map_err(|_| ref_527("parity.pin.toml_syntax"))?;
    let Some(foundations) = doc.root.get("foundation") else {
        return Ok(None);
    };
    let TomlValue::Array(items) = foundations else {
        return Err(ref_526("parity.pin.foundation_not_array"));
    };
    let mut found: Option<Sqlite3PinRow> = None;
    for item in items {
        let TomlValue::Table(tbl) = item else {
            return Err(ref_526("parity.pin.foundation_entry_not_table"));
        };
        let Some(TomlValue::Str(id)) = tbl.get("id") else {
            continue;
        };
        if id != FF_ORA_SQLITE3_ID {
            continue;
        }
        if found.is_some() {
            return Err(ref_526("parity.pin.duplicate_ff_ora_sqlite3"));
        }
        let posture = match tbl.get("posture") {
            Some(TomlValue::Str(s)) => s.as_str(),
            _ => return Err(ref_526("parity.pin.missing_posture")),
        };
        if posture != "Oracle" {
            return Err(ref_526("parity.pin.wrong_posture"));
        }
        let closure = match tbl.get("closure") {
            Some(TomlValue::Str(s)) => s.as_str(),
            _ => return Err(ref_526("parity.pin.missing_closure")),
        };
        if !closure.eq_ignore_ascii_case("none") {
            return Err(ref_526("parity.pin.wrong_closure"));
        }
        let confined_to = match tbl.get("confined_to") {
            Some(TomlValue::Array(arr)) => {
                let mut v = Vec::with_capacity(arr.len());
                for elem in arr {
                    let TomlValue::Str(s) = elem else {
                        return Err(ref_526("parity.pin.bad_confined_to"));
                    };
                    v.push(s.clone());
                }
                v
            }
            _ => return Err(ref_526("parity.pin.missing_confined_to")),
        };
        let Some(TomlValue::Table(pin_tbl)) = tbl.get("pin") else {
            return Err(ref_526("parity.pin.missing_pin_table"));
        };
        let kind = match pin_tbl.get("kind") {
            Some(TomlValue::Str(s)) => s.as_str(),
            _ => return Err(ref_526("parity.pin.missing_pin_kind")),
        };
        if kind != "Tool" {
            return Err(ref_526("parity.pin.wrong_pin_kind"));
        }
        let ver = match pin_tbl.get("ver") {
            Some(TomlValue::Str(s)) if !s.trim().is_empty() => s.clone(),
            _ => return Err(ref_526("parity.pin.missing_ver")),
        };
        let sum = match pin_tbl.get("sum") {
            None => None,
            Some(TomlValue::Str(hex)) => {
                let dig = Digest32::from_hex_full(hex)
                    .map_err(|_| ref_526("parity.pin.invalid_sum_hex"))?;
                Some(Sha256(dig.0))
            }
            Some(_) => return Err(ref_526("parity.pin.sum_not_string")),
        };
        found = Some(Sqlite3PinRow {
            id: id.clone(),
            ver,
            sum,
            confined_to,
        });
    }
    Ok(found)
}

/// Probe interface verifying `sqlite3 --version` and `SELECT hex(ieee754_to_blob(0.1));`
/// without spawning OS subprocesses in `fforest-ingest::parity`.
pub trait Sqlite3Probe {
    /// Return trimmed stdout of `<binary> --version`, or `None` on failure.
    fn version(&self, binary_path: &Path) -> Option<String>;

    /// Execute `SELECT hex(ieee754_to_blob(0.1));` on `:memory:`, returning stdout (`Ok`) or
    /// stderr/error text (`Err`, e.g. `"Error: no such function: ieee754_to_blob"`).
    fn ieee754_probe(&self, binary_path: &Path) -> Result<String, String>;
}

/// Verify an `FF-ORA-SQLITE3` row against the on-disk executable and live probe output.
///
/// Refuses `FFOREST-REF-526` (`OracleToolUnpinned`, exit 6) on wrong row id, missing `sum`,
/// unreadable binary, SHA-256 mismatch, version mismatch, missing `ieee754_to_blob`, or probe
/// output != `3FB999999999999A`.
pub fn verify_sqlite3_pin(
    row: &Sqlite3PinRow,
    binary_path: &Path,
    probe: &dyn Sqlite3Probe,
) -> Result<(), Refusal> {
    if row.id != FF_ORA_SQLITE3_ID {
        return Err(ref_526("parity.pin.wrong_row_id"));
    }
    let Some(expected_sum) = row.sum else {
        return Err(ref_526("parity.pin.missing_binary_sum"));
    };
    let bytes = fs::read(binary_path).map_err(|_| ref_526("parity.pin.binary_unreadable"))?;
    if sha256(&bytes) != expected_sum {
        return Err(ref_526("parity.pin.binary_sha256_mismatch"));
    }
    let Some(actual_ver) = probe.version(binary_path) else {
        return Err(ref_526("parity.pin.version_probe_failed"));
    };
    if actual_ver.trim() != row.ver.trim() {
        return Err(ref_526("parity.pin.version_mismatch"));
    }
    let probe_out = probe
        .ieee754_probe(binary_path)
        .map_err(|_| ref_526("parity.pin.ieee754_builtin_missing"))?;
    if probe_out.trim() != FSQL02_IEEE754_PROBE_EXPECTED {
        return Err(ref_526("parity.pin.ieee754_probe_wrong_output"));
    }
    Ok(())
}

/// One `sqlite_schema` entry with `type = 'table'`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaEntry {
    pub name: String,
    /// True iff this table is a GeoPackage R-tree virtual table (`rtree_<t>_<c>`).
    pub is_rtree_vtable: bool,
}

/// Per-table measurement produced independently by either reader (`sqlite3` or candidate).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableMeasurement {
    pub columns: Vec<String>,
    pub hash: Digest32,
    pub count: u64,
}

/// ClosureProbe-style per-file resource measurements on the record's host (`B3D-WP-03-15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReaderMetrics {
    pub run_ms: u64,
    pub peak_rss_kib: u64,
}

/// Per-file reader budget limits (`Default` = 30 min wall time, 8 GiB peak RSS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BudgetLimits {
    pub wall_ms: u64,
    pub peak_rss_kib: u64,
}

impl Default for BudgetLimits {
    fn default() -> Self {
        Self {
            wall_ms: DEFAULT_WALL_BUDGET_MS,
            peak_rss_kib: DEFAULT_PEAK_RSS_BUDGET_KIB,
        }
    }
}

impl BudgetLimits {
    /// Strict subprocess timeout for `sqlite3` (`2 * wall_ms`, `B3D-WP-03-59 (5)`).
    pub const fn sqlite3_timeout_ms(self) -> u64 {
        self.wall_ms.saturating_mul(2)
    }

    pub const fn is_over_1x(self, m: ReaderMetrics) -> bool {
        m.run_ms > self.wall_ms || m.peak_rss_kib > self.peak_rss_kib
    }

    pub const fn is_over_2x(self, m: ReaderMetrics) -> bool {
        m.run_ms > self.wall_ms.saturating_mul(2)
            || m.peak_rss_kib > self.peak_rss_kib.saturating_mul(2)
    }
}

/// Enumerate and hash every in-scope table of a database (FIADB or GeoPackage) strictly through
/// [`crate::sources::read_table`] (`B3D-WP-03-25`).
pub fn read_database_via_sources(
    schema: &[SchemaEntry],
    reader: &dyn TableReader,
) -> Result<BTreeMap<String, TableMeasurement>, Refusal> {
    let rtree_vtables: BTreeSet<String> = schema
        .iter()
        .filter(|e| e.is_rtree_vtable)
        .map(|e| e.name.clone())
        .collect();
    let in_scope = filter_in_scope_tables(schema.iter().map(|e| e.name.as_str()), &rtree_vtables);
    let mut out = BTreeMap::new();
    for table_name in in_scope {
        let data = read_table(reader, &table_name)?;
        let (hash, count) = hash_table_data(&data)?;
        out.insert(
            table_name,
            TableMeasurement {
                columns: data.columns,
                hash,
                count,
            },
        );
    }
    Ok(out)
}

/// Outcome of reading one SQLite/GeoPackage file with the pinned `sqlite3` oracle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OracleReadOutcome {
    Ok {
        tables: BTreeMap<String, TableMeasurement>,
        metrics: ReaderMetrics,
    },
    NonZeroExit {
        status: i32,
        stderr_sha256: Sha256,
    },
    /// Killed at `2 * budget.wall_ms` (`B3D-WP-03-59 (5)`).
    TimedOut { elapsed_ms: u64 },
    Truncated { detail: String },
}

/// Outcome of reading one SQLite/GeoPackage file with the candidate (`fsqlite`) reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CandidateReadOutcome {
    Ok {
        tables: BTreeMap<String, TableMeasurement>,
        metrics: ReaderMetrics,
    },
    Error { detail: String },
    Truncated { table: String, rows_read: u64 },
}

/// One input database pair submitted to [`evaluate_gate_parity`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileParityInput {
    pub label: String,
    pub input_sha256: Sha256,
    pub oracle: OracleReadOutcome,
    pub candidate: CandidateReadOutcome,
}

/// Per-table parity comparison row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableComparison {
    pub table: String,
    pub columns_match: bool,
    pub oracle_hash: Option<Digest32>,
    pub oracle_count: Option<u64>,
    pub candidate_hash: Option<Digest32>,
    pub candidate_count: Option<u64>,
    pub matched: bool,
    pub reason: Option<String>,
}

/// Classified per-file outcome matching §30.11 + `B3D-WP-03-15`, `-59`, `B3D-WP-03F-12`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileParityOutcome {
    Pass,
    /// Over 1x budget but <= 2x on either reader; Fail without `KILL-SUB-FSQL`.
    FailOverBudgetWithin2x,
    /// Table list, column list, hash, count, or candidate truncation/error mismatch; fires kill.
    FailParityMismatch,
    /// Candidate exceeded 2x wall time or 2x peak RSS; fires `KILL-SUB-FSQL`.
    FailCandidateOver2x,
    /// Oracle non-zero exit, 2x timeout, >2x peak RSS/wall, or truncation -> `553` `Indeterminate`,
    /// NEVER fires `KILL-SUB-FSQL` (`B3D-WP-03F-12`).
    OracleFailure553,
}

/// Per-file parity and resource report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileParityReport {
    pub label: String,
    pub input_sha256: Sha256,
    pub host: HostId,
    pub oracle_metrics: Option<ReaderMetrics>,
    pub candidate_metrics: Option<ReaderMetrics>,
    pub tables: Vec<TableComparison>,
    pub outcome: FileParityOutcome,
    pub refusal: Option<Refusal>,
}

/// Full `GATE-INT-FSQL-02` evaluation report across TX, LA, and GeoPackage inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateParityReport {
    pub gate: String,
    pub scope: String,
    pub host: HostId,
    pub pin_row_digest: Option<Digest32>,
    pub fixture_digest: Option<Digest32>,
    pub files: Vec<FileParityReport>,
    pub verdict: Verdict,
    pub kill_sub_fsql_fired: bool,
    pub kill_assessment_digest: Option<Digest32>,
    pub bd905_pass_bound: Option<Digest32>,
    pub run_closed: bool,
    pub refusal: Option<Refusal>,
}

impl GateParityReport {
    /// Bind a passing `BD-905` fallback record to close a `KILL-SUB-FSQL` Fail run (§36.1).
    pub fn bind_bd905_fallback(&mut self, bd905_pass_record: Digest32) {
        if self.verdict == Verdict::Fail && self.kill_sub_fsql_fired {
            self.bd905_pass_bound = Some(bd905_pass_record);
            self.run_closed = true;
        }
    }

    /// Canonical P-8 JSON bytes describing this parity report's measurements and dispositions.
    pub fn to_p8(&self) -> Vec<u8> {
        let files_val = Value::Array(
            self.files
                .iter()
                .map(|f| {
                    let outcome_str = match f.outcome {
                        FileParityOutcome::Pass => "Pass",
                        FileParityOutcome::FailOverBudgetWithin2x => "FailOverBudgetWithin2x",
                        FileParityOutcome::FailParityMismatch => "FailParityMismatch",
                        FileParityOutcome::FailCandidateOver2x => "FailCandidateOver2x",
                        FileParityOutcome::OracleFailure553 => "OracleFailure553",
                    };
                    let metrics_val = |m: Option<ReaderMetrics>| match m {
                        Some(rm) => obj([
                            ("peak_rss_kib", rm.peak_rss_kib.to_value()),
                            ("run_ms", rm.run_ms.to_value()),
                        ]),
                        None => Value::Null,
                    };
                    let tables_val = Value::Array(
                        f.tables
                            .iter()
                            .map(|t| {
                                obj([
                                    ("candidate_count", t.candidate_count.to_value()),
                                    ("candidate_hash", t.candidate_hash.to_value()),
                                    ("columns_match", t.columns_match.to_value()),
                                    ("matched", t.matched.to_value()),
                                    ("oracle_count", t.oracle_count.to_value()),
                                    ("oracle_hash", t.oracle_hash.to_value()),
                                    ("reason", t.reason.to_value()),
                                    ("table", t.table.to_value()),
                                ])
                            })
                            .collect(),
                    );
                    obj([
                        ("candidate_metrics", metrics_val(f.candidate_metrics)),
                        ("host", f.host.to_value()),
                        ("input_sha256", f.input_sha256.to_value()),
                        ("label", f.label.to_value()),
                        ("oracle_metrics", metrics_val(f.oracle_metrics)),
                        ("outcome", Value::str(outcome_str)),
                        ("tables", tables_val),
                    ])
                })
                .collect(),
        );
        let v = obj([
            ("bd905_pass_bound", self.bd905_pass_bound.to_value()),
            ("files", files_val),
            ("fixture_digest", self.fixture_digest.to_value()),
            ("gate", self.gate.to_value()),
            ("host", self.host.to_value()),
            (
                "kill_assessment_digest",
                self.kill_assessment_digest.to_value(),
            ),
            ("kill_sub_fsql_fired", self.kill_sub_fsql_fired.to_value()),
            ("pin_row_digest", self.pin_row_digest.to_value()),
            ("run_closed", self.run_closed.to_value()),
            ("scope", self.scope.to_value()),
            ("verdict", self.verdict.to_value()),
        ]);
        canonical::encode(&v).expect("valid GateParityReport P-8")
    }
}

/// Evaluate one database file against the §30.11 parity and budget rules.
pub fn evaluate_file_parity(
    input: &FileParityInput,
    host: &HostId,
    budget: BudgetLimits,
) -> FileParityReport {
    let cand_metrics = match &input.candidate {
        CandidateReadOutcome::Ok { metrics, .. } => Some(*metrics),
        CandidateReadOutcome::Error { .. } | CandidateReadOutcome::Truncated { .. } => None,
    };

    // Candidate error / truncation is always a candidate parity mismatch, never 553.
    match &input.candidate {
        CandidateReadOutcome::Error { detail } => {
            return FileParityReport {
                label: input.label.clone(),
                input_sha256: input.input_sha256,
                host: host.clone(),
                oracle_metrics: oracle_metrics_of(&input.oracle),
                candidate_metrics: None,
                tables: vec![TableComparison {
                    table: "*".to_owned(),
                    columns_match: false,
                    oracle_hash: None,
                    oracle_count: None,
                    candidate_hash: None,
                    candidate_count: None,
                    matched: false,
                    reason: Some(format!("candidate_error:{detail}")),
                }],
                outcome: FileParityOutcome::FailParityMismatch,
                refusal: None,
            };
        }
        CandidateReadOutcome::Truncated { table, rows_read } => {
            return FileParityReport {
                label: input.label.clone(),
                input_sha256: input.input_sha256,
                host: host.clone(),
                oracle_metrics: oracle_metrics_of(&input.oracle),
                candidate_metrics: None,
                tables: vec![TableComparison {
                    table: table.clone(),
                    columns_match: false,
                    oracle_hash: None,
                    oracle_count: None,
                    candidate_hash: None,
                    candidate_count: Some(*rows_read),
                    matched: false,
                    reason: Some("candidate_truncated".to_owned()),
                }],
                outcome: FileParityOutcome::FailParityMismatch,
                refusal: None,
            };
        }
        CandidateReadOutcome::Ok { .. } => {}
    }

    // Oracle failures (non-zero exit, 2x timeout, truncation, >2x RSS/wall) yield 553 Indeterminate,
    // never KILL-SUB-FSQL (B3D-WP-03-59 (5), B3D-WP-03F-12).
    let (oracle_tables, oracle_metrics) = match &input.oracle {
        OracleReadOutcome::NonZeroExit { .. } => {
            return oracle_553_report(input, host, None, cand_metrics, "parity.oracle.nonzero_exit");
        }
        OracleReadOutcome::TimedOut { elapsed_ms } => {
            return oracle_553_report(
                input,
                host,
                Some(ReaderMetrics {
                    run_ms: *elapsed_ms,
                    peak_rss_kib: 0,
                }),
                cand_metrics,
                "parity.oracle.timeout_2x",
            );
        }
        OracleReadOutcome::Truncated { .. } => {
            return oracle_553_report(input, host, None, cand_metrics, "parity.oracle.truncated");
        }
        OracleReadOutcome::Ok { tables, metrics } => {
            if budget.is_over_2x(*metrics) {
                return oracle_553_report(
                    input,
                    host,
                    Some(*metrics),
                    cand_metrics,
                    "parity.oracle.over_2x_budget",
                );
            }
            (tables, *metrics)
        }
    };

    let CandidateReadOutcome::Ok {
        tables: cand_tables,
        metrics: cand_m,
    } = &input.candidate
    else {
        unreachable!("handled candidate failure above");
    };

    // Compare sorted union of enumerated table names, column lists, counts, and hashes.
    let mut all_names: BTreeSet<&str> = BTreeSet::new();
    for k in oracle_tables.keys() {
        all_names.insert(k.as_str());
    }
    for k in cand_tables.keys() {
        all_names.insert(k.as_str());
    }
    let mut comparisons = Vec::with_capacity(all_names.len());
    let mut any_mismatch = false;
    for name in all_names {
        match (oracle_tables.get(name), cand_tables.get(name)) {
            (Some(o), Some(c)) => {
                let cols_ok = o.columns == c.columns;
                let count_ok = o.count == c.count;
                let hash_ok = o.hash == c.hash;
                let matched = cols_ok && count_ok && hash_ok;
                if !matched {
                    any_mismatch = true;
                }
                let reason = if matched {
                    None
                } else if !cols_ok {
                    Some("column_list_mismatch".to_owned())
                } else if !count_ok {
                    Some("row_count_mismatch".to_owned())
                } else {
                    Some("table_hash_mismatch".to_owned())
                };
                comparisons.push(TableComparison {
                    table: name.to_owned(),
                    columns_match: cols_ok,
                    oracle_hash: Some(o.hash),
                    oracle_count: Some(o.count),
                    candidate_hash: Some(c.hash),
                    candidate_count: Some(c.count),
                    matched,
                    reason,
                });
            }
            (Some(o), None) => {
                any_mismatch = true;
                comparisons.push(TableComparison {
                    table: name.to_owned(),
                    columns_match: false,
                    oracle_hash: Some(o.hash),
                    oracle_count: Some(o.count),
                    candidate_hash: None,
                    candidate_count: None,
                    matched: false,
                    reason: Some("missing_in_candidate".to_owned()),
                });
            }
            (None, Some(c)) => {
                any_mismatch = true;
                comparisons.push(TableComparison {
                    table: name.to_owned(),
                    columns_match: false,
                    oracle_hash: None,
                    oracle_count: None,
                    candidate_hash: Some(c.hash),
                    candidate_count: Some(c.count),
                    matched: false,
                    reason: Some("extra_in_candidate".to_owned()),
                });
            }
            (None, None) => unreachable!("name came from union"),
        }
    }

    let outcome = if any_mismatch {
        FileParityOutcome::FailParityMismatch
    } else if budget.is_over_2x(*cand_m) {
        FileParityOutcome::FailCandidateOver2x
    } else if budget.is_over_1x(*cand_m) || budget.is_over_1x(oracle_metrics) {
        FileParityOutcome::FailOverBudgetWithin2x
    } else {
        FileParityOutcome::Pass
    };

    FileParityReport {
        label: input.label.clone(),
        input_sha256: input.input_sha256,
        host: host.clone(),
        oracle_metrics: Some(oracle_metrics),
        candidate_metrics: Some(*cand_m),
        tables: comparisons,
        outcome,
        refusal: None,
    }
}

fn oracle_metrics_of(o: &OracleReadOutcome) -> Option<ReaderMetrics> {
    match o {
        OracleReadOutcome::Ok { metrics, .. } => Some(*metrics),
        OracleReadOutcome::TimedOut { elapsed_ms } => Some(ReaderMetrics {
            run_ms: *elapsed_ms,
            peak_rss_kib: 0,
        }),
        OracleReadOutcome::NonZeroExit { .. } | OracleReadOutcome::Truncated { .. } => None,
    }
}

fn oracle_553_report(
    input: &FileParityInput,
    host: &HostId,
    oracle_metrics: Option<ReaderMetrics>,
    candidate_metrics: Option<ReaderMetrics>,
    loc: &str,
) -> FileParityReport {
    FileParityReport {
        label: input.label.clone(),
        input_sha256: input.input_sha256,
        host: host.clone(),
        oracle_metrics,
        candidate_metrics,
        tables: Vec::new(),
        outcome: FileParityOutcome::OracleFailure553,
        refusal: Some(ref_553(loc)),
    }
}

/// Request bundling all inputs for [`evaluate_gate_parity`].
#[derive(Clone, Debug)]
pub struct GateParityRequest {
    pub scope: String,
    pub host: HostId,
    pub pin_check: Result<Digest32, Refusal>,
    pub fixture_digest: Option<Digest32>,
    pub budget: BudgetLimits,
    pub files: Vec<FileParityInput>,
}

/// Evaluate `GATE-INT-FSQL-02` across all supplied inputs without computing any parity verdict
/// when the `FF-ORA-SQLITE3` pin fails (`Verdict::Pending` + `526/6`).
pub fn evaluate_gate_parity(req: &GateParityRequest) -> GateParityReport {
    let pin_row_digest = match &req.pin_check {
        Ok(d) => *d,
        Err(refusal) => {
            return GateParityReport {
                gate: GATE_INT_FSQL_02_ID.to_owned(),
                scope: req.scope.clone(),
                host: req.host.clone(),
                pin_row_digest: None,
                fixture_digest: req.fixture_digest,
                files: Vec::new(),
                verdict: Verdict::Pending,
                kill_sub_fsql_fired: false,
                kill_assessment_digest: None,
                bd905_pass_bound: None,
                run_closed: false,
                refusal: Some(refusal.clone()),
            };
        }
    };

    if req.files.is_empty() {
        return GateParityReport {
            gate: GATE_INT_FSQL_02_ID.to_owned(),
            scope: req.scope.clone(),
            host: req.host.clone(),
            pin_row_digest: Some(pin_row_digest),
            fixture_digest: req.fixture_digest,
            files: Vec::new(),
            verdict: Verdict::Pending,
            kill_sub_fsql_fired: false,
            kill_assessment_digest: None,
            bd905_pass_bound: None,
            run_closed: false,
            refusal: None,
        };
    }

    let reports: Vec<FileParityReport> = req
        .files
        .iter()
        .map(|f| evaluate_file_parity(f, &req.host, req.budget))
        .collect();

    let kill_fired = reports.iter().any(|r| {
        matches!(
            r.outcome,
            FileParityOutcome::FailParityMismatch | FileParityOutcome::FailCandidateOver2x
        )
    });
    let oracle_553 = reports
        .iter()
        .find(|r| r.outcome == FileParityOutcome::OracleFailure553)
        .and_then(|r| r.refusal.clone());
    let over_1x = reports
        .iter()
        .any(|r| r.outcome == FileParityOutcome::FailOverBudgetWithin2x);

    let (verdict, kill_digest, run_closed, refusal) = if kill_fired {
        let support = build_kill_assessment_p8(&req.scope, &req.host, pin_row_digest, &reports);
        let dig = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &support);
        (Verdict::Fail, Some(dig), false, None)
    } else if let Some(r553) = oracle_553 {
        (Verdict::Indeterminate, None, false, Some(r553))
    } else if over_1x {
        (Verdict::Fail, None, false, None)
    } else {
        (Verdict::Pass, None, true, None)
    };

    GateParityReport {
        gate: GATE_INT_FSQL_02_ID.to_owned(),
        scope: req.scope.clone(),
        host: req.host.clone(),
        pin_row_digest: Some(pin_row_digest),
        fixture_digest: req.fixture_digest,
        files: reports,
        verdict,
        kill_sub_fsql_fired: kill_fired,
        kill_assessment_digest: kill_digest,
        bd905_pass_bound: None,
        run_closed,
        refusal,
    }
}

fn build_kill_assessment_p8(
    scope: &str,
    host: &HostId,
    pin_row_digest: Digest32,
    files: &[FileParityReport],
) -> Vec<u8> {
    let failing: Vec<Value> = files
        .iter()
        .filter(|f| {
            matches!(
                f.outcome,
                FileParityOutcome::FailParityMismatch | FileParityOutcome::FailCandidateOver2x
            )
        })
        .map(|f| {
            let reason = match f.outcome {
                FileParityOutcome::FailParityMismatch => "parity_mismatch",
                FileParityOutcome::FailCandidateOver2x => "candidate_over_2x_budget",
                _ => unreachable!(),
            };
            obj([
                ("input_sha256", f.input_sha256.to_value()),
                ("label", f.label.to_value()),
                ("reason", Value::str(reason)),
            ])
        })
        .collect();
    let v = obj([
        ("fallback_bead", Value::str("BD-905")),
        ("failing_files", Value::Array(failing)),
        ("gate", Value::str(GATE_INT_FSQL_02_ID)),
        ("host", host.to_value()),
        ("kill", Value::str(KILL_SUB_FSQL_ID)),
        ("pin_row_digest", pin_row_digest.to_value()),
        ("scope", Value::str(scope)),
    ]);
    canonical::encode(&v).expect("valid kill assessment P-8")
}

/// One entry of a fixture root's P-8 `MANIFEST.json` (`B3D-WP-08-14`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixtureManifestEntry {
    pub id: Digest32,
    pub capture: String,
    pub inputs: Digest32,
    pub outputs: Digest32,
    pub seeds: Option<String>,
    pub harness: Option<String>,
    pub supersedes: Option<Digest32>,
}

impl Canonical for FixtureManifestEntry {
    fn to_value(&self) -> Value {
        obj([
            ("capture", self.capture.to_value()),
            ("harness", self.harness.to_value()),
            ("id", self.id.to_value()),
            ("inputs", self.inputs.to_value()),
            ("outputs", self.outputs.to_value()),
            ("seeds", self.seeds.to_value()),
            ("supersedes", self.supersedes.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(
            value,
            &[
                "capture",
                "harness",
                "id",
                "inputs",
                "outputs",
                "seeds",
                "supersedes",
            ],
        )?;
        Ok(Self {
            id: Digest32::from_value(value.get("id").expect("checked"))?,
            capture: String::from_value(value.get("capture").expect("checked"))?,
            inputs: Digest32::from_value(value.get("inputs").expect("checked"))?,
            outputs: Digest32::from_value(value.get("outputs").expect("checked"))?,
            seeds: Option::<String>::from_value(value.get("seeds").expect("checked"))?,
            harness: Option::<String>::from_value(value.get("harness").expect("checked"))?,
            supersedes: Option::<Digest32>::from_value(value.get("supersedes").expect("checked"))?,
        })
    }
}

/// Encode a fixture root `MANIFEST.json` as canonical P-8 JSON array of [`FixtureManifestEntry`].
pub fn build_fixture_manifest_p8(entries: &[FixtureManifestEntry]) -> Result<Vec<u8>, Refusal> {
    let arr = Value::Array(entries.iter().map(Canonical::to_value).collect());
    canonical::encode(&arr).map_err(|_| ref_218("parity.fixture_manifest.encode"))
}

/// Strictly verify one `FMT-ORACLE-1` fixture `MANIFEST.json` against its canonical capture bytes
/// and sorted `(relative_path, sha256)` input/output file lists (`B3D-WP-08-14`).
pub fn verify_fixture_manifest_p8(
    manifest_bytes: &[u8],
    capture_relpath: &str,
    capture_bytes: &[u8],
    input_files: &[(&str, Sha256)],
    output_files: &[(&str, Sha256)],
) -> Result<FixtureManifestEntry, Refusal> {
    let val =
        canonical::decode(manifest_bytes).map_err(|_| ref_218("parity.fixture_manifest.decode"))?;
    let items = val
        .as_array()
        .ok_or_else(|| ref_218("parity.fixture_manifest.not_array"))?;
    let reencoded =
        canonical::encode(&val).map_err(|_| ref_218("parity.fixture_manifest.reencode"))?;
    if reencoded != manifest_bytes {
        return Err(ref_218("parity.fixture_manifest.noncanonical"));
    }

    let capture = OracleCaptureRecord::from_p8(capture_bytes)
        .map_err(|_| ref_218("parity.fixture_manifest.capture_p8"))?;
    let capture_reencoded = capture
        .to_p8()
        .map_err(|_| ref_218("parity.fixture_manifest.capture_reencode"))?;
    if capture_reencoded != capture_bytes {
        return Err(ref_218("parity.fixture_manifest.capture_noncanonical"));
    }
    if !capture.has_valid_tool_sha_shape() {
        return Err(ref_218("parity.fixture_manifest.tool_sha_shape"));
    }

    let expected_id = Digest32::derive(FMT_ORACLE_DOMAIN, capture_bytes);
    let expected_inputs =
        oracle_inputs_digest(input_files).map_err(|_| ref_218("parity.fixture_manifest.inputs"))?;
    let expected_outputs = oracle_outputs_digest(output_files)
        .map_err(|_| ref_218("parity.fixture_manifest.outputs"))?;
    if capture.inputs != expected_inputs || capture.outputs != expected_outputs {
        return Err(ref_218("parity.fixture_manifest.capture_io_mismatch"));
    }

    for item in items {
        let entry = FixtureManifestEntry::from_value(item)
            .map_err(|_| ref_218("parity.fixture_manifest.entry_schema"))?;
        if entry.capture == capture_relpath {
            if entry.id != expected_id
                || entry.inputs != expected_inputs
                || entry.outputs != expected_outputs
            {
                return Err(ref_218("parity.fixture_manifest.digest_mismatch"));
            }
            return Ok(entry);
        }
    }
    Err(ref_218("parity.fixture_manifest.entry_missing"))
}

/// Outcome of `xtask gate record <GATE> --register <row.toml>` (`B3D-WP-00F-a`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisterOutcome {
    Inserted,
    RunsAppended(Vec<GateRun>),
}

/// Pure in-memory validation mirroring `B3D-WP-00F-a` for `GATE-INT-FSQL-02`.
///
/// Refuses `FFOREST-REF-240` (exit 8) for malformed rows, wrong gate id, any `argv` key,
/// duplicate canonically byte-equal registration, non-`runs` field edits, or changes/removals
/// affecting any slot listed in `exported_slots`.
pub fn register_fsql02_run_slot(
    existing_toml: &[u8],
    candidate_toml: &[u8],
    exported_slots: &BTreeSet<(Milestone, String)>,
) -> Result<(Vec<GateDef>, RegisterOutcome), Refusal> {
    let raw_cand = registry::parse("candidate.toml", candidate_toml)
        .map_err(|_| ref_240("parity.register.candidate_toml_syntax"))?;
    if let Some(TomlValue::Array(arr)) = raw_cand.root.get("gate") {
        for item in arr {
            if let TomlValue::Table(tbl) = item
                && tbl.get("argv").is_some()
            {
                return Err(ref_240("parity.register.argv_forbidden"));
            }
        }
    }

    let mut existing = parse_gates_toml("registries/gates.toml", existing_toml)?;
    let candidates = parse_gates_toml("candidate.toml", candidate_toml)?;
    if candidates.len() != 1 {
        return Err(ref_240("parity.register.expected_single_row"));
    }
    let cand = candidates.into_iter().next().expect("len == 1");
    if cand.id.as_str() != GATE_INT_FSQL_02_ID {
        return Err(ref_240("parity.register.wrong_gate_id"));
    }

    let outcome = if let Some(cur) = existing
        .iter_mut()
        .find(|g| g.id.as_str() == GATE_INT_FSQL_02_ID)
    {
        let non_runs_equal = cur.claim == cand.claim
            && cur.owner == cand.owner
            && cur.threshold == cand.threshold
            && cur.alias_of == cand.alias_of
            && cur.arms == cand.arms
            && cur.alpha == cand.alpha
            && cur.operating_curve == cand.operating_curve;
        if !non_runs_equal {
            return Err(ref_240("parity.register.non_runs_field_changed"));
        }
        let cur_p8 = cur.to_p8().map_err(|_| ref_240("parity.register.cur_p8"))?;
        let cand_p8 = cand
            .to_p8()
            .map_err(|_| ref_240("parity.register.cand_p8"))?;
        if cur_p8 == cand_p8 {
            return Err(ref_240("parity.register.duplicate_row"));
        }
        // Every existing slot must remain intact (especially any already-exported slot).
        for slot in &cur.runs {
            let key = (slot.milestone, slot.scope.clone());
            let kept = cand.runs.iter().any(|r| r == slot);
            if !kept {
                let loc = if exported_slots.contains(&key) {
                    "parity.register.exported_slot_modified"
                } else {
                    "parity.register.existing_slot_removed"
                };
                return Err(ref_240(loc));
            }
        }
        let mut appended = Vec::new();
        for run in &cand.runs {
            if !cur.runs.contains(run) {
                cur.runs.push(run.clone());
                appended.push(run.clone());
            }
        }
        if appended.is_empty() {
            return Err(ref_240("parity.register.duplicate_row"));
        }
        RegisterOutcome::RunsAppended(appended)
    } else {
        if !exported_slots.is_empty() {
            return Err(ref_240("parity.register.insert_after_first_run"));
        }
        existing.push(cand);
        RegisterOutcome::Inserted
    };

    existing.sort_by(|a, b| a.id.as_str().as_bytes().cmp(b.id.as_str().as_bytes()));
    check_gate_registry(&existing)?;
    Ok((existing, outcome))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use fforest_core::assurance::ClaimType;
    use fforest_core::data_contract::LicenceSet;
    use fforest_core::ids::{BeadId, OracleId, PersonId, Principal, RoleId};
    use fforest_core::time::ForestTime;

    use super::*;
    use crate::sources::fsql02::{
        Fsql02Tag, frame_row, frame_sql_value, fsql_scope_mini_table_t, render_cell, table_hash,
    };
    use crate::sources::{SqlValue, TableData};

    static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest-parity-{tag}-{}-{n}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    struct MapReader {
        tables: BTreeMap<String, TableData>,
    }

    impl TableReader for MapReader {
        fn read_table(&self, table: &str) -> Result<TableData, Refusal> {
            self.tables
                .get(table)
                .cloned()
                .ok_or_else(|| ref_218("parity.test.missing_table"))
        }
    }

    struct StubProbe {
        ver: Option<String>,
        ieee: Result<String, String>,
    }

    impl Sqlite3Probe for StubProbe {
        fn version(&self, _binary_path: &Path) -> Option<String> {
            self.ver.clone()
        }

        fn ieee754_probe(&self, _binary_path: &Path) -> Result<String, String> {
            self.ieee.clone()
        }
    }

    fn host_id() -> HostId {
        HostId::new("host-m0-test").expect("valid host id")
    }

    fn clean_tables() -> BTreeMap<String, TableData> {
        let mut m = BTreeMap::new();
        m.insert("t".to_owned(), fsql_scope_mini_table_t());
        m
    }

    fn measured_fixture() -> BTreeMap<String, TableMeasurement> {
        let schema = vec![
            SchemaEntry {
                name: "t".into(),
                is_rtree_vtable: false,
            },
            SchemaEntry {
                name: "sqlite_stat1".into(),
                is_rtree_vtable: false,
            },
            SchemaEntry {
                name: "rtree_t_geom".into(),
                is_rtree_vtable: true,
            },
            SchemaEntry {
                name: "rtree_t_geom_node".into(),
                is_rtree_vtable: false,
            },
            SchemaEntry {
                name: "rtree_t_geom_parent".into(),
                is_rtree_vtable: false,
            },
            SchemaEntry {
                name: "rtree_t_geom_rowid".into(),
                is_rtree_vtable: false,
            },
        ];
        let reader = MapReader {
            tables: clean_tables(),
        };
        read_database_via_sources(&schema, &reader).expect("read fixture")
    }

    #[test]
    fn scope_excludes_sqlite_and_rtree() {
        let measured = measured_fixture();
        let keys: Vec<&str> = measured.keys().map(String::as_str).collect();
        assert_eq!(keys, vec!["t"]);
    }

    #[test]
    fn gpkg_metadata_in_scope() {
        let rtrees = BTreeSet::from(["rtree_stands_geom".to_owned()]);
        let tables = [
            "gpkg_contents",
            "gpkg_spatial_ref_sys",
            "gpkg_geometry_columns",
            "gpkg_extensions",
            "stands",
            "sqlite_sequence",
            "sqlite_stat1",
            "rtree_stands_geom",
            "rtree_stands_geom_node",
            "rtree_stands_geom_parent",
            "rtree_stands_geom_rowid",
        ];
        let in_scope = filter_in_scope_tables(tables, &rtrees);
        assert_eq!(
            in_scope,
            vec![
                "gpkg_contents",
                "gpkg_extensions",
                "gpkg_geometry_columns",
                "gpkg_spatial_ref_sys",
                "stands",
            ]
        );
    }

    #[test]
    fn real_bits_exact() {
        let (t0, b0) = render_cell(&SqlValue::RealBits(0.1_f64.to_bits()));
        assert_eq!(t0, Fsql02Tag::Real);
        assert_eq!(b0, b"F3FB999999999999A");

        let (t1, b1) = render_cell(&SqlValue::RealBits(5e-324_f64.to_bits()));
        assert_eq!(t1, Fsql02Tag::Real);
        assert_eq!(b1, b"F0000000000000001");

        let (t2, b2) = render_cell(&SqlValue::RealBits((-0.0_f64).to_bits()));
        assert_eq!(t2, Fsql02Tag::Real);
        assert_eq!(b2, b"F8000000000000000");
    }

    #[test]
    fn quote_forms() {
        assert_eq!(
            render_cell(&SqlValue::Text("it's".into())),
            (Fsql02Tag::Text, b"'it''s'".to_vec())
        );
        assert_eq!(
            render_cell(&SqlValue::Blob(vec![0x0a, 0x1b])),
            (Fsql02Tag::Blob, b"X'0A1B'".to_vec())
        );
        assert_eq!(render_cell(&SqlValue::Null), (Fsql02Tag::Null, b"NULL".to_vec()));
        assert_eq!(
            render_cell(&SqlValue::Integer(-7)),
            (Fsql02Tag::Integer, b"-7".to_vec())
        );
    }

    #[test]
    fn tags_disjoint() {
        let text_cell = frame_sql_value(&SqlValue::Text("F3FB999999999999A".into()));
        let real_cell = frame_sql_value(&SqlValue::RealBits(0.1_f64.to_bits()));
        assert_eq!(text_cell[0], Fsql02Tag::Text as u8);
        assert_eq!(real_cell[0], Fsql02Tag::Real as u8);
        assert_ne!(text_cell, real_cell);
    }

    #[test]
    fn duplicates_counted() {
        let row = frame_row(&[
            SqlValue::Integer(1),
            SqlValue::RealBits(0.1_f64.to_bits()),
        ]);
        let (h1, c1) = table_hash(vec![row.clone()]);
        let (h2, c2) = table_hash(vec![row.clone(), row]);
        assert_eq!(c1, 1);
        assert_eq!(c2, 2);
        assert_ne!(h1, h2);
    }

    #[test]
    fn fsqlite_truncation_is_mismatch() {
        let oracle_tables = measured_fixture();
        let mut short_t = fsql_scope_mini_table_t();
        short_t.rows.pop();
        let (short_hash, short_count) = hash_table_data(&short_t).unwrap();
        let mut cand_tables = BTreeMap::new();
        cand_tables.insert(
            "t".to_owned(),
            TableMeasurement {
                columns: short_t.columns,
                hash: short_hash,
                count: short_count,
            },
        );
        let req = GateParityRequest {
            scope: M0_DEFAULT_SCOPE.into(),
            host: host_id(),
            pin_check: Ok(Digest32([0x11; 32])),
            fixture_digest: None,
            budget: BudgetLimits::default(),
            files: vec![FileParityInput {
                label: "tx".into(),
                input_sha256: Sha256([0xaa; 32]),
                oracle: OracleReadOutcome::Ok {
                    tables: oracle_tables,
                    metrics: ReaderMetrics {
                        run_ms: 1000,
                        peak_rss_kib: 1024,
                    },
                },
                candidate: CandidateReadOutcome::Ok {
                    tables: cand_tables,
                    metrics: ReaderMetrics {
                        run_ms: 1000,
                        peak_rss_kib: 1024,
                    },
                },
            }],
        };
        let rep = evaluate_gate_parity(&req);
        assert_eq!(rep.verdict, Verdict::Fail);
        assert!(rep.kill_sub_fsql_fired);
        assert!(rep.kill_assessment_digest.is_some());
        assert!(rep.refusal.is_none());
        assert!(!rep.run_closed);
        assert_eq!(rep.files[0].outcome, FileParityOutcome::FailParityMismatch);

        // Explicit early-EOF candidate truncation also yields mismatch, not 553.
        let mut req2 = req;
        req2.files[0].candidate = CandidateReadOutcome::Truncated {
            table: "t".into(),
            rows_read: 3,
        };
        let rep2 = evaluate_gate_parity(&req2);
        assert_eq!(rep2.verdict, Verdict::Fail);
        assert!(rep2.kill_sub_fsql_fired);
        assert!(rep2.refusal.is_none());
    }

    #[test]
    fn sqlite3_timeout_is_553_indeterminate() {
        let budget = BudgetLimits::default();
        assert_eq!(budget.sqlite3_timeout_ms(), 60 * 60 * 1_000);
        let req = GateParityRequest {
            scope: M0_DEFAULT_SCOPE.into(),
            host: host_id(),
            pin_check: Ok(Digest32([0x11; 32])),
            fixture_digest: None,
            budget,
            files: vec![FileParityInput {
                label: "tx".into(),
                input_sha256: Sha256([0xaa; 32]),
                oracle: OracleReadOutcome::TimedOut {
                    elapsed_ms: budget.sqlite3_timeout_ms(),
                },
                candidate: CandidateReadOutcome::Ok {
                    tables: measured_fixture(),
                    metrics: ReaderMetrics {
                        run_ms: 120_000,
                        peak_rss_kib: 512_000,
                    },
                },
            }],
        };
        let rep = evaluate_gate_parity(&req);
        assert_eq!(rep.verdict, Verdict::Indeterminate);
        assert!(!rep.kill_sub_fsql_fired);
        assert!(rep.kill_assessment_digest.is_none());
        assert!(!rep.run_closed);
        let r = rep.refusal.expect("553 refusal");
        assert_eq!(r.code(), REF_553);
        assert_eq!(r.exit().0, 5);
        assert!(r.retryable());
    }

    #[test]
    fn over_budget_within_2x_fails_without_kill() {
        let tables = measured_fixture();
        let req = GateParityRequest {
            scope: M0_DEFAULT_SCOPE.into(),
            host: host_id(),
            pin_check: Ok(Digest32([0x11; 32])),
            fixture_digest: None,
            budget: BudgetLimits::default(),
            files: vec![FileParityInput {
                label: "tx".into(),
                input_sha256: Sha256([0xaa; 32]),
                oracle: OracleReadOutcome::Ok {
                    tables: tables.clone(),
                    metrics: ReaderMetrics {
                        run_ms: 10 * 60 * 1_000,
                        peak_rss_kib: 1024 * 1024,
                    },
                },
                candidate: CandidateReadOutcome::Ok {
                    tables,
                    metrics: ReaderMetrics {
                        run_ms: 45 * 60 * 1_000,
                        peak_rss_kib: 1024 * 1024,
                    },
                },
            }],
        };
        let rep = evaluate_gate_parity(&req);
        assert_eq!(rep.verdict, Verdict::Fail);
        assert!(!rep.kill_sub_fsql_fired);
        assert!(rep.kill_assessment_digest.is_none());
        assert!(!rep.run_closed);
        assert_eq!(
            rep.files[0].outcome,
            FileParityOutcome::FailOverBudgetWithin2x
        );
    }

    #[test]
    fn budget_rss_and_wall_per_file() {
        let tables = measured_fixture();
        let req = GateParityRequest {
            scope: M0_DEFAULT_SCOPE.into(),
            host: host_id(),
            pin_check: Ok(Digest32([0x11; 32])),
            fixture_digest: None,
            budget: BudgetLimits::default(),
            files: vec![
                FileParityInput {
                    label: "tx".into(),
                    input_sha256: Sha256([0x01; 32]),
                    oracle: OracleReadOutcome::Ok {
                        tables: tables.clone(),
                        metrics: ReaderMetrics {
                            run_ms: 5000,
                            peak_rss_kib: 500_000,
                        },
                    },
                    candidate: CandidateReadOutcome::Ok {
                        tables: tables.clone(),
                        metrics: ReaderMetrics {
                            run_ms: 6000,
                            peak_rss_kib: 17 * 1024 * 1024,
                        },
                    },
                },
                FileParityInput {
                    label: "la".into(),
                    input_sha256: Sha256([0x02; 32]),
                    oracle: OracleReadOutcome::Ok {
                        tables: tables.clone(),
                        metrics: ReaderMetrics {
                            run_ms: 4000,
                            peak_rss_kib: 400_000,
                        },
                    },
                    candidate: CandidateReadOutcome::Ok {
                        tables: tables.clone(),
                        metrics: ReaderMetrics {
                            run_ms: 4100,
                            peak_rss_kib: 410_000,
                        },
                    },
                },
                FileParityInput {
                    label: "gpkg".into(),
                    input_sha256: Sha256([0x03; 32]),
                    oracle: OracleReadOutcome::Ok {
                        tables: tables.clone(),
                        metrics: ReaderMetrics {
                            run_ms: 2000,
                            peak_rss_kib: 200_000,
                        },
                    },
                    candidate: CandidateReadOutcome::Ok {
                        tables,
                        metrics: ReaderMetrics {
                            run_ms: 2100,
                            peak_rss_kib: 210_000,
                        },
                    },
                },
            ],
        };
        let mut rep = evaluate_gate_parity(&req);
        assert_eq!(rep.files.len(), 3);
        for f in &rep.files {
            assert_eq!(f.host, host_id());
            assert!(f.oracle_metrics.is_some());
            assert!(f.candidate_metrics.is_some());
        }
        assert_eq!(rep.verdict, Verdict::Fail);
        assert!(rep.kill_sub_fsql_fired);
        assert_eq!(rep.files[0].outcome, FileParityOutcome::FailCandidateOver2x);
        assert_eq!(rep.files[1].outcome, FileParityOutcome::Pass);
        assert_eq!(rep.files[2].outcome, FileParityOutcome::Pass);
        assert!(!rep.run_closed);
        // Only closes when BD-905 pass is bound (§36.1).
        rep.bind_bd905_fallback(Digest32([0x99; 32]));
        assert!(rep.run_closed);
    }

    #[test]
    fn sqlite3_over_2x_is_553_not_kill() {
        let tables = measured_fixture();
        let rss_req = GateParityRequest {
            scope: M0_DEFAULT_SCOPE.into(),
            host: host_id(),
            pin_check: Ok(Digest32([0x11; 32])),
            fixture_digest: None,
            budget: BudgetLimits::default(),
            files: vec![FileParityInput {
                label: "tx".into(),
                input_sha256: Sha256([0x01; 32]),
                oracle: OracleReadOutcome::Ok {
                    tables: tables.clone(),
                    metrics: ReaderMetrics {
                        run_ms: 5000,
                        peak_rss_kib: 17 * 1024 * 1024,
                    },
                },
                candidate: CandidateReadOutcome::Ok {
                    tables: tables.clone(),
                    metrics: ReaderMetrics {
                        run_ms: 5000,
                        peak_rss_kib: 500_000,
                    },
                },
            }],
        };
        let rss_rep = evaluate_gate_parity(&rss_req);
        assert_eq!(rss_rep.verdict, Verdict::Indeterminate);
        assert!(!rss_rep.kill_sub_fsql_fired);
        assert_eq!(rss_rep.refusal.as_ref().unwrap().code(), REF_553);
        assert_eq!(rss_rep.refusal.as_ref().unwrap().exit().0, 5);

        let timeout_req = GateParityRequest {
            files: vec![FileParityInput {
                label: "la".into(),
                input_sha256: Sha256([0x02; 32]),
                oracle: OracleReadOutcome::TimedOut {
                    elapsed_ms: DEFAULT_WALL_BUDGET_MS * 2,
                },
                candidate: CandidateReadOutcome::Ok {
                    tables,
                    metrics: ReaderMetrics {
                        run_ms: 5000,
                        peak_rss_kib: 500_000,
                    },
                },
            }],
            ..rss_req
        };
        let timeout_rep = evaluate_gate_parity(&timeout_req);
        assert_eq!(timeout_rep.verdict, Verdict::Indeterminate);
        assert!(!timeout_rep.kill_sub_fsql_fired);
        assert_eq!(timeout_rep.refusal.as_ref().unwrap().code(), REF_553);
    }

    #[test]
    fn gpkg_through_sources_reader() {
        let mut tables = BTreeMap::new();
        tables.insert(
            "gpkg_contents".to_owned(),
            TableData {
                columns: vec!["table_name".into(), "data_type".into()],
                rows: vec![vec![
                    SqlValue::Text("mupolygon".into()),
                    SqlValue::Text("features".into()),
                ]],
            },
        );
        tables.insert(
            "mupolygon".to_owned(),
            TableData {
                columns: vec!["fid".into(), "geom".into(), "area_ha".into()],
                rows: vec![vec![
                    SqlValue::Integer(1),
                    SqlValue::Blob(vec![0x47, 0x50, 0x00, 0x01]),
                    SqlValue::RealBits(12.5_f64.to_bits()),
                ]],
            },
        );
        let schema = vec![
            SchemaEntry {
                name: "gpkg_contents".into(),
                is_rtree_vtable: false,
            },
            SchemaEntry {
                name: "mupolygon".into(),
                is_rtree_vtable: false,
            },
            SchemaEntry {
                name: "rtree_mupolygon_geom".into(),
                is_rtree_vtable: true,
            },
            SchemaEntry {
                name: "rtree_mupolygon_geom_node".into(),
                is_rtree_vtable: false,
            },
            SchemaEntry {
                name: "sqlite_stat1".into(),
                is_rtree_vtable: false,
            },
        ];
        let reader = MapReader { tables };
        let out = read_database_via_sources(&schema, &reader).expect("gpkg read via sources");
        assert_eq!(
            out.keys().map(String::as_str).collect::<Vec<_>>(),
            vec!["gpkg_contents", "mupolygon"]
        );
        assert_eq!(out["mupolygon"].count, 1);

        // Verify parity.rs contains no direct engine path import outside sources (B3D-WP-03-25).
        let this_src = include_str!("parity.rs");
        let needle = concat!("fsq", "lite::");
        assert!(!this_src.contains(needle));
    }

    #[test]
    fn row_id_ff_ora_sqlite3() {
        let sum = sha256(b"fake-sqlite3-elf");
        let row = Sqlite3PinRow::new("3.49.1 2025-02-18", Some(sum));
        let rendered = render_sqlite3_pin_toml(&row);
        assert!(rendered.contains("id = \"FF-ORA-SQLITE3\""));
        let parsed = parse_sqlite3_pin_row(rendered.as_bytes())
            .expect("parse rendered row")
            .expect("row present");
        assert_eq!(parsed, row);
        assert_eq!(parsed.id, FF_ORA_SQLITE3_ID);
    }

    #[test]
    fn register_run_slot() {
        let seeded = b"[[gate]]\nid = \"GATE-INT-FSQL-02\"\nclaim = \"Parity\"\nowner = \"30.11\"\nthreshold = \"Parity: fsqlite reads FIADB equal to sqlite3, in budget\"\narms = [\"KILL-SUB-FSQL\"]\noperating_curve = []\n";
        let parsed = parse_gates_toml("registries/gates.toml", seeded).expect("seeded row decodes");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].claim, ClaimType::Parity);
        assert_eq!(parsed[0].arms.len(), 1);
        assert_eq!(parsed[0].arms[0].as_str(), "KILL-SUB-FSQL");
        assert!(parsed[0].runs.is_empty());

        let with_slot = format!(
            "[[gate]]\nid = \"GATE-INT-FSQL-02\"\nclaim = \"Parity\"\nowner = \"30.11\"\nthreshold = \"Parity: fsqlite reads FIADB equal to sqlite3, in budget\"\narms = [\"KILL-SUB-FSQL\"]\noperating_curve = []\n[[gate.runs]]\nmilestone = \"M0\"\nscope = \"{M0_DEFAULT_SCOPE}\"\n"
        );
        let empty_exported = BTreeSet::new();
        let (updated, outcome) =
            register_fsql02_run_slot(seeded, with_slot.as_bytes(), &empty_exported)
                .expect("append M0 slot");
        assert!(matches!(outcome, RegisterOutcome::RunsAppended(ref v) if v.len() == 1));
        assert_eq!(updated[0].runs.len(), 1);

        // Duplicate row refuses 240/8.
        let dup_err =
            register_fsql02_run_slot(with_slot.as_bytes(), with_slot.as_bytes(), &empty_exported)
                .unwrap_err();
        assert_eq!(dup_err.code(), REF_240);
        assert_eq!(dup_err.exit().0, 8);

        // Row carrying forbidden argv key directly on [[gate]] refuses 240/8.
        let with_argv = format!(
            "[[gate]]\nid = \"GATE-INT-FSQL-02\"\nclaim = \"Parity\"\nowner = \"30.11\"\nthreshold = \"Parity: fsqlite reads FIADB equal to sqlite3, in budget\"\narms = [\"KILL-SUB-FSQL\"]\noperating_curve = []\nargv = [\"bash\", \"e2e/data_fsql02.sh\"]\n[[gate.runs]]\nmilestone = \"M0\"\nscope = \"{M0_DEFAULT_SCOPE}\"\n"
        );
        let argv_err = register_fsql02_run_slot(seeded, with_argv.as_bytes(), &empty_exported)
            .unwrap_err();
        assert_eq!(argv_err.code(), REF_240);
        assert_eq!(argv_err.exit().0, 8);

        // After first export, changing threshold refuses 240/8.
        let exported = BTreeSet::from([(Milestone::M0, M0_DEFAULT_SCOPE.to_owned())]);
        let changed_threshold = with_slot.replace("in budget", "relaxed");
        let thr_err =
            register_fsql02_run_slot(with_slot.as_bytes(), changed_threshold.as_bytes(), &exported)
                .unwrap_err();
        assert_eq!(thr_err.code(), REF_240);
        assert_eq!(thr_err.exit().0, 8);
    }

    #[test]
    fn fixture_manifest_json() {
        let input_files = [("build.sql", sha256(b"CREATE TABLE t(a,b,c,d);"))];
        let output_files = [("fsql_scope_mini.sqlite", sha256(b"SQLite format 3\0mini"))];
        let inputs_dig = oracle_inputs_digest(&input_files).unwrap();
        let outputs_dig = oracle_outputs_digest(&output_files).unwrap();

        let cap = OracleCaptureRecord {
            oracle: OracleId::Tool {
                row: FF_ORA_SQLITE3_ID.to_owned(),
            },
            tool_sha256: Some(sha256(b"sqlite3-bin")),
            version: "3.49.1".to_owned(),
            platform: "x86_64-unknown-linux-gnu".to_owned(),
            inputs: inputs_dig,
            outputs: outputs_dig,
            command: "sqlite3 fsql_scope_mini.sqlite < build.sql".to_owned(),
            captured_by: Principal::Human {
                person: PersonId::new("data-lead").unwrap(),
                role: RoleId::new("fforest-mirror").unwrap(),
            },
            reviewed_by: None,
            captured_at: ForestTime::from_micros(1_772_323_200_000_000),
            licence: LicenceSet::default(),
            bead: BeadId::new("BD-113").unwrap(),
        };
        let cap_bytes = cap.to_p8().unwrap();
        let cap_id = cap.id().unwrap();

        let entry = FixtureManifestEntry {
            id: cap_id,
            capture: "capture.json".to_owned(),
            inputs: inputs_dig,
            outputs: outputs_dig,
            seeds: None,
            harness: Some("fsql_scope_mini".to_owned()),
            supersedes: None,
        };
        let manifest_bytes = build_fixture_manifest_p8(std::slice::from_ref(&entry)).unwrap();
        let verified = verify_fixture_manifest_p8(
            &manifest_bytes,
            "capture.json",
            &cap_bytes,
            &input_files,
            &output_files,
        )
        .expect("manifest verifies under FMT-ORACLE-1 contexts");
        assert_eq!(verified, entry);

        // Tampered output digest fails 218.
        let bad_outputs = [("fsql_scope_mini.sqlite", sha256(b"tampered"))];
        let err = verify_fixture_manifest_p8(
            &manifest_bytes,
            "capture.json",
            &cap_bytes,
            &input_files,
            &bad_outputs,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_218);
    }

    #[test]
    fn wrong_binary_is_526() {
        let dir = temp_dir("wrong-bin");
        let bin_path = dir.join("sqlite3");
        fs::write(&bin_path, b"different-binary-bytes").unwrap();
        let row = Sqlite3PinRow::new("3.49.1", Some(sha256(b"expected-binary-bytes")));
        let probe = StubProbe {
            ver: Some("3.49.1".into()),
            ieee: Ok(FSQL02_IEEE754_PROBE_EXPECTED.into()),
        };
        let err = verify_sqlite3_pin(&row, &bin_path, &probe).unwrap_err();
        assert_eq!(err.code(), REF_526);
        assert_eq!(err.exit().0, 6);

        let rep = evaluate_gate_parity(&GateParityRequest {
            scope: M0_DEFAULT_SCOPE.into(),
            host: host_id(),
            pin_check: Err(err),
            fixture_digest: None,
            budget: BudgetLimits::default(),
            files: Vec::new(),
        });
        assert_eq!(rep.verdict, Verdict::Pending);
        assert!(!rep.kill_sub_fsql_fired);
        assert_eq!(rep.refusal.unwrap().code(), REF_526);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_ieee754_builtin_is_526() {
        let dir = temp_dir("missing-ieee");
        let bin_path = dir.join("sqlite3");
        let bytes = b"valid-sqlite3-bytes";
        fs::write(&bin_path, bytes).unwrap();
        let row = Sqlite3PinRow::new("3.49.1", Some(sha256(bytes)));
        let probe = StubProbe {
            ver: Some("3.49.1".into()),
            ieee: Err("Error: no such function: ieee754_to_blob".into()),
        };
        let err = verify_sqlite3_pin(&row, &bin_path, &probe).unwrap_err();
        assert_eq!(err.code(), REF_526);
        assert_eq!(err.exit().0, 6);

        // Wrong output string also yields 526.
        let bad_out = StubProbe {
            ver: Some("3.49.1".into()),
            ieee: Ok("0000000000000000".into()),
        };
        assert_eq!(
            verify_sqlite3_pin(&row, &bin_path, &bad_out)
                .unwrap_err()
                .code(),
            REF_526
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn twice_over_budget_fires_kill() {
        let tables = measured_fixture();
        let req = GateParityRequest {
            scope: M0_DEFAULT_SCOPE.into(),
            host: host_id(),
            pin_check: Ok(Digest32([0x11; 32])),
            fixture_digest: None,
            budget: BudgetLimits::default(),
            files: vec![FileParityInput {
                label: "tx".into(),
                input_sha256: Sha256([0xaa; 32]),
                oracle: OracleReadOutcome::Ok {
                    tables: tables.clone(),
                    metrics: ReaderMetrics {
                        run_ms: 10 * 60 * 1_000,
                        peak_rss_kib: 1024 * 1024,
                    },
                },
                candidate: CandidateReadOutcome::Ok {
                    tables,
                    metrics: ReaderMetrics {
                        run_ms: 61 * 60 * 1_000,
                        peak_rss_kib: 1024 * 1024,
                    },
                },
            }],
        };
        let rep = evaluate_gate_parity(&req);
        assert_eq!(rep.verdict, Verdict::Fail);
        assert!(rep.kill_sub_fsql_fired);
        assert!(rep.kill_assessment_digest.is_some());
        assert!(!rep.run_closed);
        assert_eq!(rep.files[0].outcome, FileParityOutcome::FailCandidateOver2x);
    }

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn random_table(seed: u64, n_rows: usize) -> TableData {
        let mut s = seed;
        let mut rows = Vec::with_capacity(n_rows);
        for _ in 0..n_rows {
            let a = if splitmix64(&mut s).is_multiple_of(5) {
                SqlValue::Null
            } else {
                SqlValue::Integer(splitmix64(&mut s) as i64)
            };
            let b = SqlValue::RealBits(splitmix64(&mut s));
            let text_len = (splitmix64(&mut s) % 12) as usize;
            let mut txt = String::with_capacity(text_len);
            for _ in 0..text_len {
                let c = match splitmix64(&mut s) % 5 {
                    0 => '\'',
                    1 => 'a',
                    2 => 'F',
                    3 => ' ',
                    _ => '9',
                };
                txt.push(c);
            }
            let blob_len = (splitmix64(&mut s) % 8) as usize;
            let blob: Vec<u8> = (0..blob_len)
                .map(|_| (splitmix64(&mut s) & 0xff) as u8)
                .collect();
            rows.push(vec![a, b, SqlValue::Text(txt), SqlValue::Blob(blob)]);
        }
        TableData {
            columns: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            rows,
        }
    }

    #[test]
    fn prop_order_independence() {
        let mut s = 0xfeed_face_cafe_0001u64;
        for trial in 0..32u64 {
            let base = random_table(trial + 1, 20);
            let (h_base, c_base) = hash_table_data(&base).unwrap();
            let mut shuffled = base.clone();
            for i in (1..shuffled.rows.len()).rev() {
                let j = (splitmix64(&mut s) as usize) % (i + 1);
                shuffled.rows.swap(i, j);
            }
            let (h_shuf, c_shuf) = hash_table_data(&shuffled).unwrap();
            assert_eq!(c_base, c_shuf);
            assert_eq!(h_base, h_shuf);
        }
    }

    #[test]
    fn prop_sensitivity() {
        for bit in 0..64u32 {
            let base = fsql_scope_mini_table_t();
            let (h_base, c_base) = hash_table_data(&base).unwrap();
            let mut mutated = base.clone();
            let SqlValue::RealBits(bits) = mutated.rows[0][1] else {
                unreachable!();
            };
            mutated.rows[0][1] = SqlValue::RealBits(bits ^ (1u64 << bit));
            let (h_mut, c_mut) = hash_table_data(&mutated).unwrap();
            assert_eq!(c_base, c_mut);
            assert_ne!(h_base, h_mut, "bit {bit} flip must alter table hash");
        }
        // Deleting one of two duplicate rows changes both count and hash.
        let base = fsql_scope_mini_table_t();
        let (h_base, c_base) = hash_table_data(&base).unwrap();
        let mut dedup = base;
        dedup.rows.remove(1);
        let (h_dedup, c_dedup) = hash_table_data(&dedup).unwrap();
        assert_eq!(c_base, 4);
        assert_eq!(c_dedup, 3);
        assert_ne!(h_base, h_dedup);
    }

    #[test]
    fn prop_round_trip_all_storage_classes() {
        for trial in 0..24u64 {
            let tbl = random_table(0x1000 + trial, 15);
            let mut map = BTreeMap::new();
            map.insert("rnd".to_owned(), tbl.clone());
            let schema = vec![SchemaEntry {
                name: "rnd".into(),
                is_rtree_vtable: false,
            }];
            let reader = MapReader { tables: map };
            let cand_m = read_database_via_sources(&schema, &reader).unwrap();

            // Simulate independent sqlite3-side rendering from SqlValue storage classes.
            let oracle_rows: Vec<Vec<u8>> = tbl
                .rows
                .iter()
                .map(|r| {
                    let mut buf = Vec::new();
                    for cell in r {
                        let (kind, rendered) = match cell {
                            SqlValue::Null => ("null", b"NULL".to_vec()),
                            SqlValue::Integer(n) => ("integer", format!("{n}").into_bytes()),
                            SqlValue::RealBits(bits) => ("real", format!("F{bits:016X}").into_bytes()),
                            SqlValue::Text(t) => {
                                ("text", format!("'{}'", t.replace('\'', "''")).into_bytes())
                            }
                            SqlValue::Blob(b) => {
                                let hex: String = b.iter().map(|x| format!("{x:02X}")).collect();
                                ("blob", format!("X'{hex}'").into_bytes())
                            }
                        };
                        let tag = Fsql02Tag::from_sqlite_typeof(kind).unwrap();
                        buf.extend_from_slice(&crate::sources::fsql02::frame_cell(tag, &rendered));
                    }
                    buf
                })
                .collect();
            let (o_hash, o_count) = table_hash(oracle_rows);
            let mut oracle_m = BTreeMap::new();
            oracle_m.insert(
                "rnd".to_owned(),
                TableMeasurement {
                    columns: tbl.columns,
                    hash: o_hash,
                    count: o_count,
                },
            );

            let rep = evaluate_gate_parity(&GateParityRequest {
                scope: M0_DEFAULT_SCOPE.into(),
                host: host_id(),
                pin_check: Ok(Digest32([0x22; 32])),
                fixture_digest: None,
                budget: BudgetLimits::default(),
                files: vec![FileParityInput {
                    label: format!("trial-{trial}"),
                    input_sha256: Sha256([trial as u8; 32]),
                    oracle: OracleReadOutcome::Ok {
                        tables: oracle_m,
                        metrics: ReaderMetrics {
                            run_ms: 100,
                            peak_rss_kib: 1024,
                        },
                    },
                    candidate: CandidateReadOutcome::Ok {
                        tables: cand_m,
                        metrics: ReaderMetrics {
                            run_ms: 100,
                            peak_rss_kib: 1024,
                        },
                    },
                }],
            });
            assert_eq!(rep.verdict, Verdict::Pass);
            assert!(rep.run_closed);
            assert!(!rep.kill_sub_fsql_fired);
            assert!(!rep.to_p8().is_empty());
        }
    }
}
