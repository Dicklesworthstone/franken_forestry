//! GATE-LAYER-01: `xtask check-layers` (§31.5, BD-005; INV-SCOPE-2, INV-CX-1). Checks every Cargo dependency edge
//! of every member of every configured workspace, and every resolved module import of every Cargo target, against
//! the §31.5 layer table and FMT-LAYER-1 `registries/layers.toml`, and refuses FFOREST-REF-524 LayerBackEdge
//! (exit 8) for an upward edge, a same-layer edge no `[[edge]]` row states, or a path no `[[module]]` row covers.
//! `--graph <path>` writes the resolved FMT-LAYERGRAPH-1 graph (B3D-WP-00-30, -40).
//!
//! The rules, in the order [`judge`] applies them:
//!
//! - the longest `[[module]]` prefix gives a path its layer; a path with no row refuses 524;
//! - a non-library target (bin, test, bench, example, build script) may use its own package's library: that is the
//!   package's API, not an edge between layers;
//! - two paths under the same row may import each other (a boundary module and its own submodules);
//! - a same-layer import between different rows needs an `[[edge]]` row (`from` and `to` are path prefixes);
//! - T library code (`fforest-verify::{testpit,gates}` lib and bin targets, xtask) never reaches S1
//!   (B3D-WP-08-94); `fforest-verify` `tests/*.rs` integration targets are T, so they may;
//! - otherwise the §31.5 "May depend on" column decides ([`Layer::may_depend_on`]).
//!
//! A Cargo edge is shared by every target of the package, so it is allowed when some row of the package (for a
//! build dependency: the crate row, the build script's) may depend on some row of the dependency under the same
//! rules (dev dependencies serve test code, so the T-library restriction does not apply to them); the module scan
//! then checks each import from the module it sits in. That is why a K4 `fforest-gym::env` import of
//! `fforest-ledger` refuses although the manifest edge is allowed for the E sealer bin.
//!
//! Module paths are resolved from the source text, std only: comments and literals are skipped, `use` trees
//! (`as` aliases, `self`, globs, nested groups), `extern crate`, fully qualified paths and `crate::`/`self::`/
//! `super::` paths are resolved to canonical `package::module::item` paths, Cargo renames resolve to the package, and
//! named `pub use` re-exports resolve through to their target ("aliases resolve to it"). A re-export is an edge from
//! the alias it defines (`fforest-gym::seal` for `pub use arena::seal;` at the gym root). A glob re-export is an edge
//! from its module but is not resolved through. Dependencies outside the configured workspaces that are not
//! `fforest-*` crates are external and outside the layer table (the allowlists govern them).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::allowlist::ClosureId;
use crate::blake3::{self, ContentHash};
use crate::gates::{self, MeasureDoc, controls};
use crate::{p8, toml};

pub const LAYERS_TOML: &str = "registries/layers.toml";
/// FFOREST-REF-524 LayerBackEdge (§31.9).
pub const REFUSAL_CODE: u16 = 524;
pub const EXIT_CODE: u8 = 8;
/// The derive-key domain of the FMT-LAYERGRAPH-1 digest (the WP-01 `<FMT id>` rule).
pub const GRAPH_DOMAIN: &str = "FMT-LAYERGRAPH-1";
/// The package whose `tests/*.rs` integration targets are layer T (B3D-WP-08-94).
pub const VERIFY: &str = "fforest-verify";
/// How deep alias and re-export chains are followed.
const MAX_HOPS: u8 = 8;

spelled_enum!(
    /// A §31.5 layer.
    Layer {
        S0,
        K0,
        K1,
        K2,
        K3,
        K4,
        S1,
        E,
        V,
        U,
        T
    }
);

impl Layer {
    /// The §31.5 "May depend on" column, across layers. A same-layer import is never allowed by this column alone
    /// (it needs an `[[edge]]` row), and T library code never reaches S1 ([`judge`]).
    pub fn may_depend_on(self, to: Layer) -> bool {
        use Layer::*;
        let k = matches!(to, K0 | K1 | K2 | K3 | K4);
        match self {
            S0 => false,
            K0 => to == S0,
            K1 => matches!(to, K0 | S0),
            K2 => matches!(to, K1 | K0 | S0),
            K3 => matches!(to, K2 | K1 | K0 | S0),
            K4 => matches!(to, K3 | K2 | K1 | K0 | S0),
            S1 => k || to == S0,
            E => k || matches!(to, S1 | S0),
            V => matches!(to, K0 | K1 | S0),
            U => k || matches!(to, E | S1 | S0),
            T => to != T,
        }
    }

    /// `"S1 may depend on S0, K0, … only"`, for messages.
    fn allowed_sentence(self) -> String {
        let l: Vec<&str> = Layer::ALL
            .iter()
            .filter(|t| self.may_depend_on(**t))
            .map(|t| t.name())
            .collect();
        if l.is_empty() {
            format!("{self} may depend on std only")
        } else {
            format!("{self} may depend on {} only", l.join(", "))
        }
    }
}

/// A refusal (`code` 524, or 527 for a registry outside the §30.6 subset; exit 8) or an unreadable input (exit 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayersError {
    pub code: Option<u16>,
    pub message: String,
}

impl LayersError {
    pub fn exit(&self) -> u8 {
        if self.code.is_some() { EXIT_CODE } else { 5 }
    }
}

impl fmt::Display for LayersError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(REFUSAL_CODE) => write!(f, "FFOREST-REF-524 LayerBackEdge: {}", self.message),
            _ => f.write_str(&self.message),
        }
    }
}

fn back_edge(message: impl Into<String>) -> LayersError {
    LayersError {
        code: Some(REFUSAL_CODE),
        message: message.into(),
    }
}

fn io_error(message: impl Into<String>) -> LayersError {
    LayersError {
        code: None,
        message: format!("check-layers: {}", message.into()),
    }
}

/// Whether `path` is `prefix` or lies under it (`a::b` is within `a`; `ab` is not).
pub fn within(path: &str, prefix: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|r| r.starts_with("::"))
}

/// Look up the longest key `k` in `map` such that `within(path, k)`.
pub(crate) fn longest_within<'a>(
    map: &'a BTreeMap<String, String>,
    path: &str,
) -> Option<(&'a str, &'a str)> {
    if let Some((k, v)) = map.get_key_value(path) {
        return Some((k.as_str(), v.as_str()));
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 {
        let mut i = bytes.len() - 2;
        loop {
            if bytes[i] == b':'
                && bytes[i + 1] == b':'
                && let Some((k, v)) = map.get_key_value(&path[..i])
            {
                return Some((k.as_str(), v.as_str()));
            }
            if i == 0 {
                break;
            }
            i -= 1;
        }
    }
    None
}

// ------------------------------------------------------------------------------------------------ FMT-LAYER-1

/// A `[[module]]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleRow {
    pub path: String,
    pub layer: Layer,
}

/// An `[[edge]]` row: a same-layer order the table states (`from` may import `to`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeRow {
    pub from: String,
    pub to: String,
}

/// FMT-LAYER-1 `registries/layers.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Registry {
    pub modules: Vec<ModuleRow>,
    pub edges: Vec<EdgeRow>,
}

impl Registry {
    /// The row the longest module prefix of `path` selects.
    pub fn row(&self, path: &str) -> Option<&ModuleRow> {
        self.modules
            .iter()
            .filter(|m| within(path, &m.path))
            .max_by_key(|m| m.path.len())
    }

    /// The rows at or under `path` (a package's crate row and its boundary modules).
    pub fn rows_under<'a>(&'a self, path: &'a str) -> impl Iterator<Item = &'a ModuleRow> + 'a {
        self.modules.iter().filter(move |m| within(&m.path, path))
    }

    /// Whether an `[[edge]]` row lets `from` import `to`.
    pub fn edge_allows(&self, from: &str, to: &str) -> bool {
        self.edges
            .iter()
            .any(|e| within(from, &e.from) && within(to, &e.to))
    }
}

/// A FMT-LAYER-1 path: a package name, then `::`-separated module (or target) names.
pub fn valid_path(path: &str) -> bool {
    let mut segs = path.split("::");
    let pkg = segs.next().unwrap_or("");
    let pkg_ok = pkg.starts_with(|c: char| c.is_ascii_lowercase())
        && pkg
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    pkg_ok
        && segs.all(|s| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
}

fn str_field(file: &str, row: &str, t: &toml::Table, key: &str) -> Result<String, LayersError> {
    match t.get(key) {
        Some(toml::Value::Str(s)) => Ok(s.clone()),
        _ => Err(back_edge(format!(
            "{file}: a [[{row}]] row has no string `{key}`"
        ))),
    }
}

/// Decode and check FMT-LAYER-1: only `[[module]]` (`path`, `layer`) and `[[edge]]` (`from`, `to`) rows; modules
/// strictly sorted by path, edges strictly sorted by (from, to); every layer one of the eleven; every edge endpoint
/// covered by a module row, both endpoints in one layer, and no order stated in both directions.
pub fn parse_registry(file: &str, bytes: &[u8]) -> Result<Registry, LayersError> {
    let doc = toml::parse(file, bytes).map_err(|v| LayersError {
        code: Some(toml::REFUSAL_CODE),
        message: v.to_string(),
    })?;
    let mut reg = Registry::default();
    for (key, value) in &doc.root.entries {
        let toml::Value::Array(items) = value else {
            return Err(back_edge(format!(
                "{file}: `{key}` must be an array of tables"
            )));
        };
        for item in items {
            let toml::Value::Table(t) = item else {
                return Err(back_edge(format!(
                    "{file}: `{key}` must be an array of tables"
                )));
            };
            let keys: Vec<&str> = t.entries.iter().map(|(k, _)| k.as_str()).collect();
            match key.as_str() {
                "module" => {
                    if keys != ["path", "layer"] {
                        return Err(back_edge(format!(
                            "{file}: a [[module]] row has keys {keys:?}; FMT-LAYER-1 rows are exactly `path`, `layer`"
                        )));
                    }
                    let path = str_field(file, "module", t, "path")?;
                    let layer = str_field(file, "module", t, "layer")?;
                    let layer = Layer::parse(&layer).ok_or_else(|| {
                        back_edge(format!(
                            "{file}: module `{path}` has unknown layer `{layer}` (S0, K0-K4, S1, E, V, U or T, §31.5)"
                        ))
                    })?;
                    reg.modules.push(ModuleRow { path, layer });
                }
                "edge" => {
                    if keys != ["from", "to"] {
                        return Err(back_edge(format!(
                            "{file}: an [[edge]] row has keys {keys:?}; FMT-LAYER-1 edge rows are exactly `from`, `to`"
                        )));
                    }
                    reg.edges.push(EdgeRow {
                        from: str_field(file, "edge", t, "from")?,
                        to: str_field(file, "edge", t, "to")?,
                    });
                }
                other => {
                    return Err(back_edge(format!(
                        "{file}: top-level `{other}` is not FMT-LAYER-1 (only [[module]] and [[edge]] rows)"
                    )));
                }
            }
        }
    }
    for m in &reg.modules {
        if !valid_path(&m.path) {
            return Err(back_edge(format!(
                "{file}: module path `{}` is not `package[::module…]`",
                m.path
            )));
        }
    }
    for w in reg.modules.windows(2) {
        if w[0].path >= w[1].path {
            return Err(back_edge(format!(
                "{file}: [[module]] rows must sort strictly by path (`{}` precedes `{}`)",
                w[0].path, w[1].path
            )));
        }
    }
    for w in reg.edges.windows(2) {
        if (&w[0].from, &w[0].to) >= (&w[1].from, &w[1].to) {
            return Err(back_edge(format!(
                "{file}: [[edge]] rows must sort strictly by (from, to) (`{} → {}` precedes `{} → {}`)",
                w[0].from, w[0].to, w[1].from, w[1].to
            )));
        }
    }
    for e in &reg.edges {
        let name = format!("{file}: edge `{} → {}`", e.from, e.to);
        let (Some(f), Some(t)) = (reg.row(&e.from), reg.row(&e.to)) else {
            return Err(back_edge(format!(
                "{name}: an endpoint has no [[module]] row"
            )));
        };
        if f.layer != t.layer {
            return Err(back_edge(format!(
                "{name} crosses layers ({} → {}); an [[edge]] row states a same-layer order only",
                f.layer, t.layer
            )));
        }
        if reg.edges.iter().any(|r| r.from == e.to && r.to == e.from) {
            return Err(back_edge(format!(
                "{name}: the order is stated in both directions"
            )));
        }
    }
    Ok(reg)
}

// ------------------------------------------------------------------------------------------------ cargo metadata

/// A Cargo target kind, as FMT-LAYERGRAPH-1 spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TargetKind {
    Lib,
    Bin,
    Test,
    Bench,
    Example,
    CustomBuild,
}

impl TargetKind {
    pub fn name(self) -> &'static str {
        match self {
            TargetKind::Lib => "lib",
            TargetKind::Bin => "bin",
            TargetKind::Test => "test",
            TargetKind::Bench => "bench",
            TargetKind::Example => "example",
            TargetKind::CustomBuild => "custom-build",
        }
    }

    /// From a `cargo metadata` target `kind` array.
    pub fn of_cargo(kinds: &[&str]) -> Option<TargetKind> {
        let k = *kinds.first()?;
        Some(match k {
            "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro" => TargetKind::Lib,
            "bin" => TargetKind::Bin,
            "test" => TargetKind::Test,
            "bench" => TargetKind::Bench,
            "example" => TargetKind::Example,
            "custom-build" => TargetKind::CustomBuild,
            _ => return None,
        })
    }

    /// Library and binary code (and build scripts): the code a release links, where T never reaches S1.
    pub fn is_lib_code(self) -> bool {
        matches!(
            self,
            TargetKind::Lib | TargetKind::Bin | TargetKind::CustomBuild
        )
    }
}

/// A Cargo dependency kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DepKind {
    Normal,
    Dev,
    Build,
}

impl DepKind {
    pub fn name(self) -> &'static str {
        match self {
            DepKind::Normal => "normal",
            DepKind::Dev => "dev",
            DepKind::Build => "build",
        }
    }
}

/// A declared dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dep {
    /// The dependency's package name.
    pub package: String,
    /// The name the source uses for it (a Cargo rename, else the package name with `-` as `_`).
    pub extern_name: String,
    pub kind: DepKind,
}

/// A Cargo target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub kind: TargetKind,
    /// Repository-relative root source file.
    pub src: String,
}

/// A workspace member, as `cargo metadata --no-deps` reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    /// Repository-relative manifest path.
    pub manifest: String,
    pub deps: Vec<Dep>,
    pub targets: Vec<Target>,
}

impl Package {
    fn lib(&self) -> Option<&Target> {
        self.targets.iter().find(|t| t.kind == TargetKind::Lib)
    }
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned())
}

fn rel_to(root: &Path, abs: &str) -> Option<String> {
    let p = fs::canonicalize(abs).unwrap_or_else(|_| PathBuf::from(abs));
    p.strip_prefix(root)
        .ok()
        .map(|r| r.to_string_lossy().replace('\\', "/"))
}

/// `cargo metadata --no-deps` of the workspace at `rel` (repository-relative), decoded.
pub fn metadata(root: &Path, rel: &str) -> Result<Vec<Package>, LayersError> {
    let dir = root.join(rel);
    let out = Command::new(cargo())
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(&dir)
        .output()
        .map_err(|e| io_error(format!("cargo metadata in `{}`: {e}", dir.display())))?;
    if !out.status.success() {
        return Err(io_error(format!(
            "cargo metadata in `{}` failed: {}",
            dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let meta = p8::parse_lenient(&out.stdout)
        .map_err(|e| io_error(format!("cargo metadata output: {e}")))?;
    let root =
        fs::canonicalize(root).map_err(|e| io_error(format!("`{}`: {e}", root.display())))?;
    let s = |v: &p8::Value, k: &str| v.get(k).and_then(p8::Value::as_str).map(str::to_owned);
    let mut pkgs = Vec::new();
    for p in meta
        .get("packages")
        .and_then(p8::Value::as_array)
        .unwrap_or(&[])
    {
        let name = s(p, "name").unwrap_or_default();
        let manifest = s(p, "manifest_path")
            .and_then(|m| rel_to(&root, &m))
            .ok_or_else(|| {
                io_error(format!(
                    "package `{name}`: manifest outside `{}`",
                    root.display()
                ))
            })?;
        let mut deps = Vec::new();
        for d in p
            .get("dependencies")
            .and_then(p8::Value::as_array)
            .unwrap_or(&[])
        {
            let package = s(d, "name").unwrap_or_default();
            let kind = match d.get("kind").and_then(p8::Value::as_str) {
                Some("dev") => DepKind::Dev,
                Some("build") => DepKind::Build,
                _ => DepKind::Normal,
            };
            let extern_name = s(d, "rename").unwrap_or_else(|| package.replace('-', "_"));
            deps.push(Dep {
                package,
                extern_name,
                kind,
            });
        }
        let mut targets = Vec::new();
        for t in p
            .get("targets")
            .and_then(p8::Value::as_array)
            .unwrap_or(&[])
        {
            let kinds: Vec<&str> = t
                .get("kind")
                .and_then(p8::Value::as_array)
                .unwrap_or(&[])
                .iter()
                .filter_map(p8::Value::as_str)
                .collect();
            let (Some(kind), Some(tname), Some(src)) = (
                TargetKind::of_cargo(&kinds),
                s(t, "name"),
                s(t, "src_path").and_then(|p| rel_to(&root, &p)),
            ) else {
                continue;
            };
            targets.push(Target {
                name: tname,
                kind,
                src,
            });
        }
        pkgs.push(Package {
            name,
            manifest,
            deps,
            targets,
        });
    }
    Ok(pkgs)
}

// ------------------------------------------------------------------------------------------------ lexer

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Tok {
    Ident(String),
    Str(String),
    /// `::`
    Sep,
    Punct(char),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) tok: Tok,
    pub(crate) line: usize,
}

fn ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn ident_char(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// A quoted string from just after its opening `"`: (contents, index after the closing quote, newlines inside).
fn quoted(cs: &[char], mut i: usize) -> (String, usize, usize) {
    let (mut s, mut nl) = (String::new(), 0);
    while i < cs.len() && cs[i] != '"' {
        if cs[i] == '\\' {
            i += 1;
        }
        if let Some(&c) = cs.get(i) {
            nl += usize::from(c == '\n');
            s.push(c);
        }
        i += 1;
    }
    (s, (i + 1).min(cs.len()), nl)
}

/// A raw string from just after its opening `"` with `hashes` `#`s: (contents, index after it, newlines inside).
fn raw_quoted(cs: &[char], mut i: usize, hashes: usize) -> (String, usize, usize) {
    let (mut s, mut nl) = (String::new(), 0);
    while i < cs.len() {
        if cs[i] == '"'
            && cs[i + 1..]
                .iter()
                .take(hashes)
                .filter(|c| **c == '#')
                .count()
                == hashes
        {
            return (s, i + 1 + hashes, nl);
        }
        nl += usize::from(cs[i] == '\n');
        s.push(cs[i]);
        i += 1;
    }
    (s, cs.len(), nl)
}

/// Skip a char literal or a lifetime/label starting at the `'` at `i`; returns the index after it.
fn char_or_lifetime(cs: &[char], i: usize) -> usize {
    let n = cs.len();
    if cs.get(i + 1) == Some(&'\\') {
        let mut j = (i + 3).min(n);
        while j < n && cs[j] != '\'' && cs[j] != '\n' {
            j += 1;
        }
        return (j + 1).min(n);
    }
    if cs.get(i + 2) == Some(&'\'') {
        return i + 3;
    }
    let mut j = i + 1;
    while j < n && ident_char(cs[j]) {
        j += 1;
    }
    j
}

/// Rust source to identifiers, string literals, `::` and punctuation; comments, char literals, lifetimes and
/// numbers are dropped.
pub(crate) fn lex(src: &str) -> Vec<Token> {
    let cs: Vec<char> = src.chars().collect();
    let n = cs.len();
    let mut out = Vec::new();
    let (mut i, mut line) = (0usize, 1usize);
    let push = |out: &mut Vec<Token>, tok: Tok, line: usize| out.push(Token { tok, line });
    while i < n {
        let c = cs[i];
        let next = cs.get(i + 1).copied();
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else if c == '/' && next == Some('/') {
            while i < n && cs[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0usize;
            while i < n {
                if cs[i] == '/' && cs.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if cs[i] == '*' && cs.get(i + 1) == Some(&'/') {
                    depth = depth.saturating_sub(1);
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    line += usize::from(cs[i] == '\n');
                    i += 1;
                }
            }
        } else if c == '"' {
            let (s, j, nl) = quoted(&cs, i + 1);
            push(&mut out, Tok::Str(s), line);
            line += nl;
            i = j;
        } else if c == '\'' {
            i = char_or_lifetime(&cs, i);
        } else if ident_start(c) {
            let start = i;
            while i < n && ident_char(cs[i]) {
                i += 1;
            }
            let word: String = cs[start..i].iter().collect();
            let after = cs.get(i).copied();
            if matches!(word.as_str(), "b" | "c") && after == Some('"') {
                let (s, j, nl) = quoted(&cs, i + 1);
                push(&mut out, Tok::Str(s), line);
                line += nl;
                i = j;
                continue;
            }
            if word == "b" && after == Some('\'') {
                i = char_or_lifetime(&cs, i);
                continue;
            }
            if matches!(word.as_str(), "r" | "br" | "cr") && matches!(after, Some('"' | '#')) {
                let mut j = i;
                while j < n && cs[j] == '#' {
                    j += 1;
                }
                let hashes = j - i;
                if cs.get(j) == Some(&'"') {
                    let (s, end, nl) = raw_quoted(&cs, j + 1, hashes);
                    push(&mut out, Tok::Str(s), line);
                    line += nl;
                    i = end;
                    continue;
                }
                if word == "r" && hashes == 1 && cs.get(j).is_some_and(|c| ident_start(*c)) {
                    let s = j;
                    while j < n && ident_char(cs[j]) {
                        j += 1;
                    }
                    push(&mut out, Tok::Ident(cs[s..j].iter().collect()), line);
                    i = j;
                    continue;
                }
            }
            push(&mut out, Tok::Ident(word), line);
        } else if c.is_ascii_digit() {
            while i < n
                && (ident_char(cs[i])
                    || (cs[i] == '.' && cs.get(i + 1).is_some_and(char::is_ascii_digit)))
            {
                i += 1;
            }
        } else if c == ':' && next == Some(':') {
            push(&mut out, Tok::Sep, line);
            i += 2;
        } else {
            push(&mut out, Tok::Punct(c), line);
            i += 1;
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------ items

/// One binding a `use` (or `extern crate`) introduces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Use {
    /// The path as written; a leading `::` is the segment "::".
    pub(crate) segs: Vec<String>,
    /// The name bound in the module; None for a glob.
    pub(crate) bind: Option<String>,
    pub(crate) renamed: bool,
    pub(crate) public: bool,
    pub(crate) glob: bool,
    pub(crate) line: usize,
}

/// A module's imports, child modules and qualified paths.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Module {
    /// Canonical path (`fforest-gym::env`, `fforest-gym::fforest-sealer::cli`).
    path: String,
    file: String,
    children: BTreeSet<String>,
    uses: Vec<Use>,
    paths: Vec<(Vec<String>, usize)>,
}

/// A `mod name;` declaration: (module path, inline module names between the file's module and it, `#[path]`).
struct Decl {
    module: String,
    inline: Vec<String>,
    path_attr: Option<String>,
}

pub(crate) fn tok(toks: &[Token], i: usize) -> Option<&Tok> {
    toks.get(i).map(|t| &t.tok)
}

pub(crate) fn is_ident(t: Option<&Tok>, s: &str) -> bool {
    matches!(t, Some(Tok::Ident(x)) if x == s)
}

/// Whether the `use` at `i` is `pub`, `pub(crate)`, `pub(super)` or `pub(in …)`.
pub(crate) fn is_public(toks: &[Token], i: usize) -> bool {
    let Some(prev) = i.checked_sub(1) else {
        return false;
    };
    match tok(toks, prev) {
        Some(Tok::Ident(p)) => p == "pub",
        Some(Tok::Punct(')')) => {
            let mut depth = 0i32;
            let mut k = prev;
            loop {
                match tok(toks, k) {
                    Some(Tok::Punct(')')) => depth += 1,
                    Some(Tok::Punct('(')) => depth -= 1,
                    _ => {}
                }
                if depth == 0 || k == 0 {
                    break;
                }
                k -= 1;
            }
            k > 0 && is_ident(tok(toks, k - 1), "pub")
        }
        _ => false,
    }
}

pub(crate) fn use_tree(
    toks: &[Token],
    i: &mut usize,
    prefix: &[String],
    public: bool,
    out: &mut Vec<Use>,
) {
    let mut segs = prefix.to_vec();
    let line = toks.get(*i).map_or(0, |t| t.line);
    if tok(toks, *i) == Some(&Tok::Sep) {
        if segs.is_empty() {
            segs.push("::".to_owned());
        }
        *i += 1;
    }
    let item = |mut segs: Vec<String>, bind: Option<String>, renamed: bool, glob: bool| {
        if !glob && segs.len() > 1 && segs.last().is_some_and(|s| s == "self") {
            segs.pop();
        }
        let bind = if glob {
            None
        } else {
            bind.or_else(|| segs.last().cloned())
        };
        Use {
            segs,
            bind,
            renamed,
            public,
            glob,
            line,
        }
    };
    while let Some(t) = tok(toks, *i) {
        match t {
            Tok::Ident(name) => {
                segs.push(name.clone());
                *i += 1;
                match tok(toks, *i) {
                    Some(Tok::Sep) => *i += 1,
                    Some(Tok::Ident(k)) if k == "as" => {
                        let bind = match tok(toks, *i + 1) {
                            Some(Tok::Ident(b)) => b.clone(),
                            _ => "_".to_owned(),
                        };
                        *i += 2;
                        out.push(item(segs, Some(bind), true, false));
                        return;
                    }
                    _ => {
                        out.push(item(segs, None, false, false));
                        return;
                    }
                }
            }
            Tok::Punct('*') => {
                *i += 1;
                out.push(item(segs, None, false, true));
                return;
            }
            Tok::Punct('{') => {
                *i += 1;
                while let Some(t) = tok(toks, *i) {
                    match t {
                        Tok::Punct('}') => {
                            *i += 1;
                            return;
                        }
                        Tok::Punct(',') => *i += 1,
                        _ => {
                            let before = *i;
                            use_tree(toks, i, &segs, public, out);
                            if *i == before {
                                *i += 1;
                            }
                        }
                    }
                }
                return;
            }
            _ => return,
        }
    }
}

/// A qualified path starting at `i` (a leading `::` included): (segments, index after it).
pub(crate) fn path_at(toks: &[Token], mut i: usize) -> (Vec<String>, usize) {
    let mut segs = Vec::new();
    if tok(toks, i) == Some(&Tok::Sep) {
        segs.push("::".to_owned());
        i += 1;
    }
    while let Some(Tok::Ident(s)) = tok(toks, i) {
        segs.push(s.clone());
        i += 1;
        if tok(toks, i) == Some(&Tok::Sep) && matches!(tok(toks, i + 1), Some(Tok::Ident(_))) {
            i += 1;
        } else {
            break;
        }
    }
    (segs, i)
}

/// Parse one source file of module `path`: its modules (inline ones included) and its `mod name;` declarations.
fn parse_file(file: &str, path: &str, src: &str) -> (Vec<Module>, Vec<Decl>) {
    let toks = lex(src);
    let mut mods = vec![Module {
        path: path.to_owned(),
        file: file.to_owned(),
        ..Module::default()
    }];
    // (module index, brace depth inside it, inline names from the file's module).
    let mut stack: Vec<(usize, usize, Vec<String>)> = vec![(0, 0, Vec::new())];
    let mut decls = Vec::new();
    let (mut depth, mut pending_path) = (0usize, None::<String>);
    let mut i = 0;
    while i < toks.len() {
        let (cur, _, inline) = stack.last().cloned().unwrap_or((0, 0, Vec::new()));
        match &toks[i].tok {
            Tok::Punct('#')
                if tok(&toks, i + 1) == Some(&Tok::Punct('['))
                    && is_ident(tok(&toks, i + 2), "path")
                    && tok(&toks, i + 3) == Some(&Tok::Punct('=')) =>
            {
                if let Some(Tok::Str(s)) = tok(&toks, i + 4) {
                    pending_path = Some(s.clone());
                }
                i += 4;
            }
            Tok::Ident(k) if k == "mod" => {
                let Some(Tok::Ident(name)) = tok(&toks, i + 1) else {
                    i += 1;
                    continue;
                };
                let child = format!("{}::{name}", mods[cur].path);
                mods[cur].children.insert(name.clone());
                match tok(&toks, i + 2) {
                    Some(Tok::Punct(';')) => {
                        decls.push(Decl {
                            module: child,
                            inline: inline.clone(),
                            path_attr: pending_path.take(),
                        });
                        i += 3;
                    }
                    Some(Tok::Punct('{')) => {
                        depth += 1;
                        let mut names = inline.clone();
                        names.push(name.clone());
                        mods.push(Module {
                            path: child,
                            file: file.to_owned(),
                            ..Module::default()
                        });
                        stack.push((mods.len() - 1, depth, names));
                        pending_path = None;
                        i += 3;
                    }
                    _ => i += 2,
                }
            }
            // `use<'a>` is a capture bound (`impl Trait + use<'a>`), not a use declaration.
            Tok::Ident(k) if k == "use" && tok(&toks, i + 1) != Some(&Tok::Punct('<')) => {
                let public = is_public(&toks, i);
                let mut j = i + 1;
                let mut items = Vec::new();
                use_tree(&toks, &mut j, &[], public, &mut items);
                mods[cur].uses.extend(items);
                while j < toks.len() && toks[j].tok != Tok::Punct(';') {
                    j += 1;
                }
                i = j + 1;
            }
            Tok::Ident(k) if k == "extern" && is_ident(tok(&toks, i + 1), "crate") => {
                if let Some(Tok::Ident(name)) = tok(&toks, i + 2) {
                    let (bind, renamed) = match (tok(&toks, i + 3), tok(&toks, i + 4)) {
                        (Some(Tok::Ident(a)), Some(Tok::Ident(b))) if a == "as" => {
                            (b.clone(), true)
                        }
                        _ => (name.clone(), false),
                    };
                    let public = is_public(&toks, i);
                    mods[cur].uses.push(Use {
                        segs: vec!["::".to_owned(), name.clone()],
                        bind: Some(bind),
                        renamed,
                        public,
                        glob: false,
                        line: toks[i].line,
                    });
                }
                i += 3;
            }
            Tok::Punct('{') => {
                depth += 1;
                i += 1;
            }
            Tok::Punct('}') => {
                if stack.len() > 1 && stack.last().is_some_and(|s| s.1 == depth) {
                    stack.pop();
                }
                depth = depth.saturating_sub(1);
                pending_path = None;
                i += 1;
            }
            Tok::Punct(';') => {
                pending_path = None;
                i += 1;
            }
            Tok::Ident(x) => {
                let prev = i.checked_sub(1).and_then(|p| tok(&toks, p));
                let starts = tok(&toks, i + 1) == Some(&Tok::Sep)
                    && matches!(tok(&toks, i + 2), Some(Tok::Ident(_)))
                    && x != "Self"
                    && prev != Some(&Tok::Sep)
                    && !is_ident(prev, "in")
                    && (prev != Some(&Tok::Punct('$')) || x == "crate");
                if starts {
                    let (segs, j) = path_at(&toks, i);
                    mods[cur].paths.push((segs, toks[i].line));
                    i = j;
                } else {
                    i += 1;
                }
            }
            Tok::Sep => {
                let prev = i.checked_sub(1).and_then(|p| tok(&toks, p));
                let leading = !matches!(prev, Some(Tok::Ident(_) | Tok::Punct('>' | ')' | ']')))
                    && matches!(tok(&toks, i + 1), Some(Tok::Ident(_)));
                if leading {
                    let (segs, j) = path_at(&toks, i);
                    mods[cur].paths.push((segs, toks[i].line));
                    i = j;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    (mods, decls)
}

pub(crate) fn dir_of(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(d, _)| d)
}

pub(crate) fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    }
}

/// `a/./b/../c` → `a/c`.
pub(crate) fn normalize(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            s => out.push(s),
        }
    }
    out.join("/")
}

/// The modules of one target, following `mod` declarations from its root file.
fn scan_target(base: &str, root_file: &str, read: &dyn Fn(&str) -> Option<String>) -> Vec<Module> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut queue = vec![(root_file.to_owned(), base.to_owned(), true)];
    while let Some((file, path, mod_root)) = queue.pop() {
        if !seen.insert(file.clone()) {
            continue;
        }
        let Some(src) = read(&file) else { continue };
        let (mods, decls) = parse_file(&file, &path, &src);
        out.extend(mods);
        let own_dir = if mod_root {
            dir_of(&file).to_owned()
        } else {
            join(
                dir_of(&file),
                file.rsplit('/')
                    .next()
                    .unwrap_or("")
                    .trim_end_matches(".rs"),
            )
        };
        for d in decls {
            let name = d.module.rsplit("::").next().unwrap_or("").to_owned();
            let candidates = match &d.path_attr {
                Some(p) => vec![normalize(&join(dir_of(&file), p))],
                None => {
                    let dir = d
                        .inline
                        .iter()
                        .fold(own_dir.clone(), |acc, s| join(&acc, s));
                    vec![
                        join(&dir, &format!("{name}.rs")),
                        join(&join(&dir, &name), "mod.rs"),
                    ]
                }
            };
            if let Some(f) = candidates.into_iter().find(|f| read(f).is_some()) {
                let root = f.ends_with("/mod.rs") || f == "mod.rs";
                queue.push((f, d.module, root));
            }
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------ graph

/// One FMT-LAYERGRAPH-1 edge.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct GraphEdge {
    pub from: String,
    pub layer_from: String,
    pub layer_to: String,
    pub to: String,
    /// `allowed` or `524`.
    pub verdict: String,
    /// `cargo`, `use`, `path`, `reexport` or `alias`.
    pub via: String,
}

/// One FMT-LAYERGRAPH-1 target entry.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct GraphTarget {
    pub krate: String,
    /// `default` or `all`.
    pub features: String,
    pub kind: String,
    pub target: String,
}

/// The resolved graph: edges sorted by (from, to, via), targets by (crate, features, kind, target).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LayerGraph {
    pub edges: Vec<GraphEdge>,
    pub targets: Vec<GraphTarget>,
}

pub const VIAS: [&str; 5] = ["cargo", "use", "path", "reexport", "alias"];

/// The graph as P-8 canonical JSON.
pub fn encode_graph(graph: &LayerGraph) -> Vec<u8> {
    let s = |x: &str| p8::Value::Str(x.to_owned());
    let obj = |pairs: Vec<(&str, p8::Value)>| {
        p8::Value::Object(pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
    };
    let edges = graph
        .edges
        .iter()
        .map(|e| {
            obj(vec![
                ("from", s(&e.from)),
                ("layer_from", s(&e.layer_from)),
                ("layer_to", s(&e.layer_to)),
                ("to", s(&e.to)),
                ("verdict", s(&e.verdict)),
                ("via", s(&e.via)),
            ])
        })
        .collect();
    let targets = graph
        .targets
        .iter()
        .map(|t| {
            obj(vec![
                ("crate", s(&t.krate)),
                ("features", s(&t.features)),
                ("kind", s(&t.kind)),
                ("target", s(&t.target)),
            ])
        })
        .collect();
    let doc = obj(vec![
        ("edges", p8::Value::Array(edges)),
        ("targets", p8::Value::Array(targets)),
    ]);
    // Strings, arrays and objects only: the P-8 encoder cannot refuse them.
    p8::encode(&doc).unwrap_or_default()
}

/// `derive_key("FMT-LAYERGRAPH-1")` over the graph's P-8 bytes.
pub fn graph_digest(bytes: &[u8]) -> ContentHash {
    blake3::hash_domain(GRAPH_DOMAIN, bytes)
}

/// Write the graph to `out` (never into the checked tree unless the caller names such a path) and return its digest.
pub fn write_graph(graph: &LayerGraph, out: &Path) -> Result<ContentHash, LayersError> {
    let bytes = encode_graph(graph);
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir).map_err(|e| io_error(format!("`{}`: {e}", dir.display())))?;
    }
    fs::write(out, &bytes).map_err(|e| io_error(format!("`{}`: {e}", out.display())))?;
    Ok(graph_digest(&bytes))
}

// ------------------------------------------------------------------------------------------------ evaluation

/// A judged edge: both layers (or `unknown`) and the refusal reason, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub layer_from: String,
    pub layer_to: String,
    pub refusal: Option<String>,
}

fn layer_str(l: Option<Layer>) -> String {
    l.map_or_else(|| "unknown".to_owned(), |l| l.name().to_owned())
}

/// The rule between two rows (or a row and the T override).
fn rule(
    reg: &Registry,
    from: &str,
    lf: Layer,
    lib_code: bool,
    to: &str,
    lt: Layer,
) -> Result<(), String> {
    if lf == lt {
        if reg.edge_allows(from, to) {
            return Ok(());
        }
        return Err(format!(
            "a same-layer ({lf}) import with no [[edge]] row in {LAYERS_TOML} stating the order (add the row in the \
             owning bead, or move the type down)"
        ));
    }
    if lf == Layer::T && lib_code && lt == Layer::S1 {
        return Err("T library code never depends on S1 (B3D-WP-08-94): take S0 types and P-8 bytes from the \
                    caller, or link S1 from a `crates/fforest-verify/tests/*.rs` integration target"
            .to_owned());
    }
    if lf.may_depend_on(lt) {
        return Ok(());
    }
    Err(format!(
        "{} (§31.5); move the type down, or invert through a trait",
        lf.allowed_sentence()
    ))
}

/// Judge one module import: `from` imports `to`; `t_layer` is the T classification of a `fforest-verify` test
/// target; `own` is a non-library target using its own package's library.
pub fn judge(
    reg: &Registry,
    from: &str,
    t_layer: bool,
    lib_code: bool,
    to: &str,
    own: bool,
) -> Judged {
    let fr = reg.row(from);
    let tr = reg.row(to);
    let lf = if t_layer {
        Some(Layer::T)
    } else {
        fr.map(|r| r.layer)
    };
    let lt = tr.map(|r| r.layer);
    let refusal = match (lf, lt) {
        (None, _) => Some(format!(
            "`{from}` has no [[module]] row in {LAYERS_TOML} (the longest module prefix applies)"
        )),
        (_, None) => Some(format!(
            "`{to}` has no [[module]] row in {LAYERS_TOML} (the longest module prefix applies)"
        )),
        (Some(lf), Some(lt)) => {
            let same_row = !t_layer && fr.zip(tr).is_some_and(|(a, b)| a.path == b.path);
            if own || same_row {
                None
            } else {
                rule(reg, from, lf, lib_code, to, lt).err()
            }
        }
    };
    Judged {
        layer_from: layer_str(lf),
        layer_to: layer_str(lt),
        refusal,
    }
}

/// Judge one Cargo edge `pkg → dep` of `kind`: allowed when some row of the package (the crate row alone for a
/// build dependency) may depend on some row of the dependency.
pub fn judge_cargo(reg: &Registry, pkg: &str, dep: &str, kind: DepKind) -> Judged {
    let lf = reg.row(pkg).map(|r| r.layer);
    let lt = reg.row(dep).map(|r| r.layer);
    let (Some(_), Some(_)) = (lf, lt) else {
        let missing = if lf.is_none() { pkg } else { dep };
        return Judged {
            layer_from: layer_str(lf),
            layer_to: layer_str(lt),
            refusal: Some(format!(
                "`{missing}` has no [[module]] row in {LAYERS_TOML}"
            )),
        };
    };
    let from_rows: Vec<&ModuleRow> = match kind {
        DepKind::Build => reg.row(pkg).into_iter().collect(),
        _ => reg.rows_under(pkg).collect(),
    };
    let lib_code = kind != DepKind::Dev;
    let to_rows: Vec<&ModuleRow> = reg.rows_under(dep).collect();
    let mut first_err = None;
    for f in &from_rows {
        for t in &to_rows {
            match rule(reg, &f.path, f.layer, lib_code, &t.path, t.layer) {
                Ok(()) => {
                    return Judged {
                        layer_from: layer_str(lf),
                        layer_to: layer_str(lt),
                        refusal: None,
                    };
                }
                Err(e) => {
                    first_err.get_or_insert(e);
                }
            }
        }
    }
    let spans: BTreeSet<&str> = from_rows.iter().map(|r| r.layer.name()).collect();
    let targets: BTreeSet<&str> = to_rows.iter().map(|r| r.layer.name()).collect();
    Judged {
        layer_from: layer_str(lf),
        layer_to: layer_str(lt),
        refusal: Some(format!(
            "no layer of `{pkg}` ({}) may depend on a layer of `{dep}` ({}): {}",
            spans.into_iter().collect::<Vec<_>>().join(", "),
            targets.into_iter().collect::<Vec<_>>().join(", "),
            first_err.unwrap_or_default()
        )),
    }
}

/// The result of a check.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub packages: usize,
    pub cargo_edges: usize,
    pub module_edges: usize,
    pub graph: LayerGraph,
    pub refusals: Vec<LayersError>,
}

struct Scope<'a> {
    base: String,
    /// Extern name → package; a name that is not the package's library name is a Cargo rename (an alias).
    externs: &'a BTreeMap<String, (String, bool)>,
}

fn join_path(base: &str, rest: &[String]) -> String {
    let mut s = base.to_owned();
    for r in rest {
        s.push_str("::");
        s.push_str(r);
    }
    s
}

/// Resolve `segs` in module `m` to a canonical path; the flag says an `as` alias was crossed.
fn resolve(
    scope: &Scope<'_>,
    m: &Module,
    segs: &[String],
    depth: u8,
    skip: Option<&str>,
) -> Option<(String, bool)> {
    if depth > MAX_HOPS {
        return None;
    }
    let (head, rest) = segs.split_first()?;
    match head.as_str() {
        "::" => {
            let (name, rest) = rest.split_first()?;
            scope
                .externs
                .get(name)
                .map(|(p, renamed)| (join_path(p, rest), *renamed))
        }
        "crate" => Some((join_path(&scope.base, rest), false)),
        "self" => Some((join_path(&m.path, rest), false)),
        "super" => {
            let mut path = m.path.clone();
            let mut rest = segs;
            while rest.first().is_some_and(|s| s == "super") {
                if path == scope.base {
                    return None;
                }
                path = path.rsplit_once("::")?.0.to_owned();
                rest = &rest[1..];
            }
            Some((join_path(&path, rest), false))
        }
        name => {
            if skip != Some(name)
                && let Some(u) = m
                    .uses
                    .iter()
                    .find(|u| !u.glob && u.bind.as_deref() == Some(name))
            {
                let (p, alias) = resolve(scope, m, &u.segs, depth + 1, Some(name))?;
                return Some((join_path(&p, rest), alias || u.renamed));
            }
            if m.children.contains(name) {
                return Some((join_path(&format!("{}::{name}", m.path), rest), false));
            }
            scope
                .externs
                .get(name)
                .map(|(p, renamed)| (join_path(p, rest), *renamed))
        }
    }
}

/// Follow named re-exports: the longest alias prefix is replaced by its target, up to [`MAX_HOPS`] times.
fn rewrite(reexports: &BTreeMap<String, String>, path: &str) -> (String, bool) {
    let mut p = path.to_owned();
    let mut changed = false;
    for _ in 0..MAX_HOPS {
        let Some((k, v)) = longest_within(reexports, &p) else {
            break;
        };
        let next = format!("{v}{}", &p[k.len()..]);
        if next == p {
            break;
        }
        p = next;
        changed = true;
    }
    (p, changed)
}

fn pkg_of(path: &str) -> &str {
    path.split("::").next().unwrap_or(path)
}

/// One scanned target.
struct Scanned<'a> {
    pkg: &'a Package,
    target: &'a Target,
    base: String,
    modules: Vec<Module>,
}

/// The rules over decoded inputs; `read` returns a repository-relative file's text.
pub fn evaluate(
    reg: &Registry,
    packages: &[Package],
    read: &dyn Fn(&str) -> Option<String>,
) -> Outcome {
    let mut layered: BTreeSet<String> = packages.iter().map(|p| p.name.clone()).collect();
    layered.extend(
        packages
            .iter()
            .flat_map(|p| p.deps.iter())
            .filter(|d| d.package.starts_with("fforest-") || d.package == "xtask")
            .map(|d| d.package.clone()),
    );
    let lib_names: BTreeMap<&str, String> = packages
        .iter()
        .filter_map(|p| p.lib().map(|l| (p.name.as_str(), l.name.clone())))
        .collect();
    let mut refusals: BTreeMap<String, ()> = BTreeMap::new();
    let mut edges: BTreeMap<(String, String, String), GraphEdge> = BTreeMap::new();
    let record =
        |edges: &mut BTreeMap<_, GraphEdge>, from: &str, to: &str, via: &str, j: &Judged| {
            let e = edges
                .entry((from.to_owned(), to.to_owned(), via.to_owned()))
                .or_insert_with(|| GraphEdge {
                    from: from.to_owned(),
                    layer_from: j.layer_from.clone(),
                    layer_to: j.layer_to.clone(),
                    to: to.to_owned(),
                    verdict: "allowed".to_owned(),
                    via: via.to_owned(),
                });
            if j.refusal.is_some() {
                e.verdict = REFUSAL_CODE.to_string();
            }
        };

    // Packages with no row refuse once; their edges are not judged further.
    let mut unrowed = BTreeSet::new();
    for p in packages {
        if reg.row(&p.name).is_none() {
            refusals.insert(
                format!(
                    "{}: package `{}` has no [[module]] row in {LAYERS_TOML}",
                    p.manifest, p.name
                ),
                (),
            );
            unrowed.insert(p.name.as_str());
        }
    }

    // Cargo edges.
    let mut cargo_edges = 0;
    for p in packages
        .iter()
        .filter(|p| !unrowed.contains(p.name.as_str()))
    {
        for d in p.deps.iter().filter(|d| layered.contains(&d.package)) {
            let j = judge_cargo(reg, &p.name, &d.package, d.kind);
            if let Some(why) = &j.refusal {
                refusals.insert(
                    format!(
                        "{}: {} dependency `{}` ({}) → `{}` ({}): {why}",
                        p.manifest,
                        d.kind.name(),
                        p.name,
                        j.layer_from,
                        d.package,
                        j.layer_to
                    ),
                    (),
                );
            }
            record(&mut edges, &p.name, &d.package, "cargo", &j);
            cargo_edges += 1;
        }
    }

    // Scan every target, then collect the named re-exports of every library.
    let mut scanned = Vec::new();
    for p in packages
        .iter()
        .filter(|p| !unrowed.contains(p.name.as_str()))
    {
        for t in &p.targets {
            let base = if t.kind == TargetKind::Lib {
                p.name.clone()
            } else {
                format!("{}::{}", p.name, t.name)
            };
            let modules = scan_target(&base, &t.src, read);
            scanned.push(Scanned {
                pkg: p,
                target: t,
                base,
                modules,
            });
        }
    }
    let externs_of = |s: &Scanned<'_>| -> BTreeMap<String, (String, bool)> {
        let mut m = BTreeMap::new();
        for d in &s.pkg.deps {
            let default = d.package.replace('-', "_");
            let (name, renamed) = match lib_names.get(d.package.as_str()) {
                Some(lib) if d.extern_name == default => (lib.clone(), false),
                _ => (d.extern_name.clone(), d.extern_name != default),
            };
            m.insert(name, (d.package.clone(), renamed));
        }
        if s.target.kind != TargetKind::Lib
            && let Some(lib) = s.pkg.lib()
        {
            m.insert(lib.name.clone(), (s.pkg.name.clone(), false));
        }
        m
    };
    let mut reexports = BTreeMap::new();
    for s in scanned.iter().filter(|s| s.target.kind == TargetKind::Lib) {
        let externs = externs_of(s);
        let scope = Scope {
            base: s.base.clone(),
            externs: &externs,
        };
        for m in &s.modules {
            for u in m.uses.iter().filter(|u| u.public && !u.glob) {
                let Some(bind) = u.bind.as_deref().filter(|b| *b != "_") else {
                    continue;
                };
                if let Some((target, _)) = resolve(&scope, m, &u.segs, 0, Some(bind)) {
                    reexports.insert(format!("{}::{bind}", m.path), target);
                }
            }
        }
    }

    // Module edges.
    let mut module_edges = 0;
    for s in &scanned {
        let externs = externs_of(s);
        let scope = Scope {
            base: s.base.clone(),
            externs: &externs,
        };
        let t_layer = s.pkg.name == VERIFY && s.target.kind == TargetKind::Test;
        let lib_code = s.target.kind.is_lib_code();
        for m in &s.modules {
            let mut imports: Vec<(String, String, &'static str, usize)> = Vec::new();
            for u in &m.uses {
                let skip = u.bind.as_deref();
                let Some((target, alias)) = resolve(&scope, m, &u.segs, 0, skip) else {
                    continue;
                };
                let (target, via_reexport) = rewrite(&reexports, &target);
                let via = if via_reexport || u.public {
                    "reexport"
                } else if alias || u.renamed {
                    "alias"
                } else {
                    "use"
                };
                let from = match (&u.bind, u.public) {
                    (Some(b), true) if b != "_" => format!("{}::{b}", m.path),
                    _ => m.path.clone(),
                };
                imports.push((from, target, via, u.line));
            }
            for (segs, line) in &m.paths {
                // A path through a plainly imported name repeats that `use` edge.
                if let Some(u) = m
                    .uses
                    .iter()
                    .find(|u| !u.glob && u.bind.as_deref() == Some(segs[0].as_str()))
                    && !u.renamed
                {
                    continue;
                }
                let Some((target, alias)) = resolve(&scope, m, segs, 0, None) else {
                    continue;
                };
                let (target, via_reexport) = rewrite(&reexports, &target);
                let via = if via_reexport {
                    "reexport"
                } else if alias {
                    "alias"
                } else {
                    "path"
                };
                imports.push((m.path.clone(), target, via, *line));
            }
            for (from, to, via, line) in imports {
                let to_pkg = pkg_of(&to);
                if !layered.contains(to_pkg) {
                    continue; // external: outside the layer table
                }
                if unrowed.contains(to_pkg) {
                    refusals.insert(
                        format!("{}:{line}: `{from}` imports `{to}`, whose package has no [[module]] row", m.file),
                        (),
                    );
                    continue;
                }
                // Two paths under one row are a module and its own submodules: not an edge between rows.
                let same_row = !t_layer
                    && reg
                        .row(&from)
                        .zip(reg.row(&to))
                        .is_some_and(|(a, b)| a.path == b.path);
                if same_row {
                    continue;
                }
                let own = s.target.kind != TargetKind::Lib
                    && to_pkg == s.pkg.name
                    && !within(&to, &s.base);
                let j = judge(reg, &from, t_layer, lib_code, &to, own);
                if let Some(why) = &j.refusal {
                    refusals.insert(
                        format!(
                            "{}:{line}: `{from}` ({}) imports `{to}` ({}) via {via}: {why}",
                            m.file, j.layer_from, j.layer_to
                        ),
                        (),
                    );
                }
                record(&mut edges, &from, &to, via, &j);
                module_edges += 1;
            }
        }
    }

    let mut targets: Vec<GraphTarget> = packages
        .iter()
        .flat_map(|p| {
            p.targets.iter().flat_map(move |t| {
                ["all", "default"].map(|f| GraphTarget {
                    krate: p.name.clone(),
                    features: f.to_owned(),
                    kind: t.kind.name().to_owned(),
                    target: t.name.clone(),
                })
            })
        })
        .collect();
    targets.sort();
    targets.dedup();
    Outcome {
        packages: packages.len(),
        cargo_edges,
        module_edges,
        graph: LayerGraph {
            edges: edges.into_values().collect(),
            targets,
        },
        refusals: refusals.into_keys().map(back_edge).collect(),
    }
}

// ------------------------------------------------------------------------------------------------ loading

/// Read FMT-LAYER-1 at `root`.
pub fn load_registry(root: &Path) -> Result<Registry, LayersError> {
    let bytes =
        fs::read(root.join(LAYERS_TOML)).map_err(|e| io_error(format!("`{LAYERS_TOML}`: {e}")))?;
    parse_registry(LAYERS_TOML, &bytes)
}

/// `cargo metadata` of every configured workspace present under `root` (main and ingest at M0).
pub fn packages(root: &Path) -> Result<Vec<Package>, LayersError> {
    let mut out = Vec::new();
    for closure in ClosureId::ALL {
        let Some(rel) = closure.root() else { continue };
        if root.join(rel).join("Cargo.toml").is_file() {
            out.extend(metadata(root, rel)?);
        }
    }
    out.sort_by(|a, b| a.manifest.cmp(&b.manifest));
    Ok(out)
}

/// Run the check over the tree at `root`.
pub fn check(root: &Path) -> Result<Outcome, LayersError> {
    let reg = load_registry(root)?;
    let pkgs = packages(root)?;
    let read = |rel: &str| fs::read_to_string(root.join(rel)).ok();
    Ok(evaluate(&reg, &pkgs, &read))
}

// ------------------------------------------------------------------------------------------------ full graph

/// The complete §31.5 M0–M4 graph fixture (BD-024): one stub crate per package row, its boundary modules as modules,
/// and every import the table allows under one acyclic crate order. Its manifests are stored as `Cargo.toml.fixture`,
/// so no stub is a crate directory of the checked tree (INV-SCOPE-1); [`check_full_graph`] materializes it.
pub const FULL_GRAPH: &str = "crates/xtask/tests/fixtures/layers/full_graph";
/// Where [`check_full_graph`] materializes the fixture, under the checked root (ignored build output, left in place).
pub const FULL_GRAPH_SCRATCH: &str = "target/layers-full-graph";
/// Where GATE-LAYER-01's measurement mode writes the tree's FMT-LAYERGRAPH-1 graph (B3D-WP-00F-6).
pub const GATE_GRAPH: &str = "target/gate/GATE-LAYER-01/layergraph.json";
/// GATE-LAYER-01's planted controls (BD-024), in record order; each refuses FFOREST-REF-524 with exit 8. The three
/// `layer-reverse-*` fixtures edit the full-graph fixture and check it with `--full-graph`; the others edit the tree.
pub const GATE_CONTROLS: [&str; 7] = [
    "layer-qualified-back-edge",
    "layer-alias-reexport",
    "layer-cargo-cycle",
    "layer-reverse-regime-schedule",
    "layer-reverse-schedule-value",
    "layer-reverse-woodflow-capital",
    "runtime-import-in-growth",
];

/// Copy the fixture at `fixture` to a fresh directory under `<root>/target/layers-full-graph/`, each `*.fixture` file
/// under its name without the suffix; returns the directory.
pub fn materialize(root: &Path, fixture: &Path) -> Result<PathBuf, LayersError> {
    let base = root.join(FULL_GRAPH_SCRATCH);
    fs::create_dir_all(&base).map_err(|e| io_error(format!("`{}`: {e}", base.display())))?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut dir = None;
    for n in 0..1000u32 {
        let d = base.join(format!("{}-{nanos}-{n}", std::process::id()));
        match fs::create_dir(&d) {
            Ok(()) => {
                dir = Some(d);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(io_error(format!("`{}`: {e}", d.display()))),
        }
    }
    let dir = dir.ok_or_else(|| io_error(format!("`{FULL_GRAPH_SCRATCH}`: no free directory")))?;
    let files = crate::planted::files_under(fixture);
    if files.is_empty() {
        return Err(io_error(format!(
            "full-graph fixture `{}` holds no files",
            fixture.display()
        )));
    }
    for rel in files {
        let to = dir.join(rel.strip_suffix(".fixture").unwrap_or(&rel));
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| io_error(format!("`{}`: {e}", parent.display())))?;
        }
        fs::copy(fixture.join(&rel), &to).map_err(|e| io_error(format!("`{rel}`: {e}")))?;
    }
    Ok(dir)
}

/// Check the full-graph fixture at `fixture` against `<root>/registries/layers.toml`. Refusals name the fixture's own
/// relative paths.
pub fn check_full_graph(root: &Path, fixture: &Path) -> Result<Outcome, LayersError> {
    let reg = load_registry(root)?;
    let dir = materialize(root, fixture)?;
    let pkgs = packages(&dir)?;
    let read = |rel: &str| fs::read_to_string(dir.join(rel)).ok();
    Ok(evaluate(&reg, &pkgs, &read))
}

// ------------------------------------------------------------------------------------------------ GATE-LAYER-01

/// The repository files GATE-LAYER-01 reads: the registry, each present closure's workspace manifest, the full-graph
/// fixture's workspace manifest and the written graph (sorted; the recorder hashes and stores each, which is how the
/// graph becomes a GATE-LAYER-01 evidence blob).
pub fn measure_inputs(root: &Path, full_graph: &Path, graph_out: &Path) -> Vec<String> {
    let slash = |p: &Path| p.to_string_lossy().replace('\\', "/");
    let mut inputs = vec![
        LAYERS_TOML.to_owned(),
        format!("{}/Cargo.toml.fixture", slash(full_graph)),
        slash(graph_out),
    ];
    for closure in ClosureId::ALL {
        if let Some(rel) = closure.root() {
            let manifest = if rel.is_empty() {
                "Cargo.toml".to_owned()
            } else {
                format!("{rel}/Cargo.toml")
            };
            if root.join(&manifest).is_file() {
                inputs.push(manifest);
            }
        }
    }
    inputs.sort();
    inputs.dedup();
    inputs
}

/// GATE-LAYER-01's measurement document (BD-024; B3D-WP-00-12 (2), B3D-WP-00F-6). The tree at `root` is checked and its
/// resolved graph written to `graph_out` (relative to `root`); the full-graph fixture at `full_graph` (relative to
/// `root`) is checked against the same registry; each of `fixtures` is a control run through `invoke`, expecting 524.
/// `results` are `findings` and `full_graph_findings` (met at 0) and `layer_graph`, the graph's
/// derive_key("FMT-LAYERGRAPH-1") digest; `thresholds` `back_edges` 0; `n` 1, `n_eff` null, `synthetic` false.
pub fn gate_measure(
    root: &Path,
    full_graph: &Path,
    fixtures: &[&str],
    graph_out: &Path,
    invoke: &controls::Invoke<'_>,
) -> Result<MeasureDoc, LayersError> {
    let tree = check(root)?;
    let digest = write_graph(&tree.graph, &root.join(graph_out))?;
    let full = check_full_graph(root, &root.join(full_graph))?;
    let specs: Vec<(&str, u16)> = fixtures.iter().map(|f| (*f, REFUSAL_CODE)).collect();
    let controls = controls::run(root, "check-layers", &specs, invoke).map_err(io_error)?;
    let count = |name: &str, n: usize| (name.to_owned(), n.to_string(), n == 0);
    Ok(MeasureDoc {
        inputs: measure_inputs(root, full_graph, graph_out),
        thresholds: vec![("back_edges".to_owned(), "0".to_owned())],
        results: vec![
            count("findings", tree.refusals.len()),
            count("full_graph_findings", full.refusals.len()),
            ("layer_graph".to_owned(), digest.to_hex(), true),
        ],
        controls,
        n: 1,
        n_eff: None,
        synthetic: false,
        ..MeasureDoc::default()
    })
}

// ------------------------------------------------------------------------------------------------ CLI

/// What `check-layers <args>` prints, with relative paths taken from `base`: (exit, stdout, stderr). The binary prints
/// it unchanged; unit tests run controls in-process through it.
pub fn run(args: &[String], base: &Path) -> (u8, String, String) {
    let (mut root, mut graph, mut full) = (base.to_path_buf(), None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (a.as_str(), it.next()) {
            ("--root", Some(v)) => root = base.join(v),
            ("--graph", Some(v)) => graph = Some((v.clone(), base.join(v))),
            ("--full-graph", Some(v)) => full = Some((v.clone(), base.join(v))),
            _ => {
                return (
                    2,
                    String::new(),
                    "usage: xtask check-layers [--root DIR] [--graph PATH] [--full-graph DIR]\n"
                        .to_owned(),
                );
            }
        }
    }
    let (mut out, mut err) = (String::new(), String::new());
    let o = match &full {
        None => check(&root),
        Some((_, dir)) => check_full_graph(&root, dir),
    };
    let o = match o {
        Ok(o) => o,
        Err(e) => return (e.exit(), out, format!("{e}\n")),
    };
    if let Some((shown, path)) = &graph {
        match write_graph(&o.graph, path) {
            Ok(d) => {
                let _ = writeln!(
                    out,
                    "check-layers: graph {shown} ({} edges, {} targets) derive_key({GRAPH_DOMAIN}) {}",
                    o.graph.edges.len(),
                    o.graph.targets.len(),
                    d.to_hex()
                );
            }
            Err(e) => return (e.exit(), out, format!("{e}\n")),
        }
    }
    let what = full
        .as_ref()
        .map_or_else(String::new, |(shown, _)| format!(" (full graph {shown})"));
    if o.refusals.is_empty() {
        let _ = writeln!(
            out,
            "check-layers: ok{what}: {} packages, {} targets, {} cargo edges, {} module edges, 0 violations",
            o.packages,
            o.graph.targets.len() / 2,
            o.cargo_edges,
            o.module_edges
        );
        (0, out, err)
    } else {
        for r in &o.refusals {
            let _ = writeln!(err, "{r}");
        }
        (EXIT_CODE, out, err)
    }
}

/// Under `xtask gate record`: measure the tree (controls run as child processes of this executable) and write the
/// document to `path`; returns the summary line.
fn measure_command(root: &Path, path: &Path) -> Result<String, LayersError> {
    let exe = std::env::current_exe()
        .map_err(|e| io_error(format!("gate measure: the running xtask: {e}")))?;
    let invoke = controls::spawn(&exe, "check-layers");
    let doc = gate_measure(
        root,
        Path::new(FULL_GRAPH),
        &GATE_CONTROLS,
        Path::new(GATE_GRAPH),
        &invoke,
    )?;
    controls::write(path, &doc).map_err(io_error)?;
    Ok(controls::summary("check-layers", &doc))
}

/// `xtask check-layers [--root DIR] [--graph PATH] [--full-graph DIR]`: 0 clean, 8 on any 524 (the graph is still
/// written), 5 on an unreadable input, 2 usage. `--full-graph DIR` checks the full-graph fixture at DIR (materialized
/// under `<root>/target/`) against `<root>/registries/layers.toml` instead of the tree. With `FFOREST_GATE_MEASURE` set
/// (under `xtask gate record`, BD-024) a tree check also writes GATE-LAYER-01's measurement document, adding one
/// summary line to stderr; an input it cannot read leaves no document (the recorder then refuses 240).
pub fn check_command(args: &[String]) -> u8 {
    let (code, out, err) = run(args, Path::new("."));
    print!("{out}");
    eprint!("{err}");
    let root = args
        .iter()
        .position(|a| a == "--root")
        .and_then(|i| args.get(i + 1))
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    let measured = code != 2 && code != 5 && !args.iter().any(|a| a == "--full-graph");
    match std::env::var_os(gates::MEASURE_ENV).filter(|_| measured) {
        Some(path) => match measure_command(&root, Path::new(&path)) {
            Ok(line) => {
                eprintln!("{line}");
                code
            }
            Err(e) => {
                eprintln!("{e}");
                if code == 0 { e.exit() } else { code }
            }
        },
        None => code,
    }
}

#[cfg(test)]
mod tests;
