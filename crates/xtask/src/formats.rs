//! §30.6 P-4 `xtask check-formats` (BD-016, layer T): persisted formats hold zero sibling types.
//!
//! A persisted-format type is any `struct`, `enum` or `type` alias whose doc comment (`///` lines or `#[doc = "…"]`
//! between the previous item and its keyword) names an FMT id (`FMT-<WORD>(-<WORD>)*-<N>`). It and every type its
//! fields reach (through generics, `Option`, `Vec`, tuples, maps, arrays and nested structs/enums of any configured
//! workspace) must name no asupersync, FrankenSim (`fs-*`), fsqlite, fastmcp or FA type, else FFOREST-REF-520
//! SiblingTypeInFormat (exit 8), naming the format type, the field path and the sibling type (B3D-WP-00-18; 520 is
//! the only P-4 check, B3D-WP-00F-5, B3D-WP-00-47, B3D-LEAD-21a).
//!
//! Names resolve through the file's `use` declarations (renames and groups included), then the workspace's own type
//! names (same file, same crate, then any crate); a name a sibling crate's glob import could supply counts as that
//! sibling's type. Types made by macros are not seen.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

use crate::crossings::{self, Workspace};
use crate::layers::{self, Tok, Token};

pub const FORMAT_REFUSAL: &str = "FFOREST-REF-520 SiblingTypeInFormat";
pub const EXIT: u8 = 8;
pub const LOAD_EXIT: u8 = 5;

/// Sibling crates by extern-name pattern (`name` or a `name_*` family) and family.
pub const SIBLINGS: [(&str, &str); 9] = [
    ("asupersync", "asupersync"),
    ("asupersync_*", "asupersync"),
    ("fs_*", "FrankenSim"),
    ("fsqlite", "fsqlite"),
    ("fsqlite_*", "fsqlite"),
    ("fastmcp", "fastmcp"),
    ("fastmcp_*", "fastmcp"),
    ("fa", "FA"),
    ("fa_*", "FA"),
];

/// The sibling family a path's root names, if any.
pub fn sibling(root: &str) -> Option<&'static str> {
    SIBLINGS.iter().find_map(|(pat, fam)| {
        let hit = match pat.strip_suffix('*') {
            Some(prefix) => root.len() > prefix.len() && root.starts_with(prefix),
            None => root == *pat,
        };
        hit.then_some(*fam)
    })
}

/// The first FMT id `doc` names.
pub fn fmt_id(doc: &str) -> Option<String> {
    let mut rest = doc;
    while let Some(i) = rest.find("FMT-") {
        let run: String = rest[i..]
            .chars()
            .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '-')
            .collect();
        let id = run.trim_end_matches('-');
        let parts: Vec<&str> = id.split('-').collect();
        let ok = parts.len() >= 3
            && parts.iter().all(|p| !p.is_empty())
            && parts
                .last()
                .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()));
        if ok {
            return Some(id.to_owned());
        }
        rest = &rest[i + 4..];
    }
    None
}

/// One type definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeDef {
    pub name: String,
    pub krate: String,
    pub file: String,
    pub line: usize,
    /// The FMT id its doc comment names: a persisted-format type.
    pub fmt: Option<String>,
    pub generics: Vec<String>,
    /// (field label, the type paths written in it).
    pub fields: Vec<(String, Vec<Vec<String>>)>,
}

/// A file's `use` bindings (bound name → path) and the roots of its glob imports.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Uses {
    pub binds: BTreeMap<String, Vec<String>>,
    pub globs: Vec<Vec<String>>,
}

fn doc_lines(src: &str) -> BTreeMap<usize, String> {
    src.lines()
        .enumerate()
        .filter_map(|(i, l)| {
            let t = l.trim_start();
            (t.starts_with("///") && !t.starts_with("////"))
                .then(|| (i + 1, t.trim_start_matches('/').to_owned()))
        })
        .collect()
}

fn punct(toks: &[Token], i: usize, c: char) -> bool {
    layers::tok(toks, i) == Some(&Tok::Punct(c))
}

/// The index after the group opened at `i` (`(`, `[`, `{` or `<`).
fn close(toks: &[Token], i: usize) -> usize {
    let (open, shut) = match layers::tok(toks, i) {
        Some(Tok::Punct('(')) => ('(', ')'),
        Some(Tok::Punct('[')) => ('[', ']'),
        Some(Tok::Punct('{')) => ('{', '}'),
        Some(Tok::Punct('<')) => ('<', '>'),
        _ => return i + 1,
    };
    let mut depth = 0usize;
    let mut j = i;
    while j < toks.len() {
        if punct(toks, j, open) {
            depth += 1;
        } else if punct(toks, j, shut) && !(shut == '>' && j > 0 && punct(toks, j - 1, '-')) {
            depth -= 1;
            if depth == 0 {
                return j + 1;
            }
        }
        j += 1;
    }
    toks.len()
}

const NOT_TYPES: [&str; 14] = [
    "dyn", "impl", "mut", "const", "fn", "for", "unsafe", "extern", "where", "as", "pub", "in",
    "Self", "_",
];

/// The type paths written in `toks[from..to]`.
fn type_paths(toks: &[Token], from: usize, to: usize) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let mut i = from;
    while i < to {
        match layers::tok(toks, i) {
            Some(Tok::Ident(s)) if NOT_TYPES.contains(&s.as_str()) => i += 1,
            Some(Tok::Ident(_) | Tok::Sep)
                if i == from || layers::tok(toks, i - 1) != Some(&Tok::Sep) =>
            {
                let (segs, j) = layers::path_at(toks, i);
                let segs: Vec<String> = segs.into_iter().filter(|s| s != "::").collect();
                if !segs.is_empty() {
                    out.push(segs);
                }
                i = j.max(i + 1);
            }
            _ => i += 1,
        }
    }
    out
}

/// Split `toks[from..to]` at top-level commas.
fn split_commas(toks: &[Token], from: usize, to: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let (mut start, mut i) = (from, from);
    while i < to {
        if matches!(
            layers::tok(toks, i),
            Some(Tok::Punct('(' | '[' | '{' | '<'))
        ) {
            i = close(toks, i).min(to);
        } else if punct(toks, i, ',') {
            out.push((start, i));
            i += 1;
            start = i;
        } else {
            i += 1;
        }
    }
    if start < to {
        out.push((start, to));
    }
    out
}

/// Skip attributes and a visibility at `i`.
fn skip_attrs_vis(toks: &[Token], mut i: usize, end: usize) -> usize {
    loop {
        if punct(toks, i, '#') && punct(toks, i + 1, '[') {
            i = close(toks, i + 1);
        } else if layers::is_ident(layers::tok(toks, i), "pub") {
            i += 1;
            if punct(toks, i, '(') {
                i = close(toks, i);
            }
        } else {
            return i.min(end);
        }
    }
}

/// `name: Type` fields of a `{ … }` body.
fn named_fields(toks: &[Token], open: usize, prefix: &str) -> Vec<(String, Vec<Vec<String>>)> {
    let end = close(toks, open) - 1;
    split_commas(toks, open + 1, end)
        .into_iter()
        .filter_map(|(a, b)| {
            let a = skip_attrs_vis(toks, a, b);
            match (layers::tok(toks, a), punct(toks, a + 1, ':')) {
                (Some(Tok::Ident(name)), true) => {
                    Some((format!("{prefix}{name}"), type_paths(toks, a + 2, b)))
                }
                _ => None,
            }
        })
        .collect()
}

/// `( Type, … )` fields.
fn tuple_fields(toks: &[Token], open: usize, prefix: &str) -> Vec<(String, Vec<Vec<String>>)> {
    let end = close(toks, open) - 1;
    split_commas(toks, open + 1, end)
        .into_iter()
        .enumerate()
        .map(|(n, (a, b))| {
            let a = skip_attrs_vis(toks, a, b);
            (format!("{prefix}{n}"), type_paths(toks, a, b))
        })
        .collect()
}

/// Generic parameter names of a `<…>` list at `open`.
fn generics(toks: &[Token], open: usize) -> (Vec<String>, usize) {
    if !punct(toks, open, '<') {
        return (Vec::new(), open);
    }
    let end = close(toks, open);
    let names = split_commas(toks, open + 1, end - 1)
        .into_iter()
        .filter_map(|(a, _)| {
            let a = if layers::is_ident(layers::tok(toks, a), "const") {
                a + 1
            } else {
                a
            };
            match layers::tok(toks, a) {
                Some(Tok::Ident(n)) => Some(n.clone()),
                _ => None,
            }
        })
        .collect();
    (names, end)
}

/// The type definitions and `use` bindings of one source file of crate `krate`.
pub fn parse_types(krate: &str, file: &str, src: &str) -> (Vec<TypeDef>, Uses) {
    let toks = layers::lex(src);
    let docs = doc_lines(src);
    let mut uses = Uses::default();
    let mut defs = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let keyword = match layers::tok(&toks, i) {
            Some(Tok::Ident(k))
                if ["struct", "enum", "type", "union", "use"].contains(&k.as_str()) =>
            {
                k.clone()
            }
            _ => {
                i += 1;
                continue;
            }
        };
        if keyword == "use" {
            let mut list = Vec::new();
            let mut j = i + 1;
            layers::use_tree(&toks, &mut j, &[], false, &mut list);
            for u in list {
                let segs: Vec<String> = u.segs.into_iter().filter(|s| s != "::").collect();
                if u.glob {
                    uses.globs.push(segs);
                } else if let Some(b) = u.bind {
                    uses.binds.insert(b, segs);
                }
            }
            i = j.max(i + 1);
            continue;
        }
        let Some(Tok::Ident(name)) = layers::tok(&toks, i + 1).cloned() else {
            i += 1;
            continue;
        };
        // The doc comment: `///` lines after the previous item's last token, and `#[doc = "…"]` attributes.
        let mut start = i;
        let mut doc = String::new();
        loop {
            if start > 0 && layers::is_ident(layers::tok(&toks, start - 1), "pub") {
                start -= 1;
            } else if start > 0 && punct(&toks, start - 1, ')') {
                let mut k = start - 1;
                while k > 0 && !punct(&toks, k, '(') {
                    k -= 1;
                }
                if k > 0 && layers::is_ident(layers::tok(&toks, k - 1), "pub") {
                    start = k - 1;
                } else {
                    break;
                }
            } else if start > 0 && punct(&toks, start - 1, ']') {
                let mut k = start - 1;
                let mut depth = 0usize;
                loop {
                    if punct(&toks, k, ']') {
                        depth += 1;
                    } else if punct(&toks, k, '[') {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    if k == 0 {
                        break;
                    }
                    k -= 1;
                }
                if k == 0 || !punct(&toks, k - 1, '#') {
                    break;
                }
                if layers::is_ident(layers::tok(&toks, k + 1), "doc")
                    && let Some(Tok::Str(s)) = layers::tok(&toks, k + 3)
                {
                    doc.push_str(s);
                    doc.push('\n');
                }
                start = k - 1;
            } else {
                break;
            }
        }
        let after = if start == 0 { 0 } else { toks[start - 1].line };
        let item_line = toks[i].line;
        for (_, text) in docs.range(after.max(1)..=item_line) {
            doc.push_str(text);
            doc.push('\n');
        }
        let (generics, mut j) = generics(&toks, i + 2);
        if layers::is_ident(layers::tok(&toks, j), "where") {
            while j < toks.len()
                && !matches!(
                    layers::tok(&toks, j),
                    Some(Tok::Punct('{' | ';' | '(' | '='))
                )
            {
                j += 1;
            }
        }
        let fields = match (keyword.as_str(), layers::tok(&toks, j)) {
            ("type", Some(Tok::Punct('='))) => {
                let mut e = j + 1;
                while e < toks.len() && !punct(&toks, e, ';') {
                    e = if matches!(
                        layers::tok(&toks, e),
                        Some(Tok::Punct('(' | '[' | '{' | '<'))
                    ) {
                        close(&toks, e)
                    } else {
                        e + 1
                    };
                }
                let f = vec![("=".to_owned(), type_paths(&toks, j + 1, e.min(toks.len())))];
                j = e;
                f
            }
            ("struct" | "union", Some(Tok::Punct('{'))) => {
                let f = named_fields(&toks, j, "");
                j = close(&toks, j);
                f
            }
            ("struct", Some(Tok::Punct('('))) => {
                let f = tuple_fields(&toks, j, "");
                j = close(&toks, j);
                f
            }
            ("enum", Some(Tok::Punct('{'))) => {
                let end = close(&toks, j) - 1;
                let mut f = Vec::new();
                for (a, b) in split_commas(&toks, j + 1, end) {
                    let a = skip_attrs_vis(&toks, a, b);
                    let Some(Tok::Ident(v)) = layers::tok(&toks, a) else {
                        continue;
                    };
                    let prefix = format!("{v}.");
                    match layers::tok(&toks, a + 1) {
                        Some(Tok::Punct('(')) if a + 1 < b => {
                            f.extend(tuple_fields(&toks, a + 1, &prefix))
                        }
                        Some(Tok::Punct('{')) if a + 1 < b => {
                            f.extend(named_fields(&toks, a + 1, &prefix))
                        }
                        _ => {}
                    }
                }
                j = end + 1;
                f
            }
            _ => {
                i += 2;
                continue;
            }
        };
        defs.push(TypeDef {
            name,
            krate: krate.to_owned(),
            file: file.to_owned(),
            line: item_line,
            fmt: fmt_id(&doc),
            generics,
            fields,
        });
        i = j.max(i + 2);
    }
    (defs, uses)
}

/// All types and per-file uses of the loaded workspaces.
pub struct Index {
    pub defs: Vec<TypeDef>,
    pub uses: BTreeMap<String, Uses>,
    /// Extern names of workspace crates → crate name.
    pub crates: BTreeMap<String, String>,
}

pub fn index(workspaces: &[Workspace]) -> Index {
    let mut defs = Vec::new();
    let mut uses = BTreeMap::new();
    let mut crates = BTreeMap::new();
    for m in workspaces.iter().flat_map(|w| &w.members) {
        crates.insert(m.name.replace('-', "_"), m.name.clone());
        for (file, text) in &m.sources {
            let (d, u) = parse_types(&m.name, file, text);
            defs.extend(d);
            uses.insert(file.clone(), u);
        }
    }
    Index { defs, uses, crates }
}

enum Resolved {
    Sibling(String, &'static str),
    Local(usize),
    Outside,
}

impl Index {
    fn find(&self, name: &str, from: &TypeDef, krate: Option<&str>) -> Option<usize> {
        let named: Vec<usize> = (0..self.defs.len())
            .filter(|&k| self.defs[k].name == name)
            .collect();
        let pick = |f: &dyn Fn(&TypeDef) -> bool| named.iter().copied().find(|&k| f(&self.defs[k]));
        match krate {
            Some(c) => pick(&|d| d.krate == c),
            None => pick(&|d| d.file == from.file)
                .or_else(|| pick(&|d| d.krate == from.krate))
                .or_else(|| named.first().copied()),
        }
    }

    fn resolve(&self, path: &[String], from: &TypeDef) -> Resolved {
        let uses = self.uses.get(&from.file);
        let mut segs = path.to_vec();
        if let Some(full) = uses.and_then(|u| u.binds.get(&segs[0])) {
            segs.splice(0..1, full.iter().cloned());
        }
        let shown = segs.join("::");
        if let Some(fam) = sibling(&segs[0]) {
            return Resolved::Sibling(shown, fam);
        }
        let last = segs.last().cloned().unwrap_or_default();
        if segs.len() == 1 {
            if from.generics.contains(&last) {
                return Resolved::Outside;
            }
            if let Some(k) = self.find(&last, from, None) {
                return Resolved::Local(k);
            }
            if let Some((root, fam)) = uses
                .into_iter()
                .flat_map(|u| &u.globs)
                .find_map(|g| g.first().and_then(|r| sibling(r).map(|f| (r, f))))
                && last.chars().next().is_some_and(char::is_uppercase)
            {
                return Resolved::Sibling(format!("{root}::*::{last}"), fam);
            }
            return Resolved::Outside;
        }
        match segs[0].as_str() {
            "crate" | "self" | "super" => self
                .find(&last, from, Some(&from.krate))
                .map_or(Resolved::Outside, Resolved::Local),
            root => match self.crates.get(root) {
                Some(c) => self
                    .find(&last, from, Some(c))
                    .map_or(Resolved::Outside, Resolved::Local),
                None => Resolved::Outside,
            },
        }
    }
}

/// A 520 finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub format: String,
    pub message: String,
}

impl Finding {
    pub fn line(&self) -> String {
        format!("{FORMAT_REFUSAL}: {}", self.message)
    }
}

/// The 520 findings: per format type, each sibling type its fields reach.
pub fn evaluate(ix: &Index) -> (usize, Vec<Finding>) {
    let mut out = BTreeSet::new();
    let roots: Vec<usize> = (0..ix.defs.len())
        .filter(|&k| ix.defs[k].fmt.is_some())
        .collect();
    for &r in &roots {
        let root = &ix.defs[r];
        let fmt = root.fmt.clone().unwrap_or_default();
        let mut seen = BTreeSet::from([r]);
        let mut queue = VecDeque::from([(r, root.name.clone())]);
        while let Some((k, trail)) = queue.pop_front() {
            let def = &ix.defs[k];
            for (label, paths) in &def.fields {
                let here = if label == "=" {
                    trail.clone()
                } else {
                    format!("{trail}.{label}")
                };
                for p in paths {
                    match ix.resolve(p, def) {
                        Resolved::Sibling(shown, fam) => {
                            out.insert(Finding {
                                format: root.name.clone(),
                                message: format!(
                                    "{fmt} format type `{}` ({}:{}) reaches {fam} type `{shown}` at `{here}` ({}:{}); \
                                     define the type in an S0/K crate",
                                    root.name, root.file, root.line, def.file, def.line
                                ),
                            });
                        }
                        Resolved::Local(n) => {
                            if seen.insert(n) {
                                queue.push_back((n, format!("{here} -> {}", ix.defs[n].name)));
                            }
                        }
                        Resolved::Outside => {}
                    }
                }
            }
        }
    }
    (roots.len(), out.into_iter().collect())
}

/// Legacy unregistered `FFOREST-SUPPLIED-*` digest domains frozen at M0 (`ff-czrf`).
/// Existing domains may shrink/retire as owning B3 `FMT-*` codecs replace them;
/// adding any new unregistered `FFOREST-SUPPLIED-*` literal in product crates
/// fails `check-formats` with exit 8.
pub const LEGACY_SUPPLIED_DOMAINS: &[&str] = &[
    "FFOREST-SUPPLIED-BASKET-1/inputs",
    "FFOREST-SUPPLIED-DEGRADE-RULE-1",
    "FFOREST-SUPPLIED-ENV-1/action",
    "FFOREST-SUPPLIED-ENV-1/binding",
    "FFOREST-SUPPLIED-ENV-1/checkpoint",
    "FFOREST-SUPPLIED-ENV-1/plant-by",
    "FFOREST-SUPPLIED-ENV-1/seed",
    "FFOREST-SUPPLIED-ENV-1/state",
    "FFOREST-SUPPLIED-ENV-1/step",
    "FFOREST-SUPPLIED-ENV-1/trace",
    "FFOREST-SUPPLIED-GROWTH-POSTERIOR-1",
    "FFOREST-SUPPLIED-GROWTH-PREDICTION-1",
    "FFOREST-SUPPLIED-GROWTH-SCORE-1",
    "FFOREST-SUPPLIED-HARVEST-PROFILE-1",
    "FFOREST-SUPPLIED-LOG-FACTS-1",
    "FFOREST-SUPPLIED-OPERATING-CASH-1/action-expense",
    "FFOREST-SUPPLIED-OPERATING-CASH-1/carry-expense",
    "FFOREST-SUPPLIED-OPERATING-CASH-1/endpoint",
    "FFOREST-SUPPLIED-OPERATING-CASH-1/expenses",
    "FFOREST-SUPPLIED-OPERATING-CASH-1/report",
    "FFOREST-SUPPLIED-POLICY-1",
    "FFOREST-SUPPLIED-POLICY-1/decision",
    "FFOREST-SUPPLIED-POLICY-1/state",
    "FFOREST-SUPPLIED-POLICY-PROBE/observation",
    "FFOREST-SUPPLIED-PRICE-PATH-2",
    "FFOREST-SUPPLIED-PRICE-PROCESS-1",
    "FFOREST-SUPPLIED-PRODUCT-1",
    "FFOREST-SUPPLIED-PRODUCT-REGISTRY-1",
];

/// Scan product crate sources for unregistered `FFOREST-SUPPLIED-*` string literals
/// outside [`LEGACY_SUPPLIED_DOMAINS`] (strict non-growth ratchet, `ff-czrf`).
pub fn check_supplied_domains(workspaces: &[Workspace]) -> Vec<String> {
    let mut violations = BTreeSet::new();
    for m in workspaces.iter().flat_map(|w| &w.members) {
        if m.name == "xtask" {
            continue;
        }
        for (file, text) in &m.sources {
            for (idx, line) in text.lines().enumerate() {
                let mut rest = line;
                while let Some(pos) = rest.find("\"FFOREST-SUPPLIED-") {
                    let after_open = &rest[pos + 1..];
                    let end = after_open
                        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '/')))
                        .unwrap_or(after_open.len());
                    let domain = &after_open[..end];
                    if !domain.is_empty() && LEGACY_SUPPLIED_DOMAINS.binary_search(&domain).is_err()
                    {
                        violations.insert(format!(
                            "unregistered supplied domain `{domain}` at {file}:{}: \
                             use a registered FMT-* codec instead of adding a new FFOREST-SUPPLIED-* domain",
                            idx + 1
                        ));
                    }
                    rest = &after_open[end..];
                }
            }
        }
    }
    violations.into_iter().collect()
}

/// `check-formats` over the tree at `root`: (exit code, stdout lines).
pub fn run(root: &Path) -> (u8, Vec<String>) {
    let workspaces = match crossings::load_workspaces(root) {
        Ok(w) => w,
        Err(e) => return (LOAD_EXIT, vec![format!("check-formats: {e}")]),
    };
    let ix = index(&workspaces);
    let (formats, findings) = evaluate(&ix);
    let supplied_violations = check_supplied_domains(&workspaces);
    let mut lines: Vec<String> = findings.iter().map(Finding::line).collect();
    lines.extend(supplied_violations.iter().cloned());
    let total = findings.len() + supplied_violations.len();
    let verdict = if total == 0 { "ok" } else { "refused" };
    lines.push(format!(
        "check-formats: {verdict}: {} types, {formats} persisted-format types, {} findings",
        ix.defs.len(),
        total
    ));
    (if total == 0 { 0 } else { EXIT }, lines)
}

/// `xtask check-formats [--root DIR]`: 0 clean, 8 on any 520, 5 unreadable, 2 usage.
pub fn check_command(args: &[String]) -> u8 {
    let root = match args {
        [] => PathBuf::from("."),
        [flag, dir] if flag == "--root" => PathBuf::from(dir),
        _ => {
            eprintln!("usage: xtask check-formats [--root DIR]");
            return 2;
        }
    };
    let (code, lines) = run(&root);
    for l in &lines {
        println!("{l}");
    }
    code
}

#[cfg(test)]
mod tests;
