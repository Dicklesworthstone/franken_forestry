//! BD-014 e2e: the real `xtask check-deny` on the real main tree (exit 0, zero skips), then on the fixture set
//! `crates/xtask/tests/fixtures/deny/clean/` (one duplicate pair skipped with proved forcing paths, one rider crate with its
//! archive row; exit 0) and on copies of it with one planted defect each: an unskipped duplicate, a surplus skip, an
//! unproved skip, a rider crate without its `[[archive_licence]]` row, and a row with the wrong archive SHA-256 (each
//! FFOREST-REF-518, exit 8). The last step re-runs the clean set with a failing `cargo-deny` first on PATH and checks
//! the verdict is unchanged and the shim never ran. Variants are written under `target/e2e/check_deny/`.
//!
//! Each step prints one `DENY-E2E <json>` line; `bash e2e/check_deny.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/check_deny.ndjson`. `input_sha256` is the SHA-256 of the Cargo.lock under test, or of
//! the rider archive for the two archive-row steps.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::sha256;

const BIN: &str = env!("CARGO_BIN_EXE_xtask");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixtures() -> PathBuf {
    repo().join("crates/xtask/tests/fixtures/deny")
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

fn read(p: &Path) -> String {
    fs::read_to_string(p)
        .map_err(|e| format!("{}: {e}", p.display()))
        .expect("fixture readable")
}

/// A copy of the clean set under `target/e2e/check_deny/<step>/`, with `edit(file, text)` applied to each file.
fn variant(step: &str, edit: &dyn Fn(&str, String) -> String) -> PathBuf {
    let dir = repo().join("target/e2e/check_deny").join(step);
    fs::create_dir_all(&dir).expect("variant dir");
    for f in [
        "Cargo.lock",
        "deny.toml",
        "franken-stack.lock",
        "metadata.json",
    ] {
        let text = edit(f, read(&fixtures().join("clean").join(f)));
        fs::write(dir.join(f), text).expect("write variant");
    }
    dir
}

fn replace_once(text: String, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "`{from}` occurs once");
    text.replace(from, to)
}

struct Step {
    name: &'static str,
    /// The fixture directory (None: the real tree via --root).
    dir: Option<PathBuf>,
    path_prefix: Option<PathBuf>,
    exit: i32,
    stdout: Vec<String>,
    stderr: Vec<&'static str>,
    input: PathBuf,
}

#[test]
fn check_deny_e2e() {
    let rider_crate = fixtures().join("crates/rider-fixture-0.1.0.crate");
    let rider_sha = sha256::hex(&fs::read(&rider_crate).expect("rider crate"));
    let same = |_: &str, t: String| t;
    let skip = "[[bans.skip]]\nids = [\"foo@1.2.0\", \"foo@2.0.1\"]\npaths = [\n    \"app@0.1.0 -> foo@1.2.0\",\n    \
                \"app@0.1.0 -> bar@0.3.0 -> foo@2.0.1\",\n]\nretire = \"remove when bar 0.4 moves to foo 1\"\n";
    let only = |file: &'static str, from: String, to: String| {
        move |f: &str, t: String| {
            if f == file {
                replace_once(t, &from, &to)
            } else {
                t
            }
        }
    };
    let clean = variant("clean", &same);
    let shim = repo().join("target/e2e/check_deny/shim");
    fs::create_dir_all(&shim).expect("shim dir");
    let marker = shim.join("invoked.log");
    let script = format!(
        "#!/bin/sh\necho \"cargo-deny $*\" >> '{}'\nexit 1\n",
        marker.display()
    );
    fs::write(shim.join("cargo-deny"), script).expect("shim");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(shim.join("cargo-deny"), fs::Permissions::from_mode(0o755))
            .expect("chmod");
    }
    let marker_len = || fs::metadata(&marker).map(|m| m.len()).unwrap_or(0);
    let before = marker_len();
    let steps = [
        Step {
            name: "real_tree",
            dir: None,
            path_prefix: None,
            exit: 0,
            stdout: vec![],
            stderr: vec![],
            input: repo().join("Cargo.lock"),
        },
        Step {
            name: "clean",
            dir: Some(clean.clone()),
            path_prefix: None,
            exit: 0,
            stdout: vec![
                "duplicate foo: foo@1.2.0, foo@2.0.1".to_owned(),
                format!("rider rider-fixture@0.1.0 {rider_sha} LICENSE"),
            ],
            stderr: vec![],
            input: clean.join("Cargo.lock"),
        },
        Step {
            name: "unskipped_duplicate",
            dir: Some(variant("unskipped_duplicate", &only("deny.toml", skip.to_owned(), String::new()))),
            path_prefix: None,
            exit: 8,
            stdout: vec![],
            stderr: vec!["FFOREST-REF-518 DependencyRowIncomplete: unskipped duplicate `foo`: foo@1.2.0, foo@2.0.1"],
            input: clean.join("Cargo.lock"),
        },
        Step {
            name: "surplus_skip",
            dir: Some(variant(
                "surplus_skip",
                &only(
                    "deny.toml",
                    "[licenses]".to_owned(),
                    "[[bans.skip]]\nids = [\"bar@0.2.0\", \"bar@0.3.0\"]\npaths = [\"app@0.1.0 -> bar@0.2.0\", \
                     \"app@0.1.0 -> bar@0.3.0\"]\nretire = \"stale\"\n\n[licenses]"
                        .to_owned(),
                ),
            )),
            path_prefix: None,
            exit: 8,
            stdout: vec![],
            stderr: vec!["FFOREST-REF-518 DependencyRowIncomplete: surplus skip for `bar`"],
            input: clean.join("Cargo.lock"),
        },
        Step {
            name: "unproved_skip",
            dir: Some(variant(
                "unproved_skip",
                &only("deny.toml", "app@0.1.0 -> bar@0.3.0 -> foo@2.0.1".to_owned(), "app@0.1.0 -> foo@2.0.1".to_owned()),
            )),
            path_prefix: None,
            exit: 8,
            stdout: vec![],
            stderr: vec!["FFOREST-REF-518 DependencyRowIncomplete: unproved skip for `foo`"],
            input: clean.join("Cargo.lock"),
        },
        Step {
            name: "rider_without_row",
            dir: Some(variant("rider_without_row", &|f, t| if f == "franken-stack.lock" { String::new() } else { t })),
            path_prefix: None,
            exit: 8,
            stdout: vec![],
            stderr: vec!["rider crate `rider-fixture@0.1.0` (LICENSE) has no [[archive_licence]] row"],
            input: rider_crate.clone(),
        },
        Step {
            name: "mismatched_archive_row",
            dir: Some(variant("mismatched_archive_row", &only("franken-stack.lock", rider_sha.clone(), "ab".repeat(32)))),
            path_prefix: None,
            exit: 8,
            stdout: vec![],
            stderr: vec!["does not match its archive's SHA-256"],
            input: rider_crate.clone(),
        },
        Step {
            name: "cargo_deny_never_invoked",
            dir: Some(clean.clone()),
            path_prefix: Some(shim.clone()),
            exit: 0,
            stdout: vec!["duplicate foo: foo@1.2.0, foo@2.0.1".to_owned()],
            stderr: vec![],
            input: clean.join("Cargo.lock"),
        },
    ];
    let mut failed = Vec::new();
    for s in &steps {
        let mut cmd = Command::new(BIN);
        cmd.arg("check-deny");
        match &s.dir {
            None => {
                cmd.arg("--root").arg(repo());
            }
            Some(d) => {
                for (flag, file) in [
                    ("--lock", "Cargo.lock"),
                    ("--deny", "deny.toml"),
                    ("--stack", "franken-stack.lock"),
                    ("--metadata", "metadata.json"),
                ] {
                    cmd.arg(flag).arg(d.join(file));
                }
                cmd.arg("--crate-dir").arg(fixtures().join("crates"));
            }
        }
        if let Some(prefix) = &s.path_prefix {
            let path = std::env::var_os("PATH").unwrap_or_default();
            let mut dirs = vec![prefix.clone()];
            dirs.extend(std::env::split_paths(&path));
            cmd.env("PATH", std::env::join_paths(dirs).expect("PATH"));
        }
        let out = cmd.output().expect("run xtask");
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let summary = stdout
            .lines()
            .find(|l| l.starts_with("check-deny: "))
            .unwrap_or("")
            .to_owned();
        let word = if s.exit == 0 {
            "check-deny: ok: "
        } else {
            "refusals: "
        };
        let mut pass = code == s.exit
            && summary.contains(word)
            && summary.ends_with("cargo-deny not run")
            && s.stdout.iter().all(|x| stdout.lines().any(|l| l == x))
            && s.stderr.iter().all(|x| {
                stderr
                    .lines()
                    .any(|l| l.starts_with("check-deny: ") && l.contains(x))
            });
        if s.name == "real_tree" {
            pass &= summary
                .contains("9 duplicated crate names, 9 skips (9 proved), 1 rider crates")
                && stdout.lines().any(|l| l.starts_with("rider asupersync@0.7.0 "));
        }
        if s.name == "cargo_deny_never_invoked" {
            pass &= marker_len() == before;
        }
        let expected = format!(
            "exit {}, stdout `{}`, stderr `{}`{}",
            s.exit,
            s.stdout.join("`, `"),
            s.stderr.join("`, `"),
            if s.path_prefix.is_some() {
                ", the cargo-deny shim never runs"
            } else {
                ""
            }
        );
        let observed = format!(
            "{summary}; {}",
            stderr
                .lines()
                .filter(|l| l.starts_with("check-deny: "))
                .take(2)
                .collect::<Vec<_>>()
                .join(" | ")
        );
        let verdict = if pass { "pass" } else { "fail" };
        println!(
            "DENY-E2E {{\"ts\":{},\"bead\":\"BD-014\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{verdict}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(s.name),
            sha256::hex(&fs::read(&s.input).unwrap_or_default()),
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
    let _ = fs::remove_dir_all(repo().join("target/e2e/check_deny"));
}
