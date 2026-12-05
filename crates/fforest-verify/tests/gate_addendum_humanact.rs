#![forbid(unsafe_code)]
//! Integration tests wiring BD-270 (`fforest-verify::gates`) to S1 `fforest-ledger::humanact`
//! (B3D-WP-08-94, B3D-WP-08-10, B3D-WP-02b-26).

use fforest_core::assurance::{
    FMT_GATEREC_DOMAIN, GateAddendum, GateMeasurementRecord, GitObjectId, Verdict,
};
use fforest_core::authz::AnchoredTime;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::ids::{
    BeadId, CELL_EVID, Digest32, GateId, HostId, Milestone, PersonId, Principal, RoleId, Sha256,
    TenantId, WorldKind,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::REF_240;
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_ledger::humanact::{self, HumanActBody, HumanKeyRow, HumanKeys};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_verify::gates::{
    ExportRecordMeta, GateRegistry, GateScratchDir, ImportFacts, MemGateEvidence, export_addendum,
    project_gate, read_exported_addendum, verify_addendum,
};

fn plain_b3(bytes: &[u8]) -> Digest32 {
    Digest32(hash_bytes(bytes).0)
}

fn build_verified_human_act(
    seed: &[u8; 32],
    person: &str,
    role: &str,
    world: &WorldKind,
    corrupt_sig: bool,
) -> Result<fforest_claim::claim::VerifiedHumanAct, humanact::HumanActError> {
    let (pubkey, key_id) = humanact::synthetic_keypair(seed);
    let actor = Principal::Human {
        person: PersonId::new(person).unwrap(),
        role: RoleId::new(role).unwrap(),
    };
    let effective = ForestTime::from_micros(1_796_400_000_000_000);
    let mut body = HumanActBody::sign_with_seed(
        seed,
        actor.clone(),
        Digest32([0x51; 32]),
        Digest32([0x52; 32]),
        effective,
        "approve_addendum",
    )?;
    if corrupt_sig {
        body.signature[0] ^= 0x01;
    }
    let body_bytes = body.encode_p8()?;
    let body_root = cas::root(&body_bytes).unwrap();
    let bounds = TimeBounds::new(
        effective,
        effective,
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let rec = LedgerRecord {
        cell: CELL_EVID,
        epoch: 1,
        seq: 1,
        prev: Digest32([0; 32]),
        body: body_root,
        cites: vec![],
        kind: RecordKind::HumanAct,
        author: Some(actor),
        recorded: bounds,
    };
    let keys = HumanKeys::from_rows(vec![HumanKeyRow {
        person: PersonId::new(person).unwrap(),
        key_id,
        public_key: pubkey,
        not_before: ForestTime::from_micros(1_700_000_000_000_000),
        not_after: ForestTime::from_micros(1_900_000_000_000_000),
        worlds: vec!["Sim".into(), "Shadow".into()],
    }])?;
    humanact::verify(&rec, &body_bytes, &keys, world)
}

fn setup_prior_study_record() -> (MemGateEvidence, GateRegistry, Digest32, Digest32, GateId) {
    let toml = b"\
[[gate]]
id = \"GATE-FCST-02\"
claim = \"Discipline\"
owner = \"10.9\"
threshold = \"study\"
arms = []
operating_curve = []
[[gate.runs]]
milestone = \"M0\"
scope = \"study\"
";
    let defs = GateRegistry::parse("registries/gates.toml", toml).unwrap();
    let gate = GateId::new("GATE-FCST-02").unwrap();
    let def_digest = defs.get(&gate).unwrap().definition_digest().unwrap();
    let commit = GitObjectId::Sha1([0x11; 20]);
    let tree = GitObjectId::Sha1([0x22; 20]);

    let mut src = MemGateEvidence::default();
    src.commits.insert(commit, (tree, toml.to_vec()));

    let lock = b"lock-data";
    let lock_b3 = plain_b3(lock);
    src.blobs.insert((gate.clone(), lock_b3.to_hex()), lock.to_vec());

    let study_id = Digest32([0x88; 32]);
    let meas_val = Value::Array(vec![
        Value::str("measurements"),
        Value::Array(vec![Value::Array(vec![
            Value::str("Cargo.lock"),
            lock_b3.to_value(),
        ])]),
        Value::Array(vec![]),
        Value::Array(vec![]),
        Value::Array(vec![Value::Array(vec![
            Value::str("study"),
            Value::str(study_id.to_hex()),
            Value::Bool(true),
        ])]),
    ]);
    let meas_bytes = canonical::encode(&meas_val).unwrap();
    let meas_d = Digest32::derive(FMT_GATEREC_DOMAIN, &meas_bytes);
    src.blobs.insert((gate.clone(), meas_d.to_hex()), meas_bytes);

    let exec_val = Value::Array(vec![
        Value::str("execution"),
        Value::Array(vec![Value::str("xtask"), Value::str("check")]),
        Value::Int(0),
        Value::str("6f6b"),
        Value::str(""),
    ]);
    let exec_bytes = canonical::encode(&exec_val).unwrap();
    let exec_d = Digest32::derive(FMT_GATEREC_DOMAIN, &exec_bytes);
    src.blobs.insert((gate.clone(), exec_d.to_hex()), exec_bytes);

    let rec = GateMeasurementRecord {
        gate: gate.clone(),
        definition: def_digest,
        scope: "study".into(),
        milestone: Milestone::M0,
        run: 1,
        alpha_run: None,
        command: vec!["xtask".into(), "check".into()],
        exit_code: 0,
        inputs: vec![lock_b3],
        outputs: exec_d,
        commit,
        tree,
        xtask_sha256: Sha256([0x33; 32]),
        cargo_lock_sha256: sha256(lock),
        host: HostId::new("host-1").unwrap(),
        measurements: meas_d,
        n: 5,
        n_eff: None,
        synthetic: false,
        verdict: Verdict::Pass,
        applicability_evidence: None,
        dispositions: vec![],
        bead: BeadId::new("BD-270").unwrap(),
    };
    let raw = rec.to_p8().unwrap();
    let rec_id = GateMeasurementRecord::id_of_bytes(&raw);
    src.records.insert(
        rec_id,
        (
            raw,
            Some(ExportRecordMeta {
                dir_gate: "GATE-FCST-02".into(),
                file_digest: rec_id.to_hex(),
            }),
        ),
    );
    (src, defs, rec_id, study_id, gate)
}

#[test]
fn addendum_humanact_unverified_247() {
    let shadow = WorldKind::Shadow {
        tenant: TenantId::new("syn-north").unwrap(),
    };
    let err = build_verified_human_act(&[0x42; 32], "bob", "reviewer", &shadow, true).unwrap_err();
    assert_eq!(err.code.0, 247);
    assert_eq!(err.exit, 7);
}

#[test]
fn addendum_real_act_325() {
    let real = WorldKind::Real {
        tenant: TenantId::new("syn-north").unwrap(),
    };
    let err = build_verified_human_act(&[0x42; 32], "bob", "reviewer", &real, false).unwrap_err();
    assert_eq!(err.code.0, 325);
    assert_eq!(err.exit, 7);
}

#[test]
fn addendum_valid_exports_once_and_rejects_violations() {
    let (mut src, defs, prior_id, study_id, gate) = setup_prior_study_record();
    let shadow = WorldKind::Shadow {
        tenant: TenantId::new("syn-north").unwrap(),
    };
    let approver = build_verified_human_act(&[0x42; 32], "bob", "reviewer", &shadow, false)
        .expect("valid shadow human act");
    let prior_author = Principal::Human {
        person: PersonId::new("alice").unwrap(),
        role: RoleId::new("author").unwrap(),
    };
    let prior_import = ImportFacts {
        author: prior_author.clone(),
        recorded_hi: ForestTime::from_micros(1_796_300_000_000_000),
        witness_verified: true,
    };

    let ev_bytes = format!(
        r#"{{"note":"sensitivity","scope":"study","study":"{}"}}"#,
        study_id.to_hex()
    )
    .into_bytes();
    let ev_d = plain_b3(&ev_bytes);
    src.blobs.insert((gate.clone(), ev_d.to_hex()), ev_bytes);

    let assess_bytes = br#"{"verdict":"Pass"}"#.to_vec();
    let assess_d = plain_b3(&assess_bytes);
    src.blobs
        .insert((gate.clone(), assess_d.to_hex()), assess_bytes);

    let valid_add = GateAddendum {
        prior: prior_id,
        study: study_id,
        new_evidence: ev_d,
        checked_at: AnchoredTime {
            at: ForestTime::from_micros(1_796_400_000_000_000),
            witness: Some(Digest32([0xaa; 32])),
        },
        verdict: Verdict::Pass,
        assessment: assess_d,
        approved_by: approver.signer().clone(),
    };

    let tmp = GateScratchDir::new("addendum").unwrap();

    // First export writes file; second identical export returns same digest with unchanged bytes.
    let d1 = export_addendum(tmp.path(), &src, &defs, &valid_add, &prior_import, &approver).unwrap();
    let bytes1 = read_exported_addendum(tmp.path(), &gate, d1).unwrap();
    let d2 = export_addendum(tmp.path(), &src, &defs, &valid_add, &prior_import, &approver).unwrap();
    assert_eq!(d1, d2);
    assert_eq!(read_exported_addendum(tmp.path(), &gate, d2).unwrap(), bytes1);

    // Prior projection preserves prior verdict and lists the addendum.
    src.addenda
        .insert((gate.clone(), prior_id), vec![(d1, bytes1)]);
    let gv = project_gate(&src, &defs, prior_id).unwrap();
    assert_eq!(gv.verdict, Verdict::Pass);
    assert_eq!(gv.addenda, vec![d1]);

    // Detached parent -> 240.
    let mut detached = valid_add.clone();
    detached.prior = Digest32([0xfe; 32]);
    assert_eq!(
        verify_addendum(&src, &defs, &detached, &prior_import, &approver)
            .unwrap_err()
            .code(),
        REF_240
    );

    // Other study -> 240.
    let mut other_study = valid_add.clone();
    other_study.study = Digest32([0xef; 32]);
    assert_eq!(
        verify_addendum(&src, &defs, &other_study, &prior_import, &approver)
            .unwrap_err()
            .code(),
        REF_240
    );

    // Respend alpha_run -> 240.
    let respend_bytes = format!(
        r#"{{"alpha_run":"1/40","scope":"study","study":"{}"}}"#,
        study_id.to_hex()
    )
    .into_bytes();
    let respend_d = plain_b3(&respend_bytes);
    src.blobs
        .insert((gate.clone(), respend_d.to_hex()), respend_bytes);
    let mut respend = valid_add.clone();
    respend.new_evidence = respend_d;
    assert_eq!(
        verify_addendum(&src, &defs, &respend, &prior_import, &approver)
            .unwrap_err()
            .code(),
        REF_240
    );

    // Not later than prior import -> 240.
    let mut not_later = valid_add.clone();
    not_later.checked_at.at = prior_import.recorded_hi;
    assert_eq!(
        verify_addendum(&src, &defs, &not_later, &prior_import, &approver)
            .unwrap_err()
            .code(),
        REF_240
    );

    // Unwitnessed -> 240.
    let mut unwit = valid_add.clone();
    unwit.checked_at.witness = None;
    assert_eq!(
        verify_addendum(&src, &defs, &unwit, &prior_import, &approver)
            .unwrap_err()
            .code(),
        REF_240
    );

    // Approver equals prior import author -> 240.
    let same_author_import = ImportFacts {
        author: approver.signer().clone(),
        recorded_hi: prior_import.recorded_hi,
        witness_verified: true,
    };
    assert_eq!(
        verify_addendum(&src, &defs, &valid_add, &same_author_import, &approver)
            .unwrap_err()
            .code(),
        REF_240
    );

    // Unsupported verdict -> 240.
    let mut unsup = valid_add.clone();
    unsup.verdict = Verdict::Fail;
    assert_eq!(
        verify_addendum(&src, &defs, &unsup, &prior_import, &approver)
            .unwrap_err()
            .code(),
        REF_240
    );
}
