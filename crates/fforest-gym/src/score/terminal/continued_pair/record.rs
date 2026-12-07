use super::*;

fn encode(value: Value) -> Result<Vec<u8>, TerminalError> {
    let bytes = canonical::encode(&value)
        .map_err(|_| invalid(218, "continued.pair.record", "canonical encoding failed"))?;
    if bytes.len() > MAX_PAIRED_CONTINUED_VALUE_RECORD_BYTES {
        return Err(invalid(
            624,
            "continued.pair.record",
            "paired continuation record exceeds byte ceiling",
        ));
    }
    Ok(bytes)
}

pub(super) fn digest(kind: &'static str, payload: Value) -> Result<Digest32, TerminalError> {
    let bytes = encode(obj([
        ("format", Value::str("FMT-CAPPROG-1")),
        ("version", 1_u16.to_value()),
        ("kind", Value::str(kind)),
        ("payload", payload),
    ]))?;
    Ok(Digest32::derive("FMT-CAPPROG-1", &bytes))
}

fn list(key: &TreeListKey) -> Value {
    obj([
        ("realization", key.realization.to_value()),
        ("particle", key.particle.to_value()),
        ("stand", key.stand.to_value()),
    ])
}

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        result.push(HEX[(byte >> 4) as usize] as char);
        result.push(HEX[(byte & 15) as usize] as char);
    }
    result
}

fn arm(value: &ContinuedEpisodeValue) -> Value {
    obj([
        ("continued_value", value.digest().to_value()),
        ("source_cash", value.source().digest().to_value()),
        ("source_trace", value.source().trace_root().to_value()),
        ("handoff", value.handoff().to_value()),
        ("plan", value.plan().to_value()),
        ("tail_value", value.tail().digest().to_value()),
        (
            "tail_trace",
            value.tail().operating().trace_root().to_value(),
        ),
        ("complete", value.total().is_some().to_value()),
        (
            "requirements",
            value.requirements().map_or(Value::Null, |audit| {
                obj([
                    ("derivation", audit.derivation().to_value()),
                    ("compliant", audit.is_compliant().to_value()),
                    (
                        "resolved_source_obligations",
                        audit.resolved_source_obligations().to_vec().to_value(),
                    ),
                ])
            }),
        ),
    ])
}

fn interval(value: &DiscountedInterval) -> Value {
    obj([
        ("lower", value.enclosure().lower.to_value()),
        ("upper", value.enclosure().upper.to_value()),
        (
            "lower_discount",
            obj([
                ("amount", value.lower_proof().amount.to_value()),
                ("proof", value.lower_proof().record.to_value()),
            ]),
        ),
        (
            "upper_discount",
            obj([
                ("amount", value.upper_proof().amount.to_value()),
                ("proof", value.upper_proof().record.to_value()),
            ]),
        ),
    ])
}

pub(super) fn report(value: &PairedContinuedEpisodeValue) -> Result<Vec<u8>, TerminalError> {
    encode(obj([
        ("format", Value::str("FMT-CAPPROG-1")),
        ("version", 1_u16.to_value()),
        ("kind", Value::str("SuppliedPairedContinuedEpisodeValue")),
        (
            "scope",
            Value::str(
                "Actual inherited-state continuations under one supplied reference policy and final bounds; no optimal bound, calibrated forestry, sealed admission or promotion",
            ),
        ),
        ("frozen", value.frozen.to_value()),
        ("conditions", value.conditions.to_value()),
        ("recipe", value.candidate.recipe().to_value()),
        (
            "reference_policy",
            value.candidate.reference_policy().to_value(),
        ),
        ("dynamics", value.candidate.dynamics().to_value()),
        (
            "valuation_rule",
            value.coordinate().valuation_rule.to_value(),
        ),
        ("valuation_at", value.coordinate().valuation_at.to_value()),
        ("candidate", arm(&value.candidate)),
        ("comparator", arm(&value.comparator)),
        (
            "stands",
            Value::Array(
                value
                    .stands
                    .iter()
                    .map(|stand| {
                        obj([
                            ("list", list(&stand.list)),
                            ("table", stand.table.to_value()),
                            ("candidate_handoff", stand.candidate_handoff.to_value()),
                            ("comparator_handoff", stand.comparator_handoff.to_value()),
                            (
                                "method",
                                Value::str(match stand.method {
                                    PairedStandMethod::CancelledIdenticalHandoff => {
                                        "CancelledIdenticalHandoff"
                                    }
                                    PairedStandMethod::BoundedDifferentHandoff => {
                                        "BoundedDifferentHandoff"
                                    }
                                    PairedStandMethod::MissingBounds => "MissingBounds",
                                }),
                            ),
                            (
                                "comparator_deduction_minor",
                                stand
                                    .comparator_deduction_minor
                                    .as_ref()
                                    .map_or(Value::Null, |width| {
                                        Value::str(hex(&width.to_bytes()))
                                    }),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "contrast",
            value.contrast.as_ref().map_or(Value::Null, interval),
        ),
        (
            "compliant_contrast",
            value.compliant_contrast().is_some().to_value(),
        ),
        (
            "remaining",
            obj([
                ("stand_years", value.remaining.stand_years.to_value()),
                ("solver_iters", value.remaining.solver_iters.to_value()),
            ]),
        ),
    ]))
}
