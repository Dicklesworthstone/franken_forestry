//! Unit and seeded Philox property tests for `fforest-geo::vector` (`BD-135`).

use std::collections::BTreeMap;

use fforest_core::canonical::{Canonical, to_bytes as canonical_to_bytes};
use fforest_core::ids::{Digest32, RoleId, VerbId};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::rand::seed_root;
use fforest_core::refusal::{InputNeed, REF_131, REF_132, REF_158, Refusal};
use fforest_core::units::Ratio;

use crate::shp;

use super::codec::{
    from_gpkg_blob, from_wkb, from_wkb_with_options, from_wkt, from_wkt_with_options,
    to_gpkg_blob, to_wkb, to_wkt,
};
use super::crs::{CrsCheck, CrsDef, CrsRows, check_declared_crs, parse_exact_decimal_ratio};
use super::model::{
    CrsEvidence, Feature, FeatureRef, Geometry, GeometryMm, Layer, Polygon, PolygonMm, ReadOptions,
    Ring, RingMm,
};
use super::receipts::{StageReceiptRow, VectorStageCounts};
use super::validate::{validate, validate_quantized};

fn fref(fid: u64) -> FeatureRef {
    FeatureRef::stage3("test_src", fid, true)
}

fn assert_ref_131(err: &Refusal, expect_fid: u64, expect_stage: u8) {
    assert_eq!(err.code(), REF_131, "expected FFOREST-REF-131, got {err:?}");
    assert_eq!(err.exit().0, 3);
    let loc = err.where_().as_str();
    assert!(
        loc.contains(&format!("stage{expect_stage}")),
        "131 locator must name stage{expect_stage}: {loc}"
    );
    assert!(
        loc.contains(&format!("fid_{expect_fid}")),
        "131 locator must name fid_{expect_fid}: {loc}"
    );
    assert!(loc.contains("ring_"), "131 locator must name ring index: {loc}");
    assert!(loc.contains("part_"), "131 locator must name part index: {loc}");
    // No coordinates in refusal locator (INV-LB-6 / BD-135 Scope §11):
    // locator must carry only source, feature, part/ring, edge indices, stage, and reason token.
    assert!(
        !loc.contains('[') && !loc.contains('(') && !loc.contains(','),
        "131 locator must not leak coordinate arrays: {loc}"
    );
    assert!(
        loc.split('.').all(|seg| {
            seg.starts_with("geo")
                || seg.starts_with("vector")
                || seg.starts_with("invalid")
                || seg.starts_with("stage")
                || seg.starts_with("src_")
                || seg.starts_with("fid_")
                || seg.starts_with("part_")
                || seg.starts_with("ring_")
                || seg.starts_with("edge_")
                || seg.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
        }),
        "131 locator must contain only structural tags (zero coordinates): {loc}"
    );
}

fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> Ring {
    // Clockwise (ESRI shell winding; OGC SF ignores orientation).
    Ring(vec![[x0, y0], [x0, y1], [x1, y1], [x1, y0], [x0, y0]])
}

fn hole_ccw(x0: f64, y0: f64, x1: f64, y1: f64) -> Ring {
    Ring(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]])
}

// ----------------------------------------------------------------------------- Mock BD-136 CrsRows

struct TestCrsTable;

impl CrsRows for TestCrsTable {
    fn row(&self, code: &str) -> Option<CrsDef> {
        match code {
            "EPSG:5070" => {
                let mut params = BTreeMap::new();
                params.insert("false_easting".to_owned(), Ratio::ZERO);
                params.insert("false_northing".to_owned(), Ratio::ZERO);
                params.insert("central_meridian".to_owned(), Ratio::new(-96, 1).unwrap());
                params.insert("standard_parallel_1".to_owned(), Ratio::new(295, 10).unwrap());
                params.insert("standard_parallel_2".to_owned(), Ratio::new(455, 10).unwrap());
                params.insert("latitude_of_origin".to_owned(), Ratio::new(23, 1).unwrap());
                Some(CrsDef {
                    code: "EPSG:5070".to_owned(),
                    ellipsoid_a: Ratio::new(6_378_137, 1).unwrap(),
                    ellipsoid_inv_f: parse_exact_decimal_ratio("298.257222101").unwrap(),
                    prime_meridian_deg: Ratio::ZERO,
                    projection_method: Some("Albers Equal Area".to_owned()),
                    params,
                })
            }
            "EPSG:4269" => Some(CrsDef {
                code: "EPSG:4269".to_owned(),
                ellipsoid_a: Ratio::new(6_378_137, 1).unwrap(),
                ellipsoid_inv_f: parse_exact_decimal_ratio("298.257222101").unwrap(),
                prime_meridian_deg: Ratio::ZERO,
                projection_method: None,
                params: BTreeMap::new(),
            }),
            _ => None,
        }
    }

    fn esri_method(&self, name: &str) -> Option<String> {
        match name {
            "Albers" => Some("Albers Equal Area".to_owned()),
            _ => None,
        }
    }
}

const PRJ_5070_EXACT: &str = concat!(
    "PROJCS[\"NAD_1983_Contiguous_USA_Albers\",",
    "GEOGCS[\"GCS_North_American_1983\",",
    "DATUM[\"D_North_American_1983\",SPHEROID[\"GRS_1980\",6378137.0,298.257222101]],",
    "PRIMEM[\"Greenwich\",0.0],UNIT[\"Degree\",0.0174532925199433]],",
    "PROJECTION[\"Albers\"],",
    "PARAMETER[\"False_Easting\",0.0],",
    "PARAMETER[\"False_Northing\",0.0],",
    "PARAMETER[\"Central_Meridian\",-96.0],",
    "PARAMETER[\"Standard_Parallel_1\",29.5],",
    "PARAMETER[\"Standard_Parallel_2\",45.5],",
    "PARAMETER[\"Latitude_Of_Origin\",23.0],",
    "UNIT[\"Meter\",1.0]]"
);

// ----------------------------------------------------------------------------- Subset / 158 tests

#[test]
fn curve_and_collection_158() {
    // WKB CircularString (type 8) -> 158.
    let mut curve_wkb = vec![1u8];
    curve_wkb.extend_from_slice(&8u32.to_le_bytes());
    curve_wkb.extend_from_slice(&0u32.to_le_bytes());
    let err_curve = from_wkb(&curve_wkb).expect_err("curve WKB must refuse 158");
    assert_eq!(err_curve.code(), REF_158);
    assert_eq!(err_curve.exit().0, 3);

    // WKB GeometryCollection (type 7) -> 158.
    let mut gc_wkb = vec![1u8];
    gc_wkb.extend_from_slice(&7u32.to_le_bytes());
    gc_wkb.extend_from_slice(&0u32.to_le_bytes());
    let err_gc_wkb = from_wkb(&gc_wkb).expect_err("GeometryCollection WKB must refuse 158");
    assert_eq!(err_gc_wkb.code(), REF_158);

    // EWKB flag bit (0x20000000 SRID flag) -> 158.
    let mut ewkb = vec![1u8];
    ewkb.extend_from_slice(&0x2000_0001u32.to_le_bytes());
    ewkb.extend_from_slice(&4326u32.to_le_bytes());
    ewkb.extend_from_slice(&0.0_f64.to_le_bytes());
    ewkb.extend_from_slice(&0.0_f64.to_le_bytes());
    assert_eq!(from_wkb(&ewkb).unwrap_err().code(), REF_158);

    // WKT GeometryCollection & CompoundCurve -> 158.
    assert_eq!(
        from_wkt("GEOMETRYCOLLECTION (POINT (1 2))").unwrap_err().code(),
        REF_158
    );
    assert_eq!(
        from_wkt("CIRCULARSTRING (0 0, 1 1, 2 0)").unwrap_err().code(),
        REF_158
    );

    // Undeclared Z in WKB and WKT refuses 158; drop_zm = true drops and counts.
    let mut pt_z_wkb = vec![1u8];
    pt_z_wkb.extend_from_slice(&1001u32.to_le_bytes());
    pt_z_wkb.extend_from_slice(&1.5_f64.to_le_bytes());
    pt_z_wkb.extend_from_slice(&2.5_f64.to_le_bytes());
    pt_z_wkb.extend_from_slice(&99.0_f64.to_le_bytes());
    assert_eq!(from_wkb(&pt_z_wkb).unwrap_err().code(), REF_158);
    let (g, dropped) = from_wkb_with_options(&pt_z_wkb, ReadOptions { drop_zm: true }).unwrap();
    assert_eq!(g, Geometry::Point([1.5, 2.5]));
    assert_eq!(dropped, 1);

    assert_eq!(from_wkt("POINT Z (1 2 3)").unwrap_err().code(), REF_158);
    let (g2, dropped2) =
        from_wkt_with_options("POINT Z (1 2 3)", ReadOptions { drop_zm: true }).unwrap();
    assert_eq!(g2, Geometry::Point([1.0, 2.0]));
    assert_eq!(dropped2, 1);
}

// ----------------------------------------------------------------------------- CRS evidence checks

#[test]
fn crs_gpkg_org_and_id() {
    let ok_ev = CrsEvidence::GpkgSrs {
        srs_id: 5070,
        organization: "epsg".to_owned(), // case-insensitive
        organization_coordsys_id: 5070,
        definition: String::new(),
    };
    assert_eq!(
        check_declared_crs(&ok_ev, "EPSG:5070", &TestCrsTable).unwrap(),
        CrsCheck::Matched
    );

    let esri_ev = CrsEvidence::GpkgSrs {
        srs_id: 5070,
        organization: "ESRI".to_owned(),
        organization_coordsys_id: 5070,
        definition: String::new(),
    };
    let e1 = check_declared_crs(&esri_ev, "EPSG:5070", &TestCrsTable).unwrap_err();
    assert_eq!(e1.code(), REF_132);
    assert_eq!(e1.exit().0, 3);

    let wrong_id = CrsEvidence::GpkgSrs {
        srs_id: 3005,
        organization: "EPSG".to_owned(),
        organization_coordsys_id: 3005,
        definition: String::new(),
    };
    let e2 = check_declared_crs(&wrong_id, "EPSG:5070", &TestCrsTable).unwrap_err();
    assert_eq!(e2.code(), REF_132);
}

#[test]
fn crs_prj_exact_parameters() {
    let ok = CrsEvidence::Prj(PRJ_5070_EXACT.to_owned());
    assert_eq!(
        check_declared_crs(&ok, "EPSG:5070", &TestCrsTable).unwrap(),
        CrsCheck::Matched
    );

    // Change last decimal digit of inverse flattening (298.257222101 -> 298.257222102): zero tolerance!
    let perturbed = CrsEvidence::Prj(PRJ_5070_EXACT.replace("298.257222101", "298.257222102"));
    let e1 = check_declared_crs(&perturbed, "EPSG:5070", &TestCrsTable).unwrap_err();
    assert_eq!(e1.code(), REF_132);
    assert_eq!(e1.exit().0, 3);

    // Unparseable .prj refuses 132.
    let bad_prj = CrsEvidence::Prj("PROJCS[\"broken\"".to_owned());
    let e2 = check_declared_crs(&bad_prj, "EPSG:5070", &TestCrsTable).unwrap_err();
    assert_eq!(e2.code(), REF_132);

    // No declaration refuses 132.
    let e3 = check_declared_crs(&ok, "", &TestCrsTable).unwrap_err();
    assert_eq!(e3.code(), REF_132);
}

#[test]
fn crs_declared_only_counted() {
    let check = check_declared_crs(&CrsEvidence::None, "EPSG:5070", &TestCrsTable).unwrap();
    assert_eq!(check, CrsCheck::DeclaredOnly);
    let mut counts = VectorStageCounts::default();
    if check == CrsCheck::DeclaredOnly {
        counts.crs_declared_only += 1;
    }
    let row = StageReceiptRow::stage2_parse(vec![], counts, [1, 1, 1]);
    assert_eq!(
        row.counts.iter().find(|(k, _)| k == "crs_declared_only"),
        Some(&("crs_declared_only".to_owned(), 1))
    );
}

#[test]
fn axis_order_as_stored() {
    // Stored as x = longitude (-84.25), y = latitude (32.75); never swapped by BD-135.
    let wkt_g = from_wkt("POINT (-84.25 32.75)").unwrap();
    assert_eq!(wkt_g, Geometry::Point([-84.25, 32.75]));
    let wkb_g = from_wkb(&to_wkb(&wkt_g)).unwrap();
    assert_eq!(wkb_g, Geometry::Point([-84.25, 32.75]));
}

// ----------------------------------------------------------------------------- Refusal 131 + receipts

#[test]
fn refusal_131_requires_input() {
    let unclosed = Geometry::Polygon(Polygon {
        exterior: Ring(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]),
        holes: vec![],
    });
    let err = validate(&unclosed, &fref(7)).unwrap_err();
    assert_eq!(err.code(), REF_131);
    assert_eq!(err.exit().0, 3);
    assert_eq!(
        err.requires_input(),
        &[InputNeed::Role {
            role: RoleId("fforest-mirror".into()),
            verb: VerbId("data mirror".into()),
        }]
    );
    assert_eq!(err.fix_hint(), "fix at source and re-admit; never auto-fixed");
}

#[test]
fn receipt_rows_stage_2_3() {
    let d1 = Digest32([0xAA; 32]);
    let d2 = Digest32([0x11; 32]);
    let counts = VectorStageCounts {
        crs_declared_only: 1,
        dropped_deleted: 2,
        dropped_zm_ordinates: 3,
        features_read: 10,
        features_validated: 10,
    };
    let r2 = StageReceiptRow::stage2_parse(vec![d1, d2], counts, [5, 10, 100]);
    let r3 = StageReceiptRow::stage3_validate(vec![d1, d2], counts, [5, 10, 100]);
    assert_eq!(r2.stage, 2);
    assert_eq!(r2.name, "parse");
    assert_eq!(r3.stage, 3);
    assert_eq!(r3.name, "validate");
    // Inputs sorted ascending.
    assert_eq!(r2.inputs, vec![d2, d1]);
    // Five counts strictly sorted by name.
    let keys: Vec<&str> = r2.counts.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "crs_declared_only",
            "dropped_deleted",
            "dropped_zm_ordinates",
            "features_read",
            "features_validated",
        ]
    );
    // Canonical JSON round-trip has ZERO time/host/path/tool_version fields.
    let bytes = canonical_to_bytes(&r2).unwrap();
    let json = std::str::from_utf8(&bytes).unwrap();
    for forbidden in ["\"time\"", "\"ts\"", "\"host\"", "\"path\"", "\"version\""] {
        assert!(
            !json.contains(forbidden),
            "receipt row must not contain {forbidden}: {json}"
        );
    }
    let decoded = StageReceiptRow::from_value(&r2.to_value()).unwrap();
    assert_eq!(decoded, r2);
}

// ----------------------------------------------------------------------------- WKB, WKT, GPKG blob codecs

#[test]
fn wkb_both_byte_orders() {
    let poly = Geometry::Polygon(Polygon {
        exterior: square(0.0, 0.0, 10.5, 20.25),
        holes: vec![hole_ccw(2.0, 2.0, 4.0, 4.0)],
    });
    let le = to_wkb(&poly);
    assert_eq!(from_wkb(&le).unwrap(), poly);

    // Build big-endian (XDR, byte order = 0) WKB for a Point.
    let mut be = vec![0u8];
    be.extend_from_slice(&1u32.to_be_bytes());
    be.extend_from_slice(&(-84.123_456_789_f64).to_be_bytes());
    be.extend_from_slice(&(32.987_654_321_f64).to_be_bytes());
    assert_eq!(
        from_wkb(&be).unwrap(),
        Geometry::Point([-84.123_456_789, 32.987_654_321])
    );
}

#[test]
fn wkt_shortest_round_trip() {
    let coords = [
        [0.1_f64, 0.2_f64],
        [-84.123_456_789_012_34_f64, 32.987_654_321_098_76_f64],
        [1e-12_f64, -1.7976931348623157e100_f64],
    ];
    for pt in coords {
        let g = Geometry::Point(pt);
        let wkt = to_wkt(&g);
        let back = from_wkt(&wkt).unwrap();
        let Geometry::Point(out) = back else {
            panic!("expected point");
        };
        assert_eq!(out[0].to_bits(), pt[0].to_bits());
        assert_eq!(out[1].to_bits(), pt[1].to_bits());
    }
}

#[test]
fn gpkg_blob_envelopes_0_to_4() {
    let g = Geometry::Point([10.5, -20.25]);
    let wkb = to_wkb(&g);
    let env_sizes = [0usize, 32, 48, 48, 64];
    for (ind, &env_bytes) in env_sizes.iter().enumerate() {
        let mut blob = Vec::new();
        blob.extend_from_slice(b"GP");
        blob.push(0u8);
        blob.push(0x01u8 | ((ind as u8) << 1)); // LE + envelope indicator
        blob.extend_from_slice(&5070i32.to_le_bytes());
        blob.extend(std::iter::repeat_n(0u8, env_bytes));
        blob.extend_from_slice(&wkb);
        let (srs_id, decoded) = from_gpkg_blob(&blob).unwrap();
        assert_eq!(srs_id, 5070);
        assert_eq!(decoded, g);
    }
    // Round-trip via to_gpkg_blob.
    let encoded = to_gpkg_blob(4269, &g);
    assert_eq!(from_gpkg_blob(&encoded).unwrap(), (4269, g));
}

#[test]
fn gpkg_extended_type_refused() {
    let mut blob = to_gpkg_blob(5070, &Geometry::Point([1.0, 2.0]));
    blob[3] |= 0x20; // bit 5 = extended GeoPackage geometry type
    let err = from_gpkg_blob(&blob).expect_err("extended GPKG type must refuse 158");
    assert_eq!(err.code(), REF_158);
    assert_eq!(err.exit().0, 3);
}

// ----------------------------------------------------------------------------- Plan-named invalid_geometry_* family

#[test]
fn invalid_geometry_self_intersection() {
    let bowtie = Geometry::Polygon(Polygon {
        exterior: Ring(vec![[0.0, 0.0], [10.0, 10.0], [10.0, 0.0], [0.0, 10.0], [0.0, 0.0]]),
        holes: vec![],
    });
    let err = validate(&bowtie, &fref(1)).unwrap_err();
    assert_ref_131(&err, 1, 3);
}

#[test]
fn invalid_geometry_unclosed_ring() {
    let g = Geometry::Polygon(Polygon {
        exterior: Ring(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]),
        holes: vec![],
    });
    let err = validate(&g, &fref(2)).unwrap_err();
    assert_ref_131(&err, 2, 3);
}

#[test]
fn invalid_geometry_bad_hole_outside_shell() {
    let g = Geometry::Polygon(Polygon {
        exterior: square(0.0, 0.0, 10.0, 10.0),
        holes: vec![hole_ccw(20.0, 20.0, 30.0, 30.0)],
    });
    let err = validate(&g, &fref(3)).unwrap_err();
    assert_ref_131(&err, 3, 3);
}

#[test]
fn invalid_geometry_bad_hole_crossing_shell() {
    let g = Geometry::Polygon(Polygon {
        exterior: square(0.0, 0.0, 10.0, 10.0),
        holes: vec![hole_ccw(5.0, 2.0, 15.0, 8.0)],
    });
    let err = validate(&g, &fref(4)).unwrap_err();
    assert_ref_131(&err, 4, 3);
}

#[test]
fn invalid_geometry_overlapping_holes() {
    let g = Geometry::Polygon(Polygon {
        exterior: square(0.0, 0.0, 20.0, 20.0),
        holes: vec![
            hole_ccw(2.0, 2.0, 10.0, 10.0),
            hole_ccw(8.0, 8.0, 16.0, 16.0),
        ],
    });
    let err = validate(&g, &fref(5)).unwrap_err();
    assert_ref_131(&err, 5, 3);
}

#[test]
fn invalid_geometry_overlapping_parts() {
    let g = Geometry::MultiPolygon(vec![
        Polygon {
            exterior: square(0.0, 0.0, 10.0, 10.0),
            holes: vec![],
        },
        Polygon {
            exterior: square(5.0, 5.0, 15.0, 15.0),
            holes: vec![],
        },
    ]);
    let err = validate(&g, &fref(6)).unwrap_err();
    assert_ref_131(&err, 6, 3);

    // Also catch chord connecting two boundary vertices across a diamond's interior.
    let chord_overlap = Geometry::MultiPolygon(vec![
        Polygon {
            exterior: Ring(vec![[5.0, 0.0], [10.0, 5.0], [5.0, 10.0], [0.0, 5.0], [5.0, 0.0]]),
            holes: vec![],
        },
        Polygon {
            exterior: Ring(vec![[0.0, 5.0], [10.0, 5.0], [5.0, 20.0], [0.0, 5.0]]),
            holes: vec![],
        },
    ]);
    let err2 = validate(&chord_overlap, &fref(60)).unwrap_err();
    assert_ref_131(&err2, 60, 3);
}

#[test]
fn invalid_geometry_quantization_collapse() {
    // Valid sliver in f64 (0.3 mm wide), collapses to zero-area/self-intersecting after 1 mm rounding!
    let sliver_f64 = Geometry::Polygon(Polygon {
        exterior: Ring(vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, 0.0003],
            [0.0, 0.0003],
            [0.0, 0.0],
        ]),
        holes: vec![],
    });
    assert!(validate(&sliver_f64, &fref(7)).is_ok());

    // Rounded to 1 mm integers: y=0.0003m -> 0 mm => zero-area collapsed sliver!
    let sliver_mm = GeometryMm::Polygon(PolygonMm {
        exterior: RingMm(vec![[0, 0], [10_000, 0], [10_000, 0], [0, 0], [0, 0]]),
        holes: vec![],
    });
    let err = validate_quantized(&sliver_mm, &FeatureRef::stage5_quantized("test_src", 7, true))
        .unwrap_err();
    assert_ref_131(&err, 7, 5);
}

#[test]
fn invalid_geometry_too_few_positions() {
    let g = Geometry::Polygon(Polygon {
        exterior: Ring(vec![[0.0, 0.0], [10.0, 0.0], [0.0, 0.0]]),
        holes: vec![],
    });
    let err = validate(&g, &fref(8)).unwrap_err();
    assert_ref_131(&err, 8, 3);
}

#[test]
fn invalid_geometry_spike() {
    // Square with a zero-width protruding spike to (15, 5) and back to (10, 5).
    let g = Geometry::Polygon(Polygon {
        exterior: Ring(vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, 5.0],
            [15.0, 5.0],
            [10.0, 5.0],
            [10.0, 10.0],
            [0.0, 10.0],
            [0.0, 0.0],
        ]),
        holes: vec![],
    });
    let err = validate(&g, &fref(9)).unwrap_err();
    assert_ref_131(&err, 9, 3);
}

#[test]
fn invalid_geometry_zero_area_ring() {
    let g = Geometry::Polygon(Polygon {
        exterior: Ring(vec![[0.0, 0.0], [5.0, 0.0], [10.0, 0.0], [0.0, 0.0]]),
        holes: vec![],
    });
    let err = validate(&g, &fref(10)).unwrap_err();
    assert_ref_131(&err, 10, 3);
}

#[test]
fn invalid_geometry_self_touching_ring() {
    // Figure-8 ring touching itself at (5, 5) without crossing.
    let g = Geometry::Polygon(Polygon {
        exterior: Ring(vec![
            [0.0, 0.0],
            [5.0, 0.0],
            [5.0, 5.0],
            [10.0, 5.0],
            [10.0, 10.0],
            [5.0, 10.0],
            [5.0, 5.0],
            [0.0, 5.0],
            [0.0, 0.0],
        ]),
        holes: vec![],
    });
    let err = validate(&g, &fref(11)).unwrap_err();
    assert_ref_131(&err, 11, 3);
}

#[test]
fn invalid_geometry_disconnected_interior() {
    // Diamond hole touching the top and bottom shell edges, splitting interior into left & right.
    let g = Geometry::Polygon(Polygon {
        exterior: square(0.0, 0.0, 10.0, 10.0),
        holes: vec![Ring(vec![
            [5.0, 0.0],
            [7.0, 5.0],
            [5.0, 10.0],
            [3.0, 5.0],
            [5.0, 0.0],
        ])],
    });
    let err = validate(&g, &fref(12)).unwrap_err();
    assert_ref_131(&err, 12, 3);

    // Two holes touching each other AND touching opposite shell walls -> cycle disconnects interior.
    let g_two = Geometry::Polygon(Polygon {
        exterior: square(0.0, 0.0, 10.0, 10.0),
        holes: vec![
            Ring(vec![[5.0, 0.0], [7.0, 2.5], [5.0, 5.0], [3.0, 2.5], [5.0, 0.0]]),
            Ring(vec![[5.0, 5.0], [7.0, 7.5], [5.0, 10.0], [3.0, 7.5], [5.0, 5.0]]),
        ],
    });
    let err2 = validate(&g_two, &fref(120)).unwrap_err();
    assert_ref_131(&err2, 120, 3);
}

#[test]
fn invalid_geometry_parts_touch_along_edge() {
    let g = Geometry::MultiPolygon(vec![
        Polygon {
            exterior: square(0.0, 0.0, 10.0, 10.0),
            holes: vec![],
        },
        Polygon {
            exterior: square(10.0, 0.0, 20.0, 10.0),
            holes: vec![],
        },
    ]);
    let err = validate(&g, &fref(13)).unwrap_err();
    assert_ref_131(&err, 13, 3);
}

#[test]
fn invalid_geometry_empty_in_polygon_layer() {
    let err = validate(&Geometry::Empty, &fref(14)).unwrap_err();
    assert_ref_131(&err, 14, 3);

    // Non-polygon layers allow Empty.
    assert!(validate(&Geometry::Empty, &FeatureRef::stage3("test_src", 14, false)).is_ok());
}

#[test]
fn invalid_geometry_never_auto_fixed() {
    let bowtie = Geometry::Polygon(Polygon {
        exterior: Ring(vec![[0.0, 0.0], [10.0, 10.0], [10.0, 0.0], [0.0, 10.0], [0.0, 0.0]]),
        holes: vec![],
    });
    let wkb_before = to_wkb(&bowtie);
    let err = validate(&bowtie, &fref(15)).unwrap_err();
    assert_ref_131(&err, 15, 3);
    // Input unchanged byte-for-byte when re-serialized.
    assert_eq!(to_wkb(&bowtie), wkb_before);
}

// ----------------------------------------------------------------------------- Valid edge cases

#[test]
fn valid_polygon_with_holes_passes() {
    let g = Geometry::Polygon(Polygon {
        exterior: square(0.0, 0.0, 100.0, 100.0),
        holes: vec![
            hole_ccw(10.0, 10.0, 30.0, 30.0),
            hole_ccw(60.0, 60.0, 80.0, 80.0),
        ],
    });
    assert!(validate(&g, &fref(100)).is_ok());
}

#[test]
fn valid_hole_touching_shell_at_point() {
    let g = Geometry::Polygon(Polygon {
        exterior: square(0.0, 0.0, 10.0, 10.0),
        holes: vec![Ring(vec![
            [5.0, 0.0],
            [7.0, 4.0],
            [3.0, 4.0],
            [5.0, 0.0],
        ])],
    });
    assert!(validate(&g, &fref(101)).is_ok());
}

#[test]
fn valid_duplicate_consecutive_positions_kept() {
    let ring = Ring(vec![
        [0.0, 0.0],
        [0.0, 0.0], // consecutive duplicate tolerated & preserved
        [10.0, 0.0],
        [10.0, 10.0],
        [10.0, 10.0],
        [0.0, 10.0],
        [0.0, 0.0],
    ]);
    let g = Geometry::Polygon(Polygon {
        exterior: ring.clone(),
        holes: vec![],
    });
    assert!(validate(&g, &fref(102)).is_ok());
    // Round-trip through WKB/WKT does not remove consecutive duplicates.
    let back_wkb = from_wkb(&to_wkb(&g)).unwrap();
    let back_wkt = from_wkt(&to_wkt(&g)).unwrap();
    assert_eq!(back_wkb, g);
    assert_eq!(back_wkt, g);
    let Geometry::Polygon(p) = back_wkb else {
        panic!("polygon");
    };
    assert_eq!(p.exterior.0.len(), ring.0.len());
}

// ----------------------------------------------------------------------------- L-05 predicate audit (no std::fs)

#[test]
fn predicates_only_from_l05() {
    // Source scan over all non-lift vector/shp production modules (via include_str!, zero std::fs).
    let sources = [
        ("vector/validate.rs", include_str!("validate.rs")),
        ("vector/codec.rs", include_str!("codec.rs")),
        ("vector/crs.rs", include_str!("crs.rs")),
        ("vector/model.rs", include_str!("model.rs")),
        ("vector/receipts.rs", include_str!("receipts.rs")),
        ("shp.rs", include_str!("../shp.rs")),
    ];
    for (name, src) in sources {
        // Strip #[cfg(test)] tail from shp.rs before scanning production code.
        let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
        for (line_no, line) in prod.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            // Reject any floating-point 2D determinant / cross-product test outside vector::predicates.
            assert!(
                !trimmed.contains("det_f64")
                    && !trimmed.contains("cross_f64")
                    && !trimmed.contains(") * (")
                    && !(trimmed.contains("a[0] * b[1]") || trimmed.contains("b[0] * a[1]")),
                "potential float orientation/cross-product found in {name}:{}: {trimmed}",
                line_no + 1
            );
        }
    }
}

// ----------------------------------------------------------------------------- Seeded Philox property tests (1,000 cases each)

struct PhiloxStream {
    key: [u32; 2],
    stream: u32,
    ctr: u32,
    buf: [u32; 4],
    idx: usize,
}

impl PhiloxStream {
    fn new(domain: &str, seed_id: u32) -> Self {
        let (_, pk) = seed_root(domain, seed_id);
        Self {
            key: [pk.seed as u32, (pk.seed >> 32) as u32],
            stream: pk.kernel,
            ctr: 0,
            buf: [0; 4],
            idx: 4,
        }
    }

    fn next_u32(&mut self) -> u32 {
        if self.idx >= 4 {
            self.buf = philox4x32_10([self.ctr, self.stream, 0, 0xBD13_5000], self.key);
            self.ctr = self.ctr.wrapping_add(1);
            self.idx = 0;
        }
        let v = self.buf[self.idx];
        self.idx += 1;
        v
    }

    fn next_u64(&mut self) -> u64 {
        let lo = u64::from(self.next_u32());
        let hi = u64::from(self.next_u32());
        (hi << 32) | lo
    }
}

fn star_ring(cx: f64, cy: f64, r_min: f64, r_max: f64, n: usize, cw: bool, rng: &mut PhiloxStream) -> Ring {
    let mut pts = Vec::with_capacity(n + 1);
    let tau = std::f64::consts::TAU;
    for k in 0..n {
        let idx = if cw { (n - k) % n } else { k };
        let u = (rng.next_u64() as f64) / (u64::MAX as f64);
        let r = r_min + u * (r_max - r_min);
        let theta = tau * (idx as f64) / (n as f64);
        pts.push([cx + r * theta.cos(), cy + r * theta.sin()]);
    }
    pts.push(pts[0]);
    Ring(pts)
}

#[test]
fn prop_valid_polygons_round_trip_all_formats() {
    let mut rng = PhiloxStream::new("BD-135/prop_valid_round_trip/v1", 135);

    for case in 0..1_000u64 {
        let cx = ((rng.next_u64() % 10_000) as f64) - 5_000.0;
        let cy = ((rng.next_u64() % 10_000) as f64) - 5_000.0;
        let n_ext = 5 + (rng.next_u64() as usize % 8);
        // Exterior CW shell with radius in [100, 140].
        let exterior = star_ring(cx, cy, 100.0, 140.0, n_ext, true, &mut rng);

        // 0..=3 disjoint CCW holes placed at 120-degree sectors at radius 45 with hole radius in [10, 18].
        let n_holes = (rng.next_u64() as usize) % 4;
        let mut holes = Vec::with_capacity(n_holes);
        for h in 0..n_holes {
            let ang = std::f64::consts::TAU * (h as f64) / 3.0;
            let hx = cx + 45.0 * ang.cos();
            let hy = cy + 45.0 * ang.sin();
            let n_h = 4 + (rng.next_u64() as usize % 5);
            holes.push(star_ring(hx, hy, 10.0, 18.0, n_h, false, &mut rng));
        }

        let geom = Geometry::Polygon(Polygon { exterior, holes });
        validate(&geom, &FeatureRef::stage3("prop_valid", case, true))
            .unwrap_or_else(|e| panic!("seeded star polygon {case} failed validation: {e:?}"));

        // WKB bit-exact round-trip
        let wkb_back = from_wkb(&to_wkb(&geom)).expect("wkb");
        assert_eq!(wkb_back, geom, "WKB mismatch on case {case}");

        // WKT bit-exact round-trip
        let wkt_back = from_wkt(&to_wkt(&geom)).expect("wkt");
        assert_eq!(wkt_back, geom, "WKT mismatch on case {case}");

        // GPKG blob bit-exact round-trip
        let (srs, gpkg_back) = from_gpkg_blob(&to_gpkg_blob(5070, &geom)).expect("gpkg blob");
        assert_eq!(srs, 5070);
        assert_eq!(gpkg_back, geom, "GPKG blob mismatch on case {case}");

        // Shapefile bit-exact round-trip (CW shell + CCW holes preserve exact ring & vertex order)
        let layer = Layer {
            features: vec![Feature {
                fid: 1,
                geometry: geom.clone(),
                attrs: vec![],
            }],
            crs: CrsEvidence::None,
            dropped_deleted: 0,
            dropped_zm_ordinates: 0,
        };
        let shp_bytes = shp::write(&layer).expect("shp write");
        let shp_back = shp::read(
            &shp_bytes.shp,
            &shp_bytes.shx,
            &shp_bytes.dbf,
            None,
            Some(&shp_bytes.cpg),
        )
        .expect("shp read");
        assert_eq!(shp_back.features[0].geometry, geom, "SHP mismatch on case {case}");
    }
}

#[test]
fn prop_bowties_always_refused() {
    let mut rng = PhiloxStream::new("BD-135/prop_bowties/v1", 136);

    for case in 0..1_000u64 {
        let x0 = ((rng.next_u64() % 10_000) as f64) - 5_000.0;
        let y0 = ((rng.next_u64() % 10_000) as f64) - 5_000.0;
        let dx = 1.0 + ((rng.next_u64() % 10_000) as f64) * 0.01;
        let dy = 1.0 + ((rng.next_u64() % 10_000) as f64) * 0.01;
        let jx = ((rng.next_u64() % 100) as f64) * 0.001;
        let jy = ((rng.next_u64() % 100) as f64) * 0.001;
        // Twisted quad: (x0, y0) -> (x0+dx+jx, y0+dy) -> (x0+dx, y0+jy) -> (x0, y0+dy+jy) -> close.
        let bowtie = Geometry::Polygon(Polygon {
            exterior: Ring(vec![
                [x0, y0],
                [x0 + dx + jx, y0 + dy],
                [x0 + dx, y0 + jy],
                [x0, y0 + dy + jy],
                [x0, y0],
            ]),
            holes: vec![],
        });
        let err = validate(&bowtie, &FeatureRef::stage3("prop_bowtie", case, true))
            .expect_err("bowtie must always refuse 131");
        assert_ref_131(&err, case, 3);
    }
}

/// Independent exact `i128` shoelace doubled-area routine (`BD-142` unit oracle check).
fn exact_ring_signed_area2_mm2(ring: &[[i64; 2]]) -> i128 {
    let mut sum = 0i128;
    for w in ring.windows(2) {
        sum += i128::from(w[0][0]) * i128::from(w[1][1])
            - i128::from(w[1][0]) * i128::from(w[0][1]);
    }
    sum
}

fn exact_polygon_area_mm2_x2(poly: &PolygonMm) -> i128 {
    let mut total = exact_ring_signed_area2_mm2(&poly.exterior.0).abs();
    for h in &poly.holes {
        total -= exact_ring_signed_area2_mm2(&h.0).abs();
    }
    total
}

#[test]
fn exact_shoelace_mm2_matches_integer_oracle() {
    // Hand-computed concave notched polygon shifted to realistic EPSG:5070 mm coordinates
    // (~2.5e9 mm, where cross products exceed f64's exact 2^53 range!) with two interior holes:
    //   Outer box 100 m × 80 m = 8,000 m² = 8,000,000,000 mm²
    //   minus concave notch [40..60 m] × [50..80 m] (20 m × 30 m = 600 m² = 600,000,000 mm²)
    //   minus hole 1 [10..25 m] × [10..30 m] (15 m × 20 m = 300 m² = 300,000,000 mm²)
    //   minus hole 2 [70..90 m] × [15..45 m] (20 m × 30 m = 600 m² = 600,000,000 mm²)
    //   Exact analytic area = 6,500 m² = 6,500,000,000 mm² = 65,000,000 cm².
    let ox = 2_450_000_000_i64;
    let oy = 1_350_000_000_i64;
    let p = |x_m: i64, y_m: i64| [ox + x_m * 1_000, oy + y_m * 1_000];
    let poly = PolygonMm {
        exterior: RingMm(vec![
            p(0, 0),
            p(100, 0),
            p(100, 80),
            p(60, 80),
            p(60, 50),
            p(40, 50),
            p(40, 80),
            p(0, 80),
            p(0, 0),
        ]),
        holes: vec![
            RingMm(vec![p(10, 10), p(10, 30), p(25, 30), p(25, 10), p(10, 10)]),
            RingMm(vec![p(70, 15), p(70, 45), p(90, 45), p(90, 15), p(70, 15)]),
        ],
    };

    validate_quantized(
        &GeometryMm::Polygon(poly.clone()),
        &FeatureRef::stage3("exact_shoelace_kat", 1, true),
    )
    .expect("notched holed polygon is OGC SF 1.2.1 valid");

    let area_x2 = exact_polygon_area_mm2_x2(&poly);
    assert_eq!(area_x2 % 2, 0);
    let area_mm2 = area_x2 / 2;
    assert_eq!(area_mm2, 6_500_000_000_i128);
    assert_eq!(area_mm2 / 100, 65_000_000_i128);

    // Cross-check against exact rational overlay_grid on a 30 m grid (origin at (ox, oy)).
    let grid = super::GridSpec {
        cell_m: 30,
        tile_cells: 16,
        grid_origin_mm: [ox, oy],
    };
    let ov = super::overlay_grid(
        &grid,
        &[super::OverlayPolygon {
            layer: 0,
            unit_key: "KAT".to_owned(),
            source_id: "kat".to_owned(),
            fid: 1,
            polygon: poly,
        }],
        &[],
    )
    .expect("overlay notched holed polygon");
    let overlay_cm2: u128 = ov
        .cells
        .iter()
        .flat_map(|c| c.faces.iter())
        .filter(|f| f.slots[0].contains("KAT"))
        .map(|f| u128::from(f.area_cm2))
        .sum();
    let n_atoms: u128 = ov
        .cells
        .iter()
        .flat_map(|c| c.faces.iter())
        .filter(|f| f.slots[0].contains("KAT"))
        .count() as u128;
    assert!(
        overlay_cm2.abs_diff(65_000_000) <= n_atoms,
        "overlay {overlay_cm2} cm² differs from exact 65,000,000 cm² by more than {n_atoms} atoms"
    );
}
