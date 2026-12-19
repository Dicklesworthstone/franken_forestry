//! Exact choice of one fixed-price column per mapped stand (§16.3).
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

/// Every executable prescription offered on a stand. A singleton can
/// represent a required compliance action. Empty menus are refused, and no
/// hold or other outside option is invented by the optimizer.
#[derive(Clone, Debug)]
pub struct StandMenu {
    pub stand: StandId,
    pub alternatives: Vec<Column>,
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

/// Validated immutable matrix. Callers must have checked every alternative
/// for each stand, including any required treatment or outside option.
pub struct Selection<'a> {
    choices: Choices<'a>,
    bands: &'a [Band],
}

// Borrow both input shapes without copying their potentially large exact
// coefficients, or maintaining a second search implementation for pairs.
#[derive(Clone, Copy)]
enum Choices<'a> {
    Pairs(&'a [StandChoice]),
    Menus(&'a [StandMenu]),
}

impl<'a> Choices<'a> {
    fn len(self) -> usize {
        match self {
            Self::Pairs(choices) => choices.len(),
            Self::Menus(choices) => choices.len(),
        }
    }

    fn iter(self) -> impl ExactSizeIterator<Item = (&'a StandId, &'a [Column])> {
        (0..self.len()).map(move |i| match self {
            Self::Pairs(choices) => (&choices[i].stand, choices[i].alternatives.as_slice()),
            Self::Menus(choices) => (&choices[i].stand, choices[i].alternatives.as_slice()),
        })
    }
}

impl<'a> Selection<'a> {
    /// Compatibility entry point for a two-prescription comparison.
    pub fn new(
        choices: &'a [StandChoice],
        bands: &'a [Band],
        work: &mut WorkBudget,
    ) -> Result<Self, SearchError> {
        Self::validate(Choices::Pairs(choices), bands, work)
    }

    /// Select from a different, nonempty set of prescriptions on each
    /// stand. Offered order resolves equal values, independent of row caps.
    pub fn from_menus(
        choices: &'a [StandMenu],
        bands: &'a [Band],
        work: &mut WorkBudget,
    ) -> Result<Self, SearchError> {
        Self::validate(Choices::Menus(choices), bands, work)
    }

    fn validate(
        choices: Choices<'a>,
        bands: &'a [Band],
        work: &mut WorkBudget,
    ) -> Result<Self, SearchError> {
        if choices.len() == 0 || bands.is_empty() {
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
        let mut previous = None;
        for (stand, alternatives) in choices.iter() {
            if previous.is_some_and(|prev| prev >= stand) {
                return Err(SearchError::Invalid(
                    "expected ordered distinct stands and resource rows",
                ));
            }
            previous = Some(stand);
            if alternatives.is_empty() {
                return Err(SearchError::Invalid(
                    "at least one column required per stand",
                ));
            }
            for column in alternatives {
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
        for ((_, alternatives), id) in self.choices.iter().zip(selected) {
            let column = alternatives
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

    /// The adapter can still report the relaxed value and physical totals
    /// when a separate funding bound already rules out every assignment.
    pub(crate) fn independent(
        &self,
        work: &mut WorkBudget,
    ) -> Result<(Vec<Digest32>, RowCheck), SearchError> {
        let mut selected = Vec::with_capacity(self.choices.len());
        for (_, alternatives) in self.choices.iter() {
            let mut best = &alternatives[0];
            for column in &alternatives[1..] {
                if column.value.cmp(&best.value, work)?.is_gt() {
                    best = column;
                }
            }
            selected.push(best.id);
        }
        let independent = self.check(&selected, work)?;
        Ok((selected, independent))
    }

    /// Try the separable upper bound first. Otherwise search preferred
    /// columns first, breaking exact value ties in offered order. Complete
    /// plan ties favor the first differing stand's ranked prescription.
    /// This priority is fixed before applying the resource limits.
    ///
    /// A coupled search accepts at most 128 stands, 65,536 offered columns
    /// and 65,536 stand-row terms, as well as the caller's node and arithmetic
    /// budgets. A limit never returns an incumbent or implies infeasibility.
    pub fn solve(
        &self,
        max_nodes: u64,
        work: &mut WorkBudget,
    ) -> Result<SearchReport, SearchError> {
        // Only a linear scan is needed for the common separable case. Do
        // not sort whole menus or allocate a suffix matrix unless a row
        // actually couples the independently preferred prescriptions.
        let (selected, independent) = self.independent(work)?;
        self.optimize(selected, independent, None, max_nodes, work)
    }

    /// Minimize the larger of two shifted loss totals. The adapter places
    /// nonnegative losses in the last two rows. The ordinary column value
    /// determines traversal and tie order only. A feasible independent
    /// choice proves optimality only if it incurs no loss in either row.
    pub(crate) fn minimize_peak(
        &self,
        offsets: [WideFrac; 2],
        max_nodes: u64,
        work: &mut WorkBudget,
    ) -> Result<SearchReport, SearchError> {
        if self.bands.len() < 2 {
            return Err(SearchError::Invalid("expected two loss rows"));
        }
        let (selected, independent) = self.independent(work)?;
        self.optimize(selected, independent, Some(offsets), max_nodes, work)
    }

    fn optimize(
        &self,
        selected: Vec<Digest32>,
        independent: RowCheck,
        offsets: Option<[WideFrac; 2]>,
        max_nodes: u64,
        work: &mut WorkBudget,
    ) -> Result<SearchReport, SearchError> {
        if independent.violations.is_empty()
            && (offsets.is_none()
                || independent
                    .totals
                    .iter()
                    .rev()
                    .take(2)
                    .all(|v| v == &WideFrac::integer(0)))
        {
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
        let count = self
            .choices
            .iter()
            .try_fold(0_usize, |n, (_, alternatives)| {
                n.checked_add(alternatives.len())
            })
            .ok_or(SearchError::Limit)?;
        if self.choices.len() > 128
            || self.choices.len().saturating_mul(self.bands.len()) > 65_536
            || count > 65_536
        {
            return Err(SearchError::Limit);
        }
        let order = self
            .choices
            .iter()
            .map(|(_, alternatives)| rank_columns(alternatives, work))
            .collect::<Result<Vec<_>, _>>()?;
        let mut suffix = vec![vec![WideFrac::integer(0); self.bands.len()]];
        let mut ceiling = suffix.clone();
        for alternatives in order.iter().rev() {
            let mut lo = Vec::with_capacity(self.bands.len());
            let mut hi = Vec::with_capacity(self.bands.len());
            let k = suffix.len() - 1;
            for j in 0..self.bands.len() {
                let mut small = &alternatives[0].uses[j];
                let mut large = small;
                for column in &alternatives[1..] {
                    let used = &column.uses[j];
                    if used.cmp(small, work)?.is_lt() {
                        small = used;
                    } else if used.cmp(large, work)?.is_gt() {
                        large = used;
                    }
                }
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
            offsets,
            best_peak: None,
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
    order: Vec<Vec<&'a Column>>,
    suffix: Vec<Vec<WideFrac>>,
    ceiling: Vec<Vec<WideFrac>>,
    path: Vec<Digest32>,
    visited: u64,
    max_nodes: u64,
    winner: Option<Solution>,
    offsets: Option<[WideFrac; 2]>,
    best_peak: Option<WideFrac>,
    work: &'b mut WorkBudget,
}

impl Search<'_, '_> {
    fn visit(&mut self, upper: &WideFrac, totals: &[WideFrac]) -> Result<(), SearchError> {
        if self.visited >= self.max_nodes {
            return Err(SearchError::Limit);
        }
        self.visited += 1;
        // Each remaining withdrawal is nonnegative, so the larger
        // partial loss is a lower bound, even with negative offsets.
        let peak = if let Some([a, b]) = &self.offsets {
            let n = totals.len();
            let left = a.add(&totals[n - 2], self.work)?;
            let right = b.add(&totals[n - 1], self.work)?;
            let peak = if left.cmp(&right, self.work)?.is_gt() {
                left
            } else {
                right
            };
            if let Some(best) = &self.best_peak
                && !peak.cmp(best, self.work)?.is_lt()
            {
                return Ok(());
            }
            Some(peak)
        } else if let Some(best) = &self.winner
            && !upper.cmp(&best.checked.value, self.work)?.is_gt()
        {
            return Ok(());
        } else {
            None
        };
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
            self.best_peak = peak;
            self.winner = Some(Solution {
                selected: self.path.clone(),
                checked,
                method: Method::ExactSearch,
            });
            return Ok(());
        }
        let preferred = self.order[i][0];
        for k in 0..self.order[i].len() {
            let column = self.order[i][k];
            let mut next = Vec::with_capacity(totals.len());
            for (sum, use_amount) in totals.iter().zip(&column.uses) {
                next.push(sum.add(use_amount, self.work)?);
            }
            // The unconstrained suffix is an upper bound even for negative
            // cash flows. Subtract only the loss from fixing this stand.
            let bound = if column.id == preferred.id {
                upper.clone()
            } else {
                upper.sub(&preferred.value.sub(&column.value, self.work)?, self.work)?
            };
            self.path.push(column.id);
            self.visit(&bound, &next)?;
            self.path.pop();
        }
        Ok(())
    }
}

/// Stable, fallible merge sort. Exact comparison failure must stop the
/// solve, not become an artificial equality inside an infallible sorter.
fn rank_columns<'a>(
    columns: &'a [Column],
    work: &mut WorkBudget,
) -> Result<Vec<&'a Column>, SearchError> {
    fn sort<'a>(
        order: &mut [&'a Column],
        scratch: &mut [&'a Column],
        work: &mut WorkBudget,
    ) -> Result<(), SearchError> {
        if order.len() < 2 {
            return Ok(());
        }
        let mid = order.len() / 2;
        let (left, right) = order.split_at_mut(mid);
        let (left_scratch, right_scratch) = scratch.split_at_mut(mid);
        sort(left, left_scratch, work)?;
        sort(right, right_scratch, work)?;
        let (mut a, mut b) = (0, mid);
        for out in scratch.iter_mut() {
            if b == order.len() || (a < mid && !order[a].value.cmp(&order[b].value, work)?.is_lt())
            {
                *out = order[a];
                a += 1;
            } else {
                *out = order[b];
                b += 1;
            }
        }
        order.copy_from_slice(scratch);
        Ok(())
    }

    let mut order: Vec<_> = columns.iter().collect();
    let mut scratch = order.clone();
    sort(&mut order, &mut scratch, work)?;
    Ok(order)
}
