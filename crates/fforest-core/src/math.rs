//! Certified rational bounds for statistics and other exact core consumers.
//!
//! All arithmetic uses the existing capped multiword integers and the caller's
//! [`WorkBudget`]. No machine floating-point or transcendental function enters
//! an enclosure. A refused calculation returns no approximate fallback.

use crate::money::{
    discount::ln_enclosure,
    wide::{WideError, WideFrac, WideInt, WorkBudget},
};
use std::cmp::Ordering;

/// Inclusive lower and upper bounds, represented as reduced exact fractions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RationalBounds {
    pub lower: WideFrac,
    pub upper: WideFrac,
}

fn admit_precision(precision_bits: u16) -> Result<usize, WideError> {
    if !(16..=256).contains(&precision_bits) {
        return Err(WideError::OutOfRange);
    }
    Ok(usize::from(precision_bits))
}

/// Enclose the natural logarithm of a strictly positive exact fraction.
///
/// `precision_bits` must lie in 16..=256. The certified atanh series uses that
/// precision plus sixteen guard bits, including directed rounding and an
/// explicit bound on its omitted tail. Scaling by powers of two can widen the
/// final interval; consumers must use the returned endpoints, not assume a
/// fixed absolute error. This shares discount-v1's existing logarithm kernel
/// without changing discount record bytes or work accounting.
///
/// Invalid precision or a nonpositive argument returns [`WideError::OutOfRange`].
/// Integer capacity and the caller's remaining work allowance may also refuse.
pub fn ln_bounds(
    value: &WideFrac,
    precision_bits: u16,
    work: &mut WorkBudget,
) -> Result<RationalBounds, WideError> {
    let precision = admit_precision(precision_bits)?;
    if value.is_negative() || value.is_zero() {
        return Err(WideError::OutOfRange);
    }
    work.debit(1)?;
    let (lower, upper) = ln_enclosure(value, precision, work)?;
    Ok(RationalBounds { lower, upper })
}

/// Enclose the nonnegative square root on an exact dyadic grid.
///
/// `precision_bits` must lie in 16..=256. Unless the root is represented exactly
/// on that grid, its endpoints are consecutive multiples of 2^-precision_bits.
/// A root exactly on the grid has identical endpoints. Values smaller than one
/// grid unit squared retain a zero lower bound and a positive upper bound.
///
/// Invalid precision or a negative argument returns [`WideError::OutOfRange`].
/// Scaling the numerator must fit the existing integer cap, and every integer
/// operation consumes the caller's remaining work allowance.
pub fn sqrt_bounds(
    value: &WideFrac,
    precision_bits: u16,
    work: &mut WorkBudget,
) -> Result<RationalBounds, WideError> {
    let precision = admit_precision(precision_bits)?;
    if value.is_negative() {
        return Err(WideError::OutOfRange);
    }
    work.debit(1)?;
    if value.is_zero() {
        return Ok(RationalBounds {
            lower: WideFrac::integer(0),
            upper: WideFrac::integer(0),
        });
    }

    // floor(sqrt(n/d) * 2^p) = floor(sqrt(floor(n * 2^(2p) / d))).
    let scaled = value.numerator().shl(2 * precision, work)?;
    let (quotient, remainder) = scaled.div_rem(value.denominator(), work)?;
    let root = integer_sqrt(&quotient, work)?;
    // A square truncated quotient is insufficient: a nonzero division
    // remainder means the true root lies strictly above the lower endpoint.
    let exact =
        remainder.is_zero() && root.mul(&root, work)?.cmp(&quotient, work)? == Ordering::Equal;
    let upper = if exact {
        root.clone()
    } else {
        root.add(&WideInt::from_u128(1), work)?
    };
    let denominator = WideInt::from_u128(1).shl(precision, work)?;
    Ok(RationalBounds {
        lower: WideFrac::new(root, denominator.clone(), work)?,
        upper: WideFrac::new(upper, denominator, work)?,
    })
}

/// Integer Newton iteration starts above the root and decreases until its
/// fixed point (or the lower half of a two-cycle) is the floor square root.
fn integer_sqrt(value: &WideInt, work: &mut WorkBudget) -> Result<WideInt, WideError> {
    if value.is_zero() {
        return Ok(WideInt::from_u128(0));
    }
    let mut root = WideInt::from_u128(1).shl(value.bit_len().div_ceil(2), work)?;
    loop {
        let quotient = value.div_rem(&root, work)?.0;
        let next = root.add(&quotient, work)?.shr_trunc(1, work)?.0;
        if next.cmp(&root, work)? != Ordering::Less {
            return Ok(root);
        }
        root = next;
    }
}
