#[path = "support/property.rs"]
mod property;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    units::{ExactQty, ProductClass},
};
use fforest_landbase::UNIT_SQUARE_METRE;
use fforest_market::value::stand_cash::*;
use property::*;

fn limits(cap: u64, minimum: u64) -> HarvestLimits {
    HarvestLimits {
        separation: vec![],
        required_regimes: vec![],
        annual_capacity_ft3: cap,
        products: vec![ProductFlow {
            year: 1,
            product: ProductClass::Sawlog,
            minimum_ft3: minimum,
            maximum_ft3: cap,
        }],
    }
}

fn emit(step: &str, search: FundedHarvest, expected: Option<i128>) {
    let selected = search.plan.selected.as_ref();
    let pv = selected.map(|r| r.allocation.pv_cents);
    assert_eq!(pv, expected, "{step}");
    let assignment = selected.map_or(Value::Null, |r| {
        Value::Array(
            r.assignments
                .iter()
                .map(|(s, regime, column)| {
                    obj([
                        ("stand", s.to_value()),
                        ("regime", regime.to_value()),
                        ("column", column.to_value()),
                    ])
                })
                .collect(),
        )
    });
    let report = obj([
        ("pv", pv.to_value()),
        ("assignment", assignment),
        ("nodes", search.plan.search_nodes.to_value()),
        ("cash", search.cash.map_or(Value::Null, |c| c.report)),
        ("impossible_at", search.impossible_at.to_value()),
    ]);
    println!(
        "PROPERTY {step} {}",
        String::from_utf8(canonical::encode(&report).unwrap()).unwrap()
    );
}

#[test]
fn capacity_winner_affordable_alternative_idle_and_binding_minimum() {
    let mut x = Parcel::new(1, 2026, 2027, 18);
    x.a.events.push(x.a.events[1].clone());
    let y = Parcel::new(2, 2026, 2027, 11);
    let pairs = [x.offer(), y.offer()];
    let physical = plan_mapped(&pairs, &limits(18, 0), 30).unwrap();
    assert_eq!(physical.selected.as_ref().unwrap().allocation.pv_cents, 10);
    let solve = |opening, minimum| {
        plan_funded_mapped(&pairs, &limits(18, minimum), funds(opening, 0), 30).unwrap()
    };
    for (name, opening, want) in [("four", 4, 7), ("three", 3, 0), ("eight", 8, 10)] {
        let got = solve(opening, 0);
        let winner = got.plan.selected.as_ref().unwrap();
        assert_eq!(
            winner.assignments,
            [x.choose(want == 10), y.choose(want == 7)]
        );
        assert_eq!(
            got.cash.as_ref().unwrap().required_cents,
            if want == 0 { 0 } else { opening.into() }
        );
        emit(name, got, Some(want));
    }
    let blocked = solve(4, 11); // Even 11 ft³/ac on the smaller-than-acre parcel falls short.
    assert_eq!(blocked.impossible_at, None);
    emit("minimum", blocked, None);
    assert_eq!(solve(u64::MAX, 0).plan.selected, physical.selected);
    assert_eq!(
        plan_funded_mapped(&pairs, &limits(18, 0), funds(4, 0), 0)
            .err()
            .unwrap()
            .code()
            .0,
        242
    );
    assert!(plan_funded_mapped(&[], &limits(18, 0), funds(4, 0), 100).is_err());
}

#[test]
fn opening_cash_sweep_skips_whole_intervals_and_shares_the_node_limit() {
    let mut x = Parcel::new(1, 2026, 2027, 18);
    x.a.events.push(x.a.events[1].clone());
    let y = Parcel::new(2, 2026, 2027, 11);
    let pairs = [x.offer(), y.offer()];
    let sweep =
        |lo, hi, nodes| opening_bands(&pairs, &limits(18, 0), funds(hi, 1), lo, None, nodes);
    let bands = sweep(0, u64::MAX, 100).unwrap();
    assert_eq!(
        bands
            .iter()
            .map(|b| (b.first_cents, b.last_cents, b.pv_cents))
            .collect::<Vec<_>>(),
        [
            (0, 0, None),
            (1, 4, Some(0)),
            (5, 8, Some(7)),
            (9, u64::MAX, Some(10))
        ]
    );
    assert!(bands[0].assignments.is_empty());
    assert_eq!(bands[1].assignments, [x.choose(false), y.choose(false)]);
    let clipped = sweep(6, 7, 100).unwrap();
    assert_eq!(
        clipped,
        [OpeningBand {
            first_cents: 6,
            last_cents: 7,
            ..bands[2].clone()
        }]
    );
    assert_eq!(sweep(1, 0, 100).unwrap_err().code().0, 110);
    let one = plan_funded_mapped(&pairs, &limits(18, 0), funds(9, 1), 100)
        .unwrap()
        .plan
        .search_nodes;
    assert!(one > 0);
    assert_eq!(sweep(0, 9, one).unwrap_err().code().0, 242);
    assert_eq!(
        sweep(9, 9, one).unwrap()[0].assignments,
        bands[3].assignments
    );
}

#[test]
fn rounded_pv_tie_still_changes_the_opening_assignment() {
    let mut x = Parcel::new(1, 2026, 2027, 4);
    x.area = ExactQty::new(1, 4, UNIT_SQUARE_METRE);
    let bands = opening_bands(&[x.offer()], &limits(18, 0), funds(3, 0), 0, None, 100).unwrap();
    assert_eq!(bands.len(), 2);
    assert_eq!((bands[0].pv_cents, bands[1].pv_cents), (Some(0), Some(0)));
    assert_eq!(bands[0].assignments, [x.choose(false)]);
    assert_eq!(bands[1].first_cents, 1);
    assert_eq!(bands[1].assignments, [x.choose(true)]);
}

#[test]
fn moving_a_receipt_removes_funding_but_keeps_total_value() {
    for (step, year, value) in [("prior", 2027, 11), ("together", 2028, 7)] {
        let x = Parcel::new(1, 2026, year, 8);
        let y = Parcel::new(2, 2028, 2029, 11);
        let pairs = [x.offer(), y.offer()];
        let physical = plan_mapped(&pairs, &limits(20, 0), 30)
            .unwrap()
            .selected
            .unwrap();
        assert_eq!(physical.allocation.pv_cents, 11);
        let got = plan_funded_mapped(&pairs, &limits(20, 0), funds(4, 0), 30).unwrap();
        emit(step, got, Some(value));
    }
}

#[test]
fn unavoidable_costs_early_surpluses_and_checked_limits() {
    let mut x = Parcel::new(1, 2026, 2027, 11);
    x.b.events.push(x.a.events[1].clone());
    let solve = |x: &Parcel, n, f| plan_funded_mapped(&[x.offer()], &limits(20, 0), funds(n, f), 0);
    for (opening, floor) in [(3, 0), (0, 1)] {
        let blocked = solve(&x, opening, floor).unwrap();
        assert_eq!(blocked.impossible_at, Some(at(2026)));
        assert!(!blocked.plan.all_a_feasible && !blocked.plan.all_b_feasible);
        assert_eq!(blocked.plan.search_nodes, 0);
        assert!(blocked.plan.selected.is_none() && blocked.cash.is_none());
    }
    // Both arms produce a surplus before the final two dates. Keep both
    // physical flows, with a true tie ordered by the first offered column.
    x.b.events = x.a.events.clone();
    x.b.removals = x.a.removals.clone();
    let plan = solve(&x, 4, 0).unwrap();
    assert!(plan.plan.all_a_feasible && plan.plan.all_b_feasible);
    assert_eq!(plan.plan.selected.unwrap().assignments, [x.choose(true)]);
    x.area = ExactQty::new(i128::MAX, 4, UNIT_SQUARE_METRE);
    assert!(solve(&x, u64::MAX, 0).is_err());
}

#[test]
fn funded_capacity_sweep_preserves_floor_and_product_rows() {
    let mut x = Parcel::new(1, 2026, 2027, 18);
    x.a.events.push(x.a.events[1].clone());
    let y = Parcel::new(2, 2026, 2027, 11);
    let pairs = [x.offer(), y.offer()];
    let sweep = |lo, hi, opening, nodes| {
        plan_funded_range(&pairs, &limits(hi, 1), funds(opening, 1), Some(lo), nodes)
    };
    let rows = |plan: FundedHarvest| {
        plan.capacity_range
            .unwrap()
            .into_iter()
            .map(|b| (b.first_ft3, b.last_ft3, b.pv_cents, b.required_cents))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        rows(sweep(0, u64::MAX, 9, 100).unwrap()),
        [
            (0, 10, None, None),
            (11, 17, Some(7), Some(5)),
            (18, u64::MAX, Some(10), Some(9))
        ]
    );
    assert_eq!(
        rows(sweep(12, 50, 8, 100).unwrap()),
        [(12, 50, Some(7), Some(5))]
    );
    assert_eq!(rows(sweep(0, 50, 0, 100).unwrap()), [(0, 50, None, None)]);
    assert_eq!(sweep(16, 15, 9, 100).err().unwrap().code().0, 110);
    let point = sweep(18, 18, 9, 100).unwrap();
    let nodes = point.plan.search_nodes;
    assert!(nodes > 0);
    assert!(sweep(18, 18, 9, nodes).is_ok());
    assert_eq!(sweep(0, 18, 9, nodes).err().unwrap().code().0, 242);
}

#[test]
fn upfront_fee_can_select_a_schedule_absent_from_the_capacity_sweep() {
    // X pays 8 now to sell 10 twice. Y pays 4 now to sell 11 once.
    // X always beats Y when both fit. Only Y can fund a four-cent fee.
    let mut x = Parcel::new(1, 2026, 2027, 10);
    x.a.events.push(x.a.events[1].clone());
    let mut later = x.a.events[2].clone();
    later.at = at(2028);
    x.a.events.push(later);
    x.a.removals[2] = x.a.removals[1];
    let y = Parcel::new(2, 2026, 2027, 11);
    let pairs = [x.offer(), y.offer()];
    let solve = |opening, nodes| {
        plan_funded_range(&pairs, &limits(12, 0), funds(opening, 1), Some(0), nodes)
    };
    let result = solve(9, 200).unwrap();
    let quote = result.capacity_upgrade.unwrap();
    assert_eq!(quote.max_upfront_cents, 4);
    assert_eq!(quote.required_cents, 5);
    assert_eq!(quote.remaining_opening_cents, 5);
    assert_eq!(quote.net_gain_cents, 3);
    assert_eq!(quote.assignments, [x.choose(false), y.choose(true)]);
    let bands = result.capacity_range.unwrap();
    assert_eq!(bands.len(), 2);
    assert!(bands.iter().all(|b| b.assignments != quote.assignments));
    assert_eq!(bands[1].assignments, [x.choose(true), y.choose(false)]);
    let low = plan_funded_mapped(&pairs, &limits(0, 0), funds(9, 1), 100).unwrap();
    let nodes = result.plan.search_nodes + low.plan.search_nodes;
    assert_eq!(solve(9, nodes).err().unwrap().code().0, 242);
    // The parcel is slightly under one acre. Displayed 12 cents is
    // strictly less than 12 in exact money. Never round a bid upward.
    let rich = solve(u64::MAX, 200).unwrap().capacity_upgrade.unwrap();
    assert_eq!(rich.max_upfront_cents, 11);
    assert_eq!(rich.net_gain_cents, 1);
    assert_eq!(rich.remaining_opening_cents, u64::MAX - 11);
    assert!(solve(0, 200).unwrap().capacity_upgrade.is_none());
}

fn offer(annual_capacity_ft3: u64, upfront_cents: u64) -> CapacityOffer {
    CapacityOffer {
        annual_capacity_ft3,
        upfront_cents,
    }
}

fn new_thin_cost(cost: u64) -> StockTerms {
    StockTerms {
        cents_per_ccf: vec![(ProductClass::Sawlog, 100)],
        thin_cents_per_acre: cost,
        plant_cents_per_tree: 0,
        obligation_cents_per_acre: 0,
        carry: AnnualCarry::Excluded,
        rate_bps: 0,
        closing_cents_per_ccf: vec![],
        non_timber_cents_per_acre: 0,
    }
}

#[test]
fn paid_capacity_cannot_be_refunded_when_costs_rise() {
    let x = Parcel::new(1, 2026, 2027, 11);
    let pairs = [x.offer()];
    let bids = [offer(12, 3), offer(11, 2)];
    let run = |opening, minimum, new_cost, nodes| {
        let base = HarvestLimits {
            annual_capacity_ft3: 0,
            ..limits(12, minimum)
        };
        replan_funded_study(
            &pairs,
            &base,
            funds(opening, 1),
            &new_thin_cost(new_cost),
            CapacityStudy::Offers(&bids),
            nodes,
        )
    };
    // Seven covers the two-cent fee, four-cent thin and one-cent floor.
    // At the higher rate, dropping the fee would conceal a one-cent gap.
    let revised = run(7, 0, 5, 100).unwrap();
    let paid = revised.capacity_commitment.unwrap();
    assert_eq!(paid.held.offer, offer(11, 2));
    assert_eq!(paid.held.assignments, [x.choose(true)]);
    assert_eq!(paid.held.cash.first_gap_at, Some(at(2026)));
    assert_eq!(paid.additional_opening_cents, 1);
    assert_eq!(paid.rate_change_cents, -1);
    assert_eq!(paid.replanning_gain_cents, None);
    assert_eq!(paid.flexibility_value_cents, Some(2));
    let repaired = paid.replanned.unwrap();
    assert_eq!(repaired.offer, paid.held.offer);
    assert_eq!(repaired.assignments, [x.choose(false)]);
    assert_eq!(
        repaired.net_pv_cents,
        fforest_core::money::wide::WideFrac::integer(-2)
    );
    assert_eq!(
        revised
            .revised
            .capacity_offers
            .unwrap()
            .selected
            .unwrap()
            .offer,
        offer(0, 0)
    );
    let restored = run(8, 0, 5, 100).unwrap().capacity_commitment.unwrap();
    assert_eq!(restored.additional_opening_cents, 0);
    assert_eq!(restored.replanning_gain_cents, Some(0));
    assert_eq!(restored.flexibility_value_cents, Some(0));
    assert_eq!(restored.replanned.as_ref(), Some(&restored.held));
    let blocked = run(7, 1, 5, 100).unwrap().capacity_commitment.unwrap();
    assert!(blocked.replanned.is_none());
    assert_eq!(blocked.flexibility_value_cents, None);
    assert_eq!(blocked.replanning_gain_cents, None);
    assert!(run(6, 1, 4, 100).unwrap().capacity_commitment.is_none());
    // A paid but loss-making treatment can be dropped voluntarily.
    let changed = run(30, 0, 14, 100).unwrap().capacity_commitment.unwrap();
    assert_eq!(changed.replanning_gain_cents, Some(3));
    assert_eq!(changed.flexibility_value_cents, Some(2));
    assert_eq!(changed.replanned.unwrap().assignments, [x.choose(false)]);
    let base = run(6, 0, 3, 100).unwrap().capacity_commitment.unwrap();
    assert_eq!(base.held.offer, offer(0, 0));
    assert_eq!(base.replanning_gain_cents, Some(0));
    assert_eq!(base.flexibility_value_cents, Some(6));
    assert_eq!(run(7, 0, 5, 0).err().unwrap().code().0, 242);
}

#[test]
fn priced_capacity_preserves_exact_order_and_the_base_search_limit() {
    let x = Parcel::new(1, 2026, 2027, 11);
    let pairs = [x.offer()];
    let base = HarvestLimits {
        annual_capacity_ft3: 0,
        ..limits(20, 0)
    };
    let solve = |menu: &[CapacityOffer], nodes| {
        plan_funded_study(
            &pairs,
            &base,
            funds(20, 1),
            CapacityStudy::Offers(menu),
            nodes,
        )
    };
    let bids = [
        offer(12, 1),
        offer(11, 1),
        offer(11, 2),
        offer(15, u64::MAX),
    ];
    let result = solve(&bids, 100).unwrap();
    let menu = result.capacity_offers.unwrap();
    let best = menu.selected.as_ref().unwrap();
    assert_eq!(best.offer, offer(11, 1));
    assert_eq!(best.assignments, [x.choose(true)]);
    assert_eq!(
        best.cash,
        pooled_cash(&pairs, &best.assignments, funds(19, 1)).unwrap()
    );
    assert_eq!(menu.alternatives[4].1, OfferOutcome::BelowFloorAfterFee);
    let mut reversed = bids;
    reversed.reverse();
    assert_eq!(
        menu,
        solve(&reversed, 100).unwrap().capacity_offers.unwrap()
    );
    let nodes = result.plan.search_nodes;
    assert!(nodes > 0);
    assert_eq!(solve(&[offer(1, 0)], nodes).err().unwrap().code().0, 242);
    for bad in [
        &[][..],
        &[offer(0, 1)],
        &[bids[0], bids[0]],
        &[offer(1, 0); 17],
    ] {
        assert_eq!(solve(bad, 100).err().unwrap().code().0, 110);
    }
    // Seven cents rounds to a tie but the parcel falls just short of
    // one acre. A free offer below the removal threshold also adds zero.
    let tie = solve(&[offer(11, 7), offer(9, 0)], 100)
        .unwrap()
        .capacity_offers
        .unwrap();
    assert_eq!(tie.selected.unwrap().offer, offer(0, 0));
    assert_eq!(
        tie.alternatives[2].1,
        OfferOutcome::Funded {
            required_cents: 5,
            net_pv_cents: 0,
            gain_vs_base_cents: Some(0),
        }
    );
    // A real positive sub-cent improvement wins over staying put.
    let mut tiny = Parcel::new(1, 2026, 2027, 11);
    tiny.area = ExactQty::new(1, 4, UNIT_SQUARE_METRE);
    let menu = plan_funded_study(
        &[tiny.offer()],
        &base,
        funds(2, 1),
        CapacityStudy::Offers(&[offer(1, 0)]),
        100,
    )
    .unwrap()
    .capacity_offers
    .unwrap();
    assert_eq!(menu.selected.unwrap().offer, offer(1, 0));
    assert_eq!(
        menu.alternatives[1].1,
        OfferOutcome::Funded {
            required_cents: 2,
            net_pv_cents: 0,
            gain_vs_base_cents: Some(0),
        }
    );
}

#[test]
fn offer_opening_ranges_include_the_fee_and_share_all_nodes() {
    let x = Parcel::new(1, 2026, 2027, 11);
    let pairs = [x.offer()];
    let bids = [
        offer(12, 2),
        offer(10, 1),
        offer(11, 2),
        offer(20, u64::MAX),
    ];
    let base = HarvestLimits {
        annual_capacity_ft3: 0,
        ..limits(20, 0)
    };
    let sweep = |low, high, rates: Option<&StockTerms>, nodes| {
        offer_opening_bands(&pairs, &base, funds(high, 1), low, rates, &bids, nodes)
    };
    let bands = sweep(0, u64::MAX, None, 100).unwrap();
    assert_eq!(bands.len(), 3);
    assert_eq!(
        bands[0],
        OfferOpeningBand {
            first_cents: 0,
            last_cents: 0,
            selected: None
        }
    );
    let base_plan = OpeningChoice {
        offer: offer(0, 0),
        required_opening_cents: 1,
        net_pv_cents: 0,
        assignments: vec![x.choose(false)],
    };
    assert_eq!(
        bands[1],
        OfferOpeningBand {
            first_cents: 1,
            last_cents: 6,
            selected: Some(base_plan)
        }
    );
    let bought = OpeningChoice {
        offer: offer(11, 2),
        required_opening_cents: 7,
        net_pv_cents: 5,
        assignments: vec![x.choose(true)],
    };
    assert_eq!(
        bands[2],
        OfferOpeningBand {
            first_cents: 7,
            last_cents: u64::MAX,
            selected: Some(bought.clone())
        }
    );
    assert_eq!(
        sweep(8, 10, None, 100).unwrap(),
        [OfferOpeningBand {
            first_cents: 8,
            last_cents: 10,
            selected: Some(bought)
        }]
    );
    let changed = sweep(6, 8, Some(&new_thin_cost(5)), 100).unwrap();
    assert_eq!(changed[0].last_cents, 7);
    assert_eq!(
        changed[1].selected.as_ref().unwrap().required_opening_cents,
        8
    );
    assert_eq!(sweep(8, 7, None, 100).unwrap_err().code().0, 110);
    let point = plan_funded_study(
        &pairs,
        &base,
        funds(7, 1),
        CapacityStudy::Offers(&bids),
        100,
    )
    .unwrap();
    let extra = point.capacity_offers.unwrap().upgrade_nodes;
    assert!(extra > 0);
    let nodes = point.plan.search_nodes + extra;
    assert!(sweep(7, 7, None, nodes).is_ok());
    assert_eq!(sweep(7, 7, None, nodes - 1).unwrap_err().code().0, 242);
    assert_eq!(sweep(6, 7, None, nodes).unwrap_err().code().0, 242);
}

// Brute force uses the fixture's declared activities, no solver, pooled
// helper or DCF. At zero interest the final change in cash is exact PV.
#[test]
fn compare_every_assignment_on_small_signed_schedules() {
    compare_assignments(false, false);
}

#[test]
fn compare_every_assignment_with_two_overlapping_harvest_restrictions() {
    compare_assignments(true, false);
}

#[test]
fn compare_every_assignment_with_fixed_treatments_and_overlapping_harvest_restrictions() {
    compare_assignments(true, true);
}

fn compare_assignments(separated: bool, required: bool) {
    const ACRE: i128 = 316_160_658 * 10_000;
    let mut checked = 0;
    let mut capacities = 0;
    let mut menus = 0;
    for seed in 0..12usize {
        let mut parcels = Vec::new();
        let mut data = Vec::new();
        for i in 0..3 {
            let expense = (seed + i * 2) % 3;
            let sale = expense + (seed * 3 + i) % (4 - expense);
            let quantity = 4 + ((seed * 5 + i * 3) % 11) as i128;
            let mut p = Parcel::new(
                1 + i as u8,
                2026 + expense as i32,
                2026 + sale as i32,
                quantity as u32,
            );
            if seed % 2 == 0 {
                p.area = ExactQty::new([9_000_000, 17_000_001, 1][i], 4, UNIT_SQUARE_METRE);
            }
            data.push((expense, sale, quantity, p.area.mantissa * 78_125));
            parcels.push(p);
        }
        let pairs: Vec<_> = parcels.iter().map(Parcel::offer).collect();
        for minimum in [0, 2] {
            let cap = 8 + (seed % 6) as u64;
            let options = [offer(cap / 2, 0), offer(cap - 1, 1), offer(cap, 2)];
            let mut fixed = limits(cap, minimum);
            if separated {
                fixed.separation = vec![gap(3, 2, 1), gap(1, 2, 2)];
            }
            let stand = seed % 3;
            let active = seed % 2 == 0;
            if required {
                let (id, regime, _) = parcels[stand].choose(active);
                fixed.required_regimes.push((id, regime));
            }
            let base = HarvestLimits {
                annual_capacity_ft3: 0,
                ..fixed.clone()
            };
            let priced =
                offer_opening_bands(&pairs, &base, funds(13, 1), 0, None, &options, 1000).unwrap();
            assert_eq!(priced[0].first_cents, 0);
            assert_eq!(priced.last().unwrap().last_cents, 13);
            for w in priced.windows(2) {
                assert_eq!(w[0].last_cents + 1, w[1].first_cents);
                assert_ne!(w[0].selected, w[1].selected);
            }
            let bands = opening_bands(&pairs, &fixed, funds(13, 1), 0, None, 200).unwrap();
            assert_eq!(bands.first().unwrap().first_cents, 0);
            assert_eq!(bands.last().unwrap().last_cents, 13);
            for w in bands.windows(2) {
                assert_eq!(w[0].last_cents + 1, w[1].first_cents);
                assert_ne!(w[0].assignments, w[1].assignments);
            }
            for opening in 0..=13u64 {
                let mut winners = vec![None; cap as usize + 1];
                let mut feasible = Vec::new();
                let mut schedules = Vec::new();
                for mask in 0..8usize {
                    let mut payments = [0i128; 4];
                    let mut sales = [0i128; 4];
                    for (i, &(expense, sale, volume, area)) in data.iter().enumerate() {
                        if mask & (4 >> i) != 0 {
                            payments[expense] += 4 * area;
                            sales[sale] += volume * area;
                        }
                    }
                    let initial = i128::from(opening) * ACRE;
                    let mut balance = initial;
                    let mut lowest = initial;
                    let mut valid = balance >= ACRE && sales[1] >= i128::from(minimum) * ACRE;
                    if required {
                        valid &= (mask & (4 >> stand) != 0) == active;
                    }
                    if separated {
                        // The bits select S1, S2 and S3. Check the raw sale
                        // dates independently of the optimizer's row encoding.
                        valid &= mask & 0b110 != 0b110 || data[0].1.abs_diff(data[1].1) >= 2;
                        valid &= mask & 0b011 != 0b011 || data[1].1 != data[2].1;
                    }
                    for t in 0..4 {
                        balance -= payments[t];
                        lowest = lowest.min(balance);
                        valid &= balance >= ACRE && sales[t] <= i128::from(cap) * ACRE;
                        balance += sales[t];
                    }
                    // Here every active offer has nonnegative net value,
                    // and the most significant bit is the earliest stand.
                    if valid {
                        let required = 1 + (initial - lowest + ACRE - 1) / ACRE;
                        let peak = (*sales.iter().max().unwrap() + ACRE - 1) / ACRE;
                        feasible.push((balance - initial, mask, required));
                        schedules.push((balance - initial, mask, required, peak));
                        for winner in &mut winners[peak as usize..] {
                            *winner = (*winner).max(Some((balance - initial, mask, required)));
                        }
                    }
                    checked += 1;
                }
                let result = plan_funded_mapped(&pairs, &fixed, funds(opening, 1), 100).unwrap();
                let got = result
                    .plan
                    .selected
                    .map(|s| (s.allocation.pv_cents, s.assignments));
                let outcome = |(pv, mask, _): (i128, usize, i128)| {
                    let (whole, frac) = (pv / ACRE, pv % ACRE);
                    let cents =
                        whole + i128::from(frac * 2 > ACRE || (frac * 2 == ACRE && whole % 2 == 1));
                    (
                        cents,
                        parcels
                            .iter()
                            .enumerate()
                            .map(|(i, p)| p.choose(mask & (4 >> i) != 0))
                            .collect::<Vec<_>>(),
                    )
                };
                let expected = winners[cap as usize].map(outcome);
                // Try all assignments afresh after each price, holding the
                // product ceiling at cap even when annual capacity is zero.
                let menu = plan_funded_study(
                    &pairs,
                    &base,
                    funds(opening, 1),
                    CapacityStudy::Offers(&options),
                    300,
                )
                .unwrap()
                .capacity_offers
                .unwrap();
                let mut best = None;
                for choice in [offer(0, 0)].into_iter().chain(options) {
                    let fee = i128::from(choice.upfront_cents);
                    if let Some(&(value, mask, need, _)) = schedules
                        .iter()
                        .filter(|(_, _, need, peak)| {
                            *need + fee <= i128::from(opening)
                                && *peak <= i128::from(choice.annual_capacity_ft3)
                        })
                        .max()
                    {
                        let net = value - fee * ACRE;
                        if best.as_ref().is_none_or(|(old, _, _, _)| net > *old) {
                            best = Some((net, choice, outcome((value, mask, need)).1, need));
                        }
                    }
                }
                let band = priced.iter().find(|b| b.last_cents >= opening).unwrap();
                assert_eq!(
                    band.selected.as_ref().map(|s| (
                        s.offer,
                        &s.assignments,
                        i128::from(s.required_opening_cents)
                    )),
                    best.as_ref().map(|(_, offer, assignments, need)| (
                        *offer,
                        assignments,
                        need + i128::from(offer.upfront_cents)
                    )),
                    "menu band seed {seed} opening {opening} minimum {minimum}"
                );
                assert_eq!(
                    menu.selected
                        .map(|s| (s.offer, s.assignments, s.cash.required_cents)),
                    best.map(|(_, offer, assignments, need)| (offer, assignments, need)),
                    "menu seed {seed} opening {opening} minimum {minimum}"
                );
                menus += 1;
                assert_eq!(
                    got, expected,
                    "seed {seed}, opening {opening}, minimum {minimum}"
                );
                let band = bands.iter().find(|b| b.last_cents >= opening).unwrap();
                assert_eq!(
                    band.pv_cents.map(|pv| (pv, band.assignments.clone())),
                    expected
                );
                assert_eq!(band.assignments.is_empty(), expected.is_none());
                let sweep =
                    plan_funded_range(&pairs, &fixed, funds(opening, 1), Some(0), 200).unwrap();
                let ranges = sweep.capacity_range.unwrap();
                // Independently try every possible payment against all
                // assignments. Only whole-cent fees are available.
                let bid = winners[0].and_then(|(base, _, _)| {
                    (0..=opening).rev().find_map(|fee| {
                        let left = opening - fee;
                        let &(pv, mask, need) = feasible
                            .iter()
                            .filter(|(value, _, required)| {
                                *required <= i128::from(left)
                                    && *value - i128::from(fee) * ACRE >= base
                            })
                            .max()?;
                        let (gain, assignments) =
                            outcome((pv - base - i128::from(fee) * ACRE, mask, need));
                        Some(CapacityUpgrade {
                            max_upfront_cents: fee,
                            remaining_opening_cents: left,
                            required_cents: need,
                            net_gain_cents: gain,
                            assignments,
                        })
                    })
                });
                assert_eq!(
                    sweep.capacity_upgrade, bid,
                    "seed {seed} min {minimum} opening {opening}"
                );
                assert_eq!(ranges[0].first_ft3, 0);
                assert_eq!(ranges.last().unwrap().last_ft3, cap);
                for w in ranges.windows(2) {
                    assert_eq!(w[0].last_ft3 + 1, w[1].first_ft3);
                    assert_ne!(w[0].assignments, w[1].assignments);
                }
                for (limit, winner) in winners.into_iter().enumerate() {
                    let actual = ranges.iter().find(|b| b.last_ft3 >= limit as u64).unwrap();
                    assert_eq!(
                        actual.pv_cents.map(|pv| (pv, actual.assignments.clone())),
                        winner.map(outcome),
                        "seed {seed} min {minimum} opening {opening} cap {limit}"
                    );
                    assert_eq!(actual.required_cents, winner.map(|(_, _, need)| need));
                    assert_eq!(actual.assignments.is_empty(), winner.is_none());
                    capacities += 1;
                }
            }
        }
    }
    assert_eq!(checked, 2688);
    assert_eq!(menus, 336);
    assert_eq!(capacities, 3864);
}

fn gap(first: u8, second: u8, minimum_years: u16) -> HarvestSeparation {
    use fforest_core::ids::StandId;
    HarvestSeparation {
        first: StandId::new(format!("S{first}")).unwrap(),
        second: StandId::new(format!("S{second}")).unwrap(),
        minimum_years,
    }
}

#[test]
fn harvest_gap_includes_both_endpoints_and_later_unpriced_cuts_on_either_arm() {
    use fforest_market::regime::CashItem;
    let mut x = Parcel::new(1, 2026, 2026, 12);
    let mut y = Parcel::new(2, 2026, 2029, 18);
    let run = |x: &Parcel, y: &Parcel, years| {
        let mut request = limits(100, 0);
        request.separation = vec![gap(2, 1, years)];
        plan_mapped(&[x.offer(), y.offer()], &request, 100).unwrap()
    };
    assert!(run(&x, &y, 3).all_a_feasible);
    let closer = run(&x, &y, 4);
    assert!(!closer.all_a_feasible);
    assert!(closer.all_b_feasible);
    assert_eq!(closer.independent.separation[0].rule, gap(1, 2, 4));
    assert!(!closer.independent.separation[0].within_limits);
    assert_eq!(
        closer.selected.unwrap().assignments,
        [x.choose(false), y.choose(true)]
    );

    // Add a terminal biomass cut which produces no cash, even rounded.
    for p in [&mut x, &mut y] {
        p.terms.cents_per_ccf.push((ProductClass::Biomass, 0));
    }
    let mut cut = x.a.events[2].clone();
    cut.at = at(2029);
    cut.item = CashItem::Removal {
        product: ProductClass::Biomass,
    };
    cut.qty.v = 0.00001;
    x.a.removals[3].0[5] = cut.qty.v;
    x.a.events.push(cut);
    for _ in 0..2 {
        for _ in 0..2 {
            let plan = run(&x, &y, 1);
            assert!(plan.independent.flows.iter().all(|f| f.within_limits));
            assert!(!plan.independent.separation[0].within_limits);
            let best = plan.selected.unwrap();
            assert_eq!(best.allocation.pv_cents, 14);
            assert!(best.allocation.separation[0].within_limits);
            std::mem::swap(&mut y.a, &mut y.b);
            // All mapped pairs must offer the same two regimes in order.
            std::mem::swap(&mut y.a.regime, &mut y.b.regime);
        }
        std::mem::swap(&mut x.a, &mut x.b);
        std::mem::swap(&mut x.a.regime, &mut x.b.regime);
    }
}

#[test]
fn harvest_gap_refuses_bad_pairs_and_changed_limits_and_preserves_infeasibility() {
    let x = Parcel::new(1, 2026, 2027, 11);
    let y = Parcel::new(2, 2026, 2027, 11);
    let pairs = [x.offer(), y.offer()];
    let mut request = limits(40, 0);
    for rules in [
        vec![gap(1, 2, 0)],
        vec![gap(1, 1, 2)],
        vec![gap(2, 3, 1)],
        vec![gap(1, 2, 1), gap(2, 1, 3)],
    ] {
        request.separation = rules;
        assert_eq!(
            plan_mapped(&pairs, &request, 50).err().unwrap().code().0,
            110
        );
    }
    request.separation = vec![gap(2, 1, 1)];
    assert_eq!(
        plan_mapped(&pairs, &request, 0).err().unwrap().code().0,
        242
    );
    let prior = plan_mapped(&pairs, &request, 50).unwrap();
    assert_eq!(
        prior.selected.as_ref().unwrap().assignments,
        [x.choose(true), y.choose(false)]
    );
    request.separation = vec![gap(1, 2, 1)];
    assert_eq!(
        replan_mapped(&pairs, &request, &prior, 50).unwrap().1,
        Some(7)
    );
    request.separation[0].minimum_years = 2;
    assert!(replan_mapped(&pairs, &request, &prior, 50).is_err());
    request.products[0].minimum_ft3 = 12;
    assert!(
        plan_mapped(&pairs, &request, 50)
            .unwrap()
            .selected
            .is_none()
    );
    request.separation.clear();
    assert!(plan_mapped(&pairs, &request, 50).unwrap().all_a_feasible);
}

#[test]
fn committed_offer_keeps_harvest_gap_through_settlement_repricing() {
    let x = Parcel::new(1, 2026, 2027, 18);
    let y = Parcel::new(2, 2026, 2027, 11);
    let mut request = limits(40, 0);
    request.annual_capacity_ft3 = 0;
    request.separation = vec![gap(1, 2, 1)];
    let bid = offer(40, 2);
    let result = replan_funded_study(
        &[x.offer(), y.offer()],
        &request,
        funds(30, 1),
        &new_thin_cost(5),
        CapacityStudy::Offers(&[bid]),
        200,
    )
    .unwrap();
    let paid = result.capacity_commitment.unwrap();
    assert_eq!(paid.held.offer, bid);
    assert_eq!(paid.held.assignments, [x.choose(true), y.choose(false)]);
    assert_eq!(paid.rate_change_cents, -1);
    assert_eq!(paid.replanned.unwrap().assignments, paid.held.assignments);
    assert_eq!(paid.flexibility_value_cents, Some(0));
}

#[test]
fn required_prescriptions_keep_their_costs_and_never_invent_an_idle_alternative() {
    let x = Parcel::new(1, 2026, 2027, 18);
    let y = Parcel::new(2, 2026, 2027, 11);
    let pairs = [x.offer(), y.offer()];
    let mut request = limits(40, 0);
    let hold_x = (x.b.belief.stand.clone(), x.b.regime);
    let cut_y = (y.a.belief.stand.clone(), y.a.regime);
    request.required_regimes = vec![cut_y.clone(), hold_x.clone()];
    let prior = plan_mapped(&pairs, &request, 0).unwrap();
    assert_eq!(prior.required_regimes, [hold_x.clone(), cut_y.clone()]);
    assert!(!prior.all_a_feasible && !prior.all_b_feasible);
    assert_eq!(prior.independent.pv_cents, 7);
    assert_eq!(
        prior.selected.as_ref().unwrap().assignments,
        [x.choose(false), y.choose(true)]
    );
    let blocked = plan_funded_mapped(&pairs, &request, funds(4, 1), 10).unwrap();
    assert_eq!(blocked.impossible_at, Some(at(2026)));
    assert!(blocked.plan.selected.is_none());
    request.required_regimes.reverse();
    assert_eq!(
        replan_mapped(&pairs, &request, &prior, 10).unwrap().1,
        Some(7)
    );
    request.required_regimes.pop();
    assert!(replan_mapped(&pairs, &request, &prior, 10).is_err());
    let relaxed = plan_mapped(&pairs, &request, 10).unwrap();
    assert!(relaxed.all_b_feasible && !relaxed.all_a_feasible);
    assert_eq!(relaxed.selected, prior.selected);
    let mut outside = cut_y.clone();
    outside.1 = fforest_core::ids::RegimeId(fforest_core::ids::Digest32([99; 32]));
    for bad in [
        vec![hold_x.clone(), hold_x],
        vec![cut_y, (y.b.belief.stand.clone(), y.b.regime)],
        vec![outside],
        vec![(gap(1, 3, 1).second, x.a.regime)],
    ] {
        request.required_regimes = bad;
        assert_eq!(
            plan_mapped(&pairs, &request, 10).err().unwrap().code().0,
            110
        );
    }
}

#[test]
fn offer_can_enable_a_required_cut_and_repricing_can_make_it_unaffordable() {
    let x = Parcel::new(1, 2026, 2027, 18);
    let y = Parcel::new(2, 2026, 2027, 11);
    let mut request = limits(40, 0);
    request.annual_capacity_ft3 = 0;
    request.separation = vec![gap(1, 2, 1)];
    request.required_regimes = vec![(y.a.belief.stand.clone(), y.a.regime)];
    let bid = offer(40, 2);
    let result = replan_funded_study(
        &[x.offer(), y.offer()],
        &request,
        funds(7, 1),
        &new_thin_cost(5),
        CapacityStudy::Offers(&[bid]),
        200,
    )
    .unwrap();
    assert!(result.original.plan.selected.is_none());
    let paid = result.capacity_commitment.unwrap();
    assert_eq!(paid.held.offer, bid);
    assert_eq!(paid.held.assignments, [x.choose(false), y.choose(true)]);
    assert_eq!(paid.additional_opening_cents, 1);
    assert!(paid.replanned.is_none());
    assert!(result.revised.capacity_offers.unwrap().selected.is_none());
}
