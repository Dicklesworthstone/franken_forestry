//! Native-grid 8-connected LCMS fast-loss patch extractor (`BD-146` / `BET-LB-1`, §13.8,
//! `B3D-WP-04-88`, reusable unchanged by `BD-470`).
//!
//! Operates strictly on the native LCMS pixel grid without pre-resampling (FS-02), stitches
//! tile-crossing fast-loss patches into single whole 8-connected records, keeps patches with
//! `>= 5` pixels (`0.45 ha` at 30 m), drops and counts smaller patches, and produces OGC SF 1.2.1
//! valid integer-millimetre pixel-union polygons. Zero floats, zero `unsafe`, zero `#[allow]`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use fforest_core::refusal::{REF_130, Refusal};

use crate::vector::{PolygonMm, RingMm};

/// Minimum pixel count for an annual 8-connected LCMS fast-loss record (`5 × 30 m × 30 m = 0.45 ha`).
pub const LCMS_MIN_PATCH_PIXELS: usize = 5;

fn ref_130(locator: &str) -> Refusal {
    Refusal::at(REF_130, locator).expect("registered REF_130")
}

/// One native-grid LCMS annual fast-loss tile (`BD-146` Scope §2).
///
/// Global pixel `(global_row, global_col)` occupies integer-mm rectangle
/// `[grid_origin_mm[0] + global_col * pixel_mm[0], grid_origin_mm[0] + (global_col + 1) * pixel_mm[0]]`
/// by
/// `[grid_origin_mm[1] - (global_row + 1) * pixel_mm[1], grid_origin_mm[1] - global_row * pixel_mm[1]]`
/// (standard north-up raster coordinates where `global_row` increases southward).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LcmsTileGrid {
    pub tile_row_offset: i64,
    pub tile_col_offset: i64,
    pub width: u32,
    pub height: u32,
    pub grid_origin_mm: [i64; 2],
    pub pixel_mm: [i64; 2],
    /// Row-major `width * height` boolean fast-loss mask on the native LCMS grid.
    pub fast_loss: Vec<bool>,
}

/// One kept annual LCMS fast-loss patch record (`>= 5` 8-connected native pixels; `BD-146`, `BD-470`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LcmsPatchRecord {
    pub record_key: String,
    pub year: u16,
    /// Lowest `(global_row, global_col)` pixel in row-major order.
    pub first_pixel: (i64, i64),
    pub pixel_count: u64,
    /// Exact integer-mm area of the native pixel union (`pixel_count * pixel_mm[0] * pixel_mm[1]`).
    pub area_mm2: u128,
    /// Exact OGC SF 1.2.1 valid pixel-union polygons (one per 4-connected sub-component so
    /// diagonal corner contacts never create self-touching rings).
    pub polygons: Vec<PolygonMm>,
    /// Native global pixel coordinates belonging to this patch, sorted row-major.
    pub pixels: Vec<(i64, i64)>,
}

/// Detailed extraction result including both dropped component count and dropped pixel count.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LcmsExtraction {
    pub records: Vec<LcmsPatchRecord>,
    pub dropped_components: u64,
    pub dropped_pixels: u64,
    pub kept_pixels: u64,
}

/// Extract annual 8-connected LCMS fast-loss patch records across one or more native-grid tiles
/// (`BD-146` Scope §§2–3, `B3D-WP-04-88`).
///
/// Returns `(records, dropped_components)` where every record has `>= 5` 8-connected native
/// pixels, tile-crossing patches are merged whole, and records are ordered canonically by
/// `(record_key, first_pixel)`.
pub fn lcms_fast_loss_patches(
    tiles: &[LcmsTileGrid],
    year: u16,
) -> Result<(Vec<LcmsPatchRecord>, u64), Refusal> {
    let ext = lcms_fast_loss_patches_detailed(tiles, year)?;
    Ok((ext.records, ext.dropped_components))
}

/// Detailed variant of [`lcms_fast_loss_patches`] exposing exact `kept_pixels` and `dropped_pixels`.
pub fn lcms_fast_loss_patches_detailed(
    tiles: &[LcmsTileGrid],
    year: u16,
) -> Result<LcmsExtraction, Refusal> {
    if tiles.is_empty() {
        return Ok(LcmsExtraction {
            records: Vec::new(),
            dropped_components: 0,
            dropped_pixels: 0,
            kept_pixels: 0,
        });
    }

    let grid_origin_mm = tiles[0].grid_origin_mm;
    let pixel_mm = tiles[0].pixel_mm;
    if pixel_mm[0] <= 0 || pixel_mm[1] <= 0 {
        return Err(ref_130("geo.raster.lcms.nonpositive_pixel_mm"));
    }

    let mut active: BTreeSet<(i64, i64)> = BTreeSet::new();
    for tile in tiles {
        let expected = (tile.width as usize).saturating_mul(tile.height as usize);
        if tile.fast_loss.len() != expected {
            return Err(ref_130("geo.raster.lcms.mask_len_mismatch"));
        }
        if tile.grid_origin_mm != grid_origin_mm || tile.pixel_mm != pixel_mm {
            return Err(ref_130("geo.raster.lcms.inconsistent_tile_grid"));
        }
        let w = tile.width as usize;
        for r in 0..(tile.height as usize) {
            for c in 0..w {
                if tile.fast_loss[r * w + c] {
                    let gr = tile.tile_row_offset + (r as i64);
                    let gc = tile.tile_col_offset + (c as i64);
                    active.insert((gr, gc));
                }
            }
        }
    }

    // 8-connected component labeling across the unified native pixel set (tile boundaries dissolve).
    let mut unvisited = active;
    let mut kept_raw: Vec<Vec<(i64, i64)>> = Vec::new();
    let mut dropped_components = 0u64;
    let mut dropped_pixels = 0u64;

    while let Some(&start) = unvisited.iter().next() {
        let mut comp = Vec::new();
        let mut q = VecDeque::new();
        unvisited.remove(&start);
        q.push_back(start);

        while let Some((r, c)) = q.pop_front() {
            comp.push((r, c));
            for dr in -1i64..=1 {
                for dc in -1i64..=1 {
                    if dr == 0 && dc == 0 {
                        continue;
                    }
                    let nbr = (r + dr, c + dc);
                    if unvisited.remove(&nbr) {
                        q.push_back(nbr);
                    }
                }
            }
        }

        comp.sort_unstable();
        if comp.len() < LCMS_MIN_PATCH_PIXELS {
            dropped_components += 1;
            dropped_pixels += comp.len() as u64;
        } else {
            kept_raw.push(comp);
        }
    }

    kept_raw.sort_by_key(|c| c[0]);

    let pix_area_mm2 = (pixel_mm[0] as u128) * (pixel_mm[1] as u128);
    let mut records = Vec::with_capacity(kept_raw.len());
    let mut kept_pixels = 0u64;

    for (ord, pixels) in kept_raw.into_iter().enumerate() {
        let first_pixel = pixels[0];
        let pixel_count = pixels.len() as u64;
        kept_pixels += pixel_count;
        let polygons = component_to_polygons_mm(&pixels, grid_origin_mm, pixel_mm)?;
        records.push(LcmsPatchRecord {
            record_key: format!("lcms-{year}-p{ord:06}"),
            year,
            first_pixel,
            pixel_count,
            area_mm2: u128::from(pixel_count) * pix_area_mm2,
            polygons,
            pixels,
        });
    }

    Ok(LcmsExtraction {
        records,
        dropped_components,
        dropped_pixels,
        kept_pixels,
    })
}

fn component_to_polygons_mm(
    pixels: &[(i64, i64)],
    grid_origin_mm: [i64; 2],
    pixel_mm: [i64; 2],
) -> Result<Vec<PolygonMm>, Refusal> {
    let mut remaining: BTreeSet<(i64, i64)> = pixels.iter().copied().collect();
    let mut out = Vec::new();
    while let Some(&start) = remaining.iter().next() {
        let mut sub = BTreeSet::new();
        let mut q = VecDeque::new();
        remaining.remove(&start);
        sub.insert(start);
        q.push_back(start);
        while let Some((r, c)) = q.pop_front() {
            for nbr in [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)] {
                if remaining.remove(&nbr) {
                    sub.insert(nbr);
                    q.push_back(nbr);
                }
            }
        }
        out.push(trace_four_connected_polygon(&sub, grid_origin_mm, pixel_mm)?);
    }
    Ok(out)
}

/// Trace exact CCW exterior + CW hole rings of a 4-connected set of north-up pixels `(r, c)`.
/// In integer `(x, y)` coordinates where `x = c` (east) and `y = -r - 1` (north), each pixel
/// `(r, c)` is the unit square `[x, x + 1] × [y, y + 1]`.
fn trace_four_connected_polygon(
    pixels_rc: &BTreeSet<(i64, i64)>,
    grid_origin_mm: [i64; 2],
    pixel_mm: [i64; 2],
) -> Result<PolygonMm, Refusal> {
    let squares: BTreeSet<(i64, i64)> = pixels_rc.iter().map(|&(r, c)| (c, -r - 1)).collect();
    let mut edges: BTreeMap<(i64, i64), Vec<(i64, i64)>> = BTreeMap::new();
    let mut add = |u: (i64, i64), v: (i64, i64)| {
        edges.entry(u).or_default().push(v);
    };
    for &(x, y) in &squares {
        if !squares.contains(&(x, y - 1)) {
            add((x, y), (x + 1, y));
        }
        if !squares.contains(&(x + 1, y)) {
            add((x + 1, y), (x + 1, y + 1));
        }
        if !squares.contains(&(x, y + 1)) {
            add((x + 1, y + 1), (x, y + 1));
        }
        if !squares.contains(&(x - 1, y)) {
            add((x, y + 1), (x, y));
        }
    }

    let mut loops: Vec<Vec<(i64, i64)>> = Vec::new();
    while let Some((&start, _)) = edges.iter().find(|(_, vs)| !vs.is_empty()) {
        let mut pts = vec![start];
        let mut cur = start;
        let mut prev_dir: Option<(i64, i64)> = None;
        loop {
            let next_list = edges
                .get_mut(&cur)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| ref_130("geo.raster.lcms.open_boundary"))?;
            let pick = if next_list.len() == 1 {
                0
            } else if let Some((pdx, pdy)) = prev_dir {
                next_list
                    .iter()
                    .position(|&(nx, ny)| pdx * (ny - cur.1) - pdy * (nx - cur.0) < 0)
                    .unwrap_or(0)
            } else {
                0
            };
            let next = next_list.remove(pick);
            prev_dir = Some((next.0 - cur.0, next.1 - cur.1));
            cur = next;
            pts.push(cur);
            if cur == start {
                break;
            }
        }
        let m = pts.len() - 1;
        let mut simplified = Vec::new();
        for i in 0..m {
            let prev = pts[(i + m - 1) % m];
            let curr = pts[i];
            let next = pts[(i + 1) % m];
            let d1 = (curr.0 - prev.0, curr.1 - prev.1);
            let d2 = (next.0 - curr.0, next.1 - curr.1);
            if d1.0 * d2.1 - d1.1 * d2.0 != 0 {
                simplified.push(curr);
            }
        }
        simplified.push(simplified[0]);
        loops.push(simplified);
    }

    let to_mm = |p: (i64, i64)| -> [i64; 2] {
        [
            grid_origin_mm[0] + p.0 * pixel_mm[0],
            grid_origin_mm[1] + p.1 * pixel_mm[1],
        ]
    };

    let mut exterior: Option<RingMm> = None;
    let mut holes: Vec<RingMm> = Vec::new();
    for lp in loops {
        let mut area2: i128 = 0;
        for w in lp.windows(2) {
            area2 += i128::from(w[0].0) * i128::from(w[1].1)
                - i128::from(w[1].0) * i128::from(w[0].1);
        }
        let ring = RingMm(lp.into_iter().map(to_mm).collect());
        if area2 > 0 {
            exterior = Some(ring);
        } else if area2 < 0 {
            holes.push(ring);
        }
    }

    Ok(PolygonMm {
        exterior: exterior.ok_or_else(|| ref_130("geo.raster.lcms.no_exterior"))?,
        holes,
    })
}
