#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../examples/episode_cash/guarded.rs"]
mod guarded_fixture;

use fforest_core::{
    canonical,
    ids::{Digest32, MemberId, ScenarioDrawId},
    kernelctl::{CancelProbe, KernelCtl},
    money::{DatedCash, discount::discount, wide::DEFAULT_WORK_LIMIT},
    units::Ratio,
};
use fforest_growth::{
    cycle::{CycleClock, DatedStepContext},
    projection::{BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, ProjectionError},
    state::{PackedOrigin, TreeOrigin, WorldTreeSlab},
};
use fforest_gym::{
    env::*,
    score::{
        continuation::*,
        discounted_enclosure,
        episode::{ActionExpense, ActionExpenseKey, OperatingCashRequest},
        terminal::*,
    },
    wire::{
        Action, ActorFrame, DecisionTier, RetentionKind, SitePrepKind, TierAction, WastePolicy,
    },
};
use fforest_market::value::dcf::CarryTreatment;
use fixture::{Run, at, control, evidence, forest, id, market};
use guarded_fixture::{GuardedRun, guarded_pair};
use std::cell::Cell;

struct RetainPolicy {
    source: u8,
    retain: Option<u16>,
}
impl Controller for RetainPolicy {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(self.source)
    }
    fn bind(&self) -> u32 {
        0
    }
    fn state_digest(&self, state: &u32) -> Result<Digest32, ControllerFailure> {
        let mut bytes = [self.source; 32];
        bytes[..4].copy_from_slice(&state.to_le_bytes());
        Ok(Digest32(bytes))
    }
    fn validate_frame(&self, _: &ActorFrame) -> Result<(), ControllerFailure> {
        Ok(())
    }
    fn decide(
        &self,
        state: &mut u32,
        frame: &ActorFrame,
        _: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        *state += 1;
        let actions = if frame.at == at(2029) {
            self.retain
                .map(|share_permille| ProposedAction {
                    tier: DecisionTier::Stand,
                    ordinal: 0,
                    action: TierAction::Stand {
                        stand: forest::key("north").stand,
                        action: Action::Retain {
                            share_permille,
                            kind: RetentionKind::Dispersed,
                        },
                    },
                })
                .into_iter()
                .collect()
        } else {
            vec![]
        };
        Ok(ControllerDecision {
            source: id(self.source.wrapping_add(1)),
            actions,
        })
    }
}

/// Actual annual kernels with a deliberately simple, disclosed model. In the
/// height-response variant, a Retain intent changes height growth while leaving
/// age and density untouched. Both policies use the identical callback/recipe.
struct PairRun {
    cash: Run,
    environment: AnnualEnvironment<u32>,
    steps: Vec<StepReceipt>,
    expenses: Vec<ActionExpense>,
}
impl PairRun {
    fn new(retain: Option<u16>, height_response: bool, cost: i128, rate: Ratio) -> Self {
        Self::with_inputs(retain, height_response, cost, rate, 100.0, 42, 30, None)
    }
    #[allow(clippy::too_many_arguments)]
    fn with_inputs(
        retain: Option<u16>,
        height_response: bool,
        cost: i128,
        rate: Ratio,
        initial_tpa: f32,
        seed: u64,
        initial_age: u16,
        initial_frame: Option<ActorFrame>,
    ) -> Self {
        let cash = Run::new(false, false, 61, rate);
        let policy = RetainPolicy {
            source: if retain.is_some() { 171 } else { 173 },
            retain,
        };
        let context = cash.steps[0].growth().stands()[0].opening().context.clone();
        let mut tree = market::tree(1, initial_tpa);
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
            &policy,
            slab,
            clock,
            initial_frame.unwrap_or_else(|| forest::frame(2029, initial_age)),
            EnvironmentSpec {
                source: id(42),
                mode: EnvMode::Discovery,
                horizon: forest::boundary(2031),
                stands: vec![StandSetup {
                    list: context.list,
                    rotation_age_y: initial_age,
                    site_prep: SitePrepKind::None,
                    retention_permille: 0,
                    thin_waste: WastePolicy::LeaveOnSite,
                    plant_by: Some(PlantByRule {
                        within_days: 366,
                        source: id(43),
                    }),
                }],
                limits: EnvLimits::default(),
            },
        )
        .unwrap();
        let survival = forest::survival();
        let mut steps = Vec::new();
        for year in [2029, 2030] {
            let mut ctl = forest::control(year, 1);
            ctl.seed.seed = seed;
            let outcome = environment
                .step(
                    &ctl,
                    &policy,
                    forest::request(year, &survival),
                    forest::allow,
                    |slab, context, actions| {
                        if !height_response || actions.is_empty() {
                            return forest::terms(slab, context, actions);
                        }
                        BoundFiveYearTerms::bind(
                            slab,
                            context.clone(),
                            MemberId::new("synthetic-growth").unwrap(),
                            Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
                            slab.stand(&context.list)
                                .ok_or(ProjectionError::UnknownStand)?
                                .records()
                                .map(|tree| FiveYearTerms {
                                    rec_id: tree.rec_id,
                                    dds_in2: 2. * tree.dbh_in + 1.,
                                    bark_ratio: 1.,
                                    height_increment_ft: 10.,
                                    mortality_probability: 1. - 0.9_f64.powi(5),
                                })
                                .collect(),
                        )
                    },
                    forest::observe,
                )
                .unwrap();
            let Transition::Advanced(step) = outcome else {
                panic!("annual step")
            };
            steps.push(step);
        }
        let expenses = steps
            .iter()
            .flat_map(|step| {
                step.actions().iter().map(|action| ActionExpense {
                    action: ActionExpenseKey {
                        step: step.digest(),
                        tier: action.proposed.tier,
                        ordinal: action.proposed.ordinal,
                    },
                    at: at(2029),
                    amount: cash.market.money(cost),
                    source: evidence(175),
                    available_at: at(2029),
                })
            })
            .collect();
        Self {
            cash,
            environment,
            steps,
            expenses,
        }
    }
    fn with_request<T>(&self, f: impl FnOnce(&OperatingCashRequest<'_, u32>) -> T) -> T {
        let steps: Vec<_> = self.steps.iter().collect();
        self.cash.with_request(|request| {
            f(&OperatingCashRequest {
                environment: &self.environment,
                steps: &steps,
                harvests: request.harvests,
                custody: request.custody,
                contracts: request.contracts,
                action_expenses: &self.expenses,
                carry: request.carry,
                endpoint: request.endpoint,
                report_at: request.report_at,
            })
        })
    }
}

fn frozen(run: &Run, margin: i128, review: bool) -> FrozenEpisodeValuation {
    let context = run.steps[0].growth().stands()[0].opening().context.clone();
    let mut ctl = control();
    ctl.now = at(2029);
    let spec = ContinuationSpec {
        header: ContinuationHeader {
            source: evidence(91),
            context: stand_continuation_context(&context, &[131]).unwrap(),
            known_at: at(2029),
            rate: run.endpoint.rate.clone(),
            unit: run.endpoint.basis.unit.clone(),
            scale: run.endpoint.rounding.scale,
            basis: run.endpoint.basis.money,
            carry: CarryTreatment::Included,
        },
        axes: vec![ContinuationAxis {
            kind: AxisKind::TreesPerAcre,
            knots: [0, 500].map(|v| Ratio::new(v, 1).unwrap()).to_vec(),
            direction: AxisDirection::Increasing,
        }],
        // A flat synthetic stand value isolates common-state cancellation from
        // money differences and exposes the full independent error margins.
        corners: vec![run.market.money(10_000), run.market.money(10_000)],
        corner_kind: CornerKind::Exact,
        separable: true,
    };
    let error = run.market.money(margin);
    let witness = review.then(|| ReviewedContinuationError {
        statement: spec.error_statement(&error).unwrap(),
        artifact: id(92),
        max_abs_error: error,
    });
    let table = FrozenContinuation::new(
        &ctl,
        spec,
        witness,
        &run.market.bases,
        &run.market.currencies,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    FrozenEpisodeValuation::new(
        &ctl,
        run.endpoint.clone(),
        CarryTreatment::Included,
        vec![StandContinuation {
            list: context.list.clone(),
            physical_context: context,
            supported_species: vec![131],
            rights: run.endpoint.rights.clone(),
            table,
            regeneration_cost: Some(FrozenRegenerationCost {
                amount: run.market.money(200_000),
                source: evidence(93),
                known_at: at(2029),
            }),
        }],
        evidence(94),
        at(2029),
        &run.market.bases,
        &run.market.currencies,
    )
    .unwrap()
}

fn pair(
    a: &PairRun,
    b: &PairRun,
    recipe: &FrozenEpisodeValuation,
    ctl: &KernelCtl<'_>,
) -> Result<PairedEpisodeValue, TerminalError> {
    a.with_request(|a_request| {
        b.with_request(|b_request| {
            evaluate_paired_episode_value(
                ctl,
                a_request,
                b_request,
                recipe,
                &a.cash.market.bases,
                &a.cash.market.currencies,
                &a.cash.market.units,
                DEFAULT_WORK_LIMIT,
            )
        })
    })
}
fn bounds(report: &PairedEpisodeValue) -> (i128, i128) {
    let interval = report.contrast().unwrap().enclosure();
    (interval.lower.mantissa, interval.upper.mantissa)
}

#[test]
fn different_policies_with_identical_full_handoff_cancel_common_mark_error() {
    let candidate = PairRun::new(None, false, 0, Ratio::ZERO);
    let comparator = PairRun::new(Some(0), false, 500, Ratio::ZERO);
    assert_ne!(
        candidate.environment.policy_identity(),
        comparator.environment.policy_identity()
    );
    assert_ne!(
        candidate.environment.trace_root(),
        comparator.environment.trace_root()
    );
    let recipe = frozen(&candidate.cash, 400, true);
    let before = (
        candidate.environment.checkpoint().unwrap().digest(),
        comparator.environment.checkpoint().unwrap().digest(),
    );
    let report = pair(&candidate, &comparator, &recipe, &control()).unwrap();
    assert_eq!(bounds(&report), (500, 500));
    assert_eq!(
        report.stand_comparisons()[0].method,
        PairedStandMethod::CancelledIdenticalHandoff
    );
    assert_eq!(
        report.stand_comparisons()[0]
            .comparator_deduction_minor
            .as_ref()
            .unwrap()
            .to_i128()
            .unwrap(),
        0
    );
    assert!(report.compliant_contrast().is_none());
    assert_eq!(
        before,
        (
            candidate.environment.checkpoint().unwrap().digest(),
            comparator.environment.checkpoint().unwrap().digest()
        )
    );
}

#[test]
fn equal_age_stock_and_cell_do_not_cancel_different_packed_height() {
    let candidate = PairRun::new(None, true, 0, Ratio::ZERO);
    let comparator = PairRun::new(Some(0), true, 500, Ratio::ZERO);
    let recipe = frozen(&candidate.cash, 400, true);
    let report = pair(&candidate, &comparator, &recipe, &control()).unwrap();
    let a = &report.candidate().operating().terminal_inventory().stands[0];
    let b = &report.comparator().operating().terminal_inventory().stands[0];
    assert_eq!(a.management_age_y, b.management_age_y);
    assert_eq!(a.trees_per_acre, b.trees_per_acre);
    assert_eq!(a.basal_area_ft2_ac, b.basal_area_ft2_ac);
    assert_ne!(
        candidate.environment.slab().digest(),
        comparator.environment.slab().digest()
    );
    assert_eq!(
        report.stand_comparisons()[0].method,
        PairedStandMethod::BoundedDifferentHandoff
    );
    // +$5 cash, $4 unknown continuation error per arm => [-$3, +$13].
    assert_eq!(bounds(&report), (-300, 1300));
    assert_eq!(
        report.stand_comparisons()[0]
            .comparator_deduction_minor
            .as_ref()
            .unwrap()
            .to_i128()
            .unwrap(),
        800
    );
}

#[test]
fn same_packed_trees_with_different_management_setup_do_not_cancel() {
    let candidate = PairRun::new(None, false, 0, Ratio::ZERO);
    let comparator = PairRun::new(Some(250), false, 500, Ratio::ZERO);
    assert_eq!(
        candidate.environment.slab().digest(),
        comparator.environment.slab().digest()
    );
    let report = pair(
        &candidate,
        &comparator,
        &frozen(&candidate.cash, 400, true),
        &control(),
    )
    .unwrap();
    assert_eq!(bounds(&report), (-300, 1300));
    assert_ne!(
        report.stand_comparisons()[0].candidate_handoff,
        report.stand_comparisons()[0].comparator_handoff
    );
}

#[test]
fn signed_cash_is_discounted_before_one_outward_rounding() {
    let rate = Ratio::new(1, 20).unwrap();
    let candidate = PairRun::new(None, false, 0, rate);
    let mut comparator = PairRun::new(Some(0), false, 1, rate);
    comparator.expenses[0].at = at(2030);
    let recipe = frozen(&candidate.cash, 400, true);
    let report = pair(&candidate, &comparator, &recipe, &control()).unwrap();
    let direct = discount(
        &[DatedCash {
            amount: candidate.cash.market.money(1),
            settlement_at: at(2030),
        }],
        &recipe.endpoint().rate,
        &candidate.cash.market.bases,
        &candidate.cash.market.currencies,
        Some(&recipe.endpoint().rounding),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let expected = discounted_enclosure(
        &direct,
        &candidate.cash.market.bases,
        &candidate.cash.market.currencies,
        &mut fforest_core::money::wide::WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(report.contrast().unwrap().enclosure(), &expected);
    assert_eq!(bounds(&report), (0, 1));
}

#[test]
fn self_comparison_cancels_fractional_discount_error_exactly() {
    let run = PairRun::new(None, false, 0, Ratio::new(1, 20).unwrap());
    let recipe = frozen(&run.cash, 400, true);
    let report = pair(&run, &run, &recipe, &control()).unwrap();
    assert_eq!(bounds(&report), (0, 0));
}

#[test]
fn reversing_pair_reverses_full_conservative_interval() {
    let a = PairRun::new(None, true, 0, Ratio::ZERO);
    let b = PairRun::new(Some(0), true, 500, Ratio::ZERO);
    let recipe = frozen(&a.cash, 400, true);
    let forward = pair(&a, &b, &recipe, &control()).unwrap();
    let reverse = pair(&b, &a, &recipe, &control()).unwrap();
    let (lo, hi) = bounds(&forward);
    assert_eq!(bounds(&reverse), (-hi, -lo));
}

#[test]
fn foreign_opening_forest_setup_or_random_stream_cannot_be_paired() {
    let run = PairRun::new(None, false, 0, Ratio::ZERO);
    let recipe = frozen(&run.cash, 400, true);
    for other in [
        PairRun::with_inputs(None, false, 0, Ratio::ZERO, 200.0, 42, 30, None),
        PairRun::with_inputs(None, false, 0, Ratio::ZERO, 100.0, 43, 30, None),
        PairRun::with_inputs(None, false, 0, Ratio::ZERO, 100.0, 42, 31, None),
    ] {
        assert_eq!(
            pair(&run, &other, &recipe, &control())
                .unwrap_err()
                .code()
                .0,
            218
        );
    }
}

#[test]
fn different_opening_observation_with_same_forest_spec_and_seed_refuses() {
    let run = PairRun::new(None, false, 0, Ratio::ZERO);
    let other = PairRun::with_inputs(
        None,
        false,
        0,
        Ratio::ZERO,
        100.0,
        42,
        30,
        Some(forest::frame(2029, 31)),
    );
    assert_eq!(
        run.environment.specification(),
        other.environment.specification()
    );
    assert_eq!(
        run.steps[0].growth().opening_slab(),
        other.steps[0].growth().opening_slab()
    );
    assert_eq!(
        run.steps[0].growth().opening_clock(),
        other.steps[0].growth().opening_clock()
    );
    assert_eq!(
        run.environment.slab().digest(),
        other.environment.slab().digest()
    );
    assert_eq!(
        run.environment.observation(),
        other.environment.observation()
    );
    assert_ne!(
        run.environment.opening_observation(),
        other.environment.opening_observation()
    );
    assert_eq!(
        pair(&run, &other, &frozen(&run.cash, 0, true), &control())
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn foreign_draw_or_frozen_endpoint_refuses() {
    let run = PairRun::new(None, false, 0, Ratio::ZERO);
    let mut other = PairRun::new(None, false, 0, Ratio::ZERO);
    let recipe = frozen(&run.cash, 0, true);
    other.cash.endpoint.draw = ScenarioDrawId(id(225));
    assert_eq!(
        pair(&run, &other, &recipe, &control())
            .unwrap_err()
            .code()
            .0,
        218
    );
    other.cash.endpoint = run.cash.endpoint.clone();
    other.cash.endpoint.rate.value = Ratio::new(1, 20).unwrap();
    assert_eq!(
        pair(&run, &other, &recipe, &control())
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn incomplete_or_reordered_cash_history_refuses() {
    let a = PairRun::new(None, false, 0, Ratio::ZERO);
    let b = PairRun::new(Some(0), false, 0, Ratio::ZERO);
    let recipe = frozen(&a.cash, 0, true);
    a.with_request(|candidate| {
        b.with_request(|comparator| {
            let reversed: Vec<_> = comparator.steps.iter().rev().copied().collect();
            for steps in [&comparator.steps[..1], reversed.as_slice()] {
                let changed = OperatingCashRequest {
                    steps,
                    ..comparator.clone()
                };
                let code = evaluate_paired_episode_value(
                    &control(),
                    candidate,
                    &changed,
                    &recipe,
                    &a.cash.market.bases,
                    &a.cash.market.currencies,
                    &a.cash.market.units,
                    DEFAULT_WORK_LIMIT,
                )
                .unwrap_err()
                .code()
                .0;
                assert!([218, 612].contains(&code));
            }
        })
    });
}

#[test]
fn missing_continuation_proof_does_not_become_a_zero_pair() {
    let run = PairRun::new(None, false, 0, Ratio::ZERO);
    let report = pair(&run, &run, &frozen(&run.cash, 0, false), &control()).unwrap();
    assert!(report.contrast().is_none());
    assert_eq!(
        report.stand_comparisons()[0].method,
        PairedStandMethod::MissingBounds
    );
    assert!(
        report.stand_comparisons()[0]
            .comparator_deduction_minor
            .is_none()
    );
}

#[test]
fn unsold_assets_or_receivables_in_either_arm_withhold_contrast() {
    let hold = Run::new(false, false, 61, Ratio::ZERO);
    let cut = Run::new(true, false, 61, Ratio::ZERO);
    let recipe = frozen(&hold, 0, true);
    hold.with_request(|hold_request| {
        cut.with_request(|cut_request| {
            for (a, b) in [(hold_request, cut_request), (cut_request, hold_request)] {
                let report = evaluate_paired_episode_value(
                    &control(),
                    a,
                    b,
                    &recipe,
                    &hold.market.bases,
                    &hold.market.currencies,
                    &hold.market.units,
                    DEFAULT_WORK_LIMIT,
                )
                .unwrap();
                assert!(report.contrast().is_none());
            }
        })
    });
}

#[test]
fn guarded_pair_uses_equal_rules_across_different_environment_bindings() {
    let hold = GuardedRun::new(false, false, 366);
    let cut = GuardedRun::new(true, true, 366);
    let recipe = frozen(&hold.cash, 0, true);
    assert_ne!(hold.rules.environment(), cut.rules.environment());
    assert_eq!(hold.rules.rules(), cut.rules.rules());
    let report = guarded_pair(&hold, &cut, &recipe).unwrap();
    assert!(report.candidate_requirements().unwrap().is_compliant());
    assert!(report.comparator_requirements().unwrap().is_compliant());
    assert!(report.compliant_contrast().is_some());
    let a = report
        .candidate()
        .total()
        .unwrap()
        .enclosure()
        .lower
        .mantissa;
    let b = report
        .comparator()
        .total()
        .unwrap()
        .enclosure()
        .upper
        .mantissa;
    assert_eq!(bounds(&report), (a - b, a - b));
}

#[test]
fn a_priced_pending_duty_on_either_arm_blocks_compliant_contrast() {
    let hold = GuardedRun::new(false, false, 2000);
    let cut = GuardedRun::new(true, false, 2000);
    let recipe = frozen(&hold.cash, 0, true);
    for (a, b) in [(&hold, &cut), (&cut, &hold)] {
        let report = guarded_pair(a, b, &recipe).unwrap();
        assert!(report.contrast().is_some());
        assert!(report.compliant_contrast().is_none());
        assert!(
            !report.candidate_requirements().unwrap().is_compliant()
                || !report.comparator_requirements().unwrap().is_compliant()
        );
        let a = report
            .candidate()
            .total()
            .unwrap()
            .enclosure()
            .lower
            .mantissa;
        let b = report
            .comparator()
            .total()
            .unwrap()
            .enclosure()
            .upper
            .mantissa;
        assert_eq!(bounds(&report), (a - b, a - b));
    }
}

#[test]
fn different_normalized_requirements_cannot_qualify_a_pair() {
    let a = GuardedRun::new(false, false, 366);
    let b = GuardedRun::new(false, false, 367);
    let recipe = frozen(&a.cash, 0, true);
    assert_eq!(guarded_pair(&a, &b, &recipe).unwrap_err().code().0, 218);
}

#[test]
fn guarded_pair_does_not_borrow_missing_or_foreign_history() {
    let a = GuardedRun::new(false, false, 366);
    let b = GuardedRun::new(true, true, 366);
    let recipe = frozen(&a.cash, 0, true);
    a.with_request(|candidate, history| {
        b.with_request(|comparator, _| {
            let error = evaluate_guarded_paired_episode_value(
                &control(),
                candidate,
                comparator,
                &recipe,
                PairedRequirementHistory {
                    rules: &a.rules,
                    history,
                },
                PairedRequirementHistory {
                    rules: &b.rules,
                    history,
                },
                &a.cash.market.bases,
                &a.cash.market.currencies,
                &a.cash.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap_err();
            assert_eq!(error.code().0, 612);
        })
    });
}

#[test]
fn pair_replay_binds_order_conditions_and_discount_proofs() {
    let a = PairRun::new(None, false, 0, Ratio::ZERO);
    let b = PairRun::new(Some(0), false, 500, Ratio::ZERO);
    let recipe = frozen(&a.cash, 400, true);
    let report = pair(&a, &b, &recipe, &control()).unwrap();
    let decoded = canonical::decode(report.p8_bytes()).unwrap();
    assert_eq!(
        decoded.get("kind").unwrap().as_str(),
        Some("SuppliedPairedEpisodeValue")
    );
    a.with_request(|candidate| {
        b.with_request(|comparator| {
            let replay = |bytes: &[u8]| {
                replay_paired_episode_value(
                    &control(),
                    bytes,
                    candidate,
                    comparator,
                    &recipe,
                    &a.cash.market.bases,
                    &a.cash.market.currencies,
                    &a.cash.market.units,
                    DEFAULT_WORK_LIMIT,
                )
            };
            assert_eq!(replay(report.p8_bytes()).unwrap().digest(), report.digest());
            let mut changed = report.p8_bytes().to_vec();
            *changed.last_mut().unwrap() = b' ';
            assert_eq!(replay(&changed).unwrap_err().code().0, 218);
            assert_eq!(
                replay_paired_episode_value(
                    &control(),
                    report.p8_bytes(),
                    comparator,
                    candidate,
                    &recipe,
                    &a.cash.market.bases,
                    &a.cash.market.currencies,
                    &a.cash.market.units,
                    DEFAULT_WORK_LIMIT,
                )
                .unwrap_err()
                .code()
                .0,
                218
            );
        })
    });
}

#[test]
fn guarded_pair_replay_preserves_compliance_qualification() {
    let a = GuardedRun::new(false, false, 366);
    let b = GuardedRun::new(true, true, 366);
    let recipe = frozen(&a.cash, 0, true);
    let report = guarded_pair(&a, &b, &recipe).unwrap();
    a.with_request(|candidate, a_history| {
        b.with_request(|comparator, b_history| {
            let replay = replay_guarded_paired_episode_value(
                &control(),
                report.p8_bytes(),
                candidate,
                comparator,
                &recipe,
                PairedRequirementHistory {
                    rules: &a.rules,
                    history: a_history,
                },
                PairedRequirementHistory {
                    rules: &b.rules,
                    history: b_history,
                },
                &a.cash.market.bases,
                &a.cash.market.currencies,
                &a.cash.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
            assert_eq!(replay.digest(), report.digest());
            assert!(replay.compliant_contrast().is_some());
        })
    });
}

#[test]
fn both_evaluations_and_pair_join_share_one_logical_budget() {
    let run = PairRun::new(None, false, 0, Ratio::ZERO);
    let recipe = frozen(&run.cash, 0, true);
    let ctl = control();
    let report = pair(&run, &run, &recipe, &ctl).unwrap();
    assert!(
        report.remaining_budget().solver_iters
            < report.comparator().remaining_budget().solver_iters
    );
    assert!(
        report.comparator().remaining_budget().solver_iters
            < report.candidate().remaining_budget().solver_iters
    );
    let used = ctl.budget.solver_iters - report.remaining_budget().solver_iters;
    let mut limited = ctl;
    limited.budget.solver_iters = used - 1;
    assert_eq!(
        pair(&run, &run, &recipe, &limited).unwrap_err().code().0,
        624
    );
    limited.budget.solver_iters = used;
    assert!(pair(&run, &run, &recipe, &limited).is_ok());
}

struct AtPoll {
    seen: Cell<usize>,
    stop: usize,
}
impl CancelProbe for AtPoll {
    fn requested(&self) -> bool {
        let seen = self.seen.get() + 1;
        self.seen.set(seen);
        seen >= self.stop
    }
}

#[test]
fn final_pair_publication_cancellation_returns_no_report_or_mutation() {
    let run = PairRun::new(None, false, 0, Ratio::ZERO);
    let recipe = frozen(&run.cash, 0, true);
    let before = run.environment.checkpoint().unwrap().digest();
    let count = AtPoll {
        seen: Cell::new(0),
        stop: usize::MAX,
    };
    let mut ctl = control();
    ctl.cancel = &count;
    assert!(pair(&run, &run, &recipe, &ctl).is_ok());
    let stop = AtPoll {
        seen: Cell::new(0),
        stop: count.seen.get(),
    };
    ctl.cancel = &stop;
    assert_eq!(pair(&run, &run, &recipe, &ctl).unwrap_err().code().0, 624);
    assert_eq!(run.environment.checkpoint().unwrap().digest(), before);
}

mod experiment {
    use super::*;
    use fforest_core::money::wide::WideFrac;
    use fforest_core::{
        data_contract::RiskPreference,
        ids::{BaselineId, PolicyDigest, WeightsDigest},
    };
    use fforest_gym::score::{
        AlphaSpending, BoundedMean, BoundedMeanSpec, EpisodeCondition, EpisodeGapKind, EpisodePair,
        EpisodeRoster, EpisodeSlate, EpisodeSlateSpec, RequiredComparisons, ReviewedSupport,
        ScoreEnclosure, check_bounded_mean,
    };

    fn design(
        run: &Run,
        pair: &PairedEpisodeValue,
        pairs: &[EpisodePair<'_>],
    ) -> (BoundedMean, EpisodeRoster) {
        let draws = pairs.iter().map(|p| p.draw().unwrap()).collect::<Vec<_>>();
        let roster = EpisodeRoster::new(&control(), pair.coordinate(), &draws).unwrap();
        let spec = BoundedMeanSpec {
            task: id(205),
            candidate: pair.candidate().operating().policy(),
            condition: id(206),
            comparator: pair.comparator().operating().policy(),
            scorer: roster.digest(),
            generator: id(207),
            pre_admission_history: id(208),
            frozen_at: at(2029),
            coordinate: pair.coordinate().clone(),
            support: ScoreEnclosure {
                lower: run.market.money(-100_000_000),
                upper: run.market.money(100_000_000),
            },
            threshold: run.market.money(0),
            clusters: pairs.len() as u32,
        };
        let design = check_bounded_mean(
            &spec,
            &AlphaSpending { ledger: id(209), total: Ratio::new(1,20).unwrap(), index: 1 },
            Some(&ReviewedSupport { statement: spec.statement_digest().unwrap(), artifact: id(210) }),
            &run.market.bases,
            &run.market.currencies,
            64,
            DEFAULT_WORK_LIMIT,
        ).unwrap();
        (design, roster)
    }

    #[test]
    fn actual_guarded_contrasts_feed_the_complete_fixed_n_mean() {
        let mut hold = GuardedRun::new(false, false, 366);
        let mut cut = GuardedRun::new(true, true, 366);
        let first = guarded_pair(&hold, &cut, &frozen(&hold.cash, 400, true)).unwrap();
        let reversed = guarded_pair(&cut, &hold, &frozen(&hold.cash, 400, true)).unwrap();
        let x = EpisodePair::Original(&first);
        let draw = x.draw().unwrap();
        assert!(EpisodeRoster::new(&control(), first.coordinate(), &[draw, draw]).is_err());

        // Deliberately repeat the physical fixture on a distinct named draw.
        // The test checks the arithmetic and binding, not independence.
        hold.cash.endpoint.draw = ScenarioDrawId(id(225));
        cut.cash.endpoint.draw = ScenarioDrawId(id(225));
        let second = guarded_pair(&hold, &cut, &frozen(&hold.cash, 400, true)).unwrap();
        let y = EpisodePair::Original(&second);
        assert_ne!(draw.cluster, y.draw().unwrap().cluster);
        let (test, roster) = design(&hold.cash, &first, &[x,y]);
        let evaluate = |rows: &[EpisodePair<'_>]| test.evaluate_episodes(&control(), &roster, rows, DEFAULT_WORK_LIMIT);
        let result = evaluate(&[x,y]).unwrap();
        assert!(result.gaps().is_empty());
        let report = result.qualified().unwrap();
        assert_eq!(report.drawn_clusters(), 2);
        let (lo,hi) = bounds(&first);
        assert_eq!(bounds(&second), (lo,hi));
        assert!(lo < hi);
        assert_eq!(report.diagnostic_mean().unwrap(), (&WideFrac::integer(lo), &WideFrac::integer(hi)));
        assert!(report.numerical().is_some());
        assert_eq!(result.digest(), evaluate(&[x,y]).unwrap().digest());
        for (bytes, digest, kind) in [
            (result.p8_bytes(), result.digest(), "SuppliedEpisodeComparison"),
            (roster.p8_bytes(), roster.digest(), "SuppliedEpisodeRoster"),
        ] {
            let record = canonical::decode(bytes).unwrap();
            assert_eq!(record.get("format").unwrap().as_str(), Some("FMT-CAPPROG-1"));
            assert_eq!(record.get("kind").unwrap().as_str(), Some(kind));
            assert_eq!(Digest32::derive("FMT-CAPPROG-1", bytes), digest);
        }
        let replay = |bytes: &[u8]| {
            test.replay_episodes(&control(), bytes, &roster, &[x,y], DEFAULT_WORK_LIMIT)
        };
        assert_eq!(replay(result.p8_bytes()).unwrap().digest(), result.digest());
        let mut altered = result.p8_bytes().to_vec();
        altered[0] ^= 1;
        assert_eq!(replay(&altered).unwrap_err().code().0, 218);
        assert_eq!(replay(roster.p8_bytes()).unwrap_err().code().0, 218);
        for rows in [vec![x],vec![x,x],vec![y,x],vec![EpisodePair::Original(&reversed),y]] {
            assert!(evaluate(&rows).is_err());
        }
        let mut short = control();
        short.budget.solver_iters = 5;
        assert_eq!(test.evaluate_episodes(&short,&roster,&[x,y],DEFAULT_WORK_LIMIT).unwrap_err().code().0,624);
        let mut early = control();
        early.now = at(2030);
        assert_eq!(test.evaluate_episodes(&early,&roster,&[x,y],DEFAULT_WORK_LIMIT).unwrap_err().code().0,108);
    }

    #[test]
    fn incomplete_value_and_priced_but_unmet_duties_cannot_enter_the_mean() {
        let hold = GuardedRun::new(false, false, 2000);
        let cut = GuardedRun::new(true, false, 2000);
        for (review, expected) in [
            (false, EpisodeGapKind::MissingValue),
            (true, EpisodeGapKind::UnresolvedRequirements),
        ] {
            let report = guarded_pair(&hold, &cut, &frozen(&hold.cash, 0, review)).unwrap();
            let pairs = [EpisodePair::Original(&report)];
            let (test, roster) = design(&hold.cash, &report, &pairs);
            let comparison = test.evaluate_episodes(&control(), &roster, &pairs, DEFAULT_WORK_LIMIT).unwrap();
            assert!(comparison.qualified().is_none());
            assert_eq!(comparison.gaps().len(), 1);
            assert_eq!(comparison.gaps()[0].kind, expected);
            let replay = test.replay_episodes(
                &control(), comparison.p8_bytes(), &roster, &pairs, DEFAULT_WORK_LIMIT,
            ).unwrap();
            assert_eq!(replay.gaps(), comparison.gaps());
            assert!(replay.qualified().is_none());
        }
    }

    // These deterministic controls have a singleton law. Both arms use a
    // flat, exact terminal mark, so the point comes from the fixture's
    // declared settlements and expenses, independently of the tested score.
    fn slate_row(
        run: &Run,
        pair: &PairedEpisodeValue,
        common: &fforest_gym::score::ScoreCoordinate,
        condition: Digest32,
        threshold: i128,
        point: i128,
    ) -> (BoundedMean, fforest_gym::score::EpisodeComparison) {
        let input = EpisodePair::Original(pair);
        let roster = EpisodeRoster::new(&control(), common, &[input.draw().unwrap()]).unwrap();
        let spec = BoundedMeanSpec {
            task: id(205),
            candidate: pair.candidate().operating().policy(),
            condition,
            comparator: pair.comparator().operating().policy(),
            scorer: roster.digest(),
            generator: id(207),
            pre_admission_history: id(208),
            frozen_at: at(2029),
            coordinate: common.clone(),
            support: ScoreEnclosure {
                lower: run.market.money(point),
                upper: run.market.money(point),
            },
            threshold: run.market.money(threshold),
            clusters: 1,
        };
        let design = check_bounded_mean(
            &spec,
            &AlphaSpending {
                ledger: id(209),
                total: Ratio::new(1, 20).unwrap(),
                index: 1,
            },
            Some(&ReviewedSupport {
                statement: spec.statement_digest().unwrap(),
                artifact: id(210),
            }),
            &run.market.bases,
            &run.market.currencies,
            64,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let comparison = design
            .evaluate_episodes(&control(), &roster, &[input], DEFAULT_WORK_LIMIT)
            .unwrap();
        (design, comparison)
    }

    #[test]
    fn stress_guard_survives_a_large_gain_in_the_primary_condition() {
        let mut hold = GuardedRun::new(false, false, 366);
        let mut cut = GuardedRun::new(true, true, 366);
        let gain = cut
            .cash
            .cash
            .iter()
            .map(|c| c.totals().actual_cash.mantissa)
            .sum::<i128>()
            - 700_000;
        assert!(gain > 0);
        let a = guarded_pair(&cut, &hold, &frozen(&hold.cash, 0, true)).unwrap();
        let (primary, x) = slate_row(&hold.cash, &a, a.coordinate(), id(205), 0, gain);
        let baseline = PolicyDigest(hold.cash.policy.digest());
        let baselines = [(BaselineId::new("BL-2").unwrap(), baseline)];
        let conditions = [
            (EpisodeCondition::CorrectlySpecified, id(205)),
            (EpisodeCondition::IdentifiabilityProbe, id(206)),
        ];
        let mut terms = EpisodeSlateSpec {
            preference: RiskPreference::MinimaxVsStatusQuo,
            conditions: &conditions,
            baselines: &baselines,
            min_effect: hold.cash.market.money(0),
            ni_margin: hold.cash.market.money(250),
        };
        let freeze = KernelCtl {
            now: at(2029),
            ..control()
        };
        assert!(EpisodeSlate::freeze(&freeze, &terms, &[&primary]).is_err());
        assert!(EpisodeSlate::freeze(&freeze, &terms, &[&primary, &primary]).is_err());
        let (relabelled, _) = slate_row(&hold.cash, &a, a.coordinate(), id(206), -250, gain);
        assert!(EpisodeSlate::freeze(&freeze, &terms, &[&primary, &relabelled]).is_err());

        // A second supplied scenario makes the candidate exactly 250 cents worse.
        cut.cash.endpoint.draw = ScenarioDrawId(id(230));
        hold.cash.endpoint.draw = ScenarioDrawId(id(230));
        cut.cash.carry[0].amount.mantissa += gain + 250;
        let b = guarded_pair(&cut, &hold, &frozen(&hold.cash, 0, true)).unwrap();
        for margin in [250, 251] {
            let (probe, y) = slate_row(&hold.cash, &b, a.coordinate(), id(206), -margin, -250);
            if margin == 251 {
                assert!(EpisodeSlate::freeze(&freeze, &terms, &[&primary, &probe]).is_err());
                terms.ni_margin = hold.cash.market.money(margin);
            }
            let slate = EpisodeSlate::freeze(&freeze, &terms, &[&probe, &primary]).unwrap();
            let result = slate.assess(&control(), &[&y, &x]).unwrap();
            let expected = if margin == 250 {
                RequiredComparisons::NotCleared {
                    designs: vec![probe.digest()],
                }
            } else {
                RequiredComparisons::AllCleared
            };
            assert_eq!(result.decision(), Some(&expected));
            assert_eq!(
                slate
                    .replay(&control(), result.p8_bytes(), &[&x, &y])
                    .unwrap()
                    .digest(),
                result.digest()
            );
            assert_eq!(
                slate
                    .replay(&control(), slate.p8_bytes(), &[&x, &y])
                    .unwrap_err()
                    .code()
                    .0,
                218
            );
            assert!(slate.assess(&control(), &[&x]).is_err());
            assert!(slate.assess(&control(), &[&x, &x]).is_err());
            assert_eq!(slate.assess(&freeze, &[&x, &y]).unwrap_err().code().0, 108);
        }
    }

    #[test]
    fn complete_slate_checks_actual_candidate_history_even_when_a_baseline_has_a_gap() {
        let mut hold = GuardedRun::new(false, false, 2000);
        let plant = GuardedRun::new(true, true, 2000);
        let pending = GuardedRun::new(true, false, 2000);
        let recipe = frozen(&hold.cash, 0, true);
        let a = guarded_pair(&hold, &plant, &recipe).unwrap();
        let b = guarded_pair(&hold, &pending, &recipe).unwrap();
        let (primary, roster) = design(&hold.cash, &a, &[EpisodePair::Original(&a)]);
        let (other, _) = design(&hold.cash, &b, &[EpisodePair::Original(&b)]);
        let baselines = [
            (
                BaselineId::new("BL-2").unwrap(),
                PolicyDigest(plant.cash.policy.digest()),
            ),
            (
                BaselineId::new("BL-5").unwrap(),
                PolicyDigest(pending.cash.policy.digest()),
            ),
        ];
        let mut terms = EpisodeSlateSpec {
            preference: RiskPreference::MinimaxVsStatusQuo,
            conditions: &[(EpisodeCondition::CorrectlySpecified, id(206))],
            baselines: &baselines,
            min_effect: hold.cash.market.money(0),
            ni_margin: hold.cash.market.money(0),
        };
        let freeze = KernelCtl {
            now: at(2029),
            ..control()
        };
        let slate = EpisodeSlate::freeze(&freeze, &terms, &[&primary, &other]).unwrap();
        let evaluate = |d: &BoundedMean, p: &PairedEpisodeValue| {
            d.evaluate_episodes(
                &control(),
                &roster,
                &[EpisodePair::Original(p)],
                DEFAULT_WORK_LIMIT,
            )
            .unwrap()
        };
        let x = evaluate(&primary, &a);
        let y = evaluate(&other, &b);
        let report = slate.assess(&control(), &[&x, &y]).unwrap();
        assert_eq!(report.unavailable_designs(), &[other.digest()]);
        assert_eq!(report.decision(), None);
        hold.cash.carry[0].amount.mantissa += 1;
        let changed = guarded_pair(&hold, &pending, &recipe).unwrap();
        let z = evaluate(&other, &changed);
        assert_eq!(
            slate.assess(&control(), &[&x, &z]).unwrap_err().code().0,
            628
        );
        terms.preference = RiskPreference::WeightedFamily {
            weights: WeightsDigest(id(243)),
            grant: id(244),
        };
        assert_eq!(
            EpisodeSlate::freeze(&freeze, &terms, &[&primary, &other])
                .unwrap_err()
                .code()
                .0,
            615
        );
    }

    #[test]
    fn unguarded_zero_cannot_supply_a_comparison_draw() {
        let a = PairRun::new(None, false, 0, Ratio::ZERO);
        let report = pair(&a, &a, &frozen(&a.cash, 0, true), &control()).unwrap();
        assert!(EpisodePair::Original(&report).draw().is_err());
    }
}
