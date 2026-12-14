use fforest_core::{
    ids::{Digest32, MethodEditionId, RoundingSiteId, SupportRef},
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, Rounding, RoundingInput, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WideInt, WorkBudget},
    },
    units::{
        Basis, BasisTag, ExactQty, MassGreen, MassOvenDry, MeasUnit, MeasurandId, MeasuredQty,
        MerchSpecId, QuantityKind, Ratio, RuleEditionId, UnitRegistry,
    },
};
use fforest_market::market::{
    ClearOutcome, ClearResult, MAX_CURVE_KNOTS, MarketContext, MarketError, NotCalibrated,
    PiecewiseCurve, PriceBasis, RoundedClearOutcome, WorldConditionId, partial_eq,
    partial_eq_with_capacity,
};

const TONNE: MeasUnit = MeasUnit(4);

struct Fixture {
    quantities: UnitRegistry,
    currencies: FaUnitScales,
    bases: MoneyBasisBook,
    usd: FaUnitRef,
    basis: MoneyBasisId,
    condition: WorldConditionId,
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
            quantities: UnitRegistry::embedded().unwrap(),
            currencies,
            bases,
            usd,
            basis,
            condition: WorldConditionId(Digest32::derive(
                "market-clearing-test",
                b"assumed-curves",
            )),
        }
    }

    fn context(&self) -> MarketContext<'_> {
        MarketContext {
            quantities: &self.quantities,
            money_bases: &self.bases,
            currency_units: &self.currencies,
        }
    }

    fn support(&self) -> SupportRef {
        SupportRef(Digest32::derive("market-clearing-test", b"fixture-basket"))
    }

    fn measurand(&self) -> MeasurandId {
        MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("fixture-green-tonnes-v1").unwrap(),
            MassGreen::tags(),
        )
        .unwrap()
    }

    fn price_basis(&self) -> PriceBasis {
        PriceBasis::new(
            self.support(),
            qty(1),
            self.measurand(),
            &self.quantities,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }

    fn money(&self, cents: i128) -> Money {
        Money::from_minor_units(
            cents,
            self.usd.clone(),
            self.basis,
            &self.bases,
            &self.currencies,
        )
        .unwrap()
    }

    fn curve(&self, points: &[(i128, i128)]) -> PiecewiseCurve {
        self.curve_on(self.price_basis(), points)
    }

    fn curve_on(&self, basis: PriceBasis, points: &[(i128, i128)]) -> PiecewiseCurve {
        PiecewiseCurve::new(
            basis,
            points
                .iter()
                .map(|&(q, cents)| (qty(q), self.money(cents)))
                .collect(),
            &self.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }

    fn clear(&self, supply: &PiecewiseCurve, demand: &PiecewiseCurve) -> ClearResult {
        partial_eq(
            supply,
            demand,
            self.condition,
            &self.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
}

fn qty(n: i128) -> ExactQty {
    ExactQty::new(n, 0, TONNE)
}
fn fraction(n: i64, d: u64) -> WideFrac {
    WideFrac::from_ratio(Ratio::from_parts(n, d).unwrap())
}
fn parse_fraction(text: &str) -> WideFrac {
    let (n, d) = text.split_once('/').unwrap();
    WideFrac::new(
        WideInt::from_i128(n.parse().unwrap()),
        WideInt::from_i128(d.parse().unwrap()),
        &mut WorkBudget::default(),
    )
    .unwrap()
}
fn policy(scale: u8) -> Rounding {
    Rounding {
        rule: RoundingRule::HalfEven,
        scale,
        site: RoundingSiteId::new("market-test.export").unwrap(),
    }
}
fn code(error: MarketError) -> u16 {
    error.code().expect("catalogue refusal").0
}
fn crossing(value: &ClearResult) -> (&WideFrac, &WideFrac) {
    match value.outcome() {
        ClearOutcome::Cleared { q, p } => (q.fraction(), p.fraction()),
        other => panic!("expected crossing: {other:?}"),
    }
}

#[test]
fn external_limit_clips_the_domain_without_moving_knots() {
    let f = Fixture::new();
    let s = f.curve(&[(0, 1000), (25, 1250), (150, 2500)]);
    let d = f.curve(&[(0, 4000), (60, 2800), (150, 1000)]);
    let uncapped = f.clear(&s, &d);
    for q in [0, 1, 25, 26, 60, 99, 100, 101, 150, 1000] {
        let cap =
            MeasuredQty::from_fraction(WideFrac::integer(q), TONNE, f.measurand(), &f.quantities)
                .unwrap();
        let result =
            partial_eq_with_capacity(&s, &d, &cap, f.condition, &f.context(), DEFAULT_WORK_LIMIT)
                .unwrap();
        assert_eq!(result.capacity(), Some(&cap));
        assert_eq!((result.supply(), result.demand()), (&s, &d));
        if q >= 100 {
            assert_eq!(result.outcome(), uncapped.outcome());
        } else {
            let ClearOutcome::CapacityBound {
                q_max,
                band: (lo, hi),
            } = result.outcome()
            else {
                panic!("expected a capacity bound at {q}");
            };
            assert_eq!(q_max, &cap);
            assert_eq!(lo.fraction(), &fraction(100 + q as i64, 10));
            assert_eq!(hi.fraction(), &fraction(200 - q as i64, 5));
        }
    }
    assert_eq!(uncapped.capacity(), None);
}

#[test]
fn external_limit_validates_before_no_trade_and_respects_nonmonotone_curves() {
    let f = Fixture::new();
    let s = f.curve(&[(0, 400), (2, 0), (3, 400)]);
    let d = f.curve(&[(0, 300), (3, 300)]);
    let clear = |q: &MeasuredQty| {
        partial_eq_with_capacity(&s, &d, q, f.condition, &f.context(), DEFAULT_WORK_LIMIT)
    };
    let cap =
        |n, m| MeasuredQty::from_fraction(WideFrac::integer(n), TONNE, m, &f.quantities).unwrap();
    assert_eq!(code(clear(&cap(-1, f.measurand())).unwrap_err()), 210);
    let other = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("other-scale").unwrap(),
        MassGreen::tags(),
    )
    .unwrap();
    assert_eq!(code(clear(&cap(2, other)).unwrap_err()), 109);
    let float = MeasuredQty::from_f64(
        2.,
        TONNE,
        f.measurand(),
        &f.quantities,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_eq!(code(clear(&float).unwrap_err()), 121);
    assert!(matches!(
        clear(&cap(2, f.measurand())).unwrap().outcome(),
        ClearOutcome::NoTrade { .. }
    ));
    let limit =
        MeasuredQty::from_fraction(fraction(3, 2), TONNE, f.measurand(), &f.quantities).unwrap();
    let result = partial_eq_with_capacity(
        &d,
        &s,
        &limit,
        f.condition,
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(crossing(&result), (&fraction(1, 2), &WideFrac::integer(3)));
    let truncated = partial_eq_with_capacity(&d, &s, &limit, f.condition, &f.context(), 1);
    assert_eq!(code(truncated.unwrap_err()), 242);
}

#[test]
fn plan_baselines_and_shifted_prices_are_exactly_distinct() {
    let f = Fixture::new();
    let s1 = f.curve(&[(0, 1000), (150, 2500)]);
    let s2 = f.curve(&[(0, 1900), (150, 2050)]);
    let d = f.curve(&[(0, 4000), (150, 1000)]);
    for supply in [&s1, &s2] {
        let result = f.clear(supply, &d);
        assert_eq!(
            crossing(&result),
            (&WideFrac::integer(100), &WideFrac::integer(20))
        );
        assert_eq!(result.world_condition(), f.condition);
        assert_eq!(*result.calibration(), NotCalibrated);
    }
    let shifted = f.curve(&[(0, 3600), (150, 600)]);
    let a = f.clear(&s1, &shifted);
    let b = f.clear(&s2, &shifted);
    assert_eq!(crossing(&a), (&fraction(260, 3), &fraction(56, 3)));
    assert_eq!(crossing(&b), (&fraction(1700, 21), &fraction(416, 21)));
    assert_eq!(
        crossing(&b)
            .1
            .sub(crossing(&a).1, &mut WorkBudget::default())
            .unwrap(),
        fraction(8, 7)
    );
    assert_eq!(a.supply(), &s1);
    assert_eq!(a.demand(), &shifted);
}

#[test]
fn plan_rounding_retains_exact_inputs_and_one_record_per_output() {
    let f = Fixture::new();
    let d = f.curve(&[(0, 3600), (150, 600)]);
    for (s, quantity, price) in [
        ([(0, 1000), (150, 2500)], 86_667, 1867),
        ([(0, 1900), (150, 2050)], 80_952, 1981),
    ] {
        let result = f.clear(&f.curve(&s), &d);
        let exported = result
            .to_exact(&policy(3), &policy(2), &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap();
        let RoundedClearOutcome::Cleared { q, p } = exported.outcome() else {
            panic!("crossing");
        };
        assert_eq!(q.value(), ExactQty::new(quantity, 3, TONNE));
        assert_eq!(p.mantissa, price);
        assert_eq!(exported.unrounded(), &result);
        assert_eq!(exported.price_rounding().len(), 1);
        assert_eq!(
            exported.quantity_rounding().unwrap().input,
            RoundingInput::Fraction(crossing(&result).0.to_bytes())
        );
        assert_eq!(
            exported.price_rounding()[0].input,
            crossing(&result).1.to_bytes()
        );
    }
}

#[test]
fn independent_pairwise_segment_oracle_matches_every_disposition() {
    let f = Fixture::new();
    let mut count = 0;
    for line in include_str!("fixtures/clearing_oracle.tsv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 7, "{line}");
        let parse_curve = |text: &str| {
            let points: Vec<_> = text
                .split(';')
                .map(|point| {
                    let (q, p) = point.split_once(':').unwrap();
                    (q.parse().unwrap(), p.parse().unwrap())
                })
                .collect();
            f.curve(&points)
        };
        let result = f.clear(&parse_curve(fields[1]), &parse_curve(fields[2]));
        let (kind, q, lo, hi) = match result.outcome() {
            ClearOutcome::Cleared { q, p } => {
                ("Cleared", Some(q.fraction()), p.fraction(), p.fraction())
            }
            ClearOutcome::NoTrade { band: (lo, hi) } => {
                ("NoTrade", None, lo.fraction(), hi.fraction())
            }
            ClearOutcome::CapacityBound {
                q_max,
                band: (lo, hi),
            } => (
                "CapacityBound",
                Some(q_max.fraction()),
                lo.fraction(),
                hi.fraction(),
            ),
        };
        assert_eq!(kind, fields[3], "{}", fields[0]);
        if let Some(q) = q {
            assert_eq!(*q, parse_fraction(fields[4]), "{} quantity", fields[0]);
        } else {
            assert_eq!(fields[4], "-", "{}", fields[0]);
        }
        assert_eq!(*lo, parse_fraction(fields[5]), "{} lower", fields[0]);
        assert_eq!(*hi, parse_fraction(fields[6]), "{} upper", fields[0]);
        count += 1;
    }
    assert_eq!(count, 136);
}

#[test]
fn first_crossing_and_least_overlap_do_not_require_monotone_prices() {
    let f = Fixture::new();
    let supply = f.curve(&[(0, 100), (30, 900), (60, 100), (100, 900)]);
    let demand = f.curve(&[(0, 500), (100, 500)]);
    assert_eq!(
        crossing(&f.clear(&supply, &demand)).0,
        &WideFrac::integer(15)
    );
    let supply = f.curve(&[(0, 1000), (40, 2000), (60, 2000), (100, 3000)]);
    let demand = f.curve(&[(0, 3000), (40, 2000), (60, 2000), (100, 1000)]);
    assert_eq!(
        crossing(&f.clear(&supply, &demand)).0,
        &WideFrac::integer(40)
    );
    assert_eq!(
        crossing(&f.clear(&supply, &supply)).0,
        &WideFrac::integer(0)
    );
}

#[test]
fn no_trade_and_shorter_capacity_keep_price_bands_without_fabricated_trade() {
    let f = Fixture::new();
    let supply = f.curve(&[(0, 5000), (100, 0)]);
    let demand = f.curve(&[(0, 4000), (100, 4000)]);
    let no_trade = f.clear(&supply, &demand);
    let ClearOutcome::NoTrade { band: (lo, hi) } = no_trade.outcome() else {
        panic!("no trade before later crossing");
    };
    assert_eq!(lo.fraction(), &WideFrac::integer(40));
    assert_eq!(hi.fraction(), &WideFrac::integer(50));
    let exported = no_trade
        .to_exact(&policy(3), &policy(2), &f.context(), DEFAULT_WORK_LIMIT)
        .unwrap();
    assert!(exported.quantity_rounding().is_none());
    assert_eq!(exported.price_rounding().len(), 2);
    let supply = f.curve(&[(0, 1000), (100, 2000)]);
    let demand = f.curve(&[(0, 4000), (50, 3000)]);
    let capacity = f.clear(&supply, &demand);
    let ClearOutcome::CapacityBound {
        q_max,
        band: (lo, hi),
    } = capacity.outcome()
    else {
        panic!("capacity");
    };
    assert_eq!(q_max.fraction(), &WideFrac::integer(50));
    assert_eq!(lo.fraction(), &WideFrac::integer(15));
    assert_eq!(hi.fraction(), &WideFrac::integer(30));
    assert_eq!(
        capacity
            .to_exact(&policy(3), &policy(2), &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap()
            .price_rounding()
            .len(),
        2
    );
}

#[test]
fn redundant_knots_and_equivalent_decimal_scales_preserve_the_result() {
    let f = Fixture::new();
    let demand = f.curve(&[(0, 3600), (150, 600)]);
    let plain = f.clear(&f.curve(&[(0, 1000), (150, 2500)]), &demand);
    let split = f.clear(
        &f.curve(&[(0, 1000), (50, 1500), (100, 2000), (150, 2500)]),
        &demand,
    );
    assert_eq!(plain.outcome(), split.outcome());
    let basis = PriceBasis::new(
        f.support(),
        ExactQty::new(10, 1, TONNE),
        f.measurand(),
        &f.quantities,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let decimal = PiecewiseCurve::new(
        basis,
        vec![
            (ExactQty::new(0, 3, TONNE), f.money(1000)),
            (ExactQty::new(1500, 1, TONNE), f.money(2500)),
        ],
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(plain.outcome(), f.clear(&decimal, &demand).outcome());
}

#[test]
fn half_even_signed_ties_and_zero_quantity_do_not_round_early() {
    let f = Fixture::new();
    for (low, high, rounded) in [
        (1000, 1001, 1000),
        (1001, 1002, 1002),
        (-1001, -1000, -1000),
        (-1002, -1001, -1002),
    ] {
        let value = f.clear(
            &f.curve(&[(0, low), (1, high)]),
            &f.curve(&[(0, high), (1, low)]),
        );
        assert_eq!(crossing(&value).0, &fraction(1, 2));
        let export = value
            .to_exact(&policy(0), &policy(2), &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap();
        let RoundedClearOutcome::Cleared { q, p } = export.outcome() else {
            panic!("crossing");
        };
        assert_eq!(q.value().mantissa, 0);
        assert_eq!(p.mantissa, rounded);
        assert_eq!(crossing(export.unrounded()).0, &fraction(1, 2));
    }
}

#[test]
fn every_later_knot_is_checked_before_an_early_no_trade_or_crossing() {
    let f = Fixture::new();
    for points in [
        vec![
            (qty(0), f.money(5000)),
            (qty(100), f.money(1000)),
            (qty(100), f.money(2000)),
        ],
        vec![
            (qty(0), f.money(5000)),
            (qty(100), f.money(1000)),
            (qty(50), f.money(2000)),
        ],
    ] {
        assert_eq!(
            code(
                PiecewiseCurve::new(f.price_basis(), points, &f.context(), DEFAULT_WORK_LIMIT)
                    .unwrap_err()
            ),
            218
        );
    }
    for bad in [
        Money {
            unit: FaUnitRef {
                code: "CAD".into(),
                version: 0,
            },
            ..f.money(0)
        },
        Money {
            unit: FaUnitRef {
                code: "USD".into(),
                version: 1,
            },
            ..f.money(0)
        },
        Money {
            basis: MoneyBasisId(Digest32([0x55; 32])),
            ..f.money(0)
        },
    ] {
        assert!(
            PiecewiseCurve::new(
                f.price_basis(),
                vec![
                    (qty(0), f.money(5000)),
                    (qty(100), f.money(0)),
                    (qty(200), bad)
                ],
                &f.context(),
                DEFAULT_WORK_LIMIT
            )
            .is_err()
        );
    }
    assert_eq!(
        code(
            PiecewiseCurve::new(
                f.price_basis(),
                vec![
                    (qty(0), f.money(5000)),
                    (ExactQty::new(100, 0, MeasUnit(1)), f.money(0))
                ],
                &f.context(),
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
        ),
        109
    );
}

#[test]
fn malformed_domains_and_unbounded_input_counts_are_refused() {
    let f = Fixture::new();
    for points in [vec![], vec![(qty(0), f.money(0))]] {
        assert_eq!(
            code(
                PiecewiseCurve::new(f.price_basis(), points, &f.context(), DEFAULT_WORK_LIMIT)
                    .unwrap_err()
            ),
            218
        );
    }
    for points in [
        vec![(qty(1), f.money(0)), (qty(2), f.money(1))],
        vec![(qty(-1), f.money(0)), (qty(2), f.money(1))],
    ] {
        assert_eq!(
            code(
                PiecewiseCurve::new(f.price_basis(), points, &f.context(), DEFAULT_WORK_LIMIT)
                    .unwrap_err()
            ),
            210
        );
    }
    assert_eq!(
        code(
            PiecewiseCurve::new(
                f.price_basis(),
                vec![(qty(0), f.money(0)); MAX_CURVE_KNOTS + 1],
                &f.context(),
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
        ),
        242
    );
    for per in [0, -1] {
        assert_eq!(
            code(
                PriceBasis::new(
                    f.support(),
                    qty(per),
                    f.measurand(),
                    &f.quantities,
                    DEFAULT_WORK_LIMIT
                )
                .unwrap_err()
            ),
            210
        );
    }
}

#[test]
fn support_denominator_mass_basis_and_method_edition_must_match() {
    let f = Fixture::new();
    let supply = f.curve(&[(0, 1000), (150, 2500)]);
    let mut other_method = f.measurand();
    other_method.method = MethodEditionId::new("fixture-green-tonnes-v2").unwrap();
    let mut dry = f.measurand();
    dry.bases = MassOvenDry::tags();
    for (support, per, measurand, expected) in [
        (SupportRef(Digest32([0x37; 32])), qty(1), f.measurand(), 102),
        (f.support(), qty(1000), f.measurand(), 105),
        (f.support(), qty(1), other_method, 113),
        (f.support(), qty(1), dry, 105),
    ] {
        let basis =
            PriceBasis::new(support, per, measurand, &f.quantities, DEFAULT_WORK_LIMIT).unwrap();
        let demand = f.curve_on(basis, &[(0, 4000), (150, 1000)]);
        assert_eq!(
            code(
                partial_eq(
                    &supply,
                    &demand,
                    f.condition,
                    &f.context(),
                    DEFAULT_WORK_LIMIT
                )
                .unwrap_err()
            ),
            expected
        );
    }
}

#[test]
fn currencies_versions_and_economic_bases_do_not_mix() {
    let mut f = Fixture::new();
    let other_basis = f
        .bases
        .intern(MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Levered,
        })
        .unwrap();
    let supply = f.curve(&[(0, 1000), (150, 2500)]);
    for (unit, basis, expected) in [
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
        let demand = PiecewiseCurve::new(
            f.price_basis(),
            vec![
                (
                    qty(0),
                    Money::from_minor_units(4000, unit.clone(), basis, &f.bases, &f.currencies)
                        .unwrap(),
                ),
                (
                    qty(150),
                    Money::from_minor_units(1000, unit, basis, &f.bases, &f.currencies).unwrap(),
                ),
            ],
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(
            code(
                partial_eq(
                    &supply,
                    &demand,
                    f.condition,
                    &f.context(),
                    DEFAULT_WORK_LIMIT
                )
                .unwrap_err()
            ),
            expected
        );
    }
}

#[test]
fn changing_a_numeric_unit_definition_is_refused_at_solve_and_export() {
    let f = Fixture::new();
    let supply = f.curve(&[(0, 1000), (150, 2500)]);
    let demand = f.curve(&[(0, 4000), (150, 1000)]);
    let result = f.clear(&supply, &demand);
    let source = include_str!("../../../registries/units.toml")
        .replace("si = \"1000/1\"", "si = \"2000/1\"");
    let changed = UnitRegistry::parse(source.as_bytes()).unwrap();
    let context = MarketContext {
        quantities: &changed,
        ..f.context()
    };
    assert_eq!(
        code(partial_eq(&supply, &demand, f.condition, &context, DEFAULT_WORK_LIMIT).unwrap_err()),
        109
    );
    assert_eq!(
        code(
            result
                .to_exact(&policy(3), &policy(2), &context, DEFAULT_WORK_LIMIT)
                .unwrap_err()
        ),
        109
    );
    if let ClearOutcome::Cleared { p, .. } = result.outcome() {
        assert_eq!(
            code(
                p.to_money(&policy(2), &context, DEFAULT_WORK_LIMIT)
                    .unwrap_err()
            ),
            109
        );
    }
}

fn log_registry(pin: &str, merch_rule: &str) -> UnitRegistry {
    let extra = format!(
        r#"
[[rule_edition]]
id = "fixture-doyle-v1"
family = "doyle"
source = "urn:fixture:rule-table"
sha256 = "{pin}"
[[rule_edition]]
id = "fixture-doyle-v2"
family = "doyle"
source = "urn:fixture:rule-table-v2"
sha256 = "{pin}"
[[merch_spec]]
id = "fixture-sawlog"
rule_edition = "{merch_rule}"
limits = []
deductions = []
"#
    );
    UnitRegistry::parse(
        format!("{}{extra}", include_str!("../../../registries/units.toml")).as_bytes(),
    )
    .unwrap()
}

#[test]
fn full_log_rule_and_merchandising_admissions_survive_solving_and_export() {
    let f = Fixture::new();
    let original = log_registry(&"11".repeat(32), "fixture-doyle-v1");
    let context = MarketContext {
        quantities: &original,
        ..f.context()
    };
    let measurand = MeasurandId::new(
        QuantityKind::LogScaleBoardFeet,
        MethodEditionId::new("fixture-log-scale-v1").unwrap(),
        [
            BasisTag::Rule(RuleEditionId("fixture-doyle-v1".into())),
            BasisTag::Merch(MerchSpecId("fixture-sawlog".into())),
        ]
        .into_iter()
        .collect(),
    )
    .unwrap();
    let basis = PriceBasis::new(
        f.support(),
        ExactQty::new(1, 0, MeasUnit(16)),
        measurand,
        &original,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let make = |points: &[(i128, i128)]| {
        PiecewiseCurve::new(
            basis.clone(),
            points
                .iter()
                .map(|&(q, p)| (ExactQty::new(q, 0, MeasUnit(16)), f.money(p)))
                .collect(),
            &context,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    };
    let supply = make(&[(0, 1000), (150, 2500)]);
    let demand = make(&[(0, 4000), (150, 1000)]);
    let result = partial_eq(&supply, &demand, f.condition, &context, DEFAULT_WORK_LIMIT).unwrap();
    for (changed, expected) in [
        (log_registry(&"22".repeat(32), "fixture-doyle-v1"), 109),
        // Limits/deductions are intentionally held by OPEN-UNIT-1. The
        // supported mutable merchandising field is its rule-edition binding;
        // changing it conflicts with the quantity's retained rule tag.
        (log_registry(&"11".repeat(32), "fixture-doyle-v2"), 106),
    ] {
        let changed_context = MarketContext {
            quantities: &changed,
            ..f.context()
        };
        assert_eq!(
            code(
                partial_eq(
                    &supply,
                    &demand,
                    f.condition,
                    &changed_context,
                    DEFAULT_WORK_LIMIT
                )
                .unwrap_err()
            ),
            expected
        );
        assert_eq!(
            code(
                result
                    .to_exact(&policy(3), &policy(2), &changed_context, DEFAULT_WORK_LIMIT)
                    .unwrap_err()
            ),
            expected
        );
    }
}

#[test]
fn accounting_scale_is_pinned_across_input_admission_solve_and_export() {
    let f = Fixture::new();
    let supply = f.curve(&[(0, 1000), (150, 2500)]);
    let demand = f.curve(&[(0, 4000), (150, 1000)]);
    let result = f.clear(&supply, &demand);
    let changed = FaUnitScales::from_rows([(f.usd.clone(), 3)]).unwrap();
    let context = MarketContext {
        currency_units: &changed,
        ..f.context()
    };
    assert_eq!(
        code(partial_eq(&supply, &demand, f.condition, &context, DEFAULT_WORK_LIMIT).unwrap_err()),
        115
    );
    assert_eq!(
        code(
            result
                .to_exact(&policy(3), &policy(3), &context, DEFAULT_WORK_LIMIT)
                .unwrap_err()
        ),
        115
    );
    let mut wrong = policy(2);
    wrong.rule = RoundingRule::HalfUp;
    assert_eq!(
        code(
            result
                .to_exact(&policy(3), &wrong, &f.context(), DEFAULT_WORK_LIMIT)
                .unwrap_err()
        ),
        121
    );
    assert_eq!(
        code(
            result
                .to_exact(&policy(3), &policy(3), &f.context(), DEFAULT_WORK_LIMIT)
                .unwrap_err()
        ),
        121
    );
}

#[test]
fn work_limits_cover_admission_clearing_and_rounding() {
    let f = Fixture::new();
    assert!(
        PiecewiseCurve::new(
            f.price_basis(),
            vec![(qty(0), f.money(1000)), (qty(150), f.money(2500))],
            &f.context(),
            0
        )
        .is_err()
    );
    let supply = f.curve(&[(0, 1000), (150, 2500)]);
    let demand = f.curve(&[(0, 3600), (150, 600)]);
    assert!(partial_eq(&supply, &demand, f.condition, &f.context(), 0).is_err());
    assert!(
        partial_eq(
            &supply,
            &demand,
            f.condition,
            &f.context(),
            DEFAULT_WORK_LIMIT + 1
        )
        .is_err()
    );
    let result = f.clear(&supply, &demand);
    assert!(result.work_used() > 0);
    assert!(
        result
            .to_exact(&policy(3), &policy(2), &f.context(), 0)
            .is_err()
    );
    assert_eq!(result, f.clear(&supply, &demand));
}
