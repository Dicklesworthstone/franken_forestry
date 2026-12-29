//! Load the completed catalogue slice without altering seed-owned fields.
use super::*;
use crate::registry::{Table, Value};
use std::collections::BTreeSet;

const FIELDS: &[&str] = &[
    "code",
    "name",
    "exit",
    "owner",
    "alt_exits",
    "retired_by",
    "retryable",
    "retry_after_s",
    "fix_cmd",
    "docs",
    "what",
    "fix_hint",
    "alternatives",
];

/// Read and validate the completed BD-040 rows and the two support guard rows.
/// Other rows retain their existing owners and are not treated as completed.
pub fn parse_owned_catalogue(source: &str) -> Result<Vec<RefusalRow>, RefusalError> {
    let doc = crate::registry::parse("registries/refusals.toml", source.as_bytes())
        .map_err(|e| invalid("catalogue", e.to_string()))?;
    if doc.root.entries.len() != 2
        || doc
            .root
            .entries
            .iter()
            .any(|(key, _)| !matches!(key.as_str(), "block" | "refusal"))
    {
        return Err(invalid(
            "catalogue",
            "expected only [[block]] and [[refusal]] rows",
        ));
    }
    validate_blocks(doc.root.get("block"))?;
    let Some(Value::Array(tables)) = doc.root.get("refusal") else {
        return Err(invalid("catalogue", "expected [[refusal]] rows"));
    };
    let mut seen = BTreeSet::new();
    let mut owned = Vec::new();
    for value in tables {
        let Value::Table(table) = value else {
            return Err(invalid("catalogue", "expected a refusal table"));
        };
        let code = RefusalCode::parse(string(table, "code")?)?;
        if !seen.insert(code) {
            return Err(invalid("code", "duplicate refusal code"));
        }
        if !OWNED_CODES.contains(&code.0) {
            continue;
        }
        if table
            .entries
            .iter()
            .any(|(k, _)| !FIELDS.contains(&k.as_str()))
        {
            return Err(invalid("catalogue", "unknown refusal field"));
        }
        let retry_after_s = match table.get("retry_after_s") {
            None => None,
            Some(Value::Int(v)) => {
                Some(u32::try_from(*v).map_err(|_| invalid("retry_after_s", "outside u32"))?)
            }
            _ => {
                return Err(invalid(
                    "retry_after_s",
                    "expected integer or omitted field",
                ));
            }
        };
        let row = RefusalRow {
            code,
            name: string(table, "name")?.into(),
            exit: exit(table, "exit")?,
            retryable: match table.get("retryable") {
                Some(Value::Bool(v)) => *v,
                _ => return Err(invalid("retryable", "expected boolean")),
            },
            retry_after_s,
            owner: string(table, "owner")?.into(),
            fix_cmd: match table.get("fix_cmd") {
                None => None,
                Some(Value::Str(v)) => Some(v.clone()),
                _ => return Err(invalid("fix_cmd", "expected string or omitted field")),
            },
            docs: match (code.0, table.get("docs")) {
                // B3D-FINAL-10: BD-092 completes 410 at M0 without `docs`; BD-485 adds `docs` at M3.
                (410, None) => DocAnchor("robot-docs#FFOREST-REF-410".into()),
                (_, Some(Value::Str(s))) => DocAnchor::new(s.as_str())?,
                _ => return Err(invalid("docs", "expected a string")),
            },
            what: string(table, "what")?.into(),
            fix_hint: string(table, "fix_hint")?.into(),
            alternatives: strings(table, "alternatives")?,
            alt_exits: match table.get("alt_exits") {
                Some(Value::Array(values)) => values
                    .iter()
                    .map(|v| match v {
                        Value::Int(n) => ExitCode::new(
                            u8::try_from(*n).map_err(|_| invalid("alt_exits", "outside u8"))?,
                        ),
                        _ => Err(invalid("alt_exits", "expected integer exits")),
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                _ => return Err(invalid("alt_exits", "expected an array")),
            },
            retired_by: strings(table, "retired_by")?
                .iter()
                .map(|s| RefusalCode::parse(s))
                .collect::<Result<Vec<_>, _>>()?,
        };
        validate_row(&row)?;
        owned.push(row);
    }
    owned.sort_by_key(|row| row.code);
    if owned.iter().map(|r| r.code.0).collect::<Vec<_>>() != OWNED_CODES {
        return Err(invalid("catalogue", "missing completed refusal rows"));
    }
    Ok(owned)
}

// Allocation metadata is seed-owned and intentionally contains overlapping
// broad and section-specific blocks. Validate its closed shape without
// rewriting those ranges or inventing a new ownership rule.
fn validate_blocks(value: Option<&Value>) -> Result<(), RefusalError> {
    let Some(Value::Array(blocks)) = value else {
        return Err(invalid("block", "expected allocation block tables"));
    };
    if blocks.is_empty() {
        return Err(invalid("block", "missing allocation metadata"));
    }
    for block in blocks {
        let Value::Table(block) = block else {
            return Err(invalid("block", "expected an allocation block table"));
        };
        if block.entries.len() != 4
            || block
                .entries
                .iter()
                .any(|(key, _)| !matches!(key.as_str(), "lo" | "hi" | "subject" | "sections"))
        {
            return Err(invalid(
                "block",
                "expected lo, hi, subject and sections only",
            ));
        }
        match (block.get("lo"), block.get("hi")) {
            (Some(Value::Int(lo)), Some(Value::Int(hi)))
                if (100..=999).contains(lo) && (*lo..=999).contains(hi) => {}
            _ => {
                return Err(invalid(
                    "block",
                    "expected ordered three-digit allocation bounds",
                ));
            }
        }
        if !key_ok(string(block, "subject")?) {
            return Err(invalid(
                "block.subject",
                "expected a nonempty allocation subject",
            ));
        }
        if strings(block, "sections")?
            .iter()
            .any(|section| !key_ok(section))
        {
            return Err(invalid("block.sections", "invalid section reference"));
        }
    }
    Ok(())
}
fn string<'a>(table: &'a Table, field: &str) -> Result<&'a str, RefusalError> {
    match table.get(field) {
        Some(Value::Str(s)) => Ok(s),
        _ => Err(invalid(field, "expected a string")),
    }
}
fn strings(table: &Table, field: &str) -> Result<Vec<String>, RefusalError> {
    match table.get(field) {
        Some(Value::Array(values)) => values
            .iter()
            .map(|v| match v {
                Value::Str(s) => Ok(s.clone()),
                _ => Err(invalid(field, "expected string array")),
            })
            .collect(),
        _ => Err(invalid(field, "expected an array")),
    }
}
fn exit(table: &Table, field: &str) -> Result<ExitCode, RefusalError> {
    match table.get(field) {
        Some(Value::Int(n)) => {
            ExitCode::new(u8::try_from(*n).map_err(|_| invalid(field, "outside u8"))?)
        }
        _ => Err(invalid(field, "expected integer exit")),
    }
}

pub(super) fn validate_row(row: &RefusalRow) -> Result<(), RefusalError> {
    if !OWNED_CODES.contains(&row.code.0) {
        return Err(invalid("code", "not a completed BD-040 row"));
    }
    for (field, value) in [
        ("name", &row.name),
        ("owner", &row.owner),
        ("what", &row.what),
        ("fix_hint", &row.fix_hint),
    ] {
        if !key_ok(value) {
            return Err(invalid(
                field,
                "expected nonempty, trimmed, control-free text",
            ));
        }
    }
    let expected_exit = match row.code.0 {
        110 | 139 | 147 | 322 => 2,
        245 | 268 | 553 => 5,
        135 | 214 | 217 | 223 | 227 | 238 | 241 | 258 | 270 | 314 | 526 | 530 | 537 | 625 | 626
        | 627 | 629 => 6,
        247 | 251 | 252 | 253 | 264 | 265 | 266 | 269 | 274 | 275 | 276 | 304 | 308 | 316 | 319
        | 323 | 325 | 329 | 330 | 410 | 618 | 621 => 7,
        101 | 130 | 165 | 218 | 219 | 233 | 240 | 246 | 259 | 261 | 267 | 271 | 272 | 527 | 529
        | 539 | 701 | 710 => 8,
        531 | 532 | 533 | 538 | 711 => 3,
        _ => 3,
    };
    if row.exit != ExitCode(expected_exit) {
        return Err(invalid(
            "exit",
            "exit differs from the fixed code-to-exit mapping",
        ));
    }
    let expected_retryable = matches!(row.code.0, 135 | 214 | 268 | 553 | 629);
    if row.retryable != expected_retryable || row.retry_after_s.is_some() {
        return Err(invalid(
            "retryable",
            "completed rows only retry 135/214/268/553/629 and have no static retry delay",
        ));
    }
    let is_data_lane = matches!(row.code.0, 251..=262 | 264..=276 | 553);
    if !is_data_lane && row.what != row.name {
        return Err(invalid(
            "what",
            "what must use the catalogue condition text",
        ));
    }
    if row.docs.0 != format!("robot-docs#{}", row.code) {
        return Err(invalid(
            "docs",
            "docs must identify this refusal's robot-docs anchor",
        ));
    }
    let expected_template = match row.code.0 {
        105 | 106 | 109 => Some("fforest units cards --from <from> --to <to>"),
        119 => Some("fforest landbase diff <a> <b>"),
        123 => Some("fforest risk cvar --world <w>"),
        135 => Some("fforest landbase amend <current-id> --ops {ops}"),
        136 | 138 => Some("fforest landbase amend <id> --ops {ops}"),
        221 | 224 => Some(
            "fforest forecast register --question {question} --dist {dist} --rule {rule} --baseline {baseline}",
        ),
        251 => Some("fforest data catalog --proxy-for <source>"),
        253 => Some("fforest data notice --corpus <id>"),
        254 => Some("fforest data corpus audit --manifest <p> --check-gaps"),
        256 => Some("fforest data catalog --role observation"),
        257 => Some("fforest data corpus audit --manifest <p> --check-evalid"),
        258 | 262 | 268 | 270 => Some("fforest data resolver list --domain <r>"),
        259 | 267 | 271 | 272 => Some("fforest data verify --corpus <id>"),
        260 => Some("fforest field dialect list"),
        261 | 265 => Some("fforest data quarantine --file <p> --dialect <id> --source <id>"),
        264 | 274 => Some("fforest data license-check --corpus <id>"),
        273 => Some("fforest data catalog --source <id>"),
        304 => Some("fforest effect request-authority <digest> --card"),
        308 => Some("fforest world show"),
        314 => Some("fforest effect show <digest>"),
        329 => Some("fforest effect status <digest>"),
        492 => Some("fforest robot-docs ceiling"),
        553 => Some("fforest doctor --json"),
        _ => None,
    };
    let expected_alternatives: &[&str] = match row.code.0 {
        260 => &["fforest field dialect propose"],
        _ => &[],
    };
    if row.fix_cmd.as_deref() != expected_template
        || row.alternatives.len() != expected_alternatives.len()
        || row
            .alternatives
            .iter()
            .zip(expected_alternatives)
            .any(|(actual, expected)| actual != expected)
    {
        return Err(invalid(
            "fix_cmd",
            "templates differ from the completed catalogue contract",
        ));
    }
    if let Some(template) = &row.fix_cmd {
        commands::validate_template_syntax(template)?;
    }
    for template in &row.alternatives {
        commands::validate_template_syntax(template)?;
    }
    let mut exits = BTreeSet::new();
    for exit in &row.alt_exits {
        ExitCode::new(exit.0)?;
        if *exit == row.exit || !exits.insert(exit.0) {
            return Err(invalid("alt_exits", "repeated or default alternate exit"));
        }
    }
    if (row.code.0 == 227 && row.retired_by != [RefusalCode(258)])
        || (row.code.0 != 227 && !row.retired_by.is_empty())
    {
        return Err(invalid(
            "retired_by",
            "only 227 is retired, by 258, in the completed catalogue slice",
        ));
    }
    Ok(())
}
