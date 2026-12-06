#![forbid(unsafe_code)]
//! BD-278 E2E probe (`e2e/wp08_register_rules.sh`): exercises ADR-FCST-02 `Strict` vs
//! `Availability` registration rules, `FFOREST-REF-222`, and frozen `rule_wording` golden.

use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::data_contract::{Cadence, OutcomeVintageRule, ResolverSourceSpec};
use fforest_core::ids::{
    BaselineId, Digest32, InputManifestDigest, LaneId, MethodEditionId, PersonId, Principal,
    RegionId, ReleaseId, ResolverId, RoleId, SeriesId, SourceId,
};
use fforest_core::refusal::Refusal;
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{
    CivilDate, Days, ForestTime, TimeBounds, TimeEvidence, TimeInterval, TimeSource, VintageRef,
};
use fforest_core::units::{BasisSet, DistSpec, FamilyKind, MeasurandId, QuantityKind, Ratio};
use fforest_ledger::forecast_registry::snapshot_import::{
    StagedSnapshotBundle, WitnessOutage, import_snapshot,
};
use fforest_ledger::forecast_registry::{FcstRegistry, RegistrationBatch};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_verify::forecast::{
    CorrectionTag, ForecastRecord, ForecasterIdentity, Question, RegistrationRule, SegmentKey,
    public_real_world, question_id, rule_wording,
};
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::collections::BTreeMap;
use std::path::Path;

const EXT4_EVIDENCE: Digest32 = Digest32([0xE4; 32]);

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn ts(y: i32, m: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(y, m, day).unwrap(), 0).unwrap()
}

fn bounds(lo: ForestTime, hi: ForestTime, source: TimeSource) -> TimeBounds {
    TimeBounds::new(lo, hi, TimeEvidence { source, receipt: None }).unwrap()
}

fn open_reg(dir: &Path, clock: TimeBounds) -> FcstRegistry {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let opts = StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: EXT4_EVIDENCE,
        },
        ..StoreOptions::default()
    };
    let mut reg = FcstRegistry::open(dir, public_real_world(), opts).unwrap();
    reg.set_ledger_clock(clock);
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

fn make_rec(q: &Question, rule: RegistrationRule) -> ForecastRecord {
    let m = MeasurandId::new(
        QuantityKind::Price,
        MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
        BasisSet::new(),
    )
    .unwrap();
    let fi = ForecasterIdentity::new(d(1), d(2), d(3), d(4), d(5), d(6));
    ForecastRecord {
        question: question_id(q),
        estimand: m.clone(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("tx-east").unwrap()),
            time: TemporalSupport::Span(q.target_window()),
            cluster: None,
        },
        dist: Representation::Closed(DistSpec::Normal { mu: 32.0, sd: 4.0 }),
        info_set: InputManifestDigest(d(0x22)),
        rule,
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
        world: public_real_world(),
        lane: LaneId::new("tx.ttpt.pine_saw").unwrap(),
        status_p: None,
    }
}

fn import_pub(reg: &mut FcstRegistry, pub_bounds: TimeBounds) {
    let blob = b"{\"rows\":[]}".to_vec();
    let src = SourceId("tx.tfs.ttpt".into());
    let snap = Snapshot::new(
        src.clone(),
        VintageRef {
            source: src,
            tag: "2026-01-v1".into(),
        },
        ReleaseId("2026-01".into()),
        pub_bounds,
        sha256(&blob),
        pub_bounds.lo,
        sha256(b"terms-v1"),
        Principal::Human {
            person: PersonId("mirror-ops".into()),
            role: RoleId("fforest-mirror".into()),
        },
    )
    .unwrap();
    let sid = snap.id();
    let h = reg.expected_head().unwrap();
    import_snapshot(
        reg,
        &StagedSnapshotBundle {
            snapshot_bytes: snap.p8_bytes(),
            publisher_blob: blob,
            mirror_receipt: None,
        },
        sid,
        h,
        &WitnessOutage,
    )
    .unwrap();
}

fn exit_refusal(r: Refusal) -> ! {
    eprintln!("{}: {:?}", r.code(), r.where_());
    std::process::exit(i32::from(r.exit().0));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: register_rules_probe <step> <scratch_dir>");
        std::process::exit(2);
    }
    let step = args[1].as_str();
    let dir = Path::new(&args[2]).join(step);
    let q = sample_q();

    match step {
        "strict_ok" => {
            let mut reg = open_reg(&dir, bounds(ts(2025, 12, 15), ts(2025, 12, 15), TimeSource::HostClock));
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q.clone());
            let h = reg.expected_head().unwrap();
            let ids = reg
                .register(
                    RegistrationBatch {
                        records: vec![make_rec(&q, RegistrationRule::Strict)],
                        questions,
                    },
                    h,
                )
                .unwrap();
            println!("strict_ok={}", ids[0].0.to_hex());
        }
        "availability_ok" => {
            let mut reg = open_reg(&dir, bounds(ts(2026, 2, 10), ts(2026, 2, 10), TimeSource::HostClock));
            import_pub(&mut reg, bounds(ts(2026, 4, 15), ts(2026, 4, 15), TimeSource::Publisher));
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q.clone());
            let h = reg.expected_head().unwrap();
            let ids = reg
                .register(
                    RegistrationBatch {
                        records: vec![make_rec(&q, RegistrationRule::Availability)],
                        questions,
                    },
                    h,
                )
                .unwrap();
            println!("availability_ok={}", ids[0].0.to_hex());
        }
        "after_publication" => {
            let mut reg = open_reg(&dir, bounds(ts(2026, 4, 20), ts(2026, 4, 20), TimeSource::HostClock));
            import_pub(&mut reg, bounds(ts(2026, 4, 15), ts(2026, 4, 15), TimeSource::Publisher));
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q.clone());
            let h = reg.expected_head().unwrap();
            match reg.register(
                RegistrationBatch {
                    records: vec![make_rec(&q, RegistrationRule::Availability)],
                    questions,
                },
                h,
            ) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "strict_after_valid" => {
            let mut reg = open_reg(&dir, bounds(ts(2026, 1, 10), ts(2026, 1, 10), TimeSource::HostClock));
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q.clone());
            let h = reg.expected_head().unwrap();
            match reg.register(
                RegistrationBatch {
                    records: vec![make_rec(&q, RegistrationRule::Strict)],
                    questions,
                },
                h,
            ) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "overlap" => {
            let mut reg = open_reg(&dir, bounds(ts(2026, 4, 10), ts(2026, 4, 20), TimeSource::HostClock));
            import_pub(&mut reg, bounds(ts(2026, 4, 15), ts(2026, 4, 25), TimeSource::Publisher));
            let mut questions = BTreeMap::new();
            questions.insert(question_id(&q), q.clone());
            let h = reg.expected_head().unwrap();
            match reg.register(
                RegistrationBatch {
                    records: vec![make_rec(&q, RegistrationRule::Availability)],
                    questions,
                },
                h,
            ) {
                Ok(_) => std::process::exit(1),
                Err(r) => exit_refusal(r),
            }
        }
        "wording" => {
            let golden =
                include_str!("../../fforest-verify/tests/golden/wording/registration_rules.txt");
            let valid = q.target_window();
            let before = bounds(ts(2025, 12, 15), ts(2025, 12, 15), TimeSource::Witness);
            let at = bounds(ts(2026, 1, 1), ts(2026, 1, 1), TimeSource::Witness);
            let after = bounds(ts(2026, 2, 1), ts(2026, 2, 1), TimeSource::Witness);
            let rendered = format!(
                "strict={}\navailability_before_valid={}\navailability_at_valid={}\navailability_after_valid={}\n",
                rule_wording(RegistrationRule::Strict, valid, before),
                rule_wording(RegistrationRule::Availability, valid, before),
                rule_wording(RegistrationRule::Availability, valid, at),
                rule_wording(RegistrationRule::Availability, valid, after),
            );
            assert_eq!(rendered, golden);
            println!("wording=golden_equal");
        }
        other => {
            eprintln!("unknown step: {other}");
            std::process::exit(2);
        }
    }
}
