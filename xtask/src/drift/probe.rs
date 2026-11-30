//! `xtask substrate-probe` (§30.6 P-6, BD-019): the quarterly drift probe and FMT-DRIFT-1 record writer behind
//! `fforest substrate drift` (read: list moves, write nothing) and `fforest substrate drift record` (`--record`).
//! The fforest handlers relay this command's stdout and exit unchanged (B3D-LEAD-21c).
//!
//! Every franken-stack.lock row with a git pin (GitRev, Binary, each Export rev) is probed. Its source
//! (`--origin <row>=<clone>`, else the RemoteRef remote) is fetched into the bare mirror
//! `target/xtask/origins/<repo>.git` under `refs/drift/<row>/` (pruned, forced). The highest release tag
//! (`v?MAJOR.MINOR.PATCH`, numeric order; any other tag is ignored) is the candidate, else the source's HEAD, and the
//! pin is diffed against it. `from`/`to` are full commit or blob ids, SHA-256 digests, toolchain channels, runtime
//! package ids or path-dependency edges ("absent" when missing); a tag name only ever appears in an anchor. An
//! Unverified row with no `--origin` is P-10 never reachable (PinUnreachable). CratesIo and Tool rows have no git
//! repository and are not probed. A RetargetedTag is the pin's own tag moved, or a tag the latest record of an
//! earlier quarter anchors now naming another commit; records of the current quarter never feed the probe, so a
//! re-run at unchanged revisions re-derives the digest even after a record is written.
//!
//! The store is `docs/delivery/drift/<quarter>/<probe hex>.json`, one P-8 record per file, never rewritten; an exact
//! re-run returns the existing file. A record with a RePin also drafts `docs/delivery/STACK-AMEND-q<k>-<probe hex>.md`
//! for human-reviewed merge; franken-stack.lock is never edited.
//!
//! Exit: 0; 2 usage (FFOREST-REF-110); 5 git, clock or store I/O; 8 a refusal (the lock or a registry outside its
//! subset, a malformed store record 218, a malformed CardPin 530).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use super::{
    DriftDecision, DriftRecord, MoveKey, MoveKind, Probe, SiblingMove, decode_record, hex, hex_32,
    is_utc_second, probe_digest, probe_json, record_json, verify,
};
use crate::gates::{self, Verdict};
use crate::lifts::{self, LiftRegistry};
use crate::p8::{self, Value};
use crate::pins::{Git, hex_id};
use crate::stack::{self, ClosureId, FoundationRow, GitObjectId, GitPin, Pin, Retrieval};
use crate::{deny, sha256, toml};

/// The FMT-DRIFT-1 store.
pub const STORE: &str = "docs/delivery/drift";
/// The admitted records a RePin cites (P-6), in the order its reason names them.
pub const REPIN_GATES: [&str; 3] = ["GATE-SUB-01", "GATE-LIFT-01", "GATE-CARD-01a"];
/// FMT-CARDPIN-1 manifests: `<root>/<fsim rev>/cardpin.json` (B3D-WP-14-08).
pub const CARDPIN_ROOT: &str = "corpus/fsim-seed-v1";
/// The row whose pinned rev selects the active CardPin.
pub const CARD_ROW: &str = "FF-SIM-00";
pub const TOOLCHAIN: &str = "rust-toolchain.toml";
const LICENCE: &str = "LICENSE";
const ABSENT: &str = "absent";

pub const USAGE: &str = "usage: xtask substrate-probe --host <HostId> [--since <YYYY-MM-DD>] [--root <dir>] \
[--origin <row>=<clone>]... [--record [--dry-run]]";

/// Why the probe stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fail {
    Usage(String),
    Io(String),
    Refused { code: u16, message: String },
}

impl Fail {
    pub fn exit(&self) -> u8 {
        match self {
            Fail::Usage(_) => 2,
            Fail::Io(_) => 5,
            Fail::Refused { .. } => 8,
        }
    }
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fail::Usage(m) => write!(f, "FFOREST-REF-110 UsageError: {m}"),
            Fail::Io(m) => write!(f, "substrate-probe: {m}"),
            Fail::Refused { code, message } => {
                let name = match code {
                    218 => "DigestMismatch",
                    519 => "LiftDrift",
                    527 => "RegistryOutsideSubset",
                    529 => "PinUnretrievable",
                    530 => "CardPinMismatch",
                    _ => "Refused",
                };
                write!(f, "FFOREST-REF-{code} {name}: {message}")
            }
        }
    }
}

fn refused(code: u16, message: impl Into<String>) -> Fail {
    Fail::Refused {
        code,
        message: message.into(),
    }
}

#[derive(Debug, Clone)]
pub struct Options {
    pub root: PathBuf,
    /// A `registries/hosts.toml` id.
    pub host: String,
    /// `--since <YYYY-MM-DD>`: mark moves against the latest record dated before that day (display only).
    pub since: Option<String>,
    /// The probe time, RFC 3339 UTC to the second (the command passes now): it fixes the quarter and the record's
    /// `at`.
    pub at: String,
    /// `--origin <row>=<clone>` (absolute paths): a local clone standing in for the row's declared remote.
    pub origins: BTreeMap<String, PathBuf>,
    pub git: Git,
}

/// A probed row and its candidate revision (full commit id), if the source has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowProbe {
    pub row: String,
    pub candidate: Option<String>,
}

/// What one probe observed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observed {
    pub probe: Probe,
    pub digest: [u8; 32],
    pub rows: Vec<RowProbe>,
    /// `at` and its quarter k.
    pub at: String,
    pub quarter: u16,
    /// The latest record of an earlier quarter: tags its moves anchor are re-checked for RetargetedTag. Records of
    /// the current quarter never feed the probe, so writing one does not change a re-run's digest.
    pub history: Option<String>,
    /// The record the read verb marks moves against (display only): the latest, or the latest before `--since`.
    pub baseline: Option<(String, DriftRecord)>,
    pub stack_rows: usize,
    pub notes: Vec<String>,
}

// ------------------------------------------------------------------------------------------------ git

fn git_out(g: &Git, dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = g
        .cmd()
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn git_str(g: &Git, dir: &Path, args: &[&str]) -> Result<String, String> {
    git_out(g, dir, args).map(|b| String::from_utf8_lossy(&b).trim().to_owned())
}

/// A row's refs in the bare mirror: `<ns>/heads/*`, `<ns>/tags/*`, `<ns>/HEAD`.
struct Mirror<'a> {
    g: &'a Git,
    dir: PathBuf,
    /// Root-relative mirror path, the anchor prefix.
    label: String,
    ns: String,
}

impl Mirror<'_> {
    fn fetch(&self, src: &str, sha256: bool) -> Result<(), String> {
        if !self.dir.join("HEAD").is_file() {
            fs::create_dir_all(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
            let format = if sha256 {
                "--object-format=sha256"
            } else {
                "--object-format=sha1"
            };
            git_out(self.g, &self.dir, &["init", "--quiet", "--bare", format])?;
        }
        let ns = &self.ns;
        git_out(
            self.g,
            &self.dir,
            &[
                "fetch",
                "--quiet",
                "--prune",
                "--force",
                "--no-tags",
                src,
                &format!("+refs/heads/*:{ns}/heads/*"),
                &format!("+refs/tags/*:{ns}/tags/*"),
                &format!("+HEAD:{ns}/HEAD"),
            ],
        )
        .map(drop)
    }

    fn commit(&self, rev: &str) -> Option<String> {
        git_str(
            self.g,
            &self.dir,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{rev}^{{commit}}"),
            ],
        )
        .ok()
        .filter(|s| !s.is_empty())
    }

    fn blob_id(&self, rev: &str, path: &str) -> Option<String> {
        git_str(
            self.g,
            &self.dir,
            &["rev-parse", "--verify", "--quiet", &format!("{rev}:{path}")],
        )
        .ok()
        .filter(|s| !s.is_empty())
    }

    fn show(&self, rev: &str, path: &str) -> Option<Vec<u8>> {
        git_out(
            self.g,
            &self.dir,
            &["cat-file", "blob", &format!("{rev}:{path}")],
        )
        .ok()
    }

    /// Every fetched tag that names a commit: name → peeled commit id.
    fn tags(&self) -> BTreeMap<String, String> {
        let prefix = format!("{}/tags/", self.ns);
        let refs = git_str(
            self.g,
            &self.dir,
            &[
                "for-each-ref",
                "--format=%(refname)",
                &format!("{}/tags", self.ns),
            ],
        )
        .unwrap_or_default();
        refs.lines()
            .filter_map(|r| {
                let name = r.strip_prefix(&prefix)?;
                Some((name.to_owned(), self.commit(r)?))
            })
            .collect()
    }

    /// Whether a fetched ref of the source reaches `commit`.
    fn reaches(&self, commit: &str) -> bool {
        git_str(
            self.g,
            &self.dir,
            &[
                "for-each-ref",
                "--contains",
                commit,
                "--format=%(refname)",
                &self.ns,
            ],
        )
        .is_ok_and(|s| !s.is_empty())
    }

    fn files(&self, rev: &str) -> Vec<String> {
        git_str(self.g, &self.dir, &["ls-tree", "-r", "--name-only", rev])
            .map(|s| s.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }

    fn tag_anchor(&self, tag: &str) -> String {
        format!("{} refs/tags/{tag}", self.label)
    }

    fn at(&self, rev: &str, path: &str) -> String {
        format!("{} {rev}:{path}", self.label)
    }
}

/// A release tag's version: `v?MAJOR.MINOR.PATCH`, decimal components, nothing else.
pub fn release(tag: &str) -> Option<(u64, u64, u64)> {
    let s = tag.strip_prefix('v').unwrap_or(tag);
    let mut it = s.split('.');
    let mut part = || {
        it.next()
            .filter(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|t| t.parse::<u64>().ok())
    };
    let v = (part()?, part()?, part()?);
    it.next().is_none().then_some(v)
}

// ------------------------------------------------------------------------------------------------ readers

fn read(root: &Path, rel: &str) -> Result<Vec<u8>, Fail> {
    fs::read(root.join(rel)).map_err(|e| Fail::Io(format!("cannot read {rel}: {e}")))
}

/// `[toolchain] channel` of a rust-toolchain.toml.
pub fn toolchain_channel(bytes: &[u8]) -> Option<String> {
    let doc = toml::parse(TOOLCHAIN, bytes).ok()?;
    match doc.root.get("toolchain")? {
        toml::Value::Table(t) => match t.get("channel")? {
            toml::Value::Str(s) => Some(s.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn unparsed(m: &Mirror<'_>, rev: &str, path: &str) -> String {
    format!("unparsed blob {}", m.blob_id(rev, path).unwrap_or_default())
}

fn toolchain_at(m: &Mirror<'_>, rev: &str) -> String {
    match m.show(rev, TOOLCHAIN) {
        None => ABSENT.to_owned(),
        Some(b) => toolchain_channel(&b).unwrap_or_else(|| unparsed(m, rev, TOOLCHAIN)),
    }
}

fn licence_at(m: &Mirror<'_>, rev: &str) -> String {
    m.show(rev, LICENCE)
        .map_or_else(|| ABSENT.to_owned(), |b| hex(&sha256::digest(&b)))
}

/// The resolved `asupersync` package ids of a Cargo.lock (`name@version source`), "none" when it has none.
pub fn runtime_ids(lock: &[u8]) -> Result<String, String> {
    let pkgs = deny::parse_lock("Cargo.lock", lock).map_err(|e| format!("{e:?}"))?;
    let mut ids: Vec<String> = pkgs
        .iter()
        .filter(|p| p.name == "asupersync")
        .map(|p| format!("{} {}", p.id(), p.source.as_deref().unwrap_or("path")))
        .collect();
    ids.sort();
    Ok(if ids.is_empty() {
        "none".to_owned()
    } else {
        ids.join(", ")
    })
}

fn runtime_at(m: &Mirror<'_>, rev: &str) -> String {
    match m.show(rev, "Cargo.lock") {
        None => ABSENT.to_owned(),
        Some(b) => runtime_ids(&b).unwrap_or_else(|_| unparsed(m, rev, "Cargo.lock")),
    }
}

fn quoted(v: &str) -> Option<String> {
    let v = v.trim();
    let inner = v.strip_prefix('"')?;
    Some(inner[..inner.find('"')?].to_owned())
}

/// The path dependencies a Cargo.toml declares, read lexically: `dep = { …, path = "p", … }` in a `*dependencies`
/// table, or `path = "p"` in a `[*dependencies.<dep>]` table.
pub fn path_deps(manifest: &str) -> Vec<(String, String)> {
    let mut section = String::new();
    let mut out = Vec::new();
    for raw in manifest.lines() {
        let line = raw.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            section = line
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim()
                .to_owned();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim().trim_matches('"'), v.trim());
        if section.ends_with("dependencies") && v.starts_with('{') {
            let body = v.trim_start_matches('{').trim_end_matches('}');
            for part in body.split(',') {
                if let Some((pk, pv)) = part.split_once('=')
                    && pk.trim() == "path"
                    && let Some(p) = quoted(pv)
                {
                    out.push((k.to_owned(), p));
                }
            }
        } else if k == "path"
            && let Some((head, dep)) = section.rsplit_once('.')
            && head.ends_with("dependencies")
            && let Some(p) = quoted(v)
        {
            out.push((dep.trim_matches('"').to_owned(), p));
        }
    }
    out
}

/// Every path-dependency edge `<manifest>: <dep> -> <path>` at `rev`.
fn edges_at(m: &Mirror<'_>, rev: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for f in m.files(rev) {
        if f != "Cargo.toml" && !f.ends_with("/Cargo.toml") {
            continue;
        }
        if let Some(b) = m.show(rev, &f) {
            for (dep, path) in path_deps(&String::from_utf8_lossy(&b)) {
                out.insert(format!("{f}: {dep} -> {path}"), f.clone());
            }
        }
    }
    out
}

/// A FMT-CARDPIN-1 manifest's `fsim_rev` and `(path, git_blob_hex)` per file.
pub fn decode_cardpin(bytes: &[u8]) -> Result<(String, Vec<(String, String)>), String> {
    let v = p8::decode(bytes).map_err(|e| e.to_string())?;
    let exact = |v: &Value, keys: &[&str], what: &str| -> Result<(), String> {
        let o = v.as_object().ok_or(format!("{what} is not an object"))?;
        let have: Vec<&str> = o.keys().map(String::as_str).collect();
        if have == keys {
            Ok(())
        } else {
            Err(format!(
                "{what} has keys [{}], FMT-CARDPIN-1 gives [{}]",
                have.join(", "),
                keys.join(", ")
            ))
        }
    };
    exact(&v, &["files", "fsim_rev"], "cardpin")?;
    let o = v.as_object().ok_or("cardpin is not an object")?;
    let rev = o["fsim_rev"]
        .as_str()
        .ok_or("`fsim_rev` is not a string")?
        .to_owned();
    let mut files = Vec::new();
    for (i, f) in o["files"]
        .as_array()
        .ok_or("`files` is not an array")?
        .iter()
        .enumerate()
    {
        let what = format!("files[{i}]");
        exact(f, &["digest", "git_blob_hex", "path", "rows"], &what)?;
        let fo = f.as_object().ok_or(format!("{what} is not an object"))?;
        let s = |k: &str| {
            fo[k]
                .as_str()
                .map(str::to_owned)
                .ok_or(format!("{what} `{k}` is not a string"))
        };
        files.push((s("path")?, s("git_blob_hex")?));
    }
    Ok((rev, files))
}

fn load_lock(root: &Path) -> Result<Vec<FoundationRow>, Fail> {
    let bytes = read(root, stack::LOCK)?;
    let doc = toml::parse(stack::LOCK, &bytes).map_err(|v| refused(v.code, v.to_string()))?;
    stack::decode(&doc)
        .map(|l| l.foundations)
        .map_err(|e| refused(e.code, format!("{} {}: {}", stack::LOCK, e.at, e.message)))
}

fn load_lifts(root: &Path) -> Result<LiftRegistry, Fail> {
    match fs::read(root.join(lifts::REGISTRY)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(LiftRegistry {
            lifts: Vec::new(),
            analogues: Vec::new(),
        }),
        Err(e) => Err(Fail::Io(format!("cannot read {}: {e}", lifts::REGISTRY))),
        Ok(b) => lifts::parse(&b).map_err(|f| {
            refused(
                f.first().map_or(527, |x| x.code),
                f.iter()
                    .map(|x| format!("{} {}", x.at, x.message))
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        }),
    }
}

fn check_host(root: &Path, host: &str) -> Result<(), Fail> {
    let bytes = read(root, gates::HOSTS_TOML)?;
    let hosts =
        gates::parse_hosts(gates::HOSTS_TOML, &bytes).map_err(|e| refused(e.code, e.message))?;
    if hosts.iter().any(|h| h.id == host) {
        Ok(())
    } else {
        Err(Fail::Usage(format!(
            "--host `{host}` has no {} row",
            gates::HOSTS_TOML
        )))
    }
}

/// Every record in the store with its root-relative path, ordered by (`at`, path). A file that is not a
/// well-formed record of its own quarter and probe refuses 218.
pub fn store_records(root: &Path) -> Result<Vec<(String, DriftRecord)>, Fail> {
    let dir = root.join(STORE);
    let quarters = match fs::read_dir(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(Fail::Io(format!("{STORE}: {e}"))),
        Ok(q) => q,
    };
    let mut out = Vec::new();
    for q in quarters {
        let q = q.map_err(|e| Fail::Io(format!("{STORE}: {e}")))?;
        let qname = q.file_name().to_string_lossy().into_owned();
        let Ok(k) = qname.parse::<u16>() else {
            continue;
        };
        if !q.path().is_dir() {
            continue;
        }
        let files =
            fs::read_dir(q.path()).map_err(|e| Fail::Io(format!("{STORE}/{qname}: {e}")))?;
        for f in files {
            let f = f.map_err(|e| Fail::Io(format!("{STORE}/{qname}: {e}")))?;
            let name = f.file_name().to_string_lossy().into_owned();
            let Some(probe) = name.strip_suffix(".json").and_then(hex_32) else {
                continue;
            };
            let rel = format!("{STORE}/{qname}/{name}");
            let bytes = fs::read(f.path()).map_err(|e| Fail::Io(format!("{rel}: {e}")))?;
            let rec = decode_record(&bytes).map_err(|e| refused(218, format!("{rel}: {e}")))?;
            if rec.quarter != k || rec.probe != probe {
                return Err(refused(
                    218,
                    format!(
                        "{rel}: record quarter {} probe {} is not its path's",
                        rec.quarter,
                        hex(&rec.probe)
                    ),
                ));
            }
            out.push((rel, rec));
        }
    }
    out.sort_by(|a, b| (&a.1.at, &a.0).cmp(&(&b.1.at, &b.0)));
    Ok(out)
}

// ------------------------------------------------------------------------------------------------ probe

fn pin_string(pin: &Pin) -> Option<String> {
    match pin {
        Pin::GitRev { pin, .. } => Some(format!("GitRev {}", hex_id(&pin.commit))),
        Pin::Binary { pin, .. } => Some(format!("Binary {}", hex_id(&pin.commit))),
        Pin::Export { revs } => Some(format!(
            "Export {}",
            revs.iter()
                .map(|(n, p)| format!("{n}={}", hex_id(&p.commit)))
                .collect::<Vec<_>>()
                .join(" ")
        )),
        Pin::CratesIo { .. } | Pin::Tool { .. } => None,
    }
}

fn key(row: &str, kind: MoveKind, from: &str, to: &str, anchor: String) -> MoveKey {
    MoveKey {
        row: row.to_owned(),
        kind: kind.name().to_owned(),
        from: from.to_owned(),
        to: to.to_owned(),
        anchor,
    }
}

struct RowCtx<'a> {
    opts: &'a Options,
    row: &'a FoundationRow,
    lifts: &'a LiftRegistry,
    history: Option<&'a DriftRecord>,
}

fn probe_row(
    c: &RowCtx<'_>,
    moves: &mut BTreeSet<MoveKey>,
    notes: &mut Vec<String>,
) -> Result<Option<String>, Fail> {
    let row = c.row;
    let pins: Vec<(Option<&str>, &GitPin)> = match &row.pin {
        Pin::Export { revs } => revs.iter().map(|(n, p)| (Some(n.as_str()), p)).collect(),
        other => other.git_pins().into_iter().map(|p| (None, p)).collect(),
    };
    let Some(first) = pins.first().map(|p| p.1) else {
        return Ok(None);
    };
    let suffix =
        |export: Option<&str>| export.map_or_else(String::new, |n| format!(" (export {n})"));
    let src = match (c.opts.origins.get(&row.id), &first.retrieval) {
        (Some(p), _) => p.display().to_string(),
        (None, Retrieval::RemoteRef { remote, .. }) => remote.clone(),
        (None, _) => {
            for (export, pin) in &pins {
                if matches!(pin.retrieval, Retrieval::Unverified) {
                    moves.insert(key(
                        &row.id,
                        MoveKind::PinUnreachable,
                        &hex_id(&pin.commit),
                        "none",
                        format!(
                            "{} [[foundation]] {}: P-10 Unverified, no declared remote{}",
                            stack::LOCK,
                            row.id,
                            suffix(*export)
                        ),
                    ));
                } else {
                    notes.push(format!(
                        "{}: a Bundle pin with no --origin has no remote to probe",
                        row.id
                    ));
                }
            }
            return Ok(None);
        }
    };
    let label = format!("{}/{}.git", lifts::ORIGINS, row.repo);
    let m = Mirror {
        g: &c.opts.git,
        dir: c.opts.root.join(&label),
        ns: format!("refs/drift/{}", row.id),
        label,
    };
    m.fetch(&src, matches!(first.commit, GitObjectId::Sha256(_)))
        .map_err(|e| Fail::Io(format!("{}: fetching {src} into {}: {e}", row.id, m.label)))?;
    let tags = m.tags();
    let best = tags
        .iter()
        .filter_map(|(n, id)| release(n).map(|v| (v, n, id)))
        .max();
    let candidate = match &best {
        Some((_, _, id)) => Some((*id).clone()),
        None => m.commit(&format!("{}/HEAD", m.ns)),
    };
    if let Some(b) = c.history {
        let prefix = format!("{} refs/tags/", m.label);
        for mv in b.moves.iter().filter(|mv| {
            mv.key.row == row.id && matches!(mv.kind, MoveKind::NewTag | MoveKind::RetargetedTag)
        }) {
            let Some(tag) = mv.key.anchor.strip_prefix(&prefix) else {
                continue;
            };
            if let Some(now) = tags.get(tag)
                && *now != mv.key.to
            {
                moves.insert(key(
                    &row.id,
                    MoveKind::RetargetedTag,
                    &mv.key.to,
                    now,
                    mv.key.anchor.clone(),
                ));
            }
        }
    }
    for (export, pin) in &pins {
        let pc = hex_id(&pin.commit);
        let sfx = suffix(*export);
        if let Some(t) = &pin.tag
            && let Some(now) = tags.get(t)
            && *now != pc
        {
            moves.insert(key(
                &row.id,
                MoveKind::RetargetedTag,
                &pc,
                now,
                m.tag_anchor(t),
            ));
        }
        if let Some((_, name, id)) = &best
            && Some(name.as_str()) != pin.tag.as_deref()
            && **id != pc
        {
            moves.insert(key(&row.id, MoveKind::NewTag, &pc, id, m.tag_anchor(name)));
        }
        if !m.reaches(&pc) {
            moves.insert(key(
                &row.id,
                MoveKind::PinUnreachable,
                &pc,
                candidate.as_deref().unwrap_or("none"),
                format!("{} {}{sfx}", m.label, m.ns),
            ));
        }
        let Some(cand) = &candidate else {
            continue;
        };
        if *cand != pc && m.commit(&pc).is_some() {
            let mut diff = |kind: MoveKind, from: String, to: String, path: &str| {
                if from != to {
                    moves.insert(key(
                        &row.id,
                        kind,
                        &from,
                        &to,
                        format!("{}{sfx}", m.at(cand, path)),
                    ));
                }
            };
            diff(
                MoveKind::ToolchainChanged,
                toolchain_at(&m, &pc),
                toolchain_at(&m, cand),
                TOOLCHAIN,
            );
            diff(
                MoveKind::LicenceChanged,
                licence_at(&m, &pc),
                licence_at(&m, cand),
                LICENCE,
            );
            diff(
                MoveKind::RuntimeIdChanged,
                runtime_at(&m, &pc),
                runtime_at(&m, cand),
                "Cargo.lock",
            );
            if row.closure == Some(ClosureId::WorkerFsim) {
                let (old, new) = (edges_at(&m, &pc), edges_at(&m, cand));
                for (edge, manifest) in &new {
                    if !old.contains_key(edge) {
                        moves.insert(key(
                            &row.id,
                            MoveKind::WorkerEdgeChanged,
                            ABSENT,
                            edge,
                            format!("{}{sfx}", m.at(cand, manifest)),
                        ));
                    }
                }
                for (edge, manifest) in &old {
                    if !new.contains_key(edge) {
                        moves.insert(key(
                            &row.id,
                            MoveKind::WorkerEdgeChanged,
                            edge,
                            ABSENT,
                            format!("{}{sfx}", m.at(&pc, manifest)),
                        ));
                    }
                }
            }
        }
        if row.id == CARD_ROW {
            card_moves(c.opts, &m, &row.id, &pc, cand, moves)?;
        }
    }
    if let Some(cand) = &candidate {
        for lift in c.lifts.lifts.iter().filter(|l| l.origin == row.repo) {
            for f in &lift.files {
                let want = hex_id(&f.blob);
                let got = m
                    .blob_id(cand, &f.path)
                    .unwrap_or_else(|| ABSENT.to_owned());
                if got != want {
                    moves.insert(key(
                        &row.id,
                        MoveKind::LiftBlob,
                        &want,
                        &got,
                        format!("{} (lift {})", m.at(cand, &f.path), lift.id),
                    ));
                }
            }
        }
    }
    Ok(candidate)
}

/// CardBlob moves from the active pin `corpus/fsim-seed-v1/<pinned rev>/cardpin.json` (B3D-WP-14-08): each file's
/// pinned `git_blob_hex` against its blob id at the candidate. No manifest at the pinned rev is zero moves.
fn card_moves(
    opts: &Options,
    m: &Mirror<'_>,
    row: &str,
    pinned: &str,
    cand: &str,
    moves: &mut BTreeSet<MoveKey>,
) -> Result<(), Fail> {
    let rel = format!("{CARDPIN_ROOT}/{pinned}/cardpin.json");
    let bytes = match fs::read(opts.root.join(&rel)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(Fail::Io(format!("{rel}: {e}"))),
        Ok(b) => b,
    };
    let (rev, files) = decode_cardpin(&bytes).map_err(|e| refused(530, format!("{rel}: {e}")))?;
    if rev != pinned {
        return Err(refused(
            530,
            format!("{rel}: `fsim_rev` {rev} is not the pinned rev {pinned} it is filed under"),
        ));
    }
    for (path, want) in files {
        let got = m.blob_id(cand, &path).unwrap_or_else(|| ABSENT.to_owned());
        if got != want {
            moves.insert(key(
                row,
                MoveKind::CardBlob,
                &want,
                &got,
                format!("{} ({rel})", m.at(cand, &path)),
            ));
        }
    }
    Ok(())
}

/// Probe every git row of the lock: the sorted moves, the P-8 probe and its digest. Writes nothing but the mirror.
pub fn observe(opts: &Options) -> Result<Observed, Fail> {
    let root = &opts.root;
    check_host(root, &opts.host)?;
    let toolchain = toolchain_channel(&read(root, TOOLCHAIN)?)
        .ok_or_else(|| refused(527, format!("{TOOLCHAIN}: no `[toolchain] channel` string")))?;
    let rows = load_lock(root)?;
    let lifts = load_lifts(root)?;
    if !is_utc_second(&opts.at) {
        return Err(Fail::Usage(format!(
            "`at` {:?} is not RFC 3339 UTC to the second",
            opts.at
        )));
    }
    let day0 = day_zero(&opts.git, root)?;
    let quarter = quarter(day0, &opts.at).ok_or_else(|| {
        Fail::Io(format!(
            "`at` {} is before day 0 ({}, the root commit's UTC date)",
            opts.at,
            utc_second(day0)
        ))
    })?;
    let records = store_records(root)?;
    let history = records.iter().rfind(|(_, r)| r.quarter < quarter);
    let cut = opts.since.as_ref().map(|d| format!("{d}T00:00:00Z"));
    let baseline = records
        .iter()
        .rfind(|(_, r)| cut.as_ref().is_none_or(|c| r.at < *c))
        .cloned();
    let mut moves = BTreeSet::new();
    let mut scope = BTreeSet::new();
    let mut probed = Vec::new();
    let mut notes = Vec::new();
    for row in &rows {
        let Some(pin) = pin_string(&row.pin) else {
            continue;
        };
        scope.insert((row.id.clone(), pin));
        let ctx = RowCtx {
            opts,
            row,
            lifts: &lifts,
            history: history.map(|h| &h.1),
        };
        let candidate = probe_row(&ctx, &mut moves, &mut notes)?;
        probed.push(RowProbe {
            row: row.id.clone(),
            candidate,
        });
    }
    let probe = Probe {
        host: opts.host.clone(),
        moves: moves.into_iter().collect(),
        scope: scope.into_iter().collect(),
        toolchain,
    };
    Ok(Observed {
        digest: probe_digest(&probe),
        probe,
        rows: probed,
        at: opts.at.clone(),
        quarter,
        history: history.map(|h| h.0.clone()),
        baseline,
        stack_rows: rows.len(),
        notes,
    })
}

// ------------------------------------------------------------------------------------------------ time

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (
        y,
        u32::try_from(m).unwrap_or(0),
        u32::try_from(d).unwrap_or(0),
    )
}

/// RFC 3339 UTC to the second with `Z`.
pub fn utc_second(unix: i64) -> String {
    let (y, m, d) = civil_from_days(unix.div_euclid(86_400));
    let s = unix.rem_euclid(86_400);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

pub fn now_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    utc_second(secs)
}

/// The UTC committer time (unix seconds) of HEAD's first-parent root commit (commit 1, ADR-SCOPE-05).
pub fn day_zero(g: &Git, root: &Path) -> Result<i64, Fail> {
    let roots = git_str(
        g,
        root,
        &["rev-list", "--max-parents=0", "--first-parent", "HEAD"],
    )
    .map_err(|e| Fail::Io(format!("day 0: {e}")))?;
    let first = roots
        .lines()
        .next()
        .ok_or_else(|| Fail::Io("day 0: HEAD has no root commit".to_owned()))?;
    let ct = git_str(g, root, &["log", "-1", "--format=%ct", first])
        .map_err(|e| Fail::Io(format!("day 0: {e}")))?;
    ct.parse()
        .map_err(|_| Fail::Io(format!("day 0: committer time {ct:?} is not an integer")))
}

/// The k ≥ 1 with `at` in [3(k−1), 3k) calendar months after day 0 (the UTC date of `day0_unix`). A boundary day a
/// month lacks falls at the start of the next month. `None` before day 0 or for a malformed `at`.
pub fn quarter(day0_unix: i64, at: &str) -> Option<u16> {
    if !is_utc_second(at) {
        return None;
    }
    let (y0, m0, d0) = civil_from_days(day0_unix.div_euclid(86_400));
    let y: i64 = at[0..4].parse().ok()?;
    let m: i64 = at[5..7].parse().ok()?;
    let d: i64 = at[8..10].parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let months = (y - y0) * 12 + (m - i64::from(m0)) - i64::from(d < i64::from(d0));
    if months < 0 {
        return None;
    }
    u16::try_from(months / 3 + 1).ok()
}

/// `docs/delivery/drift/<quarter>/<probe hex>.json`.
pub fn store_path(quarter: u16, probe: &[u8; 32]) -> String {
    format!("{STORE}/{quarter}/{}.json", hex(probe))
}

// ------------------------------------------------------------------------------------------------ record

/// Per RePin gate, its verified Pass records as (GateRecordId hex, scope), sorted.
pub type Admitted = BTreeMap<&'static str, Vec<(String, String)>>;

/// Per gate, the verified (`gates::verify_record`) Pass records: (GateRecordId hex, scope), sorted. A record that
/// does not verify is not counted.
pub fn admitted_records(root: &Path) -> Result<Admitted, Fail> {
    let mut out = BTreeMap::new();
    for gate in REPIN_GATES {
        let dir = root.join(gates::EXPORT_DIR).join(gate);
        let entries = match fs::read_dir(&dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                out.insert(gate, Vec::new());
                continue;
            }
            Err(e) => return Err(Fail::Io(format!("{}/{gate}: {e}", gates::EXPORT_DIR))),
            Ok(e) => e,
        };
        let mut ok = Vec::new();
        for e in entries {
            let e = e.map_err(|e| Fail::Io(format!("{}/{gate}: {e}", gates::EXPORT_DIR)))?;
            let name = e.file_name().to_string_lossy().into_owned();
            let Some(id) = name.strip_suffix(".json").filter(|n| hex_32(n).is_some()) else {
                continue;
            };
            if let Ok(rec) = gates::verify_record(&e.path())
                && rec.gate == gate
                && rec.verdict == Verdict::Pass
            {
                ok.push((id.to_owned(), rec.scope));
            }
        }
        ok.sort();
        out.insert(gate, ok);
    }
    Ok(out)
}

/// P-6: a move re-pins its row only when GATE-SUB-01, GATE-LIFT-01 and GATE-CARD-01a each have a verified Pass
/// record whose scope names the candidate commit; otherwise it holds (NoOp) and says which records are missing.
pub fn decide(row: &str, candidate: Option<&str>, admitted: &Admitted) -> DriftDecision {
    let Some(c) = candidate else {
        return DriftDecision::NoOp {
            reason: format!(
                "hold: {row} has no candidate revision (no release tag and no fetched HEAD) to re-pin to"
            ),
        };
    };
    let mut gates_ok = Vec::new();
    let mut missing = Vec::new();
    for g in REPIN_GATES {
        match admitted
            .get(g)
            .and_then(|v| v.iter().find(|(_, scope)| scope.contains(c)))
        {
            Some((id, _)) => gates_ok.push(id.clone()),
            None => missing.push(g),
        }
    }
    if missing.is_empty() {
        DriftDecision::RePin {
            rows: vec![row.to_owned()],
            gates: gates_ok,
            reason: format!(
                "re-pin {row} to {c}: GATE-SUB-01, GATE-LIFT-01 and GATE-CARD-01a admitted at {c}; merge the \
                 STACK-AMEND draft after review"
            ),
        }
    } else {
        DriftDecision::NoOp {
            reason: format!(
                "hold: no admitted {} record for {row} at {c} (P-6: RePin needs admitted gates)",
                missing.join(", ")
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stored {
    Written,
    /// An exact re-run: the file for this quarter and probe already exists and is returned unchanged.
    Existing,
    DryRun,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorded {
    /// Root-relative store path.
    pub path: String,
    pub bytes: Vec<u8>,
    pub stored: Stored,
    /// The STACK-AMEND draft written for a record with a RePin.
    pub amend: Option<String>,
}

fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

fn amend_draft(rel: &str, rec: &DriftRecord) -> String {
    let mut s = format!(
        "# STACK-AMEND draft: quarter {}, probe {}\n\nDrafted by `xtask substrate-probe --record` (§30.6 P-6, §30.10) \
         from `{rel}`. A human reviews and merges the franken-stack.lock change; the probe never edits the lock.\n\n\
         | Row | Move | From | To | Gates |\n|---|---|---|---|---|\n",
        rec.quarter,
        hex(&rec.probe)
    );
    for m in &rec.moves {
        if let DriftDecision::RePin { gates, .. } = &m.decision {
            s.push_str(&format!(
                "| {} | {} | `{}` | `{}` | {} |\n",
                m.key.row,
                m.key.kind,
                m.key.from,
                m.key.to,
                gates.join(", ")
            ));
        }
    }
    s
}

/// Decide every move, then write the record once at its store path (or return the existing file for an exact
/// re-run, or only compute it for a dry run).
pub fn record(opts: &Options, obs: &Observed, dry_run: bool) -> Result<Recorded, Fail> {
    let (at, quarter) = (obs.at.as_str(), obs.quarter);
    let rel = store_path(quarter, &obs.digest);
    let path = opts.root.join(&rel);
    if let Ok(bytes) = fs::read(&path) {
        return Ok(Recorded {
            path: rel,
            bytes,
            stored: Stored::Existing,
            amend: None,
        });
    }
    let admitted = if obs.probe.moves.is_empty() {
        BTreeMap::new()
    } else {
        admitted_records(&opts.root)?
    };
    let candidate = |row: &str| {
        obs.rows
            .iter()
            .find(|r| r.row == row)
            .and_then(|r| r.candidate.as_deref())
    };
    let moves = obs
        .probe
        .moves
        .iter()
        .map(|k| SiblingMove {
            key: k.clone(),
            kind: MoveKind::parse(&k.kind).unwrap_or(MoveKind::PinUnreachable),
            decision: decide(&k.row, candidate(&k.row), &admitted),
        })
        .collect();
    let rec = DriftRecord {
        quarter,
        at: at.to_owned(),
        probe: obs.digest,
        moves,
    };
    let defects = verify(&rec, &obs.probe);
    if !defects.is_empty() {
        return Err(refused(218, defects.join("; ")));
    }
    let bytes = p8::encode(&record_json(&rec)).map_err(|e| refused(218, e.to_string()))?;
    if dry_run {
        return Ok(Recorded {
            path: rel,
            bytes,
            stored: Stored::DryRun,
            amend: None,
        });
    }
    match write_new(&path, &bytes) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let bytes = fs::read(&path).map_err(|e| Fail::Io(format!("{rel}: {e}")))?;
            return Ok(Recorded {
                path: rel,
                bytes,
                stored: Stored::Existing,
                amend: None,
            });
        }
        Err(e) => return Err(Fail::Io(format!("{rel}: {e}"))),
    }
    let amend = if rec
        .moves
        .iter()
        .any(|m| matches!(m.decision, DriftDecision::RePin { .. }))
    {
        let a = format!(
            "docs/delivery/STACK-AMEND-q{quarter}-{}.md",
            hex(&obs.digest)
        );
        match write_new(&opts.root.join(&a), amend_draft(&rel, &rec).as_bytes()) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(Fail::Io(format!("{a}: {e}"))),
        }
        Some(a)
    } else {
        None
    };
    Ok(Recorded {
        path: rel,
        bytes,
        stored: Stored::Written,
        amend,
    })
}

// ------------------------------------------------------------------------------------------------ GATE-SUB-02

/// GATE-SUB-02's measurement document (BD-027; B3D-WP-00-12, -00F-7). `inputs` are the lock, toolchain, lift and host
/// registries and the drift record (the recorder stores each as a BLAKE3 blob, so the DriftRecord is evidence);
/// `results` bind the quarter, `at`, the probe (met iff `rederived`, a second probe without `--record`, equals it),
/// the move count, undecided moves (a decision whose reason is empty) and RePins whose `gates` are not exactly a
/// verified GATE-SUB-01, GATE-LIFT-01 and GATE-CARD-01a record in `admitted`; `controls` are empty.
pub fn gate_measure(
    record: &DriftRecord,
    record_rel: &str,
    rederived: &[u8; 32],
    admitted: &Admitted,
) -> Value {
    let undecided = record
        .moves
        .iter()
        .filter(|m| match &m.decision {
            DriftDecision::NoOp { reason } | DriftDecision::RePin { reason, .. } => {
                reason.trim().is_empty()
            }
        })
        .count();
    let unbacked = record
        .moves
        .iter()
        .filter(|m| match &m.decision {
            DriftDecision::RePin { gates, .. } => {
                gates.len() != REPIN_GATES.len()
                    || REPIN_GATES.iter().zip(gates).any(|(g, id)| {
                        !admitted
                            .get(g)
                            .is_some_and(|v| v.iter().any(|(x, _)| x == id))
                    })
            }
            DriftDecision::NoOp { .. } => false,
        })
        .count();
    let mut inputs = vec![
        record_rel.to_owned(),
        stack::LOCK.to_owned(),
        gates::HOSTS_TOML.to_owned(),
        lifts::REGISTRY.to_owned(),
        TOOLCHAIN.to_owned(),
    ];
    inputs.sort();
    let result = |name: &str, value: String, met: bool| {
        Value::Array(vec![Value::str(name), Value::str(value), Value::Bool(met)])
    };
    let threshold = |name: &str| Value::Array(vec![Value::str(name), Value::str("0")]);
    Value::object([
        ("controls", Value::Array(Vec::new())),
        (
            "inputs",
            Value::Array(inputs.into_iter().map(Value::str).collect()),
        ),
        ("n", Value::Int(1)),
        ("n_eff", Value::Null),
        (
            "results",
            Value::Array(vec![
                result("quarter", record.quarter.to_string(), true),
                result("at", record.at.clone(), true),
                result("probe", hex(&record.probe), *rederived == record.probe),
                result("moves", record.moves.len().to_string(), true),
                result("undecided_moves", undecided.to_string(), undecided == 0),
                result(
                    "repin_without_three_gates",
                    unbacked.to_string(),
                    unbacked == 0,
                ),
            ]),
        ),
        ("synthetic", Value::Bool(false)),
        (
            "thresholds",
            Value::Array(vec![
                threshold("undecided_moves"),
                threshold("repin_without_three_gates"),
            ]),
        ),
    ])
}

/// Under `xtask gate record` (`$FFOREST_GATE_MEASURE` set), write GATE-SUB-02's measurement document for the record
/// just written or returned, re-deriving the probe with a second probe at the same revisions.
fn write_measure(opts: &Options, r: &Recorded, path: &Path) -> Result<(), Fail> {
    let rec = decode_record(&r.bytes).map_err(|e| refused(218, format!("{}: {e}", r.path)))?;
    let again = observe(opts)?;
    let doc = gate_measure(&rec, &r.path, &again.digest, &admitted_records(&opts.root)?);
    let bytes = p8::encode(&doc).map_err(|e| refused(218, e.to_string()))?;
    fs::write(path, bytes)
        .map_err(|e| Fail::Io(format!("{}={}: {e}", gates::MEASURE_ENV, path.display())))
}

// ------------------------------------------------------------------------------------------------ command

/// The read verb's output: the moves (each marked new or already in the baseline record, with the row it touches)
/// and the probe digest.
pub fn read_report(obs: &Observed) -> String {
    let mut out = format!(
        "substrate-probe: host {}, toolchain {}, quarter {} at {}, {} of {} stack rows probed, history {}, baseline {}\n",
        obs.probe.host,
        obs.probe.toolchain,
        obs.quarter,
        obs.at,
        obs.rows.len(),
        obs.stack_rows,
        obs.history.as_deref().unwrap_or("none"),
        obs.baseline.as_ref().map_or("none", |b| b.0.as_str())
    );
    let seen: BTreeSet<&MoveKey> = obs
        .baseline
        .iter()
        .flat_map(|b| b.1.moves.iter().map(|m| &m.key))
        .collect();
    for k in &obs.probe.moves {
        out.push_str(&format!(
            "move {} {} from {} to {} at {}; touches {}; {}\n",
            k.row,
            k.kind,
            k.from,
            k.to,
            k.anchor,
            k.row,
            if seen.contains(k) {
                "in baseline"
            } else {
                "new since baseline"
            }
        ));
    }
    for n in &obs.notes {
        out.push_str(&format!("note: {n}\n"));
    }
    let json = p8::encode(&probe_json(&obs.probe)).unwrap_or_default();
    out.push_str(&format!("probe-json {}\n", String::from_utf8_lossy(&json)));
    out.push_str(&format!(
        "probe {} ({} moves)\n",
        hex(&obs.digest),
        obs.probe.moves.len()
    ));
    out
}

struct Args {
    opts: Options,
    record: bool,
    dry_run: bool,
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            _ => c.is_ascii_digit(),
        })
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("current dir: {e}"))?;
    let mut host = None;
    let mut since = None;
    let mut root = PathBuf::from(".");
    let mut origins = BTreeMap::new();
    let (mut record, mut dry_run) = (false, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().cloned().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--host" => host = Some(value()?),
            "--since" => {
                let d = value()?;
                if !is_date(&d) {
                    return Err(format!("--since {d:?} is not YYYY-MM-DD"));
                }
                since = Some(d);
            }
            "--root" => root = PathBuf::from(value()?),
            "--origin" => {
                let v = value()?;
                let (row, path) = v
                    .split_once('=')
                    .filter(|(r, p)| !r.is_empty() && !p.is_empty())
                    .ok_or(format!("--origin {v:?} is not <row>=<clone>"))?;
                origins.insert(row.to_owned(), cwd.join(path));
            }
            "--record" => record = true,
            "--dry-run" => dry_run = true,
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    if dry_run && !record {
        return Err("--dry-run applies to --record".to_owned());
    }
    Ok(Args {
        opts: Options {
            root,
            host: host.ok_or("--host <HostId> is required")?,
            since,
            at: now_utc(),
            origins,
            git: Git::default(),
        },
        record,
        dry_run,
    })
}

/// `xtask substrate-probe …`: the move list (read) or the record (`--record`) on stdout, status on stderr.
pub fn command(args: &[String]) -> u8 {
    let a = match parse_args(args) {
        Ok(a) => a,
        Err(m) => {
            eprintln!("FFOREST-REF-110 UsageError: {m}\n{USAGE}");
            return 2;
        }
    };
    let run = || -> Result<String, Fail> {
        let obs = observe(&a.opts)?;
        if !a.record {
            return Ok(read_report(&obs));
        }
        let r = record(&a.opts, &obs, a.dry_run)?;
        let measure = std::env::var_os(gates::MEASURE_ENV).filter(|_| !a.dry_run);
        if let Some(path) = &measure {
            write_measure(&a.opts, &r, Path::new(path))?;
        }
        let repins = decode_record(&r.bytes).map_or(0, |rec| {
            rec.moves
                .iter()
                .filter(|m| matches!(m.decision, DriftDecision::RePin { .. }))
                .count()
        });
        // Under `xtask gate record` stderr is part of the execution digest, so the line names the record but not
        // whether this run wrote it: an exact re-run must reproduce the first run's outputs to be a duplicate.
        eprintln!(
            "substrate-probe --record: {} {} ({} moves, {repins} RePin, probe {}){}",
            match (r.stored, measure.is_some()) {
                (_, true) => "record",
                (Stored::Written, false) => "wrote",
                (Stored::Existing, false) => "returned the prior record",
                (Stored::DryRun, false) => "dry run, nothing written for",
            },
            r.path,
            obs.probe.moves.len(),
            hex(&obs.digest),
            r.amend
                .as_ref()
                .filter(|_| measure.is_none())
                .map_or_else(String::new, |a| format!("; drafted {a}"))
        );
        Ok(format!("{}\n", String::from_utf8_lossy(&r.bytes)))
    };
    match run() {
        Ok(out) => {
            print!("{out}");
            0
        }
        Err(f) => {
            eprintln!("{f}");
            f.exit()
        }
    }
}
