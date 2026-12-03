use super::*;
use crate::{
    canonical,
    ids::{RoundingSiteId, SourceId},
    money::{
        FaUnitRef, Financing, MoneyBasis, PriceLevel, RoundingRule, TaxBasis,
        wide::DEFAULT_WORK_LIMIT,
    },
};

fn rounding() -> Rounding {
    Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("money.test").unwrap(),
    }
}
fn leg(amount: i128, num: i128, den: u64) -> DiscountLeg {
    DiscountLeg {
        mantissa: amount,
        at: YearFraction::new_checked(num, den).unwrap(),
    }
}
fn annual(legs: &[DiscountLeg], rate: Ratio) -> Result<DiscountRecord, DiscountError> {
    discount_terms(
        legs,
        rate,
        Compounding::Annual,
        &rounding(),
        DEFAULT_WORK_LIMIT,
    )
}

#[test]
fn exact_annual_known_answers_exceed_machine_integer_capacity() {
    for (years, cents) in [(30, 23138), (35, 18129), (60, 5354), (100, 760)] {
        let record = annual(&[leg(100_000, years, 1)], Ratio::new(1, 20).unwrap()).unwrap();
        assert_eq!(record.mantissa, cents, "{years} years");
        assert!(matches!(record.bounds, DiscountBounds::Exact(_)));
        assert!(record.work_used > 0 && record.work_used <= record.work_limit);
        let bytes = canonical::to_bytes(&record).unwrap();
        assert_eq!(
            canonical::from_bytes::<DiscountRecord>(&bytes).unwrap(),
            record
        );
    }
}
#[test]
fn certified_half_year_and_continuous_known_answers() {
    let half = annual(&[leg(100_000, 1, 2)], Ratio::new(1, 20).unwrap()).unwrap();
    assert_eq!(half.mantissa, 97_590);
    assert!(matches!(half.bounds, DiscountBounds::Outward { .. }));
    assert_eq!(
        canonical::from_bytes::<DiscountRecord>(&canonical::to_bytes(&half).unwrap()).unwrap(),
        half
    );
    let continuous = discount_terms(
        &[leg(100_000, 1, 2)],
        Ratio::new(1, 20).unwrap(),
        Compounding::Continuous,
        &rounding(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    // Independent decimal oracle: 100000 * exp(-0.025) = 97530.9912028…
    assert_eq!(continuous.mantissa, 97_531);
    assert!(matches!(continuous.bounds, DiscountBounds::Outward { .. }));
}
#[test]
fn perfect_roots_and_negative_horizons_stay_exact() {
    let record = annual(&[leg(100_000, 1, 2)], Ratio::new(21, 4).unwrap()).unwrap();
    assert_eq!(record.mantissa, 40_000);
    assert!(matches!(record.bounds, DiscountBounds::Exact(_)));
    assert_eq!(
        annual(&[leg(100_000, -1, 2)], Ratio::new(21, 4).unwrap())
            .unwrap()
            .mantissa,
        250_000
    );
    assert_eq!(
        annual(&[leg(100_000, -1, 1)], Ratio::new(1, 20).unwrap())
            .unwrap()
            .mantissa,
        105_000
    );
}
#[test]
fn signed_cash_sums_before_the_only_rounding() {
    let rate = Ratio::ONE;
    assert_eq!(annual(&[leg(1, 1, 1)], rate).unwrap().mantissa, 0);
    assert_eq!(
        annual(&[leg(1, 1, 1), leg(1, 1, 1)], rate)
            .unwrap()
            .mantissa,
        1
    );
    assert_eq!(
        annual(&[leg(-1, 1, 1), leg(-1, 1, 1)], rate)
            .unwrap()
            .mantissa,
        -1
    );
    assert_eq!(
        annual(
            &[
                leg(i128::MAX, 0, 1),
                leg(i128::MAX, 0, 1),
                leg(-i128::MAX, 0, 1)
            ],
            rate
        )
        .unwrap()
        .mantissa,
        i128::MAX
    );
    let legs = [leg(100_000, 1, 2), leg(-100_000, 1, 2)];
    assert_eq!(
        annual(&legs, Ratio::new(1, 20).unwrap()).unwrap().mantissa,
        0
    );
    for rule in RoundingRule::ALL {
        let rounding = Rounding {
            rule: *rule,
            ..rounding()
        };
        let record = discount_terms(
            &legs,
            Ratio::new(1, 20).unwrap(),
            Compounding::Annual,
            &rounding,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(record.mantissa, 0);
        assert!(matches!(record.bounds, DiscountBounds::Exact(_)));
    }
}
#[test]
fn exact_overflow_domain_and_work_failures_are_distinct() {
    for r in [Ratio::new(-1, 1).unwrap(), Ratio::new(-3, 2).unwrap()] {
        let error = annual(&[leg(1, 1, 1)], r).unwrap_err();
        assert_eq!(error.code().0, 210);
        assert!(error.error.detail.contains("1 + r > 0"));
    }
    let overflow = annual(&[leg(i128::MAX, 1, 1)], Ratio::new(-1, 2).unwrap()).unwrap_err();
    assert_eq!(overflow.code().0, 111);
    assert!(overflow.last_bounds.is_some());
    let exhausted = discount_terms(
        &[leg(100_000, 1, 2)],
        Ratio::new(1, 20).unwrap(),
        Compounding::Annual,
        &rounding(),
        100,
    )
    .unwrap_err();
    assert_eq!(exhausted.code().0, 242);
    assert!(exhausted.work_used <= 100);
    let extreme = annual(&[leg(1, i128::MAX, 1)], Ratio::new(1, 20).unwrap()).unwrap_err();
    assert_eq!(extreme.code().0, 242);
    let rows = vec![leg(0, 0, 1); 1000];
    let early =
        discount_terms(&rows, Ratio::ZERO, Compounding::Annual, &rounding(), 1).unwrap_err();
    assert_eq!(early.code().0, 242);
    assert_eq!(early.work_used, 0);
    assert!(early.error.detail.contains("before input canonicalization"));
}
#[test]
fn canonical_records_bind_method_inputs_and_proof() {
    let record = annual(&[leg(100_000, 30, 1)], Ratio::new(1, 20).unwrap()).unwrap();
    assert_eq!(record.method.as_str(), "discount-v1");
    let bytes = canonical::to_bytes(&record).unwrap();
    assert!(
        String::from_utf8(bytes.clone())
            .unwrap()
            .contains("\"mantissa\":\"23138\"")
    );
    assert_eq!(
        record.digest().unwrap(),
        Digest32::derive("FMT-DISCOUNT-1", &bytes)
    );
    let changed = annual(&[leg(100_001, 30, 1)], Ratio::new(1, 20).unwrap()).unwrap();
    assert_ne!(record.inputs, changed.inputs);
    let mut forged = record.clone();
    forged.mantissa += 1;
    assert!(canonical::to_bytes(&forged).is_err());
    let mut forged = record;
    forged.work_used = forged.work_limit + 1;
    assert!(canonical::to_bytes(&forged).is_err());
}
#[test]
fn discount_inputs_digest_matches_p8_domain() {
    let (book, basis, fa, usd) = fixture();
    let cash = Money::from_minor_units(100_000, usd, basis, &book, &fa).unwrap();
    let rate = RateClaim {
        value: Ratio::new(1, 20).unwrap(),
        basis,
        valuation_at: ForestTime::EPOCH,
        compounding: Compounding::Annual,
        day_count: DayCount::Act365Fixed,
        source: RateSource::Assumed,
    };
    let flows = [DatedCash {
        amount: cash,
        settlement_at: ForestTime::EPOCH.checked_add_days(365 * 30).unwrap(),
    }];
    let r = rounding();
    let outcome = discount(&flows, &rate, &book, &fa, Some(&r), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(outcome.amount.mantissa, 23_138);
    assert_eq!(outcome.record.work_limit, DEFAULT_WORK_LIMIT);
    let expected_inputs_json = canonical::encode(&obj([
        ("as_of", rate.valuation_at.to_value()),
        (
            "legs",
            Value::Array(vec![obj([
                ("amount", flows[0].amount.to_value()),
                ("at", flows[0].settlement_at.to_value()),
            ])]),
        ),
        ("rate", rate.to_value()),
        ("rounding", r.to_value()),
    ]))
    .unwrap();
    assert_eq!(
        outcome.record.inputs,
        Digest32::derive("FMT-DISCOUNT-1/inputs", &expected_inputs_json)
    );
}
fn fixture() -> (MoneyBasisBook, MoneyBasisId, FaUnitScales, FaUnitRef) {
    let mut book = MoneyBasisBook::default();
    let basis = book
        .intern(MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Unlevered,
        })
        .unwrap();
    let usd = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let fa = FaUnitScales::from_rows([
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
    (book, basis, fa, usd)
}
#[test]
fn money_basis_unit_and_rounding_guards_are_live() {
    let (mut book, basis, fa, usd) = fixture();
    let a = Money::from_minor_units(100, usd.clone(), basis, &book, &fa).unwrap();
    assert_eq!(a.checked_add(&a, &book, &fa).unwrap().mantissa, 200);
    let cad = Money {
        unit: FaUnitRef {
            code: "CAD".into(),
            version: 0,
        },
        ..a.clone()
    };
    assert_eq!(a.checked_add(&cad, &book, &fa).unwrap_err().code().0, 116);
    let newer = Money {
        unit: FaUnitRef {
            code: "USD".into(),
            version: 1,
        },
        ..a.clone()
    };
    assert_eq!(a.checked_add(&newer, &book, &fa).unwrap_err().code().0, 115);
    let real = book
        .intern(MoneyBasis {
            level: PriceLevel::Real {
                base: ForestTime::EPOCH,
                deflator: SourceId::new("cpi-fixture").unwrap(),
            },
            tax: TaxBasis::PreTax,
            financing: Financing::Unlevered,
        })
        .unwrap();
    let rebased = Money {
        basis: real,
        ..a.clone()
    };
    assert_eq!(
        a.checked_add(&rebased, &book, &fa).unwrap_err().code().0,
        115
    );
    let unknown = Money {
        basis: MoneyBasisId(Digest32([8; 32])),
        ..a.clone()
    };
    assert_eq!(
        unknown
            .checked_add(&unknown, &book, &fa)
            .unwrap_err()
            .code()
            .0,
        115
    );
    let fraction = WideFrac::from_ratio(Ratio::new(1, 200).unwrap());
    let mut work = WorkBudget::default();
    assert_eq!(
        Money::from_fraction(&fraction, usd.clone(), basis, None, &book, &fa, &mut work)
            .unwrap_err()
            .code()
            .0,
        121
    );
    let (rounded, record) = Money::from_fraction(
        &fraction,
        usd,
        basis,
        Some(&rounding()),
        &book,
        &fa,
        &mut work,
    )
    .unwrap();
    assert_eq!(rounded.mantissa, 0);
    assert_eq!(record.input, fraction.to_bytes());
    assert_eq!(record.output, rounded);
    assert_eq!(record.output.unit.code, "USD");
    let bytes = canonical::to_bytes(&record).unwrap();
    assert_eq!(
        canonical::from_bytes::<super::super::MoneyRoundingRecord>(&bytes).unwrap(),
        record
    );
    let mut forged = record;
    forged.output.mantissa += 1;
    assert!(canonical::to_bytes(&forged).is_err());
}
#[test]
fn settled_cash_and_rates_use_exact_day_counts_and_basis() {
    let (mut book, basis, fa, usd) = fixture();
    let cash = Money::from_minor_units(100_000, usd, basis, &book, &fa).unwrap();
    let rate = RateClaim {
        value: Ratio::new(1, 20).unwrap(),
        basis,
        valuation_at: ForestTime::EPOCH,
        compounding: Compounding::Annual,
        day_count: DayCount::Act365Fixed,
        source: RateSource::Assumed,
    };
    let flows = [DatedCash {
        amount: cash,
        settlement_at: ForestTime::EPOCH.checked_add_days(365 * 30).unwrap(),
    }];
    let outcome = discount(
        &flows,
        &rate,
        &book,
        &fa,
        Some(&rounding()),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(outcome.amount.mantissa, 23138);
    let other = book
        .intern(MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Levered,
        })
        .unwrap();
    let wrong = RateClaim {
        basis: other,
        ..rate
    };
    assert_eq!(
        discount(
            &flows,
            &wrong,
            &book,
            &fa,
            Some(&rounding()),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        117
    );
}
#[test]
fn basis_content_address_is_canonical_and_verified() {
    let basis = MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    };
    let bytes = canonical::to_bytes(&basis).unwrap();
    assert_eq!(
        bytes,
        b"{\"financing\":\"Unlevered\",\"level\":\"Nominal\",\"tax\":\"PreTax\"}"
    );
    assert_eq!(
        basis.id().unwrap().0,
        Digest32::derive("FMT-MONEYBASIS-1", &bytes)
    );
    assert!(
        MoneyBasisBook::default()
            .insert(MoneyBasisId(Digest32([0; 32])), basis)
            .is_err()
    );
}

#[test]
fn certified_values_match_independent_decimal_oracle() {
    // Frozen using Python Decimal at precision 100, ROUND_HALF_EVEN:
    // n * exp(-t*ln(1+r)) and n * exp(-r*t). The Rust path shares no
    // numerical implementation with that oracle.
    let vectors = [
        (-3, 4, 7, 3, 123456, 3135587, Some(710440)),
        (-1, 2, -7, 3, 123456, 24497, Some(38445)),
        (-1, 100, 1, 6, 123456, 123663, Some(123662)),
        (1, 100, -17, 3, -123456, -130617, Some(-130654)),
        (1, 20, 7371, 22265, 100000, 98398, Some(98358)),
        (1, 4, 5, 2, 987654321, 565366323, Some(528653263)),
        (2, 1, 100, 3, 100000, 0, Some(0)),
        (40, 1, -17, 3, 1000000, 1377553648700152, None),
        (1, 20, 1, 6, -100000, -99190, Some(-99170)),
        (1, 20, -1, 2, 100000, 102470, Some(102532)),
    ];
    for (a, b, c, d, n, expected, continuous) in vectors {
        let rate = Ratio::new(a, b).unwrap();
        let input = [leg(n, c, d)];
        assert_eq!(
            annual(&input, rate).unwrap().mantissa,
            expected,
            "r={a}/{b}, t={c}/{d}"
        );
        let observed = discount_terms(
            &input,
            rate,
            Compounding::Continuous,
            &rounding(),
            DEFAULT_WORK_LIMIT,
        );
        match continuous {
            Some(expected) => assert_eq!(
                observed.unwrap().mantissa,
                expected,
                "continuous r={a}/{b}, t={c}/{d}"
            ),
            None => assert_eq!(observed.unwrap_err().code().0, 111),
        }
    }
}
