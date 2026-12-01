//! BD-627 e2e: the real `xtask schedule` in scratch repositories (a git repo whose root commit fixes day 0, a
//! fixture `registries/schedule.toml` with every key set, and a tracker export).
//!
//! (1) On a synthetic tracker the report has the seed and schedule.toml SHA-256 line, P10/P50/P90 for each present
//! milestone closer, the bottleneck shares, the unestimated lists and the forecast statement, every line saying
//! "forecast" (exit 0). (2) A re-run gives identical bytes. (3) `--json` is canonical P-8 with the same seed and
//! milestones. (4) A synthetic partner row, unratified and 151.5 days past `requested` with lead_time_days [30, 120],
//! is listed late and moves its dependent's P90 later. (5) Without `seed`: exit 8 naming `seed`. (6) `rework_q =
//! "2/4"`: FFOREST-REF-218, exit 8. (7) The committed `registries/schedule.toml` (owner keys unset): exit 8 naming the
//! five owner-set keys. (8) The real tracker export with the fixture constants: exit 0, the unestimated list printed.
//!
//! Each step prints one `SCHEDULE-E2E <json>` line; `bash e2e/schedule.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/schedule.ndjson`. `input_sha256` is the SHA-256 of the tracker the step reads (the
//! synthetic fixture, or the real export in step 8).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::{artifacts, p8, pins, schedule, sha256};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// UTC `YYYY-MM-DDTHH:MM:SSZ` from the system clock.
fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after 1970")
        .as_secs() as i64;
    let rem = secs.rem_euclid(86_400);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        schedule::civil(secs.div_euclid(86_400)),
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
            "SCHEDULE-E2E {{\"ts\":{},\"bead\":\"BD-627\",\"step\":{},\"input_sha256\":{},\"expected\":{},\"observed\":{},\"verdict\":{},\"exit_code\":{exit}}}",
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
    stdout: String,
    stderr: String,
}

fn xtask(root: &Path, extra: &[&str]) -> Run {
    let out = Command::new(BIN)
        .arg("schedule")
        .arg("--root")
        .arg(root)
        .args(extra)
        .output()
        .expect("xtask");
    Run {
        exit: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

const CONSTANTS: &str = "seed = 20261130\nruns = 10000\nrework_q = \"1/5\"\ndefault_p50 = 3\ndefault_p90 = 9\n\n\
[caps]\nagent = 4\nowner = 1\nspecialist = 1\n";

/// One tracker line: plan id, status, labels, blockers (plan id, kind), created and closed timestamps.
fn bead(
    plan: &str,
    status: &str,
    labels: &[&str],
    deps: &[(&str, Option<&str>)],
    created: &str,
    closed: Option<&str>,
) -> String {
    let id = format!("ff-{}", plan.to_ascii_lowercase());
    let deps: Vec<p8::Value> = deps
        .iter()
        .map(|(on, kind)| {
            let mut pairs = vec![
                ("issue_id", p8::Value::str(id.as_str())),
                (
                    "depends_on_id",
                    p8::Value::str(format!("ff-{}", on.to_ascii_lowercase())),
                ),
                ("type", p8::Value::str("blocks")),
            ];
            if let Some(k) = kind {
                pairs.push(("metadata", p8::Value::str(format!("{{\"kind\":\"{k}\"}}"))));
            }
            p8::Value::object(pairs)
        })
        .collect();
    let v = p8::Value::object([
        ("id", p8::Value::str(id.as_str())),
        ("external_ref", p8::Value::str(plan)),
        ("status", p8::Value::str(status)),
        ("issue_type", p8::Value::str("task")),
        (
            "labels",
            p8::Value::Array(labels.iter().map(|l| p8::Value::str(*l)).collect()),
        ),
        ("dependencies", p8::Value::Array(deps)),
        ("created_at", p8::Value::str(created)),
        ("updated_at", p8::Value::str(closed.unwrap_or(created))),
        ("closed_at", closed.map_or(p8::Value::Null, p8::Value::str)),
    ]);
    String::from_utf8(p8::encode(&v).expect("encode")).expect("utf8") + "\n"
}

/// The synthetic tracker: a closed bead, an owner queue, a specialist, a technical rework edge, an unestimated bead
/// and an unkinded edge, and chains to the M0 and M1 closers.
fn synthetic() -> String {
    let t0 = "2026-12-01T00:00:00Z";
    [
        bead(
            "BD-100",
            "closed",
            &["p50:2", "p90:4"],
            &[],
            t0,
            Some("2026-12-02T12:00:00Z"),
        ),
        bead(
            "BD-101",
            "open",
            &["p50:2", "p90:6", "res:owner"],
            &[("BD-100", Some("technical"))],
            t0,
            None,
        ),
        bead(
            "BD-102",
            "open",
            &["p50:1", "p90:3", "res:owner"],
            &[],
            t0,
            None,
        ),
        bead(
            "BD-103",
            "open",
            &["p50:5", "p90:15", "res:specialist"],
            &[("BD-100", Some("epistemic"))],
            t0,
            None,
        ),
        bead("BD-104", "open", &[], &[("BD-101", None)], t0, None),
        bead(
            "BD-330",
            "open",
            &["p50:1", "p90:2"],
            &[
                ("BD-103", Some("technical")),
                ("BD-104", Some("sequencing")),
            ],
            t0,
            None,
        ),
        bead(
            "BD-349",
            "open",
            &["p50:10", "p90:30", "res:calendar"],
            &[("BD-330", Some("technical"))],
            t0,
            None,
        ),
    ]
    .concat()
}

const LATE_PARTNER: &str = "[[partner]]\nid = \"partner-e2e\"\ndata_scope = \"synthetic\"\nterms = \"none\"\n\
licence_tier = \"T2\"\nlabels = [\"Internal\"]\nworlds = [\"Replay\"]\nretention = \"P5Y\"\nerasure = \"none\"\n\
expires = \"2028-06-30\"\nreal_source_data = false\nreal_outcome_claim = false\nreal_action = false\ngranted = []\n\
requested = \"2026-07-04\"\nlead_time_days = [30, 120]\ndependents = [\"BD-330\"]\nratified = false\n";

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

/// A scratch repository (left in place) whose root commit is dated 2026-11-29.
fn scratch(tag: &str, tracker: &str, constants: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let root =
        std::env::temp_dir().join(format!("ffsched-e2e-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&root).expect("scratch");
    for args in [
        &["init", "-q", "-b", "main"][..],
        &[
            "commit",
            "-q",
            "--allow-empty",
            "--no-gpg-sign",
            "-m",
            "root",
        ][..],
    ] {
        let out = pins::Git::default()
            .cmd()
            .arg("-C")
            .arg(&root)
            .args(args)
            .env("GIT_AUTHOR_NAME", "schedule-e2e")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_AUTHOR_DATE", "2026-11-29T00:00:00Z")
            .env("GIT_COMMITTER_NAME", "schedule-e2e")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_DATE", "2026-11-29T00:00:00Z")
            .output()
            .expect("git");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    write(&root.join(artifacts::ISSUES), tracker);
    write(&root.join(schedule::FILE), constants);
    root
}

fn tail(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

#[test]
fn schedule_e2e() {
    let mut log = Log { failed: Vec::new() };
    let synth = synthetic();
    let input = sha256::hex(synth.as_bytes());
    let root = scratch("synthetic", &synth, CONSTANTS);
    let sha = sha256::hex(CONSTANTS.as_bytes());

    // (1) Report shape.
    let first = xtask(&root, &[]);
    let lines: Vec<&str> = first.stdout.lines().collect();
    let has = |needle: &str| lines.iter().any(|l| l.contains(needle));
    let shape = first.exit == 0
        && has(&format!(
            "seed 20261130, 10000 runs, registries/schedule.toml sha256 {sha}"
        ))
        && has("day 0 2026-11-29 (root commit)")
        && ["M0 (BD-330): P10 day", "M1 (BD-349): P10 day"]
            .iter()
            .all(|m| {
                lines
                    .iter()
                    .any(|l| l.contains(m) && l.contains(", P50 day") && l.contains(", P90 day"))
            })
        && ["M2 (BD-348)", "M3 (BD-499)", "M4 (BD-529)"]
            .iter()
            .all(|m| {
                lines
                    .iter()
                    .any(|l| l.contains(m) && l.contains("no forecast"))
            })
        && has("bottleneck resource")
        && has("unestimated beads (1, default p50 3 p90 9): BD-104")
        && has("edges without a kind (1, counted technical): BD-101->BD-104")
        && has("no refit for agent: 1 usable closed beads")
        && has("dates are forecasts")
        && lines.iter().all(|l| l.contains("forecast"));
    log.step(
        "report_shape",
        &input,
        "exit 0; seed and schedule.toml SHA-256; P10/P50/P90 for M0 and M1, no forecast for M2-M4 (closers absent); \
         bottleneck shares; unestimated BD-104 and edge BD-101->BD-104; every line says forecast",
        &format!("exit {}; {} lines; {}", first.exit, lines.len(), tail(&first.stdout, 12)),
        shape,
        Some(first.exit),
    );

    // (2) Same constants, same bytes.
    let again = xtask(&root, &[]);
    log.step(
        "rerun_identical_bytes",
        &input,
        "a re-run prints identical bytes",
        &format!(
            "exit {}; identical {}",
            again.exit,
            again.stdout == first.stdout
        ),
        again.exit == 0 && again.stdout == first.stdout && !first.stdout.is_empty(),
        Some(again.exit),
    );

    // (3) --json.
    let j = xtask(&root, &["--json"]);
    let decoded = p8::decode(j.stdout.trim_end().as_bytes());
    let json_ok = j.exit == 0
        && decoded.as_ref().is_ok_and(|v| {
            v.get("seed").and_then(p8::Value::as_int) == Some(20_261_130)
                && v.get("schedule_sha256").and_then(p8::Value::as_str) == Some(sha.as_str())
                && v.get("milestones")
                    .and_then(p8::Value::as_array)
                    .is_some_and(|m| m.len() == 5)
                && v.get("forecast").and_then(p8::Value::as_str) == Some(schedule::FORECAST)
        });
    log.step(
        "json_canonical_p8",
        &input,
        "--json exits 0 with canonical P-8: seed, schedule_sha256, 5 milestone rows, the forecast statement",
        &format!("exit {}; decode {:?}", j.exit, decoded.as_ref().map(|_| "ok").map_err(|e| format!("{e:?}"))),
        json_ok,
        Some(j.exit),
    );

    // (4) A late agreement moves its dependent.
    let late_root = scratch("late", &synth, CONSTANTS);
    write(&late_root.join(schedule::PARTNERS), LATE_PARTNER);
    let late = xtask(&late_root, &[]);
    let late_line = late
        .stdout
        .lines()
        .find(|l| l.contains("late agreement partner-e2e"))
        .unwrap_or("");
    let shift = late_line
        .split("BD-330 P90 ")
        .nth(1)
        .and_then(|r| r.split('(').nth(2))
        .and_then(|r| r.split(' ').next())
        .and_then(|x| x.parse::<f64>().ok());
    let p90 = |out: &str| {
        out.lines()
            .find(|l| l.contains("M0 (BD-330)"))
            .and_then(|l| l.split(", P90 day ").nth(1))
            .and_then(|r| r.split(' ').next())
            .and_then(|d| d.parse::<i64>().ok())
    };
    let (before, after) = (p90(&first.stdout), p90(&late.stdout));
    log.step(
        "late_partner_moves_dependent_p90",
        &input,
        "exit 0; partner-e2e listed late (unratified, requested 2026-07-04, 151.5 days elapsed at the export's latest \
         timestamp, lead_time_days [30, 120]) with a positive BD-330 P90 shift; M0's P90 later than without the row",
        &format!("exit {}; {late_line}; shift {shift:?}; M0 P90 day {before:?} -> {after:?}", late.exit),
        late.exit == 0 && shift.is_some_and(|s| s > 0.0) && matches!((before, after), (Some(b), Some(a)) if a > b),
        Some(late.exit),
    );

    // (5) A missing key exits 8 naming it.
    let no_seed = scratch(
        "noseed",
        &synth,
        &CONSTANTS.replacen("seed = 20261130\n", "", 1),
    );
    let r = xtask(&no_seed, &[]);
    log.step(
        "missing_seed_exits_8_naming_it",
        &input,
        "exit 8; FFOREST-REF-218 line naming missing key `seed`; no report",
        &format!("exit {}; {}", r.exit, tail(&r.stderr, 3)),
        r.exit == 8 && r.stderr.contains("missing key `seed`") && r.stdout.is_empty(),
        Some(r.exit),
    );

    // (6) A non-reduced rework_q refuses 218.
    let half = scratch(
        "rework",
        &synth,
        &CONSTANTS.replacen("\"1/5\"", "\"2/4\"", 1),
    );
    let r = xtask(&half, &[]);
    log.step(
        "rework_q_2_4_refuses_218",
        &input,
        "exit 8; FFOREST-REF-218 DigestMismatch naming rework_q `2/4`",
        &format!("exit {}; {}", r.exit, tail(&r.stderr, 3)),
        r.exit == 8
            && r.stderr.contains("FFOREST-REF-218 DigestMismatch")
            && r.stderr.contains("`2/4`"),
        Some(r.exit),
    );

    // (7) The committed constants: the owner has not set them yet.
    let committed =
        fs::read_to_string(repo().join(schedule::FILE)).expect("registries/schedule.toml");
    let owner = scratch("committed", &synth, &committed);
    let r = xtask(&owner, &[]);
    let keys = [
        "seed",
        "rework_q",
        "default_p90",
        "caps.agent",
        "caps.specialist",
    ];
    log.step(
        "committed_constants_exit_8_naming_owner_keys",
        &sha256::hex(committed.as_bytes()),
        "exit 8 naming the five owner-set keys (seed, rework_q, default_p90, caps.agent, caps.specialist)",
        &format!("exit {}; {}", r.exit, tail(&r.stderr, 6)),
        r.exit == 8 && keys.iter().all(|k| r.stderr.contains(&format!("missing key `{k}`"))),
        Some(r.exit),
    );

    // (8) The real tracker export with the fixture constants.
    let real = fs::read_to_string(artifacts::tracker_export(&repo())).expect("tracker export");
    let real_root = scratch("real", &real, CONSTANTS);
    let r = xtask(&real_root, &[]);
    let unest = r
        .stdout
        .lines()
        .find(|l| l.contains("unestimated beads ("))
        .map(|l| l.chars().take(160).collect::<String>())
        .unwrap_or_default();
    log.step(
        "real_tracker_exit_0_unestimated_listed",
        &sha256::hex(real.as_bytes()),
        "exit 0 on the real .beads/issues.jsonl with the fixture constants; the unestimated beads listed; M0-M4 \
         forecast",
        &format!(
            "exit {}; {unest}…; {}{}",
            r.exit,
            r.stdout.lines().filter(|l| l.contains("): P10 day")).collect::<Vec<_>>().join(" | "),
            if r.exit == 0 { String::new() } else { format!("; stderr: {}", tail(&r.stderr, 6)) }
        ),
        r.exit == 0 && !unest.is_empty() && r.stdout.matches("): P10 day").count() == 5,
        Some(r.exit),
    );

    assert!(log.failed.is_empty(), "failed steps: {:?}", log.failed);
}
