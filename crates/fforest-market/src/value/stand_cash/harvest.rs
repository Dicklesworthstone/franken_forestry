//! Stand-specific assignment over an actual mapped Sim comparison.
use super::*;
use crate::regime::rows::{Band, Column, Method, RowCheck, SearchError, Selection, StandChoice};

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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestSelection {
    pub method: Method,
    pub assignments: Vec<(StandId, RegimeId, Digest32)>,
    pub allocation: HarvestAllocation,
}

pub struct HarvestPlan {
    pub comparison: MappedComparison,
    pub independent: HarvestAllocation,
    pub all_a_feasible: bool,
    pub all_b_feasible: bool,
    pub search_nodes: u64,
    /// None means neither uniform nor mixed prescriptions can meet all rows.
    pub selected: Option<HarvestSelection>,
}

fn search_error(e: SearchError) -> DcfError {
    match e {
        SearchError::Invalid(msg) => invalid(218, msg),
        SearchError::Arithmetic(wide) => wide.into(),
        SearchError::Limit => invalid(242, "shared harvest search limit reached"),
    }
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
    let first = pairs
        .first()
        .ok_or_else(|| invalid(110, "no mapped stands"))?;
    let times = dates(first.a)?;
    if limits.products.len() > times.len() * PRODUCTS.len()
        || pairs
            .len()
            .saturating_mul(times.len() + limits.products.len())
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
    let mut work = WorkBudget::default();
    let (registry, scale) = gis_scale(&mut work)?;
    let mut choices = Vec::with_capacity(pairs.len());
    for (pair, values) in pairs.iter().zip(&comparison.stands) {
        let area = gis_weight(&registry, pair.area)?.mul(&scale, &mut work)?;
        let mut column = |path: &StandPath, arm: &StandValue| -> Result<Column, DcfError> {
            let dollars = exact_dollars(arm, &mut work)?.mul(&area, &mut work)?;
            let mut uses = Vec::with_capacity(rows.len());
            for &(_, year, product, _, _) in &rows {
                let vector = path.removals[usize::from(year)];
                let mut sum = WideFrac::integer(0);
                for (class, v) in PRODUCTS.into_iter().zip(vector.0) {
                    if v != 0. && product.is_none_or(|p| p == class) {
                        sum = sum.add(&VolumeFt3Ac(v).exact(&mut work)?, &mut work)?;
                    }
                }
                uses.push(sum.mul(&area, &mut work)?);
            }
            Ok(Column {
                id: path.column,
                value: dollars,
                uses,
            })
        };
        choices.push(StandChoice {
            stand: pair.a.belief.stand.clone(),
            alternatives: [column(pair.a, &values[0])?, column(pair.b, &values[1])?],
        });
    }
    let bands: Vec<_> = rows
        .iter()
        .map(|&(_, _, _, min, max)| Band {
            minimum: WideFrac::integer(i128::from(min)),
            maximum: WideFrac::integer(i128::from(max)),
        })
        .collect();
    let problem = Selection::new(&choices, &bands, &mut work).map_err(search_error)?;
    let mut uniform = |arm: usize| -> Result<bool, DcfError> {
        let ids: Vec<_> = choices.iter().map(|s| s.alternatives[arm].id).collect();
        Ok(problem
            .check(&ids, &mut work)
            .map_err(search_error)?
            .violations
            .is_empty())
    };
    let all_a_feasible = uniform(0)?;
    let all_b_feasible = uniform(1)?;
    let report = problem.solve(max_nodes, &mut work).map_err(search_error)?;
    let mut allocation = |check: RowCheck| -> Result<HarvestAllocation, DcfError> {
        let pv_cents = check
            .value
            .mul(&WideFrac::integer(100), &mut work)?
            .round(RoundingRule::HalfEven, &mut work)?;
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
        Ok(HarvestAllocation { pv_cents, flows })
    };
    let independent = allocation(report.independent)?;
    let selected = if let Some(best) = report.optimum {
        let assignments = pairs
            .iter()
            .zip(best.selected)
            .map(|(p, id)| {
                let arm = if p.a.column == id { p.a } else { p.b };
                (arm.belief.stand.clone(), arm.regime, id)
            })
            .collect();
        Some(HarvestSelection {
            method: best.method,
            assignments,
            allocation: allocation(best.checked)?,
        })
    } else {
        None
    };
    Ok(HarvestPlan {
        comparison,
        independent,
        all_a_feasible,
        all_b_feasible,
        search_nodes: report.visited,
        selected,
    })
}
