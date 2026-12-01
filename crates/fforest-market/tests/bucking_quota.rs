use fforest_core::{
    canonical,
    ids::{Digest32, EvidenceRef, MarketNodeId, MethodEditionId, RoundingSiteId},
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, Rounding, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    },
    units::{
        Basis, EvidenceClass, MassGreen, MassOvenDry, MeasUnit, MeasurandId, MeasuredQty,
        QuantityKind, Ratio, UnitRegistry,
    },
};
use fforest_market::{
    market::WorldConditionId,
    woodflow::{
        HaulError, HaulEvidence,
        bucking::{
            BuckArc, BuckArcInput, BuckDestination, BuckQuota, BuckingContext, QuotaOutcome,
            SuppliedStem, optimize_bucking, optimize_bucking_with_quotas,
            slate_quota::{
                BuckingQuota, MAX_BUCKING_QUOTAS, MAX_PATTERNS_PER_SLATE, MAX_QUOTA_PATH_ITEMS,
                MAX_QUOTA_SEARCH_NODES, PatternSlate, QuotaBuckingReport, QuotaLimits,
                QuotaRequest, optimize_bucking_quotas,
            },
        },
    },
};

fn id(n: u32) -> Digest32 {
    let mut bytes = [0; 32];
    bytes[..4].copy_from_slice(&n.to_be_bytes());
    Digest32(bytes)
}
fn source(n: u32) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Derived,
    }
}
fn frac(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    )
    .unwrap()
}
fn destination(n: u32) -> BuckDestination {
    BuckDestination {
        outlet: MarketNodeId::new("fixture-mill").unwrap(),
        product: id(5000 + n),
    }
}
struct Fixture {
    registry: UnitRegistry,
    currencies: FaUnitScales,
    bases: MoneyBasisBook,
    usd: FaUnitRef,
    basis: MoneyBasisId,
    mass: MeasurandId,
}
impl Fixture {
    fn new() -> Self {
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let currencies = FaUnitScales::from_rows([
            (usd.clone(), 2),
            (
                FaUnitRef {
                    code: "USD".into(),
                    version: 1,
                },
                2,
            ),
            (
                FaUnitRef {
                    code: "CAD".into(),
                    version: 0,
                },
                2,
            ),
        ])
        .unwrap();
        let mut bases = MoneyBasisBook::default();
        let basis = bases
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        Self {
            registry: UnitRegistry::embedded().unwrap(),
            currencies,
            bases,
            usd,
            basis,
            mass: MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId::new("quota.fixture.green-tonnes").unwrap(),
                MassGreen::tags(),
            )
            .unwrap(),
        }
    }
    fn context(&self) -> BuckingContext<'_> {
        BuckingContext {
            condition: WorldConditionId(id(90_000)),
            quantities: &self.registry,
            money_bases: &self.bases,
            currency_units: &self.currencies,
        }
    }
    fn money(&self, minor: i128) -> Money {
        Money::from_minor_units(
            minor,
            self.usd.clone(),
            self.basis,
            &self.bases,
            &self.currencies,
        )
        .unwrap()
    }
    fn quantity(&self, value: WideFrac) -> MeasuredQty {
        MeasuredQty::from_fraction(value, MeasUnit(4), self.mass.clone(), &self.registry).unwrap()
    }
    fn arc(
        &self,
        n: u32,
        from: u32,
        to: u32,
        bucket: Option<u32>,
        qty: WideFrac,
        minor: i128,
    ) -> BuckArc {
        BuckArc::new(
            BuckArcInput {
                id: id(n),
                from_mm: from,
                to_mm: to,
                destination: bucket.map(destination),
                quantity: self.quantity(qty),
                netback: self.money(minor),
                evidence: source(10_000 + n),
            },
            &self.context(),
        )
        .unwrap()
    }
    fn stem(&self, n: u32, terminal: u32, arcs: Vec<BuckArc>) -> SuppliedStem {
        SuppliedStem {
            stem: id(n),
            draw: 0,
            weight: Ratio::ONE,
            start_mm: 0,
            terminal_mm: terminal,
            arcs,
            evidence: source(n),
        }
    }
    fn direct(&self, n: u32, choices: &[(Option<u32>, i128, i128)]) -> SuppliedStem {
        self.stem(
            n,
            1,
            choices
                .iter()
                .enumerate()
                .map(|(i, &(bucket, quantity, minor))| {
                    self.arc(
                        i as u32 + 1,
                        0,
                        1,
                        bucket,
                        WideFrac::integer(quantity),
                        minor,
                    )
                })
                .collect(),
        )
    }
    fn quota(&self, n: u32, capacity: WideFrac) -> BuckingQuota {
        BuckingQuota {
            destination: destination(n),
            capacity: self.quantity(capacity),
            evidence: source(20_000 + n),
        }
    }
    fn run(
        &self,
        slates: &[PatternSlate<'_>],
        quotas: &[BuckingQuota],
    ) -> Result<QuotaBuckingReport, HaulError> {
        optimize_bucking_quotas(
            &QuotaRequest { slates, quotas },
            &self.context(),
            QuotaLimits::default(),
        )
    }
}
fn slate<'a>(stem: &'a SuppliedStem, paths: &[&[u32]]) -> PatternSlate<'a> {
    PatternSlate {
        stem,
        paths: paths
            .iter()
            .map(|path| path.iter().copied().map(id).collect())
            .collect(),
        evidence: source(30_000),
    }
}
fn direct_slates(stems: &[SuppliedStem]) -> Vec<PatternSlate<'_>> {
    stems
        .iter()
        .map(|stem| PatternSlate {
            stem,
            paths: stem.arcs.iter().map(|arc| vec![arc.id()]).collect(),
            evidence: source(30_000),
        })
        .collect()
}
fn chosen(report: &QuotaBuckingReport) -> Vec<Vec<Digest32>> {
    report.by_draw()[0]
        .selected()
        .iter()
        .map(|s| s.pattern().arcs().iter().map(|arc| arc.source()).collect())
        .collect()
}

#[test]
fn plan_two_stems_compete_for_one_sawlog_unit_and_pay_52() {
    let f = Fixture::new();
    let stems = vec![
        f.direct(100, &[(Some(1), 1, 2900), (Some(2), 1, 2300)]),
        f.direct(101, &[(Some(1), 1, 2900), (Some(2), 1, 2300)]),
    ];
    let independent = optimize_bucking(&stems, &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(
        independent.by_draw()[0].optimal.fraction(),
        &WideFrac::integer(58)
    );
    let slates = direct_slates(&stems);
    let r = f
        .run(
            &slates,
            &[
                f.quota(1, WideFrac::integer(1)),
                f.quota(2, WideFrac::integer(2)),
            ],
        )
        .unwrap();
    let draw = &r.by_draw()[0];
    assert_eq!(draw.value().fraction(), &WideFrac::integer(52));
    assert_eq!(chosen(&r), vec![vec![id(1)], vec![id(2)]]);
    assert_eq!(draw.selected().len(), 2);
    assert_eq!(
        draw.quotas()[0].allocated().fraction(),
        &WideFrac::integer(1)
    );
    assert_eq!(
        draw.quotas()[0].remaining().fraction(),
        &WideFrac::integer(0)
    );
    assert_eq!(
        draw.quotas()[1].remaining().fraction(),
        &WideFrac::integer(1)
    );
}

#[test]
fn independent_draws_each_receive_the_full_capacity() {
    let f = Fixture::new();
    let a = f.direct(100, &[(Some(1), 1, 2900), (Some(2), 1, 2300)]);
    let mut b = a.clone();
    b.stem = id(101);
    let mut c = a.clone();
    c.draw = 1;
    let mut d = b.clone();
    d.draw = 1;
    let stems = vec![d, a, c, b];
    let r = f
        .run(
            &direct_slates(&stems),
            &[
                f.quota(1, WideFrac::integer(1)),
                f.quota(2, WideFrac::integer(2)),
            ],
        )
        .unwrap();
    assert_eq!(r.by_draw().len(), 2);
    for (i, draw) in r.by_draw().iter().enumerate() {
        assert_eq!(draw.draw(), i as u32);
        assert_eq!(draw.value().fraction(), &WideFrac::integer(52));
        assert_eq!(
            draw.quotas()[0].allocated().fraction(),
            &WideFrac::integer(1)
        );
        assert_eq!(draw.selected().len(), 2);
    }
}

#[test]
fn two_bucket_greedy_trap_is_solved_jointly() {
    let f = Fixture::new();
    let a = f.stem(
        100,
        2,
        vec![
            f.arc(1, 0, 1, Some(1), WideFrac::integer(1), 900),
            f.arc(2, 1, 2, Some(2), WideFrac::integer(1), 0),
            f.arc(3, 0, 2, None, WideFrac::integer(2), 0),
        ],
    );
    let b = f.direct(101, &[(Some(1), 1, 800), (None, 1, 0)]);
    let c = f.direct(102, &[(Some(2), 1, 800), (None, 1, 0)]);
    let r = f
        .run(
            &[
                slate(&a, &[&[1, 2], &[3]]),
                slate(&b, &[&[1], &[2]]),
                slate(&c, &[&[1], &[2]]),
            ],
            &[
                f.quota(1, WideFrac::integer(1)),
                f.quota(2, WideFrac::integer(1)),
            ],
        )
        .unwrap();
    assert_eq!(r.by_draw()[0].value().fraction(), &WideFrac::integer(16));
    assert_eq!(chosen(&r), vec![vec![id(3)], vec![id(1)], vec![id(1)]]);
}

#[test]
fn capacity_adds_repeated_destinations_inside_a_complete_pattern() {
    let f = Fixture::new();
    let stem = f.stem(
        100,
        2,
        vec![
            f.arc(1, 0, 1, Some(1), WideFrac::integer(1), 800),
            f.arc(2, 1, 2, Some(1), WideFrac::integer(1), 800),
            f.arc(3, 0, 2, None, WideFrac::integer(2), -100),
        ],
    );
    let r = f
        .run(
            &[slate(&stem, &[&[1, 2], &[3]])],
            &[f.quota(1, WideFrac::integer(1))],
        )
        .unwrap();
    assert_eq!(chosen(&r), vec![vec![id(3)]]);
    assert_eq!(r.by_draw()[0].value().fraction(), &WideFrac::integer(-1));
    assert_eq!(
        r.by_draw()[0].quotas()[0].allocated().fraction(),
        &WideFrac::integer(0)
    );
}

#[test]
fn exact_weights_fractions_and_export_are_applied_once() {
    let f = Fixture::new();
    let mut a = f.stem(100, 1, vec![f.arc(1, 0, 1, Some(1), frac(2, 3), 1)]);
    a.weight = Ratio::new(3, 2).unwrap();
    let mut b = a.clone();
    b.stem = id(101);
    b.weight = Ratio::new(1, 2).unwrap();
    let r = f
        .run(
            &[slate(&a, &[&[1]]), slate(&b, &[&[1]])],
            &[f.quota(1, frac(4, 3))],
        )
        .unwrap();
    let draw = &r.by_draw()[0];
    assert_eq!(draw.value().fraction(), &frac(1, 50));
    assert_eq!(
        draw.selected()[0].pattern().value().fraction(),
        &frac(3, 200)
    );
    assert_eq!(
        draw.selected()[0].pattern().arcs()[0].quantity().fraction(),
        &WideFrac::integer(1)
    );
    assert_eq!(
        draw.selected()[1].pattern().arcs()[0].quantity().fraction(),
        &frac(1, 3)
    );
    assert_eq!(draw.quotas()[0].allocated().fraction(), &frac(4, 3));
    assert_eq!(
        draw.quotas()[0].remaining().fraction(),
        &WideFrac::integer(0)
    );
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("quota.test.export").unwrap(),
    };
    let (cash, rounding_record) = draw
        .value()
        .to_money(&rounding, &f.context(), DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(cash.mantissa, 2);
    assert_eq!(rounding_record.input, frac(1, 50).to_bytes());
    assert_eq!(
        draw.selected()[0].pattern().value().fraction(),
        &frac(3, 200)
    );
}

#[test]
fn explicit_waste_with_no_quotas_keeps_negative_complete_values() {
    let f = Fixture::new();
    let stems = vec![
        f.direct(100, &[(None, 1, -700), (None, 1, -500)]),
        f.direct(101, &[(None, 1, -700), (None, 1, -500)]),
    ];
    let r = f.run(&direct_slates(&stems), &[]).unwrap();
    assert_eq!(r.by_draw()[0].value().fraction(), &WideFrac::integer(-10));
    assert!(r.by_draw()[0].quotas().is_empty());
    assert_eq!(chosen(&r), vec![vec![id(2)], vec![id(2)]]);
    assert!(
        r.by_draw()[0]
            .selected()
            .iter()
            .all(|s| s.pattern().arcs()[0].destination().is_none())
    );
}

#[test]
fn infeasible_complete_slates_do_not_drop_stems_or_invent_waste() {
    let f = Fixture::new();
    let stems = vec![
        f.direct(100, &[(Some(1), 1, 2900)]),
        f.direct(101, &[(Some(1), 1, -100)]),
    ];
    let err = f
        .run(&direct_slates(&stems), &[f.quota(1, WideFrac::integer(1))])
        .unwrap_err();
    assert_eq!(err.code().0, 110);
}

#[test]
fn high_value_graph_path_outside_the_slate_is_not_generated() {
    let f = Fixture::new();
    let stem = f.direct(100, &[(Some(1), 1, 10_000), (Some(1), 1, 100)]);
    let r = f
        .run(
            &[slate(&stem, &[&[2]])],
            &[f.quota(1, WideFrac::integer(2))],
        )
        .unwrap();
    assert_eq!(r.by_draw()[0].value().fraction(), &WideFrac::integer(1));
    assert_eq!(chosen(&r), vec![vec![id(2)]]);
    let bytes = r.p8_bytes().unwrap();
    let text = std::str::from_utf8(&bytes).unwrap();
    assert!(text.contains("only over supplied complete-pattern slates"));
    assert!(text.contains("no all-graph-path optimum"));
}

#[test]
fn every_losing_path_requires_a_finite_destination_quota() {
    let f = Fixture::new();
    let stem = f.direct(100, &[(Some(1), 1, 2900), (Some(2), 0, -100)]);
    assert_eq!(
        f.run(
            &[slate(&stem, &[&[1], &[2]])],
            &[f.quota(1, WideFrac::integer(1))]
        )
        .unwrap_err()
        .code()
        .0,
        110
    );
}

#[test]
fn full_outlet_product_identity_separates_buckets_and_duplicates_refuse() {
    let f = Fixture::new();
    let stems = vec![
        f.direct(100, &[(Some(1), 1, 100)]),
        f.direct(101, &[(Some(2), 1, 200)]),
    ];
    let quotas = [
        f.quota(1, WideFrac::integer(1)),
        f.quota(2, WideFrac::integer(1)),
    ];
    let r = f.run(&direct_slates(&stems), &quotas).unwrap();
    assert_eq!(r.by_draw()[0].value().fraction(), &WideFrac::integer(3));
    assert_eq!(r.by_draw()[0].quotas().len(), 2);
    assert_eq!(
        f.run(
            &direct_slates(&stems),
            &[quotas[0].clone(), quotas[0].clone(), quotas[1].clone()]
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    let mut invalid = quotas[0].clone();
    invalid.destination.outlet = MarketNodeId("".into());
    assert_eq!(
        f.run(&direct_slates(&stems), &[invalid])
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn all_losing_paths_are_checked_for_unknown_partial_repeated_and_reversed_arcs() {
    let f = Fixture::new();
    let stem = f.stem(
        100,
        2,
        vec![
            f.arc(1, 0, 1, Some(1), WideFrac::integer(1), 100),
            f.arc(2, 1, 2, Some(1), WideFrac::integer(1), 100),
            f.arc(3, 0, 2, Some(1), WideFrac::integer(1), 500),
        ],
    );
    for (bad, code) in [
        (vec![], 110),
        (vec![1], 110),
        (vec![2, 1], 110),
        (vec![1, 1, 2], 110),
        (vec![99], 218),
    ] {
        let s = slate(&stem, &[&[3], &bad]);
        assert_eq!(
            f.run(&[s], &[f.quota(1, WideFrac::integer(10))])
                .unwrap_err()
                .code()
                .0,
            code
        );
    }
    assert_eq!(
        f.run(&[slate(&stem, &[])], &[f.quota(1, WideFrac::integer(10))])
            .unwrap_err()
            .code()
            .0,
        110
    );
    assert_eq!(
        f.run(
            &[slate(&stem, &[&[1, 2], &[1, 2]])],
            &[f.quota(1, WideFrac::integer(10))]
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
}

#[test]
fn unused_graph_arcs_cannot_smuggle_different_money_or_quantity_contexts() {
    let mut f = Fixture::new();
    let other_basis = f
        .bases
        .intern(MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Levered,
        })
        .unwrap();
    for (unit, basis, code) in [
        (
            FaUnitRef {
                code: "CAD".into(),
                version: 0,
            },
            f.basis,
            116,
        ),
        (
            FaUnitRef {
                code: "USD".into(),
                version: 1,
            },
            f.basis,
            115,
        ),
        (f.usd.clone(), other_basis, 115),
    ] {
        let mut stem = f.direct(100, &[(Some(1), 1, 2900), (Some(1), 1, -100)]);
        let mut input = stem.arcs[1].input().clone();
        input.netback =
            Money::from_minor_units(-100, unit, basis, &f.bases, &f.currencies).unwrap();
        stem.arcs[1] = BuckArc::new(input, &f.context()).unwrap();
        assert_eq!(
            f.run(
                &[slate(&stem, &[&[1]])],
                &[f.quota(1, WideFrac::integer(1))]
            )
            .unwrap_err()
            .code()
            .0,
            code
        );
    }
    for (measurand, code) in [
        (
            MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId::new("other-method").unwrap(),
                MassGreen::tags(),
            )
            .unwrap(),
            113,
        ),
        (
            MeasurandId::new(
                QuantityKind::Mass,
                f.mass.method.clone(),
                MassOvenDry::tags(),
            )
            .unwrap(),
            105,
        ),
    ] {
        let mut stem = f.direct(100, &[(Some(1), 1, 2900), (Some(1), 1, -100)]);
        let mut input = stem.arcs[1].input().clone();
        input.quantity =
            MeasuredQty::from_fraction(WideFrac::integer(1), MeasUnit(4), measurand, &f.registry)
                .unwrap();
        stem.arcs[1] = BuckArc::new(input, &f.context()).unwrap();
        assert_eq!(
            f.run(
                &[slate(&stem, &[&[1]])],
                &[f.quota(1, WideFrac::integer(1))]
            )
            .unwrap_err()
            .code()
            .0,
            code
        );
    }
}

#[test]
fn unused_zero_quota_still_requires_exact_origin_and_full_measurement_context() {
    let f = Fixture::new();
    let stem = f.direct(100, &[(None, 1, 100)]);
    let s = [slate(&stem, &[&[1]])];
    let mut quota = f.quota(1, WideFrac::integer(0));
    quota.capacity = MeasuredQty::from_f64(
        0.0,
        MeasUnit(4),
        f.mass.clone(),
        &f.registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(f.run(&s, &[quota]).unwrap_err().code().0, 121);
    assert_eq!(
        f.run(&s, &[f.quota(1, WideFrac::integer(-1))])
            .unwrap_err()
            .code()
            .0,
        110
    );
    for (measurand, code) in [
        (
            MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId::new("quota-other-method").unwrap(),
                MassGreen::tags(),
            )
            .unwrap(),
            113,
        ),
        (
            MeasurandId::new(
                QuantityKind::Mass,
                f.mass.method.clone(),
                MassOvenDry::tags(),
            )
            .unwrap(),
            105,
        ),
    ] {
        let mut quota = f.quota(1, WideFrac::integer(0));
        quota.capacity =
            MeasuredQty::from_fraction(WideFrac::integer(0), MeasUnit(4), measurand, &f.registry)
                .unwrap();
        assert_eq!(f.run(&s, &[quota]).unwrap_err().code().0, code);
    }
    let changed = UnitRegistry::parse(
        include_str!("../../../registries/units.toml")
            .replace("si = \"1000/1\"", "si = \"2000/1\"")
            .as_bytes(),
    )
    .unwrap();
    let mut quota = f.quota(1, WideFrac::integer(0));
    quota.capacity =
        MeasuredQty::from_fraction(WideFrac::integer(0), MeasUnit(4), f.mass.clone(), &changed)
            .unwrap();
    assert_eq!(f.run(&s, &[quota]).unwrap_err().code().0, 109);
}

#[test]
fn later_draw_invalidity_refuses_before_any_search_result() {
    let f = Fixture::new();
    let a = f.direct(100, &[(Some(1), 1, 100)]);
    let mut b = a.clone();
    b.draw = 1;
    let s = [slate(&a, &[&[1]]), slate(&b, &[&[99]])];
    assert_eq!(
        f.run(&s, &[f.quota(1, WideFrac::integer(1))])
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn canonical_ties_and_replay_are_invariant_to_every_input_permutation() {
    let f = Fixture::new();
    let mut stems = vec![
        f.direct(100, &[(Some(1), 1, 2900), (Some(2), 1, 2300)]),
        f.direct(101, &[(Some(1), 1, 2900), (Some(2), 1, 2300)]),
    ];
    let mut quotas = vec![
        f.quota(1, WideFrac::integer(1)),
        f.quota(2, WideFrac::integer(2)),
    ];
    let original = f.run(&direct_slates(&stems), &quotas).unwrap();
    let bytes = original.p8_bytes().unwrap();
    stems.reverse();
    for stem in &mut stems {
        stem.arcs.reverse();
    }
    quotas.reverse();
    let mut slates = direct_slates(&stems);
    for slate in &mut slates {
        slate.paths.reverse();
    }
    let permuted = f.run(&slates, &quotas).unwrap();
    assert_eq!(bytes, permuted.p8_bytes().unwrap());
    assert_eq!(original.digest().unwrap(), permuted.digest().unwrap());
    assert_eq!(chosen(&original), chosen(&permuted));
    assert_eq!(
        canonical::encode(&canonical::decode(&bytes).unwrap()).unwrap(),
        bytes
    );
}

#[test]
fn full_path_canonical_tie_is_not_first_input_or_only_first_arc() {
    let f = Fixture::new();
    let stem = f.stem(
        100,
        3,
        vec![
            f.arc(1, 0, 1, Some(1), WideFrac::integer(0), 0),
            f.arc(2, 1, 2, Some(1), WideFrac::integer(0), 100),
            f.arc(3, 2, 3, Some(1), WideFrac::integer(1), 0),
            f.arc(4, 1, 3, Some(1), WideFrac::integer(1), 100),
        ],
    );
    let r = f
        .run(
            &[slate(&stem, &[&[1, 4], &[1, 2, 3]])],
            &[f.quota(1, WideFrac::integer(1))],
        )
        .unwrap();
    assert_eq!(chosen(&r), vec![vec![id(1), id(2), id(3)]]);
}

#[test]
fn evidence_from_competing_stems_slates_and_unused_quotas_limits_selected_rows() {
    let f = Fixture::new();
    let stems = vec![
        f.direct(100, &[(Some(1), 1, 100)]),
        f.direct(101, &[(Some(1), 1, 100)]),
    ];
    let mut slates = direct_slates(&stems);
    slates[1].evidence.class = EvidenceClass::Assumed;
    let mut quotas = vec![
        f.quota(1, WideFrac::integer(2)),
        f.quota(2, WideFrac::integer(0)),
    ];
    let original = f.run(&slates, &quotas).unwrap();
    for selected in original.by_draw()[0].selected() {
        assert_eq!(selected.pattern().evidence(), &EvidenceClass::Assumed);
        assert_eq!(
            selected.pattern().arcs()[0].evidence(),
            &EvidenceClass::Assumed
        );
        assert_eq!(selected.selection_inputs(), original.inputs());
    }
    quotas[1].evidence.class = EvidenceClass::Assertion;
    let changed = f.run(&slates, &quotas).unwrap();
    assert_eq!(changed.evidence(), &EvidenceClass::Assertion);
    assert!(
        changed.by_draw()[0]
            .quotas()
            .iter()
            .all(|q| q.evidence() == &EvidenceClass::Assertion)
    );
    assert_ne!(original.inputs(), changed.inputs());
    assert_ne!(
        original.by_draw()[0].selected()[0].digest().unwrap(),
        changed.by_draw()[0].selected()[0].digest().unwrap()
    );
}

#[test]
fn source_changes_world_conditions_and_slate_restrictions_change_selection_identity() {
    let f = Fixture::new();
    let stem = f.direct(100, &[(Some(1), 1, 100), (Some(1), 1, 0)]);
    let quota = [f.quota(1, WideFrac::integer(1))];
    let mut slates = [slate(&stem, &[&[1], &[2]])];
    let original = f.run(&slates, &quota).unwrap();
    slates[0].evidence.source.digest = id(999);
    let changed_source = f.run(&slates, &quota).unwrap();
    assert_ne!(original.inputs(), changed_source.inputs());
    assert_ne!(
        original.by_draw()[0].selected()[0].slate_inputs(),
        changed_source.by_draw()[0].selected()[0].slate_inputs()
    );
    slates[0].paths.pop();
    let narrowed = f.run(&slates, &quota).unwrap();
    assert_eq!(chosen(&original), chosen(&narrowed));
    assert_ne!(changed_source.inputs(), narrowed.inputs());
    let different_world = optimize_bucking_quotas(
        &QuotaRequest {
            slates: &slates,
            quotas: &quota,
        },
        &BuckingContext {
            condition: WorldConditionId(id(90_001)),
            ..f.context()
        },
        QuotaLimits::default(),
    )
    .unwrap();
    assert_ne!(narrowed.inputs(), different_world.inputs());
    assert_ne!(
        narrowed.by_draw()[0].selected()[0].pattern().graph_inputs(),
        different_world.by_draw()[0].selected()[0]
            .pattern()
            .graph_inputs()
    );
}

#[test]
fn search_exhaustion_after_an_incumbent_returns_no_result() {
    let f = Fixture::new();
    let stem = f.direct(100, &[(Some(1), 1, 100), (Some(1), 1, 200)]);
    let slates = [slate(&stem, &[&[1], &[2]])];
    let quotas = [f.quota(1, WideFrac::integer(1))];
    let req = QuotaRequest {
        slates: &slates,
        quotas: &quotas,
    };
    for limit in [0, 1] {
        let err = optimize_bucking_quotas(
            &req,
            &f.context(),
            QuotaLimits {
                search_nodes: limit,
                ..QuotaLimits::default()
            },
        )
        .unwrap_err();
        assert_eq!(err.code().0, 242);
    }
    let r = optimize_bucking_quotas(
        &req,
        &f.context(),
        QuotaLimits {
            search_nodes: 2,
            ..QuotaLimits::default()
        },
    )
    .unwrap();
    assert_eq!(r.search_nodes(), 2);
    assert_eq!(r.by_draw()[0].value().fraction(), &WideFrac::integer(2));
    assert_eq!(
        optimize_bucking_quotas(
            &req,
            &f.context(),
            QuotaLimits {
                work_limit: 0,
                ..QuotaLimits::default()
            }
        )
        .unwrap_err()
        .code()
        .0,
        242
    );
    assert_eq!(
        optimize_bucking_quotas(
            &req,
            &f.context(),
            QuotaLimits {
                search_nodes: MAX_QUOTA_SEARCH_NODES + 1,
                ..QuotaLimits::default()
            }
        )
        .unwrap_err()
        .code()
        .0,
        242
    );
}

#[test]
fn search_budget_is_shared_by_independent_draws() {
    let f = Fixture::new();
    let a = f.direct(100, &[(None, 1, 100)]);
    let mut b = a.clone();
    b.draw = 1;
    let slates = [slate(&a, &[&[1]]), slate(&b, &[&[1]])];
    let req = QuotaRequest {
        slates: &slates,
        quotas: &[],
    };
    assert_eq!(
        optimize_bucking_quotas(
            &req,
            &f.context(),
            QuotaLimits {
                search_nodes: 1,
                ..QuotaLimits::default()
            }
        )
        .unwrap_err()
        .code()
        .0,
        242
    );
    let r = optimize_bucking_quotas(
        &req,
        &f.context(),
        QuotaLimits {
            search_nodes: 2,
            ..QuotaLimits::default()
        },
    )
    .unwrap();
    assert_eq!(r.by_draw().len(), 2);
    assert_eq!(r.search_nodes(), 2);
}

#[test]
fn resource_rosters_repeat_references_and_duplicate_stem_draw_are_bounded() {
    let f = Fixture::new();
    let stem = f.direct(100, &[(None, 1, 100)]);
    assert_eq!(f.run(&[], &[]).unwrap_err().code().0, 110);
    assert_eq!(
        f.run(&[slate(&stem, &[&[1]]), slate(&stem, &[&[1]])], &[])
            .unwrap_err()
            .code()
            .0,
        160
    );
    let many = PatternSlate {
        stem: &stem,
        paths: vec![vec![id(1)]; MAX_PATTERNS_PER_SLATE + 1],
        evidence: source(30_000),
    };
    assert_eq!(f.run(&[many], &[]).unwrap_err().code().0, 242);
    let many_quotas = vec![f.quota(1, WideFrac::integer(0)); MAX_BUCKING_QUOTAS + 1];
    assert_eq!(
        f.run(&[slate(&stem, &[&[1]])], &many_quotas)
            .unwrap_err()
            .code()
            .0,
        242
    );
    let many = PatternSlate {
        stem: &stem,
        paths: vec![
            vec![id(1); MAX_QUOTA_PATH_ITEMS / MAX_PATTERNS_PER_SLATE + 1];
            MAX_PATTERNS_PER_SLATE
        ],
        evidence: source(30_000),
    };
    assert_eq!(f.run(&[many], &[]).unwrap_err().code().0, 242);
}

#[test]
fn repeated_quota_admissions_are_bounded_before_replay_expansion() {
    let mut f = Fixture::new();
    f.mass = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("m".repeat(4096)).unwrap(),
        MassGreen::tags(),
    )
    .unwrap();
    let template = f.direct(100, &[(None, 1, 100)]);
    let stems: Vec<_> = (0..256)
        .map(|draw| {
            let mut stem = template.clone();
            stem.draw = draw;
            stem
        })
        .collect();
    let quotas: Vec<_> = (0..MAX_BUCKING_QUOTAS)
        .map(|i| f.quota(i as u32, WideFrac::integer(0)))
        .collect();
    let err = f.run(&direct_slates(&stems), &quotas).unwrap_err();
    assert_eq!(err.code().0, 242);
}

// Independent Cartesian oracle. It enumerates integer minor-unit values and
// integer two-bucket use, without production fractions, bounds or search state.
fn enumerate(slates: &[Vec<(i128, i128, i128)>], caps: (i128, i128)) -> (i128, Vec<usize>) {
    let mut states = vec![(0i128, 0i128, 0i128, Vec::<usize>::new())];
    for slate in slates {
        let mut next = Vec::new();
        for (value, a, b, path) in states {
            for (index, &(score, qa, qb)) in slate.iter().enumerate() {
                if a + qa <= caps.0 && b + qb <= caps.1 {
                    let mut choices = path.clone();
                    choices.push(index);
                    next.push((value + score, a + qa, b + qb, choices));
                }
            }
        }
        states = next;
    }
    states.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.3.cmp(&b.3)));
    let (value, _, _, choices) = states.remove(0);
    (value, choices)
}

#[test]
fn thirty_two_independent_exhaustive_slate_fixtures_match_values_and_ties() {
    let f = Fixture::new();
    let mut seed = 0x5a17_192bu64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        seed >> 32
    };
    for case in 0..32 {
        let count = (next() % 4 + 1) as usize;
        let caps = ((next() % 4 + 1) as i128, (next() % 4 + 1) as i128);
        let mut specs = Vec::new();
        for _ in 0..count {
            let choices = (next() % 4 + 1) as usize;
            let mut rows = vec![((next() % 401) as i128 - 300, 0, 0)];
            for _ in 1..choices {
                rows.push((
                    (next() % 1601) as i128 - 600,
                    (next() % 3) as i128,
                    (next() % 3) as i128,
                ));
            }
            specs.push(rows);
        }
        let expected = enumerate(&specs, caps);
        let stems: Vec<_> = specs
            .iter()
            .enumerate()
            .map(|(s, rows)| {
                let mut arcs = Vec::new();
                for (i, &(value, a, b)) in rows.iter().enumerate() {
                    arcs.push(f.arc(2 * i as u32 + 1, 0, 1, Some(1), WideFrac::integer(a), value));
                    arcs.push(f.arc(2 * i as u32 + 2, 1, 2, Some(2), WideFrac::integer(b), 0));
                }
                f.stem(100 + s as u32, 2, arcs)
            })
            .collect();
        let slates: Vec<_> = stems
            .iter()
            .zip(&specs)
            .map(|(stem, rows)| PatternSlate {
                stem,
                paths: (0..rows.len())
                    .map(|i| vec![id(2 * i as u32 + 1), id(2 * i as u32 + 2)])
                    .collect(),
                evidence: source(30_000),
            })
            .collect();
        let r = f
            .run(
                &slates,
                &[
                    f.quota(1, WideFrac::integer(caps.0)),
                    f.quota(2, WideFrac::integer(caps.1)),
                ],
            )
            .unwrap();
        assert_eq!(
            r.by_draw()[0].value().fraction(),
            &frac(expected.0, 100),
            "fixture {case}"
        );
        let paths: Vec<_> = expected
            .1
            .iter()
            .map(|&i| vec![id(2 * i as u32 + 1), id(2 * i as u32 + 2)])
            .collect();
        assert_eq!(chosen(&r), paths, "fixture {case}");
    }
}

fn graph_quotas(quotas: &[BuckingQuota]) -> Vec<BuckQuota> {
    quotas
        .iter()
        .map(|quota| BuckQuota {
            destination: quota.destination.clone(),
            capacity: quota.capacity.clone(),
            evidence: quota.evidence.clone(),
        })
        .collect()
}

#[test]
fn complete_direct_slates_agree_with_the_all_graph_quota_solver() {
    let f = Fixture::new();
    let stems = vec![
        f.direct(100, &[(Some(1), 1, 2900), (Some(2), 1, 2300)]),
        f.direct(101, &[(Some(1), 1, 2900), (Some(2), 1, 2300)]),
    ];
    let slates = direct_slates(&stems);
    for capacity in 0..=2 {
        let quotas = [
            f.quota(1, WideFrac::integer(capacity)),
            f.quota(2, WideFrac::integer(2)),
        ];
        let restricted = f.run(&slates, &quotas).unwrap();
        let unrestricted = optimize_bucking_with_quotas(
            &stems,
            &graph_quotas(&quotas),
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let QuotaOutcome::Optimal {
            patterns,
            value,
            used,
        } = &unrestricted[0].outcome
        else {
            panic!("all complete direct patterns have explicit feasible capacities");
        };
        let selected = &restricted.by_draw()[0];
        assert_eq!(selected.value().fraction(), value.fraction());
        assert_eq!(selected.selected().len(), patterns.len());
        for (restricted, unrestricted) in selected.selected().iter().zip(patterns) {
            assert_eq!(restricted.pattern(), unrestricted);
        }
        for (quota, usage) in selected.quotas().iter().zip(used) {
            assert_eq!(quota.allocated(), usage);
        }
    }
}

#[test]
fn restricted_slates_and_required_caps_keep_their_distinct_documented_semantics() {
    let f = Fixture::new();
    let stem = f.direct(100, &[(Some(1), 1, 10_000), (Some(2), 1, 100)]);
    let quotas = [
        f.quota(1, WideFrac::integer(1)),
        f.quota(2, WideFrac::integer(1)),
    ];
    let restricted = f.run(&[slate(&stem, &[&[2]])], &quotas).unwrap();
    let all_graph = optimize_bucking_with_quotas(
        std::slice::from_ref(&stem),
        &graph_quotas(&quotas),
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let QuotaOutcome::Optimal { value, .. } = &all_graph[0].outcome else {
        panic!("both paths have explicit feasible capacities");
    };
    assert_eq!(
        restricted.by_draw()[0].value().fraction(),
        &WideFrac::integer(1)
    );
    assert_eq!(value.fraction(), &WideFrac::integer(100));

    // The graph API explicitly leaves unlisted destinations unrestricted. The
    // slate API requires a finite row for every commercial supplied path.
    let only_pulp = [quotas[1].clone()];
    let all_graph = optimize_bucking_with_quotas(
        std::slice::from_ref(&stem),
        &graph_quotas(&only_pulp),
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let QuotaOutcome::Optimal { value, used, .. } = &all_graph[0].outcome else {
        panic!("the uncapped graph destination remains unrestricted");
    };
    assert_eq!(value.fraction(), &WideFrac::integer(100));
    assert_eq!(used[0].fraction(), &WideFrac::integer(0));
    assert_eq!(
        f.run(&[slate(&stem, &[&[1], &[2]])], &only_pulp)
            .unwrap_err()
            .code()
            .0,
        110
    );
}
