//! Stage-7 exact face incidence, unit adjacency, true-north bearings, and union perimeters
//! (`BD-138`, §13.4, FS-01, FS-03, INV-LB-3, B3D-WP-04-10/-36/-69/-73/-104).
//!
//! Strictly neutral (OPEN-LB-1: zero dependency on `fforest-landbase`), zero `unsafe`,
//! zero `#[allow]`. Distinct `FaceId`s are never merged even when their unit tuples agree.

use std::collections::{BTreeMap, BTreeSet};

use crate::raster::terrain::{LocalJacobian, atan2_ddeg, round_half_away_i64, round_ties_even_u64};
use crate::vector::overlay::bigint::BigRat;
use crate::vector::overlay::{GridSpec, OverlayFace, OverlayResult, RatPoint};

/// Neutral face-incidence row (`a < b`, coordinate-free; `BD-138` Scope §9, `B3D-WP-04-73`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FaceIncidenceRaw {
    pub a: u64,
    pub b: u64,
    pub shared_edge_mm: u64,
    pub corner_contact: bool,
    pub gap_mm: u64,
    pub bearing_ddeg: Option<u16>,
    pub edition_id: String,
}

/// Neutral unit-adjacency row (`(a_layer, a_key) < (b_layer, b_key)`, coordinate-free;
/// `BD-138` Scope §10, `B3D-WP-04-73`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnitAdjacencyRaw {
    pub a_layer: usize,
    pub a_key: String,
    pub b_layer: usize,
    pub b_key: String,
    pub shared_edge_mm: u64,
    pub corner_contact: bool,
    pub gap_mm: u64,
    pub bearing_ddeg: Option<u16>,
}

/// Neutral harvest-unit shape row (`BD-138` Scope §10, `B3D-WP-04-36`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnitShapeRaw {
    pub unit_id: u32,
    pub perimeter_mm: u64,
    pub area_cm2: u64,
    pub fragmented: bool,
}

/// Complete stage-7 topology computation output for one rule edition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TopologyResult {
    pub face_incidence: Vec<FaceIncidenceRaw>,
    pub unit_adjacency: Vec<UnitAdjacencyRaw>,
    pub unit_shapes: Vec<UnitShapeRaw>,
    /// Units whose adjacency touches a tile missing from `convergence` (must be marked
    /// `Unknown(NoEvidence)` in `knownness`; `BD-138` Scope §10).
    pub missing_convergence_units: BTreeSet<(usize, String)>,
    /// Number of emitted rows whose `bearing_ddeg` is `None` (`B3D-WP-04-73`).
    pub zero_bearing_count: u64,
}

/// Per-tile metric info supplied from stage 4/6 into stage 7.
#[derive(Clone, Copy, Debug)]
pub struct TileMetric {
    pub jacobian: LocalJacobian,
    pub convergence_e4: i32,
}

/// Edition rules governing stage-7 face incidence, unit adjacency, and unit fragmentation.
#[derive(Clone, Copy, Debug)]
pub struct TopologyEditionParams<'a> {
    pub edition_id: &'a str,
    pub corner_contact: bool,
    pub gap_mm: u64,
    pub fragmented_bound: u32,
}

struct GapCandidate {
    a: (f64, f64),
    b: (f64, f64),
    tie: (i64, i64, i64, i64),
}

type UnitKey = (usize, String);
type UnitPairKey = (UnitKey, UnitKey);

#[derive(Clone, Debug)]
struct Segment {
    p: RatPoint,
    q: RatPoint,
    px: f64,
    py: f64,
    qx: f64,
    qy: f64,
}

#[derive(Clone, Debug)]
struct FaceGeom {
    face_id: u64,
    area_cm2: u32,
    slots: [BTreeSet<String>; 6],
    segments: Vec<Segment>,
    vertices: Vec<RatPoint>,
    bbox: [f64; 4], // [min_x, min_y, max_x, max_y] in mm
}

fn rat_to_f64(r: &BigRat) -> f64 {
    // Convert exact rational millimetres to `f64` exact to 1 nanometre (`10^-6 mm`) without
    // introducing any floating-point methods into `overlay::bigint`.
    if r.is_zero() {
        return 0.0;
    }
    if let Some(nm) = r
        .mul_ref(&BigRat::from_i64(1_000_000))
        .round_ties_even_i64()
    {
        return (nm as f64) * 1.0e-6;
    }
    r.round_ties_even_i64().unwrap_or(0) as f64
}

fn ring_segments(ring: &[RatPoint], out_segs: &mut Vec<Segment>, out_verts: &mut Vec<RatPoint>) {
    if ring.len() < 3 {
        return;
    }
    let n = if ring.first() == ring.last() {
        ring.len() - 1
    } else {
        ring.len()
    };
    for i in 0..n {
        let p = &ring[i];
        let q = &ring[(i + 1) % n];
        if p == q {
            continue;
        }
        out_verts.push(p.clone());
        out_segs.push(Segment {
            p: p.clone(),
            q: q.clone(),
            px: rat_to_f64(&p.x),
            py: rat_to_f64(&p.y),
            qx: rat_to_f64(&q.x),
            qy: rat_to_f64(&q.y),
        });
    }
}

fn build_face_geom(face: &OverlayFace) -> FaceGeom {
    let mut segments = Vec::new();
    let mut vertices = Vec::new();
    ring_segments(&face.outer, &mut segments, &mut vertices);
    for hole in &face.holes {
        ring_segments(hole, &mut segments, &mut vertices);
    }
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for s in &segments {
        min_x = min_x.min(s.px).min(s.qx);
        min_y = min_y.min(s.py).min(s.qy);
        max_x = max_x.max(s.px).max(s.qx);
        max_y = max_y.max(s.py).max(s.qy);
    }
    FaceGeom {
        face_id: face.face_id,
        area_cm2: face.area_cm2,
        slots: face.slots.clone(),
        segments,
        vertices,
        bbox: [min_x, min_y, max_x, max_y],
    }
}

fn tile_for_midpoint_mm(grid: &GridSpec, mx_mm: f64, my_mm: f64) -> (i32, i32) {
    let tile_mm = f64::from(grid.cell_m) * 1000.0 * f64::from(grid.tile_cells);
    let tx = ((mx_mm - grid.grid_origin_mm[0] as f64) / tile_mm).floor() as i32;
    let ty = ((my_mm - grid.grid_origin_mm[1] as f64) / tile_mm).floor() as i32;
    (ty, tx)
}

/// Exact rational collinear overlap of two segments `(a0, a1)` and `(b0, b1)`.
/// Returns `Some((o0, o1))` oriented in `(a0 -> a1)` direction when overlap has positive length.
fn collinear_overlap(a0: &RatPoint, a1: &RatPoint, b0: &RatPoint, b1: &RatPoint) -> Option<(RatPoint, RatPoint)> {
    let dax = a1.x.sub_ref(&a0.x);
    let day = a1.y.sub_ref(&a0.y);
    // Check both endpoints of b are collinear with (a0, a1): cross == 0.
    let c0 = dax
        .mul_ref(&b0.y.sub_ref(&a0.y))
        .sub_ref(&day.mul_ref(&b0.x.sub_ref(&a0.x)));
    if !c0.is_zero() {
        return None;
    }
    let c1 = dax
        .mul_ref(&b1.y.sub_ref(&a0.y))
        .sub_ref(&day.mul_ref(&b1.x.sub_ref(&a0.x)));
    if !c1.is_zero() {
        return None;
    }
    // Parameterize along (a0 -> a1): t = (p - a0) . d / (d . d).
    let dd = dax.mul_ref(&dax).add_ref(&day.mul_ref(&day));
    if dd.is_zero() {
        return None;
    }
    let proj = |p: &RatPoint| -> BigRat {
        let num = p
            .x
            .sub_ref(&a0.x)
            .mul_ref(&dax)
            .add_ref(&p.y.sub_ref(&a0.y).mul_ref(&day));
        num.div_ref(&dd)
    };
    let tb0 = proj(b0);
    let tb1 = proj(b1);
    let (lo_b, hi_b) = if tb0 <= tb1 { (tb0, tb1) } else { (tb1, tb0) };
    let zero = BigRat::zero();
    let one = BigRat::one();
    let t_start = if lo_b > zero { lo_b } else { zero };
    let t_end = if hi_b < one { hi_b } else { one };
    if t_end <= t_start {
        return None;
    }
    let eval = |t: &BigRat| RatPoint {
        x: a0.x.add_ref(&dax.mul_ref(t)),
        y: a0.y.add_ref(&day.mul_ref(t)),
    };
    Some((eval(&t_start), eval(&t_end)))
}

/// True iff exact point `p` lies on closed segment `(a, b)`.
fn point_on_segment_exact(p: &RatPoint, a: &RatPoint, b: &RatPoint) -> bool {
    let dax = b.x.sub_ref(&a.x);
    let day = b.y.sub_ref(&a.y);
    let cross = dax
        .mul_ref(&p.y.sub_ref(&a.y))
        .sub_ref(&day.mul_ref(&p.x.sub_ref(&a.x)));
    if !cross.is_zero() {
        return false;
    }
    let min_x = a.x.min_ref(&b.x);
    let max_x = a.x.max_ref(&b.x);
    let min_y = a.y.min_ref(&b.y);
    let max_y = a.y.max_ref(&b.y);
    p.x >= *min_x && p.x <= *max_x && p.y >= *min_y && p.y <= *max_y
}

trait RatMinMax {
    fn min_ref<'a>(&'a self, other: &'a Self) -> &'a Self;
    fn max_ref<'a>(&'a self, other: &'a Self) -> &'a Self;
}

impl RatMinMax for BigRat {
    fn min_ref<'a>(&'a self, other: &'a Self) -> &'a Self {
        if self <= other { self } else { other }
    }
    fn max_ref<'a>(&'a self, other: &'a Self) -> &'a Self {
        if self >= other { self } else { other }
    }
}

/// Closest point on segment `(ax, ay) -> (bx, by)` to `(px, py)`.
fn closest_point_on_seg_f64(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> (f64, f64) {
    let dx = bx - ax;
    let dy = by - ay;
    let dd = dx * dx + dy * dy;
    if dd <= 0.0 {
        return (ax, ay);
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / dd).clamp(0.0, 1.0);
    (ax + t * dx, ay + t * dy)
}

#[derive(Clone, Copy, Debug)]
struct PairAccum {
    shared_edge_ground_mm: f64,
    normal_e_sum: f64,
    normal_n_sum: f64,
    corner_contact: bool,
    best_gap_ground_mm: f64,
    best_gap_tie_key: (i64, i64, i64, i64),
    best_gap_vec_e: f64,
    best_gap_vec_n: f64,
    missing_convergence: bool,
}

impl PairAccum {
    fn new() -> Self {
        Self {
            shared_edge_ground_mm: 0.0,
            normal_e_sum: 0.0,
            normal_n_sum: 0.0,
            corner_contact: false,
            best_gap_ground_mm: f64::INFINITY,
            best_gap_tie_key: (i64::MAX, i64::MAX, i64::MAX, i64::MAX),
            best_gap_vec_e: 0.0,
            best_gap_vec_n: 0.0,
            missing_convergence: false,
        }
    }

    fn merge_from(&mut self, other: &Self) {
        self.shared_edge_ground_mm += other.shared_edge_ground_mm;
        self.normal_e_sum += other.normal_e_sum;
        self.normal_n_sum += other.normal_n_sum;
        self.corner_contact |= other.corner_contact;
        self.missing_convergence |= other.missing_convergence;
        if other.best_gap_ground_mm.is_finite() {
            let better = (other.best_gap_ground_mm + 1.0e-6 < self.best_gap_ground_mm)
                || ((other.best_gap_ground_mm - self.best_gap_ground_mm).abs() <= 1.0e-6
                    && other.best_gap_tie_key < self.best_gap_tie_key);
            if better {
                self.best_gap_ground_mm = other.best_gap_ground_mm;
                self.best_gap_tie_key = other.best_gap_tie_key;
                self.best_gap_vec_e = other.best_gap_vec_e;
                self.best_gap_vec_n = other.best_gap_vec_n;
            }
        }
    }

    /// Resolve into `(shared_edge_mm, corner_contact, gap_mm, bearing_ddeg)` if adjacent under
    /// `(edition_corner_contact, edition_gap_mm)`.
    fn finish(
        &self,
        edition_corner_contact: bool,
        edition_gap_mm: u64,
    ) -> Option<(u64, bool, u64, Option<u16>)> {
        let shared = round_ties_even_u64(self.shared_edge_ground_mm);
        if shared > 0 {
            let mag = (self.normal_e_sum * self.normal_e_sum
                + self.normal_n_sum * self.normal_n_sum)
                .sqrt();
            // Zero normal sum (e.g. enclosed unit) -> None (`B3D-WP-04-73`).
            let bearing = if mag <= self.shared_edge_ground_mm * 1.0e-9 {
                None
            } else {
                let scale = 1_000_000.0;
                let e = round_half_away_i64(self.normal_e_sum * scale) as i128;
                let n = round_half_away_i64(self.normal_n_sum * scale) as i128;
                atan2_ddeg(e, n)
            };
            return Some((shared, false, 0, bearing));
        }
        if self.corner_contact {
            if !edition_corner_contact {
                return None;
            }
            // Closest point on a equals closest point on b at the shared corner -> zero vector.
            return Some((0, true, 0, None));
        }
        if self.best_gap_ground_mm.is_finite() {
            let gap = round_ties_even_u64(self.best_gap_ground_mm);
            if gap <= edition_gap_mm {
                let mag = (self.best_gap_vec_e * self.best_gap_vec_e
                    + self.best_gap_vec_n * self.best_gap_vec_n)
                    .sqrt();
                let bearing = if mag <= 1.0e-9 {
                    None
                } else {
                    let scale = 1_000_000.0;
                    let e = round_half_away_i64(self.best_gap_vec_e * scale) as i128;
                    let n = round_half_away_i64(self.best_gap_vec_n * scale) as i128;
                    atan2_ddeg(e, n)
                };
                return Some((0, false, gap, bearing));
            }
        }
        None
    }
}

fn evaluate_face_pair(
    a: &FaceGeom,
    b: &FaceGeom,
    grid: &GridSpec,
    max_gap_mm: u64,
    tile_metric: &impl Fn(i32, i32) -> Option<TileMetric>,
) -> PairAccum {
    let mut acc = PairAccum::new();
    // Coarse bbox cull with generous safety margin for scale distortion.
    let pad = (max_gap_mm as f64) * 2.5 + 1_000.0;
    if a.bbox[2] + pad < b.bbox[0]
        || b.bbox[2] + pad < a.bbox[0]
        || a.bbox[3] + pad < b.bbox[1]
        || b.bbox[3] + pad < a.bbox[1]
    {
        return acc;
    }

    // 1. Exact shared boundary segments (CCW exterior & CW hole -> right-hand normal is outward).
    for sa in &a.segments {
        for sb in &b.segments {
            if let Some((o0, o1)) = collinear_overlap(&sa.p, &sa.q, &sb.p, &sb.q) {
                let x0 = rat_to_f64(&o0.x);
                let y0 = rat_to_f64(&o0.y);
                let x1 = rat_to_f64(&o1.x);
                let y1 = rat_to_f64(&o1.y);
                let dx = x1 - x0;
                let dy = y1 - y0;
                let (ty, tx) = tile_for_midpoint_mm(grid, 0.5 * (x0 + x1), 0.5 * (y0 + y1));
                let Some(tm) = tile_metric(ty, tx) else {
                    acc.missing_convergence = true;
                    continue;
                };
                // Ground tangent vector (de, dn) = J * (dx, dy) in mm.
                let [te, tn] = tm.jacobian.map_displacement(dx, dy);
                let ground_len = (te * te + tn * tn).sqrt();
                if ground_len <= 0.0 {
                    continue;
                }
                // Right-hand outward normal in ground (East, North) frame is (tn, -te).
                // Normalized outward normal weighted by ground_len is literally (tn, -te)!
                acc.shared_edge_ground_mm += ground_len;
                acc.normal_e_sum += tn;
                acc.normal_n_sum += -te;
            }
        }
    }

    if acc.shared_edge_ground_mm > 0.0 || acc.missing_convergence {
        return acc;
    }

    // 2. Exact corner / vertex-on-edge contact check.
    for va in &a.vertices {
        for sb in &b.segments {
            if point_on_segment_exact(va, &sb.p, &sb.q) {
                let x = rat_to_f64(&va.x);
                let y = rat_to_f64(&va.y);
                let (ty, tx) = tile_for_midpoint_mm(grid, x, y);
                if tile_metric(ty, tx).is_none() {
                    acc.missing_convergence = true;
                } else {
                    acc.corner_contact = true;
                }
                return acc;
            }
        }
    }
    for vb in &b.vertices {
        for sa in &a.segments {
            if point_on_segment_exact(vb, &sa.p, &sa.q) {
                let x = rat_to_f64(&vb.x);
                let y = rat_to_f64(&vb.y);
                let (ty, tx) = tile_for_midpoint_mm(grid, x, y);
                if tile_metric(ty, tx).is_none() {
                    acc.missing_convergence = true;
                } else {
                    acc.corner_contact = true;
                }
                return acc;
            }
        }
    }

    // 3. Disjoint gap: closest points (pa on a, pb on b), ties by lowest quantized (y, x) on a, then b.
    let mut best_sq = f64::INFINITY;
    let mut best_pair: Option<GapCandidate> = None;
    let mut consider = |ax: f64, ay: f64, bx: f64, by: f64| {
        let dx = bx - ax;
        let dy = by - ay;
        let d2 = dx * dx + dy * dy;
        let tie = (
            round_half_away_i64(ay),
            round_half_away_i64(ax),
            round_half_away_i64(by),
            round_half_away_i64(bx),
        );
        let better = match best_pair {
            None => true,
            Some(ref prev) => {
                (d2 + 1.0e-3 < best_sq) || ((d2 - best_sq).abs() <= 1.0e-3 && tie < prev.tie)
            }
        };
        if better {
            best_sq = d2;
            best_pair = Some(GapCandidate {
                a: (ax, ay),
                b: (bx, by),
                tie,
            });
        }
    };

    for sa in &a.segments {
        for sb in &b.segments {
            let (cx0, cy0) = closest_point_on_seg_f64(sa.px, sa.py, sb.px, sb.py, sb.qx, sb.qy);
            consider(sa.px, sa.py, cx0, cy0);
            let (cx1, cy1) = closest_point_on_seg_f64(sa.qx, sa.qy, sb.px, sb.py, sb.qx, sb.qy);
            consider(sa.qx, sa.qy, cx1, cy1);
            let (dx0, dy0) = closest_point_on_seg_f64(sb.px, sb.py, sa.px, sa.py, sa.qx, sa.qy);
            consider(dx0, dy0, sb.px, sb.py);
            let (dx1, dy1) = closest_point_on_seg_f64(sb.qx, sb.qy, sa.px, sa.py, sa.qx, sa.qy);
            consider(dx1, dy1, sb.qx, sb.qy);
        }
    }

    if let Some(GapCandidate {
        a: (ax, ay),
        b: (bx, by),
        tie,
    }) = best_pair
    {
        let (ty, tx) = tile_for_midpoint_mm(grid, 0.5 * (ax + bx), 0.5 * (ay + by));
        let Some(tm) = tile_metric(ty, tx) else {
            acc.missing_convergence = true;
            return acc;
        };
        let [de, dn] = tm.jacobian.map_displacement(bx - ax, by - ay);
        let dist = (de * de + dn * dn).sqrt();
        acc.best_gap_ground_mm = dist;
        acc.best_gap_tie_key = tie;
        acc.best_gap_vec_e = de;
        acc.best_gap_vec_n = dn;
    }

    acc
}

/// Compute exact face incidence, unit adjacency, and harvest-unit union shapes for one edition
/// (`BD-138` Scope §§9–10, `FS-01`, `B3D-WP-04-36`, `-73`).
///
/// `harvest_units` is a slice of `(unit_id, stand_keys)` partitions; `fragmented_bound` is the
/// edition's `perimeter_mm^2 > bound * 100 * area_cm2` threshold (default `50`).
pub fn compute_topology(
    overlay: &OverlayResult,
    grid: &GridSpec,
    edition: TopologyEditionParams<'_>,
    harvest_units: &[(u32, Vec<String>)],
    tile_metric: &impl Fn(i32, i32) -> Option<TileMetric>,
) -> TopologyResult {
    let edition_id = edition.edition_id;
    let edition_corner_contact = edition.corner_contact;
    let edition_gap_mm = edition.gap_mm;
    let fragmented_bound = edition.fragmented_bound;
    let mut faces: Vec<FaceGeom> = overlay
        .cells
        .iter()
        .flat_map(|c| c.faces.iter())
        // Skip empty no-data background faces (all 6 slots empty AND no opening ring).
        .filter(|f| f.slots.iter().any(|s| !s.is_empty()) || !f.openings.is_empty())
        .map(build_face_geom)
        .collect();
    faces.sort_by_key(|f| f.face_id);

    let mut face_incidence = Vec::new();
    let mut unit_pairs: BTreeMap<UnitPairKey, PairAccum> = BTreeMap::new();
    let mut missing_convergence_units: BTreeSet<(usize, String)> = BTreeSet::new();
    let mut zero_bearing_count = 0u64;

    let units_of = |f: &FaceGeom| -> Vec<(usize, String)> {
        let mut v = Vec::new();
        for (layer, set) in f.slots.iter().enumerate() {
            for k in set {
                v.push((layer, k.clone()));
            }
        }
        v
    };

    for i in 0..faces.len() {
        let ua = units_of(&faces[i]);
        for j in (i + 1)..faces.len() {
            let ub = units_of(&faces[j]);
            let acc = evaluate_face_pair(
                &faces[i],
                &faces[j],
                grid,
                edition_gap_mm,
                tile_metric,
            );
            if acc.missing_convergence {
                for u in &ua {
                    missing_convergence_units.insert(u.clone());
                }
                for u in &ub {
                    missing_convergence_units.insert(u.clone());
                }
                continue;
            }
            if let Some((shared, corner, gap, bearing)) =
                acc.finish(edition_corner_contact, edition_gap_mm)
            {
                if bearing.is_none() {
                    zero_bearing_count += 1;
                }
                face_incidence.push(FaceIncidenceRaw {
                    a: faces[i].face_id,
                    b: faces[j].face_id,
                    shared_edge_mm: shared,
                    corner_contact: corner,
                    gap_mm: gap,
                    bearing_ddeg: bearing,
                    edition_id: edition_id.to_owned(),
                });
            }

            // Aggregate onto unit pairs (a_unit < b_unit). For reverse orientation (b_unit < a_unit)
            // negate the normal / gap vector so the bearing always points outward from `a` to `b`.
            if acc.shared_edge_ground_mm > 0.0
                || acc.corner_contact
                || acc.best_gap_ground_mm.is_finite()
            {
                for u1 in &ua {
                    for u2 in &ub {
                        if u1 == u2 {
                            continue;
                        }
                        if u1 < u2 {
                            let entry = unit_pairs
                                .entry((u1.clone(), u2.clone()))
                                .or_insert_with(PairAccum::new);
                            entry.merge_from(&acc);
                        } else {
                            let mut rev = acc;
                            rev.normal_e_sum = -acc.normal_e_sum;
                            rev.normal_n_sum = -acc.normal_n_sum;
                            rev.best_gap_vec_e = -acc.best_gap_vec_e;
                            rev.best_gap_vec_n = -acc.best_gap_vec_n;
                            rev.best_gap_tie_key = (
                                acc.best_gap_tie_key.2,
                                acc.best_gap_tie_key.3,
                                acc.best_gap_tie_key.0,
                                acc.best_gap_tie_key.1,
                            );
                            let entry = unit_pairs
                                .entry((u2.clone(), u1.clone()))
                                .or_insert_with(PairAccum::new);
                            entry.merge_from(&rev);
                        }
                    }
                }
            }
        }
    }

    let mut unit_adjacency = Vec::new();
    for ((a, b), acc) in unit_pairs {
        if missing_convergence_units.contains(&a) || missing_convergence_units.contains(&b) {
            continue;
        }
        if let Some((shared, corner, gap, bearing)) =
            acc.finish(edition_corner_contact, edition_gap_mm)
        {
            if bearing.is_none() {
                zero_bearing_count += 1;
            }
            unit_adjacency.push(UnitAdjacencyRaw {
                a_layer: a.0,
                a_key: a.1,
                b_layer: b.0,
                b_key: b.1,
                shared_edge_mm: shared,
                corner_contact: corner,
                gap_mm: gap,
                bearing_ddeg: bearing,
            });
        }
    }

    // Harvest-unit union shapes (exterior perimeter excluding internal edges between faces of
    // the same unit; `BD-138` Scope §10, `B3D-WP-04-36`).
    let mut unit_shapes = Vec::with_capacity(harvest_units.len());
    for (unit_id, stands) in harvest_units {
        let stand_set: BTreeSet<&str> = stands.iter().map(String::as_str).collect();
        let unit_faces: Vec<&FaceGeom> = faces
            .iter()
            .filter(|f| f.slots[0].iter().any(|s| stand_set.contains(s.as_str())))
            .collect();
        let area_cm2: u64 = unit_faces.iter().map(|f| u64::from(f.area_cm2)).sum();
        let mut total_seg_mm = 0.0_f64;
        for f in &unit_faces {
            for s in &f.segments {
                let dx = s.qx - s.px;
                let dy = s.qy - s.py;
                let (ty, tx) = tile_for_midpoint_mm(grid, 0.5 * (s.px + s.qx), 0.5 * (s.py + s.qy));
                let scale = tile_metric(ty, tx)
                    .map_or(1.0, |tm| tm.jacobian.ground_scale_along(dx, dy));
                total_seg_mm += (dx * dx + dy * dy).sqrt() * scale;
            }
        }
        // Subtract twice the shared internal edge length between distinct faces of the SAME unit.
        let mut internal_mm = 0.0_f64;
        for i in 0..unit_faces.len() {
            for j in (i + 1)..unit_faces.len() {
                let acc = evaluate_face_pair(unit_faces[i], unit_faces[j], grid, 0, tile_metric);
                internal_mm += acc.shared_edge_ground_mm;
            }
        }
        let perim_f = (total_seg_mm - 2.0 * internal_mm).max(0.0);
        let perimeter_mm = round_ties_even_u64(perim_f);
        let p = u128::from(perimeter_mm);
        let fragmented = p * p > u128::from(fragmented_bound) * 100u128 * u128::from(area_cm2);
        unit_shapes.push(UnitShapeRaw {
            unit_id: *unit_id,
            perimeter_mm,
            area_cm2,
            fragmented,
        });
    }
    unit_shapes.sort_by_key(|s| s.unit_id);

    TopologyResult {
        face_incidence,
        unit_adjacency,
        unit_shapes,
        missing_convergence_units,
        zero_bearing_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vector::model::{PolygonMm, RingMm};
    use crate::vector::overlay::{OpeningRing, OverlayPolygon, overlay_grid};

    fn rect_poly(x0: i64, y0: i64, x1: i64, y1: i64) -> PolygonMm {
        PolygonMm {
            exterior: RingMm(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]),
            holes: Vec::new(),
        }
    }

    fn id_metric(_ty: i32, _tx: i32) -> Option<TileMetric> {
        Some(TileMetric {
            jacobian: LocalJacobian::identity(),
            convergence_e4: 0,
        })
    }

    fn grid_30m() -> GridSpec {
        GridSpec {
            cell_m: 30,
            tile_cells: 16,
            grid_origin_mm: [0, 0],
        }
    }

    #[test]
    fn topology_distinct_faceids_never_merged() {
        // Two disjoint pieces of S1 inside cell (0,0) keep two distinct FaceIds and separate
        // FaceIncidence rows (`BD-138` Tests).
        let grid = grid_30m();
        let polys = vec![
            OverlayPolygon {
                layer: 0,
                unit_key: "S1".to_owned(),
                source_id: "s".to_owned(),
                fid: 1,
                polygon: rect_poly(0, 0, 10_000, 10_000),
            },
            OverlayPolygon {
                layer: 0,
                unit_key: "S1".to_owned(),
                source_id: "s".to_owned(),
                fid: 2,
                polygon: rect_poly(20_000, 0, 30_000, 10_000),
            },
        ];
        let ov = overlay_grid(&grid, &polys, &[]).unwrap();
        let s1_faces: Vec<u64> = ov.cells[0]
            .faces
            .iter()
            .filter(|f| f.slots[0].contains("S1"))
            .map(|f| f.face_id)
            .collect();
        assert_eq!(s1_faces.len(), 2);
        assert_ne!(s1_faces[0], s1_faces[1]);

        let topo = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "wedge-txla-assumed-v1",
                corner_contact: true,
                gap_mm: 15_000,
                fragmented_bound: 50,
            },
            &[],
            &id_metric,
        );
        let pair = topo
            .face_incidence
            .iter()
            .find(|r| r.a == s1_faces[0] && r.b == s1_faces[1])
            .expect("separate FaceIncidence row between disjoint same-tuple faces");
        assert_eq!(pair.shared_edge_mm, 0);
        assert!(!pair.corner_contact);
        assert_eq!(pair.gap_mm, 10_000);
    }

    #[test]
    fn topology_corner_contact() {
        let grid = grid_30m();
        let polys = vec![
            OverlayPolygon {
                layer: 0,
                unit_key: "S1".to_owned(),
                source_id: "s".to_owned(),
                fid: 1,
                polygon: rect_poly(0, 0, 10_000, 10_000),
            },
            OverlayPolygon {
                layer: 0,
                unit_key: "S2".to_owned(),
                source_id: "s".to_owned(),
                fid: 2,
                polygon: rect_poly(10_000, 10_000, 20_000, 20_000),
            },
        ];
        let ov = overlay_grid(&grid, &polys, &[]).unwrap();
        let with_corner = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "ed1",
                corner_contact: true,
                gap_mm: 0,
                fragmented_bound: 50,
            },
            &[],
            &id_metric,
        );
        assert_eq!(with_corner.unit_adjacency.len(), 1);
        assert!(with_corner.unit_adjacency[0].corner_contact);
        assert_eq!(with_corner.unit_adjacency[0].shared_edge_mm, 0);
        assert_eq!(with_corner.unit_adjacency[0].gap_mm, 0);

        let no_corner = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "ed2",
                corner_contact: false,
                gap_mm: 0,
                fragmented_bound: 50,
            },
            &[],
            &id_metric,
        );
        assert!(no_corner.unit_adjacency.is_empty());
    }

    #[test]
    fn topology_gap_band_inside_outside() {
        let grid = grid_30m();
        let polys = vec![
            OverlayPolygon {
                layer: 0,
                unit_key: "S1".to_owned(),
                source_id: "s".to_owned(),
                fid: 1,
                polygon: rect_poly(0, 0, 10_000, 10_000),
            },
            OverlayPolygon {
                layer: 0,
                unit_key: "S2".to_owned(),
                source_id: "s".to_owned(),
                fid: 2,
                polygon: rect_poly(20_000, 0, 30_000, 10_000), // 10_000 mm gap
            },
        ];
        let ov = overlay_grid(&grid, &polys, &[]).unwrap();
        let inside = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "ed",
                corner_contact: true,
                gap_mm: 10_000,
                fragmented_bound: 50,
            },
            &[],
            &id_metric,
        );
        assert_eq!(inside.unit_adjacency.len(), 1);
        assert_eq!(inside.unit_adjacency[0].gap_mm, 10_000);

        let outside = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "ed",
                corner_contact: true,
                gap_mm: 9_999,
                fragmented_bound: 50,
            },
            &[],
            &id_metric,
        );
        assert!(outside.unit_adjacency.is_empty());
    }

    #[test]
    fn topology_bearing_true_north() {
        // S1 is west of S2 (outward grid bearing from S1 to S2 = 90.0° = 900 ddeg).
        // With convergence c = +2.5° (25,000 e4), true = grid - c = 87.5° = 875 ddeg.
        let grid = grid_30m();
        let polys = vec![
            OverlayPolygon {
                layer: 0,
                unit_key: "S1".to_owned(),
                source_id: "s".to_owned(),
                fid: 1,
                polygon: rect_poly(0, 0, 15_000, 30_000),
            },
            OverlayPolygon {
                layer: 0,
                unit_key: "S2".to_owned(),
                source_id: "s".to_owned(),
                fid: 2,
                polygon: rect_poly(15_000, 0, 30_000, 30_000),
            },
        ];
        let ov = overlay_grid(&grid, &polys, &[]).unwrap();
        let conv_metric = |_ty: i32, _tx: i32| {
            Some(TileMetric {
                jacobian: LocalJacobian::from_scale_and_convergence(1.0, 1.0, 2.5),
                convergence_e4: 25_000,
            })
        };
        let topo = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "ed",
                corner_contact: true,
                gap_mm: 0,
                fragmented_bound: 50,
            },
            &[],
            &conv_metric,
        );
        assert_eq!(topo.unit_adjacency.len(), 1);
        assert_eq!(topo.unit_adjacency[0].shared_edge_mm, 30_000);
        assert_eq!(topo.unit_adjacency[0].bearing_ddeg, Some(875));
    }

    #[test]
    fn topology_bearing_enclosed_none() {
        // Inner square S1 completely surrounded by ring S2 -> summed outward normal = (0, 0) -> None.
        let grid = grid_30m();
        let s1 = rect_poly(10_000, 10_000, 20_000, 20_000);
        let s2 = PolygonMm {
            exterior: RingMm(vec![[0, 0], [30_000, 0], [30_000, 30_000], [0, 30_000], [0, 0]]),
            // CW hole matching S1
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
                unit_key: "S1".to_owned(),
                source_id: "s".to_owned(),
                fid: 1,
                polygon: s1,
            },
            OverlayPolygon {
                layer: 0,
                unit_key: "S2".to_owned(),
                source_id: "s".to_owned(),
                fid: 2,
                polygon: s2,
            },
        ];
        let ov = overlay_grid(&grid, &polys, &[]).unwrap();
        let topo = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "ed",
                corner_contact: true,
                gap_mm: 0,
                fragmented_bound: 50,
            },
            &[],
            &id_metric,
        );
        assert_eq!(topo.unit_adjacency.len(), 1);
        assert_eq!(topo.unit_adjacency[0].shared_edge_mm, 40_000);
        assert_eq!(topo.unit_adjacency[0].bearing_ddeg, None);
        assert!(topo.zero_bearing_count >= 1);
    }

    #[test]
    fn topology_gap_only_closest_point() {
        // S1 at [0..10m, 0..10m], S2 at [10..20m, 20..30m]: closest points (10m,10m)->(10m,20m)
        // points due North (0 ddeg) with gap = 10_000 mm.
        let grid = grid_30m();
        let polys = vec![
            OverlayPolygon {
                layer: 0,
                unit_key: "S1".to_owned(),
                source_id: "s".to_owned(),
                fid: 1,
                polygon: rect_poly(0, 0, 10_000, 10_000),
            },
            OverlayPolygon {
                layer: 0,
                unit_key: "S2".to_owned(),
                source_id: "s".to_owned(),
                fid: 2,
                polygon: rect_poly(10_000, 20_000, 20_000, 30_000),
            },
        ];
        let ov = overlay_grid(&grid, &polys, &[]).unwrap();
        let topo = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "ed",
                corner_contact: true,
                gap_mm: 15_000,
                fragmented_bound: 50,
            },
            &[],
            &id_metric,
        );
        assert_eq!(topo.unit_adjacency.len(), 1);
        assert_eq!(topo.unit_adjacency[0].gap_mm, 10_000);
        assert_eq!(topo.unit_adjacency[0].bearing_ddeg, Some(0));
    }

    #[test]
    fn topology_unit_shape_perimeter() {
        // Exact union perimeter of a 45 m × 75 m stand crossing 6 cells = 240,000 mm.
        // P^2 = 57.6e9, 50 * 100 * 33,750,000 = 168.75e9 -> not fragmented.
        // Thin 1 m × 60 m strip: P = 122,000 mm, A = 600,000 cm^2 -> P^2 = 14.884e9 > 3.0e9 -> fragmented.
        let grid = grid_30m();
        let polys = vec![
            OverlayPolygon {
                layer: 0,
                unit_key: "S1".to_owned(),
                source_id: "s".to_owned(),
                fid: 1,
                polygon: rect_poly(0, 0, 45_000, 75_000),
            },
            OverlayPolygon {
                layer: 0,
                unit_key: "S2".to_owned(),
                source_id: "s".to_owned(),
                fid: 2,
                polygon: rect_poly(100_000, 0, 101_000, 60_000),
            },
        ];
        let ov = overlay_grid(&grid, &polys, &[]).unwrap();
        let units = vec![(0u32, vec!["S1".to_owned()]), (1u32, vec!["S2".to_owned()])];
        let topo = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "ed",
                corner_contact: true,
                gap_mm: 0,
                fragmented_bound: 50,
            },
            &units,
            &id_metric,
        );
        assert_eq!(topo.unit_shapes[0].perimeter_mm, 240_000);
        assert_eq!(topo.unit_shapes[0].area_cm2, 33_750_000);
        assert!(!topo.unit_shapes[0].fragmented);

        assert_eq!(topo.unit_shapes[1].perimeter_mm, 122_000);
        assert_eq!(topo.unit_shapes[1].area_cm2, 600_000);
        assert!(topo.unit_shapes[1].fragmented);
    }

    #[test]
    fn topology_whole_stand_foil_fails() {
        // Two adjacent stands S1 ([0..30m, 0..30m]) and S2 ([30..60m, 0..30m]) share a whole-stand
        // boundary, BUT a 10 m retention strip separates active cut face O1 ([0..20m]) inside S1
        // from active cut face O2 ([40..60m]) inside S2 by a 20 m gap (> 5 m edition gap):
        // unit-level adjacency says S1 and S2 are adjacent (shared_edge = 30,000 mm), while
        // face-level incidence says O1 and O2 are NOT adjacent! (`FS-01`, `BD-138` Tests).
        let grid = grid_30m();
        let polys = vec![
            OverlayPolygon {
                layer: 0,
                unit_key: "S1".to_owned(),
                source_id: "s".to_owned(),
                fid: 1,
                polygon: rect_poly(0, 0, 30_000, 30_000),
            },
            OverlayPolygon {
                layer: 0,
                unit_key: "S2".to_owned(),
                source_id: "s".to_owned(),
                fid: 2,
                polygon: rect_poly(30_000, 0, 60_000, 30_000),
            },
        ];
        let rings = vec![
            OpeningRing {
                opening_id: "O1".to_owned(),
                source_id: "o".to_owned(),
                fid: 1,
                polygon: rect_poly(0, 0, 20_000, 30_000),
            },
            OpeningRing {
                opening_id: "O2".to_owned(),
                source_id: "o".to_owned(),
                fid: 2,
                polygon: rect_poly(40_000, 0, 60_000, 30_000),
            },
        ];
        let ov = overlay_grid(&grid, &polys, &rings).unwrap();
        let topo = compute_topology(
            &ov,
            &grid,
            TopologyEditionParams {
                edition_id: "ed",
                corner_contact: true,
                gap_mm: 5_000,
                fragmented_bound: 50,
            },
            &[],
            &id_metric,
        );

        // Whole-stand adjacency says S1 and S2 ARE adjacent!
        assert_eq!(topo.unit_adjacency.len(), 1);
        assert_eq!(topo.unit_adjacency[0].shared_edge_mm, 30_000);

        // Active opening faces O1 and O2 have NO connecting FaceIncidence edge!
        let f_o1 = ov
            .cells
            .iter()
            .flat_map(|c| c.faces.iter())
            .find(|f| f.openings.contains("O1"))
            .unwrap()
            .face_id;
        let f_o2 = ov
            .cells
            .iter()
            .flat_map(|c| c.faces.iter())
            .find(|f| f.openings.contains("O2"))
            .unwrap()
            .face_id;
        let (lo, hi) = if f_o1 < f_o2 { (f_o1, f_o2) } else { (f_o2, f_o1) };
        assert!(
            !topo.face_incidence.iter().any(|r| r.a == lo && r.b == hi),
            "retention strip must disconnect active cut faces even though S1 and S2 are unit-adjacent"
        );
    }
}
