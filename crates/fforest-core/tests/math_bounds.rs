use fforest_core::{
    ids::RoundingSiteId,
    math::{RationalBounds, ln_bounds, sqrt_bounds},
    money::{
        Rounding, RoundingRule,
        discount::{Compounding, DiscountLeg, discount_terms},
        wide::{DEFAULT_WORK_LIMIT, MAX_LIMBS, WideError, WideFrac, WideInt, WorkBudget},
    },
    time::YearFraction,
    units::Ratio,
};
use std::cmp::Ordering;

fn fraction(num: i128, den: u64) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(num),
        WideInt::from_u128(u128::from(den)),
        &mut WorkBudget::default(),
    )
    .unwrap()
}

fn power_two(exponent: i32) -> WideFrac {
    let mut work = WorkBudget::default();
    let value = WideInt::from_u128(1)
        .shl(exponent.unsigned_abs() as usize, &mut work)
        .unwrap();
    let one = WideInt::from_u128(1);
    let (num, den) = if exponent < 0 {
        (one, value)
    } else {
        (value, one)
    };
    WideFrac::new(num, den, &mut work).unwrap()
}

fn le(left: &WideFrac, right: &WideFrac) {
    assert_ne!(
        left.cmp(right, &mut WorkBudget::default()).unwrap(),
        Ordering::Greater,
        "{left:?} must be <= {right:?}",
    );
}

// Independent fixtures generated with Python Decimal at 110 decimal digits,
// then truncated downward to 90 places. The following decimal cell encloses
// the reference value. Neither test parsing nor production uses binary floats.
const LN_2: &str =
    "0.693147180559945309417232121458176568075500134360255254120680009493393621969694715605863326";
const LN_10: &str =
    "2.302585092994045684017991454684364207601101488628772976033327900967572609677352480235997205";
const LN_THREE_HALVES: &str =
    "0.405465108108164381978013115464349136571990423462494197614014324144100671248914251267752427";
const SQRT_2: &str =
    "1.414213562373095048801688724209698078569671875376948073176679737990732478462107038850387534";
const SQRT_THIRD: &str =
    "0.577350269189625764509148780501957455647601751270126876018602326483977672302933345693715395";

fn decimal_cell(value: &str) -> RationalBounds {
    let mut work = WorkBudget::default();
    let mut coefficient = WideInt::from_u128(0);
    for digit in value.bytes().filter(|c| *c != b'.') {
        assert!(digit.is_ascii_digit());
        coefficient = coefficient
            .mul(&WideInt::from_u128(10), &mut work)
            .unwrap()
            .add(&WideInt::from_u128(u128::from(digit - b'0')), &mut work)
            .unwrap();
    }
    let places = value.split_once('.').unwrap().1.len();
    let denominator = WideInt::from_u128(10)
        .pow(places as u128, &mut work)
        .unwrap();
    let upper = coefficient.add(&WideInt::from_u128(1), &mut work).unwrap();
    RationalBounds {
        lower: WideFrac::new(coefficient, denominator.clone(), &mut work).unwrap(),
        upper: WideFrac::new(upper, denominator, &mut work).unwrap(),
    }
}

fn encloses(outer: &RationalBounds, inner: &RationalBounds) {
    le(&outer.lower, &inner.lower);
    le(&inner.upper, &outer.upper);
}

#[test]
fn certified_bounds_contain_independent_decimal_cells() {
    for precision in [16, 64, 128, 256] {
        for (value, decimal) in [
            (fraction(2, 1), LN_2),
            (fraction(10, 1), LN_10),
            (fraction(3, 2), LN_THREE_HALVES),
        ] {
            let bounds = ln_bounds(&value, precision, &mut WorkBudget::default()).unwrap();
            encloses(&bounds, &decimal_cell(decimal));
        }
        for (value, decimal) in [(fraction(2, 1), SQRT_2), (fraction(1, 3), SQRT_THIRD)] {
            let bounds = sqrt_bounds(&value, precision, &mut WorkBudget::default()).unwrap();
            encloses(&bounds, &decimal_cell(decimal));
        }
    }
}

#[test]
fn square_root_endpoints_prove_both_inequalities_and_one_grid_unit_width() {
    for precision in [16, 64, 256] {
        let unit = power_two(-i32::from(precision));
        for numerator in [
            0,
            1,
            2,
            3,
            4,
            7,
            9,
            15,
            16,
            17,
            255,
            256,
            257,
            2_147_483_647,
        ] {
            for denominator in [1, 3, 16, 101] {
                let value = fraction(numerator, denominator);
                let bounds = sqrt_bounds(&value, precision, &mut WorkBudget::default()).unwrap();
                let mut work = WorkBudget::default();
                assert!(!bounds.lower.is_negative());
                le(&bounds.lower.mul(&bounds.lower, &mut work).unwrap(), &value);
                le(&value, &bounds.upper.mul(&bounds.upper, &mut work).unwrap());
                let width = bounds.upper.sub(&bounds.lower, &mut work).unwrap();
                assert!(width.is_zero() || width == unit);
                if !width.is_zero() {
                    assert_eq!(
                        value
                            .cmp(
                                &bounds.upper.mul(&bounds.upper, &mut work).unwrap(),
                                &mut work
                            )
                            .unwrap(),
                        Ordering::Less,
                    );
                }
            }
        }
    }
}

#[test]
fn exact_dyadic_roots_and_log_one_have_identical_endpoints() {
    for precision in [16, 64, 256] {
        for (value, root) in [
            (fraction(0, 1), fraction(0, 1)),
            (fraction(1, 1), fraction(1, 1)),
            (fraction(4, 1), fraction(2, 1)),
            (fraction(9, 16), fraction(3, 4)),
            (fraction(289, 64), fraction(17, 8)),
        ] {
            let bounds = sqrt_bounds(&value, precision, &mut WorkBudget::default()).unwrap();
            assert_eq!(bounds.lower, root);
            assert_eq!(bounds.upper, root);
        }
        let bounds =
            ln_bounds(&WideFrac::integer(1), precision, &mut WorkBudget::default()).unwrap();
        assert_eq!(bounds.lower, WideFrac::integer(0));
        assert_eq!(bounds.upper, bounds.lower);
    }
}

#[test]
fn division_remainder_prevents_false_exact_square_roots() {
    let mut work = WorkBudget::default();
    let value = WideFrac::integer(1)
        .add(&power_two(-40), &mut work)
        .unwrap();
    let bounds = sqrt_bounds(&value, 16, &mut work).unwrap();
    assert_eq!(bounds.lower, WideFrac::integer(1));
    assert_eq!(bounds.upper, fraction(65_537, 65_536));
    let tiny = sqrt_bounds(&power_two(-80), 16, &mut work).unwrap();
    assert_eq!(tiny.lower, WideFrac::integer(0));
    assert_eq!(tiny.upper, fraction(1, 65_536));
}

#[test]
fn positive_and_negative_scale_extremes_remain_enclosed() {
    let logarithm = decimal_cell(LN_2);
    for exponent in [-512, -64, -1, 1, 64, 512] {
        let mut work = WorkBudget::default();
        let factor = WideFrac::integer(i128::from(exponent));
        let a = logarithm.lower.mul(&factor, &mut work).unwrap();
        let b = logarithm.upper.mul(&factor, &mut work).unwrap();
        let reference = if exponent < 0 {
            RationalBounds { lower: b, upper: a }
        } else {
            RationalBounds { lower: a, upper: b }
        };
        let value = power_two(exponent);
        let bounds = ln_bounds(&value, 128, &mut work).unwrap();
        encloses(&bounds, &reference);
        if exponent % 2 == 0 {
            let root = sqrt_bounds(&value, 256, &mut work).unwrap();
            assert_eq!(root.lower, power_two(exponent / 2));
            assert_eq!(root.upper, root.lower);
        }
    }
}

#[test]
fn logarithm_is_ordered_across_unit_and_scale_boundaries() {
    for precision in [16, 64, 256] {
        let mut previous = None::<RationalBounds>;
        for value in [
            fraction(1, 8),
            fraction(1, 2),
            fraction(7, 8),
            fraction(1, 1),
            fraction(9, 8),
            fraction(3, 2),
            fraction(2, 1),
            fraction(8, 1),
        ] {
            let next = ln_bounds(&value, precision, &mut WorkBudget::default()).unwrap();
            if let Some(prior) = previous {
                assert_eq!(
                    prior
                        .upper
                        .cmp(&next.lower, &mut WorkBudget::default())
                        .unwrap(),
                    Ordering::Less,
                );
            }
            previous = Some(next);
        }
    }
}

#[test]
fn invalid_domains_precisions_and_resource_exhaustion_refuse() {
    for precision in [0, 15, 257, u16::MAX] {
        let mut work = WorkBudget::default();
        assert_eq!(
            ln_bounds(&WideFrac::integer(1), precision, &mut work),
            Err(WideError::OutOfRange)
        );
        assert_eq!(
            sqrt_bounds(&WideFrac::integer(0), precision, &mut work),
            Err(WideError::OutOfRange)
        );
        assert_eq!(work.used(), 0);
    }
    for value in [WideFrac::integer(-1), WideFrac::integer(0)] {
        assert_eq!(
            ln_bounds(&value, 64, &mut WorkBudget::default()),
            Err(WideError::OutOfRange)
        );
    }
    assert_eq!(
        sqrt_bounds(&WideFrac::integer(-1), 64, &mut WorkBudget::default()),
        Err(WideError::OutOfRange)
    );
    for (value, limit) in [(WideFrac::integer(0), 0), (WideFrac::integer(2), 32)] {
        let mut work = WorkBudget::new(limit).unwrap();
        assert!(matches!(
            sqrt_bounds(&value, 64, &mut work),
            Err(WideError::WorkLimit { .. })
        ));
        assert!(work.used() <= limit);
    }
    for (value, limit) in [(WideFrac::integer(1), 0), (WideFrac::integer(2), 32)] {
        let mut work = WorkBudget::new(limit).unwrap();
        assert!(matches!(
            ln_bounds(&value, 64, &mut work),
            Err(WideError::WorkLimit { .. })
        ));
        assert!(work.used() <= limit);
    }
    let maximum_scale = power_two((MAX_LIMBS * 32 - 1) as i32);
    assert_eq!(
        sqrt_bounds(&maximum_scale, 16, &mut WorkBudget::default()),
        Err(WideError::LimbLimit)
    );
    assert_eq!(
        ln_bounds(&maximum_scale, 16, &mut WorkBudget::default()),
        Err(WideError::LimbLimit)
    );
}

#[test]
fn logarithm_reuse_preserves_existing_discount_proof_bytes_and_work() {
    // Captured before extracting log normalization: these digests include the
    // full canonical record, including bounds, input identity, and work usage.
    let fixtures = [
        (
            1,
            20,
            1,
            2,
            Compounding::Annual,
            48_372,
            "6a695480220ec06e782e8fec83d86e950472f369688c1fab1a4758b347b504e0",
        ),
        (
            -1,
            2,
            2,
            3,
            Compounding::Annual,
            143_500,
            "bbbfee19cac3198f21d2204cd3fb35b3a48703673594bc3f09b2ff15f831fca4",
        ),
        (
            4,
            1,
            7,
            3,
            Compounding::Annual,
            209_848,
            "40fdb7b1dcd2b0023ff949eded5b1a84fa719d5b350817c77bcb1cb3039f3513",
        ),
        (
            1,
            20,
            30,
            1,
            Compounding::Annual,
            1_856,
            "02df08a2a6ea12c5ea92d9003efa1fcf638e835c2ed7fc8fc00016dc922032ad",
        ),
        (
            1,
            20,
            1,
            2,
            Compounding::Continuous,
            20_866,
            "6d519debdeebeb72908b12486789d1590af872923365ee9fd3aedef719d3a963",
        ),
    ];
    for (n, d, t, u, compounding, work, digest) in fixtures {
        let record = discount_terms(
            &[DiscountLeg {
                mantissa: 100_000,
                at: YearFraction::new_checked(t, u).unwrap(),
            }],
            Ratio::new(n, d).unwrap(),
            compounding,
            &Rounding {
                rule: RoundingRule::HalfEven,
                scale: 2,
                site: RoundingSiteId::new("math.log-reuse").unwrap(),
            },
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(record.work_used, work);
        assert_eq!(record.digest().unwrap().to_hex(), digest);
    }
}
