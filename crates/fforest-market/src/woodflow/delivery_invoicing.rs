//! Verified physical delivery exits drive supplied contract invoicing.
//!
//! Each new invoice takes its product, exact quantity, lot, occurrence and date
//! from an immutable custody replay result. The outlet-to-contract association
//! remains an explicit caller declaration: ContractTerms has no buyer field.
//! No acceptance authority, title, tax, recognition or payment is inferred.
//! Duplicate protection covers this batch and its supplied prior contract
//! events, not a persistent or cross-contract billing ledger.

use super::{CustodyAction, CustodyEvent, CustodyExit, CustodyExitKind, CustodyState, HaulError};
use crate::{
    contracts::{
        CashReplayRequest, CashReport, ContractAction, ContractContext, ContractError,
        ContractEvent, ContractEvidence, ContractPrice, ContractTerms, InvoiceBasis,
        MAX_CONTRACT_EVENTS, MAX_CONTRACT_INVOICES, MeasurementSource, SaleForm,
        replay_contract_cash,
    },
    market::products::quantity_record,
};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, EvidenceRef, LotId, NodeRef},
    money::{Money, wide::WorkBudget},
    time::ForestTime,
    units::EvidenceClass,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_ADAPTER_BYTES: usize = 8 * 1024 * 1024;
const MAX_LINK_BYTES: usize = 512 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliveryInvoiceInstruction {
    /// The original custody AcceptedDelivery event, never a source document ID.
    pub delivery_event: Digest32,
    pub invoice: Digest32,
    pub event: Digest32,
    pub issued_at: ForestTime,
    pub available_at: ForestTime,
    pub advance_offset: Money,
    pub evidence: ContractEvidence,
}

pub struct DeliveryInvoicingRequest<'a> {
    pub custody: &'a CustodyState,
    pub terms: &'a ContractTerms,
    /// Supplied contract/outlet association, not counterparty authentication.
    pub outlet: &'a NodeRef,
    pub outlet_evidence: &'a ContractEvidence,
    /// Complete supplied history for this replay. Every prior measured invoice
    /// must name one exact Delivered exit retained in this custody snapshot,
    /// using its event ID as source_id. Detached or aggregated historical
    /// invoices require a different reconciliation path. New invoices append
    /// after this history; equal-time order stays significant.
    pub prior_events: &'a [ContractEvent],
    pub invoices: &'a [DeliveryInvoiceInstruction],
    pub through: ForestTime,
    pub as_of: ForestTime,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliveryInvoiceLink {
    delivery_event: Digest32,
    lot: LotId,
    accepted_at: ForestTime,
    source_available_at: ForestTime,
    invoice: Digest32,
    event: Digest32,
    evidence: EvidenceClass,
    bytes: Vec<u8>,
    id: Digest32,
}
impl DeliveryInvoiceLink {
    pub fn delivery_event(&self) -> Digest32 {
        self.delivery_event
    }
    pub fn lot(&self) -> LotId {
        self.lot
    }
    pub fn accepted_at(&self) -> ForestTime {
        self.accepted_at
    }
    pub fn source_available_at(&self) -> ForestTime {
        self.source_available_at
    }
    pub fn invoice(&self) -> Digest32 {
        self.invoice
    }
    pub fn event(&self) -> Digest32 {
        self.event
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.id
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliveryInvoicingReport {
    custody: Digest32,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    generated: Vec<ContractEvent>,
    links: Vec<DeliveryInvoiceLink>,
    cash: CashReport,
    bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}
impl DeliveryInvoicingReport {
    pub fn custody(&self) -> Digest32 {
        self.custody
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    /// Generated actions are exclusively IssueInvoice. Prior supplied cash and
    /// recognition events remain distinguishable in cash_report().
    pub fn generated_events(&self) -> &[ContractEvent] {
        &self.generated
    }
    pub fn links(&self) -> &[DeliveryInvoiceLink] {
        &self.links
    }
    pub fn cash_report(&self) -> &CashReport {
        &self.cash
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

fn contract_error(error: ContractError) -> HaulError {
    HaulError {
        refusal: error.refusal,
        detail: error.detail,
    }
}
fn limit(detail: &str) -> HaulError {
    HaulError::new(242, "delivery.invoicing.limit", detail)
}
fn proof(value: &ContractEvidence) -> Result<Value, HaulError> {
    canonical::to_bytes(&value.class)?;
    Ok(obj([
        ("source", value.source.digest.to_value()),
        ("class", value.class.to_value()),
    ]))
}
fn encode(value: Value, maximum: usize) -> Result<Vec<u8>, HaulError> {
    let bytes = canonical::encode(&value)?;
    if bytes.len() > maximum {
        return Err(limit("canonical adapter record exceeds its byte bound"));
    }
    Ok(bytes)
}

fn money_shape(value: &Money) -> Result<(), HaulError> {
    if value.unit.code.len() > 1024 {
        return Err(limit("currency identifier exceeds 1024 bytes"));
    }
    Ok(())
}

fn delivered<'a>(
    id: Digest32,
    exits: &BTreeMap<Digest32, &'a CustodyExit>,
    sources: &BTreeMap<Digest32, &'a CustodyEvent>,
    request: &DeliveryInvoicingRequest<'_>,
    product: Digest32,
    issued_at: ForestTime,
    available_at: ForestTime,
) -> Result<(&'a CustodyExit, &'a CustodyEvent), HaulError> {
    let exit = exits.get(&id).copied().ok_or_else(|| HaulError::new(
        210, "delivery.invoicing.exit", "selected occurrence is not a retained custody exit; active, rejected, retired and merely moved lots are not billable delivery sources",
    ))?;
    if exit.kind() != CustodyExitKind::Delivered {
        return Err(HaulError::new(
            210,
            "delivery.invoicing.exit",
            "disposed wood cannot create a delivered-sale invoice",
        ));
    }
    let source = sources.get(&exit.event()).copied().ok_or_else(|| {
        HaulError::new(
            218,
            "delivery.invoicing.source",
            "delivery exit has no matching retained custody occurrence",
        )
    })?;
    let CustodyAction::AcceptedDelivery {
        lot,
        route,
        acceptance,
    } = &source.action
    else {
        return Err(HaulError::new(
            218,
            "delivery.invoicing.source",
            "retained source is not an accepted delivery",
        ));
    };
    if *lot != exit.lot().id()
        || source.at != exit.at()
        || route != exit.route()
        || Some(acceptance) != exit.acceptance()
        || source.world != request.terms.world
        || exit.lot().world() != &request.terms.world
    {
        return Err(HaulError::new(
            218,
            "delivery.invoicing.source",
            "exit and retained occurrence disagree",
        ));
    }
    if &exit.route().to != request.outlet {
        return Err(HaulError::new(
            210,
            "delivery.invoicing.outlet",
            "accepted delivery destination differs from the supplied contract/outlet association",
        ));
    }
    if exit.lot().product() != product {
        return Err(HaulError::new(
            210,
            "delivery.invoicing.product",
            "delivered product differs from the contract's priced product",
        ));
    }
    if exit.at() > issued_at
        || source.available_at > issued_at
        || source.available_at > available_at
    {
        return Err(HaulError::new(
            108,
            "delivery.invoicing.available_at",
            "an invoice cannot precede its delivered source or the source's availability",
        ));
    }
    Ok((exit, source))
}

/// Append new delivery-derived invoices and run the existing exact contract
/// replay. No partial events or financial report are returned on refusal.
/// A nonempty new-invoice roster is required; use reconcile_delivery_contract
/// to bind previously supplied financial events to a current custody snapshot.
pub fn invoice_deliveries(
    request: &DeliveryInvoicingRequest<'_>,
    context: &ContractContext<'_>,
    work_limit: u64,
) -> Result<DeliveryInvoicingReport, HaulError> {
    evaluate_delivery_contract(request, context, work_limit, true)
}

/// Reconcile a complete supplied delivered-sale history without issuing a new
/// invoice. `invoices` must be empty. Every prior invoice must still match an
/// exact accepted delivery retained in the supplied custody snapshot.
///
/// Actual advances may precede every delivery: their receipts and unapplied
/// credit remain explicit in the checked cash report, with no generated cash,
/// invoice or physical effect. This binds supplied history to custody, not
/// full contractual performance, signed authority or bank reconciliation.
pub fn reconcile_delivery_contract(
    request: &DeliveryInvoicingRequest<'_>,
    context: &ContractContext<'_>,
    work_limit: u64,
) -> Result<DeliveryInvoicingReport, HaulError> {
    evaluate_delivery_contract(request, context, work_limit, false)
}

fn evaluate_delivery_contract(
    request: &DeliveryInvoicingRequest<'_>,
    context: &ContractContext<'_>,
    work_limit: u64,
    append_invoices: bool,
) -> Result<DeliveryInvoicingReport, HaulError> {
    WorkBudget::new(work_limit)?;
    let total_events = request
        .prior_events
        .len()
        .checked_add(request.invoices.len())
        .ok_or_else(|| limit("event roster overflow"))?;
    if append_invoices && request.invoices.is_empty() {
        return Err(HaulError::new(
            110,
            "delivery.invoicing.invoices",
            "supply at least one new delivery invoice",
        ));
    }
    if !append_invoices && !request.invoices.is_empty() {
        return Err(HaulError::new(
            110,
            "delivery.reconciliation.invoices",
            "reconciliation cannot issue invoices; use invoice_deliveries for new instructions",
        ));
    }
    if total_events > MAX_CONTRACT_EVENTS || request.invoices.len() > MAX_CONTRACT_INVOICES {
        return Err(limit(
            "prior plus new events exceed the contract replay limits",
        ));
    }
    // New declarations are encoded below. Prior-event shapes and aggregate
    // bytes are admitted by a borrowed replay before any history copies.
    for instruction in request.invoices {
        money_shape(&instruction.advance_offset)?;
    }
    if request.terms.contract.as_str().len() > 1024 {
        return Err(limit("contract identifier exceeds 1024 bytes"));
    }
    let adapter_work = request
        .custody
        .history()
        .len()
        .checked_add(request.custody.exits().len())
        .and_then(|n| n.checked_add(total_events))
        .ok_or_else(|| limit("adapter work count overflow"))? as u64;
    let replay_budget = work_limit
        .checked_sub(adapter_work)
        .filter(|n| *n > 0)
        .ok_or_else(|| limit("adapter validation exhausted the shared work budget"))?;
    if request.terms.form != SaleForm::Delivered {
        return Err(HaulError::new(
            160,
            "delivery.invoicing.form",
            "accepted custody exits require a delivered-sale contract",
        ));
    }
    if request.custody.context().world() != &request.terms.world {
        return Err(HaulError::new(
            114,
            "delivery.invoicing.world",
            "custody and contract worlds differ",
        ));
    }
    if request.custody.at() > request.through || request.custody.as_of() > request.as_of {
        return Err(HaulError::new(
            108,
            "delivery.invoicing.snapshot",
            "custody snapshot extends beyond the requested occurrence or availability boundary",
        ));
    }
    if request.outlet.as_str().len() > 1024 {
        return Err(limit("outlet identifier exceeds 1024 bytes"));
    }
    canonical::to_bytes(request.outlet)?;
    let outlet_proof = proof(request.outlet_evidence)?;
    quantity_record(request.custody.context().coordinate(), context.quantities)
        .map_err(|e| HaulError::new(e.code().0, e.field(), e.detail()))?;
    let ContractPrice::Measured {
        product: priced_product,
        ..
    } = &request.terms.price
    else {
        return Err(HaulError::new(
            160,
            "delivery.invoicing.price",
            "a delivered contract requires a measured product price",
        ));
    };
    let prior = replay_contract_cash(
        &CashReplayRequest {
            terms: request.terms,
            events: request.prior_events,
            through: request.through,
            as_of: request.as_of,
        },
        context,
        replay_budget,
    )
    .map_err(contract_error)?;
    let prior_work = prior.work_used();
    let prior_class = prior.evidence().clone();
    let has_prior_invoices = !prior.invoices().is_empty();
    let replay_budget = replay_budget
        .checked_sub(prior_work)
        .filter(|n| *n > 0)
        .ok_or_else(|| limit("prior history admission exhausted the shared work budget"))?;
    drop(prior);
    let custody = request.custody.digest()?;
    let sources: BTreeMap<_, _> = request
        .custody
        .history()
        .iter()
        .map(|e| (e.id, e))
        .collect();
    let exits: BTreeMap<_, _> = request
        .custody
        .exits()
        .iter()
        .map(|e| (e.event(), e))
        .collect();
    let mut seen_sources = BTreeSet::new();
    let mut billed_lots = BTreeSet::new();
    let mut prior_physical_class = EvidenceClass::Derived;
    for event in request.prior_events {
        // A previous occurrence with this ID is unavailable for any new effect,
        // regardless of how its caller labelled the financial action.
        seen_sources.insert(event.source_id);
        if let ContractAction::IssueInvoice {
            basis:
                InvoiceBasis::Measured {
                    kind,
                    lots,
                    product,
                    at,
                    quantity,
                },
            ..
        } = &event.action
        {
            if *kind != MeasurementSource::AcceptedDelivery {
                return Err(HaulError::new(
                    160,
                    "delivery.invoicing.prior",
                    "prior delivered-sale invoices require accepted-delivery sources",
                ));
            }
            let (exit, _) = delivered(
                event.source_id,
                &exits,
                &sources,
                request,
                *priced_product,
                event.at,
                event.available_at,
            )?;
            if lots.len() != 1
                || lots[0] != exit.lot().id()
                || *product != exit.lot().product()
                || *at != exit.at()
                || quantity != exit.lot().quantity()
            {
                return Err(HaulError::new(
                    218,
                    "delivery.invoicing.prior",
                    "prior invoice must exactly match one retained delivered exit's lot, product, operational date and admitted quantity",
                ));
            }
            billed_lots.insert(exit.lot().id());
            prior_physical_class = evidence::meet(&prior_physical_class, exit.lot().evidence());
        }
    }
    if !append_invoices && has_prior_invoices {
        let ceiling = evidence::meet(&prior_physical_class, &request.outlet_evidence.class);
        if evidence::meet(&prior_class, &ceiling) != prior_class {
            // Appending an invoice carries this ceiling into its generated
            // event. Reconciliation has no new event and must preserve the
            // complete original prefix, so it refuses an overstated history.
            return Err(HaulError::new(
                214,
                "delivery.reconciliation.evidence",
                "prior financial history exceeds its checked physical delivery evidence",
            ));
        }
    }
    let mut generated = Vec::with_capacity(request.invoices.len());
    let mut links = Vec::with_capacity(request.invoices.len());
    let mut link_bytes = 0usize;
    for instruction in request.invoices {
        let (exit, source) = delivered(
            instruction.delivery_event,
            &exits,
            &sources,
            request,
            *priced_product,
            instruction.issued_at,
            instruction.available_at,
        )?;
        if !seen_sources.insert(exit.event()) || !billed_lots.insert(exit.lot().id()) {
            return Err(HaulError::new(
                218,
                "delivery.invoicing.duplicate",
                "this delivery occurrence or lot was already invoiced in the supplied history or batch",
            ));
        }
        // The shared cash replay consumes prior invoice balances as well. Keep
        // their verified physical evidence ceiling even if a supplied prior
        // financial event overstates its documentary class.
        let mut class = evidence::meet(&prior_physical_class, exit.lot().evidence());
        for input in [
            &source.evidence.class,
            &exit.route().evidence.class,
            &exit.acceptance().expect("checked accepted exit").class,
            &request.outlet_evidence.class,
            &instruction.evidence.class,
        ] {
            class = evidence::meet(&class, input);
        }
        let quantity = quantity_record(exit.lot().quantity(), context.quantities)
            .map_err(|e| HaulError::new(e.code().0, e.field(), e.detail()))?;
        let bytes = encode(
            obj([
                ("version", 1u32.to_value()),
                ("custody", custody.to_value()),
                ("contract", request.terms.contract.to_value()),
                ("delivery_event", exit.event().to_value()),
                ("lot", exit.lot().id().to_value()),
                ("product", exit.lot().product().to_value()),
                ("quantity", quantity),
                ("accepted_at", exit.at().to_value()),
                ("source_available_at", source.available_at.to_value()),
                ("outlet", request.outlet.to_value()),
                ("outlet_evidence", outlet_proof.clone()),
                ("invoice", instruction.invoice.to_value()),
                ("event", instruction.event.to_value()),
                ("issued_at", instruction.issued_at.to_value()),
                ("available_at", instruction.available_at.to_value()),
                ("advance_offset", instruction.advance_offset.to_value()),
                ("instruction_evidence", proof(&instruction.evidence)?),
                ("evidence", class.to_value()),
            ]),
            MAX_LINK_BYTES,
        )?;
        link_bytes = link_bytes
            .checked_add(bytes.len())
            .filter(|n| *n <= MAX_ADAPTER_BYTES)
            .ok_or_else(|| limit("delivery link records exceed 8 MiB"))?;
        let id = Digest32::derive("fforest-market/woodflow/delivery-invoice-link-v1", &bytes);
        generated.push(ContractEvent {
            id: instruction.event,
            source_id: exit.event(),
            at: instruction.issued_at,
            available_at: instruction.available_at,
            evidence: ContractEvidence {
                source: EvidenceRef { digest: id },
                class: class.clone(),
            },
            action: ContractAction::IssueInvoice {
                invoice: instruction.invoice,
                basis: InvoiceBasis::Measured {
                    kind: MeasurementSource::AcceptedDelivery,
                    product: exit.lot().product(),
                    at: exit.at(),
                    quantity: exit.lot().quantity().clone(),
                    lots: vec![exit.lot().id()],
                },
                advance_offset: instruction.advance_offset.clone(),
            },
        });
        links.push(DeliveryInvoiceLink {
            delivery_event: exit.event(),
            lot: exit.lot().id(),
            accepted_at: exit.at(),
            source_available_at: source.available_at,
            invoice: instruction.invoice,
            event: instruction.event,
            evidence: class,
            bytes,
            id,
        });
    }
    let mut events = Vec::with_capacity(total_events);
    events.extend_from_slice(request.prior_events);
    events.extend_from_slice(&generated);
    let cash = replay_contract_cash(
        &CashReplayRequest {
            terms: request.terms,
            events: &events,
            through: request.through,
            as_of: request.as_of,
        },
        context,
        replay_budget,
    )
    .map_err(contract_error)?;
    let input_bytes = encode(
        obj([
            ("version", 1u32.to_value()),
            ("method", Value::str("delivered-custody-invoicing-v1")),
            ("custody", custody.to_value()),
            ("outlet", request.outlet.to_value()),
            ("outlet_evidence", outlet_proof),
            ("contract_replay_inputs", cash.inputs().to_value()),
            (
                "prior_event_count",
                (request.prior_events.len() as u32).to_value(),
            ),
            (
                "links",
                Value::Array(
                    links
                        .iter()
                        .map(|l| canonical::decode(&l.bytes))
                        .collect::<Result<_, _>>()?,
                ),
            ),
        ]),
        MAX_ADAPTER_BYTES,
    )?;
    let inputs = Digest32::derive(
        "fforest-market/woodflow/delivery-invoicing-inputs-v1",
        &input_bytes,
    );
    let bytes = encode(
        obj([
            ("version", 1u32.to_value()),
            ("inputs", inputs.to_value()),
            ("custody", custody.to_value()),
            (
                "invoice_links",
                links.iter().map(|l| l.id).collect::<Vec<_>>().to_value(),
            ),
            ("contract_cash_result", cash.digest().to_value()),
        ]),
        MAX_ADAPTER_BYTES,
    )?;
    let digest = Digest32::derive(
        "fforest-market/woodflow/delivery-invoicing-result-v1",
        &bytes,
    );
    let work_used = adapter_work + prior_work + cash.work_used();
    Ok(DeliveryInvoicingReport {
        custody,
        inputs,
        input_bytes,
        generated,
        links,
        cash,
        bytes,
        digest,
        work_used,
    })
}
