#![forbid(unsafe_code)]
//! Integration tests for §13.7 Landbase CLI verbs (`BD-141`):
//! `fforest landbase compile`, `verify`, `inspect`, `amend`, `diff`, `FMT-ENV-1`
//! `Data::Landbase(LandbaseSummary)`, `KILL-GEO-1` (`FFOREST-REF-159`), `135`/`136`/`138`
//! `fix_cmd` templates, and `B3D-WP-09-33` `brief` discovery keys.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use fforest_cli::brief::{BRIEF_ROWS, BriefSubjectKind};
use fforest_cli::doctor::{KILL_GEO_1, KILL_GEO_1_REASON};
use fforest_cli::envelope::{
    CeilingId, Data, EnvJobState, Fallback, Status, parse_envelope_json,
    validate as validate_envelope,
};
use fforest_cli::landbase::{
    AmendRequest, ClaimDisposition, CompileProducer, CompileRequest, FIX_CMD_135_TEMPLATE,
    FIX_CMD_136_TEMPLATE, FIX_CMD_138_TEMPLATE, IngestSubprocessRunner, InspectLayer,
    InspectRequest, InspectUnitSelector, LANDBASE_ROWS, LandbaseContext, REF_159_CODE,
    REF_159_FIX_HINT, WorldClaimRef, build_landbase_amend_refusal, check_unknown_flags,
    execute_amend, execute_compile, execute_diff, execute_inspect, execute_verify,
    replay_compile_job_result,
};
use fforest_cli::refusal_render::{RenderContext, RenderRegistry, render_refusal};
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::{
    EcoUnitCode, FvsSnEcoUnit, IngestLeafResult, LicenceTier, encode as p8_encode,
};
use fforest_core::evidence_outcome::{EvidenceOutcome, KillAssessment};
use fforest_core::ids::{
    Anchor, AoaId, BuildDigest, CELL_CLAIM, ClaimId, Digest32, EdgeId, EvidenceRef,
    ExternalOpeningId, FamilyDigest, FootprintGranularity, HostId, KillId, LandbaseId,
    MarketNodeId, NodeId, Principal, ProvenanceRef, SessionId, Sha256, SourceRef, StandId,
    TenantId, TileId, TruthCommitment, UnitId, VerbId, WorldId, WorldKind,
};
use fforest_core::refusal::{
    Arg, ArgName, ExitCode, InputNeed, Milestone, REF_110, REF_119, REF_130, REF_131, REF_132,
    REF_135, REF_136, REF_138, REF_157, REF_158, REF_218, REF_256, REF_258, REF_267, REF_308,
    REF_322, REF_526, REF_527, REF_553, Refusal, VerbKind, VerbSpec, VerbTable,
    row as refusal_row,
};
use fforest_core::time::{ForestTime, SeasonMask, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{EvidenceClass, ExactQty, Known, RuleEditionId, UnknownWhy};
use fforest_landbase::{
    Adjacency, AreaGis, AreaRow, CellTerrain, Coverage, CoverageAtom, CrsCode, DateSource,
    DistanceBasis, ExternalOpening, FaceId, FaceIncidence, FootprintRow, Formation, HarvestUnit,
    Knownness, Landbase, LandbaseAmendment, LandbaseArtifact, LandbaseManifest, LandbaseRow,
    LandbaseView, LocalMetricSpec, MVC0_OPENINGS_KNOWN_FROM_US, MarketAttach, NetworkEdge,
    NodeCell,
    OpeningKind, OpeningRecord, Producer, RecompiledTiles, RoadClass, RouteClaim, RouteGap,
    RouteGapReason, RouteProvenance, RouteProvenanceRow, RouteRead, SimEcoDefault, SourceInput,
    StageReceipt, StandSite, Tables, TerrainClass, TerrainSource, TileAtomGroup, TileSumRow,
    UNIT_METRE, UNIT_SQUARE_METRE, UnitAccess, UnitChangeKind, UnitFormation, UnitRef,
    UnitTerrain, VerticalRef, Vintage, WEDGE_EDITION_ID, area_bound, encode, load, opened_at_from,
    sim_eco_default_receipt_entry, source_role_output_entry, stand_footprints, stand_site,
    unit_terrain,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_ledger::ledger::{LedgerRecord, RecordKind};
use fforest_runtime::SubprocessOutput;

const FULL_CELL: u32 = 9_000_000;
const T_2026_US: i64 = 1_767_225_600_000_000;
const TRANSFORM_STAND: Digest32 = Digest32([0xA5; 32]);
const EV_OWNER_CUT: Digest32 = Digest32([0x31; 32]);
const EV_LCMS: Digest32 = Digest32([0x32; 32]);
const EV_UNREGISTERED: Digest32 = Digest32([0x39; 32]);

fn temp_dir(tag: &str) -> PathBuf {
    static CTR: AtomicUsize = AtomicUsize::new(0);
    let n = CTR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "fforest_bd141_{tag}_{}_{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir temp_dir");
    dir
}

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/landbase")
        .join(name)
}

fn sim_world(byte: u8) -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([byte; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x10; 32])),
            Digest32([0x20; 32]),
            Vec::new(),
            HostId("bd141-test".to_owned()),
        )
        .expect("truth"),
    }
}

fn m1_verb_table() -> VerbTable {
    let base = VerbTable::from_toml(
        include_str!("../../../registries/verbs.toml"),
        Milestone::M1,
    )
    .expect("embedded verbs.toml at M1");
    let mut specs: Vec<VerbSpec> = Vec::new();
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
    VerbTable::new(specs, Milestone::M1).expect("m1 verb table")
}

fn make_ctx(root: PathBuf, world: WorldKind, milestone: Milestone) -> LandbaseContext {
    LandbaseContext {
        root,
        world,
        milestone,
        principal: Principal::Agent {
            program: "bd141-cli".to_owned(),
            model: "m1".to_owned(),
            version: "1".to_owned(),
            session: SessionId::new("bd141-agent").expect("session"),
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

fn build_test_landbase(oracle: bool) -> (Landbase, Vec<u8>) {
    let t0 = TileId { y: 0, x: 0 };
    let cell = |col: u16| fforest_core::ids::CellId {
        tile: t0,
        row: 0,
        col,
    };
    let c0 = cell(0);
    let c1 = cell(1);
    let c2 = cell(2);
    let c3 = cell(3);
    let c4 = cell(4);

    let s1 = StandId::new("S1").expect("S1");
    let s2 = StandId::new("S2").expect("S2");
    let s_iso = StandId::new("S_ISO").expect("S_ISO");
    let s_steep = StandId::new("S_STEEP").expect("S_STEEP");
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
        transforms: vec![TRANSFORM_STAND],
        tolerances: [10, 5, 100, 250],
        horizon_start: horizon,
    };

    let dict_stand = vec![
        vec![],
        vec![s1.clone()],
        vec![s2.clone()],
        vec![s_iso.clone()],
        vec![s_steep.clone()],
        vec![s_unk.clone()],
    ];
    let atoms_vec = vec![
        CoverageAtom {
            cell: c0,
            idx: 0,
            slots: [1, 0, 0, 0, 0, 0],
            area_cm2: 4_000_000,
        },
        CoverageAtom {
            cell: c0,
            idx: 1,
            slots: [1, 0, 0, 0, 0, 0],
            area_cm2: 5_000_000,
        },
        CoverageAtom {
            cell: c1,
            idx: 0,
            slots: [2, 0, 0, 0, 0, 1],
            area_cm2: 4_500_000,
        },
        CoverageAtom {
            cell: c1,
            idx: 1,
            slots: [2, 0, 0, 0, 0, 0],
            area_cm2: 4_500_000,
        },
        CoverageAtom {
            cell: c2,
            idx: 0,
            slots: [3, 0, 0, 0, 0, 0],
            area_cm2: FULL_CELL,
        },
        CoverageAtom {
            cell: c3,
            idx: 0,
            slots: [5, 0, 0, 0, 0, 0],
            area_cm2: FULL_CELL,
        },
        CoverageAtom {
            cell: c4,
            idx: 0,
            slots: [4, 0, 0, 0, 0, 0],
            area_cm2: FULL_CELL,
        },
    ];

    let mut tables = Tables::empty();
    tables.dict_stand = dict_stand.clone();
    tables.dict_external_opening = vec![vec![], vec![ext1.clone()]];
    tables.atoms = vec![TileAtomGroup {
        tile: t0,
        atoms: atoms_vec.clone(),
    }];
    tables.tile_sums = vec![TileSumRow {
        tile: t0,
        area_cm2: 45_000_000,
    }];
    tables.coverage = vec![
        Coverage {
            cell: c0,
            unit: UnitRef::Stand(s1.clone()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: c1,
            unit: UnitRef::Stand(s2.clone()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: c1,
            unit: UnitRef::ExternalOpening(ext1.clone()),
            area_cm2: 4_500_000,
        },
        Coverage {
            cell: c2,
            unit: UnitRef::Stand(s_iso.clone()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: c3,
            unit: UnitRef::Stand(s_unk.clone()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: c4,
            unit: UnitRef::Stand(s_steep.clone()),
            area_cm2: FULL_CELL,
        },
    ];

    let mk_ag = |cm2: u64| {
        let q = ExactQty::new(i128::from(cm2), 4, UNIT_SQUARE_METRE);
        let b = area_bound(&q, 100);
        AreaGis {
            area: q,
            bound: b,
            class: placeholder_class.clone(),
        }
    };
    tables.areas = vec![
        AreaRow {
            unit: UnitRef::Stand(s1.clone()),
            area: mk_ag(9_000_000),
        },
        AreaRow {
            unit: UnitRef::Stand(s2.clone()),
            area: mk_ag(9_000_000),
        },
        AreaRow {
            unit: UnitRef::Stand(s_iso.clone()),
            area: mk_ag(9_000_000),
        },
        AreaRow {
            unit: UnitRef::Stand(s_steep.clone()),
            area: mk_ag(9_000_000),
        },
        AreaRow {
            unit: UnitRef::Stand(s_unk.clone()),
            area: mk_ag(9_000_000),
        },
    ];

    let ct0 = CellTerrain {
        cell: c0,
        elev_dm: 1000,
        slope_permille: 200,
        aspect_ddeg: Some(900),
    };
    let ct1 = CellTerrain {
        cell: c1,
        elev_dm: 1100,
        slope_permille: 300,
        aspect_ddeg: Some(0),
    };
    let ct2 = CellTerrain {
        cell: c2,
        elev_dm: 900,
        slope_permille: 150,
        aspect_ddeg: Some(1800),
    };
    let ct4 = CellTerrain {
        cell: c4,
        elev_dm: 1400,
        slope_permille: 600,
        aspect_ddeg: Some(2700),
    };
    tables.cell_terrain = vec![ct0, ct1, ct2, ct4];
    let t_lookup = |c: &fforest_core::ids::CellId| -> Option<CellTerrain> {
        match c.col {
            0 => Some(ct0),
            1 => Some(ct1),
            2 => Some(ct2),
            4 => Some(ct4),
            _ => None,
        }
    };
    let site_s1: StandSite = stand_site(
        &s1,
        &[tables.coverage[0].clone()],
        &t_lookup,
        &[(EcoUnitCode("232Fb".to_owned()), u64::from(FULL_CELL))],
    )
    .expect("site s1");
    let site_s2 = stand_site(
        &s2,
        &[tables.coverage[1].clone()],
        &t_lookup,
        &[(EcoUnitCode("221Ja".to_owned()), u64::from(FULL_CELL))],
    )
    .expect("site s2");
    let site_iso = stand_site(&s_iso, &[tables.coverage[3].clone()], &t_lookup, &[])
        .expect("site iso");
    let site_steep = stand_site(&s_steep, &[tables.coverage[5].clone()], &t_lookup, &[])
        .expect("site steep");
    tables.stand_site = vec![site_s1, site_s2, site_iso, site_steep];

    let ut_s1: UnitTerrain = unit_terrain(
        &UnitRef::Stand(s1.clone()),
        &[tables.coverage[0].clone()],
        &t_lookup,
        &|_| true,
    )
    .expect("ut s1");
    let ut_s2 = unit_terrain(
        &UnitRef::Stand(s2.clone()),
        &[tables.coverage[1].clone()],
        &t_lookup,
        &|_| true,
    )
    .expect("ut s2");
    let ut_iso = unit_terrain(
        &UnitRef::Stand(s_iso.clone()),
        &[tables.coverage[3].clone()],
        &t_lookup,
        &|_| true,
    )
    .expect("ut iso");
    // S_STEEP has Dem30 (no 10 m sparse subgrid) -> triggers 138 when 10 m subgrid required!
    let ut_steep = unit_terrain(
        &UnitRef::Stand(s_steep.clone()),
        &[tables.coverage[5].clone()],
        &t_lookup,
        &|_| false,
    )
    .expect("ut steep");
    assert_eq!(ut_s1.class, TerrainClass::Ground);
    assert_eq!(ut_s1.source, TerrainSource::Dem10Sparse);
    assert_eq!(ut_steep.source, TerrainSource::Dem30);
    tables.unit_terrain = vec![ut_s1, ut_s2, ut_iso, ut_steep];

    tables.harvest_units = vec![
        HarvestUnit {
            id: UnitId(0),
            stands: vec![s1.clone()],
            area: mk_ag(9_000_000),
        },
        HarvestUnit {
            id: UnitId(1),
            stands: vec![s2.clone()],
            area: mk_ag(9_000_000),
        },
        HarvestUnit {
            id: UnitId(2),
            stands: vec![s_iso.clone(), s_steep.clone()],
            area: mk_ag(18_000_000),
        },
        HarvestUnit {
            id: UnitId(3),
            stands: vec![s_unk.clone()],
            area: mk_ag(9_000_000),
        },
    ];
    tables.unit_formation = vec![
        UnitFormation {
            unit: UnitId(0),
            source: Formation::SingleStand,
        },
        UnitFormation {
            unit: UnitId(1),
            source: Formation::SingleStand,
        },
        UnitFormation {
            unit: UnitId(2),
            source: Formation::OwnerLayer { source: src_ref },
        },
        UnitFormation {
            unit: UnitId(3),
            source: Formation::SingleStand,
        },
    ];
    tables.adjacency = vec![Adjacency {
        a: UnitRef::Stand(s1.clone()),
        b: UnitRef::Stand(s2.clone()),
        shared_edge_mm: 30_000,
        corner_contact: false,
        gap_mm: 0,
        bearing_ddeg: Some(900),
    }];
    let f00 = FaceId::new(c0, 0).expect("f00");
    let f01 = FaceId::new(c0, 1).expect("f01");
    let f10 = FaceId::new(c1, 0).expect("f10");
    tables.face_incidence = vec![FaceIncidence {
        a: f00,
        b: f01,
        shared_edge_mm: 30_000,
        corner_contact: false,
        gap_mm: 0,
        bearing_ddeg: Some(900),
        edition: RuleEditionId(WEDGE_EDITION_ID.to_owned()),
    }];

    let mut fps: Vec<FootprintRow> = stand_footprints(&atoms_vec, &dict_stand)
        .into_iter()
        .map(|(_, row)| row)
        .collect();
    let fp_exact = FootprintRow::exact(vec![(c0, 0)], vec![f00]);
    let fp_env = FootprintRow::conservative(vec![(c0, 1)], vec![f01], 50_000);
    let fp_ext = FootprintRow::exact(vec![(c1, 0)], vec![f10]);
    fps.push(fp_exact.clone());
    fps.push(fp_env.clone());
    fps.push(fp_ext.clone());
    fps.sort_by_key(|r| r.atoms);
    fps.dedup_by_key(|r| r.atoms);
    tables.footprints = fps;

    tables.openings = vec![
        OpeningRecord {
            unit: UnitRef::Stand(s1.clone()),
            footprint: fp_exact.to_ref(placeholder_lb),
            opened_at: Known::Is(opened_at_from(DateSource::LcmsYear(2010))),
            kind: OpeningKind::VerifiedClearcut,
            evidence: EvidenceRef {
                digest: EV_OWNER_CUT,
            },
        },
        OpeningRecord {
            unit: UnitRef::Stand(s1.clone()),
            footprint: fp_env.to_ref(placeholder_lb),
            opened_at: Known::Unknown(UnknownWhy::Unrecorded),
            kind: OpeningKind::LcmsFastLossInferred,
            evidence: EvidenceRef { digest: EV_LCMS },
        },
    ];
    tables.external_openings = vec![ExternalOpening {
        id: ext1,
        footprint: fp_ext.to_ref(placeholder_lb),
        area: ExactQty::new(4_500_000, 4, UNIT_SQUARE_METRE),
        opened_at: Known::Unknown(UnknownWhy::Unrecorded),
        kind: OpeningKind::LcmsFastLossInferred,
    }];
    tables.knownness = vec![
        Knownness {
            unit: UnitRef::Stand(s1),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: known_from,
        },
        Knownness {
            unit: UnitRef::Stand(s2),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: known_from,
        },
        Knownness {
            unit: UnitRef::Stand(s_iso),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: known_from,
        },
        Knownness {
            unit: UnitRef::Stand(s_steep),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: known_from,
        },
        Knownness {
            unit: UnitRef::Stand(s_unk),
            terrain: Known::Unknown(UnknownWhy::NoEvidence),
            openings: Known::Unknown(UnknownWhy::NoEvidence),
            topology: Known::Unknown(UnknownWhy::NoEvidence),
            openings_known_from: known_from,
        },
    ];

    let n0 = NodeId::new("N0").expect("N0");
    let n1 = NodeId::new("N1").expect("N1");
    let e1 = EdgeId::new("E1").expect("E1");
    let mill1 = MarketNodeId::new("MILL-1").expect("MILL-1");
    let mill2 = MarketNodeId::new("MILL-2").expect("MILL-2");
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
    tables.node_cell = vec![
        NodeCell {
            node: n0.clone(),
            cell: c0,
        },
        NodeCell {
            node: n1.clone(),
            cell: c1,
        },
    ];
    tables.unit_access = vec![UnitAccess {
        unit: UnitId(0),
        node: n0,
    }];
    tables.market_attach = vec![MarketAttach {
        node: mill1.clone(),
        at: n1,
    }];
    tables.route_provenance = vec![RouteProvenanceRow {
        id: prov_id,
        provenance: RouteProvenance {
            edges: vec![e1],
            evidence: placeholder_class,
            off_property_mm: 0,
        },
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
    tables.route_gaps = vec![
        RouteGap {
            unit: UnitId(0),
            node: mill1,
            season: SeasonMask(0x0FC0),
            reason: RouteGapReason::Closed,
        },
        RouteGap {
            unit: UnitId(0),
            node: mill2,
            season: SeasonMask(0x0FFF),
            reason: RouteGapReason::Unattached,
        },
    ];

    let sim_def = SimEcoDefault {
        key: FvsSnEcoUnit("SYN-ECO-Z".to_owned()),
    };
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
            inputs: vec![EV_OWNER_CUT, EV_LCMS],
            outputs: vec![sim_eco_default_receipt_entry(&sim_def)],
            counts: vec![("openings".to_owned(), 2)],
            tolerances: [10, 5, 100, 250],
        },
        StageReceipt {
            stage: 9,
            name: "routes".to_owned(),
            inputs: vec![],
            outputs: vec![],
            counts: vec![("claims".to_owned(), 1), ("gaps".to_owned(), 2)],
            tolerances: [10, 5, 100, 250],
        },
    ];

    let art = LandbaseArtifact {
        manifest,
        tables,
        amendment: None,
    };
    let sealed = encode(&art).expect("seal test landbase");
    let lb = load(&sealed.bytes, &sealed.id).expect("load test landbase");
    (lb, sealed.bytes)
}

fn promote_to_exchange(root: &Path, id: &LandbaseId, bytes: &[u8]) {
    let dir = root.join("exchange/FMT-LB-1").join(id.0.to_hex());
    fs::create_dir_all(&dir).expect("mkdir exchange");
    fs::write(dir.join("artifact.lb1"), bytes).expect("write exchange artifact");
}

struct StagingLeafRunner {
    oracle_bytes: Vec<u8>,
    oracle_id: LandbaseId,
    geo_bytes: Vec<u8>,
    geo_id: LandbaseId,
    calls: AtomicUsize,
}

impl IngestSubprocessRunner for StagingLeafRunner {
    fn run_compile(
        &self,
        args: &[String],
        cwd: &Path,
    ) -> Result<SubprocessOutput, Refusal> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let is_geo = args.windows(2).any(|w| w[0] == "--producer" && w[1] == "fforest-geo");
        let (id, bytes) = if is_geo {
            (self.geo_id, &self.geo_bytes)
        } else {
            (self.oracle_id, &self.oracle_bytes)
        };
        let dir = cwd.join("staging/FMT-LB-1").join(id.0.to_hex());
        fs::create_dir_all(&dir).expect("mkdir staging");
        fs::write(dir.join("artifact.lb1"), bytes).expect("write staging");
        let res = IngestLeafResult {
            leaf: "landbase compile".to_owned(),
            staged: vec![("FMT-LB-1".to_owned(), id.0)],
            refusal: None,
        };
        let mut line = p8_encode(&res).expect("encode IngestLeafResult");
        line.push(b'\n');
        Ok(SubprocessOutput {
            exit_code: Some(0),
            stdout: line,
            stderr: Vec::new(),
        })
    }
}

struct FixedStdoutRunner {
    stdout: Vec<u8>,
    exit_code: i32,
}

impl IngestSubprocessRunner for FixedStdoutRunner {
    fn run_compile(
        &self,
        _args: &[String],
        _cwd: &Path,
    ) -> Result<SubprocessOutput, Refusal> {
        Ok(SubprocessOutput {
            exit_code: Some(self.exit_code),
            stdout: self.stdout.clone(),
            stderr: Vec::new(),
        })
    }
}

fn writable_store_options() -> StoreOptions {
    #[cfg(target_os = "macos")]
    let storage_model = StorageModel::RecordedApfsDarwinAarch64 {
        evidence: Digest32([0xA5; 32]),
    };
    #[cfg(not(target_os = "macos"))]
    let storage_model = StorageModel::RecordedExt4LinuxX86_64 {
        evidence: Digest32([0xE4; 32]),
    };
    StoreOptions {
        storage_model,
        ..StoreOptions::default()
    }
}

fn append_kill_assessment(ctx: &LandbaseContext, outcome: EvidenceOutcome) {
    let dir = ctx.world_ledger_dir();
    fs::create_dir_all(&dir).expect("mkdir ledger");
    let mut cas = CasStore::open(&dir).expect("cas");
    let ka = KillAssessment {
        kill: KillId(KILL_GEO_1.to_owned()),
        outcome,
        support: Digest32([0x44; 32]),
        material_band: None,
        additional_evidence_cost: None,
        research_option_value: None,
        disposition: Digest32([0x55; 32]),
        reentry: None,
    };
    let ka_bytes = canonical::to_bytes(&ka).expect("ka p8");
    let body = cas.put(ka_bytes.as_slice()).expect("put ka").root;
    let mut journal =
        CellJournal::open(&dir, CELL_CLAIM, ctx.world.clone(), writable_store_options())
            .expect("open journal");
    let cur = journal
        .head()
        .expect("head")
        .unwrap_or_else(|| journal.genesis().expect("genesis"));
    let rec = LedgerRecord {
        cell: CELL_CLAIM,
        epoch: cur.epoch(),
        seq: cur.seq() + 1,
        prev: cur.digest(),
        body,
        cites: Vec::new(),
        kind: RecordKind::Custom(1),
        author: None,
        recorded: TimeBounds::new(
            ctx.as_of,
            ctx.as_of,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .expect("tb"),
    };
    let empty_anchor = Anchor::new(Vec::new()).expect("anchor");
    journal
        .append(cur.expected(), &empty_anchor, &[rec], |_| Ok(()))
        .expect("append ka");
}

fn write_openings_ops_for(
    dir: &Path,
    name: &str,
    lb: &Landbase,
    base: &LandbaseId,
    ev: Digest32,
    kind: &str,
) -> PathBuf {
    let Known::Is(fp) = lb.stand_footprint(StandId::new("S_UNK").expect("S_UNK")) else {
        panic!("S_UNK footprint");
    };
    let fp_faces = match fp.granularity {
        FootprintGranularity::ExactFaces { faces }
        | FootprintGranularity::ConservativeEnvelope { faces, .. } => faces,
    };
    let toml = format!(
        "base = \"{}\"\n\n[[op]]\nkind = \"add_opening\"\nunit = \"stand:S_UNK\"\nfootprint = \"{}\"\nfaces = \"{}\"\nopened_at = \"2021-06-01T00:00:00.000000Z\"\nopening_kind = \"{kind}\"\nevidence = \"{}\"\n",
        base.0.to_hex(),
        fp.atoms.to_hex(),
        fp_faces.to_hex(),
        ev.to_hex()
    );
    let p = dir.join(name);
    fs::write(&p, toml).expect("write ops");
    p
}

#[test]
fn landbase_rows_registered() {
    assert_eq!(LANDBASE_ROWS.len(), 5);
    let verbs_toml = include_str!("../../../registries/verbs.toml");
    let doc = fforest_core::registry::parse("registries/verbs.toml", verbs_toml.as_bytes())
        .expect("verbs.toml parses in §30.6 subset");
    let Some(fforest_core::registry::Value::Array(rows)) = doc.root.get("verb") else {
        panic!("expected [[verb]] array");
    };
    let mut found = Vec::new();
    for item in rows {
        let fforest_core::registry::Value::Table(t) = item else {
            continue;
        };
        let Some(fforest_core::registry::Value::Str(name)) = t.get("name") else {
            continue;
        };
        if name.starts_with("landbase ") {
            found.push((name.clone(), t));
        }
    }
    assert_eq!(found.len(), 5, "exactly five landbase rows registered");
    for spec in &LANDBASE_ROWS {
        let (_, tbl) = found
            .iter()
            .find(|(n, _)| n == spec.name)
            .unwrap_or_else(|| panic!("missing verb row {}", spec.name));
        let get_str = |k: &str| match tbl.get(k) {
            Some(fforest_core::registry::Value::Str(s)) => s.as_str(),
            other => panic!("expected str for {k} on {}, got {other:?}", spec.name),
        };
        assert_eq!(get_str("cluster"), spec.cluster);
        assert_eq!(get_str("milestone"), "M1");
        assert_eq!(
            VerbKind::parse(get_str("kind")).expect("kind"),
            spec.kind
        );
        assert_eq!(get_str("action_class"), spec.action_class);
        assert_eq!(get_str("latency_class"), spec.latency_class);
        assert_eq!(get_str("dry_run"), spec.dry_run);
        assert_eq!(get_str("idempotency"), spec.idempotency);
        let Some(fforest_core::registry::Value::Int(timeout)) = tbl.get("default_timeout_s") else {
            panic!("timeout");
        };
        assert_eq!(*timeout, i64::from(spec.default_timeout_s));
        let Some(fforest_core::registry::Value::Bool(pag)) = tbl.get("pagination_supported") else {
            panic!("pagination");
        };
        assert_eq!(*pag, spec.pagination_supported);
        let Some(fforest_core::registry::Value::Array(refs)) = tbl.get("refusals") else {
            panic!("refusals");
        };
        let ref_strs: Vec<&str> = refs
            .iter()
            .map(|v| match v {
                fforest_core::registry::Value::Str(s) => s.as_str(),
                _ => panic!("non-str refusal"),
            })
            .collect();
        assert_eq!(ref_strs.as_slice(), spec.refusals);
        let Some(fforest_core::registry::Value::Array(exits)) = tbl.get("exits") else {
            panic!("exits");
        };
        let exit_nums: Vec<u8> = exits
            .iter()
            .map(|v| match v {
                fforest_core::registry::Value::Int(n) => u8::try_from(*n).expect("u8"),
                _ => panic!("non-int exit"),
            })
            .collect();
        assert_eq!(exit_nums.as_slice(), spec.exits);
        let Some(fforest_core::registry::Value::Table(mcp)) = tbl.get("mcp") else {
            panic!("mcp");
        };
        assert_eq!(
            mcp.get("profile"),
            Some(&fforest_core::registry::Value::Str("steward".to_owned()))
        );
        assert_eq!(
            mcp.get("cluster"),
            Some(&fforest_core::registry::Value::Str("landbase".to_owned()))
        );
        let Some(fforest_core::registry::Value::Table(disc)) = tbl.get("id_discovery") else {
            panic!("id_discovery");
        };
        let Some(fforest_core::registry::Value::Str(lb_disc)) = disc.get("landbase") else {
            panic!("id_discovery.landbase");
        };
        assert!(lb_disc.contains("world show"));
        assert!(lb_disc.contains("data corpus audit"));
    }
}

#[test]
fn brief_rows_discovery_keys() {
    for row in &BRIEF_ROWS {
        match row.name {
            "brief stand" => {
                assert_eq!(row.subject_id_kind, Some("StandId"));
                assert!(row.has_landbase_discovery);
            }
            "brief tract" => {
                assert_eq!(row.subject_id_kind, Some("TractId"));
                assert!(row.has_landbase_discovery);
            }
            "brief basket" => {
                assert_eq!(row.subject_id_kind, Some("BasketId"));
                assert!(row.has_landbase_discovery);
            }
            _ => {
                assert_eq!(row.subject_id_kind, None);
                assert!(!row.has_landbase_discovery);
            }
        }
    }
    assert_eq!(BriefSubjectKind::Stand.expected_id_kind(), "StandId");
    assert_eq!(BriefSubjectKind::Tract.expected_id_kind(), "TractId");
    assert_eq!(BriefSubjectKind::Basket.expected_id_kind(), "BasketId");
}

#[test]
fn landbase_envelope_fields() {
    let root = temp_dir("env_fields");
    let (lb, bytes) = build_test_landbase(true);
    promote_to_exchange(&root, lb.id(), &bytes);
    let ctx = make_ctx(root.clone(), sim_world(1), Milestone::M1);

    let out = execute_verify(&ctx, lb.id());
    assert_eq!(out.exit_code, 0);
    assert_eq!(out.envelope.status, Status::Ok);
    assert!(matches!(
        out.envelope.epistemic.weakest_class,
        EvidenceClass::Transferred { .. }
    ));
    let Data::Landbase(ref sum) = out.envelope.data else {
        panic!("expected Data::Landbase");
    };
    assert_eq!(sum.landbase_id, *lb.id());
    assert_eq!(sum.supersedes, None);
    assert_eq!(sum.superseded_by, None);
    // `S_UNK` plus `ExternalOpening(EXT-000001)` (unrecorded in `knownness`, INV-LB-7).
    assert_eq!(sum.unknown, lb.unknown_counts().0);
    assert_eq!(sum.unknown.topology, 2);

    let vt = m1_verb_table();
    validate_envelope(out.envelope_json.as_bytes(), &vt)
        .expect("GATE-ENV-01 must pass on verify envelope");
    let val = parse_envelope_json(out.envelope_json.trim()).expect("json");
    let data = val.get("data").and_then(|d| d.get("landbase")).expect("data.landbase");
    for k in [
        "landbase_id",
        "producer",
        "evidence_class",
        "vintages",
        "unknown",
        "supersedes",
        "superseded_by",
    ] {
        assert!(data.get(k).is_some(), "missing data.landbase.{k}");
    }
    assert!(val.get("next_actions").is_some());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn compile_oracle_async_accepted() {
    let root = temp_dir("compile_async");
    let (oracle_lb, oracle_bytes) = build_test_landbase(true);
    let (geo_lb, geo_bytes) = build_test_landbase(false);
    let runner = StagingLeafRunner {
        oracle_bytes,
        oracle_id: *oracle_lb.id(),
        geo_bytes,
        geo_id: *geo_lb.id(),
        calls: AtomicUsize::new(0),
    };
    let ctx = make_ctx(root.clone(), sim_world(2), Milestone::M1);
    let mut req = CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::Oracle);
    req.wait_s = 0;

    let out = execute_compile(&ctx, &req, &runner);
    assert_eq!(out.exit_code, 0);
    assert_eq!(out.envelope.event.0, "job.accepted");
    let Data::Job(ref jv) = out.envelope.data else {
        panic!("expected Data::Job");
    };
    assert_eq!(jv.state, EnvJobState::Pending);
    assert!(out.envelope.next_actions.iter().any(|na| na.cmd.verb.0 == "job status"));
    validate_envelope(out.envelope_json.as_bytes(), &m1_verb_table()).expect("GATE-ENV-01");

    let replayed = replay_compile_job_result(&ctx, &jv.id).expect("replay job result");
    validate_envelope(replayed.as_bytes(), &m1_verb_table()).expect("replayed GATE-ENV-01");
    let details = out.compile.expect("compile details");
    assert_eq!(details.staged_id, Some(*oracle_lb.id()));
    assert!(!details.receipts.is_empty());
    assert!(replayed.contains("data exchange promote"));
    assert!(replayed.contains("fforest-mirror"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn compile_oracle_wait_completes() {
    let root = temp_dir("compile_wait");
    let (oracle_lb, oracle_bytes) = build_test_landbase(true);
    let (geo_lb, geo_bytes) = build_test_landbase(false);
    let runner = StagingLeafRunner {
        oracle_bytes,
        oracle_id: *oracle_lb.id(),
        geo_bytes,
        geo_id: *geo_lb.id(),
        calls: AtomicUsize::new(0),
    };
    let ctx = make_ctx(root.clone(), sim_world(3), Milestone::M1);
    let req = CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::Oracle);
    let out = execute_compile(&ctx, &req, &runner);
    assert_eq!(out.exit_code, 0);
    assert!(matches!(out.envelope.data, Data::Landbase(_)));
    assert!(matches!(
        out.envelope.epistemic.weakest_class,
        EvidenceClass::Transferred { .. }
    ));
    let promote_na = out
        .envelope
        .next_actions
        .iter()
        .find(|na| na.cmd.verb.0 == "data exchange promote")
        .expect("mirror promote next_action");
    assert!(promote_na.requires_input.iter().any(|n| matches!(
        n,
        InputNeed::Role { role, verb }
            if role.as_str() == "fforest-mirror" && verb.as_str() == "data exchange promote"
    )));
    validate_envelope(out.envelope_json.as_bytes(), &m1_verb_table()).expect("GATE-ENV-01");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn compile_geo_derived() {
    let root = temp_dir("compile_geo");
    let (oracle_lb, oracle_bytes) = build_test_landbase(true);
    let (geo_lb, geo_bytes) = build_test_landbase(false);
    let runner = StagingLeafRunner {
        oracle_bytes,
        oracle_id: *oracle_lb.id(),
        geo_bytes,
        geo_id: *geo_lb.id(),
        calls: AtomicUsize::new(0),
    };
    let ctx = make_ctx(root.clone(), sim_world(4), Milestone::M1);
    let req = CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::FforestGeo);
    let out = execute_compile(&ctx, &req, &runner);
    assert_eq!(out.exit_code, 0);
    assert_eq!(out.envelope.epistemic.weakest_class, EvidenceClass::Derived);
    let Data::Landbase(ref sum) = out.envelope.data else {
        panic!("expected Data::Landbase");
    };
    assert_eq!(sum.evidence_class, EvidenceClass::Derived);
    validate_envelope(out.envelope_json.as_bytes(), &m1_verb_table()).expect("GATE-ENV-01");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn compile_dry_run_side_effect_free() {
    let root = temp_dir("compile_dry_run");
    let (oracle_lb, oracle_bytes) = build_test_landbase(true);
    let (geo_lb, geo_bytes) = build_test_landbase(false);
    let runner = StagingLeafRunner {
        oracle_bytes,
        oracle_id: *oracle_lb.id(),
        geo_bytes,
        geo_id: *geo_lb.id(),
        calls: AtomicUsize::new(0),
    };
    let ctx = make_ctx(root.clone(), sim_world(5), Milestone::M1);
    let mut req = CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::FforestGeo);
    req.dry_run = true;
    let out = execute_compile(&ctx, &req, &runner);
    assert_eq!(out.exit_code, 0);
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    assert!(!root.join("staging").exists());
    let det = out.compile.expect("compile details");
    assert_eq!(det.staged_id, None);
    assert_eq!(det.stages.len(), 10);
    validate_envelope(out.envelope_json.as_bytes(), &m1_verb_table()).expect("GATE-ENV-01");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn compile_result_line_218() {
    let root = temp_dir("compile_218");
    let ctx = make_ctx(root.clone(), sim_world(6), Milestone::M1);
    let req = CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::Oracle);
    for bad in [
        b"".to_vec(),
        b"{ \"leaf\" : \"landbase compile\" }\n".to_vec(),
        b"line1\nline2\n".to_vec(),
    ] {
        let runner = FixedStdoutRunner {
            stdout: bad,
            exit_code: 0,
        };
        let out = execute_compile(&ctx, &req, &runner);
        assert_eq!(out.exit_code, 8);
        assert_eq!(out.envelope.refusal.as_ref().expect("refusal").code(), REF_218);
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn compile_refusals() {
    let root = temp_dir("compile_refusals");
    let ctx = make_ctx(root.clone(), sim_world(7), Milestone::M1);
    let req = CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::Oracle);
    for (code, want_exit, want_retryable) in [
        (REF_132, 3u8, false),
        (REF_157, 3, false),
        (REF_131, 3, false),
        (REF_158, 3, false),
        (REF_258, 6, false),
        (REF_527, 8, false),
        (REF_218, 8, false),
        (REF_267, 8, false),
        (REF_553, 5, true),
    ] {
        let child_ref = Refusal::at(code, "landbase.leaf.test").expect("refusal");
        let res = IngestLeafResult {
            leaf: "landbase compile".to_owned(),
            staged: Vec::new(),
            refusal: Some(child_ref),
        };
        let mut line = p8_encode(&res).expect("encode");
        line.push(b'\n');
        let runner = FixedStdoutRunner {
            stdout: line,
            exit_code: i32::from(want_exit),
        };
        let out = execute_compile(&ctx, &req, &runner);
        assert_eq!(out.exit_code, want_exit, "exit for {code}");
        let got = out.envelope.refusal.as_ref().expect("refusal");
        assert_eq!(got.code(), code);
        assert_eq!(got.retryable(), want_retryable);
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn compile_tool_unpinned_526() {
    let root = temp_dir("compile_526");
    let ctx = make_ctx(root.clone(), sim_world(8), Milestone::M1);
    let req = CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::Oracle);
    let child_ref = Refusal::at(REF_526, "oracle.pin.ff_ora_gdal").expect("526");
    let res = IngestLeafResult {
        leaf: "landbase compile".to_owned(),
        staged: Vec::new(),
        refusal: Some(child_ref),
    };
    let mut line = p8_encode(&res).expect("encode");
    line.push(b'\n');
    let runner = FixedStdoutRunner {
        stdout: line,
        exit_code: 6,
    };
    let out = execute_compile(&ctx, &req, &runner);
    assert_eq!(out.exit_code, 6);
    assert_eq!(out.envelope.refusal.as_ref().expect("526").code(), REF_526);
    assert!(!root.join("staging").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn refusal_159_row_fields() {
    let row = refusal_row(REF_159_CODE).expect("159 completed by BD-141");
    assert_eq!(row.exit, ExitCode(3));
    assert!(!row.retryable);
    assert_eq!(row.retry_after_s, None);
    assert_eq!(row.docs.0, "robot-docs#FFOREST-REF-159");
    assert_eq!(row.fix_cmd, None);
    assert_eq!(row.fix_hint, REF_159_FIX_HINT);
    assert!(row.alternatives.is_empty());
}

#[test]
fn compile_geo_frozen_159() {
    let root = temp_dir("compile_frozen_159");
    let (oracle_lb, oracle_bytes) = build_test_landbase(true);
    let (geo_lb, geo_bytes) = build_test_landbase(false);
    let runner = StagingLeafRunner {
        oracle_bytes,
        oracle_id: *oracle_lb.id(),
        geo_bytes,
        geo_id: *geo_lb.id(),
        calls: AtomicUsize::new(0),
    };
    let ctx = make_ctx(root.clone(), sim_world(9), Milestone::M1);
    append_kill_assessment(&ctx, EvidenceOutcome::InsufficientEvidence);

    // 1. --producer fforest-geo refuses 159 (exit 3) BEFORE spawning subprocess!
    let geo_req = CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::FforestGeo);
    let blocked = execute_compile(&ctx, &geo_req, &runner);
    assert_eq!(blocked.exit_code, 3);
    assert_eq!(blocked.envelope.refusal.as_ref().expect("159").code(), REF_159_CODE);
    assert_eq!(runner.calls.load(Ordering::SeqCst), 0);
    assert_eq!(
        blocked.envelope.fallbacks_active,
        vec![Fallback {
            kill: KillId(KILL_GEO_1.to_owned()),
            reason: KILL_GEO_1_REASON.to_owned(),
        }]
    );

    // 2. --producer oracle succeeds and lists KILL-GEO-1 in fallbacks_active!
    let ora_req = CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::Oracle);
    let ok_ora = execute_compile(&ctx, &ora_req, &runner);
    assert_eq!(ok_ora.exit_code, 0);
    assert_eq!(runner.calls.load(Ordering::SeqCst), 1);
    assert_eq!(ok_ora.envelope.fallbacks_active.len(), 1);
    assert_eq!(ok_ora.envelope.fallbacks_active[0].kill.0, KILL_GEO_1);

    // 3. Later ConfirmedUseful re-entry assessment lifts both!
    append_kill_assessment(&ctx, EvidenceOutcome::ConfirmedUseful);
    let unblocked = execute_compile(&ctx, &geo_req, &runner);
    assert_eq!(unblocked.exit_code, 0);
    assert!(unblocked.envelope.fallbacks_active.is_empty());
    assert_eq!(runner.calls.load(Ordering::SeqCst), 2);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn verify_reports_tiles() {
    let root = temp_dir("verify_tiles");
    let (lb, bytes) = build_test_landbase(true);
    let ctx = make_ctx(root.clone(), sim_world(10), Milestone::M1);

    // Staged-only artifact MUST refuse 267 (exit 8) with mirror Role input; never reads staging/!
    let staged_dir = root.join("staging/FMT-LB-1").join(lb.id().0.to_hex());
    fs::create_dir_all(&staged_dir).expect("mkdir staging");
    fs::write(staged_dir.join("artifact.lb1"), &bytes).expect("write staging");
    let unpromoted = execute_verify(&ctx, lb.id());
    assert_eq!(unpromoted.exit_code, 8);
    assert_eq!(unpromoted.envelope.refusal.as_ref().expect("267").code(), REF_267);
    assert!(unpromoted.envelope.next_actions.iter().any(|na| {
        na.requires_input.iter().any(|n| matches!(
            n,
            InputNeed::Role { role, verb }
                if role.as_str() == "fforest-mirror" && verb.as_str() == "data exchange promote"
        ))
    }));

    // Promoted artifact verifies cleanly with every tile conserved!
    promote_to_exchange(&root, lb.id(), &bytes);
    let ok = execute_verify(&ctx, lb.id());
    assert_eq!(ok.exit_code, 0);
    let det = ok.verify.expect("verify details");
    assert_eq!(det.digest, *lb.id());
    assert_eq!(det.tiles.len(), 1);
    assert!(det.tiles[0].conserved);
    assert_eq!(det.tiles[0].tile_sum_cm2, 45_000_000);

    // Flipping one byte of the promoted copy refuses 130 (exit 8)!
    let mut bad_bytes = bytes;
    let last = bad_bytes.len() - 1;
    bad_bytes[last] ^= 0x01;
    promote_to_exchange(&root, lb.id(), &bad_bytes);
    let tampered = execute_verify(&ctx, lb.id());
    assert_eq!(tampered.exit_code, 8);
    assert_eq!(tampered.envelope.refusal.as_ref().expect("130").code(), REF_130);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn inspect_layers_typed() {
    let root = temp_dir("inspect_typed");
    let (lb, bytes) = build_test_landbase(false);
    promote_to_exchange(&root, lb.id(), &bytes);
    let ctx = make_ctx(root.clone(), sim_world(11), Milestone::M1);
    let vt = m1_verb_table();

    // Without --unit: summary carries unit-level unknown counts.
    let sum_out = execute_inspect(
        &ctx,
        &InspectRequest {
            id: *lb.id(),
            unit: None,
            layer: InspectLayer::Coverage,
            require_subgrid_m: None,
        },
    );
    assert_eq!(sum_out.exit_code, 0);
    validate_envelope(sum_out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01 summary");
    let Data::Landbase(ref sum) = sum_out.envelope.data else {
        panic!("Landbase");
    };
    // `S_UNK` plus `ExternalOpening(EXT-000001)` (unrecorded in `knownness`, INV-LB-7).
    assert_eq!(sum.unknown, lb.unknown_counts().0);
    assert_eq!(sum.unknown.terrain, 2);
    assert_eq!(sum.unknown.openings, 2);
    assert_eq!(sum.unknown.topology, 2);
    assert!(sum.rows.is_empty());

    // Coverage leads with Area(Known::Is(ClaimCard)) then Coverage rows.
    let cov_out = execute_inspect(
        &ctx,
        &InspectRequest {
            id: *lb.id(),
            unit: Some(InspectUnitSelector::parse("stand:S1").expect("S1")),
            layer: InspectLayer::Coverage,
            require_subgrid_m: None,
        },
    );
    assert_eq!(cov_out.exit_code, 0);
    validate_envelope(cov_out.envelope_json.as_bytes(), &vt).expect("GATE-ENV-01 coverage");
    let Data::Landbase(ref cov_sum) = cov_out.envelope.data else {
        panic!("Landbase");
    };
    assert!(matches!(
        cov_sum.rows.first(),
        Some(LandbaseRow::Area { area_gis: Known::Is(_) })
    ));
    assert!(matches!(cov_sum.rows.get(1), Some(LandbaseRow::Coverage { .. })));

    // unit:<UnitId> returns HarvestUnit stand rows.
    let hu_out = execute_inspect(
        &ctx,
        &InspectRequest {
            id: *lb.id(),
            unit: Some(InspectUnitSelector::parse("unit:2").expect("unit:2")),
            layer: InspectLayer::Terrain,
            require_subgrid_m: None,
        },
    );
    assert_eq!(hu_out.exit_code, 0);
    let Data::Landbase(ref hu_sum) = hu_out.envelope.data else {
        panic!("Landbase");
    };
    assert_eq!(hu_sum.rows.len(), 2);
    assert!(hu_sum.rows.iter().all(|r| matches!(r, LandbaseRow::Terrain { .. })));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn inspect_known_empty_adjacency() {
    let root = temp_dir("inspect_known_empty");
    let (lb, bytes) = build_test_landbase(false);
    promote_to_exchange(&root, lb.id(), &bytes);
    let ctx = make_ctx(root.clone(), sim_world(12), Milestone::M1);

    let out = execute_inspect(
        &ctx,
        &InspectRequest {
            id: *lb.id(),
            unit: Some(InspectUnitSelector::parse("stand:S_ISO").expect("S_ISO")),
            layer: InspectLayer::Adjacency,
            require_subgrid_m: None,
        },
    );
    assert_eq!(out.exit_code, 0);
    let Data::Landbase(ref sum) = out.envelope.data else {
        panic!("Landbase");
    };
    assert!(sum.rows.is_empty());
    validate_envelope(out.envelope_json.as_bytes(), &m1_verb_table()).expect("GATE-ENV-01");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn inspect_unknown_adjacency_136() {
    let root = temp_dir("inspect_unk_adj");
    let (lb, bytes) = build_test_landbase(false);
    promote_to_exchange(&root, lb.id(), &bytes);
    let ctx = make_ctx(root.clone(), sim_world(13), Milestone::M1);

    let out = execute_inspect(
        &ctx,
        &InspectRequest {
            id: *lb.id(),
            unit: Some(InspectUnitSelector::parse("stand:S_UNK").expect("S_UNK")),
            layer: InspectLayer::Adjacency,
            require_subgrid_m: None,
        },
    );
    assert_eq!(out.exit_code, 3);
    let r = out.envelope.refusal.as_ref().expect("136");
    assert_eq!(r.code(), REF_136);
    assert!(r.fix_hint().contains("owner cut records"));
    assert!(r.fix_hint().contains("accept the block"));
    assert_eq!(
        r.requires_input(),
        &[InputNeed::Arg {
            name: ArgName("--ops".to_owned()),
            kind: None
        }]
    );
    let fc = r.fix_cmd().expect("M1 136 fix_cmd");
    assert_eq!(fc.verb.0, "landbase amend");
    assert_eq!(
        fc.argv.iter().map(Arg::as_str).collect::<Vec<_>>(),
        vec![lb.id().0.to_hex().as_str(), "--ops", "{ops}"]
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn inspect_unknown_routes_136() {
    let root = temp_dir("inspect_unk_routes");
    let (lb, bytes) = build_test_landbase(false);
    promote_to_exchange(&root, lb.id(), &bytes);
    let ctx = make_ctx(root.clone(), sim_world(14), Milestone::M1);

    let out = execute_inspect(
        &ctx,
        &InspectRequest {
            id: *lb.id(),
            unit: Some(InspectUnitSelector::parse("stand:S_UNK").expect("S_UNK")),
            layer: InspectLayer::Routes,
            require_subgrid_m: None,
        },
    );
    assert_eq!(out.exit_code, 3);
    let r = out.envelope.refusal.as_ref().expect("136");
    assert_eq!(r.code(), REF_136);
    assert_eq!(r.fix_cmd().expect("fix_cmd").verb.0, "landbase amend");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn inspect_subgrid_138() {
    let root = temp_dir("inspect_subgrid_138");
    let (lb, bytes) = build_test_landbase(false);
    promote_to_exchange(&root, lb.id(), &bytes);
    let ctx = make_ctx(root.clone(), sim_world(15), Milestone::M1);

    let out = execute_inspect(
        &ctx,
        &InspectRequest {
            id: *lb.id(),
            unit: Some(InspectUnitSelector::parse("stand:S_STEEP").expect("S_STEEP")),
            layer: InspectLayer::Terrain,
            require_subgrid_m: Some(10),
        },
    );
    assert_eq!(out.exit_code, 3);
    let r = out.envelope.refusal.as_ref().expect("138");
    assert_eq!(r.code(), REF_138);
    assert!(r.fix_hint().contains("AddTerrainTile"));
    let fc = r.fix_cmd().expect("M1 138 fix_cmd");
    assert_eq!(fc.verb.0, "landbase amend");
    assert_eq!(
        fc.argv.iter().map(Arg::as_str).collect::<Vec<_>>(),
        vec![lb.id().0.to_hex().as_str(), "--ops", "{ops}"]
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn inspect_route_gap_not_refused() {
    let root = temp_dir("inspect_route_gap");
    let (lb, bytes) = build_test_landbase(false);
    promote_to_exchange(&root, lb.id(), &bytes);
    let ctx = make_ctx(root.clone(), sim_world(16), Milestone::M1);

    let out = execute_inspect(
        &ctx,
        &InspectRequest {
            id: *lb.id(),
            unit: Some(InspectUnitSelector::parse("stand:S1").expect("S1")),
            layer: InspectLayer::Routes,
            require_subgrid_m: None,
        },
    );
    assert_eq!(out.exit_code, 0);
    let Data::Landbase(ref sum) = out.envelope.data else {
        panic!("Landbase");
    };
    assert!(sum.rows.iter().any(|r| matches!(
        r,
        LandbaseRow::Route(RouteRead::Gap(g)) if g.reason == RouteGapReason::Closed
    )));
    validate_envelope(out.envelope_json.as_bytes(), &m1_verb_table()).expect("GATE-ENV-01");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn fix_cmd_templates() {
    assert_eq!(
        refusal_row(REF_135).expect("135").fix_cmd.as_deref(),
        Some(FIX_CMD_135_TEMPLATE)
    );
    assert_eq!(
        refusal_row(REF_136).expect("136").fix_cmd.as_deref(),
        Some(FIX_CMD_136_TEMPLATE)
    );
    assert_eq!(
        refusal_row(REF_138).expect("138").fix_cmd.as_deref(),
        Some(FIX_CMD_138_TEMPLATE)
    );

    let lb_id = LandbaseId(Digest32([0xAB; 32]));
    let reg_m0 = RenderRegistry::embedded(Milestone::M0).expect("reg M0");
    let reg_m1 = RenderRegistry::embedded(Milestone::M1).expect("reg M1");

    for (code, key) in [(REF_135, "current-id"), (REF_136, "id"), (REF_138, "id")] {
        // Below M1: null fix_cmd with hint!
        let r_m0 = build_landbase_amend_refusal(code, "landbase.test", &lb_id, Milestone::M0);
        assert_eq!(r_m0.fix_cmd(), None);
        let rctx = RenderContext::at("landbase.test")
            .expect("ctx")
            .hold_id(key, &lb_id.0.to_hex())
            .expect("hold");
        let ren_m0 = render_refusal(&reg_m0, code, &rctx).expect("render M0");
        assert_eq!(ren_m0.fix_cmd, None);

        // At M1: typed CommandRef to `landbase amend` + `Arg --ops`!
        let r_m1 = build_landbase_amend_refusal(code, "landbase.test", &lb_id, Milestone::M1);
        let fc = r_m1.fix_cmd().expect("M1 fix_cmd");
        assert_eq!(fc.verb.0, "landbase amend");
        assert_eq!(
            fc.argv.iter().map(Arg::as_str).collect::<Vec<_>>(),
            vec![lb_id.0.to_hex().as_str(), "--ops", "{ops}"]
        );
        let ren_m1 = render_refusal(&reg_m1, code, &rctx).expect("render M1");
        assert_eq!(ren_m1.fix_cmd.as_ref().expect("ren M1").verb.0, "landbase amend");
    }
}

#[test]
fn amend_from_136_path() {
    let root = temp_dir("amend_136");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let ctx_sim1 = make_ctx(root.clone(), sim_world(20), Milestone::M1);
    let ctx_sim2 = make_ctx(root.clone(), sim_world(21), Milestone::M1);

    // 1. Inspect S_UNK openings -> 136 with amend fix_cmd.
    let r136 = execute_inspect(
        &ctx_sim1,
        &InspectRequest {
            id: *lb_a.id(),
            unit: Some(InspectUnitSelector::parse("stand:S_UNK").expect("S_UNK")),
            layer: InspectLayer::Openings,
            require_subgrid_m: None,
        },
    );
    assert_eq!(r136.exit_code, 3);
    assert_eq!(r136.envelope.refusal.as_ref().expect("136").code(), REF_136);

    // 2. Run amend with owner cut record -> new id B in world CAS (NEVER exchange/).
    let ops_path = write_openings_ops_for(&root, "openings.toml", &lb_a, lb_a.id(), EV_OWNER_CUT, "verified_clearcut");
    let am = execute_amend(
        &ctx_sim1,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(am.exit_code, 0);
    let lb_b_id = am.amend.as_ref().expect("amend details").result_id;
    assert_ne!(lb_b_id, *lb_a.id());
    let Data::Landbase(ref am_sum) = am.envelope.data else {
        panic!("Landbase");
    };
    assert_eq!(am_sum.supersedes, Some(*lb_a.id()));
    assert!(!ctx_sim1.exchange_artifact_path(&lb_b_id).exists(), "never written to exchange/");
    assert!(ctx_sim1.world_artifact_path(&lb_b_id).is_file(), "sealed into world CAS");

    // 3. Another world CANNOT load B (refuses 267)!
    let other_world = execute_verify(&ctx_sim2, &lb_b_id);
    assert_eq!(other_world.exit_code, 8);
    assert_eq!(other_world.envelope.refusal.as_ref().expect("267").code(), REF_267);

    // 4. Inspect B openings returns owner-evidenced record!
    let insp_b = execute_inspect(
        &ctx_sim1,
        &InspectRequest {
            id: lb_b_id,
            unit: Some(InspectUnitSelector::parse("stand:S_UNK").expect("S_UNK")),
            layer: InspectLayer::Openings,
            require_subgrid_m: None,
        },
    );
    assert_eq!(insp_b.exit_code, 0);
    let Data::Landbase(ref b_sum) = insp_b.envelope.data else {
        panic!("Landbase");
    };
    assert!(b_sum.rows.iter().any(|r| matches!(
        r,
        LandbaseRow::Opening { kind: OpeningKind::VerifiedClearcut, .. }
    )));

    // 5. Inspect A still answers with superseded_by = B, freshness = stale, and diff/inspect next_actions!
    let insp_a = execute_inspect(
        &ctx_sim1,
        &InspectRequest {
            id: *lb_a.id(),
            unit: None,
            layer: InspectLayer::Coverage,
            require_subgrid_m: None,
        },
    );
    assert_eq!(insp_a.exit_code, 0);
    assert_eq!(insp_a.envelope.anchor.freshness, "stale");
    assert!(!insp_a.envelope.warnings.is_empty());
    let Data::Landbase(ref a_sum) = insp_a.envelope.data else {
        panic!("Landbase");
    };
    assert_eq!(a_sum.superseded_by, Some(lb_b_id));
    assert!(insp_a.envelope.next_actions.iter().any(|na| na.cmd.verb.0 == "landbase diff"));
    assert!(insp_a.envelope.next_actions.iter().any(|na| na.cmd.verb.0 == "landbase inspect"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn amend_dry_run_matches_run() {
    let root = temp_dir("amend_dry_run");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let ctx = make_ctx(root.clone(), sim_world(22), Milestone::M1);
    let ops_path = write_openings_ops_for(&root, "ops.toml", &lb_a, lb_a.id(), EV_OWNER_CUT, "verified_clearcut");

    let dry = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path: ops_path.clone(),
            dry_run: true,
            recompiled: None,
        },
    );
    assert_eq!(dry.exit_code, 0);
    let dry_det = dry.amend.expect("dry details");
    assert_eq!(dry_det.persisted_cas_root, None);
    assert_eq!(dry_det.ledger_seq, None);
    assert!(!ctx.world_artifact_path(&dry_det.result_id).exists());

    let real = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(real.exit_code, 0);
    assert_eq!(real.amend.expect("real").result_id, dry_det.result_id);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn amend_persists_supersession_record() {
    let root = temp_dir("amend_supersession");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let ctx = make_ctx(root.clone(), sim_world(23), Milestone::M1);
    let ops_path = write_openings_ops_for(&root, "ops.toml", &lb_a, lb_a.id(), EV_OWNER_CUT, "verified_clearcut");

    let out = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(out.exit_code, 0);
    let det = out.amend.expect("details");
    let amend_digest = det.persisted_amendment_digest.expect("amendment CAS digest");
    assert_eq!(det.ledger_seq, Some(1));

    // Verify P-8 LandbaseAmendment exists in world CAS and ledger record points to it.
    let cas = CasStore::open(ctx.world_cas_root()).expect("cas");
    let raw = cas.get(amend_digest, 1024 * 1024).expect("get amendment");
    let decoded: LandbaseAmendment = canonical::from_bytes(&raw).expect("decode LandbaseAmendment");
    assert_eq!(decoded.base, *lb_a.id());
    assert_eq!(decoded.result, det.result_id);

    let journal = CellJournal::open(
        ctx.world_ledger_dir(),
        CELL_CLAIM,
        ctx.world.clone(),
        StoreOptions::default(),
    )
    .expect("open journal");
    let recs = journal.records().expect("records");
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].kind, RecordKind::Amend);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn amend_stale_base_135() {
    let root = temp_dir("amend_stale_135");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let ctx = make_ctx(root.clone(), sim_world(24), Milestone::M1);
    let ops_path = write_openings_ops_for(&root, "ops.toml", &lb_a, lb_a.id(), EV_OWNER_CUT, "verified_clearcut");

    let first = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path: ops_path.clone(),
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(first.exit_code, 0);
    let lb_b_id = first.amend.expect("first").result_id;

    let stale = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(stale.exit_code, 6);
    let r = stale.envelope.refusal.as_ref().expect("135");
    assert_eq!(r.code(), REF_135);
    let fc = r.fix_cmd().expect("135 fix_cmd");
    assert_eq!(fc.verb.0, "landbase amend");
    assert_eq!(fc.argv[0].as_str(), lb_b_id.0.to_hex());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn amend_reclassify_256() {
    let root = temp_dir("amend_256");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let ctx = make_ctx(root.clone(), sim_world(25), Milestone::M1);
    let ops_path = root.join("reclassify_bad.toml");
    let toml = format!(
        "base = \"{}\"\n\n[[op]]\nkind = \"reclassify_opening\"\nunit = \"stand:S1\"\nopening_kind = \"verified_clearcut\"\nevidence = \"{}\"\n",
        lb_a.id().0.to_hex(),
        EV_UNREGISTERED.to_hex()
    );
    fs::write(&ops_path, toml).expect("write");
    let out = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(out.exit_code, 3);
    assert_eq!(out.envelope.refusal.as_ref().expect("256").code(), REF_256);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn amend_to_inferred_218() {
    let root = temp_dir("amend_inferred_218");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let ctx = make_ctx(root.clone(), sim_world(26), Milestone::M1);
    let ops_path = root.join("reclassify_inferred.toml");
    let toml = format!(
        "base = \"{}\"\n\n[[op]]\nkind = \"reclassify_opening\"\nunit = \"stand:S1\"\nopening_kind = \"lcms_fast_loss_inferred\"\nevidence = \"{}\"\n",
        lb_a.id().0.to_hex(),
        EV_OWNER_CUT.to_hex()
    );
    fs::write(&ops_path, toml).expect("write");
    let out = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(out.exit_code, 8);
    assert_eq!(out.envelope.refusal.as_ref().expect("218").code(), REF_218);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn amend_lbamend_527() {
    let root = temp_dir("amend_527");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let ctx = make_ctx(root.clone(), sim_world(27), Milestone::M1);
    let ops_path = root.join("bad_subset.toml");
    fs::write(&ops_path, format!("base = \"{}\"\nextra = {{ a = 1 }}\n", lb_a.id().0.to_hex()))
        .expect("write");
    let out = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(out.exit_code, 8);
    assert_eq!(out.envelope.refusal.as_ref().expect("527").code(), REF_527);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn amend_base_mismatch_218() {
    let root = temp_dir("amend_base_218");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let ctx = make_ctx(root.clone(), sim_world(28), Milestone::M1);
    let wrong_base = LandbaseId(Digest32([0xEE; 32]));
    let ops_path = write_openings_ops_for(&root, "wrong_base.toml", &lb_a, &wrong_base, EV_OWNER_CUT, "verified_clearcut");
    let out = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(out.exit_code, 8);
    let r = out.envelope.refusal.as_ref().expect("218");
    assert_eq!(r.code(), REF_218);
    assert!(r.where_().as_str().contains(&lb_a.id().0.to_hex()));
    assert!(r.where_().as_str().contains(&wrong_base.0.to_hex()));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn amend_recompiling_without_tables_267() {
    let root = temp_dir("amend_recomp_267");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let ctx = make_ctx(root.clone(), sim_world(29), Milestone::M1);
    let ops_path = root.join("terrain.toml");
    fs::write(
        &ops_path,
        format!("base = \"{}\"\n\n[[op]]\nkind = \"add_terrain_tile\"\ntile = [0, 0]\n", lb_a.id().0.to_hex()),
    )
    .expect("write");
    let out = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(out.exit_code, 8);
    assert_eq!(out.envelope.refusal.as_ref().expect("267").code(), REF_267);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn amend_foreign_tables_119() {
    let root = temp_dir("amend_119");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let ctx = make_ctx(root.clone(), sim_world(30), Milestone::M1);
    let ops_path = root.join("terrain_foreign.toml");
    fs::write(
        &ops_path,
        format!("base = \"{}\"\n\n[[op]]\nkind = \"add_terrain_tile\"\ntile = [0, 0]\n", lb_a.id().0.to_hex()),
    )
    .expect("write");
    let mut tiles = BTreeSet::new();
    tiles.insert(TileId { y: 0, x: 0 });
    let foreign = RecompiledTiles {
        base: LandbaseId(Digest32([0x99; 32])), // foreign base!
        producer: Producer::ExternalOracle {
            tool: "qgis".to_owned(),
            version: "3.36".to_owned(),
        },
        tiles,
        replacement_tables: Tables::empty(),
        replacement_transforms: None,
        terrain_subgrid_m: Some(10),
    };
    let out = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: Some(foreign),
        },
    );
    assert_eq!(out.exit_code, 3);
    assert_eq!(out.envelope.refusal.as_ref().expect("119").code(), REF_119);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn diff_lists_changes() {
    let root = temp_dir("diff_changes");
    let (lb_a, bytes_a) = build_test_landbase(false);
    promote_to_exchange(&root, lb_a.id(), &bytes_a);
    let mut ctx = make_ctx(root.clone(), sim_world(31), Milestone::M1);
    let c_unchanged = ClaimId(Digest32([0x01; 32]));
    let c_modified = ClaimId(Digest32([0x02; 32]));
    ctx.world_claims = vec![
        WorldClaimRef {
            claim_id: c_unchanged,
            landbase: *lb_a.id(),
            unit: UnitRef::Stand(StandId::new("S1").expect("S1")),
        },
        WorldClaimRef {
            claim_id: c_modified,
            landbase: *lb_a.id(),
            unit: UnitRef::Stand(StandId::new("S_UNK").expect("S_UNK")),
        },
    ];
    let ops_path = write_openings_ops_for(&root, "ops.toml", &lb_a, lb_a.id(), EV_OWNER_CUT, "verified_clearcut");
    let am = execute_amend(
        &ctx,
        &AmendRequest {
            base_id: *lb_a.id(),
            ops_path,
            dry_run: false,
            recompiled: None,
        },
    );
    assert_eq!(am.exit_code, 0);
    let lb_b_id = am.amend.expect("am").result_id;

    let d1 = execute_diff(&ctx, lb_a.id(), &lb_b_id);
    let d2 = execute_diff(&ctx, lb_a.id(), &lb_b_id);
    assert_eq!(d1.exit_code, 0);
    assert_eq!(d1.envelope_json, d2.envelope_json, "deterministic across runs");
    validate_envelope(d1.envelope_json.as_bytes(), &m1_verb_table()).expect("GATE-ENV-01 diff");
    let det = d1.diff.expect("diff details");
    assert!(!det.diff.path.is_empty());
    assert!(det.diff.units.iter().any(|u| u.unit == UnitRef::Stand(StandId::new("S1").expect("S1")) && u.kind == UnitChangeKind::Unchanged));
    assert!(det.claims.contains(&(c_unchanged, ClaimDisposition::Rebase)));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn real_world_refused_308() {
    let root = temp_dir("real_308");
    let (lb, bytes) = build_test_landbase(false);
    promote_to_exchange(&root, lb.id(), &bytes);
    let real_ctx = make_ctx(
        root.clone(),
        WorldKind::Real {
            tenant: TenantId::new("acme").expect("tenant"),
        },
        Milestone::M1,
    );
    let ops_path = write_openings_ops_for(&root, "ops.toml", &lb, lb.id(), EV_OWNER_CUT, "verified_clearcut");
    let runner = FixedStdoutRunner {
        stdout: Vec::new(),
        exit_code: 0,
    };
    let outcomes = [
        execute_compile(
            &real_ctx,
            &CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::Oracle),
            &runner,
        ),
        execute_verify(&real_ctx, lb.id()),
        execute_inspect(
            &real_ctx,
            &InspectRequest {
                id: *lb.id(),
                unit: None,
                layer: InspectLayer::Coverage,
                require_subgrid_m: None,
            },
        ),
        execute_amend(
            &real_ctx,
            &AmendRequest {
                base_id: *lb.id(),
                ops_path,
                dry_run: false,
                recompiled: None,
            },
        ),
        execute_diff(&real_ctx, lb.id(), lb.id()),
    ];
    for o in outcomes {
        assert_eq!(o.exit_code, 7);
        assert_eq!(o.envelope.refusal.as_ref().expect("308").code(), REF_308);
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn locked_names_below_m1_322() {
    let root = temp_dir("locked_322");
    let (lb, _) = build_test_landbase(false);
    let m0_ctx = make_ctx(root.clone(), sim_world(32), Milestone::M0);
    let ops_path = write_openings_ops_for(&root, "ops.toml", &lb, lb.id(), EV_OWNER_CUT, "verified_clearcut");
    let runner = FixedStdoutRunner {
        stdout: Vec::new(),
        exit_code: 0,
    };
    let outcomes = [
        execute_compile(
            &m0_ctx,
            &CompileRequest::new(fixture_path("kat_sources.toml"), CompileProducer::Oracle),
            &runner,
        ),
        execute_verify(&m0_ctx, lb.id()),
        execute_inspect(
            &m0_ctx,
            &InspectRequest {
                id: *lb.id(),
                unit: None,
                layer: InspectLayer::Coverage,
                require_subgrid_m: None,
            },
        ),
        execute_amend(
            &m0_ctx,
            &AmendRequest {
                base_id: *lb.id(),
                ops_path,
                dry_run: false,
                recompiled: None,
            },
        ),
        execute_diff(&m0_ctx, lb.id(), lb.id()),
    ];
    for o in outcomes {
        assert_eq!(o.exit_code, 2);
        assert_eq!(o.envelope.refusal.as_ref().expect("322").code(), REF_322);
    }
    // Embedded M0 placement table lists all 5 landbase rows as locked-name (unbuilt below M1).
    let placement = include_str!("../src/verbs/placement.toml");
    for spec in &LANDBASE_ROWS {
        assert!(
            placement.contains(&format!("name = \"{}\"\nmilestone = \"M1\"\nbuilt = [\"locked-name\"]", spec.name)),
            "expected locked-name placement for {}",
            spec.name
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn unknown_flag_110() {
    let err = check_unknown_flags(
        "landbase inspect",
        &["--layr".to_owned(), "adjacency".to_owned()],
        &["--unit", "--layer", "--json", "--ndjson", "--world"],
    )
    .expect_err("unknown flag must refuse 110");
    assert_eq!(err.0.code(), REF_110);
    assert_eq!(err.0.exit().0, 2);
    assert_eq!(err.1.as_deref(), Some("--layer"));
}

#[test]
fn stdout_envelope_only() {
    let root = temp_dir("stdout_env");
    let (lb, bytes) = build_test_landbase(false);
    promote_to_exchange(&root, lb.id(), &bytes);
    let ctx = make_ctx(root.clone(), sim_world(33), Milestone::M1);
    let out = execute_verify(&ctx, lb.id());
    assert_eq!(out.exit_code, 0);
    // Exactly one LF-terminated JSON line with zero trailing/leading prose.
    let lines: Vec<&str> = out.envelope_json.lines().collect();
    assert_eq!(lines.len(), 1);
    assert!(out.envelope_json.ends_with('\n'));
    validate_envelope(out.envelope_json.as_bytes(), &m1_verb_table())
        .expect("GATE-ENV-01 must pass");
    let parsed = parse_envelope_json(lines[0]).expect("valid FMT-ENV-1 JSON line");
    assert!(matches!(parsed, Value::Object(_)));
    let _ = fs::remove_dir_all(&root);
}
