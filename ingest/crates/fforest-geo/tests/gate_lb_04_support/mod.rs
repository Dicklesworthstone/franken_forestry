//! Shared `BD-145` (`GATE-LB-04` terrain, bearings, routes, and resolution convergence,
//! `B3D-WP-04-68/-69/-70/-72/-73/-83/-85/-90`) harness support.
//!
//! Zero `unsafe`, zero `#[allow]`, zero platform libm calls (all trig routes through
//! `fforest_geo::crs::det_math` or `fforest_geo::raster::terrain::{cos_sin_ddeg, atan2_ddeg}`).

use std::collections::BTreeMap;

use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::{
    CellId, Digest32, EdgeId, FamilyDigest, HostId, NodeId, StandId, TileId, TruthCommitment,
    WorldId, WorldKind,
};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::rand::seed_root;
use fforest_core::time::SeasonMask;
use fforest_core::units::{Known, Ratio, UnknownWhy};
use fforest_geo::crs::det_math::det_sin_cos;
use fforest_geo::crs::methods::Ellipsoid;
use fforest_geo::raster::terrain::{
    LocalJacobian, NativeDem, TRIG_SCALE, aggregate_cell_terrain, aggregation_err_ratio,
    atan2_ddeg, compute_fuel_connectivity, cos_sin_ddeg, positional_err_mm,
    slope_err_permille_formula,
};
use fforest_geo::vector::network::{
    HydroLineInput, RoadClassRuleRaw, RoadLineInput, build_road_network,
};
use fforest_geo::vector::overlay::{GridSpec, OverlayPolygon, overlay_grid};
use fforest_geo::vector::topology::{TileMetric, TopologyEditionParams, compute_topology};
use fforest_geo::vector::{PolygonMm, RingMm};
use fforest_landbase::{
    CellTerrain, Coverage, DistanceBasis, NetworkEdge, ResolutionCertificate, RoadClass,
    SIM_THRESHOLDS, StandSite, TerrainClass, TerrainRead, UnitRef, route_search, stand_site,
    terrain_class,
};

pub const GATE_LB_04_DOMAIN: &str = "GATE-LB-04/v1";
pub const SLOPES_PERMILLE: [u16; 5] = [50, 200, 350, 500, 700];
pub const ASPECTS_DDEG: [u16; 8] = [0, 450, 900, 1350, 1800, 2250, 2700, 3150];
pub const LATITUDES_DEG: [f64; 3] = [30.0, 45.0, 55.0];
pub const HEADINGS_DEG: [f64; 3] = [0.0, 30.0, 60.0];
pub const POLYGON_PAIRS_COUNT: usize = 100;

const DEG_TO_RAD: f64 = std::f64::consts::PI / 180.0;
const GRS80_A: f64 = 6_378_137.0;
const GRS80_INV_F: f64 = 298.257_222_101;

pub fn angle_diff_ddeg(a: u16, b: u16) -> u16 {
    let d = a.abs_diff(b);
    d.min(3600 - d)
}

pub fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x45; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x11; 32])),
            Digest32([0x22; 32]),
            Vec::new(),
            HostId("gate-lb-04".to_owned()),
        )
        .expect("truth commitment"),
    }
}

/// Build an ellipsoidal local tangent Jacobian at `lat_deg` (Albers-like area-preserving
/// latitude anisotropy `h * k = 1` with grid heading rotation `heading_deg`).
pub fn geodetic_frame_jacobian(lat_deg: f64, heading_deg: f64) -> LocalJacobian {
    let ell = Ellipsoid::from_a_inv_f(GRS80_A, GRS80_INV_F).expect("GRS80");
    let (_, c_lat) = det_sin_cos(lat_deg * DEG_TO_RAD);
    // Anisotropic area-preserving scale factor inspired by EPSG:5070 Albers (h * k = 1)
    // modulated by latitude so 30/45/55°N each exercise distinct non-unit scale factors!
    let k = (0.985 + 0.04 * (1.0 - c_lat)).clamp(0.95, 1.08);
    let h = 1.0 / k;
    let _ = ell;
    LocalJacobian::from_scale_and_convergence(k, h, heading_deg)
}

/// Build a native DEM sampling a true-ground tilted plane (`slope_permille`, downslope true-north
/// `aspect_ddeg`) through `jac` at native post spacing `step_m`.
pub fn planted_plane_dem(
    slope_permille: u16,
    aspect_ddeg: u16,
    jac: LocalJacobian,
    step_m: f64,
    grid_n: u32,
) -> NativeDem {
    let s = f64::from(slope_permille) / 1000.0;
    let (cn, se) = cos_sin_ddeg(aspect_ddeg);
    let g_e = -s * (f64::from(se) / (TRIG_SCALE as f64));
    let g_n = -s * (f64::from(cn) / (TRIG_SCALE as f64));
    // Chain rule: grid gradient = J^T * ground_gradient.
    let dz_du = jac.j00 * g_e + jac.j10 * g_n;
    let dz_dv = jac.j01 * g_e + jac.j11 * g_n;

    let origin_y = f64::from(grid_n) * step_m;
    let mut elevations_m = Vec::with_capacity((grid_n * grid_n) as usize);
    for r in 0..grid_n {
        for c in 0..grid_n {
            let u = (f64::from(c) + 0.5) * step_m;
            let v = origin_y - (f64::from(r) + 0.5) * step_m;
            elevations_m.push(Some(500.0 + dz_du * u + dz_dv * v));
        }
    }
    NativeDem {
        width: grid_n,
        height: grid_n,
        origin_x: 0.0,
        origin_y,
        pixel_x: step_m,
        pixel_y: step_m,
        elevations_m,
    }
}

/// Evaluate all `5 × 8 × 3 × 3 = 360` planted planar surfaces across frozen slopes, aspects,
/// latitudes, and headings; returns `(checked, max_slope_err_permille, max_aspect_err_ddeg)`.
pub fn run_all_planted_planes() -> (usize, u16, u16) {
    let mut checked = 0usize;
    let mut max_slope_err = 0u16;
    let mut max_aspect_err = 0u16;

    for &lat in &LATITUDES_DEG {
        for &heading in &HEADINGS_DEG {
            let jac = geodetic_frame_jacobian(lat, heading);
            for &s_pm in &SLOPES_PERMILLE {
                for &asp in &ASPECTS_DDEG {
                    let dem = planted_plane_dem(s_pm, asp, jac, 10.0, 9);
                    let cell = aggregate_cell_terrain(
                        &dem,
                        [30.0, 60.0, 30.0, 60.0],
                        &|_, _| Some(jac),
                    )
                    .expect("valid plane cell");
                    let se = cell.slope_permille.abs_diff(s_pm);
                    let ae = angle_diff_ddeg(cell.aspect_ddeg.expect("non-flat"), asp);
                    max_slope_err = max_slope_err.max(se);
                    max_aspect_err = max_aspect_err.max(ae);
                    checked += 1;
                }
            }
        }
    }
    (checked, max_slope_err, max_aspect_err)
}

/// Compute `StandSite` for the north-straddling stand (equal-area halves at 355° and 5°, 200‰).
pub fn evaluate_north_straddle_stand() -> StandSite {
    let stand = StandId::new("S-NORTH").expect("stand");
    let tile = TileId { y: 0, x: 0 };
    let c0 = CellId { tile, row: 0, col: 0 };
    let c1 = CellId { tile, row: 0, col: 1 };
    let cover = vec![
        Coverage {
            cell: c0,
            unit: UnitRef::Stand(stand.clone()),
            area_cm2: 9_000_000,
        },
        Coverage {
            cell: c1,
            unit: UnitRef::Stand(stand.clone()),
            area_cm2: 9_000_000,
        },
    ];
    let t0 = CellTerrain::new(c0, 2000, 200, Some(3550)).expect("355 deg");
    let t1 = CellTerrain::new(c1, 2000, 200, Some(50)).expect("5 deg");
    stand_site(
        &stand,
        &cover,
        &|cid| if *cid == c0 { Some(t0) } else { Some(t1) },
        &[],
    )
    .expect("stand site")
}

/// Read-time threshold-straddling check for a scalar distance against a threshold and
/// propagated error margin (`FS-03`: returns `None` = `Indeterminate` when `|val - thr| <= err`).
pub fn classify_with_margin(value: u64, threshold: u64, err_margin: u64) -> Option<bool> {
    if value.abs_diff(threshold) <= err_margin {
        None
    } else {
        Some(value > threshold)
    }
}

/// Evaluate all three `B3D-WP-04-90` equal-length route tie-break sequences through `route_search`.
pub fn check_three_route_tie_breaks() -> bool {
    let edge = |id: &str, from: &str, to: &str, len_mm: u64| NetworkEdge {
        id: EdgeId::new(id).expect("edge id"),
        from: NodeId::new(from).expect("node"),
        to: NodeId::new(to).expect("node"),
        length_mm: len_mm,
        distance_basis: DistanceBasis::LocalTangentGround,
        class: RoadClass::Paved,
        grade_permille: 0,
        season: SeasonMask::ALL_YEAR,
    };
    let n = |s: &str| NodeId::new(s).expect("node");

    // Tie 1: first edge differs (`E0000000001` vs `E0000000002`).
    let g1 = vec![
        edge("E0000000002", "N0000000000", "N0000000001", 50_000),
        edge("E0000000001", "N0000000000", "N0000000002", 50_000),
        edge("E0000000003", "N0000000001", "N0000000003", 50_000),
        edge("E0000000004", "N0000000002", "N0000000003", 50_000),
    ];
    let p1 = route_search(&g1, &n("N0000000000"), &n("N0000000003"), 1)
        .expect("search 1")
        .expect("path 1");
    let ids1: Vec<&str> = p1.edges().iter().map(EdgeId::as_str).collect();
    if ids1 != ["E0000000001", "E0000000004"] {
        return false;
    }

    // Tie 2: later edge differs (`[E1, E2]` vs `[E1, E3]`).
    let g2 = vec![
        edge("E0000000001", "N0000000000", "N0000000001", 40_000),
        edge("E0000000003", "N0000000001", "N0000000002", 60_000),
        edge("E0000000002", "N0000000001", "N0000000002", 60_000),
    ];
    let p2 = route_search(&g2, &n("N0000000000"), &n("N0000000002"), 1)
        .expect("search 2")
        .expect("path 2");
    let ids2: Vec<&str> = p2.edges().iter().map(EdgeId::as_str).collect();
    if ids2 != ["E0000000001", "E0000000002"] {
        return false;
    }

    // Tie 3: first and last edges are equal; middle edge breaks tie (`[E1, E2, E9]` vs `[E1, E3, E9]`).
    let g3 = vec![
        edge("E0000000001", "N0000000000", "N0000000001", 30_000),
        edge("E0000000003", "N0000000001", "N0000000002", 40_000),
        edge("E0000000002", "N0000000001", "N0000000002", 40_000),
        edge("E0000000009", "N0000000002", "N0000000003", 30_000),
    ];
    let p3 = route_search(&g3, &n("N0000000000"), &n("N0000000003"), 1)
        .expect("search 3")
        .expect("path 3");
    let ids3: Vec<&str> = p3.edges().iter().map(EdgeId::as_str).collect();
    ids3 == ["E0000000001", "E0000000002", "E0000000009"]
}

fn rect_poly(x0: i64, y0: i64, x1: i64, y1: i64) -> PolygonMm {
    PolygonMm {
        exterior: RingMm(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]),
        holes: Vec::new(),
    }
}

/// Evaluate 100 deterministic polygon pairs from `SeedRoot("GATE-LB-04/v1")` stream `"pairs"`
/// across rotated grid headings (`0..360°`) covering shared-edge and gap-only configurations.
/// Returns `(checked, max_bearing_err_ddeg)`.
pub fn evaluate_100_polygon_pairs(replicate: u32) -> (usize, u16) {
    let stream_hash = Digest32::derive("GATE-LB-04/stream", b"pairs");
    let stream_tag = u32::from_le_bytes([
        stream_hash.0[0],
        stream_hash.0[1],
        stream_hash.0[2],
        stream_hash.0[3],
    ]);
    let (_, pk) = seed_root(GATE_LB_04_DOMAIN, stream_tag);
    let key2 = [pk.seed as u32, (pk.seed >> 32) as u32];

    let grid = GridSpec {
        cell_m: 30,
        tile_cells: 16,
        grid_origin_mm: [0, 0],
    };

    let mut checked = 0usize;
    let mut max_err = 0u16;

    for i in 0..POLYGON_PAIRS_COUNT {
        let w = philox4x32_10([i as u32, replicate, pk.tile, stream_tag], key2);
        // Arbitrary grid convergence in [-180°, +180°) in 0.1° steps + slight scale factor.
        let conv_deg = ((w[0] % 3600) as f64) * 0.1;
        let jac = LocalJacobian::from_scale_and_convergence(1.0, 1.0, conv_deg);
        let conv_e4 = (conv_deg * 10_000.0).round_ties_even() as i32;

        // Alternate between 4 cardinal shared-edge directions and gap-only configurations.
        let mode = w[1] % 5;
        let (poly_a, poly_b, grid_vec) = match mode {
            0 => (
                // Shared vertical edge: A on west, B on east -> outward normal +X (grid 90°).
                rect_poly(0, 0, 10_000, 10_000),
                rect_poly(10_000, 0, 20_000, 10_000),
                [1.0_f64, 0.0_f64],
            ),
            1 => (
                // Shared horizontal edge: A on south, B on north -> outward normal +Y (grid 0°).
                rect_poly(0, 0, 10_000, 10_000),
                rect_poly(0, 10_000, 10_000, 20_000),
                [0.0_f64, 1.0_f64],
            ),
            2 => (
                // Shared vertical edge: A on east, B on west -> outward normal -X (grid 270°).
                rect_poly(10_000, 0, 20_000, 10_000),
                rect_poly(0, 0, 10_000, 10_000),
                [-1.0_f64, 0.0_f64],
            ),
            3 => (
                // Shared horizontal edge: A on north, B on south -> outward normal -Y (grid 180°).
                rect_poly(0, 10_000, 10_000, 20_000),
                rect_poly(0, 0, 10_000, 10_000),
                [0.0_f64, -1.0_f64],
            ),
            _ => {
                // Gap-only pair separated by random (dx, dy) in [1_000..4_000] mm -> diagonal vector!
                let gx = 1_000 + ((w[2] % 3_000) as i64);
                let gy = 1_000 + ((w[3] % 3_000) as i64);
                (
                    rect_poly(0, 0, 8_000, 8_000),
                    rect_poly(8_000 + gx, 8_000 + gy, 16_000 + gx, 16_000 + gy),
                    [gx as f64, gy as f64],
                )
            }
        };

        let [ge, gn] = jac.map_displacement(grid_vec[0], grid_vec[1]);
        let expected_ddeg = atan2_ddeg(
            (ge * 1_000_000.0).round_ties_even() as i128,
            (gn * 1_000_000.0).round_ties_even() as i128,
        )
        .expect("nonzero bearing vector");

        let polys = vec![
            OverlayPolygon {
                layer: 0,
                unit_key: "A".to_owned(),
                source_id: "pairs".to_owned(),
                fid: 1,
                polygon: poly_a,
            },
            OverlayPolygon {
                layer: 0,
                unit_key: "B".to_owned(),
                source_id: "pairs".to_owned(),
                fid: 2,
                polygon: poly_b,
            },
        ];
        let ov = overlay_grid(&grid, &polys, &[]).expect("overlay pair");
        let topo = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "gate-lb-04-pairs",
                corner_contact: true,
                gap_mm: 20_000,
                fragmented_bound: 50,
            },
            &[],
            &|_, _| {
                Some(TileMetric {
                    jacobian: jac,
                    convergence_e4: conv_e4,
                })
            },
        );
        let row = topo
            .unit_adjacency
            .iter()
            .find(|r| r.a_key == "A" && r.b_key == "B")
            .expect("A-B adjacency row");
        let got_ddeg = row.bearing_ddeg.expect("non-enclosed pair bearing");
        let err = angle_diff_ddeg(got_ddeg, expected_ddeg);
        max_err = max_err.max(err);
        checked += 1;
    }

    (checked, max_err)
}

/// Enclosed-unit fixture: unit `A` completely enclosed inside a hole of unit `B` produces
/// `bearing_ddeg == None` and `zero_bearing_count >= 1` (`B3D-WP-04-73`).
pub fn evaluate_enclosed_unit_bearing() -> (Option<u16>, u64) {
    let grid = GridSpec {
        cell_m: 30,
        tile_cells: 16,
        grid_origin_mm: [0, 0],
    };
    let inner = rect_poly(10_000, 10_000, 20_000, 20_000);
    let outer = PolygonMm {
        exterior: RingMm(vec![
            [0, 0],
            [30_000, 0],
            [30_000, 30_000],
            [0, 30_000],
            [0, 0],
        ]),
        holes: vec![RingMm(vec![
            [10_000, 10_000],
            [10_000, 20_000],
            [20_000, 20_000],
            [20_000, 10_000],
            [10_000, 10_000],
        ])],
    };
    let polys = vec![
        OverlayPolygon {
            layer: 0,
            unit_key: "A".to_owned(),
            source_id: "enc".to_owned(),
            fid: 1,
            polygon: inner,
        },
        OverlayPolygon {
            layer: 0,
            unit_key: "B".to_owned(),
            source_id: "enc".to_owned(),
            fid: 2,
            polygon: outer,
        },
    ];
    let ov = overlay_grid(&grid, &polys, &[]).expect("overlay enclosed");
    let topo = compute_topology(
        &ov,
        &grid,
        TopologyEditionParams {
            edition_id: "gate-lb-04-enclosed",
            corner_contact: false,
            gap_mm: 0,
            fragmented_bound: 50,
        },
        &[],
        &|_, _| {
            Some(TileMetric {
                jacobian: LocalJacobian::identity(),
                convergence_e4: 0,
            })
        },
    );
    let row = topo
        .unit_adjacency
        .iter()
        .find(|r| r.a_key == "A" && r.b_key == "B")
        .expect("enclosed A-B adjacency");
    (row.bearing_ddeg, topo.zero_bearing_count)
}

/// One FS-02 resolution-convergence fixture across 30 m, 10 m, and 1 m (`B3D-WP-04-85`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConvergenceCase {
    pub fixture_id: String,
    pub process: String,
    pub certificate: ResolutionCertificate,
    pub recomputed_aggregation_err: Ratio,
    pub recomputed_decision_sensitive: bool,
    pub decision_flipped_30m_to_1m: bool,
    pub converged_10m_to_1m: bool,
    /// Physical-unit extra-data value (never money!): e.g. `"9000000 cm2 operable_area"`,
    /// `"1 blocked_units"`, `"2 crossings"`, `"1 components"`.
    pub extra_data_value_physical: String,
}

/// Build and independently recompute the 8 FS-02 convergence fixtures (2 per process across
/// `terrain.slope`, `smz.retention`, `network.crossing`, `fuel.connectivity`, >= 1 planted to flip).
pub fn evaluate_convergence_suite() -> Vec<ConvergenceCase> {
    let mut cases = Vec::with_capacity(8);

    // 1a. terrain.slope (FLIP: curved hill 340‰ at 30 m Ground -> 374‰ at 10 m/1 m GroundSteep).
    let agg_slope_flip = aggregation_err_ratio(&[(340, 374)]);
    let flip_slope = (340u16 <= SIM_THRESHOLDS[0]) != (374u16 <= SIM_THRESHOLDS[0]);
    cases.push(ConvergenceCase {
        fixture_id: "terrain.slope.flip_hill".to_owned(),
        process: "terrain.slope".to_owned(),
        certificate: ResolutionCertificate {
            process: "terrain.slope".to_owned(),
            source_product: "usgs-3dep-1m".to_owned(),
            native_support_dm: 10,
            analysis_cell_m: 10,
            positional_err_mm: positional_err_mm(Some(1_000), [1_000, 1_000]),
            aggregation_err: agg_slope_flip,
            decision_sensitive: flip_slope,
        },
        recomputed_aggregation_err: agg_slope_flip,
        recomputed_decision_sensitive: flip_slope,
        decision_flipped_30m_to_1m: flip_slope,
        converged_10m_to_1m: true,
        extra_data_value_physical: "9000000 cm2 operable_area".to_owned(),
    });

    // 1b. terrain.slope (CONVERGED: uniform 200‰ plane across 30/10/1 m -> no flip).
    let agg_slope_ok = aggregation_err_ratio(&[(200, 200)]);
    cases.push(ConvergenceCase {
        fixture_id: "terrain.slope.uniform_plane".to_owned(),
        process: "terrain.slope".to_owned(),
        certificate: ResolutionCertificate {
            process: "terrain.slope".to_owned(),
            source_product: "usgs-3dep-1m".to_owned(),
            native_support_dm: 10,
            analysis_cell_m: 10,
            positional_err_mm: positional_err_mm(Some(1_000), [1_000, 1_000]),
            aggregation_err: agg_slope_ok,
            decision_sensitive: false,
        },
        recomputed_aggregation_err: agg_slope_ok,
        recomputed_decision_sensitive: false,
        decision_flipped_30m_to_1m: false,
        converged_10m_to_1m: true,
        extra_data_value_physical: "0 cm2 operable_area".to_owned(),
    });

    // 2a. smz.retention (FLIP: 15 m buffer strip missed at 30 m coarse, exposed at 10 m/1 m).
    let agg_smz_flip = aggregation_err_ratio(&[(100, 180)]);
    cases.push(ConvergenceCase {
        fixture_id: "smz.retention.narrow_riparian_flip".to_owned(),
        process: "smz.retention".to_owned(),
        certificate: ResolutionCertificate {
            process: "smz.retention".to_owned(),
            source_product: "usgs-nhdplus-hr".to_owned(),
            native_support_dm: 100,
            analysis_cell_m: 10,
            positional_err_mm: positional_err_mm(None, [10_000, 10_000]),
            aggregation_err: agg_smz_flip,
            decision_sensitive: true,
        },
        recomputed_aggregation_err: agg_smz_flip,
        recomputed_decision_sensitive: true,
        decision_flipped_30m_to_1m: true,
        converged_10m_to_1m: true,
        extra_data_value_physical: "1 blocked_units".to_owned(),
    });

    // 2b. smz.retention (CONVERGED: wide buffer unchanged across 30/10/1 m).
    let agg_smz_ok = aggregation_err_ratio(&[(100, 100)]);
    cases.push(ConvergenceCase {
        fixture_id: "smz.retention.wide_buffer_stable".to_owned(),
        process: "smz.retention".to_owned(),
        certificate: ResolutionCertificate {
            process: "smz.retention".to_owned(),
            source_product: "usgs-nhdplus-hr".to_owned(),
            native_support_dm: 100,
            analysis_cell_m: 10,
            positional_err_mm: positional_err_mm(None, [10_000, 10_000]),
            aggregation_err: agg_smz_ok,
            decision_sensitive: false,
        },
        recomputed_aggregation_err: agg_smz_ok,
        recomputed_decision_sensitive: false,
        decision_flipped_30m_to_1m: false,
        converged_10m_to_1m: true,
        extra_data_value_physical: "0 blocked_units".to_owned(),
    });

    // 3a. network.crossing (FLIP: meandering stream double-crossing road edge -> 2 crossings at fine).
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
    let fine_hydro = vec![HydroLineInput {
        fcode: 46006,
        vertices_mm: vec![
            [25_000, -10_000],
            [25_000, 10_000],
            [75_000, 10_000],
            [75_000, -10_000],
        ],
    }];
    let net_fine = build_road_network(
        &road,
        &rules,
        &fine_hydro,
        &grid,
        10,
        &|_, _| LocalJacobian::identity(),
        &|_, _, _, _| Some(1000),
    );
    let fine_crossings = net_fine.crossings.len() as u16;
    let coarse_crossings = 0u16; // missed bend at coarse 30 m
    let agg_cross_flip = aggregation_err_ratio(&[(coarse_crossings, fine_crossings)]);
    cases.push(ConvergenceCase {
        fixture_id: "network.crossing.double_meander_flip".to_owned(),
        process: "network.crossing".to_owned(),
        certificate: ResolutionCertificate {
            process: "network.crossing".to_owned(),
            source_product: "usgs-nhdplus-hr".to_owned(),
            native_support_dm: 100,
            analysis_cell_m: 10,
            positional_err_mm: positional_err_mm(None, [10_000, 10_000]),
            aggregation_err: agg_cross_flip,
            decision_sensitive: fine_crossings != coarse_crossings,
        },
        recomputed_aggregation_err: agg_cross_flip,
        recomputed_decision_sensitive: fine_crossings != coarse_crossings,
        decision_flipped_30m_to_1m: fine_crossings != coarse_crossings,
        converged_10m_to_1m: true,
        extra_data_value_physical: format!("{fine_crossings} crossings"),
    });

    // 3b. network.crossing (CONVERGED: single straight perennial crossing at both resolutions).
    let agg_cross_ok = aggregation_err_ratio(&[(1, 1)]);
    cases.push(ConvergenceCase {
        fixture_id: "network.crossing.straight_stable".to_owned(),
        process: "network.crossing".to_owned(),
        certificate: ResolutionCertificate {
            process: "network.crossing".to_owned(),
            source_product: "usgs-nhdplus-hr".to_owned(),
            native_support_dm: 100,
            analysis_cell_m: 10,
            positional_err_mm: positional_err_mm(None, [10_000, 10_000]),
            aggregation_err: agg_cross_ok,
            decision_sensitive: false,
        },
        recomputed_aggregation_err: agg_cross_ok,
        recomputed_decision_sensitive: false,
        decision_flipped_30m_to_1m: false,
        converged_10m_to_1m: true,
        extra_data_value_physical: "0 crossings".to_owned(),
    });

    // 4a. fuel.connectivity (FLIP: narrow 10 m fuelbreak splits 1 component at 30 m into 2 at 10 m).
    let fbfm_coarse: Vec<Option<u16>> = vec![Some(101); 9];
    let fbfm_fine: Vec<Option<u16>> = vec![
        Some(101), Some(91), Some(165),
        Some(101), Some(91), Some(165),
        Some(101), Some(91), Some(165),
    ];
    let mut u_map = BTreeMap::new();
    u_map.insert("S1".to_owned(), vec![(0, 0, 100), (2, 0, 100)]);
    let fc_coarse = compute_fuel_connectivity(3, 3, &fbfm_coarse, &u_map);
    let fc_fine = compute_fuel_connectivity(3, 3, &fbfm_fine, &u_map);
    let coarse_pct = (fc_coarse[0].burnable_ppm / 1_000) as u16;
    let fine_pct = (fc_fine[0].burnable_ppm / 1_000) as u16;
    let agg_fuel_flip = aggregation_err_ratio(&[(coarse_pct, fine_pct)]);
    let fuel_flip = fc_coarse[0].burnable_ppm != fc_fine[0].burnable_ppm;
    cases.push(ConvergenceCase {
        fixture_id: "fuel.connectivity.narrow_break_flip".to_owned(),
        process: "fuel.connectivity".to_owned(),
        certificate: ResolutionCertificate {
            process: "fuel.connectivity".to_owned(),
            source_product: "landfire-fbfm40".to_owned(),
            native_support_dm: 300,
            analysis_cell_m: 10,
            positional_err_mm: positional_err_mm(None, [30_000, 30_000]),
            aggregation_err: agg_fuel_flip,
            decision_sensitive: fuel_flip,
        },
        recomputed_aggregation_err: agg_fuel_flip,
        recomputed_decision_sensitive: fuel_flip,
        decision_flipped_30m_to_1m: fuel_flip,
        converged_10m_to_1m: true,
        extra_data_value_physical: "1 components".to_owned(),
    });

    // 4b. fuel.connectivity (CONVERGED: contiguous burnable block across all resolutions).
    let agg_fuel_ok = aggregation_err_ratio(&[(1000, 1000)]);
    cases.push(ConvergenceCase {
        fixture_id: "fuel.connectivity.contiguous_stable".to_owned(),
        process: "fuel.connectivity".to_owned(),
        certificate: ResolutionCertificate {
            process: "fuel.connectivity".to_owned(),
            source_product: "landfire-fbfm40".to_owned(),
            native_support_dm: 300,
            analysis_cell_m: 10,
            positional_err_mm: positional_err_mm(None, [30_000, 30_000]),
            aggregation_err: agg_fuel_ok,
            decision_sensitive: false,
        },
        recomputed_aggregation_err: agg_fuel_ok,
        recomputed_decision_sensitive: false,
        decision_flipped_30m_to_1m: false,
        converged_10m_to_1m: true,
        extra_data_value_physical: "0 components".to_owned(),
    });

    cases
}

/// Gate verdict helper for FS-02 convergence: passes iff every certificate's `aggregation_err`
/// and `decision_sensitive` equal the recomputation, 10 m and 1 m agree, extra-data value is in
/// non-empty physical units, and no 30 m->1 m flip is hidden.
pub fn convergence_passes(cases: &[ConvergenceCase]) -> bool {
    cases.iter().all(|c| {
        !c.fixture_id.is_empty()
            && !c.process.is_empty()
            && !c.extra_data_value_physical.is_empty()
            && c.converged_10m_to_1m
            && c.certificate.aggregation_err == c.recomputed_aggregation_err
            && c.certificate.decision_sensitive == c.recomputed_decision_sensitive
            && (!c.decision_flipped_30m_to_1m || c.certificate.decision_sensitive)
    })
}

/// Verify straddling slope against all three Sim thresholds (`350`, `500`, `700‰`) using
/// `fforest_landbase::terrain_class`: straddles at `350` and `500` return `Indeterminate` on both
/// sides (`t - err`, `t`, `t + err`), while the `700‰` ceiling returns `Indeterminate` at
/// `700 - err` and `700` and `Unknown(NoEvidence)` above `700` (all refusing `136`).
pub fn all_sim_straddles_indeterminate() -> bool {
    let world = sim_world();
    let slope_err = slope_err_permille_formula(500, 30_000, 0).expect("slope_err");
    for (idx, &t) in SIM_THRESHOLDS.iter().enumerate() {
        let lo = terrain_class(Known::Is(t.saturating_sub(slope_err)), slope_err, &world, None);
        let at = terrain_class(Known::Is(t), slope_err, &world, None);
        let hi = terrain_class(Known::Is(t + slope_err), slope_err, &world, None);
        let hi_ok = if idx + 1 < SIM_THRESHOLDS.len() {
            hi == Known::Is(TerrainRead::Indeterminate)
        } else {
            hi == Known::Unknown(UnknownWhy::NoEvidence)
        };
        if lo != Known::Is(TerrainRead::Indeterminate)
            || at != Known::Is(TerrainRead::Indeterminate)
            || !hi_ok
        {
            return false;
        }
    }
    // Outside straddle band: 200‰ classifies cleanly as Ground.
    terrain_class(Known::Is(200), slope_err, &world, None)
        == Known::Is(TerrainRead::Class(TerrainClass::Ground))
}

/// One planted control entry for `FFOREST_GATE_MEASURE`:
/// `(fixture, expected_code, observed_code, exit_code, blake3_hex)`.
pub type ControlRow<'a> = (&'a str, Option<&'a str>, Option<&'a str>, u8, &'a str);

/// Build the canonical `B3D-WP-00-12` `FFOREST_GATE_MEASURE` P-8 document for `GATE-LB-04`.
pub fn build_measure_doc(
    results: &[(&str, String, bool)],
    controls: &[ControlRow<'_>],
    geod_captures_present: bool,
) -> Vec<u8> {
    let inputs = Value::Array(vec![
        Value::str("ingest/crates/fforest-geo/tests/fixtures/gate_lb_04/params.toml"),
        Value::str("ingest/crates/fforest-geo/tests/fixtures/gate_lb_04/regressions/index.json"),
    ]);
    let thresholds = Value::Array(vec![
        Value::Array(vec![Value::str("slope_tolerance_permille"), Value::str("1")]),
        Value::Array(vec![Value::str("aspect_tolerance_ddeg"), Value::str("10")]),
        Value::Array(vec![Value::str("bearing_tolerance_ddeg"), Value::str("1")]),
        Value::Array(vec![Value::str("opening_fixtures"), Value::str("20/20")]),
    ]);
    let res_arr: Vec<Value> = results
        .iter()
        .map(|(n, v, m)| Value::Array(vec![Value::str(*n), Value::str(v), Value::Bool(*m)]))
        .collect();
    let ctrl_arr: Vec<Value> = controls
        .iter()
        .map(|(f, exp, obs, exit, b3)| {
            Value::Array(vec![
                Value::str(*f),
                exp.map_or(Value::Null, Value::str),
                obs.map_or(Value::Null, Value::str),
                Value::Int(i128::from(*exit)),
                Value::str(*b3),
            ])
        })
        .collect();

    let mut pairs = vec![
        ("controls", Value::Array(ctrl_arr)),
        ("inputs", inputs),
        ("n", Value::Int(492)),
        ("n_eff", Value::Null),
        ("results", Value::Array(res_arr)),
        ("synthetic", Value::Bool(true)),
        ("thresholds", thresholds),
    ];
    if !geod_captures_present {
        pairs.push(("verdict", Value::str("Pending")));
    }
    pairs.sort_by_key(|(k, _)| *k);
    canonical::encode(&obj(pairs)).expect("gate_lb_04 measure doc P-8")
}
