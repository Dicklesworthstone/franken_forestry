//! Bounded exact rational arithmetic and canonical §10.6 ratio strings.
use super::UnitsError;
use std::{cmp::Ordering, fmt, num::NonZeroU64, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ratio {
    num: i64,
    den: NonZeroU64,
}
impl Ratio {
    pub const ZERO: Self = Self {
        num: 0,
        den: NonZeroU64::MIN,
    };
    pub const ONE: Self = Self {
        num: 1,
        den: NonZeroU64::MIN,
    };
    /// Normalize signs and reduce before checking the storage bounds.
    pub fn new(num: i64, den: i64) -> Result<Self, UnitsError> {
        if den == 0 {
            return Err(UnitsError::ZeroDenominator);
        }
        let n = if den < 0 {
            -i128::from(num)
        } else {
            i128::from(num)
        };
        Self::from_wide(n, u128::from(den.unsigned_abs())).ok_or(UnitsError::Overflow)
    }
    pub fn from_parts(num: i64, den: u64) -> Result<Self, UnitsError> {
        if den == 0 {
            return Err(UnitsError::ZeroDenominator);
        }
        Self::from_wide(i128::from(num), u128::from(den)).ok_or(UnitsError::Overflow)
    }
    pub const fn num(self) -> i64 {
        self.num
    }
    pub const fn den(self) -> u64 {
        self.den.get()
    }
    pub(super) fn from_wide(num: i128, den: u128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        if num == 0 {
            return Some(Self::ZERO);
        }
        let g = gcd(num.unsigned_abs(), den);
        let magnitude = num.unsigned_abs() / g;
        let n = if num < 0 && magnitude == 1_u128 << 63 {
            i64::MIN
        } else {
            let n = i64::try_from(magnitude).ok()?;
            if num < 0 { -n } else { n }
        };
        Some(Self {
            num: n,
            den: NonZeroU64::new(u64::try_from(den / g).ok()?)?,
        })
    }
    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        self.add_sub(rhs, false)
    }
    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.add_sub(rhs, true)
    }
    fn add_sub(self, rhs: Self, subtract: bool) -> Option<Self> {
        let g = gcd(self.den() as u128, rhs.den() as u128) as u64;
        let a = i128::from(self.num) * i128::from(rhs.den() / g);
        let b = i128::from(rhs.num) * i128::from(self.den() / g);
        let n = if subtract {
            a.checked_sub(b)?
        } else {
            a.checked_add(b)?
        };
        Self::from_wide(n, u128::from(self.den() / g) * u128::from(rhs.den()))
    }
    pub fn checked_mul(self, rhs: Self) -> Option<Self> {
        let a = gcd(self.num.unsigned_abs() as u128, rhs.den() as u128);
        let b = gcd(rhs.num.unsigned_abs() as u128, self.den() as u128);
        let n = (i128::from(self.num) / a as i128) * (i128::from(rhs.num) / b as i128);
        Self::from_wide(n, (self.den() as u128 / b) * (rhs.den() as u128 / a))
    }
    pub fn checked_div(self, rhs: Self) -> Option<Self> {
        if rhs.num == 0 {
            return None;
        }
        let a = gcd(
            self.num.unsigned_abs() as u128,
            rhs.num.unsigned_abs() as u128,
        );
        let b = gcd(self.den() as u128, rhs.den() as u128);
        let n = (i128::from(self.num) / a as i128) * (rhs.den() as u128 / b) as i128;
        let n = if rhs.num < 0 { n.checked_neg()? } else { n };
        Self::from_wide(
            n,
            (self.den() as u128 / b) * (rhs.num.unsigned_abs() as u128 / a),
        )
    }
    pub fn checked_neg(self) -> Option<Self> {
        Some(Self {
            num: self.num.checked_neg()?,
            den: self.den,
        })
    }
    /// Explicit approximation for a floating-point physical kernel.
    pub fn as_f64(self) -> f64 {
        self.num as f64 / self.den() as f64
    }
}
pub(super) fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}
impl Ord for Ratio {
    fn cmp(&self, rhs: &Self) -> Ordering {
        (i128::from(self.num) * i128::from(rhs.den()))
            .cmp(&(i128::from(rhs.num) * i128::from(self.den())))
    }
}
impl PartialOrd for Ratio {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}
impl fmt::Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}
impl FromStr for Ratio {
    type Err = UnitsError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (n, d) = text.split_once('/').ok_or(UnitsError::NonCanonicalRatio)?;
        let n = n.parse().map_err(|_| UnitsError::NonCanonicalRatio)?;
        let d = d.parse().map_err(|_| UnitsError::NonCanonicalRatio)?;
        let value = Self::from_parts(n, d).map_err(|_| UnitsError::NonCanonicalRatio)?;
        if value.to_string() != text {
            return Err(UnitsError::NonCanonicalRatio);
        }
        Ok(value)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_edges_reduce_before_range_check() {
        assert_eq!(Ratio::new(i64::MIN, i64::MIN), Ok(Ratio::ONE));
        assert_eq!(Ratio::new(i64::MIN, -1), Err(UnitsError::Overflow));
        assert_eq!(Ratio::new(0, i64::MIN), Ok(Ratio::ZERO));
        assert_eq!(Ratio::new(-6, -8).unwrap().to_string(), "3/4");
        assert_eq!(Ratio::new(1, 0), Err(UnitsError::ZeroDenominator));
        assert_eq!(
            Ratio::from_parts(i64::MIN, u64::MAX).unwrap().num(),
            i64::MIN
        );
    }
    #[test]
    fn canonical_parser_never_repairs() {
        for bad in [
            "1", "1/0", "+1/2", "-0/1", "00/1", "0/2", "2/4", "1/-2", "1/+2", "1/02", " 1/2",
            "1/2 ", "1/2/3",
        ] {
            assert_eq!(
                bad.parse::<Ratio>(),
                Err(UnitsError::NonCanonicalRatio),
                "{bad}"
            );
        }
        for good in [
            "0/1",
            "1/2",
            "-3/20",
            "-9223372036854775808/1",
            "1/18446744073709551615",
        ] {
            assert_eq!(good.parse::<Ratio>().unwrap().to_string(), good);
        }
    }
    #[test]
    fn arithmetic_cancels_before_narrowing() {
        let a = Ratio::from_parts(i64::MAX, u64::MAX).unwrap();
        assert_eq!(a.checked_div(a), Some(Ratio::ONE));
        assert_eq!(a.checked_sub(a), Some(Ratio::ZERO));
        assert_eq!(
            Ratio::new(i64::MIN, 1)
                .unwrap()
                .checked_mul(Ratio::new(-1, 2).unwrap()),
            Some(Ratio::new(1_i64 << 62, 1).unwrap())
        );
        assert_eq!(
            Ratio::new(i64::MAX, 1).unwrap().checked_add(Ratio::ONE),
            None
        );
        assert_eq!(Ratio::ONE.checked_div(Ratio::ZERO), None);
    }
    #[test]
    fn small_integer_oracle() {
        for a in -12..=12 {
            for b in 1..=12 {
                for c in -12..=12 {
                    for d in 1..=12 {
                        let x = Ratio::new(a, b).unwrap();
                        let y = Ratio::new(c, d).unwrap();
                        assert_eq!(x.cmp(&y), (a * d).cmp(&(c * b)));
                        assert_eq!(
                            x.checked_add(y),
                            Some(Ratio::new(a * d + c * b, b * d).unwrap())
                        );
                        assert_eq!(
                            x.checked_sub(y),
                            Some(Ratio::new(a * d - c * b, b * d).unwrap())
                        );
                        assert_eq!(x.checked_mul(y), Some(Ratio::new(a * c, b * d).unwrap()));
                        if c != 0 {
                            assert_eq!(x.checked_div(y), Some(Ratio::new(a * d, b * c).unwrap()));
                        }
                    }
                }
            }
        }
    }
}
