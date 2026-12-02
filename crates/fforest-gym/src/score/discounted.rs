//! Preserve a dated-discount result's bounds when exporting score money.

use super::{BoundedError, ScoreEnclosure, bounded::invalid};
use fforest_core::money::{
    DiscountBounds, DiscountOutcome, FaUnitScales, MoneyBasisBook, RoundingRule,
    wide::{DEFAULT_WORK_LIMIT, MAX_LIMBS, WideError, WideFrac, WideInt, WorkBudget},
};
use std::cmp::Ordering;

/// Convert the supplied discount proof enclosure from major currency units to
/// integer minor-unit score bounds, flooring the lower and ceiling the upper.
/// The once-rounded displayed amount is never substituted for the enclosure.
///
/// Checks canonical fractions, admitted scale/basis and local record consistency.
/// This does not authenticate the public `DiscountOutcome` DTO or its original
/// cash/rate inputs. Drivers should call it on the result they just computed,
/// retaining the complete valuation and its input bindings in their own receipt.
pub fn discounted_enclosure(
    outcome: &DiscountOutcome,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    work: &mut WorkBudget,
) -> Result<ScoreEnclosure, BoundedError> {
    if outcome.amount.unit.code.len() > 32 {
        return Err(invalid(
            628,
            "score.discount.unit",
            "accounting unit name exceeds bound",
        ));
    }
    let scale = scales.scale(&outcome.amount.unit)?;
    bases.get(outcome.amount.basis)?;
    if outcome.record.rounding.scale != scale || outcome.record.rounding.validate().is_err() {
        return Err(invalid(
            121,
            "score.discount.scale",
            "rounding scale or site differs from admitted money",
        ));
    }
    if outcome.record.mantissa != outcome.amount.mantissa
        || outcome.record.work_used > outcome.record.work_limit
        || outcome.record.work_limit > DEFAULT_WORK_LIMIT
        || outcome.record.method.as_str() != "discount-v1"
    {
        return Err(invalid(
            218,
            "score.discount.record",
            "discount result and record disagree",
        ));
    }

    let decode = |bytes: &[u8], work: &mut WorkBudget| -> Result<WideFrac, BoundedError> {
        // Two signed, length-prefixed bounded wide integers. Do not clone
        // malformed oversized public buffers before rejecting them.
        if bytes.len() > 2 * (3 + 4 * MAX_LIMBS) {
            return Err(WideError::InvalidEncoding.into());
        }
        Ok(WideFrac::from_bytes(bytes, work)?)
    };
    let (lower, upper) = match &outcome.record.bounds {
        DiscountBounds::Exact(bytes) => {
            let exact = decode(bytes, work)?;
            (exact.clone(), exact)
        }
        DiscountBounds::Outward { lo, hi } => (decode(lo, work)?, decode(hi, work)?),
    };
    if lower.cmp(&upper, work)? == Ordering::Greater {
        return Err(invalid(
            218,
            "score.discount.bounds",
            "reversed discount enclosure",
        ));
    }
    let multiplier = WideFrac::new(
        WideInt::from_u128(10).pow(u128::from(scale), work)?,
        WideInt::from_u128(1),
        work,
    )?;
    let lower = lower.mul(&multiplier, work)?;
    let upper = upper.mul(&multiplier, work)?;

    // Successful core discount records prove that both endpoints round to the
    // same displayed amount using their recorded rule. Check that local
    // invariant before exporting a more conservative score enclosure.
    if lower.round(outcome.record.rounding.rule, work)? != outcome.record.mantissa
        || upper.round(outcome.record.rounding.rule, work)? != outcome.record.mantissa
    {
        return Err(invalid(
            218,
            "score.discount.record",
            "bounds do not prove the recorded rounded amount",
        ));
    }
    let mut lower_money = outcome.amount.clone();
    let mut upper_money = outcome.amount.clone();
    lower_money.mantissa = lower.round(RoundingRule::Floor, work)?;
    upper_money.mantissa = upper.round(RoundingRule::Ceiling, work)?;
    Ok(ScoreEnclosure {
        lower: lower_money,
        upper: upper_money,
    })
}
