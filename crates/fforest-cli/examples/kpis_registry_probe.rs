//! Probe binary exercising `BD-583` (`FMT-KPI-1` `registries/kpis.toml`) for `e2e/kpis_registry.sh`.

use fforest_core::time::PeriodId;
use fforest_market::market::kpis::{KpiId, KpiRegistry, KpiRuleKind};
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: kpis_registry_probe <dump-digests|out-of-range|subset|excludes|rule-free> [path]");
        process::exit(2);
    }
    match args[1].as_str() {
        "dump-digests" => {
            let path = args.get(2).map_or("registries/kpis.toml", String::as_str);
            let bytes = fs::read(path).unwrap_or_else(|e| {
                eprintln!("read {path}: {e}");
                process::exit(5);
            });
            match KpiRegistry::from_toml_bytes(path, &bytes) {
                Ok(reg) => {
                    println!(
                        "{{\"manifest_digest\":\"{}\",\"kpis\":{},\"rule_editions\":{}}}",
                        reg.manifest_digest().to_hex(),
                        reg.kpis().count(),
                        reg.rule_editions().count()
                    );
                }
                Err(err) => {
                    println!(
                        "{{\"exit\":{},\"code\":\"FFOREST-REF-{}\",\"field\":\"{}\"}}",
                        err.exit, err.code.0, err.field
                    );
                    process::exit(i32::from(err.exit));
                }
            }
        }
        "out-of-range" => {
            let path = args.get(2).map_or("registries/kpis.toml", String::as_str);
            let bytes = fs::read(path).expect("read kpis.toml");
            let reg = KpiRegistry::from_toml_bytes(path, &bytes).expect("parse kpis.toml");
            match reg.evaluate_as_of(
                &KpiId("fixture.pure_timber_fcf_per_acre".to_owned()),
                KpiRuleKind::Kpi,
                PeriodId::year(2027),
                true,
            ) {
                Ok(_) => {
                    eprintln!("unexpected ok for out-of-range period 2027");
                    process::exit(1);
                }
                Err(err) => {
                    println!(
                        "{{\"exit\":{},\"code\":\"FFOREST-REF-{}\"}}",
                        err.exit, err.code.0
                    );
                    process::exit(i32::from(err.exit));
                }
            }
        }
        "subset" => {
            let bad = b"[[kpi]]\nid = \"bad\"\nformula = { kind = \"Ratio\", num = \"a\", den = \"b\" }\n";
            match KpiRegistry::from_toml_bytes("planted_subset.toml", bad) {
                Ok(_) => process::exit(1),
                Err(err) => {
                    println!(
                        "{{\"exit\":{},\"code\":\"FFOREST-REF-{}\"}}",
                        err.exit, err.code.0
                    );
                    process::exit(i32::from(err.exit));
                }
            }
        }
        "excludes" => {
            let bad = br#"
[[kpi]]
id = "planted.excl"
excludes = [3, 1]
higher_is_better = true
[kpi.formula]
kind = "Sum"
terms = ["a"]
[kpi.per]
kind = "Area"
method = "m1"
bases = []
"#;
            match KpiRegistry::from_toml_bytes("planted_excludes.toml", bad) {
                Ok(_) => process::exit(1),
                Err(err) => {
                    println!(
                        "{{\"exit\":{},\"code\":\"FFOREST-REF-{}\"}}",
                        err.exit, err.code.0
                    );
                    process::exit(i32::from(err.exit));
                }
            }
        }
        "rule-free" => {
            let path = args.get(2).map_or("registries/kpis.toml", String::as_str);
            let bytes = fs::read(path).expect("read kpis.toml");
            let reg = KpiRegistry::from_toml_bytes(path, &bytes).expect("parse kpis.toml");
            match reg.evaluate_as_of(
                &KpiId("fixture.sawlog_growth_to_drain.sawlog".to_owned()),
                KpiRuleKind::Kpi,
                PeriodId::year(2026),
                false,
            ) {
                Ok(ev) => {
                    println!(
                        "{{\"exit\":0,\"kpi\":\"{}\",\"period_end\":\"{}\",\"edition\":null}}",
                        ev.kpi.id, ev.period_end
                    );
                }
                Err(err) => {
                    println!(
                        "{{\"exit\":{},\"code\":\"FFOREST-REF-{}\"}}",
                        err.exit, err.code.0
                    );
                    process::exit(i32::from(err.exit));
                }
            }
        }
        other => {
            eprintln!("unknown subcommand: {other}");
            process::exit(2);
        }
    }
}
