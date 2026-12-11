//! Pure stdin/stdout K1 probe backing `e2e/wp05_gate_roll.sh` (`BD-165`, §14.8 `GATE-GROW-ROLL-01`).
//! ZERO filesystem or environment access (K1 `s0k-io` capability discipline).
//!
//! Reads a single case name on stdin:
//! `worlds-100 | planted-harvest | planted-mortality-reclass | planted-double-booked | superseding | control-701`.

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, StandId};
use fforest_core::time::{CivilDate, ForestTime};
use fforest_core::units::{ExactQty, ProductClass};
use fforest_growth::inventory::AgeProductCell;
use fforest_growth::inventory::rollforward::gate::{
    evaluate_control_c1, evaluate_planted_p1, evaluate_planted_p2, evaluate_planted_p3,
    run_gate_roll,
};
use fforest_growth::inventory::rollforward::{
    CellWitness, HarvestBooking, ROLLFORWARD_SCALE, ROLLFORWARD_SCALE_FACTOR, UNIT_ACRE,
    UNIT_ROLLFORWARD_VOLUME, conservation_check, roll_forward, verify_commit,
};
use fforest_growth::state::Period;
use std::io::{self, Read};
use std::process::ExitCode;

fn ts(year: i32, month: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, month, day).expect("valid date"), 0)
        .expect("representable time")
}

fn q_units(units: i128) -> ExactQty {
    ExactQty::new(
        units * ROLLFORWARD_SCALE_FACTOR,
        ROLLFORWARD_SCALE,
        UNIT_ROLLFORWARD_VOLUME,
    )
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read stdin");
        return ExitCode::from(2);
    }
    let case = input.trim();

    match case {
        "worlds-100" => match run_gate_roll(100) {
            Ok(rep) => match rep.to_p8_results_json() {
                Ok(json) => {
                    println!("{json}");
                    if rep.identities_passed == 100 && rep.planted_passed == 3 && rep.control_c1.passed {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(1)
                    }
                }
                Err(e) => {
                    eprintln!("encode failed: {e}");
                    ExitCode::from(1)
                }
            },
            Err(e) => {
                eprintln!("worlds-100 failed: {e}");
                ExitCode::from(e.exit().0)
            }
        },
        "planted-harvest" => match evaluate_planted_p1() {
            Ok(out) => {
                let doc = obj([
                    ("case", Value::str(out.case_name)),
                    ("exit_code", u64::from(out.exit_code).to_value()),
                    ("passed", out.passed.to_value()),
                    ("refusal_code", u64::from(out.refusal_code).to_value()),
                ]);
                println!("{}", String::from_utf8_lossy(&canonical::encode(&doc).unwrap()));
                ExitCode::from(out.exit_code)
            }
            Err(e) => {
                eprintln!("planted-harvest error: {e}");
                ExitCode::from(e.exit().0)
            }
        },
        "planted-mortality-reclass" => match evaluate_planted_p2() {
            Ok(out) => {
                let doc = obj([
                    ("case", Value::str(out.case_name)),
                    ("exit_code", u64::from(out.exit_code).to_value()),
                    ("passed", out.passed.to_value()),
                    ("refusal_code", u64::from(out.refusal_code).to_value()),
                    ("residual_count", (out.residuals.len() as u64).to_value()),
                ]);
                println!("{}", String::from_utf8_lossy(&canonical::encode(&doc).unwrap()));
                ExitCode::from(out.exit_code)
            }
            Err(e) => {
                eprintln!("planted-mortality-reclass error: {e}");
                ExitCode::from(e.exit().0)
            }
        },
        "planted-double-booked" => match evaluate_planted_p3() {
            Ok(out) => {
                let doc = obj([
                    ("case", Value::str(out.case_name)),
                    ("exit_code", u64::from(out.exit_code).to_value()),
                    ("passed", out.passed.to_value()),
                    ("refusal_code", u64::from(out.refusal_code).to_value()),
                ]);
                println!("{}", String::from_utf8_lossy(&canonical::encode(&doc).unwrap()));
                ExitCode::from(out.exit_code)
            }
            Err(e) => {
                eprintln!("planted-double-booked error: {e}");
                ExitCode::from(e.exit().0)
            }
        },
        "superseding" => {
            let p = Period::new(ts(2026, 1, 1), 1).expect("period");
            let saw = AgeProductCell::new(
                StandId::new("GATE-SUP").expect("stand"),
                4,
                ProductClass::Sawlog,
            )
            .expect("cell");
            let cw = CellWitness {
                cell: saw.clone(),
                period: p,
                w: [1000.0, 80.0, 20.0, 250.0, 0.0, 0.0, 810.0],
            };
            let s1 = Digest32::derive("GATE-GROW-ROLL-01/v1/superseding", b"b1");
            let s2 = Digest32::derive("GATE-GROW-ROLL-01/v1/superseding", b"b2");
            let h1 = HarvestBooking {
                cell: saw.clone(),
                at: ts(2026, 5, 1),
                quantity: q_units(300),
                source: s1,
                supersedes: None,
            };
            let h2 = HarvestBooking {
                cell: saw,
                at: ts(2026, 5, 15),
                quantity: q_units(250),
                source: s2,
                supersedes: Some(s1),
            };
            if let Err(e) = conservation_check(std::slice::from_ref(&cw)) {
                eprintln!("superseding conservation error: {e}");
                return ExitCode::from(e.exit().0);
            }
            let (rows, _) =
                match roll_forward(&[], &[cw], ExactQty::new(1, 0, UNIT_ACRE), &[h1, h2], &[], &[]) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("superseding roll_forward error: {e}");
                        return ExitCode::from(e.exit().0);
                    }
                };
            match verify_commit(&rows) {
                Ok(()) => {
                    let doc = obj([
                        ("case", Value::str("superseding")),
                        ("exit_code", 0u64.to_value()),
                        ("harvest_mantissa", Value::str(rows[0].harvest.mantissa.to_string())),
                        ("passed", true.to_value()),
                    ]);
                    println!("{}", String::from_utf8_lossy(&canonical::encode(&doc).unwrap()));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("superseding verify_commit error: {e}");
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "control-701" => match evaluate_control_c1() {
            Ok(out) => {
                let doc = obj([
                    ("case", Value::str(out.case_name)),
                    ("exit_code", u64::from(out.exit_code).to_value()),
                    ("passed", out.passed.to_value()),
                    ("refusal_code", u64::from(out.refusal_code).to_value()),
                ]);
                println!("{}", String::from_utf8_lossy(&canonical::encode(&doc).unwrap()));
                ExitCode::from(out.exit_code)
            }
            Err(e) => {
                eprintln!("control-701 error: {e}");
                ExitCode::from(e.exit().0)
            }
        },
        other => {
            eprintln!("unknown gate_roll_probe case `{other}`");
            ExitCode::from(2)
        }
    }
}
