//! BD-058 e2e probe (`p8_probe`): exercises `fforest_core::canonical` P-8 JSON encoding/decoding
//! with zero `std::{env,fs,net,time}` capabilities (INV-CX-1).
//! Reads raw input from stdin:
//! - `STEP:<name>` runs a built-in golden/drive/DTO step and prints canonical JSON + `sha256=<hex>`;
//! - any other bytes are decoded as P-8, re-encoded, verified byte-identical, and printed with `sha256=<hex>`.
//!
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

const GOLDEN_BYTES: &[u8] = include_bytes!("../tests/fixtures/canonical/p8_golden.json");
const GOLDEN_SHA: &str = "920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83";

fn run_all() -> ExitCode {
    let mut failed = false;
    let mut emit = |step: &str, payload: &[u8], expected: &str, observed: &str, ok: bool, exit_code: u8| {
        if !ok {
            failed = true;
        }
        let line = obj([
            ("bead", Value::str("BD-058")),
            ("exit_code", Value::Int(i128::from(exit_code))),
            ("expected", Value::str(expected)),
            ("input_sha256", Value::str(sha256(payload).to_hex())),
            ("observed", Value::str(observed)),
            ("step", Value::str(step)),
            ("verdict", Value::str(if ok { "pass" } else { "fail" })),
        ]);
        println!(
            "{}",
            String::from_utf8(encode(&line).expect("encode")).expect("utf8")
        );
    };

    // 1. Committed 137-byte golden fixture file.
    match roundtrip_raw(GOLDEN_BYTES) {
        Ok(b) => {
            let dig = sha256(&b).to_hex();
            let obs = format!("len={} sha256={dig}", b.len());
            let ok = b.len() == 137 && dig == GOLDEN_SHA;
            emit("golden_137_file", GOLDEN_BYTES, &format!("exit 0, len=137, sha256={GOLDEN_SHA}"), &obs, ok, 0);
        }
        Err(e) => emit("golden_137_file", GOLDEN_BYTES, &format!("exit 0, len=137, sha256={GOLDEN_SHA}"), &e, false, 8),
    }

    // 2. Built-in accept steps.
    let accept_cases: [(&str, &str, &str, &str); 11] = [
        ("golden_137_encode", "golden_137", "exit 0, len=137, sha256=920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83", GOLDEN_SHA),
        ("fmt_gaterec_drive", "fmt_gaterec", "exit 0, P-8 roundtrip", "GATE-UNIT-01"),
        ("fmt_surf_drive", "fmt_surf", "exit 0, P-8 roundtrip", "units list"),
        ("fmt_millu_drive", "fmt_millu", "exit 0, Us(*b\"TX\") encodes as {\"Us\":\"5458\"}", "{\"Us\":\"5458\"}"),
        ("fmt_faintent_drive", "fmt_faintent", "exit 0, P-8 roundtrip", "170141183460469231731687303715884105727"),
        ("fmt_settle_drive", "fmt_settle", "exit 0, P-8 roundtrip", "\"resolution\":null"),
        ("footprint_exact_golden", "footprint_exact", "exit 0, ExactFaces P-8 roundtrip", "\"ExactFaces\":{\"faces\":\"33"),
        ("footprint_envelope_golden", "footprint_envelope", "exit 0, ConservativeEnvelope P-8 roundtrip", "\"area_slack_cm2\":4200"),
        ("principal_id_golden", "principal_id", "exit 0, PrincipalId::of derivation", "\"model_id\":\""),
        ("forest_time_golden", "forest_time", "exit 0, ForestTime P-8 roundtrip", "bytes=1735689600000000"),
        ("year_fraction_golden", "year_fraction", "exit 0, YearFraction P-8 roundtrip", "{\"den\":4,\"num\":\"3\"}"),
    ];
    for (step, key, expected, needle) in accept_cases {
        let payload = format!("STEP:{key}");
        match run_step(key) {
            Ok(b) => {
                let dig = sha256(&b).to_hex();
                let obs = format!("bytes={} len={} sha256={dig}", String::from_utf8_lossy(&b), b.len());
                let ok = obs.contains(needle);
                emit(step, payload.as_bytes(), expected, &obs, ok, 0);
            }
            Err(e) => emit(step, payload.as_bytes(), expected, &e, false, 8),
        }
    }

    // 3. 12 non-canonical / malformed rejections (each must refuse FFOREST-REF-218, exit 8).
    let reject_cases: [(&str, &[u8], &str); 12] = [
        ("reject_whitespace", br#"{"a": 1}"#, "exit 8, FFOREST-REF-218 on whitespace"),
        ("reject_trailing_newline", b"{\"a\":1}\n", "exit 8, FFOREST-REF-218 on trailing newline"),
        ("reject_bom", b"\xef\xbb\xbf{\"a\":1}", "exit 8, FFOREST-REF-218 on UTF-8 BOM"),
        ("reject_unsorted_keys", br#"{"b":1,"a":2}"#, "exit 8, FFOREST-REF-218 on unsorted keys"),
        ("reject_duplicate_keys", br#"{"a":1,"a":2}"#, "exit 8, FFOREST-REF-218 on duplicate keys"),
        ("reject_escaped_slash", br#""\/""#, "exit 8, FFOREST-REF-218 on escaped slash"),
        ("reject_uppercase_hex", br#""\u001F""#, "exit 8, FFOREST-REF-218 on uppercase hex escape"),
        ("reject_unpaired_surrogate", br#""\ud800""#, "exit 8, FFOREST-REF-218 on unpaired surrogate"),
        ("reject_noncanonical_float_1_0", b"1.0", "exit 8, FFOREST-REF-218 on noncanonical float 1.0"),
        ("reject_negative_zero", b"-0", "exit 8, FFOREST-REF-218 on -0"),
        ("reject_literal_control", b"\"a\nb\"", "exit 8, FFOREST-REF-218 on literal control byte"),
        ("reject_nonfinite_encode", b"STEP:encode_nonfinite", "exit 8, FFOREST-REF-218 on NaN encode"),
    ];
    for (step, payload, expected) in reject_cases {
        let res = if let Some(rest) = payload.strip_prefix(b"STEP:") {
            run_step(String::from_utf8_lossy(rest).trim())
        } else {
            roundtrip_raw(payload)
        };
        match res {
            Err(e) => {
                let ok = e.contains("FFOREST-REF-218");
                emit(step, payload, expected, &e, ok, 8);
            }
            Ok(b) => emit(step, payload, expected, &format!("unexpected Ok({})", String::from_utf8_lossy(&b)), false, 0),
        }
    }

    if failed { ExitCode::from(8) } else { ExitCode::SUCCESS }
}

fn main() -> ExitCode {
    let mut input = Vec::new();
    if io::stdin().read_to_end(&mut input).is_err() {
        eprintln!("p8_probe: stdin read failed");
        return ExitCode::from(5);
    }
    let trimmed = String::from_utf8_lossy(&input);
    if trimmed.trim().is_empty() || trimmed.trim() == "all" || trimmed.trim() == "STEP:all" {
        return run_all();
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
