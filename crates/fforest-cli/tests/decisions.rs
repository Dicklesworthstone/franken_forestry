//! Public Sim examples through the same Cargo commands as the README.
//! Each invocation starts a fresh process. Cargo handles custom build directories.
mod support;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_runtime::{SubprocessOutput, run_subprocess_with_env};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use support::TestDir;

const TERMS: &str = "examples/forest_stand/stock_terms.json";
const OBSERVED: &str = "examples/forest_stand/settlements.json";

fn run(example: &str, args: &[&str]) -> SubprocessOutput {
    let argv = [
        "run",
        "-j",
        "2",
        "--locked",
        "--offline",
        "-q",
        "-p",
        "fforest-cli",
        "--example",
        example,
        "--",
    ]
    .into_iter()
    .chain(args.iter().copied())
    .map(str::to_owned)
    .collect::<Vec<_>>();
    // Only the cruise creation step appends evidence. The supplied Sim
    // clock and storage marker make no claim about the host filesystem.
    let marker = "ee".repeat(32);
    let append = args.contains(&"--posterior-pair");
    run_subprocess_with_env(
        Path::new(env!("CARGO")),
        &argv,
        Some(Path::new(env!("CARGO_MANIFEST_DIR"))),
        &[
            ("FFOREST_PRINCIPAL", None),
            ("FFOREST_WORLD", None),
            ("FFOREST_CARDS", None),
            (
                "FFOREST_STORAGE_EVIDENCE",
                append.then_some(marker.as_str()),
            ),
            (
                "FFOREST_LEDGER_CLOCK_US",
                append.then_some("1767225601000000"),
            ),
        ],
    )
    .expect("launch the documented Cargo command")
}

fn read(example: &str, args: &[&str]) -> Value {
    let result = run(example, args);
    assert_eq!(
        result.exit_code,
        Some(0),
        "{example} {args:?}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    canonical::decode(result.stdout.strip_suffix(b"\n").unwrap_or(&result.stdout))
        .unwrap_or_else(|e| panic!("{example} {args:?} did not return canonical JSON: {e}"))
}

fn field<'a>(doc: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(doc, |v, key| {
        v.get(key)
            .unwrap_or_else(|| panic!("missing {key} in {path}"))
    })
}

fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut result = BTreeMap::new();
    for entry in fs::read_dir(dir).unwrap() {
        let p = entry.unwrap().path();
        if p.is_dir() {
            result.extend(snapshot(&p));
        } else {
            result.insert(p.clone(), fs::read(p).unwrap());
        }
    }
    result
}

#[test]
fn settlements_reverse_the_treatment_and_fund_the_crew() {
    let scratch = TestDir::new("crew");
    let root = scratch.path().join("stand");
    let store = root.to_str().unwrap();
    read("forest_stand", &[store]);
    let saved = snapshot(&root);
    let price = |observations, opening| {
        [
            "--value",
            store,
            TERMS,
            "--settlement-feedback",
            observations,
            opening,
        ]
    };

    // Two records with the same job id must not count twice.
    let conflict = scratch.path().join("duplicate.json");
    fs::write(
        &conflict,
        include_str!("../examples/forest_stand/settlements.json").replace("crew-2", "crew-1"),
    )
    .unwrap();
    let refused = run("forest_stand", &price(conflict.to_str().unwrap(), "6000"));
    assert_eq!(refused.exit_code, Some(1));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("duplicate settlement id"));
    assert!(refused.stdout.is_empty());
    assert_eq!(snapshot(&root), saved);

    for (opening, gap) in [("5999", "1"), ("6000", "0")] {
        let result = read("forest_stand", &price(OBSERVED, opening));
        assert_eq!(field(&result, "before_cents"), &Value::str("-7079"));
        assert_eq!(field(&result, "after_cents"), &Value::str("4662"));
        assert_eq!(field(&result, "leader_before"), &Value::str("b"));
        assert_eq!(field(&result, "leader_after"), &Value::str("a"));
        assert_eq!(
            field(&result, "updated_terms.terminal_stock"),
            field(&result, "original_terms.terminal_stock")
        );
        assert_eq!(
            field(&result, "repriced.cash_reserve.a.shortfall_cents"),
            &Value::str(gap)
        );
        assert_eq!(
            field(&result, "repriced.cash_reserve.a.required_cents"),
            &Value::str("6000")
        );
        assert_eq!(
            field(&result, "baseline.cash_reserve.a.required_cents"),
            &Value::str("8000")
        );
    }
    assert_eq!(snapshot(&root), saved);
}

#[test]
fn shared_capacity_changes_the_selected_stands() {
    let scratch = TestDir::new("property");
    let root = scratch.path().join("property");
    let store = root.to_str().unwrap();
    read("forest_stand", &[store, "--two-stands"]);
    let names = canonical::decode(&fs::read(root.join("example.json")).unwrap()).unwrap();
    let thin = field(&names, "regime").as_str().unwrap();
    let hold = field(&names, "unthinned.regime").as_str().unwrap();
    let saved = snapshot(&root);
    let file = scratch.path().join("offers.json");
    let mut prices = canonical::decode(
        include_bytes!("../examples/forest_stand/stock_terms.json").trim_ascii_end(),
    )
    .unwrap();
    let Value::Object(ref mut terms) = prices else {
        unreachable!()
    };
    let Value::Object(quotes) = &mut terms
        .iter_mut()
        .find(|(key, _)| key == "cents_per_ccf")
        .unwrap()
        .1
    else {
        unreachable!()
    };
    for (_, quote) in quotes {
        *quote = Value::Int(quote.as_int().unwrap() * 2);
    }
    fs::write(&file, canonical::encode(&prices).unwrap()).unwrap();
    let args = |lo, hi| {
        [
            "--compare-ownership",
            store,
            file.to_str().unwrap(),
            "2y",
            thin,
            hold,
            "--capacity-range-ft3",
            lo,
            hi,
        ]
    };
    let refusal = run("forest_stand", &args("1000", "0"));
    assert_eq!(refusal.exit_code, Some(1));
    assert!(refusal.stdout.is_empty());
    let result = read("forest_stand", &args("0", "1000"));
    let bands = field(&result, "capacity_range").as_array().unwrap();
    assert_eq!(bands.len(), 4);
    for (band, (lo, hi, pv, expected)) in bands.iter().zip([
        (0, 216, "121416", [hold, hold]),
        (217, 665, "129591", [thin, hold]),
        (666, 881, "164306", [hold, thin]),
        (882, 1000, "172481", [thin, thin]),
    ]) {
        assert_eq!(u64::from_value(field(band, "first_ft3")).unwrap(), lo);
        assert_eq!(u64::from_value(field(band, "last_ft3")).unwrap(), hi);
        assert_eq!(field(band, "pv_cents"), &Value::str(pv));
        let rows = field(band, "assignments").as_array().unwrap();
        assert_eq!(rows.len(), 2);
        for ((row, regime), stand) in rows.iter().zip(expected).zip(["S1", "S2"]) {
            assert_eq!(field(row, "stand").as_str(), Some(stand));
            assert_eq!(field(row, "regime").as_str(), Some(regime));
        }
    }
    // One cent decides whether to thin S1. Both prescriptions meet
    // the physical cap. The terminal value cannot pay the opening bill.
    let budget = scratch.path().join("budget.json");
    let mut command = args("0", "1000")[..6].to_vec();
    command.extend([
        "--annual-cap-ft3",
        "300",
        "--property-funding",
        budget.to_str().unwrap(),
    ]);
    let funding = include_str!("../examples/forest_stand/funding.json");
    for (opening, pv, allowed) in [("1879", "121416", false), ("1880", "129591", true)] {
        fs::write(&budget, funding.replace("2000", opening)).unwrap();
        let v = read("forest_stand", &command);
        assert_eq!(
            field(&v, "physical_plan_cash.funded").as_bool(),
            Some(allowed)
        );
        assert_eq!(
            field(&v, "harvest_plan.selected.pv_cents").as_str(),
            Some("129591")
        );
        assert_eq!(
            field(&v, "funded_harvest.plan.selected.pv_cents").as_str(),
            Some(pv)
        );
        assert_eq!(
            field(&v, "funded_harvest.cash.funded").as_bool(),
            Some(true)
        );
    }
    for invalid in [
        funding.replace("USD@v0", "EUR@v0"),
        funding.replace("2000", "-1"),
        funding.replace("Sim property", "per acre"),
    ] {
        fs::write(&budget, invalid).unwrap();
        let refused = run("forest_stand", &command);
        assert_eq!(refused.exit_code, Some(1));
        assert!(refused.stdout.is_empty());
    }
    assert_eq!(snapshot(&root), saved);
}

#[test]
fn buyer_collection_must_precede_the_load() {
    let args = |buyer| {
        [
            "--mills",
            "43",
            "10",
            "0",
            "2",
            "A:370:10:1600:61",
            "B:400:50:1600:61",
            "C:200:25:1600:61",
            "--debtors",
            buyer,
            "Q:240000:0:0:0:0:0:C",
        ]
    };
    let bad = run("episode_value", &args("P:1040000:480000:0:480001:0:0:A+B"));
    assert_eq!(bad.exit_code, Some(2));
    assert!(bad.stdout.is_empty());
    for (buyer, cents, split, choice) in [
        (
            "P:1040000:480000:0:0:0:0:A+B",
            800000,
            [1600, 0, 1600],
            "hold",
        ),
        (
            "P:1040000:480000:0:480000:0:0:A+B",
            1040000,
            [1600, 1600, 0],
            "harvest",
        ),
        (
            "P:1040000:480000:0:480000:0:1:A+B",
            800000,
            [1600, 0, 1600],
            "hold",
        ),
    ] {
        let report = read("episode_value", &args(buyer));
        let cases = field(&report, "cases").as_array().unwrap();
        assert_eq!(cases.len(), 4);
        let all = &cases[0];
        assert_eq!(field(all, "closed"), &Value::Null);
        assert_eq!(
            field(all, "received_cents").as_int(),
            Some(cents),
            "{buyer}"
        );
        assert_eq!(
            field(all, "comparison.outcome").as_str(),
            Some(choice),
            "{buyer}"
        );
        assert_eq!(
            field(all, "mills")
                .as_array()
                .unwrap()
                .iter()
                .map(|m| field(m, "assigned_tonnes").as_int().unwrap())
                .collect::<Vec<_>>(),
            split
        );
        for case in cases {
            let delivered: i128 = field(case, "mills")
                .as_array()
                .unwrap()
                .iter()
                .map(|m| field(m, "assigned_tonnes").as_int().unwrap())
                .sum();
            assert_eq!(
                delivered + field(case, "stranded_tonnes").as_int().unwrap(),
                3200
            );
        }
    }
}

#[test]
fn survey_decision_respects_the_worst_case_budget() {
    let scratch = TestDir::new("survey");
    let root = scratch.path().join("posterior");
    let store = root.to_str().unwrap();
    read(
        "forest_stand",
        &[store, "--posterior-pair", "--with-regimes", "--stocked"],
    );
    let names = canonical::decode(&fs::read(root.join("regimes.json")).unwrap()).unwrap();
    let quotes = scratch.path().join("survey.json");
    fs::write(&quotes,br#"{"annual_carry_cents_per_acre":100,"cents_per_ccf":{"ChipNSaw":2800,"Sawlog":6500},"obligation_cents_per_acre":0,"plant_cents_per_tree":0,"rate_bps":500,"terminal_stock":{"cents_per_ccf":{"ChipNSaw":3300,"Sawlog":6100},"non_timber_cents_per_acre":0},"thin_cents_per_acre":0}"#).unwrap();
    let before = snapshot(&root);
    let args = |budget| {
        [
            "--compare-posterior",
            store,
            quotes.to_str().unwrap(),
            "--stand",
            "S1",
            "2y",
            field(&names, "harvest").as_str().unwrap(),
            field(&names, "hold").as_str().unwrap(),
            "--check-budget",
            budget,
            "--check-volume",
            "Sawlog",
            "1000",
            "950000",
            "700000",
            "100",
            "--check-volume",
            "Sawlog",
            "1000",
            "1000000",
            "1000000",
            "1600",
        ]
    };
    for (budget, best) in [("1700", "one_then_two_if_positive"), ("1699", "two")] {
        let result = read("forest_stand", &args(budget));
        let plan = field(&result, "comparison.volume_plan");
        assert_eq!(
            field(plan, "best_policies"),
            &Value::Array(vec![Value::str(best)])
        );
        if budget == "1700" {
            let selected = field(plan, "policies")
                .as_array()
                .unwrap()
                .iter()
                .find(|p| field(p, "policy").as_str() == Some(best))
                .unwrap();
            assert_eq!(field(selected, "maximum_fee_cents"), &Value::str("1700"));
            assert_eq!(field(selected, "expected_fee_cents"), &Value::str("1100"));
            let outcomes = field(selected, "outcomes").as_array().unwrap();
            assert_eq!(outcomes.len(), 3);
            assert_eq!(field(&outcomes[2], "two"), &Value::Null);
            assert_eq!(field(&outcomes[2], "decision.choice"), &Value::str("b"));
        }
    }
    assert_eq!(snapshot(&root), before);
}
