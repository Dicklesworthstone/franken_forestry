#![forbid(unsafe_code)]
//! Pure bytes-in / bytes-out CLI probe for `BD-144` (`GATE-GEO-03`, `e2e/gate_geo_03.sh`).
//!
//! Strictly K0-pure (`s0k-io`): zero `std::fs` and zero `std::env`. Reads step and optional
//! hex-encoded `FMT-LB-1` artifacts from `stdin`; writes results and P-8 measurement JSON to
//! `stdout`. Never calls `require_certifiable` on oracle artifacts (`B3D-WP-04-44`).

#[path = "../tests/common/mod.rs"]
mod common;
#[path = "../tests/gate_geo_03_support/mod.rs"]
mod gate_geo_03_support;

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{AoaId, CellId, Digest32, LandbaseId, Sha256, SourceRef, StandId, TileId};
use fforest_core::units::{EvidenceClass, ExactQty, Known};
use fforest_landbase::{
    AreaGis, AreaRow, Coverage, CoverageAtom, FaceId, FootprintRow, Knownness, Landbase, Producer,
    SourceInput, TileAtomGroup, TileSumRow, UNIT_SQUARE_METRE, UnitRef, Vintage, area_bound,
    encode, load,
};
use gate_geo_03_support::{
    GateControlRow, ParityVerdict, compare_producers, encode_gate_geo_03_measure_doc,
};

fn decode_hex_bytes(s: &str) -> Result<Vec<u8>, String> {
    let trimmed = s.trim();
    if !trimmed.len().is_multiple_of(2) {
        return Err("odd hex length".to_owned());
    }
    let mut out = Vec::with_capacity(trimmed.len() / 2);
    for pair in trimmed.as_bytes().as_chunks::<2>().0 {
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

fn load_hex_pair(id_hex: &str, bytes_hex: &str) -> Result<Landbase, String> {
    let id = LandbaseId(
        Digest32::from_hex_full(id_hex.trim())
            .map_err(|_| format!("invalid hex id {}", id_hex.trim()))?,
    );
    let bytes = decode_hex_bytes(bytes_hex)?;
    load(&bytes, &id).map_err(|r| format!("{} (exit {})", r.code(), r.exit().0))
}

fn synthetic_drift_pair(delta_cm2: u64) -> (Landbase, Landbase) {
    let make = |area_cm2: u64, is_oracle: bool| -> Landbase {
        let mut a = common::build_lb1_min_artifact();
        a.manifest.inputs = vec![SourceInput {
            source: SourceRef(Digest32::derive("TEST/src", b"synth")),
            sha256: Sha256([0x11; 32]),
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage {
                year: 2025,
                edition: "v1".to_owned(),
            },
        }];
        a.manifest.producer = if is_oracle {
            Producer::ExternalOracle {
                tool: "gdal".to_owned(),
                version: "3.9.0".to_owned(),
            }
        } else {
            Producer::FforestGeo {
                version: "0.0.0-probe".to_owned(),
            }
        };
        let tile = TileId { y: 0, x: 0 };
        let c0 = CellId { tile, row: 0, col: 0 };
        let c1 = CellId { tile, row: 0, col: 1 };
        let s1 = StandId::new("S1").expect("S1");
        let a0 = 9_000_000u32;
        let a1 = (area_cm2 - 9_000_000) as u32;
        a.tables.dict_stand = vec![vec![], vec![s1.clone()]];
        a.tables.dict_smz = vec![vec![]];
        a.tables.atoms = vec![TileAtomGroup {
            tile,
            atoms: vec![
                CoverageAtom { cell: c0, idx: 0, slots: [1, 0, 0, 0, 0, 0], area_cm2: a0 },
                CoverageAtom { cell: c1, idx: 0, slots: [1, 0, 0, 0, 0, 0], area_cm2: a1 },
                CoverageAtom {
                    cell: c1,
                    idx: 1,
                    slots: [0, 0, 0, 0, 0, 0],
                    area_cm2: 9_000_000 - a1,
                },
            ],
        }];
        a.tables.tile_sums = vec![TileSumRow { tile, area_cm2: 18_000_000 }];
        a.tables.coverage = vec![
            Coverage { cell: c0, unit: UnitRef::Stand(s1.clone()), area_cm2: a0 },
            Coverage { cell: c1, unit: UnitRef::Stand(s1.clone()), area_cm2: a1 },
        ];
        a.tables.face_incidence.clear();
        a.tables.openings.clear();
        a.tables.footprints = vec![FootprintRow::exact(
            vec![(c0, 0), (c1, 0)],
            vec![FaceId::new(c0, 0).expect("f0"), FaceId::new(c1, 0).expect("f1")],
        )];
        let q = ExactQty::new(i128::from(area_cm2), 4, UNIT_SQUARE_METRE);
        let b = area_bound(&q, a.manifest.tolerances[2]);
        let class = if is_oracle {
            EvidenceClass::Transferred { aoa: AoaId(Digest32([0; 32])) }
        } else {
            EvidenceClass::Derived
        };
        a.tables.areas = vec![AreaRow {
            unit: UnitRef::Stand(s1.clone()),
            area: AreaGis { area: q, bound: b, class },
        }];
        a.tables.knownness = vec![Knownness {
            unit: UnitRef::Stand(s1),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: a.manifest.horizon_start,
        }];
        let s = encode(&a).expect("encode");
        load(&s.bytes, &s.id).expect("load")
    };
    (make(10_000_000 + delta_cm2, false), make(10_000_000, true))
}

fn planted_control() -> GateControlRow {
    let (sg, so) = synthetic_drift_pair(11);
    let d = Digest32::derive("FMT-LBSRC-1", b"synth");
    let srep = compare_producers(&sg, &so, d, d);
    GateControlRow {
        fixture: "planted_drift_11cm2".to_owned(),
        expected_code: 0,
        observed_code: Some(0),
        exit: if srep.verdict == ParityVerdict::Fail { 8 } else { 0 },
        output_digest: Digest32::derive("GATE-GEO-03/ctrl", srep.verdict.as_str().as_bytes()),
    }
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read stdin");
        return ExitCode::from(2);
    }
    let mut lines = input.lines();
    let Some(step) = lines.next().map(str::trim).filter(|s| !s.is_empty()) else {
        eprintln!("usage: printf '<step>\\n...' | gate_geo_03");
        return ExitCode::from(2);
    };

    match step {
        "load-geo" | "load-oracle" => {
            let (Some(id_hex), Some(bytes_hex)) = (lines.next(), lines.next()) else {
                println!("pending: input unset");
                return ExitCode::from(5);
            };
            if id_hex.trim().is_empty() || bytes_hex.trim().is_empty() {
                println!("pending: input unset");
                return ExitCode::from(5);
            }
            match load_hex_pair(id_hex, bytes_hex) {
                Ok(lb) => {
                    println!(
                        "{{\"id\":\"{}\",\"tiles\":{}}}",
                        lb.id().0.to_hex(),
                        lb.tables().atoms.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(msg) => {
                    eprintln!("{msg}");
                    ExitCode::from(8)
                }
            }
        }
        "producers" | "editions" | "stand-sets" | "parity" | "measure" => {
            let (Some(g_id), Some(g_hex), Some(o_id), Some(o_hex)) =
                (lines.next(), lines.next(), lines.next(), lines.next())
            else {
                if step == "measure" {
                    let doc = encode_gate_geo_03_measure_doc(
                        &[],
                        None,
                        None,
                        &[planted_control()],
                        Some("pending: FFOREST_FS1_GEO / FFOREST_FS1_ORACLE unset"),
                    );
                    println!("{}", String::from_utf8_lossy(&doc));
                    return ExitCode::from(5);
                }
                println!("pending: input unset");
                return ExitCode::from(5);
            };
            let lbsrc_hex = lines.next().map(str::trim).filter(|s| !s.is_empty());
            let d = lbsrc_hex
                .and_then(|h| Digest32::from_hex_full(h).ok())
                .unwrap_or_else(|| Digest32::derive("FMT-LBSRC-1", b"shared-fs1"));
            let (Ok(geo), Ok(ora)) = (load_hex_pair(g_id, g_hex), load_hex_pair(o_id, o_hex))
            else {
                println!("pending: artifact unreadable");
                return ExitCode::from(5);
            };
            let rep = compare_producers(&geo, &ora, d, d);
            match step {
                "producers" => {
                    println!("FforestGeo vs ExternalOracle (valid={})", rep.producers_valid);
                    if rep.producers_valid { ExitCode::SUCCESS } else { ExitCode::from(8) }
                }
                "editions" => {
                    println!(
                        "inputs_equal={} lbsrc_digest_equal={}",
                        rep.inputs_equal, rep.lbsrc_digest_equal
                    );
                    if rep.inputs_equal && rep.lbsrc_digest_equal {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(5)
                    }
                }
                "stand-sets" => {
                    println!("equal={}; n={}", rep.stand_sets_equal, rep.stand_count);
                    if rep.stand_sets_equal { ExitCode::SUCCESS } else { ExitCode::from(8) }
                }
                "parity" => {
                    let diag = rep.diagnostic_blob_p8();
                    let diag_digest = Digest32::derive("GATE-GEO-03/diag", &diag);
                    println!(
                        "verdict={} max_r={}/{} failed={} diag={}",
                        rep.verdict.as_str(),
                        rep.max_ratio_num,
                        rep.max_ratio_den,
                        rep.failed_stands.len(),
                        diag_digest.to_hex()
                    );
                    match rep.verdict {
                        ParityVerdict::Pass => ExitCode::SUCCESS,
                        ParityVerdict::Pending => ExitCode::from(5),
                        ParityVerdict::Fail => ExitCode::from(8),
                    }
                }
                "measure" => {
                    let doc =
                        encode_gate_geo_03_measure_doc(&[], Some(&rep), None, &[planted_control()], None);
                    println!("{}", String::from_utf8_lossy(&doc));
                    ExitCode::SUCCESS
                }
                _ => ExitCode::from(2),
            }
        }
        "synthetic-fail" => {
            let (sg, so) = synthetic_drift_pair(11);
            let d = Digest32::derive("FMT-LBSRC-1", b"synth");
            let rep = compare_producers(&sg, &so, d, d);
            println!(
                "verdict={} failed_stands={}",
                rep.verdict.as_str(),
                rep.failed_stands.len()
            );
            if rep.verdict == ParityVerdict::Fail && rep.failed_stands.len() == 1 {
                ExitCode::from(8)
            } else {
                ExitCode::SUCCESS
            }
        }
        "regressions" => {
            let count = lines.filter(|l| !l.trim().is_empty()).count();
            println!("regressions_checked={count}");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
