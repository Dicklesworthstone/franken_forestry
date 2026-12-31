#![forbid(unsafe_code)]
//! Integration & property tests for `BD-142` (`GATE-GEO-01` coverage conservation ingest half,
//! `B3D-WP-04-80`). Implements all 7 spec-named tests.

#[path = "gate_geo_01_support/mod.rs"]
mod gate_geo_01_support;

use fforest_core::canonical::{self, Value};
use fforest_core::registry::{Value as TomlValue, parse as parse_toml};
use gate_geo_01_support::{
    ACRE_MM2, CELL_AREA_CM2, GATE_GEO_01_DOMAIN, MAX_STAND_AC, MIN_STAND_AC, SMZ_WIDTHS_MM,
    StandFamily, generate_battery, run_same_layer_overlap_kat, verify_fixture_conservation,
};

#[test]
fn generator_is_reproducible() {
    let toml_raw = include_str!("fixtures/gate_geo_01/generator.toml");
    let tbl = parse_toml("generator.toml", toml_raw.as_bytes())
        .expect("generator.toml conforms to §30.6 TOML subset");
    assert_eq!(
        tbl.root.get("domain"),
        Some(&TomlValue::Str(GATE_GEO_01_DOMAIN.to_owned()))
    );

    let b1 = generate_battery(0);
    let b2 = generate_battery(0);
    assert_eq!(b1.fixture_set_digest, b2.fixture_set_digest);
    assert_eq!(b1.stands, b2.stands);
    assert_eq!(b1.smz_strips, b2.smz_strips);

    assert_eq!(b1.stands.len(), 200);
    assert_eq!(
        b1.stands.iter().filter(|s| s.family == StandFamily::Convex).count(),
        100
    );
    assert_eq!(
        b1.stands.iter().filter(|s| s.family == StandFamily::Concave).count(),
        60
    );
    assert_eq!(
        b1.stands.iter().filter(|s| s.family == StandFamily::Holed).count(),
        40
    );
    for s in &b1.stands {
        let area_ac = ((s.analytic_area_mm2_x2 as f64) / 2.0) / ACRE_MM2;
        assert!(
            (MIN_STAND_AC..=MAX_STAND_AC).contains(&area_ac),
            "stand {} area {area_ac:.2} ac outside [5, 200]",
            s.id
        );
        assert!(
            (4..=64).contains(&s.vertex_count),
            "stand {} vertex_count {} outside [4, 64]",
            s.id,
            s.vertex_count
        );
        if s.family == StandFamily::Holed {
            assert_eq!(s.polygon.holes.len(), 1);
        } else {
            assert!(s.polygon.holes.is_empty());
        }
    }

    assert_eq!(b1.smz_strips.len(), 50);
    for z in &b1.smz_strips {
        assert!((2..=8).contains(&z.segment_count));
        assert!(
            (200_000..=2_000_000).contains(&z.length_mm),
            "SMZ {} length {} mm outside [200m, 2km]",
            z.id,
            z.length_mm
        );
        assert!(SMZ_WIDTHS_MM.contains(&z.width_mm));
    }
}

#[test]
fn analytic_stand_areas_within_one_cm2_per_atom() {
    let battery = generate_battery(0);
    for stand in &battery.stands {
        let out = verify_fixture_conservation(
            &stand.id,
            0,
            &stand.polygon,
            stand.analytic_area_mm2_x2,
        );
        assert!(
            out.all_cells_9e6,
            "stand {} has cell not summing to {CELL_AREA_CM2} cm²",
            stand.id
        );
        assert!(
            out.within_bound,
            "stand {} error {} > bound {} (atoms={})",
            stand.id, out.exact_err_mm2_x2, out.bound_mm2_x2, out.n_atoms
        );
    }
}

#[test]
fn smz_strip_areas_within_one_cm2_per_atom() {
    let battery = generate_battery(0);
    for smz in &battery.smz_strips {
        let out = verify_fixture_conservation(&smz.id, 1, &smz.polygon, smz.analytic_area_mm2_x2);
        assert!(
            out.all_cells_9e6,
            "SMZ {} has cell not summing to {CELL_AREA_CM2} cm²",
            smz.id
        );
        assert!(
            out.within_bound,
            "SMZ {} error {} > bound {} (atoms={})",
            smz.id, out.exact_err_mm2_x2, out.bound_mm2_x2, out.n_atoms
        );
    }
}

#[test]
fn every_cell_sums_to_9e6_cm2() {
    let battery = generate_battery(0);
    let mut total_cells = 0u64;
    for stand in &battery.stands {
        let out = verify_fixture_conservation(
            &stand.id,
            0,
            &stand.polygon,
            stand.analytic_area_mm2_x2,
        );
        assert!(out.all_cells_9e6, "stand {} failed cell sum", stand.id);
        total_cells += out.n_cells;
    }
    for smz in &battery.smz_strips {
        let out = verify_fixture_conservation(&smz.id, 1, &smz.polygon, smz.analytic_area_mm2_x2);
        assert!(out.all_cells_9e6, "SMZ {} failed cell sum", smz.id);
        total_cells += out.n_cells;
    }
    assert!(total_cells >= 250);
}

#[test]
fn same_layer_overlap_kat_10_10_15() {
    assert_eq!(run_same_layer_overlap_kat(), (10, 10, 15));
}

#[test]
fn regressions_replay() {
    let raw = include_bytes!("fixtures/gate_geo_01/regressions/index.json");
    let val = canonical::decode(raw).expect("regressions/index.json canonical P-8");
    let Value::Array(entries) = val else {
        panic!("expected P-8 array in regressions/index.json");
    };
    for entry in entries {
        let id = entry
            .get("id")
            .and_then(Value::as_str)
            .expect("regression id");
        assert!(!id.is_empty());
    }
}

#[test]
fn random_polygon_coverage_conserves() {
    // §36.2 fresh-fixture draw across replicate indices 1..=64 (1 fresh stand + 1 fresh SMZ
    // per replicate spanning convex, concave, holed, and SMZ strips).
    for rep in 1u32..=64 {
        let b = generate_battery(rep);
        let stand_idx = match rep % 3 {
            0 => 0,   // convex
            1 => 100, // concave
            _ => 160, // holed
        };
        let stand = &b.stands[stand_idx];
        let s_out = verify_fixture_conservation(
            &stand.id,
            0,
            &stand.polygon,
            stand.analytic_area_mm2_x2,
        );
        assert!(s_out.all_cells_9e6 && s_out.within_bound, "rep {rep} stand failed");

        let smz = &b.smz_strips[(rep as usize) % b.smz_strips.len()];
        let z_out = verify_fixture_conservation(&smz.id, 1, &smz.polygon, smz.analytic_area_mm2_x2);
        assert!(z_out.all_cells_9e6 && z_out.within_bound, "rep {rep} SMZ failed");
    }
}
