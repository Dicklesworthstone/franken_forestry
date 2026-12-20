//! Check the numerical implementation independently of the fitted model.
use super::likelihood::{Grid, Shocks};
use super::*;
use crate::fit::contract::ProductionEstimator;
use crate::fit::design::{GrowthDesign, GrowthStemRecord};
use crate::fit::eiv::fit_latent_endpoint;
use crate::fit::math::normal_inv;
use crate::fit::mfia::Term;
use crate::fit::mfia::tests::{control, near, survival::mortality_panel};
use fforest_core::kernelctl::CancelProbe;
use fforest_core::rand::draw_u64;

pub(in crate::fit::mfia) fn protocol() -> DiameterProtocol {
    DiameterProtocol {
        meas_sd: QtyValue {
            v: 0.12,
            unit: FIA_UNIT_INCHES,
            bases: Default::default(),
        },
        qa_source: SourceRef(Digest32::derive("test.mfia.synthetic", b"measurement")),
        bark_ratio: 0.91,
        bark_source: SourceRef(Digest32::derive("test.mfia.synthetic", b"bark")),
    }
}

pub(in crate::fit::mfia) fn panel() -> MfiaDesign {
    let mut design = mortality_panel();
    let mut key = control().seed;
    key.tile = 24;
    let ratio = f64::from(protocol().bark_ratio);
    let sd = protocol().meas_sd.v;
    let rounded = |d: f64| (10. * d).round() / 10.;
    for (index, row) in design.stems.iter_mut().enumerate() {
        let normal = |k| {
            normal_inv(
                ((draw_u64(&key, 4 * index as u64 + k) >> 12) as f64 + 0.5)
                    / 4_503_599_627_370_496.,
            )
        };
        let opening = row.initial_dbh_in;
        let observed = rounded(opening + sd * normal(0_u64));
        row.initial_dbh_in = observed;
        let (min, max) = design
            .initial_by_county
            .entry(row.id.county)
            .or_insert((observed, observed));
        *min = min.min(observed);
        *max = max.max(observed);
        if row.final_dbh_in.is_none() {
            continue;
        }
        let eta = 2. + 1.45 * det::ln(opening / 10.) - 0.012 * (row.condition.ba_ft2_ac - 110.)
            + 0.022 * (row.condition.si_ft - 65.);
        let dds = det::exp(eta + 0.33 * normal(1));
        // Generate directly from the stated law, without calling the fitter.
        let dib = opening * ratio;
        let gain = (det::sqrt(dib * dib + dds) - dib) / ratio;
        let end = rounded(opening + gain * row.remper_y / 5. + sd * normal(2));
        row.final_dbh_in = Some(end);
        design.support.nonpositive_increments += usize::from(end <= observed);
    }
    design
}

fn config(d: &MfiaDesign) -> EivConfig {
    let domain = d.domain_without(&BTreeSet::new()).unwrap();
    protocol().checked(domain).unwrap().1
}

#[test]
fn mfia_eiv_inputs_declared() {
    let d = panel();
    assert!(d.fit_growth(None, &control()).is_err());
    for i in 0..6 {
        let mut p = protocol();
        match i {
            0 => p.meas_sd.v = 0.,
            1 => p.qa_source = SourceRef(Digest32::default()),
            2 => p.bark_source = SourceRef(Digest32::default()),
            3 => p.meas_sd.unit = fforest_core::data_contract::FIA_UNIT_FEET,
            4 => p.bark_ratio = f32::NAN,
            _ => p.meas_sd.v = f64::INFINITY,
        }
        assert!(matches!(
            d.fit_growth(Some(&p), &control()),
            Err(KernelStop::Refused(_))
        ));
    }
    let cfg = config(&d);
    let (lo, hi) = d.initial_range_in().unwrap();
    assert_eq!((cfg.d0_domain.min_in, cfg.d0_domain.max_in), (lo, hi));
    assert_eq!(
        cfg.estimator,
        ProductionEstimator::LatentEndpointEiv {
            meas_sd_in: 0.12,
            rounding_in: 0.1
        }
    );
    let q = quadrature_tables();
    for row in d.growth() {
        let grid = Grid::new(row, cfg, &q).unwrap();
        assert_eq!(grid.opening_nodes().count(), 48);
        for x in grid.opening_nodes() {
            assert!((lo..=hi).contains(&x));
            assert!((x - row.initial_dbh_in).abs() <= 6. * 0.12);
        }
    }
    assert!(d.support.nonpositive_increments > 0);
    let mut external = d.growth().next().unwrap().clone();
    external.initial_dbh_in = hi + 2.;
    assert!(Grid::new(&external, cfg, &q).is_err());
    let mut augmented = d.clone();
    let county = external.id.county;
    let held = BTreeSet::from([county]);
    augmented.initial_by_county.insert(county, (1., 100.));
    assert_ne!(augmented.initial_range_in(), d.initial_range_in());
    assert_eq!(
        augmented.domain_without(&held).unwrap(),
        d.domain_without(&held).unwrap()
    );
}

#[test]
fn mfia_fit_law_adr_grow_07() {
    let cfg = config(&panel());
    let r = f64::from(protocol().bark_ratio);
    for years in [1., 3.5, 5., 7.] {
        for d in [5., 12., 17.] {
            for dds in [0., 0.5, 10., 50.] {
                let expected = d + years / 5. * (det::sqrt(d * d * r * r + dds) - d * r) / r;
                near(cfg.law.eval_d1(d, years, dds), expected, 1e-12);
                near(
                    cfg.law.eval_with_derivs(d, years / 5., dds).0,
                    expected,
                    1e-12,
                );
            }
        }
    }
}

#[test]
fn mfia_marginal_score_and_curvature_match_finite_differences() {
    let d = panel();
    let cfg = config(&d);
    let q = quadrature_tables();
    for row in [
        d.growth()
            .find(|r| r.final_dbh_in.unwrap() <= r.initial_dbh_in)
            .unwrap(),
        d.growth()
            .find(|r| r.final_dbh_in.unwrap() > r.initial_dbh_in + 0.4)
            .unwrap(),
    ] {
        let grid = Grid::new(row, cfg, &q).unwrap();
        let evaluate = |x: [f64; 4]| {
            grid.evaluate([x[0], x[1], x[2]], &Shocks::new(det::exp(x[3]), &q), &q)
                .unwrap()
        };
        let x = [-0.25, 0.85, 0.0005, det::ln(0.31)];
        let base = evaluate(x);
        for (i, step) in [1e-5, 3e-6, 2e-8, 1e-5].into_iter().enumerate() {
            let mut minus = x;
            minus[i] -= step;
            let mut plus = x;
            plus[i] += step;
            let a = evaluate(minus);
            let b = evaluate(plus);
            let fd = (a.nll - b.nll) / (2. * step);
            near(fd, base.score[i], 2e-6 * (1. + fd.abs()));
            for j in 0..4 {
                let fd = (a.score[j] - b.score[j]) / (2. * step);
                near(fd, base.information[i][j], 2e-5 * (1. + fd.abs()));
            }
        }
    }
}

#[test]
fn mfia_solver_limits_and_singular_inputs() {
    struct Stop;
    impl CancelProbe for Stop {
        fn requested(&self) -> bool {
            true
        }
    }
    let mut ctl = control();
    let d = panel();
    ctl.budget.solver_iters = 0;
    assert!(matches!(
        d.fit_growth(Some(&protocol()), &ctl),
        Err(KernelStop::BudgetExhausted { at_step: 0 })
    ));
    ctl.cancel = &Stop;
    assert!(matches!(
        d.fit_growth(Some(&protocol()), &ctl),
        Err(KernelStop::Cancelled { at_step: 0 })
    ));
    let rows: Vec<_> = d.growth().take(50).collect();
    let all: Vec<_> = (0..rows.len()).collect();
    let cfg = config(&d);
    let ctl = control();
    assert!(
        newton::fit(
            &rows,
            &all,
            &[Term::BasalArea, Term::BasalArea],
            cfg,
            &mut ctl.meter(),
            true
        )
        .is_err()
    );
}

#[test]
#[ignore = "release test of all 60 single-term models and the 690-stem saddle"]
fn mfia_diameter_single_term_fold_scores() {
    let design = panel();
    let rows: Vec<_> = design.growth().collect();
    let assignment = cv::county_folds(rows.iter().map(|s| s.id.county));
    let mut meter = control().meter();
    let mut counts = Vec::new();
    for fold in 0..cv::FOLDS {
        let held: BTreeSet<_> = assignment
            .iter()
            .filter_map(|(&id, &f)| (f == fold).then_some(id))
            .collect();
        let train: Vec<_> = (0..rows.len())
            .filter(|&i| !held.contains(&rows[i].id.county))
            .collect();
        let cfg = protocol()
            .checked(design.domain_without(&held).unwrap())
            .unwrap()
            .1;
        counts.push(train.len());
        for term in TREE_TERMS {
            let mut model = newton::fit(&rows, &train, &[term], cfg, &mut meter, true)
                .unwrap_or_else(|e| panic!("fold {fold}, {term:?}: {e:?}"));
            assert!(model.max_score <= 1e-9);
            let cov = model.block.as_ref().unwrap().covariance().unwrap();
            assert_eq!(cov.clusters as usize, assignment.len() - held.len());
            assert_eq!(cov.dim, model.beta.len() + 1);
            let mut held_loss = 0.;
            for stem in rows.iter().filter(|s| held.contains(&s.id.county)) {
                let (predicted, loss) = model.held(stem, cfg).unwrap();
                assert!(predicted.is_finite() && predicted > 0. && loss.is_finite());
                held_loss += loss;
            }
            println!(
                "MFIA_SINGLE fold={fold} term={term:?} stems={} iterations={} score={} held_nll={held_loss}",
                train.len(),
                model.iterations,
                model.max_score,
            );
            if term == Term::LogDiameter && train.len() == 690 {
                // The old iterate had a tiny score but *negative* observed
                // information along log SD. Re-evaluate the loss in original
                // units on both sides of the new solution.
                let profile = |m: &newton::Model| {
                    train
                        .iter()
                        .map(|&i| m.held(rows[i], cfg).unwrap().1)
                        .sum::<f64>()
                };
                let value = profile(&model);
                assert!(value < 5309.536686084386);
                let center = model.log_sigma;
                for delta in [-1e-3, 1e-3] {
                    model.log_sigma = center + delta;
                    let perturbed = profile(&model);
                    println!(
                        "MFIA_SADDLE nll={value} log_sigma={center} delta={delta} perturbed={perturbed}"
                    );
                    assert!(perturbed > value);
                }
            }
        }
    }
    assert!(counts.contains(&690));
    assert_eq!(counts.iter().sum::<usize>(), 4 * rows.len());
}

#[test]
#[ignore = "release comparison against the existing 48 x 32 estimator"]
fn mfia_same_endpoint_likelihood_as_four_coefficient_solver() {
    let d = panel();
    let cfg = config(&d);
    let ctl = control();
    let rows: Vec<_> = d.growth().collect();
    let all: Vec<_> = (0..rows.len()).collect();
    let terms = [Term::LogDiameter, Term::BasalArea, Term::SiteIndex];
    let selected = newton::fit(&rows, &all, &terms, cfg, &mut ctl.meter(), true).unwrap();
    let baseline = GrowthDesign {
        stems: rows
            .iter()
            .map(|s| GrowthStemRecord {
                county: s.id.county,
                pair_id: s.id.pair_id,
                d0_obs_in: s.initial_dbh_in,
                d1_obs_in: s.final_dbh_in.unwrap(),
                ba_ft2_ac: s.condition.ba_ft2_ac,
                si_ft: s.condition.si_ft,
                remper_y: s.remper_y,
                taper_scale_0: 1.,
                taper_scale_1: 1.,
                height_changed: false,
            })
            .collect(),
        pairs: rows.len() as u64,
        counties: 40,
        volume_edition: d.volume_edition.clone(),
        excluded_height_change_count: 0,
    };
    let expected = fit_latent_endpoint(&baseline, &cfg, &ctl).unwrap();
    assert!(expected.converged);
    for (&a, b) in selected.beta.iter().zip(expected.beta) {
        near(a, b, 1e-8);
    }
    near(selected.sigma(), expected.sigma_zeta, 1e-8);
    let nll = rows
        .iter()
        .map(|s| selected.held(s, cfg).unwrap().1)
        .sum::<f64>();
    near(nll, expected.nll, 1e-7);
    let actual = selected.block.as_ref().unwrap().covariance().unwrap();
    let wanted = expected.full_cov_cr1.unwrap();
    assert_eq!(actual.dim, 5);
    assert_eq!(actual.clusters, 40);
    for (a, b) in actual.entries.iter().zip(&wanted.entries) {
        near(*a, *b, 1e-8);
    }
    println!(
        "MFIA_SHARED_EIV stems={} nll={nll} beta={:?} sigma={} score={}",
        rows.len(),
        selected.beta,
        selected.sigma(),
        selected.max_score
    );
}
