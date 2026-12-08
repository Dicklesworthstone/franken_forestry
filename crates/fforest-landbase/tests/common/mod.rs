//! Shared canonical `lb1_min` fixture builder for `BD-121` and `BD-122` tests and probes.
#![allow(dead_code)]

use fforest_core::ids::{
    CellId, Digest32, EvidenceRef, LandbaseId, SmzId, StandId, TileId,
};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, RuleEditionId, UnknownWhy};
use fforest_landbase::{
    AmendOp, AreaGis, AreaRow, Coverage, CoverageAtom, CrsCode, FaceId, FaceIncidence,
    FootprintRow, Knownness, LandbaseAmendment, LandbaseArtifact, LandbaseManifest,
    LocalMetricSpec, OpeningKind, OpeningRecord, Producer, Sealed, StageReceipt, Tables,
    TileAtomGroup, TileSumRow, UNIT_SQUARE_METRE, UnitRef, VerticalRef, area_bound,
    compute_table_digests, encode,
};

/// `1984-01-01T00:00:00Z` in Unix microseconds (`(14 * 365 + 3) * 86_400 * 1_000_000`).
pub const HORIZON_1984_US: i64 = 441_763_200_000_000;

pub fn build_lb1_min_artifact() -> LandbaseArtifact {
    let tile = TileId { y: 0, x: 0 };
    let c0 = CellId { tile, row: 0, col: 0 };
    let c1 = CellId { tile, row: 0, col: 1 };
    let s1 = StandId::new("S1").expect("S1");
    let s2 = StandId::new("S2").expect("S2");
    let smz_a = SmzId::new("A").expect("A");
    let smz_b = SmzId::new("B").expect("B");
    let horizon = ForestTime::from_micros(HORIZON_1984_US);
    let tolerances = [10u32, 5, 100, 250];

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
        tile_cells: 2,
        terrain_subgrid_m: None,
        convergence: vec![(tile, 0)],
        inputs: Vec::new(),
        producer: Producer::FforestGeo {
            version: "0.0.0-fixture".to_owned(),
        },
        grid_origin_mm: [0, 0],
        transforms: Vec::new(),
        tolerances,
        horizon_start: horizon,
    };

    let atoms_vec = vec![
        CoverageAtom {
            cell: c0,
            idx: 0,
            slots: [1, 0, 0, 0, 0, 0],
            area_cm2: 8_999_985,
        },
        CoverageAtom {
            cell: c0,
            idx: 1,
            slots: [1, 0, 1, 0, 0, 0],
            area_cm2: 5,
        },
        CoverageAtom {
            cell: c0,
            idx: 2,
            slots: [1, 0, 2, 0, 0, 0],
            area_cm2: 5,
        },
        CoverageAtom {
            cell: c0,
            idx: 3,
            slots: [1, 0, 3, 0, 0, 0],
            area_cm2: 5,
        },
        CoverageAtom {
            cell: c1,
            idx: 0,
            slots: [2, 0, 0, 0, 0, 0],
            area_cm2: 4_000_000,
        },
        CoverageAtom {
            cell: c1,
            idx: 1,
            slots: [2, 0, 0, 0, 0, 0],
            area_cm2: 5_000_000,
        },
    ];

    let f_c0: Vec<FaceId> = (0..4)
        .map(|idx| FaceId::new(c0, idx).expect("face"))
        .collect();
    let f_c1_0 = FaceId::new(c1, 0).expect("face");
    let f_c1_1 = FaceId::new(c1, 1).expect("face");

    let fp_s1 = FootprintRow::exact(
        vec![(c0, 0), (c0, 1), (c0, 2), (c0, 3)],
        f_c0.clone(),
    );
    let fp_s2 = FootprintRow::exact(vec![(c1, 0), (c1, 1)], vec![f_c1_0, f_c1_1]);
    let fp_open = FootprintRow::exact(vec![(c0, 0)], vec![f_c0[0]]);

    let placeholder_lb = LandbaseId(Digest32([0; 32]));
    let q_cell = ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE);
    let b_cell = area_bound(&q_cell, tolerances[2]);
    assert_eq!(b_cell.mantissa, 1_801);

    let mut tables = Tables::empty();
    tables.dict_stand = vec![vec![], vec![s1.clone()], vec![s2.clone()]];
    tables.dict_smz = vec![
        vec![],
        vec![smz_a.clone()],
        vec![smz_a.clone(), smz_b.clone()],
        vec![smz_b.clone()],
    ];
    tables.atoms = vec![TileAtomGroup {
        tile,
        atoms: atoms_vec,
    }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: 18_000_000,
    }];
    tables.coverage = vec![
        Coverage {
            cell: c0,
            unit: UnitRef::Stand(s1.clone()),
            area_cm2: 9_000_000,
        },
        Coverage {
            cell: c0,
            unit: UnitRef::Smz(smz_a),
            area_cm2: 10,
        },
        Coverage {
            cell: c0,
            unit: UnitRef::Smz(smz_b),
            area_cm2: 10,
        },
        Coverage {
            cell: c1,
            unit: UnitRef::Stand(s2.clone()),
            area_cm2: 9_000_000,
        },
    ];
    tables.face_incidence = vec![FaceIncidence {
        a: f_c1_0,
        b: f_c1_1,
        shared_edge_mm: 0,
        corner_contact: true,
        gap_mm: 0,
        bearing_ddeg: None,
        edition: RuleEditionId("fixture-edition".to_owned()),
    }];
    tables.footprints = vec![fp_s1, fp_s2, fp_open.clone()];
    tables.openings = vec![OpeningRecord {
        unit: UnitRef::Stand(s1.clone()),
        footprint: fp_open.to_ref(placeholder_lb),
        opened_at: Known::Unknown(UnknownWhy::Unrecorded),
        kind: OpeningKind::VerifiedClearcut,
        evidence: EvidenceRef {
            digest: Digest32([0x11; 32]),
        },
    }];
    tables.areas = vec![
        AreaRow {
            unit: UnitRef::Stand(s1.clone()),
            area: AreaGis {
                area: q_cell,
                bound: b_cell,
                class: EvidenceClass::Derived,
            },
        },
        AreaRow {
            unit: UnitRef::Stand(s2.clone()),
            area: AreaGis {
                area: q_cell,
                bound: b_cell,
                class: EvidenceClass::Derived,
            },
        },
    ];
    tables.knownness = vec![
        Knownness {
            unit: UnitRef::Stand(s1),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: horizon,
        },
        Knownness {
            unit: UnitRef::Stand(s2),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: horizon,
        },
    ];

    let mut artifact = LandbaseArtifact {
        manifest,
        tables,
        amendment: None,
    };

    // Populate stage 1, 5, and 10 receipts (stage 10 lists every other table digest).
    let digests = compute_table_digests(&artifact).expect("table digests");
    let non_receipt_outputs: Vec<(String, Digest32)> = digests
        .into_iter()
        .filter(|(k, _)| *k != "receipts")
        .map(|(k, d)| (k.to_owned(), d))
        .collect();
    artifact.tables.receipts = vec![
        StageReceipt {
            stage: 1,
            name: "admit".to_owned(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            counts: vec![("inputs".to_owned(), 0)],
            tolerances,
        },
        StageReceipt {
            stage: 5,
            name: "overlay".to_owned(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            counts: vec![("atoms".to_owned(), 6), ("cells".to_owned(), 2)],
            tolerances,
        },
        StageReceipt {
            stage: 10,
            name: "seal".to_owned(),
            inputs: Vec::new(),
            outputs: non_receipt_outputs,
            counts: vec![("tables".to_owned(), 34)],
            tolerances,
        },
    ];

    artifact
}

pub fn build_lb1_min_sealed() -> Sealed {
    encode(&build_lb1_min_artifact()).expect("seal lb1_min")
}

pub fn build_lb1_min_amended_sealed() -> Sealed {
    let base = build_lb1_min_sealed();
    let mut amended = build_lb1_min_artifact();
    amended.amendment = Some(LandbaseAmendment {
        base: base.id,
        ops: vec![AmendOp::AddTerrainTile(TileId { y: 0, x: 0 })],
        result: base.id,
    });
    encode(&amended).expect("seal lb1_min_amended")
}

pub fn locate_table_slice(bytes: &[u8], target: &str) -> (usize, usize, usize) {
    // Returns (dir_entry_offset, payload_abs_offset, table_len) for testing mutations.
    let mlen = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let tcount_off = 14 + mlen;
    let tcount = u32::from_le_bytes(bytes[tcount_off..tcount_off + 4].try_into().unwrap()) as usize;
    let mut pos = tcount_off + 4;
    let mut found = None;
    for _ in 0..tcount {
        let entry_start = pos;
        let klen = u16::from_le_bytes(bytes[pos..pos + 2].try_into().unwrap()) as usize;
        pos += 2;
        let key = std::str::from_utf8(&bytes[pos..pos + klen]).unwrap();
        pos += klen;
        let _digest_off = pos;
        pos += 32;
        let toff = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        pos += 4;
        let tlen = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        pos += 4;
        if key == target {
            found = Some((entry_start, toff, tlen));
        }
    }
    let payload_base = pos;
    let (entry_start, toff, tlen) = found.expect("target table key present");
    (entry_start, payload_base + toff, tlen)
}

pub fn reseal_table_digest(bytes: &mut [u8], target: &str) -> LandbaseId {
    let (entry_start, abs_off, tlen) = locate_table_slice(bytes, target);
    let klen = u16::from_le_bytes(bytes[entry_start..entry_start + 2].try_into().unwrap()) as usize;
    let digest_off = entry_start + 2 + klen;
    let new_digest = fforest_core::cas::root(&bytes[abs_off..abs_off + tlen]).expect("cas root");
    bytes[digest_off..digest_off + 32].copy_from_slice(&new_digest.0);

    // Recompute root over directory digests & manifest.
    let mlen = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let mdigest = Digest32::derive(
        fforest_landbase::FMT_LB1_MANIFEST_DOMAIN,
        &bytes[14..14 + mlen],
    );
    let tcount_off = 14 + mlen;
    let tcount = u32::from_le_bytes(bytes[tcount_off..tcount_off + 4].try_into().unwrap()) as usize;
    let mut pos = tcount_off + 4;
    let mut pairs = Vec::with_capacity(tcount);
    for _ in 0..tcount {
        let kl = u16::from_le_bytes(bytes[pos..pos + 2].try_into().unwrap()) as usize;
        pos += 2;
        let k = std::str::from_utf8(&bytes[pos..pos + kl]).unwrap().to_owned();
        pos += kl;
        let d = Digest32(bytes[pos..pos + 32].try_into().unwrap());
        pos += 40;
        pairs.push((k, d));
    }
    let refs: Vec<(&str, Digest32)> = pairs.iter().map(|(k, d)| (k.as_str(), *d)).collect();
    fforest_landbase::root_from_digests(&refs, mdigest)
}
