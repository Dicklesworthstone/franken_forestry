//! Exact, dated replay of supplied cut-stock custody records (BD-194 slice).
//!
//! Product identities and source facts are admitted by the caller. This is a
//! pure diagnostic, not the complete FMT-LOT-1 schema or evidence of lawful
//! movement, ownership, outlet acceptance, or disposal permission. Quality and
//! value are separate: aging, rejection and scale evidence never erase stock.

mod events;
mod extension;
pub mod harvest;
mod record;

pub(super) use events::replay_custody_with_budget;
pub use events::{check_custody_closing, replay_custody};

use super::{HaulError, HaulEvidence};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical},
    ids::{Digest32, LotId, NodeRef, ScaleTicketRef, WorldKind},
    money::wide::{WideFrac, WorkBudget},
    time::ForestTime,
    units::{EvidenceClass, MeasUnit, MeasurandId, MeasuredQty, QuantityKind, UnitRegistry},
};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_CUSTODY_LOTS: usize = 4096;
pub const MAX_CUSTODY_EVENTS: usize = 8192;
pub const MAX_CUSTODY_CHILDREN: usize = 256;
pub const MAX_CUSTODY_COHORTS: usize = 4096;
pub const MAX_CUSTODY_RECORD_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CustodyStage {
    Landing,
    Yard,
    MillYard,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyLocation {
    pub node: NodeRef,
    pub stage: CustodyStage,
}

/// One complete world and physical coordinate. No moisture, method, unit,
/// source definition, or world commitment is changed implicitly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyContext {
    world: WorldKind,
    coordinate: MeasuredQty,
}
impl CustodyContext {
    pub fn new(
        world: WorldKind,
        unit: MeasUnit,
        measurand: MeasurandId,
        registry: &UnitRegistry,
    ) -> Result<Self, HaulError> {
        WorldKind::from_value(&world.to_value())?;
        let coordinate =
            MeasuredQty::from_fraction(WideFrac::integer(0), unit, measurand, registry)?;
        physical(&coordinate, registry, false)?;
        Ok(Self { world, coordinate })
    }
    pub fn world(&self) -> &WorldKind {
        &self.world
    }
    pub fn unit(&self) -> MeasUnit {
        self.coordinate.unit()
    }
    pub fn measurand(&self) -> &MeasurandId {
        self.coordinate.measurand()
    }
    pub fn coordinate(&self) -> &MeasuredQty {
        &self.coordinate
    }
    fn validate(&self, registry: &UnitRegistry) -> Result<(), HaulError> {
        WorldKind::from_value(&self.world.to_value())?;
        let current = MeasuredQty::from_fraction(
            WideFrac::integer(0),
            self.unit(),
            self.measurand().clone(),
            registry,
        )?;
        if current != self.coordinate {
            return Err(HaulError::new(
                109,
                "custody.coordinate",
                "the complete admitted physical coordinate changed",
            ));
        }
        physical(&self.coordinate, registry, false)
    }
    fn quantity(
        &self,
        value: &MeasuredQty,
        registry: &UnitRegistry,
        positive: bool,
    ) -> Result<(), HaulError> {
        physical(value, registry, positive)?;
        if value.measurand() != self.measurand()
            || value.unit_definition() != self.coordinate.unit_definition()
        {
            return Err(HaulError::new(
                107,
                "custody.quantity",
                "complete physical unit, basis and method must agree",
            ));
        }
        Ok(())
    }
    fn measured(&self, value: WideFrac, registry: &UnitRegistry) -> Result<MeasuredQty, HaulError> {
        Ok(MeasuredQty::from_fraction(
            value,
            self.unit(),
            self.measurand().clone(),
            registry,
        )?)
    }
}

/// An original source cohort. Splits divide its quantity; merges retain its
/// identity and dates. A later move or merge cannot restart its causal clock.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyCohort {
    origin: LotId,
    quantity: MeasuredQty,
    cut_at: ForestTime,
    created_at: ForestTime,
    available_at: ForestTime,
    source: HaulEvidence,
}
impl CustodyCohort {
    pub fn origin(&self) -> LotId {
        self.origin
    }
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn cut_at(&self) -> ForestTime {
        self.cut_at
    }
    pub fn created_at(&self) -> ForestTime {
        self.created_at
    }
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn source(&self) -> &HaulEvidence {
        &self.source
    }
}

/// Opening cut stock, supplied explicitly. Availability belongs to its source
/// record; cut time is the original causal instant, not the snapshot date.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CutLotInput {
    pub id: LotId,
    pub world: WorldKind,
    pub product: Digest32,
    pub quantity: MeasuredQty,
    pub location: CustodyLocation,
    pub cut_at: ForestTime,
    pub created_at: ForestTime,
    pub available_at: ForestTime,
    pub source: HaulEvidence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyLot {
    id: LotId,
    world: WorldKind,
    product: Digest32,
    quantity: MeasuredQty,
    location: CustodyLocation,
    created_at: ForestTime,
    state_valid_from: ForestTime,
    cohorts: Vec<CustodyCohort>,
    tickets: BTreeSet<ScaleTicketRef>,
    evidence: EvidenceClass,
}
impl CustodyLot {
    pub fn new(input: CutLotInput, registry: &UnitRegistry) -> Result<Self, HaulError> {
        WorldKind::from_value(&input.world.to_value())?;
        canonical::to_bytes(&input.location.node)?;
        source(&input.source)?;
        physical(&input.quantity, registry, true)?;
        if input.cut_at > input.created_at || input.created_at > input.available_at {
            return Err(HaulError::new(
                210,
                "custody.lot.time",
                "require cut_at <= created_at <= source available_at",
            ));
        }
        let class = evidence::meet(&EvidenceClass::Derived, &input.source.class);
        let cohort = CustodyCohort {
            origin: input.id,
            quantity: input.quantity.clone(),
            cut_at: input.cut_at,
            created_at: input.created_at,
            available_at: input.available_at,
            source: input.source,
        };
        Ok(Self {
            id: input.id,
            world: input.world,
            product: input.product,
            quantity: input.quantity,
            location: input.location,
            created_at: input.created_at,
            state_valid_from: input.created_at,
            cohorts: vec![cohort],
            tickets: BTreeSet::new(),
            evidence: class,
        })
    }
    pub fn id(&self) -> LotId {
        self.id
    }
    pub fn world(&self) -> &WorldKind {
        &self.world
    }
    pub fn product(&self) -> Digest32 {
        self.product
    }
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn location(&self) -> &CustodyLocation {
        &self.location
    }
    pub fn created_at(&self) -> ForestTime {
        self.created_at
    }
    /// Earliest instant at which this exact current snapshot applies. A move,
    /// ticket, rejection or other later evidence cannot be used retrospectively
    /// merely because the physical lot was created earlier.
    pub fn state_valid_from(&self) -> ForestTime {
        self.state_valid_from
    }
    pub fn cohorts(&self) -> &[CustodyCohort] {
        &self.cohorts
    }
    pub fn tickets(&self) -> &BTreeSet<ScaleTicketRef> {
        &self.tickets
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    /// Carry a containing calculation's assumptions without rewriting the
    /// original cut-source evidence. The caller binds that calculation in its
    /// own record and supplies when this derived snapshot becomes applicable.
    pub(super) fn with_additional_evidence(
        mut self,
        class: &EvidenceClass,
        at: ForestTime,
    ) -> Result<Self, HaulError> {
        canonical::to_bytes(class)?;
        if at < self.state_valid_from {
            return Err(HaulError::new(
                210,
                "custody.lot.state_valid_from",
                "additional evidence cannot regress the current snapshot's valid-from instant",
            ));
        }
        self.evidence = evidence::meet(&self.evidence, class);
        self.state_valid_from = at;
        Ok(self)
    }
}

/// Supplied movement declaration. Endpoints and identity are retained and
/// checked; this does not authenticate a road, legal access, or permission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyRoute {
    pub digest: Digest32,
    pub from: NodeRef,
    pub to: NodeRef,
    pub evidence: HaulEvidence,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CohortShare {
    pub origin: LotId,
    pub quantity: MeasuredQty,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LotShare {
    pub id: LotId,
    pub quantity: MeasuredQty,
    /// Omit only for a parent with one source cohort. A mixed-cohort split
    /// requires explicit attribution; the kernel invents no FIFO assumption.
    pub cohorts: Option<Vec<CohortShare>>,
}
impl LotShare {
    pub fn new(id: LotId, quantity: MeasuredQty) -> Self {
        Self {
            id,
            quantity,
            cohorts: None,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CustodyRejectReason {
    SpecMismatch,
    Defect,
    Stain,
    QuotaFull,
    GateClosed,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CustodyDisposalKind {
    SalvageSale,
    PermittedBurnOrLeave,
    Casualty,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CustodyAction {
    Move {
        lot: LotId,
        to: CustodyLocation,
        route: CustodyRoute,
    },
    Split {
        lot: LotId,
        children: Vec<LotShare>,
    },
    Merge {
        lots: Vec<LotId>,
        out: LotId,
    },
    /// At M1 a scale ticket attaches evidence only. It cannot change quantity.
    Scale {
        lot: LotId,
        ticket: ScaleTicketRef,
    },
    Reject {
        lot: LotId,
        reason: CustodyRejectReason,
    },
    /// Acceptance is supplied evidence, not created by this replay kernel.
    AcceptedDelivery {
        lot: LotId,
        route: CustodyRoute,
        acceptance: HaulEvidence,
    },
    Dispose {
        lot: LotId,
        kind: CustodyDisposalKind,
        route: CustodyRoute,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyEvent {
    pub id: Digest32,
    pub world: WorldKind,
    pub at: ForestTime,
    pub available_at: ForestTime,
    pub evidence: HaulEvidence,
    pub action: CustodyAction,
}
/// List order defines order at equal instants. Timestamps must be
/// nondecreasing; the replay never silently reorders dependent events.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyBatch {
    pub world: WorldKind,
    pub through: ForestTime,
    pub as_of: ForestTime,
    pub events: Vec<CustodyEvent>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CustodyExitKind {
    Delivered,
    Disposed(CustodyDisposalKind),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyExit {
    lot: CustodyLot,
    event: Digest32,
    at: ForestTime,
    kind: CustodyExitKind,
    route: CustodyRoute,
    acceptance: Option<HaulEvidence>,
}
impl CustodyExit {
    pub fn lot(&self) -> &CustodyLot {
        &self.lot
    }
    pub fn event(&self) -> Digest32 {
        self.event
    }
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn kind(&self) -> CustodyExitKind {
        self.kind
    }
    pub fn route(&self) -> &CustodyRoute {
        &self.route
    }
    pub fn acceptance(&self) -> Option<&HaulEvidence> {
        self.acceptance.as_ref()
    }
}

/// Immutable receipt for source-bound harvested outputs. Positive commercial
/// lots enter active custody; retained waste stays a separate measured residue
/// in these bytes and cannot be invoiced as a sale lot by this bridge.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyHarvestReceipt {
    pub(in crate::woodflow) occurrence: Digest32,
    // These immutable markers are already bound by physical_report in bytes.
    // Both harvest admission APIs consult them before admitting another cut.
    pub(in crate::woodflow) forest_boundary: Digest32,
    pub(in crate::woodflow) opening_records: Digest32,
    pub(in crate::woodflow) closing_records: Digest32,
    pub(in crate::woodflow) harvest: Digest32,
    pub(in crate::woodflow) bucking: Digest32,
    // Cached from the immutable ingress bytes for bounded ancestry checks.
    // They do not add fields or change any existing canonical record.
    pub(in crate::woodflow) cut_at: ForestTime,
    pub(in crate::woodflow) lots: BTreeSet<LotId>,
    pub(in crate::woodflow) retained_waste: MeasuredQty,
    pub(in crate::woodflow) bytes: Vec<u8>,
    pub(in crate::woodflow) digest: Digest32,
}
impl CustodyHarvestReceipt {
    pub fn occurrence(&self) -> Digest32 { self.occurrence }
    pub fn harvest(&self) -> Digest32 { self.harvest }
    pub fn bucking(&self) -> Digest32 { self.bucking }
    pub fn cut_at(&self) -> ForestTime { self.cut_at }
    pub fn retained_waste(&self) -> &MeasuredQty { &self.retained_waste }
    pub fn p8_bytes(&self) -> &[u8] { &self.bytes }
    pub fn digest(&self) -> Digest32 { self.digest }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyState {
    context: CustodyContext,
    at: ForestTime,
    as_of: ForestTime,
    origins: BTreeMap<LotId, CustodyLot>,
    active: BTreeMap<LotId, CustodyLot>,
    seen_lots: BTreeSet<LotId>,
    seen_events: BTreeSet<Digest32>,
    history: Vec<CustodyEvent>,
    harvest_receipts: BTreeMap<Digest32, CustodyHarvestReceipt>,
    exits: Vec<CustodyExit>,
    harvest_admissions: BTreeMap<Digest32, harvest::HarvestStockReceipt>,
    evidence: EvidenceClass,
}
impl CustodyState {
    pub fn new(
        context: CustodyContext,
        at: ForestTime,
        as_of: ForestTime,
        lots: &[CustodyLot],
        registry: &UnitRegistry,
        work_limit: u64,
    ) -> Result<Self, HaulError> {
        let mut work = WorkBudget::new(work_limit)?;
        Self::new_with_budget(context, at, as_of, lots, registry, &mut work)
    }
    pub(super) fn new_with_budget(
        context: CustodyContext,
        at: ForestTime,
        as_of: ForestTime,
        lots: &[CustodyLot],
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<Self, HaulError> {
        context.validate(registry)?;
        if lots.len() > MAX_CUSTODY_LOTS {
            return Err(limit("custody.lots"));
        }
        record::opening_preflight(lots)?;
        if at > as_of {
            return Err(HaulError::new(
                108,
                "custody.as_of",
                "physical snapshot time exceeds its as-of",
            ));
        }
        let mut active = BTreeMap::new();
        let mut class = EvidenceClass::Derived;
        for lot in lots {
            if lot.world != context.world {
                return Err(world_error());
            }
            context.quantity(&lot.quantity, registry, true)?;
            // Opening seeds must retain their own source identity. A replayed
            // child cannot be relabeled as a new opening source by this API.
            if lot.cohorts.len() != 1 || lot.cohorts[0].origin != lot.id || !lot.tickets.is_empty()
            {
                return Err(HaulError::new(
                    218,
                    "custody.opening",
                    "opening lots must be original cut-source records",
                ));
            }
            if lot.created_at > at
                || lot.state_valid_from > at
                || lot.cohorts[0].available_at > as_of
            {
                return Err(HaulError::new(
                    108,
                    "custody.opening.time",
                    "opening lot is not physically present and known at this snapshot",
                ));
            }
            class = evidence::meet(&class, &lot.evidence);
            if active.insert(lot.id, lot.clone()).is_some() {
                return Err(HaulError::new(
                    218,
                    "custody.lot.id",
                    "duplicate opening lot identity",
                ));
            }
        }
        let result = Self {
            context,
            at,
            as_of,
            origins: active.clone(),
            seen_lots: active.keys().copied().collect(),
            active,
            seen_events: BTreeSet::new(),
            history: Vec::new(),
            harvest_receipts: BTreeMap::new(),
            exits: Vec::new(),
            harvest_admissions: BTreeMap::new(),
            evidence: class,
        };
        events::check_cohorts(&result, registry, work)?;
        result.p8_bytes()?;
        Ok(result)
    }
    pub(in crate::woodflow) fn harvest_ingress_count(&self) -> usize {
        self.harvest_receipts
            .len()
            .saturating_add(self.harvest_admissions.len())
    }
    /// Both stock adapters spend one shared physical opening. A later cut at
    /// this exact forest boundary must continue the previously admitted tail.
    pub(in crate::woodflow) fn check_harvest_boundary(
        &self,
        forest_boundary: Digest32,
        opening_records: Digest32,
    ) -> Result<(), HaulError> {
        let stock = self.harvest_admissions.values().map(|r| {
            (
                r.forest_boundary(),
                r.opening_records(),
                r.closing_records(),
            )
        });
        let ingress = self
            .harvest_receipts
            .values()
            .map(|r| (r.forest_boundary, r.opening_records, r.closing_records));
        let mut boundary_seen = false;
        let mut follows_residual = false;
        for (boundary, opening, closing) in stock.chain(ingress) {
            if boundary != forest_boundary {
                continue;
            }
            boundary_seen = true;
            if opening == opening_records {
                return Err(HaulError::new(
                    218,
                    "custody.harvest.opening_spent",
                    "this forest opening already entered custody through a harvest adapter",
                ));
            }
            follows_residual |= closing == opening_records;
        }
        // Every earlier closing in the single chain is already a spent
        // opening. An unused matching closing is therefore the current tail.
        if boundary_seen && !follows_residual {
            return Err(HaulError::new(
                218,
                "custody.harvest.residual",
                "a cut at this forest boundary must continue the previously admitted residual records",
            ));
        }
        Ok(())
    }
    /// Ingress is crate-private: only the source-bound harvest adapter supplies
    /// this receipt. Existing history, exits and retired IDs remain intact.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::woodflow) fn receive_harvest_inner(
        &self,
        receipt: CustodyHarvestReceipt,
        at: ForestTime,
        as_of: ForestTime,
        lots: &[CustodyLot],
        class: &EvidenceClass,
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<Self, HaulError> {
        self.context.validate(registry)?;
        source(&HaulEvidence {
            source: fforest_core::ids::EvidenceRef { digest: receipt.harvest },
            class: class.clone(),
        })?;
        self.check_harvest_boundary(receipt.forest_boundary, receipt.opening_records)?;
        if at < self.at || as_of < self.as_of || at > as_of {
            return Err(HaulError::new(
                210, "custody.harvest.time",
                "harvest ingress cannot regress custody time or availability",
            ));
        }
        if self.harvest_receipts.contains_key(&receipt.occurrence) {
            return Err(HaulError::new(
                218, "custody.harvest.occurrence",
                "physical opening already entered this custody history",
            ));
        }
        if self.harvest_ingress_count() >= MAX_CUSTODY_LOTS
            || self.origins.len().checked_add(lots.len()).is_none_or(|n| n > MAX_CUSTODY_LOTS)
            || self.seen_lots.len().checked_add(lots.len()).is_none_or(|n| n > MAX_CUSTODY_LOTS)
        {
            return Err(limit("custody.harvest.roster"));
        }
        self.context.quantity(&receipt.retained_waste, registry, false)?;
        if receipt.bytes.len() > MAX_CUSTODY_RECORD_BYTES
            || Digest32::derive("FFOREST-HARVEST-CUSTODY-INGRESS-1", &receipt.bytes) != receipt.digest
        {
            return Err(HaulError::new(
                218, "custody.harvest.receipt", "harvest ingress bytes and identity disagree",
            ));
        }
        canonical::decode(&receipt.bytes)?;
        record::opening_preflight(lots)?;
        events::check_cohorts(self, registry, work)?;
        let mut next = self.clone();
        next.at = at;
        next.as_of = as_of;
        for lot in lots {
            if lot.world != self.context.world {
                return Err(world_error());
            }
            self.context.quantity(&lot.quantity, registry, true)?;
            if lot.cohorts.len() != 1 || lot.cohorts[0].origin != lot.id
                || !lot.tickets.is_empty() || lot.created_at != at
                || lot.state_valid_from != at || lot.cohorts[0].cut_at != at
                || lot.cohorts[0].available_at > as_of
            {
                return Err(HaulError::new(
                    218, "custody.harvest.lot", "harvest ingress requires original known-at cut lots",
                ));
            }
            if !next.seen_lots.insert(lot.id) {
                return Err(HaulError::new(
                    218, "custody.harvest.lot", "harvest lot identity has already existed",
                ));
            }
            next.origins.insert(lot.id, lot.clone());
            next.active.insert(lot.id, lot.clone());
            next.evidence = evidence::meet(&next.evidence, &lot.evidence);
        }
        next.evidence = evidence::meet(&next.evidence, class);
        next.harvest_receipts.insert(receipt.occurrence, receipt);
        events::check_cohorts(&next, registry, work)?;
        next.p8_bytes()?;
        Ok(next)
    }
    /// Retained source fences survive splits, merges, delivery and disposal.
    /// Independent history roots still require durable ledger deduplication.
    pub fn harvest_receipts(&self) -> &BTreeMap<Digest32, CustodyHarvestReceipt> {
        &self.harvest_receipts
    }
    pub fn context(&self) -> &CustodyContext {
        &self.context
    }
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn as_of(&self) -> ForestTime {
        self.as_of
    }
    pub fn active_lots(&self) -> &BTreeMap<LotId, CustodyLot> {
        &self.active
    }
    pub fn lot(&self, id: LotId) -> Option<&CustodyLot> {
        self.active.get(&id)
    }
    pub fn origin_lots(&self) -> &BTreeMap<LotId, CustodyLot> {
        &self.origins
    }
    pub fn seen_lot_ids(&self) -> &BTreeSet<LotId> {
        &self.seen_lots
    }
    pub fn history(&self) -> &[CustodyEvent] {
        &self.history
    }
    pub fn exits(&self) -> &[CustodyExit] {
        &self.exits
    }
    /// Physical cuts already admitted into this history, including cuts whose
    /// lots have since been split, merged, delivered or disposed.
    pub fn harvest_admissions(&self) -> &BTreeMap<Digest32, harvest::HarvestStockReceipt> {
        &self.harvest_admissions
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyBalance {
    pub product: Digest32,
    pub opening: MeasuredQty,
    pub delivered: MeasuredQty,
    pub disposed: MeasuredQty,
    pub closing: MeasuredQty,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyTransition {
    opening: Digest32,
    input: Digest32,
    input_bytes: Vec<u8>,
    next: CustodyState,
    balances: Vec<CustodyBalance>,
    opening_quantity: MeasuredQty,
    delivered: MeasuredQty,
    disposed: MeasuredQty,
    closing_quantity: MeasuredQty,
    work_used: u64,
}
impl CustodyTransition {
    pub fn opening_digest(&self) -> Digest32 {
        self.opening
    }
    pub fn input_digest(&self) -> Digest32 {
        self.input
    }
    pub fn input_bytes(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn next_state(&self) -> &CustodyState {
        &self.next
    }
    pub fn into_next_state(self) -> CustodyState {
        self.next
    }
    pub fn balances(&self) -> &[CustodyBalance] {
        &self.balances
    }
    pub fn opening_quantity(&self) -> &MeasuredQty {
        &self.opening_quantity
    }
    pub fn delivered(&self) -> &MeasuredQty {
        &self.delivered
    }
    pub fn disposed(&self) -> &MeasuredQty {
        &self.disposed
    }
    pub fn closing_quantity(&self) -> &MeasuredQty {
        &self.closing_quantity
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

fn physical(value: &MeasuredQty, registry: &UnitRegistry, positive: bool) -> Result<(), HaulError> {
    if value.has_binary64_origin() {
        return Err(HaulError::new(
            121,
            "custody.quantity",
            "binary64-origin quantities require explicit recorded quantization",
        ));
    }
    if !matches!(
        value.measurand().kind,
        QuantityKind::Mass | QuantityKind::Volume
    ) || !value
        .unit_definition()
        .si
        .is_some_and(|factor| factor.num() > 0)
    {
        return Err(HaulError::new(
            107,
            "custody.quantity",
            "custody requires a physical mass or volume coordinate with a positive SI definition",
        ));
    }
    if registry.row(value.unit()) != Some(value.unit_definition()) {
        return Err(HaulError::new(
            109,
            "custody.quantity",
            "admitted physical unit definition changed",
        ));
    }
    if value.fraction().is_negative() || positive && value.fraction().is_zero() {
        return Err(HaulError::new(
            110,
            "custody.quantity",
            "lot quantities and shares must be positive",
        ));
    }
    Ok(())
}
fn source(value: &HaulEvidence) -> Result<(), HaulError> {
    canonical::to_bytes(&value.class)?;
    Ok(())
}
fn limit(field: &str) -> HaulError {
    HaulError::new(242, field, "custody resource bound exceeded")
}
fn world_error() -> HaulError {
    HaulError::new(
        114,
        "custody.world",
        "complete world identities and commitments must match",
    )
}
fn conservation(field: &str) -> HaulError {
    HaulError::new(165, field, "exact custody quantities do not conserve")
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::{
        ids::{EvidenceRef, MethodEditionId, TenantId},
        money::wide::DEFAULT_WORK_LIMIT,
        units::BasisTag,
    };
    #[test]
    fn additional_evidence_keeps_original_source_and_dated_snapshot() {
        let registry = UnitRegistry::embedded().unwrap();
        let world = WorldKind::Shadow {
            tenant: TenantId::new("custody-evidence-test").unwrap(),
        };
        let method = MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("custody.evidence.v1").unwrap(),
            [BasisTag::Green].into_iter().collect(),
        )
        .unwrap();
        let at = |days| ForestTime::EPOCH.checked_add_days(days).unwrap();
        let quantity = MeasuredQty::from_fraction(
            WideFrac::integer(100),
            MeasUnit(3),
            method.clone(),
            &registry,
        )
        .unwrap();
        let original = CustodyLot::new(
            CutLotInput {
                id: LotId(Digest32([1; 32])),
                world: world.clone(),
                product: Digest32([2; 32]),
                quantity,
                location: CustodyLocation {
                    node: NodeRef::new("landing").unwrap(),
                    stage: CustodyStage::Landing,
                },
                cut_at: at(0),
                created_at: at(1),
                available_at: at(1),
                source: HaulEvidence {
                    source: EvidenceRef {
                        digest: Digest32([3; 32]),
                    },
                    class: EvidenceClass::Derived,
                },
            },
            &registry,
        )
        .unwrap();
        let enriched = original
            .clone()
            .with_additional_evidence(&EvidenceClass::Assumed, at(10))
            .unwrap();
        assert_eq!(enriched.evidence(), &EvidenceClass::Assumed);
        assert_eq!(enriched.cohorts(), original.cohorts());
        assert_eq!(enriched.created_at(), original.created_at());
        assert_eq!(enriched.state_valid_from(), at(10));
        assert_ne!(enriched.digest().unwrap(), original.digest().unwrap());
        assert_eq!(
            enriched
                .clone()
                .with_additional_evidence(&EvidenceClass::Measured, at(11))
                .unwrap()
                .evidence(),
            &EvidenceClass::Assumed
        );
        assert_eq!(
            enriched
                .clone()
                .with_additional_evidence(&EvidenceClass::Assumed, at(9))
                .unwrap_err()
                .code()
                .0,
            210
        );
        let context = CustodyContext::new(world, MeasUnit(3), method, &registry).unwrap();
        assert_eq!(
            CustodyState::new(
                context,
                at(9),
                at(20),
                &[enriched],
                &registry,
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
            .code()
            .0,
            108
        );
    }
}
