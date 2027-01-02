//! FMT-UNITS-1: checked unit declarations and explicit SI boundary conversions.
use super::*;
use crate::ids::Sha256;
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
/// A publisher's rule label is usable for imports before its table is pinned.
/// A checksum identifies pinned bytes; it does not certify a renderer or admit
/// an empirical recovery relationship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleEditionRow {
    pub id: RuleEditionId,
    pub family: String,
    pub source: String,
    pub sha256: Option<Sha256>,
}
impl RuleEditionRow {
    pub const fn is_pinned(&self) -> bool {
        self.sha256.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MerchSpecRow {
    pub id: MerchSpecId,
    pub rule_edition: RuleEditionId,
    pub limits: Vec<String>,
    pub deductions: Vec<String>,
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
    rule_editions: BTreeMap<RuleEditionId, RuleEditionRow>,
    merch_specs: BTreeMap<MerchSpecId, MerchSpecRow>,
}
impl UnitRegistry {
    /// Compile-time data only; S0 performs no filesystem or environment access.
    pub fn embedded() -> Result<Self, UnitsRegistryError> {
        Self::parse(include_bytes!("../../../../registries/units.toml"))
    }
    pub fn parse(bytes: &[u8]) -> Result<Self, UnitsRegistryError> {
        let doc = toml::parse("registries/units.toml", bytes).map_err(|e| UnitsRegistryError {
            row: e.line.to_string(),
            field: "syntax".to_owned(),
            reason: e.to_string(),
            code: Some(crate::refusal::RefusalCode(e.code)),
        })?;
        keys(
            &doc.root,
            "root",
            &["version", "unit", "constant", "rule_edition", "merch_spec"],
        )?;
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
            if dimension == QuantityKind::LumberBoardFeet
                && si.is_some()
                && units
                    .values()
                    .any(|u: &UnitRow| u.dimension == dimension && u.si.is_some())
            {
                return Err(error(
                    &label,
                    "si",
                    "only the actual board foot is a volume; a nominal tally has no SI factor",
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
            if let (Some(a), Some(b)) = (source.si, target.si)
                && a.checked_div(b) != Some(factor)
            {
                return Err(error(
                    &label,
                    "factor",
                    "constant disagrees with the unit definitions",
                ));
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
        let mut rule_editions = BTreeMap::new();
        for (index, t) in rows(&doc.root, "rule_edition")?.into_iter().enumerate() {
            let label = format!("rule_edition[{index}]");
            keys(t, &label, &["id", "family", "source", "sha256"])?;
            let key = text(t, &label, "id")?;
            if !valid_key(key) {
                return Err(error(&label, "id", "invalid rule edition key"));
            }
            let family = text(t, &label, "family")?;
            if !matches!(
                family,
                "doyle" | "scribner-decimal-c" | "international-quarter-inch"
            ) {
                return Err(error(&label, "family", "unknown log-rule family"));
            }
            let source = text(t, &label, "source")?;
            if source.is_empty() || source.chars().any(char::is_control) {
                return Err(error(
                    &label,
                    "source",
                    "expected a nonempty source locator",
                ));
            }
            let sha256 = if t.get("sha256").is_some() {
                Some(text(t, &label, "sha256")?.parse::<Sha256>().map_err(|_| {
                    error(
                        &label,
                        "sha256",
                        "expected exactly 64 lowercase hexadecimal digits",
                    )
                })?)
            } else {
                None
            };
            let id = RuleEditionId(key.to_owned());
            let row = RuleEditionRow {
                id: id.clone(),
                family: family.to_owned(),
                source: source.to_owned(),
                sha256,
            };
            if rule_editions.insert(id, row).is_some() {
                return Err(error(&label, "id", "duplicate rule edition id"));
            }
        }
        let mut merch_specs = BTreeMap::new();
        for (index, t) in rows(&doc.root, "merch_spec")?.into_iter().enumerate() {
            let label = format!("merch_spec[{index}]");
            keys(t, &label, &["id", "rule_edition", "limits", "deductions"])?;
            let key = text(t, &label, "id")?;
            if !valid_key(key) {
                return Err(error(
                    &label,
                    "id",
                    "invalid merchandising specification key",
                ));
            }
            let rule_edition = RuleEditionId(text(t, &label, "rule_edition")?.to_owned());
            if !rule_editions.contains_key(&rule_edition) {
                return Err(error(&label, "rule_edition", "unknown rule edition"));
            }
            for field in ["limits", "deductions"] {
                match t.get(field) {
                    Some(Value::Array(values)) if values.is_empty() => {}
                    _ => {
                        return Err(error(
                            &label,
                            field,
                            "must be an empty array until OPEN-UNIT-1 pins its grammar",
                        ));
                    }
                }
            }
            let id = MerchSpecId(key.to_owned());
            let row = MerchSpecRow {
                id: id.clone(),
                rule_edition,
                limits: Vec::new(),
                deductions: Vec::new(),
            };
            if merch_specs.insert(id, row).is_some() {
                return Err(error(
                    &label,
                    "id",
                    "duplicate merchandising specification id",
                ));
            }
        }
        Ok(Self {
            units,
            constants,
            rule_editions,
            merch_specs,
        })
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
    pub fn rule_edition(&self, id: &RuleEditionId) -> Option<&RuleEditionRow> {
        self.rule_editions.get(id)
    }
    pub fn merch_spec(&self, id: &MerchSpecId) -> Option<&MerchSpecRow> {
        self.merch_specs.get(id)
    }
    pub fn rule_editions(&self) -> impl Iterator<Item = &RuleEditionRow> {
        self.rule_editions.values()
    }
    pub fn merch_specs(&self) -> impl Iterator<Item = &MerchSpecRow> {
        self.merch_specs.values()
    }
    /// Context admission for a labelled log-scale quantity. General raw DTO
    /// admission does not invent these publisher-owned rule/merch rows.
    pub fn validate_log_scale_basis(&self, bases: &BasisSet) -> Result<(), UnitsError> {
        let mut rules = bases.iter().filter_map(|tag| match tag {
            BasisTag::Rule(id) => Some(id),
            _ => None,
        });
        let rule = rules.next().ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        let mut specs = bases.iter().filter_map(|tag| match tag {
            BasisTag::Merch(id) => Some(id),
            _ => None,
        });
        let spec = specs.next().ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        if rules.next().is_some() || specs.next().is_some() {
            return Err(UnitsError::LogRuleMix);
        }
        if self.rule_edition(rule).is_none() {
            return Err(UnitsError::UndeclaredUnitOrBasis);
        }
        let spec = self
            .merch_spec(spec)
            .ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        if &spec.rule_edition != rule {
            return Err(UnitsError::LogRuleMix);
        }
        Ok(())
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
    /// Admit both values and refuse a pair that no sum, difference or comparison may mix.
    pub(super) fn require_combinable(&self, a: &QtyValue, b: &QtyValue) -> Result<(), UnitsError> {
        self.validate_value(a)?;
        self.validate_value(b)?;
        let row = |value: &QtyValue| {
            self.row(value.unit)
                .ok_or(UnitsError::UndeclaredUnitOrBasis)
        };
        require_same_measure((row(a)?, &a.bases), (row(b)?, &b.bases))
    }
}
/// G-UNIT-1 and G-UNIT-2: another kind or measurement basis is a basis mix (105), another log rule
/// or merchandising specification is a rule mix (106), and another unit of the same kind needs a
/// registered conversion (109).
pub(super) fn require_same_measure(
    a: (&UnitRow, &BasisSet),
    b: (&UnitRow, &BasisSet),
) -> Result<(), UnitsError> {
    if a.0.dimension != b.0.dimension {
        return Err(UnitsError::BasisMismatch);
    }
    if a.1 != b.1 {
        let rule_tags = |bases: &BasisSet| {
            bases
                .iter()
                .filter(|tag| matches!(tag, BasisTag::Rule(_) | BasisTag::Merch(_)))
                .cloned()
                .collect::<BasisSet>()
        };
        if rule_tags(a.1) != rule_tags(b.1) {
            return Err(UnitsError::LogRuleMix);
        }
        return Err(UnitsError::BasisMismatch);
    }
    if a.0 != b.0 {
        return Err(UnitsError::UnregisteredConversion);
    }
    Ok(())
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
        registry.require_combinable(self, rhs)?;
        self.combine_admitted(rhs, false)
    }
    pub fn checked_sub_in(&self, rhs: &Self, registry: &UnitRegistry) -> Result<Self, UnitsError> {
        registry.require_combinable(self, rhs)?;
        self.combine_admitted(rhs, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_catalogue_has_exact_definitions() {
        let r = UnitRegistry::embedded().unwrap();
        assert_eq!(r.units().count(), 30);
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
        let base = include_str!("../../../../registries/units.toml");
        let source = format!(
            "{base}\n[[constant]]\nid = \"nominal-to-actual\"\nfrom = 15\nto = 14\nfactor = \"1/1\"\n"
        );
        assert!(UnitRegistry::parse(source.as_bytes()).is_err());
    }
    #[test]
    fn planted_catalogue_errors_name_their_row_and_field() {
        let source = include_str!("../../../../registries/units.toml");
        let nominal = "id = 15\ndimension = \"LumberBoardFeet\"";
        let log_scale = "id = 16\ndimension = \"LogScaleBoardFeet\"";
        let edition = "rule_edition = \"ipcc-ar6-molar-44-12\"";
        for (from, to, row, field, code) in [
            ("id = 2", "id = 1", "unit[1]", "id", None),
            ("\"Length\"", "\"length\"", "unit[4]", "dimension", None),
            ("[\"Stacked\"]", "[\"stacked\"]", "unit[11]", "bases", None),
            ("si = \"1/1\"", "si = \"0/1\"", "unit[0]", "si", None),
            ("si = \"1/1\"", "si = \"2/4\"", "unit[0]", "si", Some(218)),
            (nominal, "si = \"1/400\"", "unit[14]", "si", None),
            (log_scale, "si = \"1/400\"", "unit[15]", "si", None),
            ("from = 6", "from = 999", "constant[0]", "from", None),
            ("to = 5", "to = 999", "constant[0]", "to", None),
            ("\"lb-to-kg\"", "\"ft-to-m\"", "constant[1]", "id", None),
            ("\"11/3\"", "\"44/12\"", "constant[4]", "factor", Some(218)),
            ("\"11/3\"", "\"0/1\"", "constant[4]", "factor", None),
            ("\"11/3\"", "\"-11/3\"", "constant[4]", "factor", None),
            (edition, "", "constant[4]", "rule_edition", None),
        ] {
            assert!(source.contains(from), "{from}");
            let to = if from.starts_with("id = 1") {
                format!("{from}\n{to}")
            } else {
                to.to_owned()
            };
            let err = UnitRegistry::parse(source.replacen(from, &to, 1).as_bytes()).unwrap_err();
            assert_eq!(
                (err.row.as_str(), err.field.as_str(), err.code),
                (row, field, code.map(crate::refusal::RefusalCode)),
                "{from} -> {to}: {err}"
            );
        }
        let outside_subset = format!("{source}\nwhen = 1979-05-27\n");
        let err = UnitRegistry::parse(outside_subset.as_bytes()).unwrap_err();
        assert_eq!(err.field, "syntax");
        assert_eq!(err.code, Some(crate::refusal::RefusalCode(527)));
    }
    #[test]
    fn committed_constants_are_from_to_slugs_of_exact_definitions() {
        let r = UnitRegistry::embedded().unwrap();
        let slug = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric());
        for (id, row) in &r.constants {
            let (from, to) = id.split_once("-to-").expect("a from-to slug");
            assert!(slug(from) && slug(to) && *id == id.to_lowercase(), "{id}");
            assert!(row.factor > Ratio::ZERO && row.from != row.to, "{id}");
        }
        // OPEN-UNIT-2: the US survey foot is not in the catalogue.
        let survey = Ratio::new(1200, 3937).unwrap();
        assert!(r.units().all(|u| u.si != Some(survey)));
        let inch = r.constant("in-to-ft").unwrap().factor;
        assert_eq!(inch.checked_mul(inch), Some(Ratio::new(1, 144).unwrap()));
    }
    #[test]
    fn malformed_catalogues_fail_closed() {
        let source =
            std::str::from_utf8(include_bytes!("../../../../registries/units.toml")).unwrap();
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
