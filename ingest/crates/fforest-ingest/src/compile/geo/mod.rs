//! Owned `Producer::FforestGeo` Landbase compiler (stages 1–5 and stage-10 seal; `BD-137`,
//! §13.4, ADR-LB-01, ADR-LB-03, INV-LB-1, INV-LB-2, INV-LB-7, INV-LB-8, B3D-WP-04-07/-08/-12/
//! -15/-22/-23/-25/-26/-27/-50/-61/-64/-66/-68/-69/-75/-100/-101/-104/-106/-107/-110,
//! B3D-FINAL-04).
//!
//! Runs stages 1 (`admit`), 2 (`parse`), 3 (`validate`), 4 (`project`), 5 (`overlay`), and 10
//! (`seal`) strictly in-process through `fforest-geo` (zero external GIS binaries, zero floats in
//! stage 5, zero `oracle_capture.json`), verifies `check_inv_lb1`, encodes through `BD-121`,
//! self-verifies via `fforest_landbase::load`, and stages atomically under
//! `<root>/staging/FMT-LB-1/<root_hex>/`.

mod disk_load;
pub mod stages_6_9;
#[cfg(test)]
mod tests;

pub use disk_load::{LoadedGeoStage6To9, load_geo_stage6_to_9_inputs_from_dir};
pub use stages_6_9::{
    DemLayerInput, ExternalOpeningInput, FuelGridInput, GeoStage6To9Inputs, OpeningInput,
    compile_geo_full,
};

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::ValidationCorpusManifest;
use fforest_core::ids::{
    CellId, Digest32, EdgeId, ExternalOpeningId, LandbaseId, ParcelId, SmzId, SoilComponentId,
    StandId, TileId, UnitId,
};
use fforest_core::refusal::{
    REF_110, REF_130, REF_131, REF_132, REF_218, REF_267, REF_553, Refusal, RefusalCode,
};
use fforest_core::sha256::sha256;
use fforest_core::units::ExactQty;
use fforest_geo::crs::{
    Direction as GeoDirection, EpsgCode, Registry as CrsRegistry,
    TransformReceipt as GeoTransformReceipt, VerticalSpec, admit_horizontal,
    admit_horizontal_vector, admit_vertical, convergence_e4_at, project_layer,
};
use fforest_geo::shp::{self, ShapefileBytes};
use fforest_geo::vector::{
    CrsEvidence, Feature, FeatureRef, GeometryMm, GridSpec, Layer, OpeningRing, OverlayPolygon,
    OverlayResult, PolygonMm, ReadOptions, Value as GeoValue, extract_opening_patches,
    from_wkb_with_options, from_wkt_with_options, overlay_grid, validate, validate_quantized,
};
use fforest_landbase::{
    AmendOp, AreaGis, AreaRow, Coverage, CoverageAtom, CrsCode, Direction, FootprintRow,
    HarvestUnit, Landbase, LandbaseArtifact, LandbaseManifest, LocalMetricSpec, Producer, Sealed,
    SourceInput, StageReceipt, TABLE_KEYS, Tables, TileAtomGroup, TileSumRow, TransformReceipt,
    TransformStep, UNIT_SQUARE_METRE, UnitFormation, UnitRef, area_bound, check_inv_lb1,
    compute_table_digests, default_units, encode, load, root_from_digests,
    source_role_output_entry, stand_footprints, validate_units,
};

use crate::bin_dispatch::staging_dir;
use crate::compile::lbsrc::{Lbsrc, LbsrcRole, LbsrcSource};
use crate::compile::oracle::{StageFault, fresh_oracle_dir, source_ref_for};
use crate::dialects::parse_rfc4180_csv;

/// Package version recorded in `Producer::FforestGeo { version }` (`BD-137` Scope §9).
pub const FFOREST_GEO_PRODUCER_VERSION: &str = env!("CARGO_PKG_VERSION");

const MAX_TILE_CELLS: u32 = 1_024;
const MAX_FACES_PER_CELL: usize = 4_096;
const MAX_TILE_INDEX_ABS: i32 = 32_767;

fn ref_at(code: RefusalCode, where_: &str) -> Refusal {
    Refusal::at(code, where_).expect("owned refusal code with valid locator")
}

fn loc_seg(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-') {
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "item".to_owned()
    } else {
        trimmed.chars().take(48).collect()
    }
}

fn ref130(detail: &str, producer: &str) -> Refusal {
    ref_at(
        REF_130,
        &format!(
            "geo.130/{}/producer={}",
            loc_seg(detail),
            loc_seg(producer)
        ),
    )
}

fn ref130_tile(tile: TileId, cell: Option<CellId>, detail: &str, producer: &str) -> Refusal {
    let loc = match cell {
        Some(c) => format!(
            "geo.130/tile={},{}/cell={},{}/{}/producer={}",
            tile.y,
            tile.x,
            c.row,
            c.col,
            loc_seg(detail),
            loc_seg(producer)
        ),
        None => format!(
            "geo.130/tile={},{}/{}/producer={}",
            tile.y,
            tile.x,
            loc_seg(detail),
            loc_seg(producer)
        ),
    };
    Refusal::at(REF_130, loc).expect("valid tile REF_130 locator")
}

/// Source payload supplied for one `[[source]]` row in `FMT-LBSRC-1`.
#[derive(Clone, Debug)]
pub enum GeoSourceData {
    /// Complete ESRI Shapefile member bytes + declared horizontal CRS + unit-key attribute column.
    Shapefile {
        crs_code: EpsgCode,
        unit_id_field: String,
        bytes: ShapefileBytes,
    },
    /// In-memory ISO WKT features `(fid, unit_key, wkt)` + declared horizontal CRS.
    Wkt {
        crs_code: EpsgCode,
        features: Vec<(u64, String, String)>,
    },
    /// In-memory ISO WKB features `(fid, unit_key, wkb)` + declared horizontal CRS.
    Wkb {
        crs_code: EpsgCode,
        features: Vec<(u64, String, Vec<u8>)>,
    },
    /// Pre-parsed planar [`Layer`] + declared horizontal CRS + unit-key attribute column.
    Layer {
        crs_code: EpsgCode,
        unit_id_field: String,
        layer: Layer,
    },
    /// Binary raster opening loss mask already in manifest-CRS integer mm (`B3D-WP-04-68`).
    /// 8-connected patches `< 5` pixels are dropped and counted; admitted patches become
    /// boundary-only opening rings that split faces without filling any of the 6 coverage slots.
    OpeningLossMask {
        crs_code: EpsgCode,
        width: u32,
        height: u32,
        origin_mm: [i64; 2],
        pixel_mm: [i64; 2],
        mask: Vec<bool>,
    },
}

/// Mapping from `FMT-LBSRC-1` `source_id` to raw bytes / parsed inputs plus optional per-source
/// `FMT-CAS-1` roots (`stage 1 admit`).
#[derive(Clone, Debug, Default)]
pub struct GeoCompileInputs {
    pub sources: BTreeMap<String, GeoSourceData>,
    pub source_cas_roots: BTreeMap<String, Digest32>,
}

/// Options controlling `Producer::FforestGeo` compilation (`BD-137`).
#[derive(Clone, Debug)]
pub struct GeoCompileOptions {
    pub crs_registry: CrsRegistry,
    pub geo_version: String,
    /// When `Some`, restrict staged replacement tables to these touched tiles (`--base/--ops`,
    /// `B3D-WP-04-50`). Full compiles keep `None`.
    pub only_tiles: Option<BTreeSet<TileId>>,
    /// Minimum 8-connected opening pixel count (`BET-LB-1`: `5`).
    pub min_opening_pixels: usize,
}

impl Default for GeoCompileOptions {
    fn default() -> Self {
        Self {
            crs_registry: CrsRegistry::load_initial()
                .expect("embedded FMT-CRS-1 INITIAL_CRS_TOML must load"),
            geo_version: FFOREST_GEO_PRODUCER_VERSION.to_owned(),
            only_tiles: None,
            min_opening_pixels: 5,
        }
    }
}

/// Positional accuracy metadata propagated from `FMT-LBSRC-1` `[[source]]` rows to stage 7
/// (`B3D-WP-04-104`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceAccuracyEntry {
    pub source_id: String,
    pub role: LbsrcRole,
    pub positional_accuracy_mm: Option<u32>,
}

/// Complete output of `compile_geo_coverage_seal` (verified via `check_inv_lb1`, `encode`, and
/// `fforest_landbase::load`).
#[derive(Clone, Debug)]
pub struct GeoCompiled {
    pub sealed: Sealed,
    pub artifact: LandbaseArtifact,
    pub source_accuracies: Vec<SourceAccuracyEntry>,
    pub touched_tiles: Option<Vec<TileId>>,
}

/// Map `LbsrcRole` to one of the 6 coverage slot indices (`0..6`, `B3D-WP-04-22`).
/// Opening roles return `None` because opening rings are boundary-only (`B3D-WP-04-68`).
fn coverage_slot_for_role(role: LbsrcRole) -> Option<usize> {
    match role {
        LbsrcRole::Stand => Some(0),
        LbsrcRole::Parcel => Some(1),
        LbsrcRole::Smz => Some(2),
        LbsrcRole::Soil => Some(3),
        LbsrcRole::Road => Some(4),
        LbsrcRole::Hydro
        | LbsrcRole::OpeningOwner
        | LbsrcRole::OpeningHarvestNotice
        | LbsrcRole::OpeningLcms
        | LbsrcRole::OpeningLandfire
        | LbsrcRole::Dem
        | LbsrcRole::Eco => None,
    }
}

fn is_opening_role(role: LbsrcRole) -> bool {
    matches!(
        role,
        LbsrcRole::OpeningOwner
            | LbsrcRole::OpeningHarvestNotice
            | LbsrcRole::OpeningLcms
            | LbsrcRole::OpeningLandfire
    )
}

fn extract_unit_key(attrs: &[(String, GeoValue)], field: &str, fid: u64) -> Result<String, Refusal> {
    for (k, v) in attrs {
        if k.eq_ignore_ascii_case(field) {
            let s = match v {
                GeoValue::Text(t) | GeoValue::Decimal(t) | GeoValue::Date(t) => t.trim().to_owned(),
                GeoValue::Integer(n) => n.to_string(),
                GeoValue::Real(r) => r.to_string(),
                GeoValue::Bool(Some(b)) => b.to_string(),
                GeoValue::Bool(None) | GeoValue::Null => String::new(),
            };
            if !s.is_empty() {
                return Ok(s);
            }
        }
    }
    // Fallback to common attribute column names if caller left field generic.
    for fallback in ["unit_key", "unit_id", "stand_id", "parcel_id", "smz_id", "id", "name"] {
        for (k, v) in attrs {
            if k.eq_ignore_ascii_case(fallback)
                && let GeoValue::Text(t) | GeoValue::Decimal(t) = v
            {
                let s = t.trim();
                if !s.is_empty() {
                    return Ok(s.to_owned());
                }
            }
        }
    }
    Err(ref_at(
        REF_218,
        &format!("geo.compile.missing_unit_key.fid_{fid}"),
    ))
}

fn map_transform_receipt(
    src_id: &str,
    geo_rcpt: &GeoTransformReceipt,
) -> TransformReceipt {
    let steps = geo_rcpt
        .steps
        .iter()
        .map(|(op, dir, acc)| TransformStep {
            operation: op.clone(),
            direction: match dir {
                GeoDirection::Forward => Direction::Forward,
                GeoDirection::Inverse => Direction::Inverse,
            },
            accuracy_mm: *acc,
        })
        .collect();
    TransformReceipt {
        source: source_ref_for(src_id),
        from: CrsCode(geo_rcpt.from.0.clone()),
        to: CrsCode(geo_rcpt.to.0.clone()),
        from_def: geo_rcpt.from_def,
        to_def: geo_rcpt.to_def,
        axis_swap: geo_rcpt.axis_swap,
        steps,
        registry: geo_rcpt.registry,
    }
}

fn sorted_source_inputs(
    lbsrc: &Lbsrc,
    corpus: &ValidationCorpusManifest,
) -> Result<Vec<(SourceInput, LbsrcSource)>, Refusal> {
    let mut pairs = Vec::with_capacity(lbsrc.sources.len());
    for src in &lbsrc.sources {
        let member = Lbsrc::corpus_member(corpus, &src.source_id).ok_or_else(|| {
            ref_at(
                REF_218,
                &format!("geo.compile.missing_corpus_member.{}", loc_seg(&src.source_id)),
            )
        })?;
        let si = SourceInput {
            source: source_ref_for(&src.source_id),
            sha256: src.sha256,
            tier: member.licence.clone(),
            vintage: src.vintage.clone(),
        };
        pairs.push((si, src.clone()));
    }
    pairs.sort_by(|(a, _), (b, _)| {
        (
            a.source.0.0,
            a.sha256.0,
            a.vintage.year,
            a.vintage.edition.as_str(),
        )
            .cmp(&(
                b.source.0.0,
                b.sha256.0,
                b.vintage.year,
                b.vintage.edition.as_str(),
            ))
    });
    Ok(pairs)
}

type LayerDict<T> = (Vec<Vec<T>>, BTreeMap<Vec<Vec<u8>>, u32>);

fn build_layer_dict<T: Clone>(
    sets: impl Iterator<Item = Vec<T>>,
    key_fn: impl Fn(&T) -> &[u8],
    producer: &str,
) -> Result<LayerDict<T>, Refusal> {
    let mut map: BTreeMap<Vec<Vec<u8>>, Vec<T>> = BTreeMap::new();
    for s in sets {
        if s.is_empty() {
            continue;
        }
        let k: Vec<Vec<u8>> = s.iter().map(|x| key_fn(x).to_vec()).collect();
        map.entry(k).or_insert(s);
    }
    let mut dict = Vec::with_capacity(map.len() + 1);
    dict.push(Vec::new()); // slot 0 MUST be empty (`B3D-WP-04-22`).
    let mut index = BTreeMap::new();
    index.insert(Vec::new(), 0u32);
    for (k, v) in map {
        let slot = u32::try_from(dict.len())
            .map_err(|_| ref130("dict_u32_overflow", producer))?;
        dict.push(v);
        index.insert(k, slot);
    }
    Ok((dict, index))
}

fn check_dict_invariants<T>(
    dict: &[Vec<T>],
    key_fn: impl Fn(&T) -> &[u8],
    layer_name: &str,
    producer: &str,
) -> Result<(), Refusal> {
    if dict.is_empty() || !dict[0].is_empty() {
        return Err(ref130(&format!("dict_{layer_name}_slot0_nonempty"), producer));
    }
    if u32::try_from(dict.len().saturating_sub(1)).is_err() {
        return Err(ref130(&format!("dict_{layer_name}_u32_overflow"), producer));
    }
    let mut prev_keys: Option<Vec<&[u8]>> = None;
    for (slot_idx, set) in dict.iter().enumerate() {
        if slot_idx == 0 {
            continue;
        }
        // Strictly ascending set members.
        for w in set.windows(2) {
            if key_fn(&w[0]) >= key_fn(&w[1]) {
                return Err(ref130(
                    &format!("dict_{layer_name}_non_ascending_set"),
                    producer,
                ));
            }
        }
        let keys: Vec<&[u8]> = set.iter().map(&key_fn).collect();
        if let Some(prev) = &prev_keys
            && *prev >= keys
        {
            return Err(ref130(
                &format!("dict_{layer_name}_not_lexicographic"),
                producer,
            ));
        }
        prev_keys = Some(keys);
    }
    Ok(())
}

/// Explicitly verify all `BD-137` Scope §8 row-key, dictionary, membership, and per-cell area
/// invariants (`FFOREST-REF-130`, exit 8, naming tile/cell and producer).
pub fn validate_table_memberships(
    tables: &Tables,
    tile_cells: u32,
    expected_cell_cm2: u64,
    producer: &str,
) -> Result<(), Refusal> {
    if tile_cells == 0 || tile_cells > MAX_TILE_CELLS {
        return Err(ref130("tile_cells_over_1024", producer));
    }
    check_dict_invariants(&tables.dict_stand, |s| s.as_str().as_bytes(), "stand", producer)?;
    check_dict_invariants(&tables.dict_parcel, |s| s.as_str().as_bytes(), "parcel", producer)?;
    check_dict_invariants(&tables.dict_smz, |s| s.as_str().as_bytes(), "smz", producer)?;
    check_dict_invariants(&tables.dict_soil, |s| s.as_str().as_bytes(), "soil", producer)?;
    check_dict_invariants(&tables.dict_road, |s| s.as_str().as_bytes(), "road", producer)?;
    check_dict_invariants(
        &tables.dict_external_opening,
        |s| s.as_str().as_bytes(),
        "external_opening",
        producer,
    )?;

    let dict_lens = [
        tables.dict_stand.len(),
        tables.dict_parcel.len(),
        tables.dict_smz.len(),
        tables.dict_soil.len(),
        tables.dict_road.len(),
        tables.dict_external_opening.len(),
    ];

    for group in &tables.atoms {
        if group.tile.x.abs() > MAX_TILE_INDEX_ABS || group.tile.y.abs() > MAX_TILE_INDEX_ABS {
            return Err(ref130_tile(
                group.tile,
                None,
                "tile_index_over_32767",
                producer,
            ));
        }
        let mut cell_counts: BTreeMap<CellId, usize> = BTreeMap::new();
        let mut cell_sums: BTreeMap<CellId, u64> = BTreeMap::new();

        for atom in &group.atoms {
            if atom.cell.tile != group.tile {
                return Err(ref130_tile(
                    group.tile,
                    Some(atom.cell),
                    "atom_tile_mismatch",
                    producer,
                ));
            }
            if u32::from(atom.cell.row) >= tile_cells || u32::from(atom.cell.col) >= tile_cells {
                return Err(ref130_tile(
                    group.tile,
                    Some(atom.cell),
                    "row_or_col_ge_tile_cells",
                    producer,
                ));
            }
            if usize::from(atom.idx) >= MAX_FACES_PER_CELL {
                return Err(ref130_tile(
                    group.tile,
                    Some(atom.cell),
                    "faces_over_4096",
                    producer,
                ));
            }
            for (layer_idx, &slot) in atom.slots.iter().enumerate() {
                if (slot as usize) >= dict_lens[layer_idx] {
                    return Err(ref130_tile(
                        group.tile,
                        Some(atom.cell),
                        &format!("slot_oob_layer_{layer_idx}"),
                        producer,
                    ));
                }
            }
            let cnt = cell_counts.entry(atom.cell).or_default();
            *cnt += 1;
            if *cnt > MAX_FACES_PER_CELL {
                return Err(ref130_tile(
                    group.tile,
                    Some(atom.cell),
                    "faces_over_4096",
                    producer,
                ));
            }
            let sum = cell_sums.entry(atom.cell).or_default();
            *sum = sum
                .checked_add(u64::from(atom.area_cm2))
                .ok_or_else(|| ref130_tile(group.tile, Some(atom.cell), "cell_sum_overflow", producer))?;
        }
        for (cell, sum) in cell_sums {
            if sum != expected_cell_cm2 {
                return Err(ref130_tile(
                    group.tile,
                    Some(cell),
                    &format!("cell_sum_{sum}_ne_{expected_cell_cm2}"),
                    producer,
                ));
            }
        }
    }

    // Check every `coverage` row refers to an existing dictionary member of the right layer.
    let known_stands: BTreeSet<&str> = tables
        .dict_stand
        .iter()
        .flat_map(|s| s.iter().map(StandId::as_str))
        .collect();
    let known_parcels: BTreeSet<&str> = tables
        .dict_parcel
        .iter()
        .flat_map(|s| s.iter().map(ParcelId::as_str))
        .collect();
    let known_smzs: BTreeSet<&str> = tables
        .dict_smz
        .iter()
        .flat_map(|s| s.iter().map(SmzId::as_str))
        .collect();
    let known_soils: BTreeSet<&str> = tables
        .dict_soil
        .iter()
        .flat_map(|s| s.iter().map(SoilComponentId::as_str))
        .collect();
    let known_roads: BTreeSet<&str> = tables
        .dict_road
        .iter()
        .flat_map(|s| s.iter().map(EdgeId::as_str))
        .collect();
    let known_ext: BTreeSet<&str> = tables
        .dict_external_opening
        .iter()
        .flat_map(|s| s.iter().map(ExternalOpeningId::as_str))
        .collect();

    for cov in &tables.coverage {
        let ok = match &cov.unit {
            UnitRef::Stand(id) => known_stands.contains(id.as_str()),
            UnitRef::Parcel(id) => known_parcels.contains(id.as_str()),
            UnitRef::Smz(id) => known_smzs.contains(id.as_str()),
            UnitRef::Soil(id) => known_soils.contains(id.as_str()),
            UnitRef::Road(id) => known_roads.contains(id.as_str()),
            UnitRef::ExternalOpening(id) => known_ext.contains(id.as_str()),
        };
        if !ok {
            return Err(ref130_tile(
                cov.cell.tile,
                Some(cov.cell),
                "coverage_unknown_or_wrong_layer_member",
                producer,
            ));
        }
    }
    Ok(())
}

/// Intermediate state produced by stages 1–5 (`run_stages_1_to_5`) and consumed either directly
/// by stage-10 seal (`compile_geo_coverage_seal`) or by stages 6–9 (`stages_6_9::compile_geo_full`).
pub(super) struct Stage1To5State {
    pub(super) producer_label: String,
    pub(super) manifest_crs: EpsgCode,
    pub(super) manifest_vspec: VerticalSpec,
    pub(super) grid: GridSpec,
    pub(super) overlay: OverlayResult,
    pub(super) manifest: LandbaseManifest,
    pub(super) tables: Tables,
    pub(super) source_accuracies: Vec<SourceAccuracyEntry>,
    pub(super) unit_sources: BTreeMap<UnitRef, BTreeSet<String>>,
    pub(super) touched_tiles: Option<Vec<TileId>>,
    stage_1_to_4_receipts: Vec<StageReceipt>,
    project_outputs: Vec<(String, Digest32)>,
    stored_cells_count: u64,
    faces_count: u64,
    opening_patches_dropped: u64,
    opening_rings_count: u64,
    stored_tiles_count: u64,
    zero_area_faces_count: u64,
    tolerances: [u32; 4],
}

/// Compile stages 1–5 and stage-10 seal via `fforest-geo` (`Producer::FforestGeo`; `BD-137`).
pub fn compile_geo_coverage_seal(
    lbsrc: &Lbsrc,
    corpus: &ValidationCorpusManifest,
    corpus_root: &Digest32,
    inputs: &GeoCompileInputs,
    opts: &GeoCompileOptions,
) -> Result<GeoCompiled, Refusal> {
    let state = run_stages_1_to_5(lbsrc, corpus, corpus_root, inputs, opts)?;
    seal_geo_artifact(state, Vec::new())
}

/// Run stages 1–5 (`admit`, `parse`, `validate`, `project`, `overlay`) and assemble the base
/// manifest and coverage tables ready for stages 6–9 or stage-10 seal.
pub(super) fn run_stages_1_to_5(
    lbsrc: &Lbsrc,
    corpus: &ValidationCorpusManifest,
    corpus_root: &Digest32,
    inputs: &GeoCompileInputs,
    opts: &GeoCompileOptions,
) -> Result<Stage1To5State, Refusal> {
    let producer_label = format!("fforest_geo_{}", loc_seg(&opts.geo_version));

    // Stage 1: admit (`FMT-LBSRC-1` against `FMT-CORPUS-1`, CRS/vertical admission, grid caps).
    lbsrc.validate_against_corpus(corpus, corpus_root)?;
    if lbsrc.grid.cell_m == 0 {
        return Err(ref130("zero_cell_m", &producer_label));
    }
    if lbsrc.grid.tile_cells == 0 || lbsrc.grid.tile_cells > MAX_TILE_CELLS {
        return Err(ref130("tile_cells_over_1024", &producer_label));
    }
    let manifest_crs = EpsgCode::new(lbsrc.grid.crs.0.clone());
    admit_horizontal(&manifest_crs, &opts.crs_registry)?;
    let manifest_vspec = VerticalSpec {
        datum: lbsrc.grid.vertical_ref.datum.clone(),
        units: lbsrc.grid.vertical_ref.units.clone(),
        epoch: lbsrc.grid.vertical_ref.epoch.clone(),
    };
    admit_vertical(&manifest_vspec, &manifest_vspec, &opts.crs_registry)?;

    let mut admit_inputs: Vec<Digest32> = lbsrc
        .sources
        .iter()
        .map(|s| {
            inputs
                .source_cas_roots
                .get(&s.source_id)
                .copied()
                .unwrap_or_else(|| Digest32::derive("FMT-CAS-1/source-sha256", &s.sha256.0))
        })
        .collect();
    admit_inputs.sort_by_key(|d| d.0);
    admit_inputs.dedup();

    let mut admit_outputs: Vec<(String, Digest32)> = lbsrc
        .sources
        .iter()
        .filter_map(|s| {
            let sr = s.role.opening_source_role()?;
            let d = inputs
                .source_cas_roots
                .get(&s.source_id)
                .copied()
                .unwrap_or_else(|| Digest32::derive("FMT-CAS-1/source-sha256", &s.sha256.0));
            Some(source_role_output_entry(sr.as_str(), d))
        })
        .collect();
    admit_outputs.sort_by(|a, b| a.0.cmp(&b.0));
    admit_outputs.dedup_by(|a, b| a.0 == b.0);

    let admit_receipt = StageReceipt {
        stage: 1,
        name: "admit".to_owned(),
        inputs: admit_inputs.clone(),
        outputs: admit_outputs,
        counts: vec![("sources_admitted".to_owned(), lbsrc.sources.len() as u64)],
        tolerances: lbsrc.tolerances,
    };

    // Collect `positional_accuracy_mm` per source for stage 7 (`B3D-WP-04-104`).
    let source_accuracies: Vec<SourceAccuracyEntry> = lbsrc
        .sources
        .iter()
        .map(|s| SourceAccuracyEntry {
            source_id: s.source_id.clone(),
            role: s.role,
            positional_accuracy_mm: s.positional_accuracy_mm,
        })
        .collect();

    // Stages 2 (parse), 3 (validate), and 4 (project) over every supplied source.
    let mut acc = Stage2To4Acc::default();

    for src in &lbsrc.sources {
        let Some(data) = inputs.sources.get(&src.source_id) else {
            // Non-coverage sources (e.g. DEM/ECO/Road) may be absent in coverage-only compiles;
            // still record identity transform receipt for manifest `inputs` order (`B3D-WP-04-64`).
            let def_d = opts
                .crs_registry
                .get_crs(manifest_crs.as_str())?
                .def_digest();
            acc.xforms_by_source.insert(
                src.source_id.clone(),
                TransformReceipt {
                    source: source_ref_for(&src.source_id),
                    from: lbsrc.grid.crs.clone(),
                    to: lbsrc.grid.crs.clone(),
                    from_def: def_d,
                    to_def: def_d,
                    axis_swap: false,
                    steps: Vec::new(),
                    registry: opts.crs_registry.digest(),
                },
            );
            continue;
        };

        let read_opts = ReadOptions {
            drop_zm: src.drop_zm,
        };

        match data {
            GeoSourceData::OpeningLossMask {
                crs_code,
                width,
                height,
                origin_mm,
                pixel_mm,
                mask,
            } => {
                admit_horizontal(crs_code, &opts.crs_registry)?;
                if *crs_code != manifest_crs {
                    return Err(ref_at(REF_132, "geo.compile.opening_mask_crs_mismatch"));
                }
                let (rings, dropped) = extract_opening_patches(
                    mask,
                    *width,
                    *height,
                    *origin_mm,
                    *pixel_mm,
                    opts.min_opening_pixels,
                    &src.source_id,
                )?;
                acc.opening_patches_dropped = acc.opening_patches_dropped.saturating_add(dropped);
                acc.opening_rings.extend(rings);

                let def_d = opts
                    .crs_registry
                    .get_crs(crs_code.as_str())?
                    .def_digest();
                acc.xforms_by_source.insert(
                    src.source_id.clone(),
                    TransformReceipt {
                        source: source_ref_for(&src.source_id),
                        from: CrsCode(crs_code.0.clone()),
                        to: lbsrc.grid.crs.clone(),
                        from_def: def_d,
                        to_def: def_d,
                        axis_swap: false,
                        steps: Vec::new(),
                        registry: opts.crs_registry.digest(),
                    },
                );
                let mask_bytes: Vec<u8> = mask.iter().map(|&b| u8::from(b)).collect();
                let d = Digest32::derive("FMT-LB-1/opening-mask", &mask_bytes);
                acc.parse_outputs.push((src.source_id.clone(), d));
                acc.validate_outputs.push((src.source_id.clone(), d));
                acc.project_outputs.push((src.source_id.clone(), d));
            }
            GeoSourceData::Shapefile {
                crs_code,
                unit_id_field,
                bytes,
            } => {
                let layer = shp::read_with_options(
                    &bytes.shp,
                    &bytes.shx,
                    &bytes.dbf,
                    bytes.prj.as_deref(),
                    if bytes.cpg.is_empty() {
                        None
                    } else {
                        Some(bytes.cpg.as_slice())
                    },
                    read_opts,
                )?;
                if !matches!(layer.crs, CrsEvidence::None) {
                    admit_horizontal_vector(crs_code, &layer.crs, &opts.crs_registry)?;
                } else {
                    admit_horizontal(crs_code, &opts.crs_registry)?;
                }
                ingest_vector_layer(
                    src,
                    crs_code,
                    unit_id_field,
                    &layer,
                    &manifest_crs,
                    &opts.crs_registry,
                    &mut acc,
                )?;
            }
            GeoSourceData::Wkt { crs_code, features } => {
                admit_horizontal(crs_code, &opts.crs_registry)?;
                let mut parsed_feats = Vec::with_capacity(features.len());
                for (fid, unit_key, wkt) in features {
                    let (geom, dzm) = from_wkt_with_options(wkt, read_opts)?;
                    acc.dropped_zm = acc.dropped_zm.saturating_add(dzm);
                    parsed_feats.push(Feature {
                        fid: *fid,
                        geometry: geom,
                        attrs: vec![("unit_key".to_owned(), GeoValue::Text(unit_key.clone()))],
                    });
                }
                let layer = Layer {
                    features: parsed_feats,
                    crs: CrsEvidence::None,
                    dropped_deleted: 0,
                    dropped_zm_ordinates: 0,
                };
                ingest_vector_layer(
                    src,
                    crs_code,
                    "unit_key",
                    &layer,
                    &manifest_crs,
                    &opts.crs_registry,
                    &mut acc,
                )?;
            }
            GeoSourceData::Wkb { crs_code, features } => {
                admit_horizontal(crs_code, &opts.crs_registry)?;
                let mut parsed_feats = Vec::with_capacity(features.len());
                for (fid, unit_key, wkb) in features {
                    let (geom, dzm) = from_wkb_with_options(wkb, read_opts)?;
                    acc.dropped_zm = acc.dropped_zm.saturating_add(dzm);
                    parsed_feats.push(Feature {
                        fid: *fid,
                        geometry: geom,
                        attrs: vec![("unit_key".to_owned(), GeoValue::Text(unit_key.clone()))],
                    });
                }
                let layer = Layer {
                    features: parsed_feats,
                    crs: CrsEvidence::None,
                    dropped_deleted: 0,
                    dropped_zm_ordinates: 0,
                };
                ingest_vector_layer(
                    src,
                    crs_code,
                    "unit_key",
                    &layer,
                    &manifest_crs,
                    &opts.crs_registry,
                    &mut acc,
                )?;
            }
            GeoSourceData::Layer {
                crs_code,
                unit_id_field,
                layer,
            } => {
                if !matches!(layer.crs, CrsEvidence::None) {
                    admit_horizontal_vector(crs_code, &layer.crs, &opts.crs_registry)?;
                } else {
                    admit_horizontal(crs_code, &opts.crs_registry)?;
                }
                ingest_vector_layer(
                    src,
                    crs_code,
                    unit_id_field,
                    layer,
                    &manifest_crs,
                    &opts.crs_registry,
                    &mut acc,
                )?;
            }
        }
    }

    let Stage2To4Acc {
        parsed_count,
        dropped_deleted,
        dropped_zm,
        validated_count,
        vertices_projected,
        opening_patches_dropped,
        mut parse_outputs,
        mut validate_outputs,
        mut project_outputs,
        xforms_by_source,
        overlay_polys,
        opening_rings,
    } = acc;

    parse_outputs.sort_by(|a, b| a.0.cmp(&b.0));
    validate_outputs.sort_by(|a, b| a.0.cmp(&b.0));
    project_outputs.sort_by(|a, b| a.0.cmp(&b.0));

    let parse_receipt = StageReceipt {
        stage: 2,
        name: "parse".to_owned(),
        inputs: admit_inputs.clone(),
        outputs: parse_outputs.clone(),
        counts: vec![
            ("dropped_deleted".to_owned(), dropped_deleted),
            ("dropped_zm_ordinates".to_owned(), dropped_zm),
            ("features_read".to_owned(), parsed_count),
        ],
        tolerances: lbsrc.tolerances,
    };

    let mut validate_inputs: Vec<Digest32> = parse_outputs.iter().map(|(_, d)| *d).collect();
    validate_inputs.sort_by_key(|d| d.0);
    validate_inputs.dedup();
    let validate_receipt = StageReceipt {
        stage: 3,
        name: "validate".to_owned(),
        inputs: validate_inputs,
        outputs: validate_outputs.clone(),
        counts: vec![("features_validated".to_owned(), validated_count)],
        tolerances: lbsrc.tolerances,
    };

    let mut project_inputs: Vec<Digest32> = validate_outputs.iter().map(|(_, d)| *d).collect();
    project_inputs.sort_by_key(|d| d.0);
    project_inputs.dedup();
    let project_receipt = StageReceipt {
        stage: 4,
        name: "project".to_owned(),
        inputs: project_inputs,
        outputs: project_outputs.clone(),
        counts: vec![
            ("opening_patches_dropped".to_owned(), opening_patches_dropped),
            ("vertices_projected".to_owned(), vertices_projected),
        ],
        tolerances: lbsrc.tolerances,
    };

    let mut unit_sources: BTreeMap<UnitRef, BTreeSet<String>> = BTreeMap::new();
    for p in &overlay_polys {
        let unit_opt = match p.layer {
            0 => StandId::new(&p.unit_key).ok().map(UnitRef::Stand),
            1 => ParcelId::new(&p.unit_key).ok().map(UnitRef::Parcel),
            2 => SmzId::new(&p.unit_key).ok().map(UnitRef::Smz),
            3 => SoilComponentId::new(&p.unit_key).ok().map(UnitRef::Soil),
            4 => EdgeId::new(&p.unit_key).ok().map(UnitRef::Road),
            5 => ExternalOpeningId::new(&p.unit_key)
                .ok()
                .map(UnitRef::ExternalOpening),
            _ => None,
        };
        if let Some(u) = unit_opt {
            unit_sources.entry(u).or_default().insert(p.source_id.clone());
        }
    }

    // Stage 5: exact rational zero-float overlay (`BD-137` Scope §§1–8).
    let grid = GridSpec {
        cell_m: lbsrc.grid.cell_m,
        tile_cells: lbsrc.grid.tile_cells,
        grid_origin_mm: lbsrc.grid.grid_origin_mm,
    };
    let mut overlay_res = overlay_grid(&grid, &overlay_polys, &opening_rings)?;
    overlay_res.opening_patches_dropped = opening_patches_dropped;

    // Promote off-property opening rings (`LbsrcSource.off_property == true`) onto slot 5
    // (`UnitRef::ExternalOpening`, `B3D-WP-04-22`, `OPEN-LB-7`) for faces lying outside any
    // `Stand` or `Parcel`, and enforce `B3D-WP-04-22` sparse storage (store only cells with at
    // least one non-empty coverage slot).
    let off_prop_sources: BTreeSet<&str> = lbsrc
        .sources
        .iter()
        .filter(|s| s.off_property && is_opening_role(s.role))
        .map(|s| s.source_id.as_str())
        .collect();
    let mut off_prop_opening_source: BTreeMap<String, String> = BTreeMap::new();
    for ring in &opening_rings {
        if off_prop_sources.contains(ring.source_id.as_str()) {
            off_prop_opening_source
                .entry(ring.opening_id.clone())
                .or_insert_with(|| ring.source_id.clone());
        }
    }
    if !overlay_res.cells.is_empty() {
        for cell in &mut overlay_res.cells {
            for f in &mut cell.faces {
                if f.slots[0].is_empty() && f.slots[1].is_empty() && !f.openings.is_empty() {
                    let promoted: Vec<String> = f
                        .openings
                        .iter()
                        .filter(|oid| off_prop_opening_source.contains_key(oid.as_str()))
                        .cloned()
                        .collect();
                    for oid in promoted {
                        f.openings.remove(&oid);
                        f.slots[5].insert(oid.clone());
                        if let Ok(eoid) = ExternalOpeningId::new(&oid)
                            && let Some(src_id) = off_prop_opening_source.get(&oid)
                        {
                            unit_sources
                                .entry(UnitRef::ExternalOpening(eoid))
                                .or_default()
                                .insert(src_id.clone());
                        }
                    }
                }
            }
        }
        overlay_res
            .cells
            .retain(|c| c.faces.iter().any(|f| f.slots.iter().any(|s| !s.is_empty())));
        let mut tiles_seen: BTreeSet<(i16, i16)> = BTreeSet::new();
        let mut faces_total = 0u64;
        let mut zero_area_faces = 0u64;
        for c in &overlay_res.cells {
            tiles_seen.insert((c.cell.tile_y, c.cell.tile_x));
            faces_total += c.faces.len() as u64;
            zero_area_faces += c.zero_area_faces;
        }
        overlay_res.cells_stored = overlay_res.cells.len() as u64;
        overlay_res.tiles_stored = tiles_seen.len() as u64;
        overlay_res.faces_total = faces_total;
        overlay_res.zero_area_faces = zero_area_faces;
    }

    // Filter to `only_tiles` if running a `--base/--ops` per-tile recompile (`B3D-WP-04-50`).
    let touched_tiles_vec = opts
        .only_tiles
        .as_ref()
        .map(|s| s.iter().copied().collect::<Vec<_>>());

    // Convert `OverlayResult` into `fforest-landbase` tables.
    struct FaceRecord {
        cell: CellId,
        idx: u16,
        area_cm2: u32,
        stands: Vec<StandId>,
        parcels: Vec<ParcelId>,
        smzs: Vec<SmzId>,
        soils: Vec<SoilComponentId>,
        roads: Vec<EdgeId>,
        ext_openings: Vec<ExternalOpeningId>,
    }

    let mut face_records = Vec::new();
    for cell in &overlay_res.cells {
        let tile = TileId {
            y: i32::from(cell.cell.tile_y),
            x: i32::from(cell.cell.tile_x),
        };
        if let Some(filter) = &opts.only_tiles
            && !filter.contains(&tile)
        {
            continue;
        }
        let cid = CellId {
            tile,
            row: cell.cell.row,
            col: cell.cell.col,
        };
        for f in &cell.faces {
            let mut stands = Vec::with_capacity(f.slots[0].len());
            for k in &f.slots[0] {
                stands.push(
                    StandId::new(k)
                        .map_err(|_| ref130_tile(tile, Some(cid), "invalid_stand_id", &producer_label))?,
                );
            }
            let mut parcels = Vec::with_capacity(f.slots[1].len());
            for k in &f.slots[1] {
                parcels.push(
                    ParcelId::new(k)
                        .map_err(|_| ref130_tile(tile, Some(cid), "invalid_parcel_id", &producer_label))?,
                );
            }
            let mut smzs = Vec::with_capacity(f.slots[2].len());
            for k in &f.slots[2] {
                smzs.push(
                    SmzId::new(k)
                        .map_err(|_| ref130_tile(tile, Some(cid), "invalid_smz_id", &producer_label))?,
                );
            }
            let mut soils = Vec::with_capacity(f.slots[3].len());
            for k in &f.slots[3] {
                soils.push(
                    SoilComponentId::new(k)
                        .map_err(|_| ref130_tile(tile, Some(cid), "invalid_soil_id", &producer_label))?,
                );
            }
            let mut roads = Vec::with_capacity(f.slots[4].len());
            for k in &f.slots[4] {
                roads.push(
                    EdgeId::new(k)
                        .map_err(|_| ref130_tile(tile, Some(cid), "invalid_road_id", &producer_label))?,
                );
            }
            let mut ext_openings = Vec::with_capacity(f.slots[5].len());
            for k in &f.slots[5] {
                ext_openings.push(
                    ExternalOpeningId::new(k)
                        .map_err(|_| ref130_tile(tile, Some(cid), "invalid_ext_opening_id", &producer_label))?,
                );
            }
            face_records.push(FaceRecord {
                cell: cid,
                idx: f.idx,
                area_cm2: f.area_cm2,
                stands,
                parcels,
                smzs,
                soils,
                roads,
                ext_openings,
            });
        }
    }

    let (dict_stand, idx_stand) = build_layer_dict(
        face_records.iter().map(|f| f.stands.clone()),
        |s| s.as_str().as_bytes(),
        &producer_label,
    )?;
    let (dict_parcel, idx_parcel) = build_layer_dict(
        face_records.iter().map(|f| f.parcels.clone()),
        |s| s.as_str().as_bytes(),
        &producer_label,
    )?;
    let (dict_smz, idx_smz) = build_layer_dict(
        face_records.iter().map(|f| f.smzs.clone()),
        |s| s.as_str().as_bytes(),
        &producer_label,
    )?;
    let (dict_soil, idx_soil) = build_layer_dict(
        face_records.iter().map(|f| f.soils.clone()),
        |s| s.as_str().as_bytes(),
        &producer_label,
    )?;
    let (dict_road, idx_road) = build_layer_dict(
        face_records.iter().map(|f| f.roads.clone()),
        |s| s.as_str().as_bytes(),
        &producer_label,
    )?;
    let (dict_external_opening, idx_ext) = build_layer_dict(
        face_records.iter().map(|f| f.ext_openings.clone()),
        |s| s.as_str().as_bytes(),
        &producer_label,
    )?;

    let mut atoms_by_tile: BTreeMap<TileId, Vec<CoverageAtom>> = BTreeMap::new();
    let mut flat_atoms = Vec::with_capacity(face_records.len());
    let mut cov_map: BTreeMap<(CellId, UnitRef), u64> = BTreeMap::new();
    let mut all_stands_set: BTreeSet<StandId> = BTreeSet::new();

    for f in &face_records {
        let sk: Vec<Vec<u8>> = f.stands.iter().map(|x| x.as_str().as_bytes().to_vec()).collect();
        let pk: Vec<Vec<u8>> = f.parcels.iter().map(|x| x.as_str().as_bytes().to_vec()).collect();
        let zk: Vec<Vec<u8>> = f.smzs.iter().map(|x| x.as_str().as_bytes().to_vec()).collect();
        let ok: Vec<Vec<u8>> = f.soils.iter().map(|x| x.as_str().as_bytes().to_vec()).collect();
        let rk: Vec<Vec<u8>> = f.roads.iter().map(|x| x.as_str().as_bytes().to_vec()).collect();
        let ek: Vec<Vec<u8>> = f
            .ext_openings
            .iter()
            .map(|x| x.as_str().as_bytes().to_vec())
            .collect();
        let slots = [
            idx_stand[&sk],
            idx_parcel[&pk],
            idx_smz[&zk],
            idx_soil[&ok],
            idx_road[&rk],
            idx_ext[&ek],
        ];
        let atom = CoverageAtom {
            cell: f.cell,
            idx: f.idx,
            slots,
            area_cm2: f.area_cm2,
        };
        atoms_by_tile.entry(f.cell.tile).or_default().push(atom);
        flat_atoms.push(atom);

        let a64 = u64::from(f.area_cm2);
        for s in &f.stands {
            all_stands_set.insert(s.clone());
            *cov_map.entry((f.cell, UnitRef::Stand(s.clone()))).or_default() += a64;
        }
        for p in &f.parcels {
            *cov_map.entry((f.cell, UnitRef::Parcel(p.clone()))).or_default() += a64;
        }
        for z in &f.smzs {
            *cov_map.entry((f.cell, UnitRef::Smz(z.clone()))).or_default() += a64;
        }
        for so in &f.soils {
            *cov_map.entry((f.cell, UnitRef::Soil(so.clone()))).or_default() += a64;
        }
        for rd in &f.roads {
            *cov_map.entry((f.cell, UnitRef::Road(rd.clone()))).or_default() += a64;
        }
        for eo in &f.ext_openings {
            *cov_map
                .entry((f.cell, UnitRef::ExternalOpening(eo.clone())))
                .or_default() += a64;
        }
    }

    let mut atoms = Vec::with_capacity(atoms_by_tile.len());
    let mut tile_sums = Vec::with_capacity(atoms_by_tile.len());
    let mut stored_tiles = BTreeSet::new();
    for (tile, mut group) in atoms_by_tile {
        group.sort_by_key(|a| (a.cell.row, a.cell.col, a.idx));
        stored_tiles.insert(tile);
        let mut sum: u64 = 0;
        for a in &group {
            sum = sum
                .checked_add(u64::from(a.area_cm2))
                .ok_or_else(|| ref130_tile(tile, None, "tile_sum_overflow", &producer_label))?;
        }
        atoms.push(TileAtomGroup { tile, atoms: group });
        tile_sums.push(TileSumRow {
            tile,
            area_cm2: sum,
        });
    }

    let mut coverage = Vec::with_capacity(cov_map.len());
    let mut area_totals: BTreeMap<UnitRef, u64> = BTreeMap::new();
    for ((cell, unit), sum) in cov_map {
        if sum == 0 {
            continue;
        }
        let area_cm2 = u32::try_from(sum)
            .map_err(|_| ref130_tile(cell.tile, Some(cell), "unit_cell_area_overflow", &producer_label))?;
        coverage.push(Coverage {
            cell,
            unit: unit.clone(),
            area_cm2,
        });
        if matches!(unit, UnitRef::Stand(_) | UnitRef::Parcel(_)) {
            let tot = area_totals.entry(unit).or_default();
            *tot = tot
                .checked_add(sum)
                .ok_or_else(|| ref130("unit_total_overflow", &producer_label))?;
        }
    }

    // `areas` table: Stand & Parcel, `EvidenceClass::Derived` (tag 0), `area_bound` in u128.
    let proj_ppm = lbsrc.tolerances[2];
    let mut areas = Vec::with_capacity(area_totals.len());
    for (unit, total_cm2) in &area_totals {
        let area_qty = ExactQty::new(i128::from(*total_cm2), 4, UNIT_SQUARE_METRE);
        let bound_qty = area_bound(&area_qty, proj_ppm);
        areas.push(AreaRow {
            unit: unit.clone(),
            area: AreaGis {
                area: area_qty,
                bound: bound_qty,
                class: fforest_core::units::EvidenceClass::Derived,
            },
        });
    }
    areas.sort_by(|a, b| a.unit.cmp(&b.unit));

    // Default HarvestUnits + UnitFormation + per-Stand ExactFaces footprints (`B3D-WP-04-101`, `-106`).
    let all_stands: Vec<StandId> = all_stands_set.iter().cloned().collect();
    let formed = default_units(&all_stands);
    let mut harvest_units = Vec::with_capacity(formed.len());
    let mut unit_formation = Vec::with_capacity(formed.len());
    for (idx, (stands, form)) in formed.into_iter().enumerate() {
        let uid = UnitId(u32::try_from(idx).map_err(|_| ref130("hu_id_overflow", &producer_label))?);
        let mut total_cm2: u64 = 0;
        for s in &stands {
            let a = area_totals
                .get(&UnitRef::Stand(s.clone()))
                .copied()
                .unwrap_or(0);
            total_cm2 = total_cm2
                .checked_add(a)
                .ok_or_else(|| ref130("hu_area_overflow", &producer_label))?;
        }
        let area_qty = ExactQty::new(i128::from(total_cm2), 4, UNIT_SQUARE_METRE);
        let bound_qty = area_bound(&area_qty, proj_ppm);
        harvest_units.push(HarvestUnit {
            id: uid,
            stands,
            area: AreaGis {
                area: area_qty,
                bound: bound_qty,
                class: fforest_core::units::EvidenceClass::Derived,
            },
        });
        unit_formation.push(UnitFormation {
            unit: uid,
            source: form,
        });
    }
    validate_units(&harvest_units, &unit_formation, &all_stands)
        .map_err(|_| ref130("validate_units_failed", &producer_label))?;

    let mut footprint_map: BTreeMap<(Digest32, u8, Digest32), FootprintRow> = BTreeMap::new();
    for (_stand, fp) in stand_footprints(&flat_atoms, &dict_stand) {
        let (tag, gd) = match fp.granularity {
            fforest_core::ids::FootprintGranularity::ExactFaces { faces } => (0u8, faces),
            fforest_core::ids::FootprintGranularity::ConservativeEnvelope { faces, .. } => {
                (1u8, faces)
            }
        };
        footprint_map.entry((fp.atoms, tag, gd)).or_insert(fp);
    }
    let footprints: Vec<FootprintRow> = footprint_map.into_values().collect();

    // Stage 10 manifest assembly: tile-center convergence via L-02 CRS, sorted `inputs` + `transforms`.
    let tile_span_m = f64::from(lbsrc.grid.tile_cells) * f64::from(lbsrc.grid.cell_m);
    let origin_x_m = (lbsrc.grid.grid_origin_mm[0] as f64) / 1_000.0;
    let origin_y_m = (lbsrc.grid.grid_origin_mm[1] as f64) / 1_000.0;
    let mut convergence = Vec::with_capacity(stored_tiles.len());
    for tile in &stored_tiles {
        let cx = origin_x_m + (f64::from(tile.x) + 0.5) * tile_span_m;
        let cy = origin_y_m + (f64::from(tile.y) + 0.5) * tile_span_m;
        let conv_e4 = convergence_e4_at(&opts.crs_registry, &manifest_crs, cx, cy)?;
        convergence.push((*tile, conv_e4));
    }

    let input_pairs = sorted_source_inputs(lbsrc, corpus)?;
    let mut transforms = Vec::with_capacity(input_pairs.len());
    let mut transform_digests = Vec::with_capacity(input_pairs.len());
    for (si, lsrc) in &input_pairs {
        let rec = xforms_by_source
            .get(&lsrc.source_id)
            .cloned()
            .unwrap_or_else(|| {
                let def_d = opts
                    .crs_registry
                    .get_crs(manifest_crs.as_str())
                    .map(|r| r.def_digest())
                    .unwrap_or_else(|_| Digest32::derive("FMT-CRS-1/def", lbsrc.grid.crs.0.as_bytes()));
                TransformReceipt {
                    source: si.source,
                    from: lbsrc.grid.crs.clone(),
                    to: lbsrc.grid.crs.clone(),
                    from_def: def_d,
                    to_def: def_d,
                    axis_swap: false,
                    steps: Vec::new(),
                    registry: opts.crs_registry.digest(),
                }
            });
        transform_digests.push(rec.digest());
        transforms.push(rec);
    }
    let manifest_inputs: Vec<SourceInput> = input_pairs.into_iter().map(|(si, _)| si).collect();

    // Coverage-only seal copies declared `[metric]` bounds (`BD-137` Scope §9) and writes zero
    // `knownness` rows so terrain/openings/topology all read `Unknown(NoEvidence)` (`Scope §14`).
    let manifest = LandbaseManifest {
        crs: lbsrc.grid.crs.clone(),
        vertical_ref: lbsrc.grid.vertical_ref.clone(),
        metric: LocalMetricSpec {
            max_scale_anisotropy_ppm: lbsrc.metric.max_scale_anisotropy_ppm,
            max_tile_convergence_var_ddeg: lbsrc.metric.max_tile_convergence_var_ddeg,
            slope_err_permille: lbsrc.metric.slope_err_permille,
        },
        cell_m: lbsrc.grid.cell_m,
        tile_cells: lbsrc.grid.tile_cells,
        terrain_subgrid_m: None,
        convergence,
        inputs: manifest_inputs,
        producer: Producer::FforestGeo {
            version: opts.geo_version.clone(),
        },
        grid_origin_mm: lbsrc.grid.grid_origin_mm,
        transforms: transform_digests,
        tolerances: lbsrc.tolerances,
        horizon_start: lbsrc.horizon_start,
    };

    let mut tables = Tables::empty();
    tables.areas = areas;
    tables.atoms = atoms;
    tables.coverage = coverage;
    tables.dict_stand = dict_stand;
    tables.dict_parcel = dict_parcel;
    tables.dict_smz = dict_smz;
    tables.dict_soil = dict_soil;
    tables.dict_road = dict_road;
    tables.dict_external_opening = dict_external_opening;
    tables.footprints = footprints;
    tables.harvest_units = harvest_units;
    tables.tile_sums = tile_sums;
    tables.transforms = transforms;
    tables.unit_formation = unit_formation;

    let stored_cells_count = face_records
        .iter()
        .map(|f| f.cell)
        .collect::<BTreeSet<_>>()
        .len() as u64;
    let zero_area_faces_count = face_records.iter().filter(|f| f.area_cm2 == 0).count() as u64;

    Ok(Stage1To5State {
        producer_label,
        manifest_crs,
        manifest_vspec,
        grid,
        overlay: overlay_res,
        manifest,
        tables,
        source_accuracies,
        unit_sources,
        touched_tiles: touched_tiles_vec,
        stage_1_to_4_receipts: vec![
            admit_receipt,
            parse_receipt,
            validate_receipt,
            project_receipt,
        ],
        project_outputs,
        stored_cells_count,
        faces_count: face_records.len() as u64,
        opening_patches_dropped,
        opening_rings_count: opening_rings.len() as u64,
        stored_tiles_count: stored_tiles.len() as u64,
        zero_area_faces_count,
        tolerances: lbsrc.tolerances,
    })
}

/// Run stage-10 membership validation, receipt assembly (stages 1–5 + optional 6–9 + 10),
/// `check_inv_lb1`, `BD-121` encoding, and `fforest_landbase::load` self-verification.
pub(super) fn seal_geo_artifact(
    state: Stage1To5State,
    mut extra_receipts: Vec<StageReceipt>,
) -> Result<GeoCompiled, Refusal> {
    // Explicit `BD-137` Scope §8 membership / row-key / cell-sum validation before seal.
    validate_table_memberships(
        &state.tables,
        state.manifest.tile_cells,
        state.grid.cell_area_cm2(),
        &state.producer_label,
    )?;

    // Compute table digests so stage 5 (`overlay`) and stage 10 (`seal`) carry exact digests.
    let draft = LandbaseArtifact {
        manifest: state.manifest,
        tables: state.tables,
        amendment: None,
    };
    let all_digests = compute_table_digests(&draft)?;
    let digest_map: BTreeMap<&'static str, Digest32> = all_digests.iter().copied().collect();

    let mut overlay_inputs: Vec<Digest32> = state.project_outputs.iter().map(|(_, d)| *d).collect();
    overlay_inputs.sort_by_key(|d| d.0);
    overlay_inputs.dedup();
    let mut overlay_outputs: Vec<(String, Digest32)> = [
        "atoms",
        "coverage",
        "dict_external_opening",
        "dict_parcel",
        "dict_road",
        "dict_smz",
        "dict_soil",
        "dict_stand",
        "tile_sums",
    ]
    .iter()
    .map(|&k| (k.to_owned(), digest_map[k]))
    .collect();
    overlay_outputs.sort_by(|a, b| a.0.cmp(&b.0));

    let overlay_receipt = StageReceipt {
        stage: 5,
        name: "overlay".to_owned(),
        inputs: overlay_inputs,
        outputs: overlay_outputs,
        counts: vec![
            ("cells_stored".to_owned(), state.stored_cells_count),
            ("faces".to_owned(), state.faces_count),
            ("opening_patches_dropped".to_owned(), state.opening_patches_dropped),
            ("opening_rings".to_owned(), state.opening_rings_count),
            ("tiles_stored".to_owned(), state.stored_tiles_count),
            ("zero_area_faces".to_owned(), state.zero_area_faces_count),
        ],
        tolerances: state.tolerances,
    };

    let mut seal_inputs: Vec<Digest32> = all_digests
        .iter()
        .filter(|(k, _)| *k != "receipts")
        .map(|(_, d)| *d)
        .collect();
    seal_inputs.sort_by_key(|d| d.0);
    seal_inputs.dedup();
    let mut seal_outputs: Vec<(String, Digest32)> = all_digests
        .into_iter()
        .filter(|(k, _)| *k != "receipts")
        .map(|(k, d)| (k.to_owned(), d))
        .collect();
    seal_outputs.sort_by(|a, b| a.0.cmp(&b.0));

    let seal_receipt = StageReceipt {
        stage: 10,
        name: "seal".to_owned(),
        inputs: seal_inputs,
        outputs: seal_outputs,
        counts: vec![("tables".to_owned(), (TABLE_KEYS.len() - 1) as u64)],
        tolerances: state.tolerances,
    };

    extra_receipts.sort_by_key(|r| r.stage);
    let mut receipts = state.stage_1_to_4_receipts;
    receipts.push(overlay_receipt);
    receipts.extend(extra_receipts);
    receipts.push(seal_receipt);

    let mut artifact = draft;
    artifact.tables.receipts = receipts;

    // Stage 10 check, encode, and re-load (`BD-137` Scope §11, `B3D-WP-04-26`).
    check_inv_lb1(&artifact)?;
    let sealed = encode(&artifact)?;
    let _loaded = load(&sealed.bytes, &sealed.id)?;

    Ok(GeoCompiled {
        sealed,
        artifact,
        source_accuracies: state.source_accuracies,
        touched_tiles: state.touched_tiles,
    })
}

#[derive(Default)]
struct Stage2To4Acc {
    parsed_count: u64,
    dropped_deleted: u64,
    dropped_zm: u64,
    validated_count: u64,
    vertices_projected: u64,
    opening_patches_dropped: u64,
    parse_outputs: Vec<(String, Digest32)>,
    validate_outputs: Vec<(String, Digest32)>,
    project_outputs: Vec<(String, Digest32)>,
    xforms_by_source: BTreeMap<String, TransformReceipt>,
    overlay_polys: Vec<OverlayPolygon>,
    opening_rings: Vec<OpeningRing>,
}

fn ingest_vector_layer(
    src: &LbsrcSource,
    crs_code: &EpsgCode,
    unit_id_field: &str,
    layer: &Layer,
    manifest_crs: &EpsgCode,
    registry: &CrsRegistry,
    acc: &mut Stage2To4Acc,
) -> Result<(), Refusal> {
    let slot_opt = coverage_slot_for_role(src.role);
    let opening = is_opening_role(src.role);
    let polygon_layer = slot_opt.is_some() || opening;

    acc.parsed_count = acc.parsed_count.saturating_add(layer.features.len() as u64);
    acc.dropped_deleted = acc.dropped_deleted.saturating_add(layer.dropped_deleted);
    acc.dropped_zm = acc.dropped_zm.saturating_add(layer.dropped_zm_ordinates);

    // Stage 3: OGC SF 1.2.1 exact L-05 validation in source CRS (`B3D-WP-04-66`).
    for feat in &layer.features {
        validate(
            &feat.geometry,
            &FeatureRef::stage3(&src.source_id, feat.fid, polygon_layer),
        )?;
        acc.validated_count = acc.validated_count.saturating_add(1);
    }

    // Stage 4: deterministic L-02 projection + half-to-even mm quantization (`BD-136`).
    let (layer_mm, geo_rcpt) =
        project_layer(&src.source_id, layer, crs_code, manifest_crs, registry)?;
    acc.vertices_projected = acc.vertices_projected.saturating_add(layer_mm.vertices_projected);
    let lb_rcpt = map_transform_receipt(&src.source_id, &geo_rcpt);
    acc.xforms_by_source.insert(src.source_id.clone(), lb_rcpt);

    // Re-validate quantized rings (`B3D-WP-04-66`) and push into stage-5 overlay inputs.
    let mut layer_digest_acc = Vec::new();
    layer_digest_acc.extend_from_slice(src.source_id.as_bytes());

    for feat in &layer_mm.features {
        validate_quantized(
            &feat.geometry,
            &FeatureRef::stage5_quantized(&src.source_id, feat.fid, polygon_layer),
        )?;
        let unit_key = extract_unit_key(&feat.attrs, unit_id_field, feat.fid)?;
        layer_digest_acc.extend_from_slice(&feat.fid.to_le_bytes());
        layer_digest_acc.extend_from_slice(unit_key.as_bytes());

        let mut push_poly = |poly: &PolygonMm| {
            for pt in &poly.exterior.0 {
                layer_digest_acc.extend_from_slice(&pt[0].to_le_bytes());
                layer_digest_acc.extend_from_slice(&pt[1].to_le_bytes());
            }
            if let Some(slot) = slot_opt {
                acc.overlay_polys.push(OverlayPolygon {
                    layer: slot,
                    unit_key: unit_key.clone(),
                    source_id: src.source_id.clone(),
                    fid: feat.fid,
                    polygon: poly.clone(),
                });
            } else if opening {
                acc.opening_rings.push(OpeningRing {
                    opening_id: unit_key.clone(),
                    source_id: src.source_id.clone(),
                    fid: feat.fid,
                    polygon: poly.clone(),
                });
            }
        };

        match &feat.geometry {
            GeometryMm::Polygon(p) => push_poly(p),
            GeometryMm::MultiPolygon(ps) => {
                for p in ps {
                    push_poly(p);
                }
            }
            _ => {
                if polygon_layer {
                    return Err(ref_at(
                        REF_131,
                        &format!(
                            "geo.vector.invalid.stage5.src_{}.fid_{}.non_polygon",
                            loc_seg(&src.source_id),
                            feat.fid
                        ),
                    ));
                }
            }
        }
    }

    let ld = Digest32::derive("FMT-LB-1/geo-layer", &layer_digest_acc);
    acc.parse_outputs.push((src.source_id.clone(), ld));
    acc.validate_outputs.push((src.source_id.clone(), ld));
    acc.project_outputs.push((src.source_id.clone(), ld));
    Ok(())
}

/// Determine the set of [`TileId`]s touched by an amendment's recompiling ops (`B3D-WP-04-50`).
pub fn touched_tiles_for_amendment(base: &Landbase, ops: &[AmendOp]) -> BTreeSet<TileId> {
    let mut tiles = BTreeSet::new();
    for op in ops {
        match op {
            AmendOp::RefineFace { face, .. } => {
                tiles.insert(face.key().0.tile);
            }
            AmendOp::AddTerrainTile(tile) => {
                tiles.insert(*tile);
            }
            AmendOp::SplitStand { stand, .. } => {
                let target = UnitRef::Stand(stand.clone());
                for cov in &base.tables().coverage {
                    if cov.unit == target {
                        tiles.insert(cov.cell.tile);
                    }
                }
            }
            AmendOp::ReplaceSource(_) => {
                for g in &base.tables().atoms {
                    tiles.insert(g.tile);
                }
            }
            AmendOp::MergeStands(_) | AmendOp::AddOpening(_) | AmendOp::ReclassifyOpening { .. } => {}
        }
    }
    tiles
}

/// Load a directory of mirrored source files for `--producer fforest-geo --source-dir <dir>`
/// (`BD-137` leaf CLI integration). Supports:
/// - `<source_id>.shp` (+ `.shx`, `.dbf`, optional `.prj`, `.cpg`)
/// - `<source_id>.wkt.csv` (`fid,unit_key,crs,wkt`)
pub fn load_geo_inputs_from_dir(
    source_dir: &Path,
    lbsrc: &Lbsrc,
) -> Result<GeoCompileInputs, Refusal> {
    let mut out = GeoCompileInputs::default();
    for src in &lbsrc.sources {
        // Non-polygon roles (DEM/Eco/Hydro) and polyline Road centerlines load via stage 6–9
        // (`load_geo_stage6_to_9_inputs_from_dir`), not stage-5 polygon coverage slots.
        if matches!(src.role, LbsrcRole::Dem | LbsrcRole::Eco | LbsrcRole::Hydro) {
            continue;
        }
        if src.role == LbsrcRole::Road && disk_load::road_file_is_polyline(source_dir, src) {
            continue;
        }
        let base_shp = source_dir.join(format!("{}.shp", src.source_id));
        let base_wkt = source_dir.join(format!("{}.wkt.csv", src.source_id));
        if base_shp.is_file() {
            let shp_b = fs::read(&base_shp)
                .map_err(|_| ref_at(REF_267, "geo.source.missing_shp"))?;
            let shx_b = fs::read(source_dir.join(format!("{}.shx", src.source_id)))
                .map_err(|_| ref_at(REF_267, "geo.source.missing_shx"))?;
            let dbf_b = fs::read(source_dir.join(format!("{}.dbf", src.source_id)))
                .map_err(|_| ref_at(REF_267, "geo.source.missing_dbf"))?;
            let prj_b = fs::read(source_dir.join(format!("{}.prj", src.source_id))).ok();
            let cpg_b = fs::read(source_dir.join(format!("{}.cpg", src.source_id))).ok();
            let crs_hint_path = source_dir.join(format!("{}.crs", src.source_id));
            let crs_str = if crs_hint_path.is_file() {
                fs::read_to_string(&crs_hint_path)
                    .map_err(|_| ref_at(REF_267, "geo.source.missing_crs_hint"))?
                    .trim()
                    .to_owned()
            } else {
                lbsrc.grid.crs.0.clone()
            };
            let crs_code = EpsgCode::new(crs_str);
            let cas_root = fforest_core::cas::root(&shp_b)
                .map_err(|_| ref_at(REF_218, "geo.source.cas_root"))?;
            out.source_cas_roots.insert(src.source_id.clone(), cas_root);
            out.sources.insert(
                src.source_id.clone(),
                GeoSourceData::Shapefile {
                    crs_code,
                    unit_id_field: "unit_key".to_owned(),
                    bytes: ShapefileBytes {
                        shp: shp_b,
                        shx: shx_b,
                        dbf: dbf_b,
                        prj: prj_b,
                        cpg: cpg_b.unwrap_or_default(),
                    },
                },
            );
        } else if base_wkt.is_file() {
            let raw = fs::read(&base_wkt)
                .map_err(|_| ref_at(REF_267, "geo.source.missing_wkt_csv"))?;
            let cas_root = fforest_core::cas::root(&raw)
                .map_err(|_| ref_at(REF_218, "geo.source.cas_root"))?;
            let (hdr, rows) = parse_rfc4180_csv(&raw)?;
            if hdr.len() != 4
                || hdr[0] != "fid"
                || hdr[1] != "unit_key"
                || hdr[2] != "crs"
                || hdr[3] != "wkt"
            {
                return Err(ref_at(REF_218, "geo.source.bad_wkt_csv_header"));
            }
            let mut crs_code_opt: Option<EpsgCode> = None;
            let mut features = Vec::with_capacity(rows.len());
            for row in rows {
                if row.len() != 4 {
                    return Err(ref_at(REF_218, "geo.source.bad_wkt_csv_row"));
                }
                let fid: u64 = row[0]
                    .parse()
                    .map_err(|_| ref_at(REF_218, "geo.source.bad_wkt_fid"))?;
                let row_crs = EpsgCode::new(row[2].clone());
                match &crs_code_opt {
                    None => crs_code_opt = Some(row_crs),
                    Some(prev) if *prev != row_crs => {
                        return Err(ref_at(REF_132, "geo.source.mixed_crs_in_layer"));
                    }
                    Some(_) => {}
                }
                features.push((fid, row[1].clone(), row[3].clone()));
            }
            let crs_code = match crs_code_opt {
                Some(c) => c,
                None => EpsgCode::new(lbsrc.grid.crs.0.clone()),
            };
            out.source_cas_roots.insert(src.source_id.clone(), cas_root);
            out.sources.insert(
                src.source_id.clone(),
                GeoSourceData::Wkt { crs_code, features },
            );
        }
    }
    Ok(out)
}

fn write_synced(path: &Path, bytes: &[u8]) -> Result<(), Refusal> {
    let mut f = File::create(path)
        .map_err(|_| ref_at(REF_553, "geo.stage.create_failed"))?;
    f.write_all(bytes)
        .map_err(|_| ref_at(REF_553, "geo.stage.write_failed"))?;
    f.sync_all()
        .map_err(|_| ref_at(REF_553, "geo.stage.fsync_failed"))
}

fn geo_companions(compiled: &GeoCompiled) -> Result<Vec<(&'static str, Vec<u8>)>, Refusal> {
    let artifact = &compiled.artifact;
    let sealed = &compiled.sealed;
    let loaded = load(&sealed.bytes, &sealed.id)?;
    if loaded.tables().receipts != artifact.tables.receipts {
        return Err(ref_at(REF_218, "geo.stage.receipts_mismatch"));
    }
    let roots = compute_table_digests(artifact)?;
    if root_from_digests(&roots, artifact.manifest.manifest_digest()) != sealed.id {
        return Err(ref_at(REF_218, "geo.stage.root_mismatch"));
    }
    let entries = roots
        .into_iter()
        .map(|(k, d)| (k.to_owned(), d.to_value()))
        .collect();
    let table_roots_p8 =
        canonical::to_bytes(&Value::Object(entries)).expect("canonical table digests");

    let receipts_val: Vec<Value> = artifact
        .tables
        .receipts
        .iter()
        .map(|r| {
            Value::Object(vec![
                (
                    "counts".to_owned(),
                    Value::Array(
                        r.counts
                            .iter()
                            .map(|(k, v)| {
                                Value::Array(vec![Value::str(k), Value::Int(i128::from(*v))])
                            })
                            .collect(),
                    ),
                ),
                ("inputs".to_owned(), r.inputs.to_value()),
                ("name".to_owned(), Value::str(&r.name)),
                (
                    "outputs".to_owned(),
                    Value::Array(
                        r.outputs
                            .iter()
                            .map(|(k, d)| Value::Array(vec![Value::str(k), d.to_value()]))
                            .collect(),
                    ),
                ),
                ("stage".to_owned(), Value::Int(i128::from(r.stage))),
                (
                    "tolerances".to_owned(),
                    Value::Array(
                        r.tolerances
                            .iter()
                            .map(|&t| Value::Int(i128::from(t)))
                            .collect(),
                    ),
                ),
            ])
        })
        .collect();
    let receipts_p8 = canonical::to_bytes(&Value::Array(receipts_val)).expect("canonical receipts");

    let mut out = vec![
        ("manifest.json", artifact.manifest.to_p8()),
        ("table_roots.json", table_roots_p8),
        ("receipts.json", receipts_p8),
    ];
    if let Some(tiles) = &compiled.touched_tiles {
        let tile_vals: Vec<Value> = tiles.iter().map(TileId::to_value).collect();
        let tiles_p8 = canonical::to_bytes(&Value::Array(tile_vals)).expect("canonical tiles");
        out.push(("recompiled_tiles.json", tiles_p8));
    }
    Ok(out)
}

/// Atomically publish a sealed `Producer::FforestGeo` artifact under
/// `<root>/staging/FMT-LB-1/<root_hex>/` (`B3D-WP-04-07`). Never writes to `mirror/` or
/// `exchange/` and leaves no partial directory on failure.
pub fn stage_geo_artifact(
    root: &Path,
    compiled: &GeoCompiled,
    fault: StageFault,
) -> Result<PathBuf, Refusal> {
    let final_dir = staging_dir("FMT-LB-1", &compiled.sealed.id.0, root)?;
    let companions = geo_companions(compiled)?;
    if final_dir
        .try_exists()
        .map_err(|_| ref_at(REF_553, "geo.stage.stat_failed"))?
    {
        let existing_bytes = fs::read(final_dir.join("artifact.lb1"))
            .map_err(|_| ref_at(REF_553, "geo.stage.read_existing_failed"))?;
        if existing_bytes != compiled.sealed.bytes {
            return Err(ref_at(REF_218, "geo.stage.existing_mismatch"));
        }
        return Ok(final_dir);
    }
    let parent = final_dir.parent().expect("staging_dir always has parent");
    let tmp_dir = fresh_oracle_dir(parent, "tmp-geo")?;
    let populate = || -> Result<(), Refusal> {
        write_synced(&tmp_dir.join("artifact.lb1"), &compiled.sealed.bytes)?;
        for (name, bytes) in &companions {
            write_synced(&tmp_dir.join(name), bytes)?;
        }
        if let Ok(dir_fh) = File::open(&tmp_dir) {
            let _ = dir_fh.sync_all();
        }
        if fault == StageFault::BeforeRename {
            return Err(ref_at(REF_553, "geo.stage.injected_before_rename"));
        }
        Ok(())
    };
    if let Err(e) = populate() {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(e);
    }
    if fs::rename(&tmp_dir, &final_dir).is_err() {
        let _ = fs::remove_dir_all(&tmp_dir);
        if !final_dir.exists() {
            return Err(ref_at(REF_553, "geo.stage.rename_failed"));
        }
        let existing_bytes = fs::read(final_dir.join("artifact.lb1"))
            .map_err(|_| ref_at(REF_553, "geo.stage.read_existing_failed"))?;
        if existing_bytes != compiled.sealed.bytes {
            return Err(ref_at(REF_218, "geo.stage.existing_mismatch"));
        }
    } else if let Ok(parent_fh) = File::open(parent) {
        let _ = parent_fh.sync_all();
    }
    Ok(final_dir)
}

/// Validate `--producer fforest-geo` flags before reading sources (`B3D-WP-04-107`).
pub fn check_geo_cli_flags(flags: &BTreeMap<String, String>) -> Result<(), Refusal> {
    for forbidden in [
        "--csv-dir",
        "--recipe",
        "--tools",
        "--oracle-version",
        "--oracle-sha256",
    ] {
        if flags.contains_key(forbidden) {
            return Err(ref_at(REF_110, "ingest.landbase.geo_with_oracle_flag"));
        }
    }
    Ok(())
}

/// Verify a sealed artifact's SHA-256 bytes and re-run `load` (`BD-137` seal self-check).
pub fn verify_sealed_bytes(bytes: &[u8], expected: &LandbaseId) -> Result<(Landbase, String), Refusal> {
    let lb = load(bytes, expected)?;
    let hex = sha256(bytes).to_string();
    Ok((lb, hex))
}
