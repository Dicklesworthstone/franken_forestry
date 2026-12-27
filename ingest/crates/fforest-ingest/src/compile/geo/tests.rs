use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use fforest_core::authz::Label;
use fforest_core::cas;
use fforest_core::data_contract::{
    DataSourceRecord, IngestLeafResult, LicenceSet, LicenceTier, MvcTier, ValidationCorpusManifest,
    decode, encode as p8_encode,
};
use fforest_core::ids::{CellId, Digest32, LandbaseId, ParcelId, Sha256, SmzId, StandId, TileId};
use fforest_core::refusal::{
    ExitCode, REF_110, REF_130, REF_131, REF_218, REF_258, REF_527,
};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{EvidenceClass, ExactQty, Known, UnknownWhy};
use fforest_geo::crs::EpsgCode;
use fforest_landbase::{
    AmendOp, AmendmentBody, AmendmentFaceMap, Coverage, CoverageAtom, FaceId, Producer, TABLE_KEYS,
    TileAtomGroup, UNIT_SQUARE_METRE, UnitRef, area_bound, check_inv_lb1, compute_table_digests,
    encode_structural, format_lbamend_toml, load, root_from_digests,
};

use super::{
    GeoCompileInputs, GeoCompileOptions, GeoSourceData, compile_geo_coverage_seal,
    stage_geo_artifact, validate_table_memberships,
};
use crate::bin_dispatch::main_with;
use crate::compile::lbsrc::parse_lbsrc_toml;
use crate::compile::oracle::{StageFault, source_ref_for};
use crate::leaves::registered_leaves;

fn mk_corpus(source_specs: &[(&str, Sha256)]) -> (ValidationCorpusManifest, Digest32) {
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
    let sources: Vec<DataSourceRecord> = source_specs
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
    let manifest = ValidationCorpusManifest {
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
    let raw = p8_encode(&manifest).unwrap();
    let root = cas::root(&raw).unwrap();
    (manifest, root)
}

fn mk_lbsrc_toml(
    corpus_root: &Digest32,
    tile_cells: u32,
    proj_ppm: u32,
    sources_toml: &str,
) -> String {
    format!(
        r#"version = 1
corpus = "{corpus_root}"
synthetic = true
horizon_start = "2026-03-01T00:00:00.000000Z"

[grid]
crs = "EPSG:5070"
cell_m = 30
tile_cells = {tile_cells}
grid_origin_mm = [0, 0]

[grid.vertical_ref]
datum = "NAVD88"
units = "m"

[tolerances]
segmentation_mm = 1000
snapping_mm = 10
projection_ppm = {proj_ppm}
access_mm = 50000

[metric]
max_scale_anisotropy_ppm = 5000
max_tile_convergence_var_ddeg = 100
slope_err_permille = 50

{sources_toml}
"#
    )
}

fn rect_wkt(x0_m: f64, y0_m: f64, x1_m: f64, y1_m: f64) -> String {
    format!(
        "POLYGON(({x0_m} {y0_m},{x1_m} {y0_m},{x1_m} {y1_m},{x0_m} {y1_m},{x0_m} {y0_m}))"
    )
}

#[test]
fn same_layer_overlap_kat_10_10_15() {
    let h = sha256(b"smz-overlap");
    let (corpus, root) = mk_corpus(&[("smz.kat", h)]);
    let toml = mk_lbsrc_toml(
        &root,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "smz.kat"
sha256 = "{h}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "smz"
off_property = false
"#
        ),
    );
    let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
    let mut inputs = GeoCompileInputs::default();
    // 2 cm x 5 cm = 10 cm^2 each, overlapping by 1 cm x 5 cm = 5 cm^2 -> union = 15 cm^2!
    inputs.sources.insert(
        "smz.kat".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![
                (1, "SMZ_A".to_owned(), rect_wkt(1.0, 1.0, 1.02, 1.05)),
                (2, "SMZ_B".to_owned(), rect_wkt(1.01, 1.0, 1.03, 1.05)),
            ],
        },
    );
    let compiled = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .unwrap();
    let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
    let cell = CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col: 0,
    };
    let cov_a = lb
        .tables()
        .coverage
        .iter()
        .find(|c| c.cell == cell && c.unit == UnitRef::Smz(SmzId::new("SMZ_A").unwrap()))
        .unwrap();
    let cov_b = lb
        .tables()
        .coverage
        .iter()
        .find(|c| c.cell == cell && c.unit == UnitRef::Smz(SmzId::new("SMZ_B").unwrap()))
        .unwrap();
    assert_eq!(cov_a.area_cm2, 10);
    assert_eq!(cov_b.area_cm2, 10);
    // Layer union counts each atom at most once -> 15 cm^2!
    let union_cm2: u64 = lb.tables().atoms[0]
        .atoms
        .iter()
        .filter(|a| a.slots[2] != 0)
        .map(|a| u64::from(a.area_cm2))
        .sum();
    assert_eq!(union_cm2, 15);
}

#[test]
fn slot_order_and_sparse_storage() {
    let hs = sha256(b"s");
    let hp = sha256(b"p");
    let (corpus, root) = mk_corpus(&[("stands.a", hs), ("parcels.a", hp)]);
    let toml = mk_lbsrc_toml(
        &root,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.a"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false

[[source]]
source_id = "parcels.a"
sha256 = "{hp}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "parcel"
off_property = false
"#
        ),
    );
    let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
    let mut inputs = GeoCompileInputs::default();
    inputs.sources.insert(
        "stands.a".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(1, "S1".to_owned(), rect_wkt(0.0, 0.0, 15.0, 30.0))],
        },
    );
    inputs.sources.insert(
        "parcels.a".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(2, "P1".to_owned(), rect_wkt(0.0, 0.0, 15.0, 30.0))],
        },
    );
    let compiled = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .unwrap();
    let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
    // Only cell (0,0) stored; cell keeps its no-data half so sum == 9,000,000 cm^2.
    assert_eq!(lb.tables().atoms.len(), 1);
    assert_eq!(lb.tables().tile_sums.len(), 1);
    assert_eq!(lb.tables().tile_sums[0].area_cm2, 9_000_000);
    let atoms = &lb.tables().atoms[0].atoms;
    assert_eq!(atoms.len(), 2);
    // Slot 0 = Stand, Slot 1 = Parcel; empty slots 2..6 are 0.
    let covered = atoms.iter().find(|a| a.slots[0] != 0).unwrap();
    assert_ne!(covered.slots[1], 0);
    assert_eq!(&covered.slots[2..], &[0, 0, 0, 0]);
    let nodata = atoms.iter().find(|a| a.slots[0] == 0).unwrap();
    assert_eq!(nodata.slots, [0; 6]);
}

#[test]
fn faces_over_4096_refused_130() {
    let mut tables = fforest_landbase::Tables::empty();
    let cell = CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col: 0,
    };
    let mut group = Vec::with_capacity(4_097);
    for i in 0..4_097u16 {
        group.push(CoverageAtom {
            cell,
            idx: i,
            slots: [0; 6],
            area_cm2: if i == 0 { 9_000_000 } else { 0 },
        });
    }
    tables.atoms.push(TileAtomGroup {
        tile: cell.tile,
        atoms: group,
    });
    let err = validate_table_memberships(&tables, 16, 9_000_000, "fforest_geo").unwrap_err();
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit(), ExitCode(8));
}

#[test]
fn tile_cells_over_1024_refused_130() {
    let tables = fforest_landbase::Tables::empty();
    let err = validate_table_memberships(&tables, 1_025, 9_000_000, "fforest_geo").unwrap_err();
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit(), ExitCode(8));
}

#[test]
fn tile_index_over_32767_refused_130() {
    let mut tables = fforest_landbase::Tables::empty();
    let tile = TileId { y: 32_768, x: 0 };
    tables.atoms.push(TileAtomGroup {
        tile,
        atoms: vec![CoverageAtom {
            cell: CellId { tile, row: 0, col: 0 },
            idx: 0,
            slots: [0; 6],
            area_cm2: 9_000_000,
        }],
    });
    let err = validate_table_memberships(&tables, 16, 9_000_000, "fforest_geo").unwrap_err();
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit(), ExitCode(8));
}

#[test]
fn areas_table_and_bound() {
    for ppm in [0u32, 1, 1_000] {
        let hs = sha256(b"st");
        let hp = sha256(b"pa");
        let (corpus, root) = mk_corpus(&[("stands.b", hs), ("parcels.b", hp)]);
        let toml = mk_lbsrc_toml(
            &root,
            16,
            ppm,
            &format!(
                r#"[[source]]
source_id = "stands.b"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false

[[source]]
source_id = "parcels.b"
sha256 = "{hp}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "parcel"
off_property = false
"#
            ),
        );
        let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
        let mut inputs = GeoCompileInputs::default();
        inputs.sources.insert(
            "stands.b".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(1, "S1".to_owned(), rect_wkt(0.0, 0.0, 30.0, 30.0))],
            },
        );
        inputs.sources.insert(
            "parcels.b".to_owned(),
            GeoSourceData::Wkt {
                crs_code: EpsgCode::new("EPSG:5070"),
                features: vec![(2, "P1".to_owned(), rect_wkt(0.0, 0.0, 30.0, 30.0))],
            },
        );
        let compiled = compile_geo_coverage_seal(
            &lbsrc,
            &corpus,
            &root,
            &inputs,
            &GeoCompileOptions::default(),
        )
        .unwrap();
        let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
        assert_eq!(lb.tables().areas.len(), 2);
        let expected_qty = ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE);
        let expected_bound = area_bound(&expected_qty, ppm);
        // Independent u128 formula check: ceil(A * ((10^6 + p)^2 - 10^12) / 10^12) cm^2.
        let p = u128::from(ppm);
        let factor = (1_000_000u128 + p) * (1_000_000u128 + p) - 1_000_000_000_000u128;
        let bound_cm2 = (9_000_000u128 * factor).div_ceil(1_000_000_000_000u128);
        assert_eq!(expected_bound.mantissa, i128::try_from(bound_cm2).unwrap());
        for row in &lb.tables().areas {
            assert_eq!(row.area.area, expected_qty);
            assert_eq!(row.area.bound, expected_bound);
            assert_eq!(row.area.class, EvidenceClass::Derived);
        }
        // No `area_legal` or Claim body anywhere in artifact bytes.
        assert!(!compiled.sealed.bytes.windows(10).any(|w| w == b"area_legal"));
    }
}

#[test]
fn layout_root_and_manifest_digest() {
    let hs = sha256(b"st-root");
    let (corpus, root) = mk_corpus(&[("stands.r", hs)]);
    let toml = mk_lbsrc_toml(
        &root,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.r"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
"#
        ),
    );
    let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
    let mut inputs = GeoCompileInputs::default();
    inputs.sources.insert(
        "stands.r".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(1, "S1".to_owned(), rect_wkt(0.0, 0.0, 30.0, 30.0))],
        },
    );
    let compiled = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .unwrap();
    let digests = compute_table_digests(&compiled.artifact).unwrap();
    assert_eq!(digests.len(), TABLE_KEYS.len());
    let expected_manifest_d =
        Digest32::derive("FMT-LB-1/manifest", &compiled.artifact.manifest.to_p8());
    assert_eq!(compiled.artifact.manifest.manifest_digest(), expected_manifest_d);
    let recomputed = root_from_digests(&digests, expected_manifest_d);
    assert_eq!(recomputed, compiled.sealed.id);
}

#[test]
fn coverage_only_seal_knownness_unknown() {
    let hs = sha256(b"st-unk");
    let (corpus, root) = mk_corpus(&[("stands.u", hs)]);
    let toml = mk_lbsrc_toml(
        &root,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.u"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
"#
        ),
    );
    let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
    let mut inputs = GeoCompileInputs::default();
    inputs.sources.insert(
        "stands.u".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(1, "S1".to_owned(), rect_wkt(0.0, 0.0, 30.0, 30.0))],
        },
    );
    let compiled = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .unwrap();
    let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
    assert!(lb.tables().knownness.is_empty());
    let kn = lb.knownness(&UnitRef::Stand(StandId::new("S1").unwrap()));
    assert_eq!(kn.terrain, Known::Unknown(UnknownWhy::NoEvidence));
    assert_eq!(kn.openings, Known::Unknown(UnknownWhy::NoEvidence));
    assert_eq!(kn.topology, Known::Unknown(UnknownWhy::NoEvidence));
}

#[test]
fn receipts_stage_5_and_10_and_stage_receipts_written() {
    let hs = sha256(b"st-rcpt");
    let (corpus, root) = mk_corpus(&[("stands.rc", hs)]);
    let toml = mk_lbsrc_toml(
        &root,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.rc"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
"#
        ),
    );
    let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
    let mut inputs = GeoCompileInputs::default();
    inputs.sources.insert(
        "stands.rc".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(1, "S1".to_owned(), rect_wkt(0.0, 0.0, 30.0, 30.0))],
        },
    );
    let compiled = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .unwrap();
    let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
    let stages: Vec<(u8, &str)> = lb
        .tables()
        .receipts
        .iter()
        .map(|r| (r.stage, r.name.as_str()))
        .collect();
    assert_eq!(
        stages,
        vec![
            (1, "admit"),
            (2, "parse"),
            (3, "validate"),
            (4, "project"),
            (5, "overlay"),
            (10, "seal"),
        ]
    );
    let all_digests: BTreeMap<&str, Digest32> = compute_table_digests(&compiled.artifact)
        .unwrap()
        .into_iter()
        .collect();
    let r5 = &lb.tables().receipts[4];
    let r5_keys: Vec<&str> = r5.counts.iter().map(|(k, _)| k.as_str()).collect();
    let mut r5_sorted = r5_keys.clone();
    r5_sorted.sort();
    assert_eq!(r5_keys, r5_sorted);
    for (k, d) in &r5.outputs {
        assert_eq!(all_digests[k.as_str()], *d);
    }
    let r10 = &lb.tables().receipts[5];
    assert_eq!(r10.outputs.len(), TABLE_KEYS.len() - 1);
    for (k, d) in &r10.outputs {
        assert_ne!(k, "receipts");
        assert_eq!(all_digests[k.as_str()], *d);
    }
}

#[test]
fn lbsrc_errors() {
    let hs = sha256(b"st-err");
    let (corpus, root) = mk_corpus(&[("stands.ok", hs)]);
    // 1. Non-member source -> 258.
    let bad_member = mk_lbsrc_toml(
        &root,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.absent"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
"#
        ),
    );
    let lbsrc = parse_lbsrc_toml(bad_member.as_bytes()).unwrap();
    let e258 = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &GeoCompileInputs::default(),
        &GeoCompileOptions::default(),
    )
    .unwrap_err();
    assert_eq!(e258.code(), REF_258);

    // 2. Syntax outside §30.6 TOML (inline table) -> 527.
    let bad_syntax = "version = 1\ngrid = { crs = \"EPSG:5070\" }\n";
    let e527 = parse_lbsrc_toml(bad_syntax.as_bytes()).unwrap_err();
    assert_eq!(e527.code(), REF_527);

    // 3. Bad `[grid]` value (cell_m = 0) -> 218.
    let bad_grid = format!(
        "version = 1\ncorpus = \"{root}\"\nsynthetic = true\nhorizon_start = \"2026-03-01T00:00:00.000000Z\"\n[grid]\ncrs = \"EPSG:5070\"\ncell_m = 0\ntile_cells = 16\ngrid_origin_mm = [0, 0]\n[grid.vertical_ref]\ndatum = \"NAVD88\"\nunits = \"m\"\n[tolerances]\nsegmentation_mm = 1\nsnapping_mm = 1\nprojection_ppm = 1\naccess_mm = 1\n[metric]\nmax_scale_anisotropy_ppm = 1\nmax_tile_convergence_var_ddeg = 1\nslope_err_permille = 1\n"
    );
    let e218 = parse_lbsrc_toml(bad_grid.as_bytes()).unwrap_err();
    assert_eq!(e218.code(), REF_218);
}

#[test]
fn leaf_result_line_and_131_refusal_stages_nothing() {
    let dir = std::env::temp_dir().join(format!(
        "fforest-geo-leaf-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let wkt_csv = b"fid,unit_key,crs,wkt\n1,S1,EPSG:5070,\"POLYGON((0 0,30 0,30 30,0 30,0 0))\"\n";
    let wkt_sha = sha256(wkt_csv);
    let (corpus, corpus_root) = mk_corpus(&[("stands.leaf", wkt_sha)]);
    let corpus_path = dir.join("corpus.json");
    fs::write(&corpus_path, p8_encode(&corpus).unwrap()).unwrap();
    fs::write(dir.join("stands.leaf.wkt.csv"), wkt_csv).unwrap();

    let lbsrc_toml = mk_lbsrc_toml(
        &corpus_root,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.leaf"
sha256 = "{wkt_sha}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
"#
        ),
    );
    let lbsrc_path = dir.join("sources.toml");
    fs::write(&lbsrc_path, &lbsrc_toml).unwrap();

    let staging = dir.join("stage_ok");
    let leaves = registered_leaves();
    let mut out = Vec::new();
    let rc = main_with(
        &[
            "--staging".to_owned(),
            staging.to_string_lossy().into_owned(),
            "landbase".to_owned(),
            "compile".to_owned(),
            "--sources".to_owned(),
            lbsrc_path.to_string_lossy().into_owned(),
            "--producer".to_owned(),
            "fforest-geo".to_owned(),
            "--corpus-manifest".to_owned(),
            corpus_path.to_string_lossy().into_owned(),
            "--source-dir".to_owned(),
            dir.to_string_lossy().into_owned(),
        ],
        &leaves,
        &mut out,
    );
    assert_eq!(rc, 0);
    let res: IngestLeafResult = decode(&out[..out.len() - 1]).unwrap();
    assert_eq!(res.leaf, "landbase compile");
    assert!(res.refusal.is_none());
    assert_eq!(res.staged.len(), 1);
    assert_eq!(res.staged[0].0, "FMT-LB-1");
    let staged_id = LandbaseId(res.staged[0].1);
    let staged_bytes = fs::read(
        staging
            .join("staging")
            .join("FMT-LB-1")
            .join(staged_id.0.to_hex())
            .join("artifact.lb1"),
    )
    .unwrap();
    let lb = load(&staged_bytes, &staged_id).unwrap();
    assert!(matches!(lb.manifest().producer, Producer::FforestGeo { .. }));

    // Planted bowtie -> refuses 131, exits 3, stages nothing!
    let bad_csv =
        b"fid,unit_key,crs,wkt\n1,BAD,EPSG:5070,\"POLYGON((0 0,30 30,30 0,0 30,0 0))\"\n";
    let bad_sha = sha256(bad_csv);
    let (bad_corpus, bad_croot) = mk_corpus(&[("stands.bad", bad_sha)]);
    let bad_cpath = dir.join("bad_corpus.json");
    fs::write(&bad_cpath, p8_encode(&bad_corpus).unwrap()).unwrap();
    fs::write(dir.join("stands.bad.wkt.csv"), bad_csv).unwrap();
    let bad_lbsrc = mk_lbsrc_toml(
        &bad_croot,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.bad"
sha256 = "{bad_sha}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
"#
        ),
    );
    let bad_lpath = dir.join("bad_sources.toml");
    fs::write(&bad_lpath, bad_lbsrc).unwrap();
    let bad_stage = dir.join("stage_bad");
    let mut bad_out = Vec::new();
    let bad_rc = main_with(
        &[
            "--staging".to_owned(),
            bad_stage.to_string_lossy().into_owned(),
            "landbase".to_owned(),
            "compile".to_owned(),
            "--sources".to_owned(),
            bad_lpath.to_string_lossy().into_owned(),
            "--producer".to_owned(),
            "fforest-geo".to_owned(),
            "--corpus-manifest".to_owned(),
            bad_cpath.to_string_lossy().into_owned(),
            "--source-dir".to_owned(),
            dir.to_string_lossy().into_owned(),
        ],
        &leaves,
        &mut bad_out,
    );
    assert_eq!(bad_rc, 3);
    let bad_res: IngestLeafResult = decode(&bad_out[..bad_out.len() - 1]).unwrap();
    assert_eq!(bad_res.refusal.unwrap().code(), REF_131);
    assert!(bad_res.staged.is_empty());
    assert!(!bad_stage.join("staging").join("FMT-LB-1").exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn base_ops_recompile_tiles_and_geo_over_oracle_refuses_110() {
    let dir = std::env::temp_dir().join(format!(
        "fforest-geo-recomp-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    // 2 tiles side-by-side (`tile_cells = 2`, 60 m per tile):
    // S1 sits in tile (0,0) [0..60 m], S2 sits in tile (0,1) [60..120 m].
    let wkt_csv = concat!(
        "fid,unit_key,crs,wkt\n",
        "1,S1,EPSG:5070,\"POLYGON((0 0,30 0,30 30,0 30,0 0))\"\n",
        "2,S2,EPSG:5070,\"POLYGON((60 0,90 0,90 30,60 30,60 0))\"\n",
    )
    .as_bytes();
    let wkt_sha = sha256(wkt_csv);
    let (corpus, croot) = mk_corpus(&[("stands.2t", wkt_sha)]);
    let cpath = dir.join("corpus.json");
    fs::write(&cpath, p8_encode(&corpus).unwrap()).unwrap();
    fs::write(dir.join("stands.2t.wkt.csv"), wkt_csv).unwrap();
    let lbsrc_toml = mk_lbsrc_toml(
        &croot,
        2,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.2t"
sha256 = "{wkt_sha}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
"#
        ),
    );
    let lpath = dir.join("sources.toml");
    fs::write(&lpath, &lbsrc_toml).unwrap();

    let staging = dir.join("staging_root");
    let leaves = registered_leaves();
    let mut out1 = Vec::new();
    let rc1 = main_with(
        &[
            "--staging".to_owned(),
            staging.to_string_lossy().into_owned(),
            "landbase".to_owned(),
            "compile".to_owned(),
            "--sources".to_owned(),
            lpath.to_string_lossy().into_owned(),
            "--producer".to_owned(),
            "fforest-geo".to_owned(),
            "--corpus-manifest".to_owned(),
            cpath.to_string_lossy().into_owned(),
            "--source-dir".to_owned(),
            dir.to_string_lossy().into_owned(),
        ],
        &leaves,
        &mut out1,
    );
    assert_eq!(rc1, 0);
    let base_res: IngestLeafResult = decode(&out1[..out1.len() - 1]).unwrap();
    let base_id = LandbaseId(base_res.staged[0].1);

    // RefineFace touching ONLY tile (0,0) -> restages ONLY tile (0,0) (never tile (0,1)!).
    let parent_face = FaceId::new(
        CellId {
            tile: TileId { y: 0, x: 0 },
            row: 0,
            col: 0,
        },
        0,
    )
    .unwrap();
    let child_face_1 = FaceId::new(
        CellId {
            tile: TileId { y: 0, x: 0 },
            row: 0,
            col: 0,
        },
        1,
    )
    .unwrap();
    let child_face_2 = FaceId::new(
        CellId {
            tile: TileId { y: 0, x: 0 },
            row: 0,
            col: 0,
        },
        2,
    )
    .unwrap();
    let body = AmendmentBody {
        base: base_id,
        ops: vec![AmendOp::RefineFace {
            face: parent_face,
            by: source_ref_for("stands.2t"),
            map: AmendmentFaceMap {
                parent: parent_face,
                children: vec![child_face_1, child_face_2],
            },
        }],
    };
    let ops_path = dir.join("ops.toml");
    fs::write(&ops_path, format_lbamend_toml(&body)).unwrap();

    let mut out2 = Vec::new();
    let rc2 = main_with(
        &[
            "--staging".to_owned(),
            staging.to_string_lossy().into_owned(),
            "landbase".to_owned(),
            "compile".to_owned(),
            "--sources".to_owned(),
            lpath.to_string_lossy().into_owned(),
            "--producer".to_owned(),
            "fforest-geo".to_owned(),
            "--base".to_owned(),
            base_id.0.to_hex(),
            "--ops".to_owned(),
            ops_path.to_string_lossy().into_owned(),
            "--corpus-manifest".to_owned(),
            cpath.to_string_lossy().into_owned(),
            "--source-dir".to_owned(),
            dir.to_string_lossy().into_owned(),
        ],
        &leaves,
        &mut out2,
    );
    assert_eq!(rc2, 0);
    let recomp_res: IngestLeafResult = decode(&out2[..out2.len() - 1]).unwrap();
    let recomp_id = LandbaseId(recomp_res.staged[0].1);
    let recomp_dir = staging
        .join("staging")
        .join("FMT-LB-1")
        .join(recomp_id.0.to_hex());
    let recomp_lb = load(&fs::read(recomp_dir.join("artifact.lb1")).unwrap(), &recomp_id).unwrap();
    let tiles: BTreeSet<TileId> = recomp_lb.tables().atoms.iter().map(|g| g.tile).collect();
    assert_eq!(tiles, BTreeSet::from([TileId { y: 0, x: 0 }]));
    assert!(recomp_dir.join("recompiled_tiles.json").is_file());

    // B3D-WP-04-107: `--producer fforest-geo --base <ExternalOracle> --ops` refuses 110 (exit 2)
    // BEFORE reading `--sources` and stages nothing.
    let mut out3 = Vec::new();
    let rc3 = main_with(
        &[
            "landbase".to_owned(),
            "compile".to_owned(),
            "--sources".to_owned(),
            "/does/not/exist/sources.toml".to_owned(),
            "--producer".to_owned(),
            "fforest-geo".to_owned(),
            "--base".to_owned(),
            "1111111111111111111111111111111111111111111111111111111111111111".to_owned(),
            "--base-producer".to_owned(),
            "oracle".to_owned(),
            "--ops".to_owned(),
            "/does/not/exist/ops.toml".to_owned(),
        ],
        &leaves,
        &mut out3,
    );
    assert_eq!(rc3, 2);
    let r3: IngestLeafResult = decode(&out3[..out3.len() - 1]).unwrap();
    assert_eq!(r3.refusal.unwrap().code(), REF_110);
    assert!(r3.staged.is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn seal_layout_pads_keys_tag0_footprints_and_source_positional_accuracy_read() {
    let hs1 = sha256(b"st-acc1");
    let hs2 = sha256(b"st-acc2");
    let (corpus, root) = mk_corpus(&[("stands.acc", hs1), ("parcels.noacc", hs2)]);
    let toml = mk_lbsrc_toml(
        &root,
        16,
        250,
        &format!(
            r#"[[source]]
source_id = "stands.acc"
sha256 = "{hs1}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
positional_accuracy_mm = 10000

[[source]]
source_id = "parcels.noacc"
sha256 = "{hs2}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "parcel"
off_property = false
"#
        ),
    );
    let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
    let mut inputs = GeoCompileInputs::default();
    inputs.sources.insert(
        "stands.acc".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(1, "S1".to_owned(), rect_wkt(0.0, 0.0, 30.0, 30.0))],
        },
    );
    inputs.sources.insert(
        "parcels.noacc".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(2, "P1".to_owned(), rect_wkt(0.0, 0.0, 30.0, 30.0))],
        },
    );
    let compiled = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .unwrap();

    // B3D-WP-04-104: positional_accuracy_mm reaches stage 7 metadata accurately.
    assert_eq!(compiled.source_accuracies[0].positional_accuracy_mm, Some(10_000));
    assert_eq!(compiled.source_accuracies[1].positional_accuracy_mm, None);

    // B3D-WP-04-100, -101, -106, FINAL-04: every table key present, tag 0 Derived on areas &
    // harvest_units, one footprints row per Stand resolving to its atoms, all 4 tolerances copied.
    let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
    assert_eq!(lb.manifest().tolerances, [1_000, 10, 250, 50_000]);
    assert!(lb.tables().areas.iter().all(|r| r.area.class == EvidenceClass::Derived));
    assert!(
        lb.tables()
            .harvest_units
            .iter()
            .all(|h| h.area.class == EvidenceClass::Derived)
    );
    assert_eq!(lb.tables().footprints.len(), 1);
    assert_eq!(lb.tables().footprints[0].atom_keys.len(), 1);
    assert_eq!(
        compute_table_digests(&compiled.artifact).unwrap().len(),
        TABLE_KEYS.len()
    );
}

#[test]
fn row_key_overflow_bad_membership_and_seal_failure_refused_130() {
    // 1. Row/col >= tile_cells -> 130.
    let mut t1 = fforest_landbase::Tables::empty();
    let tile = TileId { y: 0, x: 0 };
    t1.atoms.push(TileAtomGroup {
        tile,
        atoms: vec![CoverageAtom {
            cell: CellId { tile, row: 16, col: 0 },
            idx: 0,
            slots: [0; 6],
            area_cm2: 9_000_000,
        }],
    });
    assert_eq!(
        validate_table_memberships(&t1, 16, 9_000_000, "fforest_geo")
            .unwrap_err()
            .code(),
        REF_130
    );

    // 2. Entry 0 not empty -> 130.
    let mut t2 = fforest_landbase::Tables::empty();
    t2.dict_stand = vec![vec![StandId::new("S1").unwrap()]];
    assert_eq!(
        validate_table_memberships(&t2, 16, 9_000_000, "fforest_geo")
            .unwrap_err()
            .code(),
        REF_130
    );

    // 3. Non-ascending set in dictionary -> 130.
    let mut t3 = fforest_landbase::Tables::empty();
    t3.dict_stand = vec![
        Vec::new(),
        vec![StandId::new("S2").unwrap(), StandId::new("S1").unwrap()],
    ];
    assert_eq!(
        validate_table_memberships(&t3, 16, 9_000_000, "fforest_geo")
            .unwrap_err()
            .code(),
        REF_130
    );

    // 4. Coverage referencing unknown member -> 130.
    let mut t4 = fforest_landbase::Tables::empty();
    t4.coverage.push(Coverage {
        cell: CellId { tile, row: 0, col: 0 },
        unit: UnitRef::Parcel(ParcelId::new("GHOST").unwrap()),
        area_cm2: 100,
    });
    assert_eq!(
        validate_table_memberships(&t4, 16, 9_000_000, "fforest_geo")
            .unwrap_err()
            .code(),
        REF_130
    );

    // 5. Seal failure: altering an atom after `check_inv_lb1` refuses 130 on `load`.
    let hs = sha256(b"st-tamper");
    let (corpus, root) = mk_corpus(&[("stands.t", hs)]);
    let toml = mk_lbsrc_toml(
        &root,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.t"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
"#
        ),
    );
    let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
    let mut inputs = GeoCompileInputs::default();
    inputs.sources.insert(
        "stands.t".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(1, "S1".to_owned(), rect_wkt(0.0, 0.0, 30.0, 30.0))],
        },
    );
    let compiled = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .unwrap();
    check_inv_lb1(&compiled.artifact).unwrap();
    let mut tampered = compiled.artifact.clone();
    tampered.tables.atoms[0].atoms[0].area_cm2 -= 1;
    let tampered_sealed = encode_structural(&tampered).unwrap();
    // Re-load fails 130 (INV-LB-1 cell sum violated AND root differs).
    let err = load(&tampered_sealed.bytes, &tampered_sealed.id).unwrap_err();
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit(), ExitCode(8));
    // And atomic staging fault leaves no partial directory.
    let fault_dir = std::env::temp_dir().join(format!(
        "fforest-geo-stagefault-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&fault_dir);
    assert!(stage_geo_artifact(&fault_dir, &compiled, StageFault::BeforeRename).is_err());
    let stage_root = fault_dir.join("staging").join("FMT-LB-1");
    assert!(!stage_root.join(compiled.sealed.id.0.to_hex()).exists());
    let leftover: Vec<_> = fs::read_dir(&stage_root)
        .map(|it| it.collect::<Result<Vec<_>, _>>().unwrap())
        .unwrap_or_default();
    assert!(
        leftover.is_empty(),
        "expected zero leftover staging entries, got {leftover:?}"
    );
    let _ = fs::remove_dir_all(&fault_dir);
}

#[test]
fn quantization_collapse_refused_131_before_overlay() {
    let hs = sha256(b"st-qcol");
    let (corpus, root) = mk_corpus(&[("stands.q", hs)]);
    let toml = mk_lbsrc_toml(
        &root,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.q"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false
"#
        ),
    );
    let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
    let mut inputs = GeoCompileInputs::default();
    // Valid triangle in f64 (0.0001 m = 0.1 mm wide), collapses to collinear zero-area segment
    // when quantized to integer mm -> stage-5 validate_quantized refuses REF-131!
    inputs.sources.insert(
        "stands.q".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(
                1,
                "TINY".to_owned(),
                "POLYGON((10 10,10.0002 10,10.0001 10.0002,10 10))".to_owned(),
            )],
        },
    );
    let err = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_131);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn manifest_producer_and_transforms_in_input_order() {
    let h1 = sha256(b"src-4269");
    let h2 = sha256(b"src-5070");
    let (corpus, root) = mk_corpus(&[("stands.geog", h1), ("parcels.proj", h2)]);
    let toml = mk_lbsrc_toml(
        &root,
        16,
        100,
        &format!(
            r#"[[source]]
source_id = "stands.geog"
sha256 = "{h1}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false

[[source]]
source_id = "parcels.proj"
sha256 = "{h2}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "parcel"
off_property = false
"#
        ),
    );
    let lbsrc = parse_lbsrc_toml(toml.as_bytes()).unwrap();
    let mut inputs = GeoCompileInputs::default();
    // Geographic NAD83 (EPSG:4269) projected via Albers 9822 into EPSG:5070!
    inputs.sources.insert(
        "stands.geog".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:4269"),
            features: vec![(
                1,
                "S_GEOG".to_owned(),
                "POLYGON((-96.0 39.0,-95.999 39.0,-95.999 39.001,-96.0 39.001,-96.0 39.0))"
                    .to_owned(),
            )],
        },
    );
    inputs.sources.insert(
        "parcels.proj".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(2, "P_PROJ".to_owned(), rect_wkt(0.0, 0.0, 30.0, 30.0))],
        },
    );
    let compiled = compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &inputs,
        &GeoCompileOptions::default(),
    )
    .unwrap();
    let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
    assert_eq!(
        lb.manifest().producer,
        Producer::FforestGeo {
            version: super::FFOREST_GEO_PRODUCER_VERSION.to_owned(),
        }
    );
    // `manifest.transforms` matches `tables.transforms` digests in exact `manifest.inputs` order.
    assert_eq!(lb.manifest().inputs.len(), 2);
    assert_eq!(lb.manifest().transforms.len(), 2);
    assert_eq!(lb.tables().transforms.len(), 2);
    for ((inp, xform), dig) in lb
        .manifest()
        .inputs
        .iter()
        .zip(&lb.tables().transforms)
        .zip(&lb.manifest().transforms)
    {
        assert_eq!(inp.source, xform.source);
        assert_eq!(xform.digest(), *dig);
    }
    assert_eq!(lb.tables().areas.len(), 2);
}
