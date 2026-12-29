//! Registry admission and inert command-template expansion.
use super::*;
use crate::registry::{Table, Value as Toml};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Milestone {
    M0,
    M1,
    M2,
    M3,
    M4,
}
impl Milestone {
    pub fn parse(value: &str) -> Result<Self, RefusalError> {
        match value {
            "M0" => Ok(Self::M0),
            "M1" => Ok(Self::M1),
            "M2" => Ok(Self::M2),
            "M3" => Ok(Self::M3),
            "M4" => Ok(Self::M4),
            _ => Err(invalid("milestone", "expected M0 through M4")),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerbKind {
    Read,
    Explain,
    Plan,
    Prepare,
    Execute,
    Commit,
    Admin,
}
impl VerbKind {
    pub fn parse(value: &str) -> Result<Self, RefusalError> {
        match value {
            "read" => Ok(Self::Read),
            "explain" => Ok(Self::Explain),
            "plan" => Ok(Self::Plan),
            "prepare" => Ok(Self::Prepare),
            "execute" => Ok(Self::Execute),
            "commit" => Ok(Self::Commit),
            "admin" => Ok(Self::Admin),
            _ => Err(invalid("kind", "unknown verb kind")),
        }
    }
    fn suggestible(self) -> bool {
        !matches!(self, Self::Execute | Self::Commit | Self::Admin)
    }
}

/// The read-only part of FMT-VERBS-1 needed to admit repair commands.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerbSpec {
    pub name: VerbId,
    pub milestone: Milestone,
    pub kind: VerbKind,
    pub args: Vec<ArgName>,
}

/// A validated command view. Canonical verb names, never aliases, are used.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerbTable {
    verbs: BTreeMap<String, VerbSpec>,
    ceiling: Milestone,
}
impl VerbTable {
    pub fn new(verbs: Vec<VerbSpec>, ceiling: Milestone) -> Result<Self, RefusalError> {
        let mut map = BTreeMap::new();
        for verb in verbs {
            validate_verb_name(verb.name.as_str())?;
            let mut names = BTreeSet::new();
            for arg in &verb.args {
                ArgName::new(arg.0.clone())?;
                if !names.insert(arg.0.clone()) {
                    return Err(invalid("verb.arg", "duplicate argument"));
                }
            }
            if map.insert(verb.name.0.clone(), verb).is_some() {
                return Err(invalid("verb.name", "duplicate verb"));
            }
        }
        Ok(Self {
            verbs: map,
            ceiling,
        })
    }

    /// Parse the suggestion-relevant fields from the strict TOML subset.
    /// The complete verb schema remains owned by the CLI registry validator.
    pub fn from_toml(source: &str, ceiling: Milestone) -> Result<Self, RefusalError> {
        let doc = crate::registry::parse("registries/verbs.toml", source.as_bytes())
            .map_err(|e| invalid("verbs", e.to_string()))?;
        let Some(Toml::Array(rows)) = doc.root.get("verb") else {
            return Err(invalid("verbs", "expected [[verb]] rows"));
        };
        let mut verbs = Vec::new();
        for row in rows {
            let Toml::Table(row) = row else {
                return Err(invalid("verbs", "expected a verb table"));
            };
            let args = match row.get("arg") {
                None => Vec::new(),
                Some(Toml::Array(args)) => args
                    .iter()
                    .map(|arg| {
                        let Toml::Table(arg) = arg else {
                            return Err(invalid("verb.arg", "expected an argument table"));
                        };
                        ArgName::new(toml_str(arg, "name")?)
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                _ => return Err(invalid("verb.arg", "expected argument tables")),
            };
            verbs.push(VerbSpec {
                name: VerbId(toml_str(row, "name")?.into()),
                milestone: Milestone::parse(toml_str(row, "milestone")?)?,
                kind: VerbKind::parse(toml_str(row, "kind")?)?,
                args,
            });
        }
        Self::new(verbs, ceiling)
    }
    pub fn embedded() -> &'static Self {
        static TABLE: LazyLock<VerbTable> = LazyLock::new(|| {
            VerbTable::from_toml(
                include_str!("../../../../registries/verbs.toml"),
                Milestone::M0,
            )
            .expect("checked embedded verb registry")
        });
        &TABLE
    }
    pub fn get(&self, name: &str) -> Option<&VerbSpec> {
        self.verbs.get(name)
    }
    pub fn ceiling(&self) -> Milestone {
        self.ceiling
    }

    pub(super) fn available(&self, name: &str) -> Result<&VerbSpec, RefusalError> {
        let verb = self
            .get(name)
            .ok_or_else(|| invalid("fix_cmd", "repair verb is not registered"))?;
        if verb.milestone > self.ceiling {
            return Err(invalid(
                "fix_cmd",
                "repair verb exceeds the active milestone",
            ));
        }
        if !verb.kind.suggestible() {
            return Err(invalid(
                "fix_cmd",
                "execute, commit and admin verbs cannot be suggested",
            ));
        }
        Ok(verb)
    }
}
fn toml_str<'a>(row: &'a Table, field: &str) -> Result<&'a str, RefusalError> {
    match row.get(field) {
        Some(Toml::Str(s)) => Ok(s),
        _ => Err(invalid(field, "expected a string")),
    }
}
fn word_ok(value: &str) -> bool {
    let mut chars = value.bytes();
    chars.next().is_some_and(|b| b.is_ascii_lowercase())
        && chars.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
pub(super) fn validate_verb_name(value: &str) -> Result<(), RefusalError> {
    if value.split(' ').all(word_ok) {
        Ok(())
    } else {
        Err(invalid("verb", "expected canonical lowercase verb words"))
    }
}
pub(super) fn placeholder_name_ok(value: &str) -> bool {
    let mut chars = value.bytes();
    chars.next().is_some_and(|b| b.is_ascii_lowercase())
        && !value.ends_with('-')
        && chars.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}
pub(super) fn arg_name_ok(value: &str) -> bool {
    if let Some(flag) = value.strip_prefix("--") {
        return word_ok(flag);
    }
    value
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .is_some_and(placeholder_name_ok)
}
pub(super) fn held_id_ok(id: &TypedId) -> Result<(), RefusalError> {
    TypedId::new(id.0.clone()).map_err(|_| invalid("held", "invalid held ID"))?;
    if id.0.starts_with('-') || id.0.contains(['<', '>', '{', '}']) {
        return Err(invalid(
            "held",
            "held IDs cannot introduce flags or placeholders",
        ));
    }
    Ok(())
}
pub(super) fn validate_stale(reference: &StaleRef) -> Result<(), RefusalError> {
    TypedId::new(reference.id.0.clone()).map_err(|_| invalid("stale_refs", "invalid stale ID"))?;
    if reference.expected == reference.current {
        return Err(invalid(
            "stale_refs",
            "expected and current digests must differ",
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Token<'a> {
    Literal(&'a str),
    Held(&'a str),
    Caller(&'a str),
}
fn token(value: &str) -> Result<Token<'_>, RefusalError> {
    for (left, right, held) in [('<', '>', true), ('{', '}', false)] {
        if let Some(name) = value.strip_prefix(left).and_then(|s| s.strip_suffix(right)) {
            if !placeholder_name_ok(name) {
                return Err(invalid("template", "malformed placeholder"));
            }
            return Ok(if held {
                Token::Held(name)
            } else {
                Token::Caller(name)
            });
        }
    }
    if value.is_empty()
        || value.chars().any(char::is_control)
        || value.contains(['<', '>', '{', '}'])
    {
        return Err(invalid("template", "malformed literal or placeholder"));
    }
    Ok(Token::Literal(value))
}

/// Validate syntax without inventing a verb that is absent from the registry.
pub(super) fn validate_template_syntax(template: &str) -> Result<(), RefusalError> {
    let words: Vec<_> = template.split(' ').collect();
    if words.len() < 2
        || words[0] != "fforest"
        || words
            .iter()
            .any(|w| w.is_empty() || w.chars().any(char::is_whitespace))
    {
        return Err(invalid(
            "template",
            "expected fforest and single-space-separated tokens",
        ));
    }
    if !word_ok(words[1]) {
        return Err(invalid("template", "expected a canonical verb word"));
    }
    for (i, word) in words.iter().enumerate().skip(1) {
        match token(word)? {
            Token::Caller(_)
                if i == 1 || !arg_name_ok(words[i - 1]) || !words[i - 1].starts_with("--") =>
            {
                return Err(invalid(
                    "template",
                    "caller placeholders must follow a declared flag",
                ));
            }
            Token::Literal(v) if v.starts_with("--") && !arg_name_ok(v) => {
                return Err(invalid("template", "invalid flag spelling"));
            }
            _ => {}
        }
    }
    Ok(())
}
fn split_template<'a>(
    template: &'a str,
    verbs: &'a VerbTable,
) -> Result<Option<(&'a VerbSpec, Vec<&'a str>)>, RefusalError> {
    validate_template_syntax(template)?;
    let body = &template["fforest ".len()..];
    // Select the longest registered name before checking its ceiling/kind.
    let selected = verbs
        .verbs
        .values()
        .filter(|v| {
            body == v.name.as_str()
                || body
                    .strip_prefix(v.name.as_str())
                    .is_some_and(|s| s.starts_with(' '))
        })
        .max_by_key(|v| v.name.0.len());
    Ok(selected.map(|v| {
        let tail = &body[v.name.0.len()..];
        (
            v,
            if tail.is_empty() {
                Vec::new()
            } else {
                tail[1..].split(' ').collect()
            },
        )
    }))
}
fn admitted_flag(verb: &VerbSpec, flag: &str) -> bool {
    verb.args.iter().any(|a| a.as_str() == flag)
}

pub(super) fn validate_command(
    command: &CommandRef,
    verbs: &VerbTable,
) -> Result<(), RefusalError> {
    validate_verb_name(command.verb.as_str())?;
    let verb = verbs.available(command.verb.as_str())?;
    for (i, arg) in command.argv.iter().enumerate() {
        Arg::new(arg.0.clone())?;
        if arg.0.starts_with("--") && !admitted_flag(verb, &arg.0) {
            return Err(invalid("argv", "flag is not declared for this verb"));
        }
        match token(&arg.0)? {
            Token::Held(_) => return Err(invalid("argv", "held-ID placeholders must be resolved")),
            Token::Caller(_)
                if i == 0
                    || !command.argv[i - 1].0.starts_with("--")
                    || !admitted_flag(verb, &command.argv[i - 1].0) =>
            {
                return Err(invalid(
                    "argv",
                    "caller placeholder must follow a declared flag",
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

struct Resolution {
    command: Option<CommandRef>,
    requires_input: Vec<InputNeed>,
    reason: Option<String>,
}
fn unavailable(reason: String) -> Resolution {
    Resolution {
        command: None,
        requires_input: Vec::new(),
        reason: Some(reason),
    }
}
fn missing_reason(names: &[&str]) -> String {
    format!(
        "Supply held IDs for {} before using this repair command.",
        names
            .iter()
            .map(|n| format!("<{n}>"))
            .collect::<Vec<_>>()
            .join(", ")
    )
}
fn resolve_template(
    template: &str,
    held: &BTreeMap<String, TypedId>,
    verbs: &VerbTable,
) -> Result<Resolution, RefusalError> {
    let Some((verb, args)) = split_template(template, verbs)? else {
        return Ok(unavailable(
            "Register the catalogue repair verb before suggesting this command.".into(),
        ));
    };
    if verb.milestone > verbs.ceiling {
        return Ok(unavailable("The catalogue repair verb exceeds the active milestone; use the documented repair steps.".into()));
    }
    if !verb.kind.suggestible() {
        return Ok(unavailable("The catalogue repair verb is execute, commit or admin; use the documented repair steps.".into()));
    }
    let mut argv = Vec::new();
    let mut needs = Vec::new();
    let mut missing = Vec::new();
    for (i, value) in args.iter().enumerate() {
        match token(value)? {
            Token::Literal(flag) if flag.starts_with("--") && !admitted_flag(verb, flag) => {
                return Ok(unavailable(format!(
                    "Register the catalogue repair flag {flag} for this verb before suggesting the command."
                )));
            }
            Token::Literal(literal) => argv.push(Arg(literal.into())),
            Token::Held(name) => {
                if let Some(id) = held.get(name) {
                    held_id_ok(id)?;
                    argv.push(Arg(id.0.clone()));
                } else if !missing.contains(&name) {
                    missing.push(name);
                }
            }
            Token::Caller(_) => {
                let flag = args
                    .get(i.wrapping_sub(1))
                    .ok_or_else(|| invalid("template", "caller placeholder has no flag"))?;
                if !flag.starts_with("--") || !admitted_flag(verb, flag) {
                    return Ok(unavailable("Register the caller-input flag before suggesting the catalogue repair command.".into()));
                }
                needs.push(InputNeed::Arg {
                    name: ArgName((*flag).into()),
                    kind: None,
                });
                argv.push(Arg((*value).into()));
            }
        }
    }
    if !missing.is_empty() {
        return Ok(unavailable(missing_reason(&missing)));
    }
    let command = CommandRef {
        verb: verb.name.clone(),
        argv,
    };
    validate_command(&command, verbs)?;
    Ok(Resolution {
        command: Some(command),
        requires_input: needs,
        reason: None,
    })
}

pub(super) struct ResolvedRow {
    pub fix_cmd: Option<CommandRef>,
    pub requires_input: Vec<InputNeed>,
    pub fix_hint: String,
    pub alternatives: Vec<CommandRef>,
}
pub(super) fn resolve_row(
    row: &RefusalRow,
    held: &BTreeMap<String, TypedId>,
    verbs: &VerbTable,
) -> Result<ResolvedRow, RefusalError> {
    let mut out = ResolvedRow {
        fix_cmd: None,
        requires_input: Vec::new(),
        fix_hint: row.fix_hint.clone(),
        alternatives: Vec::new(),
    };
    if let Some(template) = &row.fix_cmd {
        let resolved = resolve_template(template, held, verbs)?;
        out.fix_cmd = resolved.command;
        out.requires_input = resolved.requires_input;
        // Below M1, §13.6 landbase amend templates render null fix_cmd with the §13.6 hint
        // verbatim and retain the `--ops` caller-input requirement (`B3D-WP-04-28`, `-93`).
        if out.fix_cmd.is_none()
            && matches!(row.code.0, 135 | 136 | 138)
            && verbs.ceiling < Milestone::M1
        {
            out.requires_input.push(InputNeed::Arg {
                name: ArgName("--ops".into()),
                kind: None,
            });
        } else if let Some(reason) = resolved.reason
            && !out.fix_hint.ends_with(&reason)
        {
            out.fix_hint.push(' ');
            out.fix_hint.push_str(&reason);
        }
    } else {
        // Static B3D-WP-04-28 input requirements for §13.6 rows whose fix_cmd is null
        // (B3D-WP-04-93).
        match row.code.0 {
            131 | 158 => out.requires_input.push(InputNeed::Role {
                role: RoleId("fforest-mirror".into()),
                verb: VerbId("data mirror".into()),
            }),
            135 | 136 | 138 => out.requires_input.push(InputNeed::Arg {
                name: ArgName("--ops".into()),
                kind: None,
            }),
            _ => {}
        }
    }
    for template in &row.alternatives {
        let resolved = resolve_template(template, held, verbs)?;
        if let Some(command) = resolved.command {
            out.alternatives.push(command);
        }
        for need in resolved.requires_input {
            if !out.requires_input.contains(&need) {
                out.requires_input.push(need);
            }
        }
        if let Some(reason) = resolved.reason
            && !out.fix_hint.ends_with(&reason)
        {
            out.fix_hint.push(' ');
            out.fix_hint.push_str(&reason);
        }
    }
    Ok(out)
}

/// Linear-time distance-at-most-one test, including one adjacent transposition.
pub fn within_one_edit(left: &str, right: &str) -> bool {
    let a: Vec<_> = left.chars().collect();
    let b: Vec<_> = right.chars().collect();
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let mut i = 0;
    while i < a.len().min(b.len()) && a[i] == b[i] {
        i += 1;
    }
    if i == a.len().min(b.len()) {
        return true;
    }
    if a.len() == b.len() {
        a[i + 1..] == b[i + 1..]
            || (i + 1 < a.len() && a[i] == b[i + 1] && a[i + 1] == b[i] && a[i + 2..] == b[i + 2..])
    } else if a.len() > b.len() {
        a[i + 1..] == b[i..]
    } else {
        a[i..] == b[i + 1..]
    }
}
pub(super) fn suggest_flag(
    verb: &VerbId,
    misspelled: &str,
    verbs: &VerbTable,
) -> Result<Option<CommandRef>, RefusalError> {
    validate_verb_name(verb.as_str())?;
    let Ok(spec) = verbs.available(verb.as_str()) else {
        return Ok(None);
    };
    if !misspelled.starts_with("--") || spec.args.iter().any(|a| a.as_str() == misspelled) {
        return Ok(None);
    }
    let candidates: Vec<_> = spec
        .args
        .iter()
        .filter(|a| a.0.starts_with("--") && within_one_edit(misspelled, a.as_str()))
        .collect();
    if candidates.len() != 1 {
        return Ok(None);
    }
    Ok(Some(CommandRef {
        verb: verb.clone(),
        argv: vec![Arg(candidates[0].0.clone())],
    }))
}

// Recover only the held values actually present in a received command. Literal
// and caller tokens must match the catalogue exactly, so arbitrary argv cannot
// be smuggled into a refusal during decode.
fn recover_held(
    refusal: &Refusal,
    row: &RefusalRow,
    verbs: &VerbTable,
) -> Result<BTreeMap<String, TypedId>, RefusalError> {
    let mut held = BTreeMap::new();
    let Some(template) = &row.fix_cmd else {
        return Ok(held);
    };
    let Some((verb, args)) = split_template(template, verbs)? else {
        return Ok(held);
    };
    if let Some(command) = &refusal.inner.fix_cmd {
        if command.verb != verb.name || command.argv.len() != args.len() {
            return Err(invalid(
                "fix_cmd",
                "command does not match its catalogue template",
            ));
        }
        for (source, actual) in args.iter().zip(&command.argv) {
            match token(source)? {
                Token::Held(name) => {
                    let id = TypedId(actual.0.clone());
                    held_id_ok(&id)?;
                    if held
                        .insert(name.into(), id.clone())
                        .is_some_and(|old| old != id)
                    {
                        return Err(invalid(
                            "fix_cmd",
                            "repeated held placeholder has conflicting values",
                        ));
                    }
                }
                _ if actual.0 != *source => {
                    return Err(invalid(
                        "fix_cmd",
                        "literal or caller placeholder was changed",
                    ));
                }
                _ => {}
            }
        }
    } else {
        // A null command may name any nonempty subset of the template's held
        // placeholders as missing. Reconstruct dummy bindings for the rest and
        // let exact deterministic resolution check the complete hint below.
        let prefix = format!("{} Supply held IDs for ", row.fix_hint);
        let suffix = " before using this repair command.";
        if let Some(list) = refusal
            .inner
            .fix_hint
            .strip_prefix(&prefix)
            .and_then(|s| s.strip_suffix(suffix))
        {
            let absent: Vec<_> = list.split(", ").collect();
            let names: Vec<_> = args
                .iter()
                .filter_map(|a| match token(a) {
                    Ok(Token::Held(n)) => Some(n),
                    _ => None,
                })
                .collect();
            if absent.is_empty()
                || absent
                    .iter()
                    .any(|a| !names.iter().any(|n| *a == format!("<{n}>")))
            {
                return Err(invalid("fix_hint", "unknown missing placeholder"));
            }
            for name in names {
                if !absent.iter().any(|a| *a == format!("<{name}>")) {
                    held.insert(name.into(), TypedId("held-id-for-validation".into()));
                }
            }
        }
    }
    Ok(held)
}

pub(super) fn validate_refusal(refusal: &Refusal, verbs: &VerbTable) -> Result<(), RefusalError> {
    let inner = refusal.inner.as_ref();
    let row = live_row(inner.code)?;
    let teaching = super::context_teaching(inner.code, &inner.where_)?;
    let expected_what = teaching
        .as_ref()
        .map_or(row.what.as_str(), |(what, _)| what);
    let expected_retry_after_s =
        super::dynamic_retry_after_s(inner.code, &inner.where_)?.or(row.retry_after_s);
    if inner.what != expected_what
        || inner.retryable != row.retryable
        || inner.retry_after_s != expected_retry_after_s
        || inner.docs != row.docs
    {
        return Err(invalid(
            "refusal",
            "catalogue teaching text, docs and retry policy are immutable",
        ));
    }
    Locator::new(inner.where_.0.clone())?;
    if !why_ok(inner.why.as_str()) {
        return Err(invalid("why", "expected registries/file.toml#key"));
    }
    let mut stale = BTreeSet::new();
    for reference in &inner.stale_refs {
        validate_stale(reference)?;
        if !stale.insert(reference.id.0.clone()) {
            return Err(invalid("stale_refs", "duplicate stale ID"));
        }
    }
    let held = recover_held(refusal, row, verbs)?;
    let resolved = resolve_row(row, &held, verbs)?;
    let uu_repair = super::uu::repair(inner.code, &inner.where_, verbs)?;
    let mut expected_needs = match &uu_repair {
        Some((_, needs)) => needs.clone(),
        None => resolved.requires_input,
    };
    if matches!(
        inner.code,
        REF_330 | REF_258 | REF_267 | REF_269 | REF_270 | REF_274 | REF_410
    ) {
        let roles: Vec<_> = inner
            .requires_input
            .iter()
            .filter(|n| matches!(n, InputNeed::Role { .. }))
            .collect();
        if inner.code == REF_330 && roles.len() != 1 {
            return Err(invalid(
                "requires_input",
                "RoleRequired needs exactly one explicit role and verb",
            ));
        }
        if roles.len() > 1 {
            return Err(invalid(
                "requires_input",
                "at most one explicit role and verb may be attached",
            ));
        }
        if let Some(role_need) = roles.first() {
            let InputNeed::Role { role, verb } = role_need else {
                unreachable!()
            };
            RoleId::new(role.0.clone()).map_err(|_| invalid("role", "invalid role ID"))?;
            validate_verb_name(verb.as_str())?;
            expected_needs.push((*role_need).clone());
        }
    }
    let expected_hint = teaching
        .as_ref()
        .map_or(resolved.fix_hint.as_str(), |(_, hint)| hint);
    if inner.requires_input != expected_needs
        || inner.fix_hint != expected_hint
        || inner.alternatives != resolved.alternatives
    {
        return Err(invalid(
            "refusal",
            "repair guidance does not match the catalogue and current verb registry",
        ));
    }
    let expected_fix_cmd = match uu_repair {
        Some((cmd, _)) => cmd,
        None => resolved.fix_cmd,
    };
    if inner.code == REF_110
        && let Some(command) = inner.fix_cmd.as_ref()
    {
        validate_command(command, verbs)?;
        if command.argv.len() != 1 || !command.argv[0].0.starts_with("--") {
            return Err(invalid(
                "fix_cmd",
                "argument-error repair must name one admitted flag",
            ));
        }
    } else if inner.fix_cmd != expected_fix_cmd {
        return Err(invalid(
            "fix_cmd",
            "repair command does not match the catalogue and current verb registry",
        ));
    }
    Ok(())
}
