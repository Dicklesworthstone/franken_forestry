//! §10.8 `BD-284` G-FCST-4 hindcast & G-FCST-5 mixed-regime E2E probe invoked by
//! `e2e/wp08_hindcast_regime.sh`.

use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use fforest_claim::claim::calibration::CalibrationFlag;
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::data_contract::{LicenceTier, OutcomeVintageRule, RowState};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, CELL_CLAIM, CalibRecordId, Digest32, ForecastId, ForecastRef,
    LaneId, MethodEditionId, PersonId, PolicyDigest, Principal, QuestionId, RegionId, ResolverId,
    RoleId, Sha256, SnapshotId, SubjectRef, TenantId, Url, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::snapshot::DocRef;
use fforest_core::time::{Days, ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource};
use fforest_core::units::{
    BasisSet, Color, DistSpec, EvidenceClass, FamilyKind, Interval, MeasUnit, MeasurandId,
    QtySpec, QuantityKind, Ratio, ValidityBox,
};
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::honesty::{
    ProspectiveCheckRow, guard_prospective, guard_regime, hindcast_evidence,
};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_verify::forecast::regime::{is_hindcast, vintage_split_id};
use fforest_verify::forecast::{
    CorrectionTag, ForecasterIdentity, RegistrationRule, SegmentKey, StudyPurpose, StudyRecord,
    TestRegime, UpdateDesign,
};
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::path::PathBuf;

fn writable_opts() -> StoreOptions {
    let evidence = Digest32::derive("BD-284/probe/storage", b"ext4-or-apfs");
    let storage_model = if cfg!(target_os = "macos") {
        StorageModel::RecordedApfsDarwinAarch64 { evidence }
    } else {
        StorageModel::RecordedExt4LinuxX86_64 { evidence }
    };
    StoreOptions {
        storage_model,
        ..StoreOptions::default()
    }
}

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("public").expect("t"),
    }
}

fn replay_world() -> WorldKind {
    WorldKind::Replay {
        as_of: AnchorRef::new(AnchorPoint::new(
            ForestTime::EPOCH,
            Anchor::new(vec![]).expect("a"),
            None,
        )),
    }
}

fn ts_days(d: i64) -> ForestTime {
    ForestTime::from_micros(d * 86_400_000_000)
}

fn bounds(lo_d: i64, hi_d: i64) -> TimeBounds {
    TimeBounds::new(
        ts_days(lo_d),
        ts_days(hi_d),
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .expect("b")
}

fn human() -> Principal {
    Principal::Human {
        person: PersonId::new("owner").expect("p"),
        role: RoleId::new("steward").expect("r"),
    }
}

fn seg() -> SegmentKey {
    let fc = ForecasterIdentity::new(
        Digest32([1; 32]),
        Digest32([2; 32]),
        Digest32([3; 32]),
        Digest32([4; 32]),
        Digest32([5; 32]),
        Digest32([6; 32]),
    );
    SegmentKey::for_forecaster(
        FamilyKind::World,
        MeasurandId::new(
            QuantityKind::Price,
            MethodEditionId::new("ttpt-v1").expect("m"),
            BasisSet::new(),
        )
        .expect("id"),
        LaneId::new("ttpt.pine_saw").expect("l"),
        RegionId::new("us-south").expect("r"),
        Days(90),
        &fc,
        CorrectionTag::Raw,
    )
}

fn study(s: &SegmentKey, regime: TestRegime, shift_days: i64) -> StudyRecord {
    StudyRecord {
        version: 1,
        lane: s.lane.clone(),
        calendar: vec![ts_days(90 + shift_days), ts_days(180 + shift_days)],
        roster: vec![
            (ts_days(90 + shift_days), QuestionId(Digest32([1; 32]))),
            (ts_days(180 + shift_days), QuestionId(Digest32([2; 32]))),
        ],
        design: UpdateDesign::QuarterMerge,
        estimand: s.estimand.clone(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(s.region.clone()),
            time: TemporalSupport::Span(Interval::new(ts_days(0), ts_days(365)).expect("iv")),
            cluster: None,
        },
        family: FamilyKind::World,
        region: s.region.clone(),
        horizon: Days(90),
        resolver: ResolverId::new("ttpt-v1").expect("res"),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(5, 1).expect("5")).expect("s")),
            weights: SlotWeights::Equal,
        },
        domain: Some(Interval::new(0.0, 100.0).expect("d")),
        regime,
        clusters: vec![("c1".into(), 2)],
        hindcast_weight: Ratio::new(1, 2).expect("half"),
        tolerances: vec![],
        power: None,
        purpose: StudyPurpose::Calibration,
    }
}

fn mk_scratch(tag: &str) -> PathBuf {
    let base = std::env::current_dir()
        .map(|d| d.join("target/wp08-tests"))
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/wp08-tests"));
    let p = base.join(format!("ff-regime-probe-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("mkdir");
    p
}

fn main() {
    let step = std::env::args().nth(1).unwrap_or_default();
    let s = seg();
    let split = vintage_split_id(
        TimeInterval::new(ts_days(0), ts_days(365)).expect("ti"),
        ts_days(-1),
        &[SnapshotId(Digest32([1; 32])), SnapshotId(Digest32([2; 32]))],
    );

    match step.as_str() {
        "replay_settle" => {
            let win = Interval::new(ts_days(100), ts_days(200)).expect("w");
            let is_h = is_hindcast(&replay_world(), RegistrationRule::Strict, win, bounds(10, 20), bounds(250, 260));
            println!("{{\"replay_is_hindcast\":{is_h},\"split_hex\":\"{}\"}}", split.0.to_hex());
        }
        "offer_as_prospective_228" => {
            let e_replay = guard_prospective(&[ProspectiveCheckRow {
                forecast_id: ForecastId(Digest32([0xAA; 32])),
                world: replay_world(),
                rule: RegistrationRule::Strict,
                window: Interval::new(ts_days(100), ts_days(200)).expect("w"),
                receipt_at: bounds(10, 20),
                outcome_available: bounds(250, 260),
            }])
            .expect_err("228");
            let e_late = guard_prospective(&[ProspectiveCheckRow {
                forecast_id: ForecastId(Digest32([0xBB; 32])),
                world: real_world(),
                rule: RegistrationRule::Availability,
                window: Interval::new(ts_days(100), ts_days(200)).expect("w"),
                receipt_at: bounds(200, 250),
                outcome_available: bounds(250, 260),
            }])
            .expect_err("228 late");
            println!(
                "{{\"code\":{},\"exit\":{},\"late_code\":{},\"nl12\":{}}}",
                e_replay.code().0,
                e_replay.exit().0,
                e_late.code().0,
                e_replay.fix_hint().contains("NL-12")
            );
        }
        "claim_hindcast_only" => {
            let scope = Digest32([0x44; 32]);
            let hev = hindcast_evidence(CalibRecordId(Digest32([0x12; 32])), scope, &s, split).expect("hev");
            let transform = Digest32::derive("BD-284/probe-claim", b"v1");
            let docs = vec![DocRef::ReferenceOnly {
                locator: Url::parse("urn:fforest:claim:bd284").expect("u"),
                sha256: Sha256([0x33; 32]),
                licence: LicenceTier::T1PublicDomain,
            }];
            let (prov, prov_spill) = ProvenanceNode::from_edges(vec![], transform, vec![], docs).expect("p").into_parts();
            let claim = Claim::new(
                ClaimDraft {
                    world: real_world(),
                    subject: SubjectRef(scope),
                    measurand: s.estimand.clone(),
                    family: MeasurandFamily::World,
                    qty: QtySpec {
                        unit: MeasUnit(0),
                        bases: s.estimand.bases.clone(),
                        scale: Some(2),
                    },
                    support: Support {
                        landbase: None,
                        space: SpatialSupport::Region(s.region.clone()),
                        time: TemporalSupport::Span(Interval::new(ts_days(365), ts_days(455)).expect("iv")),
                        cluster: None,
                    },
                    additivity: Additivity::NonAdditive { rule: None },
                    repr: Representation::Closed(DistSpec::Normal { mu: 25.0, sd: 2.0 }),
                    epistemic: EpistemicStatus::KnownKnown,
                    absence: None,
                    uu: None,
                    validity: ValidityBox::new(vec![]).expect("vb"),
                    provenance: prov,
                    provenance_spill: prov_spill,
                    confidentiality: Label::public(),
                    origin: human(),
                    forecast: Some(ForecastRef(scope)),
                    time: TemporalStamp {
                        valid: Interval::new(ts_days(365), ts_days(455)).expect("iv"),
                        collected: None,
                        available: bounds(360, 360),
                        recorded: RecordRef { cell: CELL_CLAIM, seq: 1, at: bounds(360, 360) },
                        vintage: None,
                    },
                    determinism: DeterminismClass::Exact,
                    supersedes: None,
                },
                &[],
                TransformCap::leaf(transform, EvidenceClass::ModelledUncalibrated, false),
            )
            .expect("claim");
            let facts = StateFacts {
                rows: RowState::Emitted,
                applicable: true,
                expires: None,
                landbase: None,
                source_revised: false,
                conflicted: false,
                straddles: false,
            };
            let assessed = assess(
                &claim,
                AssessAt {
                    as_of: ts_days(370),
                    anchor: Anchor::new(vec![]).expect("a"),
                    policy: PolicyDigest(Digest32([0xEE; 32])),
                },
                &[],
                &AssessEvidence { calibration: &[hev], acts: &[], facts: &facts },
            )
            .expect("assess");
            let ho = assessed.calibration().contains(&CalibrationFlag::HindcastOnly { split });
            let wt = assessed.calibration().iter().any(|f| matches!(f, CalibrationFlag::WithinTolerance(_)));
            let val = matches!(assessed.color(), Color::Validated { .. });
            println!("{{\"hindcast_only\":{ho},\"within_tolerance\":{wt},\"validated\":{val}}}");
        }
        "mixed_regime_230" | "separate_gym_ok" => {
            let dir = mk_scratch(&step);
            let mut reg = FcstRegistry::open(&dir, real_world(), writable_opts()).expect("open");
            let st_av = study(&s, TestRegime::AnytimeValid, 0);
            let h0 = reg.expected_head().expect("h0");
            let (id_av, _) = reg.commit_study(&st_av, human(), h0).expect("av");
            let st_fn = study(&s, TestRegime::FixedN, 1);
            let h1 = reg.expected_head().expect("h1");
            let (id_fn, _) = reg.commit_study(&st_fn, human(), h1).expect("fn");
            if step == "mixed_regime_230" {
                let e1 = guard_regime(&reg, id_av, TestRegime::FixedN).expect_err("230");
                let e2 = guard_regime(&reg, id_fn, TestRegime::AnytimeValid).expect_err("230b");
                println!("{{\"fixed_on_anytime\":{},\"anytime_on_fixed\":{},\"exit\":{}}}", e1.code().0, e2.code().0, e1.exit().0);
            } else {
                let ok1 = guard_regime(&reg, id_av, TestRegime::AnytimeValid).is_ok();
                let ok2 = guard_regime(&reg, id_fn, TestRegime::FixedN).is_ok();
                println!("{{\"separate_study_ok\":{}}}", ok1 && ok2);
            }
        }
        other => {
            eprintln!("unknown regime_probe step `{other}`");
            std::process::exit(2);
        }
    }
}
