//! Owned cash and capacity for supplied annual operating decisions.
//! Charges, credits and reservations publish with the physical transaction.
//! Supplied terms do not establish title, legal authority or bank settlement.
mod continuation;
mod record;
use super::*;
pub use continuation::CommercialContinuationTerms;
pub(super) use continuation::FrozenContinuationBook;
use fforest_core::{
    canonical::{self, Canonical},
    ids::{ContractId, MarketNodeId},
    kernelctl::WorkMeter,
    money::{FaUnitScales, Money, MoneyBasisBook},
    time::TimeInterval,
    units::{ExactValue, ProductClass, QuantityKind, UnitRegistry},
};
use fforest_market::{
    contracts::{CashReceipt, CashReport},
    value::dcf::ValueSource,
};
use std::{collections::BTreeMap, sync::Arc};

pub const MAX_COMMERCIAL_CAPACITIES: usize = 256;
pub const MAX_COMMERCIAL_COSTS: usize = 4096;
pub const MAX_COMMERCIAL_HISTORY: usize = 65_536;
pub const MAX_COMMERCIAL_BYTES: usize = 8 * 1024 * 1024;

/// One exact, predeclared action price. Each occurrence is charged separately.
/// This slice settles action expenses at the decision's opening boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommercialActionCost {
    pub action: TierAction,
    pub window: TimeInterval,
    pub amount: Money,
    pub source: ValueSource,
    pub available_at: ForestTime,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommercialCarryCost {
    pub from: ForestTime,
    pub to: ForestTime,
    /// Nonnegative total paid at to, including an explicit zero.
    pub amount: Money,
    pub source: ValueSource,
    pub available_at: ForestTime,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommercialCarry {
    Excluded {
        source: ValueSource,
        available_at: ForestTime,
    },
    /// Complete, contiguous annual interval costs through the horizon.
    Included(Vec<CommercialCarryCost>),
}
/// Total practical quantity capacity over a half-open operating window.
/// Overlapping windows for one node/product are refused as ambiguous.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapacityWindow {
    pub id: Digest32,
    pub node: MarketNodeId,
    pub product: ProductClass,
    pub window: TimeInterval,
    pub capacity: ExactValue,
    pub source: ValueSource,
    pub available_at: ForestTime,
}
/// Existing commitments consume the same window as new reservations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpeningReservation {
    pub id: Digest32,
    pub capacity: Digest32,
    pub volume: ExactValue,
    pub source: ValueSource,
    pub available_at: ForestTime,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommercialBookSpec {
    pub source: ValueSource,
    pub available_at: ForestTime,
    pub opening_cash: Money,
    pub action_costs: Vec<CommercialActionCost>,
    pub carry: CommercialCarry,
    pub capacities: Vec<CapacityWindow>,
    pub opening_reservations: Vec<OpeningReservation>,
}
/// Complete current replays. Unchanged prior receipts are accepted but credited
/// only once. A later report may extend availability, never rewrite history.
#[derive(Clone, Copy, Default)]
pub struct CommercialStepInput<'a> {
    pub cash_reports: &'a [&'a CashReport],
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommercialActionCharge {
    pub tier: DecisionTier,
    pub ordinal: u32,
    pub at: ForestTime,
    pub amount: Money,
    pub source: ValueSource,
    pub available_at: ForestTime,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommercialCarryCharge {
    Excluded {
        source: ValueSource,
        available_at: ForestTime,
    },
    Paid {
        from: ForestTime,
        to: ForestTime,
        amount: Money,
        source: ValueSource,
        available_at: ForestTime,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommercialCredit {
    pub contract: ContractId,
    pub report: Digest32,
    pub report_as_of: ForestTime,
    pub receipt: CashReceipt,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapacityReservation {
    pub id: Digest32,
    pub capacity: Digest32,
    pub node: MarketNodeId,
    pub product: ProductClass,
    pub window: TimeInterval,
    pub volume: ExactValue,
    pub created_at: ForestTime,
    pub source: ValueSource,
    pub available_at: ForestTime,
}
#[derive(Clone, Debug)]
struct FrozenBook {
    spec: CommercialBookSpec,
    cost_index: BTreeMap<Vec<u8>, Vec<usize>>,
    opening: ForestTime,
    world: WorldKind,
    quantities: UnitRegistry,
    bases: MoneyBasisBook,
    scales: FaUnitScales,
    digest: Digest32,
}
/// Private mutable fields prevent cash or capacity changes outside a step.
#[derive(Clone, Debug)]
pub struct CommerceState {
    frozen: Arc<FrozenBook>,
    balance: Money,
    reservations: Vec<CapacityReservation>,
    credits: BTreeMap<Digest32, CommercialCredit>,
    credit_sources: BTreeMap<Digest32, Digest32>,
    report_times: BTreeMap<ContractId, (ForestTime, ForestTime)>,
    // Retain the exact declarations/history used to fund operations from the
    // first credited report. A later first advance must not reset terms from
    // an earlier invoice payment. Annual clones share immutable reports.
    funding_reports: BTreeMap<ContractId, Arc<CashReport>>,
    funding_report_bytes: usize,
    at: ForestTime,
    digest: Digest32,
}
impl CommerceState {
    /// Charge the retained account rows before the snapshot is cloned. Receipt
    /// history remains work even when this decision brings no additional reports.
    pub(super) fn retained_work(&self) -> u64 {
        (self.reservations.len() + self.credits.len() + self.report_times.len()) as u64
            + self.funding_reports.len() as u64
            + self.funding_report_bytes as u64
    }
    pub fn balance(&self) -> &Money {
        &self.balance
    }
    pub fn pending_reservations(&self) -> &[CapacityReservation] {
        &self.reservations
    }
    pub fn credited_receipts(&self) -> impl Iterator<Item = &CommercialCredit> {
        self.credits.values()
    }
    /// Latest exact replay retained for every contract that funded this account.
    /// Final scoring must extend these declarations and events, including
    /// terms established by invoice payments before any later advance.
    pub fn funded_reports(&self) -> impl Iterator<Item = &CashReport> {
        self.funding_reports.values().map(Arc::as_ref)
    }
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn binding(&self) -> Digest32 {
        self.frozen.digest
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn specification(&self) -> &CommercialBookSpec {
        &self.frozen.spec
    }
}
/// The immutable money/capacity account of one successfully published step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommercialStepReceipt {
    opening_book: Digest32,
    closing_book: Digest32,
    opening_balance: Money,
    closing_balance: Money,
    charges: Vec<CommercialActionCharge>,
    carry: CommercialCarryCharge,
    credits: Vec<CommercialCredit>,
    reservations: Vec<CapacityReservation>,
    bytes: Vec<u8>,
    digest: Digest32,
}
impl CommercialStepReceipt {
    pub fn opening_book(&self) -> Digest32 {
        self.opening_book
    }
    pub fn closing_book(&self) -> Digest32 {
        self.closing_book
    }
    pub fn opening_balance(&self) -> &Money {
        &self.opening_balance
    }
    pub fn closing_balance(&self) -> &Money {
        &self.closing_balance
    }
    pub fn charges(&self) -> &[CommercialActionCharge] {
        &self.charges
    }
    pub fn carry(&self) -> &CommercialCarryCharge {
        &self.carry
    }
    pub fn credits(&self) -> &[CommercialCredit] {
        &self.credits
    }
    pub fn reservations(&self) -> &[CapacityReservation] {
        &self.reservations
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}
#[derive(Debug)]
pub enum CommerceError {
    Invalid {
        code: RefusalCode,
        field: &'static str,
        detail: &'static str,
    },
    Stopped(KernelStop),
}
impl CommerceError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Invalid { code, .. } => *code,
            Self::Stopped(_) => RefusalCode(242),
        }
    }
    pub(super) fn step_failure<E>(self) -> StepFailure<E> {
        match self {
            Self::Stopped(stop) => StepFailure::Stopped(stop),
            Self::Invalid { code, detail, .. } => StepFailure::Infeasible { code, detail },
        }
    }
}
impl fmt::Display for CommerceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.code())
    }
}
impl std::error::Error for CommerceError {}
impl From<KernelStop> for CommerceError {
    fn from(value: KernelStop) -> Self {
        Self::Stopped(value)
    }
}
fn invalid(code: u16, field: &'static str, detail: &'static str) -> CommerceError {
    CommerceError::Invalid {
        code: RefusalCode(code),
        field,
        detail,
    }
}
fn money_error(error: fforest_core::money::MoneyError) -> CommerceError {
    invalid(
        error.code().0,
        "commerce.money",
        "money context or exact amount is invalid",
    )
}
fn units_error(error: fforest_core::units::UnitsError) -> CommerceError {
    invalid(
        error.code().unwrap_or(RefusalCode(111)).0,
        "commerce.quantity",
        "quantity basis, scale or exact arithmetic is invalid",
    )
}
fn source(
    value: &ValueSource,
    available_at: ForestTime,
    at: ForestTime,
) -> Result<(), CommerceError> {
    if value.reference.digest == Digest32::default() {
        return Err(invalid(
            607,
            "commerce.source",
            "an explicit source is required",
        ));
    }
    if available_at > at {
        return Err(invalid(
            108,
            "commerce.source",
            "source is unavailable at the decision",
        ));
    }
    canonical::to_bytes(&value.class)
        .map_err(|_| invalid(218, "commerce.source", "invalid evidence class"))?;
    Ok(())
}
fn validate_money(
    amount: &Money,
    template: &Money,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
) -> Result<(), CommerceError> {
    if amount.mantissa < 0 || amount.unit.code.len() > 1024 {
        return Err(invalid(
            110,
            "commerce.money",
            "expenses and opening cash must be bounded and nonnegative",
        ));
    }
    amount
        .cmp_value(template, bases, scales)
        .map_err(money_error)?;
    Ok(())
}
fn validate_quantity(
    value: &ExactValue,
    registry: &UnitRegistry,
    positive: bool,
) -> Result<(), CommerceError> {
    if value.value().mantissa < i128::from(positive) || value.bases().len() > 128 {
        return Err(invalid(
            110,
            "commerce.quantity",
            "capacity is nonnegative and reservations are positive",
        ));
    }
    let rebound = registry
        .bind_exact(value.value(), value.bases().clone())
        .map_err(units_error)?;
    if rebound != *value {
        return Err(invalid(
            109,
            "commerce.quantity",
            "admitted quantity definition changed",
        ));
    }
    Ok(())
}
impl<S: Clone> AnnualEnvironment<S> {
    /// Attach frozen commercial terms before the first decision. Consuming self
    /// prevents a failed attachment from leaving a partially rebound account.
    pub fn with_commerce(
        mut self,
        spec: CommercialBookSpec,
        bases: &MoneyBasisBook,
        scales: &FaUnitScales,
        quantities: &UnitRegistry,
    ) -> Result<Self, CommerceError> {
        if self.state.epochs != 0
            || self.state.ended.is_some()
            || self.state.commerce.is_some()
            || self.state.trace != self.binding
            || self.continuation.is_some()
        {
            return Err(invalid(
                612,
                "commerce.attach",
                "commercial terms attach only to a pristine original environment",
            ));
        }
        self.state.commerce = Some(CommerceState::freeze(
            &self, spec, bases, scales, quantities,
        )?);
        self.binding = super::record::binding(&self.spec, self.policy, &self.state)
            .map_err(|_| invalid(218, "commerce.binding", "invalid environment binding"))?;
        self.state.trace = self.binding;
        Ok(self)
    }
    pub fn commerce(&self) -> Option<&CommerceState> {
        self.state.commerce.as_ref()
    }

    /// The observer sees the staged closing commercial state before publication.
    /// Callbacks remain trusted pure inputs and receive no authority to settle.
    #[allow(clippy::too_many_arguments)]
    pub fn step_with_commerce<C, E, A, G, O>(
        &mut self,
        ctl: &KernelCtl<'_>,
        controller: &C,
        request: AnnualStep<'_>,
        commerce: CommercialStepInput<'_>,
        admit: A,
        growth: G,
        mut observe: O,
    ) -> Result<Transition, StepError<E>>
    where
        C: Controller<State = S>,
        A: FnMut(&ActorFrame, &ProposedAction) -> [ActionCheck; 7],
        G: FnMut(&WorldTreeSlab, &StepContext, &[ActionLog]) -> Result<BoundFiveYearTerms, E>,
        O: FnMut(
            &WorldTreeSlab,
            &CycleClock,
            &[StandSetup],
            &CommerceState,
        ) -> Result<ActorFrame, ControllerFailure>,
    {
        self.step_observed(
            ctl,
            controller,
            request,
            Some(commerce),
            admit,
            growth,
            |state| {
                observe(
                    state.slab(),
                    state.clock(),
                    state.stands(),
                    state
                        .commerce()
                        .expect("commercial input requires attached book"),
                )
            },
        )
    }
    /// Compose computed physical requirements and the owned commercial account
    /// inside the same check-before-publish annual transaction.
    #[allow(clippy::too_many_arguments)]
    pub fn step_with_requirements_and_commerce<C, E, A, G, O>(
        &mut self,
        ctl: &KernelCtl<'_>,
        controller: &C,
        request: AnnualStep<'_>,
        requirements: requirements::RequirementContext<'_>,
        commerce: CommercialStepInput<'_>,
        admit: A,
        growth: G,
        mut observe: O,
    ) -> Result<requirements::GuardedTransition, requirements::GuardedStepError<E>>
    where
        C: Controller<State = S>,
        A: FnMut(&ActorFrame, &ProposedAction) -> [ActionCheck; 7],
        G: FnMut(&WorldTreeSlab, &StepContext, &[ActionLog]) -> Result<BoundFiveYearTerms, E>,
        O: FnMut(
            &WorldTreeSlab,
            &CycleClock,
            &[StandSetup],
            &CommerceState,
        ) -> Result<ActorFrame, ControllerFailure>,
    {
        self.step_with_requirements_observed(
            ctl,
            controller,
            request,
            requirements,
            Some(commerce),
            admit,
            growth,
            |state| {
                observe(
                    state.slab(),
                    state.clock(),
                    state.stands(),
                    state
                        .commerce()
                        .expect("commercial input requires attached book"),
                )
            },
        )
    }
}
impl CommerceState {
    fn freeze<S: Clone>(
        env: &AnnualEnvironment<S>,
        spec: CommercialBookSpec,
        bases: &MoneyBasisBook,
        scales: &FaUnitScales,
        quantities: &UnitRegistry,
    ) -> Result<Self, CommerceError> {
        Self::freeze_for_horizon(env, spec, bases, scales, quantities, env.spec.horizon)
    }

    fn freeze_for_horizon<S: Clone>(
        env: &AnnualEnvironment<S>,
        mut spec: CommercialBookSpec,
        bases: &MoneyBasisBook,
        scales: &FaUnitScales,
        quantities: &UnitRegistry,
        horizon: GrowthBoundary,
    ) -> Result<Self, CommerceError> {
        let opening = env.boundary().at;
        source(&spec.source, spec.available_at, opening)?;
        validate_money(&spec.opening_cash, &spec.opening_cash, bases, scales)?;
        if spec.capacities.len() > MAX_COMMERCIAL_CAPACITIES
            || spec.action_costs.len() > MAX_COMMERCIAL_COSTS
            || spec.opening_reservations.len() > MAX_COMMERCIAL_HISTORY
        {
            return Err(invalid(
                624,
                "commerce.spec",
                "commercial declaration exceeds row ceiling",
            ));
        }
        let mut cost_keys = Vec::with_capacity(spec.action_costs.len());
        for cost in &spec.action_costs {
            source(&cost.source, cost.available_at, opening)?;
            validate_money(&cost.amount, &spec.opening_cash, bases, scales)?;
            if cost.window.end() <= opening || cost.window.start() >= horizon.at {
                return Err(invalid(
                    108,
                    "commerce.cost",
                    "action quote never applies within this episode",
                ));
            }
            match &cost.action {
                TierAction::Stand { stand, .. }
                    if env.stands().iter().any(|s| s.list.stand == *stand) => {}
                TierAction::Reserve { volume, .. } if volume.mantissa > 0 => {}
                _ => {
                    return Err(invalid(
                        606,
                        "commerce.cost",
                        "only supported stand actions and positive reservations can be priced",
                    ));
                }
            }
            let key = canonical::encode(&super::record::action(&cost.action))
                .map_err(|_| invalid(218, "commerce.cost", "invalid action price key"))?;
            cost_keys.push(key);
        }
        let mut keyed_costs: Vec<_> = cost_keys
            .into_iter()
            .zip(std::mem::take(&mut spec.action_costs))
            .collect();
        keyed_costs.sort_by(|(ak, a), (bk, b)| {
            (ak, a.window.start(), a.window.end()).cmp(&(bk, b.window.start(), b.window.end()))
        });
        if keyed_costs
            .windows(2)
            .any(|p| p[0].0 == p[1].0 && p[0].1.window.overlaps(&p[1].1.window))
        {
            return Err(invalid(
                110,
                "commerce.cost",
                "overlapping prices for the same exact action are ambiguous",
            ));
        }
        let mut cost_index: BTreeMap<Vec<u8>, Vec<usize>> = BTreeMap::new();
        for (key, cost) in keyed_costs {
            cost_index
                .entry(key)
                .or_default()
                .push(spec.action_costs.len());
            spec.action_costs.push(cost);
        }
        match &mut spec.carry {
            CommercialCarry::Excluded {
                source: s,
                available_at,
            } => source(s, *available_at, opening)?,
            CommercialCarry::Included(rows) => {
                if rows.len() > env.spec.limits.max_epochs as usize {
                    return Err(invalid(624, "commerce.carry", "carry row ceiling"));
                }
                rows.sort_by_key(|r| (r.from, r.to));
                let mut next = opening;
                for row in rows.iter() {
                    source(&row.source, row.available_at, opening)?;
                    validate_money(&row.amount, &spec.opening_cash, bases, scales)?;
                    if row.from != next || row.to <= row.from || row.to > horizon.at {
                        return Err(invalid(
                            108,
                            "commerce.carry",
                            "carry must exactly tile the complete episode",
                        ));
                    }
                    next = row.to;
                }
                if next != horizon.at {
                    return Err(invalid(
                        607,
                        "commerce.carry",
                        "carry does not cover the complete episode",
                    ));
                }
            }
        }
        spec.capacities.sort_by_key(|c| c.id);
        let mut windows = BTreeMap::new();
        for cap in &spec.capacities {
            source(&cap.source, cap.available_at, opening)?;
            validate_quantity(&cap.capacity, quantities, false)?;
            if !matches!(
                cap.capacity.unit_definition().dimension,
                QuantityKind::Mass
                    | QuantityKind::Volume
                    | QuantityKind::LumberBoardFeet
                    | QuantityKind::LogScaleBoardFeet
            ) {
                return Err(invalid(
                    105,
                    "commerce.capacity",
                    "wood capacity requires an admitted mass or volume coordinate",
                ));
            }
            canonical::to_bytes(&cap.node)
                .map_err(|_| invalid(218, "commerce.capacity", "invalid capacity node"))?;
            if cap.id == Digest32::default()
                || cap.node.as_str().len() > 1024
                || windows.insert(cap.id, cap).is_some()
                || cap.window.end() <= opening
            {
                return Err(invalid(
                    110,
                    "commerce.capacity",
                    "capacity identity, node or window is invalid",
                ));
            }
        }
        for (i, a) in spec.capacities.iter().enumerate() {
            for b in spec.capacities[..i]
                .iter()
                .filter(|b| a.node == b.node && a.product == b.product)
            {
                // Reserve carries an exact unit/amount, but no independent basis
                // tags. Freeze one full coordinate so the same intent cannot
                // silently change meaning as the active window changes.
                if a.capacity.bases() != b.capacity.bases() {
                    return Err(invalid(
                        105,
                        "commerce.capacity",
                        "one node/product requires the same quantity basis across all windows",
                    ));
                }
                if a.capacity.unit_definition() != b.capacity.unit_definition() {
                    return Err(invalid(
                        109,
                        "commerce.capacity",
                        "one node/product requires the same unit definition across all windows",
                    ));
                }
                if a.window.overlaps(&b.window) {
                    return Err(invalid(
                        110,
                        "commerce.capacity",
                        "overlapping capacity windows for one node/product are ambiguous",
                    ));
                }
            }
        }
        spec.opening_reservations.sort_by_key(|r| r.id);
        let mut ids = BTreeSet::new();
        let mut totals: BTreeMap<Digest32, ExactValue> = BTreeMap::new();
        let mut reservations = Vec::new();
        for old in &spec.opening_reservations {
            source(&old.source, old.available_at, opening)?;
            validate_quantity(&old.volume, quantities, true)?;
            let cap = windows.get(&old.capacity).ok_or_else(|| {
                invalid(
                    607,
                    "commerce.reservation",
                    "opening reservation has no capacity window",
                )
            })?;
            if old.id == Digest32::default() || !ids.insert(old.id) {
                return Err(invalid(
                    612,
                    "commerce.reservation",
                    "opening reservation identity is missing or duplicated",
                ));
            }
            let total = totals.entry(old.capacity).or_insert_with(|| {
                cap.capacity
                    .clone()
                    .checked_sub(&cap.capacity)
                    .expect("same quantity")
            });
            *total = total.checked_add(&old.volume).map_err(units_error)?;
            if total.cmp_value(&cap.capacity).map_err(units_error)?.is_gt() {
                return Err(invalid(
                    606,
                    "commerce.reservation",
                    "opening reservations exceed declared practical capacity",
                ));
            }
            reservations.push(CapacityReservation {
                id: old.id,
                capacity: old.capacity,
                node: cap.node.clone(),
                product: cap.product,
                window: cap.window,
                volume: old.volume.clone(),
                created_at: opening,
                source: old.source.clone(),
                available_at: old.available_at,
            });
        }
        let world = env.clock().entries()[0].context.world.clone();
        let frozen_digest = record::spec(&spec, opening, &world, bases, scales)?;
        let balance = spec.opening_cash.clone();
        let mut state = Self {
            frozen: Arc::new(FrozenBook {
                spec,
                cost_index,
                opening,
                world,
                quantities: quantities.clone(),
                bases: bases.clone(),
                scales: scales.clone(),
                digest: frozen_digest,
            }),
            balance,
            reservations,
            credits: BTreeMap::new(),
            credit_sources: BTreeMap::new(),
            report_times: BTreeMap::new(),
            funding_reports: BTreeMap::new(),
            funding_report_bytes: 0,
            at: opening,
            digest: Digest32::default(),
        };
        state.digest = record::state(&state)?;
        Ok(state)
    }

    fn retain_funding_report(
        &mut self,
        report: &CashReport,
        meter: &mut WorkMeter<'_>,
    ) -> Result<(), CommerceError> {
        let previous = self.funding_reports.get(report.contract());
        if previous.is_none() && report.receipts().is_empty() {
            return Ok(());
        }
        let bytes = report
            .inputs_p8()
            .len()
            .checked_add(report.p8_bytes().len())
            .ok_or_else(|| {
                invalid(
                    624,
                    "commerce.funding_history",
                    "funded report size overflow",
                )
            })?;
        let old_bytes = previous.map_or(0, |old| old.inputs_p8().len() + old.p8_bytes().len());
        let retained = self
            .funding_report_bytes
            .checked_sub(old_bytes)
            .and_then(|total| total.checked_add(bytes))
            .filter(|total| *total <= MAX_COMMERCIAL_BYTES)
            .ok_or_else(|| {
                invalid(
                    624,
                    "commerce.funding_history",
                    "retained funding reports exceed byte ceiling",
                )
            })?;
        if previous.is_none() && self.funding_reports.len() >= MAX_COMMERCIAL_CAPACITIES {
            return Err(invalid(
                624,
                "commerce.funding_history",
                "funded contract history exceeds row ceiling",
            ));
        }
        if let Some(previous) = previous {
            let compared = (previous.inputs_p8().len() as u64)
                .saturating_add(report.inputs_p8().len() as u64)
                .saturating_mul(2)
                .saturating_add(previous.receipts().len() as u64)
                .saturating_add(report.receipts().len() as u64);
            meter.step_solver_iters(compared)?;
            report.check_replay_extension(previous).map_err(|error| {
                invalid(
                    error.code().0,
                    "commerce.funding_history",
                    "a funded contract must retain its original declarations, events and receipts",
                )
            })?;
        }
        // Reserve retained input/result bytes before cloning any report. The
        // caller stages this whole account, so a later failure discards both
        // this checkpoint and provisional cash/physical changes.
        meter.step_solver_iters(bytes as u64)?;
        self.funding_reports
            .insert(report.contract().clone(), Arc::new(report.clone()));
        self.funding_report_bytes = retained;
        Ok(())
    }

    fn credit(
        &mut self,
        input: CommercialStepInput<'_>,
        opening: ForestTime,
        meter: &mut WorkMeter<'_>,
    ) -> Result<Vec<CommercialCredit>, CommerceError> {
        if input.cash_reports.len() > MAX_COMMERCIAL_CAPACITIES {
            return Err(invalid(624, "commerce.credits", "cash report ceiling"));
        }
        let mut contracts = BTreeSet::new();
        let mut reports = input.cash_reports.to_vec();
        reports.sort_by(|a, b| a.contract().cmp(b.contract()));
        let mut added = Vec::new();
        let mut bytes = 0usize;
        for report in reports {
            meter.step_solver_iters(
                1 + report.receipts().len() as u64 + self.credits.len() as u64,
            )?;
            bytes = bytes.saturating_add(report.p8_bytes().len());
            if bytes > MAX_COMMERCIAL_BYTES {
                return Err(invalid(
                    624,
                    "commerce.credits",
                    "cash input exceeds byte ceiling",
                ));
            }
            if !contracts.insert(report.contract().clone()) {
                return Err(invalid(
                    612,
                    "commerce.credits",
                    "one complete replay per contract is required",
                ));
            }
            if report.world() != &self.frozen.world {
                return Err(invalid(
                    308,
                    "commerce.credits",
                    "cash report belongs to another world",
                ));
            }
            if report.through() > opening || report.as_of() > opening {
                return Err(invalid(
                    108,
                    "commerce.credits",
                    "cash report is unavailable at the decision",
                ));
            }
            report
                .check_money_context(&self.frozen.bases, &self.frozen.scales)
                .map_err(|e| {
                    invalid(
                        e.code().0,
                        "commerce.credits",
                        "cash replay monetary definition changed",
                    )
                })?;
            if report.unit() != &self.balance.unit || report.money_basis() != self.balance.basis {
                return Err(invalid(
                    115,
                    "commerce.credits",
                    "cash report uses another monetary coordinate",
                ));
            }
            if self
                .report_times
                .get(report.contract())
                .is_some_and(|(through, as_of)| {
                    report.through() < *through || report.as_of() < *as_of
                })
            {
                return Err(invalid(
                    108,
                    "commerce.credits",
                    "contract replay cannot move backwards",
                ));
            }
            let current: BTreeMap<_, _> =
                report.receipts().iter().map(|r| (r.event(), r)).collect();
            for known in self
                .credits
                .values()
                .filter(|c| &c.contract == report.contract())
            {
                meter.step_solver_iters(1)?;
                if current.get(&known.receipt.event()).copied() != Some(&known.receipt) {
                    return Err(invalid(
                        612,
                        "commerce.credits",
                        "cash replay changed or omitted a previously credited occurrence",
                    ));
                }
            }
            self.retain_funding_report(report, meter)?;
            for receipt in report.receipts() {
                meter.checkpoint()?;
                // Both variants are actual cash, produced only by the checked
                // contract replay. Invoice applications consume advance credit
                // inside that replay; they never produce another receipt or
                // debit this spendable balance a second time.
                if receipt.event() == Digest32::default()
                    || receipt.source_id() == Digest32::default()
                    || receipt.evidence().source.digest == Digest32::default()
                {
                    return Err(invalid(
                        607,
                        "commerce.credits",
                        "cash occurrence and evidence identities are required",
                    ));
                }
                if receipt.cash().settlement_at < self.frozen.opening
                    || receipt.cash().settlement_at > opening
                {
                    return Err(invalid(
                        108,
                        "commerce.credits",
                        "cash receipt is outside the already available episode interval",
                    ));
                }
                if let Some(old) = self.credits.get(&receipt.event()) {
                    if old.contract != *report.contract() || old.receipt != *receipt {
                        return Err(invalid(
                            612,
                            "commerce.credits",
                            "credited occurrence was reused or changed",
                        ));
                    }
                    continue;
                }
                if self.credit_sources.contains_key(&receipt.source_id()) {
                    return Err(invalid(
                        612,
                        "commerce.credits",
                        "payment source occurrence was already credited",
                    ));
                }
                validate_money(
                    &receipt.cash().amount,
                    &self.balance,
                    &self.frozen.bases,
                    &self.frozen.scales,
                )?;
                self.balance = self
                    .balance
                    .checked_add(
                        &receipt.cash().amount,
                        &self.frozen.bases,
                        &self.frozen.scales,
                    )
                    .map_err(money_error)?;
                let credit = CommercialCredit {
                    contract: report.contract().clone(),
                    report: report.digest(),
                    report_as_of: report.as_of(),
                    receipt: receipt.clone(),
                };
                self.credit_sources
                    .insert(receipt.source_id(), receipt.event());
                self.credits.insert(receipt.event(), credit.clone());
                added.push(credit);
            }
            self.report_times.insert(
                report.contract().clone(),
                (report.through(), report.as_of()),
            );
        }
        if self.credits.len() > MAX_COMMERCIAL_HISTORY
            || self.report_times.len() > MAX_COMMERCIAL_CAPACITIES
        {
            return Err(invalid(
                624,
                "commerce.credits",
                "cumulative cash history ceiling",
            ));
        }
        added.sort_by_key(|c| c.receipt.event());
        Ok(added)
    }
}
/// Only called against the private cloned snapshot. A refusal discards every
/// provisional credit, charge, reservation and controller/physical change.
pub(super) fn prepare<S>(
    staged: &mut Snapshot<S>,
    logs: &mut [ActionLog],
    decision: Digest32,
    closing: GrowthBoundary,
    input: Option<CommercialStepInput<'_>>,
    meter: &mut WorkMeter<'_>,
) -> Result<Option<CommercialStepReceipt>, CommerceError> {
    let (book, input) = match (staged.commerce.as_mut(), input) {
        (None, None) => return Ok(None),
        (Some(_), None) => {
            return Err(invalid(
                607,
                "commerce.step",
                "attached accounts require the commercial step entry point",
            ));
        }
        (None, Some(_)) => {
            return Err(invalid(
                607,
                "commerce.step",
                "commercial inputs require frozen opening terms",
            ));
        }
        (Some(book), Some(input)) => (book, input),
    };
    let opening = staged.at.at;
    if book.at != opening || decision == Digest32::default() {
        return Err(invalid(
            612,
            "commerce.step",
            "book boundary or decision identity is invalid",
        ));
    }
    meter.step_solver_iters(logs.len() as u64)?;
    let opening_book = book.digest;
    let opening_balance = book.balance.clone();
    let credits = book.credit(input, opening, meter)?;
    let mut charges = Vec::new();
    let mut reservations = Vec::new();
    let mut reservation_ids: BTreeSet<_> = book.reservations.iter().map(|r| r.id).collect();
    let mut cost = Money {
        mantissa: 0,
        ..book.balance.clone()
    };
    let mut capacity_totals: BTreeMap<Digest32, ExactValue> = BTreeMap::new();
    for old in &book.reservations {
        meter.checkpoint()?;
        if old.window.end() <= opening {
            continue;
        }
        let total = capacity_totals
            .entry(old.capacity)
            .or_insert_with(|| old.volume.checked_sub(&old.volume).expect("same quantity"));
        *total = total.checked_add(&old.volume).map_err(units_error)?;
    }
    for log in logs.iter_mut() {
        meter.checkpoint()?;
        if matches!(log.proposed.action, TierAction::Abstain { .. }) {
            continue;
        }
        let key = canonical::encode(&super::record::action(&log.proposed.action))
            .map_err(|_| invalid(218, "commerce.cost", "invalid action price key"))?;
        let candidates = book.frozen.cost_index.get(&key).ok_or_else(|| {
            invalid(
                607,
                "commerce.cost",
                "every applied intent needs one current explicit action cost",
            )
        })?;
        meter.step_solver_iters(candidates.len() as u64)?;
        let quote = candidates
            .iter()
            .map(|i| &book.frozen.spec.action_costs[*i])
            .find(|c| c.window.contains(opening))
            .ok_or_else(|| {
                invalid(
                    607,
                    "commerce.cost",
                    "every applied intent needs one current explicit action cost",
                )
            })?;
        cost = cost
            .checked_add(&quote.amount, &book.frozen.bases, &book.frozen.scales)
            .map_err(money_error)?;
        charges.push(CommercialActionCharge {
            tier: log.proposed.tier,
            ordinal: log.proposed.ordinal,
            at: opening,
            amount: quote.amount.clone(),
            source: quote.source.clone(),
            available_at: quote.available_at,
        });
        if let TierAction::Reserve {
            node,
            product,
            volume,
        } = &log.proposed.action
        {
            meter.step_solver_iters((2 * book.frozen.spec.capacities.len()) as u64)?;
            let cap = book
                .frozen
                .spec
                .capacities
                .iter()
                .find(|c| &c.node == node && &c.product == product && c.window.contains(opening))
                .ok_or_else(|| {
                    invalid(
                        607,
                        "commerce.capacity",
                        "reservation has no current explicit practical capacity",
                    )
                })?;
            let quantity = book
                .frozen
                .quantities
                .bind_exact(*volume, cap.capacity.bases().clone())
                .map_err(units_error)?;
            validate_quantity(&quantity, &book.frozen.quantities, true)?;
            let total = capacity_totals.entry(cap.id).or_insert_with(|| {
                cap.capacity
                    .checked_sub(&cap.capacity)
                    .expect("same quantity")
            });
            *total = total.checked_add(&quantity).map_err(units_error)?;
            let reservation = CapacityReservation {
                id: record::reservation_id(decision, opening, &log.proposed, cap.id)?,
                capacity: cap.id,
                node: cap.node.clone(),
                product: cap.product,
                window: cap.window,
                volume: quantity,
                created_at: opening,
                source: cap.source.clone(),
                available_at: cap.available_at,
            };
            if !reservation_ids.insert(reservation.id) {
                return Err(invalid(
                    612,
                    "commerce.reservation",
                    "reservation occurrence was reused",
                ));
            }
            reservations.push(reservation);
        }
    }
    let carry = match &book.frozen.spec.carry {
        CommercialCarry::Excluded {
            source,
            available_at,
        } => CommercialCarryCharge::Excluded {
            source: source.clone(),
            available_at: *available_at,
        },
        CommercialCarry::Included(rows) => {
            let row = rows
                .iter()
                .find(|r| r.from == opening && r.to == closing.at)
                .ok_or_else(|| {
                    invalid(
                        607,
                        "commerce.carry",
                        "the exact annual interval requires an explicit carry expense",
                    )
                })?;
            cost = cost
                .checked_add(&row.amount, &book.frozen.bases, &book.frozen.scales)
                .map_err(money_error)?;
            CommercialCarryCharge::Paid {
                from: row.from,
                to: row.to,
                amount: row.amount.clone(),
                source: row.source.clone(),
                available_at: row.available_at,
            }
        }
    };
    let cash_pass = cost
        .cmp_value(&book.balance, &book.frozen.bases, &book.frozen.scales)
        .map_err(money_error)?
        .is_le();
    let mut first_refusal = None;
    for log in logs.iter_mut() {
        if matches!(log.proposed.action, TierAction::Abstain { .. }) {
            continue;
        }
        let capacity_pass = if let TierAction::Reserve { node, product, .. } = &log.proposed.action
        {
            let cap = book
                .frozen
                .spec
                .capacities
                .iter()
                .find(|c| &c.node == node && &c.product == product && c.window.contains(opening))
                .expect("validated reservation");
            capacity_totals[&cap.id]
                .cmp_value(&cap.capacity)
                .map_err(units_error)?
                .is_le()
        } else {
            true
        };
        let mut required = std::array::from_fn(|_| None);
        for (index, kind, pass) in [
            (4, CheckKind::Capacity, capacity_pass),
            (5, CheckKind::Cash, cash_pass),
        ] {
            required[index] = Some(ActionCheck {
                kind,
                verdict: if pass {
                    CheckVerdict::Pass
                } else {
                    CheckVerdict::Fail
                },
                source: book.frozen.digest,
                available_at: opening,
                valid_until: Some(closing.at),
            });
        }
        requirements::merge_checks(&mut log.checks, &required);
        if !capacity_pass || !cash_pass {
            log.refusal = Some(RefusalCode(606));
            first_refusal = Some(invalid(
                606,
                "commerce.budget",
                "complete batch exceeds available cash or practical capacity",
            ));
        }
    }
    if let Some(error) = first_refusal {
        return Err(error);
    }
    if !cash_pass {
        return Err(invalid(
            606,
            "commerce.carry",
            "available cash cannot cover the interval carry expense",
        ));
    }
    book.balance = book
        .balance
        .checked_sub(&cost, &book.frozen.bases, &book.frozen.scales)
        .map_err(money_error)?;
    book.reservations.extend(reservations.iter().cloned());
    book.reservations.retain(|r| r.window.end() > closing.at);
    book.reservations.sort_by_key(|r| r.id);
    if book.reservations.len() > MAX_COMMERCIAL_HISTORY {
        return Err(invalid(
            624,
            "commerce.reservation",
            "pending reservation ceiling",
        ));
    }
    book.at = closing.at;
    book.digest = record::state(book)?;
    let mut result = CommercialStepReceipt {
        opening_book,
        closing_book: book.digest,
        opening_balance,
        closing_balance: book.balance.clone(),
        charges,
        carry,
        credits,
        reservations,
        bytes: Vec::new(),
        digest: Digest32::default(),
    };
    result.bytes = record::step(&result)?;
    result.digest = Digest32::derive("FMT-GYMTRACE-1", &result.bytes);
    meter.checkpoint()?;
    Ok(Some(result))
}
