//! Reachable-buyer concentration and fixed-price closure scenarios (§19.3).
//!
//! The roster, historical receipt observations, event history and fringe are
//! supplied, not a decoded or admitted AnalogMillUniverse. Receipt shares are
//! never capacity, utilization, spare headroom or market-power estimates. A
//! supplied empty fringe must be explicit; missing data never become zero.

mod record;

use super::{MarketError, products};
use crate::woodflow::{EconomicReach, HaulEconomics, MonthlyHaul, RouteAssessment};
use fforest_claim::claim::evidence;
use fforest_landbase::RouteGapReason;
use fforest_core::{
    canonical::{self, Value},
    ids::{Digest32, EvidenceRef, MarketNodeId, UnitId},
    money::wide::{WideFrac, WideInt, WorkBudget},
    refusal,
    time::{ForestTime, TimeInterval},
    units::{EvidenceClass, MeasUnit, MeasurandId, MeasuredQty, Ratio, UnitRegistry},
};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

pub const MAX_BASKET_OUTLETS: usize = 256;
pub const MAX_BASKET_EVENTS: usize = 1024;
pub const MAX_BASKET_INPUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_ROW_BYTES: usize = 256 * 1024;

/// Input provenance declarations. Their authenticity is outside this kernel.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasketEvidence {
    pub source: EvidenceRef,
    pub class: EvidenceClass,
}

/// A residue is an intended role in this supplied scenario, not something
/// inferred from a product name (biomass, for example, need not be a residue).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BasketProductRole {
    Primary,
    Residue,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasketScope {
    pub unit: UnitId,
    pub product: Digest32,
    pub role: BasketProductRole,
    /// Evaluate operations at this instant using declarations available at
    /// as_of. The instant's UTC month selects the route assessment.
    pub at: ForestTime,
    pub as_of: ForestTime,
    /// Every receipt and fringe mass describes this same historical window.
    pub receipt_period: TimeInterval,
    pub quantity_unit: MeasUnit,
    pub measurand: MeasurandId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiptObservation {
    pub product: Digest32,
    pub quantity: MeasuredQty,
    pub period: TimeInterval,
    pub available_at: ForestTime,
    pub evidence: BasketEvidence,
}

/// One unique node. Several nodes can name one physical facility; their
/// receipts are summed before squaring shares. The caller must not repeat one
/// receipt as different nodes merely because the facility has several gates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasketOutlet {
    pub node: MarketNodeId,
    pub facility_group: Digest32,
    pub available_at: ForestTime,
    pub opened_at: ForestTime,
    pub receipts: Option<ReceiptObservation>,
    pub evidence: BasketEvidence,
}

/// A supplied pool of omitted, reachable facilities for this unit/product.
/// Its quantity counts all omitted receipt mass for the historical window,
/// and cap_per_facility bounds each entire physical fringe facility, not each
/// alias. Fringe facilities must be disjoint from retained facility groups.
/// The caller declares the pool applicable at the request's operational time;
/// this kernel cannot independently establish routes for anonymous facilities.
/// If affiliation, reachability or omitted mass is unknown, supply None.
/// An explicit zero quantity declares that no reachable mass was omitted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FringeReceipts {
    pub unit: UnitId,
    pub product: Digest32,
    pub quantity: MeasuredQty,
    pub cap_per_facility: MeasuredQty,
    pub period: TimeInterval,
    pub available_at: ForestTime,
    pub evidence: BasketEvidence,
}

/// Connect immutable haul calculations to an explicit known-at declaration.
/// Both records are required, so a route cannot be attached to another product,
/// node or monetary calculation by copying only its digest.
#[derive(Clone, Debug)]
pub struct BasketRoute<'a> {
    pub economics: &'a HaulEconomics,
    pub assessment: &'a RouteAssessment,
    pub available_at: ForestTime,
    pub evidence: BasketEvidence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BasketEffect {
    Close,
    Open,
    ResidueLoss,
    /// A partial restriction does not rescale historical receipts. Zero
    /// availability removes the outlet during this half-open span.
    /// Overlapping restrictions take their minimum, never multiply silently.
    Curtail {
        end_exclusive: ForestTime,
        factor: Ratio,
    },
}

/// The named node identifies a physical facility: operations apply to every
/// known alias in its facility_group. Revisions retain distinct identities.
/// A known revision replaces its
/// predecessor before effective-time evaluation, even if it corrects the
/// event's effective date. Unknown revisions cannot suppress a known event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasketEvent {
    pub id: Digest32,
    pub node: MarketNodeId,
    pub available_at: ForestTime,
    pub effective_at: ForestTime,
    pub supersedes: Option<Digest32>,
    pub effect: BasketEffect,
    pub evidence: BasketEvidence,
}

pub struct BasketRequest<'a> {
    pub scope: &'a BasketScope,
    pub source: &'a BasketEvidence,
    pub outlets: &'a [BasketOutlet],
    pub routes: &'a [BasketRoute<'a>],
    pub events: &'a [BasketEvent],
    pub fringe: Option<&'a FringeReceipts>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BasketReachability {
    Reachable,
    NotYetOpen,
    Closed,
    ResidueOutletLost,
    FullyCurtailed,
    RouteUnknown,
    RouteOutsideRoster,
    RouteUnattached,
    RouteMixedBasis,
    RouteGap,
    UneconomicRoute,
    ShockClosed,
    ShockResidueLost,
}

/// Operational state and original historical mass. Neither a partial
/// curtailment nor a changed route price rewrites a receipt observation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasketOutletState {
    node: MarketNodeId,
    facility_group: Digest32,
    reachability: BasketReachability,
    operating_factor: Ratio,
    receipts: Option<MeasuredQty>,
    applied_events: Vec<Digest32>,
    evidence: EvidenceClass,
}

impl BasketOutletState {
    pub fn node(&self) -> &MarketNodeId {
        &self.node
    }
    pub fn facility_group(&self) -> Digest32 {
        self.facility_group
    }
    pub fn reachability(&self) -> BasketReachability {
        self.reachability
    }
    pub fn operating_factor(&self) -> Ratio {
        self.operating_factor
    }
    pub fn receipts(&self) -> Option<&MeasuredQty> {
        self.receipts.as_ref()
    }
    pub fn applied_events(&self) -> &[Digest32] {
        &self.applied_events
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

/// Exact HHI fractions on the usual 0..=10,000 scale. The lower bound includes
/// fringe mass in the denominator while its squared shares tend to zero.
/// The upper bound packs that mass into capped physical facilities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HhiBounds {
    truncated_retained: Option<WideFrac>,
    lower: WideFrac,
    upper: WideFrac,
    retained_mass: MeasuredQty,
    fringe_mass: MeasuredQty,
    facilities: usize,
}

impl HhiBounds {
    pub fn truncated_retained(&self) -> Option<&WideFrac> {
        self.truncated_retained.as_ref()
    }
    pub fn lower(&self) -> &WideFrac {
        &self.lower
    }
    pub fn upper(&self) -> &WideFrac {
        &self.upper
    }
    pub fn retained_mass(&self) -> &MeasuredQty {
        &self.retained_mass
    }
    pub fn fringe_mass(&self) -> &MeasuredQty {
        &self.fringe_mass
    }
    pub fn retained_facilities(&self) -> usize {
        self.facilities
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum ReceiptConcentration {
    Bounded(HhiBounds),
    /// Potential positive or unknown receipt mass has unresolved reachability.
    /// Excluding those buyers could otherwise manufacture a monopoly.
    UnknownReachability { nodes: Vec<MarketNodeId> },
    /// At least one reachable node has no available receipt observation.
    MissingReceipts { nodes: Vec<MarketNodeId> },
    /// Retained-only concentration is visible but is not a market estimate.
    UnknownFringe {
        truncated_retained: Option<WideFrac>,
    },
    /// All known reachable and explicitly supplied fringe mass is zero.
    NoPositiveMass,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasketSnapshot {
    outlets: Vec<BasketOutletState>,
    concentration: ReceiptConcentration,
    evidence: EvidenceClass,
}

impl BasketSnapshot {
    pub fn outlets(&self) -> &[BasketOutletState] {
        &self.outlets
    }
    pub fn reachable(&self) -> impl Iterator<Item = &MarketNodeId> {
        self.outlets
            .iter()
            .filter(|r| r.reachability == BasketReachability::Reachable)
            .map(|r| &r.node)
    }
    pub fn concentration(&self) -> &ReceiptConcentration {
        &self.concentration
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasketReport {
    scope: BasketScope,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    snapshot: BasketSnapshot,
    fringe: Option<FringeReceipts>,
    work_used: u64,
}

impl BasketReport {
    pub fn scope(&self) -> &BasketScope {
        &self.scope
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn snapshot(&self) -> &BasketSnapshot {
        &self.snapshot
    }
    /// This slice describes historical receipt shares, never capacity shares.
    pub fn share_basis(&self) -> &'static str {
        "receipts"
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
    pub fn p8_bytes(&self) -> Result<Vec<u8>, MarketError> {
        record::report(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LayerOneShock {
    MillClosure(MarketNodeId),
    ResidueLoss(MarketNodeId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LayerOneStressReport {
    baseline: Digest32,
    shock: LayerOneShock,
    before: BasketSnapshot,
    after: BasketSnapshot,
    bytes: Vec<u8>,
    work_used: u64,
}

impl LayerOneStressReport {
    pub fn baseline(&self) -> Digest32 {
        self.baseline
    }
    pub fn shock(&self) -> &LayerOneShock {
        &self.shock
    }
    pub fn before(&self) -> &BasketSnapshot {
        &self.before
    }
    pub fn after(&self) -> &BasketSnapshot {
        &self.after
    }
    pub fn pricing_layer(&self) -> u8 {
        1
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

fn err(code: u16, field: &str, detail: &str) -> MarketError {
    MarketError::at(refusal::code(code), field, detail)
}

fn product_error(error: products::ProductError) -> MarketError {
    MarketError::at(error.code(), error.field(), error.detail())
}

fn canonical_error(error: canonical::Error) -> MarketError {
    MarketError::at(refusal::code(218), "basket.canonical", error.to_string())
}

fn quantity_value(q: &MeasuredQty, registry: &UnitRegistry) -> Result<Value, MarketError> {
    products::quantity_record(q, registry).map_err(product_error)
}

fn coordinate(scope: &BasketScope, registry: &UnitRegistry) -> Result<MeasuredQty, MarketError> {
    let q = MeasuredQty::from_fraction(
        WideFrac::integer(0),
        scope.quantity_unit,
        scope.measurand.clone(),
        registry,
    )?;
    quantity_value(&q, registry)?;
    Ok(q)
}

fn admit_quantity(
    q: &MeasuredQty,
    zero: &MeasuredQty,
    registry: &UnitRegistry,
) -> Result<(), MarketError> {
    products::same_coordinate(q, zero, registry).map_err(product_error)
}

fn measured(
    value: WideFrac,
    scope: &BasketScope,
    registry: &UnitRegistry,
) -> Result<MeasuredQty, MarketError> {
    Ok(MeasuredQty::from_fraction(
        value,
        scope.quantity_unit,
        scope.measurand.clone(),
        registry,
    )?)
}

fn period(
    period: TimeInterval,
    available: ForestTime,
    scope: &BasketScope,
) -> Result<(), MarketError> {
    if period != scope.receipt_period {
        return Err(err(
            102,
            "basket.receipt_period",
            "receipt masses must describe the same historical window",
        ));
    }
    if available < period.end() {
        return Err(err(
            108,
            "basket.receipt_available_at",
            "a completed-window receipt cannot be available before its window ends",
        ));
    }
    Ok(())
}

fn admit_events<'a>(
    events: &'a [BasketEvent],
    nodes: &BTreeMap<MarketNodeId, &BasketOutlet>,
) -> Result<BTreeMap<Digest32, &'a BasketEvent>, MarketError> {
    let mut by_id = BTreeMap::new();
    for event in events {
        if !nodes.contains_key(&event.node) || by_id.insert(event.id, event).is_some() {
            return Err(err(
                218,
                "basket.events",
                "event nodes must resolve and event identities must be unique",
            ));
        }
        if event.effective_at < nodes[&event.node].opened_at {
            return Err(err(
                110,
                "basket.events.effective_at",
                "operations cannot precede the facility's declared initial opening",
            ));
        }
        if let BasketEffect::Curtail { end_exclusive, factor } = event.effect
            && (end_exclusive <= event.effective_at || factor < Ratio::ZERO || factor > Ratio::ONE)
        {
            return Err(err(
                110,
                "basket.curtailment",
                "curtailment needs a nonempty span and a factor in [0,1]",
            ));
        }
    }
    let mut successors = BTreeSet::new();
    for event in events {
        if let Some(parent) = event.supersedes {
            let previous = by_id.get(&parent).ok_or_else(|| {
                err(218, "basket.supersedes", "superseded event is absent")
            })?;
            if previous.node != event.node
                || previous.available_at > event.available_at
                || !successors.insert(parent)
            {
                return Err(err(
                    218,
                    "basket.supersedes",
                    "revisions must form an unambiguous, availability-ordered chain for one node",
                ));
            }
        }
        let mut seen = BTreeSet::new();
        let mut current = Some(event.id);
        while let Some(id) = current {
            if !seen.insert(id) {
                return Err(err(218, "basket.supersedes", "revision chain is cyclic"));
            }
            current = by_id.get(&id).and_then(|e| e.supersedes);
        }
    }
    Ok(by_id)
}

fn operational_state(
    outlet: &BasketOutlet,
    events: &[&BasketEvent],
    scope: &BasketScope,
) -> Result<(BasketReachability, Ratio, Vec<Digest32>, EvidenceClass), MarketError> {
    let mut state = if outlet.opened_at <= scope.at {
        BasketReachability::Reachable
    } else {
        BasketReachability::NotYetOpen
    };
    let mut residue_lost = false;
    let mut factor = Ratio::ONE;
    let mut applied = Vec::new();
    let mut class = outlet.evidence.class.clone();
    let mut operation_at = None;
    for event in events {
        if event.effective_at > scope.at {
            continue;
        }
        match event.effect {
            BasketEffect::Close | BasketEffect::Open => {
                // Corroborating same-time reports are retained. Contradictory
                // open/close reports require an explicit revision chain.
                let opens = matches!(event.effect, BasketEffect::Open);
                if operation_at.is_some_and(|(at, previous_open)| {
                    at == event.effective_at && previous_open != opens
                }) {
                    return Err(err(
                        218,
                        "basket.events.effective_at",
                        "contradictory same-time operation changes need a revision chain",
                    ));
                }
                operation_at = Some((event.effective_at, opens));
                state = if opens {
                    BasketReachability::Reachable
                } else {
                    BasketReachability::Closed
                };
            }
            BasketEffect::ResidueLoss if scope.role == BasketProductRole::Residue => {
                residue_lost = true;
            }
            BasketEffect::Curtail { end_exclusive, factor: f } if scope.at < end_exclusive => {
                factor = factor.min(f);
            }
            _ => continue,
        }
        applied.push(event.id);
        class = evidence::meet(&class, &event.evidence.class);
    }
    if state == BasketReachability::Reachable && residue_lost {
        state = BasketReachability::ResidueOutletLost;
    } else if state == BasketReachability::Reachable && factor == Ratio::ZERO {
        state = BasketReachability::FullyCurtailed;
    }
    if matches!(
        state,
        BasketReachability::NotYetOpen
            | BasketReachability::Closed
            | BasketReachability::ResidueOutletLost
    ) {
        factor = Ratio::ZERO;
    }
    applied.sort();
    Ok((state, factor, applied, class))
}

fn route_state(
    route: Option<&&BasketRoute<'_>>,
    scope: &BasketScope,
) -> (BasketReachability, Option<EvidenceClass>) {
    let Some(route) = route.filter(|r| r.available_at <= scope.as_of) else {
        return (BasketReachability::RouteUnknown, None);
    };
    let month = scope.at.to_civil().0.month();
    let base = evidence::meet(route.economics.evidence(), &route.evidence.class);
    match route.assessment.months().iter().find(|m| m.month() == month) {
        Some(MonthlyHaul::Priced { cost, .. }) => {
            let status = if cost.reach() == EconomicReach::WithinRadius
                && !cost.remaining_margin().fraction().is_negative()
            {
                BasketReachability::Reachable
            } else {
                BasketReachability::UneconomicRoute
            };
            (status, Some(evidence::meet(&base, cost.evidence())))
        }
        Some(MonthlyHaul::Gap { gap, .. }) => {
            let status = match gap.reason {
                RouteGapReason::Unattached => BasketReachability::RouteUnattached,
                RouteGapReason::MixedBasis => BasketReachability::RouteMixedBasis,
                RouteGapReason::Closed | RouteGapReason::NoPath => BasketReachability::RouteGap,
            };
            (status, Some(base))
        }
        Some(MonthlyHaul::OutsideRoster { .. }) => {
            (BasketReachability::RouteOutsideRoster, Some(base))
        }
        None => (BasketReachability::RouteUnknown, Some(base)),
    }
}

fn concentration(
    states: &[BasketOutletState],
    fringe: Option<&FringeReceipts>,
    scope: &BasketScope,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<ReceiptConcentration, MarketError> {
    let zero = coordinate(scope, registry)?;
    let mut missing = Vec::new();
    let mut unknown_routes = Vec::new();
    let mut groups: BTreeMap<Digest32, WideFrac> = BTreeMap::new();
    for row in states {
        // A later scenario can supply a changed registry: recheck every
        // stored admission, including currently unreachable rows.
        if let Some(q) = &row.receipts {
            admit_quantity(q, &zero, registry)?;
        }
        if matches!(
            row.reachability,
            BasketReachability::RouteUnknown
                | BasketReachability::RouteOutsideRoster
                | BasketReachability::RouteUnattached
                | BasketReachability::RouteMixedBasis
        ) && row.receipts.as_ref().is_none_or(|q| !q.fraction().is_zero()) {
            unknown_routes.push(row.node.clone());
        }
        if row.reachability != BasketReachability::Reachable {
            continue;
        }
        if let Some(q) = &row.receipts {
            let group = groups.entry(row.facility_group)
                .or_insert_with(|| WideFrac::integer(0));
            *group = group.add(q.fraction(), work)?;
        } else {
            missing.push(row.node.clone());
        }
    }
    if let Some(fringe) = fringe {
        admit_quantity(&fringe.quantity, &zero, registry)?;
        admit_quantity(&fringe.cap_per_facility, &zero, registry)?;
    }
    if !unknown_routes.is_empty() {
        return Ok(ReceiptConcentration::UnknownReachability { nodes: unknown_routes });
    }
    if !missing.is_empty() {
        return Ok(ReceiptConcentration::MissingReceipts { nodes: missing });
    }
    let mut total = WideFrac::integer(0);
    let mut squares = WideFrac::integer(0);
    let mut facilities = 0;
    for mass in groups.values() {
        total = total.add(mass, work)?;
        squares = squares.add(&mass.mul(mass, work)?, work)?;
        if !mass.is_zero() {
            facilities += 1;
        }
    }
    let hhi = |squares: &WideFrac, mass: &WideFrac, work: &mut WorkBudget|
        -> Result<WideFrac, MarketError> {
        Ok(squares.mul(&WideFrac::integer(10_000), work)?
            .div(&mass.mul(mass, work)?, work)?)
    };
    let truncated = if total.is_zero() {
        None
    } else {
        Some(hhi(&squares, &total, work)?)
    };
    let Some(fringe) = fringe else {
        return Ok(ReceiptConcentration::UnknownFringe {
            truncated_retained: truncated,
        });
    };
    let fringe_mass = fringe.quantity.fraction();
    let all_mass = total.add(fringe_mass, work)?;
    if all_mass.is_zero() {
        return Ok(ReceiptConcentration::NoPositiveMass);
    }
    let lower = hhi(&squares, &all_mass, work)?;
    let mut upper_squares = squares;
    if !fringe_mass.is_zero() {
        let cap = fringe.cap_per_facility.fraction();
        let count = fringe_mass.div(cap, work)?;
        let full = count.numerator().div_rem(count.denominator(), work)?.0;
        let full = WideFrac::new(full, WideInt::from_u128(1), work)?;
        let remaining = fringe_mass.sub(&full.mul(cap, work)?, work)?;
        upper_squares = upper_squares
            .add(&full.mul(&cap.mul(cap, work)?, work)?, work)?
            .add(&remaining.mul(&remaining, work)?, work)?;
    }
    let upper = hhi(&upper_squares, &all_mass, work)?;
    if lower.cmp(&upper, work)? == Ordering::Greater
        || upper.cmp(&WideFrac::integer(10_000), work)? == Ordering::Greater
    {
        return Err(err(
            101,
            "basket.hhi",
            "concentration bounds violated their exact invariant",
        ));
    }
    Ok(ReceiptConcentration::Bounded(HhiBounds {
        truncated_retained: truncated,
        lower,
        upper,
        retained_mass: measured(total, scope, registry)?,
        fringe_mass: fringe.quantity.clone(),
        facilities,
    }))
}

/// Analyze one unit/product at an explicit instant. Every supplied row is
/// structurally admitted before filtering; unavailable events/observations
/// cannot alter operational state or shares. Audit bytes retain all supplied
/// inputs and are not an agent-safe projection of sealed data.
pub fn analyze_basket(
    request: &BasketRequest<'_>,
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<BasketReport, MarketError> {
    if request.outlets.len() > MAX_BASKET_OUTLETS
        || request.routes.len() > MAX_BASKET_OUTLETS
        || request.events.len() > MAX_BASKET_EVENTS
    {
        return Err(err(
            242,
            "basket.inputs",
            "basket exceeds 256 outlets/routes or 1024 events",
        ));
    }
    let mut work = WorkBudget::new(work_limit)?;
    let scope = request.scope;
    let zero = coordinate(scope, registry)?;
    if scope.receipt_period.end() > scope.as_of || scope.receipt_period.end() > scope.at {
        return Err(err(
            108,
            "basket.receipt_period",
            "historical receipts must end by both as_of and the operational instant",
        ));
    }
    let mut nodes = BTreeMap::new();
    let mut facility_openings = BTreeMap::new();
    for outlet in request.outlets {
        if nodes.insert(outlet.node.clone(), outlet).is_some() {
            return Err(err(218, "basket.outlets", "outlet identities must be unique"));
        }
        if facility_openings.insert(outlet.facility_group, outlet.opened_at)
            .is_some_and(|previous| previous != outlet.opened_at)
        {
            return Err(err(
                218,
                "basket.outlets.opened_at",
                "aliases of one physical facility must share its initial opening date",
            ));
        }
        if let Some(receipt) = &outlet.receipts {
            if receipt.product != scope.product {
                return Err(err(102, "basket.receipts.product", "receipt product differs"));
            }
            admit_quantity(&receipt.quantity, &zero, registry)?;
            period(receipt.period, receipt.available_at, scope)?;
        }
    }
    if let Some(fringe) = request.fringe {
        if fringe.unit != scope.unit || fringe.product != scope.product {
            return Err(err(
                102,
                "basket.fringe.scope",
                "fringe mass must bind this unit and product",
            ));
        }
        admit_quantity(&fringe.quantity, &zero, registry)?;
        admit_quantity(&fringe.cap_per_facility, &zero, registry)?;
        period(fringe.period, fringe.available_at, scope)?;
        if !fringe.quantity.fraction().is_zero() && fringe.cap_per_facility.fraction().is_zero() {
            return Err(err(
                110,
                "basket.fringe.cap",
                "positive fringe mass requires a positive per-facility cap",
            ));
        }
    }
    let mut routes = BTreeMap::new();
    let mut route_network = None;
    for route in request.routes {
        let a = route.assessment;
        let h = route.economics;
        if a.unit() != scope.unit
            || a.product() != scope.product
            || h.scope().product != scope.product
            || a.node() != &h.scope().node
            || a.economics() != h.inputs()
            || !nodes.contains_key(a.node())
        {
            return Err(err(
                102,
                "basket.routes",
                "route and economics must bind this unit/product and one supplied outlet",
            ));
        }
        if routes.insert(a.node().clone(), route).is_some() {
            return Err(err(218, "basket.routes", "supply one route assessment per outlet"));
        }
        if route_network.replace((a.network(), a.route_inputs()))
            .is_some_and(|previous| previous != (a.network(), a.route_inputs()))
        {
            return Err(err(
                102,
                "basket.routes.network",
                "all route assessments must use one network compilation",
            ));
        }
        let per = h.scope().per.quantity().value();
        let q = MeasuredQty::from_exact(
            per, h.scope().per.measurand().clone(), registry, &mut work,
        )?;
        if q.unit_definition() != h.scope().per.quantity().unit_definition() {
            return Err(err(109, "basket.routes.quantity", "route quantity definition changed"));
        }
        admit_quantity(&q, &zero, registry)?;
    }
    let by_id = admit_events(request.events, &nodes)?;
    let known: BTreeMap<_, _> = by_id.into_iter()
        .filter(|(_, event)| {
            event.available_at <= scope.as_of
                && nodes[&event.node].available_at <= scope.as_of
        })
        .collect();
    let superseded: BTreeSet<_> = known.values()
        .filter_map(|event| event.supersedes)
        .collect();
    let mut active: BTreeMap<Digest32, Vec<&BasketEvent>> = BTreeMap::new();
    for (id, event) in known {
        if !superseded.contains(&id) {
            let group = nodes[&event.node].facility_group;
            active.entry(group).or_default().push(event);
        }
    }
    for events in active.values_mut() {
        events.sort_by_key(|event| (event.effective_at, event.id));
    }
    // Recording validates every evidence declaration, including excluded
    // rows, before any result is released.
    let input_bytes = record::inputs(request, &zero, registry)?;
    let inputs = Digest32::derive("FFOREST-SUPPLIED-BASKET-1/inputs", &input_bytes);
    let mut states = Vec::new();
    let mut class = request.source.class.clone();
    for (node, outlet) in nodes {
        if outlet.available_at > scope.as_of {
            continue;
        }
        let events = active.get(&outlet.facility_group).map_or(&[][..], Vec::as_slice);
        let (mut reachability, operating_factor, applied_events, mut outlet_class) =
            operational_state(outlet, events, scope)?;
        let (route_status, route_class) = route_state(routes.get(&node), scope);
        if reachability == BasketReachability::Reachable {
            reachability = route_status;
        }
        if let Some(route_class) = route_class {
            outlet_class = evidence::meet(&outlet_class, &route_class);
        }
        let receipts = outlet.receipts.as_ref()
            .filter(|receipt| receipt.available_at <= scope.as_of)
            .map(|receipt| {
                outlet_class = evidence::meet(&outlet_class, &receipt.evidence.class);
                receipt.quantity.clone()
            });
        class = evidence::meet(&class, &outlet_class);
        states.push(BasketOutletState {
            node,
            facility_group: outlet.facility_group,
            reachability,
            operating_factor,
            receipts,
            applied_events,
            evidence: outlet_class,
        });
    }
    let fringe = request.fringe
        .filter(|fringe| fringe.available_at <= scope.as_of)
        .cloned();
    if let Some(fringe) = &fringe {
        class = evidence::meet(&class, &fringe.evidence.class);
    }
    let concentration = concentration(&states, fringe.as_ref(), scope, registry, &mut work)?;
    Ok(BasketReport {
        scope: scope.clone(),
        inputs,
        input_bytes,
        snapshot: BasketSnapshot { outlets: states, concentration, evidence: class },
        fringe,
        work_used: work.used(),
    })
}

/// Remove the target node's whole physical facility, including all known
/// aliases, while retaining prices, routes and original receipt observations.
/// This is a counterfactual Layer-1 topology scenario;
/// no response family runs and no current or future price is predicted.
pub fn stress_layer_one(
    baseline: &BasketReport,
    shock: LayerOneShock,
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<LayerOneStressReport, MarketError> {
    let mut work = WorkBudget::new(work_limit)?;
    let node = match &shock {
        LayerOneShock::MillClosure(node) | LayerOneShock::ResidueLoss(node) => node,
    };
    let mut after = baseline.snapshot.clone();
    let group = after.outlets.iter().find(|outlet| &outlet.node == node)
        .map(|outlet| outlet.facility_group)
        .ok_or_else(|| {
            err(218, "basket.shock.node", "shock target is absent from the known-at roster")
        })?;
    let applies = matches!(shock, LayerOneShock::MillClosure(_))
        || baseline.scope.role == BasketProductRole::Residue;
    if applies {
        for target in after.outlets.iter_mut().filter(|outlet| outlet.facility_group == group) {
            target.reachability = match &shock {
                LayerOneShock::MillClosure(_) => BasketReachability::ShockClosed,
                LayerOneShock::ResidueLoss(_) => BasketReachability::ShockResidueLost,
            };
            target.operating_factor = Ratio::ZERO;
            target.evidence = evidence::meet(&target.evidence, &EvidenceClass::Assumed);
        }
    }
    after.evidence = evidence::meet(&after.evidence, &EvidenceClass::Assumed);
    after.concentration = concentration(
        &after.outlets,
        baseline.fringe.as_ref(),
        &baseline.scope,
        registry,
        &mut work,
    )?;
    let bytes = record::stress(baseline, &shock, &after, registry)?;
    Ok(LayerOneStressReport {
        baseline: baseline.inputs,
        shock,
        before: baseline.snapshot.clone(),
        after,
        bytes,
        work_used: work.used(),
    })
}
