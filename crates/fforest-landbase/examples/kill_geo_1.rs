#![forbid(unsafe_code)]
//! Pure bytes-in / bytes-out CLI probe for `BD-146` (`KILL-GEO-1` checkpoint + oracle fallback,
//! `e2e/kill_geo_1_bet_lb_1.sh`). Strictly K0-pure (`s0k-io`): zero `std::fs`, zero `std::env`.

#[path = "../tests/common/mod.rs"]
mod common;
#[path = "../tests/kill_geo_1_support/mod.rs"]
mod kill_geo_1_support;

use std::collections::BTreeMap;
use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::canonical::{self, Value};
use fforest_core::ids::{AoaId, Digest32, GateRecordId, LandbaseId, Principal, SessionId};
use fforest_core::time::ForestTime;
use fforest_core::units::EvidenceClass;
use fforest_landbase::{Producer, encode};
use kill_geo_1_support::{
    GateRecordInput, GateVerdict, KILL_GEO_1_GATES, evaluate_kill_geo_1, verify_oracle_fallback,
    write_decision_entry_once,
};

fn default_author() -> Principal {
    Principal::Agent {
        program: "kill-geo-1-probe".to_owned(),
        model: "m2".to_owned(),
        version: "1".to_owned(),
        session: SessionId::new("kill-geo-1-probe").expect("session"),
    }
}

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

fn parse_gate_record_line(line: &str) -> Result<GateRecordInput, String> {
    let raw = line.as_bytes().to_vec();
    let val = canonical::decode(&raw).map_err(|e| format!("decode record: {e}"))?;
    let gate = val
        .get("gate")
        .and_then(Value::as_str)
        .ok_or("missing gate")?
        .to_owned();
    let milestone = val
        .get("milestone")
        .and_then(Value::as_str)
        .ok_or("missing milestone")?
        .to_owned();
    let scope = val
        .get("scope")
        .and_then(Value::as_str)
        .ok_or("missing scope")?
        .to_owned();
    let run = val
        .get("run")
        .and_then(Value::as_int)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("missing run")?;
    let host = val
        .get("host")
        .and_then(Value::as_str)
        .ok_or("missing host")?
        .to_owned();
    let verdict_s = val
        .get("verdict")
        .and_then(Value::as_str)
        .ok_or("missing verdict")?;
    let verdict = GateVerdict::parse(verdict_s).ok_or("unknown verdict")?;
    let anchored_us = val
        .get("anchored_at")
        .and_then(Value::as_int)
        .and_then(|n| i64::try_from(n).ok())
        .unwrap_or(0);
    let id: GateRecordId = Digest32::derive("FMT-GATEREC-1", &raw);
    Ok(GateRecordInput {
        gate,
        milestone,
        scope,
        run,
        host,
        verdict,
        anchored_at: ForestTime::from_micros(anchored_us),
        id,
        body_bytes: raw,
    })
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read stdin");
        return ExitCode::from(2);
    }
    let mut lines = input.lines();
    let Some(step) = lines.next().map(str::trim).filter(|s| !s.is_empty()) else {
        eprintln!("usage: printf '<decide|synthetic|fallback>\\n...' | kill_geo_1");
        return ExitCode::from(2);
    };

    match step {
        "decide" => {
            let mut records = Vec::new();
            for line in lines {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                match parse_gate_record_line(trimmed) {
                    Ok(r) => records.push(r),
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(8);
                    }
                }
            }
            let cutoff = ForestTime::from_micros(1_800_000_000_000_000);
            let ora = LandbaseId(Digest32::derive("TEST/oracle", b"fs1"));
            match evaluate_kill_geo_1(&records, cutoff, ora, "2026-12-29", &default_author()) {
                Ok(dec) => {
                    let mut store = BTreeMap::new();
                    if let Err(r) = write_decision_entry_once(
                        &mut store,
                        "docs/delivery/decisions/2026-12-29-kill-geo-1.json",
                        &dec.decision_entry_bytes,
                    ) {
                        eprintln!("write decision failed: {}", r.code());
                        return ExitCode::from(r.exit().0);
                    }
                    println!(
                        "{{\"kill\":\"{}\",\"fired\":{},\"outcome\":\"{:?}\",\"assessment\":\"{}\",\"support_bytes\":{},\"entry_root\":\"{}\",\"gates\":{}}}",
                        dec.assessment.kill.as_str(),
                        dec.fired,
                        dec.outcome,
                        dec.assessment_digest.to_hex(),
                        dec.support_bytes.len(),
                        dec.decision_entry_root.to_hex(),
                        dec.gate_verdicts.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(r) => {
                    eprintln!("{} {}", r.code(), r.where_().as_str());
                    ExitCode::from(r.exit().0)
                }
            }
        }
        "synthetic" => {
            let cutoff = ForestTime::from_micros(1_800_000_000_000_000);
            let t_ok = ForestTime::from_micros(1_790_000_000_000_000);
            let ora = LandbaseId(Digest32::derive("TEST/oracle", b"fs1"));
            let author = default_author();
            let mk_all = |v: [GateVerdict; 4]| -> Vec<GateRecordInput> {
                KILL_GEO_1_GATES
                    .iter()
                    .zip(v)
                    .map(|(&g, vd)| GateRecordInput::signed(g, "M2", "m2-scope", 1, "host-1", vd, t_ok))
                    .collect()
            };
            let d_pass = evaluate_kill_geo_1(
                &mk_all([GateVerdict::Pass; 4]),
                cutoff,
                ora,
                "2026-12-29",
                &author,
            )
            .expect("all pass");
            let d_fail = evaluate_kill_geo_1(
                &mk_all([GateVerdict::Pass, GateVerdict::Fail, GateVerdict::Pass, GateVerdict::Pass]),
                cutoff,
                ora,
                "2026-12-29",
                &author,
            )
            .expect("one fail");
            let d_pend = evaluate_kill_geo_1(
                &mk_all([GateVerdict::Pass, GateVerdict::Pass, GateVerdict::Pending, GateVerdict::Pass]),
                cutoff,
                ora,
                "2026-12-29",
                &author,
            )
            .expect("one pending");
            let mut missing = mk_all([GateVerdict::Pass; 4]);
            missing.pop();
            let d_miss = evaluate_kill_geo_1(&missing, cutoff, ora, "2026-12-29", &author)
                .expect("one missing");

            println!(
                "fired=[{},{},{},{}] assessment_bytes={}",
                d_pass.fired,
                d_fail.fired,
                d_pend.fired,
                d_miss.fired,
                d_fail.assessment_bytes.len()
            );
            if !d_pass.fired && d_fail.fired && d_pend.fired && d_miss.fired {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "fallback" => {
            let (bytes, id) = match (lines.next(), lines.next()) {
                (Some(id_hex), Some(bytes_hex)) if !id_hex.trim().is_empty() => {
                    let Ok(d) = Digest32::from_hex_full(id_hex.trim()) else {
                        eprintln!("invalid hex id {}", id_hex.trim());
                        return ExitCode::from(2);
                    };
                    let Ok(b) = decode_hex_bytes(bytes_hex) else {
                        eprintln!("invalid hex artifact bytes");
                        return ExitCode::from(2);
                    };
                    (b, LandbaseId(d))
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
                    let s = encode(&a).expect("encode oracle fallback");
                    (s.bytes, s.id)
                }
            };

            match verify_oracle_fallback(&bytes, &id) {
                Ok((tool, version)) => {
                    println!("ExternalOracle({tool}/{version}); Transferred; 259 on certify");
                    ExitCode::SUCCESS
                }
                Err(r) => {
                    eprintln!("fallback verify failed: {} {}", r.code(), r.where_().as_str());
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
