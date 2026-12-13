#![forbid(unsafe_code)]
//! BD-282 E2E probe (`e2e/wp08_witness_eligibility.sh`): exercises INV-FCST-6 witness gate
//! eligibility (`Eligible`, `Exempt`, `Ineligible` / `FFOREST-REF-225` exit 3 across all legs).

use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::data_contract::{
    Cadence, EvidenceMethod, OutcomeProductRecord, OutcomeVintageRule, ResolverSourceSpec, RowState,
};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, BaselineId, CELL_FCST, Digest32, FamilyDigest, HostId,
    InputManifestDigest, LaneId, MethodEditionId, PersonId, Principal, RegionId, ReleaseId,
    ResolverId, RoleId, SeriesId, SnapshotId, SourceId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{
    CivilDate, Days, ForestTime, TimeBounds, TimeEvidence, TimeInterval, TimeSource, VintageRef,
};
use fforest_core::units::{
    BasisSet, DistSpec, ExactQty, FamilyKind, MeasUnit, MeasurandId, QuantityKind, Ratio,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::forecast_registry::eligibility::{
    Eligibility, InfoSetSnapshots, batch_eligibility,
};
use fforest_ledger::forecast_registry::inputs::retain_info_set;
use fforest_ledger::forecast_registry::resolve::{SnapshotOutcomeRow, SnapshotPayload, resolve};
use fforest_ledger::forecast_registry::snapshot_import::{
    StagedSnapshotBundle, WitnessOutage, import_snapshot,
};
use fforest_ledger::forecast_registry::{FcstRegistry, RegistrationBatch};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_ledger::witness::{
    GitReceiveToken, WitnessKeyRow, WitnessKeys, WitnessKind, WitnessReceipt,
    encode as encode_witness, head_manifest, synthetic_keypair,
};
use fforest_verify::forecast::{
    CorrectionTag, ForecastRecord, ForecasterIdentity, Question, RegistrationRule, SegmentKey,
    public_real_world, question_id,
};
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::collections::BTreeMap;
use std::path::Path;

const EXT4_EVIDENCE: Digest32 = Digest32([0xE4; 32]);
const WITNESS_SEED: [u8; 32] = [0x42; 32];
const COMMIT_HEX: &str = "0c02079000000000000000000000000000000000";

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn ts(y: i32, m: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(y, m, day).unwrap(), 0).unwrap()
}

fn bounds(t: ForestTime, source: TimeSource) -> TimeBounds {
    TimeBounds::new(
        t,
        t,
        TimeEvidence {
            source,
            receipt: None,
        },
    )
    .unwrap()
}

fn human_mirror() -> Principal {
    Principal::Human {
        person: PersonId("mirror-ops".into()),
        role: RoleId("fforest-mirror".into()),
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

fn open_reg(dir: &Path, world: WorldKind) -> FcstRegistry {
    std::fs::create_dir(dir).expect("use a fresh scratch directory");
    let opts = StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: EXT4_EVIDENCE,
        },
        ..StoreOptions::default()
    };
    let mut reg = FcstRegistry::open(dir, world, opts).unwrap();
    reg.set_witness_config("origin", witness_keys());
    reg.set_ledger_clock(bounds(ts(2025, 12, 1), TimeSource::HostClock));
    reg.register_resolver(ResolverSourceSpec {
        source_key: "tx.tfs.ttpt".into(),
        stream_id: "tx.ttpt.pine_saw".into(),
        region_domain: "tx-east".into(),
        cluster_unit: "release_epoch".into(),
        unit_basis: "USD/green_short_ton".into(),
        outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
        expected_lag_days: (46, 72),
        cadence: Cadence::Bimonthly,
        prior_rho: None,
    })
    .unwrap();
    reg
}

fn sample_q() -> Question {
    Question {
        source: SourceId("tx.tfs.ttpt".into()),
        series: SeriesId("pine-saw-east".into()),
        target: TimeInterval::new(ts(2026, 1, 1), ts(2026, 3, 1)).unwrap(),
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

fn register_one(
    reg: &mut FcstRegistry,
    q: &Question,
    world: WorldKind,
    info_set: InputManifestDigest,
) {
    let m = sample_measurand();
    let fi = ForecasterIdentity::new(d(1), d(2), d(3), d(4), d(5), d(6));
    let rec = ForecastRecord {
        question: question_id(q),
        estimand: m.clone(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("tx-east").unwrap()),
            time: TemporalSupport::Span(q.target_window()),
            cluster: None,
        },
        dist: Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 4.0 }),
        info_set,
        rule: RegistrationRule::Availability,
        resolver: ResolverId("tx.ttpt.pine_saw".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        window: q.target_window(),
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(20, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        },
        baselines: vec![],
        author: Principal::Baseline {
            id: BaselineId::new("persistence").unwrap(),
        },
        segment: SegmentKey::for_forecaster(
            FamilyKind::World,
            m,
            LaneId::new("tx.ttpt.pine_saw").unwrap(),
            RegionId::new("tx-east").unwrap(),
            Days(60),
            &fi,
            CorrectionTag::Raw,
        ),
        world,
        lane: LaneId::new("tx.ttpt.pine_saw").unwrap(),
        status_p: None,
    };
    let mut questions = BTreeMap::new();
    questions.insert(question_id(q), q.clone());
    let h = reg.expected_head().unwrap();
    reg.register(
        RegistrationBatch {
            records: vec![rec],
            questions,
        },
        h,
    )
    .unwrap();
}

fn append_witness(reg: &mut FcstRegistry, at: ForestTime, tamper_manifest: bool, seed: &[u8; 32]) {
    let h = reg.expected_head().unwrap();
    let anchor = Anchor::new(vec![(CELL_FCST, h.seq, h.digest)]).unwrap();
    let mut manifest = head_manifest(&anchor);
    if tamper_manifest {
        manifest.0[0] ^= 0xFF;
    }
    let tok =
        GitReceiveToken::sign_with_seed(seed, manifest, COMMIT_HEX, "refs/heads/witness-fcst", at)
            .unwrap();
    let receipt = WitnessReceipt {
        head: anchor,
        manifest,
        witness: WitnessKind::GitReceive,
        token: tok.encode().unwrap(),
        at: bounds(at, TimeSource::Witness),
    };
    let mut cas = CasStore::open(reg.base()).unwrap();
    let obj = cas.put_bytes(&encode_witness(&receipt).unwrap()).unwrap();
    reg.append_raw_guarded(
        LedgerRecord {
            cell: CELL_FCST,
            epoch: 1,
            seq: h.seq + 1,
            prev: h.digest,
            body: obj.root,
            cites: vec![],
            kind: RecordKind::Witness,
            author: None,
            recorded: bounds(at, TimeSource::HostClock),
        },
        h,
    )
    .unwrap();
}

fn payload(q: &Question, release: &str) -> Vec<u8> {
    SnapshotPayload {
        rows: vec![SnapshotOutcomeRow {
            series: q.series.clone(),
            valid: q.target,
            product: OutcomeProductRecord {
                product_id: format!("ttpt-{release}"),
                source_key: "tx.tfs.ttpt".into(),
                method: EvidenceMethod::AdministrativeReport,
                measurand: sample_measurand(),
                evalid: None,
            },
            row_state: RowState::Emitted,
            value: Some(ExactQty {
                mantissa: 33,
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
}

fn import_snap(
    reg: &mut FcstRegistry,
    source: &str,
    release: &str,
    published: ForestTime,
    blob: &[u8],
) -> SnapshotId {
    let src = SourceId(source.into());
    let snap = Snapshot::new(
        src.clone(),
        VintageRef {
            source: src,
            tag: format!("{release}-v1"),
        },
        ReleaseId(release.into()),
        bounds(published, TimeSource::Publisher),
        sha256(blob),
        published,
        sha256(b"terms-v1"),
        human_mirror(),
    )
    .unwrap();
    let sid = snap.id();
    let h = reg.expected_head().unwrap();
    import_snapshot(
        reg,
        &StagedSnapshotBundle {
            snapshot_bytes: snap.p8_bytes(),
            publisher_blob: blob.to_vec(),
            mirror_receipt: None,
        },
        sid,
        h,
        &WitnessOutage,
    )
    .unwrap();
    sid
}

fn info_map(info_set: InputManifestDigest, snaps: Vec<SnapshotId>) -> InfoSetSnapshots {
    let mut snapshots_by_info_set = BTreeMap::new();
    snapshots_by_info_set.insert(info_set, snaps);
    InfoSetSnapshots {
        snapshots_by_info_set,
        boot_receipts: BTreeMap::new(),
    }
}

fn run_check(
    reg: &FcstRegistry,
    rec_seq: u64,
    earliest_outcome: Option<ForestTime>,
    info_sets: &InfoSetSnapshots,
) -> ! {
    let head = reg.expected_head().unwrap();
    let rep = batch_eligibility(reg, &[rec_seq], earliest_outcome, info_sets).unwrap();
    assert_eq!(reg.expected_head().unwrap(), head);
    match rep.eligibility {
        Eligibility::Eligible => {
            println!("eligible={}", rep.witness.unwrap().0.to_hex());
            std::process::exit(0);
        }
        Eligibility::Exempt => {
            println!("exempt=sim");
            std::process::exit(0);
        }
        Eligibility::Ineligible(refusal) => {
            eprintln!("{} {}", refusal.code(), refusal.where_().as_str());
            std::process::exit(i32::from(refusal.exit().0));
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: witness_eligibility_probe <step> <scratch_dir>");
        std::process::exit(2);
    }
    let step = args[1].as_str();
    let dir = Path::new(&args[2]).join(step);
    let q = sample_q();

    let world = match step {
        "replay_batch" => WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ts(2025, 12, 1),
                Anchor::new(vec![]).unwrap(),
                None,
            )),
        },
        "sim_exempt" => WorldKind::Sim {
            world: WorldId(d(0x32)),
            truth: TruthCommitment::new(
                FamilyDigest(d(0x41)),
                d(0x42),
                vec![],
                HostId::new("sim-sealer").unwrap(),
            )
            .unwrap(),
        },
        "eligible"
        | "late_receipt"
        | "manifest_mismatch"
        | "outage"
        | "overlap"
        | "input_after_cut"
        | "eval_outcome_info_set"
        | "corrected_receipt"
        | "backfill" => public_real_world(),
        _ => {
            eprintln!("unknown step: {step}");
            std::process::exit(2);
        }
    };
    let mut reg = open_reg(&dir, world.clone());
    if step == "sim_exempt" {
        let info = retain_info_set(reg.base(), &[]).unwrap();
        register_one(&mut reg, &q, world, info);
        run_check(
            &reg,
            reg.expected_head().unwrap().seq,
            Some(ts(2026, 4, 15)),
            &InfoSetSnapshots::default(),
        );
    }

    // A real input covers an earlier period. The leak case republishes
    // identical outcome bytes under a separate archive snapshot identity.
    let leak = step == "eval_outcome_info_set";
    let mut prior = q.clone();
    prior.target = TimeInterval::new(ts(2025, 9, 1), ts(2025, 11, 1)).unwrap();
    let input_source = if leak {
        let mut spec = reg.resolver_by_stream("tx.ttpt.pine_saw").unwrap().clone();
        spec.source_key = "archive.ttpt".into();
        spec.stream_id = "archive.ttpt".into();
        reg.register_resolver(spec).unwrap();
        "archive.ttpt"
    } else {
        q.source.as_str()
    };
    let blob = payload(if leak { &q } else { &prior }, "IN-2025");
    let info = retain_info_set(reg.base(), &[sha256(&blob)]).unwrap();
    let import =
        |reg: &mut FcstRegistry| import_snap(reg, input_source, "IN-2025", ts(2025, 11, 15), &blob);
    let before = (step != "input_after_cut").then(|| import(&mut reg));
    register_one(&mut reg, &q, world, info);
    let seq = reg.expected_head().unwrap().seq;
    let input = before.unwrap_or_else(|| import(&mut reg));
    let availability = ts(2026, 4, 15);
    let normal = ts(2025, 12, 2);
    match step {
        "outage" => {}
        "late_receipt" => append_witness(&mut reg, ts(2026, 4, 20), false, &WITNESS_SEED),
        "overlap" => append_witness(&mut reg, availability, false, &WITNESS_SEED),
        "manifest_mismatch" => append_witness(&mut reg, normal, true, &WITNESS_SEED),
        "corrected_receipt" => {
            // The first receipt is signed by a key outside the registry.
            append_witness(&mut reg, normal, false, &[0x77; 32]);
            append_witness(&mut reg, ts(2025, 12, 3), false, &WITNESS_SEED);
        }
        _ => append_witness(&mut reg, normal, false, &WITNESS_SEED),
    }
    if leak {
        let outcome = import_snap(&mut reg, q.source.as_str(), "OUT-LEAK", availability, &blob);
        assert_ne!(input, outcome);
        let head = reg.expected_head().unwrap();
        assert_eq!(
            resolve(&mut reg, &q, head).unwrap().scored.snapshot,
            outcome
        );
    } else if step == "backfill" {
        import_snap(
            &mut reg,
            q.source.as_str(),
            "EARLY",
            normal,
            &payload(&q, "EARLY"),
        );
    }
    run_check(&reg, seq, Some(availability), &info_map(info, vec![input]));
}
