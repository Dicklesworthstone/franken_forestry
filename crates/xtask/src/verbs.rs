//! FMT-VERBS-1 (§29.4): the frozen wire schema of `registries/verbs.toml`, one `[[verb]]` row per CLI leaf, and
//! `xtask check-verbs --static` (BD-018; BD-300 extends the same command with the full WP-09 validation).
//!
//! BD-018 stages the seven M0 substrate rows of §30.10/§31.9 with the B3D-WP-00-20 values (as amended by
//! B3D-FINAL-01): substrate status, drift, drift record, lift list, lift verify, scope status and crate contract.
//! `check-verbs --static` decodes every row (a malformed row or field is FFOREST-REF-218 DigestMismatch, TOML outside
//! the §30.6 subset 527, both exit 8), checks the enumerated values, refusal codes against `registries/refusals.toml`,
//! exits against spine §S10, the name grammar, the §29.9 MCP profiles and the §29.4 MCP packing of the substrate
//! rows, requires the seven staged rows, and runs the probes that tie a row's `refusals` to the check behind it:
//! check-lifts 519 (`substrate lift verify`), check-allowlist 523 (the build-time refusal behind `substrate scope
//! status`) and check-contracts 525 (`substrate crate contract`). `--drift-record`/`--drift-probe` verify a
//! FMT-DRIFT-1 record (the `substrate drift record` output, [`crate::drift`]).
//!
//! The verb arm of `xtask check-contracts` lives here too ([`VerbNames`]): in a CONTRACT.md code span starting with
//! `fforest `, the words before the first token starting with `-`, `<` or `[` must be a row's name or alias.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::allowlist::{self, AllowFile, ClosureId, CrateDir, Inventory, Package};
use crate::contracts::{self, Citation, CitationSource};
use crate::drift;
use crate::gates::Milestone;
use crate::lifts::{self, LiftFile, LiftRegistry, LiftRow};
use crate::pins::{Check, Git};
use crate::refusals;
use crate::sha256;
use crate::stack::{self, FoundationRow, GitPin, Pin, Posture, Retrieval, StackLock};
use crate::toml::{self, Document, Table, Value};

pub const REGISTRY: &str = allowlist::VERBS_TOML;
pub const SCHEMA_GOLDEN: &str = "crates/xtask/tests/fixtures/verbs/schema_golden.toml";
/// FFOREST-REF-218 DigestMismatch: a malformed row (B3D-WP-09-07).
pub const MALFORMED: u16 = 218;
pub const EXIT_CODE: u8 = 8;
/// §29.4: an MCP bucket holds at most seven tools.
pub const MCP_BUCKET: usize = 7;

/// The comment block above the canonical rows of `registries/verbs.toml`.
pub const HEADER: &str = "\
# FMT-VERBS-1 (§29.4): one [[verb]] row per CLI leaf. Robot-docs, help, MCP tools and the dispatcher are generated
# from these rows (GATE-PARITY-01). BD-018 froze the schema and staged the seven M0 substrate rows (B3D-WP-00-20,
# B3D-FINAL-01); `xtask check-verbs --static` checks them. Rows are sorted by name in the §30.6 TOML subset;
# mappings are subtables ([verb.id_discovery], [verb.mcp], [verb.mcp.excluded]), never inline tables (527).
";

macro_rules! wire_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $spelling:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn name(self) -> &'static str {
                match self { $($name::$variant => $spelling),+ }
            }

            pub fn parse(s: &str) -> Option<$name> {
                Self::ALL.iter().copied().find(|v| v.name() == s)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}

wire_enum!(
    /// `kind` (§29.4; `commit` is an irreversible ledger write that is not an effect).
    Kind { Read = "read", Explain = "explain", Plan = "plan", Prepare = "prepare", Execute = "execute",
        Commit = "commit", Admin = "admin" }
);
wire_enum!(
    /// `worlds` members.
    World { Sim = "sim", Replay = "replay", Shadow = "shadow", Real = "real" }
);
wire_enum!(
    /// `latency_class`.
    Latency { FastSync = "fast_sync", BoundedSync = "bounded_sync", AsyncJob = "async_job" }
);
wire_enum!(
    /// `dry_run`.
    DryRun { Required = "required", Available = "available", NotApplicable = "n/a" }
);

/// The 24 clusters (§29.4).
pub const CLUSTERS: [&str; 24] = [
    "world",
    "effect",
    "plan",
    "decision",
    "gym",
    "claim",
    "units",
    "forecast",
    "ledger",
    "data",
    "landbase",
    "forest",
    "schedule",
    "woodflow",
    "mill",
    "market",
    "value",
    "risk",
    "carbon",
    "obligations",
    "field",
    "acct",
    "job",
    "substrate",
];
/// The 7 root words; a root row's cluster is its own first word (B3D-WP-09-06).
pub const ROOTS: [&str; 7] = [
    "triage",
    "next",
    "capabilities",
    "doctor",
    "explain",
    "robot-docs",
    "brief",
];
/// The six §29.9 MCP profiles (B3D-FINAL2-01).
pub const PROFILES: [&str; 6] = ["core", "ops", "land", "gym", "finance", "steward"];
/// Spine §S10 exits (1 is never used).
pub const EXITS: [u8; 9] = [0, 2, 3, 4, 5, 6, 7, 8, 9];
/// The seven staged substrate rows (B3D-WP-00-20), sorted.
pub const STAGED: [&str; 7] = [
    "substrate crate contract",
    "substrate drift",
    "substrate drift record",
    "substrate lift list",
    "substrate lift verify",
    "substrate scope status",
    "substrate status",
];
/// `substrate drift record`'s `[verb.mcp.excluded]` reason (B3D-FINAL-01).
pub const DRIFT_RECORD_EXCLUDED: &str = "writes the quarterly drift record through xtask in the checkout (B3D-LEAD-21c); not an agent tool";

/// Every allowed `cluster` value: the 24 clusters and the 7 roots.
pub fn cluster_set() -> BTreeSet<&'static str> {
    CLUSTERS.iter().chain(ROOTS.iter()).copied().collect()
}

// ------------------------------------------------------------------------------------------------ rows

/// `[[verb.arg]]`: one verb-specific argument; `name` is a flag (`--x`) or a positional `<x>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arg {
    pub name: String,
    /// The §12.4 id type it takes (B3D-WP-09-05).
    pub id_kind: Option<String>,
    pub grant_flag: bool,
}

/// `[[verb.dangerous]]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dangerous {
    pub cmd: String,
    pub safe: String,
}

/// `[verb.mcp]` or `[verb.mcp.excluded]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mcp {
    Tool { profile: String, cluster: String },
    Excluded { reason: String },
}

/// One FMT-VERBS-1 `[[verb]]` row, fields in §29.4 order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verb {
    pub name: String,
    pub aliases: Vec<String>,
    pub cluster: String,
    /// RoleIds that may run it; absent or empty: any principal (B3D-WP-09-26).
    pub runs_as: Option<Vec<String>>,
    pub milestone: Milestone,
    pub kind: Kind,
    pub action_class: String,
    pub worlds: Vec<World>,
    pub caveats: Vec<String>,
    pub input_schema: String,
    pub output_schema: String,
    pub latency_class: Latency,
    pub default_timeout_s: u32,
    pub pagination_supported: bool,
    pub batch_stdin_supported: bool,
    pub refusals: Vec<String>,
    pub exits: Vec<u8>,
    pub idempotency: String,
    pub dry_run: DryRun,
    pub confirm_digest_required: bool,
    pub examples: Vec<String>,
    pub mistakes: Vec<String>,
    pub dont: Vec<String>,
    pub next_action: String,
    /// `[verb.id_discovery]`: required id → the command listing candidates.
    pub id_discovery: Vec<(String, String)>,
    pub mcp: Mcp,
    pub args: Vec<Arg>,
    pub dangerous: Vec<Dangerous>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VerbRegistry {
    pub verbs: Vec<Verb>,
}

/// The scalar and array keys of a row, in §29.4 order (`runs_as` optional).
pub const FIELDS: [&str; 24] = [
    "name",
    "aliases",
    "cluster",
    "runs_as",
    "milestone",
    "kind",
    "action_class",
    "worlds",
    "caveats",
    "input_schema",
    "output_schema",
    "latency_class",
    "default_timeout_s",
    "pagination_supported",
    "batch_stdin_supported",
    "refusals",
    "exits",
    "idempotency",
    "dry_run",
    "confirm_digest_required",
    "examples",
    "mistakes",
    "dont",
    "next_action",
];
/// The subtable keys of a row (`mcp` required, the others optional).
pub const SUBTABLES: [&str; 4] = ["id_discovery", "mcp", "arg", "dangerous"];

// ------------------------------------------------------------------------------------------------ findings

/// A refusal of check-verbs: `at` names the file and row, `message` the field and rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub code: u16,
    pub at: String,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self.code {
            218 => "DigestMismatch",
            519 => "LiftDrift",
            523 => "NotOnAllowlist",
            525 => "ContractIncomplete",
            527 => "RegistryOutsideSubset",
            _ => "Refused",
        };
        write!(
            f,
            "FFOREST-REF-{} {name}: {}: {}",
            self.code, self.at, self.message
        )
    }
}

fn malformed(at: impl Into<String>, message: impl Into<String>) -> Finding {
    Finding {
        code: MALFORMED,
        at: at.into(),
        message: message.into(),
    }
}

// ------------------------------------------------------------------------------------------------ decoding

fn get_str(t: &Table, k: &str) -> Result<String, String> {
    match t.get(k) {
        Some(Value::Str(s)) => Ok(s.clone()),
        Some(_) => Err(format!("`{k}` is not a string")),
        None => Err(format!("missing required field `{k}`")),
    }
}

fn get_bool(t: &Table, k: &str) -> Result<bool, String> {
    match t.get(k) {
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("`{k}` is not a boolean")),
        None => Err(format!("missing required field `{k}`")),
    }
}

fn str_list(v: &Value, k: &str) -> Result<Vec<String>, String> {
    let Value::Array(items) = v else {
        return Err(format!("`{k}` is not an array of strings"));
    };
    items
        .iter()
        .map(|i| match i {
            Value::Str(s) => Ok(s.clone()),
            _ => Err(format!("`{k}` holds a non-string")),
        })
        .collect()
}

fn get_strs(t: &Table, k: &str) -> Result<Vec<String>, String> {
    match t.get(k) {
        Some(v) => str_list(v, k),
        None => Err(format!("missing required field `{k}`")),
    }
}

fn enum_list<E>(
    t: &Table,
    k: &str,
    parse: fn(&str) -> Option<E>,
    allowed: &str,
) -> Result<Vec<E>, String> {
    get_strs(t, k)?
        .iter()
        .map(|s| parse(s).ok_or_else(|| format!("`{k}` value {s:?} is not one of {allowed}")))
        .collect()
}

fn one_enum<E>(
    t: &Table,
    k: &str,
    parse: fn(&str) -> Option<E>,
    allowed: &str,
) -> Result<E, String> {
    let s = get_str(t, k)?;
    parse(&s).ok_or_else(|| format!("`{k}` {s:?} is not one of {allowed}"))
}

fn allowed<E: Copy + fmt::Display>(all: &[E]) -> String {
    all.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" | ")
}

fn sub_table<'a>(t: &'a Table, k: &str) -> Result<Option<&'a Table>, String> {
    match t.get(k) {
        None => Ok(None),
        Some(Value::Table(s)) => Ok(Some(s)),
        Some(_) => Err(format!("`{k}` must be a subtable ([verb.{k}])")),
    }
}

fn only_keys(t: &Table, keys: &[&str], what: &str) -> Result<(), String> {
    for (k, _) in &t.entries {
        if !keys.contains(&k.as_str()) {
            return Err(format!("unknown field `{k}` in {what}"));
        }
    }
    Ok(())
}

fn decode_mcp(t: &Table) -> Result<Mcp, String> {
    let Some(m) = sub_table(t, "mcp")? else {
        return Err("missing required field `mcp` ([verb.mcp] or [verb.mcp.excluded])".to_owned());
    };
    if let Some(ex) = sub_table(m, "excluded")? {
        if m.entries.len() != 1 {
            return Err(
                "[verb.mcp] carries `excluded` beside other keys (one or the other)".to_owned(),
            );
        }
        only_keys(ex, &["reason"], "[verb.mcp.excluded]")?;
        return Ok(Mcp::Excluded {
            reason: get_str(ex, "reason").map_err(|e| format!("[verb.mcp.excluded] {e}"))?,
        });
    }
    only_keys(m, &["profile", "cluster"], "[verb.mcp]")?;
    Ok(Mcp::Tool {
        profile: get_str(m, "profile").map_err(|e| format!("[verb.mcp] {e}"))?,
        cluster: get_str(m, "cluster").map_err(|e| format!("[verb.mcp] {e}"))?,
    })
}

fn tables<'a>(t: &'a Table, k: &str) -> Result<Vec<&'a Table>, String> {
    match t.get(k) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|i| match i {
                Value::Table(s) => Ok(s),
                _ => Err(format!("`{k}` must be an array of tables ([[verb.{k}]])")),
            })
            .collect(),
        Some(_) => Err(format!("`{k}` must be an array of tables ([[verb.{k}]])")),
    }
}

fn decode_verb(t: &Table) -> Result<Verb, String> {
    for (k, _) in &t.entries {
        if !FIELDS.contains(&k.as_str()) && !SUBTABLES.contains(&k.as_str()) {
            return Err(format!("unknown field `{k}`"));
        }
    }
    let milestone_s = get_str(t, "milestone")?;
    let milestone = Milestone::parse(&milestone_s).ok_or_else(|| {
        format!("`milestone` {milestone_s:?} is not one of M0 | M1 | M2 | M3 | M4")
    })?;
    let default_timeout_s = match t.get("default_timeout_s") {
        Some(Value::Int(n)) => {
            u32::try_from(*n).map_err(|_| format!("`default_timeout_s` {n} is not a u32"))?
        }
        Some(_) => return Err("`default_timeout_s` is not an integer".to_owned()),
        None => return Err("missing required field `default_timeout_s`".to_owned()),
    };
    let exits = match t.get("exits") {
        Some(Value::Array(items)) => items
            .iter()
            .map(|i| match i {
                Value::Int(n) => u8::try_from(*n)
                    .map_err(|_| format!("`exits` value {n} is not a spine §S10 exit")),
                _ => Err("`exits` holds a non-integer".to_owned()),
            })
            .collect::<Result<Vec<u8>, String>>()?,
        Some(_) => return Err("`exits` is not an array of integers".to_owned()),
        None => return Err("missing required field `exits`".to_owned()),
    };
    let id_discovery = match sub_table(t, "id_discovery")? {
        None => Vec::new(),
        Some(d) => d
            .entries
            .iter()
            .map(|(k, v)| match v {
                Value::Str(s) => Ok((k.clone(), s.clone())),
                _ => Err(format!("[verb.id_discovery] `{k}` is not a command string")),
            })
            .collect::<Result<_, String>>()?,
    };
    let mut args = Vec::new();
    for a in tables(t, "arg")? {
        only_keys(a, &["name", "id_kind", "grant_flag"], "[[verb.arg]]")?;
        let id_kind = match a.get("id_kind") {
            None => None,
            Some(Value::Str(s)) => Some(s.clone()),
            Some(_) => return Err("[[verb.arg]] `id_kind` is not a string".to_owned()),
        };
        args.push(Arg {
            name: get_str(a, "name").map_err(|e| format!("[[verb.arg]] {e}"))?,
            id_kind,
            grant_flag: get_bool(a, "grant_flag").map_err(|e| format!("[[verb.arg]] {e}"))?,
        });
    }
    let mut dangerous = Vec::new();
    for d in tables(t, "dangerous")? {
        only_keys(d, &["cmd", "safe"], "[[verb.dangerous]]")?;
        dangerous.push(Dangerous {
            cmd: get_str(d, "cmd").map_err(|e| format!("[[verb.dangerous]] {e}"))?,
            safe: get_str(d, "safe").map_err(|e| format!("[[verb.dangerous]] {e}"))?,
        });
    }
    let runs_as = match t.get("runs_as") {
        None => None,
        Some(v) => Some(str_list(v, "runs_as")?),
    };
    Ok(Verb {
        name: get_str(t, "name")?,
        aliases: get_strs(t, "aliases")?,
        cluster: get_str(t, "cluster")?,
        runs_as,
        milestone,
        kind: one_enum(t, "kind", Kind::parse, &allowed(Kind::ALL))?,
        action_class: get_str(t, "action_class")?,
        worlds: enum_list(t, "worlds", World::parse, &allowed(World::ALL))?,
        caveats: get_strs(t, "caveats")?,
        input_schema: get_str(t, "input_schema")?,
        output_schema: get_str(t, "output_schema")?,
        latency_class: one_enum(t, "latency_class", Latency::parse, &allowed(Latency::ALL))?,
        default_timeout_s,
        pagination_supported: get_bool(t, "pagination_supported")?,
        batch_stdin_supported: get_bool(t, "batch_stdin_supported")?,
        refusals: get_strs(t, "refusals")?,
        exits,
        idempotency: get_str(t, "idempotency")?,
        dry_run: one_enum(t, "dry_run", DryRun::parse, &allowed(DryRun::ALL))?,
        confirm_digest_required: get_bool(t, "confirm_digest_required")?,
        examples: get_strs(t, "examples")?,
        mistakes: get_strs(t, "mistakes")?,
        dont: get_strs(t, "dont")?,
        next_action: get_str(t, "next_action")?,
        id_discovery,
        mcp: decode_mcp(t)?,
        args,
        dangerous,
    })
}

/// Decode an FMT-VERBS-1 document; each malformed row or field is one 218 finding naming the row and field.
pub fn decode(file: &str, doc: &Document) -> Result<VerbRegistry, Vec<Finding>> {
    let mut findings = Vec::new();
    let mut verbs = Vec::new();
    for (key, v) in &doc.root.entries {
        let Value::Array(items) = v else {
            findings.push(malformed(
                file,
                format!("top-level `{key}` is not FMT-VERBS-1 (only [[verb]] rows)"),
            ));
            continue;
        };
        if key != "verb" {
            findings.push(malformed(
                file,
                format!("top-level `{key}` is not FMT-VERBS-1 (only [[verb]] rows)"),
            ));
            continue;
        }
        for (i, item) in items.iter().enumerate() {
            let Value::Table(t) = item else {
                findings.push(malformed(file, "`verb` must be an array of tables"));
                continue;
            };
            let at = match t.get("name") {
                Some(Value::Str(n)) => format!("{file} verb `{n}`"),
                _ => format!("{file} [[verb]] #{}", i + 1),
            };
            match decode_verb(t) {
                Ok(verb) => verbs.push(verb),
                Err(m) => findings.push(malformed(at, m)),
            }
        }
    }
    if findings.is_empty() {
        Ok(VerbRegistry { verbs })
    } else {
        Err(findings)
    }
}

/// Parse and decode registry bytes (527 outside the §30.6 subset, else [`decode`]).
pub fn parse(file: &str, bytes: &[u8]) -> Result<VerbRegistry, Vec<Finding>> {
    let doc = toml::parse(file, bytes).map_err(|v| {
        vec![Finding {
            code: toml::REFUSAL_CODE,
            at: file.to_owned(),
            message: v.to_string(),
        }]
    })?;
    decode(file, &doc)
}

// ------------------------------------------------------------------------------------------------ encoding

fn s(v: &str) -> Value {
    Value::Str(v.to_owned())
}

fn ss(v: &[String]) -> Value {
    Value::Array(v.iter().map(|x| s(x)).collect())
}

fn verb_table(v: &Verb) -> Table {
    let mut e: Vec<(String, Value)> = Vec::new();
    let mut put = |k: &str, val: Value| e.push((k.to_owned(), val));
    put("name", s(&v.name));
    put("aliases", ss(&v.aliases));
    put("cluster", s(&v.cluster));
    if let Some(r) = &v.runs_as {
        put("runs_as", ss(r));
    }
    put("milestone", s(v.milestone.name()));
    put("kind", s(v.kind.name()));
    put("action_class", s(&v.action_class));
    put(
        "worlds",
        Value::Array(v.worlds.iter().map(|w| s(w.name())).collect()),
    );
    put("caveats", ss(&v.caveats));
    put("input_schema", s(&v.input_schema));
    put("output_schema", s(&v.output_schema));
    put("latency_class", s(v.latency_class.name()));
    put(
        "default_timeout_s",
        Value::Int(i64::from(v.default_timeout_s)),
    );
    put("pagination_supported", Value::Bool(v.pagination_supported));
    put(
        "batch_stdin_supported",
        Value::Bool(v.batch_stdin_supported),
    );
    put("refusals", ss(&v.refusals));
    put(
        "exits",
        Value::Array(v.exits.iter().map(|x| Value::Int(i64::from(*x))).collect()),
    );
    put("idempotency", s(&v.idempotency));
    put("dry_run", s(v.dry_run.name()));
    put(
        "confirm_digest_required",
        Value::Bool(v.confirm_digest_required),
    );
    put("examples", ss(&v.examples));
    put("mistakes", ss(&v.mistakes));
    put("dont", ss(&v.dont));
    put("next_action", s(&v.next_action));
    if !v.id_discovery.is_empty() {
        put(
            "id_discovery",
            Value::Table(Table {
                entries: v
                    .id_discovery
                    .iter()
                    .map(|(k, c)| (k.clone(), s(c)))
                    .collect(),
            }),
        );
    }
    let mcp = match &v.mcp {
        Mcp::Tool { profile, cluster } => Table {
            entries: vec![
                ("profile".to_owned(), s(profile)),
                ("cluster".to_owned(), s(cluster)),
            ],
        },
        Mcp::Excluded { reason } => Table {
            entries: vec![(
                "excluded".to_owned(),
                Value::Table(Table {
                    entries: vec![("reason".to_owned(), s(reason))],
                }),
            )],
        },
    };
    put("mcp", Value::Table(mcp));
    if !v.args.is_empty() {
        put(
            "arg",
            Value::Array(
                v.args
                    .iter()
                    .map(|a| {
                        let mut t = vec![("name".to_owned(), s(&a.name))];
                        if let Some(k) = &a.id_kind {
                            t.push(("id_kind".to_owned(), s(k)));
                        }
                        t.push(("grant_flag".to_owned(), Value::Bool(a.grant_flag)));
                        Value::Table(Table { entries: t })
                    })
                    .collect(),
            ),
        );
    }
    if !v.dangerous.is_empty() {
        put(
            "dangerous",
            Value::Array(
                v.dangerous
                    .iter()
                    .map(|d| {
                        Value::Table(Table {
                            entries: vec![
                                ("cmd".to_owned(), s(&d.cmd)),
                                ("safe".to_owned(), s(&d.safe)),
                            ],
                        })
                    })
                    .collect(),
            ),
        );
    }
    Table { entries: e }
}

/// The canonical document: rows sorted by name.
pub fn encode(reg: &VerbRegistry) -> Document {
    let mut rows: Vec<&Verb> = reg.verbs.iter().collect();
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    Document {
        root: Table {
            entries: vec![(
                "verb".to_owned(),
                Value::Array(
                    rows.into_iter()
                        .map(|v| Value::Table(verb_table(v)))
                        .collect(),
                ),
            )],
        },
    }
}

/// The canonical file bytes: [`HEADER`] then the canonical rows.
pub fn to_file(reg: &VerbRegistry) -> Vec<u8> {
    let mut out = HEADER.as_bytes().to_vec();
    out.extend(toml::to_canonical(&encode(reg)));
    out
}

/// Every name and alias (locked names are rows too, so they count).
pub fn names(registry: &VerbRegistry) -> BTreeSet<String> {
    registry
        .verbs
        .iter()
        .flat_map(|v| std::iter::once(v.name.clone()).chain(v.aliases.iter().cloned()))
        .collect()
}

// ------------------------------------------------------------------------------------------------ static rules

fn word_ok(w: &str) -> bool {
    let mut c = w.chars();
    c.next().is_some_and(|f| f.is_ascii_lowercase())
        && c.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '-')
}

fn arg_name_ok(n: &str) -> bool {
    if let Some(f) = n.strip_prefix("--") {
        return word_ok(f);
    }
    n.strip_prefix('<')
        .and_then(|x| x.strip_suffix('>'))
        .is_some_and(|x| {
            x.chars().next().is_some_and(|f| f.is_ascii_lowercase())
                && x.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
}

/// The §29.4 MCP packing of one cluster's bucket (non-admin rows not `[verb.mcp.excluded]`): at most seven rows keep
/// the cluster itself; a larger bucket is split by sub-noun, `kind` and blocks (BD-312), so no row keeps the unsplit
/// name. Returns the defect of each row against that.
pub fn packing_findings(file: &str, verbs: &[Verb], cluster: &str) -> Vec<Finding> {
    let bucket: Vec<&Verb> = verbs
        .iter()
        .filter(|v| {
            v.cluster == cluster && v.kind != Kind::Admin && matches!(v.mcp, Mcp::Tool { .. })
        })
        .collect();
    let mut out = Vec::new();
    for v in &bucket {
        let Mcp::Tool { cluster: got, .. } = &v.mcp else {
            continue;
        };
        if bucket.len() <= MCP_BUCKET && got != cluster {
            out.push(malformed(
                format!("{file} verb `{}`", v.name),
                format!(
                    "[verb.mcp] cluster is `{got}`; the §29.4 packing of the {} MCP `{cluster}` rows (≤ {MCP_BUCKET}) gives `{cluster}`",
                    bucket.len()
                ),
            ));
        } else if bucket.len() > MCP_BUCKET && got == cluster {
            out.push(malformed(
                format!("{file} verb `{}`", v.name),
                format!(
                    "[verb.mcp] cluster is `{cluster}`, but the MCP `{cluster}` bucket holds {} rows (> {MCP_BUCKET}): \
                     §29.4 splits it by sub-noun and kind (BD-312), so this row's cluster is stale",
                    bucket.len()
                ),
            ));
        }
    }
    out
}

/// The static rules over a decoded registry; `codes` are the refusal codes of `registries/refusals.toml`.
pub fn validate(file: &str, reg: &VerbRegistry, codes: &BTreeSet<u16>) -> Vec<Finding> {
    let mut out = Vec::new();
    let clusters = cluster_set();
    let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
    for v in &reg.verbs {
        let at = format!("{file} verb `{}`", v.name);
        let mut bad = |m: String| out.push(malformed(&at, m));
        for n in std::iter::once(&v.name).chain(&v.aliases) {
            if let Some(prev) = seen.insert(n, &v.name) {
                bad(format!("`{n}` is already the name or an alias of `{prev}`"));
            }
        }
        let words: Vec<&str> = v.name.split(' ').collect();
        if words.iter().any(|w| !word_ok(w)) {
            bad(format!(
                "`name` {:?}: words are lowercase [a-z][a-z0-9-]*, single-space separated",
                v.name
            ));
        }
        if !clusters.contains(v.cluster.as_str()) {
            bad(format!(
                "`cluster` `{}` is not one of the 24 clusters or the 7 root words (B3D-WP-09-06)",
                v.cluster
            ));
        } else if words[0] != v.cluster {
            bad(format!(
                "`name` must start with its cluster: `<cluster> <noun…> <action>` (a root row `<root> [<noun…>]`), \
                 cluster `{}`",
                v.cluster
            ));
        } else if CLUSTERS.contains(&v.cluster.as_str()) && words.len() < 2 {
            bad(format!(
                "`name` `{}` has no action: `<cluster> <noun…> <action>`",
                v.name
            ));
        }
        for r in &v.refusals {
            match refusals::parse_code(r) {
                Some(n) if codes.contains(&n) => {}
                Some(_) => bad(format!(
                    "`refusals` code `{r}` is not in {}",
                    refusals::REGISTRY
                )),
                None => bad(format!("`refusals` value {r:?} is not \"FFOREST-REF-nnn\"")),
            }
        }
        for x in &v.exits {
            if !EXITS.contains(x) {
                bad(format!(
                    "`exits` value {x} is not a spine §S10 exit {EXITS:?}"
                ));
            }
        }
        for a in &v.args {
            if !arg_name_ok(&a.name) {
                bad(format!(
                    "[[verb.arg]] `name` {:?} is not a flag `--x` or a positional `<x>`",
                    a.name
                ));
            }
        }
        match &v.mcp {
            Mcp::Tool { profile, cluster } => {
                if !PROFILES.contains(&profile.as_str()) {
                    bad(format!(
                        "[verb.mcp] profile `{profile}` is not a §29.9 profile ({})",
                        PROFILES.join(", ")
                    ));
                } else if v.cluster == "substrate" && profile != "core" {
                    bad(format!(
                        "[verb.mcp] profile `{profile}`: substrate rows project to `core` (B3D-FINAL-01)"
                    ));
                }
                if cluster.is_empty() {
                    bad("[verb.mcp] cluster is empty".to_owned());
                }
            }
            Mcp::Excluded { reason } => {
                if reason.is_empty() {
                    bad("[verb.mcp.excluded] reason is empty".to_owned());
                }
            }
        }
    }
    out.extend(packing_findings(file, &reg.verbs, "substrate"));
    let present: BTreeSet<&str> = reg.verbs.iter().map(|v| v.name.as_str()).collect();
    for name in STAGED {
        if !present.contains(name) {
            out.push(malformed(
                file,
                format!(
                    "staged row `{name}` is missing (one of the seven B3D-WP-00-20 substrate rows)"
                ),
            ));
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------ probes

/// One probe: the row whose `refusals` (or whose backing check) it ties, the check run on its planted fixture, and
/// the code it must produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProbeSpec {
    pub code: u16,
    pub row: &'static str,
    pub check: &'static str,
    pub fixture: &'static str,
}

pub const PROBES: [ProbeSpec; 3] = [
    ProbeSpec {
        code: 519,
        row: "substrate lift verify",
        check: "check-lifts",
        fixture: "a lift target with one changed byte",
    },
    ProbeSpec {
        code: 523,
        row: "substrate scope status",
        check: "check-allowlist",
        fixture: "a later milestone's crate planted in the workspace",
    },
    ProbeSpec {
        code: 525,
        row: "substrate crate contract",
        check: "check-contracts",
        fixture: "a contract missing one heading",
    },
];

/// What a probe saw: the code with the refusal line, or why it could not run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeResult {
    Observed(String),
    /// The check ran and did not produce the code (the row's `refusals` would be aspirational).
    Missing(String),
    /// The probe could not run (a tool or input is unavailable): exit 5.
    Unchecked(String),
}

fn scratch(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!(
        "fforest-verbs-probe-{tag}-{}-{nanos}",
        std::process::id()
    ))
}

const PROBE_ORIGIN: &str = "//! A probe origin file.\npub fn answer() -> u32 {\n    42\n}\n";
const PROBE_LICENSE: &str = "MIT License (probe)\n";
const PROBE_PATH: &str = "crates/fs-probe/src/lib.rs";
const PROBE_TARGET: &str = "probe-lift/src/lifted.rs";

fn write(p: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    fs::write(p, bytes).map_err(|e| format!("{}: {e}", p.display()))
}

fn git_out(git: &Git, dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = git
        .cmd()
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// 519: check-lifts on a planted lift whose target differs from the replayed origin by one byte (an Unverified pin
/// replayed from `--origin`, so no network and no golden).
pub fn probe_519(git: &Git) -> ProbeResult {
    probe_519_at(git, &scratch("519"))
}

fn probe_519_at(git: &Git, base: &Path) -> ProbeResult {
    // A worker may set TMPDIR inside its source export. Leaving origin/.git
    // behind makes the export look like it contains another live checkout.
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    if let Err(e) = builder.create(base) {
        return ProbeResult::Unchecked(format!(
            "check-lifts probe fixture: {}: {e}",
            base.display()
        ));
    }
    struct Fixture<'a>(&'a Path);
    impl Drop for Fixture<'_> {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.0);
        }
    }
    let _fixture = Fixture(base);
    let (origin, root) = (base.join("origin"), base.join("tree"));
    let setup = || -> Result<(Vec<u8>, Vec<u8>), String> {
        write(&origin.join(PROBE_PATH), PROBE_ORIGIN.as_bytes())?;
        write(&origin.join("LICENSE"), PROBE_LICENSE.as_bytes())?;
        git_out(
            git,
            &origin,
            &["init", "--quiet", "--object-format=sha1", "-b", "main"],
        )?;
        git_out(git, &origin, &["add", "-A"])?;
        git_out(git, &origin, &["commit", "--quiet", "-m", "probe origin"])?;
        let commit = git_out(git, &origin, &["rev-parse", "HEAD"])?;
        let tree = git_out(git, &origin, &["rev-parse", "HEAD^{tree}"])?;
        let blob = git_out(git, &origin, &["rev-parse", &format!("HEAD:{PROBE_PATH}")])?;
        let h = lifts::header(
            "frankensim",
            PROBE_PATH,
            &commit,
            &sha256::hex(PROBE_LICENSE.as_bytes()),
            "L-01",
            &[],
        );
        let mut patch = format!("--- a/{PROBE_PATH}\n+++ b/{PROBE_TARGET}\n@@ -1,1 +1,5 @@\n");
        for l in &h {
            patch.push_str(&format!("+{l}\n"));
        }
        patch.push_str(" //! A probe origin file.\n");
        let name = sha256::hex(patch.as_bytes());
        write(
            &root.join(lifts::PATCHES).join(format!("{name}.patch")),
            patch.as_bytes(),
        )?;
        let (_, mut bytes) = lifts::replay(PROBE_ORIGIN.as_bytes(), &[patch.into_bytes()], &[])?;
        let at = bytes.len() - 3;
        bytes[at] ^= 1;
        write(&root.join(PROBE_TARGET), &bytes)?;
        write(
            &root.join("probe-lift/Cargo.toml"),
            b"[package]\nname = \"probe-lift\"\n",
        )?;
        write(
            &root.join("probe-lift/CONTRACT.md"),
            b"## Stack, lifts and analogues\n\nLift L-01.\n",
        )?;
        let id = lifts::full_id;
        let reg = LiftRegistry {
            lifts: vec![LiftRow {
                id: "L-01".into(),
                origin: "frankensim".into(),
                rev: id(&commit)?,
                target: "probe-lift::lifted".into(),
                golden: "tests::golden".into(),
                unlock: Milestone::M0,
                files: vec![LiftFile {
                    path: PROBE_PATH.into(),
                    blob: id(&blob)?,
                    edits: vec![name],
                    excluded_ranges: vec![],
                }],
            }],
            analogues: vec![],
        };
        let row = FoundationRow {
            id: "FF-SIM-00".into(),
            repo: "frankensim".into(),
            posture: Posture::Lift,
            closure: Some(stack::ClosureId::Main),
            pin: Pin::GitRev {
                pin: GitPin {
                    commit: id(&commit)?,
                    tree: id(&tree)?,
                    tag: Some("untagged".into()),
                    retrieval: Retrieval::Unverified,
                },
                fallback: "analogue with its own known answers".into(),
            },
            crates: vec![],
            features: vec![],
            confined_to: vec![],
            licence_text_header: "MIT License".into(),
            licence_ruling: None,
            admitted: None,
            exit_condition: "permanent".into(),
        };
        let lock = StackLock {
            foundations: vec![row],
            archive_licences: vec![],
        };
        Ok((
            toml::to_canonical(&lifts::encode(&reg)),
            toml::to_canonical(&stack::encode(&lock)),
        ))
    };
    let (reg, lock) = match setup() {
        Ok(x) => x,
        Err(e) => return ProbeResult::Unchecked(format!("check-lifts probe fixture: {e}")),
    };
    let golden = |_: &Path, _: &str, _: &str, _: &[&str]| -> Result<String, Check> {
        Err(Check::Unchecked("the probe runs no golden".into()))
    };
    let opts = lifts::Options {
        git: git.clone(),
        origin: Some(origin),
        golden: &golden,
    };
    let o = lifts::evaluate(&root, &reg, &lock, Milestone::M0, &opts);
    match o
        .findings
        .iter()
        .find(|f| f.code == 519 && f.message.contains("differs from the replayed origin"))
    {
        Some(f) => ProbeResult::Observed(f.to_string()),
        None => ProbeResult::Missing(format!(
            "check-lifts gave {} on {}",
            if o.findings.is_empty() {
                "no refusal".to_owned()
            } else {
                o.findings
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" | ")
            },
            PROBES[0].fixture
        )),
    }
}

fn package_dir(closure: ClosureId, name: &str) -> Option<String> {
    closure.crate_dir(name)
}

fn inventory_of(names: &[(ClosureId, String)]) -> Inventory {
    let mut inv = Inventory::default();
    for (c, n) in names {
        let Some(dir) = package_dir(*c, n) else {
            continue;
        };
        inv.packages.push(Package {
            closure: *c,
            name: n.clone(),
            dir: dir.clone(),
            bins: vec![],
        });
        inv.crate_dirs.push(CrateDir {
            closure: *c,
            dir,
            name: Some(n.clone()),
        });
    }
    inv
}

/// 523: check-allowlist's rules over the active row's own crates (which must pass) plus one crate that only a later
/// milestone lists (which must refuse 523 naming it).
pub fn probe_523(root: &Path, file: &AllowFile) -> ProbeResult {
    let Some(row) = file.row(file.active) else {
        return ProbeResult::Unchecked(format!(
            "{} has no [[allow]] row for the active {}",
            allowlist::ALLOWLIST_TOML,
            file.active
        ));
    };
    let mut names: Vec<(ClosureId, String)> = row
        .crates
        .iter()
        .flat_map(|(c, ns)| ns.iter().map(|n| (*c, n.clone())))
        .collect();
    let approval = |p: &str| fs::read(root.join(p)).ok();
    let clean = allowlist::evaluate(file, &inventory_of(&names), &approval);
    if !clean.refusals.is_empty() {
        return ProbeResult::Unchecked(format!(
            "the active row's own crates do not pass check-allowlist: {}",
            clean.refusals[0]
        ));
    }
    let later = file
        .rows
        .iter()
        .filter(|r| r.milestone > file.active)
        .flat_map(|r| r.main_crates().iter())
        .find(|n| row.closure_of(n).is_none());
    let Some(planted) = later else {
        return ProbeResult::Unchecked(
            "no later milestone lists a crate the active row lacks".into(),
        );
    };
    names.push((ClosureId::Main, planted.clone()));
    let o = allowlist::evaluate(file, &inventory_of(&names), &approval);
    match o
        .refusals
        .iter()
        .find(|r| r.code == Some(allowlist::REFUSAL_CODE) && r.message.contains(planted.as_str()))
    {
        Some(r) => ProbeResult::Observed(r.to_string()),
        None => ProbeResult::Missing(format!(
            "check-allowlist did not refuse the planted crate `{planted}`"
        )),
    }
}

/// 525: check-contracts' rules on a contract holding all nine headings (which must pass) and the same contract
/// without one (which must refuse 525).
pub fn probe_525() -> ProbeResult {
    let full: String = contracts::HEADINGS
        .iter()
        .map(|h| format!("## {h}\n\nprobe\n\n"))
        .collect();
    if let Some(e) = contracts::check_text("probe/CONTRACT.md", &full, &[]).first() {
        return ProbeResult::Unchecked(format!(
            "the nine-heading probe contract does not pass: {e}"
        ));
    }
    let missing = contracts::HEADINGS[contracts::HEADINGS.len() - 1];
    let cut = full.replace(&format!("## {missing}\n\nprobe\n\n"), "");
    match contracts::check_text("probe/CONTRACT.md", &cut, &[])
        .into_iter()
        .find(|e| e.code == Some(contracts::REFUSAL_CODE))
    {
        Some(e) => ProbeResult::Observed(e.to_string()),
        None => ProbeResult::Missing(
            "check-contracts did not refuse a contract missing a heading".into(),
        ),
    }
}

// ------------------------------------------------------------------------------------------------ contracts arm

/// Inline code spans of `text` outside fenced blocks, with their 1-based lines.
fn code_spans(text: &str) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let mut fenced = false;
    for (i, line) in text.lines().enumerate() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let parts: Vec<&str> = line.split('`').collect();
        // Odd parts are inside spans; an unterminated last span is not a span.
        let closed = if parts.len().is_multiple_of(2) {
            parts.len() - 1
        } else {
            parts.len()
        };
        for p in parts[..closed].iter().skip(1).step_by(2) {
            out.push((u32::try_from(i + 1).unwrap_or(u32::MAX), (*p).to_owned()));
        }
    }
    out
}

/// The verb a `fforest …` span cites: the words before the first token starting with `-`, `<` or `[`.
pub fn cited_verb(span: &str) -> Option<String> {
    let rest = span.strip_prefix("fforest ")?;
    let words: Vec<&str> = rest
        .split_whitespace()
        .take_while(|w| !w.starts_with(['-', '<', '[']))
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
}

/// Verb citations in contracts, resolved against `registries/verbs.toml` names and aliases (B3D-WP-00-06).
pub struct VerbNames {
    pub names: BTreeSet<String>,
}

impl CitationSource for VerbNames {
    fn kind(&self) -> &'static str {
        "verb"
    }

    fn citations(&self, text: &str) -> Vec<Citation> {
        code_spans(text)
            .into_iter()
            .filter(|(_, span)| cited_verb(span).is_some())
            .map(|(line, span)| Citation {
                kind: "verb",
                token: span,
                line,
            })
            .collect()
    }

    fn resolves(&self, c: &Citation) -> bool {
        cited_verb(&c.token).is_some_and(|v| self.names.contains(&v))
    }
}

// ------------------------------------------------------------------------------------------------ the check

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub rows: usize,
    pub staged: usize,
    pub notes: Vec<String>,
    pub findings: Vec<Finding>,
    pub unchecked: Vec<String>,
}

impl Outcome {
    pub fn exit(&self) -> u8 {
        if !self.findings.is_empty() {
            EXIT_CODE
        } else if !self.unchecked.is_empty() {
            5
        } else {
            0
        }
    }
}

/// Which probes to run and how (unit tests may skip the git one).
pub struct Probes<'a> {
    pub git: Option<Git>,
    pub allow: Option<&'a AllowFile>,
}

/// `check-verbs --static` over registry bytes: decode, the static rules, then the probes of the rows present.
pub fn evaluate(
    root: &Path,
    file: &str,
    bytes: &[u8],
    codes: &BTreeSet<u16>,
    probes: &Probes,
) -> Outcome {
    let mut o = Outcome::default();
    let reg = match parse(file, bytes) {
        Ok(r) => r,
        Err(f) => {
            o.findings = f;
            return o;
        }
    };
    o.rows = reg.verbs.len();
    o.staged = reg
        .verbs
        .iter()
        .filter(|v| STAGED.contains(&v.name.as_str()))
        .count();
    o.findings = validate(file, &reg, codes);
    let bucket = reg
        .verbs
        .iter()
        .filter(|v| {
            v.cluster == "substrate" && v.kind != Kind::Admin && matches!(v.mcp, Mcp::Tool { .. })
        })
        .count();
    o.notes.push(format!(
        "MCP substrate bucket: {bucket} rows (≤ {MCP_BUCKET} keep cluster `substrate`)"
    ));
    for spec in PROBES {
        let Some(row) = reg.verbs.iter().find(|v| v.name == spec.row) else {
            continue;
        };
        let listed = row
            .refusals
            .iter()
            .any(|r| refusals::parse_code(r) == Some(spec.code));
        let result = match spec.code {
            519 => match &probes.git {
                Some(g) => probe_519(g),
                None => continue,
            },
            523 => match probes.allow {
                Some(a) => probe_523(root, a),
                None => continue,
            },
            _ => probe_525(),
        };
        let what = format!(
            "probe {} `{}` ({}, {}{})",
            spec.code,
            spec.row,
            spec.check,
            spec.fixture,
            if listed {
                "; listed in its refusals"
            } else {
                "; the build-time check behind it"
            }
        );
        match result {
            ProbeResult::Observed(line) => o.notes.push(format!("{what}: observed: {line}")),
            ProbeResult::Missing(m) => o.findings.push(malformed(
                format!("{file} verb `{}`", spec.row),
                format!("{what}: {m}"),
            )),
            ProbeResult::Unchecked(m) => o.unchecked.push(format!("{what}: unchecked: {m}")),
        }
    }
    o
}

/// Verify a FMT-DRIFT-1 record file against its probe file; each defect is 218.
pub fn check_drift(record_path: &str, record: &[u8], probe: &[u8]) -> Vec<Finding> {
    let r = match drift::decode_record(record) {
        Ok(r) => r,
        Err(m) => return vec![malformed(record_path, m)],
    };
    let p = match drift::decode_probe(probe) {
        Ok(p) => p,
        Err(m) => return vec![malformed(record_path, m)],
    };
    drift::verify(&r, &p)
        .into_iter()
        .map(|m| malformed(record_path, m))
        .collect()
}

/// The human report: notes on stdout, the summary last.
pub fn report(o: &Outcome) -> String {
    let mut out = String::new();
    for n in &o.notes {
        out.push_str(n);
        out.push('\n');
    }
    let verdict = match o.exit() {
        0 => "ok",
        5 => "unchecked",
        _ => "refused",
    };
    out.push_str(&format!(
        "check-verbs --static: {verdict}: {} rows ({} of {} staged substrate rows), {} refusals, {} unchecked\n",
        o.rows,
        o.staged,
        STAGED.len(),
        o.findings.len(),
        o.unchecked.len()
    ));
    out
}

fn usage() -> u8 {
    eprintln!(
        "usage: xtask check-verbs --static [--root <dir>] [--registry <path>] [--drift-record <path> --drift-probe <path>]\n\
         (only --static exists until BD-300 adds the full WP-09 validation)"
    );
    2
}

/// `xtask check-verbs --static`: 0 clean, 8 on any refusal (218, 527, or a probe that does not observe its code),
/// 5 on an unreadable input or a probe that cannot run, 2 usage.
pub fn check_command(args: &[String]) -> u8 {
    let (mut root, mut registry, mut record, mut probe, mut static_mode) =
        (PathBuf::from("."), None, None, None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--static" => static_mode = true,
            "--root" => match it.next() {
                Some(v) => root = PathBuf::from(v),
                None => return usage(),
            },
            "--registry" => match it.next() {
                Some(v) => registry = Some(PathBuf::from(v)),
                None => return usage(),
            },
            "--drift-record" => match it.next() {
                Some(v) => record = Some(v.clone()),
                None => return usage(),
            },
            "--drift-probe" => match it.next() {
                Some(v) => probe = Some(v.clone()),
                None => return usage(),
            },
            _ => return usage(),
        }
    }
    if !static_mode || record.is_some() != probe.is_some() {
        return usage();
    }
    let read = |p: &Path| fs::read(p).map_err(|e| format!("check-verbs: `{}`: {e}", p.display()));
    let reg_path = registry.unwrap_or_else(|| root.join(REGISTRY));
    let file = if reg_path == root.join(REGISTRY) {
        REGISTRY.to_owned()
    } else {
        reg_path.display().to_string()
    };
    let inputs = (|| -> Result<_, String> {
        let bytes = read(&reg_path)?;
        let rbytes = read(&root.join(refusals::REGISTRY))?;
        let rdoc = toml::parse(refusals::REGISTRY, &rbytes).map_err(|v| v.to_string())?;
        let rreg = refusals::decode(&rdoc).map_err(|f| {
            format!(
                "check-verbs: `{}` does not decode ({} findings; run xtask check-refusals)",
                refusals::REGISTRY,
                f.len()
            )
        })?;
        let abytes = read(&root.join(allowlist::ALLOWLIST_TOML))?;
        let allow = allowlist::parse_allowlist(allowlist::ALLOWLIST_TOML, &abytes)
            .map_err(|e| e.to_string())?;
        Ok((bytes, rreg, allow))
    })();
    let (bytes, rreg, allow) = match inputs {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e}");
            return 5;
        }
    };
    let codes: BTreeSet<u16> = rreg.refusals.iter().map(|r| r.code).collect();
    let mut o = evaluate(
        &root,
        &file,
        &bytes,
        &codes,
        &Probes {
            git: Some(Git::default()),
            allow: Some(&allow),
        },
    );
    if let Ok(parsed_reg) = parse(&file, &bytes) {
        o.findings.extend(
            crate::r#gen::schema_fences::check_examples_and_mistakes(&file, &parsed_reg),
        );
        let parts_dir = root.join("planning/plan_parts");
        if parts_dir.is_dir() {
            match crate::r#gen::schema_fences::parse_h2_rows(&parts_dir) {
                Ok(h2) => {
                    let fmt_ids: BTreeSet<String> = h2.into_keys().collect();
                    o.findings.extend(
                        crate::r#gen::schema_fences::check_robot_docs_anchors(
                            &rreg,
                            &parsed_reg,
                            &fmt_ids,
                        ),
                    );
                }
                Err(e) => o.unchecked.push(e),
            }
        }
    }
    if let (Some(r), Some(p)) = (record, probe) {
        match (read(Path::new(&r)), read(Path::new(&p))) {
            (Ok(rb), Ok(pb)) => {
                let f = check_drift(&r, &rb, &pb);
                if f.is_empty() {
                    o.notes.push(format!(
                        "drift record `{r}`: moves strictly sorted by (row, kind, from, to, anchor), probe digest re-derives from `{p}`"
                    ));
                }
                o.findings.extend(f);
            }
            (Err(e), _) | (_, Err(e)) => o.unchecked.push(e),
        }
    }
    print!("{}", report(&o));
    for f in &o.findings {
        eprintln!("{f}");
    }
    for u in &o.unchecked {
        eprintln!("check-verbs: {u}");
    }
    o.exit()
}

#[cfg(test)]
mod tests;
