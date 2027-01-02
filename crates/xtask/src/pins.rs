//! P-1 and P-10 `xtask check-pins` (BD-012; §30.6, ADR-SUB-11; LEAD DECISIONS B3D-WP-00-32, B3D-WP-00F-f,
//! B3D-WP-00-46, B3D-WP-02a-28). Inputs: `franken-stack.lock` (FMT-STACK-1), and each workspace's member manifests
//! (`cargo metadata --no-deps --offline`) and `Cargo.lock`.
//!
//! **P-1 → FFOREST-REF-518 (exit 8).** A suite package is one a FMT-STACK-1 row's `crates` names (exactly or by a
//! `name-*` family) for the workspace's closure. Refused:
//! - a suite dependency whose requirement is not its row's exact `=x.y.z`, or whose Cargo.lock version differs from it
//!   (this covers asupersync FF-AS-00, nix FF-NIX-00 and the Ed25519 crate FF-ED25519-00, all ordinary rows);
//! - a `nix` or `ed25519*` dependency with no row naming it (the owner pins those rows at the M0 freeze);
//! - a git dependency or git-sourced lock package whose revision is no row's registered rev; a GitRev row without
//!   `tag` (or `"untagged"`) or `fallback`;
//! - a path dependency to a suite crate anywhere except a `worker-fsim/vendor/<repo>/` export listed in an Export row,
//!   and any path dependency outside the repository or inside another git working tree (a sibling working tree);
//! - an Export rev whose `worker-fsim/vendor/<name>/` directory does not reproduce the pinned tree id (recomputed from
//!   file bytes and modes under git's tree-object rules, SHA-1 or SHA-256 as the pin is), or that carries a
//!   `.gitattributes` naming `export-ignore` or `export-subst`.
//!
//! **P-10 → FFOREST-REF-529 (exit 8)** for every git pin (GitRev, Export revs, Binary): ids that are not full
//! (refused when the lock decodes); a RemoteRef whose fresh `--no-local` clone lacks the ref, does not reach the
//! commit from it, or gives another tree; a Bundle whose `docs/delivery/bundles/<sha256>.bundle` is missing, has
//! another SHA-256 (checked before `git bundle verify`), fails verification in an empty repository, lacks the commit
//! or gives another tree. CAS is never read. An Unverified pin is reported `candidate` ("local unpublished commit"),
//! never an error by itself; `admitted` on it is refused. When a RemoteRef cannot be reached for network reasons the
//! row is reported `unchecked` and the run exits 5 with no refusal code: it never passes.
//!
//! Temporary clones and repositories go under the OS temp directory (`fforest-xtask-pins/`) and are removed as soon
//! as each verification finishes so repeated `xtask planted` runs stay bounded in disk usage.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::deny::{self, LockPackage};
use crate::stack::{self, ClosureId, FoundationRow, GitObjectId, GitPin, Pin, Posture, Retrieval};
use crate::{p8, sha1, sha256, toml};

pub const ROW_INCOMPLETE: u16 = 518;
pub const UNRETRIEVABLE: u16 = 529;
pub const EXIT_CODE: u8 = 8;
/// Where Bundle rows' bytes are read from (B3D-WP-00-32 (3)).
pub const BUNDLES: &str = "docs/delivery/bundles";
pub const VENDOR: &str = "worker-fsim/vendor";
/// Dependencies that need a row even before the owner adds it (B3D-WP-00-46): crate pattern and row id.
pub const ROW_REQUIRED: &[(&str, &str)] = &[("nix", "FF-NIX-00"), ("ed25519*", "FF-ED25519-00")];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub code: u16,
    pub at: String,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = if self.code == UNRETRIEVABLE {
            "PinUnretrievable"
        } else {
            "DependencyRowIncomplete"
        };
        write!(
            f,
            "FFOREST-REF-{} {name}: {}: {}",
            self.code, self.at, self.message
        )
    }
}

fn finding(code: u16, at: impl Into<String>, message: impl Into<String>) -> Finding {
    Finding {
        code,
        at: at.into(),
        message: message.into(),
    }
}

/// The workspace directory of a closure in this repository (`ExternalFa` is FA's own graph, outside it).
pub fn workspace_root(c: ClosureId) -> Option<&'static str> {
    match c {
        ClosureId::Main => Some(""),
        ClosureId::Ingest => Some("ingest"),
        ClosureId::WorkerFsim => Some("worker-fsim"),
        ClosureId::Mcp => Some("mcp"),
        ClosureId::Experimental => Some("experimental"),
        ClosureId::ExternalFa => None,
    }
}

pub fn hex_id(id: &GitObjectId) -> String {
    let bytes: &[u8] = match id {
        GitObjectId::Sha1(b) => b,
        GitObjectId::Sha256(b) => b,
    };
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `name` against a row's `crates` entry: exact, or a `prefix-*` family (`fsci-*` names `fsci-linalg`).
pub fn crate_matches(pattern: &str, name: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => name.len() > prefix.len() && name.starts_with(prefix),
        None => pattern == name,
    }
}

/// The row that makes `name` a suite package in closure `c`, if any (Pattern and Oracle rows are lineage and tools,
/// never dependencies).
pub fn suite_row<'r>(
    rows: &'r [FoundationRow],
    c: ClosureId,
    name: &str,
) -> Option<&'r FoundationRow> {
    rows.iter().find(|r| {
        !matches!(r.posture, Posture::Pattern | Posture::Oracle)
            && r.closure.is_none_or(|rc| rc == c)
            && r.crates.iter().any(|p| crate_matches(p, name))
    })
}

// ------------------------------------------------------------------------------------------------ workspaces

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    /// The package name (not the rename).
    pub name: String,
    pub rename: Option<String>,
    pub req: String,
    pub source: Option<String>,
    pub path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    pub manifest: PathBuf,
    pub deps: Vec<Dependency>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub closure: ClosureId,
    pub members: Vec<Member>,
    pub lock: Vec<LockPackage>,
}

/// The members and their declared dependencies from `cargo metadata --no-deps --format-version 1` output.
pub fn parse_members(json: &[u8]) -> Result<Vec<Member>, String> {
    let v = p8::parse_lenient(json).map_err(|e| format!("cargo metadata output: {e}"))?;
    let s = |o: &p8::Value, k: &str| o.get(k).and_then(p8::Value::as_str).map(str::to_owned);
    let mut out = Vec::new();
    for p in v
        .get("packages")
        .and_then(p8::Value::as_array)
        .ok_or("cargo metadata: no `packages`")?
    {
        let (Some(name), Some(manifest)) = (s(p, "name"), s(p, "manifest_path")) else {
            return Err("cargo metadata: a package lacks `name` or `manifest_path`".to_owned());
        };
        let deps = p
            .get("dependencies")
            .and_then(p8::Value::as_array)
            .unwrap_or(&[])
            .iter()
            .map(|d| Dependency {
                name: s(d, "name").unwrap_or_default(),
                rename: s(d, "rename"),
                req: s(d, "req").unwrap_or_default(),
                source: s(d, "source"),
                path: s(d, "path").map(PathBuf::from),
            })
            .collect();
        out.push(Member {
            name,
            manifest: PathBuf::from(manifest),
            deps,
        });
    }
    Ok(out)
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned())
}

/// Every workspace of the tree at `root` that exists: members from cargo metadata, and its Cargo.lock if any.
pub fn load_workspaces(root: &Path) -> Result<Vec<Workspace>, String> {
    let mut out = Vec::new();
    for &c in ClosureId::ALL {
        let Some(rel) = workspace_root(c) else {
            continue;
        };
        let dir = root.join(rel);
        if !dir.join("Cargo.toml").is_file() {
            continue;
        }
        let meta = Command::new(cargo())
            .args([
                "metadata",
                "--no-deps",
                "--offline",
                "--format-version",
                "1",
                "--manifest-path",
            ])
            .arg(dir.join("Cargo.toml"))
            .output()
            .map_err(|e| format!("cargo metadata in `{}`: {e}", dir.display()))?;
        if !meta.status.success() {
            return Err(format!(
                "cargo metadata in `{}` failed: {}",
                dir.display(),
                String::from_utf8_lossy(&meta.stderr).trim()
            ));
        }
        let lock_path = dir.join("Cargo.lock");
        let lock = match fs::read(&lock_path) {
            Ok(bytes) => {
                deny::parse_lock(&lock_path.display().to_string(), &bytes).map_err(|e| e.message)?
            }
            Err(_) => Vec::new(),
        };
        out.push(Workspace {
            closure: c,
            members: parse_members(&meta.stdout)?,
            lock,
        });
    }
    Ok(out)
}

/// The 1-based line of `manifest` that declares dependency `key`, when it can be found.
pub fn manifest_line(text: &str, key: &str) -> Option<usize> {
    text.lines()
        .position(|l| {
            let t = l.trim_start();
            let after = t
                .strip_prefix(key)
                .or_else(|| t.strip_prefix(&format!("\"{key}\"")));
            let header =
                t.starts_with('[') && t.trim_end().ends_with(&format!("dependencies.{key}]"));
            header || after.is_some_and(|a| a.trim_start().starts_with('=') || a.starts_with('.'))
        })
        .map(|i| i + 1)
}

fn git_rev(source: &str) -> Option<&str> {
    let query = source.split_once('?')?.1;
    let query = query.split('#').next().unwrap_or(query);
    query.split('&').find_map(|kv| kv.strip_prefix("rev="))
}

/// Whether `dir` (or a directory between it and `root`, exclusive) is a git working tree of its own.
fn in_other_working_tree(root: &Path, dir: &Path) -> Option<PathBuf> {
    let mut d = Some(dir);
    while let Some(x) = d {
        if x == root {
            return None;
        }
        if x.join(".git").exists() {
            return Some(x.to_path_buf());
        }
        d = x.parent();
    }
    None
}

fn export_names(rows: &[FoundationRow]) -> BTreeSet<String> {
    rows.iter()
        .filter_map(|r| match &r.pin {
            Pin::Export { revs } => Some(revs.iter().map(|(n, _)| n.clone())),
            _ => None,
        })
        .flatten()
        .collect()
}

/// P-1 over one workspace's member manifests.
pub fn judge_manifests(root: &Path, ws: &Workspace, rows: &[FoundationRow]) -> Vec<Finding> {
    let mut out = Vec::new();
    let root_c = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let exports = export_names(rows);
    for m in &ws.members {
        let text = fs::read_to_string(&m.manifest).unwrap_or_default();
        let rel = m
            .manifest
            .strip_prefix(&root_c)
            .or_else(|_| m.manifest.strip_prefix(root))
            .unwrap_or(&m.manifest);
        for d in &m.deps {
            let key = d.rename.as_deref().unwrap_or(&d.name);
            let line = manifest_line(&text, key).map_or_else(String::new, |l| format!(":{l}"));
            let at = format!(
                "{}{line} ({} workspace, package {}, dependency `{}`)",
                rel.display(),
                ws.closure.as_str(),
                m.name,
                d.name
            );
            let row = suite_row(rows, ws.closure, &d.name);
            if row.is_none()
                && let Some((_, id)) = ROW_REQUIRED.iter().find(|(p, _)| {
                    p.strip_suffix('*')
                        .map_or(*p == d.name, |pre| d.name.starts_with(pre))
                })
            {
                out.push(finding(
                    ROW_INCOMPLETE,
                    &at,
                    format!("`{}` needs its {id} FMT-STACK-1 row with the owner's exact pin; there is none", d.name),
                ));
                continue;
            }
            if let Some(path) = &d.path {
                let p = fs::canonicalize(path).unwrap_or_else(|_| path.clone());
                if !p.starts_with(&root_c) {
                    out.push(finding(
                        ROW_INCOMPLETE,
                        &at,
                        format!(
                            "a path to a sibling working tree: `{}` leaves the repository",
                            path.display()
                        ),
                    ));
                    continue;
                }
                if let Some(tree) = in_other_working_tree(&root_c, &p) {
                    out.push(finding(
                        ROW_INCOMPLETE,
                        &at,
                        format!("a path to a sibling working tree: `{}` is inside the git working tree `{}`", path.display(), tree.display()),
                    ));
                    continue;
                }
                if let Some(r) = row {
                    let vendor = root_c.join(VENDOR);
                    let export = p
                        .strip_prefix(&vendor)
                        .ok()
                        .and_then(|x| x.iter().next())
                        .map(|n| n.to_string_lossy().into_owned());
                    match export {
                        Some(n) if ws.closure == ClosureId::WorkerFsim && exports.contains(&n) => {}
                        Some(n) if ws.closure == ClosureId::WorkerFsim => out.push(finding(
                            ROW_INCOMPLETE,
                            &at,
                            format!("`{VENDOR}/{n}` is no Export rev of a FMT-STACK-1 row, so it is not a locked export"),
                        )),
                        _ => out.push(finding(
                            ROW_INCOMPLETE,
                            &at,
                            format!(
                                "suite path outside worker-fsim: `{}` ({}) must come from its row's pin, or (worker-fsim only) a `{VENDOR}/` export",
                                d.name, r.id
                            ),
                        )),
                    }
                }
                continue;
            }
            let source = d.source.as_deref().unwrap_or("");
            if source.starts_with("git+") {
                let rev = git_rev(source);
                let registered = row.and_then(|r| match &r.pin {
                    Pin::GitRev { pin, .. } => Some(hex_id(&pin.commit)),
                    _ => None,
                });
                match (row, rev, registered) {
                    (_, Some(rev), Some(reg)) if rev == reg => {}
                    (Some(r), rev, reg) => out.push(finding(
                        ROW_INCOMPLETE,
                        &at,
                        format!(
                            "unregistered git revision: `{}` from `{source}` at rev {:?}; {} registers {}",
                            d.name,
                            rev.unwrap_or("(none: a branch or tag is not a pin)"),
                            r.id,
                            reg.unwrap_or_else(|| "no git rev".to_owned())
                        ),
                    )),
                    (None, rev, _) => out.push(finding(
                        ROW_INCOMPLETE,
                        &at,
                        format!("unregistered git revision: `{}` from `{source}` at rev {rev:?} matches no FMT-STACK-1 row", d.name),
                    )),
                }
                continue;
            }
            if let Some(r) = row {
                match &r.pin {
                    Pin::CratesIo { exact } if &d.req == exact => {}
                    Pin::CratesIo { exact } => out.push(finding(
                        ROW_INCOMPLETE,
                        &at,
                        format!(
                            "unpinned suite version: `{}` = \"{}\"; {} pins {exact}",
                            d.name, d.req, r.id
                        ),
                    )),
                    _ => out.push(finding(
                        ROW_INCOMPLETE,
                        &at,
                        format!(
                            "`{}` comes from a registry, but {} pins no crates.io version",
                            d.name, r.id
                        ),
                    )),
                }
            }
        }
    }
    out
}

/// P-1 over one workspace's Cargo.lock: suite packages at their row's exact pin; git sources registered.
pub fn judge_lock(ws: &Workspace, rows: &[FoundationRow], lock_label: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for p in &ws.lock {
        let Some(source) = &p.source else { continue };
        let at = format!(
            "{lock_label} ({} workspace, package {})",
            ws.closure.as_str(),
            p.id()
        );
        match suite_row(rows, ws.closure, &p.name) {
            Some(r) => match &r.pin {
                Pin::CratesIo { exact } => {
                    if p.version != exact.trim_start_matches('=') || !source.starts_with("registry+") {
                        out.push(finding(
                            ROW_INCOMPLETE,
                            &at,
                            format!("`{}` is locked at {} from {source}; {} pins {exact} from crates.io", p.name, p.version, r.id),
                        ));
                    }
                }
                Pin::GitRev { pin, .. } => {
                    let commit = hex_id(&pin.commit);
                    if !(source.starts_with("git+") && source.ends_with(&format!("#{commit}"))) {
                        out.push(finding(ROW_INCOMPLETE, &at, format!("`{}` is locked from {source}; {} registers git rev {commit}", p.name, r.id)));
                    }
                }
                _ => out.push(finding(ROW_INCOMPLETE, &at, format!("`{}` is locked from {source}, which {} does not pin", p.name, r.id))),
            },
            None if source.starts_with("git+") => out.push(finding(
                ROW_INCOMPLETE,
                &at,
                format!("unregistered git revision: git-sourced `{}` ({source}) matches no FMT-STACK-1 row", p.name),
            )),
            None => {}
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------ export trees

fn object_id(kind: &str, body: &[u8], sha256_format: bool) -> Vec<u8> {
    let mut bytes = format!("{kind} {}\0", body.len()).into_bytes();
    bytes.extend_from_slice(body);
    if sha256_format {
        sha256::digest(&bytes).to_vec()
    } else {
        sha1::digest(&bytes).to_vec()
    }
}

#[cfg(unix)]
fn link_bytes(p: &Path) -> Result<Vec<u8>, String> {
    use std::os::unix::ffi::OsStrExt;
    fs::read_link(p)
        .map(|t| t.as_os_str().as_bytes().to_vec())
        .map_err(|e| format!("{}: {e}", p.display()))
}

#[cfg(not(unix))]
fn link_bytes(p: &Path) -> Result<Vec<u8>, String> {
    fs::read_link(p)
        .map(|t| t.to_string_lossy().into_owned().into_bytes())
        .map_err(|e| format!("{}: {e}", p.display()))
}

#[cfg(unix)]
fn executable(m: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    m.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn executable(_: &fs::Metadata) -> bool {
    false
}

/// The raw tree-object id of `dir` under git's rules (None for a directory with no files, which git does not store).
fn tree_raw(dir: &Path, sha256_format: bool) -> Result<Option<Vec<u8>>, String> {
    let mut entries: Vec<(Vec<u8>, &'static str, Vec<u8>)> = Vec::new();
    let rd = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for e in rd {
        let e = e.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = e.file_name().to_string_lossy().into_owned();
        if name == ".git" {
            continue;
        }
        let p = e.path();
        let m = fs::symlink_metadata(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        if m.file_type().is_symlink() {
            entries.push((
                name.into_bytes(),
                "120000",
                object_id("blob", &link_bytes(&p)?, sha256_format),
            ));
        } else if m.is_dir() {
            if let Some(id) = tree_raw(&p, sha256_format)? {
                // Git orders a tree's entries by name, a subtree's name compared as if it ended in '/'.
                let mut key = name.into_bytes();
                key.push(b'/');
                entries.push((key, "40000", id));
            }
        } else {
            let body = fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let mode = if executable(&m) { "100755" } else { "100644" };
            entries.push((
                name.into_bytes(),
                mode,
                object_id("blob", &body, sha256_format),
            ));
        }
    }
    if entries.is_empty() {
        return Ok(None);
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut body = Vec::new();
    for (key, mode, id) in &entries {
        let name = if *mode == "40000" {
            &key[..key.len() - 1]
        } else {
            &key[..]
        };
        body.extend_from_slice(mode.as_bytes());
        body.push(b' ');
        body.extend_from_slice(name);
        body.push(0);
        body.extend_from_slice(id);
    }
    Ok(Some(object_id("tree", &body, sha256_format)))
}

/// The git tree id (lowercase hex) of `dir`'s files and modes, SHA-256 or SHA-1.
pub fn tree_id(dir: &Path, sha256_format: bool) -> Result<String, String> {
    let raw = match tree_raw(dir, sha256_format)? {
        Some(id) => id,
        None => object_id("tree", b"", sha256_format),
    };
    Ok(raw.iter().map(|b| format!("{b:02x}")).collect())
}

fn gitattributes_naming_export(dir: &Path) -> Option<PathBuf> {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() && e.file_name() != ".git" {
                stack.push(p);
            } else if e.file_name() == ".gitattributes"
                && fs::read_to_string(&p)
                    .is_ok_and(|t| t.contains("export-ignore") || t.contains("export-subst"))
            {
                return Some(p);
            }
        }
    }
    None
}

/// Every Export rev's `worker-fsim/vendor/<name>/` must reproduce its pinned tree id (B3D-WP-00-32 (2)). Nothing is
/// checked while the worker-fsim workspace does not exist.
pub fn judge_exports(root: &Path, rows: &[FoundationRow]) -> Vec<Finding> {
    let mut out = Vec::new();
    if !root.join("worker-fsim").is_dir() {
        return out;
    }
    for r in rows {
        let Pin::Export { revs } = &r.pin else {
            continue;
        };
        for (name, pin) in revs {
            let at = format!(
                "{} ({}) export `{VENDOR}/{name}`",
                r.id,
                hex_id(&pin.commit)
            );
            let dir = root.join(VENDOR).join(name);
            if !dir.is_dir() {
                out.push(finding(
                    ROW_INCOMPLETE,
                    &at,
                    "the export directory is missing",
                ));
                continue;
            }
            if let Some(attr) = gitattributes_naming_export(&dir) {
                out.push(finding(
                    ROW_INCOMPLETE,
                    &at,
                    format!("`{}` names export-ignore or export-subst: the export is not the rev's tree", attr.display()),
                ));
                continue;
            }
            match tree_id(&dir, matches!(pin.tree, GitObjectId::Sha256(_))) {
                Ok(t) if t == hex_id(&pin.tree) => {}
                Ok(t) => out.push(finding(
                    ROW_INCOMPLETE,
                    &at,
                    format!("the directory's tree id is {t}, the pin's is {}: a file or mode differs from the rev's export", hex_id(&pin.tree)),
                )),
                Err(e) => out.push(finding(ROW_INCOMPLETE, &at, format!("cannot hash the export: {e}"))),
            }
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------ git (P-10)

/// Why a git pin did not verify: refused (529), or not checked for want of the network (exit 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    Refused(String),
    Unchecked(String),
}

/// The git runner: isolated from user and system config, never prompting, optionally limited to some protocols.
#[derive(Debug, Clone)]
pub struct Git {
    /// `GIT_ALLOW_PROTOCOL` (e.g. "file"): any other transport is refused by git before connecting.
    pub allow_protocol: Option<String>,
    pub temp: PathBuf,
}

impl Default for Git {
    fn default() -> Self {
        Git {
            allow_protocol: None,
            temp: std::env::temp_dir().join("fforest-xtask-pins"),
        }
    }
}

static FRESH: AtomicU64 = AtomicU64::new(0);

/// Whether git's `err` from reaching `remote` is a network failure (so the pin goes unchecked, exit 5) rather than a
/// refusal; a local remote never is.
pub fn network_failure(remote: &str, err: &str) -> bool {
    let local = remote.starts_with("file://") || Path::new(remote).exists();
    !local && NETWORK.iter().any(|n| err.contains(n))
}

const NETWORK: &[&str] = &[
    "Could not resolve host",
    "Temporary failure in name resolution",
    "unable to access",
    "Failed to connect",
    "Connection refused",
    "Connection timed out",
    "Network is unreachable",
    "Could not read from remote repository",
    "transport '",
];

/// What git sets for a hook (and a caller may export) to name one repository. A command aimed at another repository
/// with `-C` still obeys them, so a fixture's `git add` would stage into the caller's index.
const ONE_REPOSITORY: [&str; 6] = [
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_WORK_TREE",
];

impl Git {
    pub fn cmd(&self) -> Command {
        let mut c = Command::new("git");
        for name in ONE_REPOSITORY {
            c.env_remove(name);
        }
        c.env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            // A replace ref must never stand a fixture object in for a pinned one.
            .env("GIT_NO_REPLACE_OBJECTS", "1");
        if let Some(p) = &self.allow_protocol {
            c.env("GIT_ALLOW_PROTOCOL", p);
        }
        c
    }

    fn run(&self, dir: &Path, args: &[&str]) -> Result<String, String> {
        let out = self
            .cmd()
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
        }
    }

    fn fresh_dir(&self, tag: &str) -> Result<PathBuf, String> {
        let n = FRESH.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = self
            .temp
            .join(format!("{tag}-{}-{nanos}-{n}", std::process::id()));
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(dir)
    }

    /// The commit's tree in `repo`, after checking the commit is there.
    fn tree_of(&self, repo: &Path, commit: &str, whence: &str) -> Result<String, Check> {
        self.run(repo, &["cat-file", "-e", &format!("{commit}^{{commit}}")])
            .map_err(|_| Check::Refused(format!("commit {commit} is not in {whence}")))?;
        self.run(repo, &["rev-parse", &format!("{commit}^{{tree}}")])
            .map_err(Check::Refused)
    }

    /// RemoteRef: a fresh `--no-local` bare clone of `remote` must have `refname`, reach `commit` from it, and give
    /// `tree`.
    pub fn remote_ref(
        &self,
        remote: &str,
        refname: &str,
        commit: &str,
        tree: &str,
    ) -> Result<(), Check> {
        struct TempDirGuard(PathBuf);
        impl Drop for TempDirGuard {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let dir = self.fresh_dir("clone").map_err(Check::Refused)?;
        let _guard = TempDirGuard(dir.clone());
        let http = remote.starts_with("https://") || remote.starts_with("http://");
        let branch_ref = refname.starts_with("refs/heads/");
        let clone = |filter: Option<&str>| {
            let mut args = vec!["clone", "--quiet", "--bare", "--no-local", "--no-hardlinks"];
            if let Some(f) = filter {
                args.push(f);
            }
            if http && branch_ref {
                args.push("--no-tags");
            }
            args.push(remote);
            self.cmd()
                .args(&args)
                .arg(&dir)
                .output()
                .map_err(|e| Check::Refused(format!("git clone: {e}")))
        };
        let mut out = clone(http.then_some("--filter=tree:0"))?;
        if http && !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            if err.to_ascii_lowercase().contains("filter") {
                let _ = fs::remove_dir_all(&dir);
                out = clone(Some("--filter=blob:none"))?;
                if !out.status.success()
                    && String::from_utf8_lossy(&out.stderr)
                        .to_ascii_lowercase()
                        .contains("filter")
                {
                    let _ = fs::remove_dir_all(&dir);
                    out = clone(None)?;
                }
            }
        }
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            return Err(if network_failure(remote, &err) {
                Check::Unchecked(format!("{remote} could not be reached ({err})"))
            } else {
                Check::Refused(format!("a fresh clone of {remote} failed: {err}"))
            });
        }
        let got = self.tree_of(&dir, commit, &format!("a fresh clone of {remote}"))?;
        self.run(
            &dir,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{refname}^{{commit}}"),
            ],
        )
        .map_err(|_| Check::Refused(format!("{remote} has no ref `{refname}`")))?;
        self.run(&dir, &["merge-base", "--is-ancestor", commit, refname])
            .map_err(|_| {
                Check::Refused(format!(
                    "commit {commit} is not reachable from `{refname}` of {remote}"
                ))
            })?;
        if got != tree {
            return Err(Check::Refused(format!(
                "commit {commit} has tree {got}, the row says {tree}"
            )));
        }
        Ok(())
    }

    /// Bundle: the file's SHA-256 first, then `git bundle verify` and a fetch in an empty repository of the pin's
    /// object format, which must yield `commit` with `tree`.
    pub fn bundle(
        &self,
        file: &Path,
        sha: &str,
        commit: &str,
        tree: &str,
        sha256_format: bool,
    ) -> Result<(), Check> {
        struct TempDirGuard(PathBuf);
        impl Drop for TempDirGuard {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let bytes = fs::read(file).map_err(|e| {
            Check::Refused(format!(
                "bundle `{}` cannot be read ({e}); the lead places the owner's bundle there",
                file.display()
            ))
        })?;
        let got = sha256::hex(&bytes);
        if got != sha {
            return Err(Check::Refused(format!(
                "bundle `{}` has SHA-256 {got}, the row says {sha}",
                file.display()
            )));
        }
        let dir = self.fresh_dir("bundle").map_err(Check::Refused)?;
        let _guard = TempDirGuard(dir.clone());
        let format = if sha256_format {
            "--object-format=sha256"
        } else {
            "--object-format=sha1"
        };
        self.run(&dir, &["init", "--quiet", "--bare", format])
            .map_err(Check::Refused)?;
        let file_s = file.to_string_lossy();
        self.run(&dir, &["bundle", "verify", "--quiet", &file_s])
            .map_err(|e| {
                Check::Refused(format!(
                    "git bundle verify `{}` failed in an empty repository: {e}",
                    file.display()
                ))
            })?;
        // Fetch every ref the bundle lists (it may carry HEAD as well as, or instead of, refs/*).
        let heads = self
            .run(&dir, &["bundle", "list-heads", &file_s])
            .map_err(Check::Refused)?;
        let mut fetch: Vec<String> = vec!["fetch".into(), "--quiet".into(), file_s.to_string()];
        fetch.extend(
            heads
                .lines()
                .filter_map(|l| l.split_whitespace().nth(1))
                .enumerate()
                .map(|(i, r)| format!("+{r}:refs/bundle/{i}")),
        );
        let fetch: Vec<&str> = fetch.iter().map(String::as_str).collect();
        self.run(&dir, &fetch).map_err(|e| {
            Check::Refused(format!("fetching from `{}` failed: {e}", file.display()))
        })?;
        let got = self.tree_of(&dir, commit, &format!("bundle `{}`", file.display()))?;
        if got != tree {
            return Err(Check::Refused(format!(
                "commit {commit} has tree {got}, the row says {tree}"
            )));
        }
        Ok(())
    }
}

/// One git pin's P-10 status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinStatus {
    pub row: String,
    /// The Export rev name, for Export rows.
    pub name: Option<String>,
    pub commit: String,
    /// `retrievable`, `candidate` (Unverified: local unpublished commit), `unchecked` (network) or `refused`.
    pub status: &'static str,
}

/// P-10 over every git pin of the stack lock.
pub fn judge_git_pins(
    root: &Path,
    rows: &[FoundationRow],
    git: &Git,
) -> (Vec<Finding>, Vec<PinStatus>) {
    let mut findings = Vec::new();
    let mut statuses = Vec::new();
    let mut remote_cache: BTreeMap<(String, String, String, String), Result<(), Check>> =
        BTreeMap::new();
    for r in rows {
        if let Pin::GitRev { pin, fallback } = &r.pin {
            if pin.tag.as_deref().is_none_or(|t| t.trim().is_empty()) {
                findings.push(finding(
                    ROW_INCOMPLETE,
                    &r.id,
                    "a git rev row needs `tag` (or \"untagged\") and a fallback (P-1)",
                ));
            }
            if fallback.trim().is_empty() {
                findings.push(finding(
                    ROW_INCOMPLETE,
                    &r.id,
                    "a git rev row needs a `fallback` (P-1)",
                ));
            }
        }
        let named: Vec<(Option<String>, &GitPin)> = match &r.pin {
            Pin::Export { revs } => revs.iter().map(|(n, p)| (Some(n.clone()), p)).collect(),
            other => other.git_pins().into_iter().map(|p| (None, p)).collect(),
        };
        for (name, pin) in named {
            let commit = hex_id(&pin.commit);
            let tree = hex_id(&pin.tree);
            let at = format!(
                "{}{} ({commit})",
                r.id,
                name.as_ref()
                    .map_or_else(String::new, |n| format!(" rev `{n}`"))
            );
            let sha256_format = matches!(pin.commit, GitObjectId::Sha256(_));
            let mut status = "retrievable";
            if sha256_format != matches!(pin.tree, GitObjectId::Sha256(_)) {
                findings.push(finding(
                    UNRETRIEVABLE,
                    &at,
                    "commit and tree ids are of different hash algorithms",
                ));
                status = "refused";
            } else {
                let checked = match &pin.retrieval {
                    Retrieval::Unverified => {
                        status = "candidate";
                        if r.admitted.is_some() {
                            findings.push(finding(UNRETRIEVABLE, &at, "admitted at an Unverified pin (local unpublished commit): push it to a named ref or bundle it"));
                        }
                        Ok(())
                    }
                    Retrieval::RemoteRef { remote, refname } => {
                        let key = (
                            remote.clone(),
                            refname.clone(),
                            commit.clone(),
                            tree.clone(),
                        );
                        remote_cache
                            .entry(key)
                            .or_insert_with(|| git.remote_ref(remote, refname, &commit, &tree))
                            .clone()
                    }
                    Retrieval::Bundle { sha256: s, .. } => {
                        let hex: String = s.0.iter().map(|b| format!("{b:02x}")).collect();
                        git.bundle(
                            &root.join(BUNDLES).join(format!("{hex}.bundle")),
                            &hex,
                            &commit,
                            &tree,
                            sha256_format,
                        )
                    }
                };
                match checked {
                    Ok(()) => {}
                    Err(Check::Refused(m)) => {
                        findings.push(finding(UNRETRIEVABLE, &at, m));
                        status = "refused";
                    }
                    Err(Check::Unchecked(m)) => {
                        eprintln!("check-pins: unchecked: {at}: {m}");
                        status = "unchecked";
                    }
                }
            }
            statuses.push(PinStatus {
                row: r.id.clone(),
                name,
                commit,
                status,
            });
        }
    }
    (findings, statuses)
}

// ------------------------------------------------------------------------------------------------ the check

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub workspaces: usize,
    pub members: usize,
    pub lock_packages: usize,
    pub pins: Vec<PinStatus>,
    pub findings: Vec<Finding>,
}

impl Outcome {
    /// 8 on a refusal, else 5 when a pin went unchecked, else 0.
    pub fn exit(&self) -> u8 {
        if !self.findings.is_empty() {
            EXIT_CODE
        } else if self.pins.iter().any(|p| p.status == "unchecked") {
            5
        } else {
            0
        }
    }
}

/// Judge the tree at `root`: its stack lock, workspaces (given, or loaded with cargo metadata) and git pins.
pub fn evaluate(root: &Path, stack_bytes: &[u8], workspaces: &[Workspace], git: &Git) -> Outcome {
    let mut o = Outcome::default();
    let rows = match toml::parse(stack::LOCK, stack_bytes)
        .map_err(|v| finding(v.code, stack::LOCK, v.to_string()))
        .and_then(|doc| {
            stack::decode(&doc)
                .map_err(|e| finding(e.code, format!("{} {}", stack::LOCK, e.at), e.message))
        }) {
        Ok(lock) => lock.foundations,
        Err(f) => {
            o.findings.push(f);
            return o;
        }
    };
    for ws in workspaces {
        let rel = workspace_root(ws.closure).unwrap_or("");
        let lock_label = if rel.is_empty() {
            "Cargo.lock".to_owned()
        } else {
            format!("{rel}/Cargo.lock")
        };
        o.findings.extend(judge_manifests(root, ws, &rows));
        o.findings.extend(judge_lock(ws, &rows, &lock_label));
        o.members += ws.members.len();
        o.lock_packages += ws.lock.len();
    }
    o.workspaces = workspaces.len();
    o.findings.extend(judge_exports(root, &rows));
    let (f, pins) = judge_git_pins(root, &rows, git);
    o.findings.extend(f);
    o.pins = pins;
    o
}

pub fn json_report(o: &Outcome) -> Vec<u8> {
    let s = |x: &str| p8::Value::Str(x.to_owned());
    let obj = |kv: Vec<(&str, p8::Value)>| {
        p8::Value::Object(
            kv.into_iter()
                .map(|(k, v)| (k.to_owned(), v))
                .collect::<BTreeMap<_, _>>(),
        )
    };
    let status = match o.exit() {
        0 => "ok",
        5 => "unchecked",
        _ => "refused",
    };
    let findings = o
        .findings
        .iter()
        .map(|f| {
            obj(vec![
                ("code", p8::Value::Int(i128::from(f.code))),
                ("at", s(&f.at)),
                ("message", s(&f.message)),
            ])
        })
        .collect();
    let pins = o
        .pins
        .iter()
        .map(|p| {
            obj(vec![
                ("row", s(&p.row)),
                ("name", p.name.as_deref().map_or(p8::Value::Null, s)),
                ("commit", s(&p.commit)),
                ("status", s(p.status)),
            ])
        })
        .collect();
    let v = obj(vec![
        ("check", s("check-pins")),
        ("status", s(status)),
        ("workspaces", p8::Value::Int(o.workspaces as i128)),
        ("members", p8::Value::Int(o.members as i128)),
        ("lock_packages", p8::Value::Int(o.lock_packages as i128)),
        ("pins", p8::Value::Array(pins)),
        ("findings", p8::Value::Array(findings)),
    ]);
    p8::encode(&v).unwrap_or_default()
}

pub fn report(o: &Outcome) -> String {
    let mut out = String::new();
    for p in &o.pins {
        let name = p
            .name
            .as_ref()
            .map_or_else(String::new, |n| format!(" rev {n}"));
        let note = if p.status == "candidate" {
            " (local unpublished commit)"
        } else {
            ""
        };
        out.push_str(&format!(
            "pin {}{name} {} {}{note}\n",
            p.row, p.commit, p.status
        ));
    }
    let count = |s: &str| o.pins.iter().filter(|p| p.status == s).count();
    let status = match o.exit() {
        0 => "ok".to_owned(),
        5 => "unchecked (network unavailable; this never passes)".to_owned(),
        _ => format!("{} refusals", o.findings.len()),
    };
    out.push_str(&format!(
        "check-pins: {status}: {} workspaces, {} members, {} lock packages, {} git pins ({} retrievable, {} candidate, {} unchecked)\n",
        o.workspaces,
        o.members,
        o.lock_packages,
        o.pins.len(),
        count("retrievable"),
        count("candidate"),
        count("unchecked")
    ));
    out
}

/// `xtask check-pins [--root DIR] [--offline] [--json]`: 0 clean, 8 on any 518/529, 5 when a RemoteRef went unchecked
/// (or an input cannot be read), 2 usage. `--offline` limits git to `file` transport, so remote rows go unchecked.
pub fn check_command(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let (mut json, mut git) = (false, Git::default());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (a.as_str(), it.as_slice().first()) {
            ("--json", _) => json = true,
            ("--offline", _) => git.allow_protocol = Some("file".to_owned()),
            ("--root", Some(v)) => {
                root = PathBuf::from(v);
                it.next();
            }
            _ => {
                eprintln!("usage: xtask check-pins [--root DIR] [--offline] [--json]");
                return 2;
            }
        }
    }
    let stack_bytes = match fs::read(root.join(stack::LOCK)) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("check-pins: `{}`: {e}", root.join(stack::LOCK).display());
            return 5;
        }
    };
    let workspaces = match load_workspaces(&root) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("check-pins: {e}");
            return 5;
        }
    };
    let o = evaluate(&root, &stack_bytes, &workspaces, &git);
    if json {
        println!("{}", String::from_utf8_lossy(&json_report(&o)));
    } else {
        print!("{}", report(&o));
    }
    for f in &o.findings {
        eprintln!("check-pins: {f}");
    }
    o.exit()
}

#[cfg(test)]
mod tests;
