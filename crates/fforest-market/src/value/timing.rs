//! Exact contingent harvest timing on a supplied finite price law (§20.3).
//!
//! The Bellman recursion is exact on the declared, fully observed finite state
//! space. It is not an enclosure of a continuous-price process. Omitted arcs
//! mean exactly zero probability; each complete transition row must sum to one.
//! Current-state observations precede the cut/hold decision, future states do
//! not. Bare-land continuation enters only when cutting, and carry is paid at
//! year end only when holding. No biological response, calibration or authority
//! to harvest is established by this numerical boundary.

pub mod path;

use super::{
    Carry, CashBasis, ExactCashValue, LevValue, ValuationError, ValuationEvidence, evidence, record,
};
use crate::market::{
    MarketContext, NotCalibrated, WorldConditionId,
    products::{ProductError, quantity_record, same_coordinate},
};
use fforest_core::{
    canonical::{self, Canonical, Value, obj, variant},
    ids::Digest32,
    money::{
        Compounding, Money, MoneyRoundingRecord, RateClaim, Rounding, RoundingRule,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    refusal,
    units::{EvidenceClass, MeasuredQty, Ratio},
};
use std::{cmp::Ordering, collections::BTreeMap};

pub const MAX_TIMING_STATES: usize = 128;
pub const MAX_TIMING_YEARS: usize = 128;
pub const MAX_TIMING_TRANSITIONS: usize = MAX_TIMING_STATES * MAX_TIMING_STATES;
pub const MAX_TIMING_RECORD_BYTES: usize = 16 * 1024 * 1024;

/// A supplied terminal bare-land amount, or the exact output of the recurring
/// rotation kernel. The latter retains its original inputs, rate and evidence.
/// Neither variant is a confirmation-safe continuation policy credential.
#[derive(Clone, Copy, Debug)]
pub enum BareContinuation<'a> {
    Supplied(&'a Money),
    Rotation(&'a LevValue),
}

/// Common declared context. `price_per` is the physical denominator for every
/// price, e.g. one green tonne. Each yield is on `provenance.cash_basis`, e.g.
/// tonnes per the same acre that carries the bare-land value and annual carry.
/// No spatial or total/per-area conversion is inferred.
#[derive(Clone, Copy, Debug)]
pub struct TimingBasis<'a> {
    pub condition: WorldConditionId,
    pub price_per: &'a MeasuredQty,
    pub bare: BareContinuation<'a>,
    pub carry: &'a Carry,
    pub rate: &'a RateClaim,
    /// Covers the supplied yields, prices, transition law, carry and terminal
    /// assumption. References are retained, not authenticated by this kernel.
    pub provenance: &'a ValuationEvidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimingDecision {
    Cut,
    Hold,
    Either,
    ForcedCut,
}

impl TimingDecision {
    fn value(self) -> Value {
        Value::str(match self {
            Self::Cut => "Cut",
            Self::Hold => "Hold",
            Self::Either => "Either",
            Self::ForcedCut => "ForcedCut",
        })
    }
}

/// An affine conditional mean: anchor + persistence * (current - anchor).
/// Both prices share the explicit physical and monetary basis in `basis`.
/// Persistence is admitted on [0, 1]; one is a price-level martingale mean.
pub struct OneStepTimingRequest<'a> {
    pub basis: TimingBasis<'a>,
    pub yield_now: &'a MeasuredQty,
    pub yield_next: &'a MeasuredQty,
    pub current_price: &'a Money,
    pub mean_anchor: &'a Money,
    pub persistence: Ratio,
}

/// A nonnegative exact crossing price, retaining its physical denominator.
/// `cut_above` describes the sign on either side; the crossing itself is a tie.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimingThreshold {
    price: WideFrac,
    per: MeasuredQty,
    condition: WorldConditionId,
    cash_basis: CashBasis,
    template: Money,
    scale: u8,
    cut_above: bool,
}

impl TimingThreshold {
    pub fn fraction(&self) -> &WideFrac {
        &self.price
    }
    pub fn per(&self) -> &MeasuredQty {
        &self.per
    }
    pub fn world_condition(&self) -> WorldConditionId {
        self.condition
    }
    pub fn cash_basis(&self) -> &CashBasis {
        &self.cash_basis
    }
    pub fn cut_above(&self) -> bool {
        self.cut_above
    }
    pub fn round(
        &self,
        rounding: &Rounding,
        context: &MarketContext<'_>,
        work_limit: u64,
    ) -> Result<(Money, MoneyRoundingRecord), ValuationError> {
        quantity_record(&self.per, context.quantities).map_err(product_error)?;
        if context.currency_units.scale(&self.template.unit)? != self.scale {
            return Err(error(115, "threshold.scale", "accounting-unit scale changed"));
        }
        if rounding.rule != RoundingRule::HalfEven {
            return Err(error(121, "threshold.rounding", "threshold export requires HalfEven"));
        }
        Ok(Money::from_fraction(
            &self.price,
            self.template.unit.clone(),
            self.template.basis,
            Some(rounding),
            context.money_bases,
            context.currency_units,
            &mut WorkBudget::new(work_limit)?,
        )?)
    }
}

/// Exact cut/hold values and the affine difference. When `threshold` is None,
/// the affine expressions do not cross on nonnegative prices; `decision` at
/// the admitted current price applies throughout that support. Zero slope and
/// zero intercept mean `Either` everywhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneStepTiming {
    input_bytes: Vec<u8>,
    inputs: Digest32,
    condition: WorldConditionId,
    cut: ExactCashValue,
    wait: ExactCashValue,
    gain: ExactCashValue,
    decision: TimingDecision,
    threshold: Option<TimingThreshold>,
    cut_minus_wait_slope: WideFrac,
    cut_minus_wait_intercept: WideFrac,
    evidence: EvidenceClass,
    work_used: u64,
}

impl OneStepTiming {
    pub fn cut(&self) -> &ExactCashValue { &self.cut }
    pub fn wait(&self) -> &ExactCashValue { &self.wait }
    pub fn wait_gain(&self) -> &ExactCashValue { &self.gain }
    pub fn decision(&self) -> TimingDecision { self.decision }
    pub fn threshold(&self) -> Option<&TimingThreshold> { self.threshold.as_ref() }
    pub fn world_condition(&self) -> WorldConditionId { self.condition }
    pub fn calibration(&self) -> NotCalibrated { NotCalibrated }
    pub fn evidence(&self) -> &EvidenceClass { &self.evidence }
    pub fn inputs(&self) -> Digest32 { self.inputs }
    pub fn inputs_p8(&self) -> &[u8] { &self.input_bytes }
    pub fn work_used(&self) -> u64 { self.work_used }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, ValuationError> {
        bounded_record(obj([
            ("method", Value::str("exact-one-step-harvest-timing-v1")),
            ("calibration", Value::str("NotCalibrated")),
            ("inputs", self.inputs.to_value()),
            ("input_data", canonical::decode(&self.input_bytes)?),
            ("cut", record::exact_cash(&self.cut)),
            ("wait", record::exact_cash(&self.wait)),
            ("wait_gain", record::exact_cash(&self.gain)),
            ("decision", self.decision.value()),
            ("threshold", self.threshold.as_ref().map_or(Value::Null, |t| obj([
                ("price", fraction(&t.price)),
                ("cut_above", t.cut_above.to_value()),
            ]))),
            ("cut_minus_wait_slope", fraction(&self.cut_minus_wait_slope)),
            ("cut_minus_wait_intercept", fraction(&self.cut_minus_wait_intercept)),
            ("evidence", self.evidence.to_value()),
            ("work_used", self.work_used.to_value()),
        ]))
    }

    pub fn digest(&self) -> Result<Digest32, ValuationError> {
        Ok(Digest32::derive("fforest-market/value/one-step-timing-result-v1", &self.p8_bytes()?))
    }
}

/// Compute the §20.3 one-step identity and its algebraic threshold without
/// floating arithmetic or intermediate monetary rounding.
pub fn one_step_timing(
    request: &OneStepTimingRequest<'_>,
    context: &MarketContext<'_>,
    work_limit: u64,
) -> Result<OneStepTiming, ValuationError> {
    let mut work = WorkBudget::new(work_limit)?;
    let basis = admit_basis(request.basis, request.current_price, context, &mut work)?;
    let p = money_fraction(request.current_price, &basis, request.basis.rate, context, &mut work)?;
    let anchor = money_fraction(request.mean_anchor, &basis, request.basis.rate, context, &mut work)?;
    if p.is_negative() || anchor.is_negative() {
        return Err(error(210, "prices", "timing prices must be nonnegative"));
    }
    let rho = WideFrac::from_ratio(request.persistence);
    if rho.is_negative() || rho.cmp(&WideFrac::integer(1), &mut work)? == Ordering::Greater {
        return Err(error(210, "persistence", "affine persistence must lie in [0, 1]"));
    }
    let now = admit_yield(request.yield_now, request.basis.price_per, context, &mut work)?;
    let next = admit_yield(request.yield_next, request.basis.price_per, context, &mut work)?;
    let mean = anchor.add(&rho.mul(&p.sub(&anchor, &mut work)?, &mut work)?, &mut work)?;
    let cut = now.mul(&p, &mut work)?.add(&basis.bare, &mut work)?;
    let wait = next.mul(&mean, &mut work)?.add(&basis.bare, &mut work)?
        .sub(&basis.carry, &mut work)?.mul(&basis.beta, &mut work)?;
    let gain = wait.sub(&cut, &mut work)?;
    let decision = compare(&cut, &wait, &mut work)?;
    let slope = now.sub(&basis.beta.mul(&next, &mut work)?.mul(&rho, &mut work)?, &mut work)?;
    let mean_intercept = anchor.mul(&WideFrac::integer(1).sub(&rho, &mut work)?, &mut work)?;
    let intercept = basis.bare.sub(&next.mul(&mean_intercept, &mut work)?
        .add(&basis.bare, &mut work)?.sub(&basis.carry, &mut work)?
        .mul(&basis.beta, &mut work)?, &mut work)?;
    let threshold = if slope.is_zero() {
        None
    } else {
        let price = intercept.negated().div(&slope, &mut work)?;
        (!price.is_negative()).then(|| TimingThreshold {
            price,
            per: request.basis.price_per.clone(),
            condition: request.basis.condition,
            cash_basis: request.basis.provenance.cash_basis.clone(),
            template: {
                let mut template = request.current_price.clone();
                template.mantissa = 0;
                template
            },
            scale: basis.template.scale,
            cut_above: !slope.is_negative(),
        })
    };
    let input_bytes = bounded_record(obj([
        ("method", Value::str("exact-one-step-harvest-timing-v1")),
        ("basis", basis.record),
        ("yield_now", quantity_record(request.yield_now, context.quantities).map_err(product_error)?),
        ("yield_next", quantity_record(request.yield_next, context.quantities).map_err(product_error)?),
        ("current_price", request.current_price.to_value()),
        ("mean_anchor", request.mean_anchor.to_value()),
        ("persistence", request.persistence.to_value()),
    ]))?;
    Ok(OneStepTiming {
        inputs: Digest32::derive("fforest-market/value/one-step-timing-inputs-v1", &input_bytes),
        input_bytes,
        condition: request.basis.condition,
        cut: cash(&basis.template, cut),
        wait: cash(&basis.template, wait),
        gain: cash(&basis.template, gain),
        decision,
        threshold,
        cut_minus_wait_slope: slope,
        cut_minus_wait_intercept: intercept,
        evidence: basis.evidence,
        work_used: work.used(),
    })
}

/// State identity is distinct from its price: equal-price states may carry
/// different future laws. The caller declares that this state is observable at
/// decision time. The solver never sees the realized next state before acting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimingPriceState {
    pub id: Digest32,
    pub price: Money,
}

/// A positive sparse transition probability. Missing arcs are exactly zero,
/// not missing evidence. Duplicate arcs, unknown states and incomplete rows
/// refuse; weights are never normalized or supplemented with a self-loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriceTransition {
    pub from: Digest32,
    pub to: Digest32,
    pub probability: Ratio,
}

/// Supplied harvestable stock at an integer age, in the price coordinate and
/// on the common cash support/denominator. These are alternative stopping
/// ages, not sequential harvests. Cutting stops the path permanently.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimingYear {
    pub age: u16,
    pub yield_quantity: MeasuredQty,
}

pub struct FiniteHarvestTimingRequest<'a> {
    pub basis: TimingBasis<'a>,
    pub states: &'a [TimingPriceState],
    /// The same one-year transition law applies at every nonterminal age.
    pub transitions: &'a [PriceTransition],
    /// A complete consecutive age range, including forced terminal cutting.
    pub years: &'a [TimingYear],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimingCell {
    age: u16,
    state: Digest32,
    decision: TimingDecision,
    cut: ExactCashValue,
    wait: Option<ExactCashValue>,
    value: ExactCashValue,
}

impl TimingCell {
    pub fn age(&self) -> u16 { self.age }
    pub fn state(&self) -> Digest32 { self.state }
    pub fn decision(&self) -> TimingDecision { self.decision }
    pub fn cut(&self) -> &ExactCashValue { &self.cut }
    pub fn wait(&self) -> Option<&ExactCashValue> { self.wait.as_ref() }
    pub fn value(&self) -> &ExactCashValue { &self.value }
}

/// Best committed cutting age(s) chosen at the opening state, using the exact
/// same price law, yield table, support and cash assumptions as the adaptive
/// policy. `timing_gain` is adaptive value minus this strongest fixed-age
/// alternative; exact ties retain every age and are never decided by display.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedAgeChoice {
    state: Digest32,
    best_ages: Vec<u16>,
    value: ExactCashValue,
    timing_gain: ExactCashValue,
}

impl FixedAgeChoice {
    pub fn state(&self) -> Digest32 { self.state }
    pub fn best_ages(&self) -> &[u16] { &self.best_ages }
    pub fn value(&self) -> &ExactCashValue { &self.value }
    pub fn timing_gain(&self) -> &ExactCashValue { &self.timing_gain }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiniteHarvestTiming {
    input_bytes: Vec<u8>,
    inputs: Digest32,
    condition: WorldConditionId,
    cells: Vec<TimingCell>,
    fixed: Vec<FixedAgeChoice>,
    /// Exact E[P_next | state] == current price in every admitted state. This
    /// property does not turn a finite law into BD-198's NearRandomWalk process.
    price_level_martingale: bool,
    evidence: EvidenceClass,
    work_used: u64,
}

impl FiniteHarvestTiming {
    pub fn cells(&self) -> &[TimingCell] { &self.cells }
    pub fn fixed_age_choices(&self) -> &[FixedAgeChoice] { &self.fixed }
    pub fn is_price_level_martingale(&self) -> bool { self.price_level_martingale }
    pub fn world_condition(&self) -> WorldConditionId { self.condition }
    pub fn calibration(&self) -> NotCalibrated { NotCalibrated }
    pub fn evidence(&self) -> &EvidenceClass { &self.evidence }
    pub fn inputs(&self) -> Digest32 { self.inputs }
    pub fn inputs_p8(&self) -> &[u8] { &self.input_bytes }
    pub fn work_used(&self) -> u64 { self.work_used }
    pub fn cell(&self, age: u16, state: Digest32) -> Option<&TimingCell> {
        self.cells.binary_search_by_key(&(age, state), |cell| (cell.age, cell.state))
            .ok().map(|index| &self.cells[index])
    }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, ValuationError> {
        bounded_record(obj([
            ("method", Value::str("exact-finite-harvest-timing-v1")),
            ("calibration", Value::str("NotCalibrated")),
            ("scope", Value::str("declared finite state law; no continuous-grid certificate")),
            ("inputs", self.inputs.to_value()),
            ("input_data", canonical::decode(&self.input_bytes)?),
            ("cash_context", record::exact_cash(&cash(&self.cells[0].cut, WideFrac::integer(0)))),
            ("price_level_martingale", self.price_level_martingale.to_value()),
            ("cells", Value::Array(self.cells.iter().map(|cell| obj([
                ("age", cell.age.to_value()),
                ("state", cell.state.to_value()),
                ("decision", cell.decision.value()),
                ("cut", fraction(cell.cut.fraction())),
                ("wait", cell.wait.as_ref().map_or(Value::Null, |value| fraction(value.fraction()))),
                ("value", fraction(cell.value.fraction())),
            ])).collect())),
            ("best_fixed_age", Value::Array(self.fixed.iter().map(|choice| obj([
                ("state", choice.state.to_value()),
                ("ages", choice.best_ages.to_value()),
                ("value", fraction(choice.value.fraction())),
                ("timing_gain", fraction(choice.timing_gain.fraction())),
            ])).collect())),
            ("evidence", self.evidence.to_value()),
            ("work_used", self.work_used.to_value()),
        ]))
    }

    pub fn digest(&self) -> Result<Digest32, ValuationError> {
        Ok(Digest32::derive("fforest-market/value/finite-timing-result-v1", &self.p8_bytes()?))
    }
}

/// Solve V(age, state) = max(cut, beta * (E[V_next] - carry)). The last age
/// forces cutting. Sparse backward induction and forward expected prices make
/// both adaptive and best-fixed comparisons O(years * (states + transitions));
/// the solver does not enumerate price paths or optimize with future knowledge.
/// Every arithmetic operation shares one bounded exact-rational WorkBudget.
pub fn finite_harvest_timing(
    request: &FiniteHarvestTimingRequest<'_>,
    context: &MarketContext<'_>,
    work_limit: u64,
) -> Result<FiniteHarvestTiming, ValuationError> {
    let mut work = WorkBudget::new(work_limit)?;
    if request.states.is_empty() || request.years.is_empty() {
        return Err(error(110, "inputs", "at least one price state and age are required"));
    }
    if request.states.len() > MAX_TIMING_STATES || request.years.len() > MAX_TIMING_YEARS
        || request.transitions.len() > MAX_TIMING_TRANSITIONS
        || request.states.len().saturating_mul(request.years.len()) as u64 > work.limit()
    {
        return Err(error(242, "inputs", "timing state, age, transition or work bound exceeded"));
    }
    let mut states: Vec<_> = request.states.iter().collect();
    states.sort_by_key(|state| state.id);
    if states.windows(2).any(|pair| pair[0].id == pair[1].id) {
        return Err(error(218, "states", "price-state identities must be unique"));
    }
    let basis = admit_basis(request.basis, &states[0].price, context, &mut work)?;
    let indices: BTreeMap<_, _> = states.iter().enumerate().map(|(i, state)| (state.id, i)).collect();
    let mut prices = Vec::with_capacity(states.len());
    for state in &states {
        let price = money_fraction(&state.price, &basis, request.basis.rate, context, &mut work)?;
        if price.is_negative() { return Err(error(210, "prices", "timing prices must be nonnegative")); }
        prices.push(price);
    }
    let mut years: Vec<_> = request.years.iter().collect();
    years.sort_by_key(|year| year.age);
    if years.windows(2).any(|pair| pair[0].age.checked_add(1) != Some(pair[1].age)) {
        return Err(error(218, "ages", "ages must be distinct and consecutive annual periods"));
    }
    let yields = years.iter().map(|year| {
        admit_yield(&year.yield_quantity, request.basis.price_per, context, &mut work)
    }).collect::<Result<Vec<_>, _>>()?;
    let mut arcs: Vec<_> = request.transitions.iter().collect();
    arcs.sort_by_key(|arc| (arc.from, arc.to));
    if arcs.windows(2).any(|pair| (pair[0].from, pair[0].to) == (pair[1].from, pair[1].to)) {
        return Err(error(218, "transitions", "duplicate transition arc"));
    }
    let mut rows = vec![Vec::new(); states.len()];
    let mut sums = vec![WideFrac::integer(0); states.len()];
    for arc in &arcs {
        let from = *indices.get(&arc.from).ok_or_else(|| error(218, "transitions.from", "unknown source state"))?;
        let to = *indices.get(&arc.to).ok_or_else(|| error(218, "transitions.to", "unknown destination state"))?;
        if arc.probability.num() <= 0 {
            return Err(error(210, "probabilities", "sparse transition probabilities must be positive"));
        }
        let probability = WideFrac::from_ratio(arc.probability);
        sums[from] = sums[from].add(&probability, &mut work)?;
        rows[from].push((to, probability));
    }
    if sums.iter().any(|sum| *sum != WideFrac::integer(1)) {
        return Err(error(210, "probabilities", "every transition row must sum exactly to one"));
    }
    let conditional_prices = expected(&rows, &prices, &mut work)?;
    let price_level_martingale = conditional_prices == prices;

    let input_bytes = bounded_record(obj([
        ("method", Value::str("exact-finite-harvest-timing-v1")),
        ("information", Value::str("current state observed before action; future state unavailable")),
        ("basis", basis.record),
        ("states", Value::Array(states.iter().map(|state| obj([
            ("id", state.id.to_value()), ("price", state.price.to_value()),
        ])).collect())),
        ("transitions", Value::Array(arcs.iter().map(|arc| obj([
            ("from", arc.from.to_value()), ("to", arc.to.to_value()),
            ("probability", arc.probability.to_value()),
        ])).collect())),
        ("years", Value::Array(years.iter().map(|year| Ok(obj([
            ("age", year.age.to_value()),
            ("yield", quantity_record(&year.yield_quantity, context.quantities).map_err(product_error)?),
        ]))).collect::<Result<Vec<_>, ValuationError>>()?)),
    ]))?;

    let mut cells = Vec::with_capacity(states.len() * years.len());
    let mut next_values: Option<Vec<WideFrac>> = None;
    for (year, yield_) in years.iter().zip(&yields).rev() {
        let waits = next_values.as_ref().map(|next| expected(&rows, next, &mut work))
            .transpose()?;
        let mut values = Vec::with_capacity(states.len());
        for (index, state) in states.iter().enumerate() {
            let cut = yield_.mul(&prices[index], &mut work)?.add(&basis.bare, &mut work)?;
            let wait = waits.as_ref().map(|waits| waits[index].sub(&basis.carry, &mut work)?
                .mul(&basis.beta, &mut work)).transpose()?;
            let decision = match &wait {
                Some(wait) => compare(&cut, wait, &mut work)?,
                None => TimingDecision::ForcedCut,
            };
            let value = if decision == TimingDecision::Hold { wait.as_ref().unwrap().clone() } else { cut.clone() };
            values.push(value.clone());
            cells.push(TimingCell {
                age: year.age,
                state: state.id,
                decision,
                cut: cash(&basis.template, cut),
                wait: wait.map(|value| cash(&basis.template, value)),
                value: cash(&basis.template, value),
            });
        }
        next_values = Some(values);
    }
    cells.sort_by_key(|cell| (cell.age, cell.state));
    let opening_values = next_values.expect("nonempty age table");

    // E[P_t] suffices for every fixed-age policy because the supplied cut
    // reward is affine in price. This avoids O(years^2) policy re-evaluation.
    let mut means = prices.clone();
    let mut beta_power = WideFrac::integer(1);
    let mut carry_pv = WideFrac::integer(0);
    let mut best = vec![WideFrac::integer(0); states.len()];
    let mut best_ages = vec![Vec::new(); states.len()];
    for (step, (year, yield_)) in years.iter().zip(&yields).enumerate() {
        if step > 0 {
            means = if step == 1 { conditional_prices.clone() } else { expected(&rows, &means, &mut work)? };
            beta_power = beta_power.mul(&basis.beta, &mut work)?;
            carry_pv = carry_pv.add(&basis.carry.mul(&beta_power, &mut work)?, &mut work)?;
        }
        for index in 0..states.len() {
            let value = yield_.mul(&means[index], &mut work)?.add(&basis.bare, &mut work)?
                .mul(&beta_power, &mut work)?.sub(&carry_pv, &mut work)?;
            match if step == 0 { Ordering::Greater } else { value.cmp(&best[index], &mut work)? } {
                Ordering::Greater => {
                    best[index] = value;
                    best_ages[index].clear();
                    best_ages[index].push(year.age);
                }
                Ordering::Equal => best_ages[index].push(year.age),
                Ordering::Less => {}
            }
        }
    }
    let mut fixed = Vec::with_capacity(states.len());
    for (index, state) in states.iter().enumerate() {
        let gain = opening_values[index].sub(&best[index], &mut work)?;
        if gain.is_negative() {
            return Err(error(101, "fixed_comparison", "adaptive policy fell below an admissible fixed-age policy"));
        }
        fixed.push(FixedAgeChoice {
            state: state.id,
            best_ages: best_ages[index].clone(),
            value: cash(&basis.template, best[index].clone()),
            timing_gain: cash(&basis.template, gain),
        });
    }
    Ok(FiniteHarvestTiming {
        inputs: Digest32::derive("fforest-market/value/finite-timing-inputs-v1", &input_bytes),
        input_bytes,
        condition: request.basis.condition,
        cells,
        fixed,
        price_level_martingale,
        evidence: basis.evidence,
        work_used: work.used(),
    })
}

struct AdmittedBasis {
    template: ExactCashValue,
    beta: WideFrac,
    bare: WideFrac,
    carry: WideFrac,
    evidence: EvidenceClass,
    record: Value,
}

fn admit_basis(
    input: TimingBasis<'_>,
    price: &Money,
    context: &MarketContext<'_>,
    work: &mut WorkBudget,
) -> Result<AdmittedBasis, ValuationError> {
    canonical::to_bytes(input.rate)?;
    canonical::to_bytes(&input.provenance.cash_class)?;
    canonical::to_bytes(&input.provenance.rate_class)?;
    let per_record = quantity_record(input.price_per, context.quantities).map_err(product_error)?;
    if input.price_per.fraction().is_zero() {
        return Err(error(107, "price.per", "an explicit positive price denominator is required"));
    }
    if input.rate.compounding != Compounding::Annual {
        return Err(error(210, "rate", "timing steps use annual compounding"));
    }
    if price.basis != input.rate.basis {
        return Err(error(117, "rate", "price and rate economic bases differ"));
    }
    price.cmp_value(price, context.money_bases, context.currency_units)?;
    let one = WideFrac::integer(1);
    let factor = one.add(&WideFrac::from_ratio(input.rate.value), work)?;
    if factor.is_zero() || factor.is_negative() {
        return Err(error(210, "rate", "finite-horizon annual rate must exceed -100%"));
    }
    if let Some(per) = &input.provenance.cash_basis.per {
        // CashDenominator's unit admission is immutable too. Do not allow a
        // changed registry row to reinterpret the reported per-acre value.
        let current = context.quantities.bind_exact(per.quantity().value(), per.quantity().bases().clone())
            .map_err(|e| error(109, "cash.per", e.to_string()))?;
        if &current != per.quantity() {
            return Err(error(109, "cash.per", "cash denominator definition changed"));
        }
    }
    let scale = context.currency_units.scale(&price.unit)?;
    let template = ExactCashValue {
        cash_basis: input.provenance.cash_basis.clone(),
        unit: price.unit.clone(), basis: price.basis, scale, value: WideFrac::integer(0),
    };
    let mut class = input.provenance.derived_class(input.rate);
    let (bare, bare_record) = match input.bare {
        BareContinuation::Supplied(amount) => {
            check_money(amount, price, input.rate, context)?;
            (major_units(amount, scale, work)?, variant("Supplied", amount.to_value()))
        }
        BareContinuation::Rotation(value) => {
            template.compatible(value.value())?;
            if value.rate() != input.rate || value.carry() != input.carry {
                return Err(error(117, "continuation", "rotation continuation must retain the same rate and carry choice"));
            }
            class = evidence::meet(&class, value.evidence());
            (value.value().fraction().clone(), variant("Rotation", obj([
                ("digest", value.digest()?.to_value()),
                ("record", canonical::decode(&value.p8_bytes()?)?),
            ])))
        }
    };
    let carry = match input.carry {
        Carry::Excluded => WideFrac::integer(0),
        Carry::Included { annual } => {
            check_money(annual, price, input.rate, context)?;
            if annual.mantissa < 0 { return Err(error(110, "carry", "annual carry is a nonnegative cost")); }
            major_units(annual, scale, work)?
        }
    };
    let record = obj([
        ("condition", input.condition.0.to_value()),
        ("price_per", per_record),
        ("cash_support", input.provenance.cash_basis.support.to_value()),
        ("cash_per", record::denominator(&input.provenance.cash_basis.per)),
        ("accounting_unit", price.unit.to_value()),
        ("accounting_unit_scale", scale.to_value()),
        ("money_basis", context.money_bases.get(price.basis)?.to_value()),
        ("rate", input.rate.to_value()),
        ("bare", bare_record),
        ("carry", match input.carry {
            Carry::Excluded => Value::str("Excluded"),
            Carry::Included { annual } => variant("Included", obj([
                ("annual", annual.to_value()), ("timing", Value::str("EndOfYear")),
            ])),
        }),
        ("provenance", obj([
            ("cash", input.provenance.cash.digest.to_value()),
            ("cash_class", input.provenance.cash_class.to_value()),
            ("rate", input.provenance.rate.digest.to_value()),
            ("rate_class", input.provenance.rate_class.to_value()),
        ])),
    ]);
    Ok(AdmittedBasis { template, beta: one.div(&factor, work)?, bare, carry, evidence: class, record })
}

fn admit_yield(
    yield_: &MeasuredQty,
    per: &MeasuredQty,
    context: &MarketContext<'_>,
    work: &mut WorkBudget,
) -> Result<WideFrac, ValuationError> {
    same_coordinate(yield_, per, context.quantities).map_err(product_error)?;
    Ok(yield_.fraction().div(per.fraction(), work)?)
}

fn check_money(
    amount: &Money,
    template: &Money,
    rate: &RateClaim,
    context: &MarketContext<'_>,
) -> Result<(), ValuationError> {
    if amount.basis != rate.basis {
        return Err(error(117, "money.basis", "cash, prices and rate require the same economic basis"));
    }
    amount.cmp_value(template, context.money_bases, context.currency_units)?;
    Ok(())
}

fn money_fraction(
    amount: &Money,
    basis: &AdmittedBasis,
    rate: &RateClaim,
    context: &MarketContext<'_>,
    work: &mut WorkBudget,
) -> Result<WideFrac, ValuationError> {
    let template = Money::from_minor_units(0, basis.template.unit.clone(), basis.template.basis,
        context.money_bases, context.currency_units)?;
    check_money(amount, &template, rate, context)?;
    major_units(amount, basis.template.scale, work)
}

fn major_units(amount: &Money, scale: u8, work: &mut WorkBudget) -> Result<WideFrac, ValuationError> {
    Ok(WideFrac::new(WideInt::from_i128(amount.mantissa), WideInt::from_u128(10).pow(u128::from(scale), work)?, work)?)
}

fn expected(
    rows: &[Vec<(usize, WideFrac)>],
    values: &[WideFrac],
    work: &mut WorkBudget,
) -> Result<Vec<WideFrac>, ValuationError> {
    rows.iter().map(|row| {
        let mut sum = WideFrac::integer(0);
        for (to, probability) in row {
            sum = sum.add(&values[*to].mul(probability, work)?, work)?;
        }
        Ok(sum)
    }).collect()
}

fn compare(cut: &WideFrac, wait: &WideFrac, work: &mut WorkBudget) -> Result<TimingDecision, ValuationError> {
    Ok(match cut.cmp(wait, work)? {
        Ordering::Greater => TimingDecision::Cut,
        Ordering::Less => TimingDecision::Hold,
        Ordering::Equal => TimingDecision::Either,
    })
}

fn cash(template: &ExactCashValue, value: WideFrac) -> ExactCashValue {
    ExactCashValue { value, ..template.clone() }
}

fn fraction(value: &WideFrac) -> Value { canonical::hex_bytes(&value.to_bytes()) }

fn bounded_record(value: Value) -> Result<Vec<u8>, ValuationError> {
    let bytes = canonical::encode(&value)?;
    if bytes.len() > MAX_TIMING_RECORD_BYTES {
        return Err(error(242, "record", "canonical timing record exceeds its byte bound"));
    }
    Ok(bytes)
}

fn product_error(value: ProductError) -> ValuationError {
    ValuationError::new(value.code(), "value.timing.quantity", value.to_string())
}

fn error(code: u16, field: &str, detail: impl Into<String>) -> ValuationError {
    ValuationError::new(refusal::code(code), &format!("value.timing.{field}"), detail)
}
