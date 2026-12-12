//! FMT-GATE-1 gate definitions (`registries/gates.toml`), the FMT-GATEREC-1 standalone gate-record export and the
//! recorder that writes it (§36.1, BD-007). Layer T, std only, no forestry crate (B3D-WP-00-10).
//!
//! `xtask gate record <GATE> -- <argv>` runs a gate's check on a clean checkout and binds the run into a
//! `GateMeasurementRecord`, exported append-only as `docs/delivery/gates/<GATE>/<GateRecordId>.json` with its
//! evidence blobs under `docs/delivery/gates/<GATE>/blobs/`. WP-00 and WP-01 gates close against these exports
//! until BD-540 imports them into the WP-02 ledger. Refusals: FFOREST-REF-240 GateRecordRejected and
//! FFOREST-REF-259 SyntheticFixtureInRealGate, both exit 8.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use crate::blake3;
use crate::p8::{self, Value as J};
use crate::sha256;
use crate::toml;

pub mod controls;
pub mod seed;

/// derive_key context of FMT-GATE-1 row digests (`definition`).
pub const GATE_DOMAIN: &str = "FMT-GATE-1";
/// derive_key context of GateRecordIds and the execution/measurement digests.
pub const RECORD_DOMAIN: &str = "FMT-GATEREC-1";
pub const GATES_TOML: &str = "registries/gates.toml";
pub const HOSTS_TOML: &str = "registries/hosts.toml";
pub const EXPORT_DIR: &str = "docs/delivery/gates";
pub const MEASURE_ENV: &str = "FFOREST_GATE_MEASURE";
pub const HOST_ENV: &str = "FFOREST_HOST";
/// The custody directory whose permission bits a Security gate's scope tuple freezes.
pub const CUSTODY_ENV: &str = "FFOREST_CUSTODY_DIR";

const GATES_HEADER: &str = "\
# registries/gates.toml: FMT-GATE-1 gate definitions (§36.1, BD-007), §30.6 TOML subset.
# Commit 1 holds the rows `xtask gate seed` recomputes from the plan (B3D-LEAD-09 (4)); run beads add rows and run
# slots only through `xtask gate record <GATE> --register <row.toml>`. GateDef has no argv: each gate record carries
# its command. A row's `definition` is derive_key(\"FMT-GATE-1\", P-8 JSON of the row, runs included).
";

// ------------------------------------------------------------------------------------------------ errors

/// A typed refusal: FFOREST-REF-240, -259 or -218, all exit 8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateError {
    pub code: u16,
    pub message: String,
}

impl GateError {
    pub fn name(&self) -> &'static str {
        match self.code {
            218 => "DigestMismatch",
            259 => "SyntheticFixtureInRealGate",
            _ => "GateRecordRejected",
        }
    }
}

impl fmt::Display for GateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-{} {}: {}",
            self.code,
            self.name(),
            self.message
        )
    }
}

impl std::error::Error for GateError {}

fn rejected(message: impl Into<String>) -> GateError {
    GateError {
        code: 240,
        message: message.into(),
    }
}

// ------------------------------------------------------------------------------------------------ §36.1 types

spelled_enum!(
    /// S0 milestones (§40.1).
    Milestone { M0, M1, M2, M3, M4 }
);
spelled_enum!(
    /// §35.1 claim types: one primary ClaimType per gate.
    ClaimType {
        Discipline,
        Security,
        Parity,
        KnownAnswer,
        RobustValue,
        Reconciliation,
        Performance
    }
);
spelled_enum!(
    /// §36.1 verdicts.
    Verdict {
        Pass,
        Fail,
        Indeterminate,
        Pending,
        NotApplicable
    }
);

/// An exact ratio in lowest terms: nonnegative numerator, positive denominator, `num/den` in decimal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ratio {
    pub num: u64,
    pub den: u64,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn decimal(s: &str) -> Result<u64, String> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return Err(format!(
            "`{s}` is not a decimal integer without leading zeros"
        ));
    }
    s.parse().map_err(|_| format!("`{s}` overflows u64"))
}

impl Ratio {
    pub fn new(num: u64, den: u64) -> Ratio {
        Ratio { num, den }
    }

    /// Parse a reduced `num/den` ratio string.
    pub fn parse(s: &str) -> Result<Ratio, String> {
        let (n, d) = s
            .split_once('/')
            .ok_or_else(|| format!("`{s}` is not a num/den ratio"))?;
        let (num, den) = (decimal(n)?, decimal(d)?);
        if den == 0 {
            return Err(format!("`{s}` has a zero denominator"));
        }
        if gcd(num, den) != 1 {
            return Err(format!("`{s}` is not in lowest terms"));
        }
        Ok(Ratio { num, den })
    }
}

impl fmt::Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

/// Lowercase hex.
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(DIGITS[usize::from(b >> 4)] as char);
        s.push(DIGITS[usize::from(b & 15)] as char);
    }
    s
}

/// Exactly `2N` lowercase hex digits.
pub fn unhex<const N: usize>(s: &str) -> Option<[u8; N]> {
    if s.len() != 2 * N || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let mut out = [0u8; N];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

/// A full git object id (P-10): SHA-1 or SHA-256, never abbreviated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitObjectId {
    Sha1([u8; 20]),
    Sha256([u8; 32]),
}

impl GitObjectId {
    pub fn parse(s: &str) -> Option<GitObjectId> {
        match s.len() {
            40 => unhex::<20>(s).map(GitObjectId::Sha1),
            64 => unhex::<32>(s).map(GitObjectId::Sha256),
            _ => None,
        }
    }

    pub fn hex(&self) -> String {
        match self {
            GitObjectId::Sha1(b) => hex(b),
            GitObjectId::Sha256(b) => hex(b),
        }
    }
}

/// One registered run slot: a frozen (milestone, scope) and its optional applicability predicate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateRun {
    pub milestone: Milestone,
    pub scope: String,
    pub applicability: Option<String>,
}

impl GateRun {
    pub fn new(milestone: Milestone, scope: &str) -> GateRun {
        GateRun {
            milestone,
            scope: scope.to_owned(),
            applicability: None,
        }
    }

    fn slot(&self) -> (Milestone, &str) {
        (self.milestone, &self.scope)
    }
}

/// An FMT-GATE-1 row. There is no argv: the command lives only in each gate record (B3D-LEAD-09 (4)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateDef {
    pub id: String,
    pub claim: ClaimType,
    /// §12.4 section reference, the register's "Arithmetic in §" cell.
    pub owner: String,
    pub runs: Vec<GateRun>,
    pub threshold: String,
    pub alias_of: Option<String>,
    pub arms: Vec<String>,
    pub alpha: Option<Ratio>,
    pub operating_curve: Vec<(String, Ratio)>,
}

// ------------------------------------------------------------------------------------------------ FMT-GATE-1

const GATE_KEYS: &[&str] = &[
    "id",
    "claim",
    "owner",
    "threshold",
    "alias_of",
    "arms",
    "alpha",
    "operating_curve",
    "runs",
];
const RUN_KEYS: &[&str] = &["milestone", "scope", "applicability"];

fn want_str(t: &toml::Table, key: &str, ctx: &str) -> Result<String, GateError> {
    match t.get(key) {
        Some(toml::Value::Str(s)) => Ok(s.clone()),
        Some(_) => Err(rejected(format!("{ctx} field {key}: must be a string"))),
        None => Err(rejected(format!("{ctx} field {key}: missing"))),
    }
}

fn opt_str(t: &toml::Table, key: &str, ctx: &str) -> Result<Option<String>, GateError> {
    match t.get(key) {
        None => Ok(None),
        Some(toml::Value::Str(s)) => Ok(Some(s.clone())),
        Some(_) => Err(rejected(format!("{ctx} field {key}: must be a string"))),
    }
}

fn want_str_array(t: &toml::Table, key: &str, ctx: &str) -> Result<Vec<String>, GateError> {
    match t.get(key) {
        Some(toml::Value::Array(items)) => items
            .iter()
            .map(|v| match v {
                toml::Value::Str(s) => Ok(s.clone()),
                _ => Err(rejected(format!(
                    "{ctx} field {key}: must be an array of strings"
                ))),
            })
            .collect(),
        Some(_) => Err(rejected(format!(
            "{ctx} field {key}: must be an array of strings"
        ))),
        None => Err(rejected(format!("{ctx} field {key}: missing"))),
    }
}

/// Decode FMT-GATE-1 rows. A key outside FMT-GATE-1 (`argv` above all) refuses 240; so does anything outside the
/// §30.6 subset, a duplicate key included. Registry-level rules are [`check_registry`]'s.
pub fn parse_gates(file: &str, bytes: &[u8]) -> Result<Vec<GateDef>, GateError> {
    let doc = toml::parse(file, bytes).map_err(|v| rejected(format!("{file}: {v}")))?;
    let mut rows = Vec::new();
    for (key, value) in &doc.root.entries {
        if key != "gate" {
            return Err(rejected(format!(
                "{file}: top-level `{key}` is not FMT-GATE-1 (only [[gate]] rows)"
            )));
        }
        let toml::Value::Array(items) = value else {
            return Err(rejected(format!(
                "{file}: `gate` must be an array of tables"
            )));
        };
        for item in items {
            let toml::Value::Table(t) = item else {
                return Err(rejected(format!(
                    "{file}: `gate` must be an array of tables"
                )));
            };
            rows.push(gate_from_table(file, t)?);
        }
    }
    Ok(rows)
}

fn gate_from_table(file: &str, t: &toml::Table) -> Result<GateDef, GateError> {
    let Some(toml::Value::Str(id)) = t.get("id") else {
        return Err(rejected(format!(
            "{file}: a [[gate]] row has no string `id`"
        )));
    };
    let ctx = format!("{file}: gate {id}");
    for (key, _) in &t.entries {
        if key == "argv" {
            return Err(rejected(format!(
                "{ctx} field argv: GateDef has no argv; each gate record carries its command (B3D-LEAD-09 (4))"
            )));
        }
        if !GATE_KEYS.contains(&key.as_str()) {
            return Err(rejected(format!(
                "{ctx} field {key}: not an FMT-GATE-1 field"
            )));
        }
    }
    let claim_s = want_str(t, "claim", &ctx)?;
    let claim = ClaimType::parse(&claim_s).ok_or_else(|| {
        rejected(format!(
            "{ctx} field claim: `{claim_s}` is not a ClaimType spelling"
        ))
    })?;
    let alpha = match opt_str(t, "alpha", &ctx)? {
        Some(s) => Some(Ratio::parse(&s).map_err(|e| rejected(format!("{ctx} field alpha: {e}")))?),
        None => None,
    };
    let mut operating_curve = Vec::new();
    match t.get("operating_curve") {
        Some(toml::Value::Array(points)) => {
            for point in points {
                let toml::Value::Array(pair) = point else {
                    return Err(rejected(format!(
                        "{ctx} field operating_curve: each point is a [scenario, ratio] pair of strings"
                    )));
                };
                let [toml::Value::Str(scenario), toml::Value::Str(r)] = pair.as_slice() else {
                    return Err(rejected(format!(
                        "{ctx} field operating_curve: each point is a [scenario, ratio] pair of strings"
                    )));
                };
                let ratio = Ratio::parse(r)
                    .map_err(|e| rejected(format!("{ctx} field operating_curve: {e}")))?;
                operating_curve.push((scenario.clone(), ratio));
            }
        }
        Some(_) => {
            return Err(rejected(format!(
                "{ctx} field operating_curve: must be an array"
            )));
        }
        None => return Err(rejected(format!("{ctx} field operating_curve: missing"))),
    }
    let mut runs = Vec::new();
    match t.get("runs") {
        None => {}
        Some(toml::Value::Array(items)) => {
            for item in items {
                let toml::Value::Table(rt) = item else {
                    return Err(rejected(format!(
                        "{ctx} field runs: must be [[gate.runs]] tables"
                    )));
                };
                runs.push(run_from_table(&ctx, rt)?);
            }
        }
        Some(_) => {
            return Err(rejected(format!(
                "{ctx} field runs: must be [[gate.runs]] tables"
            )));
        }
    }
    Ok(GateDef {
        id: id.clone(),
        claim,
        owner: want_str(t, "owner", &ctx)?,
        runs,
        threshold: want_str(t, "threshold", &ctx)?,
        alias_of: opt_str(t, "alias_of", &ctx)?,
        arms: want_str_array(t, "arms", &ctx)?,
        alpha,
        operating_curve,
    })
}

fn run_from_table(ctx: &str, t: &toml::Table) -> Result<GateRun, GateError> {
    for (key, _) in &t.entries {
        if !RUN_KEYS.contains(&key.as_str()) {
            return Err(rejected(format!(
                "{ctx} run field {key}: not an FMT-GATE-1 run field"
            )));
        }
    }
    let m = want_str(t, "milestone", ctx)?;
    let milestone = Milestone::parse(&m)
        .ok_or_else(|| rejected(format!("{ctx} run field milestone: `{m}` is not M0…M4")))?;
    Ok(GateRun {
        milestone,
        scope: want_str(t, "scope", ctx)?,
        applicability: opt_str(t, "applicability", ctx)?,
    })
}

/// Registry rules: ids `GATE-…`, rows strictly sorted by id (an equal neighbour is a duplicate gate), runs
/// strictly sorted by (milestone, scope) (an equal neighbour is a duplicate run slot), aliases carry no run and
/// name a registered non-alias owner, arms are distinct `KILL-…` ids.
pub fn check_registry(file: &str, rows: &[GateDef]) -> Result<(), GateError> {
    for (i, row) in rows.iter().enumerate() {
        let ctx = format!("{file}: gate {}", row.id);
        if !row.id.starts_with("GATE-") {
            return Err(rejected(format!("{ctx} field id: must start with GATE-")));
        }
        if i > 0 {
            let prev = &rows[i - 1].id;
            if *prev == row.id {
                return Err(rejected(format!("{ctx}: duplicate gate key")));
            }
            if *prev > row.id {
                return Err(rejected(format!(
                    "{ctx}: rows must sort by id ({} precedes it)",
                    prev
                )));
            }
        }
        for pair in row.runs.windows(2) {
            match pair[0].slot().cmp(&pair[1].slot()) {
                std::cmp::Ordering::Equal => {
                    return Err(rejected(format!(
                        "{ctx}: duplicate run slot ({}, {})",
                        pair[1].milestone, pair[1].scope
                    )));
                }
                std::cmp::Ordering::Greater => {
                    return Err(rejected(format!(
                        "{ctx}: runs must sort by (milestone, scope)"
                    )));
                }
                std::cmp::Ordering::Less => {}
            }
        }
        if let Some(owner) = &row.alias_of {
            if !row.runs.is_empty() {
                return Err(rejected(format!(
                    "{ctx} field runs: an alias refers to its owner's run and carries no independent run"
                )));
            }
            match rows.iter().find(|r| &r.id == owner) {
                Some(target) if target.alias_of.is_none() && target.id != row.id => {}
                Some(_) => {
                    return Err(rejected(format!(
                        "{ctx} field alias_of: {owner} is itself an alias"
                    )));
                }
                None => {
                    return Err(rejected(format!(
                        "{ctx} field alias_of: {owner} has no row"
                    )));
                }
            }
        }
        let mut seen = BTreeSet::new();
        for kill in &row.arms {
            if !kill.starts_with("KILL-") || !seen.insert(kill) {
                return Err(rejected(format!(
                    "{ctx} field arms: `{kill}` is not a distinct KILL- id"
                )));
            }
        }
    }
    Ok(())
}

fn gate_table(row: &GateDef) -> toml::Table {
    let s = |v: &str| toml::Value::Str(v.to_owned());
    let mut entries = vec![
        ("id".to_owned(), s(&row.id)),
        ("claim".to_owned(), s(row.claim.name())),
        ("owner".to_owned(), s(&row.owner)),
        ("threshold".to_owned(), s(&row.threshold)),
    ];
    if let Some(a) = &row.alias_of {
        entries.push(("alias_of".to_owned(), s(a)));
    }
    entries.push((
        "arms".to_owned(),
        toml::Value::Array(row.arms.iter().map(|k| s(k)).collect()),
    ));
    if let Some(a) = row.alpha {
        entries.push(("alpha".to_owned(), s(&a.to_string())));
    }
    entries.push((
        "operating_curve".to_owned(),
        toml::Value::Array(
            row.operating_curve
                .iter()
                .map(|(scenario, r)| toml::Value::Array(vec![s(scenario), s(&r.to_string())]))
                .collect(),
        ),
    ));
    if !row.runs.is_empty() {
        let runs = row
            .runs
            .iter()
            .map(|run| {
                let mut e = vec![
                    ("milestone".to_owned(), s(run.milestone.name())),
                    ("scope".to_owned(), s(&run.scope)),
                ];
                if let Some(a) = &run.applicability {
                    e.push(("applicability".to_owned(), s(a)));
                }
                toml::Value::Table(toml::Table { entries: e })
            })
            .collect();
        entries.push(("runs".to_owned(), toml::Value::Array(runs)));
    }
    toml::Table { entries }
}

/// The canonical `registries/gates.toml` bytes for `rows` (in the order given; callers sort).
pub fn to_toml(rows: &[GateDef]) -> Vec<u8> {
    let mut out = GATES_HEADER.as_bytes().to_vec();
    if !rows.is_empty() {
        let items = rows
            .iter()
            .map(|r| toml::Value::Table(gate_table(r)))
            .collect();
        let doc = toml::Document {
            root: toml::Table {
                entries: vec![("gate".to_owned(), toml::Value::Array(items))],
            },
        };
        out.extend(toml::to_canonical(&doc));
    }
    out
}

fn p8_bytes(v: &J) -> Vec<u8> {
    p8::encode(v).expect("gate values hold no floats or wide integers")
}

/// The P-8 JSON of a row (absent fields null), the preimage of `definition`.
pub fn row_json(row: &GateDef) -> J {
    J::object([
        ("alias_of", J::opt_str(row.alias_of.as_deref())),
        (
            "alpha",
            J::opt_str(row.alpha.map(|a| a.to_string()).as_deref()),
        ),
        ("arms", J::Array(row.arms.iter().map(J::str).collect())),
        ("claim", J::str(row.claim.name())),
        ("id", J::str(&row.id)),
        (
            "operating_curve",
            J::Array(
                row.operating_curve
                    .iter()
                    .map(|(s, r)| J::Array(vec![J::str(s), J::str(r.to_string())]))
                    .collect(),
            ),
        ),
        ("owner", J::str(&row.owner)),
        (
            "runs",
            J::Array(
                row.runs
                    .iter()
                    .map(|run| {
                        J::object([
                            ("applicability", J::opt_str(run.applicability.as_deref())),
                            ("milestone", J::str(run.milestone.name())),
                            ("scope", J::str(&run.scope)),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("threshold", J::str(&row.threshold)),
    ])
}

/// `definition`: derive_key("FMT-GATE-1") of the row's P-8 JSON.
pub fn definition_digest(row: &GateDef) -> [u8; 32] {
    blake3::hash_domain(GATE_DOMAIN, &p8_bytes(&row_json(row))).0
}

// ------------------------------------------------------------------------------------------------ hosts.toml

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostKind {
    Local,
    Build,
}

impl HostKind {
    pub fn name(self) -> &'static str {
        match self {
            HostKind::Local => "local",
            HostKind::Build => "build",
        }
    }

    pub fn parse(s: &str) -> Option<HostKind> {
        [HostKind::Local, HostKind::Build]
            .into_iter()
            .find(|k| k.name() == s)
    }
}

/// A `registries/hosts.toml` row (owner-set; B3D-WP-00-37). `os`/`arch` use `std::env::consts` names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    pub id: String,
    pub kind: HostKind,
    pub os: String,
    pub arch: String,
}

/// Decode and validate hosts.toml: `[[host]]` rows with exactly id, kind, os, arch; kind local | build; unique ids.
pub fn parse_hosts(file: &str, bytes: &[u8]) -> Result<Vec<Host>, GateError> {
    let doc = toml::parse(file, bytes).map_err(|v| rejected(format!("{file}: {v}")))?;
    let mut hosts: Vec<Host> = Vec::new();
    for (key, value) in &doc.root.entries {
        let (true, toml::Value::Array(items)) = (key == "host", value) else {
            return Err(rejected(format!(
                "{file}: top-level `{key}` is not a [[host]] row"
            )));
        };
        for item in items {
            let toml::Value::Table(t) = item else {
                return Err(rejected(format!(
                    "{file}: `host` must be an array of tables"
                )));
            };
            let id = want_str(t, "id", &format!("{file}: host"))?;
            let ctx = format!("{file}: host {id}");
            for (k, _) in &t.entries {
                if !["id", "kind", "os", "arch"].contains(&k.as_str()) {
                    return Err(rejected(format!(
                        "{ctx} field {k}: hosts.toml rows hold only id, kind, os, arch"
                    )));
                }
            }
            let kind_s = want_str(t, "kind", &ctx)?;
            let kind = HostKind::parse(&kind_s).ok_or_else(|| {
                rejected(format!("{ctx} field kind: `{kind_s}` is not local | build"))
            })?;
            if hosts.iter().any(|h| h.id == id) {
                return Err(rejected(format!("{ctx}: duplicate host id")));
            }
            hosts.push(Host {
                id,
                kind,
                os: want_str(t, "os", &ctx)?,
                arch: want_str(t, "arch", &ctx)?,
            });
        }
    }
    Ok(hosts)
}

/// The `FFOREST_HOST` row; a missing variable or row, or an os/arch other than the running machine's, refuses 240.
pub fn resolve_host(
    hosts: &[Host],
    id: Option<&str>,
    os: &str,
    arch: &str,
) -> Result<Host, GateError> {
    let id = id.ok_or_else(|| {
        rejected(format!(
            "${HOST_ENV} is unset; it names this machine's {HOSTS_TOML} row"
        ))
    })?;
    let host = hosts
        .iter()
        .find(|h| h.id == id)
        .ok_or_else(|| rejected(format!("{HOST_ENV}={id} has no {HOSTS_TOML} row")))?;
    if host.os != os {
        return Err(rejected(format!(
            "host {id} field os: registered `{}`, running `{os}`",
            host.os
        )));
    }
    if host.arch != arch {
        return Err(rejected(format!(
            "host {id} field arch: registered `{}`, running `{arch}`",
            host.arch
        )));
    }
    Ok(host.clone())
}

// ------------------------------------------------------------------------------------------------ FMT-GATEREC-1

/// §36.1 GateMeasurementRecord. Digests are BLAKE3 in FMT-GATEREC-1's derive_key domain except `inputs` and
/// `applicability_evidence` (plain BLAKE3 of raw bytes, B3D-WP-02b-14); `*_sha256` are SHA-256 of external bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateMeasurementRecord {
    pub gate: String,
    pub definition: [u8; 32],
    pub scope: String,
    pub milestone: Milestone,
    pub run: u32,
    pub alpha_run: Option<Ratio>,
    pub command: Vec<String>,
    pub exit_code: i32,
    pub inputs: Vec<[u8; 32]>,
    pub outputs: [u8; 32],
    pub commit: GitObjectId,
    pub tree: GitObjectId,
    pub xtask_sha256: [u8; 32],
    pub cargo_lock_sha256: [u8; 32],
    pub host: String,
    pub measurements: [u8; 32],
    pub n: u64,
    pub n_eff: Option<Ratio>,
    pub synthetic: bool,
    pub verdict: Verdict,
    pub applicability_evidence: Option<[u8; 32]>,
    pub dispositions: Vec<(String, [u8; 32])>,
    pub bead: String,
}

const RECORD_KEYS: &[&str] = &[
    "alpha_run",
    "applicability_evidence",
    "bead",
    "cargo_lock_sha256",
    "command",
    "commit",
    "definition",
    "dispositions",
    "exit_code",
    "gate",
    "host",
    "inputs",
    "measurements",
    "milestone",
    "n",
    "n_eff",
    "outputs",
    "run",
    "scope",
    "synthetic",
    "tree",
    "verdict",
    "xtask_sha256",
];

/// The record's P-8 JSON: enum spellings as strings, absent fields null, digests lowercase hex.
pub fn record_json(r: &GateMeasurementRecord) -> J {
    let d = |b: &[u8; 32]| J::str(hex(b));
    J::object([
        (
            "alpha_run",
            J::opt_str(r.alpha_run.map(|a| a.to_string()).as_deref()),
        ),
        (
            "applicability_evidence",
            r.applicability_evidence.as_ref().map_or(J::Null, d),
        ),
        ("bead", J::str(&r.bead)),
        ("cargo_lock_sha256", d(&r.cargo_lock_sha256)),
        ("command", J::Array(r.command.iter().map(J::str).collect())),
        ("commit", J::str(r.commit.hex())),
        ("definition", d(&r.definition)),
        (
            "dispositions",
            J::Array(
                r.dispositions
                    .iter()
                    .map(|(k, x)| J::Array(vec![J::str(k), d(x)]))
                    .collect(),
            ),
        ),
        ("exit_code", J::Int(i128::from(r.exit_code))),
        ("gate", J::str(&r.gate)),
        ("host", J::str(&r.host)),
        ("inputs", J::Array(r.inputs.iter().map(d).collect())),
        ("measurements", d(&r.measurements)),
        ("milestone", J::str(r.milestone.name())),
        ("n", J::Int(i128::from(r.n))),
        (
            "n_eff",
            J::opt_str(r.n_eff.map(|a| a.to_string()).as_deref()),
        ),
        ("outputs", d(&r.outputs)),
        ("run", J::Int(i128::from(r.run))),
        ("scope", J::str(&r.scope)),
        ("synthetic", J::Bool(r.synthetic)),
        ("tree", J::str(r.tree.hex())),
        ("verdict", J::str(r.verdict.name())),
        ("xtask_sha256", d(&r.xtask_sha256)),
    ])
}

fn member<'a>(v: &'a J, key: &str) -> Result<&'a J, String> {
    v.get(key).ok_or_else(|| format!("missing field {key}"))
}

fn j_str(v: &J, key: &str) -> Result<String, String> {
    member(v, key)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("field {key}: must be a string"))
}

fn digest_of(v: &J, what: &str) -> Result<[u8; 32], String> {
    v.as_str()
        .and_then(unhex::<32>)
        .ok_or_else(|| format!("{what}: must be 64 lowercase hex digits"))
}

fn j_digest(v: &J, key: &str) -> Result<[u8; 32], String> {
    digest_of(member(v, key)?, &format!("field {key}"))
}

fn j_opt<'a>(v: &'a J, key: &str) -> Result<Option<&'a J>, String> {
    Ok(match member(v, key)? {
        J::Null => None,
        x => Some(x),
    })
}

fn j_ratio(v: Option<&J>, key: &str) -> Result<Option<Ratio>, String> {
    v.map(|x| {
        x.as_str()
            .ok_or_else(|| format!("field {key}: must be a ratio string or null"))
            .and_then(|s| Ratio::parse(s).map_err(|e| format!("field {key}: {e}")))
    })
    .transpose()
}

fn j_int(v: &J, key: &str) -> Result<i128, String> {
    member(v, key)?
        .as_int()
        .ok_or_else(|| format!("field {key}: must be an integer"))
}

fn j_array<'a>(v: &'a J, key: &str) -> Result<&'a [J], String> {
    member(v, key)?
        .as_array()
        .ok_or_else(|| format!("field {key}: must be an array"))
}

fn strings(items: &[J], what: &str) -> Result<Vec<String>, String> {
    items
        .iter()
        .map(|x| {
            x.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{what}: must be strings"))
        })
        .collect()
}

fn exact_keys(v: &J, keys: &[&str], what: &str) -> Result<(), String> {
    let map = v
        .as_object()
        .ok_or_else(|| format!("{what} must be a JSON object"))?;
    for k in map.keys() {
        if !keys.contains(&k.as_str()) {
            return Err(format!("{what}: unknown field {k}"));
        }
    }
    for k in keys {
        if !map.contains_key(*k) {
            return Err(format!("{what}: missing field {k}"));
        }
    }
    Ok(())
}

/// Decode a record's P-8 JSON (exact field set, typed values).
pub fn record_from_json(v: &J) -> Result<GateMeasurementRecord, String> {
    exact_keys(v, RECORD_KEYS, "GateMeasurementRecord")?;
    let enum_of = |key: &str| j_str(v, key);
    let milestone = Milestone::parse(&enum_of("milestone")?).ok_or("field milestone: not M0…M4")?;
    let verdict =
        Verdict::parse(&enum_of("verdict")?).ok_or("field verdict: not a Verdict spelling")?;
    let git_id = |key: &str| -> Result<GitObjectId, String> {
        GitObjectId::parse(&j_str(v, key)?)
            .ok_or_else(|| format!("field {key}: not a full lowercase git object id"))
    };
    let dispositions = j_array(v, "dispositions")?
        .iter()
        .map(|p| match p.as_array() {
            Some([k, x]) => Ok((
                k.as_str()
                    .ok_or("field dispositions: kill ids are strings")?
                    .to_owned(),
                digest_of(x, "field dispositions")?,
            )),
            _ => Err("field dispositions: each is a [kill, digest] pair".to_owned()),
        })
        .collect::<Result<_, String>>()?;
    let int_in = |key: &str, lo: i128, hi: i128| -> Result<i128, String> {
        let i = j_int(v, key)?;
        if i < lo || i > hi {
            return Err(format!("field {key}: {i} is out of range"));
        }
        Ok(i)
    };
    Ok(GateMeasurementRecord {
        gate: j_str(v, "gate")?,
        definition: j_digest(v, "definition")?,
        scope: j_str(v, "scope")?,
        milestone,
        run: int_in("run", 1, i128::from(u32::MAX))? as u32,
        alpha_run: j_ratio(j_opt(v, "alpha_run")?, "alpha_run")?,
        command: strings(j_array(v, "command")?, "field command")?,
        exit_code: int_in("exit_code", i128::from(i32::MIN), i128::from(i32::MAX))? as i32,
        inputs: j_array(v, "inputs")?
            .iter()
            .map(|x| digest_of(x, "field inputs"))
            .collect::<Result<_, _>>()?,
        outputs: j_digest(v, "outputs")?,
        commit: git_id("commit")?,
        tree: git_id("tree")?,
        xtask_sha256: j_digest(v, "xtask_sha256")?,
        cargo_lock_sha256: j_digest(v, "cargo_lock_sha256")?,
        host: j_str(v, "host")?,
        measurements: j_digest(v, "measurements")?,
        n: int_in("n", 0, i128::from(u64::MAX))? as u64,
        n_eff: j_ratio(j_opt(v, "n_eff")?, "n_eff")?,
        synthetic: member(v, "synthetic")?
            .as_bool()
            .ok_or("field synthetic: must be a boolean")?,
        verdict,
        applicability_evidence: j_opt(v, "applicability_evidence")?
            .map(|x| digest_of(x, "field applicability_evidence"))
            .transpose()?,
        dispositions,
        bead: j_str(v, "bead")?,
    })
}

/// The record's canonical bytes (the export file's content).
pub fn encode_record(r: &GateMeasurementRecord) -> Vec<u8> {
    p8_bytes(&record_json(r))
}

/// GateRecordId: derive_key("FMT-GATEREC-1") of the record's P-8 bytes.
pub fn record_id(bytes: &[u8]) -> [u8; 32] {
    blake3::hash_domain(RECORD_DOMAIN, bytes).0
}

// ------------------------------------------------------------------------------------------------ evidence documents

/// One planted negative: `[fixture, expected code, observed code or null, exit, BLAKE3 of stdout ‖ stderr]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Control {
    pub fixture: String,
    pub expected: i64,
    pub observed: Option<i64>,
    pub exit: i64,
    pub digest: [u8; 32],
}

/// The measurement document a check writes to `$FFOREST_GATE_MEASURE` (B3D-WP-00-12 (2)).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MeasureDoc {
    pub inputs: Vec<String>,
    pub thresholds: Vec<(String, String)>,
    pub results: Vec<(String, String, bool)>,
    pub controls: Vec<Control>,
    pub n: u64,
    pub n_eff: Option<Ratio>,
    pub synthetic: bool,
    /// A lowered verdict (Indeterminate, Pending or NotApplicable; never a raise).
    pub verdict: Option<Verdict>,
    /// Repo path of the applicability evidence a NotApplicable verdict needs.
    pub applicability_evidence: Option<String>,
    pub alpha_run: Option<Ratio>,
    /// `[kill, repo path of the kill assessment]` for each fired kill.
    pub dispositions: Vec<(String, String)>,
}

const MEASURE_REQUIRED: &[&str] = &[
    "controls",
    "inputs",
    "n",
    "n_eff",
    "results",
    "synthetic",
    "thresholds",
];
const MEASURE_OPTIONAL: &[&str] = &[
    "alpha_run",
    "applicability_evidence",
    "dispositions",
    "verdict",
];

fn pairs(items: &[J], what: &str) -> Result<Vec<(String, String)>, String> {
    items
        .iter()
        .map(|p| match p.as_array() {
            Some([a, b]) => match (a.as_str(), b.as_str()) {
                (Some(a), Some(b)) => Ok((a.to_owned(), b.to_owned())),
                _ => Err(format!("{what}: each is a pair of strings")),
            },
            _ => Err(format!("{what}: each is a pair of strings")),
        })
        .collect()
}

fn results_of(items: &[J]) -> Result<Vec<(String, String, bool)>, String> {
    items
        .iter()
        .map(|p| match p.as_array() {
            Some([a, b, c]) => match (a.as_str(), b.as_str(), c.as_bool()) {
                (Some(a), Some(b), Some(c)) => Ok((a.to_owned(), b.to_owned(), c)),
                _ => Err("results: each is [name, value, met]".to_owned()),
            },
            _ => Err("results: each is [name, value, met]".to_owned()),
        })
        .collect()
}

fn small_int(v: &J, what: &str) -> Result<i64, String> {
    v.as_int()
        .and_then(|i| i64::try_from(i).ok())
        .ok_or_else(|| format!("{what}: must be an integer"))
}

fn controls_of(items: &[J]) -> Result<Vec<Control>, String> {
    items
        .iter()
        .map(|c| match c.as_array() {
            Some([fixture, expected, observed, exit, digest]) => Ok(Control {
                fixture: fixture
                    .as_str()
                    .ok_or("controls: fixture must be a string")?
                    .to_owned(),
                expected: small_int(expected, "controls: expected code")?,
                observed: match observed {
                    J::Null => None,
                    x => Some(small_int(x, "controls: observed code")?),
                },
                exit: small_int(exit, "controls: exit")?,
                digest: digest_of(digest, "controls: stdout ‖ stderr digest")?,
            }),
            _ => Err("controls: each is [fixture, expected, observed, exit, digest]".to_owned()),
        })
        .collect()
}

/// Decode the measurement document: canonical P-8, the required fields, nothing unknown.
pub fn parse_measure_doc(bytes: &[u8]) -> Result<MeasureDoc, GateError> {
    let bad = |m: String| {
        rejected(format!(
            "measurement document: {m}; nothing written (B3D-WP-00-12 (2))"
        ))
    };
    let v = p8::decode(bytes).map_err(|e| bad(e.to_string()))?;
    let map = v
        .as_object()
        .ok_or_else(|| bad("must be a JSON object".to_owned()))?;
    for k in map.keys() {
        if !MEASURE_REQUIRED.contains(&k.as_str()) && !MEASURE_OPTIONAL.contains(&k.as_str()) {
            return Err(bad(format!("unknown field {k}")));
        }
    }
    let inner = || -> Result<MeasureDoc, String> {
        let verdict = match v.get("verdict") {
            None | Some(J::Null) => None,
            Some(x) => Some(
                x.as_str()
                    .and_then(Verdict::parse)
                    .ok_or("field verdict: not a Verdict spelling")?,
            ),
        };
        let path_opt = match v.get("applicability_evidence") {
            None | Some(J::Null) => None,
            Some(x) => Some(
                x.as_str()
                    .ok_or("field applicability_evidence: a repo path")?
                    .to_owned(),
            ),
        };
        let dispositions = match v.get("dispositions") {
            None => Vec::new(),
            Some(x) => pairs(
                x.as_array().ok_or("field dispositions: must be an array")?,
                "dispositions",
            )?,
        };
        Ok(MeasureDoc {
            inputs: strings(j_array(&v, "inputs")?, "field inputs")?,
            thresholds: pairs(j_array(&v, "thresholds")?, "thresholds")?,
            results: results_of(j_array(&v, "results")?)?,
            controls: controls_of(j_array(&v, "controls")?)?,
            n: u64::try_from(j_int(&v, "n")?)
                .map_err(|_| "field n: must be a nonnegative integer")?,
            n_eff: j_ratio(j_opt(&v, "n_eff")?, "n_eff")?,
            synthetic: member(&v, "synthetic")?
                .as_bool()
                .ok_or("field synthetic: must be a boolean")?,
            verdict,
            applicability_evidence: path_opt,
            alpha_run: j_ratio(v.get("alpha_run").filter(|x| **x != J::Null), "alpha_run")?,
            dispositions,
        })
    };
    inner().map_err(bad)
}

/// The P-8 execution document `["execution", argv, exit, stdout_hex, stderr_hex]` (the `outputs` preimage).
pub fn execution_doc(argv: &[String], exit: i32, stdout: &[u8], stderr: &[u8]) -> Vec<u8> {
    p8_bytes(&J::Array(vec![
        J::str("execution"),
        J::Array(argv.iter().map(J::str).collect()),
        J::Int(i128::from(exit)),
        J::str(hex(stdout)),
        J::str(hex(stderr)),
    ]))
}

/// The P-8 measurement preimage `["measurements", inputs, thresholds, controls, results]`; each input is
/// `[path, plain BLAKE3]`.
pub fn measurements_doc(
    inputs: &[(String, [u8; 32])],
    thresholds: &[(String, String)],
    controls: &[Control],
    results: &[(String, String, bool)],
) -> Vec<u8> {
    p8_bytes(&J::Array(vec![
        J::str("measurements"),
        J::Array(
            inputs
                .iter()
                .map(|(p, d)| J::Array(vec![J::str(p), J::str(hex(d))]))
                .collect(),
        ),
        J::Array(thresholds.iter().map(pair_json).collect()),
        J::Array(controls.iter().map(control_json).collect()),
        J::Array(results.iter().map(result_json).collect()),
    ]))
}

/// `[fixture, expected, observed or null, exit, digest hex]`, the encoding [`controls_of`] reads.
fn control_json(c: &Control) -> J {
    J::Array(vec![
        J::str(&c.fixture),
        J::Int(i128::from(c.expected)),
        c.observed.map_or(J::Null, |o| J::Int(i128::from(o))),
        J::Int(i128::from(c.exit)),
        J::str(hex(&c.digest)),
    ])
}

fn result_json((name, value, met): &(String, String, bool)) -> J {
    J::Array(vec![J::str(name), J::str(value), J::Bool(*met)])
}

fn pair_json((a, b): &(String, String)) -> J {
    J::Array(vec![J::str(a), J::str(b)])
}

/// The measurement document's canonical P-8 bytes, the inverse of [`parse_measure_doc`]: every required field, and an
/// optional field only when it is set. Checks write their `$FFOREST_GATE_MEASURE` document with it (BD-023..BD-026).
pub fn encode_measure_doc(doc: &MeasureDoc) -> Vec<u8> {
    let ratio = |r: Option<Ratio>| r.map_or(J::Null, |r| J::str(r.to_string()));
    let mut fields = vec![
        (
            "controls",
            J::Array(doc.controls.iter().map(control_json).collect()),
        ),
        ("inputs", J::Array(doc.inputs.iter().map(J::str).collect())),
        ("n", J::Int(i128::from(doc.n))),
        ("n_eff", ratio(doc.n_eff)),
        (
            "results",
            J::Array(doc.results.iter().map(result_json).collect()),
        ),
        ("synthetic", J::Bool(doc.synthetic)),
        (
            "thresholds",
            J::Array(doc.thresholds.iter().map(pair_json).collect()),
        ),
    ];
    if doc.alpha_run.is_some() {
        fields.push(("alpha_run", ratio(doc.alpha_run)));
    }
    if let Some(p) = &doc.applicability_evidence {
        fields.push(("applicability_evidence", J::str(p)));
    }
    if !doc.dispositions.is_empty() {
        fields.push((
            "dispositions",
            J::Array(doc.dispositions.iter().map(pair_json).collect()),
        ));
    }
    if let Some(v) = doc.verdict {
        fields.push(("verdict", J::str(v.name())));
    }
    p8_bytes(&J::object(fields))
}

struct Execution {
    argv: Vec<String>,
    exit: i32,
}

fn decode_execution(bytes: &[u8]) -> Result<Execution, String> {
    let v = p8::decode(bytes).map_err(|e| e.to_string())?;
    match v.as_array() {
        Some([tag, argv, exit, out, err])
            if tag.as_str() == Some("execution")
                && out.as_str().is_some()
                && err.as_str().is_some() =>
        {
            Ok(Execution {
                argv: strings(argv.as_array().ok_or("argv must be an array")?, "argv")?,
                exit: exit
                    .as_int()
                    .and_then(|i| i32::try_from(i).ok())
                    .ok_or("exit must be an i32")?,
            })
        }
        _ => Err("not an [\"execution\", argv, exit, stdout_hex, stderr_hex] document".to_owned()),
    }
}

struct Measured {
    inputs: Vec<(String, [u8; 32])>,
    controls: Vec<Control>,
    results: Vec<(String, String, bool)>,
}

fn decode_measurements(bytes: &[u8]) -> Result<Measured, String> {
    let v = p8::decode(bytes).map_err(|e| e.to_string())?;
    let Some([tag, inputs, thresholds, controls, results]) = v.as_array() else {
        return Err(
            "not a [\"measurements\", inputs, thresholds, controls, results] document".to_owned(),
        );
    };
    if tag.as_str() != Some("measurements") {
        return Err("not a measurements document".to_owned());
    }
    pairs(
        thresholds.as_array().ok_or("thresholds must be an array")?,
        "thresholds",
    )?;
    let inputs = pairs(
        inputs.as_array().ok_or("inputs must be an array")?,
        "inputs",
    )?
    .into_iter()
    .map(|(p, d)| {
        Ok((
            p,
            unhex::<32>(&d).ok_or("inputs: digest must be 64 lowercase hex digits")?,
        ))
    })
    .collect::<Result<_, String>>()?;
    Ok(Measured {
        inputs,
        controls: controls_of(controls.as_array().ok_or("controls must be an array")?)?,
        results: results_of(results.as_array().ok_or("results must be an array")?)?,
    })
}

/// B3D-WP-00-12 (4): `Pass` iff exit 0, every control observed its expected code and every result is met.
pub fn base_verdict(
    exit: i32,
    controls: &[Control],
    results: &[(String, String, bool)],
) -> Verdict {
    let controls_hold = controls.iter().all(|c| c.observed == Some(c.expected));
    if exit == 0 && controls_hold && results.iter().all(|r| r.2) {
        Verdict::Pass
    } else {
        Verdict::Fail
    }
}

/// The measurement document may only lower the verdict: a Pass may become Fail, Indeterminate or Pending, or
/// NotApplicable when the run predeclares `applicability` and evidence is given; a Fail stays Fail.
pub fn lower_verdict(
    base: Verdict,
    requested: Option<Verdict>,
    run: &GateRun,
    has_evidence: bool,
) -> Result<Verdict, GateError> {
    let Some(v) = requested else { return Ok(base) };
    if v == base {
        return Ok(v);
    }
    if base == Verdict::Fail {
        return Err(rejected(format!(
            "the measurement document may only lower the verdict; Fail cannot become {v}"
        )));
    }
    if v == Verdict::NotApplicable && (run.applicability.is_none() || !has_evidence) {
        return Err(rejected(
            "NotApplicable needs the run's predeclared applicability and applicability_evidence",
        ));
    }
    Ok(v)
}

// ------------------------------------------------------------------------------------------------ Security scope

/// A Security gate's frozen scope `[host_id, binary_sha256, [uid, gid, mode]]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityScope {
    pub host: String,
    pub binary_sha256: [u8; 32],
    pub uid: u64,
    pub gid: u64,
    pub mode: u64,
}

impl SecurityScope {
    /// The scope string (P-8 array) the run slot freezes.
    pub fn to_scope(&self) -> String {
        let bytes = p8_bytes(&J::Array(vec![
            J::str(&self.host),
            J::str(hex(&self.binary_sha256)),
            J::Array(vec![
                J::Int(i128::from(self.uid)),
                J::Int(i128::from(self.gid)),
                J::Int(i128::from(self.mode)),
            ]),
        ]));
        String::from_utf8(bytes).expect("P-8 is UTF-8")
    }

    pub fn parse(scope: &str) -> Result<SecurityScope, GateError> {
        let bad = || {
            rejected(format!(
                "Security scope `{scope}` is not the P-8 array [host_id,binary_sha256,[uid,gid,mode]]"
            ))
        };
        let v = p8::decode(scope.as_bytes()).map_err(|_| bad())?;
        let Some([host, sha, tuple]) = v.as_array() else {
            return Err(bad());
        };
        let Some([uid, gid, mode]) = tuple.as_array() else {
            return Err(bad());
        };
        let n = |x: &J| {
            x.as_int()
                .and_then(|i| u64::try_from(i).ok())
                .ok_or_else(bad)
        };
        Ok(SecurityScope {
            host: host.as_str().ok_or_else(bad)?.to_owned(),
            binary_sha256: sha.as_str().and_then(unhex::<32>).ok_or_else(bad)?,
            uid: n(uid)?,
            gid: n(gid)?,
            mode: n(mode)?,
        })
    }
}

fn resolve_program(repo: &Path, program: &str) -> Option<PathBuf> {
    if program.contains('/') {
        let p = Path::new(program);
        return Some(if p.is_absolute() {
            p.to_path_buf()
        } else {
            repo.join(p)
        });
    }
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(program))
        .find(|p| p.is_file())
}

fn id_number(flag: &str) -> Result<u64, GateError> {
    let out = Command::new("id")
        .arg(flag)
        .output()
        .map_err(|e| rejected(format!("cannot run `id {flag}`: {e}")))?;
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse()
        .map_err(|_| rejected(format!("`id {flag}` printed no number")))
}

/// Observe the tuple a Security scope freezes: host, SHA-256 of the executable argv[0] names, the effective
/// UID/GID and the custody directory's permission bits.
pub fn observe_security(
    host: &str,
    program: &str,
    custody: Option<&Path>,
    repo: &Path,
) -> Result<SecurityScope, GateError> {
    let exe = resolve_program(repo, program).ok_or_else(|| {
        rejected(format!(
            "Security scope: cannot resolve executable `{program}`"
        ))
    })?;
    let bytes = fs::read(&exe).map_err(|e| {
        rejected(format!(
            "Security scope: cannot read {}: {e}",
            exe.display()
        ))
    })?;
    let custody = custody.ok_or_else(|| {
        rejected(format!(
            "Security scope: ${CUSTODY_ENV} names no custody directory"
        ))
    })?;
    let meta = fs::metadata(custody).map_err(|e| {
        rejected(format!(
            "Security scope: custody directory {}: {e}",
            custody.display()
        ))
    })?;
    if !meta.is_dir() {
        return Err(rejected(format!(
            "Security scope: {} is not a directory",
            custody.display()
        )));
    }
    Ok(SecurityScope {
        host: host.to_owned(),
        binary_sha256: sha256::digest(&bytes),
        uid: id_number("-u")?,
        gid: id_number("-g")?,
        mode: permission_bits(&meta),
    })
}

#[cfg(unix)]
fn permission_bits(meta: &fs::Metadata) -> u64 {
    use std::os::unix::fs::PermissionsExt;
    u64::from(meta.permissions().mode() & 0o7777)
}

#[cfg(not(unix))]
fn permission_bits(meta: &fs::Metadata) -> u64 {
    if meta.permissions().readonly() {
        0o555
    } else {
        0o755
    }
}

/// Refuse 240 when the observed tuple differs from the frozen scope ("rerun on change"), naming the element.
pub fn check_security_scope(
    frozen: &SecurityScope,
    observed: &SecurityScope,
) -> Result<(), GateError> {
    let fields = [
        ("host_id", frozen.host.clone(), observed.host.clone()),
        (
            "binary_sha256",
            hex(&frozen.binary_sha256),
            hex(&observed.binary_sha256),
        ),
        ("uid", frozen.uid.to_string(), observed.uid.to_string()),
        ("gid", frozen.gid.to_string(), observed.gid.to_string()),
        ("mode", frozen.mode.to_string(), observed.mode.to_string()),
    ];
    for (name, want, got) in fields {
        if want != got {
            return Err(rejected(format!(
                "Security scope element {name}: frozen `{want}`, observed `{got}`; freeze a new slot and rerun"
            )));
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------ git

/// The largest stdin `git_with_input` writes synchronously (a symlink target is at most PATH_MAX).
const MAX_GIT_STDIN: usize = 4096;

fn git_with_input(
    repo: &Path,
    args: &[&str],
    input: Option<Vec<u8>>,
) -> Result<Vec<u8>, GateError> {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(repo)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd.stdin(if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    });
    let mut child = cmd
        .spawn()
        .map_err(|e| rejected(format!("cannot run git: {e}")))?;
    // Written before git's output is read, with no writer thread (INV-CX-1 leaves threads to fforest-runtime): an
    // input of at most MAX_GIT_STDIN bytes fits any pipe buffer, so the write cannot wait on git.
    if let (Some(bytes), Some(mut stdin)) = (input, child.stdin.take()) {
        if bytes.len() > MAX_GIT_STDIN {
            let _ = child.kill();
            let _ = child.wait();
            return Err(rejected(format!(
                "git {}: {} bytes of input exceed the {MAX_GIT_STDIN}-byte synchronous limit",
                args.join(" "),
                bytes.len()
            )));
        }
        stdin
            .write_all(&bytes)
            .map_err(|e| rejected(format!("git {}: {e}", args.join(" "))))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| rejected(format!("git {}: {e}", args.join(" "))))?;
    if !out.status.success() {
        return Err(rejected(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}

fn git(repo: &Path, args: &[&str]) -> Result<Vec<u8>, GateError> {
    git_with_input(repo, args, None)
}

fn git_line(repo: &Path, args: &[&str]) -> Result<String, GateError> {
    Ok(String::from_utf8_lossy(&git(repo, args)?).trim().to_owned())
}

/// The repository root containing `dir`.
pub fn repo_root(dir: &Path) -> Result<PathBuf, GateError> {
    Ok(PathBuf::from(git_line(
        dir,
        &["rev-parse", "--show-toplevel"],
    )?))
}

/// The clean checkout's full commit and tree ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkout {
    pub commit: GitObjectId,
    pub tree: GitObjectId,
}

fn differs(path: &str) -> GateError {
    rejected(format!(
        "the working tree differs from HEAD's tree at `{path}`; a commit whose tree differs refuses (FMT-GATEREC-1)"
    ))
}

/// The append-only stores a check may add to while recording: gate exports and FMT-DRIFT-1 drift records
/// (BD-027: GATE-SUB-02's re-run at the same commit must find its own earlier drift record and stay a duplicate).
/// A new file there is untracked output, not an edit; anything else untracked, and any change to a tracked file
/// (there or elsewhere), is a dirty checkout.
const NEW_OUTPUT_DIRS: [&str; 2] = [EXPORT_DIR, "docs/delivery/drift"];

/// Require a clean checkout (`git status --porcelain` empty but for new files under [`NEW_OUTPUT_DIRS`]) whose
/// files equal HEAD's tree byte for byte (so `assume-unchanged` or `skip-worktree` cannot hide an edit).
pub fn clean_checkout(repo: &Path) -> Result<Checkout, GateError> {
    let status = git(
        repo,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    )?;
    for entry in status.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let text = String::from_utf8_lossy(entry);
        let new_output = text.strip_prefix("?? ").is_some_and(|p| {
            NEW_OUTPUT_DIRS
                .iter()
                .any(|d| p.strip_prefix(d).is_some_and(|rest| rest.starts_with('/')))
        });
        if !new_output {
            return Err(rejected(format!(
                "dirty checkout: `{text}`; commit or remove it before recording (FMT-GATEREC-1)"
            )));
        }
    }
    let id = |rev: &str| -> Result<GitObjectId, GateError> {
        let s = git_line(repo, &["rev-parse", "--verify", rev])?;
        GitObjectId::parse(&s)
            .ok_or_else(|| rejected(format!("{rev} is `{s}`, not a full object id")))
    };
    let commit = id("HEAD^{commit}")?;
    let tree = id("HEAD^{tree}")?;
    let listing = git(repo, &["ls-tree", "-r", "-z", "--full-tree", "HEAD"])?;
    let (mut paths, mut want) = (Vec::new(), Vec::new());
    for entry in listing.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let text = std::str::from_utf8(entry)
            .map_err(|_| rejected("HEAD's tree holds a non-UTF-8 path"))?;
        let (meta, path) = text
            .split_once('\t')
            .ok_or_else(|| rejected("unreadable git ls-tree line"))?;
        let mut parts = meta.split(' ');
        let (mode, kind, oid) = (parts.next(), parts.next(), parts.next().unwrap_or(""));
        if kind != Some("blob") {
            continue;
        }
        let disk = fs::symlink_metadata(repo.join(path)).map_err(|_| differs(path))?;
        if mode == Some("120000") {
            let target = fs::read_link(repo.join(path)).map_err(|_| differs(path))?;
            let got = git_with_input(
                repo,
                &["hash-object", "--stdin"],
                Some(target.as_os_str().as_encoded_bytes().to_vec()),
            )?;
            if String::from_utf8_lossy(&got).trim() != oid {
                return Err(differs(path));
            }
            continue;
        }
        if !disk.is_file() || path.contains('\n') {
            return Err(differs(path));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let executable = disk.permissions().mode() & 0o111 != 0;
            if executable != (mode == Some("100755")) {
                return Err(differs(path));
            }
        }
        paths.push(path.to_owned());
        want.push(oid.to_owned());
    }
    if !paths.is_empty() {
        let mut args = vec!["hash-object", "--"];
        args.extend(paths.iter().map(String::as_str));
        let got = git(repo, &args)?;
        let got = String::from_utf8_lossy(&got);
        let got: Vec<&str> = got.lines().collect();
        if got.len() != paths.len() {
            return Err(rejected("git hash-object returned the wrong number of ids"));
        }
        for ((path, w), g) in paths.iter().zip(&want).zip(got) {
            if w != g {
                return Err(differs(path));
            }
        }
    }
    Ok(Checkout { commit, tree })
}

// ------------------------------------------------------------------------------------------------ the recorder

fn load_gates(repo: &Path) -> Result<Vec<GateDef>, GateError> {
    let bytes = fs::read(repo.join(GATES_TOML))
        .map_err(|e| rejected(format!("cannot read {GATES_TOML}: {e}")))?;
    let rows = parse_gates(GATES_TOML, &bytes)?;
    check_registry(GATES_TOML, &rows)?;
    Ok(rows)
}

fn load_hosts(repo: &Path) -> Result<Vec<Host>, GateError> {
    let bytes = fs::read(repo.join(HOSTS_TOML))
        .map_err(|e| rejected(format!("cannot read {HOSTS_TOML}: {e}")))?;
    parse_hosts(HOSTS_TOML, &bytes)
}

/// The registered run a record goes to; several matches need an explicit `--milestone`/`--scope`.
pub fn select_run<'a>(
    row: &'a GateDef,
    milestone: Option<Milestone>,
    scope: Option<&str>,
) -> Result<&'a GateRun, GateError> {
    if let Some(owner) = &row.alias_of {
        return Err(rejected(format!(
            "gate {} is an alias of {owner}; record the owner's run",
            row.id
        )));
    }
    let matching: Vec<&GateRun> = row
        .runs
        .iter()
        .filter(|r| {
            milestone.is_none_or(|m| r.milestone == m) && scope.is_none_or(|s| r.scope == s)
        })
        .collect();
    match matching.as_slice() {
        [] => Err(rejected(format!(
            "gate {} has no matching registered run; its run bead adds the slot with --register before the first run",
            row.id
        ))),
        [one] => Ok(one),
        many => Err(rejected(format!(
            "gate {} has {} matching runs; pass --milestone and --scope",
            row.id,
            many.len()
        ))),
    }
}

fn is_bead_id(s: &str) -> bool {
    s.strip_prefix("BD-")
        .is_some_and(|n| n.len() >= 3 && n.bytes().all(|b| b.is_ascii_digit()))
}

fn read_repo_file(repo: &Path, path: &str, what: &str) -> Result<Vec<u8>, GateError> {
    let p = Path::new(path);
    if path.is_empty() || !p.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(rejected(format!(
            "{what} `{path}` is not a relative repository path"
        )));
    }
    fs::read(repo.join(p)).map_err(|e| rejected(format!("{what} `{path}`: {e}")))
}

/// A process exit as an integer: its code, or 128 + the signal number on Unix.
pub fn exit_code(status: &ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        128 + status.signal().unwrap_or(0)
    }
    #[cfg(not(unix))]
    {
        -1
    }
}

/// A fresh private directory for the check's measurement document. `create_dir` reserves the name atomically, so
/// concurrent recorders (threads of one process included) never share a measurement path.
fn fresh_measure_dir() -> Result<PathBuf, GateError> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    fresh_measure_dir_in(&std::env::temp_dir(), std::process::id(), nanos)
}

/// Reserve `<base>/fforest-gate-measure-<pid>-<nanos>-<i>` for the first free `i`; `create_dir` is the atomic
/// reservation, so two recorders reading one clock value never share a directory.
fn fresh_measure_dir_in(base: &Path, pid: u32, nanos: u128) -> Result<PathBuf, GateError> {
    for i in 0u32..1_000_000 {
        let dir = base.join(format!("fforest-gate-measure-{pid}-{nanos}-{i}"));
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(rejected(format!("{}: {e}; nothing written", dir.display())));
            }
        }
    }
    Err(rejected(
        "no unused temporary measurement directory; nothing written".to_owned(),
    ))
}

/// What the check produced.
struct Ran {
    exit: i32,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    doc: Option<Vec<u8>>,
}

/// Execute argv directly (no shell) in the repository with `FFOREST_GATE_MEASURE` set to a fresh path.
/// The executable is the operator's own `--` argv by design: the record binds that exact command
/// (§36.1 `command`), so no executable allowlist applies here (ubs rust.security.command-executable).
fn execute(repo: &Path, argv: &[String]) -> Result<Ran, GateError> {
    let dir = fresh_measure_dir()?;
    let measure = dir.join("measure.json");
    let program = if argv[0].contains('/') && Path::new(&argv[0]).is_relative() {
        repo.join(&argv[0])
    } else {
        PathBuf::from(&argv[0])
    };
    let out = Command::new(program)
        .args(&argv[1..])
        .current_dir(repo)
        .env(MEASURE_ENV, &measure)
        .stdin(Stdio::null())
        .output();
    let doc = fs::read(&measure).ok();
    // The recorder's own transient file and directory: the bytes now live in the measurement blob. A directory the
    // check filled with other files stays (remove_dir refuses a non-empty directory).
    let _ = fs::remove_file(&measure);
    let _ = fs::remove_dir(&dir);
    let out = out.map_err(|e| {
        rejected(format!(
            "cannot execute `{}`: {e}; nothing written",
            argv[0]
        ))
    })?;
    Ok(Ran {
        exit: exit_code(&out.status),
        stdout: out.stdout,
        stderr: out.stderr,
        doc,
    })
}

/// Write `bytes` at `path` unless the same bytes are there; different bytes refuse 240 (append-only).
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), GateError> {
    match fs::read(path) {
        Ok(existing) if existing == bytes => Ok(()),
        Ok(_) => Err(rejected(format!(
            "{} exists with different bytes; exports are append-only",
            path.display()
        ))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir).map_err(|e| rejected(format!("{}: {e}", dir.display())))?;
            }
            let mut f = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .map_err(|e| rejected(format!("{}: {e}", path.display())))?;
            f.write_all(bytes)
                .map_err(|e| rejected(format!("{}: {e}", path.display())))
        }
        Err(e) => Err(rejected(format!("{}: {e}", path.display()))),
    }
}

/// Write the export `<dir>/<GateRecordId>.json` append-only and return its path.
pub fn write_export(dir: &Path, id: &[u8; 32], bytes: &[u8]) -> Result<PathBuf, GateError> {
    let path = dir.join(format!("{}.json", hex(id)));
    write_new(&path, bytes)?;
    Ok(path)
}

/// The exported records of `gate` (`docs/delivery/gates/<GATE>/<64 hex>.json`), each with its GateRecordId.
pub fn exported_records(
    repo: &Path,
    gate: &str,
) -> Result<Vec<([u8; 32], GateMeasurementRecord)>, GateError> {
    let dir = repo.join(EXPORT_DIR).join(gate);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(rejected(format!("{}: {e}", dir.display()))),
    };
    let mut out = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| rejected(format!("{}: {e}", dir.display())))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(id) = name.strip_suffix(".json").and_then(unhex::<32>) else {
            continue;
        };
        let bytes = fs::read(entry.path()).map_err(|e| rejected(format!("{name}: {e}")))?;
        let rec = p8::decode(&bytes)
            .map_err(|e| e.to_string())
            .and_then(|v| record_from_json(&v))
            .map_err(|e| rejected(format!("existing export {gate}/{name} is unreadable: {e}")))?;
        out.push((id, rec));
    }
    out.sort_by_key(|(id, _)| *id);
    Ok(out)
}

/// A `xtask gate record` request.
#[derive(Debug, Clone)]
pub struct RecordRequest {
    pub repo: PathBuf,
    pub gate: String,
    pub milestone: Option<Milestone>,
    pub scope: Option<String>,
    /// The plan bead id `BD-nnn` (B3D-WP-00-15).
    pub bead: String,
    pub argv: Vec<String>,
    /// `$FFOREST_HOST`.
    pub host: Option<String>,
    /// `$FFOREST_CUSTODY_DIR` (Security gates).
    pub custody_dir: Option<PathBuf>,
    /// The running xtask executable whose SHA-256 the record binds.
    pub xtask_exe: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordOutcome {
    Written {
        id: [u8; 32],
        path: PathBuf,
        verdict: Verdict,
        run: u32,
    },
    /// An exported record already equals this run in commit, tree, outputs and measurements; nothing written.
    Existing { id: [u8; 32], path: PathBuf },
}

/// Run a gate's check under the §36.1 recorder protocol (B3D-WP-00-12) and export the record append-only.
/// Every refusal happens before anything is written.
pub fn record(req: &RecordRequest) -> Result<RecordOutcome, GateError> {
    if !is_bead_id(&req.bead) {
        return Err(rejected(format!(
            "--bead `{}` is not a plan bead id BD-nnn (B3D-WP-00-15)",
            req.bead
        )));
    }
    if req.argv.is_empty() {
        return Err(rejected("no command after `--`"));
    }
    let checkout = clean_checkout(&req.repo)?;
    let rows = load_gates(&req.repo)?;
    let row = rows.iter().find(|r| r.id == req.gate).ok_or_else(|| {
        rejected(format!(
            "gate {} has no {GATES_TOML} row; its run bead registers it with --register before the first run",
            req.gate
        ))
    })?;
    let run = select_run(row, req.milestone, req.scope.as_deref())?.clone();
    // check-lifts measures the active allowlist. Registering a future slot
    // must not let a caller label the M0 corpus as an M1 geometry run.
    if req.gate == "GATE-LIFT-01" {
        let path = crate::allowlist::ALLOWLIST_TOML;
        let bytes = read_repo_file(&req.repo, path, "lift milestone")?;
        let active = crate::allowlist::parse_allowlist(path, &bytes)
            .map_err(|e| rejected(e.to_string()))?
            .active;
        if run.milestone != active {
            return Err(rejected(format!(
                "GATE-LIFT-01 requested {} but check-lifts measures active {active}",
                run.milestone
            )));
        }
    }
    let host = resolve_host(
        &load_hosts(&req.repo)?,
        req.host.as_deref(),
        std::env::consts::OS,
        std::env::consts::ARCH,
    )?;
    if row.claim == ClaimType::Security {
        let frozen = SecurityScope::parse(&run.scope)?;
        let observed = observe_security(
            &host.id,
            &req.argv[0],
            req.custody_dir.as_deref(),
            &req.repo,
        )?;
        check_security_scope(&frozen, &observed)?;
    }
    let exe = fs::read(&req.xtask_exe).map_err(|e| {
        rejected(format!(
            "cannot read the running xtask {}: {e}",
            req.xtask_exe.display()
        ))
    })?;
    let lock = fs::read(req.repo.join("Cargo.lock"))
        .map_err(|e| rejected(format!("cannot read Cargo.lock: {e}")))?;
    let ran = execute(&req.repo, &req.argv)?;
    let doc_bytes = ran.doc.ok_or_else(|| {
        // Name what the check said: without it a check that failed before measuring (a control scratch copy that
        // could not be made, say) leaves nothing to diagnose.
        let err = String::from_utf8_lossy(&ran.stderr);
        let mut tail: Vec<&str> = err.lines().rev().filter(|l| !l.trim().is_empty()).take(5).collect();
        tail.reverse();
        rejected(format!(
            "the check wrote no measurement document at ${MEASURE_ENV}; nothing written (the check exited {}{})",
            ran.exit,
            if tail.is_empty() {
                String::new()
            } else {
                format!("; its stderr ends: {}", tail.join(" | "))
            }
        ))
    })?;
    let doc = parse_measure_doc(&doc_bytes)?;

    let mut blobs: Vec<(String, Vec<u8>)> = Vec::new();
    let mut inputs = Vec::new();
    for path in &doc.inputs {
        let bytes = read_repo_file(&req.repo, path, "measurement input")?;
        let d = blake3::hash_bytes(&bytes).0;
        blobs.push((hex(&d), bytes));
        inputs.push((path.clone(), d));
    }
    let applicability_evidence = match &doc.applicability_evidence {
        Some(path) => {
            let bytes = read_repo_file(&req.repo, path, "applicability evidence")?;
            let d = blake3::hash_bytes(&bytes).0;
            blobs.push((hex(&d), bytes));
            Some(d)
        }
        None => None,
    };
    let mut dispositions = Vec::new();
    for (kill, path) in &doc.dispositions {
        if !row.arms.contains(kill) {
            return Err(rejected(format!(
                "disposition {kill}: gate {} does not arm it",
                row.id
            )));
        }
        let bytes = read_repo_file(&req.repo, path, "kill assessment")?;
        let d = blake3::hash_domain(RECORD_DOMAIN, &bytes).0;
        blobs.push((hex(&d), bytes));
        dispositions.push((kill.clone(), d));
    }
    let execution = execution_doc(&req.argv, ran.exit, &ran.stdout, &ran.stderr);
    let outputs = blake3::hash_domain(RECORD_DOMAIN, &execution).0;
    let measurement = measurements_doc(&inputs, &doc.thresholds, &doc.controls, &doc.results);
    let measurements = blake3::hash_domain(RECORD_DOMAIN, &measurement).0;
    blobs.push((hex(&outputs), execution));
    blobs.push((hex(&measurements), measurement));
    blobs.push((hex(&blake3::hash_bytes(&lock).0), lock.clone()));

    let base = base_verdict(ran.exit, &doc.controls, &doc.results);
    let verdict = lower_verdict(base, doc.verdict, &run, applicability_evidence.is_some())?;
    if doc.synthetic && row.claim == ClaimType::Reconciliation {
        return Err(GateError {
            code: 259,
            message: format!(
                "gate {} is Reconciliation; a synthetic: true record cannot stand in a real gate",
                row.id
            ),
        });
    }

    let dir = req.repo.join(EXPORT_DIR).join(&req.gate);
    let existing = exported_records(&req.repo, &req.gate)?;
    // Idempotence (B3D-WP-00-12 (5)): the same slot at the same commit and tree with the same outputs and
    // measurements is the exported record; it is not rewritten.
    if let Some((id, _)) = existing.iter().find(|(_, r)| {
        r.milestone == run.milestone
            && r.scope == run.scope
            && r.commit == checkout.commit
            && r.tree == checkout.tree
            && r.outputs == outputs
            && r.measurements == measurements
    }) {
        return Ok(RecordOutcome::Existing {
            id: *id,
            path: dir.join(format!("{}.json", hex(id))),
        });
    }
    let run_no = 1 + existing
        .iter()
        .filter(|(_, r)| r.milestone == run.milestone && r.scope == run.scope)
        .map(|(_, r)| r.run)
        .max()
        .unwrap_or(0);
    let rec = GateMeasurementRecord {
        gate: row.id.clone(),
        definition: definition_digest(row),
        scope: run.scope.clone(),
        milestone: run.milestone,
        run: run_no,
        alpha_run: doc.alpha_run,
        command: req.argv.clone(),
        exit_code: ran.exit,
        inputs: inputs.iter().map(|(_, d)| *d).collect(),
        outputs,
        commit: checkout.commit,
        tree: checkout.tree,
        xtask_sha256: sha256::digest(&exe),
        cargo_lock_sha256: sha256::digest(&lock),
        host: host.id,
        measurements,
        n: doc.n,
        n_eff: doc.n_eff,
        synthetic: doc.synthetic,
        verdict,
        applicability_evidence,
        dispositions,
        bead: req.bead.clone(),
    };
    let bytes = encode_record(&rec);
    let id = record_id(&bytes);
    for (name, b) in &blobs {
        write_new(&dir.join("blobs").join(name), b)?;
    }
    let path = write_export(&dir, &id, &bytes)?;
    Ok(RecordOutcome::Written {
        id,
        path,
        verdict,
        run: run_no,
    })
}

// ------------------------------------------------------------------------------------------------ verification

/// Where verification finds its proof: evidence blobs by name, and files as they stood at a commit.
pub struct Proof<'a> {
    pub blob: &'a dyn Fn(&str) -> Option<Vec<u8>>,
    pub at_commit: &'a dyn Fn(&GitObjectId, &str) -> Option<Vec<u8>>,
}

fn proof_blob(
    proof: &Proof<'_>,
    name: &str,
    digest: &[u8; 32],
    what: &str,
) -> Result<Vec<u8>, GateError> {
    (proof.blob)(&hex(digest)).ok_or_else(|| {
        rejected(format!(
            "record {name}: missing proof: no {what} blob {}",
            hex(digest)
        ))
    })
}

/// Re-validate a record from its bytes and proof: its digest, the execution and measurement documents and every
/// input blob, the verdict rule, `definition` and scope against gates.toml at the record's commit (B3D-WP-00F-b),
/// and Cargo.lock at that commit. 240 on any failure; 259 for a synthetic Reconciliation record.
pub fn verify_bytes(
    name: &str,
    bytes: &[u8],
    proof: &Proof<'_>,
) -> Result<GateMeasurementRecord, GateError> {
    let value = p8::decode(bytes).map_err(|e| rejected(format!("record {name}: {e}")))?;
    let rec = record_from_json(&value).map_err(|e| rejected(format!("record {name}: {e}")))?;
    let id = hex(&record_id(bytes));
    if id != name {
        return Err(rejected(format!(
            "forged record: {name} has GateRecordId {id}"
        )));
    }
    let forged = |what: &str| rejected(format!("record {name}: forged run: {what}"));

    let exec = proof_blob(proof, name, &rec.outputs, "execution")?;
    if blake3::hash_domain(RECORD_DOMAIN, &exec).0 != rec.outputs {
        return Err(forged("the execution blob does not hash to outputs"));
    }
    let execution = decode_execution(&exec).map_err(|e| forged(&format!("execution blob: {e}")))?;
    if execution.argv != rec.command || execution.exit != rec.exit_code {
        return Err(forged(
            "the execution blob's argv or exit differs from the record",
        ));
    }

    let meas = proof_blob(proof, name, &rec.measurements, "measurement")?;
    if blake3::hash_domain(RECORD_DOMAIN, &meas).0 != rec.measurements {
        return Err(forged("the measurement blob does not hash to measurements"));
    }
    let measured =
        decode_measurements(&meas).map_err(|e| forged(&format!("measurement blob: {e}")))?;
    if measured.inputs.iter().map(|(_, d)| *d).collect::<Vec<_>>() != rec.inputs {
        return Err(forged(
            "the measurement blob's inputs differ from the record",
        ));
    }
    let plain_blob = |d: &[u8; 32], what: &str| -> Result<(), GateError> {
        let b = proof_blob(proof, name, d, what)?;
        if blake3::hash_bytes(&b).0 != *d {
            return Err(forged(&format!(
                "{what} blob {} does not hash to its name",
                hex(d)
            )));
        }
        Ok(())
    };
    for (path, d) in &measured.inputs {
        plain_blob(d, &format!("input `{path}`"))?;
    }
    if let Some(d) = &rec.applicability_evidence {
        plain_blob(d, "applicability evidence")?;
    }
    for (kill, d) in &rec.dispositions {
        let b = proof_blob(proof, name, d, &format!("{kill} assessment"))?;
        if blake3::hash_domain(RECORD_DOMAIN, &b).0 != *d {
            return Err(forged(&format!(
                "{kill} assessment blob does not hash to its name"
            )));
        }
    }

    let at = rec.commit.hex();
    let gates = (proof.at_commit)(&rec.commit, GATES_TOML).ok_or_else(|| {
        rejected(format!(
            "record {name}: {GATES_TOML} is absent at commit {at}"
        ))
    })?;
    let rows = parse_gates(&format!("{GATES_TOML}@{at}"), &gates)?;
    let row = rows.iter().find(|r| r.id == rec.gate).ok_or_else(|| {
        rejected(format!(
            "record {name}: gate {} has no row at commit {at}",
            rec.gate
        ))
    })?;
    if definition_digest(row) != rec.definition {
        return Err(rejected(format!(
            "record {name}: wrong definition: it matches no {} row at commit {at}",
            rec.gate
        )));
    }
    let run = row
        .runs
        .iter()
        .find(|r| r.milestone == rec.milestone && r.scope == rec.scope)
        .ok_or_else(|| {
            rejected(format!(
                "record {name}: wrong scope: ({}, {}) is not a registered run at commit {at}",
                rec.milestone, rec.scope
            ))
        })?;
    if row.claim == ClaimType::Security && SecurityScope::parse(&rec.scope)?.host != rec.host {
        return Err(rejected(format!(
            "record {name}: wrong scope: the Security tuple names another host"
        )));
    }
    let base = base_verdict(rec.exit_code, &measured.controls, &measured.results);
    lower_verdict(
        base,
        Some(rec.verdict),
        run,
        rec.applicability_evidence.is_some(),
    )
    .map_err(|e| {
        rejected(format!(
            "record {name}: verdict {}: {}",
            rec.verdict, e.message
        ))
    })?;
    let lock = (proof.at_commit)(&rec.commit, "Cargo.lock").ok_or_else(|| {
        rejected(format!(
            "record {name}: Cargo.lock is absent at commit {at}"
        ))
    })?;
    if sha256::digest(&lock) != rec.cargo_lock_sha256 {
        return Err(rejected(format!(
            "record {name}: cargo_lock_sha256 differs from Cargo.lock at commit {at}"
        )));
    }
    if rec.synthetic && row.claim == ClaimType::Reconciliation {
        return Err(GateError {
            code: 259,
            message: format!(
                "record {name}: gate {} is Reconciliation and the record is synthetic",
                rec.gate
            ),
        });
    }
    Ok(rec)
}

/// `xtask gate verify <record.json>`: [`verify_bytes`] with blobs beside the record and git at its repository.
pub fn verify_record(path: &Path) -> Result<GateMeasurementRecord, GateError> {
    let bytes = fs::read(path).map_err(|e| rejected(format!("{}: {e}", path.display())))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_suffix(".json"))
        .ok_or_else(|| {
            rejected(format!(
                "{} is not a <GateRecordId>.json export",
                path.display()
            ))
        })?;
    let dir = match path.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let repo = repo_root(&dir)?;
    let blobs = dir.join("blobs");
    let blob = |n: &str| fs::read(blobs.join(n)).ok();
    let at_commit =
        |c: &GitObjectId, p: &str| git(&repo, &["show", &format!("{}:{p}", c.hex())]).ok();
    let rec = verify_bytes(
        name,
        &bytes,
        &Proof {
            blob: &blob,
            at_commit: &at_commit,
        },
    )?;
    let under = fs::canonicalize(&dir)
        .ok()
        .and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()));
    if under.as_deref() != Some(rec.gate.as_str()) {
        return Err(rejected(format!(
            "record {name} for {} is not under {EXPORT_DIR}/{}/",
            rec.gate, rec.gate
        )));
    }
    Ok(rec)
}

// ------------------------------------------------------------------------------------------------ closure

/// One `xtask gate closure` line: a registered run of the milestone, closed or open under §36.1's closure rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureLine {
    pub gate: String,
    pub milestone: Milestone,
    pub scope: String,
    pub closed: bool,
    pub record: Option<[u8; 32]>,
    pub run: Option<u32>,
    pub verdict: Option<Verdict>,
    pub why: String,
}

impl ClosureLine {
    pub fn to_json(&self) -> J {
        J::object([
            ("gate", J::str(&self.gate)),
            ("milestone", J::str(self.milestone.name())),
            ("record", self.record.map_or(J::Null, |id| J::str(hex(&id)))),
            ("run", self.run.map_or(J::Null, |r| J::Int(i128::from(r)))),
            ("scope", J::str(&self.scope)),
            ("state", J::str(if self.closed { "closed" } else { "open" })),
            ("verdict", J::opt_str(self.verdict.map(Verdict::name))),
            ("why", J::str(&self.why)),
        ])
    }
}

type RecordsOf<'a> = dyn Fn(&str) -> Result<Vec<([u8; 32], GateMeasurementRecord)>, GateError> + 'a;
type VerifyOf<'a> = dyn Fn(&str, &[u8; 32]) -> Result<(), GateError> + 'a;

/// The closure rule over registered runs (aliases carry none): only Pass, NotApplicable with predeclared
/// applicability and evidence, or (outside BD-007) Fail with a fired kill and verified fallback closes a run; Pending
/// and Indeterminate stay open. The latest record (highest run) of each slot decides; a record that fails
/// verification keeps its run open. 240 only for a record the rule cannot read.
pub fn closure_lines(
    rows: &[GateDef],
    milestone: Milestone,
    records_of: &RecordsOf<'_>,
    verify: &VerifyOf<'_>,
) -> Result<Vec<ClosureLine>, GateError> {
    let mut lines = Vec::new();
    for row in rows.iter().filter(|r| r.alias_of.is_none()) {
        let records = records_of(&row.id)?;
        for run in row.runs.iter().filter(|r| r.milestone == milestone) {
            let latest = records
                .iter()
                .filter(|(_, r)| r.milestone == run.milestone && r.scope == run.scope)
                .max_by_key(|(_, r)| r.run);
            let mut line = ClosureLine {
                gate: row.id.clone(),
                milestone,
                scope: run.scope.clone(),
                closed: false,
                record: latest.map(|(id, _)| *id),
                run: latest.map(|(_, r)| r.run),
                verdict: latest.map(|(_, r)| r.verdict),
                why: String::new(),
            };
            let Some((id, rec)) = latest else {
                line.why = "no exported record".to_owned();
                lines.push(line);
                continue;
            };
            let name = hex(id);
            let closes = match rec.verdict {
                Verdict::Pass => true,
                Verdict::NotApplicable => {
                    if run.applicability.is_none() || rec.applicability_evidence.is_none() {
                        return Err(rejected(format!(
                            "record {name} ({}): NotApplicable without predeclared applicability and evidence",
                            row.id
                        )));
                    }
                    true
                }
                Verdict::Fail => {
                    if rec.dispositions.is_empty() {
                        return Err(rejected(format!(
                            "record {name} ({}): Fail with no fired kill",
                            row.id
                        )));
                    }
                    line.why =
                        "kill fired; its fallback is verified outside BD-007 (BD-733)".to_owned();
                    false
                }
                Verdict::Pending | Verdict::Indeterminate => {
                    line.why = format!("{} keeps the run open", rec.verdict);
                    false
                }
            };
            if closes {
                match verify(&row.id, id) {
                    Ok(()) => {
                        line.closed = true;
                        line.why = format!("{} record verifies", rec.verdict);
                    }
                    Err(e) => line.why = format!("record fails verification: {e}"),
                }
            }
            lines.push(line);
        }
    }
    Ok(lines)
}

/// `xtask gate closure --milestone <M>` over a repository's gates.toml and exports.
pub fn closure(repo: &Path, milestone: Milestone) -> Result<Vec<ClosureLine>, GateError> {
    let rows = load_gates(repo)?;
    let records_of = |gate: &str| exported_records(repo, gate);
    let verify = |gate: &str, id: &[u8; 32]| {
        verify_record(
            &repo
                .join(EXPORT_DIR)
                .join(gate)
                .join(format!("{}.json", hex(id))),
        )
        .map(|_| ())
    };
    closure_lines(&rows, milestone, &records_of, &verify)
}

// ------------------------------------------------------------------------------------------------ registration

/// What `--register` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterOutcome {
    Inserted,
    RunsAppended(Vec<GateRun>),
}

/// Merge one row into the registry (B3D-WP-00F-a): insert a new row, or append new run slots to a registered one
/// whose other fields are equal. Refuses 240 for a duplicate (byte-equal row, or nothing new), a field change, an
/// insert after the gate's first run, or a change to a slot with an exported record. Existing slots are kept.
pub fn merge_row(
    existing: &[GateDef],
    row: &GateDef,
    gate_has_run: bool,
    slot_has_record: &dyn Fn(&GateRun) -> bool,
) -> Result<(Vec<GateDef>, RegisterOutcome), GateError> {
    let ctx = format!("--register gate {}", row.id);
    let mut incoming = row.clone();
    incoming.runs.sort_by(|a, b| a.slot().cmp(&b.slot()));
    check_registry("row", std::slice::from_ref(&incoming)).or_else(|e| {
        // Alone, an alias row cannot resolve its owner; every other row rule must hold.
        if incoming.alias_of.is_some() && e.message.contains("field alias_of") {
            Ok(())
        } else {
            Err(e)
        }
    })?;
    let mut rows = existing.to_vec();
    let outcome = match rows.iter().position(|r| r.id == row.id) {
        None => {
            if gate_has_run {
                return Err(rejected(format!(
                    "{ctx}: late row: the gate has exported records but no row; an insert after the first run refuses"
                )));
            }
            rows.push(incoming);
            rows.sort_by(|a, b| a.id.cmp(&b.id));
            RegisterOutcome::Inserted
        }
        Some(i) => {
            let old = &rows[i];
            if to_toml(std::slice::from_ref(old)) == to_toml(std::slice::from_ref(&incoming)) {
                return Err(rejected(format!(
                    "{ctx}: duplicate row: it is registered byte for byte"
                )));
            }
            let fields = [
                ("claim", old.claim == incoming.claim),
                ("owner", old.owner == incoming.owner),
                ("threshold", old.threshold == incoming.threshold),
                ("alias_of", old.alias_of == incoming.alias_of),
                ("arms", old.arms == incoming.arms),
                ("alpha", old.alpha == incoming.alpha),
                (
                    "operating_curve",
                    old.operating_curve == incoming.operating_curve,
                ),
            ];
            if let Some((field, _)) = fields.iter().find(|(_, same)| !same) {
                return Err(rejected(format!(
                    "{ctx} field {field}: a registered row's fields cannot change; --register only appends run slots"
                )));
            }
            let mut runs = old.runs.clone();
            let mut added = Vec::new();
            for run in incoming.runs {
                match runs.iter().position(|r| r.slot() == run.slot()) {
                    Some(j) if runs[j] == run => {}
                    Some(j) => {
                        if slot_has_record(&runs[j]) {
                            return Err(rejected(format!(
                                "{ctx}: run slot ({}, {}) has an exported record; changing it refuses",
                                run.milestone, run.scope
                            )));
                        }
                        runs[j] = run.clone();
                        added.push(run);
                    }
                    None => {
                        runs.push(run.clone());
                        added.push(run);
                    }
                }
            }
            if added.is_empty() {
                return Err(rejected(format!(
                    "{ctx}: duplicate row: every slot it names is registered (--register keeps existing slots)"
                )));
            }
            runs.sort_by(|a, b| a.slot().cmp(&b.slot()));
            rows[i].runs = runs;
            RegisterOutcome::RunsAppended(added)
        }
    };
    check_registry(GATES_TOML, &rows)?;
    Ok((rows, outcome))
}

/// `xtask::gates::register`: merge `row` into the gates.toml at `gates_toml` and rewrite it canonically. The
/// repository root (for the gate's exported records) is the directory above `registries/`.
pub fn register(gates_toml: &Path, row: &GateDef) -> Result<RegisterOutcome, GateError> {
    let bytes =
        fs::read(gates_toml).map_err(|e| rejected(format!("{}: {e}", gates_toml.display())))?;
    let rows = parse_gates(GATES_TOML, &bytes)?;
    check_registry(GATES_TOML, &rows)?;
    let repo = gates_toml.parent().and_then(Path::parent).ok_or_else(|| {
        rejected(format!(
            "{} is not <repo>/{GATES_TOML}",
            gates_toml.display()
        ))
    })?;
    let records = exported_records(repo, &row.id)?;
    let slot_has_record = |run: &GateRun| {
        records
            .iter()
            .any(|(_, r)| r.milestone == run.milestone && r.scope == run.scope)
    };
    let (rows, outcome) = merge_row(&rows, row, !records.is_empty(), &slot_has_record)?;
    let tmp = gates_toml.with_extension("toml.register-tmp");
    fs::write(&tmp, to_toml(&rows)).map_err(|e| rejected(format!("{}: {e}", tmp.display())))?;
    fs::rename(&tmp, gates_toml).map_err(|e| rejected(format!("{}: {e}", gates_toml.display())))?;
    Ok(outcome)
}

/// `xtask gate record <GATE> --register <row.toml>`: the file holds exactly one FMT-GATE-1 row whose id is GATE.
pub fn register_file(
    repo: &Path,
    gate: &str,
    row_file: &Path,
) -> Result<RegisterOutcome, GateError> {
    let bytes = fs::read(row_file).map_err(|e| rejected(format!("{}: {e}", row_file.display())))?;
    let label = row_file.display().to_string();
    let rows = parse_gates(&label, &bytes)?;
    let [row] = rows.as_slice() else {
        return Err(rejected(format!(
            "{label}: holds {} [[gate]] rows; --register takes exactly one",
            rows.len()
        )));
    };
    if row.id != gate {
        return Err(rejected(format!(
            "{label}: gate {} field id: --register names {gate}",
            row.id
        )));
    }
    register(&repo.join(GATES_TOML), row)
}

// ------------------------------------------------------------------------------------------------ CLI

pub const USAGE: &str = "\
usage: xtask gate record <GATE> [--milestone M] [--scope S] --bead BD-nnn [--repo DIR] -- <argv...>
       xtask gate record <GATE> --register <row.toml> [--repo DIR]
       xtask gate verify <record.json>
       xtask gate closure --milestone M [--repo DIR]
       xtask gate seed [--plan PATH]
       xtask gate check [--repo DIR]
";

fn usage(message: &str) -> u8 {
    eprint!("xtask gate: {message}\n{USAGE}");
    2
}

fn refused(e: &GateError) -> u8 {
    eprintln!("{e}");
    8
}

fn default_repo(flag: Option<&String>) -> Result<PathBuf, GateError> {
    match flag {
        Some(dir) => Ok(PathBuf::from(dir)),
        None => repo_root(Path::new(".")),
    }
}

/// Option values from `args`; returns None when an option lacks its value or is unknown.
fn options<'a>(args: &'a [String], allowed: &[&str]) -> Option<BTreeMap<&'a str, &'a String>> {
    let mut out = BTreeMap::new();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if !allowed.contains(&flag.as_str()) {
            return None;
        }
        out.insert(flag.as_str(), it.next()?);
    }
    Some(out)
}

/// `xtask gate …`; returns the process exit code (0, 2 usage, 8 refusal).
pub fn command(args: &[String]) -> u8 {
    match args.first().map(String::as_str) {
        Some("record") => record_command(&args[1..]),
        Some("verify") => match &args[1..] {
            [path] => match verify_record(Path::new(path)) {
                Ok(rec) => {
                    println!(
                        "gate verify: ok: {} {} run {} {} ({})",
                        rec.gate, rec.milestone, rec.run, rec.verdict, path
                    );
                    0
                }
                Err(e) => refused(&e),
            },
            _ => usage("verify takes one <record.json>"),
        },
        Some("closure") => {
            let Some(opts) = options(&args[1..], &["--milestone", "--repo"]) else {
                return usage("bad closure options");
            };
            let Some(m) = opts.get("--milestone").and_then(|m| Milestone::parse(m)) else {
                return usage("closure needs --milestone M0…M4");
            };
            match default_repo(opts.get("--repo").copied()).and_then(|repo| closure(&repo, m)) {
                Ok(lines) => {
                    for line in lines {
                        println!("{}", String::from_utf8_lossy(&p8_bytes(&line.to_json())));
                    }
                    0
                }
                Err(e) => refused(&e),
            }
        }
        Some("seed") => {
            let Some(opts) = options(&args[1..], &["--plan"]) else {
                return usage("bad seed options");
            };
            let plan = opts
                .get("--plan")
                .map_or("COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md", |p| p.as_str());
            let text = match fs::read_to_string(plan) {
                Ok(t) => t,
                Err(e) => return refused(&rejected(format!("{plan}: {e}"))),
            };
            match seed::seed(&text) {
                Ok(rows) => {
                    print!("{}", String::from_utf8_lossy(&to_toml(&rows)));
                    0
                }
                Err(e) => refused(&rejected(format!("{plan}: {e}"))),
            }
        }
        Some("check") => {
            let Some(opts) = options(&args[1..], &["--repo"]) else {
                return usage("bad check options");
            };
            // A format check reads two files and needs no git: under a build runner the tree may arrive
            // without `.git`, so the default is the current directory, not the git top level.
            let repo = opts
                .get("--repo")
                .map_or_else(|| PathBuf::from("."), PathBuf::from);
            let checked = load_gates(&repo).and_then(|rows| Ok((rows, load_hosts(&repo)?)));
            match checked {
                Ok((rows, hosts)) => {
                    println!(
                        "gate check: ok: {} gates, {} hosts",
                        rows.len(),
                        hosts.len()
                    );
                    0
                }
                Err(e) => refused(&e),
            }
        }
        _ => usage("expected record, verify, closure, seed or check"),
    }
}

fn record_command(args: &[String]) -> u8 {
    let Some((gate, rest)) = args.split_first() else {
        return usage("record needs <GATE>");
    };
    let (opts, argv) = match rest.iter().position(|a| a == "--") {
        Some(i) => (&rest[..i], &rest[i + 1..]),
        None => (rest, &rest[rest.len()..]),
    };
    let Some(opts) = options(
        opts,
        &["--milestone", "--scope", "--bead", "--repo", "--register"],
    ) else {
        return usage("bad record options");
    };
    let repo = match default_repo(opts.get("--repo").copied()) {
        Ok(r) => r,
        Err(e) => return refused(&e),
    };
    if let Some(row_file) = opts.get("--register") {
        if opts.len() > 1 + usize::from(opts.contains_key("--repo")) || !argv.is_empty() {
            return usage("--register takes only [--repo DIR]");
        }
        return match register_file(&repo, gate, Path::new(row_file.as_str())) {
            Ok(RegisterOutcome::Inserted) => {
                println!("gate register: inserted {gate}; commit {GATES_TOML} before recording");
                0
            }
            Ok(RegisterOutcome::RunsAppended(runs)) => {
                let slots: Vec<String> = runs
                    .iter()
                    .map(|r| format!("({}, {})", r.milestone, r.scope))
                    .collect();
                println!(
                    "gate register: {gate} slots appended: {}; commit {GATES_TOML} before recording",
                    slots.join(", ")
                );
                0
            }
            Err(e) => refused(&e),
        };
    }
    let milestone = match opts.get("--milestone") {
        Some(m) => match Milestone::parse(m) {
            Some(m) => Some(m),
            None => return usage("--milestone takes M0…M4"),
        },
        None => None,
    };
    let Some(bead) = opts.get("--bead") else {
        return usage("record needs --bead BD-nnn");
    };
    if argv.is_empty() {
        return usage("record needs `-- <argv...>`");
    }
    let xtask_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => return refused(&rejected(format!("cannot locate the running xtask: {e}"))),
    };
    let req = RecordRequest {
        repo,
        gate: gate.clone(),
        milestone,
        scope: opts.get("--scope").map(|s| (*s).clone()),
        bead: (*bead).clone(),
        argv: argv.to_vec(),
        host: std::env::var(HOST_ENV).ok(),
        custody_dir: std::env::var_os(CUSTODY_ENV).map(PathBuf::from),
        xtask_exe,
    };
    match record(&req) {
        Ok(RecordOutcome::Written {
            id,
            path,
            verdict,
            run,
        }) => {
            println!(
                "gate record: {gate} run {run} {verdict} {} ({})",
                hex(&id),
                path.display()
            );
            0
        }
        Ok(RecordOutcome::Existing { id, path }) => {
            println!(
                "gate record: {gate} duplicate of exported record {} ({}); nothing written",
                hex(&id),
                path.display()
            );
            0
        }
        Err(e) => refused(&e),
    }
}

#[cfg(test)]
mod tests;
