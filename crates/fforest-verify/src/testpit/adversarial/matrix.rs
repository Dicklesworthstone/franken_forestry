//! Assumption × failure-mode coverage matrix, gap reporting, and reviewer independence checks
//! (§35.5, BD-735, LEAD DECISIONS B3D-WP-08-17, B3D-WP-08-18, B3D-WP-08-19).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use fforest_core::assurance::{ADVCASE_FAILURE_MODES, is_valid_advcase_failure_mode};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::Principal;
use fforest_core::refusal::{REF_218, REF_240, Refusal};

/// The five frozen core assumption rows in `matrix.json` (§35.5).
pub const CORE_ASSUMPTIONS: [&str; 5] = [
    "drift-rank-exchangeability",
    "interval-transform-enclosure",
    "promotion-witness-support",
    "sign-certification-interior",
    "single-writer-fencing",
];

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("built-in 218")
}

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("built-in 240")
}

/// Cell coverage status in `tests/fixtures/adv/matrix.json` (B3D-WP-08-18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MatrixCellStatus {
    Covered,
    Untested,
    Infeasible,
}

impl MatrixCellStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Covered => "Covered",
            Self::Untested => "Untested",
            Self::Infeasible => "Infeasible",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "Covered" => Some(Self::Covered),
            "Untested" => Some(Self::Untested),
            "Infeasible" => Some(Self::Infeasible),
            _ => None,
        }
    }
}

impl Canonical for MatrixCellStatus {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| {
                CanonicalError::new(
                    0,
                    "MatrixCellStatus must be Covered, Untested, or Infeasible",
                )
            })
    }
}

/// One cell of `tests/fixtures/adv/matrix.json` (B3D-WP-08-18):
/// P-8 object `{assumption, cases, failure_mode, rationale, status}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatrixCell {
    pub assumption: String,
    pub failure_mode: String,
    pub status: MatrixCellStatus,
    pub cases: Vec<String>,
    pub rationale: String,
}

impl Canonical for MatrixCell {
    fn to_value(&self) -> Value {
        obj([
            ("assumption", self.assumption.to_value()),
            ("cases", self.cases.to_value()),
            ("failure_mode", self.failure_mode.to_value()),
            ("rationale", self.rationale.to_value()),
            ("status", self.status.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["assumption", "cases", "failure_mode", "rationale", "status"],
        )?;
        let assumption = String::from_value(value.get("assumption").expect("validated"))?;
        let failure_mode = String::from_value(value.get("failure_mode").expect("validated"))?;
        if assumption.is_empty() || !is_valid_advcase_failure_mode(&failure_mode) {
            return Err(CanonicalError::new(
                0,
                "invalid matrix cell assumption or failure_mode",
            ));
        }
        let status = MatrixCellStatus::from_value(value.get("status").expect("validated"))?;
        let cases = Vec::<String>::from_value(value.get("cases").expect("validated"))?;
        if cases.windows(2).any(|w| w[0].as_bytes() >= w[1].as_bytes()) {
            return Err(CanonicalError::new(
                0,
                "MatrixCell.cases must be unique and sorted bytewise",
            ));
        }
        let rationale = String::from_value(value.get("rationale").expect("validated"))?;
        Ok(Self {
            assumption,
            failure_mode,
            status,
            cases,
            rationale,
        })
    }
}

/// Summary produced by validating `matrix.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatrixSummary {
    pub total_cells: usize,
    pub covered_cells: usize,
    pub untested_gaps: Vec<(String, String)>,
    pub infeasible_cells: Vec<(String, String, String)>,
    pub pending_producer_crosschecks: Vec<(String, String, Vec<String>)>,
}

/// Load canonical P-8 `matrix.json` from disk, refusing `218` on non-canonical bytes.
pub fn load_matrix(path: &Path) -> Result<Vec<MatrixCell>, Refusal> {
    let bytes = fs::read(path).map_err(|_| r218("adversarial.matrix.read"))?;
    canonical::from_bytes::<Vec<MatrixCell>>(&bytes).map_err(|_| r218("adversarial.matrix.p8"))
}

/// Validate matrix completeness, uniqueness, `Infeasible` rationale, `Covered` case existence,
/// and pending producer cross-check cells.
pub fn validate_matrix(
    cells: &[MatrixCell],
    existing_cases: &BTreeSet<String>,
) -> Result<MatrixSummary, Refusal> {
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut assumptions: BTreeSet<String> = BTreeSet::new();
    let mut covered_cells = 0usize;
    let mut untested_gaps = Vec::new();
    let mut infeasible_cells = Vec::new();
    let mut pending_producer_crosschecks = Vec::new();

    for cell in cells {
        let pair = (cell.assumption.clone(), cell.failure_mode.clone());
        if !seen.insert(pair.clone()) {
            return Err(r218("adversarial.matrix.duplicate_cell"));
        }
        assumptions.insert(cell.assumption.clone());
        match cell.status {
            MatrixCellStatus::Covered => {
                if cell.cases.is_empty() {
                    return Err(r218("adversarial.matrix.covered_empty_cases"));
                }
                for key in &cell.cases {
                    if !existing_cases.contains(key) {
                        return Err(r218("adversarial.matrix.unknown_case_key"));
                    }
                }
                covered_cells += 1;
                if cell.rationale.contains("producer cross-check pending") {
                    pending_producer_crosschecks.push((
                        cell.assumption.clone(),
                        cell.failure_mode.clone(),
                        cell.cases.clone(),
                    ));
                }
            }
            MatrixCellStatus::Untested => {
                if !cell.cases.is_empty() {
                    return Err(r218("adversarial.matrix.untested_has_cases"));
                }
                untested_gaps.push(pair);
            }
            MatrixCellStatus::Infeasible => {
                if !cell.cases.is_empty() || cell.rationale.trim().is_empty() {
                    return Err(r218("adversarial.matrix.infeasible_rationale"));
                }
                infeasible_cells.push((
                    cell.assumption.clone(),
                    cell.failure_mode.clone(),
                    cell.rationale.clone(),
                ));
            }
        }
    }

    // Every core assumption must be present, and every (assumption, failure_mode) Cartesian pair
    // must appear exactly once.
    for core in CORE_ASSUMPTIONS {
        if !assumptions.contains(core) {
            return Err(r218("adversarial.matrix.missing_core_assumption"));
        }
    }
    for assumption in &assumptions {
        for mode in ADVCASE_FAILURE_MODES {
            if !seen.contains(&(assumption.clone(), mode.to_owned())) {
                return Err(r218("adversarial.matrix.missing_pair"));
            }
        }
    }

    Ok(MatrixSummary {
        total_cells: cells.len(),
        covered_cells,
        untested_gaps,
        infeasible_cells,
        pending_producer_crosschecks,
    })
}

/// Render a deterministic coverage-and-gap report (§35.5):
/// - emits every `Untested` cell as an explicit gap;
/// - lists every `Infeasible` cell with its rationale;
/// - lists every pending producer cross-check;
/// - reports generated-example counts ONLY as coverage, NEVER asserting assurance from a seed count.
pub fn render_gap_report(
    cells: &[MatrixCell],
    sample_counts: &BTreeMap<(String, String), u64>,
) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "Adversarial Coverage & Gap Report (sample counts report coverage only; passing samples prove nothing universal)"
    );
    for cell in cells {
        let count = sample_counts
            .get(&(cell.assumption.clone(), cell.failure_mode.clone()))
            .copied()
            .unwrap_or(0);
        match cell.status {
            MatrixCellStatus::Untested => {
                let _ = writeln!(
                    out,
                    "GAP [Untested] assumption={} failure_mode={} generated_samples={} (coverage-only)",
                    cell.assumption, cell.failure_mode, count
                );
            }
            MatrixCellStatus::Infeasible => {
                let _ = writeln!(
                    out,
                    "INFEASIBLE assumption={} failure_mode={} rationale={}",
                    cell.assumption, cell.failure_mode, cell.rationale
                );
            }
            MatrixCellStatus::Covered => {
                let pending = if cell.rationale.contains("producer cross-check pending") {
                    " [producer cross-check pending]"
                } else {
                    ""
                };
                let _ = writeln!(
                    out,
                    "COVERED assumption={} failure_mode={} cases={} generated_samples={} (coverage-only){}",
                    cell.assumption,
                    cell.failure_mode,
                    cell.cases.join(","),
                    count,
                    pending
                );
            }
        }
    }
    out
}

/// Producer bead external refs associated with each named §35.5 regression (B3D-WP-08-19).
pub fn producer_beads_for_case(key: &str) -> &'static [&'static str] {
    match key {
        "KA-ADV-TIED" => &["BD-650"],
        "KA-PROMO-RARE" => &["BD-732", "BD-730"],
        "KA-ADV-MOISTURE" => &["BD-049", "BD-032"],
        "KA-ADV-INTERIOR" => &["BD-185"],
        "KA-ADV-STALE" => &["BD-062", "BD-651"],
        _ => &[],
    }
}

/// Extract assignee / owner / closer identities for every bead matching `producer_beads`
/// from `.beads/issues.jsonl` without any external JSON crate.
pub fn extract_producer_principals(
    producer_beads: &[&str],
    issues_jsonl: &[u8],
) -> BTreeSet<String> {
    let mut blocked = BTreeSet::new();
    let text = String::from_utf8_lossy(issues_jsonl);
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(val) = decode_lenient_jsonl_object(trimmed) else {
            continue;
        };
        let ext = val.get("external_ref").and_then(Value::as_str);
        let id = val.get("id").and_then(Value::as_str);
        let matches_producer = producer_beads.iter().any(|&prod| {
            ext == Some(prod)
                || id.is_some_and(|i| i.eq_ignore_ascii_case(prod))
                || id.is_some_and(|i| {
                    let prefix = format!("ff-{}-", prod.to_ascii_lowercase());
                    i.to_ascii_lowercase().starts_with(&prefix)
                })
        });
        if !matches_producer {
            continue;
        }
        for field in ["assignee", "closed_by", "closer", "owner", "created_by"] {
            if let Some(s) = val.get(field).and_then(Value::as_str)
                && !s.is_empty()
            {
                blocked.insert(s.to_owned());
            }
        }
    }
    blocked
}

/// Check B3D-WP-08-19 reviewer independence:
/// `reviewer` must be `Principal::Human { person, .. }` whose `PersonId` is neither the
/// assignee nor closer (nor owner/creator) of any producer bead of `key` in `.beads/issues.jsonl`.
pub fn check_reviewer_independent(
    reviewer: &Principal,
    producer_beads: &[&str],
    issues_jsonl: &[u8],
) -> Result<(), Refusal> {
    let Principal::Human { person, .. } = reviewer else {
        return Err(r240("adversarial.reviewer.not_human"));
    };
    let blocked = extract_producer_principals(producer_beads, issues_jsonl);
    if blocked.contains(person.as_str()) {
        return Err(r240("adversarial.reviewer.not_independent"));
    }
    Ok(())
}

/// Minimal lenient JSON object reader for `.beads/issues.jsonl` lines (which have unsorted keys
/// and optional whitespace, so strict P-8 `canonical::decode` does not apply to tracker JSONL).
fn decode_lenient_jsonl_object(line: &str) -> Result<BTreeMap<String, Value>, ()> {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    let skip_ws = |idx: &mut usize| {
        while *idx < bytes.len() && matches!(bytes[*idx], b' ' | b'\t' | b'\r' | b'\n') {
            *idx += 1;
        }
    };
    skip_ws(&mut i);
    if i >= bytes.len() || bytes[i] != b'{' {
        return Err(());
    }
    i += 1;
    let mut map = BTreeMap::new();
    loop {
        skip_ws(&mut i);
        if i >= bytes.len() {
            return Err(());
        }
        if bytes[i] == b'}' {
            break;
        }
        let key = parse_json_string(bytes, &mut i)?;
        skip_ws(&mut i);
        if i >= bytes.len() || bytes[i] != b':' {
            return Err(());
        }
        i += 1;
        skip_ws(&mut i);
        if i < bytes.len() && bytes[i] == b'"' {
            let s = parse_json_string(bytes, &mut i)?;
            map.insert(key, Value::str(s));
        } else {
            skip_json_value(bytes, &mut i)?;
        }
        skip_ws(&mut i);
        if i < bytes.len() && bytes[i] == b',' {
            i += 1;
        } else if i < bytes.len() && bytes[i] == b'}' {
            break;
        } else {
            return Err(());
        }
    }
    Ok(map)
}

fn parse_json_string(bytes: &[u8], i: &mut usize) -> Result<String, ()> {
    if *i >= bytes.len() || bytes[*i] != b'"' {
        return Err(());
    }
    *i += 1;
    let mut out = String::new();
    while *i < bytes.len() {
        let b = bytes[*i];
        *i += 1;
        match b {
            b'"' => return Ok(out),
            b'\\' => {
                if *i >= bytes.len() {
                    return Err(());
                }
                let esc = bytes[*i];
                *i += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'u' => {
                        if *i + 4 > bytes.len() {
                            return Err(());
                        }
                        let hex = std::str::from_utf8(&bytes[*i..*i + 4]).map_err(|_| ())?;
                        let code = u32::from_str_radix(hex, 16).map_err(|_| ())?;
                        *i += 4;
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                    }
                    _ => return Err(()),
                }
            }
            _ => out.push(b as char),
        }
    }
    Err(())
}

fn skip_json_value(bytes: &[u8], i: &mut usize) -> Result<(), ()> {
    if *i >= bytes.len() {
        return Err(());
    }
    match bytes[*i] {
        b'"' => {
            let _ = parse_json_string(bytes, i)?;
            Ok(())
        }
        b'{' | b'[' => {
            let mut depth = 0usize;
            while *i < bytes.len() {
                match bytes[*i] {
                    b'"' => {
                        let _ = parse_json_string(bytes, i)?;
                    }
                    b'{' | b'[' => {
                        depth += 1;
                        *i += 1;
                    }
                    b'}' | b']' => {
                        depth -= 1;
                        *i += 1;
                        if depth == 0 {
                            return Ok(());
                        }
                    }
                    _ => *i += 1,
                }
            }
            Err(())
        }
        _ => {
            while *i < bytes.len() && !matches!(bytes[*i], b',' | b'}' | b']') {
                *i += 1;
            }
            Ok(())
        }
    }
}
