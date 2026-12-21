//! Independent planted means and held-county calculations for M-FIA.
//! The counts and heights here are observations from a synthetic panel.
mod calibration;
mod form;
mod joint;
mod predictions;
mod project;
mod selection;
pub(super) mod survival;
use super::*;
use fforest_core::kernelctl::{
    CancelProbe, DeterminismClass, KernelCtl, KernelStop, NeverCancel, WorkBudget,
};
use fforest_core::lift::det;
use fforest_core::rand::{PhiloxKey, draw_u64};

pub(super) fn control() -> KernelCtl<'static> {
    KernelCtl {
        seed: PhiloxKey {
            seed: 124,
            kernel: 1001,
            tile: 0,
        },
        now: ForestTime::from_micros(1_780_272_000_000_000),
        budget: WorkBudget {
            stand_years: 0,
            solver_iters: 20_000,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NeverCancel,
    }
}

pub(super) fn near(a: f64, b: f64, tol: f64) {
    assert!(
        (a - b).abs() <= tol,
        "{a:?} vs {b:?} (absolute tolerance {tol:e})"
    );
}

fn county(suffix: u32) -> Fips {
    Fips::new(&format!("48{suffix:03}")).unwrap()
}

fn id(i: u32, j: u32) -> ConditionId {
    ConditionId {
        county: county(2 * i + 1),
        pair_id: Digest32::derive("test.mfia", &(64 * i + j).to_le_bytes()),
        previous_id: 1,
    }
}

fn eco(code: &str) -> Option<EcoUnitCode> {
    Some(EcoUnitCode(code.to_owned()))
}

fn height(site: &SiteTerms, dbh_in: f64) -> f64 {
    let adj = match &site.eco {
        Some(code) if code.0 == "231Ec" => 0.14,
        None => -0.08,
        _ => 0.,
    };
    let intercept = 4.4 - 0.9 * site.slope + 0.3 * site.slope_cos_aspect
        - 0.2 * site.slope_sin_aspect
        + adj
        + 0.000_11 * site.water_mm_y;
    4.5 + det::exp(intercept - 4.7 / (dbh_in + 1.))
}

fn panel() -> MfiaDesign {
    let ctl = control();
    let mut design = MfiaDesign {
        snapshot: Sha256([9; 32]),
        evalids: Vec::new(),
        volume_edition: String::from("invented"),
        lineages: BTreeSet::new(),
        holdout: Digest32::default(),
        pairs: 0,
        cut: ctl.now,
        stems: Vec::new(),
        ingrowth: Vec::new(),
        entrant_dbh_in: vec![5., 5.5, 6., 7.],
        heights: Vec::new(),
        initial_by_county: BTreeMap::new(),
        support: Support::default(),
    };
    // Every county has a pair of counts (0, twice the mean + noise)
    // for each combination of the two exposures and two BA levels.
    for i in 0..40 {
        for j in 0..8 {
            let id = id(i, j);
            let sample = |k: u64| draw_u64(&ctl.seed, 64 * u64::from(i) + 8 * u64::from(j / 2) + k);
            let unit = |k| (sample(k) % 1000) as f64 / 1000.;
            let slope = 0.05 + 0.4 * unit(0);
            let (sin, cos) = det::sin_cos(6. * unit(1));
            let site = SiteTerms {
                slope,
                slope_cos_aspect: slope * cos,
                slope_sin_aspect: slope * sin,
                eco: match sample(2) % 5 {
                    0 => None,
                    1 => eco("231Ec"),
                    _ => eco("231Ea"),
                },
                water_mm_y: 1000. * unit(3) - 600.,
            };
            let dbh_in = 5. + 15. * unit(4) + f64::from(j % 2);
            design.heights.push(HeightObservation {
                id,
                site: site.clone(),
                site_tree: j % 2 == 0,
                dbh_in,
                height_ft: height(&site, dbh_in),
            });
            let rate = if j < 4 { 1 } else { 4 };
            let exposure = 1 + (j / 2) % 2;
            let count = if j % 2 == 0 {
                0
            } else {
                2 * rate * exposure + 2 * (i % 2) - 1
            };
            design.ingrowth.push(IngrowthObservation {
                id,
                initial_loblolly: 10,
                terms: ConditionTerms {
                    site,
                    si_ft: 50. + 35. * unit(5),
                    ba_ft2_ac: if j < 4 { 40. } else { 100. },
                },
                exposure_y: f64::from(exposure),
                count: count as usize,
            });
        }
    }
    design
}

#[test]
fn mfia_fold_rule_fips_hash() {
    // b3sum --derive-key FFOREST-MFIA-FOLD-1 on the five ASCII digits,
    // no newline. Duplicates and input order must not affect the rotation.
    let order = [
        51, 43, 57, 59, 33, 65, 21, 45, 63, 79, 7, 35, 29, 41, 5, 15, 37, 73, 71, 31, 1, 55, 39,
        13, 19, 67, 75, 23, 69, 25, 3, 53, 61, 11, 17, 27, 47, 77, 49, 9,
    ];
    let folds = county_folds((0..40).rev().flat_map(|i| [county(2 * i + 1); 3]));
    assert_eq!(folds.len(), 40);
    for (idx, suffix) in order.into_iter().enumerate() {
        assert_eq!(folds[&county(suffix)], idx % 5);
    }
}

// Both release checks use the same immutable synthetic fit. Train once per
// test binary so checking predictions does not repeat the entire search.
fn fitted_panel() -> &'static (MfiaDesign, FiaHoldoutManifest, MfiaCandidate) {
    use std::sync::OnceLock;
    static PANEL: OnceLock<(MfiaDesign, FiaHoldoutManifest, MfiaCandidate)> = OnceLock::new();
    PANEL.get_or_init(|| {
        let mut design = diameter::tests::panel();
        let held = calibration::bind(&mut design);
        let candidate = design
            .fit_candidate(&held, Some(&diameter::tests::protocol()), &control())
            .unwrap();
        (design, held, candidate)
    })
}

fn check_growth_inputs(growth: &SurvivorGrowth, first: TreeTerms<'_>) {
    assert_eq!(growth.increment_in(first, ExposureYears(0.)).unwrap(), 0.);
    for years in [-1., f64::NAN, f64::INFINITY] {
        assert!(growth.increment_in(first, ExposureYears(years)).is_err());
    }
    for z in [f64::NAN, f64::NEG_INFINITY, f64::INFINITY] {
        assert!(growth.dds5_in2(first, DiameterShock(z)).is_err());
    }
}

#[test]
#[ignore = "release experiment with five county folds, 79 models per fold per axis"]
fn mfia_selection_per_submodel() {
    let (design, held, candidate) = fitted_panel();
    let protocol = diameter::tests::protocol();
    let ctl = control();
    calibration::check_fit(design, held, candidate);
    let fitted = candidate.fit();
    joint::check_fit(fitted, &ctl);
    project::check_fit(fitted);
    let growth = fitted.diameter();
    let mortality = fitted.mortality();
    let form = fitted.form();
    assert_eq!(form.widths()[0], growth.joint_covariance().dim);
    println!(
        "MFIA_FORM widths={:?} spec={}",
        form.widths(),
        form.digest().to_hex()
    );
    let stems = design.growth().count();
    assert_eq!(stems, growth.fit().observations);
    assert_eq!(
        growth.nonpositive(),
        design
            .growth()
            .filter(|s| s.final_dbh_in.unwrap() <= s.initial_dbh_in)
            .count()
    );
    assert!(growth.nonpositive() > 0 && growth.contract().includes_nonpositive);
    assert_eq!(growth.selection().held.len(), stems);
    assert_eq!(
        growth.joint_covariance().dim,
        growth.fit().coefficients.len() + 1
    );
    assert_eq!(growth.joint_covariance().clusters, 40);
    assert_eq!(growth.protocol(), &protocol);
    let selected = growth.selection().terms();
    let death = mortality.selection().terms();
    println!(
        "MFIA_GROWTH stems={stems} nonpositive={} terms={selected:?} mortality={death:?} beta={:?} sigma={} score={} cv_nll={}",
        growth.nonpositive(),
        growth.fit().coefficients,
        growth.sigma_zeta(),
        growth.fit().max_abs_score,
        growth.selection().path[growth.selection().selected].mean_nll
    );
    for term in [Term::LogDiameter, Term::BasalArea, Term::SiteIndex] {
        assert!(selected.contains(&term), "{selected:?}");
    }
    for term in [Term::DiameterSquared, Term::LargerBasalArea] {
        assert!(death.contains(&term), "{death:?}");
    }
    assert_ne!(selected, death);
    for s in [growth.selection(), mortality.selection()] {
        assert_eq!(s.path.len(), 13);
        let min = s.path[s.minimum].mean_nll;
        assert_eq!(
            s.selected,
            s.path
                .iter()
                .position(|p| p.mean_nll - min <= p.paired_county_se)
                .unwrap()
        );
    }
    check_growth_inputs(growth, TreeTerms::from(design.growth().next().unwrap()));
    for (s, held) in design.growth().zip(&growth.selection().held) {
        assert_eq!(s.id, held.id);
        assert!(held.prediction > 0. && held.nll.is_finite());
        let tree = TreeTerms::from(s);
        let five = growth.increment_in(tree, ExposureYears(5.)).unwrap();
        near(
            growth
                .increment_in(tree, ExposureYears(s.remper_y))
                .unwrap(),
            five * s.remper_y / 5.,
            1e-12,
        );
    }
}

#[test]
fn mfia_eco_unit_pooling() {
    let a = eco("231Ea");
    let b = eco("231Eb");
    let c = eco("231Ec");
    let d = eco("231Ed");
    let coding = EcoCoding::learn([(&b, 30), (&a, 10), (&d, 29), (&a, 20), (&None, 1)]);
    assert_eq!(coding.reference, a);
    assert_eq!(coding.indicators, vec![b.clone(), None]);
    let columns = Columns {
        terms: vec![Term::EcoUnit],
        eco: coding,
    };
    let mut site = panel().heights[0].site.clone();
    for (level, pair) in [
        (a, [0., 0.]),
        (b, [1., 0.]),
        (None, [0., 1.]),
        (c, [0., 0.]),
        (d, [0., 0.]),
    ] {
        site.eco = level;
        assert_eq!(
            columns
                .values(terms::Predictors::Height(&site, 10.))
                .unwrap(),
            [1., pair[0], pair[1]]
        );
    }
    assert_eq!(EcoCoding::learn([(&None, 100)]), EcoCoding::default());
}

#[test]
fn mfia_height_site_tree_design() {
    let design = panel();
    let ctl = control();
    let h = design.fit_height(&ctl).unwrap();
    assert_eq!(h, design.fit_height(&ctl).unwrap());
    let fit = h.fit();
    assert_eq!(fit.observations, 320);
    assert_eq!(fit.covariance.clusters, 40);
    assert_eq!(fit.columns.terms, HEIGHT_TERMS);
    assert_eq!(fit.columns.eco.indicators, [eco("231Ec"), None]);
    assert_eq!(fit.coefficients.len(), 8);
    for (got, want) in fit
        .coefficients
        .iter()
        .zip([4.4, -0.9, 0.3, -0.2, 0.14, -0.08, 0.000_11, -4.7])
    {
        near(*got, want, 1e-12);
    }
    for row in design.heights().iter().take(50) {
        let site = &row.site;
        near(
            h.increment_ft(site, DbhIn(6.), DbhIn(11.)).unwrap(),
            height(site, 11.) - height(site, 6.),
            1e-12,
        );
        assert_eq!(h.increment_ft(site, DbhIn(11.), DbhIn(11.)).unwrap(), 0.);
    }
    let mut shift = design.clone();
    for row in &mut shift.heights {
        if row.site_tree {
            row.height_ft = 4.5 + det::exp(0.2) * (row.height_ft - 4.5);
        }
    }
    assert_ne!(
        shift.fit_height(&ctl).unwrap().fit().coefficients,
        fit.coefficients
    );
    for dbh in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(h.height_ft(&design.heights()[0].site, DbhIn(dbh)).is_err());
    }
}

#[test]
fn mfia_ingrowth_condition_terms() {
    let design = panel();
    let ctl = control();
    let model = design.fit_ingrowth(&ctl).unwrap();
    assert_eq!(model, design.fit_ingrowth(&ctl).unwrap());
    let selected = model.selection();
    assert_eq!(selected.terms(), [Term::BasalArea], "{:?}", selected.path);
    assert_eq!(selected.path.len(), 8);
    for term in CONDITION_TERMS {
        assert_eq!(
            selected
                .path
                .iter()
                .filter(|step| step.added == Some(term))
                .count(),
            1
        );
    }
    let fit = model.fit();
    assert_eq!(fit.observations, 320);
    let slope = det::ln(4.) / 60.;
    near(fit.coefficients[0], -40. * slope, 1e-12);
    near(fit.coefficients[1], slope, 1e-12);
    // Each county's noise is ±2 per BA group. Differentiate the log
    // rate ratio using group totals of 240 and 960, then apply G/(G-1).
    let effect = (2. / 960. - 2. / 240.) / 60.;
    near(
        fit.covariance.get(1, 1),
        40. / 39. * 40. * effect * effect,
        1e-17,
    );
    assert_eq!(fit.covariance.clusters, 40);
    assert_eq!(selected.held.len(), 320);
    let groups = county_folds(design.ingrowth().iter().map(|r| r.id.county));
    for (row, pred) in design.ingrowth().iter().zip(&selected.held) {
        assert_eq!(row.id, pred.id);
        assert_eq!(pred.fold, groups[&row.id.county]);
        let train = design.ingrowth().iter().filter(|r| {
            r.terms.ba_ft2_ac == row.terms.ba_ft2_ac && groups[&r.id.county] != pred.fold
        });
        let n = train.clone().map(|r| r.count).sum::<usize>() as f64;
        let years = train.map(|r| r.exposure_y).sum::<f64>();
        let mean = row.exposure_y * n / years;
        near(pred.prediction, mean, 1e-12);
        let factorial = (1..=row.count).product::<usize>();
        near(
            pred.nll,
            mean - row.count as f64 * det::ln(mean) + det::ln(factorial as f64),
            2e-12,
        );
    }
    let terms = &design.ingrowth()[5].terms;
    let estimate = model
        .predict(terms, ExposureYears(5.), ConditionShare(0.25))
        .unwrap();
    near(estimate.expected_subplot_count, 5., 1e-12);
    assert_eq!(estimate.tpa_per_tree, 6.018_046);
    assert_eq!(estimate.dbh_in, 5.75);
    assert_eq!(
        estimate,
        model
            .predict(terms, ExposureYears(2.5), ConditionShare(0.5))
            .unwrap()
    );
    assert_eq!(
        estimate,
        model
            .predict(terms, ExposureYears(1.25), ConditionShare(1.))
            .unwrap()
    );
    for (years, area) in [
        (0., 1.),
        (1., 0.),
        (1., 1.1),
        (1., f64::NAN),
        (1., f64::INFINITY),
        (-1., 1.),
        (f64::INFINITY, 0.5),
        (f64::NAN, 0.5),
    ] {
        assert!(
            model
                .predict(terms, ExposureYears(years), ConditionShare(area))
                .is_err()
        );
    }
}

#[test]
fn mfia_forward_ties_keep_list_order_and_held_counties_are_disjoint() {
    let ctl = control();
    let mut meter = ctl.meter();
    let ids: Vec<_> = (0..10).flat_map(|i| [id(i, 0), id(i, 1)]).collect();
    let mut fits = 0;
    let s = cv::forward(&ids, &CONDITION_TERMS, &mut meter, |terms, fold, _| {
        fits += 1;
        for &j in &fold.test {
            assert!(fold.train.iter().all(|&i| ids[i].county != ids[j].county));
        }
        Ok(vec![(terms.len() as f64, 1.); fold.test.len()])
    })
    .unwrap();
    assert_eq!(fits, 5 * (1 + 28));
    assert_eq!((s.minimum, s.selected), (0, 0));
    assert_eq!(
        s.path
            .iter()
            .filter_map(|step| step.added)
            .collect::<Vec<_>>(),
        CONDITION_TERMS
    );
    assert!(s.held.iter().all(|p| p.prediction == 0. && p.nll == 1.));
    assert!(cv::forward(&ids, &[], &mut meter, |_, _, _| Ok(Vec::new())).is_err());
    assert!(
        cv::forward(&ids, &[], &mut meter, |_, f, _| Ok(vec![
            (0., f64::NAN);
            f.test.len()
        ]))
        .is_err()
    );
    assert!(cv::forward(&ids[..8], &[], &mut meter, |_, _, _| unreachable!()).is_err());
}

#[test]
fn mfia_cv_se_paired_county() {
    let mut a = Vec::new();
    let mut b = Vec::new();
    // Each county has a different number of trees and a different
    // baseline loss. Differences within counties average to 1, 2, 3.
    for i in 0..3 {
        for j in 0..=i {
            let point = HeldPrediction {
                id: id(i, j),
                fold: i as usize,
                prediction: 0.,
                nll: 50. * f64::from(i) + 2.,
            };
            let change = 1. + 2. * f64::from(j);
            a.push(HeldPrediction {
                nll: point.nll + change,
                ..point.clone()
            });
            b.push(point);
        }
    }
    near(cv::paired_se(&a, &b).unwrap(), 1. / det::sqrt(3.), 1e-14);
    assert!(cv::paired_se(&a, &b[..5]).is_err());
    b[1].fold = 2;
    assert!(cv::paired_se(&a, &b).is_err());
    let ids: Vec<_> = (0..40).map(|i| id(i, 0)).collect();
    let ctl = control();
    let selection = cv::forward(&ids, &TREE_TERMS, &mut ctl.meter(), |terms, fold, _| {
        Ok(vec![(0., (12 - terms.len()) as f64); fold.test.len()])
    })
    .unwrap();
    assert_eq!(selection.terms(), TREE_TERMS);
    assert_eq!(selection.selected, 12);
}

#[test]
fn mfia_selection_uses_paired_county_means_and_per_row_loss() {
    // Six counties with 1,2,...,6 rows. Intercept loss exceeds the
    // minimum by 5. Single-term differences are -1,+1,-1,+1,-1,+1.
    let ids: Vec<_> = (0..6)
        .flat_map(|i| (0..=i).map(move |j| id(i, j)))
        .collect();
    let ctl = control();
    let s = cv::forward(
        &ids,
        &CONDITION_TERMS[..2],
        &mut ctl.meter(),
        |terms, fold, _| {
            Ok(fold
                .test
                .iter()
                .map(|&j| {
                    let offset = match terms.len() {
                        0 => 5.,
                        1 => {
                            if ids[j].county.as_str().parse::<u32>().unwrap() % 4 == 1 {
                                -1.
                            } else {
                                1.
                            }
                        }
                        _ => 0.,
                    };
                    (terms.len() as f64, 100. * (j + 1) as f64 + offset)
                })
                .collect())
        },
    )
    .unwrap();
    assert_eq!((s.minimum, s.selected), (2, 1));
    near(s.path[1].mean_nll - s.path[2].mean_nll, 3. / 21., 1e-12);
    near(s.path[1].paired_county_se, 1. / det::sqrt(5.), 1e-14);
    assert_eq!(s.path[0].paired_county_se, 0.);
    assert!(s.held.iter().all(|p| p.prediction == 1.));
}

#[test]
fn mfia_fits_refuse_invalid_support_and_singular_columns() {
    let mut design = panel();
    let ctl = control();
    design.heights[0].height_ft = 4.5;
    assert!(design.fit_height(&ctl).is_err());
    let mut design = panel();
    for row in &mut design.heights {
        row.dbh_in = 10.;
    }
    assert!(design.fit_height(&ctl).is_err());
    for row in &mut design.ingrowth {
        row.terms.si_ft = 65.;
    }
    assert!(design.fit_ingrowth(&ctl).is_err());
    let mut design = panel();
    design.entrant_dbh_in.clear();
    assert!(design.fit_ingrowth(&ctl).is_err());
    design.entrant_dbh_in.push(6.);
    for row in &mut design.ingrowth {
        row.count = 0;
    }
    assert!(design.fit_ingrowth(&ctl).is_err());
}

#[test]
fn mfia_limits_apply_to_the_whole_path() {
    struct Stop;
    impl CancelProbe for Stop {
        fn requested(&self) -> bool {
            true
        }
    }
    let mut ctl = control();
    let design = panel();
    ctl.budget = WorkBudget::ZERO;
    assert!(matches!(
        design.fit_height(&ctl),
        Err(KernelStop::BudgetExhausted { at_step: 0 })
    ));
    ctl.budget.solver_iters = 4;
    assert!(matches!(
        design.fit_ingrowth(&ctl),
        Err(KernelStop::BudgetExhausted { at_step: 4 })
    ));
    ctl.cancel = &Stop;
    assert!(matches!(
        design.fit_ingrowth(&ctl),
        Err(KernelStop::Cancelled { at_step: 0 })
    ));
    assert!(matches!(
        design.fit_height(&ctl),
        Err(KernelStop::Cancelled { at_step: 0 })
    ));
}
