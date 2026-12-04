//! `xtask check-det` (BD-066, B3D-WP-07a-75, B3D-WP-02b-13): static determinism scan over
//! code reachable from `BitwisePortable` rows of `registries/kernels.toml`.
//!
//! Refuses **FFOREST-REF-246 DeterminismScanViolation** (exit 8), naming file, line and kernel,
//! for:
//! - any of the 27 banned std `f32`/`f64` trigonometric, hyperbolic, exponential, logarithmic,
//!   power, or FMA methods (`sin`, `cos`, `tan`, `sin_cos`, `asin`, `acos`, `atan`, `atan2`,
//!   `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `exp`, `exp2`, `exp_m1`, `ln`, `log`,
//!   `log2`, `log10`, `ln_1p`, `powf`, `powi`, `cbrt`, `hypot`, `mul_add`), including calls
//!   through `use` aliases and `pub use` re-exports, anywhere outside `lift::det`;
//! - an undeclared kernel call (a `KernelId::new("…")`, `KernelRef::new("…")`, or
//!   `// kernel: <slug>` with no `[[kernel]]` row in `registries/kernels.toml`);
//! - an undeclared crate edge reachable from a `BitwisePortable` kernel.
//!
//! Layer T, std-only (`crate::toml` reader; zero forestry crate imports).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::toml::{self, Value as TomlValue};

pub const KERNELS_TOML: &str = "registries/kernels.toml";
pub const REFUSAL: &str = "FFOREST-REF-246 DeterminismScanViolation";
pub const REFUSAL_CODE: u16 = 246;
pub const EXIT_CODE: u8 = 8;
pub const IO_EXIT: u8 = 5;
pub const USAGE: &str = "usage: xtask check-det [--root DIR]";

/// Exact 27 banned std f32/f64 transcendental/hyperbolic/exp/log/pow/FMA methods (B3D-WP-02b-13).
pub const BANNED_METHODS: [&str; 27] = [
    "sin", "cos", "tan", "sin_cos", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh",
    "asinh", "acosh", "atanh", "exp", "exp2", "exp_m1", "ln", "log", "log2", "log10", "ln_1p",
    "powf", "powi", "cbrt", "hypot", "mul_add",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DetClass {
    Exact,
    BitwisePortable,
    DeterministicPerIsa,
    ThreadVariant,
}

impl DetClass {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "Exact" => Some(Self::Exact),
            "BitwisePortable" => Some(Self::BitwisePortable),
            "DeterministicPerIsa" => Some(Self::DeterministicPerIsa),
            "ThreadVariant" => Some(Self::ThreadVariant),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelRow {
    pub id: String,
    pub philox: u32,
    pub class: DetClass,
    pub isa_math: bool,
    pub simd: bool,
    pub parallel_reduction: bool,
    pub cost_ns_per_unit: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub kernel: String,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{REFUSAL}: {}:{}: kernel `{}`: {}",
            self.file, self.line, self.kernel, self.message
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadError {
    pub code: Option<u16>,
    pub exit: u8,
    pub message: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Outcome {
    pub rows: usize,
    pub scanned_files: usize,
    pub findings: Vec<Finding>,
}

fn valid_slug(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

const KERNEL_KEYS: [&str; 7] = [
    "id",
    "philox",
    "class",
    "isa_math",
    "simd",
    "parallel_reduction",
    "cost_ns_per_unit",
];

/// Parse and validate `registries/kernels.toml` using xtask's §30.6 TOML subset reader.
pub fn parse_kernels(file: &str, bytes: &[u8]) -> Result<BTreeMap<String, KernelRow>, LoadError> {
    let doc = toml::parse(file, bytes).map_err(|v| LoadError {
        code: Some(toml::REFUSAL_CODE),
        exit: EXIT_CODE,
        message: v.to_string(),
    })?;
    for (k, _) in &doc.root.entries {
        if k != "kernel" {
            return Err(LoadError {
                code: Some(218),
                exit: EXIT_CODE,
                message: format!("FFOREST-REF-218 DigestMismatch: {file}: unexpected key `{k}`"),
            });
        }
    }
    let Some(val) = doc.root.get("kernel") else {
        return Ok(BTreeMap::new());
    };
    let TomlValue::Array(items) = val else {
        return Err(LoadError {
            code: Some(218),
            exit: EXIT_CODE,
            message: format!("FFOREST-REF-218 DigestMismatch: {file}: `kernel` must be [[kernel]]"),
        });
    };

    let mut out = BTreeMap::new();
    let mut philox_seen = BTreeSet::new();
    let mut prev_id: Option<String> = None;
    let bad = |m: String| LoadError {
        code: Some(218),
        exit: EXIT_CODE,
        message: format!("FFOREST-REF-218 DigestMismatch: {file}: {m}"),
    };

    for (i, item) in items.iter().enumerate() {
        let TomlValue::Table(tbl) = item else {
            return Err(bad(format!("kernel[{i}] is not a table")));
        };
        for (k, _) in &tbl.entries {
            if !KERNEL_KEYS.contains(&k.as_str()) {
                return Err(bad(format!("kernel[{i}] unknown key `{k}`")));
            }
        }
        for req in KERNEL_KEYS {
            if tbl.get(req).is_none() {
                return Err(bad(format!("kernel[{i}] missing `{req}`")));
            }
        }
        let id = match tbl.get("id") {
            Some(TomlValue::Str(s)) if valid_slug(s) => s.clone(),
            _ => return Err(bad(format!("kernel[{i}].id must be a valid Slug"))),
        };
        if let Some(prev) = &prev_id {
            if id == *prev {
                return Err(bad(format!("duplicate kernel id `{id}`")));
            }
            if id < *prev {
                return Err(bad(format!("unsorted kernel rows (`{id}` after `{prev}`)")));
            }
        }
        let philox = match tbl.get("philox") {
            Some(TomlValue::Int(n)) if (0..=i64::from(u32::MAX)).contains(n) => *n as u32,
            _ => return Err(bad(format!("kernel `{id}` philox must be u32"))),
        };
        if !philox_seen.insert(philox) {
            return Err(bad(format!("duplicate philox word {philox} on `{id}`")));
        }
        let class = match tbl.get("class") {
            Some(TomlValue::Str(s)) => DetClass::parse(s)
                .ok_or_else(|| bad(format!("kernel `{id}` invalid class `{s}`")))?,
            _ => return Err(bad(format!("kernel `{id}` class must be string"))),
        };
        let get_bool = |k: &str| match tbl.get(k) {
            Some(TomlValue::Bool(b)) => Ok(*b),
            _ => Err(bad(format!("kernel `{id}`.{k} must be bool"))),
        };
        let isa_math = get_bool("isa_math")?;
        let simd = get_bool("simd")?;
        let parallel_reduction = get_bool("parallel_reduction")?;
        let cost_ns_per_unit = match tbl.get("cost_ns_per_unit") {
            Some(TomlValue::Int(n)) if *n >= 1 => *n as u64,
            _ => return Err(bad(format!("kernel `{id}` cost_ns_per_unit must be >= 1"))),
        };
        prev_id = Some(id.clone());
        out.insert(
            id.clone(),
            KernelRow {
                id,
                philox,
                class,
                isa_math,
                simd,
                parallel_reduction,
                cost_ns_per_unit,
            },
        );
    }
    Ok(out)
}

/// True when `rel_path` lives inside the lifted deterministic math module `lift::det`
/// (L-02: `det.rs`, `det/extended.rs`, `eft.rs`, `dd.rs`, `payne.rs`).
pub fn is_lift_det_path(rel_path: &str) -> bool {
    let norm = rel_path.replace('\\', "/");
    norm.ends_with("/lift/det.rs")
        || norm.contains("/lift/det/")
        || norm.ends_with("/lift/eft.rs")
        || norm.ends_with("/lift/dd.rs")
        || norm.ends_with("/lift/payne.rs")
}

/// Remove `#[cfg(test)]` items (modules/functions/impls) while preserving 1-based line numbers
/// by replacing masked lines with blank lines.
fn mask_cfg_test(src: &str) -> String {
    let lines: Vec<&str> = src.lines().collect();
    let mut masked = vec![false; lines.len()];
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed == "#[cfg(test)]" || trimmed.starts_with("#[cfg(test)] ") {
            masked[i] = true;
            let mut j = i + 1;
            // Skip sibling attributes (`#[path = ...]`, `#[allow(...)]`, doc comments).
            while j < lines.len() {
                let t = lines[j].trim();
                if t.is_empty() || t.starts_with("#[") || t.starts_with("//") {
                    masked[j] = true;
                    j += 1;
                } else {
                    break;
                }
            }
            if j < lines.len() {
                let first = lines[j];
                masked[j] = true;
                if first.trim_end().ends_with(';') && !first.contains('{') {
                    i = j + 1;
                    continue;
                }
                let mut depth = brace_delta(first);
                j += 1;
                while j < lines.len() && depth > 0 {
                    masked[j] = true;
                    depth += brace_delta(lines[j]);
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        i += 1;
    }

    let mut out = String::with_capacity(src.len());
    for (idx, line) in lines.iter().enumerate() {
        if !masked[idx] {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

fn brace_delta(line: &str) -> isize {
    let stripped = strip_comments_and_strings_line(line);
    let mut d = 0isize;
    for b in stripped.bytes() {
        if b == b'{' {
            d += 1;
        } else if b == b'}' {
            d -= 1;
        }
    }
    d
}

/// Strip line/block comments and string/char literals from `src`, preserving newlines and exact
/// 1-based line numbers.
fn strip_comments_and_strings(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    let mut block_depth = 0usize;
    while i < bytes.len() {
        if block_depth > 0 {
            if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
                block_depth += 1;
                out.extend_from_slice(b"  ");
                i += 2;
            } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
                block_depth -= 1;
                out.extend_from_slice(b"  ");
                i += 2;
            } else if bytes[i] == b'\n' {
                out.push(b'\n');
                i += 1;
            } else {
                out.push(b' ');
                i += 1;
            }
            continue;
        }
        // Line comment
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' {
                out.push(b' ');
                i += 1;
            }
            continue;
        }
        // Block comment
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            block_depth = 1;
            out.extend_from_slice(b"  ");
            i += 2;
            continue;
        }
        // Raw string r#"..."#
        if bytes[i] == b'r'
            && (i == 0 || !is_ident_char(bytes[i - 1]))
            && let Some((hashes, quote_pos)) = raw_string_start(bytes, i)
        {
            while i <= quote_pos {
                out.push(b' ');
                i += 1;
            }
            while i < bytes.len() {
                if bytes[i] == b'"' && raw_string_end(bytes, i, hashes) {
                    for _ in 0..=hashes {
                        out.push(b' ');
                        i += 1;
                    }
                    break;
                }
                if bytes[i] == b'\n' {
                    out.push(b'\n');
                } else {
                    out.push(b' ');
                }
                i += 1;
            }
            continue;
        }
        // Regular string "..."
        if bytes[i] == b'"' {
            out.push(b' ');
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    out.push(b' ');
                    out.push(if bytes[i + 1] == b'\n' { b'\n' } else { b' ' });
                    i += 2;
                } else if bytes[i] == b'"' {
                    out.push(b' ');
                    i += 1;
                    break;
                } else {
                    out.push(if bytes[i] == b'\n' { b'\n' } else { b' ' });
                    i += 1;
                }
            }
            continue;
        }
        // Char literal 'a' or '\n' (distinguish from lifetime `'a`)
        if bytes[i] == b'\'' {
            if let Some(end) = char_literal_end(bytes, i) {
                while i <= end {
                    out.push(b' ');
                    i += 1;
                }
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}

fn strip_comments_and_strings_line(line: &str) -> String {
    strip_comments_and_strings(line)
}

fn raw_string_start(bytes: &[u8], pos: usize) -> Option<(usize, usize)> {
    let mut j = pos + 1;
    let mut hashes = 0usize;
    while bytes.get(j) == Some(&b'#') {
        hashes += 1;
        j += 1;
    }
    if bytes.get(j) == Some(&b'"') {
        Some((hashes, j))
    } else {
        None
    }
}

fn raw_string_end(bytes: &[u8], quote_pos: usize, hashes: usize) -> bool {
    for k in 1..=hashes {
        if bytes.get(quote_pos + k) != Some(&b'#') {
            return false;
        }
    }
    true
}

fn char_literal_end(bytes: &[u8], pos: usize) -> Option<usize> {
    let next = *bytes.get(pos + 1)?;
    if next == b'\\' {
        let mut j = pos + 2;
        while j < bytes.len() && j < pos + 12 && bytes[j] != b'\n' {
            if bytes[j] == b'\'' {
                return Some(j);
            }
            j += 1;
        }
        None
    } else if bytes.get(pos + 2) == Some(&b'\'') {
        Some(pos + 2)
    } else {
        None
    }
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Extract `(line_number, kernel_id)` declarations from non-test source:
/// - `// kernel: <id>` comment annotation
/// - `KernelId::new("<id>")` or `KernelRef::new("<id>")` literal constructor call
fn extract_kernel_refs(masked_src: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (idx, line) in masked_src.lines().enumerate() {
        let line_no = idx + 1;
        // 1. `// kernel: <slug>` annotation
        if let Some(pos) = line.find("//") {
            let comment = line[pos + 2..].trim();
            if let Some(rest) = comment.strip_prefix("kernel:") {
                let id: String = rest
                    .trim()
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .collect();
                if !id.is_empty() {
                    out.push((line_no, id));
                }
            }
        }
        // 2. `KernelId::new("...")` or `KernelRef::new("...")` outside line comments
        let code_part = match line.find("//") {
            Some(pos) => &line[..pos],
            None => line,
        };
        for pat in ["KernelId::new(\"", "KernelRef::new(\""] {
            let mut rest = code_part;
            while let Some(pos) = rest.find(pat) {
                let after = &rest[pos + pat.len()..];
                if let Some(end) = after.find('"') {
                    let id = &after[..end];
                    if !id.is_empty() {
                        out.push((line_no, id.to_owned()));
                    }
                    rest = &after[end + 1..];
                } else {
                    break;
                }
            }
        }
    }
    out
}

#[derive(Clone, Debug, Default)]
struct FileImports {
    /// Child `mod foo;` declarations.
    submodules: Vec<String>,
    /// Direct `use` path items (`(is_pub, full_path, local_name)`).
    uses: Vec<(bool, String, String)>,
}

fn parse_file_imports(code: &str) -> FileImports {
    let mut info = FileImports::default();
    let collapsed = collapse_statements(code);
    for stmt in collapsed {
        let s = stmt.trim();
        // `mod foo;` or `pub mod foo;`
        let mod_rest = s
            .strip_prefix("pub mod ")
            .or_else(|| s.strip_prefix("pub(crate) mod "))
            .or_else(|| s.strip_prefix("mod "));
        if let Some(rest) = mod_rest {
            let ident: String = rest
                .trim()
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !ident.is_empty() && !rest.contains('{') {
                info.submodules.push(ident);
            }
            continue;
        }
        // `use ...;` or `pub use ...;`
        let (is_pub, use_rest) = if let Some(r) = s.strip_prefix("pub use ") {
            (true, r)
        } else if let Some(r) = s.strip_prefix("pub(crate) use ") {
            (true, r)
        } else if let Some(r) = s.strip_prefix("use ") {
            (false, r)
        } else {
            continue;
        };
        let tree = use_rest.trim().trim_end_matches(';').trim();
        expand_use_tree("", tree, is_pub, &mut info.uses);
    }
    info
}

fn collapse_statements(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut brace_depth = 0usize;
    for ch in code.chars() {
        match ch {
            '{' => {
                brace_depth += 1;
                cur.push(ch);
            }
            '}' => {
                brace_depth = brace_depth.saturating_sub(1);
                cur.push(ch);
                if brace_depth == 0 {
                    out.push(std::mem::take(&mut cur));
                }
            }
            ';' if brace_depth == 0 => {
                cur.push(';');
                out.push(std::mem::take(&mut cur));
            }
            '\n' | '\r' | '\t' => cur.push(' '),
            other => cur.push(other),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

fn expand_use_tree(prefix: &str, tree: &str, is_pub: bool, out: &mut Vec<(bool, String, String)>) {
    let tree = tree.trim();
    if tree.is_empty() {
        return;
    }
    if let Some(open) = tree.find('{')
        && let Some(close) = tree.rfind('}')
        && close > open
    {
        let head = tree[..open].trim().trim_end_matches("::");
        let next_prefix = join_path(prefix, head);
        let inner = &tree[open + 1..close];
        for part in split_top_level_commas(inner) {
            expand_use_tree(&next_prefix, part, is_pub, out);
        }
        return;
    }
    let (raw_path, alias) = match tree.split_once(" as ") {
        Some((p, a)) => (p.trim(), Some(a.trim())),
        None => (tree, None),
    };
    let full = if raw_path == "self" {
        prefix.to_owned()
    } else {
        join_path(prefix, raw_path)
    };
    let full = full.trim_start_matches("::").to_owned();
    let local = match alias {
        Some(a) => a.to_owned(),
        None => full.rsplit("::").next().unwrap_or("").to_owned(),
    };
    if !full.is_empty() && !local.is_empty() {
        out.push((is_pub, full, local));
    }
}

fn join_path(prefix: &str, tail: &str) -> String {
    let p = prefix.trim().trim_end_matches("::");
    let t = tail.trim().trim_start_matches("::");
    if p.is_empty() {
        t.to_owned()
    } else if t.is_empty() {
        p.to_owned()
    } else {
        format!("{p}::{t}")
    }
}

fn split_top_level_commas(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (i, b) in s.bytes().enumerate() {
        match b {
            b'{' => depth += 1,
            b'}' => depth = depth.saturating_sub(1),
            b',' if depth == 0 => {
                parts.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if start <= s.len() {
        parts.push(&s[start..]);
    }
    parts
}

/// Information about a single scanned Rust file in a workspace.
#[derive(Clone, Debug)]
struct ScannedFile {
    crate_name: String,
    crate_root: PathBuf,
    rel_path: String,
    code_only: String,
    imports: FileImports,
    kernel_refs: Vec<(usize, String)>,
}

/// Collect out-of-line `#[cfg(test)]` module file paths referenced from `parent_file`
/// (e.g. `#[cfg(test)] #[path = "replay/tests.rs"] mod tests;` or `#[cfg(test)] mod tests;`).
fn collect_cfg_test_child_files(parent_file: &Path, raw: &str, out: &mut BTreeSet<PathBuf>) {
    let parent_dir = parent_file.parent().unwrap_or_else(|| Path::new(""));
    let stem = parent_file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let mod_dir = if matches!(stem, "lib" | "main" | "mod") {
        parent_dir.to_path_buf()
    } else {
        parent_dir.join(stem)
    };
    let lines: Vec<&str> = raw.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed == "#[cfg(test)]" || trimmed.starts_with("#[cfg(test)] ") {
            let mut explicit_path: Option<String> = None;
            let mut j = i + 1;
            while j < lines.len() {
                let t = lines[j].trim();
                if let Some(rest) = t.strip_prefix("#[path") {
                    if let Some((_, rhs)) = rest.split_once('=') {
                        let p = rhs.trim().trim_end_matches(']').trim().trim_matches('"');
                        if !p.is_empty() {
                            explicit_path = Some(p.to_owned());
                        }
                    }
                    j += 1;
                } else if t.is_empty() || t.starts_with("#[") || t.starts_with("//") {
                    j += 1;
                } else {
                    break;
                }
            }
            if j < lines.len() {
                let decl = lines[j].trim();
                let mod_rest = decl
                    .strip_prefix("pub mod ")
                    .or_else(|| decl.strip_prefix("pub(crate) mod "))
                    .or_else(|| decl.strip_prefix("mod "));
                if let Some(rest) = mod_rest
                    && !rest.contains('{')
                {
                    if let Some(rel) = explicit_path {
                        out.insert(parent_dir.join(rel));
                    } else {
                        let name: String = rest
                            .trim()
                            .chars()
                            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                            .collect();
                        if !name.is_empty() {
                            out.insert(mod_dir.join(format!("{name}.rs")));
                            out.insert(mod_dir.join(&name).join("mod.rs"));
                        }
                    }
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
}

/// True for conventional out-of-line test-only module paths under `src/`.
fn is_test_only_file(path: &Path) -> bool {
    let norm = path.to_string_lossy().replace('\\', "/");
    norm.ends_with("/tests.rs")
        || norm.contains("/tests/")
        || norm.ends_with("_tests.rs")
}

/// Collect all non-test `.rs` files under `crates/*/src` and `ingest/crates/*/src` (excluding `xtask`).
fn collect_product_files(root: &Path) -> Vec<ScannedFile> {
    let mut out = Vec::new();
    for base in [root.join("crates"), root.join("ingest").join("crates")] {
        let Ok(entries) = fs::read_dir(&base) else {
            continue;
        };
        let mut dirs: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for crate_dir in dirs {
            let Some(crate_name) = crate_dir.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if crate_name == "xtask" {
                continue;
            }
            let src_dir = crate_dir.join("src");
            if !src_dir.is_dir() {
                continue;
            }
            let mut rs_files = Vec::new();
            walk_rs(&src_dir, &mut rs_files);
            rs_files.sort();
            // First pass: discover every out-of-line `#[cfg(test)]` child file so test modules
            // without an inner `#[cfg(test)]` attribute are never scanned as production kernels.
            let mut raw_by_file: Vec<(PathBuf, String)> = Vec::with_capacity(rs_files.len());
            let mut cfg_test_files: BTreeSet<PathBuf> = BTreeSet::new();
            for f in rs_files {
                let Ok(raw) = fs::read_to_string(&f) else {
                    continue;
                };
                collect_cfg_test_child_files(&f, &raw, &mut cfg_test_files);
                raw_by_file.push((f, raw));
            }
            for (f, raw) in raw_by_file {
                if cfg_test_files.contains(&f) || is_test_only_file(&f) {
                    continue;
                }
                let rel = f
                    .strip_prefix(root)
                    .unwrap_or(&f)
                    .to_string_lossy()
                    .replace('\\', "/");
                let masked_src = mask_cfg_test(&raw);
                let kernel_refs = extract_kernel_refs(&masked_src);
                let code_only = strip_comments_and_strings(&masked_src);
                let imports = parse_file_imports(&code_only);
                out.push(ScannedFile {
                    crate_name: crate_name.to_owned(),
                    crate_root: crate_dir.clone(),
                    rel_path: rel,
                    code_only,
                    imports,
                    kernel_refs,
                });
            }
        }
    }
    out
}

fn walk_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk_rs(&p, out);
        } else if p.extension().and_then(|x| x.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

/// Extract `[dependencies]` keys and their 1-based line numbers from a crate's `Cargo.toml`.
fn parse_cargo_deps(cargo_toml: &str) -> Vec<(usize, String)> {
    let mut deps = Vec::new();
    let mut in_deps = false;
    for (idx, line) in cargo_toml.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.split('#').next().unwrap_or("").trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_deps = trimmed == "[dependencies]";
            continue;
        }
        if in_deps && let Some((lhs, _)) = trimmed.split_once('=') {
            let name = lhs.trim().trim_matches('"').trim_matches('\'');
            if !name.is_empty() && !name.contains('.') {
                deps.push((line_no, name.to_owned()));
            }
        }
    }
    deps
}

fn banned_method_from_path(full_path: &str) -> Option<&'static str> {
    let last = full_path.rsplit("::").next()?;
    let &banned = BANNED_METHODS.iter().find(|&&m| m == last)?;
    // Match `f32::<m>`, `f64::<m>`, `std::f64::<m>`, `core::f64::<m>`, `primitive::f64::<m>`.
    let prefix = full_path.strip_suffix(last)?.trim_end_matches("::");
    let seg = prefix.rsplit("::").next().unwrap_or("");
    if matches!(seg, "f32" | "f64") {
        Some(banned)
    } else {
        None
    }
}

fn is_float_type_path(full_path: &str) -> bool {
    matches!(
        full_path,
        "f32"
            | "f64"
            | "std::primitive::f32"
            | "std::primitive::f64"
            | "core::primitive::f32"
            | "core::primitive::f64"
    )
}

/// Compute every symbol re-exported as a banned float transcendental (transitively across `pub use`).
fn collect_reexported_banned(files: &[ScannedFile]) -> BTreeMap<String, &'static str> {
    // Key: `<crate_snake>::<mod_segments>::<exported_name>` -> banned method name
    let mut exported: BTreeMap<String, &'static str> = BTreeMap::new();

    // Seed direct `pub use f64::powf [as alias]` across all files.
    for f in files {
        let mod_prefix = module_prefix_for_file(f);
        for (is_pub, full_path, local) in &f.imports.uses {
            if *is_pub && let Some(m) = banned_method_from_path(full_path) {
                exported.insert(format!("{mod_prefix}::{local}"), m);
            }
        }
    }

    // Fixed-point propagation through `pub use` re-exports.
    for _ in 0..8 {
        let mut changed = false;
        for f in files {
            let mod_prefix = module_prefix_for_file(f);
            let crate_snake = f.crate_name.replace('-', "_");
            for (is_pub, full_path, local) in &f.imports.uses {
                if !*is_pub {
                    continue;
                }
                let resolved = resolve_import_path(&crate_snake, &mod_prefix, full_path);
                if let Some(&m) = exported.get(&resolved) {
                    let key = format!("{mod_prefix}::{local}");
                    if exported.insert(key, m).is_none() {
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    exported
}

fn module_prefix_for_file(f: &ScannedFile) -> String {
    let crate_snake = f.crate_name.replace('-', "_");
    let rel_from_src = f
        .rel_path
        .split_once("/src/")
        .map_or(f.rel_path.as_str(), |(_, tail)| tail);
    let trimmed = rel_from_src
        .strip_suffix("/mod.rs")
        .or_else(|| rel_from_src.strip_suffix(".rs"))
        .unwrap_or(rel_from_src);
    if trimmed == "lib" || trimmed == "main" || trimmed.is_empty() {
        crate_snake
    } else {
        format!("{crate_snake}::{}", trimmed.replace('/', "::"))
    }
}

fn resolve_import_path(crate_snake: &str, mod_prefix: &str, raw: &str) -> String {
    if let Some(rest) = raw.strip_prefix("crate::") {
        format!("{crate_snake}::{rest}")
    } else if let Some(rest) = raw.strip_prefix("self::") {
        format!("{mod_prefix}::{rest}")
    } else if let Some(rest) = raw.strip_prefix("super::") {
        let parent = mod_prefix
            .rsplit_once("::")
            .map_or(crate_snake, |(p, _)| p);
        format!("{parent}::{rest}")
    } else {
        raw.to_owned()
    }
}

/// Resolve reachable file indices from a seed file via `mod` and `use` imports.
fn reachable_files_from(
    seed_idx: usize,
    files: &[ScannedFile],
    by_mod: &BTreeMap<String, usize>,
) -> Vec<usize> {
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    visited.insert(seed_idx);
    queue.push_back(seed_idx);

    while let Some(idx) = queue.pop_front() {
        let f = &files[idx];
        let mod_prefix = module_prefix_for_file(f);
        let crate_snake = f.crate_name.replace('-', "_");

        for sub in &f.imports.submodules {
            let target = format!("{mod_prefix}::{sub}");
            if let Some(&next) = by_mod.get(&target)
                && visited.insert(next)
            {
                queue.push_back(next);
            }
        }

        for (_, full_path, _) in &f.imports.uses {
            let resolved = resolve_import_path(&crate_snake, &mod_prefix, full_path);
            // Match the longest module prefix (e.g. `crate::helper::my_pow` -> `crate::helper`),
            // stopping at the first match so importing one module does not pull in unrelated
            // sibling modules via the crate root `lib.rs`.
            let mut probe = resolved.as_str();
            loop {
                if let Some(&next) = by_mod.get(probe) {
                    if visited.insert(next) {
                        queue.push_back(next);
                    }
                    break;
                }
                match probe.rsplit_once("::") {
                    Some((parent, _)) => probe = parent,
                    None => break,
                }
            }
        }
    }
    visited.into_iter().collect()
}

/// Scan a single non-`lift::det` file for banned std f32/f64 math calls (direct, method syntax,
/// `use` alias, `pub use` re-export, or float type alias).
fn scan_file_for_banned_calls(
    f: &ScannedFile,
    kernel_id: &str,
    reexported_banned: &BTreeMap<String, &'static str>,
    findings: &mut Vec<Finding>,
) {
    if is_lift_det_path(&f.rel_path) {
        return;
    }

    let mod_prefix = module_prefix_for_file(f);
    let crate_snake = f.crate_name.replace('-', "_");

    // Collect local aliases to banned methods and float types.
    let mut banned_fn_aliases: BTreeMap<String, &'static str> = BTreeMap::new();
    let mut float_type_aliases: BTreeSet<String> = BTreeSet::from(["f32".to_owned(), "f64".to_owned()]);

    for (_, full_path, local) in &f.imports.uses {
        if let Some(m) = banned_method_from_path(full_path) {
            banned_fn_aliases.insert(local.clone(), m);
        }
        let resolved = resolve_import_path(&crate_snake, &mod_prefix, full_path);
        if let Some(&m) = reexported_banned.get(&resolved) {
            banned_fn_aliases.insert(local.clone(), m);
        }
        if is_float_type_path(full_path) {
            float_type_aliases.insert(local.clone());
        }
    }

    for (idx, line) in f.code_only.lines().enumerate() {
        let line_no = idx + 1;
        // Skip `use ...` lines so declaring an unused import doesn't double-report,
        // wait: importing a banned f32/f64 transcendental is itself checked when called,
        // or if re-exported and called via alias.
        let trimmed = line.trim();
        if trimmed.starts_with("use ") || trimmed.starts_with("pub use ") || trimmed.starts_with("pub(crate) use ") {
            continue;
        }

        // 1. Direct method-call syntax: `.<banned>(`
        for &m in &BANNED_METHODS {
            let needle = format!(".{m}");
            let mut rest = line;
            while let Some(pos) = rest.find(&needle) {
                let after = &rest[pos + needle.len()..];
                let after_ws = after.trim_start();
                if after_ws.starts_with('(') || after_ws.starts_with("::<") {
                    findings.push(Finding {
                        file: f.rel_path.clone(),
                        line: line_no,
                        kernel: kernel_id.to_owned(),
                        message: format!(
                            "banned transcendental/float method `.{m}(..)` reachable from BitwisePortable kernel (use `fforest_core::lift::det`)"
                        ),
                    });
                }
                rest = after;
            }
        }

        // 2. Qualified float type call: `<f32|f64|alias>::<banned>(`
        for ty in &float_type_aliases {
            for &m in &BANNED_METHODS {
                let needle = format!("{ty}::{m}");
                let mut offset = 0usize;
                while let Some(pos) = line[offset..].find(&needle) {
                    let abs = offset + pos;
                    let before_ok = abs == 0 || !is_ident_char(line.as_bytes()[abs - 1]);
                    let after = &line[abs + needle.len()..];
                    let after_ws = after.trim_start();
                    if before_ok && (after_ws.starts_with('(') || after_ws.starts_with("::<")) {
                        findings.push(Finding {
                            file: f.rel_path.clone(),
                            line: line_no,
                            kernel: kernel_id.to_owned(),
                            message: format!(
                                "banned std float call `{ty}::{m}(..)` reachable from BitwisePortable kernel (use `fforest_core::lift::det`)"
                            ),
                        });
                    }
                    offset = abs + needle.len();
                }
            }
        }

        // 3. `use`-aliased / re-exported banned function call: `<alias>(`
        for (alias, &m) in &banned_fn_aliases {
            let mut offset = 0usize;
            while let Some(pos) = line[offset..].find(alias.as_str()) {
                let abs = offset + pos;
                let before_ok = abs == 0
                    || (!is_ident_char(line.as_bytes()[abs - 1]) && line.as_bytes()[abs - 1] != b'.');
                let after = &line[abs + alias.len()..];
                let after_ws = after.trim_start();
                if before_ok && after_ws.starts_with('(') {
                    findings.push(Finding {
                        file: f.rel_path.clone(),
                        line: line_no,
                        kernel: kernel_id.to_owned(),
                        message: format!(
                            "banned float function `{m}` called via alias `{alias}(..)` reachable from BitwisePortable kernel"
                        ),
                    });
                }
                offset = abs + alias.len();
            }
        }
    }
}

/// Read declared workspace crate names from `registries/layers.toml` `[[module]]` rows
/// using xtask's §30.6 TOML subset reader.
fn load_declared_crates(root: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let layers_path = root.join("registries/layers.toml");
    let Ok(bytes) = fs::read(&layers_path) else {
        return out;
    };
    let Ok(doc) = toml::parse("registries/layers.toml", &bytes) else {
        return out;
    };
    if let Some(TomlValue::Array(items)) = doc.root.get("module") {
        for item in items {
            if let TomlValue::Table(tbl) = item
                && let Some(TomlValue::Str(path)) = tbl.get("path")
            {
                let krate = path.split("::").next().unwrap_or("");
                if !krate.is_empty() {
                    out.insert(krate.to_owned());
                }
            }
        }
    }
    out
}

/// Run `xtask check-det` over the repository tree at `root`.
pub fn check(root: &Path) -> Result<Outcome, LoadError> {
    let kernels_path = root.join(KERNELS_TOML);
    let kernels_bytes = fs::read(&kernels_path).map_err(|e| LoadError {
        code: None,
        exit: IO_EXIT,
        message: format!("check-det: `{KERNELS_TOML}`: {e}"),
    })?;
    let kernels = parse_kernels(KERNELS_TOML, &kernels_bytes)?;

    // Known declared workspace crates from registries/layers.toml (when present).
    let declared_crates = load_declared_crates(root);

    let files = collect_product_files(root);
    let mut by_mod: BTreeMap<String, usize> = BTreeMap::new();
    for (idx, f) in files.iter().enumerate() {
        by_mod.insert(module_prefix_for_file(f), idx);
    }
    let reexported_banned = collect_reexported_banned(&files);

    let mut findings = Vec::new();
    let mut scanned_set = BTreeSet::new();

    // Pass 1: check every kernel reference against `registries/kernels.toml`, and collect
    // BitwisePortable entry-point files.
    let mut bp_seeds: Vec<(usize, String)> = Vec::new();
    for (idx, f) in files.iter().enumerate() {
        for (line_no, kid) in &f.kernel_refs {
            match kernels.get(kid) {
                None => {
                    findings.push(Finding {
                        file: f.rel_path.clone(),
                        line: *line_no,
                        kernel: kid.clone(),
                        message: format!(
                            "undeclared kernel `{kid}` has no [[kernel]] row in {KERNELS_TOML}"
                        ),
                    });
                }
                Some(row) if row.class == DetClass::BitwisePortable => {
                    bp_seeds.push((idx, kid.clone()));
                }
                Some(_) => {}
            }
        }
    }

    // Pass 2: for every BitwisePortable kernel seed, walk reachable files and crates.
    for (seed_idx, kernel_id) in bp_seeds {
        let reached = reachable_files_from(seed_idx, &files, &by_mod);
        let mut checked_crates = BTreeSet::new();

        for idx in reached {
            scanned_set.insert(idx);
            let f = &files[idx];
            scan_file_for_banned_calls(f, &kernel_id, &reexported_banned, &mut findings);

            // Check undeclared external `use <crate>::...` edges in reached files.
            let mod_prefix = module_prefix_for_file(f);
            let crate_snake = f.crate_name.replace('-', "_");
            for (_, full_path, _) in &f.imports.uses {
                let head = full_path.split("::").next().unwrap_or("");
                if head.is_empty()
                    || matches!(
                        head,
                        "std" | "core" | "alloc" | "crate" | "self" | "super" | "f32" | "f64"
                    )
                    || f.imports.submodules.iter().any(|s| s == head)
                    || by_mod.contains_key(&format!("{mod_prefix}::{head}"))
                    || by_mod.contains_key(&format!("{crate_snake}::{head}"))
                {
                    continue;
                }
                let dashed = head.replace('_', "-");
                if !declared_crates.is_empty()
                    && !declared_crates.contains(&dashed)
                    && !declared_crates.contains(head)
                    && !kernels.contains_key(&dashed)
                {
                    let line_no = f
                        .code_only
                        .lines()
                        .position(|l| l.contains(head))
                        .map_or(1, |i| i + 1);
                    findings.push(Finding {
                        file: f.rel_path.clone(),
                        line: line_no,
                        kernel: kernel_id.clone(),
                        message: format!(
                            "undeclared crate edge `{head}` reachable from BitwisePortable kernel"
                        ),
                    });
                }
            }

            // Check `Cargo.toml` [dependencies] of each reached crate for undeclared crate edges.
            if checked_crates.insert(f.crate_name.clone()) {
                let cargo_path = f.crate_root.join("Cargo.toml");
                if let Ok(cargo_text) = fs::read_to_string(&cargo_path) {
                    let cargo_rel = cargo_path
                        .strip_prefix(root)
                        .unwrap_or(&cargo_path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    for (line_no, dep) in parse_cargo_deps(&cargo_text) {
                        if !declared_crates.is_empty()
                            && !declared_crates.contains(&dep)
                            && !kernels.contains_key(&dep)
                        {
                            findings.push(Finding {
                                file: cargo_rel.clone(),
                                line: line_no,
                                kernel: kernel_id.clone(),
                                message: format!(
                                    "undeclared crate dependency `{dep}` in Cargo.toml reachable from BitwisePortable kernel"
                                ),
                            });
                        }
                    }
                }
            }
        }
    }

    findings.sort_by(|a, b| {
        (&a.file, a.line, &a.kernel, &a.message).cmp(&(&b.file, b.line, &b.kernel, &b.message))
    });
    findings.dedup();

    Ok(Outcome {
        rows: kernels.len(),
        scanned_files: scanned_set.len(),
        findings,
    })
}

/// CLI entrypoint for `xtask check-det [--root DIR]`.
pub fn check_command(args: &[String]) -> u8 {
    let root = match args {
        [] => PathBuf::from("."),
        [flag, dir] if flag == "--root" => PathBuf::from(dir),
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    match check(&root) {
        Err(e) => {
            eprintln!("{e}");
            e.exit
        }
        Ok(o) if o.findings.is_empty() => {
            println!(
                "check-det: ok: {} kernel rows, {} reachable BitwisePortable files scanned, 0 violations",
                o.rows, o.scanned_files
            );
            0
        }
        Ok(o) => {
            for f in &o.findings {
                eprintln!("{f}");
            }
            EXIT_CODE
        }
    }
}

#[cfg(test)]
#[path = "det/tests.rs"]
mod tests;
