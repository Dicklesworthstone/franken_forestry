//! GATE-REG-01: `xtask check-registries` (§0.5, App. H.1, BD-008; lesson L9, ADR-GUARD-01). Checks registries
//! against the plan in both directions and refuses FFOREST-REF-528 RegistryCitationMissing (exit 8), naming the path
//! and the file or section that must change:
//!
//! 1. every App. H.1 row's owner cell names a plan section (located by heading under `planning/plan_parts/`, a whole
//!    section covering its subsections) and at least one named section cites the row's path literally;
//! 2. every literal `registries/*.toml` path in the plan parts and in every `CONTRACT.md` has an H.1 row
//!    (franken_accounting's own tables excepted, App. H.1 preamble);
//! 3. every file under `registries/` has an H.1 row, and every path an earlier milestone's FMT-ALLOW-1 row lists in
//!    `registries` exists once that milestone has exited (`active` past it; B3D-WP-00-14 (1));
//! 4. the generated catalogues agree with their sources both ways (B3D-WP-00-14 (2)): the root plan's GEN tables
//!    (ADR, GATES, KILLS, OPEN, FMT, REFUSALS) against the part registers, `registries/refusals.toml` against
//!    App. I, and `registries/gates.toml` ids against the §36 register, where a register gate with no row is
//!    `pending` until `active` has passed its earliest register milestone (B3D-LEAD-09 (4), B3D-WP-00F-d).
//!
//! The bead tables (`GEN:WP-TABLE`, `GEN:CRITPATH`, `GEN:BEADS`) are not registry catalogues and are not compared
//! (B3D-WP-00-14 (3)). Owner citations come from the parts, never from the root plan or `planning/snapshots/`.
//!
//! With `FFOREST_GATE_MEASURE` set (under `xtask gate record`), the check also writes GATE-REG-01's measurement
//! document (BD-026, [`gate_measure`]): the refusals counted per comparison ([`Tally`]) and five planted controls.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::allowlist::{self, AllowFile};
use crate::contracts;
use crate::gates::{self, MeasureDoc, Milestone, controls};
use crate::refusals;
use crate::toml;

pub mod asks;

pub const PARTS_DIR: &str = "planning/plan_parts";
pub const REGISTRIES_DIR: &str = "registries";
/// FFOREST-REF-528 RegistryCitationMissing (§30.9).
pub const REFUSAL_CODE: u16 = 528;
pub const EXIT_CODE: u8 = 8;
/// franken_accounting's own tables, which forestry cites but does not own (App. H.1 preamble).
pub const FA_TABLES: [&str; 2] = ["exit_codes", "rounding_laws"];
/// The GEN tables compared with the part registers, with the register id prefix each one indexes.
pub const GEN_FAMILIES: [(&str, &str); 6] = [
    ("GEN:ADR", "ADR-"),
    ("GEN:GATES", "GATE-"),
    ("GEN:KILLS", "KILL-"),
    ("GEN:OPEN", "OPEN-"),
    ("GEN:FMT", "FMT-"),
    ("GEN:REFUSALS", "FFOREST-REF-"),
];

/// A refusal (528, exit 8) or an unreadable input (`code` None, exit 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegError {
    pub code: Option<u16>,
    pub message: String,
}

impl RegError {
    pub fn exit(&self) -> u8 {
        if self.code.is_some() { EXIT_CODE } else { 5 }
    }
}

impl fmt::Display for RegError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(REFUSAL_CODE) => write!(
                f,
                "FFOREST-REF-528 RegistryCitationMissing: {}",
                self.message
            ),
            Some(asks::CARD_ROW_MALFORMED) => write!(
                f,
                "FFOREST-REF-539 CardRowMalformed: {}",
                self.message
            ),
            _ => f.write_str(&self.message),
        }
    }
}

fn missing(message: impl Into<String>) -> RegError {
    RegError {
        code: Some(REFUSAL_CODE),
        message: message.into(),
    }
}

fn io_error(message: impl Into<String>) -> RegError {
    RegError {
        code: None,
        message: format!("check-registries: {}", message.into()),
    }
}

/// A text file and its repository-relative name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doc {
    pub file: String,
    pub text: String,
}

/// Everything the check reads, loaded once ([`load`]) so the rules ([`evaluate`]) are pure.
#[derive(Debug, Clone)]
pub struct Inputs {
    /// The plan parts (`planning/plan_parts/*.md`, writers' notes excluded).
    pub parts: Vec<Doc>,
    /// The assembled root plan, read only for its GEN tables and App. I.
    pub root_plan: Doc,
    /// Every `CONTRACT.md` in the tree.
    pub contracts: Vec<Doc>,
    /// The files under `registries/`, repository-relative.
    pub registry_files: Vec<String>,
    /// The paths the allowlist rows list in `registries` that exist.
    pub existing: BTreeSet<String>,
    pub allow: AllowFile,
    pub refusals: refusals::Registry,
    /// The `registries/gates.toml` row ids.
    pub gate_rows: Vec<String>,
    /// Raw bytes of `registries/upstream_asks.toml` (FMT-ASK-1, BD-454), when present.
    pub asks: Option<Vec<u8>>,
    /// Raw bytes of `registries/programs.toml` (§5.3, BD-635), when present.
    pub programs: Option<Vec<u8>>,
    /// Twin manifests under `corpus/twins/*/manifest.tsv` (BD-451, B3D-WP-14-62).
    pub twin_manifests: Vec<Doc>,
}

// ------------------------------------------------------------------------------------------------ sections

/// The section key of a heading line: `## 31. …` → `31`, `### 31.5 …` → `31.5`, `## Appendix H. …` → `App. H`,
/// `### H.1 …` → `App. H.1`.
pub fn heading_key(line: &str) -> Option<String> {
    let t = line.trim_start_matches('#').trim();
    let num_len = t
        .char_indices()
        .take_while(|(_, c)| c.is_ascii_digit() || *c == '.')
        .last()
        .map_or(0, |(i, c)| i + c.len_utf8());
    if num_len > 0 && t.starts_with(|c: char| c.is_ascii_digit()) {
        let rest = &t[num_len..];
        if rest.is_empty() || rest.starts_with(char::is_whitespace) {
            return Some(t[..num_len].trim_end_matches('.').to_owned());
        }
    }
    if let Some(rest) = t.strip_prefix("Appendix ") {
        let mut cs = rest.chars();
        if let Some(letter) = cs.next().filter(char::is_ascii_uppercase)
            && cs.next().is_none_or(|c| !c.is_ascii_alphanumeric())
        {
            return Some(format!("App. {letter}"));
        }
    }
    let mut cs = t.chars();
    if let (Some(letter), Some('.')) = (cs.next(), cs.next())
        && letter.is_ascii_uppercase()
    {
        let rest = &t[2..];
        let n = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len());
        let num = rest[..n].trim_end_matches('.');
        if !num.is_empty() && rest[n..].starts_with(char::is_whitespace) {
            return Some(format!("App. {letter}.{num}"));
        }
    }
    None
}

/// One heading's span in a part: lines `start..end` (0-based; the heading is `start`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub key: String,
    pub part: usize,
    pub start: usize,
    pub end: usize,
}

/// The headings of a Markdown text outside fenced code blocks: (line, level, text).
fn headings(lines: &[&str]) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut fenced = false;
    for (i, l) in lines.iter().enumerate() {
        if l.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if !fenced && l.starts_with('#') {
            let level = l.len() - l.trim_start_matches('#').len();
            out.push((i, level, (*l).to_owned()));
        }
    }
    out
}

/// Every keyed section of the parts; a section ends at the next heading of the same or a higher level.
pub fn sections(parts: &[Doc]) -> Vec<Section> {
    let mut out = Vec::new();
    for (p, doc) in parts.iter().enumerate() {
        let lines: Vec<&str> = doc.text.lines().collect();
        let hs = headings(&lines);
        for (k, (i, level, text)) in hs.iter().enumerate() {
            let Some(key) = heading_key(text) else {
                continue;
            };
            let end = hs[k + 1..]
                .iter()
                .find(|(_, l, _)| l <= level)
                .map_or(lines.len(), |(j, _, _)| *j);
            out.push(Section {
                key,
                part: p,
                start: *i,
                end,
            });
        }
    }
    out
}

/// The spans of section `key`: its own headings and every subsection (`11` covers `11.4`), wherever they sit.
pub fn spans<'a>(secs: &'a [Section], key: &str) -> Vec<&'a Section> {
    secs.iter()
        .filter(|s| s.key == key || s.key.strip_prefix(key).is_some_and(|r| r.starts_with('.')))
        .collect()
}

/// The text of section `key` (its spans joined), or None when no heading has the key.
pub fn section_text(parts: &[Doc], secs: &[Section], key: &str) -> Option<String> {
    let ss = spans(secs, key);
    if ss.is_empty() {
        return None;
    }
    let mut out = String::new();
    for s in ss {
        for l in parts[s.part]
            .text
            .lines()
            .skip(s.start)
            .take(s.end - s.start)
        {
            out.push_str(l);
            out.push('\n');
        }
    }
    Some(out)
}

/// `§31.8` → `31.8`; `App. I` → `App. I`, for messages.
pub fn display_key(key: &str) -> String {
    if key.starts_with("App. ") {
        key.to_owned()
    } else {
        format!("§{key}")
    }
}

// ------------------------------------------------------------------------------------------------ App. H.1

/// One App. H.1 row: the registry path, its owner cell, and where the row sits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct H1Row {
    pub path: String,
    pub owner: String,
    pub file: String,
    pub line: usize,
}

/// The cells of a Markdown table line.
fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_start_matches('|')
        .trim_end_matches('|')
        .split('|')
        .map(|c| c.trim().to_owned())
        .collect()
}

/// The rows of the App. H.1 table (first cell a backticked path).
pub fn h1_rows(parts: &[Doc], secs: &[Section]) -> Result<Vec<H1Row>, RegError> {
    let ss = spans(secs, "App. H.1");
    if ss.is_empty() {
        return Err(missing(format!(
            "no `### H.1` heading under {PARTS_DIR}/ (App. H.1 is the registry catalogue)"
        )));
    }
    let mut out = Vec::new();
    for s in ss {
        let doc = &parts[s.part];
        for (i, l) in doc
            .text
            .lines()
            .enumerate()
            .skip(s.start)
            .take(s.end - s.start)
        {
            if !l.starts_with("| `") {
                continue;
            }
            let c = cells(l);
            let path = c[0]
                .trim_start_matches('`')
                .split('`')
                .next()
                .unwrap_or("")
                .to_owned();
            out.push(H1Row {
                path,
                owner: c.get(2).cloned().unwrap_or_default(),
                file: doc.file.clone(),
                line: i + 1,
            });
        }
    }
    Ok(out)
}

/// The plan sections and beads an owner cell names: `§31.8, BD-004` → (["31.8"], ["BD-004"]); `App. I` → "App. I".
pub fn owner_cell(cell: &str) -> (Vec<String>, Vec<String>) {
    let (mut secs, mut beads) = (Vec::new(), Vec::new());
    let num = |s: &str| -> String {
        let n = s
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(s.len());
        s[..n].trim_end_matches('.').to_owned()
    };
    let mut rest = cell;
    while let Some(i) = rest.find(['§', 'A', 'B']) {
        let tail = &rest[i..];
        let mut advance = tail.chars().next().map_or(1, char::len_utf8);
        if let Some(t) = tail.strip_prefix('§') {
            let n = num(t.trim_start());
            if n.starts_with(|c: char| c.is_ascii_digit()) {
                secs.push(n);
            }
        } else if let Some(t) = tail.strip_prefix("App.") {
            let t = t.trim_start();
            if let Some(letter) = t.chars().next().filter(char::is_ascii_uppercase) {
                let sub = t[1..].strip_prefix('.').map(num).filter(|n| !n.is_empty());
                secs.push(match sub {
                    Some(n) => format!("App. {letter}.{n}"),
                    None => format!("App. {letter}"),
                });
            }
        } else if let Some(t) = tail.strip_prefix("BD-") {
            let n = t
                .find(|c: char| !(c.is_ascii_digit() || c == '/'))
                .unwrap_or(t.len());
            if n > 0 {
                beads.push(format!("BD-{}", t[..n].trim_end_matches('/')));
                advance = 3 + n;
            }
        }
        rest = &tail[advance..];
    }
    (secs, beads)
}

/// The literal `registries/<name>.toml` paths of a line (franken_accounting's tables excepted).
pub fn literal_paths(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (at, _) in line.match_indices("registries/") {
        if line[..at].ends_with("franken_accounting/") {
            continue;
        }
        let tail = &line[at + "registries/".len()..];
        let n = tail
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(tail.len());
        if n > 0 && tail[n..].starts_with(".toml") && !FA_TABLES.contains(&&tail[..n]) {
            out.push(format!("registries/{}.toml", &tail[..n]));
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------ registers

/// One PART-REGISTERS line: `ID | text | §ref`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterLine {
    pub file: String,
    pub line: usize,
    pub id: String,
    pub text: String,
    pub reference: String,
}

/// Every PART-REGISTERS line of the parts.
pub fn register_lines(parts: &[Doc]) -> (Vec<RegisterLine>, Vec<RegError>) {
    let (mut out, mut bad) = (Vec::new(), Vec::new());
    for doc in parts {
        let mut inside = false;
        for (i, l) in doc.text.lines().enumerate() {
            if l.trim().starts_with("```PART-REGISTERS") {
                inside = true;
                continue;
            }
            if inside && l.trim().starts_with("```") {
                inside = false;
                continue;
            }
            if !inside || l.trim().is_empty() || l.trim_start().starts_with('#') {
                continue;
            }
            let c: Vec<&str> = l.split('|').map(str::trim).collect();
            if c.len() < 3 {
                bad.push(missing(format!(
                    "{}:{}: PART-REGISTERS line is not `ID | text | §ref`, so it cannot be compared with the root plan",
                    doc.file,
                    i + 1
                )));
                continue;
            }
            out.push(RegisterLine {
                file: doc.file.clone(),
                line: i + 1,
                id: c[0].to_owned(),
                text: c[1..c.len() - 1].join(" | "),
                reference: c[c.len() - 1].to_owned(),
            });
        }
    }
    (out, bad)
}

/// The generated-table section column: `§13.8` → `13.8` (assemble_plan.py `sec`).
pub fn sec(reference: &str) -> String {
    let mut out = String::new();
    let mut it = reference.chars().peekable();
    while let Some(c) = it.next() {
        if c == '§' {
            let mut ws = String::new();
            while let Some(w) = it.peek().copied().filter(|w| w.is_whitespace()) {
                ws.push(w);
                it.next();
            }
            if !it.peek().is_some_and(char::is_ascii_digit) {
                out.push('§');
                out.push_str(&ws);
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// A table cell as assemble_plan.py writes it (`esc`).
pub fn esc(s: &str) -> String {
    s.replace('|', "/").trim().to_owned()
}

/// An App. I name from its register text: a trailing `(exit 8)` or `(8)` is the Exit column, not the name.
pub fn refusal_name(text: &str) -> String {
    let t = text.trim_end();
    if let Some(body) = t.strip_suffix(')')
        && let Some(open) = body.rfind('(')
    {
        let inner = body[open + 1..].trim_start();
        let inner = inner.strip_prefix("exit").map_or(inner, str::trim_start);
        if inner.starts_with(|c: char| c.is_ascii_digit()) && !inner.contains(')') {
            return t[..open].trim().to_owned();
        }
    }
    t.trim().to_owned()
}

/// An OPEN tombstone (Alias, Retired, Closed, Moved) is not indexed in §39.3.
fn is_tombstone(text: &str) -> bool {
    ["alias", "retired", "closed", "moved"].iter().any(|w| {
        text.get(..w.len())
            .is_some_and(|p| p.eq_ignore_ascii_case(w))
            && !text[w.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
    })
}

/// The root-plan lines of the region a GEN marker fills: the marker's heading in its part, found in the root plan,
/// through the next heading of the same or a higher level.
pub fn gen_region<'a>(
    parts: &[Doc],
    root: &'a str,
    marker: &str,
) -> Result<(String, Vec<&'a str>), RegError> {
    let tag = format!("<!-- {marker} -->");
    let (doc, idx) = parts
        .iter()
        .find_map(|d| d.text.lines().position(|l| l.trim() == tag).map(|i| (d, i)))
        .ok_or_else(|| {
            missing(format!(
                "no `{tag}` marker under {PARTS_DIR}/ (the generated table has no source)"
            ))
        })?;
    let lines: Vec<&str> = doc.text.lines().collect();
    let (_, level, heading) = headings(&lines[..idx])
        .pop()
        .ok_or_else(|| missing(format!("{}: `{tag}` sits under no heading", doc.file)))?;
    let root_lines: Vec<&'a str> = root.lines().collect();
    let start = root_lines
        .iter()
        .position(|l| *l == heading)
        .ok_or_else(|| {
            missing(format!(
                "{}: heading `{heading}` of {marker} is missing (regenerate it)",
                refusals::PLAN
            ))
        })?;
    let rest = &root_lines[start..];
    let end = headings(rest)
        .into_iter()
        .skip(1)
        .find(|(_, l, _)| *l <= level)
        .map_or(rest.len(), |(j, _, _)| j);
    Ok((heading, rest[..end].to_vec()))
}

/// Whether a line opens a generated index paragraph: `§<section> <prefix>…`.
fn opens_index(line: &str, prefix: &str) -> bool {
    let Some(t) = line.strip_prefix('§') else {
        return false;
    };
    let n = t
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(t.len());
    n > 0
        && t[n..]
            .strip_prefix(' ')
            .is_some_and(|r| r.starts_with(prefix))
}

/// The (id, section) pairs of a generated index paragraph (`§5.2 ADR-WEDGE-01; §7.3 ADR-CLAIM-01…07; …`): from the
/// first line that opens one to the next blank line.
pub fn index_pairs(region: &[&str], prefix: &str) -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    let Some(start) = region.iter().position(|l| opens_index(l, prefix)) else {
        return out;
    };
    let text = region[start..]
        .iter()
        .take_while(|l| !l.trim().is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    for entry in text.split("; ") {
        let Some(entry) = entry.trim().strip_prefix('§') else {
            continue;
        };
        let entry = entry.trim_end().trim_end_matches('.');
        let Some((section, ids)) = entry.split_once(' ') else {
            continue;
        };
        if !section.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        for id in ids.split(", ").map(str::trim) {
            if !id.starts_with(prefix) {
                continue;
            }
            match id.split_once('…') {
                Some((lo, hi)) => {
                    let n = lo.rfind('-').map_or(0, |i| i + 1);
                    let (stem, from) = (&lo[..n], &lo[n..]);
                    let (Ok(a), Ok(b)) = (from.parse::<u32>(), hi.parse::<u32>()) else {
                        out.insert((id.to_owned(), section.to_owned()));
                        continue;
                    };
                    for k in a..=b {
                        out.insert((format!("{stem}{k:0w$}", w = from.len()), section.to_owned()));
                    }
                }
                None => {
                    out.insert((id.to_owned(), section.to_owned()));
                }
            }
        }
    }
    out
}

/// Compare one GEN table with its part-register lines, both ways.
fn compare_gen(
    marker: &str,
    prefix: &str,
    lines: &[RegisterLine],
    parts: &[Doc],
    root: &str,
    out: &mut Vec<RegError>,
) {
    let (heading, region) = match gen_region(parts, root, marker) {
        Ok(r) => r,
        Err(e) => {
            out.push(e);
            return;
        }
    };
    let plan = refusals::PLAN;
    let fam: Vec<&RegisterLine> = lines
        .iter()
        .filter(|r| r.id.starts_with(prefix))
        .filter(|r| marker != "GEN:OPEN" || !is_tombstone(&r.text))
        .collect();
    let at = |r: &RegisterLine| format!("{}:{}", r.file, r.line);
    let regen = "regenerate with planning/tools/assemble_plan.py, or fix the part register";
    if matches!(marker, "GEN:ADR" | "GEN:OPEN") {
        let root_pairs = index_pairs(&region, prefix);
        let part_pairs: BTreeMap<(String, String), &RegisterLine> = fam
            .iter()
            .map(|r| ((r.id.clone(), sec(&r.reference)), *r))
            .collect();
        for (k, r) in &part_pairs {
            if !root_pairs.contains(k) {
                out.push(missing(format!(
                    "{marker}: `{}` (§{}) is in the part registers ({}) but not in {plan} `{heading}` ({regen})",
                    k.0,
                    k.1,
                    at(r)
                )));
            }
        }
        for (id, s) in &root_pairs {
            if !part_pairs.contains_key(&(id.clone(), s.clone())) {
                out.push(missing(format!(
                    "{marker}: `{id}` (§{s}) is in {plan} `{heading}` but in no part register under {PARTS_DIR}/ \
                     ({regen})"
                )));
            }
        }
        return;
    }
    // Table families: the first cell is the id; the compared cells are verbatim copies of the register line.
    let rows: BTreeMap<String, Vec<String>> = gen_table(&region, prefix)
        .into_iter()
        .map(|c| (c[0].clone(), c))
        .collect();
    let by_id: BTreeMap<&str, &RegisterLine> = fam.iter().map(|r| (r.id.as_str(), *r)).collect();
    for (id, r) in &by_id {
        let Some(c) = rows.get(*id) else {
            out.push(missing(format!(
                "{marker}: `{id}` is in the part registers ({}) but has no row in {plan} `{heading}` ({regen})",
                at(r)
            )));
            continue;
        };
        let text = esc(&r.text);
        let s = esc(&sec(&r.reference));
        let cell = |i: usize| c.get(i).map_or("", String::as_str);
        let (got, want_ok) = match marker {
            "GEN:GATES" => (
                (cell(1), cell(3)),
                (cell(1) == text || cell(1).starts_with(&format!("{text} ("))) && cell(3) == s,
            ),
            "GEN:KILLS" => ((cell(1), cell(3)), cell(1) == text && cell(3) == s),
            "GEN:FMT" => ((cell(1), cell(2)), cell(1) == text && cell(2) == s),
            _ => (
                (cell(1), cell(3)),
                cell(1) == esc(&refusal_name(&r.text)) && cell(3) == s,
            ),
        };
        if !want_ok {
            out.push(missing(format!(
                "{marker}: `{id}` differs between {plan} `{heading}` (`{}` | §{}) and its part register {} (`{}` | \
                 {}) ({regen})",
                got.0,
                got.1,
                at(r),
                r.text,
                r.reference
            )));
        }
    }
    for id in rows.keys() {
        if !by_id.contains_key(id.as_str()) {
            out.push(missing(format!(
                "{marker}: `{id}` is a row of {plan} `{heading}` but in no part register under {PARTS_DIR}/ ({regen})"
            )));
        }
    }
}

/// The `| <prefix>…` rows of the first table in `region` that has any: the generated table.
pub fn gen_table(region: &[&str], prefix: &str) -> Vec<Vec<String>> {
    let row = format!("| {prefix}");
    let Some(first) = region.iter().position(|l| l.starts_with(&row)) else {
        return Vec::new();
    };
    region[first..]
        .iter()
        .take_while(|l| l.starts_with('|'))
        .filter(|l| l.starts_with(&row))
        .map(|l| cells(l))
        .collect()
}

/// The earliest milestone of a register "Milestone" cell (`M1, M3` → M1; `—` → None).
pub fn earliest_milestone(cell: &str) -> Option<Milestone> {
    cell.split(',')
        .filter_map(|m| Milestone::parse(m.trim()))
        .min()
}

// ------------------------------------------------------------------------------------------------ evaluation

/// The refusals of one check counted by the B3D-WP-00-14 comparison that made them (GATE-REG-01's measured counts,
/// BD-026). The five counts sum to the number of refusals.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Rows with no counterpart on the other side: an App. H.1 row without its owner-section citation (or an
    /// unreadable H.1 table), and a file under `registries/` without an H.1 row (rules 1 and 3).
    pub one_directional_rows: usize,
    /// Literal `registries/*.toml` paths in the plan parts and `CONTRACT.md` files with no H.1 row (rule 2).
    pub uncited_paths: usize,
    /// The root plan's GEN tables against the part registers, and `registries/refusals.toml` against App. I (rule 4).
    pub catalogue_mismatches: usize,
    /// Paths due by an exited milestone's allowlist row that are missing (rule 3).
    pub missing_due_registries: usize,
    /// `registries/gates.toml` against the §36 register: a row with no gate, or a gate without a row past its
    /// milestone (rule 4).
    pub gate_rows_failed: usize,
}

/// The refusals pushed since `seen`, which moves to the end.
fn since(out: &[RegError], seen: &mut usize) -> usize {
    let n = out.len() - *seen;
    *seen = out.len();
    n
}

/// The result of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The milestone the check treated as active.
    pub active: Milestone,
    pub h1_rows: usize,
    pub register_lines: usize,
    pub gate_rows: usize,
    /// §36 gates with no `registries/gates.toml` row whose earliest milestone has not exited: (gate, milestone or —).
    pub pending: Vec<(String, String)>,
    pub refusals: Vec<RegError>,
    pub tally: Tally,
    /// §34.4 upstream-ask check summary (BD-454) when `registries/upstream_asks.toml` is present.
    pub asks: Option<asks::AskCheckOutcome>,
}

/// The rules over loaded inputs.
pub fn evaluate(inp: &Inputs) -> Outcome {
    let mut out = Vec::new();
    let mut tally = Tally::default();
    let mut seen = 0;
    let secs = sections(&inp.parts);
    let rows = match h1_rows(&inp.parts, &secs) {
        Ok(r) => r,
        Err(e) => {
            out.push(e);
            Vec::new()
        }
    };
    let h1_file = rows
        .first()
        .map_or_else(|| PARTS_DIR.to_owned(), |r| r.file.clone());
    let catalogued: BTreeSet<&str> = rows.iter().map(|r| r.path.as_str()).collect();

    // 1. H.1 → owner citation.
    for r in &rows {
        let (keys, _) = owner_cell(&r.owner);
        if keys.is_empty() {
            out.push(missing(format!(
                "App. H.1 row `{}` ({}:{}): the owner cell `{}` names no plan section (name the section that cites \
                 the path)",
                r.path, r.file, r.line, r.owner
            )));
            continue;
        }
        let mut cited = false;
        for k in &keys {
            match section_text(&inp.parts, &secs, k) {
                None => out.push(missing(format!(
                    "App. H.1 row `{}` ({}:{}): owner {} has no heading under {PARTS_DIR}/",
                    r.path,
                    r.file,
                    r.line,
                    display_key(k)
                ))),
                Some(t) => cited |= t.contains(&r.path),
            }
        }
        if !cited {
            let named: Vec<String> = keys.iter().map(|k| display_key(k)).collect();
            out.push(missing(format!(
                "`{}` is not cited in its owner section {} (App. H.1, {}:{}): cite the exact path there, or fix the \
                 owner cell",
                r.path,
                named.join(", "),
                r.file,
                r.line
            )));
        }
    }
    tally.one_directional_rows += since(&out, &mut seen);

    // 2. Literal path → H.1.
    for doc in inp.parts.iter().chain(&inp.contracts) {
        for (i, l) in doc.text.lines().enumerate() {
            for p in literal_paths(l) {
                if !catalogued.contains(p.as_str()) {
                    out.push(missing(format!(
                        "{}:{}: `{p}` has no App. H.1 row (add it to App. H.1 in {h1_file}, or fix the path)",
                        doc.file,
                        i + 1
                    )));
                }
            }
        }
    }

    tally.uncited_paths += since(&out, &mut seen);

    // 3. H.1 ↔ registry files, and the active allowlist's due paths.
    for f in &inp.registry_files {
        if !catalogued.contains(f.as_str()) {
            out.push(missing(format!(
                "`{f}` exists but has no App. H.1 row (add the row and an owner-section citation in {h1_file}, or \
                 remove the file)"
            )));
        }
    }
    tally.one_directional_rows += since(&out, &mut seen);
    for row in inp
        .allow
        .rows
        .iter()
        .filter(|r| r.milestone < inp.allow.active)
    {
        for p in &row.registries {
            if !inp.existing.contains(p) {
                out.push(missing(format!(
                    "`{p}` is due by {} (its `registries` list in {}), {} has exited (active {}), and the file is \
                     missing (create it, or move it to a later row in a reviewed allowlist change)",
                    row.milestone,
                    allowlist::ALLOWLIST_TOML,
                    row.milestone,
                    inp.allow.active
                )));
            }
        }
    }

    tally.missing_due_registries += since(&out, &mut seen);

    // 4a. GEN tables against the part registers.
    let (lines, bad) = register_lines(&inp.parts);
    out.extend(bad);
    for (marker, prefix) in GEN_FAMILIES {
        compare_gen(
            marker,
            prefix,
            &lines,
            &inp.parts,
            &inp.root_plan.text,
            &mut out,
        );
    }

    // 4b. registries/refusals.toml against App. I.
    match refusals::extract_appendix(&inp.root_plan.text) {
        Err(e) => out.push(missing(format!("App. I of {}: {e}", refusals::PLAN))),
        Ok(app) => {
            for f in refusals::check(&inp.refusals, &app)
                .into_iter()
                .filter(|f| f.rule == refusals::Rule::Appendix)
            {
                let code = f
                    .code
                    .map_or_else(String::new, |c| format!("{}: ", refusals::code_str(c)));
                out.push(missing(format!(
                    "{} against App. I of {}: {code}{} (fix the row, or the App. I register line, and regenerate)",
                    refusals::REGISTRY,
                    refusals::PLAN,
                    f.message
                )));
            }
        }
    }

    tally.catalogue_mismatches += since(&out, &mut seen);

    // 4c. registries/gates.toml ids against the §36 register.
    let mut pending = Vec::new();
    match gen_region(&inp.parts, &inp.root_plan.text, "GEN:GATES") {
        Err(e) => out.push(e),
        Ok((heading, region)) => {
            let register: BTreeMap<String, String> = gen_table(&region, "GATE-")
                .into_iter()
                .map(|c| (c[0].clone(), c.get(2).cloned().unwrap_or_default()))
                .collect();
            let rows: BTreeSet<&str> = inp.gate_rows.iter().map(String::as_str).collect();
            for id in &rows {
                if !register.contains_key(*id) {
                    out.push(missing(format!(
                        "`{id}` is a row of {} but not a gate of the §36 register ({} `{heading}`): remove the row, \
                         or register the gate in §36",
                        gates::GATES_TOML,
                        refusals::PLAN
                    )));
                }
            }
            for (id, cell) in &register {
                if rows.contains(id.as_str()) {
                    continue;
                }
                match earliest_milestone(cell) {
                    Some(m) if inp.allow.active > m => out.push(missing(format!(
                        "§36 gate `{id}` (milestone {cell}) has no row in {}, and {m} has exited (active {}): \
                         register the row",
                        gates::GATES_TOML,
                        inp.allow.active
                    ))),
                    Some(m) => pending.push((id.clone(), m.to_string())),
                    None => pending.push((id.clone(), "—".to_owned())),
                }
            }
        }
    }

    tally.gate_rows_failed += since(&out, &mut seen);

    let asks_outcome = inp.asks.as_ref().map(|bytes| {
        let ao = asks::check_asks(&inp.parts, asks::REGISTRY, bytes);
        out.extend(ao.findings.iter().cloned());
        out.extend(asks::check_twin_of(bytes, &inp.twin_manifests));
        ao
    });
    if let Some(bytes) = inp.programs.as_ref() {
        out.extend(crate::programs::check_plan_table_parity(&inp.parts, bytes));
    }
    tally.catalogue_mismatches += since(&out, &mut seen);

    Outcome {
        active: inp.allow.active,
        h1_rows: rows.len(),
        register_lines: lines.len(),
        gate_rows: inp.gate_rows.len(),
        pending,
        refusals: out,
        tally,
        asks: asks_outcome,
    }
}

// ------------------------------------------------------------------------------------------------ loading

fn read(root: &Path, rel: &str) -> Result<String, RegError> {
    fs::read_to_string(root.join(rel)).map_err(|e| io_error(format!("`{rel}`: {e}")))
}

/// The plan parts under `root` (`planning/plan_parts/*.md` minus the generated, MO- and INTEGRATION files), sorted.
pub fn load_parts(root: &Path) -> Result<Vec<Doc>, RegError> {
    let mut names: Vec<String> = fs::read_dir(root.join(PARTS_DIR))
        .map_err(|e| io_error(format!("`{PARTS_DIR}`: {e}")))?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| {
            n.ends_with(".md")
                && !n.starts_with("GEN_")
                && !n.starts_with("MO-")
                && !n.starts_with("INTEGRATION")
        })
        .collect();
    names.sort();
    let mut parts = Vec::new();
    for n in names {
        let file = format!("{PARTS_DIR}/{n}");
        parts.push(Doc {
            text: read(root, &file)?,
            file,
        });
    }
    Ok(parts)
}

/// Read every input under `root`.
pub fn load(root: &Path) -> Result<Inputs, RegError> {
    let parts = load_parts(root)?;
    let root_plan = Doc {
        file: refusals::PLAN.to_owned(),
        text: read(root, refusals::PLAN)?,
    };
    let mut contract_docs = Vec::new();
    for file in contracts::contract_files(root) {
        contract_docs.push(Doc {
            text: read(root, &file)?,
            file,
        });
    }
    let mut registry_files: Vec<String> = fs::read_dir(root.join(REGISTRIES_DIR))
        .map_err(|e| io_error(format!("`{REGISTRIES_DIR}`: {e}")))?
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| format!("{REGISTRIES_DIR}/{}", e.file_name().to_string_lossy()))
        .collect();
    registry_files.sort();
    let allow_bytes = fs::read(root.join(allowlist::ALLOWLIST_TOML))
        .map_err(|e| io_error(format!("`{}`: {e}", allowlist::ALLOWLIST_TOML)))?;
    let allow =
        allowlist::parse_allowlist(allowlist::ALLOWLIST_TOML, &allow_bytes).map_err(|e| {
            RegError {
                code: e.code,
                message: e.to_string(),
            }
        })?;
    let existing = allow
        .rows
        .iter()
        .flat_map(|r| r.registries.iter())
        .filter(|p| root.join(p).is_file())
        .cloned()
        .collect();
    let ref_bytes = fs::read(root.join(refusals::REGISTRY))
        .map_err(|e| io_error(format!("`{}`: {e}", refusals::REGISTRY)))?;
    let doc = toml::parse(refusals::REGISTRY, &ref_bytes).map_err(|v| RegError {
        code: Some(toml::REFUSAL_CODE),
        message: v.to_string(),
    })?;
    let refusal_registry = refusals::decode(&doc).map_err(|f| {
        io_error(format!(
            "`{}` does not decode ({} findings; run xtask check-refusals)",
            refusals::REGISTRY,
            f.len()
        ))
    })?;
    let gate_bytes = fs::read(root.join(gates::GATES_TOML))
        .map_err(|e| io_error(format!("`{}`: {e}", gates::GATES_TOML)))?;
    let gate_rows = gates::parse_gates(gates::GATES_TOML, &gate_bytes)
        .map_err(|e| io_error(format!("`{}`: {e}", gates::GATES_TOML)))?
        .into_iter()
        .map(|g| g.id)
        .collect();
    let asks = {
        let p = root.join(asks::REGISTRY);
        if p.is_file() {
            Some(fs::read(&p).map_err(|e| io_error(format!("`{}`: {e}", asks::REGISTRY)))?)
        } else {
            None
        }
    };
    let programs = {
        let p = root.join(crate::programs::FILE);
        if p.is_file() {
            Some(fs::read(&p).map_err(|e| io_error(format!("`{}`: {e}", crate::programs::FILE)))?)
        } else {
            None
        }
    };
    let twin_manifests = load_twin_manifests(root)?;
    Ok(Inputs {
        parts,
        root_plan,
        contracts: contract_docs,
        registry_files,
        existing,
        allow,
        refusals: refusal_registry,
        gate_rows,
        asks,
        programs,
        twin_manifests,
    })
}

/// Read every `corpus/twins/*/manifest.tsv` in sorted order (BD-451, B3D-WP-14-62).
pub fn load_twin_manifests(root: &Path) -> Result<Vec<Doc>, RegError> {
    let dir = root.join("corpus/twins");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut dirs: Vec<String> = fs::read_dir(&dir)
        .map_err(|e| io_error(format!("`corpus/twins`: {e}")))?
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    dirs.sort();
    let mut out = Vec::new();
    for d in dirs {
        let rel = format!("corpus/twins/{d}/manifest.tsv");
        let full = root.join(&rel);
        if full.is_file() {
            out.push(Doc {
                text: read(root, &rel)?,
                file: rel,
            });
        }
    }
    Ok(out)
}

/// Run the check over the tree at `root`.
pub fn check(root: &Path) -> Result<Outcome, RegError> {
    check_as(root, None)
}

/// [`check`] with milestone `active` in place of the allowlist's own `active` when one is given (GATE-REG-01 measures
/// a named milestone).
pub fn check_as(root: &Path, active: Option<Milestone>) -> Result<Outcome, RegError> {
    let mut inp = load(root)?;
    if let Some(m) = active {
        inp.allow.active = m;
    }
    Ok(evaluate(&inp))
}

// ------------------------------------------------------------------------------------------------ gate measure

/// GATE-REG-01's planted controls in record order (BD-026 item 3), each refused 528: an App. I code with no
/// refusals.toml row, an H.1 row whose owner section no longer cites its path, a contract citing
/// `registries/unknown.toml`, a gates.toml row with no §36 gate, and (with M1 active) an M0 gate without its row.
pub const GATE_CONTROLS: [&str; 5] = [
    "reg-plan-row-without-registry-row",
    "reg-registry-row-without-citation",
    "reg-uncited-literal-path",
    "reg-gate-row-without-section-36-gate",
    "reg-gate-missing-past-milestone",
];

/// GATE-REG-01's thresholds, each met at 0 (BD-026 item 4), in [`Tally`] order.
pub const THRESHOLDS: [&str; 5] = [
    "one_directional_rows",
    "uncited_paths",
    "catalogue_mismatches",
    "missing_due_registries",
    "gate_rows_failed",
];

/// The measurement's inputs, sorted: every file the check read or catalogued, that is the allowlist, every file under
/// `registries/`, the root plan, the plan parts and every `CONTRACT.md`. The recorder hashes each with plain BLAKE3
/// and stores it as a blob.
pub fn measure_inputs(inp: &Inputs) -> Vec<String> {
    let mut inputs: Vec<String> = [
        allowlist::ALLOWLIST_TOML,
        refusals::REGISTRY,
        gates::GATES_TOML,
    ]
    .into_iter()
    .map(str::to_owned)
    .chain(inp.registry_files.iter().cloned())
    .chain([inp.root_plan.file.clone()])
    .chain(inp.parts.iter().map(|d| d.file.clone()))
    .chain(inp.contracts.iter().map(|d| d.file.clone()))
    .collect();
    inputs.sort();
    inputs.dedup();
    inputs
}

/// GATE-REG-01's measurement document (BD-026; B3D-WP-00-12 (2), B3D-WP-00-14). The tree at `root` is checked with
/// milestone `active` active. `results`: one count per [`THRESHOLDS`] name (met at 0), then `gates_pending` (§36 gates
/// without a row before their milestone) and `gates_registered` (the gates.toml rows), both informational and met.
/// `controls`: each fixture applied to a scratch copy and checked by `invoke`.
pub fn gate_measure(
    root: &Path,
    active: &str,
    fixtures: &[&str],
    invoke: &controls::Invoke<'_>,
) -> Result<MeasureDoc, RegError> {
    let milestone = Milestone::parse(active)
        .ok_or_else(|| io_error(format!("gate measure: `{active}` is not a milestone")))?;
    let mut inp = load(root)?;
    inp.allow.active = milestone;
    let o = evaluate(&inp);
    let t = o.tally;
    let counts = [
        t.one_directional_rows,
        t.uncited_paths,
        t.catalogue_mismatches,
        t.missing_due_registries,
        t.gate_rows_failed,
    ];
    let mut results: Vec<(String, String, bool)> = THRESHOLDS
        .iter()
        .zip(counts)
        .map(|(name, n)| ((*name).to_owned(), n.to_string(), n == 0))
        .collect();
    results.push((
        "gates_pending".to_owned(),
        o.pending.len().to_string(),
        true,
    ));
    results.push(("gates_registered".to_owned(), o.gate_rows.to_string(), true));
    let specs: Vec<(&str, u16)> = fixtures.iter().map(|f| (*f, REFUSAL_CODE)).collect();
    let controls = controls::run(root, "check-registries", &specs, invoke).map_err(io_error)?;
    Ok(MeasureDoc {
        inputs: measure_inputs(&inp),
        thresholds: THRESHOLDS
            .iter()
            .map(|name| ((*name).to_owned(), "0".to_owned()))
            .collect(),
        results,
        controls,
        n: 1,
        n_eff: None,
        synthetic: false,
        ..MeasureDoc::default()
    })
}

/// Under `xtask gate record`: measure the tree (controls run as child processes of this executable) and write the
/// document to `path`; returns the summary line.
fn measure_command(root: &Path, active: Milestone, path: &Path) -> Result<String, RegError> {
    let exe = std::env::current_exe()
        .map_err(|e| io_error(format!("gate measure: the running xtask: {e}")))?;
    let invoke = controls::spawn(&exe, "check-registries");
    let doc = gate_measure(root, active.name(), &GATE_CONTROLS, &invoke)?;
    controls::write(path, &doc).map_err(io_error)?;
    Ok(controls::summary("check-registries", &doc))
}

/// What `check-registries` prints for a check result: (exit, stdout, stderr). Controls run in-process through it in
/// unit tests; the binary prints it unchanged.
pub fn report(result: &Result<Outcome, RegError>) -> (u8, String, String) {
    let (mut out, mut err) = (String::new(), String::new());
    let o = match result {
        Ok(o) => o,
        Err(e) => {
            let _ = writeln!(err, "{e}");
            return (e.exit(), out, err);
        }
    };
    for (g, m) in &o.pending {
        let _ = writeln!(out, "pending {g} {m}");
    }
    if o.refusals.is_empty() {
        let asks_suffix = o.asks.as_ref().map_or_else(String::new, |a| {
            format!(
                "; asks: {} expected, {} present, {} omitted, {} extra",
                a.expected, a.present, a.omitted, a.extra
            )
        });
        let _ = writeln!(
            out,
            "check-registries: ok: {} App. H.1 rows, {} register lines, {} gate rows ({} §36 gates pending){asks_suffix}",
            o.h1_rows,
            o.register_lines,
            o.gate_rows,
            o.pending.len()
        );
        (0, out, err)
    } else {
        for r in &o.refusals {
            let _ = writeln!(err, "{r}");
        }
        (EXIT_CODE, out, err)
    }
}

/// `xtask check-registries [--root DIR]`: 0 clean (pending gates printed), 8 on any 528, 5 on an unreadable input,
/// 2 usage. With `FFOREST_GATE_MEASURE` set (under `xtask gate record`, BD-026) it also writes GATE-REG-01's
/// measurement document for the allowlist's `active` milestone, adding one summary line to stderr; an input it cannot
/// read leaves no document (the recorder then refuses 240).
pub fn check_command(args: &[String]) -> u8 {
    let root = match args {
        [] => PathBuf::from("."),
        [flag, dir] if flag == "--root" => PathBuf::from(dir),
        _ => {
            eprintln!("usage: xtask check-registries [--root DIR]");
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
