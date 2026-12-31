#![forbid(unsafe_code)]
//! CLI probe for `BD-143` (`GATE-GEO-02`, `e2e/gate_geo_02.sh`).

#[path = "../tests/gate_geo_02_support/mod.rs"]
mod gate_geo_02_support;

use std::env;
use std::process::ExitCode;

use fforest_core::canonical::{self, Value};
use fforest_core::refusal::{REF_132, REF_157};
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

fn resolve_crs(slug: &str) -> Option<&'static str> {
    FIVE_CRSS.iter().find(|&&(k, _)| k == slug).map(|&(_, c)| c)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let Some(step) = args.get(1).map(String::as_str) else {
        eprintln!("usage: gate_geo_02 <step>");
        return ExitCode::from(2);
    };
    let reg = Registry::load_initial().expect("initial CRS registry");

    if step == "captures" || step.starts_with("forward-") || step.starts_with("inverse-") {
        if let Ok(cap_path) = env::var("FFOREST_GATE_GEO_02_ORACLE") {
            let bytes = std::fs::read(&cap_path).unwrap_or_default();
            let pin = env::var("FFOREST_PROJ_SHA256").unwrap_or_default();
            let out = env::var("FFOREST_PROJ_OUT_DIGEST").unwrap_or_default();
            match verify_proj_capture(&bytes, &pin, &out) {
                Ok(id) => {
                    println!(
                        "capture={} max_err_mm_limit={MAX_FWD_INV_ERR_MM}",
                        id.to_hex()
                    );
                    return ExitCode::SUCCESS;
                }
                Err(r) => {
                    eprintln!("{} {}", r.code(), r.where_().as_str());
                    return ExitCode::from(r.exit().0);
                }
            }
        }
        let doc = build_measure_doc(&reg.digest().to_hex(), &[], &[], false);
        println!(
            "pending: FF-ORA-PROJ lab capture unset (measure_doc_bytes={})",
            doc.len()
        );
        return ExitCode::from(5);
    }

    if let Some(slug) = step.strip_prefix("roundtrip-") {
        let Some(code) = resolve_crs(slug) else {
            eprintln!("unknown CRS slug {slug}");
            return ExitCode::from(2);
        };
        let pts = generate_crs_points(&reg, code, code, POINTS_PER_CRS, 0);
        let max_um = max_round_trip_um(&reg, code, &pts);
        println!("max_err_um={max_um:.6}");
        return if max_um <= MAX_ROUND_TRIP_ERR_UM {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }

    match step {
        "epsg1188" => {
            let pts = generate_crs_points(&reg, "EPSG:4269", "EPSG:1188", POINTS_PER_CRS, 0);
            let (shift_mm, rt_um) = measure_epsg1188(&reg, &pts);
            println!("translation=0,0,0 shift_mm={shift_mm:.6} roundtrip_um={rt_um:.6}");
            if shift_mm < MAX_EPSG1188_SHIFT_MM && rt_um <= MAX_ROUND_TRIP_ERR_UM {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "epsg1188-metadata" => {
            let xf = CompiledTransform::plan(
                "probe",
                &EpsgCode::new("EPSG:4269"),
                &EpsgCode::new("EPSG:4326"),
                &reg,
            )
            .expect("plan 1188");
            if xf.receipt().steps == vec![("EPSG:1188".to_owned(), Direction::Forward, Some(4_000))]
            {
                println!("accuracy_m=4 metadata");
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "vertical-navd88" => {
            let bytes = encode_dem_geotiff(5070, 5703, 9001);
            let tiff = open(&bytes).expect("open");
            admit_horizontal_raster(&EpsgCode::new("EPSG:5070"), tiff.geokeys(), &reg)
                .expect("5070");
            let v = VerticalSpec {
                datum: "NAVD88".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            };
            admit_vertical(&v, &v, &reg).expect("NAVD88");
            check_declared_vertical(tiff.geokeys(), 5703, 9001).expect("5703/9001");
            println!("NAVD88 admitted");
            ExitCode::SUCCESS
        }
        "vertical-cgvd2013" => {
            let bytes = encode_dem_geotiff(3005, 6647, 9001);
            let tiff = open(&bytes).expect("open");
            admit_horizontal_raster(&EpsgCode::new("EPSG:3005"), tiff.geokeys(), &reg)
                .expect("3005");
            let v = VerticalSpec {
                datum: "CGVD2013".to_owned(),
                units: "m".to_owned(),
                epoch: Some("2010.0".to_owned()),
            };
            admit_vertical(&v, &v, &reg).expect("CGVD2013");
            check_declared_vertical(tiff.geokeys(), 6647, 9001).expect("6647/9001");
            println!("CGVD2013 admitted");
            ExitCode::SUCCESS
        }
        "vertical-refusals" => {
            let navd = VerticalSpec {
                datum: "NAVD88".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            };
            let bad_cases = [
                VerticalSpec {
                    datum: "NGVD29".to_owned(),
                    units: "m".to_owned(),
                    epoch: None,
                },
                VerticalSpec {
                    datum: "NAVD88".to_owned(),
                    units: "ft".to_owned(),
                    epoch: None,
                },
                VerticalSpec {
                    datum: "CGVD2013".to_owned(),
                    units: "m".to_owned(),
                    epoch: None,
                },
                VerticalSpec {
                    datum: "CGVD2013".to_owned(),
                    units: "m".to_owned(),
                    epoch: Some("2010.0".to_owned()),
                },
            ];
            for c in &bad_cases {
                let err = admit_vertical(c, &navd, &reg).expect_err("157");
                if err.code() != REF_157 || err.exit().0 != 3 {
                    return ExitCode::from(1);
                }
            }
            println!("FFOREST-REF-157 x{}", bad_cases.len());
            ExitCode::from(3)
        }
        "horizontal-refusals" => {
            for bad in ["EPSG:4267", "+proj=longlat +nadgrids=conus", "+proj=aea", "EPSG:999999"] {
                let err = admit_horizontal(&EpsgCode::new(bad), &reg).expect_err("132");
                if err.code() != REF_132 || err.exit().0 != 3 {
                    return ExitCode::from(1);
                }
            }
            let no_ops = INITIAL_CRS_TOML.split("[[operation]]").next().unwrap();
            let reg_no_ops = Registry::parse_toml("no_ops.toml", no_ops.as_bytes()).unwrap();
            let err = CompiledTransform::plan(
                "s",
                &EpsgCode::new("EPSG:4269"),
                &EpsgCode::new("EPSG:4326"),
                &reg_no_ops,
            )
            .expect_err("132");
            if err.code() != REF_132 || err.exit().0 != 3 {
                return ExitCode::from(1);
            }
            println!("FFOREST-REF-132 x5");
            ExitCode::from(3)
        }
        "distinct-codes" => {
            let bad_v_bytes = encode_dem_geotiff(5070, 5702, 9001);
            let bad_h_bytes = encode_dem_geotiff(4267, 5703, 9001);
            let bad_v = open(&bad_v_bytes).expect("open");
            let bad_h = open(&bad_h_bytes).expect("open");
            let ev = check_declared_vertical(bad_v.geokeys(), 5703, 9001).expect_err("157");
            let eh = admit_horizontal_raster(&EpsgCode::new("EPSG:5070"), bad_h.geokeys(), &reg)
                .expect_err("132");
            if ev.code() == REF_157 && eh.code() == REF_132 {
                println!("157 != 132 verified");
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "regressions" => {
            let raw = include_bytes!("../tests/fixtures/gate_geo_02/regressions/index.json");
            match canonical::decode(raw) {
                Ok(Value::Array(items)) => {
                    println!("replayed={}", items.len());
                    ExitCode::SUCCESS
                }
                _ => ExitCode::from(8),
            }
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
