//! BD-500 e2e: GATE-FA-02 (INV-ACCT-1, no FA package in any forestry closure) through the real `xtask gate record`
//! binary. On a fixture checkout of this repository, verifies: (1) the GATE-FA-02 row and (M0, repo) slot registration;
//! (2) clean tree `check-runtime-ids` exits 0; (3) `xtask gate record GATE-FA-02 --milestone M0 --scope repo --bead
//! BD-500 -- xtask check-runtime-ids` exits 0 with run 1 Pass, binding `fa_packages_max = 0`, all 7 planted negative
//! controls observing FFOREST-REF-563 exit 8 (including normalised `fa_core` and `FA-core` per B3D-WP-16-02), the
//! positive `fa_lookalike_clean` (`fast-float`/`faust`) result met, full commit/tree ids, and main's `Cargo.lock`
//! SHA-256; (4) retained control logs match every control's BLAKE3 digest; (5) re-running at the same commit returns
//! the same GateRecordId without writing a second export; (6) `xtask gate verify` passes; (7) `xtask check-close-reasons`
//! accepts `gate=<id>` for BD-500 and refuses it on another bead.
//! Each step prints one `FA02-E2E <json>` line; `bash e2e/gate_fa_02.sh` collects them into
//! `${E2E_LOG_DIR:-e2e/logs}/gate_fa_02.ndjson`.
#![forbid(unsafe_code)]

mod gate_e2e;

use std::fs;

use gate_e2e::{Log, Run};
use xtask::gates::{self, ClaimType, GateRun, Milestone};
use xtask::{blake3, p8, runtime_ids, sha256};

const GATE: &str = "GATE-FA-02";
const BEAD: &str = "BD-500";
const BR_ID: &str = "ff-bd-500-gwen";
const CONTROLS: [&str; 7] = [
    "fa-dash-in-market",
    "fa-exact-name",
    "fa-repo-source",
    "fa-in-ingest-lock",
    "fa-transitive",
    "fa-underscore-name",
    "fa-uppercase-name",
];

fn is_full_git_hex(s: &str) -> bool {
    (s.len() == 40 || s.len() == 64)
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[test]
fn gate_fa_02_e2e() {
    let run = gate_e2e::run_dir("fffa02-e2e");
    let mut log = Log::new("FA02-E2E", BEAD);
    let repo = gate_e2e::repo();

    // 1. GATE-FA-02 row in registries/gates.toml: Discipline, owner 25.7, arms [], alpha null,
    //    operating_curve [], run slot (M0, repo), no argv field.
    let bytes = fs::read(repo.join(gates::GATES_TOML)).expect("gates.toml");
    let row = gates::parse_gates(gates::GATES_TOML, &bytes)
        .expect("gates.toml parses")
        .into_iter()
        .find(|g| g.id == GATE);
    let text = String::from_utf8_lossy(&bytes);
    let block = text
        .split("[[gate]]")
        .find(|b| b.contains(&format!("id = \"{GATE}\"")))
        .unwrap_or_default();
    let pass1 = row.as_ref().is_some_and(|g| {
        g.claim == ClaimType::Discipline
            && g.owner == "25.7"
            && g.runs == vec![GateRun::new(Milestone::M0, "repo")]
            && g.arms.is_empty()
            && g.alpha.is_none()
            && g.operating_curve.is_empty()
    }) && !block.is_empty()
        && !block.contains("argv");
    log.emit(
        "gate_row_and_slot_registered",
        &bytes,
        "GATE-FA-02: Discipline, owner 25.7, arms [], alpha null, operating_curve [], runs [(M0, repo)], no argv",
        &gate_e2e::none(),
        pass1,
    );

    // Prepare a clean fixture checkout of this repository.
    let root = run.join("forest");
    let copied = gate_e2e::checkout(&root, BEAD);
    assert!(copied > 100, "fixture checkout copied {copied} files");
    let lock_bytes = fs::read(root.join("Cargo.lock")).expect("Cargo.lock");
    let lock_sha = sha256::hex(&lock_bytes);

    // 2. Clean tree `xtask check-runtime-ids` exits 0.
    let r2 = gate_e2e::xtask(&[
        "check-runtime-ids".into(),
        "--root".into(),
        root.display().to_string(),
    ]);
    let pass2 = r2.code == 0 && !r2.stderr.contains("FFOREST-REF-563");
    log.emit(
        "clean_tree_check_runtime_ids",
        &lock_bytes,
        "exit 0 and zero FFOREST-REF-563 findings on clean tree",
        &r2,
        pass2,
    );

    // 3. Record GATE-FA-02 at (M0, repo) via `xtask gate record`.
    let goal = ["xtask", "check-runtime-ids"];
    let gate_dir = root.join(gates::EXPORT_DIR).join(GATE);
    let want_inputs = runtime_ids::measure_inputs(&root);
    let r3 = gate_e2e::gate_record(&root, GATE, BEAD, &goal);
    let id = gate_e2e::record_id(&r3.stdout).unwrap_or_default();
    let export = gate_dir.join(format!("{id}.json"));
    let export_bytes = fs::read(&export).unwrap_or_default();
    let header = p8::decode(&export_bytes).ok();
    let field_of = |k: &str| gate_e2e::header_field(header.as_ref(), k);
    let measured = gate_e2e::measurement(&gate_dir, &export);
    let (_blob, parts) = measured.clone().unwrap_or_default();
    let thresholds = parts.get(2).map(gate_e2e::strings).unwrap_or_default();
    let controls = gate_e2e::control_rows(&parts);
    let inputs = gate_e2e::input_rows(&parts);
    let main_res = gate_e2e::result_row(&parts, "fa_packages:main");
    let ingest_res = gate_e2e::result_row(&parts, "fa_packages:ingest");
    let lookalike_res = gate_e2e::result_row(&parts, "fa_lookalike_clean");
    let synthetic = header
        .as_ref()
        .and_then(|h| h.get("synthetic"))
        .and_then(p8::Value::as_bool);
    let pass3 = r3.code == 0
        && r3
            .stdout
            .contains(&format!("gate record: {GATE} run 1 Pass {id}"))
        && gate_e2e::files(&gate_dir).len() == 1
        && field_of("verdict") == "Pass"
        && field_of("bead") == BEAD
        && field_of("milestone") == "M0"
        && field_of("scope") == "repo"
        && synthetic == Some(false)
        && is_full_git_hex(&field_of("commit"))
        && is_full_git_hex(&field_of("tree"))
        && field_of("cargo_lock_sha256") == lock_sha
        && thresholds == vec!["[\"fa_packages_max\",\"0\"]".to_owned()]
        && main_res == Some(("0".to_owned(), true))
        && ingest_res == Some(("0".to_owned(), true))
        && lookalike_res == Some(("pass".to_owned(), true))
        && inputs.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>() == want_inputs
        && inputs.iter().all(|(p, d)| {
            fs::read(root.join(p)).is_ok_and(|b| gates::hex(&blake3::hash_bytes(&b).0) == *d)
                && gate_dir.join("blobs").join(d).is_file()
        });
    log.emit(
        "gate_record_m0_pass",
        &export_bytes,
        "exit 0, run 1 Pass, bead BD-500, M0/repo, synthetic false, full commit/tree, Cargo.lock sha256, fa_packages:main/ingest=0 met, fa_lookalike_clean=pass met, inputs stored as BLAKE3 blobs",
        &Run {
            code: r3.code,
            stdout: format!(
                "{}main={main_res:?} ingest={ingest_res:?} lookalike={lookalike_res:?} lock_sha_match={}",
                r3.stdout,
                field_of("cargo_lock_sha256") == lock_sha
            ),
            stderr: r3.stderr.clone(),
        },
        pass3,
    );

    // 4. All 7 planted negative controls observed 563 exit 8 and match retained control log BLAKE3 digests.
    let (runs_n, logs_match) = gate_e2e::control_logs_match(&root, &controls);
    let names: Vec<&str> = controls.iter().map(|c| c.0.as_str()).collect();
    let all_563 = controls
        .iter()
        .all(|(_, exp, obs, exit, _)| *exp == 563 && *obs == Some(563) && *exit == 8);
    let pass4 = names == CONTROLS.to_vec() && all_563 && runs_n == 1 && logs_match;
    log.emit(
        "planted_controls_563_and_digests",
        &export_bytes,
        "all 7 planted FA controls observe expected=563 observed=563 exit=8 and match retained log BLAKE3 digests",
        &gate_e2e::observed(format!(
            "controls={names:?} all_563={all_563} runs={runs_n} logs_match={logs_match}"
        )),
        pass4,
    );

    // 5. Re-run at the same commit: duplicate, same GateRecordId, still 1 export file.
    let r5 = gate_e2e::gate_record(&root, GATE, BEAD, &goal);
    let id5 = gate_e2e::record_id(&r5.stdout).unwrap_or_default();
    let pass5 = r5.code == 0 && id5 == id && gate_e2e::files(&gate_dir).len() == 1;
    log.emit(
        "duplicate_rerecord_idempotent",
        &lock_bytes,
        "re-running gate record returns same GateRecordId and writes no second export",
        &r5,
        pass5,
    );

    // 6. `xtask gate verify` passes on the exported record.
    let r6 = gate_e2e::xtask(&[
        "gate".into(),
        "verify".into(),
        export.display().to_string(),
        "--repo".into(),
        root.display().to_string(),
    ]);
    let pass6 = r6.code == 0 && r6.stdout.contains(&format!("gate verify: ok: {GATE} M0 run 1 Pass"));
    log.emit(
        "gate_verify_pass",
        &export_bytes,
        "xtask gate verify exits 0 on the exported GATE-FA-02 M0 run 1 Pass record",
        &r6,
        pass6,
    );

    // 7. `xtask check-close-reasons` accepts gate=<id> closing BD-500 and refuses it for another bead.
    let ok_close = gate_e2e::close(
        &root,
        &run,
        &gate_e2e::close_line(&id, GATE, BR_ID, BEAD),
        "close_bd500.jsonl",
    );
    let bad_close = gate_e2e::close(
        &root,
        &run,
        &gate_e2e::close_line(&id, GATE, "ff-bd-501-other", "BD-501"),
        "close_wrong_bead.jsonl",
    );
    let pass7 = ok_close.code == 0 && bad_close.code == 8;
    log.emit(
        "close_reason_accepts_bd500_refuses_other",
        &export_bytes,
        "check-close-reasons exits 0 for BD-500 and 8 for BD-501",
        &gate_e2e::observed(format!("bd500={} bd501={}", ok_close.code, bad_close.code)),
        pass7,
    );

    log.finish();
}
