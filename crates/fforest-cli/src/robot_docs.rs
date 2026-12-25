#![forbid(unsafe_code)]
//! §29.5 `fforest robot-docs guide|schema|exit-codes|refusals|flags|ceiling|autonomy|examples`
//! (`BD-308`, Layer U; `B3D-WP-09-01`, `B3D-WP-09-02`, `B3D-WP-09-12`, `B3D-WP-09-60`,
//! `B3D-WP-09-67`, `B3D-WP-09-68`, `B3D-WP-01a-14`).
//!
//! Pure deterministic U-layer documentation generator (`BitwisePortable`, zero `HashMap`):
//! - Every topic renders from registries and typed sources (never hand-kept copies) into
//!   `Data::Doc(DocTopic { topic, lines })` inside a validated `FMT-ENV-1` [`Envelope`].
//! - `guide` stays strictly `< 80` lines and passes `G-NOCLAIM-1` (`FFOREST-REF-491`, exit 3
//!   on any banned wording).
//! - `schema <FMT-id|verb>` resolves extracted plan fences (or App. H.2 row fallback) and
//!   published verb schemas; refuses unknown targets `110/2` (edit-distance-1 hint) and
//!   locked verbs `322/2` WITHOUT echoing the locked verb name.
//! - `exit-codes` reproduces spine §S10 `{0,2,3,4,5,6,7,8,9}` (never 1).
//! - `refusals` renders ascending code order with `what`, `fix_cmd` (`null` with hint if the
//!   fix verb exceeds the build's milestone ceiling), `fix_hint`, `alternatives`, and retired tags.
//! - `flags` emits `no_claim_flags` (6 constant-false keys + §11.4 disclaimer) then `cli_flags`
//!   (global flags + published verb args including derived flags and `grant_flag`).
//! - `ceiling` renders active claim bounds per `(claim, scope)` with lifting milestone and
//!   all 6 no-claim flags `false`.
//! - `autonomy` renders the §28.4 world table, §28.5 L0–L4 ladder, and caller session status.
//! - `examples` renders published verb examples/mistakes/dont/dangerous rows PLUS the
//!   shared `BD-309` [`crate::doctor::render_vocabulary_examples`] table (`B3D-WP-09-69`).

use crate::doctor::render_vocabulary_examples;
use crate::envelope::{
    AnchorView, CeilingId, DISCLAIMER, Data, DocTopic, Envelope, Epistemic, FLAG_KEYS, Status,
    ViewKind, WorldView,
};
use crate::orientation::{GLOBAL_CLI_FLAGS, SPINE_EXITS};
use fforest_claim::envelope_summary::{
    NoClaimAllowlist, NoClaimTemplate, SystemText, TextSegment, lint_template, lint_text,
};
use fforest_core::ids::{Anchor, BuildDigest, Digest32, SchemaId, VerbId};
use fforest_core::refusal::{
    ExitCode, Milestone, REF_110, REF_322, RefusalCode, RefusalRow, VerbKind,
};
use fforest_core::time::ForestTime;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The 8 canonical `robot-docs` topics in §29.5 order.
pub const TOPICS: [&str; 8] = [
    "guide",
    "schema",
    "exit-codes",
    "refusals",
    "flags",
    "ceiling",
    "autonomy",
    "examples",
];

/// Maximum line count allowed for `robot-docs guide` (§29.5, `GATE-ENV-01 (a)`: `< 80` lines).
pub const GUIDE_MAX_LINES: usize = 79;

/// Decided `FMT-VERBS-1` row metadata for the 8 `robot-docs <topic>` verbs (`B3D-WP-09-02`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RobotDocsRowSpec {
    pub name: &'static str,
    pub cluster: &'static str,
    pub milestone: Milestone,
    pub aliases: &'static [&'static str],
    pub kind: VerbKind,
    pub action_class: &'static str,
    pub worlds: &'static [&'static str],
    pub runs_as: &'static [&'static str],
    pub caveats: &'static [&'static str],
    pub latency_class: &'static str,
    pub default_timeout_s: u32,
    pub pagination_supported: bool,
    pub batch_stdin_supported: bool,
    pub idempotency: &'static str,
    pub dry_run: &'static str,
    pub confirm_digest_required: bool,
    pub input_schema: &'static str,
    pub output_schema: &'static str,
    pub args: &'static [&'static str],
    pub refusals: &'static [&'static str],
    pub exits: &'static [u8],
    pub mcp_profile: &'static str,
}

macro_rules! rd_row {
    ($name:literal, $args:expr, $refs:expr) => {
        RobotDocsRowSpec {
            name: $name,
            cluster: "robot-docs",
            milestone: Milestone::M1,
            aliases: &[],
            kind: VerbKind::Read,
            action_class: "",
            worlds: &[],
            runs_as: &[],
            caveats: &[],
            latency_class: "fast_sync",
            default_timeout_s: 30,
            pagination_supported: false,
            batch_stdin_supported: false,
            idempotency: "none (read)",
            dry_run: "n/a",
            confirm_digest_required: false,
            input_schema: $name,
            output_schema: $name,
            args: $args,
            refusals: $refs,
            exits: &[0, 2],
            mcp_profile: "core",
        }
    };
}

/// Canonical `B3D-WP-09-02` row specifications for all 8 `robot-docs <topic>` verbs.
pub const ROBOT_DOCS_ROWS: [RobotDocsRowSpec; 8] = [
    rd_row!("robot-docs guide", &[], &["FFOREST-REF-110"]),
    rd_row!(
        "robot-docs schema",
        &["<target>"],
        &["FFOREST-REF-110", "FFOREST-REF-322"]
    ),
    rd_row!("robot-docs exit-codes", &[], &["FFOREST-REF-110"]),
    rd_row!("robot-docs refusals", &[], &["FFOREST-REF-110"]),
    rd_row!("robot-docs flags", &[], &["FFOREST-REF-110"]),
    rd_row!("robot-docs ceiling", &[], &["FFOREST-REF-110"]),
    rd_row!("robot-docs autonomy", &[], &["FFOREST-REF-110"]),
    rd_row!("robot-docs examples", &[], &["FFOREST-REF-110"]),
];

/// Canonical `< 80`-line `robot-docs guide` text registered under `G-NOCLAIM-1` (`BD-308`).
///
/// Contains zero banned `G-NOCLAIM-1` terms and stays strictly under 80 lines.
pub const GUIDE_TEXT: &str = "\
fforest robot-docs guide (FMT-ENV-1 v1)
=======================================
Start here:
  fforest triage --json            # current queue, health summary, next steps
  fforest capabilities --json      # published verbs, flags, env vars, limits, refusals
  fforest doctor --json            # installation health (sealer, separation, pins, rider)

Eight robot-docs topics:
  robot-docs guide                 # this orientation note (< 80 lines)
  robot-docs schema <FMT-id|verb>  # format schema fence or verb input/output schema
  robot-docs exit-codes            # spine exit codes (0, 2..9; never 1)
  robot-docs refusals              # refusal catalogue (what, fix_cmd, fix_hint, alternatives)
  robot-docs flags                 # constant-false no-claim flags, then CLI flags by verb
  robot-docs ceiling               # active claim bounds and lifting milestones
  robot-docs autonomy              # world table, ladder L0-L4, and session status
  robot-docs examples              # examples, mistakes, do-not, dangerous, doctor vocabulary

World binding precedence:
  1. --world <kind:identity>       # explicit flag wins
  2. FFOREST_WORLD                 # process environment
  3. FFOREST_SESSION               # session file (never resolves Real implicitly)
  Real worlds remain closed by default (FFOREST-REF-325) until trial release.

Machine output contract (INV-ENV-4):
  --json emits one FMT-ENV-1 envelope on stdout; --ndjson emits one envelope per line.
  Diagnostics, progress heartbeats, and alias hints go to stderr only.
  Counts, limits, exits, bytes, and seconds are structural; measurands travel in Claims.

Spine exit codes (never 1):
  0 ok | 2 usage | 3 domain-law refusal | 4 degraded/partial | 5 foundation I/O
  6 conflict/stale | 7 safety/authorization | 8 integrity/check failure | 9 outcome unknown
  An Indeterminate claim value is a successful result (exit 0 or 4), not exit 9.
  On exit 9, never retry blindly: inspect effect status first.";

/// Build the registered [`NoClaimTemplate`] for `robot-docs guide` (`BD-052`, `BD-308`).
#[must_use]
pub fn guide_noclaim_template() -> NoClaimTemplate {
    NoClaimTemplate::new(VerbId("robot-docs guide".to_owned()), GUIDE_TEXT)
}

/// One argument descriptor in a published verb registry row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocVerbArg {
    pub name: String,
    pub grant_flag: bool,
}

/// One dangerous-command row from `[[verb.dangerous]]`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocDangerous {
    pub cmd: String,
    pub safe: String,
}

/// Registry-backed verb metadata consumed by `robot-docs` (`schema`, `flags`, `examples`, `refusals`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocVerbRow {
    pub name: String,
    pub milestone: Milestone,
    pub kind: VerbKind,
    pub latency_class: String,
    pub pagination_supported: bool,
    pub batch_stdin_supported: bool,
    pub dry_run: String,
    pub input_schema: String,
    pub output_schema: String,
    pub args: Vec<DocVerbArg>,
    pub examples: Vec<String>,
    pub mistakes: Vec<String>,
    pub dont: Vec<String>,
    pub dangerous: Vec<DocDangerous>,
}

impl DocVerbRow {
    /// Compute this verb's declared + BD-301 derived flags with `grant_flag` (`B3D-WP-09-67`).
    #[must_use]
    pub fn effective_args(&self) -> Vec<DocVerbArg> {
        let mut out = self.args.clone();
        let push_derived = |args: &mut Vec<DocVerbArg>, name: &str| {
            if !args.iter().any(|a| a.name == name) {
                args.push(DocVerbArg {
                    name: name.to_owned(),
                    grant_flag: false,
                });
            }
        };
        let is_read = matches!(self.kind, VerbKind::Read | VerbKind::Explain);
        if is_read {
            for f in ["--view", "--budget-bytes", "--fields"] {
                push_derived(&mut out, f);
            }
        }
        if self.pagination_supported {
            for f in ["--limit", "--cursor"] {
                push_derived(&mut out, f);
            }
        }
        if self.latency_class == "async_job" {
            for f in ["--wait", "--async"] {
                push_derived(&mut out, f);
            }
        }
        if self.batch_stdin_supported {
            push_derived(&mut out, "--from-stdin");
        }
        if matches!(self.dry_run.as_str(), "available" | "required") {
            push_derived(&mut out, "--dry-run");
        }
        out
    }
}

/// Decision value in `registries/claim_ceiling.toml` (§40.1).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CeilingDecision {
    Denied,
    Allowed,
    Requires,
}

impl CeilingDecision {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Denied => "Denied",
            Self::Allowed => "Allowed",
            Self::Requires => "Requires",
        }
    }
}

/// One row of `registries/claim_ceiling.toml` (§40.1 schema).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimCeilingRow {
    pub claim: String,
    pub milestone: Milestone,
    pub scope: String,
    pub decision: CeilingDecision,
    pub requires: Vec<String>,
    pub derived_from: String,
}

/// Caller session state rendered by `robot-docs autonomy`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AutonomySession {
    pub bound_world: Option<String>,
    pub bindable_worlds: Vec<String>,
    pub rung: String,
    pub real_closed: bool,
}

impl AutonomySession {
    #[must_use]
    pub fn unbound_m1() -> Self {
        Self {
            bound_world: None,
            bindable_worlds: vec!["sim".to_owned(), "replay".to_owned()],
            rung: "L0".to_owned(),
            real_closed: true,
        }
    }
}

/// Parsed schema-fence table (`FMT-id -> body`) loaded from `schema_fences.txt`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SchemaFenceTable {
    entries: BTreeMap<String, String>,
}

impl SchemaFenceTable {
    /// Parse `schema_fences.txt` generated by `xtask gen verbs` (`B3D-WP-09-68 (1)`).
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let mut entries = BTreeMap::new();
        let mut cur_id: Option<String> = None;
        let mut buf = String::new();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("=== ")
                && let Some(inner) = rest.strip_suffix(" ===")
            {
                let id = inner.split('|').next().unwrap_or("").trim().to_owned();
                if !id.is_empty() {
                    cur_id = Some(id);
                    buf.clear();
                }
            } else if line == "--- END ---" {
                if let Some(id) = cur_id.take() {
                    entries.insert(id, buf.trim_end_matches('\n').to_owned());
                }
            } else if cur_id.is_some() {
                buf.push_str(line);
                buf.push('\n');
            }
        }
        Self { entries }
    }

    pub fn insert(&mut self, fmt_id: impl Into<String>, body: impl Into<String>) {
        self.entries.insert(fmt_id.into(), body.into());
    }

    #[must_use]
    pub fn get(&self, fmt_id: &str) -> Option<&str> {
        self.entries.get(fmt_id).map(String::as_str)
    }

    #[must_use]
    pub fn ids(&self) -> BTreeSet<String> {
        self.entries.keys().cloned().collect()
    }
}

/// Structured refusal returned by `robot-docs` (`110/2`, `322/2`, `491/3`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RobotDocsRefusal {
    inner: Box<RobotDocsRefusalInner>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RobotDocsRefusalInner {
    code: RefusalCode,
    exit: ExitCode,
    what: String,
    where_: String,
    fix_hint: String,
}

impl RobotDocsRefusal {
    fn new(
        code: RefusalCode,
        exit: ExitCode,
        what: String,
        where_: String,
        fix_hint: String,
    ) -> Self {
        Self {
            inner: Box::new(RobotDocsRefusalInner {
                code,
                exit,
                what,
                where_,
                fix_hint,
            }),
        }
    }

    #[must_use]
    pub fn code(&self) -> RefusalCode {
        self.inner.code
    }

    #[must_use]
    pub fn exit(&self) -> ExitCode {
        self.inner.exit
    }

    #[must_use]
    pub fn what(&self) -> &str {
        &self.inner.what
    }

    #[must_use]
    pub fn fix_hint(&self) -> &str {
        &self.inner.fix_hint
    }

    fn unknown_schema(target: &str, suggestion: Option<&str>) -> Self {
        let fix_hint = match suggestion {
            Some(s) => format!("unknown schema target `{target}`; did you mean `{s}`?"),
            None => format!("unknown schema target `{target}`; run `fforest capabilities --json`"),
        };
        Self::new(
            REF_110,
            ExitCode(2),
            format!("unknown schema target `{target}`"),
            "robot-docs.schema.<target>".to_owned(),
            fix_hint,
        )
    }

    fn locked_verb_322() -> Self {
        // INV-SURF-8 / BD-308: NEVER echo the locked verb name in error text or stdout!
        Self::new(
            REF_322,
            ExitCode(2),
            "verb is locked above the active milestone ceiling".to_owned(),
            "robot-docs.schema.<target>".to_owned(),
            "run `fforest capabilities --json` to list published verbs".to_owned(),
        )
    }
}

impl fmt::Display for RobotDocsRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}) at {}: {}",
            self.inner.code, self.inner.exit.0, self.inner.where_, self.inner.what
        )
    }
}

impl std::error::Error for RobotDocsRefusal {}

/// Complete registry and session context for rendering any of the 8 `robot-docs` topics.
#[derive(Clone, Debug)]
pub struct RobotDocsContext {
    pub active_milestone: Milestone,
    pub active_ceiling: CeilingId,
    pub anchor: AnchorView,
    pub verbs: Vec<DocVerbRow>,
    pub refusals: Vec<RefusalRow>,
    pub schemas: SchemaFenceTable,
    pub claim_ceilings: Vec<ClaimCeilingRow>,
    pub noclaim_allowlist: NoClaimAllowlist,
    pub guide_template: NoClaimTemplate,
    pub session: AutonomySession,
}

impl RobotDocsContext {
    fn published_verbs_sorted(&self) -> Vec<&DocVerbRow> {
        let mut out: Vec<&DocVerbRow> = self
            .verbs
            .iter()
            .filter(|v| v.milestone <= self.active_milestone)
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    fn locked_verb_names(&self) -> BTreeSet<&str> {
        self.verbs
            .iter()
            .filter(|v| v.milestone > self.active_milestone)
            .map(|v| v.name.as_str())
            .collect()
    }
}

/// Requested `fforest robot-docs <topic>` invocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RobotDocsTopic {
    Guide,
    Schema(String),
    ExitCodes,
    Refusals,
    Flags,
    Ceiling,
    Autonomy,
    Examples,
}

impl RobotDocsTopic {
    #[must_use]
    pub const fn topic_name(&self) -> &'static str {
        match self {
            Self::Guide => "guide",
            Self::Schema(_) => "schema",
            Self::ExitCodes => "exit-codes",
            Self::Refusals => "refusals",
            Self::Flags => "flags",
            Self::Ceiling => "ceiling",
            Self::Autonomy => "autonomy",
            Self::Examples => "examples",
        }
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut prev: Vec<usize> = (0..=bb.len()).collect();
    let mut curr = vec![0usize; bb.len() + 1];
    for (i, &ca) in ab.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in bb.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[bb.len()]
}

fn fix_cmd_names_locked_verb(fix_cmd: &str, locked: &BTreeSet<&str>) -> bool {
    let stripped = fix_cmd.trim().strip_prefix("fforest ").unwrap_or(fix_cmd.trim());
    locked
        .iter()
        .any(|name| stripped == *name || stripped.starts_with(&format!("{name} ")))
}

fn render_guide(ctx: &RobotDocsContext) -> Result<Vec<String>, RobotDocsRefusal> {
    // Build-time digest + G-NOCLAIM-1 lint.
    if let Err(r) = lint_template(&ctx.guide_template, &ctx.noclaim_allowlist) {
        return Err(RobotDocsRefusal::new(
            r.code(),
            r.exit(),
            r.what().to_owned(),
            r.where_().as_str().to_owned(),
            r.fix_hint().to_owned(),
        ));
    }
    // Render-time G-NOCLAIM-1 lint over SystemText segment.
    let sys = SystemText {
        segments: vec![TextSegment::SystemText(&ctx.guide_template.template)],
    };
    if let Err(r) = lint_text(&sys, &ctx.noclaim_allowlist) {
        return Err(RobotDocsRefusal::new(
            r.code(),
            r.exit(),
            r.what().to_owned(),
            r.where_().as_str().to_owned(),
            r.fix_hint().to_owned(),
        ));
    }
    let lines: Vec<String> = ctx.guide_template.template.lines().map(str::to_owned).collect();
    Ok(lines)
}

fn render_schema(ctx: &RobotDocsContext, target: &str) -> Result<Vec<String>, RobotDocsRefusal> {
    let locked = ctx.locked_verb_names();
    if locked.contains(target) {
        return Err(RobotDocsRefusal::locked_verb_322());
    }
    if let Some(body) = ctx.schemas.get(target) {
        let mut lines = vec![format!("# robot-docs#{target}")];
        lines.extend(body.lines().map(str::to_owned));
        return Ok(lines);
    }
    if let Some(v) = ctx
        .published_verbs_sorted()
        .into_iter()
        .find(|v| v.name == target)
    {
        let mut lines = vec![
            format!("verb: {}", v.name),
            format!("input_schema: {}", v.input_schema),
            format!("output_schema: {}", v.output_schema),
            "args:".to_owned(),
        ];
        for arg in v.effective_args() {
            lines.push(format!("  {} (grant_flag={})", arg.name, arg.grant_flag));
        }
        if let Some(out_fence) = ctx.schemas.get(&v.output_schema) {
            lines.push(format!("# {}", v.output_schema));
            lines.extend(out_fence.lines().map(str::to_owned));
        }
        return Ok(lines);
    }
    // Edit-distance-1 suggestion over published FMT ids and published verbs ONLY (never locked!).
    let mut candidates: Vec<String> = ctx.schemas.ids().into_iter().collect();
    candidates.extend(ctx.published_verbs_sorted().into_iter().map(|v| v.name.clone()));
    candidates.sort();
    let suggestion = candidates
        .iter()
        .find(|c| edit_distance(target, c) == 1)
        .map(String::as_str);
    Err(RobotDocsRefusal::unknown_schema(target, suggestion))
}

fn render_exit_codes() -> Vec<String> {
    let table: [(u8, &str); 9] = [
        (0, "OK"),
        (2, "usage"),
        (3, "domain-law refusal"),
        (4, "degraded (partial result, reasons listed)"),
        (5, "foundation I/O"),
        (6, "conflict/stale"),
        (
            7,
            "safety/authorization (mandate exceeded/expired, wall, missing token, signature act, absent separation)",
        ),
        (8, "verification failure"),
        (9, "outcome unknown, never retry blindly"),
    ];
    let mut lines = vec!["# robot-docs#exit-codes (spine §S10)".to_owned()];
    for (code, meaning) in table {
        debug_assert!(SPINE_EXITS.contains(&code));
        lines.push(format!("{code}: {meaning}"));
    }
    lines.push(
        "An `Indeterminate` claim value is a successful result (exit 0 or 4), not exit 9. Never 1."
            .to_owned(),
    );
    lines.push("`retryable` defaults true on 5 and refreshed 6.".to_owned());
    lines
}

fn render_refusals(ctx: &RobotDocsContext) -> Vec<String> {
    let locked = ctx.locked_verb_names();
    let mut rows = ctx.refusals.clone();
    rows.sort_by_key(|r| r.code.0);

    let mut lines = vec!["# robot-docs#refusals".to_owned()];
    for r in &rows {
        let anchor = format!("FFOREST-REF-{}", r.code.0);
        if !r.retired_by.is_empty() {
            let repl: Vec<String> = r
                .retired_by
                .iter()
                .map(|c| format!("FFOREST-REF-{}", c.0))
                .collect();
            lines.push(format!(
                "{anchor} [retired -> {}] name={} docs={}",
                repl.join(","),
                r.name,
                r.docs.as_str()
            ));
            continue;
        }
        let fix_cmd_rendered = match &r.fix_cmd {
            Some(cmd) if !fix_cmd_names_locked_verb(cmd, &locked) => cmd.clone(),
            _ => "null".to_owned(),
        };
        let alts_filtered: Vec<String> = r
            .alternatives
            .iter()
            .filter(|a| !fix_cmd_names_locked_verb(a, &locked))
            .cloned()
            .collect();
        lines.push(format!(
            "{anchor} exit={} retryable={} docs={} what={} | fix_cmd={} | fix_hint={} | alternatives=[{}]",
            r.exit.0,
            r.retryable,
            r.docs.as_str(),
            r.what,
            fix_cmd_rendered,
            r.fix_hint,
            alts_filtered.join("; ")
        ));
    }
    lines
}

fn render_flags(ctx: &RobotDocsContext) -> Vec<String> {
    let mut lines = Vec::new();
    // Section 1: no_claim_flags (B3D-WP-09-67)
    lines.push("[no_claim_flags]".to_owned());
    lines.push(format!("disclaimer: {DISCLAIMER}"));
    for key in FLAG_KEYS {
        lines.push(format!("  {key} = false"));
    }
    // Section 2: cli_flags (B3D-WP-09-67)
    lines.push("[cli_flags]".to_owned());
    lines.push(format!("global: {}", GLOBAL_CLI_FLAGS.join(" ")));
    for v in ctx.published_verbs_sorted() {
        let args_str: Vec<String> = v
            .effective_args()
            .into_iter()
            .map(|a| format!("{}(grant_flag={})", a.name, a.grant_flag))
            .collect();
        lines.push(format!("verb {}: {}", v.name, args_str.join(", ")));
    }
    lines
}

fn render_ceiling(ctx: &RobotDocsContext) -> Vec<String> {
    let mut lines = vec![format!(
        "# robot-docs#ceiling (active={:?})",
        ctx.active_milestone
    )];
    // Group rows by (claim, scope) in sorted order.
    let mut grouped: BTreeMap<(&str, &str), Vec<&ClaimCeilingRow>> = BTreeMap::new();
    for row in &ctx.claim_ceilings {
        grouped
            .entry((row.claim.as_str(), row.scope.as_str()))
            .or_default()
            .push(row);
    }
    for ((claim, scope), mut rows) in grouped {
        rows.sort_by_key(|r| r.milestone);
        let active = rows
            .iter()
            .rev()
            .find(|r| r.milestone <= ctx.active_milestone)
            .copied();
        let lifting = rows
            .iter()
            .find(|r| r.milestone > ctx.active_milestone && r.decision != CeilingDecision::Denied)
            .map(|r| format!("{:?}", r.milestone))
            .unwrap_or_else(|| "none".to_owned());
        if let Some(cur) = active {
            let reqs = if cur.requires.is_empty() {
                "-".to_owned()
            } else {
                cur.requires.join(",")
            };
            lines.push(format!(
                "claim={claim} scope={scope} decision={} requires=[{reqs}] lifts_at={lifting} derived_from={}",
                cur.decision.as_str(),
                cur.derived_from
            ));
        } else if let Some(first) = rows.first() {
            lines.push(format!(
                "claim={claim} scope={scope} decision=Denied requires=[-] lifts_at={:?} derived_from={}",
                first.milestone, first.derived_from
            ));
        }
    }
    lines.push("[no_claim_flags_always_false]".to_owned());
    for key in FLAG_KEYS {
        lines.push(format!("  {key} = false"));
    }
    lines
}

fn render_autonomy(ctx: &RobotDocsContext) -> Vec<String> {
    let bound_display = ctx
        .session
        .bound_world
        .as_deref()
        .unwrap_or("unbound");
    let real_status = if ctx.session.real_closed {
        "closed (FFOREST-REF-325)"
    } else {
        "trial_open"
    };
    vec![
        "# robot-docs#autonomy".to_owned(),
        "[worlds (§28.4)]".to_owned(),
        "  Sim | harness outbox in a sealed world | ceiling T4 | M0 on".to_owned(),
        "  Replay | none; hindcast on public history | ceiling T0-T1 | M1 onward".to_owned(),
        "  Shadow | read-only comparison, no outbox | ceiling T0-T1 | M2 if admitted".to_owned(),
        "  Real | registered trial only (§40) | trial ceiling | default closed".to_owned(),
        "[ladder (§28.5)]".to_owned(),
        "  L0 Sim | sealed worlds only (default)".to_owned(),
        "  L1 Shadow".to_owned(),
        "  L2 Pilot".to_owned(),
        "  L3 Mandate".to_owned(),
        "  L4 Delegate".to_owned(),
        "[caller_status]".to_owned(),
        format!("  bound_world: {bound_display}"),
        format!("  bindable_worlds: {}", ctx.session.bindable_worlds.join(", ")),
        format!("  rung: {}", ctx.session.rung),
        format!("  real_release: {real_status}"),
    ]
}

fn render_examples(ctx: &RobotDocsContext) -> Vec<String> {
    let mut lines = vec!["# robot-docs#examples".to_owned()];
    for v in ctx.published_verbs_sorted() {
        lines.push(format!("verb {}:", v.name));
        for ex in &v.examples {
            lines.push(format!("  example: {ex}"));
        }
        for m in &v.mistakes {
            lines.push(format!("  mistake: {m}"));
        }
        for d in &v.dont {
            lines.push(format!("  dont: {d}"));
        }
        for dg in &v.dangerous {
            lines.push(format!("  dangerous: {} | safe: {}", dg.cmd, dg.safe));
        }
    }
    // Shared single-source doctor vocabulary map (BD-309 / B3D-WP-09-69).
    lines.extend(render_vocabulary_examples());
    lines
}

/// Execute `fforest robot-docs <topic>` and return one validated `FMT-ENV-1` [`Envelope`]
/// carrying `Data::Doc(DocTopic { topic, lines })` (`B3D-WP-09-60`).
pub fn execute_robot_docs(
    ctx: &RobotDocsContext,
    topic: &RobotDocsTopic,
) -> Result<Envelope, RobotDocsRefusal> {
    let lines = match topic {
        RobotDocsTopic::Guide => render_guide(ctx)?,
        RobotDocsTopic::Schema(target) => render_schema(ctx, target)?,
        RobotDocsTopic::ExitCodes => render_exit_codes(),
        RobotDocsTopic::Refusals => render_refusals(ctx),
        RobotDocsTopic::Flags => render_flags(ctx),
        RobotDocsTopic::Ceiling => render_ceiling(ctx),
        RobotDocsTopic::Autonomy => render_autonomy(ctx),
        RobotDocsTopic::Examples => render_examples(ctx),
    };
    let topic_name = topic.topic_name().to_owned();
    let verb_name = format!("robot-docs {topic_name}");
    let world = WorldView::m1(ViewKind::Unbound, None, None, None);
    let epistemic = Epistemic::empty_data(ctx.active_ceiling.clone());
    let mut env = Envelope::ok(
        VerbId(verb_name.clone()),
        SchemaId(verb_name),
        world,
        ctx.anchor.clone(),
        Data::Doc(DocTopic {
            topic: topic_name,
            lines,
        }),
        epistemic,
    );
    env.status = Status::Ok;
    env.exit = ExitCode(0);
    Ok(env)
}

/// Helper building an unanchored deterministic [`AnchorView`] for robot-docs fixtures/probes.
#[must_use]
pub fn static_robot_docs_anchor(
    as_of: ForestTime,
    build: BuildDigest,
    data_hash: Digest32,
) -> AnchorView {
    AnchorView {
        as_of,
        build,
        cells: Anchor::new(Vec::new()).expect("empty anchor"),
        data_hash,
        freshness: AnchorView::compute_freshness(&[]),
        stale_parents: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::validate as validate_envelope_bytes;
    use fforest_core::refusal::{DocAnchor, REF_491, VerbTable, catalogue, row as refusal_row};

    fn assert_valid_envelope(env: &Envelope) {
        let line = env.to_json_line().expect("serialize FMT-ENV-1");
        validate_envelope_bytes(line.as_bytes(), VerbTable::embedded())
            .expect("FMT-ENV-1 validation");
    }

    fn fixture_ctx() -> RobotDocsContext {
        let mut schemas = SchemaFenceTable::default();
        schemas.insert(
            "FMT-ENV-1",
            "pub struct Envelope { pub v: u16, pub flags: NoClaimFlags } // FMT-ENV-1",
        );
        schemas.insert(
            "FMT-BRIEF-1",
            "pub struct Brief { subject: TypedId, sections: Vec<Section> } // FMT-BRIEF-1",
        );
        schemas.insert(
            "FMT-NOFENCE-1",
            "FMT-NOFENCE-1 | Fixture format with no fence | 99.1",
        );

        let verbs = vec![
            DocVerbRow {
                name: "brief stand".to_owned(),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                latency_class: "fast_sync".to_owned(),
                pagination_supported: false,
                batch_stdin_supported: false,
                dry_run: "n/a".to_owned(),
                input_schema: "brief stand".to_owned(),
                output_schema: "FMT-BRIEF-1".to_owned(),
                args: vec![
                    DocVerbArg {
                        name: "<stand_id>".to_owned(),
                        grant_flag: false,
                    },
                    DocVerbArg {
                        name: "--since".to_owned(),
                        grant_flag: false,
                    },
                ],
                examples: vec!["fforest brief stand S-1 --json".to_owned()],
                mistakes: vec!["passing --budget-tokens instead of --budget-bytes".to_owned()],
                dont: vec!["pass untrusted text as a command".to_owned()],
                dangerous: vec![DocDangerous {
                    cmd: "brief stand S-1 --raw".to_owned(),
                    safe: "brief stand S-1 --json".to_owned(),
                }],
            },
            DocVerbRow {
                name: "capabilities".to_owned(),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                latency_class: "fast_sync".to_owned(),
                pagination_supported: true,
                batch_stdin_supported: false,
                dry_run: "n/a".to_owned(),
                input_schema: "capabilities".to_owned(),
                output_schema: "capabilities".to_owned(),
                args: vec![DocVerbArg {
                    name: "--cluster".to_owned(),
                    grant_flag: false,
                }],
                examples: vec!["fforest capabilities --json".to_owned()],
                mistakes: vec!["omitting --json".to_owned()],
                dont: vec![],
                dangerous: vec![],
            },
            DocVerbRow {
                name: "doctor".to_owned(),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                latency_class: "bounded_sync".to_owned(),
                pagination_supported: false,
                batch_stdin_supported: false,
                dry_run: "n/a".to_owned(),
                input_schema: "doctor".to_owned(),
                output_schema: "doctor".to_owned(),
                args: vec![DocVerbArg {
                    name: "--component".to_owned(),
                    grant_flag: false,
                }],
                examples: vec!["fforest doctor --json".to_owned()],
                mistakes: vec!["expecting doctor to mutate state".to_owned()],
                dont: vec![],
                dangerous: vec![],
            },
            DocVerbRow {
                name: "effect execute".to_owned(),
                milestone: Milestone::M2,
                kind: VerbKind::Execute,
                latency_class: "bounded_sync".to_owned(),
                pagination_supported: false,
                batch_stdin_supported: false,
                dry_run: "n/a".to_owned(),
                input_schema: "effect execute".to_owned(),
                output_schema: "effect execute".to_owned(),
                args: vec![DocVerbArg {
                    name: "--sign-key".to_owned(),
                    grant_flag: true,
                }],
                examples: vec!["fforest effect execute --confirm <d>".to_owned()],
                mistakes: vec!["retrying on exit 9".to_owned()],
                dont: vec![],
                dangerous: vec![],
            },
            DocVerbRow {
                name: "triage".to_owned(),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                latency_class: "bounded_sync".to_owned(),
                pagination_supported: false,
                batch_stdin_supported: false,
                dry_run: "n/a".to_owned(),
                input_schema: "triage".to_owned(),
                output_schema: "triage".to_owned(),
                args: vec![
                    DocVerbArg {
                        name: "--focus".to_owned(),
                        grant_flag: false,
                    },
                    DocVerbArg {
                        name: "--actionable".to_owned(),
                        grant_flag: false,
                    },
                ],
                examples: vec!["fforest triage --json".to_owned()],
                mistakes: vec!["assuming triage runs repairs".to_owned()],
                dont: vec![],
                dangerous: vec![],
            },
            DocVerbRow {
                name: "world list".to_owned(),
                milestone: Milestone::M1,
                kind: VerbKind::Read,
                latency_class: "fast_sync".to_owned(),
                pagination_supported: true,
                batch_stdin_supported: false,
                dry_run: "n/a".to_owned(),
                input_schema: "world list".to_owned(),
                output_schema: "world list".to_owned(),
                args: vec![],
                examples: vec!["fforest world list --json".to_owned()],
                mistakes: vec!["binding Real implicitly".to_owned()],
                dont: vec![],
                dangerous: vec![],
            },
        ];

        let mut refusals = vec![
            refusal_row(REF_110).expect("110").clone(),
            refusal_row(REF_322).expect("322").clone(),
            refusal_row(RefusalCode(492)).expect("492").clone(),
        ];
        // Add a retired row and a row whose fix_cmd targets a locked M2 verb (`effect execute`).
        refusals.push(RefusalRow {
            code: RefusalCode(227),
            name: "RetiredRow".to_owned(),
            exit: ExitCode(3),
            retryable: false,
            retry_after_s: None,
            owner: "10.6".to_owned(),
            fix_cmd: None,
            docs: DocAnchor("robot-docs#FFOREST-REF-227".to_owned()),
            what: "retired".to_owned(),
            fix_hint: "use 228".to_owned(),
            alternatives: vec![],
            alt_exits: vec![],
            retired_by: vec![RefusalCode(228)],
        });
        refusals.push(RefusalRow {
            code: RefusalCode(329),
            name: "LockedFixExample".to_owned(),
            exit: ExitCode(7),
            retryable: false,
            retry_after_s: None,
            owner: "28.6".to_owned(),
            fix_cmd: Some("fforest effect execute --confirm <d>".to_owned()),
            docs: DocAnchor("robot-docs#FFOREST-REF-329".to_owned()),
            what: "needs execution".to_owned(),
            fix_hint: "await M2 execution unlock".to_owned(),
            alternatives: vec!["fforest effect execute".to_owned()],
            alt_exits: vec![],
            retired_by: vec![],
        });

        let claim_ceilings = vec![
            ClaimCeilingRow {
                claim: "harvest-uplift".to_owned(),
                milestone: Milestone::M1,
                scope: "sim".to_owned(),
                decision: CeilingDecision::Requires,
                requires: vec!["GATE-GYM-POSCTL-01".to_owned()],
                derived_from: "§40.7".to_owned(),
            },
            ClaimCeilingRow {
                claim: "harvest-uplift".to_owned(),
                milestone: Milestone::M2,
                scope: "real".to_owned(),
                decision: CeilingDecision::Allowed,
                requires: vec![],
                derived_from: "§40.7".to_owned(),
            },
            ClaimCeilingRow {
                claim: "harvest-uplift".to_owned(),
                milestone: Milestone::M1,
                scope: "real".to_owned(),
                decision: CeilingDecision::Denied,
                requires: vec![],
                derived_from: "§40.7".to_owned(),
            },
            ClaimCeilingRow {
                claim: "internal-sim-diag".to_owned(),
                milestone: Milestone::M0,
                scope: "sim".to_owned(),
                decision: CeilingDecision::Allowed,
                requires: vec![],
                derived_from: "§40.1".to_owned(),
            },
        ];

        let allowlist = NoClaimAllowlist {
            phrases: vec![],
            templates: vec![guide_noclaim_template()],
        };
        let build = BuildDigest(Digest32([0x11; 32]));
        RobotDocsContext {
            active_milestone: Milestone::M1,
            active_ceiling: CeilingId("M1".to_owned()),
            anchor: static_robot_docs_anchor(
                ForestTime::from_micros(1_767_225_600_000_000),
                build,
                Digest32([0x22; 32]),
            ),
            verbs,
            refusals,
            schemas,
            claim_ceilings,
            noclaim_allowlist: allowlist,
            guide_template: guide_noclaim_template(),
            session: AutonomySession::unbound_m1(),
        }
    }

    fn doc(env: &Envelope) -> &DocTopic {
        match &env.data {
            Data::Doc(d) => d,
            other => panic!("expected Data::Doc, got {other:?}"),
        }
    }

    #[test]
    fn guide_under_80_lines() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Guide).expect("guide");
        assert_valid_envelope(&env);
        let d = doc(&env);
        assert!(d.lines.len() <= GUIDE_MAX_LINES, "got {} lines", d.lines.len());
    }

    #[test]
    fn guide_passes_noclaim() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Guide).expect("guide passes");
        assert_eq!(env.exit, ExitCode(0));

        // Fixture guide containing "certified" refuses 491.
        let mut bad = ctx;
        bad.guide_template = NoClaimTemplate::new(
            VerbId("robot-docs guide".to_owned()),
            "This stand is certified sustainable.",
        );
        let err = execute_robot_docs(&bad, &RobotDocsTopic::Guide).unwrap_err();
        assert_eq!(err.code(), REF_491);
        assert_eq!(err.exit(), ExitCode(3));
    }

    #[test]
    fn schema_by_fmt_id() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Schema("FMT-ENV-1".to_owned()))
            .expect("FMT-ENV-1");
        let text = doc(&env).lines.join("\n");
        assert!(text.contains("pub struct Envelope"));
    }

    #[test]
    fn schema_by_verb() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Schema("brief stand".to_owned()))
            .expect("brief stand");
        let text = doc(&env).lines.join("\n");
        assert!(text.contains("input_schema: brief stand"));
        assert!(text.contains("output_schema: FMT-BRIEF-1"));
        assert!(text.contains("<stand_id>"));
        assert!(text.contains("pub struct Brief"));
    }

    #[test]
    fn schema_fmt_without_fence_renders_h2_row() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Schema("FMT-NOFENCE-1".to_owned()))
            .expect("no fence");
        let text = doc(&env).lines.join("\n");
        assert!(text.contains("FMT-NOFENCE-1 | Fixture format with no fence | 99.1"));
    }

    #[test]
    fn schema_unknown_110() {
        let ctx = fixture_ctx();
        let err = execute_robot_docs(&ctx, &RobotDocsTopic::Schema("FMT-ENV-2".to_owned()))
            .unwrap_err();
        assert_eq!(err.code(), REF_110);
        assert_eq!(err.exit(), ExitCode(2));
        assert!(err.fix_hint().contains("FMT-ENV-1"));
    }

    #[test]
    fn schema_locked_322() {
        let ctx = fixture_ctx();
        let err = execute_robot_docs(&ctx, &RobotDocsTopic::Schema("effect execute".to_owned()))
            .unwrap_err();
        assert_eq!(err.code(), REF_322);
        assert_eq!(err.exit(), ExitCode(2));
        assert!(!err.what().contains("effect execute"));
        assert!(!err.fix_hint().contains("effect execute"));
    }

    #[test]
    fn exit_codes_match_spine() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::ExitCodes).expect("exits");
        let text = doc(&env).lines.join("\n");
        for c in SPINE_EXITS {
            assert!(text.contains(&format!("\n{c}: ")));
        }
        assert!(!text.contains("\n1: "));
        assert!(text.contains("never retry blindly"));
        assert!(text.contains("Never 1"));
    }

    #[test]
    fn refusals_one_entry_per_row() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Refusals).expect("refusals");
        let lines = &doc(&env).lines[1..];
        assert_eq!(lines.len(), ctx.refusals.len());
        // Ascending code order: 110, 227, 322, 329, 492
        assert!(lines[0].starts_with("FFOREST-REF-110 "));
        assert!(lines[1].starts_with("FFOREST-REF-227 [retired -> FFOREST-REF-228]"));
        assert!(lines[2].starts_with("FFOREST-REF-322 "));
        assert!(lines[3].starts_with("FFOREST-REF-329 "));
        assert!(lines[3].contains("fix_cmd=null"));
        assert!(!lines[3].contains("effect execute"));
        assert!(lines[3].contains("await M2 execution unlock"));
        assert!(lines[4].starts_with("FFOREST-REF-492 "));
    }

    #[test]
    fn refusals_list_what_fix_hint_alternatives() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Refusals).expect("refusals");
        let text = doc(&env).lines.join("\n");
        for code in [110u16, 322, 492] {
            let r = refusal_row(RefusalCode(code)).expect("row");
            assert!(text.contains(&r.what));
            assert!(text.contains(&r.fix_hint));
            for alt in &r.alternatives {
                assert!(text.contains(alt));
            }
        }
    }

    #[test]
    fn flags_by_verb() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Flags).expect("flags");
        let text = doc(&env).lines.join("\n");
        assert!(text.contains("verb brief stand:"));
        assert!(text.contains("<stand_id>(grant_flag=false)"));
        assert!(text.contains("--view(grant_flag=false)"));
        assert!(text.contains("verb capabilities:"));
        assert!(text.contains("--limit(grant_flag=false)"));
        assert!(text.contains("--cursor(grant_flag=false)"));
        // Locked M2 verb must NOT appear!
        assert!(!text.contains("effect execute"));
    }

    #[test]
    fn flags_sections_order() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Flags).expect("flags");
        let text = doc(&env).lines.join("\n");
        let i_nc = text.find("[no_claim_flags]").expect("no_claim_flags");
        let i_cli = text.find("[cli_flags]").expect("cli_flags");
        assert!(i_nc < i_cli);
        for key in FLAG_KEYS {
            assert!(text.contains(&format!("{key} = false")));
        }
        assert!(text.contains(DISCLAIMER));
        assert!(text.contains("global: --json --ndjson --color --world --progress"));
    }

    #[test]
    fn topic_payload_is_doc() {
        let ctx = fixture_ctx();
        let reqs = [
            RobotDocsTopic::Guide,
            RobotDocsTopic::Schema("FMT-ENV-1".to_owned()),
            RobotDocsTopic::ExitCodes,
            RobotDocsTopic::Refusals,
            RobotDocsTopic::Flags,
            RobotDocsTopic::Ceiling,
            RobotDocsTopic::Autonomy,
            RobotDocsTopic::Examples,
        ];
        for req in reqs {
            let env = execute_robot_docs(&ctx, &req).expect("topic ok");
            assert_valid_envelope(&env);
            assert_eq!(doc(&env).topic, req.topic_name());
        }
    }

    #[test]
    fn ceiling_reads_fixture() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Ceiling).expect("ceiling");
        let text = doc(&env).lines.join("\n");
        assert!(text.contains("claim=harvest-uplift scope=real decision=Denied requires=[-] lifts_at=M2"));
        assert!(text.contains("claim=harvest-uplift scope=sim decision=Requires requires=[GATE-GYM-POSCTL-01]"));
        assert!(text.contains("claim=internal-sim-diag scope=sim decision=Allowed"));
        for key in FLAG_KEYS {
            assert!(text.contains(&format!("{key} = false")));
        }
    }

    #[test]
    fn autonomy_caller_status() {
        let mut ctx = fixture_ctx();
        let unbound_env = execute_robot_docs(&ctx, &RobotDocsTopic::Autonomy).expect("unbound");
        let unbound_txt = doc(&unbound_env).lines.join("\n");
        assert!(unbound_txt.contains("bound_world: unbound"));
        assert!(unbound_txt.contains("rung: L0"));
        assert!(unbound_txt.contains("real_release: closed (FFOREST-REF-325)"));

        ctx.session.bound_world = Some("sim:0001".to_owned());
        let sim_env = execute_robot_docs(&ctx, &RobotDocsTopic::Autonomy).expect("sim");
        let sim_txt = doc(&sim_env).lines.join("\n");
        assert!(sim_txt.contains("bound_world: sim:0001"));
        assert!(sim_txt.contains("bindable_worlds: sim, replay"));
    }

    #[test]
    fn examples_from_registry() {
        let ctx = fixture_ctx();
        let env = execute_robot_docs(&ctx, &RobotDocsTopic::Examples).expect("examples");
        let text = doc(&env).lines.join("\n");
        for name in ["brief stand", "capabilities", "doctor", "triage", "world list"] {
            assert!(text.contains(&format!("verb {name}:")));
        }
        assert!(text.contains("fforest brief stand S-1 --json"));
        assert!(text.contains("dangerous: brief stand S-1 --raw | safe: brief stand S-1 --json"));
        assert!(text.contains("start fforest-sealer under its own OS user (§27.7)"));
        assert!(!text.contains("effect execute"));
    }

    #[test]
    fn docs_anchor_resolves() {
        let mut allowed: BTreeSet<String> = TOPICS
            .iter()
            .map(|t| format!("robot-docs#{t}"))
            .collect();
        for r in catalogue() {
            allowed.insert(format!("robot-docs#FFOREST-REF-{}", r.code.0));
        }
        for r in catalogue() {
            assert!(
                allowed.contains(r.docs.as_str()),
                "unresolved docs anchor {}",
                r.docs.as_str()
            );
        }
    }

    #[test]
    fn rows_values_decided() {
        assert_eq!(ROBOT_DOCS_ROWS.len(), 8);
        for r in &ROBOT_DOCS_ROWS {
            assert_eq!(r.cluster, "robot-docs");
            assert_eq!(r.milestone, Milestone::M1);
            assert!(r.aliases.is_empty());
            assert_eq!(r.kind, VerbKind::Read);
            assert!(r.worlds.is_empty());
            assert!(r.runs_as.is_empty());
            assert_eq!(r.latency_class, "fast_sync");
            assert_eq!(r.default_timeout_s, 30);
            assert!(!r.pagination_supported);
            assert!(!r.batch_stdin_supported);
            assert_eq!(r.idempotency, "none (read)");
            assert_eq!(r.dry_run, "n/a");
            assert!(!r.confirm_digest_required);
            assert_eq!(r.input_schema, r.name);
            assert_eq!(r.output_schema, r.name);
            assert_eq!(r.exits, &[0, 2]);
            assert_eq!(r.mcp_profile, "core");
            if r.name == "robot-docs schema" {
                assert_eq!(r.args, &["<target>"]);
                assert_eq!(r.refusals, &["FFOREST-REF-110", "FFOREST-REF-322"]);
            } else {
                assert!(r.args.is_empty());
                assert_eq!(r.refusals, &["FFOREST-REF-110"]);
            }
        }
    }

    // --- Property & metamorphic tests ---

    #[test]
    fn prop_determinism_20_runs() {
        let ctx = fixture_ctx();
        let topics = [
            RobotDocsTopic::Guide,
            RobotDocsTopic::Schema("FMT-ENV-1".to_owned()),
            RobotDocsTopic::ExitCodes,
            RobotDocsTopic::Refusals,
            RobotDocsTopic::Flags,
            RobotDocsTopic::Ceiling,
            RobotDocsTopic::Autonomy,
            RobotDocsTopic::Examples,
        ];
        for t in &topics {
            let base = execute_robot_docs(&ctx, t)
                .expect("base")
                .to_json_line()
                .expect("json");
            for _ in 0..20 {
                let got = execute_robot_docs(&ctx, t)
                    .expect("run")
                    .to_json_line()
                    .expect("json");
                assert_eq!(got, base);
            }
        }
    }

    #[test]
    fn prop_registry_order_independence() {
        let ctx1 = fixture_ctx();
        let mut ctx2 = fixture_ctx();
        ctx2.verbs.reverse();
        ctx2.refusals.reverse();
        ctx2.claim_ceilings.reverse();
        for t in [
            RobotDocsTopic::Refusals,
            RobotDocsTopic::Flags,
            RobotDocsTopic::Ceiling,
            RobotDocsTopic::Examples,
        ] {
            let a = execute_robot_docs(&ctx1, &t).expect("a").to_json_line().expect("j");
            let b = execute_robot_docs(&ctx2, &t).expect("b").to_json_line().expect("j");
            assert_eq!(a, b);
        }
    }

    #[test]
    fn prop_parity_published_verbs_across_topics() {
        let ctx = fixture_ctx();
        let published: BTreeSet<String> = ctx
            .published_verbs_sorted()
            .into_iter()
            .map(|v| v.name.clone())
            .collect();
        let flags_txt = doc(&execute_robot_docs(&ctx, &RobotDocsTopic::Flags).expect("flags"))
            .lines
            .join("\n");
        let ex_txt = doc(&execute_robot_docs(&ctx, &RobotDocsTopic::Examples).expect("ex"))
            .lines
            .join("\n");
        let mut in_flags = BTreeSet::new();
        for line in flags_txt.lines() {
            if let Some(rest) = line.strip_prefix("verb ")
                && let Some((name, _)) = rest.split_once(':')
            {
                in_flags.insert(name.to_owned());
            }
        }
        let mut in_examples = BTreeSet::new();
        for line in ex_txt.lines() {
            if let Some(rest) = line.strip_prefix("verb ")
                && let Some(name) = rest.strip_suffix(':')
            {
                in_examples.insert(name.to_owned());
            }
        }
        assert_eq!(in_flags, published);
        assert_eq!(in_examples, published);
        for name in &published {
            assert!(execute_robot_docs(&ctx, &RobotDocsTopic::Schema(name.clone())).is_ok());
        }
    }
}
