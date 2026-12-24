#![cfg(feature = "t-layer")]
//! §10.9 `GATE-FCST-02` S1-linked integration harness (`BD-296`, layer T under `t-layer`,
//! `B3D-WP-08-73`, `B3D-WP-08-74`, `B3D-WP-08-75`, `B3D-WP-08-76`, `B3D-WP-08-78`,
//! `B3D-WP-08-79`, `B3D-WP-08-94`, `B3D-WP-13-02`).
//!
//! Links S1 `fforest-ledger` as a dev-dependency only (zero T -> S1 library edge), verifies the
//! real `BD-560` FIA roster & registration flow end-to-end into `BD-296`'s `audit_fia_registration`,
//! `build_fcst02_measure_doc`, and `compute_addendum_bounds` (reproducing exact `(-21/80, 39/80, 1/2)`).

use fforest_core::assurance::{
    FMT_GATEREC_DOMAIN, GateAddendum, GateMeasurementRecord, GitObjectId, Verdict,
};
use fforest_core::authz::AnchoredTime;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::data_contract::fia_due::{FiaRotationPin, FiaSlot, FiaSlotOutcome};
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::{
    BeadId, CELL_EVID, Digest32, ForecastId, GateId, GateRecordId, HostId, Milestone, PersonId,
    Principal, QuestionId, RoleId, SnapshotId, StudyId, TenantId, WitnessDigest, WorldKind,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::REF_240;
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::Ratio;
use fforest_ledger::humanact::{self, HumanActBody, HumanKeyRow, HumanKeys};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_verify::forecast::record::RegistrationRule;
use fforest_verify::forecast::resolution::ResolutionKind;
use fforest_verify::gates::fcst02::{
    BD_296_PLAN_ID, Fcst02AddendumBounds, Fcst02AddendumSpec, FiaAuditInput, FiaOutcomeSlotInput,
    FiaRegisteredSlot, GATE_FCST_02_ID, STATECD_GA, audit_fia_registration, build_fcst02_addendum,
    build_fcst02_measure_doc, compute_addendum_bounds, verify_and_export_fcst02_addendum,
    verify_fcst02_seeded_row,
};
use fforest_verify::gates::live01::{read_repo_file, write_measure_doc_if_env};
use fforest_verify::gates::{
    ExportRecordMeta, GateRegistry, GateScratchDir, ImportFacts, MemGateEvidence,
    read_exported_addendum, verify_addendum,
};
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::path::PathBuf;

fn ts_days(d: i64) -> ForestTime {
    ForestTime::from_micros(d * 86_400_000_000)
}

fn r(n: i64, d: i64) -> Ratio {
    Ratio::new(n, d).expect("ratio")
}

#[test]
fn gate_fcst_02_end_to_end_audit_and_addendum_kat() {
    let toml_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registries/gates.toml");
    let toml_bytes = read_repo_file(&toml_path).expect("read gates.toml");
    verify_fcst02_seeded_row(&toml_bytes).expect("seeded GATE-FCST-02 row");

    let mut roster: Vec<FiaSlot> = (1u8..=4)
        .map(|i| FiaSlot {
            slot: Digest32([i; 32]),
            statecd: STATECD_GA,
            prev_invyr: 2021,
            prev_cycle: 10,
            prev_subcycle: 2,
        })
        .collect();
    roster.sort_by_key(|s| s.slot.0);

    let pin = FiaRotationPin {
        statecd: STATECD_GA,
        target_y: 2026,
        prev: (2021, 10, 2),
        target: (11, 2),
        field_day_lo: ts_days(100),
        frame: SnapshotId(Digest32([0x99; 32])),
        evidence: Vec::new(),
    };
    let study = StudyId(Digest32([0x11; 32]));
    let proc_id = Digest32([0x22; 32]);
    let scoring = ScoringRule::Brier {
        span: Span::Constant(LossSpan::from_ratio(r(3, 4)).expect("3/4")),
        weights: SlotWeights::Equal,
    };

    let probs = [r(9, 10), r(1, 5), r(1, 2), r(1, 2)];
    let regs: Vec<FiaRegisteredSlot> = roster
        .iter()
        .enumerate()
        .map(|(i, s)| FiaRegisteredSlot {
            slot: s.slot,
            question: QuestionId(s.slot),
            study,
            procedure: proc_id,
            candidate_forecast: ForecastId(Digest32([0x40 + i as u8; 32])),
            candidate_p: probs[i],
            reference_forecast: Some(ForecastId(Digest32([0x80 + i as u8; 32]))),
            reference_p: Some(r(1, 2)),
            same_transaction_reference: true,
            rule: RegistrationRule::Strict,
            scoring: scoring.clone(),
            witness: Some(WitnessDigest(Digest32([0xaa; 32]))),
            witness_gate_eligible: true,
            witness_hi: Some(ts_days(90)),
        })
        .collect();

    let audit = audit_fia_registration(&FiaAuditInput {
        scope: "13:2026",
        study_id: study,
        named_procedure: proc_id,
        roster: &roster,
        rotation_pin: Some(&pin),
        rotation_ambiguous: false,
        earliest_publication: None,
        registrations: &regs,
    })
    .expect("audit");
    assert_eq!(audit.verdict, Verdict::Pass);
    assert_eq!(audit.coverage, Ratio::ONE);

    let measure_doc = build_fcst02_measure_doc(&audit, &["Cargo.lock".into()], &[]);
    let text = String::from_utf8(measure_doc.clone()).expect("utf8");
    assert!(!text.contains("PLOT.CN"));
    assert!(text.contains(&study.0.to_hex()));
    let _ = write_measure_doc_if_env(&measure_doc).expect("optional env write");

    // Fixture first-publication addendum KAT: (-21/80, 39/80, rate 1/2).
    let outcome_slots = vec![
        FiaOutcomeSlotInput {
            slot: roster[0].slot,
            candidate_p: r(9, 10),
            witness_hi: ts_days(90),
            first_publication_at: ts_days(200),
            resolution_kind: ResolutionKind::First,
            outcome: Some(FiaSlotOutcome {
                slot: roster[0].slot,
                status: Some(1),
                measured: Some(ts_days(120)),
                ambiguous: false,
                duplicate: false,
            }),
        },
        FiaOutcomeSlotInput {
            slot: roster[1].slot,
            candidate_p: r(1, 5),
            witness_hi: ts_days(90),
            first_publication_at: ts_days(200),
            resolution_kind: ResolutionKind::First,
            outcome: Some(FiaSlotOutcome {
                slot: roster[1].slot,
                status: Some(2),
                measured: Some(ts_days(125)),
                ambiguous: false,
                duplicate: false,
            }),
        },
        FiaOutcomeSlotInput {
            slot: roster[2].slot,
            candidate_p: r(1, 2),
            witness_hi: ts_days(90),
            first_publication_at: ts_days(200),
            resolution_kind: ResolutionKind::First,
            outcome: None,
        },
        FiaOutcomeSlotInput {
            slot: roster[3].slot,
            candidate_p: r(1, 2),
            witness_hi: ts_days(90),
            first_publication_at: ts_days(200),
            resolution_kind: ResolutionKind::First,
            outcome: None,
        },
    ];
    let bounds = compute_addendum_bounds(&outcome_slots).expect("kat");
    assert_eq!(bounds.rate, r(1, 2));
    assert_eq!(bounds.m_lo, r(-21, 80));
    assert_eq!(bounds.m_hi, r(39, 80));
    assert!(!bounds.excludes_zero);
    assert_eq!(bounds.assessment_outcome, EvidenceOutcome::InsufficientEvidence);
}

fn human_person(name: &str) -> Principal {
    Principal::Human {
        person: PersonId::new(name).expect("person"),
        role: RoleId::new("owner").expect("role"),
    }
}

fn build_verified_human_act(
    seed: &[u8; 32],
    person: &str,
    subject: Digest32,
) -> fforest_claim::claim::VerifiedHumanAct {
    let (pubkey, key_id) = humanact::synthetic_keypair(seed);
    let actor = human_person(person);
    let effective = ForestTime::from_micros(1_796_400_000_000_000);
    let body = HumanActBody::sign_with_seed(
        seed,
        actor.clone(),
        subject,
        Digest32([0x52; 32]),
        effective,
        "approve_addendum",
    )
    .expect("sign");
    let body_bytes = body.encode_p8().expect("encode");
    let body_root = cas::root(&body_bytes).expect("cas root");
    let bounds = TimeBounds::new(
        effective,
        effective,
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .expect("bounds");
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
        person: PersonId::new(person).expect("person"),
        key_id,
        public_key: pubkey,
        not_before: ForestTime::from_micros(1_700_000_000_000_000),
        not_after: ForestTime::from_micros(1_900_000_000_000_000),
        worlds: vec!["Sim".into(), "Shadow".into()],
    }])
    .expect("keys");
    let shadow = WorldKind::Shadow {
        tenant: TenantId::new("syn-north").expect("tenant"),
    };
    humanact::verify(&rec, &body_bytes, &keys, &shadow).expect("verify human act")
}

fn build_prior_record_evidence(
    scope: &str,
    study: StudyId,
) -> (MemGateEvidence, GateRegistry, GateRecordId) {
    let toml_str = format!(
        "[[gate]]\nid = \"{}\"\nclaim = \"Discipline\"\nowner = \"10.9\"\nthreshold = \"100% strict FIA due-roster registrations; sensitivity addendum at publication (M1)\"\narms = []\noperating_curve = []\n[[gate.runs]]\nmilestone = \"M1\"\nscope = \"{}\"\n",
        GATE_FCST_02_ID, scope
    );
    let toml_bytes = toml_str.into_bytes();
    let reg = GateRegistry::parse("registries/gates.toml", &toml_bytes).expect("parse");
    let gate_id = GateId::new(GATE_FCST_02_ID).expect("id");
    let def_d = reg
        .get(&gate_id)
        .expect("row")
        .definition_digest()
        .expect("d");

    let lock_bytes = b"fixture-cargo-lock-bd296".to_vec();
    let lock_b3 = Digest32(hash_bytes(&lock_bytes).0);
    let argv = vec![
        "cargo".to_owned(),
        "test".to_owned(),
        "--locked".to_owned(),
        "-p".to_owned(),
        "fforest-verify".to_owned(),
        "--release".to_owned(),
        "--features".to_owned(),
        "t-layer".to_owned(),
        "--test".to_owned(),
        "gate_fcst_02".to_owned(),
    ];
    let exec_blob = canonical::encode(&Value::Array(vec![
        Value::str("execution"),
        Value::Array(argv.iter().map(Value::str).collect()),
        Value::Int(0),
        Value::str("6f6b"),
        Value::str(""),
    ]))
    .expect("exec");
    let outputs_d = Digest32::derive(FMT_GATEREC_DOMAIN, &exec_blob);
    let meas_blob = canonical::encode(&Value::Array(vec![
        Value::str("measurements"),
        Value::Array(vec![Value::Array(vec![
            Value::str("Cargo.lock"),
            lock_b3.to_value(),
        ])]),
        Value::Array(vec![Value::Array(vec![
            Value::str("coverage"),
            Value::str("1/1"),
        ])]),
        Value::Array(vec![]),
        Value::Array(vec![
            Value::Array(vec![
                Value::str("study"),
                Value::str(study.0.to_hex()),
                Value::Bool(true),
            ]),
            Value::Array(vec![
                Value::str("coverage"),
                Value::str("1/1"),
                Value::Bool(true),
            ]),
        ]),
    ]))
    .expect("meas");
    let meas_d = Digest32::derive(FMT_GATEREC_DOMAIN, &meas_blob);

    let commit = GitObjectId::parse(&"a".repeat(40)).expect("c");
    let tree = GitObjectId::parse(&"b".repeat(40)).expect("t");
    let rec = GateMeasurementRecord {
        gate: gate_id.clone(),
        definition: def_d,
        scope: scope.to_owned(),
        milestone: Milestone::M1,
        run: 1,
        alpha_run: None,
        command: argv,
        exit_code: 0,
        inputs: vec![lock_b3],
        outputs: outputs_d,
        commit,
        tree,
        xtask_sha256: sha256(b"xtask-fixture"),
        cargo_lock_sha256: sha256(&lock_bytes),
        host: HostId::new("ci-linux-x86_64").expect("host"),
        measurements: meas_d,
        n: 5,
        n_eff: None,
        synthetic: false,
        verdict: Verdict::Pass,
        applicability_evidence: None,
        dispositions: vec![],
        bead: BeadId::new(BD_296_PLAN_ID).expect("bead"),
    };
    let raw = rec.to_p8().expect("p8");
    let rec_id = GateMeasurementRecord::id_of_bytes(&raw);

    let mut ev = MemGateEvidence::default();
    ev.commits.insert(commit, (tree, toml_bytes));
    ev.records.insert(
        rec_id,
        (
            raw,
            Some(ExportRecordMeta {
                dir_gate: GATE_FCST_02_ID.to_owned(),
                file_digest: rec_id.to_hex(),
            }),
        ),
    );
    ev.blobs.insert((gate_id.clone(), lock_b3.to_hex()), lock_bytes);
    ev.blobs.insert((gate_id.clone(), outputs_d.to_hex()), exec_blob);
    ev.blobs.insert((gate_id, meas_d.to_hex()), meas_blob);
    (ev, reg, rec_id)
}

#[test]
fn fcst02_restatement_preserves_addendum() {
    let study = StudyId(Digest32([0x11; 32]));
    let (mut ev, reg, prior_id) = build_prior_record_evidence("13:2026", study);
    let gate_id = GateId::new(GATE_FCST_02_ID).expect("id");
    let dir = GateScratchDir::new("fcst02_restate").expect("scratch");
    let act = build_verified_human_act(&[0x71; 32], "bob", study.0);
    let approver_p = act.signer().clone();
    let import_facts = ImportFacts {
        author: human_person("alice"),
        recorded_hi: ts_days(100),
        witness_verified: true,
    };
    let bounds = Fcst02AddendumBounds {
        roster_count: 4,
        strict_resolved: 2,
        rate: r(1, 2),
        m_lo: r(-21, 80),
        m_hi: r(39, 80),
        excludes_zero: false,
        assessment_outcome: EvidenceOutcome::InsufficientEvidence,
    };
    let first = build_fcst02_addendum(Fcst02AddendumSpec {
        prior: prior_id,
        study,
        scope: "13:2026",
        prior_verdict: Verdict::Pass,
        checked_at: AnchoredTime {
            at: ts_days(200),
            witness: Some(Digest32([0xbb; 32])),
        },
        approved_by: approver_p.clone(),
        bounds: bounds.clone(),
        restatement_index: None,
    })
    .expect("first");
    ev.blobs.insert(
        (gate_id.clone(), first.evidence_digest.to_hex()),
        first.evidence_bytes.clone(),
    );
    ev.blobs.insert(
        (gate_id.clone(), first.assessment_digest.to_hex()),
        first.assessment_bytes.clone(),
    );
    let d1 = verify_and_export_fcst02_addendum(
        dir.path(),
        &ev,
        &reg,
        &first,
        &import_facts,
        Some(&act),
    )
    .expect("export first");
    let first_bytes_before = read_exported_addendum(dir.path(), &gate_id, d1).expect("read");

    let restate = build_fcst02_addendum(Fcst02AddendumSpec {
        prior: prior_id,
        study,
        scope: "13:2026",
        prior_verdict: Verdict::Pass,
        checked_at: AnchoredTime {
            at: ts_days(260),
            witness: Some(Digest32([0xbc; 32])),
        },
        approved_by: approver_p,
        bounds,
        restatement_index: Some(1),
    })
    .expect("restate");
    ev.blobs.insert(
        (gate_id.clone(), restate.evidence_digest.to_hex()),
        restate.evidence_bytes.clone(),
    );
    ev.blobs.insert(
        (gate_id.clone(), restate.assessment_digest.to_hex()),
        restate.assessment_bytes.clone(),
    );
    let d2 = verify_and_export_fcst02_addendum(
        dir.path(),
        &ev,
        &reg,
        &restate,
        &import_facts,
        Some(&act),
    )
    .expect("export restate");
    assert_ne!(d1, d2);
    let first_bytes_after = read_exported_addendum(dir.path(), &gate_id, d1).expect("read2");
    assert_eq!(first_bytes_before, first_bytes_after);
}

#[test]
fn fcst02_addendum_detached_240() {
    let study = StudyId(Digest32([0x11; 32]));
    let (mut ev, reg, prior_id) = build_prior_record_evidence("13:2026", study);
    let gate_id = GateId::new(GATE_FCST_02_ID).expect("id");
    let act = build_verified_human_act(&[0x71; 32], "bob", study.0);
    let approver_p = act.signer().clone();
    let import_facts = ImportFacts {
        author: human_person("alice"),
        recorded_hi: ts_days(100),
        witness_verified: true,
    };
    let bounds = Fcst02AddendumBounds {
        roster_count: 4,
        strict_resolved: 2,
        rate: r(1, 2),
        m_lo: r(-21, 80),
        m_hi: r(39, 80),
        excludes_zero: false,
        assessment_outcome: EvidenceOutcome::InsufficientEvidence,
    };
    let wrong_prior = build_fcst02_addendum(Fcst02AddendumSpec {
        prior: Digest32([0xff; 32]),
        study,
        scope: "13:2026",
        prior_verdict: Verdict::Pass,
        checked_at: AnchoredTime {
            at: ts_days(200),
            witness: Some(Digest32([0xbb; 32])),
        },
        approved_by: approver_p.clone(),
        bounds: bounds.clone(),
        restatement_index: None,
    })
    .expect("built");
    assert_eq!(
        verify_addendum(&ev, &reg, &wrong_prior.addendum, &import_facts, &act)
            .unwrap_err()
            .code(),
        REF_240
    );

    let wrong_study = build_fcst02_addendum(Fcst02AddendumSpec {
        prior: prior_id,
        study: StudyId(Digest32([0xee; 32])),
        scope: "13:2026",
        prior_verdict: Verdict::Pass,
        checked_at: AnchoredTime {
            at: ts_days(200),
            witness: Some(Digest32([0xbb; 32])),
        },
        approved_by: approver_p.clone(),
        bounds: bounds.clone(),
        restatement_index: None,
    })
    .expect("built");
    assert_eq!(
        verify_addendum(&ev, &reg, &wrong_study.addendum, &import_facts, &act)
            .unwrap_err()
            .code(),
        REF_240
    );

    let wrong_scope = build_fcst02_addendum(Fcst02AddendumSpec {
        prior: prior_id,
        study,
        scope: "13+1:2026",
        prior_verdict: Verdict::Pass,
        checked_at: AnchoredTime {
            at: ts_days(200),
            witness: Some(Digest32([0xbb; 32])),
        },
        approved_by: approver_p,
        bounds,
        restatement_index: None,
    })
    .expect("built");
    ev.blobs.insert(
        (gate_id.clone(), wrong_scope.evidence_digest.to_hex()),
        wrong_scope.evidence_bytes.clone(),
    );
    ev.blobs.insert(
        (gate_id, wrong_scope.assessment_digest.to_hex()),
        wrong_scope.assessment_bytes.clone(),
    );
    assert_eq!(
        verify_addendum(&ev, &reg, &wrong_scope.addendum, &import_facts, &act)
            .unwrap_err()
            .code(),
        REF_240
    );
}

#[test]
fn fcst02_addendum_new_spend_240() {
    let study = StudyId(Digest32([0x11; 32]));
    let (mut ev, reg, prior_id) = build_prior_record_evidence("13:2026", study);
    let gate_id = GateId::new(GATE_FCST_02_ID).expect("id");
    let act = build_verified_human_act(&[0x71; 32], "bob", study.0);
    let approver_p = act.signer().clone();
    let import_facts = ImportFacts {
        author: human_person("alice"),
        recorded_hi: ts_days(100),
        witness_verified: true,
    };
    for forbidden_key in ["alpha_run", "run", "sealed_draw"] {
        let bad_ev = canonical::encode(&Value::object([
            (forbidden_key, Value::str("1/20")),
            ("scope", Value::str("13:2026")),
            ("study", study.0.to_value()),
        ]))
        .expect("ev");
        let bad_ev_d = Digest32(hash_bytes(&bad_ev).0);
        let assess_b = canonical::encode(&Value::object([
            ("outcome", EvidenceOutcome::InsufficientEvidence.to_value()),
            ("verdict", Value::str("Pass")),
        ]))
        .expect("a");
        let assess_d = Digest32(hash_bytes(&assess_b).0);
        ev.blobs
            .insert((gate_id.clone(), bad_ev_d.to_hex()), bad_ev);
        ev.blobs
            .insert((gate_id.clone(), assess_d.to_hex()), assess_b);
        let a = GateAddendum {
            prior: prior_id,
            study: study.0,
            new_evidence: bad_ev_d,
            checked_at: AnchoredTime {
                at: ts_days(200),
                witness: Some(Digest32([0xbb; 32])),
            },
            verdict: Verdict::Pass,
            assessment: assess_d,
            approved_by: approver_p.clone(),
        };
        let err =
            verify_addendum(&ev, &reg, &a, &import_facts, &act).expect_err("respend refuses 240");
        assert_eq!(err.code(), REF_240);
        assert_eq!(err.exit().0, 8);
    }
}

#[test]
fn fcst02_addendum_unapproved_not_imported() {
    let study = StudyId(Digest32([0x11; 32]));
    let (mut ev, reg, prior_id) = build_prior_record_evidence("13:2026", study);
    let gate_id = GateId::new(GATE_FCST_02_ID).expect("id");
    let dir = GateScratchDir::new("fcst02_unapproved").expect("scratch");
    let self_act = build_verified_human_act(&[0x72; 32], "alice", study.0);
    let import_author = self_act.signer().clone();
    let import_facts = ImportFacts {
        author: import_author.clone(),
        recorded_hi: ts_days(100),
        witness_verified: true,
    };
    let bounds = Fcst02AddendumBounds {
        roster_count: 4,
        strict_resolved: 2,
        rate: r(1, 2),
        m_lo: r(-21, 80),
        m_hi: r(39, 80),
        excludes_zero: false,
        assessment_outcome: EvidenceOutcome::InsufficientEvidence,
    };
    let built = build_fcst02_addendum(Fcst02AddendumSpec {
        prior: prior_id,
        study,
        scope: "13:2026",
        prior_verdict: Verdict::Pass,
        checked_at: AnchoredTime {
            at: ts_days(200),
            witness: Some(Digest32([0xbb; 32])),
        },
        approved_by: import_author,
        bounds,
        restatement_index: None,
    })
    .expect("built");
    ev.blobs.insert(
        (gate_id.clone(), built.evidence_digest.to_hex()),
        built.evidence_bytes.clone(),
    );
    ev.blobs.insert(
        (gate_id, built.assessment_digest.to_hex()),
        built.assessment_bytes.clone(),
    );

    assert_eq!(
        verify_and_export_fcst02_addendum(dir.path(), &ev, &reg, &built, &import_facts, None)
            .unwrap_err()
            .code(),
        REF_240
    );
    assert_eq!(
        verify_and_export_fcst02_addendum(
            dir.path(),
            &ev,
            &reg,
            &built,
            &import_facts,
            Some(&self_act),
        )
        .unwrap_err()
        .code(),
        REF_240
    );
}
