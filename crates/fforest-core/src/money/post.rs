//! Balance an ordinary cash posting at its immutable FA scale (INV-MONEY-1).
use super::{
    FaUnitRef, FaUnitScales, Money, MoneyBasisBook, MoneyBasisId, MoneyError, MoneyRoundingRecord,
    Rounding, RoundingRule,
    wide::{WideError, WideFrac, WideInt, WorkBudget},
};
use crate::ids::RoundingSiteId;
use std::{cmp::Ordering, collections::BTreeMap, fmt};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LegId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostingError {
    DuplicateLegId { leg: LegId },
    Money(MoneyError),
}
impl From<MoneyError> for PostingError {
    fn from(value: MoneyError) -> Self {
        Self::Money(value)
    }
}
impl From<WideError> for PostingError {
    fn from(value: WideError) -> Self {
        Self::Money(value.into())
    }
}
impl fmt::Display for PostingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateLegId { leg } => write!(f, "duplicate posting leg {}", leg.0),
            Self::Money(err) => err.fmt(f),
        }
    }
}
impl std::error::Error for PostingError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posting {
    /// One exact major-unit sum, rule, site and settled total at the FA scale.
    pub rounding: MoneyRoundingRecord,
    /// Each leg is within one minor unit of its exact value.
    pub legs: BTreeMap<LegId, Money>,
}

/// All fractions are signed major units of the declared currency, immutable
/// version and economic basis. An empty posting balances to zero.
pub fn post(
    legs: &[(LegId, WideFrac)],
    unit: &FaUnitRef,
    basis: MoneyBasisId,
    site: RoundingSiteId,
    book: &MoneyBasisBook,
    fa: &FaUnitScales,
    work: &mut WorkBudget,
) -> Result<Posting, PostingError> {
    let scale = fa.scale(unit)?;
    book.get(basis)?;
    let rounding = Rounding {
        site,
        rule: RoundingRule::HalfEven,
        scale,
    };
    super::amount::checked_rounding(Some(&rounding), scale)?;
    work.debit(legs.len())?;
    let mut ordered = BTreeMap::new();
    for (id, amount) in legs {
        if ordered.insert(*id, amount).is_some() {
            return Err(PostingError::DuplicateLegId { leg: *id });
        }
    }

    let minor_per_major = WideFrac::new(
        WideInt::from_u128(10).pow(u128::from(scale), work)?,
        WideInt::from_u128(1),
        work,
    )?;
    let mut sum = WideFrac::integer(0);
    let mut truncated_sum = WideInt::from_i128(0);
    let mut amounts = BTreeMap::new();
    let mut remainders = Vec::new();
    for (id, exact) in ordered {
        sum = sum.add(exact, work)?;
        let minor = exact.mul(&minor_per_major, work)?;
        let (whole, rem) = minor.numerator().div_rem(minor.denominator(), work)?;
        truncated_sum = truncated_sum.add(&whole, work)?;
        amounts.insert(
            id,
            Money {
                unit: unit.clone(),
                basis,
                mantissa: whole.to_i128()?,
            },
        );
        if !rem.is_zero() {
            let fraction = WideFrac::new(rem, minor.denominator().clone(), work)?;
            remainders.push((id, fraction));
        }
    }

    let (total, record) =
        Money::from_fraction(&sum, unit.clone(), basis, Some(&rounding), book, fa, work)?;
    let delta = WideInt::from_i128(total.mantissa)
        .sub(&truncated_sum, work)?
        .to_i128()?;
    if delta != 0 {
        remainders.retain(|(_, r)| r.is_negative() == (delta < 0));
        let mut ranks: Vec<_> = (0..remainders.len()).collect();
        let mut scratch = ranks.clone();
        rank(&mut ranks, &mut scratch, &remainders, work)?;
        // Each fractional leg is strictly smaller than one minor unit. The
        // residual cannot exceed the number of same-sign fractional legs.
        for index in &ranks[..delta.unsigned_abs() as usize] {
            let amount = amounts
                .get_mut(&remainders[*index].0)
                .expect("admitted leg");
            amount.mantissa = amount
                .mantissa
                .checked_add(delta.signum())
                .ok_or(WideError::OutOfRange)?;
        }
    }
    Ok(Posting {
        rounding: record,
        legs: amounts,
    })
}

/// One line that a contract or tax pack requires to be rounded on its own, with the rule it declares.
#[derive(Debug, Clone)]
pub struct MandatedLine {
    pub id: LegId,
    pub amount: WideFrac,
    pub rounding: Option<Rounding>,
}

/// Separately rounded lines, beside the once-rounded total they need not sum to (§8.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MandatedPosting {
    /// The exact sum of the lines, rounded once under the ordinary posting rule.
    pub total: MoneyRoundingRecord,
    /// Each line's own rule, site, exact input and rounded amount.
    pub lines: BTreeMap<LegId, MoneyRoundingRecord>,
    /// The rounded total less the sum of the rounded lines, for the caller to post as its own amount.
    pub residual: Money,
}

/// Round every line by its own declared rule and record what that leaves against the total.
/// A line without a declared rule refuses 121, and nothing is posted.
pub fn post_mandated_lines(
    lines: &[MandatedLine],
    unit: &FaUnitRef,
    basis: MoneyBasisId,
    total_site: RoundingSiteId,
    book: &MoneyBasisBook,
    fa: &FaUnitScales,
    work: &mut WorkBudget,
) -> Result<MandatedPosting, PostingError> {
    work.debit(lines.len())?;
    let mut sum = WideFrac::integer(0);
    let mut rounded = WideInt::from_i128(0);
    let mut records = BTreeMap::new();
    for line in lines {
        let declared = line.rounding.as_ref();
        let (money, record) =
            Money::from_fraction(&line.amount, unit.clone(), basis, declared, book, fa, work)?;
        if records.insert(line.id, record).is_some() {
            return Err(PostingError::DuplicateLegId { leg: line.id });
        }
        sum = sum.add(&line.amount, work)?;
        rounded = rounded.add(&WideInt::from_i128(money.mantissa), work)?;
    }
    let rounding = Rounding {
        site: total_site,
        rule: RoundingRule::HalfEven,
        scale: fa.scale(unit)?,
    };
    let (total, record) =
        Money::from_fraction(&sum, unit.clone(), basis, Some(&rounding), book, fa, work)?;
    let mantissa = WideInt::from_i128(total.mantissa)
        .sub(&rounded, work)?
        .to_i128()?;
    Ok(MandatedPosting {
        total: record,
        lines: records,
        residual: Money { mantissa, ..total },
    })
}

// Fallible merge sort. Exact comparisons consume the caller's work budget;
// a regular sort comparator cannot propagate an exhausted budget.
fn rank(
    indices: &mut [usize],
    scratch: &mut [usize],
    rows: &[(LegId, WideFrac)],
    work: &mut WorkBudget,
) -> Result<(), WideError> {
    if indices.len() <= 1 {
        return Ok(());
    }
    let mid = indices.len() / 2;
    rank(&mut indices[..mid], &mut scratch[..mid], rows, work)?;
    rank(&mut indices[mid..], &mut scratch[mid..], rows, work)?;
    let (mut left, mut right) = (0, mid);
    for dest in scratch.iter_mut() {
        let take_left = if left == mid {
            false
        } else if right == indices.len() {
            true
        } else {
            let (id_a, a) = &rows[indices[left]];
            let (id_b, b) = &rows[indices[right]];
            let cmp = a.cmp(b, work)?;
            let descending_abs = if a.is_negative() { cmp } else { cmp.reverse() };
            descending_abs.then(id_a.cmp(id_b)) == Ordering::Less
        };
        if take_left {
            *dest = indices[left];
            left += 1;
        } else {
            *dest = indices[right];
            right += 1;
        }
    }
    indices.copy_from_slice(scratch);
    Ok(())
}

#[cfg(test)]
mod tests;
