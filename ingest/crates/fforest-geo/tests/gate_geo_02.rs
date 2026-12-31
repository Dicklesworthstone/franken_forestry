#![forbid(unsafe_code)]
//! Integration & property tests for `BD-143` (`GATE-GEO-02` CRS parity, `B3D-WP-04-62/-65/-81/-111`).
//!
//! External `FF-ORA-PROJ` lab parity tests are explicitly `#[ignore]` when PROJ captures are
//! absent (never self-oracle fake-passed); self-consistent 10⁴-point round-trip, EPSG:1188
//! shift/metadata, vertical/horizontal admission & refusal separation (`132` vs `157`), testpit
//! rejection checks (`218`/`526`), and fresh-point property suites run unconditionally.

#[path = "gate_geo_02_support/mod.rs"]
mod gate_geo_02_support;

use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{ExitCode, REF_132, REF_157, REF_218, REF_526};
use fforest_geo::crs::{
    CompiledTransform, Direction, EpsgCode, INITIAL_CRS_TOML, Registry, VerticalSpec,
    admit_horizontal, admit_horizontal_raster, admit_vertical,
};
use fforest_geo::raster::{check_declared_vertical, open};
use gate_geo_02_support::{
    FIVE_CRSS, MAX_EPSG1188_SHIFT_MM, MAX_FWD_INV_ERR_MM, MAX_ROUND_TRIP_ERR_UM, POINTS_PER_CRS,
    build_measure_doc, encode_dem_geotiff, generate_crs_points, max_round_trip_um,
    measure_epsg1188, verify_proj_capture,
};

fn assert_rt_crs(code: &str) {
    let reg = Registry::load_initial().expect("initial CRS registry");
    let pts = generate_crs_points(&reg, code, code, POINTS_PER_CRS, 0);
    let max_um = max_round_trip_um(&reg, code, &pts);
    assert!(
        max_um <= MAX_ROUND_TRIP_ERR_UM,
        "{code} 10^4-point round-trip max {max_um:.6} µm > {MAX_ROUND_TRIP_ERR_UM} µm"
    );
}

#[test]
fn round_trip_within_1um_5070() {
    assert_rt_crs("EPSG:5070");
}

#[test]
fn round_trip_within_1um_3005() {
    assert_rt_crs("EPSG:3005");
}

#[test]
fn round_trip_within_1um_utm15n() {
    assert_rt_crs("EPSG:26915");
}

#[test]
fn round_trip_within_1um_utm16n() {
    assert_rt_crs("EPSG:26916");
}

#[test]
fn round_trip_within_1um_utm10n() {
    assert_rt_crs("EPSG:26910");
}

fn require_proj_capture_or_pending(tag: &str) {
    if std::env::var("FFOREST_GATE_GEO_02_ORACLE").is_err() {
        panic!("PENDING: FF-ORA-PROJ FMT-ORACLE-1 capture for {tag} is absent (never self-oracle)");
    }
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn forward_within_1mm_5070() {
    require_proj_capture_or_pending("forward-5070");
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn inverse_within_1mm_5070() {
    require_proj_capture_or_pending("inverse-5070");
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn forward_within_1mm_3005() {
    require_proj_capture_or_pending("forward-3005");
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn inverse_within_1mm_3005() {
    require_proj_capture_or_pending("inverse-3005");
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn forward_within_1mm_utm15n() {
    require_proj_capture_or_pending("forward-utm15n");
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn inverse_within_1mm_utm15n() {
    require_proj_capture_or_pending("inverse-utm15n");
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn forward_within_1mm_utm16n() {
    require_proj_capture_or_pending("forward-utm16n");
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn inverse_within_1mm_utm16n() {
    require_proj_capture_or_pending("inverse-utm16n");
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn forward_within_1mm_utm10n() {
    require_proj_capture_or_pending("forward-utm10n");
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn inverse_within_1mm_utm10n() {
    require_proj_capture_or_pending("inverse-utm10n");
}

#[test]
#[ignore = "requires FF-ORA-PROJ FMT-ORACLE-1 lab capture (FFOREST_GATE_GEO_02_ORACLE)"]
fn epsg1188_forward_inverse_chord_within_1mm() {
    require_proj_capture_or_pending("epsg1188");
}

#[test]
fn epsg1188_zero_translation_and_shift_under_0_11mm() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    let op = reg
        .find_operation("EPSG:4269", "EPSG:4326")
        .expect("EPSG:1188 registered")
        .0;
    assert_eq!(op.code, "EPSG:1188");
    assert_eq!(op.param("EPSG:8605").map(|p| p.as_f64()), Some(0.0));
    assert_eq!(op.param("EPSG:8606").map(|p| p.as_f64()), Some(0.0));
    assert_eq!(op.param("EPSG:8607").map(|p| p.as_f64()), Some(0.0));

    let pts1 = generate_crs_points(&reg, "EPSG:4269", "EPSG:1188", POINTS_PER_CRS, 0);
    let pts2 = generate_crs_points(&reg, "EPSG:4269", "EPSG:1188", POINTS_PER_CRS, 0);
    assert_eq!(pts1, pts2, "EPSG:1188 SeedRoot points must be byte-identical");

    let (max_shift_mm, max_rt_um) = measure_epsg1188(&reg, &pts1);
    assert!(
        max_shift_mm < MAX_EPSG1188_SHIFT_MM,
        "EPSG:1188 shift {max_shift_mm:.6} mm >= 0.11 mm"
    );
    assert!(
        max_rt_um <= MAX_ROUND_TRIP_ERR_UM,
        "EPSG:1188 round-trip {max_rt_um:.6} µm > 1 µm"
    );
}

#[test]
fn epsg1188_accuracy_is_metadata_only() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    let xf = CompiledTransform::plan(
        "gate_geo_02",
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new("EPSG:4326"),
        &reg,
    )
    .expect("plan 1188");
    assert_eq!(
        xf.receipt().steps,
        vec![("EPSG:1188".to_owned(), Direction::Forward, Some(4_000))]
    );
    // 4 m published accuracy is metadata only — round-trip stays <= 1 µm and positional_err_mm
    // never borrows 4000 mm from EPSG:1188!
    let back = xf
        .inverse_point(xf.transform_point([-94.5, 31.2]).expect("fwd"))
        .expect("inv");
    assert!(gate_geo_02_support::grs80_ecef_chord_m([-94.5, 31.2], back) * 1_000_000.0 <= 1.0);
    assert_ne!(
        fforest_geo::raster::terrain::positional_err_mm(None, [10_000, 10_000]),
        4_000
    );
}

#[test]
fn navd88_dem_read_admitted() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    let bytes = encode_dem_geotiff(5070, 5703, 9001);
    let tiff = open(&bytes).expect("open NAVD88 DEM");
    admit_horizontal_raster(&EpsgCode::new("EPSG:5070"), tiff.geokeys(), &reg)
        .expect("horizontal 5070 admitted");
    let navd = VerticalSpec {
        datum: "NAVD88".to_owned(),
        units: "m".to_owned(),
        epoch: None,
    };
    admit_vertical(&navd, &navd, &reg).expect("NAVD88 vertical admitted");
    check_declared_vertical(tiff.geokeys(), 5703, 9001).expect("GeoKey 5703/9001 matches");
    let band = tiff.read_window(0, 0, 0, 2, 2).expect("read DEM pixels");
    assert_eq!(band.len(), 4);
    assert_eq!(band.absent_count(), 0);
}

#[test]
fn cgvd2013_dem_read_admitted() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    let bytes = encode_dem_geotiff(3005, 6647, 9001);
    let tiff = open(&bytes).expect("open CGVD2013 DEM");
    admit_horizontal_raster(&EpsgCode::new("EPSG:3005"), tiff.geokeys(), &reg)
        .expect("horizontal 3005 admitted");
    let cgvd = VerticalSpec {
        datum: "CGVD2013".to_owned(),
        units: "m".to_owned(),
        epoch: Some("2010.0".to_owned()),
    };
    admit_vertical(&cgvd, &cgvd, &reg).expect("CGVD2013 vertical admitted");
    check_declared_vertical(tiff.geokeys(), 6647, 9001).expect("GeoKey 6647/9001 matches");
}

#[test]
fn unregistered_vertical_refuses_157() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    let navd = VerticalSpec {
        datum: "NAVD88".to_owned(),
        units: "m".to_owned(),
        epoch: None,
    };
    // 1. Unregistered vertical datum (NGVD29).
    let ngvd29 = VerticalSpec {
        datum: "NGVD29".to_owned(),
        units: "m".to_owned(),
        epoch: None,
    };
    let e1 = admit_vertical(&ngvd29, &navd, &reg).expect_err("NGVD29 -> 157");
    assert_eq!((e1.code(), e1.exit()), (REF_157, ExitCode(3)));

    // 2. Unit mismatch (ft instead of m).
    let ft = VerticalSpec {
        datum: "NAVD88".to_owned(),
        units: "ft".to_owned(),
        epoch: None,
    };
    let e2 = admit_vertical(&ft, &navd, &reg).expect_err("units mismatch -> 157");
    assert_eq!((e2.code(), e2.exit()), (REF_157, ExitCode(3)));

    // 3. Unregistered vertical transform (CGVD2013 source vs NAVD88 manifest).
    let cgvd = VerticalSpec {
        datum: "CGVD2013".to_owned(),
        units: "m".to_owned(),
        epoch: Some("2010.0".to_owned()),
    };
    let e3 = admit_vertical(&cgvd, &navd, &reg).expect_err("vertical transform -> 157");
    assert_eq!((e3.code(), e3.exit()), (REF_157, ExitCode(3)));
}

#[test]
fn unregistered_horizontal_refuses_132() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    for bad in [
        "EPSG:4267",
        "+proj=longlat +nadgrids=conus",
        "+proj=aea +lat_0=23 +lon_0=-96",
        "EPSG:999999",
    ] {
        let e = admit_horizontal(&EpsgCode::new(bad), &reg).expect_err("must refuse 132");
        assert_eq!((e.code(), e.exit()), (REF_132, ExitCode(3)), "input={bad}");
    }
    let no_ops = INITIAL_CRS_TOML
        .split("[[operation]]")
        .next()
        .expect("prefix");
    let reg_no_ops = Registry::parse_toml("no_ops.toml", no_ops.as_bytes()).expect("parse");
    let e_tx = CompiledTransform::plan(
        "s",
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new("EPSG:4326"),
        &reg_no_ops,
    )
    .expect_err("unregistered horizontal transform -> 132");
    assert_eq!((e_tx.code(), e_tx.exit()), (REF_132, ExitCode(3)));
}

#[test]
fn vertical_and_horizontal_codes_are_distinct() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    // Valid horizontal 5070 + bad vertical GeoKey (5702 NGVD29) -> strictly 157, never 132.
    let bad_v = encode_dem_geotiff(5070, 5702, 9001);
    let t_v = open(&bad_v).expect("open bad vertical DEM");
    admit_horizontal_raster(&EpsgCode::new("EPSG:5070"), t_v.geokeys(), &reg)
        .expect("horizontal valid");
    let ev = check_declared_vertical(t_v.geokeys(), 5703, 9001).expect_err("vertical must refuse");
    assert_eq!(ev.code(), REF_157);
    assert_ne!(ev.code(), REF_132);

    // Bad horizontal (4267) + valid vertical (5703 NAVD88) -> strictly 132, never 157.
    let bad_h = encode_dem_geotiff(4267, 5703, 9001);
    let t_h = open(&bad_h).expect("open bad horizontal DEM");
    check_declared_vertical(t_h.geokeys(), 5703, 9001).expect("vertical valid");
    let eh = admit_horizontal_raster(&EpsgCode::new("EPSG:5070"), t_h.geokeys(), &reg)
        .expect_err("horizontal must refuse");
    assert_eq!(eh.code(), REF_132);
    assert_ne!(eh.code(), REF_157);
}

#[test]
fn vertical_epoch_rule_157() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    let cgvd_ok = VerticalSpec {
        datum: "CGVD2013".to_owned(),
        units: "m".to_owned(),
        epoch: Some("2010.0".to_owned()),
    };
    let navd_ok = VerticalSpec {
        datum: "NAVD88".to_owned(),
        units: "m".to_owned(),
        epoch: None,
    };
    // CGVD2013 missing epoch -> 157
    let e_miss = admit_vertical(
        &VerticalSpec {
            datum: "CGVD2013".to_owned(),
            units: "m".to_owned(),
            epoch: None,
        },
        &cgvd_ok,
        &reg,
    )
    .expect_err("missing epoch");
    assert_eq!(e_miss.code(), REF_157);

    // NAVD88 with extra epoch -> 157
    let e_extra = admit_vertical(
        &VerticalSpec {
            datum: "NAVD88".to_owned(),
            units: "m".to_owned(),
            epoch: Some("2010.0".to_owned()),
        },
        &navd_ok,
        &reg,
    )
    .expect_err("extra epoch");
    assert_eq!(e_extra.code(), REF_157);

    // CGVD2013 wrong epoch -> 157
    let e_wrong = admit_vertical(
        &VerticalSpec {
            datum: "CGVD2013".to_owned(),
            units: "m".to_owned(),
            epoch: Some("2020.0".to_owned()),
        },
        &cgvd_ok,
        &reg,
    )
    .expect_err("wrong epoch");
    assert_eq!(e_wrong.code(), REF_157);

    // GeoKey units mismatch (9003 US survey foot vs 9001 m) -> 157
    let bad_units_tif = encode_dem_geotiff(5070, 5703, 9003);
    let t = open(&bad_units_tif).expect("open");
    let e_gk = check_declared_vertical(t.geokeys(), 5703, 9001).expect_err("units mismatch");
    assert_eq!(e_gk.code(), REF_157);
}

#[test]
fn oracle_captures_pass_testpit() {
    let pinned_sha = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let out_digest = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    // Valid capture verifies and produces FMT-ORACLE-1 id.
    let valid_doc = obj([
        ("oracle_row", Value::str("FF-ORA-PROJ")),
        ("outputs", Value::str(out_digest)),
        ("tool_sha256", Value::str(pinned_sha)),
    ]);
    let valid_bytes = canonical::encode(&valid_doc).expect("p8");
    let id = verify_proj_capture(&valid_bytes, pinned_sha, out_digest).expect("valid capture");
    assert_eq!(id, Digest32::derive("FMT-ORACLE-1", &valid_bytes));

    // Self-oracle capture refused with exit 8 (REF_218).
    let self_doc = obj([
        ("oracle_row", Value::str("fforest-geo-self")),
        ("outputs", Value::str(out_digest)),
        ("tool_sha256", Value::str(pinned_sha)),
    ]);
    let e_self = verify_proj_capture(&canonical::encode(&self_doc).unwrap(), pinned_sha, out_digest)
        .expect_err("self-oracle refused");
    assert_eq!((e_self.code(), e_self.exit()), (REF_218, ExitCode(8)));

    // Output digest mismatch refused with REF_218 (exit 8).
    let e_out = verify_proj_capture(
        &valid_bytes,
        pinned_sha,
        "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
    )
    .expect_err("output mismatch refused");
    assert_eq!((e_out.code(), e_out.exit()), (REF_218, ExitCode(8)));

    // Tool SHA-256 mismatch against FF-ORA-PROJ pin refused with REF_526 (exit 6).
    let e_pin = verify_proj_capture(
        &valid_bytes,
        "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
        out_digest,
    )
    .expect_err("unpinned tool sha refused 526");
    assert_eq!((e_pin.code(), e_pin.exit()), (REF_526, ExitCode(6)));
}

#[test]
fn points_from_seed_root() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    for &(_, code) in &FIVE_CRSS {
        let row = reg.get_crs(code).expect("row");
        let [s, w, n, e] = row.area_of_use_deg;
        let pts1 = generate_crs_points(&reg, code, code, POINTS_PER_CRS, 0);
        let pts2 = generate_crs_points(&reg, code, code, POINTS_PER_CRS, 0);
        assert_eq!(pts1.len(), POINTS_PER_CRS);
        assert_eq!(pts1, pts2, "SeedRoot points for {code} must be byte-identical");
        for &[lon, lat] in &pts1 {
            assert!(
                lon >= w && lon <= e && lat >= s && lat <= n,
                "{code} point ({lon}, {lat}) outside area_of_use [{s}, {w}, {n}, {e}]"
            );
        }
    }
}

#[test]
fn record_binds_crs_registry_digest() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    let reg_again = Registry::parse_toml("registries/crs.toml", INITIAL_CRS_TOML.as_bytes())
        .expect("reparse");
    assert_eq!(reg.digest(), reg_again.digest());
    let doc_bytes = build_measure_doc(&reg.digest().to_hex(), &[], &[], false);
    let val = canonical::decode(&doc_bytes).expect("decode measure");
    let Value::Array(results) = val.get("results").expect("results") else {
        panic!("results array");
    };
    let Value::Array(first) = &results[0] else {
        panic!("first result row");
    };
    assert_eq!(first[0], Value::str("crs_registry_digest"));
    assert_eq!(first[1], Value::str(reg.digest().to_hex()));
    assert_eq!(first[2], Value::Bool(true));
}

#[test]
fn measurement_document_shape() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    let pending_doc = build_measure_doc(
        &reg.digest().to_hex(),
        &[("roundtrip_5070_um", "0.0001".to_owned(), true)],
        &[
            ("vertical_ngvd29", Some("FFOREST-REF-157"), Some("FFOREST-REF-157"), 3, "00"),
            ("horizontal_nad27", Some("FFOREST-REF-132"), Some("FFOREST-REF-132"), 3, "00"),
        ],
        false,
    );
    let val = canonical::decode(&pending_doc).expect("decode pending");
    assert_eq!(val.get("synthetic"), Some(&Value::Bool(false)));
    assert_eq!(val.get("n_eff"), Some(&Value::Null));
    assert_eq!(val.get("verdict"), Some(&Value::str("Pending")));

    assert_eq!(MAX_FWD_INV_ERR_MM, 1.0);
    let full_doc = build_measure_doc(&reg.digest().to_hex(), &[], &[], true);
    let Value::Object(entries) = canonical::decode(&full_doc).expect("decode full") else {
        panic!("expected object");
    };
    let keys: Vec<&str> = entries.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        keys,
        vec!["controls", "inputs", "n", "n_eff", "results", "synthetic", "thresholds"]
    );
}

#[test]
fn regressions_replay() {
    let raw = include_bytes!("fixtures/gate_geo_02/regressions/index.json");
    let val = canonical::decode(raw).expect("regressions/index.json canonical P-8");
    let Value::Array(entries) = val else {
        panic!("expected P-8 array");
    };
    for entry in entries {
        assert!(entry.get("crs").and_then(Value::as_str).is_some());
    }
}

#[test]
fn fresh_points_round_trip() {
    let reg = Registry::load_initial().expect("initial CRS registry");
    for rep in 1u32..=4 {
        for &(_, code) in &FIVE_CRSS {
            let pts = generate_crs_points(&reg, code, code, 1_000, rep);
            let max_um = max_round_trip_um(&reg, code, &pts);
            assert!(
                max_um <= MAX_ROUND_TRIP_ERR_UM,
                "rep {rep} {code} fresh round-trip max {max_um:.6} µm > 1 µm"
            );
        }
    }
}
