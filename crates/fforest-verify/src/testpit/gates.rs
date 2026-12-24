//! Layer-T `GATE-ORACLE-01` dependency-graph scanner, planted negative rejection counter, and
//! `roots.json` capture-coverage evaluator (`BD-272`, §35.2; `t-layer` feature, default off).
//!
//! Scans `cargo metadata --locked --format-version 1` output for both production (non-T member
//! lib/bin normal + build edges) and CI (all targets including dev-dependencies and `xtask`)
//! dependency graphs, checks planted fixture-generator and oracle-tool controls, tallies
//! `BD-271` `testpit::verify_root` rejections per `CaptureError` class (`Missing`, `SelfOracle`,
//! `Malformed`, `Unlisted`, `UnreviewedRegeneration`) plus `FFOREST-REF-218` and
//! `FFOREST-REF-526`, and emits canonical P-8 `FMT-GATEREC-1` measurement documents.
//!
//! Never invokes any oracle binary (`FVS`, `HiGHS`, `GDAL`, `PROJ`, `PDAL`, `sqlite3`, `curl`,
//! `bsdtar`, `pdftotext`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use fforest_core::assurance::{FMT_GATEREC_DOMAIN, Verdict};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_110, REF_240, Refusal};

use crate::testpit::{
    CaptureError, RootKind, SourceRegistry, StackLock, TestpitError, VerifyReport, load_roots,
    verify_root_with_kind,
};

// ----------------------------------------------------------------------------- Oracle & lab rules

/// Lowercased §30.6 `FF-ORA` oracle tool names shared with `xtask check-allowlist`
/// (`B3D-WP-05a-22`, `B3D-WP-08-16`).
pub const FF_ORA_TOOL_NAMES: [&str; 9] = [
    "fvs",
    "highs",
    "gdal",
    "proj",
    "pdal",
    "sqlite3",
    "curl",
    "bsdtar",
    "pdftotext",
];

/// Layer-T workspace crate names excluded from the non-T production graph roots (`B3D-WP-08-16`).
pub const T_LAYER_CRATES: [&str; 1] = ["xtask"];

/// Classify a Cargo package as an Oracle package under `B3D-WP-05a-22`:
/// - its lowercased name matches an `FF-ORA` tool name (exact, `<tool>-*`, `<tool>_*`,
///   `lib<tool>`, `lib<tool>-*`, or `lib<tool>_*`), OR
/// - its `source` string references the FVS repository.
pub fn is_oracle_package(name: &str, source: Option<&str>) -> bool {
    let lower = name.to_ascii_lowercase();
    for tool in FF_ORA_TOOL_NAMES {
        if lower == tool
            || lower
                .strip_prefix(tool)
                .is_some_and(|rest| rest.starts_with('-') || rest.starts_with('_'))
        {
            return true;
        }
        if let Some(after_lib) = lower.strip_prefix("lib")
            && (after_lib == tool
                || after_lib
                    .strip_prefix(tool)
                    .is_some_and(|rest| rest.starts_with('-') || rest.starts_with('_')))
        {
            return true;
        }
    }
    if let Some(src) = source {
        let s = src.to_ascii_lowercase();
        if s.contains("forestvegetationsimulator")
            || s.contains("usdaforestservice/fvs")
            || s.contains("/fvs.git")
            || s.contains("/fvs#")
            || s.ends_with("/fvs")
        {
            return true;
        }
    }
    false
}

/// Classify a Cargo package as a fixture generator under `B3D-WP-05a-21`:
/// its `manifest_path` lies under `lab/` relative to `workspace_root` (or contains a `lab` path
/// component), OR its package name is `planted-fixture-generator` / `planted_generator`.
pub fn is_fixture_generator(manifest_path: &str, workspace_root: &str, pkg_name: &str) -> bool {
    let lower_name = pkg_name.to_ascii_lowercase();
    if lower_name == "planted-fixture-generator" || lower_name == "planted_generator" {
        return true;
    }
    let mp = Path::new(manifest_path);
    let wr = Path::new(workspace_root);
    let rel = mp.strip_prefix(wr).unwrap_or(mp);
    rel.components().any(|c| match c {
        Component::Normal(os) => os == "lab",
        _ => false,
    })
}

// ----------------------------------------------------------------------------- Minimal RFC 8259 JSON

#[derive(Clone, Debug, PartialEq)]
enum JsonVal {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

impl JsonVal {
    fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_arr(&self) -> Option<&[JsonVal]> {
        match self {
            Self::Arr(a) => Some(a.as_slice()),
            _ => None,
        }
    }

    fn as_obj(&self) -> Option<&BTreeMap<String, JsonVal>> {
        match self {
            Self::Obj(m) => Some(m),
            _ => None,
        }
    }

    fn get(&self, key: &str) -> Option<&JsonVal> {
        self.as_obj()?.get(key)
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Result<JsonVal, String> {
        let Some(b) = self.peek() else {
            return Err(format!("unexpected EOF at byte {}", self.pos));
        };
        match b {
            b'n' => self.expect_lit(b"null").map(|()| JsonVal::Null),
            b't' => self.expect_lit(b"true").map(|()| JsonVal::Bool(true)),
            b'f' => self.expect_lit(b"false").map(|()| JsonVal::Bool(false)),
            b'"' => self.parse_string().map(JsonVal::Str),
            b'[' => self.parse_array(),
            b'{' => self.parse_object(),
            b'-' | b'0'..=b'9' => self.parse_number(),
            other => Err(format!("unexpected byte 0x{other:02x} at {}", self.pos)),
        }
    }

    fn expect_lit(&mut self, lit: &[u8]) -> Result<(), String> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(())
        } else {
            Err(format!("expected literal at byte {}", self.pos))
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.bytes.get(self.pos) != Some(&b'"') {
            return Err(format!("expected '\"' at byte {}", self.pos));
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let Some(&esc) = self.bytes.get(self.pos) else {
                    return Err("unterminated escape".to_owned());
                };
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code) {
                            if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                return Err("unpaired high surrogate".to_owned());
                            }
                            self.pos += 2;
                            let low = self.parse_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return Err("invalid low surrogate".to_owned());
                            }
                            let combined =
                                0x10000 + (((u32::from(code) - 0xD800) << 10) | (u32::from(low) - 0xDC00));
                            let ch = char::from_u32(combined)
                                .ok_or_else(|| "invalid unicode scalar".to_owned())?;
                            out.push(ch);
                        } else {
                            let ch = char::from_u32(u32::from(code))
                                .ok_or_else(|| "invalid unicode scalar".to_owned())?;
                            out.push(ch);
                        }
                    }
                    _ => return Err(format!("invalid escape byte 0x{esc:02x}")),
                }
            } else if b < 0x20 {
                return Err(format!("control char 0x{b:02x} in string"));
            } else {
                let start = self.pos;
                while self.pos < self.bytes.len()
                    && self.bytes[self.pos] != b'"'
                    && self.bytes[self.pos] != b'\\'
                    && self.bytes[self.pos] >= 0x20
                {
                    self.pos += 1;
                }
                let s = std::str::from_utf8(&self.bytes[start..self.pos])
                    .map_err(|e| format!("invalid utf-8 in string: {e}"))?;
                out.push_str(s);
            }
        }
        Err("unterminated string".to_owned())
    }

    fn parse_hex4(&mut self) -> Result<u16, String> {
        let Some(slice) = self.bytes.get(self.pos..self.pos + 4) else {
            return Err("truncated \\u escape".to_owned());
        };
        let s = std::str::from_utf8(slice).map_err(|_| "invalid hex escape".to_owned())?;
        let val = u16::from_str_radix(s, 16).map_err(|_| format!("bad hex `{s}`"))?;
        self.pos += 4;
        Ok(val)
    }

    fn parse_number(&mut self) -> Result<JsonVal, String> {
        let start = self.pos;
        if self.bytes.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        while self
            .bytes
            .get(self.pos)
            .is_some_and(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'))
        {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|e| format!("bad number utf-8: {e}"))?;
        Ok(JsonVal::Num(s.to_owned()))
    }

    fn parse_array(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonVal::Arr(items));
        }
        loop {
            items.push(self.parse_value()?);
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonVal::Arr(items));
                }
                _ => return Err(format!("expected ',' or ']' at byte {}", self.pos)),
            }
        }
    }

    fn parse_object(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonVal::Obj(map));
        }
        loop {
            if self.peek() != Some(b'"') {
                return Err(format!("expected object key at byte {}", self.pos));
            }
            let key = self.parse_string()?;
            if self.peek() != Some(b':') {
                return Err(format!("expected ':' at byte {}", self.pos));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            map.insert(key, val);
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonVal::Obj(map));
                }
                _ => return Err(format!("expected ',' or '}}' at byte {}", self.pos)),
            }
        }
    }
}

fn parse_json(bytes: &[u8]) -> Result<JsonVal, String> {
    let mut parser = JsonParser::new(bytes);
    let val = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != bytes.len() {
        return Err(format!("trailing bytes at {}", parser.pos));
    }
    Ok(val)
}

// ----------------------------------------------------------------------------- Cargo metadata model

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaDepSpec {
    pub name: String,
    pub kind: Option<String>, // None = normal, Some("build"), Some("dev")
    pub features: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaPackage {
    pub id: String,
    pub name: String,
    pub source: Option<String>,
    pub manifest_path: String,
    pub dependencies: Vec<MetaDepSpec>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaResolveDep {
    pub pkg: String,
    /// `None` = normal, `Some("build")`, `Some("dev")`. Empty list means normal.
    pub kinds: Vec<Option<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaResolveNode {
    pub id: String,
    pub features: Vec<String>,
    pub deps: Vec<MetaResolveDep>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CargoMetadata {
    pub workspace_root: String,
    pub workspace_members: Vec<String>,
    pub packages: BTreeMap<String, MetaPackage>,
    pub resolve: BTreeMap<String, MetaResolveNode>,
}

fn meta_err(detail: impl Into<String>) -> TestpitError {
    TestpitError::refusal(
        Refusal::at(REF_110, "testpit.gates.metadata").expect("registered 110"),
        "cargo_metadata",
        "cargo_metadata",
        detail,
    )
}

/// Parse `cargo metadata --format-version 1` JSON into [`CargoMetadata`].
pub fn parse_cargo_metadata(json: &[u8]) -> Result<CargoMetadata, TestpitError> {
    let root = parse_json(json).map_err(|e| meta_err(format!("parse cargo metadata JSON: {e}")))?;
    let workspace_root = root
        .get("workspace_root")
        .and_then(JsonVal::as_str)
        .unwrap_or("")
        .to_owned();
    let workspace_members = root
        .get("workspace_members")
        .and_then(JsonVal::as_arr)
        .ok_or_else(|| meta_err("missing workspace_members array"))?
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect::<Vec<_>>();

    let mut packages = BTreeMap::new();
    let pkg_arr = root
        .get("packages")
        .and_then(JsonVal::as_arr)
        .ok_or_else(|| meta_err("missing packages array"))?;
    for p in pkg_arr {
        let id = p
            .get("id")
            .and_then(JsonVal::as_str)
            .ok_or_else(|| meta_err("package missing id"))?
            .to_owned();
        let name = p
            .get("name")
            .and_then(JsonVal::as_str)
            .ok_or_else(|| meta_err("package missing name"))?
            .to_owned();
        let source = p
            .get("source")
            .and_then(JsonVal::as_str)
            .map(str::to_owned);
        let manifest_path = p
            .get("manifest_path")
            .and_then(JsonVal::as_str)
            .unwrap_or("")
            .to_owned();
        let mut dependencies = Vec::new();
        if let Some(deps) = p.get("dependencies").and_then(JsonVal::as_arr) {
            for d in deps {
                let Some(dname) = d.get("name").and_then(JsonVal::as_str) else {
                    continue;
                };
                let kind = d.get("kind").and_then(JsonVal::as_str).map(str::to_owned);
                let features = d
                    .get("features")
                    .and_then(JsonVal::as_arr)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                dependencies.push(MetaDepSpec {
                    name: dname.to_owned(),
                    kind,
                    features,
                });
            }
        }
        packages.insert(
            id.clone(),
            MetaPackage {
                id,
                name,
                source,
                manifest_path,
                dependencies,
            },
        );
    }

    let mut resolve = BTreeMap::new();
    if let Some(nodes) = root
        .get("resolve")
        .and_then(|r| r.get("nodes"))
        .and_then(JsonVal::as_arr)
    {
        for n in nodes {
            let Some(id) = n.get("id").and_then(JsonVal::as_str) else {
                continue;
            };
            let features = n
                .get("features")
                .and_then(JsonVal::as_arr)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let mut deps = Vec::new();
            if let Some(darr) = n.get("deps").and_then(JsonVal::as_arr) {
                for d in darr {
                    let Some(pkg) = d.get("pkg").and_then(JsonVal::as_str) else {
                        continue;
                    };
                    let kinds = match d.get("dep_kinds").and_then(JsonVal::as_arr) {
                        Some(karr) if !karr.is_empty() => karr
                            .iter()
                            .map(|k| k.get("kind").and_then(JsonVal::as_str).map(str::to_owned))
                            .collect(),
                        _ => vec![None],
                    };
                    deps.push(MetaResolveDep {
                        pkg: pkg.to_owned(),
                        kinds,
                    });
                }
            } else if let Some(dids) = n.get("dependencies").and_then(JsonVal::as_arr) {
                for d in dids {
                    if let Some(pkg) = d.as_str() {
                        deps.push(MetaResolveDep {
                            pkg: pkg.to_owned(),
                            kinds: vec![None],
                        });
                    }
                }
            }
            resolve.insert(
                id.to_owned(),
                MetaResolveNode {
                    id: id.to_owned(),
                    features,
                    deps,
                },
            );
        }
    }

    Ok(CargoMetadata {
        workspace_root,
        workspace_members,
        packages,
        resolve,
    })
}

/// Run `cargo metadata --locked --format-version 1` for a workspace manifest.
pub fn run_cargo_metadata(manifest_path: &Path) -> Result<Vec<u8>, TestpitError> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(&cargo)
        .args(["metadata", "--locked", "--format-version", "1", "--manifest-path"])
        .arg(manifest_path)
        .output()
        .map_err(|e| meta_err(format!("spawn cargo metadata: {e}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(meta_err(format!(
            "cargo metadata --locked failed on {}: {stderr}",
            manifest_path.display()
        )));
    }
    Ok(output.stdout)
}

/// Run `cargo metadata --offline --format-version 1` for a scratch planted-control workspace.
pub fn run_cargo_metadata_offline(manifest_path: &Path) -> Result<Vec<u8>, TestpitError> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(&cargo)
        .args(["metadata", "--offline", "--format-version", "1", "--manifest-path"])
        .arg(manifest_path)
        .output()
        .map_err(|e| meta_err(format!("spawn cargo metadata --offline: {e}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(meta_err(format!(
            "cargo metadata --offline failed on {}: {stderr}",
            manifest_path.display()
        )));
    }
    Ok(output.stdout)
}

// ----------------------------------------------------------------------------- Graph scan

/// Findings for one dependency graph (`production` or `ci`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphFindings {
    pub oracle_tools: Vec<String>,
    pub fixture_generators: Vec<String>,
    pub forbidden_verify_edges: Vec<String>,
}

impl GraphFindings {
    pub fn is_clean(&self) -> bool {
        self.oracle_tools.is_empty()
            && self.fixture_generators.is_empty()
            && self.forbidden_verify_edges.is_empty()
    }

    pub fn total_findings(&self) -> usize {
        self.oracle_tools.len() + self.fixture_generators.len() + self.forbidden_verify_edges.len()
    }
}

/// Combined `GATE-ORACLE-01` scan result for one closure (`main` or `ingest`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosureScanReport {
    pub closure: String,
    pub production: GraphFindings,
    pub ci: GraphFindings,
}

impl ClosureScanReport {
    pub fn is_clean(&self) -> bool {
        self.production.is_clean() && self.ci.is_clean()
    }

    /// Verdict without any refusal code (`B3D-WP-08-16`): clean → `Pass`, any finding → `Fail`.
    pub fn verdict(&self) -> Verdict {
        if self.is_clean() {
            Verdict::Pass
        } else {
            Verdict::Fail
        }
    }

    /// `B3D-WP-08-16`: a finding never produces an `FFOREST-REF-*` code.
    pub fn refusal_code(&self) -> Option<u16> {
        None
    }
}

fn is_t_member(name: &str) -> bool {
    T_LAYER_CRATES.contains(&name)
}

fn bfs_reachable(
    meta: &CargoMetadata,
    roots: &[String],
    include_dev: bool,
) -> BTreeSet<String> {
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    for r in roots {
        if visited.insert(r.clone()) {
            queue.push_back(r.clone());
        }
    }
    while let Some(cur) = queue.pop_front() {
        let Some(node) = meta.resolve.get(&cur) else {
            continue;
        };
        for dep in &node.deps {
            let allowed = dep.kinds.iter().any(|k| match k.as_deref() {
                None | Some("build") => true,
                Some("dev") => include_dev,
                _ => include_dev,
            });
            if allowed && visited.insert(dep.pkg.clone()) {
                queue.push_back(dep.pkg.clone());
            }
        }
    }
    visited
}

/// Scan non-T workspace members' non-test `.rs` sources under `src/` for forbidden
/// `fforest_verify::testpit` or `fforest_verify::gates` imports (`B3D-WP-08-16`).
pub fn scan_workspace_sources_for_forbidden_verify(
    meta: &CargoMetadata,
) -> BTreeMap<String, Vec<String>> {
    let mut hits = BTreeMap::new();
    for member_id in &meta.workspace_members {
        let Some(pkg) = meta.packages.get(member_id) else {
            continue;
        };
        if is_t_member(&pkg.name) || pkg.name == "fforest-verify" {
            continue;
        }
        let Some(pkg_dir) = Path::new(&pkg.manifest_path).parent() else {
            continue;
        };
        let src_dir = pkg_dir.join("src");
        if !src_dir.is_dir() {
            continue;
        }
        let mut found = BTreeSet::new();
        scan_rs_dir(&src_dir, &mut found);
        if !found.is_empty() {
            hits.insert(pkg.name.clone(), found.into_iter().collect());
        }
    }
    hits
}

fn scan_rs_dir(dir: &Path, found: &mut BTreeSet<String>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            scan_rs_dir(&path, found);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
            && let Ok(text) = fs::read_to_string(&path)
        {
            for hit in find_forbidden_verify_paths_in_source(&text) {
                found.insert(hit);
            }
        }
    }
}

/// Detect `fforest_verify::testpit` or `fforest_verify::gates` outside line comments, string
/// literals, and `#[cfg(test)]` sections. Allows K4 `fforest_verify::{scores,monitors,forecast}`.
pub fn find_forbidden_verify_paths_in_source(source: &str) -> Vec<String> {
    let mut hits = BTreeSet::new();
    let mut in_cfg_test = false;
    let mut brace_depth: i32 = 0;
    let mut pending_cfg_test = false;

    for raw_line in source.lines() {
        let line = strip_line_comment_and_strings(raw_line);
        let trimmed = line.trim();
        if trimmed.contains("#[cfg(test)]") || trimmed.contains("#[cfg(any(test") {
            pending_cfg_test = true;
            continue;
        }
        if pending_cfg_test {
            if trimmed.contains('{') {
                in_cfg_test = true;
                pending_cfg_test = false;
                brace_depth = count_braces(trimmed);
                if brace_depth <= 0 {
                    in_cfg_test = false;
                }
                continue;
            }
            if trimmed.ends_with(';') {
                pending_cfg_test = false;
                continue;
            }
        }
        if in_cfg_test {
            brace_depth += count_braces(trimmed);
            if brace_depth <= 0 {
                in_cfg_test = false;
                brace_depth = 0;
            }
            continue;
        }
        if trimmed.contains("fforest_verify::testpit")
            || (trimmed.contains("fforest_verify::{") && trimmed.contains("testpit"))
        {
            hits.insert("fforest_verify::testpit".to_owned());
        }
        if trimmed.contains("fforest_verify::gates")
            || (trimmed.contains("fforest_verify::{") && trimmed.contains("gates"))
        {
            hits.insert("fforest_verify::gates".to_owned());
        }
    }
    hits.into_iter().collect()
}

fn count_braces(line: &str) -> i32 {
    let mut d = 0i32;
    for ch in line.chars() {
        match ch {
            '{' => d += 1,
            '}' => d -= 1,
            _ => {}
        }
    }
    d
}

fn strip_line_comment_and_strings(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let bytes = line.as_bytes();
    let mut i = 0;
    let mut in_str = false;
    while i < bytes.len() {
        if in_str {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') {
            break;
        }
        if bytes[i] == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

/// Scan one closure's `cargo metadata --format-version 1` JSON for `GATE-ORACLE-01` (`BD-272`).
///
/// `source_imports` maps non-T member package names to any forbidden `fforest_verify::{testpit,gates}`
/// paths found in their non-test sources (from [`scan_workspace_sources_for_forbidden_verify`] or a
/// unit-test fixture).
pub fn scan_cargo_metadata_json(
    closure: &str,
    json: &[u8],
    source_imports: &BTreeMap<String, Vec<String>>,
) -> Result<ClosureScanReport, TestpitError> {
    let meta = parse_cargo_metadata(json)?;
    Ok(scan_cargo_metadata(closure, &meta, source_imports))
}

/// Scan a parsed [`CargoMetadata`] for `GATE-ORACLE-01`.
pub fn scan_cargo_metadata(
    closure: &str,
    meta: &CargoMetadata,
    source_imports: &BTreeMap<String, Vec<String>>,
) -> ClosureScanReport {
    let prod_roots: Vec<String> = meta
        .workspace_members
        .iter()
        .filter(|id| {
            meta.packages
                .get(*id)
                .is_some_and(|p| !is_t_member(&p.name) && p.name != "fforest-verify")
        })
        .cloned()
        .collect();
    let ci_roots = meta.workspace_members.clone();

    let prod_reachable = bfs_reachable(meta, &prod_roots, false);
    let ci_reachable = bfs_reachable(meta, &ci_roots, true);

    let mut prod_oracles = BTreeSet::new();
    let mut prod_gens = BTreeSet::new();
    let mut prod_forbidden_verify = BTreeSet::new();

    for id in &prod_reachable {
        if let Some(pkg) = meta.packages.get(id) {
            if is_oracle_package(&pkg.name, pkg.source.as_deref()) {
                prod_oracles.insert(pkg.name.clone());
            }
            if is_fixture_generator(&pkg.manifest_path, &meta.workspace_root, &pkg.name) {
                prod_gens.insert(pkg.name.clone());
            }
        }
    }

    // Check production members for enabling `fforest-verify/t-layer` in normal/build deps or
    // importing `fforest_verify::{testpit,gates}` in non-test sources (B3D-WP-08-16).
    for id in &prod_roots {
        let Some(pkg) = meta.packages.get(id) else {
            continue;
        };
        for dep in &pkg.dependencies {
            let is_prod_dep = matches!(dep.kind.as_deref(), None | Some("build"));
            if is_prod_dep
                && dep.name == "fforest-verify"
                && dep.features.iter().any(|f| f == "t-layer")
            {
                prod_forbidden_verify.insert(format!("{}:fforest-verify/t-layer", pkg.name));
            }
        }
        if let Some(paths) = source_imports.get(&pkg.name) {
            for p in paths {
                prod_forbidden_verify.insert(format!("{}:{p}", pkg.name));
            }
        }
    }

    let mut ci_oracles = BTreeSet::new();
    let mut ci_gens = BTreeSet::new();
    for id in &ci_reachable {
        if let Some(pkg) = meta.packages.get(id) {
            if is_oracle_package(&pkg.name, pkg.source.as_deref()) {
                ci_oracles.insert(pkg.name.clone());
            }
            if is_fixture_generator(&pkg.manifest_path, &meta.workspace_root, &pkg.name) {
                ci_gens.insert(pkg.name.clone());
            }
        }
    }

    ClosureScanReport {
        closure: closure.to_owned(),
        production: GraphFindings {
            oracle_tools: prod_oracles.into_iter().collect(),
            fixture_generators: prod_gens.into_iter().collect(),
            forbidden_verify_edges: prod_forbidden_verify.into_iter().collect(),
        },
        ci: GraphFindings {
            oracle_tools: ci_oracles.into_iter().collect(),
            fixture_generators: ci_gens.into_iter().collect(),
            forbidden_verify_edges: Vec::new(),
        },
    }
}

// ----------------------------------------------------------------------------- Planted negatives

/// Expected rejection contract for one planted negative fixture (`BD-272` Scope §2 item 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpectedRejection {
    Capture(CaptureError),
    Refusal { code: u16, exit: u8 },
}

impl ExpectedRejection {
    pub const fn expected_exit(self) -> u8 {
        match self {
            Self::Capture(k) => k.exit_code(),
            Self::Refusal { exit, .. } => exit,
        }
    }

    pub const fn expected_code(self) -> Option<u16> {
        match self {
            Self::Capture(_) => None,
            Self::Refusal { code, .. } => Some(code),
        }
    }
}

/// Canonical 10-case planted negative set under `tests/fixtures/gate_oracle_01/negatives/`.
pub const PLANTED_NEGATIVE_EXPECTATIONS: [(&str, ExpectedRejection); 10] = [
    (
        "neg_missing_capture",
        ExpectedRejection::Capture(CaptureError::Missing),
    ),
    (
        "neg_self_oracle_non_oracle_row",
        ExpectedRejection::Capture(CaptureError::SelfOracle),
    ),
    (
        "neg_self_oracle_published_fforest",
        ExpectedRejection::Capture(CaptureError::SelfOracle),
    ),
    (
        "neg_output_tamper",
        ExpectedRejection::Refusal { code: 218, exit: 8 },
    ),
    (
        "neg_unpinned_sha",
        ExpectedRejection::Refusal { code: 526, exit: 6 },
    ),
    (
        "neg_unpinned_version",
        ExpectedRejection::Refusal { code: 526, exit: 6 },
    ),
    (
        "neg_malformed_tool_no_sha",
        ExpectedRejection::Capture(CaptureError::Malformed),
    ),
    (
        "neg_malformed_published_with_sha",
        ExpectedRejection::Capture(CaptureError::Malformed),
    ),
    (
        "neg_unlisted_file",
        ExpectedRejection::Capture(CaptureError::Unlisted),
    ),
    (
        "neg_unreviewed_regen",
        ExpectedRejection::Capture(CaptureError::UnreviewedRegeneration),
    ),
];

/// Verified outcome of the planted negative control set.
#[derive(Clone, Debug, PartialEq)]
pub struct PlantedNegativesReport {
    pub verify_report: VerifyReport,
    pub all_matched: bool,
    pub mismatches: Vec<String>,
    pub controls: Vec<Value>,
}

/// Verify the planted negative fixture root and check every case against
/// [`PLANTED_NEGATIVE_EXPECTATIONS`], emitting `B3D-WP-00-12` `controls` rows.
pub fn verify_planted_negatives(
    negatives_root: &Path,
) -> Result<PlantedNegativesReport, TestpitError> {
    let stack = StackLock::load(&negatives_root.join("franken-stack.lock"))?;
    let sources = SourceRegistry::load(&negatives_root.join("sources.toml"))?;
    let report = verify_root_with_kind(negatives_root, RootKind::Oracle, &stack, &sources)?;

    let by_id: BTreeMap<&str, &Result<Digest32, TestpitError>> = report
        .outcomes
        .iter()
        .map(|(id, res)| (id.as_str(), res))
        .collect();

    let mut mismatches = Vec::new();
    let mut controls = Vec::new();

    if report.verified != 0 {
        mismatches.push(format!("expected 0 accepted negatives, got {}", report.verified));
    }

    for (fixture_id, expected) in PLANTED_NEGATIVE_EXPECTATIONS {
        let Some(outcome) = by_id.get(fixture_id) else {
            mismatches.push(format!("missing planted negative `{fixture_id}`"));
            continue;
        };
        let (obs_code, obs_exit, detail, matched) = match outcome {
            Ok(d) => (None, 0u8, format!("unexpected accept {d}"), false),
            Err(err) => {
                let code = err.refusal_code();
                let exit = err.exit_code();
                let ok = match expected {
                    ExpectedRejection::Capture(want_kind) => {
                        err.capture_kind() == Some(want_kind)
                            && code.is_none()
                            && exit == want_kind.exit_code()
                    }
                    ExpectedRejection::Refusal {
                        code: want_code,
                        exit: want_exit,
                    } => code == Some(want_code) && exit == want_exit,
                };
                (code, exit, err.to_string(), ok)
            }
        };
        if !matched {
            mismatches.push(format!(
                "{fixture_id}: expected {expected:?}, got code={obs_code:?} exit={obs_exit} ({detail})"
            ));
        }
        let log_digest = Digest32(hash_bytes(detail.as_bytes()).0);
        controls.push(Value::Array(vec![
            Value::str(fixture_id),
            expected
                .expected_code()
                .map_or(Value::Null, |c| Value::Int(i128::from(c))),
            obs_code.map_or(Value::Null, |c| Value::Int(i128::from(c))),
            Value::Int(i128::from(obs_exit)),
            Value::str(log_digest.to_hex()),
        ]));
    }

    let all_matched = mismatches.is_empty()
        && report.verified == 0
        && report.missing == 1
        && report.self_oracle == 2
        && report.malformed == 2
        && report.unlisted == 1
        && report.unreviewed_regeneration == 1
        && report.digest_mismatch_218 == 1
        && report.tool_unpinned_526 == 2;

    Ok(PlantedNegativesReport {
        verify_report: report,
        all_matched,
        mismatches,
        controls,
    })
}

// ----------------------------------------------------------------------------- Real-tree coverage

/// Coverage result for one `kind: "oracle"` root in `roots.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OracleRootCoverage {
    pub path: String,
    pub report: Option<VerifyReport>,
    pub load_error: Option<String>,
}

impl OracleRootCoverage {
    pub fn is_clean(&self) -> bool {
        self.load_error.is_none() && self.report.as_ref().is_some_and(VerifyReport::is_clean)
    }

    pub fn verified_count(&self) -> usize {
        self.report.as_ref().map_or(0, |r| r.verified)
    }
}

/// Aggregated coverage across all `kind: "oracle"` entries in `roots.json` (`B3D-WP-08-14`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OracleRootsReport {
    pub roots: Vec<OracleRootCoverage>,
    pub total_verified: usize,
    pub all_clean: bool,
}

/// Enumerate ONLY `kind: "oracle"` roots listed in `roots_path` and verify each via `BD-271`'s
/// `verify_root_with_kind`. Planted roots and directories absent from `roots.json` are excluded.
pub fn verify_oracle_roots(
    repo_root: &Path,
    roots_path: &Path,
    stack_override: Option<&StackLock>,
    sources_override: Option<&SourceRegistry>,
) -> Result<OracleRootsReport, TestpitError> {
    let entries = load_roots(roots_path)?;
    let mut roots = Vec::new();
    let mut total_verified = 0usize;
    let mut all_clean = true;

    for entry in entries {
        if entry.kind != RootKind::Oracle {
            continue;
        }
        let full = repo_root.join(&entry.path);
        let owned_stack;
        let stack = match stack_override {
            Some(s) => s,
            None => {
                let cand = if full.join("franken-stack.lock").is_file() {
                    full.join("franken-stack.lock")
                } else {
                    repo_root.join("franken-stack.lock")
                };
                owned_stack = StackLock::load(&cand).unwrap_or_default();
                &owned_stack
            }
        };
        let owned_sources;
        let sources = match sources_override {
            Some(s) => s,
            None => {
                let cand = if full.join("sources.toml").is_file() {
                    full.join("sources.toml")
                } else {
                    repo_root.join("registries/sources.toml")
                };
                owned_sources = SourceRegistry::load(&cand).unwrap_or_default();
                &owned_sources
            }
        };

        match verify_root_with_kind(&full, RootKind::Oracle, stack, sources) {
            Ok(rep) => {
                total_verified += rep.verified;
                if !rep.is_clean() {
                    all_clean = false;
                }
                roots.push(OracleRootCoverage {
                    path: entry.path,
                    report: Some(rep),
                    load_error: None,
                });
            }
            Err(err) => {
                all_clean = false;
                roots.push(OracleRootCoverage {
                    path: entry.path,
                    report: None,
                    load_error: Some(err.to_string()),
                });
            }
        }
    }

    Ok(OracleRootsReport {
        roots,
        total_verified,
        all_clean,
    })
}

// ----------------------------------------------------------------------------- Measurement doc

/// Canonical P-8 `FMT-GATEREC-1` measurement document emitted by `GATE-ORACLE-01`
/// (`["measurements", inputs, thresholds, controls, results]`, `B3D-WP-00-12`).
/// Wire-identical to `fforest_verify::gates::MeasurementsDoc` without introducing a reverse
/// `testpit -> gates` module edge (`registries/layers.toml` declares `gates -> testpit`).
#[derive(Clone, Debug, PartialEq)]
pub struct OracleMeasurementsDoc {
    pub inputs: Vec<(String, Digest32)>,
    pub thresholds: Vec<(String, String)>,
    pub controls: Vec<Value>,
    pub results: Vec<(String, String, bool)>,
}

impl OracleMeasurementsDoc {
    pub fn result(&self, name: &str) -> Option<(&str, bool)> {
        self.results
            .iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, v, m)| (v.as_str(), *m))
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let r240 = |loc: &str| Refusal::at(REF_240, loc).expect("registered 240");
        let v = canonical::decode(bytes).map_err(|_| r240("testpit.gates.measurements.p8"))?;
        let arr = v
            .as_array()
            .ok_or_else(|| r240("testpit.gates.measurements.shape"))?;
        if arr.len() != 5 || arr[0].as_str() != Some("measurements") {
            return Err(r240("testpit.gates.measurements.tag"));
        }
        let mut inputs = Vec::new();
        for item in arr[1]
            .as_array()
            .ok_or_else(|| r240("testpit.gates.measurements.inputs"))?
        {
            let pair = item
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| r240("testpit.gates.measurements.inputs"))?;
            inputs.push((
                String::from_value(&pair[0])
                    .map_err(|_| r240("testpit.gates.measurements.inputs"))?,
                Digest32::from_value(&pair[1])
                    .map_err(|_| r240("testpit.gates.measurements.inputs"))?,
            ));
        }
        let mut thresholds = Vec::new();
        for item in arr[2]
            .as_array()
            .ok_or_else(|| r240("testpit.gates.measurements.thresholds"))?
        {
            let pair = item
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| r240("testpit.gates.measurements.thresholds"))?;
            thresholds.push((
                String::from_value(&pair[0])
                    .map_err(|_| r240("testpit.gates.measurements.thresholds"))?,
                String::from_value(&pair[1])
                    .map_err(|_| r240("testpit.gates.measurements.thresholds"))?,
            ));
        }
        let controls = arr[3]
            .as_array()
            .ok_or_else(|| r240("testpit.gates.measurements.controls"))?
            .to_vec();
        let mut results = Vec::new();
        for item in arr[4]
            .as_array()
            .ok_or_else(|| r240("testpit.gates.measurements.results"))?
        {
            let triple = item
                .as_array()
                .filter(|a| a.len() == 3)
                .ok_or_else(|| r240("testpit.gates.measurements.results"))?;
            results.push((
                String::from_value(&triple[0])
                    .map_err(|_| r240("testpit.gates.measurements.results"))?,
                String::from_value(&triple[1])
                    .map_err(|_| r240("testpit.gates.measurements.results"))?,
                bool::from_value(&triple[2])
                    .map_err(|_| r240("testpit.gates.measurements.results"))?,
            ));
        }
        Ok(Self {
            inputs,
            thresholds,
            controls,
            results,
        })
    }
}

/// Build a canonical [`OracleMeasurementsDoc`] (`["measurements", inputs, thresholds, controls, results]`)
/// for `GATE-ORACLE-01` (`B3D-WP-00-12`, `B3D-WP-08-13`, `B3D-WP-08-16`).
pub fn build_oracle_gate_measurement_doc(
    inputs: Vec<(String, Digest32)>,
    closures: &[ClosureScanReport],
    planted_generator_caught: (bool, String),
    planted_oracle_caught: (bool, String),
    negatives: &PlantedNegativesReport,
    coverage: &OracleRootsReport,
) -> OracleMeasurementsDoc {
    let thresholds = vec![
        ("ci_fixture_generators".to_owned(), "0".to_owned()),
        ("ci_oracle_tools".to_owned(), "0".to_owned()),
        ("planted_generator_caught".to_owned(), "1".to_owned()),
        ("planted_negatives_accepted".to_owned(), "0".to_owned()),
        ("planted_oracle_caught".to_owned(), "1".to_owned()),
        ("prod_fixture_generators".to_owned(), "0".to_owned()),
        ("prod_forbidden_verify_edges".to_owned(), "0".to_owned()),
        ("prod_oracle_tools".to_owned(), "0".to_owned()),
    ];

    let mut results = Vec::new();
    for c in closures {
        results.push((
            format!("graph.{}.production.oracle_tools", c.closure),
            format_findings(&c.production.oracle_tools),
            c.production.oracle_tools.is_empty(),
        ));
        results.push((
            format!("graph.{}.production.fixture_generators", c.closure),
            format_findings(&c.production.fixture_generators),
            c.production.fixture_generators.is_empty(),
        ));
        results.push((
            format!("graph.{}.production.forbidden_verify_edges", c.closure),
            format_findings(&c.production.forbidden_verify_edges),
            c.production.forbidden_verify_edges.is_empty(),
        ));
        results.push((
            format!("graph.{}.ci.oracle_tools", c.closure),
            format_findings(&c.ci.oracle_tools),
            c.ci.oracle_tools.is_empty(),
        ));
        results.push((
            format!("graph.{}.ci.fixture_generators", c.closure),
            format_findings(&c.ci.fixture_generators),
            c.ci.fixture_generators.is_empty(),
        ));
    }

    results.push((
        "control.planted_generator".to_owned(),
        planted_generator_caught.1,
        planted_generator_caught.0,
    ));
    results.push((
        "control.planted_oracle".to_owned(),
        planted_oracle_caught.1,
        planted_oracle_caught.0,
    ));

    // One result count per CaptureError class (B3D-WP-08-13) plus 218, 526, and 0 accepted.
    let rep = &negatives.verify_report;
    results.push((
        "negatives.CaptureError.Missing".to_owned(),
        rep.missing.to_string(),
        rep.missing == 1,
    ));
    results.push((
        "negatives.CaptureError.SelfOracle".to_owned(),
        rep.self_oracle.to_string(),
        rep.self_oracle == 2,
    ));
    results.push((
        "negatives.CaptureError.Malformed".to_owned(),
        rep.malformed.to_string(),
        rep.malformed == 2,
    ));
    results.push((
        "negatives.CaptureError.Unlisted".to_owned(),
        rep.unlisted.to_string(),
        rep.unlisted == 1,
    ));
    results.push((
        "negatives.CaptureError.UnreviewedRegeneration".to_owned(),
        rep.unreviewed_regeneration.to_string(),
        rep.unreviewed_regeneration == 1,
    ));
    results.push((
        "negatives.FFOREST_REF_218".to_owned(),
        rep.digest_mismatch_218.to_string(),
        rep.digest_mismatch_218 == 1,
    ));
    results.push((
        "negatives.FFOREST_REF_526".to_owned(),
        rep.tool_unpinned_526.to_string(),
        rep.tool_unpinned_526 == 2,
    ));
    results.push((
        "negatives.accepted".to_owned(),
        rep.verified.to_string(),
        rep.verified == 0 && negatives.all_matched,
    ));

    for root in &coverage.roots {
        let val = match (&root.report, &root.load_error) {
            (Some(r), None) => format!("verified={}", r.verified),
            (_, Some(err)) => format!("error={err}"),
            (None, None) => "error=missing".to_owned(),
        };
        results.push((format!("coverage.{}", root.path), val, root.is_clean()));
    }

    OracleMeasurementsDoc {
        inputs,
        thresholds,
        controls: negatives.controls.clone(),
        results,
    }
}

fn format_findings(items: &[String]) -> String {
    if items.is_empty() {
        "0".to_owned()
    } else {
        format!("{}:{}", items.len(), items.join(","))
    }
}

/// Encode an [`OracleMeasurementsDoc`] into canonical P-8 `["measurements", inputs, thresholds, controls, results]`
/// and return `(p8_bytes, derive_key("FMT-GATEREC-1", p8_bytes))`.
pub fn encode_and_hash_measurements_doc(
    doc: &OracleMeasurementsDoc,
) -> Result<(Vec<u8>, Digest32), Refusal> {
    let inputs = Value::Array(
        doc.inputs
            .iter()
            .map(|(p, d)| Value::Array(vec![Value::str(p.as_str()), d.to_value()]))
            .collect(),
    );
    let thresholds = Value::Array(
        doc.thresholds
            .iter()
            .map(|(k, v)| Value::Array(vec![Value::str(k.as_str()), Value::str(v.as_str())]))
            .collect(),
    );
    let controls = Value::Array(doc.controls.clone());
    let results = Value::Array(
        doc.results
            .iter()
            .map(|(n, v, met)| {
                Value::Array(vec![
                    Value::str(n.as_str()),
                    Value::str(v.as_str()),
                    Value::Bool(*met),
                ])
            })
            .collect(),
    );
    let root = Value::Array(vec![
        Value::str("measurements"),
        inputs,
        thresholds,
        controls,
        results,
    ]);
    let bytes = canonical::encode(&root)
        .map_err(|_| Refusal::at(REF_240, "testpit.gates.encode").expect("registered 240"))?;
    let digest = Digest32::derive(FMT_GATEREC_DOMAIN, &bytes);
    Ok((bytes, digest))
}

/// Build a planted scratch Cargo workspace under `scratch_dir` containing a dummy `fforest-app`
/// workspace member with a dev-dependency on the fixture stub package under `dep_rel_dir`, run
/// real `cargo metadata --offline --format-version 1`, and scan it.
pub fn run_planted_workspace_control(
    scratch_dir: &Path,
    fixture_dir: &Path,
    dep_rel_dir: &str,
    dep_pkg_name: &str,
    dep_alias: Option<&str>,
) -> Result<ClosureScanReport, TestpitError> {
    if scratch_dir.exists() {
        let _ = fs::remove_dir_all(scratch_dir);
    }
    let dep_dest = scratch_dir.join(dep_rel_dir);
    let app_dest = scratch_dir.join("crates/fforest-app");
    fs::create_dir_all(dep_dest.join("src"))
        .map_err(|e| meta_err(format!("create scratch dep dir: {e}")))?;
    fs::create_dir_all(app_dest.join("src"))
        .map_err(|e| meta_err(format!("create scratch app dir: {e}")))?;

    let dep_toml = fs::read_to_string(fixture_dir.join("Cargo.toml.fixture"))
        .map_err(|e| meta_err(format!("read Cargo.toml.fixture: {e}")))?;
    let dep_lib = fs::read_to_string(fixture_dir.join("src/lib.rs.fixture"))
        .map_err(|e| meta_err(format!("read src/lib.rs.fixture: {e}")))?;
    fs::write(dep_dest.join("Cargo.toml"), dep_toml)
        .map_err(|e| meta_err(format!("write dep Cargo.toml: {e}")))?;
    fs::write(dep_dest.join("src/lib.rs"), dep_lib)
        .map_err(|e| meta_err(format!("write dep src/lib.rs: {e}")))?;

    let dep_key = dep_alias.unwrap_or(dep_pkg_name);
    let dep_line = match dep_alias {
        Some(_) => format!(
            "{dep_key} = {{ package = \"{dep_pkg_name}\", path = \"../../{dep_rel_dir}\" }}"
        ),
        None => format!("{dep_key} = {{ path = \"../../{dep_rel_dir}\" }}"),
    };
    let app_toml = format!(
        "[package]\nname = \"fforest-app\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[dev-dependencies]\n{dep_line}\n"
    );
    fs::write(app_dest.join("Cargo.toml"), app_toml)
        .map_err(|e| meta_err(format!("write app Cargo.toml: {e}")))?;
    fs::write(app_dest.join("src/lib.rs"), "pub fn ok() -> bool { true }\n")
        .map_err(|e| meta_err(format!("write app src/lib.rs: {e}")))?;

    let root_toml = "[workspace]\nresolver = \"3\"\nmembers = [\"crates/fforest-app\"]\n";
    let root_manifest = scratch_dir.join("Cargo.toml");
    fs::write(&root_manifest, root_toml)
        .map_err(|e| meta_err(format!("write root Cargo.toml: {e}")))?;

    let json = run_cargo_metadata_offline(&root_manifest)?;
    let report = scan_cargo_metadata_json("planted", &json, &BTreeMap::new())?;
    let _ = fs::remove_dir_all(scratch_dir);
    Ok(report)
}

/// Plain BLAKE3 digest of a file's raw bytes (`B3D-WP-00-12` `inputs` entry hashing).
pub fn plain_blake3_file(path: &Path) -> Result<Digest32, TestpitError> {
    let bytes = fs::read(path)
        .map_err(|e| meta_err(format!("read input {}: {e}", path.display())))?;
    Ok(Digest32(hash_bytes(&bytes).0))
}

/// CLI entrypoint for `examples/oracle_gate_probe.rs` (`e2e/wp08_gate_oracle.sh`, Layer T).
pub fn run_oracle_gate_probe_cli() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let step = args.first().map(String::as_str).unwrap_or("");
    let verify_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = verify_root
        .parent()
        .and_then(Path::parent)
        .expect("repo root")
        .to_path_buf();

    match step {
        "scan_real" => {
            let main_json = match run_cargo_metadata(&root.join("Cargo.toml")) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("{e}");
                    return i32::from(e.exit_code());
                }
            };
            let ingest_json = match run_cargo_metadata(&root.join("ingest/Cargo.toml")) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("{e}");
                    return i32::from(e.exit_code());
                }
            };
            let main_meta = parse_cargo_metadata(&main_json).expect("main meta");
            let ingest_meta = parse_cargo_metadata(&ingest_json).expect("ingest meta");
            let main_scan = scan_cargo_metadata(
                "main",
                &main_meta,
                &scan_workspace_sources_for_forbidden_verify(&main_meta),
            );
            let ingest_scan = scan_cargo_metadata(
                "ingest",
                &ingest_meta,
                &scan_workspace_sources_for_forbidden_verify(&ingest_meta),
            );
            let ok = main_scan.is_clean() && ingest_scan.is_clean();
            println!(
                "{{\"main_prod\":{},\"main_ci\":{},\"ingest_prod\":{},\"ingest_ci\":{},\"verdict\":\"{}\"}}",
                main_scan.production.total_findings(),
                main_scan.ci.total_findings(),
                ingest_scan.production.total_findings(),
                ingest_scan.ci.total_findings(),
                if ok { "Pass" } else { "Fail" }
            );
            if ok { 0 } else { 1 }
        }
        "planted_controls" => {
            let scratch = root.join(format!("target/oracle_probe_planted_{}", std::process::id()));
            let gen_rep = run_planted_workspace_control(
                &scratch.join("gen"),
                &verify_root.join("tests/fixtures/gate_oracle_01/planted_generator"),
                "lab/planted_generator",
                "planted-fixture-generator",
                None,
            )
            .expect("planted generator");
            let ora_rep = run_planted_workspace_control(
                &scratch.join("ora"),
                &verify_root.join("tests/fixtures/gate_oracle_01/planted_oracle"),
                "vendor/gdal_stub",
                "gdal-sys",
                Some("renamed_geo_binding"),
            )
            .expect("planted oracle");
            let _ = fs::remove_dir_all(&scratch);
            let caught = gen_rep.verdict() == Verdict::Fail
                && gen_rep.ci.fixture_generators == vec!["planted-fixture-generator".to_owned()]
                && ora_rep.verdict() == Verdict::Fail
                && ora_rep.ci.oracle_tools == vec!["gdal-sys".to_owned()];
            println!(
                "{{\"planted_generator\":\"{}\",\"planted_oracle\":\"{}\",\"caught\":{}}}",
                gen_rep.ci.fixture_generators.join(","),
                ora_rep.ci.oracle_tools.join(","),
                caught
            );
            if caught { 0 } else { 1 }
        }
        "negatives" => {
            let negs = verify_planted_negatives(
                &verify_root.join("tests/fixtures/gate_oracle_01/negatives"),
            )
            .expect("verify negatives");
            let r = &negs.verify_report;
            println!(
                "{{\"accepted\":{},\"missing\":{},\"self_oracle\":{},\"malformed\":{},\"unlisted\":{},\"unreviewed_regen\":{},\"ref_218\":{},\"ref_526\":{},\"worst_exit\":{},\"all_matched\":{}}}",
                r.verified,
                r.missing,
                r.self_oracle,
                r.malformed,
                r.unlisted,
                r.unreviewed_regeneration,
                r.digest_mismatch_218,
                r.tool_unpinned_526,
                r.worst_exit(),
                negs.all_matched
            );
            if negs.all_matched { 0 } else { 1 }
        }
        "roots_coverage" => {
            let cov = verify_oracle_roots(
                &root,
                &verify_root.join("tests/fixtures/roots.json"),
                None,
                None,
            )
            .expect("roots coverage");
            let testpit = cov
                .roots
                .iter()
                .find(|r| r.path == "crates/fforest-verify/tests/fixtures/testpit")
                .expect("testpit root");
            println!(
                "{{\"oracle_roots\":{},\"testpit_verified\":{},\"testpit_clean\":{},\"all_clean\":{}}}",
                cov.roots.len(),
                testpit.verified_count(),
                testpit.is_clean(),
                cov.all_clean
            );
            if testpit.is_clean() && testpit.verified_count() == 2 {
                0
            } else {
                1
            }
        }
        "measurement_doc" => {
            let main_json = run_cargo_metadata(&root.join("Cargo.toml")).expect("main");
            let main_meta = parse_cargo_metadata(&main_json).expect("meta");
            let main_scan = scan_cargo_metadata(
                "main",
                &main_meta,
                &scan_workspace_sources_for_forbidden_verify(&main_meta),
            );
            let negs = verify_planted_negatives(
                &verify_root.join("tests/fixtures/gate_oracle_01/negatives"),
            )
            .expect("negatives");
            let cov = verify_oracle_roots(
                &root,
                &verify_root.join("tests/fixtures/roots.json"),
                None,
                None,
            )
            .expect("coverage");
            let inputs = vec![(
                "Cargo.lock".to_owned(),
                plain_blake3_file(&root.join("Cargo.lock")).expect("Cargo.lock"),
            )];
            let doc = build_oracle_gate_measurement_doc(
                inputs,
                &[main_scan],
                (true, "1:planted-fixture-generator".to_owned()),
                (true, "1:gdal-sys".to_owned()),
                &negs,
                &cov,
            );
            let (bytes, digest) = encode_and_hash_measurements_doc(&doc).expect("encode");
            println!(
                "{{\"bytes\":{},\"digest\":\"{}\",\"controls\":{},\"results\":{}}}",
                bytes.len(),
                digest.to_hex(),
                doc.controls.len(),
                doc.results.len()
            );
            0
        }
        _ => {
            eprintln!("unknown step: {step}");
            2
        }
    }
}

// ----------------------------------------------------------------------------- Unit tests (BD-272)

#[cfg(test)]
pub mod tests {
    use super::*;

    fn fixture_metadata(
        workspace_root: &str,
        workspace_members: &[&str],
        packages_json: &str,
        nodes_json: &str,
    ) -> Vec<u8> {
        let members = workspace_members
            .iter()
            .map(|m| format!("\"{m}\""))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"workspace_root\":\"{workspace_root}\",\"workspace_members\":[{members}],\"packages\":[{packages_json}],\"resolve\":{{\"nodes\":[{nodes_json}]}}}}"
        )
        .into_bytes()
    }

    fn verify_crate_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn scan_clean_fixture_graph_zero() {
        let pkgs = r#"
            {"id":"fforest-core 0.0.0","name":"fforest-core","source":null,"manifest_path":"/repo/crates/fforest-core/Cargo.toml","dependencies":[]},
            {"id":"fforest-verify 0.0.0","name":"fforest-verify","source":null,"manifest_path":"/repo/crates/fforest-verify/Cargo.toml","dependencies":[{"name":"fforest-core","kind":null,"features":[]}]},
            {"id":"fforest-cli 0.0.0","name":"fforest-cli","source":null,"manifest_path":"/repo/crates/fforest-cli/Cargo.toml","dependencies":[{"name":"fforest-core","kind":null,"features":[]},{"name":"fforest-verify","kind":null,"features":[]}]},
            {"id":"xtask 0.0.0","name":"xtask","source":null,"manifest_path":"/repo/crates/xtask/Cargo.toml","dependencies":[]}
        "#;
        let nodes = r#"
            {"id":"fforest-core 0.0.0","features":[],"deps":[]},
            {"id":"fforest-verify 0.0.0","features":["conformal-hardening"],"deps":[{"pkg":"fforest-core 0.0.0","dep_kinds":[{"kind":null}]}]},
            {"id":"fforest-cli 0.0.0","features":[],"deps":[{"pkg":"fforest-core 0.0.0","dep_kinds":[{"kind":null}]},{"pkg":"fforest-verify 0.0.0","dep_kinds":[{"kind":null}]}]},
            {"id":"xtask 0.0.0","features":[],"deps":[]}
        "#;
        let json = fixture_metadata(
            "/repo",
            &[
                "fforest-core 0.0.0",
                "fforest-verify 0.0.0",
                "fforest-cli 0.0.0",
                "xtask 0.0.0",
            ],
            pkgs,
            nodes,
        );
        let rep = scan_cargo_metadata_json("main", &json, &BTreeMap::new()).expect("scan");
        assert!(rep.is_clean());
        assert_eq!(rep.production.total_findings(), 0);
        assert_eq!(rep.ci.total_findings(), 0);
        assert_eq!(rep.verdict(), Verdict::Pass);
    }

    #[test]
    fn scan_detects_oracle_by_name() {
        for tool in FF_ORA_TOOL_NAMES {
            assert!(is_oracle_package(tool, None), "exact {tool}");
            assert!(
                is_oracle_package(&format!("{tool}-sys"), None),
                "sys {tool}-sys"
            );
        }
        assert!(is_oracle_package("libsqlite3-sys", None));
        assert!(!is_oracle_package("fforest-core", None));
        assert!(!is_oracle_package("asupersync", None));

        let pkgs = r#"
            {"id":"fforest-cli 0.0.0","name":"fforest-cli","source":null,"manifest_path":"/repo/crates/fforest-cli/Cargo.toml","dependencies":[{"name":"gdal-sys","kind":null,"features":[]}]},
            {"id":"gdal-sys 0.1.0","name":"gdal-sys","source":"registry+https://github.com/rust-lang/crates.io-index","manifest_path":"/cargo/gdal-sys/Cargo.toml","dependencies":[]}
        "#;
        let nodes = r#"
            {"id":"fforest-cli 0.0.0","features":[],"deps":[{"pkg":"gdal-sys 0.1.0","dep_kinds":[{"kind":null}]}]},
            {"id":"gdal-sys 0.1.0","features":[],"deps":[]}
        "#;
        let json = fixture_metadata("/repo", &["fforest-cli 0.0.0"], pkgs, nodes);
        let rep = scan_cargo_metadata_json("main", &json, &BTreeMap::new()).expect("scan");
        assert_eq!(rep.production.oracle_tools, vec!["gdal-sys".to_owned()]);
        assert_eq!(rep.ci.oracle_tools, vec!["gdal-sys".to_owned()]);
        assert_eq!(rep.verdict(), Verdict::Fail);
    }

    #[test]
    fn scan_detects_oracle_by_source() {
        let fvs_src = "git+https://github.com/USDAForestService/ForestVegetationSimulator.git?tag=2027.1.1#deadbeef";
        assert!(is_oracle_package("renamed-growth-wrapper", Some(fvs_src)));

        let pkgs = format!(
            r#"
            {{"id":"fforest-growth 0.0.0","name":"fforest-growth","source":null,"manifest_path":"/repo/crates/fforest-growth/Cargo.toml","dependencies":[{{"name":"renamed-growth-wrapper","kind":null,"features":[]}}]}},
            {{"id":"renamed-growth-wrapper 0.1.0","name":"renamed-growth-wrapper","source":"{fvs_src}","manifest_path":"/cargo/fvs/Cargo.toml","dependencies":[]}}
            "#
        );
        let nodes = r#"
            {"id":"fforest-growth 0.0.0","features":[],"deps":[{"pkg":"renamed-growth-wrapper 0.1.0","dep_kinds":[{"kind":null}]}]},
            {"id":"renamed-growth-wrapper 0.1.0","features":[],"deps":[]}
        "#;
        let json = fixture_metadata("/repo", &["fforest-growth 0.0.0"], &pkgs, nodes);
        let rep = scan_cargo_metadata_json("main", &json, &BTreeMap::new()).expect("scan");
        assert_eq!(
            rep.production.oracle_tools,
            vec!["renamed-growth-wrapper".to_owned()]
        );
    }

    #[test]
    fn scan_rule_matches_check_allowlist() {
        // B3D-WP-05a-22 shared oracle classifier table: all 9 FF-ORA tools + FVS source match,
        // while clean production/lift crates do not.
        let cases: &[(&str, Option<&str>, bool)] = &[
            ("fvs", None, true),
            ("highs", None, true),
            ("highs-sys", None, true),
            ("gdal", None, true),
            ("gdal-sys", None, true),
            ("proj", None, true),
            ("proj-sys", None, true),
            ("pdal", None, true),
            ("sqlite3", None, true),
            ("libsqlite3-sys", None, true),
            ("curl", None, true),
            ("bsdtar", None, true),
            ("pdftotext", None, true),
            (
                "vendor-wrapper",
                Some("git+https://github.com/USDAForestService/ForestVegetationSimulator.git"),
                true,
            ),
            ("fforest-core", None, false),
            ("fforest-verify", None, false),
            ("fsqlite", None, false),
            ("asupersync", None, false),
        ];
        for &(name, src, want) in cases {
            assert_eq!(
                is_oracle_package(name, src),
                want,
                "oracle classification mismatch for ({name}, {src:?})"
            );
        }
    }

    #[test]
    fn scan_detects_lab_generator() {
        assert!(is_fixture_generator(
            "/repo/lab/fvs_capture/Cargo.toml",
            "/repo",
            "fvs-capture"
        ));
        assert!(!is_fixture_generator(
            "/repo/crates/fforest-core/Cargo.toml",
            "/repo",
            "fforest-core"
        ));

        let pkgs = r#"
            {"id":"fforest-growth 0.0.0","name":"fforest-growth","source":null,"manifest_path":"/repo/crates/fforest-growth/Cargo.toml","dependencies":[{"name":"fvs-capture","kind":null,"features":[]}]},
            {"id":"fvs-capture 0.0.0","name":"fvs-capture","source":null,"manifest_path":"/repo/lab/fvs_capture/Cargo.toml","dependencies":[]}
        "#;
        let nodes = r#"
            {"id":"fforest-growth 0.0.0","features":[],"deps":[{"pkg":"fvs-capture 0.0.0","dep_kinds":[{"kind":null}]}]},
            {"id":"fvs-capture 0.0.0","features":[],"deps":[]}
        "#;
        let json = fixture_metadata("/repo", &["fforest-growth 0.0.0"], pkgs, nodes);
        let rep = scan_cargo_metadata_json("main", &json, &BTreeMap::new()).expect("scan");
        assert_eq!(
            rep.production.fixture_generators,
            vec!["fvs-capture".to_owned()]
        );
        assert_eq!(rep.ci.fixture_generators, vec!["fvs-capture".to_owned()]);
    }

    #[test]
    fn scan_detects_planted_generator() {
        let fix = verify_crate_root().join("tests/fixtures/gate_oracle_01/planted_generator");
        assert!(fix.join("Cargo.toml.fixture").is_file());
        let pkgs = r#"
            {"id":"fforest-app 0.0.0","name":"fforest-app","source":null,"manifest_path":"/tmp/ws/crates/fforest-app/Cargo.toml","dependencies":[{"name":"planted-fixture-generator","kind":"dev","features":[]}]},
            {"id":"planted-fixture-generator 0.0.0","name":"planted-fixture-generator","source":null,"manifest_path":"/tmp/ws/lab/planted_generator/Cargo.toml","dependencies":[]}
        "#;
        let nodes = r#"
            {"id":"fforest-app 0.0.0","features":[],"deps":[{"pkg":"planted-fixture-generator 0.0.0","dep_kinds":[{"kind":"dev"}]}]},
            {"id":"planted-fixture-generator 0.0.0","features":[],"deps":[]}
        "#;
        let json = fixture_metadata("/tmp/ws", &["fforest-app 0.0.0"], pkgs, nodes);
        let rep = scan_cargo_metadata_json("planted", &json, &BTreeMap::new()).expect("scan");
        assert!(rep.production.fixture_generators.is_empty());
        assert_eq!(
            rep.ci.fixture_generators,
            vec!["planted-fixture-generator".to_owned()]
        );
        assert_eq!(rep.verdict(), Verdict::Fail);
    }

    #[test]
    fn scan_detects_dev_dependency_in_ci_graph() {
        let pkgs = r#"
            {"id":"fforest-core 0.0.0","name":"fforest-core","source":null,"manifest_path":"/repo/crates/fforest-core/Cargo.toml","dependencies":[{"name":"highs","kind":"dev","features":[]}]},
            {"id":"highs 1.0.0","name":"highs","source":"registry+https://github.com/rust-lang/crates.io-index","manifest_path":"/cargo/highs/Cargo.toml","dependencies":[]}
        "#;
        let nodes = r#"
            {"id":"fforest-core 0.0.0","features":[],"deps":[{"pkg":"highs 1.0.0","dep_kinds":[{"kind":"dev"}]}]},
            {"id":"highs 1.0.0","features":[],"deps":[]}
        "#;
        let json = fixture_metadata("/repo", &["fforest-core 0.0.0"], pkgs, nodes);
        let rep = scan_cargo_metadata_json("main", &json, &BTreeMap::new()).expect("scan");
        assert!(
            rep.production.oracle_tools.is_empty(),
            "dev-only oracle must not appear in production graph"
        );
        assert_eq!(
            rep.ci.oracle_tools,
            vec!["highs".to_owned()],
            "dev-only oracle must be caught in CI graph"
        );
        assert_eq!(rep.verdict(), Verdict::Fail);
    }

    #[test]
    fn scan_forbidden_fforest_verify_edge() {
        // K4 scores/monitors/forecast from fforest-cli are allowed; t-layer feature or
        // fforest_verify::{testpit,gates} import from production is forbidden (B3D-WP-08-16).
        let k4_source = "use fforest_verify::scores::brier;\nuse fforest_verify::forecast::cal;\n";
        assert!(find_forbidden_verify_paths_in_source(k4_source).is_empty());

        let bad_source = "use fforest_verify::testpit::verify_root;\n";
        assert_eq!(
            find_forbidden_verify_paths_in_source(bad_source),
            vec!["fforest_verify::testpit".to_owned()]
        );

        let pkgs = r#"
            {"id":"fforest-verify 0.0.0","name":"fforest-verify","source":null,"manifest_path":"/repo/crates/fforest-verify/Cargo.toml","dependencies":[]},
            {"id":"fforest-cli 0.0.0","name":"fforest-cli","source":null,"manifest_path":"/repo/crates/fforest-cli/Cargo.toml","dependencies":[{"name":"fforest-verify","kind":null,"features":["t-layer"]}]}
        "#;
        let nodes = r#"
            {"id":"fforest-verify 0.0.0","features":["t-layer"],"deps":[]},
            {"id":"fforest-cli 0.0.0","features":[],"deps":[{"pkg":"fforest-verify 0.0.0","dep_kinds":[{"kind":null}]}]}
        "#;
        let json = fixture_metadata(
            "/repo",
            &["fforest-verify 0.0.0", "fforest-cli 0.0.0"],
            pkgs,
            nodes,
        );
        let mut imports = BTreeMap::new();
        imports.insert(
            "fforest-cli".to_owned(),
            vec!["fforest_verify::testpit".to_owned()],
        );
        let rep = scan_cargo_metadata_json("main", &json, &imports).expect("scan");
        assert_eq!(
            rep.production.forbidden_verify_edges,
            vec![
                "fforest-cli:fforest-verify/t-layer".to_owned(),
                "fforest-cli:fforest_verify::testpit".to_owned(),
            ]
        );
        assert_eq!(rep.verdict(), Verdict::Fail);
    }

    #[test]
    fn scan_finding_fails_without_code() {
        let pkgs = r#"
            {"id":"fforest-cli 0.0.0","name":"fforest-cli","source":null,"manifest_path":"/repo/crates/fforest-cli/Cargo.toml","dependencies":[{"name":"proj-sys","kind":null,"features":[]}]},
            {"id":"proj-sys 0.1.0","name":"proj-sys","source":"registry+https://github.com/rust-lang/crates.io-index","manifest_path":"/cargo/proj-sys/Cargo.toml","dependencies":[]}
        "#;
        let nodes = r#"
            {"id":"fforest-cli 0.0.0","features":[],"deps":[{"pkg":"proj-sys 0.1.0","dep_kinds":[{"kind":null}]}]},
            {"id":"proj-sys 0.1.0","features":[],"deps":[]}
        "#;
        let json = fixture_metadata("/repo", &["fforest-cli 0.0.0"], pkgs, nodes);
        let rep = scan_cargo_metadata_json("main", &json, &BTreeMap::new()).expect("scan");
        assert_eq!(rep.verdict(), Verdict::Fail);
        assert_eq!(rep.refusal_code(), None, "B3D-WP-08-16: no refusal code");

        let negs = verify_planted_negatives(
            &verify_crate_root().join("tests/fixtures/gate_oracle_01/negatives"),
        )
        .expect("negatives");
        let cov = OracleRootsReport {
            roots: Vec::new(),
            total_verified: 0,
            all_clean: true,
        };
        let doc = build_oracle_gate_measurement_doc(
            Vec::new(),
            &[rep],
            (true, "1:planted-fixture-generator".to_owned()),
            (true, "1:gdal-sys".to_owned()),
            &negs,
            &cov,
        );
        let (val, met) = doc
            .result("graph.main.production.oracle_tools")
            .expect("result row");
        assert!(!met);
        assert!(val.contains("proj-sys"), "offending package in results: {val}");
    }

    #[test]
    fn rejection_counts_exact() {
        let neg_root = verify_crate_root().join("tests/fixtures/gate_oracle_01/negatives");
        let rep = verify_planted_negatives(&neg_root).expect("verify planted negatives");
        assert!(
            rep.all_matched,
            "mismatches: {:?}, report: {:?}",
            rep.mismatches, rep.verify_report
        );
        assert_eq!(rep.verify_report.verified, 0);
        assert_eq!(rep.verify_report.missing, 1);
        assert_eq!(rep.verify_report.self_oracle, 2);
        assert_eq!(rep.verify_report.malformed, 2);
        assert_eq!(rep.verify_report.unlisted, 1);
        assert_eq!(rep.verify_report.unreviewed_regeneration, 1);
        assert_eq!(rep.verify_report.digest_mismatch_218, 1);
        assert_eq!(rep.verify_report.tool_unpinned_526, 2);
        assert_eq!(rep.verify_report.worst_exit(), 8);
        assert_eq!(rep.controls.len(), PLANTED_NEGATIVE_EXPECTATIONS.len());
    }

    #[test]
    fn coverage_from_roots_json() {
        let repo_root = verify_crate_root()
            .parent()
            .and_then(Path::parent)
            .expect("repo root")
            .to_path_buf();
        let scratch = std::env::temp_dir().join(format!(
            "fforest_bd272_roots_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).expect("mkdir");
        // Only list the verified testpit oracle root + planted exploits root;
        // omit any unlisted directory so we prove only roots.json oracle roots are counted.
        let roots_json = scratch.join("roots.json");
        fs::write(
            &roots_json,
            br#"[{"kind":"oracle","path":"crates/fforest-verify/tests/fixtures/testpit"},{"kind":"planted","path":"crates/fforest-verify/tests/fixtures/exploits"}]"#,
        )
        .expect("write roots.json");

        let cov = verify_oracle_roots(&repo_root, &roots_json, None, None).expect("coverage");
        assert_eq!(cov.roots.len(), 1, "planted root must not be counted");
        assert_eq!(cov.roots[0].path, "crates/fforest-verify/tests/fixtures/testpit");
        assert!(cov.all_clean, "testpit oracle root must verify clean: {:?}", cov.roots);
        assert_eq!(cov.total_verified, 2);
        let _ = fs::remove_dir_all(&scratch);
    }

    #[test]
    fn measurement_document_canonical() {
        let neg_root = verify_crate_root().join("tests/fixtures/gate_oracle_01/negatives");
        let negs = verify_planted_negatives(&neg_root).expect("negatives");
        let clean = ClosureScanReport {
            closure: "main".to_owned(),
            production: GraphFindings::default(),
            ci: GraphFindings::default(),
        };
        let cov = OracleRootsReport {
            roots: Vec::new(),
            total_verified: 2,
            all_clean: true,
        };
        let doc = build_oracle_gate_measurement_doc(
            vec![("Cargo.lock".to_owned(), Digest32([0x11; 32]))],
            &[clean],
            (true, "1:planted-fixture-generator".to_owned()),
            (true, "1:gdal-sys".to_owned()),
            &negs,
            &cov,
        );
        let (bytes, digest) = encode_and_hash_measurements_doc(&doc).expect("encode");
        let parsed = OracleMeasurementsDoc::from_p8(&bytes).expect("OracleMeasurementsDoc::from_p8");
        assert_eq!(parsed, doc);
        assert_eq!(Digest32::derive(FMT_GATEREC_DOMAIN, &bytes), digest);
        // Re-encoding yields identical bytes and digest.
        let (bytes2, digest2) = encode_and_hash_measurements_doc(&parsed).expect("re-encode");
        assert_eq!(bytes, bytes2);
        assert_eq!(digest, digest2);
    }
}
