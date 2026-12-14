//! First-crossing clearing of two supplied piecewise-linear curves.
//!
//! Quantity knots, not prices, must increase. The scan merges both knot grids
//! and never extrapolates, assumes monotone prices, or rounds an intermediate.

use super::{
    ExactPrice, MarketContext, MarketError, MonetaryContext, NotCalibrated, PriceBasis,
    WorldConditionId, half_even,
};
use fforest_core::{
    money::wide::{WideFrac, WorkBudget},
    money::{Money, MoneyRoundingRecord, Rounding, RoundingInput, RoundingRecord},
    refusal,
    units::{ExactQty, ExactValue, MeasuredQty},
};
use std::cmp::Ordering;

/// Bound input admission and allocation independently of the arithmetic limit.
pub const MAX_CURVE_KNOTS: usize = 16_384;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurveKnot {
    quantity: MeasuredQty,
    price: Money,
}

impl CurveKnot {
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn price(&self) -> &Money {
        &self.price
    }
}

/// A fully checked curve. Every knot starts in a declared decimal quantity
/// and an admitted Money context; interpolation uses exact fractions. M1 has
/// no network discretization, haul arc, or hidden quantity step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PiecewiseCurve {
    basis: PriceBasis,
    money: MonetaryContext,
    knots: Vec<CurveKnot>,
    prices: Vec<WideFrac>,
}

impl PiecewiseCurve {
    pub fn new(
        basis: PriceBasis,
        knots: Vec<(ExactQty, Money)>,
        context: &MarketContext<'_>,
        work_limit: u64,
    ) -> Result<Self, MarketError> {
        if knots.len() > MAX_CURVE_KNOTS {
            return Err(MarketError::at(
                refusal::code(242),
                "market.curve.knots",
                "curve exceeds the bounded knot count",
            ));
        }
        if knots.len() < 2 {
            return Err(MarketError::at(
                refusal::code(218),
                "market.curve.knots",
                "a curve needs at least two quantity knots",
            ));
        }
        basis.check_registry(context.quantities)?;
        let mut work = WorkBudget::new(work_limit)?;
        let first_price = knots[0].1.clone();
        let money = MonetaryContext::new(&first_price, context)?;
        let mut admitted: Vec<CurveKnot> = Vec::with_capacity(knots.len());
        let mut prices = Vec::with_capacity(knots.len());
        for (index, (quantity, price)) in knots.into_iter().enumerate() {
            if quantity.mantissa < 0 || (index == 0 && quantity.mantissa != 0) {
                return Err(MarketError::at(
                    refusal::code(210),
                    "market.curve.quantity",
                    "quantity support must start at zero and remain nonnegative",
                ));
            }
            let quantity = basis.quantity(quantity, context.quantities, &mut work)?;
            if let Some(previous) = admitted.last()
                && previous
                    .quantity
                    .fraction()
                    .cmp(quantity.fraction(), &mut work)?
                    != Ordering::Less
            {
                return Err(MarketError::at(
                    refusal::code(218),
                    "market.curve.quantity",
                    "quantity knots must be strictly increasing",
                ));
            }
            // Check every price, including zero and knots beyond an apparent
            // early equilibrium. No branch can hide a malformed later knot.
            price.cmp_value(&first_price, context.money_bases, context.currency_units)?;
            prices.push(money.major_units(&price, &mut work)?);
            admitted.push(CurveKnot { quantity, price });
        }
        Ok(Self {
            basis,
            money,
            knots: admitted,
            prices,
        })
    }

    pub fn price_basis(&self) -> &PriceBasis {
        &self.basis
    }
    pub fn knots(&self) -> &[CurveKnot] {
        &self.knots
    }

    fn check_context(&self, context: &MarketContext<'_>) -> Result<(), MarketError> {
        self.basis.check_registry(context.quantities)?;
        self.money.check_current(context)
    }

    fn at_segment(
        &self,
        segment: usize,
        q: &WideFrac,
        work: &mut WorkBudget,
    ) -> Result<WideFrac, MarketError> {
        let left = self.knots[segment].quantity.fraction();
        let right = self.knots[segment + 1].quantity.fraction();
        if q == left {
            return Ok(self.prices[segment].clone());
        }
        if q == right {
            return Ok(self.prices[segment + 1].clone());
        }
        let fraction = q.sub(left, work)?.div(&right.sub(left, work)?, work)?;
        Ok(self.prices[segment].add(
            &self.prices[segment + 1]
                .sub(&self.prices[segment], work)?
                .mul(&fraction, work)?,
            work,
        )?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum ClearOutcome {
    Cleared {
        q: MeasuredQty,
        p: ExactPrice,
    },
    NoTrade {
        band: (ExactPrice, ExactPrice),
    },
    CapacityBound {
        q_max: MeasuredQty,
        band: (ExactPrice, ExactPrice),
    },
}

/// Immutable result plus the complete supplied curves. A mathematical
/// crossing is a scenario response, not observed trade or an executable quote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClearResult {
    condition: WorldConditionId,
    calibration: NotCalibrated,
    supply: PiecewiseCurve,
    demand: PiecewiseCurve,
    capacity: Option<MeasuredQty>,
    outcome: ClearOutcome,
    work_used: u64,
}

impl ClearResult {
    pub fn world_condition(&self) -> WorldConditionId {
        self.condition
    }
    pub fn calibration(&self) -> &NotCalibrated {
        &self.calibration
    }
    pub fn outcome(&self) -> &ClearOutcome {
        &self.outcome
    }
    pub fn supply(&self) -> &PiecewiseCurve {
        &self.supply
    }
    pub fn demand(&self) -> &PiecewiseCurve {
        &self.demand
    }
    /// External quantity limit, even when the curves cross before it binds.
    pub fn capacity(&self) -> Option<&MeasuredQty> {
        self.capacity.as_ref()
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }

    /// Export each exact output once, at explicit HalfEven quantity and money
    /// scales. The original exact result remains attached. Rounded bands are
    /// presentation values; their attached exact endpoints define the bounds.
    pub fn to_exact(
        &self,
        quantity_rounding: &Rounding,
        price_rounding: &Rounding,
        context: &MarketContext<'_>,
        work_limit: u64,
    ) -> Result<ClearExport, MarketError> {
        half_even(quantity_rounding, "market.quantity.rounding")?;
        half_even(price_rounding, "market.price.rounding")?;
        let mut work = WorkBudget::new(work_limit)?;
        let mut quantity_record = None;
        let mut price_records = Vec::new();
        let outcome = match &self.outcome {
            ClearOutcome::Cleared { q, p } => {
                let (q, record) = export_quantity(q, quantity_rounding, context, &mut work)?;
                quantity_record = Some(record);
                let (p, record) = p.round_with(price_rounding, context, &mut work)?;
                price_records.push(record);
                RoundedClearOutcome::Cleared { q, p }
            }
            ClearOutcome::NoTrade { band: (lo, hi) } => {
                let (lo, lo_record) = lo.round_with(price_rounding, context, &mut work)?;
                let (hi, hi_record) = hi.round_with(price_rounding, context, &mut work)?;
                price_records.extend([lo_record, hi_record]);
                RoundedClearOutcome::NoTrade { band: (lo, hi) }
            }
            ClearOutcome::CapacityBound {
                q_max,
                band: (lo, hi),
            } => {
                let (q_max, record) =
                    export_quantity(q_max, quantity_rounding, context, &mut work)?;
                quantity_record = Some(record);
                let (lo, lo_record) = lo.round_with(price_rounding, context, &mut work)?;
                let (hi, hi_record) = hi.round_with(price_rounding, context, &mut work)?;
                price_records.extend([lo_record, hi_record]);
                RoundedClearOutcome::CapacityBound {
                    q_max,
                    band: (lo, hi),
                }
            }
        };
        Ok(ClearExport {
            unrounded: self.clone(),
            outcome,
            quantity_rounding: quantity_record,
            price_rounding: price_records,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoundedClearOutcome {
    Cleared {
        q: ExactValue,
        p: Money,
    },
    NoTrade {
        band: (Money, Money),
    },
    CapacityBound {
        q_max: ExactValue,
        band: (Money, Money),
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClearExport {
    unrounded: ClearResult,
    outcome: RoundedClearOutcome,
    quantity_rounding: Option<RoundingRecord>,
    price_rounding: Vec<MoneyRoundingRecord>,
}

impl ClearExport {
    pub fn unrounded(&self) -> &ClearResult {
        &self.unrounded
    }
    pub fn outcome(&self) -> &RoundedClearOutcome {
        &self.outcome
    }
    pub fn quantity_rounding(&self) -> Option<&RoundingRecord> {
        self.quantity_rounding.as_ref()
    }
    /// One record for a crossing price; lower then upper for a price band.
    pub fn price_rounding(&self) -> &[MoneyRoundingRecord] {
        &self.price_rounding
    }
}

fn export_quantity(
    quantity: &MeasuredQty,
    rounding: &Rounding,
    context: &MarketContext<'_>,
    work: &mut WorkBudget,
) -> Result<(ExactValue, RoundingRecord), MarketError> {
    let (output, _) =
        quantity.to_exact(rounding.scale, Some(rounding), context.quantities, work)?;
    // Record the selected exact fraction even when it already fits the scale.
    // Core performs the one rounding operation; this only records its inputs.
    let record = RoundingRecord {
        site: rounding.site.clone(),
        rule: rounding.rule,
        scale: rounding.scale,
        input: RoundingInput::Fraction(quantity.fraction().to_bytes()),
        output: output.value(),
    };
    Ok((output, record))
}

fn price(curve: &PiecewiseCurve, condition: WorldConditionId, value: WideFrac) -> ExactPrice {
    ExactPrice {
        condition,
        calibration: NotCalibrated,
        price_basis: curve.basis.clone(),
        money: curve.money.clone(),
        value,
    }
}

fn result(
    supply: &PiecewiseCurve,
    demand: &PiecewiseCurve,
    capacity: Option<&MeasuredQty>,
    condition: WorldConditionId,
    outcome: ClearOutcome,
    work: &WorkBudget,
) -> ClearResult {
    ClearResult {
        condition,
        calibration: NotCalibrated,
        supply: supply.clone(),
        demand: demand.clone(),
        capacity: capacity.cloned(),
        outcome,
        work_used: work.used(),
    }
}

/// Scan the common quantity domain in exact arithmetic. S(0) > D(0) gives
/// NoTrade even if a later crossing exists. Otherwise the first crossing wins;
/// equality over an interval selects its least quantity. With no crossing,
/// the shorter curve's final quantity is the binding capacity.
pub fn partial_eq(
    supply: &PiecewiseCurve,
    demand: &PiecewiseCurve,
    condition: WorldConditionId,
    context: &MarketContext<'_>,
    work_limit: u64,
) -> Result<ClearResult, MarketError> {
    scan(supply, demand, None, condition, context, work_limit)
}

/// Intersect the original curves with an additional physical ceiling, such
/// as the output of truck_capacity. It limits the quantity domain without
/// moving either curve's knots. Equality at the limit is still a crossing.
pub fn partial_eq_with_capacity(
    supply: &PiecewiseCurve,
    demand: &PiecewiseCurve,
    capacity: &MeasuredQty,
    condition: WorldConditionId,
    context: &MarketContext<'_>,
    work_limit: u64,
) -> Result<ClearResult, MarketError> {
    scan(
        supply,
        demand,
        Some(capacity),
        condition,
        context,
        work_limit,
    )
}

fn scan(
    supply: &PiecewiseCurve,
    demand: &PiecewiseCurve,
    capacity: Option<&MeasuredQty>,
    condition: WorldConditionId,
    context: &MarketContext<'_>,
    work_limit: u64,
) -> Result<ClearResult, MarketError> {
    supply.check_context(context)?;
    demand.check_context(context)?;
    supply.basis.compatible(&demand.basis)?;
    supply.money.compatible(&demand.money)?;
    let mut work = WorkBudget::new(work_limit)?;
    if let Some(limit) = capacity {
        if limit.fraction().is_negative() {
            return Err(MarketError::at(
                refusal::code(210),
                "market.capacity",
                "external quantity limit must be nonnegative",
            ));
        }
        if limit.has_binary64_origin() {
            return Err(MarketError::at(
                refusal::code(121),
                "market.capacity",
                "export the physical limit to an exact quantity first",
            ));
        }
        let admitted = supply
            .basis
            .fraction_quantity(limit.fraction().clone(), context.quantities)?;
        if limit != &admitted {
            return Err(MarketError::at(
                refusal::code(109),
                "market.capacity",
                "external quantity limit must use the complete curve coordinate",
            ));
        }
    }
    let mut left = WideFrac::integer(0);
    let mut supply_left = supply.prices[0].clone();
    let demand_left = demand.prices[0].clone();
    let mut gap = supply_left.sub(&demand_left, &mut work)?;
    if !gap.is_zero() && !gap.is_negative() {
        return Ok(result(
            supply,
            demand,
            capacity,
            condition,
            ClearOutcome::NoTrade {
                band: (
                    price(supply, condition, demand_left),
                    price(supply, condition, supply_left),
                ),
            },
            &work,
        ));
    }
    if gap.is_zero() {
        return Ok(result(
            supply,
            demand,
            capacity,
            condition,
            ClearOutcome::Cleared {
                q: supply.basis.fraction_quantity(left, context.quantities)?,
                p: price(supply, condition, supply_left),
            },
            &work,
        ));
    }
    let supply_max = supply
        .knots
        .last()
        .expect("checked curve")
        .quantity
        .fraction();
    let demand_max = demand
        .knots
        .last()
        .expect("checked curve")
        .quantity
        .fraction();
    let mut q_max = if supply_max.cmp(demand_max, &mut work)? == Ordering::Greater {
        demand_max
    } else {
        supply_max
    };
    if let Some(limit) = capacity
        && limit.fraction().cmp(q_max, &mut work)?.is_lt()
    {
        q_max = limit.fraction();
    }
    let mut si = 0;
    let mut di = 0;
    loop {
        let supply_next = supply.knots[si + 1].quantity.fraction();
        let demand_next = demand.knots[di + 1].quantity.fraction();
        let mut right = if supply_next.cmp(demand_next, &mut work)? == Ordering::Greater {
            demand_next
        } else {
            supply_next
        };
        if capacity.is_some() && right.cmp(q_max, &mut work)?.is_gt() {
            right = q_max;
        }
        let supply_right = supply.at_segment(si, right, &mut work)?;
        let demand_right = demand.at_segment(di, right, &mut work)?;
        let next_gap = supply_right.sub(&demand_right, &mut work)?;
        if !next_gap.is_negative() {
            // The previous gap is strictly negative. The ratio is in (0,1],
            // and its denominator cannot vanish, including on a tied segment.
            let fraction = gap
                .negated()
                .div(&next_gap.sub(&gap, &mut work)?, &mut work)?;
            let q = left.add(
                &right.sub(&left, &mut work)?.mul(&fraction, &mut work)?,
                &mut work,
            )?;
            let p = supply_left.add(
                &supply_right
                    .sub(&supply_left, &mut work)?
                    .mul(&fraction, &mut work)?,
                &mut work,
            )?;
            return Ok(result(
                supply,
                demand,
                capacity,
                condition,
                ClearOutcome::Cleared {
                    q: supply.basis.fraction_quantity(q, context.quantities)?,
                    p: price(supply, condition, p),
                },
                &work,
            ));
        }
        if right == q_max {
            return Ok(result(
                supply,
                demand,
                capacity,
                condition,
                ClearOutcome::CapacityBound {
                    q_max: supply
                        .basis
                        .fraction_quantity(right.clone(), context.quantities)?,
                    band: (
                        price(supply, condition, supply_right),
                        price(supply, condition, demand_right),
                    ),
                },
                &work,
            ));
        }
        left = right.clone();
        supply_left = supply_right;
        gap = next_gap;
        if right == supply_next {
            si += 1;
        }
        if right == demand_next {
            di += 1;
        }
    }
}
