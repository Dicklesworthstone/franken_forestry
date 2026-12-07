#[allow(dead_code)]
#[path = "../examples/harvest_stock_probe.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{LotId, MethodEditionId, NodeRef, TenantId, WorldKind},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    units::{EvidenceClass, MeasUnit, MeasurandId, QuantityKind, Ratio},
};
use fforest_growth::harvest::HarvestPrescription;
use fforest_market::woodflow::{
    custody::harvest::{admit_harvest_stock, physical_cut_identity},
    *,
};
use fixture::*;

#[test]
fn custody_extension_requires_post_boundary_cut_on_the_stock_admission_path() {
    let f = Fixture::new();
    let previous = opening(&f);
    for cut_day in [0, 1] {
        let cut = harvest(
            &f,
            vec![tree(1, 50.)],
            day(cut_day),
            HarvestPrescription::FinalHarvest { retention_permille: 0 },
            |_| {},
        );
        let admitted = admit_harvest_stock(
            &previous, &cut, &request(), &f.units, DEFAULT_WORK_LIMIT,
        ).unwrap();
        let later = replay_custody(
            admitted.next_state(), &batch(3, vec![]), &f.units, DEFAULT_WORK_LIMIT,
        ).unwrap().into_next_state();
        if cut_day == 0 {
            assert_eq!(later.check_replay_extension(&previous, DEFAULT_WORK_LIMIT)
                .unwrap_err().code().0, 210);
        } else {
            assert!(later.check_replay_extension(&previous, DEFAULT_WORK_LIMIT).is_ok());
        }
        assert!(later.check_replay_extension(admitted.next_state(), DEFAULT_WORK_LIMIT).is_ok());
    }
}

#[test]
fn selected_optimal_arcs_become_exact_landing_stock_once_without_reweighting() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    let start = opening(&f);
    let original = start.digest().unwrap();
    let result =
        admit_harvest_stock(&start, &cut, &request(), &f.units, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(start.digest().unwrap(), original);
    assert!(start.active_lots().is_empty());
    assert_eq!(result.admission().lines().len(), 3);
    assert_eq!(result.next_state().active_lots().len(), 3);
    assert_eq!(result.next_state().origin_lots().len(), 3);
    assert_eq!(result.balances().len(), 2);
    assert!(result.next_state().exits().is_empty());
    assert!(result.next_state().history().is_empty());
    for (line, selected) in result
        .admission()
        .lines()
        .iter()
        .zip(cut.bucking().stems()[0].optimal().arcs())
    {
        let lot = result.next_state().lot(line.lot().unwrap()).unwrap();
        assert_eq!(line.quantity(), selected.quantity());
        assert_eq!(lot.quantity(), selected.quantity());
        assert_eq!(lot.quantity().fraction(), &WideFrac::integer(1000));
        assert_eq!(lot.location().stage, CustodyStage::Landing);
        assert_eq!(lot.location().node, request().landing);
        assert_eq!(line.arc(), selected.source());
        assert_eq!(line.destination(), selected.destination());
        assert_eq!(line.represented_stems(), Ratio::new(1000, 1).unwrap());
    }
    let commercial = result
        .balances()
        .iter()
        .find(|b| b.product == f.products.named("saw").unwrap().id())
        .unwrap();
    assert_eq!(commercial.admitted.fraction(), &WideFrac::integer(2000));
    assert_eq!(result.next_state().evidence(), &EvidenceClass::Assumed);
}

#[test]
fn exact_partial_cohort_stock_preserves_the_actual_packed_removal() {
    let f = Fixture::new();
    let cut = harvest(
        &f,
        vec![tree(1, 0.1)],
        day(0),
        HarvestPrescription::Proportional {
            removal_permille: 250,
        },
        |_| {},
    );
    let result =
        admit_harvest_stock(&opening(&f), &cut, &request(), &f.units, DEFAULT_WORK_LIMIT).unwrap();
    let expected = WideFrac::from_ratio(Ratio::new(16_777_215, 33_554_432).unwrap());
    for line in result.admission().lines() {
        assert_eq!(line.quantity().fraction(), &expected);
        assert_eq!(
            result
                .next_state()
                .lot(line.lot().unwrap())
                .unwrap()
                .quantity()
                .fraction(),
            &expected
        );
    }
}

#[test]
fn every_source_retains_record_pattern_profile_evidence_and_original_cut_clock() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    let result =
        admit_harvest_stock(&opening(&f), &cut, &request(), &f.units, DEFAULT_WORK_LIMIT).unwrap();
    for line in result.admission().lines() {
        let lot = result.next_state().lot(line.lot().unwrap()).unwrap();
        assert_eq!(line.record(), 1);
        assert_eq!(line.stem(), cut.lineage()[0].stem());
        assert_eq!(line.profile(), cut.lineage()[0].profile());
        assert_eq!(lot.cohorts()[0].source().source.digest, line.digest());
        assert_eq!(lot.cohorts()[0].cut_at(), day(0));
        assert_eq!(lot.cohorts()[0].created_at(), day(1));
        assert_eq!(lot.cohorts()[0].available_at(), day(2));
        assert_eq!(lot.cohorts()[0].origin(), lot.id());
        assert_eq!(
            canonical::encode(&canonical::decode(line.p8_bytes()).unwrap()).unwrap(),
            line.p8_bytes()
        );
    }
    assert_eq!(result.admission().harvest(), cut.digest());
    assert_eq!(
        canonical::encode(&canonical::decode(result.admission().p8_bytes()).unwrap()).unwrap(),
        result.admission().p8_bytes()
    );
    assert!(result.work_used() < DEFAULT_WORK_LIMIT);
}

#[test]
fn repricing_different_profiles_area_and_landing_cannot_mint_the_same_cut_again() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    let result =
        admit_harvest_stock(&opening(&f), &cut, &request(), &f.units, DEFAULT_WORK_LIMIT).unwrap();
    let repriced = harvest(
        &f,
        vec![tree(1, 50.)],
        day(0),
        HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
        |batch| {
            batch.stand_acres = f.area(40);
            batch.profiles[0].evidence.source.digest = id(111);
            batch.profiles[0].prices[2].gross = f.money(10_000);
        },
    );
    assert_ne!(cut.digest(), repriced.digest());
    assert_ne!(
        cut.bucking().stems()[0].optimal().arcs()[0].to_mm(),
        repriced.bucking().stems()[0].optimal().arcs()[0].to_mm()
    );
    assert_eq!(
        physical_cut_identity(&cut).unwrap(),
        physical_cut_identity(&repriced).unwrap()
    );
    let mut changed = request();
    changed.landing = NodeRef::new("different-landing").unwrap();
    changed.evidence = source(112);
    let before = result.next_state().digest().unwrap();
    let error = admit_harvest_stock(
        result.next_state(),
        &repriced,
        &changed,
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    assert_eq!(error.code().0, 218);
    assert_eq!(result.next_state().digest().unwrap(), before);
}

#[test]
fn alternative_cuts_cannot_spend_the_same_forest_opening_twice() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    // Same-time creation is valid. It must not let a second branch evade
    // replay protection merely because no custody clock has advanced yet.
    let mut at_cut = request();
    at_cut.created_at = day(0);
    at_cut.available_at = day(0);
    at_cut.as_of = day(0);
    let admitted =
        admit_harvest_stock(&opening(&f), &cut, &at_cut, &f.units, DEFAULT_WORK_LIMIT).unwrap();
    let alternative = harvest(
        &f,
        vec![tree(1, 50.)],
        day(0),
        HarvestPrescription::Proportional {
            removal_permille: 500,
        },
        |_| {},
    );
    assert_eq!(cut.harvest().opening, alternative.harvest().opening);
    assert_ne!(cut.harvest().closing, alternative.harvest().closing);
    assert_ne!(
        physical_cut_identity(&cut).unwrap(),
        physical_cut_identity(&alternative).unwrap()
    );
    let before = admitted.next_state().digest().unwrap();
    assert_eq!(
        admit_harvest_stock(
            admitted.next_state(),
            &alternative,
            &at_cut,
            &f.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    assert_eq!(admitted.next_state().digest().unwrap(), before);
    assert_eq!(admitted.next_state().harvest_admissions().len(), 1);

    // A different unlinked opening at the same boundary is also a fork, not
    // another valid physical debit in the admitted sequence.
    let disconnected = harvest(
        &f,
        vec![tree(1, 40.)],
        day(0),
        HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
        |_| {},
    );
    assert_eq!(
        admit_harvest_stock(
            admitted.next_state(),
            &disconnected,
            &at_cut,
            &f.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    assert_eq!(admitted.next_state().digest().unwrap(), before);
}

#[test]
fn sequential_cuts_from_the_committed_residual_are_admitted_once_each() {
    use fforest_core::ids::Digest32;
    use fforest_growth::{
        harvest::{HarvestLimits, HarvestRequest, WasteDisposition, prepare_harvest},
        state::WorldTreeSlab,
    };
    use fforest_market::woodflow::harvest_bucking::buck_harvest;

    let f = Fixture::new();
    let context = context();
    let mut slab = WorldTreeSlab::new(vec![(context.list.clone(), vec![tree(1, 50.)])]).unwrap();
    let mut cut = |prescription| {
        let prepared = prepare_harvest(
            &slab,
            HarvestRequest {
                context: context.clone(),
                prescription,
                waste: WasteDisposition::LeaveOnSite,
                source: id(31),
                limits: HarvestLimits::default(),
            },
        )
        .unwrap();
        let profiles = f.batch(&prepared);
        buck_harvest(
            &mut slab,
            prepared,
            &context,
            profiles,
            &f.products,
            &f.economics(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    };
    let first = cut(HarvestPrescription::Proportional {
        removal_permille: 500,
    });
    let second = cut(HarvestPrescription::FinalHarvest {
        retention_permille: 0,
    });
    assert_eq!(first.harvest().closing, second.harvest().opening);

    let mut at_cut = request();
    at_cut.created_at = day(0);
    at_cut.available_at = day(0);
    at_cut.as_of = day(0);
    let first_stock =
        admit_harvest_stock(&opening(&f), &first, &at_cut, &f.units, DEFAULT_WORK_LIMIT).unwrap();
    let second_stock = admit_harvest_stock(
        first_stock.next_state(),
        &second,
        &at_cut,
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(
        first_stock.admission().forest_boundary(),
        second_stock.admission().forest_boundary()
    );
    assert_eq!(
        first_stock.admission().closing_records(),
        second_stock.admission().opening_records()
    );
    assert_eq!(
        second_stock.admission().closing_records(),
        Digest32(second.harvest().closing.0)
    );
    assert_eq!(second_stock.next_state().harvest_admissions().len(), 2);
    assert_eq!(second_stock.next_state().active_lots().len(), 6);
    for lot in second_stock.next_state().active_lots().values() {
        assert_eq!(lot.quantity().fraction(), &WideFrac::integer(500));
    }
    let commercial = second_stock
        .balances()
        .iter()
        .find(|balance| balance.product == f.products.named("saw").unwrap().id())
        .unwrap();
    assert_eq!(commercial.opening.fraction(), &WideFrac::integer(1000));
    assert_eq!(commercial.admitted.fraction(), &WideFrac::integer(1000));
    assert_eq!(commercial.closing.fraction(), &WideFrac::integer(2000));

    // A prior residual is no longer spendable after the next cut consumes it.
    let branch = harvest(
        &f,
        vec![tree(1, 25.)],
        day(0),
        HarvestPrescription::Proportional {
            removal_permille: 600,
        },
        |_| {},
    );
    assert_eq!(branch.harvest().opening, second.harvest().opening);
    let before = second_stock.next_state().digest().unwrap();
    assert_eq!(
        admit_harvest_stock(
            second_stock.next_state(),
            &branch,
            &at_cut,
            &f.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    assert_eq!(second_stock.next_state().digest().unwrap(), before);
}

#[test]
fn duplicate_guard_survives_delivery_and_disposal_of_all_original_lots() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    let result =
        admit_harvest_stock(&opening(&f), &cut, &request(), &f.units, DEFAULT_WORK_LIMIT).unwrap();
    let events = result
        .admission()
        .lines()
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let lot = line.lot().unwrap();
            event(
                120 + i as u8,
                3,
                if line.destination().is_some() {
                    CustodyAction::AcceptedDelivery {
                        lot,
                        route: route("north-landing", "mill", 130 + i as u8),
                        acceptance: source(140 + i as u8),
                    }
                } else {
                    CustodyAction::Dispose {
                        lot,
                        kind: CustodyDisposalKind::PermittedBurnOrLeave,
                        route: route("north-landing", "north-landing", 130 + i as u8),
                    }
                },
            )
        })
        .collect();
    let closed = replay_custody(
        result.next_state(),
        &batch(3, events),
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert!(closed.next_state().active_lots().is_empty());
    assert_eq!(closed.next_state().exits().len(), 3);
    assert_eq!(closed.next_state().harvest_admissions().len(), 1);
    assert_eq!(closed.delivered().fraction(), &WideFrac::integer(2000));
    assert_eq!(closed.disposed().fraction(), &WideFrac::integer(1000));
    assert_eq!(
        admit_harvest_stock(
            closed.next_state(),
            &cut,
            &request(),
            &f.units,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
}

#[test]
fn conserving_splits_and_merges_keep_harvest_lineage_and_consumed_cut() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    let result =
        admit_harvest_stock(&opening(&f), &cut, &request(), &f.units, DEFAULT_WORK_LIMIT).unwrap();
    let parent = result.admission().lines()[0].lot().unwrap();
    let a = LotId(id(150));
    let b = LotId(id(151));
    let merged = LotId(id(152));
    let closed = replay_custody(
        result.next_state(),
        &batch(
            4,
            vec![
                event(
                    153,
                    3,
                    CustodyAction::Split {
                        lot: parent,
                        children: vec![
                            LotShare::new(a, f.quantity(400)),
                            LotShare::new(b, f.quantity(600)),
                        ],
                    },
                ),
                event(
                    154,
                    4,
                    CustodyAction::Merge {
                        lots: vec![a, b],
                        out: merged,
                    },
                ),
            ],
        ),
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let lot = closed.next_state().lot(merged).unwrap();
    assert_eq!(lot.quantity().fraction(), &WideFrac::integer(1000));
    assert_eq!(lot.cohorts()[0].origin(), parent);
    assert_eq!(lot.cohorts()[0].cut_at(), day(0));
    assert_eq!(
        closed.next_state().harvest_admissions(),
        result.next_state().harvest_admissions()
    );
    assert_eq!(
        admit_harvest_stock(
            closed.next_state(),
            &cut,
            &request(),
            &f.units,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
}

#[test]
fn later_distinct_cut_appends_without_resetting_history_exits_or_source_clocks() {
    let f = Fixture::new();
    let first = final_harvest(&f);
    let admitted = admit_harvest_stock(
        &opening(&f),
        &first,
        &request(),
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let sold = admitted.admission().lines()[0].lot().unwrap();
    let delivery = replay_custody(
        admitted.next_state(),
        &batch(
            3,
            vec![event(
                160,
                3,
                CustodyAction::AcceptedDelivery {
                    lot: sold,
                    route: route("north-landing", "mill", 161),
                    acceptance: source(162),
                },
            )],
        ),
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let second = harvest(
        &f,
        vec![tree(2, 10.)],
        day(5),
        HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
        |_| {},
    );
    let mut later = request();
    later.created_at = day(6);
    later.available_at = day(7);
    later.as_of = day(7);
    let result = admit_harvest_stock(
        delivery.next_state(),
        &second,
        &later,
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(
        result.next_state().history(),
        delivery.next_state().history()
    );
    assert_eq!(result.next_state().exits(), delivery.next_state().exits());
    assert_eq!(result.next_state().harvest_admissions().len(), 2);
    assert_eq!(result.next_state().origin_lots().len(), 6);
    assert_eq!(result.next_state().active_lots().len(), 5);
    for line in result.admission().lines() {
        assert_eq!(
            result
                .next_state()
                .lot(line.lot().unwrap())
                .unwrap()
                .cohorts()[0]
                .cut_at(),
            day(5)
        );
    }
    let merchant = result
        .balances()
        .iter()
        .find(|b| b.product == f.products.named("saw").unwrap().id())
        .unwrap();
    assert_eq!(merchant.opening.fraction(), &WideFrac::integer(1000));
    assert_eq!(merchant.admitted.fraction(), &WideFrac::integer(400));
    assert_eq!(merchant.closing.fraction(), &WideFrac::integer(1400));
}

#[test]
fn missing_positive_waste_identity_refuses_the_whole_admission_and_retry_is_clean() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    let start = opening(&f);
    let before = start.digest().unwrap();
    let mut missing = request();
    missing.waste_product = None;
    assert_eq!(
        admit_harvest_stock(&start, &cut, &missing, &f.units, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        218
    );
    assert_eq!(start.digest().unwrap(), before);
    assert!(start.harvest_admissions().is_empty());
    assert_eq!(
        admit_harvest_stock(&start, &cut, &request(), &f.units, DEFAULT_WORK_LIMIT)
            .unwrap()
            .next_state()
            .active_lots()
            .len(),
        3
    );
}

#[test]
fn zero_quantity_waste_keeps_a_line_without_inventing_stock_or_disposal() {
    let f = Fixture::new();
    let cut = harvest(
        &f,
        vec![tree(1, 50.)],
        day(0),
        HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
        |batch| {
            batch.profiles[0].waste[0].quantity = f.quantity(0);
        },
    );
    let mut request = request();
    request.waste_product = None;
    let result =
        admit_harvest_stock(&opening(&f), &cut, &request, &f.units, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(result.admission().lines().len(), 3);
    assert_eq!(result.next_state().active_lots().len(), 2);
    let waste = result
        .admission()
        .lines()
        .iter()
        .find(|line| line.destination().is_none())
        .unwrap();
    assert_eq!(waste.quantity().fraction(), &WideFrac::integer(0));
    assert_eq!(waste.lot(), None);
    assert_eq!(waste.product(), None);
    assert!(result.next_state().exits().is_empty());
}

#[test]
fn cross_world_and_undeclared_coordinate_changes_refuse_before_any_stock() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    for case in 0..3 {
        let world = if case == 0 {
            WorldKind::Shadow {
                tenant: TenantId::new("another-tenant").unwrap(),
            }
        } else {
            context().world
        };
        let measure = if case == 1 {
            MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId::new("different-method").unwrap(),
                f.measure.bases.clone(),
            )
            .unwrap()
        } else {
            f.measure.clone()
        };
        let unit = if case == 2 { MeasUnit(3) } else { MeasUnit(4) };
        let start = CustodyState::new(
            CustodyContext::new(world, unit, measure, &f.units).unwrap(),
            day(0),
            day(0),
            &[],
            &f.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let before = start.digest().unwrap();
        assert_eq!(
            admit_harvest_stock(&start, &cut, &request(), &f.units, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            if case == 0 { 308 } else { 107 }
        );
        assert_eq!(start.digest().unwrap(), before);
    }
}

#[test]
fn chronology_and_source_availability_cannot_regress_or_anticipate_evidence() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    for case in 0..4 {
        let start = opening(&f);
        let mut input = request();
        match case {
            0 => input.created_at = day(-1),
            1 => input.available_at = day(0),
            2 => input.as_of = day(1),
            _ => {
                input.available_at = day(5);
                input.as_of = day(4);
            }
        }
        assert_eq!(
            admit_harvest_stock(&start, &cut, &input, &f.units, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            210
        );
        assert!(start.active_lots().is_empty());
    }
    let start = opening(&f);
    let future = replay_custody(&start, &batch(5, vec![]), &f.units, DEFAULT_WORK_LIMIT).unwrap();
    let mut input = request();
    input.created_at = day(6);
    input.available_at = day(7);
    input.as_of = day(7);
    assert_eq!(
        admit_harvest_stock(
            future.next_state(),
            &cut,
            &input,
            &f.units,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        210
    );
}

#[test]
fn resource_failures_leave_the_complete_opening_and_duplicate_guard_unchanged() {
    let f = Fixture::new();
    let cut = final_harvest(&f);
    let start = opening(&f);
    let before = start.digest().unwrap();
    assert_eq!(
        admit_harvest_stock(&start, &cut, &request(), &f.units, 0)
            .unwrap_err()
            .code()
            .0,
        242
    );
    let mut oversized = request();
    oversized.landing = NodeRef::new("a".repeat(1025)).unwrap();
    assert_eq!(
        admit_harvest_stock(&start, &cut, &oversized, &f.units, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert_eq!(start.digest().unwrap(), before);
    assert!(start.harvest_admissions().is_empty());
}

#[test]
fn v1_snapshots_stay_v1_and_new_admissions_use_explicit_retained_v2_records() {
    let f = Fixture::new();
    let start = opening(&f);
    let legacy = String::from_utf8(start.p8_bytes().unwrap()).unwrap();
    assert!(legacy.contains("\"method\":\"supplied-custody-state-v1\""));
    assert!(!legacy.contains("harvest_admissions"));
    let result = admit_harvest_stock(
        &start,
        &final_harvest(&f),
        &request(),
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let bytes = result.next_state().p8_bytes().unwrap();
    assert!(
        String::from_utf8(bytes.clone())
            .unwrap()
            .contains("\"method\":\"supplied-custody-state-v2\"")
    );
    assert_eq!(
        canonical::encode(&canonical::decode(&bytes).unwrap()).unwrap(),
        bytes
    );
    let later = replay_custody(
        result.next_state(),
        &batch(3, vec![]),
        &f.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(
        later.next_state().harvest_admissions(),
        result.next_state().harvest_admissions()
    );
    assert_eq!(start.p8_bytes().unwrap(), legacy.as_bytes());
}

#[test]
fn canonical_upstream_reordering_keeps_stock_lineage_lot_ids_and_receipt_identical() {
    let f = Fixture::new();
    let a = harvest(
        &f,
        vec![tree(1, 50.), tree(2, 20.)],
        day(0),
        HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
        |_| {},
    );
    let b = harvest(
        &f,
        vec![tree(2, 20.), tree(1, 50.)],
        day(0),
        HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
        |batch| {
            batch.profiles.reverse();
            for profile in &mut batch.profiles {
                profile.logs.reverse();
                profile.prices.reverse();
            }
        },
    );
    assert_eq!(a.digest(), b.digest());
    let one =
        admit_harvest_stock(&opening(&f), &a, &request(), &f.units, DEFAULT_WORK_LIMIT).unwrap();
    let two =
        admit_harvest_stock(&opening(&f), &b, &request(), &f.units, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(one, two);
}

mod cross_adapter {
    use super::fixture::*;
    use fforest_core::money::wide::{DEFAULT_WORK_LIMIT, WideFrac};
    use fforest_growth::{
        harvest::{
            HarvestLimits, HarvestPrescription, HarvestRequest, WasteDisposition, prepare_harvest,
        },
        state::WorldTreeSlab,
    };
    use fforest_market::woodflow::{
        custody::harvest::admit_harvest_stock,
        harvest_bucking::{HarvestBuckingReport, buck_harvest},
        *,
    };

    fn receive(
        f: &Fixture,
        opening: &CustodyState,
        cut: &HarvestBuckingReport,
        stock: bool,
    ) -> Result<CustodyState, HaulError> {
        let mut declaration = request();
        declaration.created_at = cut.harvest().context.from;
        declaration.available_at = declaration.created_at;
        declaration.as_of = opening.as_of().max(declaration.available_at);
        if stock {
            admit_harvest_stock(opening, cut, &declaration, &f.units, DEFAULT_WORK_LIMIT)
                .map(|result| result.into_next_state())
        } else {
            receive_harvest_custody(
                &HarvestCustodyRequest {
                    opening,
                    harvest: cut,
                    landing: &declaration.landing,
                    available_at: declaration.available_at,
                    as_of: declaration.as_of,
                    evidence: &declaration.evidence,
                },
                &f.units,
                DEFAULT_WORK_LIMIT,
            )
            .map(|result| result.into_state())
        }
    }

    fn successive_cuts(f: &Fixture) -> [HarvestBuckingReport; 2] {
        let context = context();
        let mut slab =
            WorldTreeSlab::new(vec![(context.list.clone(), vec![tree(1, 50.)])]).unwrap();
        let mut cut = |prescription| {
            let prepared = prepare_harvest(
                &slab,
                HarvestRequest {
                    context: context.clone(),
                    prescription,
                    waste: WasteDisposition::LeaveOnSite,
                    source: id(31),
                    limits: HarvestLimits::default(),
                },
            )
            .unwrap();
            let profiles = f.batch(&prepared);
            buck_harvest(
                &mut slab,
                prepared,
                &context,
                profiles,
                &f.products,
                &f.economics(),
                DEFAULT_WORK_LIMIT,
            )
            .unwrap()
        };
        let first = cut(HarvestPrescription::Proportional {
            removal_permille: 500,
        });
        let second = cut(HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        });
        assert_eq!(first.harvest().closing, second.harvest().opening);
        [first, second]
    }

    #[test]
    fn either_adapter_blocks_duplicate_repricing_and_alternative_physical_openings() {
        let f = Fixture::new();
        let original = final_harvest(&f);
        let repriced = harvest(
            &f,
            vec![tree(1, 50.)],
            day(0),
            HarvestPrescription::FinalHarvest {
                retention_permille: 0,
            },
            |batch| {
                batch.stand_acres = f.area(40);
                batch.profiles[0].evidence.source.digest = id(111);
                batch.profiles[0].prices[2].gross = f.money(10_000);
            },
        );
        let alternative = harvest(
            &f,
            vec![tree(1, 50.)],
            day(0),
            HarvestPrescription::Proportional {
                removal_permille: 500,
            },
            |_| {},
        );
        let disconnected = harvest(
            &f,
            vec![tree(1, 40.)],
            day(0),
            HarvestPrescription::FinalHarvest {
                retention_permille: 0,
            },
            |_| {},
        );
        assert_ne!(original.digest(), repriced.digest());
        for first_stock in [false, true] {
            let state = receive(&f, &opening(&f), &original, first_stock).unwrap();
            let before = state.p8_bytes().unwrap();
            for other in [&original, &repriced, &alternative, &disconnected] {
                assert_eq!(
                    receive(&f, &state, other, !first_stock)
                        .unwrap_err()
                        .code()
                        .0,
                    218
                );
                assert_eq!(state.p8_bytes().unwrap(), before);
            }
            assert_eq!(
                state.harvest_receipts().len() + state.harvest_admissions().len(),
                1
            );
        }
    }

    #[test]
    fn mixed_adapters_continue_one_residual_chain_and_preserve_both_waste_modes() {
        let f = Fixture::new();
        let [first, second] = successive_cuts(&f);
        for first_stock in [false, true] {
            let start = receive(&f, &opening(&f), &first, first_stock).unwrap();
            let start_bytes = start.p8_bytes().unwrap();
            let next = receive(&f, &start, &second, !first_stock).unwrap();
            assert_eq!(start.p8_bytes().unwrap(), start_bytes);
            assert_eq!(next.harvest_admissions().len(), 1);
            assert_eq!(next.harvest_receipts().len(), 1);
            assert_eq!(next.active_lots().len(), 5);
            for lot in next.active_lots().values() {
                assert_eq!(lot.quantity().fraction(), &WideFrac::integer(500));
            }
            assert_eq!(
                next.harvest_receipts()
                    .values()
                    .next()
                    .unwrap()
                    .retained_waste()
                    .fraction(),
                &WideFrac::integer(500)
            );
            assert_eq!(
                next.active_lots()
                    .values()
                    .filter(|lot| lot.product() == id(98))
                    .count(),
                1
            );
            let encoded = String::from_utf8(next.p8_bytes().unwrap()).unwrap();
            assert!(encoded.contains("\"method\":\"supplied-custody-state-v2\""));
            assert!(encoded.contains("\"harvest_receipts\""));
            assert!(encoded.contains("\"harvest_admissions\""));
            if !first_stock {
                assert!(
                    String::from_utf8(start_bytes)
                        .unwrap()
                        .contains("\"method\":\"supplied-custody-state-v1\"")
                );
            }
            for stock in [false, true] {
                for cut in [&first, &second] {
                    assert_eq!(receive(&f, &next, cut, stock).unwrap_err().code().0, 218);
                }
            }
        }
    }

    #[test]
    fn both_adapter_fences_survive_delivery_and_disposal_of_every_active_lot() {
        let f = Fixture::new();
        let [first, second] = successive_cuts(&f);
        for first_stock in [false, true] {
            let start = receive(&f, &opening(&f), &first, first_stock).unwrap();
            let mixed = receive(&f, &start, &second, !first_stock).unwrap();
            let events = mixed
                .active_lots()
                .values()
                .enumerate()
                .map(|(i, lot)| {
                    let i = i as u8;
                    event(
                        120 + i,
                        1,
                        if lot.product() == id(98) {
                            CustodyAction::Dispose {
                                lot: lot.id(),
                                kind: CustodyDisposalKind::PermittedBurnOrLeave,
                                route: route("north-landing", "north-landing", 130 + i),
                            }
                        } else {
                            CustodyAction::AcceptedDelivery {
                                lot: lot.id(),
                                route: route("north-landing", "mill", 130 + i),
                                acceptance: source(140 + i),
                            }
                        },
                    )
                })
                .collect();
            let closed =
                replay_custody(&mixed, &batch(1, events), &f.units, DEFAULT_WORK_LIMIT).unwrap();
            let state = closed.next_state();
            assert!(state.active_lots().is_empty());
            assert_eq!(state.exits().len(), 5);
            assert_eq!(state.harvest_receipts(), mixed.harvest_receipts());
            assert_eq!(state.harvest_admissions(), mixed.harvest_admissions());
            assert_eq!(closed.delivered().fraction(), &WideFrac::integer(2000));
            assert_eq!(closed.disposed().fraction(), &WideFrac::integer(500));
            let before = state.p8_bytes().unwrap();
            for stock in [false, true] {
                for cut in [&first, &second] {
                    assert_eq!(receive(&f, state, cut, stock).unwrap_err().code().0, 218);
                    assert_eq!(state.p8_bytes().unwrap(), before);
                }
            }
        }
    }
}
