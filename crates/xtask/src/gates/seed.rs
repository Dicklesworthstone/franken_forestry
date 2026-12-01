//! Commit-1 FMT-GATE-1 rows recomputed from the root plan (B3D-LEAD-09 (4)): a §36 register row is seeded when
//! the plan states its claim in one of four forms (the register line's label `| GATE-X | Claim: …`, an owner
//! section's gate paragraph `**GATE-X** (…; Claim; …)`, §36.1's `GATE-X is Claim`, or §40.2's Discipline row).
//! Owner, threshold and arms come from the register cells; alpha, operating curves and alias rows from the LEAD
//! DECISION lines that state them; run slots only for the five WP-00 gates (B3D-WP-00-13).

use super::{ClaimType, GateDef, GateRun, Milestone, Ratio};
use std::collections::BTreeMap;

/// Register rows B3D-WP-15b-55 keeps out of commit 1 (their run beads register the full rows).
pub const NOT_SEEDED: &[&str] = &["GATE-FIELD-01", "GATE-FIELD-02", "GATE-FIELD-03"];

/// The one alias row seeded at commit 1 (B3D-WP-16-01): GATE-DEC-04, alias of GATE-ACCT-02, KnownAnswer.
pub const SEEDED_ALIAS: (&str, &str) = ("GATE-DEC-04", "GATE-ACCT-02");

/// One §36 register line: `| Gate | Threshold / statement | Milestone | Arithmetic in § | Arms kill |`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterLine {
    pub id: String,
    pub threshold: String,
    pub milestone: String,
    pub owner: String,
    pub arms: Vec<String>,
}

fn section<'a>(plan: &'a str, heading: &str) -> Result<&'a str, String> {
    let start = plan
        .find(&format!("\n{heading}"))
        .ok_or_else(|| format!("the plan has no `{heading}` heading"))?
        + 1;
    let body = &plan[start..];
    let end = body[heading.len()..]
        .find("\n## ")
        .into_iter()
        .chain(body[heading.len()..].find("\n### "))
        .min()
        .map_or(body.len(), |i| i + heading.len());
    Ok(&body[..end])
}

/// The §36 register lines, cells split from the right (only the threshold may hold ` | `).
pub fn register_lines(plan: &str) -> Result<Vec<RegisterLine>, String> {
    let register = section(plan, "## 36. Gate register")?;
    let mut out: Vec<RegisterLine> = Vec::new();
    for line in register.lines() {
        let Some(inner) = line.strip_prefix("| GATE-") else {
            continue;
        };
        let inner = inner
            .strip_suffix(" |")
            .ok_or_else(|| format!("register line without a closing cell: {line}"))?;
        let mut cells = inner.rsplitn(4, " | ");
        let (Some(arms), Some(owner), Some(milestone), Some(rest)) =
            (cells.next(), cells.next(), cells.next(), cells.next())
        else {
            return Err(format!("register line with fewer than five cells: {line}"));
        };
        let (tail, threshold) = rest
            .split_once(" | ")
            .ok_or_else(|| format!("register line with fewer than five cells: {line}"))?;
        let id = format!("GATE-{tail}");
        if out.iter().any(|l| l.id == id) {
            return Err(format!("{id} has two register lines"));
        }
        out.push(RegisterLine {
            id,
            threshold: threshold.to_owned(),
            milestone: milestone.to_owned(),
            owner: owner.to_owned(),
            arms: if arms == "—" {
                Vec::new()
            } else {
                arms.split(", ").map(str::to_owned).collect()
            },
        });
    }
    Ok(out)
}

const SPELLINGS: &[(&str, ClaimType)] = &[
    ("Discipline", ClaimType::Discipline),
    ("Security", ClaimType::Security),
    ("Parity", ClaimType::Parity),
    ("KnownAnswer", ClaimType::KnownAnswer),
    ("Known answer", ClaimType::KnownAnswer),
    ("RobustValue", ClaimType::RobustValue),
    ("Robust value", ClaimType::RobustValue),
    ("Reconciliation", ClaimType::Reconciliation),
    ("Performance", ClaimType::Performance),
];

/// The claim an owner-paragraph item spells (`Known answer`, `Performance (world scale)`, `Parity`).
fn spelled_claim(item: &str) -> Option<ClaimType> {
    SPELLINGS
        .iter()
        .find(|(s, _)| {
            item.strip_prefix(s).is_some_and(|rest| {
                rest.is_empty() || rest.starts_with(' ') || rest.starts_with('(')
            })
        })
        .map(|(_, c)| *c)
}

/// The text inside a parenthesis whose opening `(` precedes `s`, or None when it never closes.
fn balanced(s: &str) -> Option<&str> {
    let mut depth = 1usize;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&s[..i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Split at `;` outside nested parentheses.
fn split_top(s: &str) -> Vec<&str> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0usize);
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ';' if depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

fn id_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-'
}

/// Every `GATE-…` id token in `text`.
fn gate_ids(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("GATE-") {
        let tail = &rest[i..];
        let end = tail.find(|c: char| !id_char(c)).unwrap_or(tail.len());
        out.push(tail[..end].trim_end_matches('-'));
        rest = &tail[end..];
    }
    out
}

/// Every gate whose claim the plan states, by the four forms; two different stated claims for one gate refuse.
pub fn stated_claims(
    plan: &str,
    register: &[RegisterLine],
) -> Result<BTreeMap<String, ClaimType>, String> {
    let mut found: BTreeMap<String, Vec<(ClaimType, &'static str)>> = BTreeMap::new();
    let mut add = |id: &str, c: ClaimType, how: &'static str| {
        found.entry(id.to_owned()).or_default().push((c, how))
    };

    for line in register {
        if let Some((label, _)) = line.threshold.split_once(':')
            && let Some(c) = ClaimType::parse(label)
        {
            add(&line.id, c, "register label");
        }
    }

    let mut rest = plan;
    while let Some(i) = rest.find("**GATE-") {
        let after = &rest[i + 2..];
        let Some(j) = after.find("**") else { break };
        let id = &after[..j];
        let tail = &after[j + 2..];
        if id.chars().all(id_char)
            && let Some(open) = tail.strip_prefix(" (")
            && let Some(inner) = balanced(open)
        {
            for item in split_top(inner) {
                if let Some(c) = spelled_claim(item.trim()) {
                    add(id, c, "owner paragraph");
                }
            }
        }
        rest = tail;
    }

    let s361 = section(plan, "### 36.1")?;
    for (spelled, c) in SPELLINGS {
        let pattern = format!(" is {spelled}");
        for (pos, _) in s361.match_indices(&pattern) {
            if s361[pos + pattern.len()..]
                .chars()
                .next()
                .is_some_and(|ch| ch.is_alphanumeric())
            {
                continue;
            }
            let before = &s361[..pos];
            let start = before.rfind(|ch: char| !id_char(ch)).map_or(0, |k| k + 1);
            if before[start..].starts_with("GATE-") {
                add(&before[start..], *c, "§36.1");
            }
        }
    }

    let s402 = section(plan, "### 40.2")?;
    let row = s402
        .lines()
        .find(|l| l.starts_with("| Discipline |"))
        .ok_or("§40.2 has no Discipline row")?;
    for id in gate_ids(row) {
        add(id, ClaimType::Discipline, "§40.2 Discipline row");
    }

    let mut out = BTreeMap::new();
    for (id, claims) in found {
        let (first, how) = claims[0];
        if let Some((other, other_how)) = claims.iter().find(|(c, _)| *c != first) {
            return Err(format!(
                "{id}: the plan states two claims, {first} ({how}) and {other} ({other_how})"
            ));
        }
        out.insert(id, first);
    }
    Ok(out)
}

fn ratio(num: u64, den: u64) -> Ratio {
    Ratio::new(num, den)
}

/// alpha and operating_curve as the LEAD DECISION lines state them (B3D-WP-16-01, -11b-01, -06b-102); null and
/// `[]` for every other row.
pub fn stated_alpha_curve(id: &str) -> (Option<Ratio>, Vec<(String, Ratio)>) {
    let curve = |points: &[(&str, u64, u64)]| {
        points
            .iter()
            .map(|(s, n, d)| ((*s).to_owned(), ratio(*n, *d)))
            .collect()
    };
    match id {
        "GATE-FA-03" => (
            Some(ratio(1, 20)),
            curve(&[
                ("p = 0.015 failed-draw rate, 200 IID draws", 487, 10000),
                ("p = 0", 1, 1),
            ]),
        ),
        "GATE-ACCT-02" => (
            Some(ratio(1, 20)),
            curve(&[
                (
                    "0.98 caught / 0.02 false per arm, 18 independent arms",
                    479,
                    500,
                ),
                ("0.98/0.02 under any dependence (lower bound)", 957, 1000),
                ("13.9% error rate", 1, 20),
                ("0.90/0.10 (upper bound)", 6, 125),
            ]),
        ),
        "GATE-MILL-02" => (
            None,
            curve(&[("0.95 within tolerance", 123, 125), ("0.65", 11, 250)]),
        ),
        "GATE-WOOD-03" => (
            None,
            curve(&[
                ("nominal IID coverage 0.95", 97, 100),
                ("0.80", 33, 125),
                ("0.70", 21, 500),
            ]),
        ),
        "GATE-DEC-01" => (
            None,
            curve(&[
                ("configuration success 0.95", 121, 125),
                ("0.80", 127, 1000),
                ("0.75", 17, 500),
            ]),
        ),
        _ => (None, Vec::new()),
    }
}

/// The five WP-00 run slots of B3D-WP-00-13.
pub fn wp00_runs(id: &str) -> Vec<GateRun> {
    match id {
        "GATE-REG-01" | "GATE-SCOPE-01" | "GATE-LAYER-01" | "GATE-CONTRACT-01" => {
            vec![GateRun::new(Milestone::M0, "repo")]
        }
        "GATE-SUB-02" => vec![GateRun::new(Milestone::M0, "quarterly")],
        _ => Vec::new(),
    }
}

/// The commit-1 rows: plan-stated register rows (less [`NOT_SEEDED`] and every alias but [`SEEDED_ALIAS`]),
/// sorted by id.
pub fn seed(plan: &str) -> Result<Vec<GateDef>, String> {
    let register = register_lines(plan)?;
    let claims = stated_claims(plan, &register)?;
    let mut rows = Vec::new();
    for line in &register {
        if NOT_SEEDED.contains(&line.id.as_str()) {
            continue;
        }
        let alias_of = (line.id == SEEDED_ALIAS.0).then(|| SEEDED_ALIAS.1.to_owned());
        if alias_of.is_none() && line.threshold.starts_with("Alias of ") {
            continue;
        }
        let claim = match (&alias_of, claims.get(&line.id)) {
            (Some(_), _) => ClaimType::KnownAnswer,
            (None, Some(c)) => *c,
            (None, None) => continue,
        };
        let (alpha, operating_curve) = stated_alpha_curve(&line.id);
        rows.push(GateDef {
            id: line.id.clone(),
            claim,
            owner: line.owner.clone(),
            runs: wp00_runs(&line.id),
            threshold: line.threshold.clone(),
            alias_of,
            arms: line.arms.clone(),
            alpha,
            operating_curve,
        });
    }
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(rows)
}
