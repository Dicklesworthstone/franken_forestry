//! Regression controls for the public probability reader and the same likelihood in the fitter.
use super::*;

fn death(lo_y: Ratio, hi_y: Ratio) -> CensoringRecord {
    CensoringRecord::IntervalDetected { lo_y, hi_y }
}

fn spec(eta: f64, lo: f64, hi: f64, event: CensoringRecord) -> StemContributionSpec {
    StemContributionSpec {
        linear_pred: eta,
        at_risk_lo_y: lo,
        at_risk_hi_y: hi,
        censoring: event,
    }
}

fn probability(input: StemContributionSpec) -> f64 {
    let p = stem_likelihood_contribution(&input).unwrap().unwrap();
    assert!((0.0..=1.0).contains(&p), "out of range {p}");
    p
}

#[test]
fn rare_deaths_are_not_rounded_out_of_the_risk_set() {
    let event = death(Ratio::ZERO, Ratio::ONE);
    let p = probability(spec(-40., 0., 1., event));
    let (log_p, _, _) = eval_stem_loglik(-40., 0., 1., event).unwrap();
    // 1 - exp(-exp(-40)), evaluated at 64 decimal digits.
    let expected = 4.248_354_255_291_589e-18;
    assert!((p / expected - 1.).abs() < 1e-14, "p={p}");
    assert!((det::exp(log_p) / p - 1.).abs() < 1e-14);
}

#[test]
fn one_trillionth_year_window_uses_its_exact_rational_width() {
    let hi = Ratio::new(1_000_000_000_001, 1_000_000_000_000).unwrap();
    let event = death(Ratio::ONE, hi);
    let p = probability(spec(0., 1., hi.as_f64(), event));
    let (log_p, _, _) = eval_stem_loglik(0., 1., hi.as_f64(), event).unwrap();
    let expected = 3.678_794_411_712_584e-13;
    assert!((p / expected - 1.).abs() < 1e-14, "p={p}");
    assert!((det::exp(log_p) / expected - 1.).abs() < 1e-14);
}

#[test]
fn curvature_retains_the_leading_term_as_the_hazard_vanishes() {
    let event = death(Ratio::ZERO, Ratio::ONE);
    let (_, score, curvature) = eval_stem_loglik(-40., 0., 1., event).unwrap();
    assert_eq!(score, 1.);
    assert!((curvature / (-0.5 * det::exp(-40.)) - 1.).abs() < 1e-14);
    for eta in [-18., -10., -3., 0., 1.] {
        let f = |e| eval_stem_loglik(e, 0., 1., event).unwrap();
        let h = 1e-4;
        let (up, g_up, _) = f(eta + h);
        let (down, g_down, _) = f(eta - h);
        let (_, g, hess) = f(eta);
        assert!((g - (up - down) / (2. * h)).abs() < 1e-8);
        assert!((hess - (g_up - g_down) / (2. * h)).abs() < 1e-8);
        assert!(hess < 0.);
    }
}

#[test]
fn annual_probability_below_half_an_ulp_can_accumulate() {
    for p in [1e-17, 1e-14, 1e-10] {
        let actual = survival_for_exposure(&AnnualSurvivalSpec {
            annual_mort_prob: p,
            exposure_y: 1. / p,
        })
        .unwrap();
        let expected = ((-p).ln_1p() / p).exp();
        assert!((actual - expected).abs() < 1e-14, "p={p}, S={actual}");
    }
}

#[test]
fn cumulative_hazard_avoids_infinity_times_zero_and_midpoint_overflow() {
    let alive = CensoringRecord::Uncensored;
    assert_eq!(probability(spec(1000., 0., 0., alive)), 1.);
    assert_eq!(
        probability(spec(1000., 0., 1., death(Ratio::ZERO, Ratio::ONE))),
        1.
    );
    let tiny = probability(spec(710., 1e-310, 1e-310, alive));
    assert!((tiny - 0.977_907_741_089_279_1).abs() < 1e-13);
    let huge = probability(spec(-709., 1e308, 1e308, CensoringRecord::UntimedRemoval));
    assert!((huge - 0.296_182_117_916_516_8).abs() < 1e-13);
}

#[test]
fn observation_must_fit_inside_the_supplied_window() {
    for input in [
        spec(0., 0., 0.5, death(Ratio::ZERO, Ratio::ONE)),
        spec(0., 0.1, 1., death(Ratio::ZERO, Ratio::ONE)),
        spec(
            0.,
            0.,
            0.5,
            CensoringRecord::TimedRemoval {
                removal_y: Ratio::ONE,
            },
        ),
        spec(
            0.,
            2.,
            3.,
            CensoringRecord::TimedRemoval {
                removal_y: Ratio::ONE,
            },
        ),
    ] {
        assert_eq!(
            stem_likelihood_contribution(&input).unwrap_err().code(),
            REF_218
        );
    }
}

fn rejected(d: MortalityDesign) {
    assert!(
        matches!(fit_cloglog(&d, &indep(), &test_ctl()), Err(KernelStop::Refused(r)) if r.code()==REF_218)
    );
}

#[test]
fn edited_mortality_design_cannot_bypass_exposure_or_roster_checks() {
    for change in 0..10 {
        let mut d = estimand_panel();
        match change {
            0 => d.stems[0].at_risk_lo_y = 0.1,
            1 => d.stems[0].remper_y = 1.,
            2 => d.stems[1].at_risk_hi_y = -1.,
            3 => d.stems[1].at_risk_lo_y = f64::NAN,
            4 => d.stems[1].remper_y = f64::INFINITY,
            5 => d.stems[1].d0_obs_in = 0.,
            6 => d.stems[1].ba_ft2_ac = -1.,
            7 => {
                d.stems[1].censoring = CensoringRecord::TimedRemoval {
                    removal_y: Ratio::ONE,
                }
            }
            8 => d.stems[1].censoring = CensoringRecord::UntimedRemoval,
            _ => d.counties += 1,
        }
        rejected(d);
    }
}

#[test]
fn excluded_status_count_cannot_wrap() {
    let mut d = estimand_panel();
    d.stems[0].censoring = CensoringRecord::MissingStatus;
    d.missing_status_count = u64::MAX;
    rejected(d);
}
