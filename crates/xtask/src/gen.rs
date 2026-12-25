//! Deterministic M0 verb generation (BD-301), schema-fence extraction (BD-308),
//! and §40.7 claim-ceiling registry generation (BD-315).
//! Registry rows with no adapter remain locked; a product binary never links the tooling crate.
pub mod claim_ceiling;
pub mod schema_fences;

use crate::{allowlist, gates::Milestone, refusals, toml, verbs};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const PARSER: &str = include_str!("gen/parser.rs.in");
const GENERATED: &str = "crates/fforest-cli/src/verbs/generated";

fn read(root: &Path, path: &str) -> Result<Vec<u8>, String> {
    fs::read(root.join(path)).map_err(|e| format!("{path}: {e}"))
}
fn strings(values: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let values = values
        .into_iter()
        .map(|v| format!("{:?}", v.as_ref()))
        .collect::<Vec<_>>();
    format!("&[{}]", values.join(", "))
}
fn method(verb: &verbs::Verb) -> String {
    verb.name
        .split(' ')
        .skip(1)
        .collect::<Vec<_>>()
        .join("_")
        .replace('-', "_")
}
fn adapter(root: &Path, verb: &verbs::Verb) -> bool {
    let file = root.join(format!(
        "crates/fforest-cli/src/handlers/{}.rs",
        verb.cluster
    ));
    fs::read_to_string(file).is_ok_and(|text| {
        text.lines().any(|line| {
            line.trim_start()
                .starts_with(&format!("pub fn {}(", method(verb)))
        })
    })
}
fn help(verb: &verbs::Verb, flags: &[String], switches: &[String]) -> Result<String, String> {
    let mut lines = vec![
        format!("fforest {}", verb.name),
        format!(
            "{} | {} | worlds: {}",
            verb.kind,
            verb.milestone,
            verb.worlds
                .iter()
                .map(|w| w.name())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        format!(
            "{} | timeout: {} s",
            verb.latency_class, verb.default_timeout_s
        ),
        format!(
            "Input: {} | Output: {}",
            verb.input_schema, verb.output_schema
        ),
        String::new(),
        String::from("Arguments:"),
    ];
    for arg in &verb.args {
        lines.push(format!(
            "  {}{}",
            arg.name,
            if arg.grant_flag { " (grant)" } else { "" }
        ));
    }
    let mut implicit = flags
        .iter()
        .chain(switches)
        .filter(|flag| !verb.args.iter().any(|a| &a.name == *flag))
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
    for example in &verb.examples {
        lines.push(format!("  {example}"));
    }
    for mistake in &verb.mistakes {
        lines.push(format!("Avoid: {mistake}"));
    }
    for caveat in &verb.caveats {
        lines.push(format!("Scope: {caveat}"));
    }
    for dont in &verb.dont {
        lines.push(format!("Do not: {dont}"));
    }
    for dangerous in &verb.dangerous {
        lines.push(format!(
            "Dangerous: {} | Safe: {}",
            dangerous.cmd, dangerous.safe
        ));
    }
    lines.push(format!(
        "Refusals: {} | exits: {:?}",
        verb.refusals.join(", "),
        verb.exits
    ));
    lines.push("AGENT/AUTOMATION: --json or --ndjson emits canonical P-8 payloads.".into());
    lines.push("Exits: 0 success, 2 usage, 3 evidence, 4 partial, 5 unavailable, 6 stale, 7 authority, 8 integrity, 9 unknown effect.".into());
    if lines.len() > 79 {
        return Err(format!("{} help exceeds 79 lines", verb.name));
    }
    Ok(lines.join("\n") + "\n")
}

pub fn render(root: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let registry = verbs::parse(verbs::REGISTRY, &read(root, verbs::REGISTRY)?)
        .map_err(|e| format!("invalid verb registry: {e:?}"))?;
    let refusal_doc = toml::parse(refusals::REGISTRY, &read(root, refusals::REGISTRY)?)
        .map_err(|e| e.to_string())?;
    let catalogue =
        refusals::decode(&refusal_doc).map_err(|e| format!("invalid refusals: {e:?}"))?;
    let codes = catalogue
        .refusals
        .iter()
        .map(|r| r.code)
        .collect::<BTreeSet<_>>();
    let findings = verbs::validate(verbs::REGISTRY, &registry, &codes);
    if !findings.is_empty() {
        return Err(format!("invalid verb registry: {findings:?}"));
    }
    let allow = allowlist::parse_allowlist(
        allowlist::ALLOWLIST_TOML,
        &read(root, allowlist::ALLOWLIST_TOML)?,
    )
    .map_err(|e| e.to_string())?;
    let ceiling = allow
        .row(allow.active)
        .ok_or("active allowlist row absent")?
        .verb_milestone_ceiling;
    if allow.active != Milestone::M0 || ceiling != Milestone::M0 {
        return Err("this generator implements only the M0 command surface".into());
    }
    let mut rows = registry.verbs.iter().collect::<Vec<_>>();
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    let mut placement = String::from("# @generated by xtask gen verbs; FMT-VERBPLACE-1.\n");
    let mut table = String::from(
        "// @generated by xtask gen verbs. Do not edit.\nuse super::parser::VerbDef;\npub static VERBS: &[VerbDef] = &[\n",
    );
    let mut locked_above_ceiling: Vec<(&str, &str)> = Vec::new();
    for row in rows {
        let built = row.milestone <= ceiling && adapter(root, row);
        if row.milestone > ceiling {
            locked_above_ceiling.push((row.name.as_str(), row.milestone.name()));
        }
        placement.push_str(&format!(
            "[[verb]]\nname = {:?}\nmilestone = {:?}\nbuilt = {}\n",
            row.name,
            row.milestone.name(),
            if built {
                "[\"dispatch\", \"discovery\", \"robot-docs\"]"
            } else {
                "[\"locked-name\"]"
            }
        ));
        if !built {
            continue;
        }
        validate_supported(row)?;
        let runs_as: &[String] = row.runs_as.as_deref().unwrap_or(&[]);
        if runs_as
            .iter()
            .any(|r| !matches!(r.as_str(), "ledger:operator" | "fforest-mirror"))
        {
            return Err(format!(
                "{} requires a role dispatcher ({runs_as:?}) that is not built yet",
                row.name
            ));
        }
        let mut flags = Vec::new();
        let mut switches: Vec<String> = Vec::new();
        let mut positional_count = 0;
        let mut seen = BTreeSet::new();
        let is_read = matches!(row.kind, verbs::Kind::Read | verbs::Kind::Explain);
        for arg in &row.args {
            if !seen.insert(&arg.name) {
                return Err(format!("{} has duplicate arguments", row.name));
            }
            if [
                "--json",
                "--ndjson",
                "--world",
                "--color",
                "--help",
                "--dry-run",
                "--from-stdin",
                "--limit",
                "--cursor",
            ]
            .contains(&arg.name.as_str())
                || (arg.name == "--view" && !is_read)
            {
                return Err(format!("{} redeclares a derived flag", row.name));
            }
            if arg.name.starts_with('<') {
                positional_count += 1;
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
            flags.push("--view".into());
        }
        if row.pagination_supported {
            flags.push("--limit".into());
            flags.push("--cursor".into());
        }
        if matches!(row.dry_run, verbs::DryRun::Available | verbs::DryRun::Required) {
            switches.push("--dry-run".into());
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
        table.push_str(&format!(
            "    VerbDef {{ name: {:?}, kind: {:?}, aliases: {}, flags: {}, switches: {}, positionals: {}, worlds: {}, runs_as: {}, help: {:?}, handler: crate::handlers::{}::{} }},\n",
            row.name, row.kind.to_string(), strings(&cmd_aliases), strings(&flags), strings(&switches), positional_count,
            strings(row.worlds.iter().map(|w| w.name())), strings(runs_as), help(row, &flags, &switches)?, row.cluster, method(row),
        ));
    }
    table.push_str("];\n");
    table.push_str("pub static LOCKED_ABOVE_CEILING: &[(&str, &str)] = &[\n");
    for (name, milestone) in locked_above_ceiling {
        table.push_str(&format!("    ({name:?}, {milestone:?}),\n"));
    }
    table.push_str("];\n");
    // Every public adapter must resolve to one canonical row, including locked rows.
    let directory = root.join("crates/fforest-cli/src/handlers");
    if directory.is_dir() {
        for entry in fs::read_dir(directory).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().is_none_or(|e| e != "rs")
                || path.file_stem().is_some_and(|s| s == "mod")
            {
                continue;
            }
            let cluster = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or("invalid handler path")?;
            for line in fs::read_to_string(&path)
                .map_err(|e| e.to_string())?
                .lines()
            {
                if let Some(rest) = line.trim_start().strip_prefix("pub fn ") {
                    let name = rest
                        .split('(')
                        .next()
                        .ok_or("invalid adapter declaration")?;
                    if registry
                        .verbs
                        .iter()
                        .filter(|v| v.cluster == cluster && method(v) == name)
                        .count()
                        != 1
                    {
                        return Err(format!(
                            "unregistered or ambiguous adapter {cluster}::{name}"
                        ));
                    }
                }
            }
        }
    }
    let schema_entries = schema_fences::extract_all_schemas(root)?;
    let schema_fences_bytes = schema_fences::render_schema_fences_txt(&schema_entries);
    let claim_ceiling_bytes = claim_ceiling::generate_from_root(root)?;
    Ok(vec![
        (allowlist::PLACEMENT_TOML.into(), placement.into_bytes()),
        (format!("{GENERATED}/mod.rs"), b"// @generated by xtask gen verbs.\n#[rustfmt::skip]\nmod parser;\n#[rustfmt::skip]\nmod table;\n#[rustfmt::skip]\npub use parser::{VerbDef, built_verbs, main, run};\n".to_vec()),
        (format!("{GENERATED}/parser.rs"), PARSER.as_bytes().to_vec()),
        (format!("{GENERATED}/table.rs"), table.into_bytes()),
        (schema_fences::SCHEMA_FENCES_REL.into(), schema_fences_bytes),
        (claim_ceiling::CLAIM_CEILING_REL.into(), claim_ceiling_bytes),
    ])
}

fn validate_supported(row: &verbs::Verb) -> Result<(), String> {
    let is_read = matches!(row.kind, verbs::Kind::Read | verbs::Kind::Explain);
    let confirm_supported = !row.confirm_digest_required
        || (row.kind == verbs::Kind::Commit
            && row
                .args
                .iter()
                .any(|a| a.name == "--confirm" && !a.grant_flag));
    if !matches!(
        row.kind,
        verbs::Kind::Read
            | verbs::Kind::Explain
            | verbs::Kind::Prepare
            | verbs::Kind::Commit
            | verbs::Kind::Admin
    ) || row.latency_class == verbs::Latency::AsyncJob
        || (row.pagination_supported && !is_read)
        || row.batch_stdin_supported
        || !confirm_supported
        || !matches!(
            row.dry_run,
            verbs::DryRun::NotApplicable | verbs::DryRun::Available
        )
        || !row.action_class.is_empty()
    {
        return Err(format!(
            "{} needs a command protocol that is not implemented by this M0 dispatcher",
            row.name
        ));
    }
    Ok(())
}

pub fn claim_ceiling_command(args: &[String], check: bool) -> u8 {
    let mut root = PathBuf::from(".");
    match args {
        [] => {}
        [flag, value] if flag == "--root" => root = value.into(),
        _ => {
            eprintln!("usage: xtask gen claim-ceiling [--root DIR]");
            return 2;
        }
    }
    if check {
        match claim_ceiling::check_fresh(&root) {
            Ok(()) => {
                println!("check-generated: ok: {} fresh", claim_ceiling::CLAIM_CEILING_REL);
                0
            }
            Err((_, msg)) => {
                eprintln!("{msg}");
                8
            }
        }
    } else {
        match claim_ceiling::generate_from_root(&root) {
            Ok(bytes) => {
                let path = root.join(claim_ceiling::CLAIM_CEILING_REL);
                if let Some(parent) = path.parent()
                    && let Err(e) = fs::create_dir_all(parent)
                {
                    eprintln!("FFOREST-REF-528: {e}");
                    return 8;
                }
                if let Err(e) = fs::write(&path, bytes) {
                    eprintln!("FFOREST-REF-528: {e}");
                    return 8;
                }
                println!("gen claim-ceiling: wrote {}", claim_ceiling::CLAIM_CEILING_REL);
                0
            }
            Err(error) => {
                eprintln!("FFOREST-REF-528: {error}");
                8
            }
        }
    }
}

pub fn command(args: &[String], check: bool) -> u8 {
    let mut root = PathBuf::from(".");
    let mut claim_ceiling_only = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!(
                        "usage: xtask gen verbs | check-generated [--root DIR] [--claim-ceiling-only]"
                    );
                    return 2;
                };
                root = PathBuf::from(val);
                i += 2;
            }
            "--claim-ceiling-only" if check => {
                claim_ceiling_only = true;
                i += 1;
            }
            _ => {
                eprintln!(
                    "usage: xtask gen verbs | check-generated [--root DIR] [--claim-ceiling-only]"
                );
                return 2;
            }
        }
    }
    if claim_ceiling_only {
        return claim_ceiling_command(
            &["--root".to_owned(), root.display().to_string()],
            true,
        );
    }
    let result = (|| -> Result<usize, String> {
        let files = render(&root)?;
        for (name, bytes) in &files {
            let path = root.join(name);
            if check {
                if fs::read(&path).ok().as_deref() != Some(bytes.as_slice()) {
                    return Err(format!("{name} differs; run xtask gen verbs"));
                }
            } else {
                fs::create_dir_all(path.parent().ok_or("missing parent")?)
                    .map_err(|e| e.to_string())?;
                fs::write(&path, bytes).map_err(|e| e.to_string())?;
            }
        }
        Ok(files.len())
    })();
    match result {
        Ok(count) => {
            println!(
                "{}: {count} deterministic artifacts",
                if check {
                    "check-generated: ok"
                } else {
                    "gen verbs: wrote"
                }
            );
            0
        }
        Err(error) => {
            eprintln!("FFOREST-REF-528: {error}");
            8
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn committed_surface_matches_registry_and_adapters() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap();
        for (path, expected) in render(root).unwrap() {
            assert_eq!(fs::read(root.join(&path)).unwrap(), expected, "{path}");
        }
    }
    #[test]
    fn generation_has_no_host_path_or_clock_inputs() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap();
        assert_eq!(render(root).unwrap(), render(root).unwrap());
        for (_, bytes) in render(root).unwrap() {
            assert!(
                !String::from_utf8(bytes)
                    .unwrap()
                    .contains(root.to_str().unwrap())
            );
        }
    }
    #[test]
    fn generator_does_not_advertise_unimplemented_protocols() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap();
        let registry =
            verbs::parse(verbs::REGISTRY, &read(root, verbs::REGISTRY).unwrap()).unwrap();
        let base = registry
            .verbs
            .iter()
            .find(|v| v.name == "ledger head")
            .unwrap();
        assert!(validate_supported(base).is_ok());
        for flag in 0..8 {
            let mut row = base.clone();
            match flag {
                0 => row.kind = verbs::Kind::Execute,
                1 => row.kind = verbs::Kind::Plan,
                2 => row.latency_class = verbs::Latency::AsyncJob,
                3 => {
                    row.kind = verbs::Kind::Commit;
                    row.pagination_supported = true;
                }
                4 => row.batch_stdin_supported = true,
                5 => row.confirm_digest_required = true,
                6 => row.dry_run = verbs::DryRun::Required,
                _ => row.action_class = "purchase".into(),
            }
            assert!(validate_supported(&row).is_err(), "flag case {flag}");
        }
        // Read pagination is supported in M0 and emits --limit / --cursor.
        let mut paginated_read = base.clone();
        paginated_read.pagination_supported = true;
        assert!(validate_supported(&paginated_read).is_ok());
        // Commit confirmation digest is supported in M0 only when bound to --confirm (grant_flag=false).
        let mut confirm_commit = base.clone();
        confirm_commit.kind = verbs::Kind::Commit;
        confirm_commit.confirm_digest_required = true;
        assert!(validate_supported(&confirm_commit).is_err());
        confirm_commit.args.push(verbs::Arg {
            name: "--confirm".into(),
            id_kind: None,
            grant_flag: false,
        });
        assert!(validate_supported(&confirm_commit).is_ok());
    }
}
