//! Conditional diagnostic commitments inside the existing gym trace domain.
use super::*;
use fforest_core::canonical::{Value, obj};

fn encode(value: Value) -> Result<Vec<u8>, HarvestResourceError> {
    let bytes = canonical::encode(&value).map_err(|_| {
        invalid(
            218,
            "harvest_resources.record",
            "invalid canonical resource record",
        )
    })?;
    if bytes.len() > MAX_HARVEST_RESOURCE_BYTES {
        return Err(invalid(
            624,
            "harvest_resources.record",
            "canonical resource record exceeds its byte ceiling",
        ));
    }
    Ok(bytes)
}

pub(super) fn fraction(value: &WideFrac) -> Value {
    canonical::hex_bytes(&value.to_bytes())
}
fn metric(value: HarvestMetric) -> Value {
    Value::str(match value {
        HarvestMetric::RepresentedStems => "RepresentedStems",
        HarvestMetric::TreatedStandArea => "TreatedStandAcres",
    })
}
fn kind(value: HarvestResourceKind) -> Value {
    Value::str(match value {
        HarvestResourceKind::Capacity => "Capacity",
        HarvestResourceKind::Allowance => "HarvestAllowance",
    })
}
fn area(value: &HarvestStandArea) -> Value {
    let definition = value.acres.unit_definition();
    obj([
        ("stand", value.stand.to_value()),
        ("acres", fraction(value.acres.fraction())),
        ("measurand", value.acres.measurand().to_value()),
        (
            "unit",
            obj([
                ("id", definition.id.to_value()),
                ("dimension", definition.dimension.to_value()),
                ("si", definition.si.to_value()),
                ("bases", definition.bases.to_value()),
            ]),
        ),
    ])
}
fn window(value: &HarvestResourceWindow) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("window", value.window.to_value()),
        ("limit", value.limit.to_value()),
        (
            "opening_used",
            value.opening_used.unwrap_or(Ratio::ZERO).to_value(),
        ),
    ])
}
fn resource(value: &HarvestResource) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("kind", kind(value.kind)),
        ("metric", metric(value.metric)),
        ("stands", value.stands.to_value()),
        (
            "windows",
            Value::Array(value.windows.iter().map(window).collect()),
        ),
    ])
}
pub(super) fn binding<S: Clone>(
    spec: &HarvestResourceSpec,
    env: &AnnualEnvironment<S>,
) -> Result<Digest32, HarvestResourceError> {
    let bytes = encode(obj([
        ("version", 1_u16.to_value()),
        ("kind", Value::str("SuppliedPhysicalHarvestResources")),
        ("source", spec.source.to_value()),
        ("available_at", spec.available_at.to_value()),
        (
            "contexts",
            Value::Array(
                env.clock()
                    .entries()
                    .iter()
                    .map(|entry| {
                        let context = &entry.context;
                        obj([
                            ("world", context.world.to_value()),
                            ("landbase", context.landbase.to_value()),
                            ("calendar", context.calendar.to_value()),
                            ("opening", context.from.to_value()),
                            ("list", super::super::record::list(&context.list)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "stand_areas",
            Value::Array(spec.stand_areas.iter().map(area).collect()),
        ),
        (
            "resources",
            Value::Array(spec.resources.iter().map(resource).collect()),
        ),
    ]))?;
    Ok(Digest32::derive("FMT-GYMTRACE-1", &bytes))
}
pub(super) fn state(value: &HarvestResourceState) -> Result<Digest32, HarvestResourceError> {
    let bytes = encode(obj([
        ("version", 1_u16.to_value()),
        ("kind", Value::str("PhysicalHarvestResourceState")),
        ("binding", value.binding().to_value()),
        ("at", value.at.to_value()),
        (
            "used",
            Value::Array(
                value
                    .used
                    .iter()
                    .map(|(window, used)| {
                        obj([("window", window.to_value()), ("used", fraction(used))])
                    })
                    .collect(),
            ),
        ),
    ]))?;
    Ok(Digest32::derive("FMT-GYMTRACE-1", &bytes))
}
pub(super) fn receipt(value: &HarvestResourceReceipt) -> Result<Vec<u8>, HarvestResourceError> {
    let proofs = value
        .proofs
        .iter()
        .map(|proof| {
            canonical::decode(proof.p8_bytes()).map_err(|_| {
                invalid(
                    218,
                    "harvest_resources.proof",
                    "invalid checked physical-use record",
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    encode(obj([
        ("version", 1_u16.to_value()),
        ("kind", Value::str("PhysicalHarvestResourceStep")),
        ("opening_book", value.opening_book.to_value()),
        ("closing_book", value.closing_book.to_value()),
        ("at", value.at.to_value()),
        ("through", value.through.to_value()),
        ("harvest_uses", Value::Array(proofs)),
        (
            "charges",
            Value::Array(
                value
                    .charges
                    .iter()
                    .map(|charge| {
                        obj([
                            ("resource", charge.resource.to_value()),
                            ("window", charge.window.to_value()),
                            ("stand", charge.stand.to_value()),
                            ("tier", super::super::record::tier(charge.tier)),
                            ("ordinal", charge.ordinal.to_value()),
                            ("metric", metric(charge.metric)),
                            ("amount", fraction(&charge.amount)),
                            ("harvest_use", charge.harvest_use.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]))
}
