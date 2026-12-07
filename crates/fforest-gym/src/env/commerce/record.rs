//! Diagnostic identities for the checked in-memory commercial account.
//! Version and kind separate these payloads within the registered gym domain.
use super::*;
use fforest_core::canonical::{Value, obj};
use fforest_market::contracts::CashReceiptKind;

fn encode(value: Value) -> Result<Vec<u8>, CommerceError> {
    let bytes = canonical::encode(&value).map_err(|_| {
        invalid(
            218,
            "commerce.encoding",
            "invalid canonical commercial record",
        )
    })?;
    if bytes.len() > MAX_COMMERCIAL_BYTES {
        return Err(invalid(
            624,
            "commerce.encoding",
            "commercial record exceeds byte ceiling",
        ));
    }
    Ok(bytes)
}
fn digest(value: Value) -> Result<Digest32, CommerceError> {
    Ok(Digest32::derive("FMT-GYMTRACE-1", &encode(value)?))
}
fn evidence(value: &ValueSource) -> Value {
    obj([
        ("reference", value.reference.to_value()),
        ("class", value.class.to_value()),
    ])
}
fn exact(value: &ExactValue) -> Value {
    let definition = value.unit_definition();
    obj([
        ("quantity", value.value().to_value()),
        ("bases", value.bases().to_value()),
        (
            "definition",
            obj([
                ("id", definition.id.to_value()),
                ("dimension", definition.dimension.to_value()),
                ("si", definition.si.to_value()),
                ("bases", definition.bases.to_value()),
            ]),
        ),
    ])
}
fn action_cost(value: &CommercialActionCost) -> Value {
    obj([
        ("action", super::super::record::action(&value.action)),
        ("window", value.window.to_value()),
        ("amount", value.amount.to_value()),
        ("source", evidence(&value.source)),
        ("available_at", value.available_at.to_value()),
    ])
}
fn carry_cost(value: &CommercialCarryCost) -> Value {
    obj([
        ("from", value.from.to_value()),
        ("to", value.to.to_value()),
        ("amount", value.amount.to_value()),
        ("source", evidence(&value.source)),
        ("available_at", value.available_at.to_value()),
    ])
}
fn carry(value: &CommercialCarry) -> Value {
    match value {
        CommercialCarry::Excluded {
            source,
            available_at,
        } => obj([
            ("kind", Value::str("Excluded")),
            ("source", evidence(source)),
            ("available_at", available_at.to_value()),
        ]),
        CommercialCarry::Included(rows) => obj([
            ("kind", Value::str("Included")),
            ("rows", Value::Array(rows.iter().map(carry_cost).collect())),
        ]),
    }
}
fn capacity(value: &CapacityWindow) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("node", value.node.to_value()),
        ("product", value.product.to_value()),
        ("window", value.window.to_value()),
        ("capacity", exact(&value.capacity)),
        ("source", evidence(&value.source)),
        ("available_at", value.available_at.to_value()),
    ])
}
fn opening_reservation(value: &OpeningReservation) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("capacity", value.capacity.to_value()),
        ("volume", exact(&value.volume)),
        ("source", evidence(&value.source)),
        ("available_at", value.available_at.to_value()),
    ])
}
fn reservation(value: &CapacityReservation) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("capacity", value.capacity.to_value()),
        ("node", value.node.to_value()),
        ("product", value.product.to_value()),
        ("window", value.window.to_value()),
        ("volume", exact(&value.volume)),
        ("created_at", value.created_at.to_value()),
        ("source", evidence(&value.source)),
        ("available_at", value.available_at.to_value()),
    ])
}
fn credit(value: &CommercialCredit) -> Value {
    let r = &value.receipt;
    obj([
        ("contract", value.contract.to_value()),
        ("report", value.report.to_value()),
        ("report_as_of", value.report_as_of.to_value()),
        (
            "receipt",
            obj([
                ("event", r.event().to_value()),
                ("source_id", r.source_id().to_value()),
                ("invoice", r.invoice().to_value()),
                ("operational_source", r.operational_source().to_value()),
                (
                    "kind",
                    Value::str(match r.kind() {
                        CashReceiptKind::Advance => "Advance",
                        CashReceiptKind::InvoicePayment => "InvoicePayment",
                    }),
                ),
                ("cash", r.cash().to_value()),
                ("principal", r.principal().to_value()),
                ("holdback_release", r.holdback_release().to_value()),
                (
                    "evidence",
                    obj([
                        ("source", r.evidence().source.to_value()),
                        ("class", r.evidence().class.to_value()),
                    ]),
                ),
            ]),
        ),
    ])
}
fn charge(value: &CommercialActionCharge) -> Value {
    obj([
        ("tier", super::super::record::tier(value.tier)),
        ("ordinal", value.ordinal.to_value()),
        ("at", value.at.to_value()),
        ("amount", value.amount.to_value()),
        ("source", evidence(&value.source)),
        ("available_at", value.available_at.to_value()),
    ])
}
fn paid_carry(value: &CommercialCarryCharge) -> Value {
    match value {
        CommercialCarryCharge::Excluded {
            source,
            available_at,
        } => obj([
            ("kind", Value::str("Excluded")),
            ("source", evidence(source)),
            ("available_at", available_at.to_value()),
        ]),
        CommercialCarryCharge::Paid {
            from,
            to,
            amount,
            source,
            available_at,
        } => obj([
            ("kind", Value::str("Paid")),
            ("from", from.to_value()),
            ("to", to.to_value()),
            ("amount", amount.to_value()),
            ("source", evidence(source)),
            ("available_at", available_at.to_value()),
        ]),
    }
}
pub(super) fn spec(
    value: &CommercialBookSpec,
    opening: ForestTime,
    world: &WorldKind,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
) -> Result<Digest32, CommerceError> {
    digest(obj([
        ("version", 1_u16.to_value()),
        ("kind", Value::str("CommercialOpeningBook")),
        ("opening", opening.to_value()),
        ("world", world.to_value()),
        ("source", evidence(&value.source)),
        ("available_at", value.available_at.to_value()),
        ("opening_cash", value.opening_cash.to_value()),
        (
            "money_definition",
            bases
                .get(value.opening_cash.basis)
                .map_err(money_error)?
                .to_value(),
        ),
        (
            "currency_scale",
            scales
                .scale(&value.opening_cash.unit)
                .map_err(money_error)?
                .to_value(),
        ),
        (
            "action_costs",
            Value::Array(value.action_costs.iter().map(action_cost).collect()),
        ),
        ("carry", carry(&value.carry)),
        (
            "capacities",
            Value::Array(value.capacities.iter().map(capacity).collect()),
        ),
        (
            "opening_reservations",
            Value::Array(
                value
                    .opening_reservations
                    .iter()
                    .map(opening_reservation)
                    .collect(),
            ),
        ),
    ]))
}
pub(super) fn state(value: &CommerceState) -> Result<Digest32, CommerceError> {
    let mut fields = vec![
        ("version", 1_u16.to_value()),
        ("kind", Value::str("CommercialAccountState")),
        ("binding", value.frozen.digest.to_value()),
        ("at", value.at.to_value()),
        ("cash", value.balance.to_value()),
        (
            "reservations",
            Value::Array(value.reservations.iter().map(reservation).collect()),
        ),
        (
            "credits",
            Value::Array(value.credits.values().map(credit).collect()),
        ),
        (
            "report_times",
            Value::Array(
                value
                    .report_times
                    .iter()
                    .map(|(contract, (through, as_of))| {
                        obj([
                            ("contract", contract.to_value()),
                            ("through", through.to_value()),
                            ("as_of", as_of.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
    ];
    // Accounts without actual funding keep their existing record bytes.
    // Each retained opaque digest commits the complete immutable replay whose
    // actual inputs remain available for checked runtime and scoring joins.
    if !value.funding_reports.is_empty() {
        fields.push((
            "funded_reports",
            Value::Array(
                value
                    .funding_reports
                    .iter()
                    .map(|(contract, report)| {
                        obj([
                            ("contract", contract.to_value()),
                            ("report", report.digest().to_value()),
                            ("inputs", report.inputs().to_value()),
                            ("through", report.through().to_value()),
                            ("as_of", report.as_of().to_value()),
                        ])
                    })
                    .collect(),
            ),
        ));
    }
    digest(obj(fields))
}
pub(super) fn reservation_id(
    decision: Digest32,
    at: ForestTime,
    action: &ProposedAction,
    capacity: Digest32,
) -> Result<Digest32, CommerceError> {
    digest(obj([
        ("version", 1_u16.to_value()),
        ("kind", Value::str("CommercialCapacityReservation")),
        ("decision", decision.to_value()),
        ("at", at.to_value()),
        ("tier", super::super::record::tier(action.tier)),
        ("ordinal", action.ordinal.to_value()),
        ("action", super::super::record::action(&action.action)),
        ("capacity", capacity.to_value()),
    ]))
}
pub(super) fn step(value: &CommercialStepReceipt) -> Result<Vec<u8>, CommerceError> {
    encode(obj([
        ("version", 1_u16.to_value()),
        ("kind", Value::str("CommercialAnnualStep")),
        ("opening_book", value.opening_book.to_value()),
        ("closing_book", value.closing_book.to_value()),
        ("opening_balance", value.opening_balance.to_value()),
        ("closing_balance", value.closing_balance.to_value()),
        (
            "charges",
            Value::Array(value.charges.iter().map(charge).collect()),
        ),
        ("carry", paid_carry(&value.carry)),
        (
            "credits",
            Value::Array(value.credits.iter().map(credit).collect()),
        ),
        (
            "reservations",
            Value::Array(value.reservations.iter().map(reservation).collect()),
        ),
    ]))
}
