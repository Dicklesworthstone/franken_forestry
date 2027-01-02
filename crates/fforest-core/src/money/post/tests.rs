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

fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// Random amounts count hundred-millionths of a dollar, so one cent is a million of them.
const CENT: i128 = 1_000_000;
fn exact(id: u32, value: i64) -> (LegId, WideFrac) {
    let dollars = Ratio::new(value, 100_000_000).unwrap();
    (LegId(id), WideFrac::from_ratio(dollars))
}
fn half_even_cents(value: i128) -> i128 {
    let (floor, rest) = (value.div_euclid(CENT), value.rem_euclid(CENT));
    match (2 * rest).cmp(&CENT) {
        Ordering::Less => floor,
        Ordering::Equal => floor + floor.rem_euclid(2),
        Ordering::Greater => floor + 1,
    }
}

#[test]
fn a_hundred_thousand_random_postings_allocate_by_same_sign_largest_remainder() {
    // Coarse steps make whole cents, equal remainders and half-cent ties common.
    const STEPS: [i64; 8] = [1, 10, 100, 1_000, 10_000, 100_000, 500_000, 1_000_000];
    let f = Fixture::new(2);
    let mut state = 0x5EED_0039;
    for _ in 0..100_000 {
        let n = 1 + (xorshift(&mut state) % 12) as u32;
        // Ids fall as the input order rises.
        let legs: Vec<(u32, i64)> = (0..n)
            .map(|i| {
                let step = STEPS[(xorshift(&mut state) % 8) as usize];
                let value = (xorshift(&mut state) % 2_000_000_001) as i64 - 1_000_000_000;
                (100 - i, value / step * step)
            })
            .collect();
        let total = half_even_cents(legs.iter().map(|&(_, v)| i128::from(v)).sum());
        let mut expected: BTreeMap<LegId, i128> = legs
            .iter()
            .map(|&(id, v)| (LegId(id), i128::from(v) / CENT))
            .collect();
        let units = total - expected.values().sum::<i128>();
        let mut ranked: Vec<(i128, u32)> = legs
            .iter()
            .map(|&(id, v)| ((i128::from(v) % CENT) * units.signum(), id))
            .filter(|&(remainder, _)| remainder > 0)
            .collect();
        ranked.sort_by_key(|&(remainder, id)| (-remainder, id));
        for &(_, id) in &ranked[..units.unsigned_abs() as usize] {
            *expected.get_mut(&LegId(id)).unwrap() += units.signum();
        }
        assert_eq!(expected.values().sum::<i128>(), total);

        // Negating every leg negates the total and the allocation.
        for sign in [1, -1] {
            let input: Vec<_> = legs.iter().map(|&(id, v)| exact(id, sign * v)).collect();
            let posting = f.post(&input).unwrap();
            let sign = i128::from(sign);
            assert_eq!(posting.rounding.output.mantissa, sign * total, "{legs:?}");
            let posted: BTreeMap<_, _> = posting
                .legs
                .iter()
                .map(|(id, money)| (*id, sign * money.mantissa))
                .collect();
            assert_eq!(posted, expected, "{legs:?}");
        }
    }
}

#[test]
fn splitting_or_merging_legs_before_rounding_keeps_the_total() {
    let f = Fixture::new(2);
    let mut state = 0x5EED_0039;
    let total = |legs: &[(LegId, WideFrac)]| f.post(legs).unwrap().rounding;
    for _ in 0..10_000 {
        let mut value = || (xorshift(&mut state) % 20_000_001) as i64 - 10_000_000;
        let (a, b, part) = (value(), value(), value());
        let whole = total(&[exact(1, a), exact(2, b)]);
        assert_eq!(
            whole.output.mantissa,
            half_even_cents(i128::from(a) + i128::from(b))
        );
        let split = [exact(1, part), exact(2, b), exact(3, a - part)];
        assert_eq!(whole, total(&split));
        assert_eq!(whole, total(&[exact(9, a + b)]));
    }
}

#[test]
fn mandated_lines_keep_their_own_records_and_leave_a_recorded_residual() {
    let f = Fixture::new(2);
    let declared = |rule, site: &str| {
        Some(Rounding {
            rule,
            scale: 2,
            site: RoundingSiteId::new(site).unwrap(),
        })
    };
    let run = |lines: &[MandatedLine]| {
        post_mandated_lines(
            lines,
            &f.unit,
            f.basis,
            RoundingSiteId::new("fixture.total").unwrap(),
            &f.book,
            &f.fa,
            &mut WorkBudget::default(),
        )
    };
    // Three lines of 0.4 cents each round up to 1 cent, while their 1.2 cent total rounds to 1.
    let mut lines: Vec<_> = (1..=3)
        .map(|id| {
            let (id, amount) = mill(id, 4);
            MandatedLine {
                id,
                amount,
                rounding: declared(RoundingRule::Ceiling, "fixture.tax-line"),
            }
        })
        .collect();
    let posting = run(&lines).unwrap();
    assert_eq!(posting.total.output.mantissa, 1);
    assert_eq!(posting.total.rounding.rule, RoundingRule::HalfEven);
    assert_eq!(posting.total.rounding.site.as_str(), "fixture.total");
    assert_eq!(posting.residual.mantissa, -2);
    assert_eq!(posting.residual.basis, f.basis);
    assert_eq!(posting.lines.len(), 3);
    for (line, record) in lines.iter().zip(posting.lines.values()) {
        assert_eq!(Some(&record.rounding), line.rounding.as_ref());
        assert_eq!(record.input, line.amount.to_bytes());
        assert_eq!(record.output.mantissa, 1);
    }
    // A line may declare another rule than its neighbours.
    lines[1].rounding = declared(RoundingRule::Floor, "fixture.fee-line");
    assert_eq!(run(&lines).unwrap().residual.mantissa, -1);

    lines[2].rounding = None;
    let err = run(&lines).unwrap_err();
    assert!(matches!(err, PostingError::Money(e) if e.code().0 == 121));
    lines[2] = lines[0].clone();
    assert_eq!(
        run(&lines),
        Err(PostingError::DuplicateLegId { leg: LegId(1) })
    );
    let empty = run(&[]).unwrap();
    assert_eq!(empty.total.output.mantissa, 0);
    assert_eq!(empty.residual.mantissa, 0);
}
