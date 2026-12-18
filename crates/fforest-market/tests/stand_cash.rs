//! Stand ledger boundaries, event settlement and DCF without CLI fixtures.
use fforest_core::{
    canonical::Canonical,
    ids::{
        Digest32, EvidenceCutId, FamilyDigest, HostId, RealizationIdx, RealizationSetId, RegimeId,
        SpecHash, StandId, TruthCommitment, WorldId, WorldKind,
    },
    time::{CivilDate, ForestTime},
    units::{ExactQty, MeasUnit, ProductClass, QtyValue},
};
use fforest_growth::{
    cards::{TreatmentKind, UNIT_DIMENSIONLESS},
    inventory::obs::{RemovalsFt3Ac, VolumeFt3Ac},
    state::ProductVec,
};
use fforest_market::{
    regime::{CashEvent, CashItem, StandBeliefRef, UNIT_CUFT_PER_ACRE},
    value::stand_cash::*,
};

fn opening(rate: f64) -> ProductVec {
    ProductVec([rate, 0., 0., 0., 0., 0.])
}

#[test]
fn opening_prices_settle_each_product_once() {
    use ProductClass::{ChipNSaw, Sawlog};
    let mark = |rates, quotes: &[_]| {
        value_opening(OpeningStock::PerAcre(rates), quotes)
            .unwrap()
            .get("total_cents")
            .unwrap()
            .as_int()
            .unwrap()
    };
    for (rate, expected) in [(50., 0), (150., 2), (250., 2)] {
        assert_eq!(mark(opening(rate), &[(Sawlog, 1)]), expected);
    }
    let mixed = ProductVec([50., 50., 0., 0., 0., 0.]);
    assert_eq!(mark(mixed, &[(Sawlog, 1), (ChipNSaw, 1)]), 0);
    assert_eq!(mark(mixed, &[(ChipNSaw, 1), (Sawlog, 1)]), 0);
    assert_eq!(mark(opening(1.), &[(Sawlog, 0)]), 0);
    assert_eq!(mark(opening(0.), &[]), 0);
    let refuses = |rates, quotes: &[_]| {
        assert!(value_opening(OpeningStock::PerAcre(rates), quotes).is_err());
    };
    refuses(mixed, &[(Sawlog, 1)]);
    refuses(opening(1.), &[(Sawlog, 1), (Sawlog, 1)]);
    for rate in [-1., f64::NAN, f64::INFINITY] {
        refuses(opening(rate), &[(Sawlog, 0)]);
    }
    refuses(opening(100.), &[(Sawlog, u64::MAX)]);
    refuses(mixed, &[(Sawlog, u64::MAX - 1), (ChipNSaw, 2)]);
}

#[test]
fn ownership_rounding_is_invariant_to_subdivision() {
    use fforest_landbase::UNIT_SQUARE_METRE;
    let stand = |s: &str, area| (StandId::new(s).unwrap(), area, opening(220_000.));
    let mark =
        |rows: &[_]| value_opening(OpeningStock::Ownership(rows), &[(ProductClass::Sawlog, 1)]);
    let area = ExactQty::new(10_000, 4, UNIT_SQUARE_METRE);
    let a = stand("S1", area);
    let b = stand("S2", area);
    // Each m² alone rounds up from ~0.54 cents. Both together yield one cent.
    let whole = mark(&[stand("S1", ExactQty::new(20_000, 4, UNIT_SQUARE_METRE))]).unwrap();
    assert_eq!(whole.get("total_cents").unwrap().as_int(), Some(1));
    assert_eq!(mark(&[a.clone(), b.clone()]).unwrap(), whole);
    assert!(mark(&[]).is_err());
    assert!(mark(&[a.clone(), a.clone()]).is_err());
    assert!(mark(&[b, a]).is_err());
    for invalid in [
        ExactQty::new(0, 4, UNIT_SQUARE_METRE),
        ExactQty::new(-1, 4, UNIT_SQUARE_METRE),
        ExactQty::new(1, 0, UNIT_SQUARE_METRE),
        ExactQty::new(1, 4, UNIT_DIMENSIONLESS),
    ] {
        assert!(mark(&[stand("S1", invalid)]).is_err());
    }
}

fn at(year: i32) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, 1, 1).unwrap(), 0).unwrap()
}
fn event(item: CashItem, unit: MeasUnit, v: f64, year: i32) -> CashEvent {
    CashEvent {
        at: at(year),
        item,
        qty: QtyValue {
            unit,
            v,
            bases: Default::default(),
        },
    }
}
fn removal(q: f64) -> CashEvent {
    event(
        CashItem::Removal {
            product: ProductClass::Sawlog,
        },
        UNIT_CUFT_PER_ACRE,
        q,
        2026,
    )
}
fn pair() -> (StandPath, StandPath, StandTerms) {
    let id = |n| Digest32([n; 32]);
    let b = StandPath {
        column: id(1),
        regime: RegimeId(id(2)),
        world: WorldKind::Sim {
            world: WorldId(id(3)),
            truth: TruthCommitment::new(
                FamilyDigest(id(4)),
                id(5),
                vec![],
                HostId::new("stand-cash-test").unwrap(),
            )
            .unwrap(),
        },
        belief: StandBeliefRef {
            stand: StandId::new("S1").unwrap(),
            cut: EvidenceCutId(id(6)),
            spec: SpecHash(id(7)),
            set: RealizationSetId(id(8)),
        },
        realization: RealizationIdx(0),
        horizon_years: 2,
        terminal_at: at(2028),
        events: vec![event(CashItem::Carry, UNIT_DIMENSIONLESS, 2., 2028)],
        removals: vec![ProductVec::ZERO; 3],
    };
    let mut a = StandPath {
        column: id(9),
        regime: RegimeId(id(10)),
        ..b.clone()
    };
    a.events.push(event(
        CashItem::Treatment(TreatmentKind::Thin),
        UNIT_DIMENSIONLESS,
        1.,
        2026,
    ));
    a.events.push(removal(100.));
    a.removals[0].0[0] = 100.;
    let prices = StandTerms {
        cents_per_ccf: vec![(ProductClass::Sawlog, 10_000)],
        thin_cents_per_acre: 2000,
        plant_cents_per_tree: 50,
        obligation_cents_per_acre: 3000,
        carry: AnnualCarry::CentsPerAcre(100),
        terminal_cents_per_acre: [(a.column, 400), (b.column, 600)],
        rate_bps: 10_000,
    };
    (a, b, prices)
}

#[test]
fn mapped_comparison_rejects_columns_reused_on_another_stand() {
    let (a, b, mut terms) = pair();
    let mut c = a.clone();
    let mut d = b.clone();
    c.belief.stand = StandId::new("S2").unwrap();
    d.belief = c.belief.clone();
    let stock = StockMarks::new(
        [(a.column, ProductVec::ZERO), (b.column, ProductVec::ZERO)],
        &[],
        0,
    )
    .unwrap();
    terms.terminal_cents_per_acre = stock.amounts();
    let first = MappedPair {
        area: ExactQty::new(9_000_000, 4, fforest_landbase::UNIT_SQUARE_METRE),
        a: &a,
        b: &b,
        terms: &terms,
        stock: &stock,
    };
    let second = MappedPair {
        a: &c,
        b: &d,
        ..first
    };
    assert!(
        compare_mapped(&[first, second]).is_err(),
        "reused column IDs accepted"
    );
}

#[test]
fn mapped_comparison_compares_price_schedules_by_product_and_marks_by_column() {
    let (a, b, mut terms) = pair();
    terms.cents_per_ccf.push((ProductClass::Pulpwood, 300));
    let mut c = a.clone();
    let mut d = b.clone();
    c.belief.stand = StandId::new("S2").unwrap();
    d.belief = c.belief.clone();
    c.column = Digest32([20; 32]);
    d.column = Digest32([21; 32]);
    let prices = [(ProductClass::Sawlog, 500), (ProductClass::Pulpwood, 200)];
    let first = StockMarks::new(
        [(a.column, opening(50.)), (b.column, opening(10.))],
        &prices,
        0,
    )
    .unwrap();
    let second = StockMarks::new(
        [(c.column, opening(50.)), (d.column, opening(10.))],
        &[prices[1], prices[0]],
        0,
    )
    .unwrap();
    terms.terminal_cents_per_acre = first.amounts();
    let mut other = terms.clone();
    other.terminal_cents_per_acre = second.amounts();
    other.terminal_cents_per_acre.reverse();
    other.cents_per_ccf.reverse();
    let area = ExactQty::new(9_000_000, 4, fforest_landbase::UNIT_SQUARE_METRE);
    let run = |t: &StandTerms| {
        compare_mapped(&[
            MappedPair {
                area,
                a: &a,
                b: &b,
                terms: &terms,
                stock: &first,
            },
            MappedPair {
                area,
                a: &c,
                b: &d,
                terms: t,
                stock: &second,
            },
        ])
    };
    run(&other).expect("equivalent quote and terminal orders");
    other.cents_per_ccf[0].1 += 1;
    assert!(run(&other).is_err());
}

#[test]
fn mapped_price_bands_use_whole_cents_and_preserve_repeated_ties() {
    let (mut a, mut b, mut terms) = pair();
    let q = ProductClass::Sawlog;
    terms.thin_cents_per_acre = 0;
    terms.rate_bps = 0;
    terms.cents_per_ccf[0].1 = 0;
    a.events.pop();
    a.events.push(removal(20.));
    a.removals[0].0[0] = 20.;
    b.events.push(removal(15.));
    b.removals[0].0[0] = 15.;
    let stock = StockMarks::new(
        [(a.column, opening(15.)), (b.column, opening(20.))],
        &[(q, 0)],
        200,
    )
    .unwrap();
    terms.terminal_cents_per_acre = stock.amounts();
    let row = MappedPair {
        area: ExactQty::new(80_937_128, 4, fforest_landbase::UNIT_SQUARE_METRE),
        a: &a,
        b: &b,
        terms: &terms,
        stock: &stock,
    };
    let pairs = std::slice::from_ref(&row);
    // Just under two acres. At 3 cents/CCF only 20 ft³ rounds to a cent
    // per acre. The closing stock sizes deliberately reverse the result.
    for (kind, sign) in [(MappedQuote::Removal(q), 1), (MappedQuote::Closing(q), -1)] {
        let (base, bands) = mapped_price_bands(pairs, kind, 0, 12).unwrap();
        assert_eq!(base.totals_cents, [0, 0]);
        let expected = [(0, 2, 0), (3, 3, 2), (4, 7, 0), (8, 9, 2), (10, 12, 0)];
        assert_eq!(bands.len(), expected.len());
        for (band, (lo, hi, diff)) in bands.iter().zip(expected) {
            assert_eq!(
                (band.first.cents_per_ccf, band.last.cents_per_ccf),
                (lo, hi)
            );
            for point in [band.first, band.last] {
                assert_eq!(point.pv_cents[0] - point.pv_cents[1], diff * sign);
            }
        }
        assert_eq!(mapped_price_bands(pairs, kind, 3, 3).unwrap().1, [bands[1]]);
        assert!(mapped_price_bands(pairs, kind, 9, 3).is_err());
    }
    assert!(mapped_price_bands(pairs, MappedQuote::Removal(ProductClass::Pulpwood), 0, 1).is_err());
    assert!(mapped_price_bands(pairs, MappedQuote::Closing(ProductClass::Pulpwood), 0, 1).is_err());
    let mut altered = terms.clone();
    altered.terminal_cents_per_acre[0].1 += 1;
    let bad = MappedPair {
        terms: &altered,
        ..row
    };
    assert!(mapped_price_bands(&[bad], MappedQuote::Closing(q), 0, 1).is_err());
}

#[test]
fn mapped_comparison_weights_unrounded_dcf_and_rejects_mixed_support() {
    let (a, b, mut terms) = pair();
    let mut c = a.clone();
    let mut d = b.clone();
    c.belief.stand = StandId::new("S2").unwrap();
    d.belief = c.belief.clone();
    c.column = Digest32([20; 32]);
    d.column = Digest32([21; 32]);
    let stock = |x: &StandPath, y: &StandPath, v| {
        StockMarks::new(
            [(x.column, opening(v)), (y.column, ProductVec::ZERO)],
            &[(ProductClass::Sawlog, 100)],
            401,
        )
        .unwrap()
    };
    let first = stock(&a, &b, 0.);
    let second = stock(&c, &d, 100.);
    terms.terminal_cents_per_acre = first.amounts();
    let mut other = terms.clone();
    other.terminal_cents_per_acre = second.amounts();
    let area = |m2: i128| ExactQty::new(m2 * 10_000, 4, fforest_landbase::UNIT_SQUARE_METRE);
    let left = || MappedPair {
        area: area(4000),
        a: &a,
        b: &b,
        terms: &terms,
        stock: &first,
    };
    let run = |arm: &StandPath, t: &StandTerms, weight| {
        compare_mapped(&[
            left(),
            MappedPair {
                area: weight,
                a: arm,
                b: &d,
                terms: t,
                stock: &second,
            },
        ])
    };
    // At 100% per year, carry is -75 and a 401 cent residual is 100.25.
    // A: (8025.25 * 4000 + 8050.25 * 6000) / 4046.8564224 = 19867.89...
    // Weighting rounded stand PVs instead would give 19867 cents.
    let result = run(&c, &other, area(6000)).unwrap();
    assert_eq!(result.totals_cents, [19868, 62]);
    assert_eq!(result.stands[0][0].valuation.total().amount.mantissa, 8025);
    assert_eq!(result.stands[1][0].valuation.total().amount.mantissa, 8050);
    assert!(compare_mapped(&[]).is_err());
    assert!(compare_mapped(&[left(), left()]).is_err());
    assert!(run(&c, &other, area(0)).is_err());
    let mut changed = c.clone();
    changed.belief.cut = EvidenceCutId(Digest32([22; 32]));
    assert!(run(&changed, &other, area(6000)).is_err());
    changed = c.clone();
    changed.regime = RegimeId(Digest32([23; 32]));
    assert!(run(&changed, &other, area(6000)).is_err());
    other.rate_bps += 1;
    assert!(run(&c, &other, area(6000)).is_err());
}

#[test]
fn closing_stock_rounds_each_product_once_and_never_generates_cash() {
    let (a, b, mut terms) = pair();
    let balance = [
        (a.column, ProductVec([50., 50., 0., 0., 0., 0.])),
        (b.column, ProductVec::ZERO),
    ];
    let quotes = [(ProductClass::Sawlog, 3), (ProductClass::ChipNSaw, 5)];
    let marks = StockMarks::new(balance, &quotes, 400).unwrap();
    // 1.5 and 2.5 cents both round to 2. Only A has standing trees.
    assert_eq!(marks.amounts(), [(b.column, 400), (a.column, 404)]);
    terms.terminal_cents_per_acre = marks.amounts();
    let [left, right] = marks.value_pair(&a, &b, &terms).unwrap();
    let [fixed, _] = value_stand_pair(&a, &b, &terms).unwrap();
    assert_eq!(left.payments, fixed.payments);
    assert_eq!(left.valuation.total(), fixed.valuation.total());
    assert_eq!(left.valuation.continuation().amount.mantissa, 101);
    assert_eq!(right.valuation.continuation().amount.mantissa, 100);
    assert_ne!(left.valuation.digest(), fixed.valuation.digest());
    let same = StockMarks::new([balance[1], balance[0]], &[quotes[1], quotes[0]], 400).unwrap();
    assert_eq!(
        same.value_pair(&b, &a, &terms).unwrap()[1]
            .valuation
            .digest(),
        left.valuation.digest()
    );
    // 4 cents per CCF has the same rounded charge on 50 ft³ as 3.
    let other = StockMarks::new(balance, &[(ProductClass::Sawlog, 4), quotes[1]], 400).unwrap();
    assert_eq!(other.amounts(), marks.amounts());
    assert_ne!(
        other.value_pair(&a, &b, &terms).unwrap()[0]
            .valuation
            .digest(),
        left.valuation.digest()
    );
    terms.terminal_cents_per_acre[0].1 += 1;
    assert_eq!(marks.value_pair(&a, &b, &terms).unwrap_err().code().0, 218);
}

#[test]
fn closing_stock_needs_valid_quantities_and_one_quote_per_positive_product() {
    let (a, b, _) = pair();
    let mark = |v, prices: &[(ProductClass, u64)], base| {
        StockMarks::new(
            [
                (a.column, ProductVec([v, 0., 0., 0., 0., 0.])),
                (b.column, ProductVec::ZERO),
            ],
            prices,
            base,
        )
    };
    let q = (ProductClass::Sawlog, 1);
    assert!(mark(0., &[], -10).is_ok());
    assert_eq!(mark(1., &[], 0).unwrap_err().code().0, 110);
    assert_eq!(mark(1., &[q, q], 0).unwrap_err().code().0, 110);
    assert_eq!(mark(100., &[q], i64::MAX).unwrap_err().code().0, 242);
    for v in [-1., f64::NAN, f64::INFINITY, f64::MAX] {
        assert!(mark(v, &[q], 0).is_err());
    }
    assert!(StockMarks::new([(a.column, ProductVec::ZERO); 2], &[], 0).is_err());
    // Adjacent binary64 values on opposite sides of an exact half-cent.
    assert_eq!(
        mark(50.0f64.next_down(), &[q], 0).unwrap().amounts()[1].1,
        0
    );
    assert_eq!(mark(50.0f64.next_up(), &[q], 0).unwrap().amounts()[1].1, 1);
}

#[test]
fn cash_reserve_excludes_marks_and_tests_same_day_order_to_one_cent() {
    let (mut a, b, mut p) = pair();
    let run = |a: &StandPath, p: &StandTerms, cents_per_acre| {
        CashReserve { cents_per_acre }
            .value_pair(a, &b, p, None)
            .unwrap()
    };
    let ([left, right], report) = run(&a, &p, 199);
    let plain = value_stand_pair(&a, &b, &p).unwrap();
    for (cash, base) in [left, right].iter().zip(plain.iter()) {
        assert_eq!(cash.valuation.digest(), base.valuation.digest());
        assert_eq!(cash.payments, base.payments);
    }
    let x = report.get("a").unwrap();
    let y = report.get("b").unwrap();
    let cents = |v: &fforest_core::canonical::Value, key: &str| {
        i128::from_value(v.get(key).unwrap()).unwrap()
    };
    assert_eq!(cents(x, "required_cents"), 2000);
    assert_eq!(cents(x, "required_if_netted_cents"), 0);
    assert_eq!(cents(x, "shortfall_cents"), 1801);
    assert_eq!(x.get("first_shortfall_at"), Some(&at(2026).to_value()));
    assert_eq!(cents(x, "ending_cents"), 7999);
    let dates = x.get("settlements").unwrap().as_array().unwrap();
    assert_eq!(dates.len(), 3);
    assert_eq!(cents(&dates[0], "outflow_cents"), 2000);
    assert_eq!(cents(&dates[0], "inflow_cents"), 10000);
    assert_eq!(cents(&dates[0], "before_receipts_cents"), -1801);
    assert_eq!(cents(&dates[0], "closing_cents"), 8199);
    assert_eq!(cents(y, "required_cents"), 200);
    assert_eq!(cents(y, "ending_cents"), -1);
    assert_eq!(y.get("first_shortfall_at"), Some(&at(2028).to_value()));
    let (_, boundary) = run(&a, &p, 200);
    assert_eq!(cents(boundary.get("b").unwrap(), "shortfall_cents"), 0);
    assert_eq!(
        boundary.get("b").unwrap().get("first_shortfall_at"),
        Some(&fforest_core::canonical::Value::Null)
    );
    // Neither discount assumptions, terminal stock nor event order changes liquidity.
    p.rate_bps = 0;
    p.terminal_cents_per_acre[1].1 = 1_000_000;
    a.events.swap(1, 2);
    assert_eq!(report, run(&a, &p, 199).1);
    p.carry = AnnualCarry::Excluded;
    let (_, empty) = run(&a, &p, 0);
    let y = empty.get("b").unwrap();
    assert_eq!(cents(y, "required_cents"), 0);
    assert!(y.get("settlements").unwrap().as_array().unwrap().is_empty());
}

#[test]
fn discount_carry_on_each_anniversary_and_keep_residual_with_its_column() {
    let (a, b, mut p) = pair();
    let [left, right] = value_stand_pair(&a, &b, &p).unwrap();
    // 8000 immediately, then -100/2 and -100/4. Residual 400/4.
    assert_eq!(left.valuation.operating().amount.mantissa, 7925);
    assert_eq!(left.valuation.continuation().amount.mantissa, 100);
    assert_eq!(left.valuation.total().amount.mantissa, 8025);
    assert_eq!(right.valuation.total().amount.mantissa, 75);
    assert_eq!(left.payments.len(), 4);
    assert_eq!(right.payments.len(), 2);
    assert_eq!(right.payments[0].get("at"), Some(&at(2027).to_value()));
    p.terminal_cents_per_acre.reverse();
    let [first, second] = value_stand_pair(&b, &a, &p).unwrap();
    assert_eq!(first.valuation.digest(), right.valuation.digest());
    assert_eq!(second.valuation.digest(), left.valuation.digest());
    p.carry = AnnualCarry::Excluded;
    let [left, right] = value_stand_pair(&a, &b, &p).unwrap();
    assert_eq!(left.valuation.total().amount.mantissa, 8100);
    assert_eq!(right.valuation.total().amount.mantissa, 150);
    assert!(right.payments.is_empty());
}

#[test]
fn exact_removals_require_finite_nonnegative_cubic_feet_per_acre() {
    use fforest_core::money::wide::{WideError, WideFrac, WorkBudget};
    let mut work = WorkBudget::default();
    for v in [-1.0, f64::NAN, f64::NEG_INFINITY, f64::INFINITY] {
        assert_eq!(
            VolumeFt3Ac(v).exact(&mut work),
            Err(WideError::InvalidEncoding)
        );
        assert_eq!(
            RemovalsFt3Ac(v).exact(&mut work),
            Err(WideError::InvalidEncoding)
        );
    }
    assert_eq!(
        RemovalsFt3Ac(-0.0).exact(&mut work).unwrap(),
        WideFrac::integer(0)
    );
    let tenth = RemovalsFt3Ac(0.1).exact(&mut work).unwrap();
    assert_eq!(VolumeFt3Ac(0.1).exact(&mut work).unwrap(), tenth);
    assert_eq!(
        tenth.mul(&WideFrac::integer(1 << 55), &mut work).unwrap(),
        WideFrac::integer(3_602_879_701_896_397)
    );
}

#[test]
fn removal_settlement_preserves_both_sides_of_a_half_cent() {
    let (mut a, b, mut p) = pair();
    p.cents_per_ccf[0].1 = 1;
    for (volume, expected) in [(50_f64.next_down(), 0_i128), (50_f64.next_up(), 1)] {
        *a.events.last_mut().unwrap() = removal(volume);
        a.removals[0].0[0] = volume;
        let [arm, _] = value_stand_pair(&a, &b, &p).unwrap();
        assert_eq!(
            arm.payments[1].get("cents_per_acre"),
            Some(&expected.to_value())
        );
    }
}

#[test]
fn removal_settlement_refuses_an_overflowed_group_even_if_the_witness_matches() {
    let (mut a, b, p) = pair();
    a.events.pop();
    a.events.extend([removal(f64::MAX), removal(f64::MAX)]);
    a.removals[0].0[0] = f64::INFINITY;
    assert_eq!(value_stand_pair(&a, &b, &p).unwrap_err().code().0, 218);
}

#[test]
fn split_stems_settle_together_and_round_ties_once() {
    let (mut a, b, mut p) = pair();
    p.cents_per_ccf[0].1 = 1;
    a.events.pop();
    a.events.extend([removal(50.), removal(50.)]);
    let [arm, _] = value_stand_pair(&a, &b, &p).unwrap();
    assert_eq!(arm.payments.len(), 4);
    assert_eq!(
        arm.payments[1].get("cents_per_acre"),
        Some(&1_i128.to_value())
    );
    a.events.pop();
    a.removals[0].0[0] = 50.;
    for (quote, expected) in [(1, 0_i128), (3, 2), (5, 2), (7, 4)] {
        p.cents_per_ccf[0].1 = quote;
        let [arm, _] = value_stand_pair(&a, &b, &p).unwrap();
        assert_eq!(
            arm.payments[1].get("cents_per_acre"),
            Some(&expected.to_value())
        );
    }
}

#[test]
fn reject_unpaired_paths_missing_prices_and_incomplete_coverage() {
    let (a, b, p) = pair();
    let code = |other: &StandPath, terms: &StandTerms| {
        value_stand_pair(&a, other, terms).unwrap_err().code().0
    };
    assert_eq!(code(&a, &p), 703);
    let mut changed = b.clone();
    changed.belief.cut = EvidenceCutId(Digest32([90; 32]));
    assert_eq!(code(&changed, &p), 703);
    assert_eq!(
        code(
            &StandPath {
                realization: RealizationIdx(2),
                ..b.clone()
            },
            &p
        ),
        703
    );
    assert_eq!(
        code(
            &StandPath {
                terminal_at: at(2029),
                ..b.clone()
            },
            &p
        ),
        703
    );
    let mut terms = p.clone();
    terms.cents_per_ccf.clear();
    assert_eq!(code(&b, &terms), 110);
    terms = p.clone();
    terms.cents_per_ccf.push(p.cents_per_ccf[0]);
    assert_eq!(code(&b, &terms), 110);
    terms = p.clone();
    terms.terminal_cents_per_acre[1] = p.terminal_cents_per_acre[0];
    assert_eq!(code(&b, &terms), 110);
}

#[test]
fn refuse_wrong_units_changed_debits_or_unsupported_costs() {
    let (a, b, p) = pair();
    let refuse = |path: &StandPath| value_stand_pair(path, &b, &p).unwrap_err().code().0;
    let mut changed = a.clone();
    changed.events.last_mut().unwrap().qty.unit = MeasUnit(13);
    assert_eq!(refuse(&changed), 110);
    changed = a.clone();
    changed.events.last_mut().unwrap().at = at(2027);
    assert_eq!(refuse(&changed), 218);
    changed = a.clone();
    changed.events.push(changed.events[0].clone());
    assert_eq!(refuse(&changed), 110);
    changed = a.clone();
    changed.events.remove(0);
    assert_eq!(refuse(&changed), 218);
    changed = a.clone();
    changed.events.push(event(
        CashItem::Treatment(TreatmentKind::Prune),
        UNIT_DIMENSIONLESS,
        1.,
        2027,
    ));
    assert_eq!(refuse(&changed), 110);
    changed = a.clone();
    changed.events[1].at = at(2026).checked_add_days(1).unwrap();
    assert_eq!(refuse(&changed), 218);
}

#[test]
fn price_bands_preserve_repeated_ties_and_hidden_changes() {
    let (mut a, mut b, mut terms) = pair();
    terms.thin_cents_per_acre = 0;
    terms.terminal_cents_per_acre[1].1 = 400;
    a.events.pop();
    a.events.push(removal(20.));
    a.removals[0].0[0] = 20.;
    b.events.push(removal(15.));
    b.removals[0].0[0] = 15.;
    // At 0, 6 and 12 the two values tie. Individual half-even settlements
    // still put A ahead at three other prices. Endpoint interpolation fails.
    let quote = ProductClass::Sawlog;
    let before = terms.declaration();
    let bands = stand_price_bands(&a, &b, &terms, quote, 0, 12).unwrap();
    let swapped = stand_price_bands(&b, &a, &terms, quote, 0, 12).unwrap();
    assert_eq!(terms.declaration(), before);
    let expected = [(0, 2, 0), (3, 3, 1), (4, 7, 0), (8, 9, 1), (10, 12, 0)];
    assert_eq!(bands.len(), expected.len());
    assert_eq!(bands.len(), swapped.len());
    for ((band, reverse), (low, high, delta)) in bands.iter().zip(swapped).zip(expected) {
        assert_eq!(
            (band.first.cents_per_ccf, band.last.cents_per_ccf),
            (low, high)
        );
        for (p, r) in [(band.first, reverse.first), (band.last, reverse.last)] {
            assert_eq!(p.cents_per_ccf, r.cents_per_ccf);
            assert_eq!(p.a_pv_cents_per_acre - p.b_pv_cents_per_acre, delta);
            assert_eq!(p.a_pv_cents_per_acre, r.b_pv_cents_per_acre);
            assert_eq!(p.b_pv_cents_per_acre, r.a_pv_cents_per_acre);
        }
    }
}

#[test]
fn terminal_quote_bands_keep_rounding_ties_and_leave_removal_prices_alone() {
    let (mut a, b, mut terms) = pair();
    a.events.pop();
    a.removals[0] = ProductVec::ZERO;
    terms.rate_bps = 0;
    terms.thin_cents_per_acre = 0;
    let closing = [
        (a.column, ProductVec([20., 0., 0., 0., 0., 0.])),
        (b.column, ProductVec([15., 0., 0., 0., 0., 0.])),
    ];
    let q = ProductClass::Sawlog;
    let marks = StockMarks::new(closing, &[(q, 4500)], 400).unwrap();
    terms.terminal_cents_per_acre = marks.amounts();
    let before = terms.declaration();
    let bands = marks.price_bands(&a, &b, &terms, q, 0, 12).unwrap();
    let swapped = marks.price_bands(&b, &a, &terms, q, 0, 12).unwrap();
    assert_eq!(terms.declaration(), before);
    assert_eq!(bands.len(), 5);
    assert_eq!(bands.len(), swapped.len());
    for ((band, reverse), (lo, hi, delta)) in
        bands
            .iter()
            .zip(swapped)
            .zip([(0, 2, 0), (3, 3, 1), (4, 7, 0), (8, 9, 1), (10, 12, 0)])
    {
        assert_eq!(
            (band.first.cents_per_ccf, band.last.cents_per_ccf),
            (lo, hi)
        );
        assert_eq!(
            band.first.a_pv_cents_per_acre - band.first.b_pv_cents_per_acre,
            delta
        );
        assert_eq!(
            band.last.a_pv_cents_per_acre,
            reverse.last.b_pv_cents_per_acre
        );
    }
    assert_eq!(
        marks.price_bands(&a, &b, &terms, q, 3, 3).unwrap(),
        [bands[1]]
    );
    assert!(
        marks
            .price_bands(&a, &b, &terms, ProductClass::ChipNSaw, 0, 3)
            .is_err()
    );
    assert!(marks.price_bands(&a, &b, &terms, q, 1, 0).is_err());
    terms.terminal_cents_per_acre[0].1 += 1;
    assert_eq!(
        marks
            .price_bands(&a, &b, &terms, q, 1, 2)
            .unwrap_err()
            .code()
            .0,
        218
    );
}

#[test]
fn price_bands_cannot_mask_an_invalid_base_settlement() {
    let (mut a, b, mut terms) = pair();
    // The trial price fits, but the original removal exceeds i128 cents.
    *a.events.last_mut().unwrap() = removal(1e25);
    a.removals[0].0[0] = 1e25;
    terms.cents_per_ccf[0].1 = 1;
    value_stand_pair(&a, &b, &terms).unwrap();
    terms.cents_per_ccf[0].1 = u64::MAX;
    let original = value_stand_pair(&a, &b, &terms).unwrap_err();
    assert_eq!(
        stand_price_bands(&a, &b, &terms, ProductClass::Sawlog, 1, 1)
            .expect_err("trial price concealed invalid base settlement")
            .code(),
        original.code()
    );
}

#[test]
fn shared_prices_keep_the_two_settlements_and_their_dates() {
    let (a, b, mut terms) = pair();
    let q = ProductClass::Sawlog;
    let shared = MappedQuote::Shared(q);
    // A sells 1 CCF now and pays 2 cents. B holds 2 CCF for two
    // years at 100% annual discount. Each has a discounted residual of 10.
    terms.thin_cents_per_acre = 2;
    terms.carry = AnnualCarry::Excluded;
    terms.cents_per_ccf = vec![(q, 7), (ProductClass::Pulpwood, 100)];
    let stock = StockMarks::new(
        [(a.column, opening(0.)), (b.column, opening(200.))],
        &[(ProductClass::ChipNSaw, 3), (q, 13)],
        40,
    )
    .unwrap();
    terms.terminal_cents_per_acre = stock.amounts();
    let row = MappedPair {
        area: ExactQty::new(80_937_128, 4, fforest_landbase::UNIT_SQUARE_METRE),
        a: &a,
        b: &b,
        terms: &terms,
        stock: &stock,
    };
    let (base, property) = mapped_price_bands(&[row], shared, 0, 12).unwrap();
    assert_eq!(base.totals_cents, [30, 33]);
    let bands = stock.quote_bands(&a, &b, &terms, shared, 0, 12).unwrap();
    let reversed = stock.quote_bands(&b, &a, &terms, shared, 0, 12).unwrap();
    let expected = [(0, 3), (4, 4), (5, 12)];
    assert_eq!(bands.len(), expected.len());
    assert_eq!(reversed.len(), expected.len());
    assert_eq!(property.len(), expected.len());
    for (i, (lo, hi)) in expected.into_iter().enumerate() {
        for (p, stand, swap, whole) in [
            (lo, bands[i].first, reversed[i].first, property[i].first),
            (hi, bands[i].last, reversed[i].last, property[i].last),
        ] {
            assert_eq!(stand.cents_per_ccf, p);
            assert_eq!(swap.cents_per_ccf, p);
            assert_eq!(whole.cents_per_ccf, p);
            let n = i128::from(p);
            let left = n + 8;
            let right = 10 + n / 2 + i128::from(n % 4 == 3);
            assert_eq!(
                [stand.a_pv_cents_per_acre, stand.b_pv_cents_per_acre],
                [left, right]
            );
            assert_eq!(
                [swap.a_pv_cents_per_acre, swap.b_pv_cents_per_acre],
                [right, left]
            );
            // Just under two acres. Multiply the unrounded value of B.
            assert_eq!(whole.pv_cents, [2 * left, 20 + n]);
        }
    }
    for product in [ProductClass::Pulpwood, ProductClass::ChipNSaw] {
        let missing = MappedQuote::Shared(product);
        assert!(stock.quote_bands(&a, &b, &terms, missing, 0, 1).is_err());
    }
    terms.terminal_cents_per_acre[0].1 += 1;
    assert!(stock.quote_bands(&a, &b, &terms, shared, 0, 1).is_err());
}

#[test]
fn price_bands_refuse_incomplete_coverage_and_support_singletons() {
    let (a, mut b, mut terms) = pair();
    let quote = ProductClass::Sawlog;
    let bands = stand_price_bands(&a, &b, &terms, quote, 2050, 2050).unwrap();
    assert_eq!(bands.len(), 1);
    assert_eq!(bands[0].first, bands[0].last);
    assert!(bands[0].first.ordering().is_eq());
    assert_eq!(
        stand_price_bands(&a, &b, &terms, quote, 10, 9)
            .unwrap_err()
            .code()
            .0,
        110
    );
    assert_eq!(
        stand_price_bands(&a, &b, &terms, ProductClass::ChipNSaw, 1, 2)
            .unwrap_err()
            .code()
            .0,
        110
    );
    b.events.push(removal(100.));
    b.removals[0].0[0] = 100.;
    terms.thin_cents_per_acre = 0;
    terms.terminal_cents_per_acre[1].1 = 400;
    // Both arms rise together. The bounds alone cannot exclude a reversal.
    assert_eq!(
        stand_price_bands(&a, &b, &terms, quote, 0, 256)
            .unwrap_err()
            .code()
            .0,
        242
    );
}

#[test]
fn feedback_revalues_the_prior_selection_and_checks_its_identity_and_limits() {
    use fforest_landbase::UNIT_SQUARE_METRE;
    let (a, b, mut terms) = pair();
    let stock = StockMarks::new(
        [(a.column, ProductVec::ZERO), (b.column, ProductVec::ZERO)],
        &[],
        0,
    )
    .unwrap();
    terms.terminal_cents_per_acre = stock.amounts();
    let mut revised = terms.clone();
    revised.thin_cents_per_acre = 12_000;
    let offers = |prices| {
        [MappedPair {
            area: ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE),
            a: &a,
            b: &b,
            terms: prices,
            stock: &stock,
        }]
    };
    let limits = HarvestLimits {
        separation: vec![],
        required_regimes: vec![],
        annual_capacity_ft3: 23,
        products: vec![],
    };
    let mut prior = plan_mapped(&offers(&terms), &limits, 100).unwrap();
    let reprice = |prior: &HarvestPlan, limits: &HarvestLimits| {
        replan_mapped(&offers(&revised), limits, prior, 100)
    };
    let (plan, held) = reprice(&prior, &limits).unwrap();
    let [thin, hold] = plan.comparison.totals_cents;
    assert_eq!(held, Some(thin));
    assert!(thin < hold);
    assert_eq!(plan.selected.unwrap().allocation.pv_cents, hold);
    let changed = HarvestLimits {
        separation: vec![],
        required_regimes: vec![],
        annual_capacity_ft3: 24,
        products: vec![],
    };
    assert!(reprice(&prior, &changed).is_err());
    let old = prior.selected.as_mut().unwrap();
    old.allocation.pv_cents = i128::MAX;
    assert_eq!(reprice(&prior, &limits).unwrap().1, held);
    prior.selected.as_mut().unwrap().assignments[0].1 = b.regime;
    assert!(reprice(&prior, &limits).is_err());
    prior.selected.as_mut().unwrap().assignments[0].2 = Digest32([88; 32]);
    assert!(reprice(&prior, &limits).is_err());
    prior.selected = None;
    assert!(reprice(&prior, &limits).is_err());
}

#[test]
fn mapped_schedule_respects_exact_areas_timing_and_product_floors() {
    use fforest_landbase::UNIT_SQUARE_METRE;
    use fforest_market::regime::rows::Method;
    let (a, b, mut terms) = pair();
    let mut c = a.clone();
    let mut d = b.clone();
    c.belief.stand = StandId::new("S2").unwrap();
    d.belief = c.belief.clone();
    c.column = Digest32([21; 32]);
    d.column = Digest32([22; 32]);
    let marks = |first, second| {
        StockMarks::new(
            [(first, ProductVec::ZERO), (second, ProductVec::ZERO)],
            &[],
            0,
        )
        .unwrap()
    };
    let ab = marks(a.column, b.column);
    let cd = marks(c.column, d.column);
    terms.terminal_cents_per_acre = ab.amounts();
    let second = StandTerms {
        terminal_cents_per_acre: cd.amounts(),
        ..terms.clone()
    };
    let run = |c: &StandPath, cap, products: Vec<ProductFlow>, nodes| {
        let pairs = [
            MappedPair {
                area: ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE),
                a: &a,
                b: &b,
                terms: &terms,
                stock: &ab,
            },
            MappedPair {
                area: ExactQty::new(14_000_000, 4, UNIT_SQUARE_METRE),
                a: c,
                b: &d,
                terms: &second,
                stock: &cd,
            },
        ];
        plan_mapped(
            &pairs,
            &HarvestLimits {
                separation: vec![],
                required_regimes: vec![],
                annual_capacity_ft3: cap,
                products,
            },
            nodes,
        )
    };
    // 22.239... and 34.595... ft³ of sawlogs. A limit of 22 excludes even
    // the smaller thinning, regardless of whole-cubic-foot display rounding.
    let tight = run(&c, 22, vec![], 100).unwrap();
    assert!(!tight.all_a_feasible && tight.all_b_feasible);
    let plan = tight.selected.unwrap();
    assert_eq!(plan.allocation.pv_cents, tight.comparison.totals_cents[1]);
    assert_eq!(plan.assignments[0].2, b.column);
    assert_eq!(plan.assignments[1].2, d.column);
    let one = run(&c, 35, vec![], 100).unwrap();
    let plan = one.selected.unwrap();
    assert_eq!(plan.method, Method::ExactSearch);
    assert_eq!(plan.assignments[0].2, b.column);
    assert_eq!(plan.assignments[1].2, c.column);
    assert!(plan.allocation.pv_cents > one.comparison.totals_cents[1]);
    assert!(plan.allocation.pv_cents < one.comparison.totals_cents[0]);
    assert_eq!(plan.allocation.flows.len(), 3);
    assert_eq!(plan.allocation.flows[0].at, at(2026));
    assert!(!one.independent.flows[0].within_limits);
    assert_eq!(one.independent.pv_cents, one.comparison.totals_cents[0]);
    assert!(run(&c, 35, vec![], 1).is_err());
    let band = ProductFlow {
        year: 0,
        product: ProductClass::Sawlog,
        minimum_ft3: 20,
        maximum_ft3: 23,
    };
    let forced = run(&c, 100, vec![band], 100).unwrap();
    assert!(!forced.all_a_feasible && !forced.all_b_feasible);
    let plan = forced.selected.unwrap();
    assert_eq!(plan.assignments[0].2, a.column);
    assert_eq!(plan.assignments[1].2, d.column);
    assert!(plan.allocation.flows.iter().all(|r| r.within_limits));
    assert!(
        run(
            &c,
            100,
            vec![ProductFlow {
                product: ProductClass::ChipNSaw,
                ..band
            }],
            100
        )
        .unwrap()
        .selected
        .is_none()
    );
    assert!(
        run(&c, 100, vec![ProductFlow { year: 2, ..band }], 100)
            .unwrap()
            .selected
            .is_none()
    );
    assert!(run(&c, 100, vec![ProductFlow { year: 3, ..band }], 100).is_err());
    assert!(run(&c, 100, vec![band, band], 100).is_err());
    assert!(
        run(
            &c,
            100,
            vec![ProductFlow {
                minimum_ft3: 24,
                ..band
            }],
            100
        )
        .is_err()
    );

    let frontier = |cap, low, products, nodes| {
        let pairs = [
            MappedPair {
                area: ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE),
                a: &a,
                b: &b,
                terms: &terms,
                stock: &ab,
            },
            MappedPair {
                area: ExactQty::new(14_000_000, 4, UNIT_SQUARE_METRE),
                a: &c,
                b: &d,
                terms: &second,
                stock: &cd,
            },
        ];
        capacity_bands(
            &pairs,
            &HarvestLimits {
                separation: vec![],
                required_regimes: vec![],
                annual_capacity_ft3: cap,
                products,
            },
            low,
            nodes,
        )
    };
    let (high, bands) = frontier(u64::MAX, 0, vec![], 200).unwrap();
    assert_eq!(
        bands
            .iter()
            .map(|v| (v.first_ft3, v.last_ft3))
            .collect::<Vec<_>>(),
        [(0, 22), (23, 34), (35, 56), (57, u64::MAX)]
    );
    assert_eq!(high.selected.unwrap().assignments, bands[3].assignments);
    for interval in &bands {
        for cap in [interval.first_ft3, interval.last_ft3] {
            let exact = run(&c, cap, vec![], 100).unwrap().selected.unwrap();
            assert_eq!(interval.pv_cents, Some(exact.allocation.pv_cents));
            assert_eq!(interval.assignments, exact.assignments);
        }
    }
    let (_, restricted) = frontier(90, 10, vec![band], 100).unwrap();
    assert_eq!(restricted.len(), 2);
    assert_eq!((restricted[0].first_ft3, restricted[0].last_ft3), (10, 22));
    assert!(restricted[0].pv_cents.is_none());
    assert_eq!((restricted[1].first_ft3, restricted[1].last_ft3), (23, 90));
    assert_eq!(restricted[1].assignments, bands[1].assignments);
    assert!(frontier(50, 51, vec![], 100).is_err());
    // The upper endpoint needs no branching, but a tighter cap does.
    assert!(frontier(57, 0, vec![], 0).is_err());
    let (_, point) = frontier(57, 57, vec![], 0).unwrap();
    assert_eq!(point.len(), 1);
    assert_eq!((point[0].first_ft3, point[0].last_ft3), (57, 57));
    // Moving the second removal one year later permits both treatments
    // under the same annual limit and must move the actual payment too.
    c.events.last_mut().unwrap().at = at(2027);
    c.removals.swap(0, 1);
    let later = run(&c, 35, vec![], 0).unwrap();
    assert!(later.all_a_feasible);
    let plan = later.selected.unwrap();
    assert_eq!(plan.method, Method::Independent);
    assert_eq!(plan.allocation.pv_cents, later.comparison.totals_cents[0]);
    assert!(later.comparison.totals_cents[0] < one.comparison.totals_cents[0]);
    assert!(!plan.allocation.flows[1].total_ft3.is_zero());
    c.removals.swap(0, 1);
    assert!(run(&c, 35, vec![], 0).is_err());
}
