//! Integration test for `BD-138`: compiles the fixture basket (`basket_small` + 30 m & 10 m
//! DEM tiles, roads, stream, owner cut polygons, LCMS loss raster, FBFM40 fuel grid, ECOMAP
//! subsections, and an off-property `ExternalOpening`) through stages 1–10 and verifies
//! `INV-LB-1` on every tile via `fforest_landbase::load` plus all stage 6–9 tables & receipts.

use std::collections::BTreeMap;

use fforest_core::authz::Label;
use fforest_core::cas;
use fforest_core::data_contract::{
    DataSourceRecord, EcoUnitCode, LicenceSet, LicenceTier, MvcTier, ValidationCorpusManifest,
    encode as p8_encode,
};
use fforest_core::ids::{
    Digest32, ExternalOpeningId, MarketNodeId, Sha256, StandId, TileId, UnitId,
};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::Known;
use fforest_geo::crs::EpsgCode;
use fforest_geo::raster::terrain::{LocalJacobian, NativeDem};
use fforest_geo::vector::network::{HydroLineInput, RoadLineInput};
use fforest_ingest::compile::geo::{
    DemLayerInput, ExternalOpeningInput, FuelGridInput, GeoCompileInputs, GeoCompileOptions,
    GeoSourceData, GeoStage6To9Inputs, OpeningInput, compile_geo_full,
};
use fforest_ingest::compile::lbsrc::parse_lbsrc_toml;
use fforest_landbase::{
    DateSource, LandbaseView, OpeningKind, Producer, RouteRead, TerrainSource, UnitRef,
    VerticalRef, load,
};

fn sloped_dem(origin_x: f64, origin_y: f64, w: u32, h: u32, pix: f64, gx: f64, gy: f64) -> NativeDem {
    let mut elev = Vec::with_capacity((w * h) as usize);
    for r in 0..h {
        for c in 0..w {
            let u = origin_x + (f64::from(c) + 0.5) * pix;
            let v = origin_y - (f64::from(r) + 0.5) * pix;
            elev.push(Some(200.0 + gx * u + gy * v));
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

#[test]
fn stages_6_9_emit_and_seal() {
    let hs = sha256(b"basket_stands");
    let hz = sha256(b"basket_smz");
    let hd = sha256(b"basket_dem");
    let hr = sha256(b"basket_roads");
    let hh = sha256(b"basket_hydro");
    let ho = sha256(b"basket_owner_open");
    let hl = sha256(b"basket_lcms_open");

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
    let mk = |sid: &str, h: Sha256| DataSourceRecord {
        source_id: sid.to_owned(),
        canonical_url: format!("https://example.gov/{sid}"),
        retrieved: rt,
        content_sha256: h,
        terms_url: "https://example.gov/terms".to_owned(),
        terms_sha256: sha256(b"terms"),
        vintage_tag: "2025-v1".to_owned(),
        products: Vec::new(),
        coverage_mask_ref: None,
        licence: LicenceTier::T1PublicDomain,
        confidentiality: Label::public(),
        mvc_tier: MvcTier::Mvc0Wedge,
        dialect_id: "geo.v1".to_owned(),
    };
    let corpus = ValidationCorpusManifest {
        corpus_id: "mvc0-2026-03-01".to_owned(),
        tier: MvcTier::Mvc0Wedge,
        synthetic: true,
        sources: vec![
            mk("b.stands", hs),
            mk("b.smz", hz),
            mk("b.dem", hd),
            mk("b.roads", hr),
            mk("b.hydro", hh),
            mk("b.owner", ho),
            mk("b.lcms", hl),
        ],
        licences: LicenceSet::empty(),
        notice_bundle_sha256: None,
        compiled_landbase_digests: Vec::new(),
        analog_mill_universe: None,
        terrain_thresholds: None,
        pair_corpora: Vec::new(),
    };
    let croot = cas::root(&p8_encode(&corpus).unwrap()).unwrap();

    let lbsrc_toml = format!(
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
source_id = "b.stands"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false

[[source]]
source_id = "b.smz"
sha256 = "{hz}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "smz"
off_property = false

[[source]]
source_id = "b.dem"
sha256 = "{hd}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "dem"
off_property = false
vertical_rmse_mm = 500
vertical_ref.datum = "NAVD88"
vertical_ref.units = "m"

[[source]]
source_id = "b.roads"
sha256 = "{hr}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "road"
off_property = false

[[source]]
source_id = "b.hydro"
sha256 = "{hh}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "hydro"
off_property = false

[[source]]
source_id = "b.owner"
sha256 = "{ho}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "opening_owner"
off_property = false

[[source]]
source_id = "b.lcms"
sha256 = "{hl}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "opening_lcms"
off_property = true

[[road_class]]
source_id = "b.roads"
field = "MTFCC"
value = "S1200"
class = "Paved"
season = 4095

[[market_node]]
id = "MILL_1"
haul_cell = [0, 0, 0, 3]
"#
    );
    let lbsrc = parse_lbsrc_toml(lbsrc_toml.as_bytes()).unwrap();

    let mut base_in = GeoCompileInputs::default();
    base_in.sources.insert(
        "b.stands".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![
                (1, "S1".to_owned(), "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned()),
                (2, "S2".to_owned(), "POLYGON((30 0,60 0,60 30,30 30,30 0))".to_owned()),
            ],
        },
    );
    base_in.sources.insert(
        "b.smz".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(
                3,
                "SMZ1".to_owned(),
                "POLYGON((0 0,30 0,30 30,0 30,0 0))".to_owned(),
            )],
        },
    );
    base_in.sources.insert(
        "b.owner".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(
                10,
                "CUT1".to_owned(),
                "POLYGON((0 0,15 0,15 15,0 15,0 0))".to_owned(),
            )],
        },
    );
    base_in.sources.insert(
        "b.lcms".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![
                (11, "LCMS1".to_owned(), "POLYGON((30 0,45 0,45 15,30 15,30 0))".to_owned()),
                (12, "EXT1".to_owned(), "POLYGON((70 0,80 0,80 10,70 10,70 0))".to_owned()),
            ],
        },
    );

    let mut dem10 = BTreeMap::new();
    dem10.insert(
        TileId { y: 0, x: 0 },
        DemLayerInput {
            source_id: "b.dem".to_owned(),
            product_id: "usgs.3dep.10m".to_owned(),
            crs_code: EpsgCode::new("EPSG:5070"),
            vertical_ref: VerticalRef {
                datum: "NAVD88".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            },
            native_support_dm: 100,
            horizontal_rmse_mm: Some(2_000),
            dem: sloped_dem(0.0, 120.0, 12, 12, 10.0, -0.2, 0.0),
            jacobian_override: Some(LocalJacobian::identity()),
        },
    );

    let mut eco = BTreeMap::new();
    eco.insert(
        StandId::new("S1").unwrap(),
        vec![(EcoUnitCode("231Ea".to_owned()), 9_000_000)],
    );
    eco.insert(
        StandId::new("S2").unwrap(),
        vec![(EcoUnitCode("231Ea".to_owned()), 9_000_000)],
    );

    let mut landings = BTreeMap::new();
    landings.insert(UnitId(0), [15_000, 15_000]);
    landings.insert(UnitId(1), [45_000, 15_000]);

    let s69 = GeoStage6To9Inputs {
        dem_30m: Some(DemLayerInput {
            source_id: "b.dem".to_owned(),
            product_id: "usgs.3dep.30m".to_owned(),
            crs_code: EpsgCode::new("EPSG:5070"),
            vertical_ref: VerticalRef {
                datum: "NAVD88".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            },
            native_support_dm: 300,
            horizontal_rmse_mm: Some(3_000),
            dem: sloped_dem(0.0, 120.0, 4, 4, 30.0, -0.2, 0.0),
            jacobian_override: Some(LocalJacobian::identity()),
        }),
        dem_10m_tiles: dem10,
        subgrid_smz: true,
        subgrid_cable: false,
        fbfm40_grid: Some(FuelGridInput {
            product_id: "landfire.fbfm40.2025".to_owned(),
            native_support_dm: 300,
            horizontal_rmse_mm: Some(15_000),
            width: 4,
            height: 4,
            origin_x_m: 0.0,
            origin_y_m: 120.0,
            pixel_m: 30.0,
            codes: vec![Some(165); 16],
        }),
        eco_subsections: eco,
        roads: vec![
            RoadLineInput {
                source_id: "b.roads".to_owned(),
                fid: 1,
                vertices_mm: vec![[15_000, 15_000], [45_000, 15_000]],
                attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
                oneway: false,
                off_property: false,
                is_edw: false,
                is_tiger: false,
                culvert: None,
            },
            RoadLineInput {
                source_id: "b.roads".to_owned(),
                fid: 2,
                vertices_mm: vec![[45_000, 15_000], [100_000, 15_000]],
                attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
                oneway: false,
                off_property: false,
                is_edw: false,
                is_tiger: false,
                culvert: None,
            },
        ],
        hydro: vec![HydroLineInput {
            fcode: 46006,
            vertices_mm: vec![[70_000, 0], [70_000, 30_000]],
        }],
        hydro_product_id: Some("usgs.nhdplus_hr.rel2".to_owned()),
        openings: vec![
            OpeningInput {
                unit: UnitRef::Stand(StandId::new("S1").unwrap()),
                opening_ring_id: "CUT1".to_owned(),
                date_source: Some(DateSource::OwnerDate {
                    year: 2020,
                    month: 4,
                    day: 1,
                }),
                kind: OpeningKind::VerifiedClearcut,
                evidence_source_id: "b.owner".to_owned(),
                owner_known_from: None,
            },
            OpeningInput {
                unit: UnitRef::Stand(StandId::new("S2").unwrap()),
                opening_ring_id: "LCMS1".to_owned(),
                date_source: Some(DateSource::LcmsYear(2021)),
                kind: OpeningKind::LcmsFastLossInferred,
                evidence_source_id: "b.lcms".to_owned(),
                owner_known_from: None,
            },
        ],
        external_openings: vec![ExternalOpeningInput {
            id: ExternalOpeningId::new("EXT1").unwrap(),
            opening_ring_id: "EXT1".to_owned(),
            date_source: Some(DateSource::LcmsYear(2022)),
            kind: OpeningKind::LcmsFastLossInferred,
        }],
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
    .expect("compile full stages 1-10");
    let compiled2 = compile_geo_full(
        &lbsrc,
        &corpus,
        &croot,
        &base_in,
        &s69,
        &GeoCompileOptions::default(),
    )
    .expect("deterministic repeat compile");
    assert_eq!(compiled.sealed.id, compiled2.sealed.id);
    assert_eq!(compiled.sealed.bytes, compiled2.sealed.bytes);

    let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).expect("INV-LB-1 load");
    assert!(matches!(lb.manifest().producer, Producer::FforestGeo { .. }));
    assert!(!lb.tables().cell_terrain.is_empty());
    assert!(!lb.tables().unit_terrain.is_empty());
    assert_eq!(lb.tables().stand_site.len(), 2);
    assert!(!lb.tables().adjacency.is_empty());
    assert!(!lb.tables().face_incidence.is_empty());
    assert_eq!(lb.tables().openings.len(), 2);
    assert_eq!(lb.tables().external_openings.len(), 1);
    assert_eq!(lb.tables().network_edges.len(), 2);
    assert_eq!(lb.tables().crossings.len(), 1);
    assert!(!lb.tables().routes.is_empty());
    assert!(!lb.tables().certificates.is_empty());
    assert!(!lb.tables().fuel_connectivity.is_empty());
    assert_eq!(lb.tables().receipts.len(), 10);

    // Verify S1 received Dem10Sparse subgrid terrain and East (900) downslope aspect.
    let ut_s1 = lb.unit_terrain(UnitRef::Stand(StandId::new("S1").unwrap()));
    assert!(matches!(ut_s1, Known::Is(ref u) if u.source == TerrainSource::Dem10Sparse));
    let site_s1 = lb.stand_site(StandId::new("S1").unwrap());
    let Known::Is(ss) = site_s1 else {
        panic!("expected StandSite for S1");
    };
    assert_eq!(ss.slope_permille, 200);
    assert_eq!(ss.aspect_ddeg, Some(900));
    assert_eq!(ss.eco_unit, Known::Is(EcoUnitCode("231Ea".to_owned())));

    // Verify route from UnitId(0) to MILL_1 is a Claim.
    let r = lb.route(UnitId(0), MarketNodeId::new("MILL_1").unwrap(), 6);
    assert!(matches!(r, Known::Is(RouteRead::Claim(_))));
    let _ = Digest32::derive("stages_6_9_ok", b"ok");
}
