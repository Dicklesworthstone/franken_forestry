//! `CONTRACT.md` checking: `xtask check-contracts` (§31.6, BD-003; ADR-SCOPE-04). Refuses FFOREST-REF-525
//! ContractIncomplete (exit 8) for a missing contract at an inventory path, a missing, duplicated, reordered or extra
//! level-two heading, or a dangling citation.
//!
//! The inventory is the active FMT-ALLOW-1 row (B3D-WP-00-03): one `CONTRACT.md` at each crate root of its `crates`
//! and one at `<crate>/src/<module>/CONTRACT.md` for each of its `boundaries`; nothing here hard-codes the seven M0
//! boundaries. Every other `CONTRACT.md` in the tree (and the template) is checked too. Citations resolve through
//! one [`CitationSource`] per kind (B3D-WP-00-06): BD-003 registers [`RefusalCodes`]; BD-017 adds lift and analogue
//! ids ([`lifts::LiftIds`]); BD-018 adds verb names to [`sources`].
//!
//! With `FFOREST_GATE_MEASURE` set (under `xtask gate record`), the check also writes GATE-CONTRACT-01's measurement
//! document (BD-025, [`gate_measure`]).

use std::collections::BTreeSet;
use std::fmt;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::allowlist::{self, AllowFile, ClosureId};
use crate::gates::{self, MeasureDoc, Milestone, controls};
use crate::lifts;
use crate::refusals;
use crate::toml;
use crate::verbs;

pub const TEMPLATE: &str = "docs/templates/CONTRACT.md";
/// FFOREST-REF-525 ContractIncomplete (§31.9).
pub const REFUSAL_CODE: u16 = 525;
pub const EXIT_CODE: u8 = 8;
/// The nine level-two headings, in order (§31.6).
pub const HEADINGS: [&str; 9] = [
    "Purpose, layer, closure and unlock",
    "Ownership and exclusions",
    "Public types and formats",
    "Invariants and guards",
    "Refusals",
    "No claims",
    "Stack, lifts and analogues",
    "Verbs and gates",
    "Split or retirement",
];

/// A level-two heading and its 1-based line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub text: String,
    pub line: u32,
}

/// A citation token of one kind and its 1-based line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Citation {
    pub kind: &'static str,
    pub token: String,
    pub line: u32,
}

/// One citation kind: the tokens it finds in a contract and whether each resolves.
pub trait CitationSource {
    /// `"refusal"`, `"lift"` or `"verb"`.
    fn kind(&self) -> &'static str;
    fn citations(&self, text: &str) -> Vec<Citation>;
    fn resolves(&self, c: &Citation) -> bool;
}

/// `FFOREST-REF-nnn` tokens, resolved against the codes of `registries/refusals.toml` (BD-003, BD-006).
pub struct RefusalCodes {
    pub codes: BTreeSet<u16>,
}

impl CitationSource for RefusalCodes {
    fn kind(&self) -> &'static str {
        "refusal"
    }

    fn citations(&self, text: &str) -> Vec<Citation> {
        let mut out = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let mut rest = line;
            while let Some(at) = rest.find("FFOREST-REF-") {
                let tail = &rest[at + "FFOREST-REF-".len()..];
                let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
                if !digits.is_empty() {
                    out.push(Citation {
                        kind: "refusal",
                        token: format!("FFOREST-REF-{digits}"),
                        line: u32::try_from(i + 1).unwrap_or(u32::MAX),
                    });
                }
                rest = &tail[digits.len()..];
            }
        }
        out
    }

    fn resolves(&self, c: &Citation) -> bool {
        refusals::parse_code(&c.token).is_some_and(|n| self.codes.contains(&n))
    }
}

/// A check failure: 525 (exit 8), or `None` for an unreadable input (exit 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractError {
    pub code: Option<u16>,
    pub message: String,
}

impl ContractError {
    pub fn exit(&self) -> u8 {
        if self.code.is_some() { EXIT_CODE } else { 5 }
    }
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(REFUSAL_CODE) => write!(f, "FFOREST-REF-525 ContractIncomplete: {}", self.message),
            _ => f.write_str(&self.message),
        }
    }
}

fn incomplete(message: impl Into<String>) -> ContractError {
    ContractError {
        code: Some(REFUSAL_CODE),
        message: message.into(),
    }
}

fn io_error(message: impl Into<String>) -> ContractError {
    ContractError {
        code: None,
        message: format!("check-contracts: {}", message.into()),
    }
}

/// The citation sources check-contracts runs, one per kind: refusal codes (BD-003), lift and analogue ids (BD-017)
/// and verb names (BD-018).
pub fn sources(root: &Path) -> Result<Vec<Box<dyn CitationSource>>, ContractError> {
    let path = root.join(refusals::REGISTRY);
    let bytes = fs::read(&path).map_err(|e| io_error(format!("`{}`: {e}", refusals::REGISTRY)))?;
    let doc = toml::parse(refusals::REGISTRY, &bytes).map_err(|v| ContractError {
        code: Some(toml::REFUSAL_CODE),
        message: v.to_string(),
    })?;
    let reg = refusals::decode(&doc).map_err(|findings| {
        io_error(format!(
            "`{}` does not decode ({} findings; run xtask check-refusals)",
            refusals::REGISTRY,
            findings.len()
        ))
    })?;
    let refusal: Box<dyn CitationSource> = Box::new(RefusalCodes {
        codes: reg.refusals.iter().map(|r| r.code).collect(),
    });
    // BD-017: `L-nn` / `A-nn` citations resolve against registries/lifts.toml.
    let bytes = fs::read(root.join(lifts::REGISTRY))
        .map_err(|e| io_error(format!("`{}`: {e}", lifts::REGISTRY)))?;
    let lift_reg = lifts::parse(&bytes).map_err(|findings| {
        io_error(format!(
            "`{}` does not decode ({} findings; run xtask check-lifts)",
            lifts::REGISTRY,
            findings.len()
        ))
    })?;
    let lift: Box<dyn CitationSource> = Box::new(lifts::LiftIds {
        ids: lifts::ids(&lift_reg),
    });
    // BD-018: `fforest …` verb citations resolve against registries/verbs.toml names and aliases.
    let bytes = fs::read(root.join(verbs::REGISTRY))
        .map_err(|e| io_error(format!("`{}`: {e}", verbs::REGISTRY)))?;
    let verb_reg = verbs::parse(verbs::REGISTRY, &bytes).map_err(|findings| {
        io_error(format!(
            "`{}` does not decode ({} findings; run xtask check-verbs --static)",
            verbs::REGISTRY,
            findings.len()
        ))
    })?;
    let verb: Box<dyn CitationSource> = Box::new(verbs::VerbNames {
        names: verbs::names(&verb_reg),
    });
    Ok(vec![refusal, lift, verb])
}

/// A parsed contract: its level-two sections (heading and body) and the citations every source found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contract {
    pub sections: Vec<(Heading, String)>,
    pub citations: Vec<Citation>,
}

/// The level-two headings of a Markdown text: lines `## <text>` outside fenced code blocks (`###` and deeper do not
/// count).
pub fn headings(text: &str) -> Vec<Heading> {
    let mut out = Vec::new();
    let mut fenced = false;
    for (i, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if !fenced && let Some(h) = line.strip_prefix("## ") {
            out.push(Heading {
                text: h.trim_end().to_owned(),
                line: u32::try_from(i + 1).unwrap_or(u32::MAX),
            });
        }
    }
    out
}

/// Parse a contract's text (BD-018's `substrate crate contract` reads this).
pub fn parse_text(text: &str, sources: &[Box<dyn CitationSource>]) -> Contract {
    let lines: Vec<&str> = text.lines().collect();
    let hs = headings(text);
    let mut sections = Vec::new();
    for (k, h) in hs.iter().enumerate() {
        let start = h.line as usize;
        let end = hs.get(k + 1).map_or(lines.len(), |n| n.line as usize - 1);
        sections.push((
            h.clone(),
            lines[start.min(end)..end].join("\n").trim().to_owned(),
        ));
    }
    let citations = sources.iter().flat_map(|s| s.citations(text)).collect();
    Contract {
        sections,
        citations,
    }
}

/// Parse the contract file at `path`.
pub fn parse(path: &Path, sources: &[Box<dyn CitationSource>]) -> Result<Contract, ContractError> {
    let text =
        fs::read_to_string(path).map_err(|e| io_error(format!("`{}`: {e}", path.display())))?;
    Ok(parse_text(&text, sources))
}

/// The heading and citation defects of one contract's text; `file` names it in each refusal.
pub fn check_text(
    file: &str,
    text: &str,
    sources: &[Box<dyn CitationSource>],
) -> Vec<ContractError> {
    let mut out = Vec::new();
    let hs = headings(text);
    for want in HEADINGS {
        let lines: Vec<u32> = hs
            .iter()
            .filter(|h| h.text == want)
            .map(|h| h.line)
            .collect();
        match lines.len() {
            0 => out.push(incomplete(format!("{file}: missing heading `## {want}`"))),
            1 => {}
            _ => out.push(incomplete(format!(
                "{file}: duplicate heading `## {want}` (lines {})",
                lines
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))),
        }
    }
    for h in &hs {
        if !HEADINGS.contains(&h.text.as_str()) {
            out.push(incomplete(format!(
                "{file}:{}: level-two heading `## {}` is not one of the nine contract headings",
                h.line, h.text
            )));
        }
    }
    // Order: the first occurrence of each known heading must follow template order.
    let mut seen = BTreeSet::new();
    let found: Vec<&str> = hs
        .iter()
        .map(|h| h.text.as_str())
        .filter(|t| HEADINGS.contains(t) && seen.insert(*t))
        .collect();
    let expected: Vec<&str> = HEADINGS
        .iter()
        .copied()
        .filter(|h| found.contains(h))
        .collect();
    if found != expected {
        out.push(incomplete(format!(
            "{file}: headings out of order: found `{}`, expected `{}`",
            found.join("` > `"),
            expected.join("` > `")
        )));
    }
    for s in sources {
        for c in s.citations(text) {
            if !s.resolves(&c) {
                out.push(incomplete(format!(
                    "{file}:{}: dangling {} citation `{}`",
                    c.line,
                    s.kind(),
                    c.token
                )));
            }
        }
    }
    out
}

/// The repository-relative crate directory of `krate` in `closure`.
fn crate_dir(closure: ClosureId, krate: &str) -> Option<String> {
    closure.crate_dir(krate)
}

/// The required contract paths for the active row: crate roots of its `crates`, then its `boundaries`.
pub fn inventory(file: &AllowFile) -> Result<Vec<String>, ContractError> {
    let row = file.row(file.active).ok_or_else(|| {
        incomplete(format!(
            "active = \"{}\" has no [[allow]] row in {}",
            file.active,
            allowlist::ALLOWLIST_TOML
        ))
    })?;
    let mut paths = BTreeSet::new();
    for (closure, names) in &row.crates {
        for name in names {
            if let Some(dir) = crate_dir(*closure, name) {
                paths.insert(format!("{dir}/CONTRACT.md"));
            }
        }
    }
    for b in &row.boundaries {
        let (krate, module) = b
            .split_once("::")
            .ok_or_else(|| incomplete(format!("boundary `{b}` is not a `crate::module` string")))?;
        let dir = row
            .closure_of(krate)
            .and_then(|c| crate_dir(c, krate))
            .ok_or_else(|| {
                incomplete(format!(
                    "boundary `{b}`: crate `{krate}` is not on the active row"
                ))
            })?;
        paths.insert(format!("{dir}/src/{module}/CONTRACT.md"));
    }
    Ok(paths.into_iter().collect())
}

/// Every `CONTRACT.md` under `root` (repository-relative), skipping hidden directories and `target`.
fn found_contracts(root: &Path, rel: &str, out: &mut Vec<String>) {
    let Ok(rd) = fs::read_dir(root.join(rel)) else {
        return;
    };
    let mut entries: Vec<_> = rd.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            if !name.starts_with('.') && name != "target" {
                found_contracts(root, &child, out);
            }
        } else if name == "CONTRACT.md" {
            out.push(child);
        }
    }
}

/// Every `CONTRACT.md` under `root`, repository-relative and in walk order (hidden directories and `target` skipped).
/// `xtask check-registries` (BD-008) scans the same set.
pub fn contract_files(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    found_contracts(root, "", &mut out);
    out
}

/// The result of a check: the row it checked, the required inventory, the contracts checked and every refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub active: Milestone,
    pub inventory: Vec<String>,
    pub checked: Vec<String>,
    pub refusals: Vec<ContractError>,
}

/// Run the check over the tree at `root`.
pub fn check(root: &Path) -> Result<Outcome, ContractError> {
    check_as(root, None)
}

/// [`check`] against the row of milestone `active` instead of the allowlist's own `active` when one is given
/// (GATE-CONTRACT-01 measures a named row).
pub fn check_as(root: &Path, active: Option<Milestone>) -> Result<Outcome, ContractError> {
    let bytes = fs::read(root.join(allowlist::ALLOWLIST_TOML))
        .map_err(|e| io_error(format!("`{}`: {e}", allowlist::ALLOWLIST_TOML)))?;
    let mut file = allowlist::parse_allowlist(allowlist::ALLOWLIST_TOML, &bytes).map_err(|e| {
        ContractError {
            code: e.code,
            message: e.to_string(),
        }
    })?;
    if let Some(m) = active {
        file.active = m;
    }
    let sources = sources(root)?;
    let inventory = inventory(&file)?;
    let mut refusals = Vec::new();
    for p in &inventory {
        if !root.join(p).is_file() {
            refusals.push(incomplete(format!(
                "{p}: missing contract (an inventory path of the active {} row)",
                file.active
            )));
        }
    }
    let mut checked = Vec::new();
    found_contracts(root, "", &mut checked);
    if root.join(TEMPLATE).is_file() && !checked.iter().any(|c| c == TEMPLATE) {
        checked.push(TEMPLATE.to_owned());
    }
    for rel in &checked {
        let text =
            fs::read_to_string(root.join(rel)).map_err(|e| io_error(format!("`{rel}`: {e}")))?;
        refusals.extend(check_text(rel, &text, &sources));
    }
    Ok(Outcome {
        active: file.active,
        inventory,
        checked,
        refusals,
    })
}

// ------------------------------------------------------------------------------------------------ gate measure

/// GATE-CONTRACT-01's planted controls, in record order (BD-025 item 3): a boundary contract missing a heading, then a
/// contract citing a refusal code with no registry row; each is refused 525.
pub const GATE_CONTROLS: [&str; 2] = ["contract-missing-heading", "contract-unknown-refusal"];

/// The registries the check reads (BD-025 item 4).
const MEASURED_REGISTRIES: [&str; 4] = [
    allowlist::ALLOWLIST_TOML,
    refusals::REGISTRY,
    verbs::REGISTRY,
    lifts::REGISTRY,
];

/// The measurement's inputs: the four registries and each inventory contract that exists, sorted. The recorder hashes
/// each with plain BLAKE3 and stores it as a blob.
pub fn measure_inputs(root: &Path, inventory: &[String]) -> Vec<String> {
    let mut inputs: Vec<String> = MEASURED_REGISTRIES
        .iter()
        .map(|r| (*r).to_owned())
        .chain(inventory.iter().filter(|p| root.join(p).is_file()).cloned())
        .collect();
    inputs.sort();
    inputs.dedup();
    inputs
}

/// How many of the nine headings `text` lacks (the defect [`check_text`] reports as `missing heading`).
pub fn missing_headings(text: &str) -> usize {
    let hs = headings(text);
    HEADINGS
        .iter()
        .filter(|want| !hs.iter().any(|h| h.text == **want))
        .count()
}

/// How many citations in `text` no source resolves (the defect [`check_text`] reports as `dangling ... citation`).
pub fn dangling_citations(text: &str, sources: &[Box<dyn CitationSource>]) -> usize {
    sources
        .iter()
        .map(|s| s.citations(text).iter().filter(|c| !s.resolves(c)).count())
        .sum()
}

/// GATE-CONTRACT-01's measurement document (BD-025; B3D-WP-00-12 (2)). The tree at `root` is checked against the row
/// of milestone `active`. `results`: `contracts`, the inventory contracts present (met when every one of the row's
/// inventory is), then `missing_headings` and `dangling_citations` over every contract checked (each met at 0). The
/// other heading defects (duplicate, reordered, extra) refuse 525 and so show in the check's exit. `controls`: each
/// fixture applied to a scratch copy and checked by `invoke`.
pub fn gate_measure(
    root: &Path,
    active: &str,
    fixtures: &[&str],
    invoke: &controls::Invoke<'_>,
) -> Result<MeasureDoc, ContractError> {
    let milestone = Milestone::parse(active)
        .ok_or_else(|| io_error(format!("gate measure: `{active}` is not a milestone")))?;
    let outcome = check_as(root, Some(milestone))?;
    let sources = sources(root)?;
    let (mut missing, mut dangling) = (0, 0);
    for rel in &outcome.checked {
        let text =
            fs::read_to_string(root.join(rel)).map_err(|e| io_error(format!("`{rel}`: {e}")))?;
        missing += missing_headings(&text);
        dangling += dangling_citations(&text, &sources);
    }
    let present = outcome
        .inventory
        .iter()
        .filter(|p| root.join(p).is_file())
        .count();
    let count = |name: &str, n: usize| (name.to_owned(), n.to_string(), n == 0);
    let specs: Vec<(&str, u16)> = fixtures.iter().map(|f| (*f, REFUSAL_CODE)).collect();
    let controls = controls::run(root, "check-contracts", &specs, invoke).map_err(io_error)?;
    Ok(MeasureDoc {
        inputs: measure_inputs(root, &outcome.inventory),
        thresholds: vec![
            ("missing_headings".to_owned(), "0".to_owned()),
            ("dangling_citations".to_owned(), "0".to_owned()),
        ],
        results: vec![
            (
                "contracts".to_owned(),
                present.to_string(),
                present == outcome.inventory.len(),
            ),
            count("missing_headings", missing),
            count("dangling_citations", dangling),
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
fn measure_command(root: &Path, active: Milestone, path: &Path) -> Result<String, ContractError> {
    let exe = std::env::current_exe()
        .map_err(|e| io_error(format!("gate measure: the running xtask: {e}")))?;
    let invoke = controls::spawn(&exe, "check-contracts");
    let doc = gate_measure(root, active.name(), &GATE_CONTROLS, &invoke)?;
    controls::write(path, &doc).map_err(io_error)?;
    Ok(controls::summary("check-contracts", &doc))
}

/// What `check-contracts` prints for a check result: (exit, stdout, stderr). Controls run in-process through it in
/// unit tests; the binary prints it unchanged.
pub fn report(result: &Result<Outcome, ContractError>) -> (u8, String, String) {
    let (mut out, mut err) = (String::new(), String::new());
    let code = match result {
        Err(e) => {
            let _ = writeln!(err, "{e}");
            e.exit()
        }
        Ok(o) if o.refusals.is_empty() => {
            let _ = writeln!(
                out,
                "check-contracts: ok: {} inventory contracts, {} contracts checked",
                o.inventory.len(),
                o.checked.len()
            );
            0
        }
        Ok(o) => {
            for r in &o.refusals {
                let _ = writeln!(err, "{r}");
            }
            EXIT_CODE
        }
    };
    (code, out, err)
}

/// `xtask check-contracts [--root DIR]`: 0 clean, 8 on any 525 (or a 523/527 reading the allowlist), 5 on an
/// unreadable input, 2 usage. With `FFOREST_GATE_MEASURE` set (under `xtask gate record`, BD-025) it also writes
/// GATE-CONTRACT-01's measurement document for the allowlist's `active` row, adding one summary line to stderr; an
/// input it cannot read leaves no document (the recorder then refuses 240).
pub fn check_command(args: &[String]) -> u8 {
    let root = match args {
        [] => PathBuf::from("."),
        [flag, dir] if flag == "--root" => PathBuf::from(dir),
        _ => {
            eprintln!("usage: xtask check-contracts [--root DIR]");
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
