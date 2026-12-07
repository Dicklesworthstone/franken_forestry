#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::Digest32,
    kernelctl::{CancelProbe, DeterminismClass},
    money::{DatedCash, discount::discount, wide::DEFAULT_WORK_LIMIT},
    units::Ratio,
};
use fforest_gym::score::{
    continuation::*,
    episode::{OperatingCashEndpoint, OperatingCashRequest},
    terminal::*,
};
use fforest_market::value::dcf::CarryTreatment;
use fixture::{Run, at, control, evidence, id};
use std::cell::Cell;

fn frozen(run: &Run, review: bool, cost: Option<i128>) -> FrozenEpisodeValuation {
    frozen_for_species(run, review, cost, vec![131])
}
fn frozen_for_species(
    run: &Run,
    review: bool,
    cost: Option<i128>,
    species: Vec<u16>,
) -> FrozenEpisodeValuation {
    let context = run.steps[0].growth().stands()[0].opening().context.clone();
    let mut ctl = control();
    ctl.now = at(2029);
    let spec = ContinuationSpec {
        header: ContinuationHeader {
            source: evidence(91),
            context: stand_continuation_context(&context, &species).unwrap(),
            known_at: at(2029),
            rate: run.endpoint.rate.clone(),
            unit: run.endpoint.basis.unit.clone(),
            scale: run.endpoint.rounding.scale,
            basis: run.endpoint.basis.money,
            carry: CarryTreatment::Included,
        },
        axes: vec![
            ContinuationAxis {
                kind: AxisKind::ManagementAgeYears,
                knots: [0, 32, 40].map(|n| Ratio::new(n, 1).unwrap()).to_vec(),
                direction: AxisDirection::Increasing,
            },
            ContinuationAxis {
                kind: AxisKind::TreesPerAcre,
                knots: [0, 81, 500].map(|n| Ratio::new(n, 1).unwrap()).to_vec(),
                direction: AxisDirection::Increasing,
            },
        ],
        // An explicitly synthetic model: total cents = age * TPA * 100.
        // Exact corners/interpolant are known here, not fitted forestry data.
        corners: [0, 32, 40]
            .into_iter()
            .flat_map(|age| [0, 81, 500].map(|stock| run.market.money(age * stock * 100)))
            .collect(),
        corner_kind: CornerKind::Exact,
        separable: true,
    };
    let error = run.market.money(0);
    let review = review.then(|| ReviewedContinuationError {
        statement: spec.error_statement(&error).unwrap(),
        artifact: id(92),
        max_abs_error: error,
    });
    let table = FrozenContinuation::new(
        &ctl,
        spec,
        review,
        &run.market.bases,
        &run.market.currencies,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    FrozenEpisodeValuation::new(
        &ctl,
        run.endpoint.clone(),
        CarryTreatment::Included,
        vec![StandContinuation {
            list: context.list.clone(),
            physical_context: context,
            supported_species: species,
            rights: run.endpoint.rights.clone(),
            table,
            regeneration_cost: cost.map(|amount| FrozenRegenerationCost {
                amount: run.market.money(amount),
                source: evidence(93),
                known_at: at(2029),
            }),
        }],
        evidence(94),
        at(2029),
        &run.market.bases,
        &run.market.currencies,
    )
    .unwrap()
}
fn evaluate(
    run: &Run,
    frozen: &FrozenEpisodeValuation,
) -> Result<EpisodeValueReport, TerminalError> {
    run.with_request(|request| {
        evaluate_episode_value(
            &control(),
            request,
            frozen,
            &run.market.bases,
            &run.market.currencies,
            &run.market.units,
            DEFAULT_WORK_LIMIT,
        )
    })
}

#[test]
fn actual_terminal_age_and_stock_complete_a_hold_episode_known_answer() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let frozen = frozen(&run, true, Some(200_000));
    let before = run.environment.checkpoint().unwrap().digest();
    let report = evaluate(&run, &frozen).unwrap();
    assert!(report.incomplete().is_empty());
    assert_eq!(
        report.operating().operating_enclosure().lower.mantissa,
        -70_000
    );
    assert_eq!(
        report.mark_pv().unwrap().enclosure().lower.mantissa,
        259_200
    );
    assert_eq!(
        report.mark_pv().unwrap().enclosure().upper.mantissa,
        259_200
    );
    assert_eq!(report.known_liability_pv().upper.mantissa, 0);
    assert_eq!(report.total().unwrap().enclosure().lower.mantissa, 189_200);
    assert_eq!(report.total().unwrap().enclosure().upper.mantissa, 189_200);
    let query = report.stands()[0].query.as_ref().unwrap().query();
    assert_eq!(query.at, run.environment.boundary().at);
    assert_eq!(
        query.values,
        vec![
            (AxisKind::ManagementAgeYears, Ratio::new(32, 1).unwrap()),
            (AxisKind::TreesPerAcre, Ratio::new(81, 1).unwrap()),
        ]
    );
    assert_ne!(query.handoff, Digest32::default());
    assert_ne!(
        report.coordinate().valuation_rule,
        report.operating().coordinate().valuation_rule
    );
    assert_eq!(run.environment.checkpoint().unwrap().digest(), before);
    canonical::decode(report.p8_bytes()).unwrap();
    assert_eq!(report.digest(), evaluate(&run, &frozen).unwrap().digest());
}

#[test]
fn continuation_and_cash_are_discounted_at_actual_dates_before_one_total_rounding() {
    let run = Run::new(false, false, 61, Ratio::new(1, 20).unwrap());
    let frozen = frozen(&run, true, None);
    let report = evaluate(&run, &frozen).unwrap();
    let expected = discount(
        &[
            DatedCash {
                amount: run.market.money(-35_000),
                settlement_at: at(2030),
            },
            DatedCash {
                amount: run.market.money(-35_000),
                settlement_at: at(2031),
            },
            DatedCash {
                amount: run.market.money(259_200),
                settlement_at: at(2031),
            },
        ],
        &run.endpoint.rate,
        &run.market.bases,
        &run.market.currencies,
        Some(&run.endpoint.rounding),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(
        report.total().unwrap().lower_proof().amount,
        expected.amount
    );
    assert_eq!(
        report.total().unwrap().lower_proof().record.bounds,
        expected.record.bounds
    );
    assert!(report.total().unwrap().enclosure().lower.mantissa <= expected.amount.mantissa);
    assert!(report.total().unwrap().enclosure().upper.mantissa >= expected.amount.mantissa);
}

#[test]
fn unsold_cut_timber_prevents_turning_a_forest_mark_into_total_owner_value() {
    let run = Run::new(true, true, 61, Ratio::ZERO);
    let report = evaluate(&run, &frozen(&run, true, Some(200_000))).unwrap();
    assert!(report.mark_pv().is_some());
    assert!(report.total().is_none());
    assert!(
        report
            .incomplete()
            .contains(&IncompleteValue::UnsoldWood { lots: 1 })
    );
    assert!(report.obligations().iter().all(|r| !r.outstanding));
    assert!(matches!(
        report.obligations()[0].accounting,
        RegenerationAccounting::InOperatingCash { .. }
    ));
    // The actual $2,000 planting act is already in operating cash. A frozen
    // provision does not charge it again merely because its history remains.
    assert_eq!(report.known_liability_pv().upper.mantissa, 0);
    assert_eq!(
        report.operating().operating_enclosure().lower.mantissa,
        15_230_000
    );
    let actual = report.stands()[0].query.as_ref().unwrap().query();
    assert_eq!(actual.values[0].1, Ratio::new(2, 1).unwrap());
    assert_eq!(
        actual.values[1].1.as_f64(),
        report.operating().terminal_inventory().stands[0].trees_per_acre
    );
}

#[test]
fn unpaid_invoice_is_still_an_unvalued_asset_after_forest_appraisal() {
    let run = Run::new(true, false, 61, Ratio::ZERO);
    let report = evaluate(&run, &frozen(&run, true, None)).unwrap();
    assert!(report.total().is_none());
    assert!(
        report
            .incomplete()
            .contains(&IncompleteValue::Receivables { invoices: 1 })
    );
    assert_eq!(
        report.operating().operating_enclosure().lower.mantissa,
        -770_000
    );
}

#[test]
fn missing_true_continuation_error_witness_cannot_become_a_zero_mark() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let report = evaluate(&run, &frozen(&run, false, None)).unwrap();
    assert!(report.total().is_none());
    assert!(report.mark_pv().is_none());
    assert_eq!(
        report.stands()[0].query.as_ref().unwrap().fallback(),
        Some(&FallbackReason::MissingErrorWitness)
    );
    assert!(matches!(
        report.incomplete()[0],
        IncompleteValue::Continuation { .. }
    ));
}

#[test]
fn a_due_at_horizon_planting_duty_is_charged_once_and_stays_legally_outstanding() {
    let run = Run::with_regeneration(true, true, 61, Ratio::ZERO, false, 730);
    let report = evaluate(&run, &frozen(&run, true, Some(200_000))).unwrap();
    assert_eq!(report.obligations().len(), 1);
    assert!(report.obligations()[0].outstanding);
    match &report.obligations()[0].accounting {
        RegenerationAccounting::Carried { provision } => {
            assert_eq!(report.provisions().len(), 1);
            assert_eq!(*provision, report.provisions()[0].id);
            assert_eq!(report.provisions()[0].due_at, at(2031));
            assert_eq!(report.provisions()[0].amount.mantissa, 200_000);
        }
        other => panic!("expected carried duty, got {other:?}"),
    }
    assert_eq!(report.known_liability_pv().lower.mantissa, 200_000);
    assert_eq!(report.known_liability_pv().upper.mantissa, 200_000);
    // No planting act occurred, hence no $2,000 planting operating expense.
    assert_eq!(
        report.operating().operating_enclosure().lower.mantissa,
        15_430_000
    );
}

#[test]
fn future_regeneration_is_discounted_from_its_due_date_not_blindly_from_horizon() {
    let run = Run::with_regeneration(true, true, 61, Ratio::new(1, 20).unwrap(), false, 1095);
    let report = evaluate(&run, &frozen(&run, true, Some(200_000))).unwrap();
    let expected = discount(
        &[DatedCash {
            amount: run.market.money(200_000),
            settlement_at: at(2029).checked_add_days(1095).unwrap(),
        }],
        &run.endpoint.rate,
        &run.market.bases,
        &run.market.currencies,
        Some(&run.endpoint.rounding),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let bounds = report.known_liability_pv();
    assert!(bounds.lower.mantissa <= expected.amount.mantissa);
    assert!(bounds.upper.mantissa >= expected.amount.mantissa);
    assert_eq!(bounds.lower.mantissa, 172_767);
    assert_eq!(bounds.upper.mantissa, 172_768);
}

#[test]
fn missing_future_planting_cost_is_explicit_and_prevents_total_scoring() {
    let run = Run::with_regeneration(true, true, 61, Ratio::ZERO, false, 1095);
    let report = evaluate(&run, &frozen(&run, true, None)).unwrap();
    assert!(report.total().is_none());
    assert!(report.obligations()[0].outstanding);
    assert!(matches!(
        report.obligations()[0].accounting,
        RegenerationAccounting::MissingCost { .. }
    ));
    assert!(
        report
            .incomplete()
            .iter()
            .any(|r| matches!(r, IncompleteValue::MissingRegenerationCost { .. }))
    );
}

#[test]
fn a_foreign_money_endpoint_cannot_relabel_a_frozen_model() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let frozen = frozen(&run, true, None);
    run.with_request(|request| {
        let endpoint = OperatingCashEndpoint {
            source: evidence(95),
            ..run.endpoint.clone()
        };
        let changed = OperatingCashRequest {
            endpoint: &endpoint,
            ..request.clone()
        };
        let error = evaluate_episode_value(
            &control(),
            &changed,
            &frozen,
            &run.market.bases,
            &run.market.currencies,
            &run.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
        assert_eq!(error.code().0, 218);
    });
}

#[test]
fn freeze_rejects_repeated_rights_future_evidence_and_foreign_physical_context() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let original = frozen(&run, true, None);
    let mut ctl = control();
    ctl.now = at(2029);
    for case in 0..3 {
        let mut stands = original.stands().to_vec();
        let known_at = if case == 1 { at(2030) } else { at(2029) };
        if case == 0 {
            let right = stands[0].rights[0];
            stands[0].rights.push(right);
        }
        if case == 2 {
            stands[0].physical_context.landbase.0 = id(99);
        }
        let error = FrozenEpisodeValuation::new(
            &ctl,
            run.endpoint.clone(),
            CarryTreatment::Included,
            stands,
            evidence(94),
            known_at,
            &run.market.bases,
            &run.market.currencies,
        )
        .unwrap_err();
        assert_eq!(error.code().0, if case == 1 { 108 } else { 218 });
    }
}

#[test]
fn terminal_live_species_must_be_covered_by_the_reviewed_table() {
    let run = Run::new(true, true, 61, Ratio::ZERO);
    let frozen = frozen_for_species(&run, true, Some(200_000), vec![110]);
    let report = evaluate(&run, &frozen).unwrap();
    assert_eq!(report.stands()[0].live_species, vec![131]);
    assert!(report.stands()[0].query.is_none());
    assert!(report.mark_pv().is_none());
    assert!(report.total().is_none());
    assert!(report.incomplete().iter().any(|reason| matches!(
        reason, IncompleteValue::UnsupportedSpecies { species, .. } if species == &vec![131]
    )));
    // Broadening the wrapper does not broaden the statement that was reviewed.
    let mut stands = frozen.stands().to_vec();
    stands[0].supported_species.push(131);
    let mut ctl = control();
    ctl.now = at(2029);
    assert_eq!(
        FrozenEpisodeValuation::new(
            &ctl,
            run.endpoint.clone(),
            CarryTreatment::Included,
            stands,
            evidence(94),
            at(2029),
            &run.market.bases,
            &run.market.currencies,
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
}

#[test]
fn evidence_must_exist_at_recipe_freeze_even_if_it_precedes_opening() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let frozen = frozen(&run, true, None);
    let mut ctl = control();
    ctl.now = at(2028);
    for rate_late in [false, true] {
        let mut endpoint = run.endpoint.clone();
        if rate_late {
            endpoint.available_at = at(2028);
        } else {
            endpoint.rate_available_at = at(2028);
        }
        assert!(matches!(
            FrozenEpisodeValuation::new(
                &ctl,
                endpoint,
                CarryTreatment::Included,
                frozen.stands().to_vec(),
                evidence(94),
                at(2028),
                &run.market.bases,
                &run.market.currencies,
            ),
            Err(TerminalError::Invalid {
                field: "terminal.freeze.time",
                ..
            })
        ));
    }
}

struct AtPoll {
    count: Cell<u32>,
    stop: u32,
}
impl CancelProbe for AtPoll {
    fn requested(&self) -> bool {
        let n = self.count.get() + 1;
        self.count.set(n);
        n == self.stop
    }
}

#[test]
fn cancellation_at_final_publication_returns_no_report_and_preserves_state() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let frozen = frozen(&run, true, None);
    let before = run.environment.checkpoint().unwrap().digest();
    run.with_request(|request| {
        let probe = AtPoll {
            count: Cell::new(0),
            stop: u32::MAX,
        };
        let ctl = fforest_core::kernelctl::KernelCtl {
            cancel: &probe,
            ..control()
        };
        evaluate_episode_value(
            &ctl,
            request,
            &frozen,
            &run.market.bases,
            &run.market.currencies,
            &run.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let final_poll = AtPoll {
            count: Cell::new(0),
            stop: probe.count.get(),
        };
        let ctl = fforest_core::kernelctl::KernelCtl {
            cancel: &final_poll,
            ..control()
        };
        assert!(matches!(
            evaluate_episode_value(
                &ctl,
                request,
                &frozen,
                &run.market.bases,
                &run.market.currencies,
                &run.market.units,
                DEFAULT_WORK_LIMIT,
            ),
            Err(TerminalError::Stopped(
                fforest_core::kernelctl::KernelStop::Cancelled { .. }
            ))
        ));
    });
    assert_eq!(run.environment.checkpoint().unwrap().digest(), before);
}

#[test]
fn persisted_recipe_rechecks_tables_and_replays_the_same_value() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let frozen = frozen(&run, true, Some(200_000));
    let restored = FrozenEpisodeValuation::from_p8(
        &control(),
        frozen.p8_bytes(),
        &run.market.bases,
        &run.market.currencies,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(restored.digest(), frozen.digest());
    assert_eq!(restored.p8_bytes(), frozen.p8_bytes());
    assert!(restored.remaining_budget().solver_iters < frozen.remaining_budget().solver_iters);
    let report = evaluate(&run, &restored).unwrap();
    run.with_request(|request| {
        let replay = replay_episode_value(
            &control(),
            report.p8_bytes(),
            request,
            &restored,
            &run.market.bases,
            &run.market.currencies,
            &run.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(replay.digest(), report.digest());
        let mut value = canonical::decode(report.p8_bytes()).unwrap();
        let canonical::Value::Object(fields) = &mut value else {
            panic!("object")
        };
        let (_, total) = fields.iter_mut().find(|(key, _)| key == "total").unwrap();
        *total = canonical::Value::Null;
        let tampered = canonical::encode(&value).unwrap();
        assert_eq!(
            replay_episode_value(
                &control(),
                &tampered,
                request,
                &restored,
                &run.market.bases,
                &run.market.currencies,
                &run.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap_err()
            .code()
            .0,
            218
        );
    });
}

#[test]
fn persisted_recipe_rejects_unknown_fields_wrong_kind_and_exhausted_shared_budget() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let frozen = frozen(&run, true, None);
    for wrong_kind in [false, true] {
        let mut value = canonical::decode(frozen.p8_bytes()).unwrap();
        let canonical::Value::Object(fields) = &mut value else {
            panic!("object")
        };
        if wrong_kind {
            fields.iter_mut().find(|(key, _)| key == "kind").unwrap().1 =
                canonical::Value::str("ValueOpinion");
        } else {
            fields.push(("promoted".into(), canonical::Value::Bool(true)));
        }
        assert_eq!(
            FrozenEpisodeValuation::from_p8(
                &control(),
                &canonical::encode(&value).unwrap(),
                &run.market.bases,
                &run.market.currencies,
                DEFAULT_WORK_LIMIT,
            )
            .unwrap_err()
            .code()
            .0,
            218
        );
    }
    let mut ctl = control();
    ctl.budget.solver_iters = 1;
    assert!(
        FrozenEpisodeValuation::from_p8(
            &ctl,
            frozen.p8_bytes(),
            &run.market.bases,
            &run.market.currencies,
            DEFAULT_WORK_LIMIT,
        )
        .is_err()
    );
}

#[test]
fn table_queries_share_the_remaining_episode_work_allowance() {
    let run = Run::new(false, false, 61, Ratio::ZERO);
    let frozen = frozen(&run, true, None);
    let report = evaluate(&run, &frozen).unwrap();
    assert!(
        report.remaining_budget().solver_iters < report.operating().remaining_budget().solver_iters
    );
    let used = control().budget.solver_iters - report.remaining_budget().solver_iters;
    run.with_request(|request| {
        let mut ctl = control();
        ctl.budget.solver_iters = used - 1;
        assert!(
            evaluate_episode_value(
                &ctl,
                request,
                &frozen,
                &run.market.bases,
                &run.market.currencies,
                &run.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .is_err()
        );
        ctl.budget.solver_iters = used;
        assert!(
            evaluate_episode_value(
                &ctl,
                request,
                &frozen,
                &run.market.bases,
                &run.market.currencies,
                &run.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .is_ok()
        );
        ctl.determinism = DeterminismClass::Exact;
        assert!(
            evaluate_episode_value(
                &ctl,
                request,
                &frozen,
                &run.market.bases,
                &run.market.currencies,
                &run.market.units,
                DEFAULT_WORK_LIMIT,
            )
            .is_err()
        );
    });
}
