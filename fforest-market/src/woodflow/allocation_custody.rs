//! Explicit source-cohort attribution from an allocation scenario into custody.
//!
//! Assignment to an outlet is not delivery. All cut wood stays at its supplied
//! landing; only conserving split/merge events are generated. The caller must
//! choose the cohort attribution policy, which remains bound into the result.

use super::{
    AllocationReport, AllocationRequest, AllocationStock, CustodyAction, CustodyBatch,
    CustodyContext, CustodyEvent, CustodyLocation, CustodyLot, CustodyStage, CustodyState,
    CustodyTransition, CutLotInput, HaulError, HaulEvidence, LotShare,
    allocation::stock_key,
    custody::{MAX_CUSTODY_RECORD_BYTES, replay_custody_with_budget},
};
use fforest_core::{
    canonical::{self, Canonical, Value, obj, variant},
    ids::{Digest32, EvidenceRef, LotId, MarketNodeId, NodeRef, UnitId, WorldKind},
    money::wide::{WideFrac, WorkBudget},
    time::ForestTime,
    units::{ExactValue, MeasuredQty, UnitRegistry},
};
use std::{cmp::Ordering, collections::BTreeMap};

const MAX_RECORD_BYTES: usize = 64 * 1024 * 1024;

fn world_limit(detail: &str) -> HaulError {
    HaulError::new(242, "allocation.custody.world", detail)
}

fn world_shape_size(size: Option<usize>) -> Result<usize, HaulError> {
    size.filter(|size| *size <= MAX_CUSTODY_RECORD_BYTES)
        .ok_or_else(|| world_limit("world description exceeds its implementation byte bound"))
}

fn world_text_size(used: &mut usize, text: &str) -> Result<(), HaulError> {
    // P-8 needs at most six output bytes per input byte (a control escape).
    // Check before to_value/from_value can clone a caller's unbounded string.
    *used = world_shape_size(
        text.len()
            .checked_mul(6)
            .and_then(|size| used.checked_add(size)),
    )?;
    Ok(())
}

fn world_copies_fit(bytes: usize, copies: usize) -> Result<(), HaulError> {
    if bytes
        .checked_mul(copies)
        .is_none_or(|size| size > MAX_CUSTODY_RECORD_BYTES)
    {
        return Err(world_limit(
            "repeated world identity exceeds the custody record byte bound",
        ));
    }
    Ok(())
}

fn bounded_world_bytes(
    world: &WorldKind,
    source_count: usize,
    assigned_count: usize,
    stranded_count: usize,
) -> Result<Vec<u8>, HaulError> {
    // Conservative allocation guards, not limits on world semantics. Fixed
    // fields and Replay's checked, at-most-eight-row anchor fit in 4 KiB;
    // each Sim class adds less than 128 bytes besides its escaped identifier.
    // Roster accounting happens before walking or materializing its members.
    let mut shape = 4096usize;
    match world {
        WorldKind::Sim { truth, .. } => {
            shape = world_shape_size(
                truth
                    .sealed_classes()
                    .len()
                    .checked_mul(128)
                    .and_then(|size| shape.checked_add(size)),
            )?;
            world_text_size(&mut shape, truth.sealer().as_str())?;
            for class in truth.sealed_classes() {
                world_text_size(&mut shape, class.id())?;
            }
        }
        WorldKind::Shadow { tenant } | WorldKind::Real { tenant } => {
            world_text_size(&mut shape, tenant.as_str())?;
        }
        WorldKind::Replay { .. } => {}
    }
    let bytes = canonical::to_bytes(world)?;
    let overflow = || world_limit("world-copy count exceeds the implementation bound");
    let groups = assigned_count
        .checked_add(stranded_count)
        .ok_or_else(overflow)?;
    // At most one split per source and one merge per final group. The opening
    // retains source + active lots; the transition retains its batch and the
    // closing state's event history. Use the exact encoded world length and
    // this conservative event upper bound before creating any repeated lot or
    // event worlds, even when a particular scenario would need fewer events.
    let events = source_count.checked_add(groups).ok_or_else(overflow)?;
    let opening = source_count
        .checked_mul(2)
        .and_then(|size| size.checked_add(1))
        .ok_or_else(overflow)?;
    let transition = events
        .checked_mul(2)
        .and_then(|size| size.checked_add(source_count))
        .and_then(|size| size.checked_add(groups))
        .and_then(|size| size.checked_add(2))
        .ok_or_else(overflow)?;
    world_copies_fit(bytes.len(), opening)?;
    world_copies_fit(bytes.len(), transition)?;
    Ok(bytes)
}

/// An explicit scenario assumption about which already-cut wood fills first.
/// This is not inferred from the allocator's aggregate balances or from prices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllocationCohortPolicy {
    OldestCutFirst,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AllocationLotPurpose {
    Assigned {
        unit: UnitId,
        landing: NodeRef,
        outlet: MarketNodeId,
    },
    Stranded {
        landing: NodeRef,
    },
}

/// A planned outlet assignment or stranded remainder, still physically on hand.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllocationCustodyLot {
    pub lot: LotId,
    pub purpose: AllocationLotPurpose,
    pub quantity: MeasuredQty,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllocationCustodyReport {
    allocation: Digest32,
    policy: AllocationCohortPolicy,
    opening: CustodyState,
    transition: CustodyTransition,
    lots: Vec<AllocationCustodyLot>,
    bytes: Vec<u8>,
    digest: Digest32,
}
impl AllocationCustodyReport {
    pub fn allocation(&self) -> Digest32 {
        self.allocation
    }
    pub fn policy(&self) -> AllocationCohortPolicy {
        self.policy
    }
    pub fn opening_state(&self) -> &CustodyState {
        &self.opening
    }
    pub fn transition(&self) -> &CustodyTransition {
        &self.transition
    }
    pub fn state(&self) -> &CustodyState {
        self.transition.next_state()
    }
    pub fn lots(&self) -> &[AllocationCustodyLot] {
        &self.lots
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

struct SourceLot {
    unit: UnitId,
    landing: NodeRef,
    lot: CustodyLot,
    remaining: WideFrac,
    pieces: Vec<(AllocationLotPurpose, WideFrac)>,
}

fn purpose(value: &AllocationLotPurpose) -> Value {
    match value {
        AllocationLotPurpose::Assigned {
            unit,
            landing,
            outlet,
        } => variant(
            "Assigned",
            obj([
                ("unit", unit.to_value()),
                ("landing", landing.to_value()),
                ("outlet", outlet.to_value()),
            ]),
        ),
        AllocationLotPurpose::Stranded { landing } => {
            variant("Stranded", obj([("landing", landing.to_value())]))
        }
    }
}

fn identity(namespace: Digest32, kind: &str, body: Value) -> Result<Digest32, HaulError> {
    Ok(Digest32::derive(
        "FFOREST-ALLOCATION-CUSTODY-ID-1",
        &canonical::encode(&obj([
            ("namespace", namespace.to_value()),
            ("kind", Value::str(kind)),
            ("body", body),
        ]))?,
    ))
}

fn measured(
    value: WideFrac,
    allocation: &AllocationReport,
    registry: &UnitRegistry,
) -> Result<MeasuredQty, HaulError> {
    Ok(MeasuredQty::from_fraction(
        value,
        allocation.scope().per.quantity().value().unit,
        allocation.scope().per.measurand().clone(),
        registry,
    )?)
}

fn fraction(
    value: &ExactValue,
    allocation: &AllocationReport,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<WideFrac, HaulError> {
    if value.unit_definition() != allocation.scope().per.quantity().unit_definition()
        || value.bases() != &allocation.scope().per.measurand().bases
    {
        return Err(HaulError::new(
            107,
            "allocation.custody.quantity",
            "allocation quantity context differs",
        ));
    }
    Ok(MeasuredQty::from_exact(
        value.value(),
        allocation.scope().per.measurand().clone(),
        registry,
        work,
    )?
    .fraction()
    .clone())
}

fn event(
    events: &mut Vec<CustodyEvent>,
    namespace: Digest32,
    world: &WorldKind,
    at: ForestTime,
    evidence: &HaulEvidence,
    action: CustodyAction,
) -> Result<(), HaulError> {
    let id = identity(namespace, "event", (events.len() as u64).to_value())?;
    events.push(CustodyEvent {
        id,
        world: world.clone(),
        at,
        available_at: at,
        evidence: evidence.clone(),
        action,
    });
    Ok(())
}

/// Replays conserving lot splits/merges for the exact supplied allocation.
///
/// Original stock rows are canonicalized without removing duplicates. Their
/// occurrences receive stable identities, and the explicit oldest-cut policy
/// attributes fills in the allocator's outlet order. Distinct original clocks
/// survive merges as separate cohorts. Deferred standing creates no cut lot.
/// Neither assigned nor stranded wood is moved or removed from custody.
///
/// The world, all allocation inputs, policy and full custody trace are bound
/// into a diagnostic result. This does not admit a field source, qualify the
/// product, verify the landing-to-route-origin binding, or grant dispatch.
/// World identity uses an early conservative implementation byte budget,
/// including its possible source-lot and event copies, before materialization.
/// Oversized descriptions refuse 242 without returning a partial custody state.
pub fn build_allocation_custody(
    allocation: &AllocationReport,
    request: &AllocationRequest<'_>,
    world: WorldKind,
    policy: AllocationCohortPolicy,
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<AllocationCustodyReport, HaulError> {
    allocation.check_inputs(request, registry)?;
    let source_count = request
        .stocks
        .iter()
        .filter(|stock| {
            matches!(stock, AllocationStock::RealizedCut { quantity, .. }
                if !quantity.fraction().is_zero())
        })
        .count();
    let world_bytes = bounded_world_bytes(
        &world,
        source_count,
        allocation.allocated().len(),
        allocation.stranded().len(),
    )?;
    let mut work = WorkBudget::new(work_limit)?;
    let allocation_digest = allocation.digest()?;
    let namespace = Digest32::derive(
        "FFOREST-ALLOCATION-CUSTODY-SCOPE-1",
        &canonical::encode(&obj([
            ("allocation", allocation_digest.to_value()),
            ("world", canonical::decode(&world_bytes)?),
            ("policy", Value::str("oldest-cut-first")),
        ]))?,
    );
    let context = CustodyContext::new(
        world.clone(),
        allocation.scope().per.quantity().value().unit,
        allocation.scope().per.measurand().clone(),
        registry,
    )?;
    // Validate the retained physical definition even when there is no cut stock.
    if context.coordinate().unit_definition() != allocation.scope().per.quantity().unit_definition()
    {
        return Err(HaulError::new(
            109,
            "allocation.custody.coordinate",
            "allocation's admitted unit definition changed",
        ));
    }
    let at = allocation.scope().as_of;
    let source = HaulEvidence {
        source: EvidenceRef {
            digest: allocation_digest,
        },
        class: allocation.evidence().clone(),
    };
    let mut keyed = request
        .stocks
        .iter()
        .filter(|stock| matches!(stock, AllocationStock::RealizedCut { .. }))
        .map(|stock| Ok((stock_key(stock)?, stock)))
        .collect::<Result<Vec<_>, HaulError>>()?;
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    let mut sources = Vec::new();
    for (occurrence, (key, stock)) in keyed.into_iter().enumerate() {
        let AllocationStock::RealizedCut {
            unit,
            landing,
            cut_at,
            available_at,
            quantity,
            evidence,
        } = stock
        else {
            unreachable!()
        };
        if quantity.fraction().is_zero() {
            continue;
        }
        let id = LotId(identity(
            namespace,
            "cut-source",
            obj([
                ("stock", canonical::decode(&key)?),
                ("occurrence", (occurrence as u64).to_value()),
            ]),
        )?);
        let lot = CustodyLot::new(
            CutLotInput {
                id,
                world: world.clone(),
                product: allocation.scope().product,
                quantity: quantity.clone(),
                location: CustodyLocation {
                    node: landing.clone(),
                    stage: CustodyStage::Landing,
                },
                cut_at: *cut_at,
                created_at: *cut_at,
                available_at: *available_at,
                source: evidence.clone(),
            },
            registry,
        )?;
        sources.push(SourceLot {
            unit: *unit,
            landing: landing.clone(),
            remaining: quantity.fraction().clone(),
            // Assignment assumptions apply even when this source needs no
            // split or merge. Its original cohort evidence remains intact.
            lot: lot.with_additional_evidence(allocation.evidence(), at)?,
            pieces: Vec::new(),
        });
    }
    // Ties retain the canonical source identity, including repeated-row ordinal.
    sources.sort_by_key(|source| {
        (
            source.unit,
            source.lot.cohorts()[0].cut_at(),
            source.lot.id(),
        )
    });
    for row in allocation.allocated() {
        let target = AllocationLotPurpose::Assigned {
            unit: row.unit,
            landing: row.landing.clone(),
            outlet: row.outlet.clone(),
        };
        let mut remaining = fraction(&row.quantity, allocation, registry, &mut work)?;
        for source in sources
            .iter_mut()
            .filter(|source| source.unit == row.unit && source.landing == row.landing)
        {
            if remaining.is_zero() {
                break;
            }
            let take = if source.remaining.cmp(&remaining, &mut work)? == Ordering::Less {
                source.remaining.clone()
            } else {
                remaining.clone()
            };
            if take.is_zero() {
                continue;
            }
            source.remaining = source.remaining.sub(&take, &mut work)?;
            remaining = remaining.sub(&take, &mut work)?;
            source.pieces.push((target.clone(), take));
        }
        if !remaining.is_zero() {
            return Err(HaulError::new(
                165,
                "allocation.custody.attribution",
                "assigned stock exceeds its source cohorts",
            ));
        }
    }
    for source in &mut sources {
        if !source.remaining.is_zero() {
            source.pieces.push((
                AllocationLotPurpose::Stranded {
                    landing: source.landing.clone(),
                },
                source.remaining.clone(),
            ));
        }
    }
    let opening_lots: Vec<_> = sources.iter().map(|source| source.lot.clone()).collect();
    let opening =
        CustodyState::new_with_budget(context, at, at, &opening_lots, registry, &mut work)?;
    let mut events = Vec::new();
    let mut groups: BTreeMap<AllocationLotPurpose, Vec<LotId>> = BTreeMap::new();
    for source_lot in sources {
        let mut sum = WideFrac::integer(0);
        for (_, quantity) in &source_lot.pieces {
            sum = sum.add(quantity, &mut work)?;
        }
        if sum != *source_lot.lot.quantity().fraction() || source_lot.pieces.is_empty() {
            return Err(HaulError::new(
                165,
                "allocation.custody.split",
                "attributed pieces do not conserve their cut source",
            ));
        }
        let one = source_lot.pieces.len() == 1;
        let mut children = Vec::new();
        for (index, (target, amount)) in source_lot.pieces.into_iter().enumerate() {
            let id = if one {
                source_lot.lot.id()
            } else {
                LotId(identity(
                    namespace,
                    "piece",
                    obj([
                        ("parent", source_lot.lot.id().to_value()),
                        ("purpose", purpose(&target)),
                        ("index", (index as u64).to_value()),
                    ]),
                )?)
            };
            groups.entry(target).or_default().push(id);
            children.push(LotShare::new(id, measured(amount, allocation, registry)?));
        }
        if !one {
            event(
                &mut events,
                namespace,
                &world,
                at,
                &source,
                CustodyAction::Split {
                    lot: source_lot.lot.id(),
                    children,
                },
            )?;
        }
    }
    let mut final_ids = Vec::new();
    for (target, mut ids) in groups {
        ids.sort();
        let out = if ids.len() == 1 {
            ids[0]
        } else {
            let out = LotId(identity(namespace, "aggregate", purpose(&target))?);
            event(
                &mut events,
                namespace,
                &world,
                at,
                &source,
                CustodyAction::Merge { lots: ids, out },
            )?;
            out
        };
        final_ids.push((target, out));
    }
    let transition = replay_custody_with_budget(
        &opening,
        &CustodyBatch {
            world,
            through: at,
            as_of: at,
            events,
        },
        registry,
        &mut work,
    )?;
    let total = fraction(allocation.total_cut(), allocation, registry, &mut work)?;
    if *transition.closing_quantity().fraction() != total
        || !transition.delivered().fraction().is_zero()
        || !transition.disposed().fraction().is_zero()
    {
        return Err(HaulError::new(
            165,
            "allocation.custody.total",
            "allocation must preserve all realized cut on hand",
        ));
    }
    let mut lots = Vec::new();
    let mut stranded = BTreeMap::<NodeRef, WideFrac>::new();
    let mut assigned = WideFrac::integer(0);
    for (purpose, id) in final_ids {
        let lot = transition.next_state().lot(id).ok_or_else(|| {
            HaulError::new(
                165,
                "allocation.custody.lot",
                "attributed lot is absent after replay",
            )
        })?;
        match &purpose {
            AllocationLotPurpose::Stranded { landing } => {
                stranded.insert(landing.clone(), lot.quantity().fraction().clone());
            }
            AllocationLotPurpose::Assigned { .. } => {
                assigned = assigned.add(lot.quantity().fraction(), &mut work)?;
            }
        }
        lots.push(AllocationCustodyLot {
            lot: id,
            purpose,
            quantity: lot.quantity().clone(),
        });
    }
    if assigned
        != fraction(
            allocation.total_allocated(),
            allocation,
            registry,
            &mut work,
        )?
        || stranded.len() != allocation.stranded().len()
    {
        return Err(HaulError::new(
            165,
            "allocation.custody.balance",
            "custody attribution differs from allocation totals",
        ));
    }
    for expected in allocation.stranded() {
        let value = fraction(&expected.quantity, allocation, registry, &mut work)?;
        if stranded.get(&expected.landing) != Some(&value) {
            return Err(HaulError::new(
                165,
                "allocation.custody.stranded",
                "landing custody does not equal its stranded allocation balance",
            ));
        }
    }
    let mut result = AllocationCustodyReport {
        allocation: allocation_digest,
        policy,
        opening,
        transition,
        lots,
        bytes: Vec::new(),
        digest: Digest32::default(),
    };
    let allocation_bytes = allocation.p8_bytes()?;
    let opening_bytes = result.opening.p8_bytes()?;
    let transition_bytes = result.transition.p8_bytes()?;
    let length = allocation_bytes
        .len()
        .checked_add(opening_bytes.len())
        .and_then(|n| n.checked_add(transition_bytes.len()));
    if length.is_none_or(|n| n > MAX_RECORD_BYTES) {
        return Err(HaulError::new(
            242,
            "allocation.custody.record",
            "custody bridge record exceeds its byte bound",
        ));
    }
    result.bytes = canonical::encode(&obj([
        ("version", 1u8.to_value()),
        ("method", Value::str("allocation-custody-v1")),
        ("policy", Value::str("oldest-cut-first")),
        ("certification", Value::str("NotCertified")),
        (
            "label",
            Value::str(
                "scenario assignment; all cut remains on hand; no delivery or dispatch authority",
            ),
        ),
        ("allocation", allocation_digest.to_value()),
        ("allocation_data", canonical::decode(&allocation_bytes)?),
        ("opening", canonical::decode(&opening_bytes)?),
        ("transition", canonical::decode(&transition_bytes)?),
        (
            "lots",
            Value::Array(
                result
                    .lots
                    .iter()
                    .map(|lot| {
                        obj([
                            ("lot", lot.lot.to_value()),
                            ("purpose", purpose(&lot.purpose)),
                            (
                                "quantity",
                                canonical::hex_bytes(&lot.quantity.fraction().to_bytes()),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]))?;
    if result.bytes.len() > MAX_RECORD_BYTES {
        return Err(HaulError::new(
            242,
            "allocation.custody.record",
            "custody bridge record exceeds its byte bound",
        ));
    }
    result.digest = Digest32::derive("FFOREST-ALLOCATION-CUSTODY-1", &result.bytes);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_copy_bytes_refuse_overflow_and_enforce_exact_boundary() {
        assert!(world_copies_fit(MAX_CUSTODY_RECORD_BYTES, 1).is_ok());
        for (bytes, copies) in [
            (MAX_CUSTODY_RECORD_BYTES + 1, 1),
            (MAX_CUSTODY_RECORD_BYTES, 2),
            (usize::MAX, 2),
            (2, usize::MAX),
        ] {
            assert_eq!(world_copies_fit(bytes, copies).unwrap_err().code().0, 242);
        }
    }
}
