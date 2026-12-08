//! §30.11 `KILL-SUB-FSQL` fallback exporter and quarantine runner (`BD-905`, M0;
//! `B3D-WP-03-15`, `-55`, `-59`, `B3D-WP-03F-12`, `B3D-WP-03F-13`).
//!
//! Three-stage fallback pipeline executed at M0 whether or not `KILL-SUB-FSQL` fires:
//! 1. **Pin & Export:** verifies `BD-113`'s `FF-ORA-SQLITE3` row (`526/6` before any export),
//!    enumerates §30.11 in-scope tables (`filter_in_scope_tables`), exports each table via the
//!    pinned `sqlite3` CLI (`Sqlite3CsvExporter` trait) to RFC 4180 CRLF CSV using exact §30.11
//!    cell SQL (`quote(c)`, REAL as `'F' || hex(ieee754_to_blob(c))`), checking non-zero exit,
//!    2x timeout, >2x peak RSS, and record-count truncation against `SELECT count(*) FROM "t"`
//!    (`FFOREST-REF-553`, exit 5, `retryable=true`, carrying `stderr_digest`).
//! 2. **Quarantine:** reads each CSV via [`crate::quarantine::run`] using `BD-100`'s FIADB and
//!    `BD-101`'s GeoPackage `FMT-DIALECT-1` rows (`cells = "sqlite-literal"`, missing -> `260/3`),
//!    emitting `EmittedCell::Real(bits)`, `EmittedCell::Bytes(raw)`, and `NULL` via `absence`
//!    (`Qty(None)` / `NotObservable`), refusing REAL outside `qty` or BLOB outside `bytes` with
//!    `261/8`, verifying `rows_dropped == 0` conservation (`261/8`), and setting
//!    `QuarantineReport.transferred = true` while keeping `DataSourceRecord.licence` at T1.
//! 3. **Gate Parity:** re-frames parsed literals strictly through `BD-113`'s
//!    `fforest_ingest::sources::fsql02::{frame_cell, table_hash}` and verifies exact hash and
//!    count equality against the gate record's `sqlite3`-side measurement.
//!
//! Confinement invariants: zero `unsafe`, zero OS subprocess spawning here (`check-caps`),
//! zero wall-clock reads, zero dialect rows written by this module.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fforest_core::assurance::Verdict;
use fforest_core::data_contract::{EmittedRow, QuarantineReport};
use fforest_core::ids::{Digest32, HostId, Sha256};
use fforest_core::refusal::{REF_218, REF_260, REF_553, Refusal};
use fforest_core::sha256::sha256;

use crate::dialects::DialectRegistry;
use crate::dialects::sqlite_literal::{
    parse_rfc4180_csv, reframe_sqlite_literal_csv_fsql02,
};
use crate::mirror::IngestCasStore;
use crate::parity::{
    BudgetLimits, ReaderMetrics, SchemaEntry, Sqlite3PinRow, Sqlite3Probe, TableMeasurement,
    verify_sqlite3_pin,
};
use crate::quarantine::{
    CellReaderRegistry, ImportQuarantineRegion, QuarantineContext, run as run_quarantine,
    verify_conservation,
};
use crate::sources::fsql02::{
    filter_in_scope_tables, quote_ident, sqlite3_cell_select_expr,
};

fn ref_218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn ref_260(loc: &str) -> Refusal {
    Refusal::at(REF_260, loc).expect("owned refusal 260")
}

fn ref_553(loc: &str) -> Refusal {
    Refusal::at(REF_553, loc).expect("owned refusal 553")
}

/// Build the §30.11 `SELECT` export SQL statement for table `table` and `declared_columns`.
pub fn export_table_select_sql(table: &str, declared_columns: &[String]) -> String {
    let cols: Vec<String> = declared_columns
        .iter()
        .map(|c| sqlite3_cell_select_expr(c))
        .collect();
    format!("SELECT {} FROM {}", cols.join(", "), quote_ident(table))
}

/// Build the `SELECT count(*) FROM "<table>"` truncation-check query.
pub fn export_table_count_sql(table: &str) -> String {
    format!("SELECT count(*) FROM {}", quote_ident(table))
}

/// Raw result of exporting one SQLite table through the pinned `sqlite3` CLI runner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableExportOutcome {
    Ok {
        argv: Vec<String>,
        declared_columns: Vec<String>,
        csv_bytes: Vec<u8>,
        /// Row count independently reported by `SELECT count(*) FROM "<table>"`.
        expected_row_count: u64,
        stderr_digest: Digest32,
    },
    NonZeroExit {
        argv: Vec<String>,
        status: i32,
        stderr_digest: Digest32,
    },
    TimedOut {
        argv: Vec<String>,
        elapsed_ms: u64,
        stderr_digest: Digest32,
    },
    Truncated {
        argv: Vec<String>,
        detail: String,
        stderr_digest: Digest32,
    },
}

/// Injectable pinned `sqlite3` CSV export boundary outside every Cargo graph.
pub trait Sqlite3CsvExporter {
    fn list_schema(&self, db_path: &Path) -> Result<Vec<SchemaEntry>, (Refusal, Digest32)>;
    fn export_table(&self, db_path: &Path, table: &str, timeout_ms: u64) -> TableExportOutcome;
    fn file_metrics(&self, db_path: &Path) -> ReaderMetrics;
}

/// Per-table dialect binding lookup (references existing `BD-100` FIADB and `BD-101` GPKG rows;
/// `BD-905` writes zero dialect rows).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableDialectBinding {
    pub dialect_id: String,
    pub source_id: String,
    pub vendor: String,
    pub version: String,
}

/// Request bundling all inputs for [`run_fallback_for_file`].
pub struct FallbackFileRequest<'a> {
    pub label: String,
    pub db_path: PathBuf,
    pub input_sha256: Sha256,
    pub host: HostId,
    pub pin_row: &'a Sqlite3PinRow,
    pub sqlite3_binary: &'a Path,
    pub probe: &'a dyn Sqlite3Probe,
    pub exporter: &'a dyn Sqlite3CsvExporter,
    pub gate_oracle_tables: &'a BTreeMap<String, TableMeasurement>,
    pub dialects: &'a DialectRegistry,
    pub bindings: &'a BTreeMap<String, TableDialectBinding>,
    pub scratch_dir: PathBuf,
    pub cas: &'a IngestCasStore,
    pub budget: BudgetLimits,
}

/// Verified per-table fallback artifact (`QuarantineReport` + `EmittedRow`s + parity proof).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableFallbackResult {
    pub table: String,
    pub csv_path: PathBuf,
    pub csv_sha256: Sha256,
    pub argv: Vec<String>,
    pub stderr_digest: Digest32,
    pub report: QuarantineReport,
    pub rows: Vec<EmittedRow>,
    pub fsql02_hash: Digest32,
    pub fsql02_count: u64,
    pub gate_hash_matched: bool,
}

/// Complete per-file `BD-905` fallback report.
///
/// Note (`B3D-WP-03F-12`): `BD-905` NEVER records `KILL-SUB-FSQL` (only candidate/fsqlite evidence
/// does). `sqlite3` > 2x wall/RSS or timeout/truncation/exit is `553` (`Indeterminate`);
/// `sqlite3` > 1x and <= 2x is `over_budget = true`, `Verdict::Fail` (kill stays open).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FallbackFileReport {
    pub label: String,
    pub input_sha256: Sha256,
    pub host: HostId,
    pub metrics: Option<ReaderMetrics>,
    pub over_budget: bool,
    pub verdict: Verdict,
    pub kill_sub_fsql_recorded: bool,
    pub tables: Vec<TableFallbackResult>,
    pub stderr_digest: Option<Digest32>,
    pub refusal: Option<Refusal>,
}

/// Execute the full `BD-905` 3-stage fallback pipeline on one SQLite / GeoPackage file.
pub fn run_fallback_for_file(req: &FallbackFileRequest<'_>) -> FallbackFileReport {
    // Stage 1a: verify FF-ORA-SQLITE3 pin BEFORE running any export (526/6).
    if let Err(r526) = verify_sqlite3_pin(req.pin_row, req.sqlite3_binary, req.probe) {
        return FallbackFileReport {
            label: req.label.clone(),
            input_sha256: req.input_sha256,
            host: req.host.clone(),
            metrics: None,
            over_budget: false,
            verdict: Verdict::Pending,
            kill_sub_fsql_recorded: false,
            tables: Vec::new(),
            stderr_digest: None,
            refusal: Some(r526),
        };
    }

    // Stage 1b: enumerate in-scope tables matching BD-113 scope exactly.
    let schema = match req.exporter.list_schema(&req.db_path) {
        Ok(s) => s,
        Err((r, stderr_dig)) => {
            return FallbackFileReport {
                label: req.label.clone(),
                input_sha256: req.input_sha256,
                host: req.host.clone(),
                metrics: None,
                over_budget: false,
                verdict: Verdict::Indeterminate,
                kill_sub_fsql_recorded: false,
                tables: Vec::new(),
                stderr_digest: Some(stderr_dig),
                refusal: Some(r),
            };
        }
    };
    let rtree_vtables: BTreeSet<String> = schema
        .iter()
        .filter(|e| e.is_rtree_vtable)
        .map(|e| e.name.clone())
        .collect();
    let in_scope = filter_in_scope_tables(schema.iter().map(|e| e.name.as_str()), &rtree_vtables);

    let gate_names: Vec<String> = req.gate_oracle_tables.keys().cloned().collect();
    if in_scope != gate_names {
        return FallbackFileReport {
            label: req.label.clone(),
            input_sha256: req.input_sha256,
            host: req.host.clone(),
            metrics: None,
            over_budget: false,
            verdict: Verdict::Fail,
            kill_sub_fsql_recorded: false,
            tables: Vec::new(),
            stderr_digest: None,
            refusal: Some(ref_218("fallback.scope.table_list_differs_from_gate")),
        };
    }

    let out_dir = req.scratch_dir.join(req.input_sha256.to_string());
    if fs::create_dir_all(&out_dir).is_err() {
        return FallbackFileReport {
            label: req.label.clone(),
            input_sha256: req.input_sha256,
            host: req.host.clone(),
            metrics: None,
            over_budget: false,
            verdict: Verdict::Indeterminate,
            kill_sub_fsql_recorded: false,
            tables: Vec::new(),
            stderr_digest: None,
            refusal: Some(ref_553("fallback.scratch.mkdir")),
        };
    }

    let timeout_ms = req.budget.sqlite3_timeout_ms();
    let readers = CellReaderRegistry::default();
    let mut results = Vec::with_capacity(in_scope.len());
    let mut any_parity_fail = false;

    for table in &in_scope {
        let gate_m = &req.gate_oracle_tables[table];
        let (argv, declared_columns, csv_bytes, expected_row_count, stderr_digest) =
            match req.exporter.export_table(&req.db_path, table, timeout_ms) {
                TableExportOutcome::Ok {
                    argv,
                    declared_columns,
                    csv_bytes,
                    expected_row_count,
                    stderr_digest,
                } => (
                    argv,
                    declared_columns,
                    csv_bytes,
                    expected_row_count,
                    stderr_digest,
                ),
                TableExportOutcome::NonZeroExit { stderr_digest, .. } => {
                    return oracle_553(req, None, stderr_digest, "fallback.export.nonzero_exit");
                }
                TableExportOutcome::TimedOut {
                    elapsed_ms,
                    stderr_digest,
                    ..
                } => {
                    return oracle_553(
                        req,
                        Some(ReaderMetrics {
                            run_ms: elapsed_ms,
                            peak_rss_kib: 0,
                        }),
                        stderr_digest,
                        "fallback.export.timeout_2x",
                    );
                }
                TableExportOutcome::Truncated { stderr_digest, .. } => {
                    return oracle_553(req, None, stderr_digest, "fallback.export.truncated");
                }
            };

        if declared_columns != gate_m.columns {
            return FallbackFileReport {
                label: req.label.clone(),
                input_sha256: req.input_sha256,
                host: req.host.clone(),
                metrics: None,
                over_budget: false,
                verdict: Verdict::Fail,
                kill_sub_fsql_recorded: false,
                tables: results,
                stderr_digest: Some(stderr_digest),
                refusal: Some(ref_218("fallback.scope.column_list_differs_from_gate")),
            };
        }

        // Check mid-record truncation or record count < SELECT count(*) -> 553/5.
        let (csv_header, csv_rows) = match parse_rfc4180_csv(&csv_bytes) {
            Ok(parsed) => parsed,
            Err(_) => {
                return oracle_553(req, None, stderr_digest, "fallback.export.csv_truncated");
            }
        };
        if csv_header != declared_columns || csv_rows.len() as u64 != expected_row_count {
            return oracle_553(req, None, stderr_digest, "fallback.export.row_count_truncated");
        }

        // Stage 2: resolve BD-100 / BD-101 dialect row (missing -> 260/3).
        let Some(binding) = req.bindings.get(table) else {
            return FallbackFileReport {
                label: req.label.clone(),
                input_sha256: req.input_sha256,
                host: req.host.clone(),
                metrics: None,
                over_budget: false,
                verdict: Verdict::Fail,
                kill_sub_fsql_recorded: false,
                tables: results,
                stderr_digest: Some(stderr_digest),
                refusal: Some(ref_260("fallback.dialect.missing_binding")),
            };
        };
        let Some(drow) = req.dialects.get(&binding.dialect_id) else {
            return FallbackFileReport {
                label: req.label.clone(),
                input_sha256: req.input_sha256,
                host: req.host.clone(),
                metrics: None,
                over_budget: false,
                verdict: Verdict::Fail,
                kill_sub_fsql_recorded: false,
                tables: results,
                stderr_digest: Some(stderr_digest),
                refusal: Some(ref_260("fallback.dialect.missing_row")),
            };
        };

        let csv_path = out_dir.join(format!("{table}.csv"));
        if fs::write(&csv_path, &csv_bytes).is_err() {
            return oracle_553(req, None, stderr_digest, "fallback.scratch.write_csv");
        }
        let csv_sha256 = sha256(&csv_bytes);

        let region = ImportQuarantineRegion::from_dialect(drow);
        let ctx = QuarantineContext {
            dialects: req.dialects,
            vendor: &binding.vendor,
            version: &binding.version,
            notices: Vec::new(),
            dictionary: None,
            cas: req.cas,
            readers: &readers,
            dry_run: false,
            stderr_digest: Some(stderr_digest),
        };
        let (report, rows) = match run_quarantine(&region, &csv_path, &binding.source_id, &ctx) {
            Ok(out) => out,
            Err(r) => {
                return FallbackFileReport {
                    label: req.label.clone(),
                    input_sha256: req.input_sha256,
                    host: req.host.clone(),
                    metrics: None,
                    over_budget: false,
                    verdict: Verdict::Fail,
                    kill_sub_fsql_recorded: false,
                    tables: results,
                    stderr_digest: Some(stderr_digest),
                    refusal: Some(r),
                };
            }
        };
        if let Err(r) = verify_conservation(&report, &rows) {
            return FallbackFileReport {
                label: req.label.clone(),
                input_sha256: req.input_sha256,
                host: req.host.clone(),
                metrics: None,
                over_budget: false,
                verdict: Verdict::Fail,
                kill_sub_fsql_recorded: false,
                tables: results,
                stderr_digest: Some(stderr_digest),
                refusal: Some(r),
            };
        }
        if !report.transferred {
            return FallbackFileReport {
                label: req.label.clone(),
                input_sha256: req.input_sha256,
                host: req.host.clone(),
                metrics: None,
                over_budget: false,
                verdict: Verdict::Fail,
                kill_sub_fsql_recorded: false,
                tables: results,
                stderr_digest: Some(stderr_digest),
                refusal: Some(ref_218("fallback.report.transferred_must_be_true")),
            };
        }

        // Stage 3: re-frame parsed literals using BD-113's FMT-FSQL02-1 code (B3D-WP-03-59 (3)).
        let (_, fsql02_hash, fsql02_count) = match reframe_sqlite_literal_csv_fsql02(&csv_bytes) {
            Ok(r) => r,
            Err(r) => {
                return FallbackFileReport {
                    label: req.label.clone(),
                    input_sha256: req.input_sha256,
                    host: req.host.clone(),
                    metrics: None,
                    over_budget: false,
                    verdict: Verdict::Fail,
                    kill_sub_fsql_recorded: false,
                    tables: results,
                    stderr_digest: Some(stderr_digest),
                    refusal: Some(r),
                };
            }
        };
        let gate_hash_matched = fsql02_hash == gate_m.hash && fsql02_count == gate_m.count;
        if !gate_hash_matched {
            any_parity_fail = true;
        }

        results.push(TableFallbackResult {
            table: table.clone(),
            csv_path,
            csv_sha256,
            argv,
            stderr_digest,
            report,
            rows,
            fsql02_hash,
            fsql02_count,
            gate_hash_matched,
        });
    }

    // Per-file budget evaluation (B3D-WP-03-15, -59, B3D-WP-03F-12):
    // >2x wall or peak RSS -> 553 Indeterminate (no kill);
    // >1x and <=2x -> over_budget=true, Fail (kill stays open, no kill recorded).
    let metrics = req.exporter.file_metrics(&req.db_path);
    if req.budget.is_over_2x(metrics) {
        return oracle_553(
            req,
            Some(metrics),
            Digest32([0u8; 32]),
            "fallback.budget.over_2x_sqlite3",
        );
    }
    let over_budget = req.budget.is_over_1x(metrics);
    let verdict = if any_parity_fail || over_budget {
        Verdict::Fail
    } else {
        Verdict::Pass
    };

    FallbackFileReport {
        label: req.label.clone(),
        input_sha256: req.input_sha256,
        host: req.host.clone(),
        metrics: Some(metrics),
        over_budget,
        verdict,
        kill_sub_fsql_recorded: false,
        tables: results,
        stderr_digest: None,
        refusal: None,
    }
}

fn oracle_553(
    req: &FallbackFileRequest<'_>,
    metrics: Option<ReaderMetrics>,
    stderr_digest: Digest32,
    loc: &str,
) -> FallbackFileReport {
    FallbackFileReport {
        label: req.label.clone(),
        input_sha256: req.input_sha256,
        host: req.host.clone(),
        metrics,
        over_budget: false,
        verdict: Verdict::Indeterminate,
        kill_sub_fsql_recorded: false,
        tables: Vec::new(),
        stderr_digest: Some(stderr_digest),
        refusal: Some(ref_553(loc)),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use fforest_core::data_contract::{EmittedCell, LicenceTier, RowState};
    use fforest_core::refusal::{REF_260, REF_261, REF_526, REF_553};
    use fforest_core::units::UnitRegistry;

    use super::*;
    use crate::dialects::parse_bytes;
    use crate::dialects::sqlite_literal::{
        format_sqlite_literal_csv, frame_sqlite_literal_field, parse_sqlite_literal,
        reframe_sqlite_literal_csv_fsql02, SqliteLiteral,
    };
    use crate::parity::{DEFAULT_WALL_BUDGET_MS, Sqlite3PinRow};
    use crate::sources::fiadb::canonical_fiadb_source_rows;
    use crate::sources::fsql02::{
        FSQL02_IEEE754_PROBE_EXPECTED, hash_table_data,
    };
    use crate::sources::rasters_soils::parse_candidate_gpkg_dialects;
    use crate::sources::{SqlValue, TableData};

    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest-fallback-{tag}-{}-{n}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    struct StubProbe;
    impl Sqlite3Probe for StubProbe {
        fn version(&self, _: &Path) -> Option<String> {
            Some("3.49.1".into())
        }
        fn ieee754_probe(&self, _: &Path) -> Result<String, String> {
            Ok(FSQL02_IEEE754_PROBE_EXPECTED.into())
        }
    }

    struct StubExporter {
        schema: Vec<SchemaEntry>,
        outcomes: BTreeMap<String, TableExportOutcome>,
        metrics: ReaderMetrics,
    }

    impl Sqlite3CsvExporter for StubExporter {
        fn list_schema(&self, _: &Path) -> Result<Vec<SchemaEntry>, (Refusal, Digest32)> {
            Ok(self.schema.clone())
        }
        fn export_table(&self, _: &Path, table: &str, _: u64) -> TableExportOutcome {
            self.outcomes[table].clone()
        }
        fn file_metrics(&self, _: &Path) -> ReaderMetrics {
            self.metrics
        }
    }

    fn fixture_table() -> TableData {
        TableData {
            columns: vec!["id".into(), "val".into(), "note".into(), "raw".into()],
            rows: vec![
                vec![
                    SqlValue::Integer(1),
                    SqlValue::RealBits(0.1_f64.to_bits()),
                    SqlValue::Text("it's".into()),
                    SqlValue::Blob(vec![0x0A, 0x1B]),
                ],
                vec![
                    SqlValue::Integer(2),
                    SqlValue::RealBits(5e-324_f64.to_bits()),
                    SqlValue::Text("a,\"b\"".into()),
                    SqlValue::Blob(vec![0xFF]),
                ],
                vec![
                    SqlValue::Integer(3),
                    SqlValue::Null,
                    SqlValue::Text("missing qty".into()),
                    SqlValue::Blob(vec![]),
                ],
            ],
        }
    }

    fn fixture_dialects() -> DialectRegistry {
        let toml = r#"
[[dialect]]
dialect_id = "fx.fallback.t.v1"
source_id = "fia.fiadb.tx"
vendor = "USFS"
version = "2025"
container = "csv"
cells = "sqlite-literal"
vintage = "2025"
absence = ["NULL"]
suppressed = []
max_bytes = 1048576
max_rows = 1000
[[dialect.column]]
source = "id"
role = "id"
[[dialect.column]]
source = "val"
role = "qty"
kind = "Area"
method = "usfs.fia.test.v1"
unit = 10
bases = []
support = "Stand"
[[dialect.column]]
source = "note"
role = "text"
[[dialect.column]]
source = "raw"
role = "bytes"
"#;
        let units = UnitRegistry::embedded().unwrap();
        parse_bytes("fx.toml", toml.as_bytes(), &units).unwrap()
    }

    struct MiniFixture {
        dir: PathBuf,
        bin_path: PathBuf,
        pin_row: Sqlite3PinRow,
        gate_tables: BTreeMap<String, TableMeasurement>,
        dialects: DialectRegistry,
        bindings: BTreeMap<String, TableDialectBinding>,
        cas: IngestCasStore,
        exporter: StubExporter,
    }

    impl Drop for MiniFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn build_mini(tag: &str) -> MiniFixture {
        let dir = temp_dir(tag);
        let bin_path = dir.join("sqlite3");
        let bin_bytes = b"pinned-sqlite3-3.49.1";
        fs::write(&bin_path, bin_bytes).unwrap();
        let pin_row = Sqlite3PinRow::new("3.49.1", Some(sha256(bin_bytes)));

        let tbl = fixture_table();
        let (h, c) = hash_table_data(&tbl).unwrap();
        let mut gate_tables = BTreeMap::new();
        gate_tables.insert(
            "t".to_owned(),
            TableMeasurement {
                columns: tbl.columns.clone(),
                hash: h,
                count: c,
            },
        );
        let csv = format_sqlite_literal_csv(&tbl.columns, &tbl.rows).unwrap();
        let mut outcomes = BTreeMap::new();
        outcomes.insert(
            "t".to_owned(),
            TableExportOutcome::Ok {
                argv: vec!["sqlite3".into(), "-csv".into(), "db.sqlite".into()],
                declared_columns: tbl.columns,
                csv_bytes: csv,
                expected_row_count: c,
                stderr_digest: Digest32([0x10; 32]),
            },
        );
        let schema = vec![
            SchemaEntry { name: "t".into(), is_rtree_vtable: false },
            SchemaEntry { name: "sqlite_stat1".into(), is_rtree_vtable: false },
            SchemaEntry { name: "rtree_t_geom".into(), is_rtree_vtable: true },
            SchemaEntry { name: "rtree_t_geom_node".into(), is_rtree_vtable: false },
            SchemaEntry { name: "rtree_t_geom_parent".into(), is_rtree_vtable: false },
            SchemaEntry { name: "rtree_t_geom_rowid".into(), is_rtree_vtable: false },
        ];
        let mut bindings = BTreeMap::new();
        bindings.insert(
            "t".to_owned(),
            TableDialectBinding {
                dialect_id: "fx.fallback.t.v1".into(),
                source_id: "fia.fiadb.tx".into(),
                vendor: "USFS".into(),
                version: "2025".into(),
            },
        );
        MiniFixture {
            cas: IngestCasStore::new(dir.join("cas")),
            dir,
            bin_path,
            pin_row,
            gate_tables,
            dialects: fixture_dialects(),
            bindings,
            exporter: StubExporter {
                schema,
                outcomes,
                metrics: ReaderMetrics {
                    run_ms: 1000,
                    peak_rss_kib: 65_536,
                },
            },
        }
    }

    fn run_mini(fx: &MiniFixture) -> FallbackFileReport {
        run_fallback_for_file(&FallbackFileRequest {
            label: "mini".into(),
            db_path: fx.dir.join("mini.sqlite"),
            input_sha256: Sha256([0xaa; 32]),
            host: HostId::new("host-m0-test").unwrap(),
            pin_row: &fx.pin_row,
            sqlite3_binary: &fx.bin_path,
            probe: &StubProbe,
            exporter: &fx.exporter,
            gate_oracle_tables: &fx.gate_tables,
            dialects: &fx.dialects,
            bindings: &fx.bindings,
            scratch_dir: fx.dir.join("scratch"),
            cas: &fx.cas,
            budget: BudgetLimits::default(),
        })
    }

    #[test]
    fn scope_matches_gate() {
        let fx = build_mini("scope");
        let rep = run_mini(&fx);
        assert_eq!(rep.verdict, Verdict::Pass);
        assert_eq!(rep.tables.len(), 1);
        assert_eq!(rep.tables[0].table, "t");
        assert!(rep.tables[0].csv_path.ends_with("t.csv"));
        assert!(!rep.kill_sub_fsql_recorded);
    }

    #[test]
    fn wrong_binary_526() {
        let fx = build_mini("wrong-bin");
        fs::write(&fx.bin_path, b"tampered-binary").unwrap();
        let rep = run_mini(&fx);
        assert_eq!(rep.verdict, Verdict::Pending);
        let r = rep.refusal.unwrap();
        assert_eq!(r.code(), REF_526);
        assert_eq!(r.exit().0, 6);
        assert!(rep.tables.is_empty());
    }

    #[test]
    fn truncated_export_553() {
        let mut fx = build_mini("trunc");
        if let TableExportOutcome::Ok { expected_row_count, .. } =
            fx.exporter.outcomes.get_mut("t").unwrap()
        {
            *expected_row_count += 1;
        }
        let rep = run_mini(&fx);
        assert_eq!(rep.verdict, Verdict::Indeterminate);
        let r = rep.refusal.unwrap();
        assert_eq!(r.code(), REF_553);
        assert_eq!(r.exit().0, 5);
        assert!(r.retryable());
        assert!(rep.stderr_digest.is_some());
        assert!(!rep.kill_sub_fsql_recorded);
    }

    #[test]
    fn timeout_553() {
        let mut fx = build_mini("timeout");
        let err_dig = Digest32([0xee; 32]);
        fx.exporter.outcomes.insert(
            "t".into(),
            TableExportOutcome::TimedOut {
                argv: vec!["sqlite3".into()],
                elapsed_ms: DEFAULT_WALL_BUDGET_MS * 2,
                stderr_digest: err_dig,
            },
        );
        let rep = run_mini(&fx);
        assert_eq!(rep.verdict, Verdict::Indeterminate);
        assert_eq!(rep.refusal.unwrap().code(), REF_553);
        assert_eq!(rep.stderr_digest, Some(err_dig));
        assert!(!rep.kill_sub_fsql_recorded);
    }

    #[test]
    fn hash_equals_gate_side() {
        let fx = build_mini("hash-eq");
        let rep = run_mini(&fx);
        assert_eq!(rep.verdict, Verdict::Pass);
        let t = &rep.tables[0];
        assert!(t.gate_hash_matched);
        assert_eq!(t.fsql02_hash, fx.gate_tables["t"].hash);
        assert_eq!(t.fsql02_count, fx.gate_tables["t"].count);
    }

    #[test]
    fn fsql02_known_answer() {
        assert_eq!(
            frame_sqlite_literal_field("-7").unwrap(),
            vec![0x02, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x2D, 0x37]
        );
        assert_eq!(
            frame_sqlite_literal_field("NULL").unwrap(),
            vec![0x01, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x4E, 0x55, 0x4C, 0x4C]
        );
    }

    #[test]
    fn real_cell_bits() {
        let fx = build_mini("real-bits");
        let rep = run_mini(&fx);
        assert_eq!(
            rep.tables[0].rows[0].cells[1],
            EmittedCell::Real(0x3FB9_9999_9999_999A)
        );
        assert_eq!(
            rep.tables[0].rows[1].cells[1],
            EmittedCell::Real(0x0000_0000_0000_0001)
        );
    }

    #[test]
    fn blob_cell_bytes() {
        let fx = build_mini("blob-bytes");
        let rep = run_mini(&fx);
        assert_eq!(
            rep.tables[0].rows[0].cells[3],
            EmittedCell::Bytes(vec![0x0A, 0x1B])
        );
    }

    #[test]
    fn null_via_absence() {
        let fx = build_mini("null-abs");
        let rep = run_mini(&fx);
        assert_eq!(rep.tables[0].rows[2].state, RowState::NotObservable);
        assert_eq!(rep.tables[0].rows[2].cells[1], EmittedCell::Qty(None));
    }

    #[test]
    fn transferred_true_licence_t1() {
        let fx = build_mini("transferred");
        let rep = run_mini(&fx);
        assert!(rep.tables[0].report.transferred);
        assert_eq!(rep.tables[0].report.rows_dropped, 0);
        let fiadb_rows = canonical_fiadb_source_rows().expect("canonical fiadb source rows");
        let tx = fiadb_rows
            .iter()
            .find(|r| r.key == "fia.fiadb.tx")
            .expect("tx source row");
        assert!(matches!(tx.licence, LicenceTier::T1PublicDomain));
    }

    #[test]
    fn reads_bd100_bd101_rows() {
        // Confirm BD-101 candidate GeoPackage dialect parses with sqlite-literal and bytes role
        // without BD-905 writing any dialect rows itself.
        let gpkg_reg = parse_candidate_gpkg_dialects().expect("BD-101 candidate GPKG dialect");
        let fx = build_mini("bd100-101");
        let mut missing_fx = build_mini("bd100-101-missing");
        missing_fx.bindings.clear();
        let err = run_mini(&missing_fx).refusal.unwrap();
        assert_eq!(err.code(), REF_260);
        assert_eq!(err.exit().0, 3);
        assert!(gpkg_reg.get("nrcs.ssurgo.mupolygon.gpkg.v1").is_some());
        assert_eq!(run_mini(&fx).verdict, Verdict::Pass);
    }

    #[test]
    fn budget_per_file() {
        let mut fx = build_mini("budget-1.5x");
        fx.exporter.metrics = ReaderMetrics {
            run_ms: 45 * 60 * 1_000,
            peak_rss_kib: 1024 * 1024,
        };
        let rep_15 = run_mini(&fx);
        assert_eq!(rep_15.host.as_str(), "host-m0-test");
        assert!(rep_15.over_budget);
        assert_eq!(rep_15.verdict, Verdict::Fail);
        assert!(!rep_15.kill_sub_fsql_recorded);

        fx.exporter.metrics = ReaderMetrics {
            run_ms: 61 * 60 * 1_000,
            peak_rss_kib: 1024 * 1024,
        };
        let rep_2 = run_mini(&fx);
        assert_eq!(rep_2.verdict, Verdict::Indeterminate);
        assert_eq!(rep_2.refusal.unwrap().code(), REF_553);
        assert!(!rep_2.kill_sub_fsql_recorded);
    }

    #[test]
    fn rss_over_2x_553_indeterminate() {
        let mut fx = build_mini("rss-17g");
        fx.exporter.metrics = ReaderMetrics {
            run_ms: 5000,
            peak_rss_kib: 17 * 1024 * 1024,
        };
        let rep = run_mini(&fx);
        assert_eq!(rep.verdict, Verdict::Indeterminate);
        assert_eq!(rep.refusal.unwrap().code(), REF_553);
        assert!(!rep.kill_sub_fsql_recorded);
    }

    #[test]
    fn real_outside_qty_261() {
        let mut fx = build_mini("real-outside-qty");
        let bad_csv = b"id,val,note,raw\r\n1,F3FB999999999999A,F3FB999999999999A,X'0A1B'\r\n".to_vec();
        fx.exporter.outcomes.insert(
            "t".into(),
            TableExportOutcome::Ok {
                argv: vec!["sqlite3".into()],
                declared_columns: vec!["id".into(), "val".into(), "note".into(), "raw".into()],
                csv_bytes: bad_csv,
                expected_row_count: 1,
                stderr_digest: Digest32([0x10; 32]),
            },
        );
        let rep = run_mini(&fx);
        assert_eq!(rep.verdict, Verdict::Fail);
        assert_eq!(rep.refusal.unwrap().code(), REF_261);
    }

    #[test]
    fn blob_outside_bytes_261() {
        let mut fx = build_mini("blob-outside-bytes");
        let bad_csv = b"id,val,note,raw\r\n1,X'0A1B','ok',X'0A1B'\r\n".to_vec();
        fx.exporter.outcomes.insert(
            "t".into(),
            TableExportOutcome::Ok {
                argv: vec!["sqlite3".into()],
                declared_columns: vec!["id".into(), "val".into(), "note".into(), "raw".into()],
                csv_bytes: bad_csv,
                expected_row_count: 1,
                stderr_digest: Digest32([0x10; 32]),
            },
        );
        let rep = run_mini(&fx);
        assert_eq!(rep.verdict, Verdict::Fail);
        assert_eq!(rep.refusal.unwrap().code(), REF_261);
    }

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    #[test]
    fn prop_round_trip() {
        let mut s = 0x51a7_beef_0001u64;
        for _ in 0..24 {
            let cols = vec!["a".into(), "b".into(), "c".into(), "d".into()];
            let mut rows = Vec::new();
            for _ in 0..12 {
                let mut bits = splitmix64(&mut s);
                if f64::from_bits(bits).is_nan() {
                    bits = 0.25_f64.to_bits();
                }
                let a = if splitmix64(&mut s).is_multiple_of(4) {
                    SqlValue::Null
                } else {
                    SqlValue::Integer(splitmix64(&mut s) as i64)
                };
                let txt = match splitmix64(&mut s) % 4 {
                    0 => "plain",
                    1 => "it's, \"quoted\"",
                    2 => "line1\nline2",
                    _ => "",
                };
                let blen = (splitmix64(&mut s) % 6) as usize;
                let blob: Vec<u8> = (0..blen).map(|_| (splitmix64(&mut s) & 0xff) as u8).collect();
                rows.push(vec![a, SqlValue::RealBits(bits), SqlValue::Text(txt.into()), SqlValue::Blob(blob)]);
            }
            let td = TableData { columns: cols.clone(), rows: rows.clone() };
            let (gate_h, gate_c) = hash_table_data(&td).unwrap();
            let csv = format_sqlite_literal_csv(&cols, &rows).unwrap();
            let (hdr, csv_h, csv_c) = reframe_sqlite_literal_csv_fsql02(&csv).unwrap();
            assert_eq!(hdr, cols);
            assert_eq!(csv_h, gate_h);
            assert_eq!(csv_c, gate_c);
        }
    }

    #[test]
    fn prop_bit_exactness_non_nan() {
        let mut s = 0xcafe_babe_9050u64;
        for _ in 0..1024 {
            let bits = splitmix64(&mut s);
            if f64::from_bits(bits).is_nan() {
                continue;
            }
            let tok = format!("F{bits:016X}");
            assert_eq!(parse_sqlite_literal(&tok).unwrap(), SqliteLiteral::RealBits(bits));
        }
    }

    #[test]
    fn prop_order_independence() {
        let mut s = 0xdead_0905_1234u64;
        let tbl = fixture_table();
        let csv_orig = format_sqlite_literal_csv(&tbl.columns, &tbl.rows).unwrap();
        let (_, h0, c0) = reframe_sqlite_literal_csv_fsql02(&csv_orig).unwrap();
        for _ in 0..16 {
            let mut shuf = tbl.rows.clone();
            for i in (1..shuf.len()).rev() {
                let j = (splitmix64(&mut s) as usize) % (i + 1);
                shuf.swap(i, j);
            }
            let csv_s = format_sqlite_literal_csv(&tbl.columns, &shuf).unwrap();
            let (_, hs, cs) = reframe_sqlite_literal_csv_fsql02(&csv_s).unwrap();
            assert_eq!(hs, h0);
            assert_eq!(cs, c0);
        }
        let csv_drop = format_sqlite_literal_csv(&tbl.columns, &tbl.rows[..tbl.rows.len() - 1]).unwrap();
        let (_, hd, cd) = reframe_sqlite_literal_csv_fsql02(&csv_drop).unwrap();
        assert_eq!(cd, c0 - 1);
        assert_ne!(hd, h0);
    }
}
