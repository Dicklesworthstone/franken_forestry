//! Complete bounded diagnostic records. These are not FMT-OFFER-1 contracts,
//! authenticated payment receipts, ledger postings or tax events.

use super::*;
use fforest_core::canonical::{Value, obj, variant};

const MAX_EVENT_BYTES: usize = 512 * 1024;

fn evidence(value: &ContractEvidence) -> Value {
    obj([
        ("source", value.source.digest.to_value()),
        ("class", value.class.to_value()),
    ])
}
fn coordinate(value: &MoneyCoordinate) -> Value {
    obj([
        ("unit", value.unit.to_value()),
        ("basis", value.basis.to_value()),
        ("definition", value.definition.to_value()),
        ("scale", value.scale.to_value()),
    ])
}
fn form(value: SaleForm) -> Value {
    Value::str(match value {
        SaleForm::LumpSumStanding => "LumpSumStanding",
        SaleForm::PayAsCut => "PayAsCut",
        SaleForm::Delivered => "Delivered",
    })
}
fn terms(value: &ContractTerms, context: &ContractContext<'_>) -> Result<Value, ContractError> {
    let price = match &value.price {
        ContractPrice::LumpSum { amount } => {
            variant("LumpSum", obj([("amount", amount.to_value())]))
        }
        ContractPrice::Measured {
            product,
            amount,
            per,
        } => variant(
            "Measured",
            obj([
                ("product", product.to_value()),
                ("amount", amount.to_value()),
                ("per", quantity_record(per, context.quantities)?),
            ]),
        ),
    };
    Ok(obj([
        ("contract", value.contract.to_value()),
        ("world", value.world.to_value()),
        ("form", form(value.form)),
        ("price", price),
        (
            "payment",
            obj([
                ("net_days", value.payment.net_days.to_value()),
                ("day_convention", Value::str("UTC calendar days")),
                ("holdback", value.payment.holdback.to_value()),
            ]),
        ),
        ("valid_from", value.valid_from.to_value()),
        ("valid_until", value.valid_until.to_value()),
        ("available_at", value.available_at.to_value()),
        ("evidence", evidence(&value.evidence)),
    ]))
}
fn basis(value: &InvoiceBasis, context: &ContractContext<'_>) -> Result<Value, ContractError> {
    Ok(match value {
        InvoiceBasis::Closing { at } => variant("Closing", obj([("at", at.to_value())])),
        InvoiceBasis::Measured {
            kind,
            product,
            at,
            quantity,
            lots,
        } => variant(
            "Measured",
            obj([
                (
                    "kind",
                    Value::str(match kind {
                        MeasurementSource::Scale => "Scale",
                        MeasurementSource::AcceptedDelivery => "AcceptedDelivery",
                    }),
                ),
                ("product", product.to_value()),
                ("at", at.to_value()),
                ("quantity", quantity_record(quantity, context.quantities)?),
                (
                    "lots",
                    Value::Array(lots.iter().map(Canonical::to_value).collect()),
                ),
            ]),
        ),
    })
}
fn event(value: &ContractEvent, context: &ContractContext<'_>) -> Result<Value, ContractError> {
    let action = match &value.action {
        ContractAction::Advance { cash } => variant("Advance", obj([("cash", cash.to_value())])),
        ContractAction::IssueInvoice {
            invoice,
            basis: source,
            advance_offset,
        } => variant(
            "IssueInvoice",
            obj([
                ("invoice", invoice.to_value()),
                ("basis", basis(source, context)?),
                ("advance_offset", advance_offset.to_value()),
            ]),
        ),
        ContractAction::Recognize { invoice, amount } => variant(
            "Recognize",
            obj([
                ("invoice", invoice.to_value()),
                ("amount", amount.to_value()),
            ]),
        ),
        ContractAction::Payment {
            invoice,
            principal,
            holdback_release,
        } => variant(
            "Payment",
            obj([
                ("invoice", invoice.to_value()),
                ("principal", principal.to_value()),
                ("holdback_release", holdback_release.to_value()),
            ]),
        ),
    };
    Ok(obj([
        ("id", value.id.to_value()),
        ("source_id", value.source_id.to_value()),
        ("at", value.at.to_value()),
        ("available_at", value.available_at.to_value()),
        ("evidence", evidence(&value.evidence)),
        ("action", action),
    ]))
}
fn charge(used: &mut usize, bytes: usize, limit: usize) -> Result<(), ContractError> {
    *used = used
        .checked_add(bytes)
        .filter(|size| *size <= limit)
        .ok_or_else(|| {
            ContractError::new(
                242,
                "contracts.record",
                "canonical input or output exceeds its byte bound",
            )
        })?;
    Ok(())
}

pub(super) fn inputs(
    request: &CashReplayRequest<'_>,
    context: &ContractContext<'_>,
    money: &MoneyCoordinate,
) -> Result<Vec<u8>, ContractError> {
    let mut used = 0;
    let terms = terms(request.terms, context)?;
    charge(
        &mut used,
        canonical::encode(&terms)?.len(),
        MAX_CONTRACT_INPUT_BYTES,
    )?;
    let products = if let Some(products) = context.products {
        charge(
            &mut used,
            products.inputs_p8().len(),
            MAX_CONTRACT_INPUT_BYTES,
        )?;
        canonical::decode(products.inputs_p8())?
    } else {
        Value::Null
    };
    let mut events = Vec::with_capacity(request.events.len());
    for value in request.events {
        let value = event(value, context)?;
        let size = canonical::encode(&value)?.len();
        if size > MAX_EVENT_BYTES {
            return Err(ContractError::new(
                242,
                "contracts.event.record",
                "one event exceeds 512 KiB",
            ));
        }
        charge(&mut used, size, MAX_CONTRACT_INPUT_BYTES)?;
        events.push(value);
    }
    let bytes = canonical::encode(&obj([
        ("version", 1_u8.to_value()),
        ("method", Value::str("supplied-contract-cash-v1")),
        ("terms", terms),
        ("through", request.through.to_value()),
        ("as_of", request.as_of.to_value()),
        ("products", products),
        ("money", coordinate(money)),
        ("events", Value::Array(events)),
    ]))?;
    charge(&mut 0, bytes.len(), MAX_CONTRACT_INPUT_BYTES)?;
    Ok(bytes)
}

fn rounding(value: &MoneyRoundingRecord) -> Value {
    obj([
        ("site", value.rounding.site.to_value()),
        ("rule", (value.rounding.rule as u8).to_value()),
        ("scale", value.rounding.scale.to_value()),
        ("input", canonical::hex_bytes(&value.input)),
        ("output", value.output.to_value()),
    ])
}
fn invoice(value: &InvoiceRecord, context: &ContractContext<'_>) -> Result<Value, ContractError> {
    Ok(obj([
        ("invoice", value.invoice.to_value()),
        ("event", value.event.to_value()),
        ("operational_source", value.operational_source.to_value()),
        ("issued_at", value.issued_at.to_value()),
        ("due_at", value.due_at.to_value()),
        ("basis", basis(&value.basis, context)?),
        (
            "exact_gross",
            canonical::hex_bytes(&value.exact_gross.to_bytes()),
        ),
        ("gross", value.gross.to_value()),
        ("gross_rounding", rounding(&value.gross_rounding)),
        ("holdback", value.holdback.to_value()),
        ("holdback_rounding", rounding(&value.holdback_rounding)),
        ("advance_offset", value.advance_offset.to_value()),
        ("principal_paid", value.principal_paid.to_value()),
        ("holdback_released", value.holdback_released.to_value()),
        ("open_principal", value.open_principal.to_value()),
        ("held", value.held.to_value()),
        ("recognized", value.recognized.to_value()),
        ("evidence", value.evidence.to_value()),
    ]))
}
fn receipt(value: &CashReceipt) -> Value {
    obj([
        ("event", value.event.to_value()),
        ("source_id", value.source_id.to_value()),
        ("invoice", value.invoice.to_value()),
        ("operational_source", value.operational_source.to_value()),
        (
            "kind",
            Value::str(match value.kind {
                CashReceiptKind::Advance => "Advance",
                CashReceiptKind::InvoicePayment => "InvoicePayment",
            }),
        ),
        ("paid_at", value.cash.settlement_at.to_value()),
        ("cash", value.cash.amount.to_value()),
        ("principal", value.principal.to_value()),
        ("holdback_release", value.holdback_release.to_value()),
        ("evidence", evidence(&value.evidence)),
    ])
}
fn recognition(value: &RecognitionRecord) -> Value {
    obj([
        ("event", value.event.to_value()),
        ("source_id", value.source_id.to_value()),
        ("invoice", value.invoice.to_value()),
        ("operational_source", value.operational_source.to_value()),
        ("at", value.at.to_value()),
        ("amount", value.amount.to_value()),
        ("evidence", evidence(&value.evidence)),
    ])
}
fn totals(value: &CashTotals) -> Value {
    obj([
        ("invoiced_gross", value.invoiced_gross.to_value()),
        ("actual_cash", value.actual_cash.to_value()),
        ("advances_received", value.advances_received.to_value()),
        ("advances_applied", value.advances_applied.to_value()),
        ("unapplied_advance", value.unapplied_advance.to_value()),
        ("principal_paid", value.principal_paid.to_value()),
        ("holdback_released", value.holdback_released.to_value()),
        ("open_principal", value.open_principal.to_value()),
        ("held", value.held.to_value()),
        ("recognized", value.recognized.to_value()),
    ])
}
fn push(values: &mut Vec<Value>, value: Value, used: &mut usize) -> Result<(), ContractError> {
    charge(
        used,
        canonical::encode(&value)?.len(),
        MAX_CONTRACT_RECORD_BYTES,
    )?;
    values.push(value);
    Ok(())
}

pub(super) fn report(
    value: &CashReport,
    context: &ContractContext<'_>,
) -> Result<Vec<u8>, ContractError> {
    let mut used = value.input_bytes.len();
    let mut invoices = Vec::with_capacity(value.invoices.len());
    for row in &value.invoices {
        push(&mut invoices, invoice(row, context)?, &mut used)?;
    }
    let mut receipts = Vec::with_capacity(value.receipts.len());
    for row in &value.receipts {
        push(&mut receipts, receipt(row), &mut used)?;
    }
    let mut recognitions = Vec::with_capacity(value.recognitions.len());
    for row in &value.recognitions {
        push(&mut recognitions, recognition(row), &mut used)?;
    }
    let bytes = canonical::encode(&obj([
        ("version", 1_u8.to_value()),
        ("method", Value::str("supplied-contract-cash-v1")),
        (
            "label",
            Value::str(
                "supplied financial events; no acceptance, accounting, tax or payment authority",
            ),
        ),
        ("certification", Value::str("NotCertified")),
        ("contract", value.contract.to_value()),
        ("world", value.world.to_value()),
        ("through", value.through.to_value()),
        ("as_of", value.as_of.to_value()),
        ("money", coordinate(&value.coordinate)),
        ("inputs", value.inputs.to_value()),
        ("input_data", canonical::decode(&value.input_bytes)?),
        ("invoices", Value::Array(invoices)),
        ("cash_receipts", Value::Array(receipts)),
        ("recognitions", Value::Array(recognitions)),
        ("totals", totals(&value.totals)),
        ("evidence", value.evidence.to_value()),
    ]))?;
    charge(&mut 0, bytes.len(), MAX_CONTRACT_RECORD_BYTES)?;
    Ok(bytes)
}
