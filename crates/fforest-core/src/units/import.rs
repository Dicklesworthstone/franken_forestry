//! G-UNIT-4 `UNREGISTERED` imports (BD-033): an imported number lacking unit, basis,
//! support, zone or rule stays viewable inside `Untrusted<String>`, while every combine,
//! compare, convert, exact or typed operation refuses FFOREST-REF-107 naming the missing
//! declarations. Includes the OPEN-UNIT-2 default for an undeclared foot.

use super::{
    Basis, BasisTag, Dim, ExactConversion, ExactValue, Qty, QtyValue, UnitRegistry, UnitsError,
};
use crate::data_contract::Untrusted;
use crate::money::Rounding;
use crate::refusal::{REF_105, REF_107, Refusal};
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
        Refusal::at(REF_107, &locator).expect("registered refusal 107")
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
    Refusal::at(code, format!("units.import.{op}")).expect("registered unit refusal")
}

/// The refusal of combining `a` with `b`. A basis mix names the kind and bases of both sides.
fn combine_refusal(
    err: UnitsError,
    op: &str,
    a: &QtyValue,
    b: &QtyValue,
    reg: &UnitRegistry,
) -> Refusal {
    if err != UnitsError::BasisMismatch {
        return units_err_to_refusal(err, op);
    }
    let side = |value: &QtyValue| {
        let kind = reg
            .row(value.unit)
            .map_or("undeclared", |row| row.dimension.as_str());
        // Rule and merchandising keys are source text, and their mix has its own refusal.
        let tags = value
            .bases
            .iter()
            .filter(|tag| !matches!(tag, BasisTag::Rule(_) | BasisTag::Merch(_)))
            .map(ToString::to_string);
        std::iter::once(kind.to_owned())
            .chain(tags)
            .collect::<Vec<_>>()
            .join(":")
    };
    let where_ = format!("units.import.{op}.bases[{},{}]", side(a), side(b));
    Refusal::at(REF_105, where_).expect("registered refusal 105")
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
            .map_err(|e| combine_refusal(e, "add", a, b, reg))
    }

    pub fn checked_sub(&self, rhs: &Self, reg: &UnitRegistry) -> Result<QtyValue, Refusal> {
        let a = self.require_registered("sub")?;
        let b = rhs.require_registered("sub")?;
        a.checked_sub(b, reg)
            .map_err(|e| combine_refusal(e, "sub", a, b, reg))
    }

    pub fn compare(&self, rhs: &Self, reg: &UnitRegistry) -> Result<Ordering, Refusal> {
        let a = self.require_registered("compare")?;
        let b = rhs.require_registered("compare")?;
        reg.require_combinable(a, b)
            .map_err(|e| combine_refusal(e, "compare", a, b, reg))?;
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
            assert_eq!(err.code(), REF_107);
            assert_eq!(err.exit().0, 3);
            assert!(err.where_().as_str().contains("basis"), "{}", err.where_().as_str());
            assert!(err.where_().as_str().contains("support"), "{}", err.where_().as_str());
        }
    }

    fn declared(v: f64, unit: u32, tags: &[BasisTag]) -> ImportedQty {
        ImportedQty::registered(QtyValue {
            v,
            unit: MeasUnit(unit),
            bases: tags.iter().cloned().collect(),
        })
    }

    fn combine_refusals(a: &ImportedQty, b: &ImportedQty) -> [(&'static str, Refusal); 3] {
        let reg = UnitRegistry::embedded().unwrap();
        [
            ("add", a.checked_add(b, &reg).unwrap_err()),
            ("sub", a.checked_sub(b, &reg).unwrap_err()),
            ("compare", a.compare(b, &reg).unwrap_err()),
        ]
    }

    #[test]
    fn planted_mixed_basis_refuses_105() {
        use BasisTag::*;
        let (kg, m3, number) = (1, 11, 21);
        for (unit, a, b, sides) in [
            (kg, Green, OvenDry, "Mass:Green,Mass:OvenDry"),
            (kg, Green, AtMoisture, "Mass:Green,Mass:AtMoisture"),
            (m3, Solid, Stacked, "Volume:Solid,Volume:Stacked"),
            (
                number,
                WetBasis,
                DryBasis,
                "Dimensionless:WetBasis,Dimensionless:DryBasis",
            ),
            (
                number,
                SgBasic,
                SgOvenDryVolume,
                "Dimensionless:SgBasic,Dimensionless:SgOvenDryVolume",
            ),
        ] {
            let (a, b) = (declared(1.0, unit, &[a]), declared(1.0, unit, &[b]));
            for (op, err) in combine_refusals(&a, &b) {
                let row = crate::refusal::row(REF_105).unwrap();
                assert_eq!((err.code(), err.exit().0), (REF_105, 3));
                assert_eq!(err.retryable(), row.retryable);
                assert_eq!(err.docs(), &row.docs);
                assert!(err.fix_hint().contains("moisture"), "{}", err.fix_hint());
                assert!(err.fix_hint().contains("gravity"), "{}", err.fix_hint());
                let expected = format!("units.import.{op}.bases[{sides}]");
                assert_eq!(err.where_().as_str(), expected);
            }
        }
    }

    #[test]
    fn another_kind_refuses_105_and_another_unit_109() {
        use BasisTag::*;
        // Mass and volume, and two kinds that carry no basis at all.
        for (a, b, sides) in [
            (
                declared(1.0, 1, &[Green]),
                declared(1.0, 11, &[Solid]),
                "Mass:Green,Volume:Solid",
            ),
            (declared(1.0, 5, &[]), declared(1.0, 8, &[]), "Length,Area"),
        ] {
            for (op, err) in combine_refusals(&a, &b) {
                assert_eq!((err.code(), err.exit().0), (REF_105, 3));
                let expected = format!("units.import.{op}.bases[{sides}]");
                assert_eq!(err.where_().as_str(), expected);
            }
        }
        for (a, b) in [
            (declared(1.0, 2, &[Green]), declared(1.0, 1, &[Green])),
            (declared(1.0, 6, &[]), declared(1.0, 5, &[])),
            // tC and tCO2e are both carbon; only the accounting constant joins them.
            (declared(1.0, 19, &[]), declared(1.0, 20, &[])),
        ] {
            for (_, err) in combine_refusals(&a, &b) {
                assert_eq!((err.code(), err.exit().0), (crate::refusal::REF_109, 3));
                assert!(err.fix_hint().contains("conversion"), "{}", err.fix_hint());
            }
        }
    }

    #[test]
    fn another_log_rule_refuses_106_in_every_operation() {
        let scaled = |rule: &str| {
            let tags = [
                BasisTag::Rule(crate::units::RuleEditionId(rule.into())),
                BasisTag::Merch(crate::units::MerchSpecId("logs.16ft".into())),
            ];
            declared(100.0, 16, &tags)
        };
        for (_, err) in combine_refusals(&scaled("doyle.v1"), &scaled("scribner.v1")) {
            assert_eq!((err.code(), err.exit().0), (crate::refusal::REF_106, 3));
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
        assert_eq!(err.code(), REF_107);
        assert_eq!(err.exit().0, 3);
        assert!(err.where_().as_str().contains("unit"), "{}", err.where_().as_str());
        let err2 = foot.to_typed::<Length, Unbased>(&reg).unwrap_err();
        assert_eq!(err2.code(), REF_107);
    }
}
