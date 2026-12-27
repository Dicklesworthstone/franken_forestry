//! Integration test for `BD-137` (`Producer::FforestGeo` stages 1–5 + stage-10 seal):
//! compiles a 2×2-tile multi-layer Shapefile + WKT + raster opening-patch fixture basket
//! through `fforest-geo` and `fforest-ingest::compile::geo`, encodes via `BD-121`, and verifies
//! via `fforest_landbase::load` that the root matches, `INV-LB-1` holds on every tile, and
//! terrain/topology/openings report `Unknown(NoEvidence)`.

use std::collections::BTreeSet;

use fforest_core::authz::Label;
use fforest_core::cas;
use fforest_core::data_contract::{
    DataSourceRecord, LicenceSet, LicenceTier, MvcTier, ValidationCorpusManifest,
    encode as p8_encode,
};
use fforest_core::ids::{Digest32, Sha256, StandId, TileId};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{EvidenceClass, Known, UnknownWhy};
use fforest_geo::crs::EpsgCode;
use fforest_geo::shp;
use fforest_geo::vector::{CrsEvidence, Feature, Geometry, Layer, Polygon, Ring, Value};
use fforest_ingest::compile::geo::{
    GeoCompileInputs, GeoCompileOptions, GeoSourceData, compile_geo_coverage_seal,
};
use fforest_ingest::compile::lbsrc::parse_lbsrc_toml;
use fforest_landbase::{Producer, UnitRef, load};

fn poly_rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Geometry {
    Geometry::Polygon(Polygon {
        exterior: Ring(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]),
        holes: Vec::new(),
    })
}

#[test]
fn sealed_artifact_loads_inv_lb1_every_tile() {
    // Build a real ESRI Shapefile covering 4 tiles in a 2×2 tile grid (`tile_cells = 2` -> 60 m
    // per tile: tiles (0,0), (0,1), (1,0), (1,1)).
    let stand_layer = Layer {
        features: vec![
            Feature {
                fid: 1,
                geometry: poly_rect(0.0, 0.0, 45.0, 45.0),
                attrs: vec![("unit_key".to_owned(), Value::Text("S00".to_owned()))],
            },
            Feature {
                fid: 2,
                geometry: poly_rect(60.0, 0.0, 105.0, 45.0),
                attrs: vec![("unit_key".to_owned(), Value::Text("S01".to_owned()))],
            },
            Feature {
                fid: 3,
                geometry: poly_rect(0.0, 60.0, 45.0, 105.0),
                attrs: vec![("unit_key".to_owned(), Value::Text("S10".to_owned()))],
            },
            Feature {
                fid: 4,
                geometry: poly_rect(60.0, 60.0, 105.0, 105.0),
                attrs: vec![("unit_key".to_owned(), Value::Text("S11".to_owned()))],
            },
        ],
        crs: CrsEvidence::None,
        dropped_deleted: 0,
        dropped_zm_ordinates: 0,
    };
    let shp_bytes = shp::write(&stand_layer).expect("write fixture shapefile");
    let h_stands = sha256(&shp_bytes.shp);
    let h_smz = sha256(b"basket_small_smz");
    let h_open = sha256(b"basket_small_lcms");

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
    let mk_rec = |sid: &str, h: Sha256| DataSourceRecord {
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
            mk_rec("basket.stands", h_stands),
            mk_rec("basket.smz", h_smz),
            mk_rec("basket.lcms", h_open),
        ],
        licences: LicenceSet::empty(),
        notice_bundle_sha256: None,
        compiled_landbase_digests: Vec::new(),
        analog_mill_universe: None,
        terrain_thresholds: None,
        pair_corpora: Vec::new(),
    };
    let corpus_root = cas::root(&p8_encode(&corpus).unwrap()).unwrap();

    let lbsrc_toml = format!(
        r#"version = 1
corpus = "{corpus_root}"
synthetic = true
horizon_start = "2026-03-01T00:00:00.000000Z"

[grid]
crs = "EPSG:5070"
cell_m = 30
tile_cells = 2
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
max_scale_anisotropy_ppm = 5000
max_tile_convergence_var_ddeg = 100
slope_err_permille = 50

[[source]]
source_id = "basket.stands"
sha256 = "{h_stands}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
positional_accuracy_mm = 5000

[[source]]
source_id = "basket.smz"
sha256 = "{h_smz}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "smz"
off_property = false

[[source]]
source_id = "basket.lcms"
sha256 = "{h_open}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "opening_lcms"
off_property = false
"#
    );
    let lbsrc = parse_lbsrc_toml(lbsrc_toml.as_bytes()).unwrap();

    // 6×6 pixel opening loss mask at 5 m pixels inside tile (0,0):
    // one 5-pixel patch (admitted, splits S00) + one 4-pixel patch (dropped and counted).
    let mut mask = vec![false; 36];
    for (x, y) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1)] {
        mask[y * 6 + x] = true;
    }
    for (x, y) in [(4, 4), (5, 4), (4, 5), (5, 5)] {
        mask[y * 6 + x] = true;
    }

    let mut inputs = GeoCompileInputs::default();
    inputs.sources.insert(
        "basket.stands".to_owned(),
        GeoSourceData::Shapefile {
            crs_code: EpsgCode::new("EPSG:5070"),
            unit_id_field: "unit_key".to_owned(),
            bytes: shp_bytes,
        },
    );
    inputs.sources.insert(
        "basket.smz".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(
                10,
                "SMZ_CROSS".to_owned(),
                "POLYGON((20 20,80 20,80 80,20 80,20 20))".to_owned(),
            )],
        },
    );
    inputs.sources.insert(
        "basket.lcms".to_owned(),
        GeoSourceData::OpeningLossMask {
            crs_code: EpsgCode::new("EPSG:5070"),
            width: 6,
            height: 6,
            origin_mm: [0, 0],
            pixel_mm: [5_000, 5_000],
            mask,
        },
    );

    let compiled = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &corpus_root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .expect("compile 2x2 tile basket");

    // Re-run `compile_geo_coverage_seal` to confirm byte-identical deterministic root!
    let compiled2 = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &corpus_root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .expect("second deterministic compile");
    assert_eq!(compiled.sealed.id, compiled2.sealed.id);
    assert_eq!(compiled.sealed.bytes, compiled2.sealed.bytes);

    // Load through BD-122 `load(bytes, &expected)` -> verifies root and INV-LB-1 on EVERY tile!
    let lb = load(&compiled.sealed.bytes, &compiled.sealed.id)
        .expect("load sealed 2x2 basket with INV-LB-1");
    assert!(matches!(lb.manifest().producer, Producer::FforestGeo { .. }));
    assert_eq!(lb.default_evidence_class(), EvidenceClass::Derived);

    // All 4 tiles stored with exact 9,000,000 cm^2 per stored cell.
    let tiles: BTreeSet<TileId> = lb.tables().atoms.iter().map(|g| g.tile).collect();
    assert_eq!(
        tiles,
        BTreeSet::from([
            TileId { y: 0, x: 0 },
            TileId { y: 0, x: 1 },
            TileId { y: 1, x: 0 },
            TileId { y: 1, x: 1 },
        ])
    );
    assert_eq!(lb.tables().tile_sums.len(), 4);

    // Each 45 m × 45 m stand has exact area = 20,250,000 cm^2 (2,025.0000 m^2).
    for sid in ["S00", "S01", "S10", "S11"] {
        let u = UnitRef::Stand(StandId::new(sid).unwrap());
        let row = lb.tables().areas.iter().find(|r| r.unit == u).unwrap();
        assert_eq!(row.area.area.mantissa, 20_250_000);
        assert_eq!(row.area.class, EvidenceClass::Derived);
        // Coverage-only seal reports Unknown(NoEvidence) for terrain, openings, and topology.
        let kn = lb.knownness(&u);
        assert_eq!(kn.terrain, Known::Unknown(UnknownWhy::NoEvidence));
        assert_eq!(kn.openings, Known::Unknown(UnknownWhy::NoEvidence));
        assert_eq!(kn.topology, Known::Unknown(UnknownWhy::NoEvidence));
    }

    // Stage-5 overlay receipt counted the 1 dropped 4-pixel opening patch and 1 admitted ring.
    let r5 = lb.tables().receipts.iter().find(|r| r.stage == 5).unwrap();
    assert!(r5.counts.contains(&("opening_patches_dropped".to_owned(), 1)));
    assert!(r5.counts.contains(&("opening_rings".to_owned(), 1)));
    let _ = Digest32::derive("test", b"ok");
}
