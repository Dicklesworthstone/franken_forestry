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

// ---------------------------------------------------------------------------
// Zero-mock disk-backed `landbase compile --producer fforest-geo` tests
// (real Classic GeoTIFF 30m + 10m DEM rasters, WKT stands/SMZ/openings,
// road & hydro polylines, eco-subsections, and negative CRS/vertical checks).
// ---------------------------------------------------------------------------

struct GeoTiffSpec<'a> {
    width: u32,
    height: u32,
    origin_x: f64,
    origin_y: f64,
    pix: f64,
    epsg_projected: u16,
    vcs_epsg: u16,
    vunits_epsg: u16,
    pixels: &'a [f32],
}

fn encode_geotiff_f32_le(spec: &GeoTiffSpec<'_>) -> Vec<u8> {
    let GeoTiffSpec {
        width,
        height,
        origin_x,
        origin_y,
        pix,
        epsg_projected,
        vcs_epsg,
        vunits_epsg,
        pixels,
    } = *spec;
    assert_eq!(pixels.len(), (width * height) as usize);
    let mut pixel_bytes = Vec::with_capacity(pixels.len() * 4);
    for &p in pixels {
        pixel_bytes.extend_from_slice(&p.to_le_bytes());
    }

    struct Tag {
        code: u16,
        ty: u16,
        count: u32,
        data: Vec<u8>,
    }
    let t_u16 = |code: u16, vals: &[u16]| Tag {
        code,
        ty: 3,
        count: vals.len() as u32,
        data: vals.iter().flat_map(|v| v.to_le_bytes()).collect(),
    };
    let t_u32 = |code: u16, vals: &[u32]| Tag {
        code,
        ty: 4,
        count: vals.len() as u32,
        data: vals.iter().flat_map(|v| v.to_le_bytes()).collect(),
    };
    let t_f64 = |code: u16, vals: &[f64]| Tag {
        code,
        ty: 12,
        count: vals.len() as u32,
        data: vals.iter().flat_map(|v| v.to_le_bytes()).collect(),
    };
    let t_ascii = |code: u16, s: &str| {
        let mut b = s.as_bytes().to_vec();
        b.push(0);
        Tag {
            code,
            ty: 2,
            count: b.len() as u32,
            data: b,
        }
    };

    let mut out = Vec::new();
    out.extend_from_slice(b"II");
    out.extend_from_slice(&42u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // patched to IFD offset

    let strip_off = out.len() as u32;
    let strip_len = pixel_bytes.len() as u32;
    out.extend_from_slice(&pixel_bytes);

    let geokeys: [u16; 24] = [
        1, 1, 0, 5,
        1024, 0, 1, 1,
        1025, 0, 1, 1,
        3072, 0, 1, epsg_projected,
        4096, 0, 1, vcs_epsg,
        4099, 0, 1, vunits_epsg,
    ];

    let mut tags = vec![
        t_u32(256, &[width]),
        t_u32(257, &[height]),
        t_u16(258, &[32]),
        t_u16(259, &[1]),
        t_u16(262, &[1]),
        t_u32(273, &[strip_off]),
        t_u16(277, &[1]),
        t_u32(278, &[height]),
        t_u32(279, &[strip_len]),
        t_u16(284, &[1]),
        t_u16(339, &[3]),
        t_f64(33550, &[pix, pix, 0.0]),
        t_f64(33922, &[0.0, 0.0, 0.0, origin_x, origin_y, 0.0]),
        t_u16(34735, &geokeys),
        t_ascii(42113, "-9999.0"),
    ];
    tags.sort_by_key(|t| t.code);

    let mut value_offsets = Vec::with_capacity(tags.len());
    for t in &tags {
        if t.data.len() > 4 {
            value_offsets.push(out.len() as u32);
            out.extend_from_slice(&t.data);
        } else {
            value_offsets.push(0);
        }
    }

    let ifd_off = out.len() as u32;
    out[4..8].copy_from_slice(&ifd_off.to_le_bytes());
    out.extend_from_slice(&(tags.len() as u16).to_le_bytes());
    for (t, &off) in tags.iter().zip(value_offsets.iter()) {
        out.extend_from_slice(&t.code.to_le_bytes());
        out.extend_from_slice(&t.ty.to_le_bytes());
        out.extend_from_slice(&t.count.to_le_bytes());
        if t.data.len() <= 4 {
            let mut inline = [0u8; 4];
            inline[..t.data.len()].copy_from_slice(&t.data);
            out.extend_from_slice(&inline);
        } else {
            out.extend_from_slice(&off.to_le_bytes());
        }
    }
    out.extend_from_slice(&0u32.to_le_bytes());
    out
}

fn sloped_pixels_f32(
    origin_x: f64,
    origin_y: f64,
    w: u32,
    h: u32,
    pix: f64,
    base_x: f64,
    gx: f64,
) -> Vec<f32> {
    let mut vals = Vec::with_capacity((w * h) as usize);
    for r in 0..h {
        for c in 0..w {
            let u = origin_x + (f64::from(c) + 0.5) * pix;
            let _v = origin_y - (f64::from(r) + 0.5) * pix;
            vals.push((200.0 + gx * (u - base_x)) as f32);
        }
    }
    vals
}

fn fresh_disk_fixture_dir(tag: &str) -> std::path::PathBuf {
    static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "fforest_disk_s69_{tag}_{}_{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir fixture dir");
    dir
}

struct UnusedProbe;
impl fforest_ingest::compile::oracle::OracleToolProbe for UnusedProbe {
    fn binary_sha256(
        &self,
        _pin: &fforest_ingest::compile::oracle::OracleToolPin,
    ) -> Option<Sha256> {
        panic!("fforest-geo leaf must never probe external oracle tools");
    }

    fn version_string(
        &self,
        _pin: &fforest_ingest::compile::oracle::OracleToolPin,
    ) -> Option<String> {
        panic!("fforest-geo leaf must never probe external oracle tools");
    }
}

struct UnusedRunner;
impl fforest_ingest::compile::oracle::OracleRecipeRunner for UnusedRunner {
    fn run(
        &self,
        _recipe: &fforest_ingest::compile::oracle::RecipeConfig,
        _sources_path: &std::path::Path,
        _out_dir: &std::path::Path,
        _timeout_s: u64,
        _subgrid: &[String],
        _base_ops: Option<(&fforest_core::ids::LandbaseId, &std::path::Path)>,
    ) -> fforest_ingest::compile::oracle::RecipeOutcome {
        panic!("fforest-geo leaf must never invoke external oracle recipes");
    }
}

fn write_disk_basket_fixture(
    root: &std::path::Path,
    dem_epsg: u16,
    dem_vcs: u16,
) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
    let src_dir = root.join("sources");
    std::fs::create_dir_all(&src_dir).expect("mkdir sources");

    // East Texas / Louisiana Albers coordinates (EPSG:5070): origin (200_000 m, 900_000 m).
    let ox = 200_000.0;
    let oy = 900_000.0;

    let stands_csv = format!(
        "fid,unit_key,crs,wkt\n\
         1,S1,EPSG:5070,\"POLYGON(({x0} {y0},{x1} {y0},{x1} {y1},{x0} {y1},{x0} {y0}))\"\n\
         2,S2,EPSG:5070,\"POLYGON(({x1} {y0},{x2} {y0},{x2} {y1},{x1} {y1},{x1} {y0}))\"\n",
        x0 = ox,
        x1 = ox + 30.0,
        x2 = ox + 60.0,
        y0 = oy,
        y1 = oy + 30.0,
    );
    let smz_csv = format!(
        "fid,unit_key,crs,wkt\n\
         3,SMZ1,EPSG:5070,\"POLYGON(({x0} {y0},{x1} {y0},{x1} {y1},{x0} {y1},{x0} {y0}))\"\n",
        x0 = ox,
        x1 = ox + 30.0,
        y0 = oy,
        y1 = oy + 30.0,
    );
    let owner_wkt_csv = format!(
        "fid,unit_key,crs,wkt\n\
         10,CUT1,EPSG:5070,\"POLYGON(({x0} {y0},{x1} {y0},{x1} {y1},{x0} {y1},{x0} {y0}))\"\n",
        x0 = ox,
        x1 = ox + 15.0,
        y0 = oy,
        y1 = oy + 15.0,
    );
    let owner_openings_csv =
        "unit,opening_ring_id,date_kind,date_val,opening_kind,owner_known_from\n\
         stand:S1,CUT1,owner_date,2020-04-01,verified_clearcut,\n";
    let roads_csv = format!(
        "fid,crs,attrs,oneway,culvert,wkt\n\
         1,EPSG:5070,MTFCC=S1200,false,,\"LINESTRING({x0} {ym},{x1} {ym})\"\n\
         2,EPSG:5070,MTFCC=S1200,false,,\"LINESTRING({x1} {ym},{x2} {ym})\"\n",
        x0 = ox + 15.0,
        x1 = ox + 45.0,
        x2 = ox + 100.0,
        ym = oy + 15.0,
    );
    let hydro_csv = format!(
        "fid,crs,fcode,wkt\n\
         1,EPSG:5070,46006,\"LINESTRING({xh} {y0},{xh} {y1})\"\n",
        xh = ox + 70.0,
        y0 = oy,
        y1 = oy + 30.0,
    );
    let eco_csv = "stand_id,eco_unit_code,area_cm2\nS1,231Ea,9000000\nS2,231Ea,9000000\n";
    let landings_csv = format!(
        "unit_id,x_mm,y_mm\n0,{},{}\n1,{},{}\n",
        200_015_000i64, 900_015_000i64, 200_045_000i64, 900_015_000i64
    );

    let dem30_pixels = sloped_pixels_f32(ox, oy + 120.0, 4, 4, 30.0, ox, -0.2);
    let dem30_bytes = encode_geotiff_f32_le(&GeoTiffSpec {
        width: 4,
        height: 4,
        origin_x: ox,
        origin_y: oy + 120.0,
        pix: 30.0,
        epsg_projected: dem_epsg,
        vcs_epsg: dem_vcs,
        vunits_epsg: 9001,
        pixels: &dem30_pixels,
    });
    let dem10_pixels = sloped_pixels_f32(ox, oy + 120.0, 12, 12, 10.0, ox, -0.2);
    let dem10_bytes = encode_geotiff_f32_le(&GeoTiffSpec {
        width: 12,
        height: 12,
        origin_x: ox,
        origin_y: oy + 120.0,
        pix: 10.0,
        epsg_projected: dem_epsg,
        vcs_epsg: dem_vcs,
        vunits_epsg: 9001,
        pixels: &dem10_pixels,
    });

    std::fs::write(src_dir.join("b.stands.wkt.csv"), &stands_csv).expect("write stands");
    std::fs::write(src_dir.join("b.smz.wkt.csv"), &smz_csv).expect("write smz");
    std::fs::write(src_dir.join("b.owner.wkt.csv"), &owner_wkt_csv).expect("write owner wkt");
    std::fs::write(src_dir.join("b.owner.openings.csv"), owner_openings_csv).expect("write openings");
    std::fs::write(src_dir.join("b.dem.tif"), &dem30_bytes).expect("write dem30");
    std::fs::write(src_dir.join("b.dem.tile_0_0.tif"), &dem10_bytes).expect("write dem10");
    std::fs::write(src_dir.join("b.roads.roads.csv"), &roads_csv).expect("write roads");
    std::fs::write(src_dir.join("b.hydro.hydro.csv"), &hydro_csv).expect("write hydro");
    std::fs::write(src_dir.join("b.eco.eco.csv"), eco_csv).expect("write eco");
    std::fs::write(src_dir.join("unit_landings.csv"), landings_csv).expect("write landings");

    let hs = sha256(stands_csv.as_bytes());
    let hz = sha256(smz_csv.as_bytes());
    let ho = sha256(owner_wkt_csv.as_bytes());
    let hd = sha256(&dem30_bytes);
    let hr = sha256(roads_csv.as_bytes());
    let hh = sha256(hydro_csv.as_bytes());
    let he = sha256(eco_csv.as_bytes());

    let t = ForestTime::from_micros(1_772_323_200_000_000);
    let rt = TimeBounds::new(
        t,
        t,
        TimeEvidence {
            source: TimeSource::Mirror,
            receipt: None,
        },
    )
    .expect("time bounds");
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
            mk("b.owner", ho),
            mk("b.dem", hd),
            mk("b.roads", hr),
            mk("b.hydro", hh),
            mk("b.eco", he),
        ],
        licences: LicenceSet::empty(),
        notice_bundle_sha256: None,
        compiled_landbase_digests: Vec::new(),
        analog_mill_universe: None,
        terrain_thresholds: None,
        pair_corpora: Vec::new(),
    };
    let corpus_bytes = p8_encode(&corpus).expect("encode corpus");
    let croot = cas::root(&corpus_bytes).expect("corpus root");
    let corpus_path = root.join("corpus.json");
    std::fs::write(&corpus_path, &corpus_bytes).expect("write corpus");

    let lbsrc_toml = format!(
        r#"version = 1
corpus = "{croot}"
synthetic = true
horizon_start = "2026-03-01T00:00:00.000000Z"

[grid]
crs = "EPSG:5070"
cell_m = 30
tile_cells = 4
grid_origin_mm = [200000000, 900000000]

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
source_id = "b.owner"
sha256 = "{ho}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "opening_owner"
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
source_id = "b.eco"
sha256 = "{he}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "eco"
off_property = false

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
    let lbsrc_path = root.join("sources.toml");
    std::fs::write(&lbsrc_path, lbsrc_toml).expect("write sources.toml");

    (src_dir, lbsrc_path, corpus_path)
}

#[test]
fn leaf_cli_full_10_stage_disk_geotiff_and_polylines() {
    let root = fresh_disk_fixture_dir("full10");
    let (src_dir, lbsrc_path, corpus_path) = write_disk_basket_fixture(&root, 5070, 5703);

    let argv = vec![
        "--sources".to_owned(),
        lbsrc_path.to_string_lossy().into_owned(),
        "--producer".to_owned(),
        "fforest-geo".to_owned(),
        "--terrain-subgrid".to_owned(),
        "smz,cable".to_owned(),
        "--source-dir".to_owned(),
        src_dir.to_string_lossy().into_owned(),
        "--corpus-manifest".to_owned(),
        corpus_path.to_string_lossy().into_owned(),
    ];

    let staged = fforest_ingest::leaves::landbase_compile_with(
        &argv,
        &root,
        &UnusedProbe,
        &UnusedRunner,
    )
    .expect("disk-backed 10-stage fforest-geo compile");
    assert_eq!(staged.len(), 1);
    assert_eq!(staged[0].0, "FMT-LB-1");
    let lb_id = fforest_core::ids::LandbaseId(staged[0].1);

    // Repeat run must be byte-identical (idempotent staging + deterministic digest).
    let staged2 = fforest_ingest::leaves::landbase_compile_with(
        &argv,
        &root,
        &UnusedProbe,
        &UnusedRunner,
    )
    .expect("idempotent repeat compile");
    assert_eq!(staged2[0].1, staged[0].1);

    let art_path = root
        .join("staging")
        .join("FMT-LB-1")
        .join(lb_id.0.to_hex())
        .join("artifact.lb1");
    let bytes = std::fs::read(&art_path).expect("read staged artifact.lb1");
    let lb = load(&bytes, &lb_id).expect("INV-LB-1 load of disk-compiled artifact");

    assert!(matches!(lb.manifest().producer, Producer::FforestGeo { .. }));
    assert_eq!(lb.tables().receipts.len(), 10);
    assert_eq!(lb.manifest().terrain_subgrid_m, Some(10));
    assert!(!lb.tables().cell_terrain.is_empty());
    assert!(!lb.tables().unit_terrain.is_empty());
    assert_eq!(lb.tables().stand_site.len(), 2);
    assert!(!lb.tables().adjacency.is_empty());
    assert_eq!(lb.tables().openings.len(), 1);
    assert_eq!(lb.tables().network_edges.len(), 2);
    assert_eq!(lb.tables().crossings.len(), 1);
    assert!(!lb.tables().routes.is_empty());

    // Real EPSG:5070 Jacobian at East Texas/Louisiana coordinates (zero override!):
    let ut_s1 = lb.unit_terrain(UnitRef::Stand(StandId::new("S1").unwrap()));
    assert!(matches!(ut_s1, Known::Is(ref u) if u.source == TerrainSource::Dem10Sparse));
    let Known::Is(ss) = lb.stand_site(StandId::new("S1").unwrap()) else {
        panic!("expected StandSite for S1");
    };
    assert!((190..=210).contains(&ss.slope_permille), "got slope {}", ss.slope_permille);
    assert!(
        ss.aspect_ddeg.is_some_and(|a| (860..=940).contains(&a)),
        "got aspect {:?}",
        ss.aspect_ddeg
    );
    assert_eq!(ss.eco_unit, Known::Is(EcoUnitCode("231Ea".to_owned())));

    let r = lb.route(UnitId(0), MarketNodeId::new("MILL_1").unwrap(), 6);
    assert!(matches!(r, Known::Is(RouteRead::Claim(_))));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn leaf_cli_geotiff_crs_mismatch_refuses_132() {
    let root = fresh_disk_fixture_dir("bad_crs");
    let (src_dir, lbsrc_path, corpus_path) = write_disk_basket_fixture(&root, 3857, 5703);

    let argv = vec![
        "--sources".to_owned(),
        lbsrc_path.to_string_lossy().into_owned(),
        "--producer".to_owned(),
        "fforest-geo".to_owned(),
        "--source-dir".to_owned(),
        src_dir.to_string_lossy().into_owned(),
        "--corpus-manifest".to_owned(),
        corpus_path.to_string_lossy().into_owned(),
    ];

    let err = fforest_ingest::leaves::landbase_compile_with(
        &argv,
        &root,
        &UnusedProbe,
        &UnusedRunner,
    )
    .expect_err("GeoTIFF EPSG:3857 vs declared EPSG:5070 must refuse 132");
    assert_eq!(err.code(), fforest_core::refusal::REF_132);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn leaf_cli_geotiff_vertical_mismatch_refuses_157() {
    let root = fresh_disk_fixture_dir("bad_vert");
    let (src_dir, lbsrc_path, corpus_path) = write_disk_basket_fixture(&root, 5070, 6647);

    let argv = vec![
        "--sources".to_owned(),
        lbsrc_path.to_string_lossy().into_owned(),
        "--producer".to_owned(),
        "fforest-geo".to_owned(),
        "--source-dir".to_owned(),
        src_dir.to_string_lossy().into_owned(),
        "--corpus-manifest".to_owned(),
        corpus_path.to_string_lossy().into_owned(),
    ];

    let err = fforest_ingest::leaves::landbase_compile_with(
        &argv,
        &root,
        &UnusedProbe,
        &UnusedRunner,
    )
    .expect_err("GeoTIFF CGVD2013 vs declared NAVD88 must refuse 157");
    assert_eq!(err.code(), fforest_core::refusal::REF_157);
    let _ = std::fs::remove_dir_all(&root);
}
