#![forbid(unsafe_code)]
//! §29.3 `ADR-SURF-04` registry-templated `next_actions` renderer (`BD-305`, Layer U;
//! `B3D-WP-01a-61`, `B3D-WP-01a-64`, `B3D-WP-09-15`, `B3D-WP-09-26`).
//!
//! Structural prompt-injection defence:
//! - `next_actions` are rendered ONLY from a published `FMT-VERBS-1` row's `next_action`
//!   template, never from caller argv or imported text.
//! - Input values use [`TypedValue`], which accepts ONLY typed IDs, registry literals, and
//!   numbers (no `String` variant — passing a `String` fails to compile).
//! - If the receiving [`Clearance`] cannot read ANY bound value's [`Label`], the entire
//!   [`NextAction`] is dropped whole (never masked).

use crate::envelope::{NextAction, Requires};
use fforest_core::authz::{Label, LabelTier};
use fforest_core::ids::{
    ClaimId, Digest32, FundId, LandbaseId, NdaId, OccurrenceId, PlanDigest, StandId, TenantId,
    TypedId, VerbId, WallId,
};
use fforest_core::refusal::{
    Arg, ArgName, CommandRef, InputNeed, Milestone, VerbKind, VerbSpec, VerbTable,
};
use fforest_core::registry::{Table, Value as Toml};
use std::collections::{BTreeMap, BTreeSet};

/// Typed placeholder value admitted into `next_actions` templates (`ADR-SURF-04`).
///
/// Structurally excludes arbitrary `String` / `Untrusted<String>` values:
///
/// ```compile_fail
/// use fforest_cli::next_actions::TypedValue;
/// let s = String::from("fforest effect execute --yes");
/// let _ = TypedValue::from(s);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypedValue {
    TypedId(TypedId),
    Claim(ClaimId),
    Landbase(LandbaseId),
    Stand(StandId),
    Plan(PlanDigest),
    Occurrence(OccurrenceId),
    Digest(Digest32),
    RegistryLiteral(&'static str),
    Int(i64),
    UInt(u64),
}

impl TypedValue {
    /// Render the typed value into a single argv token string.
    pub fn render_token(&self) -> String {
        match self {
            Self::TypedId(id) => id.as_str().to_owned(),
            Self::Claim(id) => format!("C-{}", id.0.to_hex()),
            Self::Landbase(id) => format!("LB-{}", id.0.to_hex()),
            Self::Stand(id) => id.as_str().to_owned(),
            Self::Plan(id) => format!("PLAN-{}", id.0.to_hex()),
            Self::Occurrence(id) => format!("OCC-{}", id.0.to_hex()),
            Self::Digest(d) => d.to_hex(),
            Self::RegistryLiteral(lit) => (*lit).to_owned(),
            Self::Int(n) => n.to_string(),
            Self::UInt(n) => n.to_string(),
        }
    }
}

/// One typed placeholder binding paired with its §28.11 confidentiality [`Label`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypedValueBinding {
    pub placeholder: &'static str,
    pub value: TypedValue,
    pub label: Label,
}

/// Handler-emitted typed suggestion rendered through a registry template (`B3D-WP-09-15`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionSuggestion {
    pub verb: &'static str,
    pub why: &'static str,
    pub values: Vec<TypedValueBinding>,
}

/// Principal clearance used to enforce §28.11 redaction on rendered `next_actions`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Clearance {
    pub max_tier: LabelTier,
    pub roles: BTreeSet<String>,
    pub tenants: BTreeSet<TenantId>,
    pub funds: BTreeSet<FundId>,
    pub walls: BTreeSet<WallId>,
    pub ndas: BTreeSet<NdaId>,
}

impl Clearance {
    pub fn public() -> Self {
        Self::default()
    }

    /// True iff this principal is cleared to read `label` (§28.11).
    pub fn can_read(&self, label: &Label) -> bool {
        if label.tier > self.max_tier {
            return false;
        }
        if !label.tenants.is_subset(&self.tenants) {
            return false;
        }
        if !label.funds.is_subset(&self.funds) {
            return false;
        }
        if !label.walls.is_subset(&self.walls) {
            return false;
        }
        if !label.ndas.is_subset(&self.ndas) {
            return false;
        }
        true
    }

    /// True iff this principal holds at least one role in `runs_as` (or `runs_as` is empty).
    pub fn can_run_roles(&self, runs_as: &[String]) -> bool {
        runs_as.is_empty() || runs_as.iter().any(|r| self.roles.contains(r))
    }
}

/// Published `FMT-VERBS-1` metadata required to render and validate `next_actions`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NextActionVerbRow {
    pub name: VerbId,
    pub milestone: Milestone,
    pub kind: VerbKind,
    pub runs_as: Vec<String>,
    pub next_action: String,
    pub args: Vec<ArgName>,
    pub has_dry_run: bool,
    pub pagination_supported: bool,
}

/// Registry of published `FMT-VERBS-1` rows and active milestone ceiling.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NextActionRegistry {
    rows: BTreeMap<String, NextActionVerbRow>,
    ceiling: Milestone,
}

fn req_str<'a>(t: &'a Table, key: &str) -> Result<&'a str, String> {
    match t.get(key) {
        Some(Toml::Str(s)) => Ok(s.as_str()),
        _ => Err(format!("missing string field `{key}`")),
    }
}

fn opt_str_list(t: &Table, key: &str) -> Result<Vec<String>, String> {
    match t.get(key) {
        None => Ok(Vec::new()),
        Some(Toml::Array(items)) => items
            .iter()
            .map(|v| match v {
                Toml::Str(s) => Ok(s.clone()),
                _ => Err(format!("`{key}` must be string array")),
            })
            .collect(),
        _ => Err(format!("`{key}` must be array")),
    }
}

impl NextActionRegistry {
    pub fn new(rows: Vec<NextActionVerbRow>, ceiling: Milestone) -> Self {
        let map = rows
            .into_iter()
            .map(|r| (r.name.as_str().to_owned(), r))
            .collect();
        Self { rows: map, ceiling }
    }

    /// Parse `registries/verbs.toml` (strict §30.6 subset).
    pub fn from_toml(source: &str, ceiling: Milestone) -> Result<Self, String> {
        let doc = fforest_core::registry::parse("registries/verbs.toml", source.as_bytes())
            .map_err(|e| e.to_string())?;
        let Some(Toml::Array(items)) = doc.root.get("verb") else {
            return Err("expected [[verb]] rows".to_owned());
        };
        let mut rows = Vec::new();
        for item in items {
            let Toml::Table(t) = item else {
                return Err("expected verb table".to_owned());
            };
            let name = VerbId(req_str(t, "name")?.to_owned());
            let milestone = Milestone::parse(req_str(t, "milestone")?)
                .map_err(|e| e.to_string())?;
            let kind = VerbKind::parse(req_str(t, "kind")?).map_err(|e| e.to_string())?;
            let runs_as = opt_str_list(t, "runs_as")?;
            let next_action = req_str(t, "next_action")?.to_owned();
            let dry_run = req_str(t, "dry_run")?;
            let has_dry_run = matches!(dry_run, "required" | "available");
            let pagination_supported = matches!(t.get("pagination_supported"), Some(Toml::Bool(true)));
            let mut args = Vec::new();
            if let Some(Toml::Array(arg_rows)) = t.get("arg") {
                for a in arg_rows {
                    let Toml::Table(at) = a else {
                        return Err("expected [[verb.arg]] table".to_owned());
                    };
                    let aname = ArgName::new(req_str(at, "name")?.to_owned())
                        .map_err(|e| e.to_string())?;
                    args.push(aname);
                }
            }
            rows.push(NextActionVerbRow {
                name,
                milestone,
                kind,
                runs_as,
                next_action,
                args,
                has_dry_run,
                pagination_supported,
            });
        }
        Ok(Self::new(rows, ceiling))
    }

    /// Embedded repository `registries/verbs.toml` at the requested milestone ceiling.
    pub fn embedded(ceiling: Milestone) -> Self {
        Self::from_toml(include_str!("../../../registries/verbs.toml"), ceiling)
            .expect("checked embedded registries/verbs.toml")
    }

    pub fn get(&self, verb: &str) -> Option<&NextActionVerbRow> {
        self.rows.get(verb)
    }

    pub fn ceiling(&self) -> Milestone {
        self.ceiling
    }

    /// Build a matching `fforest_core::refusal::VerbTable` for CommandRef validation.
    pub fn to_verb_table(&self) -> VerbTable {
        let specs = self
            .rows
            .values()
            .map(|r| {
                let mut args = r.args.clone();
                for &flag in GLOBAL_FLAGS {
                    if !args.iter().any(|a| a.0 == flag) {
                        args.push(ArgName(flag.to_owned()));
                    }
                }
                if r.has_dry_run && !args.iter().any(|a| a.0 == "--dry-run") {
                    args.push(ArgName("--dry-run".to_owned()));
                }
                VerbSpec {
                    name: r.name.clone(),
                    milestone: r.milestone,
                    kind: r.kind,
                    args,
                }
            })
            .collect();
        VerbTable::new(specs, self.ceiling).expect("valid verb table")
    }
}

const GLOBAL_FLAGS: &[&str] = &[
    "--json", "--ndjson", "--color", "--world", "--view", "--limit", "--cursor",
];

fn is_global_flag(flag: &str) -> bool {
    GLOBAL_FLAGS.contains(&flag)
}

fn flag_allowed(row: &NextActionVerbRow, flag: &str) -> bool {
    if is_global_flag(flag) {
        return true;
    }
    if flag == "--dry-run" && row.has_dry_run {
        return true;
    }
    if matches!(flag, "--limit" | "--cursor") && row.pagination_supported {
        return true;
    }
    row.args.iter().any(|a| a.0 == flag)
}

/// Render one typed suggestion against `reg` and `clearance` (`B3D-WP-09-15`, `B3D-WP-01a-61`).
///
/// Returns `None` if:
/// - `why` is empty;
/// - the target verb is unknown, has an empty `next_action` template, exceeds `reg.ceiling`, or
///   requires a role in `runs_as` that `clearance` does not hold;
/// - any bound [`TypedValueBinding`] carries a [`Label`] that `clearance` cannot read;
/// - the template does not invoke `row.name`, references an unknown flag not in `[[verb.arg]]`,
///   or leaves an unbound `<placeholder>`;
/// - `actionable_only` is true and the action carries `Requires::Human`.
pub fn render_one_action(
    suggestion: &ActionSuggestion,
    reg: &NextActionRegistry,
    clearance: &Clearance,
    actionable_only: bool,
) -> Option<NextAction> {
    if suggestion.why.trim().is_empty() {
        return None;
    }
    let row = reg.get(suggestion.verb)?;
    if row.next_action.trim().is_empty() {
        return None;
    }
    if row.milestone > reg.ceiling {
        return None;
    }
    if !clearance.can_run_roles(&row.runs_as) {
        return None;
    }

    // Clearance redaction: if ANY bound value is unreadable, drop the whole action.
    let mut bindings: BTreeMap<&str, &TypedValue> = BTreeMap::new();
    for b in &suggestion.values {
        if !clearance.can_read(&b.label) {
            return None;
        }
        bindings.insert(b.placeholder, &b.value);
    }

    let tokens: Vec<&str> = row.next_action.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }
    let rest = if tokens[0] == "fforest" {
        &tokens[1..]
    } else {
        &tokens[..]
    };
    let verb_words: Vec<&str> = row.name.as_str().split_whitespace().collect();
    if rest.len() < verb_words.len() || rest[..verb_words.len()] != verb_words[..] {
        return None;
    }
    let arg_tokens = &rest[verb_words.len()..];

    let mut argv: Vec<Arg> = Vec::new();
    let mut requires_input: Vec<InputNeed> = Vec::new();
    let mut last_flag: Option<String> = None;

    for &tok in arg_tokens {
        if tok.starts_with("--") {
            let flag_name = tok.split_once('=').map_or(tok, |(f, _)| f);
            if !flag_allowed(row, flag_name) {
                return None;
            }
            argv.push(Arg::new(tok.to_owned()).ok()?);
            last_flag = Some(flag_name.to_owned());
        } else if tok.starts_with('<') && tok.ends_with('>') && tok.len() > 2 {
            let key = &tok[1..tok.len() - 1];
            let val = bindings.get(key)?;
            let rendered = val.render_token();
            argv.push(Arg::new(rendered).ok()?);
            last_flag = None;
        } else if tok.starts_with('{') && tok.ends_with('}') && tok.len() > 2 {
            // B3D-WP-01a-61 / B3D-WP-01a-64: `{x}` directly follows a `[[verb.arg]]` flag,
            // stays verbatim in `argv`, and becomes `InputNeed::Arg { name: flag, kind: None }`.
            let flag = last_flag.take()?;
            if !row.args.iter().any(|a| a.0 == flag) {
                return None;
            }
            argv.push(Arg::new(tok.to_owned()).ok()?);
            requires_input.push(InputNeed::Arg {
                name: ArgName::new(flag).ok()?,
                kind: None,
            });
        } else {
            argv.push(Arg::new(tok.to_owned()).ok()?);
            last_flag = None;
        }
    }

    let destructive = matches!(row.kind, VerbKind::Commit | VerbKind::Execute | VerbKind::Admin);
    let requires = if row.kind == VerbKind::Execute {
        Requires::Mandate
    } else if !row.runs_as.is_empty() {
        Requires::Human
    } else {
        Requires::None
    };

    if actionable_only && requires == Requires::Human {
        return None;
    }

    let cmd = CommandRef {
        verb: row.name.clone(),
        argv,
    };

    // For suggestible kinds (`read`, `explain`, `plan`, `prepare`), also cross-check with
    // `fforest_core::refusal::CommandRef::validate_for` (BD-303 validator rule).
    if matches!(
        row.kind,
        VerbKind::Read | VerbKind::Explain | VerbKind::Plan | VerbKind::Prepare
    ) {
        let table = reg.to_verb_table();
        if cmd.validate_for(&table).is_err() {
            return None;
        }
    }

    Some(NextAction {
        cmd,
        why: suggestion.why.to_owned(),
        requires,
        destructive,
        requires_input,
    })
}

/// Render a list of handler [`ActionSuggestion`]s into validated [`NextAction`]s.
pub fn render_next_actions(
    suggestions: &[ActionSuggestion],
    reg: &NextActionRegistry,
    clearance: &Clearance,
    actionable_only: bool,
) -> Vec<NextAction> {
    suggestions
        .iter()
        .filter_map(|s| render_one_action(s, reg, clearance, actionable_only))
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use fforest_core::ids::TenantId;

    fn fixture_registry(ceiling: Milestone) -> NextActionRegistry {
        NextActionRegistry::new(
            vec![
                NextActionVerbRow {
                    name: VerbId("claim show".to_owned()),
                    milestone: Milestone::M0,
                    kind: VerbKind::Read,
                    runs_as: vec![],
                    next_action: "fforest claim show <id> --view card --json".to_owned(),
                    args: vec![
                        ArgName("<id>".to_owned()),
                        ArgName("--view".to_owned()),
                    ],
                    has_dry_run: false,
                    pagination_supported: false,
                },
                NextActionVerbRow {
                    name: VerbId("claim list".to_owned()),
                    milestone: Milestone::M0,
                    kind: VerbKind::Read,
                    runs_as: vec![],
                    next_action: String::new(), // no template!
                    args: vec![],
                    has_dry_run: false,
                    pagination_supported: true,
                },
                NextActionVerbRow {
                    name: VerbId("forecast register".to_owned()),
                    milestone: Milestone::M0,
                    kind: VerbKind::Commit,
                    runs_as: vec![],
                    next_action: "fforest forecast register --question <q> --dry-run".to_owned(),
                    args: vec![ArgName("--question".to_owned())],
                    has_dry_run: true,
                    pagination_supported: false,
                },
                NextActionVerbRow {
                    name: VerbId("effect execute".to_owned()),
                    milestone: Milestone::M2,
                    kind: VerbKind::Execute,
                    runs_as: vec![],
                    next_action: "fforest effect execute --confirm <digest>".to_owned(),
                    args: vec![ArgName("--confirm".to_owned())],
                    has_dry_run: false,
                    pagination_supported: false,
                },
                NextActionVerbRow {
                    name: VerbId("qual approve".to_owned()),
                    milestone: Milestone::M1,
                    kind: VerbKind::Admin,
                    runs_as: vec!["qual:admin".to_owned()],
                    next_action: "fforest qual approve --target <id> --reason {why}".to_owned(),
                    args: vec![
                        ArgName("--target".to_owned()),
                        ArgName("--reason".to_owned()),
                    ],
                    has_dry_run: false,
                    pagination_supported: false,
                },
                NextActionVerbRow {
                    name: VerbId("bad flag verb".to_owned()),
                    milestone: Milestone::M0,
                    kind: VerbKind::Read,
                    runs_as: vec![],
                    next_action: "fforest bad flag verb --undeclared <id>".to_owned(),
                    args: vec![ArgName("--declared".to_owned())],
                    has_dry_run: false,
                    pagination_supported: false,
                },
            ],
            ceiling,
        )
    }

    #[test]
    fn renders_only_registry_templates() {
        let reg = fixture_registry(Milestone::M1);
        let res = render_one_action(
            &ActionSuggestion {
                verb: "claim list",
                why: "list claims",
                values: vec![],
            },
            &reg,
            &Clearance::public(),
            false,
        );
        assert!(res.is_none());
    }

    #[test]
    fn typed_values_only() {
        // TypedValue has no String constructor (enforced by compile_fail doctest on TypedValue).
        let id = TypedValue::Claim(ClaimId(Digest32([0x11; 32])));
        assert!(id.render_token().starts_with("C-"));
        assert_eq!(TypedValue::RegistryLiteral("card").render_token(), "card");
        assert_eq!(TypedValue::Int(42).render_token(), "42");
    }

    #[test]
    fn commit_target_destructive() {
        let reg = fixture_registry(Milestone::M2);
        let mut clr = Clearance::public();
        clr.roles.insert("qual:admin".to_owned());

        let read_act = render_one_action(
            &ActionSuggestion {
                verb: "claim show",
                why: "inspect claim",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Claim(ClaimId(Digest32([1; 32]))),
                    label: Label::public(),
                }],
            },
            &reg,
            &clr,
            false,
        )
        .expect("read");
        assert!(!read_act.destructive);

        let commit_act = render_one_action(
            &ActionSuggestion {
                verb: "forecast register",
                why: "register forecast",
                values: vec![TypedValueBinding {
                    placeholder: "q",
                    value: TypedValue::Digest(Digest32([2; 32])),
                    label: Label::public(),
                }],
            },
            &reg,
            &clr,
            false,
        )
        .expect("commit");
        assert!(commit_act.destructive);

        let exec_act = render_one_action(
            &ActionSuggestion {
                verb: "effect execute",
                why: "execute approved effect",
                values: vec![TypedValueBinding {
                    placeholder: "digest",
                    value: TypedValue::Digest(Digest32([3; 32])),
                    label: Label::public(),
                }],
            },
            &reg,
            &clr,
            false,
        )
        .expect("execute");
        assert!(exec_act.destructive);

        let admin_act = render_one_action(
            &ActionSuggestion {
                verb: "qual approve",
                why: "approve qualification",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Digest(Digest32([4; 32])),
                    label: Label::public(),
                }],
            },
            &reg,
            &clr,
            false,
        )
        .expect("admin");
        assert!(admin_act.destructive);
    }

    #[test]
    fn requires_derivation() {
        let reg = fixture_registry(Milestone::M2);
        let mut clr = Clearance::public();
        clr.roles.insert("qual:admin".to_owned());

        let exec_act = render_one_action(
            &ActionSuggestion {
                verb: "effect execute",
                why: "execute",
                values: vec![TypedValueBinding {
                    placeholder: "digest",
                    value: TypedValue::Digest(Digest32([3; 32])),
                    label: Label::public(),
                }],
            },
            &reg,
            &clr,
            false,
        )
        .expect("exec");
        assert_eq!(exec_act.requires, Requires::Mandate);

        let human_act = render_one_action(
            &ActionSuggestion {
                verb: "qual approve",
                why: "human approval needed",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Digest(Digest32([4; 32])),
                    label: Label::public(),
                }],
            },
            &reg,
            &clr,
            false,
        )
        .expect("human");
        assert_eq!(human_act.requires, Requires::Human);

        // --actionable drops human-gated items!
        let dropped = render_one_action(
            &ActionSuggestion {
                verb: "qual approve",
                why: "human approval needed",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Digest(Digest32([4; 32])),
                    label: Label::public(),
                }],
            },
            &reg,
            &clr,
            true,
        );
        assert!(dropped.is_none());

        let read_act = render_one_action(
            &ActionSuggestion {
                verb: "claim show",
                why: "read",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Claim(ClaimId(Digest32([1; 32]))),
                    label: Label::public(),
                }],
            },
            &reg,
            &clr,
            false,
        )
        .expect("read");
        assert_eq!(read_act.requires, Requires::None);
    }

    #[test]
    fn why_is_producer_constant() {
        let reg = fixture_registry(Milestone::M1);
        let ok = render_one_action(
            &ActionSuggestion {
                verb: "claim show",
                why: "inspect underlying claim card",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Claim(ClaimId(Digest32([1; 32]))),
                    label: Label::public(),
                }],
            },
            &reg,
            &Clearance::public(),
            false,
        )
        .expect("ok");
        assert_eq!(ok.why, "inspect underlying claim card");

        let empty = render_one_action(
            &ActionSuggestion {
                verb: "claim show",
                why: "   ",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Claim(ClaimId(Digest32([1; 32]))),
                    label: Label::public(),
                }],
            },
            &reg,
            &Clearance::public(),
            false,
        );
        assert!(empty.is_none());
    }

    #[test]
    fn template_invokes_own_verb() {
        let reg = fixture_registry(Milestone::M1);
        let mut clr = Clearance::public();
        clr.roles.insert("qual:admin".to_owned());

        let act = render_one_action(
            &ActionSuggestion {
                verb: "qual approve",
                why: "approve with caller reason",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Digest(Digest32([0xaa; 32])),
                    label: Label::public(),
                }],
            },
            &reg,
            &clr,
            false,
        )
        .expect("qual approve");

        assert_eq!(act.cmd.verb.as_str(), "qual approve");
        assert!(act.cmd.argv.iter().any(|a| a.as_str() == "{why}"));
        assert_eq!(
            act.requires_input,
            vec![InputNeed::Arg {
                name: ArgName("--reason".to_owned()),
                kind: None,
            }]
        );
    }

    #[test]
    fn locked_target_not_runnable() {
        // M1 build ceiling: M2 `effect execute` is locked and never emitted.
        let reg = fixture_registry(Milestone::M1);
        let res = render_one_action(
            &ActionSuggestion {
                verb: "effect execute",
                why: "execute",
                values: vec![TypedValueBinding {
                    placeholder: "digest",
                    value: TypedValue::Digest(Digest32([3; 32])),
                    label: Label::public(),
                }],
            },
            &reg,
            &Clearance::public(),
            false,
        );
        assert!(res.is_none());

        // Missing role in runs_as is also dropped.
        let no_role = render_one_action(
            &ActionSuggestion {
                verb: "qual approve",
                why: "approve",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Digest(Digest32([4; 32])),
                    label: Label::public(),
                }],
            },
            &reg,
            &Clearance::public(),
            false,
        );
        assert!(no_role.is_none());
    }

    #[test]
    fn args_checked_against_verb_args() {
        let reg = fixture_registry(Milestone::M1);
        let rejected = render_one_action(
            &ActionSuggestion {
                verb: "bad flag verb",
                why: "should reject undeclared flag",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Digest(Digest32([1; 32])),
                    label: Label::public(),
                }],
            },
            &reg,
            &Clearance::public(),
            false,
        );
        assert!(rejected.is_none());
    }

    #[test]
    fn unreadable_value_drops_action() {
        let reg = fixture_registry(Milestone::M1);
        let mut restricted = Label::public();
        restricted.tier = LabelTier::Venture;
        restricted.tenants.insert(TenantId::new("pineco").expect("tenant"));

        // Public principal cannot read Venture/pineco label -> entire action dropped, never masked!
        let dropped = render_one_action(
            &ActionSuggestion {
                verb: "claim show",
                why: "inspect claim",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Claim(ClaimId(Digest32([0x77; 32]))),
                    label: restricted.clone(),
                }],
            },
            &reg,
            &Clearance::public(),
            false,
        );
        assert!(dropped.is_none());

        // Cleared principal receives the action.
        let mut cleared = Clearance::public();
        cleared.max_tier = LabelTier::Venture;
        cleared.tenants.insert(TenantId::new("pineco").expect("tenant"));
        let shown = render_one_action(
            &ActionSuggestion {
                verb: "claim show",
                why: "inspect claim",
                values: vec![TypedValueBinding {
                    placeholder: "id",
                    value: TypedValue::Claim(ClaimId(Digest32([0x77; 32]))),
                    label: restricted,
                }],
            },
            &reg,
            &cleared,
            false,
        );
        assert!(shown.is_some());
    }

    #[test]
    fn prop_rendered_actions_always_valid() {
        let reg = fixture_registry(Milestone::M2);
        let mut clr = Clearance::public();
        clr.roles.insert("qual:admin".to_owned());
        let verbs = ["claim show", "claim list", "forecast register", "effect execute", "qual approve", "bad flag verb"];
        for i in 0..64u8 {
            let v = verbs[(i as usize) % verbs.len()];
            let sug = ActionSuggestion {
                verb: v,
                why: "generated suggestion",
                values: vec![
                    TypedValueBinding {
                        placeholder: "id",
                        value: TypedValue::Claim(ClaimId(Digest32([i; 32]))),
                        label: Label::public(),
                    },
                    TypedValueBinding {
                        placeholder: "q",
                        value: TypedValue::Digest(Digest32([i; 32])),
                        label: Label::public(),
                    },
                    TypedValueBinding {
                        placeholder: "digest",
                        value: TypedValue::Digest(Digest32([i; 32])),
                        label: Label::public(),
                    },
                ],
            };
            if let Some(act) = render_one_action(&sug, &reg, &clr, false) {
                let row = reg.get(act.cmd.verb.as_str()).expect("published row");
                for tok in &act.cmd.argv {
                    if tok.as_str().starts_with("--") {
                        assert!(flag_allowed(row, tok.as_str()));
                    }
                }
            }
        }
    }
}
