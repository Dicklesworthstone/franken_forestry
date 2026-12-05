use fforest_core::ids::{Digest32, LandbaseId, MemberId, RegionId, StandId, TenantId, WorldKind};
use fforest_core::time::{DayOfYear, ForestTime, GrowthCalendar};
use fforest_growth::families::{ModelError, SiteGrowthModel, SpeciesGrowth, TreeEquation};
use fforest_growth::harvest::{prepare_harvest, HarvestLimits, HarvestPrescription, HarvestRequest, WasteDisposition};
use fforest_growth::projection::{ProjectionError, StepContext};
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};

fn context() -> StepContext {
    StepContext {
        world: WorldKind::Shadow { tenant: TenantId::new("fixture").unwrap() },
        landbase: LandbaseId(Digest32([4; 32])),
        calendar: GrowthCalendar::new(DayOfYear::new(1, 1).unwrap(), RegionId::new("test").unwrap()).unwrap(),
        from: ForestTime::EPOCH,
        list: TreeListKey { realization: 0, particle: 0, stand: StandId::new("plot").unwrap() },
    }
}
fn species(code: u16) -> SpeciesGrowth {
    SpeciesGrowth {
        species: code,
        dbh_in: [0., 30.],
        stand_ba_ft2_ac: [0., 300.],
        bark_ratio: 0.5,
        log_dds: TreeEquation { intercept: 75.0_f64.ln(), ..Default::default() },
        log_annual_hazard: TreeEquation { intercept: (2.0_f64.ln()).ln(), ..Default::default() },
        height_b0: 4.0,
        height_b1: -5.0,
    }
}
fn model(rows: Vec<SpeciesGrowth>) -> SiteGrowthModel {
    SiteGrowthModel::new(MemberId::new("synthetic").unwrap(), rows).unwrap()
}
fn tree(id: u32, dbh: f32, ht: f32, tpa: f32) -> TreeRecord {
    TreeRecord { rec_id: id, dbh_in: dbh, ht_ft: ht, tpa, species: 131, cr_pct: 50,
        origin: PackedOrigin::new(TreeOrigin::Planted, 2000).unwrap(), defect: 0, damage: 0 }
}
fn slab(rows: Vec<TreeRecord>) -> WorldTreeSlab {
    WorldTreeSlab::new(vec![(context().list, rows)]).unwrap()
}
fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!((actual - expected).abs() <= tolerance, "{actual} vs {expected}");
}

#[test]
fn diameter_wykoff_and_exposure_mortality_follow_the_same_endpoint() {
    let ctx = context();
    let slab = slab(vec![tree(1, 10., 60., 32.)]);
    let terms = model(vec![species(131)]).bind(&slab, &ctx).unwrap();
    let height_gain = (4.0_f64 - 5.0/21.0).exp() - (4.0_f64 - 5.0/11.0).exp();
    for years in 1..=5 {
        let tree = terms.project(&slab, &ctx, years).unwrap().trees[0];
        let y = f64::from(years);
        close(tree.dbh_in, 10. + y * 2., 1e-14);
        close(tree.ht_ft, 60. + y/5. * height_gain, 1e-6);
        close(tree.surviving_tpa, 32. / 2_f64.powi(i32::from(years)), 1e-13);
    }
}

#[test]
fn cross_species_competition_counts_fractional_cohorts_and_tied_dominants() {
    let ctx = context();
    let mut pine = species(131);
    pine.log_dds = TreeEquation { relative_height: 1., larger_basal_area: 0.01, basal_area: 0.005, ..Default::default() };
    let slab = slab(vec![
        tree(1, 10., 40., 10.), tree(2, 20., 100., 20.),
        TreeRecord { species: 121, ..tree(3, 20., 60., 40.) },
        tree(4, 25., 120., 5.5), TreeRecord { species: 999, ..tree(5, 80., 200., 0.) }
    ]);
    let result = model(vec![pine, species(121)]).bind(&slab, &ctx).unwrap().project(&slab, &ctx, 5).unwrap();
    let top: f64 = (5.5 * 120. + 34.5 * (20.*100. + 40.*60.) / 60.) / 40.;
    let k = std::f64::consts::PI / 576.;
    let largest = k * 625. * 5.5;
    let larger = largest + k * 400. * 60.;
    let ba = larger + k * 100. * 10.;
    for (index, d, height, bal) in [(0, 10., 40., larger), (1, 20., 100., largest)] {
        let dds = ((height/top + 0.01 * bal + 0.005 * ba).exp() as f32) as f64;
        close(result.trees[index].dbh_in, (d*d*0.25 + dds).sqrt()*2., 1e-12);
    }
    assert_eq!(result.trees[4].dbh_in, 80.);
}

#[test]
fn thinning_rebinds_the_model_to_the_actual_residual_competition() {
    let ctx = context();
    let mut slab = slab(vec![tree(1, 10., 60., 100.)]);
    let mut coefficients = species(131);
    coefficients.log_dds.basal_area = -0.01;
    let model = model(vec![coefficients]);
    let old = model.bind(&slab, &ctx).unwrap();
    let control = old.project(&slab, &ctx, 1).unwrap();
    let request = HarvestRequest { context: ctx.clone(), prescription: HarvestPrescription::FinalHarvest { retention_permille: 500 },
        source: Digest32([1;32]), waste: WasteDisposition::LeaveOnSite, limits: HarvestLimits::default() };
    prepare_harvest(&slab, request).unwrap().commit(&mut slab, &ctx).unwrap();
    assert_eq!(old.project(&slab,&ctx,1), Err(ProjectionError::OpeningChanged));
    let thinned = model.bind(&slab, &ctx).unwrap().project(&slab,&ctx,1).unwrap();
    assert!(thinned.trees[0].dbh_in > control.trees[0].dbh_in);
    close(thinned.trees[0].surviving_tpa, 25., 1e-12);
}

#[test]
fn high_annual_hazard_preserves_survivors_when_five_year_probability_is_one() {
    let mut coefficients = species(131);
    coefficients.log_annual_hazard.intercept = 10.0_f64.ln();
    let slab = slab(vec![tree(1, 10., 60., 100.)]);
    let result = model(vec![coefficients]).bind(&slab,&context()).unwrap().project(&slab,&context(),1).unwrap();
    assert_eq!(1. - (-50_f64).exp(), 1.);
    close(result.trees[0].surviving_tpa, 100.*(-10_f64).exp(), 1e-15);
}

#[test]
fn unsupported_species_missing_selected_predictor_and_support_limits_fail_closed() {
    let ctx=context();
    let slab=slab(vec![TreeRecord { cr_pct: 0, ..tree(9, 10., 60., 20.) }]);
    assert!(matches!(model(vec![]).bind(&slab,&ctx), Err(ModelError::MissingSpecies { record: 9, species: 131 })));
    let mut coeff=species(131);
    coeff.dbh_in[1]=9.;
    assert!(matches!(model(vec![coeff]).bind(&slab,&ctx), Err(ModelError::OutsideSupport(9,"dbh_in"))));
    coeff.dbh_in[1]=10.;
    assert!(model(vec![coeff]).bind(&slab,&ctx).is_ok());
    coeff.log_dds.log_crown_fraction=0.5;
    assert!(matches!(model(vec![coeff]).bind(&slab,&ctx), Err(ModelError::UndefinedPredictor(9,"log_crown_fraction"))));
}
