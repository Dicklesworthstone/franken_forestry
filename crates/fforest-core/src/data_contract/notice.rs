//! §23.4 S0 obligation stale-notice wire DTO (BD-700; B3D-WP-11a-65).

use crate::{
    canonical::{Canonical, Error, Value, obj, require_fields},
    ids::{EventId, RequirementId, UnitId},
    time::ForestTime,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanLineStaleNotice {
    pub unit: UnitId,
    pub requirement: RequirementId,
    pub event: EventId,
    pub unit_epoch: u64,
    pub at: ForestTime,
}

impl Canonical for PlanLineStaleNotice {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("event", self.event.to_value()),
            ("requirement", self.requirement.to_value()),
            ("unit", self.unit.to_value()),
            ("unit_epoch", self.unit_epoch.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["at", "event", "requirement", "unit", "unit_epoch"])?;
        Ok(Self {
            unit: UnitId::from_value(v.get("unit").expect("checked"))?,
            requirement: RequirementId::from_value(v.get("requirement").expect("checked"))?,
            event: EventId::from_value(v.get("event").expect("checked"))?,
            unit_epoch: u64::from_value(v.get("unit_epoch").expect("checked"))?,
            at: ForestTime::from_value(v.get("at").expect("checked"))?,
        })
    }
}
