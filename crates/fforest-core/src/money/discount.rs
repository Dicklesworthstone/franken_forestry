//! Discount settled cash, sum signed legs, then round the aggregate once.
//!
//! Annual integer horizons and perfect rational roots are exact. Other annual
//! and continuous horizons use the outward dyadic log/exp construction in §8.4.
//! A failed proof returns no amount and retains the last bounds and work usage.
//!
//! A deterministic `f64` from [`crate::lift::det::exp`] cannot become a
//! postable [`Money`] value (`det_exp_not_posting`):
//!
//! ```compile_fail
//! use fforest_core::lift::det;
//! use fforest_core::money::Money;
//! let approx: f64 = det::exp(-0.05);
//! let _posted: Money = approx.into();
//! ```
use super::{
    DatedCash, DayCount, FaUnitScales, Money, MoneyBasisBook, MoneyBasisId, MoneyError, Rounding,
    amount::checked_rounding,
    wide::{WideError, WideFrac, WideInt, WorkBudget},
};
use crate::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, MethodEditionId, RefClassId},
    refusal,
    time::{ForestTime, YearFraction},
    units::Ratio,
};
use std::{cmp::Ordering, collections::BTreeMap, fmt};

mod enclosure;

/// Shared certified logarithm kernel; callers own domain and precision admission.
pub(crate) fn ln_enclosure(
    value: &WideFrac,
    precision: usize,
    work: &mut WorkBudget,
) -> Result<(WideFrac, WideFrac), WideError> {
    enclosure::log_positive(value, precision, work)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compounding {
    Annual,
    Continuous,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RateSource {
    OwnerHurdle,
    Market,
    RefClass(RefClassId),
    Assumed,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateClaim {
    pub value: Ratio,
    pub basis: MoneyBasisId,
    pub valuation_at: ForestTime,
    pub compounding: Compounding,
    pub day_count: DayCount,
    pub source: RateSource,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscountBounds {
    /// Canonical fraction in major currency units, before display/post rounding.
    Exact(Vec<u8>),
    Outward {
        lo: Vec<u8>,
        hi: Vec<u8>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscountRecord {
    pub inputs: Digest32,
    pub compounding: Compounding,
    pub method: MethodEditionId,
    pub work_limit: u64,
    pub work_used: u64,
    pub bounds: DiscountBounds,
    pub rounding: Rounding,
    pub mantissa: i128,
}
impl DiscountRecord {
    pub fn digest(&self) -> Result<Digest32, canonical::Error> {
        Ok(Digest32::derive(
            "FMT-DISCOUNT-1",
            &canonical::to_bytes(self)?,
        ))
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscountOutcome {
    pub amount: Money,
    pub record: DiscountRecord,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscountError {
    pub error: MoneyError,
    pub last_bounds: Option<DiscountBounds>,
    pub work_limit: u64,
    pub work_used: u64,
}
impl DiscountError {
    pub fn code(&self) -> refusal::RefusalCode {
        self.error.code()
    }
}
impl fmt::Display for DiscountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (work {}/{})",
            self.error, self.work_used, self.work_limit
        )
    }
}
impl std::error::Error for DiscountError {}

/// Numeric leg in integer minor units, with its exact signed year fraction.
/// This low-level input is useful for independent arithmetic checks. Economic
/// unit/basis admission is performed by [`discount`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscountLeg {
    pub mantissa: i128,
    pub at: YearFraction,
}

struct GroupedLeg {
    amount: WideInt,
    at: YearFraction,
}

fn preflight_rows(len: usize, work: &WorkBudget) -> Result<(), DiscountError> {
    if len as u128 > u128::from(work.limit()) {
        return Err(failure(
            MoneyError::new(
                refusal::code(242),
                "money.discount.flows",
                "cash rows exceed the work budget before input canonicalization",
            ),
            work,
            None,
        ));
    }
    Ok(())
}

fn failure(error: MoneyError, work: &WorkBudget, bounds: Option<DiscountBounds>) -> DiscountError {
    DiscountError {
        error,
        last_bounds: bounds,
        work_limit: work.limit(),
        work_used: work.used(),
    }
}

/// Basis-aware discounting at settlement times, with explicit unit admission.
/// Empty flows refuse because their currency and economic basis are unknowable.
pub fn discount(
    flows: &[DatedCash],
    rate: &RateClaim,
    book: &MoneyBasisBook,
    fa: &FaUnitScales,
    rounding: Option<&Rounding>,
    work_limit: u64,
) -> Result<DiscountOutcome, DiscountError> {
    let work =
        WorkBudget::new(work_limit).map_err(|e| failure(e.into(), &WorkBudget::default(), None))?;
    preflight_rows(flows.len(), &work)?;
    let validate = || -> Result<(&Money, Rounding, Vec<DiscountLeg>, Digest32), MoneyError> {
        canonical::to_bytes(rate).map_err(|e| {
            MoneyError::new(refusal::code(218), "money.discount.rate", e.to_string())
        })?;
        let first = &flows
            .first()
            .ok_or_else(|| {
                MoneyError::new(
                    refusal::code(107),
                    "money.discount.flows",
                    "at least one settled cash leg is required",
                )
            })?
            .amount;
        let scale = first.scale(fa)?;
        let rounding = checked_rounding(rounding, scale)?.clone();
        book.get(rate.basis)?;
        let mut legs = Vec::with_capacity(flows.len());
        for flow in flows {
            if flow.amount.basis != rate.basis {
                return Err(MoneyError::new(
                    refusal::code(117),
                    "money.discount.basis",
                    format!(
                        "flow basis {} differs from rate basis {}",
                        flow.amount.basis.0, rate.basis.0
                    ),
                ));
            }
            first.compatible(&flow.amount, book, fa)?;
            let at = rate
                .day_count
                .year_fraction(rate.valuation_at, flow.settlement_at)
                .map_err(|e| {
                    MoneyError::new(
                        refusal::code(210),
                        "money.discount.day_count",
                        e.to_string(),
                    )
                })?;
            legs.push(DiscountLeg {
                mantissa: flow.amount.mantissa,
                at,
            });
        }
        let inputs = obj([
            ("as_of", rate.valuation_at.to_value()),
            (
                "legs",
                Value::Array(
                    flows
                        .iter()
                        .map(|f| {
                            obj([
                                ("amount", f.amount.to_value()),
                                ("at", f.settlement_at.to_value()),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("rate", rate.to_value()),
            ("rounding", rounding.to_value()),
        ]);
        let bytes = canonical::encode(&inputs).map_err(|e| {
            MoneyError::new(refusal::code(218), "money.discount.inputs", e.to_string())
        })?;
        Ok((
            first,
            rounding,
            legs,
            Digest32::derive("FMT-DISCOUNT-1/inputs", &bytes),
        ))
    };
    let (first, rounding, legs, inputs) = validate().map_err(|e| failure(e, &work, None))?;
    let record = evaluate(&legs, rate.value, rate.compounding, &rounding, inputs, work)?;
    Ok(DiscountOutcome {
        amount: Money {
            mantissa: record.mantissa,
            ..first.clone()
        },
        record,
    })
}

/// Bounded arithmetic over explicit minor-unit legs. Its input identity uses a
/// separate context from the basis-aware settled-cash format.
pub fn discount_terms(
    legs: &[DiscountLeg],
    rate: Ratio,
    compounding: Compounding,
    rounding: &Rounding,
    work_limit: u64,
) -> Result<DiscountRecord, DiscountError> {
    let work =
        WorkBudget::new(work_limit).map_err(|e| failure(e.into(), &WorkBudget::default(), None))?;
    preflight_rows(legs.len(), &work)?;
    if rounding.validate().is_err() {
        return Err(failure(
            MoneyError::new(
                refusal::code(121),
                "money.rounding",
                "valid rounding site required",
            ),
            &work,
            None,
        ));
    }
    let inputs = obj([
        (
            "legs",
            Value::Array(
                legs.iter()
                    .map(|l| obj([("amount", l.mantissa.to_value()), ("at", l.at.to_value())]))
                    .collect(),
            ),
        ),
        ("rate", rate.to_value()),
        ("compounding", compounding.to_value()),
        ("rounding", rounding.to_value()),
    ]);
    let inputs = Digest32::derive(
        "FMT-DISCOUNT-1/numeric-inputs",
        &canonical::encode(&inputs).expect("valid numeric input DTOs"),
    );
    evaluate(legs, rate, compounding, rounding, inputs, work)
}

fn exact_factor(
    rate: Ratio,
    compounding: Compounding,
    at: YearFraction,
    work: &mut WorkBudget,
) -> Result<Option<WideFrac>, WideError> {
    if at.num() == 0 || rate == Ratio::ZERO {
        return Ok(Some(WideFrac::integer(1)));
    }
    if compounding == Compounding::Continuous {
        return Ok(None);
    }
    let den = i128::from(rate.den()) + i128::from(rate.num());
    let base = WideFrac::new(
        WideInt::from_u128(u128::from(rate.den())),
        WideInt::from_i128(den),
        work,
    )?;
    if at.den() == 1 {
        return base.pow(at.num(), work).map(Some);
    }
    let Some(n) = exact_root(base.numerator(), at.den(), work)? else {
        return Ok(None);
    };
    let Some(d) = exact_root(base.denominator(), at.den(), work)? else {
        return Ok(None);
    };
    WideFrac::new(n, d, work)?.pow(at.num(), work).map(Some)
}

fn exact_root(
    value: &WideInt,
    degree: u64,
    work: &mut WorkBudget,
) -> Result<Option<WideInt>, WideError> {
    if value == &WideInt::from_u128(1) {
        return Ok(Some(value.clone()));
    }
    if degree > value.bit_len() as u64 {
        return Ok(None);
    }
    // Annual rate components occupy at most 65 bits; never search an unbounded
    // exponent or allocate its power on a malicious year-fraction denominator.
    let width = (value.bit_len() as u64).div_ceil(degree) as u32;
    let mut lo = 0_u128;
    let mut hi = 1_u128 << width;
    while lo <= hi {
        work.debit(4)?;
        let mid = lo + (hi - lo) / 2;
        let candidate = WideInt::from_u128(mid);
        match candidate.pow(u128::from(degree), work)?.cmp(value, work)? {
            Ordering::Equal => return Ok(Some(candidate)),
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => {
                if mid == 0 {
                    break;
                }
                hi = mid - 1;
            }
        }
    }
    Ok(None)
}

fn evaluate(
    legs: &[DiscountLeg],
    rate: Ratio,
    compounding: Compounding,
    rounding: &Rounding,
    inputs: Digest32,
    mut work: WorkBudget,
) -> Result<DiscountRecord, DiscountError> {
    if compounding == Compounding::Annual && i128::from(rate.num()) + i128::from(rate.den()) <= 0 {
        return Err(failure(
            MoneyError::new(
                refusal::code(210),
                "domain.one_plus_rate",
                "annual compounding requires 1 + r > 0",
            ),
            &work,
            None,
        ));
    }
    let mut last_bounds = None;
    let mut compute = || -> Result<(i128, DiscountBounds), WideError> {
        let scale = WideFrac::new(
            WideInt::from_u128(10).pow(u128::from(rounding.scale), &mut work)?,
            WideInt::from_u128(1),
            &mut work,
        )?;
        let mut exact_sum = WideFrac::integer(0);
        let mut inexact = Vec::new();
        let mut grouped = BTreeMap::<YearFraction, WideInt>::new();
        for leg in legs {
            // Charge input visits even for zero flows, so repeated zeros do not
            // become an unbudgeted computation.
            work.debit(1)?;
            if leg.mantissa == 0 {
                continue;
            }
            let amount = WideInt::from_i128(leg.mantissa);
            if let Some(existing) = grouped.get_mut(&leg.at) {
                *existing = existing.add(&amount, &mut work)?;
            } else {
                grouped.insert(leg.at, amount);
            }
        }
        // Equal horizons share one exact factor. Combine their signed amounts
        // before enclosing it, preserving cancellation and never narrowing a
        // grouped amount to i128. The input digest still retains every leg.
        for (at, amount) in grouped {
            if amount.is_zero() {
                continue;
            }
            if let Some(factor) = exact_factor(rate, compounding, at, &mut work)? {
                let amount = WideFrac::new(amount, WideInt::from_u128(1), &mut work)?;
                exact_sum = exact_sum.add(&factor.mul(&amount, &mut work)?, &mut work)?;
            } else {
                inexact.push(GroupedLeg { amount, at });
            }
        }
        if inexact.is_empty() {
            let bounds = DiscountBounds::Exact(exact_sum.div(&scale, &mut work)?.to_bytes());
            last_bounds = Some(bounds.clone());
            return Ok((exact_sum.round(rounding.rule, &mut work)?, bounds));
        }
        let mut precision = 64;
        while precision <= 4096 {
            let (lo, hi) = enclosure::aggregate(
                &inexact,
                rate,
                compounding,
                &exact_sum,
                precision,
                &mut work,
            )?;
            let bounds = DiscountBounds::Outward {
                lo: lo.div(&scale, &mut work)?.to_bytes(),
                hi: hi.div(&scale, &mut work)?.to_bytes(),
            };
            last_bounds = Some(bounds.clone());
            let a = lo.round_wide(rounding.rule, &mut work)?;
            let b = hi.round_wide(rounding.rule, &mut work)?;
            if a == b {
                return Ok((a.to_i128()?, bounds));
            }
            // If the entire proved range lies beyond i128, it is a ledger-range
            // error, not an inability to resolve a rounding boundary.
            if a.is_negative() == b.is_negative() && a.to_i128().is_err() && b.to_i128().is_err() {
                return Err(WideError::OutOfRange);
            }
            precision *= 2;
        }
        Err(WideError::LimbLimit)
    };
    let (mantissa, bounds) = match compute() {
        Ok(result) => result,
        Err(e) => return Err(failure(e.into(), &work, last_bounds)),
    };
    Ok(DiscountRecord {
        inputs,
        compounding,
        method: MethodEditionId::new("discount-v1").expect("method key"),
        work_limit: work.limit(),
        work_used: work.used(),
        bounds,
        rounding: rounding.clone(),
        mantissa,
    })
}

#[cfg(test)]
mod tests;
