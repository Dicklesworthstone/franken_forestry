#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;

use fforest_core::{
    ids::{ContractId, EvidenceRef, NodeRef},
    kernelctl::KernelCtl,
    money::wide::DEFAULT_WORK_LIMIT,
    units::{EvidenceClass, Ratio},
};
use fforest_growth::{
    cycle::{CycleClock, DatedStepContext},
    state::{PackedOrigin, TreeOrigin, WorldTreeSlab},
};
use fforest_gym::{
    env::{requirements::*, *},
    policy::PolicyState,
    score::{continuation::*, episode::*, terminal::*},
    wire::{SitePrepKind, WastePolicy},
};
use fforest_market::{contracts::*, value::dcf::CarryTreatment, woodflow::*};
use fixture::{Run, at, control, day, evidence, forest, id, market};

fn haul_proof(n: u8) -> HaulEvidence {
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

/// The shared cut fixture intentionally leaves one unsold lot. For these
/// tests, actually deliver, invoice and settle every selected commercial lot
/// so outstanding regeneration alone can withhold a compliance-qualified total.
fn settle_all_lots(run: &mut Run) {
    if run.ingresses.is_empty() {
        return;
    }
    assert_eq!(run.ingresses.len(), 1);
    let ingress = &run.ingresses[0];
    let world = run.endpoint.basis.world.clone();
    let delivery_events = ingress
        .lots()
        .iter()
        .enumerate()
        .map(|(index, lot)| {
            let n = 200 + u8::try_from(index).unwrap() * 10;
            CustodyEvent {
                id: id(n),
                world: world.clone(),
                at: day(1),
                available_at: day(1),
                evidence: haul_proof(n),
                action: CustodyAction::AcceptedDelivery {
                    lot: lot.lot(),
                    route: CustodyRoute {
                        digest: id(n + 1),
                        from: NodeRef::new("landing").unwrap(),
                        to: NodeRef::new(lot.destination().outlet.as_str()).unwrap(),
                        evidence: haul_proof(n + 1),
                    },
                    acceptance: haul_proof(n + 2),
                },
            }
        })
        .collect();
    run.custody = replay_custody(
        ingress.state(),
        &CustodyBatch {
            world: world.clone(),
            through: at(2031),
            as_of: at(2031),
            events: delivery_events,
        },
        &run.market.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
    .into_next_state();
    assert!(run.custody.active_lots().is_empty());
    let ctx = ContractContext {
        products: Some(&run.market.products),
        quantities: &run.market.units,
        money_bases: &run.market.bases,
        currency_units: &run.market.currencies,
    };
    run.invoicing.clear();
    run.cash.clear();
    for (index, lot) in ingress.lots().iter().enumerate() {
        let n = 200 + u8::try_from(index).unwrap() * 10;
        let terms = ContractTerms {
            contract: ContractId::new(format!("guarded-sale-{index}")).unwrap(),
            world: world.clone(),
            form: SaleForm::Delivered,
            price: ContractPrice::Measured {
                product: lot.destination().product,
                amount: run.market.money(10_000),
                per: run.market.quantity(1),
            },
            payment: PaymentTerms {
                net_days: 60,
                holdback: Ratio::ZERO,
            },
            valid_from: day(0),
            valid_until: at(2031),
            available_at: day(0),
            evidence: contract_proof(n + 3),
        };
        let billed = invoice_deliveries(
            &DeliveryInvoicingRequest {
                custody: &run.custody,
                terms: &terms,
                outlet: &NodeRef::new(lot.destination().outlet.as_str()).unwrap(),
                outlet_evidence: &contract_proof(n + 3),
                prior_events: &[],
                invoices: &[DeliveryInvoiceInstruction {
                    delivery_event: id(n),
                    invoice: id(n + 4),
                    event: id(n + 5),
                    issued_at: day(1),
                    available_at: day(1),
                    advance_offset: run.market.money(0),
                    evidence: contract_proof(n + 6),
                }],
                through: at(2031),
                as_of: at(2031),
            },
            &ctx,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let mut events = billed.generated_events().to_vec();
        events.push(ContractEvent {
            id: id(n + 7),
            source_id: id(n + 8),
            at: day(61),
            available_at: day(61),
            evidence: contract_proof(n + 8),
            action: ContractAction::Payment {
                invoice: id(n + 4),
                principal: billed.cash_report().invoices()[0].open_principal().clone(),
                holdback_release: run.market.money(0),
            },
        });
        let paid = replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &events,
                through: at(2031),
                as_of: at(2031),
            },
            &ctx,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        run.invoicing.push(billed);
        run.cash.push(paid);
    }
}

/// Replay the existing physical/cash fixture through real guarded decisions.
/// Stock, cuts, bucking, custody and settlement remain the actual kernel
/// artifacts; only action-expense references follow the guarded step digests.
struct GuardedRun {
    cash: Run,
    environment: AnnualEnvironment<PolicyState>,
    rules: CheckedHarvestRequirements,
    steps: Vec<GuardedStep>,
    expenses: Vec<ActionExpense>,
}
impl GuardedRun {
    fn new(cut: bool, plant: bool, plant_by_days: u32) -> Self {
        let mut cash = Run::with_regeneration(cut, true, 61, Ratio::ZERO, plant, plant_by_days);
        settle_all_lots(&mut cash);
        let context = cash.steps[0].growth().stands()[0].opening().context.clone();
        let mut tree = market::tree(1, 100.0);
        tree.origin = PackedOrigin::new(TreeOrigin::Planted, 100).unwrap();
        let slab = WorldTreeSlab::new(vec![(context.list.clone(), vec![tree])]).unwrap();
        let clock = CycleClock::new(
            &slab,
            vec![DatedStepContext {
                context: context.clone(),
                on: forest::date(2029),
            }],
        )
        .unwrap();
        let mut environment = AnnualEnvironment::new(
            &cash.policy,
            slab,
            clock,
            forest::frame(2029, 30),
            EnvironmentSpec {
                source: id(42),
                mode: EnvMode::Discovery,
                horizon: forest::boundary(2031),
                stands: vec![StandSetup {
                    list: context.list.clone(),
                    rotation_age_y: 30,
                    site_prep: SitePrepKind::None,
                    retention_permille: 0,
                    thin_waste: WastePolicy::LeaveOnSite,
                    plant_by: Some(PlantByRule {
                        within_days: plant_by_days,
                        source: id(43),
                    }),
                }],
                limits: EnvLimits::default(),
            },
        )
        .unwrap();
        let rules = CheckedHarvestRequirements::freeze(
            HarvestRequirementSpec {
                source: id(180),
                available_at: at(2029),
                green_up_years: 3,
                annual_clearcut_limit: 1,
                adjacency: Some(vec![]),
                opening_history: Some(OpeningHarvestHistory {
                    source: id(181),
                    available_at: at(2029),
                    from_year: 2026,
                    through: forest::boundary(2029),
                    clearcuts: vec![],
                }),
                stands: vec![StandRequirement {
                    stand: context.list.stand,
                    minimum_residual_ba_permille: Some(0),
                    reforestation: ReforestationRule::PlantWithinDays(plant_by_days),
                }],
            },
            &environment,
        )
        .unwrap();
        let survival = forest::survival();
        let mut steps = Vec::new();
        for year in [2029, 2030] {
            let history: Vec<_> = steps.iter().collect();
            let mut ctl = forest::control(year, 1);
            ctl.budget.solver_iters = 100_000;
            let transition = environment
                .step_with_requirements(
                    &ctl,
                    &cash.policy,
                    forest::request(year, &survival),
                    RequirementContext {
                        rules: &rules,
                        history: &history,
                        exact_work_limit: DEFAULT_WORK_LIMIT,
                    },
                    forest::allow,
                    forest::terms,
                    forest::observe,
                )
                .unwrap();
            let GuardedTransition::Advanced(step) = transition else {
                panic!("expected guarded annual step");
            };
            steps.push(step);
        }
        assert_eq!(
            environment.slab().digest(),
            cash.environment.slab().digest()
        );
        assert_eq!(
            environment.clock().digest(),
            cash.environment.clock().digest()
        );
        for (raw, guarded) in cash.steps.iter().zip(&steps) {
            let original = raw.growth().stands()[0].harvest().map(|h| h.report());
            let actual = guarded.step().growth().stands()[0]
                .harvest()
                .map(|h| h.report());
            assert_eq!(original.map(|h| h.source), actual.map(|h| h.source));
            assert_eq!(original.map(|h| h.closing), actual.map(|h| h.closing));
        }
        let mut expenses = cash.expenses.clone();
        for expense in &mut expenses {
            let index = cash
                .steps
                .iter()
                .position(|step| step.digest() == expense.action.step)
                .unwrap();
            expense.action.step = steps[index].step().digest();
        }
        Self {
            cash,
            environment,
            rules,
            steps,
            expenses,
        }
    }

    fn with_request<T>(
        &self,
        run: impl FnOnce(&OperatingCashRequest<'_, PolicyState>, &[&GuardedStep]) -> T,
    ) -> T {
        let history: Vec<_> = self.steps.iter().collect();
        let steps: Vec<_> = self.steps.iter().map(GuardedStep::step).collect();
        self.cash.with_request(|request| {
            let joined = OperatingCashRequest {
                environment: &self.environment,
                steps: &steps,
                action_expenses: &self.expenses,
                ..request.clone()
            };
            run(&joined, &history)
        })
    }

    fn frozen(&self, reviewed: bool) -> FrozenEpisodeValuation {
        let context = self.cash.steps[0].growth().stands()[0]
            .opening()
            .context
            .clone();
        let mut ctl = control();
        ctl.now = at(2029);
        let spec = ContinuationSpec {
            header: ContinuationHeader {
                source: evidence(91),
                context: stand_continuation_context(&context, &[131]).unwrap(),
                known_at: at(2029),
                rate: self.cash.endpoint.rate.clone(),
                unit: self.cash.endpoint.basis.unit.clone(),
                scale: self.cash.endpoint.rounding.scale,
                basis: self.cash.endpoint.basis.money,
                carry: CarryTreatment::Included,
            },
            axes: vec![
                ContinuationAxis {
                    kind: AxisKind::ManagementAgeYears,
                    knots: [0, 2, 32, 40].map(|n| Ratio::new(n, 1).unwrap()).to_vec(),
                    direction: AxisDirection::Increasing,
                },
                ContinuationAxis {
                    kind: AxisKind::TreesPerAcre,
                    knots: [0, 81, 405, 500]
                        .map(|n| Ratio::new(n, 1).unwrap())
                        .to_vec(),
                    direction: AxisDirection::Increasing,
                },
            ],
            // Explicit synthetic continuation: cents = age * TPA * 100.
            corners: [0, 2, 32, 40]
                .into_iter()
                .flat_map(|age| {
                    [0, 81, 405, 500].map(|stock| self.cash.market.money(age * stock * 100))
                })
                .collect(),
            corner_kind: CornerKind::Exact,
            separable: true,
        };
        let margin = self.cash.market.money(0);
        let review = reviewed.then(|| ReviewedContinuationError {
            statement: spec.error_statement(&margin).unwrap(),
            artifact: id(92),
            max_abs_error: margin,
        });
        let table = FrozenContinuation::new(
            &ctl,
            spec,
            review,
            &self.cash.market.bases,
            &self.cash.market.currencies,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        FrozenEpisodeValuation::new(
            &ctl,
            self.cash.endpoint.clone(),
            CarryTreatment::Included,
            vec![StandContinuation {
                list: context.list.clone(),
                physical_context: context,
                supported_species: vec![131],
                rights: self.cash.endpoint.rights.clone(),
                table,
                regeneration_cost: Some(FrozenRegenerationCost {
                    amount: self.cash.market.money(200_000),
                    source: evidence(93),
                    known_at: at(2029),
                }),
            }],
            evidence(94),
            at(2029),
            &self.cash.market.bases,
            &self.cash.market.currencies,
        )
        .unwrap()
    }

    fn evaluate(
        &self,
        ctl: &KernelCtl<'_>,
        request: &OperatingCashRequest<'_, PolicyState>,
        history: &[&GuardedStep],
        frozen: &FrozenEpisodeValuation,
    ) -> Result<GuardedEpisodeValue, TerminalError> {
        evaluate_guarded_episode_value(
            ctl,
            request,
            frozen,
            &self.rules,
            history,
            &self.cash.market.bases,
            &self.cash.market.currencies,
            &self.cash.market.units,
            DEFAULT_WORK_LIMIT,
        )
    }
}

#[test]
fn compliant_hold_joins_the_same_history_and_keeps_the_known_money_answer() {
    let run = GuardedRun::new(false, false, 366);
    let frozen = run.frozen(true);
    let before = run.environment.checkpoint().unwrap().digest();
    run.with_request(|request, history| {
        let report = run.evaluate(&control(), request, history, &frozen).unwrap();
        assert!(report.requirements().is_compliant());
        let total = report.compliant_total().unwrap().enclosure();
        assert_eq!(
            (total.lower.mantissa, total.upper.mantissa),
            (189_200, 189_200)
        );
        assert_eq!(
            report.requirements().trace_root(),
            report.value().operating().trace_root()
        );
        assert_eq!(
            report.requirements().history(),
            request
                .steps
                .iter()
                .map(|step| step.digest())
                .collect::<Vec<_>>()
        );
        assert_eq!(report.remaining_budget(), report.value().remaining_budget());
    });
    assert_eq!(run.environment.checkpoint().unwrap().digest(), before);
}

#[test]
fn a_priced_future_duty_keeps_the_compliance_qualified_total_absent() {
    let run = GuardedRun::new(true, false, 2000);
    let frozen = run.frozen(true);
    run.with_request(|request, history| {
        let report = run.evaluate(&control(), request, history, &frozen).unwrap();
        assert!(report.value().total().is_some());
        assert_eq!(report.value().known_liability_pv().upper.mantissa, 200_000);
        assert!(report.value().obligations().iter().any(|d| d.outstanding));
        assert!(!report.requirements().is_compliant());
        assert!(report.requirements().findings().iter().any(|f| matches!(
            f.status,
            RequirementStatus::Indeterminate {
                reason: RequirementReason::OutstandingPlanting { .. }
            }
        )));
        assert!(report.compliant_total().is_none());
    });
}

#[test]
fn actual_timely_planting_allows_the_compliance_qualified_total() {
    let run = GuardedRun::new(true, true, 366);
    let frozen = run.frozen(true);
    run.with_request(|request, history| {
        let report = run.evaluate(&control(), request, history, &frozen).unwrap();
        assert!(report.requirements().is_compliant());
        assert!(report.value().obligations().iter().all(|d| !d.outstanding));
        assert_eq!(report.value().known_liability_pv().upper.mantissa, 0);
        assert!(report.compliant_total().is_some());
    });
}

#[test]
fn missing_reordered_or_mixed_guarded_history_refuses() {
    let run = GuardedRun::new(false, false, 366);
    let other = GuardedRun::new(true, true, 366);
    let frozen = run.frozen(true);
    run.with_request(|request, history| {
        for altered in [
            vec![],
            vec![history[1], history[0]],
            vec![history[0], &other.steps[1]],
        ] {
            assert_eq!(
                run.evaluate(&control(), request, &altered, &frozen)
                    .unwrap_err()
                    .code()
                    .0,
                612
            );
        }
    });
}

#[test]
fn raw_or_reordered_cash_receipts_cannot_borrow_a_valid_guarded_audit() {
    let run = GuardedRun::new(true, true, 366);
    let frozen = run.frozen(true);
    let raw: Vec<_> = run.cash.steps.iter().collect();
    run.with_request(|request, history| {
        let reversed: Vec<_> = request.steps.iter().rev().copied().collect();
        for steps in [&raw, &reversed] {
            let altered = OperatingCashRequest {
                steps,
                ..request.clone()
            };
            assert_eq!(
                run.evaluate(&control(), &altered, history, &frozen)
                    .unwrap_err()
                    .code()
                    .0,
                612
            );
        }
    });
}

#[test]
fn compliance_does_not_turn_missing_continuation_evidence_into_a_total() {
    let run = GuardedRun::new(false, false, 366);
    let frozen = run.frozen(false);
    run.with_request(|request, history| {
        let report = run.evaluate(&control(), request, history, &frozen).unwrap();
        assert!(report.requirements().is_compliant());
        assert!(report.value().total().is_none());
        assert!(report.compliant_total().is_none());
    });
}

#[test]
fn retrospective_reporting_keeps_the_actual_handoff_and_rejects_future_state() {
    let run = GuardedRun::new(false, false, 366);
    let frozen = run.frozen(true);
    run.with_request(|request, history| {
        let mut ctl = control();
        ctl.now = at(2032);
        let later = OperatingCashRequest {
            report_at: ctl.now,
            ..request.clone()
        };
        let report = run.evaluate(&ctl, &later, history, &frozen).unwrap();
        assert_eq!(report.requirements().at().at, at(2031));
        assert_eq!(report.value().operating().terminal_inventory().at, at(2031));
        assert_eq!(
            report.compliant_total().unwrap().enclosure().lower.mantissa,
            189_200
        );
        ctl.now = at(2030);
        assert_eq!(
            run.evaluate(&ctl, request, history, &frozen)
                .unwrap_err()
                .code()
                .0,
            108
        );
    });
}

#[test]
fn audit_join_and_money_consume_one_shared_logical_budget() {
    let run = GuardedRun::new(false, false, 366);
    let frozen = run.frozen(true);
    run.with_request(|request, history| {
        let ctl = control();
        let direct = evaluate_episode_value(
            &ctl,
            request,
            &frozen,
            &run.cash.market.bases,
            &run.cash.market.currencies,
            &run.cash.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let combined = run.evaluate(&ctl, request, history, &frozen).unwrap();
        assert!(combined.remaining_budget().solver_iters < direct.remaining_budget().solver_iters);
        let mut limited = ctl;
        limited.budget.solver_iters =
            ctl.budget.solver_iters - direct.remaining_budget().solver_iters;
        let error = run
            .evaluate(&limited, request, history, &frozen)
            .unwrap_err();
        assert!([242, 624].contains(&error.code().0), "{error}");
    });
}
