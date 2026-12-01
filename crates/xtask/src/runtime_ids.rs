//! `xtask check-runtime-ids` (spine P-2, §30.5, §30.6; BD-011; B3D-WP-00-01, B3D-WP-16-02): one async runtime per
//! process closure, and FA never linked.
//!
//! For each participating workspace (main `.`, `ingest/`, and `mcp/`, `worker-fsim/`, `experimental/` once their
//! `Cargo.toml` exists) the check reads `Cargo.lock` and `cargo metadata --format-version 1 --locked --all-features`
//! (or a recorded `<workspace>.json` under `--metadata-dir`), collects every `asupersync` package id (name, version,
//! source) and names the shortest dependency path from a workspace member to each. It refuses, exit 8:
//!
//! - **515 SecondRuntimeId**: more than one asupersync id in a workspace; in main, an id brought in through a package
//!   that another closure's stack row claims (fsqlite in main); and, once the FF-AS-00 row is `admitted` (BD-077),
//!   main resolving no id at all (B3D-WP-00-01: before admission only the more-than-one arm applies).
//! - **518 DependencyRowIncomplete**: an id whose origin or version differs from the workspace's stack row (main →
//!   FF-AS-00, whose `crates` name asupersync itself, so its resolved features must equal the row's `features`;
//!   ingest → FF-SQL-00, mcp → FF-MCP-00, worker-fsim → FF-SIM-00, whose runtime is the one their own crates carry:
//!   the carrier on the path must match the row's pin), or a runtime in a workspace whose row is missing.
//! - **563 FaLinkRefused**: any package whose name, lower-cased with `_` mapped to `-`, is `fa` or starts with `fa-`,
//!   or whose git source is the FF-FA-00 row's repository, in any scanned lock.
//!
//! Exit 5 when a lock, the stack lock or `cargo metadata` cannot be read; 2 on usage.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::stack::{self, ClosureId, FoundationRow, GitObjectId, Pin};
use crate::{deny, p8, pins, toml};

pub const RUNTIME: &str = "asupersync";
/// Cargo's crates.io source strings (git index and sparse index).
pub const CRATES_IO: [&str; 2] = [
    "registry+https://github.com/rust-lang/crates.io-index",
    "sparse+https://index.crates.io/",
];
pub const SECOND_RUNTIME: u16 = 515;
pub const ROW_INCOMPLETE: u16 = 518;
pub const FA_LINK: u16 = 563;
pub const USAGE: &str = "usage: xtask check-runtime-ids [--root DIR] [--metadata-dir DIR] [--json]";

/// A participating workspace: its directory, the stack row its runtime answers to, and whether the exactly-one arm
/// can apply (main only, once that row is admitted).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Workspace {
    pub name: &'static str,
    pub dir: &'static str,
    pub row: &'static str,
    pub closure: ClosureId,
}

/// §30.5: main, ingest, mcp (M2), worker-fsim (M2), and experimental ("at most main's `=0.7.0`").
pub const WORKSPACES: [Workspace; 5] = [
    Workspace {
        name: "main",
        dir: ".",
        row: "FF-AS-00",
        closure: ClosureId::Main,
    },
    Workspace {
        name: "ingest",
        dir: "ingest",
        row: "FF-SQL-00",
        closure: ClosureId::Ingest,
    },
    Workspace {
        name: "mcp",
        dir: "mcp",
        row: "FF-MCP-00",
        closure: ClosureId::Mcp,
    },
    Workspace {
        name: "worker-fsim",
        dir: "worker-fsim",
        row: "FF-SIM-00",
        closure: ClosureId::WorkerFsim,
    },
    Workspace {
        name: "experimental",
        dir: "experimental",
        row: "FF-AS-00",
        closure: ClosureId::Experimental,
    },
];

/// A package id: name, version and source (None for a path package).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PkgId {
    pub name: String,
    pub version: String,
    pub source: Option<String>,
}

impl fmt::Display for PkgId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} ({})",
            self.name,
            self.version,
            self.source.as_deref().unwrap_or("path")
        )
    }
}

/// The resolve graph of one `cargo metadata` document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metadata {
    pub members: Vec<PkgId>,
    /// Each resolved package's dependencies and enabled features.
    pub nodes: BTreeMap<PkgId, (Vec<PkgId>, Vec<String>)>,
}

/// Parse `cargo metadata --format-version 1` output (`packages`, `workspace_members`, `resolve.nodes`).
pub fn parse_metadata(bytes: &[u8]) -> Result<Metadata, String> {
    let v = p8::parse_lenient(bytes).map_err(|e| format!("cargo metadata output: {e}"))?;
    let s = |o: &p8::Value, k: &str| -> Result<String, String> {
        o.get(k)
            .and_then(p8::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("cargo metadata: an entry lacks `{k}`"))
    };
    let mut ids = BTreeMap::new();
    for p in v
        .get("packages")
        .and_then(p8::Value::as_array)
        .ok_or("cargo metadata: no `packages` array")?
    {
        let source = match p.get("source") {
            None | Some(p8::Value::Null) => None,
            Some(x) => Some(
                x.as_str()
                    .ok_or("cargo metadata: a `source` is not a string")?
                    .to_owned(),
            ),
        };
        ids.insert(
            s(p, "id")?,
            PkgId {
                name: s(p, "name")?,
                version: s(p, "version")?,
                source,
            },
        );
    }
    let id = |raw: &p8::Value| -> Result<PkgId, String> {
        let raw = raw
            .as_str()
            .ok_or("cargo metadata: a package id is not a string")?;
        ids.get(raw)
            .cloned()
            .ok_or_else(|| format!("cargo metadata: unknown package id `{raw}`"))
    };
    let mut m = Metadata::default();
    for x in v
        .get("workspace_members")
        .and_then(p8::Value::as_array)
        .ok_or("cargo metadata: no `workspace_members`")?
    {
        m.members.push(id(x)?);
    }
    for n in v
        .get("resolve")
        .and_then(|r| r.get("nodes"))
        .and_then(p8::Value::as_array)
        .ok_or("cargo metadata: no `resolve.nodes` (was --no-deps passed?)")?
    {
        let from = id(n.get("id").ok_or("cargo metadata: a node lacks `id`")?)?;
        let deps = n
            .get("dependencies")
            .and_then(p8::Value::as_array)
            .unwrap_or(&[])
            .iter()
            .map(&id)
            .collect::<Result<Vec<_>, _>>()?;
        let features = n
            .get("features")
            .and_then(p8::Value::as_array)
            .unwrap_or(&[])
            .iter()
            .filter_map(p8::Value::as_str)
            .map(str::to_owned)
            .collect();
        m.nodes.insert(from, (deps, features));
    }
    Ok(m)
}

/// The shortest dependency path from a workspace member to `to` (member first), if the resolve reaches it.
pub fn path_to(m: &Metadata, to: &PkgId) -> Option<Vec<PkgId>> {
    let mut prev: BTreeMap<&PkgId, Option<&PkgId>> = BTreeMap::new();
    let mut queue = VecDeque::new();
    for member in &m.members {
        if prev.insert(member, None).is_none() {
            queue.push_back(member);
        }
    }
    while let Some(at) = queue.pop_front() {
        if at == to {
            let mut path = vec![at.clone()];
            let mut cur = at;
            while let Some(Some(p)) = prev.get(cur) {
                path.push((*p).clone());
                cur = p;
            }
            path.reverse();
            return Some(path);
        }
        for d in m.nodes.get(at).map_or(&[][..], |(deps, _)| deps) {
            if !prev.contains_key(d) {
                prev.insert(d, Some(at));
                queue.push_back(d);
            }
        }
    }
    None
}

fn show_path(path: Option<&Vec<PkgId>>) -> String {
    path.map_or_else(
        || "no path from a workspace member in the cargo metadata resolve".to_owned(),
        |p| {
            format!(
                "via {}",
                p.iter()
                    .map(|x| format!("{} {}", x.name, x.version))
                    .collect::<Vec<_>>()
                    .join(" -> ")
            )
        },
    )
}

/// B3D-WP-16-02: lower-case, `_` to `-`; FA when the result is `fa` or starts with `fa-`.
pub fn is_fa_name(name: &str) -> bool {
    let n = name.to_lowercase().replace('_', "-");
    n == "fa" || n.starts_with("fa-")
}

/// Whether a git `source` names repository `repo` (`git+<url>/<repo>[.git][?…][#…]`).
pub fn is_repo_source(source: &str, repo: &str) -> bool {
    let Some(url) = source.strip_prefix("git+") else {
        return false;
    };
    let url = url.split(['?', '#']).next().unwrap_or("");
    let last = url.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    last.strip_suffix(".git").unwrap_or(last) == repo
}

fn git_hex(id: &GitObjectId) -> String {
    let bytes: &[u8] = match id {
        GitObjectId::Sha1(b) => b,
        GitObjectId::Sha256(b) => b,
    };
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// How `pkg` differs from `pin` in origin or version, if it does.
fn pin_mismatch(pkg: &PkgId, pin: &Pin) -> Option<String> {
    match pin {
        Pin::CratesIo { exact } => {
            let want = exact.trim_start_matches('=');
            if !pkg
                .source
                .as_deref()
                .is_some_and(|s| CRATES_IO.contains(&s))
            {
                Some(format!(
                    "{pkg}: origin {} is not crates.io",
                    pkg.source.as_deref().unwrap_or("path")
                ))
            } else if pkg.version != want {
                Some(format!("{pkg}: version {} is not {exact}", pkg.version))
            } else {
                None
            }
        }
        // A pinned git row is consumed from that commit, or as a path checkout of it.
        Pin::GitRev { pin, .. } => match pkg.source.as_deref() {
            None => None,
            Some(s)
                if s.starts_with("git+") && s.ends_with(&format!("#{}", git_hex(&pin.commit))) =>
            {
                None
            }
            Some(s) => Some(format!(
                "{pkg}: origin {s} is not the pinned commit {}",
                git_hex(&pin.commit)
            )),
        },
        _ => Some(format!("{pkg}: the row's pin kind cannot carry a runtime")),
    }
}

/// One refusal: code, workspace, what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub code: u16,
    pub workspace: String,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self.code {
            SECOND_RUNTIME => "SecondRuntimeId",
            ROW_INCOMPLETE => "DependencyRowIncomplete",
            _ => "FaLinkRefused",
        };
        write!(
            f,
            "FFOREST-REF-{} {name}: {}: {}",
            self.code, self.workspace, self.message
        )
    }
}

/// One workspace's line: the ids found, the row it answers to and the arm in force; None ids when skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub workspace: &'static str,
    pub ids: Option<Vec<PkgId>>,
    pub row: &'static str,
    pub rule: &'static str,
    pub refusals: usize,
}

/// Check one workspace's lock packages and resolve graph against the stack rows.
pub fn check_workspace(
    ws: &Workspace,
    lock: &[deny::LockPackage],
    meta: &Metadata,
    rows: &[FoundationRow],
) -> (Report, Vec<Finding>) {
    let mut out = Vec::new();
    let mut refuse = |code: u16, message: String| {
        out.push(Finding {
            code,
            workspace: ws.name.to_owned(),
            message,
        });
    };
    let mut all: BTreeSet<PkgId> = lock
        .iter()
        .map(|p| PkgId {
            name: p.name.clone(),
            version: p.version.clone(),
            source: p.source.clone(),
        })
        .collect();
    all.extend(meta.nodes.keys().cloned());
    let ids: Vec<PkgId> = all.iter().filter(|p| p.name == RUNTIME).cloned().collect();
    let paths: BTreeMap<&PkgId, Option<Vec<PkgId>>> =
        ids.iter().map(|i| (i, path_to(meta, i))).collect();
    let row = rows
        .iter()
        .find(|r| r.id == ws.row && r.closure == Some(ws.closure))
        .or_else(|| rows.iter().find(|r| r.id == ws.row));
    let exactly_one = ws.closure == ClosureId::Main && row.is_some_and(|r| r.admitted.is_some());
    let rule = if exactly_one {
        "exactly one (FF-AS-00 admitted)"
    } else {
        "at most one"
    };

    if ids.len() > 1 {
        refuse(
            SECOND_RUNTIME,
            format!(
                "{} asupersync package ids, at most one per closure (P-2): {}",
                ids.len(),
                ids.iter()
                    .map(|i| format!("{i} {}", show_path(paths[i].as_ref())))
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
        );
    }
    if exactly_one && ids.is_empty() {
        refuse(
            SECOND_RUNTIME,
            format!(
                "main resolves no asupersync id, but the admitted {} row requires exactly one (B3D-WP-00-01)",
                ws.row
            ),
        );
    }
    if ws.closure == ClosureId::Main {
        // A package another closure's row claims (fsqlite, FrankenSim, fastmcp) carries its own runtime into main.
        for id in &ids {
            for p in paths[id].iter().flatten().filter(|p| p.name != RUNTIME) {
                let owner = rows.iter().find(|r| {
                    r.closure.is_some_and(|c| c != ClosureId::Main)
                        && r.crates.iter().any(|c| pins::crate_matches(c, &p.name))
                });
                if let Some(r) = owner {
                    refuse(
                        SECOND_RUNTIME,
                        format!(
                            "{} {} ({}, {} closure) brings its own runtime {id} into main {}",
                            p.name,
                            p.version,
                            r.id,
                            r.closure.map_or("none", ClosureId::as_str),
                            show_path(paths[id].as_ref())
                        ),
                    );
                }
            }
        }
    }
    for id in &ids {
        let Some(row) = row else {
            refuse(
                ROW_INCOMPLETE,
                format!(
                    "{id} resolves here but {} has no {} row for this closure {}",
                    stack::LOCK,
                    ws.row,
                    show_path(paths[id].as_ref())
                ),
            );
            continue;
        };
        let direct = row.crates.iter().any(|c| pins::crate_matches(c, RUNTIME));
        if direct {
            if let Some(m) = pin_mismatch(id, &row.pin) {
                refuse(
                    ROW_INCOMPLETE,
                    format!("{m} ({} pin) {}", row.id, show_path(paths[id].as_ref())),
                );
            }
            let have: BTreeSet<&str> = meta
                .nodes
                .get(id)
                .map_or(&[][..], |(_, f)| f)
                .iter()
                .map(String::as_str)
                .collect();
            let want: BTreeSet<&str> = row.features.iter().map(String::as_str).collect();
            if have != want {
                refuse(
                    ROW_INCOMPLETE,
                    format!(
                        "{id}: resolved features [{}] are not {}'s [{}] (defaults off, named features only) {}",
                        have.iter().copied().collect::<Vec<_>>().join(", "),
                        row.id,
                        want.iter().copied().collect::<Vec<_>>().join(", "),
                        show_path(paths[id].as_ref())
                    ),
                );
            }
        } else {
            let carrier = paths[id].as_ref().and_then(|p| {
                p.iter()
                    .rev()
                    .find(|x| row.crates.iter().any(|c| pins::crate_matches(c, &x.name)))
            });
            match carrier {
                None => refuse(
                    ROW_INCOMPLETE,
                    format!(
                        "{id} {} is not brought in by {}'s crates [{}]",
                        show_path(paths[id].as_ref()),
                        row.id,
                        row.crates.join(", ")
                    ),
                ),
                Some(c) => {
                    if let Some(m) = pin_mismatch(c, &row.pin) {
                        refuse(
                            ROW_INCOMPLETE,
                            format!(
                                "{m} ({} pin; it carries {id}) {}",
                                row.id,
                                show_path(paths[id].as_ref())
                            ),
                        );
                    }
                }
            }
        }
    }
    let fa_repo = rows
        .iter()
        .find(|r| r.id == "FF-FA-00")
        .map(|r| r.repo.as_str());
    for p in &all {
        let by_repo = fa_repo
            .is_some_and(|repo| p.source.as_deref().is_some_and(|s| is_repo_source(s, repo)));
        if is_fa_name(&p.name) || by_repo {
            refuse(
                FA_LINK,
                format!(
                    "{p} {}is an FA package in a forestry lock (ADR-FA-05; use fforest-fa-bridge) {}",
                    if by_repo {
                        "from the FA repository "
                    } else {
                        ""
                    },
                    show_path(path_to(meta, p).as_ref())
                ),
            );
        }
    }
    let refusals = out.len();
    (
        Report {
            workspace: ws.name,
            ids: Some(ids),
            row: ws.row,
            rule,
            refusals,
        },
        out,
    )
}

/// The check's result over every workspace.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub reports: Vec<Report>,
    pub findings: Vec<Finding>,
}

/// An input that cannot be read (exit 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError(pub String);

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The `[[foundation]]` rows of the stack lock at `root`.
pub fn load_rows(root: &Path) -> Result<Vec<FoundationRow>, LoadError> {
    let bytes =
        fs::read(root.join(stack::LOCK)).map_err(|e| LoadError(format!("{}: {e}", stack::LOCK)))?;
    let doc = toml::parse(stack::LOCK, &bytes).map_err(|v| LoadError(v.to_string()))?;
    stack::decode(&doc)
        .map(|l| l.foundations)
        .map_err(|e| LoadError(format!("{} {}: {}", stack::LOCK, e.at, e.message)))
}

/// `cargo metadata --format-version 1 --locked --all-features` in `dir`.
fn run_metadata(dir: &Path) -> Result<Vec<u8>, LoadError> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = Command::new(cargo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--all-features",
            "--manifest-path",
        ])
        .arg(dir.join("Cargo.toml"))
        .output()
        .map_err(|e| LoadError(format!("cargo metadata in `{}`: {e}", dir.display())))?;
    if !out.status.success() {
        return Err(LoadError(format!(
            "cargo metadata --locked in `{}` failed: {}",
            dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}

/// Check every participating workspace under `root`; `metadata_dir` supplies recorded `<workspace>.json` documents
/// instead of running cargo.
pub fn check(root: &Path, metadata_dir: Option<&Path>) -> Result<Outcome, LoadError> {
    let rows = load_rows(root)?;
    let mut o = Outcome::default();
    for ws in &WORKSPACES {
        let dir = root.join(ws.dir);
        if !dir.join("Cargo.toml").is_file() {
            o.reports.push(Report {
                workspace: ws.name,
                ids: None,
                row: ws.row,
                rule: "not participating (no Cargo.toml)",
                refusals: 0,
            });
            continue;
        }
        let lock_path = dir.join("Cargo.lock");
        let bytes =
            fs::read(&lock_path).map_err(|e| LoadError(format!("{}: {e}", lock_path.display())))?;
        let lock = deny::parse_lock(&lock_path.display().to_string(), &bytes)
            .map_err(|e| LoadError(e.message))?;
        let raw = match metadata_dir {
            Some(d) => {
                let p = d.join(format!("{}.json", ws.name));
                fs::read(&p).map_err(|e| LoadError(format!("{}: {e}", p.display())))?
            }
            None => run_metadata(&dir)?,
        };
        let meta = parse_metadata(&raw).map_err(|e| LoadError(format!("{}: {e}", ws.name)))?;
        let (report, mut findings) = check_workspace(ws, &lock, &meta, &rows);
        o.reports.push(report);
        o.findings.append(&mut findings);
    }
    Ok(o)
}

/// The P-8 JSON report GATE-SUB-01 (BD-077) binds.
pub fn json_report(o: &Outcome) -> Vec<u8> {
    let s = |x: &str| p8::Value::str(x);
    let workspaces = o
        .reports
        .iter()
        .map(|r| {
            p8::Value::object([
                (
                    "ids",
                    r.ids.as_ref().map_or(p8::Value::Null, |ids| {
                        p8::Value::Array(ids.iter().map(|i| s(&i.to_string())).collect())
                    }),
                ),
                ("row", s(r.row)),
                ("rule", s(r.rule)),
                ("verdict", s(if r.refusals == 0 { "ok" } else { "refused" })),
                ("workspace", s(r.workspace)),
            ])
        })
        .collect();
    let findings = o
        .findings
        .iter()
        .map(|f| {
            p8::Value::object([
                ("code", p8::Value::Int(i128::from(f.code))),
                ("message", s(&f.message)),
                ("workspace", s(&f.workspace)),
            ])
        })
        .collect();
    p8::encode(&p8::Value::object([
        ("findings", p8::Value::Array(findings)),
        ("workspaces", p8::Value::Array(workspaces)),
    ]))
    .unwrap_or_default()
}

/// `xtask check-runtime-ids [--root DIR] [--metadata-dir DIR] [--json]`.
pub fn check_command(args: &[String]) -> u8 {
    let (mut root, mut metadata_dir, mut json) = (PathBuf::from("."), None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => json = true,
            "--root" | "--metadata-dir" => {
                let Some(v) = it.next() else {
                    eprintln!("{USAGE}");
                    return 2;
                };
                if a == "--root" {
                    root = PathBuf::from(v);
                } else {
                    metadata_dir = Some(PathBuf::from(v));
                }
            }
            _ => {
                eprintln!("{USAGE}");
                return 2;
            }
        }
    }
    let o = match check(&root, metadata_dir.as_deref()) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("check-runtime-ids: {e}");
            return 5;
        }
    };
    if json {
        println!("{}", String::from_utf8_lossy(&json_report(&o)));
    } else {
        for r in &o.reports {
            match &r.ids {
                None => println!("check-runtime-ids: {}: {}", r.workspace, r.rule),
                Some(ids) => println!(
                    "check-runtime-ids: {}: {} asupersync id(s) [{}]; row {} ({}); {}",
                    r.workspace,
                    ids.len(),
                    ids.iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", "),
                    r.row,
                    r.rule,
                    if r.refusals == 0 { "ok" } else { "refused" }
                ),
            }
        }
    }
    for f in &o.findings {
        eprintln!("{f}");
    }
    if o.findings.is_empty() { 0 } else { 8 }
}

#[cfg(test)]
mod tests;
