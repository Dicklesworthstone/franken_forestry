#[allow(dead_code)]
#[path = "../examples/harvest_cash_probe.rs"]
mod cash_probe;
use cash_probe::fixture;

use fforest_core::{
    canonical,
    ids::{Digest32, EvidenceRef, LotId, NodeRef, TenantId, WorldKind},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    time::ForestTime,
    units::{EvidenceClass, MeasUnit},
};
use fforest_growth::{
    harvest::{HarvestLimits, HarvestPrescription, HarvestRequest, WasteDisposition, prepare_harvest},
    state::{TreeRecord, WorldTreeSlab},
};
use fforest_market::woodflow::{
    *,
    harvest_bucking::{HarvestBuckingReport, HarvestProfileBatch, buck_harvest},
};
use fixture::{Fixture, id};

fn at(day: i64) -> ForestTime {
    ForestTime::EPOCH.checked_add_days(day).unwrap()
}
fn proof() -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: id(100) },
        class: EvidenceClass::Assumed,
    }
}
fn empty(f: &Fixture, day: i64) -> CustodyState {
    CustodyState::new(
        CustodyContext::new(fixture::context().world, MeasUnit(4), f.measure.clone(), &f.units).unwrap(),
        at(day), at(day), &[], &f.units, DEFAULT_WORK_LIMIT,
    ).unwrap()
}
fn cut(
    f: &Fixture,
    slab: &mut WorldTreeSlab,
    day: i64,
    prescription: HarvestPrescription,
    amend: impl FnOnce(&mut HarvestProfileBatch),
) -> HarvestBuckingReport {
    let mut context = fixture::context();
    context.from = at(day);
    let prepared = prepare_harvest(slab, HarvestRequest {
        context: context.clone(), prescription, waste: WasteDisposition::LeaveOnSite,
        source: id(31), limits: HarvestLimits::default(),
    }).unwrap();
    let mut batch = f.batch(&prepared);
    batch.context = context.clone();
    amend(&mut batch);
    buck_harvest(slab, prepared, &context, batch, &f.products, &f.economics(), DEFAULT_WORK_LIMIT).unwrap()
}
fn final_cut(f: &Fixture, rows: Vec<TreeRecord>) -> HarvestBuckingReport {
    cut(f, &mut fixture::slab(rows), 0, HarvestPrescription::FinalHarvest { retention_permille: 0 }, |_| {})
}
fn receive(
    f: &Fixture, opening: &CustodyState, harvest: &HarvestBuckingReport,
) -> Result<HarvestCustodyReport, HaulError> {
    receive_harvest_custody(&HarvestCustodyRequest {
        opening, harvest, landing: &NodeRef::new("landing").unwrap(),
        available_at: harvest.harvest().context.from,
        as_of: harvest.harvest().context.from.max(opening.as_of()),
        evidence: &proof(),
    }, &f.units, DEFAULT_WORK_LIMIT)
}
fn code(result: Result<HarvestCustodyReport, HaulError>) -> u16 {
    result.unwrap_err().code().0
}
fn route() -> CustodyRoute {
    CustodyRoute {
        digest: id(101), from: NodeRef::new("landing").unwrap(), to: NodeRef::new("mill").unwrap(),
        evidence: proof(),
    }
}
fn deliver_all(f: &Fixture, state: &CustodyState) -> CustodyState {
    let events = state.active_lots().keys().enumerate().map(|(i, lot)| CustodyEvent {
        id: Digest32::derive("harvest-custody-test-delivery", &(i as u64).to_le_bytes()),
        world: state.context().world().clone(), at: at(1), available_at: at(1),
        evidence: proof(),
        action: CustodyAction::AcceptedDelivery { lot: *lot, route: route(), acceptance: proof() },
    }).collect();
    replay_custody(state, &CustodyBatch {
        world: state.context().world().clone(), through: at(1), as_of: at(1), events,
    }, &f.units, DEFAULT_WORK_LIMIT).unwrap().into_next_state()
}

#[test]
fn weighted_selected_outputs_enter_once_and_waste_remains_separate() {
    let f = Fixture::new();
    let h = final_cut(&f, vec![fixture::tree(1, 50.)]);
    let opening = empty(&f, 0);
    let before = opening.digest().unwrap();
    let result = receive(&f, &opening, &h).unwrap();
    assert_eq!(result.lots().len(), 2);
    assert_eq!(result.waste().len(), 1);
    assert_eq!(result.commercial_quantity().fraction(), &WideFrac::integer(2000));
    assert_eq!(result.retained_waste().fraction(), &WideFrac::integer(1000));
    assert_eq!(result.selected_quantity().fraction(), &WideFrac::integer(3000));
    assert_eq!(result.state().active_lots().len(), 2);
    assert!(result.state().history().is_empty());
    assert!(result.state().exits().is_empty());
    assert_eq!(opening.digest().unwrap(), before);
    for link in result.lots() {
        let lot = result.state().lot(link.lot()).unwrap();
        assert_eq!(lot.product(), link.destination().product);
        assert_eq!(lot.quantity(), link.quantity());
        assert_eq!(lot.quantity().fraction(), &WideFrac::integer(1000));
        assert_eq!(lot.location().stage, CustodyStage::Landing);
        assert_eq!(lot.cohorts()[0].cut_at(), at(0));
        assert_eq!(lot.cohorts()[0].source().source.digest, h.harvest().source);
        assert_eq!(lot.evidence(), &EvidenceClass::Assumed);
    }
    let receipt = &result.state().harvest_receipts()[&result.occurrence()];
    assert_eq!(receipt.retained_waste(), result.retained_waste());
    assert_eq!(receipt.harvest(), result.harvest());
    assert_eq!(canonical::encode(&canonical::decode(receipt.p8_bytes()).unwrap()).unwrap(), receipt.p8_bytes());
}

#[test]
fn one_history_rejects_reentry_with_edited_landing_and_availability() {
    let f = Fixture::new();
    let h = final_cut(&f, vec![fixture::tree(1, 50.)]);
    let first = receive(&f, &empty(&f, 0), &h).unwrap();
    let original = first.state().digest().unwrap();
    assert_eq!(code(receive_harvest_custody(&HarvestCustodyRequest {
        opening: first.state(), harvest: &h, landing: &NodeRef::new("other-landing").unwrap(),
        available_at: at(2), as_of: at(2), evidence: &proof(),
    }, &f.units, DEFAULT_WORK_LIMIT)), 218);
    assert_eq!(first.state().digest().unwrap(), original);
}

#[test]
fn alternative_profiles_and_prices_do_not_create_another_physical_harvest() {
    let f = Fixture::new();
    let h = final_cut(&f, vec![fixture::tree(1, 50.)]);
    let other = cut(&f, &mut fixture::slab(vec![fixture::tree(1, 50.)]), 0,
        HarvestPrescription::FinalHarvest { retention_permille: 0 },
        |batch| {
            batch.evidence = fixture::proof(99);
            for price in &mut batch.profiles[0].prices {
                price.gross = f.money(price.gross.mantissa + 100);
            }
        },
    );
    assert_ne!(h.digest(), other.digest());
    let first = receive(&f, &empty(&f, 0), &h).unwrap();
    let independent = receive(&f, &empty(&f, 0), &other).unwrap();
    assert_eq!(first.occurrence(), independent.occurrence());
    assert_eq!(first.harvest(), independent.harvest());
    assert_eq!(first.lots()[0].lot(), independent.lots()[0].lot());
    assert_eq!(code(receive(&f, first.state(), &other)), 218);
}

#[test]
fn conflicting_prescriptions_from_same_opening_cannot_add_stock_twice() {
    let f = Fixture::new();
    let all = final_cut(&f, vec![fixture::tree(1, 50.)]);
    let half = cut(&f, &mut fixture::slab(vec![fixture::tree(1, 50.)]), 0,
        HarvestPrescription::Proportional { removal_permille: 500 }, |_| {},
    );
    let first = receive(&f, &empty(&f, 0), &all).unwrap();
    let independent = receive(&f, &empty(&f, 0), &half).unwrap();
    assert_eq!(first.occurrence(), independent.occurrence());
    assert_ne!(first.harvest(), independent.harvest());
    assert_eq!(code(receive(&f, first.state(), &half)), 218);
}

#[test]
fn fence_and_residue_survive_when_every_sale_lot_has_been_delivered() {
    let f = Fixture::new();
    let h = final_cut(&f, vec![fixture::tree(1, 50.)]);
    let first = receive(&f, &empty(&f, 0), &h).unwrap();
    let delivered = deliver_all(&f, first.state());
    assert!(delivered.active_lots().is_empty());
    assert_eq!(delivered.exits().len(), 2);
    assert_eq!(delivered.harvest_receipts(), first.state().harvest_receipts());
    assert_eq!(code(receive(&f, &delivered, &h)), 218);
}

#[test]
fn allocation_stocks_use_only_this_products_new_commercial_lots() {
    use fforest_core::ids::UnitId;
    let f = Fixture::new();
    let mut slab = fixture::slab(vec![fixture::tree(1, 50.)]);
    let first = cut(
        &f,
        &mut slab,
        0,
        HarvestPrescription::Proportional {
            removal_permille: 500,
        },
        |_| {},
    );
    let opening = receive(&f, &empty(&f, 0), &first).unwrap();
    let last = cut(
        &f,
        &mut slab,
        2,
        HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
        |_| {},
    );
    let next = receive(&f, opening.state(), &last).unwrap();
    assert_eq!(next.state().active_lots().len(), 4);
    assert!(!next.waste().is_empty());
    let product = next.lots()[0].destination().product;
    let unit = UnitId(7);
    assert!(next.allocation_stocks(unit, id(99)).unwrap().is_empty());
    let stocks = next.allocation_stocks(unit, product).unwrap();
    assert_eq!(stocks.len(), 2);
    let mut sources = std::collections::BTreeSet::new();
    for (stock, link) in stocks.iter().zip(next.lots()) {
        let AllocationStock::RealizedCut {
            unit: origin,
            landing,
            cut_at,
            available_at,
            quantity,
            evidence,
        } = stock
        else {
            panic!("expected realized cut")
        };
        assert_eq!(*origin, unit);
        assert_eq!(landing.as_str(), "landing");
        assert_eq!((*cut_at, *available_at), (at(2), at(2)));
        assert_eq!(quantity, link.quantity());
        assert_eq!(evidence.class, EvidenceClass::Assumed);
        assert!(sources.insert(evidence.source.digest));
    }
}

#[test]
fn later_harvest_retains_prior_delivery_history_and_source_clocks() {
    let f = Fixture::new();
    let mut slab = fixture::slab(vec![fixture::tree(1, 50.)]);
    let half = cut(&f, &mut slab, 0, HarvestPrescription::Proportional { removal_permille: 500 }, |_| {});
    let first = receive(&f, &empty(&f, 0), &half).unwrap();
    let delivered = deliver_all(&f, first.state());
    let final_harvest = cut(&f, &mut slab, 2, HarvestPrescription::FinalHarvest { retention_permille: 0 }, |_| {});
    let next = receive(&f, &delivered, &final_harvest).unwrap();
    assert_ne!(next.occurrence(), first.occurrence());
    assert_eq!(next.state().harvest_receipts().len(), 2);
    assert_eq!(next.state().history(), delivered.history());
    assert_eq!(next.state().exits(), delivered.exits());
    assert_eq!(next.state().origin_lots().len(), 4);
    assert_eq!(next.commercial_quantity().fraction(), &WideFrac::integer(1000));
    assert!(next.state().check_replay_extension(&delivered, DEFAULT_WORK_LIMIT).is_ok());
    for lot in next.state().active_lots().values() {
        assert_eq!(lot.cohorts()[0].cut_at(), at(2));
    }
    for exit in next.state().exits() {
        assert_eq!(exit.lot().cohorts()[0].cut_at(), at(0));
    }
}

#[test]
fn waste_only_output_never_creates_sale_lots_and_always_keeps_source_fence() {
    let f = Fixture::new();
    for waste_per_stem in [0, 3] {
        let h = cut(&f, &mut fixture::slab(vec![fixture::tree(1, 50.)]), 0,
            HarvestPrescription::FinalHarvest { retention_permille: 0 },
            |batch| {
                let profile = &mut batch.profiles[0];
                profile.logs.clear();
                profile.prices.clear();
                profile.waste[0].from_mm = 0;
                profile.waste[0].quantity = f.quantity(waste_per_stem);
            },
        );
        let result = receive(&f, &empty(&f, 0), &h).unwrap();
        assert!(result.lots().is_empty());
        assert!(result.state().active_lots().is_empty());
        assert_eq!(result.zero_product_arcs(), 0);
        assert_eq!(result.waste().len(), 1);
        assert_eq!(result.commercial_quantity().fraction(), &WideFrac::integer(0));
        assert_eq!(result.selected_quantity().fraction(), &WideFrac::integer(waste_per_stem * 1000));
        assert_eq!(result.retained_waste(), result.selected_quantity());
        assert_eq!(code(receive(&f, result.state(), &h)), 218);
    }
}

#[test]
fn custody_extension_checks_harvest_time_even_when_no_sale_lot_exists() {
    let f = Fixture::new();
    let previous = empty(&f, 0);
    for cut_day in [0, 1] {
        let h = cut(&f, &mut fixture::slab(vec![fixture::tree(1, 50.)]), cut_day,
            HarvestPrescription::FinalHarvest { retention_permille: 0 },
            |batch| {
                let profile = &mut batch.profiles[0];
                profile.logs.clear();
                profile.prices.clear();
                profile.waste[0].from_mm = 0;
                profile.waste[0].quantity = f.quantity(3);
            },
        );
        let ingress = receive(&f, &previous, &h).unwrap();
        assert!(ingress.state().origin_lots().is_empty());
        assert_eq!(ingress.state().harvest_receipts()[&ingress.occurrence()].cut_at(), at(cut_day));
        let later = replay_custody(ingress.state(), &CustodyBatch {
            world: previous.context().world().clone(),
            through: at(3), as_of: at(3), events: vec![],
        }, &f.units, DEFAULT_WORK_LIMIT).unwrap().into_next_state();
        if cut_day == 0 {
            assert_eq!(later.check_replay_extension(&previous, DEFAULT_WORK_LIMIT)
                .unwrap_err().code().0, 210);
        } else {
            assert!(later.check_replay_extension(&previous, DEFAULT_WORK_LIMIT).is_ok());
        }
        assert!(later.check_replay_extension(ingress.state(), DEFAULT_WORK_LIMIT).is_ok());
        assert_eq!(empty(&f, 3).check_replay_extension(ingress.state(), DEFAULT_WORK_LIMIT)
            .unwrap_err().code().0, 218);
    }
}

#[test]
fn custody_extension_retains_exact_harvest_ingress_even_after_all_lots_exit() {
    let f = Fixture::new();
    let h = final_cut(&f, vec![fixture::tree(1, 50.)]);
    let ingress = receive(&f, &empty(&f, 0), &h).unwrap();
    let previous = deliver_all(&f, ingress.state());
    let advanced = replay_custody(&previous, &CustodyBatch {
        world: previous.context().world().clone(),
        through: at(3), as_of: at(3), events: vec![],
    }, &f.units, DEFAULT_WORK_LIMIT).unwrap().into_next_state();
    let used = advanced.check_replay_extension(&previous, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(advanced.check_replay_extension(&previous, used - 1).unwrap_err().code().0, 242);
    assert_eq!(empty(&f, 3).check_replay_extension(&previous, DEFAULT_WORK_LIMIT)
        .unwrap_err().code().0, 218);

    let changed = receive_harvest_custody(&HarvestCustodyRequest {
        opening: &empty(&f, 0), harvest: &h, landing: &NodeRef::new("landing").unwrap(),
        available_at: at(0), as_of: at(0), evidence: &HaulEvidence {
            source: EvidenceRef { digest: id(199) }, class: EvidenceClass::Assumed,
        },
    }, &f.units, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(changed.state().origin_lots(), ingress.state().origin_lots());
    assert_eq!(changed.state().check_replay_extension(ingress.state(), DEFAULT_WORK_LIMIT)
        .unwrap_err().code().0, 218);
}

#[test]
fn chronology_and_unavailable_cut_sources_refuse_without_a_next_state() {
    let f = Fixture::new();
    let h = final_cut(&f, vec![fixture::tree(1, 50.)]);
    assert_eq!(code(receive(&f, &empty(&f, 2), &h)), 210);
    let opening = empty(&f, 0);
    for (available, as_of, refusal) in [(-1, 0, 210), (1, 0, 108)] {
        assert_eq!(code(receive_harvest_custody(&HarvestCustodyRequest {
            opening: &opening, harvest: &h, landing: &NodeRef::new("landing").unwrap(),
            available_at: at(available), as_of: at(as_of), evidence: &proof(),
        }, &f.units, DEFAULT_WORK_LIMIT)), refusal);
    }
    assert!(opening.harvest_receipts().is_empty());
    assert!(opening.active_lots().is_empty());
}

#[test]
fn full_world_and_measurement_coordinate_must_match() {
    let f = Fixture::new();
    let h = final_cut(&f, vec![fixture::tree(1, 50.)]);
    let wrong_world = CustodyState::new(CustodyContext::new(
        WorldKind::Shadow { tenant: TenantId::new("another-world").unwrap() },
        MeasUnit(4), f.measure.clone(), &f.units,
    ).unwrap(), at(0), at(0), &[], &f.units, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(code(receive(&f, &wrong_world, &h)), 114);
    let wrong_unit = CustodyState::new(CustodyContext::new(
        fixture::context().world, MeasUnit(3), f.measure.clone(), &f.units,
    ).unwrap(), at(0), at(0), &[], &f.units, DEFAULT_WORK_LIMIT).unwrap();
    assert!(receive(&f, &wrong_unit, &h).is_err());
}

#[test]
fn deterministic_receipts_retain_exact_selected_product_and_source() {
    let f = Fixture::new();
    let h = final_cut(&f, vec![fixture::tree(1, 50.), fixture::tree(2, 25.)]);
    let opening = empty(&f, 0);
    let a = receive(&f, &opening, &h).unwrap();
    let b = receive(&f, &opening, &h).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.commercial_quantity().fraction(), &WideFrac::integer(3000));
    assert_eq!(a.retained_waste().fraction(), &WideFrac::integer(1500));
    assert_eq!(canonical::encode(&canonical::decode(a.p8_bytes()).unwrap()).unwrap(), a.p8_bytes());
}

#[test]
fn bounded_work_never_returns_partial_ingress() {
    let f = Fixture::new();
    let h = final_cut(&f, vec![fixture::tree(1, 50.)]);
    let opening = empty(&f, 0);
    let before = opening.digest().unwrap();
    let request = HarvestCustodyRequest {
        opening: &opening, harvest: &h, landing: &NodeRef::new("landing").unwrap(),
        available_at: at(0), as_of: at(0), evidence: &proof(),
    };
    assert_eq!(code(receive_harvest_custody(&request, &f.units, 0)), 242);
    assert_eq!(code(receive_harvest_custody(&request, &f.units, DEFAULT_WORK_LIMIT + 1)), 242);
    assert_eq!(opening.digest().unwrap(), before);
}

#[test]
fn selected_lot_drives_acceptance_invoice_actual_cash_and_dated_value() {
    let result = cash_probe::run().unwrap();
    assert_eq!(result.ingress.lots().len(), 2);
    assert_eq!(result.delivered.active_lots().len(), 1);
    assert_eq!(result.delivered.exits().len(), 1);
    assert_eq!(result.delivered.harvest_receipts(), result.ingress.state().harvest_receipts());
    assert_eq!(result.invoiced.cash_report().totals().invoiced_gross.mantissa, 10_000_000);
    assert_eq!(result.invoiced.cash_report().totals().actual_cash.mantissa, 0);
    assert_eq!(result.paid.totals().actual_cash.mantissa, 10_000_000);
    assert_eq!(result.paid.receipts().len(), 1);
    assert_eq!(result.paid.receipts()[0].cash().settlement_at, at(61));
    assert_eq!(result.value.total().amount.mantissa, 9_920_118);
    assert_eq!(result.ingress.retained_waste().fraction(), &WideFrac::integer(1000));
}

#[test]
fn split_delivery_preserves_ingress_fence_and_original_cut_clock() {
    let f = Fixture::new();
    let h = final_cut(&f, vec![fixture::tree(1, 50.)]);
    let first = receive(&f, &empty(&f, 0), &h).unwrap();
    let parent = first.lots()[0].lot();
    let split = CustodyEvent {
        id: id(200), world: fixture::context().world,
        at: at(1), available_at: at(1), evidence: proof(),
        action: CustodyAction::Split {
            lot: parent,
            children: vec![
                LotShare::new(LotId(id(202)), f.quantity(500)),
                LotShare::new(LotId(id(203)), f.quantity(500)),
            ],
        },
    };
    let delivery = CustodyEvent {
        id: id(201), world: fixture::context().world,
        at: at(2), available_at: at(2), evidence: proof(),
        action: CustodyAction::AcceptedDelivery {
            lot: LotId(id(202)), route: route(), acceptance: proof(),
        },
    };
    let moved = replay_custody(first.state(), &CustodyBatch {
        world: fixture::context().world, through: at(2), as_of: at(2),
        events: vec![split, delivery],
    }, &f.units, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(moved.delivered().fraction(), &WideFrac::integer(500));
    assert_eq!(moved.closing_quantity().fraction(), &WideFrac::integer(1500));
    let state = moved.next_state();
    assert!(state.seen_lot_ids().contains(&parent));
    assert!(state.lot(parent).is_none());
    assert_eq!(state.harvest_receipts(), first.state().harvest_receipts());
    assert_eq!(state.lot(LotId(id(203))).unwrap().cohorts()[0].cut_at(), at(0));
    assert_eq!(state.exits()[0].lot().cohorts()[0].origin(), parent);
    assert_eq!(code(receive(&f, state, &h)), 218);
}


#[test]
fn annual_cycle_cut_enters_custody_without_cutting_grown_survivors() {
    use fforest_core::{
        ids::MemberId,
        kernelctl::{CancelProbe, DeterminismClass, KernelCtl, WorkBudget as CycleBudget},
        rand::PhiloxKey,
        time::CivilDate,
    };
    use fforest_growth::{
        cycle::{
            AnnualCycleRequest, CycleClock, CycleLimits, DatedStepContext,
            GrowthBoundary, advance_cycle_batch,
        },
        projection::{BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw},
    };
    use fforest_market::woodflow::harvest_bucking::buck_committed_harvest;

    struct Continue;
    impl CancelProbe for Continue {
        fn requested(&self) -> bool { false }
    }

    let f = Fixture::new();
    let mut slab = fixture::slab(vec![fixture::tree(1, 50.)]);
    let opening_context = fixture::context();
    let prescription = HarvestPrescription::Proportional { removal_permille: 500 };
    let preview = fixture::prepare(&slab, prescription);
    let profiles = f.batch(&preview);
    let mut clock = CycleClock::new(&slab, vec![DatedStepContext {
        context: opening_context.clone(),
        on: CivilDate::new(1970, 1, 1).unwrap(),
    }]).unwrap();
    let report = advance_cycle_batch(
        &KernelCtl {
            seed: PhiloxKey { seed: 7, kernel: 1, tile: 0 },
            now: at(0),
            budget: CycleBudget { stand_years: 1, solver_iters: 0 },
            determinism: DeterminismClass::DeterministicPerIsa,
            cancel: &Continue,
        },
        &mut slab,
        &mut clock,
        vec![AnnualCycleRequest {
            list: opening_context.list.clone(),
            closing: GrowthBoundary {
                at: at(365),
                on: CivilDate::new(1971, 1, 1).unwrap(),
            },
            harvest: Some(HarvestRequest {
                context: opening_context.clone(),
                prescription,
                waste: WasteDisposition::LeaveOnSite,
                source: id(31),
                limits: HarvestLimits::default(),
            }),
            establishment: None,
        }],
        CycleLimits::default(),
        |post_cut, context| {
            let terms = post_cut.stand(&context.list).unwrap().records().map(|row| FiveYearTerms {
                rec_id: row.rec_id,
                dds_in2: 0.,
                bark_ratio: 1.,
                height_increment_ft: 5.,
                mortality_probability: 0.,
            }).collect();
            BoundFiveYearTerms::bind(
                post_cut,
                context.clone(),
                MemberId::new("cycle-custody-supplied-member").unwrap(),
                Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
                terms,
            )
        },
    ).unwrap();
    let closing = slab.digest();
    let live = slab.stand(&opening_context.list).unwrap();
    assert_eq!(live.trees_per_acre(), &[25.]);
    assert_eq!(live.heights_ft(), &[21.]);
    let committed = report.stands()[0].harvest().unwrap();
    assert_eq!(committed.report().removals[0].opening.ht_ft, 20.);
    assert_eq!(committed.report().summary.removed_tpa, 25.);
    let selected = buck_committed_harvest(
        committed, &opening_context, profiles, &f.products, &f.economics(), DEFAULT_WORK_LIMIT,
    ).unwrap();
    let ingress = receive(&f, &empty(&f, 0), &selected).unwrap();
    assert_eq!(ingress.commercial_quantity().fraction(), &WideFrac::integer(1000));
    assert_eq!(ingress.retained_waste().fraction(), &WideFrac::integer(500));
    assert_eq!(slab.digest(), closing);
    assert_eq!(slab.stand(&opening_context.list).unwrap().trees_per_acre(), &[25.]);
    assert_eq!(clock.boundary(&opening_context.list).unwrap().context.from, at(365));
}
