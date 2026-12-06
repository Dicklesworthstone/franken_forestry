#![forbid(unsafe_code)]
//! E2E probe helper for `e2e/wp08_forecast_m0.sh` (BD-289): handles owner-only study commit,
//! fixture snapshot staging, and `FMT-BOOTCHAIN-1` positive/negative golden imports.
//! All live CLI verb steps (`register_*`, `due`, `resolve_fixture`, `ledger`) run through the
//! compiled `fforest` binary directly.

use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{
    Cadence, EvidenceMethod, OutcomeVintageRule, OutcomeProductRecord, ResolverSourceSpec, RowState,
};
use fforest_core::ids::{
    BaselineId, Digest32, InputManifestDigest, LaneId, MethodEditionId, ModelId, PersonId,
    Principal, RegionId, ReleaseId, ResolverId, RoleId, SemVer, SeriesId, SourceId,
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
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::baselines::build_persistence_dirac;
use fforest_ledger::forecast_registry::bootchain::{
    BootBody, BootImportOptions, BootLine, BootReceipt, BootRecord, FORMAT_BOOTCHAIN_INFO,
    bootreceipt_manifest, encode_boot_line, encode_info_set_file, import, line_digest,
    receipt_info_sets_digest,
};
use fforest_ledger::forecast_registry::resolve::{SnapshotOutcomeRow, SnapshotPayload};
use fforest_ledger::forecast_registry::snapshot_import::{
    LocalGitReceiveSubmitter, MIRROR_ROLE, StagedSnapshotBundle, import_snapshot,
};
use fforest_ledger::forecast_registry::verbs::{save_store_questions, save_store_resolvers};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::witness::{
    GitReceiveToken, WitnessKeyRow, WitnessKeys, WitnessKind, synthetic_keypair,
};
use fforest_verify::forecast::{
    CorrectionTag, ForecastRecordSansWorld, Question, RegistrationRule, SegmentKey, StudyPurpose,
    StudyRecord, TestRegime, UpdateDesign, encode_without_world, public_real_world, question_id,
};
use fforest_verify::scores::{
    AuctionStatus, LossSpan, PriceNorm, ScoringRule, SlotWeights, Span, StatusSet,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const WITNESS_SEED: [u8; 32] = [0x42; 32];
const COMMIT_HEX: &str = "0123456789abcdef0123456789abcdef01234567";
const REFNAME: &str = "refs/heads/bootchain";

fn t(days: i64) -> ForestTime {
    ForestTime::from_micros((1_767_225_600 + days * 86_400) * 1_000_000)
}

fn bounds(at: ForestTime, src: TimeSource) -> TimeBounds {
    TimeBounds::new(
        at,
        at,
        TimeEvidence {
            source: src,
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
        MethodEditionId::new("m0-price-v1").unwrap(),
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

fn q_ppi() -> Question {
    Question {
        source: SourceId("bls.ppi".into()),
        series: SeriesId("bls.ppi.wpu0811".into()),
        target: TimeInterval::new(t(30), t(60)).unwrap(),
    }
}

fn q_auction() -> Question {
    Question {
        source: SourceId("bc.bcts".into()),
        series: SeriesId("bc.bcts.auction".into()),
        target: TimeInterval::new(t(30), t(45)).unwrap(),
    }
}

fn q_unrostered() -> Question {
    Question {
        source: SourceId("unknown.src".into()),
        series: SeriesId("unknown.series".into()),
        target: TimeInterval::new(t(30), t(60)).unwrap(),
    }
}

fn m0_resolvers() -> Vec<ResolverSourceSpec> {
    vec![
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
        },
        ResolverSourceSpec {
            source_key: "bls.ppi".into(),
            stream_id: "bls.ppi.wpu0811".into(),
            region_domain: "us-national".into(),
            cluster_unit: "release_month".into(),
            unit_basis: "index_1982_100".into(),
            outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
            expected_lag_days: (14, 21),
            cadence: Cadence::Monthly,
            prior_rho: None,
        },
        ResolverSourceSpec {
            source_key: "bc.bcts".into(),
            stream_id: "bc.bcts.auction".into(),
            region_domain: "bc-coast".into(),
            cluster_unit: "business_area_quarter".into(),
            unit_basis: "CAD/m3".into(),
            outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
            expected_lag_days: (3, 14),
            cadence: Cadence::Monthly,
            prior_rho: None,
        },
    ]
}

fn write_keys_toml(store: &Path) -> WitnessKeys {
    let (pubkey, key_id) = synthetic_keypair(&WITNESS_SEED);
    let toml = format!(
        "[[key]]\nremote = \"origin\"\ned25519_pub = \"{}\"\nkey_id = \"{}\"\n[key.added_by]\nkind = \"Human\"\nperson = \"owner\"\nrole = \"owner\"\n",
        Digest32(pubkey).to_hex(),
        key_id.to_hex()
    );
    fs::write(store.join("witness_keys.toml"), &toml).unwrap();
    WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: "origin".into(),
        ed25519_pub: pubkey,
        key_id,
        added_by: owner(),
    }])
    .unwrap()
}

fn open_store(store: &Path) -> FcstRegistry {
    fs::create_dir_all(store).unwrap();
    let keys = write_keys_toml(store);
    let opts = StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0xee; 32]),
        },
        ..StoreOptions::default()
    };
    let mut reg = FcstRegistry::open(store, public_real_world(), opts).unwrap();
    reg.set_witness_config("origin", keys);
    reg.set_ledger_clock(bounds(t(10), TimeSource::Mirror));
    for spec in m0_resolvers() {
        reg.register_resolver(spec).unwrap();
    }
    reg
}

fn crps_rule() -> ScoringRule {
    ScoringRule::Crps {
        span: Span::Constant(LossSpan::from_ratio(Ratio::new(100, 1).unwrap()).unwrap()),
        weights: SlotWeights::Equal,
    }
}

fn auction_rule() -> ScoringRule {
    ScoringRule::AuctionOutcome {
        statuses: StatusSet::new(vec![
            AuctionStatus::AwardPriced,
            AuctionStatus::NoAward,
            AuctionStatus::Withdrawn,
        ])
        .unwrap(),
        norm: PriceNorm::UpsetRate,
        w: Ratio::new(1, 2).unwrap(),
        span: Span::Constant(LossSpan::from_ratio(Ratio::new(100, 1).unwrap()).unwrap()),
        weights: SlotWeights::Equal,
    }
}

fn make_study(lane: &str, resolver: &str, region: &str, q: &Question, scoring: ScoringRule) -> StudyRecord {
    StudyRecord {
        version: 1,
        lane: LaneId(lane.into()),
        calendar: vec![t(10), t(40)],
        roster: vec![(t(10), question_id(q))],
        design: UpdateDesign::QuarterMerge,
        estimand: measurand(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId(region.into())),
            time: TemporalSupport::Span(q.target_window()),
            cluster: None,
        },
        family: FamilyKind::World,
        region: RegionId(region.into()),
        horizon: Days(30),
        resolver: ResolverId(resolver.into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        scoring,
        domain: None,
        regime: TestRegime::AnytimeValid,
        clusters: vec![("release_epoch".into(), 1)],
        hindcast_weight: Ratio::ZERO,
        tolerances: vec![],
        power: None,
        purpose: StudyPurpose::Calibration,
    }
}

fn stage_hist_snapshot(reg: &mut FcstRegistry) -> fforest_core::ids::Sha256 {
    let blob_str = format!(
        "{{\"covers\":{{\"end\":{},\"start\":{}}}}}",
        t(0).as_micros(),
        t(-60).as_micros()
    );
    let blob = blob_str.as_bytes();
    let sha = sha256(blob);
    let snap = Snapshot::new(
        SourceId("tx.tfs.ttpt".into()),
        VintageRef {
            source: SourceId("tx.tfs.ttpt".into()),
            tag: "2026-01-hist".into(),
        },
        ReleaseId("2026-01-hist".into()),
        bounds(t(5), TimeSource::Mirror),
        sha,
        t(5),
        sha256(b"terms-v1"),
        mirror_principal(),
    )
    .unwrap();
    let snap_id = snap.id();
    let bundle = StagedSnapshotBundle {
        snapshot_bytes: snap.p8_bytes(),
        publisher_blob: blob.to_vec(),
        mirror_receipt: None,
    };
    let submitter = LocalGitReceiveSubmitter {
        seed: WITNESS_SEED,
        commit_id: COMMIT_HEX.into(),
        refname: "refs/heads/snap".into(),
        received: t(5),
    };
    let h = reg.expected_head().unwrap();
    import_snapshot(reg, &bundle, snap_id, h, &submitter).unwrap();
    sha
}

fn build_chain_dir(
    reg: &mut FcstRegistry,
    chain_dir: &Path,
    mode: &str,
) -> BTreeMap<fforest_core::ids::QuestionId, Question> {
    let _ = fs::remove_dir_all(chain_dir);
    fs::create_dir_all(chain_dir.join("info")).unwrap();
    let hist_sha = stage_hist_snapshot(reg);
    let q1 = q_ttpt();
    let q_auc = q_auction();
    let mut cas = CasStore::open(reg.base()).unwrap();
    let base_dirac = build_persistence_dirac(
        &mut cas,
        ExactQty::new(30, 0, MeasUnit(1)),
        &q1.source,
        "ttpt_hist",
    )
    .unwrap();
    let auc_dirac = build_persistence_dirac(
        &mut cas,
        ExactQty::new(1, 0, MeasUnit(1)),
        &q_auc.source,
        "bcts_upset",
    )
    .unwrap();

    let info_shas = if mode == "info_unsnapshotted" {
        vec![sha256(b"never-imported-snapshot")]
    } else {
        vec![hist_sha]
    };
    let info_bytes = encode_info_set_file(&info_shas).unwrap();
    let info_dig = Digest32::derive(FORMAT_BOOTCHAIN_INFO, &info_bytes);
    fs::write(
        chain_dir.join("info").join(format!("{}.json", info_dig.to_hex())),
        &info_bytes,
    )
    .unwrap();

    let mut lines: Vec<(Vec<u8>, Digest32, BootLine)> = Vec::new();
    let push_line = |lines: &mut Vec<(Vec<u8>, Digest32, BootLine)>, body: BootBody| -> Digest32 {
        let prev = lines.last().map_or(Digest32([0u8; 32]), |(_, d, _)| *d);
        let line = BootLine {
            seq: lines.len() as u64,
            prev,
            body,
        };
        let raw = encode_boot_line(&line).unwrap();
        let dig = line_digest(&raw);
        lines.push((raw, dig, line));
        dig
    };

    let b1 = ForecastRecordSansWorld {
        question: question_id(&q1),
        estimand: measurand(),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId("tx-east".into())),
            time: TemporalSupport::Span(q1.target_window()),
            cluster: None,
        },
        dist: Representation::Closed(base_dirac),
        info_set: InputManifestDigest(info_dig),
        rule: RegistrationRule::Strict,
        resolver: ResolverId("tx.ttpt.pine_saw".into()),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        window: q1.target_window(),
        scoring: crps_rule(),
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
    let b1_dig = push_line(
        &mut lines,
        BootBody::Forecast {
            batch: 1,
            record: BootRecord(encode_without_world(&b1).unwrap()),
        },
    );
    let mut c1 = b1.clone();
    c1.dist = Representation::Closed(DistSpec::Normal { mu: 31.5, sd: 2.0 });
    c1.author = Principal::Model {
        id: ModelId("boot".into()),
        version: SemVer { major: 1, minor: 0, patch: 0 },
    };
    c1.baselines = vec![b1_dig];
    push_line(
        &mut lines,
        BootBody::Forecast {
            batch: 1,
            record: BootRecord(encode_without_world(&c1).unwrap()),
        },
    );

    if mode == "import_golden" {
        let b2 = ForecastRecordSansWorld {
            question: question_id(&q_auc),
            estimand: measurand(),
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(RegionId("bc-coast".into())),
                time: TemporalSupport::Span(q_auc.target_window()),
                cluster: None,
            },
            dist: Representation::Closed(auc_dirac),
            info_set: InputManifestDigest(info_dig),
            rule: RegistrationRule::Availability,
            resolver: ResolverId("bc.bcts.auction".into()),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            window: q_auc.target_window(),
            scoring: auction_rule(),
            baselines: vec![],
            author: Principal::Baseline {
                id: BaselineId("persistence".into()),
            },
            segment: SegmentKey {
                family: FamilyKind::World,
                estimand: measurand(),
                lane: LaneId("bcts.auction".into()),
                region: RegionId("bc-coast".into()),
                horizon: Days(30),
                procedure: Digest32([0x66; 32]),
                correction: CorrectionTag::Raw,
            },
            lane: LaneId("bcts.auction".into()),
            status_p: Some(vec![
                (AuctionStatus::AwardPriced, Ratio::new(7, 10).unwrap()),
                (AuctionStatus::NoAward, Ratio::new(2, 10).unwrap()),
                (AuctionStatus::Withdrawn, Ratio::new(1, 10).unwrap()),
            ]),
        };
        let b2_dig = push_line(
            &mut lines,
            BootBody::Forecast {
                batch: 2,
                record: BootRecord(encode_without_world(&b2).unwrap()),
            },
        );
        let mut c2 = b2;
        c2.dist = Representation::Closed(DistSpec::Normal { mu: 1.05, sd: 0.15 });
        c2.author = Principal::Model {
            id: ModelId("boot".into()),
            version: SemVer { major: 1, minor: 0, patch: 0 },
        };
        c2.baselines = vec![b2_dig];
        push_line(
            &mut lines,
            BootBody::Forecast {
                batch: 2,
                record: BootRecord(encode_without_world(&c2).unwrap()),
            },
        );
    }

    let head_seq = (lines.len() - 1) as u64;
    let head = lines[head_seq as usize].1;
    let mut set = BTreeSet::new();
    set.insert(info_dig);
    let info_sets = receipt_info_sets_digest(&set.into_iter().collect::<Vec<_>>()).unwrap();
    let manifest = bootreceipt_manifest(head_seq, head, info_sets);
    let received = if mode == "late_receipt" { t(35) } else { t(15) };
    let mut tok_bytes =
        GitReceiveToken::sign_with_seed(&WITNESS_SEED, manifest, COMMIT_HEX, REFNAME, received)
            .unwrap()
            .encode()
            .unwrap();
    if mode == "neg_bad_token" {
        let last = tok_bytes.len() - 1;
        tok_bytes[last] ^= 0x01;
    }
    push_line(
        &mut lines,
        BootBody::Receipt(BootReceipt {
            head_seq,
            head,
            info_sets,
            witness: WitnessKind::GitReceive,
            token: tok_bytes,
            at: bounds(received, TimeSource::Witness),
        }),
    );

    match mode {
        "neg_seq_gap" => {
            lines[1].2.seq = 2;
            lines[1].0 = encode_boot_line(&lines[1].2).unwrap();
        }
        "neg_broken_prev" => {
            lines[1].2.prev = Digest32([0xaa; 32]);
            lines[1].0 = encode_boot_line(&lines[1].2).unwrap();
        }
        "neg_edited_line" => {
            if let BootBody::Forecast { batch, .. } = &mut lines[0].2.body {
                *batch = 99;
            }
            lines[0].0 = encode_boot_line(&lines[0].2).unwrap();
        }
        _ => {}
    }

    let mut out = Vec::new();
    for (raw, _, _) in &lines {
        out.extend_from_slice(raw);
        out.push(b'\n');
    }
    fs::write(chain_dir.join("chain.ndjson"), out).unwrap();

    let mut qs = BTreeMap::new();
    qs.insert(question_id(&q1), q1);
    qs.insert(question_id(&q_auc), q_auc);
    qs
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: forecast_m0_probe <step> <workdir>");
        return ExitCode::from(2);
    }
    let step = args[0].as_str();
    let work = PathBuf::from(&args[1]);
    let store = work.join("store");

    match step {
        "study_commit" => {
            let mut reg = open_store(&store);
            save_store_resolvers(&store, &m0_resolvers()).unwrap();
            let q1 = q_ttpt();
            let q2 = q_ppi();
            let q3 = q_auction();
            let mut qs = BTreeMap::new();
            for q in [&q1, &q2, &q3] {
                qs.insert(question_id(q), q.clone());
            }
            save_store_questions(&store, &qs).unwrap();

            let s1 = make_study(
                "ttpt.pine_saw",
                "tx.ttpt.pine_saw",
                "tx-east",
                &q1,
                crps_rule(),
            );
            let s2 = make_study(
                "ppi.wpu0811",
                "bls.ppi.wpu0811",
                "us-national",
                &q2,
                crps_rule(),
            );
            let s3 = make_study(
                "bcts.auction",
                "bc.bcts.auction",
                "bc-coast",
                &q3,
                auction_rule(),
            );
            let mut ids = Vec::new();
            for s in [&s1, &s2, &s3] {
                let h = reg.expected_head().unwrap();
                let (sid, _) = reg.commit_study(s, owner(), h).unwrap();
                ids.push(sid.to_value());
            }
            let out = obj([("purpose", Value::str("Calibration")), ("studies", Value::Array(ids))]);
            println!("{}", String::from_utf8_lossy(&canonical::encode(&out).unwrap()));
            ExitCode::SUCCESS
        }
        "import_golden"
        | "neg_seq_gap"
        | "neg_broken_prev"
        | "neg_edited_line"
        | "neg_bad_token"
        | "late_receipt"
        | "info_unsnapshotted" => {
            let sub_store = if step == "import_golden" {
                store.clone()
            } else {
                work.join(format!("store_{step}"))
            };
            let mut reg = open_store(&sub_store);
            let chain_dir = work.join(format!("chain_{step}"));
            let qs = build_chain_dir(&mut reg, &chain_dir, step);
            let head = reg.expected_head().unwrap();
            match import(
                &mut reg,
                &chain_dir,
                head,
                &BootImportOptions {
                    questions: Some(&qs),
                    archive: None,
                },
            ) {
                Ok(report) => {
                    let out = obj([
                        ("imported_count", Value::Int(report.imported.len() as i128)),
                        (
                            "ineligible",
                            Value::Array(
                                report
                                    .ineligible
                                    .iter()
                                    .map(|i| {
                                        obj([
                                            ("code", Value::Str(i.refusal.code().to_string())),
                                            ("exit", Value::Int(i64::from(i.refusal.exit().0) as i128)),
                                            ("seq", i.seq.to_value()),
                                        ])
                                    })
                                    .collect(),
                            ),
                        ),
                    ]);
                    println!("{}", String::from_utf8_lossy(&canonical::encode(&out).unwrap()));
                    ExitCode::SUCCESS
                }
                Err(refusal) => {
                    let out = obj([
                        ("code", Value::Str(refusal.code().to_string())),
                        ("exit", Value::Int(i64::from(refusal.exit().0) as i128)),
                    ]);
                    println!("{}", String::from_utf8_lossy(&canonical::encode(&out).unwrap()));
                    ExitCode::from(refusal.exit().0)
                }
            }
        }
        "stage_resolve_snapshot" => {
            let mut reg = open_store(&store);
            let q1 = q_ttpt();
            let payload = SnapshotPayload {
                rows: vec![SnapshotOutcomeRow {
                    series: q1.series.clone(),
                    valid: q1.target,
                    product: OutcomeProductRecord {
                        product_id: "ttpt-pine-saw".into(),
                        source_key: q1.source.as_str().into(),
                        method: EvidenceMethod::AdministrativeReport,
                        measurand: measurand(),
                        evalid: None,
                    },
                    row_state: RowState::Emitted,
                    value: Some(ExactQty::new(33, 0, MeasUnit(1))),
                    auction_status: None,
                    auction_price: None,
                    origin: mirror_principal(),
                }],
            };
            let blob = payload.p8_bytes().unwrap();
            let snap = Snapshot::new(
                q1.source.clone(),
                VintageRef {
                    source: q1.source.clone(),
                    tag: "2026-04-outcome".into(),
                },
                ReleaseId("2026-04-outcome".into()),
                bounds(t(100), TimeSource::Mirror),
                sha256(&blob),
                t(100),
                sha256(b"terms-v1"),
                mirror_principal(),
            )
            .unwrap();
            let snap_id = snap.id();
            let bundle = StagedSnapshotBundle {
                snapshot_bytes: snap.p8_bytes(),
                publisher_blob: blob,
                mirror_receipt: None,
            };
            let submitter = LocalGitReceiveSubmitter {
                seed: WITNESS_SEED,
                commit_id: COMMIT_HEX.into(),
                refname: "refs/heads/snap".into(),
                received: t(100),
            };
            let h = reg.expected_head().unwrap();
            let outcome = import_snapshot(&mut reg, &bundle, snap_id, h, &submitter).unwrap();
            let out = obj([("snapshot", outcome.snapshot.to_value())]);
            println!("{}", String::from_utf8_lossy(&canonical::encode(&out).unwrap()));
            ExitCode::SUCCESS
        }
        "print_questions" => {
            let out = obj([
                ("auction", Value::Str(String::from_utf8(q_auction().p8_bytes()).unwrap())),
                ("clock_early_us", Value::Int(t(10).as_micros() as i128)),
                ("clock_late_us", Value::Int(t(35).as_micros() as i128)),
                ("now_due_us", Value::Int(t(100).as_micros() as i128)),
                ("ppi", Value::Str(String::from_utf8(q_ppi().p8_bytes()).unwrap())),
                ("ttpt", Value::Str(String::from_utf8(q_ttpt().p8_bytes()).unwrap())),
                (
                    "unrostered",
                    Value::Str(String::from_utf8(q_unrostered().p8_bytes()).unwrap()),
                ),
            ]);
            println!("{}", String::from_utf8_lossy(&canonical::encode(&out).unwrap()));
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
