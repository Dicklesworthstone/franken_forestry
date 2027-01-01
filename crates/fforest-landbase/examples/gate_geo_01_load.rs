#![forbid(unsafe_code)]
//! Pure bytes-in / bytes-out main-closure probe for `BD-142` (`GATE-GEO-01`, `e2e/gate_geo_01.sh`).
//!
//! Strictly K0-pure (`s0k-io`): zero `std::fs` and zero `std::env`. Commands and optional
//! hex-encoded `FMT-LB-1` payloads arrive on `stdin`; results print to `stdout`.
//! Never calls `require_certifiable` on oracle comparison artifacts (`B3D-WP-04-44`).

#[path = "../tests/common/mod.rs"]
mod common;

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::ids::{AoaId, Digest32, LandbaseId, SmzId};
use fforest_core::units::{EvidenceClass, Known};
use fforest_landbase::{Landbase, LandbaseView, Producer, UnitRef, encode, encode_structural, load};

fn decode_hex_bytes(s: &str) -> Result<Vec<u8>, String> {
    let trimmed = s.trim();
    if !trimmed.len().is_multiple_of(2) {
        return Err("odd hex length".to_owned());
    }
    let bytes = trimmed.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        let hi = (pair[0] as char)
            .to_digit(16)
            .ok_or_else(|| "invalid hex".to_owned())?;
        let lo = (pair[1] as char)
            .to_digit(16)
            .ok_or_else(|| "invalid hex".to_owned())?;
        out.push(((hi << 4) | lo) as u8);
    }
    Ok(out)
}

fn overlap_kat_summary(lb: &Landbase) -> Result<(u64, u64, u64), String> {
    let smz_a = UnitRef::Smz(SmzId::new("A").map_err(|_| "bad smz A")?);
    let smz_b = UnitRef::Smz(SmzId::new("B").map_err(|_| "bad smz B")?);
    let Known::Is(cov_a) = lb.coverage(smz_a) else {
        return Err("missing coverage for SMZ A".to_owned());
    };
    let Known::Is(cov_b) = lb.coverage(smz_b) else {
        return Err("missing coverage for SMZ B".to_owned());
    };
    let area_a: u64 = cov_a.iter().map(|c| u64::from(c.area_cm2)).sum();
    let area_b: u64 = cov_b.iter().map(|c| u64::from(c.area_cm2)).sum();

    let mut union_ab = 0u64;
    for group in &lb.tables().atoms {
        for atom in &group.atoms {
            let smz_slot = atom.slots[2] as usize;
            if let Some(members) = lb.tables().dict_smz.get(smz_slot)
                && members.iter().any(|m| m.as_str() == "A" || m.as_str() == "B")
            {
                union_ab += u64::from(atom.area_cm2);
            }
        }
    }
    Ok((area_a, area_b, union_ab))
}

fn load_from_hex_pair(id_hex: &str, bytes_hex: &str) -> Result<Landbase, (u8, String)> {
    let id = LandbaseId(
        Digest32::from_hex_full(id_hex.trim())
            .map_err(|_| (2u8, format!("invalid hex id {}", id_hex.trim())))?,
    );
    let bytes = decode_hex_bytes(bytes_hex).map_err(|e| (2u8, e))?;
    load(&bytes, &id).map_err(|r| (r.exit().0, format!("{} {}", r.code(), r.where_().as_str())))
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read command from stdin");
        return ExitCode::from(2);
    }
    let mut lines = input.lines();
    let Some(step) = lines.next().map(str::trim).filter(|s| !s.is_empty()) else {
        eprintln!("usage: printf '<overlap-kat|tiles|planted-130>\\n...' | gate_geo_01_load");
        return ExitCode::from(2);
    };

    match step {
        "overlap-kat" => {
            let lb = match (lines.next(), lines.next()) {
                (Some(id_hex), Some(bytes_hex)) if !id_hex.trim().is_empty() => {
                    match load_from_hex_pair(id_hex, bytes_hex) {
                        Ok(lb) => lb,
                        Err((rc, msg)) => {
                            println!("{msg}");
                            return ExitCode::from(rc);
                        }
                    }
                }
                _ => {
                    let mut a = common::build_lb1_min_artifact();
                    a.manifest.producer = Producer::ExternalOracle {
                        tool: "gdal".to_owned(),
                        version: "3.9.0".to_owned(),
                    };
                    for r in &mut a.tables.areas {
                        r.area.class = EvidenceClass::Transferred {
                            aoa: AoaId(Digest32([0; 32])),
                        };
                    }
                    let s = encode(&a).expect("encode oracle KAT");
                    load(&s.bytes, &s.id).expect("load oracle KAT")
                }
            };
            match overlap_kat_summary(&lb) {
                Ok((a, b, u)) => {
                    println!("{a},{b},{u}");
                    if (a, b, u) == (10, 10, 15) {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(8)
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(8)
                }
            }
        }
        "tiles" => {
            let (Some(id_hex), Some(bytes_hex)) = (lines.next(), lines.next()) else {
                println!("pending: input unset");
                return ExitCode::from(5);
            };
            if id_hex.trim().is_empty() || bytes_hex.trim().is_empty() {
                println!("pending: input unset");
                return ExitCode::from(5);
            }
            match load_from_hex_pair(id_hex, bytes_hex) {
                Ok(lb) => {
                    let tiles = lb.tables().atoms.len();
                    let total_cm2: u64 = lb.tables().tile_sums.iter().map(|t| t.area_cm2).sum();
                    println!(
                        "{{\"id\":\"{}\",\"tiles\":{},\"total_cm2\":{},\"conserved\":true}}",
                        lb.id().0.to_hex(),
                        tiles,
                        total_cm2
                    );
                    ExitCode::SUCCESS
                }
                Err((rc, msg)) => {
                    println!("{msg}");
                    ExitCode::from(rc)
                }
            }
        }
        "planted-130" => {
            let mut a = common::build_lb1_min_artifact();
            a.tables.atoms[0].atoms[0].area_cm2 += 1;
            let s = encode_structural(&a).expect("re-seal planted non-conserving tile");
            match load(&s.bytes, &s.id) {
                Ok(_) => {
                    println!("UNEXPECTED_LOAD_OK");
                    ExitCode::SUCCESS
                }
                Err(r) => {
                    println!(
                        "{{\"code\":\"{}\",\"exit\":{},\"where\":\"{}\"}}",
                        r.code(),
                        r.exit().0,
                        r.where_().as_str()
                    );
                    ExitCode::from(r.exit().0)
                }
            }
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
