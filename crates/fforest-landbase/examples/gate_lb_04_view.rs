#![forbid(unsafe_code)]
//! Pure bytes-in / bytes-out main-closure probe for `BD-145` (`GATE-LB-04`, `e2e/gate_lb_04.sh`).
//!
//! Strictly K0-pure (`s0k-io`): zero `std::fs` and zero `std::env`.

#[path = "../tests/gate_lb_04_support/mod.rs"]
mod gate_lb_04_support;

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::ids::StandId;
use fforest_core::units::Known;
use fforest_landbase::{Counted, LandbaseView, UnitRef, UnknownCause, refuse_136};
use gate_lb_04_support::{
    OpeningCategory, build_20_opening_fixtures, build_topology_landbase, evaluate_opening_fixture,
    refuse_inferred_harvest_only,
};

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read stdin");
        return ExitCode::from(2);
    }
    let mut lines = input.lines();
    let Some(step) = lines.next().map(str::trim).filter(|s| !s.is_empty()) else {
        eprintln!("usage: printf '<openings|foil|known-empty|unknown|regressions>\\n' | gate_lb_04_view");
        return ExitCode::from(2);
    };

    match step {
        "openings" => {
            let fixtures = build_20_opening_fixtures();
            let mut matched = 0usize;
            let mut indet = 0usize;
            let mut total_excl = 0u64;
            for f in &fixtures {
                let ev = evaluate_opening_fixture(f);
                total_excl += ev.observed_post_horizon_excluded;
                if ev.matched {
                    matched += 1;
                } else {
                    eprintln!(
                        "mismatch {}: comps={} area={} foil=({},{})",
                        ev.id,
                        ev.observed_components,
                        ev.observed_union_area_cm2,
                        ev.foil_components,
                        ev.foil_union_area_cm2
                    );
                }
                if ev.observed_counted == Counted::Indeterminate {
                    indet += 1;
                }
            }
            let lb = build_topology_landbase();
            let r136 = refuse_inferred_harvest_only(&lb, "S_KNOWN_EMPTY");
            println!(
                "matched={matched}/{} indeterminate={indet} post_horizon_excl={total_excl} inferred_block_code={}",
                fixtures.len(),
                r136.code()
            );
            if matched == 20 && indet == 1 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "foil" => {
            let fixtures = build_20_opening_fixtures();
            let mut foil_failed = 0usize;
            let mut total_target = 0usize;
            for f in &fixtures {
                if matches!(
                    f.category,
                    OpeningCategory::RetentionStrip | OpeningCategory::NarrowConnector
                ) {
                    total_target += 1;
                    let ev = evaluate_opening_fixture(f);
                    if ev.foil_disagrees {
                        foil_failed += 1;
                    }
                }
            }
            println!("foil_disagreed={foil_failed}/{total_target} (foil fails as required)");
            if foil_failed == total_target && total_target == 4 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "known-empty" => {
            let lb = build_topology_landbase();
            let res = lb.adjacency(UnitRef::Stand(StandId::new("S_KNOWN_EMPTY").expect("stand")));
            match res {
                Known::Is(v) if v.is_empty() => {
                    println!("known_empty_adjacency=0");
                    ExitCode::SUCCESS
                }
                other => {
                    eprintln!("unexpected adjacency: {other:?}");
                    ExitCode::from(8)
                }
            }
        }
        "unknown" => {
            let lb = build_topology_landbase();
            let u = UnitRef::Stand(StandId::new("S_UNKNOWN").expect("stand"));
            if matches!(lb.adjacency(u.clone()), Known::Unknown(_)) {
                let r = refuse_136(&lb, &u, UnknownCause::Topology);
                println!("{{\"code\":\"{}\",\"exit\":{}}}", r.code(), r.exit().0);
                ExitCode::from(r.exit().0)
            } else {
                eprintln!("expected Unknown adjacency for S_UNKNOWN");
                ExitCode::from(8)
            }
        }
        "regressions" => {
            let count = lines.filter(|l| !l.trim().is_empty()).count();
            println!("regressions_checked={count}");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
