//! Seeded event times, including deaths between checks and right censoring.
use super::{control, id, near};
use crate::fit::MortalityEstimand;
use crate::fit::mfia::{
    ConditionTerms, ExposureYears, MfiaDesign, SiteTerms, StemObservation, TREE_TERMS, Term,
    TreeTerms,
};
use fforest_core::data_contract::CensoringRecord;
use fforest_core::kernelctl::{CancelProbe, KernelStop, WorkBudget};
use fforest_core::lift::det;
use fforest_core::rand::draw_u64;
use fforest_core::units::Ratio;

fn years(n: u64) -> Ratio {
    Ratio::new(n as i64, 1).unwrap()
}

pub(in crate::fit::mfia) fn mortality_panel() -> MfiaDesign {
    events(control().seed.seed, 0, |_, _| 0.).0
}

/// Return the latent log hazards separately. They are never fit inputs.
pub(super) fn events(
    seed: u64,
    first_county: u32,
    effect: impl Fn(u32, f64) -> f64,
) -> (MfiaDesign, Vec<f64>) {
    let mut d = super::panel();
    let mut truth = Vec::new();
    let mut key = control().seed;
    key.seed = seed;
    key.tile = 23;
    for i in 0..40 {
        for j in 0..48 {
            let index = 48 * u64::from(i) + u64::from(j);
            let unit =
                |k| ((draw_u64(&key, 32 * index + k) >> 12) as f64 + 0.5) / 4_503_599_627_370_496.;
            let slope = 0.4 * unit(0_u64);
            let (sin, cos) = det::sin_cos(std::f64::consts::TAU * unit(1));
            let site = SiteTerms {
                slope,
                slope_cos_aspect: slope * cos,
                slope_sin_aspect: slope * sin,
                water_mm_y: 1500. * unit(2) - 800.,
                eco: if unit(3) < 0.2 {
                    None
                } else if unit(3) < 0.52 {
                    super::eco("231Ec")
                } else {
                    super::eco("231Ea")
                },
            };
            let condition = ConditionTerms {
                site,
                ba_ft2_ac: 70. + 80. * unit(4),
                si_ft: 50. + 35. * unit(5),
            };
            let initial_dbh_in = 5. + 17. * unit(6);
            let pbal_ft2_ac = 65. * unit(7);
            let ln_crown_fraction = det::ln(0.15 + 0.7 * unit(11));
            let eta = -5.0
                + 0.007 * initial_dbh_in * initial_dbh_in
                + 0.028 * pbal_ft2_ac
                + effect(i, ln_crown_fraction);
            truth.push(eta);
            let event = -det::ln(unit(8)) / det::exp(eta);
            let interval = if unit(9) < 0.5 { 4 } else { 6 };
            let (time, record) = if unit(10) < 0.15 {
                (
                    1,
                    CensoringRecord::TimedRemoval {
                        removal_y: years(1),
                    },
                )
            } else if unit(10) < 0.3 {
                (interval / 2, CensoringRecord::UntimedRemoval)
            } else {
                (interval, CensoringRecord::Uncensored)
            };
            let censoring = if event < time as f64 {
                let first = event as u64;
                CensoringRecord::IntervalDetected {
                    lo_y: years(first),
                    hi_y: years(first + 1),
                }
            } else {
                record
            };
            let final_dbh_in =
                matches!(censoring, CensoringRecord::Uncensored).then_some(initial_dbh_in + 1.);
            d.stems.push(StemObservation {
                id: id(first_county + i, j),
                condition,
                remper_y: interval as f64,
                initial_dbh_in,
                final_dbh_in,
                ln_crown_fraction,
                relht: 0.4 + 0.75 * unit(12),
                pbal_ft2_ac,
                censoring,
            });
        }
    }
    d.support.missing_status = 5;
    d.support.excluded_mortality = 3;
    d.support.initial_loblolly = d.stems.len() + 8;
    (d, truth)
}

#[test]
fn mfia_independent_censoring_declared() {
    let panel = mortality_panel();
    let model = panel.fit_mortality(&control()).unwrap();
    assert!(
        matches!(model.estimand(),MortalityEstimand::IndependentCensoring{ref assumption} if !assumption.trim().is_empty())
    );
    assert_eq!((model.missing_status(), model.missing_predictors()), (5, 3));
    let sel = model.selection();
    assert_eq!(sel.path.len(), 13);
    assert_eq!(sel.held.len(), 40 * 48);
    for t in TREE_TERMS {
        assert_eq!(
            sel.path.iter().filter(|step| step.added == Some(t)).count(),
            1
        );
    }
    let terms = sel.terms();
    assert!(
        terms.contains(&Term::DiameterSquared) && terms.contains(&Term::LargerBasalArea),
        "{:?}",
        sel.path
    );
    let threshold = sel.path[sel.minimum].mean_nll;
    assert_eq!(
        sel.selected,
        sel.path
            .iter()
            .position(|s| s.mean_nll - threshold <= s.paired_county_se)
            .unwrap()
    );
    assert_eq!(model.fit().covariance.clusters, 40);
    assert_eq!(model.fit().observations, panel.mortality().len());
    assert!(model.fit().max_abs_score <= 1e-9);
    let mut totals = [0; 4];
    let mut risk_sum = 0.;
    let mut held_risk_sum = 0.;
    let mut observed = 0;
    for (row, point) in panel.mortality().iter().zip(&sel.held) {
        assert_eq!(row.id, point.id);
        let p = point.prediction;
        assert!(p > 0. && p < 1.);
        let rate = -det::ln(1. - p) / row.remper_y;
        let survival = |t: f64| det::exp(-rate * t);
        let likelihood = match row.censoring {
            CensoringRecord::Uncensored => {
                totals[0] += 1;
                survival(row.remper_y)
            }
            CensoringRecord::TimedRemoval { removal_y } => {
                totals[1] += 1;
                survival(removal_y.as_f64())
            }
            CensoringRecord::UntimedRemoval => {
                totals[2] += 1;
                survival(0.5 * row.remper_y)
            }
            CensoringRecord::IntervalDetected { lo_y, hi_y } => {
                totals[3] += 1;
                survival(lo_y.as_f64()) - survival(hi_y.as_f64())
            }
            CensoringRecord::MissingStatus => unreachable!(),
        };
        near(point.nll, -det::ln(likelihood), 1e-10);
        let tree = TreeTerms::from(row);
        let risk = model.probability(tree, ExposureYears(1.)).unwrap();
        let two = model.probability(tree, ExposureYears(2.)).unwrap();
        near(two, risk + (1. - risk) * risk, 1e-14);
        assert_eq!(model.probability(tree, ExposureYears(0.)).unwrap(), 0.);
        let eta = -5.0 + 0.007 * tree.dbh_in * tree.dbh_in + 0.028 * tree.pbal_ft2_ac;
        risk_sum += (risk + det::expm1(-det::exp(eta))).abs();
        held_risk_sum += (det::expm1(-rate) - det::expm1(-det::exp(eta))).abs();
        observed += 1;
    }
    assert!(totals.into_iter().all(|count| count > 40));
    assert!(risk_sum / f64::from(observed) < 0.025);
    let held_mae = held_risk_sum / f64::from(observed);
    assert!(held_mae < 0.025);
    println!(
        "MFIA_MORTALITY stems={observed} survivors={} timed={} untimed={} deaths={} terms={terms:?} held_annual_probability_mae={held_mae} max_score={}",
        totals[0],
        totals[1],
        totals[2],
        totals[3],
        model.fit().max_abs_score
    );
    let mut bad = TreeTerms::from(&panel.mortality()[0]);
    for exposure in [-1., f64::NAN, f64::INFINITY] {
        assert!(model.probability(bad, ExposureYears(exposure)).is_err());
    }
    bad.pbal_ft2_ac = bad.condition.ba_ft2_ac + 1.;
    assert!(model.probability(bad, ExposureYears(1.)).is_err());
}

#[test]
fn mfia_mortality_requires_survival_and_event_support() {
    let ctl = control();
    let mut panel = mortality_panel();
    for row in &mut panel.stems {
        row.censoring = CensoringRecord::Uncensored;
    }
    assert!(matches!(
        panel.fit_mortality(&ctl),
        Err(KernelStop::Refused(_))
    ));
    for row in &mut panel.stems {
        row.censoring = CensoringRecord::IntervalDetected {
            lo_y: years(0),
            hi_y: years(1),
        };
    }
    assert!(matches!(
        panel.fit_mortality(&ctl),
        Err(KernelStop::Refused(_))
    ));
}

#[test]
fn mfia_mortality_budget_and_cancel() {
    struct Cancel;
    impl CancelProbe for Cancel {
        fn requested(&self) -> bool {
            true
        }
    }
    let mut ctl = control();
    let panel = mortality_panel();
    ctl.budget = WorkBudget::ZERO;
    assert!(matches!(
        panel.fit_mortality(&ctl),
        Err(KernelStop::BudgetExhausted { at_step: 0 })
    ));
    ctl.cancel = &Cancel;
    assert!(matches!(
        panel.fit_mortality(&ctl),
        Err(KernelStop::Cancelled { at_step: 0 })
    ));
}
