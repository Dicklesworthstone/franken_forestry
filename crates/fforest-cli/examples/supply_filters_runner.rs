#![forbid(unsafe_code)]
//! E2E runner for `ff-wp-06-fyq.2` (`e2e/supply_filters.sh`).
//!
//! Builds the fixture basket deliverable-supply waterfall (1,000,000 t -> 700,000 t ->
//! 630,000 t -> 535,500 t -> 508,725 t -> min(450,000 t) = 450,000 t with Capacity binding),
//! logs one canonical P-8 NDJSON record per filter (filter, evidence_class, input, output,
//! binding flag), verifies raw FIA refusal and `[U]` evidence propagation, and exits non-zero
//! on any known-answer mismatch.
//!
//! Usage: supply_filters_runner <ndjson_log> <ts> [--plant-mismatch]

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::units::{EvidenceClass, Ratio};
use fforest_market::market::supply_filters::{
    FilterKind, RatioOrRange, SupplyFilter, compute_supply_waterfall, reject_raw_fia_as_supply,
};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn r_str(r: Ratio) -> String {
    format!("{}/{}", r.num(), r.den())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: supply_filters_runner <ndjson_log> <ts> [--plant-mismatch]");
        return ExitCode::from(2);
    }
    let log_path = PathBuf::from(&args[1]);
    let ts = &args[2];
    let plant_mismatch = args.iter().any(|a| a == "--plant-mismatch");

    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::remove_file(&log_path);

    let raw = Ratio::new(1_000_000, 1).unwrap();
    // Raw FIA volume directly offered as deliverable supply must refuse 210.
    let raw_refused = reject_raw_fia_as_supply(raw).is_err();

    let filters = vec![
        SupplyFilter {
            kind: FilterKind::Willingness,
            factor: RatioOrRange::Exact(Ratio::new(7, 10).unwrap()),
            evidence: EvidenceClass::ModelledUncalibrated,
        },
        SupplyFilter {
            kind: FilterKind::SetAside,
            factor: RatioOrRange::Exact(Ratio::new(9, 10).unwrap()),
            evidence: EvidenceClass::Measured,
        },
        SupplyFilter {
            kind: FilterKind::SeasonalOperability,
            factor: RatioOrRange::Exact(Ratio::new(85, 100).unwrap()),
            evidence: EvidenceClass::Measured,
        },
        SupplyFilter {
            kind: FilterKind::DiameterForm,
            factor: RatioOrRange::Exact(Ratio::new(95, 100).unwrap()),
            evidence: EvidenceClass::Measured,
        },
        SupplyFilter {
            kind: FilterKind::Capacity,
            factor: RatioOrRange::Exact(Ratio::new(450_000, 1).unwrap()),
            evidence: EvidenceClass::Measured,
        },
    ];

    let wf = compute_supply_waterfall(
        "Analog-SabinePine-01",
        "CNS",
        "WINTER",
        raw,
        EvidenceClass::Measured,
        &filters,
    )
    .unwrap();

    let expected_outputs = [
        Ratio::new(700_000, 1).unwrap(),
        Ratio::new(630_000, 1).unwrap(),
        Ratio::new(535_500, 1).unwrap(),
        Ratio::new(508_725, 1).unwrap(),
        if plant_mismatch {
            Ratio::new(450_001, 1).unwrap()
        } else {
            Ratio::new(450_000, 1).unwrap()
        },
    ];

    let mut failures = u32::from(!raw_refused);
    if wf.evidence != EvidenceClass::ModelledUncalibrated || wf.binding != FilterKind::Capacity {
        failures += 1;
    }

    for (step, want_out) in wf.steps.iter().zip(expected_outputs.iter()) {
        let ok = step.output_lo == *want_out && step.output_hi == *want_out;
        if !ok {
            failures += 1;
        }
        let row = obj([
            ("basket", Value::str(&wf.basket)),
            ("bead", Value::str("ff-wp-06-fyq.2")),
            ("binding", Value::Bool(step.binding)),
            ("cumulative_evidence", step.cumulative_evidence.to_value()),
            ("evidence_class", step.step_evidence.to_value()),
            ("filter", Value::str(step.kind.as_str())),
            ("input", Value::str(r_str(step.input_hi))),
            ("output", Value::str(r_str(step.output_hi))),
            ("product", Value::str(&wf.product)),
            ("season", Value::str(&wf.season)),
            ("ts", Value::str(ts)),
            ("verdict", Value::str(if ok { "pass" } else { "fail" })),
        ]);
        let line = canonical::encode(&row).unwrap();
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .unwrap();
        f.write_all(&line).unwrap();
        f.write_all(b"\n").unwrap();
    }

    if failures == 0 {
        println!(
            "PASS: supply_filters (pre_capacity=508725t, deliverable=450000t, binding=capacity, evidence=ModelledUncalibrated)"
        );
        ExitCode::SUCCESS
    } else {
        eprintln!("FAIL: supply_filters ({failures} failures)");
        ExitCode::from(8)
    }
}
