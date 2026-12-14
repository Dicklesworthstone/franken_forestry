//! BD-027 e2e: GATE-SUB-02 through the real recorder. On a fixture forestry checkout (two git stack rows whose
//! remotes are local fixture repositories, a fixture hosts.toml, no network), `xtask gate record GATE-SUB-02
//! --milestone M0 --scope quarterly --bead BD-027 -- xtask substrate-probe --record` writes the quarter-1 drift
//! record and a Pass export whose measurement binds quarter 1 and `at`; a probe without `--record` re-derives the
//! digest; the exact re-run is a duplicate for both records; NewTag and RetargetedTag carry full ids, a decision and a
//! reason; a RePin cites three verified fixture gate records and becomes NoOp naming the gate when any one is missing;
//! moves are sorted and the digest is derive_key("FMT-DRIFT-1/probe", probe JSON); a check that writes no measurement
//! document refuses 240; `xtask gate verify` passes on the export; `xtask check-close-reasons` accepts `gate=<id>`
//! closing external_ref BD-027 on a fixture JSONL (and refuses it on another bead's row). Each step prints one `GATE02-E2E <json>` line; `bash e2e/gate_sub_02.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/gate_sub_02.ndjson`. `input_sha256` is the SHA-256 of the bytes under test.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::drift::{self, DriftDecision};
use xtask::gates::{self, ClaimType, GateDef, GateRun, Milestone};
use xtask::stack::{self, ClosureId, FoundationRow, GitPin, Pin, Posture, Retrieval, StackLock};
use xtask::{allowlist, blake3, lifts, p8, sha256, toml};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const HOST: &str = "fixture-host";
const OK_DOC: &str = r#"{"controls":[],"inputs":["Cargo.lock"],"n":1,"n_eff":null,"results":[["fixture","1",true]],"synthetic":false,"thresholds":[["fixture","1"]]}"#;

fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    drift::probe::utc_second(i64::try_from(secs).expect("secs"))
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

fn git(dir: &Path, args: &[&str]) -> String {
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
            "tag.gpgsign=false",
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
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn put(root: &Path, rel: &str, bytes: impl AsRef<[u8]>) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
    fs::write(p, bytes).expect("write");
}

fn commit(dir: &Path, msg: &str) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", msg]);
    git(dir, &["rev-parse", "HEAD"])
}

/// A sibling with v1.0.0 at A and v1.1.0 at B (README differs); returns (A, B).
fn sibling(dir: &Path) -> (String, String) {
    fs::create_dir_all(dir).expect("dir");
    git(dir, &["init", "-q"]);
    put(dir, "README", "sibling\n");
    put(dir, "LICENSE", "MIT License\n");
    let a = commit(dir, "a");
    git(dir, &["tag", "v1.0.0", &a]);
    put(dir, "README", "b\n");
    let b = commit(dir, "b");
    git(dir, &["tag", "v1.1.0", &b]);
    (a, b)
}

fn row(id: &str, repo: &str, closure: ClosureId, dir: &Path, rev: &str) -> FoundationRow {
    FoundationRow {
        id: id.into(),
        repo: repo.into(),
        posture: Posture::Lift,
        closure: Some(closure),
        pin: Pin::GitRev {
            pin: GitPin {
                commit: lifts::full_id(rev).expect("commit"),
                tree: lifts::full_id(&git(dir, &["rev-parse", &format!("{rev}^{{tree}}")]))
                    .expect("tree"),
                tag: Some("v1.0.0".into()),
                retrieval: Retrieval::Unverified,
            },
            fallback: "analogue with its own known answers".into(),
        },
        crates: vec![],
        features: vec![],
        confined_to: vec![],
        licence_text_header: "MIT License".into(),
        licence_ruling: None,
        admitted: None,
        exit_condition: stack::expected_exit_condition(Posture::Lift, Some(closure)).into(),
    }
}

fn gate(id: &str, scope: &str, threshold: &str) -> GateDef {
    GateDef {
        id: id.into(),
        claim: ClaimType::Discipline,
        owner: "30.11".into(),
        runs: vec![GateRun::new(Milestone::M0, scope)],
        threshold: threshold.into(),
        alias_of: None,
        arms: vec![],
        alpha: None,
        operating_curve: vec![],
    }
}

/// A committed fixture forestry checkout with the given stack rows and gates.
fn forest(dir: &Path, rows: &[FoundationRow], mut defs: Vec<GateDef>) {
    fs::create_dir_all(dir).expect("forest");
    git(dir, &["init", "-q"]);
    put(
        dir,
        stack::LOCK,
        toml::to_canonical(&stack::encode(&StackLock {
            foundations: rows.to_vec(),
            archive_licences: vec![],
        })),
    );
    put(
        dir,
        gates::HOSTS_TOML,
        format!(
            "[[host]]\nid = \"{HOST}\"\nkind = \"build\"\nos = \"{}\"\narch = \"{}\"\n",
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
    );
    defs.sort_by(|x, y| x.id.cmp(&y.id));
    put(dir, gates::GATES_TOML, gates::to_toml(&defs));
    // The RePin gates use M0 even when the real workspace advances.
    // GATE-LIFT-01 checks this against the committed fixture's active row.
    let path = allowlist::ALLOWLIST_TOML;
    let mut scope =
        allowlist::parse_allowlist(path, include_bytes!("../../../registries/allowlist.toml"))
            .expect("fixture allowlist");
    scope.active = Milestone::M0;
    put(dir, path, allowlist::to_toml(&scope));
    put(
        dir,
        lifts::REGISTRY,
        "# FMT-LIFT-1: no rows in this fixture\n",
    );
    put(
        dir,
        "rust-toolchain.toml",
        "[toolchain]\nchannel = \"nightly-2026-08-31\"\n",
    );
    put(dir, "Cargo.lock", "# fixture lockfile\nversion = 4\n");
    put(dir, ".gitignore", "target/\n");
    commit(dir, "forest");
}

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn none() -> Run {
    Run {
        code: 0,
        stdout: String::new(),
        stderr: String::new(),
    }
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

/// `xtask substrate-probe --root <root> --host fixture-host [--origin row=dir]... <extra>` (argv without the binary).
fn probe_args(root: &Path, origins: &[(&str, &Path)], extra: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = vec![
        "substrate-probe".into(),
        "--root".into(),
        root.display().to_string(),
        "--host".into(),
        HOST.into(),
    ];
    for (r, d) in origins {
        v.push("--origin".into());
        v.push(format!("{r}={}", d.display()));
    }
    v.extend(extra.iter().map(|s| (*s).to_owned()));
    v
}

fn gate_record(root: &Path, gate: &str, scope: &str, check: &[String]) -> Run {
    let mut args: Vec<String> = [
        "gate",
        "record",
        gate,
        "--milestone",
        "M0",
        "--scope",
        scope,
        "--bead",
        "BD-027",
        "--repo",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    args.push(root.display().to_string());
    args.push("--".into());
    args.extend(check.iter().cloned());
    xtask(&args)
}

/// The GateRecordId a `gate record` stdout line names.
fn record_id(stdout: &str) -> Option<String> {
    stdout
        .split_whitespace()
        .find(|w| w.len() == 64 && w.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    out.sort();
    out
}

fn is_utc_second(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 20
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        })
}

#[derive(Default)]
struct Log {
    failed: Vec<String>,
}

impl Log {
    fn emit(&mut self, step: &str, input: &[u8], expected: &str, r: &Run, pass: bool) {
        println!(
            "GATE02-E2E {{\"ts\":{},\"bead\":\"BD-027\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{}\",\"exit_code\":{}}}",
            json_str(&timestamp()),
            json_str(step),
            sha256::hex(input),
            json_str(expected),
            json_str(&format!(
                "exit {}; stdout: {}; stderr: {}",
                r.code,
                r.stdout.lines().take(3).collect::<Vec<_>>().join(" | "),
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

/// A forest with one FF-SIM-00 row and the three RePin gates registered at its candidate B, holding genuine Pass
/// records for `with` only; returns the dry-run record's decisions, the cited GateRecordIds in order, and B.
fn repin_case(run: &Path, tag: &str, with: &[&str]) -> (Vec<DriftDecision>, Vec<String>, String) {
    let sib = run.join(format!("sim-{tag}"));
    let (a, b) = sibling(&sib);
    let root = run.join(format!("forest-{tag}"));
    let scope = format!("FF-SIM-00@{b}");
    let defs = drift::probe::REPIN_GATES
        .iter()
        .map(|g| gate(g, &scope, "fixture threshold"))
        .collect();
    forest(
        &root,
        &[row("FF-SIM-00", "frankensim", ClosureId::Main, &sib, &a)],
        defs,
    );
    let mut ids = Vec::new();
    for g in with {
        let check = vec![
            "sh".to_owned(),
            "-c".to_owned(),
            format!("printf '%s' '{OK_DOC}' > \"${}\"", gates::MEASURE_ENV),
        ];
        let r = gate_record(&root, g, &scope, &check);
        assert_eq!(r.code, 0, "{g}: {}{}", r.stdout, r.stderr);
        ids.push(record_id(&r.stdout).expect("record id"));
    }
    let r = xtask(&probe_args(
        &root,
        &[("FF-SIM-00", &sib)],
        &["--record", "--dry-run"],
    ));
    let rec = drift::decode_record(r.stdout.trim_end().as_bytes())
        .unwrap_or_else(|e| panic!("dry-run record: {e}; {}{}", r.stdout, r.stderr));
    (rec.moves.into_iter().map(|m| m.decision).collect(), ids, b)
}

#[test]
fn gate_sub_02_e2e() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    // Left in place; tests never delete.
    let run = std::env::temp_dir().join(format!("ffgate02-e2e-{}-{nanos}", std::process::id()));
    let mut log = Log::default();

    // 1. The seeded row: Discipline, owner 30.11, one run (M0, quarterly).
    let real = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(gates::GATES_TOML);
    let bytes = fs::read(&real).expect("gates.toml");
    let row02 = gates::parse_gates(gates::GATES_TOML, &bytes)
        .expect("gates.toml parses")
        .into_iter()
        .find(|g| g.id == "GATE-SUB-02");
    let pass = row02.as_ref().is_some_and(|g| {
        g.claim == ClaimType::Discipline
            && g.owner == "30.11"
            && g.threshold == "quarterly drift record"
            && g.runs == vec![GateRun::new(Milestone::M0, "quarterly")]
    });
    log.emit(
        "gate_row_seeded_and_scope_frozen",
        &bytes,
        "GATE-SUB-02: Discipline, owner 30.11, runs [(M0, quarterly)]",
        &none(),
        pass,
    );

    // The quarter-1 forest: FF-SIM-00 and FF-FA-00 with local remotes, GATE-SUB-02 registered as seeded.
    let (sim, fa, root) = (
        run.join("frankensim"),
        run.join("franken_fa"),
        run.join("forest"),
    );
    let (sim_a, sim_b) = sibling(&sim);
    let (fa_a, _) = sibling(&fa);
    forest(
        &root,
        &[
            row("FF-SIM-00", "frankensim", ClosureId::Main, &sim, &sim_a),
            row("FF-FA-00", "franken_fa", ClosureId::ExternalFa, &fa, &fa_a),
        ],
        vec![gate("GATE-SUB-02", "quarterly", "quarterly drift record")],
    );
    let origins = [("FF-SIM-00", sim.as_path()), ("FF-FA-00", fa.as_path())];
    let mut check = vec![BIN.to_owned()];
    check.extend(probe_args(&root, &origins, &["--record"]));
    let gate_dir = root.join(gates::EXPORT_DIR).join("GATE-SUB-02");
    let store = root.join(drift::probe::STORE).join("1");

    // 2. The Goal's command: drift record at docs/delivery/drift/1/<probe>.json and a Pass gate export whose
    //    measurement binds quarter 1 and the record's `at`.
    let r = gate_record(&root, "GATE-SUB-02", "quarterly", &check);
    let id = record_id(&r.stdout).unwrap_or_default();
    let drift_files = files(&store);
    let drift_bytes = drift_files
        .first()
        .map(|p| fs::read(p).expect("drift"))
        .unwrap_or_default();
    let rec = drift::decode_record(&drift_bytes);
    let export = gate_dir.join(format!("{id}.json"));
    let measurement = fs::read(&export)
        .ok()
        .and_then(|b| p8::decode(&b).ok())
        .and_then(|v| {
            v.get("measurements")
                .and_then(p8::Value::as_str)
                .map(str::to_owned)
        })
        .and_then(|h| fs::read(gate_dir.join("blobs").join(h)).ok())
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let at: String = measurement
        .split("[\"at\",\"")
        .nth(1)
        .map(|s| s.chars().take(20).collect())
        .unwrap_or_default();
    let pass = r.code == 0
        && r.stdout.contains("gate record: GATE-SUB-02 run 1 Pass")
        && drift_files.len() == 1
        && rec.as_ref().is_ok_and(|x| x.quarter == 1 && x.at == at)
        && measurement.contains("[\"quarter\",\"1\",true]")
        && is_utc_second(&at);
    log.emit(
        "first_record_quarter_1",
        &drift_bytes,
        "exit 0, run 1 Pass, one quarter-1 drift record, measurement binds quarter 1 and the record's RFC 3339 `at`",
        &r,
        pass,
    );

    // 3. A probe without --record at the same revisions gives the recorded digest.
    let read = xtask(&probe_args(&root, &origins, &[]));
    let probe_json = read
        .stdout
        .lines()
        .find_map(|l| l.strip_prefix("probe-json "))
        .unwrap_or_default()
        .to_owned();
    let printed = read
        .stdout
        .lines()
        .find_map(|l| l.strip_prefix("probe "))
        .and_then(|l| l.split(' ').next())
        .unwrap_or_default()
        .to_owned();
    let recorded = rec
        .as_ref()
        .map(|x| sha256_free_hex(&x.probe))
        .unwrap_or_default();
    log.emit(
        "probe_rederives_unchanged_revisions",
        probe_json.as_bytes(),
        "the read verb's probe equals the recorded probe, and the measurement's probe result is met",
        &read,
        read.code == 0
            && !recorded.is_empty()
            && printed == recorded
            && measurement.contains(&format!("[\"probe\",\"{recorded}\",true]")),
    );

    // 4. Re-run the full command: both records kept, the recorder prints the existing GateRecordId.
    let sha = sha256::hex(&drift_bytes);
    let r = gate_record(&root, "GATE-SUB-02", "quarterly", &check);
    let after = files(&store);
    let pass = r.code == 0
        && !id.is_empty()
        && r.stdout
            .contains(&format!("duplicate of exported record {id}"))
        && after.len() == 1
        && fs::read(&after[0]).map(|b| sha256::hex(&b)).ok().as_deref() == Some(sha.as_str())
        && files(&gate_dir).len() == 1;
    log.emit(
        "duplicate_preserves_drift_record_and_gate_record",
        &drift_bytes,
        "exit 0, existing GateRecordId printed, drift SHA-256 unchanged, no new file",
        &r,
        pass,
    );

    // 5. NewTag (in the quarter-1 record) and RetargetedTag (force-moved pinned tag): full ids, decision, reason.
    let newtag = rec.as_ref().ok().and_then(|x| {
        x.moves
            .iter()
            .find(|m| m.key.row == "FF-SIM-00" && m.key.kind == "NewTag")
            .cloned()
    });
    put(&sim, "README", "c\n");
    let sim_c = commit(&sim, "c");
    git(&sim, &["tag", "-f", "v1.0.0", &sim_c]);
    let dry = xtask(&probe_args(&root, &origins, &["--record", "--dry-run"]));
    let retarget = drift::decode_record(dry.stdout.trim_end().as_bytes())
        .ok()
        .and_then(|x| x.moves.into_iter().find(|m| m.key.kind == "RetargetedTag"));
    let decided = |d: &DriftDecision| matches!(d, DriftDecision::NoOp { reason } if !reason.trim().is_empty());
    let pass = newtag
        .as_ref()
        .is_some_and(|m| m.key.from == sim_a && m.key.to == sim_b && decided(&m.decision))
        && retarget.as_ref().is_some_and(|m| {
            m.key.from == sim_a && m.key.to == sim_c && sim_c.len() == 40 && decided(&m.decision)
        });
    log.emit(
        "newtag_and_retargetedtag_full_ids_decision_reason",
        dry.stdout.as_bytes(),
        "NewTag A->B and RetargetedTag A->C with full 40-hex ids, each NoOp with a non-empty reason",
        &dry,
        pass,
    );

    // 6. RePin with three verified fixture gate records; without any one of them, NoOp naming exactly that gate.
    let (decisions, ids, b) = repin_case(&run, "all", &drift::probe::REPIN_GATES);
    let pass = !decisions.is_empty()
        && decisions.iter().all(|d| {
            matches!(d, DriftDecision::RePin { gates, rows, reason }
                if *gates == ids && *rows == vec!["FF-SIM-00".to_owned()] && reason.contains(&b))
        });
    log.emit(
        "repin_with_three_verified_gates",
        ids.join(",").as_bytes(),
        "every move RePin citing the three GateRecordIds in SUB-01, LIFT-01, CARD-01a order",
        &none(),
        pass,
    );
    let mut ok = true;
    let mut seen = Vec::new();
    for missing in drift::probe::REPIN_GATES {
        let with: Vec<&str> = drift::probe::REPIN_GATES
            .into_iter()
            .filter(|g| *g != missing)
            .collect();
        let (decisions, _, b) = repin_case(&run, missing, &with);
        let want = format!("hold: no admitted {missing} record for FF-SIM-00 at {b} ");
        let this = !decisions.is_empty()
            && decisions
                .iter()
                .all(|d| matches!(d, DriftDecision::NoOp { reason } if reason.starts_with(&want)));
        seen.push(format!(
            "{missing} missing: {}",
            if this { "NoOp" } else { "WRONG" }
        ));
        ok &= this;
    }
    log.emit(
        "repin_missing_one_gate_becomes_noop",
        seen.join(";").as_bytes(),
        "for each missing gate, every move NoOp naming exactly that gate",
        &Run {
            code: 0,
            stdout: seen.join("; "),
            stderr: String::new(),
        },
        ok,
    );

    // 7. Sorted moves and the derive_key digest over the probe JSON (on the quarter-1 record and its read probe).
    let probe = drift::decode_probe(probe_json.as_bytes());
    let digest = blake3::hash_domain(drift::PROBE_DOMAIN, probe_json.as_bytes());
    let pass = match (&rec, &probe) {
        (Ok(rec), Ok(p)) => drift::verify(rec, p).is_empty() && *digest.as_bytes() == rec.probe,
        _ => false,
    };
    log.emit(
        "moves_sorted_and_probe_derive_key",
        probe_json.as_bytes(),
        "verify(record, probe) finds no defect; derive_key(\"FMT-DRIFT-1/probe\", probe JSON) = record.probe",
        &none(),
        pass,
    );

    // 8. A check that writes no measurement document refuses 240 and writes nothing.
    let r = gate_record(&root, "GATE-SUB-02", "quarterly", &["true".to_owned()]);
    log.emit(
        "missing_measure_doc_refuses_240",
        b"true",
        "nonzero exit, FFOREST-REF-240, still one export",
        &r,
        r.code != 0 && r.stderr.contains("FFOREST-REF-240") && files(&gate_dir).len() == 1,
    );

    // 9. `xtask gate verify` passes on the export.
    let r = xtask(&["gate".into(), "verify".into(), export.display().to_string()]);
    log.emit(
        "gate_verify_passes",
        &fs::read(&export).unwrap_or_default(),
        "exit 0",
        &r,
        r.code == 0,
    );

    // 10. `xtask check-close-reasons` accepts `gate=<id>` closing external_ref BD-027 on a fixture JSONL; the same
    //     reason on another bead's row refuses 240 (the record is BD-027's own evidence only).
    let row = |br: &str, bead: &str| {
        let doc = p8::Value::object([
            (
                "close_reason",
                p8::Value::str(format!("gate={id} quarter-1 drift record")),
            ),
            ("external_ref", p8::Value::str(bead)),
            ("id", p8::Value::str(br)),
            ("status", p8::Value::str("closed")),
        ]);
        String::from_utf8(p8::encode(&doc).expect("encode")).expect("utf8") + "\n"
    };
    let check = |text: &str| {
        let jsonl = run.join("issues.jsonl");
        fs::write(&jsonl, text).expect("jsonl");
        xtask(&[
            "check-close-reasons".into(),
            "--root".into(),
            root.display().to_string(),
            "--issues".into(),
            jsonl.display().to_string(),
        ])
    };
    let own = row("ff-bd-027-72b", "BD-027");
    let r = check(&own);
    let other = check(&row("ff-bd-019-rnv", "BD-019"));
    let pass = r.code == 0
        && r.stdout
            .contains("pass ff-bd-027-72b (BD-027): gate GATE-SUB-02 M0 quarterly run 1 Pass")
        && other.code == 8
        && other
            .stderr
            .contains("FFOREST-REF-240 GateRecordRejected: ff-bd-019-rnv (BD-019): ");
    log.emit(
        "close_reason_accepted",
        own.as_bytes(),
        "exit 0 for BD-027's gate=<id> close; the same reason on BD-019's row refuses FFOREST-REF-240",
        &Run {
            code: r.code,
            stdout: format!("{} | other row: exit {}", r.stdout.trim(), other.code),
            stderr: format!("{}{}", r.stderr, other.stderr),
        },
        pass,
    );

    assert!(
        log.failed.is_empty(),
        "failed steps:\n{}",
        log.failed.join("\n")
    );
    let _ = fs::remove_dir_all(&run);
}

fn sha256_free_hex(d: &[u8; 32]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}
