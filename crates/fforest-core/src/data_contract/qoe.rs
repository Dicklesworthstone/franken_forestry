//! §26.8 S0 quality-of-earnings wire DTOs (BD-700).
//!
//! `QoeCheckReport` carries nine slots (`index = class - 1`, empty = clear).
//! Construction and P-8 decode validate every flag's `class` in `1..=9` and
//! exact slot agreement. Only `Misclassification` and `PolicyBreach` refuse
//! 198 in recurring metrics (enforced downstream by G-QOE-1).

use crate::{
    canonical::{Canonical, Error, Value, obj, require_fields, unit_variant},
    ids::{ClaimRef, Digest32, EntityId},
    money::MoneyBasisId,
    refusal::{REF_218, Refusal},
    time::{ForestTime, PeriodId},
    units::{Interval, RuleEditionId},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ValuationBasis {
    BookHistoricalCost,
    ManagementEconomicValue,
    TaxTimberBasis,
    ReplacementCost,
    NetRealizableValue,
}

impl Canonical for ValuationBasis {
    fn to_value(&self) -> Value {
        unit_variant(match self {
            Self::BookHistoricalCost => "BookHistoricalCost",
            Self::ManagementEconomicValue => "ManagementEconomicValue",
            Self::TaxTimberBasis => "TaxTimberBasis",
            Self::ReplacementCost => "ReplacementCost",
            Self::NetRealizableValue => "NetRealizableValue",
        })
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        match v.as_str() {
            Some("BookHistoricalCost") => Ok(Self::BookHistoricalCost),
            Some("ManagementEconomicValue") => Ok(Self::ManagementEconomicValue),
            Some("TaxTimberBasis") => Ok(Self::TaxTimberBasis),
            Some("ReplacementCost") => Ok(Self::ReplacementCost),
            Some("NetRealizableValue") => Ok(Self::NetRealizableValue),
            _ => Err(Error::new(0, "unknown ValuationBasis")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QoeFindingKind {
    Diagnostic,
    Misclassification,
    PolicyBreach,
    ModelUnknown,
    EvidenceFailure,
}

impl QoeFindingKind {
    /// §25.3: only `Misclassification` and `PolicyBreach` refuse 198 in recurring metrics.
    pub const fn refuses_recurring_198(self) -> bool {
        matches!(self, Self::Misclassification | Self::PolicyBreach)
    }
}

impl Canonical for QoeFindingKind {
    fn to_value(&self) -> Value {
        unit_variant(match self {
            Self::Diagnostic => "Diagnostic",
            Self::Misclassification => "Misclassification",
            Self::PolicyBreach => "PolicyBreach",
            Self::ModelUnknown => "ModelUnknown",
            Self::EvidenceFailure => "EvidenceFailure",
        })
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        match v.as_str() {
            Some("Diagnostic") => Ok(Self::Diagnostic),
            Some("Misclassification") => Ok(Self::Misclassification),
            Some("PolicyBreach") => Ok(Self::PolicyBreach),
            Some("ModelUnknown") => Ok(Self::ModelUnknown),
            Some("EvidenceFailure") => Ok(Self::EvidenceFailure),
            _ => Err(Error::new(0, "unknown QoeFindingKind")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QoeFlag {
    pub class: u8,
    pub kind: QoeFindingKind,
    pub basis: ValuationBasis,
    pub metric: ClaimRef,
    pub threshold: ClaimRef,
    pub rules_version: RuleEditionId,
}

impl QoeFlag {
    pub fn validate(&self) -> Result<(), Error> {
        if !(1..=9).contains(&self.class) {
            return Err(Error::new(0, "QoeFlag.class must lie in 1..=9"));
        }
        RuleEditionId::from_value(&self.rules_version.to_value())?;
        Ok(())
    }

    pub const fn refuses_recurring_198(&self) -> bool {
        self.kind.refuses_recurring_198()
    }
}

impl Canonical for QoeFlag {
    fn to_value(&self) -> Value {
        obj([
            ("basis", self.basis.to_value()),
            ("class", self.class.to_value()),
            ("kind", self.kind.to_value()),
            ("metric", self.metric.to_value()),
            ("rules_version", self.rules_version.to_value()),
            ("threshold", self.threshold.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "basis",
                "class",
                "kind",
                "metric",
                "rules_version",
                "threshold",
            ],
        )?;
        let flag = Self {
            class: u8::from_value(v.get("class").expect("checked"))?,
            kind: QoeFindingKind::from_value(v.get("kind").expect("checked"))?,
            basis: ValuationBasis::from_value(v.get("basis").expect("checked"))?,
            metric: ClaimRef::from_value(v.get("metric").expect("checked"))?,
            threshold: ClaimRef::from_value(v.get("threshold").expect("checked"))?,
            rules_version: RuleEditionId::from_value(v.get("rules_version").expect("checked"))?,
        };
        flag.validate()?;
        Ok(flag)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QoeCheckReport {
    pub entity: EntityId,
    pub period: PeriodId,
    pub rules_version: RuleEditionId,
    pub basis: MoneyBasisId,
    pub window: Interval<ForestTime>,
    pub classes: [Vec<QoeFlag>; 9],
    pub pack: Digest32,
}

impl QoeCheckReport {
    pub fn validate(&self) -> Result<(), Refusal> {
        let err = || Refusal::at(REF_218, "data_contract.qoe_report").expect("fixed refusal");
        EntityId::from_value(&self.entity.to_value()).map_err(|_| err())?;
        self.period.validate().map_err(|_| err())?;
        RuleEditionId::from_value(&self.rules_version.to_value()).map_err(|_| err())?;
        for (slot, flags) in self.classes.iter().enumerate() {
            let expected_class = (slot + 1) as u8;
            for flag in flags {
                if flag.validate().is_err() || flag.class != expected_class {
                    return Err(err());
                }
            }
        }
        Ok(())
    }

    pub fn new(
        entity: EntityId,
        period: PeriodId,
        rules_version: RuleEditionId,
        basis: MoneyBasisId,
        window: Interval<ForestTime>,
        classes: [Vec<QoeFlag>; 9],
        pack: Digest32,
    ) -> Result<Self, Refusal> {
        let report = Self {
            entity,
            period,
            rules_version,
            basis,
            window,
            classes,
            pack,
        };
        report.validate()?;
        Ok(report)
    }

    /// True iff the 1-indexed class `1..=9` has zero flags.
    pub fn is_class_clear(&self, class: u8) -> Option<bool> {
        if !(1..=9).contains(&class) {
            return None;
        }
        Some(self.classes[usize::from(class - 1)].is_empty())
    }
}

impl Canonical for QoeCheckReport {
    fn to_value(&self) -> Value {
        obj([
            ("basis", self.basis.to_value()),
            (
                "classes",
                Value::Array(self.classes.iter().map(Canonical::to_value).collect()),
            ),
            ("entity", self.entity.to_value()),
            ("pack", self.pack.to_value()),
            ("period", self.period.to_value()),
            ("rules_version", self.rules_version.to_value()),
            ("window", self.window.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "basis",
                "classes",
                "entity",
                "pack",
                "period",
                "rules_version",
                "window",
            ],
        )?;
        let rows = v
            .get("classes")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "QoeCheckReport.classes must be an array"))?;
        if rows.len() != 9 {
            return Err(Error::new(
                0,
                "QoeCheckReport.classes must have exactly 9 slots",
            ));
        }
        let mut parsed: Vec<Vec<QoeFlag>> = Vec::with_capacity(9);
        for (slot, row) in rows.iter().enumerate() {
            let flags = Vec::<QoeFlag>::from_value(row)?;
            let expected = (slot + 1) as u8;
            for f in &flags {
                if f.class != expected {
                    return Err(Error::new(
                        0,
                        format!(
                            "QoeFlag class {} does not match slot {} (expected {})",
                            f.class, slot, expected
                        ),
                    ));
                }
            }
            parsed.push(flags);
        }
        let classes: [Vec<QoeFlag>; 9] = parsed.try_into().expect("checked length 9");
        let report = Self {
            entity: EntityId::from_value(v.get("entity").expect("checked"))?,
            period: PeriodId::from_value(v.get("period").expect("checked"))?,
            rules_version: RuleEditionId::from_value(v.get("rules_version").expect("checked"))?,
            basis: MoneyBasisId::from_value(v.get("basis").expect("checked"))?,
            window: Interval::<ForestTime>::from_value(v.get("window").expect("checked"))?,
            classes,
            pack: Digest32::from_value(v.get("pack").expect("checked"))?,
        };
        report
            .validate()
            .map_err(|_| Error::new(0, "invalid QoeCheckReport"))?;
        Ok(report)
    }
}
