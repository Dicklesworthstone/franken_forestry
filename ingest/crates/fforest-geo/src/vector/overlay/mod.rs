//! Stage-5 exact polygon∩grid overlay in arbitrary-precision rational arithmetic (`BD-137`,
//! ADR-LB-01, INV-LB-1, B3D-WP-04-12/-22/-23/-61/-66/-68/-75).
//!
//! Strictly zero floating-point arithmetic (`f32`/`f64`) anywhere in stage 5:
//! - Input quantized polygons (`PolygonMm`, integer mm) are re-validated with `BD-135`'s
//!   `validate_quantized` (`FFOREST-REF-131`) before any overlay.
//! - Every cell intersection, DCEL half-edge angular ordering, hole containment, interior witness
//!   point, shoelace area, and Hamilton largest-remainder rounding uses exact [`BigRat`] arithmetic.
//! - Every stored 30 m cell sums to **exact** `9,000,000 cm²`; largest-remainder ties break to the
//!   lower canonical `idx`; disjoint faces with equal unit tuples stay separate; zero-cm² faces are
//!   retained and counted; opening rings split faces without filling any of the 6 unit slots.
//! - Neutral types only (OPEN-LB-1: zero dependency on `fforest-landbase`).

pub mod bigint;

#[cfg(test)]
mod tests;

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_130, Refusal};

use super::model::{FeatureRef, GeometryMm, PolygonMm, RingMm};
use super::receipts::StageReceiptRow;
use super::validate::validate_quantized;
use bigint::BigRat;

pub const MAX_TILE_CELLS: u32 = 1_024;
pub const MAX_FACES_PER_CELL: usize = 4_096;
pub const MAX_TILE_INDEX_ABS: i64 = 32_767;
pub const NUM_COVERAGE_SLOTS: usize = 6;

fn ref_130(locator: &str) -> Refusal {
    Refusal::at(REF_130, locator).expect("registered REF_130")
}

/// Exact rational 2D point in manifest millimetres.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct RatPoint {
    pub x: BigRat,
    pub y: BigRat,
}

impl RatPoint {
    pub fn from_mm(pt: [i64; 2]) -> Self {
        Self {
            x: BigRat::from_i64(pt[0]),
            y: BigRat::from_i64(pt[1]),
        }
    }

    pub fn quantized_mm_yx(&self) -> Option<(i64, i64)> {
        Some((self.y.round_ties_even_i64()?, self.x.round_ties_even_i64()?))
    }
}

/// Manifest grid specification (`BD-137` Scope §1).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GridSpec {
    pub cell_m: u16,
    pub tile_cells: u32,
    pub grid_origin_mm: [i64; 2],
}

impl GridSpec {
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.cell_m == 0 {
            return Err(ref_130("geo.overlay.grid.zero_cell_m"));
        }
        if self.tile_cells == 0 || self.tile_cells > MAX_TILE_CELLS {
            return Err(ref_130("geo.overlay.grid.tile_cells_overflow"));
        }
        Ok(())
    }

    pub fn cell_mm(&self) -> i64 {
        i64::from(self.cell_m) * 1_000
    }

    pub fn cell_area_cm2(&self) -> u64 {
        let m = u64::from(self.cell_m);
        m * m * 10_000
    }
}

/// One validated integer-mm input polygon assigned to one of the 6 coverage slots (`0..6`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OverlayPolygon {
    /// Slot index in `UnitRef` declaration order: 0 Stand, 1 Parcel, 2 Smz, 3 Soil, 4 Road,
    /// 5 ExternalOpening (`B3D-WP-04-22`).
    pub layer: usize,
    pub unit_key: String,
    pub source_id: String,
    pub fid: u64,
    pub polygon: PolygonMm,
}

/// Boundary-only opening polygon (`B3D-WP-04-68`): splits faces inside each cell without filling
/// any of the 6 coverage slots so every opening footprint is exact faces.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpeningRing {
    pub opening_id: String,
    pub source_id: String,
    pub fid: u64,
    pub polygon: PolygonMm,
}

/// Tile + cell grid coordinate.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct CellCoord {
    pub tile_y: i16,
    pub tile_x: i16,
    pub row: u16,
    pub col: u16,
}

/// Pack `(tile_y, tile_x, row, col, idx)` into a 64-bit `FaceId` (`B3D-WP-04-23`):
/// - bits 63..=48: `tile_y` (`i16`)
/// - bits 47..=32: `tile_x` (`i16`)
/// - bits 31..=22: `row` (`u10`, `< 1024`)
/// - bits 21..=12: `col` (`u10`, `< 1024`)
/// - bits 11..=0:  `idx` (`u12`, `< 4096`)
pub fn pack_face_id(
    tile_y: i16,
    tile_x: i16,
    row: u16,
    col: u16,
    idx: u16,
) -> Result<u64, Refusal> {
    if u32::from(row) >= MAX_TILE_CELLS || u32::from(col) >= MAX_TILE_CELLS {
        return Err(ref_130("geo.overlay.faceid.cell_coord_overflow"));
    }
    if usize::from(idx) >= MAX_FACES_PER_CELL {
        return Err(ref_130("geo.overlay.faceid.idx_overflow"));
    }
    let ty = u64::from(tile_y as u16) << 48;
    let tx = u64::from(tile_x as u16) << 32;
    let r = u64::from(row & 0x3FF) << 22;
    let c = u64::from(col & 0x3FF) << 12;
    let i = u64::from(idx & 0xFFF);
    Ok(ty | tx | r | c | i)
}

/// Unpack a 64-bit `FaceId` into `(tile_y, tile_x, row, col, idx)`.
pub fn unpack_face_id(face_id: u64) -> (i16, i16, u16, u16, u16) {
    let tile_y = ((face_id >> 48) & 0xFFFF) as u16 as i16;
    let tile_x = ((face_id >> 32) & 0xFFFF) as u16 as i16;
    let row = ((face_id >> 22) & 0x3FF) as u16;
    let col = ((face_id >> 12) & 0x3FF) as u16;
    let idx = (face_id & 0xFFF) as u16;
    (tile_y, tile_x, row, col, idx)
}

/// One connected cell-clipped face produced by stage 5.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OverlayFace {
    pub idx: u16,
    pub face_id: u64,
    pub outer: Vec<RatPoint>,
    pub holes: Vec<Vec<RatPoint>>,
    pub exact_area_cm2: BigRat,
    pub area_cm2: u32,
    /// Covering unit keys per coverage slot (`0..6`), sorted ascending.
    pub slots: [BTreeSet<String>; NUM_COVERAGE_SLOTS],
    /// Opening IDs covering this face (boundary-only rings; never fill `slots`).
    pub openings: BTreeSet<String>,
}

/// One sparsely stored cell (stored iff at least one face covers a slot or opening; carries ALL
/// faces of the cell including no-data and 0 cm² faces so `Σ area_cm2 == cell_area_cm2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OverlayCell {
    pub cell: CellCoord,
    pub faces: Vec<OverlayFace>,
    pub zero_area_faces: u64,
}

/// Complete deterministic output of stage 5 (`overlay`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OverlayResult {
    pub cells: Vec<OverlayCell>,
    pub cells_stored: u64,
    pub tiles_stored: u64,
    pub faces_total: u64,
    pub zero_area_faces: u64,
    pub opening_rings: u64,
    pub opening_patches_dropped: u64,
}

/// Build the canonical stage-5 (`overlay`) receipt row (`B3D-WP-04-61`).
pub fn stage5_receipt_row(
    mut inputs: Vec<Digest32>,
    mut outputs: Vec<(String, Digest32)>,
    result: &OverlayResult,
    tolerances: [u32; 3],
) -> StageReceiptRow {
    inputs.sort();
    inputs.dedup();
    outputs.sort_by(|a, b| a.0.cmp(&b.0));
    StageReceiptRow {
        stage: 5,
        name: "overlay".to_owned(),
        inputs,
        outputs,
        counts: vec![
            ("cells_stored".to_owned(), result.cells_stored),
            ("faces".to_owned(), result.faces_total),
            (
                "opening_patches_dropped".to_owned(),
                result.opening_patches_dropped,
            ),
            ("opening_rings".to_owned(), result.opening_rings),
            ("tiles_stored".to_owned(), result.tiles_stored),
            ("zero_area_faces".to_owned(), result.zero_area_faces),
        ],
        tolerances,
    }
}

/// Hamilton largest-remainder rounding of exact rational face areas in `cm²` to integer `cm²`
/// summing to exactly `target_total_cm2` (`9,000,000` for 30 m cells).
///
/// Exact sum must equal `target_total_cm2` (refuses `FFOREST-REF-130` otherwise); fractional-part
/// ties strictly break to the lower `idx` (`GATE-GEO-01`).
pub fn largest_remainder_round(
    areas_cm2: &[BigRat],
    target_total_cm2: u64,
) -> Result<Vec<u32>, Refusal> {
    if areas_cm2.is_empty() {
        return Err(ref_130("geo.overlay.round.empty_cell"));
    }
    let mut exact_sum = BigRat::zero();
    let mut floors = Vec::with_capacity(areas_cm2.len());
    let mut rems = Vec::with_capacity(areas_cm2.len());
    let mut floor_sum = 0u64;

    for (idx, a) in areas_cm2.iter().enumerate() {
        if a.is_negative() {
            return Err(ref_130("geo.overlay.round.negative_area"));
        }
        exact_sum = exact_sum.add_ref(a);
        let (f, rem) = a
            .floor_and_rem_u64()
            .ok_or_else(|| ref_130("geo.overlay.round.floor_overflow"))?;
        let f_u32 = u32::try_from(f).map_err(|_| ref_130("geo.overlay.round.u32_overflow"))?;
        floor_sum = floor_sum
            .checked_add(f)
            .ok_or_else(|| ref_130("geo.overlay.round.sum_overflow"))?;
        floors.push(f_u32);
        rems.push((idx, rem));
    }

    if exact_sum != BigRat::from_u64(target_total_cm2) {
        return Err(ref_130("geo.overlay.round.exact_sum_mismatch"));
    }
    if floor_sum > target_total_cm2 {
        return Err(ref_130("geo.overlay.round.floor_exceeds_target"));
    }
    let remainder_cm2 = (target_total_cm2 - floor_sum) as usize;
    if remainder_cm2 >= areas_cm2.len() {
        return Err(ref_130("geo.overlay.round.remainder_oob"));
    }

    // Sort descending by fractional part, breaking ties strictly to lower `idx`.
    rems.sort_by(|(i1, r1), (i2, r2)| r2.cmp(r1).then_with(|| i1.cmp(i2)));
    for &(idx, _) in rems.iter().take(remainder_cm2) {
        floors[idx] = floors[idx]
            .checked_add(1)
            .ok_or_else(|| ref_130("geo.overlay.round.bump_overflow"))?;
    }

    let check_sum: u64 = floors.iter().map(|&v| u64::from(v)).sum();
    if check_sum != target_total_cm2 {
        return Err(ref_130("geo.overlay.round.post_sum_mismatch"));
    }
    Ok(floors)
}

/// Run stage-5 exact polygon∩grid overlay over all validated quantized polygons and boundary-only
/// opening rings (`BD-137` Scope §§1–5).
pub fn overlay_grid(
    grid: &GridSpec,
    polygons: &[OverlayPolygon],
    openings: &[OpeningRing],
) -> Result<OverlayResult, Refusal> {
    grid.validate()?;

    // Re-validate every quantized input polygon & opening ring before any overlay (B3D-WP-04-66).
    for poly in polygons {
        if poly.layer >= NUM_COVERAGE_SLOTS {
            return Err(ref_130("geo.overlay.input.invalid_layer_slot"));
        }
        if poly.unit_key.is_empty() {
            return Err(ref_130("geo.overlay.input.empty_unit_key"));
        }
        let geom = GeometryMm::Polygon(poly.polygon.clone());
        validate_quantized(&geom, &FeatureRef::stage5_quantized(&poly.source_id, poly.fid, true))?;
    }
    for op in openings {
        if op.opening_id.is_empty() {
            return Err(ref_130("geo.overlay.input.empty_opening_id"));
        }
        let geom = GeometryMm::Polygon(op.polygon.clone());
        validate_quantized(&geom, &FeatureRef::stage5_quantized(&op.source_id, op.fid, true))?;
    }

    let cell_mm = grid.cell_mm();
    let tile_cells_i64 = i64::from(grid.tile_cells);

    // Precompute bounding boxes of polygons & openings in integer mm and collect candidate cells.
    let poly_bboxes: Vec<[i64; 4]> = polygons.iter().map(|p| ring_bbox(&p.polygon.exterior)).collect();
    let op_bboxes: Vec<[i64; 4]> = openings.iter().map(|o| ring_bbox(&o.polygon.exterior)).collect();

    let mut cell_to_polys: BTreeMap<CellCoord, (Vec<usize>, Vec<usize>)> = BTreeMap::new();

    for (idx, bb) in poly_bboxes.iter().enumerate() {
        for cell in cells_for_bbox(*bb, grid, cell_mm, tile_cells_i64)? {
            cell_to_polys.entry(cell).or_default().0.push(idx);
        }
    }
    for (idx, bb) in op_bboxes.iter().enumerate() {
        for cell in cells_for_bbox(*bb, grid, cell_mm, tile_cells_i64)? {
            cell_to_polys.entry(cell).or_default().1.push(idx);
        }
    }

    let mut cells = Vec::new();
    let mut tiles_seen: BTreeSet<(i16, i16)> = BTreeSet::new();
    let mut faces_total = 0u64;
    let mut zero_area_faces_total = 0u64;

    for (cell_coord, (p_idxs, o_idxs)) in cell_to_polys {
        let x0 = grid.grid_origin_mm[0]
            + (i64::from(cell_coord.tile_x) * tile_cells_i64 + i64::from(cell_coord.col)) * cell_mm;
        let y0 = grid.grid_origin_mm[1]
            + (i64::from(cell_coord.tile_y) * tile_cells_i64 + i64::from(cell_coord.row)) * cell_mm;
        let x1 = x0 + cell_mm;
        let y1 = y0 + cell_mm;

        let cell_polys: Vec<&OverlayPolygon> = p_idxs.iter().map(|&i| &polygons[i]).collect();
        let cell_ops: Vec<&OpeningRing> = o_idxs.iter().map(|&i| &openings[i]).collect();

        let overlay_cell = overlay_single_cell(
            cell_coord,
            [x0, y0, x1, y1],
            grid.cell_area_cm2(),
            &cell_polys,
            &cell_ops,
        )?;

        // Sparse storage rule (B3D-WP-04-22): store cell iff at least one face covers a slot or
        // opening.
        let has_nonzero = overlay_cell
            .faces
            .iter()
            .any(|f| f.slots.iter().any(|s| !s.is_empty()) || !f.openings.is_empty());
        if has_nonzero {
            tiles_seen.insert((cell_coord.tile_y, cell_coord.tile_x));
            faces_total += overlay_cell.faces.len() as u64;
            zero_area_faces_total += overlay_cell.zero_area_faces;
            cells.push(overlay_cell);
        }
    }

    Ok(OverlayResult {
        cells_stored: cells.len() as u64,
        tiles_stored: tiles_seen.len() as u64,
        faces_total,
        zero_area_faces: zero_area_faces_total,
        opening_rings: openings.len() as u64,
        opening_patches_dropped: 0,
        cells,
    })
}

fn ring_bbox(ring: &RingMm) -> [i64; 4] {
    let mut min_x = i64::MAX;
    let mut min_y = i64::MAX;
    let mut max_x = i64::MIN;
    let mut max_y = i64::MIN;
    for &[x, y] in &ring.0 {
        if x < min_x {
            min_x = x;
        }
        if x > max_x {
            max_x = x;
        }
        if y < min_y {
            min_y = y;
        }
        if y > max_y {
            max_y = y;
        }
    }
    [min_x, min_y, max_x, max_y]
}

fn cells_for_bbox(
    bb: [i64; 4],
    grid: &GridSpec,
    cell_mm: i64,
    tile_cells: i64,
) -> Result<Vec<CellCoord>, Refusal> {
    let [min_x, min_y, max_x, max_y] = bb;
    if min_x >= max_x || min_y >= max_y {
        return Ok(Vec::new());
    }
    let gx0 = (min_x - grid.grid_origin_mm[0]).div_euclid(cell_mm);
    let gx1 = (max_x - 1 - grid.grid_origin_mm[0]).div_euclid(cell_mm);
    let gy0 = (min_y - grid.grid_origin_mm[1]).div_euclid(cell_mm);
    let gy1 = (max_y - 1 - grid.grid_origin_mm[1]).div_euclid(cell_mm);

    let mut out = Vec::new();
    for gy in gy0..=gy1 {
        let tile_y_i64 = gy.div_euclid(tile_cells);
        let row = gy.rem_euclid(tile_cells) as u16;
        if tile_y_i64.abs() > MAX_TILE_INDEX_ABS {
            return Err(ref_130("geo.overlay.tile_y_overflow"));
        }
        let tile_y = tile_y_i64 as i16;
        for gx in gx0..=gx1 {
            let tile_x_i64 = gx.div_euclid(tile_cells);
            let col = gx.rem_euclid(tile_cells) as u16;
            if tile_x_i64.abs() > MAX_TILE_INDEX_ABS {
                return Err(ref_130("geo.overlay.tile_x_overflow"));
            }
            let tile_x = tile_x_i64 as i16;
            out.push(CellCoord {
                tile_y,
                tile_x,
                row,
                col,
            });
        }
    }
    Ok(out)
}

// ----------------------------------------------------------------------------- Exact rational single-cell planar arrangement

fn rat_cross(ax: &BigRat, ay: &BigRat, bx: &BigRat, by: &BigRat) -> BigRat {
    ax.mul_ref(by).sub_ref(&ay.mul_ref(bx))
}

fn rat_orient(a: &RatPoint, b: &RatPoint, c: &RatPoint) -> Ordering {
    let abx = b.x.sub_ref(&a.x);
    let aby = b.y.sub_ref(&a.y);
    let acx = c.x.sub_ref(&a.x);
    let acy = c.y.sub_ref(&a.y);
    let det = rat_cross(&abx, &aby, &acx, &acy);
    det.cmp(&BigRat::zero())
}

/// Exact rational Liang–Barsky clip of integer-mm segment `[a, b]` to closed box `[x0, y0, x1, y1]`.
fn clip_segment_to_box(a: [i64; 2], b: [i64; 2], box_mm: [i64; 4]) -> Option<(RatPoint, RatPoint)> {
    let [x0, y0, x1, y1] = box_mm;
    let dx = BigRat::from_i128(i128::from(b[0]) - i128::from(a[0]));
    let dy = BigRat::from_i128(i128::from(b[1]) - i128::from(a[1]));
    let mut t0 = BigRat::zero();
    let mut t1 = BigRat::one();

    let clip_edge = |p: &BigRat, q: &BigRat, t0: &mut BigRat, t1: &mut BigRat| -> bool {
        if p.is_zero() {
            return !q.is_negative();
        }
        let r = q.div_ref(p);
        if p.is_negative() {
            if r > *t1 {
                return false;
            }
            if r > *t0 {
                *t0 = r;
            }
        } else {
            if r < *t0 {
                return false;
            }
            if r < *t1 {
                *t1 = r;
            }
        }
        true
    };

    let ax = BigRat::from_i64(a[0]);
    let ay = BigRat::from_i64(a[1]);
    let p_left = dx.neg_ref();
    let q_left = ax.sub_ref(&BigRat::from_i64(x0));
    if !clip_edge(&p_left, &q_left, &mut t0, &mut t1) {
        return None;
    }
    let q_right = BigRat::from_i64(x1).sub_ref(&ax);
    if !clip_edge(&dx, &q_right, &mut t0, &mut t1) {
        return None;
    }
    let p_bot = dy.neg_ref();
    let q_bot = ay.sub_ref(&BigRat::from_i64(y0));
    if !clip_edge(&p_bot, &q_bot, &mut t0, &mut t1) {
        return None;
    }
    let q_top = BigRat::from_i64(y1).sub_ref(&ay);
    if !clip_edge(&dy, &q_top, &mut t0, &mut t1) {
        return None;
    }
    if t0 >= t1 {
        return None;
    }

    let p0 = RatPoint {
        x: ax.add_ref(&dx.mul_ref(&t0)),
        y: ay.add_ref(&dy.mul_ref(&t0)),
    };
    let p1 = RatPoint {
        x: ax.add_ref(&dx.mul_ref(&t1)),
        y: ay.add_ref(&dy.mul_ref(&t1)),
    };
    if p0 == p1 { None } else { Some((p0, p1)) }
}

fn push_ring_clipped_segments(
    ring: &RingMm,
    box_mm: [i64; 4],
    out: &mut Vec<(RatPoint, RatPoint)>,
) {
    if ring.0.len() < 2 {
        return;
    }
    for w in ring.0.windows(2) {
        if w[0] == w[1] {
            continue;
        }
        if let Some(seg) = clip_segment_to_box(w[0], w[1], box_mm) {
            out.push(seg);
        }
    }
}

fn seg_bbox(seg: &(RatPoint, RatPoint)) -> (RatPoint, RatPoint) {
    let min_x = if seg.0.x <= seg.1.x {
        seg.0.x.clone()
    } else {
        seg.1.x.clone()
    };
    let max_x = if seg.0.x >= seg.1.x {
        seg.0.x.clone()
    } else {
        seg.1.x.clone()
    };
    let min_y = if seg.0.y <= seg.1.y {
        seg.0.y.clone()
    } else {
        seg.1.y.clone()
    };
    let max_y = if seg.0.y >= seg.1.y {
        seg.0.y.clone()
    } else {
        seg.1.y.clone()
    };
    (
        RatPoint { x: min_x, y: min_y },
        RatPoint { x: max_x, y: max_y },
    )
}

fn point_param_on_collinear_seg(p: &RatPoint, a: &RatPoint, b: &RatPoint) -> Option<BigRat> {
    let dx = b.x.sub_ref(&a.x);
    let dy = b.y.sub_ref(&a.y);
    let t = if !dx.is_zero() {
        p.x.sub_ref(&a.x).div_ref(&dx)
    } else if !dy.is_zero() {
        p.y.sub_ref(&a.y).div_ref(&dy)
    } else {
        return None;
    };
    let zero = BigRat::zero();
    let one = BigRat::one();
    if t > zero && t < one { Some(t) } else { None }
}

/// Exact CCW angular comparison of non-zero rational direction vectors (zero float!).
fn cmp_dir_ccw(a: &(BigRat, BigRat), b: &(BigRat, BigRat)) -> Ordering {
    let half = |(dx, dy): &(BigRat, BigRat)| -> u8 {
        if dy.is_positive() || (dy.is_zero() && dx.is_positive()) {
            0
        } else {
            1
        }
    };
    half(a).cmp(&half(b)).then_with(|| {
        let cr = rat_cross(&a.0, &a.1, &b.0, &b.1);
        // cr > 0 means `a` is CCW-before `b` -> Ordering::Less.
        BigRat::zero().cmp(&cr)
    })
}

/// Exact rational twice signed shoelace area `2A = sum (x_i y_{i+1} - x_{i+1} y_i)` (in mm²).
fn twice_signed_area_mm2(ring: &[RatPoint]) -> BigRat {
    let n = ring.len();
    let mut sum = BigRat::zero();
    for i in 0..n {
        let a = &ring[i];
        let b = &ring[(i + 1) % n];
        let term = rat_cross(&a.x, &a.y, &b.x, &b.y);
        sum = sum.add_ref(&term);
    }
    sum
}

/// Exact rational point-in-ring test (strictly interior = true; uses exact rational horizontal ray
/// casting to `+inf` with half-open top-endpoint convention).
fn point_in_rat_ring(pt: &RatPoint, ring: &[RatPoint]) -> bool {
    let n = ring.len();
    let mut inside = false;
    for i in 0..n {
        let a = &ring[i];
        let b = &ring[(i + 1) % n];
        let a_above = a.y > pt.y;
        let b_above = b.y > pt.y;
        if a_above != b_above {
            // Exact x-coordinate of intersection of segment a-b with y = pt.y.
            let dy = b.y.sub_ref(&a.y);
            let dx = b.x.sub_ref(&a.x);
            let x_int = a.x.add_ref(&pt.y.sub_ref(&a.y).mul_ref(&dx).div_ref(&dy));
            if x_int > pt.x {
                inside = !inside;
            }
        }
    }
    inside
}

/// Exact rational point-in-quantized-ring test (for integer-mm `RingMm`).
fn point_in_mm_ring(pt: &RatPoint, ring: &RingMm) -> bool {
    if ring.0.len() < 4 {
        return false;
    }
    let mut inside = false;
    for w in ring.0.windows(2) {
        let a = RatPoint::from_mm(w[0]);
        let b = RatPoint::from_mm(w[1]);
        let a_above = a.y > pt.y;
        let b_above = b.y > pt.y;
        if a_above != b_above {
            let dy = b.y.sub_ref(&a.y);
            let dx = b.x.sub_ref(&a.x);
            let x_int = a.x.add_ref(&pt.y.sub_ref(&a.y).mul_ref(&dx).div_ref(&dy));
            if x_int > pt.x {
                inside = !inside;
            }
        }
    }
    inside
}

fn point_in_mm_polygon(pt: &RatPoint, poly: &PolygonMm) -> bool {
    if !point_in_mm_ring(pt, &poly.exterior) {
        return false;
    }
    for hole in &poly.holes {
        if point_in_mm_ring(pt, hole) {
            return false;
        }
    }
    true
}

/// Compute a guaranteed strictly-interior exact rational witness point of a planar face
/// (`outer` CCW + zero or more `holes` CW) via exact rational slab scanline (zero float!).
fn interior_witness_point(outer: &[RatPoint], holes: &[Vec<RatPoint>]) -> Result<RatPoint, Refusal> {
    let mut ys: Vec<BigRat> = Vec::new();
    for p in outer {
        ys.push(p.y.clone());
    }
    for h in holes {
        for p in h {
            ys.push(p.y.clone());
        }
    }
    ys.sort();
    ys.dedup();
    let two = BigRat::from_i64(2);

    for pair in ys.windows(2) {
        let y_mid = pair[0].add_ref(&pair[1]).div_ref(&two);
        let mut xs: Vec<BigRat> = Vec::new();
        let collect_crossings = |ring: &[RatPoint], xs: &mut Vec<BigRat>| {
            let n = ring.len();
            for i in 0..n {
                let a = &ring[i];
                let b = &ring[(i + 1) % n];
                let a_above = a.y > y_mid;
                let b_above = b.y > y_mid;
                if a_above != b_above {
                    let dy = b.y.sub_ref(&a.y);
                    let dx = b.x.sub_ref(&a.x);
                    let x_int = a.x.add_ref(&y_mid.sub_ref(&a.y).mul_ref(&dx).div_ref(&dy));
                    xs.push(x_int);
                }
            }
        };
        collect_crossings(outer, &mut xs);
        for h in holes {
            collect_crossings(h, &mut xs);
        }
        xs.sort();
        // Cancel any paired identical crossings (defensive against degenerate zero-width spikes)
        // and pick the first strictly open odd-parity interval (xs[0], xs[1]).
        let mut clean_xs: Vec<BigRat> = Vec::with_capacity(xs.len());
        let mut idx = 0;
        while idx < xs.len() {
            if idx + 1 < xs.len() && xs[idx] == xs[idx + 1] {
                idx += 2;
            } else {
                clean_xs.push(xs[idx].clone());
                idx += 1;
            }
        }
        if clean_xs.len() >= 2 && clean_xs[0] < clean_xs[1] {
            let x_mid = clean_xs[0].add_ref(&clean_xs[1]).div_ref(&two);
            return Ok(RatPoint { x: x_mid, y: y_mid });
        }
    }
    Err(ref_130("geo.overlay.witness.no_interior_slab"))
}

struct RawFace {
    outer: Vec<RatPoint>,
    holes: Vec<Vec<RatPoint>>,
    outer_area_mm2: BigRat,
    net_area_mm2: BigRat,
}

struct KeyedFace {
    min_yx: (i64, i64),
    exact_area_cm2: BigRat,
    vcount: usize,
    raw: RawFace,
}

fn overlay_single_cell(
    cell: CellCoord,
    box_mm: [i64; 4],
    cell_area_cm2: u64,
    polys: &[&OverlayPolygon],
    openings: &[&OpeningRing],
) -> Result<OverlayCell, Refusal> {
    let [x0, y0, x1, y1] = box_mm;
    let c00 = RatPoint::from_mm([x0, y0]);
    let c10 = RatPoint::from_mm([x1, y0]);
    let c11 = RatPoint::from_mm([x1, y1]);
    let c01 = RatPoint::from_mm([x0, y1]);

    // 1. Collect cell boundary segments + all clipped polygon & opening ring segments.
    let mut segs: Vec<(RatPoint, RatPoint)> = vec![
        (c00.clone(), c10.clone()),
        (c10.clone(), c11.clone()),
        (c11.clone(), c01.clone()),
        (c01.clone(), c00.clone()),
    ];
    for poly in polys {
        push_ring_clipped_segments(&poly.polygon.exterior, box_mm, &mut segs);
        for hole in &poly.polygon.holes {
            push_ring_clipped_segments(hole, box_mm, &mut segs);
        }
    }
    for op in openings {
        push_ring_clipped_segments(&op.polygon.exterior, box_mm, &mut segs);
        for hole in &op.polygon.holes {
            push_ring_clipped_segments(hole, box_mm, &mut segs);
        }
    }

    // Exact interior-cell fast path: when zero polygon or opening edges enter the cell interior,
    // the entire cell is a single uncut rectangle whose exact area is `cell_area_cm2` and whose
    // exact center is strictly interior to every candidate polygon/opening. Output is bit-for-bit
    // identical to the general DCEL path below.
    if segs.len() == 4 {
        let face_id = pack_face_id(cell.tile_y, cell.tile_x, cell.row, cell.col, 0)?;
        let witness = RatPoint {
            x: c00.x.add_ref(&c11.x).div_u64(2),
            y: c00.y.add_ref(&c11.y).div_u64(2),
        };
        let mut slots: [BTreeSet<String>; NUM_COVERAGE_SLOTS] = Default::default();
        for poly in polys {
            if point_in_mm_polygon(&witness, &poly.polygon) {
                slots[poly.layer].insert(poly.unit_key.clone());
            }
        }
        let mut op_set = BTreeSet::new();
        for op in openings {
            if point_in_mm_polygon(&witness, &op.polygon) {
                op_set.insert(op.opening_id.clone());
            }
        }
        let area_cm2 = u32::try_from(cell_area_cm2)
            .map_err(|_| ref_130("geo.overlay.fast_path.area_overflow"))?;
        let exact_area_cm2 = BigRat::from_i64(i64::from(area_cm2));
        return Ok(OverlayCell {
            cell,
            faces: vec![OverlayFace {
                idx: 0,
                face_id,
                outer: vec![c00.clone(), c10, c11, c01, c00],
                holes: Vec::new(),
                exact_area_cm2,
                area_cm2,
                slots,
                openings: op_set,
            }],
            zero_area_faces: u64::from(area_cm2 == 0),
        });
    }

    // 2. Pairwise exact segment splitting (collect parametric split t in (0, 1) per segment).
    let n_segs = segs.len();
    let bboxes: Vec<(RatPoint, RatPoint)> = segs.iter().map(seg_bbox).collect();
    let mut splits: Vec<Vec<BigRat>> = vec![Vec::new(); n_segs];
    let zero = BigRat::zero();
    let one = BigRat::one();

    for i in 0..n_segs {
        let (ref a, ref b) = segs[i];
        let (ref bi_min, ref bi_max) = bboxes[i];
        let abx = b.x.sub_ref(&a.x);
        let aby = b.y.sub_ref(&a.y);

        for j in (i + 1)..n_segs {
            let (ref bj_min, ref bj_max) = bboxes[j];
            if bi_max.x < bj_min.x
                || bj_max.x < bi_min.x
                || bi_max.y < bj_min.y
                || bj_max.y < bi_min.y
            {
                continue;
            }
            let (ref c, ref d) = segs[j];
            let cdx = d.x.sub_ref(&c.x);
            let cdy = d.y.sub_ref(&c.y);
            let denom = rat_cross(&abx, &aby, &cdx, &cdy);
            if !denom.is_zero() {
                let acx = c.x.sub_ref(&a.x);
                let acy = c.y.sub_ref(&a.y);
                let t = rat_cross(&acx, &acy, &cdx, &cdy).div_ref(&denom);
                let u = rat_cross(&acx, &acy, &abx, &aby).div_ref(&denom);
                if t >= zero && t <= one && u >= zero && u <= one {
                    if t > zero && t < one {
                        splits[i].push(t);
                    }
                    if u > zero && u < one {
                        splits[j].push(u);
                    }
                }
            } else if rat_orient(a, b, c) == Ordering::Equal {
                // Collinear segments: split each at the other's interior endpoints.
                if let Some(t) = point_param_on_collinear_seg(c, a, b) {
                    splits[i].push(t);
                }
                if let Some(t) = point_param_on_collinear_seg(d, a, b) {
                    splits[i].push(t);
                }
                if let Some(u) = point_param_on_collinear_seg(a, c, d) {
                    splits[j].push(u);
                }
                if let Some(u) = point_param_on_collinear_seg(b, c, d) {
                    splits[j].push(u);
                }
            }
        }
    }

    // 3. Materialize unique vertices and deduplicated undirected atomic edges.
    let mut pt_to_id: BTreeMap<RatPoint, usize> = BTreeMap::new();
    let mut pts: Vec<RatPoint> = Vec::new();
    let mut intern = |p: RatPoint| -> usize {
        if let Some(&id) = pt_to_id.get(&p) {
            id
        } else {
            let id = pts.len();
            pt_to_id.insert(p.clone(), id);
            pts.push(p);
            id
        }
    };

    let mut undirected: BTreeSet<(usize, usize)> = BTreeSet::new();
    for (seg_idx, (a, b)) in segs.into_iter().enumerate() {
        let mut ts = std::mem::take(&mut splits[seg_idx]);
        ts.push(BigRat::zero());
        ts.push(BigRat::one());
        ts.sort();
        ts.dedup();
        let dx = b.x.sub_ref(&a.x);
        let dy = b.y.sub_ref(&a.y);
        let mut prev_v = intern(a.clone());
        for t in ts.into_iter().skip(1) {
            let cur_pt = if t == one {
                b.clone()
            } else {
                RatPoint {
                    x: a.x.add_ref(&dx.mul_ref(&t)),
                    y: a.y.add_ref(&dy.mul_ref(&t)),
                }
            };
            let cur_v = intern(cur_pt);
            if prev_v != cur_v {
                let edge = if prev_v < cur_v {
                    (prev_v, cur_v)
                } else {
                    (cur_v, prev_v)
                };
                undirected.insert(edge);
            }
            prev_v = cur_v;
        }
    }

    // 4. Build DCEL half-edges sorted CCW around each vertex, then trace all face cycles.
    let n_undir = undirected.len();
    let mut he_from = Vec::with_capacity(n_undir * 2);
    let mut he_to = Vec::with_capacity(n_undir * 2);
    let mut out_adj: Vec<Vec<usize>> = vec![Vec::new(); pts.len()];

    for (u, v) in undirected {
        let he_fwd = he_from.len();
        he_from.push(u);
        he_to.push(v);
        out_adj[u].push(he_fwd);

        let he_rev = he_from.len();
        he_from.push(v);
        he_to.push(u);
        out_adj[v].push(he_rev);
    }

    // Exact CCW sort of outgoing half-edges around each vertex (zero float).
    let mut he_pos_in_out = vec![0usize; he_from.len()];
    for (v, list) in out_adj.iter_mut().enumerate() {
        let pv = &pts[v];
        let mut with_dirs: Vec<(usize, (BigRat, BigRat))> = list
            .iter()
            .map(|&he| {
                let dst = &pts[he_to[he]];
                (he, (dst.x.sub_ref(&pv.x), dst.y.sub_ref(&pv.y)))
            })
            .collect();
        with_dirs.sort_by(|a, b| cmp_dir_ccw(&a.1, &b.1));
        list.clear();
        for (pos, (he, _)) in with_dirs.into_iter().enumerate() {
            list.push(he);
            he_pos_in_out[he] = pos;
        }
    }

    let mut visited = vec![false; he_from.len()];
    let mut pos_cycles: Vec<(Vec<RatPoint>, BigRat)> = Vec::new();
    let mut neg_cycles: Vec<(Vec<RatPoint>, BigRat)> = Vec::new();

    for start_he in 0..he_from.len() {
        if visited[start_he] {
            continue;
        }
        let mut ring_pts = Vec::new();
        let mut cur = start_he;
        while !visited[cur] {
            visited[cur] = true;
            ring_pts.push(pts[he_from[cur]].clone());
            let twin = cur ^ 1;
            let v = he_to[cur];
            let deg = out_adj[v].len();
            let k = he_pos_in_out[twin];
            cur = out_adj[v][(k + deg - 1) % deg];
        }
        if ring_pts.len() < 3 {
            continue;
        }
        let area2 = twice_signed_area_mm2(&ring_pts);
        if area2.is_positive() {
            pos_cycles.push((ring_pts, area2.div_u64(2)));
        } else if area2.is_negative() {
            neg_cycles.push((ring_pts, area2.abs().div_u64(2)));
        }
    }

    // 5. Attach interior hole cycles (CW cycles strictly inside some bounded face, excluding the
    //    cell's own unbounded exterior cycle which equals `cell_area_mm2`).
    let mut raw_faces: Vec<RawFace> = pos_cycles
        .into_iter()
        .map(|(outer, area_mm2)| RawFace {
            outer,
            holes: Vec::new(),
            outer_area_mm2: area_mm2.clone(),
            net_area_mm2: area_mm2,
        })
        .collect();

    let cell_area_mm2 = BigRat::from_u64(cell_area_cm2).mul_ref(&BigRat::from_u64(100));
    let mut outer_boundary_skipped = false;
    for (hole_ring, hole_area) in neg_cycles {
        if !outer_boundary_skipped && hole_area == cell_area_mm2 {
            outer_boundary_skipped = true;
            continue;
        }
        // Pick a vertex of the disconnected hole cycle and find the smallest-outer-area positive
        // cycle strictly containing it (comparing immutable `outer_area_mm2` guarantees exact
        // nesting even when earlier holes already reduced a parent's `net_area_mm2`).
        let sample = &hole_ring[0];
        let mut best_parent: Option<usize> = None;
        for (f_idx, rf) in raw_faces.iter().enumerate() {
            if rf.outer_area_mm2 <= hole_area {
                continue;
            }
            if point_in_rat_ring(sample, &rf.outer) {
                match best_parent {
                    None => best_parent = Some(f_idx),
                    Some(prev) if rf.outer_area_mm2 < raw_faces[prev].outer_area_mm2 => {
                        best_parent = Some(f_idx);
                    }
                    _ => {}
                }
            }
        }
        if let Some(p_idx) = best_parent {
            raw_faces[p_idx].net_area_mm2 = raw_faces[p_idx].net_area_mm2.sub_ref(&hole_area);
            raw_faces[p_idx].holes.push(hole_ring);
        }
    }

    if raw_faces.len() > MAX_FACES_PER_CELL {
        return Err(ref_130("geo.overlay.cell.faces_over_4096"));
    }

    // 6. Canonical in-cell face ordering (B3D-WP-04-23):
    //    smallest quantized ring vertex (y, then x, mm), then exact signed area, then vertex count.
    let mut keyed: Vec<KeyedFace> = Vec::with_capacity(raw_faces.len());
    for rf in raw_faces {
        let mut min_yx: Option<(i64, i64)> = None;
        for p in &rf.outer {
            let yx = p
                .quantized_mm_yx()
                .ok_or_else(|| ref_130("geo.overlay.face.vertex_quantize"))?;
            min_yx = Some(match min_yx {
                None => yx,
                Some(cur) => cur.min(yx),
            });
        }
        let min_yx = min_yx.ok_or_else(|| ref_130("geo.overlay.face.empty_outer"))?;
        let area_cm2 = rf.net_area_mm2.div_u64(100);
        let vcount = rf.outer.len();
        keyed.push(KeyedFace {
            min_yx,
            exact_area_cm2: area_cm2,
            vcount,
            raw: rf,
        });
    }
    keyed.sort_by(|a, b| {
        a.min_yx
            .cmp(&b.min_yx)
            .then_with(|| a.exact_area_cm2.cmp(&b.exact_area_cm2))
            .then_with(|| a.vcount.cmp(&b.vcount))
    });

    // 7. Largest-remainder rounding to exact `cell_area_cm2` (`9,000,000` cm² for 30 m cells).
    let exact_areas: Vec<BigRat> = keyed.iter().map(|k| k.exact_area_cm2.clone()).collect();
    let rounded = largest_remainder_round(&exact_areas, cell_area_cm2)?;

    // 8. Classify each face via exact strictly-interior witness point against input polygons & openings.
    let mut faces = Vec::with_capacity(keyed.len());
    let mut zero_area_faces = 0u64;

    for (idx_usize, (kf, area_cm2)) in keyed.into_iter().zip(rounded).enumerate() {
        let KeyedFace {
            exact_area_cm2,
            raw: rf,
            ..
        } = kf;
        let idx = idx_usize as u16;
        let face_id = pack_face_id(cell.tile_y, cell.tile_x, cell.row, cell.col, idx)?;
        let witness = interior_witness_point(&rf.outer, &rf.holes)?;

        let mut slots: [BTreeSet<String>; NUM_COVERAGE_SLOTS] = Default::default();
        for poly in polys {
            if point_in_mm_polygon(&witness, &poly.polygon) {
                slots[poly.layer].insert(poly.unit_key.clone());
            }
        }
        let mut op_set = BTreeSet::new();
        for op in openings {
            if point_in_mm_polygon(&witness, &op.polygon) {
                op_set.insert(op.opening_id.clone());
            }
        }
        if area_cm2 == 0 {
            zero_area_faces += 1;
        }
        faces.push(OverlayFace {
            idx,
            face_id,
            outer: rf.outer,
            holes: rf.holes,
            exact_area_cm2,
            area_cm2,
            slots,
            openings: op_set,
        });
    }

    Ok(OverlayCell {
        cell,
        faces,
        zero_area_faces,
    })
}

// ----------------------------------------------------------------------------- Raster 8-connected opening patch extractor (BET-LB-1, B3D-WP-04-68)

/// Extract boundary-only [`OpeningRing`] polygons from a binary loss pixel grid (`width × height`):
/// - Groups loss pixels into **8-connected** patches.
/// - Drops patches with `< min_pixels` (`5` under `BET-LB-1`) and returns their exact dropped count.
/// - For each admitted 8-connected patch, splits into 4-connected pixel-square sub-components so
///   every emitted [`PolygonMm`] is strictly OGC SF 1.2.1 valid (no corner-touching self-touching
///   rings!) while sharing the patch's `opening_id`.
pub fn extract_opening_patches(
    mask: &[bool],
    width: u32,
    height: u32,
    origin_mm: [i64; 2],
    pixel_mm: [i64; 2],
    min_pixels: usize,
    source_id: &str,
) -> Result<(Vec<OpeningRing>, u64), Refusal> {
    let w = width as usize;
    let h = height as usize;
    if mask.len() != w.saturating_mul(h) || pixel_mm[0] <= 0 || pixel_mm[1] <= 0 {
        return Err(ref_130("geo.overlay.openings.invalid_grid"));
    }

    // Step 1: 8-connected component labeling.
    let mut visited8 = vec![false; mask.len()];
    let mut patches: Vec<Vec<(usize, usize)>> = Vec::new();

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if !mask[idx] || visited8[idx] {
                continue;
            }
            let mut comp = Vec::new();
            let mut q = VecDeque::new();
            visited8[idx] = true;
            q.push_back((x, y));
            while let Some((cx, cy)) = q.pop_front() {
                comp.push((cx, cy));
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = cx as i32 + dx;
                        let ny = cy as i32 + dy;
                        if nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32 {
                            let nidx = (ny as usize) * w + (nx as usize);
                            if mask[nidx] && !visited8[nidx] {
                                visited8[nidx] = true;
                                q.push_back((nx as usize, ny as usize));
                            }
                        }
                    }
                }
            }
            patches.push(comp);
        }
    }

    // Step 2: Filter by `min_pixels` (`5`) and polygonize each 4-connected sub-component of every
    // admitted 8-connected patch.
    let mut rings = Vec::new();
    let mut dropped = 0u64;
    let mut fid_counter = 1u64;

    for (patch_idx, patch) in patches.into_iter().enumerate() {
        if patch.len() < min_pixels {
            dropped += 1;
            continue;
        }
        let opening_id = format!("{source_id}_patch_{patch_idx}");
        let mut remaining: BTreeSet<(usize, usize)> = patch.into_iter().collect();

        while let Some(&start) = remaining.iter().next() {
            let mut sub = BTreeSet::new();
            let mut q = VecDeque::new();
            remaining.remove(&start);
            sub.insert(start);
            q.push_back(start);
            while let Some((cx, cy)) = q.pop_front() {
                let nbrs = [
                    (cx.wrapping_sub(1), cy),
                    (cx + 1, cy),
                    (cx, cy.wrapping_sub(1)),
                    (cx, cy + 1),
                ];
                for n in nbrs {
                    if remaining.remove(&n) {
                        sub.insert(n);
                        q.push_back(n);
                    }
                }
            }
            let poly = pixel_set_to_polygon_mm(&sub, origin_mm, pixel_mm)?;
            rings.push(OpeningRing {
                opening_id: opening_id.clone(),
                source_id: source_id.to_owned(),
                fid: fid_counter,
                polygon: poly,
            });
            fid_counter += 1;
        }
    }

    Ok((rings, dropped))
}

/// Trace exact exterior + hole rings of a 4-connected set of unit grid squares in integer mm.
fn pixel_set_to_polygon_mm(
    pixels: &BTreeSet<(usize, usize)>,
    origin_mm: [i64; 2],
    pixel_mm: [i64; 2],
) -> Result<PolygonMm, Refusal> {
    // Emit CCW boundary edges around each pixel square `(px, py)` and cancel opposite shared edges.
    let mut edges: BTreeMap<(usize, usize), Vec<(usize, usize)>> = BTreeMap::new();
    let mut add_edge = |u: (usize, usize), v: (usize, usize)| {
        edges.entry(u).or_default().push(v);
    };
    for &(px, py) in pixels {
        // Bottom edge: (px, py) -> (px+1, py) unless (px, py-1) is present.
        if py == 0 || !pixels.contains(&(px, py - 1)) {
            add_edge((px, py), (px + 1, py));
        }
        // Right edge: (px+1, py) -> (px+1, py+1) unless (px+1, py) is present.
        if !pixels.contains(&(px + 1, py)) {
            add_edge((px + 1, py), (px + 1, py + 1));
        }
        // Top edge: (px+1, py+1) -> (px, py+1) unless (px, py+1) is present.
        if !pixels.contains(&(px, py + 1)) {
            add_edge((px + 1, py + 1), (px, py + 1));
        }
        // Left edge: (px, py+1) -> (px, py) unless (px-1, py) is present.
        if px == 0 || !pixels.contains(&(px - 1, py)) {
            add_edge((px, py + 1), (px, py));
        }
    }

    let mut loops: Vec<Vec<(usize, usize)>> = Vec::new();
    while let Some((&start, _)) = edges.iter().find(|(_, vs)| !vs.is_empty()) {
        let mut loop_pts = vec![start];
        let mut cur = start;
        let mut prev_dir: Option<(i32, i32)> = None;
        loop {
            let next_list = edges
                .get_mut(&cur)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| ref_130("geo.overlay.openings.open_boundary"))?;
            let pick_idx = if next_list.len() == 1 {
                0
            } else if let Some((pdx, pdy)) = prev_dir {
                // At a 4-connected checkerboard vertex (two outgoing edges), turn right (keep
                // interior on the left without crossing).
                next_list
                    .iter()
                    .position(|&(nx, ny)| {
                        let ndx = nx as i32 - cur.0 as i32;
                        let ndy = ny as i32 - cur.1 as i32;
                        // Right turn: pdx * ndy - pdy * ndx < 0.
                        pdx * ndy - pdy * ndx < 0
                    })
                    .unwrap_or(0)
            } else {
                0
            };
            let next = next_list.remove(pick_idx);
            prev_dir = Some((next.0 as i32 - cur.0 as i32, next.1 as i32 - cur.1 as i32));
            cur = next;
            loop_pts.push(cur);
            if cur == start {
                break;
            }
        }
        // Simplify collinear consecutive edges along pixel grid.
        let mut simplified = Vec::new();
        let m = loop_pts.len() - 1;
        for i in 0..m {
            let prev = loop_pts[(i + m - 1) % m];
            let curr = loop_pts[i];
            let next = loop_pts[(i + 1) % m];
            let d1 = (curr.0 as i64 - prev.0 as i64, curr.1 as i64 - prev.1 as i64);
            let d2 = (next.0 as i64 - curr.0 as i64, next.1 as i64 - curr.1 as i64);
            if d1.0 * d2.1 - d1.1 * d2.0 != 0 {
                simplified.push(curr);
            }
        }
        simplified.push(simplified[0]);
        loops.push(simplified);
    }

    let to_mm = |p: (usize, usize)| -> [i64; 2] {
        [
            origin_mm[0] + (p.0 as i64) * pixel_mm[0],
            origin_mm[1] + (p.1 as i64) * pixel_mm[1],
        ]
    };

    let mut exterior: Option<RingMm> = None;
    let mut holes: Vec<RingMm> = Vec::new();
    for lp in loops {
        let mut area2: i128 = 0;
        for w in lp.windows(2) {
            area2 += i128::from(w[0].0 as i64) * i128::from(w[1].1 as i64)
                - i128::from(w[1].0 as i64) * i128::from(w[0].1 as i64);
        }
        let ring = RingMm(lp.into_iter().map(to_mm).collect());
        if area2 > 0 {
            exterior = Some(ring);
        } else if area2 < 0 {
            holes.push(ring);
        }
    }

    Ok(PolygonMm {
        exterior: exterior.ok_or_else(|| ref_130("geo.overlay.openings.no_exterior"))?,
        holes,
    })
}
