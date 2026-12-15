//! Built solely as an example of fa-money inside a temporary export of FA.
//! Normal mode takes a date and exact signed rational cents per activity.
//! --pool takes signed cents and physical quantity for each prior settlement.
//! No Forestry balances or discounted values cross this boundary.
use fa_money::{Amount, RoundingLaw, UnitRegistry};
use std::{collections::BTreeMap, env, io};

fn main() {
    let registry = UnitRegistry::embedded().unwrap();
    let usd = registry.lookup("USD@v0").unwrap();
    assert_eq!(registry.get(usd).unwrap().scale, 2);
    let mode = env::args().nth(1).unwrap();
    if mode == "--pool" {
        let units = env::args().nth(2).unwrap().parse::<u128>().unwrap();
        let mut total = Amount::new(usd, 0);
        let mut quantity = 0_u128;
        for row in io::stdin().lines() {
            let row = row.unwrap();
            let (cents, count) = row.split_once(' ').unwrap();
            let amount = Amount::new(usd, cents.parse().unwrap());
            let rendered = amount.try_render(&registry).unwrap();
            assert_eq!(Amount::parse(&rendered, &registry).unwrap(), amount);
            println!("{rendered}");
            total = total.checked_add(amount).unwrap();
            quantity = quantity.checked_add(count.parse().unwrap()).unwrap();
        }
        let n = total.mantissa.unsigned_abs().checked_mul(units).unwrap();
        let rate = RoundingLaw::HalfEven
            .apply_magnitude(n / quantity, n % quantity, quantity, false)
            .unwrap();
        println!("{} {rate}", total.mantissa);
        return;
    }
    let opening = mode.parse::<u64>().unwrap();
    let mut balance = Amount::new(usd, i128::from(opening));
    let mut low = balance;
    let mut net_low = balance;
    let mut first = None;
    let mut dates = BTreeMap::<i64, Vec<Amount>>::new();
    for row in io::stdin().lines() {
        let row = row.unwrap();
        let mut values = row.split_whitespace();
        let at = values.next().unwrap().parse().unwrap();
        let n = values.next().unwrap().parse::<i128>().unwrap();
        let d = values.next().unwrap().parse::<u128>().unwrap();
        assert!(values.next().is_none());
        let m = n.unsigned_abs();
        let cents = RoundingLaw::HalfEven
            .apply_magnitude(m / d, m % d, d, n < 0)
            .unwrap();
        let mut amount = Amount::new(usd, i128::try_from(cents).unwrap());
        if n < 0 {
            amount = amount.checked_neg().unwrap();
        }
        assert_eq!(
            Amount::parse(&amount.try_render(&registry).unwrap(), &registry).unwrap(),
            amount
        );
        println!("payment {}", amount.mantissa);
        dates.entry(at).or_default().push(amount);
    }
    for (at, mut flows) in dates {
        flows.sort_by_key(|flow| flow.mantissa);
        let before = balance;
        let mut trough = balance;
        for flow in flows {
            balance = balance.checked_add(flow).unwrap();
            if balance.mantissa < trough.mantissa {
                trough = balance;
            }
            if balance.is_negative() {
                first.get_or_insert(at);
            }
        }
        if trough.mantissa < low.mantissa {
            low = trough;
        }
        if balance.mantissa < net_low.mantissa {
            net_low = balance;
        }
        println!(
            "date {at} {} {} {} {}",
            before.checked_sub(trough).unwrap().mantissa,
            balance.checked_sub(trough).unwrap().mantissa,
            trough.mantissa,
            balance.mantissa
        );
    }
    println!(
        "end {} {} {} {}",
        i128::from(opening) - low.mantissa,
        i128::from(opening) - net_low.mantissa,
        balance.mantissa,
        first.map_or_else(|| "none".into(), |v| v.to_string())
    );
}
