#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;

use fforest_core::{
    canonical::{self, Canonical},
    ids::{Digest32, EvidenceRef, NodeRef},
    kernelctl::{CancelProbe, DeterminismClass, KernelStop},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    units::{EvidenceClass, Ratio},
};
use fforest_gym::{
    env::PlantByStatus,
    score::{episode::*, pair_enclosures},
};
use fforest_market::{
    contracts::*,
    value::dcf::ValueCoverage,
    woodflow::{DeliveryInvoicingRequest, harvest_bucking::buck_harvest, invoice_deliveries},
};
use fixture::{Run, at, control, day, evidence, id};
use std::cell::Cell;

fn evaluate(
    run: &Run,
    request: &OperatingCashRequest<'_, fforest_gym::policy::PolicyState>,
) -> Result<OperatingCashReport, EpisodeCashError> {
    evaluate_operating_cash(
        &control(),
        request,
        &run.market.bases,
        &run.market.currencies,
        &run.market.units,
        DEFAULT_WORK_LIMIT,
    )
}
fn payment(run: &Run, when: i64) -> ContractEvent {
    ContractEvent {
        id: id(58),
        source_id: id(59),
        at: day(when),
        available_at: day(when),
        evidence: ContractEvidence {
            source: EvidenceRef { digest: id(59) },
            class: EvidenceClass::Assumed,
        },
        action: ContractAction::Payment {
            invoice: id(56),
            principal: run.market.money(16_000_000),
            holdback_release: run.market.money(0),
        },
    }
}
fn replay(run: &Run, terms: &ContractTerms, events: &[ContractEvent]) -> CashReport {
    replay_contract_cash(
        &CashReplayRequest {
            terms,
            events,
            through: at(2031),
            as_of: at(2031),
        },
        &ContractContext {
            products: Some(&run.market.products),
            quantities: &run.market.units,
            money_bases: &run.market.bases,
            currency_units: &run.market.currencies,
        },
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

#[test]
fn checked_policy_physical_receipts_and_explicit_payments_produce_known_operating_cash() {
    let run = Run::new(true, true, 61, Ratio::ZERO);
    let before = run.environment.checkpoint().unwrap().digest();
    let report = run.evaluate().unwrap();
    assert_eq!(report.operating_enclosure().lower.mantissa, 15_230_000);
    assert_eq!(
        report.operating_enclosure().lower,
        report.operating_enclosure().upper
    );
    assert_eq!(report.policy(), run.policy.digest());
    assert_eq!(report.environment(), run.environment.binding());
    assert_eq!(report.trace_root(), run.environment.trace_root());
    assert_eq!(run.harvests[0].harvest().summary.removed_tpa, 80.0);
    assert_eq!(
        run.ingresses[0].commercial_quantity().fraction(),
        &WideFrac::integer(3200)
    );
    assert_eq!(run.cash[0].totals().actual_cash.mantissa, 16_000_000);
    assert_eq!(run.environment.checkpoint().unwrap().digest(), before);
    assert!(matches!(
        report.valuation().coverage(),
        ValueCoverage::PartialValue { .. }
    ));
    assert_eq!(report.cash().lines().len(), 6); // payment + three intents + two carries

    // A truncated trace must leave both the physical state and the next
    // complete evaluation intact.
    run.with_request(|request| {
        let short = OperatingCashRequest {
            steps: &request.steps[..1],
            ..request.clone()
        };
        assert!(evaluate(&run, &short).is_err());
    });
    assert_eq!(run.environment.checkpoint().unwrap().digest(), before);
    assert_eq!(run.evaluate().unwrap().p8_bytes(), report.p8_bytes());
}

#[test]
fn invoices_due_dates_and_unpaid_receivables_never_become_cash() {
    let run = Run::new(true, false, 61, Ratio::ZERO);
    assert_eq!(run.cash[0].totals().invoiced_gross.mantissa, 16_000_000);
    assert_eq!(run.cash[0].totals().actual_cash.mantissa, 0);
    let report = run.evaluate().unwrap();
    assert_eq!(report.operating_enclosure().lower.mantissa, -770_000);
    assert_eq!(report.terminal_inventory().receivables.len(), 1);
    assert_eq!(
        report.terminal_inventory().receivables[0]
            .open_principal
            .mantissa,
        16_000_000
    );
    assert_eq!(report.terminal_inventory().receivables[0].due_at, day(61));
}

#[test]
fn hold_episode_keeps_zero_receipt_provenance_and_unvalued_forest() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let report = run.evaluate().unwrap();
    assert_eq!(report.operating_enclosure().lower.mantissa, -70_000);
    assert_eq!(report.terminal_inventory().stands[0].trees_per_acre, 81.0);
    assert!(report.terminal_inventory().unsold_wood.is_empty());
    assert!(report.cash().merge_proof().is_some());
    assert!(
        matches!(report.valuation().coverage(), ValueCoverage::PartialValue { unvalued_rights } if unvalued_rights == &run.endpoint.rights)
    );
}

#[test]
fn terminal_inventory_retains_surviving_trees_unsold_wood_and_regeneration_record() {
    let run = Run::new(true, true, 61, Ratio::ZERO);
    let report = run.evaluate().unwrap();
    let inventory = report.terminal_inventory();
    assert!((inventory.stands[0].trees_per_acre - 376.2).abs() < 0.0001);
    assert_eq!(inventory.unsold_wood.len(), 1);
    assert_eq!(
        inventory.unsold_wood[0].quantity.fraction(),
        &WideFrac::integer(1600)
    );
    assert_eq!(
        inventory.forest,
        Digest32(run.environment.slab().digest().0)
    );
    assert!(matches!(
        inventory.regeneration[0].status,
        PlantByStatus::Satisfied { .. }
    ));
    assert!(inventory.receivables.is_empty());
    assert_eq!(inventory.at, at(2031));
    // The standing stock and unsold selected lot were not silently liquidated.
    assert_eq!(report.operating_enclosure().lower.mantissa, 15_230_000);
}

#[test]
fn incomplete_delivery_invoicing_stays_explicit_unbilled_inventory() {
    let run = Run::new(true, false, 61, Ratio::ZERO);
    run.with_request(|r| {
        let request = OperatingCashRequest {
            contracts: &[],
            ..r.clone()
        };
        let report = evaluate(&run, &request).unwrap();
        assert_eq!(
            report.terminal_inventory().uninvoiced_deliveries,
            vec![id(51)]
        );
        assert_eq!(report.operating_enclosure().lower.mantissa, -770_000);
    });
}

#[test]
fn delayed_actual_settlement_changes_pv_and_both_outward_ends_cover_the_independent_oracle() {
    let early = Run::new(true, true, 1, Ratio::new(1, 20).unwrap());
    let late = Run::new(true, true, 366, Ratio::new(1, 20).unwrap());
    let a = early.evaluate().unwrap();
    let b = late.evaluate().unwrap();
    assert!(a.operating_enclosure().lower.mantissa > b.operating_enclosure().upper.mantissa);
    for (day, report) in [(1.0, &a), (366.0, &b)] {
        // Independent binary64 check with a full-cent allowance: all production
        // discount work remains exact/outward in core and is tested separately.
        let expected = 16_000_000.0 / 1.05_f64.powf(day / 365.0)
            - 700_000.0
            - 35_000.0 / 1.05
            - 35_000.0 / 1.05_f64.powi(2);
        assert!(report.operating_enclosure().lower.mantissa as f64 <= expected + 1e-6);
        assert!(report.operating_enclosure().upper.mantissa as f64 >= expected - 1e-6);
        assert!(
            report.operating_enclosure().upper.mantissa
                - report.operating_enclosure().lower.mantissa
                <= 1
        );
    }
}

#[test]
fn complete_trace_is_required_and_cannot_be_transplanted_or_reordered() {
    let cut = Run::new(true, true, 61, Ratio::ZERO);
    let hold = Run::new(false, false, 61, Ratio::ZERO);
    cut.with_request(|r| {
        for steps in [
            vec![&cut.steps[1]],
            vec![&cut.steps[1], &cut.steps[0]],
            vec![&cut.steps[0], &cut.steps[0]],
            hold.steps.iter().collect(),
        ] {
            let e = evaluate(
                &cut,
                &OperatingCashRequest {
                    steps: &steps,
                    ..r.clone()
                },
            )
            .unwrap_err();
            // Omitting/reordering the first step can also invalidate the
            // endpoint's valuation-at-opening admission before trace replay.
            assert!(matches!(e.code().0, 108 | 612));
        }
    });
}

#[test]
fn omitted_duplicate_or_foreign_bucking_receipts_refuse_without_touching_any_state() {
    let run = Run::new(true, true, 61, Ratio::ZERO);
    let before = (
        run.environment.checkpoint().unwrap().digest(),
        run.custody.digest().unwrap(),
        run.cash[0].digest(),
    );
    let mut foreign_slab = fixture::market::slab(vec![fixture::market::tree(1, 50.)]);
    let prepared = fixture::market::prepare(
        &foreign_slab,
        fforest_growth::harvest::HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
    );
    let profiles = run.market.batch(&prepared);
    let foreign = buck_harvest(
        &mut foreign_slab,
        prepared,
        &fixture::market::context(),
        profiles,
        &run.market.products,
        &run.market.economics(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    run.with_request(|r| {
        assert!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    harvests: &[],
                    ..r.clone()
                }
            )
            .is_err()
        );
        let twice = [
            EpisodeHarvest {
                bucking: &run.harvests[0],
                ingress: &run.ingresses[0],
            },
            EpisodeHarvest {
                bucking: &run.harvests[0],
                ingress: &run.ingresses[0],
            },
        ];
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    harvests: &twice,
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            214
        );
        let wrong = [EpisodeHarvest {
            bucking: &foreign,
            ingress: &run.ingresses[0],
        }];
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    harvests: &wrong,
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            214
        );
    });
    assert_eq!(
        (
            run.environment.checkpoint().unwrap().digest(),
            run.custody.digest().unwrap(),
            run.cash[0].digest()
        ),
        before
    );
}

#[test]
fn one_contract_and_one_economic_delivery_cannot_be_counted_twice() {
    let run = Run::new(true, true, 61, Ratio::ZERO);
    run.with_request(|r| {
        let contracts = [
            EpisodeContract {
                invoicing: &run.invoicing[0],
                cash: &run.cash[0],
            },
            EpisodeContract {
                invoicing: &run.invoicing[0],
                cash: &run.cash[0],
            },
        ];
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    contracts: &contracts,
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            214
        );
    });
}

#[test]
fn every_applied_intent_and_annual_carry_interval_needs_its_explicit_cost() {
    let run = Run::new(true, true, 61, Ratio::ZERO);
    run.with_request(|r| {
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    action_expenses: &run.expenses[1..],
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            218
        );
        let mut costs = run.expenses.clone();
        costs.push(costs[0].clone());
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    action_expenses: &costs,
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            218
        );
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    carry: EpisodeCarry::Included(&run.carry[1..]),
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            218
        );
        let mut costs = run.expenses.clone();
        costs[0].amount.mantissa = -1;
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    action_expenses: &costs,
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            115
        );
    });
}

#[test]
fn changed_invoice_document_or_frozen_terms_cannot_be_laundered_through_later_payment() {
    for change in 0..3 {
        let mut run = Run::new(true, true, 61, Ratio::ZERO);
        let mut terms = run.terms.clone().unwrap();
        let mut events = run.invoice_events.clone();
        match change {
            0 => events[0].evidence.source.digest = id(201),
            1 => terms.evidence.source.digest = id(202),
            _ => terms.valid_until = at(2031).checked_add_days(1).unwrap(),
        }
        events.push(payment(&run, 61));
        run.cash[0] = replay(&run, &terms, &events);
        assert_eq!(run.evaluate().unwrap_err().code().0, 214);
    }
}

#[test]
fn invoice_proof_known_after_report_time_is_not_rescued_by_an_earlier_cash_replay() {
    let mut run = Run::new(true, true, 61, Ratio::ZERO);
    let later = invoice_deliveries(
        &DeliveryInvoicingRequest {
            custody: &run.custody,
            terms: run.terms.as_ref().unwrap(),
            outlet: &NodeRef::new("mill").unwrap(),
            outlet_evidence: &ContractEvidence {
                source: EvidenceRef { digest: id(55) },
                class: EvidenceClass::Assumed,
            },
            prior_events: &[],
            invoices: &[fforest_market::woodflow::DeliveryInvoiceInstruction {
                delivery_event: id(51),
                invoice: id(56),
                event: id(57),
                issued_at: day(1),
                available_at: day(1),
                advance_offset: run.market.money(0),
                evidence: ContractEvidence {
                    source: EvidenceRef { digest: id(57) },
                    class: EvidenceClass::Assumed,
                },
            }],
            through: at(2031),
            as_of: at(2031).checked_add_days(1).unwrap(),
        },
        &ContractContext {
            products: Some(&run.market.products),
            quantities: &run.market.units,
            money_bases: &run.market.bases,
            currency_units: &run.market.currencies,
        },
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    run.invoicing[0] = later;
    assert_eq!(run.evaluate().unwrap_err().code().0, 214);
}

#[test]
fn future_costs_changed_money_coordinates_and_late_endpoint_declarations_refuse() {
    let run = Run::new(true, true, 61, Ratio::ZERO);
    run.with_request(|r| {
        let mut expenses = run.expenses.clone();
        expenses[0].available_at = at(2032);
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    action_expenses: &expenses,
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            108
        );
        let mut endpoint = run.endpoint.clone();
        endpoint.available_at = day(1);
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    endpoint: &endpoint,
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            108
        );
        let mut endpoint = run.endpoint.clone();
        endpoint.rounding.scale = 3;
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    endpoint: &endpoint,
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            115
        );
        let mut expenses = run.expenses.clone();
        expenses[0].amount.unit.code = "EUR".into();
        assert_eq!(
            evaluate(
                &run,
                &OperatingCashRequest {
                    action_expenses: &expenses,
                    ..r.clone()
                }
            )
            .unwrap_err()
            .code()
            .0,
            115
        );
    });
}

struct AtPoll {
    count: Cell<u32>,
    stop: u32,
}
impl CancelProbe for AtPoll {
    fn requested(&self) -> bool {
        let n = self.count.get() + 1;
        self.count.set(n);
        n == self.stop
    }
}
#[test]
fn shared_budget_and_every_cancellation_poll_return_no_partial_report_or_mutation() {
    let run = Run::new(true, true, 61, Ratio::ZERO);
    let before = run.environment.checkpoint().unwrap().digest();
    run.with_request(|r| {
        let mut short = control();
        short.budget.solver_iters = 0;
        assert!(matches!(
            evaluate_operating_cash(
                &short,
                r,
                &run.market.bases,
                &run.market.currencies,
                &run.market.units,
                DEFAULT_WORK_LIMIT
            ),
            Err(EpisodeCashError::Stopped(
                KernelStop::BudgetExhausted { .. }
            ))
        ));
        let probe = AtPoll {
            count: Cell::new(0),
            stop: u32::MAX,
        };
        let mut ctl = control();
        ctl.cancel = &probe;
        evaluate_operating_cash(
            &ctl,
            r,
            &run.market.bases,
            &run.market.currencies,
            &run.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        for stop in 1..=probe.count.get() {
            let probe = AtPoll {
                count: Cell::new(0),
                stop,
            };
            let mut ctl = control();
            ctl.cancel = &probe;
            assert!(matches!(
                evaluate_operating_cash(
                    &ctl,
                    r,
                    &run.market.bases,
                    &run.market.currencies,
                    &run.market.units,
                    DEFAULT_WORK_LIMIT
                ),
                Err(EpisodeCashError::Stopped(KernelStop::Cancelled { .. }))
            ));
        }
    });
    assert_eq!(run.environment.checkpoint().unwrap().digest(), before);
}

#[test]
fn score_enclosures_keep_common_coordinates_and_replay_bytes_are_canonical() {
    let cut = Run::new(true, true, 61, Ratio::ZERO);
    let hold = Run::new(false, false, 61, Ratio::ZERO);
    let a = cut.evaluate().unwrap();
    let b = hold.evaluate().unwrap();
    assert_eq!(a.coordinate(), b.coordinate());
    let pair = pair_enclosures(
        a.operating_enclosure(),
        b.operating_enclosure(),
        &cut.market.bases,
        &cut.market.currencies,
    )
    .unwrap();
    assert_eq!(pair.lower.mantissa, 15_300_000);
    assert_eq!(pair.upper, pair.lower);
    assert_eq!(a.p8_bytes(), cut.evaluate().unwrap().p8_bytes());
    assert_eq!(
        canonical::encode(&canonical::decode(a.p8_bytes()).unwrap()).unwrap(),
        a.p8_bytes()
    );
}

#[test]
fn carry_exclusion_requires_an_explicit_opening_declaration() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let source = evidence(99);
    run.with_request(|r| {
        let no_carry = OperatingCashRequest {
            carry: EpisodeCarry::Excluded {
                source: &source,
                available_at: day(0),
            },
            ..r.clone()
        };
        let report = evaluate(&run, &no_carry).unwrap();
        assert_eq!(report.operating_enclosure().lower.mantissa, 0);
        assert!(report.cash().merge_proof().is_some());
        assert!(matches!(
            report.valuation().coverage(),
            ValueCoverage::PartialValue { .. }
        ));
        let late = OperatingCashRequest {
            carry: EpisodeCarry::Excluded {
                source: &source,
                available_at: day(1),
            },
            ..r.clone()
        };
        assert_eq!(evaluate(&run, &late).unwrap_err().code().0, 108);
    });
}

#[test]
fn native_terminal_summaries_refuse_exact_and_bitwise_portable_report_guarantees() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let before = run.environment.checkpoint().unwrap().digest();
    run.with_request(|request| {
        for required in [DeterminismClass::Exact, DeterminismClass::BitwisePortable] {
            let mut ctl = control();
            ctl.determinism = required;
            // Refuse the unsupported claim before reserving any episode work.
            ctl.budget.solver_iters = 0;
            let error = evaluate_operating_cash(
                &ctl,
                request,
                &run.market.bases,
                &run.market.currencies,
                &run.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap_err();
            assert!(matches!(
                error,
                EpisodeCashError::Invalid {
                    code: fforest_core::refusal::RefusalCode(612),
                    field: "episode.determinism",
                    ..
                }
            ));
        }
    });
    let report = run.evaluate().unwrap();
    assert_eq!(report.determinism(), DeterminismClass::DeterministicPerIsa);
    assert_eq!(
        canonical::decode(report.p8_bytes())
            .unwrap()
            .get("determinism"),
        Some(&EPISODE_DETERMINISM.to_value())
    );
    assert_eq!(run.environment.checkpoint().unwrap().digest(), before);
}
