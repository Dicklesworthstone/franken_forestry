use fforest_core::{
    ids::{Digest32, MethodEditionId, RoundingSiteId},
    money::{
        Compounding, DatedCash, DayCount, DiscountBounds, DiscountOutcome, FaUnitRef, FaUnitScales,
        Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId, PriceLevel, RateClaim,
        RateSource, Rounding, RoundingRule, TaxBasis,
        discount::discount,
        wide::{DEFAULT_WORK_LIMIT, WideError, WideFrac, WideInt, WorkBudget},
    },
    time::ForestTime,
    units::Ratio,
};
use fforest_gym::score::{BoundedError, ScoreEnclosure, discounted_enclosure, pair_enclosures};

struct Fixture {
    book: MoneyBasisBook,
    scales: FaUnitScales,
    unit: FaUnitRef,
    basis: MoneyBasisId,
    scale: u8,
}
impl Fixture {
    fn new(scale: u8) -> Self {
        let mut book = MoneyBasisBook::default();
        let basis = book
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let unit = FaUnitRef {
            code: "USD".into(),
            version: 2,
        };
        let scales = FaUnitScales::from_rows([(unit.clone(), scale)]).unwrap();
        Self {
            book,
            scales,
            unit,
            basis,
            scale,
        }
    }
    fn outcome(
        &self,
        amount: i128,
        rate: Ratio,
        elapsed_micros: i64,
        rule: RoundingRule,
    ) -> DiscountOutcome {
        discount(
            &[DatedCash {
                amount: Money {
                    unit: self.unit.clone(),
                    basis: self.basis,
                    mantissa: amount,
                },
                settlement_at: ForestTime::from_micros(elapsed_micros),
            }],
            &RateClaim {
                value: rate,
                basis: self.basis,
                valuation_at: ForestTime::EPOCH,
                compounding: Compounding::Annual,
                day_count: DayCount::Act365Fixed,
                source: RateSource::OwnerHurdle,
            },
            &self.book,
            &self.scales,
            Some(&Rounding {
                scale: self.scale,
                rule,
                site: RoundingSiteId::new("discounted-score-test").unwrap(),
            }),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
    fn convert(&self, value: &DiscountOutcome) -> ScoreEnclosure {
        discounted_enclosure(value, &self.book, &self.scales, &mut WorkBudget::default()).unwrap()
    }
}
const YEAR: i64 = 365 * 86_400_000_000;

#[test]
fn exact_fractional_present_values_widen_in_both_signed_directions() {
    let f = Fixture::new(2);
    for (amount, bounds) in [(100, (95, 96)), (-100, (-96, -95))] {
        let outcome = f.outcome(
            amount,
            Ratio::new(1, 20).unwrap(),
            YEAR,
            RoundingRule::HalfEven,
        );
        assert!(matches!(outcome.record.bounds, DiscountBounds::Exact(_)));
        let result = f.convert(&outcome);
        assert_eq!((result.lower.mantissa, result.upper.mantissa), bounds);
        assert_eq!(result.lower.unit, outcome.amount.unit);
        assert_eq!(result.upper.basis, outcome.amount.basis);
    }
}

#[test]
fn outward_irrational_discount_keeps_its_proof_bounds() {
    let f = Fixture::new(2);
    // Independent decimal value: 100 / sqrt(1.05) = 97.590007294853317935...
    for (amount, expected) in [(10_000, (9759, 9760)), (-10_000, (-9760, -9759))] {
        let outcome = f.outcome(
            amount,
            Ratio::new(1, 20).unwrap(),
            YEAR / 2,
            RoundingRule::HalfEven,
        );
        assert!(matches!(
            outcome.record.bounds,
            DiscountBounds::Outward { .. }
        ));
        let result = f.convert(&outcome);
        assert_eq!((result.lower.mantissa, result.upper.mantissa), expected);
    }
}

#[test]
fn every_admitted_currency_scale_and_display_rule_preserves_minor_units() {
    for scale in [0, 2, 6, 38, 80, 255] {
        let f = Fixture::new(scale);
        for &rule in RoundingRule::ALL {
            for (amount, expected) in [(3, (1, 2)), (-3, (-2, -1))] {
                let outcome = f.outcome(amount, Ratio::ONE, YEAR, rule);
                let result = f.convert(&outcome);
                assert_eq!((result.lower.mantissa, result.upper.mantissa), expected);
            }
        }
    }
}

#[test]
fn zero_and_exact_full_range_minor_amounts_remain_singletons() {
    let f = Fixture::new(2);
    for amount in [0, 1, -1, i128::MAX, i128::MIN] {
        let outcome = f.outcome(amount, Ratio::ZERO, YEAR, RoundingRule::HalfEven);
        let result = f.convert(&outcome);
        assert_eq!(result.lower, outcome.amount);
        assert_eq!(result.upper, outcome.amount);
    }
}

#[test]
fn rounding_displayed_arms_first_cannot_manufacture_a_paired_point_gain() {
    let f = Fixture::new(2);
    let candidate = f.outcome(21, Ratio::new(1, 20).unwrap(), YEAR, RoundingRule::HalfEven);
    let comparator = f.outcome(20, Ratio::new(1, 20).unwrap(), YEAR, RoundingRule::HalfEven);
    assert_eq!(candidate.amount.mantissa - comparator.amount.mantissa, 1);
    let paired = pair_enclosures(
        &f.convert(&candidate),
        &f.convert(&comparator),
        &f.book,
        &f.scales,
    )
    .unwrap();
    assert_eq!((paired.lower.mantissa, paired.upper.mantissa), (0, 1));
}

#[test]
fn malformed_mismatched_or_mutated_discount_records_refuse() {
    let f = Fixture::new(2);
    let original = f.outcome(
        100,
        Ratio::new(1, 20).unwrap(),
        YEAR,
        RoundingRule::HalfEven,
    );
    for change in 0..11 {
        let mut changed = original.clone();
        match change {
            0 => changed.amount.mantissa += 1,
            1 => changed.record.mantissa += 1,
            2 => changed.record.rounding.scale += 1,
            3 => changed.amount.unit.version += 1,
            4 => changed.amount.basis = MoneyBasisId(Digest32([255; 32])),
            5 => changed.record.work_used = changed.record.work_limit + 1,
            6 => changed.record.bounds = DiscountBounds::Exact(vec![0; 4096]),
            7 => {
                changed.record.bounds = DiscountBounds::Outward {
                    lo: WideFrac::integer(2).to_bytes(),
                    hi: WideFrac::integer(1).to_bytes(),
                }
            }
            8 => {
                changed.record.mantissa = 0;
                changed.amount.mantissa = 0;
            }
            9 => changed.record.method = MethodEditionId::new("discount-v2").unwrap(),
            _ => changed.record.work_limit = DEFAULT_WORK_LIMIT + 1,
        }
        assert!(
            discounted_enclosure(&changed, &f.book, &f.scales, &mut WorkBudget::default()).is_err()
        );
    }
    let mut overlong = original;
    overlong.amount.unit.code = "x".repeat(33);
    assert_eq!(
        discounted_enclosure(&overlong, &f.book, &f.scales, &mut WorkBudget::default())
            .unwrap_err()
            .code()
            .0,
        628
    );
}

#[test]
fn canonical_fraction_work_and_outward_range_failures_never_clamp() {
    let f = Fixture::new(0);
    let original = f.outcome(1, Ratio::ONE, YEAR, RoundingRule::HalfEven);
    assert!(matches!(
        discounted_enclosure(
            &original,
            &f.book,
            &f.scales,
            &mut WorkBudget::new(0).unwrap()
        ),
        Err(BoundedError::Arithmetic(_))
    ));
    let mut noncanonical = original.clone();
    let mut fraction = WideInt::from_u128(2).to_bytes();
    fraction.extend_from_slice(&WideInt::from_u128(4).to_bytes());
    noncanonical.record.bounds = DiscountBounds::Exact(fraction);
    assert!(matches!(
        discounted_enclosure(
            &noncanonical,
            &f.book,
            &f.scales,
            &mut WorkBudget::default()
        ),
        Err(BoundedError::Arithmetic(WideError::InvalidEncoding))
    ));

    // The displayed value can fit while an outward integer endpoint does not.
    // Refuse rather than silently clamping at i128::MAX.
    let mut w = WorkBudget::default();
    let fraction = WideFrac::new(WideInt::from_u128(1), WideInt::from_u128(4), &mut w).unwrap();
    let exact = WideFrac::integer(i128::MAX).add(&fraction, &mut w).unwrap();
    let mut overflow = original;
    overflow.record.bounds = DiscountBounds::Exact(exact.to_bytes());
    overflow.record.mantissa = i128::MAX;
    overflow.amount.mantissa = i128::MAX;
    assert!(matches!(
        discounted_enclosure(&overflow, &f.book, &f.scales, &mut w),
        Err(BoundedError::Arithmetic(WideError::OutOfRange))
    ));
}
