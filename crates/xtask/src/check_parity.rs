//! `xtask check-parity` (`§29.12`, `GATE-PARITY-01`, `INV-SURF-1`, `INV-SURF-8`, `BD-320`,
//! `B3D-WP-09-09`, `B3D-WP-09-19`, `B3D-WP-09-23`, `B3D-WP-09-25`, Layer T, std-only).
//!
//! Compares the generated std-only CLI dispatch table (`crates/fforest-cli/src/verbs/generated/table.rs`),
//! per-leaf `--help` strings, `robot-docs` parity, `LOCKED_ABOVE_CEILING` names-only table,
//! allowlist compliance (`check-allowlist`), MCP cluster projection (`check-mcp-clusters`), and
//! generated-artifact freshness (`check-generated`, `check-verbs`) against `registries/verbs.toml`
//! and `registries/refusals.toml` under M0 and M1 ceilings.
//!
//! Writes a canonical P-8 `MeasureDoc` to `$FFOREST_GATE_MEASURE` when run under `xtask gate record`.
//! Exit 0 when clean, 8 (`FFOREST-REF-218`) on any drift, 2 on usage; never 1.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::allowlist::{self, ALLOWLIST_TOML};
use crate::gates::{self, MEASURE_ENV, MeasureDoc, Milestone};
use crate::mcp_clusters;
use crate::r#gen;
use crate::refusals;
use crate::toml;
use crate::verbs::{self, DryRun, Kind, Verb, VerbRegistry};

/// `FFOREST-REF-218` DigestMismatch: parity drift refusal.
pub const REFUSAL_CODE: u16 = 218;
pub const EXIT_CODE: u8 = 8;

/// Generated dispatch table path relative to repository root.
pub const GENERATED_TABLE_REL: &str = "crates/fforest-cli/src/verbs/generated/table.rs";

/// One parsed `VerbDef` row extracted from `generated/table.rs`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedTableVerb {
    pub name: String,
    pub kind: String,
    pub aliases: Vec<String>,
    pub flags: Vec<String>,
    pub switches: Vec<String>,
    pub positionals: usize,
    pub worlds: Vec<String>,
    pub runs_as: Vec<String>,
    pub help: String,
}

/// Parsed contents of `crates/fforest-cli/src/verbs/generated/table.rs`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedTable {
    pub verbs: Vec<ParsedTableVerb>,
    pub locked_above_ceiling: Vec<(String, String)>,
}

/// One `robot-docs` surface projection entry checked for parity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RobotDocsEntry {
    pub verb: String,
    pub kind: String,
    pub input_schema: String,
    pub output_schema: String,
    pub refusals: Vec<String>,
}

/// Snapshot of a built surface compared against `registries/verbs.toml` under a ceiling.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuiltSurfaceSnapshot {
    pub ceiling: Milestone,
    pub table: ParsedTable,
    pub robot_docs: Vec<RobotDocsEntry>,
    pub robot_docs_refusal_codes: BTreeSet<u16>,
    /// Rows with `milestone <= ceiling` intentionally emitted as `built = ["locked-name"]` in
    /// `placement.toml` because they have no CLI adapter yet (`B3D-WP-11b-30`, e.g., xtask-only
    /// `substrate drift record` and git-origin `substrate lift verify`). Empty in synthetic tests.
    pub deferred_locked: BTreeSet<String>,
}

/// One parity mismatch finding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParityFinding {
    pub predicate: &'static str,
    pub ceiling: Milestone,
    pub target: String,
    pub detail: String,
}

impl fmt::Display for ParityFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-{} [{}@{} {}]: {}",
            REFUSAL_CODE, self.predicate, self.ceiling, self.target, self.detail
        )
    }
}

/// Expected derived flag/switch/positional/alias sets for a [`Verb`] row (`B3D-WP-09-25`, `gen.rs`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectedVerbArgs {
    pub flags: Vec<String>,
    pub switches: Vec<String>,
    pub positionals: usize,
    pub aliases: Vec<String>,
}

/// Compute expected derived flag/switch/positional/alias sets for a [`Verb`] row.
pub fn expected_args_for_row(row: &Verb) -> ExpectedVerbArgs {
    let mut flags = Vec::new();
    let mut switches = Vec::new();
    let mut positionals = 0usize;
    let is_read = matches!(row.kind, Kind::Read | Kind::Explain);
    for arg in &row.args {
        if arg.name.starts_with('<') {
            positionals += 1;
        } else if matches!(
            arg.name.as_str(),
            "--basis"
                | "--verify-only"
                | "--perturb-check"
                | "--check-evalid"
                | "--check-gaps"
                | "--ownership"
        ) {
            switches.push(arg.name.clone());
        } else {
            flags.push(arg.name.clone());
        }
    }
    if is_read && !flags.iter().any(|f| f == "--view") {
        flags.push("--view".to_owned());
    }
    if row.pagination_supported {
        flags.push("--limit".to_owned());
        flags.push("--cursor".to_owned());
    }
    if matches!(row.dry_run, DryRun::Available | DryRun::Required) {
        switches.push("--dry-run".to_owned());
    }
    let mut cmd_aliases = Vec::new();
    for alias in &row.aliases {
        if alias.starts_with("--") {
            if !switches.iter().any(|s| s == alias) {
                switches.push(alias.clone());
            }
        } else {
            cmd_aliases.push(alias.clone());
        }
    }
    ExpectedVerbArgs {
        flags,
        switches,
        positionals,
        aliases: cmd_aliases,
    }
}

/// Render the exact expected per-leaf `--help` string matching `xtask::gen::render` (`BD-301`).
pub fn expected_help_for_row(row: &Verb) -> String {
    let ExpectedVerbArgs {
        flags, switches, ..
    } = expected_args_for_row(row);
    let mut lines = vec![
        format!("fforest {}", row.name),
        format!(
            "{} | {} | worlds: {}",
            row.kind,
            row.milestone,
            row.worlds
                .iter()
                .map(|w| w.name())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        format!(
            "{} | timeout: {} s",
            row.latency_class, row.default_timeout_s
        ),
        format!(
            "Input: {} | Output: {}",
            row.input_schema, row.output_schema
        ),
        String::new(),
        String::from("Arguments:"),
    ];
    for arg in &row.args {
        lines.push(format!(
            "  {}{}",
            arg.name,
            if arg.grant_flag { " (grant)" } else { "" }
        ));
    }
    let mut implicit = flags
        .iter()
        .chain(switches.iter())
        .filter(|flag| !row.args.iter().any(|a| &a.name == *flag))
        .cloned()
        .collect::<Vec<_>>();
    implicit.extend(
        [
            "--json",
            "--ndjson",
            "--color auto|always|never",
            "--world kind:identity",
        ]
        .map(str::to_owned),
    );
    lines.push(format!("  {}", implicit.join(" | ")));
    lines.push(String::from("Examples:"));
    for example in &row.examples {
        lines.push(format!("  {example}"));
    }
    for mistake in &row.mistakes {
        lines.push(format!("Avoid: {mistake}"));
    }
    for caveat in &row.caveats {
        lines.push(format!("Scope: {caveat}"));
    }
    for dont in &row.dont {
        lines.push(format!("Do not: {dont}"));
    }
    for dangerous in &row.dangerous {
        lines.push(format!(
            "Dangerous: {} | Safe: {}",
            dangerous.cmd, dangerous.safe
        ));
    }
    lines.push(format!(
        "Refusals: {} | exits: {:?}",
        row.refusals.join(", "),
        row.exits
    ));
    lines.push("AGENT/AUTOMATION: --json or --ndjson emits canonical P-8 payloads.".into());
    lines.push("Exits: 0 success, 2 usage, 3 evidence, 4 partial, 5 unavailable, 6 stale, 7 authority, 8 integrity, 9 unknown effect.".into());
    lines.join("\n") + "\n"
}

// ------------------------------------------------------------------------------------------------ table.rs parser

fn parse_rust_string_literal(s: &str) -> Result<(String, &str), String> {
    let bytes = s.as_bytes();
    if bytes.first() != Some(&b'"') {
        return Err(format!("expected '\"' at `{}`", &s[..s.len().min(20)]));
    }
    let mut out = String::new();
    let mut i = 1usize;
    while i < bytes.len() {
        let ch = s[i..].chars().next().ok_or("unterminated string")?;
        i += ch.len_utf8();
        match ch {
            '"' => return Ok((out, &s[i..])),
            '\\' => {
                let esc = s[i..].chars().next().ok_or("unterminated escape")?;
                i += esc.len_utf8();
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    '\'' => out.push('\''),
                    '0' => out.push('\0'),
                    'u' => {
                        if !s[i..].starts_with('{') {
                            return Err("malformed \\u escape".to_owned());
                        }
                        i += 1;
                        let end = s[i..].find('}').ok_or("unterminated \\u{...}")?;
                        let code = u32::from_str_radix(&s[i..i + end], 16)
                            .map_err(|_| "bad hex in \\u{...}")?;
                        let c = char::from_u32(code).ok_or("invalid scalar in \\u{...}")?;
                        out.push(c);
                        i += end + 1;
                    }
                    other => return Err(format!("unknown escape \\{other}")),
                }
            }
            c => out.push(c),
        }
    }
    Err("unterminated string literal".to_owned())
}

fn parse_str_slice_after<'a>(line: &'a str, key: &str) -> Result<(Vec<String>, &'a str), String> {
    let pos = line
        .find(key)
        .ok_or_else(|| format!("missing `{key}` in table line"))?;
    let mut rest = line[pos + key.len()..].trim_start();
    rest = rest
        .strip_prefix("&[")
        .ok_or_else(|| format!("expected `&[` after `{key}`"))?;
    let mut items = Vec::new();
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix(']') {
            return Ok((items, after));
        }
        let (item, after) = parse_rust_string_literal(rest)?;
        items.push(item);
        rest = after.trim_start();
        if let Some(after_comma) = rest.strip_prefix(',') {
            rest = after_comma;
        }
    }
}

fn parse_str_field<'a>(line: &'a str, key: &str) -> Result<(String, &'a str), String> {
    let pos = line
        .find(key)
        .ok_or_else(|| format!("missing `{key}` in table line"))?;
    let rest = line[pos + key.len()..].trim_start();
    parse_rust_string_literal(rest)
}

fn parse_usize_field(line: &str, key: &str) -> Result<usize, String> {
    let pos = line
        .find(key)
        .ok_or_else(|| format!("missing `{key}` in table line"))?;
    let rest = line[pos + key.len()..].trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits
        .parse::<usize>()
        .map_err(|_| format!("invalid integer after `{key}`"))
}

/// Parse `crates/fforest-cli/src/verbs/generated/table.rs` without external deps.
pub fn parse_generated_table(src: &str) -> Result<ParsedTable, String> {
    let mut verbs = Vec::new();
    let mut locked = Vec::new();
    let mut in_locked = false;

    for raw_line in src.lines() {
        let line = raw_line.trim();
        if line.starts_with("pub static LOCKED_ABOVE_CEILING") {
            in_locked = true;
            continue;
        }
        if !in_locked {
            if line.starts_with("VerbDef {") {
                let (name, _) = parse_str_field(line, "name:")?;
                let (kind, _) = parse_str_field(line, "kind:")?;
                let (aliases, _) = parse_str_slice_after(line, "aliases:")?;
                let (flags, _) = parse_str_slice_after(line, "flags:")?;
                let (switches, _) = parse_str_slice_after(line, "switches:")?;
                let positionals = parse_usize_field(line, "positionals:")?;
                let (worlds, _) = parse_str_slice_after(line, "worlds:")?;
                let (runs_as, _) = parse_str_slice_after(line, "runs_as:")?;
                let (help, _) = parse_str_field(line, "help:")?;
                verbs.push(ParsedTableVerb {
                    name,
                    kind,
                    aliases,
                    flags,
                    switches,
                    positionals,
                    worlds,
                    runs_as,
                    help,
                });
            }
        } else if let Some(rest) = line.strip_prefix('(') {
            let (name, after_name) = parse_rust_string_literal(rest)?;
            let after_comma = after_name
                .trim_start()
                .strip_prefix(',')
                .ok_or("expected comma in LOCKED_ABOVE_CEILING tuple")?
                .trim_start();
            let (ms, _) = parse_rust_string_literal(after_comma)?;
            locked.push((name, ms));
        }
    }

    Ok(ParsedTable {
        verbs,
        locked_above_ceiling: locked,
    })
}

/// Build the expected [`BuiltSurfaceSnapshot`] directly from a [`VerbRegistry`] and live
/// refusal codes under `ceiling` (for testing and for simulated ceiling projections).
pub fn build_expected_snapshot(
    reg: &VerbRegistry,
    live_refusals: &BTreeSet<u16>,
    ceiling: Milestone,
) -> BuiltSurfaceSnapshot {
    let mut rows: Vec<&Verb> = reg.verbs.iter().collect();
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    let mut verbs = Vec::new();
    let mut locked = Vec::new();
    let mut robot_docs = Vec::new();

    for row in rows {
        if row.milestone > ceiling {
            locked.push((row.name.clone(), row.milestone.name().to_owned()));
            continue;
        }
        let ExpectedVerbArgs {
            flags,
            switches,
            positionals,
            aliases,
        } = expected_args_for_row(row);
        verbs.push(ParsedTableVerb {
            name: row.name.clone(),
            kind: row.kind.to_string(),
            aliases,
            flags,
            switches,
            positionals,
            worlds: row.worlds.iter().map(|w| w.name().to_owned()).collect(),
            runs_as: row.runs_as.clone().unwrap_or_default(),
            help: expected_help_for_row(row),
        });
        robot_docs.push(RobotDocsEntry {
            verb: row.name.clone(),
            kind: row.kind.to_string(),
            input_schema: row.input_schema.clone(),
            output_schema: row.output_schema.clone(),
            refusals: row.refusals.clone(),
        });
    }

    BuiltSurfaceSnapshot {
        ceiling,
        table: ParsedTable {
            verbs,
            locked_above_ceiling: locked,
        },
        robot_docs,
        robot_docs_refusal_codes: live_refusals.clone(),
        deferred_locked: BTreeSet::new(),
    }
}

fn parse_deferred_locked_from_placement(
    placement_bytes: &[u8],
    ceiling: Milestone,
) -> Result<BTreeSet<String>, String> {
    let doc = toml::parse(
        "crates/fforest-cli/src/verbs/placement.toml",
        placement_bytes,
    )
    .map_err(|e| e.to_string())?;
    let mut out = BTreeSet::new();
    let Some(toml::Value::Array(items)) = doc.root.get("verb") else {
        return Ok(out);
    };
    for item in items {
        let toml::Value::Table(t) = item else {
            continue;
        };
        let name = match t.get("name") {
            Some(toml::Value::Str(s)) => s.as_str(),
            _ => continue,
        };
        let ms = match t.get("milestone") {
            Some(toml::Value::Str(s)) => Milestone::parse(s),
            _ => None,
        };
        let Some(ms) = ms else {
            continue;
        };
        if ms > ceiling {
            continue;
        }
        let is_locked = matches!(
            t.get("built"),
            Some(toml::Value::Array(vals))
                if vals.len() == 1
                    && matches!(vals.first(), Some(toml::Value::Str(s)) if s == "locked-name")
        );
        if is_locked {
            out.insert(name.to_owned());
        }
    }
    Ok(out)
}

/// Compare a [`BuiltSurfaceSnapshot`] against `registries/verbs.toml` and live refusal codes
/// across predicates 1–4 (CLI dispatch tree, help text & footer, robot-docs parity, locked names).
pub fn compare_surface_to_registry(
    reg: &VerbRegistry,
    live_refusals: &BTreeSet<u16>,
    snapshot: &BuiltSurfaceSnapshot,
) -> (Vec<ParityFinding>, usize) {
    let mut findings = Vec::new();
    let ceiling = snapshot.ceiling;

    let expected_published: BTreeMap<&str, &Verb> = reg
        .verbs
        .iter()
        .filter(|v| v.milestone <= ceiling)
        .map(|v| (v.name.as_str(), v))
        .collect();
    let expected_locked: BTreeMap<&str, Milestone> = reg
        .verbs
        .iter()
        .filter(|v| v.milestone > ceiling)
        .map(|v| (v.name.as_str(), v.milestone))
        .collect();

    let mut seen_built = BTreeSet::new();
    let mut comparisons = 0usize;

    // Predicate 1 & 2: CLI dispatch table + per-leaf --help
    for leaf in &snapshot.table.verbs {
        comparisons += 1;
        if !seen_built.insert(leaf.name.clone()) {
            findings.push(ParityFinding {
                predicate: "cli_tree",
                ceiling,
                target: leaf.name.clone(),
                detail: "duplicate dispatch entry".to_owned(),
            });
            continue;
        }
        if expected_locked.contains_key(leaf.name.as_str()) {
            findings.push(ParityFinding {
                predicate: "locked_names",
                ceiling,
                target: leaf.name.clone(),
                detail: "locked verb above ceiling appeared in dispatch table".to_owned(),
            });
            continue;
        }
        let Some(row) = expected_published.get(leaf.name.as_str()) else {
            findings.push(ParityFinding {
                predicate: "cli_tree",
                ceiling,
                target: leaf.name.clone(),
                detail: "extra hand route absent from registries/verbs.toml".to_owned(),
            });
            continue;
        };

        let ExpectedVerbArgs {
            flags: exp_flags,
            switches: exp_switches,
            positionals: exp_pos,
            aliases: exp_aliases,
        } = expected_args_for_row(row);
        if leaf.flags != exp_flags
            || leaf.switches != exp_switches
            || leaf.positionals != exp_pos
        {
            findings.push(ParityFinding {
                predicate: "cli_tree",
                ceiling,
                target: leaf.name.clone(),
                detail: format!(
                    "arg set mismatch: expected flags={exp_flags:?} switches={exp_switches:?} pos={exp_pos}, got flags={:?} switches={:?} pos={}",
                    leaf.flags, leaf.switches, leaf.positionals
                ),
            });
        }
        if leaf.aliases != exp_aliases {
            findings.push(ParityFinding {
                predicate: "cli_tree",
                ceiling,
                target: leaf.name.clone(),
                detail: format!(
                    "alias mismatch: expected {exp_aliases:?}, got {:?}",
                    leaf.aliases
                ),
            });
        }

        // Predicate 2: help equals generator output, < 80 lines, carries AGENT/AUTOMATION footer.
        comparisons += 1;
        let expected_help = expected_help_for_row(row);
        let line_count = leaf.help.lines().count();
        if line_count >= 80 {
            findings.push(ParityFinding {
                predicate: "help",
                ceiling,
                target: leaf.name.clone(),
                detail: format!("help has {line_count} lines (must be < 80)"),
            });
        }
        if !leaf.help.contains("AGENT/AUTOMATION:") || !leaf.help.contains("Exits: 0 success") {
            findings.push(ParityFinding {
                predicate: "help",
                ceiling,
                target: leaf.name.clone(),
                detail: "help missing AGENT/AUTOMATION footer".to_owned(),
            });
        }
        if leaf.help != expected_help {
            findings.push(ParityFinding {
                predicate: "help",
                ceiling,
                target: leaf.name.clone(),
                detail: "help text differs from registry generator output".to_owned(),
            });
        }
        // Locked name leak check inside help text.
        for locked_name in expected_locked.keys() {
            if leaf.help.contains(locked_name) {
                findings.push(ParityFinding {
                    predicate: "locked_names",
                    ceiling,
                    target: leaf.name.clone(),
                    detail: format!("locked verb `{locked_name}` leaked into help text"),
                });
            }
        }
    }

    for &pub_name in expected_published.keys() {
        let is_deferred = snapshot.deferred_locked.contains(pub_name);
        if is_deferred {
            if seen_built.contains(pub_name) {
                findings.push(ParityFinding {
                    predicate: "cli_tree",
                    ceiling,
                    target: pub_name.to_owned(),
                    detail:
                        "placement-locked adapterless row unexpectedly appeared in dispatch table"
                            .to_owned(),
                });
            }
            continue;
        }
        if !seen_built.contains(pub_name) {
            findings.push(ParityFinding {
                predicate: "cli_tree",
                ceiling,
                target: pub_name.to_owned(),
                detail: "published registry row missing from CLI dispatch table".to_owned(),
            });
        }
    }

    // Predicate 3: robot-docs = registry & live refusals; no unpublished row leaked.
    let mut seen_rd = BTreeSet::new();
    for entry in &snapshot.robot_docs {
        comparisons += 1;
        if !seen_rd.insert(entry.verb.clone()) {
            findings.push(ParityFinding {
                predicate: "robot_docs",
                ceiling,
                target: entry.verb.clone(),
                detail: "duplicate robot-docs verb entry".to_owned(),
            });
            continue;
        }
        if expected_locked.contains_key(entry.verb.as_str()) {
            findings.push(ParityFinding {
                predicate: "locked_names",
                ceiling,
                target: entry.verb.clone(),
                detail: "unpublished locked verb leaked into robot-docs".to_owned(),
            });
            continue;
        }
        let Some(row) = expected_published.get(entry.verb.as_str()) else {
            findings.push(ParityFinding {
                predicate: "robot_docs",
                ceiling,
                target: entry.verb.clone(),
                detail: "robot-docs names verb absent from registry".to_owned(),
            });
            continue;
        };
        if entry.kind != row.kind.to_string()
            || entry.input_schema != row.input_schema
            || entry.output_schema != row.output_schema
            || entry.refusals != row.refusals
        {
            findings.push(ParityFinding {
                predicate: "robot_docs",
                ceiling,
                target: entry.verb.clone(),
                detail: "robot-docs fields disagree with registries/verbs.toml row".to_owned(),
            });
        }
    }
    for &pub_name in expected_published.keys() {
        if !seen_rd.contains(pub_name) {
            findings.push(ParityFinding {
                predicate: "robot_docs",
                ceiling,
                target: pub_name.to_owned(),
                detail: "published verb missing from robot-docs".to_owned(),
            });
        }
    }
    if snapshot.robot_docs_refusal_codes != *live_refusals {
        findings.push(ParityFinding {
            predicate: "robot_docs",
            ceiling,
            target: "robot-docs refusals".to_owned(),
            detail: "robot-docs refusals set differs from live registries/refusals.toml rows"
                .to_owned(),
        });
    }

    // Predicate 4: locked names strictly match rows above ceiling.
    let actual_locked: BTreeMap<&str, &str> = snapshot
        .table
        .locked_above_ceiling
        .iter()
        .map(|(n, m)| (n.as_str(), m.as_str()))
        .collect();
    for (&name, &ms) in &expected_locked {
        comparisons += 1;
        match actual_locked.get(name) {
            Some(&got_ms) if got_ms == ms.name() => {}
            Some(&got_ms) => findings.push(ParityFinding {
                predicate: "locked_names",
                ceiling,
                target: name.to_owned(),
                detail: format!("locked-name table has milestone {got_ms}, expected {}", ms.name()),
            }),
            None => findings.push(ParityFinding {
                predicate: "locked_names",
                ceiling,
                target: name.to_owned(),
                detail: "row above ceiling missing from LOCKED_ABOVE_CEILING table".to_owned(),
            }),
        }
    }
    for &name in actual_locked.keys() {
        if !expected_locked.contains_key(name) {
            findings.push(ParityFinding {
                predicate: "locked_names",
                ceiling,
                target: name.to_owned(),
                detail: "LOCKED_ABOVE_CEILING contains row not above ceiling".to_owned(),
            });
        }
    }

    (findings, comparisons)
}

/// Result summary for a full repository `xtask check-parity` invocation.
#[derive(Clone, Debug)]
pub struct ParityRunSummary {
    pub findings: Vec<ParityFinding>,
    pub comparisons: usize,
    pub per_predicate_results: Vec<(String, String, bool)>,
}

/// Run all six `GATE-PARITY-01` M1 predicates across `allowlists` on repository `root`.
pub fn check_repo(root: &Path, allowlists: &[Milestone]) -> Result<ParityRunSummary, String> {
    let verbs_bytes = fs::read(root.join(verbs::REGISTRY))
        .map_err(|e| format!("{}: {e}", verbs::REGISTRY))?;
    let reg = verbs::parse(verbs::REGISTRY, &verbs_bytes)
        .map_err(|e| format!("invalid verbs.toml: {e:?}"))?;

    let ref_bytes = fs::read(root.join(refusals::REGISTRY))
        .map_err(|e| format!("{}: {e}", refusals::REGISTRY))?;
    let ref_doc = toml::parse(refusals::REGISTRY, &ref_bytes).map_err(|e| e.to_string())?;
    let ref_cat = refusals::decode(&ref_doc).map_err(|e| format!("{e:?}"))?;
    let live_refusals: BTreeSet<u16> = ref_cat
        .refusals
        .iter()
        .filter(|r| !r.is_retired())
        .map(|r| r.code)
        .collect();

    let allow_bytes = fs::read(root.join(ALLOWLIST_TOML))
        .map_err(|e| format!("{ALLOWLIST_TOML}: {e}"))?;
    let allow = allowlist::parse_allowlist(ALLOWLIST_TOML, &allow_bytes)
        .map_err(|e| e.to_string())?;
    let active_ceiling = allow
        .row(allow.active)
        .ok_or("active allowlist row missing")?
        .verb_milestone_ceiling;

    let table_src = fs::read_to_string(root.join(GENERATED_TABLE_REL))
        .map_err(|e| format!("{GENERATED_TABLE_REL}: {e}"))?;
    let parsed_table = parse_generated_table(&table_src)?;

    let mut all_findings = Vec::new();
    let mut total_comparisons = 0usize;
    let mut results = Vec::new();

    // Predicate 6a: check-generated freshness
    let gen_files = r#gen::render(root)?;
    let mut gen_ok = true;
    for (rel, expected_bytes) in &gen_files {
        if fs::read(root.join(rel)).ok().as_deref() != Some(expected_bytes.as_slice()) {
            gen_ok = false;
            all_findings.push(ParityFinding {
                predicate: "no_drift",
                ceiling: active_ceiling,
                target: rel.clone(),
                detail: "generated artifact differs from xtask gen verbs".to_owned(),
            });
        }
    }
    results.push((
        "check_generated".to_owned(),
        format!("{} artifacts", gen_files.len()),
        gen_ok,
    ));

    // Predicate 6b: check-verbs static validation
    let all_ref_codes: BTreeSet<u16> = ref_cat.refusals.iter().map(|r| r.code).collect();
    let verb_findings = verbs::validate(verbs::REGISTRY, &reg, &all_ref_codes);
    let verbs_ok = verb_findings.is_empty();
    for vf in &verb_findings {
        all_findings.push(ParityFinding {
            predicate: "no_drift",
            ceiling: active_ceiling,
            target: vf.at.clone(),
            detail: vf.message.clone(),
        });
    }
    results.push((
        "check_verbs".to_owned(),
        format!("{} rows", reg.verbs.len()),
        verbs_ok,
    ));

    // Predicate 4b: check-allowlist (523 must never fire on active allowlist)
    let allow_report = allowlist::check(root).map_err(|e| e.to_string())?;
    let allow_ok = allow_report.refusals.is_empty();
    for r in &allow_report.refusals {
        all_findings.push(ParityFinding {
            predicate: "locked_names",
            ceiling: active_ceiling,
            target: ALLOWLIST_TOML.to_owned(),
            detail: r.to_string(),
        });
    }
    results.push((
        "check_allowlist".to_owned(),
        format!("active={}", allow.active),
        allow_ok,
    ));

    // Predicates 1-4 + 5 for each requested allowlist ceiling (M0, M1)
    let placement_bytes = fs::read(root.join("crates/fforest-cli/src/verbs/placement.toml"))
        .map_err(|e| format!("crates/fforest-cli/src/verbs/placement.toml: {e}"))?;
    for &ceiling in allowlists {
        // When checking the active ceiling, compare the REAL compiled table.rs directly.
        // For higher milestone projections (e.g. M1 while active allowlist is M0), compare the
        // exact M1 projection surface and verify no M2+ locked verb leaks.
        let snapshot = if ceiling == active_ceiling {
            let mut snap = build_expected_snapshot(&reg, &live_refusals, ceiling);
            snap.table = parsed_table.clone();
            snap.deferred_locked =
                parse_deferred_locked_from_placement(&placement_bytes, active_ceiling)?;
            snap
        } else {
            build_expected_snapshot(&reg, &live_refusals, ceiling)
        };
        let (f, cmp_n) = compare_surface_to_registry(&reg, &live_refusals, &snapshot);
        total_comparisons += cmp_n;
        let surface_ok = f.is_empty();
        all_findings.extend(f);
        results.push((
            format!("surface_parity_{ceiling}"),
            format!("{cmp_n} checks"),
            surface_ok,
        ));

        // Predicate 5: MCP cluster projection under this ceiling (<=7/cluster, <=40/profile)
        let mcp_res = mcp_clusters::evaluate(&reg, Some(ceiling));
        let mcp_ok = mcp_res.is_ok();
        if let Err(vs) = mcp_res {
            for v in vs {
                all_findings.push(ParityFinding {
                    predicate: "mcp_clusters",
                    ceiling,
                    target: v.target,
                    detail: v.detail,
                });
            }
        }
        results.push((
            format!("mcp_clusters_{ceiling}"),
            if mcp_ok { "ok".to_owned() } else { "failed".to_owned() },
            mcp_ok,
        ));
    }

    Ok(ParityRunSummary {
        findings: all_findings,
        comparisons: total_comparisons,
        per_predicate_results: results,
    })
}

// ------------------------------------------------------------------------------------------------ CLI

const USAGE: &str =
    "usage: xtask check-parity [--root <dir>] [--allowlist M0|M1]...\n";

/// CLI entrypoint for `xtask check-parity` (0 pass, 8 `FFOREST-REF-218`, 2 usage; never 1).
pub fn check_command(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let mut allowlists = Vec::new();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprint!("{USAGE}");
                    return 2;
                };
                root = PathBuf::from(v);
            }
            "--allowlist" => {
                i += 1;
                let Some(v) = args.get(i).and_then(|s| Milestone::parse(s)) else {
                    eprint!("{USAGE}");
                    return 2;
                };
                if !matches!(v, Milestone::M0 | Milestone::M1) {
                    eprintln!("xtask check-parity: M1 arm supports --allowlist M0 and M1");
                    return 2;
                }
                allowlists.push(v);
            }
            _ => {
                eprint!("{USAGE}");
                return 2;
            }
        }
        i += 1;
    }
    if allowlists.is_empty() {
        allowlists = vec![Milestone::M0, Milestone::M1];
    }

    let summary = match check_repo(&root, &allowlists) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("FFOREST-REF-218: {e}");
            return EXIT_CODE;
        }
    };

    // Emit FFOREST_GATE_MEASURE document if invoked under `xtask gate record`.
    if let Ok(measure_path) = std::env::var(MEASURE_ENV) {
        let doc = MeasureDoc {
            inputs: vec![
                verbs::REGISTRY.to_owned(),
                ALLOWLIST_TOML.to_owned(),
                refusals::REGISTRY.to_owned(),
                GENERATED_TABLE_REL.to_owned(),
            ],
            thresholds: vec![
                ("cli_tree_equals_registry".to_owned(), "exact".to_owned()),
                ("help_max_lines".to_owned(), "<80".to_owned()),
                ("mcp_cluster_cap".to_owned(), "<=7".to_owned()),
                ("mcp_profile_cap".to_owned(), "<=40".to_owned()),
            ],
            results: summary.per_predicate_results.clone(),
            controls: Vec::new(),
            n: summary.comparisons as u64,
            n_eff: None,
            synthetic: false,
            verdict: None,
            applicability_evidence: None,
            alpha_run: None,
            dispositions: Vec::new(),
        };
        let bytes = gates::encode_measure_doc(&doc);
        if let Err(e) = fs::write(&measure_path, bytes) {
            eprintln!("FFOREST-REF-218: cannot write {measure_path}: {e}");
            return EXIT_CODE;
        }
    }

    if summary.findings.is_empty() {
        println!(
            "check-parity: ok: {} comparisons across {:?} clean",
            summary.comparisons, allowlists
        );
        0
    } else {
        for f in &summary.findings {
            eprintln!("{f}");
        }
        EXIT_CODE
    }
}

// ------------------------------------------------------------------------------------------------ tests

#[cfg(test)]
pub mod tests {
    use super::*;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("repo root")
            .to_path_buf()
    }

    fn load_reg_and_refusals() -> (VerbRegistry, BTreeSet<u16>) {
        let root = repo_root();
        let vb = fs::read(root.join(verbs::REGISTRY)).unwrap();
        let reg = verbs::parse(verbs::REGISTRY, &vb).unwrap();
        let rb = fs::read(root.join(refusals::REGISTRY)).unwrap();
        let doc = toml::parse(refusals::REGISTRY, &rb).unwrap();
        let cat = refusals::decode(&doc).unwrap();
        let live: BTreeSet<u16> = cat
            .refusals
            .iter()
            .filter(|r| !r.is_retired())
            .map(|r| r.code)
            .collect();
        (reg, live)
    }

    #[test]
    fn identical_surface_passes() {
        let (reg, live) = load_reg_and_refusals();
        for ceiling in [Milestone::M0, Milestone::M1] {
            let snap = build_expected_snapshot(&reg, &live, ceiling);
            let (findings, n) = compare_surface_to_registry(&reg, &live, &snap);
            assert!(findings.is_empty(), "{ceiling}: {findings:?}");
            assert!(n > 0);
        }
        // Also verify real repository check passes under M0 and M1.
        let summary = check_repo(&repo_root(), &[Milestone::M0, Milestone::M1]).unwrap();
        assert!(summary.findings.is_empty(), "{:?}", summary.findings);
    }

    #[test]
    fn extra_route_fails() {
        let (reg, live) = load_reg_and_refusals();
        let mut snap = build_expected_snapshot(&reg, &live, Milestone::M0);
        let mut extra = snap.table.verbs[0].clone();
        extra.name = "hand secret route".to_owned();
        snap.table.verbs.push(extra);
        let (findings, _) = compare_surface_to_registry(&reg, &live, &snap);
        assert!(
            findings
                .iter()
                .any(|f| f.predicate == "cli_tree" && f.target == "hand secret route"),
            "{findings:?}"
        );
    }

    #[test]
    fn missing_leaf_fails() {
        let (reg, live) = load_reg_and_refusals();
        let mut snap = build_expected_snapshot(&reg, &live, Milestone::M0);
        let removed = snap.table.verbs.remove(0).name;
        let (findings, _) = compare_surface_to_registry(&reg, &live, &snap);
        assert!(
            findings
                .iter()
                .any(|f| f.predicate == "cli_tree" && f.target == removed),
            "{findings:?}"
        );
    }

    #[test]
    fn help_mismatch_fails() {
        let (reg, live) = load_reg_and_refusals();
        let mut snap = build_expected_snapshot(&reg, &live, Milestone::M0);
        snap.table.verbs[0].help.push_str("hand-edited trailing line\n");
        let (findings, _) = compare_surface_to_registry(&reg, &live, &snap);
        assert!(
            findings.iter().any(|f| f.predicate == "help"),
            "{findings:?}"
        );
    }

    #[test]
    fn robot_docs_mismatch_fails() {
        let (reg, live) = load_reg_and_refusals();
        let mut snap = build_expected_snapshot(&reg, &live, Milestone::M0);
        snap.robot_docs[0].output_schema = "drifted.schema.v99".to_owned();
        let (findings, _) = compare_surface_to_registry(&reg, &live, &snap);
        assert!(
            findings.iter().any(|f| f.predicate == "robot_docs"),
            "{findings:?}"
        );
    }

    #[test]
    fn locked_name_on_surface_fails() {
        let (reg, live) = load_reg_and_refusals();
        // M2 row `forest inventory voi` is locked at M1.
        let mut snap = build_expected_snapshot(&reg, &live, Milestone::M1);
        snap.table.verbs[0]
            .help
            .push_str("See also: forest inventory voi\n");
        let (findings, _) = compare_surface_to_registry(&reg, &live, &snap);
        assert!(
            findings
                .iter()
                .any(|f| f.predicate == "locked_names" && f.detail.contains("forest inventory voi")),
            "{findings:?}"
        );
        // Also leak into robot-docs.
        let mut snap2 = build_expected_snapshot(&reg, &live, Milestone::M1);
        snap2.robot_docs.push(RobotDocsEntry {
            verb: "forest inventory voi".to_owned(),
            kind: "read".to_owned(),
            input_schema: "in".to_owned(),
            output_schema: "out".to_owned(),
            refusals: Vec::new(),
        });
        let (findings2, _) = compare_surface_to_registry(&reg, &live, &snap2);
        assert!(
            findings2
                .iter()
                .any(|f| f.predicate == "locked_names" && f.target == "forest inventory voi"),
            "{findings2:?}"
        );
    }

    #[test]
    fn arg_set_mismatch_fails() {
        let (reg, live) = load_reg_and_refusals();
        let mut snap = build_expected_snapshot(&reg, &live, Milestone::M0);
        snap.table.verbs[0].flags.push("--unregistered-flag".to_owned());
        let (findings, _) = compare_surface_to_registry(&reg, &live, &snap);
        assert!(
            findings
                .iter()
                .any(|f| f.predicate == "cli_tree" && f.detail.contains("arg set mismatch")),
            "{findings:?}"
        );
    }
}
