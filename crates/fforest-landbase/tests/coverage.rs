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
