#![forbid(unsafe_code)]
//! Integration & property tests for `BD-144` (`GATE-GEO-03` producer parity `<= 1e-6`,
//! §13.8, `B3D-WP-04-82`, `B3D-WP-04-44`, `B3D-WP-00-12`).

#[path = "common/mod.rs"]
mod common;
#[path = "gate_geo_03_support/mod.rs"]
mod gate_geo_03_support;

use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{AoaId, CellId, Digest32, LandbaseId, Sha256, SourceRef, StandId, TileId};
use fforest_core::rand::{draw_u64, seed_root};
use fforest_core::units::{EvidenceClass, ExactQty, Known};
use fforest_landbase::{
    AreaGis, AreaRow, Coverage, CoverageAtom, FaceId, FootprintRow, Knownness, Landbase,
    LandbaseArtifact, Producer, SourceInput, TileAtomGroup, TileSumRow, UNIT_SQUARE_METRE, UnitRef,
    Vintage, area_bound, encode, load,
};
use gate_geo_03_support::{
    GateControlRow, ParityVerdict, StandFailureKind, compare_producers,
    encode_gate_geo_03_measure_doc, stand_within_1e6,
};

fn build_stand_pair(
    stand_areas_geo: &[(&str, u64)],
    stand_areas_ora: &[(&str, u64)],
    edition_geo: &str,
    edition_ora: &str,
    omit_coverage_in_geo: Option<&str>,
) -> (Landbase, Landbase) {
    let make = |stands: &[(&str, u64)], is_oracle: bool, edition: &str, omit_cov: Option<&str>| -> Landbase {
        let mut a: LandbaseArtifact = common::build_lb1_min_artifact();
        a.manifest.inputs = vec![SourceInput {
            source: SourceRef(Digest32::derive("TEST/src", b"stands")),
            sha256: Sha256([0x42; 32]),
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage {
                year: 2025,
                edition: edition.to_owned(),
            },
        }];
        a.manifest.producer = if is_oracle {
            Producer::ExternalOracle {
                tool: "gdal".to_owned(),
                version: "3.9.0".to_owned(),
            }
        } else {
            Producer::FforestGeo {
                version: "0.0.0-test".to_owned(),
            }
        };

        let tile = TileId { y: 0, x: 0 };
        let cell_cm2 = 9_000_000u64;
        a.manifest.tile_cells = 16;

        let mut dict_stand = vec![vec![]];
        let mut atoms = Vec::new();
        let mut coverage = Vec::new();
        let mut footprints = Vec::new();
        let mut areas = Vec::new();
        let mut knownness = Vec::new();
        let mut tile_sum = 0u64;
        let mut cell_cursor = 0u16;

        for (slot_idx_0, &(name, total_cm2)) in stands.iter().enumerate() {
            let sid = StandId::new(name).expect("valid stand");
            let slot = (slot_idx_0 + 1) as u32;
            dict_stand.push(vec![sid.clone()]);

            let mut rem = total_cm2;
            let mut atom_keys = Vec::new();
            let mut face_ids = Vec::new();

            if omit_cov == Some(name) {
                // Declared in dict_stand & knownness with NO atoms/coverage/areas -> Unknown (never 0).
                knownness.push(Knownness {
                    unit: UnitRef::Stand(sid),
                    terrain: Known::Is(()),
                    openings: Known::Is(()),
                    topology: Known::Is(()),
                    openings_known_from: a.manifest.horizon_start,
                });
                continue;
            }

            if rem == 0 {
                // Zero-area sliver stand occupies a 0 cm² face alongside a full-cell background
                // face. Under INV-LB-1 C2/C3, 0 cm² atoms emit no coverage or areas rows.
                let cell = CellId {
                    tile,
                    row: cell_cursor / 16,
                    col: cell_cursor % 16,
                };
                cell_cursor += 1;
                atoms.push(CoverageAtom {
                    cell,
                    idx: 0,
                    slots: [slot, 0, 0, 0, 0, 0],
                    area_cm2: 0,
                });
                atoms.push(CoverageAtom {
                    cell,
                    idx: 1,
                    slots: [0, 0, 0, 0, 0, 0],
                    area_cm2: cell_cm2 as u32,
                });
                tile_sum += cell_cm2;
                atom_keys.push((cell, 0));
                face_ids.push(FaceId::new(cell, 0).expect("face"));
                footprints.push(FootprintRow::exact(atom_keys, face_ids));
                knownness.push(Knownness {
                    unit: UnitRef::Stand(sid),
                    terrain: Known::Is(()),
                    openings: Known::Is(()),
                    topology: Known::Is(()),
                    openings_known_from: a.manifest.horizon_start,
                });
                continue;
            } else {
                while rem > 0 {
                    let take = rem.min(cell_cm2) as u32;
                    let cell = CellId {
                        tile,
                        row: cell_cursor / 16,
                        col: cell_cursor % 16,
                    };
                    cell_cursor += 1;
                    atoms.push(CoverageAtom {
                        cell,
                        idx: 0,
                        slots: [slot, 0, 0, 0, 0, 0],
                        area_cm2: take,
                    });
                    if u64::from(take) < cell_cm2 {
                        atoms.push(CoverageAtom {
                            cell,
                            idx: 1,
                            slots: [0, 0, 0, 0, 0, 0],
                            area_cm2: (cell_cm2 - u64::from(take)) as u32,
                        });
                    }
                    tile_sum += cell_cm2;
                    atom_keys.push((cell, 0));
                    face_ids.push(FaceId::new(cell, 0).expect("face"));
                    coverage.push(Coverage {
                        cell,
                        unit: UnitRef::Stand(sid.clone()),
                        area_cm2: take,
                    });
                    rem -= u64::from(take);
                }
            }

            footprints.push(FootprintRow::exact(atom_keys, face_ids));
            let q = ExactQty::new(i128::from(total_cm2), 4, UNIT_SQUARE_METRE);
            let b = area_bound(&q, a.manifest.tolerances[2]);
            let class = if is_oracle {
                EvidenceClass::Transferred {
                    aoa: AoaId(Digest32([0; 32])),
                }
            } else {
                EvidenceClass::Derived
            };
            areas.push(AreaRow {
                unit: UnitRef::Stand(sid.clone()),
                area: AreaGis {
                    area: q,
                    bound: b,
                    class,
                },
            });
            knownness.push(Knownness {
                unit: UnitRef::Stand(sid),
                terrain: Known::Is(()),
                openings: Known::Is(()),
                topology: Known::Is(()),
                openings_known_from: a.manifest.horizon_start,
            });
        }

        a.tables.dict_stand = dict_stand;
        a.tables.dict_smz = vec![vec![]];
        a.tables.atoms = vec![TileAtomGroup { tile, atoms }];
        a.tables.tile_sums = vec![TileSumRow {
            tile,
            area_cm2: tile_sum,
        }];
        a.tables.coverage = coverage;
        a.tables.face_incidence.clear();
        a.tables.openings.clear();
        a.tables.footprints = footprints;
        a.tables.areas = areas;
        a.tables.knownness = knownness;

        let sealed = encode(&a).expect("encode synthetic parity artifact");
        load(&sealed.bytes, &sealed.id).expect("load synthetic parity artifact")
    };

    let lb_geo = make(stand_areas_geo, false, edition_geo, omit_coverage_in_geo);
    let lb_ora = make(stand_areas_ora, true, edition_ora, None);
    (lb_geo, lb_ora)
}

#[test]
fn identical_artifacts_pass() {
    let (geo, ora) = build_stand_pair(
        &[("S1", 10_000_000), ("S2", 25_000_000)],
        &[("S1", 10_000_000), ("S2", 25_000_000)],
        "v1",
        "v1",
        None,
    );
    let d = Digest32::derive("FMT-LBSRC-1", b"same");
    let rep = compare_producers(&geo, &ora, d, d);
    assert_eq!(rep.verdict, ParityVerdict::Pass);
    assert_eq!(rep.max_ratio_num, 0);
    assert!(rep.failed_stands.is_empty());
}

#[test]
fn one_cm2_drift_on_large_stand_passes() {
    // 10,000,000 cm² differing by 1 cm² => r = 1 / 10,000,000 = 1e-7 <= 1e-6.
    let (geo, ora) = build_stand_pair(&[("S1", 10_000_001)], &[("S1", 10_000_000)], "v1", "v1", None);
    let d = Digest32::derive("FMT-LBSRC-1", b"same");
    let rep = compare_producers(&geo, &ora, d, d);
    assert_eq!(rep.verdict, ParityVerdict::Pass);
    assert_eq!(rep.max_ratio_num, 1);
    assert_eq!(rep.max_ratio_den, 10_000_000);
}

#[test]
fn drift_over_bound_fails() {
    // 10,000,000 cm² differing by 11 cm² => r = 1.1e-6 > 1e-6 => Fail naming S1.
    let (geo, ora) = build_stand_pair(&[("S1", 10_000_011)], &[("S1", 10_000_000)], "v1", "v1", None);
    let d = Digest32::derive("FMT-LBSRC-1", b"same");
    let rep = compare_producers(&geo, &ora, d, d);
    assert_eq!(rep.verdict, ParityVerdict::Fail);
    assert_eq!(rep.failed_stands.len(), 1);
    assert_eq!(rep.failed_stands[0].stand.as_str(), "S1");
    assert!(matches!(
        rep.failed_stands[0].failure,
        Some(StandFailureKind::ExceedsRelativeBound {
            geo_cm2: 10_000_011,
            oracle_cm2: 10_000_000
        })
    ));
    let diag = canonical::decode(&rep.diagnostic_blob_p8()).expect("valid diag P-8");
    assert!(diag.get("worst_20").is_some());
    assert!(diag.get("cell_diffs").is_some());
    assert!(diag.get("tile_diffs").is_some());
}

#[test]
fn sliver_stand_must_match_exactly() {
    // 9,999 cm² differing by 1 cm² => 1 * 1_000_000 = 1_000_000 > 9_999 => Fail.
    let (geo, ora) = build_stand_pair(&[("SLIVER", 10_000)], &[("SLIVER", 9_999)], "v1", "v1", None);
    let d = Digest32::derive("FMT-LBSRC-1", b"same");
    let rep = compare_producers(&geo, &ora, d, d);
    assert_eq!(rep.verdict, ParityVerdict::Fail);
    assert_eq!(rep.failed_stands[0].stand.as_str(), "SLIVER");
}

#[test]
fn edition_mismatch_is_not_compared() {
    // 1. Different Vintage.edition => Pending with 0 stands compared.
    let (geo, ora) = build_stand_pair(&[("S1", 10_000_000)], &[("S1", 10_000_000)], "v1", "v2", None);
    let d = Digest32::derive("FMT-LBSRC-1", b"same");
    let rep_ed = compare_producers(&geo, &ora, d, d);
    assert_eq!(rep_ed.verdict, ParityVerdict::Pending);
    assert!(!rep_ed.inputs_equal);
    assert_eq!(rep_ed.stand_count, 0);
    assert!(!rep_ed.pending_reasons.is_empty());

    // 2. Different FMT-LBSRC-1 digest => Pending with 0 stands compared.
    let (geo2, ora2) = build_stand_pair(&[("S1", 10_000_000)], &[("S1", 10_000_000)], "v1", "v1", None);
    let d1 = Digest32::derive("FMT-LBSRC-1", b"lbsrc-a");
    let d2 = Digest32::derive("FMT-LBSRC-1", b"lbsrc-b");
    let rep_lb = compare_producers(&geo2, &ora2, d1, d2);
    assert_eq!(rep_lb.verdict, ParityVerdict::Pending);
    assert!(!rep_lb.lbsrc_digest_equal);
    assert_eq!(rep_lb.stand_count, 0);
}

#[test]
fn stand_missing_in_one_fails_named() {
    let (geo, ora) = build_stand_pair(
        &[("S1", 10_000_000), ("S_ONLY_GEO", 5_000_000)],
        &[("S1", 10_000_000)],
        "v1",
        "v1",
        None,
    );
    let d = Digest32::derive("FMT-LBSRC-1", b"same");
    let rep = compare_producers(&geo, &ora, d, d);
    assert_eq!(rep.verdict, ParityVerdict::Fail);
    assert!(!rep.stand_sets_equal);
    assert!(rep
        .failed_stands
        .iter()
        .any(|f| f.stand.as_str() == "S_ONLY_GEO" && f.failure == Some(StandFailureKind::MissingInOracle)));
}

#[test]
fn zero_in_one_fails_named() {
    let (geo, ora) = build_stand_pair(&[("S1", 0)], &[("S1", 10_000_000)], "v1", "v1", None);
    let d = Digest32::derive("FMT-LBSRC-1", b"same");
    let rep = compare_producers(&geo, &ora, d, d);
    assert_eq!(rep.verdict, ParityVerdict::Fail);
    assert_eq!(rep.failed_stands[0].stand.as_str(), "S1");
    assert!(matches!(
        rep.failed_stands[0].failure,
        Some(StandFailureKind::ZeroInGeoOnly { oracle_cm2: 10_000_000 })
    ));

    let (geo2, ora2) = build_stand_pair(&[("S1", 10_000_000)], &[("S1", 0)], "v1", "v1", None);
    let rep2 = compare_producers(&geo2, &ora2, d, d);
    assert_eq!(rep2.verdict, ParityVerdict::Fail);
    assert!(matches!(
        rep2.failed_stands[0].failure,
        Some(StandFailureKind::ZeroInOracleOnly { geo_cm2: 10_000_000 })
    ));
}

#[test]
fn both_zero_passes() {
    let (geo, ora) = build_stand_pair(&[("S0", 0)], &[("S0", 0)], "v1", "v1", None);
    let d = Digest32::derive("FMT-LBSRC-1", b"same");
    let rep = compare_producers(&geo, &ora, d, d);
    assert_eq!(rep.verdict, ParityVerdict::Pass);
    assert!(rep.failed_stands.is_empty());
}

#[test]
fn unknown_is_not_zero() {
    // S_UNK exists in dict_stand on both sides, has a 0 cm² sliver atom in oracle, and has NO
    // atoms or coverage rows in geo (so LandbaseView::coverage returns Known::Unknown). Must Fail
    // naming S_UNK, never coercing Unknown to 0 == 0.
    let (geo, ora) = build_stand_pair(
        &[("S1", 9_000_000), ("S_UNK", 0)],
        &[("S1", 9_000_000), ("S_UNK", 0)],
        "v1",
        "v1",
        Some("S_UNK"),
    );
    let d = Digest32::derive("FMT-LBSRC-1", b"same");
    let rep = compare_producers(&geo, &ora, d, d);
    assert_eq!(rep.verdict, ParityVerdict::Fail);
    assert_eq!(rep.failed_stands.len(), 1);
    assert_eq!(rep.failed_stands[0].stand.as_str(), "S_UNK");
    assert_eq!(
        rep.failed_stands[0].failure,
        Some(StandFailureKind::UnknownInGeo)
    );
}

#[test]
fn measurement_document_shape() {
    let (geo, ora) = build_stand_pair(&[("S1", 10_000_000)], &[("S1", 10_000_000)], "v1", "v1", None);
    let d = Digest32::derive("FMT-LBSRC-1", b"same");
    let rep = compare_producers(&geo, &ora, d, d);
    let controls = vec![GateControlRow {
        fixture: "planted_drift_11cm2".to_owned(),
        expected_code: 0,
        observed_code: Some(0),
        exit: 8,
        output_digest: Digest32::derive("TEST/ctrl", b"drift11"),
    }];
    let bytes = encode_gate_geo_03_measure_doc(
        &["crates/fforest-landbase/tests/fixtures/gate_geo_03".to_owned()],
        Some(&rep),
        None,
        &controls,
        None,
    );
    let val = canonical::decode(&bytes).expect("canonical P-8");
    let Value::Object(entries) = &val else {
        panic!("expected P-8 JSON object");
    };
    let keys: Vec<&str> = entries.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "controls",
            "inputs",
            "n",
            "n_eff",
            "results",
            "synthetic",
            "thresholds"
        ]
    );
    assert_eq!(val.get("n_eff"), Some(&Value::Null));
    assert_eq!(val.get("synthetic"), Some(&Value::Bool(true)));

    // Missing FS-1 inputs lowers verdict to Pending (never Pass).
    let pending_bytes = encode_gate_geo_03_measure_doc(&[], None, None, &controls, Some("missing FS-1"));
    let pval = canonical::decode(&pending_bytes).expect("pending P-8");
    assert_eq!(pval.get("verdict"), Some(&Value::str("Pending")));
}

#[test]
fn integer_ratio_has_no_float() {
    // Boundary: |a - b| * 1_000_000 == a_ora passes; +1 fails; large u64 values beyond 2^53 stay exact.
    assert!(stand_within_1e6(10_000_010, 10_000_000));
    assert!(!stand_within_1e6(10_000_011, 10_000_000));
    let huge: u64 = 10_000_000_000_000_000; // 1e16 > 2^53 (~9e15)
    assert!(stand_within_1e6(huge + 10_000_000_000, huge));
    assert!(!stand_within_1e6(huge + 10_000_000_001, huge));
}

#[test]
fn relative_difference_matches_rational() {
    // Philox property test under SeedRoot "GATE-GEO-03/v1" (B3D-WP-05a-49).
    let (_, key) = seed_root("GATE-GEO-03/v1", 0x6E03);
    for i in 0..2_000u64 {
        let a_ora = (draw_u64(&key, i * 2) % 50_000_000_000) + 1;
        let delta_raw = draw_u64(&key, i * 2 + 1) % (a_ora / 200_000 + 50);
        let a_geo = if i % 2 == 0 {
            a_ora.saturating_add(delta_raw)
        } else {
            a_ora.saturating_sub(delta_raw)
        };
        let fast = stand_within_1e6(a_geo, a_ora);
        // Independent exact rational reference: a_geo == 0 => false (since a_ora >= 1), else
        // |a_geo - a_ora| / a_ora <= 1 / 1_000_000.
        let expected = if a_geo == 0 {
            false
        } else {
            u128::from(a_geo.abs_diff(a_ora)) * 1_000_000u128 <= u128::from(a_ora)
        };
        assert_eq!(fast, expected, "mismatch at draw {i}: geo={a_geo} ora={a_ora}");
    }
}

fn decode_hex_bytes(s: &str) -> Vec<u8> {
    let trimmed = s.trim();
    assert!(trimmed.len().is_multiple_of(2), "odd hex length");
    let mut out = Vec::with_capacity(trimmed.len() / 2);
    for pair in trimmed.as_bytes().as_chunks::<2>().0 {
        let hi = (pair[0] as char).to_digit(16).expect("hex hi");
        let lo = (pair[1] as char).to_digit(16).expect("hex lo");
        out.push(((hi << 4) | lo) as u8);
    }
    out
}

#[test]
fn regressions_replay() {
    let raw = include_bytes!("fixtures/gate_geo_03/regressions/index.json");
    let val = canonical::decode(raw).expect("regressions index must be canonical P-8 JSON");
    let Value::Array(items) = val else {
        panic!("regressions index must be a P-8 array");
    };
    for item in items {
        assert!(item.get("stand_id").is_some(), "regression missing stand_id");
    }
}

#[test]
#[ignore = "requires FFOREST_FS1_GEO[_HEX] and FFOREST_FS1_ORACLE[_HEX]"]
fn fs1_two_producer_parity() {
    let geo_id = std::env::var("FFOREST_FS1_GEO").ok();
    let ora_id = std::env::var("FFOREST_FS1_ORACLE").ok();
    let geo_hex = std::env::var("FFOREST_FS1_GEO_HEX").ok();
    let ora_hex = std::env::var("FFOREST_FS1_ORACLE_HEX").ok();
    let (Some(g_id_s), Some(o_id_s), Some(g_hex), Some(o_hex)) =
        (geo_id, ora_id, geo_hex, ora_hex)
    else {
        let doc = encode_gate_geo_03_measure_doc(&[], None, None, &[], Some("FS-1 env unset"));
        let val = canonical::decode(&doc).expect("pending doc");
        assert_eq!(val.get("verdict"), Some(&Value::str("Pending")));
        panic!("Pending: FFOREST_FS1_GEO[_HEX] and FFOREST_FS1_ORACLE[_HEX] must be set");
    };
    let g_id = LandbaseId(Digest32::from_hex_full(&g_id_s).expect("valid geo hex"));
    let o_id = LandbaseId(Digest32::from_hex_full(&o_id_s).expect("valid oracle hex"));
    let g_lb = load(&decode_hex_bytes(&g_hex), &g_id).expect("INV-LB-1 load geo FS-1");
    let o_lb = load(&decode_hex_bytes(&o_hex), &o_id).expect("INV-LB-1 load oracle FS-1");
    let lbsrc_d = Digest32::derive("FMT-LBSRC-1", b"fs1-shared");
    let rep = compare_producers(&g_lb, &o_lb, lbsrc_d, lbsrc_d);
    assert_eq!(
        rep.verdict,
        ParityVerdict::Pass,
        "GATE-GEO-03 FS-1 parity failed: {:?}",
        rep.failed_stands
    );
}
