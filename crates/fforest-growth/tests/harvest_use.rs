use fforest_core::ids::{
    Digest32, LandbaseId, MethodEditionId, RegionId, StandId, TenantId, WorldKind,
};
use fforest_core::money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget};
use fforest_core::time::{DayOfYear, ForestTime, GrowthCalendar};
use fforest_core::units::{
    BasisSet, MeasUnit, MeasurandId, MeasuredQty, QuantityKind, Ratio, UnitRegistry,
};
use fforest_growth::harvest::*;
use fforest_growth::projection::StepContext;
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};

fn context() -> StepContext {
    StepContext {
        world: WorldKind::Shadow {
            tenant: TenantId::new("harvest-use-fixture").unwrap(),
        },
        landbase: LandbaseId(Digest32([4; 32])),
        calendar: GrowthCalendar::new(
            DayOfYear::new(1, 1).unwrap(),
            RegionId::new("south").unwrap(),
        )
        .unwrap(),
        from: ForestTime::EPOCH,
        list: TreeListKey {
            realization: 3,
            particle: 1,
            stand: StandId::new("north").unwrap(),
        },
    }
}

fn tree(rec_id: u32, dbh_in: f32, tpa: f32) -> TreeRecord {
    TreeRecord {
        rec_id,
        species: 131,
        origin: PackedOrigin::new(TreeOrigin::Planted, 2001).unwrap(),
        dbh_in,
        ht_ft: 60.,
        tpa,
        cr_pct: 55,
        defect: 8,
        damage: 19,
    }
}

fn slab(rows: Vec<TreeRecord>) -> WorldTreeSlab {
    WorldTreeSlab::new(vec![(context().list, rows)]).unwrap()
}

fn request(prescription: HarvestPrescription) -> HarvestRequest {
    HarvestRequest {
        context: context(),
        prescription,
        waste: WasteDisposition::LeaveOnSite,
        source: Digest32([9; 32]),
        limits: HarvestLimits::default(),
    }
}

fn below(target: f64) -> HarvestRequest {
    request(HarvestPrescription::FromBelow {
        target: ResidualTarget::TreesPerAcre(target),
    })
}

fn clear() -> HarvestRequest {
    request(HarvestPrescription::FinalHarvest {
        retention_permille: 0,
    })
}

fn fraction(n: i64, d: u64) -> WideFrac {
    WideFrac::from_ratio(Ratio::from_parts(n, d).unwrap())
}

fn measure(method: &str) -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Area,
        MethodEditionId::new(method).unwrap(),
        BasisSet::new(),
    )
    .unwrap()
}

fn acres(registry: &UnitRegistry, n: i64, d: u64) -> MeasuredQty {
    MeasuredQty::from_fraction(
        fraction(n, d),
        MeasUnit(9),
        measure("supplied-area-v1"),
        registry,
    )
    .unwrap()
}

#[test]
fn partial_cohorts_scale_by_exact_area_and_match_the_committed_cut() {
    let registry = UnitRegistry::embedded().unwrap();
    let area = acres(&registry, 5, 2);
    let mut s = slab(vec![
        tree(40, 16., 20.),
        tree(20, 10., 30.),
        tree(10, 10., 40.),
        tree(30, 5., 10.),
    ]);
    let before = s.digest();
    let cut = prepare_harvest(&s, below(40.)).unwrap();
    let proof = cut.exact_use(&area, &registry, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(s.digest(), before);
    assert_eq!(proof.context(), &context());
    assert_eq!(proof.source(), Digest32([9; 32]));
    assert_eq!(proof.opening(), cut.preview().opening);
    assert_eq!(proof.closing(), cut.preview().closing);
    assert_eq!(proof.stand_acres(), &area);
    assert_eq!(proof.removed_rows(), 3);
    assert_eq!(proof.removed_tpa(), &WideFrac::integer(60));
    assert_eq!(proof.represented_stems(), &WideFrac::integer(150));
    assert_eq!(proof.treated_stand_acres(), &fraction(5, 2));
    let committed = cut.commit_receipt(&mut s, &context()).unwrap();
    assert_eq!(
        proof,
        committed
            .exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
            .unwrap()
    );
    assert_eq!(
        s.stand(&context().list).unwrap().trees_per_acre(),
        &[0., 20., 0., 20.]
    );
}

#[test]
fn exact_density_difference_keeps_more_than_a_single_f32_mantissa() {
    let registry = UnitRegistry::embedded().unwrap();
    let s = slab(vec![tree(1, 12., 1.)]);
    let cut = prepare_harvest(&s, below(2_f64.powi(-25))).unwrap();
    let proof = cut
        .exact_use(&acres(&registry, 7, 3), &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(cut.preview().removals[0].residual_tpa, 2_f32.powi(-25));
    assert_eq!(proof.removed_tpa(), &fraction(33_554_431, 33_554_432));
    assert_eq!(
        proof.represented_stems(),
        &fraction(234_881_017, 100_663_296)
    );
}

#[test]
fn an_extreme_opening_does_not_hide_its_one_tree_residual() {
    let registry = UnitRegistry::embedded().unwrap();
    let s = slab(vec![tree(1, 12., f32::MAX)]);
    let cut = prepare_harvest(&s, below(1.)).unwrap();
    // The legacy display summary cannot distinguish this residual in binary64.
    assert_eq!(cut.preview().summary.removed_tpa, f64::from(f32::MAX));
    let proof = cut
        .exact_use(&acres(&registry, 1, 1), &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    let exact_max = u128::from((1_u32 << 24) - 1) << 104;
    let expected = WideFrac::new(
        WideInt::from_u128(exact_max - 1),
        WideInt::from_u128(1),
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(proof.represented_stems(), &expected);
    assert_eq!(proof.removed_tpa(), &expected);
}

#[test]
fn the_smallest_subnormal_removal_does_not_underflow() {
    let registry = UnitRegistry::embedded().unwrap();
    let s = slab(vec![tree(1, 12., f32::from_bits(1))]);
    let cut = prepare_harvest(&s, clear()).unwrap();
    let proof = cut
        .exact_use(&acres(&registry, 3, 2), &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    let mut work = WorkBudget::default();
    let den = WideInt::from_u128(1).shl(150, &mut work).unwrap();
    let expected = WideFrac::new(WideInt::from_u128(3), den, &mut work).unwrap();
    assert_eq!(proof.represented_stems(), &expected);
    assert_eq!(proof.treated_stand_acres(), &fraction(3, 2));
    assert_eq!(proof.removed_rows(), 1);
}

#[test]
fn no_op_and_packed_away_requests_consume_no_physical_resources() {
    let registry = UnitRegistry::embedded().unwrap();
    for (rows, input) in [
        (vec![], clear()),
        (
            vec![tree(1, 12., 100.)],
            request(HarvestPrescription::FinalHarvest {
                retention_permille: 1000,
            }),
        ),
        (
            vec![tree(1, 12., f32::from_bits(1))],
            request(HarvestPrescription::Proportional {
                removal_permille: 1,
            }),
        ),
    ] {
        let s = slab(rows);
        let cut = prepare_harvest(&s, input).unwrap();
        let proof = cut
            .exact_use(&acres(&registry, 10, 1), &registry, DEFAULT_WORK_LIMIT)
            .unwrap();
        assert_eq!(proof.opening(), proof.closing());
        assert_eq!(proof.removed_rows(), 0);
        assert!(proof.removed_tpa().is_zero());
        assert!(proof.represented_stems().is_zero());
        assert!(proof.treated_stand_acres().is_zero());
    }
}

#[test]
fn area_requires_positive_exact_acres_even_when_the_cut_is_empty() {
    let registry = UnitRegistry::embedded().unwrap();
    let mut s = slab(vec![tree(1, 12., 100.)]);
    let before = s.digest();
    let cut = prepare_harvest(&s, clear()).unwrap();
    for (area, code) in [
        (acres(&registry, 0, 1), 110),
        (acres(&registry, -1, 1), 110),
        (
            MeasuredQty::from_fraction(
                fraction(1, 1),
                MeasUnit(8),
                measure("supplied-area-v1"),
                &registry,
            )
            .unwrap(),
            107,
        ),
        (
            MeasuredQty::from_fraction(
                fraction(1, 1),
                MeasUnit(10),
                measure("supplied-area-v1"),
                &registry,
            )
            .unwrap(),
            107,
        ),
        (
            MeasuredQty::from_f64(
                20.,
                MeasUnit(9),
                measure("supplied-area-v1"),
                &registry,
                &mut WorkBudget::default(),
            )
            .unwrap(),
            121,
        ),
    ] {
        assert_eq!(
            cut.exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            code
        );
        assert_eq!(s.digest(), before);
    }
    // Rejected preview calls neither mutate nor consume the physical preparation.
    cut.commit_receipt(&mut s, &context()).unwrap();
    let empty = prepare_harvest(&s, clear()).unwrap();
    assert_eq!(
        empty
            .exact_use(&acres(&registry, 0, 1), &registry, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn changing_the_acre_definition_cannot_rescale_physical_tree_counts() {
    let registry = UnitRegistry::embedded().unwrap();
    let changed = UnitRegistry::parse(
        include_str!("../../../registries/units.toml")
            .replace("316160658/78125", "316160659/78125")
            .as_bytes(),
    )
    .unwrap();
    let s = slab(vec![tree(1, 12., 100.)]);
    let cut = prepare_harvest(&s, clear()).unwrap();
    for (area, current) in [
        (acres(&registry, 10, 1), &changed),
        (acres(&changed, 10, 1), &registry),
        (acres(&changed, 10, 1), &changed),
    ] {
        assert_eq!(
            cut.exact_use(&area, current, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            109
        );
    }
    assert_eq!(
        cut.exact_use(&acres(&registry, 10, 1), &registry, DEFAULT_WORK_LIMIT)
            .unwrap()
            .represented_stems(),
        &WideFrac::integer(1000)
    );
}

#[test]
fn budget_exhaustion_is_atomic_and_success_exposes_the_shared_remainder() {
    let registry = UnitRegistry::embedded().unwrap();
    let area = acres(&registry, 7, 3);
    let s = slab(vec![tree(1, 12., 1.)]);
    let before = s.digest();
    let cut = prepare_harvest(&s, below(2_f64.powi(-25))).unwrap();
    let generous = cut.exact_use(&area, &registry, DEFAULT_WORK_LIMIT).unwrap();
    assert!(generous.work_used() > generous.removed_rows() as u64);
    assert_eq!(
        generous.work_used() + generous.remaining_work(),
        DEFAULT_WORK_LIMIT
    );
    for budget in [0, generous.work_used() - 1, DEFAULT_WORK_LIMIT + 1] {
        assert_eq!(
            cut.exact_use(&area, &registry, budget)
                .unwrap_err()
                .code()
                .0,
            242
        );
    }
    let exact = cut
        .exact_use(&area, &registry, generous.work_used())
        .unwrap();
    assert_eq!(exact.remaining_work(), 0);
    assert_eq!(exact.work_used(), generous.work_used());
    assert_eq!(exact.p8_bytes(), generous.p8_bytes());
    assert_eq!(exact.digest(), generous.digest());
    assert_eq!(s.digest(), before);
}

#[test]
fn complete_context_and_source_are_bound_even_when_quantities_match() {
    let registry = UnitRegistry::embedded().unwrap();
    let area = acres(&registry, 10, 1);
    let mut variants = vec![clear(); 9];
    variants[0].context.world = WorldKind::Real {
        tenant: TenantId::new("harvest-use-fixture").unwrap(),
    };
    variants[1].context.landbase = LandbaseId(Digest32([5; 32]));
    variants[2].context.calendar = GrowthCalendar::new(
        DayOfYear::new(2, 1).unwrap(),
        RegionId::new("south").unwrap(),
    )
    .unwrap();
    variants[3].context.from = ForestTime::from_micros(1);
    variants[4].context.list.stand = StandId::new("south").unwrap();
    variants[5].context.list.realization += 1;
    variants[6].context.list.particle += 1;
    variants[7].source = Digest32([8; 32]);
    variants[8].waste = WasteDisposition::BiomassChip;
    let base = prepare_harvest(&slab(vec![tree(1, 12., 100.)]), clear())
        .unwrap()
        .exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    for input in variants {
        let s = WorldTreeSlab::new(vec![(input.context.list.clone(), vec![tree(1, 12., 100.)])])
            .unwrap();
        let proof = prepare_harvest(&s, input)
            .unwrap()
            .exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
            .unwrap();
        assert_eq!(proof.represented_stems(), base.represented_stems());
        assert_ne!(proof.digest(), base.digest());
    }
}

#[test]
fn area_method_opening_and_closing_are_part_of_the_proof_identity() {
    let registry = UnitRegistry::embedded().unwrap();
    let area = acres(&registry, 10, 1);
    let s = slab(vec![tree(1, 12., 100.)]);
    let cut = prepare_harvest(&s, below(50.)).unwrap();
    let base = cut.exact_use(&area, &registry, DEFAULT_WORK_LIMIT).unwrap();
    let method = MeasuredQty::from_fraction(
        fraction(10, 1),
        MeasUnit(9),
        measure("supplied-area-v2"),
        &registry,
    )
    .unwrap();
    let alternate = cut
        .exact_use(&method, &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(alternate.represented_stems(), base.represented_stems());
    assert_ne!(alternate.digest(), base.digest());
    let larger = cut
        .exact_use(&acres(&registry, 20, 1), &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_ne!(larger.digest(), base.digest());
    assert_eq!(larger.represented_stems(), &WideFrac::integer(1000));
    // Same removal quantity, but distinct physical opening and closing stocks.
    let other = prepare_harvest(&slab(vec![tree(1, 12., 80.)]), below(30.))
        .unwrap()
        .exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(other.represented_stems(), base.represented_stems());
    assert_ne!(other.opening(), base.opening());
    assert_ne!(other.closing(), base.closing());
    assert_ne!(other.digest(), base.digest());
}

#[test]
fn canonical_record_order_is_independent_of_input_order() {
    let registry = UnitRegistry::embedded().unwrap();
    let area = acres(&registry, 7, 3);
    let rows = vec![
        tree(3, 12., 0.1),
        tree(1, 8., 30.),
        tree(2, 10., f32::from_bits(1)),
    ];
    let mut reversed = rows.clone();
    reversed.reverse();
    let a = prepare_harvest(&slab(rows), clear())
        .unwrap()
        .exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    let b = prepare_harvest(&slab(reversed), clear())
        .unwrap()
        .exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(a, b);
}

#[test]
fn preview_is_not_execution_and_a_stale_preparation_cannot_commit() {
    let registry = UnitRegistry::embedded().unwrap();
    let area = acres(&registry, 10, 1);
    let mut s = slab(vec![tree(1, 12., 100.)]);
    let stale = prepare_harvest(&s, below(50.)).unwrap();
    let proof = stale
        .exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    let intermediate = prepare_harvest(&s, below(80.))
        .unwrap()
        .commit_receipt(&mut s, &context())
        .unwrap();
    assert_ne!(proof.opening(), intermediate.report().closing);
    let before = s.digest();
    assert_eq!(
        stale.commit_receipt(&mut s, &context()).unwrap_err(),
        HarvestError::OpeningChanged
    );
    assert_eq!(s.digest(), before);
}

#[test]
fn sequential_cuts_use_only_remaining_stock_and_charge_each_treated_operation() {
    let registry = UnitRegistry::embedded().unwrap();
    let area = acres(&registry, 10, 1);
    let mut s = slab(vec![tree(1, 12., 100.)]);
    let thin = prepare_harvest(&s, below(70.))
        .unwrap()
        .commit_receipt(&mut s, &context())
        .unwrap();
    let thin_use = thin
        .exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    let final_cut = prepare_harvest(&s, clear())
        .unwrap()
        .commit_receipt(&mut s, &context())
        .unwrap();
    let final_use = final_cut
        .exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    let empty = prepare_harvest(&s, clear())
        .unwrap()
        .exact_use(&area, &registry, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(thin_use.represented_stems(), &WideFrac::integer(300));
    assert_eq!(final_use.represented_stems(), &WideFrac::integer(700));
    assert_eq!(thin_use.closing(), final_use.opening());
    assert_eq!(thin_use.treated_stand_acres(), &WideFrac::integer(10));
    assert_eq!(final_use.treated_stand_acres(), &WideFrac::integer(10));
    assert!(empty.represented_stems().is_zero());
    assert!(empty.treated_stand_acres().is_zero());
}
