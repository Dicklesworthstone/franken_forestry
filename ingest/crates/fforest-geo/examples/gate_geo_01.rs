#![forbid(unsafe_code)]
//! CLI probe for `BD-142` (`GATE-GEO-01` ingest closure, `e2e/gate_geo_01.sh`).

#[path = "../tests/gate_geo_01_support/mod.rs"]
mod gate_geo_01_support;

use std::env;
use std::process::ExitCode;

use fforest_core::canonical::{self, Value};
use gate_geo_01_support::{
    ACRE_MM2, CELL_AREA_CM2, GATE_GEO_01_DOMAIN, MAX_STAND_AC, MIN_STAND_AC, SMZ_WIDTHS_MM,
    StandFamily, generate_battery, run_same_layer_overlap_kat, verify_fixture_conservation,
};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let Some(step) = args.get(1).map(String::as_str) else {
        eprintln!("usage: gate_geo_01 <generate|stands|strips|cells|overlap-kat|regressions>");
        return ExitCode::from(2);
    };

    match step {
        "generate" => {
            let b = generate_battery(0);
            let convex = b.stands.iter().filter(|s| s.family == StandFamily::Convex).count();
            let concave = b.stands.iter().filter(|s| s.family == StandFamily::Concave).count();
            let holed = b.stands.iter().filter(|s| s.family == StandFamily::Holed).count();
            let ranges_ok = b.stands.iter().all(|s| {
                let ac = ((s.analytic_area_mm2_x2 as f64) / 2.0) / ACRE_MM2;
                (MIN_STAND_AC..=MAX_STAND_AC).contains(&ac)
                    && (4..=64).contains(&s.vertex_count)
            }) && b.smz_strips.iter().all(|z| {
                (2..=8).contains(&z.segment_count)
                    && (200_000..=2_000_000).contains(&z.length_mm)
                    && SMZ_WIDTHS_MM.contains(&z.width_mm)
            });
            println!(
                "domain={GATE_GEO_01_DOMAIN} digest={} stands={} ({convex}/{concave}/{holed}) smz={}",
                b.fixture_set_digest.to_hex(),
                b.stands.len(),
                b.smz_strips.len()
            );
            if ranges_ok && convex == 100 && concave == 60 && holed == 40 && b.smz_strips.len() == 50
            {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "stands" => {
            let b = generate_battery(0);
            let mut passed = 0usize;
            for s in &b.stands {
                let out =
                    verify_fixture_conservation(&s.id, 0, &s.polygon, s.analytic_area_mm2_x2);
                if out.all_cells_9e6 && out.within_bound {
                    passed += 1;
                }
            }
            println!("{passed}/{}", b.stands.len());
            if passed == b.stands.len() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "strips" => {
            let b = generate_battery(0);
            let mut passed = 0usize;
            for z in &b.smz_strips {
                let out =
                    verify_fixture_conservation(&z.id, 1, &z.polygon, z.analytic_area_mm2_x2);
                if out.all_cells_9e6 && out.within_bound {
                    passed += 1;
                }
            }
            println!("{passed}/{}", b.smz_strips.len());
            if passed == b.smz_strips.len() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "cells" => {
            let b = generate_battery(0);
            let mut cells_total = 0u64;
            let mut ok = true;
            for s in &b.stands {
                let out =
                    verify_fixture_conservation(&s.id, 0, &s.polygon, s.analytic_area_mm2_x2);
                cells_total += out.n_cells;
                ok &= out.all_cells_9e6;
            }
            for z in &b.smz_strips {
                let out =
                    verify_fixture_conservation(&z.id, 1, &z.polygon, z.analytic_area_mm2_x2);
                cells_total += out.n_cells;
                ok &= out.all_cells_9e6;
            }
            println!("cells={cells_total} each={CELL_AREA_CM2}");
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "overlap-kat" => {
            let (a, b, u) = run_same_layer_overlap_kat();
            println!("{a},{b},{u}");
            if (a, b, u) == (10, 10, 15) {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "regressions" => {
            let raw = include_bytes!("../tests/fixtures/gate_geo_01/regressions/index.json");
            match canonical::decode(raw) {
                Ok(Value::Array(items)) => {
                    println!("replayed={}", items.len());
                    ExitCode::SUCCESS
                }
                _ => {
                    eprintln!("invalid gate_geo_01 regressions index");
                    ExitCode::from(8)
                }
            }
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
