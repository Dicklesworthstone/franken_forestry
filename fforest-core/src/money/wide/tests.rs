use super::*;

#[test]
fn signed_arithmetic_matches_independent_machine_integer_oracle() {
    let mut state = 0x3278_7921_4a9d_3956_u64;
    for _ in 0..600 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a = i128::from(state as i64);
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let b = i128::from(state as i64 | 1);
        let mut work = WorkBudget::default();
        let x = WideInt::from_i128(a);
        let y = WideInt::from_i128(b);
        assert_eq!(x.add(&y, &mut work).unwrap().to_i128().unwrap(), a + b);
        assert_eq!(x.sub(&y, &mut work).unwrap().to_i128().unwrap(), a - b);
        assert_eq!(x.mul(&y, &mut work).unwrap().to_i128().unwrap(), a * b);
        let (q, r) = x.div_rem(&y, &mut work).unwrap();
        assert_eq!(q.to_i128().unwrap(), a / b);
        assert_eq!(r.to_i128().unwrap(), a % b);
        assert_eq!(q.mul(&y, &mut work).unwrap().add(&r, &mut work).unwrap(), x);
        assert_eq!(x.cmp(&y, &mut work).unwrap(), a.cmp(&b));
    }
}
#[test]
fn fractional_arithmetic_reduces_and_preserves_associativity() {
    let mut work = WorkBudget::default();
    for a in -7..=7 {
        for b in 1..=11 {
            let x = WideFrac::new(WideInt::from_i128(a), WideInt::from_i128(b), &mut work).unwrap();
            let y = WideFrac::from_ratio(Ratio::new(7, 13).unwrap());
            let z = WideFrac::from_ratio(Ratio::new(-5, 11).unwrap());
            assert_eq!(x.add(&y, &mut work).unwrap(), y.add(&x, &mut work).unwrap());
            let lhs = x.add(&y, &mut work).unwrap().add(&z, &mut work).unwrap();
            let rhs = x.add(&y.add(&z, &mut work).unwrap(), &mut work).unwrap();
            assert_eq!(lhs, rhs);
            assert_eq!(x.mul(&y, &mut work).unwrap().div(&y, &mut work).unwrap(), x);
            assert_eq!(WideFrac::from_bytes(&x.to_bytes(), &mut work).unwrap(), x);
        }
    }
}
#[test]
fn signed_ties_obey_all_nine_laws() {
    let expected = [
        (3, -2),
        (2, -3),
        (2, -2),
        (3, -3),
        (2, -2),
        (3, -2),
        (2, -3),
        (2, -2),
        (3, -3),
    ];
    for (rule, (positive, negative)) in RoundingRule::ALL.iter().zip(expected) {
        let mut work = WorkBudget::default();
        let x = WideFrac::from_ratio(Ratio::new(5, 2).unwrap());
        assert_eq!(x.round(*rule, &mut work).unwrap(), positive, "{rule:?}");
        assert_eq!(
            x.negated().round(*rule, &mut work).unwrap(),
            negative,
            "{rule:?}"
        );
    }
    let mut work = WorkBudget::default();
    assert_eq!(
        WideFrac::from_ratio(Ratio::new(7, 2).unwrap())
            .round(RoundingRule::HalfEven, &mut work)
            .unwrap(),
        4
    );
    assert_eq!(
        WideFrac::from_ratio(Ratio::new(-7, 2).unwrap())
            .round(RoundingRule::HalfEven, &mut work)
            .unwrap(),
        -4
    );
}
#[test]
fn canonical_bytes_reject_ambiguous_encodings() {
    assert_eq!(WideInt::from_i128(0).to_bytes(), vec![0, 0, 0]);
    assert_eq!(WideInt::from_i128(-1).to_bytes(), vec![1, 1, 0, 1, 0, 0, 0]);
    for bytes in [
        vec![1, 0, 0],
        vec![2, 0, 0],
        vec![0, 1, 0, 0, 0, 0, 0],
        vec![0, 129, 0],
        vec![0, 0, 0, 0],
    ] {
        assert_eq!(WideInt::from_bytes(&bytes), Err(WideError::InvalidEncoding));
    }
    let mut bytes = WideInt::from_u128(2).to_bytes();
    bytes.extend_from_slice(&WideInt::from_u128(4).to_bytes());
    assert_eq!(
        WideFrac::from_bytes(&bytes, &mut WorkBudget::default()),
        Err(WideError::InvalidEncoding)
    );
    for n in [i128::MIN, i128::MAX, -1, 0, 1] {
        let wide = WideInt::from_i128(n);
        assert_eq!(WideInt::from_bytes(&wide.to_bytes()).unwrap(), wide);
        assert_eq!(wide.to_i128().unwrap(), n);
    }
}
#[test]
fn caps_and_budget_refuse_before_overrun() {
    assert_eq!(
        WorkBudget::new(DEFAULT_WORK_LIMIT + 1),
        Err(WideError::InvalidWorkLimit)
    );
    let mut work = WorkBudget::new(0).unwrap();
    assert!(matches!(
        WideInt::from_u128(1).add(&WideInt::from_u128(1), &mut work),
        Err(WideError::WorkLimit { used: 0, .. })
    ));
    assert_eq!(work.used(), 0);
    let mut work = WorkBudget::default();
    let at_cap = WideInt::from_u128(1).shl(4095, &mut work).unwrap();
    assert_eq!(at_cap.limb_count(), 128);
    assert_eq!(at_cap.shl(1, &mut work), Err(WideError::LimbLimit));
    assert_eq!(at_cap.mul(&at_cap, &mut work), Err(WideError::LimbLimit));
    assert_eq!(
        WideInt::from_u128(1).shl(usize::MAX, &mut work),
        Err(WideError::LimbLimit)
    );
    assert_eq!(
        WideInt::from_i128(i128::MIN).negated().to_i128(),
        Err(WideError::OutOfRange)
    );
}
#[test]
fn cross_cancellation_avoids_needless_intermediate_overflow() {
    let mut work = WorkBudget::default();
    let power = WideInt::from_u128(1).shl(2048, &mut work).unwrap();
    let x = WideFrac::new(power.clone(), WideInt::from_u128(3), &mut work).unwrap();
    let inverse = WideFrac::new(WideInt::from_u128(3), power, &mut work).unwrap();
    assert_eq!(x.mul(&inverse, &mut work).unwrap(), WideFrac::integer(1));
    assert_eq!(
        x.add(&x.negated(), &mut work).unwrap(),
        WideFrac::integer(0)
    );
}
