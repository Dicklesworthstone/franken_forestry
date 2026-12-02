use fforest_core::ids::{Digest32, LandbaseId, MemberId, RegionId, StandId, TenantId, WorldKind};
use fforest_core::kernelctl::{
    CancelProbe, DeterminismClass, KernelCtl, KernelStop, NeverCancel, WorkBudget,
};
use fforest_core::rand::seed_root;
use fforest_core::time::{DayOfYear, ForestTime, GrowthCalendar};
use fforest_growth::projection::{
    BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, ProjectionError, StepContext,
};
use fforest_growth::projection_batch::{
    PROJECTION_DETERMINISM, ProjectionBatchError, StandProjectionRequest, project_batch,
};
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};
use std::cell::Cell;

const LAW: Option<PartialCycleLaw> = Some(PartialCycleLaw::CompoundSurvivalLinearIncrements);

fn key(realization: u32, particle: u8, stand: &str) -> TreeListKey {
    TreeListKey {
        realization,
        particle,
        stand: StandId::new(stand).unwrap(),
    }
}

fn context(list: TreeListKey) -> StepContext {
    StepContext {
        world: WorldKind::Shadow {
            tenant: TenantId::new("projection-batch-fixture").unwrap(),
        },
        landbase: LandbaseId(Digest32([7; 32])),
        calendar: GrowthCalendar::new(
            DayOfYear::new(1, 1).unwrap(),
            RegionId::new("south").unwrap(),
        )
        .unwrap(),
        from: ForestTime::EPOCH,
        list,
    }
}

fn tree(rec_id: u32, tpa: f32) -> TreeRecord {
    TreeRecord {
        rec_id,
        species: 131,
        dbh_in: 10.,
        ht_ft: 20.,
        tpa,
        cr_pct: 51,
        origin: PackedOrigin::new(TreeOrigin::Planted, 2000).unwrap(),
        defect: 0,
        damage: 0,
    }
}

fn terms() -> FiveYearTerms {
    FiveYearTerms {
        rec_id: 9,
        dds_in2: 75.,
        bark_ratio: 0.5,
        height_increment_ft: 10.,
        mortality_probability: 1. - 0.8_f64.powi(5),
    }
}

struct Fixture {
    slab: WorldTreeSlab,
    contexts: Vec<StepContext>,
    terms: Vec<BoundFiveYearTerms>,
}

impl Fixture {
    fn with_keys(keys: Vec<TreeListKey>) -> Self {
        let contexts: Vec<_> = keys.into_iter().map(context).collect();
        let slab = WorldTreeSlab::new(
            contexts
                .iter()
                .enumerate()
                .map(|(i, ctx)| (ctx.list.clone(), vec![tree(9, 100. * (i + 1) as f32)]))
                .collect(),
        )
        .unwrap();
        let terms = contexts
            .iter()
            .map(|ctx| {
                BoundFiveYearTerms::bind(
                    &slab,
                    ctx.clone(),
                    MemberId::new("synthetic").unwrap(),
                    LAW,
                    vec![terms()],
                )
                .unwrap()
            })
            .collect();
        Self {
            slab,
            contexts,
            terms,
        }
    }

    fn two_stands() -> Self {
        Self::with_keys(vec![key(0, 0, "a"), key(0, 0, "b")])
    }

    fn request(&self, index: usize, years: u8) -> StandProjectionRequest<'_> {
        StandProjectionRequest {
            terms: &self.terms[index],
            context: &self.contexts[index],
            years,
        }
    }
}

fn ctl(probe: &dyn CancelProbe, stand_years: u64) -> KernelCtl<'_> {
    KernelCtl {
        seed: seed_root("projection-batch-fixture/v1", 7).1,
        now: ForestTime::EPOCH,
        budget: WorkBudget {
            stand_years,
            solver_iters: 7,
        },
        determinism: DeterminismClass::DeterministicPerIsa,
        cancel: probe,
    }
}

#[test]
fn complete_batch_matches_stand_kernel_and_has_canonical_order() {
    let f = Fixture::two_stands();
    let before = f.slab.digest();
    let control = ctl(&NeverCancel, 10);
    let forward = project_batch(&control, &f.slab, &[f.request(0, 1), f.request(1, 2)])
        .unwrap();
    let reverse = project_batch(&control, &f.slab, &[f.request(1, 2), f.request(0, 1)])
        .unwrap();
    assert_eq!(forward, reverse);
    assert_eq!(forward.charged_stand_years, 3);
    assert_eq!(
        forward.remaining_budget,
        WorkBudget {
            stand_years: 7,
            solver_iters: 7,
        }
    );
    assert_eq!(forward.determinism, DeterminismClass::DeterministicPerIsa);
    for (i, years) in [1, 2].into_iter().enumerate() {
        assert_eq!(
            forward.projections[i],
            f.terms[i].project(&f.slab, &f.contexts[i], years).unwrap()
        );
    }
    let annual = forward.projections[0].trees[0];
    assert_eq!(annual.dbh_in, 12.);
    assert_eq!(annual.ht_ft, 22.);
    assert!((annual.surviving_tpa - 80.).abs() < 1e-12);
    assert!((annual.mortality_tpa - 20.).abs() < 1e-12);
    assert_eq!(f.slab.digest(), before);
}

#[test]
fn budget_is_shared_across_stands_and_a_fresh_retry_is_complete() {
    let f = Fixture::two_stands();
    let before = f.slab.digest();
    let requests = [f.request(1, 2), f.request(0, 1)];
    assert_eq!(
        project_batch(&ctl(&NeverCancel, 2), &f.slab, &requests),
        Err(ProjectionBatchError::Stopped(KernelStop::BudgetExhausted {
            at_step: 1,
        }))
    );
    assert_eq!(f.slab.digest(), before);
    let retry = project_batch(&ctl(&NeverCancel, 3), &f.slab, &requests).unwrap();
    assert_eq!(retry.projections.len(), 2);
    assert_eq!(retry.charged_stand_years, 3);
    assert_eq!(retry.remaining_budget.stand_years, 0);
    assert_eq!(f.slab.digest(), before);
}

#[test]
fn charge_precedes_projection_and_original_projection_errors_are_retained() {
    let f = Fixture::two_stands();
    let mut mismatched = f.contexts[1].clone();
    mismatched.landbase = LandbaseId(Digest32([8; 32]));
    let requests = [
        StandProjectionRequest {
            terms: &f.terms[1],
            context: &mismatched,
            years: 1,
        },
        f.request(0, 1),
    ];
    assert_eq!(
        project_batch(&ctl(&NeverCancel, 1), &f.slab, &requests),
        Err(ProjectionBatchError::Stopped(KernelStop::BudgetExhausted {
            at_step: 1,
        }))
    );
    assert_eq!(
        project_batch(&ctl(&NeverCancel, 2), &f.slab, &requests),
        Err(ProjectionBatchError::Projection {
            list: f.contexts[1].list.clone(),
            error: ProjectionError::ContextMismatch,
        })
    );
}

#[test]
fn stale_later_stand_discards_prior_success_without_mutating_slab() {
    let mut f = Fixture::two_stands();
    f.slab
        .add_records(vec![(f.contexts[1].list.clone(), vec![tree(10, 1.)])])
        .unwrap();
    let before = f.slab.digest();
    assert!(f.terms[0].project(&f.slab, &f.contexts[0], 1).is_ok());
    assert_eq!(
        project_batch(
            &ctl(&NeverCancel, 2),
            &f.slab,
            &[f.request(1, 1), f.request(0, 1)],
        ),
        Err(ProjectionBatchError::Projection {
            list: f.contexts[1].list.clone(),
            error: ProjectionError::OpeningChanged,
        })
    );
    assert_eq!(f.slab.digest(), before);
}

#[test]
fn duplicate_lists_are_refused_but_distinct_realizations_and_particles_are_not() {
    let f = Fixture::with_keys(vec![
        key(1, 0, "same"),
        key(0, 1, "same"),
        key(0, 0, "same"),
    ]);
    assert_eq!(
        project_batch(
            &ctl(&NeverCancel, 3),
            &f.slab,
            &[f.request(0, 1), f.request(0, 2)],
        ),
        Err(ProjectionBatchError::DuplicateStand(
            f.contexts[0].list.clone()
        ))
    );
    let result = project_batch(
        &ctl(&NeverCancel, 3),
        &f.slab,
        &[f.request(0, 1), f.request(1, 1), f.request(2, 1)],
    )
    .unwrap();
    let lists: Vec<_> = result
        .projections
        .iter()
        .map(|projection| projection.context.list.clone())
        .collect();
    assert_eq!(
        lists,
        vec![key(0, 0, "same"), key(0, 1, "same"), key(1, 0, "same")]
    );
}

#[test]
fn logical_time_must_equal_every_supplied_opening_instant() {
    let f = Fixture::two_stands();
    let mut wrong_time = f.contexts[1].clone();
    wrong_time.from = ForestTime::from_micros(1);
    assert_eq!(
        project_batch(
            &ctl(&NeverCancel, 0),
            &f.slab,
            &[
                f.request(0, 1),
                StandProjectionRequest {
                    terms: &f.terms[1],
                    context: &wrong_time,
                    years: 1,
                },
            ],
        ),
        Err(ProjectionBatchError::LogicalTimeMismatch {
            list: wrong_time.list.clone(),
            now: ForestTime::EPOCH,
            from: wrong_time.from,
        })
    );
}

#[test]
fn invalid_years_and_undeclared_partial_cycles_preserve_projection_refusals() {
    let f = Fixture::two_stands();
    for years in [0, 6] {
        assert_eq!(
            project_batch(&ctl(&NeverCancel, 0), &f.slab, &[f.request(0, years)]),
            Err(ProjectionBatchError::Projection {
                list: f.contexts[0].list.clone(),
                error: ProjectionError::InvalidYears,
            })
        );
    }
    let full_cycle_only = BoundFiveYearTerms::bind(
        &f.slab,
        f.contexts[0].clone(),
        MemberId::new("full-cycle-only").unwrap(),
        None,
        vec![terms()],
    )
    .unwrap();
    let request = StandProjectionRequest {
        terms: &full_cycle_only,
        context: &f.contexts[0],
        years: 1,
    };
    assert_eq!(
        project_batch(&ctl(&NeverCancel, 5), &f.slab, &[request]),
        Err(ProjectionBatchError::Projection {
            list: f.contexts[0].list.clone(),
            error: ProjectionError::PartialCycleUndeclared,
        })
    );
    assert!(
        project_batch(
            &ctl(&NeverCancel, 5),
            &f.slab,
            &[StandProjectionRequest {
                years: 5,
                ..request
            }],
        )
        .is_ok()
    );
}

struct CancelOnPoll {
    stop_at: usize,
    polls: Cell<usize>,
}

impl CancelOnPoll {
    fn new(stop_at: usize) -> Self {
        Self {
            stop_at,
            polls: Cell::new(0),
        }
    }
}

impl CancelProbe for CancelOnPoll {
    fn requested(&self) -> bool {
        let poll = self.polls.get() + 1;
        self.polls.set(poll);
        poll >= self.stop_at
    }
}

#[test]
fn cancellation_before_work_between_stands_and_at_publication_returns_no_batch() {
    let f = Fixture::two_stands();
    let before = f.slab.digest();
    let requests = [f.request(1, 2), f.request(0, 1)];
    // Admission, before first stand, before second stand, final publication.
    for (stop_at, at_step) in [(1, 0), (2, 0), (3, 1), (4, 2)] {
        let probe = CancelOnPoll::new(stop_at);
        assert_eq!(
            project_batch(&ctl(&probe, 3), &f.slab, &requests),
            Err(ProjectionBatchError::Stopped(KernelStop::Cancelled {
                at_step,
            }))
        );
        assert_eq!(probe.polls.get(), stop_at);
        assert_eq!(f.slab.digest(), before);
    }
    let probe = CancelOnPoll::new(usize::MAX);
    let completed = project_batch(&ctl(&probe, 3), &f.slab, &requests).unwrap();
    assert_eq!(probe.polls.get(), requests.len() + 2);
    let retry = project_batch(&ctl(&NeverCancel, 3), &f.slab, &requests).unwrap();
    assert_eq!(completed, retry);
    assert_eq!(f.slab.digest(), before);
}

#[test]
fn native_math_is_never_admitted_as_exact_or_bitwise_portable() {
    let f = Fixture::two_stands();
    for required in [DeterminismClass::Exact, DeterminismClass::BitwisePortable] {
        let mut control = ctl(&NeverCancel, 1);
        control.determinism = required;
        assert_eq!(
            project_batch(&control, &f.slab, &[f.request(0, 1)]),
            Err(ProjectionBatchError::UnsupportedDeterminism {
                required,
                available: DeterminismClass::DeterministicPerIsa,
            })
        );
    }
    for required in [
        DeterminismClass::DeterministicPerIsa,
        DeterminismClass::ThreadVariant,
    ] {
        let mut control = ctl(&NeverCancel, 1);
        control.determinism = required;
        let result = project_batch(&control, &f.slab, &[f.request(0, 1)]).unwrap();
        assert_eq!(result.determinism, PROJECTION_DETERMINISM);
        assert!(result.determinism.satisfies(required));
        assert_eq!(control.determinism, required);
    }
}

#[test]
fn empty_batch_spends_nothing_and_still_checks_cancellation() {
    let f = Fixture::two_stands();
    let control = ctl(&NeverCancel, 0);
    let result = project_batch(&control, &f.slab, &[]).unwrap();
    assert!(result.projections.is_empty());
    assert_eq!(result.charged_stand_years, 0);
    assert_eq!(result.remaining_budget, control.budget);
    let probe = CancelOnPoll::new(2);
    assert_eq!(
        project_batch(&ctl(&probe, 0), &f.slab, &[]),
        Err(ProjectionBatchError::Stopped(KernelStop::Cancelled {
            at_step: 0,
        }))
    );
    assert_eq!(probe.polls.get(), 2);
}
