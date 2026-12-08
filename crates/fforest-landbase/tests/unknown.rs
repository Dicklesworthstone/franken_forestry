//! `BD-123` integration, property, and metamorphic test suite covering `INV-LB-7`
//! ("unknown is not zero"), `OPEN-LB-3` terrain thresholds, `OPEN-LB-4` opening-history window,
//! `FFOREST-REF-136` (`TopologyUnknown`), `FFOREST-REF-138` (`TerrainSubgridMissing`), and
//! `B3D-WP-04-10/-27/-28/-29/-39/-69/-93/-113` + `B3D-WP-15a-04`.

use fforest_core::canonical;
use fforest_core::data_contract::{LicenceTier, TerrainThresholds};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, ClassCommitment, Digest32, EvidenceRef, FamilyDigest,
    FootprintGranularity, FootprintRef, HostId, LandbaseId, Sha256, SourceRef, StandId, TenantId,
    TileId, TruthCommitment, WorldId, WorldKind, CellId,
};
use fforest_core::refusal::{ArgName, ExitCode, InputNeed, REF_136, REF_138, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, UnknownWhy};
use fforest_landbase::{
    Adjacency, AreaGis, AreaRow, Coverage, CoverageAtom, CrsCode, FaceId, FootprintRow, Knownness,
    Landbase, LandbaseArtifact, LandbaseManifest, LocalMetricSpec, MVC0_OPENINGS_KNOWN_FROM_US,
    OpeningKind, OpeningRecord, Producer, SIM_THRESHOLDS, SourceInput, Tables, TerrainClass,
    TerrainRead, TerrainSource, TileAtomGroup, TileSumRow, UNIT_SQUARE_METRE, UnitRef,
    UnitTerrain, UnknownCause, UnknownTally, VerticalRef, Vintage, area_bound, encode,
    footprint_atoms_digest, footprint_faces_digest, load, refuse_136, refuse_138, terrain_class,
};

const T_1970_US: i64 = 0;
const T_1980_US: i64 = 315_532_800_000_000;
const T_1984_US: i64 = 441_763_200_000_000;
const T_1985_US: i64 = 473_385_600_000_000;
const T_2010_06_01_US: i64 = 1_275_350_400_000_000;
const T_2026_US: i64 = 1_767_225_600_000_000;
const FULL_CELL_CM2: u32 = 9_000_000;
const HINT_136: &str = "supply owner cut records as ops in an FMT-LBAMEND-1 file, or accept the block";
const HINT_138: &str = "add an AddTerrainTile op for the sparse 10 m tile";

fn stand(name: &str) -> UnitRef {
    UnitRef::Stand(StandId::new(name).unwrap())
}

fn sim_world() -> WorldKind {
    let d = Digest32([0x11; 32]);
    WorldKind::Sim {
        world: WorldId(d),
        truth: TruthCommitment::new(
            FamilyDigest(d),
            d,
            vec![ClassCommitment::new("wedge", d)],
            HostId::new("sealer-1").unwrap(),
        )
        .unwrap(),
    }
}

fn replay_world() -> WorldKind {
    let anchor = Anchor::new(vec![]).unwrap();
    let pt = AnchorPoint::new(ForestTime::from_micros(T_2026_US), anchor, None);
    WorldKind::Replay {
        as_of: AnchorRef::new(pt),
    }
}

fn shadow_world() -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new("tenant-syn").unwrap(),
    }
}

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("tenant-syn").unwrap(),
    }
}

fn make_exact_fp(cell: CellId, idx: u16) -> (FootprintRow, FootprintRef) {
    let keys = vec![(cell, idx)];
    let face = FaceId::new(cell, idx).unwrap();
    let atoms = footprint_atoms_digest(&keys);
    let faces = footprint_faces_digest(&[face]);
    let granularity = FootprintGranularity::ExactFaces { faces };
    let row = FootprintRow {
        atoms,
        granularity,
        atom_keys: keys,
        face_ids: vec![face],
    };
    let fref = FootprintRef {
        landbase: LandbaseId(Digest32([0; 32])),
        atoms,
        granularity,
    };
    (row, fref)
}

fn base_manifest(terrain_subgrid_m: Option<u16>, slope_err_permille: u16) -> LandbaseManifest {
    LandbaseManifest {
        crs: CrsCode("EPSG:5070".to_owned()),
        vertical_ref: VerticalRef {
            datum: "NAVD88".to_owned(),
            units: "m".to_owned(),
            epoch: None,
        },
        metric: LocalMetricSpec {
            max_scale_anisotropy_ppm: 100,
            max_tile_convergence_var_ddeg: 5,
            slope_err_permille,
        },
        cell_m: 30,
        tile_cells: 4,
        terrain_subgrid_m,
        convergence: vec![(TileId { y: 0, x: 0 }, 0)],
        inputs: vec![SourceInput {
            source: SourceRef(Digest32([0x22; 32])),
            sha256: Sha256([0x33; 32]),
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage {
                year: 2025,
                edition: "SYN-2025".to_owned(),
            },
        }],
        producer: Producer::FforestGeo {
            version: "0.1.0".to_owned(),
        },
        grid_origin_mm: [0, 0],
        transforms: vec![Digest32([0x44; 32])],
        tolerances: [10, 5, 100, 250],
        horizon_start: ForestTime::from_micros(T_2026_US),
    }
}

fn nominal_sim_class(p90: u16) -> TerrainClass {
    if p90 <= SIM_THRESHOLDS[0] {
        TerrainClass::Ground
    } else if p90 <= SIM_THRESHOLDS[1] {
        TerrainClass::GroundSteep
    } else if p90 <= SIM_THRESHOLDS[2] {
        TerrainClass::CableCandidate
    } else {
        TerrainClass::Unknown
    }
}

fn build_lb_unknown_min_artifact() -> LandbaseArtifact {
    let tile = TileId { y: 0, x: 0 };
    let specs: [(&str, u16, u16); 5] = [
        ("S1", 0, 0),
        ("S2", 0, 1),
        ("S3", 2, 0),
        ("S4", 3, 3),
        ("S5", 1, 3),
    ];
    let mut dict_stand = vec![vec![]];
    let mut atoms = Vec::new();
    let mut coverage = Vec::new();
    let mut areas = Vec::new();
    let mut footprints = Vec::new();
    let mut s1_fp_ref = None;
    let mut s5_fp_ref = None;

    for (slot_off, &(name, row, col)) in specs.iter().enumerate() {
        let sid = StandId::new(name).unwrap();
        let uref = UnitRef::Stand(sid.clone());
        let slot = (slot_off + 1) as u32;
        dict_stand.push(vec![sid]);
        let cell = CellId { tile, row, col };
        atoms.push(CoverageAtom {
            cell,
            idx: 0,
            slots: [slot, 0, 0, 0, 0, 0],
            area_cm2: FULL_CELL_CM2,
        });
        coverage.push(Coverage {
            cell,
            unit: uref.clone(),
            area_cm2: FULL_CELL_CM2,
        });
        let area_qty = ExactQty::new(i128::from(FULL_CELL_CM2), 4, UNIT_SQUARE_METRE);
        areas.push(AreaRow {
            unit: uref,
            area: AreaGis {
                bound: area_bound(&area_qty, 100),
                area: area_qty,
                class: EvidenceClass::Derived,
            },
        });
        let (fp_row, fp_ref) = make_exact_fp(cell, 0);
        if name == "S1" {
            s1_fp_ref = Some(fp_ref);
        } else if name == "S5" {
            s5_fp_ref = Some(fp_ref);
        }
        footprints.push(fp_row);
    }

    let known_from_1984 = ForestTime::from_micros(T_1984_US);
    let knownness = vec![
        Knownness {
            unit: stand("S1"),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: known_from_1984,
        },
        Knownness {
            unit: stand("S2"),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: known_from_1984,
        },
        Knownness {
            unit: stand("S3"),
            terrain: Known::Unknown(UnknownWhy::NoEvidence),
            openings: Known::Unknown(UnknownWhy::NoEvidence),
            topology: Known::Unknown(UnknownWhy::NoEvidence),
            openings_known_from: known_from_1984,
        },
        Knownness {
            unit: stand("S4"),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: known_from_1984,
        },
        Knownness {
            unit: stand("S5"),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: known_from_1984,
        },
    ];

    let unit_terrain = vec![
        UnitTerrain {
            unit: stand("S1"),
            slope_p50_permille: 200,
            slope_p90_permille: 320,
            class: TerrainClass::Ground,
            source: TerrainSource::Dem30,
        },
        UnitTerrain {
            unit: stand("S2"),
            slope_p50_permille: 400,
            slope_p90_permille: 520,
            class: TerrainClass::CableCandidate,
            source: TerrainSource::Dem30,
        },
        UnitTerrain {
            unit: stand("S4"),
            slope_p50_permille: 0,
            slope_p90_permille: 0,
            class: TerrainClass::Ground,
            source: TerrainSource::Dem30,
        },
        UnitTerrain {
            unit: stand("S5"),
            slope_p50_permille: 100,
            slope_p90_permille: 200,
            class: TerrainClass::Ground,
            source: TerrainSource::Dem30,
        },
    ];

    let adjacency = vec![Adjacency {
        a: stand("S1"),
        b: stand("S2"),
        shared_edge_mm: 30_000,
        corner_contact: false,
        gap_mm: 0,
        bearing_ddeg: Some(900),
    }];

    let openings = vec![
        OpeningRecord {
            unit: stand("S1"),
            footprint: s1_fp_ref.unwrap(),
            opened_at: Known::Is(ForestTime::from_micros(T_2010_06_01_US)),
            kind: OpeningKind::VerifiedClearcut,
            evidence: EvidenceRef {
                digest: Digest32([0x51; 32]),
            },
        },
        OpeningRecord {
            unit: stand("S5"),
            footprint: s5_fp_ref.unwrap(),
            opened_at: Known::Unknown(UnknownWhy::Unrecorded),
            kind: OpeningKind::VerifiedClearcut,
            evidence: EvidenceRef {
                digest: Digest32([0x55; 32]),
            },
        },
    ];

    let mut tables = Tables::empty();
    tables.dict_stand = dict_stand;
    tables.atoms = vec![TileAtomGroup { tile, atoms }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: u64::from(FULL_CELL_CM2) * 5,
    }];
    tables.coverage = coverage;
    tables.areas = areas;
    tables.footprints = footprints;
    tables.knownness = knownness;
    tables.unit_terrain = unit_terrain;
    tables.adjacency = adjacency;
    tables.openings = openings;

    LandbaseArtifact {
        manifest: base_manifest(None, 0),
        tables,
        amendment: None,
    }
}

fn load_artifact(art: &LandbaseArtifact) -> Landbase {
    let sealed = encode(art).expect("encode fixture");
    load(&sealed.bytes, &sealed.id).expect("load fixture")
}

fn assert_136_shape(err: &Refusal) {
    assert_eq!(err.code(), REF_136);
    assert_eq!(err.exit(), ExitCode(3));
    assert_eq!(err.fix_cmd(), None);
    assert_eq!(err.fix_hint(), HINT_136);
    assert_eq!(
        err.requires_input(),
        &[InputNeed::Arg {
            name: ArgName::new("--ops").unwrap(),
            kind: None,
        }]
    );
    assert!(err.alternatives().is_empty());
    let p8 = canonical::to_bytes(err).expect("refusal P-8 encode");
    let back: Refusal = canonical::from_bytes(&p8).expect("refusal P-8 decode");
    assert_eq!(&back, err);
}

fn assert_138_shape(err: &Refusal) {
    assert_eq!(err.code(), REF_138);
    assert_eq!(err.exit(), ExitCode(3));
    assert_eq!(err.fix_cmd(), None);
    assert_eq!(err.fix_hint(), HINT_138);
    assert_eq!(
        err.requires_input(),
        &[InputNeed::Arg {
            name: ArgName::new("--ops").unwrap(),
            kind: None,
        }]
    );
    assert!(err.alternatives().is_empty());
    let p8 = canonical::to_bytes(err).expect("refusal P-8 encode");
    let back: Refusal = canonical::from_bytes(&p8).expect("refusal P-8 decode");
    assert_eq!(&back, err);
}

fn next_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[test]
fn topology_unknown_refused() {
    let lb = load_artifact(&build_lb_unknown_min_artifact());
    let err = lb.require_adjacency(&stand("S3")).unwrap_err();
    assert_136_shape(&err);
    assert!(err.what().contains("topology"), "what={}", err.what());
    assert!(err.where_().as_str().contains("Stand:S3"));
    assert_eq!(MVC0_OPENINGS_KNOWN_FROM_US, T_1985_US);
}

#[test]
fn known_empty_adjacency_returns_empty() {
    let lb = load_artifact(&build_lb_unknown_min_artifact());
    assert_eq!(lb.known_adjacency(&stand("S4")), Known::Is(&[][..]));
    assert_eq!(lb.require_adjacency(&stand("S4")).unwrap(), &[]);
}

#[test]
fn unknown_adjacency_refuses_136() {
    let lb = load_artifact(&build_lb_unknown_min_artifact());
    assert_eq!(
        lb.known_adjacency(&stand("S3")),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    let err = lb.require_adjacency(&stand("S3")).unwrap_err();
    assert_136_shape(&err);

    // Absent unit also returns Unknown(NoEvidence) and refuses 136.
    assert_eq!(
        lb.known_adjacency(&stand("S-ABSENT")),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_136_shape(&lb.require_adjacency(&stand("S-ABSENT")).unwrap_err());
}

#[test]
fn terrain_subgrid_missing_refused() {
    let mut art = build_lb_unknown_min_artifact();
    let lb = load_artifact(&art);
    let err = lb.require_terrain_subgrid(&stand("S2")).unwrap_err();
    assert_138_shape(&err);
    assert!(err.what().contains("TileId (0, 0)"), "what={}", err.what());

    // Setting terrain_subgrid_m = Some(10) and S2 source Dem10Sparse -> Ok.
    art.manifest.terrain_subgrid_m = Some(10);
    art.tables.unit_terrain[1].source = TerrainSource::Dem10Sparse;
    let lb_ok = load_artifact(&art);
    assert_eq!(
        lb_ok.require_terrain_subgrid(&stand("S2")).unwrap().source,
        TerrainSource::Dem10Sparse
    );

    // NativeFine { res_dm: 100 } (10.0 m) -> Ok.
    art.tables.unit_terrain[1].source = TerrainSource::NativeFine { res_dm: 100 };
    let lb_fine = load_artifact(&art);
    assert_eq!(
        lb_fine
            .require_terrain_subgrid(&stand("S2"))
            .unwrap()
            .source,
        TerrainSource::NativeFine { res_dm: 100 }
    );

    // NativeFine { res_dm: 101 } (10.1 m, coarser than 10 m) -> 138.
    art.tables.unit_terrain[1].source = TerrainSource::NativeFine { res_dm: 101 };
    let lb_coarse = load_artifact(&art);
    let err_coarse = lb_coarse.require_terrain_subgrid(&stand("S2")).unwrap_err();
    assert_138_shape(&err_coarse);
    assert!(err_coarse.what().contains("TileId (0, 0)"));
}

#[test]
fn terrain_unknown_refused() {
    let lb = load_artifact(&build_lb_unknown_min_artifact());
    assert_eq!(
        lb.known_terrain(&stand("S3")),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    let err = lb.require_terrain(&stand("S3")).unwrap_err();
    assert_136_shape(&err);
    assert!(err.what().contains("terrain"), "what={}", err.what());
}

#[test]
fn flat_known_terrain_is_not_unknown() {
    let lb = load_artifact(&build_lb_unknown_min_artifact());
    let ut = lb.require_terrain(&stand("S4")).unwrap();
    assert_eq!(ut.slope_p90_permille, 0);
    assert_eq!(
        lb.require_terrain_class(&stand("S4"), &sim_world(), None)
            .unwrap(),
        TerrainRead::Class(TerrainClass::Ground)
    );
}

#[test]
fn opened_at_unknown_refused() {
    let lb = load_artifact(&build_lb_unknown_min_artifact());
    let recs = lb
        .require_openings(&stand("S5"), ForestTime::from_micros(T_1984_US))
        .unwrap();
    assert_eq!(recs.len(), 1);
    let err = lb.require_opened_at(recs[0]).unwrap_err();
    assert_136_shape(&err);
    assert!(err.what().contains("opened_at"), "what={}", err.what());
}

#[test]
fn opening_history_before_window_refused() {
    let mut art = build_lb_unknown_min_artifact();
    let lb = load_artifact(&art);
    let err = lb
        .require_openings(&stand("S1"), ForestTime::from_micros(T_1980_US))
        .unwrap_err();
    assert_136_shape(&err);
    assert!(err.what().contains("1980-01-01"), "what={}", err.what());

    let recs = lb
        .require_openings(&stand("S1"), ForestTime::from_micros(T_1984_US))
        .unwrap();
    assert_eq!(recs.len(), 1);
    assert_eq!(
        lb.require_opened_at(recs[0]).unwrap(),
        ForestTime::from_micros(T_2010_06_01_US)
    );

    // Owner records moving S1 known_from back to 1970-01-01 admits the 1980 query.
    art.tables.knownness[0].openings_known_from = ForestTime::from_micros(T_1970_US);
    let lb_owner = load_artifact(&art);
    let recs_1980 = lb_owner
        .require_openings(&stand("S1"), ForestTime::from_micros(T_1980_US))
        .unwrap();
    assert_eq!(recs_1980.len(), 1);

    // MVC-0 rule (B3D-WP-04-113): 1985-01-01T00:00:00Z refuses a 1984 query.
    art.tables.knownness[0].openings_known_from =
        ForestTime::from_micros(MVC0_OPENINGS_KNOWN_FROM_US);
    let lb_mvc0 = load_artifact(&art);
    assert_136_shape(
        &lb_mvc0
            .require_openings(&stand("S1"), ForestTime::from_micros(T_1984_US))
            .unwrap_err(),
    );
    assert_eq!(
        lb_mvc0
            .require_openings(&stand("S1"), ForestTime::from_micros(T_1985_US))
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn openings_known_empty_is_never_cut() {
    let lb = load_artifact(&build_lb_unknown_min_artifact());
    let s2 = lb
        .require_openings(&stand("S2"), ForestTime::from_micros(T_1984_US))
        .unwrap();
    assert!(s2.is_empty());
    let err = lb
        .require_openings(&stand("S3"), ForestTime::from_micros(T_1984_US))
        .unwrap_err();
    assert_136_shape(&err);
}

#[test]
fn terrain_class_sim_thresholds() {
    let sim = sim_world();
    for (p90, expected) in [
        (0, TerrainClass::Ground),
        (349, TerrainClass::Ground),
        (351, TerrainClass::GroundSteep),
        (499, TerrainClass::GroundSteep),
        (501, TerrainClass::CableCandidate),
        (699, TerrainClass::CableCandidate),
    ] {
        assert_eq!(
            terrain_class(Known::Is(p90), 0, &sim, None),
            Known::Is(TerrainRead::Class(expected)),
            "p90={p90}"
        );
    }
    assert_eq!(
        terrain_class(Known::Is(701), 0, &sim, None),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(
        terrain_class(Known::Unknown(UnknownWhy::NoEvidence), 0, &sim, None),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    let approved = TerrainThresholds {
        region: "tx-la".to_owned(),
        edition: "ed-1".to_owned(),
        max_slope_permille: [300, 450, 650],
    };
    assert_eq!(
        terrain_class(Known::Is(320), 0, &sim, Some(&approved)),
        Known::Is(TerrainRead::Class(TerrainClass::GroundSteep))
    );
}

#[test]
fn exact_bound_err0_indeterminate() {
    let sim = sim_world();
    for bound in [350u16, 500, 700] {
        assert_eq!(
            terrain_class(Known::Is(bound), 0, &sim, None),
            Known::Is(TerrainRead::Indeterminate),
            "bound={bound}"
        );
        let mut art = build_lb_unknown_min_artifact();
        art.tables.unit_terrain[0].slope_p90_permille = bound;
        art.tables.unit_terrain[0].class = nominal_sim_class(bound);
        let lb = load_artifact(&art);
        let err = lb
            .require_terrain_class(&stand("S1"), &sim, None)
            .unwrap_err();
        assert_136_shape(&err);
        assert!(err.what().contains("indeterminate"), "what={}", err.what());
    }
}

#[test]
fn cable_subgrid_edition_refuses_138() {
    let mut art = build_lb_unknown_min_artifact();
    let lb = load_artifact(&art);
    // S2 is CableCandidate (p90=520) on Dem30.
    assert!(lb.require_terrain_subgrid_m(&stand("S2"), None).is_ok());
    let err = lb
        .require_terrain_subgrid_m(&stand("S2"), Some(10))
        .unwrap_err();
    assert_138_shape(&err);
    assert!(err.what().contains("TileId (0, 0)"));

    art.manifest.terrain_subgrid_m = Some(10);
    art.tables.unit_terrain[1].source = TerrainSource::Dem10Sparse;
    let lb_ok = load_artifact(&art);
    assert!(
        lb_ok
            .require_terrain_subgrid_m(&stand("S2"), Some(10))
            .is_ok()
    );
}

#[test]
fn terrain_class_outside_sim_unapproved_unknown() {
    let lb = load_artifact(&build_lb_unknown_min_artifact());
    for w in [replay_world(), shadow_world(), real_world()] {
        for p90 in [0u16, 320, 701] {
            assert_eq!(
                terrain_class(Known::Is(p90), 0, &w, None),
                Known::Unknown(UnknownWhy::NoEvidence)
            );
        }
        assert_136_shape(
            &lb.require_terrain_class(&stand("S1"), &w, None)
                .unwrap_err(),
        );
    }
    let approved = TerrainThresholds {
        region: "tx-la".to_owned(),
        edition: "v1".to_owned(),
        max_slope_permille: [350, 500, 700],
    };
    assert_eq!(
        lb.require_terrain_class(&stand("S1"), &real_world(), Some(&approved))
            .unwrap(),
        TerrainRead::Class(TerrainClass::Ground)
    );
}

#[test]
fn terrain_class_indeterminate_straddle() {
    let sim = sim_world();
    assert_eq!(
        terrain_class(Known::Is(345), 10, &sim, None),
        Known::Is(TerrainRead::Indeterminate)
    );
    assert_eq!(
        terrain_class(Known::Is(355), 10, &sim, None),
        Known::Is(TerrainRead::Indeterminate)
    );
    assert_eq!(
        terrain_class(Known::Is(330), 10, &sim, None),
        Known::Is(TerrainRead::Class(TerrainClass::Ground))
    );
    assert_eq!(
        terrain_class(Known::Is(495), 10, &sim, None),
        Known::Is(TerrainRead::Indeterminate)
    );

    let mut art = build_lb_unknown_min_artifact();
    art.manifest.metric.slope_err_permille = 10;
    art.tables.unit_terrain[0].slope_p90_permille = 345;
    let lb = load_artifact(&art);
    let err = lb
        .require_terrain_class(&stand("S1"), &sim, None)
        .unwrap_err();
    assert_136_shape(&err);
    assert!(err.what().contains("indeterminate"));
}

#[test]
fn terrain_class_above_maximum_blocked() {
    let sim = sim_world();
    assert_eq!(
        terrain_class(Known::Is(701), 0, &sim, None),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    let mut art = build_lb_unknown_min_artifact();
    art.tables.unit_terrain[0].slope_p90_permille = 701;
    art.tables.unit_terrain[0].class = TerrainClass::Unknown;
    let lb = load_artifact(&art);
    assert_eq!(
        lb.require_terrain_class(&stand("S1"), &sim, None).unwrap(),
        TerrainRead::Class(TerrainClass::Unknown)
    );
}

#[test]
fn inferred_opening_indeterminate_blocks_136() {
    // Under wedge-txla-assumed-v1 (B3D-WP-04-10, -39), counted = {VerifiedClearcut, VerifiedSalvage};
    // any inferred opening is Indeterminate and maps to refuse_136(..., InferredUnderHarvestOnly).
    let lb = load_artifact(&build_lb_unknown_min_artifact());
    let kind = OpeningKind::LcmsFastLossInferred;
    let is_indeterminate = matches!(
        kind,
        OpeningKind::LcmsFastLossInferred | OpeningKind::LandfireDisturbanceInferred
    );
    assert!(is_indeterminate);
    let err = refuse_136(&lb, &stand("S1"), UnknownCause::InferredUnderHarvestOnly);
    assert_136_shape(&err);
    assert!(
        err.what().contains("inferred opening under a harvest-only edition"),
        "what={}",
        err.what()
    );
}

#[test]
fn refusal_next_actions_match_13_6() {
    let lb = load_artifact(&build_lb_unknown_min_artifact());
    let r136 = refuse_136(&lb, &stand("S3"), UnknownCause::Topology);
    assert_136_shape(&r136);
    assert!(r136.where_().as_str().contains(&lb.id().0.to_hex()));

    let r138 = refuse_138(&lb, &stand("S2"), &[TileId { y: 0, x: 0 }, TileId { y: -1, x: 2 }]);
    assert_138_shape(&r138);
    assert!(r138.where_().as_str().contains(&lb.id().0.to_hex()));
    assert!(r138.what().contains("TileId (-1, 2)"));
    assert!(r138.what().contains("TileId (0, 0)"));
}

#[test]
fn unknown_counts_per_layer() {
    let mut art = build_lb_unknown_min_artifact();
    let lb = load_artifact(&art);
    assert_eq!(
        lb.unknown_counts(),
        (
            UnknownTally {
                terrain: 1,
                openings: 1,
                topology: 1,
            },
            1
        )
    );

    // Removing S4's knownness row leaves S4 in coverage/areas -> counts as Unknown in all 3.
    art.tables.knownness.retain(|k| k.unit != stand("S4"));
    let lb2 = load_artifact(&art);
    assert_eq!(
        lb2.unknown_counts(),
        (
            UnknownTally {
                terrain: 2,
                openings: 2,
                topology: 2,
            },
            1
        )
    );
}

fn gen_random_landbase(rng: &mut u64) -> (LandbaseArtifact, Vec<UnitRef>) {
    let tile = TileId { y: 0, x: 0 };
    let tile_cells = 4 + (next_u64(rng) % 5) as u32; // 4..=8
    let n_stands = 3 + (next_u64(rng) % 10) as usize; // 3..=12
    let mut dict_stand = vec![vec![]];
    let mut atoms = Vec::new();
    let mut coverage = Vec::new();
    let mut areas = Vec::new();
    let mut footprints = Vec::new();
    let mut knownness = Vec::new();
    let mut unit_terrain = Vec::new();
    let mut adjacency = Vec::new();
    let mut openings = Vec::new();
    let mut units = Vec::new();

    for i in 0..n_stands {
        let name = format!("R{i:02}");
        let sid = StandId::new(&name).unwrap();
        let uref = UnitRef::Stand(sid.clone());
        units.push(uref.clone());
        dict_stand.push(vec![sid]);
        let row = (i as u32 / tile_cells) as u16;
        let col = (i as u32 % tile_cells) as u16;
        let cell = CellId { tile, row, col };
        atoms.push(CoverageAtom {
            cell,
            idx: 0,
            slots: [(i + 1) as u32, 0, 0, 0, 0, 0],
            area_cm2: FULL_CELL_CM2,
        });
        coverage.push(Coverage {
            cell,
            unit: uref.clone(),
            area_cm2: FULL_CELL_CM2,
        });
        let q = ExactQty::new(i128::from(FULL_CELL_CM2), 4, UNIT_SQUARE_METRE);
        areas.push(AreaRow {
            unit: uref.clone(),
            area: AreaGis {
                bound: area_bound(&q, 100),
                area: q,
                class: EvidenceClass::Derived,
            },
        });
        let (fp_row, fp_ref) = make_exact_fp(cell, 0);
        footprints.push(fp_row);

        let absent_row = next_u64(rng).is_multiple_of(7);
        if absent_row {
            continue;
        }
        let k_ter = (next_u64(rng) & 1) == 0;
        let k_op = (next_u64(rng) & 1) == 0;
        let k_top = (next_u64(rng) & 1) == 0;
        let kf = if (next_u64(rng) & 1) == 0 {
            T_1984_US
        } else {
            T_1985_US
        };
        knownness.push(Knownness {
            unit: uref.clone(),
            terrain: if k_ter {
                Known::Is(())
            } else {
                Known::Unknown(UnknownWhy::NoEvidence)
            },
            openings: if k_op {
                Known::Is(())
            } else {
                Known::Unknown(UnknownWhy::Unrecorded)
            },
            topology: if k_top {
                Known::Is(())
            } else {
                Known::Unknown(UnknownWhy::OutsideMirror)
            },
            openings_known_from: ForestTime::from_micros(kf),
        });
        if k_ter {
            let p90 = match next_u64(rng) % 8 {
                0 => 0,
                1 => 350,
                2 => 500,
                3 => 700,
                4 => 750,
                _ => (next_u64(rng) % 900) as u16,
            };
            let source = match next_u64(rng) % 3 {
                0 => TerrainSource::Dem30,
                1 => TerrainSource::Dem10Sparse,
                _ => TerrainSource::NativeFine {
                    res_dm: 50 + (next_u64(rng) % 100) as u16,
                },
            };
            unit_terrain.push(UnitTerrain {
                unit: uref.clone(),
                slope_p50_permille: p90 / 2,
                slope_p90_permille: p90,
                class: nominal_sim_class(p90),
                source,
            });
        }
        if k_op && next_u64(rng).is_multiple_of(2) {
            let opened_at = if (next_u64(rng) & 1) == 0 {
                Known::Is(ForestTime::from_micros(T_2010_06_01_US))
            } else {
                Known::Unknown(UnknownWhy::Unrecorded)
            };
            let mut ev = [0u8; 32];
            ev[0] = i as u8;
            openings.push(OpeningRecord {
                unit: uref.clone(),
                footprint: fp_ref,
                opened_at,
                kind: OpeningKind::VerifiedClearcut,
                evidence: EvidenceRef {
                    digest: Digest32(ev),
                },
            });
        }
    }

    for pair in units.windows(2) {
        if next_u64(rng).is_multiple_of(3) {
            let a = &pair[0];
            let b = &pair[1];
            if knownness
                .iter()
                .any(|k| &k.unit == a && matches!(k.topology, Known::Is(())))
            {
                adjacency.push(Adjacency {
                    a: a.clone(),
                    b: b.clone(),
                    shared_edge_mm: 30_000,
                    corner_contact: false,
                    gap_mm: 0,
                    bearing_ddeg: Some(900),
                });
            }
        }
    }

    let mut manifest = base_manifest(
        if (next_u64(rng) & 1) == 0 {
            Some(10)
        } else {
            None
        },
        0,
    );
    manifest.tile_cells = tile_cells;
    let mut tables = Tables::empty();
    tables.dict_stand = dict_stand;
    tables.atoms = vec![TileAtomGroup { tile, atoms }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: u64::from(FULL_CELL_CM2) * n_stands as u64,
    }];
    tables.coverage = coverage;
    tables.areas = areas;
    tables.footprints = footprints;
    tables.knownness = knownness;
    tables.unit_terrain = unit_terrain;
    tables.adjacency = adjacency;
    tables.openings = openings;

    (
        LandbaseArtifact {
            manifest,
            tables,
            amendment: None,
        },
        units,
    )
}

#[test]
fn unknown_never_defaults() {
    let mut rng = 0xBD12_3000_0000_0001u64;
    let sim = sim_world();
    let since_1984 = ForestTime::from_micros(T_1984_US);
    for _ in 0..1_000 {
        let (art, units) = gen_random_landbase(&mut rng);
        let lb = load_artifact(&art);
        for u in &units {
            let kn = lb.knownness(u);
            match kn.terrain {
                Known::Unknown(why) => {
                    assert_eq!(lb.known_terrain(u), Known::Unknown(why));
                    assert_eq!(lb.require_terrain(u).unwrap_err().code(), REF_136);
                    assert_eq!(
                        lb.require_terrain_class(u, &sim, None).unwrap_err().code(),
                        REF_136
                    );
                    assert_eq!(lb.require_terrain_subgrid(u).unwrap_err().code(), REF_136);
                }
                Known::Is(()) => {
                    let stored = art.tables.unit_terrain.iter().find(|r| &r.unit == u).unwrap();
                    assert_eq!(lb.require_terrain(u).unwrap(), stored);
                }
            }
            match kn.topology {
                Known::Unknown(why) => {
                    assert_eq!(lb.known_adjacency(u), Known::Unknown(why));
                    assert_eq!(lb.require_adjacency(u).unwrap_err().code(), REF_136);
                }
                Known::Is(()) => {
                    let mut expected: Vec<Adjacency> = art
                        .tables
                        .adjacency
                        .iter()
                        .filter_map(|r| {
                            if &r.a == u {
                                Some(r.clone())
                            } else if &r.b == u {
                                Some(Adjacency {
                                    a: r.b.clone(),
                                    b: r.a.clone(),
                                    shared_edge_mm: r.shared_edge_mm,
                                    corner_contact: r.corner_contact,
                                    gap_mm: r.gap_mm,
                                    bearing_ddeg: r.bearing_ddeg.map(|d| (d + 1800) % 3600),
                                })
                            } else {
                                None
                            }
                        })
                        .collect();
                    expected.sort_by(|x, y| x.b.cmp(&y.b));
                    assert_eq!(lb.require_adjacency(u).unwrap(), expected.as_slice());
                }
            }
            match kn.openings {
                Known::Unknown(why) => {
                    assert_eq!(lb.known_openings(u, since_1984), Known::Unknown(why));
                    assert_eq!(
                        lb.require_openings(u, since_1984).unwrap_err().code(),
                        REF_136
                    );
                }
                Known::Is(()) if since_1984 < kn.openings_known_from => {
                    assert_eq!(
                        lb.known_openings(u, since_1984),
                        Known::Unknown(UnknownWhy::Unrecorded)
                    );
                    assert_eq!(
                        lb.require_openings(u, since_1984).unwrap_err().code(),
                        REF_136
                    );
                }
                Known::Is(()) => {
                    let got = lb.require_openings(u, since_1984).unwrap();
                    let expected_count = art
                        .tables
                        .openings
                        .iter()
                        .filter(|r| &r.unit == u)
                        .count();
                    assert_eq!(got.len(), expected_count);
                    for rec in got {
                        match rec.opened_at {
                            Known::Is(t) => assert_eq!(lb.require_opened_at(rec).unwrap(), t),
                            Known::Unknown(_) => {
                                assert_eq!(lb.require_opened_at(rec).unwrap_err().code(), REF_136);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn unknown_is_monotone() {
    let base_art = build_lb_unknown_min_artifact();
    let base_lb = load_artifact(&base_art);
    let sim = sim_world();
    let since = ForestTime::from_micros(T_1984_US);
    let all_units = [
        stand("S1"),
        stand("S2"),
        stand("S3"),
        stand("S4"),
        stand("S5"),
    ];

    for (idx, target) in all_units.iter().enumerate() {
        for layer in 0..3 {
            let mut mutated = base_art.clone();
            match layer {
                0 => mutated.tables.knownness[idx].terrain = Known::Unknown(UnknownWhy::NoEvidence),
                1 => {
                    mutated.tables.knownness[idx].openings = Known::Unknown(UnknownWhy::NoEvidence)
                }
                _ => {
                    mutated.tables.knownness[idx].topology = Known::Unknown(UnknownWhy::NoEvidence)
                }
            }
            let new_lb = load_artifact(&mutated);
            for u in &all_units {
                if u == target {
                    if base_lb.require_terrain(u).is_err() {
                        assert!(new_lb.require_terrain(u).is_err());
                    }
                    if base_lb.require_adjacency(u).is_err() {
                        assert!(new_lb.require_adjacency(u).is_err());
                    }
                    if base_lb.require_openings(u, since).is_err() {
                        assert!(new_lb.require_openings(u, since).is_err());
                    }
                    if base_lb.require_terrain_class(u, &sim, None).is_err() {
                        assert!(new_lb.require_terrain_class(u, &sim, None).is_err());
                    }
                    if base_lb.require_terrain_subgrid(u).is_err() {
                        assert!(new_lb.require_terrain_subgrid(u).is_err());
                    }
                } else {
                    assert_eq!(new_lb.known_terrain(u), base_lb.known_terrain(u));
                    assert_eq!(new_lb.known_adjacency(u), base_lb.known_adjacency(u));
                    assert_eq!(
                        matches!(new_lb.known_openings(u, since), Known::Is(_)),
                        matches!(base_lb.known_openings(u, since), Known::Is(_))
                    );
                }
            }
        }
    }
}
