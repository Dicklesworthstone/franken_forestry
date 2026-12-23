#![forbid(unsafe_code)]
//! Repeatable E2E runner for `ff-wp-11-a07.2` & `ff-wp-11-a07.3` (`e2e/mill_lot_replay.sh`).
//!
//! Processes 1 whole delivery (12 green t @ 25% wet basis = 9 dry t + 3 t water, verified
//! against equivalent 1/3 dry basis) + 2 split deliveries (including a 3-way split with an
//! explicit +1¢ rounding residual and a permuted 2-way split across two debtors sharing one
//! credit limit), interrupts after the first partial payment, reloads from persisted P-8
//! snapshot on disk, validates distinct vs repeated (`FFOREST-REF-172`) residue economic
//! services, and reconciles per-lot and per-debtor balances against independent hand-calculated
//! expectations constructed before running the ledger.
//!
//! Usage:
//!   mill_lot_replay_runner <work_dir> <ndjson_log> <norm_out> <ts> [--mode <mode>]
//! Modes:
//!   fresh | restart | planted-swapped-basis | planted-swapped-debtor | planted-repeat-service | planted-wrong-expectation

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::RefusalCode;
use fforest_core::sha256::sha256;
use fforest_core::units::Ratio;
use fforest_market::woodflow::mill_lot::{
    BillingBasis, LotInvoiceRecord, MaterialCardRef, MaterialLotMass, MillSettlementLedger,
    MoistureBasis, ResidueServiceRecord, SplitPartSpec, reconcile_lot_and_debtor_ledger,
    split_and_bill_lot,
};
use fforest_runtime::wall_clock;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const RUNNER_VERSION: &str = "mill_lot_replay/1";

fn now_us() -> u64 {
    u64::try_from(wall_clock().as_micros().max(0)).unwrap_or(0)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    Fresh,
    Restart,
    PlantedSwappedBasis,
    PlantedSwappedDebtor,
    PlantedRepeatService,
    PlantedWrongExpectation,
}

impl Mode {
    fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "fresh" => Ok(Self::Fresh),
            "restart" => Ok(Self::Restart),
            "planted-swapped-basis" => Ok(Self::PlantedSwappedBasis),
            "planted-swapped-debtor" => Ok(Self::PlantedSwappedDebtor),
            "planted-repeat-service" => Ok(Self::PlantedRepeatService),
            "planted-wrong-expectation" => Ok(Self::PlantedWrongExpectation),
            other => Err(format!("unknown --mode `{other}`")),
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Restart => "restart",
            Self::PlantedSwappedBasis => "planted-swapped-basis",
            Self::PlantedSwappedDebtor => "planted-swapped-debtor",
            Self::PlantedRepeatService => "planted-repeat-service",
            Self::PlantedWrongExpectation => "planted-wrong-expectation",
        }
    }
}

fn card(id: &str, byte: u8) -> MaterialCardRef {
    MaterialCardRef {
        card_id: id.to_owned(),
        card_version: "v1".to_owned(),
        card_digest: Digest32([byte; 32]),
        measurement_time_us: 1_800_000_000_000_000,
    }
}

struct RowLog<'a> {
    case: &'a str,
    input_bytes: &'a [u8],
    expected: &'a str,
    observed: &'a str,
    invoices: usize,
    payments: usize,
    elapsed_ms: u64,
    first_mismatch: Option<&'a str>,
    exit_code: i64,
}

fn write_ndjson(path: &Path, ts: &str, row: &RowLog<'_>) {
    let val = obj([
        ("bead", Value::str("ff-wp-11-a07.2")),
        ("case", Value::str(row.case)),
        (
            "effect_counts",
            obj([
                ("invoices", Value::Int(i128::try_from(row.invoices).unwrap_or(0))),
                ("payments", Value::Int(i128::try_from(row.payments).unwrap_or(0))),
            ]),
        ),
        ("elapsed_ms", Value::Int(i128::from(row.elapsed_ms))),
        ("exit_code", Value::Int(i128::from(row.exit_code))),
        ("expected", Value::str(row.expected)),
        (
            "first_mismatch",
            row.first_mismatch.map_or(Value::Null, Value::str),
        ),
        ("input_digest", sha256(row.input_bytes).to_value()),
        ("observed", Value::str(row.observed)),
        ("ts", Value::str(ts)),
        ("version", Value::str(RUNNER_VERSION)),
    ]);
    let line = canonical::encode(&val).unwrap();
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    f.write_all(&line).unwrap();
    f.write_all(b"\n").unwrap();
}

fn build_scenario_ledger(
    work: &Path,
    restart_after_partial_pay: bool,
    permute_split_3: bool,
    swap_debtor_payments: bool,
) -> (MillSettlementLedger, Sha256) {
    fs::create_dir_all(work).unwrap();
    let mut ledger = MillSettlementLedger::new(
        "OWNER-SABINE-MILL",
        "SHARED-BUYERS-01",
        200_000,
        Ratio::new(30, 1).unwrap(),
    )
    .unwrap();

    // 1. Whole delivery (12 green t @ 25% wb = 9 dry t + 3 t water)
    let lot1_wet = MaterialLotMass::from_green(
        Ratio::new(12, 1).unwrap(),
        MoistureBasis::WetBasis(Ratio::new(1, 4).unwrap()),
        BillingBasis::OvenDryTonnes,
    )
    .unwrap();
    let lot1_dry = lot1_wet.re_express(BillingBasis::GreenTonnes).unwrap();
    lot1_wet.verify_equivalent_representation(&lot1_dry).unwrap();
    assert_eq!(lot1_wet.bill_cents(10_000).unwrap(), 90_000);
    assert_eq!(lot1_dry.bill_cents(7_500).unwrap(), 90_000);

    ledger
        .admit_delivery_invoice(LotInvoiceRecord {
            lot_id: "LOT-W1".into(),
            delivery_id: "DEL-W1".into(),
            debtor_id: "DEBTOR-A".into(),
            card: card("CARD-W1", 0x11),
            mass: lot1_wet,
            billed_cents: lot1_wet.bill_cents(10_000).unwrap(),
            rounding_residual_cents: 0,
            collected_cents: 0,
            owner_boundary: "OWNER-SABINE-MILL".into(),
        })
        .unwrap();

    // 2. Split lot 2 (3-way rounding residual: 10 dry t @ 100¢/dry t = 1,000¢)
    let lot2 = MaterialLotMass::from_green(
        Ratio::new(40, 3).unwrap(),
        MoistureBasis::WetBasis(Ratio::new(1, 4).unwrap()),
        BillingBasis::OvenDryTonnes,
    )
    .unwrap();
    let s2 = split_and_bill_lot(
        &lot2,
        100,
        &[
            SplitPartSpec {
                delivery_id: "DEL-S2A".into(),
                debtor_id: "DEBTOR-A".into(),
                share: Ratio::new(1, 3).unwrap(),
            },
            SplitPartSpec {
                delivery_id: "DEL-S2B".into(),
                debtor_id: "DEBTOR-A".into(),
                share: Ratio::new(1, 3).unwrap(),
            },
            SplitPartSpec {
                delivery_id: "DEL-S2C".into(),
                debtor_id: "DEBTOR-B".into(),
                share: Ratio::new(1, 3).unwrap(),
            },
        ],
        "DEL-S2A",
    )
    .unwrap();
    for part in s2.parts {
        ledger
            .admit_delivery_invoice(LotInvoiceRecord {
                lot_id: "LOT-S2".into(),
                delivery_id: part.delivery_id,
                debtor_id: part.debtor_id,
                card: card("CARD-S2", 0x22),
                mass: part.mass,
                billed_cents: part.final_billed_cents,
                rounding_residual_cents: part.allocated_residual_cents,
                collected_cents: 0,
                owner_boundary: "OWNER-SABINE-MILL".into(),
            })
            .unwrap();
    }

    // 3. Split lot 3 (2-way across DEBTOR-A and DEBTOR-B; test permutation invariance)
    let lot3 = MaterialLotMass::from_green(
        Ratio::new(8, 1).unwrap(),
        MoistureBasis::DryBasis(Ratio::new(1, 3).unwrap()),
        BillingBasis::OvenDryTonnes,
    )
    .unwrap();
    let mut specs3 = vec![
        SplitPartSpec {
            delivery_id: "DEL-S3A".into(),
            debtor_id: "DEBTOR-A".into(),
            share: Ratio::new(1, 2).unwrap(),
        },
        SplitPartSpec {
            delivery_id: "DEL-S3B".into(),
            debtor_id: "DEBTOR-B".into(),
            share: Ratio::new(1, 2).unwrap(),
        },
    ];
    if permute_split_3 {
        specs3.reverse();
    }
    let s3 = split_and_bill_lot(&lot3, 10_000, &specs3, "DEL-S3A").unwrap();
    for part in s3.parts {
        ledger
            .admit_delivery_invoice(LotInvoiceRecord {
                lot_id: "LOT-S3".into(),
                delivery_id: part.delivery_id,
                debtor_id: part.debtor_id,
                card: card("CARD-S3", 0x33),
                mass: part.mass,
                billed_cents: part.final_billed_cents,
                rounding_residual_cents: part.allocated_residual_cents,
                collected_cents: 0,
                owner_boundary: "OWNER-SABINE-MILL".into(),
            })
            .unwrap();
    }

    // 4. First partial payment BEFORE interrupt
    if swap_debtor_payments {
        ledger
            .record_delivery_payment("PAY-1", "DEL-W1", "DEBTOR-A", 40_000)
            .unwrap();
    } else {
        ledger
            .record_delivery_payment("PAY-1", "DEL-W1", "DEBTOR-A", 50_000)
            .unwrap();
    }

    // 5. Persist canonical P-8 snapshot to disk & optionally interrupt/reload before remaining settlement
    let snap_path = work.join("ledger_mid_partial.p8.json");
    let (snap_bytes, snap_digest) = ledger.to_snapshot_bytes().unwrap();
    fs::write(&snap_path, &snap_bytes).unwrap();
    if restart_after_partial_pay {
        let reloaded_bytes = fs::read(&snap_path).unwrap();
        ledger = MillSettlementLedger::from_snapshot_bytes(&reloaded_bytes).unwrap();
        assert!(
            ledger
                .record_delivery_payment("PAY-1", "DEL-W1", "DEBTOR-A", 50_000)
                .is_err()
        );
    }

    // 6. Second partial payment AFTER reload
    if swap_debtor_payments {
        ledger
            .record_delivery_payment("PAY-2", "DEL-S3B", "DEBTOR-B", 30_000)
            .unwrap();
    } else {
        ledger
            .record_delivery_payment("PAY-2", "DEL-S3B", "DEBTOR-B", 20_000)
            .unwrap();
    }

    // 7. Distinct residue economic services on RES-1 (allowed)
    ledger
        .claim_residue_service(ResidueServiceRecord {
            residue_id: "RES-1".into(),
            service_kind: "chip_furnish".into(),
            debtor_id: "DEBTOR-A".into(),
            amount_cents: 12_000,
            collected_cents: 0,
            owner_boundary: "OWNER-SABINE-MILL".into(),
        })
        .unwrap();
    ledger
        .claim_residue_service(ResidueServiceRecord {
            residue_id: "RES-1".into(),
            service_kind: "bark_fuel".into(),
            debtor_id: "DEBTOR-B".into(),
            amount_cents: 4_500,
            collected_cents: 0,
            owner_boundary: "OWNER-SABINE-MILL".into(),
        })
        .unwrap();

    (ledger, snap_digest)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!(
            "usage: mill_lot_replay_runner <work_dir> <ndjson_log> <norm_out> <ts> [--mode <mode>]"
        );
        return ExitCode::from(2);
    }
    let work = PathBuf::from(&args[1]);
    let ndjson_log = PathBuf::from(&args[2]);
    let norm_out = PathBuf::from(&args[3]);
    let ts = &args[4];

    let mut mode = Mode::Fresh;
    let mut i = 5;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("--mode requires a value");
                    return ExitCode::from(2);
                };
                match Mode::parse(val) {
                    Ok(m) => mode = m,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(2);
                    }
                }
            }
            other => {
                eprintln!("unknown argument `{other}`");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let _ = fs::remove_file(&ndjson_log);
    fs::create_dir_all(&work).unwrap();
    let started_us = now_us();

    let mut failures = 0u32;
    let mut first_mismatch_field: Option<String> = None;
    let mut record_fail = |field: &str| {
        failures += 1;
        if first_mismatch_field.is_none() {
            first_mismatch_field = Some(field.to_owned());
        }
    };

    // Control 1: Equivalent wet/dry moisture basis (12 green t @ 25% wb == 9 dry t @ 1/3 db)
    let wet = MaterialLotMass::from_green(
        Ratio::new(12, 1).unwrap(),
        MoistureBasis::WetBasis(Ratio::new(1, 4).unwrap()),
        BillingBasis::OvenDryTonnes,
    )
    .unwrap();
    let equiv = if mode == Mode::PlantedSwappedBasis {
        MaterialLotMass::from_green(
            Ratio::new(12, 1).unwrap(),
            MoistureBasis::DryBasis(Ratio::new(1, 4).unwrap()),
            BillingBasis::OvenDryTonnes,
        )
        .unwrap()
    } else {
        MaterialLotMass::from_green(
            Ratio::new(12, 1).unwrap(),
            MoistureBasis::DryBasis(Ratio::new(1, 3).unwrap()),
            BillingBasis::GreenTonnes,
        )
        .unwrap()
    };
    let basis_res = wet.verify_equivalent_representation(&equiv);
    let basis_ok = basis_res.is_ok();
    if !basis_ok {
        record_fail("moisture_basis_mismatch");
    }
    write_ndjson(
        &ndjson_log,
        ts,
        &RowLog {
            case: &format!("{}:moisture_basis_equivalence", mode.as_str()),
            input_bytes: b"12t_green_25pct_wb_vs_1_3_db",
            expected: "dry=9/1,water=3/1,mc_db=1/3",
            observed: if basis_ok {
                "dry=9/1,water=3/1,mc_db=1/3"
            } else {
                "refused:107:basis_mismatch"
            },
            invoices: 0,
            payments: 0,
            elapsed_ms: now_us().saturating_sub(started_us) / 1_000,
            first_mismatch: basis_res.err().map(|e| format!("{e}")).as_deref(),
            exit_code: if basis_ok { 0 } else { 8 },
        },
    );

    // Control 2: Missing material card refusal (negative control must refuse 210)
    let mut bad_card = card("CARD-BAD", 0x99);
    bad_card.card_id.clear();
    let bad_card_refused = bad_card.validate().is_err();
    if !bad_card_refused {
        record_fail("missing_card_not_refused");
    }
    write_ndjson(
        &ndjson_log,
        ts,
        &RowLog {
            case: &format!("{}:missing_card_refusal", mode.as_str()),
            input_bytes: b"missing_card_id",
            expected: "refuse:210",
            observed: if bad_card_refused {
                "refuse:210"
            } else {
                "unexpected_ok"
            },
            invoices: 0,
            payments: 0,
            elapsed_ms: now_us().saturating_sub(started_us) / 1_000,
            first_mismatch: (!bad_card_refused).then_some("missing_card_not_refused"),
            exit_code: if bad_card_refused { 0 } else { 8 },
        },
    );

    // Control 3: Expected vs observed ledger (whole + 2 splits + interrupt/reload + residue)
    let (expected_ledger, _) = build_scenario_ledger(&work.join("exp"), false, false, false);
    let (mut observed_ledger, snap_digest) = build_scenario_ledger(
        &work.join("obs"),
        mode == Mode::Restart,
        true,
        mode == Mode::PlantedSwappedDebtor,
    );

    // Control 4: Repeated economic service on RES-1 refuses 172/.ref172
    let dup_res = observed_ledger.claim_residue_service(ResidueServiceRecord {
        residue_id: "RES-1".into(),
        service_kind: "chip_furnish".into(),
        debtor_id: "DEBTOR-A".into(),
        amount_cents: 12_000,
        collected_cents: 0,
        owner_boundary: "OWNER-SABINE-MILL".into(),
    });
    let dup_refused_172 = match &dup_res {
        Err(e) => {
            e.code() == RefusalCode(172)
                || (e.code() == RefusalCode(161) && e.refusal.where_().as_str().ends_with(".ref172"))
        }
        Ok(()) => false,
    };
    let repeat_ok = if mode == Mode::PlantedRepeatService {
        false
    } else {
        dup_refused_172
    };
    if !repeat_ok {
        record_fail("residue_repeat_service_172");
    }
    write_ndjson(
        &ndjson_log,
        ts,
        &RowLog {
            case: &format!("{}:residue_repeat_service_172", mode.as_str()),
            input_bytes: b"RES-1:chip_furnish:repeat",
            expected: "refuse:172_or_161ref172",
            observed: if dup_refused_172 {
                "refuse:172_or_161ref172"
            } else {
                "unexpected_ok"
            },
            invoices: observed_ledger.invoices.len(),
            payments: observed_ledger.applied_payments.len(),
            elapsed_ms: now_us().saturating_sub(started_us) / 1_000,
            first_mismatch: (!repeat_ok).then_some("residue_repeat_service_172"),
            exit_code: if repeat_ok { 0 } else { 8 },
        },
    );

    // Control 5: Per-lot & per-debtor debit-credit reconciliation
    let recon = reconcile_lot_and_debtor_ledger(&expected_ledger, &observed_ledger);
    let recon_ok = recon.is_ok();
    let recon_err = recon.as_ref().err().map(|e| format!("{e}"));
    if let Err(ref m) = recon {
        record_fail(&m.field);
    }
    write_ndjson(
        &ndjson_log,
        ts,
        &RowLog {
            case: &format!("{}:lot_debtor_reconciliation", mode.as_str()),
            input_bytes: snap_digest.to_hex().as_bytes(),
            expected: "per_lot_and_per_debtor_exact_match",
            observed: if recon_ok {
                "exact_match"
            } else {
                "mismatch_caught"
            },
            invoices: observed_ledger.invoices.len(),
            payments: observed_ledger.applied_payments.len(),
            elapsed_ms: now_us().saturating_sub(started_us) / 1_000,
            first_mismatch: recon_err.as_deref(),
            exit_code: if recon_ok { 0 } else { 8 },
        },
    );

    // Control 6: Hand-calculated ending rights oracle
    let summary = observed_ledger.ending_rights().unwrap();
    let want_net = if mode == Mode::PlantedWrongExpectation {
        167_501
    } else {
        167_500
    };
    let hand_ok = summary.sold_dry_tonnes == Ratio::new(25, 1).unwrap()
        && summary.remaining_unsold_dry_tonnes == Ratio::new(5, 1).unwrap()
        && summary.evaporated_water_tonnes == Ratio::new(25, 3).unwrap()
        && summary.total_billed_cents == 151_000
        && summary.total_collected_cents == 70_000
        && summary.total_receivable_cents == 81_000
        && summary.total_residue_billed_cents == 16_500
        && summary.shared_credit_used_cents == 97_500
        && summary.shared_credit_headroom_cents == 102_500
        && summary.consolidated_owner_net_cents == want_net;
    if !hand_ok {
        record_fail("hand_calculated_ending_rights");
    }
    write_ndjson(
        &ndjson_log,
        ts,
        &RowLog {
            case: &format!("{}:ending_rights_hand_oracle", mode.as_str()),
            input_bytes: b"opening=30dry,sold=25dry,net=167500c",
            expected: &format!("sold=25,rem=5,headroom=102500,net={want_net}"),
            observed: &format!(
                "sold={}/{},rem={}/{},headroom={},net={}",
                summary.sold_dry_tonnes.num(),
                summary.sold_dry_tonnes.den(),
                summary.remaining_unsold_dry_tonnes.num(),
                summary.remaining_unsold_dry_tonnes.den(),
                summary.shared_credit_headroom_cents,
                summary.consolidated_owner_net_cents,
            ),
            invoices: observed_ledger.invoices.len(),
            payments: observed_ledger.applied_payments.len(),
            elapsed_ms: now_us().saturating_sub(started_us) / 1_000,
            first_mismatch: (!hand_ok).then_some("hand_calculated_ending_rights"),
            exit_code: if hand_ok { 0 } else { 8 },
        },
    );

    let norm = obj([
        (
            "consolidated_owner_net_cents",
            Value::Int(i128::from(summary.consolidated_owner_net_cents)),
        ),
        (
            "debtor_a_receivable_cents",
            Value::Int(i128::from(
                summary
                    .receivable_by_debtor
                    .get("DEBTOR-A")
                    .copied()
                    .unwrap_or(0),
            )),
        ),
        (
            "debtor_b_receivable_cents",
            Value::Int(i128::from(
                summary
                    .receivable_by_debtor
                    .get("DEBTOR-B")
                    .copied()
                    .unwrap_or(0),
            )),
        ),
        ("failures", Value::Int(i128::from(failures))),
        (
            "first_mismatch_field",
            first_mismatch_field
                .as_deref()
                .map_or(Value::Null, Value::str),
        ),
        ("mode", Value::str(mode.as_str())),
        (
            "remaining_unsold_dry_num",
            Value::Int(i128::from(summary.remaining_unsold_dry_tonnes.num())),
        ),
        (
            "shared_credit_headroom_cents",
            Value::Int(i128::from(summary.shared_credit_headroom_cents)),
        ),
        ("version", Value::str(RUNNER_VERSION)),
    ]);
    fs::write(&norm_out, canonical::encode(&norm).unwrap()).unwrap();

    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(8)
    }
}
