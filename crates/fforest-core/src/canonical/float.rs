//! Exact shortest binary64-to-decimal conversion.
//!
//! The search intersects decimal grids (one through seventeen significant
//! digits) with the exact IEEE-754 rounding interval of the input. It chooses
//! the nearest admissible decimal, breaking a tie with an even significand.
//! All interval and distance comparisons use integers. No float formatting,
//! logarithm, host rounding mode or libc conversion determines the digits.
//!
//! The midpoint below an exact power of two has half the usual spacing; both
//! endpoints are included precisely when the input significand is even.
//! Subnormals and the finite/infinite boundary use the same integer formulas.
//! ES2015 fixed/exponential notation is applied after shortest digits are found.
//! Reference: RFC 8785 §3.2.2.3 and Appendix B (number spelling only).

use super::Error;
use std::cmp::Ordering;

/// Format a finite f64 using ES2015's shortest round-trip decimal representation.
pub fn format_f64(value: f64) -> Result<String, Error> {
    if !value.is_finite() {
        return Err(Error::new(0, "nonfinite floating-point number"));
    }
    if value == 0.0 {
        return Ok("0".to_owned());
    }
    let bits = value.to_bits();
    let raw_exp = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    let (mantissa, exponent) = if raw_exp == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1_u64 << 52), raw_exp - 1023 - 52)
    };
    let k = decimal_exponent(mantissa, exponent);

    // Four-times mantissas let all exact midpoints share one binary exponent.
    let middle = 4 * mantissa;
    let lower = middle - if fraction != 0 || raw_exp <= 1 { 2 } else { 1 };
    let upper = middle + 2;
    let inclusive = mantissa & 1 == 0;
    let (factor, denominator) = scale(exponent - 2, k);
    let mut exact = factor.times(middle);
    let mut low = factor.times(lower);
    let mut high = factor.times(upper);
    let mut decimal_power = k;

    for _digits in 1..=17 {
        let (floor, remainder) = exact.div_rem_u64(&denominator);
        let admits = |candidate: u64| {
            let scaled = denominator.times(candidate);
            let a = scaled.cmp(&low);
            let b = scaled.cmp(&high);
            (a == Ordering::Greater || (inclusive && a == Ordering::Equal))
                && (b == Ordering::Less || (inclusive && b == Ordering::Equal))
        };
        let down = admits(floor);
        let up = admits(floor + 1);
        let candidate = match (down, up) {
            (true, false) => Some(floor),
            (false, true) => Some(floor + 1),
            (true, true) => Some(match remainder.times(2).cmp(&denominator) {
                Ordering::Less => floor,
                Ordering::Greater => floor + 1,
                Ordering::Equal => floor + (floor & 1),
            }),
            (false, false) => None,
        };
        if let Some(mut significand) = candidate {
            while significand % 10 == 0 {
                significand /= 10;
                decimal_power += 1;
            }
            return Ok(render(significand, decimal_power, bits >> 63 != 0));
        }
        exact.mul_assign(10);
        low.mul_assign(10);
        high.mul_assign(10);
        decimal_power -= 1;
    }
    // Every binary64 value has a round-trip representation of <=17 digits.
    // Keep the public encoder fallible even if that invariant is ever broken.
    Err(Error::new(
        0,
        "failed to enclose binary64 with seventeen decimal digits",
    ))
}

fn decimal_exponent(mantissa: u64, exponent: i32) -> i32 {
    let binary_order = 63 - mantissa.leading_zeros() as i32 + exponent;
    // A close rational lower approximation to log10(2); exact comparisons
    // below correct the estimate, including subnormal and power-ten boundaries.
    let mut k = (binary_order * 78913).div_euclid(262144);
    loop {
        let (factor, den) = scale(exponent, k);
        let num = factor.times(mantissa);
        if num < den {
            k -= 1;
        } else if num >= den.times(10) {
            k += 1;
        } else {
            return k;
        }
    }
}

/// factor/denominator = 2^binary_power / 10^decimal_power.
///
/// Canceling powers of two before constructing integers keeps intermediates
/// below 1200 bits for every binary64 input.
fn scale(binary_power: i32, decimal_power: i32) -> (Nat, Nat) {
    let mut numerator = Nat::from_u64(1);
    let mut denominator = Nat::from_u64(1);
    if decimal_power < 0 {
        for _ in 0..-decimal_power {
            numerator.mul_assign(5);
        }
    } else {
        for _ in 0..decimal_power {
            denominator.mul_assign(5);
        }
    }
    let shift = binary_power - decimal_power;
    if shift < 0 {
        denominator.shl_assign((-shift) as usize);
    } else {
        numerator.shl_assign(shift as usize);
    }
    (numerator, denominator)
}

fn render(significand: u64, decimal_power: i32, negative: bool) -> String {
    let digits = significand.to_string();
    let length = digits.len() as i32;
    let point = length + decimal_power;
    let mut out = String::with_capacity(25);
    if negative {
        out.push('-');
    }
    if length <= point && point <= 21 {
        out.push_str(&digits);
        for _ in length..point {
            out.push('0');
        }
    } else if point > 0 && point <= 21 {
        out.push_str(&digits[..point as usize]);
        out.push('.');
        out.push_str(&digits[point as usize..]);
    } else if point > -6 && point <= 0 {
        out.push_str("0.");
        for _ in point..0 {
            out.push('0');
        }
        out.push_str(&digits);
    } else {
        out.push_str(&digits[..1]);
        if length > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        let e = point - 1;
        out.push(if e < 0 { '-' } else { '+' });
        out.push_str(&e.unsigned_abs().to_string());
    }
    out
}

/// A small unsigned integer, little-endian base 2^32. Only operations needed
/// by the bounded binary64 conversion are exposed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Nat(Vec<u32>);

impl Nat {
    fn from_u64(n: u64) -> Self {
        let mut result = Self(vec![n as u32, (n >> 32) as u32]);
        result.normalize();
        result
    }

    fn normalize(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    fn bits(&self) -> usize {
        self.0.last().map_or(0, |last| {
            (self.0.len() - 1) * 32 + (32 - last.leading_zeros()) as usize
        })
    }

    fn times(&self, multiplier: u64) -> Self {
        let mut out = self.clone();
        out.mul_assign(multiplier);
        out
    }

    fn mul_assign(&mut self, multiplier: u64) {
        if multiplier == 0 {
            self.0.clear();
            return;
        }
        let mut carry = 0_u128;
        for digit in &mut self.0 {
            let product = u128::from(*digit) * u128::from(multiplier) + carry;
            *digit = product as u32;
            carry = product >> 32;
        }
        while carry != 0 {
            self.0.push(carry as u32);
            carry >>= 32;
        }
    }

    fn shl_assign(&mut self, shift: usize) {
        if self.0.is_empty() || shift == 0 {
            return;
        }
        let whole = shift / 32;
        let partial = shift % 32;
        if partial > 0 {
            let mut carry = 0_u64;
            for digit in &mut self.0 {
                let n = (u64::from(*digit) << partial) | carry;
                *digit = n as u32;
                carry = n >> 32;
            }
            if carry != 0 {
                self.0.push(carry as u32);
            }
        }
        if whole > 0 {
            self.0.splice(..0, std::iter::repeat_n(0, whole));
        }
    }

    fn shr_one(&mut self) {
        let mut carry = 0;
        for digit in self.0.iter_mut().rev() {
            let next = *digit & 1;
            *digit = (*digit >> 1) | (carry << 31);
            carry = next;
        }
        self.normalize();
    }

    fn sub_assign(&mut self, rhs: &Self) {
        debug_assert!(*self >= *rhs);
        let mut borrow = false;
        for (i, digit) in self.0.iter_mut().enumerate() {
            let (a, b1) = digit.overflowing_sub(*rhs.0.get(i).unwrap_or(&0));
            let (b, b2) = a.overflowing_sub(u32::from(borrow));
            *digit = b;
            borrow = b1 || b2;
        }
        debug_assert!(!borrow);
        self.normalize();
    }

    /// Division with a small quotient. The search's quotient has <=17 decimal
    /// digits by construction; denominator is nonzero.
    fn div_rem_u64(&self, denominator: &Self) -> (u64, Self) {
        debug_assert!(!denominator.0.is_empty());
        let mut remainder = self.clone();
        if remainder < *denominator {
            return (0, remainder);
        }
        let shift = remainder.bits() - denominator.bits();
        debug_assert!(shift < 64);
        let mut divisor = denominator.clone();
        divisor.shl_assign(shift);
        let mut quotient = 0;
        for bit in (0..=shift).rev() {
            if remainder >= divisor {
                remainder.sub_assign(&divisor);
                quotient |= 1_u64 << bit;
            }
            divisor.shr_one();
        }
        (quotient, remainder)
    }
}

impl Ord for Nat {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}
impl PartialOrd for Nat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
