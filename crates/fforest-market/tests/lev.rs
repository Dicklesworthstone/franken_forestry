use fforest_claim::EvidenceClass;
use fforest_core::{
    canonical::{self, Canonical, Value},
    ids::{Digest32, EvidenceRef, MethodEditionId, RoundingSiteId, SourceId, SupportRef},
    money::{
        Compounding, DayCount, FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis,
        MoneyBasisBook, PriceLevel, RateClaim, RateSource, Rounding, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    time::ForestTime,
    units::{
        BasisSet, BasisTag, ExactQty, MeasUnit, MeasurandId, QuantityKind, Ratio, RuleEditionId,
        UnitRegistry,
    },
};
use fforest_market::value::{
    Carry, CashBasis, CashDenominator, ExactCashValue, LevValue, RotationCash, RotationSchedule,
    ValuationError, ValuationEvidence, compare_rotations, land_expectation_value,
    terminal_cash_to_match,
};

fn denominator(amount: i128, unit: u32) -> CashDenominator {
    let bases = BasisSet::new();
    let measurand = MeasurandId::new(
        QuantityKind::Area,
        MethodEditionId::new("fixture-area-v1").unwrap(),
        bases.clone(),
    )
    .unwrap();
    let quantity = UnitRegistry::embedded()
        .unwrap()
        .bind_exact(ExactQty::new(amount, 0, MeasUnit(unit)), bases)
        .unwrap();
    CashDenominator::new(measurand, quantity).unwrap()
}

struct Fixture {
    usd: FaUnitRef,
    units: FaUnitScales,
    bases: MoneyBasisBook,
    rate: RateClaim,
    evidence: ValuationEvidence,
    rounding: Rounding,
}
impl Fixture {
    fn new() -> Self {
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let units = FaUnitScales::from_rows([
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
                level: PriceLevel::Real {
                    base: ForestTime::EPOCH,
                    deflator: SourceId::new("fixture-deflator").unwrap(),
                },
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        Self {
            usd,
            units,
            bases,
            rate: RateClaim {
                value: Ratio::new(1, 20).unwrap(),
                basis,
                valuation_at: ForestTime::EPOCH,
                compounding: Compounding::Annual,
                day_count: DayCount::Act365Fixed,
                source: RateSource::Assumed,
            },
            evidence: ValuationEvidence {
                cash_basis: CashBasis {
                    support: SupportRef(Digest32::derive("lev-test", b"plan-ka-support")),
                    per: Some(denominator(1, 9)),
                },
                cash: EvidenceRef {
                    digest: Digest32::derive("lev-test", b"plan-15.1-ka"),
                },
                cash_class: EvidenceClass::Assumed,
                rate: EvidenceRef {
                    digest: Digest32::derive("lev-test", b"assumed-five-percent"),
                },
                rate_class: EvidenceClass::Assumed,
            },
            rounding: Rounding {
                site: RoundingSiteId::new("lev-test.cents").unwrap(),
                rule: RoundingRule::HalfEven,
                scale: 2,
            },
        }
    }
    fn money(&self, cents: i128) -> Money {
        Money::from_minor_units(
            cents,
            self.usd.clone(),
            self.rate.basis,
            &self.bases,
            &self.units,
        )
        .unwrap()
    }
    fn cash(&self, year: u16, cents: i128) -> RotationCash {
        RotationCash {
            year,
            amount: self.money(cents),
        }
    }
    fn ka(&self, years: u16, thin: bool, carry: bool) -> RotationSchedule {
        let offset = i128::from(years) - 28;
        let terminal = 2150 + 125 * offset - 6 * offset * offset;
        let mut cash = vec![self.cash(0, -30_000), self.cash(years, terminal * 100)];
        if thin {
            cash.push(self.cash(15, 16_000));
        }
        RotationSchedule {
            years,
            cash,
            carry: if carry {
                Carry::Included {
                    annual: self.money(3_500),
                }
            } else {
                Carry::Excluded
            },
        }
    }
    fn try_eval(&self, s: &RotationSchedule) -> Result<LevValue, ValuationError> {
        land_expectation_value(
            s,
            &self.rate,
            &self.bases,
            &self.units,
            &self.evidence,
            DEFAULT_WORK_LIMIT,
        )
    }
    fn eval(&self, schedule: &RotationSchedule) -> LevValue {
        self.try_eval(schedule).unwrap()
    }
    fn cents(&self, value: &ExactCashValue) -> i128 {
        value
            .round(&self.rounding, &self.bases, &self.units, DEFAULT_WORK_LIMIT)
            .unwrap()
            .0
            .mantissa
    }
}
fn frac(n: i64, d: u64) -> WideFrac {
    WideFrac::from_ratio(Ratio::from_parts(n, d).unwrap())
}
fn difference(a: &LevValue, b: &LevValue) -> WideFrac {
    a.value()
        .fraction()
        .sub(b.value().fraction(), &mut WorkBudget::default())
        .unwrap()
}
fn cents(frac: &WideFrac) -> i128 {
    let mut work = WorkBudget::default();
    frac.mul(&WideFrac::integer(100), &mut work)
        .unwrap()
        .round(RoundingRule::HalfEven, &mut work)
        .unwrap()
}

#[test]
fn hand_derived_two_year_cash_identity_and_end_year_carry() {
    let mut f = Fixture::new();
    f.rate.value = Ratio::new(1, 2).unwrap();
    let mut s = RotationSchedule {
        years: 2,
        cash: vec![f.cash(0, -1000), f.cash(1, 300), f.cash(2, 2000)],
        carry: Carry::Excluded,
    };
    let value = f.eval(&s);
    assert_eq!(*value.terminal_cash(), WideFrac::integer(2));
    assert_eq!(*value.value().fraction(), frac(8, 5));
    s.carry = Carry::Included {
        annual: f.money(200),
    };
    let included = f.eval(&s);
    assert_eq!(*included.capitalized_carry(), WideFrac::integer(4));
    assert_eq!(*included.value().fraction(), frac(-12, 5));
}

#[test]
fn hundred_plan_answers_match_independent_present_value_oracle_exactly() {
    let f = Fixture::new();
    let mut count = 0;
    for row in include_str!("fixtures/lev_known_answers.tsv")
        .lines()
        .filter(|r| !r.starts_with('#'))
    {
        let fields: Vec<_> = row.split('\t').collect();
        let value = f.eval(&f.ka(
            fields[0].parse().unwrap(),
            fields[1] == "1",
            fields[2] == "35",
        ));
        let bytes = canonical::read_hex_bytes(&Value::str(fields[3])).unwrap();
        let expected = WideFrac::from_bytes(&bytes, &mut WorkBudget::default()).unwrap();
        assert_eq!(*value.value().fraction(), expected, "{row}");
        assert_eq!(
            f.cents(value.value()),
            fields[4].parse::<i128>().unwrap(),
            "{row}"
        );
        count += 1;
    }
    assert_eq!(count, 100);
}

#[test]
fn faustmann_optima_margins_and_explicit_carry() {
    let f = Fixture::new();
    for thin in [false, true] {
        for carry in [false, true] {
            let values: Vec<_> = (16..=40)
                .map(|year| f.eval(&f.ka(year, thin, carry)))
                .collect();
            assert_eq!(
                compare_rotations(&values, DEFAULT_WORK_LIMIT).unwrap().best,
                vec![12]
            );
            let expected = match (thin, carry) {
                (false, false) => 33_353,
                (false, true) => -36_647,
                (true, false) => 43_685,
                (true, true) => -26_315,
            };
            assert_eq!(values[12].years(), 28);
            assert_eq!(f.cents(values[12].value()), expected);
        }
    }
    assert_eq!(
        cents(&difference(
            &f.eval(&f.ka(28, false, false)),
            &f.eval(&f.ka(29, false, false))
        )),
        166
    );
    assert_eq!(
        cents(&difference(
            &f.eval(&f.ka(28, true, false)),
            &f.eval(&f.ka(27, true, false))
        )),
        286
    );
}

#[test]
fn terminal_proceeds_flip_thresholds_and_increment_semantics() {
    let f = Fixture::new();
    for (year, thin, expected) in [(29, false, 227_418), (29, true, 227_934)] {
        let target = f.eval(&f.ka(28, thin, true));
        let mut candidate = f.ka(year, thin, true);
        candidate.cash.retain(|row| row.year != year);
        let candidate = f.eval(&candidate);
        let threshold = terminal_cash_to_match(&candidate, &target, DEFAULT_WORK_LIMIT).unwrap();
        assert_eq!(f.cents(threshold.amount()), expected);
        assert_eq!(threshold.years(), year);
        assert_eq!(threshold.candidate(), candidate.digest().unwrap());
        assert_eq!(threshold.target(), target.digest().unwrap());
    }
    let mut no_terminal = f.ka(28, false, false);
    no_terminal.cash.retain(|c| c.year == 0);
    let target = f.eval(&f.ka(28, true, false));
    let full = terminal_cash_to_match(&f.eval(&no_terminal), &target, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(f.cents(full.amount()), 245_170);
    let existing = f.eval(&f.ka(28, false, false));
    let increment = terminal_cash_to_match(&existing, &target, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(
        full.amount()
            .fraction()
            .sub(increment.amount().fraction(), &mut WorkBudget::default())
            .unwrap(),
        WideFrac::integer(2150)
    );
    let reverse = terminal_cash_to_match(&target, &existing, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(
        *reverse.amount().fraction(),
        increment.amount().fraction().negated()
    );
}

#[test]
fn carry_subtracts_c_over_r_and_leaves_flip_thresholds_unchanged() {
    let f = Fixture::new();
    for year in [16, 19, 25, 28, 32, 40] {
        for thin in [false, true] {
            assert_eq!(
                difference(
                    &f.eval(&f.ka(year, thin, false)),
                    &f.eval(&f.ka(year, thin, true))
                ),
                WideFrac::integer(700)
            );
        }
    }
    let plain = terminal_cash_to_match(
        &f.eval(&f.ka(29, false, false)),
        &f.eval(&f.ka(28, false, false)),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let carry = terminal_cash_to_match(
        &f.eval(&f.ka(29, false, true)),
        &f.eval(&f.ka(28, false, true)),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(plain.amount().fraction(), carry.amount().fraction());
}

#[test]
fn positive_cash_scaling_preserves_values_and_rank() {
    let f = Fixture::new();
    let base: Vec<_> = [25, 28, 32]
        .into_iter()
        .map(|year| f.ka(year, true, true))
        .collect();
    let values: Vec<_> = base.iter().map(|s| f.eval(s)).collect();
    for factor in [2, 3, 7, 19] {
        let scaled: Vec<_> = base
            .iter()
            .map(|s| {
                let mut s = s.clone();
                for row in &mut s.cash {
                    row.amount.mantissa *= factor;
                }
                if let Carry::Included { annual } = &mut s.carry {
                    annual.mantissa *= factor;
                }
                f.eval(&s)
            })
            .collect();
        for (plain, scaled) in values.iter().zip(&scaled) {
            assert_eq!(
                *scaled.value().fraction(),
                plain
                    .value()
                    .fraction()
                    .mul(&WideFrac::integer(factor), &mut WorkBudget::default())
                    .unwrap()
            );
        }
        assert_eq!(
            compare_rotations(&values, DEFAULT_WORK_LIMIT).unwrap().best,
            compare_rotations(&scaled, DEFAULT_WORK_LIMIT).unwrap().best
        );
    }
}

#[test]
fn permutations_have_one_identity_but_duplicate_cash_is_not_removed() {
    let f = Fixture::new();
    let s = f.ka(28, true, false);
    let original = f.eval(&s);
    let mut reversed = s.clone();
    reversed.cash.reverse();
    assert_eq!(original, f.eval(&reversed));
    let mut rotated = s.clone();
    rotated.cash.rotate_left(1);
    assert_eq!(
        original.p8_bytes().unwrap(),
        f.eval(&rotated).p8_bytes().unwrap()
    );
    let mut doubled = s.clone();
    doubled.cash.push(doubled.cash[2].clone());
    let duplicated = f.eval(&doubled);
    let mut collapsed = s;
    collapsed.cash[2].amount.mantissa *= 2;
    let collapsed = f.eval(&collapsed);
    assert_eq!(duplicated.value(), collapsed.value());
    assert_ne!(duplicated.inputs(), collapsed.inputs());
    assert_ne!(duplicated.value(), original.value());
}

#[test]
fn wide_same_date_cancellation_and_exact_vs_display_ties() {
    let mut f = Fixture::new();
    f.rate.value = Ratio::new(1, 1).unwrap();
    for amount in [i128::MAX, -i128::MAX] {
        // Sorting puts the two negative legs first in the mirrored case:
        // their subtotal exceeds i128, but the final result fits exactly.
        let s = RotationSchedule {
            years: 1,
            cash: vec![f.cash(1, amount), f.cash(1, amount), f.cash(1, -amount)],
            carry: Carry::Excluded,
        };
        assert_eq!(f.cents(f.eval(&s).value()), amount);
    }
    f.rate.value = Ratio::new(2, 1).unwrap();
    let a = f.eval(&RotationSchedule {
        years: 1,
        cash: vec![f.cash(1, 200)],
        carry: Carry::Excluded,
    });
    let b = f.eval(&RotationSchedule {
        years: 1,
        cash: vec![f.cash(1, 201)],
        carry: Carry::Excluded,
    });
    assert_eq!(f.cents(a.value()), 100);
    assert_eq!(f.cents(b.value()), 100);
    assert_eq!(
        compare_rotations(&[a, b.clone(), b], DEFAULT_WORK_LIMIT)
            .unwrap()
            .best,
        vec![1, 2]
    );
}

#[test]
fn final_rounding_retains_exact_input_and_rejects_scale_redefinition() {
    let mut f = Fixture::new();
    f.rate.value = Ratio::new(2, 1).unwrap();
    let value = f.eval(&RotationSchedule {
        years: 1,
        cash: vec![f.cash(1, 201)],
        carry: Carry::Excluded,
    });
    assert_eq!(*value.value().fraction(), frac(201, 200));
    let (money, record) = value
        .value()
        .round(&f.rounding, &f.bases, &f.units, DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(money.mantissa, 100);
    assert_eq!(record.input, value.value().fraction().to_bytes());
    canonical::to_bytes(&record).unwrap();
    let changed = FaUnitScales::from_rows([(f.usd.clone(), 3)]).unwrap();
    assert_eq!(
        value
            .value()
            .round(&f.rounding, &f.bases, &changed, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        115
    );
}

#[test]
fn invalid_domains_and_work_limits_refuse_without_partial_amounts() {
    let mut f = Fixture::new();
    let good = f.ka(28, true, true);
    for value in [Ratio::ZERO, Ratio::new(-1, 20).unwrap()] {
        f.rate.value = value;
        assert_eq!(f.try_eval(&good).unwrap_err().code().0, 210);
    }
    f.rate.value = Ratio::new(1, 20).unwrap();
    f.rate.compounding = Compounding::Continuous;
    assert_eq!(f.try_eval(&good).unwrap_err().code().0, 210);
    f.rate.compounding = Compounding::Annual;
    for limit in [0, 1, 100] {
        assert_eq!(
            land_expectation_value(&good, &f.rate, &f.bases, &f.units, &f.evidence, limit)
                .unwrap_err()
                .code()
                .0,
            242
        );
    }
    let mut bad = good.clone();
    bad.years = 0;
    assert_eq!(f.try_eval(&bad).unwrap_err().code().0, 110);
    bad = good.clone();
    bad.cash[0].year = 29;
    assert_eq!(f.try_eval(&bad).unwrap_err().code().0, 110);
    bad = good.clone();
    bad.carry = Carry::Included {
        annual: f.money(-1),
    };
    assert_eq!(f.try_eval(&bad).unwrap_err().code().0, 110);
    bad = good.clone();
    bad.cash.clear();
    assert_eq!(f.try_eval(&bad).unwrap_err().code().0, 107);
    bad = good;
    bad.years = u16::MAX;
    assert_eq!(
        land_expectation_value(&bad, &f.rate, &f.bases, &f.units, &f.evidence, 10_000)
            .unwrap_err()
            .code()
            .0,
        242
    );
}

#[test]
fn currency_version_and_economic_basis_checks_include_zero_cash_and_carry() {
    let mut f = Fixture::new();
    let good = f.ka(28, false, false);
    for (unit, code) in [
        (
            FaUnitRef {
                code: "CAD".into(),
                version: 0,
            },
            116,
        ),
        (
            FaUnitRef {
                code: "USD".into(),
                version: 1,
            },
            115,
        ),
    ] {
        let mut bad = good.clone();
        let mut zero = f.cash(1, 0);
        zero.amount.unit = unit;
        bad.cash.push(zero);
        assert_eq!(f.try_eval(&bad).unwrap_err().code().0, code);
    }
    let basis = f.bases.get(f.rate.basis).unwrap().clone();
    for other in [
        MoneyBasis {
            level: PriceLevel::Nominal,
            ..basis.clone()
        },
        MoneyBasis {
            financing: Financing::Levered,
            ..basis.clone()
        },
        MoneyBasis {
            tax: TaxBasis::AfterTax {
                entity: "fixture".into(),
                regime: RuleEditionId("fixture-tax".into()),
            },
            ..basis
        },
    ] {
        let id = f.bases.intern(other).unwrap();
        let mut bad = good.clone();
        let mut zero = f.cash(1, 0);
        zero.amount.basis = id;
        bad.cash.push(zero);
        assert_eq!(f.try_eval(&bad).unwrap_err().code().0, 117);
        bad = good.clone();
        let mut annual = f.money(0);
        annual.basis = id;
        bad.carry = Carry::Included { annual };
        assert_eq!(f.try_eval(&bad).unwrap_err().code().0, 117);
    }
}

#[test]
fn comparison_rejects_rate_support_and_total_per_area_mixes() {
    let mut f = Fixture::new();
    let s = f.ka(28, false, false);
    let a = f.eval(&s);
    f.rate.valuation_at = ForestTime::EPOCH.checked_add_days(1).unwrap();
    let b = f.eval(&s);
    assert_eq!(
        compare_rotations(&[a.clone(), b.clone()], DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        117
    );
    assert_eq!(
        terminal_cash_to_match(&a, &b, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        117
    );
    f.rate = a.rate().clone();
    f.evidence.cash_basis.per = None;
    let total = f.eval(&s);
    assert_eq!(
        compare_rotations(&[a.clone(), total], DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        102
    );
    f.evidence.cash_basis = a.value().cash_basis().clone();
    f.evidence.cash_basis.support = SupportRef(Digest32([7; 32]));
    assert_eq!(
        terminal_cash_to_match(&a, &f.eval(&s), DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        102
    );
}

#[test]
fn evidence_never_strengthens_and_all_provenance_is_bound() {
    let mut f = Fixture::new();
    let s = f.ka(28, false, true);
    f.evidence.cash_class = EvidenceClass::Measured;
    f.evidence.rate_class = EvidenceClass::Measured;
    assert_eq!(*f.eval(&s).evidence(), EvidenceClass::Assumed);
    f.rate.source = RateSource::Market;
    assert_eq!(*f.eval(&s).evidence(), EvidenceClass::Derived);
    f.evidence.cash_class = EvidenceClass::Assertion;
    assert_eq!(*f.eval(&s).evidence(), EvidenceClass::Assertion);
    let old = f.eval(&s);
    f.evidence.cash.digest = Digest32([42; 32]);
    let changed = f.eval(&s);
    assert_eq!(old.value(), changed.value());
    assert_ne!(old.inputs(), changed.inputs());
    let record = canonical::decode(&changed.p8_bytes().unwrap()).unwrap();
    assert_eq!(
        record.get("label").unwrap().as_str(),
        Some("cash identity; not an appraisal")
    );
    assert_eq!(
        record.get("input_data").unwrap(),
        &canonical::decode(changed.inputs_p8()).unwrap()
    );
}

#[test]
fn cash_density_denominators_retain_amount_unit_and_full_admitted_definition() {
    let mut f = Fixture::new();
    let schedule = f.ka(28, false, false);
    let acre = f.eval(&schedule);
    for per in [denominator(1, 10), denominator(1000, 9)] {
        f.evidence.cash_basis.per = Some(per);
        let other = f.eval(&schedule);
        assert_ne!(acre.inputs(), other.inputs());
        assert_eq!(
            compare_rotations(&[acre.clone(), other.clone()], DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            102
        );
        assert_eq!(
            terminal_cash_to_match(&acre, &other, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            102
        );
    }
    let per = acre.value().cash_basis().per.as_ref().unwrap();
    let decoded = canonical::decode(acre.inputs_p8()).unwrap();
    let saved = decoded.get("provenance").unwrap().get("per").unwrap();
    assert_eq!(
        MeasurandId::from_value(saved.get("measurand").unwrap()).unwrap(),
        *per.measurand()
    );
    assert_eq!(
        ExactQty::from_value(saved.get("quantity").unwrap()).unwrap(),
        per.quantity().value()
    );
    assert_eq!(
        saved.get("unit_definition").unwrap().get("si").unwrap(),
        &per.quantity().unit_definition().si.to_value()
    );
}

#[test]
fn same_unit_id_with_a_different_definition_cannot_relabel_a_cash_density() {
    let mut f = Fixture::new();
    let schedule = f.ka(28, false, false);
    let mut values = Vec::new();
    for factor in ["1/1", "2/1"] {
        let source = format!(
            "version = 1\n[[unit]]\nid = 100\ndimension = \"Area\"\nsi = \"{factor}\"\nbases = []\n"
        );
        let registry = UnitRegistry::parse(source.as_bytes()).unwrap();
        let quantity = registry
            .bind_exact(ExactQty::new(1, 0, MeasUnit(100)), BasisSet::new())
            .unwrap();
        f.evidence.cash_basis.per =
            Some(CashDenominator::new(denominator(1, 9).measurand().clone(), quantity).unwrap());
        values.push(f.eval(&schedule));
    }
    assert_eq!(values[0].value().fraction(), values[1].value().fraction());
    assert_ne!(values[0].inputs(), values[1].inputs());
    assert_eq!(
        compare_rotations(&values, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        102
    );
}

#[test]
fn denominator_constructor_checks_positivity_kind_basis_and_raw_method_identity() {
    let valid = denominator(1, 9);
    let registry = UnitRegistry::embedded().unwrap();
    for amount in [0, -1] {
        let quantity = registry
            .bind_exact(ExactQty::new(amount, 0, MeasUnit(9)), BasisSet::new())
            .unwrap();
        assert_eq!(
            CashDenominator::new(valid.measurand().clone(), quantity)
                .unwrap_err()
                .code()
                .0,
            110
        );
    }
    let mut measurand = valid.measurand().clone();
    measurand.kind = QuantityKind::Length;
    assert_eq!(
        CashDenominator::new(measurand, valid.quantity().clone())
            .unwrap_err()
            .code()
            .0,
        107
    );
    let mut measurand = valid.measurand().clone();
    measurand.method = MethodEditionId(" ".into());
    assert_eq!(
        CashDenominator::new(measurand, valid.quantity().clone())
            .unwrap_err()
            .code()
            .0,
        218
    );
    let mut measurand = valid.measurand().clone();
    measurand
        .bases
        .insert(BasisTag::Rule(RuleEditionId("".into())));
    assert_eq!(
        CashDenominator::new(measurand, valid.quantity().clone())
            .unwrap_err()
            .code()
            .0,
        218
    );
    let green = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("fixture-mass-v1").unwrap(),
        [BasisTag::Green].into_iter().collect(),
    )
    .unwrap();
    let dry = registry
        .bind_exact(
            ExactQty::new(1, 0, MeasUnit(1)),
            [BasisTag::OvenDry].into_iter().collect(),
        )
        .unwrap();
    assert_eq!(CashDenominator::new(green, dry).unwrap_err().code().0, 107);
}

#[test]
fn age_state_dcf_reproduces_fs1_pay_as_cut() {
    use fforest_market::value::StandingRotation;
    let f = Fixture::new();
    let lev = f.eval(&f.ka(28, true, true));
    let rotation = StandingRotation::new(&lev, DEFAULT_WORK_LIMIT).unwrap();
    let mut totals: [WideFrac; 5] = std::array::from_fn(|_| WideFrac::integer(0));
    // §20.3 assigns 100 acres to each of 1,000 stands with age i mod 28.
    for age in 0..28 {
        let acres = WideFrac::integer(if age < 20 { 3600 } else { 3500 });
        let year_one = rotation.next_year_cash(age).unwrap();
        let projection = rotation.project(age, 30, DEFAULT_WORK_LIMIT).unwrap();
        assert_eq!(projection.closing_age, (age + 30) % 28);
        assert_eq!(projection.source_inputs, lev.inputs());
        assert_eq!(&projection.evidence, lev.evidence());
        let components = [
            &year_one,
            &projection.operating_pv,
            &projection.terminal_mark,
            &projection.terminal_pv,
            &projection.total,
        ];
        let mut work = WorkBudget::default();
        for (total, value) in totals.iter_mut().zip(components) {
            let weighted = value.fraction().mul(&acres, &mut work).unwrap();
            *total = total.add(&weighted, &mut work).unwrap();
        }
    }
    assert_eq!(
        totals.map(|total| cents(&total)),
        [
            355_100_000,
            5_609_829_013,
            7_325_593_871,
            1_694_977_220,
            7_304_806_232
        ]
    );
}

#[test]
fn establishment_is_sunk_at_age_zero_and_repeats_only_at_harvest() {
    use fforest_market::value::StandingRotation;
    let f = Fixture::new();
    let lev = f.eval(&RotationSchedule {
        years: 1,
        cash: vec![f.cash(0, -500), f.cash(1, 1900), f.cash(1, 100)],
        carry: Carry::Included {
            annual: f.money(200),
        },
    });
    let rotation = StandingRotation::new(&lev, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(f.cents(&rotation.next_year_cash(0).unwrap()), 1300);
    let at_open = rotation.project(0, 0, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(f.cents(&at_open.total), 26_000); // $13/r
    assert_eq!(f.cents(&at_open.operating_pv), 0);
    assert_eq!(at_open.terminal_mark, at_open.total);
    assert_eq!(
        rotation.project(0, 7, DEFAULT_WORK_LIMIT).unwrap().total,
        at_open.total
    );
    assert_eq!(
        rotation
            .project(1, 1, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        110
    );
    assert_eq!(StandingRotation::new(&lev, 0).unwrap_err().code().0, 242);
    assert_eq!(rotation.project(0, 1, 0).unwrap_err().code().0, 242);
}
