//! Outward fixed-point intervals for the §8.4 log/exp proof.
//!
//! Every arithmetic result encloses the mathematical operation. Sixteen guard
//! bits separate intermediate rounding from the prescribed series-tail target.
use super::{Compounding, GroupedLeg};
use crate::money::wide::{WideError, WideFrac, WideInt, WorkBudget};
use crate::units::Ratio;
use std::cmp::Ordering;

#[derive(Clone)]
struct Dyadic {
    lo: WideInt,
    hi: WideInt,
    bits: usize,
}
fn down_div(n: &WideInt, d: &WideInt, work: &mut WorkBudget) -> Result<WideInt, WideError> {
    let (q, r) = n.div_rem(d, work)?;
    if r.is_negative() {
        q.sub(&WideInt::from_u128(1), work)
    } else {
        Ok(q)
    }
}
fn up_div(n: &WideInt, d: &WideInt, work: &mut WorkBudget) -> Result<WideInt, WideError> {
    let (q, r) = n.div_rem(d, work)?;
    if !r.is_negative() && !r.is_zero() {
        q.add(&WideInt::from_u128(1), work)
    } else {
        Ok(q)
    }
}
fn shift_bound(
    n: &WideInt,
    bits: usize,
    upward: bool,
    work: &mut WorkBudget,
) -> Result<WideInt, WideError> {
    let (q, remainder) = n.shr_trunc(bits, work)?;
    if remainder && upward && !n.is_negative() {
        q.add(&WideInt::from_u128(1), work)
    } else if remainder && !upward && n.is_negative() {
        q.sub(&WideInt::from_u128(1), work)
    } else {
        Ok(q)
    }
}
impl Dyadic {
    fn constant(n: i128, bits: usize, work: &mut WorkBudget) -> Result<Self, WideError> {
        let v = WideInt::from_i128(n).shl(bits, work)?;
        Ok(Self {
            lo: v.clone(),
            hi: v,
            bits,
        })
    }
    fn from_frac(value: &WideFrac, bits: usize, work: &mut WorkBudget) -> Result<Self, WideError> {
        let n = value.numerator().shl(bits, work)?;
        Ok(Self {
            lo: down_div(&n, value.denominator(), work)?,
            hi: up_div(&n, value.denominator(), work)?,
            bits,
        })
    }
    fn add(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        Ok(Self {
            lo: self.lo.add(&other.lo, work)?,
            hi: self.hi.add(&other.hi, work)?,
            bits: self.bits,
        })
    }
    fn negated(&self) -> Self {
        Self {
            lo: self.hi.negated(),
            hi: self.lo.negated(),
            bits: self.bits,
        }
    }
    fn sub(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        self.add(&other.negated(), work)
    }
    fn mul_int(&self, n: i128, work: &mut WorkBudget) -> Result<Self, WideError> {
        let k = WideInt::from_i128(n);
        self.mul_wide(&k, work)
    }
    fn mul_wide(&self, k: &WideInt, work: &mut WorkBudget) -> Result<Self, WideError> {
        let a = self.lo.mul(k, work)?;
        let b = self.hi.mul(k, work)?;
        Ok(if k.is_negative() {
            Self {
                lo: b,
                hi: a,
                bits: self.bits,
            }
        } else {
            Self {
                lo: a,
                hi: b,
                bits: self.bits,
            }
        })
    }
    fn mul(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        let products = [
            self.lo.mul(&other.lo, work)?,
            self.lo.mul(&other.hi, work)?,
            self.hi.mul(&other.lo, work)?,
            self.hi.mul(&other.hi, work)?,
        ];
        let mut lo = products[0].clone();
        let mut hi = products[0].clone();
        for v in &products[1..] {
            if v.cmp(&lo, work)? == Ordering::Less {
                lo = v.clone();
            }
            if v.cmp(&hi, work)? == Ordering::Greater {
                hi = v.clone();
            }
        }
        Ok(Self {
            lo: shift_bound(&lo, self.bits, false, work)?,
            hi: shift_bound(&hi, self.bits, true, work)?,
            bits: self.bits,
        })
    }
    fn div_small(&self, n: u32, work: &mut WorkBudget) -> Result<Self, WideError> {
        let d = WideInt::from_u128(u128::from(n));
        Ok(Self {
            lo: down_div(&self.lo, &d, work)?,
            hi: up_div(&self.hi, &d, work)?,
            bits: self.bits,
        })
    }
    /// The denominator interval must be strictly positive.
    fn div_positive(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        if other.lo.is_negative() || other.lo.is_zero() {
            return Err(WideError::DivisionByZero);
        }
        let nums = [self.lo.shl(self.bits, work)?, self.hi.shl(self.bits, work)?];
        let mut low: Option<WideInt> = None;
        let mut high: Option<WideInt> = None;
        for n in &nums {
            for d in [&other.lo, &other.hi] {
                let lo = down_div(n, d, work)?;
                let hi = up_div(n, d, work)?;
                if match &low {
                    Some(x) => lo.cmp(x, work)? == Ordering::Less,
                    None => true,
                } {
                    low = Some(lo);
                }
                if match &high {
                    Some(x) => hi.cmp(x, work)? == Ordering::Greater,
                    None => true,
                } {
                    high = Some(hi);
                }
            }
        }
        Ok(Self {
            lo: low.expect("four endpoints"),
            hi: high.expect("four endpoints"),
            bits: self.bits,
        })
    }
    fn max_abs(&self, work: &mut WorkBudget) -> Result<WideInt, WideError> {
        let a = self.lo.abs();
        let b = self.hi.abs();
        Ok(if a.cmp(&b, work)? == Ordering::Greater {
            a
        } else {
            b
        })
    }
    fn fractions(self, work: &mut WorkBudget) -> Result<(WideFrac, WideFrac), WideError> {
        let d = WideInt::from_u128(1).shl(self.bits, work)?;
        Ok((
            WideFrac::new(self.lo, d.clone(), work)?,
            WideFrac::new(self.hi, d, work)?,
        ))
    }
}

/// z is exact and lies in [0, 1/3]. Each term and the remaining positive
/// atanh-series tail is bounded independently of machine transcendental code.
fn log_series(z: &WideFrac, precision: usize, work: &mut WorkBudget) -> Result<Dyadic, WideError> {
    let bits = precision + 16;
    if z.is_zero() {
        return Dyadic::constant(0, bits, work);
    }
    let z = Dyadic::from_frac(z, bits, work)?;
    let z2 = z.mul(&z, work)?;
    let one = Dyadic::constant(1, bits, work)?;
    let divisor = one.sub(&z2, work)?;
    let target = WideInt::from_u128(1).shl(bits - (precision + 2), work)?;
    let mut sum = Dyadic::constant(0, bits, work)?;
    let mut power = z;
    let mut k = 1_u32;
    loop {
        sum = sum.add(&power.div_small(k, work)?, work)?;
        power = power.mul(&z2, work)?;
        k = k.checked_add(2).ok_or(WideError::LimbLimit)?;
        let tail = power
            .mul_int(2, work)?
            .div_small(k, work)?
            .div_positive(&divisor, work)?;
        if tail.hi.cmp(&target, work)? != Ordering::Greater {
            let sum = sum.mul_int(2, work)?;
            return Ok(Dyadic {
                lo: sum.lo,
                hi: sum.hi.add(&tail.hi, work)?,
                bits,
            });
        }
    }
}
fn log_one_plus(rate: Ratio, precision: usize, work: &mut WorkBudget) -> Result<Dyadic, WideError> {
    // Keep the original components and operation order: reducing a newly
    // constructed fraction here would change discount-v1's recorded work.
    log_positive_parts(
        WideInt::from_i128(i128::from(rate.den()) + i128::from(rate.num())),
        WideInt::from_u128(u128::from(rate.den())),
        precision,
        work,
    )
}

pub(super) fn log_positive(
    value: &WideFrac,
    precision: usize,
    work: &mut WorkBudget,
) -> Result<(WideFrac, WideFrac), WideError> {
    log_positive_parts(
        value.numerator().clone(),
        value.denominator().clone(),
        precision,
        work,
    )?
    .fractions(work)
}

/// Normalize n/d to [1, 2), then use ln(n/d) = 2 atanh(z) + exponent ln(2).
/// Both callers have admitted a strictly positive numerator and denominator.
fn log_positive_parts(
    mut n: WideInt,
    mut d: WideInt,
    precision: usize,
    work: &mut WorkBudget,
) -> Result<Dyadic, WideError> {
    let mut exponent = n.bit_len() as i32 - d.bit_len() as i32;
    if exponent >= 0 {
        d = d.shl(exponent as usize, work)?;
    } else {
        n = n.shl((-exponent) as usize, work)?;
    }
    if n.cmp(&d, work)? == Ordering::Less {
        n = n.shl(1, work)?;
        exponent -= 1;
    }
    let z = WideFrac::new(n.sub(&d, work)?, n.add(&d, work)?, work)?;
    let base = log_series(&z, precision, work)?;
    if exponent == 0 {
        return Ok(base);
    }
    let z2 = WideFrac::new(WideInt::from_u128(1), WideInt::from_u128(3), work)?;
    base.add(
        &log_series(&z2, precision, work)?.mul_int(i128::from(exponent), work)?,
        work,
    )
}
fn exp(mut x: Dyadic, precision: usize, work: &mut WorkBudget) -> Result<Dyadic, WideError> {
    let bits = x.bits;
    let one = Dyadic::constant(1, bits, work)?;
    let target = WideInt::from_u128(1).shl(bits - (precision + 2), work)?;
    let mut halvings = 0_usize;
    while x.max_abs(work)?.cmp(&one.hi, work)? == Ordering::Greater {
        x = x.div_small(2, work)?;
        halvings += 1;
    }
    let magnitude = x.max_abs(work)?;
    let magnitude = Dyadic {
        lo: magnitude.clone(),
        hi: magnitude,
        bits,
    };
    let mut sum = one.clone();
    let mut term = one.clone();
    let mut abs_term = one;
    let mut n = 0_u32;
    let mut result = loop {
        n = n.checked_add(1).ok_or(WideError::LimbLimit)?;
        abs_term = abs_term.mul(&magnitude, work)?.div_small(n, work)?;
        let tail = abs_term.mul_int(3, work)?;
        if tail.hi.cmp(&target, work)? != Ordering::Greater {
            let lo = sum.lo.sub(&tail.hi, work)?;
            break Dyadic {
                lo: if lo.is_negative() {
                    WideInt::from_u128(0)
                } else {
                    lo
                },
                hi: sum.hi.add(&tail.hi, work)?,
                bits,
            };
        }
        term = term.mul(&x, work)?.div_small(n, work)?;
        sum = sum.add(&term, work)?;
    };
    for _ in 0..halvings {
        result = result.mul(&result, work)?;
    }
    Ok(result)
}

pub(super) fn aggregate(
    legs: &[GroupedLeg],
    rate: Ratio,
    compounding: Compounding,
    exact: &WideFrac,
    precision: usize,
    work: &mut WorkBudget,
) -> Result<(WideFrac, WideFrac), WideError> {
    let bits = precision + 16;
    let growth = if compounding == Compounding::Annual {
        log_one_plus(rate, precision, work)?
    } else {
        Dyadic::from_frac(&WideFrac::from_ratio(rate), bits, work)?
    };
    let mut result = Dyadic::from_frac(exact, bits, work)?;
    for leg in legs {
        let time = WideFrac::new(
            WideInt::from_i128(leg.at.num()),
            WideInt::from_u128(u128::from(leg.at.den())),
            work,
        )?;
        let time = Dyadic::from_frac(&time, bits, work)?;
        let exponent = growth.mul(&time, work)?.negated();
        let factor = exp(exponent, precision, work)?;
        result = result.add(&factor.mul_wide(&leg.amount, work)?, work)?;
    }
    result.fractions(work)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::money::RoundingRule;
    #[test]
    fn exp_bounds_contain_one_and_known_rational_power() {
        let mut work = WorkBudget::default();
        let x = Dyadic::constant(0, 80, &mut work).unwrap();
        let (lo, hi) = exp(x, 64, &mut work).unwrap().fractions(&mut work).unwrap();
        assert_eq!(lo, WideFrac::integer(1));
        assert_eq!(hi, WideFrac::integer(1));
        let logarithm = log_one_plus(Ratio::new(1, 20).unwrap(), 64, &mut work).unwrap();
        let (lo, hi) = exp(logarithm, 64, &mut work)
            .unwrap()
            .fractions(&mut work)
            .unwrap();
        let truth = WideFrac::from_ratio(Ratio::new(21, 20).unwrap());
        assert_ne!(lo.cmp(&truth, &mut work).unwrap(), Ordering::Greater);
        assert_ne!(hi.cmp(&truth, &mut work).unwrap(), Ordering::Less);
        assert_eq!(
            lo.mul(&WideFrac::integer(100_000), &mut work)
                .unwrap()
                .round(RoundingRule::HalfEven, &mut work)
                .unwrap(),
            105_000
        );
    }
    #[test]
    fn outward_path_contains_exact_rational_truth_and_tightens() {
        for (num, den, years) in [(1, 20, 30), (-3, 4, 10), (3, 2, -5)] {
            let mut work = WorkBudget::default();
            let rate = Ratio::new(num, den).unwrap();
            let leg = GroupedLeg {
                amount: WideInt::from_u128(1000),
                at: crate::time::YearFraction::new_checked(years, 1).unwrap(),
            };
            let factor = WideFrac::new(
                WideInt::from_i128(i128::from(den)),
                WideInt::from_i128(i128::from(den + num)),
                &mut work,
            )
            .unwrap()
            .pow(years, &mut work)
            .unwrap();
            let truth = factor.mul(&WideFrac::integer(1000), &mut work).unwrap();
            let (lo, hi) = aggregate(
                std::slice::from_ref(&leg),
                rate,
                Compounding::Annual,
                &WideFrac::integer(0),
                64,
                &mut work,
            )
            .unwrap();
            assert_ne!(lo.cmp(&truth, &mut work).unwrap(), Ordering::Greater);
            assert_ne!(hi.cmp(&truth, &mut work).unwrap(), Ordering::Less);
            let (lo2, hi2) = aggregate(
                std::slice::from_ref(&leg),
                rate,
                Compounding::Annual,
                &WideFrac::integer(0),
                128,
                &mut work,
            )
            .unwrap();
            assert_ne!(lo2.cmp(&truth, &mut work).unwrap(), Ordering::Greater);
            assert_ne!(hi2.cmp(&truth, &mut work).unwrap(), Ordering::Less);
            assert_ne!(lo2.cmp(&lo, &mut work).unwrap(), Ordering::Less);
            assert_ne!(hi2.cmp(&hi, &mut work).unwrap(), Ordering::Greater);
        }
    }
}
