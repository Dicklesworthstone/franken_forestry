//! The rows an owner bead has completed (BD-040, §11.4): their field rules, their command templates against
//! `registries/verbs.toml`, and the `fforest-core` Rust table generated from them.

use super::{Finding, RefusalRow, Registry, Rule, code_str, finding};
use crate::verbs::{self, Kind, Verb};
use std::fmt::Write as _;

/// The table `xtask gen refusals` writes, relative to the repository root.
pub const ROWS: &str = "crates/fforest-core/src/refusal/rows.rs";
pub const VERBS: &str = "registries/verbs.toml";

/// The plan gives these rows a `commit` verb (§13.5 `landbase amend`, §10 `forecast register`). `fforest-core` never
/// suggests one: the refusal carries a null `fix_cmd` and a hint. No other row may name a verb that changes state.
const COMMIT_TEMPLATES: [u16; 5] = [135, 136, 138, 221, 224];

/// An owner bead has written at least one of its fields.
fn started(r: &RefusalRow) -> bool {
    r.retryable.is_some()
        || r.retry_after_s.is_some()
        || r.fix_cmd.is_some()
        || r.docs.is_some()
        || r.what.is_some()
        || r.fix_hint.is_some()
        || r.alternatives.is_some()
}

/// The Part II rows and the four §28.14 rows BD-040 completes.
fn part_ii(code: u16) -> bool {
    matches!(code, 101..=111 | 113..=122 | 210..=248 | 304 | 308 | 329 | 330 | 490..=492)
}

fn check_fields(r: &RefusalRow, out: &mut Vec<Finding>) {
    let mut add = |message: String| out.push(finding(Rule::Fields, Some(r.code), message));
    for (field, text) in [("what", &r.what), ("fix_hint", &r.fix_hint)] {
        let filled = text
            .as_deref()
            .is_some_and(|t| !t.is_empty() && t.trim() == t && !t.chars().any(char::is_control));
        if !filled {
            add(format!("`{field}` must be non-empty, trimmed text"));
        }
    }
    if r.alternatives.is_none() {
        add("`alternatives` is missing (write [] for none)".to_owned());
    }
    if r.retryable.is_none() {
        add("`retryable` is missing".to_owned());
    }
    if part_ii(r.code) && (r.retryable == Some(r.code != 214) || r.retry_after_s.is_some()) {
        add("of the Part II rows only 214 is retryable, and none has `retry_after_s`".to_owned());
    }
    let anchor = format!("robot-docs#{}", code_str(r.code));
    if r.docs.as_ref().is_some_and(|d| *d != anchor) {
        add(format!("`docs` must be {anchor}"));
    }
}

fn word(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn flag(s: &str) -> bool {
    s.strip_prefix("--").is_some_and(word)
}

/// The name inside `<x>` or `{x}`, when `s` is exactly that.
fn placeholder(s: &str, open: char, close: char) -> Option<&str> {
    let name = s.strip_prefix(open)?.strip_suffix(close)?;
    let ok = name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'));
    ok.then_some(name)
}

/// Check one template (B3D-WP-01a-61, -64): `fforest <verb words> <token>*`, where `<x>` is a held id and `{x}` is
/// caller input right after a flag. `Ok(Some(why))` is a template that renders as null for now.
pub fn resolve(template: &str, verbs: &[Verb], may_commit: bool) -> Result<Option<String>, String> {
    let bad = |why: &str| Err(format!("template `{template}`: {why}"));
    let Some(body) = template.strip_prefix("fforest ") else {
        return bad("must start with `fforest `");
    };
    let words: Vec<&str> = body.split(' ').collect();
    if !word(words[0]) {
        return bad("no verb after `fforest`");
    }
    for (i, w) in words.iter().enumerate() {
        if placeholder(w, '{', '}').is_some() {
            if i == 0 || !flag(words[i - 1]) {
                return bad(&format!("`{w}` must directly follow a flag"));
            }
        } else if placeholder(w, '<', '>').is_none()
            && (w.is_empty()
                || w.contains(['<', '>', '{', '}'])
                || w.chars().any(|c| c.is_whitespace() || c.is_control())
                || (w.starts_with("--") && !flag(w)))
        {
            return bad(&format!("malformed token `{w}`"));
        }
    }
    // The longest registered name wins: `world show` before `world`.
    let named = |v: &&Verb| {
        let rest = body.strip_prefix(v.name.as_str());
        rest.is_some_and(|r| r.is_empty() || r.starts_with(' '))
    };
    let Some(verb) = verbs.iter().filter(named).max_by_key(|v| v.name.len()) else {
        return Ok(Some(format!("no {VERBS} row for `{template}`")));
    };
    let allowed = match verb.kind {
        Kind::Read | Kind::Explain | Kind::Plan | Kind::Prepare => true,
        Kind::Commit => may_commit,
        Kind::Execute | Kind::Admin => false,
    };
    if !allowed {
        return bad(&format!(
            "`{}` is a {} verb, and a suggestion never changes state",
            verb.name, verb.kind
        ));
    }
    let declared = |f: &str| verb.args.iter().any(|a| a.name == f);
    for (i, w) in words.iter().enumerate() {
        if flag(w) && !declared(w) {
            if words.get(i + 1).is_some_and(|n| n.starts_with('{')) {
                return bad(&format!("`{}` has no `{w}` argument", verb.name));
            }
            return Ok(Some(format!("`{}` has no `{w}` argument", verb.name)));
        }
    }
    Ok(None)
}

/// Every rule for the completed rows, and whether `rows` is what [`render`] writes.
pub fn check(reg: &Registry, verbs: &[Verb], rows: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for r in reg.refusals.iter().filter(|r| started(r)) {
        check_fields(r, &mut out);
        let may_commit = COMMIT_TEMPLATES.contains(&r.code);
        let fix = r.fix_cmd.iter().map(|t| (t, may_commit));
        let alternatives = r.alternatives.iter().flatten().map(|t| (t, false));
        for (template, may_commit) in fix.chain(alternatives) {
            if let Err(why) = resolve(template, verbs, may_commit) {
                out.push(finding(Rule::Template, Some(r.code), why));
            }
        }
    }
    if out.is_empty() && render(reg) != rows {
        out.push(finding(
            Rule::Generated,
            first_difference(&render(reg), rows),
            format!("{ROWS} differs from the registry; run xtask gen refusals"),
        ));
    }
    out
}

/// The code of the first generated row that `rows` does not hold.
fn first_difference(want: &str, rows: &str) -> Option<u16> {
    let row = want.split("        RefusalRow {\n").skip(1);
    let missing = row.into_iter().find(|block| !rows.contains(*block))?;
    let code = missing.trim_start().strip_prefix("code: RefusalCode(")?;
    code.split(')').next()?.parse().ok()
}

/// [`check`] on file bytes. A registry that does not decode is `check-refusals`' own finding.
pub fn check_files(reg: &Registry, verbs_toml: &[u8], rows: &[u8]) -> Vec<Finding> {
    match verbs::parse(VERBS, verbs_toml) {
        Ok(v) => check(reg, &v.verbs, &String::from_utf8_lossy(rows)),
        Err(f) => vec![finding(
            Rule::Template,
            None,
            format!("{VERBS} does not decode ({} findings)", f.len()),
        )],
    }
}

fn code_list(codes: &[u16]) -> String {
    let mut out = String::new();
    for line in codes.chunks(19) {
        let line: Vec<String> = line.iter().map(u16::to_string).collect();
        let _ = writeln!(out, "    {},", line.join(", "));
    }
    out
}

fn joined<T>(items: &[T], one: impl Fn(&T) -> String) -> String {
    items.iter().map(one).collect::<Vec<_>>().join(", ")
}

/// The whole of [`ROWS`]: every completed row in code order, with one constant for each live one.
pub fn render(reg: &Registry) -> String {
    let mut all: Vec<&RefusalRow> = reg.refusals.iter().collect();
    all.sort_by_key(|r| r.code);
    let codes = |keep: &dyn Fn(&RefusalRow) -> bool| -> Vec<u16> {
        let kept = all.iter().filter(|r| keep(r));
        kept.map(|r| r.code).collect()
    };
    let mut out = String::from(
        "//! Generated from registries/refusals.toml by `xtask gen refusals`; do not edit.\n\
         use super::{DocAnchor, ExitCode, RefusalCode, RefusalRow};\n\n",
    );
    for (head, codes) in [
        ("pub const OWNED_CODES", codes(&started)),
        ("pub(super) const REGISTERED_CODES", codes(&|_| true)),
        (
            "pub(super) const RETIRED_CODES",
            codes(&RefusalRow::is_retired),
        ),
    ] {
        let _ = write!(out, "{head}: &[u16] = &[\n{}];\n", code_list(&codes));
    }
    out.push('\n');
    for c in codes(&|r| started(r) && !r.is_retired()) {
        let _ = writeln!(out, "pub const REF_{c}: RefusalCode = RefusalCode({c});");
    }
    out.push_str("\npub(super) fn generated_rows() -> Vec<RefusalRow> {\n    vec![\n");
    for r in all.iter().filter(|r| started(r)) {
        let text = |t: &Option<String>| format!("{:?}.into()", t.as_deref().unwrap_or_default());
        let alternatives = match r.alternatives.as_deref().unwrap_or_default() {
            [] => "Vec::new()".to_owned(),
            some => format!("vec![{}]", joined(some, |a| format!("{a:?}.into()"))),
        };
        // 410 has no `docs` until BD-485 (B3D-FINAL-10); its anchor is its own code like every other row's.
        let _ = write!(
            out,
            "        RefusalRow {{\n            code: RefusalCode({code}),\n            name: {name:?}.into(),\n            \
             exit: ExitCode({exit}),\n            retryable: {retryable},\n            \
             retry_after_s: {retry:?},\n            owner: {owner:?}.into(),\n            fix_cmd: {fix},\n            \
             docs: DocAnchor(\"robot-docs#{anchor}\".into()),\n            what: {what},\n            \
             fix_hint: {hint},\n            alternatives: {alternatives},\n            \
             alt_exits: vec![{alt}],\n            retired_by: vec![{by}],\n        }},\n",
            code = r.code,
            name = r.name,
            exit = r.exit,
            retryable = r.effective_retryable(),
            retry = r.retry_after_s,
            owner = r.owner,
            fix = match &r.fix_cmd {
                None => "None".to_owned(),
                Some(t) => format!("Some({t:?}.into())"),
            },
            anchor = code_str(r.code),
            what = text(&r.what),
            hint = text(&r.fix_hint),
            alt = joined(&r.alt_exits, |x| format!("ExitCode({x})")),
            by = joined(&r.retired_by, |c| format!("RefusalCode({c})")),
        );
    }
    out.push_str("    ]\n}\n");
    out
}
