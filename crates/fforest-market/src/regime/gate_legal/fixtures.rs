//! Independent hand-authored fixture loader for `GATE-REG-LEGAL-01` (`BD-182`, X3 A6).
//!
//! Imports ONLY `std` and S0 `fforest_core` primitives — NEVER any `crate::regime` or `super`
//! module — so expected dispositions are parsed strictly independently of the legality checker
//! and compiler (`legal01_dispositions_independent_of_compiler`).

use fforest_core::canonical::{self, Value};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_218, Refusal};
use std::collections::BTreeSet;

/// Embedded canonical P-8 JSON hand-authored synthetic Sim rule texts (`B3D-WP-05b-13`).
pub const RULE_TEXTS_BYTES: &[u8] =
    include_bytes!("../../../tests/fixtures/gate_reg_legal/rule_texts.json");

/// Embedded canonical P-8 JSON synthetic Sim editions matching `RULE_TEXTS_BYTES`.
pub const GATE_EDITIONS_BYTES: &[u8] =
    include_bytes!("../../../tests/fixtures/gate_reg_legal/editions_gate.json");

/// Embedded canonical P-8 JSON 60 hand-authored specs & expected dispositions (`BD-182`).
pub const DISPOSITIONS_BYTES: &[u8] =
    include_bytes!("../../../tests/fixtures/gate_reg_legal/dispositions.json");

/// Domain label for `FMT-REGIME-1/rule-text` digests (`B3D-WP-05b-13`).
pub const RULE_TEXT_DOMAIN: &str = "FMT-REGIME-1/rule-text";

/// Domain label for the `GATE-REG-LEGAL-01` dispositions table digest (`inputs`).
pub const DISPOSITIONS_DOMAIN: &str = "GATE-REG-LEGAL-01/dispositions";

/// Pinned `Digest32::derive("FMT-REGIME-1/editions-sim", GATE_EDITIONS_BYTES)` hex digest.
pub const GATE_EDITIONS_DIGEST_HEX: &str =
    "1f710c902ebbfe691d506b1ed05002834b8e8d55ccb74c23568a3a67988faaa3";

/// Pinned `Digest32::derive("GATE-REG-LEGAL-01/dispositions", DISPOSITIONS_BYTES)` hex digest.
pub const DISPOSITIONS_DIGEST_HEX: &str =
    "03ffcee602c9ca444c9fd378f5fb8406a669f30f0bd68ed5e4be107b1c35c829";

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn req_str<'a>(val: &'a Value, key: &str, loc: &str) -> Result<&'a str, Refusal> {
    val.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| ref_218(loc))
}

fn req_bool(val: &Value, key: &str, loc: &str) -> Result<bool, Refusal> {
    match val.get(key) {
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(ref_218(loc)),
    }
}

fn req_u16(val: &Value, key: &str, loc: &str) -> Result<u16, Refusal> {
    let raw = val
        .get(key)
        .and_then(Value::as_int)
        .ok_or_else(|| ref_218(loc))?;
    u16::try_from(raw).map_err(|_| ref_218(loc))
}

fn req_u8(val: &Value, key: &str, loc: &str) -> Result<u8, Refusal> {
    let raw = val
        .get(key)
        .and_then(Value::as_int)
        .ok_or_else(|| ref_218(loc))?;
    u8::try_from(raw).map_err(|_| ref_218(loc))
}

fn req_opt_u16(val: &Value, key: &str, loc: &str) -> Result<Option<u16>, Refusal> {
    match val.get(key) {
        Some(Value::Null) => Ok(None),
        Some(Value::Int(n)) => u16::try_from(*n).map(Some).map_err(|_| ref_218(loc)),
        _ => Err(ref_218(loc)),
    }
}

fn req_f32(val: &Value, key: &str, loc: &str) -> Result<f32, Refusal> {
    let x = match val.get(key) {
        Some(Value::Int(n)) => *n as f64,
        Some(Value::Float(f)) => *f,
        _ => return Err(ref_218(loc)),
    };
    if !x.is_finite() {
        return Err(ref_218(loc));
    }
    let narrowed = x as f32;
    if !narrowed.is_finite() {
        return Err(ref_218(loc));
    }
    Ok(narrowed)
}

/// One hand-authored rule text bound to a synthetic Sim edition (`B3D-WP-05b-13`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleTextFixture {
    pub edition: String,
    pub text: String,
    pub digest: Digest32,
}

/// One hand-authored spec and independent expected disposition row (`BD-182`).
#[derive(Clone, Debug, PartialEq)]
pub struct DispositionRow {
    pub spec_id: String,
    pub family: String,
    pub legal: bool,
    pub expected: String,
    pub expected_code: Option<u16>,
    pub expected_exit: u8,
    pub edition: String,
    pub rule_text_locator: String,
    pub mandatory_action_only: bool,
    pub class_key: String,
    pub site_index_ft: f32,
    pub stand_age_y: u16,
    /// Raw canonical P-8 `Value` of the `RegimeSpec` (kept untyped here so this loader imports no
    /// compiler/regime types).
    pub spec_value: Value,
    /// Exact canonical P-8 bytes of `spec_value`.
    pub spec_p8_bytes: Vec<u8>,
}

/// Independent decoded table of all 60 `GATE-REG-LEGAL-01` specs and expected dispositions.
#[derive(Clone, Debug, PartialEq)]
pub struct DispositionsTable {
    pub gate: String,
    pub editions_digest_hex: String,
    pub digest: Digest32,
    pub specs: Vec<DispositionRow>,
}

/// Compute the BLAKE3 domain-separated digest of `DISPOSITIONS_BYTES`.
pub fn dispositions_digest() -> Digest32 {
    Digest32::derive(DISPOSITIONS_DOMAIN, DISPOSITIONS_BYTES)
}

/// Load and hash all hand-authored rule texts from `RULE_TEXTS_BYTES`.
#[allow(clippy::result_large_err)]
pub fn load_rule_texts() -> Result<Vec<RuleTextFixture>, Refusal> {
    let val =
        canonical::decode(RULE_TEXTS_BYTES).map_err(|_| ref_218("gate_legal.rule_texts.decode"))?;
    let arr = val
        .as_array()
        .ok_or_else(|| ref_218("gate_legal.rule_texts.not_array"))?;
    let mut out = Vec::with_capacity(arr.len());
    let mut seen_editions = BTreeSet::new();
    for item in arr {
        let edition = req_str(item, "edition", "gate_legal.rule_texts.edition")?.to_owned();
        let text = req_str(item, "text", "gate_legal.rule_texts.text")?.to_owned();
        if edition.is_empty() || text.is_empty() || !seen_editions.insert(edition.clone()) {
            return Err(ref_218("gate_legal.rule_texts.invalid_or_duplicate"));
        }
        let digest = Digest32::derive(RULE_TEXT_DOMAIN, text.as_bytes());
        out.push(RuleTextFixture {
            edition,
            text,
            digest,
        });
    }
    if out.is_empty() {
        return Err(ref_218("gate_legal.rule_texts.empty"));
    }
    Ok(out)
}

/// Load the 60 hand-authored specs and independent expected dispositions from `DISPOSITIONS_BYTES`.
#[allow(clippy::result_large_err)]
pub fn load_dispositions() -> Result<DispositionsTable, Refusal> {
    let digest = dispositions_digest();
    if digest.to_hex() != DISPOSITIONS_DIGEST_HEX {
        return Err(ref_218("gate_legal.dispositions.digest_mismatch"));
    }
    let val = canonical::decode(DISPOSITIONS_BYTES)
        .map_err(|_| ref_218("gate_legal.dispositions.decode"))?;
    let gate = req_str(&val, "gate", "gate_legal.dispositions.gate")?.to_owned();
    if gate != "GATE-REG-LEGAL-01" {
        return Err(ref_218("gate_legal.dispositions.wrong_gate"));
    }
    let editions_digest_hex =
        req_str(&val, "editions_digest", "gate_legal.dispositions.editions_digest")?.to_owned();
    if editions_digest_hex != GATE_EDITIONS_DIGEST_HEX {
        return Err(ref_218("gate_legal.dispositions.editions_digest_mismatch"));
    }
    let raw_specs = val
        .get("specs")
        .and_then(Value::as_array)
        .ok_or_else(|| ref_218("gate_legal.dispositions.specs"))?;

    let mut seen_ids = BTreeSet::new();
    let mut specs = Vec::with_capacity(raw_specs.len());
    for item in raw_specs {
        let spec_id = req_str(item, "spec_id", "gate_legal.dispositions.spec_id")?.to_owned();
        if spec_id.is_empty() || !seen_ids.insert(spec_id.clone()) {
            return Err(ref_218("gate_legal.dispositions.duplicate_spec_id"));
        }
        let family = req_str(item, "family", "gate_legal.dispositions.family")?.to_owned();
        let legal = req_bool(item, "legal", "gate_legal.dispositions.legal")?;
        let expected = req_str(item, "expected", "gate_legal.dispositions.expected")?.to_owned();
        let expected_code =
            req_opt_u16(item, "expected_code", "gate_legal.dispositions.expected_code")?;
        let expected_exit = req_u8(item, "expected_exit", "gate_legal.dispositions.expected_exit")?;
        if legal {
            if expected_code.is_some() || expected != "accept" || expected_exit != 0 {
                return Err(ref_218("gate_legal.dispositions.inconsistent_legal_row"));
            }
        } else {
            let Some(code) = expected_code else {
                return Err(ref_218("gate_legal.dispositions.missing_expected_code"));
            };
            if expected != format!("FFOREST-REF-{code:03}") || expected_exit != 3 {
                return Err(ref_218("gate_legal.dispositions.inconsistent_illegal_row"));
            }
        }
        let edition = req_str(item, "edition", "gate_legal.dispositions.edition")?.to_owned();
        let rule_text_locator = req_str(
            item,
            "rule_text_locator",
            "gate_legal.dispositions.rule_text_locator",
        )?
        .to_owned();
        let mandatory_action_only = req_bool(
            item,
            "mandatory_action_only",
            "gate_legal.dispositions.mandatory_action_only",
        )?;
        let class_key =
            req_str(item, "class_key", "gate_legal.dispositions.class_key")?.to_owned();
        let site_index_ft =
            req_f32(item, "site_index_ft", "gate_legal.dispositions.site_index_ft")?;
        let stand_age_y = req_u16(item, "stand_age_y", "gate_legal.dispositions.stand_age_y")?;
        let spec_value = item
            .get("spec")
            .ok_or_else(|| ref_218("gate_legal.dispositions.spec"))?
            .clone();
        let spec_p8_bytes = canonical::encode(&spec_value)
            .map_err(|_| ref_218("gate_legal.dispositions.spec_encode"))?;

        specs.push(DispositionRow {
            spec_id,
            family,
            legal,
            expected,
            expected_code,
            expected_exit,
            edition,
            rule_text_locator,
            mandatory_action_only,
            class_key,
            site_index_ft,
            stand_age_y,
            spec_value,
            spec_p8_bytes,
        });
    }

    Ok(DispositionsTable {
        gate,
        editions_digest_hex,
        digest,
        specs,
    })
}
