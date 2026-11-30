//! Private bounded integer workspace for exact decimal conversion.
//!
//! Inputs are i128, finite binary64 and u8 decimal scales. Their largest
//! intermediate is under 64 u32 limbs; the 128-limb ceiling is checked before
//! resizing. This is not the public discount engine or its work-budget API.
use std::cmp::Ordering;
const MAX_LIMBS: usize = 128;
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Nat(Vec<u32>);
impl Nat {
    pub fn new(mut n: u128) -> Self {
        let mut v = Vec::new();
        while n != 0 {
            v.push(n as u32);
            n >>= 32;
        }
        Self(v)
    }
    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    pub fn is_odd(&self) -> bool {
        self.0.first().is_some_and(|v| v & 1 != 0)
    }
    fn normalize(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }
    pub fn bits(&self) -> usize {
        self.0.last().map_or(0, |v| {
            (self.0.len() - 1) * 32 + (32 - v.leading_zeros()) as usize
        })
    }
    fn bit(&self, index: usize) -> bool {
        self.0
            .get(index / 32)
            .is_some_and(|v| v & (1 << (index % 32)) != 0)
    }
    fn set_bit(&mut self, index: usize) {
        assert!(index / 32 < MAX_LIMBS, "bounded numerical workspace");
        if self.0.len() <= index / 32 {
            self.0.resize(index / 32 + 1, 0);
        }
        self.0[index / 32] |= 1 << (index % 32);
    }
    pub fn shl(&mut self, bits: usize) {
        if self.is_zero() || bits == 0 {
            return;
        }
        let words = bits / 32;
        let shift = bits % 32;
        assert!(
            self.0.len() + words + usize::from(shift != 0) <= MAX_LIMBS,
            "bounded numerical workspace"
        );
        let mut out = vec![0; words];
        let mut carry = 0_u64;
        for &v in &self.0 {
            let n = ((v as u64) << shift) | carry;
            out.push(n as u32);
            carry = n >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        self.0 = out;
    }
    pub fn add(&self, rhs: &Self) -> Self {
        let count = self.0.len().max(rhs.0.len());
        assert!(count < MAX_LIMBS, "bounded numerical workspace");
        let mut out = Vec::with_capacity(count + 1);
        let mut carry = 0_u64;
        for i in 0..count {
            let n = self.0.get(i).copied().unwrap_or(0) as u64
                + rhs.0.get(i).copied().unwrap_or(0) as u64
                + carry;
            out.push(n as u32);
            carry = n >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        Self(out)
    }
    pub fn sub(&self, rhs: &Self) -> Self {
        assert!(self >= rhs);
        let mut out = Vec::with_capacity(self.0.len());
        let mut borrow = 0_i64;
        for (i, &a) in self.0.iter().enumerate() {
            let b = rhs.0.get(i).copied().unwrap_or(0) as i64;
            let n = a as i64 - b - borrow;
            if n < 0 {
                out.push((n + (1_i64 << 32)) as u32);
                borrow = 1;
            } else {
                out.push(n as u32);
                borrow = 0;
            }
        }
        let mut result = Self(out);
        result.normalize();
        result
    }
    pub fn mul(&self, rhs: &Self) -> Self {
        if self.is_zero() || rhs.is_zero() {
            return Self::new(0);
        }
        assert!(
            self.0.len() + rhs.0.len() <= MAX_LIMBS,
            "bounded numerical workspace"
        );
        let mut out = vec![0; self.0.len() + rhs.0.len()];
        for (i, &a) in self.0.iter().enumerate() {
            let mut carry = 0_u64;
            for (j, &b) in rhs.0.iter().enumerate() {
                let n = a as u64 * b as u64 + out[i + j] as u64 + carry;
                out[i + j] = n as u32;
                carry = n >> 32;
            }
            out[i + rhs.0.len()] = carry as u32;
        }
        let mut result = Self(out);
        result.normalize();
        result
    }
    pub fn pow10(scale: u8) -> Self {
        let mut n = Self::new(1);
        for _ in 0..scale {
            n = n.mul(&Self::new(10));
        }
        n
    }
    pub fn div_rem(&self, den: &Self) -> (Self, Self) {
        assert!(!den.is_zero());
        if self < den {
            return (Self::new(0), self.clone());
        }
        let mut quotient = Self::new(0);
        let mut remainder = Self::new(0);
        for bit in (0..self.bits()).rev() {
            remainder.shl(1);
            if self.bit(bit) {
                remainder = remainder.add(&Self::new(1));
            }
            if &remainder >= den {
                remainder = remainder.sub(den);
                quotient.set_bit(bit);
            }
        }
        (quotient, remainder)
    }
    pub fn signed(&self, negative: bool) -> Option<i128> {
        if self.0.len() > 4 {
            return None;
        }
        let mut n = 0_u128;
        for &limb in self.0.iter().rev() {
            n = (n << 32) | limb as u128;
        }
        if negative && n == 1_u128 << 127 {
            return Some(i128::MIN);
        }
        let n = i128::try_from(n).ok()?;
        Some(if negative { -n } else { n })
    }
    pub fn encode(&self, negative: bool, out: &mut Vec<u8>) {
        out.push(u8::from(negative && !self.is_zero()));
        out.extend_from_slice(&(self.0.len() as u16).to_le_bytes());
        for limb in &self.0 {
            out.extend_from_slice(&limb.to_le_bytes());
        }
    }
}
impl Ord for Nat {
    fn cmp(&self, rhs: &Self) -> Ordering {
        self.0
            .len()
            .cmp(&rhs.0.len())
            .then_with(|| self.0.iter().rev().cmp(rhs.0.iter().rev()))
    }
}
impl PartialOrd for Nat {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}
pub(super) fn gcd(mut a: Nat, mut b: Nat) -> Nat {
    while !b.is_zero() {
        let (_, r) = a.div_rem(&b);
        a = b;
        b = r;
    }
    a
}
pub(super) fn fraction_bytes(n: &Nat, d: &Nat, negative: bool) -> Vec<u8> {
    let common = gcd(n.clone(), d.clone());
    let (n, _) = n.div_rem(&common);
    let (d, _) = d.div_rem(&common);
    let mut out = Vec::new();
    n.encode(negative, &mut out);
    d.encode(false, &mut out);
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arithmetic_matches_machine_integer_oracle() {
        for a in [0, 1, 2, u32::MAX as u128, 1_u128 << 64, u128::MAX / 65537] {
            for b in [1, 3, 37, 65537, u32::MAX as u128] {
                let n = Nat::new(a);
                let d = Nat::new(b);
                let (q, r) = n.div_rem(&d);
                assert_eq!(q.signed(false), i128::try_from(a / b).ok());
                assert_eq!(r.signed(false), Some((a % b) as i128));
                assert_eq!(q.mul(&d).add(&r), n);
            }
        }
        assert_eq!(Nat::new(1_u128 << 127).signed(true), Some(i128::MIN));
        assert_eq!(Nat::new(1_u128 << 127).signed(false), None);
    }
}
