//! BD-025 e2e: GATE-CONTRACT-01 through the real recorder. On a fixture checkout of this repository (its tree as it is,
//! committed into a fresh repository, with a fixture `registries/hosts.toml` row for the running machine), the Goal's
//! command `xtask gate record GATE-CONTRACT-01 --milestone M0 --scope repo --bead BD-025 -- xtask check-contracts`
//! (argv[0] `xtask` found on PATH) exits 0 with a Pass export whose measurement binds the active row's 20 contracts, 0
//! missing headings and 0 dangling citations, the four registries and each inventory contract as inputs (blobs named by
//! their plain BLAKE3), and the two planted controls each observing FFOREST-REF-525 with exit 8, their digests the
//! BLAKE3 of the retained control logs. An extra boundary on the active row of a fixture allowlist raises the inventory
//! to 21 and the missing contract refuses 525; a check that writes no measurement document refuses 240; the exact
//! re-run is a duplicate; `xtask gate verify` passes; `xtask check-close-reasons` accepts `gate=<id>` closing
//! external_ref BD-025 and refuses it on another bead's row. Each step prints one `CONTRACT01-E2E <json>` line;
//! `bash e2e/gate_contract_01.sh` collects them into `${E2E_LOG_DIR:-target/e2e}/gate_contract_01.ndjson`.
//! `input_sha256` is the SHA-256 of the record or contract file under test.

mod gate_e2e;

use std::fs;

use gate_e2e::{Log, Run, observed};
use xtask::gates::{self, ClaimType, GateRun, Milestone};
use xtask::{allowlist, blake3, contracts, p8};

const GATE: &str = "GATE-CONTRACT-01";
const BEAD: &str = "BD-025";
/// The bead's controls, in its order (item 3), stated here rather than read from the module under test.
const CONTROLS: [&str; 2] = ["contract-missing-heading", "contract-unknown-refusal"];

#[test]
fn gate_contract_01_e2e() {
    let run = gate_e2e::run_dir("ffcontract01-e2e");
    let mut log = Log::new("CONTRACT01-E2E", BEAD);
    let repo = gate_e2e::repo();

    // 1. The seeded row: Discipline, owner 31.10, threshold "contract headings and citations", one run (M0, repo), no
    //    argv field.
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
    let pass = row.as_ref().is_some_and(|g| {
        g.claim == ClaimType::Discipline
            && g.owner == "31.10"
            && g.threshold == "contract headings and citations"
            && g.runs == vec![GateRun::new(Milestone::M0, "repo")]
            && g.arms.is_empty()
            && g.alpha.is_none()
            && g.operating_curve.is_empty()
    }) && !block.is_empty()
        && !block.contains("argv");
    log.emit(
        "gate_row_seeded_and_scope_frozen",
        &bytes,
        "GATE-CONTRACT-01: Discipline, owner 31.10, threshold `contract headings and citations`, runs [(M0, repo)], \
         no argv field",
        &gate_e2e::none(),
        pass,
    );

    // The fixture checkout: the tree as it is.
    let root = run.join("forest");
    let copied = gate_e2e::checkout(&root, BEAD);
    assert!(copied > 100, "the checkout holds the tree ({copied} files)");
    let gate_dir = root.join(gates::EXPORT_DIR).join(GATE);
    let goal = ["xtask", "check-contracts"];
    let allow = allowlist::parse_allowlist(
        allowlist::ALLOWLIST_TOML,
        &fs::read(root.join(allowlist::ALLOWLIST_TOML)).expect("allowlist"),
    )
    .expect("allowlist parses");
    let inventory = contracts::inventory(&allow).expect("the active row's inventory");

    // 2. The Goal's command: exit 0, run 1 Pass, contracts = the active row's inventory (20 at M0), missing_headings 0,
    //    dangling_citations 0; one export whose header names BD-025, M0 and repo.
    let r = gate_e2e::gate_record(&root, GATE, BEAD, &goal);
    let id = gate_e2e::record_id(&r.stdout).unwrap_or_default();
    let export = gate_dir.join(format!("{id}.json"));
    let export_bytes = fs::read(&export).unwrap_or_default();
    let header = p8::decode(&export_bytes).ok();
    let field = |k: &str| gate_e2e::header_field(header.as_ref(), k);
    let measured = gate_e2e::measurement(&gate_dir, &export);
    let (blob, parts) = measured.clone().unwrap_or_default();
    let results = parts.get(4).map(gate_e2e::strings).unwrap_or_default();
    let thresholds = parts.get(2).map(gate_e2e::strings).unwrap_or_default();
    let inputs = gate_e2e::input_rows(&parts);
    let mut want_inputs: Vec<String> = [
        allowlist::ALLOWLIST_TOML,
        "registries/lifts.toml",
        "registries/refusals.toml",
        "registries/verbs.toml",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .chain(inventory.iter().cloned())
    .collect();
    want_inputs.sort();
    let pass = r.code == 0
        && r.stdout
            .contains(&format!("gate record: {GATE} run 1 Pass {id}"))
        && gate_e2e::files(&gate_dir).len() == 1
        && field("verdict") == "Pass"
        && field("bead") == BEAD
        && field("milestone") == "M0"
        && field("scope") == "repo"
        && header
            .as_ref()
            .and_then(|h| h.get("command"))
            .map(gate_e2e::strings)
            == Some(vec![
                "\"xtask\"".to_owned(),
                "\"check-contracts\"".to_owned(),
            ])
        && inventory.len() == 20
        && results
            == vec![
                "[\"contracts\",\"20\",true]".to_owned(),
                "[\"missing_headings\",\"0\",true]".to_owned(),
                "[\"dangling_citations\",\"0\",true]".to_owned(),
            ]
        && thresholds
            == vec![
                "[\"missing_headings\",\"0\"]".to_owned(),
                "[\"dangling_citations\",\"0\"]".to_owned(),
            ]
        && inputs.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>() == want_inputs
        && inputs.iter().all(|(p, d)| {
            fs::read(root.join(p)).is_ok_and(|b| gates::hex(&blake3::hash_bytes(&b).0) == *d)
                && gate_dir.join("blobs").join(d).is_file()
        });
    log.emit(
        "clean_record_pass",
        &export_bytes,
        "on the fixture checkout (the tree as it is): exit 0; `gate record: GATE-CONTRACT-01 run 1 Pass <id>`; one \
         export: verdict Pass, bead BD-025, M0, scope repo, command [xtask, check-contracts]; results contracts 20 (the \
         active M0 row's inventory), missing_headings 0, dangling_citations 0 (all met); thresholds missing_headings 0, \
         dangling_citations 0; inputs the four registries and the 20 contracts, each a blob named by its BLAKE3",
        &Run {
            code: r.code,
            stdout: format!("{}results {results:?}; thresholds {thresholds:?}", r.stdout),
            stderr: r.stderr.clone(),
        },
        pass,
    );
    if !pass {
        // Diagnosis only (not a step): run the check directly in the checkout to show what it printed; without the
        // measurement variable, so it plants no controls and steps 3–4 still see the recorder's one run.
        let out = gate_e2e::xtask(&[
            "check-contracts".into(),
            "--root".into(),
            root.display().to_string(),
        ]);
        eprintln!(
            "direct check-contracts in the checkout: exit {}\nstdout:\n{}\nstderr:\n{}",
            out.code, out.stdout, out.stderr
        );
    }

    // 3–4. Each control, in order, expected and observed 525 with exit 8; its digest is the BLAKE3 of the control run's
    //      retained stdout ‖ stderr log, which names the planted file and defect.
    let controls = gate_e2e::control_rows(&parts);
    let (runs, logs_match) = gate_e2e::control_logs_match(&root, &controls);
    let control_dir = gate_e2e::dirs(&root.join(gates::controls::SCRATCH));
    for (k, (step, needles)) in [
        (
            "control_missing_heading_525",
            [
                "crates/fforest-market/src/regime/CONTRACT.md",
                "missing heading `## No claims`",
            ],
        ),
        (
            "control_unknown_refusal_525",
            [
                "crates/fforest-core/src/authz/CONTRACT.md",
                "dangling refusal citation `FFOREST-REF-999`",
            ],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let row = controls.get(k);
        let log_bytes = control_dir
            .first()
            .and_then(|d| fs::read(d.join(format!("{}.log", CONTROLS[k]))).ok())
            .unwrap_or_default();
        let text = String::from_utf8_lossy(&log_bytes);
        let names = text.lines().any(|l| {
            l.starts_with("FFOREST-REF-525 ContractIncomplete: ")
                && needles.iter().all(|n| l.contains(n))
        });
        let shape = row.map(|(f, e, o, x, _)| (f.clone(), *e, *o, *x));
        log.emit(
            step,
            &blob,
            &format!(
                "control {} (#{} of {}): expected 525, observed 525, exit 8, digest = BLAKE3 of its retained log, \
                 which refuses 525 naming {needles:?}",
                CONTROLS[k],
                k + 1,
                CONTROLS.len()
            ),
            &observed(format!(
                "control {shape:?}; control runs {runs}; log refuses 525 naming the file and defect: {names}"
            )),
            controls.len() == CONTROLS.len()
                && shape == Some((CONTROLS[k].to_owned(), 525, Some(525), 8))
                && logs_match
                && names,
        );
    }

    // 5. The inventory comes from the active row: on a second checkout whose allowlist adds the boundary
    //    `fforest-core::ids` (no contract) to the M0 row, the check as the recorder runs it measures `contracts` 20, not
    //    met against an inventory of 21, and refuses the missing contract 525.
    let second = run.join("active-row");
    gate_e2e::checkout(&second, BEAD);
    let path = second.join(allowlist::ALLOWLIST_TOML);
    let mut file = allowlist::parse_allowlist("fixture", &fs::read(&path).expect("allowlist"))
        .expect("allowlist parses");
    if let Some(row0) = file.rows.iter_mut().find(|r| r.milestone == Milestone::M0) {
        row0.boundaries.push("fforest-core::ids".to_owned());
        row0.boundaries.sort();
    }
    let fixture_allow = allowlist::to_toml(&file);
    fs::write(&path, &fixture_allow).expect("fixture allowlist");
    let wider = contracts::inventory(&file).map(|i| i.len()).unwrap_or(0);
    let doc_path = run.join("active-row-measure.json");
    let r = gate_e2e::measure_in(&second, "check-contracts", &doc_path);
    let doc = fs::read(&doc_path)
        .ok()
        .and_then(|b| gates::parse_measure_doc(&b).ok());
    let contracts_result = doc.as_ref().and_then(|d| d.results.first().cloned());
    log.emit(
        "inventory_from_active_row",
        &fixture_allow,
        "a fixture allowlist adding boundary fforest-core::ids to the active M0 row: inventory 21; exit 8; \
         FFOREST-REF-525 ContractIncomplete: crates/fforest-core/src/ids/CONTRACT.md: missing contract; the measurement \
         document's contracts result is 20, not met",
        &Run {
            code: r.code,
            stdout: format!("inventory {wider}; contracts result {contracts_result:?}"),
            stderr: r.stderr.clone(),
        },
        wider == 21
            && r.code == 8
            && r.stderr.contains(
                "FFOREST-REF-525 ContractIncomplete: crates/fforest-core/src/ids/CONTRACT.md: missing contract",
            )
            && contracts_result == Some(("contracts".to_owned(), "20".to_owned(), false)),
    );

    // 6. A check that writes no measurement document refuses 240 and writes no export.
    let blobs_before = gate_e2e::files(&gate_dir.join("blobs")).len();
    let r = gate_e2e::gate_record(&root, GATE, BEAD, &["true"]);
    log.emit(
        "missing_measure_doc_refuses_240",
        b"true",
        "nonzero exit, FFOREST-REF-240, still one export and no new blob",
        &r,
        r.code != 0
            && r.stderr.contains("FFOREST-REF-240")
            && gate_e2e::files(&gate_dir).len() == 1
            && gate_e2e::files(&gate_dir.join("blobs")).len() == blobs_before,
    );

    // 7. Metamorphic: the exact re-run at the same commit re-derives the same outputs and measurements digests, so it
    //    is a duplicate: the existing id is printed and no file is added.
    let r = gate_e2e::gate_record(&root, GATE, BEAD, &goal);
    let pass = r.code == 0
        && !id.is_empty()
        && r.stdout
            .contains(&format!("{GATE} duplicate of exported record {id}"))
        && gate_e2e::files(&gate_dir).len() == 1
        && gate_e2e::files(&gate_dir.join("blobs")).len() == blobs_before
        && fs::read(&export).is_ok_and(|b| b == export_bytes)
        && gate_e2e::measurement(&gate_dir, &export) == measured;
    log.emit(
        "rerun_same_commit_not_rewritten",
        &export_bytes,
        "exit 0, `duplicate of exported record <id>`, no new export or blob, export bytes unchanged",
        &r,
        pass,
    );

    // 8. `xtask gate verify` passes on the export.
    let r = gate_e2e::xtask(&["gate".into(), "verify".into(), export.display().to_string()]);
    log.emit(
        "gate_verify_passes",
        &export_bytes,
        "exit 0",
        &r,
        r.code == 0,
    );

    // 9–10. `xtask check-close-reasons` accepts `gate=<id>` closing external_ref BD-025 on a fixture JSONL; the same
    //       reason on another bead's row refuses 240.
    let own = gate_e2e::close_line(&id, GATE, "ff-bd-025-41p", BEAD);
    let r = gate_e2e::close(&root, &run, &own, "own.jsonl");
    log.emit(
        "close_reason_accepted",
        own.as_bytes(),
        "exit 0: pass ff-bd-025-41p (BD-025): gate GATE-CONTRACT-01 M0 repo run 1 Pass",
        &r,
        r.code == 0
            && r.stdout
                .contains("pass ff-bd-025-41p (BD-025): gate GATE-CONTRACT-01 M0 repo run 1 Pass"),
    );
    let other = gate_e2e::close_line(&id, GATE, "ff-bd-024-mhi", "BD-024");
    let r = gate_e2e::close(&root, &run, &other, "other.jsonl");
    log.emit(
        "close_reason_wrong_bead_refuses_240",
        other.as_bytes(),
        "exit 8: FFOREST-REF-240 GateRecordRejected naming ff-bd-024-mhi (BD-024)",
        &r,
        r.code == 8
            && r.stderr
                .contains("FFOREST-REF-240 GateRecordRejected: ff-bd-024-mhi (BD-024): "),
    );

    log.finish();
    let _ = fs::remove_dir_all(&run);
}
