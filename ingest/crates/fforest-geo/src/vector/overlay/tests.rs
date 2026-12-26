use std::collections::BTreeMap;

use fforest_core::ids::Digest32;
use fforest_core::rand::{draw, seed_root};
use fforest_core::refusal::{ExitCode, REF_130, REF_131};

use super::bigint::BigRat;
use super::{
    GridSpec, OverlayPolygon, extract_opening_patches, largest_remainder_round,
    overlay_grid, pack_face_id, stage5_receipt_row, unpack_face_id,
};
use crate::vector::{PolygonMm, RingMm};

fn rect_poly(x0: i64, y0: i64, x1: i64, y1: i64) -> PolygonMm {
    PolygonMm {
        exterior: RingMm(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]),
        holes: Vec::new(),
    }
}

fn grid_30m() -> GridSpec {
    GridSpec {
        cell_m: 30,
        tile_cells: 1_024,
        grid_origin_mm: [0, 0],
    }
}

fn unit_total_cm2(res: &super::OverlayResult, layer: usize, unit: &str) -> u64 {
    let mut sum = 0u64;
    for cell in &res.cells {
        for f in &cell.faces {
            if f.slots[layer].contains(unit) {
                sum += u64::from(f.area_cm2);
            }
        }
    }
    sum
}

fn layer_union_cm2(res: &super::OverlayResult, layer: usize) -> u64 {
    let mut sum = 0u64;
    for cell in &res.cells {
        for f in &cell.faces {
            if !f.slots[layer].is_empty() {
                sum += u64::from(f.area_cm2);
            }
        }
    }
    sum
}

// ----------------------------------------------------------------------------- Analytic coverage tests

#[test]
fn coverage_analytic_rectangle_exact() {
    // 45 m x 75 m axis-aligned stand on grid lines: covers 2x3 cells (1 full, 1 half-x, 1 half-y,
    // 1 quarter, etc.): total exact area = 45 * 75 * 10_000 = 33_750_000 cm^2.
    let poly = OverlayPolygon {
        layer: 0,
        unit_key: "S1".to_owned(),
        source_id: "stands".to_owned(),
        fid: 1,
        polygon: rect_poly(0, 0, 45_000, 75_000),
    };
    let res = overlay_grid(&grid_30m(), &[poly], &[]).expect("overlay succeeds");
    assert_eq!(res.cells_stored, 6);
    assert_eq!(res.tiles_stored, 1);
    for c in &res.cells {
        let s: u64 = c.faces.iter().map(|f| u64::from(f.area_cm2)).sum();
        assert_eq!(s, 9_000_000);
        // Zero rounding remainder on grid-aligned rectangle: every face exact integer cm^2!
        for f in &c.faces {
            assert_eq!(f.exact_area_cm2, BigRat::from_u64(u64::from(f.area_cm2)));
        }
    }
    assert_eq!(unit_total_cm2(&res, 0, "S1"), 33_750_000);
}

#[test]
fn coverage_analytic_triangle_rational() {
    // Right triangle with vertices (0, 0), (50_000, 0), (0, 70_000) mm:
    // Hypotenuse cuts cells at non-integer rational points (e.g. x=30_000 -> y=28_000;
    // y=30_000 -> x=200_000/7 mm, y=60_000 -> x=50_000/7 mm).
    // Exact area = 0.5 * 50 * 70 * 10_000 = 17_500_000 cm^2.
    let tri = PolygonMm {
        exterior: RingMm(vec![[0, 0], [50_000, 0], [0, 70_000], [0, 0]]),
        holes: Vec::new(),
    };
    let poly = OverlayPolygon {
        layer: 0,
        unit_key: "TRI".to_owned(),
        source_id: "stands".to_owned(),
        fid: 2,
        polygon: tri,
    };
    let res = overlay_grid(&grid_30m(), &[poly], &[]).expect("triangle overlay");
    let mut exact_sum = BigRat::zero();
    let mut atom_count = 0u64;
    for c in &res.cells {
        let s: u64 = c.faces.iter().map(|f| u64::from(f.area_cm2)).sum();
        assert_eq!(s, 9_000_000);
        for f in &c.faces {
            let diff = f
                .exact_area_cm2
                .sub_ref(&BigRat::from_u64(u64::from(f.area_cm2)))
                .abs();
            assert!(diff < BigRat::one(), "atom rounding error >= 1 cm^2");
            if f.slots[0].contains("TRI") {
                exact_sum = exact_sum.add_ref(&f.exact_area_cm2);
                atom_count += 1;
            }
        }
    }
    assert_eq!(exact_sum, BigRat::from_u64(17_500_000));
    let rounded_tot = unit_total_cm2(&res, 0, "TRI");
    assert!(
        rounded_tot.abs_diff(17_500_000) <= atom_count,
        "rounded={rounded_tot} atoms={atom_count}"
    );
}

#[test]
fn coverage_analytic_polygon_with_hole() {
    // 30 m x 30 m outer square inside cell (0,0) with a 10 m x 10 m interior hole strictly inside:
    // Outer area = 9,000,000 cm^2, hole area = 1,000,000 cm^2, stand net area = 8,000,000 cm^2.
    let poly_mm = PolygonMm {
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
    let poly = OverlayPolygon {
        layer: 0,
        unit_key: "HOLED".to_owned(),
        source_id: "stands".to_owned(),
        fid: 3,
        polygon: poly_mm,
    };
    let res = overlay_grid(&grid_30m(), &[poly], &[]).expect("holed overlay");
    assert_eq!(res.cells_stored, 1);
    assert_eq!(res.cells[0].faces.len(), 2);
    assert_eq!(unit_total_cm2(&res, 0, "HOLED"), 8_000_000);
    let cell_sum: u64 = res.cells[0].faces.iter().map(|f| u64::from(f.area_cm2)).sum();
    assert_eq!(cell_sum, 9_000_000);
}

#[test]
fn coverage_analytic_smz_strip_diagonal() {
    // Diagonal 20 m wide SMZ strip at exact rational slope (3-4-5 Pythagorean right triangle so
    // exact integer mm corners give exact analytic area: length = 100 m = 100_000 mm along (4,3)/5,
    // width = 20 m = 20_000 mm along (-3,4)/5 -> exact area = 2,000 m^2 = 20,000,000 cm^2).
    // P0 = (20_000, 10_000)
    // P1 = P0 + (80_000, 60_000) = (100_000, 70_000)
    // P2 = P1 + (-12_000, 16_000) = (88_000, 86_000)
    // P3 = P0 + (-12_000, 16_000) = (8_000, 26_000)
    let strip = PolygonMm {
        exterior: RingMm(vec![
            [20_000, 10_000],
            [100_000, 70_000],
            [88_000, 86_000],
            [8_000, 26_000],
            [20_000, 10_000],
        ]),
        holes: Vec::new(),
    };
    let poly = OverlayPolygon {
        layer: 2, // Smz slot
        unit_key: "SMZ_1".to_owned(),
        source_id: "smz".to_owned(),
        fid: 4,
        polygon: strip,
    };
    let res = overlay_grid(&grid_30m(), &[poly], &[]).expect("diagonal SMZ strip");
    assert!(res.cells_stored >= 6);
    let mut exact_sum = BigRat::zero();
    let mut smz_atoms = 0u64;
    for c in &res.cells {
        let s: u64 = c.faces.iter().map(|f| u64::from(f.area_cm2)).sum();
        assert_eq!(s, 9_000_000);
        for f in &c.faces {
            if f.slots[2].contains("SMZ_1") {
                exact_sum = exact_sum.add_ref(&f.exact_area_cm2);
                smz_atoms += 1;
            }
        }
    }
    assert_eq!(exact_sum, BigRat::from_u64(20_000_000));
    let rounded = unit_total_cm2(&res, 2, "SMZ_1");
    assert!(rounded.abs_diff(20_000_000) <= smz_atoms);
}

// ----------------------------------------------------------------------------- Largest remainder, disjoint faces, 0 cm^2 faces, 10/10/15 KAT

#[test]
fn largest_remainder_cell_sums_exactly() {
    // 3 faces with exact areas (3_000_000 - 1/3), (3_000_000 - 1/3), (3_000_000 + 2/3):
    // floors = 2_999_999, 2_999_999, 3_000_000 -> remainder D = 2 -> all three have 2/3 rem!
    let a = BigRat::from_i64_pair(8_999_999, 3);
    let b = BigRat::from_i64_pair(8_999_999, 3);
    let c = BigRat::from_i64_pair(9_000_002, 3);
    let out = largest_remainder_round(&[a, b, c], 9_000_000).unwrap();
    let sum: u64 = out.iter().map(|&v| u64::from(v)).sum();
    assert_eq!(sum, 9_000_000);
    // All three have identical fractional part 2/3, so ties break to lowest idx (0 and 1).
    assert_eq!(out, vec![3_000_000, 3_000_000, 3_000_000]);
}

#[test]
fn largest_remainder_ties_lower_idx() {
    // Four faces summing to 10: [2 + 1/2, 2 + 1/2, 2 + 1/2, 2 + 1/2] -> D = 2 -> idx 0 and 1 get +1!
    let half = BigRat::from_i64_pair(5, 2);
    let out = largest_remainder_round(&[half.clone(), half.clone(), half.clone(), half], 10).unwrap();
    assert_eq!(out, vec![3, 3, 2, 2]);
}

#[test]
fn disjoint_same_tuple_faces_kept() {
    // Two disjoint polygons belonging to the SAME stand "S1" inside cell (0,0) -> must remain
    // TWO distinct atoms (plus the surrounding no-data face = 3 faces total).
    let p1 = OverlayPolygon {
        layer: 0,
        unit_key: "S1".to_owned(),
        source_id: "stands".to_owned(),
        fid: 1,
        polygon: rect_poly(2_000, 2_000, 8_000, 8_000),
    };
    let p2 = OverlayPolygon {
        layer: 0,
        unit_key: "S1".to_owned(),
        source_id: "stands".to_owned(),
        fid: 2,
        polygon: rect_poly(15_000, 15_000, 21_000, 21_000),
    };
    let res = overlay_grid(&grid_30m(), &[p1, p2], &[]).unwrap();
    assert_eq!(res.cells_stored, 1);
    let s1_faces: Vec<_> = res.cells[0]
        .faces
        .iter()
        .filter(|f| f.slots[0].contains("S1"))
        .collect();
    assert_eq!(s1_faces.len(), 2, "disjoint same-tuple faces must not merge");
    assert_eq!(s1_faces[0].area_cm2, 360_000);
    assert_eq!(s1_faces[1].area_cm2, 360_000);
}

#[test]
fn zero_area_face_kept_and_counted() {
    // Tiny 3 mm x 3 mm sliver polygon (exact area = 9 mm^2 = 0.09 cm^2 < 0.5 cm^2) inside cell (0,0):
    // surrounding face has exact area 8_999_999.91 cm^2 (rem 0.91 > 0.09), so the sliver rounds
    // to 0 cm^2 and MUST be kept as an atom and counted in `zero_area_faces`!
    let sliver = OverlayPolygon {
        layer: 0,
        unit_key: "SLIVER".to_owned(),
        source_id: "stands".to_owned(),
        fid: 9,
        polygon: rect_poly(1_000, 1_000, 1_003, 1_003),
    };
    let res = overlay_grid(&grid_30m(), &[sliver], &[]).unwrap();
    assert_eq!(res.cells_stored, 1);
    assert_eq!(res.zero_area_faces, 1);
    assert_eq!(res.cells[0].zero_area_faces, 1);
    assert_eq!(res.cells[0].faces.len(), 2);
    let sliver_face = res.cells[0]
        .faces
        .iter()
        .find(|f| f.slots[0].contains("SLIVER"))
        .expect("0 cm^2 sliver face retained");
    assert_eq!(sliver_face.area_cm2, 0);
}

#[test]
fn same_layer_overlap_kat_10_10_15() {
    // GATE-GEO-01 canonical same-layer overlap KAT:
    // Two SMZ strips of 10 cm^2 each (20 mm x 50 mm = 1,000 mm^2 = 10 cm^2) sharing 5 cm^2
    // (10 mm x 50 mm = 500 mm^2 = 5 cm^2): A = 10, B = 10, union = 15 cm^2!
    let smz_a = OverlayPolygon {
        layer: 2,
        unit_key: "SMZ_A".to_owned(),
        source_id: "smz".to_owned(),
        fid: 1,
        polygon: rect_poly(1_000, 1_000, 1_020, 1_050),
    };
    let smz_b = OverlayPolygon {
        layer: 2,
        unit_key: "SMZ_B".to_owned(),
        source_id: "smz".to_owned(),
        fid: 2,
        polygon: rect_poly(1_010, 1_000, 1_030, 1_050),
    };
    let res = overlay_grid(&grid_30m(), &[smz_a, smz_b], &[]).unwrap();
    assert_eq!(unit_total_cm2(&res, 2, "SMZ_A"), 10);
    assert_eq!(unit_total_cm2(&res, 2, "SMZ_B"), 10);
    assert_eq!(layer_union_cm2(&res, 2), 15);
}

// ----------------------------------------------------------------------------- Canonical order, FaceId, openings, caps, L-05 / zero-float scan

#[test]
fn canonical_face_order() {
    // Horizontal split at y = 10_000 mm divides cell (0,0) into bottom [y=0..10_000] and top
    // [y=10_000..30_000]. Smallest quantized vertex (y, x) is (0, 0) < (10_000, 0), so bottom
    // MUST be idx 0 and top idx 1 regardless of input polygon order.
    let top = OverlayPolygon {
        layer: 0,
        unit_key: "TOP".to_owned(),
        source_id: "s".to_owned(),
        fid: 1,
        polygon: rect_poly(0, 10_000, 30_000, 30_000),
    };
    let bot = OverlayPolygon {
        layer: 0,
        unit_key: "BOT".to_owned(),
        source_id: "s".to_owned(),
        fid: 2,
        polygon: rect_poly(0, 0, 30_000, 10_000),
    };
    let res = overlay_grid(&grid_30m(), &[top, bot], &[]).unwrap();
    assert_eq!(res.cells[0].faces.len(), 2);
    assert_eq!(res.cells[0].faces[0].idx, 0);
    assert!(res.cells[0].faces[0].slots[0].contains("BOT"));
    assert_eq!(res.cells[0].faces[1].idx, 1);
    assert!(res.cells[0].faces[1].slots[0].contains("TOP"));
}

#[test]
fn faceid_packing_roundtrip() {
    let cases = [
        (0i16, 0i16, 0u16, 0u16, 0u16),
        (-1, -1, 1023, 1023, 4095),
        (1234, -5678, 512, 777, 2048),
        (32767, -32767, 1, 2, 3),
    ];
    for (ty, tx, r, c, idx) in cases {
        let id = pack_face_id(ty, tx, r, c, idx).unwrap();
        assert_eq!(unpack_face_id(id), (ty, tx, r, c, idx));
    }
    // Overflow caps -> FFOREST-REF-130 (exit 8).
    let e_idx = pack_face_id(0, 0, 0, 0, 4096).unwrap_err();
    assert_eq!(e_idx.code(), REF_130);
    assert_eq!(e_idx.exit(), ExitCode(8));
    let e_row = pack_face_id(0, 0, 1024, 0, 0).unwrap_err();
    assert_eq!(e_row.code(), REF_130);
}

#[test]
fn opening_rings_split_without_slot() {
    // 6x6 pixel grid at 5 m pixels:
    // - 5-pixel patch (admitted under BET-LB-1 >= 5 pixels) inside cell (0,0)
    // - 4-pixel patch (dropped and counted!)
    let mut mask = vec![false; 36];
    // Admitted 5-pixel patch: (0,0),(1,0),(2,0),(0,1),(1,1) -> 5 pixels * 25 m^2 = 1,250,000 cm^2.
    for (x, y) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1)] {
        mask[y * 6 + x] = true;
    }
    // Small 4-pixel patch separated from the 5-pixel patch: (4,4),(5,4),(4,5),(5,5) -> dropped!
    for (x, y) in [(4, 4), (5, 4), (4, 5), (5, 5)] {
        mask[y * 6 + x] = true;
    }
    let (openings, dropped) =
        extract_opening_patches(&mask, 6, 6, [0, 0], [5_000, 5_000], 5, "lcms").unwrap();
    assert_eq!(dropped, 1);
    assert_eq!(openings.len(), 1);

    // Stand covers the entire cell (0,0); opening ring splits the stand face into 2 atoms
    // BOTH having identical `slots[0] == {"S1"}` and NO slot filled by the opening!
    let stand = OverlayPolygon {
        layer: 0,
        unit_key: "S1".to_owned(),
        source_id: "stands".to_owned(),
        fid: 1,
        polygon: rect_poly(0, 0, 30_000, 30_000),
    };
    let mut res = overlay_grid(&grid_30m(), &[stand], &openings).unwrap();
    res.opening_patches_dropped = dropped;
    assert_eq!(res.cells_stored, 1);
    assert_eq!(res.cells[0].faces.len(), 2);
    for f in &res.cells[0].faces {
        assert!(f.slots[0].contains("S1"));
        for s in &f.slots[1..] {
            assert!(s.is_empty(), "opening ring must fill no slot");
        }
    }
    let opened_area: u64 = res.cells[0]
        .faces
        .iter()
        .filter(|f| !f.openings.is_empty())
        .map(|f| u64::from(f.area_cm2))
        .sum();
    assert_eq!(opened_area, 1_250_000);
    assert_eq!(unit_total_cm2(&res, 0, "S1"), 9_000_000);

    // Verify canonical stage-5 receipt row carries sorted counts and zero host/time/path fields.
    let rcpt = stage5_receipt_row(
        vec![Digest32::derive("test/layer", b"s1")],
        vec![("atoms".to_owned(), Digest32::derive("test/atoms", b"a"))],
        &res,
        [1000, 10, 5],
    );
    assert_eq!(rcpt.stage, 5);
    assert_eq!(rcpt.name, "overlay");
    let keys: Vec<&str> = rcpt.counts.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "cells_stored",
            "faces",
            "opening_patches_dropped",
            "opening_rings",
            "tiles_stored",
            "zero_area_faces",
        ]
    );
}

#[test]
fn invalid_quantized_polygon_refused_131_before_overlay() {
    // Bowtie polygon must refuse FFOREST-REF-131 (exit 3) before overlay starts (B3D-WP-04-66).
    let bowtie = PolygonMm {
        exterior: RingMm(vec![
            [0, 0],
            [10_000, 10_000],
            [10_000, 0],
            [0, 10_000],
            [0, 0],
        ]),
        holes: Vec::new(),
    };
    let poly = OverlayPolygon {
        layer: 0,
        unit_key: "BAD".to_owned(),
        source_id: "stands".to_owned(),
        fid: 77,
        polygon: bowtie,
    };
    let err = overlay_grid(&grid_30m(), &[poly], &[]).unwrap_err();
    assert_eq!(err.code(), REF_131);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn predicates_from_l05_only() {
    // Stage 5 overlay must contain ZERO floating-point types or operations anywhere.
    let files = [
        ("overlay/bigint.rs", include_str!("bigint.rs")),
        ("overlay/mod.rs", include_str!("mod.rs")),
    ];
    for (name, src) in files {
        for (idx, line) in src.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            for pat in ["f32", "f64", "atan2", "mul_add"] {
                assert!(
                    !trimmed.contains(pat),
                    "forbidden float token `{pat}` in {name}:{}",
                    idx + 1
                );
            }
        }
    }
}

// ----------------------------------------------------------------------------- Plan-named property test: 1,000 seeded multi-layer scenes

#[test]
fn coverage_sums_to_cell_area() {
    let grid = grid_30m();
    let (_, key) = seed_root("BD-137/coverage_sums_to_cell_area/v1", 137);

    // 1,000 seeded scenes over a 4x4 cell grid (0..120_000 mm) with up to 4 layers, polygons with
    // holes, tilted edges, and same-layer overlaps.
    for scene in 0..1_000u64 {
        let mut polys = Vec::new();
        let w = draw(&key, scene * 16);
        let n_polys = 2 + (w[0] as usize % 4); // 2..=5 polygons per scene

        for p_idx in 0..n_polys {
            let d0 = draw(&key, scene * 16 + 1 + (p_idx as u64) * 2);
            let d1 = draw(&key, scene * 16 + 2 + (p_idx as u64) * 2);
            let layer = (d0[0] as usize) % 4;
            let unit_key = format!("L{layer}_U{}", d0[1] % 3); // allows same-layer overlaps

            let x0 = i64::from(d0[2] % 90_000);
            let y0 = i64::from(d0[3] % 90_000);
            let dx = 6_000 + i64::from(d1[0] % 24_000);
            let dy = 6_000 + i64::from(d1[1] % 24_000);
            let shape = d1[2] % 3;

            let polygon = match shape {
                0 => {
                    // Axis-aligned rectangle with optional centered hole.
                    let mut holes = Vec::new();
                    if (d1[3] & 1) == 1 && dx >= 12_000 && dy >= 12_000 {
                        holes.push(RingMm(vec![
                            [x0 + 3_000, y0 + 3_000],
                            [x0 + 3_000, y0 + dy - 3_000],
                            [x0 + dx - 3_000, y0 + dy - 3_000],
                            [x0 + dx - 3_000, y0 + 3_000],
                            [x0 + 3_000, y0 + 3_000],
                        ]));
                    }
                    PolygonMm {
                        exterior: RingMm(vec![
                            [x0, y0],
                            [x0 + dx, y0],
                            [x0 + dx, y0 + dy],
                            [x0, y0 + dy],
                            [x0, y0],
                        ]),
                        holes,
                    }
                }
                1 => {
                    // Triangle cutting cells diagonally at rational coordinates.
                    PolygonMm {
                        exterior: RingMm(vec![[x0, y0], [x0 + dx, y0], [x0, y0 + dy], [x0, y0]]),
                        holes: Vec::new(),
                    }
                }
                _ => {
                    // Strictly convex non-axis-aligned parallelogram:
                    // u = (dx, skew1), v = (skew2, dy) with dx,dy >= 6000 and skew <= 4000
                    // guarantees det(u, v) = dx*dy - skew1*skew2 >= 20_000_000 > 0.
                    let skew1 = 1_000 + i64::from(d1[3] % 3_000);
                    let skew2 = 1_000 + i64::from((d1[3] >> 8) % 3_000);
                    PolygonMm {
                        exterior: RingMm(vec![
                            [x0, y0],
                            [x0 + dx, y0 + skew1],
                            [x0 + dx + skew2, y0 + dy + skew1],
                            [x0 + skew2, y0 + dy],
                            [x0, y0],
                        ]),
                        holes: Vec::new(),
                    }
                }
            };

            polys.push(OverlayPolygon {
                layer,
                unit_key,
                source_id: format!("scene_{scene}"),
                fid: p_idx as u64,
                polygon,
            });
        }

        let res = overlay_grid(&grid, &polys, &[]).expect("seeded valid scene overlays cleanly");
        for cell in &res.cells {
            // 1. Every stored cell's atoms sum to EXACTLY 9,000,000 cm^2.
            let cell_sum: u64 = cell.faces.iter().map(|f| u64::from(f.area_cm2)).sum();
            assert_eq!(cell_sum, 9_000_000, "scene {scene} cell sum mismatch");

            // 2. Every atom is strictly within 1 cm^2 of its exact rational area.
            for f in &cell.faces {
                let err = f
                    .exact_area_cm2
                    .sub_ref(&BigRat::from_u64(u64::from(f.area_cm2)))
                    .abs();
                assert!(err < BigRat::one(), "scene {scene} atom rounding err >= 1 cm^2");
            }

            // 3. For every layer, layer union == cell_area - empty_slot_area, and each unit total
            //    equals Σ matching atoms.
            for layer in 0..6 {
                let mut union_cm2 = 0u64;
                let mut empty_cm2 = 0u64;
                let mut by_unit: BTreeMap<&str, u64> = BTreeMap::new();
                for f in &cell.faces {
                    let a = u64::from(f.area_cm2);
                    if f.slots[layer].is_empty() {
                        empty_cm2 += a;
                    } else {
                        union_cm2 += a;
                        for u in &f.slots[layer] {
                            *by_unit.entry(u.as_str()).or_insert(0) += a;
                        }
                    }
                }
                assert_eq!(
                    union_cm2 + empty_cm2,
                    9_000_000,
                    "scene {scene} layer {layer} union + empty != 9,000,000"
                );
                for (u, tot) in by_unit {
                    let direct: u64 = cell
                        .faces
                        .iter()
                        .filter(|f| f.slots[layer].contains(u))
                        .map(|f| u64::from(f.area_cm2))
                        .sum();
                    assert_eq!(tot, direct);
                }
            }
        }
    }
}
