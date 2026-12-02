use fforest_core::canonical::{Canonical, Value};
use fforest_core::ids::{CellId, Digest32, RealizationIdx, RealizationSpaceId, TileId};
use fforest_core::kernelctl::*;
use fforest_core::rand::{DrawIdentity, DrawLink, PhiloxKey, draw, seed_root};
use fforest_core::refusal::{ExitCode, REF_110, Refusal};
use fforest_core::time::ForestTime;
use std::cell::Cell;

fn ctl(probe: &dyn CancelProbe, budget: WorkBudget) -> KernelCtl<'_> {
    KernelCtl {
        seed: seed_root("kernel-control-fixture/v1", 7).1,
        now: ForestTime::EPOCH,
        budget,
        determinism: DeterminismClass::BitwisePortable,
        cancel: probe,
    }
}

#[test]
fn determinism_guarantees_have_the_prescribed_order_and_codec() {
    let classes = [
        DeterminismClass::Exact,
        DeterminismClass::BitwisePortable,
        DeterminismClass::DeterministicPerIsa,
        DeterminismClass::ThreadVariant,
    ];
    for (i, actual) in classes.iter().copied().enumerate() {
        for (j, required) in classes.iter().copied().enumerate() {
            assert_eq!(actual.satisfies(required), i <= j);
        }
        assert_eq!(DeterminismClass::from_name(actual.name()), Some(actual));
        assert_eq!(DeterminismClass::from_value(&actual.to_value()), Ok(actual));
        assert_eq!(actual.certifiable(), i != 3);
    }
    assert!(DeterminismClass::from_value(&Value::str("bitwiseportable")).is_err());
    assert!(DeterminismClass::from_value(&Value::Int(0)).is_err());
}

#[test]
fn math_path_follows_class() {
    for class in [DeterminismClass::Exact, DeterminismClass::BitwisePortable] {
        assert_eq!(math_path(class, false), MathPath::Det);
        assert_eq!(math_path(class, true), MathPath::Det);
    }
    for class in [
        DeterminismClass::DeterministicPerIsa,
        DeterminismClass::ThreadVariant,
    ] {
        assert_eq!(math_path(class, false), MathPath::Det);
        assert_eq!(math_path(class, true), MathPath::Isa);
    }
    let control = ctl(&NeverCancel, WorkBudget::ZERO);
    assert_eq!(control.math_path(true), MathPath::Det);
}

#[test]
fn mixed_budget_charge_is_atomic_and_failure_stays_latched() {
    let control = ctl(
        &NeverCancel,
        WorkBudget {
            stand_years: 10,
            solver_iters: 4,
        },
    );
    let mut meter = control.meter();
    meter.step_stand_years(3).unwrap();
    meter.step_solver_iters(2).unwrap();
    let before = meter.remaining();
    let stop = meter
        .charge(WorkBudget {
            stand_years: 4,
            solver_iters: 3,
        })
        .unwrap_err();
    assert_eq!(stop, KernelStop::BudgetExhausted { at_step: 2 });
    assert_eq!(meter.remaining(), before);
    assert_eq!(meter.completed_steps(), 2);
    assert_eq!(meter.step_stand_years(1), Err(stop.clone()));
    assert_eq!(meter.checkpoint(), Err(stop));
    assert_eq!(meter.remaining(), before);
}

#[test]
fn every_dimension_exhausts_before_the_next_step_without_overflow() {
    for stand in [false, true] {
        let budget = WorkBudget {
            stand_years: if stand { u64::MAX } else { 0 },
            solver_iters: if stand { 0 } else { u64::MAX },
        };
        let control = ctl(&NeverCancel, budget);
        let mut meter = control.meter();
        meter.charge(WorkBudget::ZERO).unwrap();
        assert_eq!(meter.completed_steps(), 0);
        meter.charge(budget).unwrap();
        assert_eq!(meter.remaining(), WorkBudget::ZERO);
        assert_eq!(meter.completed_steps(), 1);
        let next = if stand {
            meter.step_stand_years(1)
        } else {
            meter.step_solver_iters(1)
        };
        assert_eq!(next, Err(KernelStop::BudgetExhausted { at_step: 1 }));
        assert_eq!(meter.remaining(), WorkBudget::ZERO);
    }
}

struct Toggle(Cell<bool>);
impl CancelProbe for Toggle {
    fn requested(&self) -> bool {
        self.0.get()
    }
}

#[test]
fn cancellation_precedes_budget_checks_and_cannot_be_cleared_in_place() {
    let probe = Toggle(Cell::new(true));
    let control = ctl(&probe, WorkBudget::ZERO);
    let mut meter = control.meter();
    let stop = KernelStop::Cancelled { at_step: 0 };
    assert_eq!(meter.step_stand_years(1), Err(stop.clone()));
    probe.0.set(false);
    assert_eq!(meter.charge(WorkBudget::ZERO), Err(stop.clone()));
    assert_eq!(meter.remaining(), WorkBudget::ZERO);
    assert_eq!(stop.exit(), ExitCode(4));
    assert_eq!(
        KernelStop::BudgetExhausted { at_step: 0 }.exit(),
        ExitCode(4)
    );
}

#[test]
fn domain_refusals_keep_their_original_code_and_exit() {
    let refusal = Refusal::at(REF_110, "kernel.fixture").unwrap();
    let stop = KernelStop::from(refusal.clone());
    assert_eq!(stop, KernelStop::Refused(refusal));
    assert_eq!(stop.exit(), ExitCode(2));
}

fn identity(entity: &str) -> DrawIdentity {
    DrawIdentity {
        space: RealizationSpaceId(Digest32([19; 32])),
        r: RealizationIdx(3),
        family: "hazard".into(),
        member: "synthetic".into(),
        entity: entity.into(),
        link: DrawLink::None,
    }
}

struct StandDraws;
impl Kernel for StandDraws {
    type Input = Vec<DrawIdentity>;
    type Out = Vec<(String, [u32; 4])>;

    fn run(&self, ctl: &KernelCtl<'_>, input: &Self::Input) -> Result<Self::Out, KernelStop> {
        let mut meter = ctl.meter();
        let mut output = Vec::new();
        for id in input {
            meter.step_stand_years(1)?;
            let identity_key = PhiloxKey::derive(id, 42).unwrap();
            output.push((
                id.entity.clone(),
                draw(&draw_key(&ctl.seed, &identity_key), 0),
            ));
        }
        output.sort_by(|a, b| a.0.cmp(&b.0));
        meter.checkpoint()?;
        Ok(output)
    }
}

#[test]
fn replicate_composition_keeps_common_random_numbers_under_reordering() {
    let input = vec![identity("stand-a"), identity("stand-b")];
    let control = ctl(
        &NeverCancel,
        WorkBudget {
            stand_years: 2,
            solver_iters: 0,
        },
    );
    let expected = StandDraws.run(&control, &input).unwrap();
    let mut reversed = input.clone();
    reversed.reverse();
    assert_eq!(StandDraws.run(&control, &reversed).unwrap(), expected);
    assert_eq!(StandDraws.run(&control, &input).unwrap(), expected);
    let another = KernelCtl {
        seed: seed_root("kernel-control-fixture/another", 7).1,
        ..control
    };
    assert_ne!(StandDraws.run(&another, &input).unwrap(), expected);

    let identity_key = PhiloxKey::derive(&input[0], 42).unwrap();
    let key = draw_key(&control.seed, &identity_key);
    assert_eq!(key.kernel, 42);
    assert_ne!(key.key12(), identity_key.key12());
    let other_kernel = draw_key(
        &control.seed,
        &PhiloxKey {
            kernel: 99,
            ..identity_key
        },
    );
    assert_eq!(key.key12(), other_kernel.key12());
    assert_ne!(draw(&key, 0), draw(&other_kernel, 0));
}

struct CancelOnPoll {
    polls: Cell<u32>,
    at: u32,
}
impl CancelProbe for CancelOnPoll {
    fn requested(&self) -> bool {
        let poll = self.polls.get() + 1;
        self.polls.set(poll);
        poll >= self.at
    }
}

#[test]
fn incomplete_runs_return_no_output_even_when_cancelled_at_publication() {
    let input = vec![identity("a"), identity("b"), identity("c")];
    for at in 1..=4 {
        let probe = CancelOnPoll {
            polls: Cell::new(0),
            at,
        };
        let control = ctl(
            &probe,
            WorkBudget {
                stand_years: 3,
                solver_iters: 0,
            },
        );
        assert_eq!(
            StandDraws.run(&control, &input),
            Err(KernelStop::Cancelled {
                at_step: u64::from(at - 1)
            })
        );
    }
    let control = ctl(
        &NeverCancel,
        WorkBudget {
            stand_years: 2,
            solver_iters: 0,
        },
    );
    assert_eq!(
        StandDraws.run(&control, &input),
        Err(KernelStop::BudgetExhausted { at_step: 2 })
    );
    let retry = KernelCtl {
        budget: WorkBudget {
            stand_years: 3,
            solver_iters: 0,
        },
        ..control
    };
    assert_eq!(StandDraws.run(&retry, &input).unwrap().len(), 3);
}

#[test]
fn mill_rank_material_retains_the_explicit_haul_cell_order() {
    let cells = vec![
        CellId {
            tile: TileId { y: -2, x: 1 },
            row: 3,
            col: 4,
        },
        CellId {
            tile: TileId { y: -2, x: 1 },
            row: 1,
            col: 2,
        },
    ];
    let rank_key = seed_root("mill-rank-fixture", 13).1;
    let value = fforest_core::data_contract::MillRankKey {
        rank_key,
        haul_cells: cells.clone(),
    };
    assert_eq!(value.rank_key, rank_key);
    assert_eq!(value.haul_cells, cells);
}
