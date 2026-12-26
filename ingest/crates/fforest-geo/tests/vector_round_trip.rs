//! Integration round-trip and CRS-evidence tests for `fforest-geo::{vector, shp}` (`BD-135`).

use fforest_geo::shp;
use fforest_geo::vector::{
    CrsEvidence, Feature, FeatureRef, Geometry, Layer, Polygon, Ring, Value, from_gpkg_blob,
    from_wkb, from_wkt, to_gpkg_blob, to_wkb, to_wkt, validate,
};

fn cw_rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Ring {
    Ring(vec![[x0, y0], [x0, y1], [x1, y1], [x1, y0], [x0, y0]])
}

fn ccw_rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Ring {
    Ring(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]])
}

fn assert_ring_bit_eq(a: &Ring, b: &Ring) {
    assert_eq!(a.0.len(), b.0.len(), "ring vertex count mismatch");
    for (i, (pa, pb)) in a.0.iter().zip(b.0.iter()).enumerate() {
        assert_eq!(pa[0].to_bits(), pb[0].to_bits(), "ring x bit mismatch at {i}");
        assert_eq!(pa[1].to_bits(), pb[1].to_bits(), "ring y bit mismatch at {i}");
    }
}

fn assert_geom_bit_eq(a: &Geometry, b: &Geometry) {
    match (a, b) {
        (Geometry::Point(pa), Geometry::Point(pb)) => {
            assert_eq!(pa[0].to_bits(), pb[0].to_bits());
            assert_eq!(pa[1].to_bits(), pb[1].to_bits());
        }
        (Geometry::MultiPoint(va), Geometry::MultiPoint(vb))
        | (Geometry::LineString(va), Geometry::LineString(vb)) => {
            assert_eq!(va.len(), vb.len());
            for (pa, pb) in va.iter().zip(vb.iter()) {
                assert_eq!(pa[0].to_bits(), pb[0].to_bits());
                assert_eq!(pa[1].to_bits(), pb[1].to_bits());
            }
        }
        (Geometry::MultiLineString(la), Geometry::MultiLineString(lb)) => {
            assert_eq!(la.len(), lb.len());
            for (sa, sb) in la.iter().zip(lb.iter()) {
                assert_eq!(sa.len(), sb.len());
                for (pa, pb) in sa.iter().zip(sb.iter()) {
                    assert_eq!(pa[0].to_bits(), pb[0].to_bits());
                    assert_eq!(pa[1].to_bits(), pb[1].to_bits());
                }
            }
        }
        (Geometry::Polygon(pa), Geometry::Polygon(pb)) => {
            assert_ring_bit_eq(&pa.exterior, &pb.exterior);
            assert_eq!(pa.holes.len(), pb.holes.len());
            for (ha, hb) in pa.holes.iter().zip(pb.holes.iter()) {
                assert_ring_bit_eq(ha, hb);
            }
        }
        (Geometry::MultiPolygon(ma), Geometry::MultiPolygon(mb)) => {
            assert_eq!(ma.len(), mb.len());
            for (pa, pb) in ma.iter().zip(mb.iter()) {
                assert_ring_bit_eq(&pa.exterior, &pb.exterior);
                assert_eq!(pa.holes.len(), pb.holes.len());
                for (ha, hb) in pa.holes.iter().zip(pb.holes.iter()) {
                    assert_ring_bit_eq(ha, hb);
                }
            }
        }
        (Geometry::Empty, Geometry::Empty) => {}
        _ => panic!("geometry variant mismatch: {a:?} vs {b:?}"),
    }
}

fn fixture_polygon_layer() -> Layer {
    Layer {
        features: vec![
            Feature {
                fid: 1,
                geometry: Geometry::Polygon(Polygon {
                    exterior: cw_rect(-84.500_000_125, 32.125_000_062_5, -84.25, 32.375),
                    holes: vec![ccw_rect(-84.42, 32.18, -84.33, 32.27)],
                }),
                attrs: vec![
                    ("STAND".to_owned(), Value::Text("PINE-01".to_owned())),
                    ("ACRES".to_owned(), Value::Decimal("412.75000000123".to_owned())),
                    ("SMZ".to_owned(), Value::Bool(Some(false))),
                    ("CRUISE".to_owned(), Value::Date("20260401".to_owned())),
                ],
            },
            Feature {
                fid: 2,
                geometry: Geometry::MultiPolygon(vec![
                    Polygon {
                        exterior: cw_rect(-84.10, 32.10, -84.00, 32.20),
                        holes: vec![],
                    },
                    Polygon {
                        exterior: cw_rect(-83.90, 32.10, -83.70, 32.30),
                        holes: vec![ccw_rect(-83.85, 32.15, -83.75, 32.25)],
                    },
                ]),
                attrs: vec![
                    ("STAND".to_owned(), Value::Text("HDWD-02".to_owned())),
                    ("ACRES".to_owned(), Value::Decimal("88.125".to_owned())),
                    ("SMZ".to_owned(), Value::Bool(Some(true))),
                    ("CRUISE".to_owned(), Value::Date("20260402".to_owned())),
                ],
            },
        ],
        crs: CrsEvidence::Prj(
            "GEOGCS[\"GCS_North_American_1983\",DATUM[\"D_North_American_1983\",SPHEROID[\"GRS_1980\",6378137.0,298.257222101]],PRIMEM[\"Greenwich\",0.0],UNIT[\"Degree\",0.0174532925199433]]".to_owned(),
        ),
        dropped_deleted: 0,
        dropped_zm_ordinates: 0,
    }
}

#[test]
fn shapefile_round_trip() {
    let orig = fixture_polygon_layer();
    for feat in &orig.features {
        validate(&feat.geometry, &FeatureRef::stage3("hand_shp", feat.fid, true)).expect("valid");
    }
    let bytes1 = shp::write(&orig).expect("write 1");
    let read1 = shp::read(
        &bytes1.shp,
        &bytes1.shx,
        &bytes1.dbf,
        bytes1.prj.as_deref(),
        Some(&bytes1.cpg),
    )
    .expect("read 1");
    let bytes2 = shp::write(&read1).expect("write 2");
    let read2 = shp::read(
        &bytes2.shp,
        &bytes2.shx,
        &bytes2.dbf,
        bytes2.prj.as_deref(),
        Some(&bytes2.cpg),
    )
    .expect("read 2");

    assert_eq!(read1.features.len(), orig.features.len());
    assert_eq!(read2.features.len(), orig.features.len());
    assert_eq!(read1.crs, orig.crs);
    assert_eq!(read2.crs, orig.crs);
    for ((a, b), c) in orig
        .features
        .iter()
        .zip(read1.features.iter())
        .zip(read2.features.iter())
    {
        assert_eq!(a.fid, b.fid);
        assert_eq!(b.fid, c.fid);
        assert_geom_bit_eq(&a.geometry, &b.geometry);
        assert_geom_bit_eq(&b.geometry, &c.geometry);
        assert_eq!(a.attrs, b.attrs);
        assert_eq!(b.attrs, c.attrs);
    }

    // Also round-trip lines and points through shapefile.
    let roads = Layer {
        features: vec![Feature {
            fid: 1,
            geometry: Geometry::MultiLineString(vec![
                vec![[-84.5, 32.1], [-84.4, 32.2]],
                vec![[-84.3, 32.1], [-84.2, 32.3]],
            ]),
            attrs: vec![("ROAD".to_owned(), Value::Text("FR-42".to_owned()))],
        }],
        crs: CrsEvidence::None,
        dropped_deleted: 0,
        dropped_zm_ordinates: 0,
    };
    let r_bytes = shp::write(&roads).unwrap();
    let r_back = shp::read(&r_bytes.shp, &r_bytes.shx, &r_bytes.dbf, None, Some(&r_bytes.cpg)).unwrap();
    assert_geom_bit_eq(&roads.features[0].geometry, &r_back.features[0].geometry);
    assert_eq!(roads.features[0].attrs, r_back.features[0].attrs);
}

#[test]
fn wkb_round_trip() {
    let orig = fixture_polygon_layer();
    for f in &orig.features {
        let back = from_wkb(&to_wkb(&f.geometry)).expect("wkb round trip");
        assert_geom_bit_eq(&f.geometry, &back);
    }
    let mp = Geometry::MultiPoint(vec![[-84.123_456_789, 32.987_654_321], [0.0, -0.0]]);
    let back_mp = from_wkb(&to_wkb(&mp)).unwrap();
    assert_geom_bit_eq(&mp, &back_mp);
}

#[test]
fn wkt_round_trip() {
    let orig = fixture_polygon_layer();
    for f in &orig.features {
        let back = from_wkt(&to_wkt(&f.geometry)).expect("wkt round trip");
        assert_geom_bit_eq(&f.geometry, &back);
    }
}

#[test]
fn gpkg_blob_round_trip() {
    let orig = fixture_polygon_layer();
    for f in &orig.features {
        let (srs_id, back) = from_gpkg_blob(&to_gpkg_blob(4269, &f.geometry)).expect("gpkg blob");
        assert_eq!(srs_id, 4269);
        assert_geom_bit_eq(&f.geometry, &back);
    }
}

#[test]
fn vector_layers_carry_crs_evidence() {
    let orig = fixture_polygon_layer();
    let bytes = shp::write(&orig).unwrap();
    let with_prj = shp::read(
        &bytes.shp,
        &bytes.shx,
        &bytes.dbf,
        bytes.prj.as_deref(),
        Some(&bytes.cpg),
    )
    .unwrap();
    assert!(matches!(with_prj.crs, CrsEvidence::Prj(_)));

    let without_prj = shp::read(&bytes.shp, &bytes.shx, &bytes.dbf, None, Some(&bytes.cpg)).unwrap();
    assert_eq!(without_prj.crs, CrsEvidence::None);
}
