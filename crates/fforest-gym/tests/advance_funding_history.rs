#[path = "fixtures/advance_episode.rs"]
mod advance_fixture;
#[allow(dead_code)]
#[path = "../../fforest-market/examples/contract_cash_probe.rs"]
mod cash_fixture;
#[path = "fixtures/continued_episode.rs"]
mod continued_fixture;
#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../examples/episode_cash/guarded.rs"]
mod guarded_fixture;
#[path = "fixtures/inventory_episode.rs"]
mod inventory_fixture;

use advance_fixture::{AdvanceOptions, AdvanceRun, occurrence};
use cash_fixture::Fixture;
use fforest_core::{
    ids::{ContractId, Digest32, NodeRef},
    kernelctl::{KernelCtl, KernelStop},
    money::wide::DEFAULT_WORK_LIMIT,
    refusal::RefusalCode,
    units::Ratio,
};
use fforest_gym::{
    env::{commerce::*, *},
    score::episode::*,
    wire::*,
};
use fforest_market::{contracts::*, woodflow::*};
use fixture::{at, evidence, forest, id};

struct Idle;
impl Controller for Idle {
    type State = u32;

    fn identity(&self) -> Digest32 {
        id(222)
    }
    fn bind(&self) -> u32 {
        0
    }
    fn state_digest(&self, state: &u32) -> Result<Digest32, ControllerFailure> {
        Ok(Digest32::derive("FMT-POLICY-1", &state.to_le_bytes()))
    }
    fn validate_frame(&self, _: &ActorFrame) -> Result<(), ControllerFailure> {
        Ok(())
    }
    fn decide(
        &self,
        state: &mut u32,
        _: &ActorFrame,
        _: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        let source = occurrence("funding-idle", *state as usize);
        *state += 1;
        Ok(ControllerDecision {
            source,
            actions: vec![],
        })
    }
}

fn ctl(year: i32) -> KernelCtl<'static> {
    let mut ctl = forest::control(year, 2);
    ctl.budget.solver_iters = 128 * 1024 * 1024;
    ctl
}

fn environment(f: &Fixture) -> AnnualEnvironment<u32> {
    forest::environment(&Idle, EnvMode::Discovery, 2031, false)
        .with_commerce(
            CommercialBookSpec {
                source: evidence(220),
                available_at: at(2029),
                opening_cash: f.minor(0),
                action_costs: vec![],
                carry: CommercialCarry::Excluded {
                    source: evidence(221),
                    available_at: at(2029),
                },
                capacities: vec![],
                opening_reservations: vec![],
            },
            &f.bases,
            &f.currencies,
            &f.quantities,
        )
        .unwrap()
}

fn step(
    env: &mut AnnualEnvironment<u32>,
    ctl: &KernelCtl<'_>,
    year: i32,
    reports: &[&CashReport],
) -> Result<Transition, StepError<fforest_growth::projection::ProjectionError>> {
    let survival = forest::survival();
    env.step_with_commerce(
        ctl,
        &Idle,
        forest::request(year, &survival),
        CommercialStepInput {
            cash_reports: reports,
        },
        forest::allow,
        forest::terms,
        |slab, clock, stands, _| forest::observe(slab, clock, stands),
    )
}

fn terms(f: &Fixture, name: &str) -> ContractTerms {
    ContractTerms {
        contract: ContractId::new(name).unwrap(),
        world: forest::context("north", 2029).world,
        form: SaleForm::LumpSumStanding,
        price: ContractPrice::LumpSum {
            amount: f.minor(100_000),
        },
        payment: PaymentTerms {
            net_days: 0,
            holdback: Ratio::ZERO,
        },
        valid_from: at(2029),
        valid_until: at(2033),
        available_at: at(2029),
        evidence: cash_fixture::proof(221),
    }
}

fn event(name: &str, index: usize, year: i32, action: ContractAction) -> ContractEvent {
    ContractEvent {
        id: occurrence(&format!("funding-{name}-event"), index),
        source_id: occurrence(&format!("funding-{name}-source"), index),
        at: at(year),
        available_at: at(year),
        evidence: cash_fixture::proof(222),
        action,
    }
}

fn replay(f: &Fixture, terms: &ContractTerms, events: &[ContractEvent], year: i32) -> CashReport {
    replay_contract_cash(
        &CashReplayRequest {
            terms,
            events,
            through: at(year),
            as_of: at(year),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

fn advance_history(f: &Fixture) -> Vec<ContractEvent> {
    vec![
        event(
            "advance",
            0,
            2029,
            ContractAction::Advance {
                cash: f.minor(10_000),
            },
        ),
        event(
            "advance",
            1,
            2029,
            ContractAction::IssueInvoice {
                invoice: occurrence("funding-invoice", 0),
                basis: InvoiceBasis::Closing { at: at(2029) },
                advance_offset: f.minor(0),
            },
        ),
        event(
            "advance",
            2,
            2029,
            ContractAction::Recognize {
                invoice: occurrence("funding-invoice", 0),
                amount: f.minor(20_000),
            },
        ),
    ]
}

fn assert_unchanged(env: &AnnualEnvironment<u32>, before: Digest32) {
    assert_eq!(env.checkpoint().unwrap().digest(), before);
}

#[test]
fn funded_history_extends_without_recashing_and_survives_clone_and_restore() {
    let f = Fixture::new();
    let terms = terms(&f, "advance-history");
    let mut events = advance_history(&f);
    let first = replay(&f, &terms, &events, 2029);
    let mut env = environment(&f);
    assert_eq!(env.commerce().unwrap().funded_reports().count(), 0);
    step(&mut env, &ctl(2029), 2029, &[&first]).unwrap();
    assert_eq!(env.commerce().unwrap().balance().mantissa, 10_000);
    let checkpoint = env.checkpoint().unwrap();
    let mut cloned = env.clone();
    events.push(event(
        "advance",
        3,
        2030,
        ContractAction::Recognize {
            invoice: occurrence("funding-invoice", 0),
            amount: f.minor(10_000),
        },
    ));
    let later = replay(&f, &terms, &events, 2030);
    assert_eq!(first.receipts(), later.receipts());
    step(&mut env, &ctl(2030), 2030, &[&later]).unwrap();
    step(&mut cloned, &ctl(2030), 2030, &[&later]).unwrap();
    let ending = env.checkpoint().unwrap().digest();
    assert_eq!(cloned.checkpoint().unwrap().digest(), ending);
    assert_eq!(env.commerce().unwrap().balance().mantissa, 10_000);
    assert_eq!(env.commerce().unwrap().credited_receipts().count(), 1);
    assert_eq!(env.commerce().unwrap().funded_reports().count(), 1);
    assert_eq!(
        env.commerce()
            .unwrap()
            .funded_reports()
            .next()
            .unwrap()
            .digest(),
        later.digest()
    );
    env.restore(&Idle, &checkpoint).unwrap();
    assert_eq!(
        env.commerce()
            .unwrap()
            .funded_reports()
            .next()
            .unwrap()
            .digest(),
        first.digest()
    );
    step(&mut env, &ctl(2030), 2030, &[&later]).unwrap();
    assert_eq!(env.checkpoint().unwrap().digest(), ending);
}

#[test]
fn an_advance_cannot_reprice_or_change_payment_terms_after_funding_a_decision() {
    let f = Fixture::new();
    let original = terms(&f, "advance-history");
    let events = advance_history(&f);
    let first = replay(&f, &original, &events, 2029);
    for price in [false, true] {
        let mut changed = original.clone();
        if price {
            changed.price = ContractPrice::LumpSum {
                amount: f.minor(200_000),
            };
        } else {
            changed.payment.net_days = 30;
        }
        let later = replay(&f, &changed, &events, 2030);
        assert_eq!(first.receipts(), later.receipts());
        let mut env = environment(&f);
        step(&mut env, &ctl(2029), 2029, &[&first]).unwrap();
        let before = env.checkpoint().unwrap().digest();
        assert_eq!(
            step(&mut env, &ctl(2030), 2030, &[&later])
                .unwrap_err()
                .code(),
            Some(RefusalCode(214))
        );
        assert_unchanged(&env, before);
    }
}

#[test]
fn keeping_the_cash_receipt_cannot_hide_deleted_or_rewritten_noncash_history() {
    let f = Fixture::new();
    let terms = terms(&f, "advance-history");
    let events = advance_history(&f);
    let first = replay(&f, &terms, &events, 2029);
    for omit in [false, true] {
        let mut changed = events.clone();
        if omit {
            changed.pop();
        } else {
            let ContractAction::Recognize { amount, .. } = &mut changed[2].action else {
                panic!("recognition expected")
            };
            amount.mantissa += 1;
        }
        let later = replay(&f, &terms, &changed, 2030);
        assert_eq!(first.receipts(), later.receipts());
        let mut env = environment(&f);
        step(&mut env, &ctl(2029), 2029, &[&first]).unwrap();
        let before = env.checkpoint().unwrap().digest();
        assert_eq!(
            step(&mut env, &ctl(2030), 2030, &[&later])
                .unwrap_err()
                .code(),
            Some(RefusalCode(214))
        );
        assert_unchanged(&env, before);
    }
}

#[test]
fn payment_before_the_first_advance_already_binds_original_terms_and_history() {
    let f = Fixture::new();
    let original = terms(&f, "payment-before-advance");
    let invoice = occurrence("payment-first-invoice", 0);
    let mut events = vec![
        event(
            "payment-first",
            0,
            2029,
            ContractAction::IssueInvoice {
                invoice,
                basis: InvoiceBasis::Closing { at: at(2029) },
                advance_offset: f.minor(0),
            },
        ),
        event(
            "payment-first",
            1,
            2029,
            ContractAction::Payment {
                invoice,
                principal: f.minor(100_000),
                holdback_release: f.minor(0),
            },
        ),
    ];
    let first = replay(&f, &original, &events, 2029);
    assert!(
        first
            .receipts()
            .iter()
            .all(|r| r.kind() == CashReceiptKind::InvoicePayment)
    );
    let mut env = environment(&f);
    step(&mut env, &ctl(2029), 2029, &[&first]).unwrap();
    assert_eq!(
        env.commerce()
            .unwrap()
            .funded_reports()
            .next()
            .unwrap()
            .digest(),
        first.digest()
    );
    let before = env.checkpoint().unwrap().digest();
    events.push(event(
        "payment-first",
        2,
        2030,
        ContractAction::Advance {
            cash: f.minor(50_000),
        },
    ));
    let mut changed = original.clone();
    changed.price = ContractPrice::LumpSum {
        amount: f.minor(200_000),
    };
    let repriced = replay(&f, &changed, &events, 2030);
    assert_eq!(first.receipts()[0], repriced.receipts()[0]);
    assert_eq!(repriced.receipts()[1].kind(), CashReceiptKind::Advance);
    assert_eq!(
        step(&mut env, &ctl(2030), 2030, &[&repriced])
            .unwrap_err()
            .code(),
        Some(RefusalCode(214))
    );
    assert_unchanged(&env, before);
    let valid = replay(&f, &original, &events, 2030);
    step(&mut env, &ctl(2030), 2030, &[&valid]).unwrap();
    assert_eq!(env.commerce().unwrap().balance().mantissa, 150_000);
    assert_eq!(env.commerce().unwrap().credited_receipts().count(), 2);
    assert_eq!(env.commerce().unwrap().funded_reports().count(), 1);
}

#[test]
fn funding_retention_and_prefix_comparison_are_metered_before_atomic_publication() {
    let f = Fixture::new();
    let terms = terms(&f, "advance-history");
    let events = advance_history(&f);
    let first = replay(&f, &terms, &events, 2029);
    let later = replay(&f, &terms, &events, 2030);
    let mut env = environment(&f);
    let before = env.checkpoint().unwrap().digest();
    let retained = (first.inputs_p8().len() + first.p8_bytes().len()) as u64;
    let mut limited = ctl(2029);
    limited.budget.solver_iters = retained - 1;
    assert!(matches!(
        step(&mut env, &limited, 2029, &[&first])
            .unwrap_err()
            .failure,
        StepFailure::Stopped(KernelStop::BudgetExhausted { .. })
    ));
    assert_unchanged(&env, before);
    assert_eq!(env.commerce().unwrap().funded_reports().count(), 0);
    step(&mut env, &ctl(2029), 2029, &[&first]).unwrap();
    let before = env.checkpoint().unwrap().digest();
    let compared = 2 * (first.inputs_p8().len() + later.inputs_p8().len()) as u64
        + (first.receipts().len() + later.receipts().len()) as u64;
    let mut limited = ctl(2030);
    // The inherited state and incoming receipt scan fit. The complete prefix
    // comparison does not, so no updated cache or transition may publish.
    limited.budget.solver_iters = retained + 3 + 3 + compared - 1;
    assert!(matches!(
        step(&mut env, &limited, 2030, &[&later])
            .unwrap_err()
            .failure,
        StepFailure::Stopped(KernelStop::BudgetExhausted { .. })
    ));
    assert_unchanged(&env, before);
    assert_eq!(
        env.commerce()
            .unwrap()
            .funded_reports()
            .next()
            .unwrap()
            .digest(),
        first.digest()
    );
}

#[test]
fn cumulative_funding_inputs_and_results_have_one_aggregate_byte_ceiling() {
    let f = Fixture::new();
    let mut reports = Vec::new();
    let mut retained = 0;
    for contract in 0..MAX_COMMERCIAL_CAPACITIES {
        let name = format!("funding-byte-cap-{contract}");
        let terms = terms(&f, &name);
        let events: Vec<_> = (0..512)
            .map(|index| {
                event(
                    &name,
                    index,
                    2029,
                    ContractAction::Advance { cash: f.minor(1) },
                )
            })
            .collect();
        let report = replay(&f, &terms, &events, 2029);
        let bytes = report.inputs_p8().len() + report.p8_bytes().len();
        assert!(bytes < MAX_COMMERCIAL_BYTES);
        retained += bytes;
        reports.push(report);
        if retained > MAX_COMMERCIAL_BYTES {
            break;
        }
    }
    assert!(retained > MAX_COMMERCIAL_BYTES);
    let rejected = reports.pop().unwrap();
    assert!(!reports.is_empty());
    assert!(reports.iter().map(|r| r.p8_bytes().len()).sum::<usize>() < MAX_COMMERCIAL_BYTES);
    let accepted: Vec<_> = reports.iter().collect();
    let mut env = environment(&f);
    step(&mut env, &ctl(2029), 2029, &accepted).unwrap();
    let before = env.checkpoint().unwrap().digest();
    let failure = step(&mut env, &ctl(2030), 2030, &[&rejected]).unwrap_err();
    assert!(matches!(
        failure.failure,
        StepFailure::Infeasible { code: RefusalCode(624), detail }
            if detail == "retained funding reports exceed byte ceiling"
    ));
    assert_unchanged(&env, before);
    assert_eq!(
        env.commerce().unwrap().funded_reports().count(),
        reports.len()
    );
    assert_eq!(
        env.commerce().unwrap().balance().mantissa,
        (reports.len() * 512) as i128
    );
}

#[test]
fn final_scoring_cannot_reprice_the_same_advance_that_funded_actual_operations() {
    let run = AdvanceRun::new(AdvanceOptions::default());
    let mut changed = run.terms.clone();
    let ContractPrice::Measured { amount, .. } = &mut changed.price else {
        panic!("delivered measured price")
    };
    amount.mantissa *= 2;
    let repriced = reconcile_delivery_contract(
        &DeliveryInvoicingRequest {
            custody: &run.run.base.custody,
            terms: &changed,
            outlet: &NodeRef::new("mill").unwrap(),
            outlet_evidence: &advance_fixture::proof(),
            prior_events: &run.source_events,
            invoices: &[],
            through: at(2031),
            as_of: at(2031),
        },
        &run.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(
        repriced.cash_report().receipts(),
        run.run.base.cash[0].receipts()
    );
    let contracts = [EpisodeContract {
        invoicing: &repriced,
        cash: repriced.cash_report(),
    }];
    run.with_requests(|source, _| {
        let altered = OperatingCashRequest {
            contracts: &contracts,
            ..source.clone()
        };
        let market = &run.run.base.market;
        let error = evaluate_operating_cash(
            &continued_fixture::report_ctl(2031),
            &altered,
            &market.bases,
            &market.currencies,
            &market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
        assert_eq!(error.code().0, 214);
    });
    assert_eq!(
        run.run.source.commerce().unwrap().funded_reports().count(),
        1
    );
    assert_eq!(run.run.tail.commerce().unwrap().funded_reports().count(), 1);
    assert!(run.evaluate(false).unwrap().total().is_some());
}
