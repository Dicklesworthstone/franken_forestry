//! BD-019 e2e: the real `xtask substrate-probe` on a fixture forestry checkout with two git stack rows (FF-SIM-00 and
//! FF-FA-00) whose remotes are local fixture repositories (`--origin`, no network) and a fixture
//! `registries/hosts.toml`: the read verb lists moves and the probe digest and writes nothing; `--record` writes
//! `docs/delivery/drift/<k>/<probe hex>.json`; an exact re-run returns the prior record (SHA-256 unchanged); a dry run
//! writes nothing; a force-moved tag is a RetargetedTag with both full ids; a record with no gate records holds every
//! move (NoOp with reason); usage errors exit 2, an unreachable origin 5, a corrupt store record 218 (exit 8).
//! Each step prints one `PROBE-E2E <json>` line; `bash e2e/substrate_probe.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/substrate_probe.ndjson`. `input_sha256` is the SHA-256 of the probe JSON the read
//! verb printed for the state under test.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::drift::{self, DriftDecision};
use xtask::stack::{self, ClosureId, FoundationRow, GitPin, Pin, Posture, Retrieval, StackLock};
use xtask::{blake3, gates, lifts, sha256, toml};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const HOST: &str = "fixture-host";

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

/// A sibling repository with one commit tagged v1.0.0; returns its commit.
fn sibling(dir: &Path) -> String {
    fs::create_dir_all(dir).expect("dir");
    git(dir, &["init", "-q"]);
    put(dir, "README", "sibling\n");
    put(
        dir,
        "rust-toolchain.toml",
        "[toolchain]\nchannel = \"nightly-2026-08-31\"\n",
    );
    put(dir, "LICENSE", "MIT License\n");
    let a = commit(dir, "init");
    git(dir, &["tag", "v1.0.0", &a]);
    a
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

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn xtask(root: &Path, extra: &[&str], origins: &[(&str, &Path)]) -> Run {
    let mut c = Command::new(BIN);
    c.arg("substrate-probe")
        .arg("--root")
        .arg(root)
        .args(["--host", HOST]);
    for (row, dir) in origins {
        c.arg("--origin").arg(format!("{row}={}", dir.display()));
    }
    let out = c.args(extra).output().expect("xtask");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn store_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(qs) = fs::read_dir(root.join(drift::probe::STORE)) {
        for q in qs.flatten() {
            for f in fs::read_dir(q.path()).into_iter().flatten().flatten() {
                out.push(f.path());
            }
        }
    }
    out.sort();
    out
}

#[derive(Default)]
struct Log {
    failed: Vec<String>,
}

impl Log {
    fn emit(&mut self, step: &str, probe_json: &str, expected: &str, r: &Run, pass: bool) {
        println!(
            "PROBE-E2E {{\"ts\":{},\"bead\":\"BD-019\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{}\",\"exit_code\":{}}}",
            json_str(&timestamp()),
            json_str(step),
            sha256::hex(probe_json.as_bytes()),
            json_str(expected),
            json_str(&format!(
                "exit {}; stdout {} bytes: {}; stderr: {}",
                r.code,
                r.stdout.len(),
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

fn probe_line<'a>(out: &'a str, prefix: &str) -> &'a str {
    out.lines()
        .find_map(|l| l.strip_prefix(prefix))
        .unwrap_or_default()
}

#[test]
fn substrate_probe_e2e() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let run = std::env::temp_dir().join(format!("ffdrift-e2e-{}-{nanos}", std::process::id()));
    let (sim, fa, root) = (
        run.join("frankensim"),
        run.join("franken_fa"),
        run.join("forest"),
    );
    let sim_a = sibling(&sim);
    let fa_a = sibling(&fa);
    put(&sim, "README", "b\n");
    let sim_b = commit(&sim, "b");
    git(&sim, &["tag", "v1.1.0", &sim_b]);
    put(&fa, "LICENSE", "Apache-2.0\n");
    let fa_b = commit(&fa, "licence");
    git(&fa, &["tag", "v2.0.0", &fa_b]);
    fs::create_dir_all(&root).expect("forest");
    git(&root, &["init", "-q"]);
    let rows = [
        row("FF-SIM-00", "frankensim", ClosureId::Main, &sim, &sim_a),
        row("FF-FA-00", "franken_fa", ClosureId::ExternalFa, &fa, &fa_a),
    ];
    put(
        &root,
        stack::LOCK,
        toml::to_canonical(&stack::encode(&StackLock {
            foundations: rows.to_vec(),
            archive_licences: vec![],
        })),
    );
    put(
        &root,
        gates::HOSTS_TOML,
        format!(
            "[[host]]\nid = \"{HOST}\"\nkind = \"build\"\nos = \"{}\"\narch = \"{}\"\n",
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
    );
    put(
        &root,
        "rust-toolchain.toml",
        "[toolchain]\nchannel = \"nightly-2026-08-31\"\n",
    );
    commit(&root, "forest");
    let origins = [("FF-SIM-00", sim.as_path()), ("FF-FA-00", fa.as_path())];
    let mut log = Log::default();

    // 1. Read verb: moves listed with the rows they touch, the probe digest printed, nothing written.
    let r = xtask(&root, &[], &origins);
    let pj = probe_line(&r.stdout, "probe-json ").to_owned();
    let digest = probe_line(&r.stdout, "probe ")
        .split(' ')
        .next()
        .unwrap_or_default()
        .to_owned();
    let pass = r.code == 0
        && r.stdout.contains(&format!(
            "move FF-SIM-00 NewTag from {sim_a} to {sim_b} at target/xtask/origins/frankensim.git refs/tags/v1.1.0; \
             touches FF-SIM-00"
        ))
        && r.stdout.contains("move FF-FA-00 LicenceChanged")
        && digest.len() == 64
        && !root.join("docs").exists();
    log.emit(
        "read_lists_moves_writes_nothing",
        &pj,
        "exit 0, NewTag and LicenceChanged listed, probe printed, no docs/ written",
        &r,
        pass,
    );

    // 2. The printed probe JSON re-derives the printed digest.
    let d = blake3::hash_domain(drift::PROBE_DOMAIN, pj.as_bytes());
    let hexd: String = d.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    log.emit(
        "probe_digest_rederives",
        &pj,
        "derive_key(\"FMT-DRIFT-1/probe\", probe-json) equals the printed probe",
        &r,
        hexd == digest,
    );

    // 3. Record: written once at docs/delivery/drift/<k>/<probe hex>.json; stdout is the record.
    let rel = format!("{}/1/{digest}.json", drift::probe::STORE);
    let r = xtask(&root, &["--record"], &origins);
    let file = fs::read(root.join(&rel)).unwrap_or_default();
    let rec = drift::decode_record(&file);
    let pass = r.code == 0
        && r.stderr.contains(&format!("wrote {rel}"))
        && r.stdout.trim_end().as_bytes() == file.as_slice()
        && rec
            .as_ref()
            .is_ok_and(|x| x.quarter == 1 && x.moves.len() == 3);
    log.emit(
        "record_written_at_store_path",
        &pj,
        &format!("exit 0, {rel} holds the stdout record (quarter 1, 3 moves)"),
        &r,
        pass,
    );
    let sha_before = sha256::hex(&file);

    // 4. Exact re-run: the prior record is returned and the file is unchanged.
    let r = xtask(&root, &["--record"], &origins);
    let after = fs::read(root.join(&rel)).unwrap_or_default();
    let pass = r.code == 0
        && r.stderr.contains("returned the prior record")
        && sha256::hex(&after) == sha_before
        && r.stdout.trim_end().as_bytes() == after.as_slice()
        && store_files(&root).len() == 1;
    log.emit(
        "exact_rerun_returns_prior_record",
        &pj,
        "exit 0, prior record returned, SHA-256 unchanged, one store file",
        &r,
        pass,
    );

    // 5. Force-move the pinned tag v1.0.0; a dry run computes the new record and writes nothing.
    put(&sim, "README", "c\n");
    let sim_c = commit(&sim, "c");
    git(&sim, &["tag", "-f", "v1.0.0", &sim_c]);
    let read = xtask(&root, &[], &origins);
    let pj2 = probe_line(&read.stdout, "probe-json ").to_owned();
    let r = xtask(&root, &["--record", "--dry-run"], &origins);
    let pass = r.code == 0
        && r.stderr.contains("dry run, nothing written")
        && drift::decode_record(r.stdout.trim_end().as_bytes()).is_ok()
        && store_files(&root).len() == 1;
    log.emit(
        "dry_run_writes_nothing",
        &pj2,
        "exit 0, record printed, still one store file",
        &r,
        pass,
    );

    // 6. Re-probe after the force-move: RetargetedTag with the previous (pinned) and new full ids.
    let pass = read.code == 0
        && read.stdout.contains(&format!(
            "move FF-SIM-00 RetargetedTag from {sim_a} to {sim_c} at target/xtask/origins/frankensim.git \
             refs/tags/v1.0.0"
        ))
        && sim_a.len() == 40
        && sim_c.len() == 40;
    log.emit(
        "moved_tag_retargeted_with_both_ids",
        &pj2,
        "RetargetedTag from the pinned to the new object id, both full",
        &read,
        pass,
    );

    // 7. A RePin needs admitted gate records; with none, every move is NoOp with that reason.
    let r = xtask(&root, &["--record"], &origins);
    let files = store_files(&root);
    let newest = files
        .iter()
        .find(|p| fs::read(p).ok().as_deref() == Some(r.stdout.trim_end().as_bytes()))
        .cloned();
    let holds = newest
        .as_ref()
        .and_then(|p| drift::decode_record(&fs::read(p).ok()?).ok())
        .is_some_and(|rec| {
            !rec.moves.is_empty()
                && rec.moves.iter().all(|m| match &m.decision {
                    DriftDecision::NoOp { reason } => reason
                        .contains("no admitted GATE-SUB-01, GATE-LIFT-01, GATE-CARD-01a record"),
                    DriftDecision::RePin { .. } => false,
                })
        });
    let amend = fs::read_dir(root.join("docs/delivery"))
        .map(|d| {
            d.flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("STACK-AMEND-"))
        })
        .unwrap_or(false);
    let pass = r.code == 0 && files.len() == 2 && holds && !amend;
    log.emit(
        "repin_without_gate_records_noop",
        &pj2,
        "exit 0, a second record, every move NoOp naming the three missing gates, no STACK-AMEND draft",
        &r,
        pass,
    );

    // 8–10. Usage and I/O exits.
    let mut c = Command::new(BIN);
    let out = c
        .args(["substrate-probe", "--root"])
        .arg(&root)
        .args(["--host", "no-such-host"])
        .output()
        .expect("xtask");
    let r = Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    };
    log.emit(
        "unknown_host_usage_110",
        &pj2,
        "exit 2, FFOREST-REF-110",
        &r,
        r.code == 2 && r.stderr.contains("FFOREST-REF-110"),
    );
    let r = xtask(&root, &["--dry-run"], &origins);
    log.emit(
        "dry_run_without_record_usage_110",
        &pj2,
        "exit 2, FFOREST-REF-110",
        &r,
        r.code == 2 && r.stderr.contains("FFOREST-REF-110"),
    );
    let gone = run.join("no-such-clone");
    let r = xtask(
        &root,
        &[],
        &[("FF-SIM-00", gone.as_path()), ("FF-FA-00", fa.as_path())],
    );
    log.emit(
        "unreachable_origin_io_5",
        &pj2,
        "exit 5, the fetch failure named",
        &r,
        r.code == 5 && r.stderr.contains("FF-SIM-00: fetching"),
    );

    // 11. A malformed record in the store refuses 218.
    put(
        &root,
        &format!("{}/1/{}.json", drift::probe::STORE, "a".repeat(64)),
        "{}",
    );
    let r = xtask(&root, &[], &origins);
    log.emit(
        "corrupt_store_record_218",
        &pj2,
        "exit 8, FFOREST-REF-218",
        &r,
        r.code == 8 && r.stderr.contains("FFOREST-REF-218"),
    );

    assert!(
        log.failed.is_empty(),
        "failed steps:\n{}",
        log.failed.join("\n")
    );
    let _ = fs::remove_dir_all(&run);
}
