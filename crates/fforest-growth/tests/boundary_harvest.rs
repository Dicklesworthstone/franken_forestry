use fforest_core::ids::{Digest32, LandbaseId, MemberId, RegionId, StandId, TenantId, WorldKind};
use fforest_core::time::{DayOfYear, ForestTime, GrowthCalendar};
use fforest_growth::harvest::*;
use fforest_growth::projection::{
    BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, ProjectionError, StepContext,
};
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};

fn context() -> StepContext {
    StepContext {
        world: WorldKind::Shadow {
            tenant: TenantId::new("cut-fixture").unwrap(),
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

fn from_below(target: ResidualTarget) -> HarvestRequest {
    request(HarvestPrescription::FromBelow { target })
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 2e-13 * expected.abs().max(1.),
        "{actual} != {expected}"
    );
}

fn conserved(z: HarvestSummary) {
    close(z.opening_tpa, z.removed_tpa + z.residual_tpa);
    close(
        z.opening_ba_ft2_ac,
        z.removed_ba_ft2_ac + z.residual_ba_ft2_ac,
    );
}

#[test]
fn from_below_selects_diameter_then_id_and_debits_a_partial_cohort() {
    let ctx = context();
    let rows = vec![
        tree(40, 16., 20.),
        tree(20, 10., 30.),
        tree(10, 10., 40.),
        tree(30, 5., 10.),
    ];
    let mut s = slab(rows);
    let before = s.digest();
    let pending = prepare_harvest(&s, from_below(ResidualTarget::TreesPerAcre(40.))).unwrap();
    let preview = pending.preview();
    assert_eq!(s.digest(), before);
    assert_eq!(preview.summary.opening_tpa, 100.);
    assert_eq!(preview.summary.removed_tpa, 60.);
    assert_eq!(preview.summary.residual_tpa, 40.);
    // Remove the 5-inch cohort, then lower-ID 10-inch cohort, then 10 of ID 20.
    assert_eq!(
        preview
            .removals
            .iter()
            .map(|r| (r.opening.rec_id, r.removed_tpa))
            .collect::<Vec<_>>(),
        vec![(10, 40.), (20, 10.), (30, 10.)]
    );
    let expected_closing = preview.closing;
    let report = pending.commit(&mut s, &ctx).unwrap();
    assert_eq!(report.closing, expected_closing);
    assert_ne!(report.opening, report.closing);
    assert_eq!(report.source, Digest32([9; 32]));
    assert_eq!(report.waste, WasteDisposition::LeaveOnSite);
    let remaining: Vec<_> = s.stand(&ctx.list).unwrap().records().collect();
    assert_eq!(
        remaining,
        vec![
            tree(10, 10., 0.),
            tree(20, 10., 20.),
            tree(30, 5., 0.),
            tree(40, 16., 20.)
        ]
    );
    assert_eq!(report.removals[1].opening, tree(20, 10., 30.));
    assert_eq!(report.removals[1].residual_tpa, 20.);
    conserved(report.summary);
}

#[test]
fn basal_area_target_removes_smaller_and_zero_diameter_cohorts() {
    let ctx = context();
    let mut s = slab(vec![tree(3, 24., 10.), tree(2, 12., 40.), tree(1, 0., 15.)]);
    let target = 15. * std::f64::consts::PI;
    let report = prepare_harvest(&s, from_below(ResidualTarget::BasalAreaFt2Ac(target)))
        .unwrap()
        .commit(&mut s, &ctx)
        .unwrap();
    // Keep all 10 24-inch stems (10π) and 20 of the 12-inch stems (5π).
    let tpa = s.stand(&ctx.list).unwrap().trees_per_acre().to_vec();
    assert_eq!(tpa[0], 0.);
    assert!((f64::from(tpa[1]) - 20.).abs() < 3e-6);
    assert_eq!(tpa[2], 10.);
    assert!((report.summary.residual_ba_ft2_ac - target).abs() < 3e-6);
    assert!((report.summary.removed_tpa - 35.).abs() < 3e-6);
    conserved(report.summary);

    let mut s = slab(vec![tree(1, 0., 15.), tree(2, 12., 40.)]);
    prepare_harvest(&s, from_below(ResidualTarget::BasalAreaFt2Ac(0.)))
        .unwrap()
        .commit(&mut s, &ctx)
        .unwrap();
    assert_eq!(s.stand(&ctx.list).unwrap().trees_per_acre(), &[0., 0.]);

    // An already-zero basal-area stand needs no cut to meet zero BA.
    let mut s = slab(vec![tree(1, 0., 15.)]);
    let before = s.digest();
    let report = prepare_harvest(&s, from_below(ResidualTarget::BasalAreaFt2Ac(0.)))
        .unwrap()
        .commit(&mut s, &ctx)
        .unwrap();
    assert!(report.removals.is_empty());
    assert_eq!(s.digest(), before);
}

#[test]
fn packing_reports_actual_removals_without_a_second_f32_rounding() {
    let ctx = context();
    let mut s = slab(vec![tree(1, 12., 1.)]);
    // Both endpoints fit f32, but their difference requires 25 significant bits.
    let residual = 2f64.powi(-25);
    let report = prepare_harvest(&s, from_below(ResidualTarget::TreesPerAcre(residual)))
        .unwrap()
        .commit(&mut s, &ctx)
        .unwrap();
    let removed = report.removals[0].removed_tpa;
    assert_eq!(removed, 1. - residual);
    assert_ne!(f64::from(removed as f32), removed);
    assert_eq!(report.summary.tpa_rounding, 0.);
    assert_eq!(f64::from(report.removals[0].residual_tpa) + removed, 1.);

    let mut s = slab(vec![tree(1, 12., 1.)]);
    let report = prepare_harvest(&s, from_below(ResidualTarget::TreesPerAcre(1. / 3.)))
        .unwrap()
        .commit(&mut s, &ctx)
        .unwrap();
    let residual = f64::from(s.stand(&ctx.list).unwrap().trees_per_acre()[0]);
    assert!(residual < 1. / 3.);
    assert_eq!(report.summary.tpa_rounding, residual - 1. / 3.);
    assert_eq!(
        report.packing,
        vec![HarvestPackingAdjustment {
            rec_id: 1,
            tpa: residual - 1. / 3.
        }]
    );
    assert_eq!(report.summary.removed_tpa, 1. - residual);
    conserved(report.summary);
}

#[test]
fn tiny_residual_survives_an_extreme_opening_and_tiny_cut_is_not_invented() {
    let ctx = context();
    let mut s = slab(vec![tree(1, 12., f32::MAX)]);
    let report = prepare_harvest(&s, from_below(ResidualTarget::TreesPerAcre(1.)))
        .unwrap()
        .commit(&mut s, &ctx)
        .unwrap();
    // Computing the cut first as MAX - 1 would lose this residual entirely.
    assert_eq!(s.stand(&ctx.list).unwrap().trees_per_acre(), &[1.]);
    assert_eq!(report.removals[0].residual_tpa, 1.);
    assert_eq!(report.summary.tpa_rounding, 0.);

    let tpa = f32::from_bits(1);
    let mut s = slab(vec![tree(1, 12., tpa)]);
    let report = prepare_harvest(
        &s,
        request(HarvestPrescription::Proportional {
            removal_permille: 1,
        }),
    )
    .unwrap()
    .commit(&mut s, &ctx)
    .unwrap();
    // The requested 0.1% reduction is below f32 resolution. Report the packing
    // discrepancy rather than claiming a cut that never debited the records.
    assert_eq!(s.stand(&ctx.list).unwrap().trees_per_acre(), &[tpa]);
    assert!(report.removals.is_empty());
    assert!(report.summary.tpa_rounding > 0.);
    assert_eq!(report.packing.len(), 1);
}

#[test]
fn proportional_cut_and_final_retention_preserve_their_declarations() {
    let ctx = context();
    let original = vec![tree(1, 8., 80.), tree(2, 12., 20.)];
    for prescription in [
        HarvestPrescription::Proportional {
            removal_permille: 750,
        },
        HarvestPrescription::FinalHarvest {
            retention_permille: 250,
        },
    ] {
        let mut s = slab(original.clone());
        let mut input = request(prescription);
        input.waste = WasteDisposition::BiomassChip;
        let report = prepare_harvest(&s, input)
            .unwrap()
            .commit(&mut s, &ctx)
            .unwrap();
        assert_eq!(report.prescription, prescription);
        assert_eq!(report.waste, WasteDisposition::BiomassChip);
        assert_eq!(report.summary.removed_tpa, 75.);
        assert_eq!(report.summary.residual_tpa, 25.);
        assert_eq!(s.stand(&ctx.list).unwrap().trees_per_acre(), &[20., 5.]);
        conserved(report.summary);
    }
}

#[test]
fn full_harvest_keeps_zero_tpa_records_and_repeat_cut_emits_nothing() {
    let ctx = context();
    let mut s = slab(vec![tree(1, 8., 80.), tree(2, 12., 20.)]);
    let input = request(HarvestPrescription::FinalHarvest {
        retention_permille: 0,
    });
    let report = prepare_harvest(&s, input.clone())
        .unwrap()
        .commit(&mut s, &ctx)
        .unwrap();
    assert_eq!(report.summary.removed_tpa, 100.);
    assert_eq!(s.stand(&ctx.list).unwrap().record_ids(), &[1, 2]);
    assert_eq!(s.stand(&ctx.list).unwrap().trees_per_acre(), &[0., 0.]);
    let again = prepare_harvest(&s, input)
        .unwrap()
        .commit(&mut s, &ctx)
        .unwrap();
    assert!(again.removals.is_empty());
    assert_eq!(again.opening, again.closing);
}

#[test]
fn targets_at_or_above_opening_are_no_ops_including_empty_stands() {
    let ctx = context();
    for rows in [vec![], vec![tree(1, 12., 8.)]] {
        for prescription in [
            HarvestPrescription::FromBelow {
                target: ResidualTarget::TreesPerAcre(8.),
            },
            HarvestPrescription::FromBelow {
                target: ResidualTarget::TreesPerAcre(f64::MAX),
            },
            HarvestPrescription::FromBelow {
                target: ResidualTarget::BasalAreaFt2Ac(1000.),
            },
            HarvestPrescription::Proportional {
                removal_permille: 0,
            },
            HarvestPrescription::FinalHarvest {
                retention_permille: 1000,
            },
        ] {
            let mut s = slab(rows.clone());
            let before = s.digest();
            let report = prepare_harvest(&s, request(prescription))
                .unwrap()
                .commit(&mut s, &ctx)
                .unwrap();
            assert!(report.removals.is_empty());
            assert_eq!(report.opening, report.closing);
            assert_eq!(s.digest(), before);
            conserved(report.summary);
        }
    }
}

#[test]
fn malformed_inputs_and_resource_limits_leave_the_slab_unchanged() {
    let s = slab(vec![tree(1, 12., 8.)]);
    let before = s.digest();
    for value in [-1., f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for target in [
            ResidualTarget::TreesPerAcre(value),
            ResidualTarget::BasalAreaFt2Ac(value),
        ] {
            assert_eq!(
                prepare_harvest(&s, from_below(target)).unwrap_err(),
                HarvestError::InvalidTarget
            );
        }
    }
    for prescription in [
        HarvestPrescription::Proportional {
            removal_permille: 1001,
        },
        HarvestPrescription::FinalHarvest {
            retention_permille: 1001,
        },
    ] {
        assert_eq!(
            prepare_harvest(&s, request(prescription)).unwrap_err(),
            HarvestError::InvalidShare(1001)
        );
    }
    let mut input = from_below(ResidualTarget::TreesPerAcre(0.));
    input.limits.max_records = 0;
    assert_eq!(
        prepare_harvest(&s, input).unwrap_err(),
        HarvestError::ResourceLimit {
            records: 1,
            limit: 0
        }
    );
    let mut input = from_below(ResidualTarget::TreesPerAcre(0.));
    input.context.list.stand = StandId::new("absent").unwrap();
    assert_eq!(
        prepare_harvest(&s, input).unwrap_err(),
        HarvestError::UnknownStand
    );
    assert_eq!(s.digest(), before);
}

#[test]
fn stale_preparation_and_foreign_context_cannot_commit() {
    let ctx = context();
    let mut s = slab(vec![tree(1, 12., 100.)]);
    let pending = prepare_harvest(&s, from_below(ResidualTarget::TreesPerAcre(50.))).unwrap();
    prepare_harvest(&s, from_below(ResidualTarget::TreesPerAcre(80.)))
        .unwrap()
        .commit(&mut s, &ctx)
        .unwrap();
    let before = s.digest();
    assert_eq!(
        pending.commit(&mut s, &ctx),
        Err(HarvestError::OpeningChanged)
    );
    assert_eq!(s.digest(), before);
    let mut foreign_date = ctx.clone();
    foreign_date.from = ForestTime::from_micros(1);
    let mut foreign_landbase = ctx.clone();
    foreign_landbase.landbase = LandbaseId(Digest32([5; 32]));
    let mut foreign_draw = ctx.clone();
    foreign_draw.list.realization += 1;
    let mut foreign_calendar = ctx.clone();
    foreign_calendar.calendar = GrowthCalendar::new(
        DayOfYear::new(7, 1).unwrap(),
        RegionId::new("south").unwrap(),
    )
    .unwrap();
    for foreign in [
        foreign_date,
        foreign_landbase,
        foreign_draw,
        foreign_calendar,
    ] {
        let pending = prepare_harvest(&s, from_below(ResidualTarget::TreesPerAcre(50.))).unwrap();
        assert_eq!(
            pending.commit(&mut s, &foreign),
            Err(HarvestError::ContextMismatch)
        );
        assert_eq!(s.digest(), before);
    }
    let pending = prepare_harvest(&s, from_below(ResidualTarget::TreesPerAcre(50.))).unwrap();
    let mut foreign = ctx.clone();
    foreign.world = WorldKind::Shadow {
        tenant: TenantId::new("other").unwrap(),
    };
    assert_eq!(
        pending.commit(&mut s, &foreign),
        Err(HarvestError::ContextMismatch)
    );
    assert_eq!(s.digest(), before);
}

#[test]
fn list_work_and_commit_are_independent_of_other_stands() {
    let ctx = context();
    let other = TreeListKey {
        stand: StandId::new("other").unwrap(),
        ..ctx.list.clone()
    };
    let other_rows: Vec<_> = (1..=100).map(|id| tree(id, 30., 200.)).collect();
    let mut s = WorldTreeSlab::new(vec![
        (ctx.list.clone(), vec![tree(1, 12., 100.)]),
        (other.clone(), other_rows.clone()),
    ])
    .unwrap();
    let mut input = from_below(ResidualTarget::TreesPerAcre(50.));
    input.limits.max_records = 1;
    let pending = prepare_harvest(&s, input).unwrap();
    // Adding a cohort elsewhere does not invalidate this opening or force a
    // whole-world allocation/copy at commit.
    let added = tree(101, 20., 40.);
    s.add_records(vec![(other.clone(), vec![added])]).unwrap();
    let report = pending.commit(&mut s, &ctx).unwrap();
    assert_eq!(report.summary.removed_tpa, 50.);
    let mut expected = other_rows;
    expected.push(added);
    assert_eq!(
        s.stand(&other).unwrap().records().collect::<Vec<_>>(),
        expected
    );
}

#[test]
fn thin_then_grow_then_final_harvest_never_recovers_removed_trees() {
    let ctx = context();
    let mut s = slab(vec![tree(1, 10., 100.)]);
    let row = FiveYearTerms {
        rec_id: 1,
        dds_in2: 44.,
        bark_ratio: 1.,
        height_increment_ft: 10.,
        mortality_probability: 0.25,
    };
    let bind = |s: &WorldTreeSlab| {
        BoundFiveYearTerms::bind(
            s,
            ctx.clone(),
            MemberId::new("synthetic").unwrap(),
            Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
            vec![row],
        )
        .unwrap()
    };
    let stale = bind(&s);
    let thin = prepare_harvest(&s, from_below(ResidualTarget::TreesPerAcre(60.)))
        .unwrap()
        .commit(&mut s, &ctx)
        .unwrap();
    assert_eq!(thin.summary.removed_tpa, 40.);
    assert_eq!(
        stale.project(&s, &ctx, 5),
        Err(ProjectionError::OpeningChanged)
    );
    let member = bind(&s);
    let end = ctx.from.checked_add_days(1827).unwrap();
    let grown = member.advance(&mut s, &ctx, 5, end).unwrap();
    assert_eq!(grown.projection.summary.opening_tpa, 60.);
    assert_eq!(grown.projection.summary.mortality_tpa, 15.);
    assert_eq!(grown.storage.closing_tpa, 45.);
    assert_eq!(s.stand(&ctx.list).unwrap().diameters_in(), &[12.]);
    let mut input = request(HarvestPrescription::FinalHarvest {
        retention_permille: 0,
    });
    input.context = grown.closing_context.clone();
    let final_cut = prepare_harvest(&s, input)
        .unwrap()
        .commit(&mut s, &grown.closing_context)
        .unwrap();
    assert_eq!(final_cut.context.from, end);
    assert_eq!(final_cut.summary.removed_tpa, 45.);
    assert_eq!(final_cut.removals[0].opening.dbh_in, 12.);
    assert_eq!(final_cut.removals[0].opening.ht_ft, 70.);
    assert_eq!(
        final_cut.removals[0].opening.origin,
        tree(1, 10., 100.).origin
    );
    assert_eq!(
        thin.summary.removed_tpa
            + grown.projection.summary.mortality_tpa
            + final_cut.summary.removed_tpa,
        100.
    );
    assert_eq!(s.stand(&ctx.list).unwrap().trees_per_acre(), &[0.]);
}
