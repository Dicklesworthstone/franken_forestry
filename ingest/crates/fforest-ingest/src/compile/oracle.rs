//! Oracle-lane Landbase producer (`BD-130`, §13.3 `ADR-LB-03`, `ADR-DATA-07`, `INV-LB-8`,
//! `B3D-WP-04-07`, `-10`, `-18`, `-22`, `-23`, `-25`, `-26`, `-27`, `-33`, `-35`..`-39`, `-42`,
//! `-50`, `-61`, `-62`, `-64`, `-68`, `-69`, `-70`, `-71`, `-75`, `-100`, `-101`, `-104`, `-106`,
//! `-107`, `-109`, `-113`, `-115`).
//!
//! Converts §30.11 canonical RFC 4180 CSV intermediates emitted by a pinned external GIS oracle
//! recipe (outside every Cargo graph) into a sealed `FMT-LB-1` artifact tagged
//! `Producer::ExternalOracle { tool: "gdal", version }`, with every area row `Transferred`,
//! calling the exact shared pure K0 derivations of `fforest-landbase` (`BD-126`, `BD-127`,
//! `BD-128`), encoding via `BD-121`, self-verifying with `BD-122::load`, producing an
//! `FMT-ORACLE-1` [`OracleCaptureRecord`] run receipt, and staging atomically under
//! `<root>/staging/FMT-LB-1/<root_hex>/`.
//!
//! Confinement & determinism invariants:
//! - `#![forbid(unsafe_code)]`, zero floats read from tool CSVs, libm-free integer arithmetic.
//! - Wall-clock / monotonic reads go strictly through [`crate::clock`] (`check-caps`).
//! - External subprocess execution stays strictly inside `fforest-ingest::compile` (`check-caps`).
//! - Tool pin verification (`FFOREST-REF-526`, exit `6`) runs strictly before any recipe process.
//! - Every refusal leaves `staging/` without any partial `FMT-LB-1/<root>/` artifact.
//! - Never promotes into `exchange/` (`INV-DATA-9`; promotion is `fforest-mirror`'s role).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::str::FromStr;
use std::thread;
use std::time::Duration;

use fforest_core::assurance::OracleCaptureRecord;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::{EcoUnitCode, LicenceSet, ValidationCorpusManifest};
use fforest_core::ids::{
    AoaId, BeadId, CellId, Digest32, EdgeId, EvidenceRef, ExternalOpeningId,
    FootprintGranularity, FootprintRef, LandbaseId, MarketNodeId, NodeId, OracleId, ParcelId,
    Principal, Sha256, SmzId, SoilComponentId, SourceRef, StandId, TileId, UnitId,
};
use fforest_core::refusal::{
    REF_110, REF_130, REF_131, REF_132, REF_157, REF_218, REF_526, REF_527, REF_553, Refusal,
    RefusalCode,
};
use fforest_core::registry::{self, Table as TomlTable, Value as TomlValue};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, SeasonMask};
use fforest_core::units::{EvidenceClass, ExactQty, Known, UnknownWhy};
use fforest_landbase::{
    Adjacency, AgentCode, AreaGis, AreaRow, CellTerrain, Coverage, CoverageAtom, CrsCode,
    DateSource, Direction, DistanceBasis, ExternalOpening, FaceId, FaceIncidence, FaceOrderKey,
    FootprintRow, HarvestUnit, Knownness, LandbaseArtifact, LandbaseManifest, LocalMetricSpec,
    MVC0_OPENINGS_KNOWN_FROM_US, MarketAttach, NetworkEdge, NodeCell, OpeningKind, OpeningRecord,
    Producer, RoadClass, RoadNetwork, RouteEvidence, RouteInputs, RouteProvenanceRow, Sealed,
    SimEcoDefault, SourceInput, StageReceipt, StandSite, TABLE_KEYS, Tables, TileAtomGroup,
    TileSumRow, TopologyEdition, TransformReceipt, TransformStep, UNIT_SQUARE_METRE, UnitAccess,
    UnitFormation, UnitRef, UnitShape, UnitTerrain, adjacent_under, area_bound,
    canonical_face_order, compile_routes, compute_table_digests, default_units, encode,
    is_fragmented, load, sim_eco_default_receipt_entry, source_role_output_entry, stand_footprints,
    stand_site, topology_knownness_for_source, true_bearing_ddeg, try_opened_at_from, unit_terrain,
    validate_units,
};

use crate::bin_dispatch::staging_dir;
use crate::clock::MonotonicTick;
use crate::compile::lbsrc::{Lbsrc, LbsrcRole, LbsrcSource};
use crate::dialects::parse_rfc4180_csv;

/// Default oracle recipe timeout in seconds: 4 hours (`B3D-WP-04-42`, `-109`).
pub const DEFAULT_RECIPE_TIMEOUT_S: u64 = 14_400;

/// Exact square micrometres per square centimetre (`1 cm² = 10⁸ µm²`).
pub const UM2_PER_CM2: u128 = 100_000_000;

/// M0 default producer tool identifier for `Producer::ExternalOracle`.
pub const ORACLE_TOOL_GDAL: &str = "gdal";

/// `FF-ORA` stack row name for GDAL/OGR (with GEOS).
pub const FF_ORA_GDAL_ROW: &str = "FF-ORA-GDAL";

/// `FF-ORA` stack row name for PROJ.
pub const FF_ORA_PROJ_ROW: &str = "FF-ORA-PROJ";

/// Canonical `FMT-ORACLE-1` inputs digest domain for oracle-lane Landbase compiles.
pub const ORACLE_INPUTS_DOMAIN: &str = "FMT-ORACLE-1/landbase-inputs";

/// Canonical source reference digest domain mapping a `source_id` string to a `SourceRef`.
pub const SOURCE_REF_DOMAIN: &str = "FMT-LBSRC-1/source-ref";

/// Default M0 CRS codes permitted when no external `registries/crs.toml` list is injected
/// (§13.4 DESIGN: EPSG:4269, 4326, 5070, 3005, plus NAD83/WGS84 UTM zones).
pub const DEFAULT_REGISTERED_CRS: &[&str] = &[
    "EPSG:4269",
    "EPSG:4326",
    "EPSG:5070",
    "EPSG:3005",
    "EPSG:26910",
    "EPSG:26911",
    "EPSG:26912",
    "EPSG:26913",
    "EPSG:26914",
    "EPSG:26915",
    "EPSG:26916",
    "EPSG:26917",
    "EPSG:26918",
    "EPSG:26919",
    "EPSG:32610",
    "EPSG:32611",
    "EPSG:32615",
    "EPSG:32616",
];

fn ref_at(code: RefusalCode, where_: &str) -> Refusal {
    Refusal::at(code, where_).expect("owned refusal code with valid locator")
}

fn loc_seg(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-') {
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "item".to_owned()
    } else {
        trimmed.chars().take(48).collect()
    }
}

fn ref130(detail: &str) -> Refusal {
    ref_at(REF_130, &format!("landbase.130/encoding/oracle/{}", loc_seg(detail)))
}

fn ref130_cell(cell: CellId, expected_um2: u128, found_um2: u128, producer: &str) -> Refusal {
    let ty = cell.tile.y;
    let tx = cell.tile.x;
    let r = cell.row;
    let c = cell.col;
    let prod = loc_seg(producer);
    let exp_cm2 = u64::try_from(expected_um2 / UM2_PER_CM2).unwrap_or(u64::MAX);
    let fnd_cm2 = u64::try_from(found_um2 / UM2_PER_CM2).unwrap_or(u64::MAX);
    let loc = format!(
        "landbase.130/C1/tile={ty},{tx}/cell={r},{c}/expected={exp_cm2}/found={fnd_cm2}/producer={prod}"
    );
    Refusal::at(REF_130, loc).expect("valid C1 REF_130 locator")
}

fn ref218(detail: &str) -> Refusal {
    ref_at(REF_218, &format!("oracle.{detail}"))
}

fn ref526(detail: &str) -> Refusal {
    ref_at(REF_526, &format!("oracle.pin.{detail}"))
}

fn ref553(reason: &str, stderr_sha256: &Sha256) -> Refusal {
    ref_at(
        REF_553,
        &format!("oracle.553/{}/{}", loc_seg(reason), stderr_sha256),
    )
}

fn is_lower_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Deterministic `SourceRef` derived from a `registries/sources.toml` `source_id`.
pub fn source_ref_for(source_id: &str) -> SourceRef {
    SourceRef(Digest32::derive(SOURCE_REF_DOMAIN, source_id.as_bytes()))
}

/// Validate a horizontal `CrsCode` against registered `FMT-CRS-1` codes (`B3D-WP-04-62`).
///
/// NAD27 (`EPSG:4267`), NADCON, PROJ strings (`+proj=...`), WKT strings, and any unregistered
/// code refuse `FFOREST-REF-132` (exit `3`).
pub fn validate_crs_code(crs: &CrsCode, registered: &[&str]) -> Result<(), Refusal> {
    let raw = crs.0.as_str();
    if raw.starts_with('+') || raw.contains("NAD27") || raw.contains("NADCON") || raw == "EPSG:4267" {
        return Err(ref_at(REF_132, &format!("oracle.crs.banned.{}", loc_seg(raw))));
    }
    if !registered.contains(&raw) {
        return Err(ref_at(
            REF_132,
            &format!("oracle.crs.unregistered.{}", loc_seg(raw)),
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// FF-ORA tool pins (FF-ORA-GDAL, FF-ORA-PROJ) — B3D-WP-04-18, -115
// ---------------------------------------------------------------------------

/// One pinned external oracle executable row (`tools.toml`, §30.6 `FF-ORA-*`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OracleToolPin {
    /// Stack row identifier (`"FF-ORA-GDAL"` or `"FF-ORA-PROJ"`).
    pub row: String,
    /// Binary path on the lab/ingest host.
    pub path: PathBuf,
    /// Pinned exact version string returned by `--version`.
    pub version: String,
    /// Pinned exact SHA-256 digest of the executable bytes.
    pub sha256: Sha256,
}

/// Required oracle tool pair for M0 Landbase preprocessing (no PDAL in MVC-0).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OracleToolPins {
    pub gdal: OracleToolPin,
    pub proj: OracleToolPin,
}

/// Parse `oracles/landbase/tools.toml` strictly under §30.6 TOML (`527` outside subset, `218`
/// schema errors). Requires exact `FF-ORA-GDAL` and `FF-ORA-PROJ` rows; rejects PDAL/unknown rows.
pub fn parse_tools_toml(bytes: &[u8]) -> Result<OracleToolPins, Refusal> {
    let doc = registry::parse("tools.toml", bytes).map_err(|v| {
        ref_at(
            REF_527,
            &format!("oracle.tools.line_{}.{}", v.line, loc_seg(v.construct.name())),
        )
    })?;
    for (k, _) in &doc.root.entries {
        if k != "tool" {
            return Err(ref218(&format!("tools.unknown_key.{}", loc_seg(k))));
        }
    }
    let Some(TomlValue::Array(items)) = doc.root.get("tool") else {
        return Err(ref218("tools.missing_tool_rows"));
    };
    let mut gdal = None;
    let mut proj = None;
    for (idx, item) in items.iter().enumerate() {
        let TomlValue::Table(t) = item else {
            return Err(ref218(&format!("tools.row_{idx}.not_table")));
        };
        for (k, _) in &t.entries {
            if !matches!(k.as_str(), "row" | "path" | "version" | "sha256") {
                return Err(ref218(&format!("tools.row_{idx}.unknown_key.{}", loc_seg(k))));
            }
        }
        let get_s = |k: &str| -> Result<&str, Refusal> {
            match t.get(k) {
                Some(TomlValue::Str(s)) if !s.is_empty() && s.trim() == s => Ok(s.as_str()),
                _ => Err(ref218(&format!("tools.row_{idx}.invalid.{k}"))),
            }
        };
        let row = get_s("row")?.to_owned();
        let path = PathBuf::from(get_s("path")?);
        let version = get_s("version")?.to_owned();
        let sha_raw = get_s("sha256")?;
        if !is_lower_hex64(sha_raw) {
            return Err(ref218(&format!("tools.row_{idx}.invalid_sha256")));
        }
        let digest =
            Sha256::from_hex_full(sha_raw).map_err(|_| ref218(&format!("tools.row_{idx}.sha256")))?;
        let pin = OracleToolPin {
            row: row.clone(),
            path,
            version,
            sha256: digest,
        };
        match row.as_str() {
            FF_ORA_GDAL_ROW => {
                if gdal.replace(pin).is_some() {
                    return Err(ref218("tools.duplicate_gdal"));
                }
            }
            FF_ORA_PROJ_ROW => {
                if proj.replace(pin).is_some() {
                    return Err(ref218("tools.duplicate_proj"));
                }
            }
            other => {
                return Err(ref218(&format!("tools.unallowed_row.{}", loc_seg(other))));
            }
        }
    }
    Ok(OracleToolPins {
        gdal: gdal.ok_or_else(|| ref218("tools.missing_gdal"))?,
        proj: proj.ok_or_else(|| ref218("tools.missing_proj"))?,
    })
}

/// Probe boundary for verifying an external oracle executable's bytes and version string.
pub trait OracleToolProbe {
    fn binary_sha256(&self, pin: &OracleToolPin) -> Option<Sha256>;
    fn version_string(&self, pin: &OracleToolPin) -> Option<String>;
}

/// Default host probe hashing `pin.path` and running `<path> --version`.
pub struct LiveOracleToolProbe;

impl OracleToolProbe for LiveOracleToolProbe {
    fn binary_sha256(&self, pin: &OracleToolPin) -> Option<Sha256> {
        let bytes = fs::read(&pin.path).ok()?;
        Some(sha256(&bytes))
    }

    fn version_string(&self, pin: &OracleToolPin) -> Option<String> {
        let out = Command::new(&pin.path).arg("--version").output().ok()?;
        if !out.status.success() {
            return None;
        }
        String::from_utf8(out.stdout)
            .ok()
            .and_then(|s| s.lines().next().map(|l| l.trim().to_owned()))
    }
}

/// Verify both `FF-ORA-GDAL` and `FF-ORA-PROJ` binary SHA-256 and version strictly BEFORE any
/// recipe subprocess runs (`B3D-WP-04-115`). Any missing binary, differing digest, or differing
/// version refuses `FFOREST-REF-526` (`OracleToolUnpinned`, exit `6`).
pub fn verify_oracle_tool_pins(
    pins: &OracleToolPins,
    probe: &dyn OracleToolProbe,
) -> Result<(), Refusal> {
    for pin in [&pins.gdal, &pins.proj] {
        let tag = loc_seg(&pin.row);
        let Some(actual_sha) = probe.binary_sha256(pin) else {
            return Err(ref526(&format!("missing.{tag}")));
        };
        if actual_sha != pin.sha256 {
            return Err(ref526(&format!("sha256_mismatch.{tag}")));
        }
        let Some(actual_ver) = probe.version_string(pin) else {
            return Err(ref526(&format!("version_probe_failed.{tag}")));
        };
        if actual_ver.trim() != pin.version.trim() {
            return Err(ref526(&format!("version_mismatch.{tag}")));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Recipe configuration & failure mapping — B3D-WP-04-42, -109
// ---------------------------------------------------------------------------

/// Optional per-sources timeout override inside `recipe.toml` (`[[run]]`, `B3D-WP-04-109`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecipeRunOverride {
    pub sources: String,
    pub timeout_s: u64,
}

/// Expected CSV output declaration inside `recipe.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectedCsvOutput {
    pub file: String,
    /// When `Some(n)`, the recipe output CSV MUST contain exactly `n` data rows (excluding header);
    /// missing or short/mismatched CSV refuses `FFOREST-REF-553` (exit `5`, `retryable = true`).
    pub rows: Option<u64>,
}

/// Parsed `oracles/landbase/recipe.toml` (§30.6 TOML subset).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecipeConfig {
    pub stages: Vec<String>,
    pub argv: Vec<String>,
    pub timeout_s: u64,
    pub runs: Vec<RecipeRunOverride>,
    pub outputs: Vec<ExpectedCsvOutput>,
}

impl RecipeConfig {
    /// Resolve the active timeout in seconds: matching `[[run]].timeout_s` if `--sources` equals
    /// `run.sources`, otherwise `self.timeout_s` (default `14_400`, `B3D-WP-04-109`).
    pub fn effective_timeout_s(&self, sources_arg: &str) -> u64 {
        self.runs
            .iter()
            .find(|r| r.sources == sources_arg)
            .map_or(self.timeout_s, |r| r.timeout_s)
    }

    /// Keyed BLAKE3 digest over the recipe TOML and script bytes.
    pub fn digest(recipe_toml: &[u8], recipe_sh: &[u8]) -> Digest32 {
        let mut buf = Vec::with_capacity(recipe_toml.len() + recipe_sh.len() + 16);
        buf.extend_from_slice(&(recipe_toml.len() as u64).to_le_bytes());
        buf.extend_from_slice(recipe_toml);
        buf.extend_from_slice(&(recipe_sh.len() as u64).to_le_bytes());
        buf.extend_from_slice(recipe_sh);
        Digest32::derive("FMT-ORACLE-1/landbase-recipe", &buf)
    }
}

/// Parse `recipe.toml` strictly under §30.6 TOML (`527` outside subset, `218` schema error).
pub fn parse_recipe_toml(bytes: &[u8]) -> Result<RecipeConfig, Refusal> {
    let doc = registry::parse("recipe.toml", bytes).map_err(|v| {
        ref_at(
            REF_527,
            &format!("oracle.recipe.line_{}.{}", v.line, loc_seg(v.construct.name())),
        )
    })?;
    let root = &doc.root;
    for (k, _) in &root.entries {
        if !matches!(k.as_str(), "stages" | "argv" | "timeout_s" | "run" | "output") {
            return Err(ref218(&format!("recipe.unknown_key.{}", loc_seg(k))));
        }
    }
    let read_str_arr = |t: &TomlTable, key: &str| -> Result<Vec<String>, Refusal> {
        let Some(TomlValue::Array(arr)) = t.get(key) else {
            return Err(ref218(&format!("recipe.missing.{key}")));
        };
        let mut out = Vec::with_capacity(arr.len());
        for v in arr {
            let TomlValue::Str(s) = v else {
                return Err(ref218(&format!("recipe.invalid.{key}")));
            };
            if s.is_empty() {
                return Err(ref218(&format!("recipe.empty.{key}")));
            }
            out.push(s.clone());
        }
        Ok(out)
    };
    let stages = read_str_arr(root, "stages")?;
    let argv = read_str_arr(root, "argv")?;
    if argv.is_empty() {
        return Err(ref218("recipe.empty_argv"));
    }
    let timeout_s = match root.get("timeout_s") {
        None => DEFAULT_RECIPE_TIMEOUT_S,
        Some(TomlValue::Int(v)) if *v > 0 => *v as u64,
        _ => return Err(ref218("recipe.invalid_timeout_s")),
    };
    let mut runs = Vec::new();
    if let Some(val) = root.get("run") {
        let TomlValue::Array(arr) = val else {
            return Err(ref218("recipe.invalid.run"));
        };
        for (idx, item) in arr.iter().enumerate() {
            let TomlValue::Table(t) = item else {
                return Err(ref218(&format!("recipe.run.row_{idx}.not_table")));
            };
            for (k, _) in &t.entries {
                if !matches!(k.as_str(), "sources" | "timeout_s") {
                    return Err(ref218(&format!(
                        "recipe.run.row_{idx}.unknown_key.{}",
                        loc_seg(k)
                    )));
                }
            }
            let Some(TomlValue::Str(src)) = t.get("sources") else {
                return Err(ref218(&format!("recipe.run.row_{idx}.missing_sources")));
            };
            let Some(TomlValue::Int(ts)) = t.get("timeout_s") else {
                return Err(ref218(&format!("recipe.run.row_{idx}.missing_timeout_s")));
            };
            if src.is_empty() || *ts <= 0 {
                return Err(ref218(&format!("recipe.run.row_{idx}.invalid")));
            }
            runs.push(RecipeRunOverride {
                sources: src.clone(),
                timeout_s: *ts as u64,
            });
        }
    }
    let mut outputs = Vec::new();
    if let Some(val) = root.get("output") {
        let TomlValue::Array(arr) = val else {
            return Err(ref218("recipe.invalid.output"));
        };
        for (idx, item) in arr.iter().enumerate() {
            let TomlValue::Table(t) = item else {
                return Err(ref218(&format!("recipe.output.row_{idx}.not_table")));
            };
            for (k, _) in &t.entries {
                if !matches!(k.as_str(), "file" | "rows") {
                    return Err(ref218(&format!(
                        "recipe.output.row_{idx}.unknown_key.{}",
                        loc_seg(k)
                    )));
                }
            }
            let Some(TomlValue::Str(file)) = t.get("file") else {
                return Err(ref218(&format!("recipe.output.row_{idx}.missing_file")));
            };
            if file.is_empty() || file.contains('/') || file.contains('\\') || file == ".." {
                return Err(ref218(&format!("recipe.output.row_{idx}.invalid_file")));
            }
            let rows = match t.get("rows") {
                None => None,
                Some(TomlValue::Int(n)) if *n >= 0 => Some(*n as u64),
                _ => return Err(ref218(&format!("recipe.output.row_{idx}.invalid_rows"))),
            };
            outputs.push(ExpectedCsvOutput {
                file: file.clone(),
                rows,
            });
        }
    }
    Ok(RecipeConfig {
        stages,
        argv,
        timeout_s,
        runs,
        outputs,
    })
}

/// Typed refusal written by `recipe.sh` to `<out_dir>/refusal.json` (`B3D-WP-04-42`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecipeRefusalJson {
    pub code: u16,
    pub what: String,
    pub where_: String,
}

/// Parse `<out_dir>/refusal.json` (`{code, what, where}`) and map `131`, `132`, or `157`
/// to their registered Spine exit-3 [`Refusal`]. Any other code or malformed JSON maps to
/// `FFOREST-REF-553` (exit `5`, `retryable = true`) carrying `stderr_sha256`.
pub fn map_recipe_refusal_json(bytes: &[u8], stderr_sha256: &Sha256) -> Refusal {
    let Ok(val) = canonical::from_bytes::<Value>(bytes) else {
        return ref553("malformed_refusal_json", stderr_sha256);
    };
    let Some(Value::Int(code_raw)) = val.get("code") else {
        return ref553("missing_refusal_code", stderr_sha256);
    };
    let Ok(code_u16) = u16::try_from(*code_raw) else {
        return ref553("invalid_refusal_code", stderr_sha256);
    };
    let where_seg = match val.get("where") {
        Some(Value::Str(s)) if !s.trim().is_empty() => loc_seg(s),
        _ => "recipe".to_owned(),
    };
    let _what_present = matches!(val.get("what"), Some(Value::Str(s)) if !s.trim().is_empty());
    if !_what_present {
        return ref553("missing_refusal_what", stderr_sha256);
    }
    match code_u16 {
        131 => ref_at(REF_131, &format!("oracle.recipe.131.{where_seg}")),
        132 => ref_at(REF_132, &format!("oracle.recipe.132.{where_seg}")),
        157 => ref_at(REF_157, &format!("oracle.recipe.157.{where_seg}")),
        _ => ref553("unexpected_refusal_code", stderr_sha256),
    }
}

/// Outcome of executing the external GIS oracle recipe subprocess.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecipeOutcome {
    Exited {
        status: i32,
        stderr: Vec<u8>,
        out_dir: PathBuf,
    },
    TimedOut {
        timeout_s: u64,
        stderr: Vec<u8>,
    },
    SpawnFailed {
        detail: String,
    },
}

/// Failure detail preserving `stderr_sha256` alongside the Spine [`Refusal`] (`B3D-WP-04-42`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OracleFailure {
    pub refusal: Refusal,
    pub stderr_sha256: Sha256,
}

/// Injectable external recipe runner boundary (outside every Cargo graph).
pub trait OracleRecipeRunner {
    fn run(
        &self,
        recipe: &RecipeConfig,
        sources_path: &Path,
        out_dir: &Path,
        timeout_s: u64,
        subgrid: &[String],
        base_ops: Option<(&LandbaseId, &Path)>,
    ) -> RecipeOutcome;
}

/// Default OS subprocess runner (`std::process::Command`, allowed in `fforest-ingest::compile`).
/// Enforces `timeout_s` via [`crate::clock::MonotonicTick`] (no direct monotonic clock calls).
pub struct ProcessRecipeRunner {
    pub recipe_dir: PathBuf,
}

// A pipe fills before a verbose process can exit. A descendant can also
// hold its write end long past a timeout. Give the child a file and keep
// an independent read cursor. Unlink it before any diagnostics are written.
fn diagnostic_file(out: &Path) -> std::io::Result<(File, File)> {
    let path = out.join(".recipe-stderr");
    let writer = File::create_new(&path)?;
    let reader = File::open(&path);
    fs::remove_file(path)?;
    Ok((writer, reader?))
}

impl OracleRecipeRunner for ProcessRecipeRunner {
    fn run(
        &self,
        recipe: &RecipeConfig,
        sources_path: &Path,
        out_dir: &Path,
        timeout_s: u64,
        subgrid: &[String],
        base_ops: Option<(&LandbaseId, &Path)>,
    ) -> RecipeOutcome {
        let Some((prog, base_args)) = recipe.argv.split_first() else {
            return RecipeOutcome::SpawnFailed {
                detail: "empty_argv".to_owned(),
            };
        };
        // Paths supplied by the operator belong to the caller. Only the
        // recipe program and its own arguments belong to the recipe tree.
        let caller = match std::env::current_dir() {
            Ok(path) => path,
            Err(e) => {
                return RecipeOutcome::SpawnFailed {
                    detail: e.kind().to_string(),
                };
            }
        };
        let program = if Path::new(prog).components().count() > 1 {
            caller.join(&self.recipe_dir).join(prog)
        } else {
            PathBuf::from(prog)
        };
        let (writer, reader) = match diagnostic_file(out_dir) {
            Ok(files) => files,
            Err(e) => {
                return RecipeOutcome::SpawnFailed {
                    detail: e.kind().to_string(),
                };
            }
        };
        let mut cmd = Command::new(program);
        cmd.current_dir(&self.recipe_dir)
            .args(base_args)
            .arg("--sources")
            .arg(caller.join(sources_path))
            .arg("--out")
            .arg(caller.join(out_dir))
            .stdout(Stdio::null())
            .stderr(Stdio::from(writer));
        if !subgrid.is_empty() {
            cmd.arg("--terrain-subgrid").arg(subgrid.join(","));
        }
        if let Some((base_id, ops_path)) = base_ops {
            cmd.arg("--base")
                .arg(base_id.0.to_string())
                .arg("--ops")
                .arg(caller.join(ops_path));
        }
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                return RecipeOutcome::SpawnFailed {
                    detail: e.kind().to_string(),
                };
            }
        };
        let start = MonotonicTick::now();
        let limit = Duration::from_secs(timeout_s);
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) => {
                    if MonotonicTick::now().saturating_duration_since(start) >= limit {
                        let _ = child.kill();
                        let _ = child.wait();
                        break None;
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return RecipeOutcome::SpawnFailed {
                        detail: e.kind().to_string(),
                    };
                }
            }
        };
        let mut stderr = Vec::new();
        // Snapshot the length at exit, even if a subprocess kept a handle.
        if let Err(e) = reader
            .metadata()
            .and_then(|m| reader.take(m.len()).read_to_end(&mut stderr))
        {
            return RecipeOutcome::SpawnFailed {
                detail: e.kind().to_string(),
            };
        }
        match status {
            Some(status) => RecipeOutcome::Exited {
                status: status.code().unwrap_or(-1),
                stderr,
                out_dir: out_dir.to_path_buf(),
            },
            None => RecipeOutcome::TimedOut { timeout_s, stderr },
        }
    }
}

/// Evaluate a [`RecipeOutcome`] against `recipe.outputs` (`B3D-WP-04-42`).
///
/// - If `<out_dir>/refusal.json` exists on exit, maps `131`/`132`/`157` (exit `3`).
/// - Otherwise non-zero exit, timeout, spawn failure, missing expected CSV, or CSV row count
///   differing from `ExpectedCsvOutput.rows` returns `FFOREST-REF-553` (exit `5`, `retryable=true`)
///   carrying the exact `Sha256` of raw stderr bytes.
pub fn validate_recipe_outcome(
    recipe: &RecipeConfig,
    outcome: &RecipeOutcome,
) -> Result<(PathBuf, Sha256), OracleFailure> {
    match outcome {
        RecipeOutcome::SpawnFailed { detail } => {
            let err_sha = sha256(detail.as_bytes());
            Err(OracleFailure {
                refusal: ref553("spawn_failed", &err_sha),
                stderr_sha256: err_sha,
            })
        }
        RecipeOutcome::TimedOut { stderr, .. } => {
            let err_sha = sha256(stderr);
            Err(OracleFailure {
                refusal: ref553("timeout", &err_sha),
                stderr_sha256: err_sha,
            })
        }
        RecipeOutcome::Exited {
            status,
            stderr,
            out_dir,
        } => {
            let err_sha = sha256(stderr);
            let refusal_path = out_dir.join("refusal.json");
            if refusal_path.exists() {
                let raw = fs::read(&refusal_path).unwrap_or_default();
                return Err(OracleFailure {
                    refusal: map_recipe_refusal_json(&raw, &err_sha),
                    stderr_sha256: err_sha,
                });
            }
            if *status != 0 {
                return Err(OracleFailure {
                    refusal: ref553("nonzero_exit", &err_sha),
                    stderr_sha256: err_sha,
                });
            }
            for exp in &recipe.outputs {
                let p = out_dir.join(&exp.file);
                let Ok(bytes) = fs::read(&p) else {
                    return Err(OracleFailure {
                        refusal: ref553(&format!("missing_csv_{}", exp.file), &err_sha),
                        stderr_sha256: err_sha,
                    });
                };
                if let Some(expected_rows) = exp.rows {
                    let Ok((_hdr, rows)) = parse_rfc4180_csv(&bytes) else {
                        return Err(OracleFailure {
                            refusal: ref553(&format!("malformed_csv_{}", exp.file), &err_sha),
                            stderr_sha256: err_sha,
                        });
                    };
                    if rows.len() as u64 != expected_rows {
                        return Err(OracleFailure {
                            refusal: ref553(&format!("row_count_mismatch_{}", exp.file), &err_sha),
                            stderr_sha256: err_sha,
                        });
                    }
                }
            }
            Ok((out_dir.clone(), err_sha))
        }
    }
}

// ---------------------------------------------------------------------------
// Producer mixing flag guard — B3D-WP-04-107
// ---------------------------------------------------------------------------

/// Selected producer on `fforest-ingest landbase compile --producer <...>`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProducerFlag {
    Oracle,
    FforestGeo,
}

impl ProducerFlag {
    pub fn parse(raw: &str) -> Result<Self, Refusal> {
        match raw {
            "oracle" => Ok(Self::Oracle),
            "fforest-geo" => Ok(Self::FforestGeo),
            _ => Err(ref_at(REF_110, "ingest.landbase.invalid_producer_flag")),
        }
    }
}

/// Enforce `B3D-WP-04-107` before reading any input: `--producer fforest-geo` over an
/// `ExternalOracle` base (or `--producer oracle` over an `FforestGeo` base) refuses
/// `FFOREST-REF-110` (exit `2`).
pub fn check_producer_matches_base(
    requested: ProducerFlag,
    base_producer: Option<&Producer>,
) -> Result<(), Refusal> {
    let Some(bp) = base_producer else {
        return Ok(());
    };
    match (requested, bp) {
        (ProducerFlag::FforestGeo, Producer::ExternalOracle { .. }) => Err(ref_at(
            REF_110,
            "ingest.landbase.geo_producer_over_oracle_base",
        )),
        (ProducerFlag::Oracle, Producer::FforestGeo { .. }) => Err(ref_at(
            REF_110,
            "ingest.landbase.oracle_producer_over_geo_base",
        )),
        _ => Ok(()),
    }
}

// ---------------------------------------------------------------------------
// Integer libm-free area conservation & metric math — B3D-WP-04-18, -23, -69
// ---------------------------------------------------------------------------

/// Input face record inside one cell before canonical ordering and cm² rounding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawFace {
    pub cell: CellId,
    /// Stable recipe-assigned face tag referenced by `topology.csv` and `openings.csv`.
    pub face_tag: String,
    pub order_key: FaceOrderKey,
    pub stands: Vec<StandId>,
    pub parcels: Vec<ParcelId>,
    pub smzs: Vec<SmzId>,
    pub soils: Vec<SoilComponentId>,
    pub roads: Vec<EdgeId>,
    pub ext_openings: Vec<ExternalOpeningId>,
    /// Exact face area in integer square micrometres (`1 cm² = 10⁸ µm²`), rounded half-even by
    /// the recipe from quantized mm rings. Never parsed as float.
    pub area_um2: u128,
}

impl RawFace {
    fn has_any_unit(&self) -> bool {
        !self.stands.is_empty()
            || !self.parcels.is_empty()
            || !self.smzs.is_empty()
            || !self.soils.is_empty()
            || !self.roads.is_empty()
            || !self.ext_openings.is_empty()
    }
}

/// Floor each face's integer µm² area to integer cm² and distribute remaining cm² to the largest
/// fractional remainders, breaking ties by lower canonical `idx` (`B3D-WP-04-18`, `-23`).
///
/// Refuses `FFOREST-REF-130` (exit `8`), naming tile and producer, if `Σ area_um2` does not equal
/// `expected_cell_cm2 * 10⁸` exactly (no residual is ever spread) or if `areas_um2.len() > 4096`.
pub fn allocate_cell_areas_um2(
    cell: CellId,
    expected_cell_cm2: u64,
    areas_um2: &[u128],
    producer_label: &str,
) -> Result<Vec<u32>, Refusal> {
    if areas_um2.is_empty() || areas_um2.len() > 4096 {
        return Err(ref130(&format!("cell_face_count_{}", areas_um2.len())));
    }
    let expected_um2 = u128::from(expected_cell_cm2)
        .checked_mul(UM2_PER_CM2)
        .ok_or_else(|| ref130("expected_um2_overflow"))?;
    let mut sum_um2: u128 = 0;
    for &a in areas_um2 {
        sum_um2 = sum_um2
            .checked_add(a)
            .ok_or_else(|| ref130("cell_um2_overflow"))?;
    }
    if sum_um2 != expected_um2 {
        return Err(ref130_cell(cell, expected_um2, sum_um2, producer_label));
    }

    let mut floors = Vec::with_capacity(areas_um2.len());
    let mut remainders = Vec::with_capacity(areas_um2.len());
    let mut floor_sum: u64 = 0;
    for (idx, &a) in areas_um2.iter().enumerate() {
        let q = u32::try_from(a / UM2_PER_CM2).map_err(|_| ref130("face_cm2_overflow"))?;
        let r = a % UM2_PER_CM2;
        floors.push(q);
        remainders.push((idx, r));
        floor_sum = floor_sum
            .checked_add(u64::from(q))
            .ok_or_else(|| ref130("floor_sum_overflow"))?;
    }
    let rem_cm2 = expected_cell_cm2
        .checked_sub(floor_sum)
        .ok_or_else(|| ref130("floor_exceeds_cell"))?;
    let rem_count = usize::try_from(rem_cm2).map_err(|_| ref130("rem_count_overflow"))?;
    if rem_count > floors.len() {
        return Err(ref130("rem_count_exceeds_faces"));
    }
    // Largest remainder first; exact ties break by lowest canonical `idx`.
    remainders.sort_by_key(|&(idx, r)| (Reverse(r), idx));
    for &(idx, _) in remainders.iter().take(rem_count) {
        floors[idx] = floors[idx]
            .checked_add(1)
            .ok_or_else(|| ref130("face_cm2_bump_overflow"))?;
    }
    Ok(floors)
}

/// Exact integer libm-free ceiling of `1000 * 2 * (√3 / 4) * σ_z / Δ + ceil(r)`
/// (`B3D-WP-04-69`: `slope_err_permille` per tile).
///
/// Simplifies algebraically to `ceil(500 * √3 * σ_z / Δ) + jacobian_residual_permille_ceil`,
/// finding the smallest integer `k >= 0` with `(k * Δ)² >= 3 * (500 * σ_z)²`.
pub fn compute_slope_err_permille(
    vertical_rmse_mm: u32,
    spacing_mm: u32,
    jacobian_residual_permille_ceil: u16,
) -> Result<u16, Refusal> {
    if spacing_mm == 0 {
        return Err(ref218("metric.zero_spacing_mm"));
    }
    let sz = u128::from(vertical_rmse_mm);
    let delta = u128::from(spacing_mm);
    let rhs = 3u128
        .checked_mul(500 * sz)
        .and_then(|v| v.checked_mul(500 * sz))
        .ok_or_else(|| ref218("metric.slope_err_overflow"))?;
    let k = if rhs == 0 {
        0u128
    } else {
        // Binary search for smallest k with (k * delta)^2 >= rhs.
        let mut lo = 0u128;
        let mut hi = (rhs.isqrt() / delta).saturating_add(2);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let lhs = mid
                .checked_mul(delta)
                .and_then(|v| v.checked_mul(v))
                .unwrap_or(u128::MAX);
            if lhs >= rhs {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo
    };
    let total = k
        .checked_add(u128::from(jacobian_residual_permille_ceil))
        .ok_or_else(|| ref218("metric.slope_err_u16_overflow"))?;
    u16::try_from(total).map_err(|_| ref218("metric.slope_err_u16_overflow"))
}

// ---------------------------------------------------------------------------
// Intermediate CSV suite parser (via `fforest-ingest::dialects::parse_rfc4180_csv`)
// ---------------------------------------------------------------------------

/// Per-tile metric & convergence observation parsed from optional `tile_metrics.csv`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TileMetricRow {
    pub tile: TileId,
    /// Grid north → true north convergence angle in `10⁻⁴` degrees.
    pub convergence_e4: i32,
    pub scale_anisotropy_ppm: u32,
    pub convergence_var_ddeg: u16,
    pub jacobian_residual_permille_ceil: u16,
}

/// Raw cell terrain observation parsed from `cell_terrain.csv`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RawCellTerrain {
    pub terrain: CellTerrain,
    pub subgrid_10m: bool,
}

/// Raw face-pair topology measurement parsed from `topology.csv`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawTopologyRow {
    pub a_face_tag: String,
    pub b_face_tag: String,
    pub shared_edge_mm: u64,
    pub corner_contact: bool,
    pub gap_mm: u64,
    pub grid_bearing_e4: i64,
}

/// Raw opening record parsed from `openings.csv`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawOpeningRow {
    pub is_external: bool,
    /// StandId (when `!is_external`) or ExternalOpeningId (when `is_external`).
    pub target_id: String,
    pub face_tags: Vec<String>,
    pub date_source: Option<DateSource>,
    pub kind: OpeningKind,
    pub evidence: Digest32,
}

/// Raw network edge row parsed from `network.csv`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawNetworkRow {
    pub edge: NetworkEdge,
    pub one_way: bool,
    pub source_id: String,
}

/// Raw ECOMAP07 subsection area row parsed from optional `eco.csv`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawEcoRow {
    pub stand: StandId,
    pub symbol: EcoUnitCode,
    pub area_cm2: u64,
}

/// Raw per-stand perimeter row parsed from optional `unit_shapes.csv`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawUnitShapeRow {
    pub unit_id: UnitId,
    pub perimeter_mm: u64,
}

/// Raw per-source CRS transform operation declaration parsed from optional `transforms.csv`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawTransformRow {
    pub source_id: String,
    pub from_crs: CrsCode,
    pub to_crs: CrsCode,
    pub from_def: Digest32,
    pub to_def: Digest32,
    pub axis_swap: bool,
    pub steps: Vec<TransformStep>,
    pub registry: Digest32,
}

/// Complete set of raw CSV byte payloads produced by the oracle recipe (`B3D-WP-04-18`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OracleCsvBundle {
    pub faces_csv: Vec<u8>,
    pub cell_terrain_csv: Option<Vec<u8>>,
    pub topology_csv: Option<Vec<u8>>,
    pub openings_csv: Option<Vec<u8>>,
    pub network_csv: Option<Vec<u8>>,
    pub eco_csv: Option<Vec<u8>>,
    pub unit_access_csv: Option<Vec<u8>>,
    pub market_attach_csv: Option<Vec<u8>>,
    pub node_cells_csv: Option<Vec<u8>>,
    pub unit_shapes_csv: Option<Vec<u8>>,
    pub tile_metrics_csv: Option<Vec<u8>>,
    pub transforms_csv: Option<Vec<u8>>,
    /// Features dropped during upstream preprocessing (e.g. `< 5`-pixel patches under `BET-LB-1`).
    pub features_dropped_upstream: u64,
}

impl OracleCsvBundle {
    /// Load `faces.csv` (required) and optional sibling canonical CSVs from `dir`.
    pub fn load_from_dir(dir: &Path) -> Result<Self, Refusal> {
        let read_opt = |name: &str| -> Result<Option<Vec<u8>>, Refusal> {
            let p = dir.join(name);
            if !p.exists() {
                return Ok(None);
            }
            fs::read(&p)
                .map(Some)
                .map_err(|_| ref218(&format!("csv.read_failed.{}", loc_seg(name))))
        };
        let faces_csv = read_opt("faces.csv")?
            .ok_or_else(|| ref218("csv.missing.faces_csv"))?;
        Ok(Self {
            faces_csv,
            cell_terrain_csv: read_opt("cell_terrain.csv")?,
            topology_csv: read_opt("topology.csv")?,
            openings_csv: read_opt("openings.csv")?,
            network_csv: read_opt("network.csv")?,
            eco_csv: read_opt("eco.csv")?,
            unit_access_csv: read_opt("unit_access.csv")?,
            market_attach_csv: read_opt("market_attach.csv")?,
            node_cells_csv: read_opt("node_cells.csv")?,
            unit_shapes_csv: read_opt("unit_shapes.csv")?,
            tile_metrics_csv: read_opt("tile_metrics.csv")?,
            transforms_csv: read_opt("transforms.csv")?,
            features_dropped_upstream: 0,
        })
    }

    /// Deterministic, data-row-order-invariant BLAKE3 digest over every present CSV payload in
    /// fixed filename order (sorts parsed RFC 4180 body rows lexicographically while preserving
    /// duplicates, so shuffling intermediate CSV row order yields the exact same digest and
    /// `LandbaseId`; `BD-130` `oracle_convert_deterministic`).
    pub fn intermediates_digest(&self) -> Digest32 {
        let mut buf = Vec::new();
        let pairs: [(&str, Option<&[u8]>); 12] = [
            ("cell_terrain.csv", self.cell_terrain_csv.as_deref()),
            ("eco.csv", self.eco_csv.as_deref()),
            ("faces.csv", Some(self.faces_csv.as_slice())),
            ("market_attach.csv", self.market_attach_csv.as_deref()),
            ("network.csv", self.network_csv.as_deref()),
            ("node_cells.csv", self.node_cells_csv.as_deref()),
            ("openings.csv", self.openings_csv.as_deref()),
            ("tile_metrics.csv", self.tile_metrics_csv.as_deref()),
            ("topology.csv", self.topology_csv.as_deref()),
            ("transforms.csv", self.transforms_csv.as_deref()),
            ("unit_access.csv", self.unit_access_csv.as_deref()),
            ("unit_shapes.csv", self.unit_shapes_csv.as_deref()),
        ];
        for (name, bytes) in pairs {
            if let Some(b) = bytes {
                buf.extend_from_slice(&(name.len() as u64).to_le_bytes());
                buf.extend_from_slice(name.as_bytes());
                if let Ok((hdr, mut rows)) = parse_rfc4180_csv(b) {
                    buf.push(1);
                    rows.sort();
                    buf.extend_from_slice(&(hdr.len() as u64).to_le_bytes());
                    for col in &hdr {
                        buf.extend_from_slice(&(col.len() as u64).to_le_bytes());
                        buf.extend_from_slice(col.as_bytes());
                    }
                    buf.extend_from_slice(&(rows.len() as u64).to_le_bytes());
                    for row in &rows {
                        buf.extend_from_slice(&(row.len() as u64).to_le_bytes());
                        for cell in row {
                            buf.extend_from_slice(&(cell.len() as u64).to_le_bytes());
                            buf.extend_from_slice(cell.as_bytes());
                        }
                    }
                } else {
                    buf.push(0);
                    buf.extend_from_slice(&(b.len() as u64).to_le_bytes());
                    buf.extend_from_slice(b);
                }
            }
        }
        Digest32::derive("FMT-ORACLE-1/landbase-intermediates", &buf)
    }
}

fn require_header(file: &str, hdr: &[String], expected: &[&str]) -> Result<(), Refusal> {
    if hdr.len() != expected.len() || hdr.iter().zip(expected).any(|(a, b)| a != b) {
        return Err(ref218(&format!("csv.bad_header.{}", loc_seg(file))));
    }
    Ok(())
}

fn parse_strict_uint_str(raw: &str, ctx: &str) -> Result<u128, Refusal> {
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ref218(&format!("csv.non_integer.{ctx}")));
    }
    raw.parse::<u128>()
        .map_err(|_| ref218(&format!("csv.int_overflow.{ctx}")))
}

fn parse_strict_i64(raw: &str, ctx: &str) -> Result<i64, Refusal> {
    let digits = raw.strip_prefix('-').unwrap_or(raw);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ref218(&format!("csv.non_integer.{ctx}")));
    }
    raw.parse::<i64>()
        .map_err(|_| ref218(&format!("csv.int_overflow.{ctx}")))
}

fn parse_strict_i128(raw: &str, ctx: &str) -> Result<i128, Refusal> {
    let digits = raw.strip_prefix('-').unwrap_or(raw);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ref218(&format!("csv.non_integer.{ctx}")));
    }
    raw.parse::<i128>()
        .map_err(|_| ref218(&format!("csv.int_overflow.{ctx}")))
}

fn parse_strict_bool(raw: &str, ctx: &str) -> Result<bool, Refusal> {
    match raw {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(ref218(&format!("csv.invalid_bool.{ctx}"))),
    }
}

fn parse_cell(cols: &[String], offset: usize, tile_cells: u32, ctx: &str) -> Result<CellId, Refusal> {
    let ty = i32::try_from(parse_strict_i64(&cols[offset], ctx)?)
        .map_err(|_| ref218(&format!("csv.tile_y.{ctx}")))?;
    let tx = i32::try_from(parse_strict_i64(&cols[offset + 1], ctx)?)
        .map_err(|_| ref218(&format!("csv.tile_x.{ctx}")))?;
    if !(-32767..=32767).contains(&ty) || !(-32767..=32767).contains(&tx) {
        return Err(ref218(&format!("csv.tile_range.{ctx}")));
    }
    let row = u16::try_from(parse_strict_uint_str(&cols[offset + 2], ctx)?)
        .map_err(|_| ref218(&format!("csv.row.{ctx}")))?;
    let col = u16::try_from(parse_strict_uint_str(&cols[offset + 3], ctx)?)
        .map_err(|_| ref218(&format!("csv.col.{ctx}")))?;
    if u32::from(row) >= tile_cells || u32::from(col) >= tile_cells {
        return Err(ref218(&format!("csv.cell_oob.{ctx}")));
    }
    Ok(CellId {
        tile: TileId { y: ty, x: tx },
        row,
        col,
    })
}

fn split_set<T, E>(
    raw: &str,
    ctor: impl Fn(&str) -> Result<T, E>,
    key_fn: impl Fn(&T) -> &[u8],
    ctx: &str,
) -> Result<Vec<T>, Refusal> {
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for part in raw.split('|') {
        if part.is_empty() {
            return Err(ref218(&format!("csv.empty_slot_member.{ctx}")));
        }
        let item = ctor(part).map_err(|_| ref218(&format!("csv.invalid_slot_id.{ctx}")))?;
        out.push(item);
    }
    out.sort_by(|a, b| key_fn(a).cmp(key_fn(b)));
    for pair in out.windows(2) {
        if key_fn(&pair[0]) == key_fn(&pair[1]) {
            return Err(ref218(&format!("csv.duplicate_slot_member.{ctx}")));
        }
    }
    Ok(out)
}

fn parse_digest32_hex(raw: &str, ctx: &str) -> Result<Digest32, Refusal> {
    if !is_lower_hex64(raw) {
        return Err(ref218(&format!("csv.invalid_hex.{ctx}")));
    }
    Digest32::from_hex_full(raw).map_err(|_| ref218(&format!("csv.invalid_digest.{ctx}")))
}

fn parse_faces_csv(bytes: &[u8], tile_cells: u32) -> Result<Vec<RawFace>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header(
        "faces.csv",
        &hdr,
        &[
            "tile_y",
            "tile_x",
            "row",
            "col",
            "face_tag",
            "min_y_mm",
            "min_x_mm",
            "signed_area_mm2",
            "vertex_count",
            "stands",
            "parcels",
            "smzs",
            "soils",
            "roads",
            "ext_openings",
            "area_um2",
        ],
    )?;
    let mut out = Vec::with_capacity(rows.len());
    let mut seen_tags = BTreeSet::new();
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("faces_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let cell = parse_cell(r, 0, tile_cells, &ctx)?;
        let face_tag = r[4].clone();
        if face_tag.is_empty() || !seen_tags.insert(face_tag.clone()) {
            return Err(ref218(&format!("csv.bad_face_tag.{ctx}")));
        }
        let order_key = FaceOrderKey {
            min_vertex_y_mm: parse_strict_i64(&r[5], &ctx)?,
            min_vertex_x_mm: parse_strict_i64(&r[6], &ctx)?,
            signed_area_mm2: parse_strict_i128(&r[7], &ctx)?,
            vertex_count: u32::try_from(parse_strict_uint_str(&r[8], &ctx)?)
                .map_err(|_| ref218(&format!("csv.vertex_count.{ctx}")))?,
        };
        let stands = split_set(&r[9], |s| StandId::new(s), |s| s.as_str().as_bytes(), &ctx)?;
        let parcels = split_set(&r[10], |s| ParcelId::new(s), |s| s.as_str().as_bytes(), &ctx)?;
        let smzs = split_set(&r[11], |s| SmzId::new(s), |s| s.as_str().as_bytes(), &ctx)?;
        let soils = split_set(
            &r[12],
            |s| SoilComponentId::new(s),
            |s| s.as_str().as_bytes(),
            &ctx,
        )?;
        let roads = split_set(&r[13], |s| EdgeId::new(s), |s| s.as_str().as_bytes(), &ctx)?;
        let ext_openings = split_set(
            &r[14],
            |s| ExternalOpeningId::new(s),
            |s| s.as_str().as_bytes(),
            &ctx,
        )?;
        // Strictly integer µm² — rejects floats ('.', 'e', 'E') and negatives.
        let area_um2 = parse_strict_uint_str(&r[15], &format!("{ctx}_area_um2"))?;
        out.push(RawFace {
            cell,
            face_tag,
            order_key,
            stands,
            parcels,
            smzs,
            soils,
            roads,
            ext_openings,
            area_um2,
        });
    }
    Ok(out)
}

fn parse_cell_terrain_csv(bytes: &[u8], tile_cells: u32) -> Result<Vec<RawCellTerrain>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header(
        "cell_terrain.csv",
        &hdr,
        &[
            "tile_y",
            "tile_x",
            "row",
            "col",
            "elev_dm",
            "slope_permille",
            "aspect_ddeg",
            "subgrid_10m",
        ],
    )?;
    let mut out = Vec::with_capacity(rows.len());
    let mut seen = BTreeSet::new();
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("terrain_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let cell = parse_cell(r, 0, tile_cells, &ctx)?;
        if !seen.insert(cell) {
            return Err(ref218(&format!("csv.duplicate_cell.{ctx}")));
        }
        let elev_dm = i32::try_from(parse_strict_i64(&r[4], &ctx)?)
            .map_err(|_| ref218(&format!("csv.elev_dm.{ctx}")))?;
        let slope_permille = u16::try_from(parse_strict_uint_str(&r[5], &ctx)?)
            .map_err(|_| ref218(&format!("csv.slope.{ctx}")))?;
        let aspect_ddeg = if r[6].is_empty() {
            None
        } else {
            Some(
                u16::try_from(parse_strict_uint_str(&r[6], &ctx)?)
                    .map_err(|_| ref218(&format!("csv.aspect.{ctx}")))?,
            )
        };
        let subgrid_10m = parse_strict_bool(&r[7], &ctx)?;
        let terrain = CellTerrain::new(cell, elev_dm, slope_permille, aspect_ddeg)
            .map_err(|_| ref130(&format!("invalid_cell_terrain_{ctx}")))?;
        out.push(RawCellTerrain {
            terrain,
            subgrid_10m,
        });
    }
    Ok(out)
}

fn parse_topology_csv(bytes: &[u8]) -> Result<Vec<RawTopologyRow>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header(
        "topology.csv",
        &hdr,
        &[
            "a_face_tag",
            "b_face_tag",
            "shared_edge_mm",
            "corner_contact",
            "gap_mm",
            "grid_bearing_e4",
        ],
    )?;
    let mut out = Vec::with_capacity(rows.len());
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("topo_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        if r[0].is_empty() || r[1].is_empty() || r[0] == r[1] {
            return Err(ref130(&format!("bad_face_pair_{ctx}")));
        }
        out.push(RawTopologyRow {
            a_face_tag: r[0].clone(),
            b_face_tag: r[1].clone(),
            shared_edge_mm: u64::try_from(parse_strict_uint_str(&r[2], &ctx)?)
                .map_err(|_| ref218(&format!("csv.shared_edge.{ctx}")))?,
            corner_contact: parse_strict_bool(&r[3], &ctx)?,
            gap_mm: u64::try_from(parse_strict_uint_str(&r[4], &ctx)?)
                .map_err(|_| ref218(&format!("csv.gap.{ctx}")))?,
            grid_bearing_e4: parse_strict_i64(&r[5], &ctx)?,
        });
    }
    Ok(out)
}

fn parse_opening_kind(raw: &str, ctx: &str) -> Result<OpeningKind, Refusal> {
    if let Some(agent_raw) = raw.strip_prefix("NaturalDisturbance:") {
        if agent_raw.is_empty() || agent_raw.trim() != agent_raw {
            return Err(ref218(&format!("csv.invalid_agent.{ctx}")));
        }
        return Ok(OpeningKind::NaturalDisturbance {
            agent: AgentCode(agent_raw.to_owned()),
        });
    }
    match raw {
        "VerifiedClearcut" => Ok(OpeningKind::VerifiedClearcut),
        "VerifiedPartialCut" => Ok(OpeningKind::VerifiedPartialCut),
        "VerifiedSalvage" => Ok(OpeningKind::VerifiedSalvage),
        "LcmsFastLossInferred" => Ok(OpeningKind::LcmsFastLossInferred),
        "LandfireDisturbanceInferred" => Ok(OpeningKind::LandfireDisturbanceInferred),
        _ => Err(ref218(&format!("csv.invalid_opening_kind.{ctx}"))),
    }
}

fn parse_openings_csv(bytes: &[u8]) -> Result<Vec<RawOpeningRow>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header(
        "openings.csv",
        &hdr,
        &[
            "scope",
            "target_id",
            "face_tags",
            "date_source",
            "date_value",
            "kind",
            "evidence_hex",
        ],
    )?;
    let mut out = Vec::with_capacity(rows.len());
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("openings_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let is_external = match r[0].as_str() {
            "stand" => false,
            "external" => true,
            _ => return Err(ref218(&format!("csv.invalid_scope.{ctx}"))),
        };
        if r[1].is_empty() || r[2].is_empty() {
            return Err(ref218(&format!("csv.empty_target_or_faces.{ctx}")));
        }
        let mut face_tags: Vec<String> = r[2].split('|').map(str::to_owned).collect();
        if face_tags.iter().any(String::is_empty) {
            return Err(ref218(&format!("csv.empty_face_tag.{ctx}")));
        }
        face_tags.sort();
        face_tags.dedup();
        let date_source = match r[3].as_str() {
            "unknown" => None,
            "lcms_year" => {
                let y = i32::try_from(parse_strict_i64(&r[4], &ctx)?)
                    .map_err(|_| ref218(&format!("csv.lcms_year.{ctx}")))?;
                Some(DateSource::LcmsYear(y))
            }
            "landfire_fy" => {
                let y = i32::try_from(parse_strict_i64(&r[4], &ctx)?)
                    .map_err(|_| ref218(&format!("csv.lf_year.{ctx}")))?;
                Some(DateSource::LandfireFiscalYear(y))
            }
            "owner_date" => {
                let parts: Vec<&str> = r[4].split('-').collect();
                if parts.len() != 3 {
                    return Err(ref218(&format!("csv.owner_date.{ctx}")));
                }
                let year = i32::try_from(parse_strict_i64(parts[0], &ctx)?)
                    .map_err(|_| ref218(&format!("csv.owner_year.{ctx}")))?;
                let month = u8::try_from(parse_strict_uint_str(parts[1], &ctx)?)
                    .map_err(|_| ref218(&format!("csv.owner_month.{ctx}")))?;
                let day = u8::try_from(parse_strict_uint_str(parts[2], &ctx)?)
                    .map_err(|_| ref218(&format!("csv.owner_day.{ctx}")))?;
                Some(DateSource::OwnerDate { year, month, day })
            }
            _ => return Err(ref218(&format!("csv.invalid_date_source.{ctx}"))),
        };
        let kind = parse_opening_kind(&r[5], &ctx)?;
        let evidence = parse_digest32_hex(&r[6], &ctx)?;
        out.push(RawOpeningRow {
            is_external,
            target_id: r[1].clone(),
            face_tags,
            date_source,
            kind,
            evidence,
        });
    }
    Ok(out)
}

fn parse_distance_basis(raw: &str, ctx: &str) -> Result<DistanceBasis, Refusal> {
    if let Some(ppm_str) = raw.strip_prefix("ProjectedGrid:") {
        let max_scale_err_ppm = u32::try_from(parse_strict_uint_str(ppm_str, ctx)?)
            .map_err(|_| ref218(&format!("csv.invalid_distance_basis_ppm.{ctx}")))?;
        return Ok(DistanceBasis::ProjectedGrid { max_scale_err_ppm });
    }
    match raw {
        "GeodesicEllipsoid" => Ok(DistanceBasis::GeodesicEllipsoid),
        "LocalTangentGround" => Ok(DistanceBasis::LocalTangentGround),
        _ => Err(ref218(&format!("csv.invalid_distance_basis.{ctx}"))),
    }
}

fn parse_network_csv(bytes: &[u8]) -> Result<Vec<RawNetworkRow>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header(
        "network.csv",
        &hdr,
        &[
            "edge_id",
            "from_node",
            "to_node",
            "length_mm",
            "distance_basis",
            "class",
            "grade_permille",
            "season",
            "one_way",
            "source_id",
        ],
    )?;
    let mut out = Vec::with_capacity(rows.len());
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("net_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let id = EdgeId::new(&r[0]).map_err(|_| ref130(&format!("edge_id_{ctx}")))?;
        let from = NodeId::new(&r[1]).map_err(|_| ref130(&format!("from_node_{ctx}")))?;
        let to = NodeId::new(&r[2]).map_err(|_| ref130(&format!("to_node_{ctx}")))?;
        let length_mm = u64::try_from(parse_strict_uint_str(&r[3], &ctx)?)
            .map_err(|_| ref130(&format!("length_mm_{ctx}")))?;
        let distance_basis = parse_distance_basis(&r[4], &ctx)?;
        let class =
            RoadClass::from_str(&r[5]).map_err(|_| ref130(&format!("road_class_{ctx}")))?;
        let grade_permille = i16::try_from(parse_strict_i64(&r[6], &ctx)?)
            .map_err(|_| ref130(&format!("grade_{ctx}")))?;
        let season_raw = u16::try_from(parse_strict_uint_str(&r[7], &ctx)?)
            .map_err(|_| ref130(&format!("season_{ctx}")))?;
        let season = SeasonMask(season_raw);
        if !season.is_valid() {
            return Err(ref130(&format!("season_bits_{ctx}")));
        }
        let one_way = parse_strict_bool(&r[8], &ctx)?;
        if r[9].is_empty() {
            return Err(ref218(&format!("csv.empty_source_id.{ctx}")));
        }
        out.push(RawNetworkRow {
            edge: NetworkEdge {
                id,
                from,
                to,
                length_mm,
                distance_basis,
                class,
                grade_permille,
                season,
            },
            one_way,
            source_id: r[9].clone(),
        });
    }
    Ok(out)
}

fn parse_eco_csv(bytes: &[u8]) -> Result<Vec<RawEcoRow>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header("eco.csv", &hdr, &["stand_id", "eco_symbol", "area_cm2"])?;
    let mut out = Vec::with_capacity(rows.len());
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("eco_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let stand = StandId::new(&r[0]).map_err(|_| ref218(&format!("csv.stand.{ctx}")))?;
        if r[1].is_empty() {
            return Err(ref218(&format!("csv.eco_symbol.{ctx}")));
        }
        let symbol = EcoUnitCode(r[1].clone());
        let area_cm2 = u64::try_from(parse_strict_uint_str(&r[2], &ctx)?)
            .map_err(|_| ref218(&format!("csv.area_cm2.{ctx}")))?;
        out.push(RawEcoRow {
            stand,
            symbol,
            area_cm2,
        });
    }
    Ok(out)
}

fn parse_unit_access_csv(bytes: &[u8]) -> Result<Vec<UnitAccess>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header("unit_access.csv", &hdr, &["unit_id", "node_id"])?;
    let mut out = Vec::with_capacity(rows.len());
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("uacc_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let uid = u32::try_from(parse_strict_uint_str(&r[0], &ctx)?)
            .map_err(|_| ref218(&format!("csv.unit_id.{ctx}")))?;
        let node = NodeId::new(&r[1]).map_err(|_| ref218(&format!("csv.node_id.{ctx}")))?;
        out.push(UnitAccess {
            unit: UnitId(uid),
            node,
        });
    }
    Ok(out)
}

fn parse_market_attach_csv(bytes: &[u8]) -> Result<Vec<MarketAttach>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header("market_attach.csv", &hdr, &["market_id", "node_id"])?;
    let mut out = Vec::with_capacity(rows.len());
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("matt_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let node = MarketNodeId::new(&r[0]).map_err(|_| ref218(&format!("csv.market.{ctx}")))?;
        let at = NodeId::new(&r[1]).map_err(|_| ref218(&format!("csv.node_id.{ctx}")))?;
        out.push(MarketAttach { node, at });
    }
    Ok(out)
}

fn parse_node_cells_csv(bytes: &[u8], tile_cells: u32) -> Result<Vec<NodeCell>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header(
        "node_cells.csv",
        &hdr,
        &["node_id", "tile_y", "tile_x", "row", "col"],
    )?;
    let mut out = Vec::with_capacity(rows.len());
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("nc_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let node = NodeId::new(&r[0]).map_err(|_| ref218(&format!("csv.node.{ctx}")))?;
        let cell = parse_cell(r, 1, tile_cells, &ctx)?;
        out.push(NodeCell { node, cell });
    }
    Ok(out)
}

fn parse_unit_shapes_csv(bytes: &[u8]) -> Result<Vec<RawUnitShapeRow>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header("unit_shapes.csv", &hdr, &["unit_id", "perimeter_mm"])?;
    let mut out = Vec::with_capacity(rows.len());
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("shape_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let uid = u32::try_from(parse_strict_uint_str(&r[0], &ctx)?)
            .map_err(|_| ref218(&format!("csv.unit_id.{ctx}")))?;
        let perimeter_mm = u64::try_from(parse_strict_uint_str(&r[1], &ctx)?)
            .map_err(|_| ref218(&format!("csv.perim.{ctx}")))?;
        out.push(RawUnitShapeRow {
            unit_id: UnitId(uid),
            perimeter_mm,
        });
    }
    Ok(out)
}

fn parse_tile_metrics_csv(bytes: &[u8]) -> Result<Vec<TileMetricRow>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header(
        "tile_metrics.csv",
        &hdr,
        &[
            "tile_y",
            "tile_x",
            "convergence_e4",
            "scale_anisotropy_ppm",
            "convergence_var_ddeg",
            "jacobian_res_permille",
        ],
    )?;
    let mut out = Vec::with_capacity(rows.len());
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("tmetric_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let ty = i32::try_from(parse_strict_i64(&r[0], &ctx)?)
            .map_err(|_| ref218(&format!("csv.tile_y.{ctx}")))?;
        let tx = i32::try_from(parse_strict_i64(&r[1], &ctx)?)
            .map_err(|_| ref218(&format!("csv.tile_x.{ctx}")))?;
        let convergence_e4 = i32::try_from(parse_strict_i64(&r[2], &ctx)?)
            .map_err(|_| ref218(&format!("csv.conv.{ctx}")))?;
        let scale_anisotropy_ppm = u32::try_from(parse_strict_uint_str(&r[3], &ctx)?)
            .map_err(|_| ref218(&format!("csv.aniso.{ctx}")))?;
        let convergence_var_ddeg = u16::try_from(parse_strict_uint_str(&r[4], &ctx)?)
            .map_err(|_| ref218(&format!("csv.conv_var.{ctx}")))?;
        let jacobian_residual_permille_ceil = u16::try_from(parse_strict_uint_str(&r[5], &ctx)?)
            .map_err(|_| ref218(&format!("csv.jac_res.{ctx}")))?;
        out.push(TileMetricRow {
            tile: TileId { y: ty, x: tx },
            convergence_e4,
            scale_anisotropy_ppm,
            convergence_var_ddeg,
            jacobian_residual_permille_ceil,
        });
    }
    Ok(out)
}

fn parse_transforms_csv(bytes: &[u8]) -> Result<Vec<RawTransformRow>, Refusal> {
    let (hdr, rows) = parse_rfc4180_csv(bytes)?;
    require_header(
        "transforms.csv",
        &hdr,
        &[
            "source_id",
            "from_crs",
            "to_crs",
            "from_def_hex",
            "to_def_hex",
            "axis_swap",
            "steps",
            "registry_hex",
        ],
    )?;
    let mut out = Vec::with_capacity(rows.len());
    for (r_idx, r) in rows.iter().enumerate() {
        let ctx = format!("xform_r{r_idx}");
        if r.len() != hdr.len() {
            return Err(ref218(&format!("csv.width.{ctx}")));
        }
        let mut steps = Vec::new();
        if !r[6].is_empty() {
            for entry in r[6].split(';') {
                let parts: Vec<&str> = entry.split('|').collect();
                if parts.len() != 3 || parts[0].is_empty() {
                    return Err(ref218(&format!("csv.bad_step.{ctx}")));
                }
                let direction = match parts[1] {
                    "Forward" => Direction::Forward,
                    "Inverse" => Direction::Inverse,
                    _ => return Err(ref218(&format!("csv.bad_step_dir.{ctx}"))),
                };
                let accuracy_mm = if parts[2].is_empty() {
                    None
                } else {
                    Some(
                        u64::try_from(parse_strict_uint_str(parts[2], &ctx)?)
                            .map_err(|_| ref218(&format!("csv.bad_step_acc.{ctx}")))?,
                    )
                };
                steps.push(TransformStep {
                    operation: parts[0].to_owned(),
                    direction,
                    accuracy_mm,
                });
            }
        }
        out.push(RawTransformRow {
            source_id: r[0].clone(),
            from_crs: CrsCode(r[1].clone()),
            to_crs: CrsCode(r[2].clone()),
            from_def: parse_digest32_hex(&r[3], &ctx)?,
            to_def: parse_digest32_hex(&r[4], &ctx)?,
            axis_swap: parse_strict_bool(&r[5], &ctx)?,
            steps,
            registry: parse_digest32_hex(&r[7], &ctx)?,
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Conversion context, result, and shared-derivation converter
// ---------------------------------------------------------------------------

/// Caller-supplied metadata for converting oracle CSV intermediates into a sealed `FMT-LB-1`
/// artifact and its companion `FMT-ORACLE-1` run receipt (`B3D-WP-04-42`, `-61`, `-64`).
#[derive(Clone, Debug)]
pub struct OracleConvertContext {
    /// Exact raw bytes of the `FMT-LBSRC-1` file (digested into `FMT-ORACLE-1` `inputs`).
    pub lbsrc_bytes: Vec<u8>,
    /// Pinned GDAL/OGR version string (from verified `FF-ORA-GDAL` pin).
    pub gdal_version: String,
    /// Pinned GDAL/OGR binary SHA-256 (from verified `FF-ORA-GDAL` pin).
    pub gdal_sha256: Sha256,
    /// Digest of the oracle preprocessing recipe (`RecipeConfig::digest`).
    pub recipe_digest: Digest32,
    /// Digest of the upstream `FMT-ORACLE-1` capture input snapshot (included in stage 2 inputs).
    pub capture_input_digest: Digest32,
    /// Map of `source_id -> FMT-CAS-1 root` of the admitted mirror source bytes (stage 1 inputs).
    pub source_cas_roots: BTreeMap<String, Digest32>,
    /// Optional explicit list of registered `FMT-CRS-1` codes (`None` → [`DEFAULT_REGISTERED_CRS`]).
    pub registered_crs: Option<Vec<String>>,
    /// Runner platform string recorded in `FMT-ORACLE-1` (never inside `FMT-LB-1` root!).
    pub platform: String,
    /// Exact command string recorded in `FMT-ORACLE-1`.
    pub command: String,
    /// Principal recorded as `captured_by` in `FMT-ORACLE-1`.
    pub captured_by: Principal,
    /// Optional reviewer recorded as `reviewed_by` in `FMT-ORACLE-1`.
    pub reviewed_by: Option<Principal>,
    /// Capture timestamp recorded in `FMT-ORACLE-1` (never inside `FMT-LB-1` root!).
    pub captured_at: ForestTime,
    /// `FMT-CORPUS-1` joined licence set recorded in `FMT-ORACLE-1`.
    pub licence: LicenceSet,
    /// Default `FMT-CRS-1` registry digest used when `transforms.csv` omits an already-in-CRS source.
    pub crs_registry_digest: Digest32,
}

/// Output of [`convert_oracle_csvs`]: sealed `FMT-LB-1` bytes + id (already verified through
/// `fforest_landbase::load`), exact 33-table digests, and the companion `FMT-ORACLE-1` run receipt.
#[derive(Clone, Debug)]
pub struct OracleConverted {
    pub sealed: Sealed,
    pub artifact: LandbaseArtifact,
    pub run_receipt: OracleCaptureRecord,
    pub run_receipt_p8: Vec<u8>,
    // The source description, binary pin and joined licences are not recoverable
    // from the sealed tables alone. Bind them to the conversion that checked them.
    capture_id: Digest32,
    pub intermediates_digest: Digest32,
    pub openings_post_horizon_dropped: u64,
}

type LayerDict<T> = (Vec<Vec<T>>, BTreeMap<Vec<Vec<u8>>, u32>);

fn build_layer_dict<T: Clone>(
    sets: impl Iterator<Item = Vec<T>>,
    key_fn: impl Fn(&T) -> &[u8],
) -> LayerDict<T> {
    let mut map: BTreeMap<Vec<Vec<u8>>, Vec<T>> = BTreeMap::new();
    for s in sets {
        if s.is_empty() {
            continue;
        }
        let k: Vec<Vec<u8>> = s.iter().map(|x| key_fn(x).to_vec()).collect();
        map.entry(k).or_insert(s);
    }
    let mut dict = Vec::with_capacity(map.len() + 1);
    dict.push(Vec::new()); // slot 0 = empty set (B3D-WP-04-22)
    let mut index = BTreeMap::new();
    index.insert(Vec::new(), 0u32);
    for (k, v) in map {
        let slot = dict.len() as u32;
        dict.push(v);
        index.insert(k, slot);
    }
    (dict, index)
}

fn sorted_source_inputs(
    lbsrc: &Lbsrc,
    corpus: &ValidationCorpusManifest,
) -> Result<Vec<(SourceInput, LbsrcSource)>, Refusal> {
    let mut pairs = Vec::with_capacity(lbsrc.sources.len());
    for src in &lbsrc.sources {
        let member = Lbsrc::corpus_member(corpus, &src.source_id)
            .ok_or_else(|| ref218(&format!("missing_corpus_member.{}", loc_seg(&src.source_id))))?;
        let si = SourceInput {
            source: source_ref_for(&src.source_id),
            sha256: src.sha256,
            tier: member.licence.clone(),
            vintage: src.vintage.clone(),
        };
        pairs.push((si, src.clone()));
    }
    // `FMT-LB-1` codec requires strictly sorted unique `manifest.inputs` (`BD-124`).
    pairs.sort_by(|(a, _), (b, _)| {
        (
            a.source.0.0,
            a.sha256.0,
            a.vintage.year,
            a.vintage.edition.as_str(),
        )
            .cmp(&(
                b.source.0.0,
                b.sha256.0,
                b.vintage.year,
                b.vintage.edition.as_str(),
            ))
    });
    Ok(pairs)
}

fn sorted_inputs_digest(inputs: &[SourceInput], lbsrc_bytes: &[u8]) -> Digest32 {
    let lbsrc_digest = Lbsrc::digest_bytes(lbsrc_bytes);
    let inputs_p8 = canonical::to_bytes(&inputs.to_vec())
        .expect("SourceInput vec is always canonically encodable");
    let mut buf = Vec::with_capacity(inputs_p8.len() + 40);
    buf.extend_from_slice(&(inputs_p8.len() as u64).to_le_bytes());
    buf.extend_from_slice(&inputs_p8);
    buf.extend_from_slice(&lbsrc_digest.0);
    Digest32::derive(ORACLE_INPUTS_DOMAIN, &buf)
}

/// Sentinel AOA stored on-wire inside oracle `AreaGis` (tag `1` = `Transferred`).
/// `fforest_landbase::load` fills `aoa_for_landbase(&expected)` on read (`B3D-WP-04-25`, `-101`).
fn placeholder_transferred_class() -> EvidenceClass {
    EvidenceClass::Transferred {
        aoa: AoaId(Digest32([0u8; 32])),
    }
}

/// Convert validated oracle CSV intermediates into a sealed `FMT-LB-1` artifact and its
/// `FMT-ORACLE-1` run receipt (`BD-130` Deliverable 5).
///
/// Steps performed:
/// 1. Validates `lbsrc` against `corpus` & `corpus_root` (`258`), MVC-0 no-lidar (`218`), and
///    registered CRS (`132`).
/// 2. Parses CSVs through `fforest-ingest::dialects::parse_rfc4180_csv` (zero float reads).
/// 3. Orders faces canonically (`B3D-WP-04-23`), applies exact integer µm² floor + largest-
///    remainder per cell (`INV-LB-1`, refusing `130` on any non-conserving cell), keeps disjoint
///    same-tuple faces distinct, stores sparse cells/tiles and `u64` `tile_sums` (`B3D-WP-04-22`).
/// 4. Computes integer `LocalMetricSpec` (`B3D-WP-04-69`); tiles over `[metric]` bounds stay
///    `Unknown(NoEvidence)` for terrain and topology.
/// 5. Invokes shared K0 derivations (`BD-126` `stand_site`/`unit_terrain`, `BD-127`
///    `default_units`/`validate_units`/`is_fragmented`/`adjacent_under`/`true_bearing_ddeg`/
///    `stand_footprints`/`try_opened_at_from`, `BD-128` `RoadNetwork::new`/`compile_routes` with
///    `oracle_lane = true`).
/// 6. Emits `knownness`, `areas` (`Transferred`, tag 1), `transforms` (`FMT-LB-1/transform`), and
///    exact 3 `receipts` rows `(1, "admit")`, `(2, "oracle_recipe")`, `(10, "seal")`.
/// 7. Encodes via `fforest_landbase::encode` (`BD-121`) and verifies via `fforest_landbase::load`
///    (`BD-122`) before returning.
pub fn convert_oracle_csvs(
    lbsrc: &Lbsrc,
    corpus: &ValidationCorpusManifest,
    corpus_root: &Digest32,
    bundle: &OracleCsvBundle,
    ctx: &OracleConvertContext,
) -> Result<OracleConverted, Refusal> {
    // 1. Admission, lidar, and CRS checks.
    lbsrc.validate_against_corpus(corpus, corpus_root)?;
    let reg_refs: Vec<&str> = match &ctx.registered_crs {
        Some(list) => list.iter().map(String::as_str).collect(),
        None => DEFAULT_REGISTERED_CRS.to_vec(),
    };
    validate_crs_code(&lbsrc.grid.crs, &reg_refs)?;
    if ctx.gdal_version.trim().is_empty() {
        return Err(ref218("empty_gdal_version"));
    }

    let producer = Producer::ExternalOracle {
        tool: ORACLE_TOOL_GDAL.to_owned(),
        version: ctx.gdal_version.clone(),
    };
    let producer_label = format!("oracle_{}", loc_seg(&ctx.gdal_version));

    // Expected integer cm² per cell (9,000,000 for 30 m × 30 m).
    let side_cm = u64::from(lbsrc.grid.cell_m) * 100;
    let expected_cell_cm2 = side_cm
        .checked_mul(side_cm)
        .ok_or_else(|| ref130("cell_area_overflow"))?;

    // 2. Parse CSVs via dialects RFC 4180 reader.
    let raw_faces = parse_faces_csv(&bundle.faces_csv, lbsrc.grid.tile_cells)?;
    let raw_terrain = match &bundle.cell_terrain_csv {
        Some(b) => parse_cell_terrain_csv(b, lbsrc.grid.tile_cells)?,
        None => Vec::new(),
    };
    let raw_topo = match &bundle.topology_csv {
        Some(b) => parse_topology_csv(b)?,
        None => Vec::new(),
    };
    let raw_openings = match &bundle.openings_csv {
        Some(b) => parse_openings_csv(b)?,
        None => Vec::new(),
    };
    let raw_net = match &bundle.network_csv {
        Some(b) => parse_network_csv(b)?,
        None => Vec::new(),
    };
    let raw_eco = match &bundle.eco_csv {
        Some(b) => parse_eco_csv(b)?,
        None => Vec::new(),
    };
    let raw_uacc = match &bundle.unit_access_csv {
        Some(b) => parse_unit_access_csv(b)?,
        None => Vec::new(),
    };
    let raw_matt = match &bundle.market_attach_csv {
        Some(b) => parse_market_attach_csv(b)?,
        None => Vec::new(),
    };
    let raw_nc = match &bundle.node_cells_csv {
        Some(b) => parse_node_cells_csv(b, lbsrc.grid.tile_cells)?,
        None => Vec::new(),
    };
    let raw_shapes = match &bundle.unit_shapes_csv {
        Some(b) => parse_unit_shapes_csv(b)?,
        None => Vec::new(),
    };
    let raw_tmetrics = match &bundle.tile_metrics_csv {
        Some(b) => parse_tile_metrics_csv(b)?,
        None => Vec::new(),
    };
    let raw_xforms = match &bundle.transforms_csv {
        Some(b) => parse_transforms_csv(b)?,
        None => Vec::new(),
    };

    // 3. Group faces by cell; check every cell's exact µm² conservation; keep only sparse cells
    //    having at least one face with a non-empty slot (`B3D-WP-04-22`).
    let mut by_cell: BTreeMap<CellId, Vec<RawFace>> = BTreeMap::new();
    for f in raw_faces {
        by_cell.entry(f.cell).or_default().push(f);
    }

    let mut stored_faces_ordered: Vec<(CellId, u16, u32, RawFace)> = Vec::new();
    let mut face_tag_to_id: BTreeMap<String, FaceId> = BTreeMap::new();
    let mut face_id_to_cell_idx: BTreeMap<FaceId, (CellId, u16)> = BTreeMap::new();
    let mut face_id_to_area: BTreeMap<FaceId, u32> = BTreeMap::new();
    let mut face_id_to_units: BTreeMap<FaceId, Vec<UnitRef>> = BTreeMap::new();

    for (cell, cell_faces) in by_cell {
        // Canonical in-cell order (`B3D-WP-04-23`), tie-breaking identical order keys by face_tag
        // so row shuffling is strictly invariant even for congruent disjoint faces.
        let mut sorted_items = cell_faces;
        sorted_items.sort_by(|a, b| a.order_key.cmp(&b.order_key).then_with(|| a.face_tag.cmp(&b.face_tag)));
        let keyed: Vec<(FaceOrderKey, usize)> = sorted_items
            .iter()
            .enumerate()
            .map(|(i, f)| (f.order_key, i))
            .collect();
        let order = canonical_face_order(&keyed);
        let ordered_faces: Vec<RawFace> = order
            .into_iter()
            .map(|pos| sorted_items[keyed[pos].1].clone())
            .collect();
        let areas_um2: Vec<u128> = ordered_faces.iter().map(|f| f.area_um2).collect();
        // Enforce exact conservation on EVERY reported cell, even all-no-data cells.
        let cm2s = allocate_cell_areas_um2(cell, expected_cell_cm2, &areas_um2, &producer_label)?;
        if !ordered_faces.iter().any(RawFace::has_any_unit) {
            continue; // sparse drop: cell has only no-data slot-0 faces
        }
        for (i, (face, area_cm2)) in ordered_faces.into_iter().zip(cm2s).enumerate() {
            let idx = u16::try_from(i).map_err(|_| ref130("face_idx_u16_overflow"))?;
            let fid = FaceId::new(cell, idx).map_err(|_| ref130("face_id_overflow"))?;
            let mut units_here = Vec::new();
            for s in &face.stands {
                units_here.push(UnitRef::Stand(s.clone()));
            }
            for p in &face.parcels {
                units_here.push(UnitRef::Parcel(p.clone()));
            }
            for z in &face.smzs {
                units_here.push(UnitRef::Smz(z.clone()));
            }
            for so in &face.soils {
                units_here.push(UnitRef::Soil(so.clone()));
            }
            for rd in &face.roads {
                units_here.push(UnitRef::Road(rd.clone()));
            }
            for eo in &face.ext_openings {
                units_here.push(UnitRef::ExternalOpening(eo.clone()));
            }
            face_tag_to_id.insert(face.face_tag.clone(), fid);
            face_id_to_cell_idx.insert(fid, (cell, idx));
            face_id_to_area.insert(fid, area_cm2);
            face_id_to_units.insert(fid, units_here);
            stored_faces_ordered.push((cell, idx, area_cm2, face));
        }
    }

    // Build per-layer lexicographic set dictionaries (slot 0 = empty).
    let (dict_stand, idx_stand) = build_layer_dict(
        stored_faces_ordered.iter().map(|(_, _, _, f)| f.stands.clone()),
        |s| s.as_str().as_bytes(),
    );
    let (dict_parcel, idx_parcel) = build_layer_dict(
        stored_faces_ordered.iter().map(|(_, _, _, f)| f.parcels.clone()),
        |s| s.as_str().as_bytes(),
    );
    let (dict_smz, idx_smz) = build_layer_dict(
        stored_faces_ordered.iter().map(|(_, _, _, f)| f.smzs.clone()),
        |s| s.as_str().as_bytes(),
    );
    let (dict_soil, idx_soil) = build_layer_dict(
        stored_faces_ordered.iter().map(|(_, _, _, f)| f.soils.clone()),
        |s| s.as_str().as_bytes(),
    );
    let (dict_road, idx_road) = build_layer_dict(
        stored_faces_ordered.iter().map(|(_, _, _, f)| f.roads.clone()),
        |s| s.as_str().as_bytes(),
    );
    let (dict_external_opening, idx_ext) = build_layer_dict(
        stored_faces_ordered
            .iter()
            .map(|(_, _, _, f)| f.ext_openings.clone()),
        |s| s.as_str().as_bytes(),
    );

    let mut atoms_by_tile: BTreeMap<TileId, Vec<CoverageAtom>> = BTreeMap::new();
    let mut flat_atoms = Vec::with_capacity(stored_faces_ordered.len());
    let mut cov_map: BTreeMap<(CellId, UnitRef), u64> = BTreeMap::new();
    let mut all_stands_set: BTreeSet<StandId> = BTreeSet::new();
    let mut all_parcels_set: BTreeSet<ParcelId> = BTreeSet::new();
    let mut all_smzs_set: BTreeSet<SmzId> = BTreeSet::new();

    for (cell, idx, area_cm2, f) in &stored_faces_ordered {
        let sk = |xs: &[StandId]| xs.iter().map(|x| x.as_str().as_bytes().to_vec()).collect::<Vec<_>>();
        let pk = |xs: &[ParcelId]| xs.iter().map(|x| x.as_str().as_bytes().to_vec()).collect::<Vec<_>>();
        let zk = |xs: &[SmzId]| xs.iter().map(|x| x.as_str().as_bytes().to_vec()).collect::<Vec<_>>();
        let ok = |xs: &[SoilComponentId]| xs.iter().map(|x| x.as_str().as_bytes().to_vec()).collect::<Vec<_>>();
        let rk = |xs: &[EdgeId]| xs.iter().map(|x| x.as_str().as_bytes().to_vec()).collect::<Vec<_>>();
        let ek = |xs: &[ExternalOpeningId]| xs.iter().map(|x| x.as_str().as_bytes().to_vec()).collect::<Vec<_>>();
        let slots = [
            idx_stand[&sk(&f.stands)],
            idx_parcel[&pk(&f.parcels)],
            idx_smz[&zk(&f.smzs)],
            idx_soil[&ok(&f.soils)],
            idx_road[&rk(&f.roads)],
            idx_ext[&ek(&f.ext_openings)],
        ];
        let atom = CoverageAtom {
            cell: *cell,
            idx: *idx,
            slots,
            area_cm2: *area_cm2,
        };
        atoms_by_tile.entry(cell.tile).or_default().push(atom);
        flat_atoms.push(atom);

        let a64 = u64::from(*area_cm2);
        for s in &f.stands {
            all_stands_set.insert(s.clone());
            *cov_map.entry((*cell, UnitRef::Stand(s.clone()))).or_default() += a64;
        }
        for p in &f.parcels {
            all_parcels_set.insert(p.clone());
            *cov_map.entry((*cell, UnitRef::Parcel(p.clone()))).or_default() += a64;
        }
        for z in &f.smzs {
            all_smzs_set.insert(z.clone());
            *cov_map.entry((*cell, UnitRef::Smz(z.clone()))).or_default() += a64;
        }
        for so in &f.soils {
            *cov_map.entry((*cell, UnitRef::Soil(so.clone()))).or_default() += a64;
        }
        for rd in &f.roads {
            *cov_map.entry((*cell, UnitRef::Road(rd.clone()))).or_default() += a64;
        }
        for eo in &f.ext_openings {
            *cov_map
                .entry((*cell, UnitRef::ExternalOpening(eo.clone())))
                .or_default() += a64;
        }
    }

    let mut atoms = Vec::with_capacity(atoms_by_tile.len());
    let mut tile_sums = Vec::with_capacity(atoms_by_tile.len());
    let mut stored_tiles = BTreeSet::new();
    for (tile, group) in atoms_by_tile {
        stored_tiles.insert(tile);
        let mut sum: u64 = 0;
        for a in &group {
            sum = sum
                .checked_add(u64::from(a.area_cm2))
                .ok_or_else(|| ref130("tile_sum_overflow"))?;
        }
        atoms.push(TileAtomGroup { tile, atoms: group });
        tile_sums.push(TileSumRow {
            tile,
            area_cm2: sum,
        });
    }

    let mut coverage = Vec::with_capacity(cov_map.len());
    let mut cov_by_unit: BTreeMap<UnitRef, Vec<Coverage>> = BTreeMap::new();
    let mut area_totals: BTreeMap<UnitRef, u64> = BTreeMap::new();
    for ((cell, unit), sum) in cov_map {
        if sum == 0 {
            continue;
        }
        let area_cm2 = u32::try_from(sum).map_err(|_| ref130("unit_cell_area_overflow"))?;
        let row = Coverage {
            cell,
            unit: unit.clone(),
            area_cm2,
        };
        coverage.push(row.clone());
        cov_by_unit.entry(unit.clone()).or_default().push(row);
        if matches!(unit, UnitRef::Stand(_) | UnitRef::Parcel(_)) {
            let tot = area_totals.entry(unit).or_default();
            *tot = tot
                .checked_add(sum)
                .ok_or_else(|| ref130("unit_total_overflow"))?;
        }
    }

    // 4. `areas` table (Stand + Parcel, Transferred tag 1, `area_bound` from projection_ppm).
    let proj_ppm = lbsrc.tolerances[2];
    let mut areas = Vec::with_capacity(area_totals.len());
    for (unit, total_cm2) in &area_totals {
        let area_qty = ExactQty::new(i128::from(*total_cm2), 4, UNIT_SQUARE_METRE);
        let bound_qty = area_bound(&area_qty, proj_ppm);
        areas.push(AreaRow {
            unit: unit.clone(),
            area: AreaGis {
                area: area_qty,
                bound: bound_qty,
                class: placeholder_transferred_class(),
            },
        });
    }
    areas.sort_by(|a, b| a.unit.cmp(&b.unit));

    // 5. Compute tile LocalMetricSpec & convergence (`B3D-WP-04-69`).
    let spacing_mm = u32::from(lbsrc.grid.cell_m) * 1_000;
    let dem_sources: Vec<&LbsrcSource> = lbsrc
        .sources
        .iter()
        .filter(|s| s.role == LbsrcRole::Dem)
        .collect();
    let dem_rmse_opt: Option<u32> = if dem_sources.is_empty() {
        None
    } else if dem_sources.iter().all(|s| s.vertical_rmse_mm.is_some()) {
        dem_sources.iter().filter_map(|s| s.vertical_rmse_mm).max()
    } else {
        None // missing vertical_rmse_mm on any DEM → terrain stays Unknown (B3D-WP-04-69)
    };

    let tmetric_map: BTreeMap<TileId, TileMetricRow> =
        raw_tmetrics.into_iter().map(|r| (r.tile, r)).collect();
    let mut convergence: Vec<(TileId, i32)> = Vec::new();
    let mut over_metric_tiles: BTreeSet<TileId> = BTreeSet::new();
    let mut max_aniso: u32 = 0;
    let mut max_conv_var: u16 = 0;
    let mut max_slope_err: u16 = 0;

    let mut conv_tiles = stored_tiles.clone();
    for &t in tmetric_map.keys() {
        conv_tiles.insert(t);
    }
    for tile in conv_tiles {
        let tm = tmetric_map.get(&tile).copied().unwrap_or(TileMetricRow {
            tile,
            convergence_e4: 0,
            scale_anisotropy_ppm: 0,
            convergence_var_ddeg: 0,
            jacobian_residual_permille_ceil: 0,
        });
        convergence.push((tile, tm.convergence_e4));
        let tile_slope_err = match dem_rmse_opt {
            Some(rmse) => {
                compute_slope_err_permille(rmse, spacing_mm, tm.jacobian_residual_permille_ceil)?
            }
            None => 0,
        };
        max_aniso = max_aniso.max(tm.scale_anisotropy_ppm);
        max_conv_var = max_conv_var.max(tm.convergence_var_ddeg);
        max_slope_err = max_slope_err.max(tile_slope_err);
        if tm.scale_anisotropy_ppm > lbsrc.metric.max_scale_anisotropy_ppm
            || tm.convergence_var_ddeg > lbsrc.metric.max_tile_convergence_var_ddeg
            || tile_slope_err > lbsrc.metric.slope_err_permille
        {
            over_metric_tiles.insert(tile);
        }
    }
    let computed_metric = LocalMetricSpec {
        max_scale_anisotropy_ppm: max_aniso,
        max_tile_convergence_var_ddeg: max_conv_var,
        slope_err_permille: max_slope_err,
    };

    // 6. Sorted manifest inputs + CRS transform receipts (`B3D-WP-04-64`).
    let input_pairs = sorted_source_inputs(lbsrc, corpus)?;
    let xform_by_source: BTreeMap<String, RawTransformRow> = raw_xforms
        .into_iter()
        .map(|r| (r.source_id.clone(), r))
        .collect();
    let mut transforms = Vec::new();
    let mut transform_digests = Vec::new();
    for (si, lsrc) in &input_pairs {
        if !lsrc.role.is_geometry_bearing() {
            continue;
        }
        let rec = if let Some(xr) = xform_by_source.get(&lsrc.source_id) {
            validate_crs_code(&xr.from_crs, &reg_refs)?;
            validate_crs_code(&xr.to_crs, &reg_refs)?;
            if xr.to_crs != lbsrc.grid.crs {
                return Err(ref_at(REF_132, "oracle.transform.to_crs_mismatch"));
            }
            TransformReceipt {
                source: si.source,
                from: xr.from_crs.clone(),
                to: xr.to_crs.clone(),
                from_def: xr.from_def,
                to_def: xr.to_def,
                axis_swap: xr.axis_swap,
                steps: xr.steps.clone(),
                registry: xr.registry,
            }
        } else {
            // Already in manifest CRS → empty steps (`B3D-WP-04-64`).
            let def_digest = Digest32::derive("FMT-CRS-1/def", lbsrc.grid.crs.0.as_bytes());
            TransformReceipt {
                source: si.source,
                from: lbsrc.grid.crs.clone(),
                to: lbsrc.grid.crs.clone(),
                from_def: def_digest,
                to_def: def_digest,
                axis_swap: false,
                steps: Vec::new(),
                registry: ctx.crs_registry_digest,
            }
        };
        transform_digests.push(rec.digest());
        transforms.push(rec);
    }
    let manifest_inputs: Vec<SourceInput> = input_pairs.iter().map(|(si, _)| si.clone()).collect();

    let manifest = LandbaseManifest {
        crs: lbsrc.grid.crs.clone(),
        vertical_ref: lbsrc.grid.vertical_ref.clone(),
        metric: computed_metric,
        cell_m: lbsrc.grid.cell_m,
        tile_cells: lbsrc.grid.tile_cells,
        terrain_subgrid_m: lbsrc.grid.terrain_subgrid_m,
        convergence,
        inputs: manifest_inputs.clone(),
        producer,
        grid_origin_mm: lbsrc.grid.grid_origin_mm,
        transforms: transform_digests,
        tolerances: lbsrc.tolerances,
        horizon_start: lbsrc.horizon_start,
    };

    // 7. Terrain & StandSite via shared BD-126 pure K0 derivations.
    let mut cell_terrain_map: BTreeMap<CellId, CellTerrain> = BTreeMap::new();
    let mut subgrid_cells: BTreeSet<CellId> = BTreeSet::new();
    for rt in raw_terrain {
        if over_metric_tiles.contains(&rt.terrain.cell.tile) {
            continue;
        }
        cell_terrain_map.insert(rt.terrain.cell, rt.terrain);
        if rt.subgrid_10m {
            subgrid_cells.insert(rt.terrain.cell);
        }
    }
    let mut cell_terrain: Vec<CellTerrain> = cell_terrain_map.values().copied().collect();
    cell_terrain.sort_by_key(|c| c.cell);

    let mut eco_by_stand: BTreeMap<StandId, BTreeMap<String, u64>> = BTreeMap::new();
    for er in raw_eco {
        *eco_by_stand
            .entry(er.stand)
            .or_default()
            .entry(er.symbol.0)
            .or_default() += er.area_cm2;
    }

    let terrain_lookup = |c: &CellId| -> Option<CellTerrain> {
        if dem_rmse_opt.is_none() || over_metric_tiles.contains(&c.tile) {
            return None;
        }
        cell_terrain_map.get(c).copied()
    };
    let subgrid_lookup = |c: &CellId| -> bool { subgrid_cells.contains(c) };

    let mut unit_terrain_rows: Vec<UnitTerrain> = Vec::new();
    let mut stand_site_rows: Vec<StandSite> = Vec::new();
    let mut terrain_known_units: BTreeSet<UnitRef> = BTreeSet::new();

    for (unit, cover) in &cov_by_unit {
        if !matches!(unit, UnitRef::Stand(_) | UnitRef::Smz(_)) {
            continue;
        }
        if let Some(ut) = unit_terrain(unit, cover, &terrain_lookup, &subgrid_lookup) {
            terrain_known_units.insert(unit.clone());
            unit_terrain_rows.push(ut);
        }
        if let UnitRef::Stand(sid) = unit {
            let subs: Vec<(EcoUnitCode, u64)> = eco_by_stand
                .get(sid)
                .map(|m| {
                    m.iter()
                        .map(|(sym, &area)| (EcoUnitCode(sym.clone()), area))
                        .collect()
                })
                .unwrap_or_default();
            if let Ok(ss) = stand_site(sid, cover, &terrain_lookup, &subs) {
                stand_site_rows.push(ss);
            }
        }
    }
    unit_terrain_rows.sort_by(|a, b| a.unit.cmp(&b.unit));
    stand_site_rows.sort_by(|a, b| a.stand.as_str().as_bytes().cmp(b.stand.as_str().as_bytes()));

    // 8. HarvestUnits, UnitFormation, UnitShape & per-Stand footprints via shared BD-127 helpers.
    let all_stands: Vec<StandId> = all_stands_set.iter().cloned().collect();
    let formed = default_units(&all_stands);
    let shape_map: BTreeMap<UnitId, u64> = raw_shapes
        .into_iter()
        .map(|r| (r.unit_id, r.perimeter_mm))
        .collect();
    let active_edition: Option<&TopologyEdition> = lbsrc.editions.first();
    let frag_bound = active_edition.map_or(50, |e| e.fragmented_bound);

    let mut harvest_units = Vec::with_capacity(formed.len());
    let mut unit_formation = Vec::with_capacity(formed.len());
    let mut unit_shape = Vec::new();
    for (idx, (stands, form)) in formed.into_iter().enumerate() {
        let uid = UnitId(u32::try_from(idx).map_err(|_| ref130("hu_id_overflow"))?);
        let mut total_cm2: u64 = 0;
        for s in &stands {
            let a = area_totals
                .get(&UnitRef::Stand(s.clone()))
                .copied()
                .unwrap_or(0);
            total_cm2 = total_cm2
                .checked_add(a)
                .ok_or_else(|| ref130("hu_area_overflow"))?;
        }
        let area_qty = ExactQty::new(i128::from(total_cm2), 4, UNIT_SQUARE_METRE);
        let bound_qty = area_bound(&area_qty, proj_ppm);
        harvest_units.push(HarvestUnit {
            id: uid,
            stands,
            area: AreaGis {
                area: area_qty,
                bound: bound_qty,
                class: placeholder_transferred_class(),
            },
        });
        unit_formation.push(UnitFormation {
            unit: uid,
            source: form,
        });
        if let Some(&perim) = shape_map.get(&uid) {
            unit_shape.push(UnitShape {
                unit: uid,
                perimeter_mm: perim,
                fragmented: is_fragmented(perim, total_cm2, frag_bound),
            });
        }
    }
    validate_units(&harvest_units, &unit_formation, &all_stands)
        .map_err(|_| ref130("validate_units_failed"))?;

    // Per-stand ExactFaces footprints (`B3D-WP-04-106`).
    let mut footprint_map: BTreeMap<(Digest32, u8, Digest32), FootprintRow> = BTreeMap::new();
    let insert_fp = |map: &mut BTreeMap<(Digest32, u8, Digest32), FootprintRow>, fp: FootprintRow| {
        let (tag, gd) = match fp.granularity {
            FootprintGranularity::ExactFaces { faces } => (0u8, faces),
            FootprintGranularity::ConservativeEnvelope {
                faces,
                area_slack_cm2: _,
            } => (1u8, faces),
        };
        map.entry((fp.atoms, tag, gd)).or_insert(fp);
    };
    for (_stand, fp) in stand_footprints(&flat_atoms, &dict_stand) {
        insert_fp(&mut footprint_map, fp);
    }

    // 9. Topology: FaceIncidence & Adjacency under `[[edition]]` (`BD-127`, `B3D-WP-04-39`).
    let mut face_incidence_map: BTreeMap<(FaceId, FaceId, String), FaceIncidence> = BTreeMap::new();
    let mut adj_map: BTreeMap<(UnitRef, UnitRef), Adjacency> = BTreeMap::new();

    let stand_pos_acc: Option<u32> = lbsrc
        .sources
        .iter()
        .filter(|s| s.role == LbsrcRole::Stand)
        .map(|s| s.positional_accuracy_mm)
        .try_fold(0u32, |acc, v| v.map(|x| acc.max(x)));
    let has_stand_sources = lbsrc.sources.iter().any(|s| s.role == LbsrcRole::Stand);
    let edition_topo_known = match (active_edition, has_stand_sources) {
        (Some(ed), true) => matches!(
            topology_knownness_for_source(
                bundle.topology_csv.is_some(),
                stand_pos_acc,
                ed.min_positional_accuracy_mm,
            ),
            Known::Is(())
        ),
        (Some(_), false) => bundle.topology_csv.is_some(),
        (None, _) => false,
    };

    for tr in &raw_topo {
        let Some(&fa_raw) = face_tag_to_id.get(&tr.a_face_tag) else {
            return Err(ref130("topology_unknown_face_a"));
        };
        let Some(&fb_raw) = face_tag_to_id.get(&tr.b_face_tag) else {
            return Err(ref130("topology_unknown_face_b"));
        };
        if fa_raw == fb_raw {
            return Err(ref130("topology_self_face"));
        }
        let (ca, _) = fa_raw.key();
        let (cb, _) = fb_raw.key();
        if over_metric_tiles.contains(&ca.tile) || over_metric_tiles.contains(&cb.tile) {
            continue;
        }
        let (fa, fb, bearing_e4) = if fa_raw < fb_raw {
            (fa_raw, fb_raw, tr.grid_bearing_e4)
        } else {
            (fb_raw, fa_raw, (tr.grid_bearing_e4 + 1_800_000).rem_euclid(3_600_000))
        };
        let bearing_ddeg = Some(
            true_bearing_ddeg(bearing_e4, &fa.key().0.tile, &manifest)
                .map_err(|_| ref130("topology_missing_convergence"))?,
        );
        for ed in &lbsrc.editions {
            if !adjacent_under(ed, tr.shared_edge_mm, tr.corner_contact, tr.gap_mm) {
                continue;
            }
            let key = (fa, fb, ed.id.0.clone());
            face_incidence_map.entry(key).or_insert_with(|| FaceIncidence {
                a: fa,
                b: fb,
                shared_edge_mm: tr.shared_edge_mm,
                corner_contact: tr.corner_contact,
                gap_mm: tr.gap_mm,
                bearing_ddeg,
                edition: ed.id.clone(),
            });
        }
        if let Some(primary) = active_edition
            && edition_topo_known
            && adjacent_under(primary, tr.shared_edge_mm, tr.corner_contact, tr.gap_mm)
        {
            let ua_list = &face_id_to_units[&fa];
            let ub_list = &face_id_to_units[&fb];
            for ua in ua_list {
                for ub in ub_list {
                    if ua == ub {
                        continue;
                    }
                    let (a, b, brg) = if ua < ub {
                        (ua.clone(), ub.clone(), bearing_ddeg)
                    } else {
                        (ub.clone(), ua.clone(), bearing_ddeg.map(|d| (d + 1800) % 3600))
                    };
                    adj_map
                        .entry((a.clone(), b.clone()))
                        .and_modify(|cur| {
                            cur.shared_edge_mm = cur.shared_edge_mm.saturating_add(tr.shared_edge_mm);
                            cur.corner_contact |= tr.corner_contact;
                            cur.gap_mm = cur.gap_mm.min(tr.gap_mm);
                        })
                        .or_insert(Adjacency {
                            a,
                            b,
                            shared_edge_mm: tr.shared_edge_mm,
                            corner_contact: tr.corner_contact,
                            gap_mm: tr.gap_mm,
                            bearing_ddeg: brg,
                        });
                }
            }
        }
    }
    let face_incidence: Vec<FaceIncidence> = face_incidence_map.into_values().collect();
    let adjacency: Vec<Adjacency> = adj_map.into_values().collect();

    // 10. Openings (`B3D-WP-04-68`, `INV-LB-10`, `INV-DATA-2` no parcel/owner on ExternalOpening).
    let mut openings: Vec<OpeningRecord> = Vec::new();
    let mut external_openings: Vec<ExternalOpening> = Vec::new();
    let mut openings_post_horizon_dropped: u64 = 0;
    let placeholder_lb = LandbaseId(Digest32([0u8; 32]));

    for ro in &raw_openings {
        let opened_at = match ro.date_source {
            None => Known::Unknown(UnknownWhy::Unrecorded),
            Some(ds) => {
                let ts = try_opened_at_from(ds).ok_or_else(|| ref218("opening.invalid_date"))?;
                if ts.as_micros() >= lbsrc.horizon_start.as_micros() {
                    openings_post_horizon_dropped += 1;
                    continue;
                }
                Known::Is(ts)
            }
        };
        let mut atom_keys = Vec::with_capacity(ro.face_tags.len());
        let mut face_ids = Vec::with_capacity(ro.face_tags.len());
        let mut area_cm2_sum: u64 = 0;
        for tag in &ro.face_tags {
            let Some(&fid) = face_tag_to_id.get(tag) else {
                return Err(ref130("opening_unknown_face_tag"));
            };
            atom_keys.push(face_id_to_cell_idx[&fid]);
            face_ids.push(fid);
            area_cm2_sum = area_cm2_sum
                .checked_add(u64::from(face_id_to_area[&fid]))
                .ok_or_else(|| ref130("opening_area_overflow"))?;
        }
        let fp_row = FootprintRow::exact(atom_keys, face_ids);
        let fp_ref = FootprintRef {
            landbase: placeholder_lb,
            atoms: fp_row.atoms,
            granularity: fp_row.granularity,
        };
        insert_fp(&mut footprint_map, fp_row);

        if ro.is_external {
            let id = ExternalOpeningId::new(&ro.target_id)
                .map_err(|_| ref218("opening.invalid_external_id"))?;
            let area = ExactQty::new(i128::from(area_cm2_sum), 4, UNIT_SQUARE_METRE);
            external_openings.push(ExternalOpening {
                id,
                footprint: fp_ref,
                area,
                opened_at,
                kind: ro.kind.clone(),
            });
        } else {
            let sid = StandId::new(&ro.target_id)
                .map_err(|_| ref218("opening.invalid_stand_id"))?;
            openings.push(OpeningRecord {
                unit: UnitRef::Stand(sid),
                footprint: fp_ref,
                opened_at,
                kind: ro.kind.clone(),
                evidence: EvidenceRef {
                    digest: ro.evidence,
                },
            });
        }
    }
    openings.sort_by(|a, b| {
        a.unit
            .cmp(&b.unit)
            .then_with(|| a.footprint.atoms.0.cmp(&b.footprint.atoms.0))
            .then_with(|| a.evidence.digest.0.cmp(&b.evidence.digest.0))
    });
    external_openings.sort_by(|a, b| a.id.as_str().as_bytes().cmp(b.id.as_str().as_bytes()));
    let footprints: Vec<FootprintRow> = footprint_map.into_values().collect();

    // 11. Knownness rows per Stand, Parcel, Smz (`B3D-WP-04-27`, `-113`).
    //     No evidence → Unknown(NoEvidence), never known-empty.
    let has_opening_sources = lbsrc
        .sources
        .iter()
        .any(|s| s.role.opening_source_role().is_some());
    let openings_known_from = if has_opening_sources {
        ForestTime::from_micros(MVC0_OPENINGS_KNOWN_FROM_US)
    } else {
        ForestTime::EPOCH
    };
    let mut knownness_units: BTreeSet<UnitRef> = BTreeSet::new();
    for s in &all_stands_set {
        knownness_units.insert(UnitRef::Stand(s.clone()));
    }
    for p in &all_parcels_set {
        knownness_units.insert(UnitRef::Parcel(p.clone()));
    }
    for z in &all_smzs_set {
        knownness_units.insert(UnitRef::Smz(z.clone()));
    }
    let mut knownness = Vec::with_capacity(knownness_units.len());
    for unit in knownness_units {
        let touches_over_metric = cov_by_unit
            .get(&unit)
            .is_some_and(|rows| rows.iter().any(|r| over_metric_tiles.contains(&r.cell.tile)));
        let terrain_k = if !touches_over_metric && terrain_known_units.contains(&unit) {
            Known::Is(())
        } else {
            Known::Unknown(UnknownWhy::NoEvidence)
        };
        let topology_k = if !touches_over_metric
            && edition_topo_known
            && bundle.topology_csv.is_some()
            && matches!(unit, UnitRef::Stand(_))
        {
            Known::Is(())
        } else {
            Known::Unknown(UnknownWhy::NoEvidence)
        };
        let openings_k = if has_opening_sources && matches!(unit, UnitRef::Stand(_)) {
            Known::Is(())
        } else {
            Known::Unknown(UnknownWhy::NoEvidence)
        };
        knownness.push(Knownness {
            unit,
            terrain: terrain_k,
            openings: openings_k,
            topology: topology_k,
            openings_known_from,
        });
    }

    // 12. Routes via shared BD-128 `compile_routes` (`oracle_lane = true`, `B3D-WP-04-37`, `-38`).
    let source_off_prop: BTreeMap<&str, bool> = lbsrc
        .sources
        .iter()
        .map(|s| (s.source_id.as_str(), s.off_property))
        .collect();
    let mut network_edges = Vec::new();
    let mut one_way = Vec::new();
    let mut off_property = Vec::new();
    for rn in raw_net {
        let Some(&is_off) = source_off_prop.get(rn.source_id.as_str()) else {
            return Err(ref218(&format!(
                "network.unknown_source.{}",
                loc_seg(&rn.source_id)
            )));
        };
        if rn.one_way {
            one_way.push(rn.edge.id.clone());
        }
        if is_off {
            off_property.push(rn.edge.id.clone());
        }
        network_edges.push(rn.edge);
    }
    network_edges.sort_by(|a, b| a.id.as_str().as_bytes().cmp(b.id.as_str().as_bytes()));
    one_way.sort_by(|a, b| a.as_str().as_bytes().cmp(b.as_str().as_bytes()));
    off_property.sort_by(|a, b| a.as_str().as_bytes().cmp(b.as_str().as_bytes()));

    let mut node_cell = raw_nc;
    node_cell.sort_by(|a, b| a.node.as_str().as_bytes().cmp(b.node.as_str().as_bytes()));
    let mut unit_access = raw_uacc;
    unit_access.sort_by_key(|a| a.unit);
    let mut market_attach = raw_matt;
    market_attach.sort_by(|a, b| a.node.as_str().as_bytes().cmp(b.node.as_str().as_bytes()));

    let (routes, route_gaps, route_provenance) = if bundle.network_csv.is_some()
        && !harvest_units.is_empty()
        && !lbsrc.market_nodes.is_empty()
    {
        let road_net = RoadNetwork::new(&network_edges, &one_way, &off_property)
            .map_err(|_| ref130("road_network_invalid"))?;
        let unit_ids: Vec<UnitId> = harvest_units.iter().map(|h| h.id).collect();
        let market_cells: Vec<(MarketNodeId, CellId)> = lbsrc
            .market_nodes
            .iter()
            .map(|m| (m.id.clone(), m.haul_cell))
            .collect();
        let transfer_aoa = AoaId(Digest32::derive(
            "FMT-LB-1/oracle-route-aoa",
            &bundle.intermediates_digest().0,
        ));
        let rt = compile_routes(
            &road_net,
            RouteInputs {
                units: &unit_ids,
                access: &unit_access,
                attach: &market_attach,
                node_cells: &node_cell,
                market_cells: &market_cells,
                evidence: RouteEvidence {
                    oracle_lane: true,
                    transfer_aoa,
                },
            },
        )
        .map_err(|_| ref130("compile_routes_failed"))?;
        let mut claims = rt.claims().to_vec();
        claims.sort_by(|a, b| {
            a.from
                .cmp(&b.from)
                .then_with(|| a.to.as_str().as_bytes().cmp(b.to.as_str().as_bytes()))
                .then_with(|| a.season.0.cmp(&b.season.0))
        });
        let mut gaps = rt.gaps().to_vec();
        gaps.sort_by(|a, b| {
            a.unit
                .cmp(&b.unit)
                .then_with(|| a.node.as_str().as_bytes().cmp(b.node.as_str().as_bytes()))
                .then_with(|| a.season.0.cmp(&b.season.0))
        });
        let mut prov: Vec<RouteProvenanceRow> = rt
            .provenance_rows()
            .map(|(id, p)| RouteProvenanceRow {
                id,
                provenance: p.clone(),
            })
            .collect();
        prov.sort_by_key(|a| a.id.0.0);
        (claims, gaps, prov)
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };

    // 13. Receipts: exact 3 oracle rows `(1, "admit")`, `(2, "oracle_recipe")`, `(10, "seal")`
    //     (`B3D-WP-04-61`; no wall-clock, host, path, or tool-version inside the root!).
    let mut admit_inputs: Vec<Digest32> = lbsrc
        .sources
        .iter()
        .map(|s| {
            ctx.source_cas_roots
                .get(&s.source_id)
                .copied()
                .unwrap_or_else(|| Digest32::derive("FMT-CAS-1/source-sha256", &s.sha256.0))
        })
        .collect();
    admit_inputs.sort_by_key(|d| d.0);
    admit_inputs.dedup();

    let mut admit_outputs: Vec<(String, Digest32)> = lbsrc
        .sources
        .iter()
        .filter_map(|s| {
            let sr = s.role.opening_source_role()?;
            let d = ctx
                .source_cas_roots
                .get(&s.source_id)
                .copied()
                .unwrap_or_else(|| Digest32::derive("FMT-CAS-1/source-sha256", &s.sha256.0));
            Some(source_role_output_entry(sr.as_str(), d))
        })
        .collect();
    admit_outputs.sort_by(|a, b| a.0.cmp(&b.0));
    admit_outputs.dedup_by(|a, b| a.0 == b.0);

    let admit_receipt = StageReceipt {
        stage: 1,
        name: "admit".to_owned(),
        inputs: admit_inputs.clone(),
        outputs: admit_outputs,
        counts: vec![("sources_admitted".to_owned(), lbsrc.sources.len() as u64)],
        tolerances: lbsrc.tolerances,
    };

    let intermediates_digest = bundle.intermediates_digest();
    let mut recipe_inputs = admit_inputs;
    recipe_inputs.push(ctx.recipe_digest);
    recipe_inputs.push(ctx.capture_input_digest);
    recipe_inputs.sort_by_key(|d| d.0);
    recipe_inputs.dedup();

    let mut recipe_outputs = vec![("intermediates".to_owned(), intermediates_digest)];
    if let Some(ref eco_key) = lbsrc.sim_assumed_fvs_sn_eco_unit {
        recipe_outputs.push(sim_eco_default_receipt_entry(&SimEcoDefault {
            key: eco_key.clone(),
        }));
    }
    recipe_outputs.sort_by(|a, b| a.0.cmp(&b.0));
    recipe_outputs.dedup_by(|a, b| a.0 == b.0);

    let mut recipe_counts = vec![
        ("crossings".to_owned(), 0u64),
        ("edges".to_owned(), network_edges.len() as u64),
        ("faces".to_owned(), flat_atoms.len() as u64),
        (
            "features_counted".to_owned(),
            (flat_atoms.len() + network_edges.len() + openings.len() + external_openings.len())
                as u64,
        ),
        (
            "features_dropped".to_owned(),
            bundle
                .features_dropped_upstream
                .saturating_add(openings_post_horizon_dropped),
        ),
        (
            "features_read".to_owned(),
            (flat_atoms.len() + network_edges.len() + raw_openings.len()) as u64
                + bundle.features_dropped_upstream,
        ),
    ];
    recipe_counts.sort_by(|a, b| a.0.cmp(&b.0));

    let oracle_recipe_receipt = StageReceipt {
        stage: 2,
        name: "oracle_recipe".to_owned(),
        inputs: recipe_inputs,
        outputs: recipe_outputs,
        counts: recipe_counts,
        tolerances: lbsrc.tolerances,
    };

    let mut tables = Tables::empty();
    tables.adjacency = adjacency;
    tables.areas = areas;
    tables.atoms = atoms;
    tables.cell_terrain = cell_terrain;
    tables.coverage = coverage;
    tables.dict_stand = dict_stand;
    tables.dict_parcel = dict_parcel;
    tables.dict_smz = dict_smz;
    tables.dict_soil = dict_soil;
    tables.dict_road = dict_road;
    tables.dict_external_opening = dict_external_opening;
    tables.external_openings = external_openings;
    tables.face_incidence = face_incidence;
    tables.footprints = footprints;
    tables.harvest_units = harvest_units;
    tables.knownness = knownness;
    tables.market_attach = market_attach;
    tables.network_edges = network_edges;
    tables.node_cell = node_cell;
    tables.openings = openings;
    tables.route_gaps = route_gaps;
    tables.route_provenance = route_provenance;
    tables.routes = routes;
    tables.stand_site = stand_site_rows;
    tables.tile_sums = tile_sums;
    tables.transforms = transforms;
    tables.unit_access = unit_access;
    tables.unit_formation = unit_formation;
    tables.unit_shape = unit_shape;
    tables.unit_terrain = unit_terrain_rows;
    tables.receipts = vec![admit_receipt.clone(), oracle_recipe_receipt.clone()];

    // Compute exact `FMT-CAS-1` digests of the 33 non-`receipts` tables for stage-10 `seal`.
    let draft = LandbaseArtifact {
        manifest: manifest.clone(),
        tables,
        amendment: None,
    };
    let all_digests = compute_table_digests(&draft)?;
    let mut seal_outputs: Vec<(String, Digest32)> = all_digests
        .into_iter()
        .filter(|(k, _)| *k != "receipts")
        .map(|(k, d)| (k.to_owned(), d))
        .collect();
    seal_outputs.sort_by(|a, b| a.0.cmp(&b.0));

    let seal_receipt = StageReceipt {
        stage: 10,
        name: "seal".to_owned(),
        inputs: vec![manifest.manifest_digest()],
        outputs: seal_outputs,
        counts: vec![("tables".to_owned(), (TABLE_KEYS.len() - 1) as u64)],
        tolerances: lbsrc.tolerances,
    };

    let mut artifact = draft;
    artifact.tables.receipts = vec![admit_receipt, oracle_recipe_receipt, seal_receipt];

    // 14. Encode via BD-121 & self-verify via BD-122 `load(bytes, &expected)` (`B3D-WP-04-26`).
    let sealed = encode(&artifact)?;
    let _loaded = load(&sealed.bytes, &sealed.id)?;

    // 15. Build companion `FMT-ORACLE-1` run receipt (`B3D-WP-04-42`).
    let run_receipt = OracleCaptureRecord {
        oracle: OracleId::Tool {
            row: FF_ORA_GDAL_ROW.to_owned(),
        },
        tool_sha256: Some(ctx.gdal_sha256),
        version: ctx.gdal_version.clone(),
        platform: ctx.platform.clone(),
        inputs: sorted_inputs_digest(&manifest_inputs, &ctx.lbsrc_bytes),
        outputs: sealed.id.0,
        command: ctx.command.clone(),
        captured_by: ctx.captured_by.clone(),
        reviewed_by: ctx.reviewed_by.clone(),
        captured_at: ctx.captured_at,
        licence: ctx.licence.clone(),
        bead: BeadId::new("BD-130").expect("valid bead id BD-130"),
    };
    let run_receipt_p8 = run_receipt
        .to_p8()
        .map_err(|_| ref218("oracle_capture_encode_failed"))?;

    Ok(OracleConverted {
        capture_id: OracleCaptureRecord::id_of_bytes(&run_receipt_p8),
        sealed,
        artifact,
        run_receipt,
        run_receipt_p8,
        intermediates_digest,
        openings_post_horizon_dropped,
    })
}

// ---------------------------------------------------------------------------
// Atomic staging under `<root>/staging/FMT-LB-1/<root_hex>/` — B3D-WP-04-07, -61
// ---------------------------------------------------------------------------

/// Optional fault-injection point for proving atomic staging (`staging_atomic` test).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageFault {
    None,
    /// Fail right after writing files into the temp directory, before atomic rename.
    BeforeRename,
}

fn write_synced(path: &Path, bytes: &[u8]) -> Result<(), Refusal> {
    let mut f = File::create(path).map_err(|_| {
        let s = sha256(b"stage_create_failed");
        ref553("stage_create_failed", &s)
    })?;
    f.write_all(bytes).map_err(|_| {
        let s = sha256(b"stage_write_failed");
        ref553("stage_write_failed", &s)
    })?;
    f.sync_all().map_err(|_| {
        let s = sha256(b"stage_fsync_failed");
        ref553("stage_fsync_failed", &s)
    })
}

// Each attempt starts with no output CSVs and no refusal.json. A retry
// must never delete, overwrite or read another run's intermediates.
pub(crate) fn fresh_oracle_dir(parent: &Path, prefix: &str) -> Result<PathBuf, Refusal> {
    let failed = || ref_at(REF_553, "ingest.landbase.work_dir_create_failed");
    fs::create_dir_all(parent).map_err(|_| failed())?;
    for n in 0..u64::MAX {
        let path = parent.join(format!(".{prefix}-{}-{n}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(failed()),
        }
    }
    Err(failed())
}

// These three files are deterministic projections of the sealed tables. The
// fourth companion, oracle_capture.json, describes the first successful run.
type Companions = [(&'static str, Vec<u8>); 3];

fn staged_companions(converted: &OracleConverted) -> Result<Companions, Refusal> {
    let artifact = &converted.artifact;
    let sealed = &converted.sealed;
    if converted.run_receipt.outputs != sealed.id.0
        || converted
            .run_receipt
            .id()
            .map_err(|_| ref218("invalid_capture"))?
            != converted.capture_id
        || OracleCaptureRecord::id_of_bytes(&converted.run_receipt_p8) != converted.capture_id
    {
        return Err(ref218("conversion_capture_mismatch"));
    }
    // The root excludes the amendment trailer, and encoding sorts receipts.
    // Oracle conversions have no trailer and must use the actual sealed ordering.
    let landbase = load(&sealed.bytes, &sealed.id)?;
    if landbase.amendment().is_some()
        || artifact.amendment.is_some()
        || landbase.tables().receipts != artifact.tables.receipts
    {
        return Err(ref218("conversion_artifact_mismatch"));
    }
    drop(landbase);
    let roots = compute_table_digests(artifact)?;
    if fforest_landbase::root_from_digests(&roots, artifact.manifest.manifest_digest()) != sealed.id
    {
        return Err(ref218("conversion_root_mismatch"));
    }
    let entries = roots
        .into_iter()
        .map(|(key, digest)| (key.to_owned(), digest.to_value()))
        .collect();
    let table_roots_p8 =
        canonical::to_bytes(&Value::Object(entries)).expect("canonical table digests");
    let receipts_val: Vec<Value> = artifact
        .tables
        .receipts
        .iter()
        .map(|r| {
            Value::Object(vec![
                (
                    "counts".to_owned(),
                    Value::Array(
                        r.counts
                            .iter()
                            .map(|(k, v)| {
                                Value::Array(vec![Value::str(k), Value::Int(i128::from(*v))])
                            })
                            .collect(),
                    ),
                ),
                ("inputs".to_owned(), r.inputs.to_value()),
                ("name".to_owned(), Value::str(&r.name)),
                (
                    "outputs".to_owned(),
                    Value::Array(
                        r.outputs
                            .iter()
                            .map(|(k, d)| Value::Array(vec![Value::str(k), d.to_value()]))
                            .collect(),
                    ),
                ),
                ("stage".to_owned(), Value::Int(i128::from(r.stage))),
                (
                    "tolerances".to_owned(),
                    Value::Array(
                        r.tolerances
                            .iter()
                            .map(|&t| Value::Int(i128::from(t)))
                            .collect(),
                    ),
                ),
            ])
        })
        .collect();
    let receipts_p8 = canonical::to_bytes(&Value::Array(receipts_val)).expect("canonical receipts");
    Ok([
        ("manifest.json", artifact.manifest.to_p8()),
        ("table_roots.json", table_roots_p8),
        ("receipts.json", receipts_p8),
    ])
}

fn read_staged(dir: &Path, name: &str) -> Result<Vec<u8>, Refusal> {
    let path = dir.join(name);
    let unreadable = || {
        ref553(
            &format!("stage_unreadable_{name}"),
            &sha256(name.as_bytes()),
        )
    };
    if !path.symlink_metadata().map_err(|_| unreadable())?.is_file() {
        return Err(ref218(&format!("stage_invalid_{name}")));
    }
    fs::read(path).map_err(|_| unreadable())
}

fn verify_staged(
    dir: &Path,
    converted: &OracleConverted,
    companions: &Companions,
) -> Result<(), Refusal> {
    if !dir.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
        return Err(ref218("stage_invalid_directory"));
    }
    // Exact equality to the just-loaded bytes also covers any out-of-root trailer.
    if read_staged(dir, "artifact.lb1")? != converted.sealed.bytes {
        return Err(ref218("stage_mismatch_artifact"));
    }
    for (name, expected) in companions {
        if read_staged(dir, name)? != *expected {
            return Err(ref218(&format!("stage_mismatch_{name}")));
        }
    }
    let bytes = read_staged(dir, "oracle_capture.json")?;
    let invalid = || ref218("stage_invalid_oracle_capture");
    let first = OracleCaptureRecord::from_p8(&bytes).map_err(|_| invalid())?;
    let now = &converted.run_receipt;
    // A retry may have a different command, host, timestamp, operator or reviewer.
    if first.to_p8().map_err(|_| invalid())? != bytes
        || first.oracle != now.oracle
        || first.tool_sha256 != now.tool_sha256
        || first.version != now.version
        || first.inputs != now.inputs
        || first.outputs != now.outputs
        || first.licence != now.licence
        || first.bead != now.bead
    {
        return Err(invalid());
    }
    Ok(())
}

/// Publish all five files together under `<root>/staging/FMT-LB-1/<root_hex>/`.
/// On a retry, verify the winner without modifying it. Never write to mirror or exchange.
pub fn stage_oracle_artifact(
    root: &Path,
    converted: &OracleConverted,
    fault: StageFault,
) -> Result<PathBuf, Refusal> {
    let final_dir = staging_dir("FMT-LB-1", &converted.sealed.id.0, root)?;
    let companions = staged_companions(converted)?;
    if final_dir
        .try_exists()
        .map_err(|_| ref553("stage_stat_failed", &sha256(b"stage_stat_failed")))?
    {
        verify_staged(&final_dir, converted, &companions)?;
        return Ok(final_dir);
    }
    let parent = final_dir.parent().expect("staging_dir always has parent");
    let tmp_dir = fresh_oracle_dir(parent, "tmp-oracle")?;
    let populate = || -> Result<(), Refusal> {
        write_synced(&tmp_dir.join("artifact.lb1"), &converted.sealed.bytes)?;
        write_synced(
            &tmp_dir.join("oracle_capture.json"),
            &converted.run_receipt_p8,
        )?;
        for (name, bytes) in &companions {
            write_synced(&tmp_dir.join(name), bytes)?;
        }
        if let Ok(dir_fh) = File::open(&tmp_dir) {
            let _ = dir_fh.sync_all();
        }
        if fault == StageFault::BeforeRename {
            return Err(ref553(
                "stage_interrupted",
                &sha256(b"injected_stage_fault_before_rename"),
            ));
        }
        Ok(())
    };
    if let Err(e) = populate() {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(e);
    }
    if fs::rename(&tmp_dir, &final_dir).is_err() {
        let _ = fs::remove_dir_all(&tmp_dir);
        if !final_dir.exists() {
            return Err(ref553(
                "stage_rename_failed",
                &sha256(b"stage_rename_failed"),
            ));
        }
        verify_staged(&final_dir, converted, &companions)?;
    } else if let Ok(parent_fh) = File::open(parent) {
        let _ = parent_fh.sync_all();
    }
    Ok(final_dir)
}

/// High-level end-to-end oracle-lane compile pipeline (`BD-130`):
/// 1. Verifies `FF-ORA-GDAL` + `FF-ORA-PROJ` tool pins (`526/6`) BEFORE any subprocess.
/// 2. Validates `FMT-LBSRC-1` against `corpus` (`258`), MVC-0 no-lidar (`218`), and CRS (`132`).
/// 3. Computes effective timeout (`[[run]]` override or default `14_400` s) and invokes `runner`.
/// 4. Evaluates `refusal.json` (`131`/`132`/`157`) and completeness (`553` + stderr SHA-256).
/// 5. Loads & converts CSVs through shared K0 derivations (`encode` + `load`).
/// 6. Stages atomically under `<staging_root>/staging/FMT-LB-1/<root_hex>/`.
#[allow(clippy::too_many_arguments)]
pub fn run_oracle_pipeline(
    pins: &OracleToolPins,
    probe: &dyn OracleToolProbe,
    recipe: &RecipeConfig,
    runner: &dyn OracleRecipeRunner,
    sources_path: &Path,
    sources_arg: &str,
    lbsrc: &Lbsrc,
    corpus: &ValidationCorpusManifest,
    corpus_root: &Digest32,
    work_out_dir: &Path,
    staging_root: &Path,
    subgrid: &[String],
    base_ops: Option<(&LandbaseId, &Path)>,
    ctx: &OracleConvertContext,
) -> Result<(OracleConverted, PathBuf), OracleFailure> {
    let empty_sha = sha256(b"");
    verify_oracle_tool_pins(pins, probe).map_err(|refusal| OracleFailure {
        refusal,
        stderr_sha256: empty_sha,
    })?;
    lbsrc
        .validate_against_corpus(corpus, corpus_root)
        .map_err(|refusal| OracleFailure {
            refusal,
            stderr_sha256: empty_sha,
        })?;
    let reg_refs: Vec<&str> = match &ctx.registered_crs {
        Some(list) => list.iter().map(String::as_str).collect(),
        None => DEFAULT_REGISTERED_CRS.to_vec(),
    };
    validate_crs_code(&lbsrc.grid.crs, &reg_refs).map_err(|refusal| OracleFailure {
        refusal,
        stderr_sha256: empty_sha,
    })?;

    let timeout_s = recipe.effective_timeout_s(sources_arg);
    let outcome = runner.run(recipe, sources_path, work_out_dir, timeout_s, subgrid, base_ops);
    let (csv_dir, stderr_sha) = validate_recipe_outcome(recipe, &outcome)?;

    let bundle = OracleCsvBundle::load_from_dir(&csv_dir).map_err(|refusal| OracleFailure {
        refusal,
        stderr_sha256: stderr_sha,
    })?;
    let converted = convert_oracle_csvs(lbsrc, corpus, corpus_root, &bundle, ctx).map_err(
        |refusal| OracleFailure {
            refusal,
            stderr_sha256: stderr_sha,
        },
    )?;
    let staged_path = stage_oracle_artifact(staging_root, &converted, StageFault::None).map_err(
        |refusal| OracleFailure {
            refusal,
            stderr_sha256: stderr_sha,
        },
    )?;
    Ok((converted, staged_path))
}
