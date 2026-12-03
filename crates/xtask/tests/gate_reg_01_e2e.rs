//! BD-026 e2e: GATE-REG-01 through the real recorder. On a fixture checkout of this repository (its tree as it is,
//! committed into a fresh repository, with a fixture `registries/hosts.toml` row for the running machine), the Goal's
//! command `xtask gate record GATE-REG-01 --milestone M0 --scope repo --bead BD-026 -- xtask check-registries`
//! (argv[0] `xtask` found on PATH) exits 0 with a Pass export whose measurement binds the five B3D-WP-00-14 counts at
//! 0, `gates_pending` and `gates_registered`, every file the check read as an input blob, and the five planted
//! controls each observing FFOREST-REF-528 with exit 8, their digests the BLAKE3 of the retained control logs. The
//! recorded output lists M1 §36 gates without a row as `pending`, not refused. `xtask gate closure --milestone M0`
//! closes, keeps open and refuses fixture records as §36.1 says, and closes the checkout's GATE-REG-01 run with the
//! new record. A check that writes no measurement document refuses 240; the exact re-run is a duplicate; `xtask gate
//! verify` passes; `xtask check-close-reasons` accepts `gate=<id>` closing external_ref BD-026 and refuses it on another
//! bead's row. Each step prints one `REG01-E2E <json>` line; `bash e2e/gate_reg_01.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/gate_reg_01.ndjson`. `input_sha256` is the SHA-256 of the record or fixture under test.

mod closure_fixture;
mod gate_e2e;

use std::fs;

use closure_fixture::{Case, Fixture, field, line_for, lines, row_for};
use gate_e2e::{Log, Run, observed};
use xtask::gates::{self, ClaimType, GateRun, Milestone, Verdict};
use xtask::{blake3, p8, registries};

const GATE: &str = "GATE-REG-01";
const BEAD: &str = "BD-026";
/// The bead's controls, in its order (item 3), stated here rather than read from the module under test.
const CONTROLS: [&str; 5] = [
    "reg-plan-row-without-registry-row",
    "reg-registry-row-without-citation",
    "reg-uncited-literal-path",
    "reg-gate-row-without-section-36-gate",
    "reg-gate-missing-past-milestone",
];
/// The bead's threshold names (item 4).
const THRESHOLDS: [&str; 5] = [
    "one_directional_rows",
    "uncited_paths",
    "catalogue_mismatches",
    "missing_due_registries",
    "gate_rows_failed",
];

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .filter_map(|i| u8::from_str_radix(s.get(2 * i..2 * i + 2)?, 16).ok())
        .collect()
}

#[test]
fn gate_reg_01_e2e() {
    let run = gate_e2e::run_dir("ffreg01-e2e");
    let mut log = Log::new("REG01-E2E", BEAD);
    let repo = gate_e2e::repo();

    // 1. The seeded row: Discipline, owner 0.5, the §36 threshold, one run (M0, repo), no argv field.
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
            && g.owner == "0.5"
            && g.threshold == "registry ↔ plan/catalogue both-direction CI check"
            && g.runs == vec![GateRun::new(Milestone::M0, "repo")]
            && g.arms.is_empty()
            && g.alpha.is_none()
            && g.operating_curve.is_empty()
    }) && !block.is_empty()
        && !block.contains("argv");
    log.emit(
        "gate_row_seeded_and_scope_frozen",
        &bytes,
        "GATE-REG-01: Discipline, owner 0.5, threshold `registry ↔ plan/catalogue both-direction CI check`, runs \
         [(M0, repo)], no argv field",
        &gate_e2e::none(),
        pass,
    );

    // The fixture checkout: the tree as it is.
    let root = run.join("forest");
    let copied = gate_e2e::checkout(&root, BEAD);
    assert!(copied > 100, "the checkout holds the tree ({copied} files)");
    let gate_dir = root.join(gates::EXPORT_DIR).join(GATE);
    let goal = ["xtask", "check-registries"];
    let inp = registries::load(&root).expect("the checkout loads");
    let want_inputs = registries::measure_inputs(&inp);
    let direct = registries::check(&root).expect("the checkout checks");

    // 2. The Goal's command: exit 0, run 1 Pass; the five counts 0 (met), gates_pending and gates_registered as the
    //    check counts them; inputs every file the check read, each a blob named by its plain BLAKE3.
    let r = gate_e2e::gate_record(&root, GATE, BEAD, &goal);
    let id = gate_e2e::record_id(&r.stdout).unwrap_or_default();
    let export = gate_dir.join(format!("{id}.json"));
    let export_bytes = fs::read(&export).unwrap_or_default();
    let header = p8::decode(&export_bytes).ok();
    let field_of = |k: &str| gate_e2e::header_field(header.as_ref(), k);
    let measured = gate_e2e::measurement(&gate_dir, &export);
    let (blob, parts) = measured.clone().unwrap_or_default();
    let results = parts.get(4).map(gate_e2e::strings).unwrap_or_default();
    let thresholds = parts.get(2).map(gate_e2e::strings).unwrap_or_default();
    let inputs = gate_e2e::input_rows(&parts);
    let mut want_results: Vec<String> = THRESHOLDS
        .iter()
        .map(|n| format!("[\"{n}\",\"0\",true]"))
        .collect();
    want_results.push(format!(
        "[\"gates_pending\",\"{}\",true]",
        direct.pending.len()
    ));
    want_results.push(format!(
        "[\"gates_registered\",\"{}\",true]",
        direct.gate_rows
    ));
    let want_thresholds: Vec<String> = THRESHOLDS
        .iter()
        .map(|n| format!("[\"{n}\",\"0\"]"))
        .collect();
    let pass = r.code == 0
        && r.stdout
            .contains(&format!("gate record: {GATE} run 1 Pass {id}"))
        && gate_e2e::files(&gate_dir).len() == 1
        && field_of("verdict") == "Pass"
        && field_of("bead") == BEAD
        && field_of("milestone") == "M0"
        && field_of("scope") == "repo"
        && header
            .as_ref()
            .and_then(|h| h.get("command"))
            .map(gate_e2e::strings)
            == Some(vec![
                "\"xtask\"".to_owned(),
                "\"check-registries\"".to_owned(),
            ])
        && !direct.pending.is_empty()
        && results == want_results
        && thresholds == want_thresholds
        && inputs.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>() == want_inputs
        && inputs.iter().all(|(p, d)| {
            fs::read(root.join(p)).is_ok_and(|b| gates::hex(&blake3::hash_bytes(&b).0) == *d)
                && gate_dir.join("blobs").join(d).is_file()
        });
    log.emit(
        "clean_record_pass",
        &export_bytes,
        "on the fixture checkout (the tree as it is): exit 0; `gate record: GATE-REG-01 run 1 Pass <id>`; one export: \
         verdict Pass, bead BD-026, M0, scope repo, command [xtask, check-registries]; results one_directional_rows, \
         uncited_paths, catalogue_mismatches, missing_due_registries and gate_rows_failed 0 (met), gates_pending and \
         gates_registered as the check counts them; thresholds the five names at 0; inputs the allowlist, every \
         registries/ file, the root plan, the plan parts and every CONTRACT.md, each a blob named by its BLAKE3",
        &Run {
            code: r.code,
            stdout: format!(
                "{}results {results:?}; thresholds {thresholds:?}; {} inputs (want {})",
                r.stdout,
                inputs.len(),
                want_inputs.len()
            ),
            stderr: r.stderr.clone(),
        },
        pass,
    );
    if !pass {
        // Diagnosis only (not a step): run the check directly in the checkout to show what it printed; without the
        // measurement variable, so it plants no controls and step 3 still sees the recorder's one run.
        let out = gate_e2e::xtask(&[
            "check-registries".into(),
            "--root".into(),
            root.display().to_string(),
        ]);
        eprintln!(
            "direct check-registries in the checkout: exit {}\nstdout:\n{}\nstderr:\n{}",
            out.code, out.stdout, out.stderr
        );
    }

    // 3. The five controls, in order, each expected and observed 528 with exit 8; each digest is the BLAKE3 of the
    //    control run's retained stdout ‖ stderr log, whose 528 line names the planted path and the file or section.
    let controls = gate_e2e::control_rows(&parts);
    let (runs, logs_match) = gate_e2e::control_logs_match(&root, &controls);
    let control_dir = gate_e2e::dirs(&root.join(gates::controls::SCRATCH));
    let needles: [&[&str]; 5] = [
        &[
            "registries/refusals.toml against App. I of COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md",
            "FFOREST-REF-599",
        ],
        &[
            "`registries/tasks.toml` is not cited in its owner section §27.4",
            "App. H.1, planning/plan_parts/",
        ],
        &[
            "crates/fforest-core/CONTRACT.md:",
            "`registries/unknown.toml` has no App. H.1 row",
        ],
        &["`GATE-NOPE-01` is a row of registries/gates.toml but not a gate of the §36 register"],
        &[
            "§36 gate `GATE-REG-01` (milestone M0) has no row in registries/gates.toml",
            "M0 has exited (active M1)",
        ],
    ];
    let mut named = Vec::new();
    for (k, fixture) in CONTROLS.iter().enumerate() {
        let log_bytes = control_dir
            .first()
            .and_then(|d| fs::read(d.join(format!("{fixture}.log"))).ok())
            .unwrap_or_default();
        let text = String::from_utf8_lossy(&log_bytes);
        named.push(text.lines().any(|l| {
            l.starts_with("FFOREST-REF-528 RegistryCitationMissing: ")
                && needles[k].iter().all(|n| l.contains(n))
        }));
    }
    let shapes: Vec<(String, i128, Option<i128>, i128)> = controls
        .iter()
        .map(|(f, e, o, x, _)| (f.clone(), *e, *o, *x))
        .collect();
    let want_shapes: Vec<(String, i128, Option<i128>, i128)> = CONTROLS
        .iter()
        .map(|f| ((*f).to_owned(), 528, Some(528), 8))
        .collect();
    log.emit(
        "controls_observe_528",
        &blob,
        "the five controls in order (reg-plan-row-without-registry-row, reg-registry-row-without-citation, \
         reg-uncited-literal-path, reg-gate-row-without-section-36-gate, reg-gate-missing-past-milestone): expected \
         528, observed 528, exit 8 each; digests = BLAKE3 of the one control run's retained logs; each log's 528 line \
         names the planted path and the required file or section",
        &observed(format!(
            "controls {shapes:?}; control runs {runs}; logs name path and section: {named:?}"
        )),
        shapes == want_shapes && logs_match && named.iter().all(|n| *n),
    );

    // 4. The sixth case, a positive check inside the clean run: the recorded output (the export's outputs blob) lists
    //    each §36 gate with no row whose earliest milestone is M1 as `pending … M1` on stdout, and refuses nothing.
    let outputs = gate_e2e::header_field(header.as_ref(), "outputs");
    let execution = fs::read(gate_dir.join("blobs").join(&outputs)).unwrap_or_default();
    let exec = p8::decode(&execution).ok();
    let exec_parts = exec
        .as_ref()
        .and_then(p8::Value::as_array)
        .map(<[p8::Value]>::to_vec)
        .unwrap_or_default();
    let stream = |i: usize| {
        String::from_utf8_lossy(&unhex(
            exec_parts.get(i).and_then(p8::Value::as_str).unwrap_or(""),
        ))
        .into_owned()
    };
    let (stdout, stderr) = (stream(3), stream(4));
    let m1: Vec<&String> = direct
        .pending
        .iter()
        .filter(|(_, m)| m == "M1")
        .map(|(g, _)| g)
        .collect();
    let listed = m1
        .iter()
        .all(|g| stdout.lines().any(|l| l == format!("pending {g} M1")));
    log.emit(
        "pending_gate_before_milestone",
        &execution,
        "the recorded stdout lists every M1 §36 gate without a row as `pending <gate> M1` (at least one), exit 0, and \
         stderr holds no refusal",
        &Run {
            code: exec_parts
                .get(2)
                .and_then(p8::Value::as_int)
                .and_then(|c| i32::try_from(c).ok())
                .unwrap_or(-1),
            stdout: format!("M1 pending gates {m1:?}; listed {listed}"),
            stderr: stderr.clone(),
        },
        !m1.is_empty()
            && listed
            && exec_parts.get(2).and_then(p8::Value::as_int) == Some(0)
            && !stderr.contains("FFOREST-REF-"),
    );

    // 5. `xtask gate closure --milestone M0` over fixture records: Pass, a predeclared NotApplicable with evidence (both
    //    closed), a Fail with a fired kill (open: its fallback is unverified), Pending, Indeterminate, no record and an
    //    unverified Pass (open) in one repository; a NotApplicable without evidence, one without a predeclared
    //    applicability and a Fail with no fired kill each refuse 240 in their own.
    let kept: [(&str, Option<Case>, &str); 7] = [
        ("GATE-CL-1-PASS", Some(Case::new(Verdict::Pass)), "closed"),
        (
            "GATE-CL-2-NA",
            Some(Case {
                evidence: true,
                applicability: true,
                ..Case::new(Verdict::NotApplicable)
            }),
            "closed",
        ),
        (
            "GATE-CL-3-FAIL-KILL",
            Some(Case {
                kill: true,
                ..Case::new(Verdict::Fail)
            }),
            "open",
        ),
        (
            "GATE-CL-4-PENDING",
            Some(Case::new(Verdict::Pending)),
            "open",
        ),
        (
            "GATE-CL-5-INDETERMINATE",
            Some(Case::new(Verdict::Indeterminate)),
            "open",
        ),
        ("GATE-CL-6-NO-RECORD", None, "open"),
        (
            "GATE-CL-7-UNVERIFIED",
            Some(Case::new(Verdict::Pass)),
            "open",
        ),
    ];
    let rows: Vec<gates::GateDef> = kept
        .iter()
        .map(|(g, c, _)| row_for(g, c.unwrap_or(Case::new(Verdict::Pass))))
        .collect();
    let fx = Fixture::new("e2e-kept", &rows);
    for (g, c, _) in &kept {
        if let Some(case) = c {
            let export = fx.make(g, *case);
            if g.ends_with("UNVERIFIED") {
                fx.rewrite(&export, |r| r.n = 2);
            }
        }
    }
    let ran = fx.closure("M0");
    let ls = lines(&ran.stdout).unwrap_or_default();
    let states: Vec<(String, String)> = ls
        .iter()
        .map(|l| {
            (
                field(l, "gate").unwrap_or_default(),
                field(l, "state").unwrap_or_default(),
            )
        })
        .collect();
    let want_states: Vec<(String, String)> = kept
        .iter()
        .map(|(g, _, s)| ((*g).to_owned(), (*s).to_owned()))
        .collect();
    let refused: [(&str, Case, &str); 3] = [
        (
            "na-no-evidence",
            Case {
                applicability: true,
                ..Case::new(Verdict::NotApplicable)
            },
            "NotApplicable without predeclared applicability and evidence",
        ),
        (
            "na-no-applicability",
            Case {
                evidence: true,
                ..Case::new(Verdict::NotApplicable)
            },
            "NotApplicable without predeclared applicability and evidence",
        ),
        (
            "fail-no-kill",
            Case::new(Verdict::Fail),
            "Fail with no fired kill",
        ),
    ];
    let mut refusals = Vec::new();
    for (tag, case, reason) in refused {
        let fx = Fixture::new(&format!("e2e-{tag}"), &[row_for("GATE-CL-R", case)]);
        let id = Fixture::id_of(&fx.make("GATE-CL-R", case));
        let r = fx.closure("M0");
        refusals.push(
            r.code == 8
                && r.stdout.is_empty()
                && r.stderr.contains(&format!(
                    "FFOREST-REF-240 GateRecordRejected: record {id} (GATE-CL-R): {reason}"
                )),
        );
    }
    let mut input = fs::read(fx.repo.join(gates::GATES_TOML)).unwrap_or_default();
    input.extend(ran.stdout.as_bytes());
    log.emit(
        "gate_closure_m0",
        &input,
        "fixture records: exit 0 with one P-8 line per run: Pass closed, predeclared NotApplicable with evidence \
         closed, Fail with a fired kill open (fallback unverified), Pending open, Indeterminate open, no record open, \
         unverified Pass open; NotApplicable without evidence, NotApplicable without predeclared applicability and \
         Fail with no fired kill each exit 8 with FFOREST-REF-240 naming the record",
        &Run {
            code: ran.code,
            stdout: format!("states {states:?}; refusals {refusals:?}"),
            stderr: ran.stderr.clone(),
        },
        ran.code == 0 && states == want_states && refusals.iter().all(|r| *r),
    );

    // 6. Over the checkout, `xtask gate closure --milestone M0` lists GATE-REG-01's (M0, repo) run closed by the new
    //    Pass record.
    let r = gate_e2e::xtask(&[
        "gate".into(),
        "closure".into(),
        "--milestone".into(),
        "M0".into(),
        "--repo".into(),
        root.display().to_string(),
    ]);
    let ls = lines(&r.stdout).unwrap_or_default();
    let reg = line_for(&ls, GATE, "repo");
    let pass = r.code == 0
        && reg.is_some_and(|l| {
            field(l, "state").as_deref() == Some("closed")
                && field(l, "record").as_deref() == Some(id.as_str())
                && field(l, "verdict").as_deref() == Some("Pass")
        });
    log.emit(
        "gate_closure_m0_closes_the_record",
        &export_bytes,
        "exit 0; the GATE-REG-01 M0 repo line is closed by record <id> (Pass)",
        &Run {
            code: r.code,
            stdout: format!(
                "{} lines; GATE-REG-01: {:?}",
                ls.len(),
                reg.map(
                    |l| String::from_utf8(p8::encode(l).unwrap_or_default()).unwrap_or_default()
                )
            ),
            stderr: r.stderr.clone(),
        },
        pass,
    );

    // 7. A check that writes no measurement document refuses 240 and writes no export.
    let blobs_before = gate_e2e::files(&gate_dir.join("blobs")).len();
    let r = gate_e2e::gate_record(&root, GATE, BEAD, &["true"]);
    log.emit(
        "missing_measure_doc_refuses_240",
        b"true",
        "exit 8, FFOREST-REF-240 (no measurement document), still one export and no new blob",
        &r,
        r.code == 8
            && r.stderr.contains("FFOREST-REF-240")
            && r.stderr.contains("no measurement document")
            && gate_e2e::files(&gate_dir).len() == 1
            && gate_e2e::files(&gate_dir.join("blobs")).len() == blobs_before,
    );

    // 8. Metamorphic: the exact re-run at the same commit re-derives the same outputs and measurements digests, so it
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

    // 9. `xtask gate verify` passes on the export.
    let r = gate_e2e::xtask(&["gate".into(), "verify".into(), export.display().to_string()]);
    log.emit(
        "gate_verify_passes",
        &export_bytes,
        "exit 0",
        &r,
        r.code == 0,
    );

    // 10–11. `xtask check-close-reasons` accepts `gate=<id>` closing external_ref BD-026 on a fixture JSONL; the same
    //        reason on another bead's row refuses 240.
    let own = gate_e2e::close_line(&id, GATE, "ff-bd-026-3bi", BEAD);
    let r = gate_e2e::close(&root, &run, &own, "own.jsonl");
    log.emit(
        "close_reason_accepted",
        own.as_bytes(),
        "exit 0: pass ff-bd-026-3bi (BD-026): gate GATE-REG-01 M0 repo run 1 Pass",
        &r,
        r.code == 0
            && r.stdout
                .contains("pass ff-bd-026-3bi (BD-026): gate GATE-REG-01 M0 repo run 1 Pass"),
    );
    let other = gate_e2e::close_line(&id, GATE, "ff-bd-025-41p", "BD-025");
    let r = gate_e2e::close(&root, &run, &other, "other.jsonl");
    log.emit(
        "close_reason_wrong_bead_refuses_240",
        other.as_bytes(),
        "exit 8: FFOREST-REF-240 GateRecordRejected naming ff-bd-025-41p (BD-025)",
        &r,
        r.code == 8
            && r.stderr
                .contains("FFOREST-REF-240 GateRecordRejected: ff-bd-025-41p (BD-025): "),
    );

    log.finish();
    let _ = fs::remove_dir_all(&run);
}
