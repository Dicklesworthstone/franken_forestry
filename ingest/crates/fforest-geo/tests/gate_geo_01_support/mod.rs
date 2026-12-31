//! Shared deterministic `SeedRoot("GATE-GEO-01/v1")` fixture generator, independent `i128`
//! exact shoelace analytic area oracle, coverage conservation verifier, and overlap KAT
//! (`BD-142`, `B3D-WP-04-80`).
//!
//! Zero `unsafe`, zero `#[allow]`, zero platform libm transcendentals (routes trig strictly
//! through `fforest_geo::crs::det_math`). Every area conservation comparison is strictly exact
//! integer arithmetic (`i128`, never float).

use std::f64::consts::TAU;

use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::Digest32;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::rand::seed_root;
use fforest_geo::crs::det_math::{det_exp, det_ln, det_sin_cos};
use fforest_geo::vector::{
    FeatureRef, GeometryMm, GridSpec, OverlayPolygon, PolygonMm, RingMm, overlay_grid,
    validate_quantized,
};

pub const GATE_GEO_01_DOMAIN: &str = "GATE-GEO-01/v1";
pub const CELL_M: u16 = 30;
pub const CELL_AREA_CM2: u64 = 9_000_000;
pub const TILE_CELLS: u32 = 1_024;
/// Exact EPSG:5070 tile origin in integer mm (`(200 km, 900 km)` — Sabine Pine CONUS interior).
pub const TILE_ORIGIN_MM: [i64; 2] = [200_000_000, 900_000_000];
/// 1 international acre in square millimetres: `4,046.8564224 m² = 4,046,856,422.4 mm²`.
pub const ACRE_MM2: f64 = 4_046_856_422.4;
pub const MIN_STAND_AC: f64 = 5.0;
pub const MAX_STAND_AC: f64 = 200.0;
pub const SMZ_WIDTHS_MM: [i64; 2] = [15_240, 30_480];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StandFamily {
    Convex,
    Concave,
    Holed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedStand {
    pub id: String,
    pub family: StandFamily,
    pub polygon: PolygonMm,
    pub vertex_count: usize,
    /// Exact doubled analytic area in mm² (`2 * A_mm2`), computed independently in `i128`.
    pub analytic_area_mm2_x2: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedSmz {
    pub id: String,
    pub segment_count: usize,
    pub length_mm: u64,
    pub width_mm: i64,
    pub polygon: PolygonMm,
    /// Exact doubled analytic area in mm² (`2 * A_mm2`), computed independently in `i128`.
    pub analytic_area_mm2_x2: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateGeo01Battery {
    pub replicate: u32,
    pub stands: Vec<GeneratedStand>,
    pub smz_strips: Vec<GeneratedSmz>,
    pub fixture_set_digest: Digest32,
}

struct StreamRng {
    key: [u32; 2],
    tile: u32,
    stream_tag: u32,
    replicate: u32,
    ctr: u32,
    buf: [u32; 4],
    idx: usize,
}

impl StreamRng {
    fn new(stream_name: &str, replicate: u32) -> Self {
        let stream_hash = Digest32::derive("GATE-GEO-01/stream", stream_name.as_bytes());
        let stream_tag = u32::from_le_bytes([
            stream_hash.0[0],
            stream_hash.0[1],
            stream_hash.0[2],
            stream_hash.0[3],
        ]);
        let (_, pk) = seed_root(GATE_GEO_01_DOMAIN, stream_tag);
        Self {
            key: [pk.seed as u32, (pk.seed >> 32) as u32],
            tile: pk.tile,
            stream_tag,
            replicate,
            ctr: 0,
            buf: [0; 4],
            idx: 4,
        }
    }

    fn next_u32(&mut self) -> u32 {
        if self.idx >= 4 {
            self.buf = philox4x32_10(
                [self.ctr, self.replicate, self.tile, self.stream_tag],
                self.key,
            );
            self.ctr = self.ctr.wrapping_add(1);
            self.idx = 0;
        }
        let v = self.buf[self.idx];
        self.idx += 1;
        v
    }

    fn next_u64(&mut self) -> u64 {
        let lo = u64::from(self.next_u32());
        let hi = u64::from(self.next_u32());
        (hi << 32) | lo
    }

    fn uniform_01(&mut self) -> f64 {
        // Strict open-upper `[0, 1)` from 53 deterministic integer bits.
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }

    fn range_usize(&mut self, lo: usize, hi_inclusive: usize) -> usize {
        let span = (hi_inclusive - lo + 1) as u64;
        lo + (self.next_u64() % span) as usize
    }
}

/// Independent test-only exact `i128` shoelace doubled signed area in mm².
pub fn exact_ring_signed_area2_mm2(ring: &[[i64; 2]]) -> i128 {
    let mut sum = 0i128;
    for w in ring.windows(2) {
        sum += i128::from(w[0][0]) * i128::from(w[1][1])
            - i128::from(w[1][0]) * i128::from(w[0][1]);
    }
    sum
}

/// Independent test-only exact `i128` doubled analytic polygon area in mm² (exterior minus holes).
pub fn exact_polygon_area_mm2_x2(poly: &PolygonMm) -> i128 {
    let mut total = exact_ring_signed_area2_mm2(&poly.exterior.0).abs();
    for h in &poly.holes {
        total -= exact_ring_signed_area2_mm2(&h.0).abs();
    }
    total
}

fn round_mm(v: f64) -> i64 {
    v.round_ties_even() as i64
}

fn build_convex_ring(
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    rot: f64,
    n: usize,
    cw: bool,
) -> RingMm {
    let (s_rot, c_rot) = det_sin_cos(rot);
    let mut pts = Vec::with_capacity(n + 1);
    for k in 0..n {
        let idx = if cw { (n - k) % n } else { k };
        let theta = TAU * (idx as f64) / (n as f64);
        let (st, ct) = det_sin_cos(theta);
        let lx = rx * ct;
        let ly = ry * st;
        let gx = cx + lx * c_rot - ly * s_rot;
        let gy = cy + lx * s_rot + ly * c_rot;
        pts.push([round_mm(gx), round_mm(gy)]);
    }
    pts.push(pts[0]);
    RingMm(pts)
}

fn build_concave_ring(
    cx: f64,
    cy: f64,
    base_r: f64,
    rot: f64,
    n: usize,
    rng: &mut StreamRng,
) -> RingMm {
    // Star-shaped ring with alternating inward notches (0.55..0.72 * R) and outer peaks
    // (1.05..1.25 * R) at strictly increasing angles: mathematically guaranteed simple & concave.
    let mut pts = Vec::with_capacity(n + 1);
    for k in 0..n {
        let theta = rot + TAU * (k as f64) / (n as f64);
        let (st, ct) = det_sin_cos(theta);
        let u = rng.uniform_01();
        let factor = if k % 2 == 1 {
            0.55 + 0.17 * u
        } else {
            1.05 + 0.20 * u
        };
        let r = base_r * factor;
        pts.push([round_mm(cx + r * ct), round_mm(cy + r * st)]);
    }
    pts.push(pts[0]);
    RingMm(pts)
}

fn scale_polygon_to_area_range(
    poly: PolygonMm,
    cx: f64,
    cy: f64,
    target_area_mm2: f64,
) -> PolygonMm {
    let cur_area_mm2 = (exact_polygon_area_mm2_x2(&poly) as f64) / 2.0;
    let s = (target_area_mm2 / cur_area_mm2).sqrt();
    let scale_ring = |ring: &RingMm| -> RingMm {
        let m = ring.0.len() - 1;
        let mut pts = Vec::with_capacity(m + 1);
        for &[x, y] in &ring.0[..m] {
            let nx = cx + ((x as f64) - cx) * s;
            let ny = cy + ((y as f64) - cy) * s;
            pts.push([round_mm(nx), round_mm(ny)]);
        }
        pts.push(pts[0]);
        RingMm(pts)
    };
    PolygonMm {
        exterior: scale_ring(&poly.exterior),
        holes: poly.holes.iter().map(scale_ring).collect(),
    }
}

fn generate_stand(idx: usize, family: StandFamily, rng: &mut StreamRng) -> GeneratedStand {
    // Log-uniform area in [5.5, 190] ac so integer quantization stays strictly inside [5, 200] ac.
    let ln_min = det_ln(5.5);
    let ln_max = det_ln(190.0);
    let target_ac = det_exp(ln_min + rng.uniform_01() * (ln_max - ln_min));
    let target_area_mm2 = target_ac * ACRE_MM2;

    // Uniform random sub-cell offset inside tile (0, 0) with 2 km border margin so the whole
    // stand stays strictly inside the single 30.72 km tile.
    let cell_x = rng.range_usize(70, 950) as i64;
    let cell_y = rng.range_usize(70, 950) as i64;
    let sub_x = (rng.next_u64() % 30_000) as i64;
    let sub_y = (rng.next_u64() % 30_000) as i64;
    let cx = (TILE_ORIGIN_MM[0] + cell_x * 30_000 + sub_x) as f64;
    let cy = (TILE_ORIGIN_MM[1] + cell_y * 30_000 + sub_y) as f64;
    let rot = rng.uniform_01() * TAU;

    let (raw_poly, vertex_count) = match family {
        StandFamily::Convex => {
            let n = rng.range_usize(4, 64);
            let aspect = 0.65 + 0.35 * rng.uniform_01();
            let base_r = (target_area_mm2 / (std::f64::consts::PI * aspect)).sqrt();
            let exterior = build_convex_ring(cx, cy, base_r, base_r * aspect, rot, n, false);
            (
                PolygonMm {
                    exterior,
                    holes: Vec::new(),
                },
                n,
            )
        }
        StandFamily::Concave => {
            let n = rng.range_usize(6, 64);
            let base_r = (target_area_mm2 / std::f64::consts::PI).sqrt();
            let exterior = build_concave_ring(cx, cy, base_r, rot, n, rng);
            (
                PolygonMm {
                    exterior,
                    holes: Vec::new(),
                },
                n,
            )
        }
        StandFamily::Holed => {
            let n_hole = rng.range_usize(4, 8);
            let n_ext = rng.range_usize(4, 64 - n_hole);
            let aspect = 0.72 + 0.28 * rng.uniform_01();
            let base_r = (target_area_mm2 / (0.91 * std::f64::consts::PI * aspect)).sqrt();
            let exterior = build_convex_ring(cx, cy, base_r, base_r * aspect, rot, n_ext, false);
            let hole = build_convex_ring(
                cx,
                cy,
                base_r * 0.30,
                base_r * aspect * 0.30,
                rot + 0.25,
                n_hole,
                true,
            );
            (
                PolygonMm {
                    exterior,
                    holes: vec![hole],
                },
                n_ext + n_hole,
            )
        }
    };

    let polygon = scale_polygon_to_area_range(raw_poly, cx, cy, target_area_mm2);
    let analytic_area_mm2_x2 = exact_polygon_area_mm2_x2(&polygon);
    GeneratedStand {
        id: format!("ST-{idx:03}"),
        family,
        polygon,
        vertex_count,
        analytic_area_mm2_x2,
    }
}

fn generate_smz_strip(idx: usize, rng: &mut StreamRng) -> GeneratedSmz {
    let seg_count = rng.range_usize(2, 8);
    // Total length in [220 m, 1,950 m] (strictly inside [200 m, 2 km]), split across seg_count
    // segments each >= 50 m long (guaranteeing inner mitre offset <= 4.8 m << seg_len/2).
    let min_total_m = (seg_count as f64) * 55.0;
    let lo_m = min_total_m.max(220.0);
    let hi_m = 1_950.0;
    let target_len_m = lo_m + rng.uniform_01() * (hi_m - lo_m);
    let width_mm = SMZ_WIDTHS_MM[(rng.next_u32() as usize) % SMZ_WIDTHS_MM.len()];
    let half_w = (width_mm as f64) * 0.5;

    // Start inside the interior of tile (0, 0) with 3 km border margin.
    let cell_x = rng.range_usize(120, 900) as i64;
    let cell_y = rng.range_usize(120, 900) as i64;
    let sub_x = (rng.next_u64() % 30_000) as i64;
    let sub_y = (rng.next_u64() % 30_000) as i64;
    let mut x = (TILE_ORIGIN_MM[0] + cell_x * 30_000 + sub_x) as f64;
    let mut y = (TILE_ORIGIN_MM[1] + cell_y * 30_000 + sub_y) as f64;
    let start_heading = rng.uniform_01() * TAU;
    let mut heading = start_heading;
    let max_drift = 75.0 * (std::f64::consts::PI / 180.0);

    let mut raw_weights = Vec::with_capacity(seg_count);
    let mut w_sum = 0.0_f64;
    for _ in 0..seg_count {
        let w = 0.7 + 0.6 * rng.uniform_01();
        raw_weights.push(w);
        w_sum += w;
    }

    let mut center = Vec::with_capacity(seg_count + 1);
    center.push([x, y]);
    let mut total_len_mm = 0.0_f64;
    for (s_i, w) in raw_weights.into_iter().enumerate() {
        if s_i > 0 {
            // Bounded gentle turn in [-28°, +28°] clamped to [-75°, +75°] total drift from
            // `start_heading`: strictly monotone along initial heading, guaranteeing zero
            // self-intersection for every replicate.
            let turn_deg = -28.0 + 56.0 * rng.uniform_01();
            let candidate = heading + turn_deg * (std::f64::consts::PI / 180.0);
            heading = candidate.clamp(start_heading - max_drift, start_heading + max_drift);
        }
        let seg_mm = (target_len_m * 1_000.0) * (w / w_sum);
        let (sh, ch) = det_sin_cos(heading);
        x += seg_mm * ch;
        y += seg_mm * sh;
        total_len_mm += seg_mm;
        center.push([x, y]);
    }

    // Compute unit left normals (-dy/len, dx/len) per segment and exact mitre offset at joins.
    let mut normals = Vec::with_capacity(seg_count);
    for seg in center.windows(2) {
        let dx = seg[1][0] - seg[0][0];
        let dy = seg[1][1] - seg[0][1];
        let len = (dx * dx + dy * dy).sqrt();
        normals.push([-dy / len, dx / len]);
    }

    let mut left_pts = Vec::with_capacity(seg_count + 1);
    let mut right_pts = Vec::with_capacity(seg_count + 1);
    for k in 0..=seg_count {
        let [px, py] = center[k];
        let (ox, oy) = if k == 0 {
            (normals[0][0] * half_w, normals[0][1] * half_w)
        } else if k == seg_count {
            (
                normals[seg_count - 1][0] * half_w,
                normals[seg_count - 1][1] * half_w,
            )
        } else {
            let n0 = normals[k - 1];
            let n1 = normals[k];
            let bx = n0[0] + n1[0];
            let by = n0[1] + n1[1];
            let denom = bx * n0[0] + by * n0[1];
            let scale = half_w / denom;
            (bx * scale, by * scale)
        };
        left_pts.push([round_mm(px + ox), round_mm(py + oy)]);
        right_pts.push([round_mm(px - ox), round_mm(py - oy)]);
    }

    // Assemble CCW boundary: right side forward, then left side backward, closing at right[0].
    let mut ring = Vec::with_capacity(2 * (seg_count + 1) + 1);
    ring.extend_from_slice(&right_pts);
    for &p in left_pts.iter().rev() {
        ring.push(p);
    }
    ring.push(ring[0]);

    let polygon = PolygonMm {
        exterior: RingMm(ring),
        holes: Vec::new(),
    };
    let analytic_area_mm2_x2 = exact_polygon_area_mm2_x2(&polygon);

    GeneratedSmz {
        id: format!("SMZ-{idx:03}"),
        segment_count: seg_count,
        length_mm: total_len_mm.round_ties_even() as u64,
        width_mm,
        polygon,
        analytic_area_mm2_x2,
    }
}

fn ring_to_p8(ring: &RingMm) -> Value {
    Value::Array(
        ring.0
            .iter()
            .map(|p| Value::Array(vec![Value::Int(i128::from(p[0])), Value::Int(i128::from(p[1]))]))
            .collect(),
    )
}

fn poly_to_p8(poly: &PolygonMm) -> Value {
    obj([
        ("exterior", ring_to_p8(&poly.exterior)),
        ("holes", Value::Array(poly.holes.iter().map(ring_to_p8).collect())),
    ])
}

/// Generate the full `B3D-WP-04-80` battery for `replicate` (`0` = canonical frozen gate draw;
/// `1..=64` = fresh §36.2 property draws): 200 stands (100 convex / 60 concave / 40 holed) +
/// 50 SMZ strips.
pub fn generate_battery(replicate: u32) -> GateGeo01Battery {
    let mut stand_rng = StreamRng::new("stands", replicate);
    let mut smz_rng = StreamRng::new("smz", replicate);

    let mut stands = Vec::with_capacity(200);
    for i in 0..200 {
        let family = if i < 100 {
            StandFamily::Convex
        } else if i < 160 {
            StandFamily::Concave
        } else {
            StandFamily::Holed
        };
        stands.push(generate_stand(i, family, &mut stand_rng));
    }

    let mut smz_strips = Vec::with_capacity(50);
    for i in 0..50 {
        smz_strips.push(generate_smz_strip(i, &mut smz_rng));
    }

    let doc = obj([
        ("domain", Value::str(GATE_GEO_01_DOMAIN)),
        ("replicate", Value::Int(i128::from(replicate))),
        (
            "smz",
            Value::Array(
                smz_strips
                    .iter()
                    .map(|s| {
                        obj([
                            ("area_mm2_x2", Value::Int(s.analytic_area_mm2_x2)),
                            ("id", Value::str(&s.id)),
                            ("polygon", poly_to_p8(&s.polygon)),
                            ("width_mm", Value::Int(i128::from(s.width_mm))),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "stands",
            Value::Array(
                stands
                    .iter()
                    .map(|s| {
                        obj([
                            ("area_mm2_x2", Value::Int(s.analytic_area_mm2_x2)),
                            ("id", Value::str(&s.id)),
                            ("polygon", poly_to_p8(&s.polygon)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]);
    let bytes = canonical::encode(&doc).expect("canonical battery P-8");
    let fixture_set_digest = Digest32::derive("GATE-GEO-01/fixture-set", &bytes);

    GateGeo01Battery {
        replicate,
        stands,
        smz_strips,
        fixture_set_digest,
    }
}

pub fn gate_grid_spec() -> GridSpec {
    GridSpec {
        cell_m: CELL_M,
        tile_cells: TILE_CELLS,
        grid_origin_mm: TILE_ORIGIN_MM,
    }
}

/// Exact integer area conservation check for one fixture:
/// - Validates quantized OGC SF 1.2.1 polygon validity;
/// - Runs `overlay_grid` on the 30 m grid;
/// - Verifies every touched cell sums to exact `9,000,000 cm²`;
/// - Verifies `|Σ atom_cm2 * 200 - analytic_area_mm2_x2| <= 200 * n_atoms` (exact integer check
///   equivalent to `|Σ area_cm2 - A_cm2| <= 1 cm² * n_atoms` with zero floats!).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConservationOutcome {
    pub id: String,
    pub n_atoms: u64,
    pub n_cells: u64,
    pub sum_cm2: u128,
    pub analytic_mm2_x2: i128,
    pub exact_err_mm2_x2: u128,
    pub bound_mm2_x2: u128,
    pub all_cells_9e6: bool,
    pub within_bound: bool,
}

pub fn verify_fixture_conservation(
    id: &str,
    layer: usize,
    polygon: &PolygonMm,
    analytic_area_mm2_x2: i128,
) -> ConservationOutcome {
    validate_quantized(
        &GeometryMm::Polygon(polygon.clone()),
        &FeatureRef::stage3(id, 1, true),
    )
    .expect("fixture passes OGC SF 1.2.1 quantized validation");

    let grid = gate_grid_spec();
    let ov = overlay_grid(
        &grid,
        &[OverlayPolygon {
            layer,
            unit_key: id.to_owned(),
            source_id: "gate_geo_01".to_owned(),
            fid: 1,
            polygon: polygon.clone(),
        }],
        &[],
    )
    .expect("overlay_grid succeeds for valid fixture");

    let mut all_cells_9e6 = true;
    let mut sum_cm2: u128 = 0;
    let mut n_atoms: u64 = 0;

    for cell in &ov.cells {
        let cell_sum: u64 = cell.faces.iter().map(|f| u64::from(f.area_cm2)).sum();
        if cell_sum != CELL_AREA_CM2 {
            all_cells_9e6 = false;
        }
        for face in &cell.faces {
            if face.slots[layer].contains(id) {
                sum_cm2 += u128::from(face.area_cm2);
                n_atoms += 1;
            }
        }
    }

    let analytic_u128 = u128::try_from(analytic_area_mm2_x2).expect("positive analytic area");
    let exact_err_mm2_x2 = (sum_cm2 * 200).abs_diff(analytic_u128);
    let bound_mm2_x2 = 200u128 * u128::from(n_atoms);
    let within_bound = n_atoms > 0 && exact_err_mm2_x2 <= bound_mm2_x2;

    ConservationOutcome {
        id: id.to_owned(),
        n_atoms,
        n_cells: ov.cells.len() as u64,
        sum_cm2,
        analytic_mm2_x2: analytic_area_mm2_x2,
        exact_err_mm2_x2,
        bound_mm2_x2,
        all_cells_9e6,
        within_bound,
    }
}

/// Same-layer overlap KAT (`BD-142` Part F, `r4_p3a_checks.py`):
/// Two same-layer `10 cm²` (`20 mm × 50 mm`) footprints overlapping in `5 cm²` (`10 mm × 50 mm`).
/// Returns `(area_a_cm2, area_b_cm2, area_union_cm2)` — must equal `(10, 10, 15)`.
pub fn run_same_layer_overlap_kat() -> (u64, u64, u64) {
    let ox = TILE_ORIGIN_MM[0];
    let oy = TILE_ORIGIN_MM[1];
    let rect = |x0: i64, y0: i64, x1: i64, y1: i64| PolygonMm {
        exterior: RingMm(vec![
            [ox + x0, oy + y0],
            [ox + x1, oy + y0],
            [ox + x1, oy + y1],
            [ox + x0, oy + y1],
            [ox + x0, oy + y0],
        ]),
        holes: Vec::new(),
    };
    let polys = vec![
        OverlayPolygon {
            layer: 0,
            unit_key: "A".to_owned(),
            source_id: "kat".to_owned(),
            fid: 1,
            polygon: rect(1_000, 1_000, 1_020, 1_050),
        },
        OverlayPolygon {
            layer: 0,
            unit_key: "B".to_owned(),
            source_id: "kat".to_owned(),
            fid: 2,
            polygon: rect(1_010, 1_000, 1_030, 1_050),
        },
    ];
    let ov = overlay_grid(&gate_grid_spec(), &polys, &[]).expect("overlap KAT overlay");
    assert_eq!(ov.cells.len(), 1);
    let cell = &ov.cells[0];
    let cell_sum: u64 = cell.faces.iter().map(|f| u64::from(f.area_cm2)).sum();
    assert_eq!(cell_sum, CELL_AREA_CM2);

    let area_a: u64 = cell
        .faces
        .iter()
        .filter(|f| f.slots[0].contains("A"))
        .map(|f| u64::from(f.area_cm2))
        .sum();
    let area_b: u64 = cell
        .faces
        .iter()
        .filter(|f| f.slots[0].contains("B"))
        .map(|f| u64::from(f.area_cm2))
        .sum();
    let area_union: u64 = cell
        .faces
        .iter()
        .filter(|f| f.slots[0].contains("A") || f.slots[0].contains("B"))
        .map(|f| u64::from(f.area_cm2))
        .sum();
    (area_a, area_b, area_union)
}
