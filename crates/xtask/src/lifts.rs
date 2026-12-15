//! FMT-LIFT-1 lift and analogue rows (`registries/lifts.toml`) and `xtask check-lifts` (BD-017; §31.7, ADR-LIFT-01…03,
//! INV-SCOPE-3; LEAD DECISIONS B3D-WP-00-06, B3D-WP-00-11, B3D-WP-00-19, B3D-WP-14-01, B3D-WP-14-07).
//!
//! A `[[lift]]` row pins each origin file by full blob id at a full FrankenSim commit and names its target module,
//! its declared transform (`edits`: SHA-256 names of unified diffs under `registries/lift_patches/`), the origin line
//! ranges it omits and its golden test. An `[[analogue]]` row records a pattern copied without code.
//!
//! For each lift, check-lifts reads the origin blobs with `git cat-file` (from the bare mirror
//! `target/xtask/origins/<repo>.git`, filled from the FF-SIM-00 row's Retrieval, or from `--origin <clone>` when the
//! pin cannot be verified), applies the patches in order with zero fuzz and zero offset, and compares the result
//! byte for byte with the target file. It rebuilds the four-line provenance header from the row, then runs the
//! golden with `cargo test -p <crate> --locked -- --exact <golden>`, which must run exactly one test and pass. Any
//! difference refuses FFOREST-REF-519 LiftDrift (exit 8). A lift whose pin is P-10 Unverified, or whose origin repo
//! has no FMT-STACK-1 row yet, is `candidate`: it may be replayed from `--origin`, but it never passes (529 is
//! check-pins'). A row whose unlock milestone is active must be cited by its target's CONTRACT.md (525).
//!
//! Registry defects refuse 519 (529 for an abbreviated or non-hex git id, P-10). Mirrors are filled, never deleted.
//!
//! `--lift <id>` (repeatable) checks only the named rows (a planted control isolates its row with it).
//!
//! With `FFOREST_GATE_MEASURE` set (under `xtask gate record`), the check also writes GATE-LIFT-01's measurement
//! document (BD-446, [`gate_measure`]): for every lift unlocked at the allowlist's active milestone, one result per
//! §31.7 check (pin, origin blob ids, patch names, zero-fuzz replay, header, excluded lines, golden, golden case count
//! against its registered denominator, origin generator, and the B3D-WP-14-03/-05 supporting tests), the files those
//! checks read as inputs, and the planted controls in [`GATE_CONTROLS`]. A measured lift whose pin is not retrievable
//! (P-10 Unverified, or no FMT-STACK-1 row) is refused 529 there: the record is Fail (B3D-WP-02a-28).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::allowlist::{self, ClosureId};
use crate::contracts::{Citation, CitationSource};
use crate::gates::{self, MeasureDoc, Milestone, controls};
use crate::pins::{self, Check, Git};
use crate::stack::{self, FoundationRow, GitObjectId, GitPin, Retrieval};
use crate::toml::{self, Table, Value};
use crate::{blake3, p8, planted, sha256};

pub const REGISTRY: &str = "registries/lifts.toml";
pub const PATCHES: &str = "registries/lift_patches";
pub const ORIGINS: &str = "target/xtask/origins";
/// ADR-LIFT-01: the origin is always FrankenSim, never a downstream copy.
pub const ORIGIN_REPO: &str = "frankensim";
pub const LIFT_DRIFT: u16 = 519;
pub const CONTRACT_INCOMPLETE: u16 = 525;
pub const UNRETRIEVABLE: u16 = 529;
pub const EXIT_CODE: u8 = 8;
pub const GOLDEN_DEADLINE: Duration = Duration::from_secs(900);
/// A lift's frozen golden corpus, under its target crate: `<crate>/tests/golden/lift/<lift id>/` holds inputs.json,
/// origin.json and generator.json (B3D-WP-14-04, B3D-WP-14-60).
pub const GOLDEN_DIR: &str = "tests/golden/lift";
/// generator.json's keys, exactly (B3D-WP-14-60).
pub const GENERATOR_KEYS: [&str; 4] = ["archive_tree", "argv", "stdout_blake3", "toolchain"];

/// The FMT-LIFT-1 example row (§31.7 schema, B3D-WP-14-01 repository-root path). Its blob id is illustrative.
pub const EXAMPLE: &str = r#"[[lift]]
id = "L-04"
origin = "frankensim"
rev = "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87"
target = "fforest-verify::monitors::eproc"
golden = "monitors::eproc::tests::golden_l04"
unlock = "M0"
[[lift.file]]
path = "crates/fs-eproc/src/lib.rs"
blob = "0000000000000000000000000000000000000000"
edits = ["0000000000000000000000000000000000000000000000000000000000000000"]
excluded_ranges = ["506–842"]
"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub code: u16,
    pub at: String,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self.code {
            LIFT_DRIFT => "LiftDrift",
            CONTRACT_INCOMPLETE => "ContractIncomplete",
            UNRETRIEVABLE => "PinUnretrievable",
            _ => "RegistryViolation",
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

// ------------------------------------------------------------------------------------------------ rows

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiftFile {
    /// Repository-root origin path at `rev` (`crates/…`, B3D-WP-14-01).
    pub path: String,
    pub blob: GitObjectId,
    /// Lowercase SHA-256 hex names of `registries/lift_patches/<hex>.patch`, applied in order.
    pub edits: Vec<String>,
    /// Omitted origin line ranges, inclusive and 1-based, ascending and disjoint.
    pub excluded_ranges: Vec<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiftRow {
    pub id: String,
    pub origin: String,
    pub rev: GitObjectId,
    /// `crate::module`.
    pub target: String,
    pub golden: String,
    pub unlock: Milestone,
    pub files: Vec<LiftFile>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalogueRow {
    pub id: String,
    pub origin: String,
    pub pattern: String,
    /// `crate::module`, a bare crate, or `none` while unbuilt.
    pub target: String,
    pub reason: String,
    /// `None` is `"none"`: not built yet.
    pub unlock: Option<Milestone>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiftRegistry {
    pub lifts: Vec<LiftRow>,
    pub analogues: Vec<AnalogueRow>,
}

/// Every `[[lift]]` and `[[analogue]]` id (the check-contracts hook, B3D-WP-00-06).
pub fn ids(registry: &LiftRegistry) -> BTreeSet<String> {
    registry
        .lifts
        .iter()
        .map(|l| l.id.clone())
        .chain(registry.analogues.iter().map(|a| a.id.clone()))
        .collect()
}

fn id_form(s: &str, prefix: u8) -> bool {
    let b = s.as_bytes();
    b.len() == 4 && b[0] == prefix && b[1] == b'-' && b[2].is_ascii_digit() && b[3].is_ascii_digit()
}

fn lower_hex(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn hex_bytes(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .filter_map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok())
        .collect()
}

/// A full git object id (P-10): 40 or 64 lowercase hex. Anything else is 529.
pub fn full_id(s: &str) -> Result<GitObjectId, String> {
    if !lower_hex(s) {
        return Err(format!(
            "{s:?} is not a full lowercase 40- or 64-hex git id: a tag or branch name is not a pin (P-10)"
        ));
    }
    match s.len() {
        40 => Ok(GitObjectId::Sha1(
            hex_bytes(s).try_into().unwrap_or([0; 20]),
        )),
        64 => Ok(GitObjectId::Sha256(
            hex_bytes(s).try_into().unwrap_or([0; 32]),
        )),
        n if n < 40 => Err(format!(
            "{s:?} is abbreviated: a git pin is a full object id (P-10)"
        )),
        _ => Err(format!("{s:?} is not a 40- or 64-hex git id (P-10)")),
    }
}

/// `"a–b"` (an en dash), 1 ≤ a ≤ b.
pub fn parse_range(s: &str) -> Option<(u32, u32)> {
    let (a, b) = s.split_once('–')?;
    let (a, b) = (a.parse::<u32>().ok()?, b.parse::<u32>().ok()?);
    (a >= 1 && a <= b).then_some((a, b))
}

pub fn range_text(r: (u32, u32)) -> String {
    format!("{}–{}", r.0, r.1)
}

fn crate_name_ok(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn module_ok(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// `crate::module[::…]`, or (when `bare_ok`) a bare crate.
fn target_ok(t: &str, bare_ok: bool) -> bool {
    let mut seg = t.split("::");
    let krate = seg.next().unwrap_or("");
    let modules: Vec<&str> = seg.collect();
    crate_name_ok(krate) && (bare_ok || !modules.is_empty()) && modules.iter().all(|m| module_ok(m))
}

/// The value of a string field, or a finding.
fn string_field(t: &Table, key: &str, at: &str, out: &mut Vec<Finding>) -> String {
    match t.get(key) {
        Some(Value::Str(s)) => s.clone(),
        Some(_) => {
            out.push(finding(LIFT_DRIFT, at, format!("`{key}` must be a string")));
            String::new()
        }
        None => {
            out.push(finding(LIFT_DRIFT, at, format!("missing `{key}`")));
            String::new()
        }
    }
}

fn strings_field(t: &Table, key: &str, at: &str, out: &mut Vec<Finding>) -> Vec<String> {
    match t.get(key) {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|v| match v {
                Value::Str(s) => Some(s.clone()),
                _ => {
                    out.push(finding(
                        LIFT_DRIFT,
                        at,
                        format!("`{key}` must be an array of strings"),
                    ));
                    None
                }
            })
            .collect(),
        Some(_) => {
            out.push(finding(
                LIFT_DRIFT,
                at,
                format!("`{key}` must be an array of strings"),
            ));
            Vec::new()
        }
        None => {
            out.push(finding(LIFT_DRIFT, at, format!("missing `{key}`")));
            Vec::new()
        }
    }
}

fn tables<'t>(v: &'t Value, key: &str, at: &str, out: &mut Vec<Finding>) -> Vec<&'t Table> {
    match v {
        Value::Array(items) => items
            .iter()
            .filter_map(|i| match i {
                Value::Table(t) => Some(t),
                _ => None,
            })
            .collect(),
        _ => {
            out.push(finding(
                LIFT_DRIFT,
                at,
                format!("`{key}` must be an array of tables (`[[{key}]]`)"),
            ));
            Vec::new()
        }
    }
}

fn unknown_keys(t: &Table, allowed: &[&str], at: &str, out: &mut Vec<Finding>) {
    for (k, _) in &t.entries {
        if !allowed.contains(&k.as_str()) {
            out.push(finding(
                LIFT_DRIFT,
                at,
                format!("unknown field `{k}` (FMT-LIFT-1, §31.7)"),
            ));
        }
    }
}

fn git_field(t: &Table, key: &str, at: &str, out: &mut Vec<Finding>) -> Option<GitObjectId> {
    let s = string_field(t, key, at, out);
    if s.is_empty() && t.get(key).is_none() {
        return None;
    }
    full_id(&s)
        .map_err(|m| out.push(finding(UNRETRIEVABLE, at, format!("`{key}` {m}"))))
        .ok()
}

fn decode_file(t: &Table, at: &str, rev: Option<&GitObjectId>, out: &mut Vec<Finding>) -> LiftFile {
    unknown_keys(t, &["path", "blob", "edits", "excluded_ranges"], at, out);
    let path = string_field(t, "path", at, out);
    let at = format!("{at} `{path}`");
    if path.starts_with('/') || path.split('/').any(|s| s == ".." || s.is_empty()) {
        out.push(finding(
            LIFT_DRIFT,
            &at,
            "`path` must be a repository-root relative path at rev (B3D-WP-14-01)",
        ));
    }
    let blob = git_field(t, "blob", &at, out);
    if let (Some(b), Some(r)) = (&blob, rev)
        && matches!(b, GitObjectId::Sha1(_)) != matches!(r, GitObjectId::Sha1(_))
    {
        out.push(finding(
            UNRETRIEVABLE,
            &at,
            "`blob` and `rev` use different hash algorithms",
        ));
    }
    let edits = strings_field(t, "edits", &at, out);
    if edits.is_empty() && t.get("edits").is_some() {
        out.push(finding(
            LIFT_DRIFT,
            &at,
            "`edits` is empty: the first patch writes the four-line provenance header",
        ));
    }
    for e in &edits {
        if e.len() != 64 || !lower_hex(e) {
            out.push(finding(
                LIFT_DRIFT,
                &at,
                format!("edit {e:?} is not the lowercase SHA-256 hex name of a patch file"),
            ));
        }
    }
    let mut ranges = Vec::new();
    for r in strings_field(t, "excluded_ranges", &at, out) {
        match parse_range(&r) {
            Some(x) => ranges.push(x),
            None => out.push(finding(
                LIFT_DRIFT,
                &at,
                format!("excluded range {r:?} is not \"a–b\" with 1 ≤ a ≤ b"),
            )),
        }
    }
    for w in ranges.windows(2) {
        if w[1].0 <= w[0].1 {
            out.push(finding(
                LIFT_DRIFT,
                &at,
                format!(
                    "excluded ranges {} and {} overlap or are out of order",
                    range_text(w[0]),
                    range_text(w[1])
                ),
            ));
        }
    }
    LiftFile {
        path,
        blob: blob.unwrap_or(GitObjectId::Sha1([0; 20])),
        edits,
        excluded_ranges: ranges,
    }
}

fn decode_lift(t: &Table, i: usize, out: &mut Vec<Finding>) -> LiftRow {
    let id = match t.get("id") {
        Some(Value::Str(s)) => s.clone(),
        _ => format!("#{}", i + 1),
    };
    let at = format!("{REGISTRY} [[lift]] {id}");
    unknown_keys(
        t,
        &["id", "origin", "rev", "target", "golden", "unlock", "file"],
        &at,
        out,
    );
    if !id_form(&id, b'L') {
        out.push(finding(LIFT_DRIFT, &at, "`id` must be `L-nn`"));
    }
    let origin = string_field(t, "origin", &at, out);
    if origin != ORIGIN_REPO {
        out.push(finding(
            LIFT_DRIFT,
            &at,
            format!("`origin` is {origin:?}: lifts come from `{ORIGIN_REPO}` only (ADR-LIFT-01)"),
        ));
    }
    let rev = git_field(t, "rev", &at, out);
    let target = string_field(t, "target", &at, out);
    if !target_ok(&target, false) {
        out.push(finding(
            LIFT_DRIFT,
            &at,
            format!("`target` {target:?} is not a `crate::module` path"),
        ));
    }
    let golden = string_field(t, "golden", &at, out);
    if golden.is_empty() || golden.contains(char::is_whitespace) {
        out.push(finding(
            LIFT_DRIFT,
            &at,
            "`golden` must name one test of the target crate",
        ));
    }
    let unlock_s = string_field(t, "unlock", &at, out);
    let unlock = Milestone::parse(&unlock_s).unwrap_or_else(|| {
        out.push(finding(
            LIFT_DRIFT,
            &at,
            format!("`unlock` {unlock_s:?} is not M0…M4"),
        ));
        Milestone::M0
    });
    let mut files = Vec::new();
    match t.get("file") {
        Some(v) => {
            for f in tables(v, "lift.file", &at, out) {
                files.push(decode_file(
                    f,
                    &format!("{at} [[lift.file]]"),
                    rev.as_ref(),
                    out,
                ));
            }
        }
        None => out.push(finding(
            LIFT_DRIFT,
            &at,
            "no `[[lift.file]]`: one row per origin file",
        )),
    }
    let mut seen = BTreeSet::new();
    for f in &files {
        if !seen.insert(f.path.clone()) {
            out.push(finding(
                LIFT_DRIFT,
                &at,
                format!("origin file `{}` has two `[[lift.file]]` rows", f.path),
            ));
        }
    }
    LiftRow {
        id,
        origin,
        rev: rev.unwrap_or(GitObjectId::Sha1([0; 20])),
        target,
        golden,
        unlock,
        files,
    }
}

fn decode_analogue(t: &Table, i: usize, out: &mut Vec<Finding>) -> AnalogueRow {
    let id = match t.get("id") {
        Some(Value::Str(s)) => s.clone(),
        _ => format!("#{}", i + 1),
    };
    let at = format!("{REGISTRY} [[analogue]] {id}");
    unknown_keys(
        t,
        &["id", "origin", "pattern", "target", "reason", "unlock"],
        &at,
        out,
    );
    if !id_form(&id, b'A') {
        out.push(finding(LIFT_DRIFT, &at, "`id` must be `A-nn`"));
    }
    let origin = string_field(t, "origin", &at, out);
    if origin != ORIGIN_REPO {
        out.push(finding(
            LIFT_DRIFT,
            &at,
            format!("`origin` is {origin:?}: analogues copy `{ORIGIN_REPO}` patterns"),
        ));
    }
    let pattern = string_field(t, "pattern", &at, out);
    let target = string_field(t, "target", &at, out);
    let reason = string_field(t, "reason", &at, out);
    for (k, v) in [("pattern", &pattern), ("reason", &reason)] {
        if v.trim().is_empty() && t.get(k).is_some() {
            out.push(finding(LIFT_DRIFT, &at, format!("`{k}` is empty")));
        }
    }
    let unlock_s = string_field(t, "unlock", &at, out);
    let unlock = if unlock_s == "none" {
        None
    } else {
        match Milestone::parse(&unlock_s) {
            Some(m) => Some(m),
            None => {
                out.push(finding(
                    LIFT_DRIFT,
                    &at,
                    format!("`unlock` {unlock_s:?} is not M0…M4 or \"none\""),
                ));
                None
            }
        }
    };
    match (unlock, target.as_str()) {
        (None, "none") => {}
        (None, t) if unlock_s == "none" => out.push(finding(
            LIFT_DRIFT,
            &at,
            format!("`target` is {t:?} but `unlock` is \"none\": an unbuilt target is \"none\""),
        )),
        (Some(_), "none") => out.push(finding(
            LIFT_DRIFT,
            &at,
            "`target` is \"none\" but `unlock` names a milestone",
        )),
        (_, t) if !target_ok(t, true) => out.push(finding(
            LIFT_DRIFT,
            &at,
            format!("`target` {t:?} is not a crate or `crate::module` path"),
        )),
        _ => {}
    }
    AnalogueRow {
        id,
        origin,
        pattern,
        target,
        reason,
        unlock,
    }
}

/// Decode FMT-LIFT-1, collecting every defect.
pub fn decode(doc: &toml::Document) -> Result<LiftRegistry, Vec<Finding>> {
    let mut out = Vec::new();
    let mut reg = LiftRegistry::default();
    for (k, v) in &doc.root.entries {
        match k.as_str() {
            "lift" => {
                for (i, t) in tables(v, "lift", REGISTRY, &mut out)
                    .into_iter()
                    .enumerate()
                {
                    reg.lifts.push(decode_lift(t, i, &mut out));
                }
            }
            "analogue" => {
                for (i, t) in tables(v, "analogue", REGISTRY, &mut out)
                    .into_iter()
                    .enumerate()
                {
                    reg.analogues.push(decode_analogue(t, i, &mut out));
                }
            }
            other => out.push(finding(
                LIFT_DRIFT,
                REGISTRY,
                format!("unknown top-level key `{other}`"),
            )),
        }
    }
    let mut seen = BTreeSet::new();
    for id in reg
        .lifts
        .iter()
        .map(|l| &l.id)
        .chain(reg.analogues.iter().map(|a| &a.id))
    {
        if !seen.insert(id.clone()) {
            out.push(finding(
                LIFT_DRIFT,
                REGISTRY,
                format!("duplicate id `{id}`"),
            ));
        }
    }
    if out.is_empty() { Ok(reg) } else { Err(out) }
}

pub fn parse(bytes: &[u8]) -> Result<LiftRegistry, Vec<Finding>> {
    let doc =
        toml::parse(REGISTRY, bytes).map_err(|v| vec![finding(v.code, REGISTRY, v.to_string())])?;
    decode(&doc)
}

fn s(x: &str) -> Value {
    Value::Str(x.to_owned())
}

fn table(entries: Vec<(&str, Value)>) -> Value {
    Value::Table(Table {
        entries: entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
    })
}

/// The registry as a FMT-LIFT-1 document (`toml::to_canonical` writes it).
pub fn encode(reg: &LiftRegistry) -> toml::Document {
    let mut root = Table::default();
    if !reg.lifts.is_empty() {
        let rows = reg
            .lifts
            .iter()
            .map(|l| {
                let files = l
                    .files
                    .iter()
                    .map(|f| {
                        table(vec![
                            ("path", s(&f.path)),
                            ("blob", s(&pins::hex_id(&f.blob))),
                            (
                                "edits",
                                Value::Array(f.edits.iter().map(|e| s(e)).collect()),
                            ),
                            (
                                "excluded_ranges",
                                Value::Array(
                                    f.excluded_ranges
                                        .iter()
                                        .map(|r| s(&range_text(*r)))
                                        .collect(),
                                ),
                            ),
                        ])
                    })
                    .collect();
                table(vec![
                    ("id", s(&l.id)),
                    ("origin", s(&l.origin)),
                    ("rev", s(&pins::hex_id(&l.rev))),
                    ("target", s(&l.target)),
                    ("golden", s(&l.golden)),
                    ("unlock", s(l.unlock.name())),
                    ("file", Value::Array(files)),
                ])
            })
            .collect();
        root.entries.push(("lift".to_owned(), Value::Array(rows)));
    }
    if !reg.analogues.is_empty() {
        let rows = reg
            .analogues
            .iter()
            .map(|a| {
                table(vec![
                    ("id", s(&a.id)),
                    ("origin", s(&a.origin)),
                    ("pattern", s(&a.pattern)),
                    ("target", s(&a.target)),
                    ("reason", s(&a.reason)),
                    ("unlock", s(a.unlock.map_or("none", Milestone::name))),
                ])
            })
            .collect();
        root.entries
            .push(("analogue".to_owned(), Value::Array(rows)));
    }
    toml::Document { root }
}

// ------------------------------------------------------------------------------------------------ citations

/// `L-nn` / `A-nn` tokens of a text with their 1-based lines (not inside a longer word or hyphenated id).
pub fn tokens(text: &str) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let b = line.as_bytes();
        for i in 0..b.len().saturating_sub(3) {
            let head = b[i] == b'L' || b[i] == b'A';
            let left = i == 0
                || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b'-');
            let right = i + 4 == b.len() || !(b[i + 4].is_ascii_alphanumeric() || b[i + 4] == b'_');
            if head
                && left
                && right
                && b[i + 1] == b'-'
                && b[i + 2].is_ascii_digit()
                && b[i + 3].is_ascii_digit()
            {
                out.push((
                    u32::try_from(n + 1).unwrap_or(u32::MAX),
                    line[i..i + 4].to_owned(),
                ));
            }
        }
    }
    out
}

/// The check-contracts citation source for lift and analogue ids (B3D-WP-00-06).
pub struct LiftIds {
    pub ids: BTreeSet<String>,
}

impl CitationSource for LiftIds {
    fn kind(&self) -> &'static str {
        "lift"
    }

    fn citations(&self, text: &str) -> Vec<Citation> {
        tokens(text)
            .into_iter()
            .map(|(line, token)| Citation {
                kind: "lift",
                token,
                line,
            })
            .collect()
    }

    fn resolves(&self, c: &Citation) -> bool {
        self.ids.contains(&c.token)
    }
}

/// The repository-relative directory of `krate` and of its workspace (the closure root holding `crates/<krate>/Cargo.toml`).
pub fn crate_location(root: &Path, krate: &str) -> Option<(String, String)> {
    ClosureId::ALL.iter().find_map(|c| {
        let r = c.root()?;
        let dir = c.crate_dir(krate)?;
        root.join(&dir)
            .join("Cargo.toml")
            .is_file()
            .then(|| (dir, r.to_owned()))
    })
}

/// The CONTRACT.md that governs `target`: the module's own when it has one, else the crate root's.
pub fn target_contract(root: &Path, target: &str) -> Option<String> {
    let mut seg = target.split("::");
    let (dir, _) = crate_location(root, seg.next()?)?;
    if let Some(m) = seg.next() {
        let p = format!("{dir}/src/{m}/CONTRACT.md");
        if root.join(&p).is_file() {
            return Some(p);
        }
    }
    Some(format!("{dir}/CONTRACT.md"))
}

/// 525 for each row whose unlock milestone is active (≤ `active`) and whose target's CONTRACT.md does not cite it.
pub fn judge_citations(
    root: &Path,
    reg: &LiftRegistry,
    active: Milestone,
) -> (Vec<Finding>, Vec<String>) {
    let mut out = Vec::new();
    let mut notes = Vec::new();
    let rows = reg
        .lifts
        .iter()
        .map(|l| ("lift", &l.id, &l.target, Some(l.unlock)))
        .chain(
            reg.analogues
                .iter()
                .map(|a| ("analogue", &a.id, &a.target, a.unlock)),
        );
    for (kind, id, target, unlock) in rows {
        let Some(m) = unlock else {
            notes.push(format!("{kind} {id} {target} unlock none: not built"));
            continue;
        };
        if m > active {
            notes.push(format!(
                "{kind} {id} {target} unlock {m}: not yet unlocked (active {active})"
            ));
            continue;
        }
        let at = format!("{REGISTRY} {id} ({kind}, unlock {m}, active {active})");
        let Some(contract) = target_contract(root, target) else {
            out.push(finding(
                CONTRACT_INCOMPLETE,
                at,
                format!("target `{target}` names no crate in the tree"),
            ));
            continue;
        };
        match fs::read_to_string(root.join(&contract)) {
            Ok(text) if tokens(&text).iter().any(|(_, t)| t == id) => {
                notes.push(format!(
                    "{kind} {id} {target} unlock {m}: cited in {contract}"
                ));
            }
            Ok(_) => out.push(finding(
                CONTRACT_INCOMPLETE,
                at,
                format!("{contract} does not cite {id}"),
            )),
            Err(e) => out.push(finding(CONTRACT_INCOMPLETE, at, format!("{contract}: {e}"))),
        }
    }
    (out, notes)
}

// ------------------------------------------------------------------------------------------------ patches

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub old_start: usize,
    pub old_len: usize,
    pub new_start: usize,
    pub new_len: usize,
    /// `(b' ' | b'-' | b'+', line bytes with their newline unless the file ends without one)`.
    pub lines: Vec<(u8, Vec<u8>)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patch {
    pub old_path: String,
    pub new_path: String,
    pub hunks: Vec<Hunk>,
}

fn header_path(line: &[u8], marker: &str, prefix: &str) -> Option<String> {
    let text = std::str::from_utf8(line)
        .ok()?
        .trim_end_matches(['\n', '\r']);
    let rest = text.strip_prefix(marker)?;
    let rest = rest.split('\t').next().unwrap_or(rest);
    Some(rest.strip_prefix(prefix).unwrap_or(rest).to_owned())
}

fn range_of(s: &str) -> Option<(usize, usize)> {
    match s.split_once(',') {
        Some((a, b)) => Some((a.parse().ok()?, b.parse().ok()?)),
        None => Some((s.parse().ok()?, 1)),
    }
}

/// One file's unified diff: `--- a/<old>`, `+++ b/<new>`, then hunks whose line counts must match their headers.
pub fn parse_patch(bytes: &[u8]) -> Result<Patch, String> {
    let lines: Vec<&[u8]> = bytes.split_inclusive(|&b| b == b'\n').collect();
    let mut i = 0;
    while i < lines.len() && !lines[i].starts_with(b"--- ") {
        i += 1;
    }
    let old_path = lines
        .get(i)
        .and_then(|l| header_path(l, "--- ", "a/"))
        .ok_or("no `--- a/<path>` line")?;
    let new_path = lines
        .get(i + 1)
        .and_then(|l| header_path(l, "+++ ", "b/"))
        .ok_or("no `+++ b/<path>` line after `---`")?;
    i += 2;
    let mut hunks = Vec::new();
    while i < lines.len() {
        let line = std::str::from_utf8(lines[i])
            .map_err(|_| format!("line {}: not UTF-8 hunk header", i + 1))?;
        if line.starts_with("--- ") || line.starts_with("diff ") {
            return Err(format!("line {}: a patch file names one file only", i + 1));
        }
        let header = line
            .strip_prefix("@@ -")
            .and_then(|r| r.split_once(" @@"))
            .map(|(r, _)| r);
        let Some((old, new)) = header.and_then(|h| h.split_once(" +")) else {
            return Err(format!(
                "line {}: expected a hunk header `@@ -a,b +c,d @@`",
                i + 1
            ));
        };
        let ((old_start, old_len), (new_start, new_len)) = range_of(old)
            .zip(range_of(new))
            .ok_or_else(|| format!("line {}: bad hunk header {line:?}", i + 1))?;
        i += 1;
        let (mut o, mut n) = (0, 0);
        let mut body: Vec<(u8, Vec<u8>)> = Vec::new();
        while o < old_len || n < new_len {
            let Some(l) = lines.get(i) else {
                return Err(format!("hunk @@ -{old_start},{old_len} @@ ends early"));
            };
            let (tag, rest) = match l.first() {
                Some(b'\n') => (b' ', &b"\n"[..]),
                Some(&t @ (b' ' | b'-' | b'+')) => (t, &l[1..]),
                _ => return Err(format!("line {}: not a hunk line", i + 1)),
            };
            match tag {
                b' ' => {
                    o += 1;
                    n += 1;
                }
                b'-' => o += 1,
                _ => n += 1,
            }
            body.push((tag, rest.to_vec()));
            i += 1;
            if lines.get(i).is_some_and(|l| l.starts_with(b"\\ ")) {
                if let Some(last) = body.last_mut()
                    && last.1.last() == Some(&b'\n')
                {
                    last.1.pop();
                }
                i += 1;
            }
        }
        if o != old_len || n != new_len {
            return Err(format!(
                "hunk @@ -{old_start},{old_len} +{new_start},{new_len} @@: its lines do not match the counts"
            ));
        }
        hunks.push(Hunk {
            old_start,
            old_len,
            new_start,
            new_len,
            lines: body,
        });
    }
    Ok(Patch {
        old_path,
        new_path,
        hunks,
    })
}

/// A line of the file being built and the origin line it came from (`None`: added by a patch).
pub type Line = (Vec<u8>, Option<u32>);

pub fn origin_lines(bytes: &[u8]) -> Vec<Line> {
    bytes
        .split_inclusive(|&b| b == b'\n')
        .enumerate()
        .map(|(i, l)| (l.to_vec(), Some(u32::try_from(i + 1).unwrap_or(u32::MAX))))
        .collect()
}

/// Apply `p` with zero fuzz and zero offset: each hunk at exactly its stated line, every context and removed line equal.
pub fn apply(src: &[Line], p: &Patch) -> Result<Vec<Line>, String> {
    let mut out: Vec<Line> = Vec::new();
    let mut cursor = 0usize;
    let mut delta: i64 = 0;
    for h in &p.hunks {
        let tag = format!(
            "hunk @@ -{},{} +{},{} @@",
            h.old_start, h.old_len, h.new_start, h.new_len
        );
        let start = if h.old_len == 0 {
            h.old_start
        } else {
            h.old_start.checked_sub(1).ok_or(format!("{tag}: line 0"))?
        };
        if start < cursor || start > src.len() {
            return Err(format!(
                "{tag}: out of order, overlapping, or past the end of the file"
            ));
        }
        let new_first = if h.new_len == 0 {
            h.new_start as i64
        } else {
            h.new_start as i64 - 1
        };
        if new_first != start as i64 + delta {
            return Err(format!(
                "{tag}: its new-side start is offset from the old side (zero offset)"
            ));
        }
        out.extend_from_slice(&src[cursor..start]);
        let mut i = start;
        for (t, text) in &h.lines {
            match t {
                b'+' => out.push((text.clone(), None)),
                _ => {
                    let Some(line) = src.get(i) else {
                        return Err(format!("{tag}: runs past the end of the file"));
                    };
                    if &line.0 != text {
                        return Err(format!(
                            "{tag}: line {} differs from the hunk's context (zero fuzz)",
                            i + 1
                        ));
                    }
                    if *t == b' ' {
                        out.push(line.clone());
                    }
                    i += 1;
                }
            }
        }
        cursor = i;
        delta += h.new_len as i64 - h.old_len as i64;
    }
    out.extend_from_slice(&src[cursor..]);
    Ok(out)
}

/// Replay one file: parse and apply `patches` in order to the origin bytes, check that every patch names the same
/// target path and that no excluded origin line survives. Returns the target path and its bytes.
pub fn replay(
    origin: &[u8],
    patches: &[Vec<u8>],
    excluded: &[(u32, u32)],
) -> Result<(String, Vec<u8>), String> {
    let (target, lines) = replay_lines(origin, patches)?;
    if let Some(n) = surviving(&lines, excluded).first() {
        return Err(survivor_message(*n));
    }
    Ok((target, lines.into_iter().flat_map(|(l, _)| l).collect()))
}

fn survivor_message(n: u32) -> String {
    format!("origin line {n} lies in an excluded range but survives the patches")
}

/// The origin line numbers inside `excluded` that survive in `lines`, in file order.
pub fn surviving(lines: &[Line], excluded: &[(u32, u32)]) -> Vec<u32> {
    lines
        .iter()
        .filter_map(|(_, o)| *o)
        .filter(|n| excluded.iter().any(|r| r.0 <= *n && *n <= r.1))
        .collect()
}

/// [`replay`] without the excluded-range rule: the target path every patch names, and the patched lines with the
/// origin line each came from.
pub fn replay_lines(origin: &[u8], patches: &[Vec<u8>]) -> Result<(String, Vec<Line>), String> {
    let mut lines = origin_lines(origin);
    let mut target: Option<String> = None;
    for (k, bytes) in patches.iter().enumerate() {
        let p = parse_patch(bytes).map_err(|e| format!("patch {}: {e}", k + 1))?;
        match &target {
            Some(t) if *t != p.new_path => {
                return Err(format!(
                    "patch {} names `{}`, an earlier patch `{t}`: one file's patches name one target",
                    k + 1,
                    p.new_path
                ));
            }
            _ => target = Some(p.new_path.clone()),
        }
        lines = apply(&lines, &p).map_err(|e| format!("patch {}: {e}", k + 1))?;
    }
    let target = target.ok_or("no patch: the first patch writes the provenance header")?;
    if target.starts_with('/') || target.split('/').any(|s| s == ".." || s.is_empty()) {
        return Err(format!("target path `{target}` is not repository-relative"));
    }
    Ok((target, lines))
}

/// The four header lines check-lifts rebuilds from a row (§31.7, B3D-WP-00-19).
pub fn header(
    origin: &str,
    path: &str,
    rev: &str,
    licence_sha256: &str,
    id: &str,
    excluded: &[(u32, u32)],
) -> [String; 4] {
    let ranges = if excluded.is_empty() {
        "none".to_owned()
    } else {
        excluded
            .iter()
            .map(|r| range_text(*r))
            .collect::<Vec<_>>()
            .join(", ")
    };
    [
        format!("//! Provenance: {origin} {path} @ {rev}"),
        format!("//! Licence: LICENSE sha256 {licence_sha256}"),
        format!("//! Changes: {REGISTRY} {id}"),
        format!("//! Excluded: {ranges}"),
    ]
}

pub fn first_difference(a: &[u8], b: &[u8]) -> Option<usize> {
    a.iter()
        .zip(b)
        .position(|(x, y)| x != y)
        .or_else(|| (a.len() != b.len()).then_some(a.len().min(b.len())))
}

// ------------------------------------------------------------------------------------------------ origins

fn git_bytes(git: &Git, dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = git
        .cmd()
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    }
}

fn git_text(git: &Git, dir: &Path, args: &[&str]) -> Result<String, String> {
    git_bytes(git, dir, args).map(|b| String::from_utf8_lossy(&b).trim().to_owned())
}

/// Create the bare `mirror`. Several check-lifts runs on one checkout (parallel e2e tests, two agents) share
/// `target/xtask/origins/<repo>.git`. Running `git init` concurrently in one directory fails in git's template copy
/// ("cannot copy … File exists"), which surfaced as a 529. So the repository is initialised in a private sibling and
/// renamed into place. The loser of that race uses the winner's mirror. A directory that exists without `HEAD` (an
/// interrupted earlier init) is re-initialised in place, as before.
fn init_mirror(git: &Git, mirror: &Path, format: &str) -> Result<(), Check> {
    let refused = |p: &Path, e: std::io::Error| Check::Refused(format!("{}: {e}", p.display()));
    let parent = mirror.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|e| refused(parent, e))?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let name = mirror
        .file_name()
        .map_or_else(|| "mirror".to_owned(), |n| n.to_string_lossy().into_owned());
    let staging = parent.join(format!(".{name}.init-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&staging).map_err(|e| refused(&staging, e))?;
    git_text(git, &staging, &["init", "--quiet", "--bare", format]).map_err(Check::Refused)?;
    if fs::rename(&staging, mirror).is_ok() {
        return Ok(());
    }
    // The staging repository is this process's own and unused; the mirror in place is used instead.
    let _ = fs::remove_dir_all(&staging);
    if mirror.join("HEAD").is_file() {
        return Ok(());
    }
    fs::create_dir_all(mirror).map_err(|e| refused(mirror, e))?;
    git_text(git, mirror, &["init", "--quiet", "--bare", format]).map_err(Check::Refused)?;
    Ok(())
}

/// Fill `mirror` (a bare repository, created if missing) with `pin.commit` from the pin's Retrieval. A fetch that
/// fails while another run fills the same mirror (a ref lock held) still succeeds if the commit is then present.
pub fn fill_mirror(git: &Git, root: &Path, mirror: &Path, pin: &GitPin) -> Result<(), Check> {
    let commit = pins::hex_id(&pin.commit);
    if !mirror.join("HEAD").is_file() {
        let format = if matches!(pin.commit, GitObjectId::Sha256(_)) {
            "--object-format=sha256"
        } else {
            "--object-format=sha1"
        };
        init_mirror(git, mirror, format)?;
    }
    let present = |g: &Git| {
        git_text(
            g,
            mirror,
            &["cat-file", "-e", &format!("{commit}^{{commit}}")],
        )
        .is_ok()
    };
    if present(git) {
        return Ok(());
    }
    match &pin.retrieval {
        Retrieval::RemoteRef { remote, refname } => {
            let spec = format!("+{refname}:{refname}");
            let http = remote.starts_with("https://") || remote.starts_with("http://");
            let fetched = if http {
                match git_text(
                    git,
                    mirror,
                    &["fetch", "--quiet", "--filter=blob:none", remote, &spec],
                ) {
                    Ok(s) => Ok(s),
                    Err(e) if e.to_ascii_lowercase().contains("filter") => {
                        git_text(git, mirror, &["fetch", "--quiet", remote, &spec])
                    }
                    Err(e) => Err(e),
                }
            } else {
                git_text(git, mirror, &["fetch", "--quiet", remote, &spec])
            };
            let fetched = fetched.or_else(|e| {
                if present(git) {
                    Ok(String::new())
                } else {
                    Err(e)
                }
            });
            fetched.map_err(|e| {
                if pins::network_failure(remote, &e) {
                    Check::Unchecked(format!("{remote} could not be reached ({e})"))
                } else {
                    Check::Refused(format!("fetching `{refname}` from {remote} failed: {e}"))
                }
            })?;
        }
        Retrieval::Bundle { sha256: s, .. } => {
            let hex: String = s.0.iter().map(|b| format!("{b:02x}")).collect();
            let file = root.join(pins::BUNDLES).join(format!("{hex}.bundle"));
            let bytes = fs::read(&file).map_err(|e| {
                Check::Refused(format!("bundle `{}` cannot be read ({e})", file.display()))
            })?;
            if sha256::hex(&bytes) != hex {
                return Err(Check::Refused(format!(
                    "bundle `{}` does not have the row's SHA-256",
                    file.display()
                )));
            }
            let f = file.to_string_lossy();
            git_text(git, mirror, &["bundle", "verify", "--quiet", &f]).map_err(Check::Refused)?;
            let heads =
                git_text(git, mirror, &["bundle", "list-heads", &f]).map_err(Check::Refused)?;
            let mut args: Vec<String> = vec!["fetch".into(), "--quiet".into(), f.to_string()];
            args.extend(
                heads
                    .lines()
                    .filter_map(|l| l.split_whitespace().nth(1))
                    .enumerate()
                    .map(|(i, r)| format!("+{r}:refs/bundle/{i}")),
            );
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            git_text(git, mirror, &args).map_err(Check::Refused)?;
        }
        Retrieval::Unverified => {
            return Err(Check::Refused("an Unverified pin fills no mirror".into()));
        }
    }
    if present(git) {
        Ok(())
    } else {
        Err(Check::Refused(format!(
            "commit {commit} is not in the mirror after the fetch"
        )))
    }
}

enum PinMatch<'r> {
    NoRow,
    Mismatch(Vec<String>),
    Found(&'r FoundationRow, &'r GitPin),
}

fn origin_pin<'r>(rows: &'r [FoundationRow], origin: &str, rev: &GitObjectId) -> PinMatch<'r> {
    let mut seen = Vec::new();
    for r in rows.iter().filter(|r| r.repo == origin) {
        for p in r.pin.git_pins() {
            if p.commit == *rev {
                return PinMatch::Found(r, p);
            }
            seen.push(format!("{} {}", r.id, pins::hex_id(&p.commit)));
        }
    }
    if seen.is_empty() && !rows.iter().any(|r| r.repo == origin) {
        PinMatch::NoRow
    } else {
        PinMatch::Mismatch(seen)
    }
}

// ------------------------------------------------------------------------------------------------ goldens

/// Runs one test of a crate: `(workspace manifest, crate, test name, extra libtest arguments)`. `Ok` carries the run's
/// output when exactly that test ran and passed ([`golden_verdict`]); a passing test's own stdout is in it
/// (`--show-output`), which is where a golden's `GOLDEN-CASES` line comes from.
pub type GoldenFn<'a> = &'a dyn Fn(&Path, &str, &str, &[&str]) -> Result<String, Check>;

/// The verdict on `cargo test … -- --exact <golden>` output: exactly one test ran, and it passed.
pub fn golden_verdict(success: bool, output: &str, golden: &str) -> Result<(), String> {
    let ran: usize = output
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix("running ")?
                .split_whitespace()
                .next()?
                .parse::<usize>()
                .ok()
        })
        .sum();
    let failed: Vec<&str> = output
        .lines()
        .filter(|l| l.ends_with("FAILED") && l.starts_with("test "))
        .collect();
    if ran == 0 && !success {
        let tail: Vec<&str> = output.lines().rev().take(3).collect();
        return Err(format!(
            "cargo test failed before the golden ran: {}",
            tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
        ));
    }
    if ran == 0 {
        return Err(format!(
            "no test ran: `--exact {golden}` names no test of the crate"
        ));
    }
    if ran > 1 {
        return Err(format!(
            "{ran} tests ran: `--exact {golden}` must select exactly one"
        ));
    }
    if !success || !failed.is_empty() {
        return Err(format!("the golden failed: {}", failed.join(" | ")));
    }
    if !output
        .lines()
        .any(|l| l.trim() == format!("test {golden} ... ok"))
    {
        return Err(format!("no `test {golden} ... ok` line"));
    }
    Ok(())
}

/// Runs `cmd` to completion within `deadline`: `(exit code, None when a signal ended it; combined output)`.
fn run_with_deadline(
    mut cmd: Command,
    deadline: Duration,
) -> Result<(Option<i32>, String), String> {
    // stdout and stderr go to one temporary log rather than two pipes: draining two pipes needs reader threads,
    // which INV-CX-1 leaves to fforest-runtime (xtask is scanned by check-caps).
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut opened = None;
    for i in 0u32..1000 {
        let path = std::env::temp_dir().join(format!(
            "fforest-golden-{}-{nanos}-{i}.log",
            std::process::id()
        ));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(f) => {
                opened = Some((path, f));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    let (log, file) = opened.ok_or("no unused temporary log name")?;
    let err = file.try_clone().map_err(|e| e.to_string())?;
    let mut child = cmd
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(err))
        .spawn()
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if start.elapsed() < deadline => {
                std::thread::sleep(Duration::from_millis(200))
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = fs::remove_file(&log);
                return Err(format!("timed out after {}s", deadline.as_secs()));
            }
            Err(e) => return Err(e.to_string()),
        }
    };
    let output = fs::read(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let _ = fs::remove_file(&log);
    Ok((status.code(), String::from_utf8_lossy(&output).into_owned()))
}

/// A golden's `cargo` run that did not pass. Cargo itself exits 0 or 101 (a build error or a failed test), so `msg`
/// is a refusal (519). Any other exit, or death by a signal, comes from the build runner (rch worker selection,
/// admission, transfer or disk-budget refusals; a worker's OOM kill): the golden was never reached, so the row is
/// unchecked (exit 5), never drift. The e2e scripts apply the same rule to their own cargo runs.
pub fn cargo_failed(code: Option<i32>, msg: String) -> Check {
    match code {
        Some(0 | 101) => Check::Refused(msg),
        Some(c) => Check::Unchecked(format!(
            "the build runner stopped the golden's cargo (exit {c}): {msg}"
        )),
        None => Check::Unchecked(format!(
            "the build runner stopped the golden's cargo (signal): {msg}"
        )),
    }
}

/// The lift checks build short-lived test binaries in isolated trees. Avoid
/// optimizing an entire crate for a handful of exact golden cases. Apply the
/// same settings to both the direct build and the Cargo runner fallback.
fn golden_build(cmd: &mut Command, krate: &str) {
    cmd.args(["test", "-j", "2"])
        .env("CARGO_PROFILE_DEV_DEBUG", "0")
        .env("CARGO_INCREMENTAL", "0");
    if krate == "xtask" {
        cmd.args(["--config", "profile.dev.package.xtask.opt-level=0"]);
    }
    if matches!(krate, "fforest-core" | "fforest-verify") {
        // The verifier also links core as a path dependency.
        cmd.args(["--config", "profile.test.package.fforest-core.opt-level=0"]);
    }
    if krate == "fforest-verify" {
        cmd.args([
            "--config",
            "profile.test.package.fforest-verify.opt-level=0",
        ]);
    }
}

/// The real golden: `cargo test --lib -p <crate> --locked --manifest-path <ws> -- --exact <golden> --show-output <extra…>`,
/// falling back to all crate targets if `--lib` compiles cleanly with 0 matching tests.
/// `cargo` is resolved on PATH, never from `$CARGO` (an absolute toolchain path): on a workstation that is the rch
/// shim, on a build worker the worker's own cargo.
pub fn cargo_golden(
    manifest: &Path,
    krate: &str,
    golden: &str,
    extra: &[&str],
) -> Result<String, Check> {
    cargo_golden_via(
        std::ffi::OsStr::new("cargo"),
        manifest,
        krate,
        golden,
        extra,
    )
}

/// [`cargo_golden`] with the `cargo` program named (tests run a stand-in that exits like a build runner).
pub fn cargo_golden_via(
    cargo: &std::ffi::OsStr,
    manifest: &Path,
    krate: &str,
    golden: &str,
    extra: &[&str],
) -> Result<String, Check> {
    let run = |lib_only: bool| -> Result<(Option<i32>, String), Check> {
        let mut cmd = Command::new(cargo);
        golden_build(&mut cmd, krate);
        if lib_only {
            cmd.arg("--lib");
        }
        cmd.args(["-p", krate, "--locked", "--manifest-path"])
            .arg(manifest)
            .args(["--", "--exact", golden, "--show-output"])
            .args(extra);
        run_with_deadline(cmd, GOLDEN_DEADLINE)
            .map_err(|e| Check::Unchecked(format!("cargo test for the golden: {e}")))
    };
    let (code, output) = run(true)?;
    let ok = code == Some(0);
    match golden_verdict(ok, &output, golden) {
        Ok(()) => Ok(output),
        Err(ref msg) if ok && msg.starts_with("no test ran:") => {
            let (code2, output2) = run(false)?;
            golden_verdict(code2 == Some(0), &output2, golden)
                .map_err(|m| cargo_failed(code2, m))?;
            Ok(output2)
        }
        Err(msg) => Err(cargo_failed(code, msg)),
    }
}

// ------------------------------------------------------------------------------------------------ the check

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiftStatus {
    pub id: String,
    pub target: String,
    /// `verified`, `candidate`, `unchecked` or `refused`.
    pub status: &'static str,
    pub note: String,
}

/// One `<lift id>/origin_generator` results row: generator.json's `stdout_blake3` and whether it is origin.json's BLAKE3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratorRow {
    pub id: String,
    /// Canonical P-8 array, preserving argument boundaries in the measurement.
    pub argv: String,
    pub stdout_blake3: String,
    pub met: bool,
}

/// What one `[[lift.file]]`'s checks observed (GATE-LIFT-01's per-file results, BD-446). A check after one that failed
/// is not evaluated and reads as not holding.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FileMeasure {
    /// The repository-root origin path.
    pub path: String,
    /// The row's patch names, in order.
    pub edits: Vec<String>,
    /// The target path the first patch names (`+++ b/<path>`), when that patch reads and parses.
    pub target: Option<String>,
    /// How many of `edits` exist and hash to their names.
    pub patches_named: usize,
    /// The blob id at `rev:path` in the origin objects, when the path resolves.
    pub blob: Option<String>,
    /// `blob` is the row's blob id.
    pub blob_ok: bool,
    /// Origin lines inside `excluded_ranges` that survive the patches, when the patches applied.
    pub survivors: Option<usize>,
    /// The replayed bytes equal the target file.
    pub replay_ok: bool,
    /// The target's four header lines equal the ones rebuilt from the row.
    pub header_ok: bool,
}

/// What GATE-LIFT-01 measures of one judged lift row (BD-446).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measured {
    pub id: String,
    pub unlock: Milestone,
    /// `crate::module`.
    pub target: String,
    /// The golden test name.
    pub golden: String,
    /// The FMT-STACK-1 row and Retrieval that pin the origin (`FF-SIM-00 RemoteRef`), or why none does.
    pub pin: String,
    /// The pin is retrievable and its objects were read from the mirror it filled.
    pub pin_ok: bool,
    pub files: Vec<FileMeasure>,
    /// The golden's output when it ran exactly once and passed, or why it did not pass; None when it was not run.
    pub golden_run: Option<Result<String, String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub lifts: Vec<LiftStatus>,
    pub generators: Vec<GeneratorRow>,
    pub analogues: usize,
    pub patches: usize,
    pub notes: Vec<String>,
    pub findings: Vec<Finding>,
    /// One per judged lift, in registry order.
    pub measured: Vec<Measured>,
}

impl Outcome {
    pub fn exit(&self) -> u8 {
        if !self.findings.is_empty() {
            EXIT_CODE
        } else if self.lifts.iter().any(|l| l.status == "unchecked") {
            5
        } else {
            0
        }
    }
}

pub struct Options<'a> {
    pub git: Git,
    /// `--origin`: a clone to read origin objects from when the pin cannot be verified (the result stays candidate).
    pub origin: Option<PathBuf>,
    pub golden: GoldenFn<'a>,
}

/// The parts of a file's measurement that need no origin objects: its patches and the target the first one names.
fn file_skeleton(root: &Path, f: &LiftFile) -> FileMeasure {
    let read = |e: &String| fs::read(root.join(PATCHES).join(format!("{e}.patch"))).ok();
    FileMeasure {
        path: f.path.clone(),
        edits: f.edits.clone(),
        target: f
            .edits
            .first()
            .and_then(read)
            .and_then(|b| parse_patch(&b).ok())
            .map(|p| p.new_path),
        patches_named: f
            .edits
            .iter()
            .filter(|e| read(e).is_some_and(|b| sha256::hex(&b) == **e))
            .count(),
        ..FileMeasure::default()
    }
}

/// Replay one file from the mirror. A filtered fetch can leave the commit
/// available but a tree, source blob or LICENSE on the remote. Return Err
/// for a failed network read, keeping actual differences as 519 findings.
fn replay_file(
    root: &Path,
    objects: &Path,
    git: &Git,
    remote: Option<&str>,
    row: &LiftRow,
    f: &LiftFile,
) -> Result<(Vec<Finding>, FileMeasure), String> {
    let rev = pins::hex_id(&row.rev);
    let at = format!("{} `{}` @ {rev}", row.id, f.path);
    let drift = |m: String| vec![finding(LIFT_DRIFT, &at, m)];
    let unreachable = |err: &str| remote.is_some_and(|url| pins::network_failure(url, err));
    let mut m = file_skeleton(root, f);
    let blob = match git_text(
        git,
        objects,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{rev}:{}", f.path),
        ],
    ) {
        Ok(b) => b,
        Err(e) if unreachable(&e) => return Err(format!("{at}: cannot resolve source ({e})")),
        Err(_) => {
            let d = drift(format!(
                "`{}` does not resolve at {rev} (a repository-root path, B3D-WP-14-01)",
                f.path
            ));
            return Ok((d, m));
        }
    };
    m.blob = Some(blob.clone());
    let want = pins::hex_id(&f.blob);
    if blob != want {
        let d = drift(format!(
            "the origin file is blob {blob} at the pin, the row says {want}: an origin byte changed"
        ));
        return Ok((d, m));
    }
    m.blob_ok = true;
    let origin = match git_bytes(git, objects, &["cat-file", "blob", &blob]) {
        Ok(b) => b,
        Err(e) if unreachable(&e) => return Err(format!("{at}: cannot read blob {blob} ({e})")),
        Err(e) => return Ok((drift(format!("cannot read blob {blob}: {e}")), m)),
    };
    let licence = match git_bytes(
        git,
        objects,
        &["cat-file", "blob", &format!("{rev}:LICENSE")],
    ) {
        Ok(b) => sha256::hex(&b),
        Err(e) if unreachable(&e) => return Err(format!("{at}: cannot read LICENSE ({e})")),
        Err(_) => return Ok((drift(format!("the origin has no LICENSE at {rev}")), m)),
    };
    let mut patches = Vec::new();
    for e in &f.edits {
        let p = root.join(PATCHES).join(format!("{e}.patch"));
        match fs::read(&p) {
            Ok(b) if sha256::hex(&b) == *e => patches.push(b),
            Ok(b) => {
                let d = drift(format!(
                    "patch `{PATCHES}/{e}.patch` has SHA-256 {}: its bytes do not hash to its name",
                    sha256::hex(&b)
                ));
                return Ok((d, m));
            }
            Err(err) => {
                let d = drift(format!(
                    "patch `{PATCHES}/{e}.patch` cannot be read ({err})"
                ));
                return Ok((d, m));
            }
        }
    }
    let (target, lines) = match replay_lines(&origin, &patches) {
        Ok(x) => x,
        Err(e) => return Ok((drift(e), m)),
    };
    let survivors = surviving(&lines, &f.excluded_ranges);
    m.survivors = Some(survivors.len());
    if let Some(n) = survivors.first() {
        return Ok((drift(survivor_message(*n)), m));
    }
    let bytes: Vec<u8> = lines.into_iter().flat_map(|(l, _)| l).collect();
    let mut out = Vec::new();
    match fs::read(root.join(&target)) {
        Ok(have) => {
            if let Some(off) = first_difference(&bytes, &have) {
                out.push(finding(
                    LIFT_DRIFT,
                    &at,
                    format!("`{target}` differs from the replayed origin at byte {off}: re-lift at the pin, or record the change as a new patch"),
                ));
            } else {
                m.replay_ok = true;
            }
            let text = String::from_utf8_lossy(&have);
            let lines: Vec<&str> = text.split('\n').take(4).collect();
            let before = out.len();
            for (k, want) in header(
                &row.origin,
                &f.path,
                &rev,
                &licence,
                &row.id,
                &f.excluded_ranges,
            )
            .iter()
            .enumerate()
            {
                if lines.get(k).copied() != Some(want.as_str()) {
                    out.push(finding(
                        LIFT_DRIFT,
                        &at,
                        format!(
                            "`{target}` header line {} is {:?}, the row gives {want:?}",
                            k + 1,
                            lines.get(k).copied().unwrap_or("")
                        ),
                    ));
                }
            }
            m.header_ok = out.len() == before;
        }
        Err(e) => out.push(finding(
            LIFT_DRIFT,
            &at,
            format!("target file `{target}` cannot be read ({e})"),
        )),
    }
    Ok((out, m))
}

/// The Retrieval kind of a pin, as FMT-STACK-1 spells it.
fn retrieval_kind(pin: &GitPin) -> &'static str {
    match pin.retrieval {
        Retrieval::RemoteRef { .. } => "RemoteRef",
        Retrieval::Bundle { .. } => "Bundle",
        Retrieval::Unverified => "Unverified",
    }
}

/// Judge one lift row: its pin, replay of each file and its golden.
fn judge_lift(
    root: &Path,
    rows: &[FoundationRow],
    row: &LiftRow,
    opts: &Options,
) -> (LiftStatus, Vec<Finding>, Measured) {
    let rev = pins::hex_id(&row.rev);
    let status = |s: &'static str, note: String| LiftStatus {
        id: row.id.clone(),
        target: row.target.clone(),
        status: s,
        note,
    };
    let mut measured = Measured {
        id: row.id.clone(),
        unlock: row.unlock,
        target: row.target.clone(),
        golden: row.golden.clone(),
        pin: String::new(),
        pin_ok: false,
        files: row.files.iter().map(|f| file_skeleton(root, f)).collect(),
        golden_run: None,
    };
    let mut remote = None;
    let (base, objects, mut note): (&'static str, Option<PathBuf>, String) = match origin_pin(
        rows,
        &row.origin,
        &row.rev,
    ) {
        PinMatch::NoRow => {
            measured.pin = format!("no FMT-STACK-1 row for `{}`", row.origin);
            (
                "candidate",
                opts.origin.clone(),
                format!(
                    "no FMT-STACK-1 row for repo `{}` yet (FF-SIM-00 waits on the owner's commit and tree ids, B3D-WP-00-31)",
                    row.origin
                ),
            )
        }
        PinMatch::Mismatch(seen) => {
            let f = finding(
                LIFT_DRIFT,
                format!("{} @ {rev}", row.id),
                format!(
                    "{rev} is not a FMT-STACK-1 pin of `{}` ({}): a lift is taken at the pin",
                    row.origin,
                    seen.join(", ")
                ),
            );
            measured.pin = format!("{rev} is not a FMT-STACK-1 pin of `{}`", row.origin);
            return (
                status("refused", "rev is not the pin".into()),
                vec![f],
                measured,
            );
        }
        PinMatch::Found(r, pin) if matches!(pin.retrieval, Retrieval::Unverified) => {
            measured.pin = format!("{} Unverified", r.id);
            (
                "candidate",
                opts.origin.clone(),
                format!(
                    "{} is a P-10 Unverified pin (local unpublished commit)",
                    r.id
                ),
            )
        }
        PinMatch::Found(r, pin) => {
            let mirror = root.join(ORIGINS).join(format!("{}.git", row.origin));
            measured.pin = format!("{} {}", r.id, retrieval_kind(pin));
            match fill_mirror(&opts.git, root, &mirror, pin) {
                Ok(()) => {
                    measured.pin_ok = true;
                    if let Retrieval::RemoteRef { remote: url, .. } = &pin.retrieval {
                        remote = Some(url.as_str());
                    }
                    ("verified", Some(mirror), format!("{} retrievable", r.id))
                }
                Err(Check::Unchecked(m)) => {
                    measured.pin.push_str(" (unreachable)");
                    return (status("unchecked", m), vec![], measured);
                }
                Err(Check::Refused(m)) => {
                    measured.pin.push_str(" (unretrievable)");
                    let f = finding(UNRETRIEVABLE, format!("{} @ {rev} ({})", row.id, r.id), m);
                    return (
                        status("refused", "origin unretrievable".into()),
                        vec![f],
                        measured,
                    );
                }
            }
        }
    };
    let Some(objects) = objects else {
        note.push_str("; origin objects unavailable (pass --origin <clone> to replay)");
        return (status(base, note), vec![], measured);
    };
    let mut findings = Vec::new();
    let mut unavailable = Vec::new();
    for (k, f) in row.files.iter().enumerate() {
        match replay_file(root, &objects, &opts.git, remote, row, f) {
            Ok((found, m)) => {
                findings.extend(found);
                measured.files[k] = m;
            }
            Err(e) => unavailable.push(e),
        }
    }
    if !findings.is_empty() {
        return (
            status("refused", "bytes drifted; golden not run".into()),
            findings,
            measured,
        );
    }
    if !unavailable.is_empty() {
        return (
            status("unchecked", unavailable.join("\n")),
            vec![],
            measured,
        );
    }
    let krate = row.target.split("::").next().unwrap_or("");
    let Some((_, ws)) = crate_location(root, krate) else {
        let f = finding(
            LIFT_DRIFT,
            &row.id,
            format!("target crate `{krate}` is not in the tree, so the golden cannot run"),
        );
        return (
            status("refused", "no target crate".into()),
            vec![f],
            measured,
        );
    };
    match (opts.golden)(&root.join(&ws).join("Cargo.toml"), krate, &row.golden, &[]) {
        Ok(output) => {
            measured.golden_run = Some(Ok(output));
            note.push_str(&format!(
                "; replayed {} files, header and golden `{}` agree",
                row.files.len(),
                row.golden
            ));
            (status(base, note), vec![], measured)
        }
        Err(Check::Unchecked(m)) => {
            measured.golden_run = Some(Err(m.clone()));
            (status("unchecked", m), vec![], measured)
        }
        Err(Check::Refused(m)) => {
            measured.golden_run = Some(Err(m.clone()));
            let f = finding(LIFT_DRIFT, format!("{} golden `{}`", row.id, row.golden), m);
            (status("refused", "golden failed".into()), vec![f], measured)
        }
    }
}

fn is_hex(s: &str, lens: &[usize]) -> bool {
    lens.contains(&s.len()) && lower_hex(s)
}

/// The `<lift id>/origin_generator` row of a lift whose golden corpus is committed (`inputs.json` under its target
/// crate's GOLDEN_DIR); None for a lift without one. generator.json must be canonical P-8 with exactly
/// GENERATOR_KEYS, and its `stdout_blake3` must be origin.json's BLAKE3 (the generator writes origin.json to stdout);
/// anything else is unmet with 519. Independent of the origin objects, so it runs for a candidate row too.
pub fn judge_generator(root: &Path, row: &LiftRow) -> Option<(GeneratorRow, Option<Finding>)> {
    let krate = row.target.split("::").next()?;
    let (dir, _) = crate_location(root, krate)?;
    let rel = format!("{dir}/{GOLDEN_DIR}/{}", row.id);
    let gdir = root.join(&rel);
    if !gdir.join("inputs.json").is_file() {
        return None;
    }
    let id = format!("{}/origin_generator", row.id);
    let at = format!("{rel}/generator.json");
    let unmet = |digest: String, m: String| {
        Some((
            GeneratorRow {
                id: id.clone(),
                argv: String::new(),
                stdout_blake3: digest,
                met: false,
            },
            Some(finding(LIFT_DRIFT, &at, m)),
        ))
    };
    let bytes = match fs::read(gdir.join("generator.json")) {
        Ok(b) => b,
        Err(e) => {
            return unmet(
                String::new(),
                format!("{e}: each lift commits generator.json beside inputs.json (B3D-WP-14-60)"),
            );
        }
    };
    let fields = match p8::decode(&bytes) {
        Ok(p8::Value::Object(m)) => m,
        Ok(_) => return unmet(String::new(), "not a P-8 object".into()),
        Err(e) => return unmet(String::new(), format!("not canonical P-8: {e}")),
    };
    let keys: Vec<&str> = fields.keys().map(String::as_str).collect();
    if keys != GENERATOR_KEYS {
        return unmet(
            String::new(),
            format!("keys {keys:?}; want exactly {GENERATOR_KEYS:?}"),
        );
    }
    let text = |k: &str| match fields.get(k) {
        Some(p8::Value::Str(s)) => Some(s.as_str()),
        _ => None,
    };
    let digest = text("stdout_blake3").unwrap_or_default().to_owned();
    let argv = fields.get("argv").and_then(|v| {
        let a = v.as_array()?;
        if a.is_empty() || a.iter().any(|arg| arg.as_str().is_none_or(str::is_empty)) {
            return None;
        }
        String::from_utf8(p8::encode(v).ok()?).ok()
    });
    let field_errors: Vec<&str> = [
        argv.is_none()
            .then_some("argv is not a non-empty array of strings"),
        (!text("toolchain").is_some_and(|t| !t.is_empty()))
            .then_some("toolchain is not a non-empty string"),
        (!is_hex(&digest, &[64])).then_some("stdout_blake3 is not 64 lowercase hex"),
        (!text("archive_tree").is_some_and(|t| is_hex(t, &[40, 64])))
            .then_some("archive_tree is not a full git object id"),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !field_errors.is_empty() {
        return unmet(digest, field_errors.join("; "));
    }
    let origin = match fs::read(gdir.join("origin.json")) {
        Ok(b) => blake3::hash_bytes(&b).to_hex(),
        Err(e) => return unmet(digest, format!("{rel}/origin.json: {e}")),
    };
    if origin != digest {
        return unmet(
            digest,
            format!(
                "stdout_blake3 is not origin.json's BLAKE3 {origin}: re-run the generator, or the corpus changed"
            ),
        );
    }
    Some((
        GeneratorRow {
            id,
            argv: argv.expect("validated generator arguments"),
            stdout_blake3: digest,
            met: true,
        },
        None,
    ))
}

/// Judge the registry: each lift's replay and golden, and each unlocked row's contract citation.
pub fn evaluate(
    root: &Path,
    registry_bytes: &[u8],
    stack_bytes: &[u8],
    active: Milestone,
    opts: &Options,
) -> Outcome {
    evaluate_rows(root, registry_bytes, stack_bytes, active, opts, &[])
}

/// [`evaluate`] over only the `[[lift]]` rows named in `only` (every row when it is empty). Citations are judged over
/// the whole registry either way.
pub fn evaluate_rows(
    root: &Path,
    registry_bytes: &[u8],
    stack_bytes: &[u8],
    active: Milestone,
    opts: &Options,
    only: &[String],
) -> Outcome {
    let mut o = Outcome::default();
    let reg = match parse(registry_bytes) {
        Ok(r) => r,
        Err(f) => {
            o.findings = f;
            return o;
        }
    };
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
    for row in reg
        .lifts
        .iter()
        .filter(|r| only.is_empty() || only.contains(&r.id))
    {
        let (st, f, m) = judge_lift(root, &rows, row, opts);
        o.patches += row.files.iter().map(|f| f.edits.len()).sum::<usize>();
        o.lifts.push(st);
        o.findings.extend(f);
        o.measured.push(m);
        if let Some((g, f)) = judge_generator(root, row) {
            o.generators.push(g);
            o.findings.extend(f);
        }
    }
    o.analogues = reg.analogues.len();
    let (f, notes) = judge_citations(root, &reg, active);
    o.findings.extend(f);
    o.notes = notes;
    o
}

pub fn report(o: &Outcome) -> String {
    let mut out = String::new();
    for l in &o.lifts {
        out.push_str(&format!(
            "lift {} {} {}: {}\n",
            l.id, l.target, l.status, l.note
        ));
    }
    for g in &o.generators {
        out.push_str(&format!(
            "result {} {} {}\n",
            g.id,
            g.stdout_blake3,
            if g.met { "met" } else { "unmet" }
        ));
    }
    for n in &o.notes {
        out.push_str(n);
        out.push('\n');
    }
    let count = |s: &str| o.lifts.iter().filter(|l| l.status == s).count();
    let status = match o.exit() {
        0 => "ok".to_owned(),
        5 => "unchecked (an origin or golden could not be reached; this never passes)".to_owned(),
        _ => format!("{} refusals", o.findings.len()),
    };
    out.push_str(&format!(
        "check-lifts: {status}: {} lifts ({} verified, {} candidate, {} unchecked), {} analogues, {} patches\n",
        o.lifts.len(),
        count("verified"),
        count("candidate"),
        count("unchecked"),
        o.analogues,
        o.patches
    ));
    out
}

pub fn json_report(o: &Outcome) -> Vec<u8> {
    let s = |x: &str| p8::Value::Str(x.to_owned());
    let obj = |kv: Vec<(&str, p8::Value)>| {
        p8::Value::Object(kv.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
    };
    let lifts = o
        .lifts
        .iter()
        .map(|l| {
            obj(vec![
                ("id", s(&l.id)),
                ("target", s(&l.target)),
                ("status", s(l.status)),
                ("note", s(&l.note)),
            ])
        })
        .collect();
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
    let status = match o.exit() {
        0 => "ok",
        5 => "unchecked",
        _ => "refused",
    };
    p8::encode(&obj(vec![
        ("check", s("check-lifts")),
        ("status", s(status)),
        ("lifts", p8::Value::Array(lifts)),
        ("analogues", p8::Value::Int(o.analogues as i128)),
        ("patches", p8::Value::Int(o.patches as i128)),
        (
            "notes",
            p8::Value::Array(o.notes.iter().map(|n| s(n)).collect()),
        ),
        ("findings", p8::Value::Array(findings)),
        (
            "results",
            p8::Value::Array(
                o.generators
                    .iter()
                    .map(|g| {
                        p8::Value::Array(vec![
                            s(&g.id),
                            s(&g.stdout_blake3),
                            p8::Value::Bool(g.met),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]))
    .unwrap_or_default()
}

// ------------------------------------------------------------------------------------------------ GATE-LIFT-01 (BD-446)

/// GATE-LIFT-01's planted controls in record order (BD-446 item 3), each refused 519 with exit 8: a one-byte drift in
/// each M0 lift's target (L-01, L-02, L-03, L-04, L-06, L-08), a row whose blob id is not the origin's at the pin, an
/// L-04 patch that keeps origin line 506 of the excluded 506–842, a header edit, and a failing L-03 golden.
pub const GATE_CONTROLS: [&str; 10] = [
    "lift-drift-l01",
    "lift-drift-l02",
    "lift-drift-l03",
    "lift-drift-l04",
    "lift-drift-l06",
    "lift-drift-l08",
    "lift-altered-origin-blob",
    "lift-excluded-line-survives",
    "lift-header-edit",
    "lift-failed-golden",
];

/// The two separately replayed geometry files each need a negative control.
const L05_CONTROLS: [&str; 2] = ["lift-drift-l05-expansion", "lift-drift-l05-predicates"];

/// The line a golden prints after its last comparison: `GOLDEN-CASES <lift id> <label>=<count> …`, `cases` being what
/// the record's `n` sums.
pub const CASES_MARKER: &str = "GOLDEN-CASES ";

/// Each M0 golden's registered denominators (§31.7 Golden column; B3D-WP-14-03, -04, -05), as its `GOLDEN-CASES` labels
/// in sorted order. L-01 and L-08: the official BLAKE3 vectors (35 in the vendored file; L-08's 19 b3sum vectors in
/// hash and derive_key mode) and 10⁴ inputs. L-02: 10⁴ fixed-order `Dd` sums and 10⁴ trig arguments, 5,000 above 2²⁰.
/// L-03: 16 keys × 10⁴ draws. L-04: 10³ paths. L-06: dims 1–10 × 10⁴ unscrambled points, and the Owen scramble at the
/// 16 corpus seeds, 1,088 points each.
pub const DENOMINATORS: [(&str, &str); 6] = [
    ("L-01", "cases=10035 inputs=10000 official_vectors=35"),
    (
        "L-02",
        "cases=20000 sum_vectors=10000 trig_args=10000 trig_args_above_trig_domain=5000",
    ),
    ("L-03", "cases=160000 draws_per_key=10000 keys=16"),
    ("L-04", "cases=1000 paths=1000"),
    (
        "L-06",
        "cases=117408 dims=10 owen_points_per_seed=1088 owen_seeds=16 points=10000",
    ),
    ("L-08", "b3sum_vectors=19 cases=10019 inputs=10000"),
];

/// Tests the measurement runs besides a row's golden, once at each of [`THREAD_COUNTS`]: (lift, result name, test,
/// the marker of the line it prints, which must agree between the runs). B3D-WP-14-03: the L-02 sum golden is `Dd`
/// accumulated left to right. B3D-WP-14-05: the Owen scramble's own-seed output is stable (two runs and one lane
/// against four inside the test, and its digest of all 16 corpus streams equal across the two process runs).
pub const SUPPORTING: [(&str, &str, &str, Option<&str>); 2] = [
    (
        "L-02",
        "sum_dd_left_to_right",
        "lift::golden::l02_sum_golden_dd_left_to_right",
        None,
    ),
    (
        "L-06",
        "owen_own_seed_stable",
        "lift::golden::l06_owen_own_seed_stable",
        Some("L06-OWEN-STABLE "),
    ),
];

/// The libtest thread counts each supporting test runs at.
pub const THREAD_COUNTS: [&str; 2] = ["1", "4"];

/// GATE-LIFT-01's thresholds, each a count of unmet per-lift results (met at 0); the per-lift registered denominators
/// follow them as `<lift id>/golden_cases`.
pub const THRESHOLDS: [&str; 9] = [
    "unretrievable_pins",
    "unmatched_blobs",
    "unnamed_patches",
    "replay_mismatches",
    "header_mismatches",
    "surviving_excluded_lines",
    "golden_mismatches",
    "generator_mismatches",
    "supporting_failures",
];

/// L-05 adds six predicates at 10,000 draws each plus nine named fixtures.
/// Keep the M0 table separate so its six obligations still apply at M1.
const L05_DENOMINATOR: &str = "cases=60009 fixtures=9 per_predicate=10000 predicates=6";

/// A lift's registered comparison counts, independent of what its test prints.
pub fn registered(id: &str) -> Option<&'static str> {
    if id == "L-05" {
        return Some(L05_DENOMINATOR);
    }
    DENOMINATORS.iter().find(|(l, _)| *l == id).map(|(_, d)| *d)
}

/// The `GOLDEN-CASES <id> …` line of a golden's output as `<label>=<count>` items in label order, or why there is none.
pub fn golden_cases(output: &str, id: &str) -> Result<String, String> {
    let lines: Vec<&str> = output
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix(CASES_MARKER)?
                .strip_prefix(id)?
                .strip_prefix(' ')
        })
        .collect();
    let [line] = lines.as_slice() else {
        return Err(if lines.is_empty() {
            format!("no `{CASES_MARKER}{id}` line in the golden's output")
        } else {
            format!("{} `{CASES_MARKER}{id}` lines", lines.len())
        });
    };
    let mut labels = BTreeMap::new();
    for item in line.split_whitespace() {
        let (k, v) = item
            .split_once('=')
            .filter(|(k, v)| {
                !k.is_empty()
                    && !v.is_empty()
                    && v.bytes().all(|b| b.is_ascii_digit())
                    && k.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            })
            .ok_or_else(|| format!("`{item}` is not <label>=<count>"))?;
        if labels.insert(k, v).is_some() {
            return Err(format!("label `{k}` appears twice"));
        }
    }
    if !labels.contains_key("cases") {
        return Err("no `cases=` label".to_owned());
    }
    Ok(labels
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(" "))
}

/// The `cases=` count of a [`golden_cases`] value (0 when absent).
pub fn cases_of(labels: &str) -> u64 {
    labels
        .split_whitespace()
        .find_map(|i| i.strip_prefix("cases=")?.parse().ok())
        .unwrap_or(0)
}

fn status_of<'o>(o: &'o Outcome, id: &str) -> Option<&'o str> {
    o.lifts.iter().find(|l| l.id == id).map(|l| l.status)
}

/// The judged lifts GATE-LIFT-01 measures at `active`: those unlocked at or before it, by id.
pub fn measured_rows(o: &Outcome, active: Milestone) -> Vec<&Measured> {
    let mut rows: Vec<&Measured> = o.measured.iter().filter(|m| m.unlock <= active).collect();
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    rows
}

/// Under GATE-LIFT-01 a measured lift whose origin pin is not retrievable (P-10 Unverified, or no FMT-STACK-1 row) is
/// refused 529: the record is Fail until B3D-WP-02a-28's owner action, and an `--origin` replay stays a candidate.
pub fn gate_findings(o: &Outcome, active: Milestone) -> Vec<Finding> {
    measured_rows(o, active)
        .into_iter()
        .filter(|m| status_of(o, &m.id) == Some("candidate"))
        .map(|m| {
            finding(
                UNRETRIEVABLE,
                format!("{} ({})", m.id, m.pin),
                "GATE-LIFT-01 cannot pass at an origin pin that is not retrievable (P-10): the record is Fail \
                 until the owner action of B3D-WP-02a-28, and an --origin replay stays a candidate",
            )
        })
        .collect()
}

/// The repository-relative golden corpus directory of a measured lift, when it has one.
fn golden_dir(root: &Path, m: &Measured) -> Option<String> {
    let (dir, _) = crate_location(root, m.target.split("::").next()?)?;
    let rel = format!("{dir}/{GOLDEN_DIR}/{}", m.id);
    root.join(&rel).is_dir().then_some(rel)
}

fn repo_relative(p: &str) -> bool {
    !p.is_empty()
        && !p.starts_with('/')
        && !p.split('/').any(|s| s == ".." || s == "." || s.is_empty())
}

/// The measurement's inputs, sorted: registries/lifts.toml, franken-stack.lock (the pin's Retrieval) and
/// registries/allowlist.toml (the active milestone), then for each measured lift every patch, every target file and
/// every file of its golden corpus (`inputs.json`, `origin.json`, `generator.json` and its vector files; B3D-WP-14-04,
/// B3D-WP-14-60). The recorder hashes each with plain BLAKE3 and stores it as a blob.
pub fn measure_inputs(root: &Path, o: &Outcome, active: Milestone) -> Vec<String> {
    let mut v: Vec<String> = [REGISTRY, stack::LOCK, allowlist::ALLOWLIST_TOML]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    for m in measured_rows(o, active) {
        for f in &m.files {
            for e in &f.edits {
                let p = format!("{PATCHES}/{e}.patch");
                if root.join(&p).is_file() {
                    v.push(p);
                }
            }
            if let Some(t) = &f.target
                && repo_relative(t)
                && root.join(t).is_file()
            {
                v.push(t.clone());
            }
        }
        if let Some(dir) = golden_dir(root, m) {
            for name in planted::files_under(&root.join(&dir)) {
                v.push(format!("{dir}/{name}"));
            }
        }
    }
    v.sort();
    v.dedup();
    v
}

/// The printed lines of a test's output that start with `marker`, the marker removed.
fn marker_lines(output: &str, marker: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|l| l.trim().strip_prefix(marker))
        .map(str::to_owned)
        .collect()
}

/// A supporting test's result: run at each of [`THREAD_COUNTS`]; met when every run passed and they printed the same
/// marker line (exactly one each when the test has a marker).
fn supporting_result(
    root: &Path,
    m: &Measured,
    opts: &Options,
    test: &str,
    marker: Option<&str>,
) -> (String, bool) {
    if !matches!(m.golden_run, Some(Ok(_))) {
        return ("not run: the golden did not pass".to_owned(), false);
    }
    let krate = m.target.split("::").next().unwrap_or("");
    let Some((_, ws)) = crate_location(root, krate) else {
        return (format!("target crate `{krate}` is not in the tree"), false);
    };
    let manifest = root.join(ws).join("Cargo.toml");
    let mut seen: Vec<Vec<String>> = Vec::new();
    for t in THREAD_COUNTS {
        match (opts.golden)(&manifest, krate, test, &["--test-threads", t]) {
            Ok(out) => seen.push(marker.map_or_else(Vec::new, |mk| marker_lines(&out, mk))),
            Err(Check::Refused(e) | Check::Unchecked(e)) => {
                return (format!("{test} at --test-threads {t}: {e}"), false);
            }
        }
    }
    let threads = THREAD_COUNTS.join(" and ");
    match marker {
        None => (format!("{test} passed at --test-threads {threads}"), true),
        Some(mk) => {
            let first = &seen[0];
            if first.len() == 1 && seen.iter().all(|s| s == first) {
                (first[0].clone(), true)
            } else {
                (
                    format!(
                        "`{}` lines at --test-threads {threads}: {seen:?}",
                        mk.trim()
                    ),
                    false,
                )
            }
        }
    }
}

/// One measured lift's results in order (pin, origin_blobs, patches_named, replay, header, excluded_lines, golden,
/// golden_cases, origin_generator when the lift has a corpus, then its supporting tests), and the golden cases it
/// compared.
pub fn lift_results(
    root: &Path,
    o: &Outcome,
    m: &Measured,
    opts: &Options,
) -> (Vec<(String, String, bool)>, u64) {
    let id = &m.id;
    let row = |name: &str, value: String, met: bool| (format!("{id}/{name}"), value, met);
    let files = &m.files;
    let every = |p: &dyn Fn(&FileMeasure) -> bool| !files.is_empty() && files.iter().all(p);
    let count = |p: &dyn Fn(&FileMeasure) -> bool| files.iter().filter(|f| p(f)).count();
    let n = files.len();
    let blobs = files
        .iter()
        .map(|f| format!("{}={}", f.path, f.blob.as_deref().unwrap_or("not read")))
        .collect::<Vec<_>>()
        .join(", ");
    let survivors = if every(&|f| f.survivors.is_some()) {
        files
            .iter()
            .filter_map(|f| f.survivors)
            .sum::<usize>()
            .to_string()
    } else {
        "not replayed".to_owned()
    };
    let (cases, cases_met, compared) = match &m.golden_run {
        Some(Ok(out)) => match golden_cases(out, id) {
            Ok(v) => {
                let c = cases_of(&v);
                let met = registered(id) == Some(v.as_str());
                (v, met, c)
            }
            Err(e) => (e, false, 0),
        },
        Some(Err(_)) => ("the golden did not pass".to_owned(), false, 0),
        None => ("the golden did not run".to_owned(), false, 0),
    };
    let mut out = vec![
        row("pin", m.pin.clone(), m.pin_ok),
        row("origin_blobs", blobs, every(&|f| f.blob_ok)),
        row(
            "patches_named",
            format!(
                "{}/{}",
                files.iter().map(|f| f.patches_named).sum::<usize>(),
                files.iter().map(|f| f.edits.len()).sum::<usize>()
            ),
            every(&|f| f.patches_named == f.edits.len()),
        ),
        row(
            "replay",
            format!("{}/{n}", count(&|f| f.replay_ok)),
            every(&|f| f.replay_ok),
        ),
        row(
            "header",
            format!("{}/{n}", count(&|f| f.header_ok)),
            every(&|f| f.header_ok),
        ),
        row(
            "excluded_lines",
            survivors,
            every(&|f| f.survivors == Some(0)),
        ),
        row(
            "golden",
            m.golden.clone(),
            matches!(m.golden_run, Some(Ok(_))),
        ),
        row("golden_cases", cases, cases_met),
    ];
    let generator = format!("{id}/origin_generator");
    if let Some(g) = o.generators.iter().find(|g| g.id == generator) {
        out.push((g.id.clone(), g.stdout_blake3.clone(), g.met));
    }
    for (lift, name, test, marker) in SUPPORTING {
        if lift == id.as_str() {
            let (value, met) = supporting_result(root, m, opts, test, marker);
            out.push(row(name, value, met));
        }
    }
    (out, compared)
}

/// Give a control's scratch tree the clean run's origin mirrors through git alternates: a control reads the objects the
/// clean run fetched (and verified at the pin) instead of fetching the origin again. A scratch mirror already there is
/// left alone; nothing is deleted.
pub fn seed_mirrors(git: &Git, root: &Path, scratch: &Path) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(root.join(ORIGINS)) else {
        return Ok(());
    };
    let mut mirrors: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("HEAD").is_file())
        .collect();
    mirrors.sort();
    for from in mirrors {
        let Some(name) = from.file_name() else {
            continue;
        };
        let to = scratch.join(ORIGINS).join(name);
        if to.join("HEAD").is_file() {
            continue;
        }
        let objects = fs::canonicalize(from.join("objects"))
            .map_err(|e| format!("{}: {e}", from.join("objects").display()))?;
        let format = git_text(git, &from, &["rev-parse", "--show-object-format"])
            .unwrap_or_else(|_| "sha1".to_owned());
        fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
        git_text(
            git,
            &to,
            &[
                "init",
                "--quiet",
                "--bare",
                &format!("--object-format={format}"),
            ],
        )?;
        let info = to.join("objects").join("info");
        fs::create_dir_all(&info).map_err(|e| format!("{}: {e}", info.display()))?;
        fs::write(info.join("alternates"), format!("{}\n", objects.display()))
            .map_err(|e| format!("{}: {e}", info.display()))?;
    }
    Ok(())
}

/// GATE-LIFT-01's measurement document (BD-446; B3D-WP-00-12 (2)) from the clean run's outcome `o` at `active`:
/// [`measure_inputs`], [`THRESHOLDS`] and each measured lift's registered denominators, [`lift_results`] per measured
/// lift by id, the planted `fixtures` as controls (each applied to a scratch copy and checked by `invoke`, with the clean
/// run's origin mirrors, [`seed_mirrors`]), `n` the golden cases compared, `n_eff` null and `synthetic` false. A
/// measured lift left `unchecked` (an origin or golden that could not be reached) measures nothing: no document.
pub fn gate_measure(
    root: &Path,
    o: &Outcome,
    active: Milestone,
    opts: &Options,
    fixtures: &[&str],
    invoke: &controls::Invoke<'_>,
) -> Result<MeasureDoc, String> {
    let rows = measured_rows(o, active);
    if rows.is_empty() {
        return Err(format!(
            "no [[lift]] row unlocks at or before {active}: nothing to measure"
        ));
    }
    let unchecked: Vec<&str> = rows
        .iter()
        .filter(|m| status_of(o, &m.id) == Some("unchecked"))
        .map(|m| m.id.as_str())
        .collect();
    if !unchecked.is_empty() {
        return Err(format!(
            "{} unchecked (an origin or golden could not be reached), which measures nothing",
            unchecked.join(", ")
        ));
    }
    let mut specs: Vec<(&str, u16)> = fixtures.iter().map(|f| (*f, LIFT_DRIFT)).collect();
    if active >= Milestone::M1 {
        // A deleted or deferred row must not turn a partial replay into a pass.
        for id in DENOMINATORS.iter().map(|(id, _)| *id).chain(["L-05"]) {
            if !rows.iter().any(|m| m.id == id) {
                return Err(format!(
                    "GATE-LIFT-01 at {active} is missing required lift {id}"
                ));
            }
        }
        specs.extend(L05_CONTROLS.map(|id| (id, LIFT_DRIFT)));
    }
    let mut results = Vec::new();
    let mut n = 0;
    for m in &rows {
        let (r, compared) = lift_results(root, o, m, opts);
        results.extend(r);
        // L-08 uses upstream BLAKE3 vectors. The other six corpora must
        // carry generator provenance even if inputs.json goes missing.
        if active >= Milestone::M1 && m.id != "L-08" {
            let key = format!("{}/origin_generator", m.id);
            let generator = o.generators.iter().find(|g| g.id == key);
            results.push((
                format!("{}/generator_argv", m.id),
                generator.map(|g| g.argv.clone()).unwrap_or_default(),
                generator.is_some_and(|g| g.met && !g.argv.is_empty()),
            ));
        }
        n += compared;
    }
    let mut thresholds: Vec<(String, String)> = THRESHOLDS
        .iter()
        .map(|t| ((*t).to_owned(), "0".to_owned()))
        .collect();
    for m in &rows {
        thresholds.push((
            format!("{}/golden_cases", m.id),
            registered(&m.id).unwrap_or("none registered").to_owned(),
        ));
    }
    let seeded = |scratch: &Path, args: &[String]| {
        seed_mirrors(&opts.git, root, scratch)?;
        invoke(scratch, args)
    };
    let controls = controls::run(root, "check-lifts", &specs, &seeded)?;
    Ok(MeasureDoc {
        inputs: measure_inputs(root, o, active),
        thresholds,
        results,
        controls,
        n,
        n_eff: None,
        synthetic: false,
        ..MeasureDoc::default()
    })
}

/// [`controls::spawn`] for check-lifts with `CARGO_TARGET_DIR` at the scratch tree's own `target/`: a golden a control
/// runs is built from the scratch's sources, never a test binary another tree left in a shared target directory (cargo
/// gives the same layout the same package hash).
fn spawn_isolated(
    exe: &Path,
) -> impl Fn(&Path, &[String]) -> Result<controls::Output, String> + '_ {
    move |scratch: &Path, args: &[String]| {
        let out = Command::new(exe)
            .arg("check-lifts")
            .args(args)
            .current_dir(scratch)
            .env_remove(gates::MEASURE_ENV)
            .env("CARGO_TARGET_DIR", scratch.join("target"))
            .env("CARGO_BUILD_BUILD_DIR", scratch.join("target"))
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("cannot run `{}`: {e}", exe.display()))?;
        Ok(controls::Output {
            exit: gates::exit_code(&out.status),
            stdout: out.stdout,
            stderr: out.stderr,
        })
    }
}

// ------------------------------------------------------------------------------------------------ the command

pub const USAGE: &str =
    "usage: xtask check-lifts [--root DIR] [--origin DIR] [--offline] [--json] [--lift ID]...";

/// `check-lifts` arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub root: PathBuf,
    pub json: bool,
    /// `--offline`: git may use the file protocol only.
    pub offline: bool,
    pub origin: Option<PathBuf>,
    /// `--lift`: check only these rows.
    pub only: Vec<String>,
}

pub fn parse_args(args: &[String]) -> Option<Args> {
    let mut a = Args {
        root: PathBuf::from("."),
        json: false,
        offline: false,
        origin: None,
        only: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(x) = it.next() {
        match (x.as_str(), it.as_slice().first()) {
            ("--json", _) => a.json = true,
            ("--offline", _) => a.offline = true,
            ("--root", Some(v)) => {
                a.root = PathBuf::from(v);
                it.next();
            }
            ("--origin", Some(v)) => {
                a.origin = Some(PathBuf::from(v));
                it.next();
            }
            ("--lift", Some(v)) => {
                a.only.push(v.clone());
                it.next();
            }
            _ => return None,
        }
    }
    Some(a)
}

/// What check-lifts prints for an outcome: (exit, stdout, stderr).
pub fn render(o: &Outcome, json: bool) -> (u8, String, String) {
    let out = if json {
        format!("{}\n", String::from_utf8_lossy(&json_report(o)))
    } else {
        report(o)
    };
    let err = o
        .findings
        .iter()
        .map(|f| format!("check-lifts: {f}\n"))
        .collect();
    (o.exit(), out, err)
}

/// Read the check's inputs under `a.root` and judge them: (exit, stdout, stderr) as check-lifts prints them, with the
/// outcome and the active milestone when the inputs loaded. Under GATE-LIFT-01 (`gate`) a measured lift whose pin is
/// not retrievable is also refused 529 ([`gate_findings`]).
pub fn run(
    a: &Args,
    opts: &Options,
    gate: bool,
) -> (u8, String, String, Option<(Outcome, Milestone)>) {
    let root = &a.root;
    let read = |rel: &str| {
        fs::read(root.join(rel))
            .map_err(|e| format!("check-lifts: `{}`: {e}", root.join(rel).display()))
    };
    let (registry, stack_bytes, allow) = match (
        read(REGISTRY),
        read(stack::LOCK),
        read(allowlist::ALLOWLIST_TOML),
    ) {
        (Ok(a), Ok(b), Ok(c)) => (a, b, c),
        (a, b, c) => {
            let err = [a.err(), b.err(), c.err()]
                .into_iter()
                .flatten()
                .map(|e| format!("{e}\n"))
                .collect();
            return (5, String::new(), err, None);
        }
    };
    let active = match allowlist::parse_allowlist(allowlist::ALLOWLIST_TOML, &allow) {
        Ok(f) => f.active,
        Err(e) => return (e.exit(), String::new(), format!("check-lifts: {e}\n"), None),
    };
    if let Ok(reg) = parse(&registry)
        && let Some(id) = a
            .only
            .iter()
            .find(|id| !reg.lifts.iter().any(|l| l.id == **id))
    {
        return (
            2,
            String::new(),
            format!("check-lifts: --lift {id}: no [[lift]] row has this id\n{USAGE}\n"),
            None,
        );
    }
    let mut o = evaluate_rows(root, &registry, &stack_bytes, active, opts, &a.only);
    if gate {
        o.findings.extend(gate_findings(&o, active));
    }
    let (code, out, err) = render(&o, a.json);
    (code, out, err, Some((o, active)))
}

/// check-lifts over `args` with `golden` running the goldens: (exit, stdout, stderr). With `measure` set (the
/// `FFOREST_GATE_MEASURE` path) it also writes GATE-LIFT-01's measurement document there, the planted `fixtures`
/// checked by `invoke`, and adds one summary line to stderr; a run that leaves a measured lift `unchecked`, or narrows
/// the check with `--lift`, writes none (the recorder then refuses 240) and exits nonzero.
pub fn command_at(
    args: &[String],
    measure: Option<&Path>,
    golden: GoldenFn,
    invoke: &controls::Invoke<'_>,
    fixtures: &[&str],
) -> (u8, String, String) {
    let Some(a) = parse_args(args) else {
        return (2, String::new(), format!("{USAGE}\n"));
    };
    let mut git = Git::default();
    if a.offline {
        git.allow_protocol = Some("file".to_owned());
    }
    let opts = Options {
        git,
        origin: a.origin.clone(),
        golden,
    };
    let (code, out, mut err, checked) = run(&a, &opts, measure.is_some());
    let (Some(path), Some((o, active))) = (measure, checked) else {
        return (code, out, err);
    };
    let measured = if a.only.is_empty() {
        gate_measure(&a.root, &o, active, &opts, fixtures, invoke).and_then(|doc| {
            controls::write(path, &doc)?;
            Ok(controls::summary("check-lifts", &doc))
        })
    } else {
        Err("--lift narrows the check, and GATE-LIFT-01 measures every unlocked lift".to_owned())
    };
    match measured {
        Ok(line) => {
            err.push_str(&line);
            err.push('\n');
            (code, out, err)
        }
        Err(e) => {
            err.push_str(&format!(
                "check-lifts: gate measure: {e}; no measurement document\n"
            ));
            (if code == 0 { 5 } else { code }, out, err)
        }
    }
}

/// Per `(workspace manifest, crate)`: the compiled lib test executable and its manifest dir, or None.
type ExeCache = std::cell::RefCell<BTreeMap<(PathBuf, String), Option<(PathBuf, PathBuf)>>>;

/// Compile the `--lib` test executable for `(manifest, krate)` once and return `(exe, manifest_dir)` (or None if
/// Cargo's JSON output yields no lib test artifact, in which case callers fall back to [`cargo_golden`]).
fn build_lib_test_exe(manifest: &Path, krate: &str) -> Result<Option<(PathBuf, PathBuf)>, Check> {
    let mut cmd = Command::new("cargo");
    golden_build(&mut cmd, krate);
    cmd.args([
        "--lib",
        "--no-run",
        "-p",
        krate,
        "--locked",
        "--message-format=json",
        "--manifest-path",
    ])
    .arg(manifest);
    let (code, output) = run_with_deadline(cmd, GOLDEN_DEADLINE)
        .map_err(|e| Check::Unchecked(format!("cargo test --no-run for the golden: {e}")))?;
    if code != Some(0) {
        let mut msg = String::new();
        for line in output.lines() {
            if let Ok(v) = p8::parse_lenient(line.as_bytes())
                && v.get("reason").and_then(p8::Value::as_str) == Some("compiler-message")
                && let Some(r) = v
                    .get("message")
                    .and_then(|m| m.get("rendered"))
                    .and_then(p8::Value::as_str)
            {
                msg.push_str(r);
            }
        }
        let detail = if msg.is_empty() { output } else { msg };
        let tail: Vec<&str> = detail
            .lines()
            .filter(|l| !l.trim().is_empty())
            .rev()
            .take(4)
            .collect();
        let tail: String = tail.into_iter().rev().collect::<Vec<_>>().join(" | ");
        return Err(cargo_failed(
            code,
            format!("cargo test failed before the golden ran: {tail}"),
        ));
    }
    for line in output.lines() {
        let Ok(v) = p8::parse_lenient(line.as_bytes()) else {
            continue;
        };
        if v.get("reason").and_then(p8::Value::as_str) != Some("compiler-artifact") {
            continue;
        }
        let is_test = v
            .get("profile")
            .and_then(|p| p.get("test"))
            .and_then(|b| matches!(b, p8::Value::Bool(true)).then_some(true))
            .unwrap_or(false);
        let is_lib = v
            .get("target")
            .and_then(|t| t.get("kind"))
            .and_then(p8::Value::as_array)
            .is_some_and(|ks| ks.iter().any(|k| k.as_str() == Some("lib")));
        if is_test
            && is_lib
            && let Some(exe) = v.get("executable").and_then(p8::Value::as_str)
        {
            let mdir = v
                .get("manifest_path")
                .and_then(p8::Value::as_str)
                .and_then(|p| Path::new(p).parent())
                .map(Path::to_path_buf)
                .unwrap_or_else(|| manifest.parent().unwrap_or(Path::new(".")).to_path_buf());
            return Ok(Some((PathBuf::from(exe), mdir)));
        }
    }
    Ok(None)
}

/// `xtask check-lifts [--root DIR] [--origin DIR] [--offline] [--json] [--lift ID]...`: 0 clean, 8 on any 519/525/529,
/// 5 when an origin or golden could not be reached or an input is unreadable, 2 usage. With `FFOREST_GATE_MEASURE` set
/// (under `xtask gate record`, BD-446) it also writes GATE-LIFT-01's measurement document for the allowlist's active
/// milestone ([`command_at`]); its controls run as child processes of this executable.
pub fn check_command(args: &[String]) -> u8 {
    let measure = std::env::var_os(gates::MEASURE_ENV).map(PathBuf::from);
    let exe = std::env::current_exe().map_err(|e| e.to_string());
    let spawn = exe.as_deref().ok().map(spawn_isolated);
    let missing = |_: &Path, _: &[String]| -> Result<controls::Output, String> {
        Err(format!(
            "the running xtask cannot be located: {}",
            exe.as_ref().err().map_or("", String::as_str)
        ))
    };
    let invoke: &controls::Invoke<'_> = match &spawn {
        Some(s) => s,
        None => &missing,
    };
    let exe_cache: ExeCache = std::cell::RefCell::new(BTreeMap::new());
    let cached_golden = |manifest: &Path, krate: &str, golden: &str, extra: &[&str]| {
        let key = (manifest.to_path_buf(), krate.to_owned());
        let cached = if let Some(hit) = exe_cache.borrow().get(&key) {
            hit.clone()
        } else {
            let built = build_lib_test_exe(manifest, krate)?;
            exe_cache.borrow_mut().insert(key, built.clone());
            built
        };
        // Under rch on a workstation the build ran on a worker, so the executable it reports is not on this machine:
        // run the golden through `cargo test` instead, as the runner routes it.
        if let Some((bin, mdir)) = cached.filter(|(bin, _)| bin.is_file()) {
            let mut cmd = Command::new(&bin);
            cmd.args(["--exact", golden, "--show-output"])
                .args(extra)
                .current_dir(&mdir)
                .env("CARGO_MANIFEST_DIR", &mdir);
            let (code, output) = run_with_deadline(cmd, GOLDEN_DEADLINE)
                .map_err(|e| Check::Unchecked(format!("golden test binary: {e}")))?;
            let ok = code == Some(0);
            return match golden_verdict(ok, &output, golden) {
                Ok(()) => Ok(output),
                Err(ref msg) if ok && msg.starts_with("no test ran:") => {
                    cargo_golden(manifest, krate, golden, extra)
                }
                Err(msg) => Err(Check::Refused(msg)),
            };
        }
        cargo_golden(manifest, krate, golden, extra)
    };
    let (code, out, err) = command_at(
        args,
        measure.as_deref(),
        &cached_golden,
        invoke,
        &GATE_CONTROLS,
    );
    print!("{out}");
    eprint!("{err}");
    code
}

#[cfg(test)]
pub(crate) mod tests;
