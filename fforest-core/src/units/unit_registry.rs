//! FMT-UNITS-1: checked unit declarations and explicit SI boundary conversions.
use super::*;
use crate::registry::{self as toml, Table, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitRow {
    pub id: MeasUnit,
    pub dimension: QuantityKind,
    pub si: Option<Ratio>,
    pub bases: BasisSet,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstantRow {
    pub id: String,
    pub from: MeasUnit,
    pub to: MeasUnit,
    pub factor: Ratio,
    pub rule_edition: Option<RuleEditionId>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitsRegistryError {
    pub row: String,
    pub field: String,
    pub reason: String,
    pub code: Option<crate::refusal::RefusalCode>,
}
impl fmt::Display for UnitsRegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "unit registry {}.{}: {}",
            self.row, self.field, self.reason
        )
    }
}
impl std::error::Error for UnitsRegistryError {}
fn error(row: &str, field: &str, reason: impl Into<String>) -> UnitsRegistryError {
    UnitsRegistryError {
        row: row.to_owned(),
        field: field.to_owned(),
        reason: reason.into(),
        code: None,
    }
}
fn text<'a>(t: &'a Table, row: &str, key: &str) -> Result<&'a str, UnitsRegistryError> {
    match t.get(key) {
        Some(Value::Str(s)) => Ok(s),
        _ => Err(error(row, key, "expected a string")),
    }
}
fn id(t: &Table, row: &str, key: &str) -> Result<MeasUnit, UnitsRegistryError> {
    match t.get(key) {
        Some(Value::Int(n)) if *n > 0 => u32::try_from(*n)
            .map(MeasUnit)
            .map_err(|_| error(row, key, "unit id exceeds u32")),
        _ => Err(error(row, key, "expected a positive unit id")),
    }
}
fn ratio(t: &Table, row: &str, key: &str) -> Result<Ratio, UnitsRegistryError> {
    let s = text(t, row, key)?;
    let ratio = s.parse::<Ratio>().map_err(|e| UnitsRegistryError {
        code: e.code(),
        ..error(row, key, e.to_string())
    })?;
    if ratio <= Ratio::ZERO {
        return Err(error(row, key, "factor must be positive"));
    }
    Ok(ratio)
}
fn rows<'a>(root: &'a Table, key: &str) -> Result<Vec<&'a Table>, UnitsRegistryError> {
    match root.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(v)) => v
            .iter()
            .map(|x| match x {
                Value::Table(t) => Ok(t),
                _ => Err(error(key, "", "expected an array of tables")),
            })
            .collect(),
        _ => Err(error(key, "", "expected an array of tables")),
    }
}
fn keys(t: &Table, row: &str, allowed: &[&str]) -> Result<(), UnitsRegistryError> {
    for (key, _) in &t.entries {
        if !allowed.contains(&key.as_str()) {
            return Err(error(row, key, "unknown field"));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitRegistry {
    units: BTreeMap<MeasUnit, UnitRow>,
    constants: BTreeMap<String, ConstantRow>,
}
impl UnitRegistry {
    /// Compile-time data only; S0 performs no filesystem or environment access.
    pub fn embedded() -> Result<Self, UnitsRegistryError> {
        Self::parse(include_bytes!("../../../registries/units.toml"))
    }
    pub fn parse(bytes: &[u8]) -> Result<Self, UnitsRegistryError> {
        let doc = toml::parse("registries/units.toml", bytes).map_err(|e| UnitsRegistryError {
            row: e.line.to_string(),
            field: "syntax".to_owned(),
            reason: e.to_string(),
            code: Some(crate::refusal::RefusalCode(e.code)),
        })?;
        keys(&doc.root, "root", &["version", "unit", "constant"])?;
        if !matches!(doc.root.get("version"), Some(Value::Int(1))) {
            return Err(error("root", "version", "expected version 1"));
        }
        let mut units = BTreeMap::new();
        for (index, t) in rows(&doc.root, "unit")?.into_iter().enumerate() {
            let label = format!("unit[{index}]");
            keys(t, &label, &["id", "dimension", "si", "bases"])?;
            let unit = id(t, &label, "id")?;
            let dimension = text(t, &label, "dimension")?
                .parse::<QuantityKind>()
                .map_err(|_| error(&label, "dimension", "unknown quantity kind"))?;
            let si = if t.get("si").is_some() {
                Some(ratio(t, &label, "si")?)
            } else {
                None
            };
            if dimension == QuantityKind::LogScaleBoardFeet && si.is_some() {
                return Err(error(
                    &label,
                    "si",
                    "log scale is a contract estimate, not physical volume",
                ));
            }
            let mut bases = BTreeSet::new();
            match t.get("bases") {
                Some(Value::Array(values)) => {
                    for v in values {
                        let Value::Str(s) = v else {
                            return Err(error(&label, "bases", "expected basis strings"));
                        };
                        let tag = BasisTag::parse(s)
                            .map_err(|_| error(&label, "bases", "unknown basis tag"))?;
                        if !bases.insert(tag) {
                            return Err(error(&label, "bases", "duplicate basis tag"));
                        }
                    }
                }
                _ => return Err(error(&label, "bases", "expected an array")),
            }
            check_basis_groups(&bases)
                .map_err(|_| error(&label, "bases", "conflicting measurement bases"))?;
            if units
                .insert(
                    unit,
                    UnitRow {
                        id: unit,
                        dimension,
                        si,
                        bases,
                    },
                )
                .is_some()
            {
                return Err(error(&label, "id", "duplicate unit id"));
            }
        }
        if units.is_empty() {
            return Err(error("unit", "", "unit catalogue is empty"));
        }
        let mut constants = BTreeMap::new();
        for (index, t) in rows(&doc.root, "constant")?.into_iter().enumerate() {
            let label = format!("constant[{index}]");
            keys(t, &label, &["id", "from", "to", "factor", "rule_edition"])?;
            let key = text(t, &label, "id")?;
            if !valid_key(key) {
                return Err(error(&label, "id", "invalid constant key"));
            }
            let from = id(t, &label, "from")?;
            let to = id(t, &label, "to")?;
            let source = units
                .get(&from)
                .ok_or_else(|| error(&label, "from", "unknown unit"))?;
            let target = units
                .get(&to)
                .ok_or_else(|| error(&label, "to", "unknown unit"))?;
            if source.dimension != target.dimension {
                return Err(error(&label, "to", "constant changes physical dimension"));
            }
            if source.bases != target.bases {
                return Err(error(&label, "to", "constant changes measurement basis"));
            }
            let factor = ratio(t, &label, "factor")?;
            let rule_edition = if t.get("rule_edition").is_some() {
                let key = text(t, &label, "rule_edition")?;
                if !valid_key(key) {
                    return Err(error(&label, "rule_edition", "invalid edition key"));
                }
                Some(RuleEditionId(key.to_owned()))
            } else {
                None
            };
            if source.dimension == QuantityKind::Carbon
                && (source.si.is_none() || target.si.is_none())
                && rule_edition.is_none()
            {
                return Err(error(
                    &label,
                    "rule_edition",
                    "an accounting conversion requires an edition",
                ));
            }
            if source.si.is_some() != target.si.is_some()
                && source.dimension != QuantityKind::Carbon
            {
                return Err(error(
                    &label,
                    "factor",
                    "a convention or nominal tally cannot acquire a physical SI factor without a conversion card",
                ));
            }
            if let (Some(a), Some(b)) = (source.si, target.si) {
                if a.checked_div(b) != Some(factor) {
                    return Err(error(
                        &label,
                        "factor",
                        "constant disagrees with the unit definitions",
                    ));
                }
            }
            let row = ConstantRow {
                id: key.to_owned(),
                from,
                to,
                factor,
                rule_edition,
            };
            if constants.insert(key.to_owned(), row).is_some() {
                return Err(error(&label, "id", "duplicate constant id"));
            }
        }
        Ok(Self { units, constants })
    }
    pub fn row(&self, id: MeasUnit) -> Option<&UnitRow> {
        self.units.get(&id)
    }
    pub fn constant(&self, id: &str) -> Option<&ConstantRow> {
        self.constants.get(id)
    }
    pub fn units(&self) -> impl Iterator<Item = &UnitRow> {
        self.units.values()
    }
    pub fn constants(&self) -> impl Iterator<Item = &ConstantRow> {
        self.constants.values()
    }
    pub fn validate_value(&self, value: &QtyValue) -> Result<(), UnitsError> {
        if !value.v.is_finite() {
            return Err(UnitsError::NonFinite);
        }
        let row = self
            .row(value.unit)
            .ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        validate_bases(row, &value.bases)
    }
}
pub(super) fn check_basis_groups(bases: &BasisSet) -> Result<(), UnitsError> {
    let groups = [
        [BasisTag::Green, BasisTag::OvenDry, BasisTag::AtMoisture]
            .into_iter()
            .collect::<BasisSet>(),
        [BasisTag::WetBasis, BasisTag::DryBasis]
            .into_iter()
            .collect(),
        [
            BasisTag::SgBasic,
            BasisTag::SgAtMoisture,
            BasisTag::SgOvenDryVolume,
        ]
        .into_iter()
        .collect(),
        [BasisTag::InsideBark, BasisTag::OutsideBark]
            .into_iter()
            .collect(),
        [BasisTag::Solid, BasisTag::Stacked].into_iter().collect(),
    ];
    if groups.iter().any(|g| g.intersection(bases).count() > 1)
        || bases
            .iter()
            .filter(|t| matches!(t, BasisTag::Rule(_)))
            .count()
            > 1
        || bases
            .iter()
            .filter(|t| matches!(t, BasisTag::Merch(_)))
            .count()
            > 1
    {
        return Err(UnitsError::BasisMismatch);
    }
    Ok(())
}
pub(super) fn validate_bases(row: &UnitRow, bases: &BasisSet) -> Result<(), UnitsError> {
    for tag in bases {
        let key = match tag {
            BasisTag::Rule(id) => Some(id.0.as_str()),
            BasisTag::Merch(id) => Some(id.0.as_str()),
            _ => None,
        };
        if key.is_some_and(|s| !valid_key(s)) {
            return Err(UnitsError::InvalidBasisTag);
        }
    }
    check_basis_groups(bases)?;
    if !row.bases.is_subset(bases) {
        return Err(UnitsError::BasisMismatch);
    }
    let present = match row.dimension {
        QuantityKind::Mass => bases.iter().any(|b| {
            matches!(
                b,
                BasisTag::Green | BasisTag::OvenDry | BasisTag::AtMoisture
            )
        }),
        QuantityKind::Volume => bases
            .iter()
            .any(|b| matches!(b, BasisTag::Solid | BasisTag::Stacked)),
        QuantityKind::Moisture => bases
            .iter()
            .any(|b| matches!(b, BasisTag::WetBasis | BasisTag::DryBasis)),
        QuantityKind::LogScaleBoardFeet => {
            bases.iter().any(|b| matches!(b, BasisTag::Rule(_)))
                && bases.iter().any(|b| matches!(b, BasisTag::Merch(_)))
        }
        _ => true,
    };
    if !present {
        return Err(UnitsError::UndeclaredUnitOrBasis);
    }
    Ok(())
}
impl<D: Dim, B: Basis> Qty<D, B, f64> {
    pub fn from_value(value: &QtyValue, registry: &UnitRegistry) -> Result<Self, UnitsError> {
        registry.validate_value(value)?;
        let row = registry
            .row(value.unit)
            .ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        if row.dimension != D::KIND || value.bases != B::tags() {
            return Err(UnitsError::BasisMismatch);
        }
        let factor = row.si.ok_or(UnitsError::UnregisteredConversion)?;
        let v = value.v * factor.as_f64();
        if !v.is_finite() {
            return Err(UnitsError::Overflow);
        }
        Self::new(v)
    }
    pub fn to_value(
        &self,
        unit: MeasUnit,
        registry: &UnitRegistry,
    ) -> Result<QtyValue, UnitsError> {
        let row = registry
            .row(unit)
            .ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        if row.dimension != D::KIND {
            return Err(UnitsError::BasisMismatch);
        }
        let bases = B::tags();
        validate_bases(row, &bases)?;
        let factor = row.si.ok_or(UnitsError::UnregisteredConversion)?;
        let v = self.value() / factor.as_f64();
        if !v.is_finite() {
            return Err(UnitsError::Overflow);
        }
        Ok(QtyValue { v, unit, bases })
    }
}
impl QtyValue {
    pub fn to_typed<D: Dim, B: Basis>(
        &self,
        registry: &UnitRegistry,
    ) -> Result<Qty<D, B>, UnitsError> {
        Qty::from_value(self, registry)
    }
    pub fn checked_add_in(&self, rhs: &Self, registry: &UnitRegistry) -> Result<Self, UnitsError> {
        registry.validate_value(self)?;
        registry.validate_value(rhs)?;
        self.combine_checked(rhs, false)
    }
    pub fn checked_sub_in(&self, rhs: &Self, registry: &UnitRegistry) -> Result<Self, UnitsError> {
        registry.validate_value(self)?;
        registry.validate_value(rhs)?;
        self.combine_checked(rhs, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_catalogue_has_exact_definitions() {
        let r = UnitRegistry::embedded().unwrap();
        assert_eq!(r.units().count(), 21);
        for (i, u) in r.units().enumerate() {
            assert_eq!(u.id, MeasUnit(i as u32 + 1));
        }
        assert_eq!(
            r.row(MeasUnit(6)).unwrap().si,
            Some(Ratio::new(381, 1250).unwrap())
        );
        assert_eq!(
            r.row(MeasUnit(14)).unwrap().si,
            Some(Ratio::new(18435447, 7812500000).unwrap())
        );
        assert!(r.row(MeasUnit(15)).unwrap().si.is_none());
        assert!(r.row(MeasUnit(16)).unwrap().si.is_none());
        assert!(r.row(MeasUnit(20)).unwrap().si.is_none());
    }
    #[test]
    fn units_convert_explicitly_and_keep_basis() {
        let r = UnitRegistry::embedded().unwrap();
        let lbs = QtyValue {
            v: 2000.0,
            unit: MeasUnit(2),
            bases: MassGreen::tags(),
        };
        let mass = lbs.to_typed::<Mass, MassGreen>(&r).unwrap();
        assert!((mass.value() - 907.18474).abs() < 1e-10);
        assert_eq!(mass.to_value(MeasUnit(3), &r).unwrap().v, 1.0);
        assert!(lbs.to_typed::<Mass, MassOvenDry>(&r).is_err());
        assert!(
            QtyValue {
                bases: BasisSet::new(),
                ..lbs.clone()
            }
            .to_typed::<Mass, MassGreen>(&r)
            .is_err()
        );
        let cord = QtyValue {
            v: 1.0,
            unit: MeasUnit(12),
            bases: VolStacked::tags(),
        };
        assert!(
            (cord.to_typed::<Volume, VolStacked>(&r).unwrap().value() - 3.624556363776).abs()
                < 1e-12
        );
        assert!(cord.to_typed::<Volume, VolSolid>(&r).is_err());
        assert!(
            QtyValue {
                unit: MeasUnit(999),
                ..lbs.clone()
            }
            .checked_add_in(&lbs, &r)
            .is_err()
        );
    }
    #[test]
    fn nominal_lumber_cannot_become_actual_volume_by_constant() {
        let base = include_str!("../../../registries/units.toml");
        let source = format!(
            "{base}\n[[constant]]\nid = \"nominal-to-actual\"\nfrom = 15\nto = 14\nfactor = \"1/1\"\n"
        );
        assert!(UnitRegistry::parse(source.as_bytes()).is_err());
    }
    #[test]
    fn malformed_catalogues_fail_closed() {
        let source = std::str::from_utf8(include_bytes!("../../../registries/units.toml")).unwrap();
        for (from, to) in [
            ("id = 2", "id = 1"),
            ("dimension = \"Length\"", "dimension = \"Lenght\""),
            ("si = \"381/1250\"", "si = \"762/2500\""),
            ("factor = \"1/12\"", "factor = \"1/13\""),
            ("from = 6", "from = 999"),
        ] {
            assert!(
                UnitRegistry::parse(source.replacen(from, to, 1).as_bytes()).is_err(),
                "{from} -> {to}"
            );
        }
        let noncanonical = source.replacen("si = \"381/1250\"", "si = \"762/2500\"", 1);
        assert_eq!(
            UnitRegistry::parse(noncanonical.as_bytes())
                .unwrap_err()
                .code,
            Some(crate::refusal::RefusalCode(218))
        );
    }
}
