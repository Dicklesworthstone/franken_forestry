#![forbid(unsafe_code)]
//! Integration, property, and metamorphic tests for `BD-145` (`GATE-LB-04` ingest closure,
//! `B3D-WP-04-68/-69/-70/-72/-73/-83/-85/-90`).

#[path = "gate_lb_04_support/mod.rs"]
mod gate_lb_04_support;

use fforest_core::canonical::{self, Value};
use fforest_core::ids::{Digest32, EvidenceRef, FootprintGranularity, FootprintRef, LandbaseId, StandId};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::rand::seed_root;
use fforest_core::registry::{Value as TomlValue, parse as parse_toml};
use fforest_core::time::ForestTime;
use fforest_core::units::Known;
use fforest_geo::raster::terrain::{LocalJacobian, NativeDem, aggregate_cell_terrain};
use fforest_geo::vector::network::{
    HydroLineInput, RoadClassRuleRaw, RoadLineInput, build_road_network,
};
use fforest_geo::vector::overlay::GridSpec;
use fforest_landbase::{
    DateSource, OpeningKind, OpeningRecord, UnitRef, filter_pre_horizon, opened_at_from,
};
use gate_lb_04_support::{
    GATE_LB_04_DOMAIN, POLYGON_PAIRS_COUNT, all_sim_straddles_indeterminate, angle_diff_ddeg,
    build_measure_doc, check_three_route_tie_breaks, classify_with_margin, convergence_passes,
    evaluate_100_polygon_pairs, evaluate_convergence_suite, evaluate_enclosed_unit_bearing,
    evaluate_north_straddle_stand, geodetic_frame_jacobian, planted_plane_dem,
    run_all_planted_planes,
};

#[test]
fn planted_planes_slope_aspect_all_latitudes_headings() {
    let toml_raw = include_str!("fixtures/gate_lb_04/params.toml");
    let tbl = parse_toml("params.toml", toml_raw.as_bytes())
        .expect("params.toml conforms to §30.6 TOML subset");
    assert_eq!(
        tbl.root.get("domain"),
        Some(&TomlValue::Str(GATE_LB_04_DOMAIN.to_owned()))
    );

    let (checked, max_slope_err, max_aspect_err) = run_all_planted_planes();
    assert_eq!(checked, 5 * 8 * 3 * 3);
    assert!(max_slope_err <= 1, "max slope err {max_slope_err}‰ > 1‰");
    assert!(max_aspect_err <= 10, "max aspect err {max_aspect_err} ddeg > 10 ddeg");
}

#[test]
fn cone_radial_aspect() {
    // Cone: apex 100 m over 1 km radius => 100‰ radial downslope slope everywhere.
    let step = 50.0_f64;
    let n = 41u32; // 2,050 m × 2,050 m centered at (1025, 1025)
    let center = 1_025.0_f64;
    let origin_y = f64::from(n) * step;
    let mut z = Vec::with_capacity((n * n) as usize);
    for r in 0..n {
        for c in 0..n {
            let u = (f64::from(c) + 0.5) * step;
            let v = origin_y - (f64::from(r) + 0.5) * step;
            let rad = ((u - center) * (u - center) + (v - center) * (v - center)).sqrt();
            z.push(Some((100.0 - 0.1 * rad).max(0.0)));
        }
    }
    let cone = NativeDem {
        width: n,
        height: n,
        origin_x: 0.0,
        origin_y,
        pixel_x: step,
        pixel_y: step,
        elevations_m: z,
    };
    let jac = LocalJacobian::identity();
    // Sample 4 cardinal flanks 500 m from apex: North (0°), East (90°), South (180°), West (270°).
    let probes = [
        ([1000.0, 1050.0, 1500.0, 1550.0], 0u16),
        ([1500.0, 1550.0, 1000.0, 1050.0], 900u16),
        ([1000.0, 1050.0, 500.0, 550.0], 1800u16),
        ([500.0, 550.0, 1000.0, 1050.0], 2700u16),
    ];
    for (bounds, expected_asp) in probes {
        let cell = aggregate_cell_terrain(&cone, bounds, &|_, _| Some(jac)).expect("cone flank");
        assert!(
            cell.slope_permille.abs_diff(100) <= 1,
            "cone flank slope {}‰ != 100‰",
            cell.slope_permille
        );
        let got = cell.aspect_ddeg.expect("cone flank non-flat");
        assert!(
            angle_diff_ddeg(got, expected_asp) <= 10,
            "cone flank aspect {got} != {expected_asp}"
        );
    }
}

#[test]
fn flat_plane_aspect_none() {
    let dem = planted_plane_dem(0, 0, LocalJacobian::identity(), 100.0, 10); // 1 km² flat plane
    let cell = aggregate_cell_terrain(&dem, [300.0, 600.0, 300.0, 600.0], &|_, _| {
        Some(LocalJacobian::identity())
    })
    .expect("flat cell");
    assert_eq!(cell.slope_permille, 0);
    assert_eq!(cell.aspect_ddeg, None);
}

#[test]
fn north_straddle_is_zero_not_180() {
    let site = evaluate_north_straddle_stand();
    let asp = site.aspect_ddeg.expect("non-flat north straddle");
    assert!(angle_diff_ddeg(asp, 0) <= 10, "expected 0° ± 1°, got {asp}");
    assert_ne!(asp, 1800, "scalar-mean 180° bug must never occur");
}

#[test]
fn stand_vector_terms_within_1_permille() {
    // 200‰ halves at 355° and 5° -> cos(5°) = 0.996195 -> Cx ≈ 199‰, Sy = 0‰.
    let site = evaluate_north_straddle_stand();
    assert!(site.slope_permille.abs_diff(200) <= 1);
    assert!(site.slope_cos_aspect_permille.abs_diff(199) <= 1);
    assert!(site.slope_sin_aspect_permille.abs_diff(0) <= 1);
}

#[test]
fn anisotropic_jacobian_recovers_100_permille() {
    // Planted FS-03 fixture x = 2u, y = v/2, z = 0.1u = 0.05x -> det J = 1, naive 50‰, true 100‰.
    let jac = LocalJacobian::diagonal(0.5, 2.0);
    assert!((jac.det() - 1.0).abs() < 1.0e-12);
    let mut z = Vec::with_capacity(81);
    for _r in 0..9u32 {
        for c in 0..9u32 {
            let x = (f64::from(c) + 0.5) * 10.0;
            z.push(Some(100.0 + 0.05 * x));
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
        .expect("anisotropic cell");
    assert!(cell.slope_permille.abs_diff(100) <= 1);
    assert_ne!(cell.slope_permille, 50, "naive projected 50‰ must never be emitted");
}

#[test]
fn straddling_slope_is_indeterminate() {
    assert!(all_sim_straddles_indeterminate());
}

#[test]
fn route_basis_recorded() {
    // Multi-tile route crossing 3 tiles (~1,500 m) with non-unit Jacobian scale k=1.02.
    let grid = GridSpec {
        cell_m: 30,
        tile_cells: 16,
        grid_origin_mm: [0, 0],
    };
    let rules = vec![RoadClassRuleRaw {
        source_id: "tiger.roads".to_owned(),
        field: "MTFCC".to_owned(),
        value: "S1200".to_owned(),
        class_name: "Paved".to_owned(),
        season_mask: 4095,
    }];
    let lines = vec![RoadLineInput {
        source_id: "tiger.roads".to_owned(),
        fid: 1,
        vertices_mm: vec![[0, 0], [1_500_000, 0]],
        attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
        oneway: false,
        off_property: false,
        is_edw: false,
        is_tiger: true,
        culvert: None,
    }];
    let jac = LocalJacobian::diagonal(1.02, 1.0 / 1.02);
    let net = build_road_network(
        &lines,
        &rules,
        &[],
        &grid,
        10,
        &|_, _| jac,
        &|_, _, _, _| Some(1000),
    );
    assert_eq!(net.edges.len(), 1);
    assert_eq!(net.edges[0].distance_basis_tag, "LocalTangentGround");
    // True local-tangent ground length = 1,500,000 * 1.02 = 1,530,000 mm (within 1 mm).
    assert!(net.edges[0].length_mm.abs_diff(1_530_000) <= 1);
}

#[test]
#[ignore = "requires FF-ORA-PROJ geod FMT-ORACLE-1 capture (FFOREST_GATE_LB_04_GEOD_ORACLE)"]
fn long_route_vs_geodesic_oracle() {
    if std::env::var("FFOREST_GATE_LB_04_GEOD_ORACLE").is_err() {
        panic!("PENDING: FF-ORA-PROJ geod FMT-ORACLE-1 capture is absent (never self-oracle)");
    }
}

#[test]
fn straddling_route_is_indeterminate() {
    // Route length 10,000,500 mm vs 10,000,000 mm threshold with 1,000 mm propagated error -> Indeterminate.
    assert_eq!(classify_with_margin(10_000_500, 10_000_000, 1_000), None);
    assert_eq!(classify_with_margin(10_005_000, 10_000_000, 1_000), Some(true));
}

#[test]
fn polygon_pair_bearings_within_0_1deg() {
    let (checked, max_err) = evaluate_100_polygon_pairs(0);
    assert_eq!(checked, POLYGON_PAIRS_COUNT);
    assert!(
        max_err <= 1,
        "polygon pair max bearing error {max_err} ddeg > 1 ddeg (0.1°)"
    );
}

#[test]
fn enclosed_unit_bearing_none() {
    let (bearing, zero_count) = evaluate_enclosed_unit_bearing();
    assert_eq!(bearing, None);
    assert!(zero_count >= 1);
}

#[test]
fn straddling_buffer_is_indeterminate() {
    // Gap distance within positional_err_mm (7,072 mm for 10 m pixel half-diagonal) of 30,000 mm
    // gap band edge -> Indeterminate (`FS-03`, `B3D-WP-04-83`).
    assert_eq!(classify_with_margin(28_000, 30_000, 7_072), None);
    assert_eq!(classify_with_margin(35_000, 30_000, 7_072), None);
    assert_eq!(classify_with_margin(40_000, 30_000, 7_072), Some(true));
}

#[test]
fn route_tie_break_full_edge_sequence() {
    assert!(check_three_route_tie_breaks());
}

#[test]
fn opening_dates_end_of_period() {
    let lcms_2022 = opened_at_from(DateSource::LcmsYear(2022));
    let jan1_2023 = opened_at_from(DateSource::OwnerDate {
        year: 2023,
        month: 1,
        day: 1,
    });
    assert_eq!(lcms_2022, jan1_2023);

    let lf_2022 = opened_at_from(DateSource::LandfireFiscalYear(2022));
    let oct1_2022 = opened_at_from(DateSource::OwnerDate {
        year: 2022,
        month: 10,
        day: 1,
    });
    assert_eq!(lf_2022, oct1_2022);

    // Record dated at horizon_start is excluded from base compile and counted (`B3D-WP-04-68`).
    let horizon = jan1_2023;
    let mk_rec = |id: &str, t: ForestTime| OpeningRecord {
        unit: UnitRef::Stand(StandId::new(id).expect("stand")),
        footprint: FootprintRef {
            landbase: LandbaseId(Digest32([0; 32])),
            atoms: Digest32([1; 32]),
            granularity: FootprintGranularity::ExactFaces {
                faces: Digest32([2; 32]),
            },
        },
        opened_at: Known::Is(t),
        kind: OpeningKind::LcmsFastLossInferred,
        evidence: EvidenceRef {
            digest: Digest32([3; 32]),
        },
    };
    let (kept, excluded) = filter_pre_horizon(
        vec![mk_rec("S1", lf_2022), mk_rec("S2", lcms_2022)],
        horizon,
    );
    assert_eq!(kept.len(), 1);
    assert_eq!(excluded, 1);
}

#[test]
fn crossings_rows_per_intersection() {
    let grid = GridSpec {
        cell_m: 30,
        tile_cells: 16,
        grid_origin_mm: [0, 0],
    };
    let rules = vec![RoadClassRuleRaw {
        source_id: "tiger.roads".to_owned(),
        field: "MTFCC".to_owned(),
        value: "S1200".to_owned(),
        class_name: "Paved".to_owned(),
        season_mask: 4095,
    }];
    let road = vec![RoadLineInput {
        source_id: "tiger.roads".to_owned(),
        fid: 1,
        vertices_mm: vec![[0, 0], [100_000, 0]],
        attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
        oneway: false,
        off_property: false,
        is_edw: false,
        is_tiger: true,
        culvert: None,
    }];
    let hydro = vec![HydroLineInput {
        fcode: 46006,
        vertices_mm: vec![
            [20_000, -5_000],
            [20_000, 5_000],
            [80_000, 5_000],
            [80_000, -5_000],
        ],
    }];
    let net = build_road_network(
        &road,
        &rules,
        &hydro,
        &grid,
        10,
        &|_, _| LocalJacobian::identity(),
        &|_, _, _, _| Some(1000),
    );
    assert_eq!(net.crossings.len(), 2);
    assert_eq!(net.crossings[0].at_mm, 20_000);
    assert_eq!(net.crossings[1].at_mm, 80_000);
    assert!(net.crossings[0].at_mm < net.crossings[1].at_mm);
    assert_eq!(net.crossings[0].culvert, None);
    assert_eq!(net.crossings[1].culvert, None);
}

#[test]
fn certificates_equal_recomputation() {
    let cases = evaluate_convergence_suite();
    assert_eq!(cases.len(), 8);
    assert!(convergence_passes(&cases));
    for proc in [
        "terrain.slope",
        "smz.retention",
        "network.crossing",
        "fuel.connectivity",
    ] {
        let of_kind: Vec<_> = cases.iter().filter(|c| c.process == proc).collect();
        assert_eq!(of_kind.len(), 2, "expected 2 convergence fixtures for {proc}");
        assert!(
            of_kind.iter().any(|c| c.decision_flipped_30m_to_1m),
            "{proc} must have >= 1 planted flip fixture"
        );
    }
}

#[test]
fn convergence_flip_exposed() {
    let cases = evaluate_convergence_suite();
    for c in cases.iter().filter(|c| c.decision_flipped_30m_to_1m) {
        assert!(c.certificate.decision_sensitive, "{} flip must be exposed", c.fixture_id);
        assert!(!c.extra_data_value_physical.is_empty());
        assert!(
            !c.extra_data_value_physical.contains('$')
                && !c.extra_data_value_physical.contains("USD"),
            "extra-data value must be physical units, never money"
        );
    }
}

#[test]
fn hidden_flip_fails() {
    let mut cases = evaluate_convergence_suite();
    let flip = cases
        .iter_mut()
        .find(|c| c.decision_flipped_30m_to_1m)
        .expect("planted flip");
    // Corrupt certificate to hide the decision flip -> gate MUST fail!
    flip.certificate.decision_sensitive = false;
    assert!(!convergence_passes(&cases));
}

#[test]
fn measurement_document_shape() {
    let pending = build_measure_doc(
        &[("planes_360", "360/360".to_owned(), true)],
        &[
            ("unknown_adj", Some("FFOREST-REF-136"), Some("FFOREST-REF-136"), 3, "00"),
            ("foil", None, None, 0, "00"),
        ],
        false,
    );
    let val = canonical::decode(&pending).expect("decode");
    assert_eq!(val.get("synthetic"), Some(&Value::Bool(true)));
    assert_eq!(val.get("verdict"), Some(&Value::str("Pending")));

    let full = build_measure_doc(&[], &[], true);
    let Value::Object(entries) = canonical::decode(&full).expect("decode full") else {
        panic!("expected object");
    };
    let keys: Vec<&str> = entries.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        keys,
        vec!["controls", "inputs", "n", "n_eff", "results", "synthetic", "thresholds"]
    );
}

#[test]
fn regressions_replay() {
    let raw = include_bytes!("fixtures/gate_lb_04/regressions/index.json");
    let val = canonical::decode(raw).expect("regressions/index.json canonical P-8");
    let Value::Array(items) = val else {
        panic!("expected P-8 array");
    };
    for item in items {
        assert!(item.get("fixture_id").and_then(Value::as_str).is_some());
    }
}

#[test]
fn random_plane_slope_aspect_recovered() {
    let (_, pk) = seed_root(GATE_LB_04_DOMAIN, 0x706C_616E);
    let key2 = [pk.seed as u32, (pk.seed >> 32) as u32];
    for rep in 1u32..=64 {
        let w = philox4x32_10([rep, 1, pk.tile, 0x706C_616E], key2);
        let slope = 20 + (w[0] % 780) as u16;
        let aspect = (w[1] % 3600) as u16;
        let lat = 26.0 + ((w[2] % 3400) as f64) * 0.01;
        let heading = ((w[3] % 900) as f64) * 0.1;
        let jac = geodetic_frame_jacobian(lat, heading);
        let dem = planted_plane_dem(slope, aspect, jac, 10.0, 7);
        let cell = aggregate_cell_terrain(&dem, [20.0, 50.0, 20.0, 50.0], &|_, _| Some(jac))
            .expect("random plane cell");
        assert!(cell.slope_permille.abs_diff(slope) <= 1, "rep {rep} slope");
        assert!(
            angle_diff_ddeg(cell.aspect_ddeg.expect("non-flat"), aspect) <= 10,
            "rep {rep} aspect"
        );
    }
}

#[test]
fn rotating_heading_rotates_aspect() {
    // Metamorphic invariant: rotating grid heading by delta leaves true-north aspect invariant <= 1°.
    for &asp in &[0u16, 450, 1234, 2700, 3550] {
        let j0 = geodetic_frame_jacobian(45.0, 0.0);
        let d0 = planted_plane_dem(250, asp, j0, 10.0, 7);
        let a0 = aggregate_cell_terrain(&d0, [20.0, 50.0, 20.0, 50.0], &|_, _| Some(j0))
            .expect("h0")
            .aspect_ddeg
            .expect("asp0");

        for &delta in &[15.0_f64, 30.0, 60.0, 137.5] {
            let jd = geodetic_frame_jacobian(45.0, delta);
            let dd = planted_plane_dem(250, asp, jd, 10.0, 7);
            let ad = aggregate_cell_terrain(&dd, [20.0, 50.0, 20.0, 50.0], &|_, _| Some(jd))
                .expect("hd")
                .aspect_ddeg
                .expect("aspd");
            assert!(
                angle_diff_ddeg(a0, ad) <= 10,
                "heading rotation delta={delta} drifted true aspect {a0} -> {ad}"
            );
        }
    }
}
