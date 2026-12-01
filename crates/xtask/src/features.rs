//! P-5 `xtask check-features` (BD-012; §30.6, B3D-WP-00-32 (4)): zero `#![feature]` in forestry crates. Every `.rs`
//! file of every `fforest-*` package in every workspace, and of `xtask` (a forestry crate for P-5 and P-11), is scanned
//! for an inner attribute that enables a feature gate: `#![feature(...)]`, or `feature(...)` inside an inner
//! `#![cfg_attr(<pred>, ...)]`. Comments and string or char literals never count. A hit refuses FFOREST-REF-517
//! FeatureGateInForestry (exit 8). A package's files are those under its manifest directory, skipping `target/`,
//! hidden directories, nested packages (a directory with its own `Cargo.toml`) and `tests/fixtures/` data.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{layers, p8};

/// FFOREST-REF-517 FeatureGateInForestry (§30.9).
pub const REFUSAL_CODE: u16 = 517;
pub const EXIT_CODE: u8 = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    /// Repository-relative path.
    pub file: String,
    pub line: usize,
    pub text: String,
}

impl fmt::Display for Hit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-{REFUSAL_CODE} FeatureGateInForestry: {}:{}: `{}` (remove it: P-5 allows no nightly feature gate)",
            self.file, self.line, self.text
        )
    }
}

/// `src` with comment text and string/char literal contents replaced by spaces (newlines kept, so lines and byte
/// offsets of code are unchanged in chars).
pub fn code_only(src: &str) -> Vec<char> {
    let mut cs: Vec<char> = src.chars().collect();
    let n = cs.len();
    let blank = |cs: &mut Vec<char>, from: usize, to: usize| {
        for c in cs.iter_mut().take(to.min(n)).skip(from) {
            if *c != '\n' {
                *c = ' ';
            }
        }
    };
    let ident = |c: char| c == '_' || c.is_alphanumeric();
    let mut i = 0;
    while i < n {
        let c = cs[i];
        let next = cs.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            let end = (i..n).find(|&j| cs[j] == '\n').unwrap_or(n);
            blank(&mut cs, i, end);
            i = end;
        } else if c == '/' && next == Some('*') {
            let (mut j, mut depth) = (i + 2, 1);
            while j < n && depth > 0 {
                if cs[j] == '/' && cs.get(j + 1) == Some(&'*') {
                    depth += 1;
                    j += 2;
                } else if cs[j] == '*' && cs.get(j + 1) == Some(&'/') {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            blank(&mut cs, i, j);
            i = j;
        } else if (c == 'r' || (c == 'b' && next == Some('r'))) && (i == 0 || !ident(cs[i - 1])) {
            let start = if c == 'b' { i + 2 } else { i + 1 };
            let hashes = (start..n).take_while(|&j| cs[j] == '#').count();
            if cs.get(start + hashes) == Some(&'"') {
                let body = start + hashes + 1;
                let close: Vec<char> = std::iter::once('"')
                    .chain(std::iter::repeat_n('#', hashes))
                    .collect();
                let end = (body..n)
                    .find(|&j| cs[j..].starts_with(&close))
                    .unwrap_or(n);
                blank(&mut cs, body, end);
                i = end + close.len();
            } else {
                i += 1;
            }
        } else if c == '"' {
            let mut j = i + 1;
            while j < n && cs[j] != '"' {
                j += if cs[j] == '\\' { 2 } else { 1 };
            }
            blank(&mut cs, i + 1, j);
            i = j + 1;
        } else if c == '\'' {
            // A char literal ('x', '\n', '\u{..}'); otherwise a lifetime or label.
            let end = if next == Some('\\') {
                (i + 2..n.min(i + 12)).find(|&j| cs[j] == '\'')
            } else if cs.get(i + 2) == Some(&'\'') {
                Some(i + 2)
            } else {
                None
            };
            match end {
                Some(e) => {
                    blank(&mut cs, i + 1, e);
                    i = e + 1;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    cs
}

/// The 1-based lines of `src` whose inner attribute enables a feature gate, with the attribute's source text.
pub fn feature_lines(src: &str) -> Vec<(usize, String)> {
    let cs = code_only(src);
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < cs.len() {
        if cs[i] != '#' || cs[i + 1] != '!' {
            i += 1;
            continue;
        }
        let mut j = i + 2;
        while j < cs.len() && cs[j].is_whitespace() {
            j += 1;
        }
        if cs.get(j) != Some(&'[') {
            i += 1;
            continue;
        }
        let (mut k, mut depth) = (j, 0usize);
        while k < cs.len() {
            match cs[k] {
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            k += 1;
        }
        let attr: String = cs[j..k.min(cs.len())].iter().collect();
        if enables_feature(&attr) {
            let line = cs[..i].iter().filter(|c| **c == '\n').count() + 1;
            out.push((
                line,
                lines.get(line - 1).map_or("", |l| l.trim()).to_owned(),
            ));
        }
        i = k.max(i + 1);
    }
    out
}

/// Whether the attribute text holds the identifier `feature` followed by `(` (not `feature = "..."`).
fn enables_feature(attr: &str) -> bool {
    let b = attr.as_bytes();
    let ident = |c: u8| c == b'_' || c.is_ascii_alphanumeric();
    attr.match_indices("feature").any(|(at, w)| {
        let before = at.checked_sub(1).map(|p| b[p]);
        let rest = attr[at + w.len()..].trim_start();
        before.is_none_or(|c| !ident(c)) && rest.starts_with('(')
    })
}

/// Whether a package is a forestry crate for P-5 and P-11.
pub fn is_forestry(name: &str) -> bool {
    name.starts_with("fforest-") || name == "xtask"
}

/// The `.rs` files of the package whose manifest directory is `dir`, sorted.
pub fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = fs::read_dir(&d) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() {
                let fixtures = name == "fixtures" && d.file_name().is_some_and(|n| n == "tests");
                if name == "target"
                    || name.starts_with('.')
                    || fixtures
                    || p.join("Cargo.toml").is_file()
                {
                    continue;
                }
                stack.push(p);
            } else if ft.is_file() && name.ends_with(".rs") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Scan the forestry packages `(name, manifest dir)`; paths are reported relative to `root`.
pub fn scan(root: &Path, packages: &[(String, PathBuf)]) -> (usize, Vec<Hit>) {
    let mut files = 0;
    let mut hits = Vec::new();
    for (_, dir) in packages.iter().filter(|(n, _)| is_forestry(n)) {
        for f in rust_files(dir) {
            files += 1;
            let Ok(src) = fs::read_to_string(&f) else {
                continue;
            };
            let rel = f
                .strip_prefix(root)
                .unwrap_or(&f)
                .to_string_lossy()
                .replace('\\', "/");
            for (line, text) in feature_lines(&src) {
                hits.push(Hit {
                    file: rel.clone(),
                    line,
                    text,
                });
            }
        }
    }
    (files, hits)
}

/// The packages of every workspace in the tree at `root` (cargo metadata, as `check-layers` reads them).
pub fn packages(root: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let pkgs = layers::packages(root).map_err(|e| e.to_string())?;
    Ok(pkgs
        .into_iter()
        .map(|p| {
            let dir = root
                .join(&p.manifest)
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| root.to_path_buf());
            (p.name, dir)
        })
        .collect())
}

/// The P-8 JSON report.
pub fn json_report(packages: usize, files: usize, hits: &[Hit]) -> Vec<u8> {
    use std::collections::BTreeMap;
    let s = |x: &str| p8::Value::Str(x.to_owned());
    let findings = hits
        .iter()
        .map(|h| {
            p8::Value::Object(BTreeMap::from([
                ("code".to_owned(), p8::Value::Int(i128::from(REFUSAL_CODE))),
                ("file".to_owned(), s(&h.file)),
                ("line".to_owned(), p8::Value::Int(h.line as i128)),
                ("text".to_owned(), s(&h.text)),
            ]))
        })
        .collect();
    let v = p8::Value::Object(BTreeMap::from([
        ("check".to_owned(), s("check-features")),
        (
            "status".to_owned(),
            s(if hits.is_empty() { "ok" } else { "refused" }),
        ),
        ("packages".to_owned(), p8::Value::Int(packages as i128)),
        ("files".to_owned(), p8::Value::Int(files as i128)),
        ("findings".to_owned(), p8::Value::Array(findings)),
    ]));
    p8::encode(&v).unwrap_or_default()
}

/// `xtask check-features [--root DIR] [--json]`: 0 clean, 8 on any 517, 5 when the packages cannot be listed.
pub fn check_command(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let mut json = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (a.as_str(), it.as_slice().first()) {
            ("--json", _) => json = true,
            ("--root", Some(v)) => {
                root = PathBuf::from(v);
                it.next();
            }
            _ => {
                eprintln!("usage: xtask check-features [--root DIR] [--json]");
                return 2;
            }
        }
    }
    let pkgs = match packages(&root) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("check-features: {e}");
            return 5;
        }
    };
    let forestry = pkgs.iter().filter(|(n, _)| is_forestry(n)).count();
    let (files, hits) = scan(&root, &pkgs);
    if json {
        println!(
            "{}",
            String::from_utf8_lossy(&json_report(forestry, files, &hits))
        );
    } else {
        let status = if hits.is_empty() {
            "ok".to_owned()
        } else {
            format!("{} refusals", hits.len())
        };
        println!(
            "check-features: {status}: {forestry} forestry packages, {files} .rs files, {} #![feature] gates",
            hits.len()
        );
    }
    for h in &hits {
        eprintln!("check-features: {h}");
    }
    if hits.is_empty() { 0 } else { EXIT_CODE }
}

#[cfg(test)]
mod tests;
