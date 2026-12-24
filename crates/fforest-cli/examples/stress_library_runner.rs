//! E2E runner for `ff-wp-11-a07.1` (`BD-908`): named stress-scenario library &
//! cross-participant margin-incidence report (`e2e/stress_library.sh`).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use fforest_core::canonical::{self, Value};
use fforest_market::market::stress_library::{
    Fs1FixtureBasket, MechanismCatalog, StressScenarioLibrary, evaluate_stress_scenario,
};

const DRAW_KEY: [u8; 32] = [0x42; 32];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: stress_library_runner <ndjson_log> <ts> [--planted-sign-fail]");
        return ExitCode::from(2);
    }
    let log_path = PathBuf::from(&args[1]);
    let ts = &args[2];
    let planted_fail = args.iter().any(|a| a == "--planted-sign-fail");

    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let library = StressScenarioLibrary::m2_default();
    let catalog = MechanismCatalog::m2_default();
    let basket = Fs1FixtureBasket::sabine_pine_fixture();

    let mut failures = 0u32;
    let mut file = match OpenOptions::new().create(true).append(true).open(&log_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("failed to open {}: {e}", log_path.display());
            return ExitCode::from(5);
        }
    };

    for sc in &library.scenarios {
        let mut report = match evaluate_stress_scenario(&library, &catalog, &basket, &sc.id, &DRAW_KEY) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("scenario {} failed: {e}", sc.id);
                return ExitCode::from(8);
            }
        };
        if planted_fail && sc.id == "lumber_panel_rally" {
            // Planted negative control: corrupt one sign check to verify harness exits 8.
            if let Some(first) = report.sign_checks.first_mut() {
                first.passed = false;
                first.detail = "planted_sign_check_failure".to_owned();
            }
        }
        let ok = report.all_sign_checks_passed();
        if !ok {
            failures += 1;
        }
        let deltas: Vec<Value> = report
            .rows
            .iter()
            .map(|r| {
                canonical::obj([
                    ("annual_cash_delta_cents", Value::Int(i128::from(r.annual_cash_delta_cents))),
                    ("margin_delta_cents_per_ton", Value::Int(i128::from(r.margin_delta_cents_per_ton))),
                    ("participant", Value::str(r.participant.as_str())),
                ])
            })
            .collect();
        let checks: Vec<Value> = report
            .sign_checks
            .iter()
            .map(|c| {
                canonical::obj([
                    ("detail", Value::str(&c.detail)),
                    ("name", Value::str(&c.name)),
                    ("passed", Value::Bool(c.passed)),
                ])
            })
            .collect();
        let row = canonical::obj([
            ("bead", Value::str("ff-wp-11-a07.1")),
            ("binding_stage", Value::str(report.binding_stage.as_str())),
            ("deliverable_supply_tons", Value::Int(i128::from(report.deliverable_supply_tons))),
            ("edition", Value::str(&report.edition)),
            ("evidence_class", Value::str("ModelledUncalibrated")),
            ("exit_code", Value::Int(if ok { 0 } else { 8 })),
            ("input_digest", Value::str(report.input_digest.to_hex())),
            ("keyed_draw_digest", Value::str(report.keyed_draw_digest.to_hex())),
            ("participant_deltas", Value::Array(deltas)),
            ("pulpwood_outlet_state", Value::str(report.pulpwood_outlet_state.as_label())),
            ("scenario_id", Value::str(&report.scenario_id)),
            ("sign_checks", Value::Array(checks)),
            ("ts", Value::str(ts)),
            ("verdict", Value::str(if ok { "pass" } else { "fail" })),
        ]);
        let mut line = canonical::encode(&row).expect("canonical P-8 encode");
        line.push(b'\n');
        if let Err(e) = file.write_all(&line) {
            eprintln!("write error: {e}");
            return ExitCode::from(5);
        }
    }

    if failures > 0 {
        eprintln!("FAIL: stress_library ({failures} scenario sign-check failures)");
        return ExitCode::from(8);
    }
    println!(
        "PASS: stress_library (7/7 scenarios exact, edition={})",
        library.edition
    );
    ExitCode::SUCCESS
}
