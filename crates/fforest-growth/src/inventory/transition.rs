use super::*;
use fforest_core::money::wide::WorkBudget;
use fforest_core::refusal::{ConservationKind, REF_114, REF_118, REF_119};
use fforest_core::units::ExactQty;
use std::collections::BTreeSet;

/// Stage one complete interval. Both input objects are borrowed immutably;
/// nothing becomes a next state until all validation and arithmetic succeed.
pub fn advance_inventory(
    opening: &InventoryState,
    batch: &InventoryBatch,
    registry: &UnitRegistry,
    limits: InventoryLimits,
    work: &mut WorkBudget,
) -> Result<InventoryTransition, InventoryError> {
    check_limit("opening cells", opening.stocks.len(), limits.max_cells)?;
    check_limit("changes", batch.cells.len(), limits.max_cells)?;
    check_limit(
        "harvest bookings",
        batch.harvest.len(),
        limits.max_harvest_bookings,
    )?;
    check_limit(
        "reclassifications",
        batch.reclassifications.len(),
        limits.max_reclassifications,
    )?;
    batch.context.validate()?;
    if opening.context.world != batch.context.world {
        return Err(refuse(REF_114, "growth.inventory.world"));
    }
    if opening.context.landbase != batch.context.landbase {
        return Err(refuse(REF_119, "growth.inventory.landbase"));
    }
    if opening.context.calendar != batch.context.calendar
        || batch.period.calendar() != &opening.context.calendar
        || batch.period.start() != opening.at
    {
        return Err(refuse(REF_118, "growth.inventory.period"));
    }
    let mut changes = BTreeMap::new();
    for change in &batch.cells {
        change.cell.validate()?;
        let stock = opening
            .stocks
            .get(&change.cell)
            .ok_or_else(|| InventoryError::MissingCell(change.cell.clone()))?;
        if changes.insert(change.cell.clone(), change).is_some() {
            return Err(InventoryError::DuplicateCell(change.cell.clone()));
        }
        for (field, quantity) in [
            ("growth", &change.growth),
            ("mortality", &change.mortality),
            ("closing", &change.closing),
        ] {
            validate_quantity(quantity, registry, false, field)?;
            check_context(stock, quantity, &change.cell, field)?;
        }
        if let Some(remeasurement) = &change.remeasurement {
            validate_quantity(&remeasurement.quantity, registry, true, "remeasurement")?;
            check_context(
                stock,
                &remeasurement.quantity,
                &change.cell,
                "remeasurement",
            )?;
            if !batch.period.contains(remeasurement.at) {
                return Err(refuse(
                    REF_711,
                    "growth.inventory.remeasurement.outside-period",
                ));
            }
        }
    }
    for (cell, stock) in &opening.stocks {
        validate_quantity(stock, registry, false, "opening")?;
        if !changes.contains_key(cell) {
            return Err(InventoryError::MissingChange(cell.clone()));
        }
    }

    let live = live_harvest(opening, batch, registry)?;
    let mut harvest = BTreeMap::new();
    for booking in &live {
        add_to(
            &mut harvest,
            &booking.cell,
            booking.quantity.fraction(),
            work,
        )?;
    }
    let mut incoming = BTreeMap::new();
    let mut outgoing = BTreeMap::new();
    let mut transfers = BTreeMap::new();
    for transfer in &batch.reclassifications {
        if transfers.insert(transfer.id, transfer).is_some() {
            return Err(refuse(
                REF_711,
                format!(
                    "growth.inventory.reclassification.duplicate.{}",
                    transfer.id
                ),
            ));
        }
    }
    for transfer in transfers.values() {
        transfer.from.validate()?;
        transfer.to.validate()?;
        if transfer.from == transfer.to
            || transfer.from.stand != transfer.to.stand
            || !batch.period.contains(transfer.at)
        {
            return Err(refuse(
                REF_711,
                format!("growth.inventory.reclassification.invalid.{}", transfer.id),
            ));
        }
        let from = opening
            .stocks
            .get(&transfer.from)
            .ok_or_else(|| InventoryError::MissingCell(transfer.from.clone()))?;
        let to = opening
            .stocks
            .get(&transfer.to)
            .ok_or_else(|| InventoryError::MissingCell(transfer.to.clone()))?;
        validate_quantity(&transfer.quantity, registry, false, "reclassification")?;
        check_context(from, &transfer.quantity, &transfer.from, "reclassification")?;
        check_context(to, &transfer.quantity, &transfer.to, "reclassification")?;
        add_to(
            &mut outgoing,
            &transfer.from,
            transfer.quantity.fraction(),
            work,
        )?;
        add_to(
            &mut incoming,
            &transfer.to,
            transfer.quantity.fraction(),
            work,
        )?;
    }

    let mut rows = Vec::with_capacity(opening.stocks.len());
    let mut drain = Vec::with_capacity(opening.stocks.len());
    let mut closing = BTreeMap::new();
    for (cell, stock) in &opening.stocks {
        let change = changes[cell];
        let cut = harvest.remove(cell).unwrap_or_else(|| WideFrac::integer(0));
        let reclass_in = incoming
            .remove(cell)
            .unwrap_or_else(|| WideFrac::integer(0));
        let reclass_out = outgoing
            .remove(cell)
            .unwrap_or_else(|| WideFrac::integer(0));
        let remeasurement = change.remeasurement.as_ref().map_or_else(
            || WideFrac::integer(0),
            |value| value.quantity.fraction().clone(),
        );
        // Exact signed inputs-minus-outputs residual. No decimal narrowing,
        // intermediate i128 sum or tolerance can erase an unbooked quantity.
        let mut residual = stock.fraction().add(change.growth.fraction(), work)?;
        residual = residual.add(&remeasurement, work)?.add(&reclass_in, work)?;
        residual = residual
            .sub(change.mortality.fraction(), work)?
            .sub(&cut, work)?
            .sub(&reclass_out, work)?
            .sub(change.closing.fraction(), work)?;
        if !residual.is_zero() {
            let zero = registry
                .bind_exact(
                    ExactQty::new(0, 0, stock.unit()),
                    stock.measurand().bases.clone(),
                )
                .map_err(|error| InventoryError::Quantity(CardApplyError::Quantity(error)))?;
            let refusal = Refusal::conservation_residual(
                ConservationKind::RollForward,
                &residual,
                &zero,
                Some(REF_711),
            )?;
            return Err(InventoryError::Balance {
                cell: cell.clone(),
                refusal,
            });
        }
        // Drain is realized harvest. Mortality remains its own biological
        // loss; combining the two changes the stated growth-to-drain metric.
        let total_drain = cut.clone();
        let growth_to_drain = if total_drain.is_zero() {
            GrowthToDrain::NoDrain
        } else {
            GrowthToDrain::Ratio(change.growth.fraction().div(&total_drain, work)?)
        };
        let cut = quantity_like(stock, cut, registry)?;
        drain.push(DrainReport {
            cell: cell.clone(),
            period: batch.period.clone(),
            opening: stock.clone(),
            growth: change.growth.clone(),
            mortality: change.mortality.clone(),
            harvest: cut.clone(),
            total_drain: quantity_like(stock, total_drain, registry)?,
            closing: change.closing.clone(),
            growth_to_drain,
        });
        rows.push(RollForward {
            cell: cell.clone(),
            period: batch.period.clone(),
            opening: stock.clone(),
            growth: change.growth.clone(),
            mortality: change.mortality.clone(),
            harvest: cut,
            remeasurement: quantity_like(stock, remeasurement, registry)?,
            reclass_in: quantity_like(stock, reclass_in, registry)?,
            reclass_out: quantity_like(stock, reclass_out, registry)?,
            closing: change.closing.clone(),
        });
        closing.insert(cell.clone(), change.closing.clone());
    }
    let next_state =
        InventoryState::from_checked(opening.context.clone(), batch.period.end(), closing)?;
    let input_digest = Digest32::derive(
        "FFOREST-GROWTH-INVENTORY-INPUT-1",
        &canonical::encode(&audit::batch_value(batch))?,
    );
    let mut result = InventoryTransition {
        context: opening.context.clone(),
        period: batch.period.clone(),
        opening_digest: opening.digest(),
        input_digest,
        next_state,
        rows,
        drain,
        live_harvest: live.into_iter().cloned().collect(),
        digest: Digest32::default(),
    };
    result.digest = Digest32::derive(
        "FFOREST-GROWTH-INVENTORY-TRANSITION-1",
        &result.audit_bytes()?,
    );
    Ok(result)
}

/// An iterative graph walk visits each record once after ordered indexing,
/// so a long chain never recurses or repeatedly traverses all predecessors.
fn live_harvest<'a>(
    opening: &InventoryState,
    batch: &'a InventoryBatch,
    registry: &UnitRegistry,
) -> Result<Vec<&'a HarvestBooking>, InventoryError> {
    let mut records = BTreeMap::new();
    for booking in &batch.harvest {
        if records.insert(booking.id, booking).is_some() {
            return Err(booking_error("duplicate-id", booking.id));
        }
        booking.cell.validate()?;
        let stock = opening
            .stocks
            .get(&booking.cell)
            .ok_or_else(|| InventoryError::MissingCell(booking.cell.clone()))?;
        validate_quantity(&booking.quantity, registry, false, "harvest")?;
        check_context(stock, &booking.quantity, &booking.cell, "harvest")?;
    }
    let mut successor = BTreeMap::new();
    for booking in records.values() {
        if let Some(previous) = booking.supersedes {
            let prior = records
                .get(&previous)
                .ok_or_else(|| booking_error("missing-predecessor", booking.id))?;
            // Moving a cut across the opening boundary changes the opening
            // stock itself. Applying that revision only to this period would
            // deplete the previous cut twice or silently restore it. Inspect
            // every edge, including intermediate corrections, before filtering
            // leaves. Current-to-future moves do not change opening inventory.
            if (prior.at < batch.period.start()) != (booking.at < batch.period.start()) {
                return Err(booking_error(
                    "crosses-opening-rebuild-earliest-period",
                    booking.id,
                ));
            }
            if successor.insert(previous, booking.id).is_some() {
                return Err(booking_error("forked-correction", previous));
            }
        }
    }
    let mut visited = BTreeSet::new();
    for root in records
        .values()
        .filter(|record| record.supersedes.is_none())
    {
        let mut id = root.id;
        loop {
            if !visited.insert(id) {
                return Err(booking_error("cycle", id));
            }
            match successor.get(&id) {
                Some(next) => id = *next,
                None => break,
            }
        }
    }
    if visited.len() != records.len() {
        let id = records
            .keys()
            .find(|id| !visited.contains(*id))
            .copied()
            .expect("a finite unvisited cycle exists");
        return Err(booking_error("cycle", id));
    }
    Ok(records
        .into_values()
        .filter(|record| !successor.contains_key(&record.id) && batch.period.contains(record.at))
        .collect())
}

fn add_to(
    table: &mut BTreeMap<AgeProductCell, WideFrac>,
    cell: &AgeProductCell,
    quantity: &WideFrac,
    work: &mut WorkBudget,
) -> Result<(), InventoryError> {
    let total = table
        .entry(cell.clone())
        .or_insert_with(|| WideFrac::integer(0));
    *total = total.add(quantity, work)?;
    Ok(())
}
