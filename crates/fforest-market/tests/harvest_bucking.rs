#[path = "../examples/harvest_bucking_probe/fixture.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{Digest32, TenantId, WorldKind},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    units::{EvidenceClass, MeasUnit, MeasuredQty, Ratio, UnitRegistry},
};
use fforest_growth::{
    harvest::{HarvestPrescription, PreparedHarvest},
    state::WorldTreeSlab,
};
use fforest_market::woodflow::{HaulError, harvest_bucking::*};
use fixture::*;

fn final_cut(slab: &WorldTreeSlab) -> PreparedHarvest {
    prepare(
        slab,
        HarvestPrescription::FinalHarvest {
            retention_permille: 0,
        },
    )
}
fn run(
    f: &Fixture,
    slab: &mut WorldTreeSlab,
    cut: PreparedHarvest,
    batch: HarvestProfileBatch,
) -> Result<HarvestBuckingReport, HaulError> {
    buck_harvest(
        slab,
        cut,
        &context(),
        batch,
        &f.products,
        &f.economics(),
        DEFAULT_WORK_LIMIT,
    )
}
fn refusal_unchanged(
    f: &Fixture,
    slab: &mut WorldTreeSlab,
    cut: PreparedHarvest,
    batch: HarvestProfileBatch,
    code: u16,
) {
    let opening = slab.digest();
    assert_eq!(run(f, slab, cut, batch).unwrap_err().code().0, code);
    assert_eq!(slab.digest(), opening);
}

#[test]
fn growth_tree_removals_reach_dp_with_exact_expansion_and_actual_debit() {
    let f = Fixture::new();
    let mut s = slab(vec![tree(1, 50.)]);
    let cut = final_cut(&s);
    let batch = f.batch(&cut);
    let result = run(&f, &mut s, cut, batch).unwrap();
    assert_eq!(result.lineage().len(), 1);
    assert_eq!(
        result.lineage()[0].represented_stems(),
        Ratio::new(1000, 1).unwrap()
    );
    assert_eq!(result.lineage()[0].removed_tpa(), &WideFrac::integer(50));
    assert_eq!(
        result.bucking().by_draw()[0].optimal.fraction(),
        &WideFrac::integer(29_000)
    );
    assert_eq!(
        result.bucking().by_draw()[0].greedy.fraction(),
        &WideFrac::integer(23_000)
    );
    assert_eq!(result.bucking().stems()[0].optimal().arcs().len(), 3);
    assert_eq!(
        result.bucking().stems()[0].optimal().arcs()[2].destination(),
        None
    );
    assert_eq!(result.harvest().summary.removed_tpa, 50.);
    assert_eq!(s.stand(&context().list).unwrap().trees_per_acre(), &[0.]);
    assert_eq!(result.evidence(), &EvidenceClass::Assumed);
    assert_eq!(
        canonical::encode(&canonical::decode(result.inputs_p8()).unwrap()).unwrap(),
        result.inputs_p8()
    );
    assert!(result.work_used() < DEFAULT_WORK_LIMIT);
}

#[test]
fn partial_cut_expansion_uses_exact_packed_endpoints_not_requested_share() {
    let f = Fixture::new();
    let mut s = slab(vec![tree(1, 0.1)]);
    let cut = prepare(
        &s,
        HarvestPrescription::Proportional {
            removal_permille: 250,
        },
    );
    let batch = f.batch(&cut);
    let result = run(&f, &mut s, cut, batch).unwrap();
    // Exact f32 endpoints: (13421773 - 10066330)/2^27 * 20 acres.
    assert_eq!(
        result.lineage()[0].represented_stems(),
        Ratio::new(16_777_215, 33_554_432).unwrap()
    );
    assert_ne!(
        result.lineage()[0].represented_stems(),
        Ratio::new(1, 2).unwrap()
    );
    assert_eq!(
        s.stand(&context().list).unwrap().trees_per_acre(),
        &[0.075f32]
    );
}

#[test]
fn stale_prepared_cut_cannot_create_another_buck_or_change_the_new_stand() {
    let f = Fixture::new();
    let mut s = slab(vec![tree(1, 50.)]);
    let pending = final_cut(&s);
    let batch = f.batch(&pending);
    prepare(
        &s,
        HarvestPrescription::Proportional {
            removal_permille: 200,
        },
    )
    .commit(&mut s, &context())
    .unwrap();
    refusal_unchanged(&f, &mut s, pending, batch, 214);
}

#[test]
fn cross_world_date_opening_and_tree_geometry_bindings_are_checked() {
    let f = Fixture::new();
    for case in 0..4 {
        let mut s = slab(vec![tree(1, 50.)]);
        let cut = final_cut(&s);
        let mut batch = f.batch(&cut);
        let expected = match case {
            0 => {
                batch.context.world = WorldKind::Real {
                    tenant: TenantId::new("harvest-bucking-fixture").unwrap(),
                };
                308
            }
            1 => {
                batch.context.list.particle = 2;
                214
            }
            2 => {
                batch.opening.0[0] ^= 1;
                214
            }
            _ => {
                batch.profiles[0].opening.ht_ft += 1.;
                214
            }
        };
        refusal_unchanged(&f, &mut s, cut, batch, expected);
    }
}

#[test]
fn profile_roster_must_be_unique_complete_and_only_removed_records() {
    let f = Fixture::new();
    for case in 0..3 {
        let mut s = slab(vec![tree(1, 50.), tree(2, 20.)]);
        let cut = final_cut(&s);
        let mut batch = f.batch(&cut);
        let expected = match case {
            0 => {
                batch.profiles.pop();
                218
            }
            1 => {
                batch.profiles[1] = batch.profiles[0].clone();
                160
            }
            _ => {
                batch.profiles[1].opening.rec_id = 4;
                218
            }
        };
        refusal_unchanged(&f, &mut s, cut, batch, expected);
    }
}

#[test]
fn unsupported_damage_and_defects_refuse_the_entire_harvest() {
    let f = Fixture::new();
    for (damage, defect) in [(1, 0), (0, 1)] {
        let mut row = tree(2, 20.);
        row.damage = damage;
        row.defect = defect;
        let mut s = slab(vec![tree(1, 50.), row]);
        let cut = final_cut(&s);
        let batch = f.batch(&cut);
        refusal_unchanged(&f, &mut s, cut, batch, 210);
    }
}

#[test]
fn profile_geometry_and_candidate_endpoints_must_match() {
    let f = Fixture::new();
    for case in 0..5 {
        let mut s = slab(vec![tree(1, 50.)]);
        let cut = final_cut(&s);
        let mut batch = f.batch(&cut);
        let p = &mut batch.profiles[0];
        match case {
            0 => p.logs[0].facts.sed_mm += 1,
            1 => p.logs[0].facts.species = fforest_core::ids::SpeciesId::new("unmapped").unwrap(),
            2 => {
                p.stations.pop();
            }
            3 => p.stations[2].diameter_inside_bark_mm = 310,
            _ => p.logs[0].facts.defect_fraction = Some(Ratio::new(1, 10).unwrap()),
        }
        refusal_unchanged(&f, &mut s, cut, batch, 210);
    }
}

#[test]
fn missing_top_waste_and_incompatible_money_fail_before_any_removal() {
    let f = Fixture::new();
    for case in 0..2 {
        let mut s = slab(vec![tree(1, 50.)]);
        let cut = final_cut(&s);
        let mut batch = f.batch(&cut);
        if case == 0 {
            batch.profiles[0].waste.clear();
        } else {
            batch.profiles[0].prices[0].gross.unit.code = "EUR".into();
        }
        let digest = s.digest();
        assert!(run(&f, &mut s, cut, batch).is_err());
        assert_eq!(s.digest(), digest);
    }
}

#[test]
fn exact_area_admission_and_registered_imperial_factors_are_required() {
    let f = Fixture::new();
    for case in 0..2 {
        let mut s = slab(vec![tree(1, 50.)]);
        let cut = final_cut(&s);
        let mut batch = f.batch(&cut);
        let measure = batch.stand_acres.measurand().clone();
        let expected = if case == 0 {
            batch.stand_acres = MeasuredQty::from_f64(
                20.,
                MeasUnit(9),
                measure,
                &f.units,
                &mut WorkBudget::default(),
            )
            .unwrap();
            121
        } else {
            batch.stand_acres =
                MeasuredQty::from_fraction(WideFrac::integer(20), MeasUnit(10), measure, &f.units)
                    .unwrap();
            107
        };
        refusal_unchanged(&f, &mut s, cut, batch, expected);
    }
    let mut f = Fixture::new();
    let source = include_str!("../../../registries/units.toml");
    f.units = UnitRegistry::parse(
        source
            .replace(
                "[[constant]]\nid = \"ft-to-m\"\nfrom = 6\nto = 5\nfactor = \"381/1250\"\n",
                "",
            )
            .as_bytes(),
    )
    .unwrap();
    let mut s = slab(vec![tree(1, 50.)]);
    let cut = final_cut(&s);
    let batch = f.batch(&cut);
    refusal_unchanged(&f, &mut s, cut, batch, 109);
}

#[test]
fn budgets_and_ratio_overflow_never_partially_debit_a_stand() {
    let f = Fixture::new();
    let mut s = slab(vec![tree(1, 50.)]);
    let cut = final_cut(&s);
    let batch = f.batch(&cut);
    let opening = s.digest();
    assert_eq!(
        buck_harvest(
            &mut s,
            cut,
            &context(),
            batch,
            &f.products,
            &f.economics(),
            0
        )
        .unwrap_err()
        .code()
        .0,
        242
    );
    assert_eq!(s.digest(), opening);
    let cut = final_cut(&s);
    let mut batch = f.batch(&cut);
    batch.profiles[0].stations.resize(
        2049,
        HarvestProfileStation {
            height_mm: 0,
            diameter_inside_bark_mm: 0,
        },
    );
    refusal_unchanged(&f, &mut s, cut, batch, 242);
    let mut s = slab(vec![tree(1, f32::MAX)]);
    let cut = final_cut(&s);
    let batch = f.batch(&cut);
    refusal_unchanged(&f, &mut s, cut, batch, 218);
}

#[test]
fn input_order_is_canonical_and_source_changes_are_bound() {
    let f = Fixture::new();
    let execute = |reverse: bool, source: Digest32| {
        let mut s = slab(vec![tree(1, 50.), tree(2, 20.)]);
        let cut = final_cut(&s);
        let mut batch = f.batch(&cut);
        batch.evidence.source.digest = source;
        if reverse {
            batch.profiles.reverse();
            for p in &mut batch.profiles {
                p.logs.reverse();
                p.prices.reverse();
            }
        }
        run(&f, &mut s, cut, batch).unwrap()
    };
    let a = execute(false, id(6));
    let b = execute(true, id(6));
    assert_eq!(a.inputs_p8(), b.inputs_p8());
    assert_eq!(a.digest(), b.digest());
    assert_ne!(a.inputs(), execute(false, id(7)).inputs());
}

#[test]
fn pure_hold_creates_no_saleable_stems() {
    let f = Fixture::new();
    let mut s = slab(vec![tree(1, 50.)]);
    let cut = prepare(
        &s,
        HarvestPrescription::Proportional {
            removal_permille: 0,
        },
    );
    let batch = f.batch(&cut);
    refusal_unchanged(&f, &mut s, cut, batch, 110);
}

#[test]
fn thinning_growth_mortality_and_final_buck_never_reintroduce_removed_stems() {
    use fforest_core::{ids::MemberId, time::ForestTime};
    use fforest_growth::{
        harvest::{HarvestLimits, HarvestRequest, WasteDisposition, prepare_harvest},
        projection::{BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw},
    };
    let f = Fixture::new();
    let mut s = slab(vec![tree(1, 100.)]);
    let thin = prepare(
        &s,
        HarvestPrescription::Proportional {
            removal_permille: 400,
        },
    );
    let batch = f.batch(&thin);
    let first = run(&f, &mut s, thin, batch).unwrap();
    assert_eq!(
        first.lineage()[0].represented_stems(),
        Ratio::new(800, 1).unwrap()
    );
    let terms = BoundFiveYearTerms::bind(
        &s,
        context(),
        MemberId::new("supplied-survival").unwrap(),
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
        vec![FiveYearTerms {
            rec_id: 1,
            dds_in2: 0.,
            bark_ratio: 1.,
            height_increment_ft: 0.,
            mortality_probability: 0.762_695_312_5,
        }],
    )
    .unwrap();
    let next = terms
        .advance(
            &mut s,
            &context(),
            1,
            ForestTime::from_micros(31_536_000_000_000),
        )
        .unwrap()
        .closing_context;
    assert_eq!(s.stand(&next.list).unwrap().trees_per_acre(), &[45.]);
    let cut = prepare_harvest(
        &s,
        HarvestRequest {
            context: next.clone(),
            prescription: HarvestPrescription::FinalHarvest {
                retention_permille: 0,
            },
            waste: WasteDisposition::LeaveOnSite,
            source: id(32),
            limits: HarvestLimits::default(),
        },
    )
    .unwrap();
    let mut batch = f.batch(&cut);
    batch.context = next.clone();
    let last = buck_harvest(
        &mut s,
        cut,
        &next,
        batch,
        &f.products,
        &f.economics(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(
        last.lineage()[0].represented_stems(),
        Ratio::new(900, 1).unwrap()
    );
    assert_eq!(
        last.bucking().by_draw()[0].optimal.fraction(),
        &WideFrac::integer(26_100)
    );
    assert_eq!(s.stand(&next.list).unwrap().trees_per_acre(), &[0.]);
    // 40 thinned + 45 final-harvest survivors + 15 deaths = 100 opening trees/ac.
    assert_eq!(
        first.harvest().summary.removed_tpa + last.harvest().summary.removed_tpa + 15.,
        100.
    );
}

#[test]
fn even_all_measured_input_declarations_produce_at_most_derived_evidence() {
    use fforest_market::market::products::{ProductRegistration, ProductRegistry};
    let mut f = Fixture::new();
    let mut measured = proof(1);
    measured.class = EvidenceClass::Measured;
    f.products = ProductRegistry::new(
        vec![ProductRegistration {
            name: "saw".into(),
            quantity_unit: MeasUnit(4),
            spec: f.products.named("saw").unwrap().spec().clone(),
            evidence: measured,
        }],
        &f.units,
    )
    .unwrap();
    let mut s = slab(vec![tree(1, 50.)]);
    let cut = final_cut(&s);
    let mut batch = f.batch(&cut);
    batch.evidence.class = EvidenceClass::Measured;
    for p in &mut batch.profiles {
        p.evidence.class = EvidenceClass::Measured;
        for log in &mut p.logs {
            log.facts.evidence.class = EvidenceClass::Measured;
        }
        for price in &mut p.prices {
            price.evidence.class = EvidenceClass::Measured;
        }
        for waste in &mut p.waste {
            waste.evidence.class = EvidenceClass::Measured;
        }
    }
    assert_eq!(
        run(&f, &mut s, cut, batch).unwrap().evidence(),
        &EvidenceClass::Derived
    );
}

#[test]
fn committed_cut_and_atomic_cut_share_exact_bucking_identity() {
    let f = Fixture::new();
    let mut atomic_slab = slab(vec![tree(1, 50.), tree(2, 20.)]);
    let cut = final_cut(&atomic_slab);
    let batch = f.batch(&cut);
    let atomic = run(&f, &mut atomic_slab, cut, batch).unwrap();

    let mut separate_slab = slab(vec![tree(1, 50.), tree(2, 20.)]);
    let cut = final_cut(&separate_slab);
    let batch = f.batch(&cut);
    let committed = cut.commit_receipt(&mut separate_slab, &context()).unwrap();
    let after_cut = separate_slab.digest();
    let separate = buck_committed_harvest(
        &committed,
        &context(),
        batch,
        &f.products,
        &f.economics(),
        DEFAULT_WORK_LIMIT,
    ).unwrap();

    assert_eq!(separate.inputs_p8(), atomic.inputs_p8());
    assert_eq!(separate.digest(), atomic.digest());
    assert_eq!(separate.harvest(), committed.report());
    assert_eq!(separate.work_used(), atomic.work_used());
    assert_eq!(separate_slab.digest(), after_cut);
    assert_eq!(separate_slab.digest(), atomic_slab.digest());
}

#[test]
fn committed_cut_survives_profile_failure_and_remains_retryable() {
    let f = Fixture::new();
    let mut s = slab(vec![tree(1, 50.)]);
    let cut = final_cut(&s);
    let good = f.batch(&cut);
    let mut bad = f.batch(&cut);
    bad.profiles[0].opening.ht_ft += 1.;
    let committed = cut.commit_receipt(&mut s, &context()).unwrap();
    let after_cut = s.digest();
    assert_eq!(
        buck_committed_harvest(
            &committed, &context(), bad, &f.products, &f.economics(), DEFAULT_WORK_LIMIT,
        ).unwrap_err().code().0,
        214
    );
    let output = buck_committed_harvest(
        &committed, &context(), good, &f.products, &f.economics(), DEFAULT_WORK_LIMIT,
    ).unwrap();
    assert_eq!(output.harvest().summary.removed_tpa, 50.);
    assert_eq!(s.digest(), after_cut);
}

#[test]
fn committed_cut_keeps_original_removal_after_later_stand_changes() {
    let f = Fixture::new();
    let mut s = slab(vec![tree(1, 100.)]);
    let cut = prepare(
        &s,
        HarvestPrescription::Proportional { removal_permille: 400 },
    );
    let batch = f.batch(&cut);
    let committed = cut.commit_receipt(&mut s, &context()).unwrap();
    assert_eq!(s.stand(&context().list).unwrap().trees_per_acre(), &[60.]);
    final_cut(&s).commit(&mut s, &context()).unwrap();
    let later = s.digest();
    let output = buck_committed_harvest(
        &committed, &context(), batch, &f.products, &f.economics(), DEFAULT_WORK_LIMIT,
    ).unwrap();
    assert_eq!(output.lineage()[0].represented_stems(), Ratio::new(800, 1).unwrap());
    assert_eq!(output.harvest().summary.removed_tpa, 40.);
    assert_eq!(s.stand(&context().list).unwrap().trees_per_acre(), &[0.]);
    assert_eq!(s.digest(), later);
}

#[test]
fn stale_or_wrong_context_cut_cannot_mint_a_committed_receipt() {
    use fforest_growth::harvest::HarvestError;
    let mut s = slab(vec![tree(1, 50.)]);
    let stale = final_cut(&s);
    prepare(
        &s,
        HarvestPrescription::Proportional { removal_permille: 200 },
    ).commit(&mut s, &context()).unwrap();
    let after_cut = s.digest();
    assert_eq!(
        stale.commit_receipt(&mut s, &context()).unwrap_err(),
        HarvestError::OpeningChanged,
    );
    assert_eq!(s.digest(), after_cut);

    let cut = final_cut(&s);
    let mut wrong = context();
    wrong.list.particle += 1;
    assert_eq!(
        cut.commit_receipt(&mut s, &wrong).unwrap_err(),
        HarvestError::ContextMismatch,
    );
    assert_eq!(s.digest(), after_cut);
}
