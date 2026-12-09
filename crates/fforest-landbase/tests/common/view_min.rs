//! Shared deterministic `view_min` fixture builder for `BD-132` conformance tests and `view_probe`.
#![allow(dead_code)]

use fforest_core::data_contract::{EcoUnitCode, FvsSnEcoUnit, LicenceTier};
use fforest_core::ids::{
    AoaId, CellId, Digest32, EdgeId, EvidenceRef, ExternalOpeningId, LandbaseId, MarketNodeId,
    NodeId, ProvenanceRef, Sha256, SourceRef, StandId, TileId, UnitId,
};
use fforest_core::time::{ForestTime, SeasonMask};
use fforest_core::units::{EvidenceClass, ExactQty, Known, RuleEditionId, UnknownWhy};
use fforest_landbase::{
    Adjacency, AreaGis, AreaRow, CellTerrain, Coverage, CoverageAtom, CrsCode, DateSource,
    DistanceBasis, ExternalOpening, FaceId, FaceIncidence, FootprintRow, Formation, HarvestUnit,
    Knownness, Landbase, LandbaseArtifact, LandbaseManifest, LocalMetricSpec,
    MVC0_OPENINGS_KNOWN_FROM_US, MarketAttach, NetworkEdge, NodeCell, OpeningKind, OpeningRecord,
    Producer, RoadClass, RouteClaim, RouteGap, RouteGapReason, RouteProvenance, RouteProvenanceRow,
    SIM_THRESHOLDS, SimEcoDefault, SourceInput, StageReceipt, StandSite, Tables, TerrainClass,
    TerrainSource, TileAtomGroup, TileSumRow, UNIT_METRE, UNIT_SQUARE_METRE, UnitAccess,
    UnitFormation, UnitRef, UnitTerrain, VerticalRef, Vintage, WEDGE_EDITION_ID, area_bound,
    encode, load, opened_at_from, sim_eco_default_receipt_entry, stand_footprints, stand_site,
    unit_terrain,
};

pub const FULL_CELL: u32 = 9_000_000;
pub const T_2026_US: i64 = 1_767_225_600_000_000;
pub const TRANSFORM_STAND: Digest32 = Digest32([0xA5; 32]);
pub const EV_CLEARCUT: Digest32 = Digest32([0x31; 32]);
pub const EV_LCMS: Digest32 = Digest32([0x32; 32]);

pub fn tile0() -> TileId {
    TileId { y: 0, x: 0 }
}

pub fn cell(col: u16) -> CellId {
    CellId {
        tile: tile0(),
        row: 0,
        col,
    }
}

pub fn sid(s: &str) -> StandId {
    StandId::new(s).expect("valid StandId")
}

pub fn build_view_min_artifact(oracle: bool, with_network: bool) -> LandbaseArtifact {
    let _ = SIM_THRESHOLDS;
    let t0 = tile0();
    let c0 = cell(0);
    let c1 = cell(1);
    let c2 = cell(2);
    let c3 = cell(3);
    let c4 = cell(4);

    let s1 = sid("S1");
    let s2 = sid("S2");
    let s_iso = sid("S_ISO");
    let s_steep = sid("S_STEEP");
    let s_unk = sid("S_UNK");
    let ext1 = ExternalOpeningId::new("EXT-000001").unwrap();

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
        slope_permille: 345, // within slope_err_permille=10 of 350 -> Indeterminate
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
    let t_lookup = |c: &CellId| -> Option<CellTerrain> {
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
    .unwrap();
    let site_s2: StandSite = stand_site(
        &s2,
        &[tables.coverage[1].clone()],
        &t_lookup,
        &[(EcoUnitCode("221Ja".to_owned()), u64::from(FULL_CELL))],
    )
    .unwrap();
    let site_iso: StandSite =
        stand_site(&s_iso, &[tables.coverage[3].clone()], &t_lookup, &[]).unwrap();
    let site_steep: StandSite =
        stand_site(&s_steep, &[tables.coverage[5].clone()], &t_lookup, &[]).unwrap();
    tables.stand_site = vec![site_s1, site_s2, site_iso, site_steep];

    let ut_s1: UnitTerrain = unit_terrain(
        &UnitRef::Stand(s1.clone()),
        &[tables.coverage[0].clone()],
        &t_lookup,
        &|_| true,
    )
    .unwrap();
    let ut_s2 = unit_terrain(
        &UnitRef::Stand(s2.clone()),
        &[tables.coverage[1].clone()],
        &t_lookup,
        &|_| true,
    )
    .unwrap();
    let ut_iso = unit_terrain(
        &UnitRef::Stand(s_iso.clone()),
        &[tables.coverage[3].clone()],
        &t_lookup,
        &|_| true,
    )
    .unwrap();
    let ut_steep = unit_terrain(
        &UnitRef::Stand(s_steep.clone()),
        &[tables.coverage[5].clone()],
        &t_lookup,
        &|_| true,
    )
    .unwrap();
    assert_eq!(ut_s1.class, TerrainClass::Ground);
    assert_eq!(ut_s1.source, TerrainSource::Dem10Sparse);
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

    let f00 = FaceId::new(c0, 0).unwrap();
    let f01 = FaceId::new(c0, 1).unwrap();
    let f10 = FaceId::new(c1, 0).unwrap();
    tables.face_incidence = vec![FaceIncidence {
        a: f00,
        b: f01,
        shared_edge_mm: 30_000,
        corner_contact: false,
        gap_mm: 0,
        bearing_ddeg: Some(900),
        edition: RuleEditionId(WEDGE_EDITION_ID.to_owned()),
    }];

    // Stand ExactFaces footprints (B3D-WP-04-106) + opening footprints + external opening footprint.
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
            evidence: EvidenceRef { digest: EV_CLEARCUT },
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

    let sim_def = SimEcoDefault {
        key: FvsSnEcoUnit("SYN-ECO-Z".to_owned()),
    };
    tables.receipts = vec![StageReceipt {
        stage: 8,
        name: "openings".to_owned(),
        inputs: vec![EV_CLEARCUT, EV_LCMS],
        outputs: vec![sim_eco_default_receipt_entry(&sim_def)],
        counts: vec![("openings".to_owned(), 2), ("eco_unknown".to_owned(), 3)],
        tolerances: [10, 5, 100, 250],
    }];

    if with_network {
        let n0 = NodeId::new("N0").unwrap();
        let n1 = NodeId::new("N1").unwrap();
        let e1 = EdgeId::new("E1").unwrap();
        let mill1 = MarketNodeId::new("MILL-1").unwrap();
        let mill2 = MarketNodeId::new("MILL-2").unwrap();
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
        tables.receipts.push(StageReceipt {
            stage: 9,
            name: "routes".to_owned(),
            inputs: vec![],
            outputs: vec![],
            counts: vec![("claims".to_owned(), 1), ("gaps".to_owned(), 2)],
            tolerances: [10, 5, 100, 250],
        });
    }

    LandbaseArtifact {
        manifest,
        tables,
        amendment: None,
    }
}

pub fn load_view_min(oracle: bool, with_network: bool) -> (Landbase, Vec<u8>) {
    let sealed = encode(&build_view_min_artifact(oracle, with_network)).expect("seal view_min");
    let lb = load(&sealed.bytes, &sealed.id).expect("load view_min");
    (lb, sealed.bytes)
}
