//! `BD-121` integration, golden, property, metamorphic, and mutation-robustness suite
//! covering `FMT-LB-1` 34-table canonical binary layout and BLAKE3 root (§13.4).

mod common;

use common::{
    HORIZON_1984_US, build_lb1_min_amended_sealed, build_lb1_min_artifact, build_lb1_min_sealed,
    locate_table_slice, reseal_table_digest,
};
use fforest_core::cas;
use fforest_core::ids::{
    CellId, Digest32, EdgeId, EvidenceRef, FootprintGranularity, LandbaseId, SmzId, SourceRef,
    StandId, TileId,
};
use fforest_core::refusal::{ExitCode, REF_130};
use fforest_core::time::ForestTime;
use fforest_core::units::{Known, Ratio, UnknownWhy};
use fforest_landbase::{
    AmendOp, CertificateRow, CoverageAtom, CrsCode, Direction, FMT_LB1_MANIFEST_DOMAIN,
    FMT_LB1_ROOT_DOMAIN, FMT_LB1_VERSION, FaceId, FaceOrderKey, FootprintRow, FuelConnectivity,
    LandbaseAmendment, OpeningKind, OpeningRecord, ResolutionCertificate, StreamCrossing,
    TABLE_KEYS, Tables, TileAtomGroup, TileSumRow, TransformReceipt, TransformStep, UnitRef,
    canonical_face_order, decode, encode, encode_structural, footprint_atoms_digest,
    footprint_faces_digest, root,
};

fn assert_ref130(err: &fforest_core::refusal::Refusal) {
    assert_eq!(err.code(), REF_130, "expected REF_130, got {err:?}");
    assert_eq!(err.exit(), ExitCode(8));
}

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

#[test]
fn fmt_lb1_atom_fixed_width() {
    let tile = TileId { y: 0, x: 0 };
    let atom = CoverageAtom {
        cell: CellId {
            tile,
            row: 513,
            col: 7,
        },
        idx: 2,
        slots: [1, 0, 3, 0, 0, 0x0102_0304],
        area_cm2: 8_999_985,
    };
    let row = atom.encode_row().expect("encode_row");
    assert_eq!(row.len(), 40);
    assert_eq!(
        to_hex(&row),
        "01020700020000000100000000000000030000000000000000000000040302013154890000000000"
    );
    let back = CoverageAtom::decode_row(tile, &row).expect("decode_row");
    assert_eq!(back, atom);
}

#[test]
fn fmt_lb1_reserved_nonzero_refused() {
    let mut sealed = build_lb1_min_sealed();
    let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "atoms");
    // atoms table: 6B hdr + 8B tile key + 8B offsets + 6B tile hdr -> first atom row at +28.
    let atom_start = abs_off + 28;
    sealed.bytes[atom_start + 6] = 1;
    let new_root = reseal_table_digest(&mut sealed.bytes, "atoms");
    let err = decode(&sealed.bytes, Some(new_root)).unwrap_err();
    assert_ref130(&err);
    assert!(err.what().contains("encoding"), "what={}", err.what());
}

#[test]
fn fmt_lb1_trailing_zero_nonzero_refused() {
    let mut sealed = build_lb1_min_sealed();
    let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "atoms");
    let atom_start = abs_off + 28;
    sealed.bytes[atom_start + 36] = 1;
    let new_root = reseal_table_digest(&mut sealed.bytes, "atoms");
    let err = decode(&sealed.bytes, Some(new_root)).unwrap_err();
    assert_ref130(&err);
    assert!(err.what().contains("encoding"), "what={}", err.what());
}

#[test]
fn fmt_lb1_tile_sum_u64() {
    let full_tile_sum: u64 = 1_024 * 1_024 * 9_000_000;
    assert_eq!(full_tile_sum, 9_437_184_000_000);
    assert!(full_tile_sum > u64::from(u32::MAX));
    let mut a = build_lb1_min_artifact();
    a.tables.tile_sums = vec![TileSumRow {
        tile: TileId { y: 0, x: 0 },
        area_cm2: full_tile_sum,
    }];
    let sealed = encode_structural(&a).expect("encode tile sum");
    let (_, abs_off, tlen) = locate_table_slice(&sealed.bytes, "tile_sums");
    assert_eq!(tlen, 6 + 16);
    assert_eq!(
        &sealed.bytes[abs_off + 6 + 8..abs_off + 6 + 16],
        &full_tile_sum.to_le_bytes()
    );
    let back = decode(&sealed.bytes, Some(sealed.id)).expect("decode");
    assert_eq!(back.tables.tile_sums[0].area_cm2, 9_437_184_000_000);
}

#[test]
fn fmt_lb1_dictionary_lexicographic() {
    let a_id = SmzId::new("A").unwrap();
    let b_id = SmzId::new("B").unwrap();
    let ok = build_lb1_min_artifact();
    assert!(encode(&ok).is_ok());

    let mut bad_order = build_lb1_min_artifact();
    bad_order.tables.dict_smz = vec![vec![], vec![b_id.clone()], vec![a_id.clone()]];
    assert_ref130(&encode(&bad_order).unwrap_err());

    let mut bad_slot0 = build_lb1_min_artifact();
    bad_slot0.tables.dict_smz = vec![vec![a_id], vec![b_id]];
    assert_ref130(&encode(&bad_slot0).unwrap_err());

    let mut bad_slot_idx = build_lb1_min_artifact();
    bad_slot_idx.tables.atoms[0].atoms[0].slots[2] = 99;
    assert_ref130(&encode(&bad_slot_idx).unwrap_err());
}

#[test]
fn fmt_lb1_same_layer_overlap_retained() {
    let sealed = build_lb1_min_sealed();
    let decoded = decode(&sealed.bytes, Some(sealed.id)).expect("decode");
    let smz_a = SmzId::new("A").unwrap();
    let smz_b = SmzId::new("B").unwrap();
    let atoms = &decoded.tables.atoms[0].atoms;
    let dict = &decoded.tables.dict_smz;
    let area_a: u64 = atoms
        .iter()
        .filter(|a| dict[a.slots[2] as usize].contains(&smz_a))
        .map(|a| u64::from(a.area_cm2))
        .sum();
    let area_b: u64 = atoms
        .iter()
        .filter(|a| dict[a.slots[2] as usize].contains(&smz_b))
        .map(|a| u64::from(a.area_cm2))
        .sum();
    let area_union: u64 = atoms
        .iter()
        .filter(|a| {
            let s = &dict[a.slots[2] as usize];
            s.contains(&smz_a) || s.contains(&smz_b)
        })
        .map(|a| u64::from(a.area_cm2))
        .sum();
    assert_eq!((area_a, area_b, area_union), (10, 10, 15));
}

#[test]
fn fmt_lb1_offsets_terminal_entry() {
    let sealed = build_lb1_min_sealed();
    let (_, abs_off, tlen) = locate_table_slice(&sealed.bytes, "areas");
    // 2 rows * 44B = 88B fixed; offsets start at abs_off + 6 + 88 = abs_off + 94 (3 * u32 = 12B).
    let off_start = abs_off + 6 + 88;
    let o0 = u32::from_le_bytes(sealed.bytes[off_start..off_start + 4].try_into().unwrap());
    let o1 = u32::from_le_bytes(sealed.bytes[off_start + 4..off_start + 8].try_into().unwrap());
    let o2 = u32::from_le_bytes(sealed.bytes[off_start + 8..off_start + 12].try_into().unwrap());
    assert_eq!(o0, 0);
    assert_eq!(o1, 2);
    assert_eq!(o2, 4);
    assert_eq!(tlen, 6 + 88 + 12 + 4);

    // Nonzero first offset -> 130.
    let mut bad_first = sealed.bytes.clone();
    bad_first[off_start..off_start + 4].copy_from_slice(&1u32.to_le_bytes());
    let r1 = reseal_table_digest(&mut bad_first, "areas");
    assert_ref130(&decode(&bad_first, Some(r1)).unwrap_err());

    // Decreasing offset -> 130.
    let mut bad_dec = sealed.bytes.clone();
    bad_dec[off_start + 4..off_start + 8].copy_from_slice(&3u32.to_le_bytes());
    bad_dec[off_start + 8..off_start + 12].copy_from_slice(&2u32.to_le_bytes());
    let r2 = reseal_table_digest(&mut bad_dec, "areas");
    assert_ref130(&decode(&bad_dec, Some(r2)).unwrap_err());

    // Missing terminal offset (shrink areas heap/table by 4 bytes in directory).
    let mut bad_term = sealed.bytes.clone();
    let (entry_start, _, _) = locate_table_slice(&bad_term, "areas");
    let klen = u16::from_le_bytes(bad_term[entry_start..entry_start + 2].try_into().unwrap()) as usize;
    let len_off = entry_start + 2 + klen + 36;
    bad_term[len_off..len_off + 4].copy_from_slice(&((tlen - 4) as u32).to_le_bytes());
    assert_ref130(&decode(&bad_term, None).unwrap_err());
}

#[test]
fn fmt_lb1_disjoint_same_tuple_faces_kept() {
    let sealed = build_lb1_min_sealed();
    let decoded = decode(&sealed.bytes, Some(sealed.id)).expect("decode");
    let c1 = CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col: 1,
    };
    let c1_atoms: Vec<&CoverageAtom> = decoded.tables.atoms[0]
        .atoms
        .iter()
        .filter(|a| a.cell == c1)
        .collect();
    assert_eq!(c1_atoms.len(), 2);
    assert_eq!(c1_atoms[0].slots, c1_atoms[1].slots);
    let f0 = FaceId::new(c1_atoms[0].cell, c1_atoms[0].idx).unwrap();
    let f1 = FaceId::new(c1_atoms[1].cell, c1_atoms[1].idx).unwrap();
    assert_ne!(f0, f1);
}

#[test]
fn fmt_lb1_face_incidence_fixed_width() {
    let sealed = build_lb1_min_sealed();
    let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "face_incidence");
    let row_off = abs_off + 6;
    // a(8) + b(8) + shared_edge(8) + corner_contact(1 at +24) + gap(8) + bearing_tag(1 at +33) + bearing(2)
    assert_eq!(sealed.bytes[row_off + 24], 1);
    assert_eq!(sealed.bytes[row_off + 33], 0);

    // corner_contact = 2 -> 130.
    let mut bad_cc = sealed.bytes.clone();
    bad_cc[row_off + 24] = 2;
    let r1 = reseal_table_digest(&mut bad_cc, "face_incidence");
    assert_ref130(&decode(&bad_cc, Some(r1)).unwrap_err());

    // bearing tag = 2 -> 130.
    let mut bad_bt = sealed.bytes.clone();
    bad_bt[row_off + 33] = 2;
    let r2 = reseal_table_digest(&mut bad_bt, "face_incidence");
    assert_ref130(&decode(&bad_bt, Some(r2)).unwrap_err());

    // Self or reversed (a >= b) -> 130.
    let mut bad_ab = build_lb1_min_artifact();
    let fi = &mut bad_ab.tables.face_incidence[0];
    std::mem::swap(&mut fi.a, &mut fi.b);
    assert_ref130(&encode(&bad_ab).unwrap_err());
}

#[test]
fn fmt_lb1_slot_order_and_sparsity() {
    let a = build_lb1_min_artifact();
    let smz_atom = &a.tables.atoms[0].atoms[1];
    assert_eq!(smz_atom.slots[0], 1); // Stand = slot 0
    assert_eq!(smz_atom.slots[2], 1); // Smz = slot 2

    // Cell with all no-data atoms stored -> 130.
    let mut nodata_cell = build_lb1_min_artifact();
    nodata_cell.tables.atoms[0].atoms.push(CoverageAtom {
        cell: CellId {
            tile: TileId { y: 0, x: 0 },
            row: 1,
            col: 0,
        },
        idx: 0,
        slots: [0; 6],
        area_cm2: 9_000_000,
    });
    assert_ref130(&encode(&nodata_cell).unwrap_err());

    // Stored cell summing to 8,999,999 -> 130.
    let mut leak = build_lb1_min_artifact();
    leak.tables.atoms[0].atoms[0].area_cm2 = 8_999_984;
    assert_ref130(&encode(&leak).unwrap_err());

    // Empty tile -> 130.
    let mut empty_tile = build_lb1_min_artifact();
    empty_tile.tables.atoms.push(TileAtomGroup {
        tile: TileId { y: 1, x: 0 },
        atoms: Vec::new(),
    });
    assert_ref130(&encode(&empty_tile).unwrap_err());
}

#[test]
fn fmt_lb1_faceid_packing() {
    let cell = CellId {
        tile: TileId { y: -3, x: 5 },
        row: 1023,
        col: 0,
    };
    let fid = FaceId::new(cell, 4095).expect("pack");
    let expected: u64 = (0xFFFD_u64 << 48) | (5_u64 << 32) | (1023_u64 << 22) | 4095_u64;
    assert_eq!(fid.0, expected);
    assert_eq!(fid.key(), (cell, 4095));

    // Overflows -> error and encode returns 130.
    assert!(FaceId::new(cell, 4096).is_err());
    assert!(
        FaceId::new(
            CellId {
                tile: TileId { y: 0, x: 0 },
                row: 1024,
                col: 0
            },
            0
        )
        .is_err()
    );
    assert!(
        FaceId::new(
            CellId {
                tile: TileId { y: 32_768, x: 0 },
                row: 0,
                col: 0
            },
            0
        )
        .is_err()
    );

    let mut bad_idx = build_lb1_min_artifact();
    bad_idx.tables.atoms[0].atoms[0].idx = 4096;
    assert_ref130(&encode(&bad_idx).unwrap_err());

    // Canonical in-cell order: min_vertex (y, x), signed_area, vertex_count.
    let items = vec![
        (
            FaceOrderKey {
                min_vertex_y_mm: 10,
                min_vertex_x_mm: 5,
                signed_area_mm2: 200,
                vertex_count: 4,
            },
            "c",
        ),
        (
            FaceOrderKey {
                min_vertex_y_mm: 10,
                min_vertex_x_mm: 5,
                signed_area_mm2: 100,
                vertex_count: 6,
            },
            "b",
        ),
        (
            FaceOrderKey {
                min_vertex_y_mm: 10,
                min_vertex_x_mm: 5,
                signed_area_mm2: 100,
                vertex_count: 4,
            },
            "a",
        ),
    ];
    assert_eq!(canonical_face_order(&items), vec![2, 1, 0]);
}

#[test]
fn fmt_lb1_footprint_digests() {
    let tile = TileId { y: 0, x: 0 };
    let c0 = CellId { tile, row: 0, col: 0 };
    let k1 = (c0, 0);
    let k2 = (c0, 1);
    let d_ab = footprint_atoms_digest(&[k1, k2]);
    let d_ba = footprint_atoms_digest(&[k2, k1]);
    assert_eq!(d_ab, d_ba);
    let mut manual = Vec::new();
    for (c, idx) in [k1, k2] {
        manual.extend_from_slice(&c.tile.y.to_le_bytes());
        manual.extend_from_slice(&c.tile.x.to_le_bytes());
        manual.extend_from_slice(&c.row.to_le_bytes());
        manual.extend_from_slice(&c.col.to_le_bytes());
        manual.extend_from_slice(&idx.to_le_bytes());
    }
    assert_eq!(d_ab, Digest32::derive("FMT-LB-1/footprint-atoms", &manual));

    let f0 = FaceId::new(c0, 0).unwrap();
    let f1 = FaceId::new(c0, 1).unwrap();
    assert_eq!(
        footprint_faces_digest(&[f1, f0]),
        footprint_faces_digest(&[f0, f1])
    );

    // Stored OpeningRecord omits landbase (fixed row is 79B: 1 tag + 32 atoms + 9 time + 5 kind + 32 ev).
    let sealed = build_lb1_min_sealed();
    let (_, _, tlen) = locate_table_slice(&sealed.bytes, "openings");
    // 6 hdr + 79 fixed + 8 unit offsets + 2 "S1" + 8 agent offsets + 0 agent = 103.
    assert_eq!(tlen, 103);
}

#[test]
fn fmt_lb1_known_tag_order() {
    let mut a = build_lb1_min_artifact();
    a.tables.knownness[0].topology = Known::Unknown(UnknownWhy::OutsideMirror);
    let sealed = encode(&a).expect("encode");
    let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "knownness");
    // Row 0 fixed (15B): unit_tag(1) + terrain(2) + openings(2) + topology(2) + time(8).
    let row0 = abs_off + 6;
    assert_eq!(&sealed.bytes[row0 + 1..row0 + 3], &[0, 0]); // Known::Is(())
    assert_eq!(&sealed.bytes[row0 + 5..row0 + 7], &[1, 2]); // Unknown(OutsideMirror)

    let mut bad_tag = sealed.bytes.clone();
    bad_tag[row0 + 1] = 2;
    let r1 = reseal_table_digest(&mut bad_tag, "knownness");
    assert_ref130(&decode(&bad_tag, Some(r1)).unwrap_err());

    let mut bad_why = sealed.bytes.clone();
    bad_why[row0 + 6] = 4;
    let r2 = reseal_table_digest(&mut bad_why, "knownness");
    assert_ref130(&decode(&bad_why, Some(r2)).unwrap_err());

    let decoded = decode(&sealed.bytes, Some(sealed.id)).expect("decode");
    assert_eq!(
        decoded.tables.knownness[0].openings_known_from,
        ForestTime::from_micros(HORIZON_1984_US)
    );
}

#[test]
fn fmt_lb1_table_key_list() {
    let txt = include_str!("golden/fmt_lb1/table_keys.txt");
    let golden_keys: Vec<&str> = txt.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(golden_keys.len(), 34);
    assert_eq!(golden_keys.as_slice(), &TABLE_KEYS);
    assert!(TABLE_KEYS.windows(2).all(|w| w[0] < w[1]));

    // Unknown key in directory -> 130.
    let mut bad = build_lb1_min_sealed().bytes;
    let (entry_start, _, _) = locate_table_slice(&bad, "adjacency");
    bad[entry_start + 2] = b'z';
    assert_ref130(&decode(&bad, None).unwrap_err());
}

#[test]
fn fmt_lb1_side_tables_roundtrip() {
    let mut a = build_lb1_min_artifact();
    let tr = TransformReceipt {
        source: SourceRef(Digest32([0x22; 32])),
        from: CrsCode("EPSG:4269".to_owned()),
        to: CrsCode("EPSG:5070".to_owned()),
        from_def: Digest32([0x33; 32]),
        to_def: Digest32([0x44; 32]),
        axis_swap: true,
        steps: vec![
            TransformStep {
                operation: "EPSG:1188".to_owned(),
                direction: Direction::Forward,
                accuracy_mm: Some(150),
            },
            TransformStep {
                operation: "conversion:EPSG:9822".to_owned(),
                direction: Direction::Inverse,
                accuracy_mm: None,
            },
        ],
        registry: Digest32([0x55; 32]),
    };
    let expected_td = Digest32::derive("FMT-LB-1/transform", &tr.to_p8());
    assert_eq!(tr.digest(), expected_td);
    a.manifest.transforms = vec![expected_td];
    a.tables.transforms = vec![tr.clone()];
    a.tables.certificates = vec![CertificateRow {
        tile: TileId { y: 0, x: 0 },
        cert: ResolutionCertificate {
            process: "terrain.slope".to_owned(),
            source_product: "3DEP-10m".to_owned(),
            native_support_dm: 100,
            analysis_cell_m: 30,
            positional_err_mm: 500,
            aggregation_err: Ratio::new(1, 200).unwrap(),
            decision_sensitive: true,
        },
    }];
    a.tables.fuel_connectivity = vec![FuelConnectivity {
        unit: UnitRef::Stand(StandId::new("S1").unwrap()),
        burnable_ppm: 750_000,
        component: 1,
    }];
    let edge = EdgeId::new("E1").unwrap();
    a.tables.crossings = vec![
        StreamCrossing {
            edge: edge.clone(),
            at_mm: 2_500,
            fcode: 46006,
            culvert: Known::Unknown(UnknownWhy::NoEvidence),
        },
        StreamCrossing {
            edge,
            at_mm: 500,
            fcode: 46003,
            culvert: Known::Is(true),
        },
    ];
    let sealed = encode(&a).expect("encode side tables");
    let back = decode(&sealed.bytes, Some(sealed.id)).expect("decode");
    assert_eq!(back.tables.transforms, vec![tr]);
    assert_eq!(back.manifest.transforms[0], expected_td);
    assert_eq!(back.tables.certificates.len(), 1);
    assert_eq!(back.tables.fuel_connectivity.len(), 1);
    assert_eq!(back.tables.crossings[0].at_mm, 500);
    assert_eq!(back.tables.crossings[1].at_mm, 2_500);
    let stage10 = back.tables.receipts.iter().find(|r| r.stage == 10).unwrap();
    assert_eq!(stage10.outputs.len(), 33);
}

#[test]
fn fmt_lb1_footprint_granularity_roundtrip() {
    let mut a = build_lb1_min_artifact();
    let c0 = CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col: 0,
    };
    let cons_fp = FootprintRow::conservative(vec![(c0, 1)], vec![FaceId::new(c0, 1).unwrap()], 7);
    a.tables.footprints.push(cons_fp.clone());
    a.tables.openings.push(OpeningRecord {
        unit: UnitRef::Stand(StandId::new("S1").unwrap()),
        footprint: cons_fp.to_ref(LandbaseId(Digest32([0; 32]))),
        opened_at: Known::Is(ForestTime::from_micros(HORIZON_1984_US - 1_000_000)),
        kind: OpeningKind::VerifiedPartialCut,
        evidence: EvidenceRef {
            digest: Digest32([0x99; 32]),
        },
    });
    let sealed = encode(&a).expect("encode");
    let back = decode(&sealed.bytes, Some(sealed.id)).expect("decode");
    assert!(back.tables.openings.iter().any(|o| matches!(
        o.footprint.granularity,
        FootprintGranularity::ConservativeEnvelope {
            area_slack_cm2: 7,
            ..
        }
    )));

    // Unknown granularity tag -> 130.
    let mut bad = sealed.bytes.clone();
    let (_, abs_off, _) = locate_table_slice(&bad, "footprints");
    // atoms(32) + faces(32) + tag(1 at +64).
    bad[abs_off + 6 + 64] = 2;
    let r = reseal_table_digest(&mut bad, "footprints");
    assert_ref130(&decode(&bad, Some(r)).unwrap_err());
}

#[test]
fn fmt_lb1_short_arm_and_empty_table() {
    let sealed = build_lb1_min_sealed();
    // 1. None bearing_ddeg pad byte in face_incidence (offset +34..+36).
    let mut bad_bearing = sealed.bytes.clone();
    let (_, fi_off, _) = locate_table_slice(&bad_bearing, "face_incidence");
    bad_bearing[fi_off + 6 + 34] = 1;
    let r1 = reseal_table_digest(&mut bad_bearing, "face_incidence");
    assert_ref130(&decode(&bad_bearing, Some(r1)).unwrap_err());

    // 2. Known::Unknown ForestTime pad byte in openings (unit_tag(1)+atoms(32)+tag(1)+why(1)+pad(7)).
    let mut bad_time = sealed.bytes.clone();
    let (_, op_off, _) = locate_table_slice(&bad_time, "openings");
    bad_time[op_off + 6 + 35] = 0x42;
    let r2 = reseal_table_digest(&mut bad_time, "openings");
    assert_ref130(&decode(&bad_time, Some(r2)).unwrap_err());

    // 3. Short OpeningKind arm pad byte in openings (offset +42 tag, +43..+47 pad).
    let mut bad_kind = sealed.bytes.clone();
    bad_kind[op_off + 6 + 43] = 1;
    let r3 = reseal_table_digest(&mut bad_kind, "openings");
    assert_ref130(&decode(&bad_kind, Some(r3)).unwrap_err());

    // 4. Empty table exact layout: adjacency has 2 var cols -> u16le(1) + u32le(0) + 2*u32le(0) = 14B.
    let (_, adj_off, adj_len) = locate_table_slice(&sealed.bytes, "adjacency");
    assert_eq!(adj_len, 14);
    assert_eq!(
        &sealed.bytes[adj_off..adj_off + 14],
        &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );

    // 5. Dropping or adding a table key (changing table_count) -> 130.
    let mlen = u32::from_le_bytes(sealed.bytes[10..14].try_into().unwrap()) as usize;
    let mut bad_cnt = sealed.bytes.clone();
    bad_cnt[14 + mlen..18 + mlen].copy_from_slice(&33u32.to_le_bytes());
    assert_ref130(&decode(&bad_cnt, None).unwrap_err());
    bad_cnt[14 + mlen..18 + mlen].copy_from_slice(&35u32.to_le_bytes());
    assert_ref130(&decode(&bad_cnt, None).unwrap_err());
}

#[test]
fn fmt_lb1_area_class_tag() {
    let sealed = build_lb1_min_sealed();
    let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "areas");
    // Row width = 44B (no 32B aoa bytes!), class_tag at offset +43.
    assert_eq!(sealed.bytes[abs_off + 6 + 43], 0);
    let mut bad = sealed.bytes.clone();
    bad[abs_off + 6 + 43] = 2;
    let r = reseal_table_digest(&mut bad, "areas");
    assert_ref130(&decode(&bad, Some(r)).unwrap_err());
}

#[test]
fn fmt_lb1_manifest_tolerances_four() {
    let sealed = build_lb1_min_sealed();
    let back = decode(&sealed.bytes, Some(sealed.id)).expect("decode");
    assert_eq!(back.manifest.tolerances, [10, 5, 100, 250]);
    for rec in &back.tables.receipts {
        assert_eq!(rec.tolerances, [10, 5, 100, 250]);
    }
}

#[test]
fn fmt_lb1_stand_footprints() {
    let sealed = build_lb1_min_sealed();
    let back = decode(&sealed.bytes, Some(sealed.id)).expect("decode");
    let tile = TileId { y: 0, x: 0 };
    let c0 = CellId { tile, row: 0, col: 0 };
    let c1 = CellId { tile, row: 0, col: 1 };
    let d_s1 = footprint_atoms_digest(&[(c0, 0), (c0, 1), (c0, 2), (c0, 3)]);
    let d_s2 = footprint_atoms_digest(&[(c1, 0), (c1, 1)]);
    for d in [d_s1, d_s2] {
        let row = back
            .tables
            .footprints
            .iter()
            .find(|r| r.atoms == d)
            .expect("per-Stand footprint row");
        assert!(matches!(
            row.granularity,
            FootprintGranularity::ExactFaces { .. }
        ));
    }
}

#[test]
fn fmt_lb1_golden_roundtrip() {
    let golden_bytes = include_bytes!("golden/fmt_lb1/lb1_min.bin");
    let golden_hex = include_str!("golden/fmt_lb1/lb1_min.root.hex").trim();
    let expected_id = LandbaseId(Digest32::from_hex_full(golden_hex).expect("valid root hex"));
    let decoded = decode(golden_bytes, Some(expected_id)).expect("decode golden");
    let reencoded = encode(&decoded).expect("reencode golden");
    assert_eq!(reencoded.id, expected_id);
    assert_eq!(reencoded.bytes.as_slice(), golden_bytes.as_slice());
    let fresh = build_lb1_min_sealed();
    assert_eq!(fresh.id, expected_id);
    assert_eq!(fresh.bytes.as_slice(), golden_bytes.as_slice());
}

#[test]
fn fmt_lb1_truncated_refused() {
    let sealed = build_lb1_min_sealed();
    for len in 0..sealed.bytes.len() {
        let err = decode(&sealed.bytes[..len], None).unwrap_err();
        assert_ref130(&err);
    }
}

#[test]
fn fmt_lb1_unordered_rows_refused() {
    let mut sealed = build_lb1_min_sealed();
    let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "areas");
    // Swap the 2 fixed rows (44B each) and heap bytes ("S1" <-> "S2").
    let r0 = abs_off + 6;
    let r1 = r0 + 44;
    let mut tmp = [0u8; 44];
    tmp.copy_from_slice(&sealed.bytes[r0..r1]);
    sealed.bytes.copy_within(r1..r1 + 44, r0);
    sealed.bytes[r1..r1 + 44].copy_from_slice(&tmp);
    let heap = r1 + 44 + 12;
    let mut htmp = [0u8; 2];
    htmp.copy_from_slice(&sealed.bytes[heap..heap + 2]);
    sealed.bytes.copy_within(heap + 2..heap + 4, heap);
    sealed.bytes[heap + 2..heap + 4].copy_from_slice(&htmp);
    let nr = reseal_table_digest(&mut sealed.bytes, "areas");
    let err = decode(&sealed.bytes, Some(nr)).unwrap_err();
    assert_ref130(&err);
    assert!(err.what().contains("key order"), "what={}", err.what());
}

#[test]
fn fmt_lb1_unordered_table_keys_refused() {
    // Swap two adjacent directory entries ("adjacency" and "areas") AND their payload bytes so
    // offsets stay contiguous, isolating key-order check.
    let sealed = build_lb1_min_sealed();
    let bytes = sealed.bytes;
    let mlen = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let tcount_off = 14 + mlen;
    let dir_start = tcount_off + 4;
    // Entry 0: adjacency (2 + 9 + 40 = 51 B), Entry 1: areas (2 + 5 + 40 = 47 B).
    let (e0, p0, l0) = locate_table_slice(&bytes, "adjacency");
    let (e1, p1, l1) = locate_table_slice(&bytes, "areas");
    assert_eq!(e0, dir_start);
    assert_eq!(e1, e0 + 51);
    let mut mutated = Vec::with_capacity(bytes.len());
    mutated.extend_from_slice(&bytes[..e0]);
    // Write areas entry with offset 0.
    let mut areas_e = bytes[e1..e1 + 47].to_vec();
    areas_e[47 - 8..47 - 4].copy_from_slice(&0u32.to_le_bytes());
    mutated.extend_from_slice(&areas_e);
    // Write adjacency entry with offset l1.
    let mut adj_e = bytes[e0..e0 + 51].to_vec();
    adj_e[51 - 8..51 - 4].copy_from_slice(&(l1 as u32).to_le_bytes());
    mutated.extend_from_slice(&adj_e);
    mutated.extend_from_slice(&bytes[e1 + 47..p0]);
    mutated.extend_from_slice(&bytes[p1..p1 + l1]);
    mutated.extend_from_slice(&bytes[p0..p0 + l0]);
    mutated.extend_from_slice(&bytes[p1 + l1..]);
    let err = decode(&mutated, None).unwrap_err();
    assert_ref130(&err);
    assert!(err.what().contains("key order"), "what={}", err.what());
}

#[test]
fn fmt_lb1_missealed_table_refused() {
    let mut sealed = build_lb1_min_sealed();
    let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "tile_sums");
    sealed.bytes[abs_off + 6 + 8] ^= 0x01;
    let err = decode(&sealed.bytes, Some(sealed.id)).unwrap_err();
    assert_ref130(&err);
    assert!(err.what().contains("table digest"), "what={}", err.what());
}

#[test]
fn fmt_lb1_missealed_root_refused() {
    let sealed = build_lb1_min_sealed();
    let other = LandbaseId(Digest32([0xAA; 32]));
    let err = decode(&sealed.bytes, Some(other)).unwrap_err();
    assert_ref130(&err);
    assert!(err.what().contains("root"), "what={}", err.what());
}

#[test]
fn fmt_lb1_root_covers_manifest() {
    let base = build_lb1_min_artifact();
    let r0 = root(&base);

    let mut m1 = base.clone();
    m1.manifest.tolerances[3] += 1;
    assert_ne!(root(&m1), r0);

    let mut m2 = base.clone();
    m2.manifest.crs = CrsCode("EPSG:3005".to_owned());
    assert_ne!(root(&m2), r0);

    let mut m3 = base;
    m3.manifest.grid_origin_mm = [1, 0];
    assert_ne!(root(&m3), r0);
}

#[test]
fn fmt_lb1_root_covers_every_table() {
    let base = build_lb1_min_artifact();
    let r0 = root(&base);
    let mut m = base.clone();
    m.tables.fuel_connectivity.push(FuelConnectivity {
        unit: UnitRef::Stand(StandId::new("S1").unwrap()),
        burnable_ppm: 500_000,
        component: 0,
    });
    assert_ne!(root(&m), r0);

    let mut m2 = base;
    m2.tables.knownness[0].topology = Known::Unknown(UnknownWhy::NoEvidence);
    assert_ne!(root(&m2), r0);
}

#[test]
fn fmt_lb1_root_excludes_amendment_result() {
    let base = build_lb1_min_sealed();
    let golden_amended = include_bytes!("golden/fmt_lb1/lb1_min_amended.bin");
    let fresh_amended = build_lb1_min_amended_sealed();
    assert_eq!(fresh_amended.bytes.as_slice(), golden_amended.as_slice());
    assert_eq!(fresh_amended.id, base.id);

    let mut decoded = decode(golden_amended, Some(base.id)).expect("decode amended");
    assert_eq!(decoded.amendment.as_ref().unwrap().result, base.id);
    assert_eq!(root(&decoded), base.id);
    decoded.amendment = None;
    assert_eq!(root(&decoded), base.id);

    // Wrong trailer result -> 130.
    let mut bad_amend = build_lb1_min_artifact();
    bad_amend.amendment = Some(LandbaseAmendment {
        base: base.id,
        ops: vec![AmendOp::AddTerrainTile(TileId { y: 0, x: 0 })],
        result: LandbaseId(Digest32([0xFF; 32])),
    });
    assert_ref130(&encode(&bad_amend).unwrap_err());
}

#[test]
fn fmt_lb1_root_preimage_exact() {
    let sealed = build_lb1_min_sealed();
    let mlen = u32::from_le_bytes(sealed.bytes[10..14].try_into().unwrap()) as usize;
    let mdigest = Digest32::derive(FMT_LB1_MANIFEST_DOMAIN, &sealed.bytes[14..14 + mlen]);
    let mut preimage = Vec::new();
    preimage.extend_from_slice(&FMT_LB1_VERSION.to_le_bytes());
    preimage.extend_from_slice(&34u32.to_le_bytes());
    for &key in &TABLE_KEYS {
        let (_, abs_off, tlen) = locate_table_slice(&sealed.bytes, key);
        let td = cas::root(&sealed.bytes[abs_off..abs_off + tlen]).expect("cas root");
        preimage.extend_from_slice(&(key.len() as u16).to_le_bytes());
        preimage.extend_from_slice(key.as_bytes());
        preimage.extend_from_slice(&td.0);
    }
    preimage.extend_from_slice(&mdigest.0);
    let expected = LandbaseId(Digest32::derive(FMT_LB1_ROOT_DOMAIN, &preimage));
    assert_eq!(sealed.id, expected);
}

#[test]
fn fmt_lb1_roundtrip_random() {
    let mut state: u64 = 0x5EED_0121_CAFE_BABE;
    let mut next_u64 = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state
    };
    let s1 = StandId::new("S1").unwrap();
    let s2 = StandId::new("S2").unwrap();
    let a = SmzId::new("A").unwrap();
    let b = SmzId::new("B").unwrap();
    for _ in 0..500 {
        let mut art = build_lb1_min_artifact();
        art.tables = Tables::empty();
        art.tables.dict_stand = vec![vec![], vec![s1.clone()], vec![s2.clone()]];
        art.tables.dict_smz = vec![
            vec![],
            vec![a.clone()],
            vec![a.clone(), b.clone()],
            vec![b.clone()],
        ];
        let tile_cells = 2 + (next_u64() % 7) as u16;
        art.manifest.tile_cells = u32::from(tile_cells);
        let n_tiles = 1 + (next_u64() % 3) as i32;
        for ty in 0..n_tiles {
            let tile = TileId { y: ty, x: 0 };
            let mut tatoms = Vec::new();
            let mut tsum: u64 = 0;
            let n_cells = 1 + (next_u64() % 3) as u16;
            for r in 0..n_cells.min(tile_cells) {
                let cell = CellId { tile, row: r, col: 0 };
                let n_atoms = 1 + (next_u64() % 4) as u16;
                let mut rem = 9_000_000u32;
                for idx in 0..n_atoms {
                    let area = if idx + 1 == n_atoms {
                        rem
                    } else {
                        let part = 1 + (next_u64() as u32) % (rem - u32::from(n_atoms - 1 - idx));
                        rem -= part;
                        part
                    };
                    let s_slot = if idx == 0 {
                        1 + (next_u64() % 2) as u32
                    } else {
                        (next_u64() % 3) as u32
                    };
                    let smz_slot = (next_u64() % 4) as u32;
                    tatoms.push(CoverageAtom {
                        cell,
                        idx,
                        slots: [s_slot, 0, smz_slot, 0, 0, 0],
                        area_cm2: area,
                    });
                }
                tsum += 9_000_000;
            }
            art.tables.atoms.push(TileAtomGroup {
                tile,
                atoms: tatoms,
            });
            art.tables.tile_sums.push(TileSumRow {
                tile,
                area_cm2: tsum,
            });
        }
        let s_a = encode(&art).expect("encode random");
        let s_b = encode(&art).expect("deterministic");
        assert_eq!(s_a, s_b);
        let back = decode(&s_a.bytes, Some(s_a.id)).expect("decode random");
        assert_eq!(back, art);
    }
}

#[test]
fn fmt_lb1_construction_order_invariant() {
    let canonical = build_lb1_min_sealed();
    let mut shuffled = build_lb1_min_artifact();
    shuffled.tables.atoms[0].atoms.reverse();
    shuffled.tables.coverage.reverse();
    shuffled.tables.footprints.reverse();
    shuffled.tables.areas.reverse();
    shuffled.tables.knownness.reverse();
    shuffled.tables.receipts.reverse();
    shuffled.tables.receipts[0].outputs.reverse();
    shuffled.tables.receipts[0].counts.reverse();
    let re = encode(&shuffled).expect("encode shuffled");
    assert_eq!(re.id, canonical.id);
    assert_eq!(re.bytes, canonical.bytes);
}

#[test]
fn fmt_lb1_mutation_corpus_never_panics() {
    let sealed = build_lb1_min_sealed();
    let mut state: u64 = 0xBAD0_1210_DEAD_BEEF;
    let n = sealed.bytes.len();
    for _ in 0..10_000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (state as usize) % n;
        let xor = ((state >> 32) as u8) | 1;
        let mut buf = sealed.bytes.clone();
        buf[pos] ^= xor;
        match decode(&buf, Some(sealed.id)) {
            Ok(_) => {}
            Err(e) => assert_ref130(&e),
        }
    }
}
