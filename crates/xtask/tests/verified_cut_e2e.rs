//! ff-wp-07-i05.41. Reconcile the actual Sim accounting exports and check every
//! fallback assignment. FA builds separately in a disposable directory.
#![forbid(unsafe_code)]

use std::path::Path;
use std::process::{Command, Stdio};
use xtask::p8::{self, Value};

#[test]
#[ignore = "fetches and compiles the pinned FA verifier and reference programs"]
fn verified_cash_covers_the_repriced_shift() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new("python3")
        .args(["-BI", "e2e/check_verified_cut.py"])
        .current_dir(root)
        .stderr(Stdio::inherit())
        .output()
        .expect("run the archived handoffs");
    let log = String::from_utf8(output.stdout).expect("UTF-8 case results");
    print!("{log}");
    assert!(output.status.success(), "native replay {}", output.status);
    let mut results = Vec::new();
    for line in log.lines() {
        if let Some(start) = line.find('{') {
            let value = p8::parse_lenient(&line.as_bytes()[start..]).expect("case JSON");
            let plans = value.get("fallbacks").and_then(Value::as_array).unwrap();
            let mills: &[&str] = if line.starts_with("REPRICE joint ") {
                &["A", "B", "C"]
            } else {
                &["A", "B"]
            };
            assert_eq!(plans.len(), mills.len() + 1);
            for (i, plan) in plans.iter().enumerate() {
                let loads = plan.as_object().unwrap();
                assert_eq!(loads.len(), mills.len());
                let tonnes: i128 = mills
                    .iter()
                    .map(|&mill| loads[mill].as_int().unwrap())
                    .sum();
                assert_eq!(tonnes, 3200);
                if i > 0 {
                    assert_eq!(loads[mills[i - 1]], Value::Int(0));
                }
            }
            results.push(value);
        }
    }
    assert_eq!(results.len(), 6);
    assert_eq!(log.matches("REPRICE REFUSED ").count(), 6);
    // Only the bid changed. When A closes, B alone must accept all 3,200
    // tonnes, so raising its price by a cent needs exactly $32 more room.
    let (higher, original) = (&results[1], &results[4]);
    assert_eq!(higher.get("proof"), original.get("proof"));
    assert_eq!(higher.get("source"), original.get("source"));
    assert_ne!(higher.get("replay"), original.get("replay"));
    let payment = |r: &Value| r.get("payment").and_then(Value::as_int).unwrap();
    assert_eq!(payment(higher) - payment(original), 3200);
    let closing = results[2].get("proof").unwrap();
    assert_eq!(closing.get("new_cash_cents"), Some(&Value::Int(240_000)));
    assert_eq!(closing.get("cash_cents"), Some(&Value::Int(960_000)));
}
