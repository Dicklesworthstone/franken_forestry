//! Exact, basis-aware money and bounded discount arithmetic (BD-039/653).
//!
//! Amounts keep their immutable accounting unit version and economic basis.
//! Non-mantissa inputs require one explicit rounding record. The arithmetic is
//! pure and performs no I/O, ledger posting or external unit admission.
mod amount;
mod basis;
mod codec;
pub mod discount;
pub mod fa_laws;
pub mod fx;
pub mod post;
pub mod wide;
pub use crate::time::DayCount;
use crate::{
    ids::RoundingSiteId,
    units::{ExactQty, UnitsError},
};
pub use amount::{DatedCash, FaUnitRef, FaUnitScales, Money, MoneyRoundingRecord};
pub use basis::{Financing, MoneyBasis, MoneyBasisBook, MoneyBasisId, PriceLevel, TaxBasis};
pub use discount::{
    Compounding, DiscountBounds, DiscountOutcome, DiscountRecord, RateClaim, RateSource,
};
pub use fx::{
    DiscoveryEstimate, FxClaim, FxRateTypeId, discover_continuous, rebase_fx,
    round_interval_outward,
};

/// Catalogue-backed failure plus the offending input details. No money is
/// produced by a failed operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyError {
    pub refusal: crate::refusal::Refusal,
    pub detail: String,
}
impl MoneyError {
    pub(crate) fn new(
        code: crate::refusal::RefusalCode,
        field: &str,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            refusal: crate::refusal::Refusal::at(code, field)
                .expect("completed money refusal and static locator"),
            detail: detail.into(),
        }
    }
    pub fn code(&self) -> crate::refusal::RefusalCode {
        self.refusal.code()
    }
}
impl std::fmt::Display for MoneyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code(), self.detail)
    }
}
impl std::error::Error for MoneyError {}
impl From<wide::WideError> for MoneyError {
    fn from(value: wide::WideError) -> Self {
        Self::new(value.code(), "money.arithmetic", value.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RoundingRule {
    HalfUp = 1,
    HalfDown = 2,
    HalfEven = 3,
    HalfAwayFromZero = 4,
    HalfTowardZero = 5,
    Ceiling = 6,
    Floor = 7,
    TowardZero = 8,
    AwayFromZero = 9,
}
impl RoundingRule {
    pub const ALL: &'static [Self] = &[
        Self::HalfUp,
        Self::HalfDown,
        Self::HalfEven,
        Self::HalfAwayFromZero,
        Self::HalfTowardZero,
        Self::Ceiling,
        Self::Floor,
        Self::TowardZero,
        Self::AwayFromZero,
    ];
    pub const fn from_id(id: u8) -> Option<Self> {
        match id {
            1 => Some(Self::HalfUp),
            2 => Some(Self::HalfDown),
            3 => Some(Self::HalfEven),
            4 => Some(Self::HalfAwayFromZero),
            5 => Some(Self::HalfTowardZero),
            6 => Some(Self::Ceiling),
            7 => Some(Self::Floor),
            8 => Some(Self::TowardZero),
            9 => Some(Self::AwayFromZero),
            _ => None,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rounding {
    pub rule: RoundingRule,
    pub scale: u8,
    pub site: RoundingSiteId,
}
impl Rounding {
    pub fn validate(&self) -> Result<(), UnitsError> {
        let s = self.site.as_str();
        if s.is_empty() || s.trim() != s || s.chars().any(char::is_control) {
            return Err(UnitsError::UndeclaredRounding);
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoundingInput {
    F64Bits(u64),
    Exact(ExactQty),
    /// Reduced fraction: signed numerator then positive denominator; each is a
    /// sign byte (0 positive, 1 negative), u16le limb count and u32le limbs.
    Fraction(Vec<u8>),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundingRecord {
    pub site: RoundingSiteId,
    pub rule: RoundingRule,
    pub scale: u8,
    pub input: RoundingInput,
    pub output: ExactQty,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounding_law_ids_are_stable() {
        for (index, rule) in RoundingRule::ALL.iter().enumerate() {
            assert_eq!(*rule as usize, index + 1);
            assert_eq!(RoundingRule::from_id(index as u8 + 1), Some(*rule));
        }
        assert_eq!(RoundingRule::from_id(0), None);
        assert_eq!(RoundingRule::from_id(10), None);
    }
}
