//! Canonical diagnostic receipts and price-independent physical identities.

use super::*;
use crate::market::products::quantity_record;
use fforest_growth::projection::StepContext;

fn encode(value: Value) -> Result<Vec<u8>, HaulError> {
    let bytes = canonical::encode(&value)?;
    if bytes.len() > MAX_CUSTODY_RECORD_BYTES {
        return Err(limit("harvest.stock.record"));
    }
    Ok(bytes)
}
fn context(value: &StepContext) -> Value {
    obj([
        ("world", value.world.to_value()),
        ("landbase", value.landbase.to_value()),
        ("calendar", value.calendar.to_value()),
        ("cut_at", value.from.to_value()),
        ("stand", value.list.stand.to_value()),
        ("realization", value.list.realization.to_value()),
        ("particle", value.list.particle.to_value()),
    ])
}
fn proof(value: &HaulEvidence) -> Value {
    obj([
        ("source", value.source.digest.to_value()),
        ("class", value.class.to_value()),
    ])
}
fn quantity(value: &MeasuredQty, registry: &UnitRegistry) -> Result<Value, HaulError> {
    quantity_record(value, registry).map_err(|e| HaulError::new(e.code().0, e.field(), e.detail()))
}
pub(super) fn physical_cut(value: &HarvestBuckingReport) -> Result<Digest32, HaulError> {
    let harvest = value.harvest();
    Ok(Digest32::derive(
        "FFOREST-PHYSICAL-HARVEST-CUT-1",
        &encode(obj([
            ("context", context(&harvest.context)),
            ("opening", Digest32(harvest.opening.0).to_value()),
            ("closing", Digest32(harvest.closing.0).to_value()),
        ]))?,
    ))
}
pub(super) fn forest_boundary(value: &HarvestBuckingReport) -> Result<Digest32, HaulError> {
    Ok(Digest32::derive(
        "FFOREST-HARVEST-STOCK-FOREST-BOUNDARY-1",
        &encode(context(&value.harvest().context))?,
    ))
}
pub(super) fn lot(cut: Digest32, record: u32, from: u32, to: u32) -> Result<LotId, HaulError> {
    Ok(LotId(Digest32::derive(
        "FFOREST-HARVEST-STOCK-LOT-1",
        &encode(obj([
            ("physical_cut", cut.to_value()),
            ("record", record.to_value()),
            ("from_mm", from.to_value()),
            ("to_mm", to.to_value()),
        ]))?,
    )))
}
pub(super) fn pattern(
    harvest: &HarvestBuckingReport,
    value: &BuckPattern,
) -> Result<Digest32, HaulError> {
    Ok(Digest32::derive(
        "FFOREST-HARVEST-STOCK-PATTERN-1",
        &encode(obj([
            ("harvest", harvest.digest().to_value()),
            ("graph", value.graph_inputs().to_value()),
            ("stem", value.stem().to_value()),
            ("draw", value.draw().to_value()),
            (
                "arcs",
                Value::Array(
                    value
                        .arcs()
                        .iter()
                        .map(|arc| arc.source().to_value())
                        .collect(),
                ),
            ),
        ]))?,
    ))
}
pub(super) fn line(
    cut: Digest32,
    harvest: Digest32,
    value: &HarvestStockLine,
    removed_tpa: &WideFrac,
    registry: &UnitRegistry,
) -> Result<Vec<u8>, HaulError> {
    encode(obj([
        ("version", 1_u8.to_value()),
        ("method", Value::str("harvest-stock-line-v1")),
        ("physical_cut", cut.to_value()),
        ("harvest", harvest.to_value()),
        ("record", value.record.to_value()),
        ("stem", value.stem.to_value()),
        ("profile", value.profile.to_value()),
        ("pattern", value.pattern.to_value()),
        ("arc", value.arc.to_value()),
        ("from_mm", value.from_mm.to_value()),
        ("to_mm", value.to_mm.to_value()),
        (
            "removed_tpa_exact",
            canonical::hex_bytes(&removed_tpa.to_bytes()),
        ),
        ("represented_stems", value.represented_stems.to_value()),
        (
            "purpose",
            Value::str(if value.destination.is_some() {
                "SelectedCommercial"
            } else {
                "CutToWaste"
            }),
        ),
        (
            "planned_outlet",
            value
                .destination
                .as_ref()
                .map(|d| d.outlet.clone())
                .to_value(),
        ),
        ("product", value.product.to_value()),
        ("lot", value.lot.to_value()),
        ("quantity", quantity(&value.quantity, registry)?),
        ("evidence", value.evidence.to_value()),
    ]))
}
pub(super) fn receipt(
    cut: Digest32,
    forest_boundary: Digest32,
    harvest: &HarvestBuckingReport,
    request: &HarvestStockRequest,
    lines: &[HarvestStockLine],
    class: &EvidenceClass,
) -> Result<Vec<u8>, HaulError> {
    let physical = harvest.harvest();
    let mut records = Vec::with_capacity(lines.len());
    for line in lines {
        records.push(canonical::decode(line.p8_bytes())?);
    }
    encode(obj([
        ("version", 1_u8.to_value()),
        ("method", Value::str("harvest-stock-admission-v1")),
        ("physical_cut", cut.to_value()),
        ("forest_boundary", forest_boundary.to_value()),
        ("context", context(&physical.context)),
        ("opening", Digest32(physical.opening.0).to_value()),
        ("closing", Digest32(physical.closing.0).to_value()),
        ("harvest_source", physical.source.to_value()),
        ("harvest", harvest.digest().to_value()),
        ("harvest_inputs", harvest.inputs().to_value()),
        ("bucking_inputs", harvest.bucking().inputs().to_value()),
        ("landing", request.landing.to_value()),
        ("created_at", request.created_at.to_value()),
        ("available_at", request.available_at.to_value()),
        ("as_of", request.as_of.to_value()),
        ("waste_product", request.waste_product.to_value()),
        ("source", proof(&request.evidence)),
        ("lines", Value::Array(records)),
        ("evidence", class.to_value()),
    ]))
}
pub(super) fn transition(
    opening: Digest32,
    next: &CustodyState,
    cut: Digest32,
    balances: &[HarvestStockBalance],
    work_used: u64,
    registry: &UnitRegistry,
) -> Result<Vec<u8>, HaulError> {
    let mut rows = Vec::with_capacity(balances.len());
    for row in balances {
        rows.push(obj([
            ("product", row.product.to_value()),
            ("opening", quantity(&row.opening, registry)?),
            ("admitted", quantity(&row.admitted, registry)?),
            ("closing", quantity(&row.closing, registry)?),
        ]));
    }
    encode(obj([
        ("version", 1_u8.to_value()),
        ("method", Value::str("harvest-stock-transition-v1")),
        ("opening", opening.to_value()),
        ("closing", next.digest()?.to_value()),
        ("physical_cut", cut.to_value()),
        (
            "admission",
            next.harvest_admissions[&cut].digest().to_value(),
        ),
        ("balances", Value::Array(rows)),
        ("work_used", work_used.to_value()),
    ]))
}
