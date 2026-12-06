#![forbid(unsafe_code)]
//! BD-076 INV-CX-2 and INV-CX-4 conformance suite:
//! - kernel fixtures see only `KernelCtl` (no `asupersync` or `fforest-runtime` dep);
//! - `franken-kernel`, `franken-evidence`, and `franken-decision` enter main ONLY
//!   transitively through `asupersync` (`FF-AS-00`), with 0 direct forestry edges;
//! - 0 forestry references across main + `ingest/` workspaces to `franken_kernel::Cx`,
//!   `fs_exec::Cx`, `fsqlite_types::cx::Cx`, `franken_evidence`, or `franken_decision`
//!   (including alias-resolved `use ... as ...` references);
//! - planted BD-020 fixtures for 522 (direct, aliased, and ingest `fsqlite_types::cx::Cx`)
//!   and 516 (K1 kernel `asupersync` import) exist, are well-formed, and trip their guards.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

/// Minimal `Cargo.lock` v3/v4 package dependency parser (zero external crate deps).
fn parse_cargo_lock(text: &str) -> Vec<(String, String, Vec<String>)> {
    let mut out = Vec::new();
    let mut name: Option<String> = None;
    let mut version: Option<String> = None;
    let mut deps: Vec<String> = Vec::new();
    let mut in_deps = false;

    let flush = |name: &mut Option<String>,
                 version: &mut Option<String>,
                 deps: &mut Vec<String>,
                 out: &mut Vec<(String, String, Vec<String>)>| {
        if let (Some(n), Some(v)) = (name.take(), version.take()) {
            out.push((n, v, std::mem::take(deps)));
        } else {
            *name = None;
            *version = None;
            deps.clear();
        }
    };

    for raw in text.lines() {
        let line = raw.trim();
        if line == "[[package]]" {
            flush(&mut name, &mut version, &mut deps, &mut out);
            in_deps = false;
            continue;
        }
        if in_deps {
            if line == "]" {
                in_deps = false;
                continue;
            }
            if let Some(quoted) = line.strip_prefix('"')
                && let Some(end) = quoted.find('"')
            {
                let dep_name = quoted[..end]
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_owned();
                if !dep_name.is_empty() {
                    deps.push(dep_name);
                }
            }
            continue;
        }
        if let Some(v) = line.strip_prefix("name = \"") {
            name = v.strip_suffix('"').map(ToOwned::to_owned);
        } else if let Some(v) = line.strip_prefix("version = \"") {
            version = v.strip_suffix('"').map(ToOwned::to_owned);
        } else if line == "dependencies = [" {
            in_deps = true;
        }
    }
    flush(&mut name, &mut version, &mut deps, &mut out);
    out
}

/// Strip line/block comments and string/char literals from Rust source (preserving newlines)
/// and check for any INV-CX-4 never-named reference (including `use <mod> as <alias>`).
fn scan_never_named_in_source(src: &str) -> Vec<(usize, String)> {
    const FORBIDDEN: [&[&str]; 5] = [
        &["franken_kernel", "Cx"],
        &["fs_exec", "Cx"],
        &["fsqlite_types", "cx", "Cx"],
        &["franken_evidence"],
        &["franken_decision"],
    ];

    let stripped = strip_comments_and_literals(src);
    let tokens = tokenize_ident_sep(&stripped);

    // Pass 1: collect `use <path> [as <alias>]` bindings.
    let mut aliases: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i].1 == "use" {
            let mut j = i + 1;
            let mut stmt = Vec::new();
            while j < tokens.len() && tokens[j].1 != ";" {
                stmt.push(tokens[j].clone());
                j += 1;
            }
            collect_use_aliases(&stmt, &mut aliases);
            i = j + 1;
        } else {
            i += 1;
        }
    }

    let expand = |path: &[String]| -> Vec<String> {
        let mut cur = path.to_vec();
        for _ in 0..8 {
            let Some(head) = cur.first() else {
                break;
            };
            let Some(target) = aliases.get(head) else {
                break;
            };
            if target.first() == Some(head) {
                break;
            }
            let mut next = target.clone();
            next.extend_from_slice(&cur[1..]);
            cur = next;
        }
        cur
    };

    let mut hits = Vec::new();
    let check_path = |line: usize, segs: &[String], hits: &mut Vec<(usize, String)>| {
        let expanded = expand(segs);
        let refs: Vec<&str> = expanded.iter().map(String::as_str).collect();
        for f in FORBIDDEN {
            if refs.len() >= f.len() && refs[..f.len()] == *f {
                hits.push((line, f.join("::")));
            }
        }
    };

    // Pass 2: check every `use` tree path and every qualified identifier path.
    let mut idx = 0;
    while idx < tokens.len() {
        let (line, ref tok) = tokens[idx];
        if tok == "use" {
            let mut j = idx + 1;
            let mut stmt = Vec::new();
            while j < tokens.len() && tokens[j].1 != ";" {
                stmt.push(tokens[j].clone());
                j += 1;
            }
            for path in flatten_use_paths(&stmt) {
                check_path(line, &path, &mut hits);
            }
            idx = j + 1;
        } else if is_ident(tok) {
            let mut segs = vec![tok.clone()];
            let mut j = idx + 1;
            while j + 1 < tokens.len() && tokens[j].1 == "::" && is_ident(&tokens[j + 1].1) {
                segs.push(tokens[j + 1].1.clone());
                j += 2;
            }
            check_path(line, &segs, &mut hits);
            idx = j;
        } else {
            idx += 1;
        }
    }
    hits.sort();
    hits.dedup();
    hits
}

fn strip_comments_and_literals(src: &str) -> String {
    let cs: Vec<char> = src.chars().collect();
    let n = cs.len();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < n {
        if cs[i] == '/' && i + 1 < n && cs[i + 1] == '/' {
            while i < n && cs[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if cs[i] == '/' && i + 1 < n && cs[i + 1] == '*' {
            i += 2;
            let mut depth = 1_usize;
            while i < n && depth > 0 {
                if cs[i] == '/' && i + 1 < n && cs[i + 1] == '*' {
                    depth += 1;
                    i += 2;
                } else if cs[i] == '*' && i + 1 < n && cs[i + 1] == '/' {
                    depth -= 1;
                    i += 2;
                } else {
                    if cs[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        if cs[i] == '\'' {
            // Skip character literals like `'"'` or `'\''` without eating Rust lifetimes (`'a`, `'static`).
            if i + 2 < n && cs[i + 1] != '\\' && cs[i + 2] == '\'' {
                out.push(' ');
                i += 3;
                continue;
            }
            if i + 3 < n && cs[i + 1] == '\\' && cs[i + 3] == '\'' {
                out.push(' ');
                i += 4;
                continue;
            }
        }
        if cs[i] == '"' {
            out.push(' ');
            i += 1;
            while i < n && cs[i] != '"' {
                if cs[i] == '\\' && i + 1 < n {
                    i += 2;
                } else {
                    if cs[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            if i < n {
                i += 1;
            }
            continue;
        }
        if (cs[i] == 'r' || cs[i] == 'b') && i + 1 < n && (cs[i + 1] == '"' || cs[i + 1] == '#') {
            let start = if cs[i] == 'b' && i + 1 < n && cs[i + 1] == 'r' {
                i + 2
            } else {
                i + 1
            };
            let mut h = start;
            while h < n && cs[h] == '#' {
                h += 1;
            }
            if h < n && cs[h] == '"' {
                let hashes = h - start;
                i = h + 1;
                out.push(' ');
                while i < n {
                    if cs[i] == '"' && (1..=hashes).all(|k| i + k < n && cs[i + k] == '#') {
                        i += 1 + hashes;
                        break;
                    }
                    if cs[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
                continue;
            }
        }
        out.push(cs[i]);
        i += 1;
    }
    out
}

fn is_ident(s: &str) -> bool {
    let mut cs = s.chars();
    let Some(first) = cs.next() else {
        return false;
    };
    (first == '_' || first.is_ascii_alphabetic())
        && cs.all(|c| c == '_' || c.is_ascii_alphanumeric())
}

fn tokenize_ident_sep(src: &str) -> Vec<(usize, String)> {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut out = Vec::new();
    let mut line = 1_usize;
    let mut i = 0;
    while i < n {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            i += 1;
        } else if b.is_ascii_whitespace() {
            i += 1;
        } else if b == b':' && i + 1 < n && bytes[i + 1] == b':' {
            out.push((line, "::".to_owned()));
            i += 2;
        } else if b == b'_' || b.is_ascii_alphabetic() {
            let start = i;
            i += 1;
            while i < n && (bytes[i] == b'_' || bytes[i].is_ascii_alphanumeric()) {
                i += 1;
            }
            out.push((line, src[start..i].to_owned()));
        } else if matches!(b, b';' | b',' | b'{' | b'}' | b'*') {
            out.push((line, (b as char).to_string()));
            i += 1;
        } else {
            i += 1;
        }
    }
    out
}

fn parse_use_items(
    stmt: &[(usize, String)],
    pos: &mut usize,
    prefix: &[String],
    out: &mut Vec<(Vec<String>, Option<String>)>,
) {
    let mut cur = prefix.to_vec();
    if stmt.get(*pos).is_some_and(|(_, s)| s == "::") {
        *pos += 1;
    }
    while *pos < stmt.len() {
        let tok = &stmt[*pos].1;
        if tok == "{" {
            *pos += 1;
            while *pos < stmt.len() && stmt[*pos].1 != "}" {
                parse_use_items(stmt, pos, &cur, out);
                if stmt.get(*pos).is_some_and(|(_, s)| s == ",") {
                    *pos += 1;
                }
            }
            if stmt.get(*pos).is_some_and(|(_, s)| s == "}") {
                *pos += 1;
            }
            return;
        } else if tok == "*" {
            *pos += 1;
            out.push((cur, None));
            return;
        } else if is_ident(tok) {
            let seg = tok.clone();
            *pos += 1;
            if seg != "self" {
                cur.push(seg);
            }
            if stmt.get(*pos).is_some_and(|(_, s)| s == "::") {
                *pos += 1;
                continue;
            }
            let alias = if stmt.get(*pos).is_some_and(|(_, s)| s == "as")
                && stmt.get(*pos + 1).is_some_and(|(_, s)| is_ident(s))
            {
                let a = stmt[*pos + 1].1.clone();
                *pos += 2;
                Some(a)
            } else {
                cur.last().cloned()
            };
            out.push((cur, alias));
            return;
        } else {
            return;
        }
    }
    if !cur.is_empty() {
        let alias = cur.last().cloned();
        out.push((cur, alias));
    }
}

fn collect_use_aliases(stmt: &[(usize, String)], aliases: &mut BTreeMap<String, Vec<String>>) {
    let mut items = Vec::new();
    let mut pos = 0;
    parse_use_items(stmt, &mut pos, &[], &mut items);
    for (path, bind) in items {
        if let Some(alias) = bind
            && alias != "_"
            && !path.is_empty()
            && !matches!(path[0].as_str(), "crate" | "self" | "super")
            && !(path.len() == 1 && path[0] == alias)
        {
            aliases.entry(alias).or_insert(path);
        }
    }
}

fn flatten_use_paths(stmt: &[(usize, String)]) -> Vec<Vec<String>> {
    let mut items = Vec::new();
    let mut pos = 0;
    parse_use_items(stmt, &mut pos, &[], &mut items);
    items.into_iter().map(|(p, _)| p).collect()
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if !dir.is_dir() {
        return;
    }
    for entry in fs::read_dir(dir).expect("read dir").flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let s = name.to_string_lossy();
        if s == "target" || s.starts_with('.') || s == "fixtures" || s == "planted" {
            continue;
        }
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

mod conformance {
    use super::*;

    #[test]
    fn kernel_sees_only_kernelctl() {
        let root = repo_root();
        // K-layer kernel fixture crates (fforest-growth) and S0 (fforest-core) must not
        // depend on asupersync or fforest-runtime.
        for manifest in [
            root.join("crates/fforest-core/Cargo.toml"),
            root.join("crates/fforest-growth/Cargo.toml"),
        ] {
            let text = fs::read_to_string(&manifest).expect("read manifest");
            assert!(
                !text.contains("asupersync"),
                "{} must exclude asupersync",
                manifest.display()
            );
            assert!(
                !text.contains("fforest-runtime"),
                "{} must exclude fforest-runtime",
                manifest.display()
            );
        }
        // Compile-fail encapsulation doctest proving a Kernel cannot name asupersync::Cx
        // lives in crates/fforest-runtime/src/lib.rs.
        let rt_lib =
            fs::read_to_string(root.join("crates/fforest-runtime/src/lib.rs")).expect("lib.rs");
        assert!(rt_lib.contains("```compile_fail"));
        assert!(rt_lib.contains("KernelCtl"));
    }

    #[test]
    fn franken_kernel_transitive_only() {
        let lock_text = fs::read_to_string(repo_root().join("Cargo.lock")).expect("Cargo.lock");
        let pkgs = parse_cargo_lock(&lock_text);
        let mut deps_by_pkg: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (name, _, deps) in &pkgs {
            deps_by_pkg
                .entry(name.clone())
                .or_default()
                .extend(deps.iter().cloned());
        }

        let pattern_crates = ["franken-kernel", "franken-evidence", "franken-decision"];
        let present: BTreeSet<&str> = pattern_crates
            .into_iter()
            .filter(|c| deps_by_pkg.contains_key(*c))
            .collect();
        assert!(
            present.contains("franken-kernel"),
            "FF-AS-00 Cargo.lock resolves franken-kernel transitively via asupersync"
        );

        let forestry_crates: Vec<String> = deps_by_pkg
            .keys()
            .filter(|k| k.starts_with("fforest-") || k.as_str() == "xtask")
            .cloned()
            .collect();
        assert!(!forestry_crates.is_empty());

        for target in &present {
            // 1. Zero direct forestry edges to any FF-FK-00 crate.
            for fc in &forestry_crates {
                let direct = deps_by_pkg
                    .get(fc)
                    .is_some_and(|d| d.iter().any(|x| x == target));
                assert!(
                    !direct,
                    "INV-CX-4 violation: forestry crate `{fc}` directly depends on `{target}`"
                );
            }

            // 2. Removing `asupersync` from the lock graph must disconnect every forestry
            //    crate from `target` (proving every path passes through `asupersync`).
            let mut visited: BTreeSet<String> = BTreeSet::new();
            let mut stack = forestry_crates.clone();
            while let Some(cur) = stack.pop() {
                if cur == "asupersync" || !visited.insert(cur.clone()) {
                    continue;
                }
                if let Some(nexts) = deps_by_pkg.get(&cur) {
                    for n in nexts {
                        if n != "asupersync" && !visited.contains(n) {
                            stack.push(n.clone());
                        }
                    }
                }
            }
            assert!(
                !visited.contains(*target),
                "INV-CX-4 violation: `{target}` is reachable from forestry without passing through `asupersync`"
            );
        }
    }

    #[test]
    fn zero_never_named_refs() {
        let root = repo_root();
        let mut files = Vec::new();
        collect_rs_files(&root.join("crates"), &mut files);
        if root.join("ingest/crates").is_dir() {
            collect_rs_files(&root.join("ingest/crates"), &mut files);
        }
        assert!(files.len() > 20, "expected full workspace source scan");

        let mut hits = Vec::new();
        for f in files {
            let src = fs::read_to_string(&f).expect("read source");
            for (line, path) in scan_never_named_in_source(&src) {
                hits.push(format!("{}:{}: {}", f.display(), line, path));
            }
        }
        assert!(
            hits.is_empty(),
            "INV-CX-4 never-named references found:\n{}",
            hits.join("\n")
        );
    }

    #[test]
    fn zero_fsqlite_cx_all_workspaces() {
        let root = repo_root();
        let mut files = Vec::new();
        collect_rs_files(&root.join("crates"), &mut files);
        let ingest_dir = root.join("ingest/crates");
        if ingest_dir.is_dir() {
            collect_rs_files(&ingest_dir, &mut files);
        }
        for f in &files {
            let src = fs::read_to_string(f).expect("read rs");
            let bad: Vec<_> = scan_never_named_in_source(&src)
                .into_iter()
                .filter(|(_, p)| p == "fsqlite_types::cx::Cx")
                .collect();
            assert!(
                bad.is_empty(),
                "fsqlite_types::cx::Cx found in {}: {bad:?}",
                f.display()
            );
        }

        // Prove the planted ingest fixture trips the scanner with fsqlite_types::cx::Cx.
        let planted_edit = fs::read_to_string(
            root.join("tests/planted/ingest-fsqlite-cx-522/ingest/crates/fforest-ingest/src/lib.rs.edit"),
        )
        .expect("planted ingest-fsqlite-cx-522 fixture");
        let planted_hits = scan_never_named_in_source(&planted_edit);
        assert!(
            planted_hits
                .iter()
                .any(|(_, p)| p == "fsqlite_types::cx::Cx"),
            "planted ingest-fsqlite-cx-522 must trigger fsqlite_types::cx::Cx"
        );
    }
}

mod planted {
    use super::*;

    #[test]
    fn never_named_path_522() {
        let dir = repo_root().join("tests/planted/never-named-path-522");
        let expect = fs::read_to_string(dir.join("expect.toml")).expect("expect.toml");
        assert!(expect.contains("check = \"check-crossings\""));
        assert!(expect.contains("code = 522"));
        assert!(expect.contains("exit = 8"));
        assert!(expect.contains("needle = \"fs_exec::Cx\""));

        let edit = fs::read_to_string(dir.join("crates/fforest-growth/src/lib.rs.edit"))
            .expect("edit file");
        let hits = scan_never_named_in_source(&edit);
        assert!(
            hits.iter().any(|(_, p)| p == "fs_exec::Cx"),
            "direct never-named fixture must trip fs_exec::Cx: {hits:?}"
        );
    }

    #[test]
    fn kernel_asupersync_import_516() {
        let dir = repo_root().join("tests/planted/kernel-asupersync-import-516");
        let expect = fs::read_to_string(dir.join("expect.toml")).expect("expect.toml");
        assert!(expect.contains("check = \"check-caps\""));
        assert!(expect.contains("code = 516"));
        assert!(expect.contains("exit = 8"));
        assert!(expect.contains("needle = \"asupersync::Cx::current\""));

        let edit = fs::read_to_string(dir.join("crates/fforest-growth/src/lib.rs.edit"))
            .expect("edit file");
        assert!(edit.contains("asupersync::Cx::current()"));
    }

    #[test]
    fn aliased_never_named_522() {
        let dir = repo_root().join("tests/planted/aliased-never-named-522");
        let expect = fs::read_to_string(dir.join("expect.toml")).expect("expect.toml");
        assert!(expect.contains("check = \"check-crossings\""));
        assert!(expect.contains("code = 522"));
        assert!(expect.contains("exit = 8"));
        assert!(expect.contains("needle = \"fs_exec::Cx\""));

        let edit = fs::read_to_string(dir.join("crates/fforest-growth/src/lib.rs.edit"))
            .expect("edit file");
        let hits = scan_never_named_in_source(&edit);
        assert!(
            hits.iter().any(|(_, p)| p == "fs_exec::Cx"),
            "aliased never-named fixture (`use fs_exec as fx; fx::Cx`) must resolve to fs_exec::Cx: {hits:?}"
        );
    }
}
