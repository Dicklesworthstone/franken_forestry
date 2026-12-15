//! Reprice matched posterior outcomes without collapsing them to a mean stand.
use super::*;
use crate::regime::compile::PosteriorRegimeProjection;
use fforest_core::money::wide::WideInt;
use posterior::rounded;
use std::cmp::Ordering;

/// The original comparison plus inclusive bands of the higher expected PV.
/// Probabilities describe the two endpoints only. The sign uses the exact
/// mean of paired, settled cents even when the displayed mean rounds to zero.
pub fn posterior_price_bands(
    a: &PosteriorRegimeProjection,
    b: &PosteriorRegimeProjection,
    prices: &StockTerms,
    quote: MappedQuote,
    low: u64,
    high: u64,
) -> Result<(Value, Vec<Value>), DcfError> {
    let mut roster = Roster(Vec::new());
    let base = comparison::compare(a, b, prices, comparison::Analysis::Prices(&mut roster))?;
    let mut work = WorkBudget::default();
    let total = roster
        .0
        .iter()
        .try_fold(WideInt::from_u128(0), |sum, pair| {
            sum.add(&pair.weight, &mut work)
        })?;
    let bands = partition_prices(low, high, |price| roster.evaluate(quote, price))?;
    let rows = bands
        .into_iter()
        .map(|[lo, hi]| {
            let winner = match lo.rank() {
                Ordering::Greater => "a",
                Ordering::Equal => "equal",
                Ordering::Less => "b",
            };
            Ok(obj([
                ("low_cents_per_ccf", lo.price.to_value()),
                ("high_cents_per_ccf", hi.price.to_value()),
                ("higher_mean_pv", Value::str(winner)),
                ("at_low", lo.report(&total)?),
                ("at_high", hi.report(&total)?),
            ]))
        })
        .collect::<Result<_, DcfError>>()?;
    Ok((base, rows))
}

struct Scenario {
    paths: [StandPath; 2],
    closing: [ProductVec; 2],
    terms: StandTerms,
    marks: StockMarks,
    weight: WideInt,
}

pub(super) struct Roster(Vec<Scenario>);

impl Roster {
    // Each path has already passed the full comparison at the supplied
    // prices. With one calendar and schedule, identical dated activities
    // and ordered closing vectors give identical cents at every trial
    // price. Pool their mass only here, never in the retained path report.
    pub(super) fn record(
        &mut self,
        paths: [StandPath; 2],
        closing: [ProductVec; 2],
        terms: StandTerms,
        marks: StockMarks,
        weight: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<(), DcfError> {
        if let Some(pair) = self.0.iter_mut().find(|pair| {
            pair.closing == closing
                && pair.paths.iter().zip(&paths).all(|(p, q)| {
                    p.terminal_at == q.terminal_at
                        && p.events == q.events
                        && p.removals == q.removals
                })
        }) {
            pair.weight = pair.weight.add(weight, work)?;
        } else {
            self.0.push(Scenario {
                paths,
                closing,
                terms,
                marks,
                weight: weight.clone(),
            });
        }
        Ok(())
    }

    fn evaluate(&self, quote: MappedQuote, price: u64) -> Result<Point, DcfError> {
        let mut work = WorkBudget::default();
        let mut sums = std::array::from_fn(|_| WideInt::from_u128(0));
        let mut wins = std::array::from_fn(|_| WideInt::from_u128(0));
        for pair in &self.0 {
            let [a, b] = &pair.paths;
            let cents = quote
                .value_at(a, b, &pair.terms, &pair.marks, price)?
                .map(|v| v.valuation.total().amount.mantissa);
            for (sum, pv) in sums.iter_mut().zip(cents) {
                *sum = sum.add(
                    &pair.weight.mul(&WideInt::from_i128(pv), &mut work)?,
                    &mut work,
                )?;
            }
            let i = match cents[0].cmp(&cents[1]) {
                Ordering::Greater => 0,
                Ordering::Equal => 1,
                Ordering::Less => 2,
            };
            wins[i] = wins[i].add(&pair.weight, &mut work)?;
        }
        let difference = sums[0].sub(&sums[1], &mut work)?;
        Ok(Point {
            price,
            sums,
            difference,
            wins,
        })
    }
}

#[derive(Clone)]
struct Point {
    price: u64,
    sums: [WideInt; 2],
    difference: WideInt,
    wins: [WideInt; 3],
}

impl PriceSample for Point {
    fn price(&self) -> u64 {
        self.price
    }

    fn rank(&self) -> Ordering {
        if self.difference.is_negative() {
            Ordering::Less
        } else if self.difference.is_zero() {
            Ordering::Equal
        } else {
            Ordering::Greater
        }
    }

    fn resolved_to(&self, high: &Self) -> Result<bool, DcfError> {
        let mut work = WorkBudget::default();
        Ok(self.sums == high.sums
            || self.sums[0].cmp(&high.sums[1], &mut work)?.is_gt()
            || self.sums[1].cmp(&high.sums[0], &mut work)?.is_gt())
    }
}

impl Point {
    fn report(&self, total: &WideInt) -> Result<Value, DcfError> {
        let mut work = WorkBudget::default();
        let delta = rounded(&self.difference, total, &mut work)?;
        let probabilities = comparison::probabilities(&self.wins, total, &mut work)?;
        Ok(obj([("mean_a_minus_b_cents_per_acre", delta.to_value())]
            .into_iter()
            .chain(probabilities)))
    }
}
