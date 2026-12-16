//! Exercise the pinned FA reference model in memory. No company book or storage.
//! One invocation per buyer, one line per issue (+) or application (-).
//! Slot 0 carries the opening, 1 precedes delivery, 2 issues invoices,
//! then 2 * day + 1 settles the named item after the day's deliveries.
use fa_reference::{Account, Intent, Leg, Limit, Oracle, Settle, Side, Verdict};
use fa_time::{DateDay, FiscalCalendar, PeriodTransition};
use std::{collections::BTreeMap, env, io};

fn main() {
    let cap = env::args().nth(1).unwrap().parse::<u64>().unwrap();
    let mut model = Oracle::new(FiscalCalendar::monthly("mill", 1, 1).unwrap());
    let usd = fa_registry::units_embedded()
        .unwrap()
        .into_iter()
        .find(|u| u.code == "USD" && u.version == 0)
        .unwrap();
    assert_eq!(usd.scale, 2);
    for code in ["ar", "cash", "opening", "sales"] {
        model.add_account(Account {
            code: code.into(),
            is_leaf: true,
            unit: Some(usd.id),
        });
    }
    let start = DateDay::from_ymd(2029, 1, 1).unwrap();
    let mut dates = None;
    let mut items = BTreeMap::new();
    let mut previous = 0;
    for (seq, row) in io::stdin().lines().enumerate() {
        let row = row.unwrap();
        let fields = row.split_ascii_whitespace().collect::<Vec<_>>();
        let [time, id, amount] = fields.as_slice() else {
            panic!("expected slot, item and cents")
        };
        let slot = time.parse::<i32>().unwrap();
        let amount = amount.parse::<i128>().unwrap();
        assert!((previous..=1461).contains(&slot) && amount != 0);
        assert!(matches!(slot, 0 | 2) || slot % 2 == 1);
        assert_eq!(amount > 0, slot % 2 == 0);
        if previous < 2 && slot >= 2 {
            // The ceiling applies at dispatch, after any day-zero cure.
            model.set_limit(
                "ar",
                Limit {
                    normal: Side::Debit,
                    lower: Some(0),
                    upper: Some(cap.into()),
                    per_period: false,
                },
            );
        }
        previous = slot;
        let date = start.add_days(slot / 2).unwrap();
        let (year, month, _) = date.ymd();
        if dates != Some((year, month)) {
            if dates.map(|(y, _)| y) != Some(year) {
                model.create_periods(year);
            }
            model
                .transition(&format!("FY{year}-P{month:02}"), PeriodTransition::Open)
                .unwrap();
            dates = Some((year, month));
        }
        let mantissa = amount.checked_abs().unwrap();
        let leg = |account: &str, side| Leg {
            side,
            account: account.into(),
            unit: usd.id,
            entity: None,
            mantissa,
        };
        let (legs, settles) = if amount > 0 {
            assert!(!items.contains_key(*id));
            let offset = if slot == 0 { "opening" } else { "sales" };
            (
                vec![leg("ar", Side::Debit), leg(offset, Side::Credit)],
                vec![],
            )
        } else {
            let target = items[*id];
            (
                vec![leg("ar", Side::Credit), leg("cash", Side::Debit)],
                vec![Settle {
                    leg: 0,
                    target,
                    ordinal: 0,
                    mantissa,
                }],
            )
        };
        let intent = Intent {
            class: "Original".into(),
            date,
            discriminator: None,
            legs,
            key: seq.to_be_bytes().to_vec(),
            ops: vec!["post".into()],
            approvals: 0,
            reverses: None,
            supersession_reason: 1,
            resolves: None,
            settles,
        };
        match model.post(&intent) {
            Verdict::Posted { index, .. } => {
                if amount > 0 {
                    items.insert((*id).to_owned(), index);
                }
            }
            Verdict::Refused { code } => {
                eprintln!("{code}");
                std::process::exit(2);
            }
            Verdict::Recorded { .. } => panic!("unexpected retry"),
        }
        let open = model.open_items();
        let remaining = |index: usize| {
            let (original, applied, sent) = open[&(index, 0)];
            assert_eq!(sent, 0);
            original - applied
        };
        let total = items.values().copied().map(remaining).sum::<i128>();
        let balance = |account| {
            let a = model.availability(account);
            a.debits_posted.to_i128().unwrap() - a.credits_posted.to_i128().unwrap()
        };
        assert_eq!(total, balance("ar"));
        println!(
            "{slot} {id} {} {total} {}",
            remaining(items[*id]),
            balance("cash")
        );
    }
}
