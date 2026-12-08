//! Deterministic CLI probe for `BD-122` (`e2e/landbase_load.sh`).

#[path = "../tests/common/mod.rs"]
mod common;

use std::io::{self, Read};
use std::process::ExitCode;

use common::{build_lb1_min_artifact, build_lb1_min_sealed, locate_table_slice};
use fforest_core::ids::{AoaId, Digest32, LandbaseId, StandId};
use fforest_core::refusal::{
    REF_130, REF_131, REF_132, REF_134, REF_135, REF_136, REF_138, REF_157, row as refusal_row,
};
use fforest_core::units::{EvidenceClass, ExactQty, Known};
use fforest_landbase::{
    Producer, UNIT_SQUARE_METRE, UnitRef, aoa_for_landbase, area_bound, encode, encode_structural,
    load,
};

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read step from stdin");
        return ExitCode::from(2);
    }
    let step = input.trim();
    if step.is_empty() {
        eprintln!("usage: printf '<step>\\n' | load_probe");
        return ExitCode::from(2);
    }

    match step {
        "load_ok" => {
            let sealed = build_lb1_min_sealed();
            let lb = load(&sealed.bytes, &sealed.id).expect("load_ok");
            println!("{{\"id\":\"{}\"}}", lb.id().0.to_hex());
        }
        "bad_root" => {
            let sealed = build_lb1_min_sealed();
            let err = load(&sealed.bytes, &LandbaseId(Digest32([0x55; 32]))).unwrap_err();
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            return ExitCode::from(err.exit().0);
        }
        "planted_leak" => {
            let mut a = build_lb1_min_artifact();
            a.tables.atoms[0].atoms[0].area_cm2 = 8_999_984;
            let s = encode_structural(&a).expect("encode_structural");
            let err = load(&s.bytes, &s.id).unwrap_err();
            println!(
                "{{\"code\":{},\"exit\":{},\"where\":\"{}\"}}",
                err.code().0,
                err.exit().0,
                err.where_().as_str()
            );
            return ExitCode::from(err.exit().0);
        }
        "digest_before_inv" => {
            let mut a = build_lb1_min_artifact();
            a.tables.atoms[0].atoms[0].area_cm2 = 8_999_984;
            let mut s = encode_structural(&a).expect("encode_structural");
            let (_, ts_off, _) = locate_table_slice(&s.bytes, "tile_sums");
            s.bytes[ts_off + 6 + 8] ^= 0x01;
            let err = load(&s.bytes, &s.id).unwrap_err();
            println!(
                "{{\"code\":{},\"exit\":{},\"what\":\"{}\"}}",
                err.code().0,
                err.exit().0,
                err.what()
            );
            return ExitCode::from(err.exit().0);
        }
        "area_class_mismatch" => {
            let mut a = build_lb1_min_artifact();
            a.tables.areas[0].area.class = EvidenceClass::Transferred {
                aoa: AoaId(Digest32([0; 32])),
            };
            let s = encode(&a).expect("encode");
            let err = load(&s.bytes, &s.id).unwrap_err();
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            return ExitCode::from(err.exit().0);
        }
        "area_bound" => {
            let q = ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE);
            let b = area_bound(&q, 100);
            println!("{{\"bound_cm2\":{}}}", b.mantissa);
            if b.mantissa != 1_801 {
                return ExitCode::from(8);
            }
        }
        "oracle_transferred" => {
            let mut a = build_lb1_min_artifact();
            a.manifest.producer = Producer::ExternalOracle {
                tool: "gdal".to_owned(),
                version: "3.9.0".to_owned(),
            };
            for r in &mut a.tables.areas {
                r.area.class = EvidenceClass::Transferred {
                    aoa: AoaId(Digest32([0; 32])),
                };
            }
            let s = encode(&a).expect("encode oracle");
            let lb = load(&s.bytes, &s.id).expect("load oracle");
            let exp_aoa = aoa_for_landbase(&s.id);
            let Known::Is(ag) = lb.area_gis(&UnitRef::Stand(StandId::new("S1").unwrap())) else {
                return ExitCode::from(8);
            };
            let ok = ag.class == EvidenceClass::Transferred { aoa: exp_aoa };
            println!("{{\"transferred\":{},\"aoa\":\"{}\"}}", ok, exp_aoa.0.to_hex());
            if !ok {
                return ExitCode::from(8);
            }
        }
        "refusal_rows" => {
            let codes = [
                REF_130, REF_131, REF_132, REF_134, REF_135, REF_136, REF_138, REF_157,
            ];
            let all_null = codes
                .iter()
                .all(|&c| refusal_row(c).is_some_and(|r| r.fix_cmd.is_none()));
            println!("{{\"rows\":{},\"fix_cmd_all_null\":{}}}", codes.len(), all_null);
            if !all_null {
                return ExitCode::from(8);
            }
        }
        other => {
            eprintln!("unknown step: {other}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
