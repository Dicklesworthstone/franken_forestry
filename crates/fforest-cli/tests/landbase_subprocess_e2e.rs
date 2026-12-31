#![forbid(unsafe_code)]
//! Zero-mock cross-workspace end-to-end subprocess test (`BD-137` + `BD-138` + `BD-141`).
//!
//! Spawns the real compiled `fforest-ingest` binary via [`RuntimeIngestRunner`] (backed strictly
//! by `fforest_runtime::run_subprocess`) over real on-disk GeoTIFF DEMs (30 m + 10 m sparse tile),
//! WKT stands/SMZ/openings, road & hydro polylines, eco-subsections, and unit landings; verifies
//! `FMT-ENV-1` (`GATE-ENV-01` / `INV-ENV-2`) across all 5 §13.7 Landbase CLI verbs (`compile`,
//! `verify`, `inspect`, `amend`, `diff`), and confirms child GeoTIFF vertical mismatch (`157`)
//! propagates verbatim across the subprocess boundary without staging anything.
//!
//! Marked `#[ignore]` so standalone `cargo test -p fforest-cli` never fake-passes without the
//! `ingest/` workspace binary; run explicitly with:
//! `FFOREST_INGEST_BIN=<path/to/fforest-ingest> cargo test -p fforest-cli --test landbase_subprocess_e2e -- --ignored --nocapture`

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use fforest_cli::envelope::{
    CeilingId, Data, Status, parse_envelope_json, validate as validate_envelope,
};
use fforest_cli::landbase::{
    AmendRequest, ClaimDisposition, CompileProducer, CompileRequest, InspectLayer, InspectRequest,
    InspectUnitSelector, LandbaseContext, RuntimeIngestRunner, WorldClaimRef, execute_amend,
    execute_compile, execute_diff, execute_inspect, execute_verify,
};
use fforest_core::authz::Label;
use fforest_core::cas;
use fforest_core::data_contract::{
    DataSourceRecord, LicenceSet, LicenceTier, MvcTier, ValidationCorpusManifest,
    encode as p8_encode,
};
use fforest_core::ids::{
    BuildDigest, ClaimId, Digest32, FamilyDigest, FootprintGranularity, HostId, Principal,
    SessionId, Sha256, StandId, TruthCommitment, UnitId, VerbId, WorldId, WorldKind,
};
use fforest_core::refusal::{
    ArgName, Milestone, REF_157, REF_267, VerbKind, VerbSpec, VerbTable,
};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::Known;
use fforest_landbase::{
    LandbaseRow, LandbaseView, Producer, RouteRead, TerrainSource, UnitRef, load,
};

fn find_ingest_bin(repo_root: &Path) -> Option<PathBuf> {
    if let Ok(target_dir) = std::env::var("CARGO_TARGET_DIR") {
        for profile in ["debug", "release"] {
            let cand = PathBuf::from(&target_dir).join(profile).join("fforest-ingest");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().skip(1) {
            let cand = ancestor.join("fforest-ingest");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    for profile in ["debug", "release"] {
        let cand = repo_root
            .join("ingest")
            .join("target")
            .join(profile)
            .join("fforest-ingest");
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn require_ingest_bin() -> PathBuf {
    static BUILT_BIN: OnceLock<PathBuf> = OnceLock::new();
    BUILT_BIN
        .get_or_init(|| {
            if let Ok(raw) = std::env::var("FFOREST_INGEST_BIN") {
                let path = PathBuf::from(raw);
                assert!(
                    path.is_file(),
                    "FFOREST_INGEST_BIN does not exist as a file: {}",
                    path.display()
                );
                return path;
            }
            let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
            let repo_root = manifest_dir
                .ancestors()
                .find(|p| p.join("ingest").join("Cargo.toml").is_file())
                .map(Path::to_path_buf)
                .unwrap_or_else(|| {
                    std::env::current_dir()
                        .expect("cwd")
                        .ancestors()
                        .find(|p| p.join("ingest").join("Cargo.toml").is_file())
                        .expect("repo root with ingest/Cargo.toml")
                        .to_path_buf()
                });
            if let Some(found) = find_ingest_bin(&repo_root) {
                return found;
            }
            // Build `fforest-ingest` once inside the remote test session via `fforest-runtime`
            // (zero `std::process::Command` in layer U, zero cross-job reaper races).
            let cargo_bin = PathBuf::from(
                std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned()),
            );
            let ingest_manifest = repo_root.join("ingest").join("Cargo.toml");
            let args = vec![
                "build".to_owned(),
                "--locked".to_owned(),
                "-j".to_owned(),
                "1".to_owned(),
                "--manifest-path".to_owned(),
                ingest_manifest.to_string_lossy().into_owned(),
                "-p".to_owned(),
                "fforest-ingest".to_owned(),
                "--bin".to_owned(),
                "fforest-ingest".to_owned(),
            ];
            let out = fforest_runtime::run_subprocess(&cargo_bin, &args, Some(&repo_root))
                .expect("spawn cargo build for fforest-ingest");
            assert_eq!(
                out.exit_code,
                Some(0),
                "cargo build fforest-ingest failed (exit={:?}):\nstdout:\n{}\nstderr:\n{}",
                out.exit_code,
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr),
            );
            find_ingest_bin(&repo_root).expect("built fforest-ingest binary present after exit 0")
        })
        .clone()
}

fn fresh_root(tag: &str) -> PathBuf {
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "fforest_subproc_lb_e2e_{tag}_{}_{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir e2e root");
    dir
}

fn m1_verb_table() -> VerbTable {
    let base = VerbTable::from_toml(
        include_str!("../../../registries/verbs.toml"),
        Milestone::M1,
    )
    .expect("embedded verbs.toml at M1");
    let mut specs: Vec<VerbSpec> = Vec::new();
    for name in [
        "landbase compile",
        "landbase verify",
        "landbase inspect",
        "landbase amend",
        "landbase diff",
        "data exchange promote",
        "data verify",
        "data corpus audit",
        "world show",
    ] {
        if let Some(s) = base.get(name) {
            specs.push(s.clone());
        }
    }
    if base.get("job status").is_none() {
        specs.push(VerbSpec {
            name: VerbId("job status".to_owned()),
            milestone: Milestone::M1,
            kind: VerbKind::Read,
            args: vec![ArgName("<id>".to_owned())],
        });
    }
    VerbTable::new(specs, Milestone::M1).expect("m1 verb table")
}

fn make_ctx(root: PathBuf) -> LandbaseContext {
    LandbaseContext {
        root,
        world: WorldKind::Sim {
            world: WorldId(Digest32([0x55; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x10; 32])),
                Digest32([0x20; 32]),
                Vec::new(),
                HostId("subproc-e2e".to_owned()),
            )
            .expect("truth"),
        },
        milestone: Milestone::M1,
        principal: Principal::Agent {
            program: "landbase-subproc-e2e".to_owned(),
            model: "m1".to_owned(),
            version: "1".to_owned(),
            session: SessionId::new("subproc-e2e").expect("session"),
        },
        label: Label::public(),
        as_of: ForestTime::from_micros(1_772_323_200_000_000),
        build: BuildDigest(Digest32::derive("TEST/build", b"subproc-e2e-v1")),
        active_ceiling: CeilingId("M1".to_owned()),
        kill_assessments: Some(Vec::new()),
        world_claims: Vec::new(),
        verb_table: Some(m1_verb_table()),
        page_limit: None,
    }
}

fn assert_gate_env_01(json_line: &str) {
    assert!(json_line.ends_with('\n'), "NDJSON envelope must end with LF");
    let body = json_line.strip_suffix('\n').expect("checked suffix");
    assert!(!body.contains('\n'), "envelope must be a single NDJSON line");
    let _parsed = parse_envelope_json(body).expect("envelope parses as P-8 JSON");
    let verbs = m1_verb_table();
    validate_envelope(json_line.as_bytes(), &verbs).expect("GATE-ENV-01 / INV-ENV-2 must pass");
}

fn encode_geotiff_f32_le(
    dims: [u32; 2],
    origin: [f64; 2],
    pix: f64,
    epsg: [u16; 3],
    pixels: &[f32],
) -> Vec<u8> {
    let [width, height] = dims;
    let [origin_x, origin_y] = origin;
    let [epsg_projected, vcs_epsg, vunits_epsg] = epsg;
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
    out.extend_from_slice(&0u32.to_le_bytes());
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
    w: u32,
    h: u32,
    pix: f64,
    base_x: f64,
    gx: f64,
) -> Vec<f32> {
    let mut vals = Vec::with_capacity((w * h) as usize);
    for _r in 0..h {
        for c in 0..w {
            let u = origin_x + (f64::from(c) + 0.5) * pix;
            vals.push((200.0 + gx * (u - base_x)) as f32);
        }
    }
    vals
}

fn write_on_disk_fixture(root: &Path, dem_vcs: u16) -> (PathBuf, PathBuf, PathBuf) {
    let src_dir = root.join("sources");
    fs::create_dir_all(&src_dir).expect("mkdir sources");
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
    let landings_csv = "unit_id,x_mm,y_mm\n0,200015000,900015000\n1,200045000,900015000\n";

    let dem30 = encode_geotiff_f32_le(
        [4, 4],
        [ox, oy + 120.0],
        30.0,
        [5070, dem_vcs, 9001],
        &sloped_pixels_f32(ox, 4, 4, 30.0, ox, -0.2),
    );
    let dem10 = encode_geotiff_f32_le(
        [12, 12],
        [ox, oy + 120.0],
        10.0,
        [5070, dem_vcs, 9001],
        &sloped_pixels_f32(ox, 12, 12, 10.0, ox, -0.2),
    );

    fs::write(src_dir.join("b.stands.wkt.csv"), &stands_csv).expect("write stands");
    fs::write(src_dir.join("b.smz.wkt.csv"), &smz_csv).expect("write smz");
    fs::write(src_dir.join("b.owner.wkt.csv"), &owner_wkt_csv).expect("write owner wkt");
    fs::write(src_dir.join("b.owner.openings.csv"), owner_openings_csv).expect("write openings");
    fs::write(src_dir.join("b.dem.tif"), &dem30).expect("write dem30");
    fs::write(src_dir.join("b.dem.tile_0_0.tif"), &dem10).expect("write dem10");
    fs::write(src_dir.join("b.roads.roads.csv"), &roads_csv).expect("write roads");
    fs::write(src_dir.join("b.hydro.hydro.csv"), &hydro_csv).expect("write hydro");
    fs::write(src_dir.join("b.eco.eco.csv"), eco_csv).expect("write eco");
    fs::write(src_dir.join("unit_landings.csv"), landings_csv).expect("write landings");

    let hs = sha256(stands_csv.as_bytes());
    let hz = sha256(smz_csv.as_bytes());
    let ho = sha256(owner_wkt_csv.as_bytes());
    let hd = sha256(&dem30);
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
    fs::write(&corpus_path, &corpus_bytes).expect("write corpus");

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
    fs::write(&lbsrc_path, lbsrc_toml).expect("write sources.toml");
    (src_dir, lbsrc_path, corpus_path)
}

#[test]
#[ignore = "requires FFOREST_INGEST_BIN from ingest workspace build"]
fn real_subprocess_compile_promote_verify_inspect_amend_diff() {
    let ingest_bin = require_ingest_bin();
    let runner = RuntimeIngestRunner { ingest_bin };
    let root = fresh_root("full_lifecycle");
    let (src_dir, lbsrc_path, corpus_path) = write_on_disk_fixture(&root, 5703);
    let mut ctx = make_ctx(root.clone());

    // 1. Live subprocess `fforest landbase compile --producer fforest-geo --terrain-subgrid smz,cable`.
    let mut req = CompileRequest::new(lbsrc_path, CompileProducer::FforestGeo);
    req.terrain_subgrid = vec!["smz".to_owned(), "cable".to_owned()];
    req.extra_leaf_args = vec![
        "--source-dir".to_owned(),
        src_dir.to_string_lossy().into_owned(),
        "--corpus-manifest".to_owned(),
        corpus_path.to_string_lossy().into_owned(),
    ];

    let compiled = execute_compile(&ctx, &req, &runner);
    assert_eq!(compiled.exit_code, 0, "compile envelope: {}", compiled.envelope_json);
    assert_eq!(compiled.envelope.status, Status::Ok);
    assert_gate_env_01(&compiled.envelope_json);
    let cdet = compiled.compile.expect("compile details");
    let staged_id = cdet.staged_id.expect("staged LandbaseId");
    let staged_dir = cdet.staged_path.expect("staged dir");
    assert_eq!(cdet.receipts.len(), 10, "all 10 compile stages must execute in child binary");
    assert!(cdet.result_line_cas_digest.is_some(), "P-8 IngestLeafResult retained in world CAS");

    // 2. Staged-only artifact must NOT be readable by `verify` before promotion (FFOREST-REF-267).
    let pre_promote = execute_verify(&ctx, &staged_id);
    assert_eq!(pre_promote.exit_code, 8);
    assert_eq!(pre_promote.envelope.refusal.as_ref().map(|r| r.code()), Some(REF_267));
    assert_gate_env_01(&pre_promote.envelope_json);

    // 3. Promote staged `artifact.lb1` into `exchange/FMT-LB-1/<root>/artifact.lb1`.
    let exch_art = ctx.exchange_artifact_path(&staged_id);
    fs::create_dir_all(exch_art.parent().expect("exchange parent")).expect("mkdir exchange");
    fs::copy(staged_dir.join("artifact.lb1"), &exch_art).expect("promote artifact.lb1");

    // 4. `landbase verify` succeeds and verifies tile conservation.
    let verified = execute_verify(&ctx, &staged_id);
    assert_eq!(verified.exit_code, 0, "verify envelope: {}", verified.envelope_json);
    assert_gate_env_01(&verified.envelope_json);
    let vdet = verified.verify.expect("verify details");
    assert!(!vdet.tiles.is_empty());
    assert!(vdet.tiles.iter().all(|t| t.conserved));

    // 5. `landbase inspect` across Coverage, Terrain (with 10 m subgrid check!), Adjacency,
    //    Openings, and Routes — every single envelope passing GATE-ENV-01.
    let s1 = Some(InspectUnitSelector::UnitRef(UnitRef::Stand(
        StandId::new("S1").expect("S1"),
    )));
    let cov = execute_inspect(
        &ctx,
        &InspectRequest {
            id: staged_id,
            unit: s1.clone(),
            layer: InspectLayer::Coverage,
            require_subgrid_m: None,
        },
    );
    assert_eq!(cov.exit_code, 0, "inspect coverage: {}", cov.envelope_json);
    assert_gate_env_01(&cov.envelope_json);

    let terr = execute_inspect(
        &ctx,
        &InspectRequest {
            id: staged_id,
            unit: s1.clone(),
            layer: InspectLayer::Terrain,
            require_subgrid_m: Some(10),
        },
    );
    assert_eq!(terr.exit_code, 0, "inspect terrain 10m: {}", terr.envelope_json);
    assert_gate_env_01(&terr.envelope_json);
    if let Data::Landbase(sum) = &terr.envelope.data {
        assert!(matches!(sum.producer, Producer::FforestGeo { .. }));
        assert!(sum.rows.iter().any(|r| {
            matches!(r, LandbaseRow::Terrain { source, .. } if *source == TerrainSource::Dem10Sparse)
        }));
    } else {
        panic!("expected Data::Landbase on terrain inspect");
    }

    let adj = execute_inspect(
        &ctx,
        &InspectRequest {
            id: staged_id,
            unit: s1.clone(),
            layer: InspectLayer::Adjacency,
            require_subgrid_m: None,
        },
    );
    assert_eq!(adj.exit_code, 0, "inspect adjacency: {}", adj.envelope_json);
    assert_gate_env_01(&adj.envelope_json);

    let ops = execute_inspect(
        &ctx,
        &InspectRequest {
            id: staged_id,
            unit: s1.clone(),
            layer: InspectLayer::Openings,
            require_subgrid_m: None,
        },
    );
    assert_eq!(ops.exit_code, 0, "inspect openings: {}", ops.envelope_json);
    assert_gate_env_01(&ops.envelope_json);

    let rts = execute_inspect(
        &ctx,
        &InspectRequest {
            id: staged_id,
            unit: Some(InspectUnitSelector::HarvestUnit(UnitId(0))),
            layer: InspectLayer::Routes,
            require_subgrid_m: None,
        },
    );
    assert_eq!(rts.exit_code, 0, "inspect routes: {}", rts.envelope_json);
    assert_gate_env_01(&rts.envelope_json);
    if let Data::Landbase(sum) = &rts.envelope.data {
        assert!(
            sum.rows
                .iter()
                .any(|r| matches!(r, LandbaseRow::Route(RouteRead::Claim(_)))),
            "expected compiled RouteClaim row for UnitId(0)"
        );
    } else {
        panic!("expected Data::Landbase on routes inspect");
    }

    // 6. `landbase amend` (`--dry-run` then live) adding an owner opening on S2, followed by
    //    `landbase diff` proving S1 claims Rebase and S2 claims ReEstimate.
    let lb_bytes = fs::read(&exch_art).expect("read promoted lb1");
    let lb = load(&lb_bytes, &staged_id).expect("load promoted lb1");
    let Known::Is(fp_s2) = lb.stand_footprint(StandId::new("S2").expect("S2")) else {
        panic!("expected footprint for S2");
    };
    let FootprintGranularity::ExactFaces { faces: fp_faces } = fp_s2.granularity else {
        panic!("expected ExactFaces footprint for S2");
    };
    let owner_ev = lb.tables().receipts[0]
        .outputs
        .iter()
        .find(|(k, _)| k.starts_with("source_role:opening_owner:"))
        .map(|(_, d)| *d)
        .expect("stage-1 admit receipt must carry opening_owner evidence digest");

    let ops_path = root.join("amend_s2.toml");
    fs::write(
        &ops_path,
        format!(
            "base = \"{}\"\n\n[[op]]\nkind = \"add_opening\"\nunit = \"stand:S2\"\nfootprint = \"{}\"\nfaces = \"{}\"\nopened_at = \"2021-06-01T00:00:00.000000Z\"\nopening_kind = \"verified_clearcut\"\nevidence = \"{}\"\n",
            staged_id.0.to_hex(),
            fp_s2.atoms.to_hex(),
            fp_faces.to_hex(),
            owner_ev.to_hex(),
        ),
    )
    .expect("write amend_s2.toml");

    let dry = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: staged_id,
            ops_path: ops_path.clone(),
            dry_run: true,
            recompiled: None,
        },
    );
    assert_eq!(dry.exit_code, 0, "amend dry-run: {}", dry.envelope_json);
    assert_gate_env_01(&dry.envelope_json);
    let dry_det = dry.amend.expect("dry amend details");
    assert!(dry_det.persisted_cas_root.is_none());

    let live = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: staged_id,
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(live.exit_code, 0, "amend live: {}", live.envelope_json);
    assert_gate_env_01(&live.envelope_json);
    let live_det = live.amend.expect("live amend details");
    assert_eq!(live_det.result_id, dry_det.result_id);
    assert!(live_det.persisted_cas_root.is_some());
    assert!(live_det.ledger_seq.is_some(), "amendment must append to ext4/apfs world ledger");
    assert!(
        !ctx.exchange_artifact_path(&live_det.result_id).exists(),
        "amended artifact must remain strictly in world CAS, never exchange/"
    );

    let c_s1 = ClaimId(Digest32::derive("TEST/claim", b"S1"));
    let c_s2 = ClaimId(Digest32::derive("TEST/claim", b"S2"));
    ctx.world_claims = vec![
        WorldClaimRef {
            claim_id: c_s1,
            landbase: staged_id,
            unit: UnitRef::Stand(StandId::new("S1").expect("S1")),
        },
        WorldClaimRef {
            claim_id: c_s2,
            landbase: staged_id,
            unit: UnitRef::Stand(StandId::new("S2").expect("S2")),
        },
    ];
    let diff_out = execute_diff(&ctx, &staged_id, &live_det.result_id);
    assert_eq!(diff_out.exit_code, 0, "diff envelope: {}", diff_out.envelope_json);
    assert_gate_env_01(&diff_out.envelope_json);
    let ddet = diff_out.diff.expect("diff details");
    assert!(ddet.claims.contains(&(c_s1, ClaimDisposition::Rebase)));
    assert!(ddet.claims.contains(&(c_s2, ClaimDisposition::ReEstimate)));

    let _ = fs::remove_dir_all(&root);
}

#[test]
#[ignore = "requires FFOREST_INGEST_BIN from ingest workspace build"]
fn real_subprocess_geotiff_vertical_mismatch_propagates_157() {
    let ingest_bin = require_ingest_bin();
    let runner = RuntimeIngestRunner { ingest_bin };
    let root = fresh_root("bad_vert_157");
    // GeoTIFF carries CGVD2013 (6647) while manifest declares NAVD88 (5703).
    let (src_dir, lbsrc_path, corpus_path) = write_on_disk_fixture(&root, 6647);
    let ctx = make_ctx(root.clone());

    let mut req = CompileRequest::new(lbsrc_path, CompileProducer::FforestGeo);
    req.extra_leaf_args = vec![
        "--source-dir".to_owned(),
        src_dir.to_string_lossy().into_owned(),
        "--corpus-manifest".to_owned(),
        corpus_path.to_string_lossy().into_owned(),
    ];

    let out = execute_compile(&ctx, &req, &runner);
    assert_eq!(out.exit_code, 3, "expected Spine exit 3 for 157: {}", out.envelope_json);
    assert_eq!(out.envelope.refusal.as_ref().map(|r| r.code()), Some(REF_157));
    assert_gate_env_01(&out.envelope_json);
    assert!(
        !root.join("staging").join("FMT-LB-1").exists(),
        "refused compile must stage nothing under staging/FMT-LB-1/"
    );

    let _ = fs::remove_dir_all(&root);
}
