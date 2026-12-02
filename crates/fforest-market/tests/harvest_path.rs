#[allow(dead_code)]
#[path = "../examples/harvest_path_probe/fixture.rs"]
mod fixture;

use fforest_claim::EvidenceClass;
use fforest_core::{
    canonical,
    ids::{ContinuationDigest, RightsBundleRef, ScenarioDrawId},
    money::{
        DayCount, DiscountBounds,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    time::{CivilDate, ForestTime},
};
use fforest_market::{
    market::NotCalibrated,
    value::{
        BareContinuation, Carry, FiniteHarvestTimingRequest, PriceTransition, RotationCash,
        RotationSchedule, TimingDecision, TimingPriceState, TimingYear, ValuationError,
        dcf::{CashPurpose, CashTag, ValueCoverage},
        land_expectation_value,
        timing::path::{
            DecisionTieBreak, FixedAgeTieBreak, HarvestAction, HarvestCashKind, HarvestDcfRequest,
            HarvestPathComparison, HarvestPathPoint, HarvestPathRequest, HarvestPolicyKind,
            evaluate_harvest_path,
        },
    },
};
use fixture::{Fixture, arc, at, fair_two_state_law, id, ratio, world};

fn frac(n: i64, d: u64) -> WideFrac {
    WideFrac::from_ratio(ratio(n, d))
}

fn replay(
    f: &Fixture,
    states: &[TimingPriceState],
    arcs: &[PriceTransition],
    years: &[TimingYear],
    path: &[HarvestPathPoint],
    decision_tie: DecisionTieBreak,
    fixed_age_tie: FixedAgeTieBreak,
) -> Result<HarvestPathComparison, ValuationError> {
    let timing = FiniteHarvestTimingRequest {
        basis: f.basis(),
        states,
        transitions: arcs,
        years,
    };
    evaluate_harvest_path(
        &HarvestPathRequest {
            timing: &timing,
            path,
            draw: ScenarioDrawId(id(82)),
            policy_available_at: f.rate.valuation_at,
            decision_tie,
            fixed_age_tie,
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
}

#[test]
fn executes_once_and_separates_realized_from_expected_gain() {
    let f = Fixture::new();
    let states = f.states(&[1000, 2000]);
    let years = f.years(&[1, 1, 1]);
    let result = replay(
        &f,
        &states,
        &fair_two_state_law(),
        &years,
        &f.path(&[0, 1, 0]),
        DecisionTieBreak::Cut,
        FixedAgeTieBreak::Latest,
    )
    .unwrap();
    assert_eq!(result.adaptive().harvest_age(), 26);
    assert_eq!(result.fixed().harvest_age(), 27);
    assert_eq!(result.adaptive().decisions().len(), 2);
    assert_eq!(
        result.adaptive().decisions()[0].action(),
        HarvestAction::Hold
    );
    assert_eq!(
        result.adaptive().decisions()[1].action(),
        HarvestAction::Cut
    );
    assert_eq!(result.adaptive().cash().len(), 1);
    assert_eq!(result.adaptive().cash()[0].at(), at(1));
    assert_eq!(result.adaptive().total_pv().fraction(), &frac(20, 1));
    assert_eq!(result.fixed().total_pv().fraction(), &frac(10, 1));
    assert_eq!(result.realized_gain().fraction(), &frac(10, 1));
    assert_eq!(result.expected_adaptive().fraction(), &frac(35, 2));
    assert_eq!(result.expected_fixed().fraction(), &frac(15, 1));
    assert_eq!(result.expected_gain().fraction(), &frac(5, 2));
    assert_eq!(result.path_probability(), &frac(1, 4));
    assert_eq!(result.available_at(), at(2));
    assert_eq!(result.calibration(), NotCalibrated);
}

#[test]
fn exhaustive_path_weighting_reproduces_bellman_and_fixed_values() {
    let f = Fixture::new();
    let states = f.states(&[1000, 2000]);
    let years = f.years(&[1, 1, 1]);
    let arcs = fair_two_state_law();
    let mut work = WorkBudget::default();
    for tie in [FixedAgeTieBreak::Earliest, FixedAgeTieBreak::Latest] {
        let mut adaptive = WideFrac::integer(0);
        let mut fixed = WideFrac::integer(0);
        let mut mass = WideFrac::integer(0);
        for a in 0..2 {
            for b in 0..2 {
                let result = replay(
                    &f,
                    &states,
                    &arcs,
                    &years,
                    &f.path(&[0, a, b]),
                    DecisionTieBreak::Cut,
                    tie,
                )
                .unwrap();
                let p = result.path_probability();
                // Independent complete-path enumeration; the expected numbers
                // also follow directly from max(current price, final mean).
                mass = mass.add(p, &mut work).unwrap();
                adaptive = adaptive
                    .add(
                        &p.mul(result.adaptive().total_pv().fraction(), &mut work)
                            .unwrap(),
                        &mut work,
                    )
                    .unwrap();
                fixed = fixed
                    .add(
                        &p.mul(result.fixed().total_pv().fraction(), &mut work)
                            .unwrap(),
                        &mut work,
                    )
                    .unwrap();
            }
        }
        assert_eq!(mass, frac(1, 1));
        assert_eq!(adaptive, frac(35, 2));
        assert_eq!(fixed, frac(15, 1));
    }
}

#[test]
fn policy_never_uses_future_realizations_and_can_lose_on_a_path() {
    let f = Fixture::new();
    let states = f.states(&[1000, 2000, 10_000]);
    let years = f.years(&[1, 1, 1]);
    let arcs: Vec<_> = (0..3)
        .flat_map(|from| [arc(from, 0, 4, 5), arc(from, 1, 1, 10), arc(from, 2, 1, 10)])
        .collect();
    // E[P_next] = 20. The age-26 tie is resolved by cutting at 20,
    // even on the path whose unseen final price will be 100.
    let low = replay(
        &f,
        &states,
        &arcs,
        &years,
        &f.path(&[0, 1, 0]),
        DecisionTieBreak::Cut,
        FixedAgeTieBreak::Latest,
    )
    .unwrap();
    let high = replay(
        &f,
        &states,
        &arcs,
        &years,
        &f.path(&[0, 1, 2]),
        DecisionTieBreak::Cut,
        FixedAgeTieBreak::Latest,
    )
    .unwrap();
    assert_eq!(low.adaptive(), high.adaptive());
    assert_eq!(high.adaptive().harvest_age(), 26);
    assert_eq!(high.fixed().harvest_age(), 27);
    assert_eq!(
        high.adaptive().decisions()[1].optimal_decision(),
        TimingDecision::Either
    );
    assert_eq!(high.realized_gain().fraction(), &frac(-80, 1));
    assert_eq!(high.expected_gain().fraction(), &frac(8, 1));
    assert_ne!(low.digest().unwrap(), high.digest().unwrap());
}

#[test]
fn ties_are_explicit_and_terminal_cut_overrides_hold_tie() {
    let f = Fixture::new();
    let states = f.states(&[1000]);
    let years = f.years(&[1, 1, 1]);
    let arcs = [arc(0, 0, 1, 1)];
    let path = f.path(&[0, 0, 0]);
    let early = replay(
        &f,
        &states,
        &arcs,
        &years,
        &path,
        DecisionTieBreak::Cut,
        FixedAgeTieBreak::Earliest,
    )
    .unwrap();
    let late = replay(
        &f,
        &states,
        &arcs,
        &years,
        &path,
        DecisionTieBreak::Hold,
        FixedAgeTieBreak::Latest,
    )
    .unwrap();
    assert_eq!(
        (early.adaptive().harvest_age(), early.fixed().harvest_age()),
        (25, 25)
    );
    assert_eq!(
        (late.adaptive().harvest_age(), late.fixed().harvest_age()),
        (27, 27)
    );
    assert_eq!(
        late.adaptive().decisions()[2].optimal_decision(),
        TimingDecision::ForcedCut
    );
    assert_eq!(early.adaptive().total_pv(), late.adaptive().total_pv());
    assert!(early.expected_gain().fraction().is_zero());
}

#[test]
fn end_of_year_carry_and_bare_mark_reconcile_to_dated_dcf() {
    let mut f = Fixture::new();
    f.rate.value = ratio(1, 20);
    f.carry = Carry::Included {
        annual: f.money(100),
    };
    f.bare = f.money(-500);
    let states = f.states(&[1000]);
    let years = f.years(&[1, 2, 3]);
    let result = replay(
        &f,
        &states,
        &[arc(0, 0, 1, 1)],
        &years,
        &f.path(&[0, 0, 0]),
        DecisionTieBreak::Cut,
        FixedAgeTieBreak::Earliest,
    )
    .unwrap();
    let outcome = result.adaptive();
    assert_eq!(outcome.harvest_age(), 27);
    assert_eq!(
        outcome
            .cash()
            .iter()
            .map(|line| (line.at(), line.kind()))
            .collect::<Vec<_>>(),
        vec![
            (at(1), HarvestCashKind::Carry),
            (at(2), HarvestCashKind::Carry),
            (at(2), HarvestCashKind::Harvest)
        ]
    );
    assert_eq!(outcome.cash()[0].amount().fraction(), &frac(-1, 1));
    assert_eq!(outcome.cash()[2].amount().fraction(), &frac(30, 1));
    assert_eq!(outcome.continuation().fraction(), &frac(-5, 1));
    assert_eq!(outcome.operating_pv().fraction(), &frac(11_180, 441));
    assert_eq!(outcome.continuation_pv().fraction(), &frac(-2000, 441));
    assert_eq!(outcome.total_pv().fraction(), &frac(9180, 441));
    let rights = [RightsBundleRef(id(83))];
    for policy in [HarvestPolicyKind::Adaptive, HarvestPolicyKind::FixedAge] {
        let export = result
            .to_dcf(
                policy,
                &HarvestDcfRequest {
                    world: world(),
                    rights: &rights,
                    continuation: ContinuationDigest(id(84)),
                    as_known_at: at(2),
                },
                &f.rounding(),
                &f.context(),
                DEFAULT_WORK_LIMIT,
            )
            .unwrap();
        assert_eq!(
            export.valuation().total().record.bounds,
            DiscountBounds::Exact(frac(9180, 441).to_bytes())
        );
        assert_eq!(export.valuation().total().amount.mantissa, 2082);
        assert!(export.quantization_delta().fraction().is_zero());
        assert_eq!(export.rounding_records().len(), 4);
        assert_eq!(export.cash().basis().cash, f.evidence.cash_basis);
        assert!(export.cash().basis().cash.per.is_some());
        assert_eq!(
            export.valuation().coverage(),
            &ValueCoverage::DeclaredRightsCovered
        );
        assert_eq!(export.terminal().amount.mantissa, -500);
        assert!(export.cash().lines().iter().all(|line| line.tag
            == CashTag::Scenario {
                draw: result.draw()
            }));
    }
}

#[test]
fn exact_lev_survives_replay_and_export_reports_its_quantization() {
    let mut f = Fixture::new();
    f.rate.value = ratio(3, 1);
    let lev = land_expectation_value(
        &RotationSchedule {
            years: 1,
            cash: vec![RotationCash {
                year: 1,
                amount: f.money(1),
            }],
            carry: Carry::Excluded,
        },
        &f.rate,
        &f.bases,
        &f.currencies,
        &f.evidence,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(lev.value().fraction(), &frac(1, 300));
    let states = f.states(&[0]);
    let years = f.years(&[0]);
    let arcs = [arc(0, 0, 1, 1)];
    let path = f.path(&[0]);
    let mut basis = f.basis();
    basis.bare = BareContinuation::Rotation(&lev);
    let timing = FiniteHarvestTimingRequest {
        basis,
        states: &states,
        transitions: &arcs,
        years: &years,
    };
    let result = evaluate_harvest_path(
        &HarvestPathRequest {
            timing: &timing,
            path: &path,
            draw: ScenarioDrawId(id(85)),
            policy_available_at: at(0),
            decision_tie: DecisionTieBreak::Hold,
            fixed_age_tie: FixedAgeTieBreak::Latest,
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(result.adaptive().total_pv().fraction(), &frac(1, 300));
    let export = result
        .to_dcf(
            HarvestPolicyKind::Adaptive,
            &HarvestDcfRequest {
                world: world(),
                rights: &[RightsBundleRef(id(83))],
                continuation: ContinuationDigest(id(84)),
                as_known_at: at(0),
            },
            &f.rounding(),
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    assert_eq!(export.terminal().amount.mantissa, 0);
    assert_eq!(export.quantization_delta().fraction(), &frac(-1, 300));
    assert_eq!(
        export.rounding_records().last().unwrap().input,
        frac(1, 300).to_bytes()
    );
    assert_eq!(result.adaptive().total_pv().fraction(), &frac(1, 300));
}

#[test]
fn immediate_cut_keeps_included_carry_explicit_without_charging_a_year() {
    let mut f = Fixture::new();
    f.carry = Carry::Included {
        annual: f.money(3500),
    };
    let result = replay(
        &f,
        &f.states(&[1000]),
        &[arc(0, 0, 1, 1)],
        &f.years(&[1]),
        &f.path(&[0]),
        DecisionTieBreak::Cut,
        FixedAgeTieBreak::Earliest,
    )
    .unwrap();
    assert_eq!(result.adaptive().total_pv().fraction(), &frac(10, 1));
    assert_eq!(result.adaptive().cash().len(), 1);
    let export = result
        .to_dcf(
            HarvestPolicyKind::Adaptive,
            &HarvestDcfRequest {
                world: world(),
                rights: &[RightsBundleRef(id(83))],
                continuation: ContinuationDigest(id(84)),
                as_known_at: at(0),
            },
            &f.rounding(),
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    let carry: Vec<_> = export
        .cash()
        .lines()
        .iter()
        .filter(|line| line.purpose == CashPurpose::Carry)
        .collect();
    assert_eq!(carry.len(), 1);
    assert_eq!(carry[0].cash.amount.mantissa, 0);
    assert_eq!(carry[0].cash.settlement_at, at(0));
    assert_eq!(export.valuation().total().amount.mantissa, 1000);
}

#[test]
fn validates_full_path_even_after_both_policies_stop() {
    let f = Fixture::new();
    let states = f.states(&[1000, 2000]);
    let years = f.years(&[1, 1, 1]);
    let arcs = [arc(0, 0, 1, 1), arc(1, 1, 1, 1)];
    let bad = f.path(&[1, 1, 0]);
    assert_eq!(
        replay(
            &f,
            &states,
            &arcs,
            &years,
            &bad,
            DecisionTieBreak::Cut,
            FixedAgeTieBreak::Earliest
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    let mut unknown = f.path(&[1, 1, 1]);
    unknown[2].state = id(200);
    assert_eq!(
        replay(
            &f,
            &states,
            &arcs,
            &years,
            &unknown,
            DecisionTieBreak::Cut,
            FixedAgeTieBreak::Earliest
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    let mut unavailable = f.path(&[1, 1, 1]);
    unavailable[2].available_at = at(2).checked_add_days(1).unwrap();
    assert_eq!(
        replay(
            &f,
            &states,
            &arcs,
            &years,
            &unavailable,
            DecisionTieBreak::Cut,
            FixedAgeTieBreak::Earliest
        )
        .unwrap_err()
        .code()
        .0,
        108
    );
    assert_eq!(
        replay(
            &f,
            &states,
            &arcs,
            &years,
            &f.path(&[1, 1]),
            DecisionTieBreak::Cut,
            FixedAgeTieBreak::Earliest
        )
        .unwrap_err()
        .code()
        .0,
        110
    );
}

#[test]
fn annual_dates_follow_the_declared_day_count_across_leap_years() {
    let mut f = Fixture::new();
    let dates: Vec<_> = [2023, 2024, 2025]
        .into_iter()
        .map(|year| ForestTime::from_civil(CivilDate::new(year, 1, 1).unwrap(), 0).unwrap())
        .collect();
    f.rate.valuation_at = dates[0];
    let states = f.states(&[1000]);
    let years = f.years(&[1, 1, 1]);
    let arcs = [arc(0, 0, 1, 1)];
    let mut path = f.path(&[0, 0, 0]);
    for (point, date) in path.iter_mut().zip(dates) {
        point.at = date;
        point.available_at = date;
    }
    assert_eq!(
        replay(
            &f,
            &states,
            &arcs,
            &years,
            &path,
            DecisionTieBreak::Cut,
            FixedAgeTieBreak::Earliest
        )
        .unwrap_err()
        .code()
        .0,
        110
    );
    f.rate.day_count = DayCount::ActAct;
    let result = replay(
        &f,
        &states,
        &arcs,
        &years,
        &path,
        DecisionTieBreak::Hold,
        FixedAgeTieBreak::Latest,
    )
    .unwrap();
    assert_eq!(result.adaptive().harvest_at(), path[2].at);
    let export = result
        .to_dcf(
            HarvestPolicyKind::Adaptive,
            &HarvestDcfRequest {
                world: world(),
                rights: &[RightsBundleRef(id(83))],
                continuation: ContinuationDigest(id(84)),
                as_known_at: path[2].at,
            },
            &f.rounding(),
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    assert!(export.quantization_delta().fraction().is_zero());
}

#[test]
fn cannot_backdate_the_complete_replay_proof_or_learn_the_policy_late() {
    let f = Fixture::new();
    let states = f.states(&[1000]);
    let years = f.years(&[1, 1, 1]);
    let arcs = [arc(0, 0, 1, 1)];
    let path = f.path(&[0, 0, 0]);
    let result = replay(
        &f,
        &states,
        &arcs,
        &years,
        &path,
        DecisionTieBreak::Cut,
        FixedAgeTieBreak::Earliest,
    )
    .unwrap();
    assert_eq!(result.adaptive().harvest_at(), at(0));
    let error = result
        .to_dcf(
            HarvestPolicyKind::Adaptive,
            &HarvestDcfRequest {
                world: world(),
                rights: &[RightsBundleRef(id(83))],
                continuation: ContinuationDigest(id(84)),
                as_known_at: at(0),
            },
            &f.rounding(),
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
    assert_eq!(error.code().0, 108);
    let timing = FiniteHarvestTimingRequest {
        basis: f.basis(),
        states: &states,
        transitions: &arcs,
        years: &years,
    };
    let request = HarvestPathRequest {
        timing: &timing,
        path: &path,
        draw: ScenarioDrawId(id(82)),
        policy_available_at: at(1),
        decision_tie: DecisionTieBreak::Cut,
        fixed_age_tie: FixedAgeTieBreak::Earliest,
    };
    assert_eq!(
        evaluate_harvest_path(&request, &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        108
    );
}

#[test]
fn canonical_replay_retains_sources_and_is_stable_under_law_permutations() {
    let f = Fixture::new();
    let mut states = f.states(&[1000, 2000]);
    let mut years = f.years(&[1, 1, 1]);
    let mut arcs = fair_two_state_law();
    let mut path = f.path(&[0, 1, 0]);
    let first = replay(
        &f,
        &states,
        &arcs,
        &years,
        &path,
        DecisionTieBreak::Cut,
        FixedAgeTieBreak::Latest,
    )
    .unwrap();
    states.reverse();
    years.reverse();
    arcs.reverse();
    let second = replay(
        &f,
        &states,
        &arcs,
        &years,
        &path,
        DecisionTieBreak::Cut,
        FixedAgeTieBreak::Latest,
    )
    .unwrap();
    assert_eq!(first.p8_bytes().unwrap(), second.p8_bytes().unwrap());
    assert_eq!(
        canonical::encode(&canonical::decode(&first.p8_bytes().unwrap()).unwrap()).unwrap(),
        first.p8_bytes().unwrap()
    );
    path[2].source.reference.digest = id(120);
    path[2].source.class = EvidenceClass::Derived;
    let changed = replay(
        &f,
        &states,
        &arcs,
        &years,
        &path,
        DecisionTieBreak::Cut,
        FixedAgeTieBreak::Latest,
    )
    .unwrap();
    assert_ne!(first.inputs(), changed.inputs());
    assert_eq!(changed.evidence(), &EvidenceClass::Assumed);
}

#[test]
fn explicit_resource_limits_refuse_without_partial_output() {
    let f = Fixture::new();
    let states = f.states(&[1000]);
    let years = f.years(&[1]);
    let arcs = [arc(0, 0, 1, 1)];
    let path = f.path(&[0]);
    let timing = FiniteHarvestTimingRequest {
        basis: f.basis(),
        states: &states,
        transitions: &arcs,
        years: &years,
    };
    let request = HarvestPathRequest {
        timing: &timing,
        path: &path,
        draw: ScenarioDrawId(id(82)),
        policy_available_at: at(0),
        decision_tie: DecisionTieBreak::Cut,
        fixed_age_tie: FixedAgeTieBreak::Earliest,
    };
    assert_eq!(
        evaluate_harvest_path(&request, &f.context(), 1)
            .unwrap_err()
            .code()
            .0,
        242
    );
    let result = evaluate_harvest_path(&request, &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert!(result.work_used() <= DEFAULT_WORK_LIMIT);
    assert_eq!(
        result
            .to_dcf(
                HarvestPolicyKind::Adaptive,
                &HarvestDcfRequest {
                    world: world(),
                    rights: &[RightsBundleRef(id(83))],
                    continuation: ContinuationDigest(id(84)),
                    as_known_at: at(0),
                },
                &f.rounding(),
                &f.context(),
                1
            )
            .unwrap_err()
            .code()
            .0,
        242
    );
}
