//! BD-058 e2e probe (`p8_probe`): exercises `fforest_core::canonical` P-8 JSON encoding/decoding
//! with zero `std::{env,fs,net,time}` capabilities (INV-CX-1).
//! Reads raw input from stdin:
//! - `STEP:<name>` runs a built-in golden/drive/DTO step and prints canonical JSON + `sha256=<hex>`;
//! - any other bytes are decoded as P-8, re-encoded, verified byte-identical, and printed with `sha256=<hex>`.
//! Decode/encode failures print `FFOREST-REF-218 ...` to stderr and exit 8.
#![forbid(unsafe_code)]

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::canonical::{Value, decode, encode, from_bytes, hex_bytes, obj, to_bytes, variant};
use fforest_core::ids::{
    BaselineId, Digest32, FootprintGranularity, FootprintRef, LandbaseId, ModelId, Principal,
    PrincipalId, SemVer,
};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, YearFraction};

fn roundtrip_raw(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let val = decode(bytes).map_err(|e| e.to_string())?;
    let out = encode(&val).map_err(|e| e.to_string())?;
    if out != bytes {
        return Err(format!(
            "FFOREST-REF-218 DigestMismatch: re-encoded bytes differ (len {} vs {})",
            out.len(),
            bytes.len()
        ));
    }
    Ok(out)
}

fn run_step(name: &str) -> Result<Vec<u8>, String> {
    let hex = "ab".repeat(32);
    match name {
        "golden_137" => {
            let v = obj([
                ("ä", Value::str("line\n\"q\"\\/\u{1}")),
                ("z", Value::Float(-0.0)),
                ("big", Value::BigInt(i128::MAX)),
                (
                    "b",
                    Value::Array(vec![
                        Value::Float(1e-6),
                        Value::Float(1e-7),
                        Value::Float(1e20),
                        Value::Float(1e21),
                    ]),
                ),
                ("a", Value::Int(1)),
            ]);
            let bytes = encode(&v).map_err(|e| e.to_string())?;
            roundtrip_raw(&bytes)
        }
        "fmt_gaterec" => {
            let v = obj([
                ("gate", Value::str("GATE-UNIT-01")),
                ("inputs", Value::Array(vec![Value::str(&hex)])),
                ("met", Value::Bool(true)),
            ]);
            let bytes = encode(&v).map_err(|e| e.to_string())?;
            roundtrip_raw(&bytes)
        }
        "fmt_surf" => {
            let v = obj([
                ("verb", Value::str("units list")),
                ("version", Value::Int(1)),
                ("world", Value::str("Sim")),
            ]);
            let bytes = encode(&v).map_err(|e| e.to_string())?;
            roundtrip_raw(&bytes)
        }
        "fmt_millu" => {
            let v = obj([
                (
                    "nodes",
                    Value::Array(vec![obj([
                        ("id", Value::str("analog-1")),
                        ("jurisdiction", variant("Us", hex_bytes(b"TX"))),
                    ])]),
                ),
                ("version", Value::Int(1)),
            ]);
            let bytes = encode(&v).map_err(|e| e.to_string())?;
            roundtrip_raw(&bytes)
        }
        "fmt_faintent" => {
            let v = obj([
                ("amount", Value::BigInt(i128::MAX)),
                ("basis", Value::str(&hex)),
                ("unit", Value::str("USD")),
            ]);
            let bytes = encode(&v).map_err(|e| e.to_string())?;
            roundtrip_raw(&bytes)
        }
        "fmt_settle" => {
            let v = obj([
                ("forecast", Value::str(&hex)),
                ("resolution", Value::Null),
                ("status", Value::str("missing")),
            ]);
            let bytes = encode(&v).map_err(|e| e.to_string())?;
            roundtrip_raw(&bytes)
        }
        "footprint_exact" => {
            let fp = FootprintRef {
                landbase: LandbaseId(Digest32([0x11; 32])),
                atoms: Digest32([0x22; 32]),
                granularity: FootprintGranularity::ExactFaces {
                    faces: Digest32([0x33; 32]),
                },
            };
            let bytes = to_bytes(&fp).map_err(|e| e.to_string())?;
            let back: FootprintRef = from_bytes(&bytes).map_err(|e| e.to_string())?;
            if back != fp {
                return Err("FFOREST-REF-218 DigestMismatch: FootprintRef exact roundtrip mismatch".into());
            }
            Ok(bytes)
        }
        "footprint_envelope" => {
            let fp = FootprintRef {
                landbase: LandbaseId(Digest32([0x11; 32])),
                atoms: Digest32([0x22; 32]),
                granularity: FootprintGranularity::ConservativeEnvelope {
                    faces: Digest32([0x33; 32]),
                    area_slack_cm2: 4200,
                },
            };
            let bytes = to_bytes(&fp).map_err(|e| e.to_string())?;
            let back: FootprintRef = from_bytes(&bytes).map_err(|e| e.to_string())?;
            if back != fp {
                return Err("FFOREST-REF-218 DigestMismatch: FootprintRef envelope roundtrip mismatch".into());
            }
            Ok(bytes)
        }
        "principal_id" => {
            let p1 = Principal::Model {
                id: ModelId::new("fvs-sn").map_err(|e| e.to_string())?,
                version: SemVer {
                    major: 1,
                    minor: 2,
                    patch: 3,
                },
            };
            let p2 = Principal::Baseline {
                id: BaselineId::new("b0").map_err(|e| e.to_string())?,
            };
            let id1 = PrincipalId::of(&p1).map_err(|e| e.to_string())?;
            let id2 = PrincipalId::of(&p2).map_err(|e| e.to_string())?;
            let v = obj([
                ("baseline_id", Value::str(id2.0.to_hex())),
                ("model_id", Value::str(id1.0.to_hex())),
            ]);
            encode(&v).map_err(|e| e.to_string())
        }
        "forest_time" => {
            let t = ForestTime::from_micros(1_735_689_600_000_000);
            let bytes = to_bytes(&t).map_err(|e| e.to_string())?;
            let back: ForestTime = from_bytes(&bytes).map_err(|e| e.to_string())?;
            if back != t {
                return Err("FFOREST-REF-218 DigestMismatch: ForestTime roundtrip mismatch".into());
            }
            Ok(bytes)
        }
        "year_fraction" => {
            let yf = YearFraction::new_checked(3, 4).map_err(|e| format!("{e:?}"))?;
            let bytes = to_bytes(&yf).map_err(|e| e.to_string())?;
            let back: YearFraction = from_bytes(&bytes).map_err(|e| e.to_string())?;
            if back != yf {
                return Err("FFOREST-REF-218 DigestMismatch: YearFraction roundtrip mismatch".into());
            }
            Ok(bytes)
        }
        "encode_nonfinite" => {
            let err = encode(&Value::Float(f64::NAN))
                .err()
                .ok_or_else(|| "expected NaN encode refusal".to_owned())?;
            Err(err.to_string())
        }
        other => Err(format!("unknown p8_probe step: {other}")),
    }
}

fn main() -> ExitCode {
    let mut input = Vec::new();
    if io::stdin().read_to_end(&mut input).is_err() {
        eprintln!("p8_probe: stdin read failed");
        return ExitCode::from(5);
    }
    let result = if let Some(rest) = input.strip_prefix(b"STEP:") {
        let name = String::from_utf8_lossy(rest).trim().to_owned();
        run_step(&name)
    } else {
        roundtrip_raw(&input)
    };
    match result {
        Ok(bytes) => {
            let digest = sha256(&bytes).to_hex();
            let text = String::from_utf8_lossy(&bytes);
            println!("bytes={text}");
            println!("len={}", bytes.len());
            println!("sha256={digest}");
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::from(8)
        }
    }
}
