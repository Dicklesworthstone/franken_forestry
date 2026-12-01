//! Registry-admitted exact values retain their full measurement basis.
use super::*;
use crate::money::{Rounding, RoundingRecord};
use std::cmp::Ordering;

/// A quantity admitted under a specific unit definition. Fields are private so
/// arithmetic cannot accidentally erase the measurement basis or swap units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactValue {
    value: ExactQty,
    bases: BasisSet,
    definition: UnitRow,
}
impl UnitRegistry {
    pub fn validate_exact(&self, value: &ExactQty, bases: &BasisSet) -> Result<(), UnitsError> {
        let row = self
            .row(value.unit)
            .ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        super::unit_registry::validate_bases(row, bases)
    }
    pub fn bind_exact(&self, value: ExactQty, bases: BasisSet) -> Result<ExactValue, UnitsError> {
        self.validate_exact(&value, &bases)?;
        let definition = self
            .row(value.unit)
            .ok_or(UnitsError::UndeclaredUnitOrBasis)?
            .clone();
        Ok(ExactValue {
            value,
            bases,
            definition,
        })
    }
    /// Round an engine value and admit its unit and complete measurement basis
    /// atomically; a refusal produces no admitted value or rounding record.
    pub fn exact_from_f64(
        &self,
        value: f64,
        unit: MeasUnit,
        bases: BasisSet,
        rounding: Option<&Rounding>,
    ) -> Result<(ExactValue, RoundingRecord), UnitsError> {
        self.validate_exact(&ExactQty::new(0, 0, unit), &bases)?;
        let (q, record) = ExactQty::from_f64(value, unit, rounding)?;
        Ok((self.bind_exact(q, bases)?, record))
    }
}
impl ExactValue {
    pub const fn value(&self) -> ExactQty {
        self.value
    }
    pub fn bases(&self) -> &BasisSet {
        &self.bases
    }
    /// The immutable definition admitted with this value, not just its unit id.
    pub fn unit_definition(&self) -> &UnitRow {
        &self.definition
    }
    pub fn into_parts(self) -> (ExactQty, BasisSet) {
        (self.value, self.bases)
    }
    fn compatible(&self, rhs: &Self) -> Result<(), UnitsError> {
        if self.bases != rhs.bases {
            return Err(UnitsError::BasisMismatch);
        }
        if self.definition != rhs.definition {
            return Err(UnitsError::UnregisteredConversion);
        }
        Ok(())
    }
    pub fn checked_add(&self, rhs: &Self) -> Result<Self, UnitsError> {
        self.compatible(rhs)?;
        Ok(Self {
            value: self.value.checked_add(rhs.value)?,
            ..self.clone()
        })
    }
    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, UnitsError> {
        self.compatible(rhs)?;
        Ok(Self {
            value: self.value.checked_sub(rhs.value)?,
            ..self.clone()
        })
    }
    pub fn cmp_value(&self, rhs: &Self) -> Result<Ordering, UnitsError> {
        self.compatible(rhs)?;
        self.value.cmp_value(&rhs.value)
    }
    pub fn eq_value(&self, rhs: &Self) -> Result<bool, UnitsError> {
        self.compatible(rhs)?;
        self.value.eq_value(&rhs.value)
    }
    pub fn rescale_exact(&self, scale: u8) -> Result<Self, UnitsError> {
        Ok(Self {
            value: self.value.rescale_exact(scale)?,
            ..self.clone()
        })
    }
    pub fn round_to(&self, rounding: &Rounding) -> Result<(Self, RoundingRecord), UnitsError> {
        let (value, record) = self.value.round_to(rounding)?;
        Ok((
            Self {
                value,
                ..self.clone()
            },
            record,
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ids::RoundingSiteId, money::RoundingRule};
    #[test]
    fn unknown_units_and_missing_bases_are_not_admitted() {
        let reg = UnitRegistry::embedded().unwrap();
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 0,
            site: RoundingSiteId::new("test.round").unwrap(),
        };
        assert_eq!(
            reg.bind_exact(ExactQty::new(1, 0, MeasUnit(u32::MAX)), BasisSet::new()),
            Err(UnitsError::UndeclaredUnitOrBasis)
        );
        assert_eq!(
            reg.exact_from_f64(1.0, MeasUnit(u32::MAX), BasisSet::new(), Some(&rounding)),
            Err(UnitsError::UndeclaredUnitOrBasis)
        );
        assert!(
            reg.bind_exact(ExactQty::new(1, 0, MeasUnit(1)), BasisSet::new())
                .is_err()
        );
    }
    #[test]
    fn same_unit_different_mass_bases_cannot_be_combined() {
        let reg = UnitRegistry::embedded().unwrap();
        let q = ExactQty::new(1000, 0, MeasUnit(1));
        let green = reg.bind_exact(q, MassGreen::tags()).unwrap();
        let dry = reg.bind_exact(q, MassOvenDry::tags()).unwrap();
        assert_eq!(green.checked_add(&dry), Err(UnitsError::BasisMismatch));
        assert_eq!(green.checked_sub(&dry), Err(UnitsError::BasisMismatch));
        assert_eq!(green.cmp_value(&dry), Err(UnitsError::BasisMismatch));
        assert_eq!(green.checked_add(&green).unwrap().value().mantissa, 2000);
        assert_eq!(
            green.checked_add(&green).unwrap().bases(),
            &MassGreen::tags()
        );
    }
    #[test]
    fn admission_uses_callers_registry_and_definition_is_part_of_compatibility() {
        let base = include_str!("../../../../registries/units.toml");
        let reg = UnitRegistry::parse(
            format!(
                "{base}\n[[unit]]\nid = 100\ndimension = \"Length\"\nsi = \"1/1\"\nbases = []\n"
            )
            .as_bytes(),
        )
        .unwrap();
        let other = UnitRegistry::parse(
            format!(
                "{base}\n[[unit]]\nid = 100\ndimension = \"Length\"\nsi = \"2/1\"\nbases = []\n"
            )
            .as_bytes(),
        )
        .unwrap();
        let q = ExactQty::new(1, 0, MeasUnit(100));
        let a = reg.bind_exact(q, BasisSet::new()).unwrap();
        let b = other.bind_exact(q, BasisSet::new()).unwrap();
        assert_eq!(a.checked_add(&b), Err(UnitsError::UnregisteredConversion));
        assert_eq!(a.checked_add(&a).unwrap().value().mantissa, 2);
    }
    #[test]
    fn dynamic_rule_keys_are_validated_not_just_tag_presence() {
        let reg = UnitRegistry::embedded().unwrap();
        let q = ExactQty::new(1, 0, MeasUnit(16));
        for (rule, merch) in [("", "logs"), ("doyle", " "), ("doyle\n", "logs")] {
            let bases = [
                BasisTag::Rule(RuleEditionId(rule.into())),
                BasisTag::Merch(MerchSpecId(merch.into())),
            ]
            .into_iter()
            .collect();
            assert_eq!(reg.bind_exact(q, bases), Err(UnitsError::InvalidBasisTag));
        }
    }
}
