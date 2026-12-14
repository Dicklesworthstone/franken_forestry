//! Conserved allocation of supplied cut stock to fixed-price route scenarios.
//!
//! One explicit product and one checked UTC day window within one month are
//! supported. This is neither custody nor dispatch: supplied capacities are
//! scenario bounds, and standing deferred wood never becomes stranded cut wood.

#[path = "allocation_record.rs"]
mod record;

use super::*;
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical},
    ids::NodeRef,
    money::{RoundingRule, wide::WideInt},
    time::{CivilDate, ForestTime},
    units::{ExactQty, UnitRegistry},
};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

pub const MAX_ALLOCATION_STOCKS: usize = 256;
pub const MAX_ALLOCATION_OUTLETS: usize = 64;
pub const MAX_ALLOCATION_ROUTES: usize = 1024;
pub const MAX_OUTLET_ADJUSTMENTS: usize = 128;
const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;

/// Half-open UTC/Gregorian day window, wholly within a single calendar month.
/// A 30-day June window ends July 1. No timezone or date is inferred from a
/// route season mask; the caller supplies the checked civil-day boundaries.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AllocationPeriod {
    start: CivilDate,
    end: CivilDate,
    days: u8,
}
impl AllocationPeriod {
    pub fn new(start: CivilDate, end_exclusive: CivilDate) -> Result<Self, HaulError> {
        let days = end_exclusive.days_from_epoch() - start.days_from_epoch();
        if !(1..=31).contains(&days) {
            return Err(HaulError::new(
                110,
                "allocation.period",
                "supply 1..=31 complete civil days",
            ));
        }
        let last = end_exclusive
            .checked_add_days(-1)
            .ok_or_else(|| HaulError::new(110, "allocation.period", "invalid last day"))?;
        if start.month() != last.month() || start.year() != last.year() {
            return Err(HaulError::new(
                210,
                "allocation.period",
                "this allocator requires one calendar month",
            ));
        }
        if ForestTime::from_civil(start, 0).is_none()
            || ForestTime::from_civil(end_exclusive, 0).is_none()
        {
            return Err(HaulError::new(
                110,
                "allocation.period",
                "day boundary is outside ForestTime",
            ));
        }
        Ok(Self {
            start,
            end: end_exclusive,
            days: days as u8,
        })
    }
    pub fn start(&self) -> CivilDate {
        self.start
    }
    pub fn end_exclusive(&self) -> CivilDate {
        self.end
    }
    pub fn days(&self) -> u8 {
        self.days
    }
    pub fn month(&self) -> u8 {
        self.start.month()
    }
    fn start_time(&self) -> ForestTime {
        ForestTime::from_civil(self.start, 0).expect("checked period")
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllocationScope {
    pub product: Digest32,
    pub period: AllocationPeriod,
    pub as_of: ForestTime,
    pub per: HaulDenominator,
    /// Headroom is rounded once; supplied stock must already fit this scale.
    pub quantity_rounding: Rounding,
}

/// Explicit standing/cut distinction. Every supplied row counts once; repeated
/// unit/landing rows sum as stock rather than being silently deduplicated.
/// A unit may name only one realized-cut landing in a request. The caller must
/// associate that landing with the unit's access origin in the bound route
/// compilation; this diagnostic cannot verify a NodeRef-to-NodeId binding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AllocationStock {
    RealizedCut {
        unit: UnitId,
        landing: NodeRef,
        cut_at: ForestTime,
        available_at: ForestTime,
        quantity: MeasuredQty,
        evidence: HaulEvidence,
    },
    DeferredStanding {
        unit: UnitId,
        available_at: ForestTime,
        quantity: MeasuredQty,
        evidence: HaulEvidence,
    },
}

impl HarvestCustodyReport {
    /// Stock at ingress for one product and a caller-supplied routing unit.
    /// Restrict the offer to this cut's commercial links. Opening stock,
    /// waste and the planned buyer confer no additional supply or demand.
    /// Replay shipments against this receipt's state only once per scenario.
    pub fn allocation_stocks(
        &self,
        unit: UnitId,
        product: Digest32,
    ) -> Result<Vec<AllocationStock>, HaulError> {
        let mut stocks = Vec::new();
        for link in self
            .lots()
            .iter()
            .filter(|l| l.destination().product == product)
        {
            if stocks.len() == MAX_ALLOCATION_STOCKS {
                return Err(HaulError::new(
                    242,
                    "allocation.stock",
                    "too many commercial lots",
                ));
            }
            let invalid = || {
                HaulError::new(
                    218,
                    "allocation.stock",
                    "expected the original commercial lot at its landing",
                )
            };
            let lot = self.state().lot(link.lot()).ok_or_else(invalid)?;
            let [cohort] = lot.cohorts() else {
                return Err(invalid());
            };
            if cohort.origin() != link.lot()
                || lot.product() != product
                || lot.location().stage != CustodyStage::Landing
                || lot.quantity() != link.quantity()
            {
                return Err(invalid());
            }
            let origin = link.lot().0;
            let digest = Digest32::derive(
                "fforest-market/allocation-harvest-lot-v1",
                &[self.digest().0, origin.0].concat(),
            );
            stocks.push(AllocationStock::RealizedCut {
                unit,
                landing: lot.location().node.clone(),
                cut_at: cohort.cut_at(),
                available_at: cohort.available_at(),
                quantity: lot.quantity().clone(),
                evidence: HaulEvidence {
                    source: EvidenceRef { digest },
                    class: lot.evidence().clone(),
                },
            });
        }
        Ok(stocks)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutletEffect {
    Closure {
        from: CivilDate,
    },
    Curtailment {
        start: CivilDate,
        end_exclusive: CivilDate,
        shifts: u8,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutletAdjustment {
    pub available_at: ForestTime,
    pub effect: OutletEffect,
    pub evidence: HaulEvidence,
}

/// An explicit whole-period feed scenario, never a nameplate ceiling inferred
/// from receipts and never a quote, gate slot, acceptance or reservation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutletHeadroom {
    pub node: MarketNodeId,
    pub product: Digest32,
    pub period: AllocationPeriod,
    pub quantity: MeasuredQty,
    pub running_shifts: u8,
    pub adjustments: Vec<OutletAdjustment>,
    pub evidence: HaulEvidence,
}

/// Both immutable inputs are required so even an all-gap assessment has its
/// complete price/quantity context checked. Their identities must match.
pub struct AllocationRoute<'a> {
    pub economics: &'a HaulEconomics,
    pub assessment: &'a RouteAssessment,
}
pub struct AllocationRequest<'a> {
    pub scope: &'a AllocationScope,
    pub stocks: &'a [AllocationStock],
    pub outlets: &'a [OutletHeadroom],
    pub routes: &'a [AllocationRoute<'a>],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllocatedStock {
    pub unit: UnitId,
    pub landing: NodeRef,
    pub outlet: MarketNodeId,
    pub quantity: ExactValue,
    /// Exact nonnegative netback per the report's explicit denominator.
    pub netback: ExactHaulAmount,
    pub route_assessment: Digest32,
    pub evidence: EvidenceClass,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StrandedStock {
    pub landing: NodeRef,
    pub quantity: ExactValue,
    pub evidence: EvidenceClass,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeferredStock {
    pub unit: UnitId,
    pub quantity: ExactValue,
    pub evidence: EvidenceClass,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StockBalance {
    pub unit: UnitId,
    pub landing: NodeRef,
    pub cut: ExactValue,
    pub allocated: ExactValue,
    pub stranded: ExactValue,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeadroomUse {
    pub node: MarketNodeId,
    pub raw_headroom: MeasuredQty,
    pub rounded_headroom: ExactValue,
    pub rounding: Option<RoundingRecord>,
    pub allocated: ExactValue,
    pub remaining: ExactValue,
    pub applied: Vec<OutletAdjustment>,
    pub evidence: EvidenceClass,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AllocationCertification {
    NotCertified,
}

/// Constructed only after exact per-stock and aggregate conservation checks.
/// There are no Lot IDs, custody events, degradation rules or dispatch grants.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllocationReport {
    scope: AllocationScope,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    allocated: Vec<AllocatedStock>,
    stranded: Vec<StrandedStock>,
    deferred: Vec<DeferredStock>,
    balances: Vec<StockBalance>,
    headrooms: Vec<HeadroomUse>,
    fleet: Option<FleetCapacityUse>,
    total_cut: ExactValue,
    total_allocated: ExactValue,
    total_stranded: ExactValue,
    evidence: EvidenceClass,
    work_used: u64,
}
impl AllocationReport {
    /// Bind adapters to the exact inputs that produced this private report.
    pub(super) fn check_inputs(
        &self,
        request: &AllocationRequest<'_>,
        registry: &UnitRegistry,
    ) -> Result<(), HaulError> {
        if request.stocks.len() > MAX_ALLOCATION_STOCKS
            || request.outlets.len() > MAX_ALLOCATION_OUTLETS
            || request.routes.len() > MAX_ALLOCATION_ROUTES
            || request
                .outlets
                .iter()
                .any(|outlet| outlet.adjustments.len() > MAX_OUTLET_ADJUSTMENTS)
        {
            return Err(HaulError::new(
                242,
                "allocation.adapter.inputs",
                "allocation input roster exceeds its bound",
            ));
        }
        // Canonical numeric records intentionally encode the exact value, not
        // its binary64 origin marker. Recheck admission even for deferred and
        // zero stock that an adapter may never materialize into a cut lot.
        for stock in request.stocks {
            let value = match stock {
                AllocationStock::RealizedCut { quantity, .. }
                | AllocationStock::DeferredStanding { quantity, .. } => quantity,
            };
            quantity(value, request.scope, registry)?;
        }
        for outlet in request.outlets {
            quantity(&outlet.quantity, request.scope, registry)?;
        }
        if let Some(fleet) = &self.fleet {
            fleet.check_admission(request.scope, registry)?;
        }
        if record::inputs(request, self.fleet.as_ref())? != self.input_bytes {
            return Err(HaulError::new(
                218,
                "allocation.adapter.inputs",
                "supplied stock and scenario do not match the allocation report",
            ));
        }
        Ok(())
    }
    pub fn scope(&self) -> &AllocationScope {
        &self.scope
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn allocated(&self) -> &[AllocatedStock] {
        &self.allocated
    }
    pub fn stranded(&self) -> &[StrandedStock] {
        &self.stranded
    }
    pub fn deferred(&self) -> &[DeferredStock] {
        &self.deferred
    }
    pub fn balances(&self) -> &[StockBalance] {
        &self.balances
    }
    pub fn headrooms(&self) -> &[HeadroomUse] {
        &self.headrooms
    }
    /// Optional shared period throughput. Its dated roster is not a load
    /// schedule or a guarantee of same-day outlet availability.
    pub fn fleet(&self) -> Option<&FleetCapacityUse> {
        self.fleet.as_ref()
    }
    pub fn total_cut(&self) -> &ExactValue {
        &self.total_cut
    }
    pub fn total_allocated(&self) -> &ExactValue {
        &self.total_allocated
    }
    pub fn total_stranded(&self) -> &ExactValue {
        &self.total_stranded
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn certification(&self) -> AllocationCertification {
        AllocationCertification::NotCertified
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

pub(super) fn stock_key(value: &AllocationStock) -> Result<Vec<u8>, HaulError> {
    Ok(canonical::encode(&record::stock(value))?)
}

fn decimal(value: ExactQty, work: &mut WorkBudget) -> Result<WideFrac, HaulError> {
    Ok(WideFrac::new(
        WideInt::from_i128(value.mantissa),
        WideInt::from_u128(10).pow(u128::from(value.scale), work)?,
        work,
    )?)
}
fn source(value: &HaulEvidence) -> Result<(), HaulError> {
    canonical::to_bytes(&value.class)?;
    Ok(())
}
fn quantity(
    value: &MeasuredQty,
    scope: &AllocationScope,
    registry: &UnitRegistry,
) -> Result<(), HaulError> {
    if value.has_binary64_origin() {
        return Err(HaulError::new(
            121,
            "allocation.quantity",
            "quantize binary64 inputs explicitly before allocation",
        ));
    }
    if value.measurand() != scope.per.measurand()
        || value.unit_definition() != scope.per.quantity().unit_definition()
    {
        return Err(HaulError::new(
            107,
            "allocation.quantity",
            "complete quantity unit, basis and method must match",
        ));
    }
    if registry.row(value.unit()) != Some(value.unit_definition()) {
        return Err(HaulError::new(
            109,
            "allocation.quantity",
            "immutable quantity definition changed",
        ));
    }
    if value.fraction().is_negative() {
        return Err(HaulError::new(
            110,
            "allocation.quantity",
            "stock and capacity must be nonnegative",
        ));
    }
    Ok(())
}
fn export(
    value: WideFrac,
    scope: &AllocationScope,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<ExactValue, HaulError> {
    let q = MeasuredQty::from_fraction(
        value,
        scope.per.quantity().value().unit,
        scope.per.measurand().clone(),
        registry,
    )?;
    Ok(
        q.to_exact(scope.quantity_rounding.scale, None, registry, work)?
            .0,
    )
}
fn context(
    amount: &ExactHaulAmount,
    scope: &AllocationScope,
    registry: &UnitRegistry,
    bases: &MoneyBasisBook,
    currencies: &FaUnitScales,
    anchor: &mut Option<ExactHaulAmount>,
) -> Result<(), HaulError> {
    if amount.per.measurand() != scope.per.measurand()
        || amount.per.quantity().unit_definition() != scope.per.quantity().unit_definition()
        || registry.row(amount.per.quantity().value().unit)
            != Some(amount.per.quantity().unit_definition())
    {
        return Err(HaulError::new(
            107,
            "allocation.price.per",
            "route price denominator has a different admitted coordinate",
        ));
    }
    if currencies.scale(&amount.unit)? != amount.scale
        || bases.get(amount.basis)? != &amount.basis_definition
    {
        return Err(HaulError::new(
            115,
            "allocation.price.context",
            "route monetary admission changed",
        ));
    }
    if let Some(reference) = anchor {
        if reference.unit.code != amount.unit.code {
            return Err(HaulError::new(
                116,
                "allocation.price.currency",
                "route currencies differ",
            ));
        }
        if reference.unit != amount.unit
            || reference.basis != amount.basis
            || reference.basis_definition != amount.basis_definition
            || reference.scale != amount.scale
        {
            return Err(HaulError::new(
                115,
                "allocation.price.context",
                "route monetary contexts differ",
            ));
        }
    } else {
        *anchor = Some(amount.clone());
    }
    Ok(())
}

fn headroom(
    input: &OutletHeadroom,
    scope: &AllocationScope,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<HeadroomUse, HaulError> {
    canonical::to_bytes(&input.node)?;
    quantity(&input.quantity, scope, registry)?;
    source(&input.evidence)?;
    if input.product != scope.product || input.period != scope.period {
        return Err(HaulError::new(
            210,
            "allocation.outlet.scope",
            "outlet scenario must name this exact product and dated period",
        ));
    }
    if input.running_shifts == 0 {
        return Err(HaulError::new(
            110,
            "allocation.outlet.shifts",
            "baseline running shifts must be positive",
        ));
    }
    if input.adjustments.len() > MAX_OUTLET_ADJUSTMENTS {
        return Err(HaulError::new(
            242,
            "allocation.outlet.adjustments",
            "too many outlet adjustments",
        ));
    }
    let mut applied = Vec::new();
    for adjustment in &input.adjustments {
        source(&adjustment.evidence)?;
        let active = match adjustment.effect {
            OutletEffect::Closure { from } => from < scope.period.end,
            OutletEffect::Curtailment {
                start,
                end_exclusive,
                shifts,
            } => {
                if start >= end_exclusive || shifts > input.running_shifts {
                    return Err(HaulError::new(
                        110,
                        "allocation.outlet.curtailment",
                        "curtailment needs an increasing span and shifts within baseline",
                    ));
                }
                start < scope.period.end && end_exclusive > scope.period.start
            }
        };
        if adjustment.available_at <= scope.as_of && active {
            applied.push(adjustment.clone());
        }
    }
    let mut keyed = applied
        .into_iter()
        .map(|change| Ok((record::adjustment_key(&change)?, change)))
        .collect::<Result<Vec<_>, HaulError>>()?;
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    let applied: Vec<_> = keyed.into_iter().map(|(_, change)| change).collect();
    let mut factors = WideFrac::integer(0);
    for offset in 0..scope.period.days {
        let day = scope
            .period
            .start
            .checked_add_days(i64::from(offset))
            .expect("checked month window");
        let mut closed = false;
        let mut curtailed = None;
        for adjustment in &applied {
            match adjustment.effect {
                OutletEffect::Closure { from } if day >= from => closed = true,
                OutletEffect::Curtailment {
                    start,
                    end_exclusive,
                    shifts,
                } if start <= day && day < end_exclusive && curtailed.replace(shifts).is_some() => {
                    return Err(HaulError::new(
                        218,
                        "allocation.outlet.curtailment",
                        "overlapping known curtailments need explicit upstream resolution",
                    ));
                }
                _ => {}
            }
        }
        let shifts = if closed {
            0
        } else {
            curtailed.unwrap_or(input.running_shifts)
        };
        factors = factors.add(
            &WideFrac::new(
                WideInt::from_u128(u128::from(shifts)),
                WideInt::from_u128(u128::from(input.running_shifts)),
                work,
            )?,
            work,
        )?;
    }
    let raw = input
        .quantity
        .fraction()
        .mul(&factors, work)?
        .div(&WideFrac::integer(i128::from(scope.period.days)), work)?;
    let raw_headroom = MeasuredQty::from_fraction(
        raw,
        input.quantity.unit(),
        input.quantity.measurand().clone(),
        registry,
    )?;
    let (rounded_headroom, rounding) = raw_headroom.to_exact(
        scope.quantity_rounding.scale,
        Some(&scope.quantity_rounding),
        registry,
        work,
    )?;
    let mut class = evidence::meet(&EvidenceClass::Derived, &input.evidence.class);
    for change in &applied {
        class = evidence::meet(&class, &change.evidence.class);
    }
    Ok(HeadroomUse {
        node: input.node.clone(),
        raw_headroom,
        allocated: export(WideFrac::integer(0), scope, registry, work)?,
        remaining: rounded_headroom.clone(),
        rounded_headroom,
        rounding,
        applied,
        evidence: class,
    })
}

/// Deterministic period diagnostic. Units fill in ascending UnitId order.
/// Routes rank by exact netback per common quantity,
/// then MarketNodeId. Exactly zero netback is eligible; negatives never fill.
/// The shared outlet bucket is debited once across the entire cut roster.
/// Each unit must have one distinct realized-cut landing at most. Its mapping
/// to the unit's compiled route origin is supplied by the caller and is not
/// independently verified here; multiple physical origins need separate routes.
pub fn allocate_fixed(
    request: &AllocationRequest<'_>,
    registry: &UnitRegistry,
    bases: &MoneyBasisBook,
    currencies: &FaUnitScales,
    work_limit: u64,
) -> Result<AllocationReport, HaulError> {
    allocate_fixed_inner(request, None, registry, bases, currencies, work_limit)
}

pub(super) fn allocate_fixed_inner(
    request: &AllocationRequest<'_>,
    fleet_inputs: Option<&[DatedFleetInput<'_>]>,
    registry: &UnitRegistry,
    bases: &MoneyBasisBook,
    currencies: &FaUnitScales,
    work_limit: u64,
) -> Result<AllocationReport, HaulError> {
    let scope = request.scope;
    if request.stocks.len() > MAX_ALLOCATION_STOCKS
        || request.outlets.len() > MAX_ALLOCATION_OUTLETS
        || request.routes.len() > MAX_ALLOCATION_ROUTES
    {
        return Err(HaulError::new(
            242,
            "allocation.inputs",
            "allocation input roster exceeds its bound",
        ));
    }
    record::preflight(request)?;
    scope.per.measurand().validate()?;
    if !matches!(
        scope.per.measurand().kind,
        QuantityKind::Mass | QuantityKind::Volume
    ) || registry.row(scope.per.quantity().value().unit)
        != Some(scope.per.quantity().unit_definition())
        || scope
            .per
            .quantity()
            .unit_definition()
            .si
            .is_none_or(|factor| factor.num() <= 0)
    {
        return Err(HaulError::new(
            107,
            "allocation.quantity",
            "an unchanged admitted mass or physical-volume basis is required",
        ));
    }
    if scope.quantity_rounding.rule != RoundingRule::HalfEven
        || scope.quantity_rounding.validate().is_err()
    {
        return Err(HaulError::new(
            121,
            "allocation.rounding",
            "declare a valid HalfEven quantity export",
        ));
    }
    let mut work = WorkBudget::new(work_limit)?;
    let mut fleet = fleet_inputs
        .map(|inputs| FleetCapacityUse::new(inputs, scope, registry, &mut work))
        .transpose()?;
    let mut cut: BTreeMap<(UnitId, NodeRef), (WideFrac, EvidenceClass)> = BTreeMap::new();
    let mut landings = BTreeMap::<UnitId, NodeRef>::new();
    let mut deferred: BTreeMap<UnitId, (WideFrac, EvidenceClass)> = BTreeMap::new();
    let mut units = BTreeSet::new();
    let mut class = fleet
        .as_ref()
        .map_or(EvidenceClass::Derived, |fleet| fleet.evidence().clone());
    for stock in request.stocks {
        let (unit, q, proof, available) = match stock {
            AllocationStock::RealizedCut {
                unit,
                quantity,
                evidence,
                available_at,
                ..
            }
            | AllocationStock::DeferredStanding {
                unit,
                quantity,
                evidence,
                available_at,
            } => (*unit, quantity, evidence, *available_at),
        };
        source(proof)?;
        quantity(q, scope, registry)?;
        // No input stock is silently rounded into a different physical amount.
        q.to_exact(scope.quantity_rounding.scale, None, registry, &mut work)?;
        if available > scope.as_of {
            return Err(HaulError::new(
                108,
                "allocation.stock.available_at",
                "stock evidence was not available as of the check",
            ));
        }
        units.insert(unit);
        class = evidence::meet(&class, &proof.class);
        match stock {
            AllocationStock::RealizedCut {
                landing, cut_at, ..
            } => {
                canonical::to_bytes(landing)?;
                if landings
                    .insert(unit, landing.clone())
                    .is_some_and(|previous| previous != *landing)
                {
                    return Err(HaulError::new(
                        218,
                        "allocation.stock.landing",
                        "unit has multiple realized-cut landings but its route compilation has one access origin",
                    ));
                }
                if *cut_at > scope.period.start_time() || *cut_at > available {
                    return Err(HaulError::new(
                        210,
                        "allocation.stock.cut_at",
                        "realized stock must exist by period start and before its evidence is available",
                    ));
                }
                let entry = cut
                    .entry((unit, landing.clone()))
                    .or_insert((WideFrac::integer(0), EvidenceClass::Derived));
                entry.0 = entry.0.add(q.fraction(), &mut work)?;
                entry.1 = evidence::meet(&entry.1, &proof.class);
            }
            AllocationStock::DeferredStanding { .. } => {
                let entry = deferred
                    .entry(unit)
                    .or_insert((WideFrac::integer(0), EvidenceClass::Derived));
                entry.0 = entry.0.add(q.fraction(), &mut work)?;
                entry.1 = evidence::meet(&entry.1, &proof.class);
            }
        }
    }
    let mut headrooms = BTreeMap::new();
    for outlet in request.outlets {
        let value = headroom(outlet, scope, registry, &mut work)?;
        class = evidence::meet(&class, &value.evidence);
        if headrooms.insert(outlet.node.clone(), value).is_some() {
            return Err(HaulError::new(
                218,
                "allocation.outlet",
                "duplicate outlet capacity bucket",
            ));
        }
    }
    let mut route_keys = BTreeSet::new();
    let mut network = None;
    let mut money_anchor = None;
    let mut candidates: BTreeMap<
        UnitId,
        Vec<(MarketNodeId, ExactHaulAmount, Digest32, EvidenceClass)>,
    > = BTreeMap::new();
    for route in request.routes {
        let assessment = route.assessment;
        let economics = route.economics;
        if assessment.economics() != economics.inputs()
            || assessment.node() != &economics.scope().node
            || assessment.product() != economics.scope().product
            || assessment.product() != scope.product
            || !assessment.requested().contains_month(scope.period.month())
            || !economics
                .scope()
                .season
                .contains_month(scope.period.month())
        {
            return Err(HaulError::new(
                210,
                "allocation.route.scope",
                "route assessment, economic inputs, product or month do not match",
            ));
        }
        if !units.contains(&assessment.unit()) || !headrooms.contains_key(assessment.node()) {
            return Err(HaulError::new(
                110,
                "allocation.route.roster",
                "route names an unlisted stock unit or outlet",
            ));
        }
        if !route_keys.insert((assessment.unit(), assessment.node().clone())) {
            return Err(HaulError::new(
                218,
                "allocation.route",
                "duplicate unit/outlet route",
            ));
        }
        let graph = (assessment.network(), assessment.route_inputs());
        if let Some(expected) = network {
            if expected != graph {
                return Err(HaulError::new(
                    218,
                    "allocation.route.network",
                    "all routes must use one frozen network compilation",
                ));
            }
        } else {
            network = Some(graph);
        }
        context(
            economics.before_distance(),
            scope,
            registry,
            bases,
            currencies,
            &mut money_anchor,
        )?;
        class = evidence::meet(&class, economics.evidence());
        let Some(month) = assessment
            .months()
            .iter()
            .find(|month| month.month() == scope.period.month())
        else {
            return Err(HaulError::new(
                218,
                "allocation.route.month",
                "the checked assessment is missing its requested month",
            ));
        };
        if let MonthlyHaul::Priced { cost, .. } = month {
            context(
                cost.remaining_margin(),
                scope,
                registry,
                bases,
                currencies,
                &mut money_anchor,
            )?;
            class = evidence::meet(&class, cost.evidence());
            if cost.reach() != EconomicReach::WithinRadius
                || cost.remaining_margin().fraction().is_negative()
            {
                continue;
            }
            let score = cost
                .remaining_margin()
                .fraction()
                .div(
                    &decimal(cost.remaining_margin().per().quantity().value(), &mut work)?,
                    &mut work,
                )?
                .mul(
                    &decimal(scope.per.quantity().value(), &mut work)?,
                    &mut work,
                )?;
            let mut normalized = cost.remaining_margin().with_value(score);
            normalized.per = scope.per.clone();
            candidates.entry(assessment.unit()).or_default().push((
                assessment.node().clone(),
                normalized,
                assessment.digest()?,
                cost.evidence().clone(),
            ));
        }
    }
    // Fallible insertion sort keeps all arithmetic under this call's budget.
    for rows in candidates.values_mut() {
        for i in 1..rows.len() {
            let mut j = i;
            while j > 0 {
                let order = rows[j]
                    .1
                    .fraction()
                    .cmp(rows[j - 1].1.fraction(), &mut work)?;
                if order == Ordering::Greater
                    || (order == Ordering::Equal && rows[j].0 < rows[j - 1].0)
                {
                    rows.swap(j, j - 1);
                    j -= 1;
                } else {
                    break;
                }
            }
        }
    }
    let input_bytes = record::inputs(request, fleet.as_ref())?;
    if input_bytes.len() > MAX_INPUT_BYTES {
        return Err(HaulError::new(
            242,
            "allocation.inputs",
            "canonical input exceeds 16 MiB",
        ));
    }
    let mut remaining = headrooms
        .iter()
        .map(|(node, value)| {
            Ok((
                node.clone(),
                decimal(value.rounded_headroom.value(), &mut work)?,
            ))
        })
        .collect::<Result<BTreeMap<_, _>, HaulError>>()?;
    let mut fleet_remaining = fleet
        .as_ref()
        .map(|fleet| decimal(fleet.usable_capacity().value(), &mut work))
        .transpose()?;
    let mut allocated = Vec::new();
    let mut balances = Vec::new();
    let mut stranded: BTreeMap<NodeRef, (WideFrac, EvidenceClass)> = BTreeMap::new();
    let mut total_cut = WideFrac::integer(0);
    let mut total_allocated = WideFrac::integer(0);
    let mut total_stranded = WideFrac::integer(0);
    for ((unit, landing), (amount, cut_class)) in cut {
        total_cut = total_cut.add(&amount, &mut work)?;
        let mut unfilled = amount.clone();
        let mut filled = WideFrac::integer(0);
        if let Some(options) = candidates.get(&unit) {
            for (node, netback, route_assessment, route_class) in options {
                if unfilled.is_zero() {
                    break;
                }
                let room = remaining.get_mut(node).expect("validated outlet");
                let mut take = if unfilled.cmp(room, &mut work)? == Ordering::Less {
                    unfilled.clone()
                } else {
                    room.clone()
                };
                if let Some(fleet_room) = &mut fleet_remaining {
                    if take.cmp(fleet_room, &mut work)? == Ordering::Greater {
                        take = fleet_room.clone();
                    }
                    *fleet_room = fleet_room.sub(&take, &mut work)?;
                }
                if take.is_zero() {
                    continue;
                }
                *room = room.sub(&take, &mut work)?;
                unfilled = unfilled.sub(&take, &mut work)?;
                filled = filled.add(&take, &mut work)?;
                allocated.push(AllocatedStock {
                    unit,
                    landing: landing.clone(),
                    outlet: node.clone(),
                    quantity: export(take, scope, registry, &mut work)?,
                    netback: netback.clone(),
                    route_assessment: *route_assessment,
                    evidence: evidence::meet(
                        &class,
                        &evidence::meet(
                            &evidence::meet(&cut_class, route_class),
                            &headrooms[node].evidence,
                        ),
                    ),
                });
            }
        }
        if filled.add(&unfilled, &mut work)? != amount {
            return Err(HaulError::new(
                101,
                "allocation.conservation",
                "per-stock allocation does not conserve realized cut",
            ));
        }
        total_allocated = total_allocated.add(&filled, &mut work)?;
        total_stranded = total_stranded.add(&unfilled, &mut work)?;
        if !unfilled.is_zero() {
            let entry = stranded
                .entry(landing.clone())
                .or_insert((WideFrac::integer(0), EvidenceClass::Derived));
            entry.0 = entry.0.add(&unfilled, &mut work)?;
            entry.1 = evidence::meet(&entry.1, &evidence::meet(&cut_class, &class));
        }
        balances.push(StockBalance {
            unit,
            landing,
            cut: export(amount, scope, registry, &mut work)?,
            allocated: export(filled, scope, registry, &mut work)?,
            stranded: export(unfilled, scope, registry, &mut work)?,
        });
    }
    if total_allocated.add(&total_stranded, &mut work)? != total_cut {
        return Err(HaulError::new(
            101,
            "allocation.conservation",
            "allocated plus stranded differs from realized cut",
        ));
    }
    if let (Some(fleet), Some(remaining)) = (&mut fleet, &fleet_remaining) {
        fleet.record_usage(&total_allocated, remaining, scope, registry, &mut work)?;
    }
    for (node, value) in &mut headrooms {
        value.remaining = export(remaining[node].clone(), scope, registry, &mut work)?;
        value.allocated = export(
            decimal(value.rounded_headroom.value(), &mut work)?.sub(&remaining[node], &mut work)?,
            scope,
            registry,
            &mut work,
        )?;
    }
    let stranded = stranded
        .into_iter()
        .map(|(landing, (q, evidence))| {
            Ok(StrandedStock {
                landing,
                quantity: export(q, scope, registry, &mut work)?,
                evidence,
            })
        })
        .collect::<Result<Vec<_>, HaulError>>()?;
    let deferred = deferred
        .into_iter()
        .map(|(unit, (q, evidence))| {
            Ok(DeferredStock {
                unit,
                quantity: export(q, scope, registry, &mut work)?,
                evidence,
            })
        })
        .collect::<Result<Vec<_>, HaulError>>()?;
    Ok(AllocationReport {
        scope: scope.clone(),
        inputs: Digest32::derive("fforest-market/woodflow/allocation-inputs-v1", &input_bytes),
        input_bytes,
        allocated,
        stranded,
        deferred,
        balances,
        headrooms: headrooms.into_values().collect(),
        fleet,
        total_cut: export(total_cut, scope, registry, &mut work)?,
        total_allocated: export(total_allocated, scope, registry, &mut work)?,
        total_stranded: export(total_stranded, scope, registry, &mut work)?,
        evidence: class,
        work_used: work.used(),
    })
}
