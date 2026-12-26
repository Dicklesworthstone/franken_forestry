//! OGC Simple Features 1.2.1 exact polygon validation (`BD-135` Scope §9–§11, `B3D-WP-04-66`).
//!
//! - Source-coordinate validation ([`validate`]) uses ONLY L-05 exact predicates
//!   (`crate::vector::predicates::orient2d` and `crate::vector::expansion`). Zero float
//!   orientation or cross-product sign tests exist here.
//! - Quantized integer-mm validation ([`validate_quantized`]) uses exact `i128` cross products
//!   for `|coord| < 2^62`.
//! - Never auto-fixes: read-only reference in, `FFOREST-REF-131` (exit 3, naming source, feature,
//!   part/ring, first offending edges, and stage, with ZERO coordinates) on any violation.

use fforest_core::refusal::{REF_131, Refusal};

use super::expansion::{
    diff_expansion, expansion_product, expansion_sign, fast_expansion_sum_zeroelim, prod_diff,
};
use super::model::{FeatureRef, Geometry, GeometryMm, Polygon, PolygonMm, Ring, RingMm};
use super::predicates::{Sign, orient2d};

const MAX_MM_ABS: i64 = (1i64 << 62) - 1;

fn sanitize_locator_token(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "unknown".to_owned()
    } else {
        cleaned
    }
}

fn invalid_131(
    at: &FeatureRef,
    part: usize,
    ring: usize,
    edge_a: usize,
    edge_b: usize,
    reason: &str,
) -> Refusal {
    let src = sanitize_locator_token(&at.source_id);
    let loc = format!(
        "geo.vector.invalid.stage{}.src_{}.fid_{}.part_{}.ring_{}.edge_{}_{}.{}",
        at.stage, src, at.fid, part, ring, edge_a, edge_b, reason
    );
    Refusal::at(REF_131, loc).expect("registered REF_131 with sanitized locator")
}

// ----------------------------------------------------------------------------- Exact signed area (f64 via L-05 expansion)

/// Compute the exact sign of twice the signed shoelace area of a closed ring (`Positive` = CCW,
/// `Negative` = CW, `Zero` = zero-area) using ONLY L-05 `expansion` arithmetic (zero float
/// determinant sign test!).
pub(crate) fn exact_ring_area_sign_f64(verts: &[[f64; 2]]) -> Sign {
    let n = verts.len();
    if n < 3 {
        return Sign::Zero;
    }
    let mut acc: Vec<f64> = Vec::new();
    for i in 0..n {
        let a = verts[i];
        let b = verts[(i + 1) % n];
        let term = prod_diff(a[0], b[1], b[0], a[1]);
        if !term.is_empty() {
            acc = fast_expansion_sum_zeroelim(&acc, &term);
        }
    }
    match expansion_sign(&acc) {
        s if s > 0 => Sign::Positive,
        s if s < 0 => Sign::Negative,
        _ => Sign::Zero,
    }
}

/// Exact sign of `(a - b) · (c - b)` using ONLY L-05 `expansion` arithmetic (detects collinear
/// backtracking spikes when `orient2d(a, b, c) == Zero` and dot > 0).
fn exact_dot_sign_f64(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Sign {
    let ux = diff_expansion(a[0], b[0]);
    let uy = diff_expansion(a[1], b[1]);
    let vx = diff_expansion(c[0], b[0]);
    let vy = diff_expansion(c[1], b[1]);
    let px = expansion_product(&ux, &vx);
    let py = expansion_product(&uy, &vy);
    let tot = fast_expansion_sum_zeroelim(&px, &py);
    match expansion_sign(&tot) {
        s if s > 0 => Sign::Positive,
        s if s < 0 => Sign::Negative,
        _ => Sign::Zero,
    }
}

// ----------------------------------------------------------------------------- Generic exact geometric kernel

trait ExactCoord: Copy + PartialEq + Ord {
    fn orient(a: [Self; 2], b: [Self; 2], c: [Self; 2]) -> Sign;
    fn dot_sign(a: [Self; 2], b: [Self; 2], c: [Self; 2]) -> Sign;
    fn area_sign(verts: &[[Self; 2]]) -> Sign;
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct OrdF64(u64);

impl OrdF64 {
    fn from_finite(v: f64) -> Self {
        let bits = if v == 0.0 { 0.0_f64.to_bits() } else { v.to_bits() };
        let ord = if (bits & (1u64 << 63)) != 0 {
            !bits
        } else {
            bits ^ (1u64 << 63)
        };
        Self(ord)
    }

    fn to_f64(self) -> f64 {
        let bits = if (self.0 & (1u64 << 63)) != 0 {
            self.0 ^ (1u64 << 63)
        } else {
            !self.0
        };
        f64::from_bits(bits)
    }
}

impl ExactCoord for OrdF64 {
    fn orient(a: [Self; 2], b: [Self; 2], c: [Self; 2]) -> Sign {
        orient2d(
            [a[0].to_f64(), a[1].to_f64()],
            [b[0].to_f64(), b[1].to_f64()],
            [c[0].to_f64(), c[1].to_f64()],
        )
    }

    fn dot_sign(a: [Self; 2], b: [Self; 2], c: [Self; 2]) -> Sign {
        exact_dot_sign_f64(
            [a[0].to_f64(), a[1].to_f64()],
            [b[0].to_f64(), b[1].to_f64()],
            [c[0].to_f64(), c[1].to_f64()],
        )
    }

    fn area_sign(verts: &[[Self; 2]]) -> Sign {
        let raw: Vec<[f64; 2]> = verts.iter().map(|&[x, y]| [x.to_f64(), y.to_f64()]).collect();
        exact_ring_area_sign_f64(&raw)
    }
}

impl ExactCoord for i64 {
    fn orient(a: [Self; 2], b: [Self; 2], c: [Self; 2]) -> Sign {
        let abx = i128::from(b[0]) - i128::from(a[0]);
        let aby = i128::from(b[1]) - i128::from(a[1]);
        let acx = i128::from(c[0]) - i128::from(a[0]);
        let acy = i128::from(c[1]) - i128::from(a[1]);
        let cross = abx * acy - aby * acx;
        if cross > 0 {
            Sign::Positive
        } else if cross < 0 {
            Sign::Negative
        } else {
            Sign::Zero
        }
    }

    fn dot_sign(a: [Self; 2], b: [Self; 2], c: [Self; 2]) -> Sign {
        let ux = i128::from(a[0]) - i128::from(b[0]);
        let uy = i128::from(a[1]) - i128::from(b[1]);
        let vx = i128::from(c[0]) - i128::from(b[0]);
        let vy = i128::from(c[1]) - i128::from(b[1]);
        let dot = ux * vx + uy * vy;
        if dot > 0 {
            Sign::Positive
        } else if dot < 0 {
            Sign::Negative
        } else {
            Sign::Zero
        }
    }

    fn area_sign(verts: &[[Self; 2]]) -> Sign {
        let n = verts.len();
        if n < 3 {
            return Sign::Zero;
        }
        let mut sum: i128 = 0;
        for i in 0..n {
            let a = verts[i];
            let b = verts[(i + 1) % n];
            sum += i128::from(a[0]) * i128::from(b[1]) - i128::from(b[0]) * i128::from(a[1]);
        }
        if sum > 0 {
            Sign::Positive
        } else if sum < 0 {
            Sign::Negative
        } else {
            Sign::Zero
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SegRel<T> {
    Disjoint,
    TouchAtPoint([T; 2]),
    ProperCross,
    CollinearOverlap,
}

fn on_segment_closed<T: ExactCoord>(p: [T; 2], a: [T; 2], b: [T; 2]) -> bool {
    T::orient(a, b, p) == Sign::Zero
        && p[0] >= a[0].min(b[0])
        && p[0] <= a[0].max(b[0])
        && p[1] >= a[1].min(b[1])
        && p[1] <= a[1].max(b[1])
}

fn on_segment_open<T: ExactCoord>(p: [T; 2], a: [T; 2], b: [T; 2]) -> bool {
    p != a && p != b && on_segment_closed(p, a, b)
}

fn segment_relation<T: ExactCoord>(a: [T; 2], b: [T; 2], c: [T; 2], d: [T; 2]) -> SegRel<T> {
    // Fast exact axis-aligned bounding-box rejection.
    if a[0].max(b[0]) < c[0].min(d[0])
        || c[0].max(d[0]) < a[0].min(b[0])
        || a[1].max(b[1]) < c[1].min(d[1])
        || c[1].max(d[1]) < a[1].min(b[1])
    {
        return SegRel::Disjoint;
    }

    let o1 = T::orient(a, b, c);
    let o2 = T::orient(a, b, d);
    let o3 = T::orient(c, d, a);
    let o4 = T::orient(c, d, b);

    // Strictly opposite sides on both lines => proper crossing.
    if o1 != Sign::Zero && o2 != Sign::Zero && o1 != o2 && o3 != Sign::Zero && o4 != Sign::Zero && o3 != o4 {
        return SegRel::ProperCross;
    }

    // All four collinear: compare ordered intervals along x (or y if vertical).
    if o1 == Sign::Zero && o2 == Sign::Zero && o3 == Sign::Zero && o4 == Sign::Zero {
        let (a_lo, a_hi) = if a <= b { (a, b) } else { (b, a) };
        let (c_lo, c_hi) = if c <= d { (c, d) } else { (d, c) };
        let ov_lo = a_lo.max(c_lo);
        let ov_hi = a_hi.min(c_hi);
        if ov_lo < ov_hi {
            return SegRel::CollinearOverlap;
        }
        if ov_lo == ov_hi {
            return SegRel::TouchAtPoint(ov_lo);
        }
        return SegRel::Disjoint;
    }

    // Endpoint touching the other segment.
    if o1 == Sign::Zero && on_segment_closed(c, a, b) {
        return SegRel::TouchAtPoint(c);
    }
    if o2 == Sign::Zero && on_segment_closed(d, a, b) {
        return SegRel::TouchAtPoint(d);
    }
    if o3 == Sign::Zero && on_segment_closed(a, c, d) {
        return SegRel::TouchAtPoint(a);
    }
    if o4 == Sign::Zero && on_segment_closed(b, c, d) {
        return SegRel::TouchAtPoint(b);
    }

    SegRel::Disjoint
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PointLoc {
    Outside,
    OnBoundary,
    Inside,
}

/// Exact ray-casting point-in-ring test using ONLY `ExactCoord::orient` (zero float division!).
fn point_in_ring<T: ExactCoord>(p: [T; 2], verts: &[[T; 2]]) -> PointLoc {
    let n = verts.len();
    let mut inside = false;
    for i in 0..n {
        let a = verts[i];
        let b = verts[(i + 1) % n];
        if on_segment_closed(p, a, b) {
            return PointLoc::OnBoundary;
        }
        // Half-open horizontal ray to +infinity: edge crosses y = p[1] iff one endpoint is
        // strictly above and the other is at or below p[1].
        let a_above = a[1] > p[1];
        let b_above = b[1] > p[1];
        if a_above != b_above {
            // Order edge bottom-to-top so p lies strictly to the left of the upward edge iff
            // orient(lo, hi, p) == Positive.
            let (lo, hi) = if b_above { (a, b) } else { (b, a) };
            if T::orient(lo, hi, p) == Sign::Positive {
                inside = !inside;
            }
        }
    }
    if inside {
        PointLoc::Inside
    } else {
        PointLoc::Outside
    }
}

/// Public helper for shapefile hole-to-shell assignment using ONLY L-05 exact predicates.
pub(crate) fn point_strictly_in_ring_f64(p: [f64; 2], ring: &Ring) -> bool {
    if !p[0].is_finite() || !p[1].is_finite() || ring.0.len() < 4 {
        return false;
    }
    let Some(verts) = logical_ring_f64(ring) else {
        return false;
    };
    point_in_ring([OrdF64::from_finite(p[0]), OrdF64::from_finite(p[1])], &verts)
        == PointLoc::Inside
}

fn logical_ring_f64(ring: &Ring) -> Option<Vec<[OrdF64; 2]>> {
    if ring.0.len() < 4 {
        return None;
    }
    let mut raw = Vec::with_capacity(ring.0.len());
    for &[x, y] in &ring.0 {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        raw.push([OrdF64::from_finite(x), OrdF64::from_finite(y)]);
    }
    if raw.first() != raw.last() {
        return None;
    }
    Some(collapse_consecutive_dups(&raw))
}

/// Collapse consecutive duplicate vertices on a closed ring (leaving caller input untouched!).
fn collapse_consecutive_dups<T: Copy + PartialEq>(closed: &[[T; 2]]) -> Vec<[T; 2]> {
    let mut out: Vec<[T; 2]> = Vec::with_capacity(closed.len());
    for &p in &closed[..closed.len() - 1] {
        if out.last() != Some(&p) {
            out.push(p);
        }
    }
    while out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// Validate a single simple closed ring and return its logical cyclic vertices (`verts.len() >= 3`).
fn validate_single_ring<T: ExactCoord>(
    closed: &[[T; 2]],
    at: &FeatureRef,
    part_idx: usize,
    ring_idx: usize,
) -> Result<Vec<[T; 2]>, Refusal> {
    if closed.len() < 4 {
        return Err(invalid_131(at, part_idx, ring_idx, 0, 0, "too_few_positions"));
    }
    if closed.first() != closed.last() {
        return Err(invalid_131(
            at,
            part_idx,
            ring_idx,
            0,
            closed.len() - 1,
            "unclosed_ring",
        ));
    }
    let verts = collapse_consecutive_dups(closed);
    let n = verts.len();
    if n < 3 {
        return Err(invalid_131(at, part_idx, ring_idx, 0, 0, "too_few_positions"));
    }

    // Check spikes / backtracking adjacent edges BEFORE zero-area so spike errors report `spike`.
    for i in 0..n {
        let prev = verts[(i + n - 1) % n];
        let curr = verts[i];
        let next = verts[(i + 1) % n];
        if T::orient(prev, curr, next) == Sign::Zero && T::dot_sign(prev, curr, next) == Sign::Positive
        {
            return Err(invalid_131(
                at,
                part_idx,
                ring_idx,
                (i + n - 1) % n,
                i,
                "spike",
            ));
        }
    }

    // Check repeated vertex (figure-8 self-touching ring).
    for i in 0..n {
        for j in (i + 1)..n {
            if verts[i] == verts[j] {
                return Err(invalid_131(
                    at,
                    part_idx,
                    ring_idx,
                    i,
                    j,
                    "self_touching_ring",
                ));
            }
        }
    }

    // Check all non-adjacent edge pairs for self-intersection or self-touching.
    for i in 0..n {
        let a = verts[i];
        let b = verts[(i + 1) % n];
        for j in (i + 2)..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            let c = verts[j];
            let d = verts[(j + 1) % n];
            match segment_relation(a, b, c, d) {
                SegRel::Disjoint => {}
                SegRel::ProperCross => {
                    return Err(invalid_131(at, part_idx, ring_idx, i, j, "self_intersection"));
                }
                SegRel::CollinearOverlap => {
                    return Err(invalid_131(at, part_idx, ring_idx, i, j, "spike"));
                }
                SegRel::TouchAtPoint(_) => {
                    return Err(invalid_131(
                        at,
                        part_idx,
                        ring_idx,
                        i,
                        j,
                        "self_touching_ring",
                    ));
                }
            }
        }
    }

    // Exact signed-area check: zero-area ring refuses 131.
    if T::area_sign(&verts) == Sign::Zero {
        return Err(invalid_131(at, part_idx, ring_idx, 0, 0, "zero_area_ring"));
    }

    Ok(verts)
}

#[derive(Clone, Debug)]
struct ValidPolygon<T> {
    exterior: Vec<[T; 2]>,
    holes: Vec<Vec<[T; 2]>>,
}

/// Collect distinct touch points between two simple rings; returns `Err` on any crossing or
/// positive-length collinear overlap.
fn ring_pair_touches<T: ExactCoord>(
    r1: &[[T; 2]],
    r2: &[[T; 2]],
) -> Result<Vec<[T; 2]>, (usize, usize, &'static str)> {
    let n1 = r1.len();
    let n2 = r2.len();
    let mut touches: Vec<[T; 2]> = Vec::new();
    for i in 0..n1 {
        let a = r1[i];
        let b = r1[(i + 1) % n1];
        for j in 0..n2 {
            let c = r2[j];
            let d = r2[(j + 1) % n2];
            match segment_relation(a, b, c, d) {
                SegRel::Disjoint => {}
                SegRel::ProperCross => return Err((i, j, "crossing")),
                SegRel::CollinearOverlap => return Err((i, j, "edge_overlap")),
                SegRel::TouchAtPoint(pt) => {
                    // Reject crossing that happens at a shared vertex (e.g. X-crossing through a vertex)?
                    // Note: two rings touching at a vertex without crossing interiors is caught below
                    // by checking whether non-touching vertices lie inside the other ring.
                    if !touches.contains(&pt) {
                        touches.push(pt);
                    }
                }
            }
        }
    }
    Ok(touches)
}

/// Verify no edge of `inner` crosses into the exterior of `outer` at a single vertex touch:
/// every non-touch vertex of `inner` (and when all vertices touch, edge midpoints aren't possible
/// because `touches.len() <= 1` and `inner.len() >= 3`!) must satisfy `expected_loc` in `outer`.
fn check_non_touch_vertices<T: ExactCoord>(
    ring: &[[T; 2]],
    other: &[[T; 2]],
    touches: &[[T; 2]],
    must_be: PointLoc,
) -> Option<usize> {
    for (idx, &v) in ring.iter().enumerate() {
        if touches.contains(&v) {
            continue;
        }
        if point_in_ring(v, other) != must_be {
            return Some(idx);
        }
    }
    None
}

/// Detect any cycle in the bipartite `(ring_nodes, touch_point_nodes)` graph (OGC SF 1.2.1
/// connected-interior criterion).
fn has_touch_cycle<T: ExactCoord>(num_rings: usize, edges: &[(usize, usize, [T; 2])]) -> bool {
    if edges.is_empty() {
        return false;
    }
    let mut unique_pts: Vec<[T; 2]> = Vec::new();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); num_rings];
    let add_edge = |u: usize, v: usize, adj: &mut Vec<Vec<usize>>| {
        if !adj[u].contains(&v) {
            adj[u].push(v);
            adj[v].push(u);
        }
    };
    for &(r1, r2, pt) in edges {
        let pt_idx = if let Some(pos) = unique_pts.iter().position(|&p| p == pt) {
            num_rings + pos
        } else {
            let idx = num_rings + unique_pts.len();
            unique_pts.push(pt);
            adj.push(Vec::new());
            idx
        };
        add_edge(r1, pt_idx, &mut adj);
        add_edge(r2, pt_idx, &mut adj);
    }

    let total = adj.len();
    let mut visited = vec![false; total];
    for start in 0..total {
        if visited[start] {
            continue;
        }
        // Iterative DFS tracking (node, parent).
        let mut stack = vec![(start, usize::MAX)];
        visited[start] = true;
        while let Some((u, parent)) = stack.pop() {
            for &w in &adj[u] {
                if !visited[w] {
                    visited[w] = true;
                    stack.push((w, u));
                } else if w != parent {
                    return true;
                }
            }
        }
    }
    false
}

fn validate_polygon_generic<T: ExactCoord>(
    ext_closed: &[[T; 2]],
    holes_closed: &[&[[T; 2]]],
    at: &FeatureRef,
    part_idx: usize,
) -> Result<ValidPolygon<T>, Refusal> {
    let exterior = validate_single_ring(ext_closed, at, part_idx, 0)?;
    let mut holes = Vec::with_capacity(holes_closed.len());
    for (h_idx, h_closed) in holes_closed.iter().enumerate() {
        holes.push(validate_single_ring(h_closed, at, part_idx, h_idx + 1)?);
    }

    let mut touch_edges: Vec<(usize, usize, [T; 2])> = Vec::new();

    // Check every hole against the exterior shell.
    for (h_idx, hole) in holes.iter().enumerate() {
        let ring_id = h_idx + 1;
        let touches = match ring_pair_touches(hole, &exterior) {
            Ok(t) => t,
            Err((e1, e2, "edge_overlap")) => {
                return Err(invalid_131(at, part_idx, ring_id, e1, e2, "hole_crossing_shell"));
            }
            Err((e1, e2, _)) => {
                return Err(invalid_131(at, part_idx, ring_id, e1, e2, "hole_crossing_shell"));
            }
        };
        if touches.len() > 1 {
            return Err(invalid_131(at, part_idx, ring_id, 0, 0, "disconnected_interior"));
        }
        // Every non-touching vertex of the hole must be strictly inside the exterior shell.
        if let Some(v_idx) = check_non_touch_vertices(hole, &exterior, &touches, PointLoc::Inside) {
            // Distinguish crossing vs completely outside.
            let any_inside = hole
                .iter()
                .any(|&v| !touches.contains(&v) && point_in_ring(v, &exterior) == PointLoc::Inside);
            let reason = if any_inside {
                "hole_crossing_shell"
            } else {
                "hole_outside_shell"
            };
            return Err(invalid_131(at, part_idx, ring_id, v_idx, 0, reason));
        }
        // No exterior vertex may lie strictly inside the hole.
        if let Some(v_idx) = check_non_touch_vertices(&exterior, hole, &touches, PointLoc::Outside)
        {
            return Err(invalid_131(at, part_idx, ring_id, 0, v_idx, "hole_crossing_shell"));
        }
        for &pt in &touches {
            touch_edges.push((0, ring_id, pt));
        }
    }

    // Check every pair of holes (disjoint interiors, at most 1 shared touch point).
    for a in 0..holes.len() {
        for b in (a + 1)..holes.len() {
            let touches = match ring_pair_touches(&holes[a], &holes[b]) {
                Ok(t) => t,
                Err((e1, e2, _)) => {
                    return Err(invalid_131(at, part_idx, a + 1, e1, e2, "overlapping_holes"));
                }
            };
            if touches.len() > 1 {
                return Err(invalid_131(at, part_idx, a + 1, 0, 0, "disconnected_interior"));
            }
            if let Some(v_idx) =
                check_non_touch_vertices(&holes[a], &holes[b], &touches, PointLoc::Outside)
            {
                return Err(invalid_131(at, part_idx, a + 1, v_idx, 0, "overlapping_holes"));
            }
            if let Some(v_idx) =
                check_non_touch_vertices(&holes[b], &holes[a], &touches, PointLoc::Outside)
            {
                return Err(invalid_131(at, part_idx, b + 1, v_idx, 0, "overlapping_holes"));
            }
            for &pt in &touches {
                touch_edges.push((a + 1, b + 1, pt));
            }
        }
    }

    // Connected interior check over the full shell + holes touch graph.
    if has_touch_cycle(1 + holes.len(), &touch_edges) {
        return Err(invalid_131(at, part_idx, 0, 0, 0, "disconnected_interior"));
    }

    Ok(ValidPolygon { exterior, holes })
}

fn point_in_valid_polygon<T: ExactCoord>(p: [T; 2], poly: &ValidPolygon<T>) -> PointLoc {
    match point_in_ring(p, &poly.exterior) {
        PointLoc::Outside => PointLoc::Outside,
        PointLoc::OnBoundary => PointLoc::OnBoundary,
        PointLoc::Inside => {
            for h in &poly.holes {
                match point_in_ring(p, h) {
                    PointLoc::Inside => return PointLoc::Outside,
                    PointLoc::OnBoundary => return PointLoc::OnBoundary,
                    PointLoc::Outside => {}
                }
            }
            PointLoc::Inside
        }
    }
}

fn segment_enters_ring_interior<T: ExactCoord>(
    u: [T; 2],
    v: [T; 2],
    ring: &[[T; 2]],
    ring_is_ccw: bool,
) -> bool {
    let n = ring.len();
    let orient_ccw = |a: [T; 2], b: [T; 2], c: [T; 2]| -> Sign {
        let s = T::orient(a, b, c);
        if ring_is_ccw {
            s
        } else {
            match s {
                Sign::Positive => Sign::Negative,
                Sign::Negative => Sign::Positive,
                Sign::Zero => Sign::Zero,
            }
        }
    };
    for i in 0..n {
        let prev = ring[(i + n - 1) % n];
        let curr = ring[i];
        let next = ring[(i + 1) % n];
        if u == curr {
            let (p, q) = if ring_is_ccw { (prev, next) } else { (next, prev) };
            let turn = T::orient(p, curr, q);
            let left_in = T::orient(p, curr, v) == Sign::Positive;
            let left_out = T::orient(curr, q, v) == Sign::Positive;
            return match turn {
                Sign::Positive => left_in && left_out,
                Sign::Negative => left_in || left_out,
                Sign::Zero => T::orient(p, q, v) == Sign::Positive,
            };
        }
        if on_segment_open(u, curr, next) {
            return orient_ccw(curr, next, v) == Sign::Positive;
        }
    }
    false
}

fn validate_multipolygon_parts<T: ExactCoord>(
    parts: &[ValidPolygon<T>],
    at: &FeatureRef,
) -> Result<(), Refusal> {
    for a in 0..parts.len() {
        let a_ccw = T::area_sign(&parts[a].exterior) == Sign::Positive;
        for b in (a + 1)..parts.len() {
            let b_ccw = T::area_sign(&parts[b].exterior) == Sign::Positive;
            // Check exterior-vs-exterior and exterior-vs-hole edges for crossing or 1D edge touch.
            let check_pair = |r1: &[[T; 2]], r2: &[[T; 2]], p_id: usize| -> Result<Vec<[T; 2]>, Refusal> {
                match ring_pair_touches(r1, r2) {
                    Ok(t) => Ok(t),
                    Err((e1, e2, "edge_overlap")) => {
                        Err(invalid_131(at, p_id, 0, e1, e2, "parts_touch_along_edge"))
                    }
                    Err((e1, e2, _)) => {
                        Err(invalid_131(at, p_id, 0, e1, e2, "overlapping_parts"))
                    }
                }
            };
            let touches_ab = check_pair(&parts[a].exterior, &parts[b].exterior, a)?;
            for h in &parts[b].holes {
                let _ = check_pair(&parts[a].exterior, h, a)?;
            }
            for h in &parts[a].holes {
                let _ = check_pair(&parts[b].exterior, h, b)?;
            }

            // Check that no exterior vertex of part `a` sits strictly inside part `b` (or vice versa),
            // and catch inscribed polygons where every vertex lies on the other's boundary.
            let mut all_a_on_b = true;
            for (v_idx, &v) in parts[a].exterior.iter().enumerate() {
                if !touches_ab.contains(&v) {
                    all_a_on_b = false;
                    if point_in_valid_polygon(v, &parts[b]) == PointLoc::Inside {
                        return Err(invalid_131(at, a, 0, v_idx, 0, "overlapping_parts"));
                    }
                }
            }
            if all_a_on_b {
                return Err(invalid_131(at, a, 0, 0, 0, "overlapping_parts"));
            }
            let mut all_b_on_a = true;
            for (v_idx, &v) in parts[b].exterior.iter().enumerate() {
                if !touches_ab.contains(&v) {
                    all_b_on_a = false;
                    if point_in_valid_polygon(v, &parts[a]) == PointLoc::Inside {
                        return Err(invalid_131(at, b, 0, v_idx, 0, "overlapping_parts"));
                    }
                }
            }
            if all_b_on_a {
                return Err(invalid_131(at, b, 0, 0, 0, "overlapping_parts"));
            }
            // Catch a chord connecting two boundary touch points that cuts through the other
            // part's interior (exact boundary-cone orientation test, zero midpoints/floats).
            if touches_ab.len() >= 2 {
                let na = parts[a].exterior.len();
                for i in 0..na {
                    let u = parts[a].exterior[i];
                    let v = parts[a].exterior[(i + 1) % na];
                    if touches_ab.contains(&u)
                        && touches_ab.contains(&v)
                        && segment_enters_ring_interior(u, v, &parts[b].exterior, b_ccw)
                    {
                        return Err(invalid_131(at, a, 0, i, 0, "overlapping_parts"));
                    }
                }
                let nb = parts[b].exterior.len();
                for i in 0..nb {
                    let u = parts[b].exterior[i];
                    let v = parts[b].exterior[(i + 1) % nb];
                    if touches_ab.contains(&u)
                        && touches_ab.contains(&v)
                        && segment_enters_ring_interior(u, v, &parts[a].exterior, a_ccw)
                    {
                        return Err(invalid_131(at, b, 0, i, 0, "overlapping_parts"));
                    }
                }
            }
        }
    }
    Ok(())
}

fn ring_to_ord(ring: &Ring, at: &FeatureRef, part: usize, ring_idx: usize) -> Result<Vec<[OrdF64; 2]>, Refusal> {
    let mut out = Vec::with_capacity(ring.0.len());
    for (idx, &[x, y]) in ring.0.iter().enumerate() {
        if !x.is_finite() || !y.is_finite() {
            return Err(invalid_131(at, part, ring_idx, idx, 0, "nonfinite_coord"));
        }
        out.push([OrdF64::from_finite(x), OrdF64::from_finite(y)]);
    }
    Ok(out)
}

fn validate_polygon_f64(
    poly: &Polygon,
    at: &FeatureRef,
    part_idx: usize,
) -> Result<ValidPolygon<OrdF64>, Refusal> {
    let ext = ring_to_ord(&poly.exterior, at, part_idx, 0)?;
    let mut hole_vecs = Vec::with_capacity(poly.holes.len());
    for (h_idx, h) in poly.holes.iter().enumerate() {
        hole_vecs.push(ring_to_ord(h, at, part_idx, h_idx + 1)?);
    }
    let hole_refs: Vec<&[[OrdF64; 2]]> = hole_vecs.iter().map(Vec::as_slice).collect();
    validate_polygon_generic(&ext, &hole_refs, at, part_idx)
}

fn check_mm_bounds(ring: &RingMm, at: &FeatureRef, part: usize, ring_idx: usize) -> Result<(), Refusal> {
    for (idx, &[x, y]) in ring.0.iter().enumerate() {
        if x.saturating_abs() > MAX_MM_ABS || y.saturating_abs() > MAX_MM_ABS {
            return Err(invalid_131(at, part, ring_idx, idx, 0, "mm_bound_exceeded"));
        }
    }
    Ok(())
}

fn validate_polygon_mm(
    poly: &PolygonMm,
    at: &FeatureRef,
    part_idx: usize,
) -> Result<ValidPolygon<i64>, Refusal> {
    check_mm_bounds(&poly.exterior, at, part_idx, 0)?;
    for (h_idx, h) in poly.holes.iter().enumerate() {
        check_mm_bounds(h, at, part_idx, h_idx + 1)?;
    }
    let hole_refs: Vec<&[[i64; 2]]> = poly.holes.iter().map(|r| r.0.as_slice()).collect();
    validate_polygon_generic(&poly.exterior.0, &hole_refs, at, part_idx)
}

/// Validate [`Geometry`] under OGC Simple Features 1.2.1 using ONLY L-05 exact predicates
/// (`BD-135` Scope §9, `B3D-WP-04-66`). Never repairs or modifies input; refuses `FFOREST-REF-131`
/// (exit 3) on any invalid geometry.
pub fn validate(g: &Geometry, at: &FeatureRef) -> Result<(), Refusal> {
    match g {
        Geometry::Empty => {
            if at.polygon_layer {
                Err(invalid_131(at, 0, 0, 0, 0, "empty_in_polygon_layer"))
            } else {
                Ok(())
            }
        }
        Geometry::Point([x, y]) => {
            if !x.is_finite() || !y.is_finite() {
                Err(invalid_131(at, 0, 0, 0, 0, "nonfinite_coord"))
            } else {
                Ok(())
            }
        }
        Geometry::MultiPoint(pts) => {
            for (i, &[x, y]) in pts.iter().enumerate() {
                if !x.is_finite() || !y.is_finite() {
                    return Err(invalid_131(at, i, 0, 0, 0, "nonfinite_coord"));
                }
            }
            Ok(())
        }
        Geometry::LineString(pts) => {
            for (i, &[x, y]) in pts.iter().enumerate() {
                if !x.is_finite() || !y.is_finite() {
                    return Err(invalid_131(at, 0, 0, i, 0, "nonfinite_coord"));
                }
            }
            Ok(())
        }
        Geometry::MultiLineString(lines) => {
            for (p, ls) in lines.iter().enumerate() {
                for (i, &[x, y]) in ls.iter().enumerate() {
                    if !x.is_finite() || !y.is_finite() {
                        return Err(invalid_131(at, p, 0, i, 0, "nonfinite_coord"));
                    }
                }
            }
            Ok(())
        }
        Geometry::Polygon(poly) => {
            let _ = validate_polygon_f64(poly, at, 0)?;
            Ok(())
        }
        Geometry::MultiPolygon(polys) => {
            if polys.is_empty() {
                return if at.polygon_layer {
                    Err(invalid_131(at, 0, 0, 0, 0, "empty_in_polygon_layer"))
                } else {
                    Ok(())
                };
            }
            let mut validated = Vec::with_capacity(polys.len());
            for (p_idx, poly) in polys.iter().enumerate() {
                validated.push(validate_polygon_f64(poly, at, p_idx)?);
            }
            validate_multipolygon_parts(&validated, at)
        }
    }
}

/// Validate projected, 1-mm-quantized [`GeometryMm`] rings using exact `i128` cross products
/// (`BD-135` Scope §10, `B3D-WP-04-66`). Called by stage 5 before overlay to catch slivers that
/// collapsed or self-intersected during millimetre quantization.
pub fn validate_quantized(g: &GeometryMm, at: &FeatureRef) -> Result<(), Refusal> {
    match g {
        GeometryMm::Empty => {
            if at.polygon_layer {
                Err(invalid_131(at, 0, 0, 0, 0, "empty_in_polygon_layer"))
            } else {
                Ok(())
            }
        }
        GeometryMm::Point([x, y]) => {
            if x.saturating_abs() > MAX_MM_ABS || y.saturating_abs() > MAX_MM_ABS {
                Err(invalid_131(at, 0, 0, 0, 0, "mm_bound_exceeded"))
            } else {
                Ok(())
            }
        }
        GeometryMm::MultiPoint(pts) => {
            for (i, &[x, y]) in pts.iter().enumerate() {
                if x.saturating_abs() > MAX_MM_ABS || y.saturating_abs() > MAX_MM_ABS {
                    return Err(invalid_131(at, i, 0, 0, 0, "mm_bound_exceeded"));
                }
            }
            Ok(())
        }
        GeometryMm::LineString(pts) => {
            for (i, &[x, y]) in pts.iter().enumerate() {
                if x.saturating_abs() > MAX_MM_ABS || y.saturating_abs() > MAX_MM_ABS {
                    return Err(invalid_131(at, 0, 0, i, 0, "mm_bound_exceeded"));
                }
            }
            Ok(())
        }
        GeometryMm::MultiLineString(lines) => {
            for (p, ls) in lines.iter().enumerate() {
                for (i, &[x, y]) in ls.iter().enumerate() {
                    if x.saturating_abs() > MAX_MM_ABS || y.saturating_abs() > MAX_MM_ABS {
                        return Err(invalid_131(at, p, 0, i, 0, "mm_bound_exceeded"));
                    }
                }
            }
            Ok(())
        }
        GeometryMm::Polygon(poly) => {
            let _ = validate_polygon_mm(poly, at, 0)?;
            Ok(())
        }
        GeometryMm::MultiPolygon(polys) => {
            if polys.is_empty() {
                return if at.polygon_layer {
                    Err(invalid_131(at, 0, 0, 0, 0, "empty_in_polygon_layer"))
                } else {
                    Ok(())
                };
            }
            let mut validated = Vec::with_capacity(polys.len());
            for (p_idx, poly) in polys.iter().enumerate() {
                validated.push(validate_polygon_mm(poly, at, p_idx)?);
            }
            validate_multipolygon_parts(&validated, at)
        }
    }
}
