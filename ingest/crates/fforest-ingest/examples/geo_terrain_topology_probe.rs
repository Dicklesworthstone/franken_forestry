//! Pure probe binary driving `e2e/geo_terrain_topology.sh` across all 13 named `BD-138` steps.

use std::collections::BTreeMap;
use std::env;
use std::process::ExitCode;

use fforest_core::authz::Label;
use fforest_core::cas;
use fforest_core::data_contract::{
    DataSourceRecord, LicenceSet, LicenceTier, MvcTier, ValidationCorpusManifest,
    encode as p8_encode,
};
use fforest_core::ids::{Digest32, ExternalOpeningId, MarketNodeId, Sha256, StandId, UnitId};
use fforest_core::refusal::Refusal;
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::Known;
use fforest_geo::crs::EpsgCode;
use fforest_geo::raster::terrain::{LocalJacobian, NativeDem, aggregate_cell_terrain};
use fforest_geo::vector::network::{RoadClassRuleRaw, RoadLineInput, build_road_network};
use fforest_geo::vector::overlay::{GridSpec, OverlayPolygon, overlay_grid};
use fforest_geo::vector::topology::{TileMetric, TopologyEditionParams, compute_topology};
use fforest_geo::vector::{PolygonMm, RingMm};
use fforest_ingest::compile::geo::{
    DemLayerInput, ExternalOpeningInput, GeoCompileInputs, GeoCompileOptions, GeoSourceData,
    GeoStage6To9Inputs, compile_geo_full,
};
use fforest_ingest::compile::lbsrc::parse_lbsrc_toml;
use fforest_landbase::{
    DateSource, DistanceBasis, LandbaseView, OpeningKind, RouteGapReason, RouteRead, UnitRef,
    VerticalRef, load, refuse_136,
};

fn fail_refusal(r: &Refusal) -> ExitCode {
    println!("{} {}", r.code(), r.where_().as_str());
    ExitCode::from(r.exit().0)
}

fn plane_dem(w: u32, h: u32, pix: f64, gx: f64, gy: f64) -> NativeDem {
    let mut elev = Vec::with_capacity((w * h) as usize);
    for r in 0..h {
        for c in 0..w {
            let u = (f64::from(c) + 0.5) * pix;
            let v = f64::from(h) * pix - (f64::from(r) + 0.5) * pix;
            elev.push(Some(200.0 + gx * u + gy * v));
        }
    }
    NativeDem {
        width: w,
        height: h,
        origin_x: 0.0,
        origin_y: f64::from(h) * pix,
        pixel_x: pix,
        pixel_y: pix,
        elevations_m: elev,
    }
}

fn mk_corpus(specs: &[(&str, Sha256)]) -> (ValidationCorpusManifest, Digest32) {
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
    let sources = specs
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
        sources,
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

fn build_e2e_seal(vref: VerticalRef) -> Result<fforest_ingest::compile::geo::GeoCompiled, Refusal> {
    let hs = sha256(b"e2e_s");
    let hd = sha256(b"e2e_d");
    let hr = sha256(b"e2e_r");
    let hl = sha256(b"e2e_l");
    let (corpus, croot) = mk_corpus(&[
        ("e.stands", hs),
        ("e.dem", hd),
        ("e.roads", hr),
        ("e.lcms", hl),
    ]);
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
source_id = "e.stands"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
[[source]]
source_id = "e.dem"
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
source_id = "e.roads"
sha256 = "{hr}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "road"
off_property = false
[[source]]
source_id = "e.lcms"
sha256 = "{hl}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "opening_lcms"
off_property = true
[[road_class]]
source_id = "e.roads"
field = "MTFCC"
value = "S1200"
class = "Paved"
season = 4095
[[market_node]]
id = "M1"
haul_cell = [0, 0, 0, 3]
[[market_node]]
id = "M_GAP"
haul_cell = [0, 0, 3, 3]
"#
    );
    let lbsrc = parse_lbsrc_toml(toml.as_bytes())?;
    let mut base_in = GeoCompileInputs::default();
    base_in.sources.insert(
        "e.stands".to_owned(),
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
        "e.lcms".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(
                2,
                "EXT1".to_owned(),
                "POLYGON((100 100,110 100,110 110,100 110,100 100))".to_owned(),
            )],
        },
    );
    let mut landings = BTreeMap::new();
    landings.insert(UnitId(0), [0, 0]);
    let s69 = GeoStage6To9Inputs {
        dem_30m: Some(DemLayerInput {
            source_id: "e.dem".to_owned(),
            product_id: "usgs.3dep.30m".to_owned(),
            crs_code: EpsgCode::new("EPSG:5070"),
            vertical_ref: vref,
            native_support_dm: 300,
            horizontal_rmse_mm: Some(3_000),
            dem: plane_dem(4, 4, 30.0, -0.2, 0.0),
            jacobian_override: Some(LocalJacobian::identity()),
        }),
        roads: vec![
            RoadLineInput {
                source_id: "e.roads".to_owned(),
                fid: 1,
                vertices_mm: vec![[0, 0], [50_000, 0]],
                attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
                oneway: false,
                off_property: false,
                is_edw: false,
                is_tiger: false,
                culvert: None,
            },
            RoadLineInput {
                source_id: "e.roads".to_owned(),
                fid: 2,
                vertices_mm: vec![[50_000, 0], [100_000, 0]],
                attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
                oneway: false,
                off_property: false,
                is_edw: false,
                is_tiger: false,
                culvert: None,
            },
            RoadLineInput {
                source_id: "e.roads".to_owned(),
                fid: 3,
                vertices_mm: vec![[0, 0], [100_000, 0]],
                attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
                oneway: false,
                off_property: false,
                is_edw: false,
                is_tiger: false,
                culvert: None,
            },
        ],
        external_openings: vec![ExternalOpeningInput {
            id: ExternalOpeningId::new("EXT1").unwrap(),
            opening_ring_id: "EXT1".to_owned(),
            date_source: Some(DateSource::LcmsYear(2020)),
            kind: OpeningKind::LcmsFastLossInferred,
        }],
        unit_landings: landings,
        ..Default::default()
    };
    compile_geo_full(
        &lbsrc,
        &corpus,
        &croot,
        &base_in,
        &s69,
        &GeoCompileOptions::default(),
    )
}

fn navd88() -> VerticalRef {
    VerticalRef {
        datum: "NAVD88".to_owned(),
        units: "m".to_owned(),
        epoch: None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(step) = args.first().map(String::as_str) else {
        eprintln!("usage: geo_terrain_topology_probe <step>");
        return ExitCode::from(2);
    };

    match step {
        "horn_planes" => {
            let dem = plane_dem(6, 6, 10.0, -0.35, 0.0);
            let cell = aggregate_cell_terrain(&dem, [10.0, 40.0, 10.0, 40.0], &|_, _| {
                Some(LocalJacobian::identity())
            })
            .unwrap();
            println!(
                "slope={} aspect={:?}",
                cell.slope_permille, cell.aspect_ddeg
            );
            if cell.slope_permille == 350 && cell.aspect_ddeg == Some(900) {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "anisotropic_100" => {
            let dem = plane_dem(6, 6, 10.0, 0.05, 0.0);
            let cell = aggregate_cell_terrain(&dem, [10.0, 40.0, 10.0, 40.0], &|_, _| {
                Some(LocalJacobian::diagonal(0.5, 2.0))
            })
            .unwrap();
            println!("slope={}", cell.slope_permille);
            if cell.slope_permille.abs_diff(100) <= 1 && cell.slope_permille != 50 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "flat_no_aspect" => {
            let dem = plane_dem(6, 6, 10.0, 0.0, 0.0);
            let cell = aggregate_cell_terrain(&dem, [10.0, 40.0, 10.0, 40.0], &|_, _| {
                Some(LocalJacobian::identity())
            })
            .unwrap();
            println!(
                "slope={} aspect={:?}",
                cell.slope_permille, cell.aspect_ddeg
            );
            if cell.slope_permille == 0 && cell.aspect_ddeg.is_none() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "vertical_157" => {
            let bad = VerticalRef {
                datum: "NGVD29".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            };
            match build_e2e_seal(bad) {
                Ok(_) => ExitCode::from(9),
                Err(r) => fail_refusal(&r),
            }
        }
        "certificates" => match build_e2e_seal(navd88()) {
            Ok(c) => {
                let lb = load(&c.sealed.bytes, &c.sealed.id).unwrap();
                let cert = &lb.tables().certificates[0].cert;
                println!(
                    "count={} process={} product={} support_dm={}",
                    lb.tables().certificates.len(),
                    cert.process,
                    cert.source_product,
                    cert.native_support_dm
                );
                if cert.process == "terrain.slope" && cert.source_product == "usgs.3dep.30m" {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(8)
                }
            }
            Err(r) => fail_refusal(&r),
        },
        "face_incidence" => {
            let grid = GridSpec {
                cell_m: 30,
                tile_cells: 4,
                grid_origin_mm: [0, 0],
            };
            let polys = vec![
                OverlayPolygon {
                    layer: 0,
                    unit_key: "S1".to_owned(),
                    source_id: "s".to_owned(),
                    fid: 1,
                    polygon: PolygonMm {
                        exterior: RingMm(vec![
                            [0, 0],
                            [10_000, 0],
                            [10_000, 10_000],
                            [0, 10_000],
                            [0, 0],
                        ]),
                        holes: Vec::new(),
                    },
                },
                OverlayPolygon {
                    layer: 0,
                    unit_key: "S1".to_owned(),
                    source_id: "s".to_owned(),
                    fid: 2,
                    polygon: PolygonMm {
                        exterior: RingMm(vec![
                            [20_000, 0],
                            [30_000, 0],
                            [30_000, 10_000],
                            [20_000, 10_000],
                            [20_000, 0],
                        ]),
                        holes: Vec::new(),
                    },
                },
            ];
            let ov = overlay_grid(&grid, &polys, &[]).unwrap();
            let topo = compute_topology(
                &ov,
                &grid,
                TopologyEditionParams {
                    edition_id: "ed",
                    corner_contact: true,
                    gap_mm: 15_000,
                    fragmented_bound: 50,
                },
                &[],
                &|_, _| {
                    Some(TileMetric {
                        jacobian: LocalJacobian::identity(),
                        convergence_e4: 0,
                    })
                },
            );
            println!("face_incidence_rows={}", topo.face_incidence.len());
            if topo.face_incidence.len() == 1 && topo.face_incidence[0].a != topo.face_incidence[0].b {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "known_empty_vs_unknown" => match build_e2e_seal(navd88()) {
            Ok(c) => {
                let lb = load(&c.sealed.bytes, &c.sealed.id).unwrap();
                let s1 = UnitRef::Stand(StandId::new("S1").unwrap());
                let s_missing = UnitRef::Stand(StandId::new("S_UNKNOWN").unwrap());
                let empty_ok = lb.adjacency(s1) == Known::Is(Vec::new());
                let unk_ok = matches!(lb.adjacency(s_missing.clone()), Known::Unknown(_));
                let r = refuse_136(&lb, &s_missing, fforest_landbase::UnknownCause::Topology);
                println!("empty={empty_ok} unknown={unk_ok} refusal={} exit={}", r.code(), r.exit().0);
                if empty_ok && unk_ok && r.exit().0 == 3 {
                    ExitCode::from(3)
                } else {
                    ExitCode::from(8)
                }
            }
            Err(r) => fail_refusal(&r),
        },
        "external_opening" => match build_e2e_seal(navd88()) {
            Ok(c) => {
                let lb = load(&c.sealed.bytes, &c.sealed.id).unwrap();
                let ext = &lb.tables().external_openings[0];
                println!("id={} area_cm2={} scale={}", ext.id.as_str(), ext.area.mantissa, ext.area.scale);
                if ext.area.mantissa == 1_000_000 && ext.area.scale == 4 {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(8)
                }
            }
            Err(r) => fail_refusal(&r),
        },
        "network_snap" => {
            let grid = GridSpec {
                cell_m: 30,
                tile_cells: 4,
                grid_origin_mm: [0, 0],
            };
            let rules = vec![RoadClassRuleRaw {
                source_id: "r".to_owned(),
                field: "MTFCC".to_owned(),
                value: "S1200".to_owned(),
                class_name: "Paved".to_owned(),
                season_mask: 4095,
            }];
            let lines = vec![
                RoadLineInput {
                    source_id: "r".to_owned(),
                    fid: 1,
                    vertices_mm: vec![[0, 0], [50_000, 0]],
                    attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
                    oneway: false,
                    off_property: false,
                    is_edw: false,
                    is_tiger: false,
                    culvert: None,
                },
                RoadLineInput {
                    source_id: "r".to_owned(),
                    fid: 2,
                    vertices_mm: vec![[50_005, 0], [100_000, 0]],
                    attrs: vec![("MTFCC".to_owned(), "S1200".to_owned())],
                    oneway: false,
                    off_property: false,
                    is_edw: false,
                    is_tiger: false,
                    culvert: None,
                },
            ];
            let net = build_road_network(
                &lines,
                &rules,
                &[],
                &grid,
                10,
                &|_, _| LocalJacobian::identity(),
                &|_, _, _, _| Some(1000),
            );
            println!("nodes={} edges={} basis={}", net.nodes.len(), net.edges.len(), net.edges[0].distance_basis_tag);
            if net.nodes.len() == 3 && net.edges.len() == 2 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "route_tie" => match build_e2e_seal(navd88()) {
            Ok(c) => {
                let lb = load(&c.sealed.bytes, &c.sealed.id).unwrap();
                let r = lb.route(UnitId(0), MarketNodeId::new("M1").unwrap(), 1);
                if let Known::Is(RouteRead::Claim(cl)) = r {
                    let prov = lb
                        .tables()
                        .route_provenance
                        .iter()
                        .find(|p| p.id == cl.provenance)
                        .unwrap();
                    let edges: Vec<&str> = prov.provenance.edges.iter().map(|e| e.as_str()).collect();
                    println!("dist_mm={} basis={:?} edges={edges:?}", cl.distance.mantissa, cl.distance_basis);
                    if cl.distance.mantissa == 100_000
                        && cl.distance_basis == DistanceBasis::LocalTangentGround
                    {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(8)
                    }
                } else {
                    ExitCode::from(8)
                }
            }
            Err(r) => fail_refusal(&r),
        },
        "route_gap" => match build_e2e_seal(navd88()) {
            Ok(c) => {
                let lb = load(&c.sealed.bytes, &c.sealed.id).unwrap();
                let r = lb.route(UnitId(0), MarketNodeId::new("M_GAP").unwrap(), 1);
                if let Known::Is(RouteRead::Gap(g)) = r {
                    println!("gap_reason={:?}", g.reason);
                    if g.reason == RouteGapReason::Unattached {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(8)
                    }
                } else {
                    ExitCode::from(8)
                }
            }
            Err(r) => fail_refusal(&r),
        },
        "crossings_unknown" => match build_e2e_seal(navd88()) {
            Ok(c) => {
                let lb = load(&c.sealed.bytes, &c.sealed.id).unwrap();
                let r7 = lb.tables().receipts.iter().find(|r| r.stage == 7).unwrap();
                let outside = r7
                    .counts
                    .iter()
                    .any(|(k, v)| k == "crossings_outside_mirror" && *v == 1);
                let no_cert = !lb
                    .tables()
                    .certificates
                    .iter()
                    .any(|x| x.cert.process == "network.crossing");
                println!("outside_mirror={outside} no_crossing_cert={no_cert}");
                if outside && no_cert && lb.tables().crossings.is_empty() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(8)
                }
            }
            Err(r) => fail_refusal(&r),
        },
        "seal_load" => match build_e2e_seal(navd88()) {
            Ok(c) => match load(&c.sealed.bytes, &c.sealed.id) {
                Ok(lb) => {
                    println!(
                        "loaded={} tiles={} receipts={}",
                        c.sealed.id.0,
                        lb.tables().tile_sums.len(),
                        lb.tables().receipts.len()
                    );
                    if lb.tables().receipts.len() == 10 && lb.tables().tile_sums.len() == 1 {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(8)
                    }
                }
                Err(r) => fail_refusal(&r),
            },
            Err(r) => fail_refusal(&r),
        },
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
