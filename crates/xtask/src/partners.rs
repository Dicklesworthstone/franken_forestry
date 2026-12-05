//! `xtask check-partners` (§40.8, BD-620; layer T, std only).
//!
//! Validates `registries/partners.toml` (FMT-PARTNERS-1) in the §30.6 TOML subset:
//! schema keys, unique ids, valid terms SHA-256, licence/label/world/eligibility spellings,
//! dependents in `.beads/issues.jsonl` or `registries/capabilities.toml`, `0 < p50 <= p90`
//! lead times, unratified/ratified grant rules, and ratification evidence (B3D-WP-19-06).

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::capabilities;
use crate::p8::{self, Value as JsonValue};
use crate::toml::{self, Table, Value as TomlValue};

pub const FILE: &str = "registries/partners.toml";
pub const ISSUES: &str = ".beads/issues.jsonl";
pub const EXIT_CODE: u8 = 8;

const PARTNER_KEYS: [&str; 17] = [
    "id",
    "data_scope",
    "terms",
    "licence_tier",
    "labels",
    "worlds",
    "retention",
    "erasure",
    "expires",
    "real_source_data",
    "real_outcome_claim",
    "real_action",
    "granted",
    "requested",
    "lead_time_days",
    "dependents",
    "ratified",
];

const LICENCE_TIERS: [&str; 4] = ["T1", "T2", "T3", "T4"];
const LABELS: [&str; 4] = ["Public", "Internal", "Venture", "Mnpi"];
const WORLDS: [&str; 4] = ["Sim", "Replay", "Shadow", "Real"];
const ELIGIBILITIES: [&str; 3] = ["RealSourceData", "RealOutcomeClaim", "RealAction"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerRow {
    pub id: String,
    pub data_scope: String,
    pub terms: String,
    pub licence_tier: String,
    pub labels: Vec<String>,
    pub worlds: Vec<String>,
    pub retention: String,
    pub erasure: String,
    pub expires: String,
    pub real_source_data: bool,
    pub real_outcome_claim: bool,
    pub real_action: bool,
    pub granted: Vec<String>,
    pub requested: String,
    pub lead_time_days: (u32, u32),
    pub dependents: Vec<String>,
    pub ratified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub row: String,
    pub line: u32,
    pub field: &'static str,
    pub reason: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "partners.toml:{} id={} field={}: {}",
            self.line, self.row, self.field, self.reason
        )
    }
}

fn finding(row: impl Into<String>, line: u32, field: &'static str, reason: impl Into<String>) -> Finding {
    Finding {
        row: row.into(),
        line,
        field,
        reason: reason.into(),
    }
}

fn is_lower_hex_64(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
}

fn is_iso_duration(s: &str) -> bool {
    s.starts_with('P') && s.len() >= 3 && s.bytes().skip(1).all(|b| b.is_ascii_alphanumeric())
}

fn req_str<'a>(t: &'a Table, row: &str, line: u32, key: &'static str, out: &mut Vec<Finding>) -> Option<&'a str> {
    match t.get(key) {
        Some(TomlValue::Str(s)) => Some(s.as_str()),
        Some(_) => {
            out.push(finding(row, line, key, "expected a string"));
            None
        }
        None => {
            out.push(finding(row, line, key, "missing required field"));
            None
        }
    }
}

fn req_bool(t: &Table, row: &str, line: u32, key: &'static str, out: &mut Vec<Finding>) -> Option<bool> {
    match t.get(key) {
        Some(TomlValue::Bool(b)) => Some(*b),
        Some(_) => {
            out.push(finding(row, line, key, "expected a boolean"));
            None
        }
        None => {
            out.push(finding(row, line, key, "missing required field"));
            None
        }
    }
}

fn req_str_vec(
    t: &Table,
    row: &str,
    line: u32,
    key: &'static str,
    out: &mut Vec<Finding>,
) -> Option<Vec<String>> {
    match t.get(key) {
        Some(TomlValue::Array(items)) => {
            let mut vals = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    TomlValue::Str(s) => vals.push(s.clone()),
                    _ => {
                        out.push(finding(row, line, key, "expected an array of strings"));
                        return None;
                    }
                }
            }
            Some(vals)
        }
        Some(_) => {
            out.push(finding(row, line, key, "expected an array of strings"));
            None
        }
        None => {
            out.push(finding(row, line, key, "missing required field"));
            None
        }
    }
}

fn req_lead_time(
    t: &Table,
    row: &str,
    line: u32,
    out: &mut Vec<Finding>,
) -> Option<(u32, u32)> {
    let Some(val) = t.get("lead_time_days") else {
        out.push(finding(row, line, "lead_time_days", "missing required field"));
        return None;
    };
    let TomlValue::Array(items) = val else {
        out.push(finding(row, line, "lead_time_days", "expected [p50, p90] integer pair"));
        return None;
    };
    if items.len() != 2 {
        out.push(finding(row, line, "lead_time_days", "expected exactly two integers [p50, p90]"));
        return None;
    }
    let (TomlValue::Int(p50), TomlValue::Int(p90)) = (&items[0], &items[1]) else {
        out.push(finding(row, line, "lead_time_days", "lead_time_days entries must be integers"));
        return None;
    };
    if *p50 <= 0 || *p90 < *p50 || u32::try_from(*p50).is_err() || u32::try_from(*p90).is_err() {
        out.push(finding(
            row,
            line,
            "lead_time_days",
            format!("lead_time_days [{p50}, {p90}] must satisfy 0 < p50 <= p90"),
        ));
        return None;
    }
    Some((*p50 as u32, *p90 as u32))
}

pub fn load(path: &Path) -> Result<Vec<PartnerRow>, Vec<Finding>> {
    let bytes =
        fs::read(path).map_err(|e| vec![finding("-", 0, "file", format!("read failed: {e}"))])?;
    parse(&path.to_string_lossy(), &bytes)
}

pub fn parse(file: &str, bytes: &[u8]) -> Result<Vec<PartnerRow>, Vec<Finding>> {
    let doc = toml::parse(file, bytes)
        .map_err(|v| vec![finding("-", v.line, "toml", v.to_string())])?;
    let mut findings = Vec::new();
    for (k, _) in &doc.root.entries {
        if k != "partner" {
            findings.push(finding("-", 1, "partner", format!("unknown top-level key `{k}`")));
        }
    }
    let mut rows = Vec::new();
    let Some(val) = doc.root.get("partner") else {
        return if findings.is_empty() {
            Ok(rows)
        } else {
            Err(findings)
        };
    };
    let TomlValue::Array(items) = val else {
        findings.push(finding("-", 1, "partner", "expected [[partner]] array of tables"));
        return Err(findings);
    };

    for (idx, item) in items.iter().enumerate() {
        let line = (idx + 1) as u32;
        let TomlValue::Table(t) = item else {
            findings.push(finding(format!("#{idx}"), line, "partner", "expected table"));
            continue;
        };
        let row_id = match t.get("id") {
            Some(TomlValue::Str(s)) => s.clone(),
            _ => format!("#{idx}"),
        };
        for (k, _) in &t.entries {
            if !PARTNER_KEYS.contains(&k.as_str()) {
                findings.push(finding(&row_id, line, "unknown", format!("unknown field `{k}`")));
            }
        }
        let id = req_str(t, &row_id, line, "id", &mut findings);
        let data_scope = req_str(t, &row_id, line, "data_scope", &mut findings);
        let terms = req_str(t, &row_id, line, "terms", &mut findings);
        let licence_tier = req_str(t, &row_id, line, "licence_tier", &mut findings);
        let labels = req_str_vec(t, &row_id, line, "labels", &mut findings);
        let worlds = req_str_vec(t, &row_id, line, "worlds", &mut findings);
        let retention = req_str(t, &row_id, line, "retention", &mut findings);
        let erasure = req_str(t, &row_id, line, "erasure", &mut findings);
        let expires = req_str(t, &row_id, line, "expires", &mut findings);
        let real_source_data = req_bool(t, &row_id, line, "real_source_data", &mut findings);
        let real_outcome_claim = req_bool(t, &row_id, line, "real_outcome_claim", &mut findings);
        let real_action = req_bool(t, &row_id, line, "real_action", &mut findings);
        let granted = req_str_vec(t, &row_id, line, "granted", &mut findings);
        let requested = req_str(t, &row_id, line, "requested", &mut findings);
        let lead_time_days = req_lead_time(t, &row_id, line, &mut findings);
        let dependents = req_str_vec(t, &row_id, line, "dependents", &mut findings);
        let ratified = req_bool(t, &row_id, line, "ratified", &mut findings);

        if let (
            Some(id),
            Some(data_scope),
            Some(terms),
            Some(licence_tier),
            Some(labels),
            Some(worlds),
            Some(retention),
            Some(erasure),
            Some(expires),
            Some(real_source_data),
            Some(real_outcome_claim),
            Some(real_action),
            Some(granted),
            Some(requested),
            Some(lead_time_days),
            Some(dependents),
            Some(ratified),
        ) = (
            id,
            data_scope,
            terms,
            licence_tier,
            labels,
            worlds,
            retention,
            erasure,
            expires,
            real_source_data,
            real_outcome_claim,
            real_action,
            granted,
            requested,
            lead_time_days,
            dependents,
            ratified,
        ) {
            rows.push(PartnerRow {
                id: id.to_owned(),
                data_scope: data_scope.to_owned(),
                terms: terms.to_owned(),
                licence_tier: licence_tier.to_owned(),
                labels,
                worlds,
                retention: retention.to_owned(),
                erasure: erasure.to_owned(),
                expires: expires.to_owned(),
                real_source_data,
                real_outcome_claim,
                real_action,
                granted,
                requested: requested.to_owned(),
                lead_time_days,
                dependents,
                ratified,
            });
        }
    }

    if findings.is_empty() {
        Ok(rows)
    } else {
        Err(findings)
    }
}

pub fn live(rows: &[PartnerRow]) -> impl Iterator<Item = &PartnerRow> {
    rows.iter().filter(|r| r.ratified)
}

fn has_ratification_evidence(root: &Path, row: &PartnerRow) -> bool {
    let mut candidates = vec![root.join("docs/adr/OPEN-PARTNER-1.md")];
    let dec_dir = root.join("docs/delivery/decisions");
    if let Ok(entries) = fs::read_dir(&dec_dir) {
        let suffix = format!("-partner-{}.json", row.id);
        for e in entries.flatten() {
            if e.file_name().to_string_lossy().ends_with(&suffix) {
                candidates.push(e.path());
            }
        }
    }
    for path in candidates {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        if text.contains(&row.id)
            && text.contains(&row.terms)
            && row.granted.iter().all(|g| text.contains(g))
        {
            return true;
        }
    }
    false
}

pub fn check(
    rows: &[PartnerRow],
    plan_ids: &BTreeSet<String>,
    capability_ids: &BTreeSet<String>,
    root: Option<&Path>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut seen_ids = BTreeSet::new();

    for (idx, r) in rows.iter().enumerate() {
        let line = (idx + 1) as u32;
        if r.id.trim().is_empty() {
            findings.push(finding(&r.id, line, "id", "partner id must be non-empty"));
        } else if !seen_ids.insert(r.id.clone()) {
            findings.push(finding(&r.id, line, "id", "duplicate partner id"));
        }
        if r.data_scope.trim().is_empty() {
            findings.push(finding(&r.id, line, "data_scope", "must be non-empty"));
        }
        if !is_lower_hex_64(&r.terms) {
            findings.push(finding(&r.id, line, "terms", "must be 64 lowercase hex SHA-256"));
        }
        if !LICENCE_TIERS.contains(&r.licence_tier.as_str()) {
            findings.push(finding(&r.id, line, "licence_tier", "must be T1, T2, T3 or T4"));
        }
        for l in &r.labels {
            if !LABELS.contains(&l.as_str()) {
                findings.push(finding(&r.id, line, "labels", format!("unknown label `{l}`")));
            }
        }
        for w in &r.worlds {
            if !WORLDS.contains(&w.as_str()) {
                findings.push(finding(&r.id, line, "worlds", format!("unknown world `{w}`")));
            }
        }
        if !is_iso_duration(&r.retention) {
            findings.push(finding(&r.id, line, "retention", "must be ISO 8601 duration (e.g. P5Y)"));
        }
        if r.erasure.trim().is_empty() {
            findings.push(finding(&r.id, line, "erasure", "must be non-empty"));
        }
        if !is_iso_date(&r.expires) {
            findings.push(finding(&r.id, line, "expires", "must be YYYY-MM-DD"));
        }
        if !is_iso_date(&r.requested) {
            findings.push(finding(&r.id, line, "requested", "must be YYYY-MM-DD"));
        }
        let (p50, p90) = r.lead_time_days;
        if p50 == 0 || p90 < p50 {
            findings.push(finding(
                &r.id,
                line,
                "lead_time_days",
                format!("must satisfy 0 < p50 <= p90, got [{p50}, {p90}]"),
            ));
        }
        for g in &r.granted {
            if !ELIGIBILITIES.contains(&g.as_str()) {
                findings.push(finding(
                    &r.id,
                    line,
                    "granted",
                    format!("unknown RealEligibility `{g}`"),
                ));
            }
        }
        for dep in &r.dependents {
            if !plan_ids.contains(dep) && !capability_ids.contains(dep) {
                findings.push(finding(
                    &r.id,
                    line,
                    "dependents",
                    format!("`{dep}` is neither a bead plan id nor a capability id"),
                ));
            }
        }

        // B3D-WP-19-06 rules 4, 5, 6
        if r.ratified {
            let checks = [
                (r.real_source_data, "real_source_data", "RealSourceData"),
                (r.real_outcome_claim, "real_outcome_claim", "RealOutcomeClaim"),
                (r.real_action, "real_action", "RealAction"),
            ];
            for (flag, field, kind) in checks {
                if flag && !r.granted.iter().any(|g| g == kind) {
                    findings.push(finding(
                        &r.id,
                        line,
                        field,
                        format!("{field} = true requires `{kind}` in granted"),
                    ));
                }
            }
            if let Some(root_dir) = root
                && !has_ratification_evidence(root_dir, r)
            {
                findings.push(finding(
                    &r.id,
                    line,
                    "ratified",
                    "ratified = true lacks matching owner decision entry citing id, terms, and granted",
                ));
            }
        } else if !r.granted.is_empty() {
            findings.push(finding(
                &r.id,
                line,
                "granted",
                "unratified partner row must have empty granted list",
            ));
        }
    }
    findings
}

fn load_plan_ids(path: &Path) -> Result<BTreeSet<String>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut ids = BTreeSet::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(val) = p8::parse_lenient(trimmed.as_bytes())
            && let Some(ext) = val.get("external_ref").and_then(JsonValue::as_str)
            && !ext.is_empty()
        {
            ids.insert(ext.to_owned());
        }
    }
    Ok(ids)
}

pub fn check_command(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let mut registry: Option<PathBuf> = None;
    let mut beads: Option<PathBuf> = None;
    let mut caps_path: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("usage: xtask check-partners [--root <dir>] [--registry <path>] [--beads <path>] [--capabilities <path>]");
                    return 2;
                };
                root = PathBuf::from(v);
                i += 2;
            }
            "--registry" => {
                let Some(v) = args.get(i + 1) else { return 2; };
                registry = Some(PathBuf::from(v));
                i += 2;
            }
            "--beads" => {
                let Some(v) = args.get(i + 1) else { return 2; };
                beads = Some(PathBuf::from(v));
                i += 2;
            }
            "--capabilities" => {
                let Some(v) = args.get(i + 1) else { return 2; };
                caps_path = Some(PathBuf::from(v));
                i += 2;
            }
            _ => {
                eprintln!("usage: xtask check-partners [--root <dir>] [--registry <path>] [--beads <path>] [--capabilities <path>]");
                return 2;
            }
        }
    }

    let reg_path = registry.unwrap_or_else(|| root.join(FILE));
    let beads_path = beads.unwrap_or_else(|| root.join(ISSUES));
    let plan_ids = match load_plan_ids(&beads_path) {
        Ok(ids) => ids,
        Err(e) => {
            eprintln!("check-partners: {e}");
            return 5;
        }
    };
    let cap_rows = match caps_path {
        Some(p) if p.exists() => match fs::read(&p) {
            Ok(b) => match capabilities::parse(&p.to_string_lossy(), &b) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{}", e.message);
                    return e.exit;
                }
            },
            Err(e) => {
                eprintln!("check-partners: {}: {e}", p.display());
                return 5;
            }
        },
        Some(_) => Vec::new(),
        None => match capabilities::load(&root) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}", e.message);
                return e.exit;
            }
        },
    };
    let cap_ids: BTreeSet<String> = cap_rows.into_iter().map(|c| c.id).collect();
    let rows = match load(&reg_path) {
        Ok(r) => r,
        Err(fs) => {
            for f in fs {
                eprintln!("{f}");
            }
            return EXIT_CODE;
        }
    };
    let findings = check(&rows, &plan_ids, &cap_ids, Some(&root));
    if !findings.is_empty() {
        for f in findings {
            eprintln!("{f}");
        }
        return EXIT_CODE;
    }
    println!(
        "check-partners: ok ({} rows, {} live)",
        rows.len(),
        live(&rows).count()
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap()
            .to_path_buf()
    }

    fn sample_row(ratified: bool) -> PartnerRow {
        PartnerRow {
            id: "syn-partner-1".into(),
            data_scope: "synthetic pine stands 2020-2025".into(),
            terms: "a".repeat(64),
            licence_tier: "T3".into(),
            labels: vec!["Internal".into()],
            worlds: vec!["Shadow".into()],
            retention: "P5Y".into(),
            erasure: "delete on request; owner role".into(),
            expires: "2028-12-31".into(),
            real_source_data: true,
            real_outcome_claim: false,
            real_action: false,
            granted: if ratified {
                vec!["RealSourceData".into()]
            } else {
                vec![]
            },
            requested: "2026-01-01".into(),
            lead_time_days: (30, 90),
            dependents: vec!["BD-621".into()],
            ratified,
        }
    }

    #[test]
    fn committed_m0_partners_toml_is_empty_and_clean() {
        let root = repo();
        let rows = load(&root.join(FILE)).expect("empty M0 partners.toml parses");
        assert!(rows.is_empty());
        assert_eq!(live(&rows).count(), 0);
        let plan_ids = load_plan_ids(&root.join(ISSUES)).unwrap();
        let caps = capabilities::load(&root).unwrap();
        let cap_ids: BTreeSet<String> = caps.into_iter().map(|c| c.id).collect();
        assert_eq!(check(&rows, &plan_ids, &cap_ids, Some(&root)), Vec::new());
    }

    #[test]
    fn enforces_dependents_lead_time_grants_and_ratification_rules() {
        let plan_ids: BTreeSet<String> = ["BD-621".to_owned()].into_iter().collect();
        let cap_ids: BTreeSet<String> = ["CAP-MILL-1".to_owned()].into_iter().collect();

        // Valid unratified row seeking RealSourceData (empty granted)
        let ok = sample_row(false);
        assert_eq!(check(std::slice::from_ref(&ok), &plan_ids, &cap_ids, None), Vec::new());
        assert_eq!(live(std::slice::from_ref(&ok)).count(), 0);

        // Unknown dependent fails
        let mut bad_dep = ok.clone();
        bad_dep.dependents = vec!["BD-999999".into()];
        assert!(check(&[bad_dep], &plan_ids, &cap_ids, None)
            .iter()
            .any(|f| f.field == "dependents"));

        // Capability dependent passes
        let mut cap_dep = ok.clone();
        cap_dep.dependents = vec!["CAP-MILL-1".into()];
        assert_eq!(check(&[cap_dep], &plan_ids, &cap_ids, None), Vec::new());

        // Bad lead time (p50 > p90 or p50 == 0) fails
        let mut bad_lt = ok.clone();
        bad_lt.lead_time_days = (90, 30);
        assert!(check(&[bad_lt], &plan_ids, &cap_ids, None)
            .iter()
            .any(|f| f.field == "lead_time_days"));

        // Unratified row with non-empty granted fails
        let mut bad_unrat = ok.clone();
        bad_unrat.granted = vec!["RealSourceData".into()];
        assert!(check(&[bad_unrat], &plan_ids, &cap_ids, None)
            .iter()
            .any(|f| f.field == "granted"));

        // Ratified row with real_source_data=true but missing RealSourceData in granted fails
        let mut bad_grant = sample_row(true);
        bad_grant.granted.clear();
        assert!(check(&[bad_grant], &plan_ids, &cap_ids, None)
            .iter()
            .any(|f| f.field == "real_source_data"));

        // Ratified row without owner decision entry under repo root fails
        let rat_no_doc = sample_row(true);
        assert!(check(&[rat_no_doc], &plan_ids, &cap_ids, Some(&repo()))
            .iter()
            .any(|f| f.field == "ratified"));
    }
}
