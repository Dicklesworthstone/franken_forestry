use crate::{compare, parse};
use fforest_core::canonical::{Value, encode};

fn args(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}
fn run(s: &str) -> Value {
    compare(parse(&args(&format!("--mills {s}"))).unwrap()).unwrap()
}
fn rows<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).unwrap().as_array().unwrap()
}
fn amount(v: &Value, key: &str) -> i128 {
    v.get(key).unwrap().as_int().unwrap()
}
fn outcome(case: &Value) -> &str {
    case.get("comparison")
        .unwrap()
        .get("outcome")
        .unwrap()
        .as_str()
        .unwrap()
}

fn funding(case: &Value) -> &Value {
    case.get("comparison").unwrap().get("funding").unwrap()
}

#[test]
fn owner_cash_uses_the_same_deliveries_and_never_spends_the_ending_forest() {
    let bids = "43 10 1000 2 A:320:10:3200:61";
    let original = run(bids);
    let short = run(&format!("--funds 700099 100 {bids}"));
    let exact = run(&format!("--funds 700100 100 {bids}"));
    for doc in [&short, &exact] {
        assert_eq!(doc.get("terms"), original.get("terms"));
        let case = &rows(doc, "cases")[0];
        assert_eq!(outcome(case), "harvest");
        let old = rows(&original, "cases")[0].get("comparison").unwrap();
        assert!(old.get("funding").is_none());
        for key in ["sales", "paired_report", "guarded_difference_cents"] {
            assert_eq!(case.get("comparison").unwrap().get(key), old.get(key));
        }
        let closed = &rows(doc, "cases")[1];
        assert_eq!(outcome(closed), "value_incomplete");
        assert_eq!(funding(closed).get("funded_choice"), Some(&Value::Null));
    }
    let blocked = funding(&rows(&short, "cases")[0]);
    assert_eq!(blocked.get("funded_choice"), Some(&Value::Null));
    let harvest = blocked.get("harvest").unwrap();
    assert_eq!(harvest.get("required_cents"), Some(&Value::str("700100")));
    assert_eq!(harvest.get("worst_gap_cents"), Some(&Value::str("1")));
    assert_eq!(harvest.get("ending_cents"), Some(&Value::str("890099")));
    let ready = funding(&rows(&exact, "cases")[0]);
    assert_eq!(ready.get("funded_choice"), Some(&Value::str("harvest")));
    assert_eq!(
        ready.get("hold").unwrap().get("required_cents"),
        Some(&Value::str("70100"))
    );
}

#[test]
fn annual_carry_is_due_before_same_day_receipts() {
    use fforest_core::canonical::Canonical;
    for (payment, need, net, gap_day) in [
        ("365", "735000", "700000", 365),
        ("730", "770000", "735000", 730),
        ("open", "770000", "770000", 730),
    ] {
        let opening = need.parse::<u64>().unwrap() - 1;
        let doc = run(&format!(
            "--funds {opening} 0 43 10 1000 2 A:320:10:3200:{payment}"
        ));
        let cash = funding(&rows(&doc, "cases")[0]);
        let arm = cash.get("harvest").unwrap();
        assert_eq!(arm.get("required_cents"), Some(&Value::str(need)));
        assert_eq!(arm.get("required_if_netted_cents"), Some(&Value::str(net)));
        assert_eq!(
            arm.get("first_gap_at"),
            Some(&super::fixture::day(gap_day).to_value())
        );
        if payment == "730" {
            assert_eq!(cash.get("funded_choice"), Some(&Value::str("hold")));
        }
        if payment == "open" {
            assert_eq!(cash.get("funded_choice"), Some(&Value::Null));
            assert_eq!(arm.get("ending_cents"), Some(&Value::str("-1")));
        }
    }
    for invalid in [
        "1",
        "-1 0",
        "0 -1",
        "1.0 0",
        "18446744073709551616 0",
        "1 2 --funds 1 2",
    ] {
        assert!(
            parse(&args(&format!(
                "--mills --funds {invalid} 43 10 0 2 A:320:10:3200:1"
            )))
            .is_none()
        );
    }
}

#[test]
fn accelerating_a_buyers_old_principal_never_funds_the_owner() {
    let doc = run(
        "--funds 699999 0 43 10 1000 2 A:370:10:3200:61 B:320:10:3200:730 --full-cut --debtors P:1120000:160000:0:160000:0:1:A+B",
    );
    let row = &rows(doc.get("full_cut").unwrap(), "cases")[0];
    let first = row.get("first_harvest").unwrap();
    assert_eq!(amount(first, "additional_day0_cents"), 55650);
    for plan in [
        first,
        row.get("highest_pv").unwrap(),
        row.get("one_cent_below").unwrap().get("plan").unwrap(),
    ] {
        let funds = funding(plan);
        let cash = funds.get("harvest").unwrap();
        assert_eq!(cash.get("worst_gap_cents"), Some(&Value::str("1")));
        assert_eq!(funds.get("funded_choice"), Some(&Value::Null));
    }
    assert_eq!(
        funding(row.get("minimum_collection").unwrap()).get("funded_choice"),
        Some(&Value::str("hold"))
    );
}

#[test]
fn saved_terms_bind_the_rate_even_when_invoices_are_unchanged() {
    let sale = run("43 10 1000 2 A:320:10:3200:61");
    let mut bytes = encode(&sale).unwrap();
    bytes.push(b'\n');
    assert_eq!(
        super::check_terms(&bytes).unwrap(),
        *sale.get("terms").unwrap()
    );
    let changed = run("43 10 1001 2 A:320:10:3200:61");
    assert_eq!(
        amount(&rows(&sale, "cases")[0], "invoiced_cents"),
        amount(&rows(&changed, "cases")[0], "invoiced_cents")
    );
    assert_ne!(sale.get("terms"), changed.get("terms"));
    let edited = fforest_core::canonical::obj([
        ("inputs", changed.get("inputs").unwrap().clone()),
        ("terms", sale.get("terms").unwrap().clone()),
    ]);
    assert!(super::check_terms(&encode(&edited).unwrap()).is_err());
    assert!(super::check_terms(br#"{"inputs":{}}"#).is_err());
    assert!(super::check_terms(br#"{"terms":null}"#).is_err());
}

#[test]
fn the_cheapest_winning_mix_collects_before_both_annual_bills() {
    let base = "--funds 700100 100 43 10 1000 2 A:420:10:3200:730 B:320:10:3200:61 --full-cut --debtors P:3000000:960000:0:0:0:0:A+B";
    let original = run(base);
    let report = run(&format!("{base} --collectible 770000 0 P:960000"));
    for key in ["inputs", "terms", "cases", "receipt_pv"] {
        assert_eq!(original.get(key), report.get(key));
    }
    let cases = rows(report.get("full_cut").unwrap(), "cases");
    let ordinary = rows(original.get("full_cut").unwrap(), "cases");
    for (case, old) in cases.iter().zip(ordinary) {
        for key in [
            "minimum_collection",
            "highest_pv",
            "first_harvest",
            "one_cent_below",
        ] {
            assert_eq!(case.get(key), old.get(key));
        }
        assert!(old.get("funded_harvest").is_none());
    }
    let win = cases[0].get("funded_harvest").unwrap();
    assert_eq!(amount(win, "payment_cents"), 770000);
    let plan = win.get("plan").unwrap();
    assert_eq!(outcome(plan), "harvest");
    assert_eq!(amount(plan, "additional_day0_cents"), 0);
    assert_eq!(amount(&rows(plan, "mills")[1], "assigned_tonnes"), 234);
    let below = win.get("one_cent_below").unwrap();
    assert_eq!(amount(below, "budget_cents"), 769999);
    assert_eq!(below.get("plan"), Some(&Value::Null));
    // A alone pays on the second bill date. B alone pays before both.
    assert_eq!(
        amount(cases[1].get("funded_harvest").unwrap(), "payment_cents"),
        770000
    );
    assert_eq!(
        amount(cases[2].get("funded_harvest").unwrap(), "payment_cents"),
        840000
    );
    let short = run(&format!("{base} --collectible 770000 0 P:769999"));
    assert!(
        rows(short.get("full_cut").unwrap(), "cases")
            .iter()
            .all(|case| case.get("funded_harvest") == Some(&Value::Null))
    );
}

#[test]
fn a_funded_overlap_one_cent_below_is_not_a_harvest() {
    let report = run(
        "--funds 2000000 100 43 10 1000 2 A:370:10:3200:61 B:320:10:3200:730 --full-cut --debtors P:1120000:160000:0:0:0:0:A+B --collectible 770000 0 P:160000",
    );
    let cases = rows(report.get("full_cut").unwrap(), "cases");
    let win = cases[0].get("funded_harvest").unwrap();
    assert_eq!(amount(win, "payment_cents"), 55650);
    assert_eq!(win.get("plan"), cases[0].get("first_harvest"));
    assert_eq!(win.get("one_cent_below"), cases[0].get("one_cent_below"));
    assert_eq!(cases[1].get("funded_harvest"), Some(&Value::Null));
}

#[test]
fn collectible_principal_requires_one_open_snapshot_per_buyer() {
    let terms = "--mills --funds 700100 100 43 10 1000 2 A:420:10:3200:730 B:320:10:3200:61 --full-cut --debtors P:3000000:9:1:0:0:0:A Q:8:2:0:0:0:0:B --collectible 10 1";
    let good = format!("{terms} Q:2 P:9");
    assert!(parse(&args(&good)).is_some());
    for suffix in [
        "P:9",
        "P:9 P:9",
        "P:9 R:0",
        "P:10 Q:0",
        "P:1 Q:-1",
        "P:9 Q:2 Q:2",
    ] {
        assert!(parse(&args(&format!("{terms} {suffix}"))).is_none());
    }
    for bad in [
        good.replace("--funds 700100 100 ", ""),
        good.replace("--full-cut ", ""),
        good.replace(":9:1:0:0:0:A", ":9:1:0:1:1:A"),
        good.replace("10 1 Q", "-1 1 Q"),
    ] {
        assert!(parse(&args(&bad)).is_none());
    }
}

#[test]
fn a_complete_sale_can_be_ranked_when_the_receipt_winner_strands_timber() {
    let terms = "43 10 1000 2 A:370:10:3200:61 B:320:10:3200:730";
    let limits = "--debtors P:1120000:160000:0:160000:0:1:A+B";
    let doc = run(&format!("{terms} --full-cut {limits}"));
    let previous = run(&format!("{terms} --receipt-pv {limits}"));
    for key in ["inputs", "terms", "cases", "receipt_pv"] {
        assert_eq!(doc.get(key), previous.get(key));
    }
    let partial = &rows(doc.get("receipt_pv").unwrap(), "cases")[0];
    assert_eq!(amount(partial, "stranded_tonnes"), 457);
    assert_eq!(outcome(partial), "value_incomplete");
    let cases = rows(doc.get("full_cut").unwrap(), "cases");
    let now = cases[0].get("minimum_collection").unwrap();
    let best = cases[0].get("highest_pv").unwrap();
    assert_eq!(amount(now, "additional_day0_cents"), 0);
    assert_eq!(amount(now, "received_cents"), 960000);
    assert_eq!(outcome(now), "hold");
    assert_eq!(amount(best, "additional_day0_cents"), 160000);
    assert_eq!(amount(best, "received_cents"), 1120000);
    assert_eq!(outcome(best), "harvest");
    let first = cases[0].get("first_harvest").unwrap();
    let below = cases[0].get("one_cent_below").unwrap();
    let extra = amount(first, "additional_day0_cents");
    assert!((1..160000).contains(&extra));
    assert_eq!(amount(below, "budget_cents"), extra - 1);
    // Each additional tonne at A consumes 50 more cents than at B.
    let tonnes = amount(&rows(first, "mills")[0], "assigned_tonnes");
    assert_eq!(extra, 50 * tonnes);
    let prior = below.get("plan").unwrap();
    assert_eq!(
        amount(&rows(prior, "mills")[0], "assigned_tonnes"),
        tonnes - 1
    );
    assert_eq!(outcome(first), "harvest");
    assert_eq!(outcome(prior), "overlap");
    assert_eq!(cases[1].get("first_harvest"), Some(&Value::Null));
    assert_eq!(
        cases[2].get("first_harvest"),
        cases[2].get("minimum_collection")
    );
    assert_eq!(cases[2].get("one_cent_below"), Some(&Value::Null));
    let buyer = &rows(best, "buyers")[0];
    assert_eq!(amount(buyer, "moved_from_later_cents"), 160000);
    let payments = rows(buyer, "subsequent_collections");
    assert_eq!(payments.len(), 1);
    assert_eq!(amount(&payments[0], "day"), 61);
    assert_eq!(amount(&payments[0], "open_cents"), 0);
    assert_eq!(cases[1].get("status"), Some(&Value::str("feasible_now")));
    assert_eq!(
        cases[2].get("status"),
        Some(&Value::str("needs_prior_collection"))
    );
}

#[test]
fn a_cent_of_old_principal_can_complete_the_cut_but_a_holdback_cannot() {
    for (balance, status, extra) in [
        ("1:0:1:0:1", "needs_prior_collection", Some(1)),
        ("1:0:1:0:0", "feasible_now", Some(0)),
        ("1:1:1:1:0", "feasible_now", Some(0)),
        ("1:1:1:0:0", "buyer_limit", None),
        ("0:1:0:1:1", "buyer_limit", None),
    ] {
        let result = run(&format!(
            "43 10 0 2 A:320:10:3200:1 --full-cut --debtors P:960000:{balance}:A"
        ));
        let cases = rows(result.get("full_cut").unwrap(), "cases");
        assert_eq!(cases[0].get("status"), Some(&Value::str(status)));
        let plan = cases[0].get("minimum_collection").unwrap();
        assert_eq!(
            plan.get("additional_day0_cents").and_then(Value::as_int),
            extra
        );
        assert_eq!(cases[0].get("highest_pv"), Some(plan));
        assert_eq!(
            cases[1].get("status"),
            Some(&Value::str("physical_shortfall"))
        );
        assert_eq!(cases[1].get("minimum_collection"), Some(&Value::Null));
    }
}

#[test]
fn equal_present_value_prefers_less_collection_before_nominal_order() {
    let result = run(
        "43 10 1000 2 A:350:10:3200:426 B:320:10:3200:61 --full-cut --debtors P:1056000:96000:0:0:0:0:A+B",
    );
    let case = &rows(result.get("full_cut").unwrap(), "cases")[0];
    let best = case.get("highest_pv").unwrap();
    assert_eq!(amount(best, "additional_day0_cents"), 0);
    assert_eq!(amount(&rows(best, "mills")[1], "assigned_tonnes"), 3200);
}

#[test]
fn principal_cannot_release_a_held_cent_or_be_collected_twice() {
    for (prior, missing, residual, status) in [
        ("600:1:600:1:1", 601, 1, "buyer_limit"),
        ("600:1:600:0:0", 1, 1, "buyer_limit"),
        ("600:1:300:1:0", 300, 0, "needs_prior_collection"),
        ("600:1:600:1:0", 0, 0, "feasible_now"),
    ] {
        let doc = run(&format!(
            "43 10 1000 2 A:320:10:3200:1 --full-cut --debtors P:960000:{prior}:A"
        ));
        for section in [&doc, doc.get("receipt_pv").unwrap()] {
            let cases = rows(section, "cases");
            let buyer = &rows(cases[0].get("exposure").unwrap(), "buyers")[0];
            assert_eq!(amount(buyer, "original_shortfall_cents"), missing);
            assert_eq!(amount(buyer, "shortfall_after_principal_cents"), residual);
            assert_eq!(
                buyer.get("prior_collection_can_restore"),
                Some(&Value::Bool(residual == 0))
            );
            let mill = &rows(&cases[0], "mills")[0];
            assert_eq!(amount(mill, "available_tonnes"), 3200);
            assert_eq!(amount(mill, "assigned_tonnes"), (960000 - missing) / 300);
            assert_eq!(amount(&rows(&cases[1], "mills")[0], "available_tonnes"), 0);
        }
        let whole = &rows(doc.get("full_cut").unwrap(), "cases")[0];
        assert_eq!(whole.get("status"), Some(&Value::str(status)));
    }
    let idle = run("0 10 0 2 A:320:10:3200:1 --debtors P:960000:0:0:0:0:0:A");
    let mill = &rows(&rows(&idle, "cases")[0], "mills")[0];
    assert_eq!(amount(mill, "available_tonnes"), 3200);
    assert_eq!(amount(mill, "assigned_tonnes"), 0);
}

#[test]
fn a_shared_limit_can_bind_while_both_mills_are_open() {
    let offers = "43 10 0 2 A:370:10:1600:61 B:400:50:1600:61 C:200:25:1600:61";
    for (day, cents, preferred) in [
        (0, 1_040_000, "harvest"),
        (1, 800_000, "hold"),
        (61, 800_000, "hold"),
    ] {
        let result = run(&format!(
            "{offers} --debtors P:1040000:400000:80000:400000:80000:{day}:A+B Q:240000:0:0:0:0:0:C"
        ));
        let cases = rows(&result, "cases");
        assert_eq!(cases.len(), 4);
        let case = &cases[0];
        assert_eq!(amount(case, "received_cents"), cents);
        assert_eq!(amount(case, "shipped_tonnes"), 3200);
        assert_eq!(outcome(case), preferred);
        let p = &rows(case.get("exposure").unwrap(), "buyers")[0];
        assert_eq!(
            amount(p, "original_shortfall_cents"),
            if day == 0 { 0 } else { 480_000 }
        );
        assert_eq!(amount(p, "room_after_delivery_cents"), 0);
        assert_eq!(
            amount(
                rows(p, "subsequent_collections").last().unwrap(),
                "open_cents"
            ),
            0
        );
        for c in &cases[1..] {
            let closed = c.get("closed").unwrap();
            let mill = rows(c, "mills")
                .iter()
                .find(|m| m.get("mill") == Some(closed))
                .unwrap();
            assert_eq!(amount(mill, "assigned_tonnes"), 0);
        }
    }
}

#[test]
fn buyer_limits_keep_orders_ties_unpaid_balances_and_stranding_explicit() {
    let a = run("43 10 0 2 A:320:10:3200:open B:400:50:3200:61 --debtors P:300:0:0:0:0:0:A+B");
    let b = run("43 10 0 2 B:400:50:3200:61 A:320:10:3200:open --debtors P:300:0:0:0:0:0:B+A");
    assert_eq!(encode(&a).unwrap(), encode(&b).unwrap());
    let case = &rows(&a, "cases")[0];
    assert_eq!(amount(&rows(case, "mills")[0], "assigned_tonnes"), 1);
    assert_eq!(amount(case, "open_cents"), 300);
    assert_eq!(amount(case, "received_cents"), 0);
    assert_eq!(amount(case, "stranded_tonnes"), 3199);
    let exhausted = run("43 10 0 2 A:320:10:3200:61 --debtors P:299:0:0:0:0:0:A");
    assert_eq!(amount(&rows(&exhausted, "cases")[0], "shipped_tonnes"), 0);
    let zero = run("0 10 0 2 A:320:10:3200:61 --debtors P:1000000:0:0:0:0:0:A");
    assert_eq!(amount(&rows(&zero, "cases")[0], "shipped_tonnes"), 0);
}

#[test]
fn debtor_map_must_cover_each_mill_once_with_supported_balances() {
    for limits in [
        "",
        "P:100:0:0:0:0:0:A",
        "P:100:0:0:0:0:0:A+C",
        "P:100:0:0:0:0:0:A+A+B",
        "P:100:0:0:0:0:0:A+B Q:100:0:0:0:0:0:B",
        "P:100:0:0:0:0:0:A P:100:0:0:0:0:0:B",
        "P:100:1:0:2:0:0:A+B",
        "P:100:1:0:0:1:0:A+B",
        "P:100:1:0:0:0:731:A+B",
        "P:100:100:1:1:0:1:A+B",
        "P:18446744073709551616:0:0:0:0:0:A+B",
    ] {
        let command = format!("--mills 1 10 0 1 A:2:1:1:1 B:2:1:1:1 --debtors {limits}");
        assert!(parse(&args(&command)).is_none(), "{command}");
    }
    assert!(parse(&args("--mills 1 10 0 1 A:2:1:1:1 B:2:1:1:1 C:2:1:1:1 D:2:1:1:1 --debtors P:100:0:0:0:0:0:A+B+C+D")).is_none());
}

#[test]
fn nearby_lower_bid_wins_and_each_missing_buyer_restarts_the_same_cut() {
    let report = run("43 10 0 2 A:370:10:1600:61 B:400:50:1600:61 C:200:25:1600:61");
    let cases = rows(&report, "cases");
    assert_eq!(cases.len(), 4);
    let comparison = cases[0].get("comparison").unwrap();
    assert_eq!(
        rows(comparison, "sales")[0].get("mill"),
        Some(&Value::str("A"))
    );
    for (case, (paid, winner)) in cases.iter().zip([
        (1040000, "harvest"),
        (720000, "hold"),
        (800000, "hold"),
        (1040000, "harvest"),
    ]) {
        assert_eq!(amount(case, "received_cents"), paid);
        assert_eq!(amount(case, "shipped_tonnes"), 3200);
        assert_eq!(amount(case, "lost_receipts_cents"), 1040000 - paid);
        assert_eq!(
            case.get("ranking_reversal"),
            Some(&Value::Bool(winner == "hold"))
        );
        assert_eq!(outcome(case), winner);
        assert_eq!(
            case.get("comparison").unwrap().get("hold"),
            comparison.get("hold")
        );
    }
}

#[test]
fn one_lot_can_supply_two_buyers_and_open_debt_is_not_cash() {
    let report = run("43 10 1000 2 A:370:10:1000:61 B:400:50:1500:open C:200:25:1000:61");
    let cases = rows(&report, "cases");
    let base = &cases[0];
    let sales = rows(base.get("comparison").unwrap(), "sales");
    assert_eq!(sales.len(), 4);
    assert_eq!(sales[0].get("origin"), sales[1].get("origin"));
    assert_ne!(sales[0].get("route"), sales[1].get("route"));
    assert_eq!(
        sales
            .iter()
            .map(|s| amount(s, "tonnes"))
            .collect::<Vec<_>>(),
        [1000, 600, 900, 700]
    );
    assert_eq!(amount(base, "received_cents"), 455000);
    assert_eq!(amount(base, "open_cents"), 450000);
    assert_eq!(outcome(base), "value_incomplete");
    assert_eq!(amount(&cases[2], "stranded_tonnes"), 1200);
    assert_eq!(amount(&cases[2], "open_cents"), 0);
    assert_eq!(
        cases[2]
            .get("comparison")
            .unwrap()
            .get("guarded_difference_cents"),
        Some(&Value::Null)
    );
}

#[test]
fn tied_netbacks_use_name_and_changing_payment_day_only_changes_value() {
    let a = run("43 10 1000 2 B:400:50:3200:61 A:320:10:3200:61");
    let b = run("43 10 1000 2 A:320:10:3200:61 B:400:50:3200:61");
    let c = run("43 10 1000 2 A:320:10:3200:730 B:400:50:3200:61");
    assert_eq!(encode(&a).unwrap(), encode(&b).unwrap());
    assert_ne!(a.get("terms"), c.get("terms"));
    let first = &rows(&a, "cases")[0];
    let late = &rows(&c, "cases")[0];
    assert_eq!(amount(&rows(first, "mills")[0], "assigned_tonnes"), 3200);
    for k in ["allocation", "custody", "received_cents"] {
        assert_eq!(first.get(k), late.get(k));
    }
    assert_ne!(
        first
            .get("comparison")
            .unwrap()
            .get("operating_difference_cents"),
        late.get("comparison")
            .unwrap()
            .get("operating_difference_cents")
    );
    let legacy = compare(parse(&args("--schedule 300 1000 61 61")).unwrap()).unwrap();
    for k in [
        "guarded_difference_cents",
        "operating_difference_cents",
        "outcome",
    ] {
        assert_eq!(first.get("comparison").unwrap().get(k), legacy.get(k));
    }
}

#[test]
fn dated_choice_changes_the_guarded_decision_without_closing_a_mill() {
    let input = "43 10 1000 2 A:320:10:3200:730 B:400:50:3200:61";
    let original = run(input);
    let both = run(&format!("{input} --receipt-pv"));
    for key in ["scope", "terms", "inputs", "cases"] {
        assert_eq!(original.get(key), both.get(key));
    }
    let nominal = &rows(&both, "cases")[0];
    let cases = rows(both.get("receipt_pv").unwrap(), "cases");
    let early = &cases[0];
    assert_eq!(outcome(nominal), "hold");
    assert_eq!(outcome(early), "harvest");
    assert_eq!(amount(&rows(early, "mills")[1], "assigned_tonnes"), 3200);
    assert_eq!(amount(early, "received_cents"), 960000);
    let gain = early.get("receipt_gain_cents").unwrap();
    assert_eq!(
        (amount(gain, "lower"), amount(gain, "upper")),
        (151441, 151442)
    );
    assert_eq!(outcome(&cases[1]), "harvest");
    assert_eq!(outcome(&cases[2]), "hold");
    for c in &cases[1..] {
        assert_eq!(amount(c.get("receipt_gain_cents").unwrap(), "upper"), 0);
    }
    assert_eq!(cases[2].get("ranking_reversal"), Some(&Value::Bool(true)));
    assert_eq!(
        both,
        run("43 10 1000 2 B:400:50:3200:61 A:320:10:3200:730 --receipt-pv")
    );
}

#[test]
fn receipt_order_uses_unrounded_values_and_proves_annual_ties() {
    for (rate, bids, first) in [
        // Both per-tonne values display as 300 cents.
        (1, "A:320:10:3200:730 B:320:10:3200:1", 0),
        (0, "A:320:10:3200:730 B:320:10:3200:1", 3200),
        // 330 cents paid a year later is worth exactly 300 at 10%.
        (1000, "A:350:10:3200:426 B:320:10:3200:61", 3200),
        (1000, "A:349:10:3200:426 B:320:10:3200:61", 0),
    ] {
        let result = run(&format!("43 10 {rate} 2 {bids} --receipt-pv"));
        let best = &rows(result.get("receipt_pv").unwrap(), "cases")[0];
        assert_eq!(amount(&rows(best, "mills")[0], "assigned_tonnes"), first);
    }
}

#[test]
fn dated_bids_still_consume_nominal_room_before_any_same_day_receipt() {
    for (day, expected) in [(0, 3200), (1, 3199)] {
        let s = format!(
            "43 10 1000 2 A:320:10:3200:730 B:320:10:3200:1 --receipt-pv --debtors P:960000:1:0:1:0:{day}:A+B"
        );
        let result = run(&s);
        let best = &rows(result.get("receipt_pv").unwrap(), "cases")[0];
        assert_eq!(amount(&rows(best, "mills")[1], "assigned_tonnes"), expected);
        assert_eq!(amount(best, "invoiced_cents"), expected * 300);
        let buyer = &rows(best.get("exposure").unwrap(), "buyers")[0];
        assert_eq!(amount(buyer, "new_invoice_cents"), expected * 300);
        assert_eq!(amount(best, "stranded_tonnes"), 3200 - expected);
        if day == 1 {
            assert_eq!(outcome(best), "value_incomplete");
            assert_eq!(amount(buyer, "room_after_delivery_cents"), 299);
        }
    }
}

#[test]
fn credit_shortfall_uses_the_preferred_mill_before_restricting_deliveries() {
    let report = run(
        "43 10 1000 2 A:360:10:3200:730 B:320:10:3200:61 --receipt-pv --debtors P:1088000:0:0:0:0:0:A Q:300000:0:0:0:0:0:B",
    );
    let nominal = &rows(&report, "cases")[0];
    let best = &rows(report.get("receipt_pv").unwrap(), "cases")[0];
    let prior = &rows(nominal.get("exposure").unwrap(), "buyers")[1];
    let current = &rows(best.get("exposure").unwrap(), "buyers")[1];
    assert_eq!(amount(prior, "original_invoice_cents"), 0);
    assert_eq!(amount(current, "original_invoice_cents"), 960000);
    assert_eq!(amount(current, "original_shortfall_cents"), 660000);
    assert_eq!(amount(current, "new_invoice_cents"), 300000);
    let mills = rows(best, "mills");
    assert_eq!(amount(&mills[0], "assigned_tonnes"), 2200);
    assert_eq!(amount(&mills[1], "assigned_tonnes"), 1000);
    assert_eq!(amount(&mills[1], "available_tonnes"), 3200);
}

#[test]
fn dated_bids_require_payment_dates_and_unambiguous_options() {
    for s in [
        "A:320:10:20:1 --full-cut",
        "A:320:10:20:open --full-cut --debtors P:960000:1:0:1:0:0:A",
        "A:320:10:20:1 --receipt-pv --full-cut --debtors P:960000:1:0:1:0:0:A",
        "A:320:10:20:open --receipt-pv",
        "--receipt-pv",
        "A:320:10:20:1 --receipt-pv --receipt-pv",
        "A:320:10:20:1 --receipt-pv --capture 1 70000 910000 250 1",
        "A:320:10:20:1 --debtors P:960000:1:0:1:0:0:A --receipt-pv",
    ] {
        assert!(parse(&args(&format!("--mills 43 10 1000 2 {s}"))).is_none());
    }
}

#[test]
fn fleet_bound_applies_once_and_a_closure_can_strand_the_whole_cut() {
    for (trucks, queue, sent) in [(43, 10, 3200), (43, 11, 2150), (0, 10, 0)] {
        let report = run(&format!(
            "{trucks} {queue} 0 1 A:301:1:1600:1 B:300:1:1600:1"
        ));
        let case = &rows(&report, "cases")[0];
        assert_eq!(amount(case, "shipped_tonnes"), sent);
        assert_eq!(amount(case, "stranded_tonnes"), 3200 - sent);
    }
    let report = run("43 10 0 2 A:100:5:3200:61");
    let closed = &rows(&report, "cases")[1];
    assert_eq!(amount(closed, "stranded_tonnes"), 3200);
    assert_eq!(outcome(closed), "value_incomplete");
}

#[test]
fn no_payment_is_invented_for_zero_netback_and_losses_do_not_ship() {
    let report = run("43 10 0 2 A:20:10:500:61 B:19:10:3200:1 C:400:10:0:1");
    let case = &rows(&report, "cases")[0];
    assert_eq!(amount(case, "shipped_tonnes"), 500);
    assert_eq!(amount(case, "received_cents"), 0);
    assert_eq!(
        rows(case.get("comparison").unwrap(), "sales")[0].get("paid_at"),
        Some(&Value::Null)
    );
}

#[test]
fn capture_charges_once_and_only_delivered_sales_pass_on_freight() {
    let args = "43 10 0 2 A:370:10:1600:61 B:400:50:1600:61 C:200:25:1600:61";
    let original = run(args);
    let repriced = run(&format!("{args} --capture 1 70000 910000 250 1"));
    assert_eq!(original.get("terms"), repriced.get("terms"));
    for ((case, old), gain) in rows(&repriced, "cases")
        .iter()
        .zip(rows(&original, "cases"))
        .zip([96000, 120000, 56000, 96000])
    {
        for (key, value) in old.as_object().unwrap() {
            assert_eq!(case.get(key), Some(value));
        }
        let capture = case.get("capture").unwrap();
        assert_eq!(amount(capture, "total_surplus_cents"), gain);
        for (form, price) in [("lump_sum", 910000), ("pay_as_cut", 800000)] {
            let fixed = capture.get(form).unwrap();
            assert_eq!(
                amount(fixed.get("baseline").unwrap(), "received_cents"),
                price
            );
            assert_eq!(fixed.get("baseline"), fixed.get("alternative"));
            assert_eq!(amount(fixed, "owner_cash_change_cents"), 0);
            assert_eq!(amount(fixed, "buyer_allocation_cents"), gain);
            assert_eq!(amount(fixed, "net_change_cents"), 0);
        }
        let owner = capture.get("delivered").unwrap();
        assert_eq!(amount(owner, "buyer_allocation_cents"), 0);
        assert_eq!(amount(owner, "owner_cash_change_cents"), gain);
        assert_eq!(amount(owner, "net_change_cents"), gain - 70000);
        assert_eq!(
            amount(owner.get("net_change_pv_cents").unwrap(), "lower"),
            gain - 70000
        );
    }
}

#[test]
fn capture_splits_actual_cash_from_open_principal_and_stranded_wood() {
    let report = run(
        "43 10 0 2 A:370:10:1000:61 B:400:50:1500:open C:200:25:1000:61 --capture 1 30000 910000 250 open",
    );
    let cases = rows(&report, "cases");
    let base = cases[0].get("capture").unwrap();
    assert_eq!(rows(base, "loads").len(), 4);
    let owner = base.get("delivered").unwrap();
    assert_eq!(amount(owner, "owner_allocation_cents"), 102500);
    assert_eq!(amount(owner, "owner_cash_change_cents"), 27500);
    assert_eq!(amount(owner, "net_change_cents"), -2500);
    assert_eq!(
        amount(owner.get("alternative").unwrap(), "open_cents"),
        525000
    );
    let without_b = cases[2].get("capture").unwrap();
    assert_eq!(amount(without_b, "total_surplus_cents"), 35000);
    assert_eq!(
        amount(without_b.get("delivered").unwrap(), "net_change_cents"),
        5000
    );
    let fixed = without_b
        .get("pay_as_cut")
        .unwrap()
        .get("baseline")
        .unwrap();
    assert_eq!(amount(fixed, "open_cents"), 800000);
    assert!(rows(fixed, "receipts").is_empty());
}

#[test]
fn capture_discounts_payments_after_zero_margin_and_binds_only_changed_inputs() {
    let args = "43 10 1000 2 A:20:10:3200:730 --capture 1";
    let result = run(&format!("{args} 30000 910000 250 61"));
    let changed = run(&format!("{args} 30001 910000 250 61"));
    let before = rows(&result, "cases")[0].get("capture").unwrap();
    let after = rows(&changed, "cases")[0].get("capture").unwrap();
    assert_eq!(before.get("physical"), after.get("physical"));
    assert_eq!(before.get("pay_as_cut"), after.get("pay_as_cut"));
    let delivered = before.get("delivered").unwrap();
    assert_ne!(
        delivered.get("capture_report"),
        after.get("delivered").unwrap().get("capture_report")
    );
    assert_eq!(amount(delivered, "net_change_cents"), 2000);
    let pv = delivered.get("net_change_pv_cents").unwrap();
    assert_eq!(amount(pv, "lower"), -3554);
    assert_eq!(amount(pv, "upper"), -3553);
    let closed = rows(&result, "cases")[1].get("capture").unwrap();
    assert_eq!(amount(closed, "total_surplus_cents"), 0);
    assert_eq!(
        amount(closed.get("delivered").unwrap(), "net_change_cents"),
        -30000
    );
}

#[test]
fn capture_rejects_missing_costs_and_non_improvements() {
    for suffix in [
        "",
        "0 1 1 1 1",
        "2 1 1 1 1",
        "3 1 1 1 1",
        "1 -1 1 1 1",
        "1 1 0 1 1",
        "1 1 1 0 1",
        "1 1 1 1 0",
        "1 1 1 1 731",
        "1 1 1 1 1 extra",
    ] {
        assert!(
            parse(&args(&format!(
                "--mills 1 10 0 2 A:100:1:1:1 --capture {suffix}"
            )))
            .is_none()
        );
    }
}

#[test]
fn malformed_or_ambiguous_bids_are_refused() {
    for offers in [
        "",
        "A:1:1:1:1 A:1:2:3:4",
        "A:2:1:1",
        "A:2:1:1:1:1",
        "A:0:1:2:open",
        "A:2:0:1:1",
        "A:1:2:-1:1",
        "A:2:1:1:0",
        "A:2:1:1:731",
        "landing:2:1:1:1",
        "A:1:1:1:1 B:1:1:1:1 C:1:1:1:1 D:1:1:1:1 E:1:1:1:1 F:1:1:1:1",
    ] {
        assert!(parse(&args(&format!("--mills 1 10 0 1 {offers}"))).is_none());
    }
    for shift in ["1 10 10001 1", "1 10 0 0", "-1 10 0 1", "1 -1 0 1"] {
        assert!(parse(&args(&format!("--mills {shift} A:2:1:1:1"))).is_none());
    }
}
