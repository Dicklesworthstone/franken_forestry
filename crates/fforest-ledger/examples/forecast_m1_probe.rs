//! §10.9 `BD-770` + `BD-285` M1 forecast verbs E2E probe invoked by `e2e/wp08_forecast_m1.sh`.

use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_claim::uu::UuTerm;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::{LicenceTier, OutcomeVintageRule};
use fforest_core::ids::{
    CELL_CLAIM, ClaimId, Digest32, FamilyDigest, ForecastId, HostId, LaneId, MemberId,
    MethodEditionId, PersonId, Principal, QuestionId, RegionId, ResolverId, RoleId, SessionId,
    Sha256, SnapshotId, SubjectRef, TruthCommitment, Url, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::snapshot::DocRef;
use fforest_core::time::{Days, ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{
    BasisSet, DistSpec, EvidenceClass, ExactQty, FamilyKind, Interval, MeasUnit, MeasurandId,
    QtySpec, QuantityKind, Ratio, ValidityBox,
};
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::investigation::InvestigationStore;
use fforest_ledger::forecast_registry::m1_verbs::{
    CaseLookup, InvestigateCloseMode, InvestigateCloseRequest, InvestigateOpenRequest,
    InvestigateShowRequest, LaneDiagnostics, LanesRequest, MonitorShowRequest, ScoreRequest,
    investigate_close, investigate_close_plan_digest, investigate_open, investigate_show, lanes,
    monitor_show, score,
};
use fforest_ledger::forecast_registry::settle::{ScoreMode, commit_settlement};
use fforest_ledger::humanact::{HumanActBody, HumanKeyRow, HumanKeys, synthetic_keypair};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::witness::{WitnessKind, WitnessReceipt, head_manifest};
use fforest_verify::forecast::investigation::{
    AlarmCandidate, CLOSE_ACT_NAME, CaseDisposition, MonitorKey, close_subject,
};
use fforest_verify::forecast::settle::{MonitorSet, SlotInput, SlotState, StudyView, settle_unit};
use fforest_verify::forecast::study::{LanePower, StudyPurpose, StudyRecord, TestRegime, UpdateDesign};
use fforest_verify::forecast::{CorrectionTag, ForecasterIdentity, SegmentKey};
use fforest_verify::monitors::forestry::{
    MonitorKind, NullBasis, NullContract, PairwiseRace, ProofAdmission,
};
use fforest_verify::monitors::seqpit::UpdateUnit;
use fforest_verify::scores::{LossSpan, RaceEstimand, ScoringRule, SlotWeights, Span};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

fn writable_opts() -> StoreOptions {
    let evidence = Digest32::derive("BD-770/probe/storage", b"ext4-or-apfs");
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

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x70; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x71; 32])),
            Digest32([0x72; 32]),
            Vec::new(),
            HostId::new("m1-probe-sealer").expect("host"),
        )
        .expect("truth"),
    }
}

fn human() -> Principal {
    Principal::Human {
        person: PersonId::new("alice").expect("p"),
        role: RoleId::new("steward").expect("r"),
    }
}

fn agent() -> Principal {
    Principal::Agent {
        program: "m1-probe".into(),
        model: "m1".into(),
        version: "1".into(),
        session: SessionId::new("s-770").expect("s"),
    }
}

fn ts_days(d: i64) -> ForestTime {
    ForestTime::from_micros(d * 86_400_000_000)
}

fn fc() -> ForecasterIdentity {
    ForecasterIdentity::new(
        Digest32([1; 32]),
        Digest32([2; 32]),
        Digest32([3; 32]),
        Digest32([4; 32]),
        Digest32([5; 32]),
        Digest32([6; 32]),
    )
}

fn seg(lane: &str) -> SegmentKey {
    SegmentKey::for_forecaster(
        FamilyKind::World,
        MeasurandId::new(
            QuantityKind::Price,
            MethodEditionId::new("ttpt-v1").expect("m"),
            BasisSet::new(),
        )
        .expect("id"),
        LaneId::new(lane).expect("l"),
        RegionId::new("us-south").expect("r"),
        Days(90),
        &fc(),
        CorrectionTag::Raw,
    )
}

fn study(lane: &str, power: Option<LanePower>) -> StudyRecord {
    let s = seg(lane);
    StudyRecord {
        version: 1,
        lane: s.lane.clone(),
        calendar: vec![ts_days(14), ts_days(104)],
        roster: vec![
            (ts_days(14), QuestionId(Digest32([1; 32]))),
            (ts_days(104), QuestionId(Digest32([2; 32]))),
        ],
        design: UpdateDesign::SubQuarterSlice { m_b: 2 },
        estimand: s.estimand,
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(s.region.clone()),
            time: TemporalSupport::Span(Interval::new(ts_days(0), ts_days(365)).expect("iv")),
            cluster: None,
        },
        family: FamilyKind::World,
        region: s.region,
        horizon: Days(90),
        resolver: ResolverId::new("wa-dnr-v1").expect("res"),
        vintage: OutcomeVintageRule::FirstPublicationHashed,
        scoring: ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(5, 1).expect("5")).expect("s")),
            weights: SlotWeights::Equal,
        },
        domain: Some(Interval::new(0.0, 100.0).expect("d")),
        regime: TestRegime::AnytimeValid,
        clusters: vec![("c1".into(), 2)],
        hindcast_weight: Ratio::new(1, 2).expect("half"),
        tolerances: vec![],
        power,
        purpose: StudyPurpose::Calibration,
    }
}

fn fresh_monitors(s: &SegmentKey, epoch: u32) -> MonitorSet {
    let c = NullContract {
        monitor: MonitorKind::Race,
        basis: NullBasis::ConditionalMoments,
        order_and_scope: Digest32([0x10; 32]),
        filtration: Digest32([0x11; 32]),
        predictable_bets: Digest32([0x12; 32]),
        moment_or_exchangeability: Digest32([0x13; 32]),
        missingness: Digest32([0x14; 32]),
        randomization: Digest32([0x15; 32]),
        dependence: Digest32([0x16; 32]),
        validity_review: Some(DocRef::ReferenceOnly {
            locator: Url::parse("urn:fforest:review:m1probe").expect("u"),
            sha256: Sha256([0x77; 32]),
            licence: LicenceTier::T1PublicDomain,
        }),
        alpha: Some(Ratio::new(1, 40).expect("a")),
    };
    let adm = ProofAdmission::ReviewedConditionalMoments {
        contract: c.digest().expect("d"),
    };
    let race = PairwiseRace::new(c, RaceEstimand::WeightedRawScore, adm).expect("r");
    MonitorSet::new(
        MonitorKey {
            segment: s.clone(),
            monitor: MonitorKind::Race,
            epoch,
        },
        race,
    )
}

fn slot(b: u8) -> SlotInput {
    SlotInput {
        forecast: ForecastId(Digest32([b; 32])),
        state: SlotState::Resolved {
            resolution: ClaimId(Digest32([b; 32])),
        },
        base_loss: Some(Ratio::new(4, 5).expect("4/5")),
        cand_loss: Some(Ratio::new(1, 5).expect("1/5")),
        span: Ratio::new(5, 1).expect("5"),
        weight: Ratio::ONE,
        coverage_obs: None,
        pit: None,
    }
}

fn mk_scratch(tag: &str) -> PathBuf {
    let base = std::env::current_dir()
        .map(|d| d.join("target/wp08-tests"))
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/wp08-tests"));
    let p = base.join(format!("ff-m1-probe-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("mkdir");
    p
}

fn make_catch_all_claim(world: &WorldKind, h0: Ratio, at: ForestTime) -> Claim {
    let valid = Interval::new(at, ForestTime::from_micros(at.as_micros() + 86_400_000_000)).expect("iv");
    let rb = TimeBounds::new(
        at,
        at,
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .expect("tb");
    let doc = DocRef::ReferenceOnly {
        locator: Url::parse("urn:fforest:doc:m1probe").expect("u"),
        sha256: Sha256([0x55; 32]),
        licence: LicenceTier::T1PublicDomain,
    };
    let (prov, spill) =
        ProvenanceNode::from_edges(vec![], Digest32([0xCA; 32]), vec![], vec![doc])
            .expect("p")
            .into_parts();
    Claim::new(
        ClaimDraft {
            world: world.clone(),
            subject: SubjectRef(Digest32([0xCB; 32])),
            measurand: MeasurandId::new(
                QuantityKind::Price,
                MethodEditionId::new("ttpt-v1").expect("m"),
                BasisSet::new(),
            )
            .expect("id"),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: MeasUnit(21),
                bases: BasisSet::new(),
                scale: Some(2),
            },
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(RegionId::new("us-south").expect("r")),
                time: TemporalSupport::Span(valid),
                cluster: None,
            },
            additivity: Additivity::NonAdditive { rule: None },
            repr: Representation::Closed(DistSpec::Dirac {
                at: ExactQty::new(100, 2, MeasUnit(21)),
                basis: Digest32([0xCA; 32]),
            }),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: Some(UuTerm::CatchAll { h0 }),
            validity: ValidityBox::new(vec![]).expect("vb"),
            provenance: prov,
            provenance_spill: spill,
            confidentiality: Label::public(),
            origin: human(),
            forecast: None,
            time: TemporalStamp {
                valid,
                collected: None,
                available: rb,
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: 1,
                    at: rb,
                },
                vintage: None,
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        },
        &[],
        TransformCap::leaf(Digest32([0xCA; 32]), EvidenceClass::Elicited, false),
    )
    .expect("claim")
}

fn setup_inv(tag: &str) -> (InvestigationStore, fforest_core::ids::CaseId, MonitorKey, [u8; 32], HumanKeys) {
    let dir = mk_scratch(tag);
    let world = sim_world();
    let mut store = InvestigationStore::open(&dir, world.clone(), writable_opts()).expect("open");
    let rc = "[[uu_floor]]\nfamily = \"World\"\nh_min = \"1/20\"\n";
    store.set_floors(rc.as_bytes()).expect("floors");
    let s = seg("auction.wa_dnr");
    let cl = make_catch_all_claim(&world, Ratio::new(3, 20).expect("3/20"), ts_days(1));
    let cid = store.commit_claim(&cl, human(), ts_days(1)).expect("cc");
    store.register_segment_catch_all(s.clone(), cid);
    let mk = MonitorKey {
        segment: s,
        monitor: MonitorKind::Coverage,
        epoch: 0,
    };
    let h0 = store.fcst_expected_head().expect("h0");
    let ids = store
        .commit_alarms(
            Digest32([0x51; 32]),
            &[AlarmCandidate {
                key: mk.clone(),
                basis: NullBasis::ConditionalMoments,
                e: 103.45,
                threshold: 100.0,
            }],
            &agent(),
            h0,
            ts_days(10),
        )
        .expect("alarms");
    let seed = [0x77u8; 32];
    let (pubk, kid) = synthetic_keypair(&seed);
    let hkeys = HumanKeys::from_rows(vec![HumanKeyRow {
        person: PersonId::new("alice").expect("p"),
        key_id: kid,
        public_key: pubk,
        worlds: vec!["Sim".into()],
        not_before: ts_days(0),
        not_after: ts_days(1000),
    }])
    .expect("keys");
    (store, ids[0], mk, seed, hkeys)
}

fn main() {
    let step = std::env::args().nth(1).unwrap_or_default();
    let power = LanePower {
        delta: Ratio::new(1, 5).expect("1/5"),
        sd_d: Ratio::ONE,
        rho_upper: Ratio::new(68, 10_000).expect("rho"),
        missing: Ratio::ZERO,
        refused: Ratio::ZERO,
        rate_per_year: Ratio::new(872, 3).expect("rate"),
        n_req: 394,
    };

    match step.as_str() {
        "lanes" => {
            let dir = mk_scratch("lanes");
            let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).expect("open");
            let h0 = reg.expected_head().expect("h0");
            reg.commit_study(&study("auction.wa_dnr", Some(power)), human(), h0).expect("st");
            let mut diags = BTreeMap::new();
            diags.insert(
                LaneId::new("auction.wa_dnr").expect("l"),
                LaneDiagnostics {
                    n_eff: 14.5,
                    archive_231_rate: 0.002,
                    per_slot_span_ratio: None,
                    last_cut_override: Some(ForestTime::from_micros(1_767_225_600_000_000)),
                },
            );
            let bytes = lanes(&reg, &LanesRequest { lane: None, diagnostics: diags }, Some(&agent())).expect("lanes");
            println!("{}", String::from_utf8(bytes).expect("utf8"));
        }
        "score_lane_from_lanes_id" => {
            let dir = mk_scratch("score");
            let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).expect("open");
            let st = study("auction.wa_dnr", Some(power));
            let h0 = reg.expected_head().expect("h0");
            reg.commit_study(&st, human(), h0).expect("st");
            let lb = lanes(&reg, &LanesRequest::default(), Some(&agent())).expect("lanes");
            let lv = canonical::decode(&lb).expect("dec");
            let lane_str = lv.get("lanes").expect("l").as_array().expect("a")[0]
                .get("lane").expect("l").as_str().expect("s");
            let lane_id = LaneId::new(lane_str).expect("lid");
            let s = seg(lane_str);
            let mut mons = fresh_monitors(&s, 0);
            let view = StudyView {
                record: st,
                record_digest: Digest32([0x90; 32]),
                segment: s,
                slots: vec![],
                null: Digest32([0x91; 32]),
                null_basis: NullBasis::ConditionalMoments,
                width: Some(100.0),
            };
            let r0 = settle_unit(&view, &UpdateUnit { ordinal: 0, cut: ts_days(14), snapshots: vec![SnapshotId(Digest32([1; 32]))] }, &[slot(1)], &mut mons, &[]).expect("r0");
            let wmap = BTreeMap::new();
            let dry = score(&mut reg, &ScoreRequest { lane: &lane_id, receipt: &r0, audits: &[], manifest: None, mode: ScoreMode::DryRun, wording_by_slot: &wmap }, &agent()).expect("dry");
            let dv = canonical::decode(&dry).expect("dv");
            let cdig = Digest32::from_value(dv.get("result").expect("r").get("confirm_digest").expect("cd")).expect("dig");
            let conf = score(&mut reg, &ScoreRequest { lane: &lane_id, receipt: &r0, audits: &[], manifest: None, mode: ScoreMode::Confirm(cdig), wording_by_slot: &wmap }, &agent()).expect("conf");
            println!("{}", String::from_utf8(conf).expect("utf8"));
        }
        "monitor_show" | "monitor_show_after_rearm" => {
            let dir = mk_scratch(&step);
            let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).expect("open");
            let s = seg("auction.wa_dnr");
            let st = study("auction.wa_dnr", None);
            let view = StudyView {
                record: st,
                record_digest: Digest32([0x90; 32]),
                segment: s.clone(),
                slots: vec![],
                null: Digest32([0x91; 32]),
                null_basis: NullBasis::ConditionalMoments,
                width: Some(100.0),
            };
            let mut m0 = fresh_monitors(&s, 0);
            let r0 = settle_unit(&view, &UpdateUnit { ordinal: 0, cut: ts_days(14), snapshots: vec![SnapshotId(Digest32([1; 32]))] }, &[slot(1)], &mut m0, &[]).expect("r0");
            let h0 = reg.expected_head().expect("h0");
            commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h0).expect("c0");
            if step == "monitor_show_after_rearm" {
                let mut m1 = fresh_monitors(&s, 1);
                let mut r1 = settle_unit(&view, &UpdateUnit { ordinal: 0, cut: ts_days(104), snapshots: vec![SnapshotId(Digest32([2; 32]))] }, &[slot(2)], &mut m1, &[]).expect("r1");
                r1.unit.ordinal = 1;
                let h1 = reg.expected_head().expect("h1");
                commit_settlement(&mut reg, &r1, &[], None, Some(agent()), h1).expect("c1");
            }
            let bytes = monitor_show(&reg, &MonitorShowRequest::default(), Some(&agent())).expect("ms");
            println!("{}", String::from_utf8(bytes).expect("utf8"));
        }
        "investigate_open" | "investigate_open_again" | "investigate_show" => {
            let (mut store, cid, mk, _, _) = setup_inv(&step);
            let mk_json = String::from_utf8(canonical::encode(&mk.to_value()).expect("e")).expect("u");
            let o1 = investigate_open(&mut store, &InvestigateOpenRequest { target: CaseLookup::ByMonitorKeyJson(mk_json.clone()), probe_p8: None, dry_run: false, expected_head: None, recorded_at: ts_days(20) }, Some(&agent())).expect("o1");
            if step == "investigate_open" {
                println!("{}", String::from_utf8(o1).expect("utf8"));
            } else if step == "investigate_open_again" {
                let o2 = investigate_open(&mut store, &InvestigateOpenRequest { target: CaseLookup::ById(cid), probe_p8: None, dry_run: false, expected_head: None, recorded_at: ts_days(21) }, Some(&agent())).expect("o2");
                println!("{{\"byte_identical\":{}}}", o1 == o2);
            } else {
                let sh = investigate_show(&store, &InvestigateShowRequest { target: CaseLookup::ByMonitorKeyJson(mk_json) }, Some(&agent())).expect("sh");
                println!("{}", String::from_utf8(sh).expect("utf8"));
            }
        }
        "investigate_open_no_alarm" => {
            let (mut store, _, mut mk, _, _) = setup_inv("no_alarm");
            mk.epoch = 42;
            let mk_json = String::from_utf8(canonical::encode(&mk.to_value()).expect("e")).expect("u");
            let err = investigate_open(&mut store, &InvestigateOpenRequest { target: CaseLookup::ByMonitorKeyJson(mk_json), probe_p8: None, dry_run: false, expected_head: None, recorded_at: ts_days(20) }, Some(&agent())).expect_err("110");
            println!("{{\"code\":\"FFOREST-REF-{}\",\"exit\":{}}}", err.code().0, err.exit().0);
        }
        "investigate_close_agent" | "investigate_close_bad_signature" | "investigate_close_human" => {
            let (mut store, cid, _, seed, hkeys) = setup_inv(&step);
            let h1 = store.fcst_expected_head().expect("h1");
            store.open_case(cid, agent(), h1, ts_days(20)).expect("open");
            let member = MemberId::new("m-new").expect("m");
            let members: BTreeSet<MemberId> = [member.clone()].into_iter().collect();
            let disp = CaseDisposition::HypothesisAdded {
                member,
                debit: Ratio::new(1, 20).expect("1/20"),
            };
            let disp_json = String::from_utf8(canonical::encode(&disp.to_value()).expect("e")).expect("u");
            let cid_hex = cid.0.to_hex();
            if step == "investigate_close_agent" {
                let err = investigate_close(&mut store, &InvestigateCloseRequest { case_id_hex: &cid_hex, disposition_p8: &disp_json, mode: InvestigateCloseMode::DryRun, human_act_body: None, human_keys: &hkeys, study_purpose: StudyPurpose::Calibration, registered_members: &members, correction_detail: None, expected_head: None, recorded_at: ts_days(30) }, Some(&agent())).expect_err("330");
                println!("{{\"code\":\"FFOREST-REF-{}\",\"exit\":{}}}", err.code().0, err.exit().0);
            } else {
                let h2 = store.fcst_expected_head().expect("h2");
                let plan = investigate_close_plan_digest(cid, &disp, &h2).expect("plan");
                let subj = close_subject(cid, &disp);
                let mut act = HumanActBody::sign_with_seed(&seed, human(), cid.0, subj, ts_days(30), CLOSE_ACT_NAME).expect("sign");
                if step == "investigate_close_bad_signature" {
                    act.signature[0] ^= 0xFF;
                    let err = investigate_close(&mut store, &InvestigateCloseRequest { case_id_hex: &cid_hex, disposition_p8: &disp_json, mode: InvestigateCloseMode::Confirm(plan), human_act_body: Some(&act), human_keys: &hkeys, study_purpose: StudyPurpose::Calibration, registered_members: &members, correction_detail: None, expected_head: None, recorded_at: ts_days(30) }, Some(&human())).expect_err("247");
                    println!("{{\"code\":\"FFOREST-REF-{}\",\"exit\":{}}}", err.code().0, err.exit().0);
                } else {
                    let bytes = investigate_close(&mut store, &InvestigateCloseRequest { case_id_hex: &cid_hex, disposition_p8: &disp_json, mode: InvestigateCloseMode::Confirm(plan), human_act_body: Some(&act), human_keys: &hkeys, study_purpose: StudyPurpose::Calibration, registered_members: &members, correction_detail: None, expected_head: None, recorded_at: ts_days(30) }, Some(&human())).expect("close");
                    // Witness close batch cleanly.
                    let anchor = store.current_anchor().expect("a");
                    let manifest = head_manifest(&anchor);
                    let wrec = WitnessReceipt {
                        head: anchor,
                        manifest,
                        witness: WitnessKind::HarnessVirtual,
                        token: b"sim-witness".to_vec(),
                        at: TimeBounds::new(ts_days(31), ts_days(31), TimeEvidence { source: TimeSource::HostClock, receipt: None }).expect("tb"),
                    };
                    store.record_witness_receipt(&wrec, ts_days(31)).expect("w");
                    let v = canonical::decode(&bytes).expect("v");
                    let _ = v.get("committed") == Some(&Value::Bool(true));
                    println!("{}", String::from_utf8(bytes).expect("utf8"));
                }
            }
        }
        other => {
            eprintln!("unknown forecast_m1_probe step `{other}`");
            std::process::exit(2);
        }
    }
}
