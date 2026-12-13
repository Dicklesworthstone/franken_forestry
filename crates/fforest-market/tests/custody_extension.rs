#[allow(dead_code)]
#[path = "../examples/custody_probe.rs"]
mod fixture;

use fforest_core::{
    ids::WorldId,
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    units::MeasUnit,
};
use fforest_market::woodflow::*;
use fixture::{Fixture, day, digest, id, location, source};

fn check(later: &CustodyState, previous: &CustodyState) -> Result<u64, HaulError> {
    later.check_replay_extension(previous, DEFAULT_WORK_LIMIT)
}

#[test]
fn inherited_stock_can_split_move_deliver_and_dispose_without_losing_ancestry() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let previous = f
        .replay(
            &opening,
            12,
            vec![
                f.event(
                    100,
                    11,
                    CustodyAction::Split {
                        lot: id(1),
                        children: vec![
                            LotShare::new(id(2), f.q(40)),
                            LotShare::new(id(3), f.q(60)),
                        ],
                    },
                ),
                f.event(
                    101,
                    12,
                    CustodyAction::AcceptedDelivery {
                        lot: id(2),
                        route: f.route("landing", "mill", 500),
                        acceptance: source(501),
                    },
                ),
            ],
        )
        .unwrap()
        .into_next_state();
    let before = previous.p8_bytes().unwrap();
    let later = f
        .replay(
            &previous,
            20,
            vec![
                f.event(
                    102,
                    13,
                    CustodyAction::Move {
                        lot: id(3),
                        to: location("yard", CustodyStage::Yard),
                        route: f.route("landing", "yard", 502),
                    },
                ),
                f.event(
                    103,
                    14,
                    CustodyAction::Split {
                        lot: id(3),
                        children: vec![
                            LotShare::new(id(4), f.q(10)),
                            LotShare::new(id(5), f.q(50)),
                        ],
                    },
                ),
                f.event(
                    104,
                    15,
                    CustodyAction::AcceptedDelivery {
                        lot: id(4),
                        route: f.route("yard", "mill", 503),
                        acceptance: source(504),
                    },
                ),
                f.event(
                    105,
                    16,
                    CustodyAction::Dispose {
                        lot: id(5),
                        kind: CustodyDisposalKind::Casualty,
                        route: f.route("yard", "yard", 505),
                    },
                ),
            ],
        )
        .unwrap()
        .into_next_state();

    assert!(check(&later, &previous).unwrap() > 0);
    assert!(later.active_lots().is_empty());
    assert_eq!(later.exits().len(), 3);
    assert_eq!(later.exits()[0], previous.exits()[0]);
    assert_eq!(later.origin_lots(), previous.origin_lots());
    assert_eq!(previous.p8_bytes().unwrap(), before);
    for exit in later.exits() {
        assert_eq!(exit.lot().cohorts()[0].origin(), id(1));
        assert_eq!(exit.lot().cohorts()[0].cut_at(), day(0));
    }
    assert_eq!(
        later.origin_lots()[&id(1)].quantity().fraction(),
        &WideFrac::integer(100)
    );
}

#[test]
fn unchanged_inventory_and_accepted_exits_survive_time_advance_with_exact_budget() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0), f.lot(2, 40, 0)], 10);
    let previous = f
        .replay(
            &opening,
            12,
            vec![f.event(
                100,
                11,
                CustodyAction::AcceptedDelivery {
                    lot: id(1),
                    route: f.route("landing", "mill", 500),
                    acceptance: source(501),
                },
            )],
        )
        .unwrap()
        .into_next_state();
    let later = f.replay(&previous, 20, vec![]).unwrap().into_next_state();
    let before = later.digest().unwrap();
    let used = check(&later, &previous).unwrap();
    assert_eq!(later.check_replay_extension(&previous, used).unwrap(), used);
    assert_eq!(
        later
            .check_replay_extension(&previous, used - 1)
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert_eq!(
        later
            .check_replay_extension(&previous, 0)
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert_eq!(
        later
            .check_replay_extension(&previous, DEFAULT_WORK_LIMIT + 1)
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert!(check(&previous, &previous).is_ok());
    assert_eq!(later.active_lots(), previous.active_lots());
    assert_eq!(later.exits(), previous.exits());
    assert_eq!(later.digest().unwrap(), before);
}

#[test]
fn equivalent_current_inventory_does_not_allow_rewriting_or_reordering_old_events() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0), f.lot(2, 40, 0)], 10);
    let events: Vec<_> = [1, 2]
        .into_iter()
        .map(|lot| {
            f.event(
                100 + lot,
                11,
                CustodyAction::Move {
                    lot: id(lot),
                    to: location("yard", CustodyStage::Yard),
                    route: f.route("landing", "yard", 500 + lot),
                },
            )
        })
        .collect();
    let previous = f
        .replay(&opening, 12, events.clone())
        .unwrap()
        .into_next_state();
    let mut rewritten = events.clone();
    rewritten[0].evidence = source(999);
    let later = f.replay(&opening, 20, rewritten).unwrap().into_next_state();
    assert_eq!(later.active_lots(), previous.active_lots());
    assert_eq!(check(&later, &previous).unwrap_err().code().0, 218);

    let later = f
        .replay(&opening, 20, events.into_iter().rev().collect())
        .unwrap()
        .into_next_state();
    assert_eq!(later.active_lots(), previous.active_lots());
    assert_eq!(check(&later, &previous).unwrap_err().code().0, 218);
}

#[test]
fn new_events_at_or_before_the_closed_boundary_are_not_a_continuation() {
    let f = Fixture::new();
    let seed = f.lot(1, 100, 0);
    let previous = f.state(std::slice::from_ref(&seed), 10);
    for at in [9, 10] {
        let earlier = f.state(std::slice::from_ref(&seed), 1);
        let later = f
            .replay(
                &earlier,
                20,
                vec![f.event(
                    100,
                    at,
                    CustodyAction::Move {
                        lot: id(1),
                        to: location("yard", CustodyStage::Yard),
                        route: f.route("landing", "yard", 500),
                    },
                )],
            )
            .unwrap()
            .into_next_state();
        assert_eq!(check(&later, &previous).unwrap_err().code().0, 210);
    }
}

#[test]
fn replacement_openings_cannot_erase_sources_resurrect_stock_or_seed_new_quantity() {
    let f = Fixture::new();
    let seed = f.lot(1, 100, 0);
    let previous = f.state(std::slice::from_ref(&seed), 10);
    for later in [
        f.state(&[], 20),
        f.state(&[f.lot(1, 99, 0)], 20),
        f.state(&[seed.clone(), f.lot(2, 40, 12)], 20),
    ] {
        assert_eq!(check(&later, &previous).unwrap_err().code().0, 218);
    }

    let delivered = f
        .replay(
            &previous,
            12,
            vec![f.event(
                100,
                11,
                CustodyAction::AcceptedDelivery {
                    lot: id(1),
                    route: f.route("landing", "mill", 500),
                    acceptance: source(501),
                },
            )],
        )
        .unwrap()
        .into_next_state();
    let reset = f.state(&[seed], 20);
    assert_eq!(check(&reset, &delivered).unwrap_err().code().0, 218);
    assert_eq!(
        check(&f.state(&[], 20), &delivered).unwrap_err().code().0,
        218
    );
}

#[test]
fn world_coordinate_and_snapshot_boundaries_cannot_be_replaced() {
    let f = Fixture::new();
    let previous = f.state(&[], 10);
    let mut other = Fixture::new();
    if let fforest_core::ids::WorldKind::Sim { ref mut world, .. } = other.world {
        *world = WorldId(digest(999));
    }
    assert_eq!(
        check(&other.state(&[], 20), &previous)
            .unwrap_err()
            .code()
            .0,
        114
    );
    let coordinate =
        CustodyContext::new(f.world.clone(), MeasUnit(4), f.method.clone(), &f.registry).unwrap();
    let changed = CustodyState::new(
        coordinate,
        day(20),
        day(20),
        &[],
        &f.registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(check(&changed, &previous).unwrap_err().code().0, 107);
    assert_eq!(
        check(&f.state(&[], 9), &previous).unwrap_err().code().0,
        210
    );
    let known_later = CustodyState::new(
        f.context(),
        day(10),
        day(30),
        &[],
        &f.registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(
        check(&f.state(&[], 20), &known_later).unwrap_err().code().0,
        210
    );
}
