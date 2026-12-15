//! Built solely as an example of fa-money inside a temporary export of FA.
//! One stand per invocation. Input is a date and exact signed rational cents
//! per activity. No Forestry balances or discounted values cross this boundary.
use fa_money::{Amount, RoundingLaw, UnitRegistry};
use std::{collections::BTreeMap, env, io};

fn main() {
    let registry = UnitRegistry::embedded().unwrap();
    let usd = registry.lookup("USD@v0").unwrap();
    assert_eq!(registry.get(usd).unwrap().scale, 2);
    let opening = env::args().nth(1).unwrap().parse::<u64>().unwrap();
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
