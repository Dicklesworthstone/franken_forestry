use super::*;
use crate::{
    money::{Financing, MoneyBasis, PriceLevel, TaxBasis},
    units::Ratio,
};

struct Fixture {
    unit: FaUnitRef,
    fa: FaUnitScales,
    book: MoneyBasisBook,
    basis: MoneyBasisId,
}
impl Fixture {
    fn new(scale: u8) -> Self {
        let unit = FaUnitRef {
            code: "USD".into(),
            version: 1,
        };
        let fa = FaUnitScales::from_rows([(unit.clone(), scale)]).unwrap();
        let mut book = MoneyBasisBook::default();
        let basis = book
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        Self {
            unit,
            fa,
            book,
            basis,
        }
    }
    fn post(&self, legs: &[(LegId, WideFrac)]) -> Result<Posting, PostingError> {
        post(
            legs,
            &self.unit,
            self.basis,
            RoundingSiteId::new("fixture.post").unwrap(),
            &self.book,
            &self.fa,
            &mut WorkBudget::default(),
        )
    }
}
// Tenths of one cent, represented in dollars.
fn mill(id: u32, value: i64) -> (LegId, WideFrac) {
    (
        LegId(id),
        WideFrac::from_ratio(Ratio::new(value, 1_000).unwrap()),
    )
}

#[test]
fn half_cent_tie_posts_one_cent_to_lowest_id() {
    let f = Fixture::new(2);
    let posting = f.post(&[mill(45, 5), mill(7, 5)]).unwrap();
    assert_eq!(posting.rounding.output.mantissa, 1);
    assert_eq!(
        posting.rounding.input,
        WideFrac::from_ratio(Ratio::new(1, 100).unwrap()).to_bytes()
    );
    assert_eq!(posting.legs[&LegId(7)].mantissa, 1);
    assert_eq!(posting.legs[&LegId(45)].mantissa, 0);
    assert_eq!(posting, f.post(&[mill(7, 5), mill(45, 5)]).unwrap());
}

#[test]
fn mixed_sign_counterexample_and_negation() {
    let f = Fixture::new(2);
    for sign in [1, -1] {
        let posting = f
            .post(&[mill(1, -9 * sign), mill(2, 9 * sign), mill(3, 6 * sign)])
            .unwrap();
        assert_eq!(posting.rounding.output.mantissa, i128::from(sign));
        assert_eq!(posting.legs[&LegId(1)].mantissa, 0);
        assert_eq!(posting.legs[&LegId(2)].mantissa, i128::from(sign));
        assert_eq!(posting.legs[&LegId(3)].mantissa, 0);
    }
}

#[test]
fn allocations_conserve_the_oracle_total_for_signed_fractional_legs() {
    let f = Fixture::new(2);
    for a in -10_i64..=10 {
        for b in -10_i64..=10 {
            let values = [a + 10, b - 10, -9, 4];
            let inputs: Vec<_> = values
                .iter()
                .enumerate()
                .map(|(i, v)| mill(i as u32, *v))
                .collect();
            let settled = f.post(&inputs).unwrap();
            let sum: i64 = values.iter().sum();
            let mut expected = sum / 10;
            if sum.abs() % 10 > 5 || (sum.abs() % 10 == 5 && expected % 2 != 0) {
                expected += sum.signum();
            }
            assert_eq!(settled.rounding.output.mantissa, i128::from(expected));
            assert_eq!(
                settled.legs.values().map(|x| x.mantissa).sum::<i128>(),
                i128::from(expected)
            );
            for (id, exact) in values.iter().enumerate() {
                assert!(
                    (settled.legs[&LegId(id as u32)].mantissa * 10 - i128::from(*exact)).abs() < 10
                );
            }
        }
    }
}

#[test]
fn wide_intermediate_sum_can_cancel_and_real_overflow_refuses() {
    let f = Fixture::new(0);
    let max = WideFrac::integer(i128::MAX);
    let min = WideFrac::integer(i128::MIN);
    let legs = [
        (LegId(3), min),
        (LegId(1), max.clone()),
        (LegId(2), max.clone()),
    ];
    assert_eq!(
        f.post(&legs).unwrap().rounding.output.mantissa,
        i128::MAX - 1
    );
    let err = f.post(&legs[1..]).unwrap_err();
    assert!(matches!(err, PostingError::Money(e) if e.code().0 == 111));
    let half = WideFrac::from_ratio(Ratio::new(1, 2).unwrap());
    let overflow_leg = max.add(&half, &mut WorkBudget::default()).unwrap();
    let err = f
        .post(&[(LegId(1), overflow_leg), (LegId(2), WideFrac::integer(-2))])
        .unwrap_err();
    assert!(matches!(err, PostingError::Money(e) if e.code().0 == 111));
}

#[test]
fn duplicate_ids_fail_and_empty_set_balances() {
    let f = Fixture::new(2);
    assert_eq!(
        f.post(&[mill(1, 2), mill(1, 3)]),
        Err(PostingError::DuplicateLegId { leg: LegId(1) })
    );
    let empty = f.post(&[]).unwrap();
    assert_eq!(empty.rounding.output.mantissa, 0);
    assert!(empty.legs.is_empty());
}

#[test]
fn insufficient_work_returns_no_partial_allocation() {
    let f = Fixture::new(2);
    let inputs = [mill(1, 4), mill(2, 7), mill(3, 3)];
    let run = |work: &mut WorkBudget| {
        post(
            &inputs,
            &f.unit,
            f.basis,
            RoundingSiteId::new("fixture.post").unwrap(),
            &f.book,
            &f.fa,
            work,
        )
    };
    let mut budget = WorkBudget::default();
    run(&mut budget).unwrap();
    let err = run(&mut WorkBudget::new(budget.used() - 1).unwrap()).unwrap_err();
    assert!(matches!(err, PostingError::Money(e) if e.code().0 == 242));
}
