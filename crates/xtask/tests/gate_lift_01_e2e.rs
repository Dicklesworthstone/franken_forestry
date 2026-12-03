//! BD-446 e2e: GATE-LIFT-01 (M0) through the real recorder. The run slot: GATE-LIFT-01's committed row is the row BD-007
//! seeded (Discipline, owner 31.10, "lifts equal origin", no arms, no argv) plus the (M0, repo) slot, and
//! `xtask gate record GATE-LIFT-01 --register <row.toml>` over the seeded file writes exactly those bytes; a duplicate,
//! unparseable, id-mismatched, `argv`-carrying or unknown-field row, and a record with no registered slot, refuse 240.
//! On a fixture checkout of this repository (its tree as it is, committed into a fresh repository, with a fixture
//! `registries/hosts.toml` row for the running machine), the Goal's command `xtask gate record GATE-LIFT-01 --milestone
//! M0 --scope repo --bead BD-446 -- xtask check-lifts` fetches FF-SIM-00 from its RemoteRef (GitHub), replays every
//! M0 lift (L-01, L-02, L-03, L-04, L-06, L-08), runs each golden once through `cargo test` and exits 0 with a Pass
//! export: every result met (pin, origin blob ids, patch names, replay, header, excluded lines, golden, golden cases at
//! the registered denominators, origin generator, the L-02 `Dd` sum and the L-06 Owen stability tests), n 318,462,
//! every patch, target and golden corpus file an input blob, and the ten planted controls each observing
//! FFOREST-REF-519 with exit 8 (their digests the BLAKE3 of the retained logs). Then: `xtask gate verify` passes; a check
//! writing no measurement document refuses 240; the exact re-run is a duplicate; check-close-reasons accepts `gate=<id>`
//! closing BD-446 and refuses it on another bead's row; after an (M1, repo) slot is registered and committed the M0
//! record still verifies (its definition is read at its own commit); a changed threshold, a changed recorded M0 slot or
//! a dropped slot refuse 240; and with FF-SIM-00 made P-10 Unverified the next record is run 2, Fail, exit 8 with 529
//! for every lift. Each step prints one `LIFT01-E2E <json>` line; `bash e2e/gate_lift_01.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/BD-446.jsonl`. `input_sha256` is the SHA-256 of the file under test.

mod gate_e2e;

use std::fs;
use std::path::Path;
use std::process::Command;

use gate_e2e::{Log, Run, observed};
use xtask::gates::{self, ClaimType, GateRun, Milestone};
use xtask::{blake3, lifts, p8, planted};

const GATE: &str = "GATE-LIFT-01";
const BEAD: &str = "BD-446";
const BR: &str = "ff-bd-446-9p3m";
/// The M0 lifts, by id.
const LIFTS: [&str; 6] = ["L-01", "L-02", "L-03", "L-04", "L-06", "L-08"];
/// §31.7's registered denominators, as each golden's sorted `GOLDEN-CASES` labels (stated here, not read from the
/// module under test).
const DENOMINATORS: [&str; 6] = [
    "cases=10035 inputs=10000 official_vectors=35",
    "cases=20000 sum_vectors=10000 trig_args=10000 trig_args_above_trig_domain=5000",
    "cases=160000 draws_per_key=10000 keys=16",
    "cases=1000 paths=1000",
    "cases=117408 dims=10 owen_points_per_seed=1088 owen_seeds=16 points=10000",
    "b3sum_vectors=19 cases=10019 inputs=10000",
];
/// The golden cases the M0 record compares: the `cases` of the six denominators.
const N: i128 = 318_462;
/// The bead's controls in its order (item 3): (fixture, step, text its refusal line must carry).
const CONTROLS: [(&str, &str, &str); 10] = [
    (
        "lift-drift-l01",
        "control_one_byte_drift_l01_observes_519",
        "`crates/fforest-core/src/lift/hash.rs` differs from the replayed origin",
    ),
    (
        "lift-drift-l02",
        "control_one_byte_drift_l02_observes_519",
        "`crates/fforest-core/src/lift/det.rs` differs from the replayed origin",
    ),
    (
        "lift-drift-l03",
        "control_one_byte_drift_l03_observes_519",
        "`crates/fforest-core/src/lift/philox.rs` differs from the replayed origin",
    ),
    (
        "lift-drift-l04",
        "control_one_byte_drift_l04_observes_519",
        "`crates/fforest-verify/src/monitors/eproc.rs` differs from the replayed origin",
    ),
    (
        "lift-drift-l06",
        "control_one_byte_drift_l06_observes_519",
        "`crates/fforest-core/src/lift/qmc.rs` differs from the replayed origin",
    ),
    (
        "lift-drift-l08",
        "control_one_byte_drift_l08_observes_519",
        "`crates/xtask/src/blake3.rs` differs from the replayed origin",
    ),
    (
        "lift-altered-origin-blob",
        "control_altered_blob_observes_519",
        "the row says bff6d92486d892cf35346bdbeb8404bcc4dfb854: an origin byte changed",
    ),
    (
        "lift-excluded-line-survives",
        "control_excluded_line_observes_519",
        "origin line 506 lies in an excluded range but survives the patches",
    ),
    (
        "lift-header-edit",
        "control_header_edit_observes_519",
        "`crates/fforest-core/src/lift/hash.rs` header line 3 is",
    ),
    (
        "lift-failed-golden",
        "control_failed_golden_observes_519",
        "L-03 golden `lift::golden::l03_philox_matches_origin`: the golden failed",
    ),
];

fn path_with_xtask() -> std::ffi::OsString {
    let dir = Path::new(gate_e2e::BIN)
        .parent()
        .expect("bin dir")
        .to_path_buf();
    let rest = std::env::var_os("PATH").unwrap_or_default();
    std::env::join_paths(std::iter::once(dir).chain(std::env::split_paths(&rest))).expect("PATH")
}

fn run(cmd: &mut Command) -> Run {
    let out = cmd.output().expect("xtask");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// `xtask gate record GATE-LIFT-01 --milestone M0 --scope repo --bead BD-446 --repo <root> -- <argv>`, with the
/// fixture host, PATH reaching this build's xtask, and the checkout's own cargo target directory for the goldens.
fn record(root: &Path, argv: &[&str]) -> Run {
    run(Command::new(gate_e2e::BIN)
        .args([
            "gate",
            "record",
            GATE,
            "--milestone",
            "M0",
            "--scope",
            "repo",
            "--bead",
            BEAD,
            "--repo",
        ])
        .arg(root)
        .arg("--")
        .args(argv)
        .env(gates::HOST_ENV, gate_e2e::HOST)
        .env("PATH", path_with_xtask())
        .env("CARGO_TARGET_DIR", root.join("target"))
        .env_remove(gates::MEASURE_ENV))
}

/// `xtask gate record GATE-LIFT-01 --register <row> --repo <root>`.
fn register(root: &Path, row: &Path) -> Run {
    gate_e2e::xtask(&[
        "gate".into(),
        "record".into(),
        GATE.into(),
        "--register".into(),
        row.display().to_string(),
        "--repo".into(),
        root.display().to_string(),
    ])
}

fn lift_row(rows: &[gates::GateDef]) -> Option<gates::GateDef> {
    rows.iter().find(|g| g.id == GATE).cloned()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .filter_map(|i| u8::from_str_radix(s.get(2 * i..2 * i + 2)?, 16).ok())
        .collect()
}

/// The stderr the execution blob of `export` binds.
fn recorded_stderr(gate_dir: &Path, export: &Path) -> String {
    let outputs = fs::read(export)
        .ok()
        .and_then(|b| p8::decode(&b).ok())
        .and_then(|h| {
            h.get("outputs")
                .and_then(p8::Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_default();
    let blob = fs::read(gate_dir.join("blobs").join(outputs)).unwrap_or_default();
    p8::decode(&blob)
        .ok()
        .and_then(|v| v.as_array().and_then(|a| a.get(4).cloned()))
        .and_then(|s| {
            s.as_str()
                .map(|h| String::from_utf8_lossy(&unhex(h)).into_owned())
        })
        .unwrap_or_default()
}

fn int_field(header: Option<&p8::Value>, key: &str) -> Option<i128> {
    header.and_then(|h| h.get(key)).and_then(p8::Value::as_int)
}

/// The measurement's expected inputs, from the checkout's own lifts.toml: the three registries the check reads, each
/// M0 lift's patches, the target each first patch names, and every file of each golden corpus.
fn expected_inputs(root: &Path) -> Vec<String> {
    let reg = lifts::parse(&fs::read(root.join(lifts::REGISTRY)).expect("lifts.toml"))
        .expect("lifts.toml parses");
    let mut want = vec![
        lifts::REGISTRY.to_owned(),
        "franken-stack.lock".to_owned(),
        "registries/allowlist.toml".to_owned(),
    ];
    for row in reg.lifts.iter().filter(|l| l.unlock == Milestone::M0) {
        for f in &row.files {
            for e in &f.edits {
                want.push(format!("{}/{e}.patch", lifts::PATCHES));
            }
            let first = fs::read(
                root.join(lifts::PATCHES)
                    .join(format!("{}.patch", f.edits[0])),
            )
            .expect("patch");
            want.push(lifts::parse_patch(&first).expect("patch parses").new_path);
        }
        let krate = row.target.split("::").next().expect("crate");
        let dir = format!("crates/{krate}/{}/{}", lifts::GOLDEN_DIR, row.id);
        for name in planted::files_under(&root.join(&dir)) {
            want.push(format!("{dir}/{name}"));
        }
    }
    want.sort();
    want.dedup();
    want
}

/// The `[name, value, met]` rows the M0 record must carry, in order, from the checkout's lifts.toml (blob ids and
/// golden names), each generator.json and the stated denominators.
fn expected_results(root: &Path) -> Vec<(String, String, bool)> {
    let reg = lifts::parse(&fs::read(root.join(lifts::REGISTRY)).expect("lifts.toml"))
        .expect("lifts.toml parses");
    let mut out = Vec::new();
    for (id, denominator) in LIFTS.iter().zip(DENOMINATORS) {
        let row = reg.lifts.iter().find(|l| l.id == *id).expect("an M0 row");
        let files = row.files.len();
        let patches: usize = row.files.iter().map(|f| f.edits.len()).sum();
        let blobs = row
            .files
            .iter()
            .map(|f| format!("{}={}", f.path, xtask::pins::hex_id(&f.blob)))
            .collect::<Vec<_>>()
            .join(", ");
        let r = |name: &str, value: String| (format!("{id}/{name}"), value, true);
        out.push(r("pin", "FF-SIM-00 RemoteRef".to_owned()));
        out.push(r("origin_blobs", blobs));
        out.push(r("patches_named", format!("{patches}/{patches}")));
        out.push(r("replay", format!("{files}/{files}")));
        out.push(r("header", format!("{files}/{files}")));
        out.push(r("excluded_lines", "0".to_owned()));
        out.push(r("golden", row.golden.clone()));
        out.push(r("golden_cases", denominator.to_owned()));
        let krate = row.target.split("::").next().expect("crate");
        let generator = root
            .join("crates")
            .join(krate)
            .join(lifts::GOLDEN_DIR)
            .join(id)
            .join("generator.json");
        if let Ok(bytes) = fs::read(&generator) {
            let digest = p8::decode(&bytes)
                .ok()
                .and_then(|v| {
                    v.get("stdout_blake3")
                        .and_then(p8::Value::as_str)
                        .map(str::to_owned)
                })
                .unwrap_or_default();
            out.push(r("origin_generator", digest));
        }
        if *id == "L-02" {
            out.push(r(
                "sum_dd_left_to_right",
                "lift::golden::l02_sum_golden_dd_left_to_right passed at --test-threads 1 and 4"
                    .to_owned(),
            ));
        }
    }
    out
}

fn result_rows(parts: &[p8::Value]) -> Vec<(String, String, bool)> {
    parts
        .get(4)
        .and_then(p8::Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|r| match r.as_array() {
                    Some([n, v, m]) => {
                        Some((n.as_str()?.to_owned(), v.as_str()?.to_owned(), m.as_bool()?))
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn gate_lift_01_e2e() {
    let run_dir = gate_e2e::run_dir("fflift01-e2e");
    let mut log = Log::new("LIFT01-E2E", BEAD);
    let repo = gate_e2e::repo();

    // 1. The committed row is BD-007's seeded row plus (M0, repo), with no argv; `--register` with that row over the
    //    seeded file (in a fresh directory) appends the slot and writes the committed bytes.
    let committed = fs::read(repo.join(gates::GATES_TOML)).expect("gates.toml");
    let rows = gates::parse_gates(gates::GATES_TOML, &committed).expect("gates.toml parses");
    let row = lift_row(&rows).expect("a GATE-LIFT-01 row");
    let text = String::from_utf8_lossy(&committed);
    let block = text
        .split("[[gate]]")
        .find(|b| b.contains(&format!("id = \"{GATE}\"")))
        .unwrap_or_default()
        .to_owned();
    let reg_dir = run_dir.join("register");
    let mut seeded = rows.clone();
    if let Some(r) = seeded.iter_mut().find(|g| g.id == GATE) {
        r.runs.clear();
    }
    let seeded_bytes = gates::to_toml(&seeded);
    fs::create_dir_all(reg_dir.join("registries")).expect("registries");
    fs::write(reg_dir.join(gates::GATES_TOML), &seeded_bytes).expect("seeded gates.toml");
    let row_file = run_dir.join("row.toml");
    let row_text = String::from_utf8(gates::to_toml(std::slice::from_ref(&row))).expect("utf-8");
    fs::write(&row_file, &row_text).expect("row.toml");
    let r = register(&reg_dir, &row_file);
    let pass = row.claim == ClaimType::Discipline
        && row.owner == "31.10"
        && row.threshold == "lifts equal origin"
        && row.arms.is_empty()
        && row.alpha.is_none()
        && row.operating_curve.is_empty()
        && row.runs == vec![GateRun::new(Milestone::M0, "repo")]
        && !block.contains("argv")
        && r.code == 0
        && r.stdout.contains(
            "gate register: GATE-LIFT-01 slots appended: (M0, repo); commit registries/gates.toml before recording",
        )
        && fs::read(reg_dir.join(gates::GATES_TOML)).is_ok_and(|b| b == committed);
    log.emit(
        "row_registered",
        &committed,
        "GATE-LIFT-01: Discipline, owner 31.10, threshold `lifts equal origin`, arms [], alpha null, operating_curve [], \
         runs [(M0, repo)], no argv; `--register <row.toml>` over the seeded file exits 0 (slots appended: (M0, repo)) \
         and writes the committed gates.toml byte for byte",
        &r,
        pass,
    );

    // 2. Refusals (FFOREST-REF-240, exit 8), the registry unchanged: the same row again (duplicate), an unparseable
    //    row, an id mismatch, an `argv` key and an unknown field; and a record of a gate with no registered slot.
    let variants = [
        ("duplicate", row_text.clone()),
        ("unparseable", "[[gate]\nid = \"GATE-LIFT-01\"\n".to_owned()),
        (
            "id mismatch",
            row_text.replace("id = \"GATE-LIFT-01\"", "id = \"GATE-SUB-01\""),
        ),
        (
            "argv key",
            row_text.replace(
                "operating_curve = []\n",
                "operating_curve = []\nargv = [\"xtask\", \"check-lifts\"]\n",
            ),
        ),
        (
            "unknown field",
            row_text.replace(
                "operating_curve = []\n",
                "operating_curve = []\ncolor = \"red\"\n",
            ),
        ),
    ];
    let mut seen = Vec::new();
    let mut all = true;
    for (case, text) in &variants {
        let f = run_dir.join(format!("row-{}.toml", case.replace(' ', "-")));
        fs::write(&f, text).expect("variant");
        let r = register(&reg_dir, &f);
        all &= r.code == 8 && r.stderr.contains("FFOREST-REF-240");
        seen.push(format!("{case}: exit {} {}", r.code, r.stderr.trim()));
    }
    let unslotted = run_dir.join("unslotted");
    fs::create_dir_all(unslotted.join("registries")).expect("registries");
    fs::write(unslotted.join(gates::GATES_TOML), &seeded_bytes).expect("seeded");
    planted::commit_all(&unslotted, true, "e2e: the seeded registry").expect("commit");
    let r = record(&unslotted, &["xtask", "check-lifts"]);
    let no_slot = r.code == 8
        && r.stderr.contains("FFOREST-REF-240")
        && r.stderr
            .contains("gate GATE-LIFT-01 has no matching registered run");
    seen.push(format!("no slot: exit {} {}", r.code, r.stderr.trim()));
    let unchanged = fs::read(reg_dir.join(gates::GATES_TOML)).is_ok_and(|b| b == committed);
    log.emit(
        "register_refusals_240",
        row_text.as_bytes(),
        "duplicate, unparseable, id mismatch, argv key and unknown field rows each exit 8 with FFOREST-REF-240 and leave \
         gates.toml as it was; `gate record` with no registered GATE-LIFT-01 slot exits 8 with FFOREST-REF-240",
        &observed(seen.join(" | ")),
        all && no_slot && unchanged,
    );

    // The fixture checkout: the tree as it is.
    let root = run_dir.join("forest");
    let copied = gate_e2e::checkout(&root, BEAD);
    assert!(copied > 100, "the checkout holds the tree ({copied} files)");
    let gate_dir = root.join(gates::EXPORT_DIR).join(GATE);
    let goal = ["xtask", "check-lifts"];

    // 3. The Goal's command: exit 0, run 1 Pass; one export naming BD-446, M0, repo and the argv; n the denominators'
    //    sum; the definition the checkout's row digest.
    let r = record(&root, &goal);
    let id = gate_e2e::record_id(&r.stdout).unwrap_or_default();
    let export = gate_dir.join(format!("{id}.json"));
    let export_bytes = fs::read(&export).unwrap_or_default();
    let header = p8::decode(&export_bytes).ok();
    let field = |k: &str| gate_e2e::header_field(header.as_ref(), k);
    let checkout_row = gates::parse_gates(
        gates::GATES_TOML,
        &fs::read(root.join(gates::GATES_TOML)).expect("gates.toml"),
    )
    .ok()
    .and_then(|rows| lift_row(&rows));
    let pass = r.code == 0
        && r.stdout
            .contains(&format!("gate record: {GATE} run 1 Pass {id}"))
        && gate_e2e::files(&gate_dir).len() == 1
        && field("verdict") == "Pass"
        && field("bead") == BEAD
        && field("milestone") == "M0"
        && field("scope") == "repo"
        && int_field(header.as_ref(), "exit_code") == Some(0)
        && int_field(header.as_ref(), "n") == Some(N)
        && header
            .as_ref()
            .and_then(|h| h.get("n_eff"))
            .is_some_and(|v| *v == p8::Value::Null)
        && header
            .as_ref()
            .and_then(|h| h.get("synthetic"))
            .and_then(p8::Value::as_bool)
            == Some(false)
        && header
            .as_ref()
            .and_then(|h| h.get("command"))
            .map(gate_e2e::strings)
            == Some(vec!["\"xtask\"".to_owned(), "\"check-lifts\"".to_owned()])
        && checkout_row
            .as_ref()
            .is_some_and(|row| field("definition") == gates::hex(&gates::definition_digest(row)));
    log.emit(
        "clean_record_pass",
        &export_bytes,
        "on the fixture checkout (the tree as it is, FF-SIM-00 fetched from its RemoteRef): exit 0; `gate record: \
         GATE-LIFT-01 run 1 Pass <id>`; one export: verdict Pass, exit_code 0, bead BD-446, M0, scope repo, command \
         [xtask, check-lifts], n 318462, n_eff null, synthetic false, definition = derive_key(\"FMT-GATE-1\") of the row",
        &r,
        pass,
    );
    if !pass {
        // Diagnosis only (not a step): what the check printed, from the recorded execution blob.
        eprintln!(
            "recorded check-lifts stderr:\n{}",
            recorded_stderr(&gate_dir, &export)
        );
    }

    // 4. The measurement: every result met, in order, at the stated denominators; the thresholds; each input a blob
    //    named by its BLAKE3.
    let measured = gate_e2e::measurement(&gate_dir, &export);
    let (blob, parts) = measured.clone().unwrap_or_default();
    let results = result_rows(&parts);
    let want_results = expected_results(&root);
    let thresholds = parts.get(2).map(gate_e2e::strings).unwrap_or_default();
    let mut want_thresholds: Vec<String> = [
        "unretrievable_pins",
        "unmatched_blobs",
        "unnamed_patches",
        "replay_mismatches",
        "header_mismatches",
        "surviving_excluded_lines",
        "golden_mismatches",
        "generator_mismatches",
        "supporting_failures",
    ]
    .iter()
    .map(|t| format!("[\"{t}\",\"0\"]"))
    .collect();
    want_thresholds.extend(
        LIFTS
            .iter()
            .zip(DENOMINATORS)
            .map(|(id, d)| format!("[\"{id}/golden_cases\",\"{d}\"]")),
    );
    let owen = results
        .iter()
        .find(|r| r.0 == "L-06/owen_own_seed_stable")
        .cloned();
    let without_owen: Vec<(String, String, bool)> = results
        .iter()
        .filter(|r| r.0 != "L-06/owen_own_seed_stable")
        .cloned()
        .collect();
    let inputs = gate_e2e::input_rows(&parts);
    let want_inputs = expected_inputs(&root);
    let pass = without_owen == want_results
        && results.len() == want_results.len() + 1
        && results
            .iter()
            .position(|r| r.0 == "L-06/owen_own_seed_stable")
            == results
                .iter()
                .position(|r| r.0 == "L-06/origin_generator")
                .map(|p| p + 1)
        && owen.as_ref().is_some_and(|(_, v, met)| {
            *met && v.starts_with("{\"seeds\":16,\"points_per_seed\":1088,\"blake3\":\"")
        })
        && thresholds == want_thresholds
        && inputs.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>() == want_inputs
        && inputs.iter().all(|(p, d)| {
            fs::read(root.join(p)).is_ok_and(|b| gates::hex(&blake3::hash_bytes(&b).0) == *d)
                && gate_dir.join("blobs").join(d).is_file()
        });
    log.emit(
        "check_lifts_measure",
        &blob,
        "results, in order for L-01, L-02, L-03, L-04, L-06, L-08: pin FF-SIM-00 RemoteRef, origin_blobs (the rows' \
         blob ids), patches_named, replay, header, excluded_lines 0, golden, golden_cases at §31.7's denominators, \
         origin_generator (generator.json's stdout_blake3; none for L-08), L-02 sum_dd_left_to_right, L-06 \
         owen_own_seed_stable (one L06-OWEN-STABLE digest at --test-threads 1 and 4), every one met; the nine \
         thresholds at 0 and the six denominators; inputs the three registries, every patch, every target and every \
         golden corpus file, each a blob named by its BLAKE3",
        &observed(format!(
            "{} results ({} unmet); owen {owen:?}; {} inputs (want {}); thresholds {thresholds:?}",
            results.len(),
            results.iter().filter(|r| !r.2).count(),
            inputs.len(),
            want_inputs.len()
        )),
        pass,
    );
    if !pass {
        for (got, want) in results.iter().zip(&want_results) {
            if got != want {
                eprintln!("result {got:?} want {want:?}");
            }
        }
    }

    // 5–14. Each control, in order: expected and observed 519 with exit 8, its digest the BLAKE3 of the control run's
    //       retained log, which refuses 519 naming the planted defect.
    let controls = gate_e2e::control_rows(&parts);
    let (runs, logs_match) = gate_e2e::control_logs_match(&root, &controls);
    let control_dir = gate_e2e::dirs(&root.join(gates::controls::SCRATCH));
    for (k, (fixture, step, needle)) in CONTROLS.iter().enumerate() {
        let row = controls.get(k);
        let log_bytes = control_dir
            .first()
            .and_then(|d| fs::read(d.join(format!("{fixture}.log"))).ok())
            .unwrap_or_default();
        let text = String::from_utf8_lossy(&log_bytes);
        let names = text.lines().any(|l| {
            l.starts_with("check-lifts: FFOREST-REF-519 LiftDrift: ") && l.contains(needle)
        });
        let shape = row.map(|(f, e, o, x, _)| (f.clone(), *e, *o, *x));
        log.emit(
            step,
            &log_bytes,
            &format!(
                "control {fixture} (#{} of {}): expected 519, observed 519, exit 8, digest = BLAKE3 of its retained log, \
                 which refuses 519 with `{needle}`",
                k + 1,
                CONTROLS.len()
            ),
            &observed(format!(
                "control {shape:?}; control runs {runs}; log refuses 519 naming the defect: {names}"
            )),
            controls.len() == CONTROLS.len()
                && shape == Some(((*fixture).to_owned(), 519, Some(519), 8))
                && logs_match
                && names,
        );
    }

    // 15. `xtask gate verify` passes on the export.
    let r = gate_e2e::xtask(&["gate".into(), "verify".into(), export.display().to_string()]);
    log.emit(
        "verify_export",
        &export_bytes,
        "exit 0: gate verify: ok: GATE-LIFT-01 M0 run 1 Pass",
        &r,
        r.code == 0
            && r.stdout
                .contains("gate verify: ok: GATE-LIFT-01 M0 run 1 Pass"),
    );

    // 16. A check that writes no measurement document refuses 240 and writes no export.
    let blobs_before = gate_e2e::files(&gate_dir.join("blobs")).len();
    let r = record(&root, &["true"]);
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

    // 17. The exact re-run at the same commit re-derives the same outputs and measurements (goldens, supporting tests
    //     and controls run again), so it is a duplicate: the existing id is printed and no file is added.
    let r = record(&root, &goal);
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

    // 18–19. check-close-reasons accepts `gate=<id>` closing BD-446's row; the same reason on another bead's row
    //        refuses 240.
    let own = gate_e2e::close_line(&id, GATE, BR, BEAD);
    let r = gate_e2e::close(&root, &run_dir, &own, "own.jsonl");
    log.emit(
        "close_reason_accepted",
        own.as_bytes(),
        "exit 0: pass ff-bd-446-9p3m (BD-446): gate GATE-LIFT-01 M0 repo run 1 Pass",
        &r,
        r.code == 0
            && r.stdout
                .contains("pass ff-bd-446-9p3m (BD-446): gate GATE-LIFT-01 M0 repo run 1 Pass"),
    );
    let other = gate_e2e::close_line(&id, GATE, "ff-bd-444-yi2p", "BD-444");
    let r = gate_e2e::close(&root, &run_dir, &other, "other.jsonl");
    log.emit(
        "close_reason_wrong_bead_refuses_240",
        other.as_bytes(),
        "exit 8: FFOREST-REF-240 GateRecordRejected naming ff-bd-444-yi2p (BD-444)",
        &r,
        r.code == 8
            && r.stderr
                .contains("FFOREST-REF-240 GateRecordRejected: ff-bd-444-yi2p (BD-444): "),
    );

    // 20. B3D-WP-00F-b: BD-444 appends (M1, repo) and commits; the M0 record still verifies, its definition read from
    //     gates.toml at its own commit.
    let mut later = row.clone();
    later.runs.push(GateRun::new(Milestone::M1, "repo"));
    let later_file = run_dir.join("row-m1.toml");
    fs::write(&later_file, gates::to_toml(std::slice::from_ref(&later))).expect("row-m1.toml");
    let reg = register(&root, &later_file);
    let committed_m1 = planted::commit_all(&root, false, "e2e: register (M1, repo)").is_ok();
    let r = gate_e2e::xtask(&["gate".into(), "verify".into(), export.display().to_string()]);
    let now = gates::parse_gates(
        gates::GATES_TOML,
        &fs::read(root.join(gates::GATES_TOML)).expect("gates.toml"),
    )
    .ok()
    .and_then(|rows| lift_row(&rows));
    log.emit(
        "m0_record_verifies_after_later_slot",
        &export_bytes,
        "`--register` appends (M1, repo) (exit 0), committed; the GATE-LIFT-01 row now holds (M0, repo) and (M1, repo) \
         and its digest changed; `gate verify` of the M0 run-1 export still exits 0",
        &Run {
            code: r.code,
            stdout: format!("register: {} | verify: {}", reg.stdout.trim(), r.stdout.trim()),
            stderr: format!("{}{}", reg.stderr, r.stderr),
        },
        reg.code == 0
            && reg.stdout.contains("slots appended: (M1, repo)")
            && committed_m1
            && now.as_ref().is_some_and(|n| {
                n.runs == later.runs
                    && gates::definition_digest(n)
                        != checkout_row
                            .as_ref()
                            .map(gates::definition_digest)
                            .unwrap_or_default()
            })
            && r.code == 0
            && r.stdout.contains("gate verify: ok: GATE-LIFT-01 M0 run 1 Pass"),
    );

    // 21. Late registrations refuse 240 once the gate has an exported record: a changed threshold (a non-runs field), a
    //     changed M0 slot (it has an export), and a row that drops the slots.
    let mut seen = Vec::new();
    let mut all = true;
    let changed_threshold = {
        let mut r = later.clone();
        r.threshold = "lifts equal origin, changed".to_owned();
        r
    };
    let changed_slot = {
        let mut r = later.clone();
        r.runs[0].applicability = Some("only when the moon is full".to_owned());
        r
    };
    let dropped = {
        let mut r = later.clone();
        r.runs.clear();
        r
    };
    let before = fs::read(root.join(gates::GATES_TOML)).unwrap_or_default();
    for (case, r, needle) in [
        ("threshold", changed_threshold, "field threshold"),
        (
            "recorded M0 slot",
            changed_slot,
            "run slot (M0, repo) has an exported record",
        ),
        ("dropped slots", dropped, "duplicate row"),
    ] {
        let f = run_dir.join(format!("late-{}.toml", case.replace(' ', "-")));
        fs::write(&f, gates::to_toml(std::slice::from_ref(&r))).expect("late row");
        let out = register(&root, &f);
        all &=
            out.code == 8 && out.stderr.contains("FFOREST-REF-240") && out.stderr.contains(needle);
        seen.push(format!("{case}: exit {} {}", out.code, out.stderr.trim()));
    }
    let unchanged = fs::read(root.join(gates::GATES_TOML)).is_ok_and(|b| b == before);
    log.emit(
        "late_register_refuses_240",
        &before,
        "with an exported record: a changed threshold, a changed (M0, repo) slot and a row dropping the slots each exit \
         8 with FFOREST-REF-240; gates.toml unchanged",
        &observed(seen.join(" | ")),
        all && unchanged,
    );

    // 22. B3D-WP-02a-28: with FF-SIM-00 made P-10 Unverified (committed), the next record of the slot is run 2, Fail, exit
    //     8, every lift refused 529 and its pin result unmet.
    let lock_path = root.join("franken-stack.lock");
    let lock = fs::read_to_string(&lock_path).expect("lock");
    let retrieval = "kind = \"RemoteRef\"\nremote = \"https://github.com/Dicklesworthstone/frankensim.git\"\nrefname = \"refs/heads/main\"\n";
    let unverified_lock = lock.replace(retrieval, "kind = \"Unverified\"\n");
    let swapped = lock.matches(retrieval).count();
    planted::replace_file(&lock_path, unverified_lock.as_bytes()).expect("lock");
    let committed_lock = planted::commit_all(&root, false, "e2e: FF-SIM-00 Unverified").is_ok();
    let r = record(&root, &goal);
    let id2 = gate_e2e::record_id(&r.stdout).unwrap_or_default();
    let export2 = gate_dir.join(format!("{id2}.json"));
    let header2 = fs::read(&export2).ok().and_then(|b| p8::decode(&b).ok());
    let stderr2 = recorded_stderr(&gate_dir, &export2);
    let results2 = gate_e2e::measurement(&gate_dir, &export2)
        .map(|(_, p)| result_rows(&p))
        .unwrap_or_default();
    let refused_529 = LIFTS.iter().all(|l| {
        stderr2.contains(&format!(
            "FFOREST-REF-529 PinUnretrievable: {l} (FF-SIM-00 Unverified): GATE-LIFT-01 cannot pass"
        ))
    });
    let pins_unmet = LIFTS.iter().all(|l| {
        results2
            .iter()
            .any(|r| r.0 == format!("{l}/pin") && r.1 == "FF-SIM-00 Unverified" && !r.2)
    });
    log.emit(
        "unverified_pin_records_fail_529",
        unverified_lock.as_bytes(),
        "both FF-SIM-00 rows Unverified, committed: exit 0, `gate record: GATE-LIFT-01 run 2 Fail <id>`; the export's \
         verdict Fail, exit_code 8; the recorded stderr refuses 529 for L-01, L-02, L-03, L-04, L-06 and L-08; each pin \
         result `FF-SIM-00 Unverified`, unmet",
        &Run {
            code: r.code,
            stdout: r.stdout.clone(),
            stderr: format!(
                "{}{} 529 lines; pins unmet {pins_unmet}",
                r.stderr,
                stderr2.matches("FFOREST-REF-529").count()
            ),
        },
        swapped == 2
            && committed_lock
            && r.code == 0
            && r.stdout
                .contains(&format!("gate record: {GATE} run 2 Fail {id2}"))
            && gate_e2e::header_field(header2.as_ref(), "verdict") == "Fail"
            && int_field(header2.as_ref(), "run") == Some(2)
            && int_field(header2.as_ref(), "exit_code") == Some(8)
            && refused_529
            && pins_unmet,
    );

    log.finish();
    let _ = fs::remove_dir_all(&run_dir);
}
