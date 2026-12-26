//! Pure bytes-in probe for `fforest-geo::{vector, shp}` (`BD-135`).
//! ZERO filesystem, clock, or `std::process::Command` access.

use std::collections::BTreeMap;
use std::process::ExitCode;

use fforest_core::ids::Digest32;
use fforest_core::units::Ratio;
use fforest_geo::shp;
use fforest_geo::vector::{
    CrsCheck, CrsDef, CrsEvidence, CrsRows, Feature, FeatureRef, Geometry, GeometryMm, Layer,
    Polygon, PolygonMm, ReadOptions, Ring, RingMm, Value, check_declared_crs, from_gpkg_blob,
    from_wkb, from_wkt, parse_exact_decimal_ratio, to_gpkg_blob, to_wkb, to_wkt, validate,
    validate_quantized,
};

struct ProbeCrs;

impl CrsRows for ProbeCrs {
    fn row(&self, code: &str) -> Option<CrsDef> {
        if code == "EPSG:5070" {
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
        } else {
            None
        }
    }

    fn esri_method(&self, name: &str) -> Option<String> {
        (name == "Albers").then(|| "Albers Equal Area".to_owned())
    }
}

const PRJ_5070: &str = concat!(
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

fn sample_layer() -> Layer {
    Layer {
        features: vec![Feature {
            fid: 1,
            geometry: Geometry::Polygon(Polygon {
                exterior: Ring(vec![
                    [0.0, 0.0],
                    [0.0, 100.0],
                    [100.0, 100.0],
                    [100.0, 0.0],
                    [0.0, 0.0],
                ]),
                holes: vec![Ring(vec![
                    [20.0, 20.0],
                    [40.0, 20.0],
                    [40.0, 40.0],
                    [20.0, 40.0],
                    [20.0, 20.0],
                ])],
            }),
            attrs: vec![
                ("STAND".to_owned(), Value::Text("ST-1".to_owned())),
                ("ACRES".to_owned(), Value::Decimal("123.45678901234".to_owned())),
            ],
        }],
        crs: CrsEvidence::Prj(PRJ_5070.to_owned()),
        dropped_deleted: 0,
        dropped_zm_ordinates: 0,
    }
}

fn canonical_layer_digest(layer: &Layer) -> Digest32 {
    let mut buf = Vec::new();
    for f in &layer.features {
        buf.extend_from_slice(&f.fid.to_le_bytes());
        buf.extend_from_slice(&to_wkb(&f.geometry));
        for (k, v) in &f.attrs {
            buf.extend_from_slice(k.as_bytes());
            buf.push(0);
            buf.extend_from_slice(format!("{v:?}").as_bytes());
            buf.push(0);
        }
    }
    Digest32::derive("BD-135/canonical-feature-dump", &buf)
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(step) = args.next() else {
        eprintln!("usage: geo_vector_probe <step>");
        return ExitCode::from(2);
    };

    match step.as_str() {
        "shp_round_trip" => {
            let layer = sample_layer();
            let d0 = canonical_layer_digest(&layer);
            match shp::write(&layer).and_then(|b| {
                shp::read(&b.shp, &b.shx, &b.dbf, b.prj.as_deref(), Some(&b.cpg))
            }) {
                Ok(back) => {
                    let d1 = canonical_layer_digest(&back);
                    if d0 == d1 {
                        println!("{}", d1.to_hex());
                        ExitCode::SUCCESS
                    } else {
                        eprintln!("digest mismatch");
                        ExitCode::from(1)
                    }
                }
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "wkb_round_trip" => {
            let g = sample_layer().features.remove(0).geometry;
            let b1 = to_wkb(&g);
            match from_wkb(&b1) {
                Ok(back) if to_wkb(&back) == b1 => {
                    println!("{}", Digest32::derive("BD-135/wkb", &b1).to_hex());
                    ExitCode::SUCCESS
                }
                Ok(_) => ExitCode::from(1),
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "wkt_round_trip" => {
            let g = sample_layer().features.remove(0).geometry;
            let s1 = to_wkt(&g);
            match from_wkt(&s1) {
                Ok(back) if to_wkt(&back) == s1 => {
                    println!("{}", Digest32::derive("BD-135/wkt", s1.as_bytes()).to_hex());
                    ExitCode::SUCCESS
                }
                Ok(_) => ExitCode::from(1),
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "gpkg_blob_round_trip" => {
            let g = sample_layer().features.remove(0).geometry;
            let blob = to_gpkg_blob(5070, &g);
            match from_gpkg_blob(&blob) {
                Ok((5070, back)) if to_gpkg_blob(5070, &back) == blob => {
                    println!("{}", Digest32::derive("BD-135/gpkg-blob", &blob).to_hex());
                    ExitCode::SUCCESS
                }
                Ok(_) => ExitCode::from(1),
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "invalid_self_intersection" => {
            let g = Geometry::Polygon(Polygon {
                exterior: Ring(vec![
                    [0.0, 0.0],
                    [10.0, 10.0],
                    [10.0, 0.0],
                    [0.0, 10.0],
                    [0.0, 0.0],
                ]),
                holes: vec![],
            });
            match validate(&g, &FeatureRef::stage3("probe", 1, true)) {
                Ok(()) => ExitCode::from(1),
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "invalid_unclosed_ring" => {
            let g = Geometry::Polygon(Polygon {
                exterior: Ring(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]),
                holes: vec![],
            });
            match validate(&g, &FeatureRef::stage3("probe", 2, true)) {
                Ok(()) => ExitCode::from(1),
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "invalid_bad_hole" => {
            let g = Geometry::Polygon(Polygon {
                exterior: Ring(vec![
                    [0.0, 0.0],
                    [0.0, 10.0],
                    [10.0, 10.0],
                    [10.0, 0.0],
                    [0.0, 0.0],
                ]),
                holes: vec![Ring(vec![
                    [20.0, 20.0],
                    [30.0, 20.0],
                    [30.0, 30.0],
                    [20.0, 30.0],
                    [20.0, 20.0],
                ])],
            });
            match validate(&g, &FeatureRef::stage3("probe", 3, true)) {
                Ok(()) => ExitCode::from(1),
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "quantization_collapse" => {
            let g = GeometryMm::Polygon(PolygonMm {
                exterior: RingMm(vec![[0, 0], [10_000, 0], [10_000, 0], [0, 0], [0, 0]]),
                holes: vec![],
            });
            match validate_quantized(&g, &FeatureRef::stage5_quantized("probe", 4, true)) {
                Ok(()) => ExitCode::from(1),
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "outside_subset" => match from_wkt("GEOMETRYCOLLECTION (POINT (0 0))") {
            Ok(_) => ExitCode::from(1),
            Err(e) => {
                eprintln!("{} {}", e.code(), e.what());
                ExitCode::from(e.exit().0)
            }
        },
        "drop_zm" => {
            match fforest_geo::vector::from_wkt_with_options(
                "POLYGON Z ((0 0 1, 0 10 2, 10 10 3, 10 0 4, 0 0 1))",
                ReadOptions { drop_zm: true },
            ) {
                Ok((_, dropped)) if dropped == 5 => {
                    println!("dropped_zm_ordinates={dropped}");
                    ExitCode::SUCCESS
                }
                Ok((_, dropped)) => {
                    eprintln!("unexpected dropped count {dropped}");
                    ExitCode::from(1)
                }
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "crs_evidence_reported" => {
            let ev = CrsEvidence::Prj(PRJ_5070.to_owned());
            match check_declared_crs(&ev, "EPSG:5070", &ProbeCrs) {
                Ok(CrsCheck::Matched) => {
                    println!(
                        "prj_digest={}",
                        Digest32::derive("BD-135/prj", PRJ_5070.as_bytes()).to_hex()
                    );
                    ExitCode::SUCCESS
                }
                Ok(_) => ExitCode::from(1),
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        "crs_mismatch" => {
            let ev = CrsEvidence::Prj(PRJ_5070.replace("298.257222101", "298.257222102"));
            match check_declared_crs(&ev, "EPSG:5070", &ProbeCrs) {
                Ok(_) => ExitCode::from(1),
                Err(e) => {
                    eprintln!("{} {}", e.code(), e.what());
                    ExitCode::from(e.exit().0)
                }
            }
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
