//! `xtask check-dry-run` (§29.7, `INV-SURF-6`, `BD-306`, `B3D-WP-09-62`, Layer T).
//!
//! Loads `registries/verbs.toml` via `crate::verbs::decode` and fails with `FFOREST-REF-218`
//! (exit 8) naming the violating row on any `INV-SURF-6` / `B3D-WP-09-62` violation:
//! - Every `kind = "prepare"` row MUST have `dry_run` in `{"required", "available"}` (never `"n/a"`).
//! - No row may list `--dry-run` as a `[[verb.arg]]` (it is derived from `dry_run` by `xtask gen verbs`).
//! - When checking a repository root (not `--skip-generated`), the generated `table.rs` must
//!   expose `"--dry-run"` in `switches` for every built `prepare` row.
//! - Every `kind = "execute"` row MUST have `confirm_digest_required = true` AND a `[[verb.arg]]`
//!   row `name = "--confirm"` with `grant_flag = false`.
//! - `kind = "commit"` rows may keep `confirm_digest_required = false`.
//! - Outputs one NDJSON line per violation on stdout before returning exit 8.

use crate::toml;
use crate::verbs::{self, DryRun, Kind, VerbRegistry};
use std::fs;
use std::path::PathBuf;

/// One `INV-SURF-6` violation emitted by `xtask check-dry-run`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DryRunViolation {
    pub row: String,
    pub rule: &'static str,
    pub observed: String,
}

impl DryRunViolation {
    /// Format as one NDJSON line (`{"row":"...","rule":"...","observed":"..."}`).
    pub fn to_ndjson(&self) -> String {
        format!(
            "{{\"row\":\"{}\",\"rule\":\"{}\",\"observed\":\"{}\"}}",
            json_escape(&self.row),
            self.rule,
            json_escape(&self.observed),
        )
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

/// Check a parsed [`VerbRegistry`] against all `BD-306` / `B3D-WP-09-62` rules.
pub fn check_registry(
    reg: &VerbRegistry,
    generated_table_src: Option<&str>,
) -> Vec<DryRunViolation> {
    let mut violations = Vec::new();

    for verb in &reg.verbs {
        // 1. Derived `--dry-run` rule: never listed as a [[verb.arg]] row (B3D-WP-09-62, -25).
        if verb.args.iter().any(|a| a.name == "--dry-run") {
            violations.push(DryRunViolation {
                row: verb.name.clone(),
                rule: "dry_run_listed_as_arg",
                observed: "[[verb.arg]] name = \"--dry-run\" (must be derived from dry_run)"
                    .to_owned(),
            });
        }

        // 2. Prepare rule: dry_run must be `required` or `available` (never `n/a`).
        if verb.kind == Kind::Prepare {
            if verb.dry_run == DryRun::NotApplicable {
                violations.push(DryRunViolation {
                    row: verb.name.clone(),
                    rule: "prepare_dry_run",
                    observed: "dry_run = \"n/a\"".to_owned(),
                });
            } else if let Some(table_src) = generated_table_src {
                // Verify generated table.rs exposes `--dry-run` for this built prepare row.
                let needle = format!("VerbDef {{ name: \"{}\"", verb.name);
                if let Some(line) = table_src.lines().find(|l| l.contains(&needle))
                    && !line.contains("\"--dry-run\"")
                {
                    violations.push(DryRunViolation {
                        row: verb.name.clone(),
                        rule: "prepare_dry_run",
                        observed: "generated table.rs omits --dry-run switch".to_owned(),
                    });
                }
            }
        }

        // 3. Execute rule (B3D-WP-09-62): confirm_digest_required = true AND
        //    [[verb.arg]] name = "--confirm" with grant_flag = false.
        if verb.kind == Kind::Execute {
            if !verb.confirm_digest_required {
                violations.push(DryRunViolation {
                    row: verb.name.clone(),
                    rule: "execute_confirm",
                    observed: "confirm_digest_required = false".to_owned(),
                });
            }
            match verb.args.iter().find(|a| a.name == "--confirm") {
                None => violations.push(DryRunViolation {
                    row: verb.name.clone(),
                    rule: "execute_confirm",
                    observed: "missing [[verb.arg]] name = \"--confirm\"".to_owned(),
                }),
                Some(arg) if arg.grant_flag => violations.push(DryRunViolation {
                    row: verb.name.clone(),
                    rule: "execute_confirm",
                    observed: "[[verb.arg]] --confirm has grant_flag = true".to_owned(),
                }),
                Some(_) => {}
            }
        }
    }

    violations
}

/// Parse raw `verbs.toml` bytes via `crate::verbs::decode` and run [`check_registry`].
pub fn check_bytes(
    file: &str,
    bytes: &[u8],
    generated_table_src: Option<&str>,
) -> Result<Vec<DryRunViolation>, Vec<String>> {
    let doc = toml::parse(file, bytes)
        .map_err(|e| vec![format!("FFOREST-REF-527: {e}")])?;
    let reg = verbs::decode(file, &doc).map_err(|findings| {
        findings
            .into_iter()
            .map(|f| format!("FFOREST-REF-218 {}: {}", f.at, f.message))
            .collect::<Vec<_>>()
    })?;
    Ok(check_registry(&reg, generated_table_src))
}

const USAGE: &str =
    "usage: xtask check-dry-run [--root <dir>] [--registry <path>] [--skip-generated]\n";

/// CLI entrypoint for `xtask check-dry-run` (0 clean, 8 on FFOREST-REF-218 / 527, 2 on usage).
pub fn check_command(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let mut registry: Option<PathBuf> = None;
    let mut skip_generated = false;
    let mut i = 0;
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
            "--registry" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprint!("{USAGE}");
                    return 2;
                };
                registry = Some(PathBuf::from(v));
                skip_generated = true;
            }
            "--skip-generated" => {
                skip_generated = true;
            }
            "-h" | "--help" => {
                print!("{USAGE}");
                return 0;
            }
            other => {
                eprintln!("check-dry-run: unknown argument `{other}`");
                eprint!("{USAGE}");
                return 2;
            }
        }
        i += 1;
    }

    let reg_path = registry.unwrap_or_else(|| root.join(verbs::REGISTRY));
    let bytes = match fs::read(&reg_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("check-dry-run: `{}`: {e}", reg_path.display());
            return 8;
        }
    };

    let generated = if skip_generated {
        None
    } else {
        let p = root.join("crates/fforest-cli/src/verbs/generated/table.rs");
        fs::read_to_string(&p).ok()
    };

    let file_label = reg_path.display().to_string();
    match check_bytes(&file_label, &bytes, generated.as_deref()) {
        Ok(violations) if violations.is_empty() => 0,
        Ok(violations) => {
            for v in &violations {
                println!("{}", v.to_ndjson());
            }
            eprintln!(
                "FFOREST-REF-218: check-dry-run found {} INV-SURF-6 violation(s)",
                violations.len()
            );
            8
        }
        Err(errs) => {
            for e in errs {
                eprintln!("{e}");
            }
            8
        }
    }
}

/// The repo root, for tests. Only tests may bake in the checkout path: in the shipped binary it would make the
/// canonical build's bytes depend on where the tree sits (BD-021).
#[cfg(test)]
pub fn repo_root_from_manifest() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn row_toml(
        name: &str,
        kind: &str,
        dry_run: &str,
        confirm_digest_required: bool,
        extra_args: &str,
    ) -> Vec<u8> {
        format!(
            r#"[[verb]]
name = "{name}"
aliases = []
cluster = "effect"
milestone = "M1"
kind = "{kind}"
action_class = "R2Rotation"
worlds = ["sim"]
caveats = []
input_schema = "test.in.v1"
output_schema = "test.out.v1"
latency_class = "bounded_sync"
default_timeout_s = 30
pagination_supported = false
batch_stdin_supported = false
refusals = ["FFOREST-REF-110"]
exits = [0, 2, 6, 8]
idempotency = "principal+intent"
dry_run = "{dry_run}"
confirm_digest_required = {confirm_digest_required}
examples = ["fforest {name}"]
mistakes = []
dont = []
next_action = ""
[verb.mcp]
profile = "ops"
cluster = "effect.ops"
{extra_args}
"#
        )
        .into_bytes()
    }

    #[test]
    fn prepare_without_dry_run_fails() {
        let bytes = row_toml("effect prepare", "prepare", "n/a", false, "");
        let violations = check_bytes("fixture.toml", &bytes, None).expect("decode");
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].row, "effect prepare");
        assert_eq!(violations[0].rule, "prepare_dry_run");
        assert!(violations[0].to_ndjson().contains("\"prepare_dry_run\""));
    }

    #[test]
    fn dry_run_listed_as_arg_fails() {
        let bytes = row_toml(
            "effect prepare",
            "prepare",
            "available",
            false,
            "[[verb.arg]]\nname = \"--dry-run\"\ngrant_flag = false\n",
        );
        let violations = check_bytes("fixture.toml", &bytes, None).expect("decode");
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "dry_run_listed_as_arg");
    }

    #[test]
    fn prepare_with_available_passes() {
        let bytes = row_toml("effect prepare", "prepare", "available", false, "");
        let violations = check_bytes("fixture.toml", &bytes, None).expect("decode");
        assert!(violations.is_empty());
    }

    #[test]
    fn prepare_with_required_passes() {
        let bytes = row_toml("effect prepare", "prepare", "required", false, "");
        let violations = check_bytes("fixture.toml", &bytes, None).expect("decode");
        assert!(violations.is_empty());
    }

    #[test]
    fn execute_without_confirm_fails() {
        let bytes = row_toml(
            "effect execute",
            "execute",
            "n/a",
            false,
            "[[verb.arg]]\nname = \"--confirm\"\ngrant_flag = false\n",
        );
        let violations = check_bytes("fixture.toml", &bytes, None).expect("decode");
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].row, "effect execute");
        assert_eq!(violations[0].rule, "execute_confirm");
    }

    #[test]
    fn execute_confirm_arg_missing_fails() {
        // Missing --confirm arg
        let b1 = row_toml("effect execute", "execute", "n/a", true, "");
        let v1 = check_bytes("fixture.toml", &b1, None).expect("decode");
        assert_eq!(v1.len(), 1);
        assert_eq!(v1[0].rule, "execute_confirm");

        // --confirm with grant_flag = true also fails
        let b2 = row_toml(
            "effect execute",
            "execute",
            "n/a",
            true,
            "[[verb.arg]]\nname = \"--confirm\"\ngrant_flag = true\n",
        );
        let v2 = check_bytes("fixture.toml", &b2, None).expect("decode");
        assert_eq!(v2.len(), 1);
        assert_eq!(v2[0].rule, "execute_confirm");

        // Valid execute row passes
        let b3 = row_toml(
            "effect execute",
            "execute",
            "n/a",
            true,
            "[[verb.arg]]\nname = \"--confirm\"\ngrant_flag = false\n",
        );
        let v3 = check_bytes("fixture.toml", &b3, None).expect("decode");
        assert!(v3.is_empty());
    }

    #[test]
    fn commit_without_confirm_passes() {
        let bytes = row_toml("forecast register", "commit", "available", false, "");
        let violations = check_bytes("fixture.toml", &bytes, None).expect("decode");
        assert!(violations.is_empty());
    }

    #[test]
    fn clean_registry_passes() {
        let root = repo_root_from_manifest();
        let rc = check_command(&["--root".to_owned(), root.display().to_string()]);
        assert_eq!(rc, 0, "committed registries/verbs.toml must pass check-dry-run");
    }
}
