//! G-UNIT-4 `UNREGISTERED` imports (BD-033): an imported number lacking unit, basis,
//! support, zone or rule stays viewable inside `Untrusted<String>`, while every combine,
//! compare, convert, exact or typed operation refuses FFOREST-REF-107 naming the missing
//! declarations. Includes the OPEN-UNIT-2 default for an undeclared foot.

use super::{Basis, Dim, ExactConversion, ExactValue, Qty, QtyValue, UnitRegistry, UnitsError};
use crate::data_contract::Untrusted;
use crate::money::Rounding;
use crate::refusal::{REF_107, Refusal};
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MissingDecl {
    Unit,
    Basis,
    Support,
    Zone,
    Rule,
}

impl MissingDecl {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unit => "unit",
            Self::Basis => "basis",
            Self::Support => "support",
            Self::Zone => "zone",
            Self::Rule => "rule",
        }
    }
}

impl fmt::Display for MissingDecl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An imported quantity whose source omitted one or more required declarations.
/// Viewable for inspection/remediation; every calculation refuses FFOREST-REF-107.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unregistered {
    pub raw: Untrusted<String>,
    pub missing: BTreeSet<MissingDecl>,
}

impl Unregistered {
    pub fn new(raw: impl Into<String>, missing: impl IntoIterator<Item = MissingDecl>) -> Self {
        let mut set: BTreeSet<MissingDecl> = missing.into_iter().collect();
        if set.is_empty() {
            set.insert(MissingDecl::Unit);
        }
        Self {
            raw: Untrusted(raw.into()),
            missing: set,
        }
    }

    /// OPEN-UNIT-2 default: a legacy length in feet that does not declare international
    /// versus US survey foot remains `UNREGISTERED` with `missing = {Unit}`.
    pub fn undeclared_foot(raw: impl Into<String>) -> Self {
        Self::new(raw, [MissingDecl::Unit])
    }

    /// Inspect the untrusted raw text and the set of missing declarations.
    pub fn view(&self) -> (&Untrusted<String>, &BTreeSet<MissingDecl>) {
        (&self.raw, &self.missing)
    }

    /// Build the canonical FFOREST-REF-107 refusal naming every missing declaration.
    pub fn refusal(&self, op: &str) -> Refusal {
        let missing: Vec<&str> = self.missing.iter().map(|m| m.as_str()).collect();
        let locator = format!("units.import.{op}.missing[{}]", missing.join(","));
        let mut r = Refusal::at(REF_107, &locator).expect("registered refusal 107");
        r.fix_hint = format!(
            "Declare missing {} in the §33 import dialect before {op} (OPEN-UNIT-2: undeclared foot refuses 107).",
            missing.join(", ")
        );
        r
    }
}

/// Either a fully declared `QtyValue` or an `Unregistered` import (G-UNIT-4).
#[derive(Debug, Clone, PartialEq)]
pub enum ImportedQty {
    Registered(QtyValue),
    Unregistered(Unregistered),
}

fn units_err_to_refusal(err: UnitsError, op: &str) -> Refusal {
    let code = err.code().unwrap_or(REF_107);
    let mut r = Refusal::at(code, &format!("units.import.{op}")).expect("registered unit refusal");
    r.fix_hint = err.to_string();
    r
}

impl ImportedQty {
    pub fn registered(value: QtyValue) -> Self {
        Self::Registered(value)
    }

    pub fn unregistered(value: Unregistered) -> Self {
        Self::Unregistered(value)
    }

    fn require_registered(&self, op: &str) -> Result<&QtyValue, Refusal> {
        match self {
            Self::Registered(v) => Ok(v),
            Self::Unregistered(u) => Err(u.refusal(op)),
        }
    }

    pub fn checked_add(&self, rhs: &Self, reg: &UnitRegistry) -> Result<QtyValue, Refusal> {
        let a = self.require_registered("add")?;
        let b = rhs.require_registered("add")?;
        a.checked_add(b, reg)
            .map_err(|e| units_err_to_refusal(e, "add"))
    }

    pub fn checked_sub(&self, rhs: &Self, reg: &UnitRegistry) -> Result<QtyValue, Refusal> {
        let a = self.require_registered("sub")?;
        let b = rhs.require_registered("sub")?;
        a.checked_sub(b, reg)
            .map_err(|e| units_err_to_refusal(e, "sub"))
    }

    pub fn compare(&self, rhs: &Self, reg: &UnitRegistry) -> Result<Ordering, Refusal> {
        let a = self.require_registered("compare")?;
        let b = rhs.require_registered("compare")?;
        reg.validate_value(a)
            .map_err(|e| units_err_to_refusal(e, "compare"))?;
        reg.validate_value(b)
            .map_err(|e| units_err_to_refusal(e, "compare"))?;
        if a.bases != b.bases {
            return Err(units_err_to_refusal(UnitsError::BasisMismatch, "compare"));
        }
        if a.unit != b.unit {
            return Err(units_err_to_refusal(
                UnitsError::UnregisteredConversion,
                "compare",
            ));
        }
        a.v.partial_cmp(&b.v)
            .ok_or_else(|| units_err_to_refusal(UnitsError::NonFinite, "compare"))
    }

    pub fn to_exact(
        &self,
        reg: &UnitRegistry,
        rounding: Option<&Rounding>,
    ) -> Result<(ExactValue, crate::money::RoundingRecord), Refusal> {
        let v = self.require_registered("to_exact")?;
        reg.exact_from_f64(v.v, v.unit, v.bases.clone(), rounding)
            .map_err(|e| units_err_to_refusal(e, "to_exact"))
    }

    pub fn convert(
        &self,
        reg: &UnitRegistry,
        constant: &str,
        scale: u8,
        rounding: Option<&Rounding>,
    ) -> Result<ExactConversion, Refusal> {
        let (exact, _) = self.to_exact(reg, rounding)?;
        reg.convert_exact(exact.value(), exact.bases(), constant, scale, rounding)
            .map_err(|e| units_err_to_refusal(e, "convert"))
    }

    pub fn to_typed<D: Dim, B: Basis>(&self, reg: &UnitRegistry) -> Result<Qty<D, B>, Refusal> {
        let v = self.require_registered("to_typed")?;
        v.to_typed::<D, B>(reg)
            .map_err(|e| units_err_to_refusal(e, "to_typed"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::RoundingSiteId;
    use crate::money::RoundingRule;
    use crate::units::{BasisSet, Length, Mass, MassGreen, MeasUnit, Unbased};

    #[test]
    fn unregistered_viewable_combine_107() {
        let reg = UnitRegistry::embedded().unwrap();
        let u = Unregistered::new("42.5 tons", [MissingDecl::Basis, MissingDecl::Support]);
        let (raw, missing) = u.view();
        assert_eq!(raw.0, "42.5 tons");
        assert!(missing.contains(&MissingDecl::Basis));
        assert!(missing.contains(&MissingDecl::Support));

        let unreg = ImportedQty::unregistered(u);
        let ok_qty = ImportedQty::registered(QtyValue {
            v: 10.0,
            unit: MeasUnit(1),
            bases: MassGreen::tags(),
        });
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId::new("import.test").unwrap(),
        };

        for err in [
            unreg.checked_add(&ok_qty, &reg).unwrap_err(),
            ok_qty.checked_add(&unreg, &reg).unwrap_err(),
            unreg.checked_sub(&ok_qty, &reg).unwrap_err(),
            unreg.compare(&ok_qty, &reg).unwrap_err(),
            unreg.to_exact(&reg, Some(&rounding)).unwrap_err(),
            unreg.convert(&reg, "lb-to-kg", 2, Some(&rounding)).unwrap_err(),
            unreg.to_typed::<Mass, MassGreen>(&reg).unwrap_err(),
        ] {
            assert_eq!(err.code, REF_107);
            assert_eq!(err.exit().0, 3);
            assert!(err.where_.0.contains("basis"), "{}", err.where_.0);
            assert!(err.where_.0.contains("support"), "{}", err.where_.0);
        }
    }

    #[test]
    fn undeclared_foot_refuses_107() {
        let reg = UnitRegistry::embedded().unwrap();
        let foot = ImportedQty::unregistered(Unregistered::undeclared_foot("16.0 ft"));
        let metres = ImportedQty::registered(QtyValue {
            v: 5.0,
            unit: MeasUnit(5),
            bases: BasisSet::new(),
        });
        let err = foot.checked_add(&metres, &reg).unwrap_err();
        assert_eq!(err.code, REF_107);
        assert_eq!(err.exit().0, 3);
        assert!(err.where_.0.contains("unit"), "{}", err.where_.0);
        let err2 = foot.to_typed::<Length, Unbased>(&reg).unwrap_err();
        assert_eq!(err2.code, REF_107);
    }
}
