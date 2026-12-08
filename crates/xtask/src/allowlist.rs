//! FMT-ALLOW-1 milestone allowlists (`registries/allowlist.toml`), the FMT-VERBPLACE-1 verb placement manifest and
//! `xtask check-allowlist` (§31.8–§31.10, BD-004). The check refuses FFOREST-REF-523 NotOnAllowlist (exit 8) for any
//! workspace member, crate directory, bin target, verb placement or CI workflow file the active milestone has not
//! unlocked, and for a malformed or unratified allowlist. The WIP alarm (after M1) warns and exits 0; it never blocks
//! (ADR-SCOPE-02). LOC is reported, never a control (ADR-SCOPE-03).
//!
//! The check is split into [`inventory`] (what the tree holds: `cargo metadata` of each workspace present, crate
//! directories, bin targets, workflow files, the verb registry and placement manifest, commit times for the alarm) and
//! the pure [`evaluate`], so the rules are tested over hand-built inventories as well as real fixture trees.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::gates::{self, MeasureDoc, Milestone, controls};
use crate::toml::{self, Table, Value};
use crate::{p8, sha256};

pub const ALLOWLIST_TOML: &str = "registries/allowlist.toml";
pub const VERBS_TOML: &str = "registries/verbs.toml";
pub const VERBS_DIR: &str = "crates/fforest-cli/src/verbs";
pub const PLACEMENT_TOML: &str = "crates/fforest-cli/src/verbs/placement.toml";
pub const WORKFLOWS_DIR: &str = ".github/workflows";
/// FFOREST-REF-523 NotOnAllowlist (§31.9), exit 8.
pub const REFUSAL_CODE: u16 = 523;
pub const EXIT_CODE: u8 = 8;
/// `built` at or below `verb_milestone_ceiling` (FMT-VERBPLACE-1).
pub const BUILT_FULL: [&str; 3] = ["dispatch", "discovery", "robot-docs"];
/// `built` above the ceiling, and at the ceiling for a row whose handler adapter is absent (B3D-WP-11b-30).
pub const BUILT_LOCKED: [&str; 1] = ["locked-name"];

const DAY: i64 = 86_400;

const HEADER: &str = "\
# registries/allowlist.toml: FMT-ALLOW-1 milestone allowlists (§31.8, BD-004), §30.6 TOML subset.
# `active` names the row `xtask check-allowlist` enforces. Rows after M0 unlock only with the owner-ratified
# milestone-close ADR named by approval_path/approval_sha256; a slot-12 crate only with an [[allow.amendment]].
# Agents may draft amendments, never ratify them, and never edit `implemented` (§31.9, B3D-WP-00-03/-04).
# Boundaries from M2: six of the seven M0 boundary modules split into M2 crates (§31.4 \"Modules → M2 split\");
# fforest-gym::arena (\"→split\", no named crate) stays a boundary (BD-004 reading, for owner review).
";

// ------------------------------------------------------------------------------------------------ types

spelled_enum!(
    /// §30.8 closures. A closure's crates live under its root (Main: the repository root).
    ClosureId {
        Main,
        Ingest,
        WorkerFsim,
        Mcp,
        ExternalFa,
        Experimental
    }
);
spelled_enum!(
    /// §31.8 artifact kinds: Tooling is exactly `xtask`; the rest are `fforest-*` (check-names, BD-002).
    ArtifactKind {
        Product,
        Tooling,
        Worker,
        Research
    }
);

impl ClosureId {
    /// The closure's workspace root in this repository; `ExternalFa` is FA's own graph, outside it (§30.6).
    pub fn root(self) -> Option<&'static str> {
        match self {
            ClosureId::Main => Some(""),
            ClosureId::Ingest => Some("ingest"),
            ClosureId::WorkerFsim => Some("worker-fsim"),
            ClosureId::Mcp => Some("mcp"),
            ClosureId::Experimental => Some("experimental"),
            ClosureId::ExternalFa => None,
        }
    }

    /// The repository-relative directory of crate `name` in this closure: every crate sits under its workspace's
    /// `crates/` directory (`crates/<name>`, `ingest/crates/<name>`, …).
    pub fn crate_dir(self, name: &str) -> Option<String> {
        match self.root()? {
            "" => Some(format!("crates/{name}")),
            r => Some(format!("{r}/crates/{name}")),
        }
    }

    /// Whether a package of `kind` may sit in this closure (§31.8; the experimental closure holds only Research).
    pub fn admits(self, kind: ArtifactKind) -> bool {
        matches!(
            (self, kind),
            (
                ClosureId::Main,
                ArtifactKind::Product | ArtifactKind::Tooling
            ) | (ClosureId::Ingest | ClosureId::Mcp, ArtifactKind::Product)
                | (ClosureId::WorkerFsim, ArtifactKind::Worker)
                | (ClosureId::Experimental, ArtifactKind::Research)
        )
    }

    /// The closure a repository-relative crate directory belongs to, by its first path component.
    pub fn of_dir(dir: &str) -> ClosureId {
        let first = dir.split('/').next().unwrap_or("");
        ClosureId::ALL
            .iter()
            .copied()
            .find(|c| c.root().is_some_and(|r| !r.is_empty() && r == first))
            .unwrap_or(ClosureId::Main)
    }
}

/// An owner approval: a repository path and the SHA-256 of the file's raw bytes (the FMT-DISTTGT-1 form).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    pub path: String,
    pub sha256: [u8; 32],
}

/// `[[allow.amendment]]`: the owner's OPEN-SCOPE-1 ratification of a slot-12 crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Amendment {
    pub krate: String,
    pub approval: Approval,
}

/// One `[[allow]]` row (§31.8 MilestoneAllowlist).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MilestoneAllowlist {
    pub milestone: Milestone,
    pub verb_milestone_ceiling: Milestone,
    pub max_main_crates: Option<u16>,
    pub approval: Option<Approval>,
    pub bins: Vec<(String, String)>,
    pub boundaries: Vec<String>,
    pub registries: Vec<String>,
    pub crates: BTreeMap<ClosureId, Vec<String>>,
    pub kinds: BTreeMap<String, ArtifactKind>,
    pub amendments: Vec<Amendment>,
}

impl MilestoneAllowlist {
    /// The closure a crate is listed under on this row.
    pub fn closure_of(&self, krate: &str) -> Option<ClosureId> {
        self.crates
            .iter()
            .find(|(_, names)| names.iter().any(|n| n == krate))
            .map(|(c, _)| *c)
    }

    pub fn main_crates(&self) -> &[String] {
        self.crates.get(&ClosureId::Main).map_or(&[], Vec::as_slice)
    }
}

/// `[alarm]` (§31.8 WipAlarm).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WipAlarm {
    pub after: Milestone,
    pub max_active: u16,
    pub window_days: u16,
}

/// The whole FMT-ALLOW-1 file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowFile {
    pub active: Milestone,
    pub implemented: Vec<String>,
    pub alarm: WipAlarm,
    pub rows: Vec<MilestoneAllowlist>,
}

impl AllowFile {
    pub fn row(&self, m: Milestone) -> Option<&MilestoneAllowlist> {
        self.rows.iter().find(|r| r.milestone == m)
    }
}

/// A check failure. `code` 523 is NotOnAllowlist; 527 a §30.6 subset violation (the reader's own refusal); `None`
/// an unreadable input or failed tool (exit 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowError {
    pub code: Option<u16>,
    pub message: String,
}

impl AllowError {
    pub fn exit(&self) -> u8 {
        match self.code {
            Some(_) => EXIT_CODE,
            None => 5,
        }
    }
}

impl fmt::Display for AllowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(REFUSAL_CODE) => write!(f, "FFOREST-REF-523 NotOnAllowlist: {}", self.message),
            _ => f.write_str(&self.message),
        }
    }
}

pub fn not_on_allowlist(message: impl Into<String>) -> AllowError {
    AllowError {
        code: Some(REFUSAL_CODE),
        message: message.into(),
    }
}

fn io_error(message: impl Into<String>) -> AllowError {
    AllowError {
        code: None,
        message: format!("check-allowlist: {}", message.into()),
    }
}

// ------------------------------------------------------------------------------------------------ FMT-ALLOW-1 codec

const TOP_KEYS: &[&str] = &["active", "implemented", "alarm", "allow"];
const ROW_KEYS: &[&str] = &[
    "milestone",
    "verb_milestone_ceiling",
    "max_main_crates",
    "approval_path",
    "approval_sha256",
    "bins",
    "boundaries",
    "registries",
    "crates",
    "kinds",
    "amendment",
];

fn want<'a>(t: &'a Table, key: &str, ctx: &str) -> Result<&'a Value, AllowError> {
    t.get(key)
        .ok_or_else(|| not_on_allowlist(format!("{ctx}: missing key `{key}`")))
}

fn want_str<'a>(t: &'a Table, key: &str, ctx: &str) -> Result<&'a str, AllowError> {
    match want(t, key, ctx)? {
        Value::Str(s) => Ok(s),
        _ => Err(not_on_allowlist(format!("{ctx}: `{key}` must be a string"))),
    }
}

fn want_milestone(t: &Table, key: &str, ctx: &str) -> Result<Milestone, AllowError> {
    let s = want_str(t, key, ctx)?;
    Milestone::parse(s)
        .ok_or_else(|| not_on_allowlist(format!("{ctx}: `{key}` = \"{s}\" is not M0…M4")))
}

fn want_u16(t: &Table, key: &str, ctx: &str) -> Result<u16, AllowError> {
    match want(t, key, ctx)? {
        Value::Int(n) => u16::try_from(*n)
            .map_err(|_| not_on_allowlist(format!("{ctx}: `{key}` = {n} is not a u16"))),
        _ => Err(not_on_allowlist(format!(
            "{ctx}: `{key}` must be an integer"
        ))),
    }
}

fn str_array(v: &Value, what: &str) -> Result<Vec<String>, AllowError> {
    let Value::Array(items) = v else {
        return Err(not_on_allowlist(format!(
            "{what} must be an array of strings"
        )));
    };
    items
        .iter()
        .map(|i| match i {
            Value::Str(s) => Ok(s.clone()),
            _ => Err(not_on_allowlist(format!(
                "{what} must be an array of strings"
            ))),
        })
        .collect()
}

/// A strictly sorted string list (sorted, no duplicates): the canonical form and a duplicate-name guard.
fn sorted_unique(items: &[String], what: &str) -> Result<(), AllowError> {
    for w in items.windows(2) {
        if w[0] >= w[1] {
            return Err(not_on_allowlist(format!(
                "{what}: `{}` and `{}` are out of order or duplicated (sorted, unique)",
                w[0], w[1]
            )));
        }
    }
    Ok(())
}

fn parse_sha256(s: &str, what: &str) -> Result<[u8; 32], AllowError> {
    let bytes = s.as_bytes();
    if bytes.len() != 64
        || !bytes
            .iter()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
    {
        return Err(not_on_allowlist(format!(
            "{what}: `{s}` is not 64 lowercase hex digits"
        )));
    }
    let mut out = [0u8; 32];
    for (i, pair) in bytes.chunks(2).enumerate() {
        let hexval = |b: u8| {
            if b.is_ascii_digit() {
                b - b'0'
            } else {
                b - b'a' + 10
            }
        };
        out[i] = (hexval(pair[0]) << 4) | hexval(pair[1]);
    }
    Ok(out)
}

fn approval_from(
    t: &Table,
    path_key: &str,
    sha_key: &str,
    ctx: &str,
) -> Result<Option<Approval>, AllowError> {
    match (t.get(path_key), t.get(sha_key)) {
        (None, None) => Ok(None),
        (Some(_), Some(_)) => Ok(Some(Approval {
            path: want_str(t, path_key, ctx)?.to_owned(),
            sha256: parse_sha256(want_str(t, sha_key, ctx)?, &format!("{ctx} `{sha_key}`"))?,
        })),
        _ => Err(not_on_allowlist(format!(
            "{ctx}: `{path_key}` and `{sha_key}` come together (B3D-WP-00-03 (3))"
        ))),
    }
}

/// Decode FMT-ALLOW-1 bytes (strict keys; closure keys and kinds are unit-variant names, B3D-WP-00-16).
pub fn parse_allowlist(file: &str, bytes: &[u8]) -> Result<AllowFile, AllowError> {
    let doc = toml::parse(file, bytes).map_err(|v| AllowError {
        code: Some(toml::REFUSAL_CODE),
        message: v.to_string(),
    })?;
    let root = &doc.root;
    for (key, _) in &root.entries {
        if !TOP_KEYS.contains(&key.as_str()) {
            return Err(not_on_allowlist(format!(
                "{file}: top-level `{key}` is not an FMT-ALLOW-1 key"
            )));
        }
    }
    let active = want_milestone(root, "active", file)?;
    let implemented = str_array(
        want(root, "implemented", file)?,
        &format!("{file}: `implemented`"),
    )?;
    let Value::Table(alarm) = want(root, "alarm", file)? else {
        return Err(not_on_allowlist(format!("{file}: `alarm` must be a table")));
    };
    let actx = format!("{file} [alarm]");
    for (key, _) in &alarm.entries {
        if !["after", "max_active", "window_days"].contains(&key.as_str()) {
            return Err(not_on_allowlist(format!(
                "{actx}: `{key}` is not a WipAlarm field"
            )));
        }
    }
    let alarm = WipAlarm {
        after: want_milestone(alarm, "after", &actx)?,
        max_active: want_u16(alarm, "max_active", &actx)?,
        window_days: want_u16(alarm, "window_days", &actx)?,
    };
    let Value::Array(items) = want(root, "allow", file)? else {
        return Err(not_on_allowlist(format!(
            "{file}: `allow` must be an array of tables"
        )));
    };
    let mut rows = Vec::new();
    for item in items {
        let Value::Table(t) = item else {
            return Err(not_on_allowlist(format!(
                "{file}: `allow` must be an array of tables"
            )));
        };
        rows.push(row_from_table(file, t)?);
    }
    Ok(AllowFile {
        active,
        implemented,
        alarm,
        rows,
    })
}

fn row_from_table(file: &str, t: &Table) -> Result<MilestoneAllowlist, AllowError> {
    let milestone = want_milestone(t, "milestone", &format!("{file} [[allow]]"))?;
    let ctx = format!("{file} [[allow]] {milestone}");
    for (key, _) in &t.entries {
        if !ROW_KEYS.contains(&key.as_str()) {
            return Err(not_on_allowlist(format!(
                "{ctx}: `{key}` is not an FMT-ALLOW-1 field"
            )));
        }
    }
    let max_main_crates = match t.get("max_main_crates") {
        None => None,
        Some(_) => Some(want_u16(t, "max_main_crates", &ctx)?),
    };
    let Value::Array(pairs) = want(t, "bins", &ctx)? else {
        return Err(not_on_allowlist(format!(
            "{ctx}: `bins` must be an array of [crate, bin] pairs"
        )));
    };
    let mut bins = Vec::new();
    for p in pairs {
        let pair = str_array(p, &format!("{ctx} `bins` entry"))?;
        let [krate, bin] = pair.as_slice() else {
            return Err(not_on_allowlist(format!(
                "{ctx}: a `bins` entry must be a [crate, bin] pair"
            )));
        };
        bins.push((krate.clone(), bin.clone()));
    }
    for w in bins.windows(2) {
        if w[0] >= w[1] {
            return Err(not_on_allowlist(format!(
                "{ctx} `bins`: {:?} and {:?} are out of order or duplicated (sorted, unique)",
                w[0], w[1]
            )));
        }
    }
    let boundaries = str_array(want(t, "boundaries", &ctx)?, &format!("{ctx} `boundaries`"))?;
    sorted_unique(&boundaries, &format!("{ctx} `boundaries`"))?;
    for b in &boundaries {
        if b.split_once("::")
            .is_none_or(|(c, m)| c.is_empty() || m.is_empty() || m.contains("::"))
        {
            return Err(not_on_allowlist(format!(
                "{ctx} `boundaries`: `{b}` is not a `crate::module` string"
            )));
        }
    }
    let registries = str_array(want(t, "registries", &ctx)?, &format!("{ctx} `registries`"))?;
    sorted_unique(&registries, &format!("{ctx} `registries`"))?;
    let Value::Table(ct) = want(t, "crates", &ctx)? else {
        return Err(not_on_allowlist(format!("{ctx}: `crates` must be a table")));
    };
    let mut crates = BTreeMap::new();
    for (key, v) in &ct.entries {
        let Some(closure) = ClosureId::parse(key) else {
            return Err(not_on_allowlist(format!(
                "{ctx} [allow.crates]: key `{key}` is not a ClosureId variant name (Main, Ingest, WorkerFsim, Mcp, ExternalFa, Experimental)"
            )));
        };
        let names = str_array(v, &format!("{ctx} [allow.crates] {key}"))?;
        sorted_unique(&names, &format!("{ctx} [allow.crates] {key}"))?;
        crates.insert(closure, names);
    }
    let Value::Table(kt) = want(t, "kinds", &ctx)? else {
        return Err(not_on_allowlist(format!("{ctx}: `kinds` must be a table")));
    };
    let mut kinds = BTreeMap::new();
    for (name, v) in &kt.entries {
        let Value::Str(s) = v else {
            return Err(not_on_allowlist(format!(
                "{ctx} [allow.kinds] {name}: the kind must be a string"
            )));
        };
        let Some(kind) = ArtifactKind::parse(s) else {
            return Err(not_on_allowlist(format!(
                "{ctx} [allow.kinds] {name}: `{s}` is not an ArtifactKind variant name (Product, Tooling, Worker, Research)"
            )));
        };
        kinds.insert(name.clone(), kind);
    }
    let mut amendments = Vec::new();
    if let Some(v) = t.get("amendment") {
        let Value::Array(items) = v else {
            return Err(not_on_allowlist(format!(
                "{ctx}: `amendment` must be an array of tables"
            )));
        };
        for item in items {
            let Value::Table(a) = item else {
                return Err(not_on_allowlist(format!(
                    "{ctx}: `amendment` must be an array of tables"
                )));
            };
            let actx = format!("{ctx} [[allow.amendment]]");
            for (key, _) in &a.entries {
                if !["crate", "approval_path", "approval_sha256"].contains(&key.as_str()) {
                    return Err(not_on_allowlist(format!(
                        "{actx}: `{key}` is not an amendment field"
                    )));
                }
            }
            amendments.push(Amendment {
                krate: want_str(a, "crate", &actx)?.to_owned(),
                approval: approval_from(a, "approval_path", "approval_sha256", &actx)?.ok_or_else(
                    || not_on_allowlist(format!("{actx}: missing approval_path/approval_sha256")),
                )?,
            });
        }
    }
    Ok(MilestoneAllowlist {
        milestone,
        verb_milestone_ceiling: want_milestone(t, "verb_milestone_ceiling", &ctx)?,
        max_main_crates,
        approval: approval_from(t, "approval_path", "approval_sha256", &ctx)?,
        bins,
        boundaries,
        registries,
        crates,
        kinds,
        amendments,
    })
}

fn strs(items: &[String]) -> Value {
    Value::Array(items.iter().map(|s| Value::Str(s.clone())).collect())
}

/// The canonical FMT-ALLOW-1 bytes: header comment plus `toml::to_canonical` in field order.
pub fn to_toml(file: &AllowFile) -> Vec<u8> {
    let mut root = Table::default();
    root.entries.push((
        "active".to_owned(),
        Value::Str(file.active.name().to_owned()),
    ));
    root.entries
        .push(("implemented".to_owned(), strs(&file.implemented)));
    let mut alarm = Table::default();
    alarm.entries.push((
        "after".to_owned(),
        Value::Str(file.alarm.after.name().to_owned()),
    ));
    alarm.entries.push((
        "max_active".to_owned(),
        Value::Int(i64::from(file.alarm.max_active)),
    ));
    alarm.entries.push((
        "window_days".to_owned(),
        Value::Int(i64::from(file.alarm.window_days)),
    ));
    root.entries.push(("alarm".to_owned(), Value::Table(alarm)));
    let rows = file
        .rows
        .iter()
        .map(|r| Value::Table(row_table(r)))
        .collect();
    root.entries.push(("allow".to_owned(), Value::Array(rows)));
    let mut out = HEADER.as_bytes().to_vec();
    out.extend(toml::to_canonical(&toml::Document { root }));
    out
}

fn row_table(r: &MilestoneAllowlist) -> Table {
    let mut t = Table::default();
    let mut put = |k: &str, v: Value| t.entries.push((k.to_owned(), v));
    put("milestone", Value::Str(r.milestone.name().to_owned()));
    put(
        "verb_milestone_ceiling",
        Value::Str(r.verb_milestone_ceiling.name().to_owned()),
    );
    if let Some(n) = r.max_main_crates {
        put("max_main_crates", Value::Int(i64::from(n)));
    }
    if let Some(a) = &r.approval {
        put("approval_path", Value::Str(a.path.clone()));
        put("approval_sha256", Value::Str(crate::gates::hex(&a.sha256)));
    }
    put(
        "bins",
        Value::Array(
            r.bins
                .iter()
                .map(|(c, b)| Value::Array(vec![Value::Str(c.clone()), Value::Str(b.clone())]))
                .collect(),
        ),
    );
    put("boundaries", strs(&r.boundaries));
    put("registries", strs(&r.registries));
    let mut crates = Table::default();
    for (c, names) in &r.crates {
        crates.entries.push((c.name().to_owned(), strs(names)));
    }
    put("crates", Value::Table(crates));
    let mut kinds = Table::default();
    for (name, k) in &r.kinds {
        kinds
            .entries
            .push((name.clone(), Value::Str(k.name().to_owned())));
    }
    put("kinds", Value::Table(kinds));
    if !r.amendments.is_empty() {
        let items = r
            .amendments
            .iter()
            .map(|a| {
                let mut at = Table::default();
                at.entries
                    .push(("crate".to_owned(), Value::Str(a.krate.clone())));
                at.entries.push((
                    "approval_path".to_owned(),
                    Value::Str(a.approval.path.clone()),
                ));
                at.entries.push((
                    "approval_sha256".to_owned(),
                    Value::Str(crate::gates::hex(&a.approval.sha256)),
                ));
                Value::Table(at)
            })
            .collect();
        put("amendment", Value::Array(items));
    }
    t
}

// ------------------------------------------------------------------------------------------------ FMT-VERBPLACE-1

/// One FMT-VERBPLACE-1 `[[verb]]` row (written by BD-302's generator).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementRow {
    pub name: String,
    pub milestone: Milestone,
    pub built: Vec<String>,
}

/// Read the placement manifest: one `[[verb]]` per verbs.toml row, sorted by name, keys exactly name, milestone,
/// built. Any defect refuses 523.
pub fn read_placement(bytes: &[u8]) -> Result<Vec<PlacementRow>, AllowError> {
    let doc = toml::parse(PLACEMENT_TOML, bytes).map_err(|v| AllowError {
        code: Some(toml::REFUSAL_CODE),
        message: v.to_string(),
    })?;
    let mut rows = Vec::new();
    for (key, v) in &doc.root.entries {
        let (true, Value::Array(items)) = (key == "verb", v) else {
            return Err(not_on_allowlist(format!(
                "{PLACEMENT_TOML}: top-level `{key}` is not FMT-VERBPLACE-1 (only [[verb]] rows)"
            )));
        };
        for item in items {
            let Value::Table(t) = item else {
                return Err(not_on_allowlist(format!(
                    "{PLACEMENT_TOML}: `verb` must be an array of tables"
                )));
            };
            let name = want_str(t, "name", &format!("{PLACEMENT_TOML} [[verb]]"))?.to_owned();
            let ctx = format!("{PLACEMENT_TOML} verb `{name}`");
            for (k, _) in &t.entries {
                if !["name", "milestone", "built"].contains(&k.as_str()) {
                    return Err(not_on_allowlist(format!(
                        "{ctx}: `{k}` is not an FMT-VERBPLACE-1 field"
                    )));
                }
            }
            rows.push(PlacementRow {
                milestone: want_milestone(t, "milestone", &ctx)?,
                built: str_array(want(t, "built", &ctx)?, &format!("{ctx} `built`"))?,
                name,
            });
        }
    }
    for w in rows.windows(2) {
        if w[0].name >= w[1].name {
            return Err(not_on_allowlist(format!(
                "{PLACEMENT_TOML}: verbs `{}` and `{}` are out of order or duplicated (one row per verb, sorted by name)",
                w[0].name, w[1].name
            )));
        }
    }
    Ok(rows)
}

/// The `name` and `milestone` of each FMT-VERBS-1 `[[verb]]` row; every other field is ignored (B3D-WP-00-05).
pub fn read_verbs(bytes: &[u8]) -> Result<Vec<(String, Milestone)>, AllowError> {
    let doc = toml::parse(VERBS_TOML, bytes).map_err(|v| AllowError {
        code: Some(toml::REFUSAL_CODE),
        message: v.to_string(),
    })?;
    let mut out = Vec::new();
    if let Some(v) = doc.root.get("verb") {
        let Value::Array(items) = v else {
            return Err(not_on_allowlist(format!(
                "{VERBS_TOML}: `verb` must be an array of tables"
            )));
        };
        for item in items {
            let Value::Table(t) = item else {
                return Err(not_on_allowlist(format!(
                    "{VERBS_TOML}: `verb` must be an array of tables"
                )));
            };
            let name = want_str(t, "name", &format!("{VERBS_TOML} [[verb]]"))?.to_owned();
            let m = want_milestone(t, "milestone", &format!("{VERBS_TOML} verb `{name}`"))?;
            out.push((name, m));
        }
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------ inventory

/// A workspace member reported by `cargo metadata`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub closure: ClosureId,
    pub name: String,
    /// Repository-relative crate directory (the parent of its manifest_path).
    pub dir: String,
    pub bins: Vec<String>,
}

/// A directory holding a `Cargo.toml` with a `[package]` table, member or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateDir {
    pub closure: ClosureId,
    pub dir: String,
    /// The `[package]` name, when the manifest states it on a `name = "…"` line.
    pub name: Option<String>,
}

/// Everything the check reads from the tree.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Inventory {
    pub packages: Vec<Package>,
    pub crate_dirs: Vec<CrateDir>,
    pub workflow_files: Vec<String>,
    /// Whether `crates/fforest-cli/src/verbs/` exists (the placement manifest is then required).
    pub verbs_dir: bool,
    pub verbs: Vec<(String, Milestone)>,
    /// The placement manifest's bytes, when present.
    pub placement: Option<Vec<u8>>,
    /// Committer time of the checked commit, when the alarm applies and git is available.
    pub head_time: Option<i64>,
    /// Committer times of the commits touching each crate directory, when the alarm applies.
    pub commit_times: BTreeMap<String, Vec<i64>>,
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned())
}

/// `cargo metadata --no-deps` of the workspace at `dir` (repository-relative `rel`).
fn metadata(root: &Path, closure: ClosureId, rel: &str) -> Result<Vec<Package>, AllowError> {
    let dir = root.join(rel);
    let out = Command::new(cargo())
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(&dir)
        .output()
        .map_err(|e| io_error(format!("cargo metadata in `{}`: {e}", dir.display())))?;
    if !out.status.success() {
        return Err(io_error(format!(
            "cargo metadata in `{}` failed: {}",
            dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let meta = p8::parse_lenient(&out.stdout)
        .map_err(|e| io_error(format!("cargo metadata output: {e}")))?;
    let canonical_root =
        fs::canonicalize(root).map_err(|e| io_error(format!("`{}`: {e}", root.display())))?;
    let mut pkgs = Vec::new();
    for p in meta
        .get("packages")
        .and_then(p8::Value::as_array)
        .unwrap_or(&[])
    {
        let name = p
            .get("name")
            .and_then(p8::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let manifest = p
            .get("manifest_path")
            .and_then(p8::Value::as_str)
            .unwrap_or_default();
        let crate_dir = Path::new(manifest).parent().unwrap_or(Path::new(""));
        let crate_dir = fs::canonicalize(crate_dir).unwrap_or_else(|_| crate_dir.to_path_buf());
        let dir = crate_dir
            .strip_prefix(&canonical_root)
            .map(|d| d.to_string_lossy().replace('\\', "/"))
            .map_err(|_| {
                io_error(format!(
                    "package `{name}` lies outside `{}`",
                    root.display()
                ))
            })?;
        let mut bins = Vec::new();
        for t in p
            .get("targets")
            .and_then(p8::Value::as_array)
            .unwrap_or(&[])
        {
            let is_bin = t
                .get("kind")
                .and_then(p8::Value::as_array)
                .is_some_and(|k| k.iter().any(|x| x.as_str() == Some("bin")));
            if is_bin && let Some(n) = t.get("name").and_then(p8::Value::as_str) {
                bins.push(n.to_owned());
            }
        }
        bins.sort();
        pkgs.push(Package {
            closure,
            name,
            dir,
            bins,
        });
    }
    Ok(pkgs)
}

/// Directories skipped by the crate-directory scan: VCS and build output, hidden directories (tool state such as
/// `.git`, `.beads`, `.scratch`, a build runner's target pools) and `worker-fsim/vendor/` (exports are dependencies,
/// not members, §30.6 P-1).
fn skipped(rel: &str, name: &str) -> bool {
    name.starts_with('.') || name == "target" || rel == "worker-fsim/vendor"
}

fn scan_crate_dirs(root: &Path, rel: &str, out: &mut Vec<CrateDir>) -> Result<(), AllowError> {
    let dir = root.join(rel);
    let manifest = dir.join("Cargo.toml");
    if manifest.is_file() {
        let text = fs::read_to_string(&manifest)
            .map_err(|e| io_error(format!("`{}`: {e}", manifest.display())))?;
        if text.lines().any(|l| l.trim() == "[package]") {
            out.push(CrateDir {
                closure: ClosureId::of_dir(rel),
                dir: rel.to_owned(),
                name: package_name(&text),
            });
        }
    }
    let mut entries: Vec<_> = fs::read_dir(&dir)
        .map_err(|e| io_error(format!("`{}`: {e}", dir.display())))?
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    for name in entries {
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if !skipped(&child, &name) {
            scan_crate_dirs(root, &child, out)?;
        }
    }
    Ok(())
}

/// The `name = "…"` line of a manifest's `[package]` table.
fn package_name(text: &str) -> Option<String> {
    let mut in_package = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_package = l == "[package]";
        } else if in_package && let Some(rest) = l.strip_prefix("name") {
            let v = rest.trim_start().strip_prefix('=')?.trim();
            return v.strip_prefix('"')?.split('"').next().map(str::to_owned);
        }
    }
    None
}

fn files_under(dir: &Path, rel: &str, out: &mut Vec<String>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let child = format!("{rel}/{name}");
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            files_under(&e.path(), &child, out);
        } else {
            out.push(child);
        }
    }
}

fn git_times(root: &Path, args: &[&str]) -> Result<Vec<i64>, AllowError> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| io_error(format!("git {args:?}: {e}")))?;
    if !out.status.success() {
        return Err(io_error(format!(
            "git {args:?}: {} (the WIP alarm counts commits, so it needs the repository)",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| {
            l.trim()
                .parse::<i64>()
                .map_err(|_| io_error(format!("git {args:?}: bad time `{l}`")))
        })
        .collect()
}

/// The members of every workspace present under `root` (one per closure root), by `cargo metadata --no-deps`,
/// sorted by directory. `xtask check-names` (BD-002) reads the same list.
pub fn packages(root: &Path) -> Result<Vec<Package>, AllowError> {
    let mut packages = Vec::new();
    for closure in ClosureId::ALL {
        let Some(rel) = closure.root() else { continue };
        if root.join(rel).join("Cargo.toml").is_file() {
            packages.extend(metadata(root, *closure, rel)?);
        }
    }
    packages.sort_by(|a, b| a.dir.cmp(&b.dir));
    Ok(packages)
}

/// Read the tree under `root` for `file`'s active row.
pub fn inventory(root: &Path, file: &AllowFile) -> Result<Inventory, AllowError> {
    let mut inv = Inventory {
        packages: packages(root)?,
        ..Inventory::default()
    };
    scan_crate_dirs(root, "", &mut inv.crate_dirs)?;
    files_under(
        &root.join(WORKFLOWS_DIR),
        WORKFLOWS_DIR,
        &mut inv.workflow_files,
    );
    inv.verbs_dir = root.join(VERBS_DIR).is_dir();
    let verbs_path = root.join(VERBS_TOML);
    if verbs_path.is_file() {
        let bytes = fs::read(&verbs_path).map_err(|e| io_error(format!("`{VERBS_TOML}`: {e}")))?;
        inv.verbs = read_verbs(&bytes)?;
    }
    let placement = root.join(PLACEMENT_TOML);
    if placement.is_file() {
        inv.placement =
            Some(fs::read(&placement).map_err(|e| io_error(format!("`{PLACEMENT_TOML}`: {e}")))?);
    }
    if file.active > file.alarm.after {
        inv.head_time = git_times(root, &["log", "-1", "--format=%ct", "HEAD"])?
            .first()
            .copied();
        let dirs: BTreeSet<&str> = inv.packages.iter().map(|p| p.dir.as_str()).collect();
        for dir in dirs {
            let spec = if dir.is_empty() {
                ".".to_owned()
            } else {
                dir.to_owned()
            };
            let times = git_times(root, &["log", "--format=%ct", "HEAD", "--", &spec])?;
            inv.commit_times.insert(dir.to_owned(), times);
        }
    }
    Ok(inv)
}

// ------------------------------------------------------------------------------------------------ evaluation

/// The result of a check: refusals (each a 523 line; any → exit 8) and the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub refusals: Vec<AllowError>,
    pub active: Milestone,
    pub main: Vec<String>,
    pub ingest: Vec<String>,
    pub experimental: Vec<String>,
    pub cap: Option<u16>,
    /// The active crates counted by the alarm (empty when the alarm does not apply).
    pub active_crates: Vec<String>,
    pub warnings: Vec<String>,
}

/// The checked rules (§31.8–§31.10) over an inventory. `approval` reads a repository file's bytes.
pub fn evaluate(
    file: &AllowFile,
    inv: &Inventory,
    approval: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Outcome {
    let mut refusals: Vec<AllowError> = Vec::new();
    let deny = |refusals: &mut Vec<AllowError>, m: String| refusals.push(not_on_allowlist(m));
    let mut seen = BTreeSet::new();
    for r in &file.rows {
        if !seen.insert(r.milestone) {
            deny(
                &mut refusals,
                format!(
                    "two [[allow]] rows for {} (one row per milestone, B3D-WP-00-03 (1))",
                    r.milestone
                ),
            );
        }
    }
    let mut out = Outcome {
        refusals: Vec::new(),
        active: file.active,
        main: Vec::new(),
        ingest: Vec::new(),
        experimental: Vec::new(),
        cap: None,
        active_crates: Vec::new(),
        warnings: Vec::new(),
    };
    let Some(row) = file.row(file.active) else {
        deny(
            &mut refusals,
            format!(
                "active = \"{}\" has no [[allow]] row (B3D-WP-00-03 (1))",
                file.active
            ),
        );
        out.refusals = refusals;
        return out;
    };
    out.cap = row.max_main_crates;

    // Owner ratification of the active row (B3D-WP-00-03 (3)): every row after M0 needs its milestone-close ADR.
    if row.milestone > Milestone::M0 {
        match &row.approval {
            None => deny(
                &mut refusals,
                format!(
                    "active row {} has no approval_path/approval_sha256: the owner-ratified milestone-close ADR unlocks it",
                    row.milestone
                ),
            ),
            Some(a) => {
                if let Some(why) = approval_defect(a, approval) {
                    deny(
                        &mut refusals,
                        format!("active row {} approval `{}`: {why}", row.milestone, a.path),
                    );
                }
            }
        }
    }
    for name in &file.implemented {
        if row.closure_of(name).is_none() {
            deny(
                &mut refusals,
                format!(
                    "`implemented` names `{name}`, which is not on the active {} row (B3D-WP-00-04)",
                    row.milestone
                ),
            );
        }
    }

    // Main-crate cap: slot 12 needs an owner-ratified amendment; a 13th always refuses (OPEN-SCOPE-1).
    let main = row.main_crates();
    if let Some(cap) = row.max_main_crates {
        let cap = usize::from(cap);
        if main.len() > cap {
            deny(
                &mut refusals,
                format!(
                    "{} main crates on the {} row exceed max_main_crates = {cap}: `{}` has no slot",
                    main.len(),
                    row.milestone,
                    main[cap..].join("`, `")
                ),
            );
        } else if main.len() == cap {
            let ok = row.amendments.iter().any(|a| {
                main.contains(&a.krate) && approval_defect(&a.approval, approval).is_none()
            });
            if !ok {
                let why = row.amendments.iter().find_map(|a| {
                    if main.contains(&a.krate) {
                        approval_defect(&a.approval, approval)
                            .map(|w| format!("amendment for `{}`: {w}", a.krate))
                    } else {
                        Some(format!(
                            "amendment names `{}`, which is not a main crate on the row",
                            a.krate
                        ))
                    }
                });
                deny(
                    &mut refusals,
                    format!(
                        "main slot {cap} on the {} row is used without an owner-ratified [[allow.amendment]] (OPEN-SCOPE-1){}",
                        row.milestone,
                        why.map(|w| format!(": {w}")).unwrap_or_default()
                    ),
                );
            }
        }
    }

    // Members, crate directories and bins.
    let bins: BTreeSet<(&str, &str)> = row
        .bins
        .iter()
        .map(|(c, b)| (c.as_str(), b.as_str()))
        .collect();
    for p in &inv.packages {
        if placed(row, p.closure, &p.name, "workspace member", &mut refusals) {
            match row.kinds.get(&p.name) {
                None => deny(
                    &mut refusals,
                    format!("workspace member `{}` has no [allow.kinds] entry", p.name),
                ),
                Some(kind) => {
                    if !p.closure.admits(*kind) {
                        deny(
                            &mut refusals,
                            format!(
                                "workspace member `{}` is {kind}, which the {} closure does not admit",
                                p.name, p.closure
                            ),
                        );
                    } else if (*kind == ArtifactKind::Tooling) != (p.name == "xtask") {
                        deny(
                            &mut refusals,
                            format!(
                                "`{}` is {kind}: Tooling is exactly the package `xtask`",
                                p.name
                            ),
                        );
                    }
                }
            }
        }
        for bin in &p.bins {
            if !bins.contains(&(p.name.as_str(), bin.as_str())) {
                deny(
                    &mut refusals,
                    format!(
                        "bin target `{bin}` of `{}` is not on the {} row's bins",
                        p.name, row.milestone
                    ),
                );
            }
        }
        match p.closure {
            ClosureId::Main => out.main.push(p.name.clone()),
            ClosureId::Ingest => out.ingest.push(p.name.clone()),
            ClosureId::Experimental => out.experimental.push(p.name.clone()),
            _ => {}
        }
    }
    let member_dirs: BTreeSet<&str> = inv.packages.iter().map(|p| p.dir.as_str()).collect();
    for d in &inv.crate_dirs {
        if member_dirs.contains(d.dir.as_str()) {
            continue;
        }
        match &d.name {
            Some(name) => {
                let what = format!("crate directory `{}` package", d.dir);
                if placed(row, d.closure, name, &what, &mut refusals) {
                    deny(
                        &mut refusals,
                        format!(
                            "crate directory `{}` (package `{name}`) is not a member of the {} workspace",
                            d.dir, d.closure
                        ),
                    );
                }
            }
            None => deny(
                &mut refusals,
                format!(
                    "crate directory `{}` has no [package] name the allowlist can check",
                    d.dir
                ),
            ),
        }
    }

    // CI workflows (ADR-SCOPE-05, §31.10).
    for f in &inv.workflow_files {
        deny(
            &mut refusals,
            format!(
                "`{f}`: a .github/workflows file without an OPEN-CI-1 amendment (ADR-SCOPE-05)"
            ),
        );
    }

    // Verb placement (FMT-VERBPLACE-1, B3D-WP-00-05, B3D-WP-11b-30).
    if inv.verbs_dir {
        match &inv.placement {
            None => deny(
                &mut refusals,
                format!("`{VERBS_DIR}/` exists but `{PLACEMENT_TOML}` does not (FMT-VERBPLACE-1)"),
            ),
            Some(bytes) => match read_placement(bytes) {
                Err(e) => refusals.push(e),
                Ok(rows) => {
                    placement_rules(&rows, &inv.verbs, row.verb_milestone_ceiling, &mut refusals)
                }
            },
        }
    }

    // WIP alarm (§31.8, B3D-WP-00-04): warns, exit 0.
    if file.active > file.alarm.after
        && let Some(head) = inv.head_time
    {
        let from = head - i64::from(file.alarm.window_days) * DAY;
        let implemented: BTreeSet<&str> = file.implemented.iter().map(String::as_str).collect();
        for p in &inv.packages {
            let counted = p.closure != ClosureId::Experimental
                && row.closure_of(&p.name).is_some()
                && !implemented.contains(p.name.as_str());
            let touched = inv
                .commit_times
                .get(&p.dir)
                .is_some_and(|ts| ts.iter().any(|t| (from..=head).contains(t)));
            if counted && touched {
                out.active_crates.push(p.name.clone());
            }
        }
        out.active_crates.sort();
        if out.active_crates.len() > usize::from(file.alarm.max_active) {
            out.warnings.push(format!(
                "WIP alarm: {} active crates > {} in the {} days before the checked commit: {}",
                out.active_crates.len(),
                file.alarm.max_active,
                file.alarm.window_days,
                out.active_crates.join(", ")
            ));
        }
    }
    out.main.sort();
    out.ingest.sort();
    out.experimental.sort();
    out.refusals = refusals;
    out
}

/// Whether `name` is listed on `row` under `closure`; refuses otherwise, naming the item.
fn placed(
    row: &MilestoneAllowlist,
    closure: ClosureId,
    name: &str,
    what: &str,
    refusals: &mut Vec<AllowError>,
) -> bool {
    match row.closure_of(name) {
        Some(c) if c == closure => true,
        Some(c) => {
            refusals.push(not_on_allowlist(format!(
                "{what} `{name}` is in the {closure} closure but the {} row lists it for {c}",
                row.milestone
            )));
            false
        }
        None => {
            refusals.push(not_on_allowlist(format!(
                "{what} `{name}` ({closure} closure) is not on the {} row",
                row.milestone
            )));
            false
        }
    }
}

fn approval_defect(a: &Approval, read: &dyn Fn(&str) -> Option<Vec<u8>>) -> Option<String> {
    match read(&a.path) {
        None => Some("the approval file is missing".to_owned()),
        Some(bytes) => {
            let got = sha256::digest(&bytes);
            (got != a.sha256).then(|| {
                format!(
                    "the file's SHA-256 is {}, not the recorded {}",
                    crate::gates::hex(&got),
                    crate::gates::hex(&a.sha256)
                )
            })
        }
    }
}

fn placement_rules(
    rows: &[PlacementRow],
    verbs: &[(String, Milestone)],
    ceiling: Milestone,
    refusals: &mut Vec<AllowError>,
) {
    let mut deny = |m: String| refusals.push(not_on_allowlist(m));
    let registered: BTreeMap<&str, Milestone> =
        verbs.iter().map(|(n, m)| (n.as_str(), *m)).collect();
    let placed: BTreeSet<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    for (name, _) in verbs {
        if !placed.contains(name.as_str()) {
            deny(format!(
                "{PLACEMENT_TOML}: verbs.toml row `{name}` has no placement row (missing)"
            ));
        }
    }
    for r in rows {
        let Some(m) = registered.get(r.name.as_str()) else {
            deny(format!(
                "{PLACEMENT_TOML}: placement row `{}` has no verbs.toml row (extra)",
                r.name
            ));
            continue;
        };
        if *m != r.milestone {
            deny(format!(
                "{PLACEMENT_TOML}: placement row `{}` says {} but verbs.toml says {m} (stale)",
                r.name, r.milestone
            ));
            continue;
        }
        let built: Vec<&str> = r.built.iter().map(String::as_str).collect();
        let ok = if r.milestone > ceiling {
            built == BUILT_LOCKED
        } else if r.milestone == ceiling {
            built == BUILT_FULL || built == BUILT_LOCKED
        } else {
            built == BUILT_FULL
        };
        if !ok {
            let rule = if r.milestone > ceiling {
                "above verb_milestone_ceiling only the locked-name table is built (§31.9)"
            } else if r.milestone == ceiling {
                "at the ceiling a row is built in full, or [\"locked-name\"] while its handler adapter is absent"
            } else {
                "below the ceiling a row is built in full: its handler adapter lands before the next unlock (B3D-WP-11b-30)"
            };
            deny(format!(
                "{PLACEMENT_TOML}: verb `{}` ({}, ceiling {ceiling}) built {built:?}: {rule}",
                r.name, r.milestone
            ));
        }
    }
}

/// Run the check over the tree at `root`.
pub fn check(root: &Path) -> Result<Outcome, AllowError> {
    let path = root.join(ALLOWLIST_TOML);
    let bytes = fs::read(&path).map_err(|e| io_error(format!("`{ALLOWLIST_TOML}`: {e}")))?;
    let file = parse_allowlist(ALLOWLIST_TOML, &bytes)?;
    let inv = inventory(root, &file)?;
    let read = |rel: &str| repo_file(root, rel);
    Ok(evaluate(&file, &inv, &read))
}

/// A repository file's bytes; only plain relative paths (no `..`, no absolute paths).
fn repo_file(root: &Path, rel: &str) -> Option<Vec<u8>> {
    let p = Path::new(rel);
    if p.components()
        .any(|c| !matches!(c, std::path::Component::Normal(_)))
    {
        return None;
    }
    fs::read(root.join(p)).ok()
}

// ------------------------------------------------------------------------------------------------ scope status

/// The data behind `fforest substrate scope status` (§31.9; the verb's handler is WP-09's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeStatus {
    pub milestone: Milestone,
    pub verb_milestone_ceiling: Milestone,
    pub main: Vec<String>,
    pub cap: Option<u16>,
    pub ingest: Vec<String>,
    pub experimental: Vec<String>,
    pub alarm: WipAlarm,
    /// Active crates as the alarm counts them (empty until the alarm applies).
    pub active_crates: Vec<String>,
    /// Lines of Rust per member crate (reported only, ADR-SCOPE-03).
    pub loc: BTreeMap<String, u64>,
    /// The next row and whether its approval file is present with a matching digest.
    pub next_unlock: Option<(Milestone, bool)>,
    /// Gates with a registered run slot at the active milestone (registries/gates.toml).
    pub gates: Vec<String>,
    pub refusals: Vec<String>,
}

fn rust_lines(dir: &Path) -> u64 {
    let Ok(rd) = fs::read_dir(dir) else { return 0 };
    let mut n = 0;
    for e in rd.filter_map(Result::ok) {
        let name = e.file_name().to_string_lossy().into_owned();
        let path = e.path();
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            if !name.starts_with('.') && name != "target" {
                n += rust_lines(&path);
            }
        } else if name.ends_with(".rs") {
            n += fs::read(&path).map_or(0, |b| b.iter().filter(|&&c| c == b'\n').count() as u64);
        }
    }
    n
}

/// `fforest substrate scope status` data for the tree at `root`.
pub fn scope_status(root: &Path) -> Result<ScopeStatus, AllowError> {
    let bytes = fs::read(root.join(ALLOWLIST_TOML))
        .map_err(|e| io_error(format!("`{ALLOWLIST_TOML}`: {e}")))?;
    let file = parse_allowlist(ALLOWLIST_TOML, &bytes)?;
    let inv = inventory(root, &file)?;
    let read = |rel: &str| repo_file(root, rel);
    let outcome = evaluate(&file, &inv, &read);
    let row = file.row(file.active);
    let next = Milestone::ALL.iter().copied().find(|m| *m > file.active);
    let next_unlock = next.and_then(|m| file.row(m)).map(|r| {
        let ratified = r
            .approval
            .as_ref()
            .is_some_and(|a| approval_defect(a, &read).is_none());
        (r.milestone, ratified)
    });
    let gates = fs::read(root.join(crate::gates::GATES_TOML))
        .ok()
        .and_then(|b| crate::gates::parse_gates(crate::gates::GATES_TOML, &b).ok())
        .map(|rows| {
            rows.iter()
                .filter(|g| g.runs.iter().any(|r| r.milestone == file.active))
                .map(|g| g.id.clone())
                .collect()
        })
        .unwrap_or_default();
    Ok(ScopeStatus {
        milestone: file.active,
        verb_milestone_ceiling: row.map_or(file.active, |r| r.verb_milestone_ceiling),
        main: outcome.main,
        cap: outcome.cap,
        ingest: outcome.ingest,
        experimental: outcome.experimental,
        alarm: file.alarm,
        active_crates: outcome.active_crates,
        loc: inv
            .packages
            .iter()
            .map(|p| (p.name.clone(), rust_lines(&root.join(&p.dir))))
            .collect(),
        next_unlock,
        gates,
        refusals: outcome.refusals.iter().map(ToString::to_string).collect(),
    })
}

// ------------------------------------------------------------------------------------------------ GATE-SCOPE-01

/// GATE-SCOPE-01's planted controls (BD-023, §31.10), in record order; each refuses FFOREST-REF-523 with exit 8. The
/// slot-12 and slot-13 fixtures set `active = "M1"` and are not controls of the M0 record.
pub const GATE_CONTROLS: [&str; 5] = [
    "early-carbon",
    "m3-verb-handler",
    "unlisted-bin",
    "github-workflows",
    "early-authd",
];

/// What lies outside a row (INV-SCOPE-1), counted by the rules [`evaluate`] refuses with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Outside {
    /// Workspace members the row does not list in their own closure.
    pub members: usize,
    /// Crate directories that are not workspace members (each refuses, listed or not).
    pub crate_dirs: usize,
    /// Bin targets not on the row's `bins`.
    pub bins: usize,
    /// FMT-VERBPLACE-1 defects once the verbs directory exists: a missing or unreadable manifest counts one, else each
    /// missing, extra, stale or wrongly built row.
    pub verbs: usize,
}

/// Count what lies outside `row` in `inv`.
pub fn outside(row: &MilestoneAllowlist, inv: &Inventory) -> Outside {
    let bins: BTreeSet<(&str, &str)> = row
        .bins
        .iter()
        .map(|(c, b)| (c.as_str(), b.as_str()))
        .collect();
    let member_dirs: BTreeSet<&str> = inv.packages.iter().map(|p| p.dir.as_str()).collect();
    let verbs = if inv.verbs_dir {
        match inv.placement.as_deref().map(read_placement) {
            None | Some(Err(_)) => 1,
            Some(Ok(rows)) => {
                let mut defects = Vec::new();
                placement_rules(&rows, &inv.verbs, row.verb_milestone_ceiling, &mut defects);
                defects.len()
            }
        }
    } else {
        0
    };
    Outside {
        members: inv
            .packages
            .iter()
            .filter(|p| row.closure_of(&p.name) != Some(p.closure))
            .count(),
        crate_dirs: inv
            .crate_dirs
            .iter()
            .filter(|d| !member_dirs.contains(d.dir.as_str()))
            .count(),
        bins: inv
            .packages
            .iter()
            .map(|p| {
                p.bins
                    .iter()
                    .filter(|b| !bins.contains(&(p.name.as_str(), b.as_str())))
                    .count()
            })
            .sum(),
        verbs,
    }
}

/// The repository files GATE-SCOPE-01 reads: the allowlist, the verb registry, each present closure's workspace
/// manifest and the placement manifest when it exists (sorted; the recorder hashes and stores each).
pub fn measure_inputs(root: &Path) -> Vec<String> {
    let mut inputs = vec![ALLOWLIST_TOML.to_owned()];
    for closure in ClosureId::ALL {
        if let Some(rel) = closure.root() {
            let manifest = if rel.is_empty() {
                "Cargo.toml".to_owned()
            } else {
                format!("{rel}/Cargo.toml")
            };
            if root.join(&manifest).is_file() {
                inputs.push(manifest);
            }
        }
    }
    for rel in [VERBS_TOML, PLACEMENT_TOML] {
        if root.join(rel).is_file() {
            inputs.push(rel.to_owned());
        }
    }
    inputs.sort();
    inputs.dedup();
    inputs
}

/// GATE-SCOPE-01's measurement document (BD-023; B3D-WP-00-12 (2)). The tree at `root` is checked against the row of
/// milestone `active`; `results` count the members, crate directories, bins and verb placements outside it (each met
/// at 0), the Main members against `max_main_crates` and the row's kind for `xtask` (met iff Tooling); `thresholds`
/// are `outside_allowlist` 0 and the row's cap. Each of `fixtures` is a control run through `invoke` on a planted
/// scratch copy, expecting 523. `n` 1, `n_eff` null, `synthetic` false.
pub fn gate_measure(
    root: &Path,
    active: &str,
    fixtures: &[&str],
    invoke: &controls::Invoke<'_>,
) -> Result<MeasureDoc, AllowError> {
    let active = Milestone::parse(active)
        .ok_or_else(|| io_error(format!("gate measure: `{active}` is not a milestone")))?;
    let bytes = fs::read(root.join(ALLOWLIST_TOML))
        .map_err(|e| io_error(format!("`{ALLOWLIST_TOML}`: {e}")))?;
    let mut file = parse_allowlist(ALLOWLIST_TOML, &bytes)?;
    file.active = active;
    let row = file.row(active).cloned().ok_or_else(|| {
        not_on_allowlist(format!(
            "active = \"{active}\" has no [[allow]] row (B3D-WP-00-03 (1))"
        ))
    })?;
    let inv = inventory(root, &file)?;
    let read = |rel: &str| repo_file(root, rel);
    let outcome = evaluate(&file, &inv, &read);
    let out = outside(&row, &inv);
    let main = outcome.main.len();
    let xtask_kind = inv
        .packages
        .iter()
        .any(|p| p.name == "xtask" && p.closure == ClosureId::Main)
        .then(|| row.kinds.get("xtask"))
        .flatten();
    let count = |name: &str, n: usize| (name.to_owned(), n.to_string(), n == 0);
    let specs: Vec<(&str, u16)> = fixtures.iter().map(|f| (*f, REFUSAL_CODE)).collect();
    let controls = controls::run(root, "check-allowlist", &specs, invoke).map_err(io_error)?;
    Ok(MeasureDoc {
        inputs: measure_inputs(root),
        thresholds: vec![
            ("outside_allowlist".to_owned(), "0".to_owned()),
            (
                "max_main_crates".to_owned(),
                row.max_main_crates
                    .map_or_else(|| "none".to_owned(), |c| c.to_string()),
            ),
        ],
        results: vec![
            count("members_outside", out.members),
            count("crate_dirs_outside", out.crate_dirs),
            count("bins_outside", out.bins),
            count("verbs_outside", out.verbs),
            (
                "main_crates".to_owned(),
                main.to_string(),
                row.max_main_crates.is_none_or(|c| main <= usize::from(c)),
            ),
            (
                "xtask_kind".to_owned(),
                xtask_kind.map_or_else(|| "absent".to_owned(), |k| k.name().to_owned()),
                xtask_kind == Some(&ArtifactKind::Tooling),
            ),
        ],
        controls,
        n: 1,
        n_eff: None,
        synthetic: false,
        ..MeasureDoc::default()
    })
}

/// Under `xtask gate record`: measure the tree (controls run as child processes of this executable) and write the
/// document to `path`; returns the summary line.
fn measure_command(root: &Path, active: Milestone, path: &Path) -> Result<String, AllowError> {
    let exe = std::env::current_exe()
        .map_err(|e| io_error(format!("gate measure: the running xtask: {e}")))?;
    let invoke = controls::spawn(&exe, "check-allowlist");
    let doc = gate_measure(root, active.name(), &GATE_CONTROLS, &invoke)?;
    controls::write(path, &doc).map_err(io_error)?;
    Ok(controls::summary("check-allowlist", &doc))
}

// ------------------------------------------------------------------------------------------------ CLI

/// What `check-allowlist` prints for a check result: (exit, stdout, stderr). Controls run in-process through it in
/// unit tests; the binary prints it unchanged.
pub fn report(result: &Result<Outcome, AllowError>) -> (u8, String, String) {
    let (mut out, mut err) = (String::new(), String::new());
    let code = match result {
        Err(e) => {
            let _ = writeln!(err, "{e}");
            e.exit()
        }
        Ok(o) => {
            for w in &o.warnings {
                let _ = writeln!(err, "check-allowlist: warning: {w}");
            }
            if o.refusals.is_empty() {
                let _ = writeln!(
                    out,
                    "check-allowlist: ok: active {}, {} main crates (cap {}), {} ingest crates, {} experimental",
                    o.active,
                    o.main.len(),
                    o.cap.map_or_else(|| "none".to_owned(), |c| c.to_string()),
                    o.ingest.len(),
                    o.experimental.len()
                );
                let _ = writeln!(out, "main: {}", o.main.join(", "));
                let _ = writeln!(out, "ingest: {}", o.ingest.join(", "));
                0
            } else {
                for r in &o.refusals {
                    let _ = writeln!(err, "{r}");
                }
                EXIT_CODE
            }
        }
    };
    (code, out, err)
}

/// `xtask check-allowlist [--root DIR]`: 0 clean (warnings allowed), 8 on any 523 or 527, 5 on an unreadable input
/// or failed tool, 2 usage. With `FFOREST_GATE_MEASURE` set (under `xtask gate record`, BD-023) it also writes
/// GATE-SCOPE-01's measurement document for the file's `active` row, adding one summary line to stderr; an input it
/// cannot read leaves no document (the recorder then refuses 240).
pub fn check_command(args: &[String]) -> u8 {
    let root = match args {
        [] => PathBuf::from("."),
        [flag, dir] if flag == "--root" => PathBuf::from(dir),
        _ => {
            eprintln!("usage: xtask check-allowlist [--root DIR]");
            return 2;
        }
    };
    let result = check(&root);
    let (code, out, err) = report(&result);
    print!("{out}");
    eprint!("{err}");
    match (std::env::var_os(gates::MEASURE_ENV), &result) {
        (Some(path), Ok(o)) => match measure_command(&root, o.active, Path::new(&path)) {
            Ok(line) => {
                eprintln!("{line}");
                code
            }
            Err(e) => {
                eprintln!("{e}");
                if code == 0 { e.exit() } else { code }
            }
        },
        _ => code,
    }
}

#[cfg(test)]
mod tests;
