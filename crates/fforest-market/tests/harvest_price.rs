#[path = "support/property.rs"]
mod property;
use fforest_core::units::ProductClass;
use fforest_market::value::stand_cash::*;
use property::*;

fn limits(cap: u64) -> HarvestLimits {
    HarvestLimits {
        annual_capacity_ft3: cap,
        products: vec![],
        separation: vec![],
        required_regimes: vec![],
    }
}

fn target(cents: i128, ceiling: u64) -> HarvestPriceTarget {
    HarvestPriceTarget {
        product: ProductClass::Sawlog,
        goal: HarvestPriceGoal::AtLeastCents(cents),
        max_cents_per_ccf: ceiling,
    }
}

fn offer(cap: u64, fee: u64) -> CapacityOffer {
    CapacityOffer {
        annual_capacity_ft3: cap,
        upfront_cents: fee,
    }
}

fn beat(ceiling: u64) -> HarvestPriceTarget {
    HarvestPriceTarget {
        goal: HarvestPriceGoal::BeatRetention,
        ..target(0, ceiling)
    }
}

#[test]
fn only_a_strict_gain_can_displace_retention_even_when_both_round_to_zero() {
    let mut x = Parcel::new(1, 2026, 2027, 100);
    x.area = fforest_core::units::ExactQty::new(1, 4, fforest_landbase::UNIT_SQUARE_METRE);
    let run =
        |max| price_for_pv(&[x.offer()], &limits(1), None, &[], beat(max), None, 100).unwrap();
    let result = run(10);
    assert_eq!(result.retention.unwrap().assignments, [x.choose(false)]);
    let tie = result.last_miss.unwrap();
    assert_eq!(tie.cents_per_ccf, 4);
    assert!(!tie.meets_goal);
    // The exact tie favors the first offered (active) prescription.
    assert!(tie.selected.unwrap().removes_product);
    let hit = result.minimum.unwrap();
    assert_eq!(hit.cents_per_ccf, 5);
    assert!(hit.meets_goal);
    assert_eq!(hit.gain_vs_retention_cents, Some(0));
    assert_eq!(hit.selected.unwrap().net_pv_cents, 0);
    assert_eq!(run(4).minimum, None);
}

#[test]
fn retention_reoptimizes_other_products_and_detects_forced_sales() {
    use fforest_market::regime::CashItem;
    let mut x = Parcel::new(1, 2026, 2026, 10);
    let mut y = Parcel::new(2, 2026, 2029, 12);
    // S2 removes only chips. S1 also earns enough on chips to cut at a
    // zero sawlog quote. Only S2 can be cut when retaining all sawlogs.
    for p in [&mut x, &mut y] {
        p.terms.cents_per_ccf.push((ProductClass::ChipNSaw, 100));
    }
    let chip = CashItem::Removal {
        product: ProductClass::ChipNSaw,
    };
    y.a.events[2].item = chip.clone();
    y.a.removals[3].0[0] = 0.;
    y.a.removals[3].0[1] = 12.;
    let mut extra = x.a.events[2].clone();
    extra.item = chip;
    extra.qty.v = 8.;
    x.a.events.push(extra);
    x.a.removals[0].0[1] = 8.;
    let pairs = [x.offer(), y.offer()];
    let mut rules = limits(20);
    rules.products.push(ProductFlow {
        year: 3,
        product: ProductClass::ChipNSaw,
        minimum_ft3: 11,
        maximum_ft3: 20,
    });
    let run = |limits: &HarvestLimits, nodes| {
        price_for_pv(
            &pairs,
            limits,
            Some(funds(10, 1)),
            &[],
            beat(50),
            None,
            nodes,
        )
    };
    let out = run(&rules, 100).unwrap();
    assert_eq!(
        out.retention.unwrap().assignments,
        [x.choose(false), y.choose(true)]
    );
    assert_eq!(out.minimum.unwrap().cents_per_ccf, 0);
    assert_eq!(out.last_miss, None);
    assert_eq!(out.evaluations, 2);
    assert!(out.search_nodes > 0);
    assert_eq!(run(&rules, out.search_nodes - 1).unwrap_err().code().0, 242);
    rules
        .required_regimes
        .push((x.a.belief.stand.clone(), x.a.regime));
    let forced = run(&rules, 100).unwrap();
    assert_eq!(forced.retention, None);
    assert_eq!(forced.minimum, None);
    assert_eq!(forced.last_miss, None);
    rules.required_regimes.clear();
    rules.products.push(ProductFlow {
        year: 0,
        product: ProductClass::Sawlog,
        minimum_ft3: 1,
        maximum_ft3: 20,
    });
    assert_eq!(run(&rules, 100).unwrap().retention, None);
}

#[test]
fn displayed_value_can_meet_the_target_one_cent_before_the_exact_value() {
    let x = Parcel::new(1, 2026, 2027, 100);
    let run = |value, max| {
        price_for_pv(
            &[x.offer()],
            &limits(100),
            None,
            &[],
            target(value, max),
            None,
            100,
        )
        .unwrap()
    };
    // The parcel is just below an acre. At 11 cents per CCF, 7 cents
    // per acre rounds to 7 on the property but still falls short.
    let quote = run(7, 100);
    let miss = quote.last_miss.unwrap();
    assert_eq!(miss.cents_per_ccf, 11);
    let plan = miss.selected.unwrap();
    assert_eq!((plan.net_pv_cents, plan.net_pv_floor_cents), (7, 6));
    let hit = quote.minimum.unwrap();
    assert_eq!(hit.cents_per_ccf, 12);
    let plan = hit.selected.unwrap();
    assert_eq!(plan.assignments, [x.choose(true)]);
    assert!(plan.removes_product);
    assert_eq!(plan.required_opening_cents, None);
    assert_eq!(run(7, 11).minimum, None);
    let zero = run(0, 100);
    assert_eq!(zero.evaluations, 1);
    assert_eq!(zero.last_miss, None);
    let hold = zero.minimum.unwrap();
    assert_eq!(hold.cents_per_ccf, 0);
    assert!(!hold.selected.unwrap().removes_product);
    let impossible = run(1, 0);
    assert_eq!(impossible.evaluations, 1);
    assert_eq!(impossible.last_miss.unwrap().cents_per_ccf, 0);
    assert_eq!(impossible.minimum, None);
    assert_eq!(x.terms.cents_per_ccf[0].1, 100);
}

#[test]
fn round_product_settlements_before_comparing_exact_property_value() {
    let x = Parcel::new(1, 2026, 2027, 25);
    // At 22 cents, 5.5 cents of proceeds settles to 6, leaving 2
    // cents per acre, enough for a one-cent whole property target.
    let quote = price_for_pv(
        &[x.offer()],
        &limits(25),
        None,
        &[],
        target(1, u64::MAX),
        None,
        1000,
    )
    .unwrap();
    assert_eq!(quote.minimum.unwrap().cents_per_ccf, 22);
    assert_eq!(quote.last_miss.unwrap().cents_per_ccf, 21);
    assert!(quote.evaluations <= 66);
}

#[test]
fn the_price_can_fund_a_later_cut_but_never_a_same_day_cost() {
    let x = Parcel::new(1, 2026, 2027, 100);
    let mut y = Parcel::new(2, 2028, 2029, 100);
    let mut fixed = limits(0);
    fixed.required_regimes = vec![
        (x.a.belief.stand.clone(), x.a.regime),
        (y.a.belief.stand.clone(), y.a.regime),
    ];
    let bid = offer(100, 1);
    let run = |y: &Parcel, budget, rates: Option<&StockTerms>| {
        price_for_pv(
            &[x.offer(), y.offer()],
            &fixed,
            Some(funds(budget, 1)),
            &[bid],
            target(-1, 200),
            rates,
            300,
        )
        .unwrap()
    };
    let quote = run(&y, 6, None);
    let miss = quote.last_miss.unwrap();
    assert_eq!(miss.cents_per_ccf, 3);
    assert!(miss.selected.is_none());
    let hit = quote.minimum.unwrap();
    assert_eq!(hit.cents_per_ccf, 4);
    let plan = hit.selected.unwrap();
    assert_eq!(plan.offer, bid);
    assert_eq!(plan.required_opening_cents, Some(6));
    assert_eq!(plan.net_pv_cents, -1);
    assert_eq!(plan.assignments, [x.choose(true), y.choose(true)]);
    let rates = StockTerms {
        cents_per_ccf: x.terms.cents_per_ccf.clone(),
        thin_cents_per_acre: 5,
        plant_cents_per_tree: 0,
        obligation_cents_per_acre: 0,
        carry: AnnualCarry::Excluded,
        rate_bps: 0,
        closing_cents_per_ccf: vec![],
        non_timber_cents_per_acre: 0,
    };
    assert!(run(&y, 6, Some(&rates)).minimum.is_none());
    assert_eq!(run(&y, 7, Some(&rates)).minimum.unwrap().cents_per_ccf, 5);
    y.a.events[1].at = at(2027);
    let blocked = run(&y, 6, None);
    assert!(blocked.minimum.is_none());
    let miss = blocked.last_miss.unwrap();
    assert_eq!(miss.cents_per_ccf, 200);
    assert!(miss.selected.is_none());
}

#[test]
fn invalid_original_terms_and_exhausted_search_never_produce_a_price() {
    let x = Parcel::new(1, 2026, 2027, 10);
    let mut y = Parcel::new(2, 2026, 2027, 18);
    let request = target(10, 200);
    let run = |y: &Parcel, nodes| {
        price_for_pv(
            &[x.offer(), y.offer()],
            &limits(0),
            Some(funds(20, 1)),
            &[offer(12, 1), offer(20, 2)],
            request,
            None,
            nodes,
        )
    };
    let full = run(&y, 1000).unwrap();
    assert!(full.minimum.is_some() && full.search_nodes > 0);
    assert_eq!(run(&y, full.search_nodes).unwrap(), full);
    assert_eq!(run(&y, full.search_nodes - 1).unwrap_err().code().0, 242);
    y.terms.cents_per_ccf[0].1 += 1;
    assert_eq!(run(&y, 1000).unwrap_err().code().0, 110);
    y.terms.cents_per_ccf.clear();
    assert!(run(&y, 1000).is_err());
    let missing = HarvestPriceTarget {
        product: ProductClass::Pulpwood,
        ..request
    };
    assert!(price_for_pv(&[x.offer()], &limits(10), None, &[], missing, None, 100).is_err());
    assert!(
        price_for_pv(
            &[x.offer()],
            &limits(0),
            None,
            &[offer(10, 1)],
            request,
            None,
            100
        )
        .is_err()
    );
    assert!(price_for_pv(&[], &limits(10), None, &[], request, None, 100).is_err());
}

#[test]
fn every_price_offer_and_assignment_against_direct_integer_cash_and_value() {
    // Zero interest, one date per parcel. Use the registry's acre and
    // hand-settle each line in cents, independent of WideFrac and DCF.
    const ACRE: i128 = 316_160_658 * 10_000;
    const AREA: i128 = 40_468_564 * 78_125;
    let volumes = [10_i128, 18, 15];
    let parcels = [
        Parcel::new(1, 2026, 2026, 10),
        Parcel::new(2, 2027, 2027, 18),
        Parcel::new(3, 2028, 2028, 15),
    ];
    let pairs = parcels.each_ref().map(Parcel::offer);
    let bids = [offer(10, 0), offer(15, 1), offer(18, 2)];
    let mut checked = 0;
    let mut winners = std::collections::BTreeSet::new();
    for mode in 0..4 {
        let mut request = limits(10);
        if mode >= 1 {
            request.separation.push(HarvestSeparation {
                first: parcels[0].a.belief.stand.clone(),
                second: parcels[1].a.belief.stand.clone(),
                minimum_years: 2,
            });
        }
        if mode >= 2 {
            request
                .required_regimes
                .push((parcels[2].a.belief.stand.clone(), parcels[2].a.regime));
        }
        if mode == 3 {
            request.products.push(ProductFlow {
                year: 1,
                product: ProductClass::Sawlog,
                minimum_ft3: 1,
                maximum_ft3: 18,
            });
        }
        for opening in [5, 6, 7, 10] {
            let mut best = Vec::new();
            for price in 0..=100_i128 {
                let mut winner = None;
                for bid in bids {
                    for mask in 0..8 {
                        checked += 1;
                        if (mode >= 1 && mask & 3 == 3)
                            || (mode >= 2 && mask & 4 == 0)
                            || (mode == 3 && mask & 2 == 0)
                        {
                            continue;
                        }
                        let mut cash = i128::from(opening - bid.upfront_cents) * ACRE;
                        let mut valid = true;
                        for (i, volume) in volumes.iter().enumerate() {
                            if mask & (1 << i) == 0 {
                                continue;
                            }
                            cash -= 4 * AREA;
                            valid &= cash >= ACRE && *volume <= i128::from(bid.annual_capacity_ft3);
                            let gross = volume * price;
                            let whole = gross / 100;
                            let cents = whole
                                + i128::from(
                                    gross % 100 > 50 || (gross % 100 == 50 && whole % 2 == 1),
                                );
                            cash += cents * AREA;
                        }
                        let net = cash - i128::from(opening) * ACRE;
                        if valid && winner.is_none_or(|(v, _)| net > v) {
                            winner = Some((net, bid));
                        }
                    }
                }
                best.push(winner);
            }
            let cut = price_for_pv(
                &pairs,
                &request,
                Some(funds(opening, 1)),
                &bids[1..],
                beat(100),
                None,
                1000,
            )
            .unwrap();
            // Every active column removes sawlogs. In the first two modes,
            // retaining all of them leaves exactly the zero-value free base.
            assert_eq!(cut.retention.is_some(), mode < 2);
            let first_cut = if mode < 2 {
                best.iter().position(|v| v.is_some_and(|(net, _)| net > 0))
            } else {
                None
            };
            assert_eq!(
                cut.minimum.map(|t| t.cents_per_ccf),
                first_cut.map(|i| i as u64)
            );
            for goal in [-3, 0, 2, 7, 15, 30] {
                let quote = price_for_pv(
                    &pairs,
                    &request,
                    Some(funds(opening, 1)),
                    &bids[1..],
                    target(goal, 100),
                    None,
                    1000,
                )
                .unwrap();
                let first = best
                    .iter()
                    .position(|v| v.is_some_and(|(net, _)| net >= goal * ACRE));
                let miss = first.unwrap_or(101).checked_sub(1);
                for (actual, expected) in [(quote.minimum, first), (quote.last_miss, miss)] {
                    assert_eq!(
                        actual.as_ref().map(|t| t.cents_per_ccf),
                        expected.map(|i| i as u64)
                    );
                    if let (Some(t), Some(i)) = (actual, expected) {
                        let got = t.selected.map(|s| (s.net_pv_floor_cents, s.offer));
                        assert_eq!(
                            got,
                            best[i].map(|(net, offer)| (net.div_euclid(ACRE), offer))
                        );
                        if let Some((_, offer)) = got {
                            winners.insert(offer.annual_capacity_ft3);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 38_784);
    assert_eq!(winners.into_iter().collect::<Vec<_>>(), [10, 15, 18]);
}
