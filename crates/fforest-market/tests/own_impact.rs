use fforest_core::{
    ids::{Digest32, MethodEditionId, RoundingSiteId, SupportRef},
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, Rounding, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    units::{Basis, ExactQty, MassGreen, MeasUnit, MeasurandId, QuantityKind, Ratio, UnitRegistry},
};
use fforest_market::market::{
    ImpactElasticityFamily, ImpactResult, MAX_IMPACT_MEMBERS, MarketContext, MarketError,
    NotCalibrated, OwnImpact, PriceBasis, WorldConditionId, own_impact,
};

const TONNE: MeasUnit = MeasUnit(4);

struct Fixture {
    quantities: UnitRegistry,
    currencies: FaUnitScales,
    bases: MoneyBasisBook,
    usd: FaUnitRef,
    money_basis: MoneyBasisId,
    condition: WorldConditionId,
}

impl Fixture {
    fn new() -> Self {
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let currencies = FaUnitScales::from_rows([(usd.clone(), 2)]).unwrap();
        let mut bases = MoneyBasisBook::default();
        let money_basis = bases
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
            money_basis,
            condition: WorldConditionId(Digest32::derive("own-impact-test", b"supplied-grid")),
        }
    }

    fn context(&self) -> MarketContext<'_> {
        MarketContext {
            quantities: &self.quantities,
            money_bases: &self.bases,
            currency_units: &self.currencies,
        }
    }

    fn basis(&self) -> PriceBasis {
        PriceBasis::new(
            SupportRef(Digest32::derive("own-impact-test", b"basket")),
            qty(1),
            MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId::new("fixture-green-tonnes-v1").unwrap(),
                MassGreen::tags(),
            )
            .unwrap(),
            &self.quantities,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }

    fn money(&self, cents: i128) -> Money {
        Money::from_minor_units(
            cents,
            self.usd.clone(),
            self.money_basis,
            &self.bases,
            &self.currencies,
        )
        .unwrap()
    }

    fn model(&self, etas: Vec<Ratio>, baseline: i128, basket: i128, cents: i128) -> OwnImpact {
        OwnImpact::new(
            self.basis(),
            self.money(cents),
            ImpactElasticityFamily::assumed(etas).unwrap(),
            qty(baseline),
            qty(basket),
            &self.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }

    fn evaluate(&self, model: &OwnImpact, flow: i128) -> ImpactResult {
        own_impact(
            model,
            qty(flow),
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
fn ratio(n: i64, d: u64) -> Ratio {
    Ratio::from_parts(n, d).unwrap()
}
fn fraction(n: i64, d: u64) -> WideFrac {
    WideFrac::from_ratio(ratio(n, d))
}
fn grid() -> Vec<Ratio> {
    vec![
        Ratio::ZERO,
        ratio(1, 10),
        ratio(1, 4),
        ratio(1, 2),
        Ratio::ONE,
    ]
}
fn policy() -> Rounding {
    Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("own-impact-test.cents").unwrap(),
    }
}
fn code(error: MarketError) -> u16 {
    error.code().expect("catalogue refusal").0
}

#[test]
fn supplied_plan_grid_prices_every_member_at_six_percent_extra_share() {
    let f = Fixture::new();
    let model = f.model(grid(), 100, 100, 2000);
    let result = f.evaluate(&model, 106);
    assert_eq!(result.delta_share(), &fraction(3, 50));
    assert_eq!(result.world_condition(), f.condition);
    assert_eq!(*result.calibration(), NotCalibrated);
    assert_eq!(
        result
            .members()
            .iter()
            .map(|row| row.eta())
            .collect::<Vec<_>>(),
        grid()
    );
    for ((row, exact), cents) in result
        .members()
        .iter()
        .zip([
            WideFrac::integer(20),
            fraction(497, 25),
            fraction(197, 10),
            fraction(97, 5),
            fraction(94, 5),
        ])
        .zip([2000, 1988, 1970, 1940, 1880])
    {
        assert_eq!(row.price().fraction(), &exact);
        assert_eq!(row.price().world_condition(), f.condition);
        assert_eq!(*row.price().calibration(), NotCalibrated);
        assert_eq!(row.price().price_basis(), model.price_basis());
        let exported = row
            .price()
            .to_money(&policy(), &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap();
        assert_eq!(exported.amount().mantissa, cents);
        assert_eq!(exported.rounding().input, exact.to_bytes());
        assert_eq!(exported.unrounded(), row.price());
    }
    assert_eq!(result.model(), &model);
    assert_eq!(result.flow().fraction(), &WideFrac::integer(106));
}

#[test]
fn baseline_is_subtracted_once_and_lower_flow_can_raise_scenario_prices() {
    let f = Fixture::new();
    let model = f.model(grid(), 100, 100, 2000);
    let unchanged = f.evaluate(&model, 100);
    assert!(unchanged.delta_share().is_zero());
    assert!(
        unchanged
            .members()
            .iter()
            .all(|row| row.price().fraction() == &WideFrac::integer(20))
    );
    let lower = f.evaluate(&model, 40);
    assert_eq!(lower.delta_share(), &fraction(-3, 5));
    assert_eq!(
        lower.members()[0].price().fraction(),
        &WideFrac::integer(20)
    );
    assert_eq!(
        lower.members()[4].price().fraction(),
        &WideFrac::integer(32)
    );
    let higher = f.evaluate(&model, 400);
    assert_eq!(higher.delta_share(), &WideFrac::integer(3));
    assert_eq!(
        higher.members()[2].price().fraction(),
        &WideFrac::integer(5)
    );
    assert_eq!(
        higher.members()[3].price().fraction(),
        &WideFrac::integer(0)
    );
    assert_eq!(
        higher.members()[4].price().fraction(),
        &WideFrac::integer(0)
    );
}

#[test]
fn caller_roster_order_and_duplicates_are_retained_without_a_central_member() {
    let f = Fixture::new();
    let etas = vec![Ratio::ONE, Ratio::ZERO, ratio(1, 4), Ratio::ONE];
    let result = f.evaluate(&f.model(etas.clone(), 100, 100, 2000), 106);
    assert_eq!(
        result
            .members()
            .iter()
            .map(|row| row.eta())
            .collect::<Vec<_>>(),
        etas
    );
    assert_eq!(result.members()[0], result.members()[3]);
    assert_eq!(
        result.members()[1].price().fraction(),
        &WideFrac::integer(20)
    );
    assert_eq!(result.model().family().calibration(), NotCalibrated);
}

#[test]
fn exact_decimal_flows_and_common_scale_changes_preserve_delta_share() {
    let f = Fixture::new();
    let model = f.model(grid(), 100, 100, 2000);
    let integer = f.evaluate(&model, 106);
    let decimal = own_impact(
        &model,
        ExactQty::new(10_600, 2, TONNE),
        f.condition,
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(integer.flow(), decimal.flow());
    assert_eq!(integer.delta_share(), decimal.delta_share());
    assert_eq!(integer.members(), decimal.members());
    let scaled = f.evaluate(&f.model(grid(), 1000, 1000, 2000), 1060);
    assert_eq!(integer.delta_share(), scaled.delta_share());
    assert_eq!(integer.members(), scaled.members());
}

#[test]
fn invalid_or_excessive_assumed_rosters_are_rejected() {
    assert_eq!(
        code(ImpactElasticityFamily::assumed(vec![]).unwrap_err()),
        210
    );
    assert_eq!(
        code(ImpactElasticityFamily::assumed(vec![Ratio::ZERO, ratio(-1, 10)]).unwrap_err()),
        210
    );
    assert_eq!(
        code(
            ImpactElasticityFamily::assumed(vec![Ratio::ZERO; MAX_IMPACT_MEMBERS + 1]).unwrap_err()
        ),
        242
    );
    // A single explicitly assumed scenario is allowed; it is not a fitted
    // point elasticity and the output remains an uncalibrated family.
    assert_eq!(
        ImpactElasticityFamily::assumed(vec![Ratio::ZERO])
            .unwrap()
            .members(),
        &[Ratio::ZERO]
    );
}

#[test]
fn invalid_flow_domains_and_cross_unit_inputs_never_produce_prices() {
    let f = Fixture::new();
    for (base, basket, price) in [
        (-1, 100, 2000),
        (100, 0, 2000),
        (100, -1, 2000),
        (100, 100, -1),
    ] {
        let error = OwnImpact::new(
            f.basis(),
            f.money(price),
            ImpactElasticityFamily::assumed(grid()).unwrap(),
            qty(base),
            qty(basket),
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
        assert_eq!(code(error), 210);
    }
    let wrong = ExactQty::new(100, 0, MeasUnit(1));
    for (baseline, basket) in [(wrong, qty(100)), (qty(100), wrong)] {
        assert_eq!(
            code(
                OwnImpact::new(
                    f.basis(),
                    f.money(2000),
                    ImpactElasticityFamily::assumed(grid()).unwrap(),
                    baseline,
                    basket,
                    &f.context(),
                    DEFAULT_WORK_LIMIT
                )
                .unwrap_err()
            ),
            109
        );
    }
    let model = f.model(grid(), 100, 100, 2000);
    assert_eq!(
        code(
            own_impact(
                &model,
                qty(-1),
                f.condition,
                &f.context(),
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
        ),
        210
    );
    assert_eq!(
        code(own_impact(&model, wrong, f.condition, &f.context(), DEFAULT_WORK_LIMIT).unwrap_err()),
        109
    );
}

#[test]
fn zero_prices_still_require_valid_money_and_quantity_admissions() {
    let f = Fixture::new();
    let malformed = Money {
        unit: FaUnitRef {
            code: "UNDECLARED".into(),
            version: 0,
        },
        ..f.money(0)
    };
    assert_eq!(
        code(
            OwnImpact::new(
                f.basis(),
                malformed,
                ImpactElasticityFamily::assumed(grid()).unwrap(),
                qty(0),
                qty(100),
                &f.context(),
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
        ),
        107
    );
    let result = f.evaluate(&f.model(grid(), 0, 100, 0), 50);
    assert!(
        result
            .members()
            .iter()
            .all(|row| row.price().fraction().is_zero())
    );
    let unknown = MoneyBasisBook::default();
    let context = MarketContext {
        money_bases: &unknown,
        ..f.context()
    };
    assert_eq!(
        code(
            own_impact(
                result.model(),
                qty(50),
                f.condition,
                &context,
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
        ),
        115
    );
}

#[test]
fn changed_physical_definitions_and_accounting_scales_are_refused() {
    let f = Fixture::new();
    let model = f.model(grid(), 100, 100, 2000);
    let result = f.evaluate(&model, 106);
    let source = include_str!("../../../registries/units.toml")
        .replace("si = \"1000/1\"", "si = \"2000/1\"");
    let changed = UnitRegistry::parse(source.as_bytes()).unwrap();
    let context = MarketContext {
        quantities: &changed,
        ..f.context()
    };
    assert_eq!(
        code(own_impact(&model, qty(106), f.condition, &context, DEFAULT_WORK_LIMIT).unwrap_err()),
        109
    );
    assert_eq!(
        code(
            result.members()[0]
                .price()
                .to_money(&policy(), &context, DEFAULT_WORK_LIMIT)
                .unwrap_err()
        ),
        109
    );
    let changed = FaUnitScales::from_rows([(f.usd.clone(), 3)]).unwrap();
    let context = MarketContext {
        currency_units: &changed,
        ..f.context()
    };
    assert_eq!(
        code(own_impact(&model, qty(106), f.condition, &context, DEFAULT_WORK_LIMIT).unwrap_err()),
        115
    );
    assert_eq!(
        code(
            result.members()[0]
                .price()
                .to_money(&policy(), &context, DEFAULT_WORK_LIMIT)
                .unwrap_err()
        ),
        115
    );
}

#[test]
fn monetary_half_even_happens_only_at_the_explicit_export() {
    let f = Fixture::new();
    for (cents, expected) in [(1, 0), (3, 2)] {
        let result = f.evaluate(&f.model(vec![ratio(1, 2)], 0, 1, cents), 1);
        let price = result.members()[0].price();
        assert_eq!(price.fraction(), &fraction(cents as i64, 200));
        let export = price
            .to_money(&policy(), &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap();
        assert_eq!(export.amount().mantissa, expected);
        assert_eq!(export.unrounded().fraction(), &fraction(cents as i64, 200));
    }
}

#[test]
fn exact_impact_survives_when_only_the_requested_money_export_overflows() {
    let f = Fixture::new();
    let model = f.model(vec![Ratio::ONE], 1, 1, i128::MAX);
    let result = f.evaluate(&model, 0);
    let base = WideFrac::integer(i128::MAX)
        .div(&WideFrac::integer(100), &mut WorkBudget::default())
        .unwrap();
    assert_eq!(
        result.members()[0].price().fraction(),
        &base
            .mul(&WideFrac::integer(2), &mut WorkBudget::default())
            .unwrap()
    );
    assert_eq!(
        code(
            result.members()[0]
                .price()
                .to_money(&policy(), &f.context(), DEFAULT_WORK_LIMIT)
                .unwrap_err()
        ),
        111
    );
}

#[test]
fn bounded_work_is_shared_across_all_members_and_never_returns_a_prefix() {
    let f = Fixture::new();
    let model = f.model(grid(), 100, 100, 2000);
    assert!(own_impact(&model, qty(106), f.condition, &f.context(), 0).is_err());
    assert!(
        own_impact(
            &model,
            qty(106),
            f.condition,
            &f.context(),
            DEFAULT_WORK_LIMIT + 1
        )
        .is_err()
    );
    let result = f.evaluate(&model, 106);
    assert!(result.work_used() > 0);
    assert_eq!(result, f.evaluate(&model, 106));
    assert!(
        result.members()[0]
            .price()
            .to_money(&policy(), &f.context(), 0)
            .is_err()
    );
    assert!(
        own_impact(
            &model,
            qty(106),
            f.condition,
            &f.context(),
            result.work_used() - 1
        )
        .is_err()
    );
}
