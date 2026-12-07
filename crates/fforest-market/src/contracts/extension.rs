//! Checked ancestry between immutable cumulative contract cash replays.

use super::*;
use fforest_core::canonical::Value;

impl CashReport {
    /// Check that this later replay retains the complete earlier event prefix,
    /// its original contract/registry declarations and every exact old receipt.
    /// Through/as-of may advance or remain equal, but cannot move backwards.
    /// This validates supplied replay ancestry, not bank or payment authority.
    pub fn check_replay_extension(&self, previous: &CashReport) -> Result<(), ContractError> {
        if self.through < previous.through || self.as_of < previous.as_of {
            return Err(ContractError::new(
                108,
                "contracts.extension.time",
                "cumulative replay boundaries cannot move backwards",
            ));
        }
        if self.contract != previous.contract || self.world != previous.world {
            return Err(ContractError::new(
                214,
                "contracts.extension.context",
                "later replay changed the original contract or world",
            ));
        }
        if self.coordinate != previous.coordinate {
            return Err(ContractError::new(
                115,
                "contracts.extension.money",
                "later replay changed the admitted currency or economic definition",
            ));
        }
        let old = canonical::decode(previous.inputs_p8())?;
        let new = canonical::decode(self.inputs_p8())?;
        for field in ["version", "method", "terms", "products", "money"] {
            if old.get(field).is_none() || old.get(field) != new.get(field) {
                return Err(ContractError::new(
                    214,
                    "contracts.extension.declaration",
                    "later replay changed its original contract or registry declaration",
                ));
            }
        }
        let (Some(Value::Array(prior)), Some(Value::Array(events))) =
            (old.get("events"), new.get("events"))
        else {
            return Err(ContractError::new(
                218,
                "contracts.extension.history",
                "checked replay lacks a canonical event history",
            ));
        };
        if !events.starts_with(prior) {
            return Err(ContractError::new(
                214,
                "contracts.extension.history",
                "later replay must retain the complete original event prefix",
            ));
        }
        if !self.receipts.starts_with(&previous.receipts) {
            return Err(ContractError::new(
                218,
                "contracts.extension.receipts",
                "later replay must retain each original receipt exactly",
            ));
        }
        Ok(())
    }
}
