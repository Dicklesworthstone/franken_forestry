//! Safe, work-bounded multiword integers and reduced fractions (§8.4).
//!
//! The limb algorithms follow the existing exact-quantity workspace, with
//! fallible limits and an explicit budget suitable for caller-supplied rates.
//! Arithmetic never falls back to floating point or silently truncates limbs.
use super::RoundingRule;
use crate::{refusal, units::Ratio};
use std::{cmp::Ordering, fmt};

pub const MAX_LIMBS: usize = 128;
pub const DEFAULT_WORK_LIMIT: u64 = 1 << 24;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WideError {
    WorkLimit { limit: u64, used: u64 },
    InvalidWorkLimit,
    LimbLimit,
    InvalidEncoding,
    DivisionByZero,
    OutOfRange,
}
impl WideError {
    pub const fn code(&self) -> refusal::RefusalCode {
        match self {
            Self::InvalidEncoding => refusal::code(218),
            Self::DivisionByZero => refusal::code(210),
            Self::OutOfRange => refusal::code(111),
            _ => refusal::code(242),
        }
    }
    pub fn refusal(&self) -> refusal::Refusal {
        refusal::Refusal::at(self.code(), "money.arithmetic")
            .expect("completed refusal and locator")
    }
}
impl fmt::Display for WideError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.code())
    }
}
impl std::error::Error for WideError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkBudget {
    limit: u64,
    used: u64,
}
impl Default for WorkBudget {
    fn default() -> Self {
        Self {
            limit: DEFAULT_WORK_LIMIT,
            used: 0,
        }
    }
}
impl WorkBudget {
    /// Callers may lower discount-v1's registered work limit, never raise it.
    pub fn new(limit: u64) -> Result<Self, WideError> {
        if limit > DEFAULT_WORK_LIMIT {
            return Err(WideError::InvalidWorkLimit);
        }
        Ok(Self { limit, used: 0 })
    }
    pub const fn limit(&self) -> u64 {
        self.limit
    }
    pub const fn used(&self) -> u64 {
        self.used
    }
    pub(crate) fn debit(&mut self, count: usize) -> Result<(), WideError> {
        let next = self
            .used
            .checked_add(count as u64)
            .ok_or(WideError::WorkLimit {
                limit: self.limit,
                used: self.used,
            })?;
        if next > self.limit {
            return Err(WideError::WorkLimit {
                limit: self.limit,
                used: self.used,
            });
        }
        self.used = next;
        Ok(())
    }
}

/// Canonical sign/magnitude integer. Zero has no limbs and is never negative.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WideInt {
    negative: bool,
    limbs: Vec<u32>,
}
impl WideInt {
    pub fn from_i128(n: i128) -> Self {
        let mut result = Self::from_u128(n.unsigned_abs());
        result.negative = n < 0;
        result
    }
    pub fn from_u128(mut n: u128) -> Self {
        let mut limbs = Vec::new();
        while n != 0 {
            limbs.push(n as u32);
            n >>= 32;
        }
        Self {
            negative: false,
            limbs,
        }
    }
    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }
    pub fn is_negative(&self) -> bool {
        self.negative
    }
    pub fn limb_count(&self) -> usize {
        self.limbs.len()
    }
    pub fn bit_len(&self) -> usize {
        self.limbs.last().map_or(0, |v| {
            (self.limbs.len() - 1) * 32 + (32 - v.leading_zeros()) as usize
        })
    }
    pub fn abs(&self) -> Self {
        Self {
            negative: false,
            limbs: self.limbs.clone(),
        }
    }
    pub fn negated(&self) -> Self {
        Self {
            negative: !self.negative && !self.is_zero(),
            limbs: self.limbs.clone(),
        }
    }
    fn normalize(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
        if self.is_zero() {
            self.negative = false;
        }
    }
    fn mag_cmp(&self, other: &Self) -> Ordering {
        self.limbs
            .len()
            .cmp(&other.limbs.len())
            .then_with(|| self.limbs.iter().rev().cmp(other.limbs.iter().rev()))
    }
    pub fn cmp(&self, other: &Self, work: &mut WorkBudget) -> Result<Ordering, WideError> {
        work.debit(self.limbs.len().max(other.limbs.len()))?;
        Ok(if self.negative != other.negative {
            other.negative.cmp(&self.negative)
        } else if self.negative {
            other.mag_cmp(self)
        } else {
            self.mag_cmp(other)
        })
    }
    fn add_magnitude(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        let count = self.limbs.len().max(other.limbs.len());
        let mut limbs = Vec::with_capacity(count);
        let mut carry = 0_u64;
        for i in 0..count {
            work.debit(1)?;
            let n = u64::from(self.limbs.get(i).copied().unwrap_or(0))
                + u64::from(other.limbs.get(i).copied().unwrap_or(0))
                + carry;
            limbs.push(n as u32);
            carry = n >> 32;
        }
        if carry != 0 {
            if count == MAX_LIMBS {
                return Err(WideError::LimbLimit);
            }
            work.debit(1)?;
            limbs.push(carry as u32);
        }
        Ok(Self {
            negative: false,
            limbs,
        })
    }
    /// The caller has compared magnitudes, so subtraction cannot underflow.
    fn sub_magnitude(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        let mut limbs = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0_i64;
        for (i, &a) in self.limbs.iter().enumerate() {
            work.debit(1)?;
            let n = i64::from(a) - i64::from(other.limbs.get(i).copied().unwrap_or(0)) - borrow;
            limbs.push(n as u32);
            borrow = i64::from(n < 0);
        }
        let mut result = Self {
            negative: false,
            limbs,
        };
        result.normalize();
        Ok(result)
    }
    pub fn add(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        let (mut result, negative) = if self.negative == other.negative {
            (self.add_magnitude(other, work)?, self.negative)
        } else {
            work.debit(self.limbs.len().max(other.limbs.len()))?;
            if self.mag_cmp(other) != Ordering::Less {
                (self.sub_magnitude(other, work)?, self.negative)
            } else {
                (other.sub_magnitude(self, work)?, other.negative)
            }
        };
        result.negative = negative && !result.is_zero();
        Ok(result)
    }
    pub fn sub(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        self.add(&other.negated(), work)
    }
    pub fn mul(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        if self.is_zero() || other.is_zero() {
            return Ok(Self::from_u128(0));
        }
        let count = self.limbs.len() + other.limbs.len();
        if count > MAX_LIMBS {
            return Err(WideError::LimbLimit);
        }
        let mut limbs = vec![0; count];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0_u64;
            for (j, &b) in other.limbs.iter().enumerate() {
                // One product and two additions, charged before execution.
                work.debit(3)?;
                let n = u64::from(a) * u64::from(b) + u64::from(limbs[i + j]) + carry;
                limbs[i + j] = n as u32;
                carry = n >> 32;
            }
            limbs[i + other.limbs.len()] = carry as u32;
        }
        let mut result = Self {
            negative: self.negative != other.negative,
            limbs,
        };
        result.normalize();
        Ok(result)
    }
    pub fn shl(&self, bits: usize, work: &mut WorkBudget) -> Result<Self, WideError> {
        if self.is_zero() || bits == 0 {
            return Ok(self.clone());
        }
        let total = self
            .bit_len()
            .checked_add(bits)
            .ok_or(WideError::LimbLimit)?;
        if total > MAX_LIMBS * 32 {
            return Err(WideError::LimbLimit);
        }
        let words = bits / 32;
        let shift = bits % 32;
        let mut limbs = vec![0; words];
        let mut carry = 0_u64;
        for &v in &self.limbs {
            work.debit(1)?;
            let n = (u64::from(v) << shift) | carry;
            limbs.push(n as u32);
            carry = n >> 32;
        }
        if carry != 0 {
            limbs.push(carry as u32);
        }
        Ok(Self {
            negative: self.negative,
            limbs,
        })
    }
    /// Truncate division by 2^bits, retaining whether a fraction was discarded.
    pub(crate) fn shr_trunc(
        &self,
        bits: usize,
        work: &mut WorkBudget,
    ) -> Result<(Self, bool), WideError> {
        if bits == 0 {
            return Ok((self.clone(), false));
        }
        if bits >= self.bit_len() {
            return Ok((Self::from_u128(0), !self.is_zero()));
        }
        let words = bits / 32;
        let shift = bits % 32;
        work.debit(self.limbs.len())?;
        let discarded = self.limbs[..words].iter().any(|v| *v != 0)
            || (shift != 0 && self.limbs[words] & ((1_u32 << shift) - 1) != 0);
        let mut limbs = Vec::with_capacity(self.limbs.len() - words);
        for i in words..self.limbs.len() {
            let lower = self.limbs[i] >> shift;
            let upper = if shift == 0 {
                0
            } else {
                self.limbs.get(i + 1).copied().unwrap_or(0) << (32 - shift)
            };
            limbs.push(lower | upper);
        }
        let mut result = Self {
            negative: self.negative,
            limbs,
        };
        result.normalize();
        Ok((result, discarded))
    }
    /// Division truncates toward zero; the remainder has the dividend's sign.
    pub fn div_rem(&self, den: &Self, work: &mut WorkBudget) -> Result<(Self, Self), WideError> {
        if den.is_zero() {
            return Err(WideError::DivisionByZero);
        }
        work.debit(self.limbs.len().max(den.limbs.len()))?;
        if self.mag_cmp(den) == Ordering::Less {
            return Ok((Self::from_u128(0), self.clone()));
        }
        if den.limbs.len() == 1 {
            let mut limbs = vec![0; self.limbs.len()];
            let mut remainder = 0_u64;
            for i in (0..self.limbs.len()).rev() {
                work.debit(3)?;
                let value = (remainder << 32) | u64::from(self.limbs[i]);
                limbs[i] = (value / u64::from(den.limbs[0])) as u32;
                remainder = value % u64::from(den.limbs[0]);
            }
            let mut q = Self {
                negative: self.negative != den.negative,
                limbs,
            };
            q.normalize();
            let mut r = Self::from_u128(u128::from(remainder));
            r.negative = self.negative && !r.is_zero();
            return Ok((q, r));
        }
        let mut quotient = Self {
            negative: self.negative != den.negative,
            limbs: vec![0; self.limbs.len()],
        };
        let mut remainder = Self::from_u128(0);
        for bit in (0..self.bit_len()).rev() {
            remainder = remainder.shl(1, work)?;
            if self.limbs[bit / 32] & (1 << (bit % 32)) != 0 {
                remainder = remainder.add_magnitude(&Self::from_u128(1), work)?;
            }
            work.debit(remainder.limbs.len().max(den.limbs.len()))?;
            if remainder.mag_cmp(den) != Ordering::Less {
                remainder = remainder.sub_magnitude(den, work)?;
                work.debit(1)?;
                quotient.limbs[bit / 32] |= 1 << (bit % 32);
            }
        }
        quotient.normalize();
        remainder.negative = self.negative && !remainder.is_zero();
        Ok((quotient, remainder))
    }
    pub fn gcd(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        let mut a = self.abs();
        let mut b = other.abs();
        while !b.is_zero() {
            let (_, r) = a.div_rem(&b, work)?;
            a = b;
            b = r;
        }
        Ok(a)
    }
    pub fn pow(&self, mut exponent: u128, work: &mut WorkBudget) -> Result<Self, WideError> {
        let mut result = Self::from_u128(1);
        let mut base = self.clone();
        while exponent != 0 {
            if exponent & 1 != 0 {
                result = result.mul(&base, work)?;
            }
            exponent >>= 1;
            if exponent != 0 {
                base = base.mul(&base, work)?;
            }
        }
        Ok(result)
    }
    pub fn to_i128(&self) -> Result<i128, WideError> {
        if self.limbs.len() > 4 {
            return Err(WideError::OutOfRange);
        }
        let mut n = 0_u128;
        for &v in self.limbs.iter().rev() {
            n = (n << 32) | u128::from(v);
        }
        if self.negative && n == 1_u128 << 127 {
            return Ok(i128::MIN);
        }
        let n = i128::try_from(n).map_err(|_| WideError::OutOfRange)?;
        Ok(if self.negative { -n } else { n })
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(3 + 4 * self.limbs.len());
        out.push(u8::from(self.negative));
        out.extend_from_slice(&(self.limbs.len() as u16).to_le_bytes());
        for &v in &self.limbs {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out
    }
    fn decode_prefix(bytes: &[u8]) -> Result<(Self, usize), WideError> {
        if bytes.len() < 3 || bytes[0] > 1 {
            return Err(WideError::InvalidEncoding);
        }
        let count = usize::from(u16::from_le_bytes([bytes[1], bytes[2]]));
        if count > MAX_LIMBS {
            return Err(WideError::InvalidEncoding);
        }
        let len = 3 + 4 * count;
        if bytes.len() < len || (count == 0 && bytes[0] != 0) {
            return Err(WideError::InvalidEncoding);
        }
        let limbs: Vec<_> = bytes[3..len]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|v| u32::from_le_bytes(*v))
            .collect();
        if limbs.last() == Some(&0) {
            return Err(WideError::InvalidEncoding);
        }
        Ok((
            Self {
                negative: bytes[0] == 1,
                limbs,
            },
            len,
        ))
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WideError> {
        let (n, count) = Self::decode_prefix(bytes)?;
        if count != bytes.len() {
            return Err(WideError::InvalidEncoding);
        }
        Ok(n)
    }
}

/// A reduced exact fraction with a strictly positive denominator.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WideFrac {
    num: WideInt,
    den: WideInt,
}
impl WideFrac {
    pub fn integer(value: i128) -> Self {
        Self {
            num: WideInt::from_i128(value),
            den: WideInt::from_u128(1),
        }
    }
    pub fn from_ratio(value: Ratio) -> Self {
        Self {
            num: WideInt::from_i128(i128::from(value.num())),
            den: WideInt::from_u128(u128::from(value.den())),
        }
    }
    pub fn new(num: WideInt, den: WideInt, work: &mut WorkBudget) -> Result<Self, WideError> {
        if den.is_zero() {
            return Err(WideError::DivisionByZero);
        }
        let num = if den.is_negative() {
            num.negated()
        } else {
            num
        };
        let den = den.abs();
        let g = num.gcd(&den, work)?;
        Ok(Self {
            num: num.div_rem(&g, work)?.0,
            den: den.div_rem(&g, work)?.0,
        })
    }
    pub fn numerator(&self) -> &WideInt {
        &self.num
    }
    pub fn denominator(&self) -> &WideInt {
        &self.den
    }
    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }
    pub fn is_negative(&self) -> bool {
        self.num.is_negative()
    }
    pub fn negated(&self) -> Self {
        Self {
            num: self.num.negated(),
            den: self.den.clone(),
        }
    }
    pub fn abs(&self) -> Self {
        Self {
            num: self.num.abs(),
            den: self.den.clone(),
        }
    }
    pub fn add(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        let g = self.den.gcd(&other.den, work)?;
        let left = self.den.div_rem(&g, work)?.0;
        let right = other.den.div_rem(&g, work)?.0;
        let n = self
            .num
            .mul(&right, work)?
            .add(&other.num.mul(&left, work)?, work)?;
        // Only the shared gcd can cancel from an otherwise reduced sum.
        let cancel = n.gcd(&g, work)?;
        let num = n.div_rem(&cancel, work)?.0;
        let den = left.mul(&other.den.div_rem(&cancel, work)?.0, work)?;
        Ok(Self { num, den })
    }
    pub fn sub(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        self.add(&other.negated(), work)
    }
    pub fn mul(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        let a = self.num.gcd(&other.den, work)?;
        let b = other.num.gcd(&self.den, work)?;
        Ok(Self {
            num: self
                .num
                .div_rem(&a, work)?
                .0
                .mul(&other.num.div_rem(&b, work)?.0, work)?,
            den: self
                .den
                .div_rem(&b, work)?
                .0
                .mul(&other.den.div_rem(&a, work)?.0, work)?,
        })
    }
    pub fn div(&self, other: &Self, work: &mut WorkBudget) -> Result<Self, WideError> {
        if other.is_zero() {
            return Err(WideError::DivisionByZero);
        }
        let num = if other.num.is_negative() {
            other.den.negated()
        } else {
            other.den.clone()
        };
        self.mul(
            &Self {
                num,
                den: other.num.abs(),
            },
            work,
        )
    }
    pub fn pow(&self, exponent: i128, work: &mut WorkBudget) -> Result<Self, WideError> {
        if exponent < 0 && self.is_zero() {
            return Err(WideError::DivisionByZero);
        }
        let num = self.num.pow(exponent.unsigned_abs(), work)?;
        let den = self.den.pow(exponent.unsigned_abs(), work)?;
        if exponent < 0 {
            Ok(Self {
                num: if num.is_negative() {
                    den.negated()
                } else {
                    den
                },
                den: num.abs(),
            })
        } else {
            Ok(Self { num, den })
        }
    }
    pub fn cmp(&self, other: &Self, work: &mut WorkBudget) -> Result<Ordering, WideError> {
        let g = self.den.gcd(&other.den, work)?;
        self.num
            .mul(&other.den.div_rem(&g, work)?.0, work)?
            .cmp(&other.num.mul(&self.den.div_rem(&g, work)?.0, work)?, work)
    }
    /// Round in the fraction's unit. Money callers convert to minor units first.
    pub fn round(&self, rule: RoundingRule, work: &mut WorkBudget) -> Result<i128, WideError> {
        self.round_wide(rule, work)?.to_i128()
    }
    pub(crate) fn round_wide(
        &self,
        rule: RoundingRule,
        work: &mut WorkBudget,
    ) -> Result<WideInt, WideError> {
        let (mut q, remainder) = self.num.abs().div_rem(&self.den, work)?;
        if !remainder.is_zero() {
            let compare = remainder.add(&remainder, work)?.cmp(&self.den, work)?;
            let greater = compare == Ordering::Greater;
            let tie = compare == Ordering::Equal;
            let negative = self.num.is_negative();
            let increment = match rule {
                RoundingRule::HalfUp => greater || (tie && !negative),
                RoundingRule::HalfDown => greater || (tie && negative),
                RoundingRule::HalfEven => {
                    greater || (tie && q.limbs.first().is_some_and(|x| x & 1 != 0))
                }
                RoundingRule::HalfAwayFromZero => greater || tie,
                RoundingRule::HalfTowardZero => greater,
                RoundingRule::Ceiling => !negative,
                RoundingRule::Floor => negative,
                RoundingRule::TowardZero => false,
                RoundingRule::AwayFromZero => true,
            };
            if increment {
                q = q.add(&WideInt::from_u128(1), work)?;
            }
        }
        if self.num.is_negative() {
            q = q.negated();
        }
        Ok(q)
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = self.num.to_bytes();
        out.extend_from_slice(&self.den.to_bytes());
        out
    }
    pub fn from_bytes(bytes: &[u8], work: &mut WorkBudget) -> Result<Self, WideError> {
        let (num, n) = WideInt::decode_prefix(bytes)?;
        let (den, d) = WideInt::decode_prefix(&bytes[n..])?;
        if n + d != bytes.len() || den.is_negative() || den.is_zero() {
            return Err(WideError::InvalidEncoding);
        }
        let reduced = Self::new(num.clone(), den.clone(), work)?;
        if reduced.num != num || reduced.den != den {
            return Err(WideError::InvalidEncoding);
        }
        Ok(reduced)
    }
}

#[cfg(test)]
mod tests;
