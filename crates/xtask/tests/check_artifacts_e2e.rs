//! BD-626 e2e: the real `xtask check-artifacts` on the real tracker export with the WP-00 labels and xtask's own check
//! table (exit 0, the edge counts, the implementation edges and the undeclared open beads printed), then on three
//! fixtures from `crates/xtask/tests/fixtures/artifacts/`, each checked against the fixture catalogue `catalogue/`: the review
//! A01 shape `gate_recorder_consumes_downstream_codec` (exit 8 naming consumer, artifact and producer), the standalone
//! WP-00 export and its WP-02 intake `standalone_export_and_intake` (exit 0, the implementation edge and a sequencing
//! edge listed), and `closed_undeclared` (exit 8 for the closed bead; the open one listed). Each step prints one
//! `ARTIFACTS-E2E <json>` line; `bash e2e/check_artifacts.sh` stages the tracker export (rch does not sync `.beads/`)
//! and collects the lines into `${E2E_LOG_DIR:-target/e2e}/check_artifacts.ndjson`.
//!
//! `input_sha256` is the SHA-256 over the step's tracker export and check table (the built-in table as its Debug
//! text), each as path, NUL, bytes, NUL.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::{artifacts, ci, sha256};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const FIXTURES: &str = "crates/xtask/tests/fixtures/artifacts";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// UTC `YYYY-MM-DDTHH:MM:SSZ` from the system clock (civil-from-days, std only).
fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after 1970")
        .as_secs() as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn digest(parts: &[(String, Vec<u8>)]) -> String {
    let mut bytes = Vec::new();
    for (path, body) in parts {
        bytes.extend(path.as_bytes());
        bytes.push(0);
        bytes.extend(body);
        bytes.push(0);
    }
    sha256::hex(&bytes)
}

struct Step {
    name: &'static str,
    /// The catalogue root, the tracker export and the check table (None: xtask's own).
    root: PathBuf,
    issues: PathBuf,
    checks: Option<PathBuf>,
    exit: i32,
    /// Lines that must appear on stdout (exact) or stderr (`check-artifacts: ` + a line containing the text).
    stdout: &'static [&'static str],
    stderr: &'static [&'static str],
}

fn fixture(
    name: &'static str,
    exit: i32,
    stdout: &'static [&'static str],
    stderr: &'static [&'static str],
) -> Step {
    let dir = repo().join(FIXTURES).join(name);
    Step {
        name,
        root: repo().join(FIXTURES).join("catalogue"),
        issues: dir.join("issues.jsonl"),
        checks: Some(dir.join("checks.toml")),
        exit,
        stdout,
        stderr,
    }
}

#[test]
fn check_artifacts_e2e() {
    let steps = [
        Step {
            name: "real_tree",
            root: repo(),
            issues: artifacts::tracker_export(&repo()),
            checks: None,
            exit: 0,
            stdout: &[
                "impl BD-007 -> BD-009 FMT-GATEREC-1",
                "impl BD-004 -> BD-002 FMT-ALLOW-1",
            ],
            stderr: &[],
        },
        fixture(
            "gate_recorder_consumes_downstream_codec",
            8,
            &[],
            &[
                "BD-007 (ff-bd-007) consumes `FMT-P8-CODEC`, but no producer of it is among its `blocks` ancestors (producers: BD-058 (ff-bd-058))",
            ],
        ),
        fixture(
            "standalone_export_and_intake",
            0,
            &[
                "impl BD-007 -> BD-540 FMT-GATEREC-1",
                "sequencing BD-062 -> BD-059",
            ],
            &[],
        ),
        fixture(
            "closed_undeclared",
            8,
            &["undeclared open (1): BD-002"],
            &["closed bead BD-001 (ff-bd-001) has no declaration"],
        ),
    ];
    let mut failed = Vec::new();
    for s in &steps {
        let mut cmd = Command::new(BIN);
        cmd.args(["check-artifacts", "--root"])
            .arg(&s.root)
            .arg("--issues")
            .arg(&s.issues);
        if let Some(c) = &s.checks {
            cmd.arg("--checks").arg(c);
        }
        let out = cmd.output().expect("run xtask");
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let summary = stdout
            .lines()
            .find(|l| l.starts_with("check-artifacts: "))
            .unwrap_or("")
            .to_owned();
        let undeclared = stdout
            .lines()
            .find(|l| l.starts_with("undeclared open ("))
            .unwrap_or("");
        let out_ok = s.stdout.iter().all(|x| stdout.lines().any(|l| l == *x));
        let err_ok = s.stderr.iter().all(|x| {
            stderr
                .lines()
                .any(|l| l.starts_with("check-artifacts: ") && l.contains(x))
        });
        let shape_ok = summary.contains("blocks edges: technical ") && !undeclared.is_empty();
        let ok_word = if s.exit == 0 {
            "check-artifacts: ok: "
        } else {
            "failures: "
        };
        let pass = code == s.exit && out_ok && err_ok && shape_ok && summary.contains(ok_word);
        let expected = format!(
            "exit {}, summary with edge counts and the undeclared list, stdout `{}`, stderr `{}`",
            s.exit,
            s.stdout.join("`, `"),
            s.stderr.join("`, `")
        );
        let observed = format!(
            "{summary}; {}",
            stderr
                .lines()
                .filter(|l| l.starts_with("check-artifacts: "))
                .take(2)
                .collect::<Vec<_>>()
                .join(" | ")
        );
        let rel = |p: &Path| {
            p.strip_prefix(repo())
                .map_or_else(|_| p.display().to_string(), |r| r.display().to_string())
        };
        let mut inputs = vec![(rel(&s.issues), fs::read(&s.issues).unwrap_or_default())];
        inputs.push(match &s.checks {
            Some(c) => (rel(c), fs::read(c).unwrap_or_default()),
            None => (
                "xtask::ci::CHECKS".to_owned(),
                format!("{:?}", ci::CHECKS).into_bytes(),
            ),
        });
        let verdict = if pass { "pass" } else { "fail" };
        println!(
            "ARTIFACTS-E2E {{\"ts\":{},\"bead\":\"BD-626\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{verdict}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(s.name),
            digest(&inputs),
            json_str(&expected),
            json_str(&observed),
        );
        if !pass {
            failed.push(format!(
                "{}: exit {code}\nstdout:\n{stdout}\nstderr:\n{stderr}",
                s.name
            ));
        }
    }
    assert!(failed.is_empty(), "failed steps:\n{}", failed.join("\n"));
}
