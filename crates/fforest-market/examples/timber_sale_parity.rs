#![forbid(unsafe_code)]
//! Live Rust parity runner for `tools/timber_sale` ↔ `fforest-market::contracts::replay_contract_cash`.
//!
//! Reads canonical JSON on stdin:
//! `{"cases":[{"form":"lump"|"pay_as_cut"|"delivered","lump_cents":null|int,"commission_bp":int,"lines":[{"qty_thousandths":int,"price_cents":int}]}]}`
//! Executes EVERY contract through `fforest_market::contracts::replay_contract_cash` (exact
//! `WideFrac` quantity arithmetic + `RoundingRule::HalfEven` in USD cents) and prints canonical
//! JSON cent results to stdout for 0-cent cross-engine comparison against Python `tools/timber_sale`.

use fforest_core::{
    canonical::{self, Value, obj},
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
use std::io::{self, Read};
use std::process::ExitCode;

fn dig(tag: &'static str, n: u32) -> Digest32 {
    Digest32::derive(tag, &n.to_le_bytes())
}

fn at_day(day: i64) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(2026, 1, 1).unwrap(), 0)
        .unwrap()
        .checked_add_days(day)
        .unwrap()
}

fn ev_proof(n: u32) -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef {
            digest: dig("timber-parity-proof", n),
        },
        class: EvidenceClass::Assumed,
    }
}

struct MarketEnv {
    quantities: UnitRegistry,
    bases: MoneyBasisBook,
    currencies: FaUnitScales,
    usd: FaUnitRef,
    basis: MoneyBasisId,
    measure: MeasurandId,
    products: ProductRegistry,
    product: Digest32,
}

impl MarketEnv {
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
            MethodEditionId::new("timber-parity-scale-v1").unwrap(),
            MassGreen::tags(),
        )
        .unwrap();
        let products = ProductRegistry::new(
            vec![ProductRegistration {
                name: "green-short-ton-product".into(),
                quantity_unit: MeasUnit(4),
                evidence: ProductEvidence {
                    source: EvidenceRef {
                        digest: dig("timber-parity-prod", 1),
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
        let product = products.named("green-short-ton-product").unwrap().id();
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
            world: WorldId(dig("timber-parity-world", 1)),
            truth: TruthCommitment::new(
                FamilyDigest(dig("timber-parity-fam", 1)),
                dig("timber-parity-truth", 1),
                vec![],
                HostId::new("timber-parity-host").unwrap(),
            )
            .unwrap(),
        }
    }

    /// Evaluate one measured line (`qty_thousandths * price_cents / 1000`, `HalfEven`) via real
    /// `replay_contract_cash`.
    fn eval_measured_line(
        &self,
        form: SaleForm,
        qty_thousandths: i128,
        price_cents: i128,
        holdback_bp: i64,
    ) -> (i128, i128) {
        if qty_thousandths == 0 || price_cents == 0 {
            return (0, 0);
        }
        let kind = match form {
            SaleForm::PayAsCut => MeasurementSource::Scale,
            SaleForm::Delivered => MeasurementSource::AcceptedDelivery,
            SaleForm::LumpSumStanding => unreachable!("lump sum uses eval_lump"),
        };
        let terms = ContractTerms {
            contract: ContractId::new("parity-measured").unwrap(),
            world: self.world(),
            form,
            price: ContractPrice::Measured {
                product: self.product,
                amount: self.cents(price_cents),
                per: self.qty_thousandths(1_000),
            },
            payment: PaymentTerms {
                net_days: 30,
                holdback: Ratio::new(holdback_bp, 10_000).unwrap(),
            },
            valid_from: at_day(0),
            valid_until: at_day(365),
            available_at: at_day(0),
            evidence: ev_proof(1),
        };
        let ev = ContractEvent {
            id: dig("parity-ev", 1),
            source_id: dig("parity-src", 1),
            at: at_day(1),
            available_at: at_day(1),
            evidence: ev_proof(2),
            action: ContractAction::IssueInvoice {
                invoice: dig("parity-inv", 1),
                basis: InvoiceBasis::Measured {
                    kind,
                    product: self.product,
                    at: at_day(1),
                    quantity: self.qty_thousandths(qty_thousandths),
                    lots: vec![LotId(dig("parity-lot", 1))],
                },
                advance_offset: self.cents(0),
            },
        };
        let report = replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &[ev],
                through: at_day(365),
                as_of: at_day(365),
            },
            &self.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        (
            report.totals().invoiced_gross.mantissa,
            report.totals().held.mantissa,
        )
    }

    /// Evaluate a lump-sum contract (plus commission/holdback at `commission_bp / 10_000`,
    /// `HalfEven`) via real `replay_contract_cash`.
    fn eval_lump(&self, lump_cents: i128, commission_bp: i64) -> (i128, i128) {
        if lump_cents == 0 {
            return (0, 0);
        }
        let terms = ContractTerms {
            contract: ContractId::new("parity-lump").unwrap(),
            world: self.world(),
            form: SaleForm::LumpSumStanding,
            price: ContractPrice::LumpSum {
                amount: self.cents(lump_cents),
            },
            payment: PaymentTerms {
                net_days: 0,
                holdback: Ratio::new(commission_bp, 10_000).unwrap(),
            },
            valid_from: at_day(0),
            valid_until: at_day(365),
            available_at: at_day(0),
            evidence: ev_proof(10),
        };
        let ev = ContractEvent {
            id: dig("parity-lump-ev", 1),
            source_id: dig("parity-lump-src", 1),
            at: at_day(1),
            available_at: at_day(1),
            evidence: ev_proof(11),
            action: ContractAction::IssueInvoice {
                invoice: dig("parity-lump-inv", 1),
                basis: InvoiceBasis::Closing { at: at_day(1) },
                advance_offset: self.cents(0),
            },
        };
        let report = replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &[ev],
                through: at_day(365),
                as_of: at_day(365),
            },
            &self.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        (
            report.totals().invoiced_gross.mantissa,
            report.totals().held.mantissa,
        )
    }
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read stdin");
        return ExitCode::from(2);
    }
    let val = match canonical::decode(input.as_bytes()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("invalid canonical JSON input: {e}");
            return ExitCode::from(2);
        }
    };
    let Some(cases) = val.get("cases").and_then(Value::as_array) else {
        eprintln!("expected {{\"cases\":[...]}}");
        return ExitCode::from(2);
    };

    let env = MarketEnv::new();
    let mut results = Vec::with_capacity(cases.len());

    for item in cases {
        let form_s = item.get("form").and_then(Value::as_str).unwrap();
        let commission_bp =
            i64::try_from(item.get("commission_bp").and_then(Value::as_int).unwrap()).unwrap();
        let fixed_cents = item.get("fixed_cents").and_then(Value::as_int).unwrap();
        let form = match form_s {
            "lump" => SaleForm::LumpSumStanding,
            "pay_as_cut" => SaleForm::PayAsCut,
            "delivered" => SaleForm::Delivered,
            other => {
                eprintln!("unknown form: {other}");
                return ExitCode::from(2);
            }
        };

        let mut line_results = Vec::new();
        let mut gross_total = 0i128;
        let mut logging_total = 0i128;
        let mut haul_total = 0i128;

        if form == SaleForm::LumpSumStanding {
            let lump_cents = item.get("lump_cents").and_then(Value::as_int).unwrap();
            let (g, fee) = env.eval_lump(lump_cents, commission_bp);
            gross_total = g;
            let upfront = fixed_cents;
            let net = gross_total - fee - upfront;
            results.push(obj([
                ("commission_cents", Value::Int(fee)),
                ("gross_cents", Value::Int(gross_total)),
                ("haul_cents", Value::Int(0)),
                ("lines", Value::Array(line_results)),
                ("logging_cents", Value::Int(0)),
                ("net_cents", Value::Int(net)),
                ("upfront_cents", Value::Int(upfront)),
            ]));
            continue;
        }

        let lines = item.get("lines").and_then(Value::as_array).unwrap();
        for line in lines {
            let qty = line.get("qty_thousandths").and_then(Value::as_int).unwrap();
            let price = line.get("price_cents").and_then(Value::as_int).unwrap();
            let logging = line.get("logging_cents").and_then(Value::as_int).unwrap();
            let haul = line.get("haul_cents").and_then(Value::as_int).unwrap();

            let (g, _) = env.eval_measured_line(form, qty, price, 0);
            let (l, _) = if logging > 0 {
                env.eval_measured_line(form, qty, logging, 0)
            } else {
                (0, 0)
            };
            let (h, _) = if haul > 0 {
                env.eval_measured_line(form, qty, haul, 0)
            } else {
                (0, 0)
            };
            gross_total += g;
            logging_total += l;
            haul_total += h;
            line_results.push(obj([
                ("gross_cents", Value::Int(g)),
                ("haul_cents", Value::Int(h)),
                ("logging_cents", Value::Int(l)),
            ]));
        }
        // Whole-bid commission via LumpSum holdback on total gross (exact HalfEven ratio!).
        let (_, fee) = env.eval_lump(gross_total, commission_bp);
        let upfront = fixed_cents + logging_total + haul_total;
        let net = gross_total - fee - upfront;
        results.push(obj([
            ("commission_cents", Value::Int(fee)),
            ("gross_cents", Value::Int(gross_total)),
            ("haul_cents", Value::Int(haul_total)),
            ("lines", Value::Array(line_results)),
            ("logging_cents", Value::Int(logging_total)),
            ("net_cents", Value::Int(net)),
            ("upfront_cents", Value::Int(upfront)),
        ]));
    }

    let out = obj([("results", Value::Array(results))]);
    println!("{}", String::from_utf8(canonical::encode(&out).unwrap()).unwrap());
    ExitCode::SUCCESS
}
