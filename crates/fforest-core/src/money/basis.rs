use super::MoneyError;
use crate::{
    canonical,
    ids::{Digest32, SourceId},
    refusal,
    time::ForestTime,
    units::RuleEditionId,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MoneyBasisId(pub Digest32);
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PriceLevel {
    Nominal,
    Real {
        base: ForestTime,
        deflator: SourceId,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaxBasis {
    PreTax,
    AfterTax {
        entity: String,
        regime: RuleEditionId,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Financing {
    Unlevered,
    Levered,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyBasis {
    pub level: PriceLevel,
    pub tax: TaxBasis,
    pub financing: Financing,
}
impl MoneyBasis {
    pub fn id(&self) -> Result<MoneyBasisId, canonical::Error> {
        let bytes = canonical::to_bytes(self)?;
        Ok(MoneyBasisId(Digest32::derive("FMT-MONEYBASIS-1", &bytes)))
    }
}

/// A pure map of admitted economic bases, with content-derived identities.
#[derive(Debug, Clone, Default)]
pub struct MoneyBasisBook {
    entries: BTreeMap<MoneyBasisId, MoneyBasis>,
}
impl MoneyBasisBook {
    pub fn intern(&mut self, basis: MoneyBasis) -> Result<MoneyBasisId, MoneyError> {
        let id = basis
            .id()
            .map_err(|e| MoneyError::new(refusal::code(115), "money.basis", e.to_string()))?;
        self.entries.insert(id, basis);
        Ok(id)
    }
    pub fn insert(&mut self, id: MoneyBasisId, basis: MoneyBasis) -> Result<(), MoneyError> {
        if basis
            .id()
            .map_err(|e| MoneyError::new(refusal::code(115), "money.basis", e.to_string()))?
            != id
        {
            return Err(MoneyError::new(
                refusal::code(115),
                "money.basis",
                "MoneyBasisId does not match FMT-MONEYBASIS-1 contents",
            ));
        }
        self.entries.insert(id, basis);
        Ok(())
    }
    pub fn get(&self, id: MoneyBasisId) -> Result<&MoneyBasis, MoneyError> {
        self.entries.get(&id).ok_or_else(|| {
            MoneyError::new(
                refusal::code(115),
                "money.basis",
                format!("basis not registered: {}", id.0),
            )
        })
    }
    pub(crate) fn compatible(
        &self,
        left: MoneyBasisId,
        right: MoneyBasisId,
    ) -> Result<(), MoneyError> {
        let a = self.get(left)?;
        let b = self.get(right)?;
        if left == right {
            return Ok(());
        }
        let mut fields = Vec::new();
        let mut needs = Vec::new();
        for (differs, field, need) in [
            (
                a.level != b.level,
                "level",
                "level (requires a deflator claim)",
            ),
            (a.tax != b.tax, "tax", "tax (requires a tax claim)"),
            (a.financing != b.financing, "financing", "financing"),
        ] {
            if differs {
                fields.push(field);
                needs.push(need);
            }
        }
        Err(MoneyError::new(
            refusal::code(115),
            &format!("money.basis[{}]", fields.join(",")),
            format!(
                "incompatible bases {} and {}: {}",
                left.0,
                right.0,
                needs.join(", ")
            ),
        ))
    }
}

#[cfg(test)]
mod tests;
