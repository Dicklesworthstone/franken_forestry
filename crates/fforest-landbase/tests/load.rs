//! `BD-122` integration, property, metamorphic, mutation, and §13.6 refusal-row test suite
//! covering `fforest_landbase::load`, `INV-LB-1` (`C1`–`C4`), `INV-LB-2` two-area separation,
//! and the 8 completed §13.6 refusal rows.

mod common;

use common::{
    build_lb1_min_amended_sealed, build_lb1_min_artifact, build_lb1_min_sealed,
    locate_table_slice, reseal_table_digest,
};
use fforest_core::canonical;
use fforest_core::ids::{
    AoaId, CellId, Digest32, LandbaseId, ParcelId, RoleId, SmzId, StandId, TileId, VerbId,
};
use fforest_core::refusal::{
    ArgName, ExitCode, InputNeed, REF_130, REF_131, REF_132, REF_134, REF_135, REF_136, REF_138,
    REF_157, Refusal, RefusalCode, row as refusal_row,
};
use fforest_core::units::{EvidenceClass, ExactQty, Known, UnknownWhy};
use fforest_landbase::{
    AreaGis, AreaRow, Coverage, CoverageAtom, Producer, Tables, TileAtomGroup, TileSumRow,
    UNIT_SQUARE_METRE, UnitRef, aoa_for_landbase, area_bound, check_area_gis_class, encode,
    encode_structural, load,
};

fn assert_130(e: &Refusal) {
    assert_eq!(e.code(), REF_130, "expected REF_130, got {e:?}");
    assert_eq!(e.exit(), ExitCode(8));
    // Verify canonical P-8 round-trip of structured refusal envelope.
    let p8 = canonical::to_bytes(e).expect("refusal P-8");
    let back: Refusal = canonical::from_bytes(&p8).expect("decode refusal P-8");
    assert_eq!(&back, e);
}

fn assert_134(e: &Refusal) {
    assert_eq!(e.code(), REF_134, "expected REF_134, got {e:?}");
    assert_eq!(e.exit(), ExitCode(3));
    let p8 = canonical::to_bytes(e).expect("refusal P-8");
    let back: Refusal = canonical::from_bytes(&p8).expect("decode refusal P-8");
    assert_eq!(&back, e);
}

#[test]
fn load_rejects_bad_root() {
    let sealed = build_lb1_min_sealed();
    let other = LandbaseId(Digest32([0x55; 32]));
    let err = load(&sealed.bytes, &other).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("root"), "what={}", err.what());

    // One-byte canonical change in manifest ("0.0.0-fixture" -> "0.0.1-fixture") with original id.
    let mut mutated = sealed.bytes.clone();
    let needle = b"0.0.0-fixture";
    let pos = mutated
        .windows(needle.len())
        .position(|w| w == needle)
        .expect("producer version in manifest");
    mutated[pos + 4] = b'1';
    let err2 = load(&mutated, &sealed.id).unwrap_err();
    assert_130(&err2);
    assert!(err2.what().contains("root"), "what={}", err2.what());
}

#[test]
fn inv_lb1_planted_leak_refused() {
    let mut leak = build_lb1_min_artifact();
    leak.tables.atoms[0].atoms[0].area_cm2 = 8_999_984;
    let sealed = encode_structural(&leak).expect("structural encode");
    let err = load(&sealed.bytes, &sealed.id).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("C1"), "what={}", err.what());
    assert!(err.what().contains("9000000"), "what={}", err.what());
    assert!(err.what().contains("8999999"), "what={}", err.what());
    assert!(
        err.where_().as_str().contains("tile=0,0/cell=0,0"),
        "where={}",
        err.where_().as_str()
    );
    assert!(
        err.fix_hint().contains("FforestGeo:0.0.0-fixture"),
        "hint={}",
        err.fix_hint()
    );
}

#[test]
fn area_gis_legal_never_merged() {
    // (1) Valid fixture loads; area_gis(S1) is an AreaGis fact (no area_legal method — compile_fail in lib.rs).
    let sealed = build_lb1_min_sealed();
    let lb = load(&sealed.bytes, &sealed.id).expect("load");
    let s1 = UnitRef::Stand(StandId::new("S1").unwrap());
    let Known::Is(ag) = lb.area_gis(&s1) else {
        panic!("expected Known::Is");
    };
    assert_eq!(ag.class, EvidenceClass::Derived);
    assert_eq!(ag.area.mantissa, 9_000_000);

    // (2) Assertion -> 134 (both via check_area_gis_class and encode).
    let geo = Producer::FforestGeo {
        version: "0.0.0-fixture".to_owned(),
    };
    let oracle = Producer::ExternalOracle {
        tool: "gdal".to_owned(),
        version: "3.9.0".to_owned(),
    };
    assert_134(&check_area_gis_class(&geo, &sealed.id, &EvidenceClass::Assertion).unwrap_err());
    let mut bad_a = build_lb1_min_artifact();
    bad_a.tables.areas[0].area.class = EvidenceClass::Assertion;
    assert_134(&encode(&bad_a).unwrap_err());

    // (3) Elicited -> 134.
    assert_134(&check_area_gis_class(&geo, &sealed.id, &EvidenceClass::Elicited).unwrap_err());
    let mut bad_e = build_lb1_min_artifact();
    bad_e.tables.areas[0].area.class = EvidenceClass::Elicited;
    assert_134(&encode(&bad_e).unwrap_err());

    // (4) FforestGeo artifact whose class is Transferred -> 134 at load.
    let mut geo_tx = build_lb1_min_artifact();
    geo_tx.tables.areas[0].area.class = EvidenceClass::Transferred {
        aoa: AoaId(Digest32([0; 32])),
    };
    let s_gt = encode(&geo_tx).expect("encode tag 1");
    assert_134(&load(&s_gt.bytes, &s_gt.id).unwrap_err());

    // (5) ExternalOracle artifact with Derived -> 134; Transferred with another artifact's aoa -> 134.
    let mut orc_der = build_lb1_min_artifact();
    orc_der.manifest.producer = oracle.clone();
    let s_od = encode(&orc_der).expect("encode tag 0");
    assert_134(&load(&s_od.bytes, &s_od.id).unwrap_err());
    let wrong_aoa = aoa_for_landbase(&LandbaseId(Digest32([0x77; 32])));
    assert_134(
        &check_area_gis_class(
            &oracle,
            &sealed.id,
            &EvidenceClass::Transferred { aoa: wrong_aoa },
        )
        .unwrap_err(),
    );
}

#[test]
fn area_gis_derived_with_bound() {
    let sealed = build_lb1_min_sealed();
    let lb = load(&sealed.bytes, &sealed.id).expect("load");
    let s1 = UnitRef::Stand(StandId::new("S1").unwrap());
    let Known::Is(ag) = lb.area_gis(&s1) else {
        panic!("expected area");
    };
    assert_eq!(ag.class, EvidenceClass::Derived);
    assert_eq!(ag.area, ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE));
    assert_eq!(ag.bound, ExactQty::new(1_801, 4, UNIT_SQUARE_METRE));
    assert_eq!(ag.bound, area_bound(&ag.area, 100));

    // Bound of 0 (missing) -> 130.
    let mut zero_b = build_lb1_min_artifact();
    zero_b.tables.areas[0].area.bound = ExactQty::new(0, 4, UNIT_SQUARE_METRE);
    let sz = encode(&zero_b).expect("encode");
    assert_130(&load(&sz.bytes, &sz.id).unwrap_err());

    // Area 1 cm² off Σ atoms -> 130.
    let mut off_a = build_lb1_min_artifact();
    off_a.tables.areas[0].area.area = ExactQty::new(8_999_999, 4, UNIT_SQUARE_METRE);
    let sa = encode(&off_a).expect("encode");
    assert_130(&load(&sa.bytes, &sa.id).unwrap_err());
}

#[test]
fn area_legal_assertion_or_elicited() {
    let id = build_lb1_min_sealed().id;
    let p = Producer::FforestGeo {
        version: "0.0.0-fixture".to_owned(),
    };
    assert_134(&check_area_gis_class(&p, &id, &EvidenceClass::Assertion).unwrap_err());
    assert_134(&check_area_gis_class(&p, &id, &EvidenceClass::Elicited).unwrap_err());
}

#[test]
fn oracle_area_gis_transferred() {
    let mut a = build_lb1_min_artifact();
    a.manifest.producer = Producer::ExternalOracle {
        tool: "gdal".to_owned(),
        version: "3.9.0".to_owned(),
    };
    for row in &mut a.tables.areas {
        row.area.class = EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0; 32])),
        };
    }
    let sealed = encode(&a).expect("encode oracle");
    let lb = load(&sealed.bytes, &sealed.id).expect("load oracle");
    let expected_aoa = aoa_for_landbase(&sealed.id);
    let s1 = UnitRef::Stand(StandId::new("S1").unwrap());
    let Known::Is(ag) = lb.area_gis(&s1) else {
        panic!("expected area");
    };
    assert_eq!(ag.class, EvidenceClass::Transferred { aoa: expected_aoa });
    assert!(lb.owns_oracle_aoa(expected_aoa));
    assert!(!lb.owns_oracle_aoa(AoaId(Digest32([0x12; 32]))));

    // Derived under ExternalOracle -> 134.
    a.tables.areas[0].area.class = EvidenceClass::Derived;
    let bad = encode(&a).expect("encode");
    assert_134(&load(&bad.bytes, &bad.id).unwrap_err());
}

#[test]
fn nonzero_pad_refuses_130() {
    let mut sealed = build_lb1_min_sealed();
    let (_, fi_off, _) = locate_table_slice(&sealed.bytes, "face_incidence");
    sealed.bytes[fi_off + 6 + 34] = 1;
    let nr = reseal_table_digest(&mut sealed.bytes, "face_incidence");
    assert_130(&load(&sealed.bytes, &nr).unwrap_err());
}

#[test]
fn missing_table_key_refuses_130() {
    let sealed = build_lb1_min_sealed();
    let mlen = u32::from_le_bytes(sealed.bytes[10..14].try_into().unwrap()) as usize;
    let mut dropped = sealed.bytes.clone();
    dropped[14 + mlen..18 + mlen].copy_from_slice(&33u32.to_le_bytes());
    assert_130(&load(&dropped, &sealed.id).unwrap_err());

    let mut extra = sealed.bytes.clone();
    extra[14 + mlen..18 + mlen].copy_from_slice(&35u32.to_le_bytes());
    assert_130(&load(&extra, &sealed.id).unwrap_err());
}

#[test]
fn load_fills_area_aoa() {
    let mut a = build_lb1_min_artifact();
    a.manifest.producer = Producer::ExternalOracle {
        tool: "gdal".to_owned(),
        version: "3.9.0".to_owned(),
    };
    for r in &mut a.tables.areas {
        r.area.class = EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0xEE; 32])), // omitted on wire, filled from expected on load
        };
    }
    let sealed = encode(&a).expect("encode");
    let lb = load(&sealed.bytes, &sealed.id).expect("load");
    let expected_aoa = AoaId(Digest32::derive("FMT-LB-1/aoa", &sealed.id.0.0));
    for r in &lb.tables().areas {
        assert_eq!(r.area.class, EvidenceClass::Transferred { aoa: expected_aoa });
    }
}

#[test]
fn manifest_tolerances_four_parse() {
    let sealed = build_lb1_min_sealed();
    let lb = load(&sealed.bytes, &sealed.id).expect("load");
    assert_eq!(lb.manifest().tolerances[3], 250);

    // Three tolerance entries in manifest JSON -> 130.
    let needle = b"\"tolerances\":[10,5,100,250]";
    let repl = b"\"tolerances\":[10,5,100]";
    let pos = sealed
        .bytes
        .windows(needle.len())
        .position(|w| w == needle)
        .expect("tolerances in P-8 manifest");
    let old_mlen = u32::from_le_bytes(sealed.bytes[10..14].try_into().unwrap()) as usize;
    let new_mlen = old_mlen - (needle.len() - repl.len());
    let mut bad = Vec::new();
    bad.extend_from_slice(&sealed.bytes[..10]);
    bad.extend_from_slice(&(new_mlen as u32).to_le_bytes());
    bad.extend_from_slice(&sealed.bytes[14..pos]);
    bad.extend_from_slice(repl);
    bad.extend_from_slice(&sealed.bytes[pos + needle.len()..]);
    assert_130(&load(&bad, &sealed.id).unwrap_err());
}

#[test]
fn load_trailer_result_mismatch_refused() {
    let amended = build_lb1_min_amended_sealed();
    let mut bad = amended.bytes.clone();
    // Flip a hex char inside the trailer's "result" digest.
    let needle = b"\"result\":\"";
    let pos = bad
        .windows(needle.len())
        .position(|w| w == needle)
        .expect("result in trailer")
        + needle.len();
    bad[pos] = if bad[pos] == b'0' { b'1' } else { b'0' };
    let err = load(&bad, &amended.id).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("trailer"), "what={}", err.what());
}

#[test]
fn load_fills_footprint_landbase() {
    let sealed = build_lb1_min_sealed();
    let lb = load(&sealed.bytes, &sealed.id).expect("load");
    assert_eq!(lb.tables().openings.len(), 1);
    assert_eq!(lb.tables().openings[0].footprint.landbase, sealed.id);
}

#[test]
fn load_knownness_absent_unit_unknown() {
    let sealed = build_lb1_min_sealed();
    let lb = load(&sealed.bytes, &sealed.id).expect("load");
    let absent = UnitRef::Parcel(ParcelId::new("P99").unwrap());
    let k = lb.knownness(&absent);
    assert_eq!(k.terrain, Known::Unknown(UnknownWhy::NoEvidence));
    assert_eq!(k.openings, Known::Unknown(UnknownWhy::NoEvidence));
    assert_eq!(k.topology, Known::Unknown(UnknownWhy::NoEvidence));
}

#[test]
fn load_check_order_digest_before_inv_lb1() {
    let mut leak = build_lb1_min_artifact();
    leak.tables.atoms[0].atoms[0].area_cm2 = 8_999_984;
    let mut sealed = encode_structural(&leak).expect("encode");
    // Flip a data byte inside tile_sums without updating its digest.
    let (_, ts_off, _) = locate_table_slice(&sealed.bytes, "tile_sums");
    sealed.bytes[ts_off + 6 + 8] ^= 0x01;
    let err = load(&sealed.bytes, &sealed.id).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("table digest"), "what={}", err.what());
}

#[test]
fn load_check_order_key_before_inv_lb1() {
    let mut leak = build_lb1_min_artifact();
    leak.tables.atoms[0].atoms[0].area_cm2 = 8_999_984;
    let mut sealed = encode_structural(&leak).expect("encode");
    // Swap the 2 rows of areas (both fixed and heap) so encoding is valid, key order fails.
    let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "areas");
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
    let err = load(&sealed.bytes, &nr).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("key order"), "what={}", err.what());
}

#[test]
fn load_check_order_encoding_before_inv_lb1() {
    let mut leak = build_lb1_min_artifact();
    leak.tables.atoms[0].atoms[0].area_cm2 = 8_999_984;
    let mut sealed = encode_structural(&leak).expect("encode");
    let (_, abs_off, _) = locate_table_slice(&sealed.bytes, "atoms");
    sealed.bytes[abs_off + 28 + 6] = 1; // nonzero reserved u16
    let nr = reseal_table_digest(&mut sealed.bytes, "atoms");
    let err = load(&sealed.bytes, &nr).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("encoding"), "what={}", err.what());
}

#[test]
fn inv_lb1_coverage_row_mismatch_refused() {
    let mut a = build_lb1_min_artifact();
    a.tables.coverage[0].area_cm2 = 8_999_999;
    let s = encode(&a).expect("encode");
    let err = load(&s.bytes, &s.id).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("C2"), "what={}", err.what());
}

#[test]
fn inv_lb1_missing_coverage_row_refused() {
    let mut a = build_lb1_min_artifact();
    a.tables.coverage.pop();
    let s = encode(&a).expect("encode");
    let err = load(&s.bytes, &s.id).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("C2"), "what={}", err.what());
}

#[test]
fn inv_lb1_zero_coverage_row_refused() {
    let mut a = build_lb1_min_artifact();
    a.tables.coverage.push(Coverage {
        cell: CellId {
            tile: TileId { y: 0, x: 0 },
            row: 0,
            col: 1,
        },
        unit: UnitRef::Smz(SmzId::new("A").unwrap()),
        area_cm2: 0,
    });
    let s = encode(&a).expect("encode");
    let err = load(&s.bytes, &s.id).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("C2"), "what={}", err.what());
}

#[test]
fn inv_lb1_unit_total_mismatch_refused() {
    let mut a = build_lb1_min_artifact();
    a.tables.areas[0].area.area = ExactQty::new(8_999_999, 4, UNIT_SQUARE_METRE);
    let s = encode(&a).expect("encode");
    let err = load(&s.bytes, &s.id).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("C3"), "what={}", err.what());
}

#[test]
fn inv_lb1_tile_sum_mismatch_refused() {
    let mut a = build_lb1_min_artifact();
    a.tables.tile_sums[0].area_cm2 = 17_999_999;
    let s = encode(&a).expect("encode");
    let err = load(&s.bytes, &s.id).unwrap_err();
    assert_130(&err);
    assert!(err.what().contains("C4"), "what={}", err.what());

    // Stored cell missing its no-data atom -> 130 C1.
    let mut missing_nd = build_lb1_min_artifact();
    missing_nd.tables.atoms[0].atoms[4].area_cm2 = 3_999_900;
    let s2 = encode_structural(&missing_nd).expect("encode");
    let err2 = load(&s2.bytes, &s2.id).unwrap_err();
    assert_130(&err2);
    assert!(err2.what().contains("C1"), "what={}", err2.what());
}

#[test]
fn inv_lb1_overlap_counted_once() {
    let sealed = build_lb1_min_sealed();
    let lb = load(&sealed.bytes, &sealed.id).expect("load");
    let c0 = CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col: 0,
    };
    assert_eq!(lb.unit_atom_area_cm2(&UnitRef::Smz(SmzId::new("A").unwrap())), 10);
    assert_eq!(lb.unit_atom_area_cm2(&UnitRef::Smz(SmzId::new("B").unwrap())), 10);
    assert_eq!(lb.layer_union_cm2(c0, 2), Known::Is(15));
}

#[test]
fn inv_lb1_no_data_atom_counts_toward_cell() {
    let mut a = build_lb1_min_artifact();
    let c1 = CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col: 1,
    };
    a.tables.atoms[0].atoms[5].area_cm2 = 4_999_900;
    a.tables.atoms[0].atoms.push(CoverageAtom {
        cell: c1,
        idx: 2,
        slots: [0; 6],
        area_cm2: 100,
    });
    a.tables.coverage[3].area_cm2 = 8_999_900;
    let q = ExactQty::new(8_999_900, 4, UNIT_SQUARE_METRE);
    a.tables.areas[1].area = AreaGis {
        area: q,
        bound: area_bound(&q, 100),
        class: EvidenceClass::Derived,
    };
    let s = encode(&a).expect("encode with no-data atom");
    let lb = load(&s.bytes, &s.id).expect("load with no-data atom");
    assert_eq!(
        lb.area_gis(&UnitRef::Stand(StandId::new("S2").unwrap())),
        Known::Is(a.tables.areas[1].area.clone())
    );
}

#[test]
fn inv_lb1_u64_tile_sum() {
    // Full 1,024 x 1,024 synthetic tile -> 9,437,184,000,000 cm² (> u32::MAX).
    let tile = TileId { y: 0, x: 0 };
    let s1 = StandId::new("S1").unwrap();
    let mut a = build_lb1_min_artifact();
    a.manifest.tile_cells = 1_024;
    a.tables = Tables::empty();
    a.tables.dict_stand = vec![vec![], vec![s1.clone()]];
    let n_cells = 1_024usize * 1_024;
    let mut atoms = Vec::with_capacity(n_cells);
    let mut cov = Vec::with_capacity(n_cells);
    for row in 0..1_024u16 {
        for col in 0..1_024u16 {
            let cell = CellId { tile, row, col };
            atoms.push(CoverageAtom {
                cell,
                idx: 0,
                slots: [1, 0, 0, 0, 0, 0],
                area_cm2: 9_000_000,
            });
            cov.push(Coverage {
                cell,
                unit: UnitRef::Stand(s1.clone()),
                area_cm2: 9_000_000,
            });
        }
    }
    let total: u64 = 9_437_184_000_000;
    let q = ExactQty::new(i128::from(total), 4, UNIT_SQUARE_METRE);
    a.tables.atoms = vec![TileAtomGroup { tile, atoms }];
    a.tables.coverage = cov;
    a.tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: total,
    }];
    a.tables.areas = vec![AreaRow {
        unit: UnitRef::Stand(s1),
        area: AreaGis {
            area: q,
            bound: area_bound(&q, 100),
            class: EvidenceClass::Derived,
        },
    }];
    let sealed = encode(&a).expect("encode full 1024x1024 tile");
    let lb = load(&sealed.bytes, &sealed.id).expect("load full 1024x1024 tile");
    assert_eq!(lb.tile_sum(tile), Some(9_437_184_000_000));
}

#[test]
fn load_never_panics_on_mutations() {
    let sealed = build_lb1_min_sealed();
    let mut state: u64 = 0x1220_ABCD_0123_4567;
    let n = sealed.bytes.len();
    for _ in 0..10_000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (state as usize) % n;
        let xor = ((state >> 32) as u8) | 1;
        let mut buf = sealed.bytes.clone();
        buf[pos] ^= xor;
        match load(&buf, &sealed.id) {
            Ok(_) => {}
            Err(e) => assert!(
                e.code() == REF_130 || e.code() == REF_134,
                "unexpected code {:?}",
                e.code()
            ),
        }
    }
}

#[test]
fn refusal_rows_present() {
    let expected = [
        (REF_130, "LandbaseNotConserved", 8u8, false, None, "recompile the named tile; report the producer"),
        (REF_131, "InvalidGeometry", 3, false, None, "fix at source and re-admit; never auto-fixed"),
        (REF_132, "UnregisteredCrs", 3, false, None, "supply a registered EPSG code or use the oracle lane"),
        (REF_134, "AreaClassMerge", 3, false, None, "keep both; reconcile by an explicit Assertion"),
        (
            REF_135,
            "AmendmentBaseStale",
            6,
            true,
            Some("fforest landbase amend <current-id> --ops {ops}"),
            "amend against the current id",
        ),
        (
            REF_136,
            "TopologyUnknown",
            3,
            false,
            Some("fforest landbase amend <id> --ops {ops}"),
            "supply owner cut records as ops in an FMT-LBAMEND-1 file, or accept the block",
        ),
        (
            REF_138,
            "TerrainSubgridMissing",
            3,
            false,
            Some("fforest landbase amend <id> --ops {ops}"),
            "add an AddTerrainTile op for the sparse 10 m tile",
        ),
        (
            REF_157,
            "VerticalReferenceMismatch",
            3,
            false,
            None,
            "supply an admitted VerticalRef (NAVD88/CGVD2013 with units, and the epoch its registries/crs.toml row declares) or compile an explicit registered vertical operation",
        ),
    ];
    for (code, name, exit, retryable, expected_fix_cmd, hint) in expected {
        let r = refusal_row(code).expect("completed §13.6 row");
        assert_eq!(r.name, name);
        assert_eq!(r.exit, ExitCode(exit));
        assert_eq!(r.retryable, retryable);
        assert_eq!(r.retry_after_s, None);
        assert_eq!(r.fix_cmd.as_deref(), expected_fix_cmd);
        assert_eq!(r.docs.0, format!("robot-docs#{code}"));
        assert_eq!(r.fix_hint, hint);
        assert!(r.alternatives.is_empty());
        assert_eq!(r.owner, "13.6");
        let built = Refusal::at(code, "landbase.check").expect("build refusal");
        assert_eq!(built.fix_cmd(), None);
        let p8 = canonical::to_bytes(&built).expect("p8");
        let back: Refusal = canonical::from_bytes(&p8).expect("decode p8");
        assert_eq!(back, built);
    }
    // 131 requires Role(fforest-mirror, data mirror).
    let r131 = Refusal::at(REF_131, "landbase.geom").unwrap();
    assert_eq!(
        r131.requires_input(),
        &[InputNeed::Role {
            role: RoleId("fforest-mirror".into()),
            verb: VerbId("data mirror".into()),
        }]
    );
    // 158 was completed in BD-134 (UnsupportedSourceEncoding, exit 3); 159 completed in BD-141
    // (ProducerFrozen, exit 3); retired 133 and 137 have no live row.
    assert!(refusal_row(RefusalCode(133)).is_none());
    assert!(refusal_row(RefusalCode(137)).is_none());
    let r158 = refusal_row(RefusalCode(158)).expect("BD-134 completed FFOREST-REF-158");
    assert_eq!(r158.exit, ExitCode(3));
    assert!(!r158.retryable);
    assert_eq!(r158.docs.0, "robot-docs#FFOREST-REF-158");
    let r159 = refusal_row(RefusalCode(159)).expect("BD-141 completed FFOREST-REF-159");
    assert_eq!(r159.exit, ExitCode(3));
    assert!(!r159.retryable);
    assert_eq!(r159.docs.0, "robot-docs#FFOREST-REF-159");
    assert_eq!(r159.fix_cmd, None);
}

#[test]
fn refusal_render_below_m1() {
    let expected_arg = InputNeed::Arg {
        name: ArgName("--ops".into()),
        kind: None,
    };
    for code in [REF_135, REF_136, REF_138] {
        let r = Refusal::at(code, "landbase.amend").expect("build");
        assert_eq!(r.fix_cmd(), None);
        assert_eq!(r.requires_input(), std::slice::from_ref(&expected_arg));
    }
    let r136 = Refusal::at(REF_136, "landbase.topology").unwrap();
    assert_eq!(
        r136.fix_hint(),
        "supply owner cut records as ops in an FMT-LBAMEND-1 file, or accept the block"
    );
}

#[test]
fn inv_lb1_random_artifacts() {
    let mut state: u64 = 0x5EED_0122_1234_5678;
    let mut next_u64 = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state
    };
    let s1 = StandId::new("S1").unwrap();
    let s2 = StandId::new("S2").unwrap();
    let p1 = ParcelId::new("P1").unwrap();
    let a = SmzId::new("A").unwrap();
    let b = SmzId::new("B").unwrap();

    for _ in 0..500 {
        let mut art = build_lb1_min_artifact();
        art.manifest.tile_cells = 4;
        art.tables = Tables::empty();
        art.tables.dict_stand = vec![vec![], vec![s1.clone()], vec![s2.clone()]];
        art.tables.dict_parcel = vec![vec![], vec![p1.clone()]];
        art.tables.dict_smz = vec![
            vec![],
            vec![a.clone()],
            vec![a.clone(), b.clone()],
            vec![b.clone()],
        ];
        let tile = TileId { y: 0, x: 0 };
        let mut atoms = Vec::new();
        let mut cov = Vec::new();
        let mut tot_s1 = 0u64;
        let mut tot_s2 = 0u64;
        let mut tot_p1 = 0u64;
        let n_cells = 2 + (next_u64() % 2) as u16;
        for col in 0..n_cells {
            let cell = CellId { tile, row: 0, col };
            let n_atoms = 2 + (next_u64() % 3) as u16;
            let mut rem = 9_000_000u32;
            let mut cs1 = 0u32;
            let mut cs2 = 0u32;
            let mut cp1 = 0u32;
            let mut ca = 0u32;
            let mut cb = 0u32;
            for idx in 0..n_atoms {
                let area = if idx + 1 == n_atoms {
                    rem
                } else {
                    let part = 2 + (next_u64() as u32) % (rem - 2 * u32::from(n_atoms - 1 - idx));
                    rem -= part;
                    part
                };
                let (ss, ps, ms) = if idx == 0 {
                    (1 + (next_u64() % 2) as u32, (next_u64() % 2) as u32, (next_u64() % 4) as u32)
                } else if idx + 1 == n_atoms && (next_u64() % 2 == 0) {
                    (0, 0, 0) // explicit no-data atom
                } else {
                    ((next_u64() % 3) as u32, (next_u64() % 2) as u32, (next_u64() % 4) as u32)
                };
                if ss == 1 { cs1 += area; }
                if ss == 2 { cs2 += area; }
                if ps == 1 { cp1 += area; }
                if ms == 1 || ms == 2 { ca += area; }
                if ms == 2 || ms == 3 { cb += area; }
                atoms.push(CoverageAtom {
                    cell,
                    idx,
                    slots: [ss, ps, ms, 0, 0, 0],
                    area_cm2: area,
                });
            }
            if cs1 > 0 { cov.push(Coverage { cell, unit: UnitRef::Stand(s1.clone()), area_cm2: cs1 }); tot_s1 += u64::from(cs1); }
            if cs2 > 0 { cov.push(Coverage { cell, unit: UnitRef::Stand(s2.clone()), area_cm2: cs2 }); tot_s2 += u64::from(cs2); }
            if cp1 > 0 { cov.push(Coverage { cell, unit: UnitRef::Parcel(p1.clone()), area_cm2: cp1 }); tot_p1 += u64::from(cp1); }
            if ca > 0 { cov.push(Coverage { cell, unit: UnitRef::Smz(a.clone()), area_cm2: ca }); }
            if cb > 0 { cov.push(Coverage { cell, unit: UnitRef::Smz(b.clone()), area_cm2: cb }); }
        }
        art.tables.atoms = vec![TileAtomGroup { tile, atoms }];
        art.tables.coverage = cov;
        art.tables.tile_sums = vec![TileSumRow {
            tile,
            area_cm2: u64::from(n_cells) * 9_000_000,
        }];
        for (unit, tot) in [
            (UnitRef::Stand(s1.clone()), tot_s1),
            (UnitRef::Stand(s2.clone()), tot_s2),
            (UnitRef::Parcel(p1.clone()), tot_p1),
        ] {
            if tot > 0 {
                let q = ExactQty::new(i128::from(tot), 4, UNIT_SQUARE_METRE);
                art.tables.areas.push(AreaRow {
                    unit,
                    area: AreaGis {
                        area: q,
                        bound: area_bound(&q, 100),
                        class: EvidenceClass::Derived,
                    },
                });
            }
        }
        let s = encode(&art).expect("encode valid random");
        assert!(load(&s.bytes, &s.id).is_ok());

        // Move 1 cm² from cell 0 atom 0 to last cell's last atom -> 130 naming cell (0, 0).
        let mut shifted = art;
        shifted.tables.atoms[0].atoms[0].area_cm2 -= 1;
        let last = shifted.tables.atoms[0].atoms.len() - 1;
        shifted.tables.atoms[0].atoms[last].area_cm2 += 1;
        let s_bad = encode_structural(&shifted).expect("encode shifted");
        let err = load(&s_bad.bytes, &s_bad.id).unwrap_err();
        assert_130(&err);
        assert!(err.what().contains("C1"));
        assert!(err.where_().as_str().contains("tile=0,0/cell=0,0"));
    }
}

#[test]
fn load_order_invariant() {
    let s1 = build_lb1_min_sealed();
    let lb1 = load(&s1.bytes, &s1.id).expect("load 1");
    let mut shuffled = build_lb1_min_artifact();
    shuffled.tables.atoms[0].atoms.reverse();
    shuffled.tables.coverage.reverse();
    shuffled.tables.areas.reverse();
    shuffled.tables.footprints.reverse();
    shuffled.tables.knownness.reverse();
    let s2 = encode(&shuffled).expect("encode 2");
    let lb2 = load(&s2.bytes, &s2.id).expect("load 2");
    assert_eq!(s1.id, s2.id);
    assert_eq!(lb1, lb2);
}
