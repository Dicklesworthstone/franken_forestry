//! Exact choice of one of two fixed-price columns per mapped stand (§16.3).
//!
//! Callers provide additive present values and nonnegative withdrawals on
//! matching physical rows, all in a common scenario. This module has no
//! access to prices, growth, CLI state or a solver's feasibility assertions.

use fforest_core::{
    ids::{Digest32, StandId},
    money::wide::{WideError, WideFrac, WorkBudget},
};
use std::collections::BTreeSet;

/// Inclusive, exact limits on a single resource in a specified period.
/// Row order and physical units are fixed by the submitting adapter.
#[derive(Clone, Debug)]
pub struct Band {
    pub minimum: WideFrac,
    pub maximum: WideFrac,
}

#[derive(Clone, Debug)]
pub struct Column {
    pub id: Digest32,
    pub value: WideFrac,
    pub uses: Vec<WideFrac>,
}

#[derive(Clone, Debug)]
pub struct StandChoice {
    pub stand: StandId,
    pub alternatives: [Column; 2],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Method {
    Independent,
    ExactSearch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowCheck {
    pub value: WideFrac,
    pub totals: Vec<WideFrac>,
    pub violations: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Solution {
    /// One column digest per stand in canonical stand order.
    pub selected: Vec<Digest32>,
    pub checked: RowCheck,
    pub method: Method,
}

#[derive(Clone, Debug)]
pub struct SearchReport {
    /// The relaxed maximizer, including any shared rows that block it.
    pub independent: RowCheck,
    pub visited: u64,
    /// Absent only after proving no combination satisfies the supplied rows.
    pub optimum: Option<Solution>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchError {
    Invalid(&'static str),
    Limit,
    Arithmetic(WideError),
}

impl From<WideError> for SearchError {
    fn from(e: WideError) -> Self {
        Self::Arithmetic(e)
    }
}

/// Validated immutable matrix. Callers must have checked both alternatives
/// for each stand, including any required treatment or outside option.
pub struct Selection<'a> {
    choices: &'a [StandChoice],
    bands: &'a [Band],
}

impl<'a> Selection<'a> {
    pub fn new(
        choices: &'a [StandChoice],
        bands: &'a [Band],
        work: &mut WorkBudget,
    ) -> Result<Self, SearchError> {
        if choices.is_empty()
            || bands.is_empty()
            || choices.windows(2).any(|p| p[0].stand >= p[1].stand)
        {
            return Err(SearchError::Invalid(
                "expected ordered distinct stands and resource rows",
            ));
        }
        let mut seen = BTreeSet::new();
        for band in bands {
            if band.minimum.is_negative() || band.minimum.cmp(&band.maximum, work)?.is_gt() {
                return Err(SearchError::Invalid("invalid resource band"));
            }
        }
        for choice in choices {
            for column in &choice.alternatives {
                if !seen.insert(column.id)
                    || column.uses.len() != bands.len()
                    || column.uses.iter().any(WideFrac::is_negative)
                {
                    return Err(SearchError::Invalid(
                        "duplicate column or invalid resource use",
                    ));
                }
            }
        }
        Ok(Self { choices, bands })
    }

    /// Reconstruct objective and every shared row directly from the offered
    /// columns. Nothing cached by the search is accepted as a row total.
    pub fn check(
        &self,
        selected: &[Digest32],
        work: &mut WorkBudget,
    ) -> Result<RowCheck, SearchError> {
        if selected.len() != self.choices.len() {
            return Err(SearchError::Invalid("one column required per stand"));
        }
        let mut totals = vec![WideFrac::integer(0); self.bands.len()];
        let mut value = WideFrac::integer(0);
        for (choice, id) in self.choices.iter().zip(selected) {
            let column = choice
                .alternatives
                .iter()
                .find(|c| c.id == *id)
                .ok_or(SearchError::Invalid("column not offered on this stand"))?;
            value = value.add(&column.value, work)?;
            for (sum, used) in totals.iter_mut().zip(&column.uses) {
                *sum = sum.add(used, work)?;
            }
        }
        let mut violations = Vec::new();
        for (i, (total, band)) in totals.iter().zip(self.bands).enumerate() {
            if total.cmp(&band.minimum, work)?.is_lt() || total.cmp(&band.maximum, work)?.is_gt() {
                violations.push(i);
            }
        }
        Ok(RowCheck {
            value,
            totals,
            violations,
        })
    }

    /// Try the separable upper bound first. Otherwise search preferred
    /// columns first, breaking exact value ties in input arm order. A limit
    /// never returns an unchecked incumbent or implies infeasibility.
    pub fn solve(
        &self,
        max_nodes: u64,
        work: &mut WorkBudget,
    ) -> Result<SearchReport, SearchError> {
        let mut order = Vec::with_capacity(self.choices.len());
        for choice in self.choices {
            let [a, b] = &choice.alternatives;
            order.push(if a.value.cmp(&b.value, work)?.is_lt() {
                [b, a]
            } else {
                [a, b]
            });
        }
        let selected: Vec<_> = order.iter().map(|[best, _]| best.id).collect();
        let independent = self.check(&selected, work)?;
        if independent.violations.is_empty() {
            return Ok(SearchReport {
                optimum: Some(Solution {
                    selected,
                    checked: independent.clone(),
                    method: Method::Independent,
                }),
                independent,
                visited: 0,
            });
        }

        // Bound recursion and the auxiliary suffix matrix independently of
        // the node and multiword arithmetic limits.
        if order.len() > 128 || order.len().saturating_mul(self.bands.len()) > 65_536 {
            return Err(SearchError::Limit);
        }
        let mut suffix = vec![vec![WideFrac::integer(0); self.bands.len()]];
        let mut ceiling = suffix.clone();
        for [a, b] in order.iter().rev() {
            let mut lo = Vec::with_capacity(self.bands.len());
            let mut hi = Vec::with_capacity(self.bands.len());
            let k = suffix.len() - 1;
            for (j, (x, y)) in a.uses.iter().zip(&b.uses).enumerate() {
                let (small, large) = if x.cmp(y, work)?.is_gt() {
                    (y, x)
                } else {
                    (x, y)
                };
                lo.push(suffix[k][j].add(small, work)?);
                hi.push(ceiling[k][j].add(large, work)?);
            }
            suffix.push(lo);
            ceiling.push(hi);
        }
        let mut search = Search {
            problem: self,
            order,
            suffix,
            ceiling,
            path: Vec::new(),
            visited: 0,
            max_nodes,
            winner: None,
            work,
        };
        search.visit(
            &independent.value,
            &vec![WideFrac::integer(0); self.bands.len()],
        )?;
        Ok(SearchReport {
            independent,
            visited: search.visited,
            optimum: search.winner,
        })
    }
}

struct Search<'a, 'b> {
    problem: &'a Selection<'a>,
    order: Vec<[&'a Column; 2]>,
    suffix: Vec<Vec<WideFrac>>,
    ceiling: Vec<Vec<WideFrac>>,
    path: Vec<Digest32>,
    visited: u64,
    max_nodes: u64,
    winner: Option<Solution>,
    work: &'b mut WorkBudget,
}

impl Search<'_, '_> {
    fn visit(&mut self, upper: &WideFrac, totals: &[WideFrac]) -> Result<(), SearchError> {
        if self.visited >= self.max_nodes {
            return Err(SearchError::Limit);
        }
        self.visited += 1;
        if let Some(best) = &self.winner {
            if !upper.cmp(&best.checked.value, self.work)?.is_gt() {
                return Ok(());
            }
        }
        let i = self.path.len();
        let remaining = self.order.len() - i;
        for (j, (total, band)) in totals.iter().zip(self.problem.bands).enumerate() {
            if total
                .add(&self.suffix[remaining][j], self.work)?
                .cmp(&band.maximum, self.work)?
                .is_gt()
                || total
                    .add(&self.ceiling[remaining][j], self.work)?
                    .cmp(&band.minimum, self.work)?
                    .is_lt()
            {
                return Ok(());
            }
        }
        if remaining == 0 {
            let checked = self.problem.check(&self.path, self.work)?;
            if !checked.violations.is_empty() || checked.value != *upper || checked.totals != totals
            {
                return Err(SearchError::Invalid("independent plan check failed"));
            }
            self.winner = Some(Solution {
                selected: self.path.clone(),
                checked,
                method: Method::ExactSearch,
            });
            return Ok(());
        }
        let [preferred, other] = self.order[i];
        for column in [preferred, other] {
            let mut next = Vec::with_capacity(totals.len());
            for (sum, use_amount) in totals.iter().zip(&column.uses) {
                next.push(sum.add(use_amount, self.work)?);
            }
            // The unconstrained suffix is an upper bound even for negative
            // cash flows. Subtract only the loss from fixing this stand.
            let bound = if column.id == preferred.id {
                upper.clone()
            } else {
                upper.sub(&preferred.value.sub(&other.value, self.work)?, self.work)?
            };
            self.path.push(column.id);
            self.visit(&bound, &next)?;
            self.path.pop();
        }
        Ok(())
    }
}
