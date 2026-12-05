//! `xtask check-programs` (§5.3 ADR-EXPAND-01, BD-635; layer T, std only).
//!
//! Validates `registries/programs.toml` against schema, enum spellings, retire/park rules,
//! `[[outcome]]` evidence refs, `.beads/issues.jsonl` dependency ancestry & milestone closers,
//! and provides the GATE-REG-01 both-ways comparison against the §5.3 table.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::p8::{self, Value as JsonValue};
use crate::registries::{Doc, RegError};
use crate::toml::{self, Table, Value as TomlValue};

pub const FILE: &str = "registries/programs.toml";
pub const ISSUES: &str = ".beads/issues.jsonl";
pub const EXIT_CODE: u8 = 8;

pub const PROGRAM_IDS: [&str; 10] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];
pub const BRIDGE_STAGES: [&str; 6] = [
    "physical",
    "total_surplus",
    "owner_allocation",
    "owner_cash",
    "net_after_costs_and_risk",
    "none",
];
pub const EVIDENCE_CLASSES: [&str; 8] = [
    "Measured",
    "Derived",
    "ModelledCalibrated",
    "ModelledUncalibrated",
    "Transferred",
    "Elicited",
    "Assumed",
    "Assertion",
];
pub const TRACKS: [&str; 2] = ["Qualified", "UnqualifiedResearch"];
pub const REAL_ELIGIBILITIES: [&str; 3] = ["RealSourceData", "RealOutcomeClaim", "RealAction"];
pub const MILESTONES: [&str; 5] = ["M0", "M1", "M2", "M3", "M4"];
pub const EVIDENCE_OUTCOMES: [&str; 6] = [
    "ConfirmedUseful",
    "ConfirmedHarmful",
    "PracticallyEquivalent",
    "InsufficientEvidence",
    "BlockedByData",
    "InvalidMechanism",
];
pub const REQUIRED_STOP_ON: [&str; 2] = ["ConfirmedHarmful", "InvalidMechanism"];
pub const REQUIRED_PARK_ON: [&str; 2] = ["InsufficientEvidence", "BlockedByData"];
pub const MILESTONE_CLOSERS: [(&str, usize); 5] = [
    ("BD-330", 0),
    ("BD-349", 1),
    ("BD-348", 2),
    ("BD-499", 3),
    ("BD-529", 4),
];

const PROGRAM_KEYS: [&str; 13] = [
    "id",
    "bridge_stage",
    "first_experiment",
    "acceptance",
    "evidence_class",
    "track",
    "real_eligibility",
    "target",
    "depends",
    "stop_on",
    "park_on",
    "reentry",
    "beads",
];
const OUTCOME_KEYS: [&str; 4] = ["program", "experiment", "outcome", "evidence_ref"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramRow {
    pub id: String,
    pub bridge_stage: String,
    pub first_experiment: String,
    pub acceptance: String,
    pub evidence_class: String,
    pub track: String,
    pub real_eligibility: Vec<String>,
    pub target: String,
    pub depends: Vec<String>,
    pub stop_on: Vec<String>,
    pub park_on: Vec<String>,
    pub reentry: String,
    pub beads: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutcomeRow {
    pub program: String,
    pub experiment: String,
    pub outcome: String,
    pub evidence_ref: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Register {
    pub programs: Vec<ProgramRow>,
    pub outcomes: Vec<OutcomeRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub file: String,
    pub row: String,
    pub key: String,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: row={} key={}: {}", self.file, self.row, self.key, self.message)
    }
}

#[derive(Debug, Clone, Default)]
pub struct BeadGraph {
    /// All known plan ids (`external_ref` values in `.beads/issues.jsonl`).
    pub plan_ids: BTreeSet<String>,
    /// Direct `blocks` dependencies (`bead -> set of blocker plan ids`).
    pub blocks: BTreeMap<String, BTreeSet<String>>,
}

impl BeadGraph {
    /// Load `plan_ids` and direct `blocks` edges from a `br` JSONL export.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut id_to_ref: BTreeMap<String, String> = BTreeMap::new();
        let mut raw_edges: Vec<(String, String)> = Vec::new();
        for (idx, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let val = p8::parse_lenient(trimmed.as_bytes())
                .map_err(|e| format!("issues.jsonl:{}: {e}", idx + 1))?;
            let Some(id) = val.get("id").and_then(JsonValue::as_str) else {
                continue;
            };
            if let Some(ext) = val.get("external_ref").and_then(JsonValue::as_str)
                && !ext.is_empty()
            {
                id_to_ref.insert(id.to_owned(), ext.to_owned());
            }
            if let Some(deps) = val.get("dependencies").and_then(JsonValue::as_array) {
                for dep in deps {
                    if dep.get("type").and_then(JsonValue::as_str) == Some("blocks")
                        && let Some(target) = dep.get("depends_on_id").and_then(JsonValue::as_str)
                    {
                        raw_edges.push((id.to_owned(), target.to_owned()));
                    }
                }
            }
        }
        let mut graph = Self::default();
        for ext in id_to_ref.values() {
            graph.plan_ids.insert(ext.clone());
        }
        for (from_id, to_id) in raw_edges {
            if let (Some(from_ref), Some(to_ref)) = (id_to_ref.get(&from_id), id_to_ref.get(&to_id))
            {
                graph
                    .blocks
                    .entry(from_ref.clone())
                    .or_default()
                    .insert(to_ref.clone());
            }
        }
        Ok(graph)
    }

    pub fn transitive_ancestors(&self, seeds: &[String]) -> BTreeSet<String> {
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();
        for s in seeds {
            if let Some(direct) = self.blocks.get(s) {
                for d in direct {
                    if visited.insert(d.clone()) {
                        queue.push_back(d.clone());
                    }
                }
            }
        }
        while let Some(cur) = queue.pop_front() {
            if let Some(nexts) = self.blocks.get(&cur) {
                for n in nexts {
                    if visited.insert(n.clone()) {
                        queue.push_back(n.clone());
                    }
                }
            }
        }
        visited
    }
}

fn finding(file: &str, row: impl Into<String>, key: &str, msg: impl Into<String>) -> Finding {
    Finding {
        file: file.to_owned(),
        row: row.into(),
        key: key.to_owned(),
        message: msg.into(),
    }
}

fn get_str<'a>(
    t: &'a Table,
    file: &str,
    row: &str,
    key: &str,
    findings: &mut Vec<Finding>,
) -> Option<&'a str> {
    match t.get(key) {
        Some(TomlValue::Str(s)) => Some(s.as_str()),
        Some(_) => {
            findings.push(finding(file, row, key, "expected a string"));
            None
        }
        None => {
            findings.push(finding(file, row, key, "missing required key"));
            None
        }
    }
}

fn get_str_vec(
    t: &Table,
    file: &str,
    row: &str,
    key: &str,
    findings: &mut Vec<Finding>,
) -> Option<Vec<String>> {
    match t.get(key) {
        Some(TomlValue::Array(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    TomlValue::Str(s) => out.push(s.clone()),
                    _ => {
                        findings.push(finding(file, row, key, "expected an array of strings"));
                        return None;
                    }
                }
            }
            Some(out)
        }
        Some(_) => {
            findings.push(finding(file, row, key, "expected an array of strings"));
            None
        }
        None => {
            findings.push(finding(file, row, key, "missing required key"));
            None
        }
    }
}

pub fn load(root: &Path) -> Result<Register, Vec<Finding>> {
    let path = root.join(FILE);
    let bytes = fs::read(&path).map_err(|e| vec![finding(FILE, "-", "-", format!("read failed: {e}"))])?;
    parse(FILE, &bytes)
}

pub fn parse(file: &str, bytes: &[u8]) -> Result<Register, Vec<Finding>> {
    let doc = toml::parse(file, bytes).map_err(|v| vec![finding(file, "-", "-", v.to_string())])?;
    let mut findings = Vec::new();
    let mut reg = Register::default();

    for (key, _) in &doc.root.entries {
        if key != "program" && key != "outcome" {
            findings.push(finding(file, "-", key, "unknown top-level key"));
        }
    }

    if let Some(val) = doc.root.get("program") {
        let TomlValue::Array(items) = val else {
            findings.push(finding(file, "-", "program", "expected [[program]] array of tables"));
            return Err(findings);
        };
        for (idx, item) in items.iter().enumerate() {
            let TomlValue::Table(t) = item else {
                findings.push(finding(file, format!("#{idx}"), "program", "expected table"));
                continue;
            };
            let row_label = match t.get("id") {
                Some(TomlValue::Str(s)) => s.clone(),
                _ => format!("program[{idx}]"),
            };
            for (k, _) in &t.entries {
                if !PROGRAM_KEYS.contains(&k.as_str()) {
                    findings.push(finding(file, &row_label, k, "unknown key in [[program]]"));
                }
            }
            let id = get_str(t, file, &row_label, "id", &mut findings);
            let bridge_stage = get_str(t, file, &row_label, "bridge_stage", &mut findings);
            let first_experiment = get_str(t, file, &row_label, "first_experiment", &mut findings);
            let acceptance = get_str(t, file, &row_label, "acceptance", &mut findings);
            let evidence_class = get_str(t, file, &row_label, "evidence_class", &mut findings);
            let track = get_str(t, file, &row_label, "track", &mut findings);
            let real_eligibility = get_str_vec(t, file, &row_label, "real_eligibility", &mut findings);
            let target = get_str(t, file, &row_label, "target", &mut findings);
            let depends = get_str_vec(t, file, &row_label, "depends", &mut findings);
            let stop_on = get_str_vec(t, file, &row_label, "stop_on", &mut findings);
            let park_on = get_str_vec(t, file, &row_label, "park_on", &mut findings);
            let reentry = get_str(t, file, &row_label, "reentry", &mut findings);
            let beads = get_str_vec(t, file, &row_label, "beads", &mut findings);

            if let (
                Some(id),
                Some(bridge_stage),
                Some(first_experiment),
                Some(acceptance),
                Some(evidence_class),
                Some(track),
                Some(real_eligibility),
                Some(target),
                Some(depends),
                Some(stop_on),
                Some(park_on),
                Some(reentry),
                Some(beads),
            ) = (
                id,
                bridge_stage,
                first_experiment,
                acceptance,
                evidence_class,
                track,
                real_eligibility,
                target,
                depends,
                stop_on,
                park_on,
                reentry,
                beads,
            ) {
                reg.programs.push(ProgramRow {
                    id: id.to_owned(),
                    bridge_stage: bridge_stage.to_owned(),
                    first_experiment: first_experiment.to_owned(),
                    acceptance: acceptance.to_owned(),
                    evidence_class: evidence_class.to_owned(),
                    track: track.to_owned(),
                    real_eligibility,
                    target: target.to_owned(),
                    depends,
                    stop_on,
                    park_on,
                    reentry: reentry.to_owned(),
                    beads,
                });
            }
        }
    }

    if let Some(val) = doc.root.get("outcome") {
        let TomlValue::Array(items) = val else {
            findings.push(finding(file, "-", "outcome", "expected [[outcome]] array of tables"));
            return Err(findings);
        };
        for (idx, item) in items.iter().enumerate() {
            let TomlValue::Table(t) = item else {
                findings.push(finding(file, format!("outcome[{idx}]"), "outcome", "expected table"));
                continue;
            };
            let row_label = format!("outcome[{idx}]");
            for (k, _) in &t.entries {
                if !OUTCOME_KEYS.contains(&k.as_str()) {
                    findings.push(finding(file, &row_label, k, "unknown key in [[outcome]]"));
                }
            }
            let program = get_str(t, file, &row_label, "program", &mut findings);
            let experiment = get_str(t, file, &row_label, "experiment", &mut findings);
            let outcome = get_str(t, file, &row_label, "outcome", &mut findings);
            let evidence_ref = get_str(t, file, &row_label, "evidence_ref", &mut findings);
            if let (Some(program), Some(experiment), Some(outcome), Some(evidence_ref)) =
                (program, experiment, outcome, evidence_ref)
            {
                reg.outcomes.push(OutcomeRow {
                    program: program.to_owned(),
                    experiment: experiment.to_owned(),
                    outcome: outcome.to_owned(),
                    evidence_ref: evidence_ref.to_owned(),
                });
            }
        }
    }

    if findings.is_empty() {
        Ok(reg)
    } else {
        Err(findings)
    }
}

pub fn latest_outcome<'a>(reg: &'a Register, program: &str) -> Option<&'a OutcomeRow> {
    reg.outcomes.iter().rev().find(|o| o.program == program)
}

fn is_lower_hex(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn valid_evidence_ref(raw: &str) -> bool {
    if let Some(hex) = raw.strip_prefix("gate=") {
        return hex.len() == 64 && is_lower_hex(hex);
    }
    if let Some(rest) = raw.strip_prefix("output=")
        && let Some((hex, cmd_part)) = rest.split_once(" command=")
    {
        if !(16..=64).contains(&hex.len()) || !is_lower_hex(hex) {
            return false;
        }
        let Ok(val) = p8::parse_lenient(cmd_part.as_bytes()) else {
            return false;
        };
        return val
            .as_array()
            .is_some_and(|arr| !arr.is_empty() && arr.iter().all(|v| v.as_str().is_some()));
    }
    false
}

fn valid_bd_id(s: &str) -> bool {
    s.strip_prefix("BD-")
        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}

fn milestone_rank(m: &str) -> Option<usize> {
    MILESTONES.iter().position(|x| *x == m)
}

pub fn check(reg: &Register, graph: &BeadGraph) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut seen_ids = BTreeSet::new();

    for p in &reg.programs {
        if !PROGRAM_IDS.contains(&p.id.as_str()) {
            findings.push(finding(FILE, &p.id, "id", "program id must be A..J"));
        } else if !seen_ids.insert(p.id.clone()) {
            findings.push(finding(FILE, &p.id, "id", "duplicate program id"));
        }
        if !BRIDGE_STAGES.contains(&p.bridge_stage.as_str()) {
            findings.push(finding(FILE, &p.id, "bridge_stage", "unknown bridge_stage spelling"));
        }
        if p.first_experiment.trim().is_empty() {
            findings.push(finding(FILE, &p.id, "first_experiment", "must be non-empty"));
        }
        if p.acceptance.trim().is_empty() {
            findings.push(finding(FILE, &p.id, "acceptance", "must be non-empty"));
        }
        if !EVIDENCE_CLASSES.contains(&p.evidence_class.as_str()) {
            findings.push(finding(FILE, &p.id, "evidence_class", "unknown EvidenceClass spelling"));
        }
        if !TRACKS.contains(&p.track.as_str()) {
            findings.push(finding(FILE, &p.id, "track", "track must be Qualified or UnqualifiedResearch"));
        }
        let mut seen_elig = BTreeSet::new();
        for e in &p.real_eligibility {
            if !REAL_ELIGIBILITIES.contains(&e.as_str()) {
                findings.push(finding(
                    FILE,
                    &p.id,
                    "real_eligibility",
                    format!("unknown RealEligibility `{e}`"),
                ));
            } else if !seen_elig.insert(e) {
                findings.push(finding(
                    FILE,
                    &p.id,
                    "real_eligibility",
                    format!("duplicate RealEligibility `{e}`"),
                ));
            }
        }
        if p.stop_on.iter().map(String::as_str).collect::<Vec<_>>() != REQUIRED_STOP_ON {
            findings.push(finding(
                FILE,
                &p.id,
                "stop_on",
                "stop_on must equal [\"ConfirmedHarmful\", \"InvalidMechanism\"]",
            ));
        }
        if p.park_on.iter().map(String::as_str).collect::<Vec<_>>() != REQUIRED_PARK_ON {
            findings.push(finding(
                FILE,
                &p.id,
                "park_on",
                "park_on must equal [\"InsufficientEvidence\", \"BlockedByData\"]",
            ));
        }
        if p.beads.is_empty() {
            findings.push(finding(FILE, &p.id, "beads", "must name at least one bead"));
        }
        for b in &p.beads {
            if !valid_bd_id(b) || !graph.plan_ids.contains(b) {
                findings.push(finding(
                    FILE,
                    &p.id,
                    "beads",
                    format!("unknown or malformed bead id `{b}`"),
                ));
            }
        }
        for d in &p.depends {
            if !valid_bd_id(d) || !graph.plan_ids.contains(d) {
                findings.push(finding(
                    FILE,
                    &p.id,
                    "depends",
                    format!("unknown or malformed dependency bead id `{d}`"),
                ));
            }
        }

        // Rule 7 (B3D-WP-20-03): depends must equal sorted direct blocks edges of beads minus beads itself.
        let bead_set: BTreeSet<&str> = p.beads.iter().map(String::as_str).collect();
        let mut expected_deps = BTreeSet::new();
        for b in &p.beads {
            if let Some(direct) = graph.blocks.get(b) {
                for dep in direct {
                    if !bead_set.contains(dep.as_str()) {
                        expected_deps.insert(dep.clone());
                    }
                }
            }
        }
        let expected_vec: Vec<String> = expected_deps.into_iter().collect();
        if p.depends != expected_vec {
            findings.push(finding(
                FILE,
                &p.id,
                "depends",
                format!("expected direct blocks {:?}, found {:?}", expected_vec, p.depends),
            ));
        }

        // Rule 6: target must be strictly after every ancestor milestone closer.
        match milestone_rank(&p.target) {
            None => findings.push(finding(FILE, &p.id, "target", "target must be M0..M4")),
            Some(target_rank) => {
                let ancestors = graph.transitive_ancestors(&p.beads);
                for (closer, closer_rank) in MILESTONE_CLOSERS {
                    if ancestors.contains(closer) && target_rank <= closer_rank {
                        findings.push(finding(
                            FILE,
                            &p.id,
                            "target",
                            format!(
                                "target {} is at or before ancestor milestone closer {} ({})",
                                p.target, closer, MILESTONES[closer_rank]
                            ),
                        ));
                    }
                }
            }
        }

        // Rule 8 (B3D-WP-20-11): Qualified requires latest outcome ConfirmedUseful with gate=...
        if p.track == "Qualified" {
            let ok = latest_outcome(reg, &p.id).is_some_and(|o| {
                o.outcome == "ConfirmedUseful"
                    && o.evidence_ref.starts_with("gate=")
                    && valid_evidence_ref(&o.evidence_ref)
            });
            if !ok {
                findings.push(finding(
                    FILE,
                    &p.id,
                    "track",
                    "track = Qualified requires latest [[outcome]] to be ConfirmedUseful with gate=<GateRecordId>",
                ));
            }
        }
    }

    for id in PROGRAM_IDS {
        if !seen_ids.contains(id) {
            findings.push(finding(FILE, id, "id", "missing §5.3 program row"));
        }
    }

    // Rule 5: Outcomes
    for (idx, o) in reg.outcomes.iter().enumerate() {
        let row_label = format!("outcome[{idx}]");
        if !seen_ids.contains(&o.program) {
            findings.push(finding(
                FILE,
                &row_label,
                "program",
                format!("unknown program `{}`", o.program),
            ));
        }
        if o.experiment.trim().is_empty() {
            findings.push(finding(FILE, &row_label, "experiment", "must be non-empty"));
        }
        if !EVIDENCE_OUTCOMES.contains(&o.outcome.as_str()) {
            findings.push(finding(
                FILE,
                &row_label,
                "outcome",
                format!("unknown EvidenceOutcome `{}`", o.outcome),
            ));
        }
        if !valid_evidence_ref(&o.evidence_ref) {
            findings.push(finding(
                FILE,
                &row_label,
                "evidence_ref",
                "evidence_ref must be gate=<64hex> or output=<16..64hex> command=[...]",
            ));
        }
    }

    findings
}

/// Infer the first §20 ValueBridge stage named in the §5.3 table's Value mechanism cell (A-H).
fn first_stage_from_table_cell(cell: &str) -> Option<&'static str> {
    let lower = cell.to_ascii_lowercase();
    let paren = lower.rsplit_once('(')?.1.trim_end_matches(')').trim();
    let first = paren
        .split(['→', ','])
        .next()
        .unwrap_or(paren)
        .trim();
    if first.starts_with("physical") {
        Some("physical")
    } else if first.starts_with("total surplus") {
        Some("total_surplus")
    } else if first.starts_with("allocation") || first.starts_with("owner allocation") {
        Some("owner_allocation")
    } else if first.starts_with("owner cash") {
        Some("owner_cash")
    } else if first.starts_with("net after") {
        Some("net_after_costs_and_risk")
    } else {
        None
    }
}

/// GATE-REG-01 both-ways comparison of `registries/programs.toml` against the §5.3 table in
/// `planning/plan_parts/` (BD-635, B3D-WP-20-04).
pub fn check_plan_table_parity(parts: &[Doc], bytes: &[u8]) -> Vec<RegError> {
    let reg_err = |msg: String| RegError {
        code: Some(528),
        message: msg,
    };
    let reg = match parse(FILE, bytes) {
        Ok(r) => r,
        Err(fs) => {
            return fs
                .into_iter()
                .map(|f| reg_err(format!("{FILE} (§5.3): {f}")))
                .collect();
        }
    };

    // Locate `### 5.3 Expansion programs` table in plan parts.
    let mut table_rows: BTreeMap<String, (Option<&'static str>, String, Vec<String>)> =
        BTreeMap::new();
    let mut found_heading = false;
    for doc in parts {
        let lines: Vec<&str> = doc.text.lines().collect();
        let Some(start) = lines
            .iter()
            .position(|l| l.starts_with("### 5.3 Expansion programs"))
        else {
            continue;
        };
        found_heading = true;
        for line in &lines[start + 1..] {
            if line.starts_with("## ") || line.starts_with("### ") {
                break;
            }
            let trimmed = line.trim();
            if !trimmed.starts_with('|') {
                continue;
            }
            let cells: Vec<&str> = trimmed
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            if cells.len() < 6
                || cells[0].starts_with("Program")
                || cells[0].chars().all(|c| c == '-' || c == ' ')
            {
                continue;
            }
            let Some((id_part, _)) = cells[0].split_once('.') else {
                continue;
            };
            let id = id_part.trim().to_owned();
            let stage = first_stage_from_table_cell(cells[2]);
            let target = cells[4].trim().to_owned();
            let beads: Vec<String> = cells[5]
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect();
            table_rows.insert(id, (stage, target, beads));
        }
        break;
    }

    let mut out = Vec::new();
    if !found_heading {
        out.push(reg_err(format!(
            "{FILE}: §5.3 Expansion programs heading not found under planning/plan_parts/"
        )));
        return out;
    }

    let by_id: BTreeMap<&str, &ProgramRow> =
        reg.programs.iter().map(|p| (p.id.as_str(), p)).collect();

    for (id, (stage, target, beads)) in &table_rows {
        let Some(row) = by_id.get(id.as_str()) else {
            out.push(reg_err(format!(
                "{FILE}: §5.3 table program `{id}` has no [[program]] row"
            )));
            continue;
        };
        if row.target != *target {
            out.push(reg_err(format!(
                "{FILE}: program `{id}` target `{}` disagrees with §5.3 table `{target}`",
                row.target
            )));
        }
        if row.beads != *beads {
            out.push(reg_err(format!(
                "{FILE}: program `{id}` beads {:?} disagree with §5.3 table {:?}",
                row.beads, beads
            )));
        }
        if ("A"..="H").contains(&id.as_str())
            && stage.is_none_or(|s| row.bridge_stage != s)
        {
            out.push(reg_err(format!(
                "{FILE}: program `{id}` bridge_stage `{}` disagrees with §5.3 table ({stage:?})",
                row.bridge_stage
            )));
        }
    }
    for row in &reg.programs {
        if !table_rows.contains_key(&row.id) {
            out.push(reg_err(format!(
                "{FILE}: [[program]] `{}` has no row in §5.3 table",
                row.id
            )));
        }
    }
    out
}

pub fn check_command(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("usage: xtask check-programs [--root <dir>]");
                    return 2;
                };
                root = PathBuf::from(v);
                i += 2;
            }
            _ => {
                eprintln!("usage: xtask check-programs [--root <dir>]");
                return 2;
            }
        }
    }
    let graph = match BeadGraph::load(&root.join(ISSUES)) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("check-programs: {e}");
            return 5;
        }
    };
    let reg = match load(&root) {
        Ok(r) => r,
        Err(fs) => {
            for f in fs {
                eprintln!("{f}");
            }
            return EXIT_CODE;
        }
    };
    let findings = check(&reg, &graph);
    if !findings.is_empty() {
        for f in findings {
            eprintln!("{f}");
        }
        return EXIT_CODE;
    }
    println!(
        "check-programs: ok ({} programs, {} outcomes)",
        reg.programs.len(),
        reg.outcomes.len()
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registries::load_parts;

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn committed_programs_toml_passes_and_matches_plan_table() {
        let root = repo();
        let reg = load(&root).expect("committed registries/programs.toml parses");
        let graph = BeadGraph::load(&root.join(ISSUES)).expect("issues.jsonl loads");
        let findings = check(&reg, &graph);
        assert_eq!(findings, Vec::new(), "findings: {findings:?}");
        assert_eq!(reg.programs.len(), 10);
        assert_eq!(reg.outcomes.len(), 0);

        let parts = load_parts(&root).expect("plan parts load");
        let raw = fs::read(root.join(FILE)).unwrap();
        let parity = check_plan_table_parity(&parts, &raw);
        assert_eq!(parity, Vec::new(), "parity: {parity:?}");
    }

    #[test]
    fn rejects_unknown_key_bad_outcome_bad_target_and_unadmitted_qualified() {
        let root = repo();
        let graph = BeadGraph::load(&root.join(ISSUES)).unwrap();
        let raw = fs::read_to_string(root.join(FILE)).unwrap();

        // 1. Unknown key
        let bad_key = format!("{raw}\n[[outcome]]\nprogram = \"A\"\nexperiment = \"x\"\noutcome = \"InsufficientEvidence\"\nevidence_ref = \"gate={}\"\nextra = 1\n", "a".repeat(64));
        assert!(parse(FILE, bad_key.as_bytes()).is_err());

        // 2. Bad outcome spelling & uppercase hex evidence_ref
        let mut reg = load(&root).unwrap();
        reg.outcomes.push(OutcomeRow {
            program: "A".into(),
            experiment: "exp-1".into(),
            outcome: "LooksGreat".into(),
            evidence_ref: format!("gate={}", "A".repeat(64)),
        });
        let fs = check(&reg, &graph);
        assert!(fs.iter().any(|f| f.key == "outcome"));
        assert!(fs.iter().any(|f| f.key == "evidence_ref"));

        // 3. Target at or before ancestor closer (H waits on M3 closer BD-499, so target M3 must fail)
        let mut reg2 = load(&root).unwrap();
        let h = reg2.programs.iter_mut().find(|p| p.id == "H").unwrap();
        h.target = "M3".into();
        let fs2 = check(&reg2, &graph);
        assert!(fs2.iter().any(|f| f.row == "H" && f.key == "target"));

        // 4. Qualified without ConfirmedUseful gate= outcome must fail; with gate= outcome passes
        let mut reg3 = load(&root).unwrap();
        reg3.programs[0].track = "Qualified".into();
        assert!(check(&reg3, &graph).iter().any(|f| f.row == "A" && f.key == "track"));
        reg3.outcomes.push(OutcomeRow {
            program: "A".into(),
            experiment: "exp-a".into(),
            outcome: "ConfirmedUseful".into(),
            evidence_ref: format!("gate={}", "01234567".repeat(8)),
        });
        assert_eq!(check(&reg3, &graph), Vec::new());
    }
}
