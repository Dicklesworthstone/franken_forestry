use std::array;

use fforest_core::ids::{CellId, SmzId, StandId, TileId};
use fforest_core::units::{Known, UnknownWhy};
use fforest_landbase::{
    CellCoverage, CoverageAtom, CoverageDictionaries, CoverageError, CoverageIndex, FaceId,
    TileAtoms, UnitRef,
};

const WEST: TileId = TileId { y: -3, x: 5 };
const EAST: TileId = TileId { y: -3, x: 6 };
const CELL: u32 = 9_000_000;

fn stand(id: &str) -> UnitRef {
    UnitRef::Stand(StandId::new(id).unwrap())
}

fn smz(id: &str) -> UnitRef {
    UnitRef::Smz(SmzId::new(id).unwrap())
}

fn layers() -> [Vec<Vec<UnitRef>>; 6] {
    let mut layers = array::from_fn(|_| vec![vec![]]);
    layers[0].extend([vec![stand("S1")], vec![stand("S2")]]);
    layers[2].extend([vec![smz("A")], vec![smz("A"), smz("B")], vec![smz("B")]]);
    layers
}

fn atom(
    tile: TileId,
    col: u16,
    idx: u16,
    stand_slot: u32,
    smz_slot: u32,
    area_cm2: u32,
) -> CoverageAtom {
    CoverageAtom {
        cell: CellId { tile, row: 0, col },
        idx,
        slots: [stand_slot, 0, smz_slot, 0, 0, 0],
        area_cm2,
    }
}

fn table(atoms: &[CoverageAtom]) -> Vec<u8> {
    let mut bytes = vec![1, 0];
    bytes.extend_from_slice(&(atoms.len() as u32).to_le_bytes());
    for atom in atoms {
        bytes.extend_from_slice(&atom.encode_row().unwrap());
    }
    bytes
}

fn input(tile: TileId, bytes: &[u8], cm2: u64) -> TileAtoms<'_> {
    TileAtoms {
        tile,
        table: bytes,
        stated_cm2: cm2,
    }
}

#[test]
fn fmt_lb1_atom_fixed_width() {
    let atom = CoverageAtom {
        cell: CellId {
            tile: WEST,
            row: 513,
            col: 7,
        },
        idx: 2,
        slots: [1, 0, 3, 0, 0, 0x0102_0304],
        area_cm2: 8_999_985,
    };
    let bytes = atom.encode_row().unwrap();
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        hex,
        "01020700020000000100000000000000030000000000000000000000040302013154890000000000"
    );
    assert_eq!(CoverageAtom::decode_row(WEST, &bytes), Ok(atom));
    for position in [6, 7, 36, 39] {
        let mut bad = bytes;
        bad[position] = 1;
        assert_eq!(
            CoverageAtom::decode_row(WEST, &bad),
            Err(CoverageError::NonzeroPadding(WEST))
        );
    }
}

#[test]
fn fmt_lb1_faceid_packing() {
    let cell = CellId {
        tile: WEST,
        row: 1023,
        col: 0,
    };
    let id = FaceId::new(cell, 4095).unwrap();
    assert_eq!(
        id.bits(),
        (0xfffd_u64 << 48) | (5 << 32) | (1023 << 22) | 4095
    );
    assert_eq!(id.key(), (cell, 4095));
    assert!(FaceId::new(cell, 4096).is_err());
    assert!(FaceId::new(CellId { row: 1024, ..cell }, 0).is_err());
    for y in [-32768, 32768, i32::MIN] {
        assert!(
            FaceId::new(
                CellId {
                    tile: TileId { y, x: 1 },
                    ..cell
                },
                0
            )
            .is_err()
        );
    }
}

#[test]
fn fmt_lb1_same_layer_overlap_retained() {
    let dict = CoverageDictionaries::new(layers()).unwrap();
    let west = [
        atom(WEST, 0, 0, 1, 0, CELL - 15),
        atom(WEST, 0, 1, 1, 1, 5),
        atom(WEST, 0, 2, 1, 2, 5),
        atom(WEST, 0, 3, 1, 3, 5),
    ];
    let east = [
        atom(EAST, 1, 0, 2, 0, 4_000_000),
        atom(EAST, 1, 1, 2, 0, 5_000_000),
    ];
    let wb = table(&west);
    let eb = table(&east);
    let index = CoverageIndex::decode(
        2,
        &dict,
        &[input(WEST, &wb, CELL.into()), input(EAST, &eb, CELL.into())],
    )
    .unwrap();
    let area = |cm2| CellCoverage {
        cell: west[0].cell,
        area_cm2: cm2,
    };
    assert_eq!(index.union_coverage(&[smz("A")]), Known::Is(vec![area(10)]));
    assert_eq!(index.union_coverage(&[smz("B")]), Known::Is(vec![area(10)]));
    assert_eq!(
        index.union_coverage(&[smz("B"), smz("A"), smz("A")]),
        Known::Is(vec![area(15)])
    );
    assert_eq!(
        index.union_coverage(&[stand("S1"), smz("A")]),
        Known::Is(vec![area(CELL)])
    );
    assert_eq!(
        index.union_coverage(&[stand("S1"), stand("S2")]),
        Known::Is(vec![
            area(CELL),
            CellCoverage {
                cell: east[0].cell,
                area_cm2: CELL
            },
        ])
    );
    assert_eq!(index.atoms(east[0].cell), Known::Is(east.as_slice()));
    assert_eq!(
        index.atoms(CellId {
            row: 1,
            ..east[0].cell
        }),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(
        index.union_coverage(&[stand("S1"), stand("missing")]),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(index.union_coverage(&[]), Known::Is(Vec::new()));
}

#[test]
fn invalid_dictionary_and_slot_refused() {
    for invalid in [
        vec![],
        vec![vec![smz("A")]],
        vec![vec![], vec![smz("B")], vec![smz("A")]],
        vec![vec![], vec![smz("A"), smz("A")]],
        vec![vec![], vec![stand("S1")]],
    ] {
        let mut bad = layers();
        bad[2] = invalid;
        assert_eq!(
            CoverageDictionaries::new(bad).unwrap_err(),
            CoverageError::BadDictionary { layer: 2 }
        );
    }
    let dict = CoverageDictionaries::new(layers()).unwrap();
    let bytes = table(&[atom(WEST, 0, 0, 3, 0, CELL)]);
    assert!(matches!(
        CoverageIndex::decode(2, &dict, &[input(WEST, &bytes, CELL.into())]),
        Err(CoverageError::InvalidSlot {
            layer: 0,
            slot: 3,
            ..
        })
    ));
}

#[test]
fn conservation_sparsity_and_canonical_order() {
    let dict = CoverageDictionaries::new(layers()).unwrap();
    let decode = |atoms: &[CoverageAtom], stated| {
        CoverageIndex::decode(2, &dict, &[input(WEST, &table(atoms), stated)])
    };
    let covered = atom(WEST, 0, 0, 1, 0, CELL - 100);
    let none = atom(WEST, 0, 1, 0, 0, 100);
    let cell_area = u64::from(CELL);
    assert_eq!(
        decode(&[covered, none], cell_area)
            .unwrap()
            .union_coverage(&[stand("S1")]),
        Known::Is(vec![CellCoverage {
            cell: covered.cell,
            area_cm2: CELL - 100
        }])
    );
    assert!(matches!(
        decode(&[covered], cell_area),
        Err(CoverageError::CellArea { .. })
    ));
    assert!(matches!(
        decode(&[covered, none], cell_area - 1),
        Err(CoverageError::TileArea { .. })
    ));
    assert!(matches!(
        decode(
            &[CoverageAtom {
                area_cm2: CELL,
                ..none
            }],
            cell_area
        ),
        Err(CoverageError::NoDataCell(_))
    ));
    assert!(matches!(
        decode(&[none, covered], cell_area),
        Err(CoverageError::FaceOrder { .. })
    ));
    assert!(matches!(
        decode(&[covered, covered], cell_area),
        Err(CoverageError::FaceOrder { .. })
    ));
    assert!(matches!(
        decode(&[atom(WEST, 2, 0, 1, 0, CELL)], cell_area),
        Err(CoverageError::InvalidFaceKey { .. })
    ));
    assert_eq!(decode(&[], 0).unwrap_err(), CoverageError::EmptyTile(WEST));

    let good = table(&[atom(WEST, 0, 0, 1, 0, CELL)]);
    for bytes in [
        good[..5].to_vec(),
        good[..good.len() - 1].to_vec(),
        [good.as_slice(), &[0]].concat(),
    ] {
        assert_eq!(
            CoverageIndex::decode(2, &dict, &[input(WEST, &bytes, cell_area)]).unwrap_err(),
            CoverageError::InvalidTable(WEST)
        );
    }
    assert_eq!(
        CoverageIndex::decode(
            2,
            &dict,
            &[input(WEST, &good, cell_area), input(WEST, &good, cell_area)]
        )
        .unwrap_err(),
        CoverageError::TileOrder(WEST)
    );
}

#[test]
fn tile_sum_exceeds_u32_and_unit_without_faces_is_unknown() {
    let dict = CoverageDictionaries::new(layers()).unwrap();
    let rows: Vec<_> = (0..512).map(|col| atom(WEST, col, 0, 1, 0, CELL)).collect();
    let total = 512 * u64::from(CELL);
    let bytes = table(&rows);
    let idx = CoverageIndex::decode(1024, &dict, &[input(WEST, &bytes, total)]).unwrap();
    assert_eq!(
        idx.union_coverage(&[stand("S2")]),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    let Known::Is(areas) = idx.union_coverage(&[stand("S1")]) else {
        panic!("missing S1")
    };
    assert_eq!(
        areas.iter().map(|c| u64::from(c.area_cm2)).sum::<u64>(),
        total
    );
    assert!(total > u64::from(u32::MAX));
}

#[test]
fn verify_independent_cell_and_unit_area_records() {
    use fforest_landbase::coverage::{AreaError, Coverage, UnitArea, projection_bound_cm2};
    let dict = CoverageDictionaries::new(layers()).unwrap();
    let west = [atom(WEST, 0, 0, 1, 2, CELL)];
    let east = [atom(EAST, 1, 0, 1, 1, CELL)];
    let (wb, eb) = (table(&west), table(&east));
    let idx = CoverageIndex::decode(
        2,
        &dict,
        &[input(WEST, &wb, CELL.into()), input(EAST, &eb, CELL.into())],
    )
    .unwrap();
    let coverage = |cell, unit| Coverage {
        cell,
        unit,
        area_cm2: CELL,
    };
    let mut rows = vec![
        coverage(west[0].cell, stand("S1")),
        coverage(west[0].cell, smz("A")),
        coverage(west[0].cell, smz("B")),
        coverage(east[0].cell, stand("S1")),
        coverage(east[0].cell, smz("A")),
    ];
    // Two whole 30 m cells at a 100 ppm linear distortion:
    // ceil(18,000,000 * 200,010,000 / 10^12) = 3,601 cm².
    let area = UnitArea {
        unit: stand("S1"),
        area_cm2: 18_000_000,
        bound_cm2: 3601,
    };
    assert_eq!(projection_bound_cm2(9_000_000, 100), Ok(1801));
    assert_eq!(projection_bound_cm2(u64::MAX, 0), Ok(0));
    assert_eq!(
        projection_bound_cm2(u64::MAX, u32::MAX),
        Err(AreaError::OutsideRange)
    );
    assert_eq!(
        idx.verify_area_tables(&rows, std::slice::from_ref(&area), 100),
        Ok(())
    );
    assert!(matches!(
        idx.verify_area_tables(&rows, &[], 100),
        Err(AreaError::AreaMismatch { .. })
    ));
    let mut wrong = area.clone();
    wrong.bound_cm2 -= 1;
    assert!(matches!(
        idx.verify_area_tables(&rows, &[wrong], 100),
        Err(AreaError::AreaMismatch { .. })
    ));
    let mut wrong = area.clone();
    wrong.area_cm2 += 1;
    assert!(matches!(
        idx.verify_area_tables(&rows, &[wrong], 100),
        Err(AreaError::AreaMismatch { .. })
    ));
    assert!(matches!(
        idx.verify_area_tables(&rows, &[area.clone(), area.clone()], 100),
        Err(AreaError::UnexpectedArea(_))
    ));
    rows[1].area_cm2 = 0;
    assert!(matches!(
        idx.verify_area_tables(&rows, std::slice::from_ref(&area), 100),
        Err(AreaError::CellMismatch { found: Some(0), .. })
    ));
    rows.remove(1);
    assert!(matches!(
        idx.verify_area_tables(&rows, &[area], 100),
        Err(AreaError::CellMismatch { found: None, .. })
    ));
}

#[test]
fn reconcile_small_cells_against_pixel_membership_oracle() {
    use fforest_landbase::coverage::{Coverage, UnitArea};
    use std::collections::BTreeMap;

    // Each pixel occupies 1/16 of a cell. Independently accumulate unit areas
    // from membership bits before encoding any dictionary slots.
    let mut seed = 0x88e2_0055_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        seed >> 24
    };
    let dict = CoverageDictionaries::new(layers()).unwrap();
    for _ in 0..500 {
        let mut faces = Vec::new();
        let mut coverage = Vec::new();
        let mut stands = BTreeMap::<UnitRef, u64>::new();
        for col in 0..4 {
            let mut totals = BTreeMap::<UnitRef, u32>::new();
            for idx in 0..16 {
                let bits = next();
                let stand_slot = if idx == 0 { 1 } else { (bits >> 2) % 3 };
                let mut units = Vec::new();
                match stand_slot {
                    1 => units.push(stand("S1")),
                    2 => units.push(stand("S2")),
                    _ => {}
                }
                if bits & 1 != 0 {
                    units.push(smz("A"));
                }
                if bits & 2 != 0 {
                    units.push(smz("B"));
                }
                for unit in units {
                    *totals.entry(unit).or_default() += CELL / 16;
                }
                let smz_slot = [0, 1, 3, 2][(bits & 3) as usize];
                faces.push(atom(WEST, col, idx, stand_slot, smz_slot, CELL / 16));
            }
            for (unit, area_cm2) in totals {
                if matches!(unit, UnitRef::Stand(_)) {
                    *stands.entry(unit.clone()).or_default() += u64::from(area_cm2);
                }
                coverage.push(Coverage {
                    cell: CellId {
                        tile: WEST,
                        row: 0,
                        col,
                    },
                    unit,
                    area_cm2,
                });
            }
        }
        let bytes = table(&faces);
        let index =
            CoverageIndex::decode(4, &dict, &[input(WEST, &bytes, 4 * u64::from(CELL))]).unwrap();
        let areas: Vec<_> = stands
            .into_iter()
            .map(|(unit, area_cm2)| UnitArea {
                unit,
                area_cm2,
                bound_cm2: 0,
            })
            .collect();
        assert_eq!(index.verify_area_tables(&coverage, &areas, 0), Ok(()));
        coverage[0].area_cm2 -= 1;
        assert!(index.verify_area_tables(&coverage, &areas, 0).is_err());
    }
}

#[test]
fn area_weighted_terrain_quantiles_and_resolution() {
    use fforest_landbase::{CellSlope, TerrainClass, TerrainProfile, TerrainSource};
    let dict = CoverageDictionaries::new(layers()).unwrap();
    let rows: Vec<_> = (0..10).map(|col| atom(WEST, col, 0, 1, 0, CELL)).collect();
    let bytes = table(&rows);
    let index =
        CoverageIndex::decode(10, &dict, &[input(WEST, &bytes, 10 * u64::from(CELL))]).unwrap();
    let slopes = [100, 150, 200, 250, 300, 350, 400, 450, 500, 800];
    let lookup = |cell: CellId| {
        Known::Is(CellSlope {
            slope_permille: slopes[usize::from(cell.col)],
            source: if cell.col == 9 {
                TerrainSource::Dem30
            } else {
                TerrainSource::Dem10Sparse
            },
        })
    };
    let Known::Is(profile) = index.terrain_profile(&[stand("S1")], lookup) else {
        panic!()
    };
    assert_eq!(
        profile,
        TerrainProfile {
            slope_p50_permille: 300,
            slope_p90_permille: 500,
            source: TerrainSource::Dem30,
        }
    );
    assert_eq!(profile.nominal_sim_class(), TerrainClass::GroundSteep);
    for (p90, class) in [
        (350, TerrainClass::Ground),
        (351, TerrainClass::GroundSteep),
        (500, TerrainClass::GroundSteep),
        (501, TerrainClass::CableCandidate),
        (700, TerrainClass::CableCandidate),
        (701, TerrainClass::Unknown),
    ] {
        assert_eq!(
            TerrainProfile {
                slope_p90_permille: p90,
                ..profile
            }
            .nominal_sim_class(),
            class
        );
    }
    assert_eq!(
        index.terrain_profile(&[stand("S1")], |cell| if cell.col == 7 {
            Known::Unknown(UnknownWhy::Unrecorded)
        } else {
            lookup(cell)
        }),
        Known::Unknown(UnknownWhy::Unrecorded)
    );
    assert_eq!(
        index.terrain_profile(&[stand("S2")], lookup),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(
        index.terrain_profile(&[], lookup),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn harvest_unit_terrain_counts_faces_once_at_exact_rank() {
    use fforest_landbase::{CellSlope, TerrainClass, TerrainProfile, TerrainSource};
    let mut sets = layers();
    sets[0] = vec![
        vec![],
        vec![stand("S1")],
        vec![stand("S1"), stand("S2")],
        vec![stand("S2")],
    ];
    let dict = CoverageDictionaries::new(sets).unwrap();
    // One shared cm² lies on steep ground. Moving a single cm² of flat
    // coverage crosses the exact 90% boundary without changing either slope.
    let read = |flat_area| {
        let faces = [
            atom(WEST, 0, 0, 1, 0, flat_area),
            atom(WEST, 0, 1, 0, 0, CELL - flat_area),
            atom(WEST, 1, 0, 2, 0, 1),
            atom(WEST, 1, 1, 0, 0, CELL - 1),
        ];
        let bytes = table(&faces);
        let idx =
            CoverageIndex::decode(2, &dict, &[input(WEST, &bytes, 2 * u64::from(CELL))]).unwrap();
        let lookup = |c: CellId| {
            Known::Is(CellSlope {
                slope_permille: if c.col == 0 { 0 } else { 650 },
                source: TerrainSource::Dem10Sparse,
            })
        };
        let Known::Is(single) = idx.terrain_profile(&[stand("S2")], lookup) else {
            panic!()
        };
        assert_eq!(single.nominal_sim_class(), TerrainClass::CableCandidate);
        idx.terrain_profile(&[stand("S1"), stand("S2")], lookup)
    };
    assert_eq!(
        read(9),
        Known::Is(TerrainProfile {
            slope_p50_permille: 0,
            slope_p90_permille: 0,
            source: TerrainSource::Dem10Sparse,
        })
    );
    assert_eq!(
        read(8),
        Known::Is(TerrainProfile {
            slope_p50_permille: 0,
            slope_p90_permille: 650,
            source: TerrainSource::Dem10Sparse,
        })
    );
}

fn terrain_sim() -> fforest_core::ids::WorldKind {
    use fforest_core::ids::{
        ClassCommitment, Digest32, FamilyDigest, HostId, TruthCommitment, WorldId, WorldKind,
    };
    let d = Digest32([1; 32]);
    WorldKind::Sim {
        world: WorldId(d),
        truth: TruthCommitment::new(
            FamilyDigest(d),
            d,
            vec![ClassCommitment::new("stress", d)],
            HostId::new("sealer-1").unwrap(),
        )
        .unwrap(),
    }
}

#[test]
fn terrain_decision_checks_error_on_both_sides_of_each_boundary() {
    use fforest_core::data_contract::TerrainThresholds;
    use fforest_core::ids::{TenantId, WorldKind};
    use fforest_landbase::{TerrainClass::*, TerrainRead, terrain_class};
    let sim = terrain_sim();
    for (p90, class) in [
        (0, Ground),
        (349, Ground),
        (351, GroundSteep),
        (499, GroundSteep),
        (501, CableCandidate),
        (699, CableCandidate),
    ] {
        assert_eq!(
            terrain_class(Known::Is(p90), 0, &sim, None),
            Known::Is(TerrainRead::Class(class))
        );
    }
    for p90 in [350, 500, 700] {
        assert_eq!(
            terrain_class(Known::Is(p90), 0, &sim, None),
            Known::Is(TerrainRead::Indeterminate)
        );
    }
    for p90 in [340, 345, 355, 360, 495, 505] {
        assert_eq!(
            terrain_class(Known::Is(p90), 10, &sim, None),
            Known::Is(TerrainRead::Indeterminate)
        );
    }
    assert_eq!(
        terrain_class(Known::Is(701), 0, &sim, None),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    let real = WorldKind::Real {
        tenant: TenantId::new("test").unwrap(),
    };
    let edition = TerrainThresholds {
        region: "test".into(),
        edition: "v1".into(),
        max_slope_permille: [300, 450, 650],
    };
    assert_eq!(
        terrain_class(Known::Is(320), 0, &real, None),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(
        terrain_class(Known::Is(320), 0, &real, Some(&edition)),
        Known::Is(TerrainRead::Class(GroundSteep))
    );
    let invalid = TerrainThresholds {
        max_slope_permille: [500, 350, 650],
        ..edition
    };
    assert_eq!(
        terrain_class(Known::Is(320), 0, &sim, Some(&invalid)),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn cable_guard_checks_each_covered_tile_and_distinguishes_above_ceiling() {
    use fforest_landbase::{CellSlope, TerrainBlock, TerrainClass, TerrainRule, TerrainSource};
    let dict = CoverageDictionaries::new(layers()).unwrap();
    let west = table(&[atom(WEST, 0, 0, 1, 0, CELL)]);
    let east = table(&[atom(EAST, 0, 0, 1, 0, CELL)]);
    let index = CoverageIndex::decode(
        1024,
        &dict,
        &[
            input(WEST, &west, CELL.into()),
            input(EAST, &east, CELL.into()),
        ],
    )
    .unwrap();
    let sim = terrain_sim();
    let rule = TerrainRule {
        world: &sim,
        approved: None,
        slope_err_permille: 0,
        manifest_subgrid_m: Some(10),
        cable_subgrid_m: Some(10),
    };
    let read = |p90, east_source, rule| {
        index.require_terrain_class(
            &[stand("S1")],
            |cell| {
                Known::Is(CellSlope {
                    slope_permille: p90,
                    source: if cell.tile == EAST {
                        east_source
                    } else {
                        TerrainSource::Dem10Sparse
                    },
                })
            },
            rule,
        )
    };
    assert_eq!(
        read(600, TerrainSource::NativeFine { res_dm: 100 }, rule),
        Ok(TerrainClass::CableCandidate)
    );
    for source in [
        TerrainSource::Dem30,
        TerrainSource::NativeFine { res_dm: 101 },
        TerrainSource::NativeFine { res_dm: 0 },
    ] {
        let block = read(600, source, rule).unwrap_err();
        assert_eq!(block, TerrainBlock::MissingSubgrid { tiles: vec![EAST] });
        assert_eq!(block.code().0, 138);
    }
    assert_eq!(
        read(
            600,
            TerrainSource::Dem10Sparse,
            TerrainRule {
                manifest_subgrid_m: None,
                ..rule
            }
        ),
        Err(TerrainBlock::MissingSubgrid {
            tiles: vec![WEST, EAST]
        })
    );
    assert_eq!(
        read(
            600,
            TerrainSource::Dem30,
            TerrainRule {
                cable_subgrid_m: None,
                ..rule
            }
        ),
        Ok(TerrainClass::CableCandidate)
    );
    assert_eq!(
        read(300, TerrainSource::Dem30, rule),
        Ok(TerrainClass::Ground)
    );
    assert_eq!(
        read(500, TerrainSource::Dem30, rule),
        Err(TerrainBlock::Indeterminate)
    );
    assert_eq!(
        read(701, TerrainSource::Dem30, rule),
        Ok(TerrainClass::Unknown)
    );
    let missing = index
        .require_terrain_class(
            &[stand("missing")],
            |_| panic!("no terrain for missing coverage"),
            rule,
        )
        .unwrap_err();
    assert_eq!(missing, TerrainBlock::MissingEvidence);
    assert_eq!(missing.code().0, 136);
}
