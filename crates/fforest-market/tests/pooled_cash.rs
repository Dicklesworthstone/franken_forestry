#[path = "support/property.rs"]
mod property;
use fforest_core::canonical;
use fforest_core::units::ExactQty;
use fforest_landbase::UNIT_SQUARE_METRE;
use fforest_market::value::stand_cash::*;
use property::*;

#[test]
fn successive_deficits_share_cash_but_same_day_receipts_must_wait() {
    let x = Parcel::new(1, 2026, 2027, 4);
    let y = Parcel::new(2, 2028, 2029, 4);
    let choices = [x.choose(true), y.choose(true)];
    let replay =
        |y: &Parcel, n| pooled_cash(&[x.offer(), y.offer()], &choices, funds(n, 1)).unwrap();
    let good = replay(&y, 5);
    assert_eq!(good.required_cents, 5);
    assert_eq!(good.first_gap_at, None);
    assert_eq!(good.ending_units, 5 * good.units_per_cent);
    assert_eq!(replay(&y, 4).first_gap_at, Some(at(2026)));
    assert_eq!(
        good,
        pooled_cash(
            &[y.offer(), x.offer()],
            &[choices[1].clone(), choices[0].clone()],
            funds(5, 1)
        )
        .unwrap()
    );
    // Move just the first receipt. Nothing about the second payment changes.
    let later = Parcel::new(1, 2026, 2028, 4);
    let same = pooled_cash(&[later.offer(), y.offer()], &choices, funds(5, 1)).unwrap();
    assert_eq!((same.required_cents, same.required_if_netted_cents), (9, 5));
    assert_eq!(same.first_gap_at, Some(at(2028)));
    assert_eq!(same.first_gap_units, -same.minimum_headroom_units);
    assert!(same.minimum_headroom_units < 0);
    assert_eq!(replay(&Parcel::new(2, 2026, 2027, 4), 9).required_cents, 9);
    for (step, cash) in [("early", good), ("same_day", same)] {
        let bytes = canonical::encode(&cash.report).unwrap();
        println!("PROPERTY {step} {}", String::from_utf8(bytes).unwrap());
    }
}

#[test]
fn opening_floor_even_for_idle_and_subcent_costs() {
    let mut x = Parcel::new(1, 2027, 2028, 4);
    x.area = ExactQty::new(1, 4, UNIT_SQUARE_METRE);
    let cash = |active, n, f| pooled_cash(&[x.offer()], &[x.choose(active)], funds(n, f)).unwrap();
    let idle = cash(false, 0, 3);
    assert_eq!(
        (idle.required_cents, idle.first_gap_at),
        (3, Some(at(2026)))
    );
    assert_eq!(cash(false, 0, 0).minimum_headroom_units, 0);
    let short = cash(true, 3, 3);
    assert_eq!(short.required_cents, 4);
    assert!(short.first_gap_units > 0 && short.first_gap_units < short.units_per_cent);
    assert_eq!(short.first_gap_at, Some(at(2027)));
    assert_eq!(
        short.report.get("first_gap_cents").unwrap().as_str(),
        Some("0")
    );
    assert_eq!(cash(true, 4, 3).first_gap_at, None);
}

#[test]
fn reject_unbound_choices_mixed_cuts_and_overflow() {
    let x = Parcel::new(1, 2026, 2027, 4);
    let mut y = Parcel::new(2, 2028, 2029, 4);
    let a = x.choose(true);
    let b = y.choose(true);
    let invalid =
        |y: &Parcel, ids: &[_]| pooled_cash(&[x.offer(), y.offer()], ids, funds(4, 0)).is_err();
    assert!(invalid(&y, std::slice::from_ref(&a)));
    assert!(invalid(&y, &[a.clone(), a.clone()]));
    let mut forged = b.clone();
    forged.2 = x.a.column;
    assert!(invalid(&y, &[a.clone(), forged]));
    let ids = [a, b];
    y.a.belief.cut.0 = x.a.column;
    y.b.belief.cut = y.a.belief.cut;
    assert!(invalid(&y, &ids));
    y.a.belief.cut = x.a.belief.cut;
    y.b.belief.cut = x.a.belief.cut;
    y.area = ExactQty::new(i128::MAX, 4, UNIT_SQUARE_METRE);
    assert!(invalid(&y, &ids));
}
