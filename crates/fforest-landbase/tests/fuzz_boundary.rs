//! `BD-124` integration & property test suite covering:
//! - `INV-LB-4`: fuzz floor (`FFOREST-REF-120`, exit 3) and statutory FIA plot-recovery refusal
//!   (`FFOREST-REF-252`, exit 7; 7 U.S.C. § 2276), reusing `BD-043`'s lawful-target check;
//! - `INV-LB-5`: zero geometry-format readers in `fforest-landbase`'s public API (`B3D-WP-04-32`);
//! - `INV-LB-9`: seeded vintages (LF 2024 vs LF 2025), `ReplaceSource` supersession validation,
//!   input ordering canonicality, and `BindsLandbase` stub-carrier digest sensitivity.

use fforest_claim::claim::support::{CoarseSupport, FuzzedPoint, GridSpec, SpatialSupport};
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    BasketId, CellId, Digest32, DrawId, FamilyDigest, Fips, GridId, LandbaseId, OwnershipId,
    ParcelId, PlotId, RegionId, Sha256, SmzId, SourceRef, StandId, TileId, UnitId,
};
use fforest_core::refusal::{ExitCode, REF_120, REF_130, REF_252, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{Known, UnknownWhy};
use fforest_landbase::{
    AmendOp, BindsLandbase, CrsCode, LandbaseAmendment, LandbaseArtifact, LandbaseManifest,
    LocalMetricSpec, PlotJoinTarget, Producer, SourceInput, SupersessionError, Tables, VerticalRef,
    Vintage, check_support_resolution, encode, load, refuse_plot_recovery,
    validate_vintage_supersession,
};

const FX_FUZZED_COUNTY: &[u8] = include_bytes!("fixtures/fuzz/fuzzed_county.json");
const FX_FUZZED_GRID: &[u8] = include_bytes!("fixtures/fuzz/fuzzed_grid.json");
const FX_PLOT: &[u8] = include_bytes!("fixtures/fuzz/plot.json");
const FX_LF2024: &[u8] = include_bytes!("fixtures/fuzz/manifest_lf2024.json");
const FX_LF2025: &[u8] = include_bytes!("fixtures/fuzz/manifest_lf2025.json");

fn parse_hex32(hex: &str) -> [u8; 32] {
    Digest32::from_hex_full(hex).expect("valid 64-hex").0
}

fn fuzzed_county() -> SpatialSupport {
    let v: Value = canonical::decode(FX_FUZZED_COUNTY).expect("fuzzed_county.json");
    let coarse = v.get("coarse").unwrap();
    let fips = String::from_value_ref(coarse.get("fips").unwrap());
    let radius = u32_of(v.get("radius_m").unwrap());
    let swap = u32_of(v.get("swap_probability_ppm").unwrap());
    SpatialSupport::fuzzed_point(
        CoarseSupport::County(Fips::new(&fips).unwrap()),
        None,
        radius,
        swap,
    )
    .expect("construct fuzzed_county")
}

fn fuzzed_grid() -> SpatialSupport {
    let v: Value = canonical::decode(FX_FUZZED_GRID).expect("fuzzed_grid.json");
    let coarse = v.get("coarse").unwrap();
    let gid = GridId::new(String::from_value_ref(coarse.get("grid").unwrap())).unwrap();
    let cell = u32_of(coarse.get("cell").unwrap());
    let side_m = u32_of(coarse.get("side_m").unwrap());
    let radius = u32_of(v.get("radius_m").unwrap());
    let swap = u32_of(v.get("swap_probability_ppm").unwrap());
    let spec = GridSpec {
        id: gid.clone(),
        side_m,
    };
    SpatialSupport::fuzzed_point(CoarseSupport::grid(&spec, cell), Some(&spec), radius, swap)
        .expect("construct fuzzed_grid")
}

trait StrRef {
    fn from_value_ref(v: &Value) -> String;
}

impl StrRef for String {
    fn from_value_ref(v: &Value) -> String {
        match v {
            Value::Str(s) => s.clone(),
            other => panic!("expected Str, got {other:?}"),
        }
    }
}

fn u32_of(v: &Value) -> u32 {
    match v {
        Value::Int(n) => u32::try_from(*n).expect("u32"),
        other => panic!("expected Int, got {other:?}"),
    }
}

fn manifest_from_fixture(bytes: &[u8]) -> LandbaseManifest {
    let v: Value = canonical::decode(bytes).expect("manifest fixture");
    let crs = String::from_value_ref(v.get("crs").unwrap());
    let cell_m = u16::try_from(u32_of(v.get("cell_m").unwrap())).unwrap();
    let tile_cells = u32_of(v.get("tile_cells").unwrap());
    let year = u16::try_from(u32_of(v.get("year").unwrap())).unwrap();
    let edition = String::from_value_ref(v.get("edition").unwrap());
    let source = SourceRef(Digest32(parse_hex32(&String::from_value_ref(
        v.get("source_hex").unwrap(),
    ))));
    let sha256 = Sha256(parse_hex32(&String::from_value_ref(
        v.get("sha256_hex").unwrap(),
    )));
    LandbaseManifest {
        crs: CrsCode(crs),
        vertical_ref: VerticalRef {
            datum: "NAVD88".to_owned(),
            units: "m".to_owned(),
            epoch: None,
        },
        metric: LocalMetricSpec {
            max_scale_anisotropy_ppm: 100,
            max_tile_convergence_var_ddeg: 5,
            slope_err_permille: 0,
        },
        cell_m,
        tile_cells,
        terrain_subgrid_m: None,
        convergence: vec![(TileId { y: 0, x: 0 }, 0)],
        inputs: vec![SourceInput {
            source,
            sha256,
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage { year, edition },
        }],
        producer: Producer::FforestGeo {
            version: "0.1.0".to_owned(),
        },
        grid_origin_mm: [0, 0],
        transforms: vec![Digest32([0x44; 32])],
        tolerances: [10, 5, 100, 250],
        horizon_start: ForestTime::from_micros(1_767_225_600_000_000),
    }
}

fn assert_p8_roundtrip(r: &Refusal) {
    let bytes = canonical::to_bytes(r).expect("encode refusal P-8");
    let back: Refusal = canonical::from_bytes(&bytes).expect("decode refusal P-8");
    assert_eq!(&back, r);
}

fn sample_cell() -> CellId {
    CellId {
        tile: TileId { y: 0, x: 0 },
        row: 12,
        col: 34,
    }
}

#[test]
fn fuzzed_point_below_radius_refused() {
    let county = fuzzed_county();
    let targets = [
        SpatialSupport::Stand(StandId::new("S-0001").unwrap()),
        SpatialSupport::Cell(sample_cell()),
        SpatialSupport::Parcel(ParcelId::new("P-001").unwrap()),
        SpatialSupport::Unit(UnitId(1)),
        SpatialSupport::Smz(SmzId::new("Z-1").unwrap()),
    ];
    for t in &targets {
        let err = check_support_resolution(&county, t).unwrap_err();
        assert_eq!(err.code(), REF_120);
        assert_eq!(err.exit(), ExitCode(3));
        assert!(
            err.fix_hint().contains("County 48403"),
            "hint={}",
            err.fix_hint()
        );
        assert_p8_roundtrip(&err);
    }

    let grid = fuzzed_grid();
    let err = check_support_resolution(&grid, &SpatialSupport::Cell(sample_cell())).unwrap_err();
    assert_eq!(err.code(), REF_120);
    assert_eq!(err.exit(), ExitCode(3));
    assert!(
        err.fix_hint().contains("grid fia-2km-v1 cell 7"),
        "hint={}",
        err.fix_hint()
    );
    assert_p8_roundtrip(&err);
}

#[test]
fn fuzzed_point_to_own_coarse_support_passes() {
    let county = fuzzed_county();
    let grid = fuzzed_grid();
    let region = SpatialSupport::Region(RegionId::new("tx-la-west").unwrap());

    assert!(
        check_support_resolution(
            &county,
            &SpatialSupport::County(Fips::new("48403").unwrap())
        )
        .is_ok()
    );
    assert!(check_support_resolution(&grid, &grid).is_ok());
    assert!(check_support_resolution(&county, &SpatialSupport::NonSpatial).is_ok());
    assert!(check_support_resolution(&grid, &SpatialSupport::NonSpatial).is_ok());
    assert!(check_support_resolution(&county, &region).is_ok());
    assert!(check_support_resolution(&grid, &region).is_ok());

    let other_county = SpatialSupport::County(Fips::new("48405").unwrap());
    let err = check_support_resolution(&county, &other_county).unwrap_err();
    assert_eq!(err.code(), REF_120);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn non_fuzzed_support_not_guarded() {
    let from = SpatialSupport::Stand(StandId::new("S-0001").unwrap());
    let to = SpatialSupport::Cell(sample_cell());
    assert!(check_support_resolution(&from, &to).is_ok());
}

#[test]
fn plot_to_imagery_or_parcel_match_refused() {
    let targets = [
        PlotJoinTarget::Imagery,
        PlotJoinTarget::Lidar,
        PlotJoinTarget::Pixel(sample_cell()),
        PlotJoinTarget::Parcel(ParcelId::new("P-001").unwrap()),
        PlotJoinTarget::Stand(StandId::new("S-0001").unwrap()),
    ];
    for t in targets {
        let err = refuse_plot_recovery(t);
        assert_eq!(err.code(), REF_252);
        assert_eq!(err.exit(), ExitCode(7));
        assert_p8_roundtrip(&err);
    }
}

#[test]
fn plot_recovery_never_120() {
    for t in [
        PlotJoinTarget::Imagery,
        PlotJoinTarget::Lidar,
        PlotJoinTarget::Pixel(sample_cell()),
        PlotJoinTarget::Parcel(ParcelId::new("P-001").unwrap()),
        PlotJoinTarget::Stand(StandId::new("S-0001").unwrap()),
    ] {
        let err = refuse_plot_recovery(t);
        assert_ne!(err.code(), REF_120);
        assert_eq!(err.code(), REF_252);
        assert_eq!(err.exit(), ExitCode(7));
    }
}

#[test]
fn sub_fuzz_never_252() {
    let county = fuzzed_county();
    let grid = fuzzed_grid();
    for from in [&county, &grid] {
        for to in [
            SpatialSupport::Cell(sample_cell()),
            SpatialSupport::Stand(StandId::new("S-0001").unwrap()),
            SpatialSupport::Parcel(ParcelId::new("P-001").unwrap()),
            SpatialSupport::Unit(UnitId(1)),
            SpatialSupport::Smz(SmzId::new("Z-1").unwrap()),
            SpatialSupport::County(Fips::new("48405").unwrap()),
        ] {
            let err = check_support_resolution(from, &to).unwrap_err();
            assert_ne!(err.code(), REF_252);
            assert_eq!(err.code(), REF_120);
        }
    }
}

#[test]
fn plot_refusal_carries_no_protected_token() {
    let pv: Value = canonical::decode(FX_PLOT).expect("plot.json");
    let syn_plot = PlotId::new(String::from_value_ref(pv.get("plot_id").unwrap())).unwrap();
    assert_eq!(syn_plot.as_str(), "PLT-SYN-0001");

    let parcel_ref = refuse_plot_recovery(PlotJoinTarget::Parcel(
        ParcelId::new("SECRET-PARCEL-999").unwrap(),
    ));
    let parcel_json = String::from_utf8(canonical::to_bytes(&parcel_ref).unwrap()).unwrap();
    assert!(!parcel_json.contains("SECRET-PARCEL-999"), "{parcel_json}");
    assert!(!parcel_json.contains("PLT-SYN-0001"), "{parcel_json}");
    assert!(parcel_json.contains("parcel"), "{parcel_json}");

    let pixel_ref = refuse_plot_recovery(PlotJoinTarget::Pixel(CellId {
        tile: TileId { y: 98123, x: 45678 },
        row: 543,
        col: 210,
    }));
    let pixel_json = String::from_utf8(canonical::to_bytes(&pixel_ref).unwrap()).unwrap();
    for tok in ["98123", "45678", "543", "210", "PLT-SYN-0001"] {
        assert!(!pixel_json.contains(tok), "leaked {tok} in {pixel_json}");
    }
    assert!(pixel_json.contains("pixel"), "{pixel_json}");

    let stand_ref = refuse_plot_recovery(PlotJoinTarget::Stand(
        StandId::new("PRIVATE-STAND-77").unwrap(),
    ));
    let stand_json = String::from_utf8(canonical::to_bytes(&stand_ref).unwrap()).unwrap();
    assert!(!stand_json.contains("PRIVATE-STAND-77"), "{stand_json}");
}

#[test]
fn atoms_refused_resolution_is_unknown_no_evidence() {
    let from = fuzzed_county();
    let to = SpatialSupport::Cell(sample_cell());
    let atoms_view: Known<Vec<(CellId, u16, u32)>> = match check_support_resolution(&from, &to) {
        Ok(()) => Known::Is(Vec::new()),
        Err(_) => Known::Unknown(UnknownWhy::NoEvidence),
    };
    assert_eq!(atoms_view, Known::Unknown(UnknownWhy::NoEvidence));
    assert_ne!(atoms_view, Known::Unknown(UnknownWhy::NoCrosswalkRow));

    let resolve_support = check_support_resolution(&from, &to).map(|()| Vec::<(CellId, u16, u32)>::new());
    let err = resolve_support.unwrap_err();
    assert_eq!(err.code(), REF_120);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn refusal_fix_texts() {
    let r120 =
        check_support_resolution(&fuzzed_county(), &SpatialSupport::Cell(sample_cell()))
            .unwrap_err();
    let hint120 = r120.fix_hint().to_ascii_lowercase();
    assert!(
        hint120.contains("aggregate") && hint120.contains("coarse support"),
        "hint120={}",
        r120.fix_hint()
    );

    let r252 = refuse_plot_recovery(PlotJoinTarget::Imagery);
    assert_eq!(
        r252.fix_hint(),
        "null / aggregate to analog stand or county; drop `PLT_CN` join"
    );
}

#[test]
fn vintage_change_supersedes() {
    let m24 = manifest_from_fixture(FX_LF2024);
    let m25 = manifest_from_fixture(FX_LF2025);
    let a24 = LandbaseArtifact {
        manifest: m24.clone(),
        tables: Tables::empty(),
        amendment: None,
    };
    let a25 = LandbaseArtifact {
        manifest: m25.clone(),
        tables: Tables::empty(),
        amendment: None,
    };
    let s24 = encode(&a24).expect("encode 2024");
    let s24_again = encode(&a24).expect("encode 2024 again");
    assert_eq!(s24.id, s24_again.id);
    assert_eq!(s24.bytes, s24_again.bytes);
    let s25 = encode(&a25).expect("encode 2025");
    assert_ne!(s24.id, s25.id);

    // Load both through safe loader verifying root equality.
    assert_eq!(load(&s24.bytes, &s24.id).unwrap().id(), &s24.id);
    assert_eq!(load(&s25.bytes, &s25.id).unwrap().id(), &s25.id);

    let ok_amend = LandbaseAmendment {
        base: s24.id,
        ops: vec![AmendOp::ReplaceSource(m25.inputs[0].clone())],
        result: s25.id,
    };
    assert!(validate_vintage_supersession(&m24, &s24.id, &ok_amend, &s25.id).is_ok());

    // No-op ReplaceSource (unchanged vintage and sha256) rejected.
    let noop_amend = LandbaseAmendment {
        base: s24.id,
        ops: vec![AmendOp::ReplaceSource(m24.inputs[0].clone())],
        result: s25.id,
    };
    assert_eq!(
        validate_vintage_supersession(&m24, &s24.id, &noop_amend, &s25.id),
        Err(SupersessionError::SourceUnchanged)
    );

    // Same id rejected.
    let same_id = LandbaseAmendment {
        base: s24.id,
        ops: vec![AmendOp::ReplaceSource(m25.inputs[0].clone())],
        result: s24.id,
    };
    assert_eq!(
        validate_vintage_supersession(&m24, &s24.id, &same_id, &s24.id),
        Err(SupersessionError::SameId)
    );

    // Different SourceRef rejected.
    let mut wrong_src = m25.inputs[0].clone();
    wrong_src.source = SourceRef(Digest32([0xbb; 32]));
    let bad_src_amend = LandbaseAmendment {
        base: s24.id,
        ops: vec![AmendOp::ReplaceSource(wrong_src)],
        result: s25.id,
    };
    assert_eq!(
        validate_vintage_supersession(&m24, &s24.id, &bad_src_amend, &s25.id),
        Err(SupersessionError::SourceNotInBase)
    );
}

#[test]
fn landbase_id_covers_every_input_field() {
    let base_m = manifest_from_fixture(FX_LF2024);
    let id_of = |m: LandbaseManifest| {
        encode(&LandbaseArtifact {
            manifest: m,
            tables: Tables::empty(),
            amendment: None,
        })
        .unwrap()
        .id
    };
    let id0 = id_of(base_m.clone());

    let mut m_year = base_m.clone();
    m_year.inputs[0].vintage.year = 2025;
    assert_ne!(id_of(m_year), id0);

    let mut m_ed = base_m.clone();
    m_ed.inputs[0].vintage.edition = "LF 2024 rev B".to_owned();
    assert_ne!(id_of(m_ed), id0);

    let mut m_sha = base_m.clone();
    m_sha.inputs[0].sha256.0[0] ^= 0x01;
    assert_ne!(id_of(m_sha), id0);

    let mut m_tier = base_m.clone();
    m_tier.inputs[0].tier = LicenceTier::T2OpenAttribution {
        licence_id: "CC-BY-4.0".to_owned(),
        required_notice: "Credit source".to_owned(),
        change_note_required: false,
    };
    assert_ne!(id_of(m_tier), id0);

    // Two distinct inputs: sorted encodes ok; reversed order is rejected with REF_130.
    let mut in_a = base_m.inputs[0].clone();
    in_a.source = SourceRef(Digest32([0x01; 32]));
    let mut in_b = base_m.inputs[0].clone();
    in_b.source = SourceRef(Digest32([0x02; 32]));

    let mut sorted_m = base_m.clone();
    sorted_m.inputs = vec![in_a.clone(), in_b.clone()];
    let _ = id_of(sorted_m);

    let mut unsorted_m = base_m;
    unsorted_m.inputs = vec![in_b, in_a];
    let err = encode(&LandbaseArtifact {
        manifest: unsorted_m,
        tables: Tables::empty(),
        amendment: None,
    })
    .unwrap_err();
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit(), ExitCode(8));
}

#[test]
fn landbase_id_in_seed_cut_certificate() {
    struct StubSeed {
        landbase: LandbaseId,
        family: Digest32,
        condition: u8,
    }
    struct StubCut {
        id: Digest32,
        as_of: ForestTime,
        landbase: LandbaseId,
        events: Digest32,
    }
    struct StubCert {
        policy: Digest32,
        problem: Digest32,
        landbase: LandbaseId,
        belief: Digest32,
    }
    impl BindsLandbase for StubSeed {
        fn landbase(&self) -> &LandbaseId {
            &self.landbase
        }
    }
    impl BindsLandbase for StubCut {
        fn landbase(&self) -> &LandbaseId {
            &self.landbase
        }
    }
    impl BindsLandbase for StubCert {
        fn landbase(&self) -> &LandbaseId {
            &self.landbase
        }
    }
    let digest_seed = |s: &StubSeed| {
        let mut buf = Vec::new();
        buf.extend_from_slice(&s.landbase.0.0);
        buf.extend_from_slice(&s.family.0);
        buf.push(s.condition);
        Digest32::derive("fforest-test/bd124/seed", &buf)
    };
    let digest_cut = |c: &StubCut| {
        let mut buf = Vec::new();
        buf.extend_from_slice(&c.id.0);
        buf.extend_from_slice(&c.as_of.as_micros().to_le_bytes());
        buf.extend_from_slice(&c.landbase.0.0);
        buf.extend_from_slice(&c.events.0);
        Digest32::derive("fforest-test/bd124/cut", &buf)
    };
    let digest_cert = |c: &StubCert| {
        let mut buf = Vec::new();
        buf.extend_from_slice(&c.policy.0);
        buf.extend_from_slice(&c.problem.0);
        buf.extend_from_slice(&c.landbase.0.0);
        buf.extend_from_slice(&c.belief.0);
        Digest32::derive("fforest-test/bd124/cert", &buf)
    };

    let id_2024 = encode(&LandbaseArtifact {
        manifest: manifest_from_fixture(FX_LF2024),
        tables: Tables::empty(),
        amendment: None,
    })
    .unwrap()
    .id;
    let id_2025 = encode(&LandbaseArtifact {
        manifest: manifest_from_fixture(FX_LF2025),
        tables: Tables::empty(),
        amendment: None,
    })
    .unwrap()
    .id;

    let s1 = StubSeed {
        landbase: id_2024,
        family: Digest32([1; 32]),
        condition: 0,
    };
    let s2 = StubSeed {
        landbase: id_2025,
        family: Digest32([1; 32]),
        condition: 0,
    };
    assert_eq!(s1.landbase(), &id_2024);
    assert_eq!(s2.landbase(), &id_2025);
    assert_ne!(digest_seed(&s1), digest_seed(&s2));

    let c1 = StubCut {
        id: Digest32([2; 32]),
        as_of: ForestTime::from_micros(1_000),
        landbase: id_2024,
        events: Digest32([3; 32]),
    };
    let c2 = StubCut {
        id: Digest32([2; 32]),
        as_of: ForestTime::from_micros(1_000),
        landbase: id_2025,
        events: Digest32([3; 32]),
    };
    assert_eq!(c1.landbase(), &id_2024);
    assert_eq!(c2.landbase(), &id_2025);
    assert_ne!(digest_cut(&c1), digest_cut(&c2));

    let p1 = StubCert {
        policy: Digest32([4; 32]),
        problem: Digest32([5; 32]),
        landbase: id_2024,
        belief: Digest32([6; 32]),
    };
    let p2 = StubCert {
        policy: Digest32([4; 32]),
        problem: Digest32([5; 32]),
        landbase: id_2025,
        belief: Digest32([6; 32]),
    };
    assert_eq!(p1.landbase(), &id_2024);
    assert_eq!(p2.landbase(), &id_2025);
    assert_ne!(digest_cert(&p1), digest_cert(&p2));
}

#[test]
fn no_geometry_reader_in_public_api() {
    // INV-LB-5 fourth witness (B3D-WP-04-32): syn-free, fs-free scan of all `pub` item headers
    // in fforest-landbase/src confirms zero shp/shx/dbf/prj/wkb/wkt/tiff/cog/gpkg/las readers.
    let sources: [(&str, &str); 15] = [
        ("src/lib.rs", include_str!("../src/lib.rs")),
        ("src/amend.rs", include_str!("../src/amend.rs")),
        ("src/amend/toml_codec.rs", include_str!("../src/amend/toml_codec.rs")),
        ("src/coverage.rs", include_str!("../src/coverage.rs")),
        ("src/coverage/reconcile.rs", include_str!("../src/coverage/reconcile.rs")),
        ("src/coverage/topology.rs", include_str!("../src/coverage/topology.rs")),
        ("src/manifest.rs", include_str!("../src/manifest.rs")),
        ("src/manifest/codec.rs", include_str!("../src/manifest/codec.rs")),
        ("src/manifest/loader.rs", include_str!("../src/manifest/loader.rs")),
        ("src/terrain.rs", include_str!("../src/terrain.rs")),
        ("src/terrain/trig.rs", include_str!("../src/terrain/trig.rs")),
        ("src/network/mod.rs", include_str!("../src/network/mod.rs")),
        ("src/network/compile.rs", include_str!("../src/network/compile.rs")),
        ("src/network/record.rs", include_str!("../src/network/record.rs")),
        ("src/network/search.rs", include_str!("../src/network/search.rs")),
    ];
    let forbidden = [
        "shapefile",
        "geotiff",
        "geopackage",
        "shp",
        "shx",
        "dbf",
        "prj",
        "wkb",
        "wkt",
        "tiff",
        "cog",
        "gpkg",
        "las",
        "laz",
        "gdal",
        "proj",
    ];
    for (file, body) in sources {
        for (line_no, line) in body.lines().enumerate() {
            let trimmed = line.trim_start();
            if !(trimmed.starts_with("pub fn ")
                || trimmed.starts_with("pub struct ")
                || trimmed.starts_with("pub enum ")
                || trimmed.starts_with("pub trait "))
            {
                continue;
            }
            let tokens: Vec<String> = trimmed
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|s| !s.is_empty())
                .map(str::to_ascii_lowercase)
                .collect();
            for pat in forbidden {
                assert!(
                    !tokens.iter().any(|t| t == pat),
                    "forbidden geometry token `{pat}` in public item {file}:{}: {trimmed}",
                    line_no + 1
                );
            }
        }
    }
}

fn next_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn gen_support(rng: &mut u64) -> SpatialSupport {
    let fips_pool = ["48403", "48405", "22085"];
    let grid_pool = ["fia-2km-v1", "fia-5km-v1"];
    match next_u64(rng) % 12 {
        0 => SpatialSupport::Cell(CellId {
            tile: TileId {
                y: (next_u64(rng) % 3) as i32,
                x: (next_u64(rng) % 3) as i32,
            },
            row: (next_u64(rng) % 64) as u16,
            col: (next_u64(rng) % 64) as u16,
        }),
        1 => SpatialSupport::Stand(StandId::new(format!("S{}", next_u64(rng) % 4)).unwrap()),
        2 => SpatialSupport::Unit(UnitId((next_u64(rng) % 4) as u32)),
        3 => SpatialSupport::Parcel(ParcelId::new(format!("P{}", next_u64(rng) % 4)).unwrap()),
        4 => SpatialSupport::Smz(SmzId::new(format!("Z{}", next_u64(rng) % 4)).unwrap()),
        5 => {
            SpatialSupport::Ownership(OwnershipId::new(format!("O{}", next_u64(rng) % 3)).unwrap())
        }
        6 => SpatialSupport::Basket(BasketId::new(format!("B{}", next_u64(rng) % 3)).unwrap()),
        7 => SpatialSupport::County(
            Fips::new(fips_pool[(next_u64(rng) % 3) as usize]).unwrap(),
        ),
        8 => SpatialSupport::Region(RegionId::new(format!("R{}", next_u64(rng) % 3)).unwrap()),
        9 => SpatialSupport::NonSpatial,
        10 => {
            if (next_u64(rng) & 1) == 0 {
                let f = Fips::new(fips_pool[(next_u64(rng) % 3) as usize]).unwrap();
                let swap = if (next_u64(rng) & 1) == 0 { 200_000 } else { 0 };
                SpatialSupport::FuzzedPoint(
                    FuzzedPoint::new(CoarseSupport::County(f), None, 1609, swap).unwrap(),
                )
            } else {
                let gname = grid_pool[(next_u64(rng) % 2) as usize];
                let side_m = if (next_u64(rng) & 1) == 0 { 2000 } else { 5000 };
                let spec = GridSpec {
                    id: GridId::new(gname).unwrap(),
                    side_m,
                };
                let cell = (next_u64(rng) % 3) as u32;
                SpatialSupport::FuzzedPoint(
                    FuzzedPoint::new(CoarseSupport::grid(&spec, cell), Some(&spec), 1609, 0)
                        .unwrap(),
                )
            }
        }
        _ => SpatialSupport::SealedWorld {
            family: FamilyDigest(Digest32([(next_u64(rng) % 3) as u8; 32])),
            draw: DrawId(Digest32([(next_u64(rng) % 3) as u8; 32])),
        },
    }
}

fn oracle_bd043_allows(from: &SpatialSupport, to: &SpatialSupport) -> bool {
    let SpatialSupport::FuzzedPoint(point) = from else {
        return true;
    };
    match to {
        SpatialSupport::Region(_) | SpatialSupport::NonSpatial => true,
        SpatialSupport::County(c) => *point.coarse() == CoarseSupport::County(*c),
        SpatialSupport::FuzzedPoint(other) => {
            point.coarse() == other.coarse() && point.grid() == other.grid()
        }
        _ => false,
    }
}

#[test]
fn fuzz_guard_total() {
    let mut rng = 0xBD12_4000_0000_0002u64;
    for _ in 0..2_000 {
        let from = gen_support(&mut rng);
        let to = gen_support(&mut rng);
        let expected_ok = oracle_bd043_allows(&from, &to);
        let res = check_support_resolution(&from, &to);
        if expected_ok {
            assert!(res.is_ok(), "expected Ok for {from:?} -> {to:?}, got {res:?}");
        } else {
            let err = res.expect_err("expected REF_120");
            assert_eq!(err.code(), REF_120, "from={from:?} to={to:?}");
            assert_eq!(err.exit(), ExitCode(3));
        }
    }
}
