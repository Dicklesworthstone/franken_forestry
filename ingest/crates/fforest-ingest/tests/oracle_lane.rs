//! `BD-130` oracle-lane Landbase producer & `FMT-LBSRC-1` integration and property suite.
//!
//! Covers all pure-Rust offline `BD-130` requirements over synthetic KAT CSV inputs (explicitly
//! synthetic unit/integration inputs; live lab-runner `FF-ORA-GDAL`/`FF-ORA-PROJ` binary pins
//! and `oracle_kat_basket.lb1` are not fabricated here):
//! - `FMT-LBSRC-1` golden parse, canonical round-trip, and `527`/`258`/`157`/`218` refusals
//! - `FF-ORA-GDAL` / `FF-ORA-PROJ` pre-subprocess pin verification (`526/6`)
//! - Recipe `refusal.json` (`131`/`132`/`157`) and exit/timeout/short-CSV failures (`553/5`)
//! - Exact integer µm² floor + largest-remainder conservation (`INV-LB-1`, `130/8`, tie to lower
//!   `idx`), disjoint same-tuple `FaceId`s (`FS-01`), and `GATE-GEO-01` SMZ overlap KAT
//!   (`A = 10`, `B = 10`, `A ∪ B = 15 cm²`)
//! - Shared K0 derivations (`BD-126`, `BD-127`, `BD-128`), `Producer::ExternalOracle` +
//!   `Transferred` tagging (`INV-LB-8`), `require_certifiable` (`259/8`), `knownness`, exact 3
//!   `receipts`, `transforms`, `FMT-ORACLE-1` run receipt, atomic staging, `landbase compile`
//!   leaf result line, `--producer fforest-geo --base <oracle>` (`110/2`), and 200-shuffle
//!   Philox determinism.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicUsize, Ordering};

use fforest_core::assurance::OracleCaptureRecord;
use fforest_core::authz::Label;
use fforest_core::data_contract::{
    DataSourceRecord, EvidenceMethod, IngestLeafResult, LicenceSet, LicenceTier, MvcTier,
    ProductRecord, ValidationCorpusManifest, decode, encode as p8_encode,
};
use fforest_core::ids::{
    BeadId, CellId, Digest32, LandbaseId, MarketNodeId, OracleId, PersonId, Principal, RoleId,
    Sha256, SmzId, StandId, TileId, UnitId,
};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::{
    REF_110, REF_130, REF_131, REF_132, REF_157, REF_218, REF_258, REF_259, REF_526, REF_527,
    REF_553,
};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, RecordTime, TimeEvidence, TimeSource};
use fforest_core::units::{EvidenceClass, Known, UnknownWhy};
use fforest_ingest::bin_dispatch::main_with;
use fforest_ingest::compile::lbsrc::{format_lbsrc_toml, parse_lbsrc_toml};
use fforest_ingest::compile::oracle::{
    DEFAULT_RECIPE_TIMEOUT_S, FF_ORA_GDAL_ROW, FF_ORA_PROJ_ROW, OracleConvertContext,
    OracleCsvBundle, OracleRecipeRunner, OracleToolPin, OracleToolPins, OracleToolProbe,
    ProcessRecipeRunner, ProducerFlag, RecipeConfig, RecipeOutcome, StageFault,
    allocate_cell_areas_um2, check_producer_matches_base, compute_slope_err_permille,
    convert_oracle_csvs, parse_recipe_toml, parse_tools_toml, run_oracle_pipeline,
    stage_oracle_artifact, validate_crs_code, validate_recipe_outcome, verify_oracle_tool_pins,
};
use fforest_ingest::leaves::{landbase_compile_with, registered_leaves};
use fforest_landbase::{
    CoverageDictionaries, CoverageIndex, CrsCode, LandbaseView, Producer, TABLE_KEYS, TileAtoms,
    UnitRef, UnknownTally, aoa_for_landbase, decode as lb_decode, encode as lb_encode,
    load as lb_load, require_certifiable,
};

const GOLDEN_LBSRC: &str = include_str!("golden/fmt_lbsrc1.toml");

fn temp_dir(tag: &str) -> PathBuf {
    static CTR: AtomicUsize = AtomicUsize::new(0);
    let n = CTR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "fforest_bd130_{}_{}_{}",
        tag,
        std::process::id(),
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn sample_record_time() -> RecordTime {
    let t = ForestTime::from_str("2026-01-15T00:00:00.000000Z").unwrap();
    RecordTime {
        lo: t,
        hi: t,
        evidence: TimeEvidence {
            source: TimeSource::Mirror,
            receipt: None,
        },
    }
}

fn mk_source_record(
    source_id: &str,
    content_sha_hex: &str,
    vintage_tag: &str,
    licence: LicenceTier,
) -> DataSourceRecord {
    DataSourceRecord {
        source_id: source_id.to_owned(),
        canonical_url: format!("https://example.gov/{source_id}"),
        retrieved: sample_record_time(),
        content_sha256: Sha256::from_hex_full(content_sha_hex).unwrap(),
        terms_url: "https://example.gov/terms".to_owned(),
        terms_sha256: sha256(b"public-domain-terms"),
        vintage_tag: vintage_tag.to_owned(),
        products: vec![ProductRecord {
            product_id: "primary".to_owned(),
            fields: vec!["value".to_owned()],
            method: EvidenceMethod::DirectMeasurement,
            error_model: None,
            lineage: BTreeSet::new(),
            native: None,
        }],
        coverage_mask_ref: None,
        licence,
        confidentiality: Label::public(),
        mvc_tier: MvcTier::Mvc0Wedge,
        dialect_id: "generic.v1".to_owned(),
    }
}

fn mk_corpus_for_kat() -> (ValidationCorpusManifest, Digest32, Vec<u8>) {
    let sources = vec![
        mk_source_record(
            "usgs.3dep.30m.2026",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "2026-09-30",
            LicenceTier::T1PublicDomain,
        ),
        mk_source_record(
            "census.tiger.roads.2025",
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "2025",
            LicenceTier::T1PublicDomain,
        ),
        mk_source_record(
            "analog.stands.kat.2026",
            "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
            "2026-v1",
            LicenceTier::T1PublicDomain,
        ),
        mk_source_record(
            "usfs.lcms.2025",
            "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
            "2025-11",
            LicenceTier::T1PublicDomain,
        ),
    ];
    let manifest = ValidationCorpusManifest {
        corpus_id: "mvc0-2026-01-15".to_owned(),
        tier: MvcTier::Mvc0Wedge,
        synthetic: true,
        sources,
        licences: LicenceSet {
            sources: BTreeMap::new(),
            tiers: BTreeSet::from([fforest_core::data_contract::LicenceTierKey::T1]),
        },
        notice_bundle_sha256: None,
        compiled_landbase_digests: Vec::new(),
        analog_mill_universe: None,
        terrain_thresholds: None,
        pair_corpora: Vec::new(),
    };
    let bytes = p8_encode(&manifest).expect("encode corpus manifest");
    let root = fforest_core::cas::root(&bytes).expect("cas root");
    (manifest, root, bytes)
}

fn kat_lbsrc_toml(corpus_root: &Digest32) -> String {
    format!(
        r#"version = 1
corpus = "{corpus_root}"
synthetic = true
horizon_start = "2026-01-01T00:00:00.000000Z"
sim_assumed_fvs_sn_eco_unit = "232F"
seed_domain = "MVC0/SyntheticKat/v1"
[grid]
crs = "EPSG:5070"
cell_m = 30
tile_cells = 1024
grid_origin_mm = [0, 0]
terrain_subgrid_m = 10
[grid.vertical_ref]
datum = "NAVD88"
units = "m"
epoch = "2012B"
[tolerances]
segmentation_mm = 100
snapping_mm = 10
projection_ppm = 100
access_mm = 5000
[metric]
max_scale_anisotropy_ppm = 1000
max_tile_convergence_var_ddeg = 50
slope_err_permille = 50
[[source]]
source_id = "usgs.3dep.30m.2026"
sha256 = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
tier = "T1"
vintage_year = 2026
vintage_edition = "2026-09-30"
role = "dem"
off_property = false
drop_zm = false
vertical_rmse_mm = 1200
positional_accuracy_mm = 5000
vertical_ref.datum = "NAVD88"
vertical_ref.units = "m"
vertical_ref.epoch = "2012B"
[[source]]
source_id = "census.tiger.roads.2025"
sha256 = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
tier = "T1"
vintage_year = 2025
vintage_edition = "2025"
role = "road"
off_property = true
drop_zm = true
positional_accuracy_mm = 10000
[[source]]
source_id = "analog.stands.kat.2026"
sha256 = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
tier = "T1"
vintage_year = 2026
vintage_edition = "v1"
role = "stand"
off_property = false
drop_zm = false
positional_accuracy_mm = 5000
[[source]]
source_id = "usfs.lcms.2025"
sha256 = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd"
tier = "T1"
vintage_year = 2025
vintage_edition = "11"
role = "opening_lcms"
off_property = false
drop_zm = false
[[road_class]]
source_id = "census.tiger.roads.2025"
field = "MTFCC"
value = "S1100"
class = "Paved"
season = 4095
[[edition]]
id = "wedge-txla-assumed-v1"
gap_mm = 91440
corner_contact = true
counted = ["VerifiedClearcut", "VerifiedSalvage"]
fragmented_bound = 50
min_positional_accuracy_mm = 15000
cable_subgrid_m = 10
[[market_node]]
id = "M1"
haul_cell = [0, 0, 0, 1]
"#
    )
}

/// Synthetic KAT basket CSVs exercising:
/// - Cell (0,0,0,0): GATE-GEO-01 SMZ overlap KAT (SMZ_A=10, SMZ_B=10, SMZ_A|SMZ_B=15 cm²)
/// - Cell (0,0,0,1): Largest-remainder tie cell (two 0.5 cm² fractional parts; tie -> lower idx 0)
///   AND two disjoint same-tuple faces for Stand S2 (FS-01)
/// - Cell (0,0,0,2): Isolated stand S3 with NO DEM coverage (`known_terrain` Unknown,
///   `known_adjacency` Is(&[]))
/// - Terrain, topology, openings (1 pre-horizon + 1 post-horizon dropped), eco, routes.
fn kat_csv_bundle() -> OracleCsvBundle {
    let faces_csv = concat!(
        "tile_y,tile_x,row,col,face_tag,min_y_mm,min_x_mm,signed_area_mm2,vertex_count,stands,parcels,smzs,soils,roads,ext_openings,area_um2\n",
        "0,0,0,0,f_a,0,0,500,4,S1,P1,SMZ_A,,,,500000000\n",
        "0,0,0,0,f_ab,0,100,500,4,S1,P1,SMZ_A|SMZ_B,,,,500000000\n",
        "0,0,0,0,f_b,0,200,500,4,S1,P1,SMZ_B,,,,500000000\n",
        "0,0,0,0,f_s1_rest,100,0,899998500,4,S1,P1,,,,,899998500000000\n",
        "0,0,0,1,f_s2_a,0,0,300000050,4,S2,P1,,,,,300000050000000\n",
        "0,0,0,1,f_s2_b,500,0,300000050,4,S2,P1,,,,,300000050000000\n",
        "0,0,0,1,f_s2_nodata,900,0,299999900,4,,,,,,,299999900000000\n",
        "0,0,0,2,f_s3,0,0,900000000,4,S3,P1,,,,,900000000000000\n",
    )
    .as_bytes()
    .to_vec();

    // DEM present for (0,0,0,0) and (0,0,0,1); ABSENT for S3's cell (0,0,0,2).
    let cell_terrain_csv = concat!(
        "tile_y,tile_x,row,col,elev_dm,slope_permille,aspect_ddeg,subgrid_10m\n",
        "0,0,0,0,850,120,900,true\n",
        "0,0,0,1,860,0,,false\n",
    )
    .as_bytes()
    .to_vec();

    // S1 (f_s1_rest) adjacent to S2 (f_s2_a); S3 is isolated (empty adjacency, Is(&[])).
    let topology_csv = concat!(
        "a_face_tag,b_face_tag,shared_edge_mm,corner_contact,gap_mm,grid_bearing_e4\n",
        "f_s1_rest,f_s2_a,30000,false,0,900000\n",
    )
    .as_bytes()
    .to_vec();

    let ev_hex = "1111111111111111111111111111111111111111111111111111111111111111";
    let openings_csv = format!(
        "scope,target_id,face_tags,date_source,date_value,kind,evidence_hex\n\
         stand,S1,f_s1_rest,lcms_year,2020,LcmsFastLossInferred,{ev_hex}\n\
         stand,S2,f_s2_a,lcms_year,2025,LcmsFastLossInferred,{ev_hex}\n"
    )
    .into_bytes();

    let network_csv = concat!(
        "edge_id,from_node,to_node,length_mm,distance_basis,class,grade_permille,season,one_way,source_id\n",
        "E1,N1,N2,1500000,GeodesicEllipsoid,Paved,20,4095,false,census.tiger.roads.2025\n",
    )
    .as_bytes()
    .to_vec();

    let eco_csv = concat!(
        "stand_id,eco_symbol,area_cm2\n",
        "S1,232Fb,9000000\n",
        "S2,232Fb,6000001\n",
    )
    .as_bytes()
    .to_vec();

    let unit_access_csv = concat!(
        "unit_id,node_id\n",
        "0,N1\n",
        "1,N1\n",
        "2,N1\n",
    )
    .as_bytes()
    .to_vec();

    let market_attach_csv = concat!("market_id,node_id\n", "M1,N2\n").as_bytes().to_vec();

    let node_cells_csv = concat!(
        "node_id,tile_y,tile_x,row,col\n",
        "N1,0,0,0,0\n",
        "N2,0,0,0,1\n",
    )
    .as_bytes()
    .to_vec();

    let unit_shapes_csv = concat!("unit_id,perimeter_mm\n", "0,120000\n", "1,120000\n", "2,120000\n")
        .as_bytes()
        .to_vec();

    let tile_metrics_csv = concat!(
        "tile_y,tile_x,convergence_e4,scale_anisotropy_ppm,convergence_var_ddeg,jacobian_res_permille\n",
        "0,0,0,120,5,1\n",
    )
    .as_bytes()
    .to_vec();

    OracleCsvBundle {
        faces_csv,
        cell_terrain_csv: Some(cell_terrain_csv),
        topology_csv: Some(topology_csv),
        openings_csv: Some(openings_csv),
        network_csv: Some(network_csv),
        eco_csv: Some(eco_csv),
        unit_access_csv: Some(unit_access_csv),
        market_attach_csv: Some(market_attach_csv),
        node_cells_csv: Some(node_cells_csv),
        unit_shapes_csv: Some(unit_shapes_csv),
        tile_metrics_csv: Some(tile_metrics_csv),
        transforms_csv: None,
        features_dropped_upstream: 2,
    }
}

fn mk_convert_ctx(lbsrc_bytes: Vec<u8>, licence: LicenceSet) -> OracleConvertContext {
    OracleConvertContext {
        lbsrc_bytes,
        gdal_version: "GDAL 3.10.0, released 2024/11/01".to_owned(),
        gdal_sha256: sha256(b"synthetic-gdal-binary-for-unit-test"),
        recipe_digest: Digest32::derive("TEST/recipe", b"kat-recipe-v1"),
        capture_input_digest: Digest32::derive("TEST/capture", b"kat-capture-v1"),
        source_cas_roots: BTreeMap::new(),
        registered_crs: None,
        platform: "x86_64-unknown-linux-gnu".to_owned(),
        command: "fforest-ingest landbase compile --sources kat.toml --producer oracle".to_owned(),
        captured_by: Principal::Human {
            person: PersonId::new("lab-operator").unwrap(),
            role: RoleId::new("data-operator").unwrap(),
        },
        reviewed_by: Some(Principal::Human {
            person: PersonId::new("lab-reviewer").unwrap(),
            role: RoleId::new("data-reviewer").unwrap(),
        }),
        captured_at: ForestTime::from_str("2026-01-16T00:00:00.000000Z").unwrap(),
        licence,
        crs_registry_digest: Digest32::derive("FMT-CRS-1/test", b"epsg-test"),
    }
}

fn mk_pins() -> OracleToolPins {
    OracleToolPins {
        gdal: OracleToolPin {
            row: FF_ORA_GDAL_ROW.to_owned(),
            path: PathBuf::from("/usr/bin/ogr2ogr"),
            version: "GDAL 3.10.0, released 2024/11/01".to_owned(),
            sha256: sha256(b"synthetic-gdal-binary-for-unit-test"),
        },
        proj: OracleToolPin {
            row: FF_ORA_PROJ_ROW.to_owned(),
            path: PathBuf::from("/usr/bin/cs2cs"),
            version: "Rel. 9.5.0".to_owned(),
            sha256: sha256(b"synthetic-proj-binary-for-unit-test"),
        },
    }
}

struct FakeProbe {
    gdal_sha: Option<Sha256>,
    gdal_ver: Option<String>,
    proj_sha: Option<Sha256>,
    proj_ver: Option<String>,
}

impl FakeProbe {
    fn matching(pins: &OracleToolPins) -> Self {
        Self {
            gdal_sha: Some(pins.gdal.sha256),
            gdal_ver: Some(pins.gdal.version.clone()),
            proj_sha: Some(pins.proj.sha256),
            proj_ver: Some(pins.proj.version.clone()),
        }
    }
}

impl OracleToolProbe for FakeProbe {
    fn binary_sha256(&self, pin: &OracleToolPin) -> Option<Sha256> {
        match pin.row.as_str() {
            FF_ORA_GDAL_ROW => self.gdal_sha,
            FF_ORA_PROJ_ROW => self.proj_sha,
            _ => None,
        }
    }

    fn version_string(&self, pin: &OracleToolPin) -> Option<String> {
        match pin.row.as_str() {
            FF_ORA_GDAL_ROW => self.gdal_ver.clone(),
            FF_ORA_PROJ_ROW => self.proj_ver.clone(),
            _ => None,
        }
    }
}

struct ScriptedRunner {
    calls: AtomicUsize,
    last_timeout_s: AtomicUsize,
    action: Box<dyn Fn(&Path) -> RecipeOutcome + Send + Sync>,
}

impl OracleRecipeRunner for ScriptedRunner {
    fn run(
        &self,
        _recipe: &RecipeConfig,
        _sources_path: &Path,
        out_dir: &Path,
        timeout_s: u64,
        _subgrid: &[String],
        _base_ops: Option<(&LandbaseId, &Path)>,
    ) -> RecipeOutcome {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.last_timeout_s
            .store(timeout_s as usize, Ordering::SeqCst);
        (self.action)(out_dir)
    }
}

fn write_bundle_to_dir(dir: &Path, b: &OracleCsvBundle) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("faces.csv"), &b.faces_csv).unwrap();
    for (name, opt) in [
        ("cell_terrain.csv", &b.cell_terrain_csv),
        ("topology.csv", &b.topology_csv),
        ("openings.csv", &b.openings_csv),
        ("network.csv", &b.network_csv),
        ("eco.csv", &b.eco_csv),
        ("unit_access.csv", &b.unit_access_csv),
        ("market_attach.csv", &b.market_attach_csv),
        ("node_cells.csv", &b.node_cells_csv),
        ("unit_shapes.csv", &b.unit_shapes_csv),
        ("tile_metrics.csv", &b.tile_metrics_csv),
        ("transforms.csv", &b.transforms_csv),
    ] {
        if let Some(bytes) = opt {
            fs::write(dir.join(name), bytes).unwrap();
        }
    }
}

// ---------------------------------------------------------------------------
// 1. FMT-LBSRC-1 golden & refusals (`B3D-WP-04-15`, `-95`, `-99`, `-104`, `15b-14`, `FINAL-04`)
// ---------------------------------------------------------------------------

#[test]
fn lbsrc_parse_golden_and_refusals() {
    let parsed = parse_lbsrc_toml(GOLDEN_LBSRC.as_bytes()).expect("golden FMT-LBSRC-1 parses");
    assert_eq!(parsed.version, 1);
    assert!(parsed.synthetic);
    assert_eq!(parsed.grid.crs.0, "EPSG:5070");
    assert_eq!(parsed.grid.cell_m, 30);
    assert_eq!(parsed.grid.tile_cells, 1024);
    assert_eq!(parsed.grid.grid_origin_mm, [0, 0]);
    assert_eq!(parsed.tolerances, [100, 10, 100, 5000]);
    assert_eq!(parsed.sources[0].vertical_rmse_mm, Some(1200));
    assert_eq!(parsed.sources[0].positional_accuracy_mm, Some(5000));
    assert_eq!(parsed.road_classes[0].value, "S1100");
    assert_eq!(parsed.road_classes[0].season.0, 4095);
    assert_eq!(parsed.editions[0].id.0, "wedge-txla-assumed-v1");
    assert_eq!(parsed.editions[0].gap_mm, 91_440);
    assert!(parsed.editions[0].corner_contact);
    assert_eq!(parsed.editions[0].fragmented_bound, 50);
    assert_eq!(parsed.seed_domain.as_deref(), Some("MVC0/Analog-SabinePine-01/v1"));

    // Canonical format round-trip is byte-identical.
    let canonical = format_lbsrc_toml(&parsed);
    assert_eq!(canonical, GOLDEN_LBSRC);
    let reparsed = parse_lbsrc_toml(canonical.as_bytes()).expect("canonical reparses");
    assert_eq!(reparsed, parsed);

    // Inline table → 527 (exit 8).
    let inline = format!("{GOLDEN_LBSRC}\nfoo = {{ a = 1 }}\n");
    let err = parse_lbsrc_toml(inline.as_bytes()).unwrap_err();
    assert_eq!(err.code(), REF_527);
    assert_eq!(err.exit().0, 8);

    // Tier "T2" against T1 corpus member → 258.
    let (corpus, root, _) = mk_corpus_for_kat();
    let bad_tier = kat_lbsrc_toml(&root).replacen("tier = \"T1\"", "tier = \"T2\"", 1);
    let parsed_bad_tier = parse_lbsrc_toml(bad_tier.as_bytes()).unwrap();
    let err = parsed_bad_tier
        .validate_against_corpus(&corpus, &root)
        .unwrap_err();
    assert_eq!(err.code(), REF_258);

    // sim_assumed_fvs_sn_eco_unit with synthetic = false → 218.
    let non_synth_eco = GOLDEN_LBSRC
        .replace("synthetic = true", "synthetic = false")
        .replace("seed_domain = \"MVC0/Analog-SabinePine-01/v1\"\n", "");
    assert_eq!(
        parse_lbsrc_toml(non_synth_eco.as_bytes()).unwrap_err().code(),
        REF_218
    );

    // seed_domain with synthetic = false → 218 (B3D-WP-15b-14).
    let non_synth_seed = GOLDEN_LBSRC
        .replace("synthetic = true", "synthetic = false")
        .replace("sim_assumed_fvs_sn_eco_unit = \"232F\"\n", "");
    assert_eq!(
        parse_lbsrc_toml(non_synth_seed.as_bytes()).unwrap_err().code(),
        REF_218
    );

    // Unknown key → 218.
    let unknown_key = format!("unexpected = 7\n{GOLDEN_LBSRC}");
    assert_eq!(
        parse_lbsrc_toml(unknown_key.as_bytes()).unwrap_err().code(),
        REF_218
    );

    // dem vertical_ref.epoch differing from [grid.vertical_ref] → 157 (exit 3).
    let bad_epoch = GOLDEN_LBSRC.replace(
        "vertical_ref.epoch = \"2012B\"",
        "vertical_ref.epoch = \"2018A\"",
    );
    let err = parse_lbsrc_toml(bad_epoch.as_bytes()).unwrap_err();
    assert_eq!(err.code(), REF_157);
    assert_eq!(err.exit().0, 3);

    // MaxOpening key in [[edition]] → 218.
    let max_open = GOLDEN_LBSRC.replace("fragmented_bound = 50", "fragmented_bound = 50\nwindow_y = 4");
    assert_eq!(
        parse_lbsrc_toml(max_open.as_bytes()).unwrap_err().code(),
        REF_218
    );

    // Float vertical_rmse_mm = 1.2 → 218 (must be integer u32 mm, e.g. 1200).
    let float_rmse = GOLDEN_LBSRC.replace("vertical_rmse_mm = 1200", "vertical_rmse_mm = 1.2");
    assert_eq!(
        parse_lbsrc_toml(float_rmse.as_bytes()).unwrap_err().code(),
        REF_218
    );
}

// ---------------------------------------------------------------------------
// 2. Integer µm² area conversion, conservation, and float refusal
// ---------------------------------------------------------------------------

#[test]
fn convert_exact_areas_from_quantized_rings() {
    let cell = CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col: 1,
    };
    // Exact 0.5 cm² fractional tie between idx 0 and idx 1: extra 1 cm² goes to idx 0.
    let cm2s = allocate_cell_areas_um2(
        cell,
        9_000_000,
        &[300_000_050_000_000, 300_000_050_000_000, 299_999_900_000_000],
        "oracle_gdal_3_10_0",
    )
    .expect("exact cell conserves");
    assert_eq!(cm2s, vec![3_000_001, 3_000_000, 2_999_999]);
    assert_eq!(cm2s.iter().map(|&v| u64::from(v)).sum::<u64>(), 9_000_000);

    // Float string in faces.csv area_um2 must refuse (no float reads!).
    let (corpus, root, _) = mk_corpus_for_kat();
    let lbsrc_raw = kat_lbsrc_toml(&root);
    let lbsrc = parse_lbsrc_toml(lbsrc_raw.as_bytes()).unwrap();
    let mut bundle = kat_csv_bundle();
    let txt = String::from_utf8(bundle.faces_csv).unwrap();
    bundle.faces_csv = txt.replace("500000000\n", "500000000.0\n").into_bytes();
    let ctx = mk_convert_ctx(lbsrc_raw.into_bytes(), corpus.licences.clone());
    let err = convert_oracle_csvs(&lbsrc, &corpus, &root, &bundle, &ctx).unwrap_err();
    assert_eq!(err.code(), REF_218);
}

#[test]
fn convert_nonconserving_cell_refused() {
    let (corpus, root, _) = mk_corpus_for_kat();
    let lbsrc_raw = kat_lbsrc_toml(&root);
    let lbsrc = parse_lbsrc_toml(lbsrc_raw.as_bytes()).unwrap();
    let mut bundle = kat_csv_bundle();
    // Plant a 1 cm² (100_000_000 µm²) sliver gap in cell (0,0,0,2).
    let txt = String::from_utf8(bundle.faces_csv).unwrap();
    bundle.faces_csv = txt
        .replace("900000000000000", "899999900000000")
        .into_bytes();
    let ctx = mk_convert_ctx(lbsrc_raw.into_bytes(), corpus.licences.clone());
    let err = convert_oracle_csvs(&lbsrc, &corpus, &root, &bundle, &ctx).unwrap_err();
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit().0, 8);
    assert!(err.what().contains("tile (0, 0)"), "what={}", err.what());
    assert!(
        err.fix_hint().contains("oracle_"),
        "fix_hint={}",
        err.fix_hint()
    );
}

// ---------------------------------------------------------------------------
// 3. Recipe refusal.json (131/132/157), lidar ban, corpus admission, 553, 526
// ---------------------------------------------------------------------------

#[test]
fn convert_invalid_ring_refused() {
    let dir = temp_dir("ref131");
    fs::write(
        dir.join("refusal.json"),
        r#"{"code":131,"what":"self-intersecting ring","where":"stand_poly_4"}"#,
    )
    .unwrap();
    let recipe = RecipeConfig {
        stages: vec!["validate".into()],
        argv: vec!["sh".into(), "recipe.sh".into()],
        timeout_s: DEFAULT_RECIPE_TIMEOUT_S,
        runs: Vec::new(),
        outputs: Vec::new(),
    };
    let failure = validate_recipe_outcome(
        &recipe,
        &RecipeOutcome::Exited {
            status: 3,
            stderr: b"geos invalid".to_vec(),
            out_dir: dir.clone(),
        },
    )
    .unwrap_err();
    assert_eq!(failure.refusal.code(), REF_131);
    assert_eq!(failure.refusal.exit().0, 3);
    assert!(!dir.join("staging").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn convert_unregistered_crs_refused() {
    // Via refusal.json 132
    let dir = temp_dir("ref132");
    fs::write(
        dir.join("refusal.json"),
        r#"{"code":132,"what":"NAD27 not registered","where":"EPSG:4267"}"#,
    )
    .unwrap();
    let recipe = RecipeConfig {
        stages: vec!["project".into()],
        argv: vec!["sh".into(), "recipe.sh".into()],
        timeout_s: DEFAULT_RECIPE_TIMEOUT_S,
        runs: Vec::new(),
        outputs: Vec::new(),
    };
    let failure = validate_recipe_outcome(
        &recipe,
        &RecipeOutcome::Exited {
            status: 3,
            stderr: b"nad27".to_vec(),
            out_dir: dir.clone(),
        },
    )
    .unwrap_err();
    assert_eq!(failure.refusal.code(), REF_132);
    assert_eq!(failure.refusal.exit().0, 3);
    let _ = fs::remove_dir_all(&dir);

    // Direct CRS registry check: NAD27, PROJ strings, unknown EPSG all refuse 132 (exit 3).
    for bad in ["EPSG:4267", "+proj=aea +datum=NAD83", "EPSG:999999"] {
        let err = validate_crs_code(&CrsCode(bad.to_owned()), &["EPSG:5070", "EPSG:3005"])
            .unwrap_err();
        assert_eq!(err.code(), REF_132);
        assert_eq!(err.exit().0, 3);
    }
}

#[test]
fn convert_vertical_mismatch_refused() {
    let dir = temp_dir("ref157");
    fs::write(
        dir.join("refusal.json"),
        r#"{"code":157,"what":"CGVD28 mismatch","where":"dem_tile_0"}"#,
    )
    .unwrap();
    let recipe = RecipeConfig {
        stages: vec!["terrain".into()],
        argv: vec!["sh".into(), "recipe.sh".into()],
        timeout_s: DEFAULT_RECIPE_TIMEOUT_S,
        runs: Vec::new(),
        outputs: Vec::new(),
    };
    let failure = validate_recipe_outcome(
        &recipe,
        &RecipeOutcome::Exited {
            status: 3,
            stderr: b"vertical mismatch".to_vec(),
            out_dir: dir.clone(),
        },
    )
    .unwrap_err();
    assert_eq!(failure.refusal.code(), REF_157);
    assert_eq!(failure.refusal.exit().0, 3);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn convert_lidar_input_refused() {
    let (mut corpus, _, _) = mk_corpus_for_kat();
    corpus.sources.push(mk_source_record(
        "usgs.3dep.lidar.copc.2026",
        "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
        "2026-09-30",
        LicenceTier::T1PublicDomain,
    ));
    let corpus_bytes = p8_encode(&corpus).unwrap();
    let root = fforest_core::cas::root(&corpus_bytes).unwrap();
    let lbsrc_raw = kat_lbsrc_toml(&root).replace(
        "source_id = \"usgs.3dep.30m.2026\"\nsha256 = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"",
        "source_id = \"usgs.3dep.lidar.copc.2026\"\nsha256 = \"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\"",
    );
    let lbsrc = parse_lbsrc_toml(lbsrc_raw.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(lbsrc_raw.into_bytes(), corpus.licences.clone());
    let err = convert_oracle_csvs(&lbsrc, &corpus, &root, &kat_csv_bundle(), &ctx).unwrap_err();
    assert_eq!(err.code(), REF_218);
}

#[test]
fn convert_inputs_are_admitted_only() {
    let (corpus, root, _) = mk_corpus_for_kat();
    let base_toml = kat_lbsrc_toml(&root);
    let bundle = kat_csv_bundle();

    // 1. Source absent from corpus
    let absent = base_toml.replace("usfs.lcms.2025", "unadmitted.vendor.2025");
    let lb_abs = parse_lbsrc_toml(absent.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(absent.into_bytes(), corpus.licences.clone());
    assert_eq!(
        convert_oracle_csvs(&lb_abs, &corpus, &root, &bundle, &ctx)
            .unwrap_err()
            .code(),
        REF_258
    );

    // 2. Wrong sha256
    let bad_sha = base_toml.replace(
        "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
        "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    );
    let lb_sha = parse_lbsrc_toml(bad_sha.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(bad_sha.into_bytes(), corpus.licences.clone());
    assert_eq!(
        convert_oracle_csvs(&lb_sha, &corpus, &root, &bundle, &ctx)
            .unwrap_err()
            .code(),
        REF_258
    );

    // 3. Wrong vintage
    let bad_vint = base_toml.replace("vintage_year = 2025\nvintage_edition = \"11\"", "vintage_year = 2024\nvintage_edition = \"11\"");
    let lb_vint = parse_lbsrc_toml(bad_vint.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(bad_vint.into_bytes(), corpus.licences.clone());
    assert_eq!(
        convert_oracle_csvs(&lb_vint, &corpus, &root, &bundle, &ctx)
            .unwrap_err()
            .code(),
        REF_258
    );
}

#[test]
fn recipe_failure_refused_553() {
    let recipe_toml = br#"
stages = ["parse", "overlay"]
argv = ["sh", "recipe.sh"]
timeout_s = 14400

[[run]]
sources = "kat/sources.toml"
timeout_s = 60

[[output]]
file = "faces.csv"
rows = 8
"#;
    let recipe = parse_recipe_toml(recipe_toml).expect("parse recipe.toml");
    assert_eq!(recipe.effective_timeout_s("kat/sources.toml"), 60);
    assert_eq!(
        recipe.effective_timeout_s("wedge/sources.toml"),
        DEFAULT_RECIPE_TIMEOUT_S
    );

    // 1. Non-zero exit without refusal.json → 553, exit 5, retryable=true, stderr SHA-256
    let dir1 = temp_dir("ref553_nz");
    let stderr_bytes = b"segfault in ogr2ogr".to_vec();
    let exp_sha = sha256(&stderr_bytes);
    let f1 = validate_recipe_outcome(
        &recipe,
        &RecipeOutcome::Exited {
            status: 139,
            stderr: stderr_bytes,
            out_dir: dir1.clone(),
        },
    )
    .unwrap_err();
    assert_eq!(f1.refusal.code(), REF_553);
    assert_eq!(f1.refusal.exit().0, 5);
    assert!(f1.refusal.retryable());
    assert_eq!(f1.stderr_sha256, exp_sha);
    assert!(f1.refusal.where_().as_str().contains(&exp_sha.to_string()));
    let _ = fs::remove_dir_all(&dir1);

    // 2. Timeout → 553, exit 5, retryable=true
    let f2 = validate_recipe_outcome(
        &recipe,
        &RecipeOutcome::TimedOut {
            timeout_s: 60,
            stderr: b"timed out".to_vec(),
        },
    )
    .unwrap_err();
    assert_eq!(f2.refusal.code(), REF_553);
    assert_eq!(f2.refusal.exit().0, 5);
    assert!(f2.refusal.retryable());
    assert_eq!(f2.stderr_sha256, sha256(b"timed out"));

    // 3. Short CSV row count (declared 8, written 1) → 553, exit 5, retryable=true
    let dir3 = temp_dir("ref553_short");
    fs::write(
        dir3.join("faces.csv"),
        "tile_y,tile_x,row,col,face_tag,min_y_mm,min_x_mm,signed_area_mm2,vertex_count,stands,parcels,smzs,soils,roads,ext_openings,area_um2\n\
         0,0,0,0,f_only,0,0,100,4,S1,P1,,,,,900000000000000\n",
    )
    .unwrap();
    let f3 = validate_recipe_outcome(
        &recipe,
        &RecipeOutcome::Exited {
            status: 0,
            stderr: b"truncated".to_vec(),
            out_dir: dir3.clone(),
        },
    )
    .unwrap_err();
    assert_eq!(f3.refusal.code(), REF_553);
    assert_eq!(f3.refusal.exit().0, 5);
    assert!(f3.refusal.retryable());
    assert_eq!(f3.stderr_sha256, sha256(b"truncated"));
    let _ = fs::remove_dir_all(&dir3);
}

#[test]
fn tool_pin_mismatch_refused_526() {
    let pins = mk_pins();
    let (corpus, root, _) = mk_corpus_for_kat();
    let lbsrc_raw = kat_lbsrc_toml(&root);
    let lbsrc = parse_lbsrc_toml(lbsrc_raw.as_bytes()).unwrap();
    let recipe = RecipeConfig {
        stages: vec!["parse".into()],
        argv: vec!["sh".into(), "recipe.sh".into()],
        timeout_s: 60,
        runs: Vec::new(),
        outputs: Vec::new(),
    };
    let work = temp_dir("pin526_work");
    let stage = temp_dir("pin526_stage");

    // Wrong SHA-256 on GDAL → 526 exit 6 BEFORE runner is ever called.
    let mut bad_sha_probe = FakeProbe::matching(&pins);
    bad_sha_probe.gdal_sha = Some(sha256(b"tampered-gdal"));
    let runner = ScriptedRunner {
        calls: AtomicUsize::new(0),
        last_timeout_s: AtomicUsize::new(0),
        action: Box::new(|d| RecipeOutcome::Exited {
            status: 0,
            stderr: Vec::new(),
            out_dir: d.to_path_buf(),
        }),
    };
    let ctx = mk_convert_ctx(lbsrc_raw.clone().into_bytes(), corpus.licences.clone());
    let fail = run_oracle_pipeline(
        &pins,
        &bad_sha_probe,
        &recipe,
        &runner,
        Path::new("kat.toml"),
        "kat.toml",
        &lbsrc,
        &corpus,
        &root,
        &work,
        &stage,
        &[],
        None,
        &ctx,
    )
    .unwrap_err();
    assert_eq!(fail.refusal.code(), REF_526);
    assert_eq!(fail.refusal.exit().0, 6);
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0, "subprocess must not run on 526");

    // Wrong version on PROJ → 526 exit 6.
    let mut bad_ver_probe = FakeProbe::matching(&pins);
    bad_ver_probe.proj_ver = Some("Rel. 9.4.0".to_owned());
    let err = verify_oracle_tool_pins(&pins, &bad_ver_probe).unwrap_err();
    assert_eq!(err.code(), REF_526);
    assert_eq!(err.exit().0, 6);

    // tools.toml parser rejects PDAL row (MVC-0 has no PDAL).
    let pdal_toml = format!(
        "[[tool]]\nrow = \"FF-ORA-GDAL\"\npath = \"/usr/bin/ogr2ogr\"\nversion = \"3.10.0\"\nsha256 = \"{}\"\n\
         [[tool]]\nrow = \"FF-ORA-PROJ\"\npath = \"/usr/bin/cs2cs\"\nversion = \"9.5.0\"\nsha256 = \"{}\"\n\
         [[tool]]\nrow = \"FF-ORA-PDAL\"\npath = \"/usr/bin/pdal\"\nversion = \"2.8.0\"\nsha256 = \"{}\"\n",
        pins.gdal.sha256, pins.proj.sha256, pins.gdal.sha256
    );
    assert_eq!(parse_tools_toml(pdal_toml.as_bytes()).unwrap_err().code(), REF_218);

    let _ = fs::remove_dir_all(&work);
    let _ = fs::remove_dir_all(&stage);
}

// ---------------------------------------------------------------------------
// 4. Full oracle-lane artifact verification, run receipt, atomic staging, CLI leaf
// ---------------------------------------------------------------------------

#[test]
fn run_receipt_complete() {
    let (corpus, root, _) = mk_corpus_for_kat();
    let lbsrc_raw = kat_lbsrc_toml(&root);
    let lbsrc = parse_lbsrc_toml(lbsrc_raw.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(lbsrc_raw.into_bytes(), corpus.licences.clone());
    let conv = convert_oracle_csvs(&lbsrc, &corpus, &root, &kat_csv_bundle(), &ctx).unwrap();

    let rec = &conv.run_receipt;
    assert_eq!(
        rec.oracle,
        OracleId::Tool {
            row: FF_ORA_GDAL_ROW.to_owned()
        }
    );
    assert!(rec.has_valid_tool_sha_shape());
    assert_eq!(rec.tool_sha256, Some(ctx.gdal_sha256));
    assert_eq!(rec.version, ctx.gdal_version);
    assert_eq!(rec.platform, ctx.platform);
    assert_eq!(rec.outputs, conv.sealed.id.0);
    assert_eq!(rec.command, ctx.command);
    assert_eq!(rec.captured_by, ctx.captured_by);
    assert_eq!(rec.reviewed_by, ctx.reviewed_by);
    assert_eq!(rec.captured_at, ctx.captured_at);
    assert_eq!(rec.bead, BeadId::new("BD-130").unwrap());
    let reparsed = OracleCaptureRecord::from_p8(&conv.run_receipt_p8).unwrap();
    assert_eq!(&reparsed, rec);
}

#[test]
fn staging_atomic() {
    let (corpus, root, _) = mk_corpus_for_kat();
    let lbsrc_raw = kat_lbsrc_toml(&root);
    let lbsrc = parse_lbsrc_toml(lbsrc_raw.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(lbsrc_raw.into_bytes(), corpus.licences.clone());
    let conv = convert_oracle_csvs(&lbsrc, &corpus, &root, &kat_csv_bundle(), &ctx).unwrap();
    let root_dir = temp_dir("stage_atomic");

    // Injected fault before rename → 553 and ZERO final staging dir or temp dir left behind.
    let err = stage_oracle_artifact(&root_dir, &conv, StageFault::BeforeRename).unwrap_err();
    assert_eq!(err.code(), REF_553);
    let fmt_dir = root_dir.join("staging").join("FMT-LB-1");
    let final_dir = fmt_dir.join(conv.sealed.id.0.to_string());
    assert!(!final_dir.exists(), "interrupted stage must leave no final entry");
    if fmt_dir.exists() {
        assert_eq!(fs::read_dir(&fmt_dir).unwrap().count(), 0, "no temp dir left");
    }

    // Normal atomic stage succeeds, writes artifact + manifest + receipts + oracle_capture,
    // and is idempotent.
    let staged = stage_oracle_artifact(&root_dir, &conv, StageFault::None).unwrap();
    assert_eq!(staged, final_dir);
    assert!(staged.join("artifact.lb1").exists());
    assert!(staged.join("manifest.json").exists());
    assert!(staged.join("receipts.json").exists());
    assert!(staged.join("table_roots.json").exists());
    assert!(staged.join("oracle_capture.json").exists());
    assert!(!root_dir.join("exchange").exists(), "never promotes to exchange/");
    let staged_again = stage_oracle_artifact(&root_dir, &conv, StageFault::None).unwrap();
    assert_eq!(staged_again, staged);

    let _ = fs::remove_dir_all(&root_dir);
}

fn stage_fixture() -> fforest_ingest::compile::oracle::OracleConverted {
    let (corpus, root, _) = mk_corpus_for_kat();
    let raw = kat_lbsrc_toml(&root);
    let lbsrc = parse_lbsrc_toml(raw.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(raw.into_bytes(), corpus.licences.clone());
    convert_oracle_csvs(&lbsrc, &corpus, &root, &kat_csv_bundle(), &ctx).unwrap()
}

#[test]
fn sealed_oracle_routes_bind_every_input_and_every_output() {
    let (corpus, root, _) = mk_corpus_for_kat();
    let raw = kat_lbsrc_toml(&root);
    let lbsrc = parse_lbsrc_toml(raw.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(raw.into_bytes(), corpus.licences.clone());
    let mut bundle = kat_csv_bundle();
    let network = String::from_utf8(bundle.network_csv.take().unwrap()).unwrap();
    bundle.network_csv = Some(network.replace(",4095,false,", ",63,false,").into_bytes());
    let conv = convert_oracle_csvs(&lbsrc, &corpus, &root, &bundle, &ctx).unwrap();
    let lb = lb_load(&conv.sealed.bytes, &conv.sealed.id).unwrap();
    let market = &lbsrc.market_nodes[0];
    let cells = [(market.id.clone(), market.haul_cell)];
    let off = [fforest_core::ids::EdgeId::new("E1").unwrap()];
    let replay = lb.replay_oracle_routes(&[], &off, &cells).unwrap();
    assert_eq!(replay.claims().len(), 3);
    assert_eq!(replay.gaps().len(), 3);
    for unit in 0..3 {
        for month in 1..=12 {
            let row = replay
                .route(UnitId(unit), &market.id, month)
                .unwrap()
                .unwrap();
            assert_eq!(
                lb.route(UnitId(unit), market.id.clone(), month),
                Known::Is(row.clone())
            );
            match row {
                fforest_landbase::RouteRead::Claim(claim) => {
                    assert!(month <= 6);
                    let proof = replay.provenance(claim.provenance).unwrap();
                    assert_eq!(proof.off_property_mm, 1_500_000);
                    assert!(matches!(proof.evidence, EvidenceClass::Transferred { .. }));
                }
                fforest_landbase::RouteRead::Gap(gap) => {
                    assert!(month > 6);
                    assert_eq!(gap.reason, fforest_landbase::RouteGapReason::Closed);
                }
            }
        }
    }

    // The same forward path remains possible on a one-way edge. Its input
    // identity must still change, even though its distance stays the same.
    let mut moved = cells.clone();
    moved[0].1.col += 1;
    for refused in [
        lb.replay_oracle_routes(&off, &off, &cells),
        lb.replay_oracle_routes(&[], &[], &cells),
        lb.replay_oracle_routes(&[], &off, &moved),
    ] {
        assert_eq!(refused.unwrap_err().code(), REF_218);
    }
    // Re-seal to exercise valid containers carrying contradictory table rows.
    let edits: [fn(&mut fforest_landbase::Tables); 6] = [
        |tables| tables.routes[2].distance.mantissa += 1,
        |tables| tables.route_gaps[2].reason = fforest_landbase::RouteGapReason::NoPath,
        |tables| tables.route_provenance[0].provenance.off_property_mm -= 1,
        |tables| tables.route_provenance[0].provenance.evidence = EvidenceClass::Derived,
        |tables| tables.routes.clear(),
        |tables| tables.receipts.retain(|row| row.stage != 2),
    ];
    for edit in edits {
        let mut other = conv.artifact.clone();
        edit(&mut other.tables);
        let sealed = lb_encode(&other).unwrap();
        let loaded = lb_load(&sealed.bytes, &sealed.id).unwrap();
        assert_eq!(
            loaded
                .replay_oracle_routes(&[], &off, &cells)
                .unwrap_err()
                .code(),
            REF_218
        );
    }
}

#[test]
fn staging_rechecks_every_file_without_replacing_evidence() {
    let root = temp_dir("retry");
    let conv = stage_fixture();
    let retry = || stage_oracle_artifact(&root, &conv, StageFault::None);
    let dir = retry().unwrap();
    for name in [
        "manifest.json",
        "table_roots.json",
        "receipts.json",
        "oracle_capture.json",
        "artifact.lb1",
    ] {
        let path = dir.join(name);
        let saved = dir.join("saved");
        fs::rename(&path, &saved).unwrap();
        assert_eq!(retry().unwrap_err().code(), REF_553, "{name}");
        assert!(!path.exists());
        let mut bytes = fs::read(&saved).unwrap();
        bytes.push(b' ');
        fs::write(&path, &bytes).unwrap();
        assert_eq!(retry().unwrap_err().code(), REF_218, "{name}");
        assert_eq!(fs::read(&path).unwrap(), bytes);
        fs::write(&path, fs::read(&saved).unwrap()).unwrap();
        fs::remove_file(&saved).unwrap();
    }
    // Valid, canonical captures that describe different data or provenance.
    let path = dir.join("oracle_capture.json");
    let edits: [fn(&mut OracleCaptureRecord); 7] = [
        |r| r.outputs = Digest32([42; 32]),
        |r| r.inputs = Digest32([43; 32]),
        |r| r.tool_sha256 = Some(sha256(b"other binary")),
        |r| r.version.push_str("-other"),
        |r| r.bead = BeadId::new("BD-131").unwrap(),
        |r| {
            r.oracle = OracleId::Tool {
                row: FF_ORA_PROJ_ROW.into(),
            }
        },
        |r| r.licence.tiers.clear(),
    ];
    for change in edits {
        let mut other = conv.run_receipt.clone();
        change(&mut other);
        let bytes = other.to_p8().unwrap();
        assert_eq!(OracleCaptureRecord::from_p8(&bytes).unwrap(), other);
        fs::write(&path, &bytes).unwrap();
        assert_eq!(retry().unwrap_err().code(), REF_218);
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    fs::write(&path, &conv.run_receipt_p8).unwrap();
    assert_eq!(retry().unwrap(), dir);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn staging_refuses_inconsistent_conversion_before_publish() {
    let root = temp_dir("conversion");
    let conv = stage_fixture();
    let mut wrong = conv.clone();
    wrong.artifact.manifest.grid_origin_mm[0] += 1;
    let mut swapped = conv.clone();
    swapped.artifact.tables.receipts.swap(0, 1);
    let mut capture = conv.clone();
    capture.run_receipt.inputs = Digest32([1; 32]);
    capture.run_receipt_p8 = capture.run_receipt.to_p8().unwrap();
    let mut raw = conv.clone();
    raw.run_receipt_p8.push(b' ');
    let mut broken = conv.clone();
    broken.sealed.bytes.push(0);
    for altered in [wrong, swapped, capture, raw, broken] {
        assert!(stage_oracle_artifact(&root, &altered, StageFault::None).is_err());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn staging_leaves_another_attempt_untouched() {
    let root = temp_dir("concurrent");
    let conv = stage_fixture();
    let parent = root.join("staging/FMT-LB-1");
    let dir = parent.join(conv.sealed.id.0.to_string());
    let other = parent.join(format!(".tmp-{}-{}", std::process::id(), conv.sealed.id.0));
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("keep"), b"busy").unwrap();
    let busy = parent.join(format!(".tmp-oracle-{}-0", std::process::id()));
    fs::create_dir(&busy).unwrap();
    fs::write(busy.join("keep"), b"busy").unwrap();
    assert_eq!(
        stage_oracle_artifact(&root, &conv, StageFault::None).unwrap(),
        dir
    );
    assert_eq!(fs::read(busy.join("keep")).unwrap(), b"busy");
    assert_eq!(fs::read(other.join("keep")).unwrap(), b"busy");
    assert_eq!(fs::read_dir(&parent).unwrap().count(), 3);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 5);
    assert_eq!(
        stage_oracle_artifact(&root, &conv, StageFault::None).unwrap(),
        dir
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn staging_cli_keeps_first_capture_and_refuses_partial_retry() {
    let root = temp_dir("dispatch");
    let (_, corpus_root, corpus_bytes) = mk_corpus_for_kat();
    let write_inputs = |path: &Path| {
        fs::write(path.join("manifest.json"), &corpus_bytes).unwrap();
        fs::write(path.join("sources.toml"), kat_lbsrc_toml(&corpus_root)).unwrap();
        write_bundle_to_dir(&path.join("input csv"), &kat_csv_bundle());
    };
    write_inputs(&root);
    // e2e/oracle_haul.py runs the real binaries on these exact same inputs.
    if let Some(path) = std::env::var_os("FFOREST_ORACLE_FIXTURE_DIR") {
        fs::create_dir(&path).unwrap();
        write_inputs(Path::new(&path));
    }
    let pins = mk_pins();
    let run = |operator: &str, pin: Sha256| {
        let args = [
            "--staging",
            root.to_str().unwrap(),
            "landbase",
            "compile",
            "--producer",
            "oracle",
            "--sources",
            root.join("sources.toml").to_str().unwrap(),
            "--corpus-manifest",
            root.join("manifest.json").to_str().unwrap(),
            "--csv-dir",
            root.join("input csv").to_str().unwrap(),
            "--oracle-version",
            &pins.gdal.version,
            "--oracle-sha256",
            &pin.to_string(),
            "--captured-by",
            operator,
        ]
        .map(str::to_owned);
        let mut out = Vec::new();
        let status = main_with(&args, &registered_leaves(), &mut out);
        let bytes = out.strip_suffix(b"\n").unwrap();
        let result: IngestLeafResult = decode(bytes).unwrap();
        assert_eq!(p8_encode(&result).unwrap(), bytes);
        assert_eq!(result.leaf, "landbase compile");
        assert_eq!(status, result.refusal.as_ref().map_or(0, |r| r.exit().0));
        result
    };
    let first = run("first", pins.gdal.sha256);
    assert_eq!(first.refusal, None);
    assert_eq!(first.staged.len(), 1);
    let dir = root
        .join("staging/FMT-LB-1")
        .join(first.staged[0].1.to_string());
    let original = fs::read(dir.join("oracle_capture.json")).unwrap();
    let receipt = OracleCaptureRecord::from_p8(&original).unwrap();
    assert!(receipt.command.ends_with("--captured-by first"));
    let second = run("second", pins.gdal.sha256);
    assert_eq!(second.staged, first.staged);
    assert_eq!(second.refusal, None);
    let mismatch = run("third", sha256(b"another build"));
    assert!(mismatch.staged.is_empty());
    assert_eq!(mismatch.refusal.unwrap().code(), REF_218);
    fs::rename(dir.join("receipts.json"), root.join("saved.json")).unwrap();
    let incomplete = run("second", pins.gdal.sha256);
    assert!(incomplete.staged.is_empty());
    assert_eq!(incomplete.refusal.unwrap().code(), REF_553);
    assert!(!dir.join("receipts.json").exists());
    assert_eq!(fs::read(dir.join("oracle_capture.json")).unwrap(), original);
    assert!(!root.join("exchange").exists());
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn process_recipe_uses_caller_paths_and_preserves_large_binary_stderr() {
    // Keep the test process in its original cwd, including when other
    // tests run in parallel. Only the child changes directory.
    let root = PathBuf::from(format!("target/oracle paths {}", std::process::id()));
    fs::create_dir_all("target").unwrap();
    fs::create_dir(&root).unwrap();
    let recipe_dir = root.join("recipe directory");
    let out = root.join("working output");
    fs::create_dir(&recipe_dir).unwrap();
    fs::create_dir(&out).unwrap();
    let sources = root.join("input file");
    let ops = root.join("operation file");
    fs::write(&sources, b"stand").unwrap();
    fs::write(&ops, b"changes").unwrap();
    let bytes = [0, 255, 10, 13].repeat(512 * 1024);
    fs::write(recipe_dir.join("diagnostics"), &bytes).unwrap();
    let script = recipe_dir.join("recipe.sh");
    fs::write(
        &script,
        r#"set -eu
test "$1" = --sources && test "$3" = --out || exit 20
test "$5" = --terrain-subgrid && test "$6" = smz,cable || exit 21
test "$7" = --base && test "$9" = --ops || exit 22
cat "$2" "${10}" > "$4/received"
printf '%s' "$8" >> "$4/received"
cat diagnostics >&2
exit 17
"#,
    )
    .unwrap();
    let runner = ProcessRecipeRunner { recipe_dir };
    let config =
        parse_recipe_toml(b"stages = [\"convert\"]\nargv = [\"sh\", \"recipe.sh\"]\n").unwrap();
    let id = LandbaseId(Digest32([42; 32]));
    let run = |seconds| {
        runner.run(
            &config,
            &sources,
            &out,
            seconds,
            &["smz".into(), "cable".into()],
            Some((&id, &ops)),
        )
    };
    let result = run(5);
    assert!(matches!(result, RecipeOutcome::Exited { status: 17, .. }));
    assert_eq!(
        fs::read_to_string(out.join("received")).unwrap(),
        format!("standchanges{}", id.0)
    );
    let failure = validate_recipe_outcome(&config, &result).unwrap_err();
    assert_eq!(failure.refusal.code(), REF_553);
    assert_eq!(failure.stderr_sha256, sha256(&bytes));
    fs::write(&script, "printf 'deadline' >&2\nexec sleep 30\n").unwrap();
    let timed = run(1);
    assert!(matches!(
        timed,
        RecipeOutcome::TimedOut { timeout_s: 1, .. }
    ));
    assert_eq!(
        validate_recipe_outcome(&config, &timed)
            .unwrap_err()
            .stderr_sha256,
        sha256(b"deadline")
    );
    assert_eq!(fs::read_dir(&out).unwrap().count(), 1);
    fs::remove_dir_all(root).unwrap();
}

fn recipe_fixture(root_dir: &Path, pins: &OracleToolPins) -> PathBuf {
    let recipe_dir = root_dir.join("recipe");
    fs::create_dir_all(&recipe_dir).unwrap();
    fs::write(
        recipe_dir.join("tools.toml"),
        format!(
            "[[tool]]\nrow = \"FF-ORA-GDAL\"\npath = \"/usr/bin/ogr2ogr\"\nversion = \"{}\"\nsha256 = \"{}\"\n\
             [[tool]]\nrow = \"FF-ORA-PROJ\"\npath = \"/usr/bin/cs2cs\"\nversion = \"{}\"\nsha256 = \"{}\"\n",
            pins.gdal.version, pins.gdal.sha256, pins.proj.version, pins.proj.sha256
        ),
    )
    .unwrap();
    fs::write(
        recipe_dir.join("recipe.toml"),
        "stages = [\"parse\", \"overlay\"]\nargv = [\"sh\", \"recipe.sh\"]\ntimeout_s = 60\n[[output]]\nfile = \"faces.csv\"\nrows = 8\n",
    )
    .unwrap();
    recipe_dir
}

#[cfg(unix)]
#[test]
fn landbase_amendment_checks_base_and_forwards_verified_ops() {
    use fforest_core::refusal::{REF_119, REF_135, REF_267};
    let root = temp_dir("amendment");
    let (_, corpus_root, corpus_bytes) = mk_corpus_for_kat();
    fs::write(root.join("manifest.json"), corpus_bytes).unwrap();
    fs::write(root.join("sources.toml"), kat_lbsrc_toml(&corpus_root)).unwrap();
    write_bundle_to_dir(&root.join("csvs"), &kat_csv_bundle());
    let conv = stage_fixture();
    let base = conv.sealed.id.0.to_string();
    fs::write(root.join("expected-base"), &base).unwrap();
    let ops = root.join("ops request.toml");
    let pins = mk_pins();
    let recipe = recipe_fixture(&root, &pins);
    fs::write(
        recipe.join("recipe.sh"),
        r#"set -eu
echo invoked >> ../runs
test "$5" = --base && test "$6" = "$(cat ../expected-base)"
test "$7" = --ops && test "$(basename "$8")" = request-ops.toml
cmp "$8" "../ops request.toml"
cp ../csvs/*.csv "$4/"
"#,
    )
    .unwrap();
    let runner = ProcessRecipeRunner {
        recipe_dir: recipe.clone(),
    };
    let probe = FakeProbe::matching(&pins);
    let run = |hint: &str| {
        let args = [
            "--sources",
            root.join("sources.toml").to_str().unwrap(),
            "--corpus-manifest",
            root.join("manifest.json").to_str().unwrap(),
            "--producer",
            "oracle",
            "--recipe",
            recipe.to_str().unwrap(),
            "--base",
            &base,
            "--base-producer",
            hint,
            "--ops",
            ops.to_str().unwrap(),
        ]
        .map(str::to_owned);
        landbase_compile_with(&args, &root, &probe, &runner)
    };
    let tile = |id: &str, x: u32| {
        format!("base = \"{id}\"\n[[op]]\nkind = \"add_terrain_tile\"\ntile = [0, {x}]\n")
    };
    assert_eq!(run("fforest-geo").unwrap_err().code(), REF_110);
    assert_eq!(run("oracle").unwrap_err().code(), REF_267);
    stage_oracle_artifact(&root, &conv, StageFault::None).unwrap();
    assert_eq!(run("oracle").unwrap_err().code(), REF_267);
    for (text, expected) in [
        (tile(&"0".repeat(64), 0), REF_135),
        ("[[".into(), REF_527),
        (format!("base = \"{base}\"\n"), REF_110),
        (
            format!(
                "base = \"{base}\"\n[[op]]\nkind = \"merge_stands\"\nstands = [\"S1\", \"S2\"]\n"
            ),
            REF_110,
        ),
    ] {
        fs::write(&ops, text).unwrap();
        assert_eq!(run("oracle").unwrap_err().code(), expected);
    }
    fs::write(&ops, tile(&base, 0)).unwrap();
    // Incomplete promotion takes precedence over a perfectly readable staged copy.
    let promoted = root.join("exchange/FMT-LB-1").join(&base);
    fs::create_dir_all(&promoted).unwrap();
    let artifact = promoted.join("artifact.lb1");
    assert_eq!(run("oracle").unwrap_err().code(), REF_267);
    fs::write(&artifact, b"truncated").unwrap();
    assert_eq!(run("oracle").unwrap_err().code(), REF_130);
    fs::write(&artifact, &conv.sealed.bytes).unwrap();
    let tools = recipe.join("tools.toml");
    let original = fs::read_to_string(&tools).unwrap();
    fs::write(
        &tools,
        original.replace(&pins.gdal.version, "different-version"),
    )
    .unwrap();
    assert_eq!(run("oracle").unwrap_err().code(), REF_119);
    fs::write(&tools, original).unwrap();
    assert!(!root.join("runs").exists());
    assert_eq!(
        fs::read_dir(root.join("staging/FMT-LB-1")).unwrap().count(),
        1
    );

    let first = run("oracle").unwrap();
    fs::write(&ops, format!("{}# same typed request\n", tile(&base, 0))).unwrap();
    assert_eq!(first, run("oracle").unwrap());
    fs::write(&ops, tile(&base, 1)).unwrap();
    let second = run("oracle").unwrap();
    // Identical output CSVs, different bound tile request.
    assert_ne!(first, second);
    assert_eq!(
        fs::read_to_string(root.join("runs"))
            .unwrap()
            .lines()
            .count(),
        3
    );
    assert_eq!(fs::read(&artifact).unwrap(), conv.sealed.bytes);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn landbase_leaf_result_line() {
    let root_dir = temp_dir("leaf_result");
    let (_corpus, corpus_root, corpus_bytes) = mk_corpus_for_kat();
    let corpus_dir = root_dir
        .join("exchange")
        .join("FMT-CORPUS-1")
        .join(corpus_root.to_string());
    fs::create_dir_all(&corpus_dir).unwrap();
    fs::write(corpus_dir.join("manifest.json"), &corpus_bytes).unwrap();

    let sources_path = root_dir.join("sources.toml");
    fs::write(&sources_path, kat_lbsrc_toml(&corpus_root)).unwrap();
    let pins = mk_pins();
    let recipe_dir = recipe_fixture(&root_dir, &pins);
    fs::write(recipe_dir.join("recipe.sh"), "#!/bin/sh\nexit 0\n").unwrap();

    let probe = FakeProbe::matching(&pins);
    let argv_base = vec![
        "--sources".to_owned(),
        sources_path.to_string_lossy().into_owned(),
        "--producer".to_owned(),
        "oracle".to_owned(),
        "--recipe".to_owned(),
        recipe_dir.to_string_lossy().into_owned(),
    ];

    // 1. Success path via landbase_compile_with + full bin_dispatch formatting via --csv-dir.
    let bundle = kat_csv_bundle();
    let ok_runner = ScriptedRunner {
        calls: AtomicUsize::new(0),
        last_timeout_s: AtomicUsize::new(0),
        action: Box::new(move |out_dir| {
            write_bundle_to_dir(out_dir, &bundle);
            RecipeOutcome::Exited {
                status: 0,
                stderr: Vec::new(),
                out_dir: out_dir.to_path_buf(),
            }
        }),
    };
    let staged = landbase_compile_with(&argv_base, &root_dir, &probe, &ok_runner).unwrap();
    assert_eq!(staged.len(), 1);
    assert_eq!(staged[0].0, "FMT-LB-1");
    let lb_id = staged[0].1;
    assert!(
        root_dir
            .join("staging")
            .join("FMT-LB-1")
            .join(lb_id.to_string())
            .join("artifact.lb1")
            .exists()
    );

    // 2. Single canonical P-8 IngestLeafResult line via bin_dispatch::main_with (--csv-dir).
    let csv_dir = root_dir.join("csvs");
    write_bundle_to_dir(&csv_dir, &kat_csv_bundle());
    let mut out = Vec::new();
    let leaves = registered_leaves();
    let dispatch_argv = vec![
        "--staging".to_owned(),
        root_dir.to_string_lossy().into_owned(),
        "landbase".to_owned(),
        "compile".to_owned(),
        "--sources".to_owned(),
        sources_path.to_string_lossy().into_owned(),
        "--producer".to_owned(),
        "oracle".to_owned(),
        "--csv-dir".to_owned(),
        csv_dir.to_string_lossy().into_owned(),
        "--oracle-version".to_owned(),
        pins.gdal.version.clone(),
        "--oracle-sha256".to_owned(),
        pins.gdal.sha256.to_string(),
    ];
    let exit = main_with(&dispatch_argv, &leaves, &mut out);
    assert_eq!(exit, 0);
    assert_eq!(out.iter().filter(|&&b| b == b'\n').count(), 1);
    let parsed: IngestLeafResult = decode(&out[..out.len() - 1]).unwrap();
    assert_eq!(parsed.leaf, "landbase compile");
    assert_eq!(parsed.refusal, None);
    assert_eq!(parsed.staged.len(), 1);
    assert_eq!(parsed.staged[0].0, "FMT-LB-1");

    // Run an actual recipe subprocess on the supplied CSVs. Only tool
    // admission uses the fixture probe. A second process writes no CSVs.
    #[cfg(unix)]
    {
        let work = root_dir.join("inspect runs");
        write_bundle_to_dir(&work, &kat_csv_bundle());
        let mut args = argv_base.clone();
        args.extend([
            "--work-dir".into(),
            work.to_string_lossy().into_owned(),
            "--corpus-manifest".into(),
            corpus_dir
                .join("manifest.json")
                .to_string_lossy()
                .into_owned(),
        ]);
        fs::write(
            recipe_dir.join("recipe.sh"),
            r#"set -eu
cmp "$2" ../sources.toml
cp ../csvs/*.csv "$4/"
"#,
        )
        .unwrap();
        let runner = ProcessRecipeRunner {
            recipe_dir: recipe_dir.clone(),
        };
        let stage = root_dir.join("real-process");
        let compiled = landbase_compile_with(&args, &stage, &probe, &runner).unwrap();
        let id = LandbaseId(compiled[0].1);
        let path = stage
            .join("staging/FMT-LB-1")
            .join(id.0.to_string())
            .join("artifact.lb1");
        let bytes = fs::read(&path).unwrap();
        let lb = lb_load(&bytes, &id).unwrap();
        assert!(matches!(
            lb.area_gis(&UnitRef::Stand(StandId::new("S1").unwrap())),
            Known::Is(_)
        ));
        assert!(matches!(
            lb.route(UnitId(0), MarketNodeId::new("M1").unwrap(), 1),
            Known::Is(fforest_landbase::RouteRead::Claim(_))
        ));
        assert_eq!(
            require_certifiable(lb.manifest()).unwrap_err().code(),
            REF_259
        );

        fs::write(recipe_dir.join("recipe.sh"), "exit 0\n").unwrap();
        let missing = landbase_compile_with(&args, &stage, &probe, &runner).unwrap_err();
        assert_eq!(missing.code(), REF_553);
        assert!(missing.where_().as_str().contains("missing_csv"));
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(
            fs::read_dir(stage.join("staging/FMT-LB-1"))
                .unwrap()
                .count(),
            1
        );
        assert_eq!(
            fs::read(work.join("faces.csv")).unwrap(),
            kat_csv_bundle().faces_csv
        );
        let attempts: Vec<_> = fs::read_dir(&work)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_dir())
            .collect();
        assert_eq!(attempts.len(), 2);
        assert_eq!(
            attempts
                .iter()
                .filter(|p| p.join("faces.csv").is_file())
                .count(),
            1
        );
        assert!(!stage.join("exchange").exists());
    }

    // 3. refusal.json 132 → Refusal(132), exit 3, stages nothing.
    let stage132 = temp_dir("leaf_132");
    fs::create_dir_all(
        stage132
            .join("exchange")
            .join("FMT-CORPUS-1")
            .join(corpus_root.to_string()),
    )
    .unwrap();
    fs::write(
        stage132
            .join("exchange")
            .join("FMT-CORPUS-1")
            .join(corpus_root.to_string())
            .join("manifest.json"),
        &corpus_bytes,
    )
    .unwrap();
    let runner_132 = ScriptedRunner {
        calls: AtomicUsize::new(0),
        last_timeout_s: AtomicUsize::new(0),
        action: Box::new(|out_dir| {
            fs::write(
                out_dir.join("refusal.json"),
                r#"{"code":132,"what":"unregistered CRS","where":"EPSG:4267"}"#,
            )
            .unwrap();
            RecipeOutcome::Exited {
                status: 3,
                stderr: b"crs".to_vec(),
                out_dir: out_dir.to_path_buf(),
            }
        }),
    };
    let r132 = landbase_compile_with(&argv_base, &stage132, &probe, &runner_132).unwrap_err();
    assert_eq!(r132.code(), REF_132);
    assert_eq!(r132.exit().0, 3);
    assert!(!stage132.join("staging").join("FMT-LB-1").exists());

    // 4. Timeout → Refusal(553), exit 5, stages nothing.
    let runner_to = ScriptedRunner {
        calls: AtomicUsize::new(0),
        last_timeout_s: AtomicUsize::new(0),
        action: Box::new(|_| RecipeOutcome::TimedOut {
            timeout_s: 60,
            stderr: b"timeout".to_vec(),
        }),
    };
    let r553 = landbase_compile_with(&argv_base, &stage132, &probe, &runner_to).unwrap_err();
    assert_eq!(r553.code(), REF_553);
    assert_eq!(r553.exit().0, 5);
    assert!(!stage132.join("staging").join("FMT-LB-1").exists());

    let _ = fs::remove_dir_all(&root_dir);
    let _ = fs::remove_dir_all(&stage132);
}

#[test]
fn leaf_geo_over_oracle_base_110() {
    // Pure guard check.
    let oracle_prod = Producer::ExternalOracle {
        tool: "gdal".into(),
        version: "3.10.0".into(),
    };
    let err = check_producer_matches_base(ProducerFlag::FforestGeo, Some(&oracle_prod)).unwrap_err();
    assert_eq!(err.code(), REF_110);
    assert_eq!(err.exit().0, 2);

    // Leaf CLI check: refuses 110 (exit 2) BEFORE reading --sources (non-existent path!).
    let base_hex = "2222222222222222222222222222222222222222222222222222222222222222";
    let leaves = registered_leaves();
    let mut out = Vec::new();
    let exit = main_with(
        &[
            "landbase".to_owned(),
            "compile".to_owned(),
            "--sources".to_owned(),
            "/does/not/exist/must_not_be_read.toml".to_owned(),
            "--producer".to_owned(),
            "fforest-geo".to_owned(),
            "--base".to_owned(),
            base_hex.to_owned(),
            "--base-producer".to_owned(),
            "oracle".to_owned(),
            "--ops".to_owned(),
            "/does/not/exist/ops.toml".to_owned(),
        ],
        &leaves,
        &mut out,
    );
    assert_eq!(exit, 2);
    let parsed: IngestLeafResult = decode(&out[..out.len() - 1]).unwrap();
    assert_eq!(parsed.refusal.as_ref().unwrap().code(), REF_110);
    assert!(parsed.staged.is_empty());
}

// ---------------------------------------------------------------------------
// 5. All 9 `oracle_lane` artifact invariants on converted synthetic KAT basket
// ---------------------------------------------------------------------------

#[test]
fn oracle_lane_is_transferred_and_not_certifiable() {
    let (corpus, root, _) = mk_corpus_for_kat();
    let lbsrc_raw = kat_lbsrc_toml(&root);
    let lbsrc = parse_lbsrc_toml(lbsrc_raw.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(lbsrc_raw.into_bytes(), corpus.licences.clone());
    let conv = convert_oracle_csvs(&lbsrc, &corpus, &root, &kat_csv_bundle(), &ctx).unwrap();

    let lb = lb_load(&conv.sealed.bytes, &conv.sealed.id).expect("load sealed oracle Landbase");
    assert_eq!(
        lb.manifest().producer,
        Producer::ExternalOracle {
            tool: "gdal".to_owned(),
            version: ctx.gdal_version.clone(),
        }
    );
    let expected_aoa = aoa_for_landbase(&conv.sealed.id);
    assert_eq!(
        lb.default_evidence_class(),
        EvidenceClass::Transferred { aoa: expected_aoa }
    );
    for stand in ["S1", "S2", "S3"] {
        let Known::Is(ag) = lb.area_gis(&UnitRef::Stand(StandId::new(stand).unwrap())) else {
            panic!("missing stand area for {stand}");
        };
        assert_eq!(ag.class, EvidenceClass::Transferred { aoa: expected_aoa });
    }
    for uid in [0u32, 1, 2] {
        let Known::Is(hu) = lb.harvest_unit(UnitId(uid)) else {
            panic!("missing harvest unit {uid}");
        };
        assert_eq!(
            hu.area.class,
            EvidenceClass::Transferred { aoa: expected_aoa }
        );
    }
    // Routes provenance is strictly Transferred.
    let Known::Is(fforest_landbase::RouteRead::Claim(rc)) =
        lb.route(UnitId(0), MarketNodeId::new("M1").unwrap(), 1)
    else {
        panic!("expected route claim for Unit 0 -> M1");
    };
    let prov = lb.route_provenance(rc.provenance).expect("route provenance");
    assert!(matches!(prov.evidence, EvidenceClass::Transferred { .. }));

    // `transferred_not_certifiable`: require_certifiable refuses 259, exit 8, retryable=false.
    let err = require_certifiable(lb.manifest()).unwrap_err();
    assert_eq!(err.code(), REF_259);
    assert_eq!(err.exit().0, 8);
    assert!(!err.retryable());

    // FforestGeo producer passes require_certifiable.
    let mut geo_m = lb.manifest().clone();
    geo_m.producer = Producer::FforestGeo {
        version: "0.0.0".to_owned(),
    };
    assert!(require_certifiable(&geo_m).is_ok());
}

#[test]
fn oracle_overlap_kat_key_order_conservation_disjoint_knownness_receipts_transforms() {
    let (corpus, root, _) = mk_corpus_for_kat();
    let lbsrc_raw = kat_lbsrc_toml(&root);
    let lbsrc = parse_lbsrc_toml(lbsrc_raw.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(lbsrc_raw.into_bytes(), corpus.licences.clone());
    let conv = convert_oracle_csvs(&lbsrc, &corpus, &root, &kat_csv_bundle(), &ctx).unwrap();

    // 1. `oracle_table_key_order_exact`: decode -> re-encode is byte-identical; 34 table keys;
    //    one footprints row per Stand (-106).
    let decoded = lb_decode(&conv.sealed.bytes, Some(conv.sealed.id)).expect("decode");
    let reencoded = lb_encode(&decoded).expect("reencode");
    assert_eq!(reencoded.bytes, conv.sealed.bytes);
    assert_eq!(reencoded.id, conv.sealed.id);
    assert_eq!(TABLE_KEYS.len(), 34);
    assert!(TABLE_KEYS.windows(2).all(|w| w[0] < w[1]));

    let lb = lb_load(&conv.sealed.bytes, &conv.sealed.id).expect("load");
    for s in ["S1", "S2", "S3"] {
        assert!(matches!(
            lb.stand_footprint(StandId::new(s).unwrap()),
            Known::Is(_)
        ));
    }

    // 2. `oracle_overlap_kat_preserved`: SMZ_A=10, SMZ_B=10, SMZ_A|SMZ_B=15 cm² via Coverage
    //    AND via CoverageIndex::union_coverage over atom rows.
    let cov_a = match lb.coverage(UnitRef::Smz(SmzId::new("SMZ_A").unwrap())) {
        Known::Is(rows) => rows.iter().map(|r| u64::from(r.area_cm2)).sum::<u64>(),
        _ => panic!("expected SMZ_A coverage"),
    };
    let cov_b = match lb.coverage(UnitRef::Smz(SmzId::new("SMZ_B").unwrap())) {
        Known::Is(rows) => rows.iter().map(|r| u64::from(r.area_cm2)).sum::<u64>(),
        _ => panic!("expected SMZ_B coverage"),
    };
    assert_eq!(cov_a, 10);
    assert_eq!(cov_b, 10);

    let dicts = CoverageDictionaries::new([
        decoded
            .tables
            .dict_stand
            .iter()
            .map(|v| v.iter().cloned().map(UnitRef::Stand).collect())
            .collect(),
        decoded
            .tables
            .dict_parcel
            .iter()
            .map(|v| v.iter().cloned().map(UnitRef::Parcel).collect())
            .collect(),
        decoded
            .tables
            .dict_smz
            .iter()
            .map(|v| v.iter().cloned().map(UnitRef::Smz).collect())
            .collect(),
        decoded
            .tables
            .dict_soil
            .iter()
            .map(|v| v.iter().cloned().map(UnitRef::Soil).collect())
            .collect(),
        decoded
            .tables
            .dict_road
            .iter()
            .map(|v| v.iter().cloned().map(UnitRef::Road).collect())
            .collect(),
        decoded
            .tables
            .dict_external_opening
            .iter()
            .map(|v| v.iter().cloned().map(UnitRef::ExternalOpening).collect())
            .collect(),
    ])
    .unwrap();
    let tile_group = &decoded.tables.atoms[0];
    let mut table_bytes = Vec::with_capacity(6 + tile_group.atoms.len() * 40);
    table_bytes.extend_from_slice(&1u16.to_le_bytes());
    table_bytes.extend_from_slice(&(tile_group.atoms.len() as u32).to_le_bytes());
    for a in &tile_group.atoms {
        table_bytes.extend_from_slice(&a.encode_row().unwrap());
    }
    let tile_sum = decoded.tables.tile_sums[0].area_cm2;
    let index = CoverageIndex::decode(
        1024,
        &dicts,
        &[TileAtoms {
            tile: tile_group.tile,
            table: &table_bytes,
            stated_cm2: tile_sum,
        }],
    )
    .unwrap();
    let union_ab = index.union_coverage(&[
        UnitRef::Smz(SmzId::new("SMZ_A").unwrap()),
        UnitRef::Smz(SmzId::new("SMZ_B").unwrap()),
    ]);
    let Known::Is(union_cells) = union_ab else {
        panic!("expected Known union_coverage");
    };
    let union_sum: u64 = union_cells.iter().map(|c| u64::from(c.area_cm2)).sum();
    assert_eq!(union_sum, 15, "SMZ_A U SMZ_B must count shared 5 cm² atom once");

    // 3. `oracle_cells_conserve` & `oracle_disjoint_same_tuple_faces_kept` (FS-01):
    //    Cell (0,0,0,1) has 2 disjoint S2 faces with identical slot tuples, distinct FaceIds,
    //    and tie-break +1 cm² on lower idx=0 (3_000_001 vs 3_000_000).
    let Known::Is(c1_atoms) = lb.atoms(CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col: 1,
    }) else {
        panic!("missing cell (0,0,0,1) atoms");
    };
    assert_eq!(c1_atoms.len(), 3);
    assert_eq!(c1_atoms[0].slots, c1_atoms[1].slots, "same tuple kept distinct");
    assert_ne!(c1_atoms[0].idx, c1_atoms[1].idx, "distinct FaceIds");
    assert_eq!(c1_atoms[0].area_cm2, 3_000_001, "tie goes to lower idx 0");
    assert_eq!(c1_atoms[1].area_cm2, 3_000_000);
    assert_eq!(c1_atoms[2].area_cm2, 2_999_999);
    assert_eq!(
        c1_atoms.iter().map(|a| u64::from(a.area_cm2)).sum::<u64>(),
        9_000_000
    );

    // 4. `oracle_knownness_written`: S3 has no DEM -> terrain Unknown; isolated -> adjacency Is(&[]).
    let s3 = UnitRef::Stand(StandId::new("S3").unwrap());
    assert_eq!(lb.known_terrain(&s3), Known::Unknown(UnknownWhy::NoEvidence));
    assert_eq!(lb.known_adjacency(&s3), Known::Is(&[][..]));
    // 1 stand (S3) + 1 parcel (P1) have unknown terrain (SMZ_A/SMZ_B sit on cell (0,0,0,0) with DEM);
    // P1 + SMZ_A + SMZ_B have unknown openings & topology (only stands have those layers).
    let (tally, opened_at_unknown) = lb.unknown_counts();
    assert_eq!(opened_at_unknown, 0); // retained LCMS 2020 opening has known opened_at
    assert_eq!(
        tally,
        UnknownTally {
            terrain: 2,
            openings: 3,
            topology: 3,
        }
    );
    // Post-horizon LCMS 2025 opening (1 Jan 2026 == horizon_start) was dropped & counted!
    assert_eq!(conv.openings_post_horizon_dropped, 1);
    assert_eq!(decoded.tables.openings.len(), 1);

    // 5. `oracle_receipts_rows`: exact (1, admit), (2, oracle_recipe), (10, seal).
    let recs = &decoded.tables.receipts;
    assert_eq!(recs.len(), 3);
    assert_eq!((recs[0].stage, recs[0].name.as_str()), (1, "admit"));
    assert_eq!((recs[1].stage, recs[1].name.as_str()), (2, "oracle_recipe"));
    assert_eq!((recs[2].stage, recs[2].name.as_str()), (10, "seal"));
    assert!(recs[1].inputs.contains(&ctx.recipe_digest));
    assert!(recs[1].inputs.contains(&ctx.capture_input_digest));
    assert_eq!(recs[2].outputs.len(), TABLE_KEYS.len() - 1);

    // 6. `oracle_transforms_receipts`: one per input in manifest.inputs order; empty steps when
    //    already in EPSG:5070; manifest.transforms[i] == receipt[i].digest().
    assert_eq!(decoded.tables.transforms.len(), decoded.manifest.inputs.len());
    assert_eq!(decoded.manifest.transforms.len(), decoded.tables.transforms.len());
    for (i, tr) in decoded.tables.transforms.iter().enumerate() {
        assert_eq!(tr.source, decoded.manifest.inputs[i].source);
        assert_eq!(decoded.manifest.transforms[i], tr.digest());
        assert_eq!(tr.from.0, "EPSG:5070");
        assert_eq!(tr.to.0, "EPSG:5070");
        assert!(tr.steps.is_empty());
    }
}

#[test]
fn compute_slope_err_permille_exact_integer_and_over_metric_tile() {
    // ceil(500 * sqrt(3) * 1200 / 30000) = ceil(20 * 1.7320508...) = ceil(34.6410...) = 35
    assert_eq!(compute_slope_err_permille(1200, 30_000, 0).unwrap(), 35);
    assert_eq!(compute_slope_err_permille(1200, 30_000, 2).unwrap(), 37);
    assert_eq!(compute_slope_err_permille(0, 30_000, 0).unwrap(), 0);

    // A tile exceeding [metric] slope_err_permille becomes Unknown(NoEvidence) for terrain and
    // topology rather than failing compile (`B3D-WP-04-69`).
    let (corpus, root, _) = mk_corpus_for_kat();
    let tight_toml = kat_lbsrc_toml(&root).replace("slope_err_permille = 50", "slope_err_permille = 10");
    let lbsrc = parse_lbsrc_toml(tight_toml.as_bytes()).unwrap();
    let ctx = mk_convert_ctx(tight_toml.into_bytes(), corpus.licences.clone());
    let conv = convert_oracle_csvs(&lbsrc, &corpus, &root, &kat_csv_bundle(), &ctx).unwrap();
    let lb = lb_load(&conv.sealed.bytes, &conv.sealed.id).unwrap();
    let s1 = UnitRef::Stand(StandId::new("S1").unwrap());
    assert_eq!(lb.known_terrain(&s1), Known::Unknown(UnknownWhy::NoEvidence));
    assert_eq!(
        lb.knownness(&s1).topology,
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

// ---------------------------------------------------------------------------
// 6. Property test: 200 Philox-seeded intermediate row shuffles -> identical bytes & root
// ---------------------------------------------------------------------------

fn shuffle_csv_rows(csv: &[u8], seed: u64, stream: u32) -> Vec<u8> {
    let text = std::str::from_utf8(csv).unwrap();
    let mut lines: Vec<&str> = text.lines().collect();
    if lines.len() <= 2 {
        return csv.to_vec();
    }
    let header = lines[0];
    let body = &mut lines[1..];
    let key = [seed as u32, (seed >> 32) as u32];
    for i in (1..body.len()).rev() {
        let ctr = [i as u32, stream, 0xBD13_0001, 0];
        let [r0, _, _, _] = philox4x32_10(ctr, key);
        let j = (r0 as usize) % (i + 1);
        body.swap(i, j);
    }
    let mut out = String::with_capacity(csv.len());
    out.push_str(header);
    out.push('\n');
    for line in body.iter() {
        out.push_str(line);
        out.push('\n');
    }
    out.into_bytes()
}

#[test]
fn oracle_convert_deterministic() {
    let (corpus, root, _) = mk_corpus_for_kat();
    let lbsrc_raw = kat_lbsrc_toml(&root);
    let lbsrc = parse_lbsrc_toml(lbsrc_raw.as_bytes()).unwrap();
    let base_bundle = kat_csv_bundle();
    let ctx = mk_convert_ctx(lbsrc_raw.into_bytes(), corpus.licences.clone());
    let expected = convert_oracle_csvs(&lbsrc, &corpus, &root, &base_bundle, &ctx).unwrap();

    for trial in 0u64..200 {
        let mut shuffled = base_bundle.clone();
        shuffled.faces_csv = shuffle_csv_rows(&base_bundle.faces_csv, trial, 1);
        shuffled.cell_terrain_csv = base_bundle
            .cell_terrain_csv
            .as_ref()
            .map(|b| shuffle_csv_rows(b, trial, 2));
        shuffled.topology_csv = base_bundle
            .topology_csv
            .as_ref()
            .map(|b| shuffle_csv_rows(b, trial, 3));
        shuffled.openings_csv = base_bundle
            .openings_csv
            .as_ref()
            .map(|b| shuffle_csv_rows(b, trial, 4));
        shuffled.network_csv = base_bundle
            .network_csv
            .as_ref()
            .map(|b| shuffle_csv_rows(b, trial, 5));
        shuffled.eco_csv = base_bundle
            .eco_csv
            .as_ref()
            .map(|b| shuffle_csv_rows(b, trial, 6));
        shuffled.unit_access_csv = base_bundle
            .unit_access_csv
            .as_ref()
            .map(|b| shuffle_csv_rows(b, trial, 7));
        shuffled.node_cells_csv = base_bundle
            .node_cells_csv
            .as_ref()
            .map(|b| shuffle_csv_rows(b, trial, 8));

        let got = convert_oracle_csvs(&lbsrc, &corpus, &root, &shuffled, &ctx).unwrap();
        assert_eq!(
            got.sealed.id, expected.sealed.id,
            "LandbaseId drifted on shuffle trial {trial}"
        );
        assert_eq!(
            got.sealed.bytes, expected.sealed.bytes,
            "FMT-LB-1 bytes drifted on shuffle trial {trial}"
        );
    }
}
