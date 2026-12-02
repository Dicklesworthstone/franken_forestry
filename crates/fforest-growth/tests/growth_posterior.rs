#[path = "../examples/growth_posterior_probe/fixture.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{Fips, MemberId},
    kernelctl::{CancelProbe, DeterminismClass, KernelCtl, KernelStop},
    units::{EvidenceClass, Ratio},
};
use fforest_growth::inventory::posterior::*;
use fixture::*;
use std::cell::Cell;

fn posterior(r: &PosteriorRequest) -> SuppliedPosterior {
    update_supplied_posterior(&control(), r).unwrap()
}
fn close(a: f64, b: f64, eps: f64) {
    assert!((a - b).abs() <= eps, "{a} vs {b}");
}

#[test]
fn plan_logsumexp_known_answer_preserves_all_three_components() {
    let mut r = request();
    r.conditions[0].scores[0].likelihood = ConditionLikelihood::Finite {
        growth: -3.,
        mortality: -5.,
        ingrowth: -2.,
    };
    r.conditions[0].scores[1].likelihood = ConditionLikelihood::Finite {
        growth: -6.,
        mortality: -2.,
        ingrowth: -4.,
    };
    let p = posterior(&r);
    close(p.members()[0].weight, 0.8807970779778823, 2e-15);
    close(p.members()[1].weight, 0.11920292202211769, 2e-15);
    assert_eq!(p.members()[0].summed_log_likelihood, Some(-10.));
    assert_eq!(p.members()[1].summed_log_likelihood, Some(-12.));
    assert_eq!(p.used_conditions(), 1);
    assert!(!p.prior_only());
}

#[test]
fn plan_analytic_mixture_interval_known_answer() {
    let p = posterior(&request());
    let x = p.predict(&control(), &prediction()).unwrap();
    // Independently frozen with Python math.erfc and 200 CDF bisections.
    close(x.lower().point, -1.2084182371700538, 2e-12);
    close(x.upper().point, 1.8060167707201171, 2e-12);
    close(x.mean_ft3_ac_y(), 0.23840584404423537, 2e-15);
    assert_eq!(x.lower().probability, Ratio::new(1, 10).unwrap());
    assert_eq!(x.upper().probability, Ratio::new(9, 10).unwrap());
    assert!(x.lower().lo <= x.lower().point && x.lower().point <= x.lower().hi);
    assert_eq!(x.contract(), &contract());
    assert_eq!(x.county(), &county());
    assert_eq!(x.from(), at(30));
    assert_eq!(x.through(), at(395));
}

#[test]
fn common_large_log_offsets_neither_underflow_nor_erase_priors() {
    let expected = posterior(&request());
    let mut r = request();
    r.conditions = vec![condition(50, -1010., -1012.)];
    let shifted = posterior(&r);
    close(
        shifted.members()[0].weight,
        expected.members()[0].weight,
        1e-15,
    );
    r.members[0].prior = Ratio::new(9, 10).unwrap();
    r.members[1].prior = Ratio::new(1, 10).unwrap();
    r.conditions = vec![condition(50, -1e300, -1e300)];
    let huge = posterior(&r);
    assert_eq!(huge.members()[0].weight, 0.9);
    assert_eq!(huge.members()[1].weight, 0.1);
}

#[test]
fn genuine_zero_likelihood_is_not_a_missing_score() {
    let mut r = request();
    r.conditions[0].scores[0].likelihood = ConditionLikelihood::Impossible;
    let p = posterior(&r);
    assert_eq!(p.members()[0].weight, 0.);
    assert_eq!(p.members()[0].summed_log_likelihood, None);
    assert_eq!(p.members()[1].weight, 1.);
    assert_eq!(p.used_conditions(), 1);
    r.conditions[0].scores[1].likelihood = ConditionLikelihood::Impossible;
    assert!(matches!(
        update_supplied_posterior(&control(), &r),
        Err(PosteriorError::ZeroPredictiveEvidence)
    ));
}

#[test]
fn zero_prior_remains_zero_and_does_not_choose_the_logsumexp_shift() {
    let mut r = request();
    r.members[0].prior = Ratio::ZERO;
    r.members[1].prior = Ratio::ONE;
    r.conditions = vec![condition(50, 1000., -1000.)];
    let p = posterior(&r);
    assert_eq!(p.members()[0].weight, 0.);
    assert_eq!(p.members()[1].weight, 1.);
    let mut x = prediction();
    x.members[0].mean_ft3_ac_y = f64::MAX / 2.;
    x.members[0].residual_sd_ft3_ac_y = f64::MAX / 20.;
    let y = p.predict(&control(), &x).unwrap();
    close(y.mean_ft3_ac_y(), 2., 1e-15);
    close(y.lower().point, 2. - 1.2815515655446004, 2e-12);
}

#[test]
fn complete_common_support_excludes_a_row_for_every_member() {
    let expected = posterior(&request());
    let mut r = request();
    let mut missing = condition(51, 2000., -2000.);
    missing.county = Fips::new("48003").unwrap();
    missing.scores[1].likelihood =
        ConditionLikelihood::Unsupported(UnsupportedReason::UnknownEcoUnit);
    r.conditions.push(missing);
    let p = posterior(&r);
    assert_eq!(p.members(), expected.members());
    assert_eq!(p.common_support_excluded(), 1);
    assert_eq!(p.counties(), &[county()]);
    assert!(
        matches!(&p.rows()[1].disposition, ConditionDisposition::CommonSupportExcluded(x)
        if x == &vec![(MemberId::new("member-b").unwrap(), UnsupportedReason::UnknownEcoUnit)])
    );
    let mut query = prediction();
    query.county = Fips::new("48003").unwrap();
    assert!(matches!(
        p.predict(&control(), &query),
        Err(PosteriorError::UnsupportedCounty(_))
    ));
}

#[test]
fn cutting_and_removed_stems_exclude_whole_conditions() {
    let expected = posterior(&request());
    let mut r = request();
    let mut removed = condition(51, 1000., -1000.);
    removed.has_removed_stem = true;
    let mut cutting = condition(52, -1000., 1000.);
    cutting.treatment_codes = [0, 10, 0];
    r.conditions.extend([removed, cutting]);
    let p = posterior(&r);
    assert_eq!(p.members(), expected.members());
    assert_eq!(p.used_conditions(), 1);
    assert_eq!(p.cut_excluded(), 2);
    assert!(
        p.rows()[1..]
            .iter()
            .all(|r| r.disposition == ConditionDisposition::CutExcluded)
    );
}

#[test]
fn holdout_lineage_cannot_hide_in_cut_or_unsupported_conditions() {
    for cut in [false, true] {
        let mut r = request();
        r.conditions[0].has_removed_stem = cut;
        r.conditions[0].scores[0].likelihood =
            ConditionLikelihood::Unsupported(UnsupportedReason::MissingCrosswalk);
        r.holdout_lineages.push(r.conditions[0].lineage);
        let err = update_supplied_posterior(&control(), &r).unwrap_err();
        assert_eq!(err.code().unwrap().0, 717);
    }
}

#[test]
fn prior_only_has_no_invented_predictive_support() {
    let mut r = request();
    r.conditions[0].has_removed_stem = true;
    let p = posterior(&r);
    assert!(p.prior_only());
    assert_eq!(p.log_normalizer(), 0.);
    assert!(p.counties().is_empty());
    assert_eq!(p.members()[0].weight, 0.5);
    assert_eq!(p.members()[1].weight, 0.5);
    assert!(matches!(
        p.predict(&control(), &prediction()),
        Err(PosteriorError::UnsupportedCounty(_))
    ));
}

#[test]
fn full_member_rosters_and_exact_prior_normalization_are_required() {
    let mut cases = Vec::new();
    let mut r = request();
    r.members[0].prior = Ratio::ONE;
    cases.push(r);
    let mut r = request();
    r.members[0].prior = Ratio::new(-1, 2).unwrap();
    cases.push(r);
    let mut r = request();
    r.members.push(r.members[0].clone());
    cases.push(r);
    let mut r = request();
    r.conditions[0].scores.pop();
    cases.push(r);
    let mut r = request();
    r.conditions[0].scores[0] = r.conditions[0].scores[1].clone();
    cases.push(r);
    let mut r = request();
    r.members.clear();
    cases.push(r);
    for r in cases {
        assert!(update_supplied_posterior(&control(), &r).is_err());
    }
}

#[test]
fn duplicate_pair_ids_lineages_and_county_metadata_cannot_double_count() {
    let mut duplicate = request();
    duplicate.conditions.push(duplicate.conditions[0].clone());
    assert!(matches!(
        update_supplied_posterior(&control(), &duplicate),
        Err(PosteriorError::DuplicateCondition)
    ));
    for alteration in 0..4 {
        let mut r = request();
        let mut other = r.conditions[0].clone();
        other.condition = 2;
        match alteration {
            0 => other.lineage = id(151),
            1 => other.county = Fips::new("48003").unwrap(),
            2 => other.observed_from = at(1),
            _ => other.pair = id(51),
        }
        r.conditions.push(other);
        assert!(matches!(
            update_supplied_posterior(&control(), &r),
            Err(PosteriorError::PairMetadataMismatch)
        ));
    }
}

#[test]
fn source_availability_and_dependency_chronology_are_checked_before_filtering() {
    for kind in 0..7 {
        let mut r = request();
        r.conditions[0].has_removed_stem = true;
        match kind {
            0 => r.training_cut.available_at = at(21),
            1 => r.holdout_manifest.available_at = at(21),
            2 => r.members[0].model.available_at = at(21),
            3 => r.conditions[0].scores[0].source.available_at = at(21),
            4 => r.conditions[0].available_at = at(11),
            5 => r.conditions[0].scores[0].source.available_at = at(9),
            _ => r.conditions[0].observed_through = at(9),
        }
        assert!(
            update_supplied_posterior(&control(), &r).is_err(),
            "case {kind}"
        );
    }
}

#[test]
fn likelihood_contract_and_exact_model_identity_cannot_mix() {
    for field in 0..4 {
        let mut r = request();
        match field {
            0 => r.members[0].contract.population = id(99),
            1 => r.conditions[0].scores[0].contract.likelihood_definition = id(99),
            2 => r.conditions[0].scores[0].contract.volume_edition = id(99),
            _ => r.conditions[0].scores[0].model = id(99),
        }
        assert!(update_supplied_posterior(&control(), &r).is_err());
    }
}

#[test]
fn invalid_scores_refuse_even_when_their_condition_is_excluded() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut r = request();
        r.conditions[0].has_removed_stem = true;
        r.conditions[0].scores[0].likelihood = ConditionLikelihood::Finite {
            growth: x,
            mortality: 0.,
            ingrowth: 0.,
        };
        assert!(update_supplied_posterior(&control(), &r).is_err());
    }
    let mut r = request();
    r.conditions = vec![condition(50, -1e308, -1e308), condition(51, -1e308, -1e308)];
    assert!(matches!(
        update_supplied_posterior(&control(), &r),
        Err(PosteriorError::Numerical(_))
    ));
}

#[test]
fn predictive_sources_roster_support_time_and_coordinate_are_frozen() {
    let p = posterior(&request());
    for field in 0..12 {
        let mut x = prediction();
        match field {
            0 => x.members[0].model = id(99),
            1 => x.members[0].training_cut = id(99),
            2 => x.members[0].contract.volume_edition = id(99),
            3 => x.members[0].county = Fips::new("48003").unwrap(),
            4 => x.members[0].from = at(31),
            5 => x.members[0].through = at(396),
            6 => x.members[0].source.available_at = at(21),
            7 => x.members[0].inflation_source.available_at = at(21),
            8 => x.members[0].source.available_at = at(10),
            9 => {
                x.members.pop();
            }
            10 => x.members[0] = x.members[1].clone(),
            _ => x.from = at(19),
        }
        assert!(p.predict(&control(), &x).is_err(), "case {field}");
    }
    let mut x = prediction();
    let mut ctl = control();
    x.as_of = at(19);
    ctl.now = at(19);
    assert!(matches!(
        p.predict(&ctl, &x),
        Err(PosteriorError::FutureEvidence(_))
    ));
}

#[test]
fn predictive_scales_are_admitted_before_any_zero_weight_shortcut() {
    let mut r = request();
    r.members[0].prior = Ratio::ZERO;
    r.members[1].prior = Ratio::ONE;
    let p = posterior(&r);
    for field in 0..8 {
        let mut x = prediction();
        match field {
            0 => x.members[0].mean_ft3_ac_y = f64::NAN,
            1 => x.members[0].residual_sd_ft3_ac_y = 0.,
            2 => x.members[0].residual_sd_ft3_ac_y = -1.,
            3 => x.members[0].inflation = 0.,
            4 => x.members[0].inflation = f64::INFINITY,
            5 => {
                x.members[0].residual_sd_ft3_ac_y = f64::MAX;
                x.members[0].inflation = 2.;
            }
            6 => {
                x.members[0].residual_sd_ft3_ac_y = f64::from_bits(1);
                x.members[0].inflation = f64::MIN_POSITIVE;
            }
            _ => {
                x.members[1].mean_ft3_ac_y = f64::MAX;
                x.members[1].residual_sd_ft3_ac_y = f64::MAX / 2.;
            }
        }
        assert!(p.predict(&control(), &x).is_err(), "case {field}");
    }
}

#[test]
fn equal_member_forecasts_reduce_to_one_inflated_normal() {
    let p = posterior(&request());
    let mut x = prediction();
    for member in &mut x.members {
        member.mean_ft3_ac_y = 5.;
        member.residual_sd_ft3_ac_y = 2.;
        member.inflation = 3.;
    }
    let y = p.predict(&control(), &x).unwrap();
    close(y.mean_ft3_ac_y(), 5., 1e-14);
    close(y.lower().point, 5. - 6. * 1.2815515655446004, 2e-11);
    close(y.upper().point, 5. + 6. * 1.2815515655446004, 2e-11);
    assert!(y.lower().point < 0.); // Negative net annual volume is not clipped.
}

#[test]
fn separated_mixture_quantiles_are_not_averaged_component_quantiles() {
    let mut r = request();
    r.conditions = vec![condition(50, 0., 0.)];
    let p = posterior(&r);
    let mut x = prediction();
    x.members[1].mean_ft3_ac_y = 10.;
    let y = p.predict(&control(), &x).unwrap();
    close(y.mean_ft3_ac_y(), 5., 1e-15);
    close(y.lower().point, -0.8416212335729143, 2e-11);
    close(y.upper().point, 10.841621233572914, 2e-11);
}

#[test]
fn canonical_receipts_are_order_independent_and_source_sensitive() {
    let mut r = request();
    r.conditions.push(condition(51, -1., -2.));
    let a = posterior(&r);
    r.members.reverse();
    r.conditions.reverse();
    r.holdout_lineages.reverse();
    for row in &mut r.conditions {
        row.scores.reverse();
    }
    let b = posterior(&r);
    assert_eq!(a, b);
    assert_eq!(
        canonical::encode(&canonical::decode(a.p8_bytes()).unwrap()).unwrap(),
        a.p8_bytes()
    );
    let x = prediction();
    let c = a.predict(&control(), &x).unwrap();
    let mut x = x;
    x.members.reverse();
    let d = b.predict(&control(), &x).unwrap();
    assert_eq!(c, d);
    assert_eq!(
        canonical::encode(&canonical::decode(c.p8_bytes()).unwrap()).unwrap(),
        c.p8_bytes()
    );
    r.conditions[0].scores[0].source.reference = id(99);
    assert_ne!(posterior(&r).digest(), a.digest());
    x.members[0].inflation_source.reference = id(99);
    assert_ne!(a.predict(&control(), &x).unwrap().digest(), c.digest());
}

#[test]
fn evidence_is_capped_and_every_selection_source_can_weaken_it() {
    let mut r = request();
    r.training_cut.evidence = EvidenceClass::Measured;
    r.holdout_manifest.evidence = EvidenceClass::Measured;
    for m in &mut r.members {
        m.model.evidence = EvidenceClass::Measured;
    }
    for s in &mut r.conditions[0].scores {
        s.source.evidence = EvidenceClass::Measured;
    }
    assert_eq!(
        posterior(&r).evidence(),
        &EvidenceClass::ModelledUncalibrated
    );
    let mut excluded = condition(51, 1000., -1000.);
    excluded.has_removed_stem = true;
    r.conditions.push(excluded);
    assert_eq!(posterior(&r).evidence(), &EvidenceClass::Assumed);
    r.holdout_manifest.evidence = EvidenceClass::Assertion;
    assert_eq!(posterior(&r).evidence(), &EvidenceClass::Assertion);
    let p = posterior(&request());
    let mut x = prediction();
    x.members[0].inflation_source.evidence = EvidenceClass::Assertion;
    assert_eq!(
        p.predict(&control(), &x).unwrap().evidence(),
        &EvidenceClass::Assertion
    );
}

#[test]
fn logical_budgets_are_not_restarted_for_substeps() {
    let r = request();
    let p = posterior(&r);
    let mut ctl = control();
    ctl.budget.solver_iters = p.charged_solver_iters() - 1;
    assert!(matches!(
        update_supplied_posterior(&ctl, &r),
        Err(PosteriorError::Stopped(KernelStop::BudgetExhausted { .. }))
    ));
    ctl.budget.solver_iters += 1;
    assert_eq!(update_supplied_posterior(&ctl, &r).unwrap(), p);
    let x = prediction();
    let y = p.predict(&control(), &x).unwrap();
    ctl.budget.solver_iters = y.charged_solver_iters() - 1;
    assert!(matches!(
        p.predict(&ctl, &x),
        Err(PosteriorError::Stopped(KernelStop::BudgetExhausted { .. }))
    ));
    ctl.budget.solver_iters += 1;
    assert_eq!(p.predict(&ctl, &x).unwrap(), y);
}

struct CancelAt {
    at: usize,
    calls: Cell<usize>,
}
impl CancelProbe for CancelAt {
    fn requested(&self) -> bool {
        let n = self.calls.get() + 1;
        self.calls.set(n);
        n >= self.at
    }
}

#[test]
fn cancellation_at_admission_work_and_final_publication_returns_no_record() {
    let count = CancelAt {
        at: usize::MAX,
        calls: Cell::new(0),
    };
    let ctl = KernelCtl {
        cancel: &count,
        ..control()
    };
    let r = request();
    let p = update_supplied_posterior(&ctl, &r).unwrap();
    for at in 1..=count.calls.get() {
        let stop = CancelAt {
            at,
            calls: Cell::new(0),
        };
        let ctl = KernelCtl {
            cancel: &stop,
            ..control()
        };
        assert!(matches!(
            update_supplied_posterior(&ctl, &r),
            Err(PosteriorError::Stopped(KernelStop::Cancelled { .. }))
        ));
    }
    let count = CancelAt {
        at: usize::MAX,
        calls: Cell::new(0),
    };
    let ctl = KernelCtl {
        cancel: &count,
        ..control()
    };
    p.predict(&ctl, &prediction()).unwrap();
    for at in [1, 10, count.calls.get() / 2, count.calls.get()] {
        let stop = CancelAt {
            at,
            calls: Cell::new(0),
        };
        let ctl = KernelCtl {
            cancel: &stop,
            ..control()
        };
        assert!(matches!(
            p.predict(&ctl, &prediction()),
            Err(PosteriorError::Stopped(KernelStop::Cancelled { .. }))
        ));
    }
}

#[test]
fn subnormal_prediction_scales_keep_quantile_points_inside_their_brackets() {
    let p = posterior(&request());
    for mu in [0., f64::from_bits(2), -f64::from_bits(2)] {
        let mut x = prediction();
        for m in &mut x.members {
            m.mean_ft3_ac_y = mu;
            m.residual_sd_ft3_ac_y = f64::from_bits(1);
        }
        let y = p.predict(&control(), &x).unwrap();
        for q in [y.lower(), y.upper()] {
            assert!(q.lo <= q.point && q.point <= q.hi, "{q:?}");
        }
        assert!(y.lower().point <= y.upper().point);
    }
}

#[test]
fn schema_limits_and_numerical_determinism_are_explicit() {
    let r = request();
    let mut ctl = control();
    ctl.determinism = DeterminismClass::Exact;
    assert!(matches!(
        update_supplied_posterior(&ctl, &r),
        Err(PosteriorError::UnsupportedDeterminism)
    ));
    ctl.determinism = DeterminismClass::DeterministicPerIsa;
    assert_eq!(update_supplied_posterior(&ctl, &r).unwrap(), posterior(&r));
    for field in 0..5 {
        let mut r = request();
        match field {
            0 => r.limits.max_members = 1,
            1 => r.limits.max_conditions = 0,
            2 => r.limits.max_scores = 1,
            3 => r.limits.max_holdout_lineages = 1,
            _ => r.limits.max_members = 65,
        }
        assert!(matches!(
            update_supplied_posterior(&control(), &r),
            Err(PosteriorError::Limit(_))
        ));
    }
}
