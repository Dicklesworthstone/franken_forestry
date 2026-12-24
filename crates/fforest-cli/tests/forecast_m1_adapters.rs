//! §10.9 M1 forecast CLI adapter & `registries/verbs.toml` integration tests
//! (`BD-770`, `BD-285`, `B3D-WP-08-54`, `B3D-WP-08-68`, `B3D-WP-09-26`, `B3D-LEAD-15c-2`).

use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_cli::handlers::forecast as fcst_handlers;
use fforest_cli::verbs::generated::{built_verbs, run};
use fforest_cli::{Invocation, with_test_env};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::{LicenceTier, OutcomeVintageRule};
use fforest_core::ids::{
    ClaimId, Digest32, FamilyDigest, ForecastId, HostId, LaneId, MethodEditionId, PersonId,
    Principal, QuestionId, RegionId, ResolverId, RoleId, SessionId, Sha256, SnapshotId,
    TruthCommitment, Url, WorldId, WorldKind,
};
use fforest_core::snapshot::DocRef;
use fforest_core::time::{Days, ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{
    BasisSet, FamilyKind, Interval, MeasurandId, QuantityKind, Ratio,
};
use fforest_ledger::forecast_registry::investigation::InvestigationStore;
use fforest_ledger::forecast_registry::settle::commit_settlement;
use fforest_ledger::forecast_registry::verbs::{
    self, AlarmCandidate, CLOSE_ACT_NAME, CaseDisposition, CaseLookup, InvestigateCloseMode,
    InvestigateCloseRequest, InvestigateOpenRequest, InvestigateShowRequest, LanePower,
    LanesRequest, LossSpan, MonitorKey, MonitorKind, MonitorShowRequest, NullBasis, ScoreMode,
    ScoreRequest, ScoringRule, SegmentKey, SettlementReceipt, SlotState, SlotWeights, Span,
    StudyPurpose, StudyRecord, TestRegime, UpdateDesign, UpdateUnit, close_subject,
    encode_v2_settlement, roster_digest,
};
use fforest_ledger::forecast_registry::{CorrectionTag, FcstRegistry, ForecasterIdentity};
use fforest_ledger::humanact::{HumanActBody, HumanKeys, synthetic_keypair};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::witness::{WitnessKind, WitnessReceipt, head_manifest};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn scratch_dir(tag: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/wp08-tests")
        .join(format!("ff-cli-m1-{tag}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).expect("mkdir");
    p
}

fn storage_evidence() -> Digest32 {
    Digest32::derive("BD-770/cli-adapter/storage", b"ext4-or-apfs")
}

fn writable_opts() -> StoreOptions {
    let evidence = storage_evidence();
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

fn sim_world() -> (WorldKind, String) {
    let wid = WorldId(Digest32([0x77; 32]));
    let world = WorldKind::Sim {
        world: wid,
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x78; 32])),
            Digest32([0x79; 32]),
            Vec::new(),
            HostId::new("m1-adapter-sealer").expect("host"),
        )
        .expect("truth"),
    };
    let sel = format!("sim:W-{}", wid.0.to_hex());
    (world, sel)
}

fn human() -> Principal {
    Principal::Human {
        person: PersonId::new("alice").expect("person"),
        role: RoleId::new("steward").expect("role"),
    }
}

fn agent() -> Principal {
    Principal::Agent {
        program: "cli-test".into(),
        model: "m1".into(),
        version: "1".into(),
        session: SessionId::new("s-cli-m1").expect("sess"),
    }
}

fn ts_days(d: i64) -> ForestTime {
    ForestTime::from_micros(d * 86_400_000_000)
}

fn sample_seg(lane: &str) -> SegmentKey {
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
            MethodEditionId::new("ttpt-v1").expect("med"),
            BasisSet::new(),
        )
        .expect("meas"),
        LaneId::new(lane).expect("lane"),
        RegionId::new("us-south").expect("reg"),
        Days(90),
        &fc,
        CorrectionTag::Raw,
    )
}

fn sample_study(s: &SegmentKey) -> StudyRecord {
    StudyRecord {
        version: 1,
        lane: s.lane.clone(),
        calendar: vec![ts_days(90), ts_days(180)],
        roster: vec![
            (ts_days(90), QuestionId(Digest32([1; 32]))),
            (ts_days(180), QuestionId(Digest32([2; 32]))),
        ],
        design: UpdateDesign::SubQuarterSlice { m_b: 2 },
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
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(5, 1).expect("5")).expect("span")),
            weights: SlotWeights::Equal,
        },
        domain: Some(Interval::new(0.0, 100.0).expect("dom")),
        regime: TestRegime::AnytimeValid,
        clusters: vec![("c1".into(), 2)],
        hindcast_weight: Ratio::new(1, 2).expect("half"),
        tolerances: vec![],
        power: Some(LanePower {
            delta: Ratio::new(1, 5).expect("1/5"),
            sd_d: Ratio::ONE,
            rho_upper: Ratio::new(68, 10_000).expect("rho"),
            missing: Ratio::ZERO,
            refused: Ratio::ZERO,
            rate_per_year: Ratio::new(872, 3).expect("rate"),
            n_req: 394,
        }),
        purpose: StudyPurpose::Calibration,
    }
}

fn sample_receipt(study_id: fforest_core::ids::StudyId, s: &SegmentKey, ordinal: u32) -> SettlementReceipt {
    let mk = MonitorKey {
        segment: s.clone(),
        monitor: MonitorKind::Race,
        epoch: 0,
    };
    let fid = ForecastId(Digest32([ordinal as u8 + 1; 32]));
    SettlementReceipt {
        version: 2,
        study: study_id,
        lane: s.lane.clone(),
        segment: s.clone(),
        unit: UpdateUnit {
            ordinal,
            cut: ts_days(90 + 90 * i64::from(ordinal)),
            snapshots: vec![SnapshotId(Digest32([ordinal as u8 + 1; 32]))],
        },
        roster: roster_digest(&[fid]),
        slots: vec![(
            fid,
            SlotState::Resolved {
                resolution: ClaimId(Digest32([ordinal as u8 + 10; 32])),
            },
        )],
        missing: 0,
        d_mean: 0.25,
        x: 0.625,
        lambda: 0.1,
        log_e: 0.42,
        monitors: vec![(mk, 0.42)],
    }
}

fn write_p8(path: &Path, val: &Value) {
    let bytes = canonical::encode(val).expect("p8");
    fs::write(path, bytes).expect("write");
}

fn env_vars(store: &Path, principal: &str, clock_us: &str, evid_hex: &str) -> [(&'static str, String); 4] {
    [
        ("FFOREST_STORE", store.to_str().expect("utf8").to_owned()),
        ("FFOREST_PRINCIPAL", principal.to_owned()),
        ("FFOREST_LEDGER_CLOCK_US", clock_us.to_owned()),
        ("FFOREST_STORAGE_EVIDENCE", evid_hex.to_owned()),
    ]
}

fn parse_verbs_toml() -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries/verbs.toml");
    fs::read_to_string(p).expect("read registries/verbs.toml")
}

fn verb_block(text: &str, name: &str) -> String {
    let needle = format!("name = \"{name}\"\n");
    let body = &text[text.find("[[verb]]\n").expect("verb row")..];
    for block in body.split("[[verb]]\n").filter(|b| !b.is_empty()) {
        if block.starts_with(&needle) {
            return format!("[[verb]]\n{block}");
        }
    }
    panic!("missing verb row `{name}` in registries/verbs.toml");
}

#[test]
fn forecast_m1_adapters_call_verbs() {
    let dir = scratch_dir("m1_parity");
    let (world, world_sel) = sim_world();
    let s = sample_seg("ttpt.pine_saw");
    let st = sample_study(&s);
    let mut reg = FcstRegistry::open(&dir, world.clone(), writable_opts()).expect("open");
    let h0 = reg.expected_head().expect("h0");
    let (sid, _) = reg.commit_study(&st, human(), h0).expect("study");
    let r0 = sample_receipt(sid, &s, 0);
    let h1 = reg.expected_head().expect("h1");
    commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h1).expect("settle");

    let evid_hex = storage_evidence().to_hex();
    let clock_s = ts_days(20).as_micros().to_string();

    // 1. forecast lanes exact P-8 byte parity with verbs::lanes
    let lib_lanes = verbs::lanes(&reg, &LanesRequest::default(), Some(&human())).expect("lib lanes");
    let vars = env_vars(&dir, "human:alice:steward", &clock_s, &evid_hex);
    let env_refs: Vec<(&str, &str)> = vars.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let cli_lanes_val = with_test_env(&env_refs, || {
        fcst_handlers::lanes(&Invocation {
            flags: BTreeMap::new(),
            positionals: vec![],
            world: Some(world_sel.clone()),
        })
        .expect("cli lanes")
    });
    assert_eq!(canonical::encode(&cli_lanes_val).expect("enc"), lib_lanes);

    // 2. forecast monitor show exact P-8 byte parity with verbs::monitor_show
    let lib_mon = verbs::monitor_show(
        &reg,
        &MonitorShowRequest {
            lane: Some(s.lane.clone()),
            monitor: Some("Race".into()),
            epoch: Some(0),
            null_bases: BTreeMap::new(),
            cursor: 0,
            limit: Some(5),
        },
        Some(&human()),
    )
    .expect("lib mon");
    let mut mon_flags = BTreeMap::new();
    mon_flags.insert("--lane".into(), "ttpt.pine_saw".into());
    mon_flags.insert("--monitor".into(), "Race".into());
    mon_flags.insert("--epoch".into(), "0".into());
    mon_flags.insert("--limit".into(), "5".into());
    let cli_mon_val = with_test_env(&env_refs, || {
        fcst_handlers::monitor_show(&Invocation {
            flags: mon_flags,
            positionals: vec![],
            world: Some(world_sel.clone()),
        })
        .expect("cli mon")
    });
    assert_eq!(canonical::encode(&cli_mon_val).expect("enc"), lib_mon);

    // 3. forecast investigate open, show, and close (agent 330 + human VerifiedHumanAct)
    let inv_dir = scratch_dir("m1_inv");
    let mut store = InvestigationStore::open(&inv_dir, world.clone(), writable_opts()).expect("inv");
    let mk = MonitorKey {
        segment: s.clone(),
        monitor: MonitorKind::Coverage,
        epoch: 0,
    };
    let ih0 = store.fcst_expected_head().expect("ih0");
    let ids = store
        .commit_alarms(
            Digest32([0x51; 32]),
            &[AlarmCandidate {
                key: mk.clone(),
                basis: NullBasis::ConditionalMoments,
                e: 112.0,
                threshold: 100.0,
            }],
            &agent(),
            ih0,
            ts_days(10),
        )
        .expect("alarm");
    let cid = ids[0];
    let cid_hex = cid.0.to_hex();
    let mk_json = String::from_utf8(canonical::encode(&mk.to_value()).expect("mk")).expect("utf8");

    // 3a. open --dry-run parity
    let lib_open_dry = verbs::investigate_open(
        &mut store,
        &InvestigateOpenRequest {
            target: CaseLookup::ByMonitorKeyJson(mk_json.clone()),
            probe_p8: None,
            dry_run: true,
            expected_head: None,
            recorded_at: ts_days(20),
        },
        Some(&agent()),
    )
    .expect("lib open dry");
    let inv_vars_agent = env_vars(&inv_dir, "agent:cli-test:m1:1:s-cli-m1", &clock_s, &evid_hex);
    let inv_refs_agent: Vec<(&str, &str)> = inv_vars_agent.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let mut open_dry_flags = BTreeMap::new();
    open_dry_flags.insert("--key".into(), mk_json.clone());
    open_dry_flags.insert("--dry-run".into(), String::new());
    let cli_open_dry = with_test_env(&inv_refs_agent, || {
        fcst_handlers::investigate_open(&Invocation {
            flags: open_dry_flags,
            positionals: vec![],
            world: Some(world_sel.clone()),
        })
        .expect("cli open dry")
    });
    assert_eq!(canonical::encode(&cli_open_dry).expect("enc"), lib_open_dry);

    // 3b. live open via CLI adapter -> then show parity against verbs::investigate_show
    let mut open_live_flags = BTreeMap::new();
    open_live_flags.insert("--key".into(), mk_json.clone());
    let _ = with_test_env(&inv_refs_agent, || {
        fcst_handlers::investigate_open(&Invocation {
            flags: open_live_flags,
            positionals: vec![],
            world: Some(world_sel.clone()),
        })
        .expect("cli open live")
    });
    let store_ro = InvestigationStore::open_existing(&inv_dir, world.clone(), StoreOptions {
        storage_model: StorageModel::ReadOnly,
        ..StoreOptions::default()
    })
    .expect("ro");
    let lib_show = verbs::investigate_show(
        &store_ro,
        &InvestigateShowRequest {
            target: CaseLookup::ById(cid),
        },
        Some(&agent()),
    )
    .expect("lib show");
    let mut show_flags = BTreeMap::new();
    show_flags.insert("--case".into(), cid_hex.clone());
    let cli_show = with_test_env(&inv_refs_agent, || {
        fcst_handlers::investigate_show(&Invocation {
            flags: show_flags,
            positionals: vec![],
            world: Some(world_sel.clone()),
        })
        .expect("cli show")
    });
    assert_eq!(canonical::encode(&cli_show).expect("enc"), lib_show);

    // 3c. investigate_close: Agent refuses 330/exit 7
    let disp = CaseDisposition::FalseAlarmLogged {
        note: DocRef::ReferenceOnly {
            locator: Url::parse("urn:fforest:doc:false-alarm").expect("url"),
            sha256: Sha256([0x44; 32]),
            licence: LicenceTier::T1PublicDomain,
        },
    };
    let disp_json = String::from_utf8(canonical::encode(&disp.to_value()).expect("disp")).expect("utf8");
    let mut close_agent_flags = BTreeMap::new();
    close_agent_flags.insert("--case".into(), cid_hex.clone());
    close_agent_flags.insert("--disposition".into(), disp_json.clone());
    close_agent_flags.insert("--dry-run".into(), String::new());
    let agent_err = with_test_env(&inv_refs_agent, || {
        fcst_handlers::investigate_close(&Invocation {
            flags: close_agent_flags,
            positionals: vec![],
            world: Some(world_sel.clone()),
        })
        .expect_err("agent 330")
    });
    assert_eq!(agent_err.code, Some(330));
    assert_eq!(agent_err.exit, 7);

    // 3d. investigate_close: Human --dry-run exact parity with verbs::investigate_close, then --confirm commit!
    let seed = [0x91u8; 32];
    let (pubk, kid) = synthetic_keypair(&seed);
    let pub_hex: String = pubk.iter().map(|b| format!("{b:02x}")).collect();
    let hkeys_toml = format!(
        "[[key]]\nperson = \"alice\"\nkey_id = \"{}\"\npublic_key = \"{}\"\nworlds = [\"Sim\"]\nnot_before = \"1970-01-01T00:00:00Z\"\nnot_after = \"2030-01-01T00:00:00Z\"\n",
        kid.to_hex(),
        pub_hex
    );
    fs::write(inv_dir.join("human_keys.toml"), &hkeys_toml).expect("write keys");
    let subj = close_subject(cid, &disp);
    let act_body = HumanActBody::sign_with_seed(
        &seed,
        human(),
        cid.0,
        subj,
        ts_days(20),
        CLOSE_ACT_NAME,
    )
    .expect("sign");
    fs::write(
        inv_dir.join("human_act.p8.json"),
        act_body.encode_p8().expect("enc act"),
    )
    .expect("write act");

    let mut store_for_lib = InvestigationStore::open(&inv_dir, world.clone(), writable_opts()).expect("reopen");
    let hkeys = HumanKeys::load(&hkeys_toml).expect("load keys");
    let empty_members = BTreeSet::new();
    let lib_close_dry = verbs::investigate_close(
        &mut store_for_lib,
        &InvestigateCloseRequest {
            case_id_hex: &cid_hex,
            disposition_p8: &disp_json,
            mode: InvestigateCloseMode::DryRun,
            human_act_body: Some(&act_body),
            human_keys: &hkeys,
            study_purpose: StudyPurpose::Calibration,
            registered_members: &empty_members,
            correction_detail: None,
            expected_head: None,
            recorded_at: ts_days(20),
        },
        Some(&human()),
    )
    .expect("lib close dry");

    let inv_vars_human = env_vars(&inv_dir, "human:alice:steward", &clock_s, &evid_hex);
    let inv_refs_human: Vec<(&str, &str)> = inv_vars_human.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let mut close_dry_flags = BTreeMap::new();
    close_dry_flags.insert("--case".into(), cid_hex.clone());
    close_dry_flags.insert("--disposition".into(), disp_json.clone());
    close_dry_flags.insert("--dry-run".into(), String::new());
    let cli_close_dry = with_test_env(&inv_refs_human, || {
        fcst_handlers::investigate_close(&Invocation {
            flags: close_dry_flags,
            positionals: vec![],
            world: Some(world_sel.clone()),
        })
        .expect("cli close dry")
    });
    assert_eq!(canonical::encode(&cli_close_dry).expect("enc"), lib_close_dry);

    let cdig = Digest32::from_value(cli_close_dry.get("confirm_digest").expect("cd")).expect("dig");
    let mut close_conf_flags = BTreeMap::new();
    close_conf_flags.insert("--case".into(), cid_hex);
    close_conf_flags.insert("--disposition".into(), disp_json);
    close_conf_flags.insert("--confirm".into(), cdig.to_hex());
    let cli_close_conf = with_test_env(&inv_refs_human, || {
        fcst_handlers::investigate_close(&Invocation {
            flags: close_conf_flags,
            positionals: vec![],
            world: Some(world_sel.clone()),
        })
        .expect("cli close confirm")
    });
    assert_eq!(cli_close_conf.get("committed"), Some(&Value::Bool(true)));

    // Record Sim witness so show sees Closed after witness (B3D-WP-08-59).
    let mut store_w = InvestigationStore::open(&inv_dir, world, writable_opts()).expect("w");
    let anchor = store_w.current_anchor().expect("anc");
    let manifest = head_manifest(&anchor);
    store_w
        .record_witness_receipt(
            &WitnessReceipt {
                head: anchor,
                manifest,
                witness: WitnessKind::HarnessVirtual,
                token: b"sim-witness".to_vec(),
                at: TimeBounds::new(
                    ts_days(21),
                    ts_days(21),
                    TimeEvidence {
                        source: TimeSource::HostClock,
                        receipt: None,
                    },
                )
                .expect("tb"),
            },
            ts_days(21),
        )
        .expect("witness");
    let show_bytes = verbs::investigate_show(
        &store_w,
        &InvestigateShowRequest {
            target: CaseLookup::ById(cid),
        },
        None,
    )
    .expect("show");
    let show_val = canonical::decode(&show_bytes).expect("dec");
    assert_eq!(
        show_val.get("case").and_then(|c| c.get("state")),
        Some(&Value::str("Closed"))
    );
}

#[test]
fn forecast_score_adapter_calls_verbs() {
    let dir = scratch_dir("score_parity");
    let (world, world_sel) = sim_world();
    let s = sample_seg("ttpt.pine_saw");
    let st = sample_study(&s);
    let mut reg = FcstRegistry::open(&dir, world, writable_opts()).expect("open");
    let h0 = reg.expected_head().expect("h0");
    let (sid, _) = reg.commit_study(&st, human(), h0).expect("study");
    let r0 = sample_receipt(sid, &s, 0);

    let r_bytes = encode_v2_settlement(&r0).expect("enc r0");
    fs::write(dir.join("score_unit.p8.json"), &r_bytes).expect("write score unit");

    let empty_wording = BTreeMap::new();
    let lib_dry = verbs::score(
        &mut reg,
        &ScoreRequest {
            lane: &s.lane,
            receipt: &r0,
            audits: &[],
            manifest: None,
            mode: ScoreMode::DryRun,
            wording_by_slot: &empty_wording,
        },
        &agent(),
    )
    .expect("lib dry");

    let evid_hex = storage_evidence().to_hex();
    let clock_s = ts_days(95).as_micros().to_string();
    let vars = env_vars(&dir, "agent:cli-test:m1:1:s-cli-m1", &clock_s, &evid_hex);
    let env_refs: Vec<(&str, &str)> = vars.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let mut dry_flags = BTreeMap::new();
    dry_flags.insert("--lane".into(), "ttpt.pine_saw".into());
    dry_flags.insert("--dry-run".into(), String::new());
    let cli_dry = with_test_env(&env_refs, || {
        fcst_handlers::score(&Invocation {
            flags: dry_flags,
            positionals: vec![],
            world: Some(world_sel.clone()),
        })
        .expect("cli score dry")
    });
    assert_eq!(canonical::encode(&cli_dry).expect("enc"), lib_dry);

    let cdig = Digest32::from_value(
        cli_dry
            .get("result")
            .and_then(|r| r.get("confirm_digest"))
            .expect("cd"),
    )
    .expect("dig");
    let mut conf_flags = BTreeMap::new();
    conf_flags.insert("--lane".into(), "ttpt.pine_saw".into());
    conf_flags.insert("--confirm".into(), cdig.to_hex());
    let cli_conf = with_test_env(&env_refs, || {
        fcst_handlers::score(&Invocation {
            flags: conf_flags,
            positionals: vec![],
            world: Some(world_sel),
        })
        .expect("cli score confirm")
    });
    assert_eq!(
        cli_conf.get("result").and_then(|r| r.get("committed")),
        Some(&Value::Bool(true))
    );
    // Clean up p8 helper check
    write_p8(&dir.join("confirm_check.p8.json"), &cli_conf);
}

#[test]
fn rows_m1_complete() {
    let text = parse_verbs_toml();
    for name in [
        "forecast lanes",
        "forecast monitor show",
        "forecast investigate open",
        "forecast investigate show",
        "forecast investigate close",
    ] {
        let block = verb_block(&text, name);
        for key in [
            "name = ",
            "aliases = []",
            "cluster = \"forecast\"",
            "milestone = \"M1\"",
            "kind = ",
            "action_class = \"\"",
            "worlds = [\"sim\", \"replay\", \"shadow\", \"real\"]",
            "caveats = ",
            "input_schema = ",
            "output_schema = ",
            "latency_class = ",
            "default_timeout_s = ",
            "pagination_supported = ",
            "batch_stdin_supported = false",
            "refusals = ",
            "exits = ",
            "idempotency = ",
            "dry_run = ",
            "confirm_digest_required = ",
            "examples = ",
            "mistakes = ",
            "dont = ",
            "next_action = ",
            "[verb.mcp]",
        ] {
            assert!(block.contains(key), "{name} missing key `{key}`");
        }
        assert!(
            !block.contains("grant_flag = true"),
            "{name} must have grant_flag = false on all args"
        );
    }
}

#[test]
fn rows_locked_below_m1() {
    let built: Vec<&str> = built_verbs().iter().map(|v| v.name).collect();
    for (name, argv) in [
        ("forecast lanes", &["forecast", "lanes"][..]),
        ("forecast monitor show", &["forecast", "monitor", "show"][..]),
        ("forecast investigate open", &["forecast", "investigate", "open"][..]),
        ("forecast investigate show", &["forecast", "investigate", "show"][..]),
        ("forecast investigate close", &["forecast", "investigate", "close"][..]),
        ("forecast score", &["forecast", "score"][..]),
    ] {
        assert!(!built.contains(&name), "{name} must stay locked at M0 ceiling");
        let owned: Vec<String> = argv.iter().map(|s| (*s).to_owned()).collect();
        let out = run(&owned, None);
        assert_eq!(out.exit, 2, "{name} expected exit 2 (322), got {}", out.exit);
        let out_s = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.stderr.contains("322") || out_s.contains("322"),
            "{name} expected 322 refusal: stdout={out_s} stderr={}",
            out.stderr
        );
    }
}

#[test]
fn rows_values_decided() {
    let text = parse_verbs_toml();
    let specs = [
        (
            "forecast lanes",
            "kind = \"read\"",
            "latency_class = \"fast_sync\"",
            "default_timeout_s = 10",
            "pagination_supported = false",
            "idempotency = \"none (read)\"",
            "dry_run = \"n/a\"",
            "confirm_digest_required = false",
            "input_schema = \"forecast.lanes.in.v1\"",
            "output_schema = \"forecast.lanes.out.v1\"",
            "cluster = \"forecast.read\"",
        ),
        (
            "forecast monitor show",
            "kind = \"read\"",
            "latency_class = \"fast_sync\"",
            "default_timeout_s = 10",
            "pagination_supported = true",
            "idempotency = \"none (read)\"",
            "dry_run = \"n/a\"",
            "confirm_digest_required = false",
            "input_schema = \"forecast.monitor.show.in.v1\"",
            "output_schema = \"forecast.monitor.show.out.v1\"",
            "cluster = \"forecast.read\"",
        ),
        (
            "forecast investigate show",
            "kind = \"read\"",
            "latency_class = \"fast_sync\"",
            "default_timeout_s = 10",
            "pagination_supported = false",
            "idempotency = \"none (read)\"",
            "dry_run = \"n/a\"",
            "confirm_digest_required = false",
            "input_schema = \"forecast.investigate.show.in.v1\"",
            "output_schema = \"forecast.investigate.show.out.v1\"",
            "cluster = \"forecast.read\"",
        ),
        (
            "forecast investigate open",
            "kind = \"commit\"",
            "latency_class = \"bounded_sync\"",
            "default_timeout_s = 30",
            "pagination_supported = false",
            "idempotency = \"monitor_key\"",
            "dry_run = \"available\"",
            "confirm_digest_required = false",
            "input_schema = \"forecast.investigate.open.in.v1\"",
            "output_schema = \"forecast.investigate.open.out.v1\"",
            "cluster = \"forecast.act\"",
        ),
        (
            "forecast investigate close",
            "kind = \"commit\"",
            "latency_class = \"bounded_sync\"",
            "default_timeout_s = 30",
            "pagination_supported = false",
            "idempotency = \"case\"",
            "dry_run = \"available\"",
            "confirm_digest_required = true",
            "input_schema = \"forecast.investigate.close.in.v1\"",
            "output_schema = \"forecast.investigate.close.out.v1\"",
            "cluster = \"forecast.act\"",
        ),
    ];
    for (name, kind, lat, to, pag, idem, dry, conf, ins, outs, mcp) in specs {
        let b = verb_block(&text, name);
        for want in [kind, lat, to, pag, idem, dry, conf, ins, outs, mcp, "profile = \"gym\""] {
            assert!(b.contains(want), "{name} missing `{want}`");
        }
    }
}

#[test]
fn close_row_runs_as_human() {
    let text = parse_verbs_toml();
    let close = verb_block(&text, "forecast investigate close");
    assert!(close.contains("runs_as = [\"human\"]"));
    assert!(close.contains("FFOREST-REF-330"));
    for other in [
        "forecast lanes",
        "forecast monitor show",
        "forecast investigate open",
        "forecast investigate show",
    ] {
        let b = verb_block(&text, other);
        assert!(!b.contains("runs_as ="), "{other} must not set runs_as");
    }
}

#[test]
fn score_row_values() {
    let text = parse_verbs_toml();
    let b = verb_block(&text, "forecast score");
    for want in [
        "milestone = \"M1\"",
        "kind = \"commit\"",
        "action_class = \"\"",
        "worlds = [\"sim\", \"replay\", \"shadow\", \"real\"]",
        "latency_class = \"async_job\"",
        "default_timeout_s = 600",
        "dry_run = \"required\"",
        "confirm_digest_required = true",
        "exits = [0, 3, 6, 8]",
        "FFOREST-REF-219",
        "FFOREST-REF-226",
        "FFOREST-REF-229",
        "FFOREST-REF-231",
        "FFOREST-REF-238",
        "FFOREST-REF-256",
        "FFOREST-REF-258",
        "FFOREST-REF-270",
        "lane = \"fforest forecast lanes\"",
        "input_schema = \"forecast.score.in.v1\"",
        "output_schema = \"forecast.score.out.v1\"",
        "cluster = \"forecast.act\"",
    ] {
        assert!(b.contains(want), "forecast score missing `{want}`");
    }
}
