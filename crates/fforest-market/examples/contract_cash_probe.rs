//! Synthetic invoice and cash accounting. No contract, ticket or payment is
//! authenticated or sent by this example.

use fforest_core::{
    ids::{
        ContractId, Digest32, EvidenceRef, FamilyDigest, HostId, LotId, MethodEditionId,
        TruthCommitment, WorldId, WorldKind,
    },
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac},
    },
    time::{CivilDate, ForestTime},
    units::{
        Basis, EvidenceClass, MassGreen, MeasUnit, MeasurandId, MeasuredQty, ProductClass,
        QuantityKind, Ratio, UnitRegistry,
    },
};
use fforest_market::{contracts::*, market::products::*};

pub fn id(n: u32) -> Digest32 {
    Digest32::derive("contract-cash-probe-id", &n.to_le_bytes())
}
pub fn at(day: i64) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(2026, 1, 1).unwrap(), 0)
        .unwrap()
        .checked_add_days(day)
        .unwrap()
}
pub fn proof(n: u32) -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}

pub struct Fixture {
    pub quantities: UnitRegistry,
    pub bases: MoneyBasisBook,
    pub currencies: FaUnitScales,
    pub usd: FaUnitRef,
    pub basis: MoneyBasisId,
    pub measure: MeasurandId,
    pub products: ProductRegistry,
    pub product: Digest32,
}
impl Fixture {
    pub fn new() -> Self {
        let quantities = UnitRegistry::embedded().unwrap();
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let currencies = FaUnitScales::from_rows([
            (usd.clone(), 2),
            (
                FaUnitRef {
                    code: "USD".into(),
                    version: 1,
                },
                2,
            ),
            (
                FaUnitRef {
                    code: "CAD".into(),
                    version: 0,
                },
                2,
            ),
        ])
        .unwrap();
        let mut bases = MoneyBasisBook::default();
        let basis = bases
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let measure = MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("contract-probe-scale-v1").unwrap(),
            MassGreen::tags(),
        )
        .unwrap();
        let products = ProductRegistry::new(
            vec![ProductRegistration {
                name: "supplied-green-sawlog".into(),
                quantity_unit: MeasUnit(4),
                evidence: ProductEvidence {
                    source: EvidenceRef { digest: id(1) },
                    class: EvidenceClass::Assumed,
                },
                spec: ProductSpec {
                    class: ProductClass::Sawlog,
                    species: vec![],
                    grade: None,
                    min_sed_mm: None,
                    max_sed_mm: None,
                    max_butt_dib_mm: None,
                    min_len_mm: None,
                    basis: measure.clone(),
                    material: None,
                    sku: None,
                },
            }],
            &quantities,
        )
        .unwrap();
        let product = products.named("supplied-green-sawlog").unwrap().id();
        Self {
            quantities,
            bases,
            currencies,
            usd,
            basis,
            measure,
            products,
            product,
        }
    }
    pub fn context(&self) -> ContractContext<'_> {
        ContractContext {
            products: Some(&self.products),
            quantities: &self.quantities,
            money_bases: &self.bases,
            currency_units: &self.currencies,
        }
    }
    pub fn minor(&self, cents: i128) -> Money {
        Money::from_minor_units(
            cents,
            self.usd.clone(),
            self.basis,
            &self.bases,
            &self.currencies,
        )
        .unwrap()
    }
    pub fn money(&self, dollars: i128) -> Money {
        self.minor(dollars * 100)
    }
    pub fn quantity(&self, tons: i128) -> MeasuredQty {
        MeasuredQty::from_fraction(
            WideFrac::integer(tons),
            MeasUnit(4),
            self.measure.clone(),
            &self.quantities,
        )
        .unwrap()
    }
    pub fn terms(&self) -> ContractTerms {
        ContractTerms {
            contract: ContractId::new("supplied-contract-1").unwrap(),
            world: WorldKind::Sim {
                world: WorldId(id(2)),
                truth: TruthCommitment::new(
                    FamilyDigest(id(3)),
                    id(4),
                    vec![],
                    HostId::new("contract-cash-probe").unwrap(),
                )
                .unwrap(),
            },
            form: SaleForm::Delivered,
            price: ContractPrice::Measured {
                product: self.product,
                amount: self.money(100),
                per: self.quantity(1),
            },
            payment: PaymentTerms {
                net_days: 60,
                holdback: Ratio::ZERO,
            },
            valid_from: at(0),
            valid_until: at(365),
            available_at: at(0),
            evidence: proof(5),
        }
    }
    pub fn event(&self, n: u32, day: i64, action: ContractAction) -> ContractEvent {
        ContractEvent {
            id: id(1000 + n),
            source_id: id(10_000 + n),
            at: at(day),
            available_at: at(day),
            evidence: proof(20_000 + n),
            action,
        }
    }
    pub fn invoice(
        &self,
        n: u32,
        day: i64,
        invoice: u32,
        tons: i128,
        offset_dollars: i128,
    ) -> ContractEvent {
        self.event(
            n,
            day,
            ContractAction::IssueInvoice {
                invoice: id(invoice),
                basis: InvoiceBasis::Measured {
                    kind: MeasurementSource::AcceptedDelivery,
                    product: self.product,
                    at: at(day),
                    quantity: self.quantity(tons),
                    lots: vec![LotId(id(30_000 + n))],
                },
                advance_offset: self.money(offset_dollars),
            },
        )
    }
    pub fn replay(
        &self,
        terms: &ContractTerms,
        events: &[ContractEvent],
    ) -> Result<CashReport, ContractError> {
        replay_contract_cash(
            &CashReplayRequest {
                terms,
                events,
                through: at(365),
                as_of: at(365),
            },
            &self.context(),
            DEFAULT_WORK_LIMIT,
        )
    }
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::new();
    let mut terms = f.terms();
    terms.payment.holdback = Ratio::new(1, 10)?;
    let events = vec![
        f.event(
            1,
            0,
            ContractAction::Advance {
                cash: f.money(30_000),
            },
        ),
        f.invoice(2, 1, 101, 1000, 20_000),
        f.event(
            3,
            1,
            ContractAction::Recognize {
                invoice: id(101),
                amount: f.money(100_000),
            },
        ),
        f.invoice(4, 2, 102, 500, 10_000),
        f.event(
            5,
            2,
            ContractAction::Recognize {
                invoice: id(102),
                amount: f.money(50_000),
            },
        ),
        f.event(
            6,
            30,
            ContractAction::Payment {
                invoice: id(101),
                principal: f.money(20_000),
                holdback_release: f.money(5_000),
            },
        ),
    ];
    let report = f.replay(&terms, &events)?;
    if std::env::args().nth(1).as_deref() == Some("--json") {
        // Keep original events and actual receipt dates with the reconciliation.
        println!("{}", std::str::from_utf8(report.p8_bytes())?);
        return Ok(());
    }
    let totals = report.totals();
    assert_eq!(totals.invoiced_gross.mantissa, 15_000_000);
    assert_eq!(totals.actual_cash.mantissa, 5_500_000);
    assert_eq!(totals.open_principal.mantissa, 8_500_000);
    assert_eq!(totals.held.mantissa, 1_000_000);
    assert_eq!(totals.unapplied_advance.mantissa, 0);
    println!("Supplied invoices: $150,000; separately supplied recognition: $150,000.");
    println!(
        "Actual supplied cash: $30,000 advance + $20,000 principal + $5,000 holdback release = $55,000."
    );
    println!(
        "Remaining: $85,000 principal + $10,000 held. Gross = actual cash + these open balances."
    );
    println!(
        "The $30,000 advance was applied once across the two invoices; no cash is invented at either due date."
    );
    println!(
        "Actual-date valuation inputs: {} cash legs. Receipt: {}",
        report.cashflows().len(),
        report.digest()
    );
    Ok(())
}
