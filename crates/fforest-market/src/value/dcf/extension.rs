//! Admit new actual receipts from a checked cumulative contract continuation.

use super::*;

/// Constructor-private proof that a receipt subset follows a complete prior
/// replay. It binds both reports and their exact inputs, the inherited cutoff,
/// selected occurrence IDs and unchanged cash support/money coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractCashExtension {
    previous: Digest32,
    later: Digest32,
    previous_inputs: Digest32,
    later_inputs: Digest32,
    contract: fforest_core::ids::ContractId,
    basis: DcfBasis,
    scale: u8,
    cutoff: ForestTime,
    through: ForestTime,
    previous_as_of: ForestTime,
    available_at: ForestTime,
    retained_receipts: usize,
    occurrences: Vec<Digest32>,
    bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}
impl ContractCashExtension {
    pub fn previous_replay(&self) -> Digest32 {
        self.previous
    }
    pub fn later_replay(&self) -> Digest32 {
        self.later
    }
    pub fn cutoff(&self) -> ForestTime {
        self.cutoff
    }
    pub fn through(&self) -> ForestTime {
        self.through
    }
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn retained_receipts(&self) -> usize {
        self.retained_receipts
    }
    pub fn occurrences(&self) -> &[Digest32] {
        &self.occurrences
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    /// Checked input bytes, receipt rows and canonical proof bytes. This is an
    /// admission bound, separate from later discount arithmetic work.
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

impl CashSet {
    /// Admit only new actual receipts in a checked cumulative replay. Receipts
    /// already present in `previous`, including those exactly at its through
    /// boundary, remain original cash. Newly introduced receipts must settle
    /// strictly after that boundary; an omitted historical payment cannot be
    /// relabelled as future continuation revenue.
    ///
    /// Same-contract exclusivity in checked unions remains conservative. A
    /// consumer joining original and future cash must retain this ancestry and
    /// combine the already-admitted dated legs explicitly.
    pub fn from_contract_extension(
        previous: &CashReport,
        later: &CashReport,
        cash_basis: CashBasis,
        bases: &MoneyBasisBook,
        units: &FaUnitScales,
        work_limit: u64,
    ) -> Result<Self, DcfError> {
        WorkBudget::new(work_limit)?;
        let input_work = previous
            .inputs_p8()
            .len()
            .saturating_add(later.inputs_p8().len())
            .saturating_add(previous.receipts().len())
            .saturating_add(later.receipts().len());
        if previous.receipts().len() > MAX_DCF_ROWS
            || later.receipts().len() > MAX_DCF_ROWS
            || input_work as u64 > work_limit
        {
            return Err(limit_error());
        }
        if cash_basis.per.is_some() {
            return Err(invalid(
                refusal::code(102),
                "value.dcf.contract_extension.basis",
                "actual contract receipts require an explicit total-cash support",
            ));
        }
        previous.check_money_context(bases, units)?;
        later.check_money_context(bases, units)?;
        later.check_replay_extension(previous)?;
        let mut retained = BTreeSet::new();
        for receipt in previous.receipts() {
            if !retained.insert(receipt.source_id()) {
                return Err(extension_error(
                    218,
                    "previous replay repeats a receipt occurrence",
                ));
            }
        }
        let added = &later.receipts()[previous.receipts().len()..];
        let mut lines = Vec::with_capacity(added.len());
        let mut occurrences = Vec::with_capacity(added.len());
        for receipt in added {
            if receipt.cash().settlement_at <= previous.through() {
                return Err(extension_error(
                    108,
                    "new receipt must settle strictly after the original replay cutoff",
                ));
            }
            if !retained.insert(receipt.source_id()) {
                return Err(extension_error(
                    218,
                    "extension repeats an already retained receipt occurrence",
                ));
            }
            occurrences.push(receipt.source_id());
            lines.push(CashLine {
                cash: receipt.cash().clone(),
                available_at: later.as_of(),
                source: ValueSource {
                    reference: receipt.evidence().source,
                    class: evidence::meet(later.evidence(), &receipt.evidence().class),
                },
                tag: CashTag::Realized {
                    occurrence: receipt.source_id(),
                },
                purpose: CashPurpose::Operating,
            });
        }
        let basis = DcfBasis {
            world: later.world().clone(),
            cash: cash_basis,
            unit: later.unit().clone(),
            money: later.money_basis(),
        };
        let mut extension = ContractCashExtension {
            previous: previous.digest(),
            later: later.digest(),
            previous_inputs: previous.inputs(),
            later_inputs: later.inputs(),
            contract: later.contract().clone(),
            basis: basis.clone(),
            scale: later.currency_scale(),
            cutoff: previous.through(),
            through: later.through(),
            previous_as_of: previous.as_of(),
            available_at: later.as_of(),
            retained_receipts: previous.receipts().len(),
            occurrences,
            bytes: Vec::new(),
            digest: Digest32::default(),
            work_used: 0,
        };
        extension.bytes = bounded_encode(&proof_value(&extension))?;
        extension.work_used = (input_work as u64).saturating_add(extension.bytes.len() as u64);
        if extension.work_used > work_limit {
            return Err(limit_error());
        }
        extension.digest = Digest32::derive("FMT-CAPPROG-1", &extension.bytes);
        Ok(Self {
            basis,
            lines,
            replay: Some(later.digest()),
            replay_available_at: Some(later.as_of()),
            replay_evidence: Some(later.evidence().clone()),
            scenario_projection: None,
            admitted_scale: Some(later.currency_scale()),
            replay_contract: Some(later.contract().clone()),
            replay_extension: Some(extension),
            merged: None,
        })
    }

    pub fn contract_extension(&self) -> Option<&ContractCashExtension> {
        self.replay_extension.as_ref()
    }
}

fn extension_error(code: u16, detail: &str) -> DcfError {
    invalid(refusal::code(code), "value.dcf.contract_extension", detail)
}

fn proof_value(value: &ContractCashExtension) -> Value {
    obj([
        ("format", Value::str("FMT-CAPPROG-1")),
        ("version", 1_u16.to_value()),
        ("kind", Value::str("SuppliedContractCashExtension")),
        ("previous_replay", value.previous.to_value()),
        ("later_replay", value.later.to_value()),
        ("previous_inputs", value.previous_inputs.to_value()),
        ("later_inputs", value.later_inputs.to_value()),
        ("contract", value.contract.to_value()),
        ("world", value.basis.world.to_value()),
        ("cash_basis", cash_basis_value(&value.basis.cash)),
        ("unit", value.basis.unit.to_value()),
        ("money_basis", value.basis.money.to_value()),
        ("currency_scale", value.scale.to_value()),
        ("cutoff", value.cutoff.to_value()),
        ("through", value.through.to_value()),
        ("previous_as_of", value.previous_as_of.to_value()),
        ("available_at", value.available_at.to_value()),
        (
            "retained_receipts",
            (value.retained_receipts as u64).to_value(),
        ),
        ("new_occurrences", value.occurrences.to_value()),
    ])
}

pub(super) fn admission_value(value: &ContractCashExtension) -> Value {
    obj([
        ("digest", value.digest.to_value()),
        ("proof", proof_value(value)),
    ])
}
