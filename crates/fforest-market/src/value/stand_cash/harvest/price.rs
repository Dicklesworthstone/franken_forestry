//! Minimum stumpage quote that attains a whole-property value target.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HarvestPriceTarget {
    pub product: ProductClass,
    pub target_cents: i128,
    pub max_cents_per_ccf: u64,
}

#[derive(Debug, PartialEq, Eq)]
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
}

#[derive(Debug, PartialEq, Eq)]
pub struct PriceTrial {
    pub cents_per_ccf: u64,
    /// None means no schedule satisfies all supplied limits at this quote.
    pub selected: Option<PriceDecision>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PriceThreshold {
    /// First qualifying quote, absent if even the ceiling falls short.
    pub minimum: Option<PriceTrial>,
    /// One cent below the minimum, or the ceiling if no quote qualifies.
    /// Absent only when the zero quote succeeds.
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
    }))
}

/// Vary one removal price from zero through the ceiling, with all other
/// quotes, costs, closing marks and physical constraints held fixed.
/// Optional revised operating rates apply before the trial quote.
///
/// Raising the quote can only increase or preserve each schedule's
/// rounded receipts, pre-receipt balances and discounted value. A plan
/// meeting the target remains available at every higher price, even if
/// a different stand or capacity offer then wins. At most 66 solves
/// share the node budget, including all upgrade searches.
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
    let mut trial = |price: u64| -> Result<PriceTrial, DcfError> {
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
        Ok(PriceTrial {
            cents_per_ccf: price,
            selected: decision(result, &projected, limits, product)?,
        })
    };
    let meets = |t: &PriceTrial| {
        t.selected
            .as_ref()
            .is_some_and(|s| s.net_pv_floor_cents >= target.target_cents)
    };
    let mut low = trial(0)?;
    let (minimum, last_miss) = if meets(&low) {
        (Some(low), None)
    } else if target.max_cents_per_ccf == 0 {
        (None, Some(low))
    } else {
        let mut high = trial(target.max_cents_per_ccf)?;
        if meets(&high) {
            while high.cents_per_ccf - low.cents_per_ccf > 1 {
                let mid = trial(low.cents_per_ccf.midpoint(high.cents_per_ccf))?;
                if meets(&mid) { high = mid } else { low = mid }
            }
            (Some(high), Some(low))
        } else {
            (None, Some(high))
        }
    };
    Ok(PriceThreshold {
        minimum,
        last_miss,
        evaluations,
        search_nodes: max_nodes - left,
    })
}
