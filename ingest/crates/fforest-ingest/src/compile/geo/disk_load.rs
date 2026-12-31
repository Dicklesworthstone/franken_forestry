//! Disk loader for `Producer::FforestGeo` stages 6–9 (`BD-138` + `BD-141` leaf wiring).
//!
//! Reads mirrored GeoTIFF/COG DEM rasters (`fforest_geo::raster::open`, zero pre-resampling,
//! validating declared horizontal CRS `132` and vertical reference `157`), FBFM40 fuel grids,
//! road & hydro polylines (projected via `fforest_geo::crs::project_layer`), openings CSV rows,
//! eco-subsection mappings, and owner unit landings from `--source-dir` into
//! [`GeoStage6To9Inputs`].

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use fforest_core::data_contract::EcoUnitCode;
use fforest_core::ids::{Digest32, ExternalOpeningId, StandId, TileId, UnitId};
use fforest_core::refusal::{REF_132, REF_158, REF_218, REF_267, Refusal};
use fforest_core::time::ForestTime;
use fforest_geo::crs::{EpsgCode, project_layer};
use fforest_geo::raster::terrain::NativeDem;
use fforest_geo::raster::{self, Band, check_declared_crs, check_declared_vertical};
use fforest_geo::shp;
use fforest_geo::vector::network::{HydroLineInput, RoadLineInput};
use fforest_geo::vector::{
    CrsEvidence, Feature, Geometry, GeometryMm, Layer, ReadOptions, Value as GeoValue,
    from_wkt_with_options,
};
use fforest_landbase::{
    AgentCode, DateSource, OpeningKind, UnitRef, VerticalRef, parse_unit_ref,
};

use super::stages_6_9::{
    DemLayerInput, ExternalOpeningInput, FuelGridInput, GeoStage6To9Inputs, OpeningInput,
};
use super::{GeoCompileOptions, ref_at};
use crate::compile::lbsrc::{Lbsrc, LbsrcRole, LbsrcSource};
use crate::dialects::parse_rfc4180_csv;

/// Result of scanning `--source-dir` for stage 6–9 `fforest-geo` inputs.
#[derive(Clone, Debug)]
pub struct LoadedGeoStage6To9 {
    pub inputs: GeoStage6To9Inputs,
    /// True iff any stage 6–9 input, `--terrain-subgrid` selector, edition, road class, or
    /// market node is present (dispatches to `compile_geo_full` instead of stages 1–5 only).
    pub has_stage6_to_9: bool,
    /// Extra `FMT-CAS-1` content roots computed for loaded raster/polyline/CSV files so stage 1
    /// `admit` receipts bind exact on-disk bytes.
    pub extra_cas_roots: BTreeMap<String, Digest32>,
}

fn parse_epsg_u32(crs: &EpsgCode) -> Result<u32, Refusal> {
    crs.as_str()
        .strip_prefix("EPSG:")
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|&n| n > 0)
        .ok_or_else(|| ref_at(REF_132, "geo.disk.invalid_epsg_code"))
}

fn vertical_epsg_pair(vref: &VerticalRef) -> (u32, u16) {
    let vcs = match vref.datum.as_str() {
        "NAVD88" => 5703,
        "CGVD2013" => 6647,
        _ => 0,
    };
    let vunits = match vref.units.as_str() {
        "m" => 9001,
        "ft" => 9002,
        "us_ft" => 9003,
        _ => 0,
    };
    (vcs, vunits)
}

fn band_to_f64_vec(band: &Band) -> Vec<Option<f64>> {
    match band {
        Band::U8(v) => v.iter().map(|x| x.map(f64::from)).collect(),
        Band::U16(v) => v.iter().map(|x| x.map(f64::from)).collect(),
        Band::U32(v) => v.iter().map(|x| x.map(f64::from)).collect(),
        Band::U64(v) => v.iter().map(|x| x.map(|n| n as f64)).collect(),
        Band::I8(v) => v.iter().map(|x| x.map(f64::from)).collect(),
        Band::I16(v) => v.iter().map(|x| x.map(f64::from)).collect(),
        Band::I32(v) => v.iter().map(|x| x.map(f64::from)).collect(),
        Band::I64(v) => v.iter().map(|x| x.map(|n| n as f64)).collect(),
        Band::F32(v) => v.iter().map(|x| x.map(f64::from)).collect(),
        Band::F64(v) => v.clone(),
    }
}

fn band_to_u16_vec(band: &Band) -> Result<Vec<Option<u16>>, Refusal> {
    match band {
        Band::U8(v) => Ok(v.iter().map(|x| x.map(u16::from)).collect()),
        Band::U16(v) => Ok(v.clone()),
        Band::I16(v) => v
            .iter()
            .map(|x| match x {
                None => Ok(None),
                Some(n) => u16::try_from(*n)
                    .map(Some)
                    .map_err(|_| ref_at(REF_158, "geo.disk.fuel.negative_i16")),
            })
            .collect(),
        Band::U32(v) => v
            .iter()
            .map(|x| match x {
                None => Ok(None),
                Some(n) => u16::try_from(*n)
                    .map(Some)
                    .map_err(|_| ref_at(REF_158, "geo.disk.fuel.u32_overflow")),
            })
            .collect(),
        Band::I32(v) => v
            .iter()
            .map(|x| match x {
                None => Ok(None),
                Some(n) => u16::try_from(*n)
                    .map(Some)
                    .map_err(|_| ref_at(REF_158, "geo.disk.fuel.i32_overflow")),
            })
            .collect(),
        _ => Err(ref_at(REF_158, "geo.disk.fuel.non_integer_band")),
    }
}

fn read_crs_hint(source_dir: &Path, source_id: &str, default_crs: &str) -> Result<EpsgCode, Refusal> {
    let hint_path = source_dir.join(format!("{source_id}.crs"));
    if hint_path.is_file() {
        let raw = fs::read_to_string(&hint_path)
            .map_err(|_| ref_at(REF_267, "geo.disk.missing_crs_hint"))?;
        Ok(EpsgCode::new(raw.trim().to_owned()))
    } else {
        Ok(EpsgCode::new(default_crs.to_owned()))
    }
}

fn load_dem_geotiff(
    path: &Path,
    src: &LbsrcSource,
    lbsrc: &Lbsrc,
    crs_code: EpsgCode,
) -> Result<(DemLayerInput, Digest32), Refusal> {
    let bytes = fs::read(path).map_err(|_| ref_at(REF_267, "geo.disk.missing_dem_tif"))?;
    let cas_root = fforest_core::cas::root(&bytes)
        .map_err(|_| ref_at(REF_218, "geo.disk.dem_cas_root"))?;
    let tiff = raster::open(&bytes)?;
    let epsg_num = parse_epsg_u32(&crs_code)?;
    check_declared_crs(tiff.geokeys(), epsg_num)?;
    let vref = src
        .vertical_ref
        .clone()
        .unwrap_or_else(|| lbsrc.grid.vertical_ref.clone());
    let (vcs, vunits) = vertical_epsg_pair(&vref);
    check_declared_vertical(tiff.geokeys(), vcs, vunits)?;
    let lvl = tiff
        .levels()
        .first()
        .ok_or_else(|| ref_at(REF_158, "geo.disk.dem_no_levels"))?;
    if lvl.samples != 1 {
        return Err(ref_at(REF_158, "geo.disk.dem_multiband"));
    }
    let band = tiff.read_window(0, 0, 0, lvl.width, lvl.height)?;
    let elevations_m = band_to_f64_vec(&band);
    let px = lvl.pixel_size[0].abs();
    let py = lvl.pixel_size[1].abs();
    if !px.is_finite() || !py.is_finite() || px <= 0.0 || py <= 0.0 {
        return Err(ref_at(REF_158, "geo.disk.dem_pixel_size"));
    }
    let support_dm_f = (px.max(py) * 10.0).round();
    let native_support_dm = if support_dm_f >= 1.0 && support_dm_f <= f64::from(u16::MAX) {
        support_dm_f as u16
    } else {
        return Err(ref_at(REF_158, "geo.disk.dem_support_dm_range"));
    };
    let dem = NativeDem {
        width: lvl.width,
        height: lvl.height,
        origin_x: lvl.origin[0],
        origin_y: lvl.origin[1],
        pixel_x: px,
        pixel_y: py,
        elevations_m,
    };
    Ok((
        DemLayerInput {
            source_id: src.source_id.clone(),
            product_id: src.source_id.clone(),
            crs_code,
            vertical_ref: vref,
            native_support_dm,
            horizontal_rmse_mm: src.positional_accuracy_mm,
            dem,
            jacobian_override: None,
        },
        cas_root,
    ))
}

fn find_tif_path(source_dir: &Path, stem: &str) -> Option<PathBuf> {
    let p1 = source_dir.join(format!("{stem}.tif"));
    if p1.is_file() {
        return Some(p1);
    }
    let p2 = source_dir.join(format!("{stem}.tiff"));
    if p2.is_file() {
        return Some(p2);
    }
    None
}

fn parse_tile_suffix(filename: &str, prefix: &str) -> Option<TileId> {
    let rest = filename.strip_prefix(prefix)?;
    let coords = rest
        .strip_suffix(".tif")
        .or_else(|| rest.strip_suffix(".tiff"))?;
    let (y_s, x_s) = coords.split_once('_')?;
    let y: i32 = y_s.parse().ok()?;
    let x: i32 = x_s.parse().ok()?;
    Some(TileId { y, x })
}

fn parse_kv_attrs(raw: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for pair in raw.split(';') {
        let trimmed = pair.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            out.push((k.trim().to_owned(), v.trim().to_owned()));
        }
    }
    out
}

fn parse_bool_cell(raw: &str, detail: &str) -> Result<bool, Refusal> {
    match raw.trim() {
        "true" | "1" => Ok(true),
        "false" | "0" | "" => Ok(false),
        _ => Err(ref_at(REF_218, detail)),
    }
}

fn parse_opt_bool_cell(raw: &str, detail: &str) -> Result<Option<bool>, Refusal> {
    match raw.trim() {
        "" => Ok(None),
        "true" | "1" => Ok(Some(true)),
        "false" | "0" => Ok(Some(false)),
        _ => Err(ref_at(REF_218, detail)),
    }
}

fn geo_value_to_string(v: &GeoValue) -> Option<String> {
    match v {
        GeoValue::Text(s) | GeoValue::Decimal(s) | GeoValue::Date(s) => Some(s.clone()),
        GeoValue::Integer(n) => Some(n.to_string()),
        GeoValue::Real(f) => Some(format!("{f}")),
        GeoValue::Bool(Some(b)) => Some(b.to_string()),
        GeoValue::Bool(None) | GeoValue::Null => None,
    }
}

fn is_polyline_geometry(g: &Geometry) -> bool {
    matches!(g, Geometry::LineString(_) | Geometry::MultiLineString(_))
}

/// Peek whether a Shapefile or WKT CSV for a `Road` source contains polylines (stage 7) rather
/// than polygons (stage 5 coverage corridor).
pub(super) fn road_file_is_polyline(source_dir: &Path, src: &LbsrcSource) -> bool {
    if source_dir.join(format!("{}.roads.csv", src.source_id)).is_file() {
        return true;
    }
    let wkt_path = source_dir.join(format!("{}.wkt.csv", src.source_id));
    if let Ok(raw) = fs::read(&wkt_path)
        && let Ok((hdr, rows)) = parse_rfc4180_csv(&raw)
        && hdr.len() == 4
        && let Some(first) = rows.first()
        && let Some(wkt) = first.get(3)
    {
        let upper = wkt.trim_start().to_ascii_uppercase();
        return upper.starts_with("LINESTRING") || upper.starts_with("MULTILINESTRING");
    }
    let shp_path = source_dir.join(format!("{}.shp", src.source_id));
    if let (Ok(shp_b), Ok(shx_b), Ok(dbf_b)) = (
        fs::read(&shp_path),
        fs::read(source_dir.join(format!("{}.shx", src.source_id))),
        fs::read(source_dir.join(format!("{}.dbf", src.source_id))),
    ) {
        let prj = fs::read(source_dir.join(format!("{}.prj", src.source_id))).ok();
        let cpg = fs::read(source_dir.join(format!("{}.cpg", src.source_id))).ok();
        if let Ok(layer) = shp::read_with_options(
            &shp_b,
            &shx_b,
            &dbf_b,
            prj.as_deref(),
            cpg.as_deref(),
            ReadOptions {
                drop_zm: src.drop_zm,
            },
        ) {
            return layer.features.iter().any(|f| is_polyline_geometry(&f.geometry));
        }
    }
    false
}

fn push_projected_roads(
    src: &LbsrcSource,
    layer: &Layer,
    from_crs: &EpsgCode,
    manifest_crs: &EpsgCode,
    opts: &GeoCompileOptions,
    out: &mut Vec<RoadLineInput>,
) -> Result<(), Refusal> {
    let (layer_mm, _) = project_layer(
        &src.source_id,
        layer,
        from_crs,
        manifest_crs,
        &opts.crs_registry,
    )?;
    let lower_id = src.source_id.to_ascii_lowercase();
    let is_edw = lower_id.contains("edw");
    let is_tiger = lower_id.contains("tiger");
    for feat in layer_mm.features {
        let mut attrs = Vec::new();
        let mut oneway = false;
        let mut culvert = None;
        for (k, v) in &feat.attrs {
            let Some(vs) = geo_value_to_string(v) else {
                continue;
            };
            if k == "__oneway" {
                oneway = parse_bool_cell(&vs, "geo.disk.road.bad_oneway")?;
            } else if k == "__culvert" {
                culvert = parse_opt_bool_cell(&vs, "geo.disk.road.bad_culvert")?;
            } else {
                if k.eq_ignore_ascii_case("oneway") {
                    oneway = matches!(vs.as_str(), "true" | "1" | "yes" | "Y");
                }
                if k.eq_ignore_ascii_case("culvert") {
                    culvert = parse_opt_bool_cell(&vs, "geo.disk.road.bad_culvert")?;
                }
                attrs.push((k.clone(), vs));
            }
        }
        let lines: Vec<Vec<[i64; 2]>> = match feat.geometry {
            GeometryMm::LineString(pts) => vec![pts],
            GeometryMm::MultiLineString(parts) => parts,
            _ => continue,
        };
        for pts in lines {
            out.push(RoadLineInput {
                source_id: src.source_id.clone(),
                fid: feat.fid,
                vertices_mm: pts,
                attrs: attrs.clone(),
                oneway,
                off_property: src.off_property,
                is_edw,
                is_tiger,
                culvert,
            });
        }
    }
    Ok(())
}

fn load_road_source(
    source_dir: &Path,
    src: &LbsrcSource,
    lbsrc: &Lbsrc,
    manifest_crs: &EpsgCode,
    opts: &GeoCompileOptions,
    out: &mut Vec<RoadLineInput>,
) -> Result<Option<Digest32>, Refusal> {
    let read_opts = ReadOptions {
        drop_zm: src.drop_zm,
    };
    let roads_csv = source_dir.join(format!("{}.roads.csv", src.source_id));
    if roads_csv.is_file() {
        let raw = fs::read(&roads_csv)
            .map_err(|_| ref_at(REF_267, "geo.disk.missing_roads_csv"))?;
        let cas_root = fforest_core::cas::root(&raw)
            .map_err(|_| ref_at(REF_218, "geo.disk.roads_cas_root"))?;
        let (hdr, rows) = parse_rfc4180_csv(&raw)?;
        if hdr.len() != 6
            || hdr[0] != "fid"
            || hdr[1] != "crs"
            || hdr[2] != "attrs"
            || hdr[3] != "oneway"
            || hdr[4] != "culvert"
            || hdr[5] != "wkt"
        {
            return Err(ref_at(REF_218, "geo.disk.bad_roads_csv_header"));
        }
        let mut by_crs: BTreeMap<String, Vec<Feature>> = BTreeMap::new();
        for row in rows {
            if row.len() != 6 {
                return Err(ref_at(REF_218, "geo.disk.bad_roads_csv_row"));
            }
            let fid: u64 = row[0]
                .parse()
                .map_err(|_| ref_at(REF_218, "geo.disk.bad_roads_fid"))?;
            let (geometry, _) = from_wkt_with_options(&row[5], read_opts)?;
            let mut attrs: Vec<(String, GeoValue)> = parse_kv_attrs(&row[2])
                .into_iter()
                .map(|(k, v)| (k, GeoValue::Text(v)))
                .collect();
            attrs.push(("__oneway".to_owned(), GeoValue::Text(row[3].clone())));
            attrs.push(("__culvert".to_owned(), GeoValue::Text(row[4].clone())));
            by_crs
                .entry(row[1].clone())
                .or_default()
                .push(Feature {
                    fid,
                    geometry,
                    attrs,
                });
        }
        for (crs_s, features) in by_crs {
            let layer = Layer {
                features,
                crs: CrsEvidence::None,
                dropped_deleted: 0,
                dropped_zm_ordinates: 0,
            };
            push_projected_roads(
                src,
                &layer,
                &EpsgCode::new(crs_s),
                manifest_crs,
                opts,
                out,
            )?;
        }
        return Ok(Some(cas_root));
    }

    let shp_path = source_dir.join(format!("{}.shp", src.source_id));
    if shp_path.is_file() && road_file_is_polyline(source_dir, src) {
        let shp_b = fs::read(&shp_path).map_err(|_| ref_at(REF_267, "geo.disk.missing_road_shp"))?;
        let cas_root = fforest_core::cas::root(&shp_b)
            .map_err(|_| ref_at(REF_218, "geo.disk.road_shp_cas_root"))?;
        let shx_b = fs::read(source_dir.join(format!("{}.shx", src.source_id)))
            .map_err(|_| ref_at(REF_267, "geo.disk.missing_road_shx"))?;
        let dbf_b = fs::read(source_dir.join(format!("{}.dbf", src.source_id)))
            .map_err(|_| ref_at(REF_267, "geo.disk.missing_road_dbf"))?;
        let prj = fs::read(source_dir.join(format!("{}.prj", src.source_id))).ok();
        let cpg = fs::read(source_dir.join(format!("{}.cpg", src.source_id))).ok();
        let layer = shp::read_with_options(
            &shp_b,
            &shx_b,
            &dbf_b,
            prj.as_deref(),
            cpg.as_deref(),
            read_opts,
        )?;
        let from_crs = read_crs_hint(source_dir, &src.source_id, &lbsrc.grid.crs.0)?;
        push_projected_roads(src, &layer, &from_crs, manifest_crs, opts, out)?;
        return Ok(Some(cas_root));
    }

    let wkt_path = source_dir.join(format!("{}.wkt.csv", src.source_id));
    if wkt_path.is_file() && road_file_is_polyline(source_dir, src) {
        let raw = fs::read(&wkt_path).map_err(|_| ref_at(REF_267, "geo.disk.missing_road_wkt"))?;
        let cas_root = fforest_core::cas::root(&raw)
            .map_err(|_| ref_at(REF_218, "geo.disk.road_wkt_cas_root"))?;
        let (hdr, rows) = parse_rfc4180_csv(&raw)?;
        if hdr.len() != 4 {
            return Err(ref_at(REF_218, "geo.disk.bad_road_wkt_header"));
        }
        let mut by_crs: BTreeMap<String, Vec<Feature>> = BTreeMap::new();
        for row in rows {
            if row.len() != 4 {
                return Err(ref_at(REF_218, "geo.disk.bad_road_wkt_row"));
            }
            let fid: u64 = row[0]
                .parse()
                .map_err(|_| ref_at(REF_218, "geo.disk.bad_road_wkt_fid"))?;
            let (geometry, _) = from_wkt_with_options(&row[3], read_opts)?;
            let attrs: Vec<(String, GeoValue)> = parse_kv_attrs(&row[1])
                .into_iter()
                .map(|(k, v)| (k, GeoValue::Text(v)))
                .collect();
            by_crs
                .entry(row[2].clone())
                .or_default()
                .push(Feature {
                    fid,
                    geometry,
                    attrs,
                });
        }
        for (crs_s, features) in by_crs {
            let layer = Layer {
                features,
                crs: CrsEvidence::None,
                dropped_deleted: 0,
                dropped_zm_ordinates: 0,
            };
            push_projected_roads(
                src,
                &layer,
                &EpsgCode::new(crs_s),
                manifest_crs,
                opts,
                out,
            )?;
        }
        return Ok(Some(cas_root));
    }

    Ok(None)
}

fn push_projected_hydro(
    src: &LbsrcSource,
    layer: &Layer,
    from_crs: &EpsgCode,
    manifest_crs: &EpsgCode,
    opts: &GeoCompileOptions,
    out: &mut Vec<HydroLineInput>,
) -> Result<(), Refusal> {
    let (layer_mm, _) = project_layer(
        &src.source_id,
        layer,
        from_crs,
        manifest_crs,
        &opts.crs_registry,
    )?;
    for feat in layer_mm.features {
        let fcode = feat
            .attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("fcode"))
            .and_then(|(_, v)| geo_value_to_string(v))
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(46006);
        let lines: Vec<Vec<[i64; 2]>> = match feat.geometry {
            GeometryMm::LineString(pts) => vec![pts],
            GeometryMm::MultiLineString(parts) => parts,
            _ => continue,
        };
        for pts in lines {
            out.push(HydroLineInput {
                fcode,
                vertices_mm: pts,
            });
        }
    }
    Ok(())
}

fn load_hydro_source(
    source_dir: &Path,
    src: &LbsrcSource,
    lbsrc: &Lbsrc,
    manifest_crs: &EpsgCode,
    opts: &GeoCompileOptions,
    out: &mut Vec<HydroLineInput>,
) -> Result<Option<Digest32>, Refusal> {
    let read_opts = ReadOptions {
        drop_zm: src.drop_zm,
    };
    let hydro_csv = source_dir.join(format!("{}.hydro.csv", src.source_id));
    if hydro_csv.is_file() {
        let raw = fs::read(&hydro_csv)
            .map_err(|_| ref_at(REF_267, "geo.disk.missing_hydro_csv"))?;
        let cas_root = fforest_core::cas::root(&raw)
            .map_err(|_| ref_at(REF_218, "geo.disk.hydro_cas_root"))?;
        let (hdr, rows) = parse_rfc4180_csv(&raw)?;
        if hdr.len() != 4
            || hdr[0] != "fid"
            || hdr[1] != "crs"
            || hdr[2] != "fcode"
            || hdr[3] != "wkt"
        {
            return Err(ref_at(REF_218, "geo.disk.bad_hydro_csv_header"));
        }
        let mut by_crs: BTreeMap<String, Vec<Feature>> = BTreeMap::new();
        for row in rows {
            if row.len() != 4 {
                return Err(ref_at(REF_218, "geo.disk.bad_hydro_csv_row"));
            }
            let fid: u64 = row[0]
                .parse()
                .map_err(|_| ref_at(REF_218, "geo.disk.bad_hydro_fid"))?;
            let fcode: u32 = row[2]
                .parse()
                .map_err(|_| ref_at(REF_218, "geo.disk.bad_hydro_fcode"))?;
            let (geometry, _) = from_wkt_with_options(&row[3], read_opts)?;
            by_crs
                .entry(row[1].clone())
                .or_default()
                .push(Feature {
                    fid,
                    geometry,
                    attrs: vec![("fcode".to_owned(), GeoValue::Integer(i64::from(fcode)))],
                });
        }
        for (crs_s, features) in by_crs {
            let layer = Layer {
                features,
                crs: CrsEvidence::None,
                dropped_deleted: 0,
                dropped_zm_ordinates: 0,
            };
            push_projected_hydro(
                src,
                &layer,
                &EpsgCode::new(crs_s),
                manifest_crs,
                opts,
                out,
            )?;
        }
        return Ok(Some(cas_root));
    }

    let shp_path = source_dir.join(format!("{}.shp", src.source_id));
    if shp_path.is_file() {
        let shp_b = fs::read(&shp_path)
            .map_err(|_| ref_at(REF_267, "geo.disk.missing_hydro_shp"))?;
        let cas_root = fforest_core::cas::root(&shp_b)
            .map_err(|_| ref_at(REF_218, "geo.disk.hydro_shp_cas_root"))?;
        let shx_b = fs::read(source_dir.join(format!("{}.shx", src.source_id)))
            .map_err(|_| ref_at(REF_267, "geo.disk.missing_hydro_shx"))?;
        let dbf_b = fs::read(source_dir.join(format!("{}.dbf", src.source_id)))
            .map_err(|_| ref_at(REF_267, "geo.disk.missing_hydro_dbf"))?;
        let prj = fs::read(source_dir.join(format!("{}.prj", src.source_id))).ok();
        let cpg = fs::read(source_dir.join(format!("{}.cpg", src.source_id))).ok();
        let layer = shp::read_with_options(
            &shp_b,
            &shx_b,
            &dbf_b,
            prj.as_deref(),
            cpg.as_deref(),
            read_opts,
        )?;
        let from_crs = read_crs_hint(source_dir, &src.source_id, &lbsrc.grid.crs.0)?;
        push_projected_hydro(src, &layer, &from_crs, manifest_crs, opts, out)?;
        return Ok(Some(cas_root));
    }

    Ok(None)
}

fn parse_opening_kind_csv(raw: &str) -> Result<OpeningKind, Refusal> {
    if let Some(agent) = raw.strip_prefix("natural_disturbance:") {
        if agent.is_empty() {
            return Err(ref_at(REF_218, "geo.disk.opening.empty_agent"));
        }
        return Ok(OpeningKind::NaturalDisturbance {
            agent: AgentCode(agent.to_owned()),
        });
    }
    match raw {
        "verified_clearcut" | "VerifiedClearcut" => Ok(OpeningKind::VerifiedClearcut),
        "verified_partial_cut" | "VerifiedPartialCut" => Ok(OpeningKind::VerifiedPartialCut),
        "verified_salvage" | "VerifiedSalvage" => Ok(OpeningKind::VerifiedSalvage),
        "lcms_fast_loss_inferred" | "LcmsFastLossInferred" => Ok(OpeningKind::LcmsFastLossInferred),
        "landfire_disturbance_inferred" | "LandfireDisturbanceInferred" => {
            Ok(OpeningKind::LandfireDisturbanceInferred)
        }
        _ => Err(ref_at(REF_218, "geo.disk.opening.unknown_kind")),
    }
}

fn parse_date_source_csv(kind: &str, val: &str) -> Result<Option<DateSource>, Refusal> {
    match kind.trim() {
        "" | "unknown" => Ok(None),
        "lcms_year" => {
            let y: i32 = val
                .trim()
                .parse()
                .map_err(|_| ref_at(REF_218, "geo.disk.opening.bad_lcms_year"))?;
            Ok(Some(DateSource::LcmsYear(y)))
        }
        "landfire_fy" => {
            let y: i32 = val
                .trim()
                .parse()
                .map_err(|_| ref_at(REF_218, "geo.disk.opening.bad_landfire_fy"))?;
            Ok(Some(DateSource::LandfireFiscalYear(y)))
        }
        "owner_date" => {
            let parts: Vec<&str> = val.trim().split('-').collect();
            if parts.len() != 3 {
                return Err(ref_at(REF_218, "geo.disk.opening.bad_owner_date"));
            }
            let year: i32 = parts[0]
                .parse()
                .map_err(|_| ref_at(REF_218, "geo.disk.opening.bad_owner_year"))?;
            let month: u8 = parts[1]
                .parse()
                .map_err(|_| ref_at(REF_218, "geo.disk.opening.bad_owner_month"))?;
            let day: u8 = parts[2]
                .parse()
                .map_err(|_| ref_at(REF_218, "geo.disk.opening.bad_owner_day"))?;
            Ok(Some(DateSource::OwnerDate { year, month, day }))
        }
        _ => Err(ref_at(REF_218, "geo.disk.opening.unknown_date_kind")),
    }
}

fn load_openings_csv(
    source_dir: &Path,
    src: &LbsrcSource,
    openings: &mut Vec<OpeningInput>,
    external_openings: &mut Vec<ExternalOpeningInput>,
) -> Result<bool, Refusal> {
    let path = source_dir.join(format!("{}.openings.csv", src.source_id));
    if !path.is_file() {
        return Ok(false);
    }
    let raw = fs::read(&path).map_err(|_| ref_at(REF_267, "geo.disk.missing_openings_csv"))?;
    let (hdr, rows) = parse_rfc4180_csv(&raw)?;
    if hdr.len() != 6
        || hdr[0] != "unit"
        || hdr[1] != "opening_ring_id"
        || hdr[2] != "date_kind"
        || hdr[3] != "date_val"
        || hdr[4] != "opening_kind"
        || hdr[5] != "owner_known_from"
    {
        return Err(ref_at(REF_218, "geo.disk.bad_openings_csv_header"));
    }
    for row in rows {
        if row.len() != 6 {
            return Err(ref_at(REF_218, "geo.disk.bad_openings_csv_row"));
        }
        let date_source = parse_date_source_csv(&row[2], &row[3])?;
        let kind = parse_opening_kind_csv(&row[4])?;
        if let Some(ext_s) = row[0].strip_prefix("external_opening:") {
            let id = ExternalOpeningId::new(ext_s)
                .map_err(|_| ref_at(REF_218, "geo.disk.bad_ext_opening_id"))?;
            external_openings.push(ExternalOpeningInput {
                id,
                opening_ring_id: row[1].clone(),
                date_source,
                kind,
            });
        } else {
            let unit: UnitRef = parse_unit_ref(&row[0])?;
            let owner_known_from = if row[5].trim().is_empty() {
                None
            } else {
                Some(
                    ForestTime::from_str(row[5].trim())
                        .map_err(|_| ref_at(REF_218, "geo.disk.bad_owner_known_from"))?,
                )
            };
            openings.push(OpeningInput {
                unit,
                opening_ring_id: row[1].clone(),
                date_source,
                kind,
                evidence_source_id: src.source_id.clone(),
                owner_known_from,
            });
        }
    }
    Ok(true)
}

fn load_eco_csv(
    source_dir: &Path,
    src: &LbsrcSource,
    eco_subsections: &mut BTreeMap<StandId, Vec<(EcoUnitCode, u64)>>,
) -> Result<Option<Digest32>, Refusal> {
    let path = source_dir.join(format!("{}.eco.csv", src.source_id));
    if !path.is_file() {
        return Ok(None);
    }
    let raw = fs::read(&path).map_err(|_| ref_at(REF_267, "geo.disk.missing_eco_csv"))?;
    let cas_root = fforest_core::cas::root(&raw)
        .map_err(|_| ref_at(REF_218, "geo.disk.eco_cas_root"))?;
    let (hdr, rows) = parse_rfc4180_csv(&raw)?;
    if hdr.len() != 3 || hdr[0] != "stand_id" || hdr[1] != "eco_unit_code" || hdr[2] != "area_cm2"
    {
        return Err(ref_at(REF_218, "geo.disk.bad_eco_csv_header"));
    }
    for row in rows {
        if row.len() != 3 {
            return Err(ref_at(REF_218, "geo.disk.bad_eco_csv_row"));
        }
        let stand = StandId::new(&row[0])
            .map_err(|_| ref_at(REF_218, "geo.disk.bad_eco_stand_id"))?;
        let area_cm2: u64 = row[2]
            .parse()
            .map_err(|_| ref_at(REF_218, "geo.disk.bad_eco_area"))?;
        eco_subsections
            .entry(stand)
            .or_default()
            .push((EcoUnitCode(row[1].clone()), area_cm2));
    }
    Ok(Some(cas_root))
}

fn load_optional_fuel_grid(
    source_dir: &Path,
    manifest_crs: &EpsgCode,
) -> Result<Option<FuelGridInput>, Refusal> {
    let Some(path) = find_tif_path(source_dir, "fbfm40") else {
        return Ok(None);
    };
    let bytes = fs::read(&path).map_err(|_| ref_at(REF_267, "geo.disk.missing_fuel_tif"))?;
    let tiff = raster::open(&bytes)?;
    let epsg_num = parse_epsg_u32(manifest_crs)?;
    check_declared_crs(tiff.geokeys(), epsg_num)?;
    let lvl = tiff
        .levels()
        .first()
        .ok_or_else(|| ref_at(REF_158, "geo.disk.fuel_no_levels"))?;
    if lvl.samples != 1 {
        return Err(ref_at(REF_158, "geo.disk.fuel_multiband"));
    }
    let band = tiff.read_window(0, 0, 0, lvl.width, lvl.height)?;
    let codes = band_to_u16_vec(&band)?;
    let pixel_m = lvl.pixel_size[0].abs();
    if !pixel_m.is_finite() || pixel_m <= 0.0 {
        return Err(ref_at(REF_158, "geo.disk.fuel_pixel_size"));
    }
    let native_support_dm = (pixel_m * 10.0).round().clamp(1.0, f64::from(u16::MAX)) as u16;
    Ok(Some(FuelGridInput {
        product_id: "fbfm40".to_owned(),
        native_support_dm,
        horizontal_rmse_mm: None,
        width: lvl.width,
        height: lvl.height,
        origin_x_m: lvl.origin[0],
        origin_y_m: lvl.origin[1],
        pixel_m,
        codes,
    }))
}

fn load_optional_unit_landings(
    source_dir: &Path,
    out: &mut BTreeMap<UnitId, [i64; 2]>,
) -> Result<bool, Refusal> {
    let path = source_dir.join("unit_landings.csv");
    if !path.is_file() {
        return Ok(false);
    }
    let raw = fs::read(&path).map_err(|_| ref_at(REF_267, "geo.disk.missing_landings_csv"))?;
    let (hdr, rows) = parse_rfc4180_csv(&raw)?;
    if hdr.len() != 3 || hdr[0] != "unit_id" || hdr[1] != "x_mm" || hdr[2] != "y_mm" {
        return Err(ref_at(REF_218, "geo.disk.bad_landings_csv_header"));
    }
    for row in rows {
        if row.len() != 3 {
            return Err(ref_at(REF_218, "geo.disk.bad_landings_csv_row"));
        }
        let uid: u32 = row[0]
            .parse()
            .map_err(|_| ref_at(REF_218, "geo.disk.bad_landing_unit_id"))?;
        let x: i64 = row[1]
            .parse()
            .map_err(|_| ref_at(REF_218, "geo.disk.bad_landing_x"))?;
        let y: i64 = row[2]
            .parse()
            .map_err(|_| ref_at(REF_218, "geo.disk.bad_landing_y"))?;
        out.insert(UnitId(uid), [x, y]);
    }
    Ok(true)
}

/// Load stage 6–9 inputs (DEM GeoTIFF/COG rasters, sparse 10 m tiles, road & hydro polylines,
/// openings CSVs, eco-subsections, FBFM40 fuel grid, unit landings, and `--terrain-subgrid`)
/// from `--source-dir` for `fforest-ingest landbase compile --producer fforest-geo`.
pub fn load_geo_stage6_to_9_inputs_from_dir(
    source_dir: &Path,
    lbsrc: &Lbsrc,
    subgrid: &[String],
    opts: &GeoCompileOptions,
) -> Result<LoadedGeoStage6To9, Refusal> {
    let manifest_crs = EpsgCode::new(lbsrc.grid.crs.0.clone());
    let mut inputs = GeoStage6To9Inputs {
        subgrid_smz: subgrid.iter().any(|t| t == "smz"),
        subgrid_cable: subgrid.iter().any(|t| t == "cable"),
        ..GeoStage6To9Inputs::default()
    };
    let mut extra_cas_roots = BTreeMap::new();
    let mut has_stage6_to_9 = inputs.subgrid_smz
        || inputs.subgrid_cable
        || !lbsrc.editions.is_empty()
        || !lbsrc.road_classes.is_empty()
        || !lbsrc.market_nodes.is_empty();

    for src in &lbsrc.sources {
        match src.role {
            LbsrcRole::Dem => {
                let crs_code = read_crs_hint(source_dir, &src.source_id, &lbsrc.grid.crs.0)?;
                if let Some(tif_path) = find_tif_path(source_dir, &src.source_id) {
                    let (dem_in, cas_root) =
                        load_dem_geotiff(&tif_path, src, lbsrc, crs_code.clone())?;
                    extra_cas_roots.insert(src.source_id.clone(), cas_root);
                    if dem_in.native_support_dm <= 150 {
                        inputs.dem_10m_tiles.insert(TileId { y: 0, x: 0 }, dem_in);
                    } else {
                        inputs.dem_30m = Some(dem_in);
                    }
                    has_stage6_to_9 = true;
                }
                let tile_prefix = format!("{}.tile_", src.source_id);
                if let Ok(entries) = fs::read_dir(source_dir) {
                    let mut tile_files: Vec<(TileId, PathBuf)> = Vec::new();
                    for entry in entries.flatten() {
                        let name = entry.file_name();
                        let Some(name_s) = name.to_str() else {
                            continue;
                        };
                        if let Some(tid) = parse_tile_suffix(name_s, &tile_prefix) {
                            tile_files.push((tid, entry.path()));
                        }
                    }
                    tile_files.sort_by_key(|(tid, _)| *tid);
                    for (tid, path) in tile_files {
                        let (dem_in, cas_root) =
                            load_dem_geotiff(&path, src, lbsrc, crs_code.clone())?;
                        extra_cas_roots.entry(src.source_id.clone()).or_insert(cas_root);
                        inputs.dem_10m_tiles.insert(tid, dem_in);
                        has_stage6_to_9 = true;
                    }
                }
            }
            LbsrcRole::Road => {
                if let Some(cas_root) = load_road_source(
                    source_dir,
                    src,
                    lbsrc,
                    &manifest_crs,
                    opts,
                    &mut inputs.roads,
                )? {
                    extra_cas_roots.insert(src.source_id.clone(), cas_root);
                    has_stage6_to_9 = true;
                }
            }
            LbsrcRole::Hydro => {
                if let Some(cas_root) = load_hydro_source(
                    source_dir,
                    src,
                    lbsrc,
                    &manifest_crs,
                    opts,
                    &mut inputs.hydro,
                )? {
                    extra_cas_roots.insert(src.source_id.clone(), cas_root);
                    inputs.hydro_product_id = Some(src.source_id.clone());
                    has_stage6_to_9 = true;
                }
            }
            LbsrcRole::OpeningOwner
            | LbsrcRole::OpeningHarvestNotice
            | LbsrcRole::OpeningLcms
            | LbsrcRole::OpeningLandfire => {
                if load_openings_csv(
                    source_dir,
                    src,
                    &mut inputs.openings,
                    &mut inputs.external_openings,
                )? {
                    has_stage6_to_9 = true;
                }
            }
            LbsrcRole::Eco => {
                if let Some(cas_root) =
                    load_eco_csv(source_dir, src, &mut inputs.eco_subsections)?
                {
                    extra_cas_roots.insert(src.source_id.clone(), cas_root);
                    has_stage6_to_9 = true;
                }
            }
            LbsrcRole::Stand | LbsrcRole::Parcel | LbsrcRole::Smz | LbsrcRole::Soil => {}
        }
    }

    if let Some(fuel) = load_optional_fuel_grid(source_dir, &manifest_crs)? {
        inputs.fbfm40_grid = Some(fuel);
        has_stage6_to_9 = true;
    }
    if load_optional_unit_landings(source_dir, &mut inputs.unit_landings)? {
        has_stage6_to_9 = true;
    }

    Ok(LoadedGeoStage6To9 {
        inputs,
        has_stage6_to_9,
        extra_cas_roots,
    })
}
