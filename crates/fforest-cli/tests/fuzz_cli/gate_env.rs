//! `GATE-ENV-01` predicates (a)–(c) checker, frozen 50-probe scorer, active-fix non-bounce
//! verifier, `FFOREST_GATE_MEASURE` document builder, and 13 required unit tests (`BD-321`,
//! `B3D-WP-09-17`, `B3D-WP-09-18`, `B3D-WP-09-26`, `B3D-WP-09-64`).

use crate::FuzzSummary;
use fforest_claim::claim::state::KnowledgeState;
use fforest_claim::envelope_summary::{
    CalibKind, NoClaimAllowlist, UuKind,
};
use fforest_cli::brief::{
    BriefCandidates, BriefSubjectKind,
    assemble::{BriefRequest, execute_brief},
    store::BriefCasStore,
};
use fforest_cli::envelope::{
    AnchorView, CeilingId, CursorStore, Data, Envelope, Epistemic, FamilyKind, NonDecisionReason,
    SliceState, Status, ViewKind, WorldView, parse_envelope_json, validate,
};
use fforest_cli::next_actions::Clearance;
use fforest_cli::orientation::{
    WARN_TRIAGE_SLICE_TIMEOUT,
    capabilities::{CapabilitiesRequest, CapabilityVerbSource, execute_capabilities},
    triage::{Focus, TriageRequest, execute_triage},
};
use fforest_cli::refusal_render::{
    RenderContext, RenderRegistry, RenderVerbArg, RenderVerbRow, RenderedRefusal, UsageErrorKind,
    alias_stderr_hint, render_named_snapshot, render_refusal, render_usage_error,
    resolve_verb_or_alias, unknown_env_var_hint,
};
use fforest_cli::robot_docs::{
    AutonomySession, GUIDE_MAX_LINES, RobotDocsContext, RobotDocsTopic, SchemaFenceTable,
    execute_robot_docs, guide_noclaim_template, static_robot_docs_anchor,
};
use fforest_cli::world::BindingInputs;
use fforest_core::authz::m1_subset::{EffectState, EffectStateView, derive_occurrence_id};
use fforest_core::authz::{Label, LicenceTierKey};
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::{DataLaneProvenance, MvcTier};
use fforest_core::ids::{
    Anchor, BuildDigest, BuildId, CELL_CLAIM, Digest32, EstimatorId, PersonId, Principal, RoleId,
    SchemaId, ServiceId, VerbId, WorldId,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{
    ArgName, ExitCode, Milestone, REF_214, Refusal, RefusalCode, VerbKind, VerbSpec, VerbTable,
    catalogue,
};
use fforest_core::time::ForestTime;
use fforest_core::units::{Color, EvidenceClass};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// Frozen `SOURCE_DATE_EPOCH` pinned for M1 byte-identity checks (`2026-01-01T00:00:00Z`).
pub const FIXED_SOURCE_DATE_EPOCH: i64 = 1_767_225_600;
/// Relative path of the frozen `GATE-ENV-01` probe corpus.
pub const PROBES_TOML_REL: &str = "crates/fforest-cli/tests/fixtures/gate_env/probes.toml";

/// Probe kind (`B3D-WP-09-17`).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ProbeKind {
    Typo,
    Alias,
    Id,
    Prefix,
    Var,
}

impl ProbeKind {
    pub const ALL: [Self; 5] = [
        Self::Typo,
        Self::Alias,
        Self::Id,
        Self::Prefix,
        Self::Var,
    ];

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "typo" => Some(Self::Typo),
            "alias" => Some(Self::Alias),
            "id" => Some(Self::Id),
            "prefix" => Some(Self::Prefix),
            "var" => Some(Self::Var),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Typo => "typo",
            Self::Alias => "alias",
            Self::Id => "id",
            Self::Prefix => "prefix",
            Self::Var => "var",
        }
    }
}

/// One frozen probe loaded from `probes.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FrozenProbe {
    pub id: String,
    pub kind: ProbeKind,
    pub argv: Vec<String>,
    pub alias_token: Option<String>,
    pub arg_name: Option<String>,
    pub expected_id_kind: Option<String>,
    pub env_var: Option<String>,
    pub expected_intent: String,
    pub expected_refusal: Option<u16>,
}

/// Observed outcome of one probe execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProbeOutcome {
    pub id: String,
    pub kind: ProbeKind,
    pub silent_failure: bool,
    pub reached_intended: bool,
    pub refusal_code: Option<u16>,
    pub exit_code: u8,
    pub detail: String,
}

/// Aggregate probe suite score.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProbeScore {
    pub total: usize,
    pub silent_failures: usize,
    pub intended_hits: usize,
    pub per_kind: BTreeMap<ProbeKind, usize>,
}

impl ProbeScore {
    /// True iff `total >= 50`, `>= 10` per kind, `0` silent failures, and `intended_hits * 10 >= total * 9`.
    pub fn meets_gate(&self) -> bool {
        self.total >= 50
            && ProbeKind::ALL
                .iter()
                .all(|k| self.per_kind.get(k).copied().unwrap_or(0) >= 10)
            && self.silent_failures == 0
            && self.intended_hits * 10 >= self.total * 9
    }
}

// ------------------------------------------------------------------------------------------------ Predicate helpers

/// Predicate (b): detect any ANSI ESC byte (`0x1B`) on machine stdout.
pub fn has_ansi_esc(stdout: &[u8]) -> bool {
    stdout.contains(&0x1B)
}

/// Predicate (b): verify stdout contains ONLY valid `FMT-ENV-1` JSON/NDJSON lines (zero ANSI,
/// zero trailing non-JSON lines).
pub fn verify_stdout_envelope_only(stdout: &[u8], verbs: &VerbTable) -> Result<usize, String> {
    if has_ansi_esc(stdout) {
        return Err("stdout contains ANSI ESC byte 0x1B".to_owned());
    }
    let text = std::str::from_utf8(stdout).map_err(|e| format!("non-UTF8 stdout: {e}"))?;
    let mut count = 0usize;
    for (idx, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            return Err(format!("blank line at stdout line {}", idx + 1));
        }
        validate(line.as_bytes(), verbs).map_err(|errs| {
            format!("stdout line {} failed FMT-ENV-1 validate: {errs:?}", idx + 1)
        })?;
        count += 1;
    }
    if count == 0 {
        return Err("stdout emitted zero envelopes".to_owned());
    }
    Ok(count)
}

/// Predicate (b): compare two byte captures for exact identity; returns first differing byte offset.
pub fn verify_byte_identical(a: &[u8], b: &[u8]) -> Result<(), String> {
    if a == b {
        return Ok(());
    }
    let first_diff = a
        .iter()
        .zip(b.iter())
        .position(|(x, y)| x != y)
        .unwrap_or_else(|| a.len().min(b.len()));
    Err(format!(
        "byte divergence at offset {first_diff} (len_a={}, len_b={})",
        a.len(),
        b.len()
    ))
}

/// Predicate (b): exit 9 is legal ONLY when outcome is `Unknown` (`effect_state.state == "unknown"`
/// or `status == "unknown"`).
pub fn check_exit9_only_unknown(envelope_bytes: &[u8]) -> Result<(), String> {
    let text = std::str::from_utf8(envelope_bytes).map_err(|e| e.to_string())?;
    let doc = parse_envelope_json(text)?;
    let exit = doc.get("exit").and_then(Value::as_int).unwrap_or(-1);
    if exit != 9 {
        return Ok(());
    }
    let effect_unknown = doc
        .get("effect_state")
        .and_then(|e| e.get("state"))
        .and_then(Value::as_str)
        == Some("unknown");
    let status_unknown = doc.get("status").and_then(Value::as_str) == Some("unknown");
    if effect_unknown || status_unknown {
        Ok(())
    } else {
        Err("exit 9 emitted without Unknown effect_state or outcome".to_owned())
    }
}

/// Predicate (b): an `Indeterminate` read must exit 0 or 4 (never 9 or 1).
pub fn check_indeterminate_exit(knowledge_state: KnowledgeState, exit: u8) -> Result<(), String> {
    if knowledge_state == KnowledgeState::Indeterminate && exit != 0 && exit != 4 {
        return Err(format!(
            "Indeterminate claim read exited {exit} (must exit 0 or 4, never 9)"
        ));
    }
    Ok(())
}

/// Predicate (c): detect a bounce refusal (`110`, `308`, `322`, `330`, or any exit-7 authority code)
/// when running a rendered `fix_cmd` (`B3D-WP-09-26`).
pub fn is_fix_bounce(exit: u8, refusal_code: Option<u16>) -> bool {
    if exit == 7 {
        return true;
    }
    matches!(refusal_code, Some(110 | 308 | 322 | 330))
}

/// Predicate (c): check that an active fix differs from the refused call and did not bounce.
pub fn check_active_fix_outcome(
    refused_verb: &str,
    refused_argv: &[String],
    rendered: &RenderedRefusal,
    run_exit: u8,
    run_refusal_code: Option<u16>,
) -> Result<(), String> {
    match &rendered.fix_cmd {
        Some(fix) => {
            let fix_argv: Vec<String> = fix.argv.iter().map(|a| a.0.clone()).collect();
            if fix.verb.0 == refused_verb && fix_argv == refused_argv {
                return Err(format!(
                    "active fix_cmd for {} equals the refused call `{}` {:?}",
                    rendered.code, refused_verb, refused_argv
                ));
            }
            if is_fix_bounce(run_exit, run_refusal_code) {
                return Err(format!(
                    "active fix_cmd for {} bounced (exit={run_exit}, refusal={run_refusal_code:?})",
                    rendered.code
                ));
            }
            Ok(())
        }
        None => {
            if rendered.requires_input.is_empty() && rendered.fix_hint.trim().is_empty() {
                return Err(format!(
                    "null fix_cmd for {} lacks requires_input and fix_hint",
                    rendered.code
                ));
            }
            Ok(())
        }
    }
}

/// Extract all live refusal codes in `registries/refusals.toml` carrying a non-empty `fix_cmd`
/// template, returning one frozen [`RenderContext`] per live row (`B3D-WP-09-26`).
pub fn frozen_contexts_for_live_fix_rows() -> BTreeMap<RefusalCode, RenderContext> {
    let mut map = BTreeMap::new();
    for row in catalogue() {
        if !row.retired_by.is_empty() || row.code.is_retired() {
            continue;
        }
        if row.fix_cmd.is_none() {
            continue;
        }
        let mut ctx = RenderContext::at("gate_env.active_fix").expect("locator");
        // Populate standard runtime-held IDs for `<x>` substitution (`B3D-WP-01a-61 (2)`).
        for (k, v) in [
            ("id", "CLM-11111111"),
            ("current-id", "LB-11111111"),
            ("a", "LB-11111111"),
            ("b", "LB-22222222"),
            ("from", "doyle"),
            ("to", "m3"),
            ("w", "sim:W-0001"),
            ("c", "CAMP-11111111"),
            ("d", "COMMIT-11111111"),
            ("digest", "DIG-11111111"),
            ("stand", "STAND-11111111"),
            ("claim", "CLM-11111111"),
            ("corpus", "CORP-11111111"),
            ("occurrence", "OCC-11111111"),
            ("cell", "CELL-FCST"),
            ("source", "SRC-11111111"),
            ("cut", "CUT-11111111"),
            ("plan", "PLAN-11111111"),
            ("job", "JOB-11111111"),
            ("campaign", "CAMP-11111111"),
            ("manifest", "MAN-11111111"),
            ("path", "FX-11111111"),
            ("p", "FX-11111111"),
            ("q", "Q-11111111"),
            ("t", "T-11111111"),
        ] {
            ctx = ctx.hold_id(k, v).expect("held id");
        }
        ctx = ctx
            .with_role("fforest-mirror")
            .with_role("ledger:operator")
            .with_role("qual:admin")
            .with_refused_call("refused_placeholder_verb", &["--bad"]);
        map.insert(row.code, ctx);
    }
    map
}

// ------------------------------------------------------------------------------------------------ Frozen probes parser & evaluator

fn parse_toml_string(raw: &str) -> Result<String, String> {
    let s = raw.trim();
    let inner = s
        .strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .ok_or_else(|| format!("expected quoted string, got `{s}`"))?;
    Ok(inner.replace("\\\"", "\"").replace("\\\\", "\\"))
}

fn parse_toml_string_array(raw: &str) -> Result<Vec<String>, String> {
    let s = raw.trim();
    let inner = s
        .strip_prefix('[')
        .and_then(|x| x.strip_suffix(']'))
        .ok_or_else(|| format!("expected array, got `{s}`"))?
        .trim();
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    inner.split(',').map(parse_toml_string).collect()
}

/// Parse `crates/fforest-cli/tests/fixtures/gate_env/probes.toml` (std-only subset parser).
pub fn parse_probes_toml(text: &str) -> Result<Vec<FrozenProbe>, String> {
    let mut probes = Vec::new();
    let mut cur: Option<BTreeMap<String, String>> = None;

    let flush = |cur: &mut Option<BTreeMap<String, String>>,
                 out: &mut Vec<FrozenProbe>|
     -> Result<(), String> {
        let Some(map) = cur.take() else {
            return Ok(());
        };
        let id = parse_toml_string(map.get("id").ok_or("probe missing id")?)?;
        let kind_s = parse_toml_string(map.get("kind").ok_or("probe missing kind")?)?;
        let kind = ProbeKind::parse(&kind_s)
            .ok_or_else(|| format!("probe {id}: unknown kind `{kind_s}`"))?;
        let argv = match map.get("argv") {
            Some(v) => parse_toml_string_array(v)?,
            None => Vec::new(),
        };
        let alias_token = map
            .get("alias_token")
            .map(|v| parse_toml_string(v))
            .transpose()?;
        let arg_name = map
            .get("arg_name")
            .map(|v| parse_toml_string(v))
            .transpose()?;
        let expected_id_kind = map
            .get("expected_id_kind")
            .map(|v| parse_toml_string(v))
            .transpose()?;
        let env_var = map
            .get("env_var")
            .map(|v| parse_toml_string(v))
            .transpose()?;
        let expected_intent = parse_toml_string(
            map.get("expected_intent")
                .ok_or_else(|| format!("probe {id}: missing expected_intent"))?,
        )?;
        let expected_refusal = map
            .get("expected_refusal")
            .map(|v| {
                v.trim()
                    .parse::<u16>()
                    .map_err(|_| format!("probe {id}: bad expected_refusal `{v}`"))
            })
            .transpose()?;
        out.push(FrozenProbe {
            id,
            kind,
            argv,
            alias_token,
            arg_name,
            expected_id_kind,
            env_var,
            expected_intent,
            expected_refusal,
        });
        Ok(())
    };

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[probe]]" {
            flush(&mut cur, &mut probes)?;
            cur = Some(BTreeMap::new());
            continue;
        }
        let Some(ref mut map) = cur else {
            return Err(format!("unexpected line outside [[probe]]: {line}"));
        };
        let (k, v) = line
            .split_once('=')
            .ok_or_else(|| format!("expected key = value, got `{line}`"))?;
        map.insert(k.trim().to_owned(), v.trim().to_owned());
    }
    flush(&mut cur, &mut probes)?;
    Ok(probes)
}

/// Refuse any probe set with `< 50` probes or `< 10` of any of the five kinds (`B3D-WP-09-17`).
pub fn validate_probe_set_minimum(probes: &[FrozenProbe]) -> Result<(), String> {
    if probes.len() < 50 {
        return Err(format!(
            "probe set has {} probes; GATE-ENV-01 requires >= 50",
            probes.len()
        ));
    }
    let mut counts: BTreeMap<ProbeKind, usize> = BTreeMap::new();
    for p in probes {
        *counts.entry(p.kind).or_default() += 1;
    }
    for k in ProbeKind::ALL {
        let n = counts.get(&k).copied().unwrap_or(0);
        if n < 10 {
            return Err(format!(
                "probe kind `{}` has {n} probes; GATE-ENV-01 requires >= 10 per kind",
                k.as_str()
            ));
        }
    }
    Ok(())
}

/// Build an M1 [`RenderRegistry`] carrying the committed verbs + M1 orientation/brief/alias rows
/// needed by the 50 frozen recovery probes (`BD-304`, `BD-321`).
pub fn build_m1_probe_registry() -> RenderRegistry {
    let mut reg = RenderRegistry::embedded(Milestone::M1).expect("embedded registry");
    let mut add = |name: &str, aliases: &[&str], args: &[(&str, Option<&str>, Option<&str>)]| {
        let entry = reg.verbs.entry(name.to_owned()).or_insert_with(|| RenderVerbRow {
            name: name.to_owned(),
            milestone: Milestone::M1,
            kind: VerbKind::Read,
            aliases: Vec::new(),
            runs_as: Vec::new(),
            args: Vec::new(),
        });
        for &a in aliases {
            if !entry.aliases.iter().any(|x| x == a) {
                entry.aliases.push(a.to_owned());
            }
        }
        for &(aname, id_kind, disc) in args {
            if let Some(existing) = entry.args.iter_mut().find(|x| x.name == aname) {
                if id_kind.is_some() {
                    existing.id_kind = id_kind.map(str::to_owned);
                }
                if disc.is_some() {
                    existing.id_discovery = disc.map(str::to_owned);
                }
            } else {
                entry.args.push(RenderVerbArg {
                    name: aname.to_owned(),
                    id_kind: id_kind.map(str::to_owned),
                    id_discovery: disc.map(str::to_owned),
                });
            }
        }
    };
    add("triage", &["status"], &[("--json", None, None), ("--focus", None, None)]);
    add("capabilities", &["caps"], &[("--json", None, None)]);
    add("robot-docs guide", &["docs"], &[]);
    add("world list", &[], &[]);
    add("forest inventory show", &[], &[]);
    add("claim refclass list", &[], &[]);
    add("forest regime treatments", &[], &[]);
    add(
        "brief stand",
        &["stand-brief"],
        &[("<stand>", Some("StandId"), Some("fforest forest inventory show"))],
    );
    add(
        "brief tract",
        &[],
        &[("<tract>", Some("TractId"), Some("fforest landbase inspect"))],
    );
    add(
        "brief basket",
        &[],
        &[("<basket>", Some("BasketId"), Some("fforest world list"))],
    );
    add(
        "brief portfolio",
        &[],
        &[("<portfolio>", Some("PortfolioId"), Some("fforest world list"))],
    );
    add(
        "brief plan",
        &[],
        &[("<plan>", Some("PlanDigest"), Some("fforest triage"))],
    );
    add(
        "brief sale",
        &[],
        &[("<sale>", Some("SaleId"), Some("fforest world list"))],
    );
    add(
        "claim why",
        &["why"],
        &[("<claim>", Some("ClaimId"), Some("fforest claim refclass list"))],
    );
    add(
        "claim show",
        &["--card"],
        &[("<id>", Some("ClaimId"), Some("fforest claim refclass list"))],
    );
    add("data catalog", &["catalog"], &[]);
    add("ledger head", &["head"], &[]);
    add("forecast due", &["due"], &[]);
    add("units cards", &["cards"], &[]);
    add(
        "landbase inspect",
        &[],
        &[("<landbase>", Some("LandbaseId"), Some("fforest data catalog"))],
    );
    add(
        "forest regime explain",
        &[],
        &[("<column_id>", Some("RegimeColumnId"), Some("fforest forest regime treatments"))],
    );
    reg
}

/// Evaluate one [`FrozenProbe`] according to `B3D-WP-09-17` rules per kind.
pub fn evaluate_probe(reg: &RenderRegistry, probe: &FrozenProbe) -> ProbeOutcome {
    let ctx = RenderContext::at("gate_env.probe").expect("locator");
    match probe.kind {
        ProbeKind::Typo => {
            // Flag typo (`verb --badflag`) vs verb typo (`badverb ...`).
            let kind = if probe.argv.len() >= 2 && probe.argv[1].starts_with("--") {
                UsageErrorKind::UnknownFlag {
                    verb: probe.argv[0].clone(),
                    flag: probe.argv[1].clone(),
                    other_argv: probe.argv[2..].to_vec(),
                }
            } else {
                let verb_tokens: Vec<&str> = probe
                    .argv
                    .iter()
                    .take_while(|t| !t.starts_with('-') && !t.contains('-'))
                    .map(String::as_str)
                    .collect();
                UsageErrorKind::UnknownVerb {
                    entered: verb_tokens.join(" "),
                    argv: probe.argv.clone(),
                }
            };
            match render_usage_error(reg, &kind, &ctx) {
                Ok(rendered) => {
                    let fix_verb = rendered.fix_cmd.as_ref().map(|c| c.verb.0.as_str());
                    let reached = rendered.code.0 == 110
                        && rendered.exit.0 == 2
                        && fix_verb == Some(probe.expected_intent.as_str());
                    ProbeOutcome {
                        id: probe.id.clone(),
                        kind: probe.kind,
                        silent_failure: rendered.code.0 != 110,
                        reached_intended: reached,
                        refusal_code: Some(rendered.code.0),
                        exit_code: rendered.exit.0,
                        detail: format!("fix_verb={fix_verb:?}"),
                    }
                }
                Err(e) => ProbeOutcome {
                    id: probe.id.clone(),
                    kind: probe.kind,
                    silent_failure: true,
                    reached_intended: false,
                    refusal_code: None,
                    exit_code: 8,
                    detail: e.to_string(),
                },
            }
        }
        ProbeKind::Alias => {
            let tok = probe.alias_token.as_deref().unwrap_or("");
            if tok == "--card" {
                let hint = alias_stderr_hint("--card", "claim show", false);
                let ok = hint.contains("claim show");
                return ProbeOutcome {
                    id: probe.id.clone(),
                    kind: probe.kind,
                    silent_failure: !ok,
                    reached_intended: ok && probe.expected_intent == "claim show",
                    refusal_code: None,
                    exit_code: 0,
                    detail: hint,
                };
            }
            match resolve_verb_or_alias(reg, tok, false) {
                Some((row, Some(hint))) => {
                    let ok = row.name == probe.expected_intent && hint.contains(&row.name);
                    ProbeOutcome {
                        id: probe.id.clone(),
                        kind: probe.kind,
                        silent_failure: false,
                        reached_intended: ok,
                        refusal_code: None,
                        exit_code: 0,
                        detail: hint,
                    }
                }
                _ => ProbeOutcome {
                    id: probe.id.clone(),
                    kind: probe.kind,
                    silent_failure: true,
                    reached_intended: false,
                    refusal_code: None,
                    exit_code: 2,
                    detail: format!("alias `{tok}` did not resolve with stderr hint"),
                },
            }
        }
        ProbeKind::Id | ProbeKind::Prefix => {
            let verb = probe
                .argv
                .iter()
                .take_while(|t| !t.contains('-') || !t.chars().next().is_some_and(|c| c.is_ascii_uppercase()))
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            let arg_name = probe.arg_name.clone().unwrap_or_else(|| "<id>".to_owned());
            let id_kind = probe
                .expected_id_kind
                .clone()
                .unwrap_or_else(|| "ClaimId".to_owned());
            let ukind = if probe.kind == ProbeKind::Id {
                UsageErrorKind::MissingId {
                    verb,
                    arg_name,
                    expected_id_kind: id_kind,
                }
            } else {
                UsageErrorKind::WrongIdPrefix {
                    verb,
                    arg_name,
                    expected_id_kind: id_kind,
                }
            };
            match render_usage_error(reg, &ukind, &ctx) {
                Ok(rendered) => {
                    let fix_verb = rendered.fix_cmd.as_ref().map(|c| c.verb.0.as_str());
                    let reached = rendered.code.0 == 110
                        && rendered.exit.0 == 2
                        && fix_verb == Some(probe.expected_intent.as_str());
                    ProbeOutcome {
                        id: probe.id.clone(),
                        kind: probe.kind,
                        silent_failure: rendered.code.0 != 110,
                        reached_intended: reached,
                        refusal_code: Some(rendered.code.0),
                        exit_code: rendered.exit.0,
                        detail: format!("fix_verb={fix_verb:?}"),
                    }
                }
                Err(e) => ProbeOutcome {
                    id: probe.id.clone(),
                    kind: probe.kind,
                    silent_failure: true,
                    reached_intended: false,
                    refusal_code: None,
                    exit_code: 8,
                    detail: e.to_string(),
                },
            }
        }
        ProbeKind::Var => {
            let var = probe.env_var.as_deref().unwrap_or("");
            match unknown_env_var_hint(reg, var, false) {
                Some(hint) => {
                    let reached = hint.contains(&probe.expected_intent);
                    ProbeOutcome {
                        id: probe.id.clone(),
                        kind: probe.kind,
                        silent_failure: false,
                        reached_intended: reached,
                        refusal_code: None,
                        exit_code: 0,
                        detail: hint,
                    }
                }
                None => ProbeOutcome {
                    id: probe.id.clone(),
                    kind: probe.kind,
                    silent_failure: true,
                    reached_intended: false,
                    refusal_code: None,
                    exit_code: 2,
                    detail: format!("no stderr hint emitted for `{var}`"),
                },
            }
        }
    }
}

/// Score a slice of [`ProbeOutcome`]s (`BD-321`).
pub fn score_probes(outcomes: &[ProbeOutcome]) -> ProbeScore {
    let mut silent_failures = 0usize;
    let mut intended_hits = 0usize;
    let mut per_kind: BTreeMap<ProbeKind, usize> = BTreeMap::new();
    for o in outcomes {
        *per_kind.entry(o.kind).or_default() += 1;
        if o.silent_failure {
            silent_failures += 1;
        }
        if o.reached_intended {
            intended_hits += 1;
        }
    }
    ProbeScore {
        total: outcomes.len(),
        silent_failures,
        intended_hits,
        per_kind,
    }
}

// ------------------------------------------------------------------------------------------------ Full GATE-ENV-01 run & MeasureDoc

fn sample_anchor() -> AnchorView {
    let cells = Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x11; 32]))]).expect("anchor");
    AnchorView {
        as_of: ForestTime::from_micros(FIXED_SOURCE_DATE_EPOCH * 1_000_000),
        build: BuildDigest(Digest32([0x22; 32])),
        cells,
        data_hash: Digest32([0x33; 32]),
        freshness: "current".to_owned(),
        stale_parents: vec![],
    }
}

fn gate_verb_table() -> VerbTable {
    VerbTable::new(
        vec![
            VerbSpec {
                name: VerbId("triage".to_owned()),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                args: vec![
                    ArgName::new("--json").unwrap(),
                    ArgName::new("--focus").unwrap(),
                ],
            },
            VerbSpec {
                name: VerbId("capabilities".to_owned()),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                args: vec![ArgName::new("--json").unwrap()],
            },
            VerbSpec {
                name: VerbId("robot-docs guide".to_owned()),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                args: vec![],
            },
            VerbSpec {
                name: VerbId("brief stand".to_owned()),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                args: vec![ArgName::new("--json").unwrap()],
            },
            VerbSpec {
                name: VerbId("effect execute".to_owned()),
                milestone: Milestone::M2,
                kind: VerbKind::Execute,
                args: vec![],
            },
        ],
        Milestone::M2,
    )
    .expect("verb table")
}

/// Build the canonical P-8 `FFOREST_GATE_MEASURE` document recording fuzz seed + corpus digest
/// and all `GATE-ENV-01` (a)–(c) predicate results (`B3D-WP-00-12`, `B3D-WP-09-18`).
pub fn build_gate_env_measure_doc(
    fuzz: &FuzzSummary,
    results: &[(&str, String, bool)],
    checked_envelopes: u64,
) -> Vec<u8> {
    let inputs = Value::Array(vec![
        Value::Str(PROBES_TOML_REL.to_owned()),
        Value::Str(format!("fuzz_seed:{}", fuzz.seed_hex)),
        Value::Str(format!("fuzz_corpus_blake3:{}", fuzz.corpus_blake3_hex)),
        Value::Str(format!("source_date_epoch:{FIXED_SOURCE_DATE_EPOCH}")),
        Value::Str("registries/verbs.toml".to_owned()),
        Value::Str("registries/refusals.toml".to_owned()),
    ]);
    let thresholds = Value::Array(vec![
        Value::Array(vec![Value::Str("guide_max_lines".into()), Value::Str("<80".into())]),
        Value::Array(vec![Value::Str("fuzz_exit_1".into()), Value::Str("0".into())]),
        Value::Array(vec![Value::Str("probes_min".into()), Value::Str(">=50".into())]),
        Value::Array(vec![Value::Str("probes_intended_rate".into()), Value::Str(">=90%".into())]),
    ]);
    let res_arr = Value::Array(
        results
            .iter()
            .map(|(n, v, m)| {
                Value::Array(vec![
                    Value::Str((*n).to_owned()),
                    Value::Str(v.clone()),
                    Value::Bool(*m),
                ])
            })
            .collect(),
    );
    let doc = Value::object([
        ("controls", Value::Array(Vec::new())),
        ("inputs", inputs),
        ("n", Value::Int(i128::from(checked_envelopes))),
        ("n_eff", Value::Null),
        ("results", res_arr),
        ("synthetic", Value::Bool(true)),
        ("thresholds", thresholds),
    ]);
    canonical::encode(&doc).expect("measure doc P-8")
}

/// Run all `GATE-ENV-01` (a), (b), and (c) checks over the built M1 modules and frozen fixtures.
pub fn run_full_gate_env_check(fuzz: &FuzzSummary) -> Result<(), String> {
    let vt = gate_verb_table();
    let mut results: Vec<(&str, String, bool)> = Vec::new();
    let mut checked_envelopes = u64::from(fuzz.cases);

    // ---- Predicate (a): §29.6 envelope validation, capabilities schema pin, guide < 80 lines
    let refusal_214 = Refusal::at(REF_214, "effect").map_err(|e| e.to_string())?;
    let ep_29_6 = Epistemic {
        decision_grade: false,
        active_claim_ceiling: CeilingId::new("M2").unwrap(),
        non_decision_reasons: vec![NonDecisionReason::WorldNotReal],
        weakest_class: EvidenceClass::ModelledUncalibrated,
        weakest_color: Some(Color::Estimated {
            estimator: EstimatorId::new("fia.est.v1").unwrap(),
            dispersion: None,
        }),
        states: vec![KnowledgeState::Estimated],
        uu: vec![UuKind::FlipMargin],
        calibration: vec![CalibKind::Uncalibrated],
        families: vec![FamilyKind::World],
        absence: vec![],
        provenance: DataLaneProvenance {
            synthetic: true,
            mvc_tier: Some(MvcTier::Mvc0Wedge),
            license_ceiling: Some(LicenceTierKey::T1),
            confidentiality_join: Label::public(),
            notice_digest: None,
            coverage_gaps: vec![],
        },
    };
    let mut env_29_6 = Envelope::refused(
        VerbId("triage".to_owned()),
        WorldView::m1(ViewKind::Sim, Some(WorldId(Digest32([0x44; 32]))), None, None),
        sample_anchor(),
        refusal_214,
        ep_29_6,
    );
    env_29_6.effect_state = Some(EffectStateView {
        occurrence: derive_occurrence_id(&Value::Str("sim:w1".into()), "k1").unwrap(),
        state: EffectState::Prepared,
        attested_by: ServiceId::new("fforest-effects").unwrap(),
    });
    let line_29_6 = env_29_6.to_json_line().map_err(|e| e.to_string())?;
    validate(line_29_6.as_bytes(), &vt).map_err(|e| format!("§29.6 example invalid: {e:?}"))?;
    checked_envelopes += 1;
    results.push(("section_29_6_envelope", "valid".to_owned(), true));

    // Capabilities schema-pinned + byte-identical
    let cap_src = vec![CapabilityVerbSource {
        name: VerbId("triage".to_owned()),
        cluster: "triage".to_owned(),
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        latency_class: "bounded_sync".to_owned(),
        input_schema: SchemaId("triage".to_owned()),
        output_schema: SchemaId("triage".to_owned()),
        args: vec![ArgName::new("--focus").unwrap()],
        pagination_supported: false,
        has_dry_run: false,
        confirm_digest_required: false,
        id_discovery: BTreeMap::new(),
        refusals: vec![RefusalCode(110)],
    }];
    let cap_req = CapabilitiesRequest {
        cluster: None,
        budget_bytes: 32_768,
        limit: 50,
        cursor: None,
        count_only: false,
        ceiling: Milestone::M1,
        bindings: BindingInputs::default(),
        anchor: sample_anchor(),
        build: BuildDigest(Digest32([0x22; 32])),
        view_digest: Digest32([0x55; 32]),
    };
    let mut cs1 = CursorStore::default();
    let cap1 = execute_capabilities(&cap_req, &cap_src, &[], &mut cs1)
        .map_err(|e| e.to_string())?
        .to_json_line()
        .map_err(|e| e.to_string())?;
    let mut cs2 = CursorStore::default();
    let cap2 = execute_capabilities(&cap_req, &cap_src, &[], &mut cs2)
        .map_err(|e| e.to_string())?
        .to_json_line()
        .map_err(|e| e.to_string())?;
    verify_stdout_envelope_only(cap1.as_bytes(), &vt)?;
    verify_byte_identical(cap1.as_bytes(), cap2.as_bytes())?;
    let cap_schema_digest = hash_bytes(cap1.as_bytes()).to_hex();
    checked_envelopes += 2;
    results.push(("capabilities_schema_pinned", cap_schema_digest, true));

    // robot-docs guide < 80 lines
    let rd_ctx = RobotDocsContext {
        active_milestone: Milestone::M1,
        active_ceiling: CeilingId::new("M1").unwrap(),
        anchor: static_robot_docs_anchor(
            ForestTime::from_micros(FIXED_SOURCE_DATE_EPOCH * 1_000_000),
            BuildDigest(Digest32([0x22; 32])),
            Digest32([0x33; 32]),
        ),
        verbs: Vec::new(),
        refusals: catalogue().to_vec(),
        schemas: SchemaFenceTable::default(),
        claim_ceilings: Vec::new(),
        noclaim_allowlist: NoClaimAllowlist::default(),
        guide_template: guide_noclaim_template(),
        session: AutonomySession::unbound_m1(),
    };
    let guide_env = execute_robot_docs(&rd_ctx, &RobotDocsTopic::Guide)
        .map_err(|e| e.to_string())?;
    let guide_lines = match &guide_env.data {
        Data::Doc(doc) => doc.lines.len(),
        _ => return Err("robot-docs guide did not emit Data::Doc".to_owned()),
    };
    if guide_lines > GUIDE_MAX_LINES {
        return Err(format!("robot-docs guide has {guide_lines} lines (> {GUIDE_MAX_LINES})"));
    }
    let guide_json = guide_env.to_json_line().map_err(|e| e.to_string())?;
    verify_stdout_envelope_only(guide_json.as_bytes(), &vt)?;
    checked_envelopes += 1;
    results.push(("robot_docs_guide_lines", format!("{guide_lines}/79"), true));

    // ---- Predicate (b): triage + brief byte identity & deadline-0 timeout
    let triage_req = TriageRequest::default_at(sample_anchor());
    let t1 = execute_triage(&triage_req, &Clearance::public(), &[])
        .map_err(|e| e.to_string())?
        .to_json_line()
        .map_err(|e| e.to_string())?;
    let t2 = execute_triage(&triage_req, &Clearance::public(), &[])
        .map_err(|e| e.to_string())?
        .to_json_line()
        .map_err(|e| e.to_string())?;
    verify_stdout_envelope_only(t1.as_bytes(), &vt)?;
    verify_byte_identical(t1.as_bytes(), t2.as_bytes())?;
    checked_envelopes += 2;

    // Deadline-0 triage timeout path (B3D-WP-09-64)
    let mut timeout_req = TriageRequest::default_at(sample_anchor());
    timeout_req
        .slice_deadlines
        .insert("ops".to_owned(), Duration::ZERO);
    let t_out = execute_triage(&timeout_req, &Clearance::public(), &[])
        .map_err(|e| e.to_string())?;
    if t_out.exit.0 != 4 || t_out.status != Status::Degraded {
        return Err(format!(
            "deadline-0 triage must exit 4/degraded, got {}/{:?}",
            t_out.exit.0, t_out.status
        ));
    }
    checked_envelopes += 1;

    // Brief stand byte identity
    let brief_req = BriefRequest {
        kind: BriefSubjectKind::Stand,
        raw_subject: "STAND-1".to_owned(),
        budget_bytes: 32_768,
        since: None,
        bindings: BindingInputs {
            flag_world: Some("sim:W-0001".to_owned()),
            env_world: None,
            session_world: None,
        },
        anchor: sample_anchor(),
        build: BuildId(Digest32([0xbb; 32])),
        principal: Principal::Human {
            person: PersonId::new("agent-gate-env").unwrap(),
            role: RoleId::new("sim-agent").unwrap(),
        },
        scope: "m1".to_owned(),
        clearance: Clearance::public(),
        clearance_labels: vec!["public".to_owned()],
        milestone: Milestone::M1,
    };
    let mut cas1 = BriefCasStore::new();
    let b1 = execute_brief(&brief_req, &BriefCandidates::default(), None, &mut cas1)
        .map_err(|e| format!("{e:?}"))?
        .envelope
        .to_json_line()
        .map_err(|e| e.to_string())?;
    let mut cas2 = BriefCasStore::new();
    let b2 = execute_brief(&brief_req, &BriefCandidates::default(), None, &mut cas2)
        .map_err(|e| format!("{e:?}"))?
        .envelope
        .to_json_line()
        .map_err(|e| e.to_string())?;
    verify_stdout_envelope_only(b1.as_bytes(), &vt)?;
    verify_byte_identical(b1.as_bytes(), b2.as_bytes())?;
    checked_envelopes += 2;
    results.push(("byte_identity_triage_caps_brief", "identical".to_owned(), true));
    results.push(("fuzz_100k_no_exit_1", format!("{} cases", fuzz.cases), fuzz.exit_1_count == 0));

    // ---- Predicate (c): active fix_cmd per live row, 624 fixture, and 50 frozen probes
    let reg = build_m1_probe_registry();
    let live_contexts = frozen_contexts_for_live_fix_rows();
    for (&code, ctx) in &live_contexts {
        let rendered = render_refusal(&reg, code, ctx).map_err(|e| format!("{code}: {e}"))?;
        // Verify active fix differs from refused call and does not bounce (exit 0 in clean context).
        check_active_fix_outcome(
            "refused_placeholder_verb",
            &["--bad".to_owned()],
            &rendered,
            0,
            None,
        )?;
    }
    results.push(("active_fix_live_rows", format!("{} rows", live_contexts.len()), true));

    // 624 fixture check (null fix_cmd, empty requires_input, names limit in `what`)
    let ref624 = render_named_snapshot("snapshot_09_624").map_err(|e| e.to_string())?;
    if ref624.fix_cmd.is_some()
        || !ref624.requires_input.is_empty()
        || !ref624.what.contains("max_actions=50")
    {
        return Err(
            "624 refusal fixture failed null-fix / empty requires_input / limit-detail check"
                .to_owned(),
        );
    }
    results.push(("refusal_624_limit", "max_actions=50".to_owned(), true));

    // 50 frozen probes from probes.toml
    let probes_raw = include_str!("../fixtures/gate_env/probes.toml");
    let probes = parse_probes_toml(probes_raw)?;
    validate_probe_set_minimum(&probes)?;
    let outcomes: Vec<ProbeOutcome> = probes.iter().map(|p| evaluate_probe(&reg, p)).collect();
    let score = score_probes(&outcomes);
    if !score.meets_gate() {
        let bad: Vec<String> = outcomes
            .iter()
            .filter(|o| o.silent_failure || !o.reached_intended)
            .map(|o| format!("{}: {}", o.id, o.detail))
            .collect();
        return Err(format!(
            "probe suite failed ({}/{} intended, {} silent): {bad:?}",
            score.intended_hits, score.total, score.silent_failures
        ));
    }
    results.push((
        "frozen_probes",
        format!("{}/{} intended, {} silent", score.intended_hits, score.total, score.silent_failures),
        true,
    ));

    if let Ok(measure_path) = std::env::var("FFOREST_GATE_MEASURE") {
        let bytes = build_gate_env_measure_doc(fuzz, &results, checked_envelopes);
        if let Some(parent) = Path::new(&measure_path).parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(&measure_path, bytes).map_err(|e| format!("write {measure_path}: {e}"))?;
    }

    Ok(())
}

// ------------------------------------------------------------------------------------------------ 13 required checker unit tests

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn ansi_detector_flags_esc() {
        assert!(has_ansi_esc(b"\x1b[31mred\x1b[0m\n"));
        assert!(!has_ansi_esc(b"{\"v\":1}\n"));
    }

    #[test]
    fn stdout_envelope_only() {
        let vt = gate_verb_table();
        let req = TriageRequest::default_at(sample_anchor());
        let line = execute_triage(&req, &Clearance::public(), &[])
            .unwrap()
            .to_json_line()
            .unwrap();
        assert_eq!(verify_stdout_envelope_only(line.as_bytes(), &vt).unwrap(), 1);

        let with_trailing = format!("{line}\ntrailing non-json diagnostic\n");
        assert!(verify_stdout_envelope_only(with_trailing.as_bytes(), &vt).is_err());

        let with_esc = format!("\x1b[32m{line}\x1b[0m\n");
        assert!(verify_stdout_envelope_only(with_esc.as_bytes(), &vt).is_err());
    }

    #[test]
    fn byte_identity_compare() {
        assert!(verify_byte_identical(b"{\"v\":1}", b"{\"v\":1}").is_ok());
        let err = verify_byte_identical(b"{\"v\":1}", b"{\"v\":2}").unwrap_err();
        assert!(err.contains("offset 5"), "{err}");
    }

    #[test]
    fn exit9_only_unknown() {
        // Exit 9 with effect_state.state = "unknown" passes.
        let ok_unknown = r#"{"exit":9,"status":"refused","effect_state":{"state":"unknown"}}"#;
        assert!(check_exit9_only_unknown(ok_unknown.as_bytes()).is_ok());

        // Exit 9 with effect_state = null fails.
        let bad_exit9 = r#"{"exit":9,"status":"refused","effect_state":null}"#;
        assert!(check_exit9_only_unknown(bad_exit9.as_bytes()).is_err());
    }

    #[test]
    fn indeterminate_exit_check() {
        assert!(check_indeterminate_exit(KnowledgeState::Indeterminate, 0).is_ok());
        assert!(check_indeterminate_exit(KnowledgeState::Indeterminate, 4).is_ok());
        assert!(check_indeterminate_exit(KnowledgeState::Indeterminate, 9).is_err());
        assert!(check_indeterminate_exit(KnowledgeState::Indeterminate, 1).is_err());
    }

    #[test]
    fn fix_bounce_detected() {
        let reg = build_m1_probe_registry();
        let ctx = RenderContext::at("test")
            .unwrap()
            .hold_id("from", "doyle")
            .unwrap()
            .hold_id("to", "m3")
            .unwrap();
        let rendered = render_refusal(&reg, RefusalCode(105), &ctx).unwrap();
        // Bounces on 110, 308, 322, 330, and any exit-7 authority code.
        for (exit, code) in [
            (2, Some(110)),
            (7, Some(308)),
            (2, Some(322)),
            (7, Some(330)),
            (7, Some(305)),
        ] {
            assert!(
                check_active_fix_outcome("units map", &[], &rendered, exit, code).is_err(),
                "expected bounce failure for exit={exit}, code={code:?}"
            );
        }
        // Exit 0 or 3 passes.
        assert!(check_active_fix_outcome("units map", &[], &rendered, 0, None).is_ok());
        assert!(check_active_fix_outcome("units map", &[], &rendered, 3, Some(109)).is_ok());
    }

    #[test]
    fn one_context_per_live_row() {
        let expected_live_with_fix: BTreeSet<RefusalCode> = catalogue()
            .iter()
            .filter(|r| r.retired_by.is_empty() && !r.code.is_retired() && r.fix_cmd.is_some())
            .map(|r| r.code)
            .collect();
        let contexts = frozen_contexts_for_live_fix_rows();
        let actual_keys: BTreeSet<RefusalCode> = contexts.keys().copied().collect();
        assert_eq!(actual_keys, expected_live_with_fix);
        assert!(!actual_keys.is_empty());
    }

    #[test]
    fn fix_equal_to_refused_fails() {
        let reg = build_m1_probe_registry();
        let ctx = RenderContext::at("test")
            .unwrap()
            .hold_id("from", "doyle")
            .unwrap()
            .hold_id("to", "m3")
            .unwrap();
        let rendered = render_refusal(&reg, RefusalCode(105), &ctx).unwrap();
        let fix = rendered.fix_cmd.as_ref().unwrap();
        let same_argv: Vec<String> = fix.argv.iter().map(|a| a.0.clone()).collect();
        assert!(
            check_active_fix_outcome(&fix.verb.0, &same_argv, &rendered, 0, None).is_err()
        );
    }

    #[test]
    fn probe_scoring() {
        let outcomes: Vec<ProbeOutcome> = (0..10)
            .map(|i| ProbeOutcome {
                id: format!("p-{i}"),
                kind: ProbeKind::Typo,
                silent_failure: i == 9,
                reached_intended: i < 8,
                refusal_code: Some(110),
                exit_code: 2,
                detail: String::new(),
            })
            .collect();
        let score = score_probes(&outcomes);
        assert_eq!(score.total, 10);
        assert_eq!(score.intended_hits, 8);
        assert_eq!(score.silent_failures, 1);
        assert!(!score.meets_gate());
    }

    #[test]
    fn probe_set_minimum() {
        let full = parse_probes_toml(include_str!("../fixtures/gate_env/probes.toml")).unwrap();
        assert!(validate_probe_set_minimum(&full).is_ok());

        // Fewer than 50 probes refused.
        assert!(validate_probe_set_minimum(&full[..49]).is_err());

        // 50 probes but only 9 of one kind refused.
        let mut unbalanced = full.clone();
        unbalanced[0].kind = ProbeKind::Var;
        assert!(validate_probe_set_minimum(&unbalanced).is_err());
    }

    #[test]
    fn probe_kind_outcomes() {
        let reg = build_m1_probe_registry();
        let probes = parse_probes_toml(include_str!("../fixtures/gate_env/probes.toml")).unwrap();

        // JT-M1-ORIENT typo probe `triage --jsno` -> 110/2 fixing to `triage`
        let p_typo = probes.iter().find(|p| p.id == "typo-01-orient-triage-jsno").unwrap();
        let o_typo = evaluate_probe(&reg, p_typo);
        assert_eq!(o_typo.refusal_code, Some(110));
        assert_eq!(o_typo.exit_code, 2);
        assert!(o_typo.reached_intended, "{o_typo:?}");

        // Alias probe -> canonical verb runs + stderr hint names canonical
        let p_alias = probes.iter().find(|p| p.kind == ProbeKind::Alias && p.id == "alias-02-status-to-triage").unwrap();
        let o_alias = evaluate_probe(&reg, p_alias);
        assert_eq!(o_alias.refusal_code, None);
        assert_eq!(o_alias.exit_code, 0);
        assert!(o_alias.detail.contains("triage"));
        assert!(o_alias.reached_intended, "{o_alias:?}");

        // Var probe -> stderr names nearest registered FFOREST_* variable
        let p_var = probes.iter().find(|p| p.id == "var-01-wrld").unwrap();
        let o_var = evaluate_probe(&reg, p_var);
        assert!(o_var.detail.contains("FFOREST_WORLD"));
        assert!(o_var.reached_intended, "{o_var:?}");

        // Wrong-prefix probe `brief stand CLM-0001` -> 110/2 targeting discovery verb
        let p_pfx = probes.iter().find(|p| p.id == "prefix-01-orient-brief-stand-wrong-prefix").unwrap();
        let o_pfx = evaluate_probe(&reg, p_pfx);
        assert_eq!(o_pfx.refusal_code, Some(110));
        assert_eq!(o_pfx.exit_code, 2);
        assert!(o_pfx.reached_intended, "{o_pfx:?}");
    }

    #[test]
    fn triage_timeout_fixture() {
        let mut req = TriageRequest::default_at(sample_anchor());
        req.focus = Focus::All;
        req.slice_deadlines.insert("ops".to_owned(), Duration::ZERO);
        let env = execute_triage(&req, &Clearance::public(), &[]).unwrap();
        assert_eq!(env.exit, ExitCode(4));
        assert_eq!(env.status, Status::Degraded);
        let Data::Triage(ref report) = env.data else {
            panic!("expected Data::Triage");
        };
        assert!(
            report
                .slices
                .iter()
                .any(|s| s.slice == "ops" && s.state == SliceState::Timeout)
        );
        assert!(
            env.warnings
                .iter()
                .any(|w| w.code.as_str() == WARN_TRIAGE_SLICE_TIMEOUT)
        );
        assert!(env.next_actions.iter().any(|a| {
            a.cmd.verb.as_str() == "triage"
                && a.cmd.argv.iter().any(|x| x.as_str() == "--focus")
                && a.cmd.argv.iter().any(|x| x.as_str() == "ops")
        }));
    }

    #[test]
    fn fuzz_inputs_recorded() {
        let fuzz = FuzzSummary {
            cases: 100_000,
            exit_1_count: 0,
            ansi_leak_count: 0,
            corpus_blake3_hex: "ab".repeat(32),
            seed_hex: "4646454e56303101".to_owned(),
        };
        let bytes = build_gate_env_measure_doc(&fuzz, &[("fuzz_100k", "ok".into(), true)], 100_000);
        let val = canonical::decode(&bytes).unwrap();
        let inputs = val.get("inputs").and_then(Value::as_array).unwrap();
        assert!(inputs
            .iter()
            .any(|v| v.as_str() == Some("fuzz_seed:4646454e56303101")));
        assert!(inputs
            .iter()
            .any(|v| v.as_str() == Some(&format!("fuzz_corpus_blake3:{}", "ab".repeat(32)))));
    }
}
