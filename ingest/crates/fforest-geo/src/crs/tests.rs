use fforest_core::canonical;
use fforest_core::ids::Digest32;
use fforest_core::rand::{draw, seed_root};
use fforest_core::refusal::{ExitCode, REF_132, REF_157, REF_218};
use fforest_core::units::Ratio;

use crate::raster::{
    Band, GeoKeys, LayerKind, Layout, LevelInfo, Resample, Resampled, SampleKind, TargetGrid,
    resample,
};
use crate::vector::{CrsEvidence, CrsRows, Feature, Geometry, GeometryMm, Layer, Polygon, Ring};

use super::det_math::{
    det_asin, det_asinh, det_atan, det_atan2, det_atanh, det_cos, det_cosh, det_exp, det_ln,
    det_sin, det_sinh, det_tan,
};
use super::methods::{
    Albers9822, AlbersParams, Ellipsoid, Lcc2Sp9802, Lcc2SpParams, TmParams,
    TransverseMercator9807,
};
use super::{
    CompiledTransform, CrsKind, Direction, EpsgCode, INITIAL_CRS_TOML, RasterTransformMap,
    Registry, Stage4Counts, TransformReceipt, VerticalSpec, admit_horizontal,
    admit_horizontal_raster, admit_horizontal_vector, admit_vertical, is_valid_epsg_string,
    parse_decimal_ratio, parse_dms_exact_ratio, project_layer, quantize_mm, quantize_mm_direct,
    stage4_receipt_row,
};

/// Approximate local horizontal distance in metres on the GRS 1980 ellipsoid between two
/// geographic points `(lon1, lat1)` and `(lon2, lat2)` (accurate to < 1e-9 m for small offsets).
fn approx_geodesic_dist_m(p1: [f64; 2], p2: [f64; 2]) -> f64 {
    let a = 6_378_137.0_f64;
    let f = 1.0 / 298.257_222_101;
    let e2 = f * (2.0 - f);
    let phi = 0.5 * (p1[1] + p2[1]) * std::f64::consts::PI / 180.0;
    let dphi = (p2[1] - p1[1]) * std::f64::consts::PI / 180.0;
    let dlam = (p2[0] - p1[0]) * std::f64::consts::PI / 180.0;
    let s = det_sin(phi);
    let c = det_cos(phi);
    let w = (1.0 - e2 * s * s).sqrt();
    let nu = a / w;
    let rho = a * (1.0 - e2) / (w * w * w);
    let dn = rho * dphi;
    let de = nu * c * dlam;
    (dn * dn + de * de).sqrt()
}

// ----------------------------------------------------------------------------- Registry tests

#[test]
fn registry_loads_and_digest_is_stable() {
    let r1 = Registry::load_initial().expect("initial CRS registry loads");
    let r2 = Registry::load_initial().expect("second load");
    assert_eq!(r1.digest(), r2.digest());

    // Changing one parameter must change the FMT-CRS-1 registry digest.
    let mutated = INITIAL_CRS_TOML.replacen("value = \"45.5\"", "value = \"45.6\"", 1);
    assert_ne!(mutated, INITIAL_CRS_TOML);
    let r3 = Registry::parse_toml("registries/crs.toml", mutated.as_bytes()).expect("mutated loads");
    assert_ne!(r1.digest(), r3.digest());
}

#[test]
fn row_def_digest() {
    let r1 = Registry::load_initial().expect("initial");
    let row5070 = r1.get_crs("EPSG:5070").expect("5070");
    let d1 = row5070.def_digest();

    // Reorder keys inside [[crs]] and reorder [[crs.param]] tables; row def_digest must match!
    let reordered = r#"epsg_version = "11.016-test"
epsg_sha256 = "0000000000000000000000000000000000000000000000000000000000000000"

[[crs]]
units = "m"
area_of_use = ["24.41", "-124.79", "49.38", "-66.91"]
axis_order = "east,north"
method = "EPSG:9822"
ellipsoid_inv_f = "298.257222101"
ellipsoid_a = "6378137"
prime_meridian = "EPSG:8901"
datum = "EPSG:6269"
name = "NAD83 / Conus Albers"
kind = "projected"
code = "EPSG:5070"

[[crs.param]]
uom = "EPSG:9001"
value = "0"
name = "false_northing"
code = "EPSG:8827"

[[crs.param]]
uom = "EPSG:9001"
value = "0"
name = "false_easting"
code = "EPSG:8826"

[[crs.param]]
uom = "EPSG:9102"
value = "45.5"
name = "standard_parallel_2"
code = "EPSG:8824"

[[crs.param]]
uom = "EPSG:9102"
value = "29.5"
name = "standard_parallel_1"
code = "EPSG:8823"

[[crs.param]]
uom = "EPSG:9102"
value = "-96"
name = "central_meridian"
code = "EPSG:8822"

[[crs.param]]
uom = "EPSG:9102"
value = "23"
name = "latitude_of_origin"
code = "EPSG:8821"
"#;
    let r2 = Registry::parse_toml("reordered.toml", reordered.as_bytes()).expect("reordered loads");
    let row5070_reordered = r2.get_crs("EPSG:5070").expect("5070");
    assert_eq!(d1, row5070_reordered.def_digest());
}

#[test]
fn registry_initial_rows() {
    let reg = Registry::load_initial().expect("initial");
    // 2 geographic + 2 Albers + 10 NAD83 UTM + 10 WGS84 UTM + 2 vertical = 26 rows.
    assert_eq!(reg.crs_rows().len(), 26);
    assert_eq!(reg.operations().len(), 1);

    for code in ["EPSG:4269", "EPSG:4326", "EPSG:5070", "EPSG:3005", "EPSG:5703", "EPSG:6647"] {
        assert!(reg.get_crs_opt(code).is_some(), "missing {code}");
    }
    for z in 10..=19 {
        assert!(reg.get_crs_opt(&format!("EPSG:269{z}")).is_some());
        assert!(reg.get_crs_opt(&format!("EPSG:326{z}")).is_some());
    }

    assert_eq!(
        reg.get_crs("EPSG:5070").unwrap().method.as_deref(),
        Some("EPSG:9822")
    );
    assert_eq!(
        reg.get_crs("EPSG:3005").unwrap().method.as_deref(),
        Some("EPSG:9822")
    );
    assert_eq!(reg.get_crs("EPSG:5703").unwrap().epoch, None);
    assert_eq!(
        reg.get_crs("EPSG:6647").unwrap().epoch.as_deref(),
        Some("2010.0")
    );

    for row in reg.crs_rows() {
        assert!(is_valid_epsg_string(&row.code), "code {}", row.code);
        assert!(is_valid_epsg_string(&row.datum), "datum {}", row.datum);
        if let Some(ref pm) = row.prime_meridian {
            assert!(is_valid_epsg_string(pm));
        }
        if let Some(ref m) = row.method {
            assert!(is_valid_epsg_string(m));
        }
        assert!(row.units == "m" || row.units == "deg");
        for p in &row.params {
            assert!(is_valid_epsg_string(&p.code));
            assert!(is_valid_epsg_string(&p.uom));
        }
    }

    let op = reg.get_operation("EPSG:1188").expect("EPSG:1188");
    assert!(op.reversible);
    assert_eq!(op.source, "EPSG:4269");
    assert_eq!(op.target, "EPSG:4326");
    assert_eq!(op.accuracy_mm, 4000);
    assert!(is_valid_epsg_string(&op.code));
    assert!(is_valid_epsg_string(&op.source));
    assert!(is_valid_epsg_string(&op.target));
    assert!(is_valid_epsg_string(&op.method));
}

#[test]
fn registry_unknown_key_218() {
    // 1. Unknown key names file, row, and key.
    let bad_key = INITIAL_CRS_TOML.replacen(
        "units = \"deg\"",
        "units = \"deg\"\nsneaky_key = \"boom\"",
        1,
    );
    let err = Registry::parse_toml("crs.toml", bad_key.as_bytes()).unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit(), ExitCode(8));
    let loc = err.where_().as_str();
    assert!(loc.contains("crs.toml"), "locator missing file: {loc}");
    assert!(loc.contains("crs[0]"), "locator missing row: {loc}");
    assert!(loc.contains("sneaky_key"), "locator missing key: {loc}");

    // 2. Non-"EPSG:<n>" code.
    let bad_code = INITIAL_CRS_TOML.replacen("code = \"EPSG:4269\"", "code = \"4269\"", 1);
    let err = Registry::parse_toml("crs.toml", bad_code.as_bytes()).unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert!(err.where_().as_str().contains("code"));

    // 3. Bad kind.
    let bad_kind = INITIAL_CRS_TOML.replacen("kind = \"geographic2d\"", "kind = \"geocentric\"", 1);
    let err = Registry::parse_toml("crs.toml", bad_kind.as_bytes()).unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert!(err.where_().as_str().contains("kind"));

    // 4. Bad units (metres on geographic2d).
    let bad_units = INITIAL_CRS_TOML.replacen("units = \"deg\"", "units = \"m\"", 1);
    let err = Registry::parse_toml("crs.toml", bad_units.as_bytes()).unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert!(err.where_().as_str().contains("units"));
}

#[test]
fn code_without_row_132() {
    let reg = Registry::load_initial().expect("initial");
    let err = reg.get_crs("EPSG:3857").unwrap_err();
    assert_eq!(err.code(), REF_132);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn dms_params_exact_rational() {
    // Packed EPSG:9110 DMS vs decimal degrees: 29°30'00" == 29.5° exactly.
    assert_eq!(
        parse_dms_exact_ratio("29.30").unwrap(),
        parse_decimal_ratio("29.5").unwrap()
    );
    assert_eq!(
        parse_dms_exact_ratio("58.30").unwrap(),
        parse_decimal_ratio("58.5").unwrap()
    );
    assert_eq!(
        parse_dms_exact_ratio("-96.1530").unwrap(),
        Ratio::new(-11_551, 120).unwrap()
    );
    assert_eq!(
        parse_dms_exact_ratio("29:30:00").unwrap(),
        parse_decimal_ratio("29.5").unwrap()
    );
    assert_eq!(
        parse_dms_exact_ratio("29°30'00\"").unwrap(),
        parse_decimal_ratio("29.5").unwrap()
    );
    // Reject invalid minutes/seconds >= 60.
    assert!(parse_dms_exact_ratio("29.60").is_none());
    assert!(parse_dms_exact_ratio("29.3060").is_none());
}

#[test]
fn esri_method_table() {
    let reg = Registry::load_initial().expect("initial");
    assert_eq!(reg.esri_method("Albers").as_deref(), Some("EPSG:9822"));
    assert_eq!(
        reg.esri_method("Lambert_Conformal_Conic").as_deref(),
        Some("EPSG:9802")
    );
    assert_eq!(
        reg.esri_method("Transverse_Mercator").as_deref(),
        Some("EPSG:9807")
    );
    assert_eq!(reg.esri_method("Mercator_Auxiliary_Sphere"), None);

    // Real Registry serves BD-135's `.prj` exact-rational check directly!
    let prj_5070 = concat!(
        "PROJCS[\"NAD_1983_Contiguous_USA_Albers\",",
        "GEOGCS[\"GCS_North_American_1983\",",
        "DATUM[\"D_North_American_1983\",SPHEROID[\"GRS_1980\",6378137.0,298.257222101]],",
        "PRIMEM[\"Greenwich\",0.0],UNIT[\"Degree\",0.0174532925199433]],",
        "PROJECTION[\"Albers\"],",
        "PARAMETER[\"False_Easting\",0.0],",
        "PARAMETER[\"False_Northing\",0.0],",
        "PARAMETER[\"Central_Meridian\",-96.0],",
        "PARAMETER[\"Standard_Parallel_1\",29.5],",
        "PARAMETER[\"Standard_Parallel_2\",45.5],",
        "PARAMETER[\"Latitude_Of_Origin\",23.0],",
        "UNIT[\"Meter\",1.0]]"
    );
    let row = admit_horizontal_vector(
        &EpsgCode::new("EPSG:5070"),
        &CrsEvidence::Prj(prj_5070.to_owned()),
        &reg,
    )
    .expect("EPSG:5070 .prj matches Registry exactly");
    assert_eq!(row.code, "EPSG:5070");
}

// ----------------------------------------------------------------------------- Deterministic transcendentals & source scan

#[test]
fn det_transcendentals_reference() {
    // 1. Source scan: zero `mul_add` and zero platform libm calls in crs/{det_math,methods,mod,registry}.rs.
    let files = [
        ("det_math.rs", include_str!("det_math.rs")),
        ("methods.rs", include_str!("methods.rs")),
        ("mod.rs", include_str!("mod.rs")),
        ("registry.rs", include_str!("registry.rs")),
    ];
    let forbidden = [
        ".mul_add(",
        ".sin(",
        ".cos(",
        ".sin_cos(",
        ".tan(",
        ".atan(",
        ".atan2(",
        ".asin(",
        ".acos(",
        ".exp(",
        ".exp_m1(",
        ".ln(",
        ".sinh(",
        ".cosh(",
        ".tanh(",
        ".atanh(",
        ".asinh(",
        ".powf(",
    ];
    for (name, src) in files {
        for (line_idx, line) in src.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            for pat in forbidden {
                assert!(
                    !trimmed.contains(pat),
                    "forbidden FMA/libm pattern `{pat}` in {name}:{}",
                    line_idx + 1
                );
            }
        }
    }

    // 2. Exact mathematical identities, odd/even bit symmetry, and bit-stable repeatability.
    assert_eq!(det_exp(0.0).to_bits(), 1.0_f64.to_bits());
    assert_eq!(det_ln(1.0).to_bits(), 0.0_f64.to_bits());
    assert_eq!(det_sinh(0.0).to_bits(), 0.0_f64.to_bits());
    assert_eq!(det_cosh(0.0).to_bits(), 1.0_f64.to_bits());
    assert_eq!(det_atanh(0.0).to_bits(), 0.0_f64.to_bits());
    assert_eq!(det_asinh(0.0).to_bits(), 0.0_f64.to_bits());
    assert!((det_atan(1.0) - std::f64::consts::FRAC_PI_4).abs() < 1.0e-15);
    assert!((det_atan2(1.0, 1.0) - std::f64::consts::FRAC_PI_4).abs() < 1.0e-15);
    assert!((det_asin(0.5) - std::f64::consts::FRAC_PI_6).abs() < 1.0e-15);

    for x in [1.0e-6, 1.0e-3, 0.125, 0.5, 0.9, 1.5, 3.25] {
        assert_eq!(det_sinh(-x).to_bits(), (-det_sinh(x)).to_bits());
        assert_eq!(det_cosh(-x).to_bits(), det_cosh(x).to_bits());
        assert_eq!(det_asinh(-x).to_bits(), (-det_asinh(x)).to_bits());
        assert!((det_sinh(det_asinh(x)) - x).abs() < 1.0e-14 * (1.0 + x));
        assert!((det_ln(det_exp(x)) - x).abs() < 1.0e-14 * (1.0 + x));
        if x < 0.99 {
            assert_eq!(det_atanh(-x).to_bits(), (-det_atanh(x)).to_bits());
            let th = det_sinh(det_atanh(x)) / det_cosh(det_atanh(x));
            assert!((th - x).abs() < 1.0e-14);
            assert!((det_sin(det_asin(x)) - x).abs() < 1.0e-14);
        }
        assert!((det_tan(det_atan(x)) - x).abs() < 1.0e-14 * (1.0 + x));
    }
}

// ----------------------------------------------------------------------------- Published worked examples (IOGP GN 7-2 & Snyder 1987)

#[test]
fn albers_9822_worked_example() {
    // Snyder (1987) USGS Prof. Paper 1395 p. 292 (Clarke 1866, CONUS Albers):
    // phi0=23, lon0=-96, phi1=29.5, phi2=45.5, FE=FN=0, point (-75, 35) -> E=1885472.7 m, N=1535925.0 m.
    let ell = Ellipsoid::from_a_inv_f(6_378_206.4, 294.978_698_2).unwrap();
    let proj = Albers9822::new(AlbersParams {
        ell,
        lat0_deg: 23.0,
        lon0_deg: -96.0,
        lat1_deg: 29.5,
        lat2_deg: 45.5,
        false_easting: 0.0,
        false_northing: 0.0,
    })
    .unwrap();
    let [e, n] = proj.forward(-75.0, 35.0).unwrap();
    assert!((e - 1_885_472.725_814).abs() < 1.0e-4, "E={e}");
    assert!((n - 1_535_925.004_983).abs() < 1.0e-4, "N={n}");
    let [lon, lat] = proj.inverse(e, n).unwrap();
    assert!(approx_geodesic_dist_m([lon, lat], [-75.0, 35.0]) < 1.0e-6);
}

#[test]
fn lcc2sp_9802_worked_example() {
    // Snyder (1987) USGS Prof. Paper 1395 p. 296 (Clarke 1866, LCC 2SP):
    // phi0=23, lon0=-96, phi1=33, phi2=45, FE=FN=0, point (-75, 35) -> E=1894410.9 m, N=1564649.5 m.
    let ell = Ellipsoid::from_a_inv_f(6_378_206.4, 294.978_698_2).unwrap();
    let proj = Lcc2Sp9802::new(Lcc2SpParams {
        ell,
        lat0_deg: 23.0,
        lon0_deg: -96.0,
        lat1_deg: 33.0,
        lat2_deg: 45.0,
        false_easting: 0.0,
        false_northing: 0.0,
    })
    .unwrap();
    let [e, n] = proj.forward(-75.0, 35.0).unwrap();
    assert!((e - 1_894_410.898_357).abs() < 1.0e-4, "E={e}");
    assert!((n - 1_564_649.478_495).abs() < 1.0e-4, "N={n}");
    let [lon, lat] = proj.inverse(e, n).unwrap();
    assert!(approx_geodesic_dist_m([lon, lat], [-75.0, 35.0]) < 1.0e-6);
}

#[test]
fn tm_9807_worked_example() {
    // IOGP Guidance Note 7-2 §1.3.5.1 OSGB36 / British National Grid (Airy 1830):
    // phi0=49, lon0=-2, k0=0.9996012717, FE=400000, FN=-100000, point (0.5, 50.5) -> E=577274.98 m, N=69740.50 m.
    let ell = Ellipsoid::from_a_inv_f(6_377_563.396, 299.324_964_6).unwrap();
    let proj = TransverseMercator9807::new(TmParams {
        ell,
        lat0_deg: 49.0,
        lon0_deg: -2.0,
        k0: 0.999_601_271_7,
        false_easting: 400_000.0,
        false_northing: -100_000.0,
    })
    .unwrap();
    let [e, n] = proj.forward(0.5, 50.5).unwrap();
    assert!((e - 577_274.983_813).abs() < 1.0e-4, "E={e}");
    assert!((n - 69_740.492_267).abs() < 1.0e-4, "N={n}");
    let [lon, lat] = proj.inverse(e, n).unwrap();
    assert!(approx_geodesic_dist_m([lon, lat], [0.5, 50.5]) < 1.0e-6);
}

// ----------------------------------------------------------------------------- Admitted CRS forward/inverse tests

fn assert_crs_grid_round_trip(reg: &Registry, geog: &str, proj_code: &str, grid_pts: &[[f64; 2]]) {
    let xf = CompiledTransform::plan("src", &EpsgCode::new(geog), &EpsgCode::new(proj_code), reg)
        .expect("plan forward");
    for &pt in grid_pts {
        let en = xf.transform_point(pt).expect("forward");
        let rt = xf.inverse_point(en).expect("inverse");
        let err_m = approx_geodesic_dist_m(pt, rt);
        assert!(
            err_m <= 1.0e-6,
            "{proj_code} round-trip error {err_m} m > 1 um at {pt:?}"
        );
    }
}

#[test]
fn forward_inverse_epsg4269() {
    let reg = Registry::load_initial().unwrap();
    let xf = CompiledTransform::plan(
        "src",
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new("EPSG:4269"),
        &reg,
    )
    .unwrap();
    assert!(xf.receipt().steps.is_empty());
    assert!(xf.receipt().axis_swap);
    let pt = [-122.4194, 37.7749];
    assert_eq!(xf.transform_point(pt).unwrap(), pt);
    assert_eq!(xf.inverse_point(pt).unwrap(), pt);
}

#[test]
fn forward_inverse_epsg4326() {
    let reg = Registry::load_initial().unwrap();
    let xf = CompiledTransform::plan(
        "src",
        &EpsgCode::new("EPSG:4326"),
        &EpsgCode::new("EPSG:4326"),
        &reg,
    )
    .unwrap();
    assert!(xf.receipt().steps.is_empty());
    assert!(xf.receipt().axis_swap);
    let pt = [-115.0, 44.2];
    assert_eq!(xf.transform_point(pt).unwrap(), pt);
    assert_eq!(xf.inverse_point(pt).unwrap(), pt);
}

#[test]
fn forward_inverse_epsg5070() {
    let reg = Registry::load_initial().unwrap();
    let pts = [
        [-96.0, 23.0],
        [-124.0, 48.0],
        [-68.0, 45.0],
        [-82.0, 27.5],
        [-105.5, 39.7],
    ];
    // Origin (-96, 23) maps to (0, 0) exactly.
    let xf = CompiledTransform::plan(
        "src",
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new("EPSG:5070"),
        &reg,
    )
    .unwrap();
    let origin = xf.transform_point([-96.0, 23.0]).unwrap();
    assert!(origin[0].abs() < 1.0e-9 && origin[1].abs() < 1.0e-9);
    assert_crs_grid_round_trip(&reg, "EPSG:4269", "EPSG:5070", &pts);
}

#[test]
fn forward_inverse_epsg3005() {
    let reg = Registry::load_initial().unwrap();
    let pts = [
        [-126.0, 45.0],
        [-138.0, 59.5],
        [-115.0, 49.0],
        [-123.1, 49.28],
        [-128.5, 55.2],
    ];
    // Origin (-126, 45) maps to (FE=1_000_000, FN=0) exactly.
    let xf = CompiledTransform::plan(
        "src",
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new("EPSG:3005"),
        &reg,
    )
    .unwrap();
    let origin = xf.transform_point([-126.0, 45.0]).unwrap();
    assert!((origin[0] - 1_000_000.0).abs() < 1.0e-9 && origin[1].abs() < 1.0e-9);
    assert_crs_grid_round_trip(&reg, "EPSG:4269", "EPSG:3005", &pts);
}

#[test]
fn forward_inverse_utm_nad83() {
    let reg = Registry::load_initial().unwrap();
    assert_crs_grid_round_trip(
        &reg,
        "EPSG:4269",
        "EPSG:26910",
        &[[-125.5, 42.0], [-123.0, 45.5], [-120.5, 60.0]],
    );
    assert_crs_grid_round_trip(
        &reg,
        "EPSG:4269",
        "EPSG:26915",
        &[[-95.8, 30.0], [-93.0, 45.0], [-90.2, 55.0]],
    );
    assert_crs_grid_round_trip(
        &reg,
        "EPSG:4269",
        "EPSG:26916",
        &[[-89.8, 30.0], [-87.0, 42.0], [-84.2, 50.0]],
    );
}

#[test]
fn forward_inverse_utm_wgs84() {
    let reg = Registry::load_initial().unwrap();
    assert_crs_grid_round_trip(
        &reg,
        "EPSG:4326",
        "EPSG:32610",
        &[[-125.5, 42.0], [-123.0, 45.5], [-120.5, 60.0]],
    );
    assert_crs_grid_round_trip(
        &reg,
        "EPSG:4326",
        "EPSG:32615",
        &[[-95.8, 30.0], [-93.0, 45.0], [-90.2, 55.0]],
    );
    assert_crs_grid_round_trip(
        &reg,
        "EPSG:4326",
        "EPSG:32616",
        &[[-89.8, 30.0], [-87.0, 42.0], [-84.2, 50.0]],
    );
}

// ----------------------------------------------------------------------------- EPSG:1188 NAD83 <-> WGS 84

#[test]
fn epsg1188_zero_translation_shift_below_0_11mm() {
    let reg = Registry::load_initial().unwrap();
    let fwd = CompiledTransform::plan(
        "src",
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new("EPSG:4326"),
        &reg,
    )
    .unwrap();
    let inv = CompiledTransform::plan(
        "src",
        &EpsgCode::new("EPSG:4326"),
        &EpsgCode::new("EPSG:4269"),
        &reg,
    )
    .unwrap();

    assert_eq!(
        fwd.receipt().steps,
        vec![("EPSG:1188".to_owned(), Direction::Forward, Some(4000))]
    );
    assert_eq!(
        inv.receipt().steps,
        vec![("EPSG:1188".to_owned(), Direction::Inverse, Some(4000))]
    );

    let mut max_shift_mm = 0.0_f64;
    for lat_i in (24_i32..=70).step_by(3) {
        for lon_i in (-140_i32..=-60).step_by(5) {
            let pt = [lon_i as f64, lat_i as f64];
            let wgs = fwd.transform_point(pt).unwrap();
            let shift_mm = approx_geodesic_dist_m(pt, wgs) * 1000.0;
            if shift_mm > max_shift_mm {
                max_shift_mm = shift_mm;
            }
            let back = inv.transform_point(wgs).unwrap();
            let rt_m = approx_geodesic_dist_m(pt, back);
            assert!(rt_m <= 1.0e-6, "EPSG:1188 round-trip error {rt_m} m > 1 um");
        }
    }
    assert!(
        max_shift_mm < 0.11,
        "EPSG:1188 GRS80/WGS84 max horizontal shift {max_shift_mm} mm >= 0.11 mm"
    );
}

#[test]
fn epsg1188_accuracy_metadata_only() {
    let reg = Registry::load_initial().unwrap();
    // Cross-datum projected -> projected (WGS84 UTM 10N -> NAD83 Conus Albers EPSG:5070).
    let xf = CompiledTransform::plan(
        "src_utm",
        &EpsgCode::new("EPSG:32610"),
        &EpsgCode::new("EPSG:5070"),
        &reg,
    )
    .unwrap();
    assert_eq!(
        xf.receipt().steps,
        vec![
            ("conversion:EPSG:9807".to_owned(), Direction::Inverse, None),
            ("EPSG:1188".to_owned(), Direction::Inverse, Some(4000)),
            ("conversion:EPSG:9822".to_owned(), Direction::Forward, None),
        ]
    );
    // Round-trip accuracy is still <= 1 um (not degraded by the 4 m metadata figure!).
    let sample_utm = [550_000.0, 4_950_000.0];
    let albers = xf.transform_point(sample_utm).unwrap();
    let back = xf.inverse_point(albers).unwrap();
    let err = ((back[0] - sample_utm[0]).powi(2) + (back[1] - sample_utm[1]).powi(2)).sqrt();
    assert!(err <= 1.0e-6, "cross-datum round-trip err {err} m > 1 um");
}

// ----------------------------------------------------------------------------- Plan-named unregistered_crs_* family (132)

#[test]
fn unregistered_crs_nad27() {
    let reg = Registry::load_initial().unwrap();
    let err = admit_horizontal(&EpsgCode::new("EPSG:4267"), &reg).unwrap_err();
    assert_eq!(err.code(), REF_132);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn unregistered_crs_nadcon() {
    let reg = Registry::load_initial().unwrap();
    let err = admit_horizontal(&EpsgCode::new("+proj=longlat +nadgrids=conus"), &reg).unwrap_err();
    assert_eq!(err.code(), REF_132);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn unregistered_crs_proj_string() {
    let reg = Registry::load_initial().unwrap();
    let err = admit_horizontal(
        &EpsgCode::new("+proj=aea +lat_0=23 +lon_0=-96 +lat_1=29.5 +lat_2=45.5"),
        &reg,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_132);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn unregistered_crs_unknown_code() {
    let reg = Registry::load_initial().unwrap();
    let err = admit_horizontal(&EpsgCode::new("EPSG:999999"), &reg).unwrap_err();
    assert_eq!(err.code(), REF_132);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn unregistered_crs_unregistered_transform() {
    // Strip the [[operation]] section so NAD83 -> WGS 84 has NO registered operation row.
    let no_ops = INITIAL_CRS_TOML
        .split("[[operation]]")
        .next()
        .expect("prefix before operation");
    let reg = Registry::parse_toml("no_ops.toml", no_ops.as_bytes()).unwrap();
    let err = CompiledTransform::plan(
        "src",
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new("EPSG:4326"),
        &reg,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_132);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn unregistered_crs_user_defined_geokeys() {
    let reg = Registry::load_initial().unwrap();
    let keys = GeoKeys {
        projected: Some(32767),
        ..GeoKeys::default()
    };
    let err = admit_horizontal_raster(&EpsgCode::new("EPSG:5070"), &keys, &reg).unwrap_err();
    assert_eq!(err.code(), REF_132);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn unregistered_crs_prj_mismatch() {
    let reg = Registry::load_initial().unwrap();
    // Standard parallel 2 is 45.6 instead of 45.5 -> must refuse 132.
    let bad_prj = concat!(
        "PROJCS[\"NAD_1983_Contiguous_USA_Albers\",",
        "GEOGCS[\"GCS_North_American_1983\",",
        "DATUM[\"D_North_American_1983\",SPHEROID[\"GRS_1980\",6378137.0,298.257222101]],",
        "PRIMEM[\"Greenwich\",0.0],UNIT[\"Degree\",0.0174532925199433]],",
        "PROJECTION[\"Albers\"],",
        "PARAMETER[\"False_Easting\",0.0],",
        "PARAMETER[\"False_Northing\",0.0],",
        "PARAMETER[\"Central_Meridian\",-96.0],",
        "PARAMETER[\"Standard_Parallel_1\",29.5],",
        "PARAMETER[\"Standard_Parallel_2\",45.6],",
        "PARAMETER[\"Latitude_Of_Origin\",23.0],",
        "UNIT[\"Meter\",1.0]]"
    );
    let err = admit_horizontal_vector(
        &EpsgCode::new("EPSG:5070"),
        &CrsEvidence::Prj(bad_prj.to_owned()),
        &reg,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_132);
    assert_eq!(err.exit(), ExitCode(3));
}

// ----------------------------------------------------------------------------- Vertical admission tests (157)

fn navd88() -> VerticalSpec {
    VerticalSpec {
        datum: "NAVD88".to_owned(),
        units: "m".to_owned(),
        epoch: None,
    }
}

fn cgvd2013() -> VerticalSpec {
    VerticalSpec {
        datum: "CGVD2013".to_owned(),
        units: "m".to_owned(),
        epoch: Some("2010.0".to_owned()),
    }
}

#[test]
fn vertical_navd88_admitted() {
    let reg = Registry::load_initial().unwrap();
    let row = admit_vertical(&navd88(), &navd88(), &reg).expect("NAVD88 admitted");
    assert_eq!(row.code, "EPSG:5703");
}

#[test]
fn vertical_cgvd2013_admitted() {
    let reg = Registry::load_initial().unwrap();
    let row = admit_vertical(&cgvd2013(), &cgvd2013(), &reg).expect("CGVD2013 admitted");
    assert_eq!(row.code, "EPSG:6647");
}

#[test]
fn vertical_unregistered_datum() {
    let reg = Registry::load_initial().unwrap();
    let ngvd29 = VerticalSpec {
        datum: "NGVD29".to_owned(),
        units: "m".to_owned(),
        epoch: None,
    };
    let err = admit_vertical(&ngvd29, &navd88(), &reg).unwrap_err();
    assert_eq!(err.code(), REF_157);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn vertical_missing_units() {
    let reg = Registry::load_initial().unwrap();
    let spec = VerticalSpec {
        datum: "NAVD88".to_owned(),
        units: String::new(),
        epoch: None,
    };
    let err = admit_vertical(&spec, &navd88(), &reg).unwrap_err();
    assert_eq!(err.code(), REF_157);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn vertical_unit_mismatch() {
    let reg = Registry::load_initial().unwrap();
    let spec = VerticalSpec {
        datum: "NAVD88".to_owned(),
        units: "ft".to_owned(),
        epoch: None,
    };
    let err = admit_vertical(&spec, &navd88(), &reg).unwrap_err();
    assert_eq!(err.code(), REF_157);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn vertical_unregistered_transform() {
    let reg = Registry::load_initial().unwrap();
    let err = admit_vertical(&navd88(), &cgvd2013(), &reg).unwrap_err();
    assert_eq!(err.code(), REF_157);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn vertical_navd88_with_epoch() {
    let reg = Registry::load_initial().unwrap();
    let spec = VerticalSpec {
        datum: "NAVD88".to_owned(),
        units: "m".to_owned(),
        epoch: Some("2010.0".to_owned()),
    };
    let err = admit_vertical(&spec, &navd88(), &reg).unwrap_err();
    assert_eq!(err.code(), REF_157);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn vertical_cgvd2013_missing_epoch() {
    let reg = Registry::load_initial().unwrap();
    let spec = VerticalSpec {
        datum: "CGVD2013".to_owned(),
        units: "m".to_owned(),
        epoch: None,
    };
    let err = admit_vertical(&spec, &cgvd2013(), &reg).unwrap_err();
    assert_eq!(err.code(), REF_157);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn vertical_cgvd2013_wrong_epoch() {
    let reg = Registry::load_initial().unwrap();
    let spec = VerticalSpec {
        datum: "CGVD2013".to_owned(),
        units: "m".to_owned(),
        epoch: Some("2020.0".to_owned()),
    };
    let err = admit_vertical(&spec, &cgvd2013(), &reg).unwrap_err();
    assert_eq!(err.code(), REF_157);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn vertical_source_differs_from_manifest() {
    let reg = Registry::load_initial().unwrap();
    let err = admit_vertical(&cgvd2013(), &navd88(), &reg).unwrap_err();
    assert_eq!(err.code(), REF_157);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn vertical_datum_spelling() {
    let reg = Registry::load_initial().unwrap();
    let lower = VerticalSpec {
        datum: "navd88".to_owned(),
        units: "m".to_owned(),
        epoch: None,
    };
    let err = admit_vertical(&lower, &navd88(), &reg).unwrap_err();
    assert_eq!(err.code(), REF_157);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn vertical_and_horizontal_refusals_distinct() {
    let reg = Registry::load_initial().unwrap();
    // Good horizontal + bad vertical -> 157 (never 132).
    assert!(admit_horizontal(&EpsgCode::new("EPSG:5070"), &reg).is_ok());
    let v_err = admit_vertical(
        &VerticalSpec {
            datum: "NGVD29".to_owned(),
            units: "m".to_owned(),
            epoch: None,
        },
        &navd88(),
        &reg,
    )
    .unwrap_err();
    assert_eq!(v_err.code(), REF_157);

    // Bad horizontal + good vertical -> 132 (never 157).
    assert!(admit_vertical(&navd88(), &navd88(), &reg).is_ok());
    let h_err = admit_horizontal(&EpsgCode::new("EPSG:4267"), &reg).unwrap_err();
    assert_eq!(h_err.code(), REF_132);
}

// ----------------------------------------------------------------------------- Receipts, axis swap, quantization, stage 4, raster map

#[test]
fn receipt_seals_definitions_axis_direction_registry() {
    let reg = Registry::load_initial().unwrap();
    let xf = CompiledTransform::plan(
        "stands_src",
        &EpsgCode::new("EPSG:4326"),
        &EpsgCode::new("EPSG:5070"),
        &reg,
    )
    .unwrap();
    let rcpt = xf.receipt();
    assert_eq!(rcpt.source, "stands_src");
    assert_eq!(rcpt.from, EpsgCode::new("EPSG:4326"));
    assert_eq!(rcpt.to, EpsgCode::new("EPSG:5070"));
    assert_eq!(rcpt.from_def, reg.get_crs("EPSG:4326").unwrap().def_digest());
    assert_eq!(rcpt.to_def, reg.get_crs("EPSG:5070").unwrap().def_digest());
    assert!(rcpt.axis_swap);
    assert_eq!(rcpt.registry, reg.digest());
    assert_eq!(
        rcpt.steps,
        vec![
            ("EPSG:1188".to_owned(), Direction::Inverse, Some(4000)),
            ("conversion:EPSG:9822".to_owned(), Direction::Forward, None),
        ]
    );
    let bytes = canonical::to_bytes(rcpt).unwrap();
    let decoded: TransformReceipt = canonical::from_bytes(&bytes).unwrap();
    assert_eq!(&decoded, rcpt);
    assert_eq!(
        rcpt.digest(),
        Digest32::derive("FMT-LB-1/transform", &bytes)
    );
}

#[test]
fn receipt_order_is_input_order() {
    let reg = Registry::load_initial().unwrap();
    let inputs = [
        ("z_source", "EPSG:32610"),
        ("a_source", "EPSG:5070"),
        ("m_source", "EPSG:4269"),
    ];
    let manifest_crs = EpsgCode::new("EPSG:5070");
    let receipts: Vec<TransformReceipt> = inputs
        .iter()
        .map(|(src, crs)| {
            CompiledTransform::plan(*src, &EpsgCode::new(*crs), &manifest_crs, &reg)
                .unwrap()
                .receipt()
                .clone()
        })
        .collect();
    let names: Vec<&str> = receipts.iter().map(|r| r.source.as_str()).collect();
    assert_eq!(names, vec!["z_source", "a_source", "m_source"]);
}

#[test]
fn receipt_empty_steps_in_manifest_crs() {
    let reg = Registry::load_initial().unwrap();
    let xf = CompiledTransform::plan(
        "native",
        &EpsgCode::new("EPSG:5070"),
        &EpsgCode::new("EPSG:5070"),
        &reg,
    )
    .unwrap();
    assert!(xf.receipt().steps.is_empty());
    assert!(!xf.receipt().axis_swap);
}

#[test]
fn epsg4269_axis_swap_sealed() {
    let reg = Registry::load_initial().unwrap();
    let layer = Layer {
        features: vec![Feature {
            fid: 1,
            // Asymmetric point: lon = -120.5 (W), lat = 45.25 (N).
            geometry: Geometry::Point([-120.5, 45.25]),
            attrs: vec![],
        }],
        crs: CrsEvidence::None,
        dropped_deleted: 0,
        dropped_zm_ordinates: 0,
    };
    let (mm, receipt) = project_layer(
        "pts",
        &layer,
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new("EPSG:5070"),
        &reg,
    )
    .unwrap();
    assert!(receipt.axis_swap);
    assert_eq!(mm.vertices_projected, 1);
    // Point at (-120.5, 45.25) is west of central meridian (-96) -> negative easting (~ -1.89e6 m),
    // north of lat0 (23) -> positive northing (~ +2.68e6 m). Swapping lat/lon would flip wildly.
    let GeometryMm::Point([e_mm, n_mm]) = mm.features[0].geometry else {
        panic!("expected Point");
    };
    assert!(e_mm < -1_500_000_000 && e_mm > -2_300_000_000, "e_mm={e_mm}");
    assert!(n_mm > 2_300_000_000 && n_mm < 3_000_000_000, "n_mm={n_mm}");
}

#[test]
fn quantize_rounding_rule() {
    // Exact half-to-even rounding on .5 mm cases (both signs).
    assert_eq!(quantize_mm_direct(0.5).unwrap(), 0);
    assert_eq!(quantize_mm_direct(1.5).unwrap(), 2);
    assert_eq!(quantize_mm_direct(2.5).unwrap(), 2);
    assert_eq!(quantize_mm_direct(3.5).unwrap(), 4);
    assert_eq!(quantize_mm_direct(-0.5).unwrap(), 0);
    assert_eq!(quantize_mm_direct(-1.5).unwrap(), -2);
    assert_eq!(quantize_mm_direct(-2.5).unwrap(), -2);
    assert_eq!(quantize_mm_direct(-3.5).unwrap(), -4);

    assert_eq!(quantize_mm(0.0005).unwrap(), 0);
    assert_eq!(quantize_mm(0.0015).unwrap(), 2);
    assert_eq!(quantize_mm(0.0025).unwrap(), 2);
    assert_eq!(quantize_mm(-0.0005).unwrap(), 0);
    assert_eq!(quantize_mm(-0.0015).unwrap(), -2);
    assert_eq!(quantize_mm(-0.0025).unwrap(), -2);
}

#[test]
fn stage4_receipt_row_canonical() {
    let reg = Registry::load_initial().unwrap();
    let d_layer = Digest32::derive("test/layer", b"layer0");
    let d_xforms = Digest32::derive("FMT-LB-1/transforms", b"rows");
    let row = stage4_receipt_row(
        vec![reg.digest(), d_layer],
        d_xforms,
        Stage4Counts {
            axis_swaps: 1,
            sources_projected: 2,
            vertices_projected: 42,
        },
        [1000, 10, 5],
    );
    assert_eq!(row.stage, 4);
    assert_eq!(row.name, "project");
    assert_eq!(row.outputs, vec![("transforms".to_owned(), d_xforms)]);
    let keys: Vec<&str> = row.counts.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        keys,
        vec!["axis_swaps", "sources_projected", "vertices_projected"]
    );
    let json = String::from_utf8(canonical::to_bytes(&row).unwrap()).unwrap();
    for forbidden in ["\"host\"", "\"time\"", "\"ts\"", "\"path\"", "\"version\""] {
        assert!(!json.contains(forbidden), "unexpected field {forbidden} in {json}");
    }
}

#[test]
fn vertex_only_projection_preserves_vertex_count() {
    let reg = Registry::load_initial().unwrap();
    let layer = Layer {
        features: vec![Feature {
            fid: 10,
            geometry: Geometry::Polygon(Polygon {
                exterior: Ring(vec![
                    [-122.0, 44.0],
                    [-121.0, 44.0],
                    [-121.0, 45.0],
                    [-122.0, 45.0],
                    [-122.0, 44.0],
                ]),
                holes: vec![],
            }),
            attrs: vec![],
        }],
        crs: CrsEvidence::None,
        dropped_deleted: 0,
        dropped_zm_ordinates: 0,
    };
    let (mm, _) = project_layer(
        "stand",
        &layer,
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new("EPSG:5070"),
        &reg,
    )
    .unwrap();
    // Strictly 5 vertices (no edge densification!).
    assert_eq!(mm.vertices_projected, 5);
    let GeometryMm::Polygon(ref p) = mm.features[0].geometry else {
        panic!("expected Polygon");
    };
    assert_eq!(p.exterior.0.len(), 5);
    assert_eq!(p.exterior.0.first(), p.exterior.0.last());
}

#[test]
fn raster_transform_map_integration() {
    // Wire CRS transform directly into BD-134's `raster::resample` via `ToSourcePixel`.
    let reg = Registry::load_initial().unwrap();
    let xf = CompiledTransform::plan(
        "dem",
        &EpsgCode::new("EPSG:5070"),
        &EpsgCode::new("EPSG:5070"),
        &reg,
    )
    .unwrap();
    let info = LevelInfo {
        width: 2,
        height: 2,
        samples: 1,
        kind: SampleKind::F32,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 2 },
        origin: [1000.0, 2020.0],
        pixel_size: [10.0, -10.0],
        nodata: None,
    };
    let band = Band::F32(vec![Some(100.0), Some(200.0), Some(300.0), Some(400.0)]);
    let map = RasterTransformMap::new(xf, &info).unwrap();
    let grid = TargetGrid {
        cell_mm: 10_000,
        origin_mm: [1_000_000, 2_000_000],
        rows: 2,
        cols: 2,
        segmentation_mm: 10_000,
    };
    let Resampled::Continuous(cells) =
        resample(&band, &info, &grid, &map, Resample::Nearest, LayerKind::Continuous).unwrap()
    else {
        panic!("expected Continuous");
    };
    // Row 0 of target grid is y=[2000..2010] -> source row 1 -> pixels (300, 400).
    assert_eq!(cells[0].unwrap().0, 300.0);
    assert_eq!(cells[1].unwrap().0, 400.0);
    // Row 1 of target grid is y=[2010..2020] -> source row 0 -> pixels (100, 200).
    assert_eq!(cells[2].unwrap().0, 100.0);
    assert_eq!(cells[3].unwrap().0, 200.0);
}

// ----------------------------------------------------------------------------- Seeded Philox property test (10,000 pts / projected CRS)

#[test]
fn prop_round_trip_area_of_use() {
    let reg = Registry::load_initial().unwrap();
    let mut tested_crs = 0usize;

    for (crs_idx, row) in reg.crs_rows().iter().enumerate() {
        if row.kind != CrsKind::Projected {
            continue;
        }
        tested_crs += 1;
        let (_, key) = seed_root("BD-136/prop_round_trip_area_of_use/v1", crs_idx as u32);
        let geog = reg
            .geographic_for_datum(&row.datum)
            .expect("projected CRS has geographic base");
        let xf = CompiledTransform::plan(
            &row.code,
            &EpsgCode::new(&geog.code),
            &EpsgCode::new(&row.code),
            &reg,
        )
        .unwrap();
        let [south, west, north, east] = row.area_of_use_deg;
        let mut max_err_m = 0.0_f64;

        for i in 0..10_000u64 {
            let [r0, r1, _, _] = draw(&key, i);
            let u = (f64::from(r0) + 0.5) / 4_294_967_296.0;
            let v = (f64::from(r1) + 0.5) / 4_294_967_296.0;
            let lon = west + u * (east - west);
            let lat = south + v * (north - south);
            let en = xf.transform_point([lon, lat]).unwrap();
            let rt = xf.inverse_point(en).unwrap();
            let err_m = approx_geodesic_dist_m([lon, lat], rt);
            if err_m > max_err_m {
                max_err_m = err_m;
            }
            assert!(
                err_m <= 1.0e-6,
                "{}: point #{i} ({lon},{lat}) round-trip err {err_m} m > 1 um",
                row.code
            );
        }
        assert!(max_err_m <= 1.0e-6);
    }
    // 2 Albers + 10 NAD83 UTM + 10 WGS84 UTM = 22 projected CRSs × 10,000 = 220,000 points.
    assert_eq!(tested_crs, 22);
}
