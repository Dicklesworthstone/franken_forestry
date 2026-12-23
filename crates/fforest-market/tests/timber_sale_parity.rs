//! Exact 0-cent parity tests between `fforest-market::contracts::replay_contract_cash` and
//! `tools/timber_sale` (`Pine40` bids/cases/tickets + half-to-even fractional-ton ties).

#![forbid(unsafe_code)]

use fforest_core::{
    ids::{
        ContractId, Digest32, EvidenceRef, FamilyDigest, HostId, LotId, MethodEditionId,
        TruthCommitment, WorldId, WorldKind,
    },
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    },
    time::{CivilDate, ForestTime},
    units::{
        Basis, EvidenceClass, MassGreen, MeasUnit, MeasurandId, MeasuredQty, ProductClass,
        QuantityKind, Ratio, UnitRegistry,
    },
};
use fforest_market::{contracts::*, market::products::*};

fn dig(tag: &'static str, n: u32) -> Digest32 {
    Digest32::derive(tag, &n.to_le_bytes())
}

fn at(day: i64) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(2026, 1, 1).unwrap(), 0)
        .unwrap()
        .checked_add_days(day)
        .unwrap()
}

fn proof(n: u32) -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef {
            digest: dig("parity-test-proof", n),
        },
        class: EvidenceClass::Assumed,
    }
}

struct ParityHarness {
    quantities: UnitRegistry,
    bases: MoneyBasisBook,
    currencies: FaUnitScales,
    usd: FaUnitRef,
    basis: MoneyBasisId,
    measure: MeasurandId,
    products: ProductRegistry,
    product: Digest32,
}

impl ParityHarness {
    fn new() -> Self {
        let quantities = UnitRegistry::embedded().unwrap();
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let currencies = FaUnitScales::from_rows([(usd.clone(), 2)]).unwrap();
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
            MethodEditionId::new("parity-scale-v1").unwrap(),
            MassGreen::tags(),
        )
        .unwrap();
        let products = ProductRegistry::new(
            vec![ProductRegistration {
                name: "green-short-ton".into(),
                quantity_unit: MeasUnit(4),
                evidence: ProductEvidence {
                    source: EvidenceRef {
                        digest: dig("parity-prod", 1),
                    },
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
        let product = products.named("green-short-ton").unwrap().id();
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

    fn context(&self) -> ContractContext<'_> {
        ContractContext {
            products: Some(&self.products),
            quantities: &self.quantities,
            money_bases: &self.bases,
            currency_units: &self.currencies,
        }
    }

    fn cents(&self, minor: i128) -> Money {
        Money::from_minor_units(
            minor,
            self.usd.clone(),
            self.basis,
            &self.bases,
            &self.currencies,
        )
        .unwrap()
    }

    fn qty_thousandths(&self, thousandths: i128) -> MeasuredQty {
        let mut work = WorkBudget::default();
        let frac = WideFrac::new(
            WideInt::from_i128(thousandths),
            WideInt::from_i128(1_000),
            &mut work,
        )
        .unwrap();
        MeasuredQty::from_fraction(frac, MeasUnit(4), self.measure.clone(), &self.quantities)
            .unwrap()
    }

    fn world(&self) -> WorldKind {
        WorldKind::Sim {
            world: WorldId(dig("parity-world", 1)),
            truth: TruthCommitment::new(
                FamilyDigest(dig("parity-fam", 1)),
                dig("parity-truth", 1),
                vec![],
                HostId::new("parity-host").unwrap(),
            )
            .unwrap(),
        }
    }

    fn measured_cents(&self, form: SaleForm, qty_thousandths: i128, price_cents: i128) -> i128 {
        if qty_thousandths == 0 || price_cents == 0 {
            return 0;
        }
        let kind = match form {
            SaleForm::PayAsCut => MeasurementSource::Scale,
            SaleForm::Delivered => MeasurementSource::AcceptedDelivery,
            SaleForm::LumpSumStanding => unreachable!("lump sum uses lump_and_fee"),
        };
        let terms = ContractTerms {
            contract: ContractId::new("parity-m").unwrap(),
            world: self.world(),
            form,
            price: ContractPrice::Measured {
                product: self.product,
                amount: self.cents(price_cents),
                per: self.qty_thousandths(1_000),
            },
            payment: PaymentTerms {
                net_days: 30,
                holdback: Ratio::ZERO,
            },
            valid_from: at(0),
            valid_until: at(365),
            available_at: at(0),
            evidence: proof(1),
        };
        let ev = ContractEvent {
            id: dig("p-ev", 1),
            source_id: dig("p-src", 1),
            at: at(1),
            available_at: at(1),
            evidence: proof(2),
            action: ContractAction::IssueInvoice {
                invoice: dig("p-inv", 1),
                basis: InvoiceBasis::Measured {
                    kind,
                    product: self.product,
                    at: at(1),
                    quantity: self.qty_thousandths(qty_thousandths),
                    lots: vec![LotId(dig("p-lot", 1))],
                },
                advance_offset: self.cents(0),
            },
        };
        replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &[ev],
                through: at(365),
                as_of: at(365),
            },
            &self.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
        .totals()
        .invoiced_gross
        .mantissa
    }

    fn lump_and_fee(&self, lump_cents: i128, commission_bp: i64) -> (i128, i128) {
        if lump_cents == 0 {
            return (0, 0);
        }
        let terms = ContractTerms {
            contract: ContractId::new("parity-l").unwrap(),
            world: self.world(),
            form: SaleForm::LumpSumStanding,
            price: ContractPrice::LumpSum {
                amount: self.cents(lump_cents),
            },
            payment: PaymentTerms {
                net_days: 0,
                holdback: Ratio::new(commission_bp, 10_000).unwrap(),
            },
            valid_from: at(0),
            valid_until: at(365),
            available_at: at(0),
            evidence: proof(3),
        };
        let ev = ContractEvent {
            id: dig("pl-ev", 1),
            source_id: dig("pl-src", 1),
            at: at(1),
            available_at: at(1),
            evidence: proof(4),
            action: ContractAction::IssueInvoice {
                invoice: dig("pl-inv", 1),
                basis: InvoiceBasis::Closing { at: at(1) },
                advance_offset: self.cents(0),
            },
        };
        let r = replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &[ev],
                through: at(365),
                as_of: at(365),
            },
            &self.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        (r.totals().invoiced_gross.mantissa, r.totals().held.mantissa)
    }
}

#[test]
fn pine40_bids_cases_and_tickets_match_tools_timber_sale_to_the_cent() {
    let h = ParityHarness::new();

    // 1. Oak (LumpSumStanding: $110,000, $1,000 fixed, 5% commission)
    let (oak_gross, oak_fee) = h.lump_and_fee(11_000_000, 500);
    assert_eq!(oak_gross, 11_000_000);
    assert_eq!(oak_fee, 550_000);
    assert_eq!(oak_gross - oak_fee - 100_000, 10_350_000);

    // 2. Creek (PayAsCut: Sawlog $32, ChipNSaw $19, Pulpwood $8; fixed $1,200; commission 3%)
    //    and Ridge (Delivered: Sawlog $59/13/9, ChipNSaw $44/12/8, Pulpwood $29/12/8; fixed $4,200; 2%)
    let cases = [
        ("Low", 1_400_000, 800_000, 1_500_000, 6_864_000, 7_707_400),
        ("Base", 2_300_000, 1_200_000, 1_600_000, 10_472_400, 11_940_200),
        ("High", 2_900_000, 1_500_000, 2_100_000, 13_275_700, 15_204_000),
    ];
    for (name, saw, cns, pulp, want_creek_net, want_ridge_net) in cases {
        let creek_gross = h.measured_cents(SaleForm::PayAsCut, saw, 3_200)
            + h.measured_cents(SaleForm::PayAsCut, cns, 1_900)
            + h.measured_cents(SaleForm::PayAsCut, pulp, 800);
        let (_, creek_fee) = h.lump_and_fee(creek_gross, 300);
        assert_eq!(creek_gross - creek_fee - 120_000, want_creek_net, "Creek {name}");

        let ridge_gross = h.measured_cents(SaleForm::Delivered, saw, 5_900)
            + h.measured_cents(SaleForm::Delivered, cns, 4_400)
            + h.measured_cents(SaleForm::Delivered, pulp, 2_900);
        let ridge_log = h.measured_cents(SaleForm::Delivered, saw, 1_300)
            + h.measured_cents(SaleForm::Delivered, cns, 1_200)
            + h.measured_cents(SaleForm::Delivered, pulp, 1_200);
        let ridge_haul = h.measured_cents(SaleForm::Delivered, saw, 900)
            + h.measured_cents(SaleForm::Delivered, cns, 800)
            + h.measured_cents(SaleForm::Delivered, pulp, 800);
        let (_, ridge_fee) = h.lump_and_fee(ridge_gross, 200);
        let ridge_net = ridge_gross - ridge_fee - (420_000 + ridge_log + ridge_haul);
        assert_eq!(ridge_net, want_ridge_net, "Ridge {name}");
    }

    // 3. Ridge scale tickets (S-101..S-105) match tools/timber_sale/example/tickets.csv to the cent!
    let tickets = [
        ("S-101", 25_000, 5_900, 147_500),
        ("S-102", 26_000, 5_900, 153_400),
        ("S-103", 24_000, 2_900, 69_600),
        ("S-104", 25_000, 4_400, 110_000),
        ("S-105", 26_000, 2_900, 75_400),
    ];
    let mut ticket_sum = 0i128;
    for (tid, qty, price, want) in tickets {
        let got = h.measured_cents(SaleForm::Delivered, qty, price);
        assert_eq!(got, want, "ticket {tid}");
        ticket_sum += got;
    }
    assert_eq!(ticket_sum, 555_900);
}

#[test]
fn half_to_even_fractional_ton_and_commission_ties_match_python_rounded() {
    let h = ParityHarness::new();
    // Exact half-to-even ties matching Python `sale.rounded(qty * price, 1000)`:
    // - 0.500 ton * $0.01 (1 cent) = 0.5 cents -> rounds to even = 0 cents!
    // - 0.500 ton * $0.03 (3 cents) = 1.5 cents -> rounds to even = 2 cents!
    // - 0.500 ton * $0.05 (5 cents) = 2.5 cents -> rounds to even = 2 cents!
    // - 0.500 ton * $0.07 (7 cents) = 3.5 cents -> rounds to even = 4 cents!
    // - 12.345 tons * $37.33 (3733 cents) = 46083.885 cents -> 46084 cents!
    // - 25.125 tons * $59.04 (5904 cents) = 148338.000 cents -> 148338 cents!
    // - 17.505 tons * $41.10 (4110 cents) = 71945.550 cents -> 71946 cents!
    for (qty_thousandths, price_cents, want_cents) in [
        (500, 1, 0),
        (500, 3, 2),
        (500, 5, 2),
        (500, 7, 4),
        (12_345, 3_733, 46_084),
        (25_125, 5_904, 148_338),
        (17_505, 4_110, 71_946),
        (1, 500, 0),
        (3, 500, 2),
    ] {
        let got = h.measured_cents(SaleForm::Delivered, qty_thousandths, price_cents);
        assert_eq!(
            got, want_cents,
            "qty={qty_thousandths}/1000 price={price_cents}"
        );
    }

    // Half-to-even commission ties at basis=10_000:
    // - 200 cents * 25 bp (0.25%) = 0.50 cents -> 0 cents!
    // - 600 cents * 25 bp (0.25%) = 1.50 cents -> 2 cents!
    // - 1000 cents * 25 bp (0.25%) = 2.50 cents -> 2 cents!
    // - 1400 cents * 25 bp (0.25%) = 3.50 cents -> 4 cents!
    for (gross, bp, want_fee) in [
        (200, 25, 0),
        (600, 25, 2),
        (1_000, 25, 2),
        (1_400, 25, 4),
        (123_456, 375, 4_630),
    ] {
        let (_, got_fee) = h.lump_and_fee(gross, bp);
        assert_eq!(got_fee, want_fee, "gross={gross} bp={bp}");
    }
}
