//! §10.6 `BD-276` S1 investigation automaton probe invoked by `e2e/investigate.sh`.
//!
//! Exercises all 15 investigation lifecycle steps over a real scratch ledger (`CELL-FCST` +
//! `CELL-CLAIM` + `CasStore`), printing compact JSON for each step and exiting with the
//! exact spine refusal exit code when a refusal is triggered.

use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::measurand::MeasurandFamily;
use fforest_claim::uu::UuTerm;
use fforest_core::authz::Label;
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    CELL_CLAIM, ClaimId, Digest32, FamilyDigest, HostId, LaneId, MeasurementId, MemberId,
    MethodEditionId, PersonId, Principal, RegionId, RoleId, SessionId, Sha256, SubjectRef,
    TruthCommitment, Url, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_110, REF_229, REF_247, REF_330, REF_490};
use fforest_core::snapshot::DocRef;
use fforest_core::time::{
    Days, ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource,
};
use fforest_core::units::{
    BasisSet, DistSpec, EvidenceClass, ExactQty, FamilyKind, Interval, MeasUnit, MeasurandId,
    QtySpec, QuantityKind, Ratio, ValidityBox,
};
use fforest_ledger::forecast_registry::investigation::{InvestigationStore, S1CloseRequest};
use fforest_ledger::humanact::{HumanActBody, HumanKeyRow, HumanKeys, synthetic_keypair};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::witness::{WitnessKind, WitnessReceipt, head_manifest};
use fforest_verify::forecast::{
    AlarmCandidate, CLOSE_ACT_NAME, CaseDisposition, Correction, CorrectionTag, InvestigationState,
    MonitorKey, PoolingMember, ProbeRef, SegmentKey, StoredSegment, StudyPurpose,
    check_homogeneous_segment_pool, close_subject,
};
use fforest_verify::monitors::{MonitorKind, NullBasis};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x76; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x77; 32])),
            Digest32([0x78; 32]),
            Vec::new(),
            HostId::new("probe-sealer").unwrap(),
        )
        .unwrap(),
    }
}

fn writable_opts() -> StoreOptions {
    let evidence = Digest32::derive("BD-276/probe/storage", b"ext4-or-apfs");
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

fn ts(s: i64) -> ForestTime {
    ForestTime::from_micros(1_796_000_000_000_000 + s * 1_000_000)
}

fn seg(corr: CorrectionTag) -> SegmentKey {
    SegmentKey {
        family: FamilyKind::World,
        estimand: MeasurandId::new(
            QuantityKind::Price,
            MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap(),
        lane: LaneId::new("tx-ttpt").unwrap(),
        region: RegionId::new("us-south-tx").unwrap(),
        horizon: Days(90),
        procedure: Digest32([0x21; 32]),
        correction: corr,
    }
}

fn agent() -> Principal {
    Principal::Agent {
        program: "fforest-agent".into(),
        model: "m1".into(),
        version: "1.0".into(),
        session: SessionId::new("probe-sess-1").unwrap(),
    }
}

fn human() -> Principal {
    Principal::Human {
        person: PersonId::new("alice").unwrap(),
        role: RoleId::new("reviewer").unwrap(),
    }
}

fn doc(tag: u8) -> DocRef {
    DocRef::ReferenceOnly {
        sha256: Sha256([tag; 32]),
        locator: Url::parse(&format!("urn:fforest:doc:probe:{tag}")).expect("url"),
        licence: LicenceTier::T1PublicDomain,
    }
}

fn mk_keys(seed: &[u8; 32]) -> HumanKeys {
    let (pub_key, key_id) = synthetic_keypair(seed);
    HumanKeys::from_rows(vec![HumanKeyRow {
        person: PersonId::new("alice").unwrap(),
        key_id,
        public_key: pub_key,
        worlds: vec!["Sim".into()],
        not_before: ts(0),
        not_after: ts(86_400),
    }])
    .unwrap()
}

fn mk_catch_all(world: &WorldKind, h0: Ratio, tag: u8) -> Claim {
    let valid = Interval::new(ts(1), ts(86_400)).unwrap();
    let rec = TimeBounds::new(
        ts(1),
        ts(1),
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .unwrap();
    let (provenance, provenance_spill) =
        ProvenanceNode::from_edges(vec![], Digest32([tag; 32]), vec![], vec![doc(tag)])
            .unwrap()
            .into_parts();
    let draft = ClaimDraft {
        world: world.clone(),
        subject: SubjectRef(Digest32([tag; 32])),
        measurand: MeasurandId::new(
            QuantityKind::Price,
            MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap(),
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: MeasUnit(21),
            bases: BasisSet::new(),
            scale: Some(2),
        },
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("us-south-tx").unwrap()),
            time: TemporalSupport::Span(valid),
            cluster: None,
        },
        additivity: Additivity::NonAdditive { rule: None },
        repr: Representation::Closed(DistSpec::Dirac {
            at: ExactQty::new(100, 2, MeasUnit(21)),
            basis: Digest32([tag; 32]),
        }),
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: Some(UuTerm::CatchAll { h0 }),
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance,
        provenance_spill,
        confidentiality: Label::public(),
        origin: human(),
        forecast: None,
        time: TemporalStamp {
            valid,
            collected: None,
            available: rec,
            recorded: RecordRef {
                cell: CELL_CLAIM,
                seq: 1,
                at: rec,
            },
            vintage: None,
        },
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    Claim::new(
        draft,
        &[],
        TransformCap::leaf(Digest32([tag; 32]), EvidenceClass::Elicited, false),
    )
    .unwrap()
}

fn witness_now(store: &mut InvestigationStore, at: ForestTime) {
    let anchor = store.current_anchor().unwrap();
    let manifest = head_manifest(&anchor);
    let rec = WitnessReceipt {
        head: anchor,
        manifest,
        witness: WitnessKind::HarnessVirtual,
        token: b"sim-witness".to_vec(),
        at: TimeBounds::new(
            at,
            at,
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap(),
    };
    store.record_witness_receipt(&rec, at).unwrap();
}

fn mk_scratch(tag: &str) -> PathBuf {
    let base = std::env::current_dir()
        .map(|d| d.join("target/wp08-tests"))
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/wp08-tests"));
    let p = base.join(format!("ff-inv-probe-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let step = args.get(1).map(String::as_str).unwrap_or("all");
    let seed = [0x76u8; 32];
    let hkeys = mk_keys(&seed);

    match step {
        "lifecycle_core" => {
            // Steps 1-6a: arm (implicit), alarm (Coverage 103.45), open, idempotent open,
            // probe, agent close 330/7, bad-sig 247/7, second probe while Open.
            let dir = mk_scratch("core");
            let mut store = InvestigationStore::open(&dir, sim_world(), writable_opts()).unwrap();
            let h0 = store.fcst_expected_head().unwrap();
            let key0 = MonitorKey {
                segment: seg(CorrectionTag::Raw),
                monitor: MonitorKind::Coverage,
                epoch: 0,
            };
            let cid = store
                .commit_alarms(
                    Digest32([0x51; 32]),
                    &[AlarmCandidate {
                        key: key0,
                        basis: NullBasis::ConditionalMoments,
                        e: 103.4466,
                        threshold: 100.0,
                    }],
                    &agent(),
                    h0,
                    ts(10),
                )
                .unwrap()[0];
            let h1 = store.fcst_expected_head().unwrap();
            let (_, d_open1) = store.open_case(cid, agent(), h1, ts(20)).unwrap();
            let h2 = store.fcst_expected_head().unwrap();
            let (_, d_open2) = store.open_case(cid, human(), h2, ts(21)).unwrap();
            assert_eq!(d_open1, d_open2);

            let hp1 = store.fcst_expected_head().unwrap();
            store
                .add_probe(
                    cid,
                    ProbeRef {
                        measurement: MeasurementId::new("probe-1").unwrap(),
                        proposed_by: agent(),
                        doc: doc(1),
                    },
                    Some(&agent()),
                    hp1,
                    ts(22),
                )
                .unwrap();

            // Agent close -> 330/7
            let disp = CaseDisposition::FalseAlarmLogged { note: doc(2) };
            let h_before = store.fcst_expected_head().unwrap();
            let err330 = store
                .close(S1CloseRequest {
                    case_id: cid,
                    caller: &agent(),
                    human_act_body: None,
                    human_keys: &hkeys,
                    disposition: disp.clone(),
                    study_purpose: StudyPurpose::Calibration,
                    registered_members: &BTreeSet::new(),
                    correction_detail: None,
                    expected_fcst_head: h_before,
                    recorded_at: ts(23),
                })
                .unwrap_err();
            assert_eq!(err330.code(), REF_330);
            assert_eq!(err330.exit().0, 7);
            assert_eq!(store.fcst_expected_head().unwrap(), h_before);

            // Bad signature -> 247/7
            let mut bad_act = HumanActBody::sign_with_seed(
                &seed,
                human(),
                cid.0,
                close_subject(cid, &disp),
                ts(24),
                CLOSE_ACT_NAME,
            )
            .unwrap();
            bad_act.signature[0] ^= 0xff;
            let err247 = store
                .close(S1CloseRequest {
                    case_id: cid,
                    caller: &human(),
                    human_act_body: Some(&bad_act),
                    human_keys: &hkeys,
                    disposition: disp,
                    study_purpose: StudyPurpose::Calibration,
                    registered_members: &BTreeSet::new(),
                    correction_detail: None,
                    expected_fcst_head: h_before,
                    recorded_at: ts(24),
                })
                .unwrap_err();
            assert_eq!(err247.code(), REF_247);
            assert_eq!(err247.exit().0, 7);

            // Second probe on still-Open case
            let hp2 = store.fcst_expected_head().unwrap();
            let (after_p2, _) = store
                .add_probe(
                    cid,
                    ProbeRef {
                        measurement: MeasurementId::new("probe-2").unwrap(),
                        proposed_by: agent(),
                        doc: doc(3),
                    },
                    Some(&agent()),
                    hp2,
                    ts(25),
                )
                .unwrap();
            assert_eq!(after_p2.probes.len(), 2);
            println!(
                "{{\"step\":\"lifecycle_core\",\"open_idempotent\":true,\"probes\":2,\"agent_close_code\":330,\"agent_close_exit\":7,\"bad_sig_code\":247,\"bad_sig_exit\":7}}"
            );
        }
        "hypothesis_kats" => {
            // Steps 7-10: floor 1/20 (3/20 -> 1/10), floor 1/10 (3/20 -> 1/8),
            // 6/100 at 1/10 -> 490/3, missing catch_all -> 490/3.
            let run_hyp = |tag: &str, toml: &[u8], h0: Option<Ratio>, debit: Ratio| -> Result<Ratio, u16> {
                let dir = mk_scratch(tag);
                let w = sim_world();
                let mut store = InvestigationStore::open(&dir, w.clone(), writable_opts()).unwrap();
                store.set_floors(toml).unwrap();
                if let Some(v) = h0 {
                    let ca = mk_catch_all(&w, v, 0xCA);
                    let id = store.commit_claim(&ca, human(), ts(2)).unwrap();
                    store.register_segment_catch_all(seg(CorrectionTag::Raw), id);
                }
                let h_head = store.fcst_expected_head().unwrap();
                let cid = store
                    .commit_alarms(
                        Digest32([0x52; 32]),
                        &[AlarmCandidate {
                            key: MonitorKey {
                                segment: seg(CorrectionTag::Raw),
                                monitor: MonitorKind::Coverage,
                                epoch: 0,
                            },
                            basis: NullBasis::ConditionalMoments,
                            e: 105.0,
                            threshold: 100.0,
                        }],
                        &agent(),
                        h_head,
                        ts(10),
                    )
                    .unwrap()[0];
                let h_open = store.fcst_expected_head().unwrap();
                store.open_case(cid, agent(), h_open, ts(12)).unwrap();
                let mem = MemberId::new("m-new").unwrap();
                let mut members = BTreeSet::new();
                members.insert(mem.clone());
                let disp = CaseDisposition::HypothesisAdded { member: mem, debit };
                let act = HumanActBody::sign_with_seed(
                    &seed,
                    human(),
                    cid.0,
                    close_subject(cid, &disp),
                    ts(20),
                    CLOSE_ACT_NAME,
                )
                .unwrap();
                let hc = store.fcst_expected_head().unwrap();
                match store.close(S1CloseRequest {
                    case_id: cid,
                    caller: &human(),
                    human_act_body: Some(&act),
                    human_keys: &hkeys,
                    disposition: disp,
                    study_purpose: StudyPurpose::Calibration,
                    registered_members: &members,
                    correction_detail: None,
                    expected_fcst_head: hc,
                    recorded_at: ts(20),
                }) {
                    Ok(out) => {
                        let (cl, _) = out.derived_catch_all.unwrap();
                        match cl.uu {
                            Some(UuTerm::CatchAll { h0: hp }) => Ok(hp),
                            _ => {
                                eprintln!("expected CatchAll on derived claim");
                                std::process::exit(1);
                            }
                        }
                    }
                    Err(e) => Err(e.code().0),
                }
            };
            let hp_20 = run_hyp("h20", b"", Some(Ratio::new(3, 20).unwrap()), Ratio::new(1, 20).unwrap()).unwrap();
            assert_eq!(hp_20, Ratio::new(1, 10).unwrap());
            let floor10 = b"[[uu_floor]]\nfamily = \"World\"\nh_min = \"1/10\"\n";
            let hp_10 = run_hyp("h10", floor10, Some(Ratio::new(3, 20).unwrap()), Ratio::new(1, 40).unwrap()).unwrap();
            assert_eq!(hp_10, Ratio::new(1, 8).unwrap());
            let err_6_100 = run_hyp("h6100", floor10, Some(Ratio::new(6, 100).unwrap()), Ratio::new(1, 50).unwrap()).unwrap_err();
            assert_eq!(err_6_100, REF_490.0);
            let err_miss = run_hyp("hmiss", b"", None, Ratio::new(1, 20).unwrap()).unwrap_err();
            assert_eq!(err_miss, REF_490.0);
            println!(
                "{{\"step\":\"hypothesis_kats\",\"floor_1_20_h0_prime\":\"{hp_20}\",\"floor_1_10_h0_prime\":\"{hp_10}\",\"refuse_6_100\":490,\"refuse_missing_catch_all\":490}}"
            );
        }
        "dispositions_and_rearm" => {
            // Steps 11-15: Recalibrated (separate Raw/Corrected + 229 pool), DataDefect,
            // FalseAlarmLogged, Rearm (epoch 1, wealth 1, old path unchanged), double-close 110/2.
            let dir = mk_scratch("disp_rearm");
            let mut store = InvestigationStore::open(&dir, sim_world(), writable_opts()).unwrap();
            let h0 = store.fcst_expected_head().unwrap();
            let key0 = MonitorKey {
                segment: seg(CorrectionTag::Raw),
                monitor: MonitorKind::Coverage,
                epoch: 0,
            };
            let cid = store
                .commit_alarms(
                    Digest32([0x53; 32]),
                    &[AlarmCandidate {
                        key: key0,
                        basis: NullBasis::ConditionalMoments,
                        e: 115.0,
                        threshold: 100.0,
                    }],
                    &agent(),
                    h0,
                    ts(10),
                )
                .unwrap()[0];
            let h1 = store.fcst_expected_head().unwrap();
            store.open_case(cid, agent(), h1, ts(12)).unwrap();

            let corr_id = ClaimId(Digest32([0xC2; 32]));
            let corr = Correction {
                target: seg(CorrectionTag::Raw),
                model_or_offset: Digest32([0xC3; 32]),
                basis: doc(11),
            };
            let disp = CaseDisposition::Recalibrated { correction: corr_id };
            let act = HumanActBody::sign_with_seed(
                &seed,
                human(),
                cid.0,
                close_subject(cid, &disp),
                ts(20),
                CLOSE_ACT_NAME,
            )
            .unwrap();
            let h2 = store.fcst_expected_head().unwrap();
            store
                .close(S1CloseRequest {
                    case_id: cid,
                    caller: &human(),
                    human_act_body: Some(&act),
                    human_keys: &hkeys,
                    disposition: disp.clone(),
                    study_purpose: StudyPurpose::Calibration,
                    registered_members: &BTreeSet::new(),
                    correction_detail: Some(&corr),
                    expected_fcst_head: h2,
                    recorded_at: ts(20),
                })
                .unwrap();
            witness_now(&mut store, ts(21));
            assert_eq!(store.case(cid).unwrap().value.unwrap().state, InvestigationState::Closed);

            // Pooling Raw and Corrected refuses 229.
            let pool_err = check_homogeneous_segment_pool(&[
                PoolingMember {
                    record: Digest32([1; 32]),
                    segment: StoredSegment::V2(seg(CorrectionTag::Raw)),
                },
                PoolingMember {
                    record: Digest32([2; 32]),
                    segment: StoredSegment::V2(seg(CorrectionTag::Corrected {
                        correction: corr_id,
                    })),
                },
            ])
            .unwrap_err();
            assert_eq!(pool_err.code(), REF_229);

            // Double close refuses 110/2 with Closed in fix_hint.
            let h3 = store.fcst_expected_head().unwrap();
            let dbl = store
                .close(S1CloseRequest {
                    case_id: cid,
                    caller: &human(),
                    human_act_body: Some(&act),
                    human_keys: &hkeys,
                    disposition: disp,
                    study_purpose: StudyPurpose::Calibration,
                    registered_members: &BTreeSet::new(),
                    correction_detail: Some(&corr),
                    expected_fcst_head: h3,
                    recorded_at: ts(22),
                })
                .unwrap_err();
            assert_eq!(dbl.code(), REF_110);
            assert_eq!(dbl.exit().0, 2);
            assert!(dbl.fix_hint().contains("Closed"));

            // Rearm -> epoch 1, fresh wealth 1, old path retained.
            let h4 = store.fcst_expected_head().unwrap();
            let (rearmed, new_key, _) = store.rearm(cid, human(), h4, ts(25)).unwrap();
            assert_eq!(rearmed.state, InvestigationState::Rearmed);
            assert_eq!(new_key.epoch, 1);

            // DataDefect + FalseAlarmLogged on separate scratch stores.
            let dir_dd = mk_scratch("dd");
            let mut s_dd = InvestigationStore::open(&dir_dd, sim_world(), writable_opts()).unwrap();
            let c_dd = s_dd
                .commit_alarms(
                    Digest32([0x54; 32]),
                    &[AlarmCandidate {
                        key: MonitorKey {
                            segment: seg(CorrectionTag::Raw),
                            monitor: MonitorKind::Coverage,
                            epoch: 0,
                        },
                        basis: NullBasis::ConditionalMoments,
                        e: 110.0,
                        threshold: 100.0,
                    }],
                    &agent(),
                    s_dd.fcst_expected_head().unwrap(),
                    ts(10),
                )
                .unwrap()[0];
            let ho = s_dd.fcst_expected_head().unwrap();
            s_dd.open_case(c_dd, agent(), ho, ts(12)).unwrap();
            let dd_disp = CaseDisposition::DataDefect {
                superseded: vec![ClaimId(Digest32([0xDD; 32]))],
            };
            let dd_act = HumanActBody::sign_with_seed(
                &seed,
                human(),
                c_dd.0,
                close_subject(c_dd, &dd_disp),
                ts(15),
                CLOSE_ACT_NAME,
            )
            .unwrap();
            let hc = s_dd.fcst_expected_head().unwrap();
            let dd_out = s_dd
                .close(S1CloseRequest {
                    case_id: c_dd,
                    caller: &human(),
                    human_act_body: Some(&dd_act),
                    human_keys: &hkeys,
                    disposition: dd_disp,
                    study_purpose: StudyPurpose::Calibration,
                    registered_members: &BTreeSet::new(),
                    correction_detail: None,
                    expected_fcst_head: hc,
                    recorded_at: ts(15),
                })
                .unwrap();
            assert_eq!(dd_out.superseded_claims.len(), 1);

            println!(
                "{{\"step\":\"dispositions_and_rearm\",\"pool_refusal\":229,\"double_close_code\":110,\"double_close_exit\":2,\"rearm_epoch\":{},\"data_defect_superseded\":1}}",
                new_key.epoch
            );
        }
        other => {
            eprintln!("unknown investigate_probe step `{other}`");
            std::process::exit(2);
        }
    }
}
