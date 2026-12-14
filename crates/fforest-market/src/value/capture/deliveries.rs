//! Reconcile actual receipts without giving each invoice its own copy of
//! the intervention cost. Evidence order must not depend on caller order.
use super::{
    CaptureRequest, CashReport, MarketContext, ValuationError, admit_history, error, evidence,
    minor,
};
use crate::contracts::{InvoiceBasis, MeasurementSource};
use fforest_core::{
    canonical::{Canonical, Value, obj, variant},
    ids::ContractId,
    money::{
        Money,
        wide::{WideInt, WorkBudget},
    },
    units::EvidenceClass,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_CONTRACTS: usize = 256;
const MAX_RECEIPTS: usize = 4096;

fn roster<'a>(
    req: &CaptureRequest<'_>,
    reports: &'a [CashReport],
    template: &Money,
    ctx: &MarketContext<'_>,
) -> Result<BTreeMap<&'a ContractId, &'a CashReport>, ValuationError> {
    let mut by_contract = BTreeMap::new();
    let mut events = BTreeSet::new();
    let mut sources = BTreeSet::new();
    let mut lots = BTreeSet::new();
    let mut invoices = BTreeSet::new();
    let mut remaining = MAX_RECEIPTS;
    for report in reports {
        admit_history(req, report, template, ctx)?;
        let [bill] = report.invoices() else {
            return Err(error(
                218,
                "capture.delivery.invoice",
                "expected one invoice per contract",
            ));
        };
        let InvoiceBasis::Measured {
            kind: MeasurementSource::AcceptedDelivery,
            lots: wood,
            ..
        } = bill.basis()
        else {
            return Err(error(
                218,
                "capture.delivery.basis",
                "expected an accepted delivery",
            ));
        };
        if wood.is_empty() || report.totals().advances_received.mantissa != 0 {
            return Err(error(
                218,
                "capture.delivery.basis",
                "require identified lots and no unlinked advances",
            ));
        }
        if by_contract.insert(report.contract(), report).is_some()
            || !invoices.insert(bill.invoice())
            || !events.insert(bill.event())
            || !sources.insert(bill.operational_source())
            || !wood.iter().all(|lot| lots.insert(*lot))
        {
            return Err(error(
                101,
                "capture.delivery",
                "repeated contract, invoice, delivery, event or lot",
            ));
        }
        remaining = remaining
            .checked_sub(report.receipts().len())
            .ok_or_else(|| error(242, "capture.delivery.receipts", "receipt bound exceeded"))?;
        for payment in report.receipts() {
            if !events.insert(payment.event()) || !sources.insert(payment.source_id()) {
                return Err(error(
                    101,
                    "capture.delivery.receipts",
                    "repeated settlement event or source",
                ));
            }
        }
    }
    Ok(by_contract)
}

pub(super) fn difference(
    req: &CaptureRequest<'_>,
    baseline: &[CashReport],
    alternative: &[CashReport],
    surplus: &Money,
    ctx: &MarketContext<'_>,
    work: &mut WorkBudget,
) -> Result<(Money, EvidenceClass, Value), ValuationError> {
    if baseline.len() > MAX_CONTRACTS || alternative.len() > MAX_CONTRACTS {
        return Err(error(
            242,
            "capture.delivery.contracts",
            "contract bound exceeded",
        ));
    }
    if req.cash_basis.per.is_some() {
        return Err(error(
            102,
            "capture.cash_basis",
            "delivery receipts are aggregate cash",
        ));
    }
    if baseline.len() != alternative.len() || (baseline.is_empty() && surplus.mantissa != 0) {
        return Err(error(
            218,
            "capture.delivery.contracts",
            "expected matching deliveries for the supplied surplus",
        ));
    }
    let before = roster(req, baseline, surplus, ctx)?;
    let after = roster(req, alternative, surplus, ctx)?;
    let mut delta = WideInt::from_i128(0);
    let mut class = EvidenceClass::Derived;
    let mut rows = Vec::with_capacity(before.len());
    for (key, a) in before {
        let b = after.get(key).ok_or_else(|| {
            error(
                218,
                "capture.delivery.contract",
                "contract missing from alternative",
            )
        })?;
        let left = &a.invoices()[0];
        let right = &b.invoices()[0];
        if left.invoice() != right.invoice()
            || left.operational_source() != right.operational_source()
            || left.event() != right.event()
            || left.issued_at() != right.issued_at()
            || left.basis() != right.basis()
        {
            return Err(error(
                218,
                "capture.delivery.invoice",
                "contract changed invoice identity or delivered wood",
            ));
        }
        let old = &a.totals().actual_cash;
        let new = &b.totals().actual_cash;
        delta = delta
            .add(&WideInt::from_i128(new.mantissa), work)?
            .sub(&WideInt::from_i128(old.mantissa), work)?;
        class = evidence::meet(&class, &evidence::meet(a.evidence(), b.evidence()));
        rows.push(obj([
            ("contract", key.to_value()),
            ("delivery", left.operational_source().to_value()),
            ("baseline", a.digest().to_value()),
            ("alternative", b.digest().to_value()),
            ("baseline_cash", old.to_value()),
            ("alternative_cash", new.to_value()),
        ]));
    }
    Ok((
        minor(delta.to_i128()?, surplus, ctx)?,
        class,
        variant("MatchedDeliveries", Value::Array(rows)),
    ))
}
