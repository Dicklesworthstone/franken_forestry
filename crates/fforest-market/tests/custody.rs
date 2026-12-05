#[allow(dead_code)]
#[path = "../examples/custody_probe.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{MethodEditionId, ScaleTicketRef, WorldId, WorldKind},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    units::{EvidenceClass, MeasUnit, MeasurandId, MeasuredQty, UnitRegistry},
};
use fforest_market::woodflow::*;
use fixture::{Fixture, day, digest, id, location, source};

fn frac(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    )
    .unwrap()
}
fn amount(value: &MeasuredQty, expected: i128) {
    assert_eq!(value.fraction(), &WideFrac::integer(expected));
}
#[allow(clippy::too_many_arguments)]
fn split(
    f: &Fixture,
    event: u64,
    at: i64,
    parent: u64,
    a: u64,
    aq: i128,
    b: u64,
    bq: i128,
) -> CustodyEvent {
    f.event(
        event,
        at,
        CustodyAction::Split {
            lot: id(parent),
            children: vec![LotShare::new(id(a), f.q(aq)), LotShare::new(id(b), f.q(bq))],
        },
    )
}

#[test]
fn twelve_distinct_split_merge_chains_conserve_sources_and_physical_stock() {
    let f = Fixture::new();
    for n in 1_u64..=12 {
        let opening = f.state(&[f.lot(1, 100 + i128::from(n), 0)], 10);
        let mut events = vec![
            split(&f, 100, 11, 1, 2, 10 + i128::from(n), 3, 90),
            f.event(
                101,
                12,
                CustodyAction::Move {
                    lot: id(2),
                    to: location("yard", CustodyStage::Yard),
                    route: f.route("landing", "yard", 500),
                },
            ),
            f.event(
                102,
                12,
                CustodyAction::Move {
                    lot: id(3),
                    to: location("yard", CustodyStage::Yard),
                    route: f.route("landing", "yard", 501),
                },
            ),
            f.event(
                103,
                13,
                CustodyAction::Scale {
                    lot: id(2),
                    ticket: ScaleTicketRef::new(format!("scale-{n}")).unwrap(),
                },
            ),
            f.event(
                104,
                13,
                CustodyAction::Reject {
                    lot: id(3),
                    reason: CustodyRejectReason::QuotaFull,
                },
            ),
            f.event(
                105,
                14,
                CustodyAction::Merge {
                    lots: vec![id(3), id(2)],
                    out: id(4),
                },
            ),
            split(&f, 106, 15, 4, 5, 30, 6, 70 + i128::from(n)),
            f.event(
                107,
                16,
                CustodyAction::AcceptedDelivery {
                    lot: id(5),
                    route: f.route("yard", "mill", 502),
                    acceptance: source(503),
                },
            ),
        ];
        if n % 2 == 0 {
            events.push(f.event(
                108,
                17,
                CustodyAction::Dispose {
                    lot: id(6),
                    kind: CustodyDisposalKind::Casualty,
                    route: f.route("yard", "yard", 504),
                },
            ));
        }
        let result = f.replay(&opening, 18, events).unwrap();
        amount(result.opening_quantity(), 100 + i128::from(n));
        amount(result.delivered(), 30);
        amount(
            result.disposed(),
            if n % 2 == 0 { 70 + i128::from(n) } else { 0 },
        );
        amount(
            result.closing_quantity(),
            if n % 2 == 0 { 0 } else { 70 + i128::from(n) },
        );
        for lot in result
            .next_state()
            .active_lots()
            .values()
            .chain(result.next_state().exits().iter().map(CustodyExit::lot))
        {
            assert_eq!(lot.cohorts().len(), 1);
            assert_eq!(lot.cohorts()[0].origin(), id(1));
            assert_eq!(lot.cohorts()[0].cut_at(), day(0));
            assert_eq!(lot.cohorts()[0].created_at(), day(1));
        }
        assert!(opening.lot(id(1)).is_some());
        canonical::decode(&result.p8_bytes().unwrap()).unwrap();
    }
}

#[test]
fn twelve_planted_split_residuals_refuse_owner_code_and_never_mutate_opening() {
    let f = Fixture::new();
    for n in 1_i128..=12 {
        let opening = f.state(&[f.lot(1, 100, 0)], 10);
        let before = opening.p8_bytes().unwrap();
        let result = f.replay(&opening, 12, vec![split(&f, 100, 11, 1, 2, n, 3, 101 - n)]);
        assert_eq!(result.unwrap_err().code().0, 165);
        assert_eq!(opening.p8_bytes().unwrap(), before);
    }
}

#[test]
fn failure_after_a_valid_event_is_atomic() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let before = opening.digest().unwrap();
    let result = f.replay(
        &opening,
        12,
        vec![
            f.event(
                100,
                11,
                CustodyAction::Move {
                    lot: id(1),
                    to: location("yard", CustodyStage::Yard),
                    route: f.route("landing", "yard", 500),
                },
            ),
            split(&f, 101, 12, 1, 2, 60, 3, 39),
        ],
    );
    assert_eq!(result.unwrap_err().code().0, 165);
    assert_eq!(opening.digest().unwrap(), before);
    assert_eq!(
        opening.lot(id(1)).unwrap().location().node.as_str(),
        "landing"
    );
    assert!(opening.history().is_empty());
}

#[test]
fn merge_preserves_unequal_original_cut_clocks_and_original_sources() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 60, 0), f.lot(2, 40, 5)], 10);
    let result = f
        .replay(
            &opening,
            11,
            vec![f.event(
                100,
                11,
                CustodyAction::Merge {
                    lots: vec![id(2), id(1)],
                    out: id(3),
                },
            )],
        )
        .unwrap();
    let lot = result.next_state().lot(id(3)).unwrap();
    assert_eq!(lot.created_at(), day(11));
    assert_eq!(lot.state_valid_from(), day(11));
    amount(lot.quantity(), 100);
    assert_eq!(
        lot.cohorts()
            .iter()
            .map(|c| (c.origin(), c.cut_at()))
            .collect::<Vec<_>>(),
        vec![(id(1), day(0)), (id(2), day(5))]
    );
    assert_eq!(lot.cohorts()[0].source(), &source(1001));
    assert_eq!(lot.cohorts()[1].source(), &source(1002));
}

#[test]
fn mixed_cohort_split_requires_explicit_conserving_attribution() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 60, 0), f.lot(2, 40, 5)], 10);
    let merged = f
        .replay(
            &opening,
            11,
            vec![f.event(
                100,
                11,
                CustodyAction::Merge {
                    lots: vec![id(1), id(2)],
                    out: id(3),
                },
            )],
        )
        .unwrap();
    assert_eq!(
        f.replay(
            merged.next_state(),
            12,
            vec![split(&f, 101, 12, 3, 4, 50, 5, 50)]
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    let child = |key| LotShare {
        id: id(key),
        quantity: f.q(50),
        cohorts: Some(vec![
            CohortShare {
                origin: id(1),
                quantity: f.q(30),
            },
            CohortShare {
                origin: id(2),
                quantity: f.q(20),
            },
        ]),
    };
    let result = f
        .replay(
            merged.next_state(),
            12,
            vec![f.event(
                101,
                12,
                CustodyAction::Split {
                    lot: id(3),
                    children: vec![child(4), child(5)],
                },
            )],
        )
        .unwrap();
    for lot in result.next_state().active_lots().values() {
        assert_eq!(lot.cohorts().len(), 2);
        amount(lot.cohorts()[0].quantity(), 30);
        amount(lot.cohorts()[1].quantity(), 20);
    }
    let wrong = vec![
        LotShare {
            id: id(4),
            quantity: f.q(50),
            cohorts: Some(vec![
                CohortShare {
                    origin: id(1),
                    quantity: f.q(31),
                },
                CohortShare {
                    origin: id(2),
                    quantity: f.q(19),
                },
            ]),
        },
        child(5),
    ];
    // Total 100 still balances, but the original 60/40 source split does not.
    assert_eq!(
        f.replay(
            merged.next_state(),
            12,
            vec![f.event(
                102,
                12,
                CustodyAction::Split {
                    lot: id(3),
                    children: wrong
                }
            )]
        )
        .unwrap_err()
        .code()
        .0,
        165
    );
}

#[test]
fn stage_moves_preserve_quantity_source_and_causal_start() {
    let f = Fixture::new();
    let initial = f.lot(1, 100, 0);
    let opening = f.state(std::slice::from_ref(&initial), 10);
    assert_eq!(initial.state_valid_from(), day(1));
    let result = f
        .replay(
            &opening,
            11,
            vec![f.event(
                100,
                11,
                CustodyAction::Move {
                    lot: id(1),
                    to: location("yard", CustodyStage::Yard),
                    route: f.route("landing", "yard", 500),
                },
            )],
        )
        .unwrap();
    let moved = result.next_state().lot(id(1)).unwrap();
    assert_eq!(moved.location().stage, CustodyStage::Yard);
    assert_eq!(moved.created_at(), initial.created_at());
    assert_eq!(moved.state_valid_from(), day(11));
    assert_eq!(moved.cohorts(), initial.cohorts());
    assert_eq!(moved.quantity(), initial.quantity());
}

#[test]
fn current_snapshot_validity_binds_movement_time_without_restarting_cut_clock() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let move_at = |at| {
        f.replay(
            &opening,
            at,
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
    };
    let early = move_at(11);
    let late = move_at(12);
    let early_lot = early.next_state().lot(id(1)).unwrap();
    let late_lot = late.next_state().lot(id(1)).unwrap();
    assert_eq!(early_lot.state_valid_from(), day(11));
    assert_eq!(late_lot.state_valid_from(), day(12));
    assert_eq!(early_lot.created_at(), late_lot.created_at());
    assert_eq!(early_lot.cohorts(), late_lot.cohorts());
    assert_ne!(early_lot.digest().unwrap(), late_lot.digest().unwrap());
    assert_eq!(early_lot.cohorts()[0].cut_at(), day(0));
}

#[test]
fn scale_and_rejection_add_history_without_changing_stock() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let ticket = ScaleTicketRef::new("scale-100").unwrap();
    let result = f
        .replay(
            &opening,
            12,
            vec![
                f.event(
                    100,
                    11,
                    CustodyAction::Scale {
                        lot: id(1),
                        ticket: ticket.clone(),
                    },
                ),
                f.event(
                    101,
                    12,
                    CustodyAction::Reject {
                        lot: id(1),
                        reason: CustodyRejectReason::Stain,
                    },
                ),
            ],
        )
        .unwrap();
    amount(result.closing_quantity(), 100);
    assert!(
        result
            .next_state()
            .lot(id(1))
            .unwrap()
            .tickets()
            .contains(&ticket)
    );
    assert_eq!(
        result.next_state().lot(id(1)).unwrap().state_valid_from(),
        day(12)
    );
    assert_eq!(result.next_state().history().len(), 2);
    assert_eq!(
        f.replay(
            result.next_state(),
            13,
            vec![f.event(102, 13, CustodyAction::Scale { lot: id(1), ticket })]
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
}

#[test]
fn accepted_delivery_and_dated_disposal_account_for_every_exit() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 60, 0), f.lot(2, 40, 0)], 10);
    let result = f
        .replay(
            &opening,
            12,
            vec![
                f.event(
                    100,
                    11,
                    CustodyAction::AcceptedDelivery {
                        lot: id(1),
                        route: f.route("landing", "mill", 500),
                        acceptance: source(501),
                    },
                ),
                f.event(
                    101,
                    12,
                    CustodyAction::Dispose {
                        lot: id(2),
                        kind: CustodyDisposalKind::Casualty,
                        route: f.route("landing", "landing", 502),
                    },
                ),
            ],
        )
        .unwrap();
    amount(result.delivered(), 60);
    amount(result.disposed(), 40);
    amount(result.closing_quantity(), 0);
    assert!(result.next_state().active_lots().is_empty());
    assert_eq!(
        result.next_state().exits()[0].acceptance(),
        Some(&source(501))
    );
    assert_eq!(
        result.next_state().exits()[0].lot().state_valid_from(),
        day(11)
    );
    assert_eq!(
        result.next_state().exits()[1].lot().state_valid_from(),
        day(12)
    );
    assert_eq!(result.next_state().exits()[1].at(), day(12));
    assert_eq!(result.next_state().exits()[1].route().digest, digest(502));
    check_custody_closing(result.next_state(), &[], &f.registry, DEFAULT_WORK_LIMIT).unwrap();
}

#[test]
fn expiry_or_elapsed_time_never_erases_physical_stock() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let result = f.replay(&opening, 1000, vec![]).unwrap();
    amount(result.closing_quantity(), 100);
    assert_eq!(
        result.next_state().lot(id(1)).unwrap().cohorts()[0].cut_at(),
        day(0)
    );
    assert!(result.next_state().exits().is_empty());
}

#[test]
fn unexplained_closing_decreases_refuse_167_and_surpluses_refuse_165() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    assert_eq!(
        check_custody_closing(&opening, &[], &f.registry, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        167
    );
    assert_eq!(
        check_custody_closing(
            &opening,
            &[f.lot(1, 99, 0)],
            &f.registry,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        167
    );
    assert_eq!(
        check_custody_closing(
            &opening,
            &[f.lot(1, 101, 0)],
            &f.registry,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        165
    );
    check_custody_closing(
        &opening,
        &[f.lot(1, 100, 0)],
        &f.registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
}

#[test]
fn retired_ids_cannot_be_used_or_resurrected_and_unknown_ids_are_distinct() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let first = f
        .replay(&opening, 11, vec![split(&f, 100, 11, 1, 2, 60, 3, 40)])
        .unwrap();
    let unknown = |key| {
        f.event(
            101,
            12,
            CustodyAction::Reject {
                lot: id(key),
                reason: CustodyRejectReason::GateClosed,
            },
        )
    };
    assert_eq!(
        f.replay(first.next_state(), 12, vec![unknown(999)])
            .unwrap_err()
            .code()
            .0,
        110
    );
    assert_eq!(
        f.replay(first.next_state(), 12, vec![unknown(1)])
            .unwrap_err()
            .code()
            .0,
        218
    );
    assert_eq!(
        f.replay(
            first.next_state(),
            12,
            vec![split(&f, 102, 12, 2, 1, 30, 4, 30)]
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
}

#[test]
fn duplicate_ids_events_and_replayed_events_refuse() {
    let f = Fixture::new();
    let lot = f.lot(1, 100, 0);
    assert_eq!(
        CustodyState::new(
            f.context(),
            day(10),
            day(10),
            &[lot.clone(), lot],
            &f.registry,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    assert_eq!(
        f.replay(&opening, 11, vec![split(&f, 100, 11, 1, 2, 60, 2, 40)])
            .unwrap_err()
            .code()
            .0,
        218
    );
    let event = f.event(
        100,
        11,
        CustodyAction::Reject {
            lot: id(1),
            reason: CustodyRejectReason::Stain,
        },
    );
    assert_eq!(
        f.replay(&opening, 11, vec![event.clone(), event.clone()])
            .unwrap_err()
            .code()
            .0,
        218
    );
    let result = f.replay(&opening, 11, vec![event.clone()]).unwrap();
    assert_eq!(
        f.replay(result.next_state(), 12, vec![event])
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn merge_rejects_location_stage_product_and_duplicate_input_conflicts() {
    let f = Fixture::new();
    let first = f.lot(1, 60, 0);
    let other = |product, place| {
        CustodyLot::new(
            CutLotInput {
                id: id(2),
                world: f.world.clone(),
                product,
                quantity: f.q(40),
                location: place,
                cut_at: day(0),
                created_at: day(1),
                available_at: day(1),
                source: source(1002),
            },
            &f.registry,
        )
        .unwrap()
    };
    for second in [
        other(digest(801), location("landing", CustodyStage::Landing)),
        other(
            digest(800),
            location("another-landing", CustodyStage::Landing),
        ),
        other(digest(800), location("landing", CustodyStage::Yard)),
    ] {
        let opening = f.state(&[first.clone(), second], 10);
        assert_eq!(
            f.replay(
                &opening,
                11,
                vec![f.event(
                    100,
                    11,
                    CustodyAction::Merge {
                        lots: vec![id(1), id(2)],
                        out: id(3)
                    }
                )]
            )
            .unwrap_err()
            .code()
            .0,
            210
        );
    }
    let opening = f.state(&[first], 10);
    assert_eq!(
        f.replay(
            &opening,
            11,
            vec![f.event(
                100,
                11,
                CustodyAction::Merge {
                    lots: vec![id(1), id(1)],
                    out: id(2)
                }
            )]
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
}

#[test]
fn complete_world_identity_is_checked_including_sim_commitment() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let WorldKind::Sim { truth, .. } = &f.world else {
        unreachable!()
    };
    let mut batch = f.batch(11, vec![]);
    batch.world = WorldKind::Sim {
        world: WorldId(digest(999)),
        truth: truth.clone(),
    };
    assert_eq!(
        replay_custody(&opening, &batch, &f.registry, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        114
    );
    let mut event = f.event(
        100,
        11,
        CustodyAction::Reject {
            lot: id(1),
            reason: CustodyRejectReason::Stain,
        },
    );
    event.world = batch.world;
    assert_eq!(
        f.replay(&opening, 11, vec![event]).unwrap_err().code().0,
        114
    );
}

#[test]
fn declared_physical_method_and_unit_admissions_are_never_silently_changed() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let other = MeasurandId::new(
        f.method.kind,
        MethodEditionId::new("different-mass-method").unwrap(),
        f.method.bases.clone(),
    )
    .unwrap();
    let q =
        MeasuredQty::from_fraction(WideFrac::integer(40), MeasUnit(3), other, &f.registry).unwrap();
    let event = f.event(
        100,
        11,
        CustodyAction::Split {
            lot: id(1),
            children: vec![LotShare::new(id(2), f.q(60)), LotShare::new(id(3), q)],
        },
    );
    assert_eq!(
        f.replay(&opening, 11, vec![event]).unwrap_err().code().0,
        107
    );
    let source = include_str!("../../../registries/units.toml");
    let changed = source.replacen("si = \"45359237/50000\"", "si = \"907/1\"", 1);
    assert_ne!(source, changed);
    let registry = UnitRegistry::parse(changed.as_bytes()).unwrap();
    assert_eq!(
        replay_custody(
            &opening,
            &f.batch(11, vec![]),
            &registry,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        109
    );
}

#[test]
fn binary64_origin_is_rejected_before_fraction_reconstruction() {
    let f = Fixture::new();
    let quantity = MeasuredQty::from_f64(
        100.0,
        MeasUnit(3),
        f.method.clone(),
        &f.registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    let result = CustodyLot::new(
        CutLotInput {
            id: id(1),
            world: f.world.clone(),
            product: digest(800),
            quantity,
            location: location("landing", CustodyStage::Landing),
            cut_at: day(0),
            created_at: day(1),
            available_at: day(1),
            source: source(1001),
        },
        &f.registry,
    );
    assert_eq!(result.unwrap_err().code().0, 121);
}

#[test]
fn chronological_order_availability_and_as_of_regressions_refuse() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let event = |key, at| {
        f.event(
            key,
            at,
            CustodyAction::Reject {
                lot: id(1),
                reason: CustodyRejectReason::Stain,
            },
        )
    };
    assert_eq!(
        f.replay(&opening, 12, vec![event(100, 12), event(101, 11)])
            .unwrap_err()
            .code()
            .0,
        210
    );
    assert_eq!(
        f.replay(&opening, 12, vec![event(100, 9)])
            .unwrap_err()
            .code()
            .0,
        210
    );
    let mut unknown = event(100, 11);
    unknown.available_at = day(20);
    assert_eq!(
        f.replay(&opening, 12, vec![unknown]).unwrap_err().code().0,
        108
    );
    let mut early = event(100, 11);
    early.available_at = day(10);
    assert_eq!(
        f.replay(&opening, 12, vec![early]).unwrap_err().code().0,
        210
    );
    let mut batch = f.batch(12, vec![]);
    batch.as_of = day(9);
    assert_eq!(
        replay_custody(&opening, &batch, &f.registry, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        210
    );
}

#[test]
fn physical_creation_and_original_source_availability_are_checked() {
    let f = Fixture::new();
    let future = f.lot(1, 100, 10);
    assert_eq!(
        CustodyState::new(
            f.context(),
            day(10),
            day(10),
            &[future],
            &f.registry,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        108
    );
    let late = CustodyLot::new(
        CutLotInput {
            id: id(1),
            world: f.world.clone(),
            product: digest(800),
            quantity: f.q(100),
            location: location("landing", CustodyStage::Landing),
            cut_at: day(0),
            created_at: day(1),
            available_at: day(20),
            source: source(1001),
        },
        &f.registry,
    )
    .unwrap();
    assert_eq!(
        CustodyState::new(
            f.context(),
            day(10),
            day(10),
            &[late],
            &f.registry,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        108
    );
}

#[test]
fn route_endpoints_must_match_current_stock_location() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let actions = vec![
        CustodyAction::Move {
            lot: id(1),
            to: location("yard", CustodyStage::Yard),
            route: f.route("elsewhere", "yard", 500),
        },
        CustodyAction::Move {
            lot: id(1),
            to: location("yard", CustodyStage::Yard),
            route: f.route("landing", "mill", 500),
        },
        CustodyAction::AcceptedDelivery {
            lot: id(1),
            route: f.route("elsewhere", "mill", 500),
            acceptance: source(501),
        },
        CustodyAction::Dispose {
            lot: id(1),
            kind: CustodyDisposalKind::Casualty,
            route: f.route("elsewhere", "elsewhere", 500),
        },
    ];
    for action in actions {
        assert_eq!(
            f.replay(&opening, 11, vec![f.event(100, 11, action)])
                .unwrap_err()
                .code()
                .0,
            210
        );
    }
}

#[test]
fn exact_fractional_splits_and_merges_need_no_rounding() {
    let f = Fixture::new();
    let lot = CustodyLot::new(
        CutLotInput {
            id: id(1),
            world: f.world.clone(),
            product: digest(800),
            quantity: f.fraction(frac(1, 3)),
            location: location("landing", CustodyStage::Landing),
            cut_at: day(0),
            created_at: day(1),
            available_at: day(1),
            source: source(1001),
        },
        &f.registry,
    )
    .unwrap();
    let opening = f.state(&[lot], 10);
    let result = f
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
                            LotShare::new(id(2), f.fraction(frac(1, 10))),
                            LotShare::new(id(3), f.fraction(frac(7, 30))),
                        ],
                    },
                ),
                f.event(
                    101,
                    12,
                    CustodyAction::Merge {
                        lots: vec![id(2), id(3)],
                        out: id(4),
                    },
                ),
            ],
        )
        .unwrap();
    assert_eq!(result.closing_quantity().fraction(), &frac(1, 3));
    assert_eq!(
        result.next_state().lot(id(4)).unwrap().cohorts()[0]
            .quantity()
            .fraction(),
        &frac(1, 3)
    );
}

#[test]
fn independent_input_order_preserves_canonical_identity_but_event_order_is_bound() {
    let f = Fixture::new();
    let a = f.lot(1, 60, 0);
    let b = f.lot(2, 40, 5);
    let left = f.state(&[a.clone(), b.clone()], 10);
    let right = f.state(&[b, a], 10);
    assert_eq!(left.digest().unwrap(), right.digest().unwrap());
    let l = f
        .replay(
            &left,
            11,
            vec![f.event(
                100,
                11,
                CustodyAction::Merge {
                    lots: vec![id(1), id(2)],
                    out: id(3),
                },
            )],
        )
        .unwrap();
    let r = f
        .replay(
            &right,
            11,
            vec![f.event(
                100,
                11,
                CustodyAction::Merge {
                    lots: vec![id(2), id(1)],
                    out: id(3),
                },
            )],
        )
        .unwrap();
    assert_eq!(l.digest().unwrap(), r.digest().unwrap());
    let e1 = f.event(
        101,
        11,
        CustodyAction::Reject {
            lot: id(1),
            reason: CustodyRejectReason::Stain,
        },
    );
    let e2 = f.event(
        102,
        11,
        CustodyAction::Reject {
            lot: id(2),
            reason: CustodyRejectReason::GateClosed,
        },
    );
    assert_ne!(
        f.replay(&left, 11, vec![e1.clone(), e2.clone()])
            .unwrap()
            .digest()
            .unwrap(),
        f.replay(&left, 11, vec![e2, e1]).unwrap().digest().unwrap()
    );
}

#[test]
fn evidence_and_original_sources_survive_replay_and_change_record_identity() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let mut event = f.event(
        100,
        11,
        CustodyAction::Reject {
            lot: id(1),
            reason: CustodyRejectReason::Stain,
        },
    );
    event.evidence.class = EvidenceClass::Assertion;
    let first = f.replay(&opening, 11, vec![event.clone()]).unwrap();
    assert_eq!(
        first.next_state().lot(id(1)).unwrap().evidence(),
        &EvidenceClass::Assertion
    );
    assert_eq!(
        first.next_state().lot(id(1)).unwrap().cohorts()[0].source(),
        &source(1001)
    );
    event.evidence.source.digest = digest(200);
    assert_ne!(
        first.digest().unwrap(),
        f.replay(&opening, 11, vec![event])
            .unwrap()
            .digest()
            .unwrap()
    );
}

#[test]
fn input_and_work_bounds_refuse_without_partial_state() {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 100, 0)], 10);
    let before = opening.digest().unwrap();
    let event = f.event(
        100,
        11,
        CustodyAction::Reject {
            lot: id(1),
            reason: CustodyRejectReason::Stain,
        },
    );
    let mut batch = f.batch(11, vec![event.clone(); MAX_CUSTODY_EVENTS + 1]);
    assert_eq!(
        replay_custody(&opening, &batch, &f.registry, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        242
    );
    batch.events = vec![event];
    assert_eq!(
        replay_custody(&opening, &batch, &f.registry, 0)
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert_eq!(opening.digest().unwrap(), before);
}
