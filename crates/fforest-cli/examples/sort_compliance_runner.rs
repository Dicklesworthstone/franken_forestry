#![forbid(unsafe_code)]
//! E2E runner for `ff-wp-06-fyq.1` (`e2e/sort_compliance.sh`).
//!
//! Runs one synthetic 1,000-ton stand (400 t prescribed CNS @ $16.78/t, 600 t prescribed PULP
//! @ $5.18/t) across all `LoggerPayScheme × SortCompliance × audit` cells, verifies the exact
//! pinned known answer (`$2,320` flat-fee loss at 0.5; `$464` loss + `$1,080` bonus at 0.9;
//! net `+$776`), logs one canonical P-8 NDJSON record per cell, and exits non-zero on any
//! known-answer mismatch.
//!
//! Usage: sort_compliance_runner <ndjson_log> <ts> [--plant-mismatch]

use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::Digest32;
use fforest_core::units::Ratio;
use fforest_market::woodflow::sort_compliance::{
    BonusPayoffComparison, LeakPair, LoggerPayScheme, LotSplit, PrescribedStem, SortCompliance,
    SortProductId, compute_sort_audit, draw_executed_sort_keyed, evaluate_executed_sort,
};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn ratio_str(r: Ratio) -> String {
    format!("{}/{}", r.num(), r.den())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: sort_compliance_runner <ndjson_log> <ts> [--plant-mismatch]");
        return ExitCode::from(2);
    }
    let log_path = PathBuf::from(&args[1]);
    let ts = &args[2];
    let plant_mismatch = args.iter().any(|a| a == "--plant-mismatch");

    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::remove_file(&log_path);

    let cns = SortProductId::new("CNS").unwrap();
    let pulp = SortProductId::new("PULP").unwrap();
    let prices = BTreeMap::from([(cns.clone(), 1_678i64), (pulp.clone(), 518i64)]);
    let prescribed = LotSplit::new(BTreeMap::from([
        (cns.clone(), Ratio::new(400, 1).unwrap()),
        (pulp.clone(), Ratio::new(600, 1).unwrap()),
    ]))
    .unwrap();

    let flat = LoggerPayScheme::FlatPerTon {
        rate_cents_per_ton: 1_350,
    };
    let tiered = LoggerPayScheme::TieredSortBonus {
        base_cents_per_ton: 1_350,
        bonus_by_product_cents_per_ton: BTreeMap::from([(cns.clone(), 300)]),
    };
    let share = LoggerPayScheme::PayAsCutShare {
        share: Ratio::new(1, 4).unwrap(),
    };

    let baseline_comp = SortCompliance::new(
        "gemini-uncalibrated-v1",
        false,
        vec![LeakPair {
            prescribed: cns.clone(),
            downgraded: pulp.clone(),
            compliance: Ratio::new(1, 2).unwrap(),
        }],
    )
    .unwrap();
    let baseline = evaluate_executed_sort(&prescribed, &prices, &flat, &baseline_comp).unwrap();

    let schemes: [(&str, &LoggerPayScheme); 3] = [
        ("flat_per_ton", &flat),
        ("tiered_sort_bonus", &tiered),
        ("pay_as_cut_share", &share),
    ];
    let compliances: [(&str, Ratio); 4] = [
        ("0.50", Ratio::new(1, 2).unwrap()),
        ("0.75", Ratio::new(3, 4).unwrap()),
        ("0.90", Ratio::new(9, 10).unwrap()),
        ("1.00", Ratio::ONE),
    ];

    let mut failures = 0u32;
    let mut rows_written = 0u32;

    for (scheme_name, scheme) in schemes {
        for (comp_label, comp_ratio) in compliances {
            for audit_present in [false, true] {
                let comp = SortCompliance::new(
                    "gemini-uncalibrated-v1",
                    audit_present,
                    vec![LeakPair {
                        prescribed: cns.clone(),
                        downgraded: pulp.clone(),
                        compliance: comp_ratio,
                    }],
                )
                .unwrap();
                let res = evaluate_executed_sort(&prescribed, &prices, scheme, &comp).unwrap();
                let cmp = BonusPayoffComparison::compare(&baseline, &res);
                let audit = compute_sort_audit(
                    "CTR-SABINE-01",
                    format!("LOAD-{scheme_name}-{comp_label}-{audit_present}"),
                    cns.clone(),
                    &prescribed,
                    &res.executed,
                    audit_present,
                )
                .unwrap();

                let mut ok = res.prescribed.total_tons().unwrap()
                    == res.executed.total_tons().unwrap()
                    && (res.prescribed_value_cents - res.executed_value_cents)
                        == res.total_leakage_cents;

                if scheme_name == "flat_per_ton" && comp_label == "0.50" && !audit_present {
                    let want_leak = if plant_mismatch { 232_001 } else { 232_000 };
                    ok &= res.total_leakage_cents == want_leak
                        && res.bonus_cost_cents == 0
                        && res.executed.tons(&cns) == Ratio::new(200, 1).unwrap();
                }
                if scheme_name == "tiered_sort_bonus" && comp_label == "0.90" && !audit_present {
                    ok &= res.total_leakage_cents == 46_400
                        && res.bonus_cost_cents == 108_000
                        && cmp.recovered_leakage_cents == 185_600
                        && cmp.net_bonus_gain_cents == 77_600
                        && cmp.bonus_pays;
                }
                if !ok {
                    failures += 1;
                }

                let row = obj([
                    ("audit_present", Value::Bool(audit_present)),
                    ("bead", Value::str("ff-wp-06-fyq.1")),
                    ("bonus_cost_cents", Value::Int(i128::from(res.bonus_cost_cents))),
                    ("bonus_pays", Value::Bool(cmp.bonus_pays)),
                    ("compliance", Value::str(comp_label)),
                    ("executed_cns_tons", Value::str(ratio_str(res.executed.tons(&cns)))),
                    ("executed_pulp_tons", Value::str(ratio_str(res.executed.tons(&pulp)))),
                    ("executed_value_cents", Value::Int(i128::from(res.executed_value_cents))),
                    ("leakage_cents", Value::Int(i128::from(res.total_leakage_cents))),
                    ("net_bonus_gain_cents", Value::Int(i128::from(cmp.net_bonus_gain_cents))),
                    ("prescribed_cns_tons", Value::str(ratio_str(res.prescribed.tons(&cns)))),
                    ("prescribed_pulp_tons", Value::str(ratio_str(res.prescribed.tons(&pulp)))),
                    ("prescribed_ratio", Value::str(ratio_str(audit.prescribed_ratio))),
                    ("prescribed_value_cents", Value::Int(i128::from(res.prescribed_value_cents))),
                    ("scheme", Value::str(scheme_name)),
                    ("ticket_ratio", Value::str(ratio_str(audit.ticket_ratio))),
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
                rows_written += 1;
            }
        }
    }

    let stems: Vec<PrescribedStem> = (0..100u64)
        .map(|idx| PrescribedStem {
            stem_index: idx,
            product: if idx < 40 { cns.clone() } else { pulp.clone() },
            tons: Ratio::new(10, 1).unwrap(),
        })
        .collect();
    let comp_09 = SortCompliance::new(
        "gemini-uncalibrated-v1",
        true,
        vec![LeakPair {
            prescribed: cns.clone(),
            downgraded: pulp.clone(),
            compliance: Ratio::new(9, 10).unwrap(),
        }],
    )
    .unwrap();
    let draw_a =
        draw_executed_sort_keyed(Digest32([0x42; 32]), "SABINE-S01", &stems, &prices, &tiered, &comp_09)
            .unwrap();
    let draw_b =
        draw_executed_sort_keyed(Digest32([0x42; 32]), "SABINE-S01", &stems, &prices, &tiered, &comp_09)
            .unwrap();
    let draw_ok = draw_a == draw_b
        && draw_a.prescribed.total_tons().unwrap() == draw_a.executed.total_tons().unwrap();
    if !draw_ok {
        failures += 1;
    }
    let draw_row = obj([
        ("audit_present", Value::Bool(true)),
        ("bead", Value::str("ff-wp-06-fyq.1")),
        ("bonus_cost_cents", Value::Int(i128::from(draw_a.bonus_cost_cents))),
        ("bonus_pays", Value::Bool(true)),
        ("compliance", Value::str("0.90_keyed_draw")),
        ("executed_cns_tons", Value::str(ratio_str(draw_a.executed.tons(&cns)))),
        ("executed_pulp_tons", Value::str(ratio_str(draw_a.executed.tons(&pulp)))),
        ("executed_value_cents", Value::Int(i128::from(draw_a.executed_value_cents))),
        ("leakage_cents", Value::Int(i128::from(draw_a.total_leakage_cents))),
        ("net_bonus_gain_cents", Value::Int(0)),
        ("prescribed_cns_tons", Value::str(ratio_str(draw_a.prescribed.tons(&cns)))),
        ("prescribed_pulp_tons", Value::str(ratio_str(draw_a.prescribed.tons(&pulp)))),
        ("prescribed_ratio", Value::str("2/5")),
        ("prescribed_value_cents", Value::Int(i128::from(draw_a.prescribed_value_cents))),
        ("scheme", Value::str("tiered_sort_bonus_keyed")),
        ("ticket_ratio", Value::str(ratio_str(draw_a.executed.tons(&cns)))),
        ("ts", Value::str(ts)),
        ("verdict", Value::str(if draw_ok { "pass" } else { "fail" })),
    ]);
    let line = canonical::encode(&draw_row).unwrap();
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .unwrap();
    f.write_all(&line).unwrap();
    f.write_all(b"\n").unwrap();
    rows_written += 1;

    if failures == 0 {
        println!("PASS: sort_compliance ({rows_written} cells, known answers exact)");
        ExitCode::SUCCESS
    } else {
        eprintln!("FAIL: sort_compliance ({failures} failures out of {rows_written} cells)");
        ExitCode::from(8)
    }
}
