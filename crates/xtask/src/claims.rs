//! `xtask check-claims` (§8.6 INV-UNIT-1, BD-032; LEAD DECISION B3D-WP-01a-20, B3D-LEAD-01):
//! static check enforcing that no public S0 or K0–K4 function or method takes a bare `f64` or `f32`
//! parameter (directly or inside a reference, slice, array, tuple, `Option`, or `Vec`) without a
//! reviewed `[[param]]` exemption row in `registries/dimensionless_params.toml`.
//!
//! Scope: every library target of every crate/module that `registries/layers.toml` assigns to S0 or
//! K0–K4 via `check-layers`' longest-prefix rule (`Registry::row`). Return types and `#[cfg(test)]`
//! items are not scanned. Every `[[param]]` row must match at least one scanned bare-float parameter
//! (stale rows fail with exit 8 so the allowlist cannot rot). Findings exit 8 naming crate, path,
//! function, and parameter with no refusal code (B3D-WP-01a-20); unreadable inputs exit 5; bad usage
//! exits 2.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::layers::{self, Layer, Package, Registry, Tok, Token};
use crate::toml;

pub const REGISTRY: &str = "registries/dimensionless_params.toml";
pub const EXIT_CODE: u8 = 8;
pub const IO_EXIT: u8 = 5;
pub const USAGE: &str = "usage: xtask check-claims [--root DIR]";

/// One reviewed INV-UNIT-1 exemption row in `registries/dimensionless_params.toml` (§7.4, B3D-LEAD-01).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DimensionlessParamRow {
    pub path: String,
    pub fn_name: String,
    pub param: String,
    pub reason: String,
}

impl DimensionlessParamRow {
    fn key(&self) -> (String, String, String) {
        (self.path.clone(), self.fn_name.clone(), self.param.clone())
    }
}

/// One unexempted bare `f64`/`f32` parameter finding in an S0 or K0–K4 public function/method.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub crate_name: String,
    pub path: String,
    pub file: String,
    pub line: usize,
    pub fn_name: String,
    pub param: String,
    pub ty: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "check-claims: crate `{}` path `{}` fn `{}` param `{}` ({}:{}): bare float parameter `{}` without a typed quantity or registries/dimensionless_params.toml row",
            self.crate_name, self.path, self.fn_name, self.param, self.file, self.line, self.ty
        )
    }
}

/// An allowlist row that matched no scanned bare-float parameter (stale exemption).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StaleRow {
    pub row: DimensionlessParamRow,
}

impl fmt::Display for StaleRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "check-claims: stale allowlist row path `{}` fn `{}` param `{}` in {REGISTRY} matches no scanned S0/K bare-float parameter",
            self.row.path, self.row.fn_name, self.row.param
        )
    }
}

/// An input or parse error before evaluation can complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub exit: u8,
    pub message: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// Full outcome of running `check-claims` over a repository tree.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub scanned_fns: usize,
    pub allowlisted: usize,
    pub findings: Vec<Finding>,
    pub stale: Vec<StaleRow>,
    pub duplicates: Vec<DimensionlessParamRow>,
}

impl Outcome {
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty() && self.stale.is_empty() && self.duplicates.is_empty()
    }
}

fn is_s0_or_k(layer: Layer) -> bool {
    matches!(
        layer,
        Layer::S0 | Layer::K0 | Layer::K1 | Layer::K2 | Layer::K3 | Layer::K4
    )
}

fn in_scope(reg: &Registry, module_path: &str) -> bool {
    reg.row(module_path).is_some_and(|r| is_s0_or_k(r.layer))
}

// ------------------------------------------------------------------------------------------------ allowlist TOML

/// Parse `registries/dimensionless_params.toml` under the §30.6 TOML subset.
pub fn parse_allowlist(file: &str, bytes: &[u8]) -> Result<Vec<DimensionlessParamRow>, LoadError> {
    let doc = toml::parse(file, bytes).map_err(|v| LoadError {
        exit: EXIT_CODE,
        message: v.to_string(),
    })?;
    let bad = |m: String| LoadError {
        exit: EXIT_CODE,
        message: format!("check-claims: {file}: {m}"),
    };
    let mut rows = Vec::new();
    for (key, value) in &doc.root.entries {
        if key != "param" {
            return Err(bad(format!(
                "unknown top-level key `{key}`; only [[param]] rows are allowed"
            )));
        }
        let toml::Value::Array(items) = value else {
            return Err(bad("`param` must be an array of [[param]] tables".to_owned()));
        };
        for (idx, item) in items.iter().enumerate() {
            let toml::Value::Table(t) = item else {
                return Err(bad(format!("param[{idx}] is not a table")));
            };
            if let Some((k, _)) = t
                .entries
                .iter()
                .find(|(k, _)| !matches!(k.as_str(), "path" | "fn_name" | "param" | "reason"))
            {
                return Err(bad(format!("param[{idx}] has unknown key `{k}`")));
            }
            let req = |k: &str| -> Result<String, LoadError> {
                match t.get(k) {
                    Some(toml::Value::Str(s)) if !s.trim().is_empty() => Ok(s.clone()),
                    Some(toml::Value::Str(_)) => {
                        Err(bad(format!("param[{idx}].{k} must not be empty")))
                    }
                    _ => Err(bad(format!("param[{idx}] has no string `{k}`"))),
                }
            };
            rows.push(DimensionlessParamRow {
                path: req("path")?,
                fn_name: req("fn_name")?,
                param: req("param")?,
                reason: req("reason")?,
            });
        }
    }
    Ok(rows)
}

/// Load `registries/dimensionless_params.toml` from `root`.
pub fn load_allowlist(root: &Path) -> Result<Vec<DimensionlessParamRow>, LoadError> {
    let bytes = fs::read(root.join(REGISTRY)).map_err(|e| LoadError {
        exit: IO_EXIT,
        message: format!("check-claims: `{REGISTRY}`: {e}"),
    })?;
    parse_allowlist(REGISTRY, &bytes)
}

// ------------------------------------------------------------------------------------------------ Rust scanner

fn tk(toks: &[Token], i: usize) -> Option<&Tok> {
    layers::tok(toks, i)
}

fn is_ident(tok: Option<&Tok>, name: &str) -> bool {
    layers::is_ident(tok, name)
}

fn closing(toks: &[Token], i: usize, open: char, close: char) -> usize {
    let mut depth = 0usize;
    let mut j = i;
    while j < toks.len() {
        match &toks[j].tok {
            Tok::Punct(c) if *c == open => depth += 1,
            Tok::Punct(c) if *c == close => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return j;
                }
            }
            _ => {}
        }
        j += 1;
    }
    toks.len().saturating_sub(1)
}

fn is_cfg_test(inner: &[Token]) -> bool {
    is_ident(tk(inner, 0), "cfg")
        && inner.iter().any(|t| t.tok == Tok::Ident("test".into()))
        && !inner.iter().any(|t| t.tok == Tok::Ident("not".into()))
}

#[derive(Debug, Clone)]
enum ScopeKind {
    Mod { path: String, inline: Vec<String> },
    InherentImpl { type_name: String },
    PubTrait { trait_name: String },
    Other,
}

#[derive(Debug, Clone)]
struct Frame {
    kind: ScopeKind,
    is_test: bool,
}

#[derive(Debug, Clone)]
struct ModDecl {
    module: String,
    inline: Vec<String>,
    path_attr: Option<String>,
    is_test: bool,
}

#[derive(Debug, Clone)]
struct ScannedFn {
    module_path: String,
    file: String,
    line: usize,
    fn_name: String,
    flagged_params: Vec<(String, String)>,
}

fn cur_mod_path(frames: &[Frame]) -> &str {
    for f in frames.iter().rev() {
        if let ScopeKind::Mod { path, .. } = &f.kind {
            return path.as_str();
        }
    }
    ""
}

fn cur_inline(frames: &[Frame]) -> Vec<String> {
    for f in frames.iter().rev() {
        if let ScopeKind::Mod { inline, .. } = &f.kind {
            return inline.clone();
        }
    }
    Vec::new()
}

fn in_test_scope(frames: &[Frame]) -> bool {
    frames.iter().any(|f| f.is_test)
}

/// Skip balanced `<...>` starting at `i` if `toks[i]` is `<`; returns index after `>`.
fn skip_angles(toks: &[Token], i: usize) -> usize {
    if tk(toks, i) != Some(&Tok::Punct('<')) {
        return i;
    }
    let mut depth = 0usize;
    let mut j = i;
    while j < toks.len() {
        match &toks[j].tok {
            Tok::Punct('<') => depth += 1,
            Tok::Punct('>') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return j + 1;
                }
            }
            Tok::Punct('(') => j = closing(toks, j, '(', ')'),
            Tok::Punct('[') => j = closing(toks, j, '[', ']'),
            Tok::Punct('{') => j = closing(toks, j, '{', '}'),
            _ => {}
        }
        j += 1;
    }
    toks.len()
}

/// Split `slice` on top-level `delim` punctuation (outside `()`, `[]`, `{}`, `<>`).
fn split_top_level(slice: &[Token], delim: char) -> Vec<&[Token]> {
    let mut out = Vec::new();
    let (mut paren, mut bracket, mut brace, mut angle) = (0usize, 0usize, 0usize, 0usize);
    let mut start = 0usize;
    for (idx, t) in slice.iter().enumerate() {
        match &t.tok {
            Tok::Punct('(') => paren += 1,
            Tok::Punct(')') => paren = paren.saturating_sub(1),
            Tok::Punct('[') => bracket += 1,
            Tok::Punct(']') => bracket = bracket.saturating_sub(1),
            Tok::Punct('{') => brace += 1,
            Tok::Punct('}') => brace = brace.saturating_sub(1),
            Tok::Punct('<') => angle += 1,
            Tok::Punct('>') => angle = angle.saturating_sub(1),
            Tok::Punct(c)
                if *c == delim && paren == 0 && bracket == 0 && brace == 0 && angle == 0 =>
            {
                out.push(&slice[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    if start <= slice.len() {
        out.push(&slice[start..]);
    }
    out
}

/// Render a token slice into a compact human-readable type/pattern string.
fn render_tokens(slice: &[Token]) -> String {
    let mut out = String::new();
    for (idx, t) in slice.iter().enumerate() {
        if idx > 0 {
            let prev = &slice[idx - 1].tok;
            let need_space = matches!(
                (prev, &t.tok),
                (Tok::Ident(_), Tok::Ident(_))
                    | (Tok::Punct(',' | ':' | ';'), _)
                    | (Tok::Punct('&'), Tok::Ident(_))
            ) && !matches!(
                (prev, &t.tok),
                (Tok::Punct('&'), Tok::Ident(s)) if s != "mut"
            );
            if need_space {
                out.push(' ');
            }
        }
        match &t.tok {
            Tok::Ident(s) => out.push_str(s),
            Tok::Str(s) => {
                out.push('"');
                out.push_str(s);
                out.push('"');
            }
            Tok::Sep => out.push_str("::"),
            Tok::Punct(c) => out.push(*c),
        }
    }
    out
}

/// Strip leading parameter attributes `#[...]`.
fn strip_leading_attrs(mut slice: &[Token]) -> &[Token] {
    while matches!(tk(slice, 0), Some(Tok::Punct('#')))
        && matches!(tk(slice, 1), Some(Tok::Punct('[')))
    {
        let end = closing(slice, 1, '[', ']');
        slice = &slice[(end + 1).min(slice.len())..];
    }
    slice
}

/// Whether `ty` is `f64` or `f32`, alone or nested inside references, slices, arrays, tuples,
/// `Option<...>`, or `Vec<...>` (B3D-WP-01a-20). Named domain types (`Qty<..., f64>`,
/// `Interval<f64>`, `ExactQty`, `Money`, `Ratio`, `QtyValue`, etc.) return `false`.
pub(crate) fn type_contains_bare_float(mut ty: &[Token]) -> bool {
    // Strip leading `&` and `mut` (lifetimes are already dropped by `layers::lex`).
    loop {
        match tk(ty, 0) {
            Some(Tok::Punct('&')) => ty = &ty[1..],
            Some(Tok::Ident(s)) if s == "mut" => ty = &ty[1..],
            _ => break,
        }
    }
    if ty.is_empty() {
        return false;
    }

    // Tuple or parenthesized type: `(T1, T2, ...)` or `(T)`.
    if tk(ty, 0) == Some(&Tok::Punct('(')) && closing(ty, 0, '(', ')') == ty.len() - 1 {
        let inner = &ty[1..ty.len() - 1];
        return split_top_level(inner, ',')
            .into_iter()
            .filter(|part| !part.is_empty())
            .any(type_contains_bare_float);
    }

    // Slice `[T]` or array `[T; N]`.
    if tk(ty, 0) == Some(&Tok::Punct('[')) && closing(ty, 0, '[', ']') == ty.len() - 1 {
        let inner = &ty[1..ty.len() - 1];
        let elem = split_top_level(inner, ';').into_iter().next().unwrap_or(&[]);
        return type_contains_bare_float(elem);
    }

    // Parse leading path segments: `[::] seg (:: seg)*`.
    let mut i = if tk(ty, 0) == Some(&Tok::Sep) { 1 } else { 0 };
    let mut segs: Vec<&str> = Vec::new();
    while let Some(Tok::Ident(seg)) = tk(ty, i) {
        segs.push(seg.as_str());
        i += 1;
        if tk(ty, i) == Some(&Tok::Sep) {
            i += 1;
        } else {
            break;
        }
    }
    if segs.is_empty() {
        return false;
    }

    // Direct primitive: `f64`, `f32`, `core::primitive::f64`, `std::primitive::f32`, etc.
    if i == ty.len() {
        let is_float = matches!(segs.last().copied(), Some("f64" | "f32"));
        let path_ok = segs.len() == 1
            || (segs.len() == 3
                && matches!(segs[0], "core" | "std")
                && segs[1] == "primitive");
        return is_float && path_ok;
    }

    // Generic container: `Option<T>` or `Vec<T>` (including std/core/alloc paths).
    let is_option = segs == ["Option"]
        || segs == ["core", "option", "Option"]
        || segs == ["std", "option", "Option"];
    let is_vec = segs == ["Vec"]
        || segs == ["alloc", "vec", "Vec"]
        || segs == ["std", "vec", "Vec"];
    if (is_option || is_vec) && tk(ty, i) == Some(&Tok::Punct('<')) {
        let end = skip_angles(ty, i);
        if end == ty.len() && end >= i + 2 {
            let inner = &ty[i + 1..end - 1];
            // First type argument (for Vec<T, A> check T; for Option<T> check T).
            if let Some(first) = split_top_level(inner, ',').into_iter().next() {
                return type_contains_bare_float(first);
            }
        }
    }

    false
}

/// Extract parameter name from the pattern slice before `:`.
fn extract_param_name(mut pat: &[Token]) -> String {
    loop {
        match tk(pat, 0) {
            Some(Tok::Ident(s)) if s == "mut" || s == "ref" => pat = &pat[1..],
            Some(Tok::Punct('&')) => pat = &pat[1..],
            _ => break,
        }
    }
    if pat.len() == 1
        && let Some(Tok::Ident(name)) = tk(pat, 0)
    {
        return name.clone();
    }
    render_tokens(pat)
}

/// Scan a function's parameter list tokens `(...)` and return every `(param_name, rendered_type)`
/// flagged as a bare float.
fn scan_params(params_toks: &[Token]) -> Vec<(String, String)> {
    let mut flagged = Vec::new();
    for raw in split_top_level(params_toks, ',') {
        let param = strip_leading_attrs(raw);
        if param.is_empty() {
            continue;
        }
        // Receiver (`self`, `&self`, `&mut self`, `mut self`, `self: ...`).
        if param.iter().all(|t| {
            matches!(
                &t.tok,
                Tok::Punct('&') | Tok::Ident(s) if s == "mut" || s == "self"
            )
        }) {
            continue;
        }
        // Split at top-level `:`.
        let parts = split_top_level(param, ':');
        if parts.len() < 2 {
            continue;
        }
        let pat = parts[0];
        let name = extract_param_name(pat);
        if name == "self" {
            continue;
        }
        // Type tokens start right after the first top-level `:`.
        let colon_pos = pat.len();
        let ty = &param[(colon_pos + 1).min(param.len())..];
        if type_contains_bare_float(ty) {
            flagged.push((name, render_tokens(ty)));
        }
    }
    flagged
}

/// Parse an `impl` header starting just after `impl` up to `{`.
/// Returns `(scope_kind, index_of_open_brace)`.
fn parse_impl_header(toks: &[Token], mut i: usize) -> (ScopeKind, usize) {
    // Optional `impl<...>`
    i = skip_angles(toks, i);
    let header_start = i;
    let mut depth_paren = 0usize;
    let mut depth_bracket = 0usize;
    let mut depth_angle = 0usize;
    let mut is_trait_impl = false;
    let mut end_of_type = None;
    let mut brace = toks.len();
    while i < toks.len() {
        match &toks[i].tok {
            Tok::Punct('(') => depth_paren += 1,
            Tok::Punct(')') => depth_paren = depth_paren.saturating_sub(1),
            Tok::Punct('[') => depth_bracket += 1,
            Tok::Punct(']') => depth_bracket = depth_bracket.saturating_sub(1),
            Tok::Punct('<') => depth_angle += 1,
            Tok::Punct('>') => depth_angle = depth_angle.saturating_sub(1),
            Tok::Ident(s)
                if s == "for" && depth_paren == 0 && depth_bracket == 0 && depth_angle == 0 =>
            {
                is_trait_impl = true;
            }
            Tok::Ident(s)
                if s == "where" && depth_paren == 0 && depth_bracket == 0 && depth_angle == 0 =>
            {
                if end_of_type.is_none() {
                    end_of_type = Some(i);
                }
            }
            Tok::Punct('{') if depth_paren == 0 && depth_bracket == 0 && depth_angle == 0 => {
                if end_of_type.is_none() {
                    end_of_type = Some(i);
                }
                brace = i;
                break;
            }
            _ => {}
        }
        i += 1;
    }
    if is_trait_impl {
        return (ScopeKind::Other, brace);
    }
    let ty_slice = &toks[header_start..end_of_type.unwrap_or(brace)];
    // Extract the outermost type name (last top-level identifier before any `<...>`).
    let mut type_name = String::new();
    let mut k = 0;
    while k < ty_slice.len() {
        match &ty_slice[k].tok {
            Tok::Ident(s) => {
                type_name = s.clone();
                k += 1;
            }
            Tok::Sep => k += 1,
            Tok::Punct('<') => k = skip_angles(ty_slice, k),
            _ => k += 1,
        }
    }
    if type_name.is_empty() {
        (ScopeKind::Other, brace)
    } else {
        (ScopeKind::InherentImpl { type_name }, brace)
    }
}

/// Parse one Rust source file belonging to `module_path`.
fn parse_file(
    file: &str,
    module_path: &str,
    src: &str,
    root_test: bool,
) -> (Vec<ScannedFn>, Vec<ModDecl>) {
    let toks = layers::lex(src);
    let mut frames = vec![Frame {
        kind: ScopeKind::Mod {
            path: module_path.to_owned(),
            inline: Vec::new(),
        },
        is_test: root_test,
    }];
    let mut fns = Vec::new();
    let mut decls = Vec::new();

    let mut pending_test = false;
    let mut pending_path: Option<String> = None;
    let mut pending_pub = false;
    let mut i = 0usize;

    while i < toks.len() {
        let cur_kind = frames
            .last()
            .map(|f| f.kind.clone())
            .unwrap_or(ScopeKind::Other);
        let in_body = matches!(cur_kind, ScopeKind::Other);

        match &toks[i].tok {
            // Attributes `#[...]` / `#![...]`.
            Tok::Punct('#') => {
                let inner_attr = tk(&toks, i + 1) == Some(&Tok::Punct('!'));
                let open = if inner_attr { i + 2 } else { i + 1 };
                if tk(&toks, open) != Some(&Tok::Punct('[')) {
                    i += 1;
                    continue;
                }
                let end = closing(&toks, open, '[', ']');
                let inner = &toks[open + 1..end];
                let test = is_cfg_test(inner)
                    || (inner.len() == 1 && is_ident(tk(inner, 0), "test"));
                if inner_attr {
                    if test && let Some(f) = frames.last_mut() {
                        f.is_test = true;
                    }
                } else if test {
                    pending_test = true;
                }
                if is_ident(tk(inner, 0), "path")
                    && tk(inner, 1) == Some(&Tok::Punct('='))
                    && let Some(Tok::Str(s)) = tk(inner, 2)
                {
                    pending_path = Some(s.clone());
                }
                i = end + 1;
            }

            // Skip `macro_rules! name { ... }` / `(...);` / `[...];` cleanly.
            Tok::Ident(k) if k == "macro_rules" && tk(&toks, i + 1) == Some(&Tok::Punct('!')) => {
                pending_pub = false;
                pending_test = false;
                pending_path = None;
                let mut j = i + 2;
                if matches!(tk(&toks, j), Some(Tok::Ident(_))) {
                    j += 1;
                }
                i = match tk(&toks, j) {
                    Some(Tok::Punct('{')) => closing(&toks, j, '{', '}') + 1,
                    Some(Tok::Punct('(')) => closing(&toks, j, '(', ')') + 1,
                    Some(Tok::Punct('[')) => closing(&toks, j, '[', ']') + 1,
                    _ => j,
                };
            }

            // Visibility: bare `pub` vs restricted `pub(crate)` / `pub(super)` / `pub(in ...)`.
            Tok::Ident(k) if k == "pub" && !in_body => {
                if tk(&toks, i + 1) == Some(&Tok::Punct('(')) {
                    let end = closing(&toks, i + 1, '(', ')');
                    pending_pub = false;
                    i = end + 1;
                } else {
                    pending_pub = true;
                    i += 1;
                }
            }

            // `mod name;` or `mod name { ... }` (only outside fn/other bodies).
            Tok::Ident(k) if k == "mod" && matches!(cur_kind, ScopeKind::Mod { .. }) => {
                let item_test = in_test_scope(&frames) || pending_test;
                let path_attr = pending_path.take();
                pending_test = false;
                pending_pub = false;
                if let Some(Tok::Ident(name)) = tk(&toks, i + 1) {
                    let child_path = format!("{}::{name}", cur_mod_path(&frames));
                    match tk(&toks, i + 2) {
                        Some(Tok::Punct(';')) => {
                            decls.push(ModDecl {
                                module: child_path,
                                inline: cur_inline(&frames),
                                path_attr,
                                is_test: item_test,
                            });
                            i += 3;
                        }
                        Some(Tok::Punct('{')) => {
                            let mut inline = cur_inline(&frames);
                            inline.push(name.clone());
                            frames.push(Frame {
                                kind: ScopeKind::Mod {
                                    path: child_path,
                                    inline,
                                },
                                is_test: item_test,
                            });
                            i += 3;
                        }
                        _ => i += 1,
                    }
                } else {
                    i += 1;
                }
            }

            // `pub [unsafe] trait Name ... { ... }`
            Tok::Ident(k) if k == "trait" && matches!(cur_kind, ScopeKind::Mod { .. }) => {
                let is_pub = pending_pub;
                let item_test = in_test_scope(&frames) || pending_test;
                pending_pub = false;
                pending_test = false;
                pending_path = None;
                let trait_name = match tk(&toks, i + 1) {
                    Some(Tok::Ident(n)) => n.clone(),
                    _ => String::new(),
                };
                // Advance to opening `{` or `;` (for trait aliases).
                let mut j = i + 1;
                while j < toks.len()
                    && tk(&toks, j) != Some(&Tok::Punct('{'))
                    && tk(&toks, j) != Some(&Tok::Punct(';'))
                {
                    match tk(&toks, j) {
                        Some(Tok::Punct('(')) => j = closing(&toks, j, '(', ')') + 1,
                        Some(Tok::Punct('[')) => j = closing(&toks, j, '[', ']') + 1,
                        _ => j += 1,
                    }
                }
                if tk(&toks, j) == Some(&Tok::Punct('{')) {
                    let kind = if is_pub && !trait_name.is_empty() {
                        ScopeKind::PubTrait { trait_name }
                    } else {
                        ScopeKind::Other
                    };
                    frames.push(Frame {
                        kind,
                        is_test: item_test,
                    });
                    i = j + 1;
                } else {
                    i = (j + 1).min(toks.len());
                }
            }

            // `[unsafe] impl [<...>] ... { ... }` at module level.
            Tok::Ident(k) if k == "impl" && matches!(cur_kind, ScopeKind::Mod { .. }) => {
                let item_test = in_test_scope(&frames) || pending_test;
                pending_pub = false;
                pending_test = false;
                pending_path = None;
                let (kind, brace) = parse_impl_header(&toks, i + 1);
                if brace < toks.len() {
                    frames.push(Frame {
                        kind,
                        is_test: item_test,
                    });
                    i = brace + 1;
                } else {
                    i += 1;
                }
            }

            // Qualifiers that may appear between `pub` and `fn`/`trait`/`impl`.
            Tok::Ident(k)
                if !in_body && matches!(k.as_str(), "const" | "async" | "unsafe" | "default") =>
            {
                i += 1;
            }
            Tok::Ident(k) if !in_body && k == "extern" => {
                // `extern "C" fn ...` or `extern crate ...`
                if matches!(tk(&toks, i + 1), Some(Tok::Str(_))) {
                    i += 2;
                } else {
                    pending_pub = false;
                    i += 1;
                }
            }

            // `fn <name> [<generics>] ( <params> ) ...`
            Tok::Ident(k) if k == "fn" && !in_body => {
                let item_test = in_test_scope(&frames) || pending_test;
                let is_pub_trait_method = matches!(cur_kind, ScopeKind::PubTrait { .. });
                let is_public_fn = pending_pub || is_pub_trait_method;
                pending_pub = false;
                pending_test = false;
                pending_path = None;

                let fn_line = toks[i].line;
                if let Some(Tok::Ident(name)) = tk(&toks, i + 1) {
                    let after_gen = skip_angles(&toks, i + 2);
                    if tk(&toks, after_gen) == Some(&Tok::Punct('(')) {
                        let rparen = closing(&toks, after_gen, '(', ')');
                        if is_public_fn && !item_test {
                            let qualified_name = match &cur_kind {
                                ScopeKind::InherentImpl { type_name } => {
                                    format!("{type_name}::{name}")
                                }
                                ScopeKind::PubTrait { trait_name } => {
                                    format!("{trait_name}::{name}")
                                }
                                _ => name.clone(),
                            };
                            let flagged = scan_params(&toks[after_gen + 1..rparen]);
                            fns.push(ScannedFn {
                                module_path: cur_mod_path(&frames).to_owned(),
                                file: file.to_owned(),
                                line: fn_line,
                                fn_name: qualified_name,
                                flagged_params: flagged,
                            });
                        }
                        // Advance past return type / where clause to `{` or `;`.
                        let mut j = rparen + 1;
                        while j < toks.len()
                            && tk(&toks, j) != Some(&Tok::Punct('{'))
                            && tk(&toks, j) != Some(&Tok::Punct(';'))
                        {
                            match tk(&toks, j) {
                                Some(Tok::Punct('(')) => j = closing(&toks, j, '(', ')') + 1,
                                Some(Tok::Punct('[')) => j = closing(&toks, j, '[', ']') + 1,
                                _ => j += 1,
                            }
                        }
                        if tk(&toks, j) == Some(&Tok::Punct('{')) {
                            frames.push(Frame {
                                kind: ScopeKind::Other,
                                is_test: item_test,
                            });
                            i = j + 1;
                        } else {
                            i = (j + 1).min(toks.len());
                        }
                        continue;
                    }
                }
                i += 1;
            }

            // Other items (`struct`, `enum`, `union`, `type`, `static`, `use`) clear pending `pub`.
            Tok::Ident(k)
                if !in_body
                    && matches!(
                        k.as_str(),
                        "struct" | "enum" | "union" | "type" | "static" | "use"
                    ) =>
            {
                pending_pub = false;
                pending_test = false;
                pending_path = None;
                i += 1;
            }

            Tok::Punct('{') => {
                let item_test = in_test_scope(&frames) || pending_test;
                pending_pub = false;
                pending_test = false;
                pending_path = None;
                frames.push(Frame {
                    kind: ScopeKind::Other,
                    is_test: item_test,
                });
                i += 1;
            }

            Tok::Punct('}') => {
                pending_pub = false;
                pending_test = false;
                pending_path = None;
                if frames.len() > 1 {
                    frames.pop();
                }
                i += 1;
            }

            Tok::Punct(';') => {
                pending_pub = false;
                pending_test = false;
                pending_path = None;
                i += 1;
            }

            _ => {
                i += 1;
            }
        }
    }

    (fns, decls)
}

/// Walk a crate's library target from `root_file` following `mod` declarations.
fn scan_lib_target(
    crate_path: &str,
    root_file: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<ScannedFn> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut queue = vec![(root_file.to_owned(), crate_path.to_owned(), true, false)];
    while let Some((file, path, mod_root, is_test)) = queue.pop() {
        if !seen.insert(file.clone()) {
            continue;
        }
        let Some(src) = read(&file) else { continue };
        let (fns, decls) = parse_file(&file, &path, &src, is_test);
        out.extend(fns);
        let own_dir = if mod_root {
            layers::dir_of(&file).to_owned()
        } else {
            layers::join(
                layers::dir_of(&file),
                file.rsplit('/')
                    .next()
                    .unwrap_or("")
                    .trim_end_matches(".rs"),
            )
        };
        for d in decls {
            if d.is_test {
                continue;
            }
            let name = d.module.rsplit("::").next().unwrap_or("").to_owned();
            let candidates = match &d.path_attr {
                Some(p) => vec![layers::normalize(&layers::join(layers::dir_of(&file), p))],
                None => {
                    let dir = d
                        .inline
                        .iter()
                        .fold(own_dir.clone(), |acc, s| layers::join(&acc, s));
                    vec![
                        layers::join(&dir, &format!("{name}.rs")),
                        layers::join(&layers::join(&dir, &name), "mod.rs"),
                    ]
                }
            };
            if let Some(f) = candidates.into_iter().find(|f| read(f).is_some()) {
                let root = f.ends_with("/mod.rs") || f == "mod.rs";
                queue.push((f, d.module, root, d.is_test));
            }
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------ evaluation

/// Evaluate INV-UNIT-1 over decoded layers, packages, source reader, and allowlist rows.
pub fn evaluate(
    reg: &Registry,
    pkgs: &[Package],
    allowlist: &[DimensionlessParamRow],
    read: &dyn Fn(&str) -> Option<String>,
) -> Outcome {
    let mut out = Outcome::default();
    let mut allow_map: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    let mut matched = vec![false; allowlist.len()];
    for (idx, row) in allowlist.iter().enumerate() {
        if allow_map.insert(row.key(), idx).is_some() {
            out.duplicates.push(row.clone());
        }
    }

    for pkg in pkgs {
        for target in &pkg.targets {
            if !target.kind.is_lib_code() {
                continue;
            }
            let scanned = scan_lib_target(&pkg.name, &target.src, read);
            for func in scanned {
                if !in_scope(reg, &func.module_path) {
                    continue;
                }
                out.scanned_fns += 1;
                for (param, ty) in func.flagged_params {
                    let key = (func.module_path.clone(), func.fn_name.clone(), param.clone());
                    if let Some(&idx) = allow_map.get(&key) {
                        matched[idx] = true;
                        out.allowlisted += 1;
                    } else {
                        out.findings.push(Finding {
                            crate_name: pkg.name.clone(),
                            path: func.module_path.clone(),
                            file: func.file.clone(),
                            line: func.line,
                            fn_name: func.fn_name.clone(),
                            param,
                            ty,
                        });
                    }
                }
            }
        }
    }

    for (idx, row) in allowlist.iter().enumerate() {
        if !matched[idx] {
            out.stale.push(StaleRow { row: row.clone() });
        }
    }
    out.findings.sort();
    out.stale.sort();
    out.duplicates.sort();
    out
}

/// Discover workspace packages under `root`: uses `layers::packages` (`cargo metadata`) whenever a
/// Cargo workspace manifest exists, and falls back to scanning `crates/<name>/src/lib.rs` for
/// committed fixture trees (which omit `Cargo.toml` so `check-allowlist` stays clean).
fn discover_packages(root: &Path) -> Result<Vec<Package>, LoadError> {
    if root.join("Cargo.toml").is_file() || root.join("ingest/Cargo.toml").is_file() {
        return layers::packages(root).map_err(|e| LoadError {
            exit: e.exit(),
            message: format!("check-claims: {e}"),
        });
    }
    let crates_dir = root.join("crates");
    let entries = fs::read_dir(&crates_dir).map_err(|e| LoadError {
        exit: IO_EXIT,
        message: format!("check-claims: `{}`: {e}", crates_dir.display()),
    })?;
    let mut pkgs = Vec::new();
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let lib_rel = format!("crates/{name}/src/lib.rs");
        if root.join(&lib_rel).is_file() {
            pkgs.push(Package {
                name: name.clone(),
                manifest: format!("crates/{name}/Cargo.toml.fixture"),
                deps: Vec::new(),
                targets: vec![layers::Target {
                    name: name.replace('-', "_"),
                    kind: layers::TargetKind::Lib,
                    src: lib_rel,
                }],
            });
        }
    }
    pkgs.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(pkgs)
}

/// Run `check-claims` over the repository tree at `root`.
pub fn check(root: &Path) -> Result<Outcome, LoadError> {
    let reg = layers::load_registry(root).map_err(|e| LoadError {
        exit: e.exit(),
        message: format!("check-claims: {e}"),
    })?;
    let pkgs = discover_packages(root)?;
    let allowlist = load_allowlist(root)?;
    let read = |rel: &str| fs::read_to_string(root.join(rel)).ok();
    Ok(evaluate(&reg, &pkgs, &allowlist, &read))
}

/// CLI entrypoint helper returning `(exit_code, stdout, stderr)`.
pub fn run(args: &[String], base: &Path) -> (u8, String, String) {
    let mut root = base.to_path_buf();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                let Some(val) = args.get(i + 1) else {
                    return (2, String::new(), format!("{USAGE}\n"));
                };
                root = PathBuf::from(val);
                i += 2;
            }
            _ => return (2, String::new(), format!("{USAGE}\n")),
        }
    }
    match check(&root) {
        Err(e) => (e.exit, String::new(), format!("{e}\n")),
        Ok(outcome) => {
            if outcome.is_clean() {
                (
                    0,
                    format!(
                        "check-claims: ok ({} public S0/K functions scanned, {} allowlisted dimensionless params)\n",
                        outcome.scanned_fns, outcome.allowlisted
                    ),
                    String::new(),
                )
            } else {
                let mut err = String::new();
                for dup in &outcome.duplicates {
                    err.push_str(&format!(
                        "check-claims: duplicate allowlist row path `{}` fn `{}` param `{}` in {REGISTRY}\n",
                        dup.path, dup.fn_name, dup.param
                    ));
                }
                for f in &outcome.findings {
                    err.push_str(&format!("{f}\n"));
                }
                for s in &outcome.stale {
                    err.push_str(&format!("{s}\n"));
                }
                (EXIT_CODE, String::new(), err)
            }
        }
    }
}

/// `xtask check-claims [--root DIR]`.
pub fn check_command(args: &[String]) -> u8 {
    let (code, out, err) = run(args, Path::new("."));
    print!("{out}");
    eprint!("{err}");
    code
}

#[cfg(test)]
mod tests;
