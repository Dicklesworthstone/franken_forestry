//! Atomic event application and exact replay balances.
use super::*;
use std::cmp::Ordering;

fn active(state: &CustodyState, id: LotId) -> Result<&CustodyLot, HaulError> {
    state.active.get(&id).ok_or_else(|| {
        if state.seen_lots.contains(&id) {
            HaulError::new(
                218,
                "custody.lot.inactive",
                "event names a retired lot identity",
            )
        } else {
            HaulError::new(
                110,
                "custody.lot.unknown",
                "event names an unknown lot identity",
            )
        }
    })
}
fn fresh(state: &CustodyState, id: LotId) -> Result<(), HaulError> {
    if state.seen_lots.contains(&id) {
        return Err(HaulError::new(
            218,
            "custody.lot.id",
            "lot identity has already existed; retired identities cannot be resurrected",
        ));
    }
    Ok(())
}
fn route(value: &CustodyRoute) -> Result<(), HaulError> {
    canonical::to_bytes(&value.from)?;
    canonical::to_bytes(&value.to)?;
    source(&value.evidence)
}
fn class(event: &CustodyEvent) -> EvidenceClass {
    let mut result = evidence::meet(&EvidenceClass::Derived, &event.evidence.class);
    match &event.action {
        CustodyAction::Move { route, .. } | CustodyAction::Dispose { route, .. } => {
            result = evidence::meet(&result, &route.evidence.class);
        }
        CustodyAction::AcceptedDelivery {
            route, acceptance, ..
        } => {
            result = evidence::meet(
                &evidence::meet(&result, &route.evidence.class),
                &acceptance.class,
            );
        }
        _ => {}
    }
    result
}
fn validate_event(
    event: &CustodyEvent,
    context: &CustodyContext,
    registry: &UnitRegistry,
) -> Result<(), HaulError> {
    WorldKind::from_value(&event.world.to_value())?;
    if event.world != context.world {
        return Err(world_error());
    }
    source(&event.evidence)?;
    if event.at > event.available_at {
        return Err(HaulError::new(
            210,
            "custody.event.time",
            "a realized event cannot be available before it occurs",
        ));
    }
    match &event.action {
        CustodyAction::Move {
            to, route: path, ..
        } => {
            canonical::to_bytes(&to.node)?;
            route(path)?;
            if path.to != to.node {
                return Err(HaulError::new(
                    210,
                    "custody.route.to",
                    "move destination and route endpoint differ",
                ));
            }
        }
        CustodyAction::Split { children, .. } => {
            if children.len() < 2 {
                return Err(HaulError::new(
                    110,
                    "custody.split",
                    "a split requires at least two children",
                ));
            }
            if children.len() > MAX_CUSTODY_CHILDREN {
                return Err(limit("custody.split.children"));
            }
            for child in children {
                context.quantity(&child.quantity, registry, true)?;
                if let Some(cohorts) = &child.cohorts {
                    if cohorts.is_empty() {
                        return Err(HaulError::new(
                            110,
                            "custody.split.cohorts",
                            "explicit cohort attribution cannot be empty",
                        ));
                    }
                    if cohorts.len() > MAX_CUSTODY_COHORTS {
                        return Err(limit("custody.split.cohorts"));
                    }
                    for cohort in cohorts {
                        context.quantity(&cohort.quantity, registry, true)?;
                    }
                }
            }
        }
        CustodyAction::Merge { lots, .. } => {
            if lots.len() < 2 {
                return Err(HaulError::new(
                    110,
                    "custody.merge",
                    "a merge requires at least two inputs",
                ));
            }
            if lots.len() > MAX_CUSTODY_CHILDREN {
                return Err(limit("custody.merge.inputs"));
            }
        }
        CustodyAction::Scale { ticket, .. } => {
            canonical::to_bytes(ticket)?;
        }
        CustodyAction::AcceptedDelivery {
            route: path,
            acceptance,
            ..
        } => {
            route(path)?;
            source(acceptance)?;
        }
        CustodyAction::Dispose { route: path, .. } => route(path)?,
        CustodyAction::Reject { .. } => {}
    }
    Ok(())
}
fn new_lot(
    parent: &CustodyLot,
    id: LotId,
    quantity: MeasuredQty,
    cohorts: Vec<CustodyCohort>,
    at: ForestTime,
    event_class: &EvidenceClass,
) -> CustodyLot {
    CustodyLot {
        id,
        world: parent.world.clone(),
        product: parent.product,
        quantity,
        location: parent.location.clone(),
        created_at: at,
        state_valid_from: at,
        cohorts,
        tickets: parent.tickets.clone(),
        evidence: evidence::meet(&parent.evidence, event_class),
    }
}
fn split(
    state: &mut CustodyState,
    id: LotId,
    children: &[LotShare],
    at: ForestTime,
    event_class: &EvidenceClass,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<(), HaulError> {
    let parent = active(state, id)?.clone();
    if state
        .seen_lots
        .len()
        .checked_add(children.len())
        .is_none_or(|n| n > MAX_CUSTODY_LOTS)
    {
        return Err(limit("custody.lot.identities"));
    }
    let retained: usize = state
        .active
        .values()
        .map(|lot| lot.cohorts.len())
        .sum::<usize>()
        + state
            .exits
            .iter()
            .map(|exit| exit.lot.cohorts.len())
            .sum::<usize>()
        - parent.cohorts.len();
    let incoming = children
        .iter()
        .try_fold(0_usize, |sum, child| {
            sum.checked_add(child.cohorts.as_ref().map_or(1, Vec::len))
        })
        .ok_or_else(|| limit("custody.split.cohorts"))?;
    if retained
        .checked_add(incoming)
        .is_none_or(|n| n > MAX_CUSTODY_COHORTS)
    {
        return Err(limit("custody.split.cohorts"));
    }
    let mut child_ids = BTreeSet::new();
    let mut sum = WideFrac::integer(0);
    let mut attributed = BTreeMap::<LotId, WideFrac>::new();
    let mut next = Vec::new();
    for child in children {
        fresh(state, child.id)?;
        if !child_ids.insert(child.id) {
            return Err(HaulError::new(
                218,
                "custody.split.child",
                "duplicate child identity",
            ));
        }
        sum = sum.add(child.quantity.fraction(), work)?;
        let shares = match &child.cohorts {
            Some(shares) => shares.clone(),
            None if parent.cohorts.len() == 1 => vec![CohortShare {
                origin: parent.cohorts[0].origin,
                quantity: child.quantity.clone(),
            }],
            None => {
                return Err(HaulError::new(
                    218,
                    "custody.split.cohorts",
                    "mixed source cohorts require explicit per-child quantity attribution",
                ));
            }
        };
        let mut origins = BTreeSet::new();
        let mut child_sum = WideFrac::integer(0);
        let mut cohorts = Vec::new();
        for share in shares {
            if !origins.insert(share.origin) {
                return Err(HaulError::new(
                    218,
                    "custody.split.cohort",
                    "duplicate source cohort in one child",
                ));
            }
            let original = parent
                .cohorts
                .iter()
                .find(|c| c.origin == share.origin)
                .ok_or_else(|| {
                    HaulError::new(
                        218,
                        "custody.split.cohort",
                        "child names a source cohort absent from its parent",
                    )
                })?;
            child_sum = child_sum.add(share.quantity.fraction(), work)?;
            let total = attributed
                .entry(share.origin)
                .or_insert(WideFrac::integer(0));
            *total = total.add(share.quantity.fraction(), work)?;
            let mut cohort = original.clone();
            cohort.quantity = share.quantity;
            cohorts.push(cohort);
        }
        if child_sum != *child.quantity.fraction() {
            return Err(conservation("custody.split.child_balance"));
        }
        cohorts.sort_by_key(|c| (c.cut_at, c.origin));
        next.push(new_lot(
            &parent,
            child.id,
            child.quantity.clone(),
            cohorts,
            at,
            event_class,
        ));
    }
    if sum != *parent.quantity.fraction() {
        return Err(conservation("custody.split.balance"));
    }
    for cohort in &parent.cohorts {
        if attributed.get(&cohort.origin) != Some(cohort.quantity.fraction()) {
            return Err(conservation("custody.split.source_balance"));
        }
    }
    state.active.remove(&id);
    for child in next {
        state.seen_lots.insert(child.id);
        state.active.insert(child.id, child);
    }
    // registry admission is checked for all shares before any operation.
    let _ = registry;
    Ok(())
}
fn merge(
    state: &mut CustodyState,
    ids: &[LotId],
    out: LotId,
    at: ForestTime,
    event_class: &EvidenceClass,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<(), HaulError> {
    fresh(state, out)?;
    if state.seen_lots.len() >= MAX_CUSTODY_LOTS {
        return Err(limit("custody.lot.identities"));
    }
    let mut unique = BTreeSet::new();
    let mut parents = Vec::new();
    for id in ids {
        if !unique.insert(*id) {
            return Err(HaulError::new(
                218,
                "custody.merge.inputs",
                "a lot cannot be consumed twice by one merge",
            ));
        }
        parents.push(active(state, *id)?.clone());
    }
    parents.sort_by_key(|lot| lot.id);
    let first = &parents[0];
    let mut amount = WideFrac::integer(0);
    let mut cohorts = BTreeMap::<LotId, CustodyCohort>::new();
    let mut tickets = BTreeSet::new();
    let mut merged_class = event_class.clone();
    for parent in &parents {
        if parent.product != first.product {
            return Err(HaulError::new(
                210,
                "custody.merge.product",
                "merge inputs have different admitted product identities",
            ));
        }
        if parent.location != first.location {
            return Err(HaulError::new(
                210,
                "custody.merge.location",
                "merge inputs must share a physical location and stage",
            ));
        }
        if parent.world != first.world {
            return Err(world_error());
        }
        state.context.quantity(&parent.quantity, registry, true)?;
        amount = amount.add(parent.quantity.fraction(), work)?;
        merged_class = evidence::meet(&merged_class, &parent.evidence);
        tickets.extend(parent.tickets.iter().cloned());
        for cohort in &parent.cohorts {
            if let Some(existing) = cohorts.get_mut(&cohort.origin) {
                if existing.cut_at != cohort.cut_at
                    || existing.created_at != cohort.created_at
                    || existing.available_at != cohort.available_at
                    || existing.source != cohort.source
                {
                    return Err(HaulError::new(
                        218,
                        "custody.merge.cohort",
                        "the same source identity has conflicting causal metadata",
                    ));
                }
                existing.quantity = state.context.measured(
                    existing
                        .quantity
                        .fraction()
                        .add(cohort.quantity.fraction(), work)?,
                    registry,
                )?;
            } else {
                cohorts.insert(cohort.origin, cohort.clone());
            }
        }
    }
    if cohorts.len() > MAX_CUSTODY_COHORTS {
        return Err(limit("custody.merge.cohorts"));
    }
    let mut cohorts: Vec<_> = cohorts.into_values().collect();
    cohorts.sort_by_key(|c| (c.cut_at, c.origin));
    let mut result = new_lot(
        first,
        out,
        state.context.measured(amount, registry)?,
        cohorts,
        at,
        &merged_class,
    );
    result.tickets = tickets;
    for id in ids {
        state.active.remove(id);
    }
    state.seen_lots.insert(out);
    state.active.insert(out, result);
    Ok(())
}
fn apply(
    state: &mut CustodyState,
    event: &CustodyEvent,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<(), HaulError> {
    let event_class = class(event);
    match &event.action {
        CustodyAction::Move { lot, to, route } => {
            let current = active(state, *lot)?;
            if current.location.node != route.from {
                return Err(HaulError::new(
                    210,
                    "custody.route.from",
                    "move route does not begin at the current lot location",
                ));
            }
            let current = state.active.get_mut(lot).expect("checked active lot");
            current.location = to.clone();
            current.state_valid_from = event.at;
            current.evidence = evidence::meet(&current.evidence, &event_class);
        }
        CustodyAction::Split { lot, children } => split(
            state,
            *lot,
            children,
            event.at,
            &event_class,
            registry,
            work,
        )?,
        CustodyAction::Merge { lots, out } => {
            merge(state, lots, *out, event.at, &event_class, registry, work)?
        }
        CustodyAction::Scale { lot, ticket } => {
            active(state, *lot)?;
            let current = state.active.get_mut(lot).expect("checked active lot");
            if !current.tickets.insert(ticket.clone()) {
                return Err(HaulError::new(
                    218,
                    "custody.scale.ticket",
                    "ticket is already attached to this lot",
                ));
            }
            current.state_valid_from = event.at;
            current.evidence = evidence::meet(&current.evidence, &event_class);
        }
        CustodyAction::Reject { lot, .. } => {
            active(state, *lot)?;
            let current = state.active.get_mut(lot).expect("checked active lot");
            current.state_valid_from = event.at;
            current.evidence = evidence::meet(&current.evidence, &event_class);
        }
        CustodyAction::AcceptedDelivery {
            lot,
            route,
            acceptance,
        } => {
            let current = active(state, *lot)?;
            if current.location.node != route.from {
                return Err(HaulError::new(
                    210,
                    "custody.route.from",
                    "delivery route does not begin at the current lot location",
                ));
            }
            let mut current = state.active.remove(lot).expect("checked active lot");
            current.state_valid_from = event.at;
            current.evidence = evidence::meet(&current.evidence, &event_class);
            state.exits.push(CustodyExit {
                lot: current,
                event: event.id,
                at: event.at,
                kind: CustodyExitKind::Delivered,
                route: route.clone(),
                acceptance: Some(acceptance.clone()),
            });
        }
        CustodyAction::Dispose { lot, kind, route } => {
            let current = active(state, *lot)?;
            if current.location.node != route.from {
                return Err(HaulError::new(
                    210,
                    "custody.route.from",
                    "disposal route does not begin at the current lot location",
                ));
            }
            let mut current = state.active.remove(lot).expect("checked active lot");
            current.state_valid_from = event.at;
            current.evidence = evidence::meet(&current.evidence, &event_class);
            state.exits.push(CustodyExit {
                lot: current,
                event: event.id,
                at: event.at,
                kind: CustodyExitKind::Disposed(*kind),
                route: route.clone(),
                acceptance: None,
            });
        }
    }
    state.evidence = evidence::meet(&state.evidence, &event_class);
    Ok(())
}

pub(super) fn check_cohorts(
    state: &CustodyState,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<(), HaulError> {
    let mut totals = BTreeMap::<LotId, WideFrac>::new();
    for lot in state
        .active
        .values()
        .chain(state.exits.iter().map(|exit| &exit.lot))
    {
        if lot.state_valid_from < lot.created_at || lot.state_valid_from > state.at {
            return Err(HaulError::new(
                210,
                "custody.lot.state_valid_from",
                "current lot snapshot is outside its physical creation and replay bounds",
            ));
        }
        state.context.quantity(&lot.quantity, registry, true)?;
        let mut lot_sum = WideFrac::integer(0);
        let mut seen = BTreeSet::new();
        for cohort in &lot.cohorts {
            state.context.quantity(&cohort.quantity, registry, true)?;
            if !seen.insert(cohort.origin) {
                return Err(HaulError::new(
                    218,
                    "custody.cohort",
                    "duplicate original source within one lot",
                ));
            }
            let original = state.origins.get(&cohort.origin).ok_or_else(|| {
                HaulError::new(
                    218,
                    "custody.cohort",
                    "source cohort is absent from the opening roster",
                )
            })?;
            let initial = &original.cohorts[0];
            if original.product != lot.product
                || original.world != lot.world
                || initial.cut_at != cohort.cut_at
                || initial.created_at != cohort.created_at
                || initial.available_at != cohort.available_at
                || initial.source != cohort.source
            {
                return Err(HaulError::new(
                    218,
                    "custody.cohort",
                    "source identity, world, product or causal clock changed",
                ));
            }
            lot_sum = lot_sum.add(cohort.quantity.fraction(), work)?;
            let total = totals.entry(cohort.origin).or_insert(WideFrac::integer(0));
            *total = total.add(cohort.quantity.fraction(), work)?;
        }
        if lot_sum != *lot.quantity.fraction() {
            return Err(conservation("custody.cohort.lot_balance"));
        }
    }
    for (id, initial) in &state.origins {
        if totals.get(id) != Some(initial.quantity.fraction()) {
            return Err(conservation("custody.cohort.origin_balance"));
        }
    }
    Ok(())
}
fn sums<'a>(
    lots: impl Iterator<Item = &'a CustodyLot>,
    work: &mut WorkBudget,
) -> Result<BTreeMap<Digest32, WideFrac>, HaulError> {
    let mut result = BTreeMap::<Digest32, WideFrac>::new();
    for lot in lots {
        let value = result.entry(lot.product).or_insert(WideFrac::integer(0));
        *value = value.add(lot.quantity.fraction(), work)?;
    }
    Ok(result)
}

/// Replay a complete ordered batch atomically. The opening state is immutable;
/// any validation, conservation, arithmetic or resource error returns no next
/// state. Quality expiry is not a physical exit and is not an event here.
pub fn replay_custody(
    opening: &CustodyState,
    batch: &CustodyBatch,
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<CustodyTransition, HaulError> {
    let mut work = WorkBudget::new(work_limit)?;
    replay_custody_with_budget(opening, batch, registry, &mut work)
}
pub(in crate::woodflow) fn replay_custody_with_budget(
    opening: &CustodyState,
    batch: &CustodyBatch,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<CustodyTransition, HaulError> {
    opening.context.validate(registry)?;
    WorldKind::from_value(&batch.world.to_value())?;
    if batch.world != opening.context.world {
        return Err(world_error());
    }
    if batch.events.len() > MAX_CUSTODY_EVENTS
        || opening
            .history
            .len()
            .checked_add(batch.events.len())
            .is_none_or(|n| n > MAX_CUSTODY_EVENTS)
    {
        return Err(limit("custody.events"));
    }
    if batch.through < opening.at || batch.as_of < opening.as_of || batch.through > batch.as_of {
        return Err(HaulError::new(
            210,
            "custody.batch.time",
            "physical time and as-of cannot regress, and through cannot exceed as-of",
        ));
    }
    let mut last = opening.at;
    let mut ids = BTreeSet::new();
    for event in &batch.events {
        validate_event(event, &opening.context, registry)?;
        if event.at < last || event.at > batch.through {
            return Err(HaulError::new(
                210,
                "custody.event.order",
                "events must be chronological within the physical replay window",
            ));
        }
        if event.available_at > batch.as_of {
            return Err(HaulError::new(
                108,
                "custody.event.available_at",
                "event was not available as of this replay",
            ));
        }
        if opening.seen_events.contains(&event.id) || !ids.insert(event.id) {
            return Err(HaulError::new(
                218,
                "custody.event.id",
                "event identity has already been applied or repeats within the batch",
            ));
        }
        last = event.at;
    }
    let input_bytes = record::batch(batch)?;
    let opening_digest = opening.digest()?;
    check_cohorts(opening, registry, work)?;
    let opening_sums = sums(opening.active.values(), work)?;
    let mut next = opening.clone();
    for event in &batch.events {
        apply(&mut next, event, registry, work)?;
        next.seen_events.insert(event.id);
        next.history.push(event.clone());
    }
    next.at = batch.through;
    next.as_of = batch.as_of;
    check_cohorts(&next, registry, work)?;
    let closing_sums = sums(next.active.values(), work)?;
    let exits = &next.exits[opening.exits.len()..];
    let delivered_sums = sums(
        exits
            .iter()
            .filter(|e| e.kind == CustodyExitKind::Delivered)
            .map(|e| &e.lot),
        work,
    )?;
    let disposed_sums = sums(
        exits
            .iter()
            .filter(|e| matches!(e.kind, CustodyExitKind::Disposed(_)))
            .map(|e| &e.lot),
        work,
    )?;
    let mut balances = Vec::new();
    let mut totals = [
        WideFrac::integer(0),
        WideFrac::integer(0),
        WideFrac::integer(0),
        WideFrac::integer(0),
    ];
    for (product, start) in opening_sums {
        let delivered = delivered_sums
            .get(&product)
            .cloned()
            .unwrap_or_else(|| WideFrac::integer(0));
        let disposed = disposed_sums
            .get(&product)
            .cloned()
            .unwrap_or_else(|| WideFrac::integer(0));
        let closing = closing_sums
            .get(&product)
            .cloned()
            .unwrap_or_else(|| WideFrac::integer(0));
        if delivered.add(&disposed, work)?.add(&closing, work)? != start {
            return Err(conservation("custody.product.balance"));
        }
        for (total, value) in totals
            .iter_mut()
            .zip([&start, &delivered, &disposed, &closing])
        {
            *total = total.add(value, work)?;
        }
        balances.push(CustodyBalance {
            product,
            opening: next.context.measured(start, registry)?,
            delivered: next.context.measured(delivered, registry)?,
            disposed: next.context.measured(disposed, registry)?,
            closing: next.context.measured(closing, registry)?,
        });
    }
    next.p8_bytes()?;
    let result = CustodyTransition {
        opening: opening_digest,
        input: Digest32::derive("fforest-market/woodflow/custody-batch-v1", &input_bytes),
        input_bytes,
        opening_quantity: next.context.measured(totals[0].clone(), registry)?,
        delivered: next.context.measured(totals[1].clone(), registry)?,
        disposed: next.context.measured(totals[2].clone(), registry)?,
        closing_quantity: next.context.measured(totals[3].clone(), registry)?,
        next,
        balances,
        work_used: work.used(),
    };
    result.p8_bytes()?;
    Ok(result)
}

/// Check a separately supplied closing inventory against replay. Missing or
/// reduced stock has no lawful accounting event here and refuses 167; extra
/// stock refuses 165. This checks declarations, not their external authority.
pub fn check_custody_closing(
    expected: &CustodyState,
    declared: &[CustodyLot],
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<(), HaulError> {
    expected.context.validate(registry)?;
    if declared.len() > MAX_CUSTODY_LOTS {
        return Err(limit("custody.closing"));
    }
    let mut observed = BTreeMap::new();
    for lot in declared {
        if lot.world != expected.context.world {
            return Err(world_error());
        }
        expected.context.quantity(&lot.quantity, registry, true)?;
        if observed.insert(lot.id, lot).is_some() {
            return Err(HaulError::new(
                218,
                "custody.closing",
                "duplicate closing lot identity",
            ));
        }
    }
    let mut work = WorkBudget::new(work_limit)?;
    for (id, lot) in &expected.active {
        let Some(value) = observed.remove(id) else {
            return Err(HaulError::new(
                167,
                "custody.closing",
                "merchantable physical stock disappeared without a delivery or dated disposal",
            ));
        };
        match value
            .quantity
            .fraction()
            .cmp(lot.quantity.fraction(), &mut work)?
        {
            Ordering::Less => {
                return Err(HaulError::new(
                    167,
                    "custody.closing",
                    "lot quantity decreased without a permitted accounting event",
                ));
            }
            Ordering::Greater => return Err(conservation("custody.closing")),
            Ordering::Equal => {}
        }
        if value != lot {
            return Err(HaulError::new(
                218,
                "custody.closing",
                "closing source, product, clock, location or history differs from replay",
            ));
        }
    }
    if !observed.is_empty() {
        return Err(conservation("custody.closing"));
    }
    Ok(())
}
