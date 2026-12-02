use super::*;
use fforest_core::canonical::{self, Canonical, Value, obj};

fn encode(value: &Value) -> Result<Vec<u8>, ProcessError> {
    canonical::encode(value).map_err(|error| mismatch(&error.to_string()))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn inputs(
    spec: &PriceProcessSpec,
    basis: &PriceBasis,
    opening: &Money,
    money: &MonetaryContext,
    condition: WorldConditionId,
    source: &ProcessEvidence,
    evidence: &EvidenceClass,
    context: &MarketContext<'_>,
) -> Result<Vec<u8>, ProcessError> {
    if opening.unit.code.len() > 1024 {
        return Err(limit("currency identifier exceeds process metadata limit"));
    }
    let quantity = super::super::products::quantity_record(basis.per(), context.quantities)
        .map_err(|error| MarketError::at(error.code(), error.field(), error.detail()))?;
    let bytes = encode(&obj([
        ("format", Value::str("FFOREST-SUPPLIED-PRICE-PROCESS-1")),
        ("spec", specification(spec)),
        ("opening", opening.to_value()),
        ("money_definition", money.definition.to_value()),
        ("accounting_scale", money.scale.to_value()),
        ("price_denominator", quantity),
        ("support", basis.support().to_value()),
        ("world_condition", condition.0.to_value()),
        ("source", source.source.digest.to_value()),
        ("source_class", source.class.to_value()),
        ("evidence", evidence.to_value()),
        ("calibration", Value::str("none")),
    ]))?;
    if bytes.len() > MAX_PROCESS_INPUT_BYTES {
        return Err(limit("process input record exceeds its byte bound"));
    }
    Ok(bytes)
}

fn specification(spec: &PriceProcessSpec) -> Value {
    match spec {
        PriceProcessSpec::MeanReverting {
            anchor,
            half_life,
            sigma,
            step,
        } => {
            let anchor = match anchor {
                OuAnchor::LongRunLogMedian(m) => obj([("LongRunLogMedian", m.to_value())]),
                OuAnchor::LongRunArithmeticMean(m) => {
                    obj([("LongRunArithmeticMean", m.to_value())])
                }
            };
            obj([(
                "MeanReverting",
                obj([
                    ("anchor", anchor),
                    ("half_life", Value::str(half_life.to_string())),
                    ("sigma", sigma.to_value()),
                    ("step", Value::str(step.to_string())),
                ]),
            )])
        }
        PriceProcessSpec::NearRandomWalk { sigma, step } => obj([(
            "NearRandomWalk",
            obj([
                ("sigma", sigma.to_value()),
                ("step", Value::str(step.to_string())),
            ]),
        )]),
        PriceProcessSpec::RegimeShift {
            levels,
            p_stay,
            sigma,
            step,
        } => obj([(
            "RegimeShift",
            obj([
                (
                    "levels",
                    Value::Array(levels.iter().map(Canonical::to_value).collect()),
                ),
                (
                    "p_stay",
                    Value::Array(p_stay.iter().map(Canonical::to_value).collect()),
                ),
                ("sigma", sigma.to_value()),
                ("step", Value::str(step.to_string())),
            ]),
        )]),
        PriceProcessSpec::Seasonal {
            base,
            quarterly_mult,
            sigma,
        } => obj([(
            "Seasonal",
            obj([
                ("base", base.to_value()),
                (
                    "quarterly_mult",
                    Value::Array(quarterly_mult.iter().map(Canonical::to_value).collect()),
                ),
                ("sigma", sigma.to_value()),
            ]),
        )]),
    }
}

fn position(value: ProcessPosition) -> Value {
    match value {
        ProcessPosition::Scalar => Value::str("Scalar"),
        ProcessPosition::Regime(k) => obj([("Regime", k.to_value())]),
        ProcessPosition::Quarter(q) => obj([("Quarter", q.to_value())]),
    }
}

fn state(value: &ProcessState) -> Value {
    obj([
        ("process", value.price.process.to_value()),
        ("price", Value::Float(value.price.major_units)),
        (
            "exact_opening_money",
            value.price.exact_opening_money.to_value(),
        ),
        ("log_price", Value::Float(value.log_price)),
        ("position", position(value.position)),
        (
            "key",
            obj([
                ("seed", value.key.seed.to_value()),
                ("tile", value.key.tile.to_value()),
                ("kernel", value.key.kernel.to_value()),
            ]),
        ),
        ("next_counter", value.next_counter.to_value()),
        (
            "previous_effective",
            value
                .previous_effective
                .map_or(Value::Null, |at| at.to_value()),
        ),
    ])
}

fn observation(value: &DatedPrice) -> Value {
    obj([
        ("effective_at", value.release.effective_at.to_value()),
        ("available_at", value.release.available_at.to_value()),
        ("release_source", value.release.source.digest.to_value()),
        ("counter", value.counter.to_value()),
        (
            "draw_words",
            Value::Array(value.draw.words.iter().map(Canonical::to_value).collect()),
        ),
        ("normal", Value::Float(value.draw.normal)),
        ("sampled_position", position(value.sampled_position)),
        ("next_state", state(&value.state)),
    ])
}

fn append(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), ProcessError> {
    if out
        .len()
        .checked_add(bytes.len())
        .is_none_or(|n| n > MAX_PROCESS_RECORD_BYTES)
    {
        return Err(limit("price-path record exceeds its byte bound"));
    }
    out.extend_from_slice(bytes);
    Ok(())
}

pub(super) fn path(path: &PricePath) -> Result<Vec<u8>, ProcessError> {
    // Stream the array in canonical key order, rather than constructing a
    // second full path tree before discovering it exceeds the record bound.
    let mut out = br#"{"format":"FFOREST-SUPPLIED-PRICE-PATH-2","observations":["#.to_vec();
    for (i, row) in path.observations.iter().enumerate() {
        if i != 0 {
            append(&mut out, b",")?;
        }
        append(&mut out, &encode(&observation(row))?)?;
    }
    append(&mut out, b"],\"opening\":")?;
    append(&mut out, &encode(&state(&path.opening))?)?;
    append(&mut out, b",\"process\":")?;
    append(&mut out, &encode(&path.process.id.to_value())?)?;
    append(&mut out, b",\"process_inputs\":")?;
    append(&mut out, &path.process.input_bytes)?;
    append(&mut out, b"}")?;
    Ok(out)
}
