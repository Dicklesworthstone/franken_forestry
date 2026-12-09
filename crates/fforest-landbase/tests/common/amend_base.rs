//! Shared deterministic `amend_base` fixture builder for `BD-140` tests and `amend_probe`.
//!
//! 2x2-cell single-tile `(0,0)` basket (plus optional second tile `(0,1)` helper for multi-tile
//! splice parity) with stands `S1`–`S4`, parcel `P1` on `S1`, one `LcmsFastLossInferred` opening
//! on `S3` with an `ExactFaces` footprint, and split-target face `F7` (`(0,0,1,1, idx=0)` under
//! stand `S4`, 9,000,000 cm² split into 4,000,000 + 5,000,000 cm² on `RefineFace`).
#![allow(dead_code)]

use std::collections::BTreeSet;

use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    AoaId, CellId, Digest32, EvidenceRef, FootprintGranularity, FootprintRef, LandbaseId,
    ParcelId, Sha256, SourceRef, StandId, TileId, UnitId,
};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, RuleEditionId, UnknownWhy};
use fforest_landbase::{
    Adjacency, AmendOp, AmendmentFaceMap, AreaGis, AreaRow, CellTerrain, Coverage, CoverageAtom,
    CrsCode, FaceId, FaceIncidence, FootprintRow, Formation, HarvestUnit, Knownness, Landbase,
    LandbaseArtifact, LandbaseManifest, LocalMetricSpec, OpeningKind, OpeningRecord, Producer,
    RecompiledTiles, Sealed, SourceInput, StageReceipt, Tables, TileAtomGroup,
    TileSumRow, UNIT_SQUARE_METRE, UnitFormation, UnitRef, VerticalRef, Vintage, area_bound,
    encode, footprint_atoms_digest, footprint_faces_digest, load, source_role_output_entry,
};

pub const HORIZON_2026_US: i64 = 1_767_225_600_000_000; // 2026-01-01T00:00:00Z
pub const OPENED_2020_US: i64 = 1_577_836_800_000_000; // 2020-01-01T00:00:00Z
pub const CELL_CM2: u32 = 9_000_000;
pub const TOL: [u32; 4] = [10, 5, 100, 250];

pub fn src_stand() -> SourceRef {
    SourceRef(Digest32([0x11; 32]))
}
pub fn src_dem() -> SourceRef {
    SourceRef(Digest32([0x22; 32]))
}
pub fn src_split() -> SourceRef {
    SourceRef(Digest32([0x33; 32]))
}
pub fn src_refine() -> SourceRef {
    SourceRef(Digest32([0x44; 32]))
}

pub fn ev_lcms() -> EvidenceRef {
    EvidenceRef {
        digest: Digest32([0xA1; 32]),
    }
}
pub fn ev_landfire() -> EvidenceRef {
    EvidenceRef {
        digest: Digest32([0xA2; 32]),
    }
}
pub fn ev_owner_1() -> EvidenceRef {
    EvidenceRef {
        digest: Digest32([0xB1; 32]),
    }
}
pub fn ev_notice_2() -> EvidenceRef {
    EvidenceRef {
        digest: Digest32([0xB2; 32]),
    }
}
pub fn ev_lcms_new() -> EvidenceRef {
    EvidenceRef {
        digest: Digest32([0xA3; 32]),
    }
}
pub fn ev_owner_3() -> EvidenceRef {
    EvidenceRef {
        digest: Digest32([0xB3; 32]),
    }
}
pub fn ev_unadmitted() -> EvidenceRef {
    EvidenceRef {
        digest: Digest32([0xEE; 32]),
    }
}

pub fn cell(row: u16, col: u16) -> CellId {
    CellId {
        tile: TileId { y: 0, x: 0 },
        row,
        col,
    }
}

pub fn face_f7() -> FaceId {
    // Cell (1, 1) under S4: the planted split-target face (idx = 0).
    FaceId::new(cell(1, 1), 0).expect("face F7")
}

pub fn face_parcel_s1() -> FaceId {
    // Cell (0, 0) under S1 + Parcel P1 (slots[1] = 1 != 0).
    FaceId::new(cell(0, 0), 0).expect("face S1")
}

fn area_for(cm2: u64, producer: &Producer) -> AreaGis {
    let class = match producer {
        Producer::FforestGeo { .. } => EvidenceClass::Derived,
        Producer::ExternalOracle { .. } => EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0; 32])),
        },
    };
    let area = ExactQty::new(i128::from(cm2), 4, UNIT_SQUARE_METRE);
    AreaGis {
        bound: area_bound(&area, TOL[2]),
        area,
        class,
    }
}

pub fn exact_fp_row(keys: Vec<(CellId, u16)>) -> FootprintRow {
    let mut atom_keys = keys;
    atom_keys.sort();
    let face_ids: Vec<FaceId> = atom_keys
        .iter()
        .map(|&(c, idx)| FaceId::new(c, idx).expect("valid face"))
        .collect();
    let atoms = footprint_atoms_digest(&atom_keys);
    let faces = footprint_faces_digest(&face_ids);
    FootprintRow {
        atoms,
        granularity: FootprintGranularity::ExactFaces { faces },
        atom_keys,
        face_ids,
    }
}

pub fn build_amend_base_artifact(producer: Producer) -> LandbaseArtifact {
    let tile = TileId { y: 0, x: 0 };
    let s1 = StandId::new("S1").unwrap();
    let s2 = StandId::new("S2").unwrap();
    let s3 = StandId::new("S3").unwrap();
    let s4 = StandId::new("S4").unwrap();
    let p1 = ParcelId::new("P1").unwrap();
    let edition = RuleEditionId("wedge-txla-assumed-v1".into());

    let mut inputs = vec![
        SourceInput {
            source: src_stand(),
            sha256: Sha256([0x12; 32]),
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage {
                year: 2024,
                edition: "v1".into(),
            },
        },
        SourceInput {
            source: src_dem(),
            sha256: Sha256([0x23; 32]),
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage {
                year: 2024,
                edition: "v1".into(),
            },
        },
    ];
    inputs.sort_by_key(|a| a.source.0.0);

    let manifest = LandbaseManifest {
        crs: CrsCode("EPSG:5070".into()),
        vertical_ref: VerticalRef {
            datum: "NAVD88".into(),
            units: "m".into(),
            epoch: None,
        },
        metric: LocalMetricSpec {
            max_scale_anisotropy_ppm: 100,
            max_tile_convergence_var_ddeg: 5,
            slope_err_permille: 10,
        },
        cell_m: 30,
        tile_cells: 16,
        terrain_subgrid_m: None,
        grid_origin_mm: [0, 0],
        convergence: vec![(tile, 0)],
        horizon_start: ForestTime::from_micros(HORIZON_2026_US),
        tolerances: TOL,
        producer: producer.clone(),
        inputs,
        transforms: vec![Digest32([0x51; 32]), Digest32([0x52; 32])],
    };

    let c00 = cell(0, 0);
    let c01 = cell(0, 1);
    let c10 = cell(1, 0);
    let c11 = cell(1, 1);

    let atoms = vec![TileAtomGroup {
        tile,
        atoms: vec![
            CoverageAtom {
                cell: c00,
                idx: 0,
                slots: [1, 1, 0, 0, 0, 0], // S1 + Parcel P1
                area_cm2: CELL_CM2,
            },
            CoverageAtom {
                cell: c01,
                idx: 0,
                slots: [2, 0, 0, 0, 0, 0], // S2
                area_cm2: CELL_CM2,
            },
            CoverageAtom {
                cell: c10,
                idx: 0,
                slots: [3, 0, 0, 0, 0, 0], // S3
                area_cm2: CELL_CM2,
            },
            CoverageAtom {
                cell: c11,
                idx: 0,
                slots: [4, 0, 0, 0, 0, 0], // S4 (face F7)
                area_cm2: CELL_CM2,
            },
        ],
    }];

    let fp_s1 = exact_fp_row(vec![(c00, 0)]);
    let fp_s2 = exact_fp_row(vec![(c01, 0)]);
    let fp_s3 = exact_fp_row(vec![(c10, 0)]);
    let fp_s4 = exact_fp_row(vec![(c11, 0)]);
    let mut footprints = vec![fp_s1, fp_s2, fp_s3.clone(), fp_s4];
    footprints.sort_by_key(|f| f.atoms);

    let f_s1 = FaceId::new(c00, 0).unwrap();
    let f_s2 = FaceId::new(c01, 0).unwrap();
    let f_s3 = FaceId::new(c10, 0).unwrap();
    let f_s4 = FaceId::new(c11, 0).unwrap();

    let mut face_incidence = vec![
        FaceIncidence {
            a: f_s1,
            b: f_s2,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(900),
            edition: edition.clone(),
        },
        FaceIncidence {
            a: f_s1,
            b: f_s3,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
            edition: edition.clone(),
        },
        FaceIncidence {
            a: f_s2,
            b: f_s4,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
            edition: edition.clone(),
        },
        FaceIncidence {
            a: f_s3,
            b: f_s4,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(900),
            edition,
        },
    ];
    face_incidence.sort_by(|x, y| (x.a, x.b, x.edition.0.as_str()).cmp(&(y.a, y.b, y.edition.0.as_str())));

    let mut stage1_outputs = vec![
        source_role_output_entry("stand", src_stand().0),
        source_role_output_entry("dem", src_dem().0),
    ];
    stage1_outputs.sort_by(|a, b| a.0.cmp(&b.0));

    let mut stage8_outputs = vec![
        source_role_output_entry("opening_lcms", ev_lcms().digest),
        source_role_output_entry("opening_lcms", ev_lcms_new().digest),
        source_role_output_entry("opening_landfire", ev_landfire().digest),
        source_role_output_entry("opening_owner", ev_owner_1().digest),
        source_role_output_entry("opening_harvest_notice", ev_notice_2().digest),
        source_role_output_entry("opening_owner", ev_owner_3().digest),
    ];
    stage8_outputs.sort_by(|a, b| a.0.cmp(&b.0));

    let mut areas = vec![
        AreaRow {
            unit: UnitRef::Parcel(p1.clone()),
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        AreaRow {
            unit: UnitRef::Stand(s1.clone()),
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        AreaRow {
            unit: UnitRef::Stand(s2.clone()),
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        AreaRow {
            unit: UnitRef::Stand(s3.clone()),
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        AreaRow {
            unit: UnitRef::Stand(s4.clone()),
            area: area_for(u64::from(CELL_CM2), &producer),
        },
    ];
    areas.sort_by(|a, b| a.unit.cmp(&b.unit));

    let mut coverage = vec![
        Coverage {
            unit: UnitRef::Parcel(p1.clone()),
            cell: c00,
            area_cm2: CELL_CM2,
        },
        Coverage {
            unit: UnitRef::Stand(s1.clone()),
            cell: c00,
            area_cm2: CELL_CM2,
        },
        Coverage {
            unit: UnitRef::Stand(s2.clone()),
            cell: c01,
            area_cm2: CELL_CM2,
        },
        Coverage {
            unit: UnitRef::Stand(s3.clone()),
            cell: c10,
            area_cm2: CELL_CM2,
        },
        Coverage {
            unit: UnitRef::Stand(s4.clone()),
            cell: c11,
            area_cm2: CELL_CM2,
        },
    ];
    coverage.sort_by(|a, b| a.unit.cmp(&b.unit).then_with(|| a.cell.cmp(&b.cell)));

    let knownness_for = |u: UnitRef| Knownness {
        unit: u,
        terrain: Known::Is(()),
        openings: Known::Is(()),
        topology: Known::Is(()),
        openings_known_from: ForestTime::from_micros(441_763_200_000_000),
    };
    let mut knownness = vec![
        knownness_for(UnitRef::Parcel(p1.clone())),
        knownness_for(UnitRef::Stand(s1.clone())),
        knownness_for(UnitRef::Stand(s2.clone())),
        knownness_for(UnitRef::Stand(s3.clone())),
        knownness_for(UnitRef::Stand(s4.clone())),
    ];
    knownness.sort_by(|a, b| a.unit.cmp(&b.unit));

    let cell_terrain = vec![
        CellTerrain {
            cell: c00,
            slope_permille: 100,
            aspect_ddeg: Some(900),
            elev_dm: 1000,
        },
        CellTerrain {
            cell: c01,
            slope_permille: 120,
            aspect_ddeg: Some(1800),
            elev_dm: 1020,
        },
        CellTerrain {
            cell: c10,
            slope_permille: 140,
            aspect_ddeg: Some(2700),
            elev_dm: 1040,
        },
        CellTerrain {
            cell: c11,
            slope_permille: 160,
            aspect_ddeg: Some(0),
            elev_dm: 1060,
        },
    ];

    let harvest_units = vec![
        HarvestUnit {
            id: UnitId(0),
            stands: vec![s1.clone()],
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        HarvestUnit {
            id: UnitId(1),
            stands: vec![s2.clone()],
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        HarvestUnit {
            id: UnitId(2),
            stands: vec![s3.clone()],
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        HarvestUnit {
            id: UnitId(3),
            stands: vec![s4.clone()],
            area: area_for(u64::from(CELL_CM2), &producer),
        },
    ];
    let unit_formation = (0..4u32)
        .map(|i| UnitFormation {
            unit: UnitId(i),
            source: Formation::SingleStand,
        })
        .collect();

    let mut adjacency = vec![
        Adjacency {
            a: UnitRef::Stand(s1.clone()),
            b: UnitRef::Stand(s2.clone()),
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(900),
        },
        Adjacency {
            a: UnitRef::Stand(s1.clone()),
            b: UnitRef::Stand(s3.clone()),
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
        },
        Adjacency {
            a: UnitRef::Stand(s2.clone()),
            b: UnitRef::Stand(s4.clone()),
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
        },
        Adjacency {
            a: UnitRef::Stand(s3.clone()),
            b: UnitRef::Stand(s4.clone()),
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(900),
        },
    ];
    adjacency.sort_by(|x, y| x.a.cmp(&y.a).then_with(|| x.b.cmp(&y.b)));

    let mut tables = Tables::empty();
    tables.dict_stand = vec![vec![], vec![s1], vec![s2], vec![s3.clone()], vec![s4]];
    tables.dict_parcel = vec![vec![], vec![p1]];
    tables.atoms = atoms;
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: u64::from(CELL_CM2) * 4,
    }];
    tables.areas = areas;
    tables.coverage = coverage;
    tables.knownness = knownness;
    tables.cell_terrain = cell_terrain;
    tables.harvest_units = harvest_units;
    tables.unit_formation = unit_formation;
    tables.adjacency = adjacency;
    tables.face_incidence = face_incidence;
    tables.footprints = footprints;
    tables.openings = vec![OpeningRecord {
        unit: UnitRef::Stand(s3),
        footprint: FootprintRef {
            landbase: LandbaseId(Digest32([0; 32])),
            atoms: fp_s3.atoms,
            granularity: fp_s3.granularity,
        },
        opened_at: Known::Is(ForestTime::from_micros(OPENED_2020_US)),
        kind: OpeningKind::LcmsFastLossInferred,
        evidence: ev_lcms(),
    }];
    tables.receipts = vec![
        StageReceipt {
            stage: 1,
            name: "admit".into(),
            inputs: vec![src_stand().0, src_dem().0],
            outputs: stage1_outputs,
            counts: vec![("sources".into(), 2)],
            tolerances: TOL,
        },
        StageReceipt {
            stage: 8,
            name: "openings".into(),
            inputs: vec![ev_lcms().digest],
            outputs: stage8_outputs,
            counts: vec![("openings".into(), 1)],
            tolerances: TOL,
        },
    ];

    LandbaseArtifact {
        manifest,
        tables,
        amendment: None,
    }
}

pub fn default_producer() -> Producer {
    Producer::FforestGeo {
        version: "0.1.0-test".into(),
    }
}

pub fn build_amend_base() -> (Sealed, Landbase) {
    let art = build_amend_base_artifact(default_producer());
    let sealed = encode(&art).expect("encode amend_base");
    let lb = load(&sealed.bytes, &sealed.id).expect("load amend_base");
    (sealed, lb)
}

/// Canonical 4-op golden sequence from `BD-140` `amend_op_golden_order`:
/// `[AddOpening(o1, LcmsFastLossInferred), ReclassifyOpening(o1.unit, VerifiedPartialCut, ev1),
///   ReclassifyOpening(o1.unit, VerifiedClearcut, ev2), MergeStands([S1, S2])]`.
pub fn golden_ops() -> Vec<AmendOp> {
    let s1 = StandId::new("S1").unwrap();
    let s2 = StandId::new("S2").unwrap();
    let s4 = StandId::new("S4").unwrap();
    let fp_s4 = exact_fp_row(vec![(cell(1, 1), 0)]);
    let o1 = OpeningRecord {
        unit: UnitRef::Stand(s4.clone()),
        footprint: FootprintRef {
            landbase: LandbaseId(Digest32([0; 32])),
            atoms: fp_s4.atoms,
            granularity: fp_s4.granularity,
        },
        opened_at: Known::Unknown(UnknownWhy::Unrecorded),
        kind: OpeningKind::LcmsFastLossInferred,
        evidence: ev_lcms_new(),
    };
    vec![
        AmendOp::AddOpening(o1),
        AmendOp::ReclassifyOpening {
            unit: UnitRef::Stand(s4.clone()),
            kind: OpeningKind::VerifiedPartialCut,
            evidence: ev_owner_1(),
        },
        AmendOp::ReclassifyOpening {
            unit: UnitRef::Stand(s4),
            kind: OpeningKind::VerifiedClearcut,
            evidence: ev_notice_2(),
        },
        AmendOp::MergeStands(vec![s1, s2]),
    ]
}

/// Build the `RefineFace` op + `RecompiledTiles` splitting `F7` (`(1,1,0)`, 9,000,000 cm²) into
/// children `(1,1,1)` (4,000,000 cm²) and `(1,1,2)` (5,000,000 cm²), keeping untouched FaceIds intact.
pub fn refine_f7_inputs(base: &Landbase) -> (AmendOp, FootprintRow, RecompiledTiles) {
    let tile = TileId { y: 0, x: 0 };
    let c11 = cell(1, 1);
    let f7 = face_f7();
    let child1 = FaceId::new(c11, 1).unwrap();
    let child2 = FaceId::new(c11, 2).unwrap();
    let f_s2 = FaceId::new(cell(0, 1), 0).unwrap();
    let f_s3 = FaceId::new(cell(1, 0), 0).unwrap();
    let edition = RuleEditionId("wedge-txla-assumed-v1".into());

    let fp_child1 = exact_fp_row(vec![(c11, 1)]);
    let mut rep = Tables::empty();
    rep.atoms = vec![TileAtomGroup {
        tile,
        atoms: vec![
            CoverageAtom {
                cell: c11,
                idx: 1,
                slots: [4, 0, 0, 0, 0, 0],
                area_cm2: 4_000_000,
            },
            CoverageAtom {
                cell: c11,
                idx: 2,
                slots: [4, 0, 0, 0, 0, 0],
                area_cm2: 5_000_000,
            },
        ],
    }];
    rep.face_incidence = vec![
        FaceIncidence {
            a: f_s2,
            b: child1,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
            edition: edition.clone(),
        },
        FaceIncidence {
            a: f_s3,
            b: child2,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(900),
            edition: edition.clone(),
        },
        FaceIncidence {
            a: child1,
            b: child2,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
            edition,
        },
    ];
    rep.footprints = vec![fp_child1.clone()];

    let op = AmendOp::RefineFace {
        face: f7,
        by: src_refine(),
        map: AmendmentFaceMap {
            parent: f7,
            children: vec![child1, child2],
        },
    };
    let rec = RecompiledTiles {
        base: *base.id(),
        producer: base.manifest().producer.clone(),
        tiles: BTreeSet::from([tile]),
        replacement_tables: rep,
        replacement_transforms: None,
        terrain_subgrid_m: None,
    };
    (op, fp_child1, rec)
}

/// Build `SplitStand { stand: S4 }` `RecompiledTiles` splitting `S4` (cell `(1,1)`, 9,000,000 cm²)
/// into `S4A` (4,000,000 cm²) and `S4B` (5,000,000 cm²), plus the matching full-recompile artifact.
pub fn split_s4_inputs(base: &Landbase) -> (AmendOp, RecompiledTiles, LandbaseArtifact) {
    let tile = TileId { y: 0, x: 0 };
    let producer = base.manifest().producer.clone();
    let s1 = StandId::new("S1").unwrap();
    let s2 = StandId::new("S2").unwrap();
    let s3 = StandId::new("S3").unwrap();
    let s4 = StandId::new("S4").unwrap();
    let s4a = StandId::new("S4A").unwrap();
    let s4b = StandId::new("S4B").unwrap();
    let p1 = ParcelId::new("P1").unwrap();
    let edition = RuleEditionId("wedge-txla-assumed-v1".into());

    let c00 = cell(0, 0);
    let c01 = cell(0, 1);
    let c10 = cell(1, 0);
    let c11 = cell(1, 1);

    let mut full = build_amend_base_artifact(producer.clone());
    full.tables.dict_stand = vec![
        vec![],
        vec![s1.clone()],
        vec![s2.clone()],
        vec![s3.clone()],
        vec![s4a.clone()],
        vec![s4b.clone()],
    ];
    full.tables.atoms = vec![TileAtomGroup {
        tile,
        atoms: vec![
            CoverageAtom {
                cell: c00,
                idx: 0,
                slots: [1, 1, 0, 0, 0, 0],
                area_cm2: CELL_CM2,
            },
            CoverageAtom {
                cell: c01,
                idx: 0,
                slots: [2, 0, 0, 0, 0, 0],
                area_cm2: CELL_CM2,
            },
            CoverageAtom {
                cell: c10,
                idx: 0,
                slots: [3, 0, 0, 0, 0, 0],
                area_cm2: CELL_CM2,
            },
            CoverageAtom {
                cell: c11,
                idx: 0,
                slots: [4, 0, 0, 0, 0, 0],
                area_cm2: 4_000_000,
            },
            CoverageAtom {
                cell: c11,
                idx: 1,
                slots: [5, 0, 0, 0, 0, 0],
                area_cm2: 5_000_000,
            },
        ],
    }];
    full.tables.coverage = vec![
        Coverage {
            unit: UnitRef::Parcel(p1.clone()),
            cell: c00,
            area_cm2: CELL_CM2,
        },
        Coverage {
            unit: UnitRef::Stand(s1.clone()),
            cell: c00,
            area_cm2: CELL_CM2,
        },
        Coverage {
            unit: UnitRef::Stand(s2.clone()),
            cell: c01,
            area_cm2: CELL_CM2,
        },
        Coverage {
            unit: UnitRef::Stand(s3.clone()),
            cell: c10,
            area_cm2: CELL_CM2,
        },
        Coverage {
            unit: UnitRef::Stand(s4a.clone()),
            cell: c11,
            area_cm2: 4_000_000,
        },
        Coverage {
            unit: UnitRef::Stand(s4b.clone()),
            cell: c11,
            area_cm2: 5_000_000,
        },
    ];
    full.tables
        .coverage
        .sort_by(|a, b| a.unit.cmp(&b.unit).then_with(|| a.cell.cmp(&b.cell)));
    full.tables.areas = vec![
        AreaRow {
            unit: UnitRef::Parcel(p1.clone()),
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        AreaRow {
            unit: UnitRef::Stand(s1.clone()),
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        AreaRow {
            unit: UnitRef::Stand(s2.clone()),
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        AreaRow {
            unit: UnitRef::Stand(s3.clone()),
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        AreaRow {
            unit: UnitRef::Stand(s4a.clone()),
            area: area_for(4_000_000, &producer),
        },
        AreaRow {
            unit: UnitRef::Stand(s4b.clone()),
            area: area_for(5_000_000, &producer),
        },
    ];
    full.tables.areas.sort_by(|a, b| a.unit.cmp(&b.unit));

    let kn = |u: UnitRef| Knownness {
        unit: u,
        terrain: Known::Is(()),
        openings: Known::Is(()),
        topology: Known::Is(()),
        openings_known_from: ForestTime::from_micros(441_763_200_000_000),
    };
    full.tables.knownness = vec![
        kn(UnitRef::Parcel(p1)),
        kn(UnitRef::Stand(s1.clone())),
        kn(UnitRef::Stand(s2.clone())),
        kn(UnitRef::Stand(s3.clone())),
        kn(UnitRef::Stand(s4a.clone())),
        kn(UnitRef::Stand(s4b.clone())),
    ];
    full.tables.knownness.sort_by(|a, b| a.unit.cmp(&b.unit));

    full.tables.footprints = vec![
        exact_fp_row(vec![(c00, 0)]),
        exact_fp_row(vec![(c01, 0)]),
        exact_fp_row(vec![(c10, 0)]),
        exact_fp_row(vec![(c11, 0)]),
        exact_fp_row(vec![(c11, 1)]),
    ];
    full.tables.footprints.sort_by_key(|f| f.atoms);

    let f_s1 = FaceId::new(c00, 0).unwrap();
    let f_s2 = FaceId::new(c01, 0).unwrap();
    let f_s3 = FaceId::new(c10, 0).unwrap();
    let f_4a = FaceId::new(c11, 0).unwrap();
    let f_4b = FaceId::new(c11, 1).unwrap();
    full.tables.face_incidence = vec![
        FaceIncidence {
            a: f_s1,
            b: f_s2,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(900),
            edition: edition.clone(),
        },
        FaceIncidence {
            a: f_s1,
            b: f_s3,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
            edition: edition.clone(),
        },
        FaceIncidence {
            a: f_s2,
            b: f_4a,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
            edition: edition.clone(),
        },
        FaceIncidence {
            a: f_s3,
            b: f_4b,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(900),
            edition: edition.clone(),
        },
        FaceIncidence {
            a: f_4a,
            b: f_4b,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
            edition,
        },
    ];
    full.tables
        .face_incidence
        .sort_by(|x, y| (x.a, x.b, x.edition.0.as_str()).cmp(&(y.a, y.b, y.edition.0.as_str())));

    full.tables.adjacency = vec![
        Adjacency {
            a: UnitRef::Stand(s1.clone()),
            b: UnitRef::Stand(s2.clone()),
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(900),
        },
        Adjacency {
            a: UnitRef::Stand(s1.clone()),
            b: UnitRef::Stand(s3.clone()),
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
        },
        Adjacency {
            a: UnitRef::Stand(s2.clone()),
            b: UnitRef::Stand(s4a.clone()),
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
        },
        Adjacency {
            a: UnitRef::Stand(s3.clone()),
            b: UnitRef::Stand(s4b.clone()),
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(900),
        },
        Adjacency {
            a: UnitRef::Stand(s4a.clone()),
            b: UnitRef::Stand(s4b.clone()),
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: Some(1800),
        },
    ];
    full.tables
        .adjacency
        .sort_by(|x, y| x.a.cmp(&y.a).then_with(|| x.b.cmp(&y.b)));

    full.tables.harvest_units = vec![
        HarvestUnit {
            id: UnitId(0),
            stands: vec![s1],
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        HarvestUnit {
            id: UnitId(1),
            stands: vec![s2],
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        HarvestUnit {
            id: UnitId(2),
            stands: vec![s3],
            area: area_for(u64::from(CELL_CM2), &producer),
        },
        HarvestUnit {
            id: UnitId(3),
            stands: vec![s4a],
            area: area_for(4_000_000, &producer),
        },
        HarvestUnit {
            id: UnitId(4),
            stands: vec![s4b],
            area: area_for(5_000_000, &producer),
        },
    ];
    full.tables.unit_formation = (0..5u32)
        .map(|i| UnitFormation {
            unit: UnitId(i),
            source: Formation::SingleStand,
        })
        .collect();

    let rec = RecompiledTiles {
        base: *base.id(),
        producer,
        tiles: BTreeSet::from([tile]),
        replacement_tables: full.tables.clone(),
        replacement_transforms: None,
        terrain_subgrid_m: None,
    };
    let op = AmendOp::SplitStand {
        stand: s4,
        by: src_split(),
    };
    (op, rec, full)
}
