//! Canonical diagnostics for supplied arcs, not the complete FMT-LOT-1 codec.
use super::*;
use fforest_core::canonical::{Value, obj};

fn bounded(text: &str) -> Result<(), HaulError> {
    if text.len() > MAX_FIELD_BYTES {
        return Err(HaulError::new(
            242,
            "bucking.metadata",
            "metadata field exceeds its byte bound",
        ));
    }
    Ok(())
}
pub(super) fn quantity_definition(
    value: &MeasuredQty,
    registry: &UnitRegistry,
) -> Result<Vec<u8>, HaulError> {
    let row = value.unit_definition();
    let mut rule = Value::Null;
    let mut merch = Value::Null;
    for tag in &value.measurand().bases {
        match tag {
            BasisTag::Rule(id) => {
                bounded(&id.0)?;
                if value.measurand().kind == QuantityKind::LogScaleBoardFeet {
                    let row = registry
                        .rule_edition(id)
                        .expect("quantity admitted against rule row");
                    bounded(&row.family)?;
                    bounded(&row.source)?;
                    rule = obj([
                        ("id", row.id.to_value()),
                        ("family", row.family.to_value()),
                        ("source", row.source.to_value()),
                        ("sha256", row.sha256.to_value()),
                    ]);
                }
            }
            BasisTag::Merch(id) => {
                bounded(&id.0)?;
                if value.measurand().kind == QuantityKind::LogScaleBoardFeet {
                    let row = registry
                        .merch_spec(id)
                        .expect("quantity admitted against merchandising row");
                    bounded(&row.rule_edition.0)?;
                    if row.limits.len() + row.deductions.len() > 128 {
                        return Err(HaulError::new(
                            242,
                            "bucking.quantity.merch",
                            "merchandising row exceeds its item bound",
                        ));
                    }
                    for field in row.limits.iter().chain(&row.deductions) {
                        bounded(field)?;
                    }
                    merch = obj([
                        ("id", row.id.to_value()),
                        ("rule_edition", row.rule_edition.to_value()),
                        ("limits", row.limits.to_value()),
                        ("deductions", row.deductions.to_value()),
                    ]);
                }
            }
            _ => {}
        }
    }
    Ok(canonical::encode(&obj([
        (
            "unit",
            obj([
                ("id", row.id.to_value()),
                ("dimension", row.dimension.to_value()),
                ("si", row.si.to_value()),
                ("bases", row.bases.to_value()),
            ]),
        ),
        ("rule", rule),
        ("merch", merch),
    ]))?)
}
fn source(value: &HaulEvidence) -> Value {
    obj([
        ("source", value.source.digest.to_value()),
        ("class", value.class.to_value()),
    ])
}
fn money_context(value: &MoneyContext) -> Value {
    obj([
        ("unit", value.unit.to_value()),
        ("basis", value.basis.to_value()),
        ("definition", value.definition.to_value()),
        ("scale", value.scale.to_value()),
    ])
}
fn quantity(value: &MeasuredQty, context: &QuantityContext) -> Result<Value, HaulError> {
    Ok(obj([
        (
            "fraction",
            canonical::hex_bytes(&value.fraction().to_bytes()),
        ),
        ("measurand", value.measurand().to_value()),
        ("admission", canonical::decode(&context.definition)?),
    ]))
}
fn destination(value: &Option<BuckDestination>) -> Value {
    value.as_ref().map_or(Value::Null, |value| {
        obj([
            ("outlet", value.outlet.to_value()),
            ("product", value.product.to_value()),
        ])
    })
}
pub(super) fn arc_input(
    input: &BuckArcInput,
    money: &MoneyContext,
    q: &QuantityContext,
) -> Result<Vec<u8>, HaulError> {
    Ok(canonical::encode(&obj([
        ("id", input.id.to_value()),
        ("from_mm", input.from_mm.to_value()),
        ("to_mm", input.to_mm.to_value()),
        ("destination", destination(&input.destination)),
        ("quantity", quantity(&input.quantity, q)?),
        ("netback", input.netback.to_value()),
        ("money_context", money_context(money)),
        ("evidence", source(&input.evidence)),
    ]))?)
}
fn stem_input(stem: &SuppliedStem) -> Result<Value, HaulError> {
    let mut arcs: Vec<_> = stem.arcs.iter().collect();
    arcs.sort_by_key(|arc| (arc.input.from_mm, arc.key()));
    let arcs = arcs
        .into_iter()
        .map(|arc| canonical::decode(&arc.input_bytes))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(obj([
        ("stem", stem.stem.to_value()),
        ("draw", stem.draw.to_value()),
        ("weight", stem.weight.to_value()),
        ("start_mm", stem.start_mm.to_value()),
        ("terminal_mm", stem.terminal_mm.to_value()),
        ("arcs", Value::Array(arcs)),
        ("evidence", source(&stem.evidence)),
    ]))
}
pub(super) fn stem_digest(
    stem: &SuppliedStem,
    condition: WorldConditionId,
) -> Result<Digest32, HaulError> {
    Ok(Digest32::derive(
        "fforest-market/woodflow/supplied-bucking-graph-v1",
        &canonical::encode(&obj([
            ("condition", condition.0.to_value()),
            ("stem", stem_input(stem)?),
        ]))?,
    ))
}
pub(super) fn inputs(
    stems: &[&SuppliedStem],
    condition: WorldConditionId,
) -> Result<Vec<u8>, HaulError> {
    let values = stems
        .iter()
        .map(|stem| stem_input(stem))
        .collect::<Result<Vec<_>, _>>()?;
    let bytes = canonical::encode(&obj([
        ("version", 1u8.to_value()),
        ("method", Value::str("supplied-arc-bucking-v1")),
        ("condition", condition.0.to_value()),
        ("stems", Value::Array(values)),
    ]))?;
    if bytes.len() > MAX_BUCKING_INPUT_BYTES {
        return Err(HaulError::new(
            242,
            "bucking.inputs",
            "canonical input exceeds its byte bound",
        ));
    }
    Ok(bytes)
}
fn amount(value: &ExactBuckingValue) -> Value {
    obj([
        ("major_units", canonical::hex_bytes(&value.value.to_bytes())),
        ("context", money_context(&value.money)),
    ])
}
fn pattern(value: &BuckPattern) -> Result<Value, HaulError> {
    let arcs = value
        .arcs
        .iter()
        .map(|arc| {
            Ok(obj([
                ("source_arc", arc.source.to_value()),
                ("from_mm", arc.from_mm.to_value()),
                ("to_mm", arc.to_mm.to_value()),
                ("destination", destination(&arc.destination)),
                ("quantity", quantity(&arc.quantity, &arc.quantity_context)?),
                ("value", amount(&arc.value)),
                ("evidence", arc.evidence.to_value()),
            ]))
        })
        .collect::<Result<Vec<_>, HaulError>>()?;
    Ok(obj([
        ("condition", value.condition.0.to_value()),
        ("graph_inputs", value.graph_inputs.to_value()),
        ("stem", value.stem.to_value()),
        ("draw", value.draw.to_value()),
        ("weight", value.weight.to_value()),
        ("start_mm", value.start_mm.to_value()),
        ("terminal_mm", value.terminal_mm.to_value()),
        ("arcs", Value::Array(arcs)),
        ("value", amount(&value.value)),
        ("evidence", value.evidence.to_value()),
    ]))
}
impl BuckPattern {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, HaulError> {
        Ok(canonical::encode(&obj([
            ("version", 1u8.to_value()),
            ("method", Value::str("supplied-arc-bucking-pattern-v1")),
            ("pattern", pattern(self)?),
        ]))?)
    }
    pub fn digest(&self) -> Result<Digest32, HaulError> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/supplied-bucking-pattern-v1",
            &self.p8_bytes()?,
        ))
    }
}
impl BuckingReport {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, HaulError> {
        let stems = self
            .stems
            .iter()
            .map(|value| {
                Ok(obj([
                    ("optimal", pattern(&value.optimal)?),
                    ("greedy_comparator", pattern(&value.greedy)?),
                ]))
            })
            .collect::<Result<Vec<_>, HaulError>>()?;
        let draws = self
            .draws
            .iter()
            .map(|draw| {
                obj([
                    ("draw", draw.draw.to_value()),
                    ("optimal", amount(&draw.optimal)),
                    ("greedy", amount(&draw.greedy)),
                    ("evidence", draw.evidence.to_value()),
                ])
            })
            .collect();
        Ok(canonical::encode(&obj([
            ("version", 1u8.to_value()),
            ("method", Value::str("supplied-arc-bucking-v1")),
            ("condition", self.condition.0.to_value()),
            (
                "scope",
                Value::str(
                    "exact prescribed-sort optimum for supplied arcs; no joint quotas, verified grade, sale or dispatch authority",
                ),
            ),
            (
                "greedy_rule",
                Value::str("greatest immediate netback among arcs with a complete terminal path"),
            ),
            (
                "tie_rule",
                Value::str(
                    "lexicographic full path of (to_mm, destination (None first), product, arc id)",
                ),
            ),
            ("inputs", self.inputs.to_value()),
            ("input_data", canonical::decode(&self.input_bytes)?),
            ("stems", Value::Array(stems)),
            ("by_draw", Value::Array(draws)),
            ("evidence", self.evidence.to_value()),
        ]))?)
    }
    pub fn digest(&self) -> Result<Digest32, HaulError> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/supplied-bucking-result-v1",
            &self.p8_bytes()?,
        ))
    }
}
