//! Pure stdin/stdout K2 probe backing `e2e/regime_legal.sh` (`BD-182`, `GATE-REG-LEGAL-01`).
//! ZERO filesystem or environment access (K2 `s0k-io` capability discipline).
//!
//! Reads a single command on stdin:
//! `all-60 | killed-library | spec:<spec_id>`.

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_market::regime::admission::LegalityFamily;
use fforest_market::regime::gate_legal::fixtures::load_dispositions;
use fforest_market::regime::gate_legal::{
    LegalGateVerdict, SpecEvaluation, evaluate_row, gate_card_set, gate_sim_world,
    load_gate_editions, run_gate_reg_legal, run_killed_family_check,
    verify_synthetic_edition_bindings,
};
use std::io::{self, Read};
use std::process::ExitCode;

fn encode_eval_line(ev: &SpecEvaluation) -> String {
    let doc = obj([
        ("bead", Value::str("BD-182")),
        ("exit_code", u64::from(ev.exit_code).to_value()),
        ("expected", Value::str(&ev.expected)),
        ("family", Value::str(ev.family.as_str())),
        ("input_sha256", Value::str(ev.input_sha256.to_hex())),
        ("observed", Value::str(&ev.observed)),
        ("rule_text_locator", Value::str(&ev.rule_text_locator)),
        ("step", Value::str(&ev.spec_id)),
        ("verdict", Value::str(ev.verdict_str())),
    ]);
    let bytes = canonical::encode(&doc).expect("canonical eval line");
    String::from_utf8(bytes).expect("utf8 eval line")
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("regime_legal_probe: failed to read stdin");
        return ExitCode::from(2);
    }
    let cmd = input.trim();

    if cmd == "all-60" {
        if let Err(err) = verify_synthetic_edition_bindings() {
            eprintln!("regime_legal_probe: edition binding error: {err}");
            return ExitCode::from(err.exit().0);
        }
        let report = match run_gate_reg_legal() {
            Ok(r) => r,
            Err(err) => {
                eprintln!("regime_legal_probe: gate error: {err}");
                return ExitCode::from(err.exit().0);
            }
        };
        for ev in &report.evaluations {
            println!("{}", encode_eval_line(ev));
        }
        if report.verdict == LegalGateVerdict::Pass && report.matched_specs == 60 {
            return ExitCode::SUCCESS;
        }
        return ExitCode::from(3);
    }

    if cmd == "killed-library" {
        let cases = [
            (LegalityFamily::Order, "order_legal_01", "order_legal_02"),
            (LegalityFamily::Age, "age_legal_01", "age_legal_02"),
            (
                LegalityFamily::RegenerationWindow,
                "regen_legal_01",
                "regen_legal_02",
            ),
            (
                LegalityFamily::MissingLawfulExitOrWaste,
                "mandatory_legal_03",
                "mandatory_legal_04",
            ),
            (
                LegalityFamily::TriggerObservability,
                "trigger_legal_01",
                "trigger_legal_02",
            ),
            (LegalityFamily::MissingCard, "card_legal_04", "card_legal_01"),
        ];
        for (fam, in_id, out_id) in cases {
            if let Err(err) = run_killed_family_check(fam, in_id, out_id) {
                eprintln!(
                    "regime_legal_probe: killed-library failed for {}: {err}",
                    fam.as_str()
                );
                return ExitCode::from(err.exit().0);
            }
        }
        let summary = obj([
            ("bead", Value::str("BD-182")),
            ("exit_code", 0u64.to_value()),
            ("expected", Value::str("6/6 families locked to reviewed library")),
            ("observed", Value::str("6/6 families locked to reviewed library")),
            ("step", Value::str("killed-library")),
            ("verdict", Value::str("PASS")),
        ]);
        let bytes = canonical::encode(&summary).expect("encode summary");
        println!("{}", String::from_utf8(bytes).expect("utf8 summary"));
        return ExitCode::SUCCESS;
    }

    if let Some(spec_id) = cmd.strip_prefix("spec:") {
        let table = match load_dispositions() {
            Ok(t) => t,
            Err(err) => {
                eprintln!("regime_legal_probe: load_dispositions failed: {err}");
                return ExitCode::from(err.exit().0);
            }
        };
        let Some(row) = table.specs.iter().find(|r| r.spec_id == spec_id) else {
            eprintln!("regime_legal_probe: unknown spec `{spec_id}`");
            return ExitCode::from(2);
        };
        let world = gate_sim_world().expect("sim world");
        let editions = load_gate_editions().expect("gate editions");
        let cards = gate_card_set().expect("gate cards");
        match evaluate_row(row, &world, &editions, &cards) {
            Ok(ev) => {
                println!("{}", encode_eval_line(&ev));
                return ExitCode::from(ev.exit_code);
            }
            Err(err) => {
                eprintln!("regime_legal_probe: evaluate_row failed: {err}");
                return ExitCode::from(err.exit().0);
            }
        }
    }

    eprintln!("regime_legal_probe: unknown command `{cmd}`");
    ExitCode::from(2)
}
