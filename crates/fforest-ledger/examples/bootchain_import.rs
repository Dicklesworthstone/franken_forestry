#![forbid(unsafe_code)]
//! Owner-run `FMT-BOOTCHAIN-1` import entry point (BD-289, B3D-WP-08-65):
//!
//! `cargo run -q -p fforest-ledger --example bootchain_import -- <chain-dir> [--store <dir>] [--keys <witness_keys.toml>] [--remote <name>]`
//!
//! Runs as `Principal::Human` and calls `forecast_registry::bootchain::import`.

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::Digest32;
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::bootchain::{BootImportOptions, import};
use fforest_ledger::forecast_registry::verbs::{load_store_questions, load_store_resolvers};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::witness::WitnessKeys;
use fforest_verify::forecast::public_real_world;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        eprintln!(
            "usage: bootchain_import <chain-dir> [--store <dir>] [--keys <witness_keys.toml>] [--remote <name>]"
        );
        return ExitCode::from(if args.is_empty() { 2 } else { 0 });
    }
    let chain_dir = PathBuf::from(&args[0]);
    let mut store_dir = std::env::var("FFOREST_STORE")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let mut keys_path: Option<PathBuf> = None;
    let mut remote = std::env::var("FFOREST_WITNESS_REMOTE")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "origin".to_string());

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--store" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("missing value for --store");
                    return ExitCode::from(2);
                };
                store_dir = PathBuf::from(v);
                i += 2;
            }
            "--keys" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("missing value for --keys");
                    return ExitCode::from(2);
                };
                keys_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--remote" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("missing value for --remote");
                    return ExitCode::from(2);
                };
                remote = v.clone();
                i += 2;
            }
            other => {
                eprintln!("unknown argument: {other}");
                return ExitCode::from(2);
            }
        }
    }

    let opts = if let Ok(hex) = std::env::var("FFOREST_STORAGE_EVIDENCE")
        && !hex.is_empty()
    {
        let Ok(evidence) = Digest32::from_hex_full(&hex) else {
            eprintln!("invalid FFOREST_STORAGE_EVIDENCE");
            return ExitCode::from(2);
        };
        StoreOptions {
            storage_model: StorageModel::RecordedExt4LinuxX86_64 { evidence },
            ..StoreOptions::default()
        }
    } else {
        StoreOptions::default()
    };

    let mut reg = match FcstRegistry::open(&store_dir, public_real_world(), opts) {
        Ok(r) => r,
        Err(refusal) => {
            println!("{}", String::from_utf8_lossy(&canonical::encode(&refusal.to_value()).unwrap()));
            return ExitCode::from(refusal.exit().0);
        }
    };
    if let Ok(specs) = load_store_resolvers(&store_dir) {
        for s in specs {
            let _ = reg.register_resolver(s);
        }
    }
    let effective_keys = keys_path.unwrap_or_else(|| store_dir.join("witness_keys.toml"));
    if effective_keys.is_file() {
        let Ok(text) = fs::read_to_string(&effective_keys) else {
            eprintln!("failed to read {}", effective_keys.display());
            return ExitCode::from(5);
        };
        match WitnessKeys::load(&text) {
            Ok(keys) => reg.set_witness_config(remote, keys),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(e.exit);
            }
        }
    }
    let questions = load_store_questions(&store_dir).unwrap_or_default();
    let expected = match reg.expected_head() {
        Ok(h) => h,
        Err(r) => {
            println!("{}", String::from_utf8_lossy(&canonical::encode(&r.to_value()).unwrap()));
            return ExitCode::from(r.exit().0);
        }
    };

    match import(
        &mut reg,
        &chain_dir,
        expected,
        &BootImportOptions {
            questions: Some(&questions),
            archive: None,
        },
    ) {
        Ok(report) => {
            let out = obj([
                (
                    "already_present",
                    Value::Array(report.already_present.iter().map(|id| id.to_value()).collect()),
                ),
                (
                    "deferred_seqs",
                    Value::Array(report.deferred_seqs.iter().map(|s| s.to_value()).collect()),
                ),
                (
                    "imported",
                    Value::Array(
                        report
                            .imported
                            .iter()
                            .map(|f| {
                                obj([
                                    ("batch", f.batch.to_value()),
                                    ("forecast_id", f.forecast_id.to_value()),
                                    ("line_digest", f.line_digest.to_value()),
                                    ("receipt_line_digest", f.receipt_line_digest.to_value()),
                                    ("seq", f.seq.to_value()),
                                    ("study_id", f.study_id.to_value()),
                                    ("witness_bounds", f.witness_bounds.to_value()),
                                ])
                            })
                            .collect(),
                    ),
                ),
                (
                    "ineligible",
                    Value::Array(
                        report
                            .ineligible
                            .iter()
                            .map(|i| {
                                obj([
                                    ("batch", i.batch.to_value()),
                                    ("code", Value::Str(i.refusal.code().to_string())),
                                    ("exit", Value::Int(i64::from(i.refusal.exit().0) as i128)),
                                    ("seq", i.seq.to_value()),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ]);
            println!("{}", String::from_utf8_lossy(&canonical::encode(&out).unwrap()));
            ExitCode::SUCCESS
        }
        Err(refusal) => {
            let out = obj([
                ("code", Value::Str(refusal.code().to_string())),
                ("exit", Value::Int(i64::from(refusal.exit().0) as i128)),
                ("where", Value::Str(refusal.where_().as_str().to_owned())),
            ]);
            println!("{}", String::from_utf8_lossy(&canonical::encode(&out).unwrap()));
            ExitCode::from(refusal.exit().0)
        }
    }
}
