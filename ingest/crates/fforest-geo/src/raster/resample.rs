//! Raster resampling onto an analysis grid (`BD-134`, `B3D-WP-04-70`, FS-02, INV-LB-7).
//!
//! Exactly two methods exist: [`Resample::Nearest`] and [`Resample::AreaWeighted`]. No bilinear,
//! cubic, or categorical interpolation exists. Absent source pixels (`None`) contribute nothing
//! and never become `0`.

use std::collections::BTreeMap;

use fforest_core::refusal::{REF_158, Refusal};
use fforest_core::units::Ratio;

use super::{Band, LevelInfo};

const WEIGHT_SCALE: f64 = 1_000_000_000_000.0;
const WEIGHT_SCALE_I64: i64 = 1_000_000_000_000;

fn ref_158(locator: &str) -> Refusal {
    Refusal::at(REF_158, locator).expect("registered REF_158")
}

/// The only two resampling methods admitted by `fforest-geo` (§13.4, `BD-134`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resample {
    Nearest,
    AreaWeighted,
}

/// Physical semantics of a raster band (`BD-134`, `B3D-WP-04-70`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    Continuous,
    Categorical,
}

/// Role-fixed resampling selector (`B3D-WP-04-70`):
/// - `"dem"` → `(Resample::AreaWeighted, LayerKind::Continuous)`
/// - every categorical raster role (`"opening_lcms"`, `"opening_landfire"`, LANDFIRE fuels,
///   TreeMap, etc.) → `(Resample::Nearest, LayerKind::Categorical)`.
///
/// No role can ever request categorical area-weighted interpolation.
pub fn resampling_for(role: &str) -> (Resample, LayerKind) {
    match role {
        "dem" => (Resample::AreaWeighted, LayerKind::Continuous),
        _ => (Resample::Nearest, LayerKind::Categorical),
    }
}

/// Target analysis grid geometry in integer millimetres (`BD-134` Scope §12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetGrid {
    pub cell_mm: i64,
    pub origin_mm: [i64; 2],
    pub rows: u32,
    pub cols: u32,
    pub segmentation_mm: u32,
}

/// Caller-supplied mapping from target-grid `(easting_mm, northing_mm)` coordinates to fractional
/// source-pixel coordinates `[col, row]` (`BD-134` Scope §12).
pub trait ToSourcePixel {
    fn map(&self, x_mm: i64, y_mm: i64) -> Result<[f64; 2], Refusal>;
}

/// Resampled grid output in row-major order (`target.rows * target.cols`).
/// - `Continuous`: `Some((weighted_mean, present_overlap_fraction))` or `None` when absent.
/// - `Categorical`: `Some(sorted (class_code, exact_fraction) pairs summing to Ratio::ONE)` or
///   `None` when absent.
#[derive(Clone, Debug, PartialEq)]
pub enum Resampled {
    Continuous(Vec<Option<(f64, Ratio)>>),
    Categorical(Vec<Option<Vec<(i64, Ratio)>>>),
}

/// Resample decoded native pixels `src` (`info.width × info.height`, single-band or first sample)
/// onto `target` via `map`.
pub fn resample(
    src: &Band,
    info: &LevelInfo,
    target: &TargetGrid,
    map: &dyn ToSourcePixel,
    method: Resample,
    kind: LayerKind,
) -> Result<Resampled, Refusal> {
    if target.cell_mm <= 0 || target.segmentation_mm == 0 {
        return Err(ref_158("geo.raster.resample.invalid_target_grid"));
    }
    if info.width == 0 || info.height == 0 || info.samples == 0 {
        return Err(ref_158("geo.raster.resample.invalid_level"));
    }
    let expected_src = (info.width as usize)
        .checked_mul(info.height as usize)
        .and_then(|n| n.checked_mul(usize::from(info.samples)))
        .ok_or_else(|| ref_158("geo.raster.resample.src_overflow"))?;
    if src.len() != expected_src {
        return Err(ref_158("geo.raster.resample.src_len_mismatch"));
    }
    let total_cells = (target.rows as usize)
        .checked_mul(target.cols as usize)
        .ok_or_else(|| ref_158("geo.raster.resample.target_overflow"))?;

    match kind {
        LayerKind::Continuous => {
            let mut out = Vec::with_capacity(total_cells);
            for row in 0..target.rows {
                for col in 0..target.cols {
                    let cell = match method {
                        Resample::Nearest => {
                            let [cx, cy] = cell_center_mm(target, col, row)?;
                            let [px, py] = map.map(cx, cy)?;
                            sample_nearest_f64(src, info, px, py).map(|v| (v, Ratio::ONE))
                        }
                        Resample::AreaWeighted => {
                            let poly = target_cell_polygon_px(target, col, row, map)?;
                            area_weighted_continuous(src, info, &poly)?
                        }
                    };
                    out.push(cell);
                }
            }
            Ok(Resampled::Continuous(out))
        }
        LayerKind::Categorical => {
            let mut out = Vec::with_capacity(total_cells);
            for row in 0..target.rows {
                for col in 0..target.cols {
                    let cell = match method {
                        Resample::Nearest => {
                            let [cx, cy] = cell_center_mm(target, col, row)?;
                            let [px, py] = map.map(cx, cy)?;
                            sample_nearest_i64(src, info, px, py)?
                                .map(|cls| vec![(cls, Ratio::ONE)])
                        }
                        Resample::AreaWeighted => {
                            let poly = target_cell_polygon_px(target, col, row, map)?;
                            area_weighted_categorical(src, info, &poly)?
                        }
                    };
                    out.push(cell);
                }
            }
            Ok(Resampled::Categorical(out))
        }
    }
}

fn cell_center_mm(target: &TargetGrid, col: u32, row: u32) -> Result<[i64; 2], Refusal> {
    let half = target.cell_mm / 2;
    let cx = target
        .origin_mm[0]
        .checked_add(i64::from(col).checked_mul(target.cell_mm).ok_or_else(|| {
            ref_158("geo.raster.resample.center_x_mul")
        })?)
        .and_then(|v| v.checked_add(half))
        .ok_or_else(|| ref_158("geo.raster.resample.center_x_add"))?;
    let cy = target
        .origin_mm[1]
        .checked_add(i64::from(row).checked_mul(target.cell_mm).ok_or_else(|| {
            ref_158("geo.raster.resample.center_y_mul")
        })?)
        .and_then(|v| v.checked_add(half))
        .ok_or_else(|| ref_158("geo.raster.resample.center_y_add"))?;
    Ok([cx, cy])
}

fn pixel_index(info: &LevelInfo, px: f64, py: f64) -> Option<usize> {
    if !px.is_finite() || !py.is_finite() || px < 0.0 || py < 0.0 {
        return None;
    }
    let sx = px.floor() as u64;
    let sy = py.floor() as u64;
    if sx >= u64::from(info.width) || sy >= u64::from(info.height) {
        return None;
    }
    let idx = (sy as usize) * (info.width as usize) + (sx as usize);
    Some(idx * usize::from(info.samples))
}

fn sample_nearest_f64(src: &Band, info: &LevelInfo, px: f64, py: f64) -> Option<f64> {
    let idx = pixel_index(info, px, py)?;
    src.get_f64(idx)
}

fn sample_nearest_i64(src: &Band, info: &LevelInfo, px: f64, py: f64) -> Result<Option<i64>, Refusal> {
    let Some(idx) = pixel_index(info, px, py) else {
        return Ok(None);
    };
    src.get_categorical_i64(idx)
}

/// Densify the four edges of target cell `(col, row)` at `target.segmentation_mm` and map all
/// vertices into fractional source-pixel coordinates `[px, py]`.
fn target_cell_polygon_px(
    target: &TargetGrid,
    col: u32,
    row: u32,
    map: &dyn ToSourcePixel,
) -> Result<Vec<[f64; 2]>, Refusal> {
    let x0 = target
        .origin_mm[0]
        .checked_add(i64::from(col).checked_mul(target.cell_mm).ok_or_else(|| {
            ref_158("geo.raster.resample.poly_x0")
        })?)
        .ok_or_else(|| ref_158("geo.raster.resample.poly_x0_add"))?;
    let y0 = target
        .origin_mm[1]
        .checked_add(i64::from(row).checked_mul(target.cell_mm).ok_or_else(|| {
            ref_158("geo.raster.resample.poly_y0")
        })?)
        .ok_or_else(|| ref_158("geo.raster.resample.poly_y0_add"))?;
    let x1 = x0
        .checked_add(target.cell_mm)
        .ok_or_else(|| ref_158("geo.raster.resample.poly_x1"))?;
    let y1 = y0
        .checked_add(target.cell_mm)
        .ok_or_else(|| ref_158("geo.raster.resample.poly_y1"))?;

    let seg = i64::from(target.segmentation_mm);
    let n_segs = ((target.cell_mm + seg - 1) / seg).max(1);
    let mut pts = Vec::with_capacity((n_segs as usize) * 4);

    let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    for edge in 0..4 {
        let [ax, ay] = corners[edge];
        let [bx, by] = corners[(edge + 1) % 4];
        for step in 0..n_segs {
            let x = ax + ((bx - ax) * step) / n_segs;
            let y = ay + ((by - ay) * step) / n_segs;
            let mapped = map.map(x, y)?;
            if !mapped[0].is_finite() || !mapped[1].is_finite() {
                return Err(ref_158("geo.raster.resample.nonfinite_mapped_coord"));
            }
            pts.push(mapped);
        }
    }
    Ok(pts)
}

fn polygon_area(poly: &[[f64; 2]]) -> f64 {
    if poly.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0_f64;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    0.5 * sum.abs()
}

/// Sutherland–Hodgman polygon clipping against one axis-aligned half-plane.
fn clip_half_plane(
    input: &[[f64; 2]],
    inside: impl Fn([f64; 2]) -> bool,
    intersect: impl Fn([f64; 2], [f64; 2]) -> [f64; 2],
) -> Vec<[f64; 2]> {
    if input.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(input.len() + 2);
    let mut prev = *input.last().expect("non-empty polygon");
    let mut prev_in = inside(prev);
    for &curr in input {
        let curr_in = inside(curr);
        if curr_in {
            if !prev_in {
                out.push(intersect(prev, curr));
            }
            out.push(curr);
        } else if prev_in {
            out.push(intersect(prev, curr));
        }
        prev = curr;
        prev_in = curr_in;
    }
    out
}

fn intersect_vertical(a: [f64; 2], b: [f64; 2], x_edge: f64) -> [f64; 2] {
    let dx = b[0] - a[0];
    if dx == 0.0 {
        return [x_edge, a[1]];
    }
    let t = (x_edge - a[0]) / dx;
    [x_edge, a[1] + t * (b[1] - a[1])]
}

fn intersect_horizontal(a: [f64; 2], b: [f64; 2], y_edge: f64) -> [f64; 2] {
    let dy = b[1] - a[1];
    if dy == 0.0 {
        return [a[0], y_edge];
    }
    let t = (y_edge - a[1]) / dy;
    [a[0] + t * (b[0] - a[0]), y_edge]
}

fn overlap_with_pixel_square(poly: &[[f64; 2]], sx: u32, sy: u32) -> f64 {
    let x_lo = f64::from(sx);
    let x_hi = f64::from(sx) + 1.0;
    let y_lo = f64::from(sy);
    let y_hi = f64::from(sy) + 1.0;

    let c1 = clip_half_plane(poly, |p| p[0] >= x_lo, |a, b| intersect_vertical(a, b, x_lo));
    let c2 = clip_half_plane(&c1, |p| p[0] <= x_hi, |a, b| intersect_vertical(a, b, x_hi));
    let c3 = clip_half_plane(&c2, |p| p[1] >= y_lo, |a, b| intersect_horizontal(a, b, y_lo));
    let c4 = clip_half_plane(&c3, |p| p[1] <= y_hi, |a, b| intersect_horizontal(a, b, y_hi));
    polygon_area(&c4)
}

fn pixel_bbox(poly: &[[f64; 2]], info: &LevelInfo) -> Option<(u32, u32, u32, u32)> {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &[x, y] in poly {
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
    if max_x <= 0.0 || max_y <= 0.0 || min_x >= f64::from(info.width) || min_y >= f64::from(info.height)
    {
        return None;
    }
    let sx0 = min_x.floor().max(0.0) as u32;
    let sy0 = min_y.floor().max(0.0) as u32;
    let sx1 = (max_x.ceil() as i64 - 1)
        .clamp(0, i64::from(info.width) - 1) as u32;
    let sy1 = (max_y.ceil() as i64 - 1)
        .clamp(0, i64::from(info.height) - 1) as u32;
    if sx0 > sx1 || sy0 > sy1 {
        return None;
    }
    Some((sx0, sx1, sy0, sy1))
}

fn area_weighted_continuous(
    src: &Band,
    info: &LevelInfo,
    poly: &[[f64; 2]],
) -> Result<Option<(f64, Ratio)>, Refusal> {
    let total_area = polygon_area(poly);
    if total_area <= 0.0 {
        return Ok(None);
    }
    let Some((sx0, sx1, sy0, sy1)) = pixel_bbox(poly, info) else {
        return Ok(None);
    };

    let mut weighted_sum = 0.0_f64;
    let mut present_area = 0.0_f64;
    let stride = usize::from(info.samples);
    let width = info.width as usize;

    for sy in sy0..=sy1 {
        for sx in sx0..=sx1 {
            let area = overlap_with_pixel_square(poly, sx, sy);
            if area <= 0.0 {
                continue;
            }
            let idx = ((sy as usize) * width + (sx as usize)) * stride;
            if let Some(val) = src.get_f64(idx) {
                weighted_sum += val * area;
                present_area += area;
            }
        }
    }
    if present_area <= 0.0 {
        return Ok(None);
    }
    let mean = weighted_sum / present_area;
    let frac_scaled = ((present_area / total_area) * WEIGHT_SCALE)
        .round()
        .clamp(1.0, WEIGHT_SCALE) as i64;
    let present_ratio = Ratio::new(frac_scaled, WEIGHT_SCALE_I64)
        .map_err(|_| ref_158("geo.raster.resample.present_ratio"))?;
    Ok(Some((mean, present_ratio)))
}

fn area_weighted_categorical(
    src: &Band,
    info: &LevelInfo,
    poly: &[[f64; 2]],
) -> Result<Option<Vec<(i64, Ratio)>>, Refusal> {
    let total_area = polygon_area(poly);
    if total_area <= 0.0 {
        return Ok(None);
    }
    let Some((sx0, sx1, sy0, sy1)) = pixel_bbox(poly, info) else {
        return Ok(None);
    };

    let mut class_weights: BTreeMap<i64, u64> = BTreeMap::new();
    let stride = usize::from(info.samples);
    let width = info.width as usize;

    for sy in sy0..=sy1 {
        for sx in sx0..=sx1 {
            let area = overlap_with_pixel_square(poly, sx, sy);
            if area <= 0.0 {
                continue;
            }
            let idx = ((sy as usize) * width + (sx as usize)) * stride;
            if let Some(cls) = src.get_categorical_i64(idx)? {
                let w = ((area / total_area) * WEIGHT_SCALE).round().max(1.0) as u64;
                *class_weights.entry(cls).or_insert(0) += w;
            }
        }
    }
    if class_weights.is_empty() {
        return Ok(None);
    }

    let total_w: u64 = class_weights.values().copied().sum();
    let total_w_i64 =
        i64::try_from(total_w).map_err(|_| ref_158("geo.raster.resample.total_weight_i64"))?;
    let mut out = Vec::with_capacity(class_weights.len());
    for (cls, w) in class_weights {
        let num = i64::try_from(w).map_err(|_| ref_158("geo.raster.resample.class_weight_i64"))?;
        let r = Ratio::new(num, total_w_i64)
            .map_err(|_| ref_158("geo.raster.resample.class_ratio"))?;
        out.push((cls, r));
    }
    Ok(Some(out))
}
