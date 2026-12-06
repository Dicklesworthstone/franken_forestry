//! §30.5 INV-SUB-1 `xtask check-crossings` and FMT-CROSS-1 `registries/crossings.toml` (BD-016, layer T).
//!
//! Static checks over every configured workspace (§30.8 closures with a `Cargo.toml` under their root: main and
//! ingest at M0), read with `cargo metadata --format-version 1 --no-deps --offline --locked`, its `Cargo.lock` and the
//! `.rs` files under each member. FFOREST-REF-522 ClosureCrossing (exit 8) for:
//! - a main crate with a Cargo edge (normal, dev or build; under any `[target.*]` table) to an ingest, worker-fsim or
//!   mcp crate, named as a member of that closure's workspace or reached by a path under its root;
//! - a package in main's `Cargo.lock` that §30.5 bars from main (FrankenSim `fs-*`, fsqlite, fastmcp, external geo
//!   crates, PROJ/GDAL/PDAL FFI) and that FF-AS-00's `crates` set does not cover;
//! - a path dependency of an ingest, worker-fsim or mcp crate that leaves its closure's root for anything but
//!   `fforest-core`, `fforest-claim` or `fforest-landbase` (in particular `fforest-ledger` or `fforest-runtime`);
//! - an INV-CX-4 never-named path in source (`franken_kernel::Cx`, `fs_exec::Cx`, `fsqlite_types::cx::Cx`,
//!   `franken_evidence`, `franken_decision`), in a `use` tree or a qualified path; comments and literals are skipped;
//! - a crossings.toml defect: outside the §30.6 subset or FMT-CROSS-1's keys, an unknown ClosureId in `from`/`to`, a
//!   `formats` entry that is neither an App. H.2 FMT id nor an FF-* stack row (FMT-STACK-1 rows and the withheld ones),
//!   or a duplicate (crossing, from, to).
//!
//! FFOREST-REF-563 FaLinkRefused (exit 8) for a package `fa` or `fa-*`, or one sourced from the FA repository (§30.6
//! Repo `FA`), in any forestry `Cargo.lock` (GATE-FA-02); FA packages are 563, not 522 (§30.9). Findings print to
//! stdout, sorted; an unreadable input exits 5. The by-digest exchange checks (G-XCHG: 218, 518, 330, unlisted-format
//! 522) are BD-117's (B3D-WP-00-18).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::allowlist::ClosureId;
use crate::deny::{self, LockPackage};
use crate::layers::{self, DepKind, Tok, Token};
use crate::toml::{self, Value};
use crate::{artifacts, p8, pins, registries, stack};

pub const CROSSINGS: &str = "registries/crossings.toml";
pub const CROSSING_REFUSAL: &str = "FFOREST-REF-522 ClosureCrossing";
pub const FA_REFUSAL: &str = "FFOREST-REF-563 FaLinkRefused";
pub const EXIT: u8 = 8;
pub const LOAD_EXIT: u8 = 5;
/// §30.6's Repo cell of FF-FA-00.
pub const FA_REPO: &str = "FA";
/// The asupersync-free S0/K0 crates ingest, worker-fsim and mcp may reach by path (§30.5, §31.5).
pub const S0_K0: [&str; 3] = ["fforest-core", "fforest-claim", "fforest-landbase"];
/// Closures a main crate may not depend on (§30.5).
pub const SEALED: [ClosureId; 3] = [ClosureId::Ingest, ClosureId::WorkerFsim, ClosureId::Mcp];
/// INV-CX-4 (§30.8): paths that are never named, as segment prefixes.
pub const NEVER_NAMED: [&[&str]; 5] = [
    &["franken_kernel", "Cx"],
    &["fs_exec", "Cx"],
    &["fsqlite_types", "cx", "Cx"],
    &["franken_evidence"],
    &["franken_decision"],
];
/// §30.5 "Never in main", as (Cargo.lock name pattern, family). The geo and FFI names are this bead's reading of
/// "external geo crates (UA-SUITE-2), or PROJ/GDAL/PDAL FFI"; FA is 563 (`is_fa`).
pub const BANNED_IN_MAIN: &[(&str, &str)] = &[
    ("fs-*", "FrankenSim"),
    ("fsqlite", "fsqlite"),
    ("fsqlite-*", "fsqlite"),
    ("fastmcp", "fastmcp"),
    ("fastmcp-*", "fastmcp"),
    ("geo", "external geo (UA-SUITE-2)"),
    ("geo-*", "external geo (UA-SUITE-2)"),
    ("geos", "external geo (UA-SUITE-2)"),
    ("geos-*", "external geo (UA-SUITE-2)"),
    ("geozero", "external geo (UA-SUITE-2)"),
    ("geojson", "external geo (UA-SUITE-2)"),
    ("geodesy", "external geo (UA-SUITE-2)"),
    ("proj4rs", "external geo (UA-SUITE-2)"),
    ("shapefile", "external geo (UA-SUITE-2)"),
    ("wkt", "external geo (UA-SUITE-2)"),
    ("wkb", "external geo (UA-SUITE-2)"),
    ("proj", "PROJ FFI"),
    ("proj-*", "PROJ FFI"),
    ("gdal", "GDAL FFI"),
    ("gdal-*", "GDAL FFI"),
    ("pdal", "PDAL FFI"),
    ("pdal-*", "PDAL FFI"),
];

/// A finding: 522 or 563, both exit 8.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub code: u16,
    pub message: String,
}

impl Finding {
    fn crossing(message: impl Into<String>) -> Finding {
        Finding {
            code: 522,
            message: message.into(),
        }
    }

    pub fn line(&self) -> String {
        let name = if self.code == 563 {
            FA_REFUSAL
        } else {
            CROSSING_REFUSAL
        };
        format!("{name}: {}", self.message)
    }
}

fn closure_name(c: ClosureId) -> &'static str {
    match c {
        ClosureId::Main => "main",
        ClosureId::Ingest => "ingest",
        ClosureId::WorkerFsim => "worker-fsim",
        ClosureId::Mcp => "mcp",
        ClosureId::ExternalFa => "FA",
        ClosureId::Experimental => "experimental",
    }
}

// ------------------------------------------------------------------------------------------------ FMT-CROSS-1

/// One `[[crossing]]` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crossing {
    pub crossing: String,
    pub from: ClosureId,
    pub to: ClosureId,
    pub formats: Vec<String>,
    pub owner: String,
}

const CROSSING_KEYS: [&str; 5] = ["crossing", "from", "to", "formats", "owner"];

fn closure_list() -> String {
    ClosureId::ALL
        .iter()
        .map(|c| c.name())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Decode FMT-CROSS-1. `known` says whether a `formats` entry is a registered FMT id or FF-* stack row. Rows that
/// decode are returned with every defect found (each a 522).
pub fn parse_crossings(
    bytes: &[u8],
    known: &dyn Fn(&str) -> bool,
) -> (Vec<Crossing>, Vec<Finding>) {
    let mut rows = Vec::new();
    let mut defects = Vec::new();
    let doc = match toml::parse(CROSSINGS, bytes) {
        Ok(d) => d,
        Err(v) => {
            // One code per line: the subset violation's own 527 prefix is dropped; a malformed registry is 522.
            let text = v.to_string();
            let text = match text.split_once(": ") {
                Some((code, rest)) if code.starts_with("FFOREST-REF-") => rest.to_owned(),
                _ => text,
            };
            return (
                rows,
                vec![Finding::crossing(format!(
                    "{text} (outside the §30.6 subset)"
                ))],
            );
        }
    };
    for (k, _) in doc.root.entries.iter().filter(|(k, _)| k != "crossing") {
        defects.push(Finding::crossing(format!(
            "{CROSSINGS}: unexpected key `{k}` (FMT-CROSS-1 is [[crossing]] rows)"
        )));
    }
    let items: &[Value] = match doc.root.get("crossing") {
        None => &[],
        Some(Value::Array(items)) => items,
        Some(_) => {
            defects.push(Finding::crossing(format!(
                "{CROSSINGS}: `crossing` must be [[crossing]] tables"
            )));
            &[]
        }
    };
    let mut seen = BTreeSet::new();
    for (i, item) in items.iter().enumerate() {
        let at = format!("{CROSSINGS}: crossing[{i}]");
        let Value::Table(t) = item else {
            defects.push(Finding::crossing(format!("{at} is not a table")));
            continue;
        };
        let mut bad = Vec::new();
        for (k, _) in t.entries.iter() {
            if !CROSSING_KEYS.contains(&k.as_str()) {
                bad.push(format!("{at}: unexpected key `{k}`"));
            }
        }
        let text = |key: &str, bad: &mut Vec<String>| match t.get(key) {
            Some(Value::Str(s)) if !s.is_empty() => s.clone(),
            Some(Value::Str(_)) => {
                bad.push(format!("{at}: `{key}` is empty"));
                String::new()
            }
            Some(v) => {
                bad.push(format!("{at}: `{key}` must be a string, found {v:?}"));
                String::new()
            }
            None => {
                bad.push(format!("{at}: `{key}` is missing"));
                String::new()
            }
        };
        let crossing = text("crossing", &mut bad);
        let owner = text("owner", &mut bad);
        let closure = |key: &str, bad: &mut Vec<String>| {
            let s = text(key, bad);
            let c = ClosureId::parse(&s);
            if c.is_none() && !s.is_empty() {
                bad.push(format!(
                    "{at}: unknown ClosureId `{s}` in `{key}` (one of {})",
                    closure_list()
                ));
            }
            c
        };
        let from = closure("from", &mut bad);
        let to = closure("to", &mut bad);
        let mut formats = Vec::new();
        match t.get("formats") {
            Some(Value::Array(fs)) if !fs.is_empty() => {
                for f in fs {
                    match f {
                        Value::Str(s) if known(s) => formats.push(s.clone()),
                        Value::Str(s) => bad.push(format!(
                            "{at}: format `{s}` names no registered FMT id (App. H.2) or FF-* stack row"
                        )),
                        v => bad.push(format!("{at}: a `formats` entry must be a string, found {v:?}")),
                    }
                }
            }
            Some(Value::Array(_)) => bad.push(format!("{at}: `formats` is empty")),
            Some(v) => bad.push(format!(
                "{at}: `formats` must be an array of strings, found {v:?}"
            )),
            None => bad.push(format!("{at}: `formats` is missing")),
        }
        if let (Some(from), Some(to)) = (from, to)
            && !crossing.is_empty()
            && !seen.insert((crossing.clone(), from, to))
        {
            bad.push(format!(
                "{at}: duplicate row (`{crossing}`, {} → {})",
                from.name(),
                to.name()
            ));
        }
        match (from, to) {
            (Some(from), Some(to)) if bad.is_empty() => rows.push(Crossing {
                crossing,
                from,
                to,
                formats,
                owner,
            }),
            _ => defects.extend(bad.into_iter().map(Finding::crossing)),
        }
    }
    (rows, defects)
}

/// The ids a `formats` entry may name: App. H.2 FMT ids (the plan parts' registers) and FF-* stack rows (FMT-STACK-1
/// rows and the withheld ones).
pub fn known_formats(root: &Path) -> Result<BTreeSet<String>, String> {
    let parts = registries::load_parts(root).map_err(|e| e.to_string())?;
    let mut out = artifacts::catalogue(&parts).map_err(|e| e.message)?.fmt;
    out.extend(fforest_stack(root)?.foundations.into_iter().map(|r| r.id));
    out.extend(stack::WITHHELD.iter().map(|w| w.0.to_owned()));
    Ok(out)
}

fn fforest_stack(root: &Path) -> Result<stack::StackLock, String> {
    let bytes = fs::read(root.join(stack::LOCK)).map_err(|e| format!("{}: {e}", stack::LOCK))?;
    let doc = toml::parse(stack::LOCK, &bytes).map_err(|v| v.to_string())?;
    stack::decode(&doc).map_err(|e| format!("{} {}: {}", stack::LOCK, e.at, e.message))
}

// ------------------------------------------------------------------------------------------------ workspaces

/// A declared dependency of a workspace member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsDep {
    pub package: String,
    pub kind: DepKind,
    /// The `[target.<cfg>]` table it sits under, if any.
    pub target: Option<String>,
    /// Repository-relative directory of a path dependency.
    pub path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    /// Repository-relative package directory.
    pub dir: String,
    pub deps: Vec<WsDep>,
    /// (repository-relative path, text) of every `.rs` file under `dir` (nested packages excluded).
    pub sources: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub closure: ClosureId,
    pub members: Vec<Member>,
    pub lock: Vec<LockPackage>,
}

fn rel(root: &Path, abs: &str) -> String {
    let p = fs::canonicalize(abs).unwrap_or_else(|_| PathBuf::from(abs));
    p.strip_prefix(root).map_or_else(
        |_| abs.replace('\\', "/"),
        |r| r.to_string_lossy().replace('\\', "/"),
    )
}

/// `.rs` files under `dir` (repository-relative), skipping `target`, hidden directories and nested packages.
pub fn rust_files(root: &Path, dir: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_owned()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = fs::read_dir(root.join(&d)) else {
            continue;
        };
        let mut names: Vec<(String, bool)> = entries
            .flatten()
            .map(|e| {
                let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
                (e.file_name().to_string_lossy().into_owned(), is_dir)
            })
            .collect();
        names.sort();
        for (name, is_dir) in names {
            let path = if d.is_empty() {
                name.clone()
            } else {
                format!("{d}/{name}")
            };
            if is_dir {
                let nested = root.join(&path).join("Cargo.toml").is_file();
                if name != "target" && !name.starts_with('.') && !nested {
                    stack.push(path);
                }
            } else if name.ends_with(".rs") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// The workspace at a closure's root, if it has a `Cargo.toml`.
pub fn load_workspace(root: &Path, closure: ClosureId) -> Result<Option<Workspace>, String> {
    let Some(ws) = closure.root() else {
        return Ok(None);
    };
    let dir = root.join(ws);
    if !dir.join("Cargo.toml").is_file() {
        return Ok(None);
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = Command::new(cargo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
            "--locked",
        ])
        .current_dir(&dir)
        .output()
        .map_err(|e| format!("cargo metadata in `{}`: {e}", dir.display()))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata in `{}` failed: {}",
            dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let meta = p8::parse_lenient(&out.stdout).map_err(|e| format!("cargo metadata output: {e}"))?;
    let canon = fs::canonicalize(root).map_err(|e| format!("`{}`: {e}", root.display()))?;
    let s = |v: &p8::Value, k: &str| v.get(k).and_then(p8::Value::as_str).map(str::to_owned);
    let mut members = Vec::new();
    for p in meta
        .get("packages")
        .and_then(p8::Value::as_array)
        .unwrap_or(&[])
    {
        let name = s(p, "name").unwrap_or_default();
        let manifest = s(p, "manifest_path").unwrap_or_default();
        let pdir = rel(&canon, &manifest)
            .strip_suffix("Cargo.toml")
            .map(|d| d.trim_end_matches('/').to_owned())
            .unwrap_or_default();
        let mut deps = Vec::new();
        for d in p
            .get("dependencies")
            .and_then(p8::Value::as_array)
            .unwrap_or(&[])
        {
            deps.push(WsDep {
                package: s(d, "name").unwrap_or_default(),
                kind: match d.get("kind").and_then(p8::Value::as_str) {
                    Some("dev") => DepKind::Dev,
                    Some("build") => DepKind::Build,
                    _ => DepKind::Normal,
                },
                target: s(d, "target"),
                path: s(d, "path").map(|a| rel(&canon, &a)),
            });
        }
        let mut sources = Vec::new();
        for f in rust_files(&canon, &pdir) {
            let text = fs::read_to_string(canon.join(&f)).map_err(|e| format!("{f}: {e}"))?;
            sources.push((f, text));
        }
        members.push(Member {
            name,
            dir: pdir,
            deps,
            sources,
        });
    }
    members.sort_by(|a, b| a.dir.cmp(&b.dir));
    let lock_rel = lock_path(closure);
    let bytes = fs::read(root.join(&lock_rel)).map_err(|e| format!("{lock_rel}: {e}"))?;
    let lock = deny::parse_lock(&lock_rel, &bytes).map_err(|e| e.message)?;
    Ok(Some(Workspace {
        closure,
        members,
        lock,
    }))
}

// ------------------------------------------------------------------------------------------------ checks

fn kind_text(d: &WsDep) -> String {
    let target = d
        .target
        .as_deref()
        .map_or_else(String::new, |t| format!(" under [target.'{t}']"));
    format!("{} edge{target}", d.kind.name())
}

/// Whether `dir` lies under the root of `closure` (repository-relative).
fn under(dir: &str, closure: ClosureId) -> bool {
    match closure.root() {
        Some("") => !SEALED
            .iter()
            .chain([ClosureId::Experimental].iter())
            .any(|c| under(dir, *c)),
        Some(r) => {
            dir == r
                || dir
                    .strip_prefix(r)
                    .is_some_and(|rest| rest.starts_with('/'))
        }
        None => false,
    }
}

/// Whether a lock package is FA's: `fa`, `fa-*`, or sourced from the FA repository.
pub fn is_fa(p: &LockPackage) -> bool {
    let repo = p.source.as_deref().and_then(|s| {
        let url = s.split(['?', '#']).next().unwrap_or(s);
        url.trim_end_matches('/').rsplit('/').next()
    });
    p.name == "fa"
        || p.name.starts_with("fa-")
        || repo.is_some_and(|r| r.trim_end_matches(".git").eq_ignore_ascii_case(FA_REPO))
}

/// Never-named paths in one Rust source: (line, the path as named).
/// Resolves `use` aliases (e.g. `use fs_exec as fx; fx::Cx` or `use fsqlite_types::cx as c; c::Cx`)
/// up to 8 hops so alias-obfuscated INV-CX-4 references are caught alongside direct paths.
pub fn never_named(src: &str) -> Vec<(usize, String)> {
    use std::collections::BTreeMap;

    let toks = layers::lex(src);
    let mut aliases: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let clean = |segs: &[String]| -> Vec<String> {
        segs.iter()
            .filter(|s| s.as_str() != "::")
            .cloned()
            .collect()
    };

    // Pass 1: collect all `use` bindings in this file so aliases declared anywhere in the
    // module resolve both earlier and later qualified paths and chained `use` items.
    let mut i = 0;
    while i < toks.len() {
        if let Tok::Ident(k) = &toks[i].tok
            && k == "use"
        {
            let mut uses = Vec::new();
            let mut j = i + 1;
            layers::use_tree(&toks, &mut j, &[], false, &mut uses);
            for u in &uses {
                let target = clean(&u.segs);
                if let Some(bind) = &u.bind
                    && bind != "_"
                    && !target.is_empty()
                    && !matches!(target[0].as_str(), "crate" | "self" | "super")
                    && !(target.len() == 1 && target[0] == *bind)
                {
                    aliases.entry(bind.clone()).or_insert(target);
                }
            }
            i = j.max(i + 1);
        } else {
            i += 1;
        }
    }

    let expand = |raw: &[String]| -> Vec<String> {
        let mut cur = clean(raw);
        for _ in 0..8 {
            let Some(head) = cur.first() else {
                break;
            };
            let Some(prefix) = aliases.get(head) else {
                break;
            };
            if prefix.first() == Some(head) {
                break;
            }
            let mut next = prefix.clone();
            next.extend_from_slice(&cur[1..]);
            cur = next;
        }
        cur
    };

    let mut out = Vec::new();
    let hit = |segs: &[String], line: usize, out: &mut Vec<(usize, String)>| {
        let resolved = expand(segs);
        let refs: Vec<&str> = resolved.iter().map(String::as_str).collect();
        if let Some(n) = NEVER_NAMED
            .iter()
            .find(|n| refs.len() >= n.len() && refs[..n.len()] == ***n)
        {
            out.push((line, n.join("::")));
        }
    };

    let mut i = 0;
    while i < toks.len() {
        let t: &Token = &toks[i];
        match &t.tok {
            Tok::Ident(k) if k == "use" => {
                let mut uses = Vec::new();
                let mut j = i + 1;
                layers::use_tree(&toks, &mut j, &[], false, &mut uses);
                for u in &uses {
                    hit(&u.segs, t.line, &mut out);
                }
                i = j.max(i + 1);
            }
            Tok::Ident(_) | Tok::Sep if i == 0 || toks[i - 1].tok != Tok::Sep => {
                let (segs, j) = layers::path_at(&toks, i);
                hit(&segs, t.line, &mut out);
                i = j.max(i + 1);
            }
            _ => i += 1,
        }
    }
    out.dedup();
    out
}

/// The 522/563 findings over the loaded workspaces. `as_set` is FF-AS-00's `crates` patterns.
pub fn evaluate(workspaces: &[Workspace], as_set: &[String]) -> Vec<Finding> {
    let mut out = BTreeSet::new();
    let sealed_members: Vec<(ClosureId, &str)> = workspaces
        .iter()
        .filter(|w| SEALED.contains(&w.closure))
        .flat_map(|w| w.members.iter().map(move |m| (w.closure, m.name.as_str())))
        .collect();
    for w in workspaces {
        let cname = closure_name(w.closure);
        for m in &w.members {
            for d in &m.deps {
                if w.closure == ClosureId::Main {
                    let by_name = sealed_members
                        .iter()
                        .find(|(_, n)| *n == d.package)
                        .map(|(c, _)| *c);
                    let by_path = d
                        .path
                        .as_deref()
                        .and_then(|p| SEALED.iter().find(|c| under(p, **c)).copied());
                    if let Some(c) = by_name.or(by_path) {
                        out.insert(Finding::crossing(format!(
                            "main crate `{}` has a {} to {} crate `{}` (exchange an INV-SUB-1 artifact instead)",
                            m.name,
                            kind_text(d),
                            closure_name(c),
                            d.package
                        )));
                    }
                }
                if SEALED.contains(&w.closure)
                    && let Some(p) = d.path.as_deref()
                    && !under(p, w.closure)
                    && !S0_K0.contains(&d.package.as_str())
                {
                    out.insert(Finding::crossing(format!(
                        "{cname} crate `{}` has a path dependency ({}) on `{}` at `{p}`; {cname} reaches only {} by path",
                        m.name,
                        kind_text(d),
                        d.package,
                        S0_K0.join(", ")
                    )));
                }
            }
            for (file, text) in &m.sources {
                for (line, path) in never_named(text) {
                    out.insert(Finding::crossing(format!(
                        "`{file}:{line}` names `{path}`, an INV-CX-4 never-named path"
                    )));
                }
            }
        }
        let lock_name = lock_path(w.closure);
        for p in &w.lock {
            if is_fa(p) {
                out.insert(Finding {
                    code: 563,
                    message: format!(
                        "`{}` is in {lock_name}: FA is never linked (GATE-FA-02); reach it through `fforest-fa-bridge`",
                        p.id()
                    ),
                });
                continue;
            }
            if w.closure != ClosureId::Main
                || as_set.iter().any(|a| pins::crate_matches(a, &p.name))
            {
                continue;
            }
            if let Some((_, family)) = BANNED_IN_MAIN
                .iter()
                .find(|(pat, _)| pins::crate_matches(pat, &p.name))
            {
                out.insert(Finding::crossing(format!(
                    "`{}` ({family}) is in main's Cargo.lock, outside FF-AS-00's set [{}]; never in main (§30.5)",
                    p.id(),
                    as_set.join(", ")
                )));
            }
        }
    }
    out.into_iter().collect()
}

/// `Cargo.lock` of a closure's workspace, repository-relative.
pub fn lock_path(c: ClosureId) -> String {
    match c.root() {
        Some("") | None => "Cargo.lock".to_owned(),
        Some(r) => format!("{r}/Cargo.lock"),
    }
}

/// Every configured workspace under `root`.
pub fn load_workspaces(root: &Path) -> Result<Vec<Workspace>, String> {
    let mut out = Vec::new();
    for c in ClosureId::ALL {
        if let Some(w) = load_workspace(root, *c)? {
            out.push(w);
        }
    }
    Ok(out)
}

/// `check-crossings` over the tree at `root`: (exit code, stdout lines).
pub fn run(root: &Path) -> (u8, Vec<String>) {
    let load = |e: String| (LOAD_EXIT, vec![format!("check-crossings: {e}")]);
    let known = match known_formats(root) {
        Ok(k) => k,
        Err(e) => return load(e),
    };
    let bytes = match fs::read(root.join(CROSSINGS)) {
        Ok(b) => b,
        Err(e) => return load(format!("{CROSSINGS}: {e}")),
    };
    let (rows, mut findings) = parse_crossings(&bytes, &|f| known.contains(f));
    let as_set: Vec<String> = match fforest_stack(root) {
        Ok(lock) => lock
            .foundations
            .iter()
            .filter(|r| r.id == "FF-AS-00")
            .flat_map(|r| r.crates.iter().cloned())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
        Err(e) => return load(e),
    };
    let workspaces = match load_workspaces(root) {
        Ok(w) => w,
        Err(e) => return load(e),
    };
    findings.extend(evaluate(&workspaces, &as_set));
    findings.sort();
    findings.dedup();
    let mut lines: Vec<String> = findings.iter().map(Finding::line).collect();
    let members: usize = workspaces.iter().map(|w| w.members.len()).sum();
    let files: usize = workspaces
        .iter()
        .flat_map(|w| &w.members)
        .map(|m| m.sources.len())
        .sum();
    let names: Vec<&str> = workspaces.iter().map(|w| closure_name(w.closure)).collect();
    let verdict = if findings.is_empty() { "ok" } else { "refused" };
    lines.push(format!(
        "check-crossings: {verdict}: {} crossing rows; workspaces [{}], {members} crates, {files} files; {} findings",
        rows.len(),
        names.join(", "),
        findings.len()
    ));
    (if findings.is_empty() { 0 } else { EXIT }, lines)
}

/// `xtask check-crossings [--root DIR]`: 0 clean, 8 on any 522/563, 5 unreadable, 2 usage.
pub fn check_command(args: &[String]) -> u8 {
    let root = match args {
        [] => PathBuf::from("."),
        [flag, dir] if flag == "--root" => PathBuf::from(dir),
        _ => {
            eprintln!("usage: xtask check-crossings [--root DIR]");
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
