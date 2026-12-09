//! `BD-127` integration & property test suite (§13.4–§13.5, `INV-LB-3`, `INV-LB-7`, `INV-LB-10`,
//! `FS-01`, `B3D-WP-04-10`, `-21`, `-23`, `-24`, `-27`, `-36`, `-39`, `-48`, `-68`, `-69`, `-73`,
//! `-99`, `-104`, `-106`, `-113`, `B3D-WP-15a-04`).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::ids::{
    CellId, Digest32, EvidenceRef, ExternalOpeningId, FootprintGranularity, FootprintRef,
    LandbaseId, SourceRef, StandId, TileId, UnitId,
};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::{ExitCode, REF_130, REF_136, REF_218};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, UnknownWhy};
use fforest_landbase::{
    Adjacency, AgentCode, AmendOp, AmendmentFaceMap, AreaGis, AreaRow, Counted, Coverage,
    CoverageAtom, CrsCode, DateSource, ExternalOpening, FaceId, FaceIncidence, FootprintRow,
    Formation, HarvestUnit, KindTag, Knownness, LandbaseArtifact, LandbaseManifest, LandbaseView,
    LocalMetricSpec, MVC0_OPENINGS_KNOWN_FROM_US, OpeningKind, OpeningRecord, Producer,
    ReclassifyCheck, SourceRole, StageReceipt, Tables, TileAtomGroup, TileSumRow, TopologyEdition,
    TopologyError, UNIT_SQUARE_METRE, UnitError, UnitFormation, UnitRef, UnknownCause, VerticalRef,
    adjacent_under, area_bound, counts, default_units, encode, filter_pre_horizon,
    footprint_atoms_digest, is_fragmented, is_inferred, load, opened_at_from, opening_components,
    reclassify_check, refuse_136, stand_footprints, topology_knownness_for_source,
    true_bearing_ddeg, validate_face_map, validate_opening_evidence, validate_refine_face_op,
    validate_units,
};

const FULL_CELL: u32 = 9_000_000;
const T_1984_US: i64 = 441_763_200_000_000;

fn sid(s: &str) -> StandId {
    StandId::new(s).expect("StandId")
}

fn cell(col: u16) -> CellId {
    CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col,
    }
}

fn area_gis(cm2: u64) -> AreaGis {
    let q = ExactQty::new(i128::from(cm2), 4, UNIT_SQUARE_METRE);
    let b = area_bound(&q, 100);
    AreaGis {
        area: q,
        bound: b,
        class: EvidenceClass::Derived,
    }
}

fn base_manifest(convergence: Vec<(TileId, i32)>) -> LandbaseManifest {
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
            slope_err_permille: 0,
        },
        cell_m: 30,
        tile_cells: 16,
        terrain_subgrid_m: None,
        convergence,
        inputs: Vec::new(),
        producer: Producer::FforestGeo {
            version: "0.1.0".to_owned(),
        },
        grid_origin_mm: [0, 0],
        transforms: Vec::new(),
        tolerances: [10, 5, 100, 250],
        horizon_start: ForestTime::from_micros(1_767_225_600_000_000),
    }
}

#[test]
fn units_are_stand_unions() {
    let s1 = sid("S1");
    let s2 = sid("S2");
    let s3 = sid("S3");
    let s4 = sid("S4");
    let all = vec![s1.clone(), s2.clone(), s3.clone(), s4.clone()];

    let defs = default_units(&[s4.clone(), s2.clone(), s1.clone(), s3.clone()]);
    assert_eq!(defs.len(), 4);
    let def_units: Vec<HarvestUnit> = defs
        .iter()
        .enumerate()
        .map(|(i, (st, _))| HarvestUnit {
            id: UnitId(i as u32),
            stands: st.clone(),
            area: area_gis(u64::from(FULL_CELL)),
        })
        .collect();
    let def_forms: Vec<UnitFormation> = defs
        .iter()
        .enumerate()
        .map(|(i, (_, f))| UnitFormation {
            unit: UnitId(i as u32),
            source: *f,
        })
        .collect();
    assert_eq!(def_units[0].stands, vec![s1.clone()]);
    assert_eq!(def_units[3].stands, vec![s4.clone()]);
    validate_units(&def_units, &def_forms, &all).unwrap();

    // Owner layer grouping {S2, S3} with shared atom counted once (18M + 4.5M = 22.5M cm²).
    let src = SourceRef(Digest32::derive("test/source", b"src-owner-1"));
    let owner_units = vec![
        HarvestUnit {
            id: UnitId(0),
            stands: vec![s1.clone()],
            area: area_gis(9_000_000),
        },
        HarvestUnit {
            id: UnitId(1),
            stands: vec![s2.clone(), s3.clone()],
            area: area_gis(22_500_000),
        },
        HarvestUnit {
            id: UnitId(2),
            stands: vec![s4.clone()],
            area: area_gis(9_000_000),
        },
    ];
    let owner_forms = vec![
        UnitFormation {
            unit: UnitId(0),
            source: Formation::SingleStand,
        },
        UnitFormation {
            unit: UnitId(1),
            source: Formation::OwnerLayer { source: src },
        },
        UnitFormation {
            unit: UnitId(2),
            source: Formation::SingleStand,
        },
    ];
    validate_units(&owner_units, &owner_forms, &all).unwrap();

    // Verify through sealed FMT-LB-1 load that shared atom counts once in HarvestUnit.area.
    let tile = TileId { y: 0, x: 0 };
    let mut tables = Tables::empty();
    tables.dict_stand = vec![
        vec![],
        vec![s1.clone()],
        vec![s2.clone()],
        vec![s2.clone(), s3.clone()],
        vec![s3.clone()],
        vec![s4.clone()],
    ];
    tables.atoms = vec![TileAtomGroup {
        tile,
        atoms: vec![
            CoverageAtom {
                cell: cell(0),
                idx: 0,
                slots: [1, 0, 0, 0, 0, 0],
                area_cm2: FULL_CELL,
            },
            CoverageAtom {
                cell: cell(1),
                idx: 0,
                slots: [2, 0, 0, 0, 0, 0],
                area_cm2: FULL_CELL,
            },
            CoverageAtom {
                cell: cell(2),
                idx: 0,
                slots: [3, 0, 0, 0, 0, 0],
                area_cm2: 4_500_000,
            },
            CoverageAtom {
                cell: cell(2),
                idx: 1,
                slots: [4, 0, 0, 0, 0, 0],
                area_cm2: 4_500_000,
            },
            CoverageAtom {
                cell: cell(3),
                idx: 0,
                slots: [4, 0, 0, 0, 0, 0],
                area_cm2: 4_500_000,
            },
            CoverageAtom {
                cell: cell(3),
                idx: 1,
                slots: [0, 0, 0, 0, 0, 0],
                area_cm2: 4_500_000,
            },
            CoverageAtom {
                cell: cell(4),
                idx: 0,
                slots: [5, 0, 0, 0, 0, 0],
                area_cm2: FULL_CELL,
            },
        ],
    }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: 45_000_000,
    }];
    tables.coverage = vec![
        Coverage {
            cell: cell(0),
            unit: UnitRef::Stand(s1.clone()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: cell(1),
            unit: UnitRef::Stand(s2.clone()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: cell(2),
            unit: UnitRef::Stand(s2.clone()),
            area_cm2: 4_500_000,
        },
        Coverage {
            cell: cell(2),
            unit: UnitRef::Stand(s3.clone()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: cell(3),
            unit: UnitRef::Stand(s3.clone()),
            area_cm2: 4_500_000,
        },
        Coverage {
            cell: cell(4),
            unit: UnitRef::Stand(s4.clone()),
            area_cm2: FULL_CELL,
        },
    ];
    tables.areas = vec![
        AreaRow {
            unit: UnitRef::Stand(s1.clone()),
            area: area_gis(9_000_000),
        },
        AreaRow {
            unit: UnitRef::Stand(s2.clone()),
            area: area_gis(13_500_000),
        },
        AreaRow {
            unit: UnitRef::Stand(s3.clone()),
            area: area_gis(13_500_000),
        },
        AreaRow {
            unit: UnitRef::Stand(s4.clone()),
            area: area_gis(9_000_000),
        },
    ];
    tables.harvest_units = owner_units.clone();
    tables.unit_formation = owner_forms.clone();
    let sealed = encode(&LandbaseArtifact {
        manifest: base_manifest(vec![(tile, 0)]),
        tables,
        amendment: None,
    })
    .unwrap();
    let lb = load(&sealed.bytes, &sealed.id).unwrap();
    assert_eq!(
        lb.harvest_unit(UnitId(1)),
        Known::Is(owner_units[1].clone())
    );

    // Planted multi-stand unit with SingleStand -> KernelFormedUnion.
    let mut bad_forms = owner_forms.clone();
    bad_forms[1].source = Formation::SingleStand;
    assert_eq!(
        validate_units(&owner_units, &bad_forms, &all),
        Err(UnitError::KernelFormedUnion { unit: UnitId(1) })
    );

    // MergeStands provenance passes.
    let mut merge_forms = owner_forms.clone();
    merge_forms[1].source = Formation::MergeStands {
        amendment: Digest32([0x99; 32]),
    };
    validate_units(&owner_units, &merge_forms, &all).unwrap();

    // S3 in two units -> DuplicateStandAssignment.
    let mut dup_units = owner_units.clone();
    dup_units[2].stands = vec![s3.clone(), s4.clone()];
    let mut dup_forms = owner_forms.clone();
    dup_forms[2].source = Formation::OwnerLayer { source: src };
    assert_eq!(
        validate_units(&dup_units, &dup_forms, &all),
        Err(UnitError::DuplicateStandAssignment { stand: s3.clone() })
    );

    // Missing stand -> MissingStand.
    assert_eq!(
        validate_units(&owner_units[..2], &owner_forms[..2], &all),
        Err(UnitError::MissingStand { stand: s4 })
    );

    // Empty stands -> EmptyStands.
    let mut empty_u = owner_units.clone();
    empty_u[0].stands.clear();
    assert_eq!(
        validate_units(&empty_u, &owner_forms, &all),
        Err(UnitError::EmptyStands { unit: UnitId(0) })
    );
}

#[test]
fn adjacency_corner_contact_and_gap_band() {
    let e1 = TopologyEdition::fs2_or_coast_assumed_v1();
    let e2 = TopologyEdition::fs2_bc_crown_assumed_v1();
    let cases = [
        ((30_000u64, false, 0u64), true, true),
        ((0, true, 0), true, true),
        ((0, false, 91_440), true, true),
        ((0, false, 91_441), false, true),
        ((0, false, 100_001), false, false),
    ];
    for ((sh, cc, gm), exp1, exp2) in cases {
        assert_eq!(adjacent_under(&e1, sh, cc, gm), exp1, "e1 ({sh},{cc},{gm})");
        assert_eq!(adjacent_under(&e2, sh, cc, gm), exp2, "e2 ({sh},{cc},{gm})");
    }
    let mut no_corner = e1;
    no_corner.corner_contact = false;
    assert!(!adjacent_under(&no_corner, 0, true, 0));
}

#[test]
fn adjacency_true_north_bearing() {
    let t00 = TileId { y: 0, x: 0 };
    let t01 = TileId { y: 0, x: 1 };
    let t55 = TileId { y: 5, x: 5 };
    let m = base_manifest(vec![(t00, 12_345), (t01, -25_000)]);
    assert_eq!(true_bearing_ddeg(900_000, &t00, &m), Ok(888));
    assert_eq!(true_bearing_ddeg(3_590_000, &t01, &m), Ok(15));
    assert_eq!(
        true_bearing_ddeg(0, &t55, &m),
        Err(TopologyError::NoConvergence { tile: t55 })
    );
    // Half-even tie check: 886_500 -> 886, 887_500 -> 888.
    let m0 = base_manifest(vec![(t00, 0)]);
    assert_eq!(true_bearing_ddeg(886_500, &t00, &m0), Ok(886));
    assert_eq!(true_bearing_ddeg(887_500, &t00, &m0), Ok(888));

    // Enclosed unit bearing_ddeg: None round-trips through encode/load (never sentinel 0).
    let s1 = sid("S1");
    let s2 = sid("S2");
    let mut tables = Tables::empty();
    tables.dict_stand = vec![vec![], vec![s1.clone()], vec![s2.clone()]];
    tables.atoms = vec![TileAtomGroup {
        tile: t00,
        atoms: vec![
            CoverageAtom {
                cell: cell(0),
                idx: 0,
                slots: [1, 0, 0, 0, 0, 0],
                area_cm2: FULL_CELL,
            },
            CoverageAtom {
                cell: cell(1),
                idx: 0,
                slots: [2, 0, 0, 0, 0, 0],
                area_cm2: FULL_CELL,
            },
        ],
    }];
    tables.tile_sums = vec![TileSumRow {
        tile: t00,
        area_cm2: 18_000_000,
    }];
    tables.coverage = vec![
        Coverage {
            cell: cell(0),
            unit: UnitRef::Stand(s1.clone()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: cell(1),
            unit: UnitRef::Stand(s2.clone()),
            area_cm2: FULL_CELL,
        },
    ];
    tables.areas = vec![
        AreaRow {
            unit: UnitRef::Stand(s1.clone()),
            area: area_gis(9_000_000),
        },
        AreaRow {
            unit: UnitRef::Stand(s2.clone()),
            area: area_gis(9_000_000),
        },
    ];
    tables.adjacency = vec![Adjacency {
        a: UnitRef::Stand(s1.clone()),
        b: UnitRef::Stand(s2.clone()),
        shared_edge_mm: 120_000,
        corner_contact: false,
        gap_mm: 0,
        bearing_ddeg: None,
    }];
    tables.knownness = vec![Knownness {
        unit: UnitRef::Stand(s1.clone()),
        terrain: Known::Is(()),
        openings: Known::Is(()),
        topology: Known::Is(()),
        openings_known_from: ForestTime::from_micros(T_1984_US),
    }];
    let sealed = encode(&LandbaseArtifact {
        manifest: m0,
        tables,
        amendment: None,
    })
    .unwrap();
    let lb = load(&sealed.bytes, &sealed.id).unwrap();
    let Known::Is(rows) = lb.known_adjacency(&UnitRef::Stand(s1)) else {
        panic!("expected known adjacency");
    };
    assert_eq!(rows[0].bearing_ddeg, None);
}

#[test]
fn fragmented_unit_flag() {
    assert!(!is_fragmented(120_000, 9_000_000, 50)); // square = 16
    assert!(!is_fragmented(300_000, 36_000_000, 50)); // 1x4 = 25
    assert!(is_fragmented(1_260_000, 180_000_000, 50)); // 1x20 = 88.2
    assert!(!is_fragmented(300_000, 18_000_000, 50)); // exact 50 -> false
    assert!(is_fragmented(300_000, 17_999_999, 50)); // strictly above -> true
}

#[test]
fn opening_record_has_evidence() {
    let tile = TileId { y: 0, x: 0 };
    let s1 = sid("S1");
    let c0 = cell(0);
    let fp = FootprintRow::exact(vec![(c0, 0)], vec![FaceId::new(c0, 0).unwrap()]);
    let good_ev = Digest32([0x44; 32]);
    let bad_ev = Digest32([0x55; 32]);

    let build = |ev: Digest32, include_stage8: bool| {
        let mut tables = Tables::empty();
        tables.dict_stand = vec![vec![], vec![s1.clone()]];
        tables.atoms = vec![TileAtomGroup {
            tile,
            atoms: vec![CoverageAtom {
                cell: c0,
                idx: 0,
                slots: [1, 0, 0, 0, 0, 0],
                area_cm2: FULL_CELL,
            }],
        }];
        tables.tile_sums = vec![TileSumRow {
            tile,
            area_cm2: u64::from(FULL_CELL),
        }];
        tables.coverage = vec![Coverage {
            cell: c0,
            unit: UnitRef::Stand(s1.clone()),
            area_cm2: FULL_CELL,
        }];
        tables.areas = vec![AreaRow {
            unit: UnitRef::Stand(s1.clone()),
            area: area_gis(u64::from(FULL_CELL)),
        }];
        tables.footprints = vec![fp.clone()];
        tables.openings = vec![OpeningRecord {
            unit: UnitRef::Stand(s1.clone()),
            footprint: fp.to_ref(LandbaseId(Digest32([0; 32]))),
            opened_at: Known::Is(opened_at_from(DateSource::LcmsYear(2010))),
            kind: OpeningKind::VerifiedClearcut,
            evidence: EvidenceRef { digest: ev },
        }];
        if include_stage8 {
            tables.receipts = vec![StageReceipt {
                stage: 8,
                name: "openings".to_owned(),
                inputs: vec![good_ev],
                outputs: vec![],
                counts: vec![],
                tolerances: [10, 5, 100, 250],
            }];
        }
        LandbaseArtifact {
            manifest: base_manifest(vec![(tile, 0)]),
            tables,
            amendment: None,
        }
    };

    let ok_art = build(good_ev, true);
    validate_opening_evidence(&ok_art.tables.openings, &ok_art.tables.receipts).unwrap();
    let sealed_ok = encode(&ok_art).unwrap();
    assert!(load(&sealed_ok.bytes, &sealed_ok.id).is_ok());

    let bad_art = build(bad_ev, true);
    assert_eq!(
        validate_opening_evidence(&bad_art.tables.openings, &bad_art.tables.receipts),
        Err(TopologyError::MissingOpeningEvidence {
            unit: UnitRef::Stand(s1.clone()),
            digest: bad_ev,
        })
    );
    let sealed_bad = encode(&bad_art).unwrap();
    let err = load(&sealed_bad.bytes, &sealed_bad.id).expect_err("missing stage-8 evidence");
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit(), ExitCode(8));

    let no_s8 = build(good_ev, false);
    assert_eq!(
        validate_opening_evidence(&no_s8.tables.openings, &no_s8.tables.receipts),
        Err(TopologyError::MissingStage8Receipt)
    );
}

#[test]
fn opening_kind_typed() {
    let all = vec![
        OpeningKind::VerifiedClearcut,
        OpeningKind::VerifiedPartialCut,
        OpeningKind::VerifiedSalvage,
        OpeningKind::NaturalDisturbance {
            agent: AgentCode("fire".to_owned()),
        },
        OpeningKind::LcmsFastLossInferred,
        OpeningKind::LandfireDisturbanceInferred,
    ];
    let tile = TileId { y: 0, x: 0 };
    let s1 = sid("S1");
    let c0 = cell(0);
    let fp = FootprintRow::exact(vec![(c0, 0)], vec![FaceId::new(c0, 0).unwrap()]);
    let mut tables = Tables::empty();
    tables.dict_stand = vec![vec![], vec![s1.clone()]];
    tables.atoms = vec![TileAtomGroup {
        tile,
        atoms: vec![CoverageAtom {
            cell: c0,
            idx: 0,
            slots: [1, 0, 0, 0, 0, 0],
            area_cm2: FULL_CELL,
        }],
    }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: u64::from(FULL_CELL),
    }];
    tables.coverage = vec![Coverage {
        cell: c0,
        unit: UnitRef::Stand(s1.clone()),
        area_cm2: FULL_CELL,
    }];
    tables.areas = vec![AreaRow {
        unit: UnitRef::Stand(s1.clone()),
        area: area_gis(u64::from(FULL_CELL)),
    }];
    tables.footprints = vec![fp.clone()];
    let mut inputs = Vec::new();
    for (i, kind) in all.iter().enumerate() {
        let d = Digest32([i as u8 + 1; 32]);
        inputs.push(d);
        tables.openings.push(OpeningRecord {
            unit: UnitRef::Stand(s1.clone()),
            footprint: fp.to_ref(LandbaseId(Digest32([0; 32]))),
            opened_at: Known::Unknown(UnknownWhy::Unrecorded),
            kind: kind.clone(),
            evidence: EvidenceRef { digest: d },
        });
    }
    tables.receipts = vec![StageReceipt {
        stage: 8,
        name: "openings".to_owned(),
        inputs,
        outputs: vec![],
        counts: vec![],
        tolerances: [10, 5, 100, 250],
    }];
    let sealed = encode(&LandbaseArtifact {
        manifest: base_manifest(vec![(tile, 0)]),
        tables,
        amendment: None,
    })
    .unwrap();
    let lb = load(&sealed.bytes, &sealed.id).unwrap();
    let got: Vec<OpeningKind> = lb.tables().openings.iter().map(|r| r.kind.clone()).collect();
    assert_eq!(got, all);
    assert_ne!(OpeningKind::VerifiedClearcut, OpeningKind::LcmsFastLossInferred);
    let inferred_flags: Vec<bool> = all.iter().map(is_inferred).collect();
    assert_eq!(inferred_flags, vec![false, false, false, false, true, true]);
}

#[test]
fn inferred_opening_never_promoted() {
    assert_eq!(
        reclassify_check(&OpeningKind::VerifiedClearcut, Some(SourceRole::OpeningLcms)),
        ReclassifyCheck::NeedsOwnerEvidence
    );
    assert_eq!(
        reclassify_check(&OpeningKind::VerifiedSalvage, None),
        ReclassifyCheck::NeedsOwnerEvidence
    );
    assert_eq!(
        reclassify_check(
            &OpeningKind::NaturalDisturbance {
                agent: AgentCode("wind".to_owned()),
            },
            Some(SourceRole::OpeningLandfire),
        ),
        ReclassifyCheck::NeedsOwnerEvidence
    );
    assert_eq!(
        reclassify_check(&OpeningKind::VerifiedClearcut, Some(SourceRole::OpeningOwner)),
        ReclassifyCheck::Allowed
    );
    assert_eq!(
        reclassify_check(
            &OpeningKind::VerifiedClearcut,
            Some(SourceRole::OpeningHarvestNotice),
        ),
        ReclassifyCheck::Allowed
    );
    assert_eq!(
        reclassify_check(&OpeningKind::LcmsFastLossInferred, None),
        ReclassifyCheck::InferredTarget
    );
    assert_eq!(
        reclassify_check(
            &OpeningKind::LandfireDisturbanceInferred,
            Some(SourceRole::OpeningOwner),
        ),
        ReclassifyCheck::InferredTarget
    );
}

#[test]
fn inferred_opening_blocks_under_harvest_only_edition() {
    let e_or = TopologyEdition::fs2_or_coast_assumed_v1();
    let e_bc = TopologyEdition::fs2_bc_crown_assumed_v1();
    let e_wedge = TopologyEdition::wedge_txla_assumed_v1();
    let e_undeclared = TopologyEdition {
        counted: None,
        ..e_or.clone()
    };

    assert_eq!(counts(&e_or, &OpeningKind::LcmsFastLossInferred), Counted::Indeterminate);
    assert_eq!(
        counts(&e_or, &OpeningKind::LandfireDisturbanceInferred),
        Counted::Indeterminate
    );
    assert_eq!(counts(&e_or, &OpeningKind::VerifiedClearcut), Counted::Counted);
    assert_eq!(counts(&e_or, &OpeningKind::VerifiedPartialCut), Counted::NotCounted);
    assert_eq!(
        counts(&e_undeclared, &OpeningKind::LcmsFastLossInferred),
        Counted::Counted
    );

    assert_eq!(counts(&e_bc, &OpeningKind::LcmsFastLossInferred), Counted::Indeterminate);
    assert_eq!(
        counts(&e_bc, &OpeningKind::LandfireDisturbanceInferred),
        Counted::Indeterminate
    );
    assert_eq!(
        counts(&e_wedge, &OpeningKind::LcmsFastLossInferred),
        Counted::Indeterminate
    );
    assert_eq!(
        counts(&e_wedge, &OpeningKind::LandfireDisturbanceInferred),
        Counted::Indeterminate
    );

    let e_all4 = TopologyEdition {
        counted: Some(KindTag::ALL_CAUSE.to_vec()),
        ..e_or.clone()
    };
    assert_eq!(counts(&e_all4, &OpeningKind::LcmsFastLossInferred), Counted::Counted);

    let e_lcms_only = TopologyEdition {
        counted: Some(vec![KindTag::LcmsFastLossInferred]),
        ..e_or.clone()
    };
    assert_eq!(
        counts(&e_lcms_only, &OpeningKind::LcmsFastLossInferred),
        Counted::Counted
    );
    assert_eq!(
        counts(&e_lcms_only, &OpeningKind::VerifiedClearcut),
        Counted::NotCounted
    );
    assert_eq!(
        counts(&e_lcms_only, &OpeningKind::LandfireDisturbanceInferred),
        Counted::NotCounted
    );

    let e_lf_salv = TopologyEdition {
        counted: Some(vec![
            KindTag::LandfireDisturbanceInferred,
            KindTag::VerifiedSalvage,
        ]),
        ..e_or
    };
    assert_eq!(
        counts(&e_lf_salv, &OpeningKind::LandfireDisturbanceInferred),
        Counted::Counted
    );
    assert_eq!(
        counts(&e_lf_salv, &OpeningKind::LcmsFastLossInferred),
        Counted::Indeterminate
    );

    // Wiring to BD-123 refuse_136(.., InferredUnderHarvestOnly)
    let tile = TileId { y: 0, x: 0 };
    let s1 = sid("S1");
    let mut tables = Tables::empty();
    tables.dict_stand = vec![vec![], vec![s1.clone()]];
    tables.atoms = vec![TileAtomGroup {
        tile,
        atoms: vec![CoverageAtom {
            cell: cell(0),
            idx: 0,
            slots: [1, 0, 0, 0, 0, 0],
            area_cm2: FULL_CELL,
        }],
    }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: u64::from(FULL_CELL),
    }];
    tables.coverage = vec![Coverage {
        cell: cell(0),
        unit: UnitRef::Stand(s1.clone()),
        area_cm2: FULL_CELL,
    }];
    tables.areas = vec![AreaRow {
        unit: UnitRef::Stand(s1.clone()),
        area: area_gis(u64::from(FULL_CELL)),
    }];
    let sealed = encode(&LandbaseArtifact {
        manifest: base_manifest(vec![(tile, 0)]),
        tables,
        amendment: None,
    })
    .unwrap();
    let lb = load(&sealed.bytes, &sealed.id).unwrap();
    let r = refuse_136(&lb, &UnitRef::Stand(s1), UnknownCause::InferredUnderHarvestOnly);
    assert_eq!(r.code(), REF_136);
    assert_eq!(r.exit(), ExitCode(3));
    assert!(r.fix_cmd().is_none());
    assert_eq!(
        r.fix_hint(),
        "supply owner cut records as ops in an FMT-LBAMEND-1 file, or accept the block"
    );
}

#[test]
fn external_opening_has_no_owner_field() {
    let ext = ExternalOpening {
        id: ExternalOpeningId::new("EXT-000001").unwrap(),
        footprint: FootprintRef {
            landbase: LandbaseId(Digest32([0; 32])),
            atoms: Digest32([1; 32]),
            granularity: FootprintGranularity::ExactFaces {
                faces: Digest32([2; 32]),
            },
        },
        area: ExactQty::new(4_500_000, 4, UNIT_SQUARE_METRE),
        opened_at: Known::Unknown(UnknownWhy::Unrecorded),
        kind: OpeningKind::LcmsFastLossInferred,
    };
    let ExternalOpening {
        id,
        footprint: _,
        area,
        opened_at: _,
        kind: _,
    } = ext;
    assert_eq!(id.as_str(), "EXT-000001");
    assert_eq!(area.scale, 4);
    assert_eq!(area.mantissa, 4_500_000);
}

#[test]
fn footprint_lists_distinct_faces() {
    let c0 = cell(0);
    let f1 = FaceId::new(c0, 1).unwrap();
    let f3 = FaceId::new(c0, 3).unwrap();
    assert_ne!(f1, f3);
    let row = FootprintRow::exact(vec![(c0, 1), (c0, 3)], vec![f1, f3]);
    assert_eq!(row.face_ids, vec![f1, f3]);
    assert_eq!(row.atom_keys, vec![(c0, 1), (c0, 3)]);
}

#[test]
fn face_incidence_active_connectivity() {
    let e1 = TopologyEdition::fs2_or_coast_assumed_v1();
    let f1 = FaceId::new(cell(0), 0).unwrap();
    let f2 = FaceId::new(cell(1), 0).unwrap();
    let f3 = FaceId::new(cell(5), 0).unwrap();
    let ret_inc = vec![
        FaceIncidence {
            a: f1,
            b: f2,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: None,
            edition: e1.id.clone(),
        },
        FaceIncidence {
            a: f2,
            b: f3,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: None,
            edition: e1.id.clone(),
        },
        FaceIncidence {
            a: f1,
            b: f3,
            shared_edge_mm: 0,
            corner_contact: false,
            gap_mm: 120_000,
            bearing_ddeg: None,
            edition: e1.id.clone(),
        },
    ];
    let ret_active: BTreeSet<FaceId> = [f1, f3].into_iter().collect();
    let ret_areas = BTreeMap::from([(f1, 2_000_000u64), (f2, 9_000_000), (f3, 3_000_000)]);
    let ret_comps = opening_components(&ret_active, &ret_inc, &e1, &|f| ret_areas[&f]);
    assert_eq!(ret_comps.len(), 2);
    assert_eq!(ret_comps[0].1, 2_000_000);
    assert_eq!(ret_comps[1].1, 3_000_000);
    // Whole-stand foil merges all of S1 into 1 component -> fails.
    assert_ne!(1usize, ret_comps.len());

    // Narrow connector.
    let f4 = FaceId::new(cell(2), 0).unwrap();
    let f5 = FaceId::new(cell(1), 0).unwrap();
    let nc_inc = vec![
        FaceIncidence {
            a: f1,
            b: f5,
            shared_edge_mm: 5_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: None,
            edition: e1.id.clone(),
        },
        FaceIncidence {
            a: f5,
            b: f4,
            shared_edge_mm: 5_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: None,
            edition: e1.id.clone(),
        },
    ];
    let nc_active: BTreeSet<FaceId> = [f1, f4, f5].into_iter().collect();
    let nc_areas = BTreeMap::from([(f1, 4_000_000u64), (f4, 5_000_000), (f5, 150_000)]);
    let nc_comps = opening_components(&nc_active, &nc_inc, &e1, &|f| nc_areas[&f]);
    assert_eq!(nc_comps.len(), 1);
    assert_eq!(nc_comps[0].1, 9_150_000);
    // Whole-stand foil returns 27,000,000 -> fails.
    assert_ne!(27_000_000u64, nc_comps[0].1);

    // Corner only.
    let g1 = FaceId::new(cell(0), 0).unwrap();
    let g2 = FaceId::new(cell(1), 1).unwrap();
    let corner_inc = vec![FaceIncidence {
        a: g1,
        b: g2,
        shared_edge_mm: 0,
        corner_contact: true,
        gap_mm: 0,
        bearing_ddeg: None,
        edition: e1.id.clone(),
    }];
    let ga: BTreeSet<FaceId> = [g1, g2].into_iter().collect();
    assert_eq!(opening_components(&ga, &corner_inc, &e1, &|_| 1_000_000).len(), 1);
    let mut e_nocorner = e1;
    e_nocorner.corner_contact = false;
    assert_eq!(
        opening_components(&ga, &corner_inc, &e_nocorner, &|_| 1_000_000).len(),
        2
    );
}

#[test]
fn opened_at_known_on_both_dtos() {
    let tile = TileId { y: 0, x: 0 };
    let s1 = sid("S1");
    let ext1 = ExternalOpeningId::new("EXT-000001").unwrap();
    let ext2 = ExternalOpeningId::new("EXT-000002").unwrap();
    let c0 = cell(0);
    let fp = FootprintRow::exact(vec![(c0, 0)], vec![FaceId::new(c0, 0).unwrap()]);
    let t_2011 = opened_at_from(DateSource::LcmsYear(2010));
    let ev1 = Digest32([0x01; 32]);
    let ev2 = Digest32([0x02; 32]);
    let mut tables = Tables::empty();
    tables.dict_stand = vec![vec![], vec![s1.clone()]];
    tables.dict_external_opening = vec![vec![], vec![ext1.clone(), ext2.clone()]];
    tables.atoms = vec![TileAtomGroup {
        tile,
        atoms: vec![CoverageAtom {
            cell: c0,
            idx: 0,
            slots: [1, 0, 0, 0, 0, 1],
            area_cm2: FULL_CELL,
        }],
    }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: u64::from(FULL_CELL),
    }];
    tables.coverage = vec![
        Coverage {
            cell: c0,
            unit: UnitRef::Stand(s1.clone()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: c0,
            unit: UnitRef::ExternalOpening(ext1.clone()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: c0,
            unit: UnitRef::ExternalOpening(ext2.clone()),
            area_cm2: FULL_CELL,
        },
    ];
    tables.areas = vec![AreaRow {
        unit: UnitRef::Stand(s1.clone()),
        area: area_gis(u64::from(FULL_CELL)),
    }];
    tables.footprints = vec![fp.clone()];
    tables.openings = vec![
        OpeningRecord {
            unit: UnitRef::Stand(s1.clone()),
            footprint: fp.to_ref(LandbaseId(Digest32([0; 32]))),
            opened_at: Known::Is(t_2011),
            kind: OpeningKind::VerifiedClearcut,
            evidence: EvidenceRef { digest: ev1 },
        },
        OpeningRecord {
            unit: UnitRef::Stand(s1),
            footprint: fp.to_ref(LandbaseId(Digest32([0; 32]))),
            opened_at: Known::Unknown(UnknownWhy::Unrecorded),
            kind: OpeningKind::LcmsFastLossInferred,
            evidence: EvidenceRef { digest: ev2 },
        },
    ];
    tables.external_openings = vec![
        ExternalOpening {
            id: ext1,
            footprint: fp.to_ref(LandbaseId(Digest32([0; 32]))),
            area: ExactQty::new(4_500_000, 4, UNIT_SQUARE_METRE),
            opened_at: Known::Is(t_2011),
            kind: OpeningKind::VerifiedClearcut,
        },
        ExternalOpening {
            id: ext2,
            footprint: fp.to_ref(LandbaseId(Digest32([0; 32]))),
            area: ExactQty::new(4_500_000, 4, UNIT_SQUARE_METRE),
            opened_at: Known::Unknown(UnknownWhy::Unrecorded),
            kind: OpeningKind::LcmsFastLossInferred,
        },
    ];
    tables.receipts = vec![StageReceipt {
        stage: 8,
        name: "openings".to_owned(),
        inputs: vec![ev1, ev2],
        outputs: vec![],
        counts: vec![],
        tolerances: [10, 5, 100, 250],
    }];
    let sealed = encode(&LandbaseArtifact {
        manifest: base_manifest(vec![(tile, 0)]),
        tables,
        amendment: None,
    })
    .unwrap();
    let lb = load(&sealed.bytes, &sealed.id).unwrap();
    assert_eq!(lb.tables().openings[0].opened_at, Known::Is(t_2011));
    assert_eq!(
        lb.tables().openings[1].opened_at,
        Known::Unknown(UnknownWhy::Unrecorded)
    );
    assert_eq!(
        lb.require_opened_at(&lb.tables().openings[1])
            .unwrap_err()
            .code(),
        REF_136
    );
    assert_eq!(lb.tables().external_openings[0].area.mantissa, 4_500_000);
    assert_eq!(lb.tables().external_openings[0].area.scale, 4);
    assert_eq!(
        lb.tables().external_openings[1].opened_at,
        Known::Unknown(UnknownWhy::Unrecorded)
    );
}

#[test]
fn opened_at_end_of_period() {
    assert_eq!(
        opened_at_from(DateSource::LcmsYear(2010)).as_micros(),
        1_293_840_000_000_000
    );
    assert_eq!(
        opened_at_from(DateSource::LandfireFiscalYear(2010)).as_micros(),
        1_285_891_200_000_000
    );
    assert_eq!(
        opened_at_from(DateSource::OwnerDate {
            year: 2010,
            month: 6,
            day: 1,
        })
        .as_micros(),
        1_275_350_400_000_000
    );

    let horizon = opened_at_from(DateSource::OwnerDate {
        year: 2026,
        month: 1,
        day: 1,
    });
    let mk = |at: Known<ForestTime>| OpeningRecord {
        unit: UnitRef::Stand(sid("S1")),
        footprint: FootprintRef {
            landbase: LandbaseId(Digest32([0; 32])),
            atoms: Digest32([1; 32]),
            granularity: FootprintGranularity::ExactFaces {
                faces: Digest32([2; 32]),
            },
        },
        opened_at: at,
        kind: OpeningKind::VerifiedClearcut,
        evidence: EvidenceRef {
            digest: Digest32([3; 32]),
        },
    };
    let (kept, excluded) = filter_pre_horizon(
        vec![
            mk(Known::Is(opened_at_from(DateSource::LcmsYear(2010)))),
            mk(Known::Is(horizon)),
            mk(Known::Unknown(UnknownWhy::Unrecorded)),
        ],
        horizon,
    );
    assert_eq!(kept.len(), 2);
    assert_eq!(excluded, 1);
}

#[test]
fn knownness_tags_from_topology_rules() {
    assert_eq!(topology_knownness_for_source(true, None, None), Known::Is(()));
    assert_eq!(
        topology_knownness_for_source(false, Some(1_000), Some(5_000)),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(
        topology_knownness_for_source(true, Some(5_000), Some(5_000)),
        Known::Is(())
    );
    assert_eq!(
        topology_knownness_for_source(true, Some(10_000), Some(5_000)),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(
        topology_knownness_for_source(true, None, Some(5_000)),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(
        opened_at_from(DateSource::LcmsYear(1984)).as_micros(),
        MVC0_OPENINGS_KNOWN_FROM_US
    );
    assert_eq!(
        opened_at_from(DateSource::OwnerDate {
            year: 1970,
            month: 6,
            day: 1,
        }),
        ForestTime::from_micros(13_046_400_000_000)
    );
}

#[test]
fn stand_footprints_rows_per_stand() {
    let s1 = sid("S1");
    let s2 = sid("S2");
    let dict = vec![vec![], vec![s1.clone()], vec![s2.clone()]];
    let atoms = vec![
        CoverageAtom {
            cell: cell(0),
            idx: 0,
            slots: [1, 0, 0, 0, 0, 0],
            area_cm2: 4_000_000,
        },
        CoverageAtom {
            cell: cell(0),
            idx: 1,
            slots: [2, 0, 0, 0, 0, 0],
            area_cm2: 5_000_000,
        },
    ];
    let rows = stand_footprints(&atoms, &dict);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, s1);
    assert_eq!(rows[0].1.atoms, footprint_atoms_digest(&[(cell(0), 0)]));
    assert!(matches!(
        rows[0].1.granularity,
        FootprintGranularity::ExactFaces { .. }
    ));
    assert_eq!(rows[1].0, s2);
    assert_eq!(rows[1].1.atoms, footprint_atoms_digest(&[(cell(0), 1)]));
}

#[test]
fn wedge_edition_values() {
    let raw = br#"
[[edition]]
id = "wedge-txla-assumed-v1"
gap_mm = 91_440
corner_contact = true
counted = ["VerifiedClearcut", "VerifiedSalvage"]
fragmented_bound = 50
"#;
    let parsed = TopologyEdition::parse_toml_row(raw).unwrap();
    assert_eq!(parsed, TopologyEdition::wedge_txla_assumed_v1());
    assert_eq!(parsed.cable_subgrid_m, None);

    let with_subgrid = br#"
[[edition]]
id = "fs2-or-coast-assumed-v1"
gap_mm = 91440
corner_contact = true
counted = ["VerifiedClearcut", "VerifiedSalvage"]
fragmented_bound = 50
cable_subgrid_m = 10
"#;
    let parsed_sg = TopologyEdition::parse_toml_row(with_subgrid).unwrap();
    assert_eq!(parsed_sg.cable_subgrid_m, Some(10));

    let with_max_opening = br#"
[[edition]]
id = "wedge-txla-assumed-v1"
gap_mm = 91440
corner_contact = true
counted = ["VerifiedClearcut", "VerifiedSalvage"]
fragmented_bound = 50
limit_ac = 120
"#;
    let err = TopologyEdition::parse_toml_row(with_max_opening).unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit(), ExitCode(8));
}

#[test]
fn refine_face_map_conserves_area() {
    let f3 = FaceId::new(cell(5), 0).unwrap();
    let f3a = FaceId::new(cell(5), 1).unwrap();
    let f3b = FaceId::new(cell(5), 2).unwrap();
    let other_cell = FaceId::new(cell(6), 1).unwrap();
    let f2 = FaceId::new(cell(1), 0).unwrap();

    let ok_map = AmendmentFaceMap {
        parent: f3,
        children: vec![f3a, f3b],
    };
    let areas = BTreeMap::from([(f3a, 1_200_000u64), (f3b, 1_800_000), (other_cell, 1_800_000)]);
    validate_face_map(&ok_map, 3_000_000, &|f| areas[&f]).unwrap();

    assert!(matches!(
        validate_face_map(&ok_map, 3_000_000, &|f| if f == f3a { 1_199_999 } else { 1_800_000 }),
        Err(TopologyError::AreaMismatch { .. })
    ));
    assert!(matches!(
        validate_face_map(
            &AmendmentFaceMap {
                parent: f3,
                children: vec![f3a],
            },
            1_200_000,
            &|f| areas[&f],
        ),
        Err(TopologyError::TooFewChildren { .. })
    ));
    assert!(matches!(
        validate_face_map(
            &AmendmentFaceMap {
                parent: f3,
                children: vec![f3, f3a],
            },
            3_000_000,
            &|_| 1_500_000,
        ),
        Err(TopologyError::ChildEqualsParent { .. })
    ));
    assert!(matches!(
        validate_face_map(
            &AmendmentFaceMap {
                parent: f3,
                children: vec![f3a, other_cell],
            },
            3_000_000,
            &|f| areas[&f],
        ),
        Err(TopologyError::ChildWrongCell { .. })
    ));
    let bad_op = AmendOp::RefineFace {
        face: f2,
        by: SourceRef(Digest32([0xAA; 32])),
        map: ok_map,
    };
    assert_eq!(
        validate_refine_face_op(&bad_op, 3_000_000, &|f| areas[&f]),
        Err(TopologyError::RefineParentMismatch {
            op_face: f2,
            map_parent: f3,
        })
    );
}

#[test]
fn components_metamorphic() {
    let e = TopologyEdition::fs2_or_coast_assumed_v1();
    for case in 0..1_000u32 {
        let head = philox4x32_10([case, 0, 0, 0], [0xBD12_7001, 0x1111_2222]);
        let n = 2 + (head[0] % 59) as usize;
        let faces: Vec<FaceId> = (0..n)
            .map(|i| FaceId::new(cell(i as u16), 0).unwrap())
            .collect();
        let mut areas = BTreeMap::new();
        let mut active = BTreeSet::new();
        for (i, &f) in faces.iter().enumerate() {
            let r = philox4x32_10([case, i as u32 + 1, 0, 0], [0xBD12_7001, 0x1111_2222]);
            areas.insert(f, 2 + u64::from(r[0] % 1_000_000));
            if (r[1] & 1) == 0 {
                active.insert(f);
            }
        }
        let m = (head[1] % (n as u32 * 2)) as usize;
        let mut incs = Vec::with_capacity(m);
        for j in 0..m {
            let r = philox4x32_10([case, 100 + j as u32, 0, 0], [0xBD12_7001, 0x1111_2222]);
            let ia = (r[0] as usize) % n;
            let ib = (r[1] as usize) % n;
            if ia == ib {
                continue;
            }
            let (a, b) = if ia < ib {
                (faces[ia], faces[ib])
            } else {
                (faces[ib], faces[ia])
            };
            let mode = r[2] % 3;
            let (sh, cc, gm) = match mode {
                0 => (10_000, false, 0),
                1 => (0, true, 0),
                _ => (0, false, u64::from(r[3] % 200_000)),
            };
            incs.push(FaceIncidence {
                a,
                b,
                shared_edge_mm: sh,
                corner_contact: cc,
                gap_mm: gm,
                bearing_ddeg: None,
                edition: e.id.clone(),
            });
        }
        let base = opening_components(&active, &incs, &e, &|f| areas[&f]);

        // 1. Reverse incidence row order leaves components unchanged.
        let mut rev_incs = incs.clone();
        rev_incs.reverse();
        assert_eq!(opening_components(&active, &rev_incs, &e, &|f| areas[&f]), base);

        // 2. Adding an inactive face linked to every face changes nothing.
        let extra = FaceId::new(cell(200), 0).unwrap();
        let mut with_inactive = incs.clone();
        with_inactive.push(FaceIncidence {
            a: faces[0],
            b: extra,
            shared_edge_mm: 30_000,
            corner_contact: false,
            gap_mm: 0,
            bearing_ddeg: None,
            edition: e.id.clone(),
        });
        assert_eq!(
            opening_components(&active, &with_inactive, &e, &|f| areas.get(&f).copied().unwrap_or(999)),
            base
        );

        // 3. Splitting an active face into two shared-edge active children preserves count & total area.
        if let Some(&target) = active.iter().next() {
            let (tc, _) = target.key();
            let c1 = FaceId::new(tc, 1).unwrap();
            let c2 = FaceId::new(tc, 2).unwrap();
            let ta = areas[&target];
            let a1 = ta / 2;
            let a2 = ta - a1;
            let mut split_active = active.clone();
            split_active.remove(&target);
            split_active.insert(c1);
            split_active.insert(c2);
            let mut split_areas = areas.clone();
            split_areas.insert(c1, a1);
            split_areas.insert(c2, a2);
            let mut split_incs = Vec::with_capacity(incs.len() + 1);
            for mut inc in incs.clone() {
                if inc.a == target {
                    inc.a = c1;
                }
                if inc.b == target {
                    inc.b = c1;
                }
                split_incs.push(inc);
            }
            split_incs.push(FaceIncidence {
                a: c1,
                b: c2,
                shared_edge_mm: 10_000,
                corner_contact: false,
                gap_mm: 0,
                bearing_ddeg: None,
                edition: e.id.clone(),
            });
            let split_res = opening_components(&split_active, &split_incs, &e, &|f| split_areas[&f]);
            assert_eq!(split_res.len(), base.len());
            let sum_base: u64 = base.iter().map(|(_, a)| *a).sum();
            let sum_split: u64 = split_res.iter().map(|(_, a)| *a).sum();
            assert_eq!(sum_split, sum_base);
        }

        // 4. Widening gap band never increases component count.
        let mut wider = e.clone();
        wider.gap_mm += 50_000;
        let wide_res = opening_components(&active, &incs, &wider, &|f| areas[&f]);
        assert!(wide_res.len() <= base.len());
    }
}

#[test]
fn units_partition() {
    let src = SourceRef(Digest32([0x77; 32]));
    for case in 0..1_000u32 {
        let head = philox4x32_10([case, 0, 0, 0], [0xBD12_7002, 0x9999_AAAA]);
        let n = 1 + (head[0] % 12) as usize;
        let all: Vec<StandId> = (0..n).map(|i| sid(&format!("S{i:02}"))).collect();
        let groups_k = 1 + (head[1] % n as u32) as usize;
        let mut buckets = vec![Vec::<StandId>::new(); groups_k];
        for (i, s) in all.iter().enumerate() {
            let r = philox4x32_10([case, i as u32 + 1, 0, 0], [0xBD12_7002, 0x9999_AAAA]);
            buckets[(r[0] as usize) % groups_k].push(s.clone());
        }
        let mut non_empty: Vec<Vec<StandId>> =
            buckets.into_iter().filter(|b| !b.is_empty()).collect();
        for b in &mut non_empty {
            b.sort_by(|a, c| a.as_str().as_bytes().cmp(c.as_str().as_bytes()));
        }
        non_empty.sort_by(|a, c| {
            a.iter()
                .map(|x| x.as_str().as_bytes())
                .cmp(c.iter().map(|x| x.as_str().as_bytes()))
        });
        let stand_area = 9_000_000u64;
        let units: Vec<HarvestUnit> = non_empty
            .iter()
            .enumerate()
            .map(|(i, st)| HarvestUnit {
                id: UnitId(i as u32),
                stands: st.clone(),
                area: area_gis(st.len() as u64 * stand_area),
            })
            .collect();
        let forms: Vec<UnitFormation> = units
            .iter()
            .map(|u| UnitFormation {
                unit: u.id,
                source: if u.stands.len() == 1 {
                    Formation::SingleStand
                } else {
                    Formation::OwnerLayer { source: src }
                },
            })
            .collect();
        validate_units(&units, &forms, &all).unwrap();
        let seen: BTreeSet<&str> = units
            .iter()
            .flat_map(|u| u.stands.iter().map(StandId::as_str))
            .collect();
        assert_eq!(seen.len(), n);
        let total_cm2: i128 = units.iter().map(|u| u.area.area.mantissa).sum();
        assert_eq!(total_cm2, n as i128 * i128::from(stand_area));
    }
}
