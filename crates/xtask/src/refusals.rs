//! `registries/refusals.toml`, the one refusal registry (ADR-GUARD-01, INV-ENV-3; BD-006), its App. I import, and
//! `xtask check-refusals`.
//!
//! BD-006 seeds, for every App. I line, `code`, `name` (App. I's "Name and condition" text, verbatim), `exit`, `owner`
//! (App. I's § column), `alt_exits` and the retired pointer `retired_by`. The other seven fields (`retryable`,
//! `retry_after_s`, `fix_cmd`, `docs`, `what`, `fix_hint`, `alternatives`) belong to the owner beads (B3D-WP-00-07,
//! B3D-WP-09-12). The import leaves them absent and keeps them once written; check-refusals checks their types once
//! present and [`owned`] holds the completed rows to their rules. An absent `retryable` takes the §11.4 default: true on
//! exit 5 and false otherwise. A "refreshed 6" row is retryable once its owner bead writes `retryable = true`.

use crate::sha256;
use crate::toml::{self, Document, Table, Value};
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;

pub mod owned;

/// The exits a refusal may carry (spine §S10, §11.4). Never 1.
pub const EXITS: [u8; 9] = [0, 2, 3, 4, 5, 6, 7, 8, 9];
/// Default paths, relative to the repository root.
pub const REGISTRY: &str = "registries/refusals.toml";
pub const APPENDIX: &str = "crates/xtask/tests/fixtures/refusals/appendix_i.tsv";
pub const PLAN: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md";

const PREFIX: &str = "FFOREST-REF-";
const APPENDIX_HEADING: &str = "## Appendix I. Refusal catalogue";
const ROW_KEYS: [&str; 13] = [
    "code",
    "name",
    "exit",
    "retryable",
    "retry_after_s",
    "owner",
    "fix_cmd",
    "docs",
    "what",
    "fix_hint",
    "alternatives",
    "alt_exits",
    "retired_by",
];
const BLOCK_KEYS: [&str; 4] = ["lo", "hi", "subject", "sections"];

/// One `[[refusal]]` row (§11.4 `RefusalRow`, B3D-WP-00-08, B3D-WP-09-12). Codes are held as their number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusalRow {
    pub code: u16,
    pub name: String,
    pub exit: u8,
    pub retryable: Option<bool>,
    pub retry_after_s: Option<u32>,
    pub owner: String,
    pub fix_cmd: Option<String>,
    pub docs: Option<String>,
    pub what: Option<String>,
    pub fix_hint: Option<String>,
    pub alternatives: Option<Vec<String>>,
    pub alt_exits: Vec<u8>,
    pub retired_by: Vec<u16>,
}

impl RefusalRow {
    /// A retired row keeps its line, points to its replacements and is never emitted.
    pub fn is_retired(&self) -> bool {
        !self.retired_by.is_empty()
    }

    /// `retryable` as written by the owner bead, else the §11.4 default (true on exit 5).
    pub fn effective_retryable(&self) -> bool {
        self.retryable.unwrap_or(self.exit == 5)
    }

    fn seeded(line: &AppendixRow, exits: &[u8]) -> Self {
        RefusalRow {
            code: line.code,
            name: line.name.clone(),
            exit: exits[0],
            retryable: None,
            retry_after_s: None,
            owner: line.owner.clone(),
            fix_cmd: None,
            docs: None,
            what: None,
            fix_hint: None,
            alternatives: None,
            alt_exits: exits[1..].to_vec(),
            retired_by: if line.is_retired() {
                line.replacements()
            } else {
                Vec::new()
            },
        }
    }

    /// Copy the seven owner-bead fields from `other` (the import keeps what owner beads wrote).
    fn keep_owner_fields(&mut self, other: &RefusalRow) {
        self.retryable = other.retryable;
        self.retry_after_s = other.retry_after_s;
        self.fix_cmd = other.fix_cmd.clone();
        self.docs = other.docs.clone();
        self.what = other.what.clone();
        self.fix_hint = other.fix_hint.clone();
        self.alternatives = other.alternatives.clone();
    }
}

/// One `[[block]]` row: a spine block (`sections` empty), a part's sub-block (`sections` its owner-section
/// prefixes), or a reserved range (`subject = "reserved"`, admits no code).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub lo: u16,
    pub hi: u16,
    pub subject: String,
    pub sections: Vec<String>,
}

impl Block {
    fn contains(&self, code: u16) -> bool {
        (self.lo..=self.hi).contains(&code)
    }

    fn is_reserved(&self) -> bool {
        self.subject == "reserved"
    }

    fn is_spine(&self) -> bool {
        self.sections.is_empty() && !self.is_reserved()
    }
}

/// The decoded registry.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Registry {
    pub blocks: Vec<Block>,
    pub refusals: Vec<RefusalRow>,
}

/// One App. I line: the code, the "Name and condition" text, the exit text and the owner section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendixRow {
    pub code: u16,
    pub name: String,
    pub exit_text: String,
    pub owner: String,
}

impl AppendixRow {
    /// App. I marks a retired line by its name: `Retired: …`.
    pub fn is_retired(&self) -> bool {
        self.name.starts_with("Retired:")
    }

    /// Every number in the exit text, in order: the first is `exit`, the rest `alt_exits`
    /// (`3, 6 or 7 by FA exit` gives 3 and [6, 7]; `5; 9 after execute` gives 5 and [9]).
    pub fn exits(&self) -> Result<Vec<u8>, String> {
        let exits: Vec<u8> = digit_runs(&self.exit_text)
            .iter()
            .map(|d| {
                d.parse::<u8>()
                    .map_err(|_| format!("{}: exit `{d}` out of range", code_str(self.code)))
            })
            .collect::<Result<_, _>>()?;
        if exits.is_empty() {
            return Err(format!(
                "{}: App. I exit `{}` has no number",
                code_str(self.code),
                self.exit_text
            ));
        }
        Ok(exits)
    }

    /// The replacements a `Retired:` line names: every standalone three-digit number in its text
    /// (`see P4 §28.14 FFOREST-REF-313 and 327, P2 §12.5 FFOREST-REF-214` gives [313, 327, 214]).
    pub fn replacements(&self) -> Vec<u16> {
        digit_runs(&self.name)
            .iter()
            .filter(|d| d.len() == 3)
            .filter_map(|d| d.parse().ok())
            .collect()
    }
}

fn digit_runs(s: &str) -> Vec<&str> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|d| !d.is_empty())
        .collect()
}

/// `FFOREST-REF-nnn`.
pub fn code_str(code: u16) -> String {
    format!("{PREFIX}{code:03}")
}

/// The number of a `FFOREST-REF-nnn` string (exactly three digits).
pub fn parse_code(s: &str) -> Option<u16> {
    let digits = s.strip_prefix(PREFIX)?;
    if digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit()) {
        digits.parse().ok()
    } else {
        None
    }
}

/// Which rule a finding comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// The registry is outside the §30.6 subset or the RefusalRow shape.
    Decode,
    /// Decode then re-encode changed the canonical bytes.
    RoundTrip,
    /// Two rows share a code.
    Duplicate,
    /// A live/tombstone collision: retired state against App. I, or a `retired_by` target missing or retired.
    Collision,
    /// A code outside its owner's block: no spine block, the wrong part's sub-block, a reserved range, or a live
    /// 550–559 code other than 553.
    Block,
    /// An exit of 1 or off the §11.4 list.
    Exit,
    /// A row disagrees with, or is missing from, the App. I catalogue.
    Appendix,
    /// A completed row lacks a field or has the wrong value (BD-040).
    Fields,
    /// A `fix_cmd` or alternative is malformed, or names a verb that changes state.
    Template,
    /// The `fforest-core` table is not what the registry generates.
    Generated,
}

/// One reason check-refusals exits 8. `Display` starts with the offending code when there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: Rule,
    pub code: Option<u16>,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(code) => write!(f, "{}: {:?}: {}", code_str(code), self.rule, self.message),
            None => write!(f, "{:?}: {}", self.rule, self.message),
        }
    }
}

fn finding(rule: Rule, code: Option<u16>, message: impl Into<String>) -> Finding {
    Finding {
        rule,
        code,
        message: message.into(),
    }
}

// ---- decode / encode ----

fn field<'t>(table: &'t Table, key: &str) -> Option<&'t Value> {
    table.get(key)
}

fn want_str(table: &Table, key: &str) -> Result<Option<String>, String> {
    match field(table, key) {
        None => Ok(None),
        Some(Value::Str(s)) => Ok(Some(s.clone())),
        Some(other) => Err(format!("`{key}` must be a string, found {other:?}")),
    }
}

fn want_int(table: &Table, key: &str) -> Result<Option<i64>, String> {
    match field(table, key) {
        None => Ok(None),
        Some(Value::Int(i)) => Ok(Some(*i)),
        Some(other) => Err(format!("`{key}` must be an integer, found {other:?}")),
    }
}

fn want_array<'t>(table: &'t Table, key: &str) -> Result<Option<&'t [Value]>, String> {
    match field(table, key) {
        None => Ok(None),
        Some(Value::Array(items)) => Ok(Some(items)),
        Some(other) => Err(format!("`{key}` must be an array, found {other:?}")),
    }
}

fn required<T>(v: Option<T>, key: &str) -> Result<T, String> {
    v.ok_or_else(|| format!("missing `{key}`"))
}

fn unknown_keys(table: &Table, allowed: &[&str]) -> Result<(), String> {
    match table
        .entries
        .iter()
        .find(|(k, _)| !allowed.contains(&k.as_str()))
    {
        Some((k, _)) => Err(format!("unknown key `{k}`")),
        None => Ok(()),
    }
}

fn exit_value(i: i64, key: &str) -> Result<u8, String> {
    u8::try_from(i).map_err(|_| format!("`{key}` {i} is not an exit code"))
}

fn decode_row(table: &Table) -> Result<RefusalRow, (Option<u16>, String)> {
    let code_text = want_str(table, "code")
        .and_then(|c| required(c, "code"))
        .map_err(|e| (None, e))?;
    let code = parse_code(&code_text)
        .ok_or((None, format!("`code` {code_text:?} is not FFOREST-REF-nnn")))?;
    let at = |e: String| (Some(code), e);
    unknown_keys(table, &ROW_KEYS).map_err(at)?;
    let exit = exit_value(
        want_int(table, "exit")
            .and_then(|e| required(e, "exit"))
            .map_err(at)?,
        "exit",
    )
    .map_err(at)?;
    let retryable = match field(table, "retryable") {
        None => None,
        Some(Value::Bool(b)) => Some(*b),
        Some(other) => {
            return Err(at(format!(
                "`retryable` must be a boolean, found {other:?}"
            )));
        }
    };
    let retry_after_s = match want_int(table, "retry_after_s").map_err(at)? {
        None => None,
        Some(i) => {
            Some(u32::try_from(i).map_err(|_| at(format!("`retry_after_s` {i} is not a u32")))?)
        }
    };
    let strings = |key: &str| -> Result<Option<Vec<String>>, (Option<u16>, String)> {
        match want_array(table, key).map_err(at)? {
            None => Ok(None),
            Some(items) => items
                .iter()
                .map(|v| match v {
                    Value::Str(s) => Ok(s.clone()),
                    other => Err(at(format!(
                        "`{key}` entries must be strings, found {other:?}"
                    ))),
                })
                .collect::<Result<Vec<_>, _>>()
                .map(Some),
        }
    };
    let alt_exits = required(want_array(table, "alt_exits").map_err(at)?, "alt_exits")
        .map_err(at)?
        .iter()
        .map(|v| match v {
            Value::Int(i) => exit_value(*i, "alt_exits"),
            other => Err(format!(
                "`alt_exits` entries must be integers, found {other:?}"
            )),
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(at)?;
    let retired_by = required(strings("retired_by")?, "retired_by")
        .map_err(at)?
        .iter()
        .map(|s| {
            parse_code(s)
                .ok_or_else(|| at(format!("`retired_by` entry {s:?} is not FFOREST-REF-nnn")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let docs = want_str(table, "docs").map_err(at)?;
    if let Some(d) = &docs
        && (!d.starts_with("robot-docs#") || d.len() == "robot-docs#".len())
    {
        return Err(at(format!("`docs` {d:?} must be robot-docs#<anchor>")));
    }
    Ok(RefusalRow {
        code,
        name: want_str(table, "name")
            .and_then(|n| required(n, "name"))
            .map_err(at)?,
        exit,
        retryable,
        retry_after_s,
        owner: want_str(table, "owner")
            .and_then(|o| required(o, "owner"))
            .map_err(at)?,
        fix_cmd: want_str(table, "fix_cmd").map_err(at)?,
        docs,
        what: want_str(table, "what").map_err(at)?,
        fix_hint: want_str(table, "fix_hint").map_err(at)?,
        alternatives: strings("alternatives")?,
        alt_exits,
        retired_by,
    })
}

fn decode_block(table: &Table) -> Result<Block, String> {
    unknown_keys(table, &BLOCK_KEYS)?;
    let bound = |key: &str| -> Result<u16, String> {
        let i = required(want_int(table, key)?, key)?;
        u16::try_from(i).map_err(|_| format!("`{key}` {i} is out of range"))
    };
    let sections = required(want_array(table, "sections")?, "sections")?
        .iter()
        .map(|v| match v {
            Value::Str(s) => Ok(s.clone()),
            other => Err(format!(
                "`sections` entries must be strings, found {other:?}"
            )),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let block = Block {
        lo: bound("lo")?,
        hi: bound("hi")?,
        subject: required(want_str(table, "subject")?, "subject")?,
        sections,
    };
    if block.lo > block.hi {
        return Err(format!("block {}–{} has lo > hi", block.lo, block.hi));
    }
    Ok(block)
}

fn tables<'d>(doc: &'d Document, key: &str) -> Result<Vec<&'d Table>, String> {
    match doc.root.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| match v {
                Value::Table(t) => Ok(t),
                other => Err(format!("`{key}` must be [[{key}]] tables, found {other:?}")),
            })
            .collect(),
        Some(other) => Err(format!("`{key}` must be [[{key}]] tables, found {other:?}")),
    }
}

/// Decode a parsed registry; every problem becomes a `Decode` finding.
pub fn decode(doc: &Document) -> Result<Registry, Vec<Finding>> {
    let mut findings = Vec::new();
    if let Some((k, _)) = doc
        .root
        .entries
        .iter()
        .find(|(k, _)| k != "block" && k != "refusal")
    {
        findings.push(finding(
            Rule::Decode,
            None,
            format!("unknown top-level key `{k}`"),
        ));
    }
    let mut reg = Registry::default();
    match tables(doc, "block") {
        Ok(ts) => {
            for (i, t) in ts.into_iter().enumerate() {
                match decode_block(t) {
                    Ok(b) => reg.blocks.push(b),
                    Err(e) => findings.push(finding(
                        Rule::Decode,
                        None,
                        format!("[[block]] #{}: {e}", i + 1),
                    )),
                }
            }
        }
        Err(e) => findings.push(finding(Rule::Decode, None, e)),
    }
    match tables(doc, "refusal") {
        Ok(ts) => {
            for (i, t) in ts.into_iter().enumerate() {
                match decode_row(t) {
                    Ok(r) => reg.refusals.push(r),
                    Err((code, e)) => findings.push(finding(
                        Rule::Decode,
                        code,
                        format!("[[refusal]] #{}: {e}", i + 1),
                    )),
                }
            }
        }
        Err(e) => findings.push(finding(Rule::Decode, None, e)),
    }
    if findings.is_empty() {
        Ok(reg)
    } else {
        Err(findings)
    }
}

fn s(v: &str) -> Value {
    Value::Str(v.to_owned())
}

fn encode_row(r: &RefusalRow) -> Table {
    let mut e: Vec<(String, Value)> = Vec::new();
    let mut put = |k: &str, v: Value| e.push((k.to_owned(), v));
    put("code", s(&code_str(r.code)));
    put("name", s(&r.name));
    put("exit", Value::Int(i64::from(r.exit)));
    if let Some(b) = r.retryable {
        put("retryable", Value::Bool(b));
    }
    if let Some(n) = r.retry_after_s {
        put("retry_after_s", Value::Int(i64::from(n)));
    }
    put("owner", s(&r.owner));
    for (k, v) in [
        ("fix_cmd", &r.fix_cmd),
        ("docs", &r.docs),
        ("what", &r.what),
        ("fix_hint", &r.fix_hint),
    ] {
        if let Some(v) = v {
            put(k, s(v));
        }
    }
    if let Some(alts) = &r.alternatives {
        put(
            "alternatives",
            Value::Array(alts.iter().map(|a| s(a)).collect()),
        );
    }
    put(
        "alt_exits",
        Value::Array(
            r.alt_exits
                .iter()
                .map(|x| Value::Int(i64::from(*x)))
                .collect(),
        ),
    );
    put(
        "retired_by",
        Value::Array(r.retired_by.iter().map(|c| s(&code_str(*c))).collect()),
    );
    Table { entries: e }
}

fn encode_block(b: &Block) -> Table {
    Table {
        entries: vec![
            ("lo".to_owned(), Value::Int(i64::from(b.lo))),
            ("hi".to_owned(), Value::Int(i64::from(b.hi))),
            ("subject".to_owned(), s(&b.subject)),
            (
                "sections".to_owned(),
                Value::Array(b.sections.iter().map(|x| s(x)).collect()),
            ),
        ],
    }
}

/// The registry as a §30.6 document: `[[block]]` rows, then `[[refusal]]` rows.
pub fn encode(reg: &Registry) -> Document {
    let mut root = Table::default();
    if !reg.blocks.is_empty() {
        root.entries.push((
            "block".to_owned(),
            Value::Array(
                reg.blocks
                    .iter()
                    .map(|b| Value::Table(encode_block(b)))
                    .collect(),
            ),
        ));
    }
    if !reg.refusals.is_empty() {
        root.entries.push((
            "refusal".to_owned(),
            Value::Array(
                reg.refusals
                    .iter()
                    .map(|r| Value::Table(encode_row(r)))
                    .collect(),
            ),
        ));
    }
    Document { root }
}

// ---- App. I ----

/// The App. I table rows of the assembled plan, in order.
pub fn extract_appendix(plan: &str) -> Result<Vec<AppendixRow>, String> {
    let start = plan
        .find(APPENDIX_HEADING)
        .ok_or_else(|| format!("no `{APPENDIX_HEADING}` heading"))?;
    let mut rows = Vec::new();
    for line in plan[start..].lines().skip(1) {
        if line.starts_with("## ") {
            break;
        }
        if !line.starts_with(&format!("| {PREFIX}")) {
            continue;
        }
        let cells: Vec<&str> = line
            .trim()
            .trim_start_matches('|')
            .trim_end_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        let [code, name, exit, owner] = cells[..] else {
            return Err(format!("App. I line does not have 4 cells: {line}"));
        };
        let code = parse_code(code)
            .ok_or_else(|| format!("App. I code `{code}` is not FFOREST-REF-nnn"))?;
        rows.push(AppendixRow {
            code,
            name: name.to_owned(),
            exit_text: exit.to_owned(),
            owner: owner.to_owned(),
        });
    }
    if rows.is_empty() {
        return Err("App. I has no FFOREST-REF rows".to_owned());
    }
    Ok(rows)
}

/// `appendix_i.tsv`: a header naming the source plan's SHA-256, then `code<TAB>name<TAB>exit<TAB>owner` per line.
pub fn render_appendix_tsv(rows: &[AppendixRow], plan_sha256: &str) -> String {
    let mut out = format!(
        "# App. I refusal catalogue rows (BD-006 fixture), written by `xtask import-refusals`.\n\
         # source {PLAN} sha256 {plan_sha256}\n\
         # code\tname\texit\towner\n"
    );
    for r in rows {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            code_str(r.code),
            r.name,
            r.exit_text,
            r.owner
        ));
    }
    out
}

pub fn parse_appendix_tsv(text: &str) -> Result<Vec<AppendixRow>, String> {
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let [code, name, exit, owner] = l.split('\t').collect::<Vec<_>>()[..] else {
                return Err(format!(
                    "appendix_i.tsv line does not have 4 columns: {l:?}"
                ));
            };
            let code = parse_code(code)
                .ok_or_else(|| format!("appendix_i.tsv code `{code}` is not FFOREST-REF-nnn"))?;
            Ok(AppendixRow {
                code,
                name: name.to_owned(),
                exit_text: exit.to_owned(),
                owner: owner.to_owned(),
            })
        })
        .collect()
}

/// The App. I and P5A block allocation (App. I "Code blocks"; ADR-GUARD-02 as amended by B3D-WP-00-09; BD-006 scope).
pub fn default_blocks() -> Vec<Block> {
    let secs = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let p2 = secs(&["7", "8", "9", "10", "11", "12"]);
    let p3a = secs(&["13", "14", "15", "16"]);
    let p3b = secs(&["17", "18", "19", "20", "26"]);
    let p3c = secs(&["21", "22", "23", "24", "25"]);
    let p5a = secs(&["30", "31", "32", "34"]);
    let block = |lo: u16, hi: u16, subject: &str, sections: Vec<String>| Block {
        lo,
        hi,
        subject: subject.to_owned(),
        sections,
    };
    vec![
        block(100, 199, "domain law and semantic", Vec::new()),
        block(
            200,
            299,
            "evidence, data, licence, confidentiality, provenance, staleness",
            Vec::new(),
        ),
        block(
            300,
            399,
            "authority, mandate, walls, SoD, release",
            Vec::new(),
        ),
        block(
            400,
            489,
            "claim limits (risk, carbon, obligations)",
            Vec::new(),
        ),
        block(490, 499, "Part II claim-limit guards", Vec::new()),
        block(
            500,
            599,
            "integration: FA bridge, FrankenSim worker, external oracles, MCP sidecar",
            Vec::new(),
        ),
        block(600, 699, "gym", Vec::new()),
        block(700, 799, "forest state, growth and inventory", Vec::new()),
        block(101, 122, "Part II (§7–§12)", p2.clone()),
        block(123, 129, "P3C (§21–§25)", p3c.clone()),
        block(130, 159, "P3A (§13–§16)", p3a),
        block(160, 199, "P3B (§17–§20, §26)", p3b),
        block(201, 249, "Part II (§7–§12)", p2.clone()),
        block(250, 299, "P5B data lane (§33, App. F)", secs(&["33", "F"])),
        block(490, 499, "Part II claim-limit guards (§7–§12)", p2),
        block(501, 514, "P3C FA bridge (§25)", p3c),
        block(515, 529, "P5A substrate (§30–§31)", secs(&["30", "31"])),
        block(530, 549, "P5A (§32)", secs(&["32"])),
        block(550, 559, "P5B (§33): only 553 is live", secs(&["33"])),
        block(560, 569, "P5A FA link", p5a.clone()),
        block(570, 579, "P5A MCP transport", p5a),
        block(580, 599, "reserved", Vec::new()),
    ]
}

/// Seed the registry from App. I: one row per line, keeping any owner-bead fields `existing` already holds.
pub fn seed(appendix: &[AppendixRow], existing: Option<&Registry>) -> Result<Registry, String> {
    let mut refusals = Vec::with_capacity(appendix.len());
    for line in appendix {
        let mut row = RefusalRow::seeded(line, &line.exits()?);
        if let Some(old) = existing.and_then(|r| r.refusals.iter().find(|o| o.code == line.code)) {
            row.keep_owner_fields(old);
        }
        refusals.push(row);
    }
    Ok(Registry {
        blocks: default_blocks(),
        refusals,
    })
}

// ---- checks ----

fn leading_section(owner: &str) -> &str {
    owner.split('.').next().unwrap_or(owner)
}

/// Every B3D-WP-00-08 (5) and B3D-WP-03-05 rule, plus the App. I comparison.
pub fn check(reg: &Registry, appendix: &[AppendixRow]) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut by_code: BTreeMap<u16, Vec<&RefusalRow>> = BTreeMap::new();
    for r in &reg.refusals {
        by_code.entry(r.code).or_default().push(r);
    }
    for (code, rows) in &by_code {
        if rows.len() > 1 {
            let names: Vec<String> = rows.iter().map(|r| format!("{:?}", r.name)).collect();
            out.push(finding(
                Rule::Duplicate,
                Some(*code),
                format!(
                    "{} rows share the code: {}",
                    rows.len(),
                    names.join(" and ")
                ),
            ));
        }
    }
    for r in &reg.refusals {
        let c = Some(r.code);
        for (what, x) in std::iter::once(("exit", r.exit))
            .chain(r.alt_exits.iter().map(|x| ("alt_exits entry", *x)))
        {
            if x == 1 {
                out.push(finding(
                    Rule::Exit,
                    c,
                    format!("{what} 1 is never emitted (spine §S10)"),
                ));
            } else if !EXITS.contains(&x) {
                out.push(finding(
                    Rule::Exit,
                    c,
                    format!("{what} {x} is not on the §11.4 list {EXITS:?}"),
                ));
            }
        }
        for target in &r.retired_by {
            match by_code.get(target).and_then(|rows| rows.first()) {
                None => out.push(finding(
                    Rule::Collision,
                    c,
                    format!("retired_by target {} has no row", code_str(*target)),
                )),
                Some(t) if t.is_retired() => out.push(finding(
                    Rule::Collision,
                    c,
                    format!("retired_by target {} is itself retired", code_str(*target)),
                )),
                Some(_) => {}
            }
        }
        let spine: Vec<&Block> = reg
            .blocks
            .iter()
            .filter(|b| b.is_spine() && b.contains(r.code))
            .collect();
        if spine.len() != 1 {
            out.push(finding(
                Rule::Block,
                c,
                format!("in {} spine blocks (needs exactly one)", spine.len()),
            ));
        }
        if reg
            .blocks
            .iter()
            .any(|b| b.is_reserved() && b.contains(r.code))
        {
            out.push(finding(
                Rule::Block,
                c,
                "in a reserved block, which admits no code",
            ));
        }
        let subs: Vec<&Block> = reg
            .blocks
            .iter()
            .filter(|b| !b.sections.is_empty() && b.contains(r.code))
            .collect();
        match subs.as_slice() {
            [] => {}
            [sub] => {
                let lead = leading_section(&r.owner);
                if !sub.sections.iter().any(|s| s == lead) {
                    out.push(finding(
                        Rule::Block,
                        c,
                        format!(
                            "owner §{} is outside sub-block {}–{} ({}), sections {:?}",
                            r.owner, sub.lo, sub.hi, sub.subject, sub.sections
                        ),
                    ));
                }
            }
            many => out.push(finding(
                Rule::Block,
                c,
                format!("in {} overlapping sub-blocks", many.len()),
            )),
        }
        if (550..=559).contains(&r.code) && r.code != 553 && !r.is_retired() {
            out.push(finding(
                Rule::Block,
                c,
                "the 550–559 block is closed: only 553 is live (B3D-WP-03-05)",
            ));
        }
    }
    let mut lines: BTreeMap<u16, &AppendixRow> = BTreeMap::new();
    for line in appendix {
        if lines.insert(line.code, line).is_some() {
            out.push(finding(
                Rule::Appendix,
                Some(line.code),
                "App. I lists the code twice",
            ));
        }
    }
    for (code, line) in &lines {
        let c = Some(*code);
        let Some(row) = by_code.get(code).and_then(|rows| rows.first()) else {
            out.push(finding(
                Rule::Appendix,
                c,
                "App. I line has no registry row",
            ));
            continue;
        };
        match (line.is_retired(), row.is_retired()) {
            (true, false) => out.push(finding(
                Rule::Collision,
                c,
                "App. I line is `Retired: …` but the row is live (empty retired_by)",
            )),
            (false, true) => out.push(finding(
                Rule::Collision,
                c,
                "the row is retired but its App. I line is live",
            )),
            _ => {}
        }
        if row.name != line.name {
            out.push(finding(
                Rule::Appendix,
                c,
                format!("name {:?} differs from App. I {:?}", row.name, line.name),
            ));
        }
        if row.owner != line.owner {
            out.push(finding(
                Rule::Appendix,
                c,
                format!("owner {:?} differs from App. I {:?}", row.owner, line.owner),
            ));
        }
        match line.exits() {
            Ok(exits) if exits[0] != row.exit || exits[1..] != row.alt_exits[..] => {
                out.push(finding(
                    Rule::Appendix,
                    c,
                    format!(
                        "exit {} alt_exits {:?} differ from App. I `{}`",
                        row.exit, row.alt_exits, line.exit_text
                    ),
                ))
            }
            Ok(_) => {}
            Err(e) => out.push(finding(Rule::Appendix, c, e)),
        }
        if line.is_retired() && row.retired_by != line.replacements() {
            out.push(finding(
                Rule::Appendix,
                c,
                format!(
                    "retired_by {:?} differs from the App. I pointer {:?}",
                    row.retired_by,
                    line.replacements()
                ),
            ));
        }
    }
    for code in by_code.keys().filter(|c| !lines.contains_key(c)) {
        out.push(finding(
            Rule::Appendix,
            Some(*code),
            "the row is not in App. I",
        ));
    }
    out
}

/// Parse, decode, round-trip and check one registry against App. I: exit 0 and no findings, or exit 8.
pub fn run_check(registry_name: &str, registry: &[u8], appendix_tsv: &str) -> (u8, Vec<Finding>) {
    let doc = match toml::parse(registry_name, registry) {
        Ok(doc) => doc,
        Err(v) => return (8, vec![finding(Rule::Decode, None, v.to_string())]),
    };
    let reg = match decode(&doc) {
        Ok(reg) => reg,
        Err(findings) => return (8, findings),
    };
    let mut findings = Vec::new();
    if toml::to_canonical(&encode(&reg)) != toml::to_canonical(&doc) {
        findings.push(finding(
            Rule::RoundTrip,
            None,
            "decode then encode changes the canonical registry bytes",
        ));
    }
    match parse_appendix_tsv(appendix_tsv) {
        Ok(appendix) => findings.extend(check(&reg, &appendix)),
        Err(e) => findings.push(finding(Rule::Appendix, None, e)),
    }
    (if findings.is_empty() { 0 } else { 8 }, findings)
}

// ---- commands ----

fn options(args: &[String], allowed: &[&str]) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if !allowed.contains(&flag.as_str()) {
            return Err(format!("unknown argument `{flag}`"));
        }
        let value = it.next().ok_or_else(|| format!("`{flag}` needs a value"))?;
        out.insert(flag.clone(), value.clone());
    }
    Ok(out)
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))
}

/// `xtask check-refusals [--root <dir>] [--registry <path>] [--appendix <path>]`: 0 clean, 8 findings, 5 unreadable
/// input, 2 usage. Paths default to their places under the root; the verb registry and the generated rows are always
/// the root's.
pub fn check_command(args: &[String]) -> u8 {
    let opts = match options(args, &["--root", "--registry", "--appendix"]) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("check-refusals: {e}");
            return 2;
        }
    };
    let root = opts.get("--root").map_or(".", String::as_str);
    let under = |rel: &str| Path::new(root).join(rel).display().to_string();
    let path = |flag: &str, rel: &str| opts.get(flag).cloned().unwrap_or_else(|| under(rel));
    let registry_path = path("--registry", REGISTRY);
    let appendix_path = path("--appendix", APPENDIX);
    let files = [
        &registry_path,
        &appendix_path,
        &under(owned::VERBS),
        &under(owned::ROWS),
    ]
    .map(|p| read(p));
    let [Ok(registry), Ok(appendix), Ok(verbs), Ok(rows)] = &files else {
        for e in files.iter().filter_map(|f| f.as_ref().err()) {
            eprintln!("check-refusals: {e}");
        }
        return 5;
    };
    let appendix = String::from_utf8_lossy(appendix);
    let (mut code, mut findings) = run_check(&registry_path, registry, &appendix);
    if let Some(reg) = toml::parse(&registry_path, registry)
        .ok()
        .and_then(|d| decode(&d).ok())
    {
        findings.extend(owned::check_files(&reg, verbs, rows));
    }
    if !findings.is_empty() {
        code = 8;
    }
    for f in &findings {
        eprintln!("{f}");
    }
    if code == 0 {
        println!("check-refusals: ok: {registry_path} matches {appendix_path}");
    } else {
        eprintln!(
            "check-refusals: {} finding(s) in {registry_path}",
            findings.len()
        );
    }
    code
}

/// `xtask gen refusals [--root <dir>] [--print]`: write [`owned::ROWS`] from the registry, or with `--print` send it to
/// stdout (a remote build worker's writes do not land here). 0 ok, 8 bad registry, 5 file error, 2 usage.
pub fn gen_command(args: &[String]) -> u8 {
    let (print, rest): (Vec<_>, Vec<_>) = args.iter().cloned().partition(|a| a == "--print");
    let opts = match options(&rest, &["--root"]) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("gen refusals: {e}");
            return 2;
        }
    };
    let root = Path::new(opts.get("--root").map_or(".", String::as_str));
    let registry = match read(&root.join(REGISTRY).display().to_string()) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("gen refusals: {e}");
            return 5;
        }
    };
    let Some(reg) = toml::parse(REGISTRY, &registry)
        .ok()
        .and_then(|d| decode(&d).ok())
    else {
        eprintln!("gen refusals: {REGISTRY} does not decode; run xtask check-refusals");
        return 8;
    };
    let text = owned::render(&reg);
    if !print.is_empty() {
        print!("{text}");
        return 0;
    }
    if let Err(e) = fs::write(root.join(owned::ROWS), text) {
        eprintln!("gen refusals: cannot write {}: {e}", owned::ROWS);
        return 5;
    }
    println!("gen refusals: wrote {}", owned::ROWS);
    0
}

/// `xtask import-refusals [--plan <path>] [--appendix <path>] [--registry <path>] [--print appendix|registry]`:
/// extract App. I from the assembled plan into the fixture, then (re)seed the registry, keeping owner-bead fields.
/// With `--print` it writes nothing and prints that one file's new bytes to stdout instead (for runners whose
/// writes do not land on this host, such as a remote build worker). 0 ok, 8 bad input, 5 unreadable or unwritable
/// file, 2 usage.
pub fn import_command(args: &[String]) -> u8 {
    let opts = match options(args, &["--plan", "--appendix", "--registry", "--print"]) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("import-refusals: {e}");
            return 2;
        }
    };
    let plan_path = opts.get("--plan").map_or(PLAN, String::as_str);
    let appendix_path = opts.get("--appendix").map_or(APPENDIX, String::as_str);
    let registry_path = opts.get("--registry").map_or(REGISTRY, String::as_str);
    let plan = match read(plan_path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("import-refusals: {e}");
            return 5;
        }
    };
    let rows = match extract_appendix(&String::from_utf8_lossy(&plan)) {
        Ok(rows) => rows,
        Err(e) => {
            eprintln!("import-refusals: {plan_path}: {e}");
            return 8;
        }
    };
    let existing = match fs::read(registry_path) {
        Err(_) => None,
        Ok(bytes) => match toml::parse(registry_path, &bytes)
            .map_err(|v| v.to_string())
            .and_then(|d| {
                decode(&d).map_err(|fs| {
                    fs.iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("; ")
                })
            }) {
            Ok(reg) => Some(reg),
            Err(e) => {
                eprintln!("import-refusals: existing {registry_path} does not decode: {e}");
                return 8;
            }
        },
    };
    let reg = match seed(&rows, existing.as_ref()) {
        Ok(reg) => reg,
        Err(e) => {
            eprintln!("import-refusals: {e}");
            return 8;
        }
    };
    let tsv = render_appendix_tsv(&rows, &sha256::hex(&plan)).into_bytes();
    let registry_bytes = toml::to_canonical(&encode(&reg));
    if let Some(which) = opts.get("--print") {
        let bytes = match which.as_str() {
            "appendix" => &tsv,
            "registry" => &registry_bytes,
            other => {
                eprintln!("import-refusals: --print takes appendix or registry, not `{other}`");
                return 2;
            }
        };
        return match std::io::Write::write_all(&mut std::io::stdout().lock(), bytes) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("import-refusals: cannot write stdout: {e}");
                5
            }
        };
    }
    for (path, bytes) in [(appendix_path, tsv), (registry_path, registry_bytes)] {
        if let Err(e) = fs::write(path, bytes) {
            eprintln!("import-refusals: cannot write {path}: {e}");
            return 5;
        }
    }
    let retired = reg.refusals.iter().filter(|r| r.is_retired()).count();
    println!(
        "import-refusals: {} rows ({} live, {retired} retired), {} blocks -> {registry_path}; App. I -> {appendix_path}",
        reg.refusals.len(),
        reg.refusals.len() - retired,
        reg.blocks.len()
    );
    0
}

#[cfg(test)]
mod tests;
