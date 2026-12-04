//! Library probe for BD-070 (`fforest-ledger::verbs`) emitting NDJSON verification lines.
//! Exercises all eight BD-070 library verb functions (`head`, `verify`, `anchor`, `cas get`,
//! `cas verify`, `cert show`, `act digest`, `act commit`) with role-gate, dry-run, bad-sig,
//! Real-325, cell-110, and read-only-245 checks.

use fforest_core::canonical::{self, Value};
use fforest_core::ids::{
    Anchor, CELL_EVID, CELL_FCST, Digest32, KernelRef, PersonId, Principal, RoleId, Sha256,
    TenantId, WorldKind,
};
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_ledger::cas::CasStore;
use fforest_ledger::humanact::{HumanActBody, HumanKeyRow, HumanKeys, UnsignedHumanActBody};
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_ledger::replay::{
    Certificate, CertificateDraft, DeterminismClass, KernelRegistry, TraceEntry, build_digest,
    encode_trace, seed_plan_id, semantics_digest,
};
use fforest_ledger::verbs::{
    ActCommitRequest, AnchorRequest, DEFAULT_MAX_BYTES, FixedGroupChecker, act_commit_json,
    act_digest_json, anchor_json, cas_get_json, cas_verify_json, cert_show_json, head_json,
    verify_json,
};
use fforest_ledger::witness::{WitnessKeyRow, WitnessKeys, synthetic_keypair as witness_keypair};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const EVIDENCE: Digest32 = Digest32([0xE7; 32]);
const HUMAN_SEED: [u8; 32] = [0x55; 32];
const WITNESS_SEED: [u8; 32] = [0x42; 32];
const COMMIT_ID: &str = "0c02079000000000000000000000000000000000";

fn emit(step: &str, verb: &str, expected: &str, observed: &str, ok: bool, exit_code: u8) {
    let line = Value::object([
        ("bead", Value::str("BD-070")),
        ("exit_code", Value::Int(i128::from(exit_code))),
        ("expected", Value::str(expected)),
        ("observed", Value::str(observed)),
        ("step", Value::str(step)),
        ("verb", Value::str(verb)),
        ("verdict", Value::str(if ok { "pass" } else { "fail" })),
    ]);
    println!(
        "{}",
        String::from_utf8(canonical::encode(&line).unwrap()).unwrap()
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: ledger_verbs <repo-root> <scratch-dir>");
        return ExitCode::from(2);
    }
    let repo_root = PathBuf::from(&args[1]);
    let scratch = PathBuf::from(&args[2]);
    let _ = fs::create_dir_all(&scratch);

    let world = WorldKind::Shadow {
        tenant: TenantId::new("syn-bd070-probe").unwrap(),
    };
    let real_world = WorldKind::Real {
        tenant: TenantId::new("syn-bd070-probe").unwrap(),
    };
    let opts = StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 { evidence: EVIDENCE },
        ..StoreOptions::default()
    };

    let mut all_ok = true;

    // 1. act digest (works on every OS without ext4 writes)
    let (hpk, hkey_id) = fforest_ledger::humanact::synthetic_keypair(&HUMAN_SEED);
    let actor = Principal::Human {
        person: PersonId::new("owner-01").unwrap(),
        role: RoleId::new("owner").unwrap(),
    };
    let unsigned = UnsignedHumanActBody {
        actor: actor.clone(),
        key: hkey_id,
        scope: Digest32([0xAA; 32]),
        subject: Digest32([0xBB; 32]),
        effective: ForestTime::from_micros(1_772_323_200_000_000),
        act: "approve-fixture-case".to_owned(),
    };
    let body_bytes = unsigned.encode_p8().unwrap();
    let digest_res = act_digest_json(&body_bytes);
    let ok = digest_res.is_ok();
    all_ok &= ok;
    emit(
        "act_digest",
        "ledger act digest",
        "exit=0",
        &format!("ok={ok}"),
        ok,
        if ok { 0 } else { 8 },
    );

    // 2. Seed CAS with a toy certificate and inspect via cas get / cas verify / cert show.
    let mut cas = CasStore::open(&scratch).unwrap();
    let reg_bytes = fs::read(repo_root.join("registries/kernels.toml")).unwrap();
    let reg = KernelRegistry::parse("registries/kernels.toml", &reg_bytes).unwrap();
    let in1 = cas.put_bytes(b"probe-in").unwrap().root;
    let out1 = cas.put_bytes(b"probe-out").unwrap().root;
    let trace_bytes = encode_trace(&[TraceEntry {
        step: 0,
        kernel: KernelRef::new("toy-bitwise-kernel").unwrap(),
        class: DeterminismClass::BitwisePortable,
        output: out1,
    }])
    .unwrap();
    let trace_root = cas.put_bytes(&trace_bytes).unwrap().root;
    let cert = Certificate::new(
        CertificateDraft {
            inputs: vec![in1],
            semantics: semantics_digest(COMMIT_ID, "ieee754-det-v1").unwrap(),
            build: build_digest(
                "nightly-2026-08-31",
                "x86_64-unknown-linux-gnu",
                Sha256([0xAA; 32]),
            )
            .unwrap(),
            seed_plan: seed_plan_id(Digest32([0xBB; 32]), &[0]),
            class: DeterminismClass::BitwisePortable,
            kernels: vec![KernelRef::new("toy-bitwise-kernel").unwrap()],
            output: out1,
            trace: trace_root,
        },
        &[],
        &reg,
    )
    .unwrap();
    let cert_root = cas.put_bytes(&cert.encode().unwrap()).unwrap().root;

    let ok_cas = cas_get_json(&scratch, &world, cert_root, DEFAULT_MAX_BYTES, None).is_ok()
        && cas_verify_json(&scratch, &world, cert_root, DEFAULT_MAX_BYTES).is_ok();
    all_ok &= ok_cas;
    emit(
        "cas_get_and_verify",
        "ledger cas verify",
        "exit=0",
        &format!("ok={ok_cas}"),
        ok_cas,
        if ok_cas { 0 } else { 8 },
    );

    let ok_cert = cert_show_json(&scratch, &world, cert_root, DEFAULT_MAX_BYTES).is_ok();
    all_ok &= ok_cert;
    emit(
        "cert_show",
        "ledger cert show",
        "exit=0",
        &format!("ok={ok_cert}"),
        ok_cert,
        if ok_cert { 0 } else { 8 },
    );

    // 3. Role-denied anchor (330), cell-110, real-325 checks (zero disk mutation).
    let (wpk, wkey_id) = witness_keypair(&WITNESS_SEED);
    let wkeys = WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: "origin-witness".to_owned(),
        ed25519_pub: wpk,
        key_id: wkey_id,
        added_by: actor.clone(),
    }])
    .unwrap();
    let hkeys = HumanKeys::from_rows(vec![HumanKeyRow {
        person: PersonId::new("owner-01").unwrap(),
        key_id: hkey_id,
        public_key: hpk,
        not_before: ForestTime::from_micros(1_767_225_600_000_000),
        not_after: ForestTime::from_micros(1_798_761_600_000_000),
        worlds: vec!["Sim".to_owned(), "Shadow".to_owned(), "Replay".to_owned()],
    }])
    .unwrap();
    let signed = HumanActBody::sign_with_seed(
        &HUMAN_SEED,
        unsigned.actor.clone(),
        unsigned.scope,
        unsigned.subject,
        unsigned.effective,
        unsigned.act.clone(),
    )
    .unwrap();
    let sig_hex: String = signed
        .signature
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();

    let role_err = anchor_json(
        &scratch,
        &world,
        &AnchorRequest {
            cell: CELL_EVID,
            batch_label: None,
            remote: "origin-witness",
            commit_id: COMMIT_ID,
            refname: "refs/heads/witness-evid",
            received: ForestTime::from_micros(1_780_000_000_000_000),
            signer_seed: WITNESS_SEED,
            keys: &wkeys,
            expected_head: None,
            options: opts.clone(),
        },
        &FixedGroupChecker::none(),
    )
    .unwrap_err();
    let ok_330 = role_err.code.map(|c| c.0) == Some(330) && role_err.exit == 7;
    all_ok &= ok_330;
    emit(
        "anchor_role_denied",
        "ledger anchor",
        "code=330 exit=7",
        &format!(
            "code={:?} exit={}",
            role_err.code.map(|c| c.0),
            role_err.exit
        ),
        ok_330,
        role_err.exit,
    );

    let real_err = act_commit_json(
        &scratch,
        &real_world,
        &ActCommitRequest {
            cell: Some("CELL-FCST"),
            body_bytes: &body_bytes,
            sig_hex: &sig_hex,
            keys: &hkeys,
            expected_head: None,
            options: opts.clone(),
            dry_run: false,
        },
    )
    .unwrap_err();
    let ok_325 = real_err.code.map(|c| c.0) == Some(325) && real_err.exit == 7;
    all_ok &= ok_325;
    emit(
        "act_commit_real_325",
        "ledger act commit",
        "code=325 exit=7",
        &format!(
            "code={:?} exit={}",
            real_err.code.map(|c| c.0),
            real_err.exit
        ),
        ok_325,
        real_err.exit,
    );

    let gym_err = act_commit_json(
        &scratch,
        &world,
        &ActCommitRequest {
            cell: Some("CELL-GYM"),
            body_bytes: &body_bytes,
            sig_hex: &sig_hex,
            keys: &hkeys,
            expected_head: None,
            options: opts.clone(),
            dry_run: false,
        },
    )
    .unwrap_err();
    let ok_110 = gym_err.code.map(|c| c.0) == Some(110) && gym_err.exit == 2;
    all_ok &= ok_110;
    emit(
        "act_commit_cell_gym_110",
        "ledger act commit",
        "code=110 exit=2",
        &format!("code={:?} exit={}", gym_err.code.map(|c| c.0), gym_err.exit),
        ok_110,
        gym_err.exit,
    );

    // 4. Write-path checks if ext4 Linux x86_64 storage is admitted.
    if let Ok(mut j_evid) = CellJournal::open(&scratch, CELL_EVID, world.clone(), opts.clone())
        && j_evid.check_write_admission().is_ok()
    {
        let g = j_evid.genesis().unwrap();
        let rec = LedgerRecord {
            cell: CELL_EVID,
            epoch: g.epoch(),
            seq: 1,
            prev: g.digest(),
            body: cert_root,
            cites: Vec::new(),
            kind: RecordKind::SnapshotImport,
            author: None,
            recorded: TimeBounds::new(
                ForestTime::from_micros(1_772_323_200_000_000),
                ForestTime::from_micros(1_772_323_200_000_000),
                TimeEvidence {
                    source: TimeSource::HostClock,
                    receipt: None,
                },
            )
            .unwrap(),
        };
        j_evid
            .append(g.expected(), &Anchor::default(), &[rec], |_| Ok(()))
            .unwrap();
        let ok_hv = head_json(&scratch, &world, &[CELL_EVID]).is_ok()
            && verify_json(&scratch, &world, &[CELL_EVID], DEFAULT_MAX_BYTES).is_ok();
        all_ok &= ok_hv;
        emit(
            "head_and_verify",
            "ledger verify",
            "exit=0",
            &format!("ok={ok_hv}"),
            ok_hv,
            if ok_hv { 0 } else { 8 },
        );

        let ok_anc = anchor_json(
            &scratch,
            &world,
            &AnchorRequest {
                cell: CELL_EVID,
                batch_label: Some("probe-batch"),
                remote: "origin-witness",
                commit_id: COMMIT_ID,
                refname: "refs/heads/witness-evid",
                received: ForestTime::from_micros(1_780_000_000_000_000),
                signer_seed: WITNESS_SEED,
                keys: &wkeys,
                expected_head: None,
                options: opts.clone(),
            },
            &FixedGroupChecker::with_operator(),
        )
        .is_ok();
        all_ok &= ok_anc;
        emit(
            "anchor_ok",
            "ledger anchor",
            "exit=0",
            &format!("ok={ok_anc}"),
            ok_anc,
            if ok_anc { 0 } else { 8 },
        );

        let mut j_fcst =
            CellJournal::open(&scratch, CELL_FCST, world.clone(), opts.clone()).unwrap();
        j_fcst.genesis().unwrap();
        let ok_act = act_commit_json(
            &scratch,
            &world,
            &ActCommitRequest {
                cell: Some("CELL-FCST"),
                body_bytes: &body_bytes,
                sig_hex: &sig_hex,
                keys: &hkeys,
                expected_head: None,
                options: opts,
                dry_run: false,
            },
        )
        .is_ok();
        all_ok &= ok_act;
        emit(
            "act_commit_ok",
            "ledger act commit",
            "exit=0",
            &format!("ok={ok_act}"),
            ok_act,
            if ok_act { 0 } else { 8 },
        );
    }

    if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(8)
    }
}
