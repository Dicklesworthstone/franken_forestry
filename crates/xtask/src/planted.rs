//! §30.11/§31.10 planted negatives: `tests/planted/` and `xtask planted` (BD-020, layer T; the last `xtask ci` step,
//! B3D-WP-00-22, B3D-WP-00-35).
//!
//! A fixture is the directory `tests/planted/<id>/`:
//! - `expect.toml`: `description`, `owner_bead`, `check` (the owning `xtask` subcommand; `ci` for the clean-tree
//!   control), `code` (the owning refusal; absent for a positive control), `exit` (the owning check's), and
//!   optionally `needle` (text the owning refusal line must also contain; for a positive control, the owner's output),
//!   `args` (an extra run of the owning check with these arguments, such as check-licences `--artifact` mode, after
//!   the CI steps), `relock` (workspace directories, "" for main, whose Cargo.lock is rewritten offline after the
//!   overlay), `test_args` (arguments to step 3, `cargo test --locked --offline <test_args>` in main) and `pending`
//!   (the bead whose check lands later; such a fixture may leave `code` out until that bead activates it);
//! - overlay files, using the BD-004 e2e grammar: `<path>.plant` replaces or adds `<path>`; `<path>.edit` lists exact
//!   replacements applied to `<path>` in order: `@@ after` (optional; one whole line that occurs once, the search
//!   starts there), `@@ old`, `@@ new`, `@@ end`, and without an anchor the old text must occur exactly once. No
//!   fixture file is a `Cargo.toml` or `.rs`, so the clean tree's own scans never see one;
//! - `origin/` and `origin-local/` (optional, `.plant` files): a git repository built for the run with one commit
//!   on `main`, and a second on `local-only` that `main` does not reach, under a fixed identity and date so the ids
//!   are deterministic. `{{origin}}`, `{{origin_commit}}`, `{{origin_tree}}`, `{{local_commit}}` and `{{local_tree}}`
//!   in overlay text and `args` are replaced with its path and ids;
//! - `cargo_home/` (optional): copied and used as `CARGO_HOME` for every step (a registry cache of `.crate` files).
//!
//! For every active fixture the runner copies the clean tree (the files `git ls-files --cached --others
//! --exclude-standard` lists, less the archives in [`NOT_COPIED`]) to `target/planted/scratch/<run>/<id>/`, applies
//! the fixture, commits the result in a fresh repository there (check-names reads `git ls-files`), runs `xtask ci`
//! steps 1–2 ([`crate::ci::order`]; every step runs), then the owner's extra run and step 3 when declared. A refusal
//! fixture passes iff the run's exit (its first failing step's) is nonzero and the owner's last run exits as
//! declared with a refusal line carrying its code (and needle). A positive control passes iff every step exits 0.
//! A pending fixture is reported `pending` and never run; once its owner bead is closed in `.beads/issues.jsonl`
//! (matched by `external_ref`) it is a `fail`. One P-8 line per fixture goes to `target/planted/results.ndjson`
//! and stdout; `xtask planted` exits 0 iff no line is a `fail`, else 8. Only the per-fixture step logs
//! (`<id>.log`) survive a completed run. Source files other than manifests and locks can be hard-linked into
//! the scratch tree. Cargo gets a private target per fixture, seeded only with copies of registry dependencies.

mod registry;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{ci, close_reasons, p8, pins, toml};

pub const DIR: &str = "tests/planted";
pub const RESULTS: &str = "target/planted/results.ndjson";
pub const SCRATCH: &str = "target/planted/scratch";
pub const BEADS: &str = ".beads/issues.jsonl";
/// Staged git history bundle written by e2e scripts when running under rch (which omits `.git`), so scratch
/// repositories can resolve historical gate-record commits during `xtask check-close-reasons`.
pub const HISTORY_BUNDLE: &str = "e2e/logs/tracker/history.bundle";
pub const EXIT: u8 = 8;
pub const LOAD_EXIT: u8 = 5;
/// Tracked archives no check reads (planning history, review rounds, MOR runs), left out of scratch trees.
pub const NOT_COPIED: [&str; 10] = [
    ".mor/",
    "planning/snapshots/",
    "planning/reviews/",
    "planning/brenner/",
    "planning/repro/",
    "planning/research/",
    "planning/mor_case_parts/",
    "planning/idea_wizard/",
    "e2e/logs/",
    "tests/planted/",
];
/// Files this large are hard-linked rather than copied (the tracker export, the plan, the decision log).
pub const LINK_MIN: u64 = 1 << 20;
/// The fixed identity and date of every commit the runner makes.
const GIT_WHO: &str = "planted";
const GIT_MAIL: &str = "fixture@example.invalid";
const GIT_DATE: &str = "@1000000000 +0000";

// ------------------------------------------------------------------------------------------------ expect.toml

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Expect {
    pub description: String,
    pub owner_bead: String,
    pub check: String,
    pub code: Option<u16>,
    pub exit: u8,
    pub needle: Option<String>,
    pub args: Vec<String>,
    pub relock: Vec<String>,
    pub test_args: Vec<String>,
    pub pending: Option<String>,
}

const KEYS: [&str; 10] = [
    "description",
    "owner_bead",
    "check",
    "code",
    "exit",
    "needle",
    "args",
    "relock",
    "test_args",
    "pending",
];

pub fn is_bead(s: &str) -> bool {
    s.strip_prefix("BD-")
        .is_some_and(|n| n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Decode a fixture's expect.toml (§30.6 TOML subset).
pub fn parse_expect(file: &str, bytes: &[u8]) -> Result<Expect, String> {
    let doc = toml::parse(file, bytes).map_err(|v| v.to_string())?;
    let t = &doc.root;
    if let Some((k, _)) = t.entries.iter().find(|(k, _)| !KEYS.contains(&k.as_str())) {
        return Err(format!("{file}: unexpected key `{k}`"));
    }
    let text = |k: &str| match t.get(k) {
        None => Ok(None),
        Some(toml::Value::Str(s)) => Ok(Some(s.clone())),
        Some(_) => Err(format!("{file}: `{k}` must be a string")),
    };
    let need = |k: &str| text(k)?.ok_or_else(|| format!("{file}: `{k}` is missing"));
    let list = |k: &str| match t.get(k) {
        None => Ok(Vec::new()),
        Some(toml::Value::Array(items)) => items
            .iter()
            .map(|v| match v {
                toml::Value::Str(s) => Ok(s.clone()),
                _ => Err(format!("{file}: `{k}` entries must be strings")),
            })
            .collect(),
        Some(_) => Err(format!("{file}: `{k}` must be an array of strings")),
    };
    let int = |k: &str| match t.get(k) {
        None => Ok(None),
        Some(toml::Value::Int(n)) => Ok(Some(*n)),
        Some(_) => Err(format!("{file}: `{k}` must be an integer")),
    };
    let owner_bead = need("owner_bead")?;
    if !is_bead(&owner_bead) {
        return Err(format!(
            "{file}: `owner_bead` {owner_bead:?} is not a BD-NNN id"
        ));
    }
    let pending = text("pending")?;
    if let Some(p) = &pending
        && !is_bead(p)
    {
        return Err(format!("{file}: `pending` {p:?} is not a BD-NNN id"));
    }
    let code = match int("code")? {
        None => None,
        Some(n @ 100..=999) => Some(n as u16),
        Some(n) => return Err(format!("{file}: `code` {n} is not a refusal code")),
    };
    let exit = match int("exit")? {
        Some(n @ 0..=255) => n as u8,
        Some(n) => return Err(format!("{file}: `exit` {n} is out of range")),
        None => return Err(format!("{file}: `exit` is missing")),
    };
    if pending.is_some() {
        if exit == 0 {
            return Err(format!("{file}: a pending negative needs a nonzero `exit`"));
        }
    } else if code.is_some() == (exit == 0) {
        return Err(format!(
            "{file}: a refusal `code` needs a nonzero `exit`, and a positive control (no `code`) exit 0"
        ));
    }
    let check = need("check")?;
    if check != "ci" && !check.starts_with(|c: char| c.is_ascii_lowercase()) {
        return Err(format!(
            "{file}: `check` {check:?} is not an xtask subcommand"
        ));
    }
    Ok(Expect {
        description: need("description")?,
        owner_bead,
        check,
        code,
        exit,
        needle: text("needle")?,
        args: list("args")?,
        relock: list("relock")?,
        test_args: list("test_args")?,
        pending,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixture {
    pub id: String,
    pub dir: PathBuf,
    pub expect: Expect,
}

/// A fixture that could not be read: its id and why.
pub type Malformed = (String, String);

/// Load one fixture directory at `dir` under identifier `id`.
pub fn load_fixture_dir(dir: &Path, id: &str) -> Result<Fixture, String> {
    let file = format!("{}/expect.toml", dir.display());
    let bytes = fs::read(dir.join("expect.toml")).map_err(|e| format!("{file}: {e}"))?;
    let expect = parse_expect(&file, &bytes)?;
    overlay_files(dir)?;
    Ok(Fixture {
        id: id.to_owned(),
        dir: dir.to_path_buf(),
        expect,
    })
}

/// The fixtures under `root/tests/planted`, sorted by id.
pub fn load_fixtures(root: &Path) -> Result<Vec<Result<Fixture, Malformed>>, String> {
    let base = root.join(DIR);
    let mut ids: Vec<String> = fs::read_dir(&base)
        .map_err(|e| format!("{DIR}: {e}"))?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    ids.sort();
    Ok(ids
        .into_iter()
        .map(|id| {
            let dir = base.join(&id);
            let file = format!("{DIR}/{id}/expect.toml");
            fs::read(dir.join("expect.toml"))
                .map_err(|e| format!("{file}: {e}"))
                .and_then(|b| parse_expect(&file, &b))
                .and_then(|expect| overlay_files(&dir).map(|_| expect))
                .map(|expect| Fixture {
                    id: id.clone(),
                    dir,
                    expect,
                })
                .map_err(|m| (id, m))
        })
        .collect())
}

// ------------------------------------------------------------------------------------------------ trees

fn slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// The files under `dir`, relative and sorted, skipping any directory for which `skip_dir` returns true before
/// descending into it.
pub fn files_under_pruned(dir: &Path, mut skip_dir: impl FnMut(&str) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![PathBuf::new()];
    while let Some(rel) = stack.pop() {
        for e in fs::read_dir(dir.join(&rel)).into_iter().flatten().flatten() {
            let child = rel.join(e.file_name());
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                let s = slash(&child);
                if !skip_dir(&s) {
                    stack.push(child);
                }
            } else {
                out.push(slash(&child));
            }
        }
    }
    out.sort();
    out
}

/// The files under `dir`, relative and sorted.
pub fn files_under(dir: &Path) -> Vec<String> {
    files_under_pruned(dir, |_| false)
}

const SPECIAL: [&str; 4] = ["expect.toml", "origin/", "origin-local/", "cargo_home/"];

/// A fixture's overlay files (all but expect.toml, origin/, origin-local/ and cargo_home/), each a `.plant` or
/// `.edit`.
pub fn overlay_files(dir: &Path) -> Result<Vec<String>, String> {
    let files: Vec<String> = files_under(dir)
        .into_iter()
        .filter(|f| {
            !SPECIAL
                .iter()
                .any(|s| f == s || (s.ends_with('/') && f.starts_with(s)))
        })
        .collect();
    if let Some(bad) = files
        .iter()
        .find(|f| !f.ends_with(".plant") && !f.ends_with(".edit"))
    {
        return Err(format!("{bad} is neither a .plant nor an .edit"));
    }
    Ok(files)
}

/// Whether a tracked path belongs in a scratch tree.
pub fn copied(path: &str) -> bool {
    let beads_archive = path
        .strip_prefix("planning/beads/")
        .is_some_and(|rest| rest.contains('/'));
    !beads_archive
        && !path.starts_with(".rch-tmp/")
        && !NOT_COPIED.iter().any(|p| path.starts_with(p))
}

/// The clean tree's files: tracked plus untracked-unignored (what `git add -A` would commit), or, without a
/// repository, every file outside `target/` and hidden directories other than `.beads` and `.github`.
pub fn tree_files(root: &Path) -> Vec<String> {
    let root_canon = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut cmd = Command::new("git");
    if let Some(parent) = root_canon.parent() {
        cmd.env("GIT_CEILING_DIRECTORIES", parent);
    }
    let listed = cmd
        .arg("-C")
        .arg(&root_canon)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()
        .ok()
        .filter(|o| o.status.success());
    let all: Vec<String> = match listed {
        Some(o) => String::from_utf8_lossy(&o.stdout)
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect(),
        None => files_under_pruned(root, |d| {
            let top = d.split('/').next().unwrap_or("");
            d.split('/').any(|c| c == "target")
                || (top.starts_with('.') && top != ".beads" && top != ".github")
                || NOT_COPIED
                    .iter()
                    .any(|p| d == p.trim_end_matches('/') || d.starts_with(p))
        }),
    };
    let mut out: Vec<String> = all
        .into_iter()
        .filter(|p| copied(p) && root.join(p).is_file())
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Copy the clean tree at `root` to `to`; returns the file count.
pub fn copy_tree(root: &Path, to: &Path) -> Result<usize, String> {
    let files = tree_files(root);
    for rel in &files {
        let (src, dest) = (root.join(rel), to.join(rel));
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{rel}: {e}"))?;
        }
        let name = rel.rsplit('/').next().unwrap_or(rel);
        let linked =
            name != "Cargo.toml" && name != "Cargo.lock" && fs::hard_link(&src, &dest).is_ok();
        if !linked {
            fs::copy(&src, &dest).map_err(|e| format!("{rel}: {e}"))?;
            if let Ok(mtime) = fs::metadata(&src).and_then(|m| m.modified())
                && let Ok(f) = fs::File::options().write(true).open(&dest)
            {
                let _ = f.set_modified(mtime);
            }
        }
    }
    Ok(files.len())
}

/// Replace `path` with `bytes` through a new file renamed over it, so a hard-linked original is never written.
pub fn replace_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".planted-tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// One `.edit` block: an optional anchor line, the old text and its replacement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub after: Option<String>,
    pub old: String,
    pub new: String,
}

/// Parse an `.edit` file.
pub fn parse_edits(spec: &str) -> Result<Vec<Edit>, String> {
    let mut out = Vec::new();
    let (mut after, mut old, mut new) = (None, None, None);
    let mut mode = "";
    let mut buf: Vec<&str> = Vec::new();
    for line in spec.lines() {
        let Some(tag) = line.strip_prefix("@@ ") else {
            buf.push(line);
            continue;
        };
        let body = buf.join("\n");
        buf.clear();
        match mode {
            "after" => after = Some(body),
            "old" => old = Some(body),
            "new" => new = Some(body),
            _ => {}
        }
        match tag {
            "end" => {
                out.push(Edit {
                    after: after.take(),
                    old: old.take().ok_or("an @@ end without @@ old")?,
                    new: new.take().ok_or("an @@ end without @@ new")?,
                });
                mode = "";
            }
            "after" | "old" | "new" => mode = tag,
            other => return Err(format!("unknown tag `@@ {other}`")),
        }
    }
    if !mode.is_empty() || old.is_some() {
        return Err("the last block has no @@ end".to_owned());
    }
    Ok(out)
}

/// Apply edits to `text`.
pub fn apply_edits(text: &str, edits: &[Edit]) -> Result<String, String> {
    let mut text = text.to_owned();
    for e in edits {
        let start = match &e.after {
            Some(a) => {
                let needle = format!("\n{a}\n");
                if text.matches(&needle).count() != 1 {
                    return Err(format!("anchor {a:?} does not occur exactly once"));
                }
                text.find(&needle).map_or(0, |i| i + 1)
            }
            None => {
                let n = text.matches(&e.old).count();
                if n != 1 {
                    return Err(format!("{:?} occurs {n} times, not once", e.old));
                }
                0
            }
        };
        let at = start
            + text[start..]
                .find(&e.old)
                .ok_or_else(|| format!("{:?} not found after its anchor", e.old))?;
        text.replace_range(at..at + e.old.len(), &e.new);
    }
    Ok(text)
}

/// `{{name}}` substitutions for overlay text and `args`.
pub type Subst = Vec<(String, String)>;

pub fn substitute(text: &str, subst: &Subst) -> String {
    subst.iter().fold(text.to_owned(), |t, (k, v)| {
        t.replace(&format!("{{{{{k}}}}}"), v)
    })
}

/// Apply a fixture's overlay to the scratch tree.
pub fn apply(fx: &Fixture, scratch: &Path, subst: &Subst) -> Result<(), String> {
    for rel in overlay_files(&fx.dir)? {
        let bytes = fs::read(fx.dir.join(&rel)).map_err(|e| format!("{rel}: {e}"))?;
        if let Some(target) = rel.strip_suffix(".plant") {
            let bytes = match String::from_utf8(bytes) {
                Ok(s) => substitute(&s, subst).into_bytes(),
                Err(e) => e.into_bytes(),
            };
            replace_file(&scratch.join(target), &bytes)?;
        } else if let Some(target) = rel.strip_suffix(".edit") {
            let spec = String::from_utf8(bytes).map_err(|_| format!("{rel}: not UTF-8"))?;
            let edits =
                parse_edits(&substitute(&spec, subst)).map_err(|e| format!("{rel}: {e}"))?;
            let old =
                fs::read_to_string(scratch.join(target)).map_err(|e| format!("{target}: {e}"))?;
            let new = apply_edits(&old, &edits)
                .map_err(|e| format!("{rel}: {e} in {target} (the fixture is stale)"))?;
            replace_file(&scratch.join(target), new.as_bytes())?;
        }
    }
    Ok(())
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = pins::Git::default()
        .cmd()
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", GIT_WHO)
        .env("GIT_AUTHOR_EMAIL", GIT_MAIL)
        .env("GIT_AUTHOR_DATE", GIT_DATE)
        .env("GIT_COMMITTER_NAME", GIT_WHO)
        .env("GIT_COMMITTER_EMAIL", GIT_MAIL)
        .env("GIT_COMMITTER_DATE", GIT_DATE)
        .output()
        .map_err(|e| format!("git {args:?}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    } else {
        Err(format!(
            "git {args:?} in {}: {}",
            dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Commit everything in `dir` (a fresh repository on `main` when `init`); returns (commit, tree).
pub fn commit_all(dir: &Path, init: bool, message: &str) -> Result<(String, String), String> {
    if init {
        git(dir, &["init", "-q", "-b", "main"])?;
    }
    git(dir, &["add", "-A"])?;
    git(
        dir,
        &[
            "commit",
            "-q",
            "--no-gpg-sign",
            "--allow-empty",
            "-m",
            message,
        ],
    )?;
    Ok((
        git(dir, &["rev-parse", "HEAD"])?,
        git(dir, &["rev-parse", "HEAD^{tree}"])?,
    ))
}

fn write_plants(from: &Path, to: &Path) -> Result<(), String> {
    for rel in files_under(from) {
        let target = rel
            .strip_suffix(".plant")
            .ok_or_else(|| format!("{rel} is not a .plant"))?;
        let bytes = fs::read(from.join(&rel)).map_err(|e| format!("{rel}: {e}"))?;
        replace_file(&to.join(target), &bytes)?;
    }
    Ok(())
}

/// Build a fixture's origin repository at `at` (if it has `origin/`); returns its substitutions.
pub fn build_origin(fx: &Fixture, at: &Path) -> Result<Subst, String> {
    let origin = fx.dir.join("origin");
    if !origin.is_dir() {
        return Ok(Vec::new());
    }
    fs::create_dir_all(at).map_err(|e| format!("{}: {e}", at.display()))?;
    write_plants(&origin, at)?;
    let (c, t) = commit_all(at, true, "planted origin")?;
    let mut subst = vec![
        ("origin".to_owned(), slash(at)),
        ("origin_commit".to_owned(), c),
        ("origin_tree".to_owned(), t),
    ];
    let local = fx.dir.join("origin-local");
    if local.is_dir() {
        git(at, &["checkout", "-q", "-b", "local-only"])?;
        write_plants(&local, at)?;
        let (lc, lt) = commit_all(at, false, "planted local-only commit")?;
        git(at, &["checkout", "-q", "main"])?;
        subst.push(("local_commit".to_owned(), lc));
        subst.push(("local_tree".to_owned(), lt));
    }
    Ok(subst)
}

// ------------------------------------------------------------------------------------------------ steps and verdicts

/// One step of a fixture's run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// An `xtask` invocation (argv after the binary).
    Xtask(Vec<String>),
    /// Step 3: `cargo test --locked --offline <args>` in the main workspace.
    CargoTest(Vec<String>),
}

impl Step {
    pub fn label(&self) -> String {
        match self {
            Step::Xtask(argv) => argv.join(" "),
            Step::CargoTest(args) => format!("cargo test --locked --offline {}", args.join(" ")),
        }
    }
}

/// A fixture's steps in order: `xtask ci` steps 1–2, the owner's extra run (`args`), step 3 (`test_args`).
pub fn plan(e: &Expect, subst: &Subst) -> Vec<Step> {
    let mut out: Vec<Step> = ci::order()
        .iter()
        .map(|c| Step::Xtask(c.argv.iter().map(|s| (*s).to_owned()).collect()))
        .collect();
    if !e.args.is_empty() {
        let mut argv = vec![e.check.clone()];
        argv.extend(e.args.iter().map(|a| substitute(a, subst)));
        out.push(Step::Xtask(argv));
    }
    if !e.test_args.is_empty() {
        out.push(Step::CargoTest(e.test_args.clone()));
    }
    out
}

/// What one step did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub step: Step,
    pub exit: i32,
    pub output: String,
}

/// The refusal codes in `output`, in order of first appearance.
pub fn codes(output: &str) -> Vec<u16> {
    let mut out = Vec::new();
    let mut rest = output;
    while let Some(i) = rest.find("FFOREST-REF-") {
        rest = &rest[i + 12..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if digits.len() == 3
            && let Ok(c) = digits.parse::<u16>()
            && !out.contains(&c)
        {
            out.push(c);
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Pass,
    Fail,
    Pending,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Pass => "pass",
            Status::Fail => "fail",
            Status::Pending => "pending",
        }
    }
}

/// One results.ndjson line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub fixture: String,
    pub owner_bead: String,
    pub check: String,
    pub expected: String,
    pub observed: String,
    /// The run's exit (its first failing step's); None when not run.
    pub exit: Option<i32>,
    pub status: Status,
}

pub fn expected_text(e: &Expect) -> String {
    let needle = e
        .needle
        .as_ref()
        .map_or_else(String::new, |n| format!(" with `{n}`"));
    match e.code {
        Some(c) => format!(
            "{} refuses FFOREST-REF-{c}{needle} (exit {}); run exit nonzero",
            e.check, e.exit
        ),
        None if e.check == "ci" => "every step exits 0".to_owned(),
        None if e.pending.is_some() => format!(
            "{} refuses, exit {} (its code is fixed when {} activates the fixture)",
            e.check,
            e.exit,
            e.pending.as_deref().unwrap_or("")
        ),
        None => format!("{} exits 0{needle}; every step exits 0", e.check),
    }
}

fn base(fx: &Fixture) -> Outcome {
    Outcome {
        fixture: fx.id.clone(),
        owner_bead: fx.expect.owner_bead.clone(),
        check: fx.expect.check.clone(),
        expected: expected_text(&fx.expect),
        observed: String::new(),
        exit: None,
        status: Status::Fail,
    }
}

/// A pending fixture's verdict: `pending` while its owner bead is open, `fail` once it is closed.
pub fn pending_outcome(fx: &Fixture, closed: &BTreeSet<String>) -> Option<Outcome> {
    let owner = fx.expect.pending.as_ref()?;
    let mut o = base(fx);
    if closed.contains(owner) {
        o.observed =
            format!("{owner} is closed in {BEADS}, but the fixture is still pending: activate it");
    } else {
        o.observed = format!("pending({owner}): not run while {owner} is open");
        o.status = Status::Pending;
    }
    Some(o)
}

/// A step's label, exit and codes, then its first refusal line (or last output line), cut to 240 characters.
fn summary(r: &Ran) -> String {
    let c: Vec<String> = codes(&r.output).iter().map(u16::to_string).collect();
    let first = r
        .output
        .lines()
        .find(|l| l.contains("FFOREST-REF-"))
        .or_else(|| r.output.lines().rev().find(|l| !l.trim().is_empty()))
        .unwrap_or("");
    let cut: String = first.trim().chars().take(240).collect();
    if r.exit == 0 || cut.is_empty() {
        format!("{} exit {} [{}]", r.step.label(), r.exit, c.join(","))
    } else {
        format!(
            "{} exit {} [{}] {cut:?}",
            r.step.label(),
            r.exit,
            c.join(",")
        )
    }
}

/// The verdict on an active fixture's runs (in plan order).
pub fn judge(fx: &Fixture, runs: &[Ran]) -> Outcome {
    let e = &fx.expect;
    let mut o = base(fx);
    let run_exit = runs.iter().map(|r| r.exit).find(|x| *x != 0).unwrap_or(0);
    o.exit = Some(run_exit);
    let owner = runs.iter().rev().find(|r| match &r.step {
        Step::Xtask(argv) => argv.first() == Some(&e.check),
        Step::CargoTest(_) => false,
    });
    let needled = |l: &str| e.needle.as_ref().is_none_or(|n| l.contains(n.as_str()));
    let pass = match (e.code, owner) {
        (None, _) if e.check == "ci" => run_exit == 0,
        (None, Some(r)) => run_exit == 0 && r.exit == 0 && needled(&r.output),
        (Some(code), Some(r)) => {
            let token = format!("FFOREST-REF-{code}");
            run_exit != 0
                && r.exit == i32::from(e.exit)
                && r.output.lines().any(|l| l.contains(&token) && needled(l))
        }
        (_, None) => false,
    };
    let failing: Vec<String> = runs.iter().filter(|r| r.exit != 0).map(summary).collect();
    let owner_text = match owner {
        Some(r) => summary(r),
        None if e.check == "ci" => "ci".to_owned(),
        None => format!("{} did not run", e.check),
    };
    o.observed = if failing.is_empty() {
        format!("owner {owner_text}; every step exit 0")
    } else {
        format!("owner {owner_text}; failing steps: {}", failing.join("; "))
    };
    if pass {
        o.status = Status::Pass;
    }
    o
}

/// The P-8 line of an outcome.
pub fn line(o: &Outcome) -> Vec<u8> {
    let v = p8::Value::object([
        ("check", p8::Value::str(o.check.as_str())),
        (
            "exit",
            o.exit
                .map_or(p8::Value::Null, |x| p8::Value::Int(i128::from(x))),
        ),
        ("expected", p8::Value::str(o.expected.as_str())),
        ("fixture", p8::Value::str(o.fixture.as_str())),
        ("observed", p8::Value::str(o.observed.as_str())),
        ("owner_bead", p8::Value::str(o.owner_bead.as_str())),
        ("status", p8::Value::str(o.status.name())),
    ]);
    p8::encode(&v).unwrap_or_default()
}

/// The plan BeadIds closed in an issues.jsonl export.
pub fn closed_beads(file: &str, text: &str) -> Result<BTreeSet<String>, String> {
    Ok(close_reasons::parse_rows(file, text)
        .map_err(|e| e.0)?
        .into_iter()
        .filter(|r| r.closed)
        .filter_map(|r| r.bead)
        .collect())
}

// ------------------------------------------------------------------------------------------------ execution

/// Where and with what fixtures run.
#[derive(Debug, Clone)]
pub struct Runner {
    pub root: PathBuf,
    pub xtask: PathBuf,
    pub cargo: String,
    pub scratch: PathBuf,
    /// The tracker export (`--beads`), which is also every scratch tree's `.beads/issues.jsonl` (a build runner
    /// may not sync `.beads/` with the tree).
    pub beads: PathBuf,
}

/// Rewrite `tree/<ws>/Cargo.lock` offline via `cargo metadata --offline` after applying a fixture overlay.
pub fn relock_tree(
    cargo: &str,
    tree: &Path,
    ws: &str,
    cargo_home: Option<&Path>,
) -> Result<(), String> {
    let mut cmd = Command::new(cargo);
    cmd.args([
        "metadata",
        "--offline",
        "--format-version",
        "1",
        "--manifest-path",
    ])
    .arg(tree.join(ws).join("Cargo.toml"))
    .current_dir(tree);
    if let Some(h) = cargo_home {
        cmd.env("CARGO_HOME", h);
    }
    let out = cmd.output().map_err(|e| format!("relock {ws:?}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "relock {ws:?}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Share historical git objects from `root` with a freshly initialized `scratch` repository so
/// `xtask check-close-reasons` -> `gates::verify_record` can resolve historical gate-record commits (`git show
/// <commit>:...`) without altering `scratch`'s HEAD or working tree. Uses `.git/objects/info/alternates` when
/// `root/.git` exists locally, or fetches `root/e2e/logs/tracker/history.bundle` when staged for remote rch workers.
pub fn attach_history(root: &Path, scratch: &Path) -> Result<(), String> {
    if root.join(".git").exists() {
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["rev-parse", "--absolute-git-dir"])
            .output()
            .map_err(|e| format!("git rev-parse --absolute-git-dir: {e}"))?;
        if out.status.success() {
            let git_dir = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            let objects = Path::new(&git_dir).join("objects");
            if objects.is_dir() {
                let alt = scratch
                    .join(".git")
                    .join("objects")
                    .join("info")
                    .join("alternates");
                if let Some(p) = alt.parent() {
                    fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
                }
                fs::write(&alt, format!("{}\n", objects.display()))
                    .map_err(|e| format!("{}: {e}", alt.display()))?;
                return Ok(());
            }
        }
    }
    let bundle = root.join(HISTORY_BUNDLE);
    if bundle.is_file() {
        let out = Command::new("git")
            .arg("-C")
            .arg(scratch)
            .args(["fetch", "-q"])
            .arg(&bundle)
            .arg("HEAD:refs/xtask-history/HEAD")
            .output()
            .map_err(|e| format!("git fetch history bundle: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "git fetch {}: {}",
                bundle.display(),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
    }
    Ok(())
}

/// Put `from` at `to` (hard link, else copy) through a rename, so an existing `to` is replaced, never written.
fn link_into(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let mut tmp = to.as_os_str().to_owned();
    tmp.push(".planted-tmp");
    let tmp = PathBuf::from(tmp);
    if fs::hard_link(from, &tmp).is_err() {
        fs::copy(from, &tmp).map_err(|e| format!("{}: {e}", from.display()))?;
    }
    fs::rename(&tmp, to).map_err(|e| format!("{}: {e}", to.display()))
}

fn write_tree(from: &Path, to: &Path) -> Result<(), String> {
    for rel in files_under(from) {
        let bytes = fs::read(from.join(&rel)).map_err(|e| format!("{rel}: {e}"))?;
        replace_file(&to.join(&rel), &bytes)?;
    }
    Ok(())
}

fn fixture_touches_pins_or_lifts(fx: &Fixture) -> bool {
    if fx.expect.check == "check-pins" || fx.expect.check == "check-lifts" {
        return true;
    }
    files_under(&fx.dir).iter().any(|rel| {
        rel.contains("franken-stack.lock")
            || rel.contains("lifts.toml")
            || rel.starts_with("patches/")
            || rel.starts_with("registries/lift_patches/")
    })
}

fn fixture_touches_lift_crates(fx: &Fixture) -> bool {
    files_under(&fx.dir).iter().any(|rel| lift_build_input(rel))
}

fn lift_build_input(rel: &str) -> bool {
    // check-lifts replays every row, including L-05 in the ingest
    // workspace. Its unlock milestone only gates the contract citation.
    // The verifier's library tests also compile its path dependencies.
    let in_lift_crate = |prefix: &str| {
        rel.strip_prefix(prefix).is_some_and(|rest| {
            rest.starts_with("src/")
                || rest.starts_with("Cargo.toml")
                || rest.starts_with("build.rs.")
                || rest.starts_with("tests/")
        })
    };
    in_lift_crate("crates/fforest-core/")
        || in_lift_crate("crates/fforest-verify/")
        || in_lift_crate("crates/fforest-claim/")
        || in_lift_crate("crates/fforest-landbase/")
        || in_lift_crate("crates/fforest-ledger/")
        || in_lift_crate("crates/fforest-runtime/")
        || in_lift_crate("crates/xtask/")
        || in_lift_crate("ingest/crates/fforest-geo/")
        || rel.starts_with("tests/golden/")
        || rel.starts_with("registries/")
        || rel.starts_with("LICENSE.")
        || workspace_build_input(rel.strip_prefix("ingest/").unwrap_or(rel))
}

fn workspace_build_input(rel: &str) -> bool {
    rel.starts_with("Cargo.lock.")
        || rel.starts_with("Cargo.toml.")
        || rel.starts_with(".cargo/config.")
        || rel.starts_with("rust-toolchain.")
}

fn copy_tree_raw(from: &Path, to: &Path) -> Result<(), String> {
    for rel in files_under(from) {
        link_into(&from.join(&rel), &to.join(&rel))?;
    }
    Ok(())
}

fn fixture_build(cmd: &mut Command, target: &Path) {
    cmd.env("CARGO_TARGET_DIR", target)
        .env("CARGO_BUILD_BUILD_DIR", target)
        .env("CARGO_PROFILE_DEV_DEBUG", "0")
        .env("CARGO_INCREMENTAL", "0");
}

impl Runner {
    /// Run one step in `tree`. A cargo step builds into `target` (the fixture's own directory under the scratch
    /// run): cargo gives a workspace package the same artifact hash in every checkout, so a planted tree built into
    /// the caller's target or build directory would leave its artifacts fresh-looking there for the clean tree.
    fn execute(&self, step: &Step, tree: &Path, cargo_home: Option<&Path>, target: &Path) -> Ran {
        let mut cmd = match step {
            Step::Xtask(argv) => {
                let mut c = Command::new(&self.xtask);
                c.args(argv);
                if argv.first().map(String::as_str) == Some("check-lifts") {
                    fixture_build(&mut c, target);
                }
                c
            }
            Step::CargoTest(args) => {
                let mut c = Command::new(&self.cargo);
                c.args(["test", "-j", "2", "--locked", "--offline"])
                    .args(args);
                fixture_build(&mut c, target);
                c
            }
        };
        cmd.current_dir(tree);
        if let Some(h) = cargo_home {
            cmd.env("CARGO_HOME", h);
        }
        match cmd.output() {
            Ok(out) => Ran {
                step: step.clone(),
                exit: out.status.code().unwrap_or(-1),
                output: format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                ),
            },
            Err(e) => Ran {
                step: step.clone(),
                exit: -1,
                output: format!("{}: {e}", step.label()),
            },
        }
    }

    fn relock(&self, tree: &Path, ws: &str, cargo_home: Option<&Path>) -> Result<(), String> {
        relock_tree(&self.cargo, tree, ws, cargo_home)
    }

    /// Prepare a fixture's scratch tree; returns (tree, CARGO_HOME, substitutions).
    pub fn prepare(&self, fx: &Fixture) -> Result<(PathBuf, Option<PathBuf>, Subst), String> {
        let tree = self.scratch.join(&fx.id);
        copy_tree(&self.root, &tree)?;
        let same =
            fs::canonicalize(&self.beads).ok() == fs::canonicalize(self.root.join(BEADS)).ok();
        if !same {
            link_into(&self.beads, &tree.join(BEADS))?;
        }
        let subst = build_origin(fx, &self.scratch.join(format!("{}.origin", fx.id)))?;
        let home = fx.dir.join("cargo_home");
        let home = if home.is_dir() {
            let to = self.scratch.join(format!("{}.cargo_home", fx.id));
            write_tree(&home, &to)?;
            Some(to)
        } else {
            None
        };
        apply(fx, &tree, &subst)?;
        for ws in &fx.expect.relock {
            self.relock(&tree, ws, home.as_deref())?;
        }
        // History first: `git add` then finds every unchanged file in the alternate and writes no second copy of it.
        git(&tree, &["init", "-q", "-b", "main"])?;
        attach_history(&self.root, &tree)?;
        commit_all(&tree, false, &format!("planted fixture {}", fx.id))?;
        // Seed already-fetched bare lift-origin mirrors into the ignored target/lifts/origins dir when the fixture
        // does not touch stack pins, lifts.toml, or patches/, avoiding 50+ redundant network clones while keeping
        // fill_mirror's commit and retrieval verification intact.
        if !fixture_touches_pins_or_lifts(fx) {
            let run_origins = self.scratch.join("_lift_origins");
            let cached_origins = if run_origins.is_dir() {
                Some(run_origins)
            } else {
                let root_origins = self.root.join(crate::lifts::ORIGINS);
                root_origins.is_dir().then_some(root_origins)
            };
            if let Some(src) = cached_origins {
                let dest = tree.join(crate::lifts::ORIGINS);
                let _ = copy_tree_raw(&src, &dest);
            }
        }
        Ok((tree, home, subst))
    }

    /// Run one active fixture; the steps' output goes to `<scratch>/<id>.log`.
    pub fn run_fixture(&self, fx: &Fixture) -> Outcome {
        let (tree, home, subst) = match self.prepare(fx) {
            Ok(p) => p,
            Err(e) => {
                let mut o = base(fx);
                o.observed = format!("fixture not applied: {e}");
                return o;
            }
        };
        let target = self.scratch.join(format!("{}.target", fx.id));
        let seed = self.scratch.join(registry::DIR);
        let can_seed = home.is_none() && registry::eligible(fx);
        let mut runs = Vec::new();
        let mut timings: Vec<(String, u128)> = Vec::new();
        let mut log = String::new();
        for s in plan(&fx.expect, &subst) {
            let t0 = std::time::Instant::now();
            if can_seed
                && !target.exists()
                && matches!(&s, Step::Xtask(a) if a.first().is_some_and(|c| c == "check-lifts"))
            {
                registry::restore(&seed, &tree, &target);
            }
            let r = self.execute(&s, &tree, home.as_deref(), &target);
            let ms = t0.elapsed().as_millis();
            timings.push((r.step.label(), ms));
            log.push_str(&format!(
                "==== {} (exit {}, {}ms)\n{}\n",
                r.step.label(),
                r.exit,
                ms,
                r.output
            ));
            runs.push(r);
        }
        let total_ms: u128 = timings.iter().map(|(_, m)| *m).sum();
        timings.sort_by_key(|t| std::cmp::Reverse(t.1));
        let top: Vec<String> = timings
            .iter()
            .take(5)
            .map(|(l, m)| format!("{l}={m}ms"))
            .collect();
        eprintln!(
            "planted: timing {} total={}ms [{}]",
            fx.id,
            total_ms,
            top.join(", ")
        );
        let _ = fs::write(self.scratch.join(format!("{}.log", fx.id)), log);
        if !fixture_touches_pins_or_lifts(fx) {
            let run_origins = self.scratch.join("_lift_origins");
            let tree_origins = tree.join(crate::lifts::ORIGINS);
            let lifts_ok = runs.iter().any(|r| {
                matches!(&r.step, Step::Xtask(a) if a.first().map(String::as_str) == Some("check-lifts"))
                    && r.exit == 0
            });
            if lifts_ok && !run_origins.is_dir() && tree_origins.is_dir() {
                let _ = copy_tree_raw(&tree_origins, &run_origins);
            }
            if lifts_ok
                && can_seed
                && !seed.exists()
                && fx.expect.relock.is_empty()
                && !fixture_touches_lift_crates(fx)
            {
                registry::capture(&seed, &tree, &target);
            }
        }
        let outcome = judge(fx, &runs);
        // Keep `<id>.log` always; always remove bulky scratch trees and per-fixture targets so
        // repeated `xtask planted` runs (including planted failing trees in `ci_e2e`) stay bounded
        // in disk and inode usage.
        let _ = fs::remove_dir_all(&tree);
        let _ = fs::remove_dir_all(&target);
        let _ = fs::remove_dir_all(self.scratch.join(format!("{}.origin", fx.id)));
        if let Some(h) = home {
            let _ = fs::remove_dir_all(h);
        }
        outcome
    }
}

/// Judge every fixture in order, running the active ones one after another (threads are fforest-runtime's, even
/// in xtask: check-caps refuses `std::thread` outside it).
pub fn run_all(
    runner: &Runner,
    fixtures: Vec<Result<Fixture, Malformed>>,
    closed: &BTreeSet<String>,
) -> Vec<Outcome> {
    let out = fixtures
        .into_iter()
        .map(|f| {
            let o = match f {
                Err((id, message)) => Outcome {
                    fixture: id,
                    owner_bead: String::new(),
                    check: String::new(),
                    expected: "a well-formed fixture".to_owned(),
                    observed: message,
                    exit: None,
                    status: Status::Fail,
                },
                Ok(fx) => pending_outcome(&fx, closed).unwrap_or_else(|| runner.run_fixture(&fx)),
            };
            eprintln!("planted: {} {}", o.status.name(), o.fixture);
            o
        })
        .collect();
    let _ = fs::remove_dir_all(runner.scratch.join(registry::DIR));
    let _ = fs::remove_dir_all(runner.scratch.join("_lift_origins"));
    out
}

/// `xtask planted [--root DIR] [--only ID]... [--beads PATH] [--out PATH]`: 0 when no fixture fails, 8
/// otherwise, 5 when the fixtures or the tracker cannot be read, 2 usage. `--beads` (default
/// `.beads/issues.jsonl`) is the tracker export read for pending owners and placed in every scratch tree.
pub fn check_command(args: &[String]) -> u8 {
    let usage = || {
        eprintln!("usage: xtask planted [--root DIR] [--only ID]... [--beads PATH] [--out PATH]");
        2
    };
    let mut root = PathBuf::from(".");
    let (mut only, mut beads, mut out) = (BTreeSet::new(), None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let Some(v) = it.next() else { return usage() };
        match a.as_str() {
            "--root" => root = PathBuf::from(v),
            "--only" => {
                only.insert(v.clone());
            }
            "--beads" => beads = Some(PathBuf::from(v)),
            "--out" => out = Some(PathBuf::from(v)),
            _ => return usage(),
        }
    }
    let root = match fs::canonicalize(&root) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("planted: {}: {e}", root.display());
            return LOAD_EXIT;
        }
    };
    let mut fixtures = match load_fixtures(&root) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("planted: {e}");
            return LOAD_EXIT;
        }
    };
    if !only.is_empty() {
        let id = |f: &Result<Fixture, Malformed>| match f {
            Ok(fx) => fx.id.clone(),
            Err((id, _)) => id.clone(),
        };
        let present: BTreeSet<String> = fixtures.iter().map(id).collect();
        if let Some(missing) = only.iter().find(|i| !present.contains(*i)) {
            eprintln!("planted: no fixture `{missing}` under {DIR}/");
            return LOAD_EXIT;
        }
        fixtures.retain(|f| only.contains(&id(f)));
    }
    let beads_path = beads.unwrap_or_else(|| root.join(BEADS));
    let closed = match fs::read_to_string(&beads_path)
        .map_err(|e| e.to_string())
        .and_then(|t| closed_beads(&slash(&beads_path), &t))
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("planted: {}: {e}", beads_path.display());
            return LOAD_EXIT;
        }
    };
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let runner = Runner {
        xtask: std::env::current_exe().unwrap_or_else(|_| PathBuf::from("xtask")),
        cargo: std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()),
        scratch: root
            .join(SCRATCH)
            .join(format!("{}-{nanos}", std::process::id())),
        root: root.clone(),
        beads: beads_path,
    };
    eprintln!("planted: scratch {}", runner.scratch.display());
    let outcomes = run_all(&runner, fixtures, &closed);
    let out_path = out.unwrap_or_else(|| root.join(RESULTS));
    let mut text = Vec::new();
    for o in &outcomes {
        let l = line(o);
        println!("{}", String::from_utf8_lossy(&l));
        text.extend(l);
        text.push(b'\n');
    }
    if let Some(parent) = out_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Err(e) = fs::write(&out_path, text) {
        eprintln!("planted: {}: {e}", out_path.display());
        return LOAD_EXIT;
    }
    let count = |s: Status| outcomes.iter().filter(|o| o.status == s).count();
    for o in outcomes.iter().filter(|o| o.status == Status::Fail) {
        eprintln!(
            "planted: FAIL {}: expected {}; observed {}",
            o.fixture, o.expected, o.observed
        );
    }
    eprintln!(
        "planted: {} fixtures: {} pass, {} pending, {} fail; {}",
        outcomes.len(),
        count(Status::Pass),
        count(Status::Pending),
        count(Status::Fail),
        out_path.display()
    );
    if count(Status::Fail) == 0 { 0 } else { EXIT }
}

#[cfg(test)]
mod tests;
