//! Pure `std`-only arbitrary-precision integer ([`BigUint`], [`BigInt`]) and exact rational
//! ([`BigRat`]) arithmetic for `BD-137` stage-5 overlay (`fforest-geo::vector::overlay`).
//!
//! Strictly zero floating-point arithmetic (`f32`/`f64`) anywhere in this module.

use std::cmp::Ordering;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Arbitrary-precision unsigned integer stored as little-endian base-`2^32` limbs.
/// Canonical invariant: no trailing zero limbs (`0` is represented as `limbs.is_empty()`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BigUint {
    limbs: Vec<u32>,
}

impl BigUint {
    pub fn zero() -> Self {
        Self { limbs: Vec::new() }
    }

    pub fn one() -> Self {
        Self { limbs: vec![1] }
    }

    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    pub fn is_odd(&self) -> bool {
        self.limbs.first().is_some_and(|&w| (w & 1) == 1)
    }

    fn normalize(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    pub fn from_u64(v: u64) -> Self {
        if v == 0 {
            return Self::zero();
        }
        let lo = v as u32;
        let hi = (v >> 32) as u32;
        if hi == 0 {
            Self { limbs: vec![lo] }
        } else {
            Self {
                limbs: vec![lo, hi],
            }
        }
    }

    pub fn from_u128(v: u128) -> Self {
        if v == 0 {
            return Self::zero();
        }
        let mut limbs = Vec::with_capacity(4);
        let mut rem = v;
        while rem > 0 {
            limbs.push(rem as u32);
            rem >>= 32;
        }
        Self { limbs }
    }

    pub fn to_u64(&self) -> Option<u64> {
        match self.limbs.len() {
            0 => Some(0),
            1 => Some(u64::from(self.limbs[0])),
            2 => Some(u64::from(self.limbs[0]) | (u64::from(self.limbs[1]) << 32)),
            _ => None,
        }
    }

    pub fn bit_len(&self) -> usize {
        let Some(&top) = self.limbs.last() else {
            return 0;
        };
        (self.limbs.len() - 1) * 32 + (32 - top.leading_zeros() as usize)
    }

    fn bit(&self, idx: usize) -> bool {
        let word = idx / 32;
        let bit = idx % 32;
        self.limbs
            .get(word)
            .is_some_and(|&w| ((w >> bit) & 1) != 0)
    }

    fn set_bit(&mut self, idx: usize) {
        let word = idx / 32;
        let bit = idx % 32;
        if word >= self.limbs.len() {
            self.limbs.resize(word + 1, 0);
        }
        self.limbs[word] |= 1u32 << bit;
    }

    pub fn trailing_zeros(&self) -> usize {
        for (i, &w) in self.limbs.iter().enumerate() {
            if w != 0 {
                return i * 32 + w.trailing_zeros() as usize;
            }
        }
        0
    }

    pub fn shl1(&mut self) {
        if self.is_zero() {
            return;
        }
        let mut carry = 0u32;
        for w in &mut self.limbs {
            let next_carry = *w >> 31;
            *w = (*w << 1) | carry;
            carry = next_carry;
        }
        if carry != 0 {
            self.limbs.push(carry);
        }
    }

    pub fn shl_bits(&self, bits: usize) -> Self {
        if self.is_zero() || bits == 0 {
            return self.clone();
        }
        let word_shift = bits / 32;
        let bit_shift = bits % 32;
        let mut out = vec![0u32; self.limbs.len() + word_shift + usize::from(bit_shift != 0)];
        if bit_shift == 0 {
            out[word_shift..word_shift + self.limbs.len()].copy_from_slice(&self.limbs);
        } else {
            let mut carry = 0u32;
            for (i, &w) in self.limbs.iter().enumerate() {
                out[i + word_shift] = (w << bit_shift) | carry;
                carry = w >> (32 - bit_shift);
            }
            if carry != 0 {
                out[self.limbs.len() + word_shift] = carry;
            }
        }
        let mut res = Self { limbs: out };
        res.normalize();
        res
    }

    pub fn shr_bits(&self, bits: usize) -> Self {
        if self.is_zero() || bits == 0 {
            return self.clone();
        }
        let word_shift = bits / 32;
        let bit_shift = bits % 32;
        if word_shift >= self.limbs.len() {
            return Self::zero();
        }
        let remaining = self.limbs.len() - word_shift;
        let mut out = vec![0u32; remaining];
        if bit_shift == 0 {
            out.copy_from_slice(&self.limbs[word_shift..]);
        } else {
            for (i, slot) in out.iter_mut().enumerate() {
                let lo = self.limbs[i + word_shift] >> bit_shift;
                let hi = self
                    .limbs
                    .get(i + word_shift + 1)
                    .map_or(0, |&w| w << (32 - bit_shift));
                *slot = lo | hi;
            }
        }
        let mut res = Self { limbs: out };
        res.normalize();
        res
    }

    pub fn add_ref(&self, rhs: &Self) -> Self {
        let max_len = self.limbs.len().max(rhs.limbs.len());
        let mut out = Vec::with_capacity(max_len + 1);
        let mut carry = 0u64;
        for i in 0..max_len {
            let a = u64::from(self.limbs.get(i).copied().unwrap_or(0));
            let b = u64::from(rhs.limbs.get(i).copied().unwrap_or(0));
            let sum = a + b + carry;
            out.push(sum as u32);
            carry = sum >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        Self { limbs: out }
    }

    /// Exact subtraction requiring `self >= rhs`.
    pub fn sub_ref(&self, rhs: &Self) -> Self {
        debug_assert!(self >= rhs);
        let mut out = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0i64;
        for (i, &limb) in self.limbs.iter().enumerate() {
            let a = i64::from(limb);
            let b = i64::from(rhs.limbs.get(i).copied().unwrap_or(0));
            let mut diff = a - b - borrow;
            if diff < 0 {
                diff += 1i64 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(diff as u32);
        }
        let mut res = Self { limbs: out };
        res.normalize();
        res
    }

    pub fn mul_ref(&self, rhs: &Self) -> Self {
        if self.is_zero() || rhs.is_zero() {
            return Self::zero();
        }
        let mut out = vec![0u32; self.limbs.len() + rhs.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let a64 = u64::from(a);
            let mut carry = 0u64;
            for (j, &b) in rhs.limbs.iter().enumerate() {
                let prod = a64 * u64::from(b) + u64::from(out[i + j]) + carry;
                out[i + j] = prod as u32;
                carry = prod >> 32;
            }
            out[i + rhs.limbs.len()] = carry as u32;
        }
        let mut res = Self { limbs: out };
        res.normalize();
        res
    }

    /// Exact Euclidean `(quotient, remainder)` for `rhs > 0`.
    pub fn div_rem(&self, rhs: &Self) -> (Self, Self) {
        assert!(!rhs.is_zero(), "BigUint division by zero");
        match self.cmp(rhs) {
            Ordering::Less => return (Self::zero(), self.clone()),
            Ordering::Equal => return (Self::one(), Self::zero()),
            Ordering::Greater => {}
        }
        // Fast path when both fit in u128.
        if self.limbs.len() <= 4 && rhs.limbs.len() <= 4 {
            let mut a = 0u128;
            for (i, &w) in self.limbs.iter().enumerate() {
                a |= u128::from(w) << (32 * i);
            }
            let mut b = 0u128;
            for (i, &w) in rhs.limbs.iter().enumerate() {
                b |= u128::from(w) << (32 * i);
            }
            return (Self::from_u128(a / b), Self::from_u128(a % b));
        }
        // Exact binary long division for arbitrary limb counts.
        let mut q = Self::zero();
        let mut r = Self::zero();
        for bit_idx in (0..self.bit_len()).rev() {
            r.shl1();
            if self.bit(bit_idx) {
                if r.limbs.is_empty() {
                    r.limbs.push(1);
                } else {
                    r.limbs[0] |= 1;
                }
            }
            if r >= *rhs {
                r = r.sub_ref(rhs);
                q.set_bit(bit_idx);
            }
        }
        q.normalize();
        r.normalize();
        (q, r)
    }

    /// Stein's binary GCD (exact, zero division).
    pub fn gcd(&self, other: &Self) -> Self {
        if self.is_zero() {
            return other.clone();
        }
        if other.is_zero() {
            return self.clone();
        }
        let tz_a = self.trailing_zeros();
        let tz_b = other.trailing_zeros();
        let shift = tz_a.min(tz_b);
        let mut a = self.shr_bits(tz_a);
        let mut b = other.shr_bits(tz_b);
        while !b.is_zero() {
            b = b.shr_bits(b.trailing_zeros());
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            b = b.sub_ref(&a);
        }
        a.shl_bits(shift)
    }
}

impl Ord for BigUint {
    fn cmp(&self, other: &Self) -> Ordering {
        self.limbs.len().cmp(&other.limbs.len()).then_with(|| {
            for (&a, &b) in self.limbs.iter().rev().zip(other.limbs.iter().rev()) {
                match a.cmp(&b) {
                    Ordering::Equal => continue,
                    non_eq => return non_eq,
                }
            }
            Ordering::Equal
        })
    }
}

impl PartialOrd for BigUint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Arbitrary-precision signed integer (`neg == false` whenever `mag.is_zero()`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BigInt {
    neg: bool,
    mag: BigUint,
}

impl BigInt {
    pub fn zero() -> Self {
        Self {
            neg: false,
            mag: BigUint::zero(),
        }
    }

    pub fn one() -> Self {
        Self {
            neg: false,
            mag: BigUint::one(),
        }
    }

    pub fn from_i64(v: i64) -> Self {
        if v == 0 {
            Self::zero()
        } else {
            Self {
                neg: v < 0,
                mag: BigUint::from_u64(v.unsigned_abs()),
            }
        }
    }

    pub fn from_i128(v: i128) -> Self {
        if v == 0 {
            Self::zero()
        } else {
            Self {
                neg: v < 0,
                mag: BigUint::from_u128(v.unsigned_abs()),
            }
        }
    }

    pub fn from_u64(v: u64) -> Self {
        Self {
            neg: false,
            mag: BigUint::from_u64(v),
        }
    }

    pub fn from_parts(neg: bool, mag: BigUint) -> Self {
        if mag.is_zero() {
            Self::zero()
        } else {
            Self { neg, mag }
        }
    }

    pub fn is_zero(&self) -> bool {
        self.mag.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.neg && !self.mag.is_zero()
    }

    pub fn is_positive(&self) -> bool {
        !self.neg && !self.mag.is_zero()
    }

    pub fn abs_mag(&self) -> &BigUint {
        &self.mag
    }

    pub fn neg_ref(&self) -> Self {
        Self::from_parts(!self.neg, self.mag.clone())
    }

    pub fn add_ref(&self, rhs: &Self) -> Self {
        if self.neg == rhs.neg {
            Self::from_parts(self.neg, self.mag.add_ref(&rhs.mag))
        } else {
            match self.mag.cmp(&rhs.mag) {
                Ordering::Equal => Self::zero(),
                Ordering::Greater => Self::from_parts(self.neg, self.mag.sub_ref(&rhs.mag)),
                Ordering::Less => Self::from_parts(rhs.neg, rhs.mag.sub_ref(&self.mag)),
            }
        }
    }

    pub fn sub_ref(&self, rhs: &Self) -> Self {
        self.add_ref(&rhs.neg_ref())
    }

    pub fn mul_ref(&self, rhs: &Self) -> Self {
        if self.is_zero() || rhs.is_zero() {
            return Self::zero();
        }
        Self::from_parts(self.neg ^ rhs.neg, self.mag.mul_ref(&rhs.mag))
    }

    pub fn to_i64(&self) -> Option<i64> {
        let u = self.mag.to_u64()?;
        if self.neg {
            if u == (i64::MAX as u64) + 1 {
                Some(i64::MIN)
            } else {
                i64::try_from(u).ok().map(|v| -v)
            }
        } else {
            i64::try_from(u).ok()
        }
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.neg, other.neg) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self.mag.cmp(&other.mag),
            (true, true) => other.mag.cmp(&self.mag),
        }
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Exact arbitrary-precision rational number (`den >= 1`, `gcd(|num|, den) == 1`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BigRat {
    num: BigInt,
    den: BigUint,
}

impl BigRat {
    pub fn zero() -> Self {
        Self {
            num: BigInt::zero(),
            den: BigUint::one(),
        }
    }

    pub fn one() -> Self {
        Self {
            num: BigInt::one(),
            den: BigUint::one(),
        }
    }

    pub fn from_i64(v: i64) -> Self {
        Self {
            num: BigInt::from_i64(v),
            den: BigUint::one(),
        }
    }

    pub fn from_i128(v: i128) -> Self {
        Self {
            num: BigInt::from_i128(v),
            den: BigUint::one(),
        }
    }

    pub fn from_u64(v: u64) -> Self {
        Self {
            num: BigInt::from_u64(v),
            den: BigUint::one(),
        }
    }

    pub fn from_i64_pair(num: i64, den: i64) -> Self {
        Self::new(BigInt::from_i64(num), BigInt::from_i64(den))
    }

    pub fn new(num: BigInt, den: BigInt) -> Self {
        assert!(!den.is_zero(), "BigRat denominator cannot be zero");
        if num.is_zero() {
            return Self::zero();
        }
        let neg = num.neg ^ den.neg;
        let g = num.mag.gcd(&den.mag);
        let (n_red, _) = num.mag.div_rem(&g);
        let (d_red, _) = den.mag.div_rem(&g);
        Self {
            num: BigInt::from_parts(neg, n_red),
            den: d_red,
        }
    }

    fn from_num_den_uint(num: BigInt, den: BigUint) -> Self {
        assert!(!den.is_zero(), "BigRat denominator cannot be zero");
        if num.is_zero() {
            return Self::zero();
        }
        let g = num.mag.gcd(&den);
        let (n_red, _) = num.mag.div_rem(&g);
        let (d_red, _) = den.div_rem(&g);
        Self {
            num: BigInt::from_parts(num.neg, n_red),
            den: d_red,
        }
    }

    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    pub fn is_positive(&self) -> bool {
        self.num.is_positive()
    }

    pub fn is_negative(&self) -> bool {
        self.num.is_negative()
    }

    pub fn abs(&self) -> Self {
        Self {
            num: BigInt::from_parts(false, self.num.mag.clone()),
            den: self.den.clone(),
        }
    }

    pub fn add_ref(&self, rhs: &Self) -> Self {
        if self.is_zero() {
            return rhs.clone();
        }
        if rhs.is_zero() {
            return self.clone();
        }
        if self.den == rhs.den {
            return Self::from_num_den_uint(self.num.add_ref(&rhs.num), self.den.clone());
        }
        let a = self.num.mul_ref(&BigInt::from_parts(false, rhs.den.clone()));
        let b = rhs.num.mul_ref(&BigInt::from_parts(false, self.den.clone()));
        let num = a.add_ref(&b);
        let den = self.den.mul_ref(&rhs.den);
        Self::from_num_den_uint(num, den)
    }

    pub fn sub_ref(&self, rhs: &Self) -> Self {
        self.add_ref(&rhs.neg_ref())
    }

    pub fn neg_ref(&self) -> Self {
        Self {
            num: self.num.neg_ref(),
            den: self.den.clone(),
        }
    }

    pub fn mul_ref(&self, rhs: &Self) -> Self {
        if self.is_zero() || rhs.is_zero() {
            return Self::zero();
        }
        let num = self.num.mul_ref(&rhs.num);
        let den = self.den.mul_ref(&rhs.den);
        Self::from_num_den_uint(num, den)
    }

    pub fn div_ref(&self, rhs: &Self) -> Self {
        assert!(!rhs.is_zero(), "BigRat division by zero");
        if self.is_zero() {
            return Self::zero();
        }
        let num = self.num.mul_ref(&BigInt::from_parts(rhs.num.neg, rhs.den.clone()));
        let den = self.den.mul_ref(&rhs.num.mag);
        Self::from_num_den_uint(num, den)
    }

    pub fn div_u64(&self, k: u64) -> Self {
        assert!(k != 0, "BigRat division by zero");
        if self.is_zero() {
            return Self::zero();
        }
        let den = self.den.mul_ref(&BigUint::from_u64(k));
        Self::from_num_den_uint(self.num.clone(), den)
    }

    /// Exact IEEE half-to-even rounding to `i64` (zero floating-point).
    pub fn round_ties_even_i64(&self) -> Option<i64> {
        let (mut q, r) = self.num.mag.div_rem(&self.den);
        let mut two_r = r;
        two_r.shl1();
        match two_r.cmp(&self.den) {
            Ordering::Less => {}
            Ordering::Greater => {
                q = q.add_ref(&BigUint::one());
            }
            Ordering::Equal => {
                if q.is_odd() {
                    q = q.add_ref(&BigUint::one());
                }
            }
        }
        BigInt::from_parts(self.num.neg, q).to_i64()
    }

    /// For a non-negative rational `self >= 0`, return `(floor(self), self - floor(self))`.
    pub fn floor_and_rem_u64(&self) -> Option<(u64, Self)> {
        if self.is_negative() {
            return None;
        }
        let (q, r) = self.num.mag.div_rem(&self.den);
        let floor_u64 = q.to_u64()?;
        let rem = Self::from_num_den_uint(BigInt::from_parts(false, r), self.den.clone());
        Some((floor_u64, rem))
    }
}

impl Ord for BigRat {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.num.neg != other.num.neg {
            return if self.num.neg {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        if self.den == other.den {
            return self.num.cmp(&other.num);
        }
        let lhs = self
            .num
            .mul_ref(&BigInt::from_parts(false, other.den.clone()));
        let rhs = other
            .num
            .mul_ref(&BigInt::from_parts(false, self.den.clone()));
        lhs.cmp(&rhs)
    }
}

impl PartialOrd for BigRat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Add for BigRat {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        self.add_ref(&rhs)
    }
}

impl Sub for BigRat {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self.sub_ref(&rhs)
    }
}

impl Mul for BigRat {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        self.mul_ref(&rhs)
    }
}

impl Div for BigRat {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        self.div_ref(&rhs)
    }
}

impl Neg for BigRat {
    type Output = Self;
    fn neg(self) -> Self {
        self.neg_ref()
    }
}
