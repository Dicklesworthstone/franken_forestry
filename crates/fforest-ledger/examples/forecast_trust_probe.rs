#![forbid(unsafe_code)]
//! Independent store setup, witness signing, and raw ledger/CAS decoder for
//! `e2e/forecast_trust_challenge.sh` (`ff-wp-08-w8c.6`).
//!
//! All forecast verbs (`register`, `due`, `ledger`) run through fresh compiled `fforest` CLI
//! processes driven by `e2e/forecast_trust_challenge.py`. This helper only stages worlds,
//! studies, witnessed inputs, witness receipts, and reads committed `CELL-FCST` + CAS bytes
//! independently of the CLI adapter.

use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{
    Cadence, EvidenceMethod, OutcomeProductRecord, OutcomeVintageRule, ResolverSourceSpec,
    RowState,
};
use fforest_core::ids::{
    BaselineId, CELL_FCST, Digest32, FamilyDigest, HostId, InputManifestDigest, LaneId,
    MethodEditionId, ModelId, PersonId, Principal, RegionId, ReleaseId, ResolverId, RoleId,
    SemVer, SeriesId, SourceId, TenantId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{
    Days, ForestTime, TimeBounds, TimeEvidence, TimeInterval, TimeSource, VintageRef,
};
use fforest_core::units::{
    BasisSet, DistSpec, ExactQty, FamilyKind, MeasUnit, MeasurandId, QuantityKind, Ratio,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::forecast_registry::baselines::build_persistence_dirac;
use fforest_ledger::forecast_registry::bootchain::{
    BootBody, BootImportOptions, BootLine, BootReceipt, BootRecord, FORMAT_BOOTCHAIN_INFO,
    bootreceipt_manifest, encode_boot_line, encode_info_set_file, import as import_bootchain,
    info_set_digest, line_digest, receipt_info_sets_digest,
};
use fforest_ledger::forecast_registry::inputs::retain_info_set;
use fforest_ledger::forecast_registry::resolve::{SnapshotOutcomeRow, SnapshotPayload};
use fforest_ledger::forecast_registry::snapshot_import::{
    LocalGitReceiveSubmitter, MIRROR_ROLE, StagedSnapshotBundle, import_snapshot,
};
use fforest_ledger::forecast_registry::verbs::{save_store_questions, save_store_resolvers};
use fforest_ledger::forecast_registry::{FcstRegistry, decode_registration_body};
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_ledger::witness::{
    self, GitReceiveToken, WitnessKeyRow, WitnessKeys, WitnessKind, WitnessReceipt,
    prepare_witness_record, synthetic_keypair,
};
use fforest_verify::forecast::{
    CorrectionTag, ForecastRecordSansWorld, Question, RegistrationRule, SegmentKey, StudyPurpose,
    StudyRecord, TestRegime, UpdateDesign, encode_v2, encode_without_world, public_real_world,
    question_id,
};
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const WITNESS_SEED: [u8; 32] = [0x61; 32];
const COMMIT_HEX: &str = "0123456789abcdef0123456789abcdef01234567";
const REFNAME: &str = "refs/heads/trust-challenge";

fn t(days: i64) -> ForestTime {
    ForestTime::from_micros((1_767_225_600 + days * 86_400) * 1_000_000)
}

fn host_bounds(at: ForestTime) -> TimeBounds {
    TimeBounds::new(
        at,
        at,
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .unwrap()
}

fn mirror_bounds(at: ForestTime) -> TimeBounds {
    TimeBounds::new(
        at,
        at,
        TimeEvidence {
            source: TimeSource::Mirror,
            receipt: None,
        },
    )
    .unwrap()
}

fn witness_bounds(at: ForestTime) -> TimeBounds {
    TimeBounds::new(
        at,
        at,
        TimeEvidence {
            source: TimeSource::Witness,
            receipt: None,
        },
    )
    .unwrap()
}

fn owner() -> Principal {
    Principal::Human {
        person: PersonId("owner".into()),
        role: RoleId("owner".into()),
    }
}

fn mirror_principal() -> Principal {
    Principal::Human {
        person: PersonId("mirror".into()),
        role: RoleId(MIRROR_ROLE.into()),
    }
}

fn measurand() -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Price,
        MethodEditionId::new("ttpt-v1").unwrap(),
        BasisSet::new(),
    )
    .unwrap()
}

fn q_ttpt() -> Question {
    Question {
        source: SourceId("tx.tfs.ttpt".into()),
        series: SeriesId("tx.ttpt.pine_saw".into()),
        target: TimeInterval::new(t(30), t(90)).unwrap(),
    }
}

fn ttpt_resolver() -> ResolverSourceSpec {
    ResolverSourceSpec {
        source_key: "tx.tfs.ttpt".into(),
        stream_id: "tx.ttpt.pine_saw".into(),
        region_domain: "tx-east".into(),
        cluster_unit: "release_epoch".into(),
        unit_basis: "USD/green_short_ton".into(),
        outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
        expected_lag_days: (46, 72),
        cadence: Cadence::Bimonthly,
        prior_rho: None,
    }
}

fn ttpt_study(q: &Question) -> StudyRecord {
    StudyRecord {
        version: 1,
        lane: LaneId("ttpt.pine_saw".into()),
        calendar: vec![t(10), t(40)],
        roster: vec![(t(10), question_id(q))],
        design: UpdateDesign::QuarterMerge,
        estimand: measurand(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId("tx-east".into())),
            time: TemporalSupport::Span(q.target_window()),
            cluster: None,
        },
        family: FamilyKind::World,
        region: RegionId("tx-east".into()),
        horizon: Days(30),
        resolver: ResolverId("tx.ttpt.pine_saw".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(100, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        },
        domain: None,
        regime: TestRegime::AnytimeValid,
        clusters: vec![("release_epoch".into(), 1)],
        hindcast_weight: Ratio::ZERO,
        tolerances: vec![],
        power: None,
        purpose: StudyPurpose::Calibration,
    }
}

fn sim_world() -> (WorldKind, String) {
    let world_id = WorldId(Digest32([0x11; 32]));
    let truth = TruthCommitment::new(
        FamilyDigest(Digest32([0x21; 32])),
        Digest32([0x22; 32]),
        vec![],
        HostId::new("sim-sealer").unwrap(),
    )
    .unwrap();
    let world = WorldKind::Sim {
        world: world_id,
        truth,
    };
    let selector = format!("sim:W-{}", world_id.0.to_hex());
    (world, selector)
}

fn world_from_selector(sel: &str) -> WorldKind {
    if sel == "real:public" {
        return public_real_world();
    }
    if let Some(tenant) = sel.strip_prefix("shadow:") {
        return WorldKind::Shadow {
            tenant: TenantId::new(tenant).unwrap(),
        };
    }
    if sel.starts_with("sim:W-") {
        return sim_world().0;
    }
    panic!("unsupported world selector: {sel}");
}

fn write_keys(store: &Path) -> WitnessKeys {
    let (pubkey, key_id) = synthetic_keypair(&WITNESS_SEED);
    let toml = format!(
        "[[key]]\nremote = \"origin\"\ned25519_pub = \"{}\"\nkey_id = \"{}\"\n[key.added_by]\nkind = \"Human\"\nperson = \"owner\"\nrole = \"owner\"\n",
        Digest32(pubkey).to_hex(),
        key_id.to_hex()
    );
    fs::write(store.join("witness_keys.toml"), toml).unwrap();
    WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: "origin".into(),
        ed25519_pub: pubkey,
        key_id,
        added_by: owner(),
    }])
    .unwrap()
}

fn write_opts() -> StoreOptions {
    StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0xee; 32]),
        },
        ..StoreOptions::default()
    }
}

fn observation_blob(q: &Question, start: i64, end: i64, value: i128) -> Vec<u8> {
    SnapshotPayload {
        rows: vec![SnapshotOutcomeRow {
            series: q.series.clone(),
            valid: TimeInterval::new(t(start), t(end)).unwrap(),
            product: OutcomeProductRecord {
                product_id: "ttpt-pine-saw".into(),
                source_key: q.source.as_str().into(),
                method: EvidenceMethod::AdministrativeReport,
                measurand: measurand(),
                evalid: None,
            },
            row_state: RowState::Emitted,
            value: Some(ExactQty::new(value, 0, MeasUnit(1))),
            auction_status: None,
            auction_price: None,
            origin: mirror_principal(),
        }],
    }
    .p8_bytes()
    .unwrap()
}

fn stage_snapshot(
    reg: &mut FcstRegistry,
    q: &Question,
    release: &str,
    blob: Vec<u8>,
    day: i64,
) -> fforest_core::ids::Sha256 {
    let digest = sha256(&blob);
    let snap = Snapshot::new(
        q.source.clone(),
        VintageRef {
            source: q.source.clone(),
            tag: release.into(),
        },
        ReleaseId(release.into()),
        mirror_bounds(t(day)),
        digest,
        t(day),
        sha256(b"terms-v1"),
        mirror_principal(),
    )
    .unwrap();
    let bundle = StagedSnapshotBundle {
        snapshot_bytes: snap.p8_bytes(),
        publisher_blob: blob,
        mirror_receipt: None,
    };
    let submitter = LocalGitReceiveSubmitter {
        seed: WITNESS_SEED,
        commit_id: COMMIT_HEX.into(),
        refname: "refs/heads/snap".into(),
        received: t(day),
    };
    let h = reg.expected_head().unwrap();
    import_snapshot(reg, &bundle, snap.id(), h, &submitter).unwrap();
    digest
}

fn setup_store(store: &Path, world_sel: &str) -> Value {
    let _ = fs::remove_dir_all(store);
    fs::create_dir_all(store).unwrap();
    let keys = write_keys(store);
    let world = world_from_selector(world_sel);
    let mut reg = FcstRegistry::open(store, world, write_opts()).unwrap();
    reg.set_witness_config("origin", keys);
    reg.set_ledger_clock(host_bounds(t(10)));
    let res = ttpt_resolver();
    reg.register_resolver(res.clone()).unwrap();
    save_store_resolvers(store, &[res]).unwrap();

    let q = q_ttpt();
    let qid = question_id(&q);
    save_store_questions(store, &BTreeMap::from([(qid, q.clone())])).unwrap();
    let study = ttpt_study(&q);
    let h = reg.expected_head().unwrap();
    reg.commit_study(&study, owner(), h).unwrap();

    let hist_sha = stage_snapshot(&mut reg, &q, "2026-01-hist", observation_blob(&q, -60, 0, 37), 5);
    let info_hist = retain_info_set(store, &[hist_sha]).unwrap();
    let empty_digest = InputManifestDigest(info_set_digest(&[]).unwrap());

    let selector_out = if world_sel.starts_with("sim:") {
        sim_world().1
    } else {
        world_sel.to_string()
    };

    obj([
        ("clock_after_us", Value::Int(t(35).as_micros() as i128)),
        ("clock_boundary_us", Value::Int(t(30).as_micros() as i128)),
        ("clock_early_us", Value::Int(t(10).as_micros() as i128)),
        ("clock_overlap_hi_us", Value::Int(t(32).as_micros() as i128)),
        ("clock_overlap_lo_us", Value::Int(t(28).as_micros() as i128)),
        ("empty_info_digest", empty_digest.to_value()),
        ("hist_sha", hist_sha.to_value()),
        ("info_hist", info_hist.to_value()),
        ("now_due_us", Value::Int(t(100).as_micros() as i128)),
        ("question_id", qid.to_value()),
        ("question_json", Value::Str(String::from_utf8(q.p8_bytes()).unwrap())),
        ("world", Value::Str(selector_out)),
    ])
}

fn sign_head_at(store: &Path, world_sel: &str, day: i64) -> Value {
    let world = world_from_selector(world_sel);
    let mut journal = CellJournal::open(store, CELL_FCST, world, write_opts()).unwrap();
    let head = journal.head().unwrap().unwrap();
    let anchor = journal.anchor().unwrap();
    let manifest = witness::head_manifest(&anchor);
    let tok = GitReceiveToken::sign_with_seed(&WITNESS_SEED, manifest, COMMIT_HEX, REFNAME, t(day))
        .unwrap();
    let receipt = WitnessReceipt {
        head: anchor.clone(),
        manifest,
        witness: WitnessKind::GitReceive,
        token: tok.encode().unwrap(),
        at: witness_bounds(t(day)),
    };
    let mut cas = CasStore::open(store).unwrap();
    let (w_dig, rec) = prepare_witness_record(
        &mut cas,
        &receipt,
        CELL_FCST,
        head.epoch(),
        head.seq() + 1,
        head.digest(),
    )
    .unwrap();
    journal
        .append(head.expected(), &anchor, &[rec], |_| Ok(()))
        .unwrap();
    obj([
        ("head", journal.anchor().unwrap().to_value()),
        ("witness", w_dig.to_value()),
        ("witness_day", Value::Int(day as i128)),
    ])
}

fn inject_epoch_record(store: &Path, world_sel: &str, info_hex: &str) -> Value {
    let world = world_from_selector(world_sel);
    let mut reg = FcstRegistry::open_existing(store, world.clone(), write_opts()).unwrap();
    reg.register_resolver(ttpt_resolver()).unwrap();
    let q = q_ttpt();
    let info = InputManifestDigest(Digest32::from_hex_full(info_hex).unwrap());
    let mut cas = CasStore::open(store).unwrap();
    let dirac = build_persistence_dirac(
        &mut cas,
        ExactQty::new(37, 0, MeasUnit(1)),
        &q.source,
        "epoch_fixture",
    )
    .unwrap();
    let b = reg
        .fill_from_study(
            &q,
            Representation::Closed(dirac),
            RegistrationRule::Strict,
            vec![],
            Principal::Baseline {
                id: BaselineId("persistence".into()),
            },
            Digest32([0x91; 32]),
            info,
            None,
        )
        .unwrap();
    let b_bytes = encode_v2(&b).unwrap();
    let b_id = fforest_verify::forecast::forecast_id(&b_bytes);
    let c = reg
        .fill_from_study(
            &q,
            Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 2.0 }),
            RegistrationRule::Strict,
            vec![b_id],
            Principal::Human {
                person: PersonId("legacy-epoch".into()),
                role: RoleId("analyst".into()),
            },
            Digest32([0x91; 32]),
            info,
            None,
        )
        .unwrap();
    let c_bytes = encode_v2(&c).unwrap();
    let c_id = fforest_verify::forecast::forecast_id(&c_bytes);
    let b_obj = cas.put_bytes(&b_bytes).unwrap();
    let c_obj = cas.put_bytes(&c_bytes).unwrap();
    let epoch_tb = TimeBounds::new(
        ForestTime::EPOCH,
        ForestTime::EPOCH,
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .unwrap();
    let h0 = reg.expected_head().unwrap();
    let rec_b = LedgerRecord {
        cell: CELL_FCST,
        epoch: h0.epoch,
        seq: h0.seq + 1,
        prev: h0.digest,
        body: b_obj.root,
        cites: vec![],
        kind: RecordKind::Registration,
        author: Some(b.author),
        recorded: epoch_tb,
    };
    reg.append_raw_guarded(rec_b, h0).unwrap();
    let h1 = reg.expected_head().unwrap();
    let rec_c = LedgerRecord {
        cell: CELL_FCST,
        epoch: h1.epoch,
        seq: h1.seq + 1,
        prev: h1.digest,
        body: c_obj.root,
        cites: vec![],
        kind: RecordKind::Registration,
        author: Some(c.author),
        recorded: epoch_tb,
    };
    reg.append_raw_guarded(rec_c, h1).unwrap();
    let head_anchor = CellJournal::open(
        store,
        CELL_FCST,
        world,
        StoreOptions {
            storage_model: StorageModel::ReadOnly,
            ..StoreOptions::default()
        },
    )
    .unwrap()
    .anchor()
    .unwrap();
    obj([
        ("baseline_id", b_id.to_value()),
        ("candidate_id", c_id.to_value()),
        ("head", head_anchor.to_value()),
    ])
}

fn stage_first_pub(store: &Path, world_sel: &str, day: i64) -> Value {
    let world = world_from_selector(world_sel);
    let mut reg = FcstRegistry::open_existing(store, world.clone(), write_opts()).unwrap();
    let keys = write_keys(store);
    reg.set_witness_config("origin", keys);
    reg.register_resolver(ttpt_resolver()).unwrap();
    reg.set_ledger_clock(host_bounds(t(day)));
    let q = q_ttpt();
    let sha = stage_snapshot(
        &mut reg,
        &q,
        &format!("first-pub-d{day}"),
        observation_blob(&q, 30, 90, 34),
        day,
    );
    let head_anchor = CellJournal::open(
        store,
        CELL_FCST,
        world,
        StoreOptions {
            storage_model: StorageModel::ReadOnly,
            ..StoreOptions::default()
        },
    )
    .unwrap()
    .anchor()
    .unwrap();
    obj([
        ("head", head_anchor.to_value()),
        ("published_us", Value::Int(t(day).as_micros() as i128)),
        ("sha256", sha.to_value()),
    ])
}

fn import_boot(store: &Path, world_sel: &str, hist_sha_hex: &str, receipt_day: i64) -> Value {
    let world = world_from_selector(world_sel);
    let mut reg = FcstRegistry::open_existing(store, world.clone(), write_opts()).unwrap();
    let keys = write_keys(store);
    reg.set_witness_config("origin", keys);
    reg.register_resolver(ttpt_resolver()).unwrap();
    reg.set_ledger_clock(host_bounds(t(10)));

    let chain_dir = store.parent().unwrap().join(format!("bootchain_d{receipt_day}"));
    let _ = fs::remove_dir_all(&chain_dir);
    fs::create_dir_all(chain_dir.join("info")).unwrap();
    let hist_sha = fforest_core::ids::Sha256(Digest32::from_hex_full(hist_sha_hex).unwrap().0);
    let info_bytes = encode_info_set_file(&[hist_sha]).unwrap();
    let info_dig = Digest32::derive(FORMAT_BOOTCHAIN_INFO, &info_bytes);
    fs::write(
        chain_dir.join("info").join(format!("{}.json", info_dig.to_hex())),
        &info_bytes,
    )
    .unwrap();

    let q = q_ttpt();
    let mut cas = CasStore::open(store).unwrap();
    let dirac = build_persistence_dirac(
        &mut cas,
        ExactQty::new(37, 0, MeasUnit(1)),
        &q.source,
        "boot_hist",
    )
    .unwrap();
    let mut lines: Vec<(Vec<u8>, Digest32)> = Vec::new();
    fn push_boot_line(lines: &mut Vec<(Vec<u8>, Digest32)>, body: BootBody) -> Digest32 {
        let prev = lines.last().map_or(Digest32([0u8; 32]), |(_, d)| *d);
        let line = BootLine {
            seq: lines.len() as u64,
            prev,
            body,
        };
        let raw = encode_boot_line(&line).unwrap();
        let dig = line_digest(&raw);
        lines.push((raw, dig));
        dig
    }
    let b = ForecastRecordSansWorld {
        question: question_id(&q),
        estimand: measurand(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId("tx-east".into())),
            time: TemporalSupport::Span(q.target_window()),
            cluster: None,
        },
        dist: Representation::Closed(dirac),
        info_set: InputManifestDigest(info_dig),
        rule: RegistrationRule::Strict,
        resolver: ResolverId("tx.ttpt.pine_saw".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        window: q.target_window(),
        scoring: ttpt_study(&q).scoring,
        baselines: vec![],
        author: Principal::Baseline {
            id: BaselineId("persistence".into()),
        },
        segment: SegmentKey {
            family: FamilyKind::World,
            estimand: measurand(),
            lane: LaneId("ttpt.pine_saw".into()),
            region: RegionId("tx-east".into()),
            horizon: Days(30),
            procedure: Digest32([0x55; 32]),
            correction: CorrectionTag::Raw,
        },
        lane: LaneId("ttpt.pine_saw".into()),
        status_p: None,
    };
    let b_dig = push_boot_line(
        &mut lines,
        BootBody::Forecast {
            batch: 1,
            record: BootRecord(encode_without_world(&b).unwrap()),
        },
    );
    let mut c = b;
    c.dist = Representation::Closed(DistSpec::Normal { mu: 31.5, sd: 2.0 });
    c.author = Principal::Model {
        id: ModelId("boot-model".into()),
        version: SemVer {
            major: 1,
            minor: 0,
            patch: 0,
        },
    };
    c.baselines = vec![b_dig];
    push_boot_line(
        &mut lines,
        BootBody::Forecast {
            batch: 1,
            record: BootRecord(encode_without_world(&c).unwrap()),
        },
    );

    let head_seq = (lines.len() - 1) as u64;
    let head = lines[head_seq as usize].1;
    let info_sets = receipt_info_sets_digest(&[info_dig]).unwrap();
    let manifest = bootreceipt_manifest(head_seq, head, info_sets);
    let tok = GitReceiveToken::sign_with_seed(
        &WITNESS_SEED,
        manifest,
        COMMIT_HEX,
        REFNAME,
        t(receipt_day),
    )
    .unwrap()
    .encode()
    .unwrap();
    push_boot_line(
        &mut lines,
        BootBody::Receipt(BootReceipt {
            head_seq,
            head,
            info_sets,
            witness: WitnessKind::GitReceive,
            token: tok,
            at: witness_bounds(t(receipt_day)),
        }),
    );

    let mut ndjson = Vec::new();
    for (raw, _) in &lines {
        ndjson.extend_from_slice(raw);
        ndjson.push(b'\n');
    }
    fs::write(chain_dir.join("chain.ndjson"), ndjson).unwrap();
    let qs = BTreeMap::from([(question_id(&q), q)]);
    let h0 = reg.expected_head().unwrap();
    let report = import_bootchain(
        &mut reg,
        &chain_dir,
        h0,
        &BootImportOptions {
            questions: Some(&qs),
            archive: None,
        },
    )
    .unwrap();
    let head_anchor = CellJournal::open(
        store,
        CELL_FCST,
        world,
        StoreOptions {
            storage_model: StorageModel::ReadOnly,
            ..StoreOptions::default()
        },
    )
    .unwrap()
    .anchor()
    .unwrap();
    obj([
        ("head", head_anchor.to_value()),
        ("imported", Value::Int(report.imported.len() as i128)),
        ("ineligible", Value::Int(report.ineligible.len() as i128)),
    ])
}

fn inspect(store: &Path, world_sel: &str) -> Value {
    let world = world_from_selector(world_sel);
    let journal = CellJournal::open(
        store,
        CELL_FCST,
        world,
        StoreOptions {
            storage_model: StorageModel::ReadOnly,
            ..StoreOptions::default()
        },
    )
    .unwrap();
    let cas = CasStore::open(store).unwrap();
    let mut rows = Vec::new();
    for row in journal.records().unwrap() {
        if row.kind != RecordKind::Registration {
            continue;
        }
        let body = cas.get(row.body, 16 * 1024 * 1024).unwrap();
        let (id, rec, boot) = decode_registration_body(&body).unwrap();
        rows.push(obj([
            ("author", rec.author.to_value()),
            ("baselines", rec.baselines.to_value()),
            ("boot", Value::Bool(boot.is_some())),
            ("correction", rec.segment.correction.to_value()),
            ("id", id.to_value()),
            ("info_set", rec.info_set.to_value()),
            ("procedure", rec.segment.procedure.to_value()),
            ("question", rec.question.to_value()),
            ("recorded", row.recorded.to_value()),
            ("rule", rec.rule.to_value()),
            ("seq", row.seq.to_value()),
        ]));
    }
    obj([
        ("head", journal.anchor().unwrap().to_value()),
        ("records", Value::Array(rows)),
    ])
}

fn emit(v: &Value) {
    println!("{}", String::from_utf8(canonical::encode(v).unwrap()).unwrap());
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("usage: forecast_trust_probe <cmd> <store> <world> [extra...]");
        return ExitCode::from(2);
    }
    let cmd = args[0].as_str();
    let store = PathBuf::from(&args[1]);
    let world = args[2].as_str();
    let out = match cmd {
        "setup" => setup_store(&store, world),
        "sign_head_at" => sign_head_at(&store, world, args[3].parse::<i64>().unwrap()),
        "inject_epoch" => inject_epoch_record(&store, world, &args[3]),
        "stage_first_pub" => stage_first_pub(&store, world, args[3].parse::<i64>().unwrap()),
        "import_boot" => import_boot(
            &store,
            world,
            &args[3],
            args[4].parse::<i64>().unwrap(),
        ),
        "retain_empty" => {
            let dig = retain_info_set(&store, &[]).unwrap();
            obj([("info_set", dig.to_value())])
        }
        "inspect" => inspect(&store, world),
        other => {
            eprintln!("unknown cmd: {other}");
            return ExitCode::from(2);
        }
    };
    emit(&out);
    ExitCode::SUCCESS
}
