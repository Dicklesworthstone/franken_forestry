#[allow(dead_code)]
#[path = "../examples/degrade_probe.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{LotId, MethodEditionId, NodeRef, TenantId, WorldKind},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    time::{ForestTime, MICROS_PER_DAY, SeasonMask},
    units::{EvidenceClass, ExactQty, MeasUnit, MeasurandId, Ratio, RuleEditionId, UnitRegistry},
};
use fforest_market::woodflow::*;
use fixture::{Scenario, after, digest, instant, source};

fn fraction(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    )
    .unwrap()
}
fn factor(report: &DegradationReport, n: i128, d: i128) {
    assert_eq!(
        report.cohorts()[0].valuation(),
        &DegradeValuation::OriginalProduct {
            factor: fraction(n, d)
        }
    );
}
fn value(report: &DegradationReport) -> &DegradeValuation {
    report.cohorts()[0].valuation()
}
fn replay(
    s: &Scenario,
    opening: &CustodyState,
    at: ForestTime,
    events: Vec<CustodyEvent>,
) -> CustodyState {
    replay_custody(
        opening,
        &CustodyBatch {
            world: s.world.clone(),
            through: at,
            as_of: at,
            events,
        },
        &s.registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
    .into_next_state()
}

#[test]
fn warm_and_cool_plan_answers_preserve_every_physical_unit() {
    let s = Scenario::new();
    let rules = s.rules(CustodyStage::Landing);
    assert_eq!(rules[0].spec().season, SeasonMask(0x03f8));
    assert_eq!(rules[1].spec().season, SeasonMask(0x0c07));
    for (cut, answers) in [
        (
            instant(7, 1),
            vec![(0, 1, 1), (14, 1, 1), (21, 179, 200), (30, 19, 25)],
        ),
        (
            instant(1, 1),
            vec![(0, 1, 1), (45, 1, 1), (60, 37, 40), (90, 31, 40)],
        ),
    ] {
        let lot = s.lot(1, cut, 400, CustodyStage::Landing);
        let unchanged = lot.clone();
        for (days, n, d) in answers {
            let report = s.project(&lot, &rules, after(cut, days)).unwrap();
            factor(&report, n, d);
            assert_eq!(report.quantity(), lot.quantity());
            assert_eq!(report.cohorts()[0].quantity(), lot.quantity());
            assert_eq!(report.cohorts()[0].cut_at(), cut);
            canonical::decode(report.p8_bytes()).unwrap();
        }
        assert_eq!(lot, unchanged);
    }
}

#[test]
fn fractional_days_and_every_transition_boundary_are_exact() {
    let s = Scenario::new();
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let rules = s.rules(CustodyStage::Landing);
    let half_day = (MICROS_PER_DAY / 2) as i64;
    let at = after(s.cut_at, 14).checked_add_micros(half_day).unwrap();
    let report = s.project(&lot, &rules, at).unwrap();
    factor(&report, 397, 400);
    assert_eq!(report.cohorts()[0].elapsed_days(), &fraction(29, 2));
    let plus_one = after(s.cut_at, 14).checked_add_micros(1).unwrap();
    factor(
        &s.project(&lot, &rules, plus_one).unwrap(),
        200 * i128::from(MICROS_PER_DAY) - 3,
        200 * i128::from(MICROS_PER_DAY),
    );
    factor(
        &s.project(&lot, &rules, after(s.cut_at, 30)).unwrap(),
        19,
        25,
    );
    assert_eq!(
        value(
            &s.project(
                &lot,
                &rules,
                after(s.cut_at, 30).checked_add_micros(1).unwrap()
            )
            .unwrap()
        ),
        &DegradeValuation::Reprice { product: s.salvage }
    );
    assert_eq!(
        value(&s.project(&lot, &rules, after(s.cut_at, 90)).unwrap()),
        &DegradeValuation::Reprice { product: s.salvage }
    );
    assert_eq!(
        value(
            &s.project(
                &lot,
                &rules,
                after(s.cut_at, 90).checked_add_micros(1).unwrap()
            )
            .unwrap()
        ),
        &DegradeValuation::Expired
    );
    assert_eq!(
        s.project(&lot, &rules, s.cut_at.checked_sub_micros(1).unwrap())
            .unwrap_err()
            .code()
            .0,
        210
    );
}

#[test]
fn causal_month_selects_season_even_after_calendar_and_year_changes() {
    let s = Scenario::new();
    let rules = s.rules(CustodyStage::Landing);
    let lot = s.lot(1, instant(3, 31), 100, CustodyStage::Landing);
    // It is April at projection, but this is still the cool causal cohort.
    factor(
        &s.project(&lot, &rules, after(instant(3, 31), 20)).unwrap(),
        1,
        1,
    );
    let lot = s.lot(2, instant(10, 31), 100, CustodyStage::Landing);
    factor(
        &s.project(&lot, &rules, after(instant(10, 31), 21)).unwrap(),
        179,
        200,
    );
    let lot = s.lot(3, instant(12, 31), 100, CustodyStage::Landing);
    factor(
        &s.project(&lot, &rules, after(instant(12, 31), 60)).unwrap(),
        37,
        40,
    );
}

#[test]
fn stage_move_and_mixed_clock_merge_preserve_original_cohorts() {
    let s = Scenario::new();
    let first = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let second = s.lot(2, after(s.cut_at, 20), 60, CustodyStage::Landing);
    let at = after(s.cut_at, 20);
    let opening = s.opening(&[first, second], at);
    let unchanged = opening.clone();
    let yard = CustodyLocation {
        node: NodeRef::new("yard").unwrap(),
        stage: CustodyStage::Yard,
    };
    let route = CustodyRoute {
        digest: digest(100),
        from: NodeRef::new("landing").unwrap(),
        to: yard.node.clone(),
        evidence: source(100),
    };
    let next = replay(
        &s,
        &opening,
        at,
        vec![
            s.event(
                10,
                at,
                CustodyAction::Move {
                    lot: LotId(digest(1)),
                    to: yard.clone(),
                    route: route.clone(),
                },
            ),
            s.event(
                11,
                at,
                CustodyAction::Move {
                    lot: LotId(digest(2)),
                    to: yard,
                    route,
                },
            ),
            s.event(
                12,
                at,
                CustodyAction::Merge {
                    lots: vec![LotId(digest(2)), LotId(digest(1))],
                    out: LotId(digest(3)),
                },
            ),
        ],
    );
    let lot = next.lot(LotId(digest(3))).unwrap();
    let before = next.clone();
    let report = s
        .project(lot, &s.rules(CustodyStage::Yard), after(s.cut_at, 35))
        .unwrap();
    assert_eq!(report.quantity().fraction(), &WideFrac::integer(160));
    assert_eq!(report.cohorts().len(), 2);
    assert_eq!(report.cohorts()[0].origin(), LotId(digest(1)));
    assert_eq!(report.cohorts()[0].cut_at(), s.cut_at);
    assert_eq!(
        report.cohorts()[0].valuation(),
        &DegradeValuation::Reprice { product: s.salvage }
    );
    assert_eq!(
        report.cohorts()[1].valuation(),
        &DegradeValuation::OriginalProduct {
            factor: fraction(197, 200)
        }
    );
    assert_eq!(
        value(
            &s.project(lot, &s.rules(CustodyStage::Landing), after(s.cut_at, 35))
                .unwrap()
        ),
        &DegradeValuation::Indeterminate(DegradeIndeterminate::NoMatchingRule)
    );
    assert_eq!(opening, unchanged);
    assert_eq!(next, before);
}

#[test]
fn yard_snapshot_cannot_apply_its_rule_before_arrival() {
    let s = Scenario::new();
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let opening = s.opening(std::slice::from_ref(&lot), s.cut_at);
    let at = after(s.cut_at, 20);
    let yard = NodeRef::new("yard").unwrap();
    let next = replay(
        &s,
        &opening,
        at,
        vec![s.event(
            10,
            at,
            CustodyAction::Move {
                lot: lot.id(),
                to: CustodyLocation {
                    node: yard.clone(),
                    stage: CustodyStage::Yard,
                },
                route: CustodyRoute {
                    digest: digest(11),
                    from: lot.location().node.clone(),
                    to: yard,
                    evidence: source(12),
                },
            },
        )],
    );
    let current = next.lot(lot.id()).unwrap();
    let before = next.clone();
    assert_eq!(current.created_at(), s.cut_at);
    assert_eq!(current.state_valid_from(), at);
    assert_eq!(current.cohorts()[0].cut_at(), s.cut_at);
    let mut yard_rule = s.rules(CustodyStage::Yard)[0].spec().clone();
    yard_rule.curve.daily_value_loss = Ratio::new(1, 200).unwrap();
    let rules = [DegradeRule::new(yard_rule, &s.registry).unwrap()];
    // The original landing snapshot is valid on day 19. Using the later yard
    // snapshot here would incorrectly substitute its slower stain rate.
    factor(
        &s.project(&lot, &s.rules(CustodyStage::Landing), after(s.cut_at, 19))
            .unwrap(),
        37,
        40,
    );
    for earlier in [after(s.cut_at, 19), at.checked_sub_micros(1).unwrap()] {
        assert_eq!(
            s.project(current, &rules, earlier).unwrap_err().code().0,
            210
        );
    }
    // At arrival, all 20 days since the original cut count. Move never resets
    // the clock to make this lot fresh under its new stage rule.
    let report = s.project(current, &rules, at).unwrap();
    factor(&report, 97, 100);
    assert_eq!(report.cohorts()[0].elapsed_days(), &WideFrac::integer(20));
    assert_eq!(report.quantity(), lot.quantity());
    assert_eq!(next, before);
}

#[test]
fn returning_to_a_location_does_not_restore_its_old_snapshot_boundary() {
    let s = Scenario::new();
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let opening = s.opening(std::slice::from_ref(&lot), s.cut_at);
    let outward = after(s.cut_at, 20);
    let returned = after(s.cut_at, 21);
    let yard = NodeRef::new("yard").unwrap();
    let next = replay(
        &s,
        &opening,
        returned,
        vec![
            s.event(
                10,
                outward,
                CustodyAction::Move {
                    lot: lot.id(),
                    to: CustodyLocation {
                        node: yard.clone(),
                        stage: CustodyStage::Yard,
                    },
                    route: CustodyRoute {
                        digest: digest(11),
                        from: lot.location().node.clone(),
                        to: yard.clone(),
                        evidence: source(12),
                    },
                },
            ),
            s.event(
                13,
                returned,
                CustodyAction::Move {
                    lot: lot.id(),
                    to: lot.location().clone(),
                    route: CustodyRoute {
                        digest: digest(14),
                        from: yard,
                        to: lot.location().node.clone(),
                        evidence: source(15),
                    },
                },
            ),
        ],
    );
    let current = next.lot(lot.id()).unwrap();
    assert_eq!(current.location(), lot.location());
    assert_eq!(current.created_at(), lot.created_at());
    assert_eq!(current.cohorts(), lot.cohorts());
    assert_eq!(current.state_valid_from(), returned);
    let rules = s.rules(CustodyStage::Landing);
    assert_eq!(
        s.project(current, &rules, returned.checked_sub_micros(1).unwrap())
            .unwrap_err()
            .code()
            .0,
        210
    );
    let earlier_snapshot = s.project(&lot, &rules, after(s.cut_at, 25)).unwrap();
    let current_snapshot = s.project(current, &rules, after(s.cut_at, 25)).unwrap();
    assert_eq!(earlier_snapshot.cohorts(), current_snapshot.cohorts());
    // Apart from the current-state validity boundary, these lot snapshots have
    // identical identities, quantities, locations, cohorts and evidence.
    assert_ne!(earlier_snapshot.inputs(), current_snapshot.inputs());
    assert_ne!(earlier_snapshot.digest(), current_snapshot.digest());
}

#[test]
fn split_then_merge_does_not_make_a_newer_cohort() {
    let s = Scenario::new();
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let opening = s.opening(std::slice::from_ref(&lot), s.cut_at);
    let at = after(s.cut_at, 20);
    let next = replay(
        &s,
        &opening,
        at,
        vec![
            s.event(
                10,
                at,
                CustodyAction::Split {
                    lot: lot.id(),
                    children: vec![
                        LotShare::new(LotId(digest(2)), s.quantity(40)),
                        LotShare::new(LotId(digest(3)), s.quantity(60)),
                    ],
                },
            ),
            s.event(
                11,
                at,
                CustodyAction::Merge {
                    lots: vec![LotId(digest(2)), LotId(digest(3))],
                    out: LotId(digest(4)),
                },
            ),
        ],
    );
    let merged = next.lot(LotId(digest(4))).unwrap();
    assert_eq!(merged.cohorts().len(), 1);
    let rules = s.rules(CustodyStage::Landing);
    let original = s.project(&lot, &rules, after(s.cut_at, 21)).unwrap();
    let report = s.project(merged, &rules, after(s.cut_at, 21)).unwrap();
    assert_eq!(report.cohorts(), original.cohorts());
    factor(&report, 179, 200);
    assert_ne!(report.inputs(), original.inputs());
}

#[test]
fn cohort_results_keep_assumptions_from_the_containing_lots_history() {
    let s = Scenario::new();
    let mut input = s.input(1, s.cut_at, 100, CustodyStage::Landing);
    input.source.class = EvidenceClass::Measured;
    let original = CustodyLot::new(input, &s.registry).unwrap();
    let opening = s.opening(&[original], s.cut_at);
    let at = after(s.cut_at, 20);
    let node = NodeRef::new("yard").unwrap();
    let next = replay(
        &s,
        &opening,
        at,
        vec![s.event(
            10,
            at,
            CustodyAction::Move {
                lot: LotId(digest(1)),
                to: CustodyLocation {
                    node: node.clone(),
                    stage: CustodyStage::Yard,
                },
                route: CustodyRoute {
                    digest: digest(11),
                    from: NodeRef::new("landing").unwrap(),
                    to: node,
                    evidence: source(12),
                },
            },
        )],
    );
    let lot = next.lot(LotId(digest(1))).unwrap();
    assert_eq!(lot.cohorts()[0].source().class, EvidenceClass::Measured);
    assert_eq!(lot.evidence(), &EvidenceClass::Assumed);
    let mut spec = s.rules(CustodyStage::Yard)[0].spec().clone();
    spec.evidence.class = EvidenceClass::Measured;
    let rules = [DegradeRule::new(spec, &s.registry).unwrap()];
    let report = s.project(lot, &rules, after(s.cut_at, 21)).unwrap();
    assert_eq!(report.evidence(), &EvidenceClass::Assumed);
    assert_eq!(report.cohorts()[0].evidence(), &EvidenceClass::Assumed);
}

#[test]
fn no_field_rule_never_invents_fresh_value_and_fixture_rules_stay_sim_only() {
    let s = Scenario::new();
    let rules = s.rules(CustodyStage::Landing);
    for world in [
        WorldKind::Real {
            tenant: TenantId::new("tenant").unwrap(),
        },
        WorldKind::Shadow {
            tenant: TenantId::new("tenant").unwrap(),
        },
    ] {
        let mut input = s.input(1, s.cut_at, 100, CustodyStage::Landing);
        input.world = world;
        let lot = CustodyLot::new(input, &s.registry).unwrap();
        assert_eq!(
            value(&s.project(&lot, &rules, after(s.cut_at, 21)).unwrap()),
            &DegradeValuation::Indeterminate(DegradeIndeterminate::NoMatchingRule)
        );
    }
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    assert_eq!(
        value(&s.project(&lot, &[], after(s.cut_at, 21)).unwrap()),
        &DegradeValuation::Indeterminate(DegradeIndeterminate::NoMatchingRule)
    );
    let report = project_degradation_utc(
        &lot,
        &rules,
        &RuleEditionId("unknown".into()),
        after(s.cut_at, 21),
        &s.registry,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(
        value(&report),
        &DegradeValuation::Indeterminate(DegradeIndeterminate::NoMatchingRule)
    );
}

#[test]
fn world_bound_rule_requires_full_world_identity() {
    let s = Scenario::new();
    let mut spec = s.rules(CustodyStage::Landing)[0].spec().clone();
    spec.applicability = DegradeApplicability::World(s.world.clone());
    let rules = [DegradeRule::new(spec, &s.registry).unwrap()];
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    factor(
        &s.project(&lot, &rules, after(s.cut_at, 21)).unwrap(),
        179,
        200,
    );
    let mut input = s.input(1, s.cut_at, 100, CustodyStage::Landing);
    if let WorldKind::Sim { world, .. } = &mut input.world {
        world.0 = digest(99);
    }
    let another_world = CustodyLot::new(input, &s.registry).unwrap();
    assert_eq!(
        value(
            &s.project(&another_world, &rules, after(s.cut_at, 21))
                .unwrap()
        ),
        &DegradeValuation::Indeterminate(DegradeIndeterminate::NoMatchingRule)
    );
}

#[test]
fn missing_lower_product_is_indeterminate_until_expiry_not_original_price() {
    let s = Scenario::new();
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let mut spec = s.rules(CustodyStage::Landing)[0].spec().clone();
    spec.curve.salvage_product = None;
    let rules = [DegradeRule::new(spec, &s.registry).unwrap()];
    assert_eq!(
        value(&s.project(&lot, &rules, after(s.cut_at, 31)).unwrap()),
        &DegradeValuation::Indeterminate(DegradeIndeterminate::MissingSalvageProduct)
    );
    let expired = s.project(&lot, &rules, after(s.cut_at, 91)).unwrap();
    assert_eq!(value(&expired), &DegradeValuation::Expired);
    assert_eq!(expired.quantity(), lot.quantity());
}

#[test]
fn method_and_unit_mismatch_are_out_of_domain_without_implicit_conversion() {
    let s = Scenario::new();
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let template = s.rules(CustodyStage::Landing)[0].spec().clone();
    for per in [
        HaulDenominator::new(
            MeasurandId::new(
                template.per.measurand().kind,
                MethodEditionId::new("other-method").unwrap(),
                template.per.measurand().bases.clone(),
            )
            .unwrap(),
            template.per.quantity().clone(),
        )
        .unwrap(),
        HaulDenominator::new(
            template.per.measurand().clone(),
            s.registry
                .bind_exact(
                    ExactQty::new(1, 0, MeasUnit(4)),
                    template.per.measurand().bases.clone(),
                )
                .unwrap(),
        )
        .unwrap(),
    ] {
        let mut spec = template.clone();
        spec.per = per;
        let rules = [DegradeRule::new(spec, &s.registry).unwrap()];
        assert_eq!(
            value(&s.project(&lot, &rules, after(s.cut_at, 21)).unwrap()),
            &DegradeValuation::Indeterminate(DegradeIndeterminate::QuantityContextMismatch)
        );
    }
}

#[test]
fn stale_unit_in_unused_rule_is_refused_before_projection() {
    let s = Scenario::new();
    let make_registry = |si| {
        UnitRegistry::parse(format!(
        "{}\n[[unit]]\nid = 100\ndimension = \"Mass\"\nsi = \"{si}\"\nbases = [\"Green\"]\n",
        include_str!("../../../registries/units.toml"),
    ).as_bytes()).unwrap()
    };
    let old = make_registry("1/1");
    let changed = make_registry("2/1");
    let mut spec = s.rules(CustodyStage::Landing)[0].spec().clone();
    spec.edition = RuleEditionId("unused-other-edition".into());
    spec.per = HaulDenominator::new(
        spec.per.measurand().clone(),
        old.bind_exact(
            ExactQty::new(1, 0, MeasUnit(100)),
            spec.per.measurand().bases.clone(),
        )
        .unwrap(),
    )
    .unwrap();
    let skipped = DegradeRule::new(spec, &old).unwrap();
    let mut rules = s.rules(CustodyStage::Landing);
    rules.push(skipped);
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let before = lot.clone();
    let result = project_degradation_utc(
        &lot,
        &rules,
        &s.edition,
        after(s.cut_at, 21),
        &changed,
        DEFAULT_WORK_LIMIT,
    );
    assert_eq!(result.unwrap_err().code().0, 109);
    assert_eq!(lot, before);
}

#[test]
fn ambiguous_rules_are_errors_even_when_identical_or_after_first_valid_cohort() {
    let s = Scenario::new();
    let first = s.lot(1, instant(1, 1), 100, CustodyStage::Landing);
    let second = s.lot(2, s.cut_at, 100, CustodyStage::Landing);
    let opening = s.opening(&[first, second], s.cut_at);
    let merged = replay(
        &s,
        &opening,
        s.cut_at,
        vec![s.event(
            10,
            s.cut_at,
            CustodyAction::Merge {
                lots: vec![LotId(digest(1)), LotId(digest(2))],
                out: LotId(digest(3)),
            },
        )],
    );
    let before = merged.clone();
    let lot = merged.lot(LotId(digest(3))).unwrap();
    let mut rules = s.rules(CustodyStage::Landing);
    rules.push(rules[0].clone());
    assert_eq!(
        s.project(lot, &rules, after(s.cut_at, 21))
            .unwrap_err()
            .code()
            .0,
        218
    );
    assert_eq!(merged, before);
}

#[test]
fn curves_are_checked_and_clamp_exactly_at_zero() {
    let s = Scenario::new();
    let template = s.rules(CustodyStage::Landing)[0].spec().clone();
    for bad in 0..5 {
        let mut spec = template.clone();
        match bad {
            0 => spec.curve.stain_days = 31,
            1 => spec.curve.unmerchantable_days = 30,
            2 => spec.curve.daily_value_loss = Ratio::new(-1, 200).unwrap(),
            3 => spec.season = SeasonMask(0),
            _ => spec.curve.salvage_product = Some(spec.product),
        }
        assert_eq!(
            DegradeRule::new(spec, &s.registry).unwrap_err().code().0,
            110
        );
    }
    let mut spec = template;
    spec.curve.daily_value_loss = Ratio::ONE;
    let rules = [DegradeRule::new(spec, &s.registry).unwrap()];
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    factor(&s.project(&lot, &rules, after(s.cut_at, 16)).unwrap(), 0, 1);
    assert_eq!(
        s.project(&lot, &rules, after(s.cut_at, 16))
            .unwrap()
            .quantity(),
        lot.quantity()
    );
}

#[test]
fn factor_is_monotone_on_the_original_product_interval() {
    let s = Scenario::new();
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let rules = s.rules(CustodyStage::Landing);
    let mut previous = WideFrac::integer(1);
    let mut work = WorkBudget::default();
    for half_days in 0..=60 {
        let at = s
            .cut_at
            .checked_add_micros(i64::from(half_days) * (MICROS_PER_DAY / 2) as i64)
            .unwrap();
        let report = s.project(&lot, &rules, at).unwrap();
        let DegradeValuation::OriginalProduct { factor } = value(&report) else {
            panic!("before downgrade")
        };
        assert!(factor.cmp(&previous, &mut work).unwrap().is_le());
        previous = factor.clone();
    }
}

#[test]
fn audit_binds_unused_rules_sources_and_full_context_but_not_roster_order() {
    let s = Scenario::new();
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let rules = s.rules(CustodyStage::Landing);
    let first = s.project(&lot, &rules, after(s.cut_at, 21)).unwrap();
    let reverse = [rules[1].clone(), rules[0].clone()];
    assert_eq!(
        first.p8_bytes(),
        s.project(&lot, &reverse, after(s.cut_at, 21))
            .unwrap()
            .p8_bytes()
    );
    let mut cool = rules[1].spec().clone();
    cool.evidence = source(222);
    let changed = [
        rules[0].clone(),
        DegradeRule::new(cool, &s.registry).unwrap(),
    ];
    let second = s.project(&lot, &changed, after(s.cut_at, 21)).unwrap();
    assert_eq!(first.cohorts(), second.cohorts());
    assert_ne!(first.inputs(), second.inputs());
    assert_ne!(first.digest(), second.digest());
    for rule in rules {
        assert_eq!(
            rule.digest(),
            fforest_core::ids::Digest32::derive("FFOREST-SUPPLIED-DEGRADE-RULE-1", rule.p8_bytes())
        );
        canonical::decode(rule.p8_bytes()).unwrap();
    }
}

#[test]
fn work_roster_and_record_bounds_return_errors_without_partial_output() {
    let s = Scenario::new();
    let lot = s.lot(1, s.cut_at, 100, CustodyStage::Landing);
    let rules = s.rules(CustodyStage::Landing);
    assert_eq!(
        project_degradation_utc(
            &lot,
            &rules,
            &s.edition,
            after(s.cut_at, 21),
            &s.registry,
            0
        )
        .unwrap_err()
        .code()
        .0,
        242
    );
    assert_eq!(
        s.project(
            &lot,
            &vec![rules[0].clone(); MAX_DEGRADE_RULES + 1],
            after(s.cut_at, 21)
        )
        .unwrap_err()
        .code()
        .0,
        242
    );
    let mut oversized = rules[0].spec().clone();
    oversized.edition = RuleEditionId("r".repeat(MAX_DEGRADE_RULE_BYTES));
    assert_eq!(
        DegradeRule::new(oversized, &s.registry)
            .unwrap_err()
            .code()
            .0,
        242
    );
}
