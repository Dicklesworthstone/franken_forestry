#![forbid(unsafe_code)]
//! `BD-306` E2E probe for `e2e/dry_run.sh` (`INV-SURF-6`: dry-run purity, confirm digest,
//! superseded citation `PlanInvalidated` `214`/6, `Unknown` exit 9, changed intent amend / `314`/6).

use fforest_cli::dispatch::{
    DispatchLedgerFixture, PreparedPlan, dispatch_argv, occurrence_id_for_key,
    request_digest_of_argv,
};
use fforest_cli::envelope::Data;
use fforest_cli::occurrence::{FixtureOccurrenceStore, OccurrenceStore};
use fforest_core::authz::m1_subset::EffectState;
use fforest_core::ids::{
    Digest32, FamilyDigest, HostId, TruthCommitment, TypedId, VerbId, WorldId, WorldKind,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::time::ForestTime;
use std::ffi::OsString;
use std::process::ExitCode;

fn os_argv(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x51; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x52; 32])),
            Digest32([0x53; 32]),
            vec![],
            HostId("sealer-1".to_owned()),
        )
        .expect("truth"),
    }
}

fn fixed_time() -> ForestTime {
    ForestTime::from_micros(1_767_225_600_000_000)
}

fn claim_id() -> TypedId {
    TypedId::new(format!("C-{}", Digest32([0x07; 32]).to_hex())).expect("C")
}

fn main() -> ExitCode {
    let step = std::env::args().nth(1).unwrap_or_default();
    let world = sim_world();
    let mut ledger = DispatchLedgerFixture::default();
    ledger.cited_claims.insert(claim_id(), Digest32([0x11; 32]));
    let mut store = FixtureOccurrenceStore::new();

    match step.as_str() {
        "dry-run" => {
            let before = ledger.snapshot(store.snapshot_count());
            let out = dispatch_argv(
                &os_argv(&["effect", "prepare", "--key", "k1", "--intent", "plan-a", "--dry-run"]),
                &world,
                fixed_time(),
                None,
                &mut ledger,
                &mut store,
            );
            let unchanged = ledger.snapshot(store.snapshot_count()) == before;
            println!(
                "{{\"ok\":{},\"head_unchanged\":{},\"confirm_digest\":\"{}\"}}",
                out.exit_code == 0 && unchanged,
                unchanged,
                out.confirm_digest.unwrap_or(Digest32([0; 32])).to_hex()
            );
            ExitCode::from(if out.exit_code == 0 && unchanged { 0 } else { 8 })
        }
        "confirm-ok" => {
            let dry = dispatch_argv(
                &os_argv(&["effect", "prepare", "--key", "k1", "--intent", "plan-a", "--dry-run"]),
                &world,
                fixed_time(),
                None,
                &mut ledger,
                &mut store,
            );
            let dig = dry.confirm_digest.expect("dig");
            let plan = PreparedPlan::build(
                VerbId("effect prepare".to_owned()),
                Digest32(hash_bytes(b"plan-a").0),
                ledger.cited_claims.clone(),
            );
            let out = dispatch_argv(
                &os_argv(&["effect", "execute", "--key", "k1", "--confirm", &dig.to_hex()]),
                &world,
                fixed_time(),
                Some(&plan),
                &mut ledger,
                &mut store,
            );
            println!(
                "{{\"ok\":true,\"exit\":{},\"handler_calls\":{}}}",
                out.exit_code, ledger.handler_calls
            );
            ExitCode::from(out.exit_code)
        }
        "superseded-214" => {
            let dry = dispatch_argv(
                &os_argv(&["effect", "prepare", "--key", "k1", "--intent", "plan-a", "--dry-run"]),
                &world,
                fixed_time(),
                None,
                &mut ledger,
                &mut store,
            );
            let dig = dry.confirm_digest.expect("dig");
            let plan = PreparedPlan::build(
                VerbId("effect prepare".to_owned()),
                Digest32(hash_bytes(b"plan-a").0),
                ledger.cited_claims.clone(),
            );
            ledger.supersede_claim(claim_id(), Digest32([0x22; 32]));
            let out = dispatch_argv(
                &os_argv(&["effect", "execute", "--key", "k1", "--confirm", &dig.to_hex()]),
                &world,
                fixed_time(),
                Some(&plan),
                &mut ledger,
                &mut store,
            );
            let code = out
                .envelope
                .refusal
                .as_ref()
                .map(|r| r.code().to_string())
                .unwrap_or_default();
            let stale_eq_changed = match (&out.envelope.refusal, &out.envelope.data) {
                (Some(r), Data::Plan(inv)) => r.stale_refs() == inv.changed.as_slice() && inv.fresh_plan.is_some(),
                _ => false,
            };
            println!(
                "{{\"ok\":false,\"code\":\"{}\",\"exit\":{},\"stale_eq_changed\":{},\"next_actions\":{}}}",
                code,
                out.exit_code,
                stale_eq_changed,
                out.envelope.next_actions.len()
            );
            ExitCode::from(out.exit_code)
        }
        "unknown-retry-9" => {
            let argv = os_argv(&["effect", "prepare", "--key", "k-unk", "--intent", "same"]);
            let occ_id = occurrence_id_for_key(&world, "k-unk");
            store.seed_state(
                occ_id,
                EffectState::Unknown,
                Digest32(hash_bytes(b"same").0),
                request_digest_of_argv(&argv),
                b"{}".to_vec(),
                0,
            );
            let out = dispatch_argv(&argv, &world, fixed_time(), None, &mut ledger, &mut store);
            println!(
                "{{\"ok\":false,\"state\":\"unknown\",\"exit\":{},\"handler_calls\":{}}}",
                out.exit_code, ledger.handler_calls
            );
            ExitCode::from(out.exit_code)
        }
        "changed-prepared" => {
            let _ = dispatch_argv(
                &os_argv(&["effect", "prepare", "--key", "k-chg", "--intent", "v1"]),
                &world,
                fixed_time(),
                None,
                &mut ledger,
                &mut store,
            );
            let out = dispatch_argv(
                &os_argv(&["effect", "prepare", "--key", "k-chg", "--intent", "v2"]),
                &world,
                fixed_time(),
                None,
                &mut ledger,
                &mut store,
            );
            let occ_id = occurrence_id_for_key(&world, "k-chg");
            let hist_len = store.record(&occ_id).map_or(0, |r| r.intent_history.len());
            println!(
                "{{\"ok\":true,\"amended\":true,\"history_len\":{},\"exit\":{}}}",
                hist_len, out.exit_code
            );
            ExitCode::from(out.exit_code)
        }
        "changed-reserved-314" => {
            let occ_id = occurrence_id_for_key(&world, "k-res");
            store.seed_state(
                occ_id,
                EffectState::Reserved,
                Digest32(hash_bytes(b"v1").0),
                Digest32([0x01; 32]),
                b"{}".to_vec(),
                0,
            );
            let out = dispatch_argv(
                &os_argv(&["effect", "prepare", "--key", "k-res", "--intent", "v2"]),
                &world,
                fixed_time(),
                None,
                &mut ledger,
                &mut store,
            );
            let code = out
                .envelope
                .refusal
                .as_ref()
                .map(|r| r.code().to_string())
                .unwrap_or_default();
            println!(
                "{{\"ok\":false,\"code\":\"{}\",\"exit\":{}}}",
                code, out.exit_code
            );
            ExitCode::from(out.exit_code)
        }
        _ => {
            eprintln!("unknown step: {step}");
            ExitCode::from(2)
        }
    }
}
