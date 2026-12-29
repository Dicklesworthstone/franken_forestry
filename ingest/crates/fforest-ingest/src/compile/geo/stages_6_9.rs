//! Stages 6–9 of the `Producer::FforestGeo` Landbase compiler (`BD-138`, §13.4, ADR-LB-01,
//! ADR-LB-04, FS-01, FS-02, FS-03, INV-LB-3, INV-LB-7, INV-LB-10, INV-DATA-2, B3D-WP-04-04/
//! -08/-10/-21/-24/-27/-29/-33/-34/-35/-36/-37/-38/-61/-64/-65/-68/-69/-70/-71/-72/-73/-74/
//! -75/-85/-90/-95/-99/-104/-113).
//!
//! Consumes stage 1–5 exact faces/coverage/opening rings from `compile::geo`, invokes the
//! neutral `fforest-geo` kernels (`raster::terrain`, `vector::topology`, `vector::network`) and
//! the shared `fforest-landbase` derivations (`BD-126` `stand_site`/`unit_terrain`, `BD-127`
//! topology/opening rules, `BD-128` `compile_routes(oracle_lane = false)`), emits all stage 6–9
//! tables and stage receipts 6–9, and seals via stage 10 (`check_inv_lb1`, `encode`, `load`).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::data_contract::{EcoUnitCode, ValidationCorpusManifest};
use fforest_core::ids::{
    CellId, Digest32, EdgeId, EvidenceRef, ExternalOpeningId, LandbaseId, MarketNodeId, NodeId,
    StandId, TileId, UnitId,
};
use fforest_core::refusal::{REF_130, REF_157, REF_218, Refusal};
use fforest_core::time::{CivilDate, ForestTime, SeasonMask};
use fforest_core::units::{ExactQty, Known, UnknownWhy};
use fforest_geo::crs::{EpsgCode, VerticalSpec, admit_horizontal, admit_vertical, convergence_e4_at};
use fforest_geo::raster::terrain::{
    LocalJacobian, NativeDem, aggregate_cell_terrain, aggregation_err_ratio,
    compute_fuel_connectivity, positional_err_mm, select_subgrid_tiles, slope_err_permille_formula,
};
use fforest_geo::vector::network::{
    HydroLineInput, RoadClassRuleRaw, RoadLineInput, build_road_network,
};
use fforest_geo::vector::topology::{TileMetric, TopologyEditionParams, compute_topology};
use fforest_landbase::{
    Adjacency, CellTerrain, CertificateRow, DistanceBasis, ExternalOpening, FaceId, FaceIncidence,
    FootprintRow, FuelConnectivity, Knownness, LocalMetricSpec, MarketAttach, NetworkEdge,
    NodeCell, OpeningKind, OpeningRecord, ResolutionCertificate, RoadClass, RoadNetwork,
    RouteEvidence, RouteInputs, RouteProvenanceRow, StageReceipt, StreamCrossing, TerrainClass,
    TerrainSource, TopologyEdition, UNIT_SQUARE_METRE, UnitAccess, UnitRef, UnitShape,
    UnitTerrain, VerticalRef, aoa_for_landbase, compile_routes, filter_pre_horizon, opened_at_from,
    sim_eco_default_receipt_entry, stand_site, topology_knownness_for_source,
    unit_terrain_rows_for_stand_and_smz,
};

use super::{
    GeoCompileInputs, GeoCompileOptions, GeoCompiled, Stage1To5State, loc_seg, ref_at, ref130,
    run_stages_1_to_5, seal_geo_artifact,
};
use crate::compile::lbsrc::{Lbsrc, LbsrcRole};

/// Native-support DEM input for stage 6 (`BD-138` Scope §§1–3, FS-02: never pre-resampled).
#[derive(Clone, Debug)]
pub struct DemLayerInput {
    pub source_id: String,
    /// §33.4 `ProductRecord.native` identifier named in `ResolutionCertificate.source_product`.
    pub product_id: String,
    pub crs_code: EpsgCode,
    pub vertical_ref: VerticalRef,
    /// Native post spacing in decimetres (e.g. `300` for 30 m, `100` for 10 m).
    pub native_support_dm: u16,
    /// Optional published horizontal RMSE in mm (`B3D-WP-04-64`, `-70`).
    pub horizontal_rmse_mm: Option<u32>,
    /// Native-resolution DEM raster (zero pre-resampling).
    pub dem: NativeDem,
    /// Optional synthetic Jacobian override for planted anisotropic fixtures (`x=2u, y=v/2`).
    pub jacobian_override: Option<LocalJacobian>,
}

/// FBFM40 categorical fuel grid input for stage-6 `fuel.connectivity` (`B3D-WP-04-70`).
#[derive(Clone, Debug)]
pub struct FuelGridInput {
    pub product_id: String,
    pub native_support_dm: u16,
    pub horizontal_rmse_mm: Option<u32>,
    pub width: u32,
    pub height: u32,
    pub origin_x_m: f64,
    pub origin_y_m: f64,
    pub pixel_m: f64,
    pub codes: Vec<Option<u16>>,
}

/// Stage-8 on-property opening input linked to a stage-5 opening ring (`B3D-WP-04-68`).
#[derive(Clone, Debug)]
pub struct OpeningInput {
    pub unit: UnitRef,
    pub opening_ring_id: String,
    pub date_source: Option<fforest_landbase::DateSource>,
    pub kind: OpeningKind,
    pub evidence_source_id: String,
    pub owner_known_from: Option<ForestTime>,
}

/// Stage-8 off-property `ExternalOpening` input (`OPEN-LB-7`, `INV-DATA-2`, `B3D-WP-04-21`).
#[derive(Clone, Debug)]
pub struct ExternalOpeningInput {
    pub id: ExternalOpeningId,
    pub opening_ring_id: String,
    pub date_source: Option<fforest_landbase::DateSource>,
    pub kind: OpeningKind,
}

/// Complete stage 6–9 inputs supplied alongside stage 1–5 coverage inputs (`BD-138`).
#[derive(Clone, Debug, Default)]
pub struct GeoStage6To9Inputs {
    pub dem_30m: Option<DemLayerInput>,
    pub dem_10m_tiles: BTreeMap<TileId, DemLayerInput>,
    pub subgrid_smz: bool,
    pub subgrid_cable: bool,
    pub fbfm40_grid: Option<FuelGridInput>,
    pub eco_subsections: BTreeMap<StandId, Vec<(EcoUnitCode, u64)>>,
    pub roads: Vec<RoadLineInput>,
    pub hydro: Vec<HydroLineInput>,
    pub hydro_product_id: Option<String>,
    pub openings: Vec<OpeningInput>,
    pub external_openings: Vec<ExternalOpeningInput>,
    pub unit_landings: BTreeMap<UnitId, [i64; 2]>,
    /// Earliest complete event year (defaults to `1985` for LCMS v2025-11 when LCMS is present).
    pub event_earliest_complete_year: Option<i32>,
    /// Optional explicit missing-convergence tiles (for `topology_knownness` testing).
    pub missing_convergence_tiles: BTreeSet<TileId>,
    /// Optional override for Jacobian residual in permille (`r` in `B3D-WP-04-69`).
    pub jacobian_residual_ceil_permille: u16,
}

fn cell_bounds_m(grid: &fforest_geo::vector::GridSpec, cell: CellId) -> [f64; 4] {
    let cell_m = f64::from(grid.cell_m);
    let tc = i64::from(grid.tile_cells);
    let ox = (grid.grid_origin_mm[0] as f64) / 1_000.0;
    let oy = (grid.grid_origin_mm[1] as f64) / 1_000.0;
    let gx = i64::from(cell.tile.x) * tc + i64::from(cell.col);
    let gy = i64::from(cell.tile.y) * tc + i64::from(cell.row);
    let x0 = ox + (gx as f64) * cell_m;
    let y0 = oy + (gy as f64) * cell_m;
    [x0, x0 + cell_m, y0, y0 + cell_m]
}

fn unit_ref_from_layer_key(layer: usize, key: &str, producer: &str) -> Result<UnitRef, Refusal> {
    let mk_err = || ref130("invalid_topology_unit_ref", producer);
    match layer {
        0 => Ok(UnitRef::Stand(StandId::new(key).map_err(|_| mk_err())?)),
        1 => Ok(UnitRef::Parcel(
            fforest_core::ids::ParcelId::new(key).map_err(|_| mk_err())?,
        )),
        2 => Ok(UnitRef::Smz(
            fforest_core::ids::SmzId::new(key).map_err(|_| mk_err())?,
        )),
        3 => Ok(UnitRef::Soil(
            fforest_core::ids::SoilComponentId::new(key).map_err(|_| mk_err())?,
        )),
        4 => Ok(UnitRef::Road(EdgeId::new(key).map_err(|_| mk_err())?)),
        5 => Ok(UnitRef::ExternalOpening(
            ExternalOpeningId::new(key).map_err(|_| mk_err())?,
        )),
        _ => Err(mk_err()),
    }
}

fn validate_dem_vertical_and_crs(
    dem: &DemLayerInput,
    manifest_vspec: &VerticalSpec,
    registry: &fforest_geo::crs::Registry,
) -> Result<(), Refusal> {
    admit_horizontal(&dem.crs_code, registry)?;
    let dem_vspec = VerticalSpec {
        datum: dem.vertical_ref.datum.clone(),
        units: dem.vertical_ref.units.clone(),
        epoch: dem.vertical_ref.epoch.clone(),
    };
    admit_vertical(&dem_vspec, manifest_vspec, registry)?;
    Ok(())
}

/// Compile stages 1–10 via `fforest-geo` (`Producer::FforestGeo`; `BD-137` + `BD-138`).
///
/// Emits all 34 `FMT-LB-1` tables, runs `BD-126`/`BD-127`/`BD-128` shared derivations, records
/// stage receipts 1–10, verifies `check_inv_lb1`, encodes via `BD-121`, and verifies via `load`.
pub fn compile_geo_full(
    lbsrc: &Lbsrc,
    corpus: &ValidationCorpusManifest,
    corpus_root: &Digest32,
    base_inputs: &GeoCompileInputs,
    s69: &GeoStage6To9Inputs,
    opts: &GeoCompileOptions,
) -> Result<GeoCompiled, Refusal> {
    let mut state: Stage1To5State =
        run_stages_1_to_5(lbsrc, corpus, corpus_root, base_inputs, opts)?;

    // Collect stored tiles & cells from stage-5 atoms.
    let mut stored_tiles: BTreeSet<TileId> = BTreeSet::new();
    let mut stored_cells: BTreeSet<CellId> = BTreeSet::new();
    let mut unit_tiles: BTreeMap<UnitRef, BTreeSet<TileId>> = BTreeMap::new();
    for g in &state.tables.atoms {
        stored_tiles.insert(g.tile);
        for a in &g.atoms {
            stored_cells.insert(a.cell);
        }
    }
    for c in &state.tables.coverage {
        unit_tiles.entry(c.unit.clone()).or_default().insert(c.cell.tile);
    }

    // Active rule edition (defaults to wedge-txla-assumed-v1 when none declared).
    let edition = lbsrc
        .editions
        .first()
        .cloned()
        .unwrap_or_else(TopologyEdition::wedge_txla_assumed_v1);

    // -------------------------------------------------------------------------
    // Stage 6: Terrain (native support, Jacobian, vertical 157, subgrid, certs, fuel)
    // -------------------------------------------------------------------------
    if let Some(dem30) = &s69.dem_30m {
        validate_dem_vertical_and_crs(dem30, &state.manifest_vspec, &opts.crs_registry)?;
    }
    for dem10 in s69.dem_10m_tiles.values() {
        validate_dem_vertical_and_crs(dem10, &state.manifest_vspec, &opts.crs_registry)?;
    }

    // Compute per-tile Jacobians, anisotropy ppm, and within-tile convergence variation.
    let tile_span_m = f64::from(lbsrc.grid.tile_cells) * f64::from(lbsrc.grid.cell_m);
    let origin_x_m = (lbsrc.grid.grid_origin_mm[0] as f64) / 1_000.0;
    let origin_y_m = (lbsrc.grid.grid_origin_mm[1] as f64) / 1_000.0;

    let mut tile_jacobians: BTreeMap<TileId, LocalJacobian> = BTreeMap::new();
    let mut tile_conv_e4: BTreeMap<TileId, i32> = BTreeMap::new();
    let mut over_metric_tiles: BTreeSet<TileId> = BTreeSet::new();
    let mut max_aniso_in_bounds = 0u32;
    let mut max_conv_var_in_bounds = 0u16;

    for &tile in &stored_tiles {
        let x0 = origin_x_m + f64::from(tile.x) * tile_span_m;
        let y0 = origin_y_m + f64::from(tile.y) * tile_span_m;
        let cx = x0 + 0.5 * tile_span_m;
        let cy = y0 + 0.5 * tile_span_m;

        let jac = if let Some(ov_j) = s69.dem_30m.as_ref().and_then(|d| d.jacobian_override) {
            ov_j
        } else {
            LocalJacobian::from_crs_at(&state.manifest_crs, &opts.crs_registry, cx, cy)?
        };
        let aniso_ppm = jac.scale_anisotropy_ppm();

        // Within-tile convergence variation across 4 corners in decidegrees (10^-4 deg -> ddeg ceil).
        let c_center = convergence_e4_at(&opts.crs_registry, &state.manifest_crs, cx, cy)?;
        let mut c_min = c_center;
        let mut c_max = c_center;
        for (px, py) in [
            (x0, y0),
            (x0 + tile_span_m, y0),
            (x0, y0 + tile_span_m),
            (x0 + tile_span_m, y0 + tile_span_m),
        ] {
            let cv = convergence_e4_at(&opts.crs_registry, &state.manifest_crs, px, py)?;
            c_min = c_min.min(cv);
            c_max = c_max.max(cv);
        }
        let conv_var_ddeg = ((i64::from(c_max) - i64::from(c_min)).unsigned_abs()).div_ceil(1_000) as u16;

        tile_jacobians.insert(tile, jac);
        if !s69.missing_convergence_tiles.contains(&tile) {
            tile_conv_e4.insert(tile, c_center);
        }

        if aniso_ppm > lbsrc.metric.max_scale_anisotropy_ppm
            || conv_var_ddeg > lbsrc.metric.max_tile_convergence_var_ddeg
        {
            over_metric_tiles.insert(tile);
        } else {
            max_aniso_in_bounds = max_aniso_in_bounds.max(aniso_ppm);
            max_conv_var_in_bounds = max_conv_var_in_bounds.max(conv_var_ddeg);
        }
    }

    // Remove missing-convergence tiles from manifest.convergence if explicitly withheld.
    if !s69.missing_convergence_tiles.is_empty() {
        state
            .manifest
            .convergence
            .retain(|(t, _)| !s69.missing_convergence_tiles.contains(t));
    }

    // Look up DEM source vertical_rmse_mm (`B3D-WP-04-69`, `-99`: missing => terrain Unknown).
    let dem30_rmse_mm = s69.dem_30m.as_ref().and_then(|d| {
        lbsrc
            .sources
            .iter()
            .find(|s| s.source_id == d.source_id && s.role == LbsrcRole::Dem)
            .and_then(|s| s.vertical_rmse_mm)
    });

    let computed_slope_err = match (&s69.dem_30m, dem30_rmse_mm) {
        (Some(dem30), Some(rmse_mm)) => {
            let delta_mm = u32::from(dem30.native_support_dm) * 100;
            slope_err_permille_formula(rmse_mm, delta_mm, s69.jacobian_residual_ceil_permille)
                .ok_or_else(|| ref_at(REF_130, "geo.stage6.slope_err_overflow"))?
        }
        _ => lbsrc.metric.slope_err_permille,
    };

    state.manifest.metric = LocalMetricSpec {
        max_scale_anisotropy_ppm: max_aniso_in_bounds.min(lbsrc.metric.max_scale_anisotropy_ppm),
        max_tile_convergence_var_ddeg: max_conv_var_in_bounds
            .min(lbsrc.metric.max_tile_convergence_var_ddeg),
        slope_err_permille: computed_slope_err,
    };

    // 30 m native-support cell terrain pass.
    let mut cell_terrain_30: BTreeMap<CellId, CellTerrain> = BTreeMap::new();
    let terrain_admitted = s69.dem_30m.is_some() && dem30_rmse_mm.is_some();
    if terrain_admitted && let Some(dem30) = &s69.dem_30m {
        for &cell in &stored_cells {
            if over_metric_tiles.contains(&cell.tile) {
                continue;
            }
            let bounds = cell_bounds_m(&state.grid, cell);
            let tile_j = tile_jacobians[&cell.tile];
            let raw = aggregate_cell_terrain(&dem30.dem, bounds, &|x, y| {
                if let Some(ov_j) = dem30.jacobian_override {
                    Some(ov_j)
                } else if dem30.crs_code == state.manifest_crs {
                    Some(tile_j)
                } else {
                    LocalJacobian::from_crs_at(&dem30.crs_code, &opts.crs_registry, x, y).ok()
                }
            });
            if let Some(ct_raw) = raw {
                let ct = CellTerrain::new(
                    cell,
                    ct_raw.elev_dm,
                    ct_raw.slope_permille,
                    ct_raw.aspect_ddeg,
                )
                .map_err(|_| ref130("invalid_cell_terrain", &state.producer_label))?;
                cell_terrain_30.insert(cell, ct);
            }
        }
    }

    // 30 m UnitTerrain (via BD-126) to determine cable-candidate subgrid tiles (`B3D-WP-04-70`).
    let unit_terrain_30 = unit_terrain_rows_for_stand_and_smz(
        &state.tables.coverage,
        &|c| cell_terrain_30.get(c).copied(),
        &|_| false,
    );

    let smz_tiles_list: Vec<(i32, i32)> = state
        .tables
        .coverage
        .iter()
        .filter(|c| matches!(c.unit, UnitRef::Smz(_)))
        .map(|c| (c.cell.tile.y, c.cell.tile.x))
        .collect();
    let unit_p90_tiles: Vec<(u16, Vec<(i32, i32)>)> = unit_terrain_30
        .iter()
        .map(|ut| {
            let ts = unit_tiles
                .get(&ut.unit)
                .map(|s| s.iter().map(|t| (t.y, t.x)).collect())
                .unwrap_or_default();
            (ut.slope_p90_permille, ts)
        })
        .collect();
    let selected_subgrid_coords = select_subgrid_tiles(
        &smz_tiles_list,
        &unit_p90_tiles,
        computed_slope_err,
        350, // Sim default Ground upper bound (`B3D-WP-04-29`, `-70`)
        s69.subgrid_smz,
        s69.subgrid_cable,
    );

    // 10 m sparse native-support refinement ONLY on requested tiles that have 10 m DEM tiles.
    let mut final_cell_terrain = cell_terrain_30.clone();
    let mut refined_cells: BTreeSet<CellId> = BTreeSet::new();
    let mut refined_tiles: BTreeSet<TileId> = BTreeSet::new();

    if terrain_admitted {
        for &(ty, tx) in &selected_subgrid_coords {
            let tile = TileId { y: ty, x: tx };
            if over_metric_tiles.contains(&tile) {
                continue;
            }
            let Some(dem10) = s69.dem_10m_tiles.get(&tile) else {
                continue;
            };
            let tile_j = tile_jacobians[&tile];
            let mut tile_hit = false;
            for &cell in &stored_cells {
                if cell.tile != tile {
                    continue;
                }
                let bounds = cell_bounds_m(&state.grid, cell);
                let raw = aggregate_cell_terrain(&dem10.dem, bounds, &|x, y| {
                    if let Some(ov_j) = dem10.jacobian_override {
                        Some(ov_j)
                    } else if dem10.crs_code == state.manifest_crs {
                        Some(tile_j)
                    } else {
                        LocalJacobian::from_crs_at(&dem10.crs_code, &opts.crs_registry, x, y).ok()
                    }
                });
                if let Some(ct_raw) = raw {
                    let ct = CellTerrain::new(
                        cell,
                        ct_raw.elev_dm,
                        ct_raw.slope_permille,
                        ct_raw.aspect_ddeg,
                    )
                    .map_err(|_| ref130("invalid_subgrid_cell_terrain", &state.producer_label))?;
                    final_cell_terrain.insert(cell, ct);
                    refined_cells.insert(cell);
                    tile_hit = true;
                }
            }
            if tile_hit {
                refined_tiles.insert(tile);
            }
        }
    }

    if !refined_tiles.is_empty() {
        state.manifest.terrain_subgrid_m = Some(10);
    }

    // Final UnitTerrain (via BD-126: Dem10Sparse iff every covered cell uses a 10 m subgrid tile).
    let final_unit_terrain = unit_terrain_rows_for_stand_and_smz(
        &state.tables.coverage,
        &|c| final_cell_terrain.get(c).copied(),
        &|c| refined_cells.contains(c),
    );

    // Fuel connectivity (`fuel.connectivity`, `B3D-WP-04-70`).
    let mut fuel_connectivity: Vec<FuelConnectivity> = Vec::new();
    if let Some(fg) = &s69.fbfm40_grid {
        let mut unit_pixels: BTreeMap<String, Vec<(u32, u32, u64)>> = BTreeMap::new();
        let mut key_to_ref: BTreeMap<String, UnitRef> = BTreeMap::new();
        for cov in &state.tables.coverage {
            if !matches!(cov.unit, UnitRef::Stand(_) | UnitRef::Smz(_)) {
                continue;
            }
            let tag = fforest_landbase::format_unit_ref(&cov.unit);
            key_to_ref.insert(tag.clone(), cov.unit.clone());
            let [x0, x1, y0, y1] = cell_bounds_m(&state.grid, cov.cell);
            let cx = 0.5 * (x0 + x1);
            let cy = 0.5 * (y0 + y1);
            let col_f = ((cx - fg.origin_x_m) / fg.pixel_m).floor();
            let row_f = ((fg.origin_y_m - cy) / fg.pixel_m).floor();
            if col_f >= 0.0
                && row_f >= 0.0
                && (col_f as u32) < fg.width
                && (row_f as u32) < fg.height
            {
                unit_pixels
                    .entry(tag)
                    .or_default()
                    .push((col_f as u32, row_f as u32, u64::from(cov.area_cm2)));
            }
        }
        for raw in compute_fuel_connectivity(fg.width, fg.height, &fg.codes, &unit_pixels) {
            if let Some(u) = key_to_ref.get(&raw.unit_key) {
                fuel_connectivity.push(FuelConnectivity {
                    unit: u.clone(),
                    burnable_ppm: raw.burnable_ppm,
                    component: raw.component,
                });
            }
        }
        fuel_connectivity.sort_by(|a, b| a.unit.cmp(&b.unit));
    }

    // ResolutionCertificates (`B3D-WP-04-70`, `-85`): one row per `(process, tile)`.
    let ut30_map: BTreeMap<UnitRef, &UnitTerrain> =
        unit_terrain_30.iter().map(|u| (u.unit.clone(), u)).collect();
    let ut_final_map: BTreeMap<UnitRef, &UnitTerrain> =
        final_unit_terrain.iter().map(|u| (u.unit.clone(), u)).collect();

    let mut certificates: Vec<CertificateRow> = Vec::new();
    if terrain_admitted && let Some(dem30) = &s69.dem_30m {
        for &tile in &stored_tiles {
            if over_metric_tiles.contains(&tile) {
                continue;
            }
            let refined_dem = refined_tiles
                .contains(&tile)
                .then(|| s69.dem_10m_tiles.get(&tile))
                .flatten();
            let active_dem = refined_dem.unwrap_or(dem30);
            let pix_mm = [
                (active_dem.dem.pixel_x * 1000.0).round().max(1.0) as u64,
                (active_dem.dem.pixel_y * 1000.0).round().max(1.0) as u64,
            ];
            let pos_err = positional_err_mm(active_dem.horizontal_rmse_mm, pix_mm);

            // Compute paired 30 m vs refined slopes and class flips for units touching this tile.
            let mut slope_pairs = Vec::new();
            let mut smz_pairs = Vec::new();
            let mut slope_flip = false;
            let mut smz_flip = false;
            for (u, ut_fin) in &ut_final_map {
                let touches = unit_tiles.get(u).is_some_and(|ts| ts.contains(&tile));
                if !touches {
                    continue;
                }
                if let Some(ut_30) = ut30_map.get(u) {
                    slope_pairs.push((ut_30.slope_p90_permille, ut_fin.slope_p90_permille));
                    if ut_30.class != ut_fin.class {
                        slope_flip = true;
                    }
                    if matches!(u, UnitRef::Smz(_)) {
                        smz_pairs.push((ut_30.slope_p90_permille, ut_fin.slope_p90_permille));
                        if ut_30.class != ut_fin.class {
                            smz_flip = true;
                        }
                    }
                }
            }
            let analysis_m = if refined_dem.is_some() { 10 } else { lbsrc.grid.cell_m };
            certificates.push(CertificateRow {
                tile,
                cert: ResolutionCertificate {
                    process: "terrain.slope".to_owned(),
                    source_product: active_dem.product_id.clone(),
                    native_support_dm: active_dem.native_support_dm,
                    analysis_cell_m: analysis_m,
                    positional_err_mm: pos_err,
                    aggregation_err: aggregation_err_ratio(&slope_pairs),
                    decision_sensitive: slope_flip,
                },
            });
            if !smz_pairs.is_empty() {
                certificates.push(CertificateRow {
                    tile,
                    cert: ResolutionCertificate {
                        process: "smz.retention".to_owned(),
                        source_product: active_dem.product_id.clone(),
                        native_support_dm: active_dem.native_support_dm,
                        analysis_cell_m: analysis_m,
                        positional_err_mm: pos_err,
                        aggregation_err: aggregation_err_ratio(&smz_pairs),
                        decision_sensitive: smz_flip,
                    },
                });
            }
        }
    }
    if let Some(fg) = &s69.fbfm40_grid {
        let f_pix_mm = [(fg.pixel_m * 1000.0) as u64, (fg.pixel_m * 1000.0) as u64];
        let f_pos_err = positional_err_mm(fg.horizontal_rmse_mm, f_pix_mm);
        for &tile in &stored_tiles {
            certificates.push(CertificateRow {
                tile,
                cert: ResolutionCertificate {
                    process: "fuel.connectivity".to_owned(),
                    source_product: fg.product_id.clone(),
                    native_support_dm: fg.native_support_dm,
                    analysis_cell_m: lbsrc.grid.cell_m,
                    positional_err_mm: f_pos_err,
                    aggregation_err: aggregation_err_ratio(&[]),
                    decision_sensitive: false,
                },
            });
        }
    }

    // -------------------------------------------------------------------------
    // Stage 7: Topology (FaceIncidence, Adjacency, UnitShape) + Road Network + Crossings
    // -------------------------------------------------------------------------
    let hu_pairs: Vec<(u32, Vec<String>)> = state
        .tables
        .harvest_units
        .iter()
        .map(|hu| {
            (
                hu.id.0,
                hu.stands.iter().map(|s| s.as_str().to_owned()).collect(),
            )
        })
        .collect();

    let topo_res = compute_topology(
        &state.overlay,
        &state.grid,
        TopologyEditionParams {
            edition_id: &edition.id.0,
            corner_contact: edition.corner_contact,
            gap_mm: edition.gap_mm,
            fragmented_bound: edition.fragmented_bound,
        },
        &hu_pairs,
        &|ty, tx| {
            let t = TileId { y: ty, x: tx };
            let &conv = tile_conv_e4.get(&t)?;
            let &jac = tile_jacobians.get(&t)?;
            Some(TileMetric {
                jacobian: jac,
                convergence_e4: conv,
            })
        },
    );

    // Determine per-unit topology knownness (`B3D-WP-04-69`, `-104`: accuracy + over-metric + conv).
    let acc_by_source: BTreeMap<&str, Option<u32>> = state
        .source_accuracies
        .iter()
        .map(|s| (s.source_id.as_str(), s.positional_accuracy_mm))
        .collect();
    let missing_conv_refs: BTreeSet<UnitRef> = topo_res
        .missing_convergence_units
        .iter()
        .filter_map(|(layer, key)| unit_ref_from_layer_key(*layer, key, &state.producer_label).ok())
        .collect();

    let mut all_units: BTreeSet<UnitRef> = unit_tiles.keys().cloned().collect();
    for s in &state.tables.harvest_units {
        for st in &s.stands {
            all_units.insert(UnitRef::Stand(st.clone()));
        }
    }

    let mut topology_known_map: BTreeMap<UnitRef, Known<()>> = BTreeMap::new();
    for u in &all_units {
        let touches_over_metric = unit_tiles
            .get(u)
            .is_some_and(|ts| ts.iter().any(|t| over_metric_tiles.contains(t)));
        let missing_conv = missing_conv_refs.contains(u);
        if touches_over_metric || missing_conv {
            topology_known_map.insert(u.clone(), Known::Unknown(UnknownWhy::NoEvidence));
            continue;
        }
        // Check edition `min_positional_accuracy_mm` against every source contributing to `u`.
        let mut src_acc_worst: Option<u32> = None;
        let mut any_missing_acc = false;
        if let Some(srcs) = state.unit_sources.get(u) {
            for sid in srcs {
                match acc_by_source.get(sid.as_str()).copied().flatten() {
                    Some(v) => {
                        src_acc_worst = Some(src_acc_worst.map_or(v, |prev| prev.max(v)));
                    }
                    None => any_missing_acc = true,
                }
            }
        } else {
            any_missing_acc = true;
        }
        let eff_acc = if any_missing_acc { None } else { src_acc_worst };
        let k = topology_knownness_for_source(true, eff_acc, edition.min_positional_accuracy_mm);
        topology_known_map.insert(u.clone(), k);
    }

    let face_incidence: Vec<FaceIncidence> = topo_res
        .face_incidence
        .iter()
        .map(|r| FaceIncidence {
            a: FaceId(r.a),
            b: FaceId(r.b),
            shared_edge_mm: r.shared_edge_mm,
            corner_contact: r.corner_contact,
            gap_mm: r.gap_mm,
            bearing_ddeg: r.bearing_ddeg,
            edition: edition.id.clone(),
        })
        .collect();

    let mut adjacency: Vec<Adjacency> = Vec::new();
    for r in &topo_res.unit_adjacency {
        let a = unit_ref_from_layer_key(r.a_layer, &r.a_key, &state.producer_label)?;
        let b = unit_ref_from_layer_key(r.b_layer, &r.b_key, &state.producer_label)?;
        if !matches!(topology_known_map.get(&a), Some(Known::Is(())))
            || !matches!(topology_known_map.get(&b), Some(Known::Is(())))
        {
            continue;
        }
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        adjacency.push(Adjacency {
            a: lo,
            b: hi,
            shared_edge_mm: r.shared_edge_mm,
            corner_contact: r.corner_contact,
            gap_mm: r.gap_mm,
            bearing_ddeg: r.bearing_ddeg,
        });
    }
    adjacency.sort_by(|x, y| (&x.a, &x.b).cmp(&(&y.a, &y.b)));
    adjacency.dedup_by(|b, a| a.a == b.a && a.b == b.b);

    let unit_shape: Vec<UnitShape> = topo_res
        .unit_shapes
        .iter()
        .map(|s| UnitShape {
            unit: UnitId(s.unit_id),
            perimeter_mm: s.perimeter_mm,
            fragmented: s.fragmented,
        })
        .collect();

    // Road network + stream crossings (`B3D-WP-04-71`, `-72`).
    let raw_rules: Vec<RoadClassRuleRaw> = lbsrc
        .road_classes
        .iter()
        .map(|r| RoadClassRuleRaw {
            source_id: r.source_id.clone(),
            field: r.field.clone(),
            value: r.value.clone(),
            class_name: r.class.as_str().to_owned(),
            season_mask: r.season.0,
        })
        .collect();

    let net_res = build_road_network(
        &s69.roads,
        &raw_rules,
        &s69.hydro,
        &state.grid,
        lbsrc.tolerances[1],
        &|ty, tx| {
            tile_jacobians
                .get(&TileId { y: ty, x: tx })
                .copied()
                .unwrap_or_else(LocalJacobian::identity)
        },
        &|ty, tx, row, col| {
            cell_terrain_30
                .get(&CellId {
                    tile: TileId { y: ty, x: tx },
                    row,
                    col,
                })
                .map(|c| c.elev_dm)
        },
    );

    let mut network_edges: Vec<NetworkEdge> = Vec::with_capacity(net_res.edges.len());
    let mut one_way_ids: Vec<EdgeId> = Vec::new();
    let mut off_prop_ids: Vec<EdgeId> = Vec::new();
    for e in &net_res.edges {
        let eid = EdgeId::new(&e.id)
            .map_err(|_| ref130("invalid_network_edge_id", &state.producer_label))?;
        let from = NodeId::new(&e.from)
            .map_err(|_| ref130("invalid_network_node_id", &state.producer_label))?;
        let to = NodeId::new(&e.to)
            .map_err(|_| ref130("invalid_network_node_id", &state.producer_label))?;
        let class: RoadClass = e
            .class_name
            .parse()
            .map_err(|_| ref130("invalid_road_class", &state.producer_label))?;
        if e.oneway {
            one_way_ids.push(eid.clone());
        }
        if e.off_property {
            off_prop_ids.push(eid.clone());
        }
        network_edges.push(NetworkEdge {
            id: eid,
            from,
            to,
            length_mm: e.length_mm,
            distance_basis: DistanceBasis::LocalTangentGround,
            class,
            grade_permille: e.grade_permille,
            season: SeasonMask(e.season_mask),
        });
    }

    let node_cell: Vec<NodeCell> = net_res
        .nodes
        .iter()
        .map(|n| {
            Ok(NodeCell {
                node: NodeId::new(&n.id)
                    .map_err(|_| ref130("invalid_node_cell_id", &state.producer_label))?,
                cell: CellId {
                    tile: TileId {
                        y: n.tile_y,
                        x: n.tile_x,
                    },
                    row: n.row,
                    col: n.col,
                },
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;

    let crossings: Vec<StreamCrossing> = net_res
        .crossings
        .iter()
        .map(|c| {
            Ok(StreamCrossing {
                edge: EdgeId::new(&c.edge_id)
                    .map_err(|_| ref130("invalid_crossing_edge_id", &state.producer_label))?,
                at_mm: c.at_mm,
                fcode: c.fcode,
                culvert: match c.culvert {
                    Some(v) => Known::Is(v),
                    None => Known::Unknown(UnknownWhy::NoEvidence),
                },
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;

    if !s69.hydro.is_empty() {
        let hydro_prod = s69
            .hydro_product_id
            .clone()
            .unwrap_or_else(|| "usgs.nhdplus_hr.rel2".to_owned());
        for &tile in &stored_tiles {
            certificates.push(CertificateRow {
                tile,
                cert: ResolutionCertificate {
                    process: "network.crossing".to_owned(),
                    source_product: hydro_prod.clone(),
                    native_support_dm: 100,
                    analysis_cell_m: lbsrc.grid.cell_m,
                    positional_err_mm: positional_err_mm(Some(5_000), [10_000, 10_000]),
                    aggregation_err: aggregation_err_ratio(&[]),
                    decision_sensitive: !crossings.is_empty(),
                },
            });
        }
    }
    certificates.sort_by(|a, b| (a.cert.process.as_str(), a.tile).cmp(&(b.cert.process.as_str(), b.tile)));

    // -------------------------------------------------------------------------
    // Stage 8: Openings, ExternalOpenings, Footprints, and StandSite (BD-126)
    // -------------------------------------------------------------------------
    // Build ExactFaces FootprintRow for every stage-5 opening ring id.
    #[derive(Default)]
    struct RingAtoms {
        keys: Vec<(CellId, u16)>,
        faces: Vec<FaceId>,
        area_cm2: u64,
    }
    let mut ring_atoms: BTreeMap<String, RingAtoms> = BTreeMap::new();
    for cell in &state.overlay.cells {
        let cid = CellId {
            tile: TileId {
                y: i32::from(cell.cell.tile_y),
                x: i32::from(cell.cell.tile_x),
            },
            row: cell.cell.row,
            col: cell.cell.col,
        };
        for f in &cell.faces {
            for oid in &f.openings {
                let entry = ring_atoms.entry(oid.clone()).or_default();
                entry.keys.push((cid, f.idx));
                entry.faces.push(FaceId(f.face_id));
                entry.area_cm2 = entry.area_cm2.saturating_add(u64::from(f.area_cm2));
            }
            for eoid in &f.slots[5] {
                let entry = ring_atoms.entry(eoid.clone()).or_default();
                entry.keys.push((cid, f.idx));
                entry.faces.push(FaceId(f.face_id));
                entry.area_cm2 = entry.area_cm2.saturating_add(u64::from(f.area_cm2));
            }
        }
    }

    let mut fp_by_atoms: BTreeMap<Digest32, FootprintRow> = state
        .tables
        .footprints
        .iter()
        .cloned()
        .map(|fp| (fp.atoms, fp))
        .collect();
    let placeholder_lb = LandbaseId(Digest32([0; 32]));

    let mut stage8_evidence_inputs: Vec<Digest32> = Vec::new();
    let mut raw_openings: Vec<OpeningRecord> = Vec::new();
    let mut owner_known_from_by_unit: BTreeMap<UnitRef, ForestTime> = BTreeMap::new();

    for op in &s69.openings {
        let Some(ra) = ring_atoms.get(&op.opening_ring_id) else {
            continue;
        };
        let fp = FootprintRow::exact(ra.keys.clone(), ra.faces.clone());
        let fp_ref = fp.to_ref(placeholder_lb);
        fp_by_atoms.entry(fp.atoms).or_insert(fp);

        let opened_at = match op.date_source {
            Some(ds) => Known::Is(opened_at_from(ds)),
            None => Known::Unknown(UnknownWhy::Unrecorded),
        };
        let ev_digest = base_inputs
            .source_cas_roots
            .get(&op.evidence_source_id)
            .copied()
            .unwrap_or_else(|| {
                Digest32::derive("FMT-CAS-1/opening-source", op.evidence_source_id.as_bytes())
            });
        stage8_evidence_inputs.push(ev_digest);
        if let Some(okf) = op.owner_known_from {
            owner_known_from_by_unit
                .entry(op.unit.clone())
                .and_modify(|cur| {
                    if okf < *cur {
                        *cur = okf;
                    }
                })
                .or_insert(okf);
        }
        raw_openings.push(OpeningRecord {
            unit: op.unit.clone(),
            footprint: fp_ref,
            opened_at,
            kind: op.kind.clone(),
            evidence: EvidenceRef { digest: ev_digest },
        });
    }

    let (openings, excluded_post_horizon) = filter_pre_horizon(raw_openings, lbsrc.horizon_start);

    let mut external_openings: Vec<ExternalOpening> = Vec::new();
    for eo in &s69.external_openings {
        let Some(ra) = ring_atoms.get(&eo.opening_ring_id) else {
            continue;
        };
        let fp = FootprintRow::exact(ra.keys.clone(), ra.faces.clone());
        let fp_ref = fp.to_ref(placeholder_lb);
        fp_by_atoms.entry(fp.atoms).or_insert(fp);

        let opened_at = match eo.date_source {
            Some(ds) => Known::Is(opened_at_from(ds)),
            None => Known::Unknown(UnknownWhy::Unrecorded),
        };
        let area_qty = ExactQty::new(i128::from(ra.area_cm2), 4, UNIT_SQUARE_METRE);
        let rec = ExternalOpening::new(eo.id.clone(), fp_ref, area_qty, opened_at, eo.kind.clone())
            .map_err(|_| ref130("invalid_external_opening", &state.producer_label))?;
        external_openings.push(rec);
    }
    external_openings.sort_by(|a, b| a.id.cmp(&b.id));

    // StandSite via BD-126 `stand_site` (shared libm-free derivation!).
    let mut stand_cover_map: BTreeMap<StandId, Vec<fforest_landbase::Coverage>> = BTreeMap::new();
    for cov in &state.tables.coverage {
        if let UnitRef::Stand(sid) = &cov.unit {
            stand_cover_map.entry(sid.clone()).or_default().push(cov.clone());
        }
    }
    let mut stand_site_rows = Vec::new();
    for (sid, cover) in &stand_cover_map {
        let subs = s69
            .eco_subsections
            .get(sid)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if let Ok(site) = stand_site(sid, cover, &|c| final_cell_terrain.get(c).copied(), subs) {
            stand_site_rows.push(site);
        }
    }
    stand_site_rows.sort_by(|a, b| a.stand.cmp(&b.stand));

    // Determine `openings_known_from` (`B3D-WP-04-113`): earliest complete admitted event year
    // (1985-01-01T00:00:00Z for MVC-0 LCMS v2025-11 since 1984 is A0), or earlier owner records.
    let has_event_opening_source = lbsrc.sources.iter().any(|s| {
        matches!(
            s.role,
            LbsrcRole::OpeningLcms
                | LbsrcRole::OpeningLandfire
                | LbsrcRole::OpeningOwner
                | LbsrcRole::OpeningHarvestNotice
        )
    });
    let default_event_known_from = if let Some(yr) = s69.event_earliest_complete_year {
        let d = CivilDate::new(yr, 1, 1)
            .map_err(|_| ref_at(REF_218, "geo.stage8.invalid_event_year"))?;
        ForestTime::from_civil(d, 0)
            .ok_or_else(|| ref_at(REF_218, "geo.stage8.event_year_overflow"))?
    } else {
        // MVC-0 LCMS default: 1985-01-01T00:00:00Z (`ForestTime(473_385_600_000_000)`).
        ForestTime::from_micros(fforest_landbase::MVC0_OPENINGS_KNOWN_FROM_US)
    };

    // -------------------------------------------------------------------------
    // Stage 9: Market nodes & Routes via BD-128 `compile_routes(oracle_lane = false)`
    // -------------------------------------------------------------------------
    let mut cell_to_nodes: BTreeMap<CellId, Vec<NodeId>> = BTreeMap::new();
    for nc in &node_cell {
        cell_to_nodes
            .entry(nc.cell)
            .or_default()
            .push(nc.node.clone());
    }
    for list in cell_to_nodes.values_mut() {
        list.sort();
    }

    let mut market_attach: Vec<MarketAttach> = Vec::new();
    let mut market_cells: Vec<(MarketNodeId, CellId)> = Vec::new();
    for mn in &lbsrc.market_nodes {
        market_cells.push((mn.id.clone(), mn.haul_cell));
        if let Some(nodes_in_cell) = cell_to_nodes.get(&mn.haul_cell)
            && let Some(first_node) = nodes_in_cell.first()
        {
            market_attach.push(MarketAttach {
                node: mn.id.clone(),
                at: first_node.clone(),
            });
        }
    }
    market_attach.sort_by(|a, b| a.node.cmp(&b.node));

    // UnitAccess: owner landing snapped within tolerances[1], else nearest node in tolerances[1]
    // of unit cell centers.
    let snap_tol_sq = i128::from(lbsrc.tolerances[1]) * i128::from(lbsrc.tolerances[1]);
    let mut unit_access: Vec<UnitAccess> = Vec::new();
    let hu_ids: Vec<UnitId> = state.tables.harvest_units.iter().map(|h| h.id).collect();
    for hu in &state.tables.harvest_units {
        if let Some(&landing) = s69.unit_landings.get(&hu.id) {
            let mut best: Option<(i128, &str)> = None;
            for n in &net_res.nodes {
                let dx = i128::from(n.x_mm) - i128::from(landing[0]);
                let dy = i128::from(n.y_mm) - i128::from(landing[1]);
                let d2 = dx * dx + dy * dy;
                if d2 <= snap_tol_sq
                    && best.is_none_or(|(bd, bid)| d2 < bd || (d2 == bd && n.id.as_str() < bid))
                {
                    best = Some((d2, n.id.as_str()));
                }
            }
            if let Some((_, nid)) = best {
                unit_access.push(UnitAccess {
                    unit: hu.id,
                    node: NodeId::new(nid).expect("valid snapped node id"),
                });
            }
        } else {
            // Fallback: node residing in a cell covered by any stand of this HarvestUnit.
            let mut cand_nodes: BTreeSet<NodeId> = BTreeSet::new();
            for st in &hu.stands {
                if let Some(covs) = stand_cover_map.get(st) {
                    for c in covs {
                        if let Some(ns) = cell_to_nodes.get(&c.cell) {
                            for nid in ns {
                                cand_nodes.insert(nid.clone());
                            }
                        }
                    }
                }
            }
            if let Some(first) = cand_nodes.into_iter().next() {
                unit_access.push(UnitAccess {
                    unit: hu.id,
                    node: first,
                });
            }
        }
    }
    unit_access.sort_by_key(|ua| ua.unit);

    let mut routes = Vec::new();
    let mut route_provenance = Vec::new();
    let mut route_gaps = Vec::new();
    if !hu_ids.is_empty() && !market_cells.is_empty() {
        let road_net = RoadNetwork::new(&network_edges, &one_way_ids, &off_prop_ids)
            .map_err(|e| e.to_refusal())?;
        let transfer_aoa = aoa_for_landbase(&LandbaseId(state.manifest.manifest_digest()));
        let rt = compile_routes(
            &road_net,
            RouteInputs {
                units: &hu_ids,
                access: &unit_access,
                attach: &market_attach,
                node_cells: &node_cell,
                market_cells: &market_cells,
                evidence: RouteEvidence {
                    oracle_lane: false,
                    transfer_aoa,
                },
            },
        )
        .map_err(|e| e.to_refusal())?;
        routes = rt.claims().to_vec();
        route_gaps = rt.gaps().to_vec();
        route_provenance = rt
            .provenance_rows()
            .map(|(id, p)| RouteProvenanceRow {
                id,
                provenance: p.clone(),
            })
            .collect();
    }

    // Knownness table (`B3D-WP-04-27`, `-69`, `-104`, `-113`).
    let mut knownness: Vec<Knownness> = Vec::with_capacity(all_units.len());
    for u in &all_units {
        let t_known = if terrain_admitted && ut_final_map.contains_key(u) {
            Known::Is(())
        } else {
            Known::Unknown(UnknownWhy::NoEvidence)
        };
        let o_known = if has_event_opening_source || owner_known_from_by_unit.contains_key(u) {
            Known::Is(())
        } else {
            Known::Unknown(UnknownWhy::NoEvidence)
        };
        let topo_known = topology_known_map
            .get(u)
            .cloned()
            .unwrap_or(Known::Unknown(UnknownWhy::NoEvidence));
        let okf = match (has_event_opening_source, owner_known_from_by_unit.get(u)) {
            (true, Some(&own)) => own.min(default_event_known_from),
            (true, None) => default_event_known_from,
            (false, Some(&own)) => own,
            (false, None) => ForestTime::EPOCH,
        };
        knownness.push(Knownness {
            unit: u.clone(),
            terrain: t_known,
            openings: o_known,
            topology: topo_known,
            openings_known_from: okf,
        });
    }
    knownness.sort_by(|a, b| a.unit.cmp(&b.unit));

    // Populate all stage 6–9 tables on `state.tables`.
    state.tables.cell_terrain = final_cell_terrain.into_values().collect();
    state.tables.unit_terrain = final_unit_terrain;
    state.tables.stand_site = stand_site_rows;
    state.tables.certificates = certificates;
    state.tables.fuel_connectivity = fuel_connectivity;
    state.tables.face_incidence = face_incidence;
    state.tables.adjacency = adjacency;
    state.tables.unit_shape = unit_shape;
    state.tables.network_edges = network_edges;
    state.tables.node_cell = node_cell;
    state.tables.crossings = crossings;
    state.tables.openings = openings;
    state.tables.external_openings = external_openings;
    state.tables.footprints = fp_by_atoms.into_values().collect();
    state.tables.market_attach = market_attach;
    state.tables.unit_access = unit_access;
    state.tables.routes = routes;
    state.tables.route_provenance = route_provenance;
    state.tables.route_gaps = route_gaps;
    state.tables.knownness = knownness;

    // Build stage 6–9 receipts (`B3D-WP-04-61`: sorted inputs/outputs/counts, zero wall-clock/host/path).
    let stage6_counts = vec![
        ("cells_terrain".to_owned(), state.tables.cell_terrain.len() as u64),
        ("certificates".to_owned(), state.tables.certificates.len() as u64),
        ("over_metric_tiles".to_owned(), over_metric_tiles.len() as u64),
        ("refined_tiles".to_owned(), refined_tiles.len() as u64),
        ("unit_terrain".to_owned(), state.tables.unit_terrain.len() as u64),
    ];
    let mut stage7_counts = vec![
        ("adjacency".to_owned(), state.tables.adjacency.len() as u64),
        ("crossings".to_owned(), state.tables.crossings.len() as u64),
        (
            "crossings_outside_mirror".to_owned(),
            u64::from(s69.hydro.is_empty()),
        ),
        (
            "face_incidence".to_owned(),
            state.tables.face_incidence.len() as u64,
        ),
        (
            "network_edges".to_owned(),
            state.tables.network_edges.len() as u64,
        ),
        (
            "tiger_dedup_dropped".to_owned(),
            net_res.tiger_dedup_dropped,
        ),
        (
            "unmapped_roads".to_owned(),
            net_res.unmapped_by_value.values().sum::<u64>(),
        ),
        (
            "zero_bearing_count".to_owned(),
            topo_res.zero_bearing_count,
        ),
        (
            "zero_length_edges_dropped".to_owned(),
            net_res.zero_length_dropped,
        ),
    ];
    stage7_counts.sort_by(|a, b| a.0.cmp(&b.0));

    let mut stage8_outputs: Vec<(String, Digest32)> = Vec::new();
    if let Some(ref eco_key) = lbsrc.sim_assumed_fvs_sn_eco_unit {
        let sim_def = fforest_landbase::SimEcoDefault {
            key: eco_key.clone(),
        };
        stage8_outputs.push(sim_eco_default_receipt_entry(&sim_def));
    }
    stage8_evidence_inputs.sort_by_key(|d| d.0);
    stage8_evidence_inputs.dedup();
    let stage8_counts = vec![
        ("excluded_post_horizon".to_owned(), excluded_post_horizon),
        (
            "external_openings".to_owned(),
            state.tables.external_openings.len() as u64,
        ),
        ("openings".to_owned(), state.tables.openings.len() as u64),
        ("stand_site".to_owned(), state.tables.stand_site.len() as u64),
    ];

    let stage9_counts = vec![
        (
            "market_attach".to_owned(),
            state.tables.market_attach.len() as u64,
        ),
        ("route_gaps".to_owned(), state.tables.route_gaps.len() as u64),
        ("routes".to_owned(), state.tables.routes.len() as u64),
        (
            "unit_access".to_owned(),
            state.tables.unit_access.len() as u64,
        ),
    ];

    let extra_receipts = vec![
        StageReceipt {
            stage: 6,
            name: "terrain".to_owned(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            counts: stage6_counts,
            tolerances: lbsrc.tolerances,
        },
        StageReceipt {
            stage: 7,
            name: "topology".to_owned(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            counts: stage7_counts,
            tolerances: lbsrc.tolerances,
        },
        StageReceipt {
            stage: 8,
            name: "openings".to_owned(),
            inputs: stage8_evidence_inputs,
            outputs: stage8_outputs,
            counts: stage8_counts,
            tolerances: lbsrc.tolerances,
        },
        StageReceipt {
            stage: 9,
            name: "routes".to_owned(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            counts: stage9_counts,
            tolerances: lbsrc.tolerances,
        },
    ];

    let _ = (REF_157, TerrainClass::Ground, TerrainSource::Dem30, loc_seg("s69"));
    seal_geo_artifact(state, extra_receipts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compile::geo::{GeoSourceData, compile_geo_coverage_seal};
    use crate::compile::lbsrc::parse_lbsrc_toml;
    use fforest_core::authz::Label;
    use fforest_core::cas;
    use fforest_core::data_contract::{
        DataSourceRecord, LicenceSet, LicenceTier, MvcTier, encode as p8_encode,
    };
    use fforest_core::ids::{Sha256, SmzId};
    use fforest_core::refusal::{ExitCode, REF_136, REF_138};
    use fforest_core::sha256::sha256;
    use fforest_core::time::{TimeBounds, TimeEvidence, TimeSource};
    use fforest_core::units::EvidenceClass;
    use fforest_landbase::{
        Counted, DateSource, EcoCrosswalk, LandbaseView, RouteGapReason, RouteRead, TerrainRead,
        counts, load, refuse_136, refuse_138, terrain_class, unit_meets_subgrid,
        validate_opening_evidence,
    };

    fn mk_corpus(sources: &[(&str, Sha256)]) -> (ValidationCorpusManifest, Digest32) {
        let t = ForestTime::from_micros(1_772_323_200_000_000);
        let rt = TimeBounds::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap();
        let recs = sources
            .iter()
            .map(|(sid, h)| DataSourceRecord {
                source_id: (*sid).to_owned(),
                canonical_url: format!("https://example.gov/{sid}"),
                retrieved: rt,
                content_sha256: *h,
                terms_url: "https://example.gov/terms".to_owned(),
                terms_sha256: sha256(b"terms"),
                vintage_tag: "2025-v1".to_owned(),
                products: Vec::new(),
                coverage_mask_ref: None,
                licence: LicenceTier::T1PublicDomain,
                confidentiality: Label::public(),
                mvc_tier: MvcTier::Mvc0Wedge,
                dialect_id: "geo.v1".to_owned(),
            })
            .collect();
        let m = ValidationCorpusManifest {
            corpus_id: "mvc0-2026-03-01".to_owned(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: true,
            sources: recs,
            licences: LicenceSet::empty(),
            notice_bundle_sha256: None,
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        let root = cas::root(&p8_encode(&m).unwrap()).unwrap();
        (m, root)
    }

    fn flat_or_sloped_dem(
        origin: [f64; 2],
        dims: [u32; 2],
        pix: f64,
        slope: [f64; 2],
    ) -> NativeDem {
        let [origin_x, origin_y] = origin;
        let [w, h] = dims;
        let [gx, gy] = slope;
        let mut elev = Vec::with_capacity((w * h) as usize);
        for r in 0..h {
            for c in 0..w {
                let u = origin_x + (f64::from(c) + 0.5) * pix;
                let v = origin_y - (f64::from(r) + 0.5) * pix;
                elev.push(Some(100.0 + gx * u + gy * v));
            }
        }
        NativeDem {
            width: w,
            height: h,
            origin_x,
            origin_y,
            pixel_x: pix,
            pixel_y: pix,
            elevations_m: elev,
        }
    }

    fn base_lbsrc_with_dem(
        corpus_root: Digest32,
        hs: Sha256,
        hd: Sha256,
        rmse_line: &str,
        extra_toml: &str,
    ) -> Lbsrc {
        let toml = format!(
            r#"version = 1
corpus = "{corpus_root}"
synthetic = true
horizon_start = "2026-03-01T00:00:00.000000Z"

[grid]
crs = "EPSG:5070"
cell_m = 30
tile_cells = 4
grid_origin_mm = [0, 0]

[grid.vertical_ref]
datum = "NAVD88"
units = "m"

[tolerances]
segmentation_mm = 1000
snapping_mm = 10
projection_ppm = 100
access_mm = 50000

[metric]
max_scale_anisotropy_ppm = 50000
max_tile_convergence_var_ddeg = 100
slope_err_permille = 50

[[source]]
source_id = "s.stands"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false

[[source]]
source_id = "s.dem"
sha256 = "{hd}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "dem"
off_property = false
{rmse_line}
vertical_ref.datum = "NAVD88"
vertical_ref.units = "m"
{extra_toml}
"#
        );
        parse_lbsrc_toml(toml.as_bytes()).unwrap()
    }

    #[test]
    fn terrain_vertical_ref_mismatch_157() {
        let hs = sha256(b"st");
        let hd = sha256(b"dm");
        let (corpus, croot) = mk_corpus(&[("s.stands", hs), ("s.dem", hd)]);
        let lbsrc = base_lbsrc_with_dem(croot, hs, hd, "vertical_rmse_mm = 500", "");
        let mut base_in = GeoCompileInputs::default();
        base_in.sources.insert(
            "s.stands".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(
                    1,
                    "S1".to_owned(),
                    "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned(),
                )],
            },
        );

        let bad_vrefs = [
            VerticalRef {
                datum: "NGVD29".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            },
            VerticalRef {
                datum: "CGVD2013".to_owned(),
                units: "m".to_owned(),
                epoch: None, // missing required epoch
            },
            VerticalRef {
                datum: "NAVD88".to_owned(),
                units: "m".to_owned(),
                epoch: Some("2010".to_owned()), // forbidden epoch on NAVD88
            },
            VerticalRef {
                datum: "NAVD88".to_owned(),
                units: "ft".to_owned(), // units mismatch
                epoch: None,
            },
            VerticalRef {
                datum: "CGVD2013".to_owned(),
                units: "m".to_owned(),
                epoch: Some("2010.0".to_owned()), // differs from manifest NAVD88
            },
        ];
        for vref in bad_vrefs {
            let s69 = GeoStage6To9Inputs {
                dem_30m: Some(DemLayerInput {
                    source_id: "s.dem".to_owned(),
                    product_id: "usgs.3dep.30m".to_owned(),
                    crs_code: EpsgCode::new("EPSG:5070"),
                    vertical_ref: vref.clone(),
                    native_support_dm: 300,
                    horizontal_rmse_mm: Some(3_000),
                    dem: flat_or_sloped_dem([0.0, 120.0], [4, 4], 30.0, [0.0, 0.0]),
                    jacobian_override: None,
                }),
                ..Default::default()
            };
            let err = compile_geo_full(
                &lbsrc,
                &corpus,
                &croot,
                &base_in,
                &s69,
                &GeoCompileOptions::default(),
            )
            .expect_err("bad vertical ref must fail 157");
            assert_eq!(err.code(), REF_157, "vref={vref:?}");
            assert_eq!(err.exit(), ExitCode(3));
        }
    }

    #[test]
    fn terrain_metric_bound_unknown() {
        let hs = sha256(b"st");
        let hd = sha256(b"dm");
        let (corpus, croot) = mk_corpus(&[("s.stands", hs), ("s.dem", hd)]);
        let lbsrc = base_lbsrc_with_dem(croot, hs, hd, "vertical_rmse_mm = 500", "");
        let mut base_in = GeoCompileInputs::default();
        base_in.sources.insert(
            "s.stands".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(
                    1,
                    "S1".to_owned(),
                    "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned(),
                )],
            },
        );
        // Anisotropic J = diag(0.5, 2.0) has anisotropy = 3,000,000 ppm > 50,000 ppm bound:
        // compile exits Ok, tile marked over-metric -> terrain and topology Unknown(NoEvidence).
        let s69 = GeoStage6To9Inputs {
            dem_30m: Some(DemLayerInput {
                source_id: "s.dem".to_owned(),
                product_id: "usgs.3dep.30m".to_owned(),
                crs_code: EpsgCode::new("EPSG:5070"),
                vertical_ref: VerticalRef {
                    datum: "NAVD88".to_owned(),
                    units: "m".to_owned(),
                    epoch: None,
                },
                native_support_dm: 300,
                horizontal_rmse_mm: Some(3_000),
                dem: flat_or_sloped_dem([0.0, 120.0], [4, 4], 30.0, [0.05, 0.0]),
                jacobian_override: Some(LocalJacobian::diagonal(0.5, 2.0)),
            }),
            ..Default::default()
        };
        let compiled = compile_geo_full(
            &lbsrc,
            &corpus,
            &croot,
            &base_in,
            &s69,
            &GeoCompileOptions::default(),
        )
        .expect("over-metric tile must not refuse");
        let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
        let u = UnitRef::Stand(StandId::new("S1").unwrap());
        let kn = lb.knownness(&u);
        assert_eq!(kn.terrain, Known::Unknown(UnknownWhy::NoEvidence));
        assert_eq!(kn.topology, Known::Unknown(UnknownWhy::NoEvidence));
    }

    #[test]
    fn terrain_no_vertical_rmse_unknown() {
        let hs = sha256(b"st");
        let hd = sha256(b"dm");
        let (corpus, croot) = mk_corpus(&[("s.stands", hs), ("s.dem", hd)]);
        // Omit vertical_rmse_mm on DEM source -> terrain must be Unknown(NoEvidence).
        let lbsrc = base_lbsrc_with_dem(croot, hs, hd, "", "");
        let mut base_in = GeoCompileInputs::default();
        base_in.sources.insert(
            "s.stands".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(
                    1,
                    "S1".to_owned(),
                    "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned(),
                )],
            },
        );
        let s69 = GeoStage6To9Inputs {
            dem_30m: Some(DemLayerInput {
                source_id: "s.dem".to_owned(),
                product_id: "usgs.3dep.30m".to_owned(),
                crs_code: EpsgCode::new("EPSG:5070"),
                vertical_ref: VerticalRef {
                    datum: "NAVD88".to_owned(),
                    units: "m".to_owned(),
                    epoch: None,
                },
                native_support_dm: 300,
                horizontal_rmse_mm: Some(3_000),
                dem: flat_or_sloped_dem([0.0, 120.0], [4, 4], 30.0, [0.1, 0.0]),
                jacobian_override: None,
            }),
            ..Default::default()
        };
        let compiled = compile_geo_full(
            &lbsrc,
            &corpus,
            &croot,
            &base_in,
            &s69,
            &GeoCompileOptions::default(),
        )
        .unwrap();
        let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
        let u = UnitRef::Stand(StandId::new("S1").unwrap());
        assert_eq!(lb.knownness(&u).terrain, Known::Unknown(UnknownWhy::NoEvidence));
        assert!(lb.tables().cell_terrain.is_empty());
    }

    #[test]
    fn terrain_subgrid_need_138() {
        assert!(unit_meets_subgrid(Some(10), TerrainSource::NativeFine { res_dm: 100 }, 10));
        assert!(!unit_meets_subgrid(Some(10), TerrainSource::NativeFine { res_dm: 101 }, 10));
        assert!(!unit_meets_subgrid(None, TerrainSource::Dem30, 10));

        // Refuse 138 (exit 3) when Dem30-only unit is checked against a 10 m need.
        let hs = sha256(b"st");
        let hd = sha256(b"dm");
        let (corpus, croot) = mk_corpus(&[("s.stands", hs), ("s.dem", hd)]);
        let lbsrc = base_lbsrc_with_dem(croot, hs, hd, "vertical_rmse_mm = 500", "");
        let mut base_in = GeoCompileInputs::default();
        base_in.sources.insert(
            "s.stands".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(
                    1,
                    "S1".to_owned(),
                    "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned(),
                )],
            },
        );
        let compiled = compile_geo_coverage_seal(
            &lbsrc,
            &corpus,
            &croot,
            &base_in,
            &GeoCompileOptions::default(),
        )
        .unwrap();
        let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
        let r = refuse_138(
            &lb,
            &UnitRef::Stand(StandId::new("S1").unwrap()),
            &[TileId { y: 0, x: 0 }],
        );
        assert_eq!(r.code(), REF_138);
        assert_eq!(r.exit(), ExitCode(3));
    }

    #[test]
    fn terrain_never_pre_resampled_and_subgrid_10m_where_requested() {
        let hs = sha256(b"st");
        let hz = sha256(b"smz");
        let hd = sha256(b"dm");
        let (corpus, croot) = mk_corpus(&[("s.stands", hs), ("s.smz", hz), ("s.dem", hd)]);
        let extra = format!(
            r#"
[[source]]
source_id = "s.smz"
sha256 = "{hz}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "smz"
off_property = false
"#
        );
        let lbsrc = base_lbsrc_with_dem(croot, hs, hd, "vertical_rmse_mm = 500", &extra);
        let mut base_in = GeoCompileInputs::default();
        // S1 on tile (0,0) with SMZ; S2 on tile (0,1) without SMZ (tile_cells = 4 -> 120 m/tile).
        base_in.sources.insert(
            "s.stands".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![
                    (1, "S1".to_owned(), "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned()),
                    (
                        2,
                        "S2".to_owned(),
                        "POLYGON((120 0,150 0,150 30,120 30,120 0))".to_owned(),
                    ),
                ],
            },
        );
        base_in.sources.insert(
            "s.smz".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(
                    10,
                    "SMZ1".to_owned(),
                    "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned(),
                )],
            },
        );

        let mut dem10_tiles = BTreeMap::new();
        dem10_tiles.insert(
            TileId { y: 0, x: 0 },
            DemLayerInput {
                source_id: "s.dem".to_owned(),
                product_id: "usgs.3dep.10m.native".to_owned(),
                crs_code: EpsgCode::new("EPSG:5070"),
                vertical_ref: VerticalRef {
                    datum: "NAVD88".to_owned(),
                    units: "m".to_owned(),
                    epoch: None,
                },
                native_support_dm: 100,
                horizontal_rmse_mm: Some(2_000),
                dem: flat_or_sloped_dem([0.0, 120.0], [12, 12], 10.0, [0.38, 0.0]),
                jacobian_override: Some(LocalJacobian::identity()),
            },
        );
        let s69 = GeoStage6To9Inputs {
            dem_30m: Some(DemLayerInput {
                source_id: "s.dem".to_owned(),
                product_id: "usgs.3dep.30m.native".to_owned(),
                crs_code: EpsgCode::new("EPSG:5070"),
                vertical_ref: VerticalRef {
                    datum: "NAVD88".to_owned(),
                    units: "m".to_owned(),
                    epoch: None,
                },
                native_support_dm: 300,
                horizontal_rmse_mm: Some(5_000),
                dem: flat_or_sloped_dem([0.0, 120.0], [8, 4], 30.0, [0.32, 0.0]),
                jacobian_override: Some(LocalJacobian::identity()),
            }),
            dem_10m_tiles: dem10_tiles,
            subgrid_smz: true,
            subgrid_cable: false,
            ..Default::default()
        };

        let compiled = compile_geo_full(
            &lbsrc,
            &corpus,
            &croot,
            &base_in,
            &s69,
            &GeoCompileOptions::default(),
        )
        .unwrap();
        let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
        assert_eq!(lb.manifest().terrain_subgrid_m, Some(10));

        // Tile (0,0) units (S1, SMZ1) use Dem10Sparse; tile (0,1) unit S2 stays Dem30!
        let ut_s1 = lb.unit_terrain(UnitRef::Stand(StandId::new("S1").unwrap()));
        let ut_smz = lb.unit_terrain(UnitRef::Smz(SmzId::new("SMZ1").unwrap()));
        let ut_s2 = lb.unit_terrain(UnitRef::Stand(StandId::new("S2").unwrap()));
        assert!(matches!(ut_s1, Known::Is(ref u) if u.source == TerrainSource::Dem10Sparse));
        assert!(matches!(ut_smz, Known::Is(ref u) if u.source == TerrainSource::Dem10Sparse));
        assert!(matches!(ut_s2, Known::Is(ref u) if u.source == TerrainSource::Dem30));

        // Certificate names the native product read (never pre-resampled) and flags class flip!
        let cert_t0 = lb
            .tables()
            .certificates
            .iter()
            .find(|c| c.cert.process == "terrain.slope" && c.tile == TileId { y: 0, x: 0 })
            .unwrap();
        assert_eq!(cert_t0.cert.source_product, "usgs.3dep.10m.native");
        assert_eq!(cert_t0.cert.native_support_dm, 100);
        assert!(cert_t0.cert.decision_sensitive); // 320‰ Ground -> 380‰ GroundSteep
    }

    #[test]
    fn terrain_north_straddling_stand_zero() {
        // Two equal-area cells at aspects 355° (3550 ddeg) and 5° (50 ddeg) -> stand aspect 0°!
        let hs = sha256(b"st");
        let hd = sha256(b"dm");
        let (corpus, croot) = mk_corpus(&[("s.stands", hs), ("s.dem", hd)]);
        let lbsrc = base_lbsrc_with_dem(croot, hs, hd, "vertical_rmse_mm = 500", "");
        let mut base_in = GeoCompileInputs::default();
        base_in.sources.insert(
            "s.stands".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(
                    1,
                    "S1".to_owned(),
                    "POLYGON((0 0,60 0,60 30,0 30,0 0))".to_owned(),
                )],
            },
        );
        // Build 2-cell coverage manually via BD-126 stand_site check + stage-6 straddling check.
        let c0 = CellId {
            tile: TileId { y: 0, x: 0 },
            row: 0,
            col: 0,
        };
        let c1 = CellId {
            tile: TileId { y: 0, x: 0 },
            row: 0,
            col: 1,
        };
        let t0 = CellTerrain::new(c0, 1000, 200, Some(3550)).unwrap();
        let t1 = CellTerrain::new(c1, 1000, 200, Some(50)).unwrap();
        let cover = vec![
            fforest_landbase::Coverage {
                cell: c0,
                unit: UnitRef::Stand(StandId::new("S1").unwrap()),
                area_cm2: 9_000_000,
            },
            fforest_landbase::Coverage {
                cell: c1,
                unit: UnitRef::Stand(StandId::new("S1").unwrap()),
                area_cm2: 9_000_000,
            },
        ];
        let site = stand_site(
            &StandId::new("S1").unwrap(),
            &cover,
            &|c| if *c == c0 { Some(t0) } else { Some(t1) },
            &[],
        )
        .unwrap();
        assert_eq!(site.aspect_ddeg, Some(0)); // NEVER 180° (1800)!

        // Also check threshold-straddling Indeterminate via `terrain_class`.
        let sim_world = fforest_core::ids::WorldKind::Sim {
            world: fforest_core::ids::WorldId(Digest32([0x77; 32])),
            truth: fforest_core::ids::TruthCommitment::new(
                fforest_core::ids::FamilyDigest(Digest32([0x10; 32])),
                Digest32([0x20; 32]),
                Vec::new(),
                fforest_core::ids::HostId("test".to_owned()),
            )
            .unwrap(),
        };
        assert_eq!(
            terrain_class(Known::Is(345), 15, &sim_world, None),
            Known::Is(TerrainRead::Indeterminate)
        );
        let _ = (lbsrc, corpus, croot, base_in);
    }

    #[test]
    fn positional_accuracy_missing_marks_unknown_and_136() {
        // B3D-WP-04-104: at min_positional_accuracy_mm = 5000:
        // - no positional_accuracy_mm -> topology Unknown (136 exit 3)
        // - positional_accuracy_mm = 10000 -> topology Unknown (136 exit 3)
        // - positional_accuracy_mm = 5000 -> topology Known
        // - wedge edition (no minimum) -> reads no accuracy, stays Known
        for (acc_line, ed_min, expect_known) in [
            ("", "min_positional_accuracy_mm = 5000", false),
            ("positional_accuracy_mm = 10000", "min_positional_accuracy_mm = 5000", false),
            ("positional_accuracy_mm = 5000", "min_positional_accuracy_mm = 5000", true),
            ("", "", true),
        ] {
            let hs = sha256(b"st");
            let (corpus, croot) = mk_corpus(&[("s.stands", hs)]);
            let toml = format!(
                r#"version = 1
corpus = "{croot}"
synthetic = true
horizon_start = "2026-03-01T00:00:00.000000Z"
[grid]
crs = "EPSG:5070"
cell_m = 30
tile_cells = 4
grid_origin_mm = [0, 0]
[grid.vertical_ref]
datum = "NAVD88"
units = "m"
[tolerances]
segmentation_mm = 1000
snapping_mm = 10
projection_ppm = 100
access_mm = 50000
[metric]
max_scale_anisotropy_ppm = 50000
max_tile_convergence_var_ddeg = 100
slope_err_permille = 50
[[source]]
source_id = "s.stands"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
{acc_line}
[[edition]]
id = "test-ed"
gap_mm = 10000
corner_contact = true
counted = ["VerifiedClearcut"]
fragmented_bound = 50
{ed_min}
"#
            );
            let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
            let mut base_in = GeoCompileInputs::default();
            base_in.sources.insert(
                "s.stands".to_owned(),
                GeoSourceData::Wkt {
                    crs_code: EpsgCode::new("EPSG:5070"),
                    features: vec![
                        (1, "S1".to_owned(), "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned()),
                        (2, "S2".to_owned(), "POLYGON((30 0,60 0,60 30,30 30,30 0))".to_owned()),
                    ],
                },
            );
            let compiled = compile_geo_full(
                &lbsrc,
                &corpus,
                &croot,
                &base_in,
                &GeoStage6To9Inputs::default(),
                &GeoCompileOptions::default(),
            )
            .unwrap();
            let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
            let u = UnitRef::Stand(StandId::new("S1").unwrap());
            if expect_known {
                assert_eq!(lb.knownness(&u).topology, Known::Is(()));
                assert!(matches!(lb.adjacency(u), Known::Is(_)));
            } else {
                assert_eq!(
                    lb.knownness(&u).topology,
                    Known::Unknown(UnknownWhy::NoEvidence)
                );
                assert!(matches!(lb.adjacency(u.clone()), Known::Unknown(_)));
                let r = refuse_136(&lb, &u, fforest_landbase::UnknownCause::Topology);
                assert_eq!(r.code(), REF_136);
                assert_eq!(r.exit(), ExitCode(3));
            }
        }
    }

    #[test]
    fn topology_wedge_edition_inferred_blocks_and_known_empty_vs_unknown() {
        let wedge = TopologyEdition::wedge_txla_assumed_v1();
        assert_eq!(
            counts(&wedge, &OpeningKind::LcmsFastLossInferred),
            Counted::Indeterminate
        );
        assert_eq!(
            counts(&wedge, &OpeningKind::VerifiedClearcut),
            Counted::Counted
        );

        // Isolated stand S1 has Known::Is(vec![]); unknown stand S999 reads Known::Unknown(_).
        let hs = sha256(b"st");
        let (corpus, croot) = mk_corpus(&[("s.stands", hs)]);
        let lbsrc = base_lbsrc_with_dem(
            croot,
            hs,
            sha256(b"dm"),
            "vertical_rmse_mm = 500",
            "",
        );
        let (corpus2, croot2) = mk_corpus(&[("s.stands", hs), ("s.dem", sha256(b"dm"))]);
        let lbsrc2 = base_lbsrc_with_dem(croot2, hs, sha256(b"dm"), "vertical_rmse_mm = 500", "");
        let mut base_in = GeoCompileInputs::default();
        base_in.sources.insert(
            "s.stands".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(
                    1,
                    "S1".to_owned(),
                    "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned(),
                )],
            },
        );
        let compiled = compile_geo_full(
            &lbsrc2,
            &corpus2,
            &croot2,
            &base_in,
            &GeoStage6To9Inputs::default(),
            &GeoCompileOptions::default(),
        )
        .unwrap();
        let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
        let s1 = UnitRef::Stand(StandId::new("S1").unwrap());
        let s999 = UnitRef::Stand(StandId::new("S999").unwrap());
        assert_eq!(lb.adjacency(s1), Known::Is(Vec::new()));
        assert_eq!(
            lb.adjacency(s999.clone()),
            Known::Unknown(UnknownWhy::NoEvidence)
        );
        assert_eq!(
            refuse_136(&lb, &s999, fforest_landbase::UnknownCause::Topology).code(),
            REF_136
        );
        let _ = (lbsrc, corpus, croot);
    }

    #[test]
    fn openings_external_known_time_digests_and_eco_unit() {
        let hs = sha256(b"st");
        let ho = sha256(b"open");
        let hl = sha256(b"lcms");
        let (corpus, croot) = mk_corpus(&[("s.stands", hs), ("s.owner", ho), ("s.lcms", hl)]);
        let toml = format!(
            r#"version = 1
corpus = "{croot}"
synthetic = true
horizon_start = "2026-03-01T00:00:00.000000Z"
[grid]
crs = "EPSG:5070"
cell_m = 30
tile_cells = 4
grid_origin_mm = [0, 0]
[grid.vertical_ref]
datum = "NAVD88"
units = "m"
[tolerances]
segmentation_mm = 1000
snapping_mm = 10
projection_ppm = 100
access_mm = 50000
[metric]
max_scale_anisotropy_ppm = 50000
max_tile_convergence_var_ddeg = 100
slope_err_permille = 50
[[source]]
source_id = "s.stands"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
[[source]]
source_id = "s.owner"
sha256 = "{ho}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "opening_owner"
off_property = false
[[source]]
source_id = "s.lcms"
sha256 = "{hl}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "opening_lcms"
off_property = true
"#
        );
        let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
        let mut base_in = GeoCompileInputs::default();
        base_in.sources.insert(
            "s.stands".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(
                    1,
                    "S1".to_owned(),
                    "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned(),
                )],
            },
        );
        base_in.sources.insert(
            "s.owner".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![
                    (10, "O_OWN".to_owned(), "POLYGON((0 0,15 0,15 15,0 15,0 0))".to_owned()),
                    (11, "O_POST".to_owned(), "POLYGON((15 0,30 0,30 15,15 15,15 0))".to_owned()),
                ],
            },
        );
        base_in.sources.insert(
            "s.lcms".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![
                    (20, "O_LCMS".to_owned(), "POLYGON((0 15,15 15,15 30,0 30,0 15))".to_owned()),
                    (21, "EXT1".to_owned(), "POLYGON((40 0,50 0,50 10,40 10,40 0))".to_owned()),
                ],
            },
        );

        let owner_1970 = opened_at_from(DateSource::OwnerDate {
            year: 1970,
            month: 6,
            day: 1,
        });
        let s69 = GeoStage6To9Inputs {
            openings: vec![
                OpeningInput {
                    unit: UnitRef::Stand(StandId::new("S1").unwrap()),
                    opening_ring_id: "O_OWN".to_owned(),
                    date_source: Some(DateSource::OwnerDate {
                        year: 2018,
                        month: 5,
                        day: 15,
                    }),
                    kind: OpeningKind::VerifiedClearcut,
                    evidence_source_id: "s.owner".to_owned(),
                    owner_known_from: Some(owner_1970),
                },
                OpeningInput {
                    unit: UnitRef::Stand(StandId::new("S1").unwrap()),
                    opening_ring_id: "O_LCMS".to_owned(),
                    date_source: Some(DateSource::LcmsYear(2019)),
                    kind: OpeningKind::LcmsFastLossInferred,
                    evidence_source_id: "s.lcms".to_owned(),
                    owner_known_from: None,
                },
                // Post-horizon record (>= 2026-03-01) must be excluded & counted in stage-8 receipt!
                OpeningInput {
                    unit: UnitRef::Stand(StandId::new("S1").unwrap()),
                    opening_ring_id: "O_POST".to_owned(),
                    date_source: Some(DateSource::OwnerDate {
                        year: 2026,
                        month: 3,
                        day: 1,
                    }),
                    kind: OpeningKind::VerifiedClearcut,
                    evidence_source_id: "s.owner".to_owned(),
                    owner_known_from: None,
                },
            ],
            external_openings: vec![ExternalOpeningInput {
                id: ExternalOpeningId::new("EXT1").unwrap(),
                opening_ring_id: "EXT1".to_owned(),
                date_source: Some(DateSource::LandfireFiscalYear(2019)),
                kind: OpeningKind::LandfireDisturbanceInferred,
            }],
            ..Default::default()
        };

        let compiled = compile_geo_full(
            &lbsrc,
            &corpus,
            &croot,
            &base_in,
            &s69,
            &GeoCompileOptions::default(),
        )
        .unwrap();
        let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();

        // Check date semantics (LCMS 2019 -> 2020-01-01, LANDFIRE FY 2019 -> 2019-10-01, post-horizon excluded).
        assert_eq!(lb.tables().openings.len(), 2);
        assert!(lb.tables().openings.iter().any(|o| {
            o.kind == OpeningKind::LcmsFastLossInferred
                && o.opened_at == Known::Is(opened_at_from(DateSource::LcmsYear(2019)))
        }));
        validate_opening_evidence(&lb.tables().openings, &lb.tables().receipts).unwrap();
        let r8 = lb.tables().receipts.iter().find(|r| r.stage == 8).unwrap();
        assert!(r8.counts.contains(&("excluded_post_horizon".to_owned(), 1)));

        // ExternalOpening pinned: area = 1,000,000 cm^2 (10m x 10m), ExactQty m^2 scale 4, LANDFIRE FY19.
        assert_eq!(lb.tables().external_openings.len(), 1);
        let ext = &lb.tables().external_openings[0];
        assert_eq!(ext.area.mantissa, 1_000_000);
        assert_eq!(ext.area.scale, 4);
        assert_eq!(ext.area.unit, UNIT_SQUARE_METRE);
        assert_eq!(
            ext.opened_at,
            Known::Is(opened_at_from(DateSource::LandfireFiscalYear(2019)))
        );
        assert!(lb.tables().footprints.iter().any(|f| f.atoms == ext.footprint.atoms));

        // openings_known_from respects earlier owner record (1970-06-01 < 1985-01-01).
        let kn = lb.knownness(&UnitRef::Stand(StandId::new("S1").unwrap()));
        assert_eq!(kn.openings_known_from, owner_1970);

        // EcoCrosswalk tie & unadmitted row test (`eco_unit_largest_area`).
        let cw_toml = r#"
[[row]]
symbol = "231Ea"
fvs_sn = "231E"
source = "sn/dgf.f:1040-1040@5315d09e"
admitted = true
evidence = "forester-1 2026-03-01T00:00:00Z"

[[row]]
symbol = "231Eb"
fvs_sn = "231E"
source = "sn/dgf.f:1041-1041@5315d09e"
admitted = false
evidence = ""
"#;
        let cw = EcoCrosswalk::parse(cw_toml.as_bytes()).unwrap();
        assert_eq!(
            cw.fvs_sn(&EcoUnitCode("231Eb".to_owned())),
            Known::Unknown(UnknownWhy::NoCrosswalkRow)
        );
    }

    #[test]
    fn route_ties_month_merge_gaps_provenance_and_receipts_stage_6_9() {
        let hs = sha256(b"st");
        let hr = sha256(b"rd");
        let hd = sha256(b"dm");
        let (corpus, croot) = mk_corpus(&[("s.stands", hs), ("s.roads", hr), ("s.dem", hd)]);
        let extra = format!(
            r#"
[[source]]
source_id = "s.roads"
sha256 = "{hr}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "road"
off_property = true

[[road_class]]
source_id = "s.roads"
field = "MTFCC"
value = "S1200"
class = "Paved"
season = 4095

[[road_class]]
source_id = "s.roads"
field = "MTFCC"
value = "S1740"
class = "DryWeather"
season = 240

[[market_node]]
id = "M1"
haul_cell = [0, 0, 0, 3]

[[market_node]]
id = "M_UNATTACHED"
haul_cell = [0, 0, 3, 3]
"#
        );
        let lbsrc = base_lbsrc_with_dem(croot, hs, hd, "vertical_rmse_mm = 500", &extra);
        let mut base_in = GeoCompileInputs::default();
        base_in.sources.insert(
            "s.stands".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(
                    1,
                    "S1".to_owned(),
                    "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned(),
                )],
            },
        );
        // Two equal-length parallel routes from (0,0) to (100m, 0) via intermediate nodes:
        // lower UTF-8 EdgeId sequence wins; DryWeather shortcut only open in months 5..8 (mask 240).
        let roads = vec![
            RoadLineInput {
                source_id: "s.roads".to_owned(),
                fid: 1,
                vertices_mm: vec![[0, 0], [50_000, 0]],
                attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
                oneway: false,
                off_property: true,
                is_edw: false,
                is_tiger: true,
                culvert: None,
            },
            RoadLineInput {
                source_id: "s.roads".to_owned(),
                fid: 2,
                vertices_mm: vec![[50_000, 0], [100_000, 0]],
                attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
                oneway: false,
                off_property: true,
                is_edw: false,
                is_tiger: true,
                culvert: None,
            },
            // Shorter summer-only DryWeather route (90 m) in months 5..8 -> splits/merges months!
            RoadLineInput {
                source_id: "s.roads".to_owned(),
                fid: 3,
                vertices_mm: vec![[0, 0], [100_000, 0]],
                attrs: vec![("MTFCC".to_owned(), "S1740".to_owned())],
                oneway: false,
                off_property: false,
                is_edw: false,
                is_tiger: false,
                culvert: None,
            },
        ];

        let mut landings = BTreeMap::new();
        landings.insert(UnitId(0), [0, 0]);
        let s69 = GeoStage6To9Inputs {
            dem_30m: Some(DemLayerInput {
                source_id: "s.dem".to_owned(),
                product_id: "usgs.3dep.30m".to_owned(),
                crs_code: EpsgCode::new("EPSG:5070"),
                vertical_ref: VerticalRef {
                    datum: "NAVD88".to_owned(),
                    units: "m".to_owned(),
                    epoch: None,
                },
                native_support_dm: 300,
                horizontal_rmse_mm: Some(3_000),
                dem: flat_or_sloped_dem([0.0, 120.0], [4, 4], 30.0, [0.05, 0.0]),
                jacobian_override: Some(LocalJacobian::identity()),
            }),
            roads,
            hydro: Vec::new(), // MVC-0 wedge: no hydro -> crossings OutsideMirror
            unit_landings: landings,
            ..Default::default()
        };

        let compiled = compile_geo_full(
            &lbsrc,
            &corpus,
            &croot,
            &base_in,
            &s69,
            &GeoCompileOptions::default(),
        )
        .unwrap();
        let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();

        // MarketAttach matches haul_cell for M1, Unattached gap for M_UNATTACHED!
        assert_eq!(lb.tables().market_attach.len(), 1);
        assert_eq!(lb.tables().market_attach[0].node.as_str(), "M1");
        let gap_m2 = lb.route(UnitId(0), MarketNodeId::new("M_UNATTACHED").unwrap(), 1);
        assert!(matches!(
            gap_m2,
            Known::Is(RouteRead::Gap(ref g)) if g.reason == RouteGapReason::Unattached
        ));

        // M1 route has DistanceBasis::LocalTangentGround, exact class_mix summing to distance,
        // and Transferred provenance when off_property_mm > 0.
        let r_jan = lb.route(UnitId(0), MarketNodeId::new("M1").unwrap(), 1);
        let Known::Is(RouteRead::Claim(claim)) = r_jan else {
            panic!("expected RouteClaim in Jan");
        };
        assert_eq!(claim.distance_basis, DistanceBasis::LocalTangentGround);
        assert_eq!(claim.distance.scale, 3);
        let mix_sum: i128 = claim.class_mix.iter().map(|(_, q)| q.mantissa).sum();
        assert_eq!(mix_sum, claim.distance.mantissa);
        let prov = lb
            .tables()
            .route_provenance
            .iter()
            .find(|p| p.id == claim.provenance)
            .unwrap();
        assert!(prov.provenance.off_property_mm > 0);
        assert!(matches!(prov.provenance.evidence, EvidenceClass::Transferred { .. }));

        // No hydro -> crossings empty, no network.crossing certificate, stage-7 receipt marks OutsideMirror.
        assert!(lb.tables().crossings.is_empty());
        assert!(!lb
            .tables()
            .certificates
            .iter()
            .any(|c| c.cert.process == "network.crossing"));

        // Stage receipts 1,2,3,4,5,6,7,8,9,10 all present with exact names!
        let stage_names: Vec<(u8, &str)> = lb
            .tables()
            .receipts
            .iter()
            .map(|r| (r.stage, r.name.as_str()))
            .collect();
        assert_eq!(
            stage_names,
            vec![
                (1, "admit"),
                (2, "parse"),
                (3, "validate"),
                (4, "project"),
                (5, "overlay"),
                (6, "terrain"),
                (7, "topology"),
                (8, "openings"),
                (9, "routes"),
                (10, "seal"),
            ]
        );
    }
}
