//! Minimum stumpage quote that attains a whole-property value target.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HarvestPriceGoal {
    AtLeastCents(i128),
    /// Strictly exceed the best feasible plan removing none of this product.
    BeatRetention,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HarvestPriceTarget {
    pub product: ProductClass,
    pub goal: HarvestPriceGoal,
    pub max_cents_per_ccf: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriceDecision {
    pub offer: CapacityOffer,
    pub assignments: Vec<(StandId, RegimeId, Digest32)>,
    pub removes_product: bool,
    /// Includes any upfront fee. Absent for a physical-only comparison.
    pub required_opening_cents: Option<i128>,
    pub net_pv_cents: i128,
    /// Compare the floor with a whole-cent target, even when the displayed
    /// PV rounds up to the requested amount.
    pub net_pv_floor_cents: i128,
    pub exact_net_pv_cents: WideFrac,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PriceTrial {
    pub cents_per_ccf: u64,
    pub meets_goal: bool,
    /// Round once after subtracting the exact value of retaining the product.
    pub gain_vs_retention_cents: Option<i128>,
    /// None means no schedule satisfies all supplied limits at this quote.
    pub selected: Option<PriceDecision>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PriceThreshold {
    /// With BeatRetention, absence means there was no feasible alternative
    /// without the product, so neither boundary price can be reported.
    pub retention: Option<PriceDecision>,
    /// First qualifying quote, absent if even the ceiling falls short.
    pub minimum: Option<PriceTrial>,
    /// One cent below the minimum, or the ceiling if no quote qualifies.
    /// Absent for a qualifying zero quote or missing retention alternative.
    pub last_miss: Option<PriceTrial>,
    pub evaluations: u32,
    pub search_nodes: u64,
}

fn decision(
    result: Solved,
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    product: usize,
) -> Result<Option<PriceDecision>, DcfError> {
    let mut work = WorkBudget::default();
    let (offer, assignments, net, required) = if let Some(menu) = result.offers {
        let Some(best) = menu.selected else {
            return Ok(None);
        };
        let required = best
            .cash
            .required_cents
            .checked_add(i128::from(best.offer.upfront_cents))
            .ok_or_else(|| invalid(218, "required opening plus capacity fee overflows"))?;
        (
            best.offer,
            best.assignments,
            best.net_pv_cents,
            Some(required),
        )
    } else {
        let Some(best) = result.plan.selected else {
            return Ok(None);
        };
        let net = result
            .base_dollars
            .ok_or_else(|| invalid(218, "missing selected property value"))?
            .mul(&WideFrac::integer(100), &mut work)?;
        let offer = CapacityOffer {
            annual_capacity_ft3: limits.annual_capacity_ft3,
            upfront_cents: 0,
        };
        (
            offer,
            best.assignments,
            net,
            result.cash.map(|cash| cash.required_cents),
        )
    };
    let removes_product = pairs.iter().zip(&assignments).any(|(p, choice)| {
        let path = if p.a.column == choice.2 { p.a } else { p.b };
        path.removals.iter().any(|v| v.0[product] > 0.)
    });
    Ok(Some(PriceDecision {
        offer,
        assignments,
        removes_product,
        required_opening_cents: required,
        net_pv_cents: net.round(RoundingRule::HalfEven, &mut work)?,
        net_pv_floor_cents: net.round(RoundingRule::Floor, &mut work)?,
        exact_net_pv_cents: net,
    }))
}

// The caller has validated the original limits. Zero is stronger than
// each existing ceiling, but can never override a positive floor.
fn retention_limits(
    limits: &HarvestLimits,
    product: ProductClass,
    horizon: u16,
) -> Option<HarvestLimits> {
    if limits
        .products
        .iter()
        .any(|p| p.product == product && p.minimum_ft3 > 0)
    {
        return None;
    }
    let mut keep = limits.clone();
    keep.products.retain(|p| p.product != product);
    keep.products.extend((0..=horizon).map(|year| ProductFlow {
        year,
        product,
        minimum_ft3: 0,
        maximum_ft3: 0,
    }));
    Some(keep)
}

fn compare(
    cents_per_ccf: u64,
    selected: Option<PriceDecision>,
    goal: HarvestPriceGoal,
    retained: Option<&PriceDecision>,
) -> Result<PriceTrial, DcfError> {
    let mut gain = None;
    let meets_goal = match (goal, &selected) {
        (HarvestPriceGoal::AtLeastCents(target), plan) => plan
            .as_ref()
            .is_some_and(|p| p.net_pv_floor_cents >= target),
        (HarvestPriceGoal::BeatRetention, Some(plan)) => {
            let reference = retained.ok_or_else(|| invalid(218, "missing retention plan"))?;
            let mut work = WorkBudget::default();
            let delta = plan
                .exact_net_pv_cents
                .sub(&reference.exact_net_pv_cents, &mut work)?;
            let better = delta.cmp(&WideFrac::integer(0), &mut work)?.is_gt();
            if delta.is_negative() || (better && !plan.removes_product) {
                return Err(invalid(218, "inconsistent retention comparison"));
            }
            gain = Some(delta.round(RoundingRule::HalfEven, &mut work)?);
            better
        }
        (HarvestPriceGoal::BeatRetention, None) => {
            return Err(invalid(218, "lost feasible retention alternative"));
        }
    };
    Ok(PriceTrial {
        cents_per_ccf,
        selected,
        meets_goal,
        gain_vs_retention_cents: gain,
    })
}

/// Vary one removal price from zero through the ceiling, with all other
/// quotes, costs, closing marks and physical constraints held fixed.
/// Optional revised operating rates apply before the trial quote.
///
/// Raising the quote can only increase or preserve each schedule's
/// rounded receipts, pre-receipt balances and discounted value. A plan
/// meeting the target remains available at every higher price, even if
/// a different stand or capacity offer then wins. The value of a plan
/// retaining all of this product is independent of the removal quote.
/// At most 66 prices plus one optional retention solve share the node
/// budget, including all upgrade searches.
pub fn price_for_pv(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    funding: Option<PropertyFunding>,
    offers: &[CapacityOffer],
    target: HarvestPriceTarget,
    revised: Option<&StockTerms>,
    max_nodes: u64,
) -> Result<PriceThreshold, DcfError> {
    let study = if offers.is_empty() {
        CapacityStudy::Fixed
    } else if funding.is_some() {
        CapacityStudy::Offers(offers)
    } else {
        return Err(invalid(110, "capacity offers require property funding"));
    };
    // A trial must never repair a missing, duplicate or inconsistent
    // original quote. This includes products absent from the winning path.
    compare_mapped(pairs)?;
    let missing = || {
        invalid(
            110,
            format!("missing removal quote for {:?}", target.product),
        )
    };
    let product = PRODUCTS
        .iter()
        .position(|&p| p == target.product)
        .ok_or_else(missing)?;
    if !pairs[0]
        .terms
        .cents_per_ccf
        .iter()
        .any(|q| q.0 == target.product)
    {
        return Err(missing());
    }
    let mut rates: Vec<_> = if let Some(prices) = revised {
        operating_rates(pairs, prices)
    } else {
        pairs.iter().map(|p| p.terms.clone()).collect()
    };
    let mut left = max_nodes;
    let mut evaluations = 0;
    let mut evaluate =
        |price: u64, limits: &HarvestLimits| -> Result<Option<PriceDecision>, DcfError> {
            for terms in &mut rates {
                let quote = terms
                    .cents_per_ccf
                    .iter_mut()
                    .find(|q| q.0 == target.product)
                    .ok_or_else(missing)?;
                quote.1 = price;
            }
            let projected = repriced(pairs, &rates);
            let result = solve(
                &projected,
                limits,
                study,
                left,
                Previous::default(),
                funding,
            )?;
            left -= result.plan.search_nodes;
            if let Some(menu) = &result.offers {
                left -= menu.upgrade_nodes;
            }
            evaluations += 1;
            decision(result, &projected, limits, product)
        };
    let zero = evaluate(0, limits)?;
    let retention = if target.goal == HarvestPriceGoal::BeatRetention {
        // When the unrestricted optimum already retains the product it
        // also maximizes the constrained problem. Otherwise reoptimize.
        let baseline = match &zero {
            None => None,
            Some(plan) if !plan.removes_product => Some(plan.clone()),
            Some(_) => match retention_limits(limits, target.product, pairs[0].a.horizon_years) {
                None => None,
                Some(keep) => evaluate(0, &keep)?,
            },
        };
        if baseline.is_none() {
            return Ok(PriceThreshold {
                retention: None,
                minimum: None,
                last_miss: None,
                evaluations,
                search_nodes: max_nodes - left,
            });
        }
        baseline
    } else {
        None
    };
    let mut trial = |price| {
        compare(
            price,
            evaluate(price, limits)?,
            target.goal,
            retention.as_ref(),
        )
    };
    let mut low = compare(0, zero, target.goal, retention.as_ref())?;
    let (minimum, last_miss) = if low.meets_goal {
        (Some(low), None)
    } else if target.max_cents_per_ccf == 0 {
        (None, Some(low))
    } else {
        let mut high = trial(target.max_cents_per_ccf)?;
        if high.meets_goal {
            while high.cents_per_ccf - low.cents_per_ccf > 1 {
                let mid = trial(low.cents_per_ccf.midpoint(high.cents_per_ccf))?;
                if mid.meets_goal {
                    high = mid
                } else {
                    low = mid
                }
            }
            (Some(high), Some(low))
        } else {
            (None, Some(high))
        }
    };
    Ok(PriceThreshold {
        retention,
        minimum,
        last_miss,
        evaluations,
        search_nodes: max_nodes - left,
    })
}
