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
fn only_a_contingent_harvest_can_fund_the_required_followup() {
    let mut stands = [
        parcel(1, 2026, 100, 0),
        parcel(2, 2026, 0, 100),
        parcel(3, 2027, 0, 0),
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
