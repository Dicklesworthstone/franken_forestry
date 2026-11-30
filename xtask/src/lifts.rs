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

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::allowlist::{self, ClosureId};
use crate::contracts::{Citation, CitationSource};
use crate::gates::Milestone;
use crate::pins::{self, Check, Git};
use crate::stack::{self, FoundationRow, GitObjectId, GitPin, Retrieval};
use crate::toml::{self, Table, Value};
use crate::{blake3, p8, sha256};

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

/// The repository-relative directory of `krate` and of its workspace (the closure root holding `<krate>/Cargo.toml`).
pub fn crate_location(root: &Path, krate: &str) -> Option<(String, String)> {
    ClosureId::ALL.iter().find_map(|c| {
        let r = c.root()?;
        let dir = if r.is_empty() {
            krate.to_owned()
        } else {
            format!("{r}/{krate}")
        };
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
    if let Some(n) = lines
        .iter()
        .filter_map(|(_, o)| *o)
        .find(|n| excluded.iter().any(|r| r.0 <= *n && *n <= r.1))
    {
        return Err(format!(
            "origin line {n} lies in an excluded range but survives the patches"
        ));
    }
    Ok((target, lines.into_iter().flat_map(|(l, _)| l).collect()))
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

/// Fill `mirror` (a bare repository, created if missing) with `pin.commit` from the pin's Retrieval.
pub fn fill_mirror(git: &Git, root: &Path, mirror: &Path, pin: &GitPin) -> Result<(), Check> {
    let commit = pins::hex_id(&pin.commit);
    if !mirror.join("HEAD").is_file() {
        fs::create_dir_all(mirror)
            .map_err(|e| Check::Refused(format!("{}: {e}", mirror.display())))?;
        let format = if matches!(pin.commit, GitObjectId::Sha256(_)) {
            "--object-format=sha256"
        } else {
            "--object-format=sha1"
        };
        git_text(git, mirror, &["init", "--quiet", "--bare", format]).map_err(Check::Refused)?;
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
            git_text(git, mirror, &["fetch", "--quiet", remote, &spec]).map_err(|e| {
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

/// Runs a golden: `(workspace manifest, crate, golden test name)`.
pub type GoldenFn<'a> = &'a dyn Fn(&Path, &str, &str) -> Result<(), Check>;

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

fn run_with_deadline(mut cmd: Command, deadline: Duration) -> Result<(bool, String), String> {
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
    Ok((
        status.success(),
        String::from_utf8_lossy(&output).into_owned(),
    ))
}

/// The real golden: `cargo test -p <crate> --locked --manifest-path <ws> -- --exact <golden>`. `cargo` is resolved
/// on PATH, never from `$CARGO` (an absolute toolchain path): on a workstation that is the rch shim, on a build worker
/// the worker's own cargo.
pub fn cargo_golden(manifest: &Path, krate: &str, golden: &str) -> Result<(), Check> {
    let mut cmd = Command::new("cargo");
    cmd.args(["test", "-p", krate, "--locked", "--manifest-path"])
        .arg(manifest)
        .args(["--", "--exact", golden]);
    let (ok, output) = run_with_deadline(cmd, GOLDEN_DEADLINE)
        .map_err(|e| Check::Unchecked(format!("cargo test for the golden: {e}")))?;
    golden_verdict(ok, &output, golden).map_err(Check::Refused)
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
    pub stdout_blake3: String,
    pub met: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub lifts: Vec<LiftStatus>,
    pub generators: Vec<GeneratorRow>,
    pub analogues: usize,
    pub patches: usize,
    pub notes: Vec<String>,
    pub findings: Vec<Finding>,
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

/// Replay one file of `row` from `objects`; the findings (519) of any difference.
fn replay_file(
    root: &Path,
    objects: &Path,
    git: &Git,
    row: &LiftRow,
    f: &LiftFile,
) -> Vec<Finding> {
    let rev = pins::hex_id(&row.rev);
    let at = format!("{} `{}` @ {rev}", row.id, f.path);
    let drift = |m: String| vec![finding(LIFT_DRIFT, &at, m)];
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
        Err(_) => {
            return drift(format!(
                "`{}` does not resolve at {rev} (a repository-root path, B3D-WP-14-01)",
                f.path
            ));
        }
    };
    let want = pins::hex_id(&f.blob);
    if blob != want {
        return drift(format!(
            "the origin file is blob {blob} at the pin, the row says {want}: an origin byte changed"
        ));
    }
    let origin = match git_bytes(git, objects, &["cat-file", "blob", &blob]) {
        Ok(b) => b,
        Err(e) => return drift(format!("cannot read blob {blob}: {e}")),
    };
    let licence = match git_bytes(
        git,
        objects,
        &["cat-file", "blob", &format!("{rev}:LICENSE")],
    ) {
        Ok(b) => sha256::hex(&b),
        Err(_) => return drift(format!("the origin has no LICENSE at {rev}")),
    };
    let mut patches = Vec::new();
    for e in &f.edits {
        let p = root.join(PATCHES).join(format!("{e}.patch"));
        match fs::read(&p) {
            Ok(b) if sha256::hex(&b) == *e => patches.push(b),
            Ok(b) => {
                return drift(format!(
                    "patch `{PATCHES}/{e}.patch` has SHA-256 {}: its bytes do not hash to its name",
                    sha256::hex(&b)
                ));
            }
            Err(err) => {
                return drift(format!(
                    "patch `{PATCHES}/{e}.patch` cannot be read ({err})"
                ));
            }
        }
    }
    let (target, bytes) = match replay(&origin, &patches, &f.excluded_ranges) {
        Ok(x) => x,
        Err(m) => return drift(m),
    };
    let mut out = Vec::new();
    match fs::read(root.join(&target)) {
        Ok(have) => {
            if let Some(off) = first_difference(&bytes, &have) {
                out.push(finding(
                    LIFT_DRIFT,
                    &at,
                    format!("`{target}` differs from the replayed origin at byte {off}: re-lift at the pin, or record the change as a new patch"),
                ));
            }
            let text = String::from_utf8_lossy(&have);
            let lines: Vec<&str> = text.split('\n').take(4).collect();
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
        }
        Err(e) => out.push(finding(
            LIFT_DRIFT,
            &at,
            format!("target file `{target}` cannot be read ({e})"),
        )),
    }
    out
}

/// Judge one lift row: its pin, replay of each file and its golden.
fn judge_lift(
    root: &Path,
    rows: &[FoundationRow],
    row: &LiftRow,
    opts: &Options,
) -> (LiftStatus, Vec<Finding>) {
    let rev = pins::hex_id(&row.rev);
    let status = |s: &'static str, note: String| LiftStatus {
        id: row.id.clone(),
        target: row.target.clone(),
        status: s,
        note,
    };
    let (base, objects, mut note): (&'static str, Option<PathBuf>, String) = match origin_pin(
        rows,
        &row.origin,
        &row.rev,
    ) {
        PinMatch::NoRow => (
            "candidate",
            opts.origin.clone(),
            format!(
                "no FMT-STACK-1 row for repo `{}` yet (FF-SIM-00 waits on the owner's commit and tree ids, B3D-WP-00-31)",
                row.origin
            ),
        ),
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
            return (status("refused", "rev is not the pin".into()), vec![f]);
        }
        PinMatch::Found(r, pin) if matches!(pin.retrieval, Retrieval::Unverified) => (
            "candidate",
            opts.origin.clone(),
            format!(
                "{} is a P-10 Unverified pin (local unpublished commit)",
                r.id
            ),
        ),
        PinMatch::Found(r, pin) => {
            let mirror = root.join(ORIGINS).join(format!("{}.git", row.origin));
            match fill_mirror(&opts.git, root, &mirror, pin) {
                Ok(()) => ("verified", Some(mirror), format!("{} retrievable", r.id)),
                Err(Check::Unchecked(m)) => return (status("unchecked", m), vec![]),
                Err(Check::Refused(m)) => {
                    let f = finding(UNRETRIEVABLE, format!("{} @ {rev} ({})", row.id, r.id), m);
                    return (status("refused", "origin unretrievable".into()), vec![f]);
                }
            }
        }
    };
    let Some(objects) = objects else {
        note.push_str("; origin objects unavailable (pass --origin <clone> to replay)");
        return (status(base, note), vec![]);
    };
    let mut findings = Vec::new();
    for f in &row.files {
        findings.extend(replay_file(root, &objects, &opts.git, row, f));
    }
    if !findings.is_empty() {
        return (
            status("refused", "bytes drifted; golden not run".into()),
            findings,
        );
    }
    let krate = row.target.split("::").next().unwrap_or("");
    let Some((_, ws)) = crate_location(root, krate) else {
        let f = finding(
            LIFT_DRIFT,
            &row.id,
            format!("target crate `{krate}` is not in the tree, so the golden cannot run"),
        );
        return (status("refused", "no target crate".into()), vec![f]);
    };
    match (opts.golden)(&root.join(&ws).join("Cargo.toml"), krate, &row.golden) {
        Ok(()) => {
            note.push_str(&format!(
                "; replayed {} files, header and golden `{}` agree",
                row.files.len(),
                row.golden
            ));
            (status(base, note), vec![])
        }
        Err(Check::Unchecked(m)) => (status("unchecked", m), vec![]),
        Err(Check::Refused(m)) => {
            let f = finding(LIFT_DRIFT, format!("{} golden `{}`", row.id, row.golden), m);
            (status("refused", "golden failed".into()), vec![f])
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
    let argv_ok = matches!(fields.get("argv"), Some(p8::Value::Array(a))
        if !a.is_empty() && a.iter().all(|v| matches!(v, p8::Value::Str(s) if !s.is_empty())));
    let field_errors: Vec<&str> = [
        (!argv_ok).then_some("argv is not a non-empty array of strings"),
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
    for row in &reg.lifts {
        let (st, f) = judge_lift(root, &rows, row, opts);
        o.patches += row.files.iter().map(|f| f.edits.len()).sum::<usize>();
        o.lifts.push(st);
        o.findings.extend(f);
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

/// `xtask check-lifts [--root DIR] [--origin DIR] [--offline] [--json]`: 0 clean, 8 on any 519/525/529, 5 when an
/// origin or golden could not be reached or an input is unreadable, 2 usage.
pub fn check_command(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let (mut json, mut git, mut origin) = (false, Git::default(), None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (a.as_str(), it.as_slice().first()) {
            ("--json", _) => json = true,
            ("--offline", _) => git.allow_protocol = Some("file".to_owned()),
            ("--root", Some(v)) => {
                root = PathBuf::from(v);
                it.next();
            }
            ("--origin", Some(v)) => {
                origin = Some(PathBuf::from(v));
                it.next();
            }
            _ => {
                eprintln!(
                    "usage: xtask check-lifts [--root DIR] [--origin DIR] [--offline] [--json]"
                );
                return 2;
            }
        }
    }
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
            for e in [a.err(), b.err(), c.err()].into_iter().flatten() {
                eprintln!("{e}");
            }
            return 5;
        }
    };
    let active = match allowlist::parse_allowlist(allowlist::ALLOWLIST_TOML, &allow) {
        Ok(f) => f.active,
        Err(e) => {
            eprintln!("check-lifts: {e}");
            return e.exit();
        }
    };
    let golden = cargo_golden;
    let opts = Options {
        git,
        origin,
        golden: &golden,
    };
    let o = evaluate(&root, &registry, &stack_bytes, active, &opts);
    if json {
        println!("{}", String::from_utf8_lossy(&json_report(&o)));
    } else {
        print!("{}", report(&o));
    }
    for f in &o.findings {
        eprintln!("check-lifts: {f}");
    }
    o.exit()
}

#[cfg(test)]
mod tests;
