//! Layer-T oracle capture testpit (`BD-271`, §35.2; `t-layer` feature, default off).
//!
//! Verifies content-addressed `FMT-ORACLE-1` captures against `franken-stack.lock` (`FF-ORA-*`
//! rows) and `registries/sources.toml`, enumerates fixture roots solely from `roots.json`, and
//! replays candidate harnesses without ever invoking an oracle tool or modifying a capture.

pub mod adversarial;
pub mod exploits;
pub mod gates;
pub mod git;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};

use fforest_core::assurance::{
    OracleCaptureRecord, oracle_inputs_digest, oracle_outputs_digest,
};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{Digest32, OracleId, Sha256};
use fforest_core::rand::PhiloxKey;
use fforest_core::refusal::{REF_110, REF_218, REF_526, REF_527, Refusal};
use fforest_core::registry::{self, Table as TomlTable, Value as TomlValue};
use fforest_core::sha256::sha256;
use fforest_core::time::{CivilDate, days_in_month, is_leap_year};

// ----------------------------------------------------------------------------- Errors & exits

/// §35.2 / B3D-WP-08-13 capture failure classes: exit 8 with NO `FFOREST-REF-*` code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CaptureError {
    Missing,
    SelfOracle,
    Malformed,
    Unlisted,
    UnreviewedRegeneration,
}

impl CaptureError {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "Missing",
            Self::SelfOracle => "SelfOracle",
            Self::Malformed => "Malformed",
            Self::Unlisted => "Unlisted",
            Self::UnreviewedRegeneration => "UnreviewedRegeneration",
        }
    }

    pub const fn exit_code(self) -> u8 {
        8
    }
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Unified testpit failure preserving the distinction between code-less `CaptureError` (exit 8)
/// and catalogue-backed `Refusal` (`218` exit 8, `526` exit 6, `527` exit 8, `110` exit 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestpitError {
    Capture {
        kind: CaptureError,
        fixture: String,
        path: String,
        detail: String,
    },
    Refusal {
        refusal: Refusal,
        fixture: String,
        path: String,
        detail: String,
    },
}

impl TestpitError {
    pub fn capture(
        kind: CaptureError,
        fixture: impl Into<String>,
        path: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self::Capture {
            kind,
            fixture: fixture.into(),
            path: path.into(),
            detail: detail.into(),
        }
    }

    pub fn refusal(
        refusal: Refusal,
        fixture: impl Into<String>,
        path: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self::Refusal {
            refusal,
            fixture: fixture.into(),
            path: path.into(),
            detail: detail.into(),
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Capture { kind, .. } => kind.exit_code(),
            Self::Refusal { refusal, .. } => refusal.exit().0,
        }
    }

    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Capture { .. } => None,
            Self::Refusal { refusal, .. } => Some(refusal.code().0),
        }
    }

    pub fn capture_kind(&self) -> Option<CaptureError> {
        match self {
            Self::Capture { kind, .. } => Some(*kind),
            Self::Refusal { .. } => None,
        }
    }
}

impl fmt::Display for TestpitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Capture {
                kind,
                fixture,
                path,
                detail,
            } => write!(f, "CaptureError::{kind} [{fixture} @ {path}]: {detail}"),
            Self::Refusal {
                refusal,
                fixture,
                path,
                detail,
            } => write!(f, "{} [{fixture} @ {path}]: {detail}", refusal.code()),
        }
    }
}

impl std::error::Error for TestpitError {}

fn r218(fixture: &str, path: &str, detail: impl Into<String>) -> TestpitError {
    TestpitError::refusal(
        Refusal::at(REF_218, "testpit.digest").expect("built-in 218"),
        fixture,
        path,
        detail,
    )
}

fn r526(fixture: &str, path: &str, detail: impl Into<String>) -> TestpitError {
    TestpitError::refusal(
        Refusal::at(REF_526, "testpit.oracle_pin").expect("built-in 526"),
        fixture,
        path,
        detail,
    )
}

fn r527(path: &str, detail: impl Into<String>) -> TestpitError {
    TestpitError::refusal(
        Refusal::at(REF_527, "testpit.registry").expect("built-in 527"),
        "<registry>",
        path,
        detail,
    )
}

fn r110(fixture: &str, path: &str, detail: impl Into<String>) -> TestpitError {
    TestpitError::refusal(
        Refusal::at(REF_110, "testpit.usage").expect("built-in 110"),
        fixture,
        path,
        detail,
    )
}

/// Merge exit codes using BD-271's precedence: `8 > 6 > 2 > 0`.
pub fn worst_exit(a: u8, b: u8) -> u8 {
    fn rank(e: u8) -> u8 {
        match e {
            8 => 4,
            6 => 3,
            2 => 2,
            0 => 0,
            _ => 1,
        }
    }
    if rank(b) > rank(a) { b } else { a }
}

// ----------------------------------------------------------------------------- StackLock & SourceRegistry

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolPin {
    pub ver: String,
    pub sum: Option<Sha256>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StackRow {
    pub id: String,
    pub repo: String,
    pub posture: String,
    pub tool_pin: Option<ToolPin>,
}

/// Parsed `franken-stack.lock` (FMT-STACK-1) over `fforest_core::registry`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StackLock {
    rows: BTreeMap<String, StackRow>,
}

impl StackLock {
    pub fn parse(file: &str, bytes: &[u8]) -> Result<Self, TestpitError> {
        let doc = registry::parse(file, bytes).map_err(|e| r527(file, e.to_string()))?;
        let mut rows = BTreeMap::new();
        if let Some(TomlValue::Array(items)) = doc.root.get("foundation") {
            for item in items {
                let TomlValue::Table(t) = item else {
                    continue;
                };
                let Some(TomlValue::Str(id)) = t.get("id") else {
                    continue;
                };
                let repo = match t.get("repo") {
                    Some(TomlValue::Str(s)) => s.clone(),
                    _ => String::new(),
                };
                let posture = match t.get("posture") {
                    Some(TomlValue::Str(s)) => s.clone(),
                    _ => String::new(),
                };
                let tool_pin = parse_tool_pin(t);
                rows.entry(id.clone()).or_insert(StackRow {
                    id: id.clone(),
                    repo,
                    posture,
                    tool_pin,
                });
            }
        }
        Ok(Self { rows })
    }

    pub fn load(path: &Path) -> Result<Self, TestpitError> {
        let bytes = fs::read(path).map_err(|e| r110("<stack>", &path.display().to_string(), e.to_string()))?;
        Self::parse(&path.display().to_string(), &bytes)
    }

    pub fn get(&self, id: &str) -> Option<&StackRow> {
        self.rows.get(id)
    }
}

fn parse_tool_pin(t: &TomlTable) -> Option<ToolPin> {
    let TomlValue::Table(pin) = t.get("pin")? else {
        return None;
    };
    let TomlValue::Str(kind) = pin.get("kind")? else {
        return None;
    };
    if kind != "Tool" {
        return None;
    }
    let TomlValue::Str(ver) = pin.get("ver")? else {
        return None;
    };
    let sum = match pin.get("sum") {
        Some(TomlValue::Str(s)) => Sha256::from_hex_full(s).ok(),
        _ => None,
    };
    Some(ToolPin {
        ver: ver.clone(),
        sum,
    })
}

/// Parsed `registries/sources.toml` source-id registry over `fforest_core::registry`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceRegistry {
    sources: BTreeSet<String>,
}

impl SourceRegistry {
    pub fn parse(file: &str, bytes: &[u8]) -> Result<Self, TestpitError> {
        let doc = registry::parse(file, bytes).map_err(|e| r527(file, e.to_string()))?;
        let mut sources = BTreeSet::new();
        if let Some(TomlValue::Array(items)) = doc.root.get("source") {
            for item in items {
                let TomlValue::Table(t) = item else {
                    continue;
                };
                if let Some(TomlValue::Str(id)) = t.get("id").or_else(|| t.get("source_id")) {
                    sources.insert(id.clone());
                }
            }
        }
        Ok(Self { sources })
    }

    pub fn load(path: &Path) -> Result<Self, TestpitError> {
        let bytes = fs::read(path)
            .map_err(|e| r110("<sources>", &path.display().to_string(), e.to_string()))?;
        Self::parse(&path.display().to_string(), &bytes)
    }

    pub fn contains(&self, source_id: &str) -> bool {
        self.sources.contains(source_id)
    }
}

// ----------------------------------------------------------------------------- roots.json & MANIFEST.json

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RootKind {
    Oracle,
    Planted,
}

impl RootKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Oracle => "oracle",
            Self::Planted => "planted",
        }
    }
}

impl Canonical for RootKind {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("oracle") => Ok(Self::Oracle),
            Some("planted") => Ok(Self::Planted),
            _ => Err(CanonicalError::new(
                0,
                "RootKind must be \"oracle\" or \"planted\"",
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootEntry {
    pub path: String,
    pub kind: RootKind,
}

impl Canonical for RootEntry {
    fn to_value(&self) -> Value {
        obj([
            ("kind", self.kind.to_value()),
            ("path", self.path.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["kind", "path"])?;
        Ok(Self {
            kind: RootKind::from_value(value.get("kind").expect("validated"))?,
            path: String::from_value(value.get("path").expect("validated"))?,
        })
    }
}

/// Load `crates/fforest-verify/tests/fixtures/roots.json` (B3D-WP-08-14, B3D-WP-08-63).
pub fn load_roots(path: &Path) -> Result<Vec<RootEntry>, TestpitError> {
    let path_str = path.display().to_string();
    let bytes = fs::read(path).map_err(|e| r110("<roots>", &path_str, e.to_string()))?;
    canonical::from_bytes::<Vec<RootEntry>>(&bytes)
        .map_err(|e| r218("<roots>", &path_str, e.to_string()))
}

/// One `MANIFEST.json` entry with exact 7 keys (`capture`, `harness`, `id`, `inputs`, `outputs`,
/// `seeds`, `supersedes`; absent fields `null`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestEntry {
    pub id: String,
    pub capture: Option<Digest32>,
    pub inputs: Vec<(String, Sha256)>,
    pub outputs: Vec<(String, Sha256)>,
    pub seeds: Option<String>,
    pub harness: Option<String>,
    pub supersedes: Option<String>,
}

fn pairs_to_value(pairs: &[(String, Sha256)]) -> Value {
    Value::Array(
        pairs
            .iter()
            .map(|(p, h)| Value::Array(vec![Value::str(p), h.to_value()]))
            .collect(),
    )
}

fn pairs_from_value(v: &Value, field: &str) -> Result<Vec<(String, Sha256)>, CanonicalError> {
    let arr = v
        .as_array()
        .ok_or_else(|| CanonicalError::new(0, format!("manifest.{field} must be an array")))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let pair = item.as_array().ok_or_else(|| {
            CanonicalError::new(0, format!("manifest.{field} entry must be [path, sha256]"))
        })?;
        if pair.len() != 2 {
            return Err(CanonicalError::new(
                0,
                format!("manifest.{field} entry must be [path, sha256]"),
            ));
        }
        let path = String::from_value(&pair[0])?;
        if !is_safe_rel_path(&path) {
            return Err(CanonicalError::new(
                0,
                format!("manifest.{field} path `{path}` is not a safe relative path"),
            ));
        }
        let hash = Sha256::from_value(&pair[1])?;
        out.push((path, hash));
    }
    if out.windows(2).any(|w| w[0].0.as_bytes() >= w[1].0.as_bytes()) {
        return Err(CanonicalError::new(
            0,
            format!("manifest.{field} must be unique and sorted bytewise by path"),
        ));
    }
    Ok(out)
}

impl Canonical for ManifestEntry {
    fn to_value(&self) -> Value {
        obj([
            ("capture", self.capture.to_value()),
            ("harness", self.harness.to_value()),
            ("id", self.id.to_value()),
            ("inputs", pairs_to_value(&self.inputs)),
            ("outputs", pairs_to_value(&self.outputs)),
            ("seeds", self.seeds.to_value()),
            ("supersedes", self.supersedes.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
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
        let id = String::from_value(value.get("id").expect("validated"))?;
        if id.is_empty() || id.contains('/') || id.contains('\\') || id == "." || id == ".." {
            return Err(CanonicalError::new(0, "invalid manifest fixture id"));
        }
        let seeds: Option<String> = Canonical::from_value(value.get("seeds").expect("validated"))?;
        if let Some(s) = &seeds
            && !is_safe_rel_path(s)
        {
            return Err(CanonicalError::new(0, "unsafe seeds path"));
        }
        let supersedes: Option<String> =
            Canonical::from_value(value.get("supersedes").expect("validated"))?;
        if let Some(s) = &supersedes
            && !is_safe_rel_path(s)
        {
            return Err(CanonicalError::new(0, "unsafe supersedes path"));
        }
        Ok(Self {
            id,
            capture: Canonical::from_value(value.get("capture").expect("validated"))?,
            inputs: pairs_from_value(value.get("inputs").expect("validated"), "inputs")?,
            outputs: pairs_from_value(value.get("outputs").expect("validated"), "outputs")?,
            seeds,
            harness: Canonical::from_value(value.get("harness").expect("validated"))?,
            supersedes,
        })
    }
}

fn is_safe_rel_path(p: &str) -> bool {
    if p.is_empty() || p.starts_with('/') || p.contains('\\') {
        return false;
    }
    Path::new(p)
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
}

/// Bound fixture entry returned by [`list`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixtureEntry {
    pub root: PathBuf,
    pub kind: RootKind,
    pub manifest: ManifestEntry,
}

impl FixtureEntry {
    pub fn id(&self) -> &str {
        &self.manifest.id
    }

    /// Directory holding this fixture's files (`<root>/<id>`).
    pub fn fixture_dir(&self) -> PathBuf {
        self.root.join(&self.manifest.id)
    }

    /// Path to `capture.json` inside `<root>/<id>/` (or sidecar `<root>/<id>.oracle.json`).
    pub fn capture_path(&self) -> PathBuf {
        let dir_cap = self.fixture_dir().join("capture.json");
        if dir_cap.exists() {
            return dir_cap;
        }
        let sidecar = self.root.join(format!("{}.oracle.json", self.manifest.id));
        if sidecar.exists() {
            return sidecar;
        }
        dir_cap
    }

    /// Base directory for resolving relative input/output/seeds paths.
    pub fn base_dir(&self) -> PathBuf {
        let dir = self.fixture_dir();
        if dir.is_dir() {
            dir
        } else {
            self.root.clone()
        }
    }

    /// Parse optional `:tol=<f64>` suffix from `manifest.harness`.
    pub fn harness_name_and_tol(&self) -> Option<(&str, Option<f64>)> {
        let raw = self.manifest.harness.as_deref()?;
        if let Some((name, tol_s)) = raw.split_once(":tol=") {
            let tol = tol_s.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0);
            Some((name, tol))
        } else {
            Some((raw, None))
        }
    }
}

/// List fixture entries from `<root>/MANIFEST.json` in manifest order, checking for unlisted files
/// inside fixture directories (`CaptureError::Unlisted`, exit 8).
pub fn list(root: &Path) -> Result<Vec<FixtureEntry>, TestpitError> {
    list_with_kind(root, RootKind::Oracle)
}

/// List fixture entries with an explicit `RootKind`.
pub fn list_with_kind(root: &Path, kind: RootKind) -> Result<Vec<FixtureEntry>, TestpitError> {
    let manifest_path = root.join("MANIFEST.json");
    let mp_str = manifest_path.display().to_string();
    let bytes = fs::read(&manifest_path)
        .map_err(|e| r110("<manifest>", &mp_str, format!("read MANIFEST.json: {e}")))?;
    let entries: Vec<ManifestEntry> =
        canonical::from_bytes(&bytes).map_err(|e| r218("<manifest>", &mp_str, e.to_string()))?;

    let mut out = Vec::with_capacity(entries.len());
    let mut seen_ids = BTreeSet::new();
    for entry in entries {
        if !seen_ids.insert(entry.id.clone()) {
            return Err(r218(&entry.id, &mp_str, "duplicate fixture id in MANIFEST.json"));
        }
        let fe = FixtureEntry {
            root: root.to_path_buf(),
            kind,
            manifest: entry,
        };
        check_unlisted_files(&fe)?;
        out.push(fe);
    }
    Ok(out)
}

fn collect_rel_files(base: &Path, cur: &Path, out: &mut Vec<String>) -> Result<(), std::io::Error> {
    let mut entries: Vec<_> = fs::read_dir(cur)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let p = entry.path();
        let meta = fs::symlink_metadata(&p)?;
        if meta.is_dir() {
            collect_rel_files(base, &p, out)?;
        } else {
            let rel = p
                .strip_prefix(base)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            out.push(rel);
        }
    }
    Ok(())
}

fn check_unlisted_files(fe: &FixtureEntry) -> Result<(), TestpitError> {
    let dir = fe.fixture_dir();
    if !dir.is_dir() {
        return Ok(());
    }
    let mut expected = BTreeSet::new();
    expected.insert("capture.json".to_owned());
    for (p, _) in &fe.manifest.inputs {
        expected.insert(p.clone());
    }
    for (p, _) in &fe.manifest.outputs {
        expected.insert(p.clone());
    }
    if let Some(s) = &fe.manifest.seeds {
        expected.insert(s.clone());
    }
    if let Some(s) = &fe.manifest.supersedes {
        expected.insert(s.clone());
    }
    let mut actual = Vec::new();
    collect_rel_files(&dir, &dir, &mut actual).map_err(|e| {
        r110(fe.id(), &dir.display().to_string(), format!("walk fixture dir: {e}"))
    })?;
    for rel in actual {
        if !expected.contains(&rel) {
            return Err(TestpitError::capture(
                CaptureError::Unlisted,
                fe.id(),
                dir.join(&rel).display().to_string(),
                format!("unlisted file `{rel}` not named in MANIFEST.json"),
            ));
        }
    }
    Ok(())
}

// ----------------------------------------------------------------------------- Verification

/// Immutable file map `(relative_path -> raw bytes)` for inputs or outputs.
pub type FixtureFiles = BTreeMap<String, Vec<u8>>;

/// A verified fixture ready for deterministic replay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedFixture {
    pub entry: FixtureEntry,
    pub capture: Option<OracleCaptureRecord>,
    pub capture_id: Option<Digest32>,
    pub inputs: FixtureFiles,
    pub outputs: FixtureFiles,
}

fn is_self_oracle_command(cmd: &str, platform: &str) -> bool {
    let c = cmd.to_ascii_lowercase();
    let p = platform.to_ascii_lowercase();
    let markers = [
        "fforest",
        "franken_forestry",
        "xtask",
        "target/debug",
        "target/release",
        ".rch-target",
        "planning/repro",
        "cpython",
        "python3",
        "python ",
        "cargo run",
    ];
    markers.iter().any(|m| c.contains(m) || p.contains(m))
}

/// Verify one fixture entry in BD-271's exact 8-step check order (first failure wins).
pub fn verify(
    e: &FixtureEntry,
    stack: &StackLock,
    sources: &SourceRegistry,
) -> Result<VerifiedFixture, TestpitError> {
    let base = e.base_dir();

    // Planted roots carry SHA-256s with capture = null; Missing applies only to oracle roots.
    if e.kind == RootKind::Planted && e.manifest.capture.is_none() {
        let inputs = read_and_check_files(e.id(), &base, &e.manifest.inputs)?;
        let outputs = read_and_check_files(e.id(), &base, &e.manifest.outputs)?;
        return Ok(VerifiedFixture {
            entry: e.clone(),
            capture: None,
            capture_id: None,
            inputs,
            outputs,
        });
    }

    // 1. Capture present (oracle roots).
    let cap_path = e.capture_path();
    let cap_path_str = cap_path.display().to_string();
    if e.manifest.capture.is_none() {
        return Err(TestpitError::capture(
            CaptureError::Missing,
            e.id(),
            &cap_path_str,
            "oracle root entry has null capture digest",
        ));
    }
    let cap_bytes = match fs::read(&cap_path) {
        Ok(b) if !b.is_empty() => b,
        _ => {
            return Err(TestpitError::capture(
                CaptureError::Missing,
                e.id(),
                &cap_path_str,
                "capture file missing or empty",
            ));
        }
    };

    // 2. Canonical P-8 decode + capture digest check (218).
    let rec = OracleCaptureRecord::from_p8(&cap_bytes)
        .map_err(|err| r218(e.id(), &cap_path_str, err.to_string()))?;
    let cap_id = OracleCaptureRecord::id_of_bytes(&cap_bytes);
    if let Some(expected_cap_id) = e.manifest.capture
        && cap_id != expected_cap_id
    {
        return Err(r218(
            e.id(),
            &cap_path_str,
            format!("capture digest {cap_id} != manifest.capture {expected_cap_id}"),
        ));
    }

    // 3. Shape: Tool requires tool_sha256, Published forbids it (Malformed, exit 8, no code).
    if !rec.has_valid_tool_sha_shape() {
        return Err(TestpitError::capture(
            CaptureError::Malformed,
            e.id(),
            &cap_path_str,
            "Tool capture requires tool_sha256; Published capture must have tool_sha256 = null",
        ));
    }

    // 4. Not a self-oracle (SelfOracle, exit 8, no code).
    if is_self_oracle_command(&rec.command, &rec.platform) {
        return Err(TestpitError::capture(
            CaptureError::SelfOracle,
            e.id(),
            &cap_path_str,
            format!("self-oracle or repro command rejected: `{}`", rec.command),
        ));
    }
    let tool_row = match &rec.oracle {
        OracleId::Tool { row } => {
            let Some(srow) = stack.get(row) else {
                return Err(TestpitError::capture(
                    CaptureError::SelfOracle,
                    e.id(),
                    &cap_path_str,
                    format!("unknown stack row `{row}`"),
                ));
            };
            if srow.posture != "Oracle" || !row.starts_with("FF-ORA-") {
                return Err(TestpitError::capture(
                    CaptureError::SelfOracle,
                    e.id(),
                    &cap_path_str,
                    format!("row `{row}` is not an FF-ORA Oracle row (posture={})", srow.posture),
                ));
            }
            Some(srow)
        }
        OracleId::Published { source } => {
            if !sources.contains(source.as_str()) {
                return Err(TestpitError::capture(
                    CaptureError::SelfOracle,
                    e.id(),
                    &cap_path_str,
                    format!("Published source `{}` is not registered in sources.toml", source.as_str()),
                ));
            }
            None
        }
    };

    // 5. Pinned tool (526, exit 6).
    if let Some(srow) = tool_row {
        let Some(pin) = &srow.tool_pin else {
            return Err(r526(
                e.id(),
                &cap_path_str,
                format!("FF-ORA row `{}` has no Tool pin", srow.id),
            ));
        };
        if rec.version != pin.ver {
            return Err(r526(
                e.id(),
                &cap_path_str,
                format!(
                    "oracle version `{}` != pinned `{}` for {}",
                    rec.version, pin.ver, srow.id
                ),
            ));
        }
        if rec.tool_sha256 != pin.sum || pin.sum.is_none() {
            return Err(r526(
                e.id(),
                &cap_path_str,
                format!("oracle tool_sha256 differs from pinned sum for {}", srow.id),
            ));
        }
    }

    // 6. Inputs digest (218).
    let inputs = read_and_check_files(e.id(), &base, &e.manifest.inputs)?;
    let in_pairs: Vec<(&str, Sha256)> = e
        .manifest
        .inputs
        .iter()
        .map(|(p, _)| (p.as_str(), sha256(&inputs[p])))
        .collect();
    let got_inputs = oracle_inputs_digest(&in_pairs)
        .map_err(|err| r218(e.id(), &cap_path_str, err.to_string()))?;
    if got_inputs != rec.inputs {
        return Err(r218(
            e.id(),
            &cap_path_str,
            format!("recomputed inputs digest {got_inputs} != capture.inputs {}", rec.inputs),
        ));
    }

    // 7. Outputs digest (218).
    let outputs = read_and_check_files(e.id(), &base, &e.manifest.outputs)?;
    let out_pairs: Vec<(&str, Sha256)> = e
        .manifest
        .outputs
        .iter()
        .map(|(p, _)| (p.as_str(), sha256(&outputs[p])))
        .collect();
    let got_outputs = oracle_outputs_digest(&out_pairs)
        .map_err(|err| r218(e.id(), &cap_path_str, err.to_string()))?;
    if got_outputs != rec.outputs {
        return Err(r218(
            e.id(),
            &cap_path_str,
            format!("recomputed outputs digest {got_outputs} != capture.outputs {}", rec.outputs),
        ));
    }

    // 8. Regeneration governance (UnreviewedRegeneration, exit 8, no code).
    if let Some(sup_rel) = &e.manifest.supersedes {
        let sup_path = base.join(sup_rel);
        let Some(reviewer) = &rec.reviewed_by else {
            return Err(TestpitError::capture(
                CaptureError::UnreviewedRegeneration,
                e.id(),
                &cap_path_str,
                "regenerated capture requires reviewed_by",
            ));
        };
        if reviewer == &rec.captured_by {
            return Err(TestpitError::capture(
                CaptureError::UnreviewedRegeneration,
                e.id(),
                &cap_path_str,
                "regenerated capture reviewer must differ from captured_by",
            ));
        }
        if !sup_path.is_file() {
            return Err(TestpitError::capture(
                CaptureError::UnreviewedRegeneration,
                e.id(),
                sup_path.display().to_string(),
                "superseded capture must remain present on disk",
            ));
        }
    }

    // If seeds.json is declared, verify it is listed in inputs and parses cleanly.
    if let Some(seeds_rel) = &e.manifest.seeds {
        let Some(seed_bytes) = inputs.get(seeds_rel) else {
            return Err(r218(
                e.id(),
                &cap_path_str,
                format!("seeds `{seeds_rel}` must be listed in capture inputs"),
            ));
        };
        let _ = SeedsFile::from_p8(seed_bytes)
            .map_err(|err| r218(e.id(), seeds_rel, err.to_string()))?;
    }

    Ok(VerifiedFixture {
        entry: e.clone(),
        capture: Some(rec),
        capture_id: Some(cap_id),
        inputs,
        outputs,
    })
}

fn read_and_check_files(
    fixture: &str,
    base: &Path,
    listed: &[(String, Sha256)],
) -> Result<FixtureFiles, TestpitError> {
    let mut map = FixtureFiles::new();
    for (rel, expected_sha) in listed {
        let full = base.join(rel);
        let full_str = full.display().to_string();
        let bytes = fs::read(&full)
            .map_err(|e| r218(fixture, &full_str, format!("missing fixture file `{rel}`: {e}")))?;
        let got = sha256(&bytes);
        if got != *expected_sha {
            return Err(r218(
                fixture,
                &full_str,
                format!("SHA-256 mismatch on `{rel}`: got {got}, expected {expected_sha}"),
            ));
        }
        map.insert(rel.clone(), bytes);
    }
    Ok(map)
}

/// Per-outcome counts returned by [`verify_root`] (fed into GATE-ORACLE-01 results).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VerifyReport {
    pub verified: usize,
    pub missing: usize,
    pub self_oracle: usize,
    pub malformed: usize,
    pub unlisted: usize,
    pub unreviewed_regeneration: usize,
    pub digest_mismatch_218: usize,
    pub tool_unpinned_526: usize,
    pub outcomes: Vec<(String, Result<Digest32, TestpitError>)>,
}

impl VerifyReport {
    pub fn worst_exit(&self) -> u8 {
        let mut code = 0u8;
        for (_, res) in &self.outcomes {
            if let Err(err) = res {
                code = worst_exit(code, err.exit_code());
            }
        }
        code
    }

    pub fn is_clean(&self) -> bool {
        self.worst_exit() == 0
    }
}

/// Verify every entry in `<root>/MANIFEST.json`, accumulating exact per-outcome counts.
pub fn verify_root(
    root: &Path,
    stack: &StackLock,
    sources: &SourceRegistry,
) -> Result<VerifyReport, TestpitError> {
    verify_root_with_kind(root, RootKind::Oracle, stack, sources)
}

/// Verify every entry in `<root>/MANIFEST.json` for a given `RootKind`.
pub fn verify_root_with_kind(
    root: &Path,
    kind: RootKind,
    stack: &StackLock,
    sources: &SourceRegistry,
) -> Result<VerifyReport, TestpitError> {
    let manifest_path = root.join("MANIFEST.json");
    let mp_str = manifest_path.display().to_string();
    let bytes = fs::read(&manifest_path)
        .map_err(|e| r110("<manifest>", &mp_str, format!("read MANIFEST.json: {e}")))?;
    let entries: Vec<ManifestEntry> =
        canonical::from_bytes(&bytes).map_err(|e| r218("<manifest>", &mp_str, e.to_string()))?;

    let mut report = VerifyReport::default();
    for entry in entries {
        let fe = FixtureEntry {
            root: root.to_path_buf(),
            kind,
            manifest: entry,
        };
        let id = fe.id().to_owned();
        if let Err(err) = check_unlisted_files(&fe) {
            report.unlisted += 1;
            report.outcomes.push((id, Err(err)));
            continue;
        }
        match verify(&fe, stack, sources) {
            Ok(v) => {
                report.verified += 1;
                let d = v.capture_id.unwrap_or_else(|| {
                    Digest32::derive("FMT-ORACLE-1/planted", id.as_bytes())
                });
                report.outcomes.push((id, Ok(d)));
            }
            Err(err) => {
                match &err {
                    TestpitError::Capture { kind, .. } => match kind {
                        CaptureError::Missing => report.missing += 1,
                        CaptureError::SelfOracle => report.self_oracle += 1,
                        CaptureError::Malformed => report.malformed += 1,
                        CaptureError::Unlisted => report.unlisted += 1,
                        CaptureError::UnreviewedRegeneration => report.unreviewed_regeneration += 1,
                    },
                    TestpitError::Refusal { refusal, .. } => match refusal.code().0 {
                        218 => report.digest_mismatch_218 += 1,
                        526 => report.tool_unpinned_526 += 1,
                        _ => report.digest_mismatch_218 += 1,
                    },
                }
                report.outcomes.push((id, Err(err)));
            }
        }
    }
    Ok(report)
}

// ----------------------------------------------------------------------------- Seeds & Replay

/// P-8 `seeds.json` (`{replicates: [u32, ...], seed_root: <32 lowercase hex chars>}`; B3D-WP-08-15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedsFile {
    pub seed_root: [u8; 16],
    pub replicates: Vec<u32>,
}

impl SeedsFile {
    pub fn to_p8(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::to_bytes(self)
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        canonical::from_bytes(bytes)
    }

    /// Decode the 16-byte `seed_root` into a `PhiloxKey` (`seed: u64`, `kernel: u32`, `tile: u32` LE).
    pub fn philox_root(&self) -> PhiloxKey {
        let seed = u64::from_le_bytes(self.seed_root[0..8].try_into().expect("8 bytes"));
        let kernel = u32::from_le_bytes(self.seed_root[8..12].try_into().expect("4 bytes"));
        let tile = u32::from_le_bytes(self.seed_root[12..16].try_into().expect("4 bytes"));
        PhiloxKey { seed, kernel, tile }
    }

    /// Construct a 16-byte `seed_root` from a `PhiloxKey`.
    pub fn from_philox(key: PhiloxKey, replicates: Vec<u32>) -> Self {
        let mut seed_root = [0u8; 16];
        seed_root[0..8].copy_from_slice(&key.seed.to_le_bytes());
        seed_root[8..12].copy_from_slice(&key.kernel.to_le_bytes());
        seed_root[12..16].copy_from_slice(&key.tile.to_le_bytes());
        Self {
            seed_root,
            replicates,
        }
    }
}

impl Canonical for SeedsFile {
    fn to_value(&self) -> Value {
        obj([
            ("replicates", self.replicates.to_value()),
            ("seed_root", canonical::hex_bytes(&self.seed_root)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["replicates", "seed_root"])?;
        let raw = canonical::read_hex_bytes(value.get("seed_root").expect("validated"))?;
        let seed_root: [u8; 16] = raw
            .try_into()
            .map_err(|_| CanonicalError::new(0, "seed_root must be 16 bytes (32 hex chars)"))?;
        let replicates: Vec<u32> = Canonical::from_value(value.get("replicates").expect("validated"))?;
        Ok(Self {
            seed_root,
            replicates,
        })
    }
}

/// Candidate replay harness invoked by [`replay`]. Never spawns an oracle tool.
pub trait ReplayHarness {
    fn name(&self) -> &'static str;
    fn run(&self, inputs: &FixtureFiles, key: Option<PhiloxKey>) -> Result<FixtureFiles, Refusal>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReplayReport {
    pub fixture_id: String,
    pub harness: String,
    pub outputs_digest: Digest32,
    pub max_abs_diff: f64,
    pub tolerance: Option<f64>,
}

/// Replay `v` through `h` and compare outputs to captured outputs exactly (or within declared
/// numeric tolerance in MANIFEST). Any mismatch refuses `FFOREST-REF-218` (exit 8).
pub fn replay(v: &VerifiedFixture, h: &dyn ReplayHarness) -> Result<ReplayReport, TestpitError> {
    let fid = v.entry.id();
    let (declared_harness, tol) = v
        .entry
        .harness_name_and_tol()
        .ok_or_else(|| r110(fid, "<replay>", "MANIFEST entry declares no replay harness"))?;
    if declared_harness != h.name() {
        return Err(r110(
            fid,
            "<replay>",
            format!("harness mismatch: manifest `{declared_harness}`, got `{}`", h.name()),
        ));
    }
    let key = match &v.entry.manifest.seeds {
        Some(rel) => {
            let bytes = v
                .inputs
                .get(rel)
                .ok_or_else(|| r218(fid, rel, "seeds.json missing from inputs"))?;
            let seeds = SeedsFile::from_p8(bytes)
                .map_err(|e| r218(fid, rel, e.to_string()))?;
            Some(seeds.philox_root())
        }
        None => None,
    };

    let produced = h
        .run(&v.inputs, key)
        .map_err(|r| TestpitError::refusal(r, fid, h.name(), "replay harness refused"))?;

    if produced.len() != v.outputs.len() {
        return Err(r218(
            fid,
            h.name(),
            format!(
                "replayed output file count {} != captured {}",
                produced.len(),
                v.outputs.len()
            ),
        ));
    }

    let mut max_abs_diff = 0.0f64;
    for (path, expected_bytes) in &v.outputs {
        let Some(actual_bytes) = produced.get(path) else {
            return Err(r218(fid, path, "replayed output missing expected file"));
        };
        if actual_bytes == expected_bytes {
            continue;
        }
        let Some(limit) = tol else {
            return Err(r218(
                fid,
                path,
                format!("replayed output `{path}` differs from captured bytes"),
            ));
        };
        let diff = compare_numeric_json(expected_bytes, actual_bytes)
            .ok_or_else(|| r218(fid, path, "non-numeric mismatch under tolerance replay"))?;
        if diff > limit {
            return Err(r218(
                fid,
                path,
                format!("replayed output `{path}` abs diff {diff} exceeds tolerance {limit}"),
            ));
        }
        if diff > max_abs_diff {
            max_abs_diff = diff;
        }
    }

    let out_pairs: Vec<(&str, Sha256)> = produced
        .iter()
        .map(|(p, b)| (p.as_str(), sha256(b)))
        .collect();
    let outputs_digest = oracle_outputs_digest(&out_pairs)
        .map_err(|e| r218(fid, h.name(), e.to_string()))?;

    Ok(ReplayReport {
        fixture_id: fid.to_owned(),
        harness: h.name().to_owned(),
        outputs_digest,
        max_abs_diff,
        tolerance: tol,
    })
}

fn compare_numeric_json(a: &[u8], b: &[u8]) -> Option<f64> {
    let va = canonical::decode(a).ok()?;
    let vb = canonical::decode(b).ok()?;
    max_json_diff(&va, &vb)
}

fn max_json_diff(a: &Value, b: &Value) -> Option<f64> {
    match (a, b) {
        (Value::Float(x), Value::Float(y)) => Some((x - y).abs()),
        (Value::Int(x), Value::Int(y)) => Some((*x as f64 - *y as f64).abs()),
        (Value::Float(x), Value::Int(y)) => Some((x - *y as f64).abs()),
        (Value::Int(x), Value::Float(y)) => Some((*x as f64 - y).abs()),
        (Value::Array(xs), Value::Array(ys)) if xs.len() == ys.len() => {
            let mut max_d = 0.0f64;
            for (x, y) in xs.iter().zip(ys.iter()) {
                let d = max_json_diff(x, y)?;
                if d > max_d {
                    max_d = d;
                }
            }
            Some(max_d)
        }
        (Value::Object(xs), Value::Object(ys)) if xs.len() == ys.len() => {
            let mut max_d = 0.0f64;
            for ((kx, vx), (ky, vy)) in xs.iter().zip(ys.iter()) {
                if kx != ky {
                    return None;
                }
                let d = max_json_diff(vx, vy)?;
                if d > max_d {
                    max_d = d;
                }
            }
            Some(max_d)
        }
        (x, y) if x == y => Some(0.0),
        _ => None,
    }
}

/// Built-in GATE-TIME-01 calendar harness (`fforest-core::time`, B3D-WP-01b-14).
///
/// Expects input `range.json` (`{"from":"YYYY-MM-DD","to":"YYYY-MM-DD"}`) and replays the
/// exact `[iso, days_since_epoch, weekday, day_of_year, days_in_month, is_leap]` table into
/// `calendar_oracle.json` (matching sqlite3's GATE-TIME-01 output schema row-for-row).
pub struct CalendarHarness;

impl CalendarHarness {
    pub fn generate_rows(from: CivilDate, to: CivilDate) -> Result<Vec<u8>, Refusal> {
        let mut rows = Vec::new();
        let mut cur = from;
        while cur <= to {
            let y = cur.year();
            let m = cur.month();
            let row = Value::Array(vec![
                Value::str(cur.to_string()),
                Value::Int(i128::from(cur.days_from_epoch())),
                Value::Int(i128::from(cur.weekday())),
                Value::Int(i128::from(cur.day_of_year())),
                Value::Int(i128::from(days_in_month(y, m).expect("valid civil month"))),
                Value::Int(i128::from(i32::from(is_leap_year(y)))),
            ]);
            rows.push(row);
            if cur == to {
                break;
            }
            cur = cur
                .checked_add_days(1)
                .ok_or_else(|| Refusal::at(REF_218, "calendar.range").expect("218"))?;
        }
        canonical::encode(&Value::Array(rows))
            .map_err(|_| Refusal::at(REF_218, "calendar.encode").expect("218"))
    }
}

impl ReplayHarness for CalendarHarness {
    fn name(&self) -> &'static str {
        "calendar_time"
    }

    fn run(&self, inputs: &FixtureFiles, _key: Option<PhiloxKey>) -> Result<FixtureFiles, Refusal> {
        let range_bytes = inputs
            .get("range.json")
            .ok_or_else(|| Refusal::at(REF_218, "calendar.range").expect("218"))?;
        let val = canonical::decode(range_bytes)
            .map_err(|_| Refusal::at(REF_218, "calendar.range").expect("218"))?;
        let from_s = val
            .get("from")
            .and_then(Value::as_str)
            .ok_or_else(|| Refusal::at(REF_218, "calendar.from").expect("218"))?;
        let to_s = val
            .get("to")
            .and_then(Value::as_str)
            .ok_or_else(|| Refusal::at(REF_218, "calendar.to").expect("218"))?;
        let out_name = val
            .get("output")
            .and_then(Value::as_str)
            .unwrap_or("calendar_oracle.json");
        let parse_iso = |s: &str| -> Result<CivilDate, Refusal> {
            let mut it = s.split('-');
            let y: i32 = it
                .next()
                .and_then(|x| x.parse().ok())
                .ok_or_else(|| Refusal::at(REF_218, "calendar.iso").expect("218"))?;
            let m: u8 = it
                .next()
                .and_then(|x| x.parse().ok())
                .ok_or_else(|| Refusal::at(REF_218, "calendar.iso").expect("218"))?;
            let d: u8 = it
                .next()
                .and_then(|x| x.parse().ok())
                .ok_or_else(|| Refusal::at(REF_218, "calendar.iso").expect("218"))?;
            CivilDate::new(y, m, d)
                .map_err(|_| Refusal::at(REF_218, "calendar.date").expect("218"))
        };
        let from = parse_iso(from_s)?;
        let to = parse_iso(to_s)?;
        let bytes = Self::generate_rows(from, to)?;
        let mut out = FixtureFiles::new();
        out.insert(out_name.to_owned(), bytes);
        Ok(out)
    }
}

/// Look up a built-in testpit replay harness by name.
pub fn builtin_harness(name: &str) -> Option<Box<dyn ReplayHarness>> {
    match name {
        "calendar_time" => Some(Box::new(CalendarHarness)),
        _ => None,
    }
}

/// Layer-T RAII scratch fixture root for integration tests (`testpit_seeded_replay`).
#[derive(Debug)]
pub struct ScratchFixtureRoot(PathBuf);

impl ScratchFixtureRoot {
    pub fn new(tag: &str, files: &[(&str, &[u8])]) -> Result<Self, TestpitError> {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "fforest-testpit-{tag}-{}-{n}",
            std::process::id()
        ));
        if root.exists() {
            let _ = fs::remove_dir_all(&root);
        }
        fs::create_dir_all(&root)
            .map_err(|e| TestpitError::capture(CaptureError::Malformed, tag, "", e.to_string()))?;
        let out = Self(root);
        for &(rel, bytes) in files {
            out.write_file(rel, bytes)?;
        }
        Ok(out)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn write_file(&self, rel: &str, bytes: &[u8]) -> Result<(), TestpitError> {
        if !is_safe_rel_path(rel) {
            return Err(TestpitError::capture(
                CaptureError::Malformed,
                "",
                rel,
                "unsafe relative scratch path",
            ));
        }
        let path = self.0.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                TestpitError::capture(CaptureError::Malformed, "", rel, e.to_string())
            })?;
        }
        fs::write(&path, bytes)
            .map_err(|e| TestpitError::capture(CaptureError::Malformed, "", rel, e.to_string()))
    }
}

impl Drop for ScratchFixtureRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Layer-T CLI entry point backing `examples/testpit_probe.rs` (`e2e/testpit.sh`).
pub fn run_probe_cli() -> std::process::ExitCode {
    use std::process::ExitCode;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag_val = |flag: &str| -> Option<String> {
        args.windows(2)
            .find(|w| w[0] == flag)
            .map(|w| w[1].clone())
    };
    let print_json = |v: &Value| {
        let bytes = canonical::encode(v).expect("probe P-8 encode");
        println!("{}", String::from_utf8(bytes).expect("utf-8"));
    };
    let load_stack = |root: &Path, explicit: Option<String>| -> Result<StackLock, u8> {
        let candidates = [
            explicit.map(PathBuf::from),
            Some(root.join("franken-stack.lock")),
            Some(PathBuf::from("franken-stack.lock")),
        ];
        for cand in candidates.into_iter().flatten() {
            if cand.is_file() {
                return StackLock::load(&cand).map_err(|e| {
                    eprintln!("{e}");
                    e.exit_code()
                });
            }
        }
        Ok(StackLock::default())
    };
    let load_sources = |root: &Path, explicit: Option<String>| -> Result<SourceRegistry, u8> {
        let candidates = [
            explicit.map(PathBuf::from),
            Some(root.join("sources.toml")),
            Some(PathBuf::from("registries/sources.toml")),
        ];
        for cand in candidates.into_iter().flatten() {
            if cand.is_file() {
                return SourceRegistry::load(&cand).map_err(|e| {
                    eprintln!("{e}");
                    e.exit_code()
                });
            }
        }
        Ok(SourceRegistry::default())
    };

    let Some(verb) = args.first().map(String::as_str) else {
        eprintln!("FFOREST-REF-110 usage: testpit_probe <list|verify|replay> --root <dir> [--fixture <id>]");
        return ExitCode::from(2);
    };
    let Some(root_s) = flag_val("--root") else {
        eprintln!("FFOREST-REF-110 missing --root <dir>");
        return ExitCode::from(2);
    };
    let root = PathBuf::from(&root_s);
    let fixture_filter = flag_val("--fixture");
    let kind = match flag_val("--kind").as_deref() {
        None | Some("oracle") => RootKind::Oracle,
        Some("planted") => RootKind::Planted,
        Some(other) => {
            eprintln!("FFOREST-REF-110 unknown --kind `{other}`");
            return ExitCode::from(2);
        }
    };

    match verb {
        "list" => match list_with_kind(&root, kind) {
            Ok(entries) => {
                let mut count = 0usize;
                for e in &entries {
                    if let Some(f) = &fixture_filter
                        && e.id() != f
                    {
                        continue;
                    }
                    count += 1;
                    print_json(&Value::object([
                        (
                            "capture",
                            e.manifest
                                .capture
                                .map_or(Value::Null, |d| Value::str(d.to_hex())),
                        ),
                        (
                            "harness",
                            e.manifest
                                .harness
                                .as_deref()
                                .map_or(Value::Null, Value::str),
                        ),
                        ("id", Value::str(e.id())),
                        ("inputs", Value::Int(e.manifest.inputs.len() as i128)),
                        ("outputs", Value::Int(e.manifest.outputs.len() as i128)),
                    ]));
                }
                print_json(&Value::object([
                    ("count", Value::Int(count as i128)),
                    ("summary", Value::str("list")),
                ]));
                ExitCode::from(0)
            }
            Err(err) => {
                print_json(&Value::object([
                    (
                        "capture_error",
                        err.capture_kind()
                            .map_or(Value::Null, |k| Value::str(k.as_str())),
                    ),
                    (
                        "code",
                        err.refusal_code()
                            .map_or(Value::Null, |c| Value::Int(i128::from(c))),
                    ),
                    ("exit", Value::Int(i128::from(err.exit_code()))),
                    ("status", Value::str("error")),
                ]));
                ExitCode::from(err.exit_code())
            }
        },
        "verify" => {
            let stack = match load_stack(&root, flag_val("--stack")) {
                Ok(s) => s,
                Err(code) => return ExitCode::from(code),
            };
            let sources = match load_sources(&root, flag_val("--sources")) {
                Ok(s) => s,
                Err(code) => return ExitCode::from(code),
            };
            let report = match verify_root_with_kind(&root, kind, &stack, &sources) {
                Ok(r) => r,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(err.exit_code());
                }
            };
            let mut exit = 0u8;
            for (fid, res) in &report.outcomes {
                if let Some(f) = &fixture_filter
                    && fid != f
                {
                    continue;
                }
                match res {
                    Ok(digest) => print_json(&Value::object([
                        ("digest", Value::str(digest.to_hex())),
                        ("id", Value::str(fid)),
                        ("status", Value::str("verified")),
                    ])),
                    Err(err) => {
                        exit = worst_exit(exit, err.exit_code());
                        print_json(&Value::object([
                            (
                                "capture_error",
                                err.capture_kind()
                                    .map_or(Value::Null, |k| Value::str(k.as_str())),
                            ),
                            (
                                "code",
                                err.refusal_code()
                                    .map_or(Value::Null, |c| Value::Int(i128::from(c))),
                            ),
                            ("exit", Value::Int(i128::from(err.exit_code()))),
                            ("id", Value::str(fid)),
                            ("status", Value::str("rejected")),
                        ]));
                    }
                }
            }
            print_json(&Value::object([
                (
                    "digest_mismatch_218",
                    Value::Int(report.digest_mismatch_218 as i128),
                ),
                ("malformed", Value::Int(report.malformed as i128)),
                ("missing", Value::Int(report.missing as i128)),
                ("self_oracle", Value::Int(report.self_oracle as i128)),
                ("summary", Value::str("verify")),
                (
                    "tool_unpinned_526",
                    Value::Int(report.tool_unpinned_526 as i128),
                ),
                ("unlisted", Value::Int(report.unlisted as i128)),
                (
                    "unreviewed_regeneration",
                    Value::Int(report.unreviewed_regeneration as i128),
                ),
                ("verified", Value::Int(report.verified as i128)),
            ]));
            ExitCode::from(exit)
        }
        "replay" => {
            let stack = match load_stack(&root, flag_val("--stack")) {
                Ok(s) => s,
                Err(code) => return ExitCode::from(code),
            };
            let sources = match load_sources(&root, flag_val("--sources")) {
                Ok(s) => s,
                Err(code) => return ExitCode::from(code),
            };
            let entries = match list_with_kind(&root, kind) {
                Ok(e) => e,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(err.exit_code());
                }
            };
            let mut exit = 0u8;
            let mut replayed = 0usize;
            for entry in &entries {
                if let Some(f) = &fixture_filter
                    && entry.id() != f
                {
                    continue;
                }
                let verified = match verify(entry, &stack, &sources) {
                    Ok(v) => v,
                    Err(err) => {
                        exit = worst_exit(exit, err.exit_code());
                        print_json(&Value::object([
                            ("exit", Value::Int(i128::from(err.exit_code()))),
                            ("id", Value::str(entry.id())),
                            ("status", Value::str("verify_failed")),
                        ]));
                        continue;
                    }
                };
                let Some((hname, _)) = entry.harness_name_and_tol() else {
                    continue;
                };
                let Some(harness) = builtin_harness(hname) else {
                    eprintln!("FFOREST-REF-110 unknown harness `{hname}`");
                    exit = worst_exit(exit, 2);
                    continue;
                };
                match replay(&verified, harness.as_ref()) {
                    Ok(rep) => {
                        replayed += 1;
                        print_json(&Value::object([
                            ("harness", Value::str(&rep.harness)),
                            ("id", Value::str(&rep.fixture_id)),
                            ("outputs_digest", Value::str(rep.outputs_digest.to_hex())),
                            ("status", Value::str("replayed")),
                        ]));
                    }
                    Err(err) => {
                        exit = worst_exit(exit, err.exit_code());
                        print_json(&Value::object([
                            (
                                "code",
                                err.refusal_code()
                                    .map_or(Value::Null, |c| Value::Int(i128::from(c))),
                            ),
                            ("exit", Value::Int(i128::from(err.exit_code()))),
                            ("id", Value::str(entry.id())),
                            ("status", Value::str("replay_failed")),
                        ]));
                    }
                }
            }
            print_json(&Value::object([
                ("replayed", Value::Int(replayed as i128)),
                ("summary", Value::str("replay")),
            ]));
            ExitCode::from(exit)
        }
        _ => {
            eprintln!("FFOREST-REF-110 unknown verb `{verb}`");
            ExitCode::from(2)
        }
    }
}

/// Layer-T CLI entry point for `examples/seqpit_probe.rs` (BD-275, INV-CX-1).
pub fn run_seqpit_probe_cli() -> i32 {
    let args: Vec<String> = std::env::args().collect();
    let fixture = args.get(1).map(String::as_str).unwrap_or("atoms");
    match crate::monitors::seqpit::run_seqpit_probe_fixture(fixture) {
        Ok(json) => {
            println!("{json}");
            0
        }
        Err(msg) => {
            eprintln!("{msg}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::data_contract::{LicenceSet, LicenceTierKey};
    use fforest_core::ids::{BeadId, PersonId, RoleId, SessionId, SourceId};
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::time::ForestTime;

    fn tmp_dir(tag: &str) -> PathBuf {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/tmp_testpit")
            .join(format!("{tag}-{}", std::process::id()));
        if base.exists() {
            let _ = fs::remove_dir_all(&base);
        }
        fs::create_dir_all(&base).expect("mkdir tmp");
        base
    }

    fn sample_stack() -> StackLock {
        let toml = b"\
[[foundation]]
id = \"FF-ORA-SQLITE3\"
repo = \"sqlite3\"
posture = \"Oracle\"
crates = []
features = []
confined_to = [\"fixtures\"]
licence_text_header = \"none\"
exit_condition = \"none\"
[foundation.pin]
kind = \"Tool\"
ver = \"sqlite3 3.54.0 2026-04-09 12:25:13 8fa8248e303219400c646a885e36dfc52eae33d83f4412e3f369b2be5373aapl (64-bit)\"
sum = \"9496b9de74d2a79ff94cf83b79d9a2ac34fccf3db0c6c0ff052e23b78ec1e044\"
[[foundation]]
id = \"FF-SIM-00\"
repo = \"frankensim\"
posture = \"Lift\"
closure = \"Main\"
crates = [\"fs-*\"]
features = []
confined_to = []
licence_text_header = \"MIT\"
exit_condition = \"permanent\"
[foundation.pin]
kind = \"CratesIo\"
exact = \"=0.1.0\"
";
        StackLock::parse("stack.toml", toml).unwrap()
    }

    fn sample_sources() -> SourceRegistry {
        let toml = b"\
[[source]]
id = \"usfs.fia.evalidator\"
";
        SourceRegistry::parse("sources.toml", toml).unwrap()
    }

    fn public_t1() -> LicenceSet {
        let mut lic = LicenceSet::empty();
        lic.tiers.insert(LicenceTierKey::T1);
        lic
    }

    #[allow(clippy::too_many_arguments)]
    fn write_tool_fixture(
        root: &Path,
        id: &str,
        inputs: &[(&str, &[u8])],
        outputs: &[(&str, &[u8])],
        seeds: Option<&str>,
        harness: Option<&str>,
        supersedes: Option<&str>,
        reviewed_by: Option<fforest_core::ids::Principal>,
    ) -> ManifestEntry {
        let dir = root.join(id);
        fs::create_dir_all(&dir).unwrap();
        let mut in_pairs = Vec::new();
        for &(rel, bytes) in inputs {
            let p = dir.join(rel);
            if let Some(parent) = p.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(&p, bytes).unwrap();
            in_pairs.push((rel.to_owned(), sha256(bytes)));
        }
        in_pairs.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        let mut out_pairs = Vec::new();
        for &(rel, bytes) in outputs {
            let p = dir.join(rel);
            if let Some(parent) = p.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(&p, bytes).unwrap();
            out_pairs.push((rel.to_owned(), sha256(bytes)));
        }
        out_pairs.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));

        let in_refs: Vec<(&str, Sha256)> = in_pairs.iter().map(|(p, h)| (p.as_str(), *h)).collect();
        let out_refs: Vec<(&str, Sha256)> = out_pairs.iter().map(|(p, h)| (p.as_str(), *h)).collect();
        let rec = OracleCaptureRecord {
            oracle: OracleId::Tool {
                row: "FF-ORA-SQLITE3".into(),
            },
            tool_sha256: Some(
                Sha256::from_hex_full(
                    "9496b9de74d2a79ff94cf83b79d9a2ac34fccf3db0c6c0ff052e23b78ec1e044",
                )
                .unwrap(),
            ),
            version: "sqlite3 3.54.0 2026-04-09 12:25:13 8fa8248e303219400c646a885e36dfc52eae33d83f4412e3f369b2be5373aapl (64-bit)".into(),
            platform: "linux-x86_64/gcc 13.2".into(),
            inputs: oracle_inputs_digest(&in_refs).unwrap(),
            outputs: oracle_outputs_digest(&out_refs).unwrap(),
            command: "/usr/bin/sqlite3 :memory: <query.sql>".into(),
            captured_by: fforest_core::ids::Principal::Agent {
                program: "lab-capture".into(),
                model: "offline".into(),
                version: "1".into(),
                session: SessionId::new("sess-1").unwrap(),
            },
            reviewed_by,
            captured_at: ForestTime::from_micros(1_796_377_075_309_379),
            licence: public_t1(),
            bead: BeadId::new("BD-271").unwrap(),
        };
        let cap_bytes = rec.to_p8().unwrap();
        let cap_id = OracleCaptureRecord::id_of_bytes(&cap_bytes);
        fs::write(dir.join("capture.json"), &cap_bytes).unwrap();
        ManifestEntry {
            id: id.to_owned(),
            capture: Some(cap_id),
            inputs: in_pairs,
            outputs: out_pairs,
            seeds: seeds.map(str::to_owned),
            harness: harness.map(str::to_owned),
            supersedes: supersedes.map(str::to_owned),
        }
    }

    fn write_manifest(root: &Path, entries: &[ManifestEntry]) {
        let bytes = canonical::to_bytes(&entries.to_vec()).unwrap();
        fs::write(root.join("MANIFEST.json"), bytes).unwrap();
    }

    #[test]
    fn tool_capture_verifies() {
        let root = tmp_dir("tool_ok");
        let e = write_tool_fixture(
            &root,
            "tool_a",
            &[("input/q.sql", b"SELECT 1;\n")],
            &[("output/out.txt", b"1\n")],
            None,
            None,
            None,
            None,
        );
        write_manifest(&root, &[e]);
        let entries = list(&root).unwrap();
        assert_eq!(entries.len(), 1);
        let v = verify(&entries[0], &sample_stack(), &sample_sources()).unwrap();
        assert!(v.capture.is_some());
        assert_eq!(v.outputs["output/out.txt"], b"1\n");
    }

    #[test]
    fn published_capture_verifies() {
        let root = tmp_dir("pub_ok");
        let dir = root.join("pub_a");
        fs::create_dir_all(&dir).unwrap();
        let out_bytes = b"state,vol\nGA,100\n";
        fs::write(dir.join("table.csv"), out_bytes).unwrap();
        let out_sha = sha256(out_bytes);
        let rec = OracleCaptureRecord {
            oracle: OracleId::Published {
                source: SourceId::new("usfs.fia.evalidator").unwrap(),
            },
            tool_sha256: None,
            version: "2026-Q1".into(),
            platform: "published-table".into(),
            inputs: oracle_inputs_digest(&[]).unwrap(),
            outputs: oracle_outputs_digest(&[("table.csv", out_sha)]).unwrap(),
            command: "published export".into(),
            captured_by: fforest_core::ids::Principal::Human {
                person: PersonId::new("alice").unwrap(),
                role: RoleId::new("curator").unwrap(),
            },
            reviewed_by: None,
            captured_at: ForestTime::from_micros(1_796_377_075_309_379),
            licence: public_t1(),
            bead: BeadId::new("BD-271").unwrap(),
        };
        let cap_bytes = rec.to_p8().unwrap();
        let cap_id = OracleCaptureRecord::id_of_bytes(&cap_bytes);
        fs::write(dir.join("capture.json"), &cap_bytes).unwrap();
        write_manifest(
            &root,
            &[ManifestEntry {
                id: "pub_a".into(),
                capture: Some(cap_id),
                inputs: vec![],
                outputs: vec![("table.csv".into(), out_sha)],
                seeds: None,
                harness: None,
                supersedes: None,
            }],
        );
        let entries = list(&root).unwrap();
        assert!(verify(&entries[0], &sample_stack(), &sample_sources()).is_ok());
    }

    #[test]
    fn offline_writer_capture_verifies_and_inputs_outputs_contexts() {
        let root = tmp_dir("offline_writer");
        let dir = root.join("fvs_like");
        fs::create_dir_all(dir.join("input")).unwrap();
        fs::create_dir_all(dir.join("output")).unwrap();
        let in_b = b"stand=1\n";
        let out_b = b"ba=120\n";
        fs::write(dir.join("input/stand.key"), in_b).unwrap();
        fs::write(dir.join("output/summary.csv"), out_b).unwrap();
        let in_d = oracle_inputs_digest(&[("input/stand.key", sha256(in_b))]).unwrap();
        let out_d = oracle_outputs_digest(&[("output/summary.csv", sha256(out_b))]).unwrap();
        // Hand-written canonical JSON from an independent offline lab writer.
        let raw = format!(
            r#"{{"bead":"BD-153","captured_at":1796377075309379,"captured_by":{{"Human":{{"person":"lab","role":"curator"}}}},"command":"/usr/bin/sqlite3 offline","inputs":"{in_d}","licence":{{"sources":{{}},"tiers":["T1"]}},"oracle":{{"Tool":{{"row":"FF-ORA-SQLITE3"}}}},"outputs":"{out_d}","platform":"linux-x86_64/gfortran 13.2","reviewed_by":null,"tool_sha256":"9496b9de74d2a79ff94cf83b79d9a2ac34fccf3db0c6c0ff052e23b78ec1e044","version":"sqlite3 3.54.0 2026-04-09 12:25:13 8fa8248e303219400c646a885e36dfc52eae33d83f4412e3f369b2be5373aapl (64-bit)"}}"#
        );
        fs::write(dir.join("capture.json"), raw.as_bytes()).unwrap();
        let cap_id = OracleCaptureRecord::id_of_bytes(raw.as_bytes());
        write_manifest(
            &root,
            &[ManifestEntry {
                id: "fvs_like".into(),
                capture: Some(cap_id),
                inputs: vec![("input/stand.key".into(), sha256(in_b))],
                outputs: vec![("output/summary.csv".into(), sha256(out_b))],
                seeds: None,
                harness: None,
                supersedes: None,
            }],
        );
        let entries = list(&root).unwrap();
        let v = verify(&entries[0], &sample_stack(), &sample_sources()).unwrap();
        assert_eq!(v.capture_id, Some(cap_id));
    }

    #[test]
    fn manifest_entry_fields_and_roots_json_enumeration() {
        let root = tmp_dir("roots_enum");
        let planted_dir = root.join("planted_a");
        fs::create_dir_all(&planted_dir).unwrap();
        fs::write(planted_dir.join("case.json"), b"{}").unwrap();
        let entry = ManifestEntry {
            id: "planted_a".into(),
            capture: None,
            inputs: vec![("case.json".into(), sha256(b"{}"))],
            outputs: vec![],
            seeds: None,
            harness: None,
            supersedes: None,
        };
        let manifest_bytes = canonical::to_bytes(&vec![entry.clone()]).unwrap();
        let decoded = canonical::decode(&manifest_bytes).unwrap();
        let obj = decoded.as_array().unwrap()[0].as_object().unwrap();
        let keys: Vec<&str> = obj.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            keys,
            vec!["capture", "harness", "id", "inputs", "outputs", "seeds", "supersedes"]
        );
        write_manifest(&root, &[entry]);

        // Same null-capture entry succeeds under Planted, fails Missing under Oracle.
        let planted_entries = list_with_kind(&root, RootKind::Planted).unwrap();
        assert!(verify(&planted_entries[0], &sample_stack(), &sample_sources()).is_ok());

        let oracle_entries = list_with_kind(&root, RootKind::Oracle).unwrap();
        let err = verify(&oracle_entries[0], &sample_stack(), &sample_sources()).unwrap_err();
        assert_eq!(err.capture_kind(), Some(CaptureError::Missing));
        assert_eq!(err.exit_code(), 8);
        assert_eq!(err.refusal_code(), None);

        // roots.json round-trip.
        let roots_path = root.join("roots.json");
        let roots = vec![
            RootEntry {
                path: "crates/fforest-verify/tests/fixtures/testpit".into(),
                kind: RootKind::Oracle,
            },
            RootEntry {
                path: "crates/fforest-verify/tests/fixtures/planted".into(),
                kind: RootKind::Planted,
            },
        ];
        fs::write(&roots_path, canonical::to_bytes(&roots).unwrap()).unwrap();
        assert_eq!(load_roots(&roots_path).unwrap(), roots);
    }

    #[test]
    fn missing_self_oracle_malformed_unlisted_and_regeneration_exits_8_no_code() {
        let stack = sample_stack();
        let sources = sample_sources();

        // Missing capture file.
        let root_m = tmp_dir("neg_missing");
        let e = write_tool_fixture(&root_m, "m1", &[], &[("o.txt", b"x")], None, None, None, None);
        write_manifest(&root_m, &[e]);
        fs::remove_file(root_m.join("m1/capture.json")).unwrap();
        let err = verify(&list(&root_m).unwrap()[0], &stack, &sources).unwrap_err();
        assert_eq!(err.capture_kind(), Some(CaptureError::Missing));
        assert_eq!((err.exit_code(), err.refusal_code()), (8, None));

        // SelfOracle: Lift row FF-SIM-00, unknown row, unknown Published source, workspace command, repro command.
        for (tag, mutate) in [
            ("lift_row", Box::new(|r: &mut OracleCaptureRecord| {
                r.oracle = OracleId::Tool { row: "FF-SIM-00".into() };
            }) as Box<dyn Fn(&mut OracleCaptureRecord)>),
            ("unknown_row", Box::new(|r: &mut OracleCaptureRecord| {
                r.oracle = OracleId::Tool { row: "FF-ORA-UNKNOWN".into() };
            })),
            ("unknown_pub", Box::new(|r: &mut OracleCaptureRecord| {
                r.oracle = OracleId::Published { source: SourceId::new("unregistered.src").unwrap() };
                r.tool_sha256 = None;
            })),
            ("workspace_cmd", Box::new(|r: &mut OracleCaptureRecord| {
                r.command = "target/debug/fforest-cli run".into();
            })),
            ("repro_cmd", Box::new(|r: &mut OracleCaptureRecord| {
                r.command = "python3 planning/repro/check.py".into();
            })),
        ] {
            let root = tmp_dir(&format!("neg_self_{tag}"));
            let mut e = write_tool_fixture(&root, "s1", &[], &[("o.txt", b"x")], None, None, None, None);
            let mut rec = OracleCaptureRecord::from_p8(&fs::read(root.join("s1/capture.json")).unwrap()).unwrap();
            mutate(&mut rec);
            let b = rec.to_p8().unwrap();
            e.capture = Some(OracleCaptureRecord::id_of_bytes(&b));
            fs::write(root.join("s1/capture.json"), &b).unwrap();
            write_manifest(&root, &[e]);
            let err = verify(&list(&root).unwrap()[0], &stack, &sources).unwrap_err();
            assert_eq!(err.capture_kind(), Some(CaptureError::SelfOracle), "{tag}");
            assert_eq!((err.exit_code(), err.refusal_code()), (8, None), "{tag}");
        }

        // Malformed: Tool without sha, Published with sha.
        for (tag, mutate) in [
            ("tool_no_sha", Box::new(|r: &mut OracleCaptureRecord| {
                r.tool_sha256 = None;
            }) as Box<dyn Fn(&mut OracleCaptureRecord)>),
            ("pub_with_sha", Box::new(|r: &mut OracleCaptureRecord| {
                r.oracle = OracleId::Published { source: SourceId::new("usfs.fia.evalidator").unwrap() };
            })),
        ] {
            let root = tmp_dir(&format!("neg_malformed_{tag}"));
            let mut e = write_tool_fixture(&root, "f1", &[], &[("o.txt", b"x")], None, None, None, None);
            let mut rec = OracleCaptureRecord::from_p8(&fs::read(root.join("f1/capture.json")).unwrap()).unwrap();
            mutate(&mut rec);
            let b = rec.to_p8().unwrap();
            e.capture = Some(OracleCaptureRecord::id_of_bytes(&b));
            fs::write(root.join("f1/capture.json"), &b).unwrap();
            write_manifest(&root, &[e]);
            let err = verify(&list(&root).unwrap()[0], &stack, &sources).unwrap_err();
            assert_eq!(err.capture_kind(), Some(CaptureError::Malformed), "{tag}");
            assert_eq!((err.exit_code(), err.refusal_code()), (8, None), "{tag}");
        }

        // Unlisted file.
        let root_u = tmp_dir("neg_unlisted");
        let e = write_tool_fixture(&root_u, "u1", &[], &[("o.txt", b"x")], None, None, None, None);
        write_manifest(&root_u, &[e]);
        fs::write(root_u.join("u1/sneaky.txt"), b"unlisted").unwrap();
        let err = list(&root_u).unwrap_err();
        assert_eq!(err.capture_kind(), Some(CaptureError::Unlisted));
        assert_eq!((err.exit_code(), err.refusal_code()), (8, None));

        // Regeneration: missing reviewer, self-review, and valid with superseded kept.
        let root_r = tmp_dir("neg_regen");
        let e_norev = write_tool_fixture(
            &root_r,
            "r1",
            &[],
            &[("o.txt", b"x")],
            None,
            None,
            Some("capture.v0.json"),
            None,
        );
        fs::write(root_r.join("r1/capture.v0.json"), b"{}").unwrap();
        write_manifest(&root_r, &[e_norev]);
        let err = verify(&list(&root_r).unwrap()[0], &stack, &sources).unwrap_err();
        assert_eq!(err.capture_kind(), Some(CaptureError::UnreviewedRegeneration));
        assert_eq!((err.exit_code(), err.refusal_code()), (8, None));

        let root_sr = tmp_dir("neg_selfrev");
        let self_p = fforest_core::ids::Principal::Agent {
            program: "lab-capture".into(),
            model: "offline".into(),
            version: "1".into(),
            session: SessionId::new("sess-1").unwrap(),
        };
        let e_sr = write_tool_fixture(
            &root_sr,
            "r2",
            &[],
            &[("o.txt", b"x")],
            None,
            None,
            Some("capture.v0.json"),
            Some(self_p),
        );
        fs::write(root_sr.join("r2/capture.v0.json"), b"{}").unwrap();
        write_manifest(&root_sr, &[e_sr]);
        let err = verify(&list(&root_sr).unwrap()[0], &stack, &sources).unwrap_err();
        assert_eq!(err.capture_kind(), Some(CaptureError::UnreviewedRegeneration));

        let root_ok = tmp_dir("pos_regen");
        let reviewer = fforest_core::ids::Principal::Human {
            person: PersonId::new("reviewer").unwrap(),
            role: RoleId::new("qa").unwrap(),
        };
        let e_ok = write_tool_fixture(
            &root_ok,
            "r3",
            &[],
            &[("o.txt", b"x")],
            None,
            None,
            Some("capture.v0.json"),
            Some(reviewer),
        );
        fs::write(root_ok.join("r3/capture.v0.json"), b"{}").unwrap();
        write_manifest(&root_ok, &[e_ok]);
        assert!(verify(&list(&root_ok).unwrap()[0], &stack, &sources).is_ok());
    }

    #[test]
    fn tool_pin_526_and_tamper_noncanonical_218() {
        let stack = sample_stack();
        let sources = sample_sources();

        // Tool SHA mismatch -> 526 exit 6.
        let root_sha = tmp_dir("neg_526_sha");
        let mut e = write_tool_fixture(&root_sha, "p1", &[], &[("o.txt", b"x")], None, None, None, None);
        let mut rec = OracleCaptureRecord::from_p8(&fs::read(root_sha.join("p1/capture.json")).unwrap()).unwrap();
        let mut raw_sha = rec.tool_sha256.unwrap().0;
        raw_sha[0] ^= 0x01;
        rec.tool_sha256 = Some(Sha256(raw_sha));
        let b = rec.to_p8().unwrap();
        e.capture = Some(OracleCaptureRecord::id_of_bytes(&b));
        fs::write(root_sha.join("p1/capture.json"), &b).unwrap();
        write_manifest(&root_sha, &[e]);
        let err = verify(&list(&root_sha).unwrap()[0], &stack, &sources).unwrap_err();
        assert_eq!((err.exit_code(), err.refusal_code()), (6, Some(526)));

        // Tool version mismatch -> 526 exit 6.
        let root_ver = tmp_dir("neg_526_ver");
        let mut e = write_tool_fixture(&root_ver, "p2", &[], &[("o.txt", b"x")], None, None, None, None);
        let mut rec = OracleCaptureRecord::from_p8(&fs::read(root_ver.join("p2/capture.json")).unwrap()).unwrap();
        rec.version = "sqlite3 9.9.9".into();
        let b = rec.to_p8().unwrap();
        e.capture = Some(OracleCaptureRecord::id_of_bytes(&b));
        fs::write(root_ver.join("p2/capture.json"), &b).unwrap();
        write_manifest(&root_ver, &[e]);
        let err = verify(&list(&root_ver).unwrap()[0], &stack, &sources).unwrap_err();
        assert_eq!((err.exit_code(), err.refusal_code()), (6, Some(526)));

        // Output tamper -> 218 exit 8.
        let root_out = tmp_dir("neg_218_out");
        let e = write_tool_fixture(&root_out, "t1", &[("i.txt", b"in")], &[("o.txt", b"out")], None, None, None, None);
        write_manifest(&root_out, &[e]);
        fs::write(root_out.join("t1/o.txt"), b"ouT").unwrap();
        let err = verify(&list(&root_out).unwrap()[0], &stack, &sources).unwrap_err();
        assert_eq!((err.exit_code(), err.refusal_code()), (8, Some(218)));

        // Input tamper -> 218 exit 8.
        let root_in = tmp_dir("neg_218_in");
        let e = write_tool_fixture(&root_in, "t2", &[("i.txt", b"in")], &[("o.txt", b"out")], None, None, None, None);
        write_manifest(&root_in, &[e]);
        fs::write(root_in.join("t2/i.txt"), b"iN").unwrap();
        let err = verify(&list(&root_in).unwrap()[0], &stack, &sources).unwrap_err();
        assert_eq!((err.exit_code(), err.refusal_code()), (8, Some(218)));

        // Non-canonical capture (trailing space) -> 218 exit 8.
        let root_nc = tmp_dir("neg_218_nc");
        let e = write_tool_fixture(&root_nc, "t3", &[], &[("o.txt", b"x")], None, None, None, None);
        write_manifest(&root_nc, &[e]);
        let mut raw = fs::read(root_nc.join("t3/capture.json")).unwrap();
        raw.push(b' ');
        fs::write(root_nc.join("t3/capture.json"), raw).unwrap();
        let err = verify(&list(&root_nc).unwrap()[0], &stack, &sources).unwrap_err();
        assert_eq!((err.exit_code(), err.refusal_code()), (8, Some(218)));
    }

    #[test]
    fn digest_order_independent() {
        // 256 cases under PhiloxKey { seed: 271, kernel: 0, tile: 0 }.
        let base_entries = [
            ("a/one.txt", b"alpha".as_slice()),
            ("b/two.txt", b"beta".as_slice()),
            ("c/three.txt", b"gamma".as_slice()),
            ("d/four.txt", b"delta".as_slice()),
        ];
        let base_pairs: Vec<(&str, Sha256)> = base_entries
            .iter()
            .map(|(p, b)| (*p, sha256(b)))
            .collect();
        let ref_in = oracle_inputs_digest(&base_pairs).unwrap();
        let ref_out = oracle_outputs_digest(&base_pairs).unwrap();

        for case in 0u32..256 {
            let w = philox4x32_10([case, 0, 0, 0], [271, 0]);
            let mut perm = base_pairs.clone();
            // Deterministic Fisher-Yates shuffle driven by Philox words.
            for i in (1..perm.len()).rev() {
                let j = (w[i % 4] as usize) % (i + 1);
                perm.swap(i, j);
            }
            assert_eq!(oracle_inputs_digest(&perm).unwrap(), ref_in);
            assert_eq!(oracle_outputs_digest(&perm).unwrap(), ref_out);

            // Flip one byte in one file -> digest must change.
            let target = (w[0] as usize) % base_entries.len();
            let mut flipped = base_entries[target].1.to_vec();
            let pos = (w[1] as usize) % flipped.len();
            flipped[pos] ^= 1 << (w[2] % 8);
            let mut mod_pairs = base_pairs.clone();
            mod_pairs[target].1 = sha256(&flipped);
            assert_ne!(oracle_inputs_digest(&mod_pairs).unwrap(), ref_in);
            assert_ne!(oracle_outputs_digest(&mod_pairs).unwrap(), ref_out);
        }
    }

    #[test]
    fn calendar_record_replays_and_tolerance_and_verify_root_counts() {
        let stack = sample_stack();
        let sources = sample_sources();

        // 1. Replay GATE-TIME-01 sqlite3 calendar slice (and verify full calendar_oracle_1900_2200.json matches!).
        let root = tmp_dir("cal_replay");
        let range = br#"{"from":"1900-01-01","output":"calendar_oracle.json","to":"1904-12-31"}"#;
        let expected_rows = CalendarHarness::generate_rows(
            CivilDate::new(1900, 1, 1).unwrap(),
            CivilDate::new(1904, 12, 31).unwrap(),
        )
        .unwrap();
        let e = write_tool_fixture(
            &root,
            "cal_1900_1904",
            &[("range.json", range)],
            &[("calendar_oracle.json", &expected_rows)],
            None,
            Some("calendar_time"),
            None,
            None,
        );
        write_manifest(&root, &[e]);
        let entries = list(&root).unwrap();
        let verified = verify(&entries[0], &stack, &sources).unwrap();
        let rep = replay(&verified, &CalendarHarness).unwrap();
        assert_eq!(rep.outputs_digest, verified.capture.as_ref().unwrap().outputs);

        // Verify the real committed 1900..=2200 sqlite3 oracle table row-for-row.
        let real_cal_json =
            include_bytes!("../../fforest-core/tests/fixtures/gate_time_01/calendar_oracle_1900_2200.json");
        let replayed_full = CalendarHarness::generate_rows(
            CivilDate::new(1900, 1, 1).unwrap(),
            CivilDate::new(2200, 12, 31).unwrap(),
        )
        .unwrap();
        assert_eq!(replayed_full.as_slice(), real_cal_json);

        // 2. Tolerance replay: exact fails without tol, passes within tol, refuses 218 outside tol.
        struct NumericHarness(f64);
        impl ReplayHarness for NumericHarness {
            fn name(&self) -> &'static str {
                "num_ka"
            }
            fn run(&self, _: &FixtureFiles, _: Option<PhiloxKey>) -> Result<FixtureFiles, Refusal> {
                let mut m = FixtureFiles::new();
                m.insert(
                    "val.json".into(),
                    canonical::encode(&Value::Float(self.0)).unwrap(),
                );
                Ok(m)
            }
        }
        let root_tol = tmp_dir("tol_replay");
        let e_tol = write_tool_fixture(
            &root_tol,
            "num1",
            &[],
            &[("val.json", b"1.5")],
            None,
            Some("num_ka:tol=0.01"),
            None,
            None,
        );
        write_manifest(&root_tol, &[e_tol]);
        let v_tol = verify(&list(&root_tol).unwrap()[0], &stack, &sources).unwrap();
        assert!(replay(&v_tol, &NumericHarness(1.505)).is_ok());
        let err = replay(&v_tol, &NumericHarness(1.52)).unwrap_err();
        assert_eq!((err.exit_code(), err.refusal_code()), (8, Some(218)));

        // 3. verify_root_counts + worst_exit_wins (one 526 and one 218 -> exit 8).
        let root_mix = tmp_dir("mix_counts");
        let e_ok = write_tool_fixture(&root_mix, "ok1", &[], &[("o.txt", b"ok")], None, None, None, None);
        let mut e_526 = write_tool_fixture(&root_mix, "bad526", &[], &[("o.txt", b"x")], None, None, None, None);
        let mut r526_rec = OracleCaptureRecord::from_p8(&fs::read(root_mix.join("bad526/capture.json")).unwrap()).unwrap();
        r526_rec.version = "wrong".into();
        let b526 = r526_rec.to_p8().unwrap();
        e_526.capture = Some(OracleCaptureRecord::id_of_bytes(&b526));
        fs::write(root_mix.join("bad526/capture.json"), &b526).unwrap();

        let e_218 = write_tool_fixture(&root_mix, "bad218", &[], &[("o.txt", b"y")], None, None, None, None);
        fs::write(root_mix.join("bad218/o.txt"), b"Z").unwrap();

        let e_miss = write_tool_fixture(&root_mix, "badmiss", &[], &[("o.txt", b"m")], None, None, None, None);
        fs::remove_file(root_mix.join("badmiss/capture.json")).unwrap();

        write_manifest(&root_mix, &[e_ok, e_526, e_218, e_miss]);
        let rep = verify_root(&root_mix, &stack, &sources).unwrap();
        assert_eq!(rep.verified, 1);
        assert_eq!(rep.tool_unpinned_526, 1);
        assert_eq!(rep.digest_mismatch_218, 1);
        assert_eq!(rep.missing, 1);
        assert_eq!(rep.worst_exit(), 8);
        assert_eq!(worst_exit(6, 8), 8);
        assert_eq!(worst_exit(2, 6), 6);
    }

    #[test]
    fn seeds_json_shape_roundtrip() {
        let key = PhiloxKey {
            seed: 271,
            kernel: 7,
            tile: 3,
        };
        let sf = SeedsFile::from_philox(key, vec![0, 1, 2]);
        let bytes = sf.to_p8().unwrap();
        assert_eq!(SeedsFile::from_p8(&bytes).unwrap(), sf);
        assert_eq!(sf.philox_root(), key);
        // Must have exact 32-hex seed_root.
        assert!(SeedsFile::from_p8(br#"{"replicates":[0],"seed_root":"abcd"}"#).is_err());
    }
}
