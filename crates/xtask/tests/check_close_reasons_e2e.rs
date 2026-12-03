//! BD-009 e2e: the real `xtask check-close-reasons` over a temp repository holding one fixture gate record written by
//! the real `xtask gate record` and one artifact under `docs/delivery/artifacts/` named by its plain BLAKE3. A fixture
//! JSONL (with `external_ref`) holding one good `gate=` close, one good `output=` close and one open row exits 0; then,
//! one at a time, that set plus a nonexistent gate id (240), a record for another bead (240), a bad digest, an
//! uppercase hex prefix, a prefix with no artifact, a bad argv, a missing reason and a normalised duplicate each exit 8
//! naming the row (both rows for the duplicate), with FFOREST-REF-240 only on the gate steps. Each step prints one
//! `CLOSE-E2E <json>` line; `bash e2e/check_close_reasons.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/check_close_reasons.ndjson`. `input_sha256` is the SHA-256 of the JSONL fixture.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::gates::{self, ClaimType, GateDef, GateRun, Milestone};
use xtask::{blake3, close_reasons, p8, sha256};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const HOST: &str = "fixture-host";
const OK_DOC: &str = r#"{"controls":[],"inputs":["Cargo.lock"],"n":1,"n_eff":null,"results":[["fixture","1",true]],"synthetic":false,"thresholds":[["fixture","1"]]}"#;

fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    xtask::drift::probe::utc_second(i64::try_from(secs).expect("secs"))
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

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .output()
        .expect("git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn put(root: &Path, rel: &str, bytes: impl AsRef<[u8]>) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
    fs::write(p, bytes).expect("write");
}

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn xtask(args: &[String]) -> Run {
    let out = Command::new(BIN)
        .args(args)
        .env(gates::HOST_ENV, HOST)
        .env_remove(gates::MEASURE_ENV)
        .output()
        .expect("xtask");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// `xtask gate record GATE-FIXTURE-01 --milestone M0 --scope repo --bead <bead> -- sh -c '<print OK_DOC; echo tag>'`;
/// returns the GateRecordId.
fn record(root: &Path, bead: &str, tag: &str) -> String {
    let mut args: Vec<String> = [
        "gate",
        "record",
        "GATE-FIXTURE-01",
        "--milestone",
        "M0",
        "--scope",
        "repo",
        "--bead",
        bead,
        "--repo",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    args.push(root.display().to_string());
    args.extend([
        "--".to_owned(),
        "sh".to_owned(),
        "-c".to_owned(),
        format!(
            "printf '%s' '{OK_DOC}' > \"${}\"; echo {tag}",
            gates::MEASURE_ENV
        ),
    ]);
    let r = xtask(&args);
    assert_eq!(r.code, 0, "gate record: {}{}", r.stdout, r.stderr);
    r.stdout
        .split_whitespace()
        .find(|w| w.len() == 64 && w.bytes().all(|b| b.is_ascii_hexdigit()))
        .expect("GateRecordId")
        .to_owned()
}

fn line(id: &str, bead: &str, status: &str, reason: &str) -> String {
    let doc = p8::Value::object([
        ("close_reason", p8::Value::str(reason)),
        ("external_ref", p8::Value::str(bead)),
        ("id", p8::Value::str(id)),
        ("status", p8::Value::str(status)),
        ("title", p8::Value::str("fixture bead")),
    ]);
    String::from_utf8(p8::encode(&doc).expect("encode")).expect("utf8")
}

#[derive(Default)]
struct Log {
    failed: Vec<String>,
}

impl Log {
    fn emit(&mut self, step: &str, input: &[u8], expected: &str, r: &Run, pass: bool) {
        println!(
            "CLOSE-E2E {{\"ts\":{},\"bead\":\"BD-009\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{}\",\"exit_code\":{}}}",
            json_str(&timestamp()),
            json_str(step),
            sha256::hex(input),
            json_str(expected),
            json_str(&format!(
                "exit {}; stdout: {}; stderr: {}",
                r.code,
                r.stdout.lines().last().unwrap_or(""),
                r.stderr.trim()
            )),
            if pass { "pass" } else { "fail" },
            r.code
        );
        if !pass {
            self.failed.push(format!(
                "{step}: exit {}\nstdout:\n{}\nstderr:\n{}",
                r.code, r.stdout, r.stderr
            ));
        }
    }
}

#[test]
fn check_close_reasons_e2e() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    // Left in place; tests never delete.
    let root: PathBuf =
        std::env::temp_dir().join(format!("ffclose-e2e-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&root).expect("root");
    git(&root, &["init", "-q"]);
    let def = GateDef {
        id: "GATE-FIXTURE-01".into(),
        claim: ClaimType::Discipline,
        owner: "30.11".into(),
        runs: vec![GateRun::new(Milestone::M0, "repo")],
        threshold: "fixture threshold".into(),
        alias_of: None,
        arms: vec![],
        alpha: None,
        operating_curve: vec![],
    };
    put(&root, gates::GATES_TOML, gates::to_toml(&[def]));
    put(
        &root,
        gates::HOSTS_TOML,
        format!(
            "[[host]]\nid = \"{HOST}\"\nkind = \"build\"\nos = \"{}\"\narch = \"{}\"\n",
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
    );
    put(&root, "Cargo.lock", "# fixture lockfile\nversion = 4\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    let own = record(&root, "BD-023", "own");
    let other = record(&root, "BD-007", "other");
    assert_ne!(own, other, "distinct outputs give distinct records");
    let bytes = b"check-layers: 0 violations\n";
    let artifact = blake3::hash_bytes(bytes).to_hex();
    put(
        &root,
        &format!("{}/{artifact}", close_reasons::ARTIFACTS),
        bytes,
    );
    let p16 = &artifact[..16];

    let good = [
        line(
            "ff-bd-023-6o1",
            "BD-023",
            "closed",
            &format!("gate={own} recorded fixture run"),
        ),
        line(
            "ff-bd-005-3ji",
            "BD-005",
            "closed",
            &format!(r#"output={p16} command=["xtask","check-layers"] solo re-run"#),
        ),
        line("ff-bd-030-zzz", "BD-030", "open", ""),
    ];
    let jsonl = root.join("issues.jsonl");
    let mut log = Log::default();
    let run = |extra: &[String]| -> (Vec<u8>, Run) {
        let mut text = good.join("\n");
        for e in extra {
            text.push('\n');
            text.push_str(e);
        }
        text.push('\n');
        fs::write(&jsonl, &text).expect("jsonl");
        let r = xtask(&[
            "check-close-reasons".into(),
            "--root".into(),
            root.display().to_string(),
            "--issues".into(),
            jsonl.display().to_string(),
        ]);
        (text.into_bytes(), r)
    };

    // 1. The good set: one gate= close, one output= close, one open row.
    let (input, r) = run(&[]);
    let pass = r.code == 0
        && r.stdout
            .contains("pass ff-bd-023-6o1 (BD-023): gate GATE-FIXTURE-01 M0 repo run 1 Pass")
        && r.stdout.contains(&format!(
            "pass ff-bd-005-3ji (BD-005): {}/{artifact} from xtask check-layers",
            close_reasons::ARTIFACTS
        ))
        && r.stdout
            .contains("3 rows, 2 closed: 2 pass, 0 failures; 1 open rows unchecked")
        && r.stderr.is_empty();
    log.emit(
        "good_gate_output_and_open_rows_pass",
        &input,
        "exit 0, both closed rows pass, the open row unchecked",
        &r,
        pass,
    );

    // 2-9. The good set plus one bad row: exit 8 naming it; FFOREST-REF-240 only on the gate steps.
    let cases: [(&str, String, bool, &str); 7] = [
        (
            "nonexistent_gate_id_240",
            format!("gate={} closed", "e".repeat(64)),
            true,
            "names no exported record",
        ),
        (
            "record_for_another_bead_240",
            format!("gate={other}"),
            true,
            "bead BD-007's evidence, not this row's BD-041",
        ),
        (
            "bad_digest_exits_8",
            format!(r#"output={} command=["x"]"#, "a".repeat(15)),
            false,
            "15 hex digits",
        ),
        (
            "uppercase_hex_prefix_exits_8",
            format!(r#"output={} command=["x"]"#, "0123456789ABCDEF"),
            false,
            "uppercase hex",
        ),
        (
            "prefix_with_no_artifact_exits_8",
            format!(r#"output={} command=["x"]"#, "f".repeat(16)),
            false,
            "missing artifact",
        ),
        (
            "bad_argv_exits_8",
            format!("output={p16} command=[]"),
            false,
            "bad argv",
        ),
        (
            "missing_reason_exits_8",
            String::new(),
            false,
            "missing evidence",
        ),
    ];
    for (step, reason, gate, want) in cases {
        let (input, r) = run(&[line("ff-bd-041-bad", "BD-041", "closed", &reason)]);
        let named = "check-close-reasons: ".to_owned()
            + if gate {
                "FFOREST-REF-240 GateRecordRejected: ff-bd-041-bad (BD-041): "
            } else {
                "ff-bd-041-bad (BD-041): "
            };
        let lines: Vec<&str> = r.stderr.lines().collect();
        let pass = r.code == 8
            && lines.len() == 1
            && lines[0].starts_with(&named)
            && lines[0].contains(want)
            && (gate == r.stderr.contains("FFOREST-REF-240"))
            && (gate || !r.stderr.contains("FFOREST-REF-"));
        log.emit(
            step,
            &input,
            &format!(
                "exit 8, one failure naming ff-bd-041-bad ({want}), {}",
                if gate {
                    "FFOREST-REF-240"
                } else {
                    "no FFOREST code"
                }
            ),
            &r,
            pass,
        );
    }

    // 9. A normalised duplicate of the output= close: both rows named, no FFOREST code.
    let dup = format!(r#"output={p16} command=["xtask","check-layers"]   SOLO	re-run "#);
    let (input, r) = run(&[line("ff-bd-042-dup", "BD-042", "closed", &dup)]);
    let pass = r.code == 8
        && r.stderr.lines().count() == 1
        && r.stderr.contains(
            "check-close-reasons: ff-bd-005-3ji (BD-005) and ff-bd-042-dup (BD-042): duplicate close reason",
        )
        && !r.stderr.contains("FFOREST-REF-");
    log.emit(
        "normalised_duplicate_names_both_rows",
        &input,
        "exit 8, one duplicate failure naming ff-bd-005-3ji and ff-bd-042-dup, no FFOREST code",
        &r,
        pass,
    );

    assert!(
        log.failed.is_empty(),
        "failed steps:\n{}",
        log.failed.join("\n")
    );
    let _ = fs::remove_dir_all(&root);
}
