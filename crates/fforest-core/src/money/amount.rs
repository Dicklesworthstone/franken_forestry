use super::{
    MoneyBasisBook, MoneyBasisId, MoneyError, Rounding,
    wide::{WideFrac, WideInt, WorkBudget},
};
use crate::{refusal, time::ForestTime};
use std::{cmp::Ordering, collections::BTreeMap};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FaUnitRef {
    pub code: String,
    pub version: u16,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Money {
    pub unit: FaUnitRef,
    pub basis: MoneyBasisId,
    pub mantissa: i128,
}
/// Exact major-unit input and the sole rounded result, retaining its actual
/// accounting unit and economic basis. No measurement-unit identifier is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyRoundingRecord {
    pub rounding: Rounding,
    pub input: Vec<u8>,
    pub output: Money,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedCash {
    pub amount: Money,
    pub settlement_at: ForestTime,
}

/// Immutable caller-admitted unit scales. No unverified FA pin or inferred
/// currency default is embedded. The admission layer owns source provenance.
#[derive(Debug, Clone)]
pub struct FaUnitScales {
    rows: BTreeMap<FaUnitRef, u8>,
}
impl FaUnitScales {
    pub fn from_rows(rows: impl IntoIterator<Item = (FaUnitRef, u8)>) -> Result<Self, MoneyError> {
        let mut out = BTreeMap::new();
        for (unit, scale) in rows {
            if unit.code.is_empty()
                || unit.code.trim() != unit.code
                || unit.code.chars().any(char::is_control)
            {
                return Err(MoneyError::new(
                    refusal::code(107),
                    "money.unit",
                    "invalid FA unit code",
                ));
            }
            if out.insert(unit.clone(), scale).is_some() {
                return Err(MoneyError::new(
                    refusal::code(115),
                    "money.unit",
                    format!(
                        "duplicate immutable FA unit {} version {}",
                        unit.code, unit.version
                    ),
                ));
            }
        }
        Ok(Self { rows: out })
    }
    pub fn scale(&self, unit: &FaUnitRef) -> Result<u8, MoneyError> {
        self.rows.get(unit).copied().ok_or_else(|| {
            MoneyError::new(
                refusal::code(107),
                "money.unit",
                format!("undeclared FA unit {} version {}", unit.code, unit.version),
            )
        })
    }
}
impl Money {
    pub fn from_minor_units(
        mantissa: i128,
        unit: FaUnitRef,
        basis: MoneyBasisId,
        book: &MoneyBasisBook,
        fa: &FaUnitScales,
    ) -> Result<Self, MoneyError> {
        fa.scale(&unit)?;
        book.get(basis)?;
        Ok(Self {
            unit,
            basis,
            mantissa,
        })
    }
    pub fn scale(&self, fa: &FaUnitScales) -> Result<u8, MoneyError> {
        fa.scale(&self.unit)
    }
    pub(crate) fn compatible(
        &self,
        rhs: &Self,
        book: &MoneyBasisBook,
        fa: &FaUnitScales,
    ) -> Result<(), MoneyError> {
        fa.scale(&self.unit)?;
        fa.scale(&rhs.unit)?;
        if self.unit.code != rhs.unit.code {
            return Err(MoneyError::new(
                refusal::code(116),
                "money.unit.code",
                "currencies require an applicable FxClaim with source, date and rate type",
            ));
        }
        if self.unit.version != rhs.unit.version {
            return Err(MoneyError::new(
                refusal::code(115),
                "money.unit.version",
                "immutable FA unit versions differ",
            ));
        }
        book.compatible(self.basis, rhs.basis)
    }
    pub fn checked_add(
        &self,
        rhs: &Self,
        book: &MoneyBasisBook,
        fa: &FaUnitScales,
    ) -> Result<Self, MoneyError> {
        self.compatible(rhs, book, fa)?;
        let mantissa = self.mantissa.checked_add(rhs.mantissa).ok_or_else(|| {
            MoneyError::new(
                refusal::code(111),
                "money.add",
                "sum exceeds i128 at the immutable FA scale",
            )
        })?;
        Ok(Self {
            mantissa,
            ..self.clone()
        })
    }
    pub fn checked_sub(
        &self,
        rhs: &Self,
        book: &MoneyBasisBook,
        fa: &FaUnitScales,
    ) -> Result<Self, MoneyError> {
        self.compatible(rhs, book, fa)?;
        let mantissa = self.mantissa.checked_sub(rhs.mantissa).ok_or_else(|| {
            MoneyError::new(
                refusal::code(111),
                "money.subtract",
                "difference exceeds i128 at the immutable FA scale",
            )
        })?;
        Ok(Self {
            mantissa,
            ..self.clone()
        })
    }
    pub fn checked_neg(
        &self,
        book: &MoneyBasisBook,
        fa: &FaUnitScales,
    ) -> Result<Self, MoneyError> {
        fa.scale(&self.unit)?;
        book.get(self.basis)?;
        let mantissa = self.mantissa.checked_neg().ok_or_else(|| {
            MoneyError::new(
                refusal::code(111),
                "money.negate",
                "negation exceeds i128 at the immutable FA scale",
            )
        })?;
        Ok(Self {
            mantissa,
            ..self.clone()
        })
    }
    pub fn cmp_value(
        &self,
        rhs: &Self,
        book: &MoneyBasisBook,
        fa: &FaUnitScales,
    ) -> Result<Ordering, MoneyError> {
        self.compatible(rhs, book, fa)?;
        Ok(self.mantissa.cmp(&rhs.mantissa))
    }
    /// The rational is in major currency units. Conversion to minor units is
    /// exact until the one declared rounding operation returned to the caller.
    pub fn from_fraction(
        value: &WideFrac,
        unit: FaUnitRef,
        basis: MoneyBasisId,
        rounding: Option<&Rounding>,
        book: &MoneyBasisBook,
        fa: &FaUnitScales,
        work: &mut WorkBudget,
    ) -> Result<(Self, MoneyRoundingRecord), MoneyError> {
        let scale = fa.scale(&unit)?;
        book.get(basis)?;
        let rounding = checked_rounding(rounding, scale)?;
        let factor = WideInt::from_u128(10).pow(u128::from(scale), work)?;
        let factor = WideFrac::new(factor, WideInt::from_u128(1), work)?;
        let mantissa = value.mul(&factor, work)?.round(rounding.rule, work)?;
        let output = Self {
            unit,
            basis,
            mantissa,
        };
        let record = MoneyRoundingRecord {
            rounding: rounding.clone(),
            input: value.to_bytes(),
            output: output.clone(),
        };
        Ok((output, record))
    }
}
pub(crate) fn checked_rounding(
    rounding: Option<&Rounding>,
    scale: u8,
) -> Result<&Rounding, MoneyError> {
    let rounding = rounding.ok_or_else(|| {
        MoneyError::new(
            refusal::code(121),
            "money.rounding",
            "one declared rounding rule is required",
        )
    })?;
    if rounding.scale != scale || rounding.validate().is_err() {
        return Err(MoneyError::new(
            refusal::code(121),
            "money.rounding.scale",
            "rounding must name a valid site and the immutable FA unit scale",
        ));
    }
    Ok(rounding)
}
