//! Supplied contract prices, invoices and actual-cash replay (part of BD-191).
//!
//! This pure kernel computes billable amounts and conserves shared advance,
//! principal and holdback balances. A supplied scale/acceptance/closing source
//! can create an invoice, never a cash receipt. Recognition is a separate
//! supplied instruction. There is no legal acceptance, title, tax, bank action
//! or complete SaleContract state machine here.

mod extension;
mod record;

use crate::market::products::{ProductError, ProductRegistry, quantity_record, same_coordinate};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical},
    ids::{ContractId, Digest32, EvidenceRef, LotId, RoundingSiteId, WorldKind},
    money::{
        DatedCash, FaUnitRef, FaUnitScales, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        MoneyError, MoneyRoundingRecord, PriceLevel, Rounding, RoundingRule, TaxBasis,
        wide::{WideError, WideFrac, WideInt, WorkBudget},
    },
    refusal::{self, Refusal, RefusalCode},
    time::ForestTime,
    units::{EvidenceClass, MeasuredQty, QuantityKind, Ratio, UnitRegistry},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

pub const MAX_CONTRACT_EVENTS: usize = 4096;
pub const MAX_CONTRACT_INVOICES: usize = 1024;
pub const MAX_INVOICE_LOTS: usize = 256;
pub const MAX_CONTRACT_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_CONTRACT_RECORD_BYTES: usize = 32 * 1024 * 1024;
const MAX_FIELD: usize = 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractEvidence {
    pub source: EvidenceRef,
    pub class: EvidenceClass,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SaleForm {
    LumpSumStanding,
    PayAsCut,
    Delivered,
}

/// A fixed supplied monetary amount, or a monetary rate per an explicit,
/// positive admitted quantity. No observation is converted into an offer.
#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum ContractPrice {
    LumpSum {
        amount: Money,
    },
    Measured {
        product: Digest32,
        amount: Money,
        per: MeasuredQty,
    },
}

/// UTC calendar days, not business days. A due date is an obligation date;
/// it never supplies a settlement date. Offsets are explicitly requested on
/// invoices and can consume only actual advances in this replay.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PaymentTerms {
    pub net_days: u16,
    pub holdback: Ratio,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractTerms {
    pub contract: ContractId,
    pub world: WorldKind,
    pub form: SaleForm,
    pub price: ContractPrice,
    pub payment: PaymentTerms,
    /// The supplied operational validity window is half-open. Invoices may
    /// be issued later for an in-window source; actual cash may settle later.
    pub valid_from: ForestTime,
    pub valid_until: ForestTime,
    pub available_at: ForestTime,
    pub evidence: ContractEvidence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MeasurementSource {
    Scale,
    AcceptedDelivery,
}

/// Supplied billable facts, not authentication of a ticket, physical delivery
/// or institutional acceptance. One operational occurrence is invoiced once.
#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum InvoiceBasis {
    Closing {
        at: ForestTime,
    },
    Measured {
        kind: MeasurementSource,
        product: Digest32,
        at: ForestTime,
        quantity: MeasuredQty,
        lots: Vec<LotId>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum ContractAction {
    /// Actual supplied cash received; it becomes unapplied advance credit.
    Advance { cash: Money },
    IssueInvoice {
        invoice: Digest32,
        basis: InvoiceBasis,
        advance_offset: Money,
    },
    /// Explicit recognition instruction against an already issued invoice.
    /// This records the supplied accounting choice, without classifying it.
    Recognize { invoice: Digest32, amount: Money },
    /// Both components are actual supplied cash, paid at this event's `at`.
    /// A holdback release cannot silently become ordinary principal payment.
    Payment {
        invoice: Digest32,
        principal: Money,
        holdback_release: Money,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractEvent {
    pub id: Digest32,
    /// Unique source occurrence, not a source document. Several occurrences
    /// may cite the same documentary EvidenceRef, but cannot reuse this ID.
    pub source_id: Digest32,
    pub at: ForestTime,
    pub available_at: ForestTime,
    pub evidence: ContractEvidence,
    pub action: ContractAction,
}

pub struct CashReplayRequest<'a> {
    pub terms: &'a ContractTerms,
    /// Chronological supplied sequence. Equal-time order is significant, e.g.
    /// advance, invoice, then payment. No ordering is inferred from IDs.
    pub events: &'a [ContractEvent],
    pub through: ForestTime,
    pub as_of: ForestTime,
}

pub struct ContractContext<'a> {
    /// Required for measured pricing. Fixed lump sums need no fabricated product.
    pub products: Option<&'a ProductRegistry>,
    pub quantities: &'a UnitRegistry,
    pub money_bases: &'a MoneyBasisBook,
    pub currency_units: &'a FaUnitScales,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractError {
    pub refusal: Refusal,
    pub detail: String,
}
impl ContractError {
    fn new(code: u16, field: &str, detail: impl Into<String>) -> Self {
        Self {
            refusal: Refusal::at(refusal::code(code), field).expect("completed core refusal"),
            detail: detail.into(),
        }
    }
    pub fn code(&self) -> RefusalCode {
        self.refusal.code()
    }
}
impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code(), self.detail)
    }
}
impl std::error::Error for ContractError {}
impl From<MoneyError> for ContractError {
    fn from(e: MoneyError) -> Self {
        Self {
            refusal: e.refusal,
            detail: e.detail,
        }
    }
}
impl From<WideError> for ContractError {
    fn from(e: WideError) -> Self {
        Self::new(e.code().0, "contracts.arithmetic", e.to_string())
    }
}
impl From<canonical::Error> for ContractError {
    fn from(e: canonical::Error) -> Self {
        Self::new(218, "contracts.record", e.to_string())
    }
}
impl From<ProductError> for ContractError {
    fn from(e: ProductError) -> Self {
        Self::new(e.code().0, e.field(), e.detail())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct MoneyCoordinate {
    unit: FaUnitRef,
    basis: MoneyBasisId,
    definition: MoneyBasis,
    scale: u8,
}
impl MoneyCoordinate {
    fn new(amount: &Money, context: &ContractContext<'_>) -> Result<Self, ContractError> {
        bounded(&amount.unit.code, "contracts.currency")?;
        amount.cmp_value(amount, context.money_bases, context.currency_units)?;
        let definition = context.money_bases.get(amount.basis)?;
        match &definition.level {
            PriceLevel::Real { deflator, .. } => bounded(deflator.as_str(), "contracts.deflator")?,
            PriceLevel::Nominal => (),
        }
        if let TaxBasis::AfterTax { entity, regime } = &definition.tax {
            bounded(entity, "contracts.tax_entity")?;
            bounded(&regime.0, "contracts.tax_regime")?;
        }
        Ok(Self {
            unit: amount.unit.clone(),
            basis: amount.basis,
            definition: definition.clone(),
            scale: amount.scale(context.currency_units)?,
        })
    }
    fn check(&self, amount: &Money, context: &ContractContext<'_>) -> Result<(), ContractError> {
        let next = Self::new(amount, context)?;
        if next.unit.code != self.unit.code {
            return Err(ContractError::new(
                116,
                "contracts.currency",
                "cash, offsets and prices require one explicit currency",
            ));
        }
        if &next != self {
            return Err(ContractError::new(
                115,
                "contracts.money",
                "complete accounting-unit version, scale and economic basis must agree",
            ));
        }
        if amount.mantissa < 0 {
            return Err(ContractError::new(
                110,
                "contracts.amount",
                "supply nonnegative amounts; refunds, writeoffs and credit notes need separate supported events",
            ));
        }
        Ok(())
    }
    fn amount(
        &self,
        mantissa: i128,
        context: &ContractContext<'_>,
    ) -> Result<Money, ContractError> {
        Ok(Money::from_minor_units(
            mantissa,
            self.unit.clone(),
            self.basis,
            context.money_bases,
            context.currency_units,
        )?)
    }
    fn round(
        &self,
        value: &WideFrac,
        site: &str,
        context: &ContractContext<'_>,
        work: &mut WorkBudget,
    ) -> Result<(Money, MoneyRoundingRecord), ContractError> {
        let policy = Rounding {
            rule: RoundingRule::HalfEven,
            scale: self.scale,
            site: RoundingSiteId::new(site).expect("fixed rounding site"),
        };
        Ok(Money::from_fraction(
            value,
            self.unit.clone(),
            self.basis,
            Some(&policy),
            context.money_bases,
            context.currency_units,
            work,
        )?)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InvoiceRecord {
    invoice: Digest32,
    event: Digest32,
    operational_source: Digest32,
    issued_at: ForestTime,
    due_at: ForestTime,
    basis: InvoiceBasis,
    exact_gross: WideFrac,
    gross: Money,
    gross_rounding: MoneyRoundingRecord,
    holdback: Money,
    holdback_rounding: MoneyRoundingRecord,
    advance_offset: Money,
    principal_paid: Money,
    holdback_released: Money,
    open_principal: Money,
    held: Money,
    recognized: Money,
    evidence: EvidenceClass,
}
impl InvoiceRecord {
    pub fn invoice(&self) -> Digest32 {
        self.invoice
    }
    pub fn event(&self) -> Digest32 {
        self.event
    }
    pub fn operational_source(&self) -> Digest32 {
        self.operational_source
    }
    pub fn issued_at(&self) -> ForestTime {
        self.issued_at
    }
    pub fn due_at(&self) -> ForestTime {
        self.due_at
    }
    pub fn basis(&self) -> &InvoiceBasis {
        &self.basis
    }
    pub fn exact_gross(&self) -> &WideFrac {
        &self.exact_gross
    }
    pub fn gross(&self) -> &Money {
        &self.gross
    }
    pub fn gross_rounding(&self) -> &MoneyRoundingRecord {
        &self.gross_rounding
    }
    pub fn holdback(&self) -> &Money {
        &self.holdback
    }
    pub fn holdback_rounding(&self) -> &MoneyRoundingRecord {
        &self.holdback_rounding
    }
    pub fn advance_offset(&self) -> &Money {
        &self.advance_offset
    }
    pub fn principal_paid(&self) -> &Money {
        &self.principal_paid
    }
    pub fn holdback_released(&self) -> &Money {
        &self.holdback_released
    }
    pub fn open_principal(&self) -> &Money {
        &self.open_principal
    }
    pub fn held(&self) -> &Money {
        &self.held
    }
    pub fn recognized(&self) -> &Money {
        &self.recognized
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CashReceiptKind {
    Advance,
    InvoicePayment,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CashReceipt {
    event: Digest32,
    source_id: Digest32,
    invoice: Option<Digest32>,
    operational_source: Option<Digest32>,
    kind: CashReceiptKind,
    cash: DatedCash,
    principal: Money,
    holdback_release: Money,
    evidence: ContractEvidence,
}
impl CashReceipt {
    pub fn event(&self) -> Digest32 {
        self.event
    }
    pub fn source_id(&self) -> Digest32 {
        self.source_id
    }
    pub fn invoice(&self) -> Option<Digest32> {
        self.invoice
    }
    pub fn operational_source(&self) -> Option<Digest32> {
        self.operational_source
    }
    pub fn kind(&self) -> CashReceiptKind {
        self.kind
    }
    pub fn cash(&self) -> &DatedCash {
        &self.cash
    }
    pub fn principal(&self) -> &Money {
        &self.principal
    }
    pub fn holdback_release(&self) -> &Money {
        &self.holdback_release
    }
    pub fn evidence(&self) -> &ContractEvidence {
        &self.evidence
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecognitionRecord {
    event: Digest32,
    source_id: Digest32,
    invoice: Digest32,
    operational_source: Digest32,
    at: ForestTime,
    amount: Money,
    evidence: ContractEvidence,
}
impl RecognitionRecord {
    pub fn event(&self) -> Digest32 {
        self.event
    }
    pub fn source_id(&self) -> Digest32 {
        self.source_id
    }
    pub fn invoice(&self) -> Digest32 {
        self.invoice
    }
    pub fn operational_source(&self) -> Digest32 {
        self.operational_source
    }
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn amount(&self) -> &Money {
        &self.amount
    }
    pub fn evidence(&self) -> &ContractEvidence {
        &self.evidence
    }
}

/// Gross + unapplied advance = actual cash + open principal + held.
/// Recognition is separately supplied and is not part of this cash identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CashTotals {
    pub invoiced_gross: Money,
    pub actual_cash: Money,
    pub advances_received: Money,
    pub advances_applied: Money,
    pub unapplied_advance: Money,
    pub principal_paid: Money,
    pub holdback_released: Money,
    pub open_principal: Money,
    pub held: Money,
    pub recognized: Money,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CashReport {
    contract: ContractId,
    world: WorldKind,
    through: ForestTime,
    as_of: ForestTime,
    coordinate: MoneyCoordinate,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    invoices: Vec<InvoiceRecord>,
    receipts: Vec<CashReceipt>,
    recognitions: Vec<RecognitionRecord>,
    cashflows: Vec<DatedCash>,
    totals: CashTotals,
    evidence: EvidenceClass,
    bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}
impl CashReport {
    pub fn contract(&self) -> &ContractId {
        &self.contract
    }
    pub fn world(&self) -> &WorldKind {
        &self.world
    }
    pub fn through(&self) -> ForestTime {
        self.through
    }
    pub fn as_of(&self) -> ForestTime {
        self.as_of
    }
    pub fn unit(&self) -> &FaUnitRef {
        &self.coordinate.unit
    }
    pub fn money_basis(&self) -> MoneyBasisId {
        self.coordinate.basis
    }
    pub fn money_definition(&self) -> &MoneyBasis {
        &self.coordinate.definition
    }
    pub fn currency_scale(&self) -> u8 {
        self.coordinate.scale
    }
    /// Recheck the frozen economic definitions before handing the cash legs
    /// to a valuation/posting consumer with a separately supplied catalogue.
    pub fn check_money_context(
        &self,
        bases: &MoneyBasisBook,
        units: &FaUnitScales,
    ) -> Result<(), ContractError> {
        if units.scale(&self.coordinate.unit)? != self.coordinate.scale
            || bases.get(self.coordinate.basis)? != &self.coordinate.definition
        {
            return Err(ContractError::new(
                115,
                "contracts.money",
                "cash report's admitted money definition changed",
            ));
        }
        Ok(())
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn invoices(&self) -> &[InvoiceRecord] {
        &self.invoices
    }
    pub fn receipts(&self) -> &[CashReceipt] {
        &self.receipts
    }
    pub fn recognitions(&self) -> &[RecognitionRecord] {
        &self.recognitions
    }
    /// Only explicit Advance/Payment inputs produce these actual-date legs.
    pub fn cashflows(&self) -> &[DatedCash] {
        &self.cashflows
    }
    pub fn totals(&self) -> &CashTotals {
        &self.totals
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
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

/// Replay one explicitly supplied contract from zero. All effects are local;
/// any validation, arithmetic or balance failure returns no partial report.
/// This is not a persistent event ledger or authenticated bank reconciliation.
pub fn replay_contract_cash(
    request: &CashReplayRequest<'_>,
    context: &ContractContext<'_>,
    work_limit: u64,
) -> Result<CashReport, ContractError> {
    WorkBudget::new(work_limit)?;
    if request.events.len() > MAX_CONTRACT_EVENTS || request.events.len() as u64 > work_limit {
        return Err(ContractError::new(
            242,
            "contracts.events",
            "event roster or operation budget exceeded",
        ));
    }
    let mut work = WorkBudget::new(work_limit - request.events.len() as u64)?;
    let terms = request.terms;
    bounded(terms.contract.as_str(), "contracts.id")?;
    canonical::to_bytes(&terms.contract)?;
    check_world(&terms.world)?;
    if terms.valid_from >= terms.valid_until {
        return Err(ContractError::new(
            110,
            "contracts.period",
            "supply an increasing half-open operational window",
        ));
    }
    if terms.available_at > request.as_of {
        return Err(ContractError::new(
            108,
            "contracts.available_at",
            "contract inputs were unavailable as of this replay",
        ));
    }
    if terms.payment.holdback < Ratio::ZERO || terms.payment.holdback > Ratio::ONE {
        return Err(ContractError::new(
            110,
            "contracts.holdback",
            "holdback share must lie in [0,1]",
        ));
    }
    if let Some(products) = context.products {
        products.check_context(context.quantities)?;
    }
    let mut class = evidence::meet(&EvidenceClass::Derived, &terms.evidence.class);
    let price = match &terms.price {
        ContractPrice::LumpSum { amount } if terms.form == SaleForm::LumpSumStanding => amount,
        ContractPrice::Measured {
            product,
            amount,
            per,
        } if terms.form != SaleForm::LumpSumStanding => {
            commodity(per, context)?;
            if per.fraction().is_zero() {
                return Err(ContractError::new(
                    110,
                    "contracts.price.per",
                    "price denomination must be positive",
                ));
            }
            let product = context
                .products
                .ok_or_else(|| {
                    ContractError::new(
                        107,
                        "contracts.product",
                        "measured pricing requires an explicit product registry",
                    )
                })?
                .spec_current(*product)?;
            same_coordinate(product.coordinate(), per, context.quantities)?;
            class = evidence::meet(
                &class,
                &context
                    .products
                    .expect("checked registry")
                    .effective_evidence(product.id())?,
            );
            amount
        }
        _ => {
            return Err(ContractError::new(
                160,
                "contracts.price.form",
                "lump-sum closing amounts and measured per-load prices require their corresponding sale form",
            ));
        }
    };
    let coordinate = MoneyCoordinate::new(price, context)?;
    coordinate.check(price, context)?;
    let mut ids = BTreeSet::new();
    let mut sources = BTreeSet::new();
    let mut previous = None;
    let mut invoice_count = 0usize;
    // Whole-roster admission precedes replay, including unused/zero amounts.
    for event in request.events {
        if !ids.insert(event.id) || !sources.insert(event.source_id) {
            return Err(ContractError::new(
                218,
                "contracts.occurrence",
                "duplicate event or source occurrence would apply financial effects twice",
            ));
        }
        if previous.is_some_and(|at| event.at < at) {
            return Err(ContractError::new(
                110,
                "contracts.order",
                "supply chronological events; equal-time order is preserved",
            ));
        }
        previous = Some(event.at);
        if event.at > request.through
            || event.at > event.available_at
            || event.available_at > request.as_of
        {
            return Err(ContractError::new(
                108,
                "contracts.event.time",
                "event must occur by through and be available no earlier than occurrence and no later than as-of",
            ));
        }
        class = evidence::meet(&class, &event.evidence.class);
        match &event.action {
            ContractAction::Advance { cash } => {
                coordinate.check(cash, context)?;
            }
            ContractAction::IssueInvoice {
                basis,
                advance_offset,
                ..
            } => {
                invoice_count += 1;
                if invoice_count > MAX_CONTRACT_INVOICES {
                    return Err(ContractError::new(
                        242,
                        "contracts.invoices",
                        "invoice count exceeds 1024",
                    ));
                }
                coordinate.check(advance_offset, context)?;
                check_invoice_basis(basis, terms, event.at, context)?;
            }
            ContractAction::Recognize { amount, .. } => {
                coordinate.check(amount, context)?;
            }
            ContractAction::Payment {
                principal,
                holdback_release,
                ..
            } => {
                coordinate.check(principal, context)?;
                coordinate.check(holdback_release, context)?;
            }
        }
    }
    let input_bytes = record::inputs(request, context, &coordinate)?;
    let inputs = Digest32::derive("fforest-market/contracts/cash-inputs-v1", &input_bytes);
    let zero = coordinate.amount(0, context)?;
    let mut totals = CashTotals {
        invoiced_gross: zero.clone(),
        actual_cash: zero.clone(),
        advances_received: zero.clone(),
        advances_applied: zero.clone(),
        unapplied_advance: zero.clone(),
        principal_paid: zero.clone(),
        holdback_released: zero.clone(),
        open_principal: zero.clone(),
        held: zero.clone(),
        recognized: zero.clone(),
    };
    let mut invoices = BTreeMap::<Digest32, InvoiceRecord>::new();
    let mut receipts = Vec::new();
    let mut recognitions = Vec::new();
    for event in request.events {
        match &event.action {
            ContractAction::Advance { cash } => {
                if event.at < terms.valid_from {
                    return Err(ContractError::new(
                        210,
                        "contracts.advance.at",
                        "advance precedes the supplied contract validity start",
                    ));
                }
                totals.actual_cash = add(&totals.actual_cash, cash, context)?;
                totals.advances_received = add(&totals.advances_received, cash, context)?;
                totals.unapplied_advance = add(&totals.unapplied_advance, cash, context)?;
                receipts.push(CashReceipt {
                    event: event.id,
                    source_id: event.source_id,
                    invoice: None,
                    operational_source: None,
                    kind: CashReceiptKind::Advance,
                    cash: DatedCash {
                        amount: cash.clone(),
                        settlement_at: event.at,
                    },
                    principal: zero.clone(),
                    holdback_release: zero.clone(),
                    evidence: event.evidence.clone(),
                });
            }
            ContractAction::IssueInvoice {
                invoice,
                basis,
                advance_offset,
            } => {
                if invoices.contains_key(invoice)
                    || (terms.form == SaleForm::LumpSumStanding && !invoices.is_empty())
                {
                    return Err(ContractError::new(
                        218,
                        "contracts.invoice",
                        "invoice ID already exists or the lump sum has already been invoiced",
                    ));
                }
                let exact_gross = gross(basis, &terms.price, coordinate.scale, &mut work)?;
                let (gross, gross_rounding) = coordinate.round(
                    &exact_gross,
                    "contracts.invoice.gross",
                    context,
                    &mut work,
                )?;
                let holdback_value = fraction(&gross, coordinate.scale, &mut work)?
                    .mul(&WideFrac::from_ratio(terms.payment.holdback), &mut work)?;
                let (holdback, holdback_rounding) = coordinate.round(
                    &holdback_value,
                    "contracts.invoice.holdback",
                    context,
                    &mut work,
                )?;
                let principal = sub(&gross, &holdback, context)?;
                if advance_offset.mantissa > principal.mantissa
                    || advance_offset.mantissa > totals.unapplied_advance.mantissa
                {
                    return Err(ContractError::new(
                        110,
                        "contracts.advance_offset",
                        "offset exceeds available advance credit or current principal; held funds cannot be offset",
                    ));
                }
                let open_principal = sub(&principal, advance_offset, context)?;
                totals.unapplied_advance = sub(&totals.unapplied_advance, advance_offset, context)?;
                totals.advances_applied = add(&totals.advances_applied, advance_offset, context)?;
                totals.invoiced_gross = add(&totals.invoiced_gross, &gross, context)?;
                totals.open_principal = add(&totals.open_principal, &open_principal, context)?;
                totals.held = add(&totals.held, &holdback, context)?;
                let due_at = event
                    .at
                    .checked_add_days(i64::from(terms.payment.net_days))
                    .ok_or_else(|| {
                        ContractError::new(
                            110,
                            "contracts.due_at",
                            "net-day date exceeds ForestTime",
                        )
                    })?;
                invoices.insert(
                    *invoice,
                    InvoiceRecord {
                        invoice: *invoice,
                        event: event.id,
                        operational_source: event.source_id,
                        issued_at: event.at,
                        due_at,
                        basis: basis.clone(),
                        exact_gross,
                        gross,
                        gross_rounding,
                        held: holdback.clone(),
                        holdback,
                        holdback_rounding,
                        advance_offset: advance_offset.clone(),
                        principal_paid: zero.clone(),
                        holdback_released: zero.clone(),
                        open_principal,
                        recognized: zero.clone(),
                        evidence: class.clone(),
                    },
                );
            }
            ContractAction::Recognize { invoice, amount } => {
                let current = invoices.get_mut(invoice).ok_or_else(|| {
                    ContractError::new(
                        218,
                        "contracts.recognition.invoice",
                        "recognition requires an already issued invoice",
                    )
                })?;
                let recognized = add(&current.recognized, amount, context)?;
                if recognized.mantissa > current.gross.mantissa {
                    return Err(ContractError::new(
                        110,
                        "contracts.recognition.amount",
                        "recognition exceeds the invoiced gross amount",
                    ));
                }
                current.recognized = recognized;
                totals.recognized = add(&totals.recognized, amount, context)?;
                recognitions.push(RecognitionRecord {
                    event: event.id,
                    source_id: event.source_id,
                    invoice: *invoice,
                    operational_source: current.operational_source,
                    at: event.at,
                    amount: amount.clone(),
                    evidence: event.evidence.clone(),
                });
            }
            ContractAction::Payment {
                invoice,
                principal,
                holdback_release,
            } => {
                let current = invoices.get_mut(invoice).ok_or_else(|| ContractError::new(218, "contracts.payment.invoice", "payment requires an already issued invoice; earlier receipts must be recorded as advances"))?;
                if principal.mantissa > current.open_principal.mantissa
                    || holdback_release.mantissa > current.held.mantissa
                {
                    return Err(ContractError::new(
                        110,
                        "contracts.payment.amount",
                        "payment exceeds outstanding principal or unreleased holdback",
                    ));
                }
                current.open_principal = sub(&current.open_principal, principal, context)?;
                current.held = sub(&current.held, holdback_release, context)?;
                current.principal_paid = add(&current.principal_paid, principal, context)?;
                current.holdback_released =
                    add(&current.holdback_released, holdback_release, context)?;
                totals.open_principal = sub(&totals.open_principal, principal, context)?;
                totals.held = sub(&totals.held, holdback_release, context)?;
                totals.principal_paid = add(&totals.principal_paid, principal, context)?;
                totals.holdback_released =
                    add(&totals.holdback_released, holdback_release, context)?;
                let cash = add(principal, holdback_release, context)?;
                totals.actual_cash = add(&totals.actual_cash, &cash, context)?;
                receipts.push(CashReceipt {
                    event: event.id,
                    source_id: event.source_id,
                    invoice: Some(*invoice),
                    operational_source: Some(current.operational_source),
                    kind: CashReceiptKind::InvoicePayment,
                    cash: DatedCash {
                        amount: cash,
                        settlement_at: event.at,
                    },
                    principal: principal.clone(),
                    holdback_release: holdback_release.clone(),
                    evidence: event.evidence.clone(),
                });
            }
        }
    }
    for invoice in invoices.values() {
        let balance = [
            invoice.advance_offset.mantissa,
            invoice.principal_paid.mantissa,
            invoice.holdback_released.mantissa,
            invoice.open_principal.mantissa,
            invoice.held.mantissa,
        ];
        if sum_wide(&balance, &mut work)? != WideInt::from_i128(invoice.gross.mantissa) {
            return Err(ContractError::new(
                101,
                "contracts.invoice.balance",
                "gross differs from advance, cash and remaining balances",
            ));
        }
    }
    if sum_wide(
        &[
            totals.invoiced_gross.mantissa,
            totals.unapplied_advance.mantissa,
        ],
        &mut work,
    )? != sum_wide(
        &[
            totals.actual_cash.mantissa,
            totals.open_principal.mantissa,
            totals.held.mantissa,
        ],
        &mut work,
    )? {
        return Err(ContractError::new(
            101,
            "contracts.balance",
            "gross plus unapplied advances differs from cash plus receivables and holdbacks",
        ));
    }
    let cashflows = receipts
        .iter()
        .map(|receipt| receipt.cash.clone())
        .collect();
    let mut report = CashReport {
        contract: terms.contract.clone(),
        world: terms.world.clone(),
        through: request.through,
        as_of: request.as_of,
        coordinate,
        inputs,
        input_bytes,
        invoices: invoices.into_values().collect(),
        receipts,
        recognitions,
        cashflows,
        totals,
        evidence: class,
        bytes: Vec::new(),
        digest: Digest32([0; 32]),
        work_used: request.events.len() as u64 + work.used(),
    };
    report.bytes = record::report(&report, context)?;
    report.digest = Digest32::derive("fforest-market/contracts/cash-result-v1", &report.bytes);
    Ok(report)
}

fn bounded(text: &str, field: &str) -> Result<(), ContractError> {
    if text.is_empty()
        || text.len() > MAX_FIELD
        || text.trim() != text
        || text.chars().any(char::is_control)
    {
        return Err(ContractError::new(
            if text.len() > MAX_FIELD { 242 } else { 110 },
            field,
            "supply a bounded, nonempty canonical identifier",
        ));
    }
    Ok(())
}
pub(crate) fn check_world(world: &WorldKind) -> Result<(), ContractError> {
    match world {
        WorldKind::Sim { truth, .. } => {
            if truth.sealed_classes().len() > 256 {
                return Err(ContractError::new(
                    242,
                    "contracts.world",
                    "world class roster exceeds 256",
                ));
            }
            bounded(truth.sealer().as_str(), "contracts.world.sealer")?;
            for class in truth.sealed_classes() {
                bounded(class.id(), "contracts.world.class")?;
            }
        }
        WorldKind::Shadow { tenant } | WorldKind::Real { tenant } => {
            bounded(tenant.as_str(), "contracts.world.tenant")?
        }
        WorldKind::Replay { .. } => (),
    }
    WorldKind::from_value(&world.to_value())?;
    Ok(())
}
fn commodity(q: &MeasuredQty, context: &ContractContext<'_>) -> Result<(), ContractError> {
    quantity_record(q, context.quantities)?;
    if !matches!(
        q.measurand().kind,
        QuantityKind::Mass | QuantityKind::Volume | QuantityKind::LogScaleBoardFeet
    ) {
        return Err(ContractError::new(
            107,
            "contracts.quantity",
            "supplied timber must use an admitted mass, volume or log-scale coordinate",
        ));
    }
    if q.measurand().kind != QuantityKind::LogScaleBoardFeet
        && q.unit_definition().si.is_none_or(|si| si.num() <= 0)
    {
        return Err(ContractError::new(
            107,
            "contracts.quantity",
            "physical quantities require a positive SI definition",
        ));
    }
    Ok(())
}
fn check_invoice_basis(
    basis: &InvoiceBasis,
    terms: &ContractTerms,
    issued: ForestTime,
    context: &ContractContext<'_>,
) -> Result<(), ContractError> {
    let at = match basis {
        InvoiceBasis::Closing { at } => {
            if terms.form != SaleForm::LumpSumStanding {
                return Err(ContractError::new(
                    160,
                    "contracts.invoice.form",
                    "a measured sale requires its scale or accepted-delivery source",
                ));
            }
            *at
        }
        InvoiceBasis::Measured {
            kind,
            product,
            at,
            quantity,
            lots,
        } => {
            commodity(quantity, context)?;
            if lots.len() > MAX_INVOICE_LOTS {
                return Err(ContractError::new(
                    242,
                    "contracts.invoice.lots",
                    "invoice lot roster exceeds 256",
                ));
            }
            if lots.is_empty() {
                return Err(ContractError::new(
                    110,
                    "contracts.invoice.lots",
                    "a measured invoice requires explicit lot identities",
                ));
            }
            let mut seen = BTreeSet::new();
            for lot in lots {
                if !seen.insert(*lot) {
                    return Err(ContractError::new(
                        218,
                        "contracts.invoice.lots",
                        "duplicate lot in one measured source",
                    ));
                }
            }
            match (terms.form, kind) {
                (SaleForm::PayAsCut, MeasurementSource::Scale)
                | (SaleForm::Delivered, MeasurementSource::AcceptedDelivery) => (),
                _ => {
                    return Err(ContractError::new(
                        160,
                        "contracts.invoice.form",
                        "per-load source does not belong to this sale form; lump-sum owner load actions are unavailable",
                    ));
                }
            }
            let ContractPrice::Measured {
                product: priced,
                per,
                ..
            } = &terms.price
            else {
                return Err(ContractError::new(
                    160,
                    "contracts.invoice.form",
                    "lump-sum price has no per-load owner action",
                ));
            };
            if product != priced {
                return Err(ContractError::new(
                    210,
                    "contracts.invoice.product",
                    "source product differs from the priced product",
                ));
            }
            same_coordinate(per, quantity, context.quantities)?;
            *at
        }
    };
    if at < terms.valid_from || at >= terms.valid_until || at > issued {
        return Err(ContractError::new(
            210,
            "contracts.invoice.at",
            "operational source must be in the contract window and no later than invoice issuance",
        ));
    }
    Ok(())
}
fn fraction(amount: &Money, scale: u8, work: &mut WorkBudget) -> Result<WideFrac, ContractError> {
    Ok(WideFrac::new(
        WideInt::from_i128(amount.mantissa),
        WideInt::from_u128(10).pow(u128::from(scale), work)?,
        work,
    )?)
}
fn gross(
    basis: &InvoiceBasis,
    price: &ContractPrice,
    scale: u8,
    work: &mut WorkBudget,
) -> Result<WideFrac, ContractError> {
    match (basis, price) {
        (InvoiceBasis::Closing { .. }, ContractPrice::LumpSum { amount }) => {
            fraction(amount, scale, work)
        }
        (InvoiceBasis::Measured { quantity, .. }, ContractPrice::Measured { amount, per, .. }) => {
            Ok(fraction(amount, scale, work)?
                .mul(quantity.fraction(), work)?
                .div(per.fraction(), work)?)
        }
        _ => Err(ContractError::new(
            160,
            "contracts.invoice.form",
            "invoice source and pricing form do not match",
        )),
    }
}
fn add(a: &Money, b: &Money, context: &ContractContext<'_>) -> Result<Money, ContractError> {
    Ok(a.checked_add(b, context.money_bases, context.currency_units)?)
}
fn sub(a: &Money, b: &Money, context: &ContractContext<'_>) -> Result<Money, ContractError> {
    Ok(a.checked_sub(b, context.money_bases, context.currency_units)?)
}
fn sum_wide(values: &[i128], work: &mut WorkBudget) -> Result<WideInt, ContractError> {
    let mut sum = WideInt::from_i128(0);
    for value in values {
        sum = sum.add(&WideInt::from_i128(*value), work)?;
    }
    Ok(sum)
}
