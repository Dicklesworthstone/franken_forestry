#[path = "support/property.rs"]
mod property;

use fforest_core::{
    money::{
        RoundingRule,
        wide::{WideFrac, WorkBudget},
    },
    units::{
        ExactQty,
        ProductClass::{ChipNSaw, Sawlog},
    },
};
use fforest_market::{regime::CashItem, value::stand_cash::*};
use property::*;

fn limits(cap: u64) -> HarvestLimits {
    HarvestLimits {
        annual_capacity_ft3: cap,
        products: vec![],
        separation: vec![],
        required_regimes: vec![],
    }
}
fn offer(cap: u64, fee: u64) -> CapacityOffer {
    CapacityOffer {
        annual_capacity_ft3: cap,
        upfront_cents: fee,
    }
}

fn rates(saw: u64, chip: u64, cost: u64) -> StockTerms {
    StockTerms {
        cents_per_ccf: vec![(Sawlog, saw), (ChipNSaw, chip)],
        thin_cents_per_acre: cost,
        plant_cents_per_tree: 0,
        obligation_cents_per_acre: 0,
        carry: AnnualCarry::Excluded,
        rate_bps: 0,
        closing_cents_per_ccf: vec![],
        non_timber_cents_per_acre: 0,
    }
}

fn parcel(id: u8, year: i32, saw: u32, chip: u32) -> Parcel {
    let mut p = Parcel::new(id, year, year, saw + chip);
    p.terms.cents_per_ccf = rates(24, 4, 4).cents_per_ccf;
    if chip > 0 {
        let mut line = p.a.events[2].clone();
        line.item = CashItem::Removal { product: ChipNSaw };
        line.qty.v = chip.into();
        if saw == 0 {
            p.a.events[2] = line;
        } else {
            p.a.events[2].qty.v = saw.into();
            p.a.events.push(line);
        }
        let v = &mut p.a.removals[(year - 2026) as usize].0;
        v[0] = saw.into();
        v[1] = chip.into();
    }
    p
}

fn cents(v: &WideFrac) -> i128 {
    v.round(RoundingRule::HalfEven, &mut WorkBudget::default())
        .unwrap()
}

#[test]
fn the_best_commitment_wins_neither_scenario() {
    let stands = [
        parcel(1, 2026, 100, 0),
        parcel(2, 2026, 0, 100),
        parcel(3, 2026, 50, 50),
    ];
    let pairs = stands.each_ref().map(Parcel::offer);
    let run = |nodes| {
        harvest_regret(
            &pairs,
            &limits(100),
            funds(5, 1),
            &rates(4, 24, 4),
            &[],
            nodes,
        )
    };
    let study = run(100).unwrap();
    for i in 0..2 {
        let chosen = study.benchmarks[i].as_ref().unwrap();
        assert_eq!(chosen.assignments[i], stands[i].choose(true));
        assert_eq!(cents(&chosen.net_pv_cents), 20);
    }
    let fixed = study.fixed.as_ref().unwrap();
    for plan in &fixed.choices {
        assert_eq!(
            plan.assignments,
            [
                stands[0].choose(false),
                stands[1].choose(false),
                stands[2].choose(true)
            ]
        );
        assert_eq!(cents(&plan.net_pv_cents), 10);
    }
    assert_eq!(cents(&fixed.worst_cents), 10);
    assert_eq!(
        study.flexible.as_ref().unwrap().worst_cents,
        WideFrac::integer(0)
    );
    assert_eq!(cents(study.flexibility_cents.as_ref().unwrap()), 10);
    assert!(study.search_nodes > 0);
    assert_eq!(run(study.search_nodes).unwrap(), study);
    assert_eq!(run(study.search_nodes - 1).unwrap_err().code().0, 242);
}

#[test]
fn a_second_required_job_makes_waiting_to_assign_the_crew_essential() {
    let mut stands = [
        parcel(1, 2026, 100, 0),
        parcel(2, 2026, 0, 100),
        parcel(3, 2027, 0, 0),
        parcel(4, 2028, 0, 0),
    ];
    for p in &mut stands {
        p.terms.cents_per_ccf = rates(8, 0, 4).cents_per_ccf;
    }
    let mut rules = limits(0);
    rules
        .required_regimes
        .push((stands[2].a.belief.stand.clone(), stands[2].a.regime));
    let pairs = stands.each_ref().map(Parcel::offer);
    let bid = offer(100, 1);
    // Without a sale, the original six cents can pay for a single
    // follow-up on the free base. Keep that feasible control.
    let one = harvest_regret(&pairs, &rules, funds(6, 1), &rates(0, 8, 4), &[bid], 500).unwrap();
    let held = one.fixed.unwrap();
    assert_eq!(held.choices[0].offer, offer(0, 0));
    assert_eq!(held.choices[0].assignments[2], stands[2].choose(true));
    rules
        .required_regimes
        .push((stands[3].a.belief.stand.clone(), stands[3].a.regime));
    let run = |cash, cost| {
        harvest_regret(
            &pairs,
            &rules,
            funds(cash, 1),
            &rates(0, 8, cost),
            &[bid],
            500,
        )
        .unwrap()
    };
    let study = run(6, 4);
    assert!(study.fixed.is_none());
    assert!(study.flexibility_cents.is_none());
    let flexible = study.flexible.unwrap();
    for (i, choice) in flexible.choices.iter().enumerate() {
        assert_eq!(choice.offer, bid);
        assert_eq!(choice.assignments[i], stands[i].choose(true));
        assert_eq!(choice.assignments[2], stands[2].choose(true));
        assert_eq!(choice.assignments[3], stands[3].choose(true));
        assert_eq!(choice.cash.required_cents, 5);
    }
    assert_eq!(run(5, 4).benchmarks, [None, None]);
    let missing = run(6, 5);
    assert!(missing.benchmarks[0].is_some() && missing.benchmarks[1].is_none());
    assert!(missing.fixed.is_none() && missing.flexible.is_none());
}

#[test]
fn paid_options_replay_each_cash_schedule_and_refuse_bad_menus() {
    let stands = [
        parcel(1, 2026, 100, 0),
        parcel(2, 2026, 0, 100),
        parcel(3, 2026, 50, 50),
    ];
    let pairs = stands.each_ref().map(Parcel::offer);
    let run = |bids: &[CapacityOffer], cost| {
        harvest_regret(
            &pairs,
            &limits(100),
            funds(15, 1),
            &rates(4, 24, cost),
            bids,
            1000,
        )
    };
    let bid = offer(200, 6);
    let better = run(&[offer(250, 6), bid], 4).unwrap();
    let fixed = better.fixed.unwrap();
    assert_eq!(fixed.choices[0].offer, bid);
    assert_eq!(
        fixed.choices[0].assignments,
        [
            stands[0].choose(true),
            stands[1].choose(true),
            stands[2].choose(false)
        ]
    );
    assert_eq!(cents(&fixed.choices[0].net_pv_cents), 14);
    assert_eq!(cents(better.flexibility_cents.as_ref().unwrap()), 10);
    let dear = run(&[bid], 5).unwrap();
    assert_eq!(dear.benchmarks[0].as_ref().unwrap().offer, bid);
    assert_eq!(dear.benchmarks[1].as_ref().unwrap().offer, offer(100, 0));
    assert_eq!(dear.flexible.unwrap().choices[0].offer, offer(100, 0));
    assert!(run(&[bid, bid], 4).is_err());
    assert!(run(&[offer(100, 0)], 4).is_err());
}

#[test]
fn a_fraction_of_a_cent_can_change_the_best_compromise() {
    let mut stands = [
        parcel(1, 2026, 100, 0),
        parcel(2, 2026, 0, 100),
        parcel(3, 2026, 50, 50),
    ];
    for p in &mut stands {
        p.area = ExactQty::new(1, 4, fforest_landbase::UNIT_SQUARE_METRE);
    }
    let mut rules = limits(1);
    for (i, j) in [(0, 1), (1, 2), (0, 2)] {
        rules.separation.push(HarvestSeparation {
            first: stands[i].a.belief.stand.clone(),
            second: stands[j].a.belief.stand.clone(),
            minimum_years: 1,
        });
    }
    let pairs = stands.each_ref().map(Parcel::offer);
    let plan = harvest_regret(&pairs, &rules, funds(5, 1), &rates(4, 24, 4), &[], 1000).unwrap();
    let fixed = plan.fixed.unwrap();
    assert_eq!(fixed.choices[0].assignments[2], stands[2].choose(true));
    assert_ne!(fixed.worst_cents, WideFrac::integer(0));
    assert_eq!(cents(&fixed.worst_cents), 0);
}

#[test]
fn the_two_feasible_scenarios_can_require_different_purchases() {
    // Three later jobs are mandatory. At the original quotes each
    // opening sale earns only two cents after costs. Two sales are
    // necessary and require a paid upgrade. At revised quotes a single
    // sale funds all three jobs, but paying the fee blocks its first cost.
    let mut stands = [
        parcel(1, 2026, 100, 0),
        parcel(2, 2026, 100, 0),
        parcel(3, 2027, 0, 0),
        parcel(4, 2028, 0, 0),
        parcel(5, 2029, 0, 0),
    ];
    for s in &mut stands {
        s.terms.cents_per_ccf = rates(6, 0, 4).cents_per_ccf;
    }
    let mut rules = limits(100);
    rules.required_regimes = stands[2..]
        .iter()
        .map(|s| (s.a.belief.stand.clone(), s.a.regime))
        .collect();
    let pairs = stands.each_ref().map(Parcel::offer);
    let result = harvest_regret(
        &pairs,
        &rules,
        funds(10, 1),
        &rates(30, 0, 9),
        &[offer(200, 1)],
        1000,
    )
    .unwrap();
    assert_eq!(result.benchmarks[0].as_ref().unwrap().offer, offer(200, 1));
    assert_eq!(result.benchmarks[1].as_ref().unwrap().offer, offer(100, 0));
    assert!(
        result.fixed.is_none() && result.flexible.is_none() && result.flexibility_cents.is_none()
    );
}

// Express property amounts in integer units of 1/ACRE cent. These
// parcels are just below an acre. Product settlements are whole even
// for the mixed parcel, as all the price inputs below are even.
const ACRE: i128 = 316_160_658 * 10_000;
const AREA: i128 = 40_468_564 * 78_125;
fn exact(v: &WideFrac, units: i128) {
    assert_eq!(
        v.mul(&WideFrac::integer(ACRE), &mut WorkBudget::default())
            .unwrap(),
        WideFrac::integer(units)
    );
}

#[test]
fn every_schedule_and_purchase_against_two_integer_cash_ledgers() {
    let stands = [
        parcel(1, 2026, 100, 0),
        parcel(2, 2026, 0, 100),
        parcel(3, 2026, 50, 50),
    ];
    let pairs = stands.each_ref().map(Parcel::offer);
    let mut checked = 0;
    let mut rows = 0;
    let mut active = 0;
    for mode in 0..4 {
        let mut rules = limits(100);
        match mode {
            1 => rules.separation.push(HarvestSeparation {
                first: stands[0].a.belief.stand.clone(),
                second: stands[1].a.belief.stand.clone(),
                minimum_years: 1,
            }),
            2 => rules.products.push(ProductFlow {
                year: 0,
                product: Sawlog,
                minimum_ft3: 1,
                maximum_ft3: 100,
            }),
            3 => rules
                .required_regimes
                .push((stands[2].a.belief.stand.clone(), stands[2].a.regime)),
            _ => (),
        }
        for (saw, chip, cost) in [(4, 24, 4), (6, 20, 5), (24, 4, 4), (0, 2, 7)] {
            let gross = [[24, 4, 14], [saw, chip, (saw + chip) / 2]];
            for opening in [0, 5, 6, 9, 11, 15, 17, 26] {
                for (one, two) in [(0, 0), (2, 7), (6, 6)] {
                    let offers = [offer(100, 0), offer(200, one), offer(300, two)];
                    let mut table = [[[None; 8]; 3]; 2];
                    let mut best = [None; 2];
                    for (s, c) in [4, cost].into_iter().enumerate() {
                        for (bid, payment) in offers.iter().enumerate() {
                            for (mask, cell) in table[s][bid].iter_mut().enumerate() {
                                rows += 1;
                                let count = i128::from(mask.count_ones());
                                let upfront = i128::from(payment.upfront_cents);
                                let bills = count * i128::from(c);
                                let volume = count * 100;
                                let saw_qty = 100 * (mask & 1) + 50 * (mask >> 2);
                                if (mode == 1 && mask & 3 == 3)
                                    || (mode == 2 && !(1..=100).contains(&saw_qty))
                                    || (mode == 3 && mask & 4 == 0)
                                    || volume > i128::from(payment.annual_capacity_ft3)
                                    || (i128::from(opening) - upfront - 1) * ACRE < bills * AREA
                                {
                                    continue;
                                }
                                let receipts: i128 = (0..3)
                                    .filter(|i| mask & (1 << i) != 0)
                                    .map(|i| i128::from(gross[s][i]))
                                    .sum();
                                let net = (receipts - bills) * AREA - upfront * ACRE;
                                *cell = Some(net);
                                best[s] = best[s].max(Some(net));
                            }
                        }
                    }
                    // Reverse the input order to test deterministic offer ties.
                    let study = harvest_regret(
                        &pairs,
                        &rules,
                        funds(opening, 1),
                        &rates(saw, chip, cost),
                        &[offers[2], offers[1]],
                        5000,
                    )
                    .unwrap();
                    checked += 1;
                    for (s, opt) in best.iter().enumerate() {
                        assert_eq!(study.benchmarks[s].is_some(), opt.is_some());
                        if let Some(n) = opt {
                            exact(&study.benchmarks[s].as_ref().unwrap().net_pv_cents, *n);
                        }
                    }
                    for (fixed, actual) in [(true, &study.fixed), (false, &study.flexible)] {
                        let mut expected = None;
                        for bid in 0..3 {
                            for (l, x) in table[0][bid].iter().enumerate() {
                                for (r, y) in table[1][bid].iter().enumerate() {
                                    if fixed && l != r {
                                        continue;
                                    }
                                    if let (Some(x), Some(y)) = (x, y) {
                                        let peak = (best[0].unwrap() - x).max(best[1].unwrap() - y);
                                        if expected.is_none_or(|old| (peak, bid) < old) {
                                            expected = Some((peak, bid));
                                        }
                                    }
                                }
                            }
                        }
                        assert_eq!(actual.is_some(), expected.is_some());
                        if let Some((peak, bid)) = expected {
                            active += 1;
                            let out = actual.as_ref().unwrap();
                            exact(&out.worst_cents, peak);
                            if fixed {
                                assert_eq!(out.choices[0].assignments, out.choices[1].assignments);
                            }
                            for (s, choice) in out.choices.iter().enumerate() {
                                assert_eq!(choice.offer, offers[bid]);
                                let mask =
                                    stands.iter().enumerate().fold(0usize, |mask, (i, p)| {
                                        mask | (usize::from(
                                            choice.assignments[i] == p.choose(true),
                                        ) << i)
                                    });
                                let net = table[s][bid][mask].unwrap();
                                exact(&choice.net_pv_cents, net);
                                exact(&out.regret_cents[s], best[s].unwrap() - net);
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!((checked, rows), (384, 18432));
    println!(
        "HARVEST_ENUMERATION studies={checked} scenario_rows={rows} feasible_policies={active}"
    );
}
