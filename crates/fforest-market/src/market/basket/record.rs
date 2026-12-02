//! Canonical diagnostics for supplied basket inputs and exact concentration.
use super::*;
use fforest_core::canonical::{Canonical, obj};

fn encode(value: &Value) -> Result<Vec<u8>, MarketError> {
    canonical::encode(value).map_err(canonical_error)
}

fn proof(value: &BasketEvidence) -> Result<Value, MarketError> {
    canonical::to_bytes(&value.class).map_err(canonical_error)?;
    Ok(obj([
        ("source", value.source.digest.to_value()),
        ("class", value.class.to_value()),
    ]))
}

fn fraction(value: &WideFrac) -> Value {
    canonical::hex_bytes(&value.to_bytes())
}

fn interval(value: TimeInterval) -> Value {
    obj([
        ("start", value.start().to_value()),
        ("end", value.end().to_value()),
    ])
}

fn scope(
    value: &BasketScope,
    zero: &MeasuredQty,
    registry: &UnitRegistry,
) -> Result<Value, MarketError> {
    Ok(obj([
        ("unit", value.unit.to_value()),
        ("product", value.product.to_value()),
        ("role", Value::str(match value.role {
            BasketProductRole::Primary => "Primary",
            BasketProductRole::Residue => "Residue",
        })),
        ("at", value.at.to_value()),
        ("as_of", value.as_of.to_value()),
        ("receipt_period", interval(value.receipt_period)),
        ("quantity_coordinate", quantity_value(zero, registry)?),
    ]))
}

fn receipt(
    value: &ReceiptObservation,
    registry: &UnitRegistry,
) -> Result<Value, MarketError> {
    Ok(obj([
        ("product", value.product.to_value()),
        ("quantity", quantity_value(&value.quantity, registry)?),
        ("period", interval(value.period)),
        ("available_at", value.available_at.to_value()),
        ("evidence", proof(&value.evidence)?),
    ]))
}

fn fringe(value: &FringeReceipts, registry: &UnitRegistry) -> Result<Value, MarketError> {
    Ok(obj([
        ("unit", value.unit.to_value()),
        ("product", value.product.to_value()),
        ("quantity", quantity_value(&value.quantity, registry)?),
        ("cap_per_facility", quantity_value(&value.cap_per_facility, registry)?),
        ("period", interval(value.period)),
        ("available_at", value.available_at.to_value()),
        ("evidence", proof(&value.evidence)?),
        (
            "ownership",
            Value::str("supplied disjoint reachable physical facilities, outside retained groups"),
        ),
    ]))
}

fn event(value: &BasketEvent) -> Result<Value, MarketError> {
    let effect = match value.effect {
        BasketEffect::Close => Value::str("Close"),
        BasketEffect::Open => Value::str("Open"),
        BasketEffect::ResidueLoss => Value::str("ResidueLoss"),
        BasketEffect::Curtail { end_exclusive, factor } => {
            canonical::variant("Curtail", obj([
                ("end_exclusive", end_exclusive.to_value()),
                ("factor", factor.to_value()),
            ]))
        }
    };
    Ok(obj([
        ("id", value.id.to_value()),
        ("node", value.node.to_value()),
        ("available_at", value.available_at.to_value()),
        ("effective_at", value.effective_at.to_value()),
        ("supersedes", value.supersedes.to_value()),
        ("effect", effect),
        ("evidence", proof(&value.evidence)?),
    ]))
}

fn add_row(
    values: &mut Vec<(Vec<u8>, Value)>,
    value: Value,
    used: &mut usize,
) -> Result<(), MarketError> {
    let key = encode(&value)?;
    if key.len() > MAX_ROW_BYTES {
        return Err(err(242, "basket.inputs.row", "one basket record exceeds 256 KiB"));
    }
    *used = used.checked_add(key.len())
        .filter(|size| *size <= MAX_BASKET_INPUT_BYTES)
        .ok_or_else(|| err(242, "basket.inputs.bytes", "basket inputs exceed 16 MiB"))?;
    values.push((key, value));
    Ok(())
}

fn rows(mut values: Vec<(Vec<u8>, Value)>) -> Value {
    values.sort_by(|left, right| left.0.cmp(&right.0));
    Value::Array(values.into_iter().map(|(_, value)| value).collect())
}

pub(super) fn inputs(
    request: &BasketRequest<'_>,
    zero: &MeasuredQty,
    registry: &UnitRegistry,
) -> Result<Vec<u8>, MarketError> {
    let mut used = 0;
    let mut outlets = Vec::new();
    for outlet in request.outlets {
        add_row(
            &mut outlets,
            obj([
                ("node", outlet.node.to_value()),
                ("facility_group", outlet.facility_group.to_value()),
                ("available_at", outlet.available_at.to_value()),
                ("opened_at", outlet.opened_at.to_value()),
                (
                    "receipts",
                    outlet.receipts.as_ref()
                        .map(|value| receipt(value, registry))
                        .transpose()?
                        .unwrap_or(Value::Null),
                ),
                ("evidence", proof(&outlet.evidence)?),
            ]),
            &mut used,
        )?;
    }
    let mut routes = Vec::new();
    for route in request.routes {
        let economic_bytes = route.economics.p8_bytes().map_err(canonical_error)?;
        let route_bytes = route.assessment.p8_bytes().map_err(canonical_error)?;
        if economic_bytes.len().saturating_add(route_bytes.len()) > MAX_ROW_BYTES {
            return Err(err(
                242,
                "basket.routes.bytes",
                "one route/economics pair exceeds 256 KiB",
            ));
        }
        add_row(
            &mut routes,
            obj([
                ("economics", canonical::decode(&economic_bytes).map_err(canonical_error)?),
                ("assessment", canonical::decode(&route_bytes).map_err(canonical_error)?),
                ("available_at", route.available_at.to_value()),
                ("evidence", proof(&route.evidence)?),
            ]),
            &mut used,
        )?;
    }
    let mut events = Vec::new();
    for item in request.events {
        add_row(&mut events, event(item)?, &mut used)?;
    }
    let bytes = encode(&obj([
        ("method", Value::str("supplied-receipt-basket-v1")),
        ("source", proof(request.source)?),
        ("scope", scope(request.scope, zero, registry)?),
        ("outlets", rows(outlets)),
        ("routes", rows(routes)),
        ("events", rows(events)),
        (
            "fringe",
            request.fringe
                .map(|value| fringe(value, registry))
                .transpose()?
                .unwrap_or(Value::Null),
        ),
    ]))?;
    if bytes.len() > MAX_BASKET_INPUT_BYTES {
        return Err(err(242, "basket.inputs.bytes", "basket inputs exceed 16 MiB"));
    }
    Ok(bytes)
}

fn measured(value: &MeasuredQty) -> Value {
    // Complete admission is retained in input_data; outputs repeat the
    // coordinate and exact value without rebinding to a fresh registry.
    obj([
        ("unit", value.unit().to_value()),
        ("measurand", value.measurand().to_value()),
        ("value", fraction(value.fraction())),
    ])
}

fn concentration(value: &ReceiptConcentration) -> Value {
    match value {
        ReceiptConcentration::Bounded(bounds) => canonical::variant("Bounded", obj([
            (
                "truncated_retained",
                bounds.truncated_retained.as_ref()
                    .map(fraction)
                    .unwrap_or(Value::Null),
            ),
            ("lower", fraction(&bounds.lower)),
            ("upper", fraction(&bounds.upper)),
            ("retained_mass", measured(&bounds.retained_mass)),
            ("fringe_mass", measured(&bounds.fringe_mass)),
            ("retained_facilities", (bounds.facilities as u64).to_value()),
        ])),
        ReceiptConcentration::UnknownReachability { nodes } => {
            canonical::variant("UnknownReachability", nodes.to_value())
        }
        ReceiptConcentration::MissingReceipts { nodes } => {
            canonical::variant("MissingReceipts", nodes.to_value())
        }
        ReceiptConcentration::UnknownFringe { truncated_retained } => {
            canonical::variant("UnknownFringe", obj([
                (
                    "truncated_retained",
                    truncated_retained.as_ref().map(fraction).unwrap_or(Value::Null),
                ),
            ]))
        }
        ReceiptConcentration::NoPositiveMass => Value::str("NoPositiveMass"),
    }
}

fn snapshot(value: &BasketSnapshot) -> Value {
    obj([
        ("share_basis", Value::str("receipts")),
        ("concentration", concentration(&value.concentration)),
        ("evidence", value.evidence.to_value()),
        (
            "outlets",
            Value::Array(value.outlets.iter().map(|outlet| obj([
                ("node", outlet.node.to_value()),
                ("facility_group", outlet.facility_group.to_value()),
                ("reachability", Value::str(format!("{:?}", outlet.reachability))),
                ("operating_factor", outlet.operating_factor.to_value()),
                (
                    "receipts",
                    outlet.receipts.as_ref().map(measured).unwrap_or(Value::Null),
                ),
                ("applied_events", outlet.applied_events.to_value()),
                ("evidence", outlet.evidence.to_value()),
            ])).collect()),
        ),
    ])
}

pub(super) fn report(report: &BasketReport) -> Result<Vec<u8>, MarketError> {
    encode(&obj([
        ("method", Value::str("supplied-receipt-basket-v1")),
        (
            "label",
            Value::str("reachable historical receipt shares; no capacity or market-power claim"),
        ),
        ("inputs", report.inputs.to_value()),
        (
            "input_data",
            canonical::decode(&report.input_bytes).map_err(canonical_error)?,
        ),
        ("result", snapshot(&report.snapshot)),
    ]))
}

pub(super) fn stress(
    baseline: &BasketReport,
    shock: &LayerOneShock,
    after: &BasketSnapshot,
    registry: &UnitRegistry,
) -> Result<Vec<u8>, MarketError> {
    let shock = match shock {
        LayerOneShock::MillClosure(node) => canonical::variant("MillClosure", node.to_value()),
        LayerOneShock::ResidueLoss(node) => canonical::variant("ResidueLoss", node.to_value()),
    };
    let zero = coordinate(&baseline.scope, registry)?;
    encode(&obj([
        ("method", Value::str("supplied-basket-layer-one-stress-v1")),
        (
            "label",
            Value::str("counterfactual facility removal with prices held fixed; no price-response claim"),
        ),
        ("pricing_layer", 1_u8.to_value()),
        ("baseline", baseline.inputs.to_value()),
        ("scope", scope(&baseline.scope, &zero, registry)?),
        ("shock", shock),
        ("before", snapshot(&baseline.snapshot)),
        ("after", snapshot(after)),
    ]))
}
