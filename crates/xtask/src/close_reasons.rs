//! `xtask check-close-reasons` (§0.4, §6 lesson L5, BD-009; B3D-WP-00-15): every closed bead's close reason is its
//! own evidence.
//!
//! The check reads `.beads/issues.jsonl` (br's export; never edited) and, of each line, exactly `id`, `external_ref`
//! (the plan BeadId `BD-nnn`), `status` and `close_reason`. Open rows pass unchecked. A closed row's reason must start
//! with one evidence token (free text may follow after whitespace):
//!
//! - `gate=<GateRecordId>`: 64 lowercase hex digits naming an export `docs/delivery/gates/<GATE>/<id>.json` that passes
//!   [`gates::verify_record`], whose `bead` equals the row's `external_ref`, whose (gate, milestone, scope) is a
//!   registered run in `registries/gates.toml`, and whose verdict closes that run (§36.1, the rule of
//!   [`gates::closure_lines`]): Pass, or NotApplicable with the run's predeclared applicability and the record's
//!   evidence. Fail, Pending and Indeterminate keep the run open; a Fail with a fired kill closes only through its
//!   verified fallback (BD-733), not through this token. Every failure here refuses FFOREST-REF-240
//!   GateRecordRejected.
//! - `output=<hex> command=<argv JSON>`: a 16–64-digit lowercase-hex prefix naming exactly one file under
//!   `docs/delivery/artifacts/`, named by the full 64-hex plain BLAKE3 of its bytes (re-hashed here), then one space
//!   and a nonempty JSON array of strings.
//!
//! Every other failure (a malformed reason, uppercase hex, a missing or ambiguous or mismatched artifact, a bad argv,
//! missing evidence, two reasons equal after lower-casing and collapsing whitespace) exits 8 with no FFOREST code
//! (§0.4), naming the row, or both rows of a duplicate. Exit 5 when the tracker cannot be read, 2 on usage.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::gates::{self, GateDef, Verdict};
use crate::{blake3, p8};

pub const ISSUES: &str = ".beads/issues.jsonl";
pub const ARTIFACTS: &str = "docs/delivery/artifacts";
/// Verification failure (spine §S10).
pub const EXIT_CODE: u8 = 8;
/// The refusal every `gate=` failure carries (B3D-WP-00-15 (5)).
pub const GATE_REFUSAL: &str = "FFOREST-REF-240 GateRecordRejected";
pub const USAGE: &str = "usage: xtask check-close-reasons [--root DIR] [--issues PATH]";

/// The four fields the check reads of one tracker row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// br's id (`ff-bd-023-6o1`), used only to name the row.
    pub id: String,
    /// The plan BeadId `BD-nnn` from `external_ref`; None when absent or not `BD-` followed by digits.
    pub bead: Option<String>,
    /// `external_ref` as written, for the note on a row without a BeadId.
    pub external_ref: Option<String>,
    pub closed: bool,
    pub reason: String,
}

impl Row {
    fn name(&self) -> String {
        format!(
            "{} ({})",
            self.id,
            self.bead.as_deref().unwrap_or("no plan BeadId")
        )
    }
}

/// A parsed evidence token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evidence {
    Gate(String),
    Output { prefix: String, argv: Vec<String> },
}

/// One failure: the rows it names, whether it is a `gate=` refusal (FFOREST-REF-240), and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub rows: Vec<String>,
    pub gate: bool,
    pub message: String,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.gate {
            write!(f, "{GATE_REFUSAL}: ")?;
        }
        write!(f, "{}: {}", self.rows.join(" and "), self.message)
    }
}

/// The tracker cannot be read or decoded (exit 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError(pub String);

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub rows: usize,
    pub closed: usize,
    /// One line per closed row that passed.
    pub passed: Vec<String>,
    pub failures: Vec<Failure>,
    /// `<id> (external_ref …)` for each row whose `external_ref` is not a plan BeadId (reported on one line; not a
    /// failure by itself).
    pub notes: Vec<String>,
}

fn is_plan_bead(s: &str) -> bool {
    s.strip_prefix("BD-")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Decode br's JSONL export, keeping only `id`, `external_ref`, `status` and `close_reason`.
pub fn parse_rows(file: &str, text: &str) -> Result<Vec<Row>, LoadError> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v = p8::parse_lenient(line.as_bytes())
            .map_err(|e| LoadError(format!("{file}:{}: {e}", i + 1)))?;
        let s = |k: &str| v.get(k).and_then(p8::Value::as_str).map(str::to_owned);
        let id = s("id")
            .filter(|x| !x.is_empty())
            .ok_or_else(|| LoadError(format!("{file}:{}: a row has no `id`", i + 1)))?;
        let external_ref = s("external_ref");
        out.push(Row {
            id,
            bead: external_ref.clone().filter(|x| is_plan_bead(x)),
            external_ref,
            closed: s("status").as_deref() == Some("closed"),
            reason: s("close_reason").unwrap_or_default(),
        });
    }
    Ok(out)
}

/// Case and whitespace normalisation for the duplicate check: lower-case, runs of whitespace to one space, trimmed.
pub fn normalise(reason: &str) -> String {
    reason
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// The digest's defect, if any: not 16–64 (or exactly 64 for a GateRecordId) lowercase hex digits.
fn digest_defect(
    token: &str,
    what: &str,
    lengths: std::ops::RangeInclusive<usize>,
) -> Option<String> {
    let want = if lengths.start() == lengths.end() {
        format!("{}", lengths.start())
    } else {
        format!("{}-{}", lengths.start(), lengths.end())
    };
    if token.bytes().any(|b| b.is_ascii_uppercase()) && token.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Some(format!(
            "malformed reason: {what} `{token}` has uppercase hex; digests are lowercase hex only"
        ));
    }
    if !token
        .bytes()
        .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Some(format!(
            "malformed reason: {what} `{token}` is not lowercase hex"
        ));
    }
    if !lengths.contains(&token.len()) {
        return Some(format!(
            "malformed reason: {what} has {} hex digits, not {want}",
            token.len()
        ));
    }
    None
}

/// The JSON array at the start of `s` (brackets matched outside strings) and the text after it.
fn split_array(s: &str) -> Option<(&str, &str)> {
    if !s.starts_with('[') {
        return None;
    }
    let (mut depth, mut in_str, mut escaped) = (0usize, false, false);
    for (i, c) in s.char_indices() {
        if in_str {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '[' | '{' => depth += 1,
            ']' | '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some((&s[..=i], &s[i + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

fn token(s: &str) -> (&str, &str) {
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    (&s[..end], &s[end..])
}

/// Parse a close reason's leading evidence token (§0.4); the error says what is wrong.
pub fn parse_reason(reason: &str) -> Result<Evidence, String> {
    if reason.trim().is_empty() {
        return Err("missing evidence: the close reason is empty".to_owned());
    }
    if let Some(rest) = reason.strip_prefix("gate=") {
        let (id, _) = token(rest);
        if let Some(d) = digest_defect(id, "gate= GateRecordId", 64..=64) {
            return Err(d);
        }
        return Ok(Evidence::Gate(id.to_owned()));
    }
    if let Some(rest) = reason.strip_prefix("output=") {
        let (prefix, after) = token(rest);
        if let Some(d) = digest_defect(prefix, "output= digest", 16..=64) {
            return Err(d);
        }
        let Some(json) = after.strip_prefix(" command=") else {
            return Err(format!(
                "bad argv: `output={prefix}` must be followed by one space and `command=<nonempty argv JSON array>`"
            ));
        };
        let Some((array, tail)) = split_array(json) else {
            return Err("bad argv: command= is not a JSON array".to_owned());
        };
        if !tail.is_empty() && !tail.starts_with(char::is_whitespace) {
            return Err(format!(
                "bad argv: `{tail}` follows the argv array without a space"
            ));
        }
        let v = p8::parse_lenient(array.as_bytes())
            .map_err(|e| format!("bad argv: command= is not JSON: {e}"))?;
        let items = v
            .as_array()
            .ok_or("bad argv: command= is not a JSON array")?;
        if items.is_empty() {
            return Err("bad argv: command= is an empty array".to_owned());
        }
        let argv = items
            .iter()
            .map(|x| x.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()
            .ok_or("bad argv: command= holds a non-string element")?;
        return Ok(Evidence::Output {
            prefix: prefix.to_owned(),
            argv,
        });
    }
    Err(
        "missing evidence: the reason starts with neither `gate=<GateRecordId>` nor `output=<hex> command=<argv JSON>`"
            .to_owned(),
    )
}

/// The export `docs/delivery/gates/<GATE>/<id>.json`, if exactly one exists.
fn find_export(root: &Path, id: &str) -> Result<PathBuf, String> {
    let dir = root.join(gates::EXPORT_DIR);
    let mut found: Vec<PathBuf> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join(format!("{id}.json")))
        .filter(|p| p.is_file())
        .collect();
    found.sort();
    match found.len() {
        0 => Err(format!(
            "gate={id} names no exported record {}/<GATE>/{id}.json",
            gates::EXPORT_DIR
        )),
        1 => Ok(found.remove(0)),
        _ => Err(format!(
            "gate={id} is exported under several gates: {}",
            found
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn resolve_gate(
    root: &Path,
    id: &str,
    row: &Row,
    registry: &Result<Vec<GateDef>, String>,
) -> Result<String, String> {
    let path = find_export(root, id)?;
    let rec = gates::verify_record(&path)
        .map_err(|e| format!("gate={id}: the record fails verification: {}", e.message))?;
    match &row.bead {
        Some(b) if *b == rec.bead => {}
        Some(b) => {
            return Err(format!(
                "gate={id}: the record is bead {}'s evidence, not this row's {b}",
                rec.bead
            ));
        }
        None => {
            return Err(format!(
                "gate={id}: the row has no plan BeadId (external_ref), so the record (bead {}) cannot be its own",
                rec.bead
            ));
        }
    }
    let rows = registry.as_ref().map_err(|e| format!("gate={id}: {e}"))?;
    let Some(run) = rows
        .iter()
        .filter(|g| g.id == rec.gate)
        .flat_map(|g| g.runs.iter())
        .find(|r| r.milestone == rec.milestone && r.scope == rec.scope)
    else {
        return Err(format!(
            "gate={id}: ({}, {}, {}) is not a registered run in {}",
            rec.gate,
            rec.milestone,
            rec.scope,
            gates::GATES_TOML
        ));
    };
    let closes = match rec.verdict {
        Verdict::Pass => true,
        Verdict::NotApplicable => {
            run.applicability.is_some() && rec.applicability_evidence.is_some()
        }
        Verdict::Fail | Verdict::Pending | Verdict::Indeterminate => false,
    };
    if !closes {
        return Err(format!(
            "gate={id}: run {} is {}, which does not close ({}, {}, {}); only Pass, or NotApplicable with \
             predeclared applicability and evidence, closes a bead (§36.1; a Fail with a fired kill closes through \
             its verified fallback, BD-733)",
            rec.run, rec.verdict, rec.gate, rec.milestone, rec.scope
        ));
    }
    Ok(format!(
        "gate {} {} {} run {} {}",
        rec.gate, rec.milestone, rec.scope, rec.run, rec.verdict
    ))
}

fn resolve_output(root: &Path, prefix: &str) -> Result<String, String> {
    let dir = root.join(ARTIFACTS);
    let mut names: Vec<String> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with(prefix))
        .collect();
    names.sort();
    let name = match names.as_slice() {
        [] => {
            return Err(format!(
                "missing artifact: no file under {ARTIFACTS}/ starts with output={prefix}"
            ));
        }
        [one] => one,
        many => {
            return Err(format!(
                "ambiguous artifact: output={prefix} names {} files under {ARTIFACTS}/: {}",
                many.len(),
                many.join(", ")
            ));
        }
    };
    let bytes = fs::read(dir.join(name))
        .map_err(|e| format!("missing artifact: {ARTIFACTS}/{name}: {e}"))?;
    let hash = blake3::hash_bytes(&bytes).to_hex();
    if *name != hash {
        return Err(format!(
            "mismatched artifact: {ARTIFACTS}/{name} hashes to {hash}, not its name (plain BLAKE3 of its bytes)"
        ));
    }
    Ok(format!("{ARTIFACTS}/{name}"))
}

/// Check `rows` against the evidence under `root`.
pub fn check_rows(root: &Path, rows: &[Row]) -> Outcome {
    let mut o = Outcome {
        rows: rows.len(),
        ..Outcome::default()
    };
    let registry = fs::read(root.join(gates::GATES_TOML))
        .map_err(|e| format!("{}: {e}", gates::GATES_TOML))
        .and_then(|b| gates::parse_gates(gates::GATES_TOML, &b).map_err(|e| e.message));
    let mut seen: BTreeMap<String, Vec<&Row>> = BTreeMap::new();
    for row in rows {
        if row.bead.is_none() {
            o.notes.push(format!(
                "{} (external_ref {})",
                row.id,
                row.external_ref
                    .as_deref()
                    .map_or_else(|| "absent".to_owned(), |x| format!("`{x}`"))
            ));
        }
        if !row.closed {
            continue;
        }
        o.closed += 1;
        let norm = normalise(&row.reason);
        if !norm.is_empty() {
            seen.entry(norm).or_default().push(row);
        }
        let fail = |gate: bool, message: String| Failure {
            rows: vec![row.name()],
            gate,
            message,
        };
        match parse_reason(&row.reason) {
            Err(m) => o.failures.push(fail(false, m)),
            Ok(Evidence::Gate(id)) => match resolve_gate(root, &id, row, &registry) {
                Ok(what) => o.passed.push(format!("{}: {what}", row.name())),
                Err(m) => o.failures.push(fail(true, m)),
            },
            Ok(Evidence::Output { prefix, argv }) => match resolve_output(root, &prefix) {
                Ok(path) => {
                    o.passed
                        .push(format!("{}: {path} from {}", row.name(), argv.join(" ")))
                }
                Err(m) => o.failures.push(fail(false, m)),
            },
        }
    }
    for (norm, group) in seen {
        if group.len() > 1 {
            o.failures.push(Failure {
                rows: group.iter().map(|r| r.name()).collect(),
                gate: false,
                message: format!(
                    "duplicate close reason after case and whitespace normalisation (L5: one piece of evidence per \
                     bead): `{norm}`"
                ),
            });
        }
    }
    o
}

/// Read the tracker (`issues`, else `<root>/.beads/issues.jsonl`) and check it.
pub fn check(root: &Path, issues: Option<&Path>) -> Result<Outcome, LoadError> {
    let path = issues.map_or_else(|| root.join(ISSUES), Path::to_path_buf);
    let text =
        fs::read_to_string(&path).map_err(|e| LoadError(format!("{}: {e}", path.display())))?;
    let rows = parse_rows(&path.display().to_string(), &text)?;
    Ok(check_rows(root, &rows))
}

/// `xtask check-close-reasons [--root DIR] [--issues PATH]`.
pub fn check_command(args: &[String]) -> u8 {
    let (mut root, mut issues) = (PathBuf::from("."), None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (a.as_str(), it.next()) {
            ("--root", Some(v)) => root = PathBuf::from(v),
            ("--issues", Some(v)) => issues = Some(PathBuf::from(v)),
            _ => {
                eprintln!("{USAGE}");
                return 2;
            }
        }
    }
    let o = match check(&root, issues.as_deref()) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("check-close-reasons: {e}");
            return 5;
        }
    };
    if !o.notes.is_empty() {
        println!(
            "check-close-reasons: note: {} rows have no plan BeadId (external_ref is not BD-<digits>): {}",
            o.notes.len(),
            o.notes.join(", ")
        );
    }
    for p in &o.passed {
        println!("check-close-reasons: pass {p}");
    }
    for f in &o.failures {
        eprintln!("check-close-reasons: {f}");
    }
    println!(
        "check-close-reasons: {} rows, {} closed: {} pass, {} failures; {} open rows unchecked",
        o.rows,
        o.closed,
        o.passed.len(),
        o.failures.len(),
        o.rows - o.closed
    );
    if o.failures.is_empty() { 0 } else { EXIT_CODE }
}

#[cfg(test)]
mod tests;
