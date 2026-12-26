//! Deterministic E2E probe for `BD-136` (`fforest-geo::crs`), driven by `e2e/geo_crs.sh`.

use std::process::ExitCode;

use fforest_core::canonical;
use fforest_core::ids::Digest32;
use fforest_core::refusal::Refusal;
use fforest_geo::crs::{
    CompiledTransform, EpsgCode, INITIAL_CRS_TOML, Registry, VerticalSpec, admit_horizontal,
    admit_vertical,
};

fn emit_refusal(r: Refusal) -> ExitCode {
    eprintln!("{} {}", r.code(), r.where_().as_str());
    ExitCode::from(r.exit().0)
}

fn main() -> ExitCode {
    let step = std::env::args().nth(1).unwrap_or_default();
    let reg = match Registry::load_initial() {
        Ok(r) => r,
        Err(e) => return emit_refusal(e),
    };

    match step.as_str() {
        "registry_digest" => {
            println!("registry_digest={}", reg.digest().to_hex());
            ExitCode::SUCCESS
        }
        "forward_5070" => {
            let xf = match CompiledTransform::plan(
                "probe",
                &EpsgCode::new("EPSG:4269"),
                &EpsgCode::new("EPSG:5070"),
                &reg,
            ) {
                Ok(x) => x,
                Err(e) => return emit_refusal(e),
            };
            let en = xf.transform_point([-120.5, 45.25]).expect("forward");
            let rt = xf.inverse_point(en).expect("inverse");
            println!("e={:.6} n={:.6} rt_lon={:.9} rt_lat={:.9}", en[0], en[1], rt[0], rt[1]);
            ExitCode::SUCCESS
        }
        "forward_3005" => {
            let xf = match CompiledTransform::plan(
                "probe",
                &EpsgCode::new("EPSG:4269"),
                &EpsgCode::new("EPSG:3005"),
                &reg,
            ) {
                Ok(x) => x,
                Err(e) => return emit_refusal(e),
            };
            let en = xf.transform_point([-126.0, 54.0]).expect("forward");
            let rt = xf.inverse_point(en).expect("inverse");
            println!("e={:.6} n={:.6} rt_lon={:.9} rt_lat={:.9}", en[0], en[1], rt[0], rt[1]);
            ExitCode::SUCCESS
        }
        "forward_utm" => {
            let xf = match CompiledTransform::plan(
                "probe",
                &EpsgCode::new("EPSG:4326"),
                &EpsgCode::new("EPSG:32610"),
                &reg,
            ) {
                Ok(x) => x,
                Err(e) => return emit_refusal(e),
            };
            let en = xf.transform_point([-122.4, 45.5]).expect("forward");
            let rt = xf.inverse_point(en).expect("inverse");
            println!("e={:.6} n={:.6} rt_lon={:.9} rt_lat={:.9}", en[0], en[1], rt[0], rt[1]);
            ExitCode::SUCCESS
        }
        "epsg1188" => {
            let xf = match CompiledTransform::plan(
                "probe",
                &EpsgCode::new("EPSG:4269"),
                &EpsgCode::new("EPSG:4326"),
                &reg,
            ) {
                Ok(x) => x,
                Err(e) => return emit_refusal(e),
            };
            let out = xf.transform_point([-96.0, 40.0]).expect("1188");
            println!(
                "lon={:.9} lat={:.9} acc_mm={:?}",
                out[0], out[1], xf.receipt().steps[0].2
            );
            ExitCode::SUCCESS
        }
        "unregistered_nad27" => match admit_horizontal(&EpsgCode::new("EPSG:4267"), &reg) {
            Ok(_) => ExitCode::from(1),
            Err(e) => emit_refusal(e),
        },
        "unregistered_proj_string" => match admit_horizontal(
            &EpsgCode::new("+proj=aea +lat_0=23 +lon_0=-96"),
            &reg,
        ) {
            Ok(_) => ExitCode::from(1),
            Err(e) => emit_refusal(e),
        },
        "vertical_navd88" => {
            let v = VerticalSpec {
                datum: "NAVD88".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            };
            match admit_vertical(&v, &v, &reg) {
                Ok(row) => {
                    println!("vertical_code={}", row.code);
                    ExitCode::SUCCESS
                }
                Err(e) => emit_refusal(e),
            }
        }
        "vertical_ngvd29" => {
            let bad = VerticalSpec {
                datum: "NGVD29".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            };
            let man = VerticalSpec {
                datum: "NAVD88".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            };
            match admit_vertical(&bad, &man, &reg) {
                Ok(_) => ExitCode::from(1),
                Err(e) => emit_refusal(e),
            }
        }
        "vertical_cgvd2013_no_epoch" => {
            let bad = VerticalSpec {
                datum: "CGVD2013".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            };
            let man = VerticalSpec {
                datum: "CGVD2013".to_owned(),
                units: "m".to_owned(),
                epoch: Some("2010.0".to_owned()),
            };
            match admit_vertical(&bad, &man, &reg) {
                Ok(_) => ExitCode::from(1),
                Err(e) => emit_refusal(e),
            }
        }
        "registry_bad_key" => {
            let bad = INITIAL_CRS_TOML.replacen("units = \"deg\"", "units = \"deg\"\nbogus = 1", 1);
            match Registry::parse_toml("crs.toml", bad.as_bytes()) {
                Ok(_) => ExitCode::from(1),
                Err(e) => emit_refusal(e),
            }
        }
        "receipt_sealed" => {
            let xf = CompiledTransform::plan(
                "stands",
                &EpsgCode::new("EPSG:4326"),
                &EpsgCode::new("EPSG:5070"),
                &reg,
            )
            .expect("plan");
            let rcpt = xf.receipt();
            println!(
                "axis_swap={} steps={} digest={}",
                rcpt.axis_swap,
                rcpt.steps.len(),
                rcpt.digest().to_hex()
            );
            ExitCode::SUCCESS
        }
        "transforms_row_digest" => {
            let xf = CompiledTransform::plan(
                "stands",
                &EpsgCode::new("EPSG:4269"),
                &EpsgCode::new("EPSG:5070"),
                &reg,
            )
            .expect("plan");
            let bytes = canonical::to_bytes(xf.receipt()).expect("p8");
            let expected = Digest32::derive("FMT-LB-1/transform", &bytes);
            assert_eq!(xf.receipt().digest(), expected);
            println!("transforms_row_digest={}", expected.to_hex());
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
