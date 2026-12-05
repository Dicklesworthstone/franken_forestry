#[allow(dead_code)]
#[path = "../examples/physical_rotation.rs"]
mod fixture;

#[allow(dead_code)]
#[path = "../examples/harvest_bucking_probe/fixture.rs"]
mod merchandising_fixture;

use fforest_core::{
    canonical,
    kernelctl::{CancelProbe, DeterminismClass, KernelStop, NeverCancel},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    units::{EvidenceClass, Ratio},
};
use fforest_growth::{
    harvest::{HarvestPrescription, WasteDisposition},
    projection::ProjectionError,
    regen::{PlantingEvidence, StockClass, SurvivalRow, SurvivalTable, record_id_for},
    state::WorldTreeSlab,
};
use fforest_market::{
    regime::physical::*,
    woodflow::harvest_bucking::{HarvestProfileBatch, buck_committed_harvest},
};
use fixture::{Fixture, at, date, id, source, supplied_terms};
use std::cell::Cell;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 0.0001, "{a} differs from {b}");
}
fn live(result: &CompiledPhysicalRegime) -> f64 {
    result
        .terminal_records()
        .iter()
        .map(|r| f64::from(r.tpa))
        .sum()
}
fn survival(f: &Fixture) -> Option<SuppliedSurvival<'_>> {
    Some(SuppliedSurvival {
        table: &f.survival,
        available_at: at(2029),
    })
}

#[test]
fn thin_final_harvest_establishment_and_growth_form_one_debited_trajectory() {
    let f = Fixture::new();
    let opening = f.slab.digest();
    let result = f.compile().unwrap();
    let cuts: Vec<_> = result
        .events()
        .iter()
        .filter_map(|event| match event {
            PhysicalEvent::Harvest { report, .. } => Some(report.report()),
            _ => None,
        })
        .collect();
    assert_eq!(cuts.len(), 2);
    close(cuts[0].summary.removed_tpa, 20.0);
    close(cuts[1].summary.removed_tpa, 64.8);
    assert_eq!(cuts[1].summary.residual_tpa, 0.0);
    close(live(&result), 432.0);
    assert_eq!(result.terminal_records()[0].tpa, 0.0);
    assert_eq!(
        result.terminal_records()[1].rec_id,
        record_id_for(2032, 0).unwrap()
    );
    assert_eq!(result.terminal_context().from, at(2033));
    assert!(
        result
            .events()
            .windows(2)
            .all(|pair| pair[0].at() <= pair[1].at())
    );
    assert_eq!(result.evidence(), &EvidenceClass::Assumed);
    assert_eq!(result.record_work(), 9);
    assert_eq!(f.slab.digest(), opening);
    assert_eq!(result.obligations().len(), 1);
    assert_eq!(
        result.obligations()[0].status,
        PlantByStatus::Satisfied {
            at: at(2031),
            steps: vec![2]
        }
    );
}

#[test]
fn compiled_thinning_merchandises_after_replanting_without_another_stand_debit() {
    let physical = Fixture::new();
    let products = merchandising_fixture::Fixture::new();
    let source_before = physical.slab.digest();
    let result = physical.compile().unwrap();
    let terminal = result.terminal_slab().unwrap();
    let terminal_before = terminal.digest();
    let receipt_before = result.p8_bytes().to_vec();
    let cut = result
        .events()
        .iter()
        .find_map(|event| match event {
            PhysicalEvent::Harvest { action, report } if action.step_idx == 0 => Some(report),
            _ => None,
        })
        .unwrap();
    let report = cut.report();
    assert_eq!(report.context.from, at(2029));
    assert_eq!(result.terminal_context().from, at(2033));
    assert_eq!(report.removals.len(), 1);
    assert_eq!(report.removals[0].opening.ht_ft, 60.0);

    // These explicit supplied log candidates end at 4 m. The remainder is
    // waste through the original tree's exact 60 ft = 18,288 mm top. Geometry
    // and weights bind the thinning's opening, not the replanted terminal.
    let batch = || HarvestProfileBatch {
        context: report.context.clone(),
        opening: report.opening,
        stand_acres: products.area(20),
        evidence: merchandising_fixture::proof(6),
        profiles: report
            .removals
            .iter()
            .map(|removed| {
                let mut profile = products.profile(removed.opening);
                profile.stations.last_mut().unwrap().height_mm = 18_288;
                profile.waste[0].to_mm = 18_288;
                profile
            })
            .collect(),
    };
    let merchandise = buck_committed_harvest(
        cut,
        &report.context,
        batch(),
        &products.products,
        &products.economics(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(merchandise.harvest(), report);
    assert_eq!(
        merchandise.lineage()[0].represented_stems(),
        Ratio::new(400, 1).unwrap()
    );
    assert_eq!(
        merchandise.bucking().by_draw()[0].optimal.fraction(),
        &WideFrac::integer(11_600)
    );
    assert_eq!(
        merchandise.bucking().by_draw()[0].greedy.fraction(),
        &WideFrac::integer(9_200)
    );

    // Reusing the original receipt is a replay of merchandising, not a second
    // cut. A later terminal context is refused even though this is one stand.
    let repeated = buck_committed_harvest(
        cut,
        &report.context,
        batch(),
        &products.products,
        &products.economics(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(merchandise.digest(), repeated.digest());
    assert_eq!(
        buck_committed_harvest(
            cut,
            result.terminal_context(),
            batch(),
            &products.products,
            &products.economics(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err()
        .code()
        .0,
        214
    );
    assert_eq!(physical.slab.digest(), source_before);
    assert_eq!(terminal.digest(), terminal_before);
    assert_eq!(result.p8_bytes(), receipt_before);
    assert_eq!(result.terminal_slab().unwrap().digest(), terminal_before);
    close(live(&result), 432.0);
}

#[test]
fn every_growth_query_sees_actual_residual_records_and_the_intervention_history() {
    let f = Fixture::new();
    let mut observed = Vec::new();
    compile_physical_regime(
        &f.slab,
        &f.spec,
        survival(&f),
        &f.control(&NeverCancel),
        |q, stand| {
            observed.push((
                q.from.on.year(),
                stand.density().trees_per_acre,
                q.interventions
                    .iter()
                    .map(|a| a.step_idx)
                    .collect::<Vec<_>>(),
            ));
            supplied_terms(q, stand)
        },
    )
    .unwrap();
    assert_eq!(observed.len(), 4);
    close(observed[0].1, 80.0);
    close(observed[1].1, 72.0);
    close(observed[2].1, 0.0);
    close(observed[3].1, 480.0);
    assert_eq!(observed[0].2, vec![0]);
    assert_eq!(observed[2].2, vec![0, 1, 2]);
}

#[test]
fn retained_trees_grow_during_establishment_but_seedlings_do_not_receive_survival_twice() {
    let mut f = Fixture::new();
    let PhysicalAction::Harvest { prescription, .. } = &mut f.spec.actions[1].action else {
        unreachable!()
    };
    *prescription = HarvestPrescription::FinalHarvest {
        retention_permille: 100,
    };
    let result = f.compile().unwrap();
    let establishment = result
        .events()
        .iter()
        .find_map(|event| match event {
            PhysicalEvent::Establishment { report, .. } => Some(report),
            _ => None,
        })
        .unwrap();
    close(establishment.summary.stored_surviving_tpa, 480.0);
    let first_year = result
        .events()
        .iter()
        .find_map(|event| match event {
            PhysicalEvent::Growth(g) if g.to.on.year() == 2032 => Some(g),
            _ => None,
        })
        .unwrap();
    close(first_year.advance.projection.summary.opening_tpa, 6.48);
    close(first_year.advance.storage.closing_tpa, 5.832);
    close(live(&result), 437.2488);
}

#[test]
fn simultaneous_species_and_stock_actions_are_one_batch_with_distinct_cohorts() {
    let mut f = Fixture::new();
    for (step, species, tpa, stock) in [
        (3, 111, 100.0, StockClass::NaturalSeedling),
        (4, 131, 50.0, StockClass::ContainerizedVarietal),
    ] {
        f.spec.actions.push(ScheduledAction {
            event: id(40 + step as u8),
            step_idx: step,
            at: at(2031),
            source: source(50 + step as u8),
            action: PhysicalAction::Plant {
                species,
                trees_per_acre: tpa,
                stock,
                site_prep: "None".into(),
            },
        });
    }
    f.survival = SurvivalTable::new(
        PlantingEvidence {
            source: id(60),
            class: EvidenceClass::Assumed,
        },
        vec![],
        vec![
            SurvivalRow {
                group: "131".into(),
                site_prep: "None".into(),
                stock: None,
                first_year_survival: 0.8,
                stock_dbh_in: 0.5,
                stock_ht_ft: 4.0,
                stock_cr_pct: 80,
            },
            SurvivalRow {
                group: "131".into(),
                site_prep: "None".into(),
                stock: Some(StockClass::ContainerizedVarietal),
                first_year_survival: 0.5,
                stock_dbh_in: 0.5,
                stock_ht_ft: 4.0,
                stock_cr_pct: 80,
            },
            SurvivalRow {
                group: "111".into(),
                site_prep: "None".into(),
                stock: None,
                first_year_survival: 0.6,
                stock_dbh_in: 0.5,
                stock_ht_ft: 4.0,
                stock_cr_pct: 80,
            },
        ],
    )
    .unwrap();
    let result = f.compile().unwrap();
    let batches: Vec<_> = result
        .events()
        .iter()
        .filter_map(|event| match event {
            PhysicalEvent::Establishment { report, .. } => Some(report),
            _ => None,
        })
        .collect();
    assert_eq!(batches.len(), 1);
    let cohorts = &batches[0].cohorts;
    assert_eq!(
        cohorts.iter().map(|c| c.entry.step_idx).collect::<Vec<_>>(),
        vec![3, 2, 4]
    );
    assert_eq!(
        cohorts.iter().map(|c| c.record.tpa).collect::<Vec<_>>(),
        vec![60.0, 480.0, 25.0]
    );
    close(live(&result), 508.5);
}

#[test]
fn repeated_cuts_at_one_boundary_never_restore_previously_removed_stock() {
    let mut f = Fixture::new();
    f.spec.boundaries.truncate(1);
    f.spec.plant_by = None;
    f.spec.actions = [500, 500, 1000]
        .into_iter()
        .enumerate()
        .map(|(i, share)| ScheduledAction {
            event: id(70 + i as u8),
            step_idx: i as u32,
            at: at(2029),
            source: source(80 + i as u8),
            action: PhysicalAction::Harvest {
                prescription: HarvestPrescription::Proportional {
                    removal_permille: share,
                },
                waste: WasteDisposition::LeaveOnSite,
            },
        })
        .collect();
    let result = f.compile().unwrap();
    let removed: Vec<_> = result
        .events()
        .iter()
        .filter_map(|event| match event {
            PhysicalEvent::Harvest { report, .. } => Some(report.report().summary.removed_tpa),
            _ => None,
        })
        .collect();
    assert_eq!(removed, vec![50.0, 25.0, 25.0]);
    assert_eq!(live(&result), 0.0);
    f.spec.actions.push(ScheduledAction {
        event: id(74),
        step_idx: 4,
        at: at(2029),
        source: source(84),
        action: PhysicalAction::Harvest {
            prescription: HarvestPrescription::FinalHarvest {
                retention_permille: 0,
            },
            waste: WasteDisposition::LeaveOnSite,
        },
    });
    assert!(matches!(
        f.compile(),
        Err(PhysicalCompileError::HarvestBeforeEstablishment(4))
    ));
}

#[test]
fn compilation_repeats_exactly_and_ignores_other_stand_storage() {
    let mut f = Fixture::new();
    let a = f.compile().unwrap();
    let b = f.compile().unwrap();
    assert_eq!(a.p8_bytes(), b.p8_bytes());
    assert_eq!(
        canonical::encode(&canonical::decode(a.p8_bytes()).unwrap()).unwrap(),
        a.p8_bytes()
    );
    let records: Vec<_> = f
        .slab
        .stand(&f.spec.context.list)
        .unwrap()
        .records()
        .collect();
    let mut other = f.spec.context.list.clone();
    other.realization += 1;
    f.slab = WorldTreeSlab::new(vec![
        (other, records.clone()),
        (f.spec.context.list.clone(), records),
    ])
    .unwrap();
    let c = f.compile().unwrap();
    assert_eq!(a.p8_bytes(), c.p8_bytes());
    f.spec.actions[0].source.reference = id(91);
    let changed_source = f.compile().unwrap();
    assert_eq!(a.terminal(), changed_source.terminal());
    assert_ne!(a.digest(), changed_source.digest());
}

#[test]
fn terminal_state_can_start_another_compile_without_replaying_planting() {
    let f = Fixture::new();
    let first = f.compile().unwrap();
    let terminal = first.terminal_slab().unwrap();
    let next = PhysicalRegimeSpec {
        context: first.terminal_context().clone(),
        boundaries: vec![
            SiteBoundary {
                at: at(2033),
                on: date(2033),
            },
            SiteBoundary {
                at: at(2034),
                on: date(2034),
            },
        ],
        actions: vec![],
        plant_by: None,
        limits: PhysicalLimits::default(),
    };
    let result = compile_physical_regime(
        &terminal,
        &next,
        None,
        &f.control(&NeverCancel),
        supplied_terms,
    )
    .unwrap();
    assert_eq!(result.opening(), first.terminal());
    close(live(&result), 388.8);
    assert_eq!(result.events().len(), 1);
}

#[test]
fn a_late_invalid_growth_response_returns_no_partial_trajectory_or_input_mutation() {
    let f = Fixture::new();
    let original = f.slab.digest();
    let mut calls = 0;
    let result = compile_physical_regime(
        &f.slab,
        &f.spec,
        survival(&f),
        &f.control(&NeverCancel),
        |q, stand| {
            calls += 1;
            let mut terms = supplied_terms(q, stand)?;
            if calls == 4 {
                terms.rows[0].dds_in2 = f32::NAN;
            }
            Ok(terms)
        },
    );
    assert!(matches!(
        result,
        Err(PhysicalCompileError::Growth(ProjectionError::InvalidTerm(
            _,
            "dds_in2"
        )))
    ));
    assert_eq!(calls, 4);
    assert_eq!(f.slab.digest(), original);
}

#[test]
fn new_cohorts_require_fresh_member_terms_and_a_declared_partial_cycle_law() {
    let f = Fixture::new();
    let error = compile_physical_regime(
        &f.slab,
        &f.spec,
        survival(&f),
        &f.control(&NeverCancel),
        |q, stand| {
            let mut terms = supplied_terms(q, stand)?;
            terms.rows.retain(|row| row.rec_id == 1);
            Ok(terms)
        },
    )
    .unwrap_err();
    assert!(matches!(
        error,
        PhysicalCompileError::Growth(ProjectionError::RecordRosterMismatch)
    ));
    let error = compile_physical_regime(
        &f.slab,
        &f.spec,
        survival(&f),
        &f.control(&NeverCancel),
        |q, stand| {
            let mut terms = supplied_terms(q, stand)?;
            terms.partial_cycle = None;
            Ok(terms)
        },
    )
    .unwrap_err();
    assert_eq!(error.code().unwrap().0, 702);
}

#[test]
fn dates_order_and_event_identity_are_checked_before_growth() {
    let f = Fixture::new();
    let mut cases = Vec::new();
    let mut invalid = f.spec.clone();
    invalid.boundaries[1].on = date(2031); // omitted a site growth year
    cases.push(invalid);
    let mut invalid = f.spec.clone();
    invalid.actions.swap(0, 1);
    cases.push(invalid);
    let mut invalid = f.spec.clone();
    invalid.actions[1].at = at(2031).checked_add_days(1).unwrap();
    cases.push(invalid);
    let mut invalid = f.spec.clone();
    invalid.actions[2].event = invalid.actions[0].event;
    cases.push(invalid);
    let mut invalid = f.spec.clone();
    invalid.actions[2].step_idx = invalid.actions[0].step_idx;
    cases.push(invalid);
    let mut invalid = f.spec.clone();
    invalid.actions[1].action = f.spec.actions[2].action.clone();
    invalid.actions[2].action = f.spec.actions[1].action.clone();
    cases.push(invalid);
    for invalid in cases {
        let mut called = false;
        assert!(
            compile_physical_regime(
                &f.slab,
                &invalid,
                survival(&f),
                &f.control(&NeverCancel),
                |q, stand| {
                    called = true;
                    supplied_terms(q, stand)
                }
            )
            .is_err()
        );
        assert!(!called);
    }
    // The ordinary fixture crosses leap year 2032; no interval is reduced to
    // an assumed 365-day growth year.
    assert!(f.compile().is_ok());
}

#[test]
fn planting_requires_a_complete_age_one_horizon_and_applicable_survival() {
    let mut f = Fixture::new();
    f.spec.actions[2].at = at(2033);
    assert!(matches!(
        f.compile(),
        Err(PhysicalCompileError::PlantAtHorizon(2))
    ));
    f.spec.actions[2].at = at(2031);
    let error = compile_physical_regime(
        &f.slab,
        &f.spec,
        None,
        &f.control(&NeverCancel),
        supplied_terms,
    )
    .unwrap_err();
    assert_eq!(error.code().unwrap().0, 143);
    let PhysicalAction::Plant { species, .. } = &mut f.spec.actions[2].action else {
        unreachable!()
    };
    *species = 111;
    assert_eq!(f.compile().unwrap_err().code().unwrap().0, 143);
}

#[test]
fn declared_plant_by_constraints_cannot_be_replaced_with_costs_or_zero_dose() {
    let mut f = Fixture::new();
    f.spec.actions.pop();
    assert_eq!(f.compile().unwrap_err().code().unwrap().0, 141);
    f.spec.plant_by.as_mut().unwrap().within_days = 10_000;
    let pending = f.compile().unwrap();
    assert_eq!(
        pending.obligations()[0].status,
        PlantByStatus::PendingAtHorizon
    );
    assert!(pending.obligations()[0].due_at > at(2033));

    let mut f = Fixture::new();
    let PhysicalAction::Plant { trees_per_acre, .. } = &mut f.spec.actions[2].action else {
        unreachable!()
    };
    *trees_per_acre = 0.0;
    assert!(matches!(
        f.compile(),
        Err(PhysicalCompileError::EmptyPlantingDose)
    ));
}

#[test]
fn sources_obey_knowledge_time_and_never_improve_evidence() {
    let mut f = Fixture::new();
    f.spec.actions[0].source.available_at = at(2030);
    assert_eq!(f.compile().unwrap_err().code().unwrap().0, 108);
    f.spec.actions[0].source.available_at = at(2029);
    let error = compile_physical_regime(
        &f.slab,
        &f.spec,
        Some(SuppliedSurvival {
            table: &f.survival,
            available_at: at(2030),
        }),
        &f.control(&NeverCancel),
        supplied_terms,
    )
    .unwrap_err();
    assert_eq!(error.code().unwrap().0, 108);
    let error = compile_physical_regime(
        &f.slab,
        &f.spec,
        survival(&f),
        &f.control(&NeverCancel),
        |q, stand| {
            let mut terms = supplied_terms(q, stand)?;
            terms.source.available_at = at(2030);
            Ok(terms)
        },
    )
    .unwrap_err();
    assert_eq!(error.code().unwrap().0, 108);
    f.spec.actions[2].source.class = EvidenceClass::Assertion;
    assert_eq!(f.compile().unwrap().evidence(), &EvidenceClass::Assertion);
}

#[test]
fn bounded_work_and_cancellation_stop_the_whole_run_without_changing_the_world() {
    let mut f = Fixture::new();
    let original = f.slab.digest();
    let mut ctl = f.control(&NeverCancel);
    ctl.budget.stand_years = 2;
    assert!(matches!(
        compile_physical_regime(&f.slab, &f.spec, survival(&f), &ctl, supplied_terms),
        Err(PhysicalCompileError::Control(
            KernelStop::BudgetExhausted { .. }
        ))
    ));
    assert_eq!(f.slab.digest(), original);

    struct Signal(Cell<bool>);
    impl CancelProbe for Signal {
        fn requested(&self) -> bool {
            self.0.get()
        }
    }
    let signal = Signal(Cell::new(false));
    let ctl = f.control(&signal);
    let mut calls = 0;
    assert!(matches!(
        compile_physical_regime(&f.slab, &f.spec, survival(&f), &ctl, |q, stand| {
            calls += 1;
            if calls == 2 {
                signal.0.set(true);
            }
            supplied_terms(q, stand)
        }),
        Err(PhysicalCompileError::Control(KernelStop::Cancelled { .. }))
    ));
    assert_eq!(calls, 2);
    assert_eq!(f.slab.digest(), original);

    f.spec.limits.max_records = 1;
    assert!(matches!(
        f.compile(),
        Err(PhysicalCompileError::ResourceLimit("stand records"))
    ));
    assert_eq!(f.slab.digest(), original);
    f.spec.limits = PhysicalLimits {
        max_records: 100,
        max_record_work: 2,
    };
    assert!(matches!(
        f.compile(),
        Err(PhysicalCompileError::ResourceLimit("record work"))
    ));
    assert_eq!(f.slab.digest(), original);
}

#[test]
fn floating_growth_does_not_claim_exact_or_portable_determinism() {
    let f = Fixture::new();
    for class in [DeterminismClass::Exact, DeterminismClass::BitwisePortable] {
        let mut ctl = f.control(&NeverCancel);
        ctl.determinism = class;
        assert!(matches!(
            compile_physical_regime(&f.slab, &f.spec, survival(&f), &ctl, supplied_terms),
            Err(PhysicalCompileError::UnsupportedDeterminism)
        ));
    }
}

#[test]
fn site_model_rebinds_after_thinning_and_seedling_establishment() {
    let f = Fixture::new();
    let mut draw = fixture::site_draw();
    draw.source.class = EvidenceClass::Measured;
    let regime = f.compile_site(&draw).unwrap();
    let mut openings = Vec::new();
    for event in regime.events() {
        if let PhysicalEvent::SiteGrowth {
            advance, source, ..
        } = event
        {
            let flow = advance.projection.summary;
            // Independent annual survival from this interval's actual opening BA.
            let hazard = (-4.0 + 0.01 * flow.opening_ba_ft2_ac).exp();
            close(flow.closing_tpa, flow.opening_tpa * (-hazard).exp());
            assert_eq!(source.class, EvidenceClass::ModelledUncalibrated);
            openings.push(flow.opening_tpa);
        }
    }
    assert_eq!(openings.len(), 4);
    close(openings[0], 80.0);
    close(openings[2], 0.0);
    close(openings[3], 480.0);
    assert_eq!(regime.evidence(), &EvidenceClass::Assumed);
    let record = canonical::decode(regime.p8_bytes()).unwrap();
    assert_eq!(
        record.get("method").unwrap().as_str(),
        Some("site-model-physical-regime-v1")
    );
    assert!(record.get("site_growth_draw").is_some());

    let legacy = f.compile().unwrap();
    let old_record = canonical::decode(legacy.p8_bytes()).unwrap();
    assert_eq!(
        old_record.get("method").unwrap().as_str(),
        Some("supplied-physical-regime-v1")
    );
    assert!(old_record.get("site_growth_draw").is_none());
}

#[test]
fn site_draw_is_order_independent_and_binds_unused_species_and_availability() {
    let f = Fixture::new();
    let original = f.slab.digest();
    let mut draw = fixture::site_draw();
    let base = f.compile_site(&draw).unwrap();
    let mut unused = draw.species[0];
    unused.species = 999;
    draw.species.push(unused);
    let extended = f.compile_site(&draw).unwrap();
    assert_eq!(extended.terminal(), base.terminal());
    assert_ne!(extended.digest(), base.digest());
    draw.species.reverse();
    assert_eq!(f.compile_site(&draw).unwrap().digest(), extended.digest());
    draw.source.available_at = at(2030);
    assert!(matches!(
        f.compile_site(&draw),
        Err(PhysicalCompileError::SourceUnavailable(_))
    ));
    draw.source.available_at = at(2029);
    draw.species.pop();
    assert!(matches!(
        f.compile_site(&draw),
        Err(PhysicalCompileError::SiteGrowth(
            fforest_growth::families::ModelError::MissingSpecies { species: 131, .. }
        ))
    ));
    assert_eq!(f.slab.digest(), original);
}

#[test]
fn site_regime_preserves_annual_hazard_after_five_year_probability_saturates() {
    let mut f = Fixture::new();
    f.spec.actions.clear();
    f.spec.boundaries.truncate(2);
    let mut draw = fixture::site_draw();
    let coeff = &mut draw.species[0].log_annual_hazard;
    coeff.intercept = 9.0_f64.ln();
    coeff.basal_area = 0.0;
    // Converting this law to the legacy five-year probability would kill
    // the entire stand in year one, since 1 - exp(-45) rounds to 1.
    assert_eq!(1.0 - (-45.0_f64).exp(), 1.0);
    let regime = f.compile_site(&draw).unwrap();
    assert!(live(&regime) > 0.0);
    close(live(&regime), 100.0 * (-9.0_f64).exp());
}
