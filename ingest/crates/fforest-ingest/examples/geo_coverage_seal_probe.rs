//! Pure probe binary driving `e2e/geo_coverage_seal.sh` across all 10 named `BD-137` steps.

use std::env;
use std::fs;
use std::process::ExitCode;

use fforest_core::authz::Label;
use fforest_core::cas;
use fforest_core::data_contract::{
    DataSourceRecord, IngestLeafResult, LicenceSet, LicenceTier, MvcTier, ValidationCorpusManifest,
    decode, encode as p8_encode,
};
use fforest_core::ids::{CellId, Digest32, LandbaseId, Sha256, SmzId, TileId};
use fforest_core::refusal::Refusal;
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::EvidenceClass;
use fforest_geo::crs::EpsgCode;
use fforest_geo::vector::{GridSpec, OverlayPolygon, PolygonMm, RingMm, overlay_grid};
use fforest_ingest::bin_dispatch::main_with;
use fforest_ingest::compile::geo::{
    GeoCompileInputs, GeoCompileOptions, GeoCompiled, GeoSourceData, compile_geo_coverage_seal,
    validate_table_memberships,
};
use fforest_ingest::compile::lbsrc::parse_lbsrc_toml;
use fforest_ingest::leaves::registered_leaves;
use fforest_landbase::{CoverageAtom, TileAtomGroup, UnitRef, encode_structural, load};

fn fail_refusal(r: &Refusal) -> ExitCode {
    println!("{} {}", r.code(), r.where_().as_str());
    ExitCode::from(r.exit().0)
}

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
    let sources = source_specs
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
    let root = cas::root(&p8_encode(&manifest).unwrap()).unwrap();
    (manifest, root)
}

fn build_fixture_seal() -> Result<GeoCompiled, Refusal> {
    let hs = sha256(b"e2e_stands");
    let hz = sha256(b"e2e_smz");
    let (corpus, root) = mk_corpus(&[("e2e.stands", hs), ("e2e.smz", hz)]);
    let lbsrc_toml = format!(
        r#"version = 1
corpus = "{root}"
synthetic = true
horizon_start = "2026-03-01T00:00:00.000000Z"

[grid]
crs = "EPSG:5070"
cell_m = 30
tile_cells = 16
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
source_id = "e2e.stands"
sha256 = "{hs}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "stand"
off_property = false

[[source]]
source_id = "e2e.smz"
sha256 = "{hz}"
tier = "T1"
vintage_year = 2025
vintage_edition = "v1"
role = "smz"
off_property = false
"#
    );
    let lbsrc = parse_lbsrc_toml(lbsrc_toml.as_bytes())?;
    let mut inputs = GeoCompileInputs::default();
    // 45 m x 75 m stand = 33,750,000 cm^2 across 6 cells.
    inputs.sources.insert(
        "e2e.stands".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![(
                1,
                "S1".to_owned(),
                "POLYGON((0 0,45 0,45 75,0 75,0 0))".to_owned(),
            )],
        },
    );
    // Same-layer 10 / 10 / 15 cm^2 SMZ overlap KAT inside cell (0,0).
    inputs.sources.insert(
        "e2e.smz".to_owned(),
        GeoSourceData::Wkt {
            crs_code: EpsgCode::new("EPSG:5070"),
            features: vec![
                (
                    10,
                    "SMZ_A".to_owned(),
                    "POLYGON((1 1,1.02 1,1.02 1.05,1 1.05,1 1))".to_owned(),
                ),
                (
                    11,
                    "SMZ_B".to_owned(),
                    "POLYGON((1.01 1,1.03 1,1.03 1.05,1.01 1.05,1.01 1))".to_owned(),
                ),
            ],
        },
    );
    compile_geo_coverage_seal(
        &lbsrc,
        &corpus,
        &root,
        &inputs,
        &GeoCompileOptions::default(),
    )
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(step) = args.first().map(String::as_str) else {
        eprintln!("usage: geo_coverage_seal_probe <step>");
        return ExitCode::from(2);
    };

    match step {
        "overlay_analytic" => {
            let grid = GridSpec {
                cell_m: 30,
                tile_cells: 16,
                grid_origin_mm: [0, 0],
            };
            let poly = OverlayPolygon {
                layer: 0,
                unit_key: "S1".to_owned(),
                source_id: "stands".to_owned(),
                fid: 1,
                polygon: PolygonMm {
                    exterior: RingMm(vec![
                        [0, 0],
                        [45_000, 0],
                        [45_000, 75_000],
                        [0, 75_000],
                        [0, 0],
                    ]),
                    holes: Vec::new(),
                },
            };
            match overlay_grid(&grid, &[poly], &[]) {
                Ok(res) => {
                    let s1_cm2: u64 = res
                        .cells
                        .iter()
                        .flat_map(|c| c.faces.iter())
                        .filter(|f| f.slots[0].contains("S1"))
                        .map(|f| u64::from(f.area_cm2))
                        .sum();
                    println!("cells={} s1_cm2={s1_cm2}", res.cells_stored);
                    if s1_cm2 == 33_750_000 && res.cells_stored == 6 {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(8)
                    }
                }
                Err(r) => fail_refusal(&r),
            }
        }
        "cell_sums" => match build_fixture_seal() {
            Ok(compiled) => {
                let mut cell_count = 0usize;
                let mut all_exact = true;
                let mut per_cell = std::collections::BTreeMap::<CellId, u64>::new();
                for g in &compiled.artifact.tables.atoms {
                    for a in &g.atoms {
                        *per_cell.entry(a.cell).or_default() += u64::from(a.area_cm2);
                    }
                }
                for s in per_cell.values() {
                    cell_count += 1;
                    if *s != 9_000_000 {
                        all_exact = false;
                    }
                }
                println!("cells={cell_count} all_9000000={all_exact}");
                if cell_count == 6 && all_exact {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(8)
                }
            }
            Err(r) => fail_refusal(&r),
        },
        "overlap_kat" => match build_fixture_seal() {
            Ok(compiled) => {
                let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
                let a = lb
                    .tables()
                    .coverage
                    .iter()
                    .find(|c| c.unit == UnitRef::Smz(SmzId::new("SMZ_A").unwrap()))
                    .map_or(0, |c| c.area_cm2);
                let b = lb
                    .tables()
                    .coverage
                    .iter()
                    .find(|c| c.unit == UnitRef::Smz(SmzId::new("SMZ_B").unwrap()))
                    .map_or(0, |c| c.area_cm2);
                let u: u64 = lb.tables().atoms[0]
                    .atoms
                    .iter()
                    .filter(|at| at.slots[2] != 0)
                    .map(|at| u64::from(at.area_cm2))
                    .sum();
                println!("a={a} b={b} union={u}");
                if a == 10 && b == 10 && u == 15 {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(8)
                }
            }
            Err(r) => fail_refusal(&r),
        },
        "seal" => match build_fixture_seal() {
            Ok(compiled) => {
                println!("landbase_id={}", compiled.sealed.id.0);
                ExitCode::SUCCESS
            }
            Err(r) => fail_refusal(&r),
        },
        "load_inv_lb1" => match build_fixture_seal() {
            Ok(compiled) => match load(&compiled.sealed.bytes, &compiled.sealed.id) {
                Ok(lb) => {
                    println!(
                        "loaded={} tiles={}",
                        compiled.sealed.id.0,
                        lb.tables().tile_sums.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(r) => fail_refusal(&r),
            },
            Err(r) => fail_refusal(&r),
        },
        "planted_leak" => match build_fixture_seal() {
            Ok(compiled) => {
                let mut tampered = compiled.artifact.clone();
                tampered.tables.atoms[0].atoms[0].area_cm2 -= 1;
                let bad = encode_structural(&tampered).unwrap();
                match load(&bad.bytes, &bad.id) {
                    Ok(_) => ExitCode::from(9),
                    Err(r) => fail_refusal(&r),
                }
            }
            Err(r) => fail_refusal(&r),
        },
        "planted_overflow" => {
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
            match validate_table_memberships(&tables, 16, 9_000_000, "fforest_geo") {
                Ok(()) => ExitCode::from(9),
                Err(r) => fail_refusal(&r),
            }
        }
        "receipts" => match build_fixture_seal() {
            Ok(compiled) => {
                let stages: Vec<u8> = compiled
                    .artifact
                    .tables
                    .receipts
                    .iter()
                    .map(|r| r.stage)
                    .collect();
                let r10_out = compiled
                    .artifact
                    .tables
                    .receipts
                    .last()
                    .map_or(0, |r| r.outputs.len());
                println!("count={} stages={stages:?} seal_outputs={r10_out}", stages.len());
                if stages == [1, 2, 3, 4, 5, 10] && r10_out == 33 {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(8)
                }
            }
            Err(r) => fail_refusal(&r),
        },
        "leaf_result" => {
            let dir = env::temp_dir().join(format!("fforest-e2e-bd137-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            if fs::create_dir_all(&dir).is_err() {
                return ExitCode::from(5);
            }
            let wkt_csv =
                b"fid,unit_key,crs,wkt\n1,S1,EPSG:5070,\"POLYGON((0 0,45 0,45 75,0 75,0 0))\"\n";
            let h = sha256(wkt_csv);
            let (corpus, croot) = mk_corpus(&[("e2e.leaf.stands", h)]);
            let cpath = dir.join("corpus.json");
            let lpath = dir.join("sources.toml");
            let stage = dir.join("stage");
            let _ = fs::write(&cpath, p8_encode(&corpus).unwrap());
            let _ = fs::write(dir.join("e2e.leaf.stands.wkt.csv"), wkt_csv);
            let lbsrc_toml = format!(
                "version = 1\ncorpus = \"{croot}\"\nsynthetic = true\nhorizon_start = \"2026-03-01T00:00:00.000000Z\"\n[grid]\ncrs = \"EPSG:5070\"\ncell_m = 30\ntile_cells = 16\ngrid_origin_mm = [0, 0]\n[grid.vertical_ref]\ndatum = \"NAVD88\"\nunits = \"m\"\n[tolerances]\nsegmentation_mm = 1000\nsnapping_mm = 10\nprojection_ppm = 100\naccess_mm = 50000\n[metric]\nmax_scale_anisotropy_ppm = 5000\nmax_tile_convergence_var_ddeg = 100\nslope_err_permille = 50\n[[source]]\nsource_id = \"e2e.leaf.stands\"\nsha256 = \"{h}\"\ntier = \"T1\"\nvintage_year = 2025\nvintage_edition = \"v1\"\nrole = \"stand\"\noff_property = false\n"
            );
            let _ = fs::write(&lpath, lbsrc_toml);
            let leaves = registered_leaves();
            let mut out = Vec::new();
            let rc = main_with(
                &[
                    "--staging".to_owned(),
                    stage.to_string_lossy().into_owned(),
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
                &mut out,
            );
            let parsed: IngestLeafResult = decode(&out[..out.len() - 1]).unwrap();
            let root = LandbaseId(parsed.staged[0].1);
            let ok = rc == 0
                && parsed.staged.len() == 1
                && parsed.staged[0].0 == "FMT-LB-1"
                && stage
                    .join("staging")
                    .join("FMT-LB-1")
                    .join(root.0.to_hex())
                    .join("artifact.lb1")
                    .is_file();
            println!("leaf={} staged_root={}", parsed.leaf, root.0);
            let _ = fs::remove_dir_all(&dir);
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "areas" => match build_fixture_seal() {
            Ok(compiled) => {
                let lb = load(&compiled.sealed.bytes, &compiled.sealed.id).unwrap();
                let derived = lb
                    .tables()
                    .areas
                    .iter()
                    .all(|r| r.area.class == EvidenceClass::Derived);
                let s1 = lb.tables().areas[0].area.area.mantissa;
                println!("areas_rows={} s1_cm2={s1} class_derived={derived}", lb.tables().areas.len());
                if derived && s1 == 33_750_000 {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(8)
                }
            }
            Err(r) => fail_refusal(&r),
        },
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
