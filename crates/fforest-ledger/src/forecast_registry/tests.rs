mod week1;

use super::baselines::{build_persistence_dirac, build_seasonal_naive_dirac, store_reference_basis};
use super::eligibility::{Eligibility, InfoSetSnapshots, batch_eligibility};
use super::resolve::{
    SnapshotOutcomeRow, SnapshotPayload, auction_status_table, load_question_resolutions, resolve,
    resolve_observed, verify_outcome_claim_origin,
};
use super::snapshot_import::{
    LocalGitReceiveSubmitter, StagedSnapshotBundle, WitnessOutage, first_publication,
    import_snapshot, snapshot, snapshot_index,
};
use super::verbs::{self, DueRequest, LedgerRequest, ResolveRequest};
use super::{FcstRegistry, RegistrationBatch};
use crate::cas::CasStore;
use crate::ledger::store::{CommitPoint, StorageModel, StoreOptions};
use crate::ledger::{LedgerRecord, RecordKind};
use crate::witness::{
    GitReceiveToken, WitnessKeyRow, WitnessKeys, WitnessKind, WitnessReceipt,
    encode as encode_witness, head_manifest, synthetic_keypair,
};
use fforest_claim::claim::Claim;
use fforest_claim::claim::codec::{DecodedClaim, decode_with_table};
use fforest_claim::claim::representation::{CodeClass, CodeClassTable, Representation};
use fforest_claim::claim::support::{SpatialSupport, TemporalSupport};
use fforest_core::canonical::{Value, decode};
use fforest_core::data_contract::{
    Cadence, EvidenceMethod, OutcomeVintageRule, OutcomeProductRecord, ResolverSourceSpec, RowState,
};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, BaselineId, CELL_FCST, CodeClassId, CodeId, Digest32, EvalId,
    FamilyDigest, ForecastId, HostId, InputManifestDigest, InstitutionId, LaneId, MethodEditionId,
    ModelId, PersonId, Principal, RegionId, ReleaseId, ResolverId, RoleId, SemVer, SeriesId,
    SessionId, SnapshotId, SourceId, TenantId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::{
    InputNeed, REF_218, REF_221, REF_222, REF_223, REF_224, REF_225, REF_235, REF_238, REF_239,
    REF_256, REF_258, REF_270, REF_330,
};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{
    CivilDate, Days, ForestTime, TimeBounds, TimeEvidence, TimeInterval, TimeSource, VintageRef,
};
use fforest_core::units::{
    BasisSet, DistSpec, EvidenceClass, ExactQty, FamilyKind, Interval, MeasUnit, MeasurandId,
    QuantityKind, Ratio,
};
use fforest_verify::forecast::{
    CorrectionTag, ForecasterIdentity, MetricStatistic, PairingObservation, Question,
    RegistrationRule, ResolutionKind, SegmentKey, StudyPurpose, StudyRecord, TestRegime,
    UpdateDesign, counts, encode_study, encode_v2, forecast_id, paired_difference,
    parse_baseline_cli_token, public_real_world, question_id, study_record_digest,
};
use fforest_verify::scores::{
    AuctionObservation, AuctionStatus, LossSpan, PriceNorm, PriceObservation, ScoreOutcome,
    ScoringRule, SlotWeights, Span, StatusSet,
};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static DIR_COUNTER: AtomicU64 = AtomicU64::new(0);
const EXT4_EVIDENCE: Digest32 = Digest32([0xE4; 32]);
const WITNESS_SEED: [u8; 32] = [0x42; 32];
const COMMIT_HEX: &str = "0c02079000000000000000000000000000000000";

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(tag: &str) -> Self {
        // Under target/ so Linux x86_64 ext4 workers satisfy StorageModel::RecordedExt4LinuxX86_64.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/wp08-tests")
            .join(format!(
                "{tag}-{}-{}",
                std::process::id(),
                DIR_COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create scratch dir");
        Self(root)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn ts(year: i32, month: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, month, day).unwrap(), 0).unwrap()
}

fn bounds(lo: ForestTime, hi: ForestTime, source: TimeSource) -> TimeBounds {
    TimeBounds::new(
        lo,
        hi,
        TimeEvidence {
            source,
            receipt: None,
        },
    )
    .unwrap()
}

fn writable_options() -> StoreOptions {
    StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: EXT4_EVIDENCE,
        },
        ..StoreOptions::default()
    }
}

fn witness_keys() -> WitnessKeys {
    let (pub_key, key_id) = synthetic_keypair(&WITNESS_SEED);
    WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: "origin".into(),
        ed25519_pub: pub_key,
        key_id,
        added_by: human_mirror(),
    }])
    .unwrap()
}

fn human_owner() -> Principal {
    Principal::Human {
        person: PersonId("owner-1".into()),
        role: RoleId("owner".into()),
    }
}

fn human_mirror() -> Principal {
    Principal::Human {
        person: PersonId("mirror-ops".into()),
        role: RoleId("fforest-mirror".into()),
    }
}

fn decode_claim_v2(bytes: &[u8], table: &CodeClassTable) -> Result<Claim, fforest_core::refusal::Refusal> {
    match decode_with_table(bytes, table)? {
        DecodedClaim::V2(c) => Ok(c),
        DecodedClaim::V1(_) => panic!("expected FMT-CLAIM-2"),
    }
}

fn agent_author() -> Principal {
    Principal::Agent {
        program: "codex".into(),
        model: "gpt-5".into(),
        version: "1.0.0".into(),
        session: SessionId("sess-wp08".into()),
    }
}

fn model_author() -> Principal {
    Principal::Model {
        id: ModelId("ttpt-v1".into()),
        version: SemVer {
            major: 1,
            minor: 0,
            patch: 0,
        },
    }
}

fn persistence_author() -> Principal {
    Principal::Baseline {
        id: BaselineId::new("persistence").unwrap(),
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
        prior_rho: Some((0.05, 0.25)),
    }
}

fn ga_fia_resolver(rule: OutcomeVintageRule) -> ResolverSourceSpec {
    ResolverSourceSpec {
        source_key: "usfs.fia".into(),
        stream_id: "ga.fia.plot_grm".into(),
        region_domain: "us-ga".into(),
        cluster_unit: "county_panel".into(),
        unit_basis: "ft3/acre/yr".into(),
        outcome_vintage_rule: rule,
        expected_lag_days: (204, 432),
        cadence: Cadence::Annual,
        prior_rho: Some((0.1, 0.3)),
    }
}

fn sample_measurand() -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Price,
        MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
        BasisSet::new(),
    )
    .unwrap()
}

fn ttpt_question() -> Question {
    Question {
        source: SourceId("tx.tfs.ttpt".into()),
        series: SeriesId("pine-saw-east".into()),
        target: TimeInterval::new(ts(2026, 1, 1), ts(2026, 3, 1)).unwrap(),
    }
}

fn sample_support(q: &Question) -> fforest_claim::claim::support::Support {
    fforest_claim::claim::support::Support {
        landbase: None,
        space: SpatialSupport::Region(RegionId::new("tx-east").unwrap()),
        time: TemporalSupport::Span(q.target_window()),
        cluster: None,
    }
}

fn sample_segment(horizon_days: u32) -> SegmentKey {
    let fi = ForecasterIdentity::new(d(0x11), d(0x22), d(0x33), d(0x44), d(0x55), d(0x66));
    SegmentKey::for_forecaster(
        FamilyKind::World,
        sample_measurand(),
        LaneId::new("tx.ttpt.pine_saw").unwrap(),
        RegionId::new("tx-east").unwrap(),
        Days(horizon_days),
        &fi,
        CorrectionTag::Raw,
    )
}

fn sample_study(q: &Question, horizon_days: u32, purpose: StudyPurpose) -> StudyRecord {
    StudyRecord {
        version: 1,
        lane: LaneId::new("tx.ttpt.pine_saw").unwrap(),
        calendar: vec![ts(2026, 3, 31)],
        roster: vec![(ts(2026, 3, 31), question_id(q))],
        design: UpdateDesign::QuarterMerge,
        estimand: sample_measurand(),
        support: sample_support(q),
        family: FamilyKind::World,
        region: RegionId::new("tx-east").unwrap(),
        horizon: Days(horizon_days),
        resolver: ResolverId("tx.ttpt.pine_saw".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(20, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        },
        domain: Some(Interval::new(0.0, 100.0).unwrap()),
        regime: TestRegime::AnytimeValid,
        clusters: vec![("release_epoch".into(), 1)],
        hindcast_weight: Ratio::ONE,
        tolerances: vec![(
            MetricStatistic::Coverage {
                level: Ratio::new(4, 5).unwrap(),
            },
            fforest_claim::claim::interval::IntervalEnds::Closed {
                lo: ExactQty {
                    mantissa: 75,
                    scale: 2,
                    unit: MeasUnit(21),
                },
                hi: ExactQty {
                    mantissa: 85,
                    scale: 2,
                    unit: MeasUnit(21),
                },
            },
        )],
        power: None,
        purpose,
    }
}

fn open_reg(dir: &ScratchDir, world: WorldKind) -> FcstRegistry {
    let mut reg = FcstRegistry::open(&dir.0, world, writable_options()).unwrap();
    reg.register_resolver(ttpt_resolver()).unwrap();
    reg.set_witness_config("origin", witness_keys());
    reg.set_ledger_clock(bounds(
        ts(2025, 12, 15),
        ts(2025, 12, 15),
        TimeSource::HostClock,
    ));
    reg
}

fn make_candidate_and_baseline(
    reg: &FcstRegistry,
    q: &Question,
    rule: RegistrationRule,
    cand_mu: f64,
    info_set: InputManifestDigest,
) -> (fforest_verify::forecast::ForecastRecord, fforest_verify::forecast::ForecastRecord) {
    let mut cas = CasStore::open(reg.base()).unwrap();
    let dirac = build_persistence_dirac(
        &mut cas,
        ExactQty {
            mantissa: 3100,
            scale: 2,
            unit: MeasUnit(1),
        },
        &q.source,
        "last-eligible-bimonthly-v1",
    )
    .unwrap();
    let baseline = fforest_verify::forecast::ForecastRecord {
        question: question_id(q),
        estimand: sample_measurand(),
        support: sample_support(q),
        dist: Representation::Closed(dirac),
        info_set,
        rule,
        resolver: ResolverId("tx.ttpt.pine_saw".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        window: q.target_window(),
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(20, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        },
        baselines: vec![],
        author: persistence_author(),
        segment: sample_segment(60),
        world: reg.world().clone(),
        lane: LaneId::new("tx.ttpt.pine_saw").unwrap(),
        status_p: None,
    };
    let b_id = forecast_id(&encode_v2(&baseline).unwrap());
    let candidate = fforest_verify::forecast::ForecastRecord {
        dist: Representation::Closed(DistSpec::Normal { mu: cand_mu, sd: 3.0 }),
        baselines: vec![b_id],
        author: agent_author(),
        ..baseline.clone()
    };
    (baseline, candidate)
}

fn make_staged_snapshot(
    source: &str,
    release: &str,
    published: TimeBounds,
    mirror: Principal,
    blob: Vec<u8>,
) -> (StagedSnapshotBundle, SnapshotId) {
    let blob_sha = sha256(&blob);
    let snap = Snapshot::new(
        SourceId(source.into()),
        VintageRef {
            source: SourceId(source.into()),
            tag: release.into(),
        },
        ReleaseId(release.into()),
        published,
        blob_sha,
        published.hi,
        sha256(b"public-domain-terms-v1"),
        mirror,
    )
    .unwrap();
    let id = snap.id();
    let bytes = snap.p8_bytes();
    (
        StagedSnapshotBundle {
            snapshot_bytes: bytes,
            publisher_blob: blob,
            mirror_receipt: None,
        },
        id,
    )
}

fn append_head_witness(
    reg: &mut FcstRegistry,
    received: ForestTime,
    kind: WitnessKind,
    tamper_sig: bool,
    tamper_manifest: bool,
) -> WitnessReceipt {
    let mut journal = reg.open_fcst_journal().unwrap();
    let head = journal.head().unwrap().unwrap();
    let anchor = journal.anchor().unwrap();
    let manifest = if tamper_manifest {
        d(0xFE)
    } else {
        head_manifest(&anchor)
    };
    let receipt = match kind {
        WitnessKind::GitReceive => {
            let mut tok = GitReceiveToken::sign_with_seed(
                &WITNESS_SEED,
                manifest,
                COMMIT_HEX,
                "refs/heads/witness-fcst",
                received,
            )
            .unwrap();
            if tamper_sig {
                tok.signature[0] ^= 0xFF;
            }
            WitnessReceipt {
                head: anchor.clone(),
                manifest,
                witness: WitnessKind::GitReceive,
                token: tok.encode().unwrap(),
                at: bounds(received, received, TimeSource::Witness),
            }
        }
        WitnessKind::Rfc3161Tsa => WitnessReceipt {
            head: anchor.clone(),
            manifest,
            witness: WitnessKind::Rfc3161Tsa,
            token: b"tsa-der-stub".to_vec(),
            at: bounds(received, received, TimeSource::Witness),
        },
        WitnessKind::HarnessVirtual => WitnessReceipt {
            head: anchor.clone(),
            manifest,
            witness: WitnessKind::HarnessVirtual,
            token: b"lab-virtual-tick-1".to_vec(),
            at: bounds(received, received, TimeSource::Witness),
        },
    };
    let bytes = encode_witness(&receipt).unwrap();
    let mut cas = CasStore::open(reg.base()).unwrap();
    let obj = cas.put_bytes(&bytes).unwrap();
    let rec = LedgerRecord {
        cell: CELL_FCST,
        epoch: head.epoch(),
        seq: head.seq() + 1,
        prev: head.digest(),
        body: obj.root,
        cites: vec![],
        kind: RecordKind::Witness,
        author: None,
        recorded: receipt.at,
    };
    journal
        .append(head.expected(), &anchor, &[rec], |_| Ok(()))
        .unwrap();
    receipt
}

// ================================================================================================
// BD-277 Tests
// ================================================================================================

#[test]
fn registration_record_kind_and_cell() {
    let dir = ScratchDir::new("bd277-kind-cell");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let (base, cand) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        InputManifestDigest(d(1)),
    );
    let expected = reg.expected_head().unwrap();
    let ids = reg
        .register(
            RegistrationBatch {
                records: vec![base.clone(), cand.clone()],
                questions: BTreeMap::from([(question_id(&q), q.clone())]),
            },
            expected,
        )
        .unwrap();
    assert_eq!(ids.len(), 2);

    let recs = reg.open_fcst_journal().unwrap().records().unwrap();
    assert_eq!(recs.len(), 2);
    let cas = CasStore::open(reg.base()).unwrap();
    for (rec, expected_fcst) in recs.iter().zip([&base, &cand]) {
        assert_eq!(rec.cell, CELL_FCST);
        assert_eq!(rec.kind, RecordKind::Registration);
        let stored_bytes = cas.get(rec.body, 16 * 1024 * 1024).unwrap();
        assert_eq!(stored_bytes, encode_v2(expected_fcst).unwrap());
    }
}

#[test]
fn batch_is_one_transaction() {
    let dir = ScratchDir::new("bd277-one-tx");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let (base, cand) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        InputManifestDigest(d(2)),
    );
    let expected = reg.expected_head().unwrap();
    // Inject crash before HeadRenamed -> neither baseline nor candidate commits.
    let err = reg.register_observed(
        RegistrationBatch {
            records: vec![base, cand],
            questions: BTreeMap::new(),
        },
        expected,
        |pt| {
            if pt == CommitPoint::TemporaryHeadSynced {
                Err(io::Error::other("simulated power loss"))
            } else {
                Ok(())
            }
        },
    );
    assert!(err.is_err());
    let mut j = reg.open_fcst_journal().unwrap();
    j.recover().unwrap();
    assert_eq!(j.records().unwrap().len(), 0);
}

#[test]
fn register_idempotent_same_bytes() {
    let dir = ScratchDir::new("bd277-idemp");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let (base, cand) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        InputManifestDigest(d(3)),
    );
    let batch = RegistrationBatch {
        records: vec![base, cand],
        questions: BTreeMap::new(),
    };
    let h0 = reg.expected_head().unwrap();
    let ids1 = reg.register(batch.clone(), h0).unwrap();
    let h1 = reg.expected_head().unwrap();
    let ids2 = reg.register(batch, h1).unwrap();
    let h2 = reg.expected_head().unwrap();
    assert_eq!(ids1, ids2);
    assert_eq!(h1, h2);
}

#[test]
fn register_question_batch_retry_detects_conflicting_bytes() {
    let dir = ScratchDir::new("bd277-conflict");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let id = question_id(&q);
    let (base, cand) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        InputManifestDigest(d(3)),
    );
    let batch = RegistrationBatch {
        records: vec![base, cand],
        questions: BTreeMap::from([(id, q.clone())]),
    };
    let h0 = reg.expected_head().unwrap();
    let first = reg.register(batch.clone(), h0).unwrap();
    let head = reg.expected_head().unwrap();
    let path = reg
        .base()
        .join("questions")
        .join(format!("{}.json", id.0.to_hex()));
    let mut other = q.clone();
    other.series = SeriesId("another-series".into());
    fs::write(&path, other.p8_bytes()).unwrap();
    let err = reg.register(batch.clone(), head).unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert_eq!(reg.expected_head().unwrap(), head);
    assert_eq!(fs::read(&path).unwrap(), other.p8_bytes());
    fs::write(path, q.p8_bytes()).unwrap();
    assert_eq!(reg.register(batch, head).unwrap(), first);
    assert_eq!(reg.expected_head().unwrap(), head);
}

#[test]
fn changed_view_is_new_forecast() {
    let dir = ScratchDir::new("bd277-changed-view");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let study = sample_study(&q, 60, StudyPurpose::Calibration);
    let h0 = reg.expected_head().unwrap();
    let (sid, _) = reg.commit_study(&study, human_owner(), h0).unwrap();

    let (b1, c1) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        InputManifestDigest(d(4)),
    );
    let proc_id = c1.segment.procedure;
    let h1 = reg.expected_head().unwrap();
    let ids1 = reg
        .register(
            RegistrationBatch {
                records: vec![b1, c1],
                questions: BTreeMap::new(),
            },
            h1,
        )
        .unwrap();

    let (b2, c2) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        36.5,
        InputManifestDigest(d(4)),
    );
    let h2 = reg.expected_head().unwrap();
    let ids2 = reg
        .register(
            RegistrationBatch {
                records: vec![b2, c2],
                questions: BTreeMap::new(),
            },
            h2,
        )
        .unwrap();

    assert_ne!(ids1[1], ids2[1]);
    // Both stored, but scored_candidate returns the FIRST committed one (lowest seq).
    let scored = reg
        .scored_candidate(sid, question_id(&q), proc_id)
        .unwrap();
    assert_eq!(scored.value, Some(ids1[1]));
}

#[test]
fn study_resolution_by_roster() {
    let dir = ScratchDir::new("bd277-roster");
    let mut reg = open_reg(&dir, public_real_world());
    let q1 = ttpt_question();
    let q_unrostered = Question {
        source: SourceId("tx.tfs.ttpt".into()),
        series: SeriesId("unrostered".into()),
        target: q1.target,
    };
    let s1 = sample_study(&q1, 60, StudyPurpose::Calibration);
    let mut s2 = sample_study(&q1, 60, StudyPurpose::Calibration);
    s2.calendar = vec![ts(2026, 6, 30)];
    s2.roster = vec![(ts(2026, 6, 30), question_id(&q1))];
    s2.lane = LaneId::new("tx.ttpt.alt").unwrap();

    let h0 = reg.expected_head().unwrap();
    reg.commit_study(&s1, human_owner(), h0).unwrap();
    let h1 = reg.expected_head().unwrap();
    reg.commit_study(&s2, human_owner(), h1).unwrap();

    assert_eq!(reg.studies_for(question_id(&q1), None).unwrap().value.len(), 2);
    assert_eq!(
        reg.studies_for(question_id(&q_unrostered), None)
            .unwrap()
            .value
            .len(),
        0
    );
}

#[test]
fn study_binding_by_lead_horizon() {
    let dir = ScratchDir::new("bd277-lead-horizon");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let s_1ahead = sample_study(&q, 30, StudyPurpose::Calibration);
    let mut s_3ahead = sample_study(&q, 90, StudyPurpose::Calibration);
    s_3ahead.calendar = vec![ts(2026, 6, 30)];
    s_3ahead.roster = vec![(ts(2026, 6, 30), question_id(&q))];

    let h0 = reg.expected_head().unwrap();
    let (id1, _) = reg.commit_study(&s_1ahead, human_owner(), h0).unwrap();
    let h1 = reg.expected_head().unwrap();
    let (id3, _) = reg.commit_study(&s_3ahead, human_owner(), h1).unwrap();

    let bind1 = reg.studies_for(question_id(&q), Some(Days(30))).unwrap();
    let bind3 = reg.studies_for(question_id(&q), Some(Days(90))).unwrap();
    assert_eq!(bind1.value.len(), 1);
    assert_eq!(bind1.value[0].0, id1);
    assert_eq!(bind3.value.len(), 1);
    assert_eq!(bind3.value[0].0, id3);
}

#[test]
fn study_purpose_goldens() {
    let q = ttpt_question();
    let s_cal = sample_study(&q, 60, StudyPurpose::Calibration);
    let s_val = sample_study(&q, 60, StudyPurpose::ValidationOnly);
    assert_eq!(s_cal.id().unwrap(), s_val.id().unwrap());
    let b_cal = encode_study(&s_cal).unwrap();
    let b_val = encode_study(&s_val).unwrap();
    assert_ne!(b_cal, b_val);
    assert_ne!(study_record_digest(&b_cal), study_record_digest(&b_val));
}

#[test]
fn fill_from_study_221_and_lead_rules() {
    let dir = ScratchDir::new("bd277-fill");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();

    // Unrostered -> 221 naming `fforest forecast lanes`.
    let err = reg
        .fill_from_study(
            &q,
            Representation::Closed(DistSpec::Normal { mu: 30.0, sd: 2.0 }),
            RegistrationRule::Availability,
            vec![],
            agent_author(),
            d(1),
            InputManifestDigest(d(2)),
            None,
        )
        .unwrap_err();
    assert_eq!(err.code(), REF_221);
    assert_eq!(err.exit().0, 3);
    assert!(err.fix_hint().contains("fforest forecast lanes"));

    // One open study -> fill succeeds with window == target.
    let s30 = sample_study(&q, 30, StudyPurpose::Calibration);
    let h0 = reg.expected_head().unwrap();
    reg.commit_study(&s30, human_owner(), h0).unwrap();
    let filled = reg
        .fill_from_study(
            &q,
            Representation::Closed(DistSpec::Normal { mu: 30.0, sd: 2.0 }),
            RegistrationRule::Availability,
            vec![],
            agent_author(),
            d(1),
            InputManifestDigest(d(2)),
            None,
        )
        .unwrap();
    assert_eq!(filled.window, q.target_window());
    assert_eq!(filled.segment.horizon, Days(30));

    // Second open study (horizon 90) -> fill_from_study_lead_required_221 (None refuses 221 naming each StudyId & horizon).
    let mut s90 = sample_study(&q, 90, StudyPurpose::Calibration);
    s90.calendar = vec![ts(2026, 6, 30)];
    s90.roster = vec![(ts(2026, 6, 30), question_id(&q))];
    let h1 = reg.expected_head().unwrap();
    reg.commit_study(&s90, human_owner(), h1).unwrap();

    let err_ambig = reg
        .fill_from_study(
            &q,
            Representation::Closed(DistSpec::Normal { mu: 30.0, sd: 2.0 }),
            RegistrationRule::Availability,
            vec![],
            agent_author(),
            d(1),
            InputManifestDigest(d(2)),
            None,
        )
        .unwrap_err();
    assert_eq!(err_ambig.code(), REF_221);
    assert!(err_ambig.fix_hint().contains("30d"));
    assert!(err_ambig.fix_hint().contains("90d"));

    // fill_from_study_binds_by_lead (B3D-FINAL2-08): Some(90) binds cleanly; Some(120) refuses 221.
    let filled90 = reg
        .fill_from_study(
            &q,
            Representation::Closed(DistSpec::Normal { mu: 30.0, sd: 2.0 }),
            RegistrationRule::Availability,
            vec![],
            agent_author(),
            d(1),
            InputManifestDigest(d(2)),
            Some(Days(90)),
        )
        .unwrap();
    assert_eq!(filled90.segment.horizon, Days(90));

    let err_missing_lead = reg
        .fill_from_study(
            &q,
            Representation::Closed(DistSpec::Normal { mu: 30.0, sd: 2.0 }),
            RegistrationRule::Availability,
            vec![],
            agent_author(),
            d(1),
            InputManifestDigest(d(2)),
            Some(Days(120)),
        )
        .unwrap_err();
    assert_eq!(err_missing_lead.code(), REF_221);
}

#[test]
fn study_second_body_223_and_study_agent_330() {
    let dir = ScratchDir::new("bd277-study-guards");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let s1 = sample_study(&q, 60, StudyPurpose::Calibration);

    // Agent commit refuses 330 (exit 7).
    let h0 = reg.expected_head().unwrap();
    let err_agent = reg.commit_study(&s1, agent_author(), h0).unwrap_err();
    assert_eq!(err_agent.code(), REF_330);
    assert_eq!(err_agent.exit().0, 7);
    assert_eq!(reg.expected_head().unwrap(), h0);

    // Human commit succeeds; identical commit is idempotent.
    let (sid1, dig1) = reg.commit_study(&s1, human_owner(), h0).unwrap();
    let h1 = reg.expected_head().unwrap();
    let (sid2, dig2) = reg.commit_study(&s1, human_owner(), h1).unwrap();
    assert_eq!((sid1, dig1), (sid2, dig2));
    assert_eq!(reg.expected_head().unwrap(), h1);

    // Different body under the same StudyId refuses 223 (exit 6).
    let mut s_conflict = s1.clone();
    s_conflict.purpose = StudyPurpose::ValidationOnly;
    let err_223 = reg.commit_study(&s_conflict, human_owner(), h1).unwrap_err();
    assert_eq!(err_223.code(), REF_223);
    assert_eq!(err_223.exit().0, 6);
    assert_eq!(reg.expected_head().unwrap(), h1);
}

#[test]
fn gate_eligible_computed_and_amend_refuses_223() {
    let dir = ScratchDir::new("bd277-elig-amend");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let empty_info = super::inputs::retain_info_set(reg.base(), &[]).unwrap();
    let (b, c) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        empty_info,
    );
    let h0 = reg.expected_head().unwrap();
    let ids = reg
        .register(
            RegistrationBatch {
                records: vec![b, c],
                questions: BTreeMap::new(),
            },
            h0,
        )
        .unwrap();

    // Before witness: computed gate_eligible is Ineligible(225).
    let v_before = reg
        .view(ids[1], Some(ts(2026, 4, 1)), &InfoSetSnapshots::default())
        .unwrap()
        .unwrap();
    assert!(matches!(v_before.gate_eligible(), Eligibility::Ineligible(r) if r.code() == REF_225));

    // After valid witness before availability: computed gate_eligible flips to Eligible without rewriting forecast.
    append_head_witness(&mut reg, ts(2025, 12, 20), WitnessKind::GitReceive, false, false);
    let v_after = reg
        .view(ids[1], Some(ts(2026, 4, 1)), &InfoSetSnapshots::default())
        .unwrap()
        .unwrap();
    assert_eq!(v_after.gate_eligible(), &Eligibility::Eligible);
    assert!(v_after.witness().is_some());

    // Amend body replace, RecordKind::Amend, and RecordKind::Supersede all refuse 223 with bytes unchanged.
    let head_before = reg.expected_head().unwrap();
    let err_rep = reg.amend_forecast(ids[1], b"{}", head_before).unwrap_err();
    assert_eq!(err_rep.code(), REF_223);
    assert_eq!(err_rep.exit().0, 6);

    let first_reg_dig = v_after.record_ref().digest;
    for kind in [RecordKind::Amend, RecordKind::Supersede] {
        let h = reg.expected_head().unwrap();
        let rec = LedgerRecord {
            cell: CELL_FCST,
            epoch: h.epoch,
            seq: h.seq + 1,
            prev: h.digest,
            body: d(0x99),
            cites: vec![first_reg_dig],
            kind,
            author: Some(agent_author()),
            recorded: reg.ledger_clock(),
        };
        let err = reg.append_raw_guarded(rec, h).unwrap_err();
        assert_eq!(err.code(), REF_223);
        assert_eq!(err.exit().0, 6);
        assert_eq!(reg.expected_head().unwrap(), head_before);
    }
}

#[test]
fn stale_head_refuses_238_and_missing_author_refuses_235() {
    let dir = ScratchDir::new("bd277-238-235");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let h0 = reg.expected_head().unwrap();

    // Missing author on raw Registration refuses 235 (exit 3).
    let no_author = LedgerRecord {
        cell: CELL_FCST,
        epoch: h0.epoch,
        seq: h0.seq + 1,
        prev: h0.digest,
        body: d(0x11),
        cites: vec![],
        kind: RecordKind::Registration,
        author: None,
        recorded: reg.ledger_clock(),
    };
    let err_235 = reg.append_raw_guarded(no_author, h0).unwrap_err();
    assert_eq!(err_235.code(), REF_235);
    assert_eq!(err_235.exit().0, 3);

    // Advance head then submit with stale h0 -> 238 (exit 6).
    let (b1, c1) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        InputManifestDigest(d(6)),
    );
    reg.register(
        RegistrationBatch {
            records: vec![b1, c1],
            questions: BTreeMap::new(),
        },
        h0,
    )
    .unwrap();
    let (b2, c2) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        35.0,
        InputManifestDigest(d(7)),
    );
    let err_238 = reg
        .register(
            RegistrationBatch {
                records: vec![b2, c2],
                questions: BTreeMap::new(),
            },
            h0,
        )
        .unwrap_err();
    assert_eq!(err_238.code(), REF_238);
    assert_eq!(err_238.exit().0, 6);
}

#[test]
fn prior_cap_elicited_only_after_commit_and_index_rebuild_equal() {
    let dir = ScratchDir::new("bd277-prior-cap");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    assert!(reg.prior_cap(&ForecastId(d(0x99))).unwrap().is_none());

    let (b, c) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        InputManifestDigest(d(8)),
    );
    let h0 = reg.expected_head().unwrap();
    let ids = reg
        .register(
            RegistrationBatch {
                records: vec![b, c],
                questions: BTreeMap::new(),
            },
            h0,
        )
        .unwrap();

    let cap = reg.prior_cap(&ids[1]).unwrap().unwrap();
    assert_eq!(cap.transform(), ids[1].0);
    assert_eq!(cap.ceiling(), &EvidenceClass::Elicited);
    assert!(!cap.enclosure_certified());

    // Projection rebuild equality & explicit anchor.
    let p1 = reg.build_index().unwrap();
    let e1 = p1.canonical_bytes().unwrap();
    drop(p1);
    let p2 = reg.build_index().unwrap();
    let e2 = p2.canonical_bytes().unwrap();
    assert_eq!(e1, e2);
    assert!(p2.anchor().seq_of(CELL_FCST).is_some());
}

// ================================================================================================
// BD-880 Snapshot Import Tests
// ================================================================================================

#[test]
fn bd880_snapshot_import_all_cases() {
    let dir = ScratchDir::new("bd880-all");
    let mut reg = open_reg(&dir, public_real_world());
    reg.register_resolver(ga_fia_resolver(OutcomeVintageRule::FirstPublicationHashed))
        .unwrap();
    let submitter = LocalGitReceiveSubmitter {
        seed: WITNESS_SEED,
        commit_id: COMMIT_HEX.into(),
        refname: "refs/heads/witness-snap".into(),
        received: ts(2026, 4, 2),
    };

    // 1. import_appends_snapshotimport_in_cell_fcst + witness_manifest_is_snapshot_id + read_join_sets_witness_not_id
    let (bundle, sid) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-Q1",
        bounds(ts(2026, 4, 1), ts(2026, 4, 1), TimeSource::Publisher),
        human_mirror(),
        b"ttpt-2026-q1-pine-saw".to_vec(),
    );
    let h0 = reg.expected_head().unwrap();
    let out = import_snapshot(&mut reg, &bundle, sid, h0, &submitter).unwrap();
    assert!(!out.deduped);
    assert_eq!(out.snapshot, sid);
    assert!(out.witness.is_some());

    let view = snapshot(&reg, sid).unwrap().unwrap();
    assert_eq!(view.snapshot.witness(), out.witness);
    assert_eq!(view.snapshot.id(), sid); // witness never alters SnapshotId!

    // 2. repeated_id_dedupes_to_first
    let h_after = reg.expected_head().unwrap();
    let out_dup = import_snapshot(&mut reg, &bundle, sid, h_after, &submitter).unwrap();
    assert!(out_dup.deduped);
    assert_eq!(out_dup.record, out.record);
    assert_eq!(reg.expected_head().unwrap(), h_after);

    // 3. tampered_byte_refuses_218
    let mut tampered = bundle.clone();
    tampered.snapshot_bytes[10] ^= 0x01;
    let err_tamper = import_snapshot(&mut reg, &tampered, sid, h_after, &submitter).unwrap_err();
    assert_eq!(err_tamper.code(), REF_218);
    assert_eq!(err_tamper.exit().0, 8);
    assert_eq!(reg.expected_head().unwrap(), h_after);

    // 4. noncanonical_or_witness_set_refuses_218
    let mut noncanon = bundle.clone();
    noncanon.snapshot_bytes.insert(0, b' ');
    assert_eq!(
        import_snapshot(&mut reg, &noncanon, sid, h_after, &submitter)
            .unwrap_err()
            .code(),
        REF_218
    );
    let snap_with_w = Snapshot::from_p8(&bundle.snapshot_bytes)
        .unwrap()
        .with_witness(fforest_core::ids::WitnessDigest(d(0x77)));
    let staged_with_w = StagedSnapshotBundle {
        snapshot_bytes: snap_with_w.p8_bytes(),
        publisher_blob: bundle.publisher_blob.clone(),
        mirror_receipt: None,
    };
    assert_eq!(
        import_snapshot(&mut reg, &staged_with_w, sid, h_after, &submitter)
            .unwrap_err()
            .code(),
        REF_218
    );

    // 5. blob_sha_mismatch_refuses_218
    let mut bad_blob = bundle.clone();
    bad_blob.publisher_blob.push(b'X');
    assert_eq!(
        import_snapshot(&mut reg, &bad_blob, sid, h_after, &submitter)
            .unwrap_err()
            .code(),
        REF_218
    );

    // 6. wrong_mirror_role_refuses_330 & human_other_role_refuses_330
    let (agent_bundle, agent_sid) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-Q2",
        bounds(ts(2026, 6, 1), ts(2026, 6, 1), TimeSource::Publisher),
        agent_author(),
        b"agent-bytes".to_vec(),
    );
    let err_agent =
        import_snapshot(&mut reg, &agent_bundle, agent_sid, h_after, &submitter).unwrap_err();
    assert_eq!(err_agent.code(), REF_330);
    assert_eq!(err_agent.exit().0, 7);

    let (analyst_bundle, analyst_sid) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-Q2",
        bounds(ts(2026, 6, 1), ts(2026, 6, 1), TimeSource::Publisher),
        Principal::Human {
            person: PersonId("alice".into()),
            role: RoleId("analyst".into()),
        },
        b"analyst-bytes".to_vec(),
    );
    let err_analyst =
        import_snapshot(&mut reg, &analyst_bundle, analyst_sid, h_after, &submitter).unwrap_err();
    assert_eq!(err_analyst.code(), REF_330);
    assert_eq!(err_analyst.exit().0, 7);

    // 7. unregistered_source_refuses_258
    let (unreg_bundle, unreg_sid) = make_staged_snapshot(
        "unregistered.source",
        "2026-Q1",
        bounds(ts(2026, 4, 1), ts(2026, 4, 1), TimeSource::Publisher),
        human_mirror(),
        b"unreg".to_vec(),
    );
    let err_258 =
        import_snapshot(&mut reg, &unreg_bundle, unreg_sid, h_after, &submitter).unwrap_err();
    assert_eq!(err_258.code(), REF_258);
    assert_eq!(err_258.exit().0, 6);

    // 8. restated_capture_imports_separately (LDAF $62.48 -> $44.96 C056)
    let (restated_bundle, restated_sid) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-Q1",
        bounds(ts(2026, 5, 1), ts(2026, 5, 1), TimeSource::Publisher),
        human_mirror(),
        b"ttpt-2026-q1-restated".to_vec(),
    );
    assert_ne!(restated_sid, sid);
    let out_restated =
        import_snapshot(&mut reg, &restated_bundle, restated_sid, h_after, &submitter).unwrap();
    assert!(!out_restated.deduped);
    assert_eq!(snapshot(&reg, sid).unwrap().unwrap().record, out.record);

    // 9. witness_outage_commits_with_null + later_witness_only_loosens_bound
    let (outage_bundle, outage_sid) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-Q3",
        bounds(ts(2026, 8, 1), ts(2026, 8, 1), TimeSource::Publisher),
        human_mirror(),
        b"ttpt-2026-q3".to_vec(),
    );
    let h_pre_outage = reg.expected_head().unwrap();
    let out_null =
        import_snapshot(&mut reg, &outage_bundle, outage_sid, h_pre_outage, &WitnessOutage)
            .unwrap();
    assert!(out_null.witness.is_none());
    assert!(snapshot(&reg, outage_sid).unwrap().unwrap().snapshot.witness().is_none());

    let later_submitter = LocalGitReceiveSubmitter {
        seed: WITNESS_SEED,
        commit_id: COMMIT_HEX.into(),
        refname: "refs/heads/witness-snap".into(),
        received: ts(2026, 8, 10),
    };
    let h_retry = reg.expected_head().unwrap();
    let out_joined =
        import_snapshot(&mut reg, &outage_bundle, outage_sid, h_retry, &later_submitter).unwrap();
    assert!(out_joined.deduped);
    assert!(out_joined.witness.is_some());
    assert_eq!(
        snapshot(&reg, outage_sid).unwrap().unwrap().snapshot.published(),
        bounds(ts(2026, 8, 1), ts(2026, 8, 1), TimeSource::Publisher)
    );

    // 10. fia_gate_snapshots_import_as_ordinary (rotation, roster, outcome)
    for rel in [
        "GA-2026/rotation/2026",
        "GA-2026/roster/2026",
        "GA-2026/outcome/2026",
    ] {
        let (b_fia, s_fia) = make_staged_snapshot(
            "usfs.fia",
            rel,
            bounds(ts(2026, 9, 1), ts(2026, 9, 1), TimeSource::Publisher),
            human_mirror(),
            format!("blob-{rel}").into_bytes(),
        );
        let h = reg.expected_head().unwrap();
        let res = import_snapshot(&mut reg, &b_fia, s_fia, h, &submitter).unwrap();
        assert!(!res.deduped);
        assert!(res.witness.is_some());
    }

    // 11. dedupe_index_rebuild_equal
    let idx1 = snapshot_index(&reg).unwrap();
    let idx2 = snapshot_index(&reg).unwrap();
    assert_eq!(idx1, idx2);
    assert!(idx1.value.contains_key(&sid));
    assert!(idx1.anchor.seq_of(CELL_FCST).is_some());
}

// ================================================================================================
// BD-278 Register Rules Tests
// ================================================================================================

#[test]
fn unavailable_publisher_bytes_cannot_move_the_cutoff() {
    let dir = ScratchDir::new("bd278-unavailable");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let release = |tag: &str, day| {
        let at = ts(2026, 4, day);
        make_staged_snapshot(
            "tx.tfs.ttpt",
            tag,
            bounds(at, at, TimeSource::Publisher),
            human_mirror(),
            tag.as_bytes().to_vec(),
        )
    };
    let (early, id) = release("first", 15);
    let (later, later_id) = release("later", 20);
    for (bundle, sid) in [(&early, id), (&later, later_id)] {
        let h = reg.expected_head().unwrap();
        import_snapshot(&mut reg, bundle, sid, h, &WitnessOutage).unwrap();
    }
    let at = ts(2026, 4, 16);
    reg.set_ledger_clock(bounds(at, at, TimeSource::HostClock));
    let (base, cand) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        34.0,
        InputManifestDigest(d(0x12)),
    );
    let batch = RegistrationBatch {
        records: vec![base, cand],
        questions: BTreeMap::from([(question_id(&q), q.clone())]),
    };
    let head = reg.expected_head().unwrap();
    let first = first_publication(&reg, &q).unwrap().unwrap();
    assert_eq!(first.id, id);
    let cas = CasStore::open(reg.base()).unwrap();
    let path = cas.object_path(first.blob_root);
    let held = dir.0.join("held-publisher");
    fs::rename(&path, &held).unwrap();
    let result = reg.register(batch.clone(), head);
    assert_eq!(reg.expected_head().unwrap(), head);
    assert_eq!(result.unwrap_err().code(), REF_218);
    assert_eq!(first_publication(&reg, &q).unwrap_err().code(), REF_218);
    let mut other = q.clone();
    other.source = SourceId("unrelated".into());
    assert!(first_publication(&reg, &other).unwrap().is_none());
    let err = import_snapshot(&mut reg, &early, id, head, &WitnessOutage).unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert_eq!(reg.expected_head().unwrap(), head);
    fs::write(&path, b"damaged").unwrap();
    assert_eq!(first_publication(&reg, &q).unwrap_err().code(), REF_218);
    fs::rename(held, path).unwrap();
    assert_eq!(first_publication(&reg, &q).unwrap().unwrap().id, id);
    assert_eq!(
        reg.register(batch.clone(), head).unwrap_err().code(),
        REF_222
    );
    // The legacy list can already contain a question before its first
    // registration. A caller omitting that entry still faces the cutoff.
    super::verbs::save_store_questions(reg.base(), &batch.questions).unwrap();
    let mut without_map = batch;
    without_map.questions.clear();
    assert_eq!(reg.register(without_map, head).unwrap_err().code(), REF_222);
    let later = snapshot(&reg, later_id).unwrap().unwrap();
    fs::rename(cas.object_path(later.blob_root), dir.0.join("held-later")).unwrap();
    assert_eq!(first_publication(&reg, &q).unwrap().unwrap().id, id);
    assert_eq!(reg.expected_head().unwrap(), head);
}

#[test]
fn bd278_register_rules_222_cases() {
    let dir = ScratchDir::new("bd278-rules");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();

    // strict_after_valid_start_refuses_222: target starts 2026-01-01; clock at 2026-01-01 -> 222.
    reg.set_ledger_clock(bounds(
        ts(2026, 1, 1),
        ts(2026, 1, 1),
        TimeSource::HostClock,
    ));
    let (b_strict, c_strict) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Strict,
        32.0,
        InputManifestDigest(d(0x10)),
    );
    let h0 = reg.expected_head().unwrap();
    let err_strict = reg
        .register(
            RegistrationBatch {
                records: vec![b_strict, c_strict],
                questions: BTreeMap::from([(question_id(&q), q.clone())]),
            },
            h0,
        )
        .unwrap_err();
    assert_eq!(err_strict.code(), REF_222);
    assert_eq!(err_strict.exit().0, 3);
    assert_eq!(reg.expected_head().unwrap(), h0);

    // availability_before_publication_admitted: after valid.lo (2026-02-01), before publication -> admitted!
    reg.set_ledger_clock(bounds(
        ts(2026, 2, 1),
        ts(2026, 2, 1),
        TimeSource::HostClock,
    ));
    let (b_avail, c_avail) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        33.0,
        InputManifestDigest(d(0x11)),
    );
    let admitted = reg
        .register(
            RegistrationBatch {
                records: vec![b_avail, c_avail],
                questions: BTreeMap::from([(question_id(&q), q.clone())]),
            },
            h0,
        )
        .unwrap();
    assert_eq!(admitted.len(), 2);

    // Import two covering snapshots + one non-covering snapshot -> first_publication returns earliest covering.
    let covering_blob = SnapshotPayload {
        rows: vec![SnapshotOutcomeRow {
            series: q.series.clone(),
            valid: q.target,
            product: OutcomeProductRecord {
                product_id: "ttpt-obs".into(),
                source_key: "tx.tfs.ttpt".into(),
                method: EvidenceMethod::AdministrativeReport,
                measurand: sample_measurand(),
                evalid: None,
            },
            row_state: RowState::Emitted,
            value: Some(ExactQty {
                mantissa: 3400,
                scale: 2,
                unit: MeasUnit(1),
            }),
            auction_status: None,
            auction_price: None,
            origin: human_mirror(),
        }],
    }
    .p8_bytes()
    .unwrap();
    let non_covering_blob = SnapshotPayload {
        rows: vec![SnapshotOutcomeRow {
            series: SeriesId("other-series".into()),
            valid: q.target,
            product: OutcomeProductRecord {
                product_id: "ttpt-obs".into(),
                source_key: "tx.tfs.ttpt".into(),
                method: EvidenceMethod::AdministrativeReport,
                measurand: sample_measurand(),
                evalid: None,
            },
            row_state: RowState::Emitted,
            value: Some(ExactQty {
                mantissa: 3400,
                scale: 2,
                unit: MeasUnit(1),
            }),
            auction_status: None,
            auction_price: None,
            origin: human_mirror(),
        }],
    }
    .p8_bytes()
    .unwrap();

    let (b_noncov, s_noncov) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-OTHER",
        bounds(ts(2026, 3, 1), ts(2026, 3, 1), TimeSource::Publisher),
        human_mirror(),
        non_covering_blob,
    );
    let (b_late, s_late) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-Q1-LATE",
        bounds(ts(2026, 4, 20), ts(2026, 4, 20), TimeSource::Publisher),
        human_mirror(),
        covering_blob.clone(),
    );
    let (b_first, s_first) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-Q1",
        bounds(ts(2026, 4, 15), ts(2026, 4, 15), TimeSource::Publisher),
        human_mirror(),
        covering_blob,
    );
    for (b, s) in [(b_noncov, s_noncov), (b_late, s_late), (b_first, s_first)] {
        let h = reg.expected_head().unwrap();
        import_snapshot(&mut reg, &b, s, h, &WitnessOutage).unwrap();
    }
    let fp = first_publication(&reg, &q).unwrap().unwrap();
    assert_eq!(fp.id, s_first);

    // planted_after_publication_refuses_222 & planted_at_publication_refuses_222 (overlap)
    for (lo, hi) in [
        (ts(2026, 4, 16), ts(2026, 4, 16)), // strictly after
        (ts(2026, 4, 14), ts(2026, 4, 15)), // overlaps published.lo
    ] {
        reg.set_ledger_clock(bounds(lo, hi, TimeSource::HostClock));
        let (b_p, c_p) = make_candidate_and_baseline(
            &reg,
            &q,
            RegistrationRule::Availability,
            34.0,
            InputManifestDigest(d(0x12)),
        );
        let h = reg.expected_head().unwrap();
        // Omitting metadata cannot undo an already known publication cutoff.
        for questions in [
            BTreeMap::from([(question_id(&q), q.clone())]),
            BTreeMap::new(),
        ] {
            let batch = RegistrationBatch {
                records: vec![b_p.clone(), c_p.clone()],
                questions,
            };
            let err = reg.register(batch, h).unwrap_err();
            assert_eq!(err.code(), REF_222);
            assert_eq!(err.exit().0, 3);
            assert_eq!(reg.expected_head().unwrap(), h);
        }
    }

    // A store predating per-question files can still supply the cutoff.
    let head = reg.expected_head().unwrap();
    super::verbs::save_store_questions(reg.base(), &BTreeMap::from([(question_id(&q), q.clone())]))
        .unwrap();
    fs::rename(reg.base().join("questions"), reg.base().join("held")).unwrap();
    let (base, cand) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        34.0,
        InputManifestDigest(d(0x12)),
    );
    let batch = RegistrationBatch {
        records: vec![base, cand],
        questions: BTreeMap::new(),
    };
    assert_eq!(reg.register(batch, head).unwrap_err().code(), REF_222);
    assert_eq!(reg.expected_head().unwrap(), head);
    assert!(!reg.base().join("questions").exists());

    // late_discovered_publication_excluded_222: registration admitted before import,
    // whose snapshot later shows available.lo <= recorded.hi -> counts() == false!
    let late_rec_bounds = bounds(ts(2026, 4, 16), ts(2026, 4, 16), TimeSource::Witness);
    assert!(!counts(
        RegistrationRule::Availability,
        q.target_window(),
        fp.snapshot.published(),
        late_rec_bounds
    ));
}

// ================================================================================================
// BD-279 Same-Transaction Baselines + Crash Injection + Philox Paired Difference Tests
// ================================================================================================

#[test]
fn bd279_baselines_guards_and_kinds() {
    let dir = ScratchDir::new("bd279-guards");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();

    // no_baseline_refuses_224
    let (base, mut cand_no_base) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        InputManifestDigest(d(0x21)),
    );
    cand_no_base.baselines.clear();
    let h0 = reg.expected_head().unwrap();
    let err = reg
        .register(
            RegistrationBatch {
                records: vec![cand_no_base],
                questions: BTreeMap::new(),
            },
            h0,
        )
        .unwrap_err();
    assert_eq!(err.code(), REF_224);
    assert_eq!(err.exit().0, 3);
    assert!(err.fix_hint().contains("--baseline persistence|seasonal|reference:<id>"));
    assert_eq!(reg.expected_head().unwrap(), h0);

    // baseline_author_needs_no_baseline (commit baseline alone first)
    let base_ids = reg
        .register(
            RegistrationBatch {
                records: vec![base.clone()],
                questions: BTreeMap::new(),
            },
            h0,
        )
        .unwrap();

    // baseline_from_earlier_transaction_refuses_224
    let h1 = reg.expected_head().unwrap();
    let mut cand_old_base = base.clone();
    cand_old_base.author = model_author();
    cand_old_base.baselines = vec![base_ids[0]];
    cand_old_base.dist = Representation::Closed(DistSpec::Normal { mu: 33.0, sd: 2.0 });
    assert_eq!(
        reg.register(
            RegistrationBatch {
                records: vec![cand_old_base],
                questions: BTreeMap::new(),
            },
            h1,
        )
        .unwrap_err()
        .code(),
        REF_224
    );

    // baseline_other_info_set_refuses_224 & non_pairable_baseline_refuses_224
    let (mut b_mismatch, c_mismatch) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        InputManifestDigest(d(0x22)),
    );
    b_mismatch.info_set = InputManifestDigest(d(0x99));
    let mut c_fix = c_mismatch.clone();
    c_fix.baselines = vec![forecast_id(&encode_v2(&b_mismatch).unwrap())];
    assert_eq!(
        reg.register(
            RegistrationBatch {
                records: vec![b_mismatch, c_fix],
                questions: BTreeMap::new(),
            },
            h1,
        )
        .unwrap_err()
        .code(),
        REF_224
    );

    // seasonal_token_maps_to_seasonal_naive & seasonal_naive_dirac_one_season_earlier
    let seasonal_author = parse_baseline_cli_token("seasonal").unwrap();
    assert_eq!(
        seasonal_author,
        Principal::Baseline {
            id: BaselineId::new("seasonal-naive").unwrap()
        }
    );
    let mut cas = CasStore::open(reg.base()).unwrap();
    let seasonal_dirac = build_seasonal_naive_dirac(
        &mut cas,
        ExactQty {
            mantissa: 3000,
            scale: 2,
            unit: MeasUnit(1),
        },
        &q.source,
        Cadence::Quarterly,
        "four-cuts-earlier",
    )
    .unwrap();
    let DistSpec::Dirac { basis: s_basis, .. } = seasonal_dirac else {
        panic!("expected Dirac");
    };
    let basis_bytes = cas.get(s_basis, 1024).unwrap();
    assert!(std::str::from_utf8(&basis_bytes).unwrap().contains("\"season_lag_cuts\":4"));

    // persistence_dirac_basis_not_in_cas_refuses_239
    let mut b_missing_cas = base.clone();
    b_missing_cas.dist = Representation::Closed(DistSpec::Dirac {
        at: ExactQty {
            mantissa: 31,
            scale: 0,
            unit: MeasUnit(1),
        },
        basis: d(0xFD), // not stored in CAS!
    });
    assert_eq!(
        reg.register(
            RegistrationBatch {
                records: vec![b_missing_cas],
                questions: BTreeMap::new(),
            },
            h1,
        )
        .unwrap_err()
        .code(),
        REF_239
    );

    // upset_rate_reference_passes (BCTS reference with Dirac at normalized price 1)
    let ref_basis = store_reference_basis(&mut cas, "bc.bcts", "upset-rate-dirac-1").unwrap();
    let statuses = StatusSet::new([
        AuctionStatus::AwardPriced,
        AuctionStatus::AwardUnpriced,
        AuctionStatus::NoAward,
    ])
    .unwrap();
    let mut bcts_ref = base.clone();
    bcts_ref.author = Principal::Reference {
        institution: InstitutionId::new("bc.bcts").unwrap(),
        series: SeriesId::new("upset-rate").unwrap(),
    };
    bcts_ref.scoring = ScoringRule::AuctionOutcome {
        statuses,
        norm: PriceNorm::UpsetRate,
        w: Ratio::ONE,
        span: Span::Constant(LossSpan::from_ratio(Ratio::new(5, 1).unwrap()).unwrap()),
        weights: SlotWeights::Equal,
    };
    bcts_ref.dist = Representation::Closed(DistSpec::Dirac {
        at: ExactQty {
            mantissa: 1,
            scale: 0,
            unit: MeasUnit(21),
        },
        basis: ref_basis,
    });
    bcts_ref.status_p = Some(vec![
        (AuctionStatus::AwardPriced, Ratio::new(7, 10).unwrap()),
        (AuctionStatus::AwardUnpriced, Ratio::new(2, 10).unwrap()),
        (AuctionStatus::NoAward, Ratio::new(1, 10).unwrap()),
    ]);
    let bcts_ref_id = forecast_id(&encode_v2(&bcts_ref).unwrap());
    let mut bcts_cand = bcts_ref.clone();
    bcts_cand.author = agent_author();
    bcts_cand.baselines = vec![bcts_ref_id];
    bcts_cand.dist = Representation::Closed(DistSpec::Normal { mu: 1.15, sd: 0.25 });
    reg.register(
        RegistrationBatch {
            records: vec![bcts_ref, bcts_cand],
            questions: BTreeMap::new(),
        },
        h1,
    )
    .unwrap();
}

#[test]
fn crash_at_each_commit_boundary() {
    let points = [
        CommitPoint::CasDurable,
        CommitPoint::FrameAppended,
        CommitPoint::SegmentDirectorySynced,
        CommitPoint::TemporaryHeadSynced,
        CommitPoint::HeadRenamed,
        CommitPoint::HeadDirectorySynced,
        CommitPoint::Acknowledged,
    ];
    for (idx, &point) in points.iter().enumerate() {
        let dir = ScratchDir::new(&format!("bd279-crash-{idx}"));
        let mut reg = open_reg(&dir, public_real_world());
        let q = ttpt_question();
        let (b, c) = make_candidate_and_baseline(
            &reg,
            &q,
            RegistrationRule::Availability,
            32.0 + idx as f64,
            InputManifestDigest(d(0x30 + idx as u8)),
        );
        let batch = RegistrationBatch {
            records: vec![b, c],
            questions: BTreeMap::new(),
        };
        let h0 = reg.expected_head().unwrap();
        let res = reg.register_observed(batch.clone(), h0, |pt| {
            if pt == point {
                Err(io::Error::other("injected crash"))
            } else {
                Ok(())
            }
        });
        assert!(res.is_err());

        // Recover cell: either BOTH records (all) or ZERO records (none) are committed!
        let mut j = reg.open_fcst_journal().unwrap();
        j.recover().unwrap();
        let count_after_crash = j.records().unwrap().len();
        assert!(
            count_after_crash == 0 || count_after_crash == 2,
            "commit point {point:?} left partial batch of {count_after_crash} records"
        );

        // Resubmit at original expected head h0 (lost-ack replay / retry): succeeds with 2 records total, no duplicate!
        let ids = reg.register(batch, h0).unwrap();
        assert_eq!(ids.len(), 2);
        let final_recs = reg.open_fcst_journal().unwrap().records().unwrap();
        assert_eq!(final_recs.len(), 2);
    }
}

#[test]
fn paired_difference_computable_for_every_registration() {
    let dir = ScratchDir::new("bd279-philox-d");
    let reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let (b_crps, c_crps) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.5,
        InputManifestDigest(d(0x40)),
    );

    // FIA Bernoulli / Brier pair.
    let mut b_brier = b_crps.clone();
    b_brier.scoring = ScoringRule::Brier {
        span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
        weights: SlotWeights::Equal,
    };
    b_brier.dist = Representation::Closed(DistSpec::Bernoulli {
        p: Ratio::new(1, 2).unwrap(),
    });
    let mut c_brier = b_brier.clone();
    c_brier.author = agent_author();
    c_brier.dist = Representation::Closed(DistSpec::Bernoulli {
        p: Ratio::new(3, 5).unwrap(),
    });

    // Auction pair.
    let statuses = StatusSet::new([
        AuctionStatus::AwardPriced,
        AuctionStatus::AwardUnpriced,
        AuctionStatus::NoAward,
    ])
    .unwrap();
    let mut cas = CasStore::open(reg.base()).unwrap();
    let ref_basis = store_reference_basis(&mut cas, "bc.bcts", "upset-1").unwrap();
    let mut b_auc = b_crps.clone();
    b_auc.scoring = ScoringRule::AuctionOutcome {
        statuses,
        norm: PriceNorm::UpsetRate,
        w: Ratio::ONE,
        span: Span::Constant(LossSpan::from_ratio(Ratio::new(5, 1).unwrap()).unwrap()),
        weights: SlotWeights::Equal,
    };
    b_auc.dist = Representation::Closed(DistSpec::Dirac {
        at: ExactQty {
            mantissa: 1,
            scale: 0,
            unit: MeasUnit(21),
        },
        basis: ref_basis,
    });
    b_auc.status_p = Some(vec![
        (AuctionStatus::AwardPriced, Ratio::new(7, 10).unwrap()),
        (AuctionStatus::AwardUnpriced, Ratio::new(2, 10).unwrap()),
        (AuctionStatus::NoAward, Ratio::new(1, 10).unwrap()),
    ]);
    let mut c_auc = b_auc.clone();
    c_auc.author = agent_author();
    c_auc.dist = Representation::Closed(DistSpec::Normal { mu: 1.2, sd: 0.2 });

    let key_bytes = Digest32::derive("WP08-TEST/baselines", b"").0;
    let key = [
        u32::from_le_bytes(key_bytes[0..4].try_into().unwrap()),
        u32::from_le_bytes(key_bytes[4..8].try_into().unwrap()),
    ];

    for i in 0u64..256 {
        let w = philox4x32_10([i as u32, (i >> 32) as u32, 0, 0], key);
        let y_scalar = PairingObservation::Scalar(ExactQty {
            mantissa: 1000 + i128::from(w[0] % 5000),
            scale: 2,
            unit: MeasUnit(1),
        });
        let ScoreOutcome::Scored(d_crps) =
            paired_difference(&c_crps, &b_crps, &y_scalar, |_| None).unwrap()
        else {
            panic!("expected Scored CRPS");
        };
        assert!(d_crps.is_finite());

        let y_bin = PairingObservation::Binary(w[1] & 1 == 1);
        let ScoreOutcome::Scored(d_brier) =
            paired_difference(&c_brier, &b_brier, &y_bin, |_| None).unwrap()
        else {
            panic!("expected Scored Brier");
        };
        assert!(d_brier.is_finite());

        let y_auc = match w[2] % 3 {
            0 => PairingObservation::Auction(AuctionObservation::Published {
                status: AuctionStatus::AwardPriced,
                price: Some(
                    PriceObservation::new(
                        10.0 + f64::from(w[3] % 40) / 10.0,
                        10.0,
                        PriceNorm::UpsetRate,
                    )
                    .unwrap(),
                ),
            }),
            1 => PairingObservation::Auction(AuctionObservation::Published {
                status: AuctionStatus::AwardUnpriced,
                price: None,
            }),
            _ => PairingObservation::Auction(AuctionObservation::Published {
                status: AuctionStatus::NoAward,
                price: None,
            }),
        };
        let ScoreOutcome::Scored(d_auc) =
            paired_difference(&c_auc, &b_auc, &y_auc, |_| None).unwrap()
        else {
            panic!("expected Scored Auction");
        };
        assert!(d_auc.is_finite());
    }
}

// ================================================================================================
// BD-281 Resolution Tests
// ================================================================================================

#[test]
fn bd281_resolution_georgia_restatement_void_and_guards() {
    let dir = ScratchDir::new("bd281-all");
    let mut reg = open_reg(&dir, public_real_world());
    reg.register_resolver(ga_fia_resolver(OutcomeVintageRule::FirstPublicationHashed))
        .unwrap();

    let ga_q = Question {
        source: SourceId("usfs.fia".into()),
        series: SeriesId("ga-pine-grm".into()),
        target: TimeInterval::new(ts(2022, 1, 1), ts(2023, 1, 1)).unwrap(),
    };
    let fia_meas = MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("fia-grm-v1").unwrap(),
        BasisSet::new(),
    )
    .unwrap();

    // Register forecast for GA FIA with frozen FirstPublicationHashed.
    let mut cas = CasStore::open(reg.base()).unwrap();
    let p_dirac = build_persistence_dirac(
        &mut cas,
        ExactQty {
            mantissa: 100,
            scale: 0,
            unit: MeasUnit(1),
        },
        &ga_q.source,
        "fia-carry",
    )
    .unwrap();
    let fi = ForecasterIdentity::new(d(1), d(2), d(3), d(4), d(5), d(6));
    let base_fia = fforest_verify::forecast::ForecastRecord {
        question: question_id(&ga_q),
        estimand: fia_meas.clone(),
        support: sample_support(&ga_q),
        dist: Representation::Closed(p_dirac),
        info_set: InputManifestDigest(d(0x50)),
        rule: RegistrationRule::Availability,
        resolver: ResolverId("ga.fia.plot_grm".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        window: ga_q.target_window(),
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(50, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        },
        baselines: vec![],
        author: persistence_author(),
        segment: SegmentKey::for_forecaster(
            FamilyKind::World,
            fia_meas.clone(),
            LaneId::new("ga.fia.plot_grm").unwrap(),
            RegionId::new("us-ga").unwrap(),
            Days(365),
            &fi,
            CorrectionTag::Raw,
        ),
        world: public_real_world(),
        lane: LaneId::new("ga.fia.plot_grm").unwrap(),
        status_p: None,
    };
    let bf_id = forecast_id(&encode_v2(&base_fia).unwrap());
    let cand_fia = fforest_verify::forecast::ForecastRecord {
        dist: Representation::Closed(DistSpec::Normal { mu: 105.0, sd: 5.0 }),
        baselines: vec![bf_id],
        author: agent_author(),
        ..base_fia.clone()
    };
    let h0 = reg.expected_head().unwrap();
    reg.register(
        RegistrationBatch {
            records: vec![base_fia, cand_fia],
            questions: BTreeMap::from([(question_id(&ga_q), ga_q.clone())]),
        },
        h0,
    )
    .unwrap();

    // 1. unpinned_snapshot_258 before any snapshot is imported.
    let h1 = reg.expected_head().unwrap();
    let err_258 = resolve(&mut reg, &ga_q, h1).unwrap_err();
    assert_eq!(err_258.code(), REF_258);
    assert_eq!(err_258.exit().0, 6);
    assert!(err_258.requires_input().iter().any(|n| matches!(
        n,
        InputNeed::Role { role, verb } if role.as_str() == "fforest-mirror" && verb.as_str() == "data resolver snapshot"
    )));
    assert_eq!(reg.expected_head().unwrap(), h1);

    // 2. Import S0 (first issue), resolve -> First; idempotent_resolve; stale_head_238.
    let mk_fia_blob = |val: i128, method: EvidenceMethod, origin: Principal| {
        SnapshotPayload {
            rows: vec![SnapshotOutcomeRow {
                series: ga_q.series.clone(),
                valid: ga_q.target,
                product: OutcomeProductRecord {
                    product_id: "ga-fia-evalid".into(),
                    source_key: "usfs.fia".into(),
                    method,
                    measurand: fia_meas.clone(),
                    evalid: Some(EvalId("132023".into())),
                },
                row_state: RowState::Emitted,
                value: Some(ExactQty {
                    mantissa: val,
                    scale: 0,
                    unit: MeasUnit(1),
                }),
                auction_status: None,
                auction_price: None,
                origin,
            }],
        }
        .p8_bytes()
        .unwrap()
    };

    let s0_pub = bounds(ts(2023, 3, 1), ts(2023, 3, 1), TimeSource::Publisher);
    let (b_s0, sid_s0) = make_staged_snapshot(
        "usfs.fia",
        "GA-2023",
        s0_pub,
        human_mirror(),
        mk_fia_blob(108, EvidenceMethod::DesignBasedEstimate, human_mirror()),
    );
    import_snapshot(&mut reg, &b_s0, sid_s0, h1, &WitnessOutage).unwrap();

    // The claim survives an interrupted CELL-FCST append and must be reused.
    let h_pre_res = reg.expected_head().unwrap();
    let err_inj = resolve_observed(&mut reg, &ga_q, h_pre_res, |pt| {
        if pt == CommitPoint::TemporaryHeadSynced {
            Err(io::Error::other("injected resolution fail"))
        } else {
            Ok(())
        }
    });
    assert!(err_inj.is_err());
    reg.open_fcst_journal().unwrap().recover().unwrap();
    assert_eq!(load_question_resolutions(&reg, question_id(&ga_q)).unwrap().len(), 0);

    // Real resolve succeeds and writes CELL-CLAIM ClaimCommit with available == S0.published (never expected_lag_days!).
    let report = resolve(&mut reg, &ga_q, h_pre_res).unwrap();
    assert_eq!(report.scored.snapshot, sid_s0);
    assert_eq!(report.scored.kind, ResolutionKind::First);

    let claim_recs = reg.open_claim_journal().unwrap().records().unwrap();
    assert_eq!(claim_recs.len(), 1);
    let cas_r = CasStore::open(reg.base()).unwrap();
    let claim_bytes = cas_r.get(claim_recs[0].body, 16 * 1024 * 1024).unwrap();
    let decoded_claim = decode_claim_v2(&claim_bytes, &auction_status_table()).unwrap();
    assert_eq!(decoded_claim.time.available, s0_pub);
    assert_eq!(decoded_claim.evidence(), &EvidenceClass::Measured);
    verify_outcome_claim_origin(&decoded_claim, sid_s0).unwrap();
    let mut wrong_origin = decoded_claim;
    wrong_origin.origin = human_owner();
    assert_eq!(
        verify_outcome_claim_origin(&wrong_origin, sid_s0)
            .unwrap_err()
            .code(),
        REF_256
    );

    // idempotent_resolve: second call returns same record digest and appends nothing.
    let h_after_first = reg.expected_head().unwrap();
    let report2 = resolve(&mut reg, &ga_q, h_after_first).unwrap();
    assert_eq!(report2.record, report.record);
    assert_eq!(reg.expected_head().unwrap(), h_after_first);

    // 3. first_score_kept_after_restatement: import S1 (2023-11-03) and S2 (2025-02-12) -> each returns 270 with stale_refs!
    let (b_s1, sid_s1) = make_staged_snapshot(
        "usfs.fia",
        "GA-2023",
        bounds(ts(2023, 11, 3), ts(2023, 11, 3), TimeSource::Publisher),
        human_mirror(),
        mk_fia_blob(99, EvidenceMethod::DesignBasedEstimate, human_mirror()),
    );
    import_snapshot(&mut reg, &b_s1, sid_s1, h_after_first, &WitnessOutage).unwrap();
    let h_s1 = reg.expected_head().unwrap();

    // stale_head_238 on resolve
    assert_eq!(resolve(&mut reg, &ga_q, h0).unwrap_err().code(), REF_238);

    let err_270_1 = resolve(&mut reg, &ga_q, h_s1).unwrap_err();
    assert_eq!(err_270_1.code(), REF_270);
    assert_eq!(err_270_1.exit().0, 6);
    assert_eq!(err_270_1.stale_refs().len(), 1);
    assert_eq!(err_270_1.stale_refs()[0].expected, sid_s0.0);
    assert_eq!(err_270_1.stale_refs()[0].current, sid_s1.0);
    assert!(err_270_1.fix_hint().contains("resolve on bound snapshot_sha256; log revision separately"));

    let (b_s2, sid_s2) = make_staged_snapshot(
        "usfs.fia",
        "GA-2023",
        bounds(ts(2025, 2, 12), ts(2025, 2, 12), TimeSource::Publisher),
        human_mirror(),
        mk_fia_blob(95, EvidenceMethod::DesignBasedEstimate, human_mirror()),
    );
    let h_pre_s2 = reg.expected_head().unwrap();
    import_snapshot(&mut reg, &b_s2, sid_s2, h_pre_s2, &WitnessOutage).unwrap();
    let h_s2 = reg.expected_head().unwrap();
    let err_270_2 = resolve(&mut reg, &ga_q, h_s2).unwrap_err();
    assert_eq!(err_270_2.code(), REF_270);
    assert_eq!(err_270_2.stale_refs()[0].current, sid_s2.0);

    // Scored resolution is still S0 (First), plus Restated(1) and Restated(2) committed separately!
    let all_res = load_question_resolutions(&reg, question_id(&ga_q)).unwrap();
    assert_eq!(all_res.len(), 3);
    assert_eq!(all_res[0].0.kind, ResolutionKind::First);
    assert_eq!(all_res[0].0.snapshot, sid_s0);
    assert_eq!(all_res[1].0.kind, ResolutionKind::Restated(1));
    assert_eq!(all_res[2].0.kind, ResolutionKind::Restated(2));
}

#[test]
fn bd281_non_obs_256_agent_256_void_and_award_priced() {
    let dir = ScratchDir::new("bd281-256-void");
    let mut reg = open_reg(&dir, public_real_world());

    // Register two TTPT streams sharing one source_key (B3D-WP-13-08):
    let mut ttpt_pulp = ttpt_resolver();
    ttpt_pulp.stream_id = "tx.ttpt.pine_pulp".into();
    reg.register_resolver(ttpt_pulp).unwrap();

    // 1. non_observation_world_input_256
    let q_model = Question {
        source: SourceId("tx.tfs.ttpt".into()),
        series: SeriesId("model-prior-series".into()),
        target: TimeInterval::new(ts(2026, 1, 1), ts(2026, 3, 1)).unwrap(),
    };
    let (bm, cm) = make_candidate_and_baseline(
        &reg,
        &q_model,
        RegistrationRule::Availability,
        30.0,
        InputManifestDigest(d(0x60)),
    );
    let h0 = reg.expected_head().unwrap();
    reg.register(
        RegistrationBatch {
            records: vec![bm, cm],
            questions: BTreeMap::new(),
        },
        h0,
    )
    .unwrap();
    let bad_obs_blob = SnapshotPayload {
        rows: vec![SnapshotOutcomeRow {
            series: q_model.series.clone(),
            valid: q_model.target,
            product: OutcomeProductRecord {
                product_id: "treemap-imputed".into(),
                source_key: "tx.tfs.ttpt".into(),
                method: EvidenceMethod::ModelBasedEstimate,
                measurand: sample_measurand(),
                evalid: None,
            },
            row_state: RowState::Emitted,
            value: Some(ExactQty {
                mantissa: 31,
                scale: 0,
                unit: MeasUnit(1),
            }),
            auction_status: None,
            auction_price: None,
            origin: human_mirror(),
        }],
    }
    .p8_bytes()
    .unwrap();
    let (b_bad, s_bad) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-BAD",
        bounds(ts(2026, 4, 1), ts(2026, 4, 1), TimeSource::Publisher),
        human_mirror(),
        bad_obs_blob,
    );
    let h1 = reg.expected_head().unwrap();
    import_snapshot(&mut reg, &b_bad, s_bad, h1, &WitnessOutage).unwrap();
    let h2 = reg.expected_head().unwrap();
    let err_256 = resolve(&mut reg, &q_model, h2).unwrap_err();
    assert_eq!(err_256.code(), REF_256);
    assert_eq!(err_256.exit().0, 3);
    assert_eq!(reg.expected_head().unwrap(), h2);

    // 2. agent_supplied_outcome_256
    let q_agent = Question {
        source: SourceId("tx.tfs.ttpt".into()),
        series: SeriesId("agent-outcome-series".into()),
        target: q_model.target,
    };
    let (ba, ca) = make_candidate_and_baseline(
        &reg,
        &q_agent,
        RegistrationRule::Availability,
        30.0,
        InputManifestDigest(d(0x61)),
    );
    reg.register(
        RegistrationBatch {
            records: vec![ba, ca],
            questions: BTreeMap::new(),
        },
        h2,
    )
    .unwrap();
    let agent_blob = SnapshotPayload {
        rows: vec![SnapshotOutcomeRow {
            series: q_agent.series.clone(),
            valid: q_agent.target,
            product: OutcomeProductRecord {
                product_id: "ttpt-admin".into(),
                source_key: "tx.tfs.ttpt".into(),
                method: EvidenceMethod::AdministrativeReport,
                measurand: sample_measurand(),
                evalid: None,
            },
            row_state: RowState::Emitted,
            value: Some(ExactQty {
                mantissa: 31,
                scale: 0,
                unit: MeasUnit(1),
            }),
            auction_status: None,
            auction_price: None,
            origin: agent_author(), // planted agent origin -> 256!
        }],
    }
    .p8_bytes()
    .unwrap();
    let (b_ag, s_ag) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-AG",
        bounds(ts(2026, 4, 2), ts(2026, 4, 2), TimeSource::Publisher),
        human_mirror(),
        agent_blob,
    );
    let h3 = reg.expected_head().unwrap();
    import_snapshot(&mut reg, &b_ag, s_ag, h3, &WitnessOutage).unwrap();
    let h4 = reg.expected_head().unwrap();
    assert_eq!(resolve(&mut reg, &q_agent, h4).unwrap_err().code(), REF_256);

    // 3. not_observable_slot_is_void
    let q_no = Question {
        source: SourceId("tx.tfs.ttpt".into()),
        series: SeriesId("unflown-ids".into()),
        target: q_model.target,
    };
    let (bno, cno) = make_candidate_and_baseline(
        &reg,
        &q_no,
        RegistrationRule::Availability,
        30.0,
        InputManifestDigest(d(0x62)),
    );
    reg.register(
        RegistrationBatch {
            records: vec![bno, cno],
            questions: BTreeMap::new(),
        },
        h4,
    )
    .unwrap();
    let no_blob = SnapshotPayload {
        rows: vec![SnapshotOutcomeRow {
            series: q_no.series.clone(),
            valid: q_no.target,
            product: OutcomeProductRecord {
                product_id: "ids-sensor".into(),
                source_key: "tx.tfs.ttpt".into(),
                method: EvidenceMethod::SensorRetrieval,
                measurand: sample_measurand(),
                evalid: None,
            },
            row_state: RowState::NotObservable,
            value: None,
            auction_status: None,
            auction_price: None,
            origin: human_mirror(),
        }],
    }
    .p8_bytes()
    .unwrap();
    let (b_no, s_no) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-NO",
        bounds(ts(2026, 4, 3), ts(2026, 4, 3), TimeSource::Publisher),
        human_mirror(),
        no_blob,
    );
    let h5 = reg.expected_head().unwrap();
    import_snapshot(&mut reg, &b_no, s_no, h5, &WitnessOutage).unwrap();
    let h6 = reg.expected_head().unwrap();
    let rep_no = resolve(&mut reg, &q_no, h6).unwrap();
    assert_eq!(rep_no.scored.kind, ResolutionKind::Void);
    assert!(rep_no.scored.conditional.is_none());

    // 4. void_withdrawal_outcome_is_status_claim & award_priced_conditional_claim
    let mut cas = CasStore::open(reg.base()).unwrap();
    let ref_basis = store_reference_basis(&mut cas, "bc.bcts", "upset-1").unwrap();
    let statuses = StatusSet::new([
        AuctionStatus::AwardPriced,
        AuctionStatus::AwardUnpriced,
        AuctionStatus::NoAward,
    ])
    .unwrap();

    for (series_name, st, price, expect_void, expect_cond) in [
        ("lot-withdrawn", AuctionStatus::Withdrawn, None, true, false),
        (
            "lot-award-priced",
            AuctionStatus::AwardPriced,
            Some(ExactQty {
                mantissa: 125,
                scale: 2,
                unit: MeasUnit(21),
            }),
            false,
            true,
        ),
    ] {
        let q_lot = Question {
            source: SourceId("tx.tfs.ttpt".into()),
            series: SeriesId(series_name.into()),
            target: q_model.target,
        };
        let (mut b_lot, _) = make_candidate_and_baseline(
            &reg,
            &q_lot,
            RegistrationRule::Availability,
            1.1,
            InputManifestDigest(d(0x63)),
        );
        b_lot.scoring = ScoringRule::AuctionOutcome {
            statuses: statuses.clone(),
            norm: PriceNorm::UpsetRate,
            w: Ratio::ONE,
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(5, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        };
        b_lot.dist = Representation::Closed(DistSpec::Dirac {
            at: ExactQty {
                mantissa: 1,
                scale: 0,
                unit: MeasUnit(21),
            },
            basis: ref_basis,
        });
        b_lot.status_p = Some(vec![
            (AuctionStatus::AwardPriced, Ratio::new(7, 10).unwrap()),
            (AuctionStatus::AwardUnpriced, Ratio::new(2, 10).unwrap()),
            (AuctionStatus::NoAward, Ratio::new(1, 10).unwrap()),
        ]);
        let b_id = forecast_id(&encode_v2(&b_lot).unwrap());
        let mut c_lot = b_lot.clone();
        c_lot.author = agent_author();
        c_lot.baselines = vec![b_id];
        let h = reg.expected_head().unwrap();
        reg.register(
            RegistrationBatch {
                records: vec![b_lot, c_lot],
                questions: BTreeMap::new(),
            },
            h,
        )
        .unwrap();

        let lot_blob = SnapshotPayload {
            rows: vec![SnapshotOutcomeRow {
                series: q_lot.series.clone(),
                valid: q_lot.target,
                product: OutcomeProductRecord {
                    product_id: "bcts-lot".into(),
                    source_key: "tx.tfs.ttpt".into(),
                    method: EvidenceMethod::AdministrativeReport,
                    measurand: sample_measurand(),
                    evalid: None,
                },
                row_state: RowState::Emitted,
                value: None,
                auction_status: Some(st),
                auction_price: price,
                origin: human_mirror(),
            }],
        }
        .p8_bytes()
        .unwrap();
        let (b_snap, s_snap) = make_staged_snapshot(
            "tx.tfs.ttpt",
            series_name,
            bounds(ts(2026, 4, 5), ts(2026, 4, 5), TimeSource::Publisher),
            human_mirror(),
            lot_blob,
        );
        let h_imp = reg.expected_head().unwrap();
        import_snapshot(&mut reg, &b_snap, s_snap, h_imp, &WitnessOutage).unwrap();
        let h_res = reg.expected_head().unwrap();
        let rep = resolve(&mut reg, &q_lot, h_res).unwrap();
        let after = reg.expected_head().unwrap();
        let claims = reg.open_claim_journal().unwrap().records().unwrap();
        let retry = resolve(&mut reg, &q_lot, after).unwrap();
        assert_eq!(reg.expected_head().unwrap().seq, after.seq);
        assert_eq!(reg.expected_head().unwrap(), after);
        assert_eq!(retry, rep);
        assert_eq!(reg.open_claim_journal().unwrap().records().unwrap(), claims);
        if expect_void {
            assert_eq!(rep.scored.kind, ResolutionKind::Void);
            assert!(rep.scored.conditional.is_none());
            // Verify outcome claim is Category("Withdrawn"), never numeric 0!
            let claim_recs = reg.open_claim_journal().unwrap().records().unwrap();
            let last_body = cas
                .get(claim_recs.last().unwrap().body, 16 * 1024 * 1024)
                .unwrap();
            let c = decode_claim_v2(&last_body, &auction_status_table()).unwrap();
            assert_eq!(
                c.repr,
                Representation::Category(
                    CodeClass::new(
                        CodeClassId("auction-status".into()),
                        CodeId("Withdrawn".into()),
                        &auction_status_table()
                    )
                    .unwrap()
                )
            );
        } else {
            assert_eq!(rep.scored.kind, ResolutionKind::First);
            assert_eq!(rep.scored.conditional.is_some(), expect_cond);
        }
    }
}

#[test]
fn bd281_final_revision_at_horizon_preserves_first_availability() {
    let dir = ScratchDir::new("bd281-lag");
    let mut reg = open_reg(&dir, public_real_world());
    let lag_rule = OutcomeVintageRule::FinalRevisionAtHorizon { lag_days: 30 };
    reg.register_resolver(ga_fia_resolver(lag_rule)).unwrap();

    let q = Question {
        source: SourceId("usfs.fia".into()),
        series: SeriesId("ga-lag".into()),
        target: TimeInterval::new(ts(2025, 1, 1), ts(2025, 12, 31)).unwrap(),
    };
    let (mut b, _) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        100.0,
        InputManifestDigest(d(0x70)),
    );
    b.resolver = ResolverId("ga.fia.plot_grm".into());
    b.vintage = lag_rule;
    let b_id = forecast_id(&encode_v2(&b).unwrap());
    let mut c = b.clone();
    c.author = agent_author();
    c.baselines = vec![b_id];
    let h0 = reg.expected_head().unwrap();
    reg.register(
        RegistrationBatch {
            records: vec![b, c],
            questions: BTreeMap::new(),
        },
        h0,
    )
    .unwrap();

    // Edit resolver row after registration -> frozen record vintage still governs!
    reg.register_resolver(ga_fia_resolver(OutcomeVintageRule::FirstPublicationHashed))
        .unwrap();

    let t0 = ts(2026, 2, 1);
    let t20 = t0.checked_add_days(20).unwrap();
    let t40 = t0.checked_add_days(40).unwrap();
    let mk_blob = |v: i128| {
        SnapshotPayload {
            rows: vec![SnapshotOutcomeRow {
                series: q.series.clone(),
                valid: q.target,
                product: OutcomeProductRecord {
                    product_id: "ga-lag".into(),
                    source_key: "usfs.fia".into(),
                    method: EvidenceMethod::AdministrativeReport,
                    measurand: sample_measurand(),
                    evalid: None,
                },
                row_state: RowState::Emitted,
                value: Some(ExactQty {
                    mantissa: v,
                    scale: 0,
                    unit: MeasUnit(1),
                }),
                auction_status: None,
                auction_price: None,
                origin: human_mirror(),
            }],
        }
        .p8_bytes()
        .unwrap()
    };

    let pub_s0 = bounds(t0, t0, TimeSource::Publisher);
    let (bs0, ss0) = make_staged_snapshot("usfs.fia", "GA-LAG", pub_s0, human_mirror(), mk_blob(100));
    let (bs1, ss1) = make_staged_snapshot(
        "usfs.fia",
        "GA-LAG",
        bounds(t20, t20, TimeSource::Publisher),
        human_mirror(),
        mk_blob(105),
    );
    for (b, s) in [(bs0, ss0), (bs1, ss1)] {
        let h = reg.expected_head().unwrap();
        import_snapshot(&mut reg, &b, s, h, &WitnessOutage).unwrap();
    }

    // Scored choice picks S1 (within 30d lag), yet outcome claim's `available` stays S0's `published`!
    let h = reg.expected_head().unwrap();
    let rep = resolve(&mut reg, &q, h).unwrap();
    assert_eq!(rep.scored.snapshot, ss1);
    let claim_recs = reg.open_claim_journal().unwrap().records().unwrap();
    let cas = CasStore::open(reg.base()).unwrap();
    let claim_bytes = cas.get(claim_recs[0].body, 16 * 1024 * 1024).unwrap();
    let decoded = decode_claim_v2(&claim_bytes, &auction_status_table()).unwrap();
    assert_eq!(decoded.time.available.lo, pub_s0.lo);
    let due = verbs::due(&reg, &due_after_target()).unwrap();
    assert_eq!(
        decode(&due).unwrap().get("slots"),
        Some(&Value::Array(vec![]))
    );
    let ledger = verbs::ledger(&reg, &LedgerRequest::default()).unwrap();
    let rows = decode(&ledger).unwrap();
    let rows = rows.get("records").unwrap().as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|r| r.get("resolved") == Some(&Value::Bool(true)))
    );
    let after = reg.expected_head().unwrap();
    assert_eq!(resolve(&mut reg, &q, after).unwrap(), rep);
    assert_eq!(reg.expected_head().unwrap(), after);

    // The first publication is still readable. A missing scored revision
    // must not be hidden by either the first issue or the saved resolution.
    let selected = snapshot(&reg, ss1).unwrap().unwrap();
    let path = cas.object_path(selected.blob_root);
    let held = dir.0.join("held-revision");
    fs::rename(&path, &held).unwrap();
    assert_eq!(resolve(&mut reg, &q, after).unwrap_err().code(), REF_218);
    fs::rename(held, path).unwrap();
    assert_eq!(resolve(&mut reg, &q, after).unwrap(), rep);
    assert_eq!(reg.expected_head().unwrap(), after);

    // Revision past 30d lag (day 40) conflicts with bound rule -> commits Restated(2) and returns 270.
    let (bs2, ss2) = make_staged_snapshot(
        "usfs.fia",
        "GA-LAG",
        bounds(t40, t40, TimeSource::Publisher),
        human_mirror(),
        mk_blob(90),
    );
    let h2 = reg.expected_head().unwrap();
    import_snapshot(&mut reg, &bs2, ss2, h2, &WitnessOutage).unwrap();
    let h3 = reg.expected_head().unwrap();
    assert_eq!(resolve(&mut reg, &q, h3).unwrap_err().code(), REF_270);

    // A publication inside the original horizon arrives after settlement.
    // Its value is new evidence, not a replacement for the recorded score.
    let t25 = t0.checked_add_days(25).unwrap();
    let (late, id) = make_staged_snapshot(
        "usfs.fia",
        "GA-LAG",
        bounds(t25, t25, TimeSource::Publisher),
        human_mirror(),
        mk_blob(110),
    );
    let h = reg.expected_head().unwrap();
    import_snapshot(&mut reg, &late, id, h, &WitnessOutage).unwrap();
    let h = reg.expected_head().unwrap();
    let conflict = resolve(&mut reg, &q, h).err();
    assert_eq!(conflict.as_ref().map(|e| e.code()), Some(REF_270));
    let stale = conflict.unwrap();
    assert_eq!(stale.stale_refs()[0].expected, ss1.0);
    assert_eq!(stale.stale_refs()[0].current, id.0);
    let h = reg.expected_head().unwrap();
    let retry = resolve(&mut reg, &q, h).unwrap();
    assert_eq!(retry.record, rep.record);
    assert_eq!(retry.scored, rep.scored);
    assert_eq!(retry.restated.len(), 2);
    assert_eq!(retry.restated[1].kind, ResolutionKind::Restated(3));
    assert_eq!(reg.expected_head().unwrap(), h);
}

fn due_after_target() -> DueRequest {
    DueRequest {
        now: ts(2027, 1, 1),
        lane: None,
        auction_lot_dates: BTreeMap::new(),
        info_sets: InfoSetSnapshots::default(),
    }
}

fn resolution_fixture(dir: &ScratchDir, values: &[Option<i128>]) -> (FcstRegistry, Question) {
    resolution_rows(dir, values, |_| {})
}

fn resolution_rows(
    dir: &ScratchDir,
    values: &[Option<i128>],
    edit: impl Fn(&mut Vec<SnapshotOutcomeRow>),
) -> (FcstRegistry, Question) {
    let mut reg = open_reg(dir, public_real_world());
    let q = ttpt_question();
    let blob = br#"{"rows":[]}"#;
    let info = super::inputs::retain_info_set(reg.base(), &[sha256(blob)]).unwrap();
    let input_at = ts(2025, 11, 1);
    let (bundle, id) = make_staged_snapshot(
        q.source.as_str(),
        "input",
        bounds(input_at, input_at, TimeSource::Publisher),
        human_mirror(),
        blob.to_vec(),
    );
    let h = reg.expected_head().unwrap();
    import_snapshot(&mut reg, &bundle, id, h, &WitnessOutage).unwrap();
    let (b, c) = make_candidate_and_baseline(&reg, &q, RegistrationRule::Availability, 30.0, info);
    reg.register(
        RegistrationBatch {
            records: vec![b, c],
            questions: BTreeMap::from([(question_id(&q), q.clone())]),
        },
        reg.expected_head().unwrap(),
    )
    .unwrap();
    append_head_witness(
        &mut reg,
        ts(2025, 12, 20),
        WitnessKind::GitReceive,
        false,
        false,
    );
    for (day, value) in (1..).zip(values) {
        let at = ts(2026, 4, day);
        let mut payload = SnapshotPayload {
            rows: vec![SnapshotOutcomeRow {
                series: q.series.clone(),
                valid: q.target,
                product: OutcomeProductRecord {
                    product_id: "ttpt-pine-saw".into(),
                    source_key: q.source.as_str().into(),
                    method: EvidenceMethod::AdministrativeReport,
                    measurand: sample_measurand(),
                    evalid: None,
                },
                row_state: RowState::Emitted,
                value: value.map(|v| ExactQty::new(v, 0, MeasUnit(1))),
                auction_status: None,
                auction_price: None,
                origin: human_mirror(),
            }],
        };
        edit(&mut payload.rows);
        let (bundle, id) = make_staged_snapshot(
            q.source.as_str(),
            "same-release",
            bounds(at, at, TimeSource::Publisher),
            human_mirror(),
            payload.p8_bytes().unwrap(),
        );
        let h = reg.expected_head().unwrap();
        import_snapshot(&mut reg, &bundle, id, h, &WitnessOutage).unwrap();
    }
    (reg, q)
}

#[test]
fn bd281_backfill_keeps_original_score_after_restart() {
    let dir = ScratchDir::new("backfill");
    let (mut reg, q) = resolution_fixture(&dir, &[Some(31)]);
    let head = reg.expected_head().unwrap();
    let original = resolve(&mut reg, &q, head).unwrap();
    let backfill = import_revision(&mut reg, &q, ts(2026, 3, 31), 30);
    drop(reg);
    let mut reg = open_reg(&dir, public_real_world());
    // A registration today must still see the earlier publication.
    assert_eq!(first_publication(&reg, &q).unwrap().unwrap().id, backfill);
    let head = reg.expected_head().unwrap();
    let preview = verbs::resolve(
        &mut reg,
        &ResolveRequest {
            question: q.clone(),
            dry_run: true,
            confirm: None,
        },
    )
    .unwrap();
    assert_eq!(
        decode(&preview).unwrap().get("snapshot"),
        Some(&Value::Str(original.scored.snapshot.0.to_hex()))
    );
    assert_eq!(reg.expected_head().unwrap(), head);

    // The backfill must never substitute for missing publisher evidence.
    let scored = snapshot(&reg, original.scored.snapshot).unwrap().unwrap();
    let path = CasStore::open(reg.base())
        .unwrap()
        .object_path(scored.blob_root);
    let held = dir.0.join("held-scored");
    fs::rename(&path, &held).unwrap();
    assert_eq!(resolve(&mut reg, &q, head).unwrap_err().code(), REF_218);
    assert_eq!(reg.expected_head().unwrap(), head);
    fs::rename(held, path).unwrap();

    let conflict = resolve(&mut reg, &q, head).unwrap_err();
    assert_eq!(conflict.code(), REF_270);
    assert_eq!(
        conflict.stale_refs()[0].expected,
        original.scored.snapshot.0
    );
    assert_eq!(conflict.stale_refs()[0].current, backfill.0);
    let head = reg.expected_head().unwrap();
    let claims = reg.open_claim_journal().unwrap().records().unwrap();
    assert_eq!(claims.len(), 2);
    let retry = resolve(&mut reg, &q, head).unwrap();
    assert_eq!(retry.record, original.record);
    assert_eq!(retry.scored, original.scored);
    assert_eq!(retry.restated.len(), 1);
    assert_eq!(retry.restated[0].snapshot, backfill);
    assert_eq!(retry.restated[0].kind, ResolutionKind::Restated(1));
    assert_eq!(reg.expected_head().unwrap(), head);
    assert_eq!(reg.open_claim_journal().unwrap().records().unwrap(), claims);
}

fn import_revision(
    reg: &mut FcstRegistry,
    q: &Question,
    at: ForestTime,
    value: i128,
) -> SnapshotId {
    let first = first_publication(reg, q).unwrap().unwrap();
    let cas = CasStore::open(reg.base()).unwrap();
    let bytes = first.publisher_bytes(&cas, 1024 * 1024).unwrap();
    let mut payload = SnapshotPayload::from_p8(&bytes).unwrap();
    payload.rows[0].value = Some(ExactQty::new(value, 0, MeasUnit(1)));
    let (bundle, id) = make_staged_snapshot(
        q.source.as_str(),
        "same-release",
        bounds(at, at, TimeSource::Publisher),
        human_mirror(),
        payload.p8_bytes().unwrap(),
    );
    let head = reg.expected_head().unwrap();
    import_snapshot(reg, &bundle, id, head, &WitnessOutage).unwrap();
    id
}

#[test]
fn bd281_backfill_same_bytes_never_duplicate_claims() {
    let dir = ScratchDir::new("duplicate-publication");
    let (mut reg, q) = resolution_fixture(&dir, &[Some(31)]);
    let h = reg.expected_head().unwrap();
    let original = resolve(&mut reg, &q, h).unwrap();
    let claims = reg.open_claim_journal().unwrap().records().unwrap();
    let duplicate = import_revision(&mut reg, &q, ts(2026, 3, 31), 31);
    assert_ne!(duplicate, original.scored.snapshot);
    let h = reg.expected_head().unwrap();
    let retry = resolve(&mut reg, &q, h).unwrap();
    assert_eq!(reg.expected_head().unwrap().seq, h.seq);
    assert_eq!(retry, original);
    assert_eq!(reg.open_claim_journal().unwrap().records().unwrap(), claims);
}

#[test]
fn bd281_backfill_preserves_revision_numbers_and_deduplicates_by_digest() {
    let dir = ScratchDir::new("out-of-order");
    let (mut reg, q) = resolution_fixture(&dir, &[Some(31)]);
    let h = reg.expected_head().unwrap();
    let original = resolve(&mut reg, &q, h).unwrap();
    for (day, value) in [(5, 35), (3, 33)] {
        import_revision(&mut reg, &q, ts(2026, 4, day), value);
        let h = reg.expected_head().unwrap();
        assert_eq!(resolve(&mut reg, &q, h).unwrap_err().code(), REF_270);
    }
    let h = reg.expected_head().unwrap();
    let retry = resolve(&mut reg, &q, h).unwrap();
    assert_eq!(retry.record, original.record);
    assert_eq!(retry.restated.len(), 2);
    assert_eq!(retry.restated[0].kind, ResolutionKind::Restated(1));
    assert_eq!(retry.restated[1].kind, ResolutionKind::Restated(2));
    import_revision(&mut reg, &q, ts(2026, 4, 2), 35);
    let h = reg.expected_head().unwrap();
    assert_eq!(resolve(&mut reg, &q, h).unwrap(), retry);
    assert_eq!(reg.expected_head().unwrap(), h);
    assert_eq!(
        reg.open_claim_journal().unwrap().records().unwrap().len(),
        3
    );
}

#[test]
fn bd281_backfill_preserves_void_revision_in_report() {
    let dir = ScratchDir::new("void-revision");
    let (mut reg, q) = resolution_rows(&dir, &[Some(31), None], |rows| {
        if rows[0].value.is_none() {
            rows[0].row_state = RowState::NotObservable;
        }
    });
    let head = reg.expected_head().unwrap();
    assert_eq!(resolve(&mut reg, &q, head).unwrap_err().code(), REF_270);
    let head = reg.expected_head().unwrap();
    let report = resolve(&mut reg, &q, head).unwrap();
    assert_eq!(report.scored.kind, ResolutionKind::First);
    assert_eq!(report.restated.len(), 1);
    assert_eq!(report.restated[0].kind, ResolutionKind::Void);
    assert_eq!(reg.expected_head().unwrap(), head);
    let claims = reg.open_claim_journal().unwrap().records().unwrap();
    assert_eq!(claims.len(), 2);
    assert_eq!(resolve(&mut reg, &q, head).unwrap(), report);
    assert_eq!(reg.open_claim_journal().unwrap().records().unwrap(), claims);
}

#[test]
fn bd281_backfill_requires_recorded_revision_evidence() {
    let dir = ScratchDir::new("missing-revision");
    let (mut reg, q) = resolution_fixture(&dir, &[Some(31), Some(32)]);
    let head = reg.expected_head().unwrap();
    assert_eq!(resolve(&mut reg, &q, head).unwrap_err().code(), REF_270);
    let head = reg.expected_head().unwrap();
    let report = resolve(&mut reg, &q, head).unwrap();
    let claims = reg.open_claim_journal().unwrap().records().unwrap();
    let cas = CasStore::open(reg.base()).unwrap();
    let revision = snapshot(&reg, report.restated[0].snapshot)
        .unwrap()
        .unwrap();
    for root in [revision.blob_root, claims[1].body] {
        let path = cas.object_path(root);
        let held = dir.0.join("held-revision");
        fs::rename(&path, &held).unwrap();
        assert_eq!(
            resolve(&mut reg, &q, head).err().map(|e| e.code()),
            Some(REF_218)
        );
        assert_eq!(reg.expected_head().unwrap(), head);
        fs::rename(held, path).unwrap();
        assert_eq!(resolve(&mut reg, &q, head).unwrap(), report);
    }
    assert_eq!(reg.open_claim_journal().unwrap().records().unwrap(), claims);
}

#[test]
fn bd281_preview_rejects_missing_value_before_confirm() {
    let dir = ScratchDir::new("preview-empty");
    let (mut reg, q) = resolution_fixture(&dir, &[None]);
    let before = reg.expected_head().unwrap();
    let req = ResolveRequest {
        question: q.clone(),
        dry_run: true,
        confirm: None,
    };
    let preview = verbs::resolve(&mut reg, &req);
    assert_eq!(resolve(&mut reg, &q, before).unwrap_err().code(), REF_258);
    assert_eq!(reg.expected_head().unwrap(), before);
    assert!(reg.open_claim_journal().unwrap().head().unwrap().is_none());
    assert_eq!(preview.err().map(|e| e.code()), Some(REF_258));
}

#[test]
fn bd281_ambiguous_or_redacted_outcome_never_gets_a_confirmation() {
    for duplicate in [false, true] {
        let dir = ScratchDir::new("ambiguous-outcome");
        let (mut reg, question) = resolution_rows(&dir, &[Some(31)], |rows| {
            if duplicate {
                let mut other = rows[0].clone();
                other.value = Some(ExactQty::new(99, 0, MeasUnit(1)));
                rows.push(other);
            } else {
                rows[0].row_state = RowState::Redacted;
            }
        });
        let head = reg.expected_head().unwrap();
        let req = ResolveRequest {
            question,
            dry_run: true,
            confirm: None,
        };
        let code = if duplicate { REF_218 } else { REF_258 };
        let preview = verbs::resolve(&mut reg, &req);
        assert_eq!(preview.err().map(|e| e.code()), Some(code));
        assert_eq!(
            resolve(&mut reg, &req.question, head).unwrap_err().code(),
            code
        );
        assert_eq!(reg.expected_head().unwrap(), head);
        assert!(reg.open_claim_journal().unwrap().head().unwrap().is_none());
    }
}

#[test]
fn bd281_resolution_requires_the_forecast_measurand() {
    check_unmeasured(&[Some(31)], |row| {
        row.product.measurand.method = MethodEditionId::new("other-price-v2").unwrap();
    });
}

#[test]
fn bd281_resolution_requires_a_mirror_row() {
    check_unmeasured(&[Some(31)], |row| row.origin = model_author());
}

#[test]
fn bd281_resolution_checks_revisions_before_publishing_the_first_claim() {
    check_unmeasured(&[Some(31), Some(32)], |row| {
        if row.value == Some(ExactQty::new(32, 0, MeasUnit(1))) {
            row.origin = human_owner();
        }
    });
}

fn check_unmeasured(values: &[Option<i128>], edit: impl Fn(&mut SnapshotOutcomeRow)) {
    let dir = ScratchDir::new("wrong-observation");
    let (mut reg, question) = resolution_rows(&dir, values, |rows| edit(&mut rows[0]));
    let before = reg.expected_head().unwrap();
    let req = ResolveRequest {
        question,
        dry_run: true,
        confirm: None,
    };
    let preview = verbs::resolve(&mut reg, &req);
    let commit = resolve(&mut reg, &req.question, before);
    assert_eq!(
        [preview.err(), commit.err()].map(|e| e.map(|err| err.code())),
        [Some(REF_256); 2]
    );
    assert_eq!(reg.expected_head().unwrap(), before);
    assert!(reg.open_claim_journal().unwrap().head().unwrap().is_none());
}

#[test]
fn bd281_not_observable_stays_void_on_retry() {
    let dir = ScratchDir::new("not-observable");
    let (mut reg, q) = resolution_rows(&dir, &[None], |rows| {
        rows[0].row_state = RowState::NotObservable;
    });
    let head = reg.expected_head().unwrap();
    let first = resolve(&mut reg, &q, head).unwrap();
    assert_eq!(first.scored.kind, ResolutionKind::Void);
    let after = reg.expected_head().unwrap();
    let retry = resolve(&mut reg, &q, after).unwrap();
    assert_eq!(reg.expected_head().unwrap().seq, after.seq);
    assert_eq!(retry, first);
}

#[test]
fn bd281_multiple_revisions_stamp_the_actual_claim_sequence() {
    let dir = ScratchDir::new("multi-revision");
    let (mut reg, q) = resolution_fixture(&dir, &[Some(31), Some(32), Some(33)]);
    let h = reg.expected_head().unwrap();
    assert_eq!(resolve(&mut reg, &q, h).unwrap_err().code(), REF_270);
    let claims = reg.open_claim_journal().unwrap().records().unwrap();
    let resolutions = load_question_resolutions(&reg, question_id(&q)).unwrap();
    assert_eq!(claims.len(), 3);
    assert_eq!(resolutions.len(), 3);
    let cas = CasStore::open(reg.base()).unwrap();
    let records = reg.open_fcst_journal().unwrap().records().unwrap();
    for (record, (resolution, _)) in claims.iter().zip(&resolutions) {
        let bytes = cas.get(record.body, 16 * 1024 * 1024).unwrap();
        let claim = decode_claim_v2(&bytes, &auction_status_table()).unwrap();
        assert_eq!(claim.id, resolution.outcome);
        assert_eq!(claim.time.recorded.seq, record.seq);
    }
    let committed = records.iter().filter(|r| r.kind == RecordKind::Resolution);
    for (record, claim) in committed.zip(&claims) {
        assert_eq!(record.cites, [claim.digest().unwrap()]);
    }
    let after = reg.expected_head().unwrap();
    let retry = resolve(&mut reg, &q, after).unwrap();
    assert_eq!(retry.restated.len(), 2);
    assert_eq!(reg.expected_head().unwrap(), after);
}

#[test]
fn bd281_missing_study_cannot_loosen_the_input_cut() {
    let dir = ScratchDir::new("missing-study");
    let (mut reg, q) = resolution_fixture(&dir, &[Some(32)]);
    let study = sample_study(&q, 60, StudyPurpose::Calibration);
    reg.commit_study(&study, human_owner(), reg.expected_head().unwrap())
        .unwrap();
    let records = reg.open_fcst_journal().unwrap().records().unwrap();
    let cas = CasStore::open(reg.base()).unwrap();
    let path = cas.object_path(records.last().unwrap().body);
    let held = dir.0.join("held-study");
    let eligibility = || {
        batch_eligibility(
            &reg,
            &[3],
            Some(ts(2026, 4, 1)),
            &InfoSetSnapshots::default(),
        )
    };
    assert_eq!(eligibility().unwrap().eligibility, Eligibility::Eligible);
    fs::rename(&path, &held).unwrap();
    assert_eq!(eligibility().err().map(|e| e.code()), Some(REF_218));
    fs::rename(held, path).unwrap();
    assert_eq!(eligibility().unwrap().eligibility, Eligibility::Eligible);
}

#[test]
fn bd281_missing_resolution_cannot_reopen_a_slot() {
    let dir = ScratchDir::new("resolution-lost");
    let (mut reg, q) = resolution_fixture(&dir, &[Some(32)]);
    let h = reg.expected_head().unwrap();
    let original = resolve(&mut reg, &q, h).unwrap();
    let after = reg.expected_head().unwrap();
    let claims = reg.open_claim_journal().unwrap().records().unwrap();
    let records = reg.open_fcst_journal().unwrap().records().unwrap();
    let cas = CasStore::open(reg.base()).unwrap();
    let path = cas.object_path(records.last().unwrap().body);
    let held = dir.0.join("held-resolution");
    let eligibility = |reg: &FcstRegistry| {
        batch_eligibility(
            reg,
            &[3],
            Some(ts(2026, 4, 1)),
            &InfoSetSnapshots::default(),
        )
    };
    assert_eq!(
        eligibility(&reg).unwrap().eligibility,
        Eligibility::Eligible
    );
    fs::rename(&path, &held).unwrap();
    let refused = [
        verbs::due(&reg, &due_after_target()).err(),
        verbs::ledger(&reg, &LedgerRequest::default()).err(),
        eligibility(&reg).err(),
        resolve(&mut reg, &q, after).err(),
    ]
    .map(|err| err.map(|r| r.code()));
    assert_eq!(refused, [Some(REF_218); 4]);
    assert_eq!(reg.expected_head().unwrap(), after);
    assert_eq!(reg.open_claim_journal().unwrap().records().unwrap(), claims);
    fs::rename(held, path).unwrap();
    let claim_path = cas.object_path(claims[0].body);
    let held = dir.0.join("held-claim");
    fs::rename(&claim_path, &held).unwrap();
    assert_eq!(resolve(&mut reg, &q, after).unwrap_err().code(), REF_218);
    assert_eq!(reg.expected_head().unwrap(), after);
    assert_eq!(reg.open_claim_journal().unwrap().records().unwrap(), claims);
    fs::rename(held, claim_path).unwrap();
    assert_eq!(resolve(&mut reg, &q, after).unwrap(), original);
    assert_eq!(reg.expected_head().unwrap(), after);
}

// ================================================================================================
// BD-282 Witness Eligibility Tests (INV-FCST-6 / GATE-ANCHOR-01)
// ================================================================================================

#[test]
fn late_input_cannot_be_rescued_by_paging_or_an_injected_map() {
    let dir = ScratchDir::new("bd282-after-batch");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let blob = b"historical input".to_vec();
    let info = super::inputs::retain_info_set(reg.base(), &[sha256(&blob)]).unwrap();
    let (b, c) = make_candidate_and_baseline(&reg, &q, RegistrationRule::Availability, 32.0, info);
    let h = reg.expected_head().unwrap();
    reg.register(
        RegistrationBatch {
            records: vec![b, c],
            questions: BTreeMap::new(),
        },
        h,
    )
    .unwrap();
    let (bundle, id) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2025-HIST",
        bounds(ts(2025, 11, 1), ts(2025, 11, 1), TimeSource::Publisher),
        human_mirror(),
        blob,
    );
    let h = reg.expected_head().unwrap();
    import_snapshot(&mut reg, &bundle, id, h, &WitnessOutage).unwrap();
    append_head_witness(
        &mut reg,
        ts(2025, 12, 20),
        WitnessKind::GitReceive,
        false,
        false,
    );
    let mut claimed = InfoSetSnapshots::default();
    claimed.snapshots_by_info_set.insert(info, vec![]);
    for seq in [&[1_u64][..], &[2][..], &[2, 1][..]] {
        for roster in [&InfoSetSnapshots::default(), &claimed] {
            let result = batch_eligibility(&reg, seq, Some(ts(2026, 4, 1)), roster).unwrap();
            assert!(result.witness_bounds.is_some());
            assert!(
                matches!(result.eligibility, Eligibility::Ineligible(r) if r.code() == REF_225)
            );
        }
    }
}

#[test]
fn bd282_link_candidate_before_baseline_survives_reopen() {
    let dir = ScratchDir::new("candidate-first");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let info = super::inputs::retain_info_set(reg.base(), &[]).unwrap();
    let (b, c) = make_candidate_and_baseline(&reg, &q, RegistrationRule::Strict, 32.0, info);
    let ids = reg
        .register(
            RegistrationBatch {
                records: vec![c, b],
                questions: BTreeMap::from([(question_id(&q), q.clone())]),
            },
            reg.expected_head().unwrap(),
        )
        .unwrap();
    append_head_witness(
        &mut reg,
        ts(2025, 12, 20),
        WitnessKind::GitReceive,
        false,
        false,
    );
    drop(reg);

    let reg = open_reg(&dir, public_real_world());
    let head = reg.expected_head().unwrap();
    let sets = InfoSetSnapshots::default();
    let check = |seq: &[u64]| batch_eligibility(&reg, seq, Some(q.target.start()), &sets).unwrap();
    let report = check(&[1]);
    assert_eq!(report.eligibility, Eligibility::Eligible);
    assert!(report.witness.is_some());
    assert_eq!(check(&[2]), report);
    assert_eq!(check(&[2, 1, 2]), report);
    for (seq, id) in (1..).zip(ids) {
        let view = reg
            .view(id, Some(q.target.start()), &sets)
            .unwrap()
            .unwrap();
        assert_eq!(view.record_ref().seq, seq);
        assert_eq!(view.gate_eligible(), &Eligibility::Eligible);
        assert_eq!(view.witness(), report.witness);
    }
    let due = verbs::due(
        &reg,
        &DueRequest {
            now: ts(2026, 4, 1),
            lane: None,
            auction_lot_dates: BTreeMap::new(),
            info_sets: sets,
        },
    )
    .unwrap();
    let result = decode(&due).unwrap();
    let slots = result.get("slots").unwrap().as_array().unwrap();
    assert_eq!(slots.len(), 2);
    assert_ne!(slots[0].get("witness"), Some(&Value::Null));
    assert_eq!(slots[0].get("witness"), slots[1].get("witness"));
    let ledger = decode(&verbs::ledger(&reg, &LedgerRequest::default()).unwrap()).unwrap();
    let rows = ledger.get("records").unwrap().as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(
            row.get("eligibility").and_then(Value::as_str),
            Some("eligible")
        );
        assert_eq!(row.get("witness"), slots[0].get("witness"));
    }
    assert_eq!(reg.expected_head().unwrap(), head);
}

#[test]
fn bd282_link_shared_baseline_enforces_strict_sibling_cut() {
    let dir = ScratchDir::new("shared-baseline");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let info = super::inputs::retain_info_set(reg.base(), &[]).unwrap();
    let (b, c) = make_candidate_and_baseline(&reg, &q, RegistrationRule::Availability, 32.0, info);
    let mut strict = c.clone();
    strict.rule = RegistrationRule::Strict;
    let ids = reg
        .register(
            RegistrationBatch {
                records: vec![b, c, strict],
                questions: BTreeMap::from([(question_id(&q), q.clone())]),
            },
            reg.expected_head().unwrap(),
        )
        .unwrap();
    append_head_witness(
        &mut reg,
        q.target.start(),
        WitnessKind::GitReceive,
        false,
        false,
    );
    let head = reg.expected_head().unwrap();
    let sets = InfoSetSnapshots::default();
    let at = Some(ts(2026, 4, 1));
    let all = batch_eligibility(&reg, &[1, 2, 3], at, &sets).unwrap();
    assert_eq!(all.eligibility.refusal().unwrap().code(), REF_225);
    for (seq, id) in (1..).zip(ids) {
        assert_eq!(batch_eligibility(&reg, &[seq], at, &sets).unwrap(), all);
        let view = reg.view(id, at, &sets).unwrap().unwrap();
        assert_eq!(view.gate_eligible(), &all.eligibility);
    }
    assert_eq!(reg.expected_head().unwrap(), head);
}

#[test]
fn bd282_link_ledger_follows_both_baselines_to_strict_sibling() {
    let dir = ScratchDir::new("two-baselines");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let info = super::inputs::retain_info_set(reg.base(), &[]).unwrap();
    let (first, mut bridge) =
        make_candidate_and_baseline(&reg, &q, RegistrationRule::Availability, 32.0, info);
    let mut second = first.clone();
    second.author = parse_baseline_cli_token("seasonal").unwrap();
    let mut strict = bridge.clone();
    strict.rule = RegistrationRule::Strict;
    strict.lane = LaneId::new("tx.ttpt.strict").unwrap();
    let visible = bridge.lane.clone();
    let mut other = bridge.clone();
    other.baselines = vec![forecast_id(&encode_v2(&second).unwrap())];
    bridge.baselines.extend_from_slice(&other.baselines);
    bridge.baselines.sort();
    reg.register(
        RegistrationBatch {
            records: vec![first, second, other, bridge, strict],
            questions: BTreeMap::from([(question_id(&q), q.clone())]),
        },
        reg.expected_head().unwrap(),
    )
    .unwrap();
    append_head_witness(
        &mut reg,
        q.target.start(),
        WitnessKind::GitReceive,
        false,
        false,
    );
    let source = ScratchDir::new("linked-outcome");
    let (other, _) = resolution_fixture(&source, &[Some(31)]);
    let outcome = first_publication(&other, &q).unwrap().unwrap();
    let bytes = outcome
        .publisher_bytes(&CasStore::open(other.base()).unwrap(), 1024 * 1024)
        .unwrap();
    let (bundle, id) = make_staged_snapshot(
        q.source.as_str(),
        "later",
        outcome.snapshot.published(),
        human_mirror(),
        bytes,
    );
    let h = reg.expected_head().unwrap();
    import_snapshot(&mut reg, &bundle, id, h, &WitnessOutage).unwrap();
    let head = reg.expected_head().unwrap();
    let ledger = decode(&verbs::ledger(&reg, &LedgerRequest::default()).unwrap()).unwrap();
    let rows = ledger.get("records").unwrap().as_array().unwrap();
    assert_eq!(rows.len(), 5);
    for row in rows {
        assert_eq!(
            row.get("eligibility").and_then(Value::as_str),
            Some("ineligible")
        );
        assert_eq!(
            row.get("eligibility_refusal").and_then(Value::as_str),
            Some("FFOREST-REF-225")
        );
    }
    let filtered = LedgerRequest {
        lane: Some(visible),
        ..LedgerRequest::default()
    };
    let ledger = decode(&verbs::ledger(&reg, &filtered).unwrap()).unwrap();
    let visible = ledger.get("records").unwrap().as_array().unwrap();
    assert_eq!(visible, &rows[..4]);
    let sets = InfoSetSnapshots::default();
    let check = |seq: &[u64]| batch_eligibility(&reg, seq, Some(ts(2026, 4, 1)), &sets).unwrap();
    let all = check(&[1, 2, 3, 4, 5]);
    assert_eq!(all.eligibility.refusal().unwrap().code(), REF_225);
    assert_eq!(all.witness_bounds.unwrap().hi, q.target.start());
    for seq in 1..=5 {
        assert_eq!(check(&[seq]), all);
    }
    assert_eq!(reg.expected_head().unwrap(), head);
}

#[test]
fn bd282_link_repeated_baseline_does_not_join_separate_registrations() {
    let dir = ScratchDir::new("repeated-baseline");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let info = super::inputs::retain_info_set(reg.base(), &[]).unwrap();
    let (b, mut c) =
        make_candidate_and_baseline(&reg, &q, RegistrationRule::Availability, 32.0, info);
    for rule in [RegistrationRule::Availability, RegistrationRule::Strict] {
        c.rule = rule;
        reg.register(
            RegistrationBatch {
                records: vec![b.clone(), c.clone()],
                questions: BTreeMap::from([(question_id(&q), q.clone())]),
            },
            reg.expected_head().unwrap(),
        )
        .unwrap();
    }
    append_head_witness(
        &mut reg,
        q.target.start(),
        WitnessKind::GitReceive,
        false,
        false,
    );
    let sets = InfoSetSnapshots::default();
    let check = |s| batch_eligibility(&reg, &[s], Some(ts(2026, 4, 1)), &sets).unwrap();
    assert_eq!(check(1).eligibility, Eligibility::Eligible);
    assert_eq!(check(1), check(2));
    assert_eq!(check(3).eligibility.refusal().unwrap().code(), REF_225);
    assert_eq!(check(3), check(4));
}

#[test]
fn bd282_link_forward_reuse_selects_current_occurrence_and_preserves_reply_order() {
    let dir = ScratchDir::new("reuse-forward");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let info = super::inputs::retain_info_set(reg.base(), &[]).unwrap();
    let (b, c) = make_candidate_and_baseline(&reg, &q, RegistrationRule::Availability, 32.0, info);
    let questions = BTreeMap::from([(question_id(&q), q.clone())]);
    reg.register(
        RegistrationBatch {
            records: vec![b.clone(), c.clone()],
            questions: questions.clone(),
        },
        reg.expected_head().unwrap(),
    )
    .unwrap();
    let mut strict = c;
    strict.rule = RegistrationRule::Strict;
    let expected = vec![
        forecast_id(&encode_v2(&strict).unwrap()),
        forecast_id(&encode_v2(&b).unwrap()),
    ];
    let batch = RegistrationBatch {
        records: vec![strict, b.clone()],
        questions,
    };
    let head = reg.expected_head().unwrap();
    assert_eq!(reg.register(batch.clone(), head).unwrap(), expected);
    let after = reg.expected_head().unwrap();
    assert_eq!(after.seq, head.seq + 2);
    assert_eq!(reg.register(batch, after).unwrap(), expected);
    assert_eq!(reg.expected_head().unwrap(), after);
    append_head_witness(
        &mut reg,
        q.target.start(),
        WitnessKind::GitReceive,
        false,
        false,
    );
    drop(reg);
    let mut reg = open_reg(&dir, public_real_world());
    let sets = InfoSetSnapshots::default();
    let at = Some(ts(2026, 4, 1));
    let check = |s| batch_eligibility(&reg, &[s], at, &sets).unwrap();
    assert_eq!(check(1).eligibility, Eligibility::Eligible);
    assert_eq!(check(2), check(1));
    assert_eq!(check(3).eligibility.refusal().unwrap().code(), REF_225);
    assert_eq!(check(4), check(3));
    let first = reg.view(expected[1], at, &sets).unwrap().unwrap();
    assert_eq!(first.record_ref().seq, 1);
    assert_eq!(first.gate_eligible(), &Eligibility::Eligible);
    assert_eq!(
        reg.view(expected[0], at, &sets)
            .unwrap()
            .unwrap()
            .gate_eligible(),
        &check(4).eligibility
    );

    // The intervening witness ends the run. Reuse now needs no reordering.
    let (_, next) =
        make_candidate_and_baseline(&reg, &q, RegistrationRule::Availability, 33.0, info);
    let head = reg.expected_head().unwrap();
    let ids = reg
        .register(
            RegistrationBatch {
                records: vec![next, b],
                questions: BTreeMap::new(),
            },
            head,
        )
        .unwrap();
    let view = reg.view(ids[0], at, &sets).unwrap().unwrap();
    assert_eq!(view.record_ref().seq, head.seq + 1);
    assert!(view.witness().is_none());
}

#[test]
fn bd282_link_unrelated_pairs_at_one_clock_keep_distinct_deadlines() {
    let dir = ScratchDir::new("distinct-pairs");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let info = super::inputs::retain_info_set(reg.base(), &[]).unwrap();
    let (b1, c1) =
        make_candidate_and_baseline(&reg, &q, RegistrationRule::Availability, 32.0, info);
    let (b2, c2) = make_candidate_and_baseline(&reg, &q, RegistrationRule::Strict, 31.0, info);
    reg.register(
        RegistrationBatch {
            records: vec![c1, b2, b1, c2],
            questions: BTreeMap::from([(question_id(&q), q.clone())]),
        },
        reg.expected_head().unwrap(),
    )
    .unwrap();
    append_head_witness(
        &mut reg,
        q.target.start(),
        WitnessKind::GitReceive,
        false,
        false,
    );
    let sets = InfoSetSnapshots::default();
    let check = |seq: &[u64]| batch_eligibility(&reg, seq, Some(ts(2026, 4, 1)), &sets).unwrap();
    assert_eq!(check(&[1]).eligibility, Eligibility::Eligible);
    assert_eq!(check(&[1]), check(&[3]));
    assert_eq!(check(&[2]).eligibility.refusal().unwrap().code(), REF_225);
    assert_eq!(check(&[2]), check(&[4]));
    assert_eq!(
        check(&[1, 2]).eligibility.refusal().unwrap().code(),
        REF_225
    );
}

fn eligibility_pair(
    reg: &mut FcstRegistry,
    q: &Question,
    rule: RegistrationRule,
    inputs: &[fforest_core::ids::Sha256],
) -> ForecastId {
    let info = super::inputs::retain_info_set(reg.base(), inputs).unwrap();
    let (b, c) = make_candidate_and_baseline(reg, q, rule, 32.0, info);
    reg.register(
        RegistrationBatch {
            records: vec![b, c],
            questions: BTreeMap::from([(question_id(q), q.clone())]),
        },
        reg.expected_head().unwrap(),
    )
    .unwrap()[1]
}

#[test]
fn bd282_bound_strict_deadline_even_with_later_caller_cutoff() {
    let dir = ScratchDir::new("strict-witness");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let id = eligibility_pair(&mut reg, &q, RegistrationRule::Strict, &[]);
    append_head_witness(
        &mut reg,
        q.target.start(),
        WitnessKind::GitReceive,
        false,
        false,
    );
    let report = reg
        .view(id, Some(ts(2026, 4, 1)), &InfoSetSnapshots::default())
        .unwrap()
        .unwrap();
    assert_eq!(
        report.gate_eligible().refusal().map(|r| r.code()),
        Some(REF_225)
    );
}

#[test]
fn bd282_bound_publication_after_backfill_agrees_with_ledger() {
    let dir = ScratchDir::new("availability-witness");
    let (mut reg, q) = resolution_fixture(&dir, &[Some(31)]);
    let check = |reg: &FcstRegistry| {
        batch_eligibility(
            reg,
            &[3],
            Some(ts(2026, 4, 1)),
            &InfoSetSnapshots::default(),
        )
        .unwrap()
        .eligibility
    };
    assert_eq!(check(&reg), Eligibility::Eligible);
    let h = reg.expected_head().unwrap();
    let original = resolve(&mut reg, &q, h).unwrap();
    import_revision(&mut reg, &q, ts(2025, 12, 20), 30);
    drop(reg);
    let reg = open_reg(&dir, public_real_world());
    let head = reg.expected_head().unwrap();
    let claims = reg.open_claim_journal().unwrap().records().unwrap();
    let ledger = decode(&verbs::ledger(&reg, &LedgerRequest::default()).unwrap()).unwrap();
    let rows = ledger.get("records").unwrap().as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|r| r.get("eligibility").and_then(Value::as_str) == Some("ineligible"))
    );
    assert_eq!(check(&reg).refusal().map(|r| r.code()), Some(REF_225));
    assert_eq!(
        load_question_resolutions(&reg, question_id(&q)).unwrap()[0].0,
        original.scored
    );
    assert_eq!(reg.expected_head().unwrap(), head);
    assert_eq!(reg.open_claim_journal().unwrap().records().unwrap(), claims);
}

#[test]
fn bd282_bound_publication_cannot_skip_missing_publisher_file() {
    let dir = ScratchDir::new("publication-lost");
    let (reg, q) = resolution_fixture(&dir, &[Some(31)]);
    let first = first_publication(&reg, &q).unwrap().unwrap();
    let cas = CasStore::open(reg.base()).unwrap();
    let path = cas.object_path(first.blob_root);
    let held = dir.0.join("held-outcome");
    fs::rename(&path, &held).unwrap();
    let check = || {
        batch_eligibility(
            &reg,
            &[3],
            Some(ts(2026, 4, 1)),
            &InfoSetSnapshots::default(),
        )
    };
    assert_eq!(check().err().map(|r| r.code()), Some(REF_218));
    fs::rename(held, path).unwrap();
    assert_eq!(check().unwrap().eligibility, Eligibility::Eligible);
}

#[test]
fn bd282_bound_recovery_uses_a_valid_covering_witness() {
    let dir = ScratchDir::new("receipt-recovery");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    eligibility_pair(&mut reg, &q, RegistrationRule::Strict, &[]);
    let report = |reg: &FcstRegistry, cut| {
        batch_eligibility(reg, &[2], cut, &InfoSetSnapshots::default()).unwrap()
    };
    let deadline = Some(q.target.start());
    append_head_witness(
        &mut reg,
        ts(2025, 12, 16),
        WitnessKind::GitReceive,
        true,
        false,
    );
    assert!(report(&reg, deadline).witness.is_none());
    let good = append_head_witness(
        &mut reg,
        ts(2025, 12, 18),
        WitnessKind::GitReceive,
        false,
        false,
    );
    let verified = report(&reg, deadline);
    assert_eq!(verified.eligibility, Eligibility::Eligible);
    assert_eq!(verified.witness_bounds, Some(good.at));
    let pending = report(&reg, None);
    assert_eq!(pending.witness, verified.witness);
    assert_eq!(pending.eligibility.refusal().unwrap().code(), REF_225);
    assert_eq!(
        report(&reg, Some(good.at.lo))
            .eligibility
            .refusal()
            .unwrap()
            .code(),
        REF_225
    );
    append_head_witness(
        &mut reg,
        ts(2025, 12, 19),
        WitnessKind::GitReceive,
        false,
        false,
    );
    assert_eq!(report(&reg, deadline), verified);
}

#[test]
fn bd282_bound_outcome_follows_publisher_bytes_across_sources() {
    let source = ScratchDir::new("outcome-payload");
    let (other, q) = resolution_fixture(&source, &[Some(31)]);
    let first = first_publication(&other, &q).unwrap().unwrap();
    let bytes = first
        .publisher_bytes(&CasStore::open(other.base()).unwrap(), 1024 * 1024)
        .unwrap();
    let dir = ScratchDir::new("outcome-alias");
    let mut reg = open_reg(&dir, public_real_world());
    let mut archive = ttpt_resolver();
    archive.stream_id = "archive.ttpt".into();
    archive.source_key = "archive.ttpt".into();
    reg.register_resolver(archive).unwrap();
    let study = sample_study(&q, 60, StudyPurpose::Calibration);
    reg.commit_study(&study, human_owner(), reg.expected_head().unwrap())
        .unwrap();
    let import = |reg: &mut FcstRegistry, source: &str, at: ForestTime| {
        let (bundle, id) = make_staged_snapshot(
            source,
            "release",
            bounds(at, at, TimeSource::Publisher),
            human_mirror(),
            bytes.clone(),
        );
        let head = reg.expected_head().unwrap();
        import_snapshot(reg, &bundle, id, head, &WitnessOutage).unwrap();
        id
    };
    let input = import(&mut reg, "archive.ttpt", ts(2025, 11, 1));
    let id = eligibility_pair(
        &mut reg,
        &q,
        RegistrationRule::Availability,
        &[sha256(&bytes)],
    );
    append_head_witness(
        &mut reg,
        ts(2025, 12, 20),
        WitnessKind::GitReceive,
        false,
        false,
    );
    let outcome = import(&mut reg, q.source.as_str(), ts(2026, 4, 1));
    assert_ne!(input, outcome);
    let view = |reg: &FcstRegistry| {
        reg.view(id, Some(ts(2026, 4, 1)), &InfoSetSnapshots::default())
            .unwrap()
            .unwrap()
    };
    assert_eq!(view(&reg).gate_eligible(), &Eligibility::Eligible);
    let h = reg.expected_head().unwrap();
    assert_eq!(resolve(&mut reg, &q, h).unwrap().scored.snapshot, outcome);
    let after = view(&reg);
    assert_eq!(
        after.gate_eligible().refusal().map(|r| r.code()),
        Some(REF_225)
    );
    assert_eq!(
        after.gate_eligible().refusal().unwrap().where_().as_str(),
        "forecast.eligibility.info_set_resolves_own_study"
    );
    let ledger = decode(&verbs::ledger(&reg, &LedgerRequest::default()).unwrap()).unwrap();
    let rows = ledger.get("records").unwrap().as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|r| r.get("eligibility").and_then(Value::as_str) == Some("ineligible"))
    );
}

#[test]
fn bd282_eligibility_real_shadow_replay_sim_and_attacks() {
    // 1. Real world: outage (225) -> valid GitReceive before availability (Eligible) -> late (225)
    //    -> overlap (225) -> earliest_availability_over_batch (225) -> later_vintage_resolution_225.
    let dir = ScratchDir::new("bd282-real");
    let mut reg = open_reg(&dir, public_real_world());
    let q = ttpt_question();
    let empty_info = super::inputs::retain_info_set(reg.base(), &[]).unwrap();
    let (b, c) = make_candidate_and_baseline(
        &reg,
        &q,
        RegistrationRule::Availability,
        32.0,
        empty_info,
    );
    let h0 = reg.expected_head().unwrap();
    reg.register(
        RegistrationBatch {
            records: vec![b, c],
            questions: BTreeMap::new(),
        },
        h0,
    )
    .unwrap();

    // witness_outage_225
    let r_out = batch_eligibility(&reg, &[1, 2], Some(ts(2026, 4, 1)), &InfoSetSnapshots::default())
        .unwrap();
    assert!(matches!(r_out.eligibility, Eligibility::Ineligible(r) if r.code() == REF_225));

    // real_batch_receipt_before_availability_eligible + manifest_is_anchor_digest
    let receipt = append_head_witness(&mut reg, ts(2025, 12, 20), WitnessKind::GitReceive, false, false);
    assert_eq!(receipt.manifest, head_manifest(&receipt.head));
    let r_ok = batch_eligibility(&reg, &[1, 2], Some(ts(2026, 4, 1)), &InfoSetSnapshots::default())
        .unwrap();
    assert_eq!(r_ok.eligibility, Eligibility::Eligible);

    // late_receipt_225 (at.hi == available.lo) & earliest_availability_over_batch
    let r_late = batch_eligibility(&reg, &[1, 2], Some(ts(2025, 12, 20)), &InfoSetSnapshots::default())
        .unwrap();
    assert!(matches!(r_late.eligibility, Eligibility::Ineligible(r) if r.code() == REF_225));

    // backdated_git_commit_225: server receive time 2026-04-02 > available 2026-04-01 -> 225.
    let r_backdated = batch_eligibility(
        &reg,
        &[1, 2],
        Some(ts(2025, 12, 19)),
        &InfoSetSnapshots::default(),
    )
    .unwrap();
    assert!(matches!(r_backdated.eligibility, Eligibility::Ineligible(r) if r.code() == REF_225));

    // bootchain_import_uses_bootreceipt_at: late import with early BootReceipt stays Eligible!
    let early_tok = GitReceiveToken::sign_with_seed(
        &WITNESS_SEED,
        receipt.manifest,
        COMMIT_HEX,
        "refs/heads/bootchain",
        ts(2025, 11, 1),
    )
    .unwrap();
    let boot_receipt = WitnessReceipt {
        head: receipt.head.clone(),
        manifest: receipt.manifest,
        witness: WitnessKind::GitReceive,
        token: early_tok.encode().unwrap(),
        at: bounds(ts(2025, 11, 1), ts(2025, 11, 1), TimeSource::Witness),
    };
    let mut boot_info = InfoSetSnapshots::default();
    boot_info.boot_receipts.insert(1, boot_receipt);
    let r_boot = batch_eligibility(&reg, &[1, 2], Some(ts(2025, 12, 1)), &boot_info).unwrap();
    // A caller-provided token cannot replace the actual committed receipt.
    // The signed, imported boot chain has its own positive test.
    assert!(matches!(r_boot.eligibility, Eligibility::Ineligible(r) if r.code()==REF_225));
    assert_eq!(r_boot.witness_bounds, Some(receipt.at));

    // 2. manifest_mismatch_225 (step c), bad_token_225 (step d), rfc3161_not_admitted_m0_225, harness_virtual_on_real_225
    for (tag, kind, bad_sig, bad_man) in [
        ("manifest", WitnessKind::GitReceive, false, true),
        ("badsig", WitnessKind::GitReceive, true, false),
        ("rfc3161", WitnessKind::Rfc3161Tsa, false, false),
        ("virtual", WitnessKind::HarnessVirtual, false, false),
    ] {
        let d2 = ScratchDir::new(&format!("bd282-{tag}"));
        let mut r2 = open_reg(&d2, public_real_world());
        let (bb, cc) = make_candidate_and_baseline(
            &r2,
            &q,
            RegistrationRule::Availability,
            32.0,
            InputManifestDigest(d(0x81)),
        );
        let h = r2.expected_head().unwrap();
        r2.register(
            RegistrationBatch {
                records: vec![bb, cc],
                questions: BTreeMap::new(),
            },
            h,
        )
        .unwrap();
        append_head_witness(&mut r2, ts(2025, 12, 20), kind, bad_sig, bad_man);
        let rep =
            batch_eligibility(&r2, &[1, 2], Some(ts(2026, 4, 1)), &InfoSetSnapshots::default())
                .unwrap();
        assert!(
            matches!(rep.eligibility, Eligibility::Ineligible(ref r) if r.code() == REF_225),
            "expected 225 for {tag}, got {:?}",
            rep.eligibility
        );
    }

    // 3. input_newer_than_cut_225 & info_set_resolves_own_study_225 (B3D-WP-08-42)
    let d3 = ScratchDir::new("bd282-legs");
    let mut r3 = open_reg(&d3, public_real_world());
    let study = sample_study(&q, 60, StudyPurpose::Calibration);
    let h0 = r3.expected_head().unwrap();
    r3.commit_study(&study, human_owner(), h0).unwrap();

    // Import an early snapshot at seq 2 (before batch at seq 3..4).
    let outcome_blob = SnapshotPayload {
        rows: vec![SnapshotOutcomeRow {
            series: q.series.clone(),
            valid: q.target,
            product: OutcomeProductRecord {
                product_id: "ttpt-obs".into(),
                source_key: "tx.tfs.ttpt".into(),
                method: EvidenceMethod::AdministrativeReport,
                measurand: sample_measurand(),
                evalid: None,
            },
            row_state: RowState::Emitted,
            value: Some(ExactQty {
                mantissa: 34,
                scale: 0,
                unit: MeasUnit(1),
            }),
            auction_status: None,
            auction_price: None,
            origin: human_mirror(),
        }],
    }
    .p8_bytes()
    .unwrap();
    let (b_in, s_in) = make_staged_snapshot(
        "tx.tfs.ttpt",
        "2026-EARLY",
        bounds(ts(2026, 4, 1), ts(2026, 4, 1), TimeSource::Publisher),
        human_mirror(),
        outcome_blob,
    );
    let h1 = r3.expected_head().unwrap();
    import_snapshot(&mut r3, &b_in, s_in, h1, &WitnessOutage).unwrap();

    let info_dig =
        super::inputs::retain_info_set(r3.base(), &[sha256(&b_in.publisher_blob)]).unwrap();
    let (bb, cc) =
        make_candidate_and_baseline(&r3, &q, RegistrationRule::Availability, 32.0, info_dig);
    let h2 = r3.expected_head().unwrap();
    r3.register(
        RegistrationBatch {
            records: vec![bb, cc],
            questions: BTreeMap::new(),
        },
        h2,
    )
    .unwrap();
    append_head_witness(&mut r3, ts(2025, 12, 20), WitnessKind::GitReceive, false, false);

    // Input-cut leg: unknown snapshot (not imported at lower seq) -> 225!
    let mut bad_cut = InfoSetSnapshots::default();
    bad_cut
        .snapshots_by_info_set
        .insert(info_dig, vec![SnapshotId(d(0xEE))]);
    let rep_cut = batch_eligibility(&r3, &[3, 4], Some(ts(2026, 4, 1)), &bad_cut).unwrap();
    assert!(matches!(rep_cut.eligibility, Eligibility::Ineligible(r) if r.code() == REF_225));

    // Outcome leg: resolve `q` against `s_in`, then check info_set referencing `s_in` -> 225!
    let h_pre_res = r3.expected_head().unwrap();
    resolve(&mut r3, &q, h_pre_res).unwrap();
    let mut leaked_outcome = InfoSetSnapshots::default();
    leaked_outcome
        .snapshots_by_info_set
        .insert(info_dig, vec![s_in]);
    let rep_leak = batch_eligibility(&r3, &[3, 4], Some(ts(2026, 4, 1)), &leaked_outcome).unwrap();
    assert!(matches!(rep_leak.eligibility, Eligibility::Ineligible(r) if r.code() == REF_225));

    // 4. sim_batch_exempt, replay_batch_ineligible_225, shadow_same_as_real
    let d_sim = ScratchDir::new("bd282-sim");
    let mut r_sim = open_reg(
        &d_sim,
        WorldKind::Sim {
            world: WorldId(d(0x11)),
            truth: TruthCommitment::new(
                FamilyDigest(d(0x21)),
                d(0x22),
                vec![],
                HostId::new("sim-sealer").unwrap(),
            )
            .unwrap(),
        },
    );
    let (bs, cs) = make_candidate_and_baseline(
        &r_sim,
        &q,
        RegistrationRule::Availability,
        32.0,
        InputManifestDigest(d(0x83)),
    );
    let hs = r_sim.expected_head().unwrap();
    r_sim
        .register(
            RegistrationBatch {
                records: vec![bs, cs],
                questions: BTreeMap::new(),
            },
            hs,
        )
        .unwrap();
    assert_eq!(
        batch_eligibility(&r_sim, &[1, 2], Some(ts(2026, 4, 1)), &InfoSetSnapshots::default())
            .unwrap()
            .eligibility,
        Eligibility::Exempt
    );

    let d_rep = ScratchDir::new("bd282-replay");
    let r_rep = open_reg(
        &d_rep,
        WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ts(2025, 12, 1),
                Anchor::new(vec![]).unwrap(),
                None,
            )),
        },
    );
    assert!(matches!(
        batch_eligibility(&r_rep, &[1, 2], Some(ts(2026, 4, 1)), &InfoSetSnapshots::default())
            .unwrap()
            .eligibility,
        Eligibility::Ineligible(r) if r.code() == REF_225
    ));

    let d_sh = ScratchDir::new("bd282-shadow");
    let mut r_sh = open_reg(
        &d_sh,
        WorldKind::Shadow {
            tenant: TenantId::new("shadow-pilot").unwrap(),
        },
    );
    let empty_info = super::inputs::retain_info_set(r_sh.base(), &[]).unwrap();
    let (bsh, csh) = make_candidate_and_baseline(
        &r_sh,
        &q,
        RegistrationRule::Availability,
        32.0,
        empty_info,
    );
    let hsh = r_sh.expected_head().unwrap();
    r_sh.register(
        RegistrationBatch {
            records: vec![bsh, csh],
            questions: BTreeMap::new(),
        },
        hsh,
    )
    .unwrap();
    append_head_witness(&mut r_sh, ts(2025, 12, 20), WitnessKind::GitReceive, false, false);
    assert_eq!(
        batch_eligibility(&r_sh, &[1, 2], Some(ts(2026, 4, 1)), &InfoSetSnapshots::default())
            .unwrap()
            .eligibility,
        Eligibility::Eligible
    );
}

#[test]
fn wp08_w8c5_uninitialized_epoch_refused_on_write_and_excluded_on_read() {
    use super::ClockProvenance;

    // 1. Fresh non-Sim open starts in UninitializedEpoch; write refuses 222 with head unchanged.
    for world in [
        public_real_world(),
        WorldKind::Shadow {
            tenant: TenantId::new("shadow-trust").unwrap(),
        },
    ] {
        let dir = ScratchDir::new("w8c5-epoch");
        let mut reg = FcstRegistry::open(&dir.0, world.clone(), writable_options()).unwrap();
        reg.register_resolver(ttpt_resolver()).unwrap();
        reg.set_witness_config("origin", witness_keys());
        assert_eq!(reg.clock_provenance(), ClockProvenance::UninitializedEpoch);
        assert!(reg.is_epoch_uninitialized());

        let q = ttpt_question();
        let empty_info = super::inputs::retain_info_set(reg.base(), &[]).unwrap();
        let (b, c) = make_candidate_and_baseline(&reg, &q, RegistrationRule::Strict, 32.0, empty_info);
        let h0 = reg.expected_head().unwrap();
        let err = reg
            .register(
                RegistrationBatch {
                    records: vec![b.clone(), c.clone()],
                    questions: BTreeMap::from([(question_id(&q), q.clone())]),
                },
                h0,
            )
            .unwrap_err();
        assert_eq!(err.code(), REF_222);
        assert_eq!(err.exit().0, 3);
        assert_eq!(reg.expected_head().unwrap(), h0);

        // Even if an uninitialized EPOCH+receipt:None registration is appended directly to the
        // journal (simulating legacy/corrupt clock) and later receives a timely valid GitReceive
        // witness, read-time eligibility MUST exclude it with 225 rather than promoting it.
        let mut cas = CasStore::open(reg.base()).unwrap();
        let b_bytes = encode_v2(&b).unwrap();
        let c_bytes = encode_v2(&c).unwrap();
        let b_obj = cas.put_bytes(&b_bytes).unwrap();
        let c_obj = cas.put_bytes(&c_bytes).unwrap();
        let epoch_clock = TimeBounds::new(
            ForestTime::EPOCH,
            ForestTime::EPOCH,
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap();
        let rec_b = LedgerRecord {
            cell: CELL_FCST,
            epoch: h0.epoch,
            seq: h0.seq + 1,
            prev: h0.digest,
            body: b_obj.root,
            cites: Vec::new(),
            kind: RecordKind::Registration,
            author: Some(b.author.clone()),
            recorded: epoch_clock,
        };
        let dig_b = reg.append_raw_guarded(rec_b, h0).unwrap();
        let h1 = reg.expected_head().unwrap();
        assert_eq!(h1.digest, dig_b);
        let rec_c = LedgerRecord {
            cell: CELL_FCST,
            epoch: h1.epoch,
            seq: h1.seq + 1,
            prev: h1.digest,
            body: c_obj.root,
            cites: Vec::new(),
            kind: RecordKind::Registration,
            author: Some(c.author.clone()),
            recorded: epoch_clock,
        };
        reg.append_raw_guarded(rec_c, h1).unwrap();
        append_head_witness(&mut reg, ts(2025, 12, 20), WitnessKind::GitReceive, false, false);

        let report =
            batch_eligibility(&reg, &[1, 2], Some(ts(2026, 1, 1)), &InfoSetSnapshots::default())
                .unwrap();
        assert!(report.witness.is_some());
        assert!(
            matches!(report.eligibility, Eligibility::Ineligible(ref r) if r.code() == REF_225),
            "later witness must not promote uninitialized EPOCH registration: {report:?}"
        );
    }
}

#[test]
fn wp08_w8c5_clock_admission_boundaries_and_empty_manifest_retention() {
    use super::ClockProvenance;
    use fforest_verify::forecast::{
        LegacyAuthorSegment, PoolingMember, StoredSegment, check_pooling_members,
    };

    let dir = ScratchDir::new("w8c5-admit");
    let mut reg = FcstRegistry::open(&dir.0, public_real_world(), writable_options()).unwrap();
    reg.register_resolver(ttpt_resolver()).unwrap();
    reg.set_witness_config("origin", witness_keys());

    // Unreceipted Mirror or Witness clock is refused by admit_ledger_clock in Real/Shadow (218).
    for src in [TimeSource::Mirror, TimeSource::Witness] {
        let fake = TimeBounds::new(
            ts(2025, 12, 15),
            ts(2025, 12, 15),
            TimeEvidence {
                source: src,
                receipt: None,
            },
        )
        .unwrap();
        assert_eq!(reg.admit_ledger_clock(fake).unwrap_err().code(), REF_218);
    }
    // EPOCH with no receipt is refused by admit_ledger_clock and set_fixture_clock (222).
    assert_eq!(
        reg.set_fixture_clock(ForestTime::EPOCH, ForestTime::EPOCH)
            .unwrap_err()
            .code(),
        REF_222
    );

    // Receipted Mirror/Witness clock is admitted as AdmittedLedger; HostClock as FixtureOverride.
    let admitted = TimeBounds::new(
        ts(2025, 12, 10),
        ts(2025, 12, 12),
        TimeEvidence {
            source: TimeSource::Witness,
            receipt: Some(Digest32([0x99; 32])),
        },
    )
    .unwrap();
    assert_eq!(
        reg.admit_ledger_clock(admitted).unwrap(),
        ClockProvenance::AdmittedLedger
    );

    // Interval overlap across window.lo (2026-01-01): lo < window.lo <= hi MUST refuse 222.
    let q = ttpt_question();
    let unretained_empty = InputManifestDigest(super::bootchain::info_set_digest(&[]).unwrap());
    let (b, c) =
        make_candidate_and_baseline(&reg, &q, RegistrationRule::Strict, 32.0, unretained_empty);
    let h0 = reg.expected_head().unwrap();
    for (lo, hi, label) in [
        (ts(2025, 12, 31), ts(2026, 1, 1), "equal-hi"),
        (ts(2025, 12, 31), ts(2026, 1, 2), "overlap"),
        (ts(2026, 1, 2), ts(2026, 1, 3), "after"),
    ] {
        reg.set_fixture_clock(lo, hi).unwrap();
        assert_eq!(reg.clock_provenance(), ClockProvenance::FixtureOverride);
        assert_eq!(reg.ledger_clock().evidence.source, TimeSource::HostClock);
        assert_eq!(reg.ledger_clock().evidence.receipt, None);
        let err = reg
            .register(
                RegistrationBatch {
                    records: vec![b.clone(), c.clone()],
                    questions: BTreeMap::from([(question_id(&q), q.clone())]),
                },
                h0,
            )
            .unwrap_err();
        assert_eq!(err.code(), REF_222, "case {label}");
        assert_eq!(reg.expected_head().unwrap(), h0);
    }

    // Strictly before window.lo succeeds, but unretained empty info_set stays Ineligible(225)
    // even after a timely valid witness!
    reg.set_fixture_clock(ts(2025, 12, 10), ts(2025, 12, 15))
        .unwrap();
    reg.register(
        RegistrationBatch {
            records: vec![b, c],
            questions: BTreeMap::from([(question_id(&q), q.clone())]),
        },
        h0,
    )
    .unwrap();
    append_head_witness(&mut reg, ts(2025, 12, 20), WitnessKind::GitReceive, false, false);
    let before_retain =
        batch_eligibility(&reg, &[1, 2], Some(ts(2026, 1, 1)), &InfoSetSnapshots::default())
            .unwrap();
    assert!(before_retain.witness.is_some());
    assert!(
        matches!(before_retain.eligibility, Eligibility::Ineligible(ref r) if r.code() == REF_225),
        "unretained empty info_set must not be implicitly trusted: {before_retain:?}"
    );

    // Explicitly retaining [] under info/<hex>.json establishes legitimacy -> Eligible!
    let retained = super::inputs::retain_info_set(reg.base(), &[]).unwrap();
    assert_eq!(retained, unretained_empty);
    let after_retain =
        batch_eligibility(&reg, &[1, 2], Some(ts(2026, 1, 1)), &InfoSetSnapshots::default())
            .unwrap();
    assert_eq!(after_retain.eligibility, Eligibility::Eligible);

    // Procedure / legacy v1 pooling wall refuses 229.
    let v1_err = check_pooling_members(&[PoolingMember {
        record: Digest32([0x55; 32]),
        segment: StoredSegment::LegacyV1(LegacyAuthorSegment(Digest32([0x66; 32]))),
    }])
    .unwrap_err();
    assert_eq!(v1_err.code(), fforest_verify::forecast::REF_POOLED_PROCEDURES);
    assert_eq!(v1_err.exit().0, 3);
}
