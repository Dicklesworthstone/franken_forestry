//! BD-044 E2E probe: pure stdin/stdout NDJSON processor for FMT-CLAIM-1/2 codecs,
//! card interval semantics, FMT-CAS-1 roots, planted rejections and mutated-byte
//! corpus lines (INV-CX-1: zero `std::{fs,net,env,time}`).
#![forbid(unsafe_code)]

use fforest_claim::claim::codec::{
    self, DecodedClaim, LegacyRepresentationV1,
};
use fforest_claim::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use fforest_claim::claim::representation::{CodeClassTable, Representation};
use fforest_core::canonical::{self, Value};
use fforest_core::ids::{ClaimId, CodeClassId, CodeId, Digest32, SubjectRef};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeInterval};
use fforest_core::units::{ExactQty, MeasUnit, Ratio};
use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

fn default_code_table() -> CodeClassTable {
    CodeClassTable::new(vec![
        (
            CodeClassId::new("site_class").unwrap(),
            BTreeSet::from([
                CodeId::new("I").unwrap(),
                CodeId::new("II").unwrap(),
                CodeId::new("III").unwrap(),
            ]),
        ),
        (
            CodeClassId::new("hazard").unwrap(),
            BTreeSet::from([
                CodeId::new("low").unwrap(),
                CodeId::new("high").unwrap(),
            ]),
        ),
    ])
    .unwrap()
}

fn decode_hex(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) {
        return Err("odd hex length".into());
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for pair in bytes.chunks_exact(2) {
        let hi = nibble(pair[0]).ok_or_else(|| "bad hex nibble".to_owned())?;
        let lo = nibble(pair[1]).ok_or_else(|| "bad hex nibble".to_owned())?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[usize::from(b >> 4)] as char);
        out.push(HEX[usize::from(b & 0x0f)] as char);
    }
    out
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn handle_request(line: &str, table: &CodeClassTable) -> String {
    let parsed = match canonical::decode(line.as_bytes()) {
        Ok(v) => v,
        Err(e) => {
            return format!(
                "{{\"error\":{},\"ok\":false}}",
                json_escape(&format!("invalid request JSON: {e}"))
            );
        }
    };
    let op = parsed.get("op").and_then(Value::as_str).unwrap_or("");
    let hex = parsed.get("hex").and_then(Value::as_str).unwrap_or("");
    let bytes = match decode_hex(hex) {
        Ok(b) => b,
        Err(e) => {
            return format!("{{\"error\":{},\"ok\":false}}", json_escape(&e));
        }
    };
    let input_sha256 = sha256(&bytes).to_string();

    match op {
        "decode" => {
            let kind = parsed.get("kind").and_then(Value::as_str).unwrap_or("claim");
            match kind {
                "claim" => match codec::decode_with_table(&bytes, table) {
                    Ok(DecodedClaim::V2(c)) => {
                        let re = codec::encode_v2(&c).unwrap();
                        let round_trip = re == bytes;
                        format!(
                            "{{\"enclosure_certified\":{},\"id\":{},\"input_sha256\":{},\"ok\":true,\"round_trip\":{},\"version\":2}}",
                            c.enclosure_certified(),
                            json_escape(&c.id.0.to_hex()),
                            json_escape(&input_sha256),
                            round_trip
                        )
                    }
                    Ok(DecodedClaim::V1(c)) => {
                        let re = codec::encode_v1(&c);
                        let round_trip = re == bytes;
                        let is_descriptive = matches!(c.repr(), LegacyRepresentationV1::Interval(_));
                        format!(
                            "{{\"descriptive_interval\":{},\"id\":{},\"input_sha256\":{},\"ok\":true,\"round_trip\":{},\"version\":1}}",
                            is_descriptive,
                            json_escape(&c.id().0.to_hex()),
                            json_escape(&input_sha256),
                            round_trip
                        )
                    }
                    Err(r) => format!(
                        "{{\"code\":{},\"exit\":{},\"input_sha256\":{},\"ok\":false}}",
                        r.code().0,
                        r.exit().0,
                        json_escape(&input_sha256)
                    ),
                },
                "qtyspec" => sub_round_trip(&bytes, &input_sha256, codec::decode_qty_spec, codec::encode_qty_spec),
                "validitybox" => sub_round_trip(&bytes, &input_sha256, codec::decode_validity_box, codec::encode_validity_box),
                "principal" => sub_round_trip(&bytes, &input_sha256, codec::decode_principal, codec::encode_principal),
                "distspec" => sub_round_trip(&bytes, &input_sha256, codec::decode_dist_spec, codec::encode_dist_spec),
                "world" => sub_round_trip(&bytes, &input_sha256, codec::decode_world_kind, codec::encode_world_kind),
                "provnode" => sub_round_trip(&bytes, &input_sha256, codec::decode_provenance_node, codec::encode_provenance_node),
                other => format!(
                    "{{\"error\":{},\"ok\":false}}",
                    json_escape(&format!("unknown kind {other}"))
                ),
            }
        }
        "encode" => match codec::decode_with_table(&bytes, table) {
            Ok(DecodedClaim::V2(mut c)) => {
                if parsed.get("mutate").and_then(Value::as_bool) == Some(true) {
                    let mut d = c.subject.0.0;
                    d[0] ^= 0x01;
                    c.subject = SubjectRef(Digest32(d));
                }
                match codec::encode_v2(&c) {
                    Ok(out) => format!(
                        "{{\"hex\":{},\"id\":{},\"input_sha256\":{},\"ok\":true}}",
                        json_escape(&encode_hex(&out)),
                        json_escape(&c.id.0.to_hex()),
                        json_escape(&input_sha256)
                    ),
                    Err(r) => format!(
                        "{{\"code\":{},\"exit\":{},\"input_sha256\":{},\"ok\":false}}",
                        r.code().0,
                        r.exit().0,
                        json_escape(&input_sha256)
                    ),
                }
            }
            Ok(DecodedClaim::V1(c)) => {
                let out = codec::encode_v1(&c);
                format!(
                    "{{\"hex\":{},\"id\":{},\"input_sha256\":{},\"ok\":true}}",
                    json_escape(&encode_hex(&out)),
                    json_escape(&c.id().0.to_hex()),
                    json_escape(&input_sha256)
                )
            }
            Err(r) => format!(
                "{{\"code\":{},\"exit\":{},\"input_sha256\":{},\"ok\":false}}",
                r.code().0,
                r.exit().0,
                json_escape(&input_sha256)
            ),
        },
        "card" => match codec::decode_with_table(&bytes, table) {
            Ok(DecodedClaim::V2(c)) => {
                let req_kind = parsed.get("require_kind").and_then(Value::as_str);
                match &c.repr {
                    Representation::Interval(iv) => {
                        if let Some(wanted) = req_kind {
                            let target_kind = match wanted {
                                "Enclosure" => IntervalKind::Enclosure,
                                "PartialIdentification" => IntervalKind::PartialIdentification,
                                "Confidence" => IntervalKind::Confidence,
                                "Prediction" => IntervalKind::Prediction,
                                "Credible" => IntervalKind::Credible,
                                "JointRegion" => IntervalKind::JointRegion,
                                _ => {
                                    return format!(
                                        "{{\"error\":\"unknown require_kind\",\"ok\":false}}"
                                    );
                                }
                            };
                            if let Err(r) = iv.require_refusal(target_kind) {
                                return format!(
                                    "{{\"code\":{},\"exit\":{},\"input_sha256\":{},\"ok\":false}}",
                                    r.code().0,
                                    r.exit().0,
                                    json_escape(&input_sha256)
                                );
                            }
                        }
                        let level_str = iv
                            .level()
                            .map(|r| r.to_string())
                            .unwrap_or_else(|| "none".to_owned());
                        format!(
                            "{{\"has_range\":true,\"id\":{},\"input_sha256\":{},\"kind\":{},\"level\":{},\"ok\":true,\"unit\":{}}}",
                            json_escape(&c.id.0.to_hex()),
                            json_escape(&input_sha256),
                            json_escape(iv.kind().as_str()),
                            json_escape(&level_str),
                            c.qty.unit.0
                        )
                    }
                    _ => format!(
                        "{{\"has_range\":false,\"id\":{},\"input_sha256\":{},\"ok\":true,\"unit\":{}}}",
                        json_escape(&c.id.0.to_hex()),
                        json_escape(&input_sha256),
                        c.qty.unit.0
                    ),
                }
            }
            Ok(DecodedClaim::V1(_)) => format!(
                "{{\"code\":218,\"exit\":8,\"input_sha256\":{},\"ok\":false}}",
                json_escape(&input_sha256)
            ),
            Err(r) => format!(
                "{{\"code\":{},\"exit\":{},\"input_sha256\":{},\"ok\":false}}",
                r.code().0,
                r.exit().0,
                json_escape(&input_sha256)
            ),
        },
        "cas_root" => {
            // Either raw hex payload or zero-fill length for the 5 FMT-CAS-1 all-zero roots.
            let root = if let Some(zlen) = parsed.get("zero_len").and_then(Value::as_int) {
                let len = zlen as usize;
                let payload = vec![0u8; len];
                fforest_core::cas::root(&payload)
            } else {
                fforest_core::cas::root(&bytes)
            };
            match root {
                Ok(d) => format!(
                    "{{\"input_sha256\":{},\"ok\":true,\"root\":{}}}",
                    json_escape(&input_sha256),
                    json_escape(&d.to_hex())
                ),
                Err(_) => format!(
                    "{{\"code\":218,\"exit\":8,\"input_sha256\":{},\"ok\":false}}",
                    json_escape(&input_sha256)
                ),
            }
        }
        "interval_check" => {
            // Planted interval construction checks (level on PartialIdentification,
            // Credible without level, inverted ends, wrong unit).
            let case = parsed.get("case").and_then(Value::as_str).unwrap_or("");
            let meta = IntervalMetadata {
                target: Digest32([1; 32]),
                population: Digest32([2; 32]),
                horizon: TimeInterval::new(
                    ForestTime::from_micros(0),
                    ForestTime::from_micros(10),
                )
                .unwrap(),
                conditioning: Digest32([3; 32]),
                method: Digest32([4; 32]),
                scope: IntervalScope::Marginal,
            };
            let u = MeasUnit(11);
            let res = match case {
                "manski_with_level" => ClaimInterval::new(
                    IntervalEnds::Closed {
                        lo: ExactQty::new(0, 0, u),
                        hi: ExactQty::new(100, 0, u),
                    },
                    IntervalKind::PartialIdentification,
                    Some(Ratio::new(4, 5).unwrap()),
                    meta,
                    u,
                ),
                "credible_without_level" => ClaimInterval::new(
                    IntervalEnds::Closed {
                        lo: ExactQty::new(10, 0, u),
                        hi: ExactQty::new(20, 0, u),
                    },
                    IntervalKind::Credible,
                    None,
                    meta,
                    u,
                ),
                "inverted_ends" => ClaimInterval::new(
                    IntervalEnds::Closed {
                        lo: ExactQty::new(30, 0, u),
                        hi: ExactQty::new(20, 0, u),
                    },
                    IntervalKind::Enclosure,
                    None,
                    meta,
                    u,
                ),
                "wrong_unit" => ClaimInterval::new(
                    IntervalEnds::Closed {
                        lo: ExactQty::new(10, 0, MeasUnit(12)),
                        hi: ExactQty::new(20, 0, MeasUnit(12)),
                    },
                    IntervalKind::Enclosure,
                    None,
                    meta,
                    u,
                ),
                _ => {
                    return format!(
                        "{{\"error\":{},\"ok\":false}}",
                        json_escape(&format!("unknown interval_check case {case}"))
                    );
                }
            };
            match res {
                Ok(_) => "{\"ok\":true}".to_owned(),
                Err(e) => {
                    let data = e.data_refusal();
                    let usage = e.usage_refusal();
                    format!(
                        "{{\"data_code\":{},\"data_exit\":{},\"ok\":false,\"usage_code\":{},\"usage_exit\":{}}}",
                        data.code().0,
                        data.exit().0,
                        usage.code().0,
                        usage.exit().0
                    )
                }
            }
        }
        "verify_id" => {
            let expected_hex = parsed
                .get("expected_id")
                .and_then(Value::as_str)
                .unwrap_or("");
            let expected = match Digest32::from_hex_full(expected_hex) {
                Ok(d) => ClaimId(d),
                Err(_) => return "{\"error\":\"bad expected_id\",\"ok\":false}".to_owned(),
            };
            match codec::decode_verified(expected, &bytes, table) {
                Ok(d) => format!(
                    "{{\"id\":{},\"input_sha256\":{},\"ok\":true}}",
                    json_escape(&d.id().0.to_hex()),
                    json_escape(&input_sha256)
                ),
                Err(r) => format!(
                    "{{\"code\":{},\"exit\":{},\"input_sha256\":{},\"ok\":false}}",
                    r.code().0,
                    r.exit().0,
                    json_escape(&input_sha256)
                ),
            }
        }
        other => format!(
            "{{\"error\":{},\"ok\":false}}",
            json_escape(&format!("unknown op {other}"))
        ),
    }
}

fn sub_round_trip<T>(
    bytes: &[u8],
    input_sha256: &str,
    dec: impl FnOnce(&[u8]) -> Result<T, fforest_core::refusal::Refusal>,
    enc: impl FnOnce(&T) -> Result<Vec<u8>, fforest_core::refusal::Refusal>,
) -> String {
    match dec(bytes) {
        Ok(v) => match enc(&v) {
            Ok(re) => format!(
                "{{\"input_sha256\":{},\"ok\":true,\"round_trip\":{}}}",
                json_escape(input_sha256),
                re == bytes
            ),
            Err(r) => format!(
                "{{\"code\":{},\"exit\":{},\"input_sha256\":{},\"ok\":false}}",
                r.code().0,
                r.exit().0,
                json_escape(input_sha256)
            ),
        },
        Err(r) => format!(
            "{{\"code\":{},\"exit\":{},\"input_sha256\":{},\"ok\":false}}",
            r.code().0,
            r.exit().0,
            json_escape(input_sha256)
        ),
    }
}

const EMBEDDED_REQUESTS: &str = include_str!("../tests/fixtures/claim_codec/requests.ndjson");

fn main() -> ExitCode {
    let table = default_code_table();
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    let mut saw_any = false;
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => return ExitCode::from(5),
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        saw_any = true;
        let resp = handle_request(trimmed, &table);
        if writeln!(stdout, "{resp}").is_err() {
            return ExitCode::from(5);
        }
    }
    if !saw_any {
        for line in EMBEDDED_REQUESTS.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let resp = handle_request(trimmed, &table);
            if writeln!(stdout, "{resp}").is_err() {
                return ExitCode::from(5);
            }
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod e2e_harness {
    use super::*;

    #[test]
    fn probe_embedded_requests_stdout() {
        let table = default_code_table();
        let mut count = 0usize;
        for line in EMBEDDED_REQUESTS.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let resp = handle_request(trimmed, &table);
            println!("PROBE_RESP:{resp}");
            count += 1;
        }
        assert_eq!(count, 1056);
    }
}
