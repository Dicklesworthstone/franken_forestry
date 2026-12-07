use crate::{continued_fixture, fixture};
use continued_fixture::{ctl, report_ctl};
use fforest_core::{ids::Digest32, money::wide::DEFAULT_WORK_LIMIT, units::Ratio};
use fforest_growth::{
    cycle::{CycleClock, DatedStepContext},
    state::{PackedOrigin, TreeOrigin, WorldTreeSlab},
};
use fforest_gym::{
    env::{
        continuation::{ContinuationSpec as ExecutionSpec, FrozenContinuation as FrozenExecution},
        requirements::*,
        *,
    },
    score::{
        continuation::{
            AxisDirection, AxisKind, ContinuationAxis, ContinuationHeader,
            ContinuationSpec as TableSpec, CornerKind, FrozenContinuation as FrozenTable,
            ReviewedContinuationError,
        },
        episode::*,
        terminal::*,
    },
    wire::*,
};
use fforest_market::{value::dcf::CarryTreatment, woodflow::*};
use fixture::{Run, at, evidence, forest, id, market};

/// Constant synthetic values on genuine varying age and stock coordinates
/// isolate exact accounting and the declared uniform approximation error.
pub(crate) fn frozen(
    run: &Run,
    minimum_age: i64,
    margin: i128,
    reviewed: bool,
) -> FrozenEpisodeValuation {
    let context = run.steps[0].growth().stands()[0].opening().context.clone();
    let spec = TableSpec {
        header: ContinuationHeader {
            source: evidence(201),
            context: stand_continuation_context(&context, &[131]).unwrap(),
            known_at: at(2029),
            rate: run.endpoint.rate.clone(),
            unit: run.endpoint.basis.unit.clone(),
            scale: run.endpoint.rounding.scale,
            basis: run.endpoint.basis.money,
            carry: CarryTreatment::Included,
        },
        axes: vec![
            ContinuationAxis {
                kind: AxisKind::ManagementAgeYears,
                knots: vec![
                    Ratio::new(minimum_age, 1).unwrap(),
                    Ratio::new(40, 1).unwrap(),
                ],
                direction: AxisDirection::Increasing,
            },
            ContinuationAxis {
                kind: AxisKind::TreesPerAcre,
                knots: vec![Ratio::ZERO, Ratio::new(500, 1).unwrap()],
                direction: AxisDirection::Increasing,
            },
        ],
        corners: vec![run.market.money(500_000); 4],
        corner_kind: CornerKind::Exact,
        separable: true,
    };
    let margin = run.market.money(margin);
    let proof = reviewed.then(|| ReviewedContinuationError {
        statement: spec.error_statement(&margin).unwrap(),
        artifact: id(202),
        max_abs_error: margin,
    });
    let table = FrozenTable::new(
        &report_ctl(2029),
        spec,
        proof,
        &run.market.bases,
        &run.market.currencies,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    FrozenEpisodeValuation::new(
        &report_ctl(2029),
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
                source: evidence(203),
                known_at: at(2029),
            }),
        }],
        evidence(204),
        at(2029),
        &run.market.bases,
        &run.market.currencies,
    )
    .unwrap()
}

struct RetainPolicy {
    identity: u8,
    retain: Option<u16>,
}
impl Controller for RetainPolicy {
    type State = u32;
    fn identity(&self) -> Digest32 {
        id(self.identity)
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
            source: id(205),
            actions,
        })
    }
}

/// Distinct source policies with a common hold continuation. Retain(0) leaves
/// the full operational state unchanged while costing five dollars; Retain(250)
/// changes only inherited management. All annual growth kernels remain equal.
pub(crate) struct RetainedRun {
    base: Run,
    pub(crate) source: AnnualEnvironment<u32>,
    source_steps: Vec<GuardedStep>,
    expenses: Vec<ActionExpense>,
    pub(crate) tail: AnnualEnvironment<u32>,
    tail_steps: Vec<GuardedStep>,
    tail_carry: Vec<EpisodeCarryCost>,
    tail_custody: CustodyState,
    requirements: ContinuationRequirements,
}
impl RetainedRun {
    pub(crate) fn new(retain: Option<u16>, observation_age: u16, annual_limit: u16) -> Self {
        Self::with_inputs(retain, observation_age, annual_limit, 210)
    }
    pub(crate) fn with_inputs(
        retain: Option<u16>,
        observation_age: u16,
        annual_limit: u16,
        recipe_source: u8,
    ) -> Self {
        let base = Run::new(false, false, 61, Ratio::ZERO);
        let policy = RetainPolicy {
            identity: if retain.is_some() { 206 } else { 207 },
            retain,
        };
        let reference = RetainPolicy {
            identity: 208,
            retain: None,
        };
        let context = base.steps[0].growth().stands()[0].opening().context.clone();
        let mut tree = market::tree(1, 100.0);
        tree.origin = PackedOrigin::new(TreeOrigin::Planted, 100).unwrap();
        let slab = WorldTreeSlab::new(vec![(context.list.clone(), vec![tree])]).unwrap();
        let clock = CycleClock::new(
            &slab,
            vec![DatedStepContext {
                context,
                on: forest::date(2029),
            }],
        )
        .unwrap();
        let mut source = AnnualEnvironment::new(
            &policy,
            slab,
            clock,
            forest::frame(2029, observation_age),
            base.environment.specification().clone(),
        )
        .unwrap();
        let rules = CheckedHarvestRequirements::freeze(
            HarvestRequirementSpec {
                source: id(211),
                available_at: at(2029),
                green_up_years: 3,
                annual_clearcut_limit: annual_limit,
                adjacency: Some(vec![]),
                opening_history: Some(OpeningHarvestHistory {
                    source: id(212),
                    available_at: at(2029),
                    from_year: 2026,
                    through: forest::boundary(2029),
                    clearcuts: vec![],
                }),
                stands: vec![StandRequirement {
                    stand: forest::key("north").stand,
                    minimum_residual_ba_permille: Some(0),
                    reforestation: ReforestationRule::PlantWithinDays(366),
                }],
            },
            &source,
        )
        .unwrap();
        let plan = FrozenExecution::freeze(
            &ctl(2029),
            &source,
            &reference,
            ExecutionSpec {
                source: id(recipe_source),
                available_at: at(2029),
                horizon: forest::boundary(2033),
                commerce: None,
            },
        )
        .unwrap();
        let survival = forest::survival();
        let mut source_steps = Vec::new();
        for year in [2029, 2030] {
            let history: Vec<_> = source_steps.iter().collect();
            let transition = source
                .step_with_requirements(
                    &ctl(year),
                    &policy,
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
                panic!("source step")
            };
            source_steps.push(step);
        }
        let expenses = source_steps
            .iter()
            .flat_map(|step| {
                step.step()
                    .actions()
                    .iter()
                    .filter(|action| !matches!(action.proposed.action, TierAction::Abstain { .. }))
                    .map(|action| ActionExpense {
                        action: ActionExpenseKey {
                            step: step.step().digest(),
                            tier: action.proposed.tier,
                            ordinal: action.proposed.ordinal,
                        },
                        at: at(2029),
                        amount: base.market.money(500),
                        source: evidence(213),
                        available_at: at(2029),
                    })
            })
            .collect();
        let mut tail = plan
            .fork(&ctl(2031), &source, &reference)
            .unwrap()
            .into_environment();
        let source_history: Vec<_> = source_steps.iter().collect();
        let requirements =
            ContinuationRequirements::derive(&ctl(2031), &rules, &source, &source_history, &tail)
                .unwrap();
        let mut tail_steps = Vec::new();
        for year in [2031, 2032] {
            let history: Vec<_> = tail_steps.iter().collect();
            let transition = tail
                .step_with_requirements(
                    &ctl(year),
                    &reference,
                    forest::request(year, &survival),
                    RequirementContext {
                        rules: requirements.rules(),
                        history: &history,
                        exact_work_limit: DEFAULT_WORK_LIMIT,
                    },
                    forest::allow,
                    forest::terms,
                    forest::observe,
                )
                .unwrap();
            let GuardedTransition::Advanced(step) = transition else {
                panic!("tail step")
            };
            tail_steps.push(step);
        }
        let tail_carry = (2031..2033)
            .map(|year| EpisodeCarryCost {
                from: at(year),
                to: at(year + 1),
                amount: base.market.money(35_000),
                source: evidence(66),
                available_at: at(2029),
            })
            .collect();
        let opening = CustodyState::new(
            base.custody.context().clone(),
            at(2031),
            at(2031),
            &[],
            &base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let tail_custody = replay_custody(
            &opening,
            &CustodyBatch {
                world: base.endpoint.basis.world.clone(),
                through: at(2033),
                as_of: at(2033),
                events: vec![],
            },
            &base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
        .into_next_state();
        Self {
            base,
            source,
            source_steps,
            expenses,
            tail,
            tail_steps,
            tail_carry,
            tail_custody,
            requirements,
        }
    }

    fn with_requests<T>(
        &self,
        f: impl FnOnce(
            &OperatingCashRequest<'_, u32>,
            &OperatingCashRequest<'_, u32>,
            ContinuedRequirementHistory<'_>,
        ) -> T,
    ) -> T {
        let source_history: Vec<_> = self.source_steps.iter().collect();
        let tail_history: Vec<_> = self.tail_steps.iter().collect();
        let source_steps: Vec<_> = self.source_steps.iter().map(GuardedStep::step).collect();
        let tail_steps: Vec<_> = self.tail_steps.iter().map(GuardedStep::step).collect();
        self.base.with_request(|base| {
            let source = OperatingCashRequest {
                environment: &self.source,
                steps: &source_steps,
                harvests: base.harvests,
                custody: base.custody,
                contracts: base.contracts,
                action_expenses: &self.expenses,
                carry: base.carry,
                endpoint: base.endpoint,
                report_at: base.report_at,
            };
            let tail = OperatingCashRequest {
                environment: &self.tail,
                steps: &tail_steps,
                harvests: &[],
                custody: &self.tail_custody,
                contracts: &[],
                action_expenses: &[],
                carry: EpisodeCarry::Included(&self.tail_carry),
                endpoint: base.endpoint,
                report_at: at(2033),
            };
            f(
                &source,
                &tail,
                ContinuedRequirementHistory {
                    continuation: &self.requirements,
                    source: &source_history,
                    tail: &tail_history,
                },
            )
        })
    }

    pub(crate) fn evaluate(&self) -> Result<ContinuedEpisodeValue, TerminalError> {
        self.with_requests(|source, tail, history| {
            evaluate_guarded_continued_episode_value(
                &report_ctl(2033),
                source,
                tail,
                &frozen(&self.base, 0, 400, true),
                history,
                &self.base.market.bases,
                &self.base.market.currencies,
                &self.base.market.units,
                DEFAULT_WORK_LIMIT,
            )
        })
    }

    pub(crate) fn pair(
        &self,
        other: &Self,
        guarded: bool,
    ) -> Result<PairedContinuedEpisodeValue, TerminalError> {
        let frozen = frozen(&self.base, 0, 400, true);
        self.with_requests(|source_a, tail_a, history_a| {
            other.with_requests(|source_b, tail_b, history_b| {
                if guarded {
                    evaluate_guarded_paired_continued_episode_value(
                        &report_ctl(2033),
                        source_a,
                        tail_a,
                        source_b,
                        tail_b,
                        &frozen,
                        history_a,
                        history_b,
                        &self.base.market.bases,
                        &self.base.market.currencies,
                        &self.base.market.units,
                        DEFAULT_WORK_LIMIT,
                    )
                } else {
                    evaluate_paired_continued_episode_value(
                        &report_ctl(2033),
                        source_a,
                        tail_a,
                        source_b,
                        tail_b,
                        &frozen,
                        &self.base.market.bases,
                        &self.base.market.currencies,
                        &self.base.market.units,
                        DEFAULT_WORK_LIMIT,
                    )
                }
            })
        })
    }
}
