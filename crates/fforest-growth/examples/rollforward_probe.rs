//! Pure stdin/stdout K1 probe backing `e2e/wp05_rollforward.sh` (`BD-164`, ADR-GROW-08).
//! ZERO filesystem or environment access (K1 `s0k-io` capability discipline).
//!
//! Reads a single case name on stdin:
//! `identity | unbooked-harvest | duplicate-booking | residual-701 | reclass | class-move | drain-table`.

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, StandId};
use fforest_core::time::{CivilDate, ForestTime};
use fforest_core::units::{ExactQty, ProductClass};
use fforest_growth::inventory::AgeProductCell;
use fforest_growth::inventory::rollforward::{
    CellWitness, HarvestBooking, ROLLFORWARD_SCALE, ROLLFORWARD_SCALE_FACTOR, RollForward,
    UNIT_ACRE, UNIT_ROLLFORWARD_VOLUME, conservation_check, drain_by_age_product, roll_forward,
    verify_commit,
};
use fforest_growth::state::Period;
use std::io::{self, Read};
use std::process::ExitCode;

fn ts(year: i32, month: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, month, day).expect("valid date"), 0)
        .expect("representable time")
}

fn cell(stand: &str, age_class: u8, product: ProductClass) -> AgeProductCell {
    AgeProductCell::new(StandId::new(stand).expect("stand"), age_class, product).expect("cell")
}

fn q_units(units: i128) -> ExactQty {
    ExactQty::new(
        units * ROLLFORWARD_SCALE_FACTOR,
        ROLLFORWARD_SCALE,
        UNIT_ROLLFORWARD_VOLUME,
    )
}

fn acres_one() -> ExactQty {
    ExactQty::new(1, 0, UNIT_ACRE)
}

fn digest(tag: &str) -> Digest32 {
    Digest32::derive("BD-164/probe", tag.as_bytes())
}

fn emit_ok(step: &str, detail: &str) -> ExitCode {
    let out = obj([
        ("detail", Value::str(detail)),
        ("exit_code", 0u64.to_value()),
        ("refusal_code", Value::Null),
        ("step", Value::str(step)),
    ]);
    let bytes = canonical::encode(&out).expect("encode ok");
    println!("{}", String::from_utf8_lossy(&bytes));
    ExitCode::SUCCESS
}

fn emit_refusal(step: &str, err: &fforest_core::refusal::Refusal) -> ExitCode {
    let out = obj([
        ("exit_code", u64::from(err.exit().0).to_value()),
        ("locator", Value::str(err.where_().as_str())),
        ("refusal_code", u64::from(err.code().0).to_value()),
        ("step", Value::str(step)),
    ]);
    let bytes = canonical::encode(&out).expect("encode refusal");
    println!("{}", String::from_utf8_lossy(&bytes));
    ExitCode::from(err.exit().0)
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read stdin");
        return ExitCode::from(2);
    }
    let case = input.trim();
    let p = Period::new(ts(2026, 1, 1), 1).expect("period");

    match case {
        "identity" => {
            let c = cell("RF-IDENT", 4, ProductClass::Sawlog);
            let cw = CellWitness {
                cell: c.clone(),
                period: p,
                w: [1000.0, 120.0, 20.0, 150.0, 0.0, 0.0, 950.0],
            };
            let hb = HarvestBooking {
                cell: c,
                at: ts(2026, 6, 1),
                quantity: q_units(150),
                source: digest("ident-h1"),
                supersedes: None,
            };
            if let Err(e) = conservation_check(std::slice::from_ref(&cw)) {
                return emit_refusal(case, &e);
            }
            let (rows, recs) = match roll_forward(&[], &[cw], acres_one(), &[hb], &[], &[]) {
                Ok(v) => v,
                Err(e) => return emit_refusal(case, &e),
            };
            match verify_commit(&rows) {
                Ok(()) => emit_ok(
                    case,
                    &format!("rows={} rounding_records={}", rows.len(), recs.len()),
                ),
                Err(e) => emit_refusal(case, &e),
            }
        }
        "unbooked-harvest" => {
            let c = cell("RF-UNBOOKED", 4, ProductClass::Sawlog);
            let cw = CellWitness {
                cell: c,
                period: p,
                w: [1000.0, 80.0, 20.0, 250.0, 0.0, 0.0, 810.0],
            };
            if let Err(e) = conservation_check(std::slice::from_ref(&cw)) {
                return emit_refusal(case, &e);
            }
            let (rows, _) = match roll_forward(&[], &[cw], acres_one(), &[], &[], &[]) {
                Ok(v) => v,
                Err(e) => return emit_refusal(case, &e),
            };
            match verify_commit(&rows) {
                Ok(()) => emit_ok(case, "unexpected_ok"),
                Err(e) => emit_refusal(case, &e),
            }
        }
        "duplicate-booking" => {
            let c = cell("RF-DUP", 4, ProductClass::Sawlog);
            let cw = CellWitness {
                cell: c.clone(),
                period: p,
                w: [1000.0, 80.0, 20.0, 250.0, 0.0, 0.0, 810.0],
            };
            let hb = HarvestBooking {
                cell: c,
                at: ts(2026, 6, 1),
                quantity: q_units(250),
                source: digest("dup-h1"),
                supersedes: None,
            };
            if let Err(e) = conservation_check(std::slice::from_ref(&cw)) {
                return emit_refusal(case, &e);
            }
            let (rows, _) =
                match roll_forward(&[], &[cw], acres_one(), &[hb.clone(), hb], &[], &[]) {
                    Ok(v) => v,
                    Err(e) => return emit_refusal(case, &e),
                };
            match verify_commit(&rows) {
                Ok(()) => emit_ok(case, "unexpected_ok"),
                Err(e) => emit_refusal(case, &e),
            }
        }
        "residual-701" => {
            let cw = CellWitness {
                cell: cell("RF-701", 3, ProductClass::Sawlog),
                period: p,
                w: [1000.0, 100.0, 0.0, 0.0, 0.0, 0.0, 1100.0 + 1100.0 * 1.1e-6],
            };
            match roll_forward(&[], &[cw], acres_one(), &[], &[], &[]) {
                Ok(_) => emit_ok(case, "unexpected_ok"),
                Err(e) => emit_refusal(case, &e),
            }
        }
        "reclass" => {
            let pulp = CellWitness {
                cell: cell("RF-RC", 3, ProductClass::Pulpwood),
                period: p,
                w: [200.0, 20.0, 0.0, 0.0, 0.0, 40.0, 180.0],
            };
            let cns = CellWitness {
                cell: cell("RF-RC", 3, ProductClass::ChipNSaw),
                period: p,
                w: [100.0, 10.0, 0.0, 0.0, 40.0, 0.0, 150.0],
            };
            let (rows, _) = match roll_forward(&[], &[pulp, cns], acres_one(), &[], &[], &[]) {
                Ok(v) => v,
                Err(e) => return emit_refusal(case, &e),
            };
            match verify_commit(&rows) {
                Ok(()) => emit_ok(case, &format!("rows={} reclass_balanced=true", rows.len())),
                Err(e) => emit_refusal(case, &e),
            }
        }
        "class-move" => {
            let p1 = Period::new(ts(2025, 1, 1), 1).expect("p1");
            let old_c = cell("RF-MOVE", 2, ProductClass::Sawlog);
            let new_c = cell("RF-MOVE", 3, ProductClass::Sawlog);
            let prior = vec![RollForward {
                cell: old_c,
                period: p1,
                opening: q_units(500),
                growth: q_units(50),
                mortality: q_units(10),
                harvest: q_units(0),
                remeasure: q_units(0),
                reclass_in: q_units(0),
                reclass_out: q_units(0),
                closing: q_units(540),
            }];
            let cw = CellWitness {
                cell: new_c,
                period: p,
                w: [540.0, 60.0, 15.0, 0.0, 0.0, 0.0, 585.0],
            };
            let (rows, _) = match roll_forward(&prior, &[cw], acres_one(), &[], &[], &[]) {
                Ok(v) => v,
                Err(e) => return emit_refusal(case, &e),
            };
            match verify_commit(&rows) {
                Ok(()) => emit_ok(
                    case,
                    &format!(
                        "rows={} old_reclass_out={} new_reclass_in={}",
                        rows.len(),
                        rows[0].reclass_out.mantissa,
                        rows[1].reclass_in.mantissa
                    ),
                ),
                Err(e) => emit_refusal(case, &e),
            }
        }
        "drain-table" => {
            let make_row = |stand: &str, age: u8, prod: ProductClass, g: i128, h: i128, m: i128| {
                RollForward {
                    cell: cell(stand, age, prod),
                    period: p,
                    opening: q_units(1000),
                    growth: q_units(g),
                    mortality: q_units(m),
                    harvest: q_units(h),
                    remeasure: q_units(0),
                    reclass_in: q_units(0),
                    reclass_out: q_units(0),
                    closing: q_units(1000 + g - m - h),
                }
            };
            let rows = vec![
                make_row("S1", 3, ProductClass::Sawlog, 30, 20, 4),
                make_row("S1", 3, ProductClass::Pulpwood, 15, 5, 2),
                make_row("S2", 7, ProductClass::Sawlog, 50, 25, 6),
                make_row("S2", 7, ProductClass::Pulpwood, 40, 0, 5),
            ];
            if let Err(e) = verify_commit(&rows) {
                return emit_refusal(case, &e);
            }
            match drain_by_age_product(&rows) {
                Ok(table) => emit_ok(
                    case,
                    &format!(
                        "rows={} first_ratio={:?} last_ratio={:?}",
                        table.len(),
                        table.rows()[0].growth_to_drain,
                        table.rows()[3].growth_to_drain
                    ),
                ),
                Err(e) => emit_refusal(case, &e),
            }
        }
        other => {
            eprintln!("unknown rollforward_probe case `{other}`");
            ExitCode::from(2)
        }
    }
}
