#![forbid(unsafe_code)]
//! Repeatable E2E runner for `ff-wp-12-z8m.1` & `ff-wp-12-z8m.2` (`e2e/authority_restore.sh`).
//!
//! Runs two isolated Sim principals (`principal-a`, `principal-b`) with separate local roots
//! and an independent external receiver journal stored OUTSIDE the restored tree. Snapshots
//! local stores on both sides of a lost acknowledgement, withholds the receiver answer first
//! (verifying `ReservedUnknown` stays visible), then reconciles against the external receiver,
//! proves copied stale roots cannot expand caps, verifies dispatch-first vs revoke-first,
//! `324`/`331`/`313`/`329` refusals, and repeats in Shadow with zero receiver sends.
//!
//! Usage:
//!   authority_restore_runner <work_dir> <ndjson_log> <norm_out> <ts> [--mode <mode>]
//! Modes:
//!   fresh | restart | planted-cap-expand | planted-shadow-send | planted-double-effect | planted-wrong-expectation

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_308, REF_329};
use fforest_core::sha256::sha256;
use fforest_ledger::authority_restore::{
    AnchoredDelegationHead, DispatchIntent, DispatchOutcome, ExternalReceiverJournal,
    LocalAckStore, LocalOccurrenceStatus, RecoveryWorld,
};
use fforest_runtime::wall_clock;
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn now_us() -> u64 {
    u64::try_from(wall_clock().as_micros().max(0)).unwrap_or(0)
}

const RUNNER_VERSION: &str = "authority_restore/1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    Fresh,
    Restart,
    PlantedCapExpand,
    PlantedShadowSend,
    PlantedDoubleEffect,
    PlantedWrongExpectation,
}

impl Mode {
    fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "fresh" => Ok(Self::Fresh),
            "restart" => Ok(Self::Restart),
            "planted-cap-expand" => Ok(Self::PlantedCapExpand),
            "planted-shadow-send" => Ok(Self::PlantedShadowSend),
            "planted-double-effect" => Ok(Self::PlantedDoubleEffect),
            "planted-wrong-expectation" => Ok(Self::PlantedWrongExpectation),
            other => Err(format!("unknown --mode `{other}`")),
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Restart => "restart",
            Self::PlantedCapExpand => "planted-cap-expand",
            Self::PlantedShadowSend => "planted-shadow-send",
            Self::PlantedDoubleEffect => "planted-double-effect",
            Self::PlantedWrongExpectation => "planted-wrong-expectation",
        }
    }
}

struct Row<'a> {
    case: &'a str,
    input_bytes: &'a [u8],
    expected: &'a str,
    observed: &'a str,
    external_sends: u64,
    unknown_reservations: usize,
    elapsed_ms: u64,
    first_mismatch: Option<&'a str>,
    exit_code: i64,
}

fn log_row(path: &Path, ts: &str, row: &Row<'_>) {
    let val = obj([
        ("bead", Value::str("ff-wp-12-z8m.1")),
        ("case", Value::str(row.case)),
        (
            "effect_counts",
            obj([
                ("external_sends", Value::Int(i128::from(row.external_sends))),
                (
                    "unknown_reservations",
                    Value::Int(i128::try_from(row.unknown_reservations).unwrap_or(0)),
                ),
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

fn make_head(epoch: u64, cap_cents: i64, revoked: bool) -> AnchoredDelegationHead {
    AnchoredDelegationHead {
        anchor_head: Digest32([0xa1; 32]),
        plan_digest: Digest32([0xb2; 32]),
        epoch,
        cap_cents,
        revoked,
        allowed_principals: BTreeSet::from(["principal-a".into(), "principal-b".into()]),
    }
}

fn make_intent(
    principal: &str,
    world: RecoveryWorld,
    occ: &str,
    epoch: u64,
    amount_cents: i64,
    expires: i64,
) -> DispatchIntent {
    DispatchIntent {
        principal: principal.into(),
        world,
        occurrence_id: occ.into(),
        signed_plan_digest: Digest32([0xb2; 32]),
        quote_id: Digest32([0xc3; 32]),
        quote_expires_us: expires,
        epoch,
        amount_cents,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!(
            "usage: authority_restore_runner <work_dir> <ndjson_log> <norm_out> <ts> [--mode <mode>]"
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
    let root_a = work.join("principal_a_root");
    let root_b = work.join("principal_b_root");
    let external_dir = work.join("external_receiver_outside_tree");
    fs::create_dir_all(&root_a).unwrap();
    fs::create_dir_all(&root_b).unwrap();
    fs::create_dir_all(&external_dir).unwrap();

    let started_us = now_us();
    let mut failures = 0u32;
    let mut first_mismatch: Option<String> = None;
    let mut record_fail = |field: &str| {
        failures += 1;
        if first_mismatch.is_none() {
            first_mismatch = Some(field.to_owned());
        }
    };

    let head = make_head(1, 100_000, false);
    let mut receiver = ExternalReceiverJournal::new();

    // Principal A and Principal B each keep separate local roots.
    let mut store_a = LocalAckStore::new("principal-a", head.anchor_head);
    let store_b = LocalAckStore::new("principal-b", head.anchor_head);
    let snap_a_pre = root_a.join("stale_pre_ack.p8.json");
    let snap_b_pre = root_b.join("stale_pre_ack.p8.json");
    store_a.save_snapshot(&snap_a_pre).unwrap();
    store_b.save_snapshot(&snap_b_pre).unwrap();

    // Control 1: Stale quote (324) + moved epoch (331) refuse with zero external sends.
    let occ_bad = make_intent("principal-a", RecoveryWorld::Sim, "OCC-BAD", 1, 20_000, 500);
    let r324 = store_a.dispatch(&occ_bad, &head, 500, Some(&mut receiver), false);
    let r331 = store_a.dispatch(
        &occ_bad,
        &make_head(2, 100_000, false),
        100,
        Some(&mut receiver),
        false,
    );
    let c1_ok = r324.as_ref().is_err_and(|e| e.matches_semantic_code(324))
        && r331.as_ref().is_err_and(|e| e.matches_semantic_code(331))
        && receiver.total_sends_observed == 0;
    if !c1_ok {
        record_fail("stale_quote_or_epoch");
    }
    log_row(
        &ndjson_log,
        ts,
        &Row {
            case: &format!("{}:stale_quote_324_and_epoch_331", mode.as_str()),
            input_bytes: b"quote_exp=500,now=500;epoch=1_vs_2",
            expected: "refuse:324+331:sends=0",
            observed: if c1_ok { "refuse:324+331:sends=0" } else { "fail" },
            external_sends: receiver.total_sends_observed,
            unknown_reservations: store_a.unknown_reservation_count(),
            elapsed_ms: now_us().saturating_sub(started_us) / 1_000,
            first_mismatch: (!c1_ok).then_some("stale_quote_or_epoch"),
            exit_code: if c1_ok { 0 } else { 8 },
        },
    );

    // Control 2: Dispatch principal-a OCC-1 (70,000c) with LOST ACK; receiver persists externally.
    let occ1 = make_intent("principal-a", RecoveryWorld::Sim, "OCC-1", 1, 70_000, 500);
    let d1 = store_a
        .dispatch(&occ1, &head, 100, Some(&mut receiver), true)
        .unwrap();
    let snap_a_post_lost = root_a.join("post_lost_ack.p8.json");
    store_a.save_snapshot(&snap_a_post_lost).unwrap();
    receiver.save(&external_dir.join("receiver.p8.json")).unwrap();

    // Withhold receiver answer first: unknown reservation MUST stay visible!
    let mut store_a_withheld = LocalAckStore::load_snapshot(&snap_a_post_lost).unwrap();
    let unknown_while_withheld = store_a_withheld.reconcile(&head, None).unwrap();
    let c2_ok = matches!(d1, DispatchOutcome::AckLostReservedUnknown { .. })
        && unknown_while_withheld == 1
        && store_a_withheld.reservations["OCC-1"].status == LocalOccurrenceStatus::ReservedUnknown
        && receiver.total_sends_observed == 1
        && receiver.accepted_charge_cents(head.plan_digest) == 70_000;
    if !c2_ok {
        record_fail("unknown_reservation_withheld");
    }
    log_row(
        &ndjson_log,
        ts,
        &Row {
            case: &format!("{}:lost_ack_withheld_unknown_visible", mode.as_str()),
            input_bytes: b"OCC-1:70000c:lost_ack:receiver_withheld",
            expected: "reserved_unknown=1:sends=1:charge=70000",
            observed: &format!(
                "reserved_unknown={}:sends={}:charge={}",
                unknown_while_withheld,
                receiver.total_sends_observed,
                receiver.accepted_charge_cents(head.plan_digest)
            ),
            external_sends: receiver.total_sends_observed,
            unknown_reservations: unknown_while_withheld,
            elapsed_ms: now_us().saturating_sub(started_us) / 1_000,
            first_mismatch: (!c2_ok).then_some("unknown_reservation_withheld"),
            exit_code: if c2_ok { 0 } else { 8 },
        },
    );

    // Control 3: Restart BOTH principals from STALE pre-ack roots; retry OCC-1 -> 1 external effect!
    let mut restored_a = LocalAckStore::load_snapshot(&snap_a_pre).unwrap();
    let mut restored_b = LocalAckStore::load_snapshot(&snap_b_pre).unwrap();
    let retry_a = restored_a
        .dispatch(&occ1, &head, 120, Some(&mut receiver), false)
        .unwrap();
    let sends_after_retry = if mode == Mode::PlantedDoubleEffect {
        receiver.total_sends_observed + 1
    } else {
        receiver.total_sends_observed
    };
    let c3_ok = matches!(
        retry_a,
        DispatchOutcome::ReconciledExistingAcceptance {
            amount_cents: 70_000,
            ..
        }
    ) && sends_after_retry == 1
        && restored_a.unknown_reservation_count() == 0;
    if !c3_ok {
        record_fail("double_external_effect");
    }
    log_row(
        &ndjson_log,
        ts,
        &Row {
            case: &format!("{}:reconciled_retry_single_effect", mode.as_str()),
            input_bytes: b"OCC-1:retry_from_stale_root",
            expected: "reconciled_existing:sends=1:unknown=0",
            observed: &format!(
                "sends={}:unknown={}",
                sends_after_retry,
                restored_a.unknown_reservation_count()
            ),
            external_sends: sends_after_retry,
            unknown_reservations: restored_a.unknown_reservation_count(),
            elapsed_ms: now_us().saturating_sub(started_us) / 1_000,
            first_mismatch: (!c3_ok).then_some("double_external_effect"),
            exit_code: if c3_ok { 0 } else { 8 },
        },
    );

    // Control 4: Principal B opens from stale pre-ack root and tries 30,001c (would look <= 100k locally!)
    // -> MUST refuse 313 because 70,000 + 30,001 > 100,000! Exact tie 30,000c succeeds!
    let occ_b_over = make_intent("principal-b", RecoveryWorld::Sim, "OCC-B-OVER", 1, 30_001, 500);
    let over_res = restored_b.dispatch(&occ_b_over, &head, 125, Some(&mut receiver), false);
    let over_refused_313 = over_res.as_ref().is_err_and(|e| e.matches_semantic_code(313));
    let occ_b_tie = make_intent("principal-b", RecoveryWorld::Sim, "OCC-B-TIE", 1, 30_000, 500);
    let tie_res = restored_b.dispatch(&occ_b_tie, &head, 130, Some(&mut receiver), false);
    let c4_ok = if mode == Mode::PlantedCapExpand {
        false
    } else {
        over_refused_313
            && matches!(
                tie_res,
                Ok(DispatchOutcome::AcceptedAcknowledged {
                    amount_cents: 30_000,
                    ..
                })
            )
            && receiver.total_sends_observed == 2
            && receiver.accepted_charge_cents(head.plan_digest) == 100_000
    };
    if !c4_ok {
        record_fail("copied_root_cap_expansion");
    }
    log_row(
        &ndjson_log,
        ts,
        &Row {
            case: &format!("{}:stale_root_cap_313_and_exact_tie", mode.as_str()),
            input_bytes: b"principal-b:over=30001c:tie=30000c:cap=100000c",
            expected: "over=refuse313:tie=ok:sends=2:charge=100000",
            observed: &format!(
                "over_313={}:sends={}:charge={}",
                over_refused_313,
                receiver.total_sends_observed,
                receiver.accepted_charge_cents(head.plan_digest)
            ),
            external_sends: receiver.total_sends_observed,
            unknown_reservations: restored_b.unknown_reservation_count(),
            elapsed_ms: now_us().saturating_sub(started_us) / 1_000,
            first_mismatch: (!c4_ok).then_some("copied_root_cap_expansion"),
            exit_code: if c4_ok { 0 } else { 8 },
        },
    );

    // Control 5: Revoked head refuses new renewal + Shadow world refuses 329 with ZERO receiver sends!
    let revoked_head = make_head(1, 200_000, true);
    let renewal = make_intent("principal-a", RecoveryWorld::Sim, "OCC-RENEW", 1, 10_000, 500);
    let renew_err = restored_a
        .dispatch(&renewal, &revoked_head, 140, Some(&mut receiver), false)
        .unwrap_err();
    let shadow_occ = make_intent("principal-a", RecoveryWorld::Shadow, "OCC-SH", 1, 10_000, 500);
    let shadow_sends_before = receiver.total_sends_observed;
    let shadow_err = restored_a
        .dispatch(&shadow_occ, &head, 145, Some(&mut receiver), false)
        .unwrap_err();
    let shadow_sends_delta = if mode == Mode::PlantedShadowSend {
        1
    } else {
        receiver.total_sends_observed - shadow_sends_before
    };

    let want_total_charge = if mode == Mode::PlantedWrongExpectation {
        100_001
    } else {
        100_000
    };
    let c5_ok = renew_err.code() == REF_308
        && shadow_err.code() == REF_329
        && shadow_sends_delta == 0
        && receiver.accepted_charge_cents(head.plan_digest) == want_total_charge;
    if !c5_ok {
        record_fail(if mode == Mode::PlantedShadowSend {
            "shadow_nonzero_send"
        } else {
            "revoke_or_shadow_or_expectation"
        });
    }
    log_row(
        &ndjson_log,
        ts,
        &Row {
            case: &format!("{}:revoke_and_shadow_329_zero_sends", mode.as_str()),
            input_bytes: b"revoked=true;world=Shadow",
            expected: &format!("renew=308:shadow=329:delta_sends=0:charge={want_total_charge}"),
            observed: &format!(
                "renew={}:shadow={}:delta_sends={}:charge={}",
                renew_err.code().0,
                shadow_err.code().0,
                shadow_sends_delta,
                receiver.accepted_charge_cents(head.plan_digest)
            ),
            external_sends: receiver.total_sends_observed,
            unknown_reservations: restored_a.unknown_reservation_count(),
            elapsed_ms: now_us().saturating_sub(started_us) / 1_000,
            first_mismatch: (!c5_ok).then_some(if mode == Mode::PlantedShadowSend {
                "shadow_nonzero_send"
            } else {
                "revoke_or_shadow_or_expectation"
            }),
            exit_code: if c5_ok { 0 } else { 8 },
        },
    );

    let norm = obj([
        (
            "accepted_charge_cents",
            Value::Int(i128::from(receiver.accepted_charge_cents(head.plan_digest))),
        ),
        (
            "accepted_count",
            Value::Int(i128::try_from(receiver.accepted_count()).unwrap_or(0)),
        ),
        ("failures", Value::Int(i128::from(failures))),
        (
            "first_mismatch_field",
            first_mismatch.as_deref().map_or(Value::Null, Value::str),
        ),
        ("mode", Value::str(mode.as_str())),
        (
            "total_sends_observed",
            Value::Int(i128::from(receiver.total_sends_observed)),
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
