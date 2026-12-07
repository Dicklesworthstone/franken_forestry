//! Checked ancestry between immutable cumulative contract cash replays.

use super::*;
use fforest_core::canonical::Value;

impl CashReport {
    /// Check that this later replay retains the complete earlier event prefix,
    /// its original contract/registry declarations and every exact old receipt.
    /// Through/as-of may advance or remain equal, but cannot move backwards.
    /// This validates supplied replay ancestry, not bank or payment authority.
    pub fn check_replay_extension(&self, previous: &CashReport) -> Result<(), ContractError> {
        self.checked_extension_inputs(previous).map(|_| ())
    }

    /// Admit an actual continuation of a closed accounting horizon. Every
    /// appended financial event, including noncash invoice and recognition
    /// events, must occur strictly after the earlier through boundary. Old
    /// events at that boundary stay in the exact retained prefix.
    ///
    /// This stronger check is bounded before canonical inputs are decoded.
    /// Its returned work charge lets a composing caller account for the join.
    /// It does not infer that an invoice is paid or authenticate a receipt.
    pub fn check_continuation_extension(
        &self,
        previous: &CashReport,
        work_limit: u64,
    ) -> Result<u64, ContractError> {
        WorkBudget::new(work_limit)?;
        // Input bytes bound both canonical parsing and exact prefix comparison.
        // Receipt rows account for the additional opaque receipt-prefix check.
        let mut work_used = (previous.inputs_p8().len() as u64)
            .saturating_add(self.inputs_p8().len() as u64)
            .saturating_mul(2)
            .saturating_add(previous.receipts.len() as u64)
            .saturating_add(self.receipts.len() as u64);
        if work_used > work_limit {
            return Err(extension_limit());
        }
        let (old, new) = self.checked_extension_inputs(previous)?;
        let (Some(Value::Array(prior)), Some(Value::Array(events))) =
            (old.get("events"), new.get("events"))
        else {
            return Err(ContractError::new(
                218,
                "contracts.extension.history",
                "checked replay lacks a canonical event history",
            ));
        };
        work_used = work_used.saturating_add((events.len() - prior.len()) as u64);
        if work_used > work_limit {
            return Err(extension_limit());
        }
        for event in &events[prior.len()..] {
            let value = event.get("at").ok_or_else(|| {
                ContractError::new(
                    218,
                    "contracts.extension.event",
                    "checked financial event lacks its occurrence date",
                )
            })?;
            if ForestTime::from_value(value)? <= previous.through {
                return Err(ContractError::new(
                    108,
                    "contracts.extension.cutoff",
                    "new financial events must occur strictly after the closed horizon",
                ));
            }
        }
        Ok(work_used)
    }

    fn checked_extension_inputs(
        &self,
        previous: &CashReport,
    ) -> Result<(Value, Value), ContractError> {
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
        Ok((old, new))
    }
}

fn extension_limit() -> ContractError {
    ContractError::new(
        242,
        "contracts.extension.work",
        "cumulative financial history exceeds the supplied continuation work budget",
    )
}
