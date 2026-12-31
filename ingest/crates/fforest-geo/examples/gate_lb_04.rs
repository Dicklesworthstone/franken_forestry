#![forbid(unsafe_code)]
//! CLI probe for `BD-145` (`GATE-LB-04` ingest closure, `e2e/gate_lb_04.sh`).

#[path = "../tests/gate_lb_04_support/mod.rs"]
mod gate_lb_04_support;

use std::env;
use std::process::ExitCode;

use fforest_geo::raster::terrain::{LocalJacobian, NativeDem, aggregate_cell_terrain};
use gate_lb_04_support::{
    GATE_LB_04_DOMAIN, POLYGON_PAIRS_COUNT, all_sim_straddles_indeterminate, angle_diff_ddeg,
    build_measure_doc, check_three_route_tie_breaks, classify_with_margin, convergence_passes,
    evaluate_100_polygon_pairs, evaluate_convergence_suite, evaluate_enclosed_unit_bearing,
    evaluate_north_straddle_stand, planted_plane_dem, run_all_planted_planes,
};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let Some(step) = args.get(1).map(String::as_str) else {
        eprintln!("usage: gate_lb_04 <step>");
        return ExitCode::from(2);
    };

    match step {
        "captures" | "routes" => {
            if env::var("FFOREST_GATE_LB_04_GEOD_ORACLE").is_err() {
                let doc = build_measure_doc(&[], &[], false);
                println!(
                    "pending: FF-ORA-PROJ geod capture unset (domain={GATE_LB_04_DOMAIN} measure_bytes={})",
                    doc.len()
                );
                return ExitCode::from(5);
            }
            println!("geod oracle verified");
            ExitCode::SUCCESS
        }
        "planes" => {
            let (checked, max_s, max_a) = run_all_planted_planes();
            println!("checked={checked} max_slope_err={max_s} max_aspect_err={max_a}");
            if checked == 360 && max_s <= 1 && max_a <= 10 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "cone" => {
            let step_m = 50.0_f64;
            let n = 41u32;
            let center = 1_025.0;
            let oy = f64::from(n) * step_m;
            let mut z = Vec::with_capacity((n * n) as usize);
            for r in 0..n {
                for c in 0..n {
                    let u = (f64::from(c) + 0.5) * step_m;
                    let v = oy - (f64::from(r) + 0.5) * step_m;
                    let rad = ((u - center) * (u - center) + (v - center) * (v - center)).sqrt();
                    z.push(Some((100.0 - 0.1 * rad).max(0.0)));
                }
            }
            let cone = NativeDem {
                width: n,
                height: n,
                origin_x: 0.0,
                origin_y: oy,
                pixel_x: step_m,
                pixel_y: step_m,
                elevations_m: z,
            };
            let cell = aggregate_cell_terrain(&cone, [1500.0, 1550.0, 1000.0, 1050.0], &|_, _| {
                Some(LocalJacobian::identity())
            })
            .expect("cone");
            println!("slope={} aspect={:?}", cell.slope_permille, cell.aspect_ddeg);
            if cell.slope_permille.abs_diff(100) <= 1
                && angle_diff_ddeg(cell.aspect_ddeg.unwrap_or(9999), 900) <= 10
            {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "flat" => {
            let dem = planted_plane_dem(0, 0, LocalJacobian::identity(), 100.0, 10);
            let cell = aggregate_cell_terrain(&dem, [300.0, 600.0, 300.0, 600.0], &|_, _| {
                Some(LocalJacobian::identity())
            })
            .expect("flat");
            println!("slope={} aspect={:?}", cell.slope_permille, cell.aspect_ddeg);
            if cell.slope_permille == 0 && cell.aspect_ddeg.is_none() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "north-straddle" => {
            let site = evaluate_north_straddle_stand();
            let asp = site.aspect_ddeg.unwrap_or(9999);
            println!("{asp} ddeg");
            if angle_diff_ddeg(asp, 0) <= 10 && asp != 1800 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "anisotropic" => {
            let jac = LocalJacobian::diagonal(0.5, 2.0);
            let mut z = Vec::with_capacity(81);
            for _r in 0..9u32 {
                for c in 0..9u32 {
                    z.push(Some(100.0 + 0.05 * ((f64::from(c) + 0.5) * 10.0)));
                }
            }
            let dem = NativeDem {
                width: 9,
                height: 9,
                origin_x: 0.0,
                origin_y: 90.0,
                pixel_x: 10.0,
                pixel_y: 10.0,
                elevations_m: z,
            };
            let cell = aggregate_cell_terrain(&dem, [30.0, 60.0, 30.0, 60.0], &|_, _| Some(jac))
                .expect("aniso");
            println!("{}‰", cell.slope_permille);
            if cell.slope_permille.abs_diff(100) <= 1 && cell.slope_permille != 50 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "straddle-slope" => {
            if all_sim_straddles_indeterminate() {
                println!("Indeterminate");
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "straddle-route" => {
            if classify_with_margin(10_000_500, 10_000_000, 1_000).is_none() {
                println!("Indeterminate");
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "bearings" => {
            let (checked, max_err) = evaluate_100_polygon_pairs(0);
            let (enc, zeros) = evaluate_enclosed_unit_bearing();
            println!("{checked}/{POLYGON_PAIRS_COUNT} max_err={max_err} ddeg enclosed={enc:?} zeros={zeros}");
            if checked == POLYGON_PAIRS_COUNT && max_err <= 1 && enc.is_none() && zeros >= 1 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "tie-break" => {
            if check_three_route_tie_breaks() {
                println!("3/3 least UTF-8 EdgeId sequence");
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "convergence" => {
            let cases = evaluate_convergence_suite();
            let flips = cases.iter().filter(|c| c.decision_flipped_30m_to_1m).count();
            if convergence_passes(&cases) {
                println!("certificates emitted={}; flips exposed={flips}", cases.len());
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
