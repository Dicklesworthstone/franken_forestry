//! §22.6 S0 rights and income-stream wire DTOs (BD-700; B3D-WP-01b-24, B3D-WP-20-62).
//!
//! Pure wire DTOs shared across §17, §20, §22 and M3 rights/carbon consumers.
//! `IncomeStream::terms_floor_class` returns `Some(EvidenceClass::Assertion)`
//! when `instrument` is `None`.

use crate::{
    canonical::{Canonical, Error, Value, obj, require_fields, unit_variant},
    ids::{ClaimRef, DocRef, FootprintRef, ParcelId},
    time::{ForestTime, TimeInterval},
    units::EvidenceClass,
};

/// The 12 rights kinds of §22.6.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RightKind {
    Timber,
    Carbon,
    Easement,
    Hbu,
    Recreation,
    Hunting,
    Mineral,
    Water,
    Mitigation,
    Solar,
    Wind,
    TowerUtility,
}

impl Canonical for RightKind {
    fn to_value(&self) -> Value {
        unit_variant(match self {
            Self::Timber => "Timber",
            Self::Carbon => "Carbon",
            Self::Easement => "Easement",
            Self::Hbu => "Hbu",
            Self::Recreation => "Recreation",
            Self::Hunting => "Hunting",
            Self::Mineral => "Mineral",
            Self::Water => "Water",
            Self::Mitigation => "Mitigation",
            Self::Solar => "Solar",
            Self::Wind => "Wind",
            Self::TowerUtility => "TowerUtility",
        })
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        match v.as_str() {
            Some("Timber") => Ok(Self::Timber),
            Some("Carbon") => Ok(Self::Carbon),
            Some("Easement") => Ok(Self::Easement),
            Some("Hbu") => Ok(Self::Hbu),
            Some("Recreation") => Ok(Self::Recreation),
            Some("Hunting") => Ok(Self::Hunting),
            Some("Mineral") => Ok(Self::Mineral),
            Some("Water") => Ok(Self::Water),
            Some("Mitigation") => Ok(Self::Mitigation),
            Some("Solar") => Ok(Self::Solar),
            Some("Wind") => Ok(Self::Wind),
            Some("TowerUtility") => Ok(Self::TowerUtility),
            _ => Err(Error::new(0, "unknown RightKind")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IncomeClass {
    Recurring,
    Optional,
    FiniteMonetization,
}

impl Canonical for IncomeClass {
    fn to_value(&self) -> Value {
        unit_variant(match self {
            Self::Recurring => "Recurring",
            Self::Optional => "Optional",
            Self::FiniteMonetization => "FiniteMonetization",
        })
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        match v.as_str() {
            Some("Recurring") => Ok(Self::Recurring),
            Some("Optional") => Ok(Self::Optional),
            Some("FiniteMonetization") => Ok(Self::FiniteMonetization),
            _ => Err(Error::new(0, "unknown IncomeClass")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RightsBundle {
    pub parcel: ParcelId,
    pub as_of: ForestTime,
    pub rights: Vec<(RightKind, FootprintRef, TimeInterval, Option<DocRef>)>,
}

impl Canonical for RightsBundle {
    fn to_value(&self) -> Value {
        obj([
            ("as_of", self.as_of.to_value()),
            ("parcel", self.parcel.to_value()),
            (
                "rights",
                Value::Array(
                    self.rights
                        .iter()
                        .map(|(kind, fp, iv, doc)| {
                            Value::Array(vec![
                                kind.to_value(),
                                fp.to_value(),
                                iv.to_value(),
                                doc.to_value(),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["as_of", "parcel", "rights"])?;
        let rows = v
            .get("rights")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "RightsBundle.rights must be an array"))?;
        let mut rights = Vec::with_capacity(rows.len());
        for row in rows {
            let elems = row
                .as_array()
                .filter(|a| a.len() == 4)
                .ok_or_else(|| Error::new(0, "rights entry must be a 4-tuple"))?;
            rights.push((
                RightKind::from_value(&elems[0])?,
                FootprintRef::from_value(&elems[1])?,
                TimeInterval::from_value(&elems[2])?,
                Option::<DocRef>::from_value(&elems[3])?,
            ));
        }
        Ok(Self {
            parcel: ParcelId::from_value(v.get("parcel").expect("checked"))?,
            as_of: ForestTime::from_value(v.get("as_of").expect("checked"))?,
            rights,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncomeStream {
    pub right: RightKind,
    pub class: IncomeClass,
    /// Contract-family claim ref (family check belongs to the claim consumer).
    pub terms: ClaimRef,
    /// World-family input claim refs.
    pub inputs: Vec<ClaimRef>,
    /// `None` => terms rest on an `Assertion`.
    pub instrument: Option<DocRef>,
}

impl IncomeStream {
    /// Returns `Some(EvidenceClass::Assertion)` when `instrument` is `None`;
    /// downstream consumers must cap the stream's class there.
    pub fn terms_floor_class(&self) -> Option<EvidenceClass> {
        if self.instrument.is_none() {
            Some(EvidenceClass::Assertion)
        } else {
            None
        }
    }
}

impl Canonical for IncomeStream {
    fn to_value(&self) -> Value {
        obj([
            ("class", self.class.to_value()),
            ("inputs", self.inputs.to_value()),
            ("instrument", self.instrument.to_value()),
            ("right", self.right.to_value()),
            ("terms", self.terms.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["class", "inputs", "instrument", "right", "terms"])?;
        Ok(Self {
            right: RightKind::from_value(v.get("right").expect("checked"))?,
            class: IncomeClass::from_value(v.get("class").expect("checked"))?,
            terms: ClaimRef::from_value(v.get("terms").expect("checked"))?,
            inputs: Vec::<ClaimRef>::from_value(v.get("inputs").expect("checked"))?,
            instrument: Option::<DocRef>::from_value(v.get("instrument").expect("checked"))?,
        })
    }
}
