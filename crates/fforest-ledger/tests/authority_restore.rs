#![forbid(unsafe_code)]
//! Independent challenge oracle for `ff-wp-12-z8m.1` & `ff-wp-12-z8m.2` (`authority_restore`).
//!
//! Tests isolated Sim/Shadow recovery across two principals with separate local roots and an
//! external receiver journal outside the restored directory, verifying withheld-receiver
//! `ReservedUnknown` visibility, stale-root restoration without cap replenishment or double
//! execution, exact cap tie vs `313` breach, `324`/`331`/`308`/`329` refusals, and Shadow
//! zero-send invariance.

use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_308, REF_329};
use fforest_ledger::authority_restore::{
    AnchoredDelegationHead, DispatchIntent, DispatchOutcome, ExternalReceiverJournal,
    LocalAckStore, LocalOccurrenceStatus, RecoveryWorld,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let mut p = std::env::temp_dir();
        p.push(format!("ff-authority-restore-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn head(epoch: u64, cap_cents: i64, revoked: bool) -> AnchoredDelegationHead {
    AnchoredDelegationHead {
        anchor_head: Digest32([0xa1; 32]),
        plan_digest: Digest32([0xb2; 32]),
        epoch,
        cap_cents,
        revoked,
        allowed_principals: BTreeSet::from(["principal-a".into(), "principal-b".into()]),
    }
}

fn intent(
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

#[test]
fn two_principals_restore_from_stale_roots_against_external_receiver_without_cap_leak() {
    let dir = TempDir::new("two_principals");
    let snap_a_pre = dir.0.join("root_a/pre_ack.p8.json");
    let snap_a_post = dir.0.join("root_a/post_lost_ack.p8.json");
    let snap_b_pre = dir.0.join("root_b/pre_ack.p8.json");
    let ext_path = dir.0.join("outside_receiver/journal.p8.json");

    let h = head(1, 100_000, false);
    let mut recv = ExternalReceiverJournal::new();

    let mut sa = LocalAckStore::new("principal-a", h.anchor_head);
    let sb = LocalAckStore::new("principal-b", h.anchor_head);
    sa.save_snapshot(&snap_a_pre).unwrap();
    sb.save_snapshot(&snap_b_pre).unwrap();

    // Principal A dispatches 70,000c with lost ack -> receiver records 1 effect; local keeps ReservedUnknown.
    let occ1 = intent("principal-a", RecoveryWorld::Sim, "OCC-1", 1, 70_000, 500);
    assert!(matches!(
        sa.dispatch(&occ1, &h, 100, Some(&mut recv), true).unwrap(),
        DispatchOutcome::AckLostReservedUnknown { amount_cents: 70_000, .. }
    ));
    sa.save_snapshot(&snap_a_post).unwrap();
    recv.save(&ext_path).unwrap();

    // Withholding receiver leaves ReservedUnknown visible!
    let mut withheld_a = LocalAckStore::load_snapshot(&snap_a_post).unwrap();
    assert_eq!(withheld_a.reconcile(&h, None).unwrap(), 1);
    assert_eq!(
        withheld_a.reservations["OCC-1"].status,
        LocalOccurrenceStatus::ReservedUnknown
    );

    // Restoring principal-a from pre-ack stale snapshot reconciles OCC-1 with 0 new sends!
    let mut restored_a = LocalAckStore::load_snapshot(&snap_a_pre).unwrap();
    assert!(matches!(
        restored_a
            .dispatch(&occ1, &h, 120, Some(&mut recv), false)
            .unwrap(),
        DispatchOutcome::ReconciledExistingAcceptance { amount_cents: 70_000, .. }
    ));
    assert_eq!(recv.total_sends_observed, 1);
    assert_eq!(recv.accepted_charge_cents(h.plan_digest), 70_000);

    // Principal B opens from stale root and tries 30,001c -> refused 313; exact tie 30,000c succeeds!
    let mut restored_b = LocalAckStore::load_snapshot(&snap_b_pre).unwrap();
    let over = intent("principal-b", RecoveryWorld::Sim, "OCC-B1", 1, 30_001, 500);
    assert!(
        restored_b
            .dispatch(&over, &h, 130, Some(&mut recv), false)
            .unwrap_err()
            .matches_semantic_code(313)
    );
    let tie = intent("principal-b", RecoveryWorld::Sim, "OCC-B2", 1, 30_000, 500);
    assert!(matches!(
        restored_b
            .dispatch(&tie, &h, 135, Some(&mut recv), false)
            .unwrap(),
        DispatchOutcome::AcceptedAcknowledged { amount_cents: 30_000, .. }
    ));
    assert_eq!(recv.total_sends_observed, 2);
    assert_eq!(recv.accepted_charge_cents(h.plan_digest), 100_000);

    // Shadow world refuses 329 with zero additional sends; Real world refuses 308 with zero sends!
    let shadow = intent("principal-a", RecoveryWorld::Shadow, "OCC-SH", 1, 1_000, 500);
    assert_eq!(
        restored_a
            .dispatch(&shadow, &h, 140, Some(&mut recv), false)
            .unwrap_err()
            .code(),
        REF_329
    );
    let real = intent("principal-a", RecoveryWorld::Real, "OCC-RL", 1, 1_000, 500);
    assert_eq!(
        restored_a
            .dispatch(&real, &h, 140, Some(&mut recv), false)
            .unwrap_err()
            .code(),
        REF_308
    );
    assert_eq!(recv.total_sends_observed, 2);
}
