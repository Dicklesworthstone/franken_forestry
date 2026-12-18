#![forbid(unsafe_code)]
//! Owner-run `FMT-BOOTCHAIN-1` import entry point (BD-289, B3D-WP-08-65):
//!
//! `cargo run -q -p fforest-ledger --example bootchain_import -- <chain-dir> [--store <dir>] [--keys <witness_keys.toml>] [--remote <name>]`
//!
//! Supply `--archive-dir`, `--ids-csv` and `--bd115-receipts` together for the original drill.
//! Runs as `Principal::Human` and calls `forecast_registry::bootchain::import`.

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::Digest32;
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::bootchain::{ArchiveInputs, BootImportOptions, import};
use fforest_ledger::forecast_registry::verbs::load_store_resolvers;
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::witness::WitnessKeys;
use fforest_verify::forecast::public_real_world;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    match prepare_import(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(inputs) => run(inputs),
        Err(exit) => exit,
    }
}

struct ImportInputs {
    chain_dir: PathBuf,
    store_dir: PathBuf,
    keys_path: Option<PathBuf>,
    remote: String,
    archive: Option<ArchiveInputs>,
}

fn prepare_import(args: &[String]) -> Result<ImportInputs, ExitCode> {
    let help = args.iter().any(|a| a == "--help" || a == "-h");
    if help
        || args
            .first()
            .is_none_or(|a| a.is_empty() || a.starts_with("--"))
    {
        eprintln!(
            "usage: bootchain_import <chain-dir> [--store <dir>] [--keys <witness_keys.toml>] [--remote <name>] \
             [--archive-dir <dir> --ids-csv <file> --bd115-receipts <file>]"
        );
        return Err(ExitCode::from(if help { 0 } else { 2 }));
    }
    let chain_dir = PathBuf::from(&args[0]);
    let mut store_dir = std::env::var("FFOREST_STORE")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let mut keys_path: Option<PathBuf> = None;
    let mut archive_dir = None;
    let mut ids_csv = None;
    let mut receipts = None;
    let mut remote = std::env::var("FFOREST_WITNESS_REMOTE")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "origin".to_string());

    for pair in args[1..].chunks(2) {
        let flag = pair[0].as_str();
        let Some(value) = pair
            .get(1)
            .filter(|v| !v.is_empty() && !v.starts_with("--"))
        else {
            eprintln!("missing value for {flag}");
            return Err(ExitCode::from(2));
        };
        match flag {
            "--store" => store_dir = PathBuf::from(value),
            "--keys" => keys_path = Some(PathBuf::from(value)),
            "--remote" => remote = value.clone(),
            flag @ ("--archive-dir" | "--ids-csv" | "--bd115-receipts") => {
                let slot = match flag {
                    "--archive-dir" => &mut archive_dir,
                    "--ids-csv" => &mut ids_csv,
                    _ => &mut receipts,
                };
                if slot.replace(PathBuf::from(value)).is_some() {
                    eprintln!("repeated {flag}");
                    return Err(ExitCode::from(2));
                }
            }
            other => {
                eprintln!("unknown argument: {other}");
                return Err(ExitCode::from(2));
            }
        }
    }

    // Even opening the target registry can initialize files. Resolve and check
    // the complete owner archive first, then pass exactly those bytes to import.
    let archive = match (archive_dir, ids_csv, receipts) {
        (None, None, None) => None,
        (Some(dir), Some(ids), Some(captures)) => {
            match ArchiveInputs::load(&dir, &ids, &captures) {
                Ok(inputs) => Some(inputs),
                Err(refusal) => {
                    println!(
                        "{}",
                        String::from_utf8_lossy(&canonical::encode(&refusal.to_value()).unwrap())
                    );
                    return Err(ExitCode::from(refusal.exit().0));
                }
            }
        }
        _ => {
            eprintln!("supply --archive-dir, --ids-csv and --bd115-receipts together");
            return Err(ExitCode::from(2));
        }
    };
    Ok(ImportInputs {
        chain_dir,
        store_dir,
        keys_path,
        remote,
        archive,
    })
}

fn run(inputs: ImportInputs) -> ExitCode {
    let ImportInputs {
        chain_dir,
        store_dir,
        keys_path,
        remote,
        archive,
    } = inputs;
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
            archive: archive.as_ref(),
            ..BootImportOptions::default()
        },
    ) {
        Ok(report) => {
            let mut fields = vec![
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
            ];
            if archive.is_some() {
                let streams = report
                    .archive_ids
                    .iter()
                    .map(|row| Value::Str(row.stream_id.clone()));
                fields.push(("archive_streams", Value::Array(streams.collect())));
            }
            let out = obj(fields);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_flags_are_complete_and_checked_before_store_open() {
        let gold = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/bootchain/goldens");
        let store = std::env::temp_dir().join(format!(
            "fforest-unused-archive-store-{}",
            std::process::id()
        ));
        assert!(!store.exists());
        let mut args = vec![
            gold.display().to_string(),
            "--store".into(),
            store.display().to_string(),
            "--archive-dir".into(),
            gold.join("archive").display().to_string(),
            "--ids-csv".into(),
            gold.join("ids.csv").display().to_string(),
        ];
        let plain = prepare_import(&args[..3]).unwrap();
        assert!(plain.archive.is_none());
        assert_eq!(plain.store_dir, store);
        assert_eq!(prepare_import(&args).err(), Some(ExitCode::from(2)));
        args.extend([
            "--bd115-receipts".into(),
            gold.join("availability.json").display().to_string(),
        ]);
        assert_eq!(prepare_import(&args).err(), Some(ExitCode::from(8)));
        *args.last_mut().unwrap() = gold.join("bd115_receipts.json").display().to_string();
        let prepared = prepare_import(&args).unwrap();
        assert_eq!(prepared.archive.unwrap().stream_csvs.len(), 3);
        args.extend(["--archive-dir".into(), gold.display().to_string()]);
        assert_eq!(prepare_import(&args).err(), Some(ExitCode::from(2)));
        assert!(
            prepare_import(&["chain".into(), "--keys".into(), "--archive-dir".into()]).is_err()
        );
        assert!(!store.exists());
    }
}
