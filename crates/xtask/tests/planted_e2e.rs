//! BD-020 e2e: the real `xtask planted` over the real tests/planted/.
//!
//! (1) `xtask planted` over every fixture exits 0 and writes target/planted/results.ndjson. (2) The file has one P-8
//! line per fixture directory, every `status` pass or pending, none fail. (3) The pending set is exactly BD-750 (2),
//! BD-117 (1), BD-077 (2). (4) Metamorphic, plant half: every active negative passes, i.e. its owner refused with its
//! code and the run (xtask ci steps 1–2, the owner's extra run, step 3) exited nonzero. (5) Removal half
//! (`clean_run_zero_planted_failures`): the clean-tree control and the xtask-as-Tooling control pass with every step
//! exit 0. (6) With BD-117 closed in a copy of .beads/issues.jsonl, `--only unlisted-exchange-format` exits 8 with
//! that fixture a fail. Then one step per fixture repeats its results line (expected, observed, run exit).
//!
//! Each step prints one `PLANTED-E2E <json>` line; `bash e2e/planted.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/planted.ndjson`. `input_sha256` is the SHA-256 of tests/planted (each file as path,
//! NUL, bytes, NUL, in path order), or for the closed-owner step of the modified tracker export.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::{p8, planted, sha256};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo")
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

struct Log {
    failed: Vec<String>,
}

impl Log {
    fn step(
        &mut self,
        step: &str,
        input: &str,
        expected: &str,
        observed: &str,
        pass: bool,
        exit: Option<i32>,
    ) {
        let exit = exit.map_or_else(|| "null".to_owned(), |x| x.to_string());
        println!(
            "PLANTED-E2E {{\"ts\":{},\"bead\":\"BD-020\",\"step\":{},\"input_sha256\":{},\"expected\":{},\"observed\":{},\"verdict\":{},\"exit_code\":{exit}}}",
            json_str(&timestamp()),
            json_str(step),
            json_str(input),
            json_str(expected),
            json_str(observed),
            json_str(if pass { "pass" } else { "fail" }),
        );
        if !pass {
            self.failed.push(step.to_owned());
        }
    }
}

struct Run {
    exit: i32,
    stderr: String,
}

fn xtask(args: &[String]) -> Run {
    use std::io::BufRead;
    use std::process::Stdio;
    let mut child = Command::new(BIN)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn xtask");
    let mut stderr = String::new();
    if let Some(pipe) = child.stderr.take() {
        let mut reader = std::io::BufReader::new(pipe);
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap_or(0) > 0 {
            if line.starts_with("planted: pass ")
                || line.starts_with("planted: FAIL ")
                || line.starts_with("planted: timing ")
            {
                eprint!("{line}");
            }
            stderr.push_str(&line);
            line.clear();
        }
    }
    let status = child.wait().expect("wait xtask");
    Run {
        exit: status.code().unwrap_or(-1),
        stderr,
    }
}

fn fixture_tree_sha(root: &Path) -> String {
    let base = root.join(planted::DIR);
    let mut bytes = Vec::new();
    for rel in planted::files_under(&base) {
        bytes.extend(rel.as_bytes());
        bytes.push(0);
        bytes.extend(fs::read(base.join(&rel)).expect("fixture file"));
        bytes.push(0);
    }
    sha256::hex(&bytes)
}

struct Line {
    fixture: String,
    owner: String,
    check: String,
    expected: String,
    observed: String,
    exit: Option<i32>,
    status: String,
}

fn lines(path: &Path) -> Vec<Line> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|l| {
            let v = p8::decode(l.as_bytes()).expect("P-8 line");
            let s = |k: &str| {
                v.get(k)
                    .and_then(p8::Value::as_str)
                    .unwrap_or("")
                    .to_owned()
            };
            Line {
                fixture: s("fixture"),
                owner: s("owner_bead"),
                check: s("check"),
                expected: s("expected"),
                observed: s("observed"),
                exit: v.get("exit").and_then(p8::Value::as_int).map(|x| x as i32),
                status: s("status"),
            }
        })
        .collect()
}

fn tail(s: &str) -> String {
    s.lines()
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn planted_e2e() {
    let root = repo();
    let input = fixture_tree_sha(&root);
    let mut log = Log { failed: Vec::new() };
    let dirs: Vec<String> = fs::read_dir(root.join(planted::DIR))
        .expect("tests/planted")
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();

    // The tracker export: .beads/ may not reach a build runner, so e2e/planted.sh also copies it to
    // e2e/logs/tracker/issues.jsonl (as the other e2e scripts do).
    let tracker = [
        root.join(planted::BEADS),
        root.join("e2e/logs/tracker/issues.jsonl"),
    ]
    .into_iter()
    .find(|p| p.is_file())
    .expect("a tracker export (.beads/issues.jsonl or e2e/logs/tracker/issues.jsonl)");

    // (1) The full run.
    let full = xtask(&[
        "planted".into(),
        "--root".into(),
        root.display().to_string(),
        "--beads".into(),
        tracker.display().to_string(),
    ]);
    log.step(
        "full_run",
        &input,
        "xtask planted over every fixture exits 0",
        &format!("exit {}; {}", full.exit, tail(&full.stderr)),
        full.exit == 0,
        Some(full.exit),
    );

    // (2) One line per fixture; status pass or pending.
    let results = lines(&root.join(planted::RESULTS));
    let fails: Vec<&str> = results
        .iter()
        .filter(|l| l.status == "fail")
        .map(|l| l.fixture.as_str())
        .collect();
    let bad_status = results
        .iter()
        .any(|l| !["pass", "pending", "fail"].contains(&l.status.as_str()));
    let mut seen: Vec<&str> = results.iter().map(|l| l.fixture.as_str()).collect();
    seen.sort_unstable();
    let mut want: Vec<&str> = dirs.iter().map(String::as_str).collect();
    want.sort_unstable();
    log.step(
        "results_one_line_per_fixture",
        &input,
        &format!(
            "{} lines, one per fixture directory, status pass|pending, zero fail",
            dirs.len()
        ),
        &format!("{} lines; fail: {fails:?}", results.len()),
        seen == want && fails.is_empty() && !bad_status,
        None,
    );

    // (3) The pending set.
    let pending = |b: &str| {
        results
            .iter()
            .filter(|l| l.status == "pending" && l.owner == b)
            .count()
    };
    let total_pending = results.iter().filter(|l| l.status == "pending").count();
    let counts = (
        pending("BD-750"),
        pending("BD-117"),
        pending("BD-077"),
        total_pending,
    );
    log.step(
        "pending_set",
        &input,
        "pending exactly BD-750 x2, BD-117 x1, BD-077 x2 (5 in all)",
        &format!(
            "BD-750 x{}, BD-117 x{}, BD-077 x{}, {} in all",
            counts.0, counts.1, counts.2, counts.3
        ),
        counts == (2, 1, 2, 5),
        None,
    );

    // (4) Plant half of the metamorphic property: each active negative refused by its owner, run exit nonzero.
    let negatives: Vec<&Line> = results
        .iter()
        .filter(|l| l.status != "pending" && l.check != "ci" && l.fixture != "xtask-tooling-bin")
        .collect();
    let bad: Vec<String> = negatives
        .iter()
        .filter(|l| l.status != "pass" || l.exit.is_none_or(|x| x == 0))
        .map(|l| format!("{} ({}, exit {:?})", l.fixture, l.status, l.exit))
        .collect();
    log.step(
        "every_active_negative_refused_run_nonzero",
        &input,
        "every active negative: pass (owner refusal with its code) and run exit nonzero",
        &format!("{} active negatives; not so: {bad:?}", negatives.len()),
        !negatives.is_empty() && bad.is_empty(),
        None,
    );

    // (5) Removal half: the clean tree (and the Tooling control) exit 0 at every step.
    let control = |id: &str| results.iter().find(|l| l.fixture == id);
    let ok = |id: &str| control(id).is_some_and(|l| l.status == "pass" && l.exit == Some(0));
    log.step(
        "clean_run_zero_planted_failures",
        &input,
        "clean-tree and xtask-tooling-bin pass with every step exit 0",
        &format!(
            "clean-tree {:?}; xtask-tooling-bin {:?}",
            control("clean-tree").map(|l| (&l.status, l.exit)),
            control("xtask-tooling-bin").map(|l| (&l.status, l.exit))
        ),
        ok("clean-tree") && ok("xtask-tooling-bin"),
        None,
    );

    // (6) A pending fixture whose owner is closed fails (exit 8).
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let tmp = std::env::temp_dir().join(format!("ffplanted-e2e-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&tmp).expect("temp");
    let issues = fs::read_to_string(&tracker).expect("issues.jsonl");
    let closed: String = issues
        .lines()
        .map(|l| {
            if l.contains("\"external_ref\":\"BD-117\"") {
                l.replacen("\"status\":\"open\"", "\"status\":\"closed\"", 1)
                    .replacen("\"status\":\"in_progress\"", "\"status\":\"closed\"", 1)
            } else {
                l.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let beads = tmp.join("issues.jsonl");
    fs::write(&beads, &closed).expect("tracker copy");
    let out = tmp.join("results.ndjson");
    let run = xtask(&[
        "planted".into(),
        "--root".into(),
        root.display().to_string(),
        "--only".into(),
        "unlisted-exchange-format".into(),
        "--beads".into(),
        beads.display().to_string(),
        "--out".into(),
        out.display().to_string(),
    ]);
    let got = lines(&out);
    let line_fail =
        got.len() == 1 && got[0].status == "fail" && got[0].observed.contains("BD-117 is closed");
    log.step(
        "closed_bd117_fails_exit_8",
        &sha256::hex(closed.as_bytes()),
        "exit 8; unlisted-exchange-format is a fail (BD-117 closed, fixture still pending)",
        &format!(
            "exit {}; {:?}",
            run.exit,
            got.iter()
                .map(|l| (&l.fixture, &l.status, &l.observed))
                .collect::<Vec<_>>()
        ),
        run.exit == 8 && line_fail,
        Some(run.exit),
    );

    // One step per fixture, repeating its results line.
    for l in &results {
        log.step(
            &format!("fixture:{}", l.fixture),
            &input,
            &l.expected,
            &format!("{}: {}", l.status, l.observed),
            l.status == "pass" || l.status == "pending",
            l.exit,
        );
    }
    assert!(log.failed.is_empty(), "failed steps: {:?}", log.failed);
    let _ = fs::remove_dir_all(&tmp);
}
