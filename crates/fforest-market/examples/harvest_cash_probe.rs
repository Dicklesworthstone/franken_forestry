//! Supplied physical harvest -> selected lots -> accepted delivery -> cash -> DCF.
//! cargo run -p fforest-market --example harvest_cash_probe
#[allow(dead_code)]
#[path = "harvest_bucking_probe/fixture.rs"]
pub mod fixture;

use fforest_core::{
    ids::{ContractId, EvidenceRef, NodeRef, RightsBundleRef, RoundingSiteId, SupportRef},
    money::{
        Compounding, DayCount, RateClaim, RateSource, Rounding, RoundingRule,
        wide::{DEFAULT_WORK_LIMIT, WideFrac},
    },
    time::ForestTime,
    units::{EvidenceClass, MeasUnit, Ratio},
};
use fforest_growth::harvest::HarvestPrescription;
use fforest_market::{
    contracts::*,
    value::{CashBasis, dcf::*},
    woodflow::{*, harvest_bucking::buck_harvest},
};
use fixture::{Fixture, id};

fn at(day: i64) -> ForestTime {
    ForestTime::EPOCH.checked_add_days(day).unwrap()
}
fn proof(n: u8) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
fn contract_proof(n: u8) -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}

pub struct HarvestCashRun {
    pub ingress: HarvestCustodyReport,
    pub delivered: CustodyState,
    pub invoiced: DeliveryInvoicingReport,
    pub paid: CashReport,
    pub value: DcfValuation,
}

/// Deterministic synthetic scenario shared with the integration regression.
pub fn run() -> Result<HarvestCashRun, Box<dyn std::error::Error>> {
    let f = Fixture::new();
    let mut slab = fixture::slab(vec![fixture::tree(1, 50.)]);
    let prepared = fixture::prepare(&slab, HarvestPrescription::FinalHarvest { retention_permille: 0 });
    let profiles = f.batch(&prepared);
    let harvest = buck_harvest(
        &mut slab, prepared, &fixture::context(), profiles,
        &f.products, &f.economics(), DEFAULT_WORK_LIMIT,
    )?;
    let opening = CustodyState::new(
        CustodyContext::new(fixture::context().world, MeasUnit(4), f.measure.clone(), &f.units)?,
        at(0), at(0), &[], &f.units, DEFAULT_WORK_LIMIT,
    )?;
    let landing = NodeRef::new("landing")?;
    let ingress = receive_harvest_custody(&HarvestCustodyRequest {
        opening: &opening, harvest: &harvest, landing: &landing,
        available_at: at(0), as_of: at(0), evidence: &proof(100),
    }, &f.units, DEFAULT_WORK_LIMIT)?;
    assert_eq!(ingress.commercial_quantity().fraction(), &WideFrac::integer(2000));
    assert_eq!(ingress.retained_waste().fraction(), &WideFrac::integer(1000));
    assert_eq!(slab.stand(&fixture::context().list).unwrap().trees_per_acre(), &[0.]);
    let selected = &ingress.lots()[0];
    let mill = NodeRef::new(selected.destination().outlet.as_str())?;
    // This is an explicit supplied acceptance, not inferred from the bucking plan.
    let delivered = replay_custody(ingress.state(), &CustodyBatch {
        world: fixture::context().world,
        through: at(1), as_of: at(1),
        events: vec![CustodyEvent {
            id: id(110), world: fixture::context().world,
            at: at(1), available_at: at(1), evidence: proof(110),
            action: CustodyAction::AcceptedDelivery {
                lot: selected.lot(),
                route: CustodyRoute {
                    digest: id(111), from: landing, to: mill.clone(), evidence: proof(111),
                },
                acceptance: proof(112),
            },
        }],
    }, &f.units, DEFAULT_WORK_LIMIT)?.into_next_state();
    let terms = ContractTerms {
        contract: ContractId::new("harvest-delivered-probe")?,
        world: fixture::context().world,
        form: SaleForm::Delivered,
        price: ContractPrice::Measured {
            product: selected.destination().product, amount: f.money(10_000), per: f.quantity(1),
        },
        payment: PaymentTerms { net_days: 60, holdback: Ratio::ZERO },
        valid_from: at(0), valid_until: at(365), available_at: at(0),
        evidence: contract_proof(113),
    };
    let context = ContractContext {
        products: Some(&f.products), quantities: &f.units,
        money_bases: &f.bases, currency_units: &f.currencies,
    };
    let invoiced = invoice_deliveries(&DeliveryInvoicingRequest {
        custody: &delivered, terms: &terms, outlet: &mill,
        outlet_evidence: &contract_proof(114), prior_events: &[],
        invoices: &[DeliveryInvoiceInstruction {
            delivery_event: id(110), invoice: id(115), event: id(116),
            issued_at: at(1), available_at: at(1), advance_offset: f.money(0),
            evidence: contract_proof(116),
        }],
        through: at(1), as_of: at(1),
    }, &context, DEFAULT_WORK_LIMIT)?;
    assert_eq!(invoiced.cash_report().totals().invoiced_gross.mantissa, 10_000_000);
    assert_eq!(invoiced.cash_report().totals().actual_cash.mantissa, 0);
    let mut events = invoiced.generated_events().to_vec();
    events.push(ContractEvent {
        id: id(117), source_id: id(118), at: at(61), available_at: at(61),
        evidence: contract_proof(118),
        action: ContractAction::Payment {
            invoice: id(115), principal: f.money(10_000_000), holdback_release: f.money(0),
        },
    });
    let paid = replay_contract_cash(&CashReplayRequest {
        terms: &terms, events: &events, through: at(61), as_of: at(61),
    }, &context, DEFAULT_WORK_LIMIT)?;
    let cash = CashSet::from_contract(
        &paid, CashBasis { support: SupportRef(id(119)), per: None }, &f.bases, &f.currencies,
    )?;
    let rate = RateClaim {
        value: Ratio::new(1, 20)?, basis: f.basis, valuation_at: at(1),
        compounding: Compounding::Annual, day_count: DayCount::Act365Fixed,
        source: RateSource::Assumed,
    };
    let value = discounted_cash_flow(&DcfRequest {
        cash: &cash, rights: &[RightsBundleRef(id(120))], terminal: &[],
        carry: CarryTreatment::Excluded, rate: &rate,
        rate_source: &ValueSource {
            reference: EvidenceRef { digest: id(121) }, class: EvidenceClass::Assumed,
        },
        rate_available_at: at(0), horizon_end: at(365), as_known_at: at(61),
        require_complete: false,
    }, &f.bases, &f.currencies, &Rounding {
        rule: RoundingRule::HalfEven, scale: 2, site: RoundingSiteId::new("harvest-cash-probe")?,
    }, DEFAULT_WORK_LIMIT)?;
    assert_eq!(value.total().amount.mantissa, 9_920_118);
    Ok(HarvestCashRun { ingress, delivered, invoiced, paid, value })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let run = run()?;
    println!("Synthetic supplied profiles and prices; Assumed evidence throughout.");
    println!("Cut: 50 trees/ac on 20 acres = 1,000 represented stems; no standing trees remain.");
    println!("Bucking: 2,000 tonnes in two selected commercial lots; 1,000 tonnes explicit retained waste.");
    println!("Ingress retains source clocks and blocks reuse of this physical opening within its custody history.");
    println!(
        "Day 1: explicitly deliver one 1,000-tonne lot; {} commercial lot remains on the landing.",
        run.delivered.active_lots().len()
    );
    println!(
        "At the supplied USD 100/tonne contract price: invoice USD 100,000.00; actual cash before payment = {} cents.",
        run.invoiced.cash_report().totals().actual_cash.mantissa
    );
    println!(
        "Day 61: explicit receipt = {} cents; acceptance and the due date alone created no cash.",
        run.paid.totals().actual_cash.mantissa
    );
    println!("Receipt PV at day 1 and supplied 5% Act/365 annual discount = USD 99,201.18.");
    println!("Coverage: {:?}; no terminal mark or full property valuation is claimed.", run.value.coverage());
    println!("Harvest ingress: {}; cash replay: {}; DCF: {}", run.ingress.digest(), run.paid.digest(), run.value.digest());
    Ok(())
}
