//! Deterministic audit bytes. No decoder grants source or inventory authority.
use super::*;
use fforest_core::canonical::{Value, obj};

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        result.push(char::from(DIGITS[usize::from(byte >> 4)]));
        result.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    result
}

fn context(value: &InventoryContext) -> Value {
    obj([
        ("world", value.world.to_value()),
        ("landbase", value.landbase.to_value()),
        ("calendar", value.calendar.to_value()),
    ])
}
fn period(value: &InventoryPeriod) -> Value {
    obj([
        ("calendar", value.calendar().to_value()),
        ("start", value.start().to_value()),
        ("end_exclusive", value.end().to_value()),
    ])
}
fn cell(value: &AgeProductCell) -> Value {
    let (from, to) = value.age_years();
    obj([
        ("stand", value.stand.to_value()),
        ("age_class", value.age_class.to_value()),
        ("age_years_start", from.to_value()),
        ("age_years_end_exclusive", to.to_value()),
        ("product", value.product.to_value()),
    ])
}
fn quantity(value: &MeasuredQty) -> Value {
    let row = value.unit_definition();
    obj([
        ("measurand", value.measurand().to_value()),
        (
            "definition",
            obj([
                ("id", row.id.to_value()),
                ("dimension", row.dimension.to_value()),
                ("si", row.si.to_value()),
                ("bases", row.bases.to_value()),
            ]),
        ),
        (
            "exact_fraction",
            Value::str(hex(&value.fraction().to_bytes())),
        ),
    ])
}
fn harvest(value: &HarvestBooking) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("cell", cell(&value.cell)),
        ("at", value.at.to_value()),
        ("quantity", quantity(&value.quantity)),
        ("source", value.source.to_value()),
        ("supersedes", value.supersedes.to_value()),
    ])
}
fn change(value: &CellChange) -> Value {
    obj([
        ("cell", cell(&value.cell)),
        ("growth", quantity(&value.growth)),
        ("mortality", quantity(&value.mortality)),
        ("closing", quantity(&value.closing)),
        (
            "remeasurement",
            value.remeasurement.as_ref().map_or(Value::Null, |entry| {
                obj([
                    ("at", entry.at.to_value()),
                    ("quantity", quantity(&entry.quantity)),
                    ("source", entry.source.to_value()),
                ])
            }),
        ),
    ])
}
fn reclassification(value: &Reclassification) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("from", cell(&value.from)),
        ("to", cell(&value.to)),
        ("at", value.at.to_value()),
        ("quantity", quantity(&value.quantity)),
        ("source", value.source.to_value()),
    ])
}
fn rollforward(value: &RollForward) -> Value {
    obj([
        ("cell", cell(&value.cell)),
        ("period", period(&value.period)),
        ("opening", quantity(&value.opening)),
        ("growth", quantity(&value.growth)),
        ("mortality", quantity(&value.mortality)),
        ("harvest", quantity(&value.harvest)),
        ("remeasurement", quantity(&value.remeasurement)),
        ("reclass_in", quantity(&value.reclass_in)),
        ("reclass_out", quantity(&value.reclass_out)),
        ("closing", quantity(&value.closing)),
    ])
}
fn drain(value: &DrainReport) -> Value {
    obj([
        ("cell", cell(&value.cell)),
        ("period", period(&value.period)),
        ("opening", quantity(&value.opening)),
        ("growth", quantity(&value.growth)),
        ("mortality", quantity(&value.mortality)),
        ("harvest", quantity(&value.harvest)),
        ("total_drain", quantity(&value.total_drain)),
        ("closing", quantity(&value.closing)),
        (
            "growth_to_drain",
            match &value.growth_to_drain {
                GrowthToDrain::NoDrain => Value::str("NoDrain"),
                GrowthToDrain::Ratio(value) => obj([("Ratio", Value::str(hex(&value.to_bytes())))]),
            },
        ),
    ])
}
pub(super) fn state_value(value: &InventoryState) -> Value {
    obj([
        ("version", 1u8.to_value()),
        ("context", context(&value.context)),
        ("at", value.at.to_value()),
        (
            "stocks",
            Value::Array(
                value
                    .stocks
                    .iter()
                    .map(|(key, amount)| obj([("cell", cell(key)), ("quantity", quantity(amount))]))
                    .collect(),
            ),
        ),
    ])
}
pub(super) fn batch_value(value: &InventoryBatch) -> Value {
    let mut cells: Vec<_> = value.cells.iter().collect();
    cells.sort_by(|a, b| a.cell.cmp(&b.cell));
    let mut bookings: Vec<_> = value.harvest.iter().collect();
    bookings.sort_by_key(|entry| entry.id);
    let mut transfers: Vec<_> = value.reclassifications.iter().collect();
    transfers.sort_by_key(|entry| entry.id);
    obj([
        ("version", 1u8.to_value()),
        ("context", context(&value.context)),
        ("period", period(&value.period)),
        (
            "cells",
            Value::Array(cells.into_iter().map(change).collect()),
        ),
        (
            "harvest",
            Value::Array(bookings.into_iter().map(harvest).collect()),
        ),
        (
            "reclassifications",
            Value::Array(transfers.into_iter().map(reclassification).collect()),
        ),
    ])
}
pub(super) fn transition_value(value: &InventoryTransition) -> Value {
    obj([
        ("version", 1u8.to_value()),
        ("context", context(&value.context)),
        ("period", period(&value.period)),
        ("opening_digest", value.opening_digest.to_value()),
        ("input_digest", value.input_digest.to_value()),
        ("closing_digest", value.next_state.digest().to_value()),
        (
            "rollforward",
            Value::Array(value.rows.iter().map(rollforward).collect()),
        ),
        (
            "drain_by_age_product",
            Value::Array(value.drain.iter().map(drain).collect()),
        ),
        (
            "live_harvest",
            Value::Array(value.live_harvest.iter().map(harvest).collect()),
        ),
    ])
}
