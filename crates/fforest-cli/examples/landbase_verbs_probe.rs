#![forbid(unsafe_code)]
//! `BD-141` E2E probe binary (`landbase_verbs_probe`) driving all 25 `e2e/landbase_verbs.sh`
//! steps against real `fforest_cli::landbase` handlers, `fforest_cli::check_runs_as`,
//! `fforest_landbase`, `fforest_ledger`, and `GATE-ENV-01` (`fforest_cli::envelope::validate`).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fforest_cli::envelope::{
    CeilingId, Data, EnvJobState, parse_envelope_json, validate as validate_envelope,
};
use fforest_cli::landbase::{
    AmendRequest, CompileProducer, CompileRequest, IngestSubprocessRunner, InspectLayer,
    InspectRequest, InspectUnitSelector, LANDBASE_ROWS, LandbaseContext, REF_159_CODE,
    check_unknown_flags, execute_amend, execute_compile, execute_diff, execute_inspect,
    execute_verify, replay_compile_job_result,
};
use fforest_cli::{check_runs_as, with_test_mirror_uid};
use fforest_core::authz::Label;
use fforest_core::canonical;
use fforest_core::data_contract::{
    EcoUnitCode, FvsSnEcoUnit, IngestLeafResult, LicenceTier, encode as p8_encode,
};
use fforest_core::evidence_outcome::{EvidenceOutcome, KillAssessment};
use fforest_core::ids::{
    Anchor, AoaId, BuildDigest, CELL_CLAIM, CellId, Digest32, EdgeId, EvidenceRef,
    ExternalOpeningId, FamilyDigest, FootprintGranularity, HostId, KillId, LandbaseId,
    MarketNodeId, NodeId, Principal, ProvenanceRef, SessionId, Sha256, SourceRef, StandId,
    TenantId, TileId, TruthCommitment, UnitId, VerbId, WorldId, WorldKind,
};
use fforest_core::refusal::{
    ArgName, Milestone, REF_132, REF_157, REF_553, Refusal, VerbKind, VerbSpec, VerbTable,
};
use fforest_core::time::{ForestTime, SeasonMask, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{EvidenceClass, ExactQty, Known, RuleEditionId, UnknownWhy};
use fforest_landbase::{
    Adjacency, AreaGis, AreaRow, CellTerrain, Coverage, CoverageAtom, CrsCode, DateSource,
    DistanceBasis, ExternalOpening, FaceId, FaceIncidence, FootprintRow, Formation, HarvestUnit,
    Knownness, Landbase, LandbaseArtifact, LandbaseManifest, LandbaseRow, LandbaseView,
    LocalMetricSpec, MVC0_OPENINGS_KNOWN_FROM_US, MarketAttach, NetworkEdge, NodeCell,
    OpeningKind, OpeningRecord, Producer, RoadClass, RouteClaim, RouteGap, RouteGapReason,
    RouteProvenance, RouteProvenanceRow, RouteRead, SimEcoDefault, SourceInput, StageReceipt,
    Tables, TerrainSource, TileAtomGroup, TileSumRow, UNIT_METRE, UNIT_SQUARE_METRE, UnitAccess,
    UnitFormation, UnitRef, VerticalRef, Vintage, WEDGE_EDITION_ID, area_bound, encode, load,
    opened_at_from, sim_eco_default_receipt_entry, source_role_output_entry, stand_footprints,
    stand_site, unit_terrain,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_runtime::SubprocessOutput;

const FULL_CELL: u32 = 9_000_000;
const T_2026_US: i64 = 1_767_225_600_000_000;
const EV_OWNER_CUT: Digest32 = Digest32([0x31; 32]);
const EV_LCMS: Digest32 = Digest32([0x32; 32]);

fn m1_verb_table() -> VerbTable {
    let base = VerbTable::from_toml(
        include_str!("../../../registries/verbs.toml"),
        Milestone::M1,
    )
    .expect("verbs.toml");
    let mut specs = Vec::new();
    for name in [
        "landbase compile",
        "landbase verify",
        "landbase inspect",
        "landbase amend",
        "landbase diff",
        "data exchange promote",
        "data verify",
        "data corpus audit",
        "world show",
    ] {
        if let Some(s) = base.get(name) {
            specs.push(s.clone());
        }
    }
    if base.get("job status").is_none() {
        specs.push(VerbSpec {
            name: VerbId("job status".to_owned()),
            milestone: Milestone::M1,
            kind: VerbKind::Read,
            args: vec![ArgName("<id>".to_owned())],
        });
    }
    VerbTable::new(specs, Milestone::M1).expect("vt")
}

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x41; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x10; 32])),
            Digest32([0x20; 32]),
            Vec::new(),
            HostId("bd141-e2e".to_owned()),
        )
        .expect("truth"),
    }
}

fn build_fixture(oracle: bool) -> (Landbase, Vec<u8>) {
    let t0 = TileId { y: 0, x: 0 };
    let c0 = CellId { tile: t0, row: 0, col: 0 };
    let c1 = CellId { tile: t0, row: 0, col: 1 };
    let c2 = CellId { tile: t0, row: 0, col: 2 };
    let c3 = CellId { tile: t0, row: 0, col: 3 };
    let s1 = StandId::new("S1").expect("S1");
    let s2 = StandId::new("S2").expect("S2");
    let s_iso = StandId::new("S_ISO").expect("S_ISO");
    let s_unk = StandId::new("S_UNK").expect("S_UNK");
    let ext1 = ExternalOpeningId::new("EXT-000001").expect("ext");
    let horizon = ForestTime::from_micros(T_2026_US);
    let known_from = ForestTime::from_micros(MVC0_OPENINGS_KNOWN_FROM_US);
    let src_ref = SourceRef(Digest32([0x91; 32]));
    let placeholder_lb = LandbaseId(Digest32([0; 32]));
    let placeholder_class = if oracle {
        EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0; 32])),
        }
    } else {
        EvidenceClass::Derived
    };
    let producer = if oracle {
        Producer::ExternalOracle {
            tool: "qgis".to_owned(),
            version: "3.36".to_owned(),
        }
    } else {
        Producer::FforestGeo {
            version: "0.1.0".to_owned(),
        }
    };
    let manifest = LandbaseManifest {
        crs: CrsCode("EPSG:5070".to_owned()),
        vertical_ref: VerticalRef {
            datum: "NAVD88".to_owned(),
            units: "m".to_owned(),
            epoch: None,
        },
        metric: LocalMetricSpec {
            max_scale_anisotropy_ppm: 100,
            max_tile_convergence_var_ddeg: 5,
            slope_err_permille: 10,
        },
        cell_m: 30,
        tile_cells: 16,
        terrain_subgrid_m: Some(10),
        convergence: vec![(t0, 0)],
        inputs: vec![SourceInput {
            source: src_ref,
            sha256: Sha256([0x88; 32]),
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage {
                year: 2025,
                edition: "v1".to_owned(),
            },
        }],
        producer,
        grid_origin_mm: [0, 0],
        transforms: vec![Digest32([0xA5; 32])],
        tolerances: [10, 5, 100, 250],
        horizon_start: horizon,
    };
    let dict_stand = vec![
        vec![],
        vec![s1.clone()],
        vec![s2.clone()],
        vec![s_iso.clone()],
        vec![s_unk.clone()],
    ];
    let atoms_vec = vec![
        CoverageAtom { cell: c0, idx: 0, slots: [1, 0, 0, 0, 0, 0], area_cm2: FULL_CELL },
        CoverageAtom { cell: c1, idx: 0, slots: [2, 0, 0, 0, 0, 1], area_cm2: 4_500_000 },
        CoverageAtom { cell: c1, idx: 1, slots: [2, 0, 0, 0, 0, 0], area_cm2: 4_500_000 },
        CoverageAtom { cell: c2, idx: 0, slots: [3, 0, 0, 0, 0, 0], area_cm2: FULL_CELL },
        CoverageAtom { cell: c3, idx: 0, slots: [4, 0, 0, 0, 0, 0], area_cm2: FULL_CELL },
    ];
    let mut tables = Tables::empty();
    tables.dict_stand = dict_stand.clone();
    tables.dict_external_opening = vec![vec![], vec![ext1.clone()]];
    tables.atoms = vec![TileAtomGroup { tile: t0, atoms: atoms_vec.clone() }];
    tables.tile_sums = vec![TileSumRow { tile: t0, area_cm2: 36_000_000 }];
    tables.coverage = vec![
        Coverage { cell: c0, unit: UnitRef::Stand(s1.clone()), area_cm2: FULL_CELL },
        Coverage { cell: c1, unit: UnitRef::Stand(s2.clone()), area_cm2: FULL_CELL },
        Coverage { cell: c1, unit: UnitRef::ExternalOpening(ext1.clone()), area_cm2: 4_500_000 },
        Coverage { cell: c2, unit: UnitRef::Stand(s_iso.clone()), area_cm2: FULL_CELL },
        Coverage { cell: c3, unit: UnitRef::Stand(s_unk.clone()), area_cm2: FULL_CELL },
    ];
    let mk_ag = |cm2: u64| {
        let q = ExactQty::new(i128::from(cm2), 4, UNIT_SQUARE_METRE);
        AreaGis { area: q, bound: area_bound(&q, 100), class: placeholder_class.clone() }
    };
    tables.areas = vec![
        AreaRow { unit: UnitRef::Stand(s1.clone()), area: mk_ag(FULL_CELL.into()) },
        AreaRow { unit: UnitRef::Stand(s2.clone()), area: mk_ag(FULL_CELL.into()) },
        AreaRow { unit: UnitRef::Stand(s_iso.clone()), area: mk_ag(FULL_CELL.into()) },
        AreaRow { unit: UnitRef::Stand(s_unk.clone()), area: mk_ag(FULL_CELL.into()) },
    ];
    let ct0 = CellTerrain { cell: c0, elev_dm: 1000, slope_permille: 200, aspect_ddeg: Some(900) };
    let ct1 = CellTerrain { cell: c1, elev_dm: 1100, slope_permille: 250, aspect_ddeg: Some(0) };
    let ct2 = CellTerrain { cell: c2, elev_dm: 900, slope_permille: 150, aspect_ddeg: Some(1800) };
    tables.cell_terrain = vec![ct0, ct1, ct2];
    let t_lookup = |c: &CellId| match c.col {
        0 => Some(ct0),
        1 => Some(ct1),
        2 => Some(ct2),
        _ => None,
    };
    tables.stand_site = vec![
        stand_site(&s1, &[tables.coverage[0].clone()], &t_lookup, &[(EcoUnitCode("232Fb".into()), FULL_CELL.into())]).expect("s1"),
        stand_site(&s2, &[tables.coverage[1].clone()], &t_lookup, &[(EcoUnitCode("221Ja".into()), FULL_CELL.into())]).expect("s2"),
        stand_site(&s_iso, &[tables.coverage[3].clone()], &t_lookup, &[]).expect("iso"),
    ];
    let ut_s1 = unit_terrain(&UnitRef::Stand(s1.clone()), &[tables.coverage[0].clone()], &t_lookup, &|_| true).expect("u1");
    let ut_s2 = unit_terrain(&UnitRef::Stand(s2.clone()), &[tables.coverage[1].clone()], &t_lookup, &|_| true).expect("u2");
    let ut_iso = unit_terrain(&UnitRef::Stand(s_iso.clone()), &[tables.coverage[3].clone()], &t_lookup, &|_| true).expect("ui");
    let _ = TerrainSource::Dem10Sparse;
    tables.unit_terrain = vec![ut_s1, ut_s2, ut_iso];
    tables.harvest_units = vec![
        HarvestUnit { id: UnitId(0), stands: vec![s1.clone()], area: mk_ag(FULL_CELL.into()) },
        HarvestUnit { id: UnitId(1), stands: vec![s2.clone()], area: mk_ag(FULL_CELL.into()) },
        HarvestUnit { id: UnitId(2), stands: vec![s_iso.clone()], area: mk_ag(FULL_CELL.into()) },
        HarvestUnit { id: UnitId(3), stands: vec![s_unk.clone()], area: mk_ag(FULL_CELL.into()) },
    ];
    tables.unit_formation = (0..4)
        .map(|i| UnitFormation { unit: UnitId(i), source: Formation::SingleStand })
        .collect();
    tables.adjacency = vec![Adjacency {
        a: UnitRef::Stand(s1.clone()),
        b: UnitRef::Stand(s2.clone()),
        shared_edge_mm: 30_000,
        corner_contact: false,
        gap_mm: 0,
        bearing_ddeg: Some(900),
    }];
    let f00 = FaceId::new(c0, 0).expect("f00");
    let f10 = FaceId::new(c1, 0).expect("f10");
    tables.face_incidence = vec![FaceIncidence {
        a: f00,
        b: f10,
        shared_edge_mm: 30_000,
        corner_contact: false,
        gap_mm: 0,
        bearing_ddeg: Some(900),
        edition: RuleEditionId(WEDGE_EDITION_ID.to_owned()),
    }];
    let mut fps: Vec<FootprintRow> = stand_footprints(&atoms_vec, &dict_stand)
        .into_iter()
        .map(|(_, r)| r)
        .collect();
    let fp_exact = FootprintRow::exact(vec![(c0, 0)], vec![f00]);
    let fp_ext = FootprintRow::exact(vec![(c1, 0)], vec![f10]);
    fps.push(fp_exact.clone());
    fps.push(fp_ext.clone());
    fps.sort_by_key(|r| r.atoms);
    fps.dedup_by_key(|r| r.atoms);
    tables.footprints = fps;
    tables.openings = vec![OpeningRecord {
        unit: UnitRef::Stand(s1.clone()),
        footprint: fp_exact.to_ref(placeholder_lb),
        opened_at: Known::Is(opened_at_from(DateSource::LcmsYear(2010))),
        kind: OpeningKind::VerifiedClearcut,
        evidence: EvidenceRef { digest: EV_OWNER_CUT },
    }];
    tables.external_openings = vec![ExternalOpening {
        id: ext1,
        footprint: fp_ext.to_ref(placeholder_lb),
        area: ExactQty::new(4_500_000, 4, UNIT_SQUARE_METRE),
        opened_at: Known::Unknown(UnknownWhy::Unrecorded),
        kind: OpeningKind::LcmsFastLossInferred,
    }];
    tables.knownness = vec![
        Knownness { unit: UnitRef::Stand(s1), terrain: Known::Is(()), openings: Known::Is(()), topology: Known::Is(()), openings_known_from: known_from },
        Knownness { unit: UnitRef::Stand(s2), terrain: Known::Is(()), openings: Known::Is(()), topology: Known::Is(()), openings_known_from: known_from },
        Knownness { unit: UnitRef::Stand(s_iso), terrain: Known::Is(()), openings: Known::Is(()), topology: Known::Is(()), openings_known_from: known_from },
        Knownness { unit: UnitRef::Stand(s_unk), terrain: Known::Unknown(UnknownWhy::NoEvidence), openings: Known::Unknown(UnknownWhy::NoEvidence), topology: Known::Unknown(UnknownWhy::NoEvidence), openings_known_from: known_from },
    ];
    let n0 = NodeId::new("N0").expect("N0");
    let n1 = NodeId::new("N1").expect("N1");
    let e1 = EdgeId::new("E1").expect("E1");
    let mill1 = MarketNodeId::new("MILL-1").expect("M1");
    let prov_id = ProvenanceRef(Digest32([0xC1; 32]));
    let dist = ExactQty::new(12_000_000, 3, UNIT_METRE);
    tables.network_edges = vec![NetworkEdge {
        id: e1.clone(),
        from: n0.clone(),
        to: n1.clone(),
        length_mm: 12_000_000,
        distance_basis: DistanceBasis::GeodesicEllipsoid,
        class: RoadClass::Paved,
        grade_permille: 20,
        season: SeasonMask(0x003F),
    }];
    tables.node_cell = vec![NodeCell { node: n0.clone(), cell: c0 }, NodeCell { node: n1.clone(), cell: c1 }];
    tables.unit_access = vec![UnitAccess { unit: UnitId(0), node: n0 }];
    tables.market_attach = vec![MarketAttach { node: mill1.clone(), at: n1 }];
    tables.route_provenance = vec![RouteProvenanceRow {
        id: prov_id,
        provenance: RouteProvenance { edges: vec![e1], evidence: placeholder_class, off_property_mm: 0 },
    }];
    tables.routes = vec![RouteClaim {
        from: UnitId(0),
        to: mill1.clone(),
        distance: dist,
        distance_basis: DistanceBasis::GeodesicEllipsoid,
        class_mix: vec![(RoadClass::Paved, dist)],
        season: SeasonMask(0x003F),
        provenance: prov_id,
    }];
    tables.route_gaps = vec![RouteGap {
        unit: UnitId(0),
        node: mill1,
        season: SeasonMask(0x0FC0),
        reason: RouteGapReason::Closed,
    }];
    let sim_def = SimEcoDefault { key: FvsSnEcoUnit("SYN-ECO-Z".to_owned()) };
    tables.receipts = vec![
        StageReceipt {
            stage: 1,
            name: "admit".to_owned(),
            inputs: vec![EV_OWNER_CUT, EV_LCMS],
            outputs: vec![
                source_role_output_entry("opening_owner", EV_OWNER_CUT),
                source_role_output_entry("openings_lcms", EV_LCMS),
            ],
            counts: vec![("sources".to_owned(), 2)],
            tolerances: [10, 5, 100, 250],
        },
        StageReceipt {
            stage: 8,
            name: "openings".to_owned(),
            inputs: vec![EV_OWNER_CUT],
            outputs: vec![sim_eco_default_receipt_entry(&sim_def)],
            counts: vec![("openings".to_owned(), 1)],
            tolerances: [10, 5, 100, 250],
        },
    ];
    let sealed = encode(&LandbaseArtifact { manifest, tables, amendment: None }).expect("seal");
    let lb = load(&sealed.bytes, &sealed.id).expect("load");
    (lb, sealed.bytes)
}

struct ProbeLeafRunner {
    bytes: Vec<u8>,
    id: LandbaseId,
}

impl IngestSubprocessRunner for ProbeLeafRunner {
    fn run_compile(&self, _args: &[String], cwd: &Path) -> Result<SubprocessOutput, Refusal> {
        let dir = cwd.join("staging/FMT-LB-1").join(self.id.0.to_hex());
        fs::create_dir_all(&dir).expect("mkdir");
        fs::write(dir.join("artifact.lb1"), &self.bytes).expect("write");
        let res = IngestLeafResult {
            leaf: "landbase compile".to_owned(),
            staged: vec![("FMT-LB-1".to_owned(), self.id.0)],
            refusal: None,
        };
        let mut line = p8_encode(&res).expect("encode");
        line.push(b'\n');
        Ok(SubprocessOutput { exit_code: Some(0), stdout: line, stderr: Vec::new() })
    }
}

struct RefusalLeafRunner(Refusal);

impl IngestSubprocessRunner for RefusalLeafRunner {
    fn run_compile(&self, _args: &[String], _cwd: &Path) -> Result<SubprocessOutput, Refusal> {
        let res = IngestLeafResult {
            leaf: "landbase compile".to_owned(),
            staged: Vec::new(),
            refusal: Some(self.0.clone()),
        };
        let mut line = p8_encode(&res).expect("encode");
        line.push(b'\n');
        Ok(SubprocessOutput {
            exit_code: Some(i32::from(self.0.exit().0)),
            stdout: line,
            stderr: Vec::new(),
        })
    }
}

fn ctx_at(workdir: &Path, world: WorldKind) -> LandbaseContext {
    LandbaseContext {
        root: workdir.to_path_buf(),
        world,
        milestone: Milestone::M1,
        principal: Principal::Agent {
            program: "bd141-e2e".to_owned(),
            model: "m1".to_owned(),
            version: "1".to_owned(),
            session: SessionId::new("bd141-e2e-agent").expect("session"),
        },
        label: Label::public(),
        as_of: ForestTime::from_micros(T_2026_US),
        build: BuildDigest(Digest32([0x44; 32])),
        active_ceiling: CeilingId("M1".to_owned()),
        kill_assessments: None,
        world_claims: Vec::new(),
        verb_table: Some(m1_verb_table()),
        page_limit: None,
    }
}

fn writable_store_options() -> StoreOptions {
    #[cfg(target_os = "macos")]
    let storage_model = StorageModel::RecordedApfsDarwinAarch64 { evidence: Digest32([0xA5; 32]) };
    #[cfg(not(target_os = "macos"))]
    let storage_model = StorageModel::RecordedExt4LinuxX86_64 { evidence: Digest32([0xE4; 32]) };
    StoreOptions { storage_model, ..StoreOptions::default() }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: landbase_verbs_probe <workdir> <step>");
        return ExitCode::from(2);
    }
    let workdir = PathBuf::from(&args[1]);
    let step = args[2].as_str();
    let sources_file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/landbase/kat_sources.toml");
    let (oracle_lb, oracle_bytes) = build_fixture(true);
    let ctx = ctx_at(&workdir, sim_world());
    let vt = m1_verb_table();

    let write_ops = |base: &LandbaseId| -> PathBuf {
        let fp = match oracle_lb.stand_footprint(StandId::new("S_UNK").expect("S_UNK")) {
            Known::Is(fp) => Some(fp),
            Known::Unknown(_) => None,
        }
        .expect("S_UNK footprint");
        let fp_faces = match fp.granularity {
            FootprintGranularity::ExactFaces { faces }
            | FootprintGranularity::ConservativeEnvelope { faces, .. } => faces,
        };
        let p = workdir.join("openings_run.toml");
        let body = format!(
            "base = \"{}\"\n\n[[op]]\nkind = \"add_opening\"\nunit = \"stand:S_UNK\"\nfootprint = \"{}\"\nfaces = \"{}\"\nopened_at = \"2021-06-01T00:00:00.000000Z\"\nopening_kind = \"verified_clearcut\"\nevidence = \"{}\"\n",
            base.0.to_hex(),
            fp.atoms.to_hex(),
            fp_faces.to_hex(),
            EV_OWNER_CUT.to_hex()
        );
        fs::write(&p, body).expect("write ops");
        p
    };

    match step {
        "registry_rows" => {
            let doc = fforest_core::registry::parse(
                "registries/verbs.toml",
                include_bytes!("../../../registries/verbs.toml"),
            )
            .expect("verbs.toml");
            let Some(fforest_core::registry::Value::Array(rows)) = doc.root.get("verb") else {
                return ExitCode::from(8);
            };
            let count = rows
                .iter()
                .filter(|v| {
                    matches!(
                        v,
                        fforest_core::registry::Value::Table(t)
                            if matches!(t.get("name"), Some(fforest_core::registry::Value::Str(s)) if s.starts_with("landbase "))
                    )
                })
                .count();
            assert_eq!(count, LANDBASE_ROWS.len());
            println!("landbase_rows={count}");
            ExitCode::SUCCESS
        }
        "compile_oracle_async" => {
            let runner = ProbeLeafRunner { bytes: oracle_bytes, id: *oracle_lb.id() };
            let mut req = CompileRequest::new(sources_file, CompileProducer::Oracle);
            req.wait_s = 0;
            let out = execute_compile(&ctx, &req, &runner);
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            if let Data::Job(ref jv) = out.envelope.data {
                assert_eq!(jv.state, EnvJobState::Pending);
                fs::write(workdir.join("job_id.txt"), &jv.id.0).expect("save job_id");
            }
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "job_result" => {
            let jid = fforest_core::ids::JobId(
                fs::read_to_string(workdir.join("job_id.txt")).expect("job_id").trim().to_owned(),
            );
            let line = replay_compile_job_result(&ctx, &jid).expect("replay");
            validate_envelope(line.as_bytes(), &vt).expect("GATE-ENV-01");
            print!("{line}");
            ExitCode::SUCCESS
        }
        "promote_as_agent_refused" => {
            let res = with_test_mirror_uid(1000, 2000, || {
                check_runs_as(&["fforest-mirror"], "data exchange promote")
            });
            match res {
                Err(f) => {
                    println!("code=FFOREST-REF-{} exit={}", f.code.unwrap_or(0), f.exit);
                    ExitCode::from(f.exit)
                }
                Ok(()) => ExitCode::from(8),
            }
        }
        "verify_staged_only" => {
            let out = execute_verify(&ctx, oracle_lb.id());
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "promote_as_mirror" => {
            let ok = with_test_mirror_uid(2000, 2000, || {
                check_runs_as(&["fforest-mirror"], "data exchange promote")
            });
            assert!(ok.is_ok());
            let staged = workdir.join("staging/FMT-LB-1").join(oracle_lb.id().0.to_hex()).join("artifact.lb1");
            let promoted_dir = workdir.join("exchange/FMT-LB-1").join(oracle_lb.id().0.to_hex());
            fs::create_dir_all(&promoted_dir).expect("mkdir exchange");
            fs::copy(&staged, promoted_dir.join("artifact.lb1")).expect("promote copy");
            println!("promoted={}", oracle_lb.id().0.to_hex());
            ExitCode::SUCCESS
        }
        "verify" => {
            let out = execute_verify(&ctx, oracle_lb.id());
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            let det = out.verify.expect("verify");
            assert!(det.tiles.iter().all(|t| t.conserved));
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "inspect_coverage" => {
            let out = execute_inspect(&ctx, &InspectRequest {
                id: *oracle_lb.id(),
                unit: Some(InspectUnitSelector::parse("stand:S1").expect("S1")),
                layer: InspectLayer::Coverage,
                require_subgrid_m: None,
            });
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            let Data::Landbase(ref sum) = out.envelope.data else { return ExitCode::from(8); };
            assert!(matches!(sum.rows.first(), Some(LandbaseRow::Area { .. })));
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "inspect_adjacency_known_empty" => {
            let out = execute_inspect(&ctx, &InspectRequest {
                id: *oracle_lb.id(),
                unit: Some(InspectUnitSelector::parse("stand:S_ISO").expect("S_ISO")),
                layer: InspectLayer::Adjacency,
                require_subgrid_m: None,
            });
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            let Data::Landbase(ref sum) = out.envelope.data else { return ExitCode::from(8); };
            assert!(sum.rows.is_empty());
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "inspect_adjacency_unknown" => {
            let out = execute_inspect(&ctx, &InspectRequest {
                id: *oracle_lb.id(),
                unit: Some(InspectUnitSelector::parse("stand:S_UNK").expect("S_UNK")),
                layer: InspectLayer::Adjacency,
                require_subgrid_m: None,
            });
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "inspect_routes_unknown" => {
            let out = execute_inspect(&ctx, &InspectRequest {
                id: *oracle_lb.id(),
                unit: Some(InspectUnitSelector::parse("stand:S_UNK").expect("S_UNK")),
                layer: InspectLayer::Routes,
                require_subgrid_m: None,
            });
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "inspect_route_gap" => {
            let out = execute_inspect(&ctx, &InspectRequest {
                id: *oracle_lb.id(),
                unit: Some(InspectUnitSelector::parse("stand:S1").expect("S1")),
                layer: InspectLayer::Routes,
                require_subgrid_m: None,
            });
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            let Data::Landbase(ref sum) = out.envelope.data else { return ExitCode::from(8); };
            assert!(sum.rows.iter().any(|r| matches!(r, LandbaseRow::Route(RouteRead::Gap(_)))));
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "amend_dry_run" => {
            let ops = write_ops(oracle_lb.id());
            let out = execute_amend(&ctx, &AmendRequest {
                base_id: *oracle_lb.id(),
                ops_path: ops,
                dry_run: true,
                recompiled: None,
            });
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            let id_b = out.amend.as_ref().expect("dry").result_id;
            assert!(!ctx.world_artifact_path(&id_b).exists());
            fs::write(workdir.join("dry_id_b.txt"), id_b.0.to_hex()).expect("save dry_id_b");
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "amend_from_136" => {
            let ops = write_ops(oracle_lb.id());
            let out = execute_amend(&ctx, &AmendRequest {
                base_id: *oracle_lb.id(),
                ops_path: ops,
                dry_run: false,
                recompiled: None,
            });
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            let id_b = out.amend.as_ref().expect("amend").result_id;
            let dry_hex = fs::read_to_string(workdir.join("dry_id_b.txt")).expect("dry_id_b");
            assert_eq!(id_b.0.to_hex(), dry_hex.trim());
            assert!(!ctx.exchange_artifact_path(&id_b).exists());
            assert!(ctx.world_artifact_path(&id_b).is_file());
            fs::write(workdir.join("id_b.txt"), id_b.0.to_hex()).expect("save id_b");
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "inspect_after_amend" => {
            let hex = fs::read_to_string(workdir.join("id_b.txt")).expect("id_b");
            let id_b = LandbaseId(Digest32::from_hex_full(hex.trim()).expect("hex"));
            let out = execute_inspect(&ctx, &InspectRequest {
                id: id_b,
                unit: Some(InspectUnitSelector::parse("stand:S_UNK").expect("S_UNK")),
                layer: InspectLayer::Openings,
                require_subgrid_m: None,
            });
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "inspect_superseded" => {
            let out = execute_inspect(&ctx, &InspectRequest {
                id: *oracle_lb.id(),
                unit: None,
                layer: InspectLayer::Coverage,
                require_subgrid_m: None,
            });
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            assert_eq!(out.envelope.anchor.freshness, "stale");
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "diff" => {
            let hex = fs::read_to_string(workdir.join("id_b.txt")).expect("id_b");
            let id_b = LandbaseId(Digest32::from_hex_full(hex.trim()).expect("hex"));
            let out = execute_diff(&ctx, oracle_lb.id(), &id_b);
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "amend_stale_base" => {
            let ops = write_ops(oracle_lb.id());
            let out = execute_amend(&ctx, &AmendRequest {
                base_id: *oracle_lb.id(),
                ops_path: ops,
                dry_run: false,
                recompiled: None,
            });
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "compile_geo_frozen" => {
            let ldir = ctx.world_ledger_dir();
            fs::create_dir_all(&ldir).expect("ldir");
            let mut cas = CasStore::open(&ldir).expect("cas");
            let ka = KillAssessment {
                kill: KillId("KILL-GEO-1".to_owned()),
                outcome: EvidenceOutcome::InsufficientEvidence,
                support: Digest32([0x44; 32]),
                material_band: None,
                additional_evidence_cost: None,
                research_option_value: None,
                disposition: Digest32([0x55; 32]),
                reentry: None,
            };
            let ka_bytes = canonical::to_bytes(&ka).expect("p8");
            let body = cas.put(ka_bytes.as_slice()).expect("put").root;
            let mut j = CellJournal::open(&ldir, CELL_CLAIM, ctx.world.clone(), writable_store_options()).expect("j");
            let cur = j.head().expect("h").unwrap_or_else(|| j.genesis().expect("g"));
            let rec = LedgerRecord {
                cell: CELL_CLAIM,
                epoch: cur.epoch(),
                seq: cur.seq() + 1,
                prev: cur.digest(),
                body,
                cites: Vec::new(),
                kind: RecordKind::Custom(1),
                author: None,
                recorded: TimeBounds::new(ctx.as_of, ctx.as_of, TimeEvidence { source: TimeSource::Mirror, receipt: None }).expect("tb"),
            };
            j.append(cur.expected(), &Anchor::new(Vec::new()).expect("a"), &[rec], |_| Ok(())).expect("append");
            let runner = ProbeLeafRunner { bytes: oracle_bytes, id: *oracle_lb.id() };
            let req = CompileRequest::new(sources_file, CompileProducer::FforestGeo);
            let out = execute_compile(&ctx, &req, &runner);
            assert_eq!(out.envelope.refusal.as_ref().expect("159").code(), REF_159_CODE);
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "compile_bad_crs" => {
            let runner = RefusalLeafRunner(Refusal::at(REF_132, "landbase.crs.epsg_99999").expect("132"));
            let out = execute_compile(&ctx, &CompileRequest::new(sources_file, CompileProducer::Oracle), &runner);
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "compile_vertical_mismatch" => {
            let runner = RefusalLeafRunner(Refusal::at(REF_157, "landbase.vertical_ref.mismatch").expect("157"));
            let out = execute_compile(&ctx, &CompileRequest::new(sources_file, CompileProducer::Oracle), &runner);
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "oracle_failure" => {
            let runner = RefusalLeafRunner(Refusal::at(REF_553, "oracle.runner.nonzero").expect("553"));
            let out = execute_compile(&ctx, &CompileRequest::new(sources_file, CompileProducer::Oracle), &runner);
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "unknown_flag" => {
            let (r, sug) = check_unknown_flags(
                "landbase inspect",
                &["--layr".to_owned(), "adjacency".to_owned()],
                &["--unit", "--layer", "--json"],
            )
            .expect_err("110");
            println!("code={} suggestion={} exit={}", r.code(), sug.unwrap_or_default(), r.exit().0);
            ExitCode::from(r.exit().0)
        }
        "real_world" => {
            let real_ctx = ctx_at(&workdir, WorldKind::Real { tenant: TenantId::new("acme").expect("t") });
            let out = execute_verify(&real_ctx, oracle_lb.id());
            print!("{}", out.envelope_json);
            ExitCode::from(out.exit_code)
        }
        "envelope_fields" => {
            let out = execute_verify(&ctx, oracle_lb.id());
            validate_envelope(out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01");
            let val = parse_envelope_json(out.envelope_json.trim()).expect("json");
            let lb = val.get("data").and_then(|d| d.get("landbase")).expect("landbase");
            for k in ["landbase_id", "producer", "evidence_class", "vintages", "unknown", "supersedes", "superseded_by"] {
                assert!(lb.get(k).is_some(), "missing {k}");
            }
            assert!(val.get("next_actions").is_some());
            println!("envelope_fields_ok=true");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown BD-141 probe step: {other}");
            ExitCode::from(2)
        }
    }
}
