//! Layer-T witness enforcement & CLI probe driver for `BD-735` (`FMT-ADVCASE-1`, §35.5, §36.1).
//!
//! Lives under `fforest-verify::gates` (respecting the registered `gates -> testpit` T-layer edge
//! in `registries/layers.toml` with zero back-edge from `testpit` to `gates`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use super::{GateRegistry, MemGateEvidence, OpenReason, RunState, project_closure, revalidate_record};
use crate::testpit::adversarial::{list_case_keys, matrix, replay, verify_case_dir};
use fforest_core::assurance::{
    ADVCASE_NAMED_REGRESSIONS, AdvVerdict, AdvVerdictOutcome, AdversarialCase, FMT_ADVCASE_DOMAIN,
    FMT_GATEREC_DOMAIN, GateDef, GateMeasurementRecord, GitObjectId, Verdict, advcase_blob_digest,
    advcase_domain_digest, advcase_generator_digest,
};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::evidence_outcome::{
    BandEvidence, EvidenceOutcome, KILL_ASSESSMENT_DOMAIN, KillAssessment, SUPPORT_DOMAIN,
    classify, default_practical_band,
};
use fforest_core::ids::{
    BeadId, Digest32, GateId, HostId, KillId, Milestone, PersonId, Principal, RoleId,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{REF_218, REF_240, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::units::{Interval, Ratio};

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("built-in 218")
}

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("built-in 240")
}

/// Synthetic M1 `ClaimType::KnownAnswer` gate fixture for BD-270 witness & `InvalidMechanism` tests.
pub struct WitnessProbeFixture {
    pub src: MemGateEvidence,
    pub defs: GateRegistry,
    pub record_id: Digest32,
}

pub fn build_m1_witness_probe_fixture(
    results: &[(&str, &str, bool)],
    with_invalid_mechanism: bool,
) -> WitnessProbeFixture {
    let gate_id = GateId::new("GATE-ADV-PROBE-01").expect("gate id");
    let kill_id = KillId::new("KILL-ADV-PROBE-1").expect("kill id");
    let def_toml = "[[gate]]\nid = \"GATE-ADV-PROBE-01\"\nclaim = \"KnownAnswer\"\nowner = \"35.5\"\nthreshold = \"exact\"\narms = [\"KILL-ADV-PROBE-1\"]\noperating_curve = []\n[[gate.runs]]\nmilestone = \"M1\"\nscope = \"adv-suite\"\n";
    let defs =
        GateRegistry::parse("registries/gates.toml", def_toml.as_bytes()).expect("parse defs");
    let def_row: &GateDef = defs.get(&gate_id).expect("def row");
    let def_digest = def_row.definition_digest().expect("def digest");

    let commit = GitObjectId::parse(&"ab".repeat(20)).expect("commit");
    let tree = GitObjectId::parse(&"cd".repeat(20)).expect("tree");
    let cargo_lock = b"# lock\nversion = 4\n".to_vec();
    let cargo_lock_b3 = Digest32(hash_bytes(&cargo_lock).0);
    let cargo_lock_sha = sha256(&cargo_lock);
    let xtask_sha = sha256(b"xtask-binary-fixture");

    let argv = vec!["xtask".to_owned(), "adv-probe".to_owned()];
    let exec_doc = Value::Array(vec![
        Value::str("execution"),
        argv.to_value(),
        0i32.to_value(),
        Value::str(""),
        Value::str(""),
    ]);
    let exec_bytes = canonical::encode(&exec_doc).expect("exec p8");
    let outputs_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &exec_bytes);

    let meas_results: Vec<Value> = results
        .iter()
        .map(|(k, v, met)| Value::Array(vec![Value::str(*k), Value::str(*v), met.to_value()]))
        .collect();
    let meas_doc = Value::Array(vec![
        Value::str("measurements"),
        Value::Array(vec![Value::Array(vec![
            Value::str("Cargo.lock"),
            cargo_lock_b3.to_value(),
        ])]),
        Value::Array(vec![]),
        Value::Array(vec![]),
        Value::Array(meas_results),
    ]);
    let meas_bytes = canonical::encode(&meas_doc).expect("meas p8");
    let meas_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &meas_bytes);

    let mut src = MemGateEvidence::default();
    src.commits
        .insert(commit, (tree, def_toml.as_bytes().to_vec()));
    src.blobs
        .insert((gate_id.clone(), outputs_digest.to_hex()), exec_bytes);
    src.blobs
        .insert((gate_id.clone(), meas_digest.to_hex()), meas_bytes);
    src.blobs
        .insert((gate_id.clone(), cargo_lock_b3.to_hex()), cargo_lock);

    let mut dispositions = Vec::new();
    if with_invalid_mechanism {
        let support = BandEvidence {
            interval: Interval::new(
                Ratio::new(3, 50).expect("3/50"),
                Ratio::new(1, 10).expect("1/10"),
            )
            .expect("interval"),
            band: default_practical_band(),
            controls_usable: true,
            mechanism_valid: false,
            data_available: true,
        };
        let support_bytes = canonical::to_bytes(&support).expect("support p8");
        let support_digest = Digest32::derive(SUPPORT_DOMAIN, &support_bytes);
        let outcome = classify(&support);
        assert_eq!(outcome, EvidenceOutcome::InvalidMechanism);
        let ka = KillAssessment {
            kill: kill_id.clone(),
            outcome,
            support: support_digest,
            material_band: None,
            additional_evidence_cost: None,
            research_option_value: None,
            disposition: Digest32([0x99; 32]),
            reentry: None,
        };
        let ka_bytes = canonical::to_bytes(&ka).expect("ka p8");
        let ka_digest = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &ka_bytes);
        src.blobs
            .insert((gate_id.clone(), support_digest.to_hex()), support_bytes);
        src.blobs
            .insert((gate_id.clone(), ka_digest.to_hex()), ka_bytes);
        dispositions.push((kill_id, ka_digest));
    }

    let rec = GateMeasurementRecord {
        gate: gate_id,
        definition: def_digest,
        scope: "adv-suite".into(),
        milestone: Milestone::M1,
        run: 1,
        alpha_run: None,
        command: argv,
        exit_code: 0,
        inputs: vec![cargo_lock_b3],
        outputs: outputs_digest,
        commit,
        tree,
        xtask_sha256: xtask_sha,
        cargo_lock_sha256: cargo_lock_sha,
        host: HostId::new("hz2").expect("host"),
        measurements: meas_digest,
        n: 20,
        n_eff: None,
        synthetic: false,
        verdict: Verdict::Pass,
        applicability_evidence: None,
        dispositions,
        bead: BeadId::new("BD-735").expect("bead"),
    };
    let rec_bytes = rec.to_p8().expect("rec p8");
    let rec_id = GateMeasurementRecord::id_of_bytes(&rec_bytes);
    src.records.insert(rec_id, (rec_bytes, None));

    WitnessProbeFixture {
        src,
        defs,
        record_id: rec_id,
    }
}

/// Summary of verifying BD-270 witness & `InvalidMechanism` enforcement against `adv_root`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WitnessRuleSummary {
    pub missing_witness_refused_240: bool,
    pub valid_case_passed: bool,
    pub failed_counterexample_refused_240: bool,
    pub invalid_mechanism_blocks_closure: bool,
}

/// Run the four §35.5 / §36.1 witness checks through BD-270 (`crate::gates`):
/// 1. Missing witness on a new M1 assurance `Pass` refuses `240`;
/// 2. Valid frozen `KA-ADV-TIED` case with matching domain & `Pass` verdict passes;
/// 3. Case whose verdict is `Counterexample` (failed admissible counterexample) refuses `240`;
/// 4. `InvalidMechanism` kill assessment suspends closure (`OpenReason::InvalidMechanism`).
pub fn verify_witness_rules(adv_root: &Path) -> Result<WitnessRuleSummary, Refusal> {
    let fx_missing = build_m1_witness_probe_fixture(&[], false);
    let missing_witness_refused_240 = matches!(
        revalidate_record(&fx_missing.src, &fx_missing.defs, fx_missing.record_id),
        Err(ref e) if e.code() == REF_240
    );

    let tied_dir = adv_root.join("KA-ADV-TIED");
    let tied_case_bytes =
        fs::read(tied_dir.join("case.json")).map_err(|_| r240("adversarial.witness.read_case"))?;
    let tied_case = AdversarialCase::from_p8(&tied_case_bytes)
        .map_err(|_| r218("adversarial.witness.case_p8"))?;
    let tied_expected_bytes = fs::read(tied_dir.join("expected.json"))
        .map_err(|_| r240("adversarial.witness.read_expected"))?;
    let tied_expected_val = canonical::decode(&tied_expected_bytes)
        .map_err(|_| r218("adversarial.witness.expected_p8"))?;
    let tied_verdict_bytes = canonical::encode(
        tied_expected_val
            .get("verdict")
            .ok_or_else(|| r218("adversarial.witness.verdict_missing"))?,
    )
    .map_err(|_| r218("adversarial.witness.verdict_p8"))?;

    let dom_hex = tied_case.domain.to_hex();
    let mut fx_ok = build_m1_witness_probe_fixture(
        &[
            ("advcase_domain", &dom_hex, true),
            ("advcase_witness", "KA-ADV-TIED", true),
        ],
        false,
    );
    fx_ok
        .src
        .advcases
        .insert("KA-ADV-TIED".into(), tied_case_bytes.clone());
    fx_ok
        .src
        .advcase_verdicts
        .insert("KA-ADV-TIED".into(), tied_verdict_bytes);
    let valid_case_passed =
        revalidate_record(&fx_ok.src, &fx_ok.defs, fx_ok.record_id).is_ok();

    let bad_verdict = AdvVerdict {
        outcome: AdvVerdictOutcome::Counterexample,
        observed: Value::str("admissible counterexample disproved candidate"),
    };
    let bad_verdict_bytes = bad_verdict
        .to_p8()
        .map_err(|_| r218("adversarial.witness.bad_verdict"))?;
    let bad_domain_bytes = br#"{"mechanism":"planted-counterexample"}"#;
    let bad_domain = advcase_domain_digest(bad_domain_bytes);
    let bad_case = AdversarialCase {
        key: "KA-ADV-COUNTEREXAMPLE-01".into(),
        domain: bad_domain,
        assumptions: vec!["drift-rank-exchangeability".into()],
        failure_mode: "discrete atoms and ties".into(),
        generator: advcase_generator_digest(b"{}"),
        input: advcase_blob_digest(b"raw"),
        minimized: advcase_blob_digest(b"min"),
        expected: advcase_blob_digest(b"{}"),
        verdict: advcase_blob_digest(&bad_verdict_bytes),
        reviewer: Principal::Human {
            person: PersonId::new("adv-reviewer-independent").expect("person"),
            role: RoleId::new("independent-reviewer").expect("role"),
        },
    };
    let bad_case_bytes = bad_case
        .to_p8()
        .map_err(|_| r218("adversarial.witness.bad_case"))?;
    let bad_dom_hex = bad_domain.to_hex();
    let mut fx_ce = build_m1_witness_probe_fixture(
        &[
            ("advcase_domain", &bad_dom_hex, true),
            ("advcase_witness", "KA-ADV-COUNTEREXAMPLE-01", true),
        ],
        false,
    );
    fx_ce
        .src
        .advcases
        .insert("KA-ADV-COUNTEREXAMPLE-01".into(), bad_case_bytes);
    fx_ce
        .src
        .advcase_verdicts
        .insert("KA-ADV-COUNTEREXAMPLE-01".into(), bad_verdict_bytes);
    let failed_counterexample_refused_240 = matches!(
        revalidate_record(&fx_ce.src, &fx_ce.defs, fx_ce.record_id),
        Err(ref e) if e.code() == REF_240
    );

    let mut fx_im = build_m1_witness_probe_fixture(
        &[
            ("advcase_domain", &dom_hex, true),
            ("advcase_witness", "KA-ADV-TIED", true),
        ],
        true,
    );
    fx_im
        .src
        .advcases
        .insert("KA-ADV-TIED".into(), tied_case_bytes);
    let closure = project_closure(&fx_im.src, &fx_im.defs, Milestone::M1)?;
    let invalid_mechanism_blocks_closure = closure.iter().any(|(g, r, st)| {
        g.as_str() == "GATE-ADV-PROBE-01"
            && r.scope == "adv-suite"
            && *st
                == RunState::Open {
                    reason: OpenReason::InvalidMechanism,
                }
    });

    debug_assert_eq!(FMT_ADVCASE_DOMAIN, "FMT-ADVCASE-1");

    Ok(WitnessRuleSummary {
        missing_witness_refused_240,
        valid_case_passed,
        failed_counterexample_refused_240,
        invalid_mechanism_blocks_closure,
    })
}

/// CLI entrypoint for `examples/adversarial_probe.rs` (`BD-735`, `e2e/wp08_adversarial.sh`):
/// supports `matrix`, `verify`, `replay`, `gaps`, `witness-check`, and `witness-missing`.
pub fn run_probe_cli() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(verb) = args.first().map(String::as_str) else {
        eprintln!(
            "usage: adversarial_probe <matrix|verify|replay|gaps|witness-check|witness-missing>"
        );
        return ExitCode::from(2);
    };
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let adv_root = manifest_dir.join("tests/fixtures/adv");
    let issues_path = manifest_dir.join("../../.beads/issues.jsonl");
    let issues_jsonl = fs::read(&issues_path).unwrap_or_default();

    match verb {
        "matrix" => {
            let Ok(cells) = matrix::load_matrix(&adv_root.join("matrix.json")) else {
                eprintln!("FFOREST-REF-218: failed to load matrix.json");
                return ExitCode::from(8);
            };
            let Ok(keys) = list_case_keys(&adv_root) else {
                eprintln!("FFOREST-REF-218: failed to list adv case directories");
                return ExitCode::from(8);
            };
            match matrix::validate_matrix(&cells, &keys) {
                Ok(summary) => {
                    println!(
                        "matrix ok total_cells={} covered={} untested={} infeasible={} pending_crosscheck={}",
                        summary.total_cells,
                        summary.covered_cells,
                        summary.untested_gaps.len(),
                        summary.infeasible_cells.len(),
                        summary.pending_producer_crosschecks.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "verify" => {
            for key in ADVCASE_NAMED_REGRESSIONS {
                match verify_case_dir(&adv_root, key, &issues_jsonl) {
                    Ok(v) => {
                        println!(
                            "verified key={} case_id={} domain={} outcome={}",
                            v.case.key,
                            v.case_id.to_hex(),
                            v.case.domain.to_hex(),
                            v.verdict.outcome.as_str()
                        );
                    }
                    Err(err) => {
                        eprintln!("verify {key} failed: {err}");
                        return ExitCode::from(err.exit().0);
                    }
                }
            }
            ExitCode::SUCCESS
        }
        "replay" => {
            let tied_min = match fs::read(adv_root.join("KA-ADV-TIED/minimized.bin")) {
                Ok(b) => b,
                Err(_) => return ExitCode::from(8),
            };
            let tied = match replay::replay_ka_adv_tied(&tied_min) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("replay TIED failed: {e}");
                    return ExitCode::from(e.exit().0);
                }
            };
            if tied.crossed_at_20 || tied.final_lo_at_20 != 1 || tied.final_hi_at_20 != 20 {
                eprintln!("replay TIED discriminator failed: {tied:?}");
                return ExitCode::from(8);
            }
            let moist_min = match fs::read(adv_root.join("KA-ADV-MOISTURE/minimized.bin")) {
                Ok(b) => b,
                Err(_) => return ExitCode::from(8),
            };
            let moist = match replay::replay_ka_adv_moisture(&moist_min) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("replay MOISTURE failed: {e}");
                    return ExitCode::from(e.exit().0);
                }
            };
            println!(
                "replay ok tied_crossed_at_20={} tied_tie_range=[{},{}] moisture_dry=[{},{}] affine_half_width={:?}",
                tied.crossed_at_20,
                tied.final_lo_at_20,
                tied.final_hi_at_20,
                moist.dry_lo,
                moist.dry_hi,
                moist.affine_half_width
            );
            ExitCode::SUCCESS
        }
        "gaps" => {
            let Ok(cells) = matrix::load_matrix(&adv_root.join("matrix.json")) else {
                return ExitCode::from(8);
            };
            let mut counts = BTreeMap::new();
            counts.insert(
                (
                    "drift-rank-exchangeability".to_owned(),
                    "discrete atoms and ties".to_owned(),
                ),
                400u64,
            );
            let report = matrix::render_gap_report(&cells, &counts);
            print!("{report}");
            ExitCode::SUCCESS
        }
        "witness-check" => match verify_witness_rules(&adv_root) {
            Ok(s)
                if s.missing_witness_refused_240
                    && s.valid_case_passed
                    && s.failed_counterexample_refused_240
                    && s.invalid_mechanism_blocks_closure =>
            {
                println!(
                    "witness-check ok missing_240=true valid_pass=true failed_ce_240=true invalid_mechanism_blocks=true"
                );
                ExitCode::SUCCESS
            }
            Ok(s) => {
                eprintln!("witness-check failed: {s:?}");
                ExitCode::from(8)
            }
            Err(e) => {
                eprintln!("witness-check error: {e}");
                ExitCode::from(e.exit().0)
            }
        },
        "witness-missing" => {
            let fx = build_m1_witness_probe_fixture(&[], false);
            match revalidate_record(&fx.src, &fx.defs, fx.record_id) {
                Ok(_) => {
                    eprintln!("UNEXPECTED PASS on missing witness");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{} (exit {})", e.code(), e.exit().0);
                    if e.code() == REF_240 {
                        ExitCode::from(8)
                    } else {
                        ExitCode::from(e.exit().0)
                    }
                }
            }
        }
        _ => {
            eprintln!("unknown verb `{verb}`");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adv_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/adv")
    }

    #[test]
    fn new_assurance_without_witness_cannot_pass() {
        let s = verify_witness_rules(&adv_root()).expect("witness rules");
        assert!(s.missing_witness_refused_240);
        assert!(s.valid_case_passed);
    }

    #[test]
    fn failed_counterexample_blocks_pass() {
        let s = verify_witness_rules(&adv_root()).expect("witness rules");
        assert!(s.failed_counterexample_refused_240);
    }

    #[test]
    fn counterexample_records_invalid_mechanism() {
        let s = verify_witness_rules(&adv_root()).expect("witness rules");
        assert!(s.invalid_mechanism_blocks_closure);
    }
}
