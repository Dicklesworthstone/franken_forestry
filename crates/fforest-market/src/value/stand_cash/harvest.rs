//! Stand-specific assignment over an actual mapped Sim comparison.
pub(super) mod price;
pub(super) mod regret;
use super::*;
use crate::regime::rows::{
    Band, Column, Method, RowCheck, SearchError, SearchReport, Selection, StandMenu,
};

/// Bounds on a product's standing removals, in solid ft³ across the property.
/// Year zero is the opening boundary, and the terminal boundary is included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProductFlow {
    pub year: u16,
    pub product: ProductClass,
    pub minimum_ft3: u64,
    pub maximum_ft3: u64,
}

/// Each scheduled date gets a separate upper limit on the sum of all six
/// products. Optional product floors and ceilings apply in addition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestLimits {
    pub annual_capacity_ft3: u64,
    pub products: Vec<ProductFlow>,
    /// Optional pairwise restrictions on the years of actual removals.
    pub separation: Vec<HarvestSeparation>,
    /// At most one required regime per stand, from its two projections.
    pub required_regimes: Vec<(StandId, RegimeId)>,
}

impl HarvestLimits {
    /// Annual and product volume rows, then two exclusions per pair.
    /// Only rows after these are affected by a change in opening cash.
    pub(super) fn physical_rows(&self, dates: usize) -> usize {
        dates
            .saturating_add(self.products.len())
            .saturating_add(self.separation.len().saturating_mul(2))
    }

    // Keep the original column identities and tie order. Restrict menus
    // before forming dated cash rows so unavoidable costs are recognized.
    fn restrict(
        &self,
        pairs: &[MappedPair<'_>],
        menus: &mut [StandMenu],
    ) -> Result<Vec<(StandId, RegimeId)>, DcfError> {
        if self.required_regimes.len() > pairs.len() {
            return Err(invalid(110, "more required regimes than stands"));
        }
        let mut required = self.required_regimes.clone();
        required.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        if required.windows(2).any(|w| w[0].0 == w[1].0) {
            return Err(invalid(110, "duplicate stand in required regimes"));
        }
        for (id, regime) in &required {
            let i = menus
                .binary_search_by(|m| m.stand.cmp(id))
                .map_err(|_| invalid(110, format!("unknown required stand {id:?}")))?;
            let pair = &pairs[i];
            let path = [pair.a, pair.b]
                .into_iter()
                .find(|s| s.regime == *regime)
                .ok_or_else(|| invalid(110, format!("required regime not offered for {id:?}")))?;
            menus[i].alternatives.retain(|c| c.id == path.column);
        }
        Ok(required)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowCheck {
    pub at: ForestTime,
    pub year: u16,
    pub product: Option<ProductClass>,
    pub minimum_ft3: u64,
    pub maximum_ft3: u64,
    pub total_ft3: WideFrac,
    pub within_limits: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestAllocation {
    pub pv_cents: i128,
    pub flows: Vec<FlowCheck>,
    pub separation: Vec<SeparationCheck>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestSelection {
    pub method: Method,
    pub assignments: Vec<(StandId, RegimeId, Digest32)>,
    pub allocation: HarvestAllocation,
}

pub struct HarvestPlan {
    pub comparison: MappedComparison,
    /// The independent optimum below already respects these requirements.
    pub required_regimes: Vec<(StandId, RegimeId)>,
    pub independent: HarvestAllocation,
    pub all_a_feasible: bool,
    pub all_b_feasible: bool,
    pub search_nodes: u64,
    /// None means neither uniform nor mixed prescriptions can meet all rows.
    pub selected: Option<HarvestSelection>,
}

pub struct FundedHarvest {
    pub plan: HarvestPlan,
    /// Present exactly when the funded problem has a winner.
    pub cash: Option<PooledCash>,
    /// The opening or a dated funding bound alone rules out every offer.
    /// Infeasibility can also arise from the combination of rows.
    pub impossible_at: Option<ForestTime>,
    /// When requested, vary only capacity. The detailed plan and cash
    /// above always describe the upper endpoint.
    pub capacity_range: Option<Vec<CapacityBand>>,
    /// Absent without a requested range or a feasible lower endpoint.
    pub capacity_upgrade: Option<CapacityUpgrade>,
    /// Mutually exclusive offers compared with keeping the base capacity.
    pub capacity_offers: Option<CapacityMenu>,
}

/// The ordinary plan always uses the declared annual limit, at no fee.
#[derive(Clone, Copy, Default)]
pub enum CapacityStudy<'a> {
    #[default]
    Fixed,
    /// Sweep from this lower endpoint up to the declared limit.
    Range(u64),
    /// Compare the declared limit with separately priced higher limits.
    Offers(&'a [CapacityOffer]),
}

/// Largest opening payment for the higher limit that preserves the
/// reserve and matches or beats the lower limit's unrounded value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapacityUpgrade {
    pub max_upfront_cents: u64,
    pub remaining_opening_cents: u64,
    pub required_cents: i128,
    pub net_gain_cents: i128,
    pub assignments: Vec<(StandId, RegimeId, Digest32)>,
}

/// Optimize the original exact objective subject to physical and dated cash
/// limits together. Search exhaustion is an error, never a certified block.
pub fn plan_funded_mapped(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    funding: PropertyFunding,
    max_nodes: u64,
) -> Result<FundedHarvest, DcfError> {
    plan_funded_range(pairs, limits, funding, None, max_nodes)
}

/// With a lower endpoint, find every funded change through the annual
/// limit. The same dated cash rows apply throughout the sweep.
pub fn plan_funded_range(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    funding: PropertyFunding,
    low: Option<u64>,
    max_nodes: u64,
) -> Result<FundedHarvest, DcfError> {
    plan_funded_study(
        pairs,
        limits,
        funding,
        low.map_or(CapacityStudy::Fixed, CapacityStudy::Range),
        max_nodes,
    )
}

/// Price the property once. Share the search limit across the base and
/// the chosen capacity study, without changing the ordinary funded plan.
pub fn plan_funded_study(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    funding: PropertyFunding,
    study: CapacityStudy<'_>,
    max_nodes: u64,
) -> Result<FundedHarvest, DcfError> {
    let solved = solve(
        pairs,
        limits,
        study,
        max_nodes,
        Previous::default(),
        Some(funding),
    )?;
    Ok(solved.into_funded(study))
}

pub struct HeldHarvest {
    pub revised_pv_cents: i128,
    pub cash: PooledCash,
}

pub struct FundedRevision {
    pub original: FundedHarvest,
    pub held: Option<HeldHarvest>,
    pub revised: FundedHarvest,
    /// Defined only when both the held and revised choices are funded.
    pub gain_cents: Option<i128>,
    /// Counterfactual in which the initial winning offer is nonrefundable.
    /// Absent when there was no offer study or no original funded choice.
    pub capacity_commitment: Option<CapacityCommitment>,
}

fn operating_rates(pairs: &[MappedPair<'_>], prices: &StockTerms) -> Vec<StandTerms> {
    pairs
        .iter()
        .map(|p| StandTerms {
            cents_per_ccf: prices.cents_per_ccf.clone(),
            thin_cents_per_acre: prices.thin_cents_per_acre,
            plant_cents_per_tree: prices.plant_cents_per_tree,
            carry: prices.carry,
            ..p.terms.clone()
        })
        .collect()
}

fn repriced<'a>(pairs: &[MappedPair<'a>], rates: &'a [StandTerms]) -> Vec<MappedPair<'a>> {
    pairs
        .iter()
        .zip(rates)
        .map(|(p, terms)| MappedPair { terms, ..*p })
        .collect()
}

/// One inclusive interval of whole-property opening cents. A blocked
/// interval has no value and no assignments, even when the best PV is zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpeningBand {
    pub first_cents: u64,
    pub last_cents: u64,
    pub pv_cents: Option<i128>,
    pub assignments: Vec<(StandId, RegimeId, Digest32)>,
}

/// Vary only opening cash from `low` through `upper.opening_cents`. If given,
/// apply the same operating quotes as replan_funded_mapped before the sweep.
/// Lowering cash can only remove competitors. Until the winner fails its
/// pre-receipt replay, neither its exact objective nor its tie order changes.
pub fn opening_bands(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    upper: PropertyFunding,
    low: u64,
    prices: Option<&StockTerms>,
    max_nodes: u64,
) -> Result<Vec<OpeningBand>, DcfError> {
    Ok(
        opening_sweep(pairs, limits, upper, low, prices, None, max_nodes)?
            .into_iter()
            .map(|band| OpeningBand {
                first_cents: band.first_cents,
                last_cents: band.last_cents,
                pv_cents: band.selected.as_ref().map(|s| s.net_pv_cents),
                assignments: band.selected.map_or_else(Vec::new, |s| s.assignments),
            })
            .collect(),
    )
}

/// A joint choice of an annual limit and stand assignments, before purchase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpeningChoice {
    pub offer: CapacityOffer,
    /// Minimum opening *before* the fee, even for a clipped interval.
    pub required_opening_cents: u64,
    pub net_pv_cents: i128,
    pub assignments: Vec<(StandId, RegimeId, Digest32)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferOpeningBand {
    pub first_cents: u64,
    pub last_cents: u64,
    pub selected: Option<OpeningChoice>,
}

/// Sweep the balance available before purchase. Holding the winner's
/// capacity and fee fixed, its treatments stay feasible down to exactly
/// the fee plus the post-payment requirement. No competitor can become
/// newly feasible as opening decreases. This includes the free base.
pub fn offer_opening_bands(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    upper: PropertyFunding,
    low: u64,
    prices: Option<&StockTerms>,
    bids: &[CapacityOffer],
    max_nodes: u64,
) -> Result<Vec<OfferOpeningBand>, DcfError> {
    opening_sweep(pairs, limits, upper, low, prices, Some(bids), max_nodes)
}

fn opening_sweep(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    upper: PropertyFunding,
    low: u64,
    prices: Option<&StockTerms>,
    bids: Option<&[CapacityOffer]>,
    mut max_nodes: u64,
) -> Result<Vec<OfferOpeningBand>, DcfError> {
    if low > upper.opening_cents {
        return Err(invalid(110, "reversed opening cash range"));
    }
    let (rates, offers);
    let pairs = if let Some(prices) = prices {
        rates = operating_rates(pairs, prices);
        offers = repriced(pairs, &rates);
        &offers[..]
    } else {
        pairs
    };
    let mut bands = Vec::new();
    let mut budget = upper;
    loop {
        if bands.len() == 256 || (bands.len() + 1).saturating_mul(pairs.len()) > 262_144 {
            return Err(invalid(
                242,
                "too many opening cash bands, narrow the range",
            ));
        }
        let study = bids.map_or(CapacityStudy::Fixed, CapacityStudy::Offers);
        let result = plan_funded_study(pairs, limits, budget, study, max_nodes)?;
        max_nodes -= result.plan.search_nodes;
        let required = |cash: PooledCash, fee: u64| {
            u64::try_from(cash.required_cents)
                .ok()
                .and_then(|n| n.checked_add(fee))
                .filter(|&n| n <= budget.opening_cents)
                .ok_or_else(|| invalid(218, "winner exceeds opening cash"))
        };
        let selected = if let Some(menu) = result.capacity_offers {
            max_nodes -= menu.upgrade_nodes;
            match menu.selected {
                None => None,
                Some(choice) => Some(OpeningChoice {
                    offer: choice.offer,
                    required_opening_cents: required(choice.cash, choice.offer.upfront_cents)?,
                    net_pv_cents: choice
                        .net_pv_cents
                        .round(RoundingRule::HalfEven, &mut WorkBudget::default())?,
                    assignments: choice.assignments,
                }),
            }
        } else {
            match (result.plan.selected, result.cash) {
                (Some(winner), Some(cash)) => Some(OpeningChoice {
                    offer: CapacityOffer {
                        annual_capacity_ft3: limits.annual_capacity_ft3,
                        upfront_cents: 0,
                    },
                    required_opening_cents: required(cash, 0)?,
                    net_pv_cents: winner.allocation.pv_cents,
                    assignments: winner.assignments,
                }),
                (None, None) => None,
                _ => return Err(invalid(218, "inconsistent funded harvest and cash replay")),
            }
        };
        let first = selected
            .as_ref()
            .map_or(low, |s| low.max(s.required_opening_cents));
        bands.push(OfferOpeningBand {
            first_cents: first,
            last_cents: budget.opening_cents,
            selected,
        });
        if first == low {
            bands.reverse();
            return Ok(bands);
        }
        budget.opening_cents = first - 1;
    }
}

/// Reprice only the operating rates covered by feedback. Use the same
/// paths, areas, stock marks, discount rates, floors and physical limits
/// throughout. The original winner may cease to be affordable.
pub fn replan_funded_mapped(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    funding: PropertyFunding,
    prices: &StockTerms,
    max_nodes: u64,
) -> Result<FundedRevision, DcfError> {
    replan_funded_range(pairs, limits, funding, prices, None, max_nodes)
}

/// Compare the original and revised funded frontiers over identical
/// capacity bounds. The held assignment is evaluated at the upper bound.
pub fn replan_funded_range(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    funding: PropertyFunding,
    prices: &StockTerms,
    low: Option<u64>,
    max_nodes: u64,
) -> Result<FundedRevision, DcfError> {
    replan_funded_study(
        pairs,
        limits,
        funding,
        prices,
        low.map_or(CapacityStudy::Fixed, CapacityStudy::Range),
        max_nodes,
    )
}

/// Apply the identical capacity study before and after operating repricing.
/// Held-plan diagnostics refer to the no-fee plan. The commitment
/// comparison separately holds the original chosen offer fixed.
pub fn replan_funded_study(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    funding: PropertyFunding,
    prices: &StockTerms,
    study: CapacityStudy<'_>,
    max_nodes: u64,
) -> Result<FundedRevision, DcfError> {
    let original = plan_funded_study(pairs, limits, funding, study, max_nodes)?;
    let rates = operating_rates(pairs, prices);
    let offers = repriced(pairs, &rates);
    let previous = Previous {
        base: original.plan.selected.as_ref(),
        choice: original
            .capacity_offers
            .as_ref()
            .and_then(|m| m.selected.as_ref()),
    };
    let mut result = solve(&offers, limits, study, max_nodes, previous, Some(funding))?;
    let held = match (previous.base, result.previous_cents) {
        (None, None) => None,
        (Some(old), Some(pv)) => Some(HeldHarvest {
            revised_pv_cents: pv,
            cash: pooled::replay(&offers, &old.assignments, funding)?,
        }),
        _ => return Err(invalid(218, "missing original assignment or held value")),
    };
    let gain_cents = if let Some(old) = held.as_ref().filter(|v| v.cash.minimum_headroom_units >= 0)
    {
        let new = result
            .plan
            .selected
            .as_ref()
            .ok_or_else(|| invalid(218, "feasible held plan lost"))?;
        Some(
            new.allocation
                .pv_cents
                .checked_sub(old.revised_pv_cents)
                .filter(|n| *n >= 0)
                .ok_or_else(|| {
                    invalid(
                        218,
                        "updated plan underperforms feasible held plan or gain overflow",
                    )
                })?,
        )
    } else {
        None
    };
    Ok(FundedRevision {
        original,
        held,
        gain_cents,
        capacity_commitment: result.commitment.take(),
        revised: result.into_funded(study),
    })
}

pub(super) fn search_error(e: SearchError) -> DcfError {
    match e {
        SearchError::Invalid(msg) => invalid(218, msg),
        SearchError::Arithmetic(wide) => wide.into(),
        SearchError::Limit => invalid(242, "shared harvest search limit reached"),
    }
}

/// A contiguous range of integer annual capacities with one winning
/// assignment. An empty assignment and absent value mark infeasibility.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacityBand {
    pub first_ft3: u64,
    pub last_ft3: u64,
    pub pv_cents: Option<i128>,
    /// Minimum opening including the floor, only for a funded winner.
    pub required_cents: Option<i128>,
    pub assignments: Vec<(StandId, RegimeId, Digest32)>,
}

/// Maximize exact pre-rounding DCF over the two projections per stand.
/// Verify both uniform plans separately. Every boundary uses its own original
/// physical removals, including zero-priced products. The area conversion
/// and rounding match compare_mapped. No mill delivery or sale is inferred.
pub fn plan_mapped(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    max_nodes: u64,
) -> Result<HarvestPlan, DcfError> {
    capacity_bands(pairs, limits, limits.annual_capacity_ft3, max_nodes).map(|(plan, _)| plan)
}

/// Solve the inclusive range from `low` to the declared annual capacity.
/// The first result is the full plan at the upper endpoint. Product limits
/// never move. A winning selection remains feasible down to the ceiling
/// of its peak withdrawal. Throughout this interval, removing competitors
/// cannot displace it, since even tie order is independent of the cap.
/// Thus each solve emits one entire band. Price the columns only once.
pub fn capacity_bands(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    low: u64,
    max_nodes: u64,
) -> Result<(HarvestPlan, Vec<CapacityBand>), DcfError> {
    let result = solve(
        pairs,
        limits,
        CapacityStudy::Range(low),
        max_nodes,
        Previous::default(),
        None,
    )?;
    Ok((result.plan, result.intervals))
}

/// Reoptimize at revised prices. Check the original assignment against
/// the same physical choices and limits and price it in the new solve.
/// The second result is its revised whole-property PV in cents, absent
/// only when neither solve has a feasible selection.
pub fn replan_mapped(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    previous: &HarvestPlan,
    max_nodes: u64,
) -> Result<(HarvestPlan, Option<i128>), DcfError> {
    let result = solve(
        pairs,
        limits,
        CapacityStudy::Fixed,
        max_nodes,
        Previous {
            base: previous.selected.as_ref(),
            choice: None,
        },
        None,
    )?;
    if result.plan.required_regimes != previous.required_regimes {
        return Err(invalid(703, "repricing changed required regimes"));
    }
    if result.plan.selected.is_some() != previous.selected.is_some() {
        return Err(invalid(703, "repricing changed harvest feasibility"));
    }
    Ok((result.plan, result.previous_cents))
}

#[derive(Default, Clone, Copy)]
struct Previous<'a> {
    base: Option<&'a HarvestSelection>,
    choice: Option<&'a CapacityChoice>,
}

struct Solved {
    plan: HarvestPlan,
    // Keep the exact base objective for decisions made before cent rounding.
    base_dollars: Option<WideFrac>,
    cash: Option<PooledCash>,
    impossible_at: Option<ForestTime>,
    intervals: Vec<CapacityBand>,
    upgrade: Option<CapacityUpgrade>,
    offers: Option<CapacityMenu>,
    commitment: Option<CapacityCommitment>,
    previous_cents: Option<i128>,
}

impl Solved {
    fn into_funded(self, study: CapacityStudy<'_>) -> FundedHarvest {
        FundedHarvest {
            plan: self.plan,
            cash: self.cash,
            impossible_at: self.impossible_at,
            capacity_range: matches!(study, CapacityStudy::Range(_)).then_some(self.intervals),
            capacity_upgrade: self.upgrade,
            capacity_offers: self.offers,
        }
    }
}

pub(super) fn assignments(
    pairs: &[MappedPair<'_>],
    selected: &[Digest32],
) -> Vec<(StandId, RegimeId, Digest32)> {
    pairs
        .iter()
        .zip(selected)
        .map(|(p, &id)| {
            let arm = if p.a.column == id { p.a } else { p.b };
            (arm.belief.stand.clone(), arm.regime, id)
        })
        .collect()
}

type FlowRow = (ForestTime, u16, Option<ProductClass>, u64, u64);

struct Matrix {
    years: usize,
    physical: usize,
    rows: Vec<FlowRow>,
    comparison: MappedComparison,
    rules: Vec<separation::Rule>,
    choices: Vec<StandMenu>,
    bands: Vec<Band>,
    required_regimes: Vec<(StandId, RegimeId)>,
    impossible_at: Option<ForestTime>,
}

fn compile_rows(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    funding: Option<PropertyFunding>,
    work: &mut WorkBudget,
) -> Result<Matrix, DcfError> {
    let first = pairs
        .first()
        .ok_or_else(|| invalid(110, "no mapped stands"))?;
    let times = dates(first.a)?;
    let physical = limits.physical_rows(times.len());
    let cash_rows = if funding.is_some() { times.len() } else { 0 };
    if limits.products.len() > times.len() * PRODUCTS.len()
        || pairs
            .len()
            .saturating_mul(physical.saturating_add(cash_rows))
            > 262_144
    {
        return Err(invalid(242, "too many harvest coefficients"));
    }
    let mut rows: Vec<_> = times
        .iter()
        .enumerate()
        .map(|(year, &at)| (at, year as u16, None, 0, limits.annual_capacity_ft3))
        .collect();
    let mut extra = limits.products.clone();
    extra.sort_by_key(|p| (p.year, PRODUCTS.iter().position(|&k| k == p.product)));
    for p in extra {
        let &at = times
            .get(usize::from(p.year))
            .ok_or_else(|| invalid(110, "product flow outside projection horizon"))?;
        if p.minimum_ft3 > p.maximum_ft3
            || rows
                .last()
                .is_some_and(|r| r.1 == p.year && r.2 == Some(p.product))
        {
            return Err(invalid(110, "reversed or duplicate product flow band"));
        }
        rows.push((at, p.year, Some(p.product), p.minimum_ft3, p.maximum_ft3));
    }
    // Reuse all shared scenario, cut, horizon, stock and cash-event checks.
    let comparison = compare_mapped(pairs)?;
    let rules = separation::ordered(pairs, &limits.separation)?;
    let (registry, scale) = gis_scale(work)?;
    let mut choices = Vec::with_capacity(pairs.len());
    for (pair, values) in pairs.iter().zip(&comparison.stands) {
        let area = gis_weight(&registry, pair.area)?.mul(&scale, work)?;
        let mut column = |path: &StandPath, arm: &StandValue| -> Result<Column, DcfError> {
            let dollars = exact_dollars(arm, work)?.mul(&area, work)?;
            let mut uses = Vec::with_capacity(physical + cash_rows);
            for &(_, year, product, _, _) in &rows {
                let vector = path.removals[usize::from(year)];
                let mut sum = WideFrac::integer(0);
                for (class, v) in PRODUCTS.into_iter().zip(vector.0) {
                    if v != 0. && product.is_none_or(|p| p == class) {
                        sum = sum.add(&VolumeFt3Ac(v).exact(work)?, work)?;
                    }
                }
                uses.push(sum.mul(&area, work)?);
            }
            uses.resize(physical, WideFrac::integer(0));
            Ok(Column {
                id: path.column,
                value: dollars,
                uses,
            })
        };
        choices.push(StandMenu {
            stand: pair.a.belief.stand.clone(),
            alternatives: vec![column(pair.a, &values[0])?, column(pair.b, &values[1])?],
        });
    }
    let mut bands: Vec<_> = rows
        .iter()
        .map(|&(_, _, _, min, max)| Band {
            minimum: WideFrac::integer(i128::from(min)),
            maximum: WideFrac::integer(i128::from(max)),
        })
        .collect();
    separation::append(pairs, &rules, &mut choices, &mut bands);
    let required_regimes = limits.restrict(pairs, &mut choices)?;
    let impossible_at = if let Some(budget) = funding {
        funded::append(pairs, &times, budget, &mut choices, &mut bands, work)?
    } else {
        None
    };
    Ok(Matrix {
        years: times.len(),
        physical,
        rows,
        comparison,
        rules,
        choices,
        bands,
        required_regimes,
        impossible_at,
    })
}

fn solve(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    study: CapacityStudy<'_>,
    max_nodes: u64,
    previous: Previous<'_>,
    funding: Option<PropertyFunding>,
) -> Result<Solved, DcfError> {
    let low = match study {
        CapacityStudy::Range(low) => low,
        _ => limits.annual_capacity_ft3,
    };
    if low > limits.annual_capacity_ft3 {
        return Err(invalid(110, "reversed harvest capacity range"));
    }
    let mut work = WorkBudget::default();
    let Matrix {
        years,
        physical,
        rows,
        comparison,
        rules,
        choices,
        mut bands,
        required_regimes,
        impossible_at,
    } = compile_rows(pairs, limits, funding, &mut work)?;
    let problem = Selection::from_menus(&choices, &bands, &mut work).map_err(search_error)?;
    let mut uniform = |arm: usize| -> Result<bool, DcfError> {
        let mut ids = Vec::with_capacity(pairs.len());
        for (pair, menu) in pairs.iter().zip(&choices) {
            let id = [pair.a, pair.b][arm].column;
            if !menu.alternatives.iter().any(|c| c.id == id) {
                return Ok(false);
            }
            ids.push(id);
        }
        Ok(problem
            .check(&ids, &mut work)
            .map_err(search_error)?
            .violations
            .is_empty())
    };
    let all_a_feasible = impossible_at.is_none() && uniform(0)?;
    let all_b_feasible = impossible_at.is_none() && uniform(1)?;
    let report = if impossible_at.is_some() {
        SearchReport {
            independent: problem.independent(&mut work).map_err(search_error)?.1,
            visited: 0,
            optimum: None,
        }
    } else {
        problem.solve(max_nodes, &mut work).map_err(search_error)?
    };
    let cents = |value: &WideFrac, work: &mut WorkBudget| -> Result<i128, DcfError> {
        Ok(value
            .mul(&WideFrac::integer(100), work)?
            .round(RoundingRule::HalfEven, work)?)
    };
    let assign = |selected: &[Digest32]| assignments(pairs, selected);
    // Check by column, stand and regime. Never add rounded per-acre
    // values or reuse an objective cached under the old price schedule.
    let prior = if let Some(old) = previous.base {
        let ids: Vec<_> = old.assignments.iter().map(|row| row.2).collect();
        let checked = problem.check(&ids, &mut work).map_err(search_error)?;
        // The held choice must still satisfy every physical row. Funding
        // violations are precisely what the repricing comparison measures.
        if checked.violations.iter().any(|&i| i < physical) || assign(&ids) != old.assignments {
            return Err(invalid(
                703,
                "previous harvest does not match these choices and limits",
            ));
        }
        Some((old, checked))
    } else {
        None
    };
    let mut intervals = Vec::new();
    let mut cash = None;
    let mut last = limits.annual_capacity_ft3;
    let mut visited = report.visited;
    // The first solve also supplies the detailed upper-endpoint report.
    let mut winner = report.optimum.as_ref().map(std::borrow::Cow::Borrowed);
    loop {
        if intervals.len() == 256 || (intervals.len() + 1) * pairs.len() > 262_144 {
            return Err(invalid(242, "too many capacity bands, narrow the range"));
        }
        let mut first = low;
        let (pv_cents, assignments) = if let Some(solution) = &winner {
            separation::verify(pairs, &rules, &solution.selected)?;
            for total in &solution.checked.totals[..years] {
                let need = u64::try_from(total.round(RoundingRule::Ceiling, &mut work)?)
                    .map_err(|_| invalid(218, "invalid peak harvest"))?;
                first = first.max(need);
            }
            (
                Some(cents(&solution.checked.value, &mut work)?),
                assign(&solution.selected),
            )
        } else {
            // No plan at this cap implies none at any tighter cap.
            (None, Vec::new())
        };
        if first > last {
            return Err(invalid(218, "selected plan exceeds capacity"));
        }
        // Replay each funded winner at the tightest cap for which we
        // claim it works. Keep only the detailed upper-endpoint trace.
        let mut required_cents = None;
        if let (Some(budget), Some(solution)) = (funding, &winner) {
            let replay = funded::verify(
                pairs,
                &assignments,
                budget,
                &bands[physical..],
                &solution.checked,
                &HarvestLimits {
                    annual_capacity_ft3: first,
                    ..limits.clone()
                },
            )?;
            required_cents = Some(replay.required_cents);
            if intervals.is_empty() {
                cash = Some(replay);
            }
        }
        intervals.push(CapacityBand {
            first_ft3: first,
            last_ft3: last,
            pv_cents,
            required_cents,
            assignments,
        });
        if first == low {
            break;
        }
        last = first - 1;
        for row in &mut bands[..years] {
            row.maximum = WideFrac::integer(i128::from(last));
        }
        let tighter = Selection::from_menus(&choices, &bands, &mut work)
            .map_err(search_error)?
            .solve(max_nodes - visited, &mut work)
            .map_err(search_error)?;
        visited += tighter.visited;
        winner = tighter.optimum.map(std::borrow::Cow::Owned);
    }
    intervals.reverse();
    // The last winner is the lower endpoint. Without that baseline
    // there is no price comparison, even if HIGH is feasible.
    let search = |budget| funded::UpgradeSearch {
        pairs,
        limits,
        rules: &rules,
        budget,
        choices: &choices,
        bands,
        nodes: max_nodes - visited,
    };
    let mut offers = None;
    let mut commitment = None;
    let upgrade = match (study, funding, winner.as_deref()) {
        (CapacityStudy::Range(_), Some(budget), Some(base)) => {
            let (Some(high), Some(trace)) = (report.optimum.as_ref(), &cash) else {
                return Err(invalid(218, "inconsistent capacity endpoints"));
            };
            Some(search(budget).price(
                &base.checked.value,
                high,
                trace.required_cents,
                &mut work,
            )?)
        }
        (CapacityStudy::Offers(menu), Some(budget), base) => {
            let (comparison, paid) = search(budget).compare(
                menu,
                base,
                impossible_at.is_some(),
                previous.choice,
                &mut work,
            )?;
            offers = Some(comparison);
            commitment = paid;
            None
        }
        _ => None,
    };
    let mut allocation = |check: RowCheck| -> Result<HarvestAllocation, DcfError> {
        let pv_cents = cents(&check.value, &mut work)?;
        let flows = rows
            .iter()
            .zip(check.totals)
            .enumerate()
            .map(
                |(i, (&(at, year, product, minimum_ft3, maximum_ft3), total_ft3))| FlowCheck {
                    at,
                    year,
                    product,
                    minimum_ft3,
                    maximum_ft3,
                    total_ft3,
                    within_limits: check.violations.binary_search(&i).is_err(),
                },
            )
            .collect();
        let separation = rules
            .iter()
            .enumerate()
            .map(|(i, rule)| {
                let start = rows.len() + 2 * i;
                SeparationCheck {
                    rule: rule.limit.clone(),
                    within_limits: (start..start + 2)
                        .all(|j| check.violations.binary_search(&j).is_err()),
                }
            })
            .collect();
        Ok(HarvestAllocation {
            pv_cents,
            flows,
            separation,
        })
    };
    let previous_cents = if let Some((old, checked)) = prior {
        let revised = allocation(checked)?;
        if revised.flows != old.allocation.flows || revised.separation != old.allocation.separation
        {
            return Err(invalid(
                703,
                "repricing changed physical harvest flows or limits",
            ));
        }
        Some(revised.pv_cents)
    } else {
        None
    };
    let independent = allocation(report.independent)?;
    let base_dollars = report
        .optimum
        .as_ref()
        .map(|best| best.checked.value.clone());
    let selected = if let Some(best) = report.optimum {
        let assignments = assign(&best.selected);
        Some(HarvestSelection {
            method: best.method,
            assignments,
            allocation: allocation(best.checked)?,
        })
    } else {
        None
    };
    Ok(Solved {
        base_dollars,
        cash,
        impossible_at,
        plan: HarvestPlan {
            comparison,
            required_regimes,
            independent,
            all_a_feasible,
            all_b_feasible,
            search_nodes: report.visited,
            selected,
        },
        intervals,
        upgrade,
        offers,
        commitment,
        previous_cents,
    })
}
