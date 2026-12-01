use fforest_core::ids::{Digest32, LandbaseId, MemberId, RegionId, StandId, TenantId, WorldKind};
use fforest_core::time::{DayOfYear, ForestTime, GrowthCalendar};
use fforest_growth::projection::*;
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};

fn context() -> StepContext {
    StepContext {
        world: WorldKind::Shadow {
            tenant: TenantId::new("projection-fixture").unwrap(),
        },
        landbase: LandbaseId(Digest32([7; 32])),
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

fn slab(tpa: f32) -> WorldTreeSlab {
    let tree = TreeRecord {
        rec_id: 9,
        species: 131,
        dbh_in: 10.,
        ht_ft: 20.,
        tpa,
        cr_pct: 51,
        origin: PackedOrigin::new(TreeOrigin::Planted, 2000).unwrap(),
        defect: 0,
        damage: 0,
    };
    WorldTreeSlab::new(vec![(context().list, vec![tree])]).unwrap()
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

fn bind(
    slab: &WorldTreeSlab,
    law: Option<PartialCycleLaw>,
    rows: Vec<FiveYearTerms>,
) -> Result<BoundFiveYearTerms, ProjectionError> {
    BoundFiveYearTerms::bind(
        slab,
        context(),
        MemberId::new("synthetic").unwrap(),
        law,
        rows,
    )
}

const LAW: Option<PartialCycleLaw> = Some(PartialCycleLaw::CompoundSurvivalLinearIncrements);

#[test]
fn increment_basis_and_constant_covariate_survival_compound() {
    let s = slab(100.);
    let f = bind(&s, LAW, vec![terms()]).unwrap();
    for y in 1..=5 {
        let out = f.project(&s, &context(), y).unwrap();
        let t = out.trees[0];
        // Opening DIB 5 in -> 10 in at five years. With bark ratio 1/2
        // the five-year outside-bark increment is 10 in, 2 in per year.
        assert_eq!(t.dbh_in, 10. + 2. * f64::from(y));
        assert_eq!(t.ht_ft, 20. + 2. * f64::from(y));
        assert!((t.surviving_tpa - 100. * 0.8_f64.powi(i32::from(y))).abs() < 1e-12);
        assert!((t.surviving_tpa + t.mortality_tpa - 100.).abs() < 1e-12);
    }
    let annual = f.project(&s, &context(), 1).unwrap().trees[0];
    let full = f.project(&s, &context(), 5).unwrap().trees[0];
    assert!(((annual.surviving_tpa / 100.).powi(5) - full.surviving_tpa / 100.).abs() < 1e-14);
}

#[test]
fn partial_law_and_roster_are_explicit() {
    let s = slab(100.);
    assert!(matches!(
        bind(&s, LAW, vec![]),
        Err(ProjectionError::RecordRosterMismatch)
    ));
    assert!(matches!(
        bind(&s, LAW, vec![terms(); 2]),
        Err(ProjectionError::RecordRosterMismatch)
    ));
    let f = bind(&s, None, vec![terms()]).unwrap();
    assert_eq!(
        f.project(&s, &context(), 1),
        Err(ProjectionError::PartialCycleUndeclared)
    );
    assert_eq!(
        f.project(&s, &context(), 0),
        Err(ProjectionError::InvalidYears)
    );
    assert_eq!(
        f.project(&s, &context(), 6),
        Err(ProjectionError::InvalidYears)
    );
    assert_eq!(f.project(&s, &context(), 5).unwrap().trees.len(), 1);
}

#[test]
fn foreign_world_stale_opening_and_wrong_time_are_rejected() {
    let s = slab(100.);
    let f = bind(&s, LAW, vec![terms()]).unwrap();
    let mut ctx = context();
    ctx.world = WorldKind::Shadow {
        tenant: TenantId::new("other-world").unwrap(),
    };
    assert_eq!(
        f.project(&s, &ctx, 1),
        Err(ProjectionError::ContextMismatch)
    );
    let mut ctx = context();
    ctx.from = ForestTime::from_micros(1);
    assert_eq!(
        f.project(&s, &ctx, 1),
        Err(ProjectionError::ContextMismatch)
    );
    let mut ctx = context();
    ctx.list.realization += 1;
    assert_eq!(
        f.project(&s, &ctx, 1),
        Err(ProjectionError::ContextMismatch)
    );
    assert_eq!(
        f.project(&slab(99.), &context(), 1),
        Err(ProjectionError::OpeningChanged)
    );
}

#[test]
fn endpoint_probabilities_empty_populations_and_tiny_mortality() {
    for count in [0., 100.] {
        let s = slab(count);
        for p in [0., 1.] {
            let row = FiveYearTerms {
                mortality_probability: p,
                dds_in2: 0.,
                ..terms()
            };
            let f = bind(&s, LAW, vec![row]).unwrap();
            let t = f.project(&s, &context(), 1).unwrap().trees[0];
            assert_eq!(t.surviving_tpa, f64::from(count) * (1. - p));
            assert_eq!(t.mortality_tpa, f64::from(count) * p);
            assert_eq!(t.dbh_in, 10.);
        }
    }
    let s = slab(100.);
    let f = bind(
        &s,
        LAW,
        vec![FiveYearTerms {
            mortality_probability: 1e-20,
            ..terms()
        }],
    )
    .unwrap();
    let loss = f.project(&s, &context(), 1).unwrap().trees[0].mortality_tpa;
    assert!((loss - 2e-19).abs() < 1e-32);
}

#[test]
fn invalid_allometry_and_unrepresentable_projection_refuse() {
    let s = slab(100.);
    let before = s.digest();
    for (row, field) in [
        (
            FiveYearTerms {
                bark_ratio: 0.,
                ..terms()
            },
            "bark_ratio",
        ),
        (
            FiveYearTerms {
                height_increment_ft: f32::NAN,
                ..terms()
            },
            "height_increment_ft",
        ),
        (
            FiveYearTerms {
                dds_in2: -1.,
                ..terms()
            },
            "dds_in2",
        ),
        (
            FiveYearTerms {
                mortality_probability: 1.1,
                ..terms()
            },
            "mortality_probability",
        ),
    ] {
        assert!(matches!(bind(&s, LAW, vec![row]),
            Err(ProjectionError::InvalidTerm(9, found)) if found == field));
    }
    let row = FiveYearTerms {
        dds_in2: f32::MAX,
        bark_ratio: f32::MIN_POSITIVE,
        ..terms()
    };
    let f = bind(&s, LAW, vec![row]).unwrap();
    assert_eq!(
        f.project(&s, &context(), 5),
        Err(ProjectionError::OutsideSlabRange(9, "dbh_in"))
    );
    assert_eq!(s.digest(), before);
}

#[test]
fn subnormal_probability_can_still_produce_a_representable_stand_loss() {
    let opening_tpa = 1e30_f32;
    let s = slab(opening_tpa);
    let p = f64::from_bits(1);
    let row = FiveYearTerms {
        mortality_probability: p,
        ..terms()
    };
    let terms = bind(&s, LAW, vec![row]).unwrap();
    let expected = (f64::from(opening_tpa) / 5.) * p;
    let tree = terms.project(&s, &context(), 1).unwrap().trees[0];
    assert!(expected > 0.);
    assert!((tree.mortality_tpa / expected - 1.).abs() <= 2. * f64::EPSILON);
}

#[test]
fn stand_basal_area_balances_response_before_mortality() {
    let ctx = context();
    let base = slab(100.);
    let a = base.stand(&ctx.list).unwrap().records().next().unwrap();
    let b = TreeRecord {
        rec_id: 8,
        dbh_in: 24.,
        tpa: 10.,
        ..a
    };
    let s = WorldTreeSlab::new(vec![(ctx.list.clone(), vec![a, b])]).unwrap();
    let grow = FiveYearTerms {
        mortality_probability: 0.25,
        ..terms()
    };
    let die = FiveYearTerms {
        rec_id: 8,
        dds_in2: 0.,
        bark_ratio: 1.,
        height_increment_ft: 0.,
        mortality_probability: 1.,
    };
    let projected = bind(&s, LAW, vec![grow, die])
        .unwrap()
        .project(&s, &ctx, 5)
        .unwrap();
    let z = projected.summary;
    assert_eq!(
        (z.opening_tpa, z.mortality_tpa, z.closing_tpa),
        (110., 35., 75.)
    );
    // 100 stems at 10 -> 20 inches (25 deaths), 10 at 24 inches (all die).
    // Removing mortality at opening DBH would understate the loss by 7,500 k.
    let k = std::f64::consts::PI / 576.;
    for (observed, coefficient) in [
        (z.opening_ba_ft2_ac, 15_760.),
        (z.gross_growth_ba_ft2_ac, 30_000.),
        (z.mortality_ba_ft2_ac, 15_760.),
        (z.closing_ba_ft2_ac, 30_000.),
    ] {
        assert!((observed - coefficient * k).abs() < 1e-12);
    }
    let balance = z.opening_ba_ft2_ac + z.gross_growth_ba_ft2_ac - z.mortality_ba_ft2_ac;
    assert!((balance - z.closing_ba_ft2_ac).abs() < 1e-12);
    assert_eq!(
        projected.opening,
        bind(&s, LAW, vec![grow, die])
            .unwrap()
            .project(&s, &ctx, 1)
            .unwrap()
            .opening
    );
}

#[test]
fn empty_stand_and_sub_resolution_flow_totals() {
    let ctx = context();
    let empty = WorldTreeSlab::new(vec![(ctx.list.clone(), vec![])]).unwrap();
    let z = bind(&empty, LAW, vec![])
        .unwrap()
        .project(&empty, &ctx, 1)
        .unwrap();
    assert_eq!(z.summary, StandStepSummary::default());

    let base = slab(1.);
    let a = base.stand(&ctx.list).unwrap().records().next().unwrap();
    let tree = TreeRecord {
        dbh_in: 1e30,
        tpa: f32::MIN_POSITIVE,
        ..a
    };
    let s = WorldTreeSlab::new(vec![(ctx.list.clone(), vec![tree])]).unwrap();
    let forcing = FiveYearTerms {
        dds_in2: 1.,
        bark_ratio: 1.,
        mortality_probability: f64::from_bits(1),
        ..terms()
    };
    let z = bind(&s, LAW, vec![forcing])
        .unwrap()
        .project(&s, &ctx, 1)
        .unwrap();
    // The growth falls below the DBH ULP. Its stand-area increment remains
    // representable. Density loss underflows, but basal-area loss survives.
    assert_eq!(z.trees[0].dbh_in, f64::from(tree.dbh_in));
    assert!(z.summary.gross_growth_ba_ft2_ac > 0.);
    assert_eq!(z.summary.mortality_tpa, 0.);
    let expected = (z.summary.opening_ba_ft2_ac / 5.) * f64::from_bits(1);
    assert!(expected > 0.);
    assert!((z.summary.mortality_ba_ft2_ac / expected - 1.).abs() < 1e-14);
}

#[test]
fn advance_commits_its_own_projection_and_preserves_metadata() {
    let ctx = context();
    let mut s = slab(100.);
    let original = s.stand(&ctx.list).unwrap().records().next().unwrap();
    let member = bind(&s, LAW, vec![terms()]).unwrap();
    let mut externally_edited = member.project(&s, &ctx, 1).unwrap();
    externally_edited.trees[0].surviving_tpa = 1000.;
    externally_edited.trees[0].dbh_in = 99.;
    // The caller supplies the site's actual boundary; a 365-day assumption is
    // not embedded in this API. This synthetic interval is deliberately 366 days.
    let to = ctx.from.checked_add_days(366).unwrap();
    let report = member.advance(&mut s, &ctx, 1, to).unwrap();
    let stored = s.stand(&ctx.list).unwrap().records().next().unwrap();
    assert_eq!(
        stored,
        TreeRecord {
            dbh_in: 12.,
            ht_ft: 22.,
            tpa: 80.,
            ..original
        }
    );
    assert_ne!(report.projection, externally_edited);
    assert_eq!(report.closing_context.from, to);
    assert_eq!(report.closing_context.list, ctx.list);
    assert_eq!(report.storage.closing_tpa, 80.);
    assert_eq!(report.projection.summary.opening_tpa, 100.);
    assert!((report.projection.summary.mortality_tpa - 20.).abs() < 1e-12);
    assert_eq!(
        member.project(&s, &ctx, 1),
        Err(ProjectionError::OpeningChanged)
    );
    // Fresh terms bind the packed residual state and its returned boundary.
    let rebound = BoundFiveYearTerms::bind(
        &s,
        report.closing_context.clone(),
        MemberId::new("synthetic").unwrap(),
        LAW,
        vec![FiveYearTerms {
            dds_in2: 0.,
            height_increment_ft: 0.,
            mortality_probability: 0.,
            ..terms()
        }],
    )
    .unwrap();
    let repeated = rebound.project(&s, &report.closing_context, 1).unwrap();
    assert_eq!(repeated.opening, report.closing);
    assert_eq!(repeated.trees[0].surviving_tpa, 80.);
}

#[test]
fn advance_exposes_packing_separately_from_biological_mortality() {
    let ctx = context();
    let mut s = slab(100.3);
    let row = FiveYearTerms {
        dds_in2: 0.3,
        bark_ratio: 1.,
        height_increment_ft: 0.7,
        mortality_probability: 0.3,
        ..terms()
    };
    let member = bind(&s, LAW, vec![row]).unwrap();
    let projected = member.project(&s, &ctx, 5).unwrap();
    let report = member
        .advance(&mut s, &ctx, 5, ctx.from.checked_add_days(1826).unwrap())
        .unwrap();
    let stored = s.stand(&ctx.list).unwrap().records().next().unwrap();
    let tree = projected.trees[0];
    assert_eq!(report.projection, projected);
    assert_eq!(
        report.packing,
        vec![TreePackingAdjustment {
            rec_id: 9,
            dbh_in: f64::from(stored.dbh_in) - tree.dbh_in,
            ht_ft: f64::from(stored.ht_ft) - tree.ht_ft,
            tpa: f64::from(stored.tpa) - tree.surviving_tpa,
        }]
    );
    assert_ne!(report.storage.tpa_rounding, 0.);
    assert_eq!(report.storage.tpa_rounding, report.packing[0].tpa);
    assert_eq!(report.storage.closing_tpa, f64::from(stored.tpa));
    let dbh = f64::from(stored.dbh_in);
    let expected_ba = (std::f64::consts::PI / 576.) * dbh * dbh * f64::from(stored.tpa);
    assert_eq!(report.storage.closing_ba_ft2_ac, expected_ba);
    let numerical_ba = projected.summary.closing_ba_ft2_ac;
    assert!((report.storage.ba_rounding_ft2_ac - (expected_ba - numerical_ba)).abs() < 2e-13);
    // Packing is not silently labelled mortality or a second removal.
    assert_eq!(
        report.projection.summary.mortality_tpa,
        f64::from(100.3_f32) * 0.3
    );
}

#[test]
fn advance_refusal_is_atomic_even_when_a_later_record_overflows() {
    let ctx = context();
    let base = slab(100.);
    let first = base.stand(&ctx.list).unwrap().records().next().unwrap();
    let second = TreeRecord {
        rec_id: 10,
        ..first
    };
    let mut s = WorldTreeSlab::new(vec![(ctx.list.clone(), vec![second, first])]).unwrap();
    let member = bind(
        &s,
        LAW,
        vec![
            terms(),
            FiveYearTerms {
                rec_id: 10,
                dds_in2: f32::MAX,
                bark_ratio: f32::MIN_POSITIVE,
                ..terms()
            },
        ],
    )
    .unwrap();
    let before = s.digest();
    let to = ctx.from.checked_add_days(1826).unwrap();
    assert_eq!(
        member.advance(&mut s, &ctx, 5, to),
        Err(ProjectionError::OutsideSlabRange(10, "dbh_in"))
    );
    assert_eq!(s.digest(), before);

    let mut s = slab(100.);
    let before = s.digest();
    let member = bind(&s, LAW, vec![terms()]).unwrap();
    for end in [ctx.from, ForestTime::from_micros(-1)] {
        assert_eq!(
            member.advance(&mut s, &ctx, 1, end),
            Err(ProjectionError::InvalidEndBoundary)
        );
        assert_eq!(s.digest(), before);
    }
    let member = bind(&s, None, vec![terms()]).unwrap();
    assert_eq!(
        member.advance(&mut s, &ctx, 1, to),
        Err(ProjectionError::PartialCycleUndeclared)
    );
    assert_eq!(s.digest(), before);
}
