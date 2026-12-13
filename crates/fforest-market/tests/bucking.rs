use fforest_core::{
    canonical,
    ids::{Digest32, EvidenceRef, MarketNodeId, MethodEditionId, RoundingSiteId},
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, Rounding, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    },
    units::{
        Basis, BasisTag, EvidenceClass, ExactQty, MassGreen, MassOvenDry, MeasUnit, MeasurandId,
        MeasuredQty, MerchSpecId, QuantityKind, Ratio, RuleEditionId, UnitRegistry,
    },
};
use fforest_market::{
    market::WorldConditionId,
    woodflow::{
        HaulEvidence,
        bucking::{
            BuckArc, BuckArcInput, BuckDestination, BuckQuota, BuckingContext, BuckingReport,
            MAX_BUCKING_ARCS_PER_STEM, MAX_BUCKING_INPUT_BYTES, MAX_BUCKING_STEMS,
            MAX_BUCKING_VERTICES, QuotaOutcome, SuppliedStem, optimize_bucking,
            optimize_bucking_with_quotas,
        },
    },
};

fn id(n: u32) -> Digest32 {
    let mut bytes = [0; 32];
    bytes[..4].copy_from_slice(&n.to_be_bytes());
    Digest32(bytes)
}
fn proof(n: u32, class: EvidenceClass) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: id(n) },
        class,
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
fn policy() -> Rounding {
    Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("bucking.test.export").unwrap(),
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
                MethodEditionId::new("bucking.fixture.green-tonnes").unwrap(),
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
    fn quantity(&self, q: WideFrac) -> MeasuredQty {
        MeasuredQty::from_fraction(q, MeasUnit(4), self.mass.clone(), &self.registry).unwrap()
    }
    fn input(&self, n: u32, from: u32, to: u32, minor: i128) -> BuckArcInput {
        BuckArcInput {
            id: id(n),
            from_mm: from,
            to_mm: to,
            destination: Some(BuckDestination {
                outlet: MarketNodeId::new("mill-A").unwrap(),
                product: id(5000),
            }),
            quantity: self.quantity(WideFrac::integer(1)),
            netback: self.money(minor),
            evidence: proof(n + 10_000, EvidenceClass::Derived),
        }
    }
    fn arc(&self, n: u32, from: u32, to: u32, minor: i128) -> BuckArc {
        BuckArc::new(self.input(n, from, to, minor), &self.context()).unwrap()
    }
    fn stem(&self, n: u32, start: u32, terminal: u32, arcs: &[(u32, u32, i128)]) -> SuppliedStem {
        SuppliedStem {
            stem: id(n),
            draw: 0,
            weight: Ratio::ONE,
            start_mm: start,
            terminal_mm: terminal,
            arcs: arcs
                .iter()
                .enumerate()
                .map(|(i, &(a, b, v))| self.arc(i as u32 + 1, a, b, v))
                .collect(),
            evidence: proof(n, EvidenceClass::Derived),
        }
    }
    fn run(&self, stems: &[SuppliedStem]) -> BuckingReport {
        optimize_bucking(stems, &self.context(), DEFAULT_WORK_LIMIT).unwrap()
    }
}
fn chosen(result: &BuckingReport) -> Vec<Digest32> {
    result.stems()[0]
        .optimal()
        .arcs()
        .iter()
        .map(|arc| arc.source())
        .collect()
}

#[test]
fn plan_toy_pays_29_while_complete_greedy_pays_23() {
    let f = Fixture::new();
    let stem = f.stem(
        100,
        0,
        4,
        &[
            (0, 1, 700),
            (0, 2, 1800),
            (0, 3, 2300),
            (1, 4, 2200),
            (2, 4, 800),
            (3, 4, 0),
        ],
    );
    let r = f.run(&[stem]);
    assert_eq!(
        r.stems()[0].optimal().value().fraction(),
        &WideFrac::integer(29)
    );
    assert_eq!(
        r.stems()[0].greedy().value().fraction(),
        &WideFrac::integer(23)
    );
    assert_eq!(chosen(&r), vec![id(1), id(4)]);
    assert_eq!(r.by_draw()[0].optimal.fraction(), &WideFrac::integer(29));
}

// Independent oracle: enumerate every complete path, with integer minor-unit
// addition. It uses no DP state, recurrence, WideFrac scores or production keys.
fn exhaustive(start: u32, top: u32, arcs: &[(u32, u32, i128)]) -> (i128, Vec<Digest32>) {
    let mut stack = vec![(start, 0i128, Vec::<usize>::new())];
    let mut complete = Vec::new();
    while let Some((at, value, path)) = stack.pop() {
        if at == top {
            complete.push((value, path));
            continue;
        }
        for (i, &(from, to, score)) in arcs.iter().enumerate() {
            if from == at {
                let mut next = path.clone();
                next.push(i);
                stack.push((to, value + score, next));
            }
        }
    }
    complete.sort_by(|(va, pa), (vb, pb)| {
        vb.cmp(va).then_with(|| {
            let ka: Vec<_> = pa.iter().map(|&i| (arcs[i].1, id(i as u32 + 1))).collect();
            let kb: Vec<_> = pb.iter().map(|&i| (arcs[i].1, id(i as u32 + 1))).collect();
            ka.cmp(&kb)
        })
    });
    let (value, path) = complete
        .into_iter()
        .next()
        .expect("oracle fixture has a complete path");
    (value, path.into_iter().map(|i| id(i as u32 + 1)).collect())
}

#[test]
fn twelve_explicit_dags_match_independent_exhaustive_values_and_paths() {
    let f = Fixture::new();
    type BuckingFixture = (u32, u32, Vec<(u32, u32, i128)>);
    let fixtures: Vec<BuckingFixture> = vec![
        (
            0,
            4,
            vec![
                (0, 1, 700),
                (0, 2, 1800),
                (0, 3, 2300),
                (1, 4, 2200),
                (2, 4, 800),
                (3, 4, 0),
            ],
        ),
        (0, 1, vec![(0, 1, -9)]),
        (0, 3, vec![(0, 1, -2), (1, 3, -3), (0, 3, -6)]),
        (0, 4, vec![(0, 1, 1000), (0, 2, 10), (2, 4, 11)]),
        (0, 4, vec![(0, 1, 1), (1, 4, 9), (0, 2, 5), (2, 4, 5)]),
        (7, 11, vec![(7, 8, 4), (8, 11, 3), (7, 11, 6)]),
        (
            0,
            5,
            vec![(0, 1, 2), (1, 2, -1), (2, 5, 9), (0, 3, 9), (3, 5, 0)],
        ),
        (0, 5, vec![(0, 1, 0), (1, 2, 0), (2, 5, 0), (0, 5, 0)]),
        (
            0,
            5,
            vec![(0, 2, 30), (2, 4, -50), (4, 5, 30), (2, 5, -1), (0, 5, 28)],
        ),
        (0, 3, vec![(0, 1, 10), (0, 1, 11), (1, 3, -1), (0, 3, 9)]),
        (
            0,
            4,
            vec![
                (0, 1, -100),
                (1, 2, 120),
                (2, 4, -10),
                (0, 4, 9),
                (3, 4, 99999),
            ],
        ),
        (
            1,
            6,
            vec![
                (1, 2, 5),
                (1, 3, 4),
                (2, 4, 5),
                (3, 4, 9),
                (4, 6, -3),
                (2, 6, 3),
                (1, 6, 9),
            ],
        ),
    ];
    assert_eq!(fixtures.len(), 12);
    for (n, (start, top, arcs)) in fixtures.iter().enumerate() {
        let (minor, path) = exhaustive(*start, *top, arcs);
        let r = f.run(&[f.stem(200 + n as u32, *start, *top, arcs)]);
        assert_eq!(
            r.stems()[0].optimal().value().fraction(),
            &frac(minor, 100),
            "fixture {n}"
        );
        assert_eq!(chosen(&r), path, "fixture {n}");
    }
}

#[test]
fn generated_dags_match_path_enumeration_and_dp_never_loses_to_greedy() {
    let f = Fixture::new();
    let mut random = 0x43b7_91d2_ee01_6513u64;
    for case in 0..128 {
        let mut arcs = Vec::new();
        for from in 0..6 {
            for to in from + 1..=6 {
                random = random
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                if to == from + 1 || random & 3 != 0 {
                    arcs.push((from, to, ((random >> 17) % 101) as i128 - 50));
                }
            }
        }
        let (minor, path) = exhaustive(0, 6, &arcs);
        let r = f.run(&[f.stem(case + 300, 0, 6, &arcs)]);
        assert_eq!(r.stems()[0].optimal().value().fraction(), &frac(minor, 100));
        assert_eq!(chosen(&r), path);
        assert_ne!(
            r.stems()[0]
                .optimal()
                .value()
                .fraction()
                .cmp(
                    r.stems()[0].greedy().value().fraction(),
                    &mut WorkBudget::default()
                )
                .unwrap(),
            std::cmp::Ordering::Less
        );
    }
}

#[test]
fn full_path_ties_and_destinations_products_and_arc_ids_are_canonical() {
    let f = Fixture::new();
    let mut stem = f.stem(
        20,
        0,
        4,
        &[(0, 1, 0), (1, 3, 10), (3, 4, 0), (1, 2, 10), (2, 4, 0)],
    );
    let expected = f.run(std::slice::from_ref(&stem));
    assert_eq!(chosen(&expected), vec![id(1), id(4), id(5)]);
    stem.arcs.reverse();
    assert_eq!(
        f.run(&[stem]).p8_bytes().unwrap(),
        expected.p8_bytes().unwrap()
    );
    let mut first = f.input(30, 0, 1, 10);
    first.destination.as_mut().unwrap().outlet = MarketNodeId::new("mill-B").unwrap();
    let mut second = f.input(40, 0, 1, 10);
    second.destination.as_mut().unwrap().product = id(2);
    let mut third = second.clone();
    third.id = id(50);
    third.destination.as_mut().unwrap().product = id(1);
    let mut fourth = third.clone();
    fourth.id = id(45);
    let stem = SuppliedStem {
        arcs: [first, second, third, fourth]
            .into_iter()
            .map(|x| BuckArc::new(x, &f.context()).unwrap())
            .collect(),
        ..f.stem(21, 0, 1, &[])
    };
    assert_eq!(chosen(&f.run(&[stem])), vec![id(45)]);
}

#[test]
fn negative_complete_paths_are_not_replaced_by_an_implicit_zero_sink() {
    let f = Fixture::new();
    let stem = f.stem(10, 0, 2, &[(0, 1, -100), (1, 2, -100), (0, 2, -300)]);
    let r = f.run(std::slice::from_ref(&stem));
    assert_eq!(r.by_draw()[0].optimal.fraction(), &WideFrac::integer(-2));
    let mut waste = f.input(99, 0, 2, 0);
    waste.destination = None;
    let mut with_waste = stem;
    with_waste
        .arcs
        .push(BuckArc::new(waste, &f.context()).unwrap());
    let r = f.run(&[with_waste]);
    assert!(r.by_draw()[0].optimal.fraction().is_zero());
    assert!(r.stems()[0].optimal().arcs()[0].destination().is_none());
}

#[test]
fn greedy_uses_complete_paths_and_never_fabricates_a_dead_end_completion() {
    let f = Fixture::new();
    let r = f.run(&[f.stem(10, 0, 4, &[(0, 1, 99999), (0, 2, 10), (2, 4, -1)])]);
    assert_eq!(r.by_draw()[0].greedy.fraction(), &frac(9, 100));
    let unreachable = f.stem(11, 0, 4, &[(0, 1, 20), (2, 4, 30)]);
    assert_eq!(
        optimize_bucking(&[unreachable], &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn quantity_and_value_weights_are_exact_and_round_only_on_explicit_export() {
    let f = Fixture::new();
    let mut stem = f.stem(10, 0, 2, &[(0, 1, 1), (1, 2, 1)]);
    stem.weight = Ratio::new(1, 3).unwrap();
    let r = f.run(&[stem]);
    let p = r.stems()[0].optimal();
    assert_eq!(p.value().fraction(), &frac(1, 150));
    assert!(
        p.arcs()
            .iter()
            .all(|a| a.quantity().fraction() == &frac(1, 3))
    );
    let (cash, record) = p
        .value()
        .to_money(&policy(), &f.context(), DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(cash.mantissa, 1);
    assert_eq!(record.input, frac(1, 150).to_bytes());
    assert_eq!(p.value().fraction(), &frac(1, 150));
}

#[test]
fn alternative_draws_stay_separate_and_duplicate_stem_draw_refuses_160() {
    let f = Fixture::new();
    let a = f.stem(10, 0, 1, &[(0, 1, 100)]);
    let mut b = a.clone();
    b.draw = 1;
    b.weight = Ratio::new(3, 1).unwrap();
    let mut c = a.clone();
    c.stem = id(11);
    let r = f.run(&[b.clone(), c, a.clone()]);
    assert_eq!(r.by_draw().len(), 2);
    assert_eq!(r.by_draw()[0].optimal.fraction(), &WideFrac::integer(2));
    assert_eq!(r.by_draw()[1].optimal.fraction(), &WideFrac::integer(3));
    assert_eq!(
        optimize_bucking(&[a.clone(), a], &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        160
    );
}

#[test]
fn unused_negative_or_disconnected_arcs_still_require_full_money_context() {
    let mut f = Fixture::new();
    let other = f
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
        (f.usd.clone(), other, 115),
    ] {
        let mut stem = f.stem(10, 0, 3, &[(0, 3, 100)]);
        let mut invalid = f.input(90, 1, 2, -100);
        invalid.netback =
            Money::from_minor_units(-100, unit, basis, &f.bases, &f.currencies).unwrap();
        stem.arcs.push(BuckArc::new(invalid, &f.context()).unwrap());
        assert_eq!(
            optimize_bucking(&[stem], &f.context(), DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            code
        );
    }
}

#[test]
fn unused_arc_quantity_basis_and_method_are_not_ignored() {
    let f = Fixture::new();
    let other_method = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("other-method").unwrap(),
        MassGreen::tags(),
    )
    .unwrap();
    let other_basis = MeasurandId::new(
        QuantityKind::Mass,
        f.mass.method.clone(),
        MassOvenDry::tags(),
    )
    .unwrap();
    for (measurand, code) in [(other_method, 113), (other_basis, 105)] {
        let mut stem = f.stem(10, 0, 3, &[(0, 3, 100)]);
        let mut invalid = f.input(90, 1, 2, -100);
        invalid.quantity =
            MeasuredQty::from_fraction(WideFrac::integer(1), MeasUnit(4), measurand, &f.registry)
                .unwrap();
        stem.arcs.push(BuckArc::new(invalid, &f.context()).unwrap());
        assert_eq!(
            optimize_bucking(&[stem], &f.context(), DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            code
        );
    }
}

#[test]
fn immutable_unit_and_accounting_definitions_are_rechecked_at_use_and_export() {
    let f = Fixture::new();
    let stem = f.stem(10, 0, 1, &[(0, 1, 100)]);
    let source = include_str!("../../../registries/units.toml")
        .replace("si = \"1000/1\"", "si = \"2000/1\"");
    let changed = UnitRegistry::parse(source.as_bytes()).unwrap();
    let context = BuckingContext {
        quantities: &changed,
        ..f.context()
    };
    assert_eq!(
        optimize_bucking(std::slice::from_ref(&stem), &context, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        109
    );
    let r = f.run(std::slice::from_ref(&stem));
    let currency = FaUnitScales::from_rows([(f.usd.clone(), 3)]).unwrap();
    let context = BuckingContext {
        currency_units: &currency,
        ..f.context()
    };
    assert_eq!(
        optimize_bucking(&[stem], &context, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        115
    );
    assert_eq!(
        r.by_draw()[0]
            .optimal
            .to_money(&policy(), &context, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        115
    );
}

fn log_registry(pin: &str, merch_rule: &str) -> UnitRegistry {
    UnitRegistry::parse(format!("{}\n[[rule_edition]]\nid=\"fixture-doyle-v1\"\nfamily=\"doyle\"\nsource=\"urn:fixture:rule\"\nsha256=\"{pin}\"\n\
        [[rule_edition]]\nid=\"fixture-doyle-v2\"\nfamily=\"doyle\"\nsource=\"urn:fixture:rule-v2\"\nsha256=\"{pin}\"\n\
        [[merch_spec]]\nid=\"fixture-merch\"\nrule_edition=\"{merch_rule}\"\nlimits=[]\ndeductions=[]\n",include_str!("../../../registries/units.toml")).as_bytes()).unwrap()
}
#[test]
fn imported_log_rule_definitions_are_retained_and_never_silently_reinterpreted() {
    let f = Fixture::new();
    let original = log_registry(&"11".repeat(32), "fixture-doyle-v1");
    let ctx = BuckingContext {
        quantities: &original,
        ..f.context()
    };
    let measurand = MeasurandId::new(
        QuantityKind::LogScaleBoardFeet,
        MethodEditionId::new("imported-log-tally").unwrap(),
        [
            BasisTag::Rule(RuleEditionId("fixture-doyle-v1".into())),
            BasisTag::Merch(MerchSpecId("fixture-merch".into())),
        ]
        .into_iter()
        .collect(),
    )
    .unwrap();
    let mut input = f.input(1, 0, 1, 100);
    input.quantity =
        MeasuredQty::from_fraction(frac(7, 3), MeasUnit(16), measurand, &original).unwrap();
    let mut stem = f.stem(10, 0, 1, &[]);
    stem.arcs = vec![BuckArc::new(input, &ctx).unwrap()];
    let r = optimize_bucking(std::slice::from_ref(&stem), &ctx, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(
        r.stems()[0].optimal().arcs()[0].quantity().fraction(),
        &frac(7, 3)
    );
    let bytes = r.p8_bytes().unwrap();
    let text = std::str::from_utf8(&bytes).unwrap();
    assert!(text.contains("urn:fixture:rule"));
    assert!(text.contains(&"11".repeat(32)));
    let changed = log_registry(&"22".repeat(32), "fixture-doyle-v1");
    assert_eq!(
        optimize_bucking(
            std::slice::from_ref(&stem),
            &BuckingContext {
                quantities: &changed,
                ..f.context()
            },
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        109
    );
    let changed = log_registry(&"11".repeat(32), "fixture-doyle-v2");
    assert_eq!(
        optimize_bucking(
            &[stem],
            &BuckingContext {
                quantities: &changed,
                ..f.context()
            },
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        106
    );
}

#[test]
fn binary64_origin_negative_quantity_and_invalid_arcs_refuse_at_admission() {
    let f = Fixture::new();
    let mut input = f.input(1, 0, 1, 1);
    input.quantity = MeasuredQty::from_f64(
        1.0,
        MeasUnit(4),
        f.mass.clone(),
        &f.registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(BuckArc::new(input, &f.context()).unwrap_err().code().0, 121);
    let mut input = f.input(1, 0, 1, 1);
    input.quantity = f.quantity(WideFrac::integer(-1));
    assert_eq!(BuckArc::new(input, &f.context()).unwrap_err().code().0, 110);
    assert_eq!(
        BuckArc::new(f.input(1, 1, 1, 1), &f.context())
            .unwrap_err()
            .code()
            .0,
        110
    );
    assert_eq!(
        BuckArc::new(f.input(1, 2, 1, 1), &f.context())
            .unwrap_err()
            .code()
            .0,
        110
    );
    let mut input = f.input(1, 0, 1, 1);
    input.destination.as_mut().unwrap().outlet = MarketNodeId("".into());
    assert_eq!(BuckArc::new(input, &f.context()).unwrap_err().code().0, 218);
}

#[test]
fn all_selection_evidence_is_retained_and_influences_pattern_identity() {
    let f = Fixture::new();
    let mut stem = f.stem(10, 0, 2, &[(0, 2, 100), (0, 1, -100), (1, 2, 0)]);
    let mut loser = stem.arcs[1].input().clone();
    loser.evidence.class = EvidenceClass::Assumed;
    stem.arcs[1] = BuckArc::new(loser.clone(), &f.context()).unwrap();
    let r = f.run(std::slice::from_ref(&stem));
    assert_eq!(r.stems()[0].optimal().evidence(), &EvidenceClass::Assumed);
    assert!(
        r.stems()[0]
            .optimal()
            .arcs()
            .iter()
            .all(|arc| arc.evidence() == &EvidenceClass::Assumed)
    );
    loser.evidence.source.digest = id(777);
    stem.arcs[1] = BuckArc::new(loser, &f.context()).unwrap();
    let changed = f.run(&[stem]);
    assert_eq!(
        changed.by_draw()[0].optimal.fraction(),
        r.by_draw()[0].optimal.fraction()
    );
    assert_ne!(changed.inputs(), r.inputs());
    assert_ne!(
        changed.stems()[0].optimal().digest().unwrap(),
        r.stems()[0].optimal().digest().unwrap()
    );
}

#[test]
fn replay_bytes_are_permutation_stable_and_include_full_inputs() {
    let f = Fixture::new();
    let mut stems = vec![
        f.stem(10, 0, 2, &[(0, 1, 10), (1, 2, 20), (0, 2, 29)]),
        f.stem(11, 0, 1, &[(0, 1, 50)]),
    ];
    let before = f.run(&stems).p8_bytes().unwrap();
    stems.reverse();
    for stem in &mut stems {
        stem.arcs.reverse();
    }
    let after = f.run(&stems).p8_bytes().unwrap();
    assert_eq!(before, after);
    assert_eq!(
        canonical::encode(&canonical::decode(&before).unwrap()).unwrap(),
        before
    );
    let text = std::str::from_utf8(&before).unwrap();
    assert!(text.contains("money_context"));
    assert!(text.contains("admission"));
    assert!(text.contains("no joint quotas"));
}

#[test]
fn resources_duplicate_arcs_bounds_and_nonpositive_weight_refuse_atomically() {
    let f = Fixture::new();
    let stem = f.stem(10, 0, 1, &[(0, 1, 100)]);
    assert_eq!(
        optimize_bucking(std::slice::from_ref(&stem), &f.context(), 0)
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert_eq!(
        optimize_bucking(
            &vec![stem.clone(); MAX_BUCKING_STEMS + 1],
            &f.context(),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        242
    );
    let mut many = stem.clone();
    many.arcs = vec![many.arcs[0].clone(); MAX_BUCKING_ARCS_PER_STEM + 1];
    assert_eq!(
        optimize_bucking(&[many], &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        242
    );
    let mut duplicate = stem.clone();
    duplicate.arcs.push(duplicate.arcs[0].clone());
    assert_eq!(
        optimize_bucking(&[duplicate], &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        218
    );
    let mut outside = stem.clone();
    outside.arcs.push(f.arc(2, 2, 3, -100));
    assert_eq!(
        optimize_bucking(&[outside], &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
    let mut no_weight = stem.clone();
    no_weight.weight = Ratio::ZERO;
    assert_eq!(
        optimize_bucking(&[no_weight], &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
    let arcs: Vec<_> = (0..MAX_BUCKING_VERTICES as u32)
        .map(|i| (i, i + 1, 1))
        .collect();
    let too_many_vertices = f.stem(30, 0, MAX_BUCKING_VERTICES as u32, &arcs);
    assert_eq!(
        optimize_bucking(&[too_many_vertices], &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        242
    );
}

#[test]
fn exact_sum_can_exceed_minor_unit_storage_until_the_explicit_export() {
    let f = Fixture::new();
    let r = f.run(&[f.stem(10, 0, 2, &[(0, 1, i128::MAX), (1, 2, i128::MAX)])]);
    let expected = frac(i128::MAX, 100)
        .mul(&WideFrac::integer(2), &mut WorkBudget::default())
        .unwrap();
    assert_eq!(r.by_draw()[0].optimal.fraction(), &expected);
    assert_eq!(
        r.by_draw()[0]
            .optimal
            .to_money(&policy(), &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        111
    );
}

#[test]
fn positive_value_scaling_preserves_pattern_and_new_destination_cannot_reduce_it() {
    let f = Fixture::new();
    let mut stem = f.stem(
        10,
        0,
        3,
        &[(0, 1, 100), (1, 3, 200), (0, 2, 250), (2, 3, 40)],
    );
    let before = f.run(std::slice::from_ref(&stem));
    for arc in &mut stem.arcs {
        let mut input = arc.input().clone();
        input.netback = f.money(input.netback.mantissa * 7);
        *arc = BuckArc::new(input, &f.context()).unwrap();
    }
    let scaled = f.run(std::slice::from_ref(&stem));
    assert_eq!(chosen(&scaled), chosen(&before));
    assert_eq!(
        scaled.by_draw()[0].optimal.fraction(),
        &WideFrac::integer(21)
    );
    let mut input = f.input(999, 0, 3, 2200);
    input.destination.as_mut().unwrap().outlet = MarketNodeId::new("mill-new").unwrap();
    stem.arcs.push(BuckArc::new(input, &f.context()).unwrap());
    assert_eq!(
        f.run(&[stem]).by_draw()[0].optimal.fraction(),
        &WideFrac::integer(22)
    );
}

#[test]
fn canonical_byte_budget_counts_every_repeated_arc_before_expansion() {
    let f = Fixture::new();
    let mut input = f.input(1, 0, 1, 1);
    input.destination.as_mut().unwrap().outlet = MarketNodeId::new("a".repeat(4000)).unwrap();
    let arc = BuckArc::new(input, &f.context()).unwrap();
    let stem = SuppliedStem {
        arcs: vec![arc; MAX_BUCKING_ARCS_PER_STEM],
        ..f.stem(10, 0, 1, &[])
    };
    assert_eq!(
        optimize_bucking(&[stem], &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        242
    );
}

#[test]
fn identical_draw_numbers_in_distinct_world_conditions_have_distinct_identity() {
    let f = Fixture::new();
    let stem = f.stem(10, 0, 1, &[(0, 1, 100)]);
    let before = f.run(std::slice::from_ref(&stem));
    let context = BuckingContext {
        condition: WorldConditionId(id(90_001)),
        ..f.context()
    };
    let after = optimize_bucking(&[stem], &context, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(
        before.by_draw()[0].optimal.fraction(),
        after.by_draw()[0].optimal.fraction()
    );
    assert_ne!(before.inputs(), after.inputs());
    assert_ne!(
        before.stems()[0].optimal().graph_inputs(),
        after.stems()[0].optimal().graph_inputs()
    );
    assert_ne!(
        before.stems()[0].optimal().digest().unwrap(),
        after.stems()[0].optimal().digest().unwrap()
    );
}

#[test]
fn mass_without_a_positive_physical_definition_is_not_admitted() {
    let f = Fixture::new();
    for si in ["", "si=\"0/1\"\n", "si=\"-1/1\"\n"] {
        let text = format!(
            "{}\n[[unit]]\nid=100\ndimension=\"Mass\"\n{si}bases=[]\n",
            include_str!("../../../registries/units.toml")
        );
        let registry = match UnitRegistry::parse(text.as_bytes()) {
            Ok(registry) => registry,
            Err(_) if !si.is_empty() => continue, // Registry already rejects nonpositive SI.
            Err(error) => panic!("omitted-SI fixture must reach the bucking guard: {error}"),
        };
        let context = BuckingContext {
            quantities: &registry,
            ..f.context()
        };
        let mut input = f.input(1, 0, 1, 100);
        input.quantity = MeasuredQty::from_exact(
            ExactQty::new(1, 0, MeasUnit(100)),
            f.mass.clone(),
            &registry,
            &mut WorkBudget::default(),
        )
        .unwrap();
        assert_eq!(BuckArc::new(input, &context).unwrap_err().code().0, 107);
    }
}

fn quota_stem(f: &Fixture, n: u32, draw: u32) -> SuppliedStem {
    let mut saw = f.input(1, 0, 2, 2900);
    saw.destination.as_mut().unwrap().product = id(5000);
    let mut pulp = f.input(2, 0, 2, 2300);
    pulp.destination.as_mut().unwrap().product = id(5001);
    SuppliedStem {
        draw,
        arcs: vec![
            BuckArc::new(saw, &f.context()).unwrap(),
            BuckArc::new(pulp, &f.context()).unwrap(),
        ],
        ..f.stem(n, 0, 2, &[])
    }
}

fn quota(f: &Fixture, product: u32, cap: WideFrac) -> BuckQuota {
    BuckQuota {
        destination: BuckDestination {
            outlet: MarketNodeId::new("mill-A").unwrap(),
            product: id(product),
        },
        capacity: f.quantity(cap),
        evidence: proof(9000, EvidenceClass::Assumed),
    }
}

#[test]
fn one_saw_quota_is_shared_across_stems_and_resets_between_draws() {
    let f = Fixture::new();
    let mut stems = vec![
        quota_stem(&f, 10, 1),
        quota_stem(&f, 11, 0),
        quota_stem(&f, 10, 0),
    ];
    let limits = [quota(&f, 5000, WideFrac::integer(1))];
    let reports =
        optimize_bucking_with_quotas(&stems, &limits, &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(reports.len(), 2);
    for (report, total) in reports.iter().zip([52, 29]) {
        let QuotaOutcome::Optimal {
            patterns,
            value,
            used,
        } = &report.outcome
        else {
            panic!("feasible fixture")
        };
        assert_eq!(value.fraction(), &WideFrac::integer(total));
        assert_eq!(used[0].fraction(), &WideFrac::integer(1));
        assert_eq!(patterns[0].arcs()[0].source(), id(1));
        if report.draw == 0 {
            assert_eq!(patterns[1].arcs()[0].source(), id(2));
        }
        assert_eq!(report.evidence, EvidenceClass::Assumed);
    }
    stems.reverse();
    for stem in &mut stems {
        stem.arcs.reverse();
    }
    let reordered =
        optimize_bucking_with_quotas(&stems, &limits, &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(reordered, reports);
}

#[test]
fn quota_dp_matches_joint_exhaustion_with_fractional_weights_and_alt_cut_stations() {
    let f = Fixture::new();
    let mut stems = vec![quota_stem(&f, 10, 0), quota_stem(&f, 11, 0)];
    // New pattern: two saw arcs totaling $32 and 2 quota units per weight-one stem.
    for stem in &mut stems {
        stem.arcs
            .extend([f.arc(3, 0, 1, 1700), f.arc(4, 1, 2, 1500)]);
    }
    stems[0].weight = Ratio::new(1, 2).unwrap();
    // Independent oracle enumerates all 3 x 3 complete path pairs in half units.
    let options = [(29, 1, 0), (23, 0, 1), (32, 2, 0)];
    for saw in 0..=6 {
        for pulp in 0..=3 {
            let mut best = None;
            for &(av, a_saw, a_pulp) in &options {
                for &(bv, b_saw, b_pulp) in &options {
                    if a_saw + 2 * b_saw <= saw && a_pulp + 2 * b_pulp <= pulp {
                        best = best.max(Some(av + 2 * bv));
                    }
                }
            }
            let limits = [
                quota(&f, 5001, frac(pulp, 2)),
                quota(&f, 5000, frac(saw, 2)),
            ];
            let reports =
                optimize_bucking_with_quotas(&stems, &limits, &f.context(), DEFAULT_WORK_LIMIT)
                    .unwrap();
            match (&reports[0].outcome, best) {
                (QuotaOutcome::Optimal { value, used, .. }, Some(expected)) => {
                    assert_eq!(value.fraction(), &frac(expected, 2));
                    for (used, limit) in used.iter().zip(&reports[0].quotas) {
                        assert_ne!(
                            used.fraction()
                                .cmp(limit.capacity.fraction(), &mut WorkBudget::default())
                                .unwrap(),
                            std::cmp::Ordering::Greater
                        );
                    }
                }
                (QuotaOutcome::Infeasible, None) => {}
                pair => panic!("independent oracle disagrees: {pair:?}"),
            }
        }
    }
}

#[test]
fn malformed_cap_graph_and_exhausted_work_are_distinct_from_infeasibility() {
    let f = Fixture::new();
    let stem = quota_stem(&f, 10, 0);
    let cap = quota(&f, 5000, WideFrac::integer(0));
    let run = |stems: &[SuppliedStem], caps: &[BuckQuota], work_limit| {
        optimize_bucking_with_quotas(stems, caps, &f.context(), work_limit)
    };
    assert_eq!(
        run(
            std::slice::from_ref(&stem),
            &[cap.clone(), cap.clone()],
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        110
    );
    assert_eq!(
        run(std::slice::from_ref(&stem), std::slice::from_ref(&cap), 0)
            .unwrap_err()
            .code()
            .0,
        242
    );
    let mut invalid = cap.clone();
    invalid.capacity = f.quantity(WideFrac::integer(-1));
    assert_eq!(
        run(std::slice::from_ref(&stem), &[invalid], DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
    let broken = f.stem(20, 0, 4, &[(0, 1, 100)]);
    assert_eq!(
        run(&[stem, broken], &[cap], DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn ample_capacity_certifies_the_optimum_without_enumerating_usage_subsets() {
    let f = Fixture::new();
    let mut stem = f.stem(10, 0, 15, &[]);
    // The 15 two-way cuts admit 32,768 different sawlog totals. The sparse
    // frontier alone exceeds its 8,192-state budget. Every preferred arc fits.
    for station in 0..15 {
        let mut saw = f.input(2 * station + 1, station, station + 1, 200);
        saw.quantity = f.quantity(WideFrac::integer(1_i128 << station));
        let mut pulp = f.input(2 * station + 2, station, station + 1, 100);
        pulp.destination.as_mut().unwrap().product = id(5001);
        stem.arcs.push(BuckArc::new(saw, &f.context()).unwrap());
        stem.arcs.push(BuckArc::new(pulp, &f.context()).unwrap());
    }
    let capacity = WideFrac::integer((1_i128 << 15) - 1);
    let caps = [quota(&f, 5000, capacity.clone())];
    let reports =
        optimize_bucking_with_quotas(&[stem], &caps, &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    let QuotaOutcome::Optimal {
        patterns,
        value,
        used,
    } = &reports[0].outcome
    else {
        panic!("all preferred arcs fit");
    };
    assert_eq!(value.fraction(), &WideFrac::integer(30));
    assert_eq!(used[0].fraction(), &capacity);
    assert_eq!(patterns[0].arcs().len(), 15);
    for (i, arc) in patterns[0].arcs().iter().enumerate() {
        assert_eq!(arc.source(), id(2 * i as u32 + 1));
    }
}

#[test]
fn quota_fallback_can_reach_the_bound_via_a_different_equal_value_path() {
    let f = Fixture::new();
    let mut stem = quota_stem(&f, 10, 0);
    let mut pulp = stem.arcs[1].input().clone();
    pulp.netback = f.money(2900);
    stem.arcs[1] = BuckArc::new(pulp, &f.context()).unwrap();
    assert_eq!(chosen(&f.run(std::slice::from_ref(&stem))), vec![id(1)]);

    let caps = [quota(&f, 5000, WideFrac::integer(0))];
    let reports =
        optimize_bucking_with_quotas(&[stem], &caps, &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    let QuotaOutcome::Optimal {
        patterns,
        value,
        used,
    } = &reports[0].outcome
    else {
        panic!("equally valuable pulp arc is feasible");
    };
    assert_eq!(value.fraction(), &WideFrac::integer(29));
    assert_eq!(used[0].fraction(), &WideFrac::integer(0));
    assert_eq!(patterns[0].arcs()[0].source(), id(2));
}

fn quota_output_fixture(
    f: &Fixture,
    draws: usize,
    metadata_len: usize,
    constrained: bool,
) -> (UnitRegistry, Vec<SuppliedStem>, Vec<BuckQuota>) {
    let rule = format!("rule-{}", "r".repeat(metadata_len));
    let merch = format!("merch-{}", "s".repeat(metadata_len));
    let method = format!("method-{}", "m".repeat(metadata_len));
    let source = format!("urn:fixture:{}", "t".repeat(metadata_len));
    let registry = UnitRegistry::parse(format!(
        "{}\n[[rule_edition]]\nid=\"{rule}\"\nfamily=\"doyle\"\nsource=\"{source}\"\nsha256=\"{}\"\n\
        [[merch_spec]]\nid=\"{merch}\"\nrule_edition=\"{rule}\"\nlimits=[]\ndeductions=[]\n",
        include_str!("../../../registries/units.toml"), "11".repeat(32),
    ).as_bytes()).unwrap();
    let measurand = MeasurandId::new(
        QuantityKind::LogScaleBoardFeet,
        MethodEditionId::new(method).unwrap(),
        [
            BasisTag::Rule(RuleEditionId(rule)),
            BasisTag::Merch(MerchSpecId(merch)),
        ]
        .into_iter()
        .collect(),
    )
    .unwrap();
    let quantity = |value| {
        MeasuredQty::from_fraction(
            WideFrac::integer(value),
            MeasUnit(16),
            measurand.clone(),
            &registry,
        )
        .unwrap()
    };
    let context = BuckingContext {
        quantities: &registry,
        ..f.context()
    };
    let mut waste = f.input(2, 0, 1, -100);
    waste.destination = None;
    waste.quantity = quantity(1);
    let mut arcs = Vec::new();
    if constrained {
        // The unconstrained preferred path exceeds the first zero cap, so a
        // feasible request must use the sparse fallback's explicit waste arc.
        let mut commercial = f.input(1, 0, 1, 100);
        commercial.quantity = quantity(1);
        arcs.push(BuckArc::new(commercial, &context).unwrap());
    }
    arcs.push(BuckArc::new(waste, &context).unwrap());
    let template = SuppliedStem {
        arcs,
        ..f.stem(10, 0, 1, &[])
    };
    let stems = (0..draws)
        .map(|draw| SuppliedStem {
            draw: draw as u32,
            ..template.clone()
        })
        .collect();
    let quotas = (0..8)
        .map(|index| BuckQuota {
            destination: BuckDestination {
                outlet: MarketNodeId::new("mill-A").unwrap(),
                product: id(5000 + index),
            },
            capacity: quantity(0),
            evidence: proof(9000 + index, EvidenceClass::Assumed),
        })
        .collect();
    (registry, stems, quotas)
}

#[test]
fn graph_quota_output_preflight_bounds_both_fast_path_and_sparse_fallback() {
    let f = Fixture::new();
    for constrained in [false, true] {
        let (registry, stems, quotas) =
            quota_output_fixture(&f, MAX_BUCKING_STEMS, 3072, constrained);
        // The original request is legal and below the existing graph byte cap.
        // It is repeating the full capacity/usage admissions across draws that
        // exceeds the new output bound, not a malformed row or large graph.
        let graph_bytes: usize = stems
            .iter()
            .flat_map(|stem| &stem.arcs)
            .map(|arc| arc.inputs_p8().len())
            .sum();
        assert!(graph_bytes < MAX_BUCKING_INPUT_BYTES);
        let error = optimize_bucking_with_quotas(
            &stems,
            &quotas,
            &BuckingContext {
                quantities: &registry,
                ..f.context()
            },
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
        assert_eq!(error.code().0, 242);
        assert!(error.detail.contains("quota and pattern output exceeds"));
    }
}

#[test]
fn long_admissions_remain_supported_below_the_repeated_output_bound() {
    let f = Fixture::new();
    for constrained in [false, true] {
        let (registry, stems, quotas) = quota_output_fixture(&f, 4, 3072, constrained);
        let reports = optimize_bucking_with_quotas(
            &stems,
            &quotas,
            &BuckingContext {
                quantities: &registry,
                ..f.context()
            },
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(reports.len(), 4);
        for report in reports {
            let QuotaOutcome::Optimal {
                patterns,
                value,
                used,
            } = report.outcome
            else {
                panic!("explicit waste path is feasible")
            };
            assert_eq!(value.fraction(), &WideFrac::integer(-1));
            assert_eq!(patterns.len(), 1);
            assert_eq!(patterns[0].arcs()[0].source(), id(2));
            assert_eq!(report.quotas, quotas);
            for (used, quota) in used.iter().zip(&quotas) {
                assert_eq!(used, &quota.capacity);
                assert!(used.measurand().method.as_str().len() > 3000);
            }
        }
    }
}

#[test]
fn compact_quota_outputs_still_support_the_full_draw_roster() {
    let f = Fixture::new();
    for constrained in [false, true] {
        let (registry, stems, quotas) =
            quota_output_fixture(&f, MAX_BUCKING_STEMS, 12, constrained);
        let reports = optimize_bucking_with_quotas(
            &stems,
            &quotas,
            &BuckingContext {
                quantities: &registry,
                ..f.context()
            },
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(reports.len(), MAX_BUCKING_STEMS);
        for (draw, report) in reports.iter().enumerate() {
            assert_eq!(report.draw, draw as u32);
            let QuotaOutcome::Optimal {
                patterns,
                value,
                used,
            } = &report.outcome
            else {
                panic!("explicit waste path is feasible")
            };
            assert_eq!(value.fraction(), &WideFrac::integer(-1));
            assert_eq!(patterns[0].arcs()[0].source(), id(2));
            assert!(used.iter().all(|quantity| quantity.fraction().is_zero()));
        }
    }
}
