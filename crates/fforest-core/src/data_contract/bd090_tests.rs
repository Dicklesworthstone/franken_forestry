//! BD-090 (§33.4 S0 data-contract types) unit, golden, negative, and 10^4-case property tests.
//!
//! Recorded property-test seed: `PROP_SEED = 0x5eed_0090_da7a_0001_u64`.

use std::any::TypeId;
use std::collections::{BTreeMap, BTreeSet};

use crate::authz::{Label, LabelTier, StatutoryFlag};
use crate::data_contract::{
    AllowedUse, BanReason, Cadence, CoverageMask, DataLaneProvenance, DataSourceRecord,
    EmittedCell, EmittedRow, Entitlement, EvidenceMethod, IngestLeafResult, IsolationBoundary,
    LicenceJoinError, LicenceSet, LicenceTier, LicenceTierKey, MirrorReceipt, MvcTier,
    NativeSupport, NoticeBundle, OutcomeVintageRule, ProductPolicy,
    ProductRecord, QuarantineReport, ResolverSourceSpec, RowState, SourceObligation, SourceRow,
    TerrainThresholds, Untrusted, ValidationCorpusManifest, decode, decode_sources_toml,
    decode_terrain_thresholds_toml, encode,
};
use crate::ids::{Digest32, Sha256};
use crate::refusal::{REF_218, REF_276, RefusalCode};
use crate::sha256::sha256;
use crate::time::{CivilDate, ForestTime, RecordTime, TimeBounds, TimeEvidence, TimeSource};
use crate::units::{ExactQty, MeasUnit};

const PROP_SEED: u64 = 0x5eed_0090_da7a_0001;
const PROP_CASES: usize = 10_000;

struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn next_bytes32(&mut self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for chunk in out.as_chunks_mut::<8>().0 {
            chunk.copy_from_slice(&self.next_u64().to_le_bytes());
        }
        out
    }
    fn next_bool(&mut self) -> bool {
        (self.next_u64() & 1) != 0
    }
}

fn assert_ref218<T: std::fmt::Debug>(res: Result<T, crate::refusal::Refusal>) {
    let err = res.expect_err("expected FFOREST-REF-218");
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit().0, 8);
}

fn check_golden<T: crate::canonical::Canonical + PartialEq + std::fmt::Debug>(
    name: &str,
    bytes: &[u8],
) -> T {
    let decoded: T = decode(bytes).unwrap_or_else(|e| panic!("decode {name}: {e:?}"));
    let reencoded = encode(&decoded).unwrap_or_else(|e| panic!("encode {name}: {e:?}"));
    assert_eq!(
        reencoded.as_slice(),
        bytes,
        "golden byte drift on {name}: reencoded={}",
        String::from_utf8_lossy(&reencoded)
    );
    let twice: T = decode(&reencoded).unwrap_or_else(|e| panic!("re-decode {name}: {e:?}"));
    assert_eq!(twice, decoded, "value mismatch on {name}");
    decoded
}

#[test]
fn golden_round_trip() {
    let _ = check_golden::<DataSourceRecord>(
        "datasource_record_t1.json",
        include_bytes!("../../tests/golden/data_contract/datasource_record_t1.json"),
    );
    let _ = check_golden::<DataSourceRecord>(
        "datasource_record_t2_masked.json",
        include_bytes!("../../tests/golden/data_contract/datasource_record_t2_masked.json"),
    );
    let _ = check_golden::<Vec<DataSourceRecord>>(
        "datasource_record_t3_t4.json",
        include_bytes!("../../tests/golden/data_contract/datasource_record_t3_t4.json"),
    );
    let _ = check_golden::<MirrorReceipt>(
        "mirror_receipt.json",
        include_bytes!("../../tests/golden/data_contract/mirror_receipt.json"),
    );
    let _ = check_golden::<MirrorReceipt>(
        "week1_receipt.json",
        include_bytes!("../../tests/golden/data_contract/week1_receipt.json"),
    );
    let _ = check_golden::<SourceRow>(
        "source_row_ldaf.json",
        include_bytes!("../../tests/golden/data_contract/source_row_ldaf.json"),
    );
    let _ = check_golden::<SourceRow>(
        "source_row_sk_sfvi.json",
        include_bytes!("../../tests/golden/data_contract/source_row_sk_sfvi.json"),
    );
    let _ = check_golden::<CoverageMask>(
        "covmask_gedi.json",
        include_bytes!("../../tests/golden/data_contract/covmask_gedi.json"),
    );
    let _ = check_golden::<CoverageMask>(
        "covmask_ssurgo_forprod.json",
        include_bytes!("../../tests/golden/data_contract/covmask_ssurgo_forprod.json"),
    );
    let _ = check_golden::<CoverageMask>(
        "covmask_ids_extent.json",
        include_bytes!("../../tests/golden/data_contract/covmask_ids_extent.json"),
    );
    let _ = check_golden::<ValidationCorpusManifest>(
        "corpus_mvc0.json",
        include_bytes!("../../tests/golden/data_contract/corpus_mvc0.json"),
    );
    let _ = check_golden::<ValidationCorpusManifest>(
        "corpus_fs2.json",
        include_bytes!("../../tests/golden/data_contract/corpus_fs2.json"),
    );
    let _ = check_golden::<ValidationCorpusManifest>(
        "corpus_synthetic.json",
        include_bytes!("../../tests/golden/data_contract/corpus_synthetic.json"),
    );
    let _ = check_golden::<ResolverSourceSpec>(
        "resolver_spec_first_pub.json",
        include_bytes!("../../tests/golden/data_contract/resolver_spec_first_pub.json"),
    );
    let _ = check_golden::<ResolverSourceSpec>(
        "resolver_spec_final_rev.json",
        include_bytes!("../../tests/golden/data_contract/resolver_spec_final_rev.json"),
    );
    let _ = check_golden::<DataLaneProvenance>(
        "provenance_empty.json",
        include_bytes!("../../tests/golden/data_contract/provenance_empty.json"),
    );
    let _ = check_golden::<DataLaneProvenance>(
        "provenance_mixed.json",
        include_bytes!("../../tests/golden/data_contract/provenance_mixed.json"),
    );
    let _ = check_golden::<NoticeBundle>(
        "notice_bundle.json",
        include_bytes!("../../tests/golden/data_contract/notice_bundle.json"),
    );
    let _ = check_golden::<Entitlement>(
        "entitlement_open_ended.json",
        include_bytes!("../../tests/golden/data_contract/entitlement_open_ended.json"),
    );
    let _ = check_golden::<IngestLeafResult>(
        "ingest_leaf_result.json",
        include_bytes!("../../tests/golden/data_contract/ingest_leaf_result.json"),
    );
    let _ = check_golden::<IngestLeafResult>(
        "ingest_leaf_result_refused.json",
        include_bytes!("../../tests/golden/data_contract/ingest_leaf_result_refused.json"),
    );
    let _ = check_golden::<Vec<QuarantineReport>>(
        "quarantine_report.json",
        include_bytes!("../../tests/golden/data_contract/quarantine_report.json"),
    );
    let _ = check_golden::<Vec<EmittedRow>>(
        "emitted_rows.json",
        include_bytes!("../../tests/golden/data_contract/emitted_rows.json"),
    );
}

#[test]
fn sha256_and_digest32_never_mix() {
    // Compile-fail doctests on `data_contract::encode` prove `Sha256` cannot be passed where
    // `Digest32` is expected and `From<Sha256> for Digest32` does not exist.
    assert_ne!(TypeId::of::<Sha256>(), TypeId::of::<Digest32>());
    let rec: DataSourceRecord = decode(include_bytes!(
        "../../tests/golden/data_contract/datasource_record_t2_masked.json"
    ))
    .unwrap();
    let _: Sha256 = rec.content_sha256;
    let _: Sha256 = rec.terms_sha256;
    let _: Option<Digest32> = rec.coverage_mask_ref;
}

#[test]
fn record_time_round_trip() {
    let rec: DataSourceRecord = decode(include_bytes!(
        "../../tests/golden/data_contract/datasource_record_t1.json"
    ))
    .unwrap();
    let rt: RecordTime = rec.retrieved;
    assert_eq!(rt.evidence.source, TimeSource::Mirror);
    assert!(rt.evidence.receipt.is_some());
    assert!(rt.lo <= rt.hi);
    let encoded = encode(&rt).unwrap();
    assert_eq!(decode::<RecordTime>(&encoded).unwrap(), rt);

    // Inverted lo > hi rejected both by constructor and P-8 decode.
    assert!(
        TimeBounds::new(
            ForestTime::from_micros(200),
            ForestTime::from_micros(100),
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .is_err()
    );
    let inverted = br#"{"evidence":{"receipt":null,"source":"Mirror"},"hi":100,"lo":200}"#;
    assert_ref218(decode::<RecordTime>(inverted));
}

#[test]
fn t2_notice_fields_survive() {
    let t2 = LicenceTier::T2OpenAttribution {
        licence_id: "CC-BY-4.0".into(),
        required_notice: "Contains synthetic notice".into(),
        change_note_required: true,
    };
    assert_eq!(decode::<LicenceTier>(&encode(&t2).unwrap()).unwrap(), t2);

    let t3 = LicenceTier::T3IsolatedOrFactsOnly {
        boundary: IsolationBoundary::SubprocessOnly,
        max_verbatim_bytes: 512,
    };
    assert_eq!(decode::<LicenceTier>(&encode(&t3).unwrap()).unwrap(), t3);

    assert!(LicenceTierKey::T1 < LicenceTierKey::T2);
    assert!(LicenceTierKey::T2 < LicenceTierKey::T3);
    assert!(LicenceTierKey::T3 < LicenceTierKey::T4);
}

#[test]
fn product_records_keep_method_lineage_support() {
    let rec: DataSourceRecord = decode(include_bytes!(
        "../../tests/golden/data_contract/datasource_record_t2_masked.json"
    ))
    .unwrap();
    assert_eq!(rec.products.len(), 2);
    assert_eq!(rec.products[0].method, EvidenceMethod::SensorRetrieval);
    assert_eq!(rec.products[1].method, EvidenceMethod::ModelBasedEstimate);
    assert_ne!(rec.products[0].error_model, rec.products[1].error_model);
    assert!(!rec.products[0].lineage.is_disjoint(&rec.products[1].lineage));
    assert_eq!(
        rec.products[0].native,
        Some(NativeSupport {
            cell_m: 30.0,
            positional_rmse_m: None,
        })
    );
    assert_eq!(
        rec.products[1].native,
        Some(NativeSupport {
            cell_m: 30.0,
            positional_rmse_m: Some(10.2),
        })
    );
}

#[test]
fn corpus_manifest_optional_fields() {
    let mvc0_bytes = include_bytes!("../../tests/golden/data_contract/corpus_mvc0.json");
    assert!(
        std::str::from_utf8(mvc0_bytes)
            .unwrap()
            .contains(r#""terrain_thresholds":null"#)
    );
    let mvc0: ValidationCorpusManifest = decode(mvc0_bytes).unwrap();
    assert!(!mvc0.synthetic);
    assert!(mvc0.terrain_thresholds.is_none());
    assert!(mvc0.pair_corpora.is_empty());

    let fs2: ValidationCorpusManifest =
        decode(include_bytes!("../../tests/golden/data_contract/corpus_fs2.json")).unwrap();
    assert_eq!(fs2.tier, MvcTier::Mvc1DualRegion);
    assert_eq!(
        fs2.terrain_thresholds.as_ref().unwrap().max_slope_permille,
        [100, 300, 500]
    );
    assert_eq!(fs2.pair_corpora.len(), 2);
    assert_ne!(fs2.pair_corpora[0], fs2.pair_corpora[1]);

    let syn: ValidationCorpusManifest = decode(include_bytes!(
        "../../tests/golden/data_contract/corpus_synthetic.json"
    ))
    .unwrap();
    assert!(syn.synthetic);
}

#[test]
fn terrain_thresholds_ascending() {
    let good = TerrainThresholds {
        region: "US-SE".into(),
        edition: "FS2-2026".into(),
        max_slope_permille: [100, 300, 500],
    };
    assert!(good.validate().is_ok());
    let bytes = encode(&good).unwrap();
    assert_eq!(decode::<TerrainThresholds>(&bytes).unwrap(), good);

    // Non-strict thresholds refuse 218 from P-8 bytes AND from TOML rows (never 527).
    for bad_p8 in [
        br#"{"edition":"FS2-2026","max_slope_permille":[300,100,500],"region":"US-SE"}"#.as_slice(),
        br#"{"edition":"FS2-2026","max_slope_permille":[100,100,500],"region":"US-SE"}"#.as_slice(),
        br#"{"edition":"FS2-2026","max_slope_permille":[100,500,500],"region":"US-SE"}"#.as_slice(),
    ] {
        assert_ref218(decode::<TerrainThresholds>(bad_p8));
    }

    let ok_toml = b"region = \"US-SE\"\nedition = \"FS2-2026\"\nmax_slope_permille = [100, 300, 500]\n";
    assert_eq!(decode_terrain_thresholds_toml(ok_toml).unwrap(), good);

    for bad_toml in [
        b"region = \"US-SE\"\nedition = \"FS2-2026\"\nmax_slope_permille = [300, 100, 500]\n".as_slice(),
        b"region = \"US-SE\"\nedition = \"FS2-2026\"\nmax_slope_permille = [100, 100, 500]\n".as_slice(),
    ] {
        assert_ref218(decode_terrain_thresholds_toml(bad_toml));
    }
}

#[test]
fn resolver_spec_keeps_basis_vintage_cadence() {
    let first = check_golden::<ResolverSourceSpec>(
        "resolver_spec_first_pub.json",
        include_bytes!("../../tests/golden/data_contract/resolver_spec_first_pub.json"),
    );
    assert_eq!(first.source_key, "tx.tfs.ttpt");
    assert_eq!(first.unit_basis, "USD/green_short_ton");
    assert_eq!(
        first.outcome_vintage_rule,
        OutcomeVintageRule::FirstPublicationHashed
    );
    assert_eq!(first.cadence, Cadence::Bimonthly);

    let final_rev = check_golden::<ResolverSourceSpec>(
        "resolver_spec_final_rev.json",
        include_bytes!("../../tests/golden/data_contract/resolver_spec_final_rev.json"),
    );
    assert_eq!(
        final_rev.outcome_vintage_rule,
        OutcomeVintageRule::FinalRevisionAtHorizon { lag_days: 90 }
    );
    assert_eq!(final_rev.cadence, Cadence::Quarterly);

    for cadence in [
        Cadence::Monthly,
        Cadence::Bimonthly,
        Cadence::Quarterly,
        Cadence::Annual,
    ] {
        let mut s = first.clone();
        s.cadence = cadence;
        assert_eq!(decode::<ResolverSourceSpec>(&encode(&s).unwrap()).unwrap(), s);
    }

    // Semantically invalid specs refuse 218 at validate AND decode.
    let mut bad_lag = first.clone();
    bad_lag.expected_lag_days = (72, 46);
    assert_ref218(bad_lag.validate());
    assert_ref218(decode::<ResolverSourceSpec>(
        br#"{"cadence":"Bimonthly","cluster_unit":"release_epoch","expected_lag_days":[72,46],"outcome_vintage_rule":"FirstPublicationHashed","prior_rho":[0.05,0.25],"region_domain":"us-south-tx-east","source_key":"tx.tfs.ttpt","stream_id":"tx.ttpt.pine_saw","unit_basis":"USD/green_short_ton"}"#,
    ));

    for bad_rho in [(0.4, 0.2), (f64::NAN, 0.1), (0.1, 1.5), (-0.1, 0.5)] {
        let mut s = first.clone();
        s.prior_rho = Some(bad_rho);
        assert_ref218(s.validate());
    }
    for bad_json in [
        br#"{"cadence":"Bimonthly","cluster_unit":"release_epoch","expected_lag_days":[46,72],"outcome_vintage_rule":"FirstPublicationHashed","prior_rho":[0.4,0.2],"region_domain":"us-south-tx-east","source_key":"tx.tfs.ttpt","stream_id":"tx.ttpt.pine_saw","unit_basis":"USD/green_short_ton"}"#.as_slice(),
        br#"{"cadence":"Bimonthly","cluster_unit":"release_epoch","expected_lag_days":[46,72],"outcome_vintage_rule":"FirstPublicationHashed","prior_rho":[0.1,1.5],"region_domain":"us-south-tx-east","source_key":"tx.tfs.ttpt","stream_id":"tx.ttpt.pine_saw","unit_basis":"USD/green_short_ton"}"#.as_slice(),
        br#"{"cadence":"Weekly","cluster_unit":"release_epoch","expected_lag_days":[46,72],"outcome_vintage_rule":"FirstPublicationHashed","prior_rho":null,"region_domain":"us-south-tx-east","source_key":"tx.tfs.ttpt","stream_id":"tx.ttpt.pine_saw","unit_basis":"USD/green_short_ton"}"#.as_slice(),
    ] {
        assert_ref218(decode::<ResolverSourceSpec>(bad_json));
    }
}

#[test]
fn provenance_empty_is_null_null_empty() {
    let empty = DataLaneProvenance::empty();
    assert!(!empty.synthetic);
    assert!(empty.mvc_tier.is_none());
    assert!(empty.license_ceiling.is_none());
    assert_eq!(empty.confidentiality_join, Label::public());
    assert!(empty.notice_digest.is_none());
    assert!(empty.coverage_gaps.is_empty());

    let p8 = String::from_utf8(encode(&empty).unwrap()).unwrap();
    assert!(p8.contains(r#""mvc_tier":null"#));
    assert!(p8.contains(r#""license_ceiling":null"#));
    assert!(p8.contains(r#""notice_digest":null"#));
    assert!(p8.contains(r#""coverage_gaps":[]"#));
    assert!(p8.contains(r#""synthetic":false"#));
}

#[test]
fn provenance_envelope_key_order() {
    let mixed: DataLaneProvenance = decode(include_bytes!(
        "../../tests/golden/data_contract/provenance_mixed.json"
    ))
    .unwrap();
    let env = String::from_utf8(mixed.to_envelope_json().unwrap()).unwrap();
    let keys_decl = [
        r#""synthetic":"#,
        r#""mvc_tier":"#,
        r#""license_ceiling":"#,
        r#""confidentiality_join":"#,
        r#""notice_digest":"#,
        r#""coverage_gaps":"#,
    ];
    let positions: Vec<usize> = keys_decl
        .iter()
        .map(|k| env.find(k).unwrap_or_else(|| panic!("missing {k} in {env}")))
        .collect();
    assert!(
        positions.windows(2).all(|w| w[0] < w[1]),
        "envelope keys not in declaration order: {positions:?} in {env}"
    );

    let p8 = String::from_utf8(encode(&mixed).unwrap()).unwrap();
    let keys_sorted = [
        r#""confidentiality_join":"#,
        r#""coverage_gaps":"#,
        r#""license_ceiling":"#,
        r#""mvc_tier":"#,
        r#""notice_digest":"#,
        r#""synthetic":"#,
    ];
    let sorted_pos: Vec<usize> = keys_sorted
        .iter()
        .map(|k| p8.find(k).unwrap_or_else(|| panic!("missing {k} in {p8}")))
        .collect();
    assert!(
        sorted_pos.windows(2).all(|w| w[0] < w[1]),
        "P-8 keys not byte-sorted: {sorted_pos:?} in {p8}"
    );
}

#[test]
fn noncanonical_refuses_218() {
    // Reordered keys
    assert_ref218(decode::<CoverageMask>(include_bytes!(
        "../../tests/golden/data_contract/negative/reordered_keys.json"
    )));
    // Duplicate key
    assert_ref218(decode::<CoverageMask>(include_bytes!(
        "../../tests/golden/data_contract/negative/duplicate_key.json"
    )));
    // Whitespace
    assert_ref218(decode::<CoverageMask>(include_bytes!(
        "../../tests/golden/data_contract/negative/whitespace.json"
    )));
    // 1.0 for integer
    assert_ref218(decode::<EmittedRow>(include_bytes!(
        "../../tests/golden/data_contract/negative/float_for_int.json"
    )));
    // Uppercase hex in Sha256
    assert_ref218(decode::<NoticeBundle>(include_bytes!(
        "../../tests/golden/data_contract/negative/uppercase_hex.json"
    )));
    // 63-hex digest
    assert_ref218(decode::<IngestLeafResult>(include_bytes!(
        "../../tests/golden/data_contract/negative/short_digest.json"
    )));
    // Trailing newline
    assert_ref218(decode::<MirrorReceipt>(include_bytes!(
        "../../tests/golden/data_contract/negative/trailing_newline.json"
    )));
    // NaN literal in JSON
    assert_ref218(decode::<NativeSupport>(
        br#"{"cell_m":NaN,"positional_rmse_m":null}"#,
    ));
}

#[test]
fn unversioned_key() {
    let mut rec: DataSourceRecord = decode(include_bytes!(
        "../../tests/golden/data_contract/datasource_record_t1.json"
    ))
    .unwrap();
    rec.source_id = "ldaf.quarterly.2026q1".into();
    assert_eq!(rec.unversioned_key(), "ldaf.quarterly");
    rec.source_id = "fia.fiadb.tx.2026".into();
    assert_eq!(rec.unversioned_key(), "fia.fiadb.tx");
}

#[test]
fn emitted_cells_all_variants() {
    let rows: Vec<EmittedRow> = decode(include_bytes!(
        "../../tests/golden/data_contract/emitted_rows.json"
    ))
    .unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].state, RowState::Emitted);
    assert_eq!(rows[1].state, RowState::Redacted);
    assert_eq!(rows[2].state, RowState::NotObservable);

    // Check every EmittedCell variant including quoted i128::MAX, IEEE-754 bits, lowercase hex Bytes, Qty(None).
    let raw = std::str::from_utf8(include_bytes!(
        "../../tests/golden/data_contract/emitted_rows.json"
    ))
    .unwrap();
    assert!(raw.contains(r#""170141183460469231731687303715884105727""#));
    assert!(raw.contains(&format!(r#"{{"Real":{}}}"#, 0.1_f64.to_bits())));
    assert!(raw.contains(r#"{"Bytes":"00deadbeef"}"#));
    assert!(raw.contains(r#"{"Qty":null}"#));
    assert!(raw.contains(r#"{"Text":"Loblolly pine"}"#));

    let reports: Vec<QuarantineReport> = decode(include_bytes!(
        "../../tests/golden/data_contract/quarantine_report.json"
    ))
    .unwrap();
    assert_eq!(reports.len(), 2);
    assert!(!reports[0].transferred);
    assert!(reports[1].transferred);
}

#[test]
fn source_row_round_trip() {
    let ldaf = check_golden::<SourceRow>(
        "source_row_ldaf.json",
        include_bytes!("../../tests/golden/data_contract/source_row_ldaf.json"),
    );
    assert_eq!(ldaf.key, "ldaf.quarterly");
    assert_eq!(format!("{}.2026q1", ldaf.key), "ldaf.quarterly.2026q1");

    // TOML decode without optional mvc_tier / dialect_id gives None.
    let minimal_toml = br#"
[[source]]
key = "ldaf.quarterly"
publisher = "Louisiana Department of Agriculture and Forestry"
canonical_url = "https://example.invalid/ldaf"
terms_url = "https://example.invalid/ldaf/terms"
[source.licence]
tier = "T1PublicDomain"
"#;
    let rows = decode_sources_toml(minimal_toml).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].mvc_tier, None);
    assert_eq!(rows[0].dialect_id, None);

    // Source-level `observation` / `is_observation` key refuses 218 (ADR-DATA-06).
    for forbidden in ["observation = true", "is_observation = true"] {
        let bad = format!(
            "[[source]]\nkey = \"x.y\"\npublisher = \"p\"\ncanonical_url = \"u\"\nterms_url = \"t\"\n{forbidden}\n[source.licence]\ntier = \"T1PublicDomain\"\n"
        );
        assert_ref218(decode_sources_toml(bad.as_bytes()));
    }

    // Duplicate key refuses 218.
    let dup = br#"
[[source]]
key = "ldaf.quarterly"
publisher = "LDAF"
canonical_url = "https://example.invalid/a"
terms_url = "https://example.invalid/t"
[source.licence]
tier = "T1PublicDomain"
[[source]]
key = "ldaf.quarterly"
publisher = "LDAF"
canonical_url = "https://example.invalid/b"
terms_url = "https://example.invalid/t"
[source.licence]
tier = "T1PublicDomain"
"#;
    assert_ref218(decode_sources_toml(dup));

    // Missing publisher refuses 218.
    let missing_pub = br#"
[[source]]
key = "ldaf.quarterly"
canonical_url = "https://example.invalid/a"
terms_url = "https://example.invalid/t"
[source.licence]
tier = "T1PublicDomain"
"#;
    assert_ref218(decode_sources_toml(missing_pub));
}

#[test]
fn ban_reason_restricted_provincial() {
    let bytes = include_bytes!("../../tests/golden/data_contract/source_row_sk_sfvi.json");
    let text = std::str::from_utf8(bytes).unwrap();
    assert!(text.contains(r#"{"T4Banned":{"reason":"RestrictedProvincialLicence"}}"#));
    let row = check_golden::<SourceRow>("source_row_sk_sfvi.json", bytes);
    assert_eq!(
        row.licence,
        LicenceTier::T4Banned {
            reason: BanReason::RestrictedProvincialLicence,
        }
    );
}

#[test]
fn coverage_mask_round_trip() {
    let gedi = check_golden::<CoverageMask>(
        "covmask_gedi.json",
        include_bytes!("../../tests/golden/data_contract/covmask_gedi.json"),
    );
    assert_eq!(gedi.crs, "EPSG:4326");

    let ssurgo = check_golden::<CoverageMask>(
        "covmask_ssurgo_forprod.json",
        include_bytes!("../../tests/golden/data_contract/covmask_ssurgo_forprod.json"),
    );
    assert_eq!(ssurgo.product_id.as_deref(), Some("forprod"));

    let ids_bytes = include_bytes!("../../tests/golden/data_contract/covmask_ids_extent.json");
    assert!(
        std::str::from_utf8(ids_bytes)
            .unwrap()
            .contains(r#""product_id":null"#)
    );
    let ids = check_golden::<CoverageMask>("covmask_ids_extent.json", ids_bytes);
    assert!(ids.product_id.is_none());

    // Unsorted or duplicated `covered` refuses 218.
    assert_ref218(decode::<CoverageMask>(
        br#"{"covered":["POLYGON((2 0,3 0,3 1,2 0))","POLYGON((0 0,1 0,1 1,0 0))"],"crs":"EPSG:4326","product_id":null,"source_id":"s.1"}"#,
    ));
    assert_ref218(decode::<CoverageMask>(
        br#"{"covered":["POLYGON((0 0,1 0,1 1,0 0))","POLYGON((0 0,1 0,1 1,0 0))"],"crs":"EPSG:4326","product_id":null,"source_id":"s.1"}"#,
    ));
}

#[test]
fn ingest_leaf_result_round_trip() {
    let ok = check_golden::<IngestLeafResult>(
        "ingest_leaf_result.json",
        include_bytes!("../../tests/golden/data_contract/ingest_leaf_result.json"),
    );
    assert_eq!(ok.staged.len(), 2);
    assert_eq!(ok.staged[0].0, "FMT-DATASRC-1");
    assert_eq!(ok.staged[1].0, "FMT-COVMASK-1");
    assert!(ok.refusal.is_none());

    let refused = check_golden::<IngestLeafResult>(
        "ingest_leaf_result_refused.json",
        include_bytes!("../../tests/golden/data_contract/ingest_leaf_result_refused.json"),
    );
    assert!(refused.staged.is_empty());
    assert_eq!(refused.refusal.as_ref().unwrap().code().0, 275);

    // Trailing newline or reordered keys refuse 218.
    let mut with_nl = encode(&ok).unwrap();
    with_nl.push(b'\n');
    assert_ref218(decode::<IngestLeafResult>(&with_nl));
    assert_ref218(decode::<IngestLeafResult>(
        br#"{"staged":[],"leaf":"quarantine","refusal":null}"#,
    ));
}

#[test]
fn notice_entitlement_round_trip() {
    let nb = check_golden::<NoticeBundle>(
        "notice_bundle.json",
        include_bytes!("../../tests/golden/data_contract/notice_bundle.json"),
    );
    assert_eq!(nb.entries.len(), 2);

    for policy in [
        ProductPolicy::PublicCore,
        ProductPolicy::TenantOverlay {
            tenant: "tenant-alpha".into(),
        },
    ] {
        assert_eq!(
            decode::<ProductPolicy>(&encode(&policy).unwrap()).unwrap(),
            policy
        );
    }

    let open = check_golden::<Entitlement>(
        "entitlement_open_ended.json",
        include_bytes!("../../tests/golden/data_contract/entitlement_open_ended.json"),
    );
    assert!(open.until.is_none());
    assert!(open.is_valid_on(CivilDate::new(2026, 1, 1).unwrap()));
    assert!(!open.is_valid_on(CivilDate::new(2025, 12, 31).unwrap()));

    let mut bounded = open.clone();
    bounded.until = Some(CivilDate::new(2026, 12, 31).unwrap());
    assert_eq!(
        decode::<Entitlement>(&encode(&bounded).unwrap()).unwrap(),
        bounded
    );
    assert!(bounded.is_valid_on(CivilDate::new(2026, 12, 31).unwrap()));
    assert!(!bounded.is_valid_on(CivilDate::new(2027, 1, 1).unwrap()));

    let mut inverted = bounded;
    inverted.until = Some(CivilDate::new(2025, 12, 31).unwrap());
    assert_ref218(inverted.validate());
}

#[test]
fn week1_receipt_decodes() {
    let raw = include_bytes!("../../tests/golden/data_contract/week1_receipt.json");
    let rec = check_golden::<MirrorReceipt>("week1_receipt.json", raw);
    assert_eq!(rec.retrieved.evidence.source, TimeSource::Mirror);
    assert!(rec.retrieved.evidence.receipt.is_none());
    assert!(rec.members.is_empty());

    let mut with_lf = raw.to_vec();
    with_lf.push(b'\n');
    assert_ref218(decode::<MirrorReceipt>(&with_lf));

    let pretty = std::str::from_utf8(raw).unwrap().replace(',', ", ");
    assert_ref218(decode::<MirrorReceipt>(pretty.as_bytes()));
}

#[test]
fn licence_join_conflict_code_276() {
    let ob1 = SourceObligation {
        terms_sha256: sha256(b"terms-v1"),
        terms_version: "2026-01".into(),
        tier: LicenceTierKey::T2,
        uses: BTreeSet::from([AllowedUse::Ingest, AllowedUse::Fit]),
        isolation: None,
        notice: None,
        entitlement: None,
        lineage: vec!["src.a".into()],
    };
    let mut ob2 = ob1.clone();
    ob2.terms_sha256 = sha256(b"terms-v2");

    let mut left = LicenceSet::empty();
    left.sources.insert("usgs.gedi".into(), ob1.clone());
    let mut right = LicenceSet::empty();
    right.sources.insert("usgs.gedi".into(), ob2);

    let err = left.join(&right).unwrap_err();
    assert_eq!(
        err,
        LicenceJoinError::ConflictingObligation {
            source_id: "usgs.gedi".into(),
        }
    );
    assert_eq!(err.code(), RefusalCode(276));
    assert_eq!(err.code(), REF_276);

    // Equal obligations merge cleanly.
    let mut right_same = LicenceSet::empty();
    right_same.sources.insert("usgs.gedi".into(), ob1);
    let merged = left.join(&right_same).unwrap();
    assert_eq!(merged.sources.len(), 1);
}

#[test]
fn prop_round_trip() {
    let mut rng = SplitMix64::new(PROP_SEED);
    let methods = [
        EvidenceMethod::DirectMeasurement,
        EvidenceMethod::SensorRetrieval,
        EvidenceMethod::DesignBasedEstimate,
        EvidenceMethod::ModelBasedEstimate,
        EvidenceMethod::Imputation,
        EvidenceMethod::AdministrativeReport,
        EvidenceMethod::Simulation,
    ];
    let cadences = [
        Cadence::Monthly,
        Cadence::Bimonthly,
        Cadence::Quarterly,
        Cadence::Annual,
    ];
    let tiers = [
        MvcTier::Mvc0Wedge,
        MvcTier::Mvc1DualRegion,
        MvcTier::Mvc2PrivateMetrology,
    ];
    let states = [RowState::Emitted, RowState::Redacted, RowState::NotObservable];

    for i in 0..PROP_CASES {
        let s1 = Sha256(rng.next_bytes32());
        let s2 = Sha256(rng.next_bytes32());
        let d1 = Digest32(rng.next_bytes32());
        let lo = (rng.next_u64() % 1_000_000) as i64;
        let hi = lo + (rng.next_u64() % 10_000) as i64;
        let rt = TimeBounds::new(
            ForestTime::from_micros(lo),
            ForestTime::from_micros(hi),
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: if rng.next_bool() { Some(d1) } else { None },
            },
        )
        .unwrap();

        match i % 7 {
            0 => {
                let rec = DataSourceRecord {
                    source_id: format!("pub.ser.{i}"),
                    canonical_url: format!("https://example.invalid/{i}"),
                    retrieved: rt,
                    content_sha256: s1,
                    terms_url: "https://example.invalid/terms".into(),
                    terms_sha256: s2,
                    vintage_tag: format!("{i}"),
                    products: vec![ProductRecord {
                        product_id: format!("prod-{i}"),
                        fields: vec!["x".into()],
                        method: methods[i % methods.len()],
                        error_model: if rng.next_bool() { Some(d1) } else { None },
                        lineage: BTreeSet::from(["lin.a".into(), "lin.b".into()]),
                        native: if rng.next_bool() {
                            Some(NativeSupport {
                                cell_m: ((i % 90) + 1) as f64,
                                positional_rmse_m: if rng.next_bool() { Some(2.5) } else { None },
                            })
                        } else {
                            None
                        },
                    }],
                    coverage_mask_ref: if rng.next_bool() { Some(d1) } else { None },
                    licence: LicenceTier::T1PublicDomain,
                    confidentiality: Label::public(),
                    mvc_tier: tiers[i % tiers.len()],
                    dialect_id: "dial-v1".into(),
                };
                let b = encode(&rec).unwrap();
                let back: DataSourceRecord = decode(&b).unwrap();
                assert_eq!(back, rec);
                assert_eq!(encode(&back).unwrap(), b);
            }
            1 => {
                let m = MirrorReceipt {
                    source_id: format!("pub.ser.{i}"),
                    tool: "curl".into(),
                    argv: vec!["curl".into()],
                    http_status: 200,
                    headers_sha256: s1,
                    body_bytes: rng.next_u64() % 100_000,
                    content_sha256: s2,
                    terms_sha256: s1,
                    members: vec![(format!("m{i}.csv"), s2)],
                    retrieved: rt,
                };
                let b = encode(&m).unwrap();
                let back: MirrorReceipt = decode(&b).unwrap();
                assert_eq!(back, m);
                assert_eq!(encode(&back).unwrap(), b);
            }
            2 => {
                let mut covered = BTreeSet::new();
                covered.insert(format!("POLYGON((0 0,{0} 0,{0} 1,0 0))", (i % 50) + 1));
                covered.insert(format!("POLYGON((1 0,{0} 0,{0} 2,1 0))", (i % 50) + 2));
                let cm = CoverageMask {
                    source_id: format!("pub.ser.{i}"),
                    product_id: if rng.next_bool() {
                        Some("p".into())
                    } else {
                        None
                    },
                    crs: "EPSG:4326".into(),
                    covered: covered.into_iter().collect(),
                };
                let b = encode(&cm).unwrap();
                let back: CoverageMask = decode(&b).unwrap();
                assert_eq!(back, cm);
                assert_eq!(encode(&back).unwrap(), b);
            }
            3 => {
                let l0 = (rng.next_u64() % 60) as u32;
                let l1 = l0 + (rng.next_u64() % 60) as u32;
                let r0 = ((rng.next_u64() % 50) as f64) / 100.0;
                let r1 = r0 + ((rng.next_u64() % 50) as f64) / 100.0;
                let spec = ResolverSourceSpec {
                    stream_id: format!("st.{i}"),
                    source_key: format!("src.{i}"),
                    region_domain: "us-se".into(),
                    cluster_unit: "release_epoch".into(),
                    unit_basis: "USD/ton".into(),
                    outcome_vintage_rule: if rng.next_bool() {
                        OutcomeVintageRule::FirstPublicationHashed
                    } else {
                        OutcomeVintageRule::FinalRevisionAtHorizon {
                            lag_days: (i % 120) as u32,
                        }
                    },
                    expected_lag_days: (l0, l1),
                    cadence: cadences[i % cadences.len()],
                    prior_rho: if rng.next_bool() { Some((r0, r1)) } else { None },
                };
                let b = encode(&spec).unwrap();
                let back: ResolverSourceSpec = decode(&b).unwrap();
                assert_eq!(back, spec);
                assert_eq!(encode(&back).unwrap(), b);
            }
            4 => {
                let g = (rng.next_u64() % 200) as u16;
                let s = g + 1 + (rng.next_u64() % 200) as u16;
                let c = s + 1 + (rng.next_u64() % 200) as u16;
                let m = ValidationCorpusManifest {
                    corpus_id: format!("mvc0-2026-01-{:02}", (i % 28) + 1),
                    tier: tiers[i % tiers.len()],
                    synthetic: rng.next_bool(),
                    sources: Vec::new(),
                    licences: LicenceSet::empty(),
                    notice_bundle_sha256: if rng.next_bool() { Some(s1) } else { None },
                    compiled_landbase_digests: vec![d1],
                    analog_mill_universe: None,
                    terrain_thresholds: Some(TerrainThresholds {
                        region: "R".into(),
                        edition: "E".into(),
                        max_slope_permille: [g, s, c],
                    }),
                    pair_corpora: vec![d1],
                };
                let b = encode(&m).unwrap();
                let back: ValidationCorpusManifest = decode(&b).unwrap();
                assert_eq!(back, m);
                assert_eq!(encode(&back).unwrap(), b);
            }
            5 => {
                let row = EmittedRow {
                    row: i as u64,
                    state: states[i % states.len()],
                    cells: vec![
                        EmittedCell::Id(format!("id-{i}")),
                        EmittedCell::Qty(if rng.next_bool() {
                            Some(ExactQty {
                                mantissa: i as i128,
                                scale: 2,
                                unit: MeasUnit(7),
                            })
                        } else {
                            None
                        }),
                        EmittedCell::Real(rng.next_u64()),
                        EmittedCell::Bytes(vec![(i & 0xff) as u8, ((i >> 8) & 0xff) as u8]),
                        EmittedCell::Text(Untrusted(format!("txt-{i}"))),
                    ],
                };
                let b = encode(&row).unwrap();
                let back: EmittedRow = decode(&b).unwrap();
                assert_eq!(back, row);
                assert_eq!(encode(&back).unwrap(), b);
            }
            _ => {
                let prov = DataLaneProvenance {
                    synthetic: rng.next_bool(),
                    mvc_tier: if rng.next_bool() {
                        Some(tiers[i % tiers.len()])
                    } else {
                        None
                    },
                    license_ceiling: if rng.next_bool() {
                        Some(LicenceTierKey::T2)
                    } else {
                        None
                    },
                    confidentiality_join: Label::public(),
                    notice_digest: if rng.next_bool() { Some(s1) } else { None },
                    coverage_gaps: vec![d1],
                };
                let b = encode(&prov).unwrap();
                let back: DataLaneProvenance = decode(&b).unwrap();
                assert_eq!(back, prov);
                assert_eq!(encode(&back).unwrap(), b);
            }
        }
    }
}

#[test]
fn prop_reencode_idempotent() {
    let mut rng = SplitMix64::new(PROP_SEED ^ 0x1111_2222_3333_4444);
    for i in 0..PROP_CASES {
        let keys = [
            format!("src.a.{i}"),
            format!("src.b.{i}"),
            format!("src.c.{i}"),
        ];
        let shas = [
            Sha256(rng.next_bytes32()),
            Sha256(rng.next_bytes32()),
            Sha256(rng.next_bytes32()),
        ];
        let mk_ob = |s: Sha256, reverse_uses: bool| -> SourceObligation {
            let mut uses = BTreeSet::new();
            let list = [AllowedUse::Ingest, AllowedUse::Fit, AllowedUse::Derive];
            if reverse_uses {
                for &u in list.iter().rev() {
                    uses.insert(u);
                }
            } else {
                for &u in &list {
                    uses.insert(u);
                }
            }
            SourceObligation {
                terms_sha256: s,
                terms_version: "2026".into(),
                tier: LicenceTierKey::T1,
                uses,
                isolation: None,
                notice: None,
                entitlement: None,
                lineage: vec!["x".into()],
            }
        };
        let mut a = BTreeMap::new();
        let mut b = BTreeMap::new();
        for idx in 0..3 {
            a.insert(keys[idx].clone(), mk_ob(shas[idx], false));
        }
        for idx in (0..3).rev() {
            b.insert(keys[idx].clone(), mk_ob(shas[idx], true));
        }
        let ls_a = LicenceSet {
            tiers: BTreeSet::from([LicenceTierKey::T1, LicenceTierKey::T2]),
            sources: a,
        };
        let ls_b = LicenceSet {
            tiers: BTreeSet::from([LicenceTierKey::T2, LicenceTierKey::T1]),
            sources: b,
        };
        assert_eq!(encode(&ls_a).unwrap(), encode(&ls_b).unwrap());
    }
}

#[test]
fn prop_sha_digest_disjoint() {
    let mut rng = SplitMix64::new(PROP_SEED ^ 0xaaaa_bbbb_cccc_dddd);
    for i in 0..PROP_CASES {
        let s_orig = Sha256(rng.next_bytes32());
        let d_orig = Digest32(rng.next_bytes32());
        let mut s_flip = s_orig;
        s_flip.0[i % 32] ^= 0x01;
        let mut d_flip = d_orig;
        d_flip.0[i % 32] ^= 0x01;

        let base = DataLaneProvenance {
            synthetic: false,
            mvc_tier: Some(MvcTier::Mvc0Wedge),
            license_ceiling: Some(LicenceTierKey::T2),
            confidentiality_join: {
                let mut l = Label::public();
                l.tier = LabelTier::Public;
                l.statutory.insert(StatutoryFlag::FiaTpoProtected);
                l
            },
            notice_digest: Some(s_orig),
            coverage_gaps: vec![d_orig],
        };
        let mut sha_changed = base.clone();
        sha_changed.notice_digest = Some(s_flip);
        let mut dig_changed = base.clone();
        dig_changed.coverage_gaps = vec![d_flip];

        let b_base = encode(&base).unwrap();
        let b_sha = encode(&sha_changed).unwrap();
        let b_dig = encode(&dig_changed).unwrap();
        assert_ne!(b_base, b_sha);
        assert_ne!(b_base, b_dig);

        // Changing Sha256 never alters Digest32 field bytes, and vice versa.
        let dec_sha: DataLaneProvenance = decode(&b_sha).unwrap();
        assert_eq!(dec_sha.coverage_gaps, base.coverage_gaps);
        assert_ne!(dec_sha.notice_digest, base.notice_digest);

        let dec_dig: DataLaneProvenance = decode(&b_dig).unwrap();
        assert_eq!(dec_dig.notice_digest, base.notice_digest);
        assert_ne!(dec_dig.coverage_gaps, base.coverage_gaps);
    }
}
