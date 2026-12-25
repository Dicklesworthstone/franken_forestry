//! §29.7 / §11.4 refusal renderer that teaches the agent its next move (`BD-304`,
//! `B3D-WP-01a-14`, `B3D-WP-01a-61`, `B3D-WP-01a-64`, `B3D-WP-09-05`, `B3D-WP-09-12`,
//! `B3D-WP-09-21`, `B3D-WP-09-24`, `B3D-WP-09-26`).
//!
//! Pure U-layer renderer (`BitwisePortable`, zero `HashMap` iteration). Only runtime-held IDs
//! enter `fix_cmd` (`INV-AUTH-8`); untrusted/imported bytes never reach `fix_cmd`,
//! `alternatives`, `what`, or `fix_hint` (`ADR-FIELD-02`). `fix_hint` is inert prose and never
//! parsed or executed.

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{RegistryRef, RoleId, TypedId, VerbId, load_id_rows};
use fforest_core::refusal::{
    Arg, ArgName, CommandRef, DocAnchor, ExitCode, IdPrefix, InputNeed, Locator, Milestone,
    REF_110, RefusalCode, RefusalError, RefusalRow, StaleRef, VerbKind, catalogue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Registered `FFOREST_*` environment variables checked by [`unknown_env_var_hint`].
pub const REGISTERED_ENV_VARS: &[&str] = &[
    "FFOREST_WORLD",
    "FFOREST_JSON",
    "FFOREST_NDJSON",
    "FFOREST_COLOR",
    "FFOREST_STORE",
    "FFOREST_HOME",
    "FFOREST_PROFILE",
    "FFOREST_AS_OF",
    "FFOREST_TENANT",
];

/// Quarantined untrusted text carried in a request context (`INV-AUTH-8`, `ADR-FIELD-02`).
///
/// The renderer MUST NEVER copy any byte of `UntrustedText` into `fix_cmd`, `alternatives`,
/// `what`, or `fix_hint`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UntrustedText(pub String);

/// One verb argument descriptor consumed by the refusal renderer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderVerbArg {
    pub name: String,
    pub id_kind: Option<String>,
    pub id_discovery: Option<String>,
}

/// One published verb row consumed by the refusal renderer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderVerbRow {
    pub name: String,
    pub milestone: Milestone,
    pub kind: VerbKind,
    pub aliases: Vec<String>,
    pub runs_as: Vec<String>,
    pub args: Vec<RenderVerbArg>,
}

impl RenderVerbRow {
    pub fn is_mutating(&self) -> bool {
        matches!(
            self.kind,
            VerbKind::Prepare | VerbKind::Execute | VerbKind::Commit | VerbKind::Admin
        )
    }

    pub fn arg(&self, name: &str) -> Option<&RenderVerbArg> {
        self.args.iter().find(|a| a.name == name)
    }
}

/// One refusal catalogue row consumed by the renderer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderRefusalRow {
    pub code: RefusalCode,
    pub exit: ExitCode,
    pub retryable: bool,
    pub retry_after_s: Option<u32>,
    pub what: String,
    pub fix_cmd: Option<String>,
    pub fix_hint: String,
    pub alternatives: Vec<String>,
    pub docs: DocAnchor,
    pub retired: bool,
}

impl RenderRefusalRow {
    pub fn from_core_row(row: &RefusalRow) -> Self {
        Self {
            code: row.code,
            exit: row.exit,
            retryable: row.retryable,
            retry_after_s: row.retry_after_s,
            what: row.what.clone(),
            fix_cmd: row.fix_cmd.clone(),
            fix_hint: row.fix_hint.clone(),
            alternatives: row.alternatives.clone(),
            docs: row.docs.clone(),
            retired: !row.retired_by.is_empty() || row.code.is_retired(),
        }
    }
}

/// Registry view passed to [`render_refusal`] and [`render_usage_error`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderRegistry {
    pub verbs: BTreeMap<String, RenderVerbRow>,
    pub refusals: BTreeMap<RefusalCode, RenderRefusalRow>,
    /// Map of `ids.toml` `type_name` -> optional uppercase prefix (e.g. `"CampaignId" -> "CAMP"`).
    pub id_prefixes: BTreeMap<String, String>,
    pub ceiling: Milestone,
    pub env_vars: Vec<String>,
}

impl RenderRegistry {
    /// Load the embedded core refusal catalogue, `registries/ids.toml`, and `registries/verbs.toml`
    /// at `ceiling`.
    pub fn embedded(ceiling: Milestone) -> Result<Self, RefusalError> {
        let mut refusals = BTreeMap::new();
        for row in catalogue() {
            refusals.insert(row.code, RenderRefusalRow::from_core_row(row));
        }
        let id_rows = load_id_rows(include_str!("../../../registries/ids.toml"))
            .map_err(|e| RefusalError {
                field: "ids.toml".to_owned(),
                message: e.to_string(),
            })?;
        let mut id_prefixes = BTreeMap::new();
        for row in id_rows {
            if let Some(prefix) = row.prefix {
                id_prefixes.insert(row.type_name, prefix);
            }
        }
        let verbs = parse_verbs_toml(include_bytes!("../../../registries/verbs.toml"))?;
        Ok(Self {
            verbs,
            refusals,
            id_prefixes,
            ceiling,
            env_vars: REGISTERED_ENV_VARS.iter().map(|s| (*s).to_owned()).collect(),
        })
    }

    /// Build the 10-snapshot fixture registry copying the plan rows (`BD-304` §Ten refusal snapshots),
    /// parameterized by `ceiling` (`Milestone::M2` for snapshots 1–10; `Milestone::M1` for the
    /// companion `snapshot_01_315_m1_ceiling_null` test).
    pub fn snapshot_fixture(ceiling: Milestone) -> Self {
        let mut reg = Self::embedded(ceiling).expect("embedded registry");
        let add_verb = |verbs: &mut BTreeMap<String, RenderVerbRow>,
                        name: &str,
                        milestone: Milestone,
                        kind: VerbKind,
                        aliases: &[&str],
                        runs_as: &[&str],
                        args: &[(&str, Option<&str>, Option<&str>)]| {
            verbs.insert(
                name.to_owned(),
                RenderVerbRow {
                    name: name.to_owned(),
                    milestone,
                    kind,
                    aliases: aliases.iter().map(|s| (*s).to_owned()).collect(),
                    runs_as: runs_as.iter().map(|s| (*s).to_owned()).collect(),
                    args: args
                        .iter()
                        .map(|(n, k, d)| RenderVerbArg {
                            name: (*n).to_owned(),
                            id_kind: k.map(str::to_owned),
                            id_discovery: d.map(str::to_owned),
                        })
                        .collect(),
                },
            );
        };

        add_verb(
            &mut reg.verbs,
            "triage",
            Milestone::M0,
            VerbKind::Read,
            &["overview"],
            &[],
            &[
                ("--json", None, None),
                ("--ndjson", None, None),
                ("--world", Some("WorldId"), Some("fforest world list")),
                ("--campaign", Some("CampaignId"), Some("fforest gym campaign list")),
                ("--question", Some("QuestionId"), Some("fforest forecast ledger")),
            ],
        );
        add_verb(
            &mut reg.verbs,
            "world list",
            Milestone::M0,
            VerbKind::Read,
            &[],
            &[],
            &[("--json", None, None)],
        );
        add_verb(
            &mut reg.verbs,
            "world show",
            Milestone::M0,
            VerbKind::Read,
            &[],
            &[],
            &[("--json", None, None)],
        );
        add_verb(
            &mut reg.verbs,
            "capabilities",
            Milestone::M0,
            VerbKind::Read,
            &[],
            &[],
            &[("--json", None, None)],
        );
        add_verb(
            &mut reg.verbs,
            "gym campaign list",
            Milestone::M1,
            VerbKind::Read,
            &[],
            &[],
            &[("--json", None, None)],
        );
        add_verb(
            &mut reg.verbs,
            "gym qualify",
            Milestone::M1,
            VerbKind::Read,
            &[],
            &[],
            &[
                ("--commit", None, None),
                ("--campaign", Some("CampaignId"), Some("fforest gym campaign list")),
                ("--dry-run", None, None),
                ("--json", None, None),
            ],
        );
        add_verb(
            &mut reg.verbs,
            "effect show",
            Milestone::M2,
            VerbKind::Read,
            &[],
            &[],
            &[("<digest>", None, None), ("--json", None, None)],
        );
        add_verb(
            &mut reg.verbs,
            "effect reconcile",
            Milestone::M2,
            VerbKind::Read,
            &[],
            &[],
            &[
                ("--occurrence", Some("OccurrenceId"), None),
                ("--evidence", None, None),
                ("--json", None, None),
            ],
        );
        add_verb(
            &mut reg.verbs,
            "qual seal",
            Milestone::M1,
            VerbKind::Admin,
            &[],
            &["qual:admin"],
            &[("--campaign", Some("CampaignId"), None)],
        );

        let add_ref = |map: &mut BTreeMap<RefusalCode, RenderRefusalRow>,
                       code: u16,
                       exit: u8,
                       retryable: bool,
                       what: &str,
                       fix_cmd: Option<&str>,
                       fix_hint: &str,
                       alternatives: &[&str]| {
            map.insert(
                RefusalCode(code),
                RenderRefusalRow {
                    code: RefusalCode(code),
                    exit: ExitCode::new(exit).expect("valid exit"),
                    retryable,
                    retry_after_s: None,
                    what: what.to_owned(),
                    fix_cmd: fix_cmd.map(str::to_owned),
                    fix_hint: fix_hint.to_owned(),
                    alternatives: alternatives.iter().map(|s| (*s).to_owned()).collect(),
                    docs: DocAnchor::new(format!("robot-docs#FFOREST-REF-{code:03}"))
                        .expect("valid docs"),
                    retired: false,
                },
            );
        };

        add_ref(
            &mut reg.refusals,
            315,
            6,
            false,
            "effect occurrence requires reconciliation before retrying",
            Some("fforest effect reconcile --occurrence <id> --evidence {ref}"),
            "reconcile occurrence <id> with external evidence {ref}",
            &[],
        );
        add_ref(
            &mut reg.refusals,
            328,
            7,
            false,
            "effect authorization proof is missing or incomplete",
            Some("fforest effect show <digest>"),
            "inspect effect <digest> and supply required authorization evidence",
            &[],
        );
        add_ref(
            &mut reg.refusals,
            322,
            2,
            false,
            "verb is locked at the current build milestone",
            Some("fforest capabilities --json"),
            "run capabilities to inspect verbs active at this milestone",
            &[],
        );
        add_ref(
            &mut reg.refusals,
            308,
            7,
            false,
            "world binding does not match the requested verb world",
            Some("fforest world show"),
            "inspect the active world binding or pass an explicit --world",
            &["fforest world list"],
        );
        add_ref(
            &mut reg.refusals,
            330,
            7,
            false,
            "principal does not hold the required administrative role",
            Some("fforest qual seal --campaign <c>"),
            "invoke with a principal holding the required role",
            &[],
        );
        add_ref(
            &mut reg.refusals,
            624,
            3,
            false,
            "campaign budget limit exceeded",
            None,
            "stay within the declared campaign budget limit",
            &[],
        );
        add_ref(
            &mut reg.refusals,
            613,
            3,
            false,
            "qualification submission requires matching commit and campaign",
            Some("fforest gym qualify --commit <d> --campaign <c> --dry-run"),
            "re-run qualification dry-run for commit <d> and campaign <c>",
            &[],
        );

        reg
    }
}

/// Runtime context supplied by the raising guard (`INV-AUTH-8`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderContext {
    pub held_ids: BTreeMap<String, TypedId>,
    pub where_: Locator,
    pub rule_why: Option<RegistryRef>,
    pub stale_refs: Vec<StaleRef>,
    pub principal_roles: BTreeSet<String>,
    pub refused_verb: Option<String>,
    pub refused_argv: Vec<String>,
    pub extra_requires_input: Vec<InputNeed>,
    pub limit_detail: Option<(String, String)>,
    pub untrusted: Vec<UntrustedText>,
}

impl RenderContext {
    pub fn at(where_path: &str) -> Result<Self, RefusalError> {
        Ok(Self {
            held_ids: BTreeMap::new(),
            where_: Locator::new(where_path)?,
            rule_why: None,
            stale_refs: Vec::new(),
            principal_roles: BTreeSet::new(),
            refused_verb: None,
            refused_argv: Vec::new(),
            extra_requires_input: Vec::new(),
            limit_detail: None,
            untrusted: Vec::new(),
        })
    }

    pub fn hold_id(mut self, key: &str, id: &str) -> Result<Self, RefusalError> {
        let typed = TypedId::new(id).map_err(|_| RefusalError {
            field: format!("held_ids.{key}"),
            message: "invalid TypedId".to_owned(),
        })?;
        self.held_ids.insert(key.to_owned(), typed);
        Ok(self)
    }

    pub fn with_role(mut self, role: &str) -> Self {
        self.principal_roles.insert(role.to_owned());
        self
    }

    pub fn with_rule_why(mut self, why: &str) -> Result<Self, RefusalError> {
        let reg = RegistryRef::new(why).map_err(|_| RefusalError {
            field: "why".to_owned(),
            message: "invalid RegistryRef".to_owned(),
        })?;
        self.rule_why = Some(reg);
        Ok(self)
    }

    pub fn with_refused_call(mut self, verb: &str, argv: &[&str]) -> Self {
        self.refused_verb = Some(verb.to_owned());
        self.refused_argv = argv.iter().map(|s| (*s).to_owned()).collect();
        self
    }

    pub fn with_extra_need(mut self, need: InputNeed) -> Self {
        self.extra_requires_input.push(need);
        self
    }

    pub fn with_limit_detail(mut self, limit_name: &str, value: &str) -> Self {
        self.limit_detail = Some((limit_name.to_owned(), value.to_owned()));
        self
    }

    pub fn with_untrusted(mut self, raw: impl Into<String>) -> Self {
        self.untrusted.push(UntrustedText(raw.into()));
        self
    }
}

/// Usage-error classification (`FFOREST-REF-110`, exit 2).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UsageErrorKind {
    UnknownFlag {
        verb: String,
        flag: String,
        other_argv: Vec<String>,
    },
    UnknownVerb {
        entered: String,
        argv: Vec<String>,
    },
    WrongIdPrefix {
        verb: String,
        arg_name: String,
        expected_id_kind: String,
    },
    MissingId {
        verb: String,
        arg_name: String,
        expected_id_kind: String,
    },
    UnboundWorld,
}

/// Rendered §11.4 refusal payload ready for FMT-ENV-1 emission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderedRefusal {
    pub code: RefusalCode,
    pub exit: ExitCode,
    pub retryable: bool,
    pub retry_after_s: Option<u32>,
    pub what: String,
    pub where_: Locator,
    pub why: RegistryRef,
    pub stale_refs: Vec<StaleRef>,
    pub fix_cmd: Option<CommandRef>,
    pub requires_input: Vec<InputNeed>,
    pub fix_hint: String,
    pub alternatives: Vec<CommandRef>,
    pub docs: DocAnchor,
}

impl RenderedRefusal {
    /// Encode as canonical P-8 JSON in exact §11.4 key order.
    pub fn to_canonical_json(&self) -> Result<String, RefusalError> {
        let cmd_val = |c: &CommandRef| {
            obj([
                ("verb", Value::Str(c.verb.0.clone())),
                (
                    "argv",
                    Value::Array(c.argv.iter().map(|a| Value::Str(a.0.clone())).collect()),
                ),
            ])
        };
        let need_val = |n: &InputNeed| match n {
            InputNeed::Arg { name, kind } => obj([
                ("kind", Value::str("Arg")),
                ("name", Value::Str(name.0.clone())),
                (
                    "id_prefix",
                    kind.as_ref()
                        .map_or(Value::Null, |p| Value::Str(p.0.clone())),
                ),
            ]),
            InputNeed::Role { role, verb } => obj([
                ("kind", Value::str("Role")),
                ("role", Value::Str(role.0.clone())),
                ("verb", Value::Str(verb.0.clone())),
            ]),
        };
        let stale_val = |s: &StaleRef| {
            obj([
                ("id", Value::Str(s.id.0.clone())),
                ("expected", s.expected.to_value()),
                ("current", s.current.to_value()),
            ])
        };

        let val = obj([
            ("code", Value::Str(self.code.to_string())),
            ("exit", Value::Int(i128::from(self.exit.0))),
            ("retryable", Value::Bool(self.retryable)),
            (
                "retry_after_s",
                self.retry_after_s
                    .map_or(Value::Null, |s| Value::Int(i128::from(s))),
            ),
            ("what", Value::Str(self.what.clone())),
            ("where", Value::Str(self.where_.0.clone())),
            ("why", Value::Str(self.why.0.clone())),
            (
                "stale_refs",
                Value::Array(self.stale_refs.iter().map(stale_val).collect()),
            ),
            (
                "fix_cmd",
                self.fix_cmd.as_ref().map_or(Value::Null, cmd_val),
            ),
            (
                "requires_input",
                Value::Array(self.requires_input.iter().map(need_val).collect()),
            ),
            ("fix_hint", Value::Str(self.fix_hint.clone())),
            (
                "alternatives",
                Value::Array(self.alternatives.iter().map(cmd_val).collect()),
            ),
            ("docs", Value::Str(self.docs.0.clone())),
        ]);
        let bytes = canonical::encode(&val).map_err(|e| RefusalError {
            field: "canonical".to_owned(),
            message: e.to_string(),
        })?;
        String::from_utf8(bytes).map_err(|e| RefusalError {
            field: "utf8".to_owned(),
            message: e.to_string(),
        })
    }
}

/// Optimal String Alignment (restricted Damerau-Levenshtein) edit distance (`B3D-WP-09-21`).
///
/// Adjacent transpositions (`--jsno` <-> `--json`, `traige` <-> `triage`) have distance 1.
pub fn osa_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (m, n) = (a.len(), b.len());
    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for (i, row) in dp.iter_mut().enumerate().take(m + 1) {
        row[0] = i;
    }
    for (j, cell) in dp[0].iter_mut().enumerate().take(n + 1) {
        *cell = j;
    }
    for i in 1..=m {
        for j in 1..=n {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(dp[i - 2][j - 2] + 1);
            }
            dp[i][j] = best;
        }
    }
    dp[m][n]
}

/// Render a catalogue-backed refusal (`BD-304`, `B3D-WP-09-12`, `B3D-WP-09-26`).
pub fn render_refusal(
    reg: &RenderRegistry,
    code: RefusalCode,
    ctx: &RenderContext,
) -> Result<RenderedRefusal, RefusalError> {
    let row = reg.refusals.get(&code).ok_or_else(|| RefusalError {
        field: "code".to_owned(),
        message: format!("unknown refusal code {code}"),
    })?;
    if row.retired {
        return Err(RefusalError {
            field: "code".to_owned(),
            message: format!("retired refusal {code} cannot be emitted"),
        });
    }

    let why = match &ctx.rule_why {
        Some(custom) => custom.clone(),
        None => RegistryRef(format!("registries/refusals.toml#{code}")),
    };

    let mut requires_input = Vec::new();
    let fix_cmd = match &row.fix_cmd {
        Some(tpl) => render_template(reg, tpl, ctx, &mut requires_input)?,
        None => None,
    };
    for extra in &ctx.extra_requires_input {
        if !requires_input.contains(extra) {
            requires_input.push(extra.clone());
        }
    }

    let mut alternatives = Vec::new();
    for alt_tpl in &row.alternatives {
        let mut scratch_needs = Vec::new();
        if let Some(cmd) = render_template(reg, alt_tpl, ctx, &mut scratch_needs)?
            && Some(&cmd) != fix_cmd.as_ref()
            && !alternatives.contains(&cmd)
        {
            alternatives.push(cmd);
        }
    }

    let what = match &ctx.limit_detail {
        Some((limit_name, value)) => format!("{} ({limit_name}={value})", row.what),
        None => row.what.clone(),
    };
    let fix_hint = fill_hint_placeholders(&row.fix_hint, &ctx.held_ids);

    Ok(RenderedRefusal {
        code: row.code,
        exit: row.exit,
        retryable: row.retryable,
        retry_after_s: row.retry_after_s,
        what,
        where_: ctx.where_.clone(),
        why,
        stale_refs: ctx.stale_refs.clone(),
        fix_cmd,
        requires_input,
        fix_hint,
        alternatives,
        docs: row.docs.clone(),
    })
}

/// Render a `FFOREST-REF-110` usage-error refusal with OSA distance-1 recovery,
/// id-discovery, or `fforest world list` (`B3D-WP-09-21`, `B3D-WP-09-05`, `B3D-WP-01a-14`).
pub fn render_usage_error(
    reg: &RenderRegistry,
    kind: &UsageErrorKind,
    ctx: &RenderContext,
) -> Result<RenderedRefusal, RefusalError> {
    let base_row = reg.refusals.get(&REF_110).ok_or_else(|| RefusalError {
        field: "code".to_owned(),
        message: "missing FFOREST-REF-110 catalogue row".to_owned(),
    })?;
    let why = match &ctx.rule_why {
        Some(custom) => custom.clone(),
        None => RegistryRef(format!("registries/refusals.toml#{REF_110}")),
    };

    let mut fix_cmd: Option<CommandRef> = None;
    let mut alternatives: Vec<CommandRef> = Vec::new();
    let mut requires_input = ctx.extra_requires_input.clone();
    let mut fix_hint = base_row.fix_hint.clone();

    match kind {
        UsageErrorKind::UnknownFlag {
            verb,
            flag,
            other_argv,
        } => {
            if let Some(vrow) = reg.verbs.get(verb)
                && vrow.milestone <= reg.ceiling
            {
                let mut matches: BTreeSet<String> = BTreeSet::new();
                for arg in &vrow.args {
                    if arg.name.starts_with("--") && osa_distance(flag, &arg.name) == 1 {
                        matches.insert(arg.name.clone());
                    }
                }
                if matches.len() == 1 {
                    let cand = matches.into_iter().next().expect("single match");
                    if vrow.is_mutating() {
                        fix_hint = format!(
                            "nearest registered command is mutating verb '{}'; invoke it explicitly",
                            vrow.name
                        );
                    } else {
                        let mut argv: Vec<Arg> = other_argv
                            .iter()
                            .map(|s| Arg::new(s.clone()))
                            .collect::<Result<Vec<_>, _>>()?;
                        argv.push(Arg::new(cand)?);
                        let candidate = CommandRef {
                            verb: VerbId(vrow.name.clone()),
                            argv,
                        };
                        if !is_same_as_refused(&candidate, ctx) {
                            fix_cmd = Some(candidate);
                        }
                    }
                } else if matches.len() >= 2 && !vrow.is_mutating() {
                    for cand in matches {
                        let mut argv: Vec<Arg> = other_argv
                            .iter()
                            .map(|s| Arg::new(s.clone()))
                            .collect::<Result<Vec<_>, _>>()?;
                        argv.push(Arg::new(cand)?);
                        alternatives.push(CommandRef {
                            verb: VerbId(vrow.name.clone()),
                            argv,
                        });
                    }
                }
            }
        }
        UsageErrorKind::UnknownVerb { entered, argv } => {
            let mut matched_verbs: BTreeMap<String, &RenderVerbRow> = BTreeMap::new();
            for vrow in reg.verbs.values() {
                if vrow.milestone > reg.ceiling {
                    continue;
                }
                let hit_name = osa_distance(entered, &vrow.name) == 1;
                let hit_alias = vrow.aliases.iter().any(|a| osa_distance(entered, a) == 1);
                if hit_name || hit_alias {
                    matched_verbs.insert(vrow.name.clone(), vrow);
                }
            }
            if matched_verbs.len() == 1 {
                let (_, vrow) = matched_verbs.into_iter().next().expect("single match");
                if vrow.is_mutating() {
                    fix_hint = format!(
                        "nearest registered verb is mutating '{}'; review and run it explicitly",
                        vrow.name
                    );
                } else if role_permitted(vrow, &ctx.principal_roles) {
                    let parsed_argv = argv
                        .iter()
                        .map(|s| Arg::new(s.clone()))
                        .collect::<Result<Vec<_>, _>>()?;
                    let candidate = CommandRef {
                        verb: VerbId(vrow.name.clone()),
                        argv: parsed_argv,
                    };
                    if !is_same_as_refused(&candidate, ctx) {
                        fix_cmd = Some(candidate);
                    }
                } else if let Some(first_role) = vrow.runs_as.first() {
                    requires_input.push(InputNeed::Role {
                        role: RoleId(first_role.clone()),
                        verb: VerbId(vrow.name.clone()),
                    });
                }
            } else if matched_verbs.len() >= 2 {
                for (_, vrow) in matched_verbs {
                    if !vrow.is_mutating() && role_permitted(vrow, &ctx.principal_roles) {
                        let parsed_argv = argv
                            .iter()
                            .map(|s| Arg::new(s.clone()))
                            .collect::<Result<Vec<_>, _>>()?;
                        alternatives.push(CommandRef {
                            verb: VerbId(vrow.name.clone()),
                            argv: parsed_argv,
                        });
                    }
                }
            }
        }
        UsageErrorKind::WrongIdPrefix {
            verb,
            arg_name,
            expected_id_kind,
        }
        | UsageErrorKind::MissingId {
            verb,
            arg_name,
            expected_id_kind,
        } => {
            let prefix = reg
                .id_prefixes
                .get(expected_id_kind)
                .map(|p| IdPrefix::new(p.clone()))
                .transpose()?;
            requires_input.push(InputNeed::Arg {
                name: ArgName::new(arg_name.clone())?,
                kind: prefix,
            });
            if let Some(vrow) = reg.verbs.get(verb)
                && let Some(arg) = vrow.arg(arg_name)
                && let Some(disc) = &arg.id_discovery
            {
                let mut disc_needs = Vec::new();
                fix_cmd = render_template(reg, disc, ctx, &mut disc_needs)?;
            }
        }
        UsageErrorKind::UnboundWorld => {
            let mut needs = Vec::new();
            fix_cmd = render_template(reg, "fforest world list", ctx, &mut needs)?;
        }
    }

    Ok(RenderedRefusal {
        code: REF_110,
        exit: ExitCode(2),
        retryable: false,
        retry_after_s: None,
        what: base_row.what.clone(),
        where_: ctx.where_.clone(),
        why,
        stale_refs: ctx.stale_refs.clone(),
        fix_cmd,
        requires_input,
        fix_hint,
        alternatives,
        docs: base_row.docs.clone(),
    })
}

/// Format the stderr hint emitted when a retired alias runs its canonical verb (`B3D-WP-09-21`).
pub fn alias_stderr_hint(old_alias: &str, canonical_verb: &str, json_mode: bool) -> String {
    if json_mode {
        format!("{{\"hint\":\"alias\",\"canonical\":\"{canonical_verb}\"}}")
    } else {
        format!("fforest: hint: {old_alias} is a retired name for {canonical_verb}")
    }
}

/// Resolve a verb name or alias, returning `(canonical_verb, Option<stderr_hint>)`.
pub fn resolve_verb_or_alias<'a>(
    reg: &'a RenderRegistry,
    invoked: &str,
    json_mode: bool,
) -> Option<(&'a RenderVerbRow, Option<String>)> {
    if let Some(v) = reg.verbs.get(invoked)
        && v.milestone <= reg.ceiling
    {
        return Some((v, None));
    }
    for v in reg.verbs.values() {
        if v.milestone <= reg.ceiling && v.aliases.iter().any(|a| a == invoked) {
            return Some((v, Some(alias_stderr_hint(invoked, &v.name, json_mode))));
        }
    }
    None
}

/// Format the stderr warning for an unknown `FFOREST_*` environment variable (`B3D-WP-09-21`).
///
/// Returns `None` if `var` is registered or does not start with `FFOREST_`.
pub fn unknown_env_var_hint(
    reg: &RenderRegistry,
    var: &str,
    json_mode: bool,
) -> Option<String> {
    if !var.starts_with("FFOREST_") || reg.env_vars.iter().any(|known| known == var) {
        return None;
    }
    let nearest = reg
        .env_vars
        .iter()
        .min_by_key(|cand| (osa_distance(var, cand), (*cand).as_str()))?;
    if json_mode {
        Some(format!(
            "{{\"hint\":\"variable\",\"nearest\":\"{nearest}\"}}"
        ))
    } else {
        Some(format!(
            "fforest: hint: {var} is not a variable; nearest {nearest}"
        ))
    }
}

fn role_permitted(verb: &RenderVerbRow, principal_roles: &BTreeSet<String>) -> bool {
    verb.runs_as.is_empty()
        || verb
            .runs_as
            .iter()
            .any(|required| principal_roles.contains(required))
}

fn is_same_as_refused(cmd: &CommandRef, ctx: &RenderContext) -> bool {
    let Some(refused_verb) = &ctx.refused_verb else {
        return false;
    };
    if cmd.verb.0 != *refused_verb {
        return false;
    }
    let cmd_argv: Vec<&str> = cmd.argv.iter().map(|a| a.0.as_str()).collect();
    let ref_argv: Vec<&str> = ctx.refused_argv.iter().map(String::as_str).collect();
    cmd_argv == ref_argv
}

/// Parse and render a template `"fforest <verb> <tokens...>"` against `reg` and `ctx`.
fn render_template(
    reg: &RenderRegistry,
    template: &str,
    ctx: &RenderContext,
    requires_input: &mut Vec<InputNeed>,
) -> Result<Option<CommandRef>, RefusalError> {
    let tokens: Vec<&str> = template.split_whitespace().collect();
    if tokens.len() < 2 || tokens[0] != "fforest" {
        return Err(RefusalError {
            field: "fix_cmd".to_owned(),
            message: format!("template must start with 'fforest <verb>': '{template}'"),
        });
    }
    let rest = &tokens[1..];
    // Longest-prefix match against registered canonical verb names.
    let mut matched: Option<(&RenderVerbRow, usize)> = None;
    for split in (1..=rest.len()).rev() {
        let candidate = rest[..split].join(" ");
        if let Some(vrow) = reg.verbs.get(&candidate) {
            matched = Some((vrow, split));
            break;
        }
    }
    let Some((vrow, split)) = matched else {
        return Ok(None);
    };

    // Rule 4(a): verb above the build's milestone renders null with hint.
    if vrow.milestone > reg.ceiling {
        return Ok(None);
    }

    // Rule 4(b): receiving principal must hold one of runs_as (empty = any principal).
    if !role_permitted(vrow, &ctx.principal_roles) {
        if let Some(first_role) = vrow.runs_as.first() {
            let need = InputNeed::Role {
                role: RoleId(first_role.clone()),
                verb: VerbId(vrow.name.clone()),
            };
            if !requires_input.contains(&need) {
                requires_input.push(need);
            }
        }
        return Ok(None);
    }

    let raw_argv = &rest[split..];
    let mut rendered_argv: Vec<Arg> = Vec::with_capacity(raw_argv.len());
    let mut local_needs: Vec<InputNeed> = Vec::new();
    let mut prev_flag: Option<&str> = None;

    for &tok in raw_argv {
        if let Some(name) = tok.strip_prefix('<').and_then(|s| s.strip_suffix('>')) {
            let Some(held) = ctx.held_ids.get(name) else {
                // Rule 2: missing held id -> fix_cmd is null.
                return Ok(None);
            };
            rendered_argv.push(Arg::new(held.0.clone())?);
            prev_flag = None;
        } else if tok.starts_with('{') && tok.ends_with('}') && tok.len() > 2 {
            // Rule 3: caller input placeholder follows a [[verb.arg]] flag; stays verbatim in argv.
            let flag = prev_flag.ok_or_else(|| RefusalError {
                field: "fix_cmd".to_owned(),
                message: format!("placeholder '{tok}' must follow a --flag"),
            })?;
            if vrow.arg(flag).is_none() {
                return Err(RefusalError {
                    field: "fix_cmd".to_owned(),
                    message: format!("flag '{flag}' not declared on verb '{}'", vrow.name),
                });
            }
            local_needs.push(InputNeed::Arg {
                name: ArgName::new(flag.to_owned())?,
                kind: None,
            });
            rendered_argv.push(Arg::new(tok.to_owned())?);
            prev_flag = None;
        } else {
            if tok.starts_with("--") {
                if vrow.arg(tok).is_none() {
                    return Err(RefusalError {
                        field: "fix_cmd".to_owned(),
                        message: format!("undeclared flag '{tok}' on verb '{}'", vrow.name),
                    });
                }
                prev_flag = Some(tok);
            } else {
                prev_flag = None;
            }
            rendered_argv.push(Arg::new(tok.to_owned())?);
        }
    }

    let cmd = CommandRef {
        verb: VerbId(vrow.name.clone()),
        argv: rendered_argv,
    };

    // Rule 5: fix must differ from the refused call.
    if is_same_as_refused(&cmd, ctx) {
        return Ok(None);
    }

    for need in local_needs {
        if !requires_input.contains(&need) {
            requires_input.push(need);
        }
    }
    Ok(Some(cmd))
}

fn fill_hint_placeholders(template: &str, held_ids: &BTreeMap<String, TypedId>) -> String {
    let mut out = template.to_owned();
    for (k, v) in held_ids {
        let needle = format!("<{k}>");
        out = out.replace(&needle, &v.0);
    }
    out
}

fn parse_verbs_toml(bytes: &[u8]) -> Result<BTreeMap<String, RenderVerbRow>, RefusalError> {
    let doc = fforest_core::registry::parse("registries/verbs.toml", bytes).map_err(|e| {
        RefusalError {
            field: "verbs.toml".to_owned(),
            message: e.to_string(),
        }
    })?;
    let Some(fforest_core::registry::Value::Array(rows)) = doc.root.get("verb") else {
        return Err(RefusalError {
            field: "verbs.toml".to_owned(),
            message: "expected [[verb]] array".to_owned(),
        });
    };
    let mut out = BTreeMap::new();
    for item in rows {
        let fforest_core::registry::Value::Table(tbl) = item else {
            continue;
        };
        let get_str = |k: &str| match tbl.get(k) {
            Some(fforest_core::registry::Value::Str(s)) => Some(s.as_str()),
            _ => None,
        };
        let get_str_arr = |k: &str| -> Vec<String> {
            match tbl.get(k) {
                Some(fforest_core::registry::Value::Array(arr)) => arr
                    .iter()
                    .filter_map(|v| match v {
                        fforest_core::registry::Value::Str(s) => Some(s.clone()),
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            }
        };
        let Some(name) = get_str("name") else {
            continue;
        };
        let milestone = match get_str("milestone").map(Milestone::parse) {
            Some(Ok(m)) => m,
            _ => continue,
        };
        let kind = match get_str("kind").map(VerbKind::parse) {
            Some(Ok(k)) => k,
            _ => continue,
        };
        let mut args = Vec::new();
        if let Some(fforest_core::registry::Value::Array(raw_args)) = tbl.get("arg") {
            for a in raw_args {
                let fforest_core::registry::Value::Table(at) = a else {
                    continue;
                };
                let astr = |k: &str| match at.get(k) {
                    Some(fforest_core::registry::Value::Str(s)) => Some(s.clone()),
                    _ => None,
                };
                if let Some(aname) = astr("name") {
                    args.push(RenderVerbArg {
                        name: aname,
                        id_kind: astr("id_kind"),
                        id_discovery: astr("id_discovery"),
                    });
                }
            }
        }
        // Standard global output flags always available on built verbs.
        for gflag in ["--json", "--ndjson", "--world", "--color"] {
            if !args.iter().any(|a| a.name == gflag) {
                args.push(RenderVerbArg {
                    name: gflag.to_owned(),
                    id_kind: None,
                    id_discovery: None,
                });
            }
        }
        out.insert(
            name.to_owned(),
            RenderVerbRow {
                name: name.to_owned(),
                milestone,
                kind,
                aliases: get_str_arr("aliases"),
                runs_as: get_str_arr("runs_as"),
                args,
            },
        );
    }
    Ok(out)
}

impl fmt::Display for RenderedRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {} [{}]",
            self.code, self.exit.0, self.what, self.where_.0
        )
    }
}

/// Produce the 10 frozen snapshot renderings (`snapshot_01_315`..`snapshot_10_613`) plus
/// the companion M1-ceiling snapshot `snapshot_01_315_m1_ceiling_null` (`BD-304`).
pub fn render_named_snapshot(name: &str) -> Result<RenderedRefusal, RefusalError> {
    let reg_m2 = RenderRegistry::snapshot_fixture(Milestone::M2);
    match name {
        "snapshot_01_315" => {
            let ctx = RenderContext::at("effect.occurrence")?
                .hold_id("id", "OCC-1111111111111111111111111111111111111111111111111111111111111111")?;
            render_refusal(&reg_m2, RefusalCode(315), &ctx)
        }
        "snapshot_01_315_m1_ceiling_null" => {
            let reg_m1 = RenderRegistry::snapshot_fixture(Milestone::M1);
            let ctx = RenderContext::at("effect.occurrence")?
                .hold_id("id", "OCC-1111111111111111111111111111111111111111111111111111111111111111")?;
            render_refusal(&reg_m1, RefusalCode(315), &ctx)
        }
        "snapshot_02_328" => {
            let ctx = RenderContext::at("effect.authorization")?
                .hold_id("digest", "EFF-2222222222222222222222222222222222222222222222222222222222222222")?
                .with_extra_need(InputNeed::Arg {
                    name: ArgName::new("--evidence")?,
                    kind: None,
                });
            render_refusal(&reg_m2, RefusalCode(328), &ctx)
        }
        "snapshot_03_110_typo" => {
            let ctx = RenderContext::at("cli.flag")?
                .with_refused_call("triage", &["--jsno"]);
            render_usage_error(
                &reg_m2,
                &UsageErrorKind::UnknownFlag {
                    verb: "triage".to_owned(),
                    flag: "--jsno".to_owned(),
                    other_argv: vec![],
                },
                &ctx,
            )
        }
        "snapshot_04_110_wrong_prefix" => {
            let ctx = RenderContext::at("cli.arg.campaign")?;
            render_usage_error(
                &reg_m2,
                &UsageErrorKind::WrongIdPrefix {
                    verb: "triage".to_owned(),
                    arg_name: "--campaign".to_owned(),
                    expected_id_kind: "CampaignId".to_owned(),
                },
                &ctx,
            )
        }
        "snapshot_05_110_unbound_world" => {
            let ctx = RenderContext::at("cli.world")?;
            render_usage_error(&reg_m2, &UsageErrorKind::UnboundWorld, &ctx)
        }
        "snapshot_06_322" => {
            let ctx = RenderContext::at("cli.verb")?;
            render_refusal(&reg_m2, RefusalCode(322), &ctx)
        }
        "snapshot_07_308" => {
            let ctx = RenderContext::at("cli.world")?;
            render_refusal(&reg_m2, RefusalCode(308), &ctx)
        }
        "snapshot_08_330" => {
            let ctx = RenderContext::at("authz.role")?
                .hold_id("c", "CAMP-3333333333333333333333333333333333333333333333333333333333333333")?;
            render_refusal(&reg_m2, RefusalCode(330), &ctx)
        }
        "snapshot_09_624" => {
            let ctx = RenderContext::at("gym.budget")?
                .with_limit_detail("max_actions", "50");
            render_refusal(&reg_m2, RefusalCode(624), &ctx)
        }
        "snapshot_10_613" => {
            let ctx = RenderContext::at("gym.qualify")?
                .hold_id("d", "4444444444444444444444444444444444444444444444444444444444444444")?
                .hold_id("c", "CAMP-5555555555555555555555555555555555555555555555555555555555555555")?;
            render_refusal(&reg_m2, RefusalCode(613), &ctx)
        }
        other => Err(RefusalError {
            field: "snapshot".to_owned(),
            message: format!("unknown snapshot '{other}'"),
        }),
    }
}

/// All 11 named snapshot identifiers in canonical order.
pub const SNAPSHOT_NAMES: &[&str] = &[
    "snapshot_01_315",
    "snapshot_01_315_m1_ceiling_null",
    "snapshot_02_328",
    "snapshot_03_110_typo",
    "snapshot_04_110_wrong_prefix",
    "snapshot_05_110_unbound_world",
    "snapshot_06_322",
    "snapshot_07_308",
    "snapshot_08_330",
    "snapshot_09_624",
    "snapshot_10_613",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_runtime_ids_only() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M2);
        let ctx_ok = RenderContext::at("gym.qualify")
            .unwrap()
            .hold_id("d", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
            .unwrap()
            .hold_id("c", "CAMP-bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")
            .unwrap();
        let rendered = render_refusal(&reg, RefusalCode(613), &ctx_ok).unwrap();
        let fix = rendered.fix_cmd.expect("both held ids present");
        assert_eq!(fix.verb.0, "gym qualify");
        assert_eq!(
            fix.argv.iter().map(|a| a.0.as_str()).collect::<Vec<_>>(),
            vec![
                "--commit",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "--campaign",
                "CAMP-bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                "--dry-run"
            ]
        );

        let ctx_missing_c = RenderContext::at("gym.qualify")
            .unwrap()
            .hold_id("d", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
            .unwrap();
        let rendered_null = render_refusal(&reg, RefusalCode(613), &ctx_missing_c).unwrap();
        assert!(rendered_null.fix_cmd.is_none());
    }

    #[test]
    fn caller_input_becomes_requires_input() {
        let mut reg = RenderRegistry::snapshot_fixture(Milestone::M2);
        reg.verbs.insert(
            "effect submit".to_owned(),
            RenderVerbRow {
                name: "effect submit".to_owned(),
                milestone: Milestone::M2,
                kind: VerbKind::Read,
                aliases: vec![],
                runs_as: vec![],
                args: vec![
                    RenderVerbArg {
                        name: "--intent".to_owned(),
                        id_kind: None,
                        id_discovery: None,
                    },
                    RenderVerbArg {
                        name: "--evidence".to_owned(),
                        id_kind: None,
                        id_discovery: None,
                    },
                ],
            },
        );
        reg.refusals.insert(
            RefusalCode(316),
            RenderRefusalRow {
                code: RefusalCode(316),
                exit: ExitCode(6),
                retryable: false,
                retry_after_s: None,
                what: "supply intent and evidence".to_owned(),
                fix_cmd: Some("fforest effect submit --intent {intent} --evidence {ref}".to_owned()),
                fix_hint: "supply {intent} and {ref}".to_owned(),
                alternatives: vec![],
                docs: DocAnchor::new("robot-docs#FFOREST-REF-316").unwrap(),
                retired: false,
            },
        );
        let ctx = RenderContext::at("effect.submit").unwrap();
        let out = render_refusal(&reg, RefusalCode(316), &ctx).unwrap();
        let fix = out.fix_cmd.expect("rendered fix_cmd");
        assert_eq!(
            fix.argv.iter().map(|a| a.0.as_str()).collect::<Vec<_>>(),
            vec!["--intent", "{intent}", "--evidence", "{ref}"]
        );
        assert_eq!(
            out.requires_input,
            vec![
                InputNeed::Arg {
                    name: ArgName::new("--intent").unwrap(),
                    kind: None,
                },
                InputNeed::Arg {
                    name: ArgName::new("--evidence").unwrap(),
                    kind: None,
                },
            ]
        );
    }

    #[test]
    fn code_built_need_kind_from_id_kind() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M1);
        let ctx = RenderContext::at("cli.arg").unwrap();
        let with_prefix = render_usage_error(
            &reg,
            &UsageErrorKind::MissingId {
                verb: "triage".to_owned(),
                arg_name: "--campaign".to_owned(),
                expected_id_kind: "CampaignId".to_owned(),
            },
            &ctx,
        )
        .unwrap();
        assert_eq!(
            with_prefix.requires_input,
            vec![InputNeed::Arg {
                name: ArgName::new("--campaign").unwrap(),
                kind: Some(IdPrefix::new("CAMP").unwrap()),
            }]
        );

        let without_prefix = render_usage_error(
            &reg,
            &UsageErrorKind::MissingId {
                verb: "triage".to_owned(),
                arg_name: "--question".to_owned(),
                expected_id_kind: "QuestionId".to_owned(),
            },
            &ctx,
        )
        .unwrap();
        assert_eq!(
            without_prefix.requires_input,
            vec![InputNeed::Arg {
                name: ArgName::new("--question").unwrap(),
                kind: None,
            }]
        );
    }

    #[test]
    fn row_text_fields_rendered() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M2);
        let ctx = RenderContext::at("cli.world").unwrap();
        let default_why = render_refusal(&reg, RefusalCode(308), &ctx).unwrap();
        assert_eq!(default_why.why.0, "registries/refusals.toml#FFOREST-REF-308");
        assert!(!default_why.what.is_empty());
        assert!(!default_why.fix_hint.is_empty());
        assert_eq!(default_why.alternatives.len(), 1);
        assert_eq!(default_why.alternatives[0].verb.0, "world list");

        let custom_ctx = ctx
            .with_rule_why("registries/action_classes.toml#information_purchase")
            .unwrap();
        let custom_why = render_refusal(&reg, RefusalCode(308), &custom_ctx).unwrap();
        assert_eq!(
            custom_why.why.0,
            "registries/action_classes.toml#information_purchase"
        );
    }

    #[test]
    fn fix_above_milestone_is_null() {
        let out = render_named_snapshot("snapshot_01_315_m1_ceiling_null").unwrap();
        assert!(out.fix_cmd.is_none());
        assert!(out.fix_hint.contains("OCC-1111"));
    }

    #[test]
    fn fix_role_not_held_is_null_with_role() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M2);
        let no_role_ctx = RenderContext::at("authz.role")
            .unwrap()
            .hold_id("c", "CAMP-3333333333333333333333333333333333333333333333333333333333333333")
            .unwrap();
        let denied = render_refusal(&reg, RefusalCode(330), &no_role_ctx).unwrap();
        assert!(denied.fix_cmd.is_none());
        assert_eq!(
            denied.requires_input,
            vec![InputNeed::Role {
                role: RoleId("qual:admin".to_owned()),
                verb: VerbId("qual seal".to_owned()),
            }]
        );

        let admin_ctx = no_role_ctx.with_role("qual:admin");
        let allowed = render_refusal(&reg, RefusalCode(330), &admin_ctx).unwrap();
        assert_eq!(allowed.fix_cmd.as_ref().unwrap().verb.0, "qual seal");
        assert!(allowed.requires_input.is_empty());

        // Absent runs_as never nulls a permitted fix.
        let world_ctx = RenderContext::at("cli.world").unwrap();
        let world_out = render_refusal(&reg, RefusalCode(308), &world_ctx).unwrap();
        assert_eq!(world_out.fix_cmd.as_ref().unwrap().verb.0, "world show");
    }

    #[test]
    fn fix_equal_to_refused_call_is_null() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M2);
        let ctx = RenderContext::at("cli.world")
            .unwrap()
            .with_refused_call("world show", &[]);
        let out = render_refusal(&reg, RefusalCode(308), &ctx).unwrap();
        assert!(out.fix_cmd.is_none());
    }

    #[test]
    fn imported_text_never_in_fix() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M2);
        let payload = "UNTRUSTED_CONTRACTOR_INJECTION_rm_rf";
        let ctx = RenderContext::at("effect.occurrence")
            .unwrap()
            .hold_id("id", "OCC-1111111111111111111111111111111111111111111111111111111111111111")
            .unwrap()
            .with_untrusted(payload);
        let out = render_refusal(&reg, RefusalCode(315), &ctx).unwrap();
        let json = out.to_canonical_json().unwrap();
        assert!(!json.contains(payload));
        assert!(!out.what.contains(payload));
        assert!(!out.fix_hint.contains(payload));
    }

    #[test]
    fn fix_hint_not_parsed() {
        let mut reg = RenderRegistry::snapshot_fixture(Milestone::M2);
        reg.refusals.get_mut(&RefusalCode(624)).unwrap().fix_hint =
            "prose only: do not run `fforest qual seal --force`".to_owned();
        let ctx = RenderContext::at("gym.budget").unwrap();
        let out = render_refusal(&reg, RefusalCode(624), &ctx).unwrap();
        assert!(out.fix_cmd.is_none());
        assert_eq!(
            out.fix_hint,
            "prose only: do not run `fforest qual seal --force`"
        );
    }

    #[test]
    fn edit_distance_transposition_is_one() {
        assert_eq!(osa_distance("--jsno", "--json"), 1);
        assert_eq!(osa_distance("traige", "triage"), 1);
        assert_eq!(osa_distance("--jsox", "--json"), 1);
        assert_eq!(osa_distance("--xxxx", "--json"), 4);

        let out = render_named_snapshot("snapshot_03_110_typo").unwrap();
        let fix = out.fix_cmd.expect("triage --json suggestion");
        assert_eq!(fix.verb.0, "triage");
        assert_eq!(fix.argv, vec![Arg::new("--json").unwrap()]);
    }

    #[test]
    fn typo_fix_never_mutating() {
        let mut reg = RenderRegistry::snapshot_fixture(Milestone::M1);
        reg.verbs.insert(
            "nuke".to_owned(),
            RenderVerbRow {
                name: "nuke".to_owned(),
                milestone: Milestone::M0,
                kind: VerbKind::Commit,
                aliases: vec![],
                runs_as: vec![],
                args: vec![],
            },
        );
        let ctx = RenderContext::at("cli.verb").unwrap();
        let out = render_usage_error(
            &reg,
            &UsageErrorKind::UnknownVerb {
                entered: "nkue".to_owned(),
                argv: vec![],
            },
            &ctx,
        )
        .unwrap();
        assert!(out.fix_cmd.is_none());
        assert!(out.fix_hint.contains("nuke"));
        assert!(!out.fix_hint.contains("nkue"));
    }

    #[test]
    fn typo_tie_goes_to_alternatives() {
        let mut reg = RenderRegistry::snapshot_fixture(Milestone::M1);
        for name in ["band", "hand"] {
            reg.verbs.insert(
                name.to_owned(),
                RenderVerbRow {
                    name: name.to_owned(),
                    milestone: Milestone::M0,
                    kind: VerbKind::Read,
                    aliases: vec![],
                    runs_as: vec![],
                    args: vec![],
                },
            );
        }
        let ctx = RenderContext::at("cli.verb").unwrap();
        let out = render_usage_error(
            &reg,
            &UsageErrorKind::UnknownVerb {
                entered: "sand".to_owned(),
                argv: vec![],
            },
            &ctx,
        )
        .unwrap();
        assert!(out.fix_cmd.is_none());
        let names: Vec<&str> = out.alternatives.iter().map(|c| c.verb.0.as_str()).collect();
        assert_eq!(names, vec!["band", "hand"]);
    }

    #[test]
    fn locked_names_not_candidates() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M1);
        let ctx = RenderContext::at("cli.verb").unwrap();
        // "effect show" is M2 (locked at M1); a 1-edit typo must NOT leak or suggest it.
        let out = render_usage_error(
            &reg,
            &UsageErrorKind::UnknownVerb {
                entered: "effect shwo".to_owned(),
                argv: vec![],
            },
            &ctx,
        )
        .unwrap();
        assert!(out.fix_cmd.is_none());
        assert!(out.alternatives.is_empty());
        assert!(!out.fix_hint.contains("effect show"));
    }

    #[test]
    fn wrong_prefix_uses_id_discovery() {
        let out = render_named_snapshot("snapshot_04_110_wrong_prefix").unwrap();
        assert_eq!(out.code, REF_110);
        assert_eq!(out.exit, ExitCode(2));
        assert_eq!(out.fix_cmd.as_ref().unwrap().verb.0, "gym campaign list");
    }

    #[test]
    fn missing_id_uses_id_discovery() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M1);
        let ctx = RenderContext::at("cli.arg.campaign").unwrap();
        let out = render_usage_error(
            &reg,
            &UsageErrorKind::MissingId {
                verb: "triage".to_owned(),
                arg_name: "--campaign".to_owned(),
                expected_id_kind: "CampaignId".to_owned(),
            },
            &ctx,
        )
        .unwrap();
        assert_eq!(out.fix_cmd.as_ref().unwrap().verb.0, "gym campaign list");
    }

    #[test]
    fn unbound_world_fix_world_list() {
        let out = render_named_snapshot("snapshot_05_110_unbound_world").unwrap();
        assert_eq!(out.code, REF_110);
        assert_eq!(out.exit, ExitCode(2));
        assert_eq!(out.fix_cmd.as_ref().unwrap().verb.0, "world list");
    }

    #[test]
    fn alias_runs_canonical_with_stderr_hint() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M1);
        let (verb, text_hint) = resolve_verb_or_alias(&reg, "overview", false).unwrap();
        assert_eq!(verb.name, "triage");
        assert_eq!(
            text_hint.as_deref(),
            Some("fforest: hint: overview is a retired name for triage")
        );
        let (_, json_hint) = resolve_verb_or_alias(&reg, "overview", true).unwrap();
        assert_eq!(
            json_hint.as_deref(),
            Some("{\"hint\":\"alias\",\"canonical\":\"triage\"}")
        );
    }

    #[test]
    fn unknown_env_var_warns_nearest() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M1);
        assert!(unknown_env_var_hint(&reg, "FFOREST_WORLD", false).is_none());
        let text = unknown_env_var_hint(&reg, "FFOREST_WROLD", false).unwrap();
        assert!(text.contains("FFOREST_WORLD"));
        let json = unknown_env_var_hint(&reg, "FFOREST_WROLD", true).unwrap();
        assert_eq!(json, "{\"hint\":\"variable\",\"nearest\":\"FFOREST_WORLD\"}");
    }

    #[test]
    fn prop_osa_distance_one_typo_and_far_typo() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M1);
        let ctx = RenderContext::at("cli.flag").unwrap();
        for typo in ["--jsno", "--josn", "--jso", "--jsons"] {
            let out = render_usage_error(
                &reg,
                &UsageErrorKind::UnknownFlag {
                    verb: "triage".to_owned(),
                    flag: typo.to_owned(),
                    other_argv: vec![],
                },
                &ctx,
            )
            .unwrap();
            assert_eq!(
                out.fix_cmd.as_ref().map(|c| c.argv[0].0.as_str()),
                Some("--json"),
                "1-edit typo {typo} must suggest --json"
            );
        }
        for far in ["--jjjj", "--foobar", "--zz"] {
            let out = render_usage_error(
                &reg,
                &UsageErrorKind::UnknownFlag {
                    verb: "triage".to_owned(),
                    flag: far.to_owned(),
                    other_argv: vec![],
                },
                &ctx,
            )
            .unwrap();
            assert!(out.fix_cmd.is_none());
            assert!(out.alternatives.is_empty());
        }
    }

    #[test]
    fn prop_no_untrusted_bytes_across_all_snapshots() {
        let reg = RenderRegistry::snapshot_fixture(Milestone::M2);
        let canary = "CANARY_UNTRUSTED_PAYLOAD_999";
        for &code in &[315u16, 328, 322, 308, 330, 624, 613] {
            let ctx = RenderContext::at("prop.check")
                .unwrap()
                .hold_id("id", "OCC-1111111111111111111111111111111111111111111111111111111111111111")
                .unwrap()
                .hold_id("digest", "EFF-2222222222222222222222222222222222222222222222222222222222222222")
                .unwrap()
                .hold_id("d", "4444444444444444444444444444444444444444444444444444444444444444")
                .unwrap()
                .hold_id("c", "CAMP-5555555555555555555555555555555555555555555555555555555555555555")
                .unwrap()
                .with_untrusted(canary);
            let out = render_refusal(&reg, RefusalCode(code), &ctx).unwrap();
            let json = out.to_canonical_json().unwrap();
            assert!(!json.contains(canary));
            if let Some(cmd) = &out.fix_cmd {
                assert!(reg.verbs.contains_key(&cmd.verb.0));
            }
        }
    }
}
