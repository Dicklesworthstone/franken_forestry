//! Complete canonical replay diagnostics for finite supplied-pattern selection.
use super::*;
use fforest_core::canonical::{Value, obj};

fn source(value: &HaulEvidence) -> Value {
    obj([
        ("source", value.source.digest.to_value()),
        ("class", value.class.to_value()),
    ])
}
fn destination(value: &BuckDestination) -> Value {
    obj([
        ("outlet", value.outlet.to_value()),
        ("product", value.product.to_value()),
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
pub(super) fn quota_input(
    input: &BuckingQuota,
    admission: &QuantityContext,
) -> Result<Vec<u8>, HaulError> {
    Ok(canonical::encode(&obj([
        ("destination", destination(&input.destination)),
        ("capacity", quantity(&input.capacity, admission)?),
        ("evidence", source(&input.evidence)),
    ]))?)
}
fn slate_input(value: &PreparedSlate<'_>) -> Value {
    let paths = value
        .candidates
        .iter()
        .map(|candidate| {
            Value::Array(
                candidate
                    .path
                    .iter()
                    .map(|&index| value.arcs[index].arc.id().to_value())
                    .collect(),
            )
        })
        .collect();
    obj([
        ("graph_inputs", value.graph_inputs.to_value()),
        ("stem", value.stem.stem.to_value()),
        ("draw", value.stem.draw.to_value()),
        ("paths", Value::Array(paths)),
        ("evidence", source(&value.source)),
    ])
}
pub(super) fn slate_digest(value: &PreparedSlate<'_>) -> Result<Digest32, HaulError> {
    Ok(Digest32::derive(
        "fforest-market/woodflow/supplied-bucking-slate-v1",
        &canonical::encode(&slate_input(value))?,
    ))
}
pub(super) fn inputs(
    slates: &[PreparedSlate<'_>],
    quotas: &[AdmittedQuota<'_>],
    condition: WorldConditionId,
) -> Result<Vec<u8>, HaulError> {
    let stems: Vec<_> = slates.iter().map(|slate| slate.stem).collect();
    let graphs = super::super::record::inputs(&stems, condition)?;
    let quotas = quotas
        .iter()
        .map(|quota| canonical::decode(&quota.input_bytes))
        .collect::<Result<Vec<_>, _>>()?;
    let bytes = canonical::encode(&obj([
        ("version", 1u8.to_value()),
        ("method", Value::str("supplied-bucking-quotas-v1")),
        ("condition", condition.0.to_value()),
        (
            "quota_scope",
            Value::str("each finite outlet/product capacity applies separately to each draw"),
        ),
        ("graphs", canonical::decode(&graphs)?),
        (
            "slates",
            Value::Array(slates.iter().map(slate_input).collect()),
        ),
        ("quotas", Value::Array(quotas)),
    ]))?;
    if bytes.len() > MAX_BUCKING_INPUT_BYTES {
        return Err(HaulError::new(
            242,
            "bucking.quota.inputs",
            "canonical input exceeds its byte bound",
        ));
    }
    Ok(bytes)
}
fn amount(value: &ExactBuckingValue) -> Value {
    obj([
        ("major_units", canonical::hex_bytes(&value.value.to_bytes())),
        (
            "context",
            obj([
                ("unit", value.money.unit.to_value()),
                ("basis", value.money.basis.to_value()),
                ("definition", value.money.definition.to_value()),
                ("scale", value.money.scale.to_value()),
            ]),
        ),
    ])
}
fn selected(value: &QuotaSelectedPattern) -> Result<Value, HaulError> {
    Ok(obj([
        ("selection_inputs", value.selection_inputs.to_value()),
        ("slate_inputs", value.slate_inputs.to_value()),
        ("pattern", canonical::decode(&value.pattern.p8_bytes()?)?),
    ]))
}
fn quota_use(value: &BuckingQuotaUse) -> Result<Value, HaulError> {
    // These three amounts have one checked full measurement coordinate. Encode
    // its admission once, while keeping every exact fraction separate.
    Ok(obj([
        ("destination", destination(&value.destination)),
        ("measurand", value.capacity.measurand().to_value()),
        ("admission", canonical::decode(&value.admission.definition)?),
        (
            "capacity",
            canonical::hex_bytes(&value.capacity.fraction().to_bytes()),
        ),
        (
            "allocated",
            canonical::hex_bytes(&value.allocated.fraction().to_bytes()),
        ),
        (
            "remaining",
            canonical::hex_bytes(&value.remaining.fraction().to_bytes()),
        ),
        ("evidence", value.evidence.to_value()),
    ]))
}
impl QuotaSelectedPattern {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, HaulError> {
        Ok(canonical::encode(&obj([
            ("version", 1u8.to_value()),
            ("method", Value::str("supplied-bucking-quota-selection-v1")),
            ("selected", selected(self)?),
        ]))?)
    }
    pub fn digest(&self) -> Result<Digest32, HaulError> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/supplied-bucking-quota-selection-v1",
            &self.p8_bytes()?,
        ))
    }
}
pub(super) fn result(report: &QuotaBuckingReport) -> Result<Vec<u8>, HaulError> {
    let mut bytes = report.input_bytes.len();
    charge_result(&mut bytes, 8192)?;
    let mut draws = Vec::with_capacity(report.draws.len());
    for draw in &report.draws {
        let mut selected_rows = Vec::with_capacity(draw.selected.len());
        for value in &draw.selected {
            let row = selected(value)?;
            charge_result(&mut bytes, canonical::encode(&row)?.len())?;
            selected_rows.push(row);
        }
        let mut quota_rows = Vec::with_capacity(draw.quotas.len());
        for value in &draw.quotas {
            let row = quota_use(value)?;
            charge_result(&mut bytes, canonical::encode(&row)?.len())?;
            quota_rows.push(row);
        }
        let value = amount(&draw.value);
        charge_result(&mut bytes, canonical::encode(&value)?.len() + 256)?;
        draws.push(obj([
            ("draw", draw.draw.to_value()),
            ("selected", Value::Array(selected_rows)),
            ("quotas", Value::Array(quota_rows)),
            ("value", value),
            ("evidence", draw.evidence.to_value()),
        ]));
    }
    // Work and visited-node counts remain diagnostics, not semantic identity:
    // admission order and a valid pruning implementation may change them.
    let bytes = canonical::encode(&obj([
        ("version", 1u8.to_value()),
        ("method", Value::str("supplied-bucking-quotas-v1")),
        ("condition", report.condition.0.to_value()),
        (
            "scope",
            Value::str(
                "exact joint optimum only over supplied complete-pattern slates; no all-graph-path optimum, dual certificate, verified grade, sale or dispatch authority",
            ),
        ),
        (
            "quota_scope",
            Value::str("finite outlet/product capacities reset independently for each draw"),
        ),
        (
            "tie_rule",
            Value::str(
                "stems ordered by (draw, stem); lexicographic full paths of (to_mm, destination (None first), product, arc id)",
            ),
        ),
        ("inputs", report.inputs.to_value()),
        ("input_data", canonical::decode(&report.input_bytes)?),
        ("by_draw", Value::Array(draws)),
        ("evidence", report.evidence.to_value()),
    ]))?;
    let mut checked = 0;
    charge_result(&mut checked, bytes.len())?;
    Ok(bytes)
}
impl QuotaBuckingReport {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, HaulError> {
        Ok(self.result_bytes.clone())
    }
    pub fn digest(&self) -> Result<Digest32, HaulError> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/supplied-bucking-quotas-result-v1",
            &self.p8_bytes()?,
        ))
    }
}
