//! BD-007 e2e: the real `xtask` binary against a temporary git repository holding a fixture gates.toml (one
//! Discipline, one Security and one Reconciliation gate), hosts.toml and Cargo.lock. Steps (1)-(11) of the bead
//! run in order; each prints one `GATE-E2E <json>` line (`bash e2e/gate_record.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/gate_record.ndjson`). The test fails when any step fails.
//!
//! The steps run wherever cargo runs the test (under rch, a remote worker); the binary, git, sh and id are that
//! host's.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use xtask::gates::{self, GateDef, GateRun, Milestone, SecurityScope};
use xtask::p8::{self, Value as J};
use xtask::sha256;

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const HOST: &str = "e2e-host";
const OK_DOC: &str = r#"{"controls":[],"inputs":["Cargo.lock"],"n":1,"n_eff":null,"results":[["fixture","1",true]],"synthetic":false,"thresholds":[["fixture","1"]]}"#;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("ffgate-e2e-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn git(repo: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn commit(repo: &Path, msg: &str) {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "--allow-empty", "-m", msg]);
}

fn row(id: &str, claim: gates::ClaimType, runs: Vec<GateRun>) -> GateDef {
    GateDef {
        id: id.to_owned(),
        claim,
        owner: "36.1".to_owned(),
        runs,
        threshold: "e2e fixture".to_owned(),
        alias_of: None,
        arms: Vec::new(),
        alpha: None,
        operating_curve: Vec::new(),
    }
}

fn check(doc: &str) -> Vec<String> {
    vec![
        "sh".to_owned(),
        "-c".to_owned(),
        format!("printf '%s' '{doc}' > \"$FFOREST_GATE_MEASURE\""),
    ]
}

/// UTC `YYYY-MM-DDTHH:MM:SSZ` from the system clock (civil-from-days, std only).
fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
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

struct E2e {
    repo: PathBuf,
    custody: PathBuf,
    failed: Vec<String>,
}

impl E2e {
    fn xtask(&self, args: &[String], env: &[(&str, &str)]) -> Output {
        let mut cmd = Command::new(BIN);
        cmd.args(args)
            .current_dir(&self.repo)
            .env("FFOREST_HOST", HOST)
            .env("FFOREST_CUSTODY_DIR", &self.custody);
        for (k, v) in env {
            cmd.env(k, v);
        }
        cmd.output().unwrap()
    }

    fn gates_toml(&self) -> Vec<u8> {
        fs::read(self.repo.join(gates::GATES_TOML)).unwrap()
    }

    fn exports(&self, gate: &str) -> usize {
        fs::read_dir(self.repo.join(gates::EXPORT_DIR).join(gate)).map_or(0, |d| {
            d.filter(|e| {
                e.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .ends_with(".json")
            })
            .count()
        })
    }

    /// Log one step: `needle` must start a line of stdout or stderr and `extra` must hold.
    fn step(
        &mut self,
        name: &str,
        argv: &[String],
        want_exit: i32,
        needle: &str,
        out: &Output,
        extra: bool,
    ) {
        let text = format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let shown = text.lines().any(|l| l.starts_with(needle));
        let exit = out.status.code().unwrap_or(-1);
        let mut input = self.gates_toml();
        input.extend(argv.join("\0").as_bytes());
        let expected = J::object([
            ("exit", J::Int(i128::from(want_exit))),
            ("holds", J::Bool(true)),
            ("needle", J::str(needle)),
        ]);
        let observed = J::object([
            ("exit", J::Int(i128::from(exit))),
            ("holds", J::Bool(shown && extra)),
            ("needle", J::str(needle)),
        ]);
        let pass = expected == observed;
        let line = J::object([
            ("ts", J::str(timestamp())),
            ("bead", J::str("BD-007")),
            ("step", J::str(name)),
            ("input_sha256", J::str(sha256::hex(&input))),
            ("expected", expected),
            ("observed", observed),
            ("verdict", J::str(if pass { "pass" } else { "fail" })),
            ("exit_code", J::Int(i128::from(exit))),
        ]);
        println!(
            "GATE-E2E {}",
            String::from_utf8(p8::encode(&line).unwrap()).unwrap()
        );
        if !pass {
            eprintln!("step {name} failed; output:\n{text}");
            self.failed.push(name.to_owned());
        }
    }
}

fn args(parts: &[&str], argv: &[String]) -> Vec<String> {
    parts
        .iter()
        .map(|s| (*s).to_owned())
        .chain(argv.iter().cloned())
        .collect()
}

#[test]
fn gate_record_e2e() {
    let repo = temp_dir("repo");
    let custody = temp_dir("custody");
    git(&repo, &["init", "-q"]);
    let observed = gates::observe_security(HOST, "sh", Some(&custody), &repo).unwrap();
    let mut wrong = observed.clone();
    wrong.uid += 1;
    let rows = vec![
        row(
            "GATE-FIXTURE-01",
            gates::ClaimType::Discipline,
            vec![GateRun::new(Milestone::M0, "repo")],
        ),
        row(
            "GATE-FIXTURE-REC",
            gates::ClaimType::Reconciliation,
            vec![GateRun::new(Milestone::M0, "repo")],
        ),
        row(
            "GATE-FIXTURE-SEC",
            gates::ClaimType::Security,
            vec![GateRun::new(
                Milestone::M0,
                &SecurityScope::to_scope(&wrong),
            )],
        ),
    ];
    fs::create_dir_all(repo.join("registries")).unwrap();
    fs::write(repo.join(gates::GATES_TOML), gates::to_toml(&rows)).unwrap();
    let host = |id: &str, arch: &str| {
        format!(
            "[[host]]\nid = \"{id}\"\nkind = \"build\"\nos = \"{}\"\narch = \"{arch}\"\n",
            std::env::consts::OS
        )
    };
    let hosts = host(HOST, std::env::consts::ARCH) + &host("e2e-wrong-arch", "no-such-arch");
    fs::write(repo.join(gates::HOSTS_TOML), hosts).unwrap();
    fs::write(repo.join("Cargo.lock"), "# e2e lockfile\nversion = 4\n").unwrap();
    commit(&repo, "fixture registries");
    let mut e = E2e {
        repo: repo.clone(),
        custody,
        failed: Vec::new(),
    };
    let ok = check(OK_DOC);

    // (1) record a Discipline gate: exit 0, the export exists and its name is its recomputed GateRecordId.
    let a = args(
        &[
            "gate",
            "record",
            "GATE-FIXTURE-01",
            "--bead",
            "BD-007",
            "--",
        ],
        &ok,
    );
    let out = e.xtask(&a, &[]);
    let dir = repo.join(gates::EXPORT_DIR).join("GATE-FIXTURE-01");
    let named_by_digest = fs::read_dir(&dir).is_ok_and(|d| {
        d.filter_map(Result::ok)
            .filter(|f| f.file_name().to_string_lossy().ends_with(".json"))
            .all(|f| {
                let name = f.file_name().to_string_lossy().into_owned();
                let bytes = fs::read(f.path()).unwrap();
                name == format!("{}.json", gates::hex(&gates::record_id(&bytes)))
            })
    }) && e.exports("GATE-FIXTURE-01") == 1;
    e.step(
        "1_record_discipline",
        &a,
        0,
        "gate record: GATE-FIXTURE-01 run 1 Pass",
        &out,
        named_by_digest,
    );
    let export = fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|f| f.path())
        .find(|p| p.extension().is_some_and(|x| x == "json"))
        .unwrap();
    commit(&repo, "export run 1");

    // (2) touch a file, re-run: dirty checkout refuses 240.
    fs::write(repo.join("touched.txt"), "dirty\n").unwrap();
    let out = e.xtask(&a, &[]);
    e.step(
        "2_dirty_tree",
        &a,
        8,
        "FFOREST-REF-240 GateRecordRejected: dirty checkout",
        &out,
        e.exports("GATE-FIXTURE-01") == 1,
    );
    commit(&repo, "touched");

    // (3) edit one export byte: verify refuses 240 (the original bytes are restored afterwards).
    let original = fs::read(&export).unwrap();
    let v = vec![
        "gate".to_owned(),
        "verify".to_owned(),
        export.display().to_string(),
    ];
    let clean = e.xtask(&v, &[]);
    let mut edited = original.clone();
    let i = edited.len() / 2;
    edited[i] ^= 0x01;
    fs::write(&export, &edited).unwrap();
    let out = e.xtask(&v, &[]);
    fs::write(&export, &original).unwrap();
    e.step(
        "3_forged_export",
        &v,
        8,
        "FFOREST-REF-240 GateRecordRejected",
        &out,
        clean.status.success(),
    );

    // (4) a synthetic Reconciliation fixture: 259.
    let synth = check(&OK_DOC.replace("\"synthetic\":false", "\"synthetic\":true"));
    let a4 = args(
        &[
            "gate",
            "record",
            "GATE-FIXTURE-REC",
            "--bead",
            "BD-007",
            "--",
        ],
        &synth,
    );
    let out = e.xtask(&a4, &[]);
    e.step(
        "4_synthetic_reconciliation",
        &a4,
        8,
        "FFOREST-REF-259 SyntheticFixtureInRealGate",
        &out,
        e.exports("GATE-FIXTURE-REC") == 0,
    );

    // (5) the Security gate whose frozen tuple names another UID: 240 before execution.
    let a5 = args(
        &[
            "gate",
            "record",
            "GATE-FIXTURE-SEC",
            "--bead",
            "BD-007",
            "--",
        ],
        &ok,
    );
    let out = e.xtask(&a5, &[]);
    e.step(
        "5_security_tuple_mismatch",
        &a5,
        8,
        "FFOREST-REF-240 GateRecordRejected: Security scope element uid",
        &out,
        e.exports("GATE-FIXTURE-SEC") == 0,
    );

    // (6) FFOREST_HOST names a row whose arch differs from this machine: 240.
    let out = e.xtask(&a, &[("FFOREST_HOST", "e2e-wrong-arch")]);
    e.step(
        "6_host_arch_mismatch",
        &a,
        8,
        "FFOREST-REF-240 GateRecordRejected: host e2e-wrong-arch field arch",
        &out,
        e.exports("GATE-FIXTURE-01") == 1,
    );

    // (7) a check writing no measurement document: 240, nothing written.
    let a7 = args(
        &[
            "gate",
            "record",
            "GATE-FIXTURE-01",
            "--bead",
            "BD-007",
            "--",
        ],
        &["true".to_owned()],
    );
    let out = e.xtask(&a7, &[]);
    e.step(
        "7_no_measurement_document",
        &a7,
        8,
        "FFOREST-REF-240 GateRecordRejected: the check wrote no measurement document",
        &out,
        e.exports("GATE-FIXTURE-01") == 1,
    );

    // (8) --register a new row, commit, record: exit 0.
    let new_row = gates::to_toml(&[row(
        "GATE-FIXTURE-NEW",
        gates::ClaimType::Discipline,
        vec![GateRun::new(Milestone::M0, "repo")],
    )]);
    let row_file = temp_dir("row").join("row.toml");
    fs::write(&row_file, &new_row).unwrap();
    let reg = vec![
        "gate".to_owned(),
        "record".to_owned(),
        "GATE-FIXTURE-NEW".to_owned(),
        "--register".to_owned(),
        row_file.display().to_string(),
    ];
    let registered = e.xtask(&reg, &[]);
    commit(&repo, "register GATE-FIXTURE-NEW");
    let a8 = args(
        &[
            "gate",
            "record",
            "GATE-FIXTURE-NEW",
            "--bead",
            "BD-007",
            "--",
        ],
        &ok,
    );
    let out = e.xtask(&a8, &[]);
    e.step(
        "8_register_commit_record",
        &a8,
        0,
        "gate record: GATE-FIXTURE-NEW run 1 Pass",
        &out,
        registered.status.success() && e.exports("GATE-FIXTURE-NEW") == 1,
    );

    // (9) closure lists the fixture runs of M0.
    let c = vec![
        "gate".to_owned(),
        "closure".to_owned(),
        "--milestone".to_owned(),
        "M0".to_owned(),
    ];
    let out = e.xtask(&c, &[]);
    let lines: Vec<J> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| p8::decode(l.as_bytes()).ok())
        .collect();
    let state = |gate: &str| {
        lines
            .iter()
            .find(|l| l.get("gate").and_then(J::as_str) == Some(gate))
            .and_then(|l| l.get("state").and_then(J::as_str).map(str::to_owned))
    };
    let listed = lines.len() == 4
        && state("GATE-FIXTURE-01").as_deref() == Some("closed")
        && state("GATE-FIXTURE-NEW").as_deref() == Some("closed")
        && state("GATE-FIXTURE-REC").as_deref() == Some("open")
        && state("GATE-FIXTURE-SEC").as_deref() == Some("open");
    e.step(
        "9_closure_m0",
        &c,
        0,
        "{\"gate\":\"GATE-FIXTURE-01\"",
        &out,
        listed,
    );

    // (10) the same record again at the same commit: the existing id is printed and nothing is written.
    let before = e.exports("GATE-FIXTURE-NEW");
    let out = e.xtask(&a8, &[]);
    e.step(
        "10_duplicate_record",
        &a8,
        0,
        "gate record: GATE-FIXTURE-NEW duplicate of exported record",
        &out,
        e.exports("GATE-FIXTURE-NEW") == before,
    );
    commit(&repo, "export GATE-FIXTURE-NEW");

    // (11) --register the same row again, then a row carrying argv: 240 each, gates.toml unchanged.
    let before = e.gates_toml();
    let again = e.xtask(&reg, &[]);
    let dup_ok = again.status.code() == Some(8)
        && String::from_utf8_lossy(&again.stderr).contains(
            "FFOREST-REF-240 GateRecordRejected: --register gate GATE-FIXTURE-NEW: duplicate row",
        );
    let argv_row = String::from_utf8(new_row).unwrap().replace(
        "operating_curve = []",
        "operating_curve = []\nargv = [\"true\"]",
    );
    fs::write(&row_file, argv_row).unwrap();
    let out = e.xtask(&reg, &[]);
    e.step(
        "11_register_duplicate_and_argv",
        &reg,
        8,
        "FFOREST-REF-240 GateRecordRejected",
        &out,
        dup_ok && e.gates_toml() == before,
    );

    assert!(e.failed.is_empty(), "failed steps: {:?}", e.failed);
    let _ = fs::remove_dir_all(&e.repo);
    let _ = fs::remove_dir_all(&e.custody);
}

/// `xtask gate check` is a format check: it runs in a directory that is not a git repository (a build runner's copy
/// of the tree may arrive without `.git`) and reports the counts; a malformed row still refuses 240.
#[test]
fn gate_check_needs_no_git() {
    let dir = temp_dir("check");
    fs::create_dir_all(dir.join("registries")).unwrap();
    let rows = vec![row(
        "GATE-FIXTURE-01",
        gates::ClaimType::Discipline,
        vec![GateRun::new(Milestone::M0, "repo")],
    )];
    fs::write(dir.join(gates::GATES_TOML), gates::to_toml(&rows)).unwrap();
    fs::write(
        dir.join(gates::HOSTS_TOML),
        "[[host]]\nid = \"h\"\nkind = \"local\"\nos = \"linux\"\narch = \"x86_64\"\n",
    )
    .unwrap();
    assert!(!dir.join(".git").exists());
    let out = Command::new(BIN)
        .args(["gate", "check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.starts_with("gate check: ok: 1 gates, 1 hosts"),
        "{stdout}"
    );
    fs::write(
        dir.join(gates::GATES_TOML),
        "[[gate]]\nid = \"GATE-X-01\"\nargv = [\"true\"]\n",
    )
    .unwrap();
    let out = Command::new(BIN)
        .args(["gate", "check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(8));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("FFOREST-REF-240 GateRecordRejected"));
    let _ = fs::remove_dir_all(&dir);
}
