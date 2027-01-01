#![forbid(unsafe_code)]
//! Main-closure integration tests for `BD-142` (`GATE-GEO-01`, §13.8, `INV-LB-1`, `B3D-WP-04-44`,
//! `B3D-WP-00-12`): oracle-lane 10/10/15 cm² overlap KAT, planted non-conserving tile (`130`,
//! exit `8`), `FFOREST_GATE_MEASURE` P-8 document shape, and `#[ignore]` FS-1 two-producer check.

#[path = "common/mod.rs"]
mod common;

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{AoaId, Digest32, LandbaseId, SmzId};
use fforest_core::refusal::REF_130;
use fforest_core::units::{EvidenceClass, Known};
use fforest_landbase::{LandbaseView, Producer, UnitRef, encode, encode_structural, load};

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

fn build_gate_geo_01_measure_doc(
    inputs: &[String],
    results: &[(&str, &str, bool)],
    planted_130_observed: Option<i64>,
    planted_130_exit: i64,
    planted_digest: Digest32,
    pending_missing_fs1: bool,
) -> Vec<u8> {
    let controls = vec![Value::Array(vec![
        Value::str("planted_130"),
        Value::Int(130),
        planted_130_observed.map_or(Value::Null, |c| Value::Int(i128::from(c))),
        Value::Int(i128::from(planted_130_exit)),
        planted_digest.to_value(),
    ])];
    let thresholds = vec![
        Value::Array(vec![
            Value::str("generator_domain"),
            Value::str("GATE-GEO-01/v1"),
        ]),
        Value::Array(vec![Value::str("stands_count"), Value::str("200")]),
        Value::Array(vec![Value::str("smz_count"), Value::str("50")]),
        Value::Array(vec![
            Value::str("atom_tolerance"),
            Value::str("1 cm2 per CoverageAtom"),
        ]),
        Value::Array(vec![Value::str("cell_sum_cm2"), Value::str("9000000")]),
    ];
    let res_vals: Vec<Value> = results
        .iter()
        .map(|&(k, v, met)| Value::Array(vec![Value::str(k), Value::str(v), Value::Bool(met)]))
        .collect();

    let mut fields: Vec<(&str, Value)> = vec![
        ("controls", Value::Array(controls)),
        (
            "inputs",
            Value::Array(inputs.iter().map(Value::str).collect()),
        ),
        ("n", Value::Int(250)),
        ("n_eff", Value::Null),
        ("results", Value::Array(res_vals)),
        ("synthetic", Value::Bool(true)),
        ("thresholds", Value::Array(thresholds)),
    ];
    if pending_missing_fs1 {
        fields.push(("verdict", Value::str("Pending")));
    }
    canonical::encode(&obj(fields)).expect("GATE-GEO-01 measure doc P-8")
}

#[test]
fn oracle_overlap_kat_10_10_15() {
    let mut a = common::build_lb1_min_artifact();
    a.manifest.producer = Producer::ExternalOracle {
        tool: "gdal".to_owned(),
        version: "3.9.0".to_owned(),
    };
    for r in &mut a.tables.areas {
        r.area.class = EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0; 32])),
        };
    }
    let sealed = encode(&a).expect("encode oracle KAT");
    let lb = load(&sealed.bytes, &sealed.id).expect("INV-LB-1 load oracle KAT");
    assert!(matches!(lb.manifest().producer, Producer::ExternalOracle { .. }));

    let Known::Is(cov_a) = lb.coverage(UnitRef::Smz(SmzId::new("A").unwrap())) else {
        panic!("expected SMZ A coverage");
    };
    let Known::Is(cov_b) = lb.coverage(UnitRef::Smz(SmzId::new("B").unwrap())) else {
        panic!("expected SMZ B coverage");
    };
    let sum_a: u64 = cov_a.iter().map(|c| u64::from(c.area_cm2)).sum();
    let sum_b: u64 = cov_b.iter().map(|c| u64::from(c.area_cm2)).sum();
    let mut union_ab = 0u64;
    for g in &lb.tables().atoms {
        for atom in &g.atoms {
            let slot = atom.slots[2] as usize;
            if let Some(m) = lb.tables().dict_smz.get(slot)
                && m.iter().any(|x| x.as_str() == "A" || x.as_str() == "B")
            {
                union_ab += u64::from(atom.area_cm2);
            }
        }
    }
    assert_eq!(sum_a, 10);
    assert_eq!(sum_b, 10);
    assert_eq!(union_ab, 15);
}

#[test]
fn planted_non_conserving_tile_refuses_130() {
    let mut a = common::build_lb1_min_artifact();
    a.tables.atoms[0].atoms[0].area_cm2 += 1;
    let sealed = encode_structural(&a).expect("re-seal planted tile");
    let err = load(&sealed.bytes, &sealed.id).expect_err("non-conserving tile must refuse 130");
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit().0, 8);
    let loc = err.where_().as_str();
    assert!(
        loc.contains("tile") || loc.contains("atom") || loc.contains("cell") || loc.contains("inv_lb1"),
        "expected conservation locator, got: {loc}"
    );
}

#[test]
fn measurement_document_shape() {
    let inputs = vec![
        "ingest/crates/fforest-geo/tests/fixtures/gate_geo_01/generator.toml".to_owned(),
        "ingest/crates/fforest-geo/tests/fixtures/gate_geo_01/analytic.tsv".to_owned(),
    ];
    let results = vec![
        ("stands_200", "200/200", true),
        ("smz_50", "50/50", true),
        ("cells_9e6", "exact", true),
        ("overlap_kat_geo", "10,10,15", true),
        ("overlap_kat_oracle", "10,10,15", true),
    ];
    let d = Digest32::derive("GATE-GEO-01/planted130", b"FFOREST-REF-130");
    let doc = build_gate_geo_01_measure_doc(&inputs, &results, Some(130), 8, d, false);
    let val = canonical::decode(&doc).expect("canonical P-8");
    let Value::Object(entries) = &val else {
        panic!("expected object");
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
    let Value::Array(ctrls) = val.get("controls").expect("controls") else {
        panic!("expected controls array");
    };
    assert_eq!(ctrls.len(), 1);
    let Value::Array(c0) = &ctrls[0] else {
        panic!("expected control tuple");
    };
    assert_eq!(c0[0], Value::str("planted_130"));
    assert_eq!(c0[1], Value::Int(130));
    assert_eq!(c0[2], Value::Int(130));
    assert_eq!(c0[3], Value::Int(8));

    let p_doc = build_gate_geo_01_measure_doc(&inputs, &results, Some(130), 8, d, true);
    let p_val = canonical::decode(&p_doc).expect("pending P-8");
    assert_eq!(p_val.get("verdict"), Some(&Value::str("Pending")));
}

#[test]
#[ignore = "requires FFOREST_FS1_GEO / FFOREST_FS1_ORACLE hex IDs and payload env vars"]
fn fs1_every_tile_conserves_both_producers() {
    let geo_id = std::env::var("FFOREST_FS1_GEO").ok();
    let ora_id = std::env::var("FFOREST_FS1_ORACLE").ok();
    let geo_hex = std::env::var("FFOREST_FS1_GEO_HEX").ok();
    let ora_hex = std::env::var("FFOREST_FS1_ORACLE_HEX").ok();
    let (Some(g_id), Some(o_id), Some(g_bytes), Some(o_bytes)) =
        (geo_id, ora_id, geo_hex, ora_hex)
    else {
        let d = Digest32::derive("GATE-GEO-01/pending", b"unset");
        let p = build_gate_geo_01_measure_doc(&[], &[], Some(130), 8, d, true);
        let pv = canonical::decode(&p).expect("pending doc");
        assert_eq!(pv.get("verdict"), Some(&Value::str("Pending")));
        panic!("Pending: FFOREST_FS1_GEO[_HEX] and FFOREST_FS1_ORACLE[_HEX] must be set");
    };
    for (label, id_hex, bytes_hex) in [("geo", g_id, g_bytes), ("oracle", o_id, o_bytes)] {
        let id = LandbaseId(Digest32::from_hex_full(&id_hex).expect("valid hex id"));
        let bytes = decode_hex_bytes(&bytes_hex);
        let lb = load(&bytes, &id).expect("INV-LB-1 conservation on every tile");
        assert!(!lb.tables().atoms.is_empty(), "{label} has no stored tiles");
    }
}
