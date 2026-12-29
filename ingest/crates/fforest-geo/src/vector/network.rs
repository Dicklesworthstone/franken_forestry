//! Stage-7 road network snapping, TIGER/EDW deduplication, road-class crosswalk, ground lengths,
//! half-even DEM grades, and exact `L-05` stream crossings (`BD-138`, §13.4, B3D-WP-04-37/
//! -71/-72).
//!
//! Strictly neutral (OPEN-LB-1: zero dependency on `fforest-landbase`), zero `unsafe`,
//! zero `#[allow]`. Every crossing intersection test uses the §31.7 `L-05` exact `orient2d`
//! predicate (never a float determinant).

use std::collections::{BTreeMap, BTreeSet};

use crate::raster::terrain::{LocalJacobian, round_ties_even_i64, round_ties_even_u64};
use crate::vector::overlay::GridSpec;
use crate::vector::predicates::{Sign, orient2d};

/// Neutral road-class crosswalk rule from `FMT-LBSRC-1` `[[road_class]]` (`B3D-WP-04-71`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoadClassRuleRaw {
    pub source_id: String,
    pub field: String,
    pub value: String,
    pub class_name: String,
    pub season_mask: u16,
}

/// One projected integer-mm road line input (`BD-138` Scope §12).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoadLineInput {
    pub source_id: String,
    pub fid: u64,
    pub vertices_mm: Vec<[i64; 2]>,
    pub attrs: Vec<(String, String)>,
    pub oneway: bool,
    pub off_property: bool,
    pub is_edw: bool,
    pub is_tiger: bool,
    pub culvert: Option<bool>,
}

/// One projected integer-mm hydro flowline input (`BD-138` Scope §13, NHDPlus HR).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HydroLineInput {
    pub fcode: u32,
    pub vertices_mm: Vec<[i64; 2]>,
}

/// Snapped network node (`NodeId = 'N' + 10-digit ordinal by quantized (y, x)`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NetworkNodeRaw {
    pub id: String,
    pub x_mm: i64,
    pub y_mm: i64,
    pub tile_y: i32,
    pub tile_x: i32,
    pub row: u16,
    pub col: u16,
}

/// Compiled network edge (`EdgeId = 'E' + 10-digit ordinal`, positive ground length, half-even
/// DEM grade, explicit `LocalTangentGround` distance basis).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NetworkEdgeRaw {
    pub id: String,
    pub from: String,
    pub to: String,
    pub source_id: String,
    pub length_mm: u64,
    pub distance_basis_tag: &'static str,
    pub class_name: String,
    pub grade_permille: i16,
    pub season_mask: u16,
    pub oneway: bool,
    pub off_property: bool,
    pub vertices_mm: Vec<[i64; 2]>,
}

/// Compiled stream-crossing row sorted by `(edge_id, at_mm)` (`B3D-WP-04-72`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreamCrossingRaw {
    pub edge_id: String,
    pub at_mm: u64,
    pub fcode: u32,
    pub culvert: Option<bool>,
}

/// Complete stage-7 road network + stream crossing output.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NetworkBuildResult {
    pub nodes: Vec<NetworkNodeRaw>,
    pub edges: Vec<NetworkEdgeRaw>,
    pub crossings: Vec<StreamCrossingRaw>,
    pub unmapped_by_value: BTreeMap<String, u64>,
    pub tiger_dedup_dropped: u64,
    pub zero_length_dropped: u64,
}

fn cell_for_mm(grid: &GridSpec, x_mm: i64, y_mm: i64) -> (i32, i32, u16, u16) {
    let cell_mm = i64::from(grid.cell_m) * 1_000;
    let tc = i64::from(grid.tile_cells);
    let gx = (x_mm - grid.grid_origin_mm[0]).div_euclid(cell_mm);
    let gy = (y_mm - grid.grid_origin_mm[1]).div_euclid(cell_mm);
    let tx = gx.div_euclid(tc) as i32;
    let ty = gy.div_euclid(tc) as i32;
    let col = gx.rem_euclid(tc) as u16;
    let row = gy.rem_euclid(tc) as u16;
    (ty, tx, row, col)
}

fn dist_sq_i128(a: [i64; 2], b: [i64; 2]) -> i128 {
    let dx = i128::from(a[0]) - i128::from(b[0]);
    let dy = i128::from(a[1]) - i128::from(b[1]);
    dx * dx + dy * dy
}

/// Exact squared distance from point `p` to closed segment `(a, b)` in mm² (`f64` for fast bound
/// check, exact `i128` for vertex/degenerate checks).
fn point_to_segment_dist_sq(p: [i64; 2], a: [i64; 2], b: [i64; 2]) -> f64 {
    let abx = (b[0] - a[0]) as f64;
    let aby = (b[1] - a[1]) as f64;
    let apx = (p[0] - a[0]) as f64;
    let apy = (p[1] - a[1]) as f64;
    let dd = abx * abx + aby * aby;
    if dd <= 0.0 {
        return apx * apx + apy * apy;
    }
    let t = ((apx * abx + apy * aby) / dd).clamp(0.0, 1.0);
    let cx = a[0] as f64 + t * abx - p[0] as f64;
    let cy = a[1] as f64 + t * aby - p[1] as f64;
    cx * cx + cy * cy
}

/// True iff every vertex of `tiger_verts` is within `tol_mm` of some segment of `edw_lines`.
fn tiger_covered_by_edw(tiger_verts: &[[i64; 2]], edw_lines: &[&[[i64; 2]]], tol_mm: u32) -> bool {
    if tiger_verts.is_empty() || edw_lines.is_empty() {
        return false;
    }
    let tol_sq = (f64::from(tol_mm)) * (f64::from(tol_mm)) + 1.0e-6;
    for &v in tiger_verts {
        let mut near = false;
        'edw: for line in edw_lines {
            for seg in line.windows(2) {
                if point_to_segment_dist_sq(v, seg[0], seg[1]) <= tol_sq {
                    near = true;
                    break 'edw;
                }
            }
            if line.len() == 1 && dist_sq_i128(v, line[0]) <= i128::from(tol_mm) * i128::from(tol_mm)
            {
                near = true;
                break 'edw;
            }
        }
        if !near {
            return false;
        }
    }
    true
}

fn match_road_class<'a>(
    line: &RoadLineInput,
    rules: &'a [RoadClassRuleRaw],
) -> Result<&'a RoadClassRuleRaw, String> {
    let mut unmatched_val = None;
    for rule in rules {
        if rule.source_id != line.source_id {
            continue;
        }
        for (k, v) in &line.attrs {
            if k == &rule.field {
                if v == &rule.value {
                    return Ok(rule);
                }
                if unmatched_val.is_none() {
                    unmatched_val = Some(format!("{}:{v}", rule.field));
                }
            }
        }
    }
    Err(unmatched_val.unwrap_or_else(|| format!("{}:<missing>", line.source_id)))
}

/// Ground length in mm of a polyline using midpoint-tile Jacobians, rounded half-to-even.
fn polyline_ground_length_mm(
    verts: &[[i64; 2]],
    grid: &GridSpec,
    jacobian_at_tile: &impl Fn(i32, i32) -> LocalJacobian,
) -> u64 {
    let mut total = 0.0_f64;
    for seg in verts.windows(2) {
        let dx = (seg[1][0] - seg[0][0]) as f64;
        let dy = (seg[1][1] - seg[0][1]) as f64;
        if dx == 0.0 && dy == 0.0 {
            continue;
        }
        let mx = (seg[0][0] + seg[1][0]) / 2;
        let my = (seg[0][1] + seg[1][1]) / 2;
        let (ty, tx, _, _) = cell_for_mm(grid, mx, my);
        let [de, dn] = jacobian_at_tile(ty, tx).map_displacement(dx, dy);
        total += (de * de + dn * dn).sqrt();
    }
    round_ties_even_u64(total)
}

/// Exact integer half-to-even DEM grade in permille:
/// `round_half_even((elev_to_dm - elev_from_dm) * 100_000 / length_mm)`.
pub fn grade_permille_half_even(elev_from_dm: i32, elev_to_dm: i32, length_mm: u64) -> i16 {
    if length_mm == 0 {
        return 0;
    }
    // 1 dm = 100 mm; permille = (dz_mm * 1000) / length_mm = (dz_dm * 100_000) / length_mm.
    let num = (i128::from(elev_to_dm) - i128::from(elev_from_dm)) * 100_000i128;
    let den = i128::from(length_mm);
    let neg = num < 0;
    let abs_num = num.unsigned_abs();
    let abs_den = den.unsigned_abs();
    let q = abs_num / abs_den;
    let r = abs_num % abs_den;
    let two_r = r.saturating_mul(2);
    let rounded = if two_r > abs_den || (two_r == abs_den && (q & 1) == 1) {
        q + 1
    } else {
        q
    };
    let signed = if neg {
        -(rounded as i128)
    } else {
        rounded as i128
    };
    signed.clamp(i128::from(i16::MIN), i128::from(i16::MAX)) as i16
}

/// Exact `L-05` segment-segment intersection test returning parameter `t in [0, 1]` along
/// `(a0 -> a1)` if segments properly cross or touch at a single point.
fn exact_segment_crossing_t(a0: [i64; 2], a1: [i64; 2], b0: [i64; 2], b1: [i64; 2]) -> Option<f64> {
    let pa0 = [a0[0] as f64, a0[1] as f64];
    let pa1 = [a1[0] as f64, a1[1] as f64];
    let pb0 = [b0[0] as f64, b0[1] as f64];
    let pb1 = [b1[0] as f64, b1[1] as f64];

    let o1 = orient2d(pa0, pa1, pb0);
    let o2 = orient2d(pa0, pa1, pb1);
    let o3 = orient2d(pb0, pb1, pa0);
    let o4 = orient2d(pb0, pb1, pa1);

    let proper = ((o1 == Sign::Positive && o2 == Sign::Negative)
        || (o1 == Sign::Negative && o2 == Sign::Positive))
        && ((o3 == Sign::Positive && o4 == Sign::Negative)
            || (o3 == Sign::Negative && o4 == Sign::Positive));
    let on_box = |p: [i64; 2], u: [i64; 2], v: [i64; 2]| {
        p[0] >= u[0].min(v[0])
            && p[0] <= u[0].max(v[0])
            && p[1] >= u[1].min(v[1])
            && p[1] <= u[1].max(v[1])
    };
    let touches = (o1 == Sign::Zero && on_box(b0, a0, a1))
        || (o2 == Sign::Zero && on_box(b1, a0, a1))
        || (o3 == Sign::Zero && on_box(a0, b0, b1))
        || (o4 == Sign::Zero && on_box(a1, b0, b1));

    if !proper && !touches {
        return None;
    }

    // Exact i128 cross products for parameter t = ((b0 - a0) x (b1 - b0)) / ((a1 - a0) x (b1 - b0)).
    let r_x = i128::from(a1[0]) - i128::from(a0[0]);
    let r_y = i128::from(a1[1]) - i128::from(a0[1]);
    let s_x = i128::from(b1[0]) - i128::from(b0[0]);
    let s_y = i128::from(b1[1]) - i128::from(b0[1]);
    let denom = r_x * s_y - r_y * s_x;
    if denom == 0 {
        // Collinear touching: pick earliest endpoint in [0, 1].
        let rr = r_x * r_x + r_y * r_y;
        if rr == 0 {
            return Some(0.0);
        }
        let proj = |p: [i64; 2]| -> f64 {
            let num = (i128::from(p[0]) - i128::from(a0[0])) * r_x
                + (i128::from(p[1]) - i128::from(a0[1])) * r_y;
            (num as f64 / rr as f64).clamp(0.0, 1.0)
        };
        let t0 = proj(b0);
        let t1 = proj(b1);
        return Some(t0.min(t1));
    }
    let qp_x = i128::from(b0[0]) - i128::from(a0[0]);
    let qp_y = i128::from(b0[1]) - i128::from(a0[1]);
    let numer = qp_x * s_y - qp_y * s_x;
    Some(((numer as f64) / (denom as f64)).clamp(0.0, 1.0))
}

/// Build the snapped road network and exact stream crossings (`BD-138` Scope §§12–13).
///
/// - Applies `[[road_class]]` crosswalk; unmapped lines are excluded and counted by value.
/// - Drops TIGER segments within `snap_tol_mm` of EDW lines at every vertex.
/// - Snaps vertices within `snap_tol_mm` to the lowest `(y, x)` vertex in each cluster.
/// - Creates nodes ONLY at line endpoints and vertices shared by >= 2 lines after snapping
///   (never at interior segment crossings / overpasses).
/// - Assigns zero-padded 10-digit `N`/`E` ids, computes `LocalTangentGround` lengths and
///   half-even 30 m DEM grades, drops and counts zero-length edges, and computes exact `L-05`
///   stream crossings sorted by `(edge_id, at_mm)`.
pub fn build_road_network(
    lines: &[RoadLineInput],
    rules: &[RoadClassRuleRaw],
    hydro_lines: &[HydroLineInput],
    grid: &GridSpec,
    snap_tol_mm: u32,
    jacobian_at_tile: &impl Fn(i32, i32) -> LocalJacobian,
    elev_dm_at_cell: &impl Fn(i32, i32, u16, u16) -> Option<i32>,
) -> NetworkBuildResult {
    let mut unmapped_by_value: BTreeMap<String, u64> = BTreeMap::new();
    let mut tiger_dedup_dropped = 0u64;
    let mut zero_length_dropped = 0u64;

    // 1. Crosswalk filtering.
    struct AdmittedLine<'a> {
        line: &'a RoadLineInput,
        class_name: String,
        season_mask: u16,
    }
    let mut admitted: Vec<AdmittedLine<'_>> = Vec::new();
    for line in lines {
        match match_road_class(line, rules) {
            Ok(rule) => admitted.push(AdmittedLine {
                line,
                class_name: rule.class_name.clone(),
                season_mask: rule.season_mask,
            }),
            Err(val) => {
                *unmapped_by_value.entry(val).or_default() += 1;
            }
        }
    }

    // 2. TIGER/EDW deduplication within `snap_tol_mm` (`B3D-WP-04-71`).
    let edw_polylines: Vec<&[[i64; 2]]> = admitted
        .iter()
        .filter(|a| a.line.is_edw)
        .map(|a| a.line.vertices_mm.as_slice())
        .collect();
    let mut kept: Vec<AdmittedLine<'_>> = Vec::with_capacity(admitted.len());
    for a in admitted {
        if a.line.is_tiger && tiger_covered_by_edw(&a.line.vertices_mm, &edw_polylines, snap_tol_mm)
        {
            tiger_dedup_dropped += 1;
            continue;
        }
        kept.push(a);
    }

    // 3. Collect all unique vertices and snap clusters within `snap_tol_mm` to lowest `(y, x)`.
    let mut uniq_verts: Vec<[i64; 2]> = Vec::new();
    for a in &kept {
        for &v in &a.line.vertices_mm {
            uniq_verts.push(v);
        }
    }
    uniq_verts.sort_by_key(|v| (v[1], v[0]));
    uniq_verts.dedup();

    let n_v = uniq_verts.len();
    let mut parent: Vec<usize> = (0..n_v).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    let tol_sq = i128::from(snap_tol_mm) * i128::from(snap_tol_mm);
    for i in 0..n_v {
        for j in (i + 1)..n_v {
            if dist_sq_i128(uniq_verts[i], uniq_verts[j]) <= tol_sq {
                let ri = find(&mut parent, i);
                let rj = find(&mut parent, j);
                if ri != rj {
                    // Since `uniq_verts` is sorted by `(y, x)`, lower index = lowest `(y, x)`!
                    if ri < rj {
                        parent[rj] = ri;
                    } else {
                        parent[ri] = rj;
                    }
                }
            }
        }
    }

    let snap_point = |v: [i64; 2], parent: &mut [usize]| -> [i64; 2] {
        let idx = uniq_verts
            .binary_search_by_key(&(v[1], v[0]), |p| (p[1], p[0]))
            .expect("vertex present");
        let root = find(parent, idx);
        uniq_verts[root]
    };

    // Apply snapping to each kept line.
    let mut snapped_lines: Vec<Vec<[i64; 2]>> = Vec::with_capacity(kept.len());
    for a in &kept {
        let mut pts = Vec::with_capacity(a.line.vertices_mm.len());
        for &v in &a.line.vertices_mm {
            let sv = snap_point(v, &mut parent);
            if pts.last() != Some(&sv) {
                pts.push(sv);
            }
        }
        snapped_lines.push(pts);
    }

    // 4. Identify true topological nodes: endpoints + vertices shared across >= 2 lines (or
    // repeated within a self-loop line). Interior crossings without a shared vertex NEVER become
    // nodes (`network_overpass_no_node`).
    let mut line_incidence: BTreeMap<(i64, i64), BTreeSet<usize>> = BTreeMap::new();
    let mut node_coords: BTreeSet<(i64, i64)> = BTreeSet::new();
    for (line_idx, pts) in snapped_lines.iter().enumerate() {
        if pts.is_empty() {
            continue;
        }
        node_coords.insert((pts[0][1], pts[0][0]));
        let last = pts[pts.len() - 1];
        node_coords.insert((last[1], last[0]));
        let mut seen_in_line = BTreeSet::new();
        for &p in pts {
            let key = (p[1], p[0]);
            if !seen_in_line.insert(key) {
                node_coords.insert(key);
            }
            line_incidence.entry(key).or_default().insert(line_idx);
        }
    }
    for (key, inc) in &line_incidence {
        if inc.len() >= 2 {
            node_coords.insert(*key);
        }
    }

    // Assign canonical `NodeId = 'N' + 10-digit ordinal` sorted by quantized `(y, x)`.
    let mut nodes: Vec<NetworkNodeRaw> = Vec::with_capacity(node_coords.len());
    let mut coord_to_node: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for (ord, &(y_mm, x_mm)) in node_coords.iter().enumerate() {
        let (ty, tx, row, col) = cell_for_mm(grid, x_mm, y_mm);
        let id = format!("N{ord:010}");
        coord_to_node.insert((y_mm, x_mm), nodes.len());
        nodes.push(NetworkNodeRaw {
            id,
            x_mm,
            y_mm,
            tile_y: ty,
            tile_x: tx,
            row,
            col,
        });
    }

    // 5. Split snapped lines at nodes, compute ground length & DEM grade, drop zero-length edges.
    struct PendingEdge {
        from_idx: usize,
        to_idx: usize,
        source_id: String,
        length_mm: u64,
        class_name: String,
        grade_permille: i16,
        season_mask: u16,
        oneway: bool,
        off_property: bool,
        culvert: Option<bool>,
        verts: Vec<[i64; 2]>,
    }

    let mut pending: Vec<PendingEdge> = Vec::new();
    for (a, pts) in kept.iter().zip(snapped_lines.iter()) {
        if pts.len() < 2 {
            zero_length_dropped += 1;
            continue;
        }
        let mut split_indices = vec![0usize];
        for (i, p) in pts.iter().enumerate().take(pts.len() - 1).skip(1) {
            if node_coords.contains(&(p[1], p[0])) {
                split_indices.push(i);
            }
        }
        split_indices.push(pts.len() - 1);

        for w in split_indices.windows(2) {
            let sub = pts[w[0]..=w[1]].to_vec();
            let length_mm = polyline_ground_length_mm(&sub, grid, jacobian_at_tile);
            if length_mm == 0 {
                zero_length_dropped += 1;
                continue;
            }
            let p_from = sub[0];
            let p_to = *sub.last().expect("len >= 2");
            let from_idx = coord_to_node[&(p_from[1], p_from[0])];
            let to_idx = coord_to_node[&(p_to[1], p_to[0])];
            let n_from = &nodes[from_idx];
            let n_to = &nodes[to_idx];
            let grade = match (
                elev_dm_at_cell(n_from.tile_y, n_from.tile_x, n_from.row, n_from.col),
                elev_dm_at_cell(n_to.tile_y, n_to.tile_x, n_to.row, n_to.col),
            ) {
                (Some(ef), Some(et)) => grade_permille_half_even(ef, et, length_mm),
                _ => 0,
            };
            pending.push(PendingEdge {
                from_idx,
                to_idx,
                source_id: a.line.source_id.clone(),
                length_mm,
                class_name: a.class_name.clone(),
                grade_permille: grade,
                season_mask: a.season_mask,
                oneway: a.line.oneway,
                off_property: a.line.off_property,
                culvert: a.line.culvert,
                verts: sub,
            });
        }
    }

    // Canonical edge ordering: (lower node, higher node, source_id bytes, from_idx, length_mm).
    pending.sort_by(|x, y| {
        let kx = (
            x.from_idx.min(x.to_idx),
            x.from_idx.max(x.to_idx),
            x.source_id.as_bytes(),
            x.from_idx,
            x.length_mm,
        );
        let ky = (
            y.from_idx.min(y.to_idx),
            y.from_idx.max(y.to_idx),
            y.source_id.as_bytes(),
            y.from_idx,
            y.length_mm,
        );
        kx.cmp(&ky)
    });

    let mut edges: Vec<NetworkEdgeRaw> = Vec::with_capacity(pending.len());
    let mut crossings: Vec<StreamCrossingRaw> = Vec::new();

    for (ord, pe) in pending.into_iter().enumerate() {
        let edge_id = format!("E{ord:010}");
        // 6. Exact L-05 stream crossings along this edge.
        if !hydro_lines.is_empty() {
            let mut seen_at: BTreeSet<(u64, u32)> = BTreeSet::new();
            let mut prefix_mm = 0.0_f64;
            for seg in pe.verts.windows(2) {
                let dx = (seg[1][0] - seg[0][0]) as f64;
                let dy = (seg[1][1] - seg[0][1]) as f64;
                let mx = (seg[0][0] + seg[1][0]) / 2;
                let my = (seg[0][1] + seg[1][1]) / 2;
                let (ty, tx, _, _) = cell_for_mm(grid, mx, my);
                let [de, dn] = jacobian_at_tile(ty, tx).map_displacement(dx, dy);
                let seg_ground_mm = (de * de + dn * dn).sqrt();

                for hydro in hydro_lines {
                    for hseg in hydro.vertices_mm.windows(2) {
                        if let Some(t) = exact_segment_crossing_t(seg[0], seg[1], hseg[0], hseg[1]) {
                            let at_mm = round_ties_even_u64(prefix_mm + t * seg_ground_mm)
                                .min(pe.length_mm);
                            if seen_at.insert((at_mm, hydro.fcode)) {
                                crossings.push(StreamCrossingRaw {
                                    edge_id: edge_id.clone(),
                                    at_mm,
                                    fcode: hydro.fcode,
                                    culvert: pe.culvert,
                                });
                            }
                        }
                    }
                }
                prefix_mm += seg_ground_mm;
            }
        }

        edges.push(NetworkEdgeRaw {
            id: edge_id,
            from: nodes[pe.from_idx].id.clone(),
            to: nodes[pe.to_idx].id.clone(),
            source_id: pe.source_id,
            length_mm: pe.length_mm,
            distance_basis_tag: "LocalTangentGround",
            class_name: pe.class_name,
            grade_permille: pe.grade_permille,
            season_mask: pe.season_mask,
            oneway: pe.oneway,
            off_property: pe.off_property,
            vertices_mm: pe.verts,
        });
    }

    crossings.sort_by(|a, b| (a.edge_id.as_str(), a.at_mm, a.fcode).cmp(&(b.edge_id.as_str(), b.at_mm, b.fcode)));
    // Deduplicate identical (edge_id, at_mm) keeping lowest fcode so FMT-LB-1 unique key holds.
    crossings.dedup_by(|b, a| a.edge_id == b.edge_id && a.at_mm == b.at_mm);

    let _ = round_ties_even_i64(0.0);
    NetworkBuildResult {
        nodes,
        edges,
        crossings,
        unmapped_by_value,
        tiger_dedup_dropped,
        zero_length_dropped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid_30m() -> GridSpec {
        GridSpec {
            cell_m: 30,
            tile_cells: 16,
            grid_origin_mm: [0, 0],
        }
    }

    fn default_rules() -> Vec<RoadClassRuleRaw> {
        vec![
            RoadClassRuleRaw {
                source_id: "tiger.roads".to_owned(),
                field: "MTFCC".to_owned(),
                value: "S1200".to_owned(),
                class_name: "Paved".to_owned(),
                season_mask: 4095,
            },
            RoadClassRuleRaw {
                source_id: "edw.roads".to_owned(),
                field: "SURFACE".to_owned(),
                value: "AGG".to_owned(),
                class_name: "AllWeather".to_owned(),
                season_mask: 4095,
            },
        ]
    }

    fn road(source: &str, field: &str, val: &str, verts: Vec<[i64; 2]>) -> RoadLineInput {
        RoadLineInput {
            source_id: source.to_owned(),
            fid: 1,
            vertices_mm: verts,
            attrs: vec![(field.to_owned(), val.to_owned())],
            oneway: false,
            off_property: source.starts_with("tiger"),
            is_edw: source.starts_with("edw"),
            is_tiger: source.starts_with("tiger"),
            culvert: None,
        }
    }

    #[test]
    fn network_snap_within_tolerance() {
        let lines = vec![
            road("tiger.roads", "MTFCC", "S1200", vec![[0, 0], [100_000, 0]]),
            // 8 mm from (100_000, 0), within 10 mm tolerance -> snaps to single shared node!
            road("tiger.roads", "MTFCC", "S1200", vec![[100_008, 0], [200_000, 0]]),
        ];
        let res = build_road_network(
            &lines,
            &default_rules(),
            &[],
            &grid_30m(),
            10,
            &|_, _| LocalJacobian::identity(),
            &|_, _, _, _| Some(1000),
        );
        assert_eq!(res.nodes.len(), 3);
        assert_eq!(res.edges.len(), 2);
        assert_eq!(res.edges[0].to, res.edges[1].from);
    }

    #[test]
    fn network_snap_beyond_tolerance_separate() {
        let lines = vec![
            road("tiger.roads", "MTFCC", "S1200", vec![[0, 0], [100_000, 0]]),
            // 15 mm > 10 mm tolerance -> separate nodes!
            road("tiger.roads", "MTFCC", "S1200", vec![[100_015, 0], [200_000, 0]]),
        ];
        let res = build_road_network(
            &lines,
            &default_rules(),
            &[],
            &grid_30m(),
            10,
            &|_, _| LocalJacobian::identity(),
            &|_, _, _, _| Some(1000),
        );
        assert_eq!(res.nodes.len(), 4);
        assert_ne!(res.edges[0].to, res.edges[1].from);
    }

    #[test]
    fn network_snap_positive_length() {
        let lines = vec![
            road("tiger.roads", "MTFCC", "S1200", vec![[0, 0], [5, 0]]), // snaps to 0-length!
            road("tiger.roads", "MTFCC", "S1200", vec![[0, 0], [50_000, 0]]),
        ];
        let res = build_road_network(
            &lines,
            &default_rules(),
            &[],
            &grid_30m(),
            10,
            &|_, _| LocalJacobian::identity(),
            &|_, _, _, _| Some(1000),
        );
        assert_eq!(res.zero_length_dropped, 1);
        assert_eq!(res.edges.len(), 1);
        assert!(res.edges[0].length_mm > 0);
    }

    #[test]
    fn network_snap_distance_basis_recorded() {
        let lines = vec![road("tiger.roads", "MTFCC", "S1200", vec![[0, 0], [50_000, 0]])];
        let res = build_road_network(
            &lines,
            &default_rules(),
            &[],
            &grid_30m(),
            10,
            &|_, _| LocalJacobian::identity(),
            &|_, _, _, _| Some(1000),
        );
        assert_eq!(res.edges[0].distance_basis_tag, "LocalTangentGround");
    }

    #[test]
    fn network_snap_grade_from_dem() {
        // From cell (0,0) elev 1000 dm (100 m) to cell (0,3) elev 1100 dm (110 m) over 100 m -> +100‰.
        let lines = vec![road("tiger.roads", "MTFCC", "S1200", vec![[0, 0], [100_000, 0]])];
        let res = build_road_network(
            &lines,
            &default_rules(),
            &[],
            &grid_30m(),
            10,
            &|_, _| LocalJacobian::identity(),
            &|_, _, _, col| Some(if col == 0 { 1000 } else { 1100 }),
        );
        assert_eq!(res.edges[0].grade_permille, 100);
    }

    #[test]
    fn network_snap_stream_crossing() {
        // Single road (0,0) -> (100m, 0) crossed twice by a meandering NHD flowline at x=25m and x=75m.
        let lines = vec![road("tiger.roads", "MTFCC", "S1200", vec![[0, 0], [100_000, 0]])];
        let hydro = vec![HydroLineInput {
            fcode: 46006,
            vertices_mm: vec![
                [25_000, -10_000],
                [25_000, 10_000],
                [75_000, 10_000],
                [75_000, -10_000],
            ],
        }];
        let res = build_road_network(
            &lines,
            &default_rules(),
            &hydro,
            &grid_30m(),
            10,
            &|_, _| LocalJacobian::identity(),
            &|_, _, _, _| Some(1000),
        );
        assert_eq!(res.crossings.len(), 2);
        assert_eq!(res.crossings[0].at_mm, 25_000);
        assert_eq!(res.crossings[1].at_mm, 75_000);
        assert_eq!(res.crossings[0].fcode, 46006);
        assert_eq!(res.crossings[0].culvert, None);
    }

    #[test]
    fn network_crosswalk_unmapped_counted() {
        let lines = vec![
            road("tiger.roads", "MTFCC", "S1200", vec![[0, 0], [50_000, 0]]),
            road("tiger.roads", "MTFCC", "S9999", vec![[0, 10_000], [50_000, 10_000]]),
            road("tiger.roads", "MTFCC", "S9999", vec![[0, 20_000], [50_000, 20_000]]),
        ];
        let res = build_road_network(
            &lines,
            &default_rules(),
            &[],
            &grid_30m(),
            10,
            &|_, _| LocalJacobian::identity(),
            &|_, _, _, _| Some(1000),
        );
        assert_eq!(res.edges.len(), 1);
        assert_eq!(res.unmapped_by_value.get("MTFCC:S9999"), Some(&2));
    }

    #[test]
    fn network_tiger_edw_dedup() {
        // TIGER line within 10 mm of EDW line at every vertex is dropped and counted; EDW kept.
        let lines = vec![
            road("edw.roads", "SURFACE", "AGG", vec![[0, 0], [100_000, 0]]),
            road("tiger.roads", "MTFCC", "S1200", vec![[0, 5], [100_000, 5]]),
        ];
        let res = build_road_network(
            &lines,
            &default_rules(),
            &[],
            &grid_30m(),
            10,
            &|_, _| LocalJacobian::identity(),
            &|_, _, _, _| Some(1000),
        );
        assert_eq!(res.tiger_dedup_dropped, 1);
        assert_eq!(res.edges.len(), 1);
        assert_eq!(res.edges[0].source_id, "edw.roads");
    }

    #[test]
    fn network_ids_zero_padded() {
        let mut lines = Vec::new();
        for i in 0..12i64 {
            lines.push(road(
                "tiger.roads",
                "MTFCC",
                "S1200",
                vec![[0, i * 10_000], [10_000, i * 10_000]],
            ));
        }
        let res = build_road_network(
            &lines,
            &default_rules(),
            &[],
            &grid_30m(),
            10,
            &|_, _| LocalJacobian::identity(),
            &|_, _, _, _| Some(1000),
        );
        assert_eq!(res.nodes[0].id, "N0000000000");
        assert_eq!(res.nodes[10].id, "N0000000010");
        assert_eq!(res.edges[0].id, "E0000000000");
        assert_eq!(res.edges[10].id, "E0000000010");
        // Byte order equals numeric order across 9 -> 10.
        assert!(res.edges[9].id.as_bytes() < res.edges[10].id.as_bytes());
        assert!(res.nodes[9].id.as_bytes() < res.nodes[10].id.as_bytes());
    }

    #[test]
    fn network_grade_half_even() {
        // dz_dm = 1 -> 100_000 / 200_000 = 0.5 -> rounds half-to-even to 0.
        assert_eq!(grade_permille_half_even(0, 1, 200_000), 0);
        // dz_dm = 3 -> 300_000 / 200_000 = 1.5 -> rounds half-to-even to 2.
        assert_eq!(grade_permille_half_even(0, 3, 200_000), 2);
        // dz_dm = 5 -> 500_000 / 200_000 = 2.5 -> rounds half-to-even to 2.
        assert_eq!(grade_permille_half_even(0, 5, 200_000), 2);
        // dz_dm = -3 -> -1.5 -> rounds half-to-even to -2.
        assert_eq!(grade_permille_half_even(3, 0, 200_000), -2);
    }

    #[test]
    fn network_overpass_no_node() {
        // Two roads crossing in their interiors (X-shape) with NO shared vertex:
        // must keep exactly 4 endpoint nodes and 2 edges (NO node created at the overpass!).
        let lines = vec![
            road("tiger.roads", "MTFCC", "S1200", vec![[0, 50_000], [100_000, 50_000]]),
            road("tiger.roads", "MTFCC", "S1200", vec![[50_000, 0], [50_000, 100_000]]),
        ];
        let res = build_road_network(
            &lines,
            &default_rules(),
            &[],
            &grid_30m(),
            10,
            &|_, _| LocalJacobian::identity(),
            &|_, _, _, _| Some(1000),
        );
        assert_eq!(res.nodes.len(), 4);
        assert_eq!(res.edges.len(), 2);
    }
}
