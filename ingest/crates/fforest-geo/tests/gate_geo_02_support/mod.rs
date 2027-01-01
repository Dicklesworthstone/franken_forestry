//! Shared `BD-143` (`GATE-GEO-02` CRS parity, `B3D-WP-04-62/-65/-81/-111`) support:
//! - Deterministic `SeedRoot("GATE-GEO-02/v1")` 10⁴-point streams per CRS (`5070`, `3005`,
//!   `26915`, `26916`, `26910`, `1188`) strictly inside each row's `area_of_use`;
//! - Exact GRS80 ECEF chord metric at zero height (`det_sin_cos`, zero platform libm);
//! - Test-only Classic GeoTIFF DEM encoders for NAVD88 (`5703`) and CGVD2013 (`6647`);
//! - `FMT-ORACLE-1` capture integrity/self-oracle/pin-526 verifier;
//! - `FFOREST_GATE_MEASURE` P-8 measurement document builder (`synthetic: false`, honest Pending
//!   when external `FF-ORA-PROJ` lab captures are absent).

use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::Digest32;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::rand::seed_root;
use fforest_core::refusal::{REF_218, REF_526, Refusal};
use fforest_geo::crs::det_math::det_sin_cos;
use fforest_geo::crs::methods::Ellipsoid;
use fforest_geo::crs::{CompiledTransform, EpsgCode, Registry};

pub const GATE_GEO_02_DOMAIN: &str = "GATE-GEO-02/v1";
pub const POINTS_PER_CRS: usize = 10_000;
pub const MAX_FWD_INV_ERR_MM: f64 = 1.0;
pub const MAX_ROUND_TRIP_ERR_UM: f64 = 1.0;
pub const MAX_EPSG1188_SHIFT_MM: f64 = 0.11;

pub const FIVE_CRSS: [(&str, &str); 5] = [
    ("5070", "EPSG:5070"),
    ("3005", "EPSG:3005"),
    ("utm15n", "EPSG:26915"),
    ("utm16n", "EPSG:26916"),
    ("utm10n", "EPSG:26910"),
];

const DEG_TO_RAD: f64 = std::f64::consts::PI / 180.0;
const GRS80_A: f64 = 6_378_137.0;
const GRS80_INV_F: f64 = 298.257_222_101;

/// Generate `count` deterministic `(lon_deg, lat_deg)` points uniformly inside `area_of_use_deg`
/// (`[south, west, north, east]`) under `SeedRoot("GATE-GEO-02/v1")`, stream `stream_name`,
/// replicate `replicate`.
pub fn generate_points_in_box(
    area_of_use_deg: [f64; 4],
    stream_name: &str,
    count: usize,
    replicate: u32,
) -> Vec<[f64; 2]> {
    let [south, west, north, east] = area_of_use_deg;
    let stream_hash = Digest32::derive("GATE-GEO-02/stream", stream_name.as_bytes());
    let stream_tag = u32::from_le_bytes([
        stream_hash.0[0],
        stream_hash.0[1],
        stream_hash.0[2],
        stream_hash.0[3],
    ]);
    let (_, pk) = seed_root(GATE_GEO_02_DOMAIN, stream_tag);
    let key2 = [pk.seed as u32, (pk.seed >> 32) as u32];
    let inv_53 = 1.0 / ((1u64 << 53) as f64);

    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let w = philox4x32_10([i as u32, replicate, pk.tile, stream_tag], key2);
        let u_lon_bits = (u64::from(w[0]) | (u64::from(w[1]) << 32)) >> 11;
        let u_lat_bits = (u64::from(w[2]) | (u64::from(w[3]) << 32)) >> 11;
        let u_lon = (u_lon_bits as f64) * inv_53;
        let u_lat = (u_lat_bits as f64) * inv_53;
        let lon = west + u_lon * (east - west);
        let lat = south + u_lat * (north - south);
        out.push([lon, lat]);
    }
    out
}

/// Generate `count` points for `crs_code` using `area_of_use` from `area_crs_code`
/// (e.g., `EPSG:5070` uses `EPSG:5070`; `EPSG:1188` uses `EPSG:4269`).
pub fn generate_crs_points(
    reg: &Registry,
    area_crs_code: &str,
    stream_name: &str,
    count: usize,
    replicate: u32,
) -> Vec<[f64; 2]> {
    let row = reg
        .get_crs(area_crs_code)
        .expect("registered CRS row present in registry");
    generate_points_in_box(row.area_of_use_deg, stream_name, count, replicate)
}

/// Exact GRS80 ECEF `(X, Y, Z)` at zero ellipsoidal height using L-02 deterministic trig.
pub fn grs80_geodetic_to_ecef(lon_deg: f64, lat_deg: f64) -> [f64; 3] {
    let ell = Ellipsoid::from_a_inv_f(GRS80_A, GRS80_INV_F).expect("GRS80");
    let (s_lat, c_lat) = det_sin_cos(lat_deg * DEG_TO_RAD);
    let (s_lon, c_lon) = det_sin_cos(lon_deg * DEG_TO_RAD);
    let n = ell.a / (1.0 - ell.e2 * s_lat * s_lat).sqrt();
    [n * c_lat * c_lon, n * c_lat * s_lon, n * (1.0 - ell.e2) * s_lat]
}

/// GRS80 ECEF chord distance in metres between two `(lon_deg, lat_deg)` points at zero height.
pub fn grs80_ecef_chord_m(a: [f64; 2], b: [f64; 2]) -> f64 {
    let pa = grs80_geodetic_to_ecef(a[0], a[1]);
    let pb = grs80_geodetic_to_ecef(b[0], b[1]);
    let dx = pa[0] - pb[0];
    let dy = pa[1] - pb[1];
    let dz = pa[2] - pb[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Measure maximum round-trip GRS80 ECEF chord error in micrometres across `points` for
/// `EPSG:4269 -> target_crs -> EPSG:4269`.
pub fn max_round_trip_um(reg: &Registry, target_crs: &str, points: &[[f64; 2]]) -> f64 {
    let xf = CompiledTransform::plan(
        "gate_geo_02",
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new(target_crs),
        reg,
    )
    .expect("plan 4269 -> target");
    let mut max_um = 0.0_f64;
    for &pt in points {
        let proj = xf.transform_point(pt).expect("forward");
        let back = xf.inverse_point(proj).expect("inverse");
        let err_um = grs80_ecef_chord_m(pt, back) * 1_000_000.0;
        if err_um > max_um {
            max_um = err_um;
        }
    }
    max_um
}

/// Measure maximum EPSG:1188 (`4269 <-> 4326`) shift in mm and round-trip chord error in µm.
pub fn measure_epsg1188(reg: &Registry, points: &[[f64; 2]]) -> (f64, f64) {
    let fwd = CompiledTransform::plan(
        "gate_geo_02",
        &EpsgCode::new("EPSG:4269"),
        &EpsgCode::new("EPSG:4326"),
        reg,
    )
    .expect("plan 4269 -> 4326");
    let inv = CompiledTransform::plan(
        "gate_geo_02",
        &EpsgCode::new("EPSG:4326"),
        &EpsgCode::new("EPSG:4269"),
        reg,
    )
    .expect("plan 4326 -> 4269");

    let mut max_shift_mm = 0.0_f64;
    let mut max_rt_um = 0.0_f64;
    for &pt in points {
        let wgs = fwd.transform_point(pt).expect("1188 forward");
        let shift_mm = grs80_ecef_chord_m(pt, wgs) * 1_000.0;
        if shift_mm > max_shift_mm {
            max_shift_mm = shift_mm;
        }
        let back = inv.transform_point(wgs).expect("1188 inverse");
        let rt_um = grs80_ecef_chord_m(pt, back) * 1_000_000.0;
        if rt_um > max_rt_um {
            max_rt_um = rt_um;
        }
    }
    (max_shift_mm, max_rt_um)
}

/// Build a valid Classic Little-Endian 2×2 F32 GeoTIFF DEM with explicit horizontal EPSG,
/// `VerticalCSTypeGeoKey` (4096), and `VerticalUnitsGeoKey` (4099) for vertical admission tests.
pub fn encode_dem_geotiff(proj_epsg: u16, vcs_epsg: u16, vunits_epsg: u16) -> Vec<u8> {
    let pixels: [f32; 4] = [100.0, 102.5, 101.0, 103.5];
    let mut pixel_bytes = Vec::with_capacity(16);
    for p in pixels {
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
        3072, 0, 1, proj_epsg,
        4096, 0, 1, vcs_epsg,
        4099, 0, 1, vunits_epsg,
    ];
    let mut tags = vec![
        t_u32(256, &[2]),
        t_u32(257, &[2]),
        t_u16(258, &[32]),
        t_u16(259, &[1]),
        t_u16(262, &[1]),
        t_u32(273, &[strip_off]),
        t_u16(277, &[1]),
        t_u32(278, &[2]),
        t_u32(279, &[strip_len]),
        t_u16(284, &[1]),
        t_u16(339, &[3]),
        t_f64(33550, &[30.0, 30.0, 0.0]),
        t_f64(33922, &[0.0, 0.0, 0.0, 200_000.0, 900_000.0, 0.0]),
        t_u16(34735, &geokeys),
    ];
    tags.sort_by_key(|t| t.code);

    let mut offsets = Vec::with_capacity(tags.len());
    for t in &tags {
        if t.data.len() > 4 {
            offsets.push(out.len() as u32);
            out.extend_from_slice(&t.data);
        } else {
            offsets.push(0);
        }
    }
    let ifd_off = out.len() as u32;
    out[4..8].copy_from_slice(&ifd_off.to_le_bytes());
    out.extend_from_slice(&(tags.len() as u16).to_le_bytes());
    for (t, &off) in tags.iter().zip(offsets.iter()) {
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

/// Verify an `FMT-ORACLE-1` capture object against `pinned_tool_sha256` and `actual_outputs_digest`:
/// - Self-oracle (`oracle_row` containing `"fforest"` or `"franken"`) refuses `REF_218` (exit 8);
/// - Output digest mismatch refuses `REF_218` (exit 8);
/// - Unpinned `FF-ORA-PROJ` binary SHA-256 refuses `REF_526` (exit 6).
pub fn verify_proj_capture(
    capture_bytes: &[u8],
    pinned_tool_sha256: &str,
    actual_outputs_digest: &str,
) -> Result<Digest32, Refusal> {
    let val = canonical::decode(capture_bytes)
        .map_err(|_| Refusal::at(REF_218, "gate_geo_02.oracle.invalid_p8").expect("218"))?;
    let oracle_row = val
        .get("oracle_row")
        .and_then(Value::as_str)
        .ok_or_else(|| Refusal::at(REF_218, "gate_geo_02.oracle.missing_row").expect("218"))?;
    let lower = oracle_row.to_ascii_lowercase();
    if lower.contains("fforest") || lower.contains("franken") {
        return Err(Refusal::at(REF_218, "gate_geo_02.oracle.self_oracle_forbidden").expect("218"));
    }
    let outputs = val
        .get("outputs")
        .and_then(Value::as_str)
        .ok_or_else(|| Refusal::at(REF_218, "gate_geo_02.oracle.missing_outputs").expect("218"))?;
    if outputs != actual_outputs_digest {
        return Err(Refusal::at(REF_218, "gate_geo_02.oracle.output_digest_mismatch").expect("218"));
    }
    let tool_sha = val
        .get("tool_sha256")
        .and_then(Value::as_str)
        .ok_or_else(|| Refusal::at(REF_526, "gate_geo_02.oracle.missing_tool_sha").expect("526"))?;
    if tool_sha != pinned_tool_sha256 {
        return Err(Refusal::at(REF_526, "gate_geo_02.oracle.unpinned_tool_sha").expect("526"));
    }
    Ok(Digest32::derive("FMT-ORACLE-1", capture_bytes))
}

/// One planted control entry for `FFOREST_GATE_MEASURE`:
/// `(fixture, expected_code, observed_code, exit_code, blake3_hex)`.
pub type ControlRow<'a> = (&'a str, Option<&'a str>, Option<&'a str>, u8, &'a str);

/// Build the canonical `B3D-WP-00-12` `FFOREST_GATE_MEASURE` P-8 document for `GATE-GEO-02`.
pub fn build_measure_doc(
    registry_digest_hex: &str,
    results: &[(&str, String, bool)],
    controls: &[ControlRow<'_>],
    oracle_captures_present: bool,
) -> Vec<u8> {
    let inputs = Value::Array(vec![
        Value::str("registries/crs.toml"),
        Value::str("ingest/crates/fforest-geo/tests/fixtures/gate_geo_02/oracle/MANIFEST.json"),
        Value::str("ingest/crates/fforest-geo/tests/fixtures/gate_geo_02/regressions/index.json"),
    ]);
    let thresholds = Value::Array(vec![
        Value::Array(vec![Value::str("forward_inverse_max_mm"), Value::str("1")]),
        Value::Array(vec![Value::str("round_trip_max_um"), Value::str("1")]),
        Value::Array(vec![Value::str("epsg1188_max_shift_mm"), Value::str("0.11")]),
        Value::Array(vec![Value::str("points_per_crs"), Value::str("10000")]),
    ]);
    let mut res_arr = vec![Value::Array(vec![
        Value::str("crs_registry_digest"),
        Value::str(registry_digest_hex),
        Value::Bool(true),
    ])];
    for (name, val, met) in results {
        res_arr.push(Value::Array(vec![
            Value::str(*name),
            Value::str(val),
            Value::Bool(*met),
        ]));
    }
    let ctrl_arr: Vec<Value> = controls
        .iter()
        .map(|(fixture, exp, obs, exit, b3)| {
            Value::Array(vec![
                Value::str(*fixture),
                exp.map_or(Value::Null, Value::str),
                obs.map_or(Value::Null, Value::str),
                Value::Int(i128::from(*exit)),
                Value::str(*b3),
            ])
        })
        .collect();

    let mut pairs = vec![
        ("controls", Value::Array(ctrl_arr)),
        ("inputs", inputs),
        ("n", Value::Int(i128::from((POINTS_PER_CRS * 6) as u64))),
        ("n_eff", Value::Null),
        ("results", Value::Array(res_arr)),
        ("synthetic", Value::Bool(false)),
        ("thresholds", thresholds),
    ];
    if !oracle_captures_present {
        pairs.push(("verdict", Value::str("Pending")));
    }
    pairs.sort_by_key(|(k, _)| *k);
    canonical::encode(&obj(pairs)).expect("gate_geo_02 measure doc P-8")
}
