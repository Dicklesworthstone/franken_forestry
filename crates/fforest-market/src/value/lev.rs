use super::{
    Carry, ExactCashValue, LevValue, RotationComparison, RotationSchedule, TerminalCash,
    ValuationError, ValuationEvidence, evidence, record,
};
use fforest_core::{
    canonical,
    ids::Digest32,
    money::{
        Compounding, FaUnitScales, Money, MoneyBasisBook, RateClaim,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    refusal,
};
use std::{cmp::Ordering, collections::BTreeMap};

/// Bounds pre-arithmetic allocation/canonicalization independently of big-int
/// work. Annual forestry rotations ordinarily need tens of cash rows.
pub(super) const MAX_ROWS: usize = 65_536;

fn preflight(len: usize, work: &WorkBudget) -> Result<(), ValuationError> {
    if len > MAX_ROWS || len as u128 > u128::from(work.limit()) {
        return Err(ValuationError::new(
            refusal::code(242),
            "value.rows",
            "cash/comparison rows exceed the bounded input budget",
        ));
    }
    Ok(())
}

fn check_amount(
    amount: &Money,
    first: &Money,
    rate: &RateClaim,
    bases: &MoneyBasisBook,
    units: &FaUnitScales,
) -> Result<(), ValuationError> {
    if amount.basis != rate.basis {
        return Err(ValuationError::new(
            refusal::code(117),
            "value.cash.basis",
            "cash and discount-rate economic bases differ",
        ));
    }
    let _ = first.cmp_value(amount, bases, units)?;
    Ok(())
}

/// Compute LEV = FV(cycle cash) / ((1+r)^T - 1) - carry/r, exactly.
///
/// This is a repeating cash identity. Year zero is the rate's valuation
/// instant; year `k` is exactly `k` annual compounding periods, so no implicit
/// conversion of calendar days is performed. The rate's day-count convention
/// remains in the provenance. Only positive annual rates are admitted because
/// the perpetuity otherwise does not converge. Finite-horizon and continuous
/// discounting are separate S0 operations.
///
/// Empty cash lists refuse: the currency and scale cannot be inferred. A zero
/// cash leg explicitly carries that basis when a caller needs a zero cycle.
pub fn land_expectation_value(
    schedule: &RotationSchedule,
    rate: &RateClaim,
    bases: &MoneyBasisBook,
    units: &FaUnitScales,
    provenance: &ValuationEvidence,
    work_limit: u64,
) -> Result<LevValue, ValuationError> {
    let mut work = WorkBudget::new(work_limit)?;
    preflight(schedule.cash.len(), &work)?;
    if schedule.years == 0 {
        return Err(ValuationError::new(
            refusal::code(110),
            "value.rotation.years",
            "a recurring rotation must contain at least one annual period",
        ));
    }
    canonical::to_bytes(rate)?;
    if rate.compounding != Compounding::Annual || rate.value.num() <= 0 {
        return Err(ValuationError::new(
            refusal::code(210),
            "value.rate",
            "this exact perpetuity requires a strictly positive annual-compounded rate",
        ));
    }
    bases.get(rate.basis)?;
    let first = &schedule
        .cash
        .first()
        .ok_or_else(|| {
            ValuationError::new(
                refusal::code(107),
                "value.cash",
                "a cash leg with an explicit currency, version and basis is required",
            )
        })?
        .amount;
    let scale = units.scale(&first.unit)?;
    for cash in &schedule.cash {
        if cash.year > schedule.years {
            return Err(ValuationError::new(
                refusal::code(110),
                "value.cash.year",
                "cash settlement falls after the rotation ends",
            ));
        }
        check_amount(&cash.amount, first, rate, bases, units)?;
    }
    if let Carry::Included { annual } = &schedule.carry {
        check_amount(annual, first, rate, bases, units)?;
        if annual.mantissa < 0 {
            return Err(ValuationError::new(
                refusal::code(110),
                "value.carry",
                "annual carry is a nonnegative end-of-year cost",
            ));
        }
    }

    // Canonical order is independent of caller row order; duplicate rows stay
    // in the retained input instead of being deduplicated as if they were IDs.
    let mut ordered: Vec<_> = schedule.cash.iter().collect();
    ordered.sort_by_key(|c| (c.year, c.amount.mantissa));
    let input_bytes = record::inputs(
        schedule,
        &ordered,
        rate,
        bases.get(rate.basis)?,
        scale,
        provenance,
    )?;
    let inputs = Digest32::derive("fforest-market/value/lev-inputs-v1", &input_bytes);

    // Group with wide signed integers: same-date cancellation never overflows
    // i128 merely because an intermediate sum exceeds the stored money width.
    let mut by_year = BTreeMap::new();
    for cash in &ordered {
        let amount = by_year
            .entry(cash.year)
            .or_insert_with(|| WideInt::from_i128(0));
        *amount = amount.add(&WideInt::from_i128(cash.amount.mantissa), &mut work)?;
    }
    let one = WideFrac::integer(1);
    let r = WideFrac::from_ratio(rate.value);
    let d = one.add(&r, &mut work)?;
    let cycle_denominator = d
        .pow(i128::from(schedule.years), &mut work)?
        .sub(&one, &mut work)?;
    // Horner accumulation compounds only gaps between cash dates, rather than
    // recomputing a full T-year discount power for every input leg.
    let mut future_minor = WideFrac::integer(0);
    let mut prior_year = 0;
    for (&year, amount) in &by_year {
        let step = d.pow(i128::from(year - prior_year), &mut work)?;
        let amount = WideFrac::new(amount.clone(), WideInt::from_i128(1), &mut work)?;
        future_minor = future_minor
            .mul(&step, &mut work)?
            .add(&amount, &mut work)?;
        prior_year = year;
    }
    future_minor = future_minor.mul(
        &d.pow(i128::from(schedule.years - prior_year), &mut work)?,
        &mut work,
    )?;
    let minor_per_major = WideFrac::new(
        WideInt::from_u128(10).pow(u128::from(scale), &mut work)?,
        WideInt::from_u128(1),
        &mut work,
    )?;
    let terminal_cash = future_minor.div(&minor_per_major, &mut work)?;
    let capitalized_carry = match &schedule.carry {
        Carry::Excluded => WideFrac::integer(0),
        Carry::Included { annual } => WideFrac::integer(annual.mantissa)
            .div(&minor_per_major, &mut work)?
            .div(&r, &mut work)?,
    };
    let value = terminal_cash
        .div(&cycle_denominator, &mut work)?
        .sub(&capitalized_carry, &mut work)?;
    Ok(LevValue {
        inputs,
        input_bytes,
        years: schedule.years,
        rate: rate.clone(),
        carry: schedule.carry.clone(),
        evidence: provenance.derived_class(rate),
        cash_by_year: by_year,
        terminal_cash,
        cycle_denominator,
        capitalized_carry,
        value: ExactCashValue {
            cash_basis: provenance.cash_basis.clone(),
            unit: first.unit.clone(),
            basis: first.basis,
            scale,
            value,
        },
        work_limit,
        work_used: work.used(),
    })
}

/// Compare previously checked values under one economic/rate context, retaining
/// every exact tie. Indices refer to the supplied slice. All candidates are
/// validated even if a winner can be selected early.
pub fn compare_rotations(
    values: &[LevValue],
    work_limit: u64,
) -> Result<RotationComparison, ValuationError> {
    let mut work = WorkBudget::new(work_limit)?;
    preflight(values.len(), &work)?;
    let first = values.first().ok_or_else(|| {
        ValuationError::new(
            refusal::code(110),
            "value.compare",
            "at least one candidate is required",
        )
    })?;
    let mut best = vec![0];
    for (index, value) in values.iter().enumerate().skip(1) {
        first.compatible(value)?;
        match value
            .value
            .value
            .cmp(&values[best[0]].value.value, &mut work)?
        {
            Ordering::Greater => {
                best.clear();
                best.push(index);
            }
            Ordering::Equal => best.push(index),
            Ordering::Less => {}
        }
    }
    Ok(RotationComparison {
        best,
        work_used: work.used(),
    })
}

/// Solve for signed terminal cash added to the candidate on every rotation.
/// The result is exact and may be negative when the candidate already exceeds
/// the target. Both immutable results must share the full economic/rate context.
pub fn terminal_cash_to_match(
    candidate: &LevValue,
    target: &LevValue,
    work_limit: u64,
) -> Result<TerminalCash, ValuationError> {
    candidate.compatible(target)?;
    let mut work = WorkBudget::new(work_limit)?;
    let amount = target
        .value
        .value
        .sub(&candidate.value.value, &mut work)?
        .mul(&candidate.cycle_denominator, &mut work)?;
    Ok(TerminalCash {
        candidate: candidate.digest()?,
        target: target.digest()?,
        years: candidate.years,
        evidence: evidence::meet(&candidate.evidence, &target.evidence),
        amount: ExactCashValue {
            value: amount,
            ..candidate.value.clone()
        },
        work_limit,
        work_used: work.used(),
    })
}
