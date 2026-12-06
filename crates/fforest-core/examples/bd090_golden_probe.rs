#![forbid(unsafe_code)]
//! Pure stdin/stdout probe for BD-090 (§33.4 S0 data-contract goldens; `e2e/data_contract_goldens.sh`).
//! ZERO filesystem, environment, or network access (S0 `check-caps` discipline).
//!
//! Protocol:
//! - Empty stdin (immediate EOF): emits one JSON line per golden fixture
//!   `{"name":"<file>","kind":"<Type>","p8":"<canonical-json>"}`.
//! - Non-empty stdin: one JSON object per line:
//!   - `{"op":"dump_goldens"}`
//!   - `{"op":"roundtrip","kind":"<Type>","p8":"<bytes>"}`

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, BufRead, Write};

use fforest_core::authz::{Label, LabelTier, StatutoryFlag};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::{
    AllowedUse, BanReason, Cadence, CoverageMask, DataLaneProvenance, DataSourceRecord,
    EmittedCell, EmittedRow, Entitlement, EvidenceMethod, IngestLeafResult, IsolationBoundary,
    LicenceSet, LicenceTier, LicenceTierKey, MirrorReceipt, MvcTier, NativeSupport, NoticeBundle,
    NoticeEntry, NoticeLine, OutcomeVintageRule, ProductRecord, QuarantineReport,
    ResolverSourceSpec, RowState, SourceObligation, SourceRow, TerrainThresholds, Untrusted,
    ValidationCorpusManifest, decode, encode,
};
use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{REF_275, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::{CivilDate, ForestTime, RecordTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{ExactQty, MeasUnit};

fn dig(tag: &'static str, seed: u8) -> Digest32 {
    Digest32::derive(tag, &[seed])
}

fn sha(tag: &[u8]) -> Sha256 {
    sha256(tag)
}

fn mirror_time(lo_us: i64, hi_us: i64, receipt: Option<Digest32>) -> RecordTime {
    TimeBounds::new(
        ForestTime::from_micros(lo_us),
        ForestTime::from_micros(hi_us),
        TimeEvidence {
            source: TimeSource::Mirror,
            receipt,
        },
    )
    .expect("valid RecordTime")
}

fn label_with(tier: LabelTier, flags: &[StatutoryFlag]) -> Label {
    let mut l = Label::public();
    l.tier = tier;
    for &f in flags {
        l.statutory.insert(f);
    }
    l
}

fn datasource_t1() -> DataSourceRecord {
    DataSourceRecord {
        source_id: "usfs.fia.tx.2026q1".into(),
        canonical_url: "https://example.invalid/usfs/fia/tx/2026q1.zip".into(),
        retrieved: mirror_time(
            1_767_225_600_000_000,
            1_767_225_605_000_000,
            Some(dig("BD090-RECEIPT", 1)),
        ),
        content_sha256: sha(b"bd090:usfs.fia.tx.2026q1:body"),
        terms_url: "https://example.invalid/usfs/fia/terms".into(),
        terms_sha256: sha(b"bd090:usfs.fia.tx.2026q1:terms"),
        vintage_tag: "2026q1".into(),
        products: vec![ProductRecord {
            product_id: "fia-plot-tree".into(),
            fields: vec!["dbh_in".into(), "ht_ft".into(), "tpa".into()],
            method: EvidenceMethod::DirectMeasurement,
            error_model: None,
            lineage: BTreeSet::from(["usfs.fia.field_manual_9".into()]),
            native: None,
        }],
        coverage_mask_ref: None,
        licence: LicenceTier::T1PublicDomain,
        confidentiality: label_with(LabelTier::Public, &[StatutoryFlag::FiaTpoProtected]),
        mvc_tier: MvcTier::Mvc0Wedge,
        dialect_id: "fiadb-sqlite-v1".into(),
    }
}

fn datasource_t2_masked() -> DataSourceRecord {
    DataSourceRecord {
        source_id: "usgs.gedi.l4a.2026q1".into(),
        canonical_url: "https://example.invalid/usgs/gedi/l4a/2026q1.h5".into(),
        retrieved: mirror_time(
            1_767_312_000_000_000,
            1_767_312_010_000_000,
            Some(dig("BD090-RECEIPT", 2)),
        ),
        content_sha256: sha(b"bd090:usgs.gedi.l4a.2026q1:body"),
        terms_url: "https://example.invalid/usgs/gedi/terms".into(),
        terms_sha256: sha(b"bd090:usgs.gedi.l4a.2026q1:terms"),
        vintage_tag: "2026q1".into(),
        products: vec![
            ProductRecord {
                product_id: "gedi-rh98".into(),
                fields: vec!["rh98_m".into()],
                method: EvidenceMethod::SensorRetrieval,
                error_model: Some(dig("BD090-ERRMODEL", 1)),
                lineage: BTreeSet::from(["gedi.l2a.v2".into(), "usfs.fia.cal".into()]),
                native: Some(NativeSupport {
                    cell_m: 30.0,
                    positional_rmse_m: None,
                }),
            },
            ProductRecord {
                product_id: "gedi-agbd".into(),
                fields: vec!["agbd_mg_ha".into()],
                method: EvidenceMethod::ModelBasedEstimate,
                error_model: Some(dig("BD090-ERRMODEL", 2)),
                lineage: BTreeSet::from(["gedi.l2a.v2".into(), "usfs.fia.cal".into()]),
                native: Some(NativeSupport {
                    cell_m: 30.0,
                    positional_rmse_m: Some(10.2),
                }),
            },
        ],
        coverage_mask_ref: Some(dig("FMT-COVMASK-1", 1)),
        licence: LicenceTier::T2OpenAttribution {
            licence_id: "CC-BY-4.0".into(),
            required_notice: "Contains synthetic GEDI L4A test fixture data.".into(),
            change_note_required: true,
        },
        confidentiality: Label::public(),
        mvc_tier: MvcTier::Mvc1DualRegion,
        dialect_id: "gedi-l4a-v2".into(),
    }
}

fn datasource_t3_t4() -> Vec<DataSourceRecord> {
    vec![
        DataSourceRecord {
            source_id: "sec.edgar.mill_10k.2026".into(),
            canonical_url: "https://example.invalid/sec/edgar/2026.pdf".into(),
            retrieved: mirror_time(1_767_398_400_000_000, 1_767_398_405_000_000, None),
            content_sha256: sha(b"bd090:t3:body"),
            terms_url: "https://example.invalid/sec/terms".into(),
            terms_sha256: sha(b"bd090:t3:terms"),
            vintage_tag: "2026".into(),
            products: vec![ProductRecord {
                product_id: "mill-capacity".into(),
                fields: vec!["capacity_mmbf".into()],
                method: EvidenceMethod::AdministrativeReport,
                error_model: None,
                lineage: BTreeSet::new(),
                native: None,
            }],
            coverage_mask_ref: None,
            licence: LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 0,
            },
            confidentiality: label_with(LabelTier::Public, &[StatutoryFlag::RealEntityAnalog]),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "sec-10k-facts-v1".into(),
        },
        DataSourceRecord {
            source_id: "vendor.proprietary.stumpage.2026q1".into(),
            canonical_url: "https://example.invalid/vendor/stumpage/2026q1.csv".into(),
            retrieved: mirror_time(1_767_398_500_000_000, 1_767_398_505_000_000, None),
            content_sha256: sha(b"bd090:t4:body"),
            terms_url: "https://example.invalid/vendor/terms".into(),
            terms_sha256: sha(b"bd090:t4:terms"),
            vintage_tag: "2026q1".into(),
            products: vec![ProductRecord {
                product_id: "proprietary-stumpage".into(),
                fields: vec!["price_usd_ton".into()],
                method: EvidenceMethod::AdministrativeReport,
                error_model: None,
                lineage: BTreeSet::new(),
                native: None,
            }],
            coverage_mask_ref: None,
            licence: LicenceTier::T4Banned {
                reason: BanReason::PaidProprietarySeries,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc2PrivateMetrology,
            dialect_id: "vendor-csv-v1".into(),
        },
    ]
}

fn mirror_receipt_zip() -> MirrorReceipt {
    MirrorReceipt {
        source_id: "usfs.fia.tx.2026q1".into(),
        tool: "curl-8.10.1".into(),
        argv: vec![
            "curl".into(),
            "--fail".into(),
            "https://example.invalid/usfs/fia/tx/2026q1.zip".into(),
        ],
        http_status: 200,
        headers_sha256: sha(b"bd090:mirror:headers"),
        body_bytes: 4096,
        content_sha256: sha(b"bd090:usfs.fia.tx.2026q1:body"),
        terms_sha256: sha(b"bd090:usfs.fia.tx.2026q1:terms"),
        members: vec![
            ("TX_PLOT.csv".into(), sha(b"bd090:member:tx_plot")),
            ("TX_TREE.csv".into(), sha(b"bd090:member:tx_tree")),
        ],
        retrieved: mirror_time(
            1_767_225_600_000_000,
            1_767_225_605_000_000,
            Some(dig("BD090-RECEIPT", 1)),
        ),
    }
}

fn week1_receipt() -> MirrorReceipt {
    MirrorReceipt {
        source_id: "ldaf.quarterly.2026q1".into(),
        tool: "python-urllib-week1".into(),
        argv: vec![
            "python3".into(),
            "scripts/week1_mirror.py".into(),
            "--source".into(),
            "ldaf.quarterly".into(),
        ],
        http_status: 200,
        headers_sha256: sha(b"bd090:week1:headers"),
        body_bytes: 1024,
        content_sha256: sha(b"bd090:week1:body"),
        terms_sha256: sha(b"bd090:week1:terms"),
        members: Vec::new(),
        retrieved: mirror_time(1_767_484_800_000_000, 1_767_484_802_000_000, None),
    }
}

fn source_row_ldaf() -> SourceRow {
    SourceRow {
        key: "ldaf.quarterly".into(),
        publisher: "Louisiana Department of Agriculture and Forestry".into(),
        canonical_url: "https://example.invalid/ldaf/quarterly".into(),
        terms_url: "https://example.invalid/ldaf/terms".into(),
        licence: LicenceTier::T1PublicDomain,
        confidentiality: Label::public(),
        products: vec![ProductRecord {
            product_id: "ldaf-stumpage-quarterly".into(),
            fields: vec!["pine_sawtimber_usd_ton".into(), "pulpwood_usd_ton".into()],
            method: EvidenceMethod::AdministrativeReport,
            error_model: None,
            lineage: BTreeSet::from(["ldaf.quarterly.survey".into()]),
            native: None,
        }],
        mvc_tier: Some(MvcTier::Mvc0Wedge),
        dialect_id: Some("ldaf-pdf-v1".into()),
        proxy_for: vec!["tms.south.stumpage".into()],
        gotchas: vec!["Asterisk (*) marks suppressed districts; emit Redacted, never 0.".into()],
    }
}

fn source_row_sk_sfvi() -> SourceRow {
    SourceRow {
        key: "sk.env.sfvi".into(),
        publisher: "Saskatchewan Ministry of Environment".into(),
        canonical_url: "https://example.invalid/sk/sfvi".into(),
        terms_url: "https://example.invalid/sk/sfvi/terms".into(),
        licence: LicenceTier::T4Banned {
            reason: BanReason::RestrictedProvincialLicence,
        },
        confidentiality: Label::public(),
        products: vec![ProductRecord {
            product_id: "sfvi-polygons".into(),
            fields: vec!["species_comp".into(), "crown_closure".into()],
            method: EvidenceMethod::Imputation,
            error_model: None,
            lineage: BTreeSet::new(),
            native: None,
        }],
        mvc_tier: None,
        dialect_id: None,
        proxy_for: Vec::new(),
        gotchas: vec!["Provincial licence bars redistribution and public-core use (F.2).".into()],
    }
}

fn covmask_gedi() -> CoverageMask {
    CoverageMask {
        source_id: "usgs.gedi.l4a.2026q1".into(),
        product_id: Some("gedi-agbd".into()),
        crs: "EPSG:4326".into(),
        covered: vec!["POLYGON((-180 -51.6,180 -51.6,180 51.6,-180 51.6,-180 -51.6))".into()],
    }
}

fn covmask_ssurgo_forprod() -> CoverageMask {
    CoverageMask {
        source_id: "nrcs.ssurgo.tx.2026".into(),
        product_id: Some("forprod".into()),
        crs: "EPSG:5070".into(),
        covered: vec![
            "POLYGON((100000 900000,110000 900000,110000 910000,100000 910000,100000 900000))"
                .into(),
            "POLYGON((120000 900000,130000 900000,130000 910000,120000 910000,120000 900000))"
                .into(),
        ],
    }
}

fn covmask_ids_extent() -> CoverageMask {
    CoverageMask {
        source_id: "usfs.ids.r8.2025".into(),
        product_id: None,
        crs: "EPSG:5070".into(),
        covered: vec![
            "MULTIPOLYGON(((200000 800000,250000 800000,250000 850000,200000 850000,200000 800000)))"
                .into(),
        ],
    }
}

fn licence_set_t1_t2() -> LicenceSet {
    let mut sources = BTreeMap::new();
    sources.insert(
        "usfs.fia.tx.2026q1".into(),
        SourceObligation {
            terms_sha256: sha(b"bd090:usfs.fia.tx.2026q1:terms"),
            terms_version: "2026q1".into(),
            tier: LicenceTierKey::T1,
            uses: BTreeSet::from([
                AllowedUse::Ingest,
                AllowedUse::Fit,
                AllowedUse::Derive,
                AllowedUse::PublicRelease,
                AllowedUse::RawRedistribute,
            ]),
            isolation: None,
            notice: None,
            entitlement: None,
            lineage: vec!["usfs.fia.field_manual_9".into()],
        },
    );
    sources.insert(
        "usgs.gedi.l4a.2026q1".into(),
        SourceObligation {
            terms_sha256: sha(b"bd090:usgs.gedi.l4a.2026q1:terms"),
            terms_version: "2026q1".into(),
            tier: LicenceTierKey::T2,
            uses: BTreeSet::from([
                AllowedUse::Ingest,
                AllowedUse::Fit,
                AllowedUse::Derive,
                AllowedUse::PublicRelease,
            ]),
            isolation: None,
            notice: Some(NoticeEntry {
                source_id: "usgs.gedi.l4a.2026q1".into(),
                licence_id: "CC-BY-4.0".into(),
                text: "Contains synthetic GEDI L4A test fixture data.".into(),
                change_note: Some("Aggregated to stand polygon support.".into()),
            }),
            entitlement: None,
            lineage: vec!["gedi.l2a.v2".into(), "usfs.fia.cal".into()],
        },
    );
    LicenceSet {
        tiers: BTreeSet::from([LicenceTierKey::T1, LicenceTierKey::T2]),
        sources,
    }
}

fn corpus_mvc0() -> ValidationCorpusManifest {
    ValidationCorpusManifest {
        corpus_id: "mvc0-2026-01-02".into(),
        tier: MvcTier::Mvc0Wedge,
        synthetic: false,
        sources: vec![datasource_t1()],
        licences: licence_set_t1_t2(),
        notice_bundle_sha256: Some(sha(b"bd090:notice_bundle:p8")),
        compiled_landbase_digests: vec![dig("FMT-LANDBASE-1", 1)],
        analog_mill_universe: Some(dig("FMT-MILLUNIV-1", 1)),
        terrain_thresholds: None,
        pair_corpora: Vec::new(),
    }
}

fn corpus_fs2() -> ValidationCorpusManifest {
    ValidationCorpusManifest {
        corpus_id: "mvc1-2026-01-03".into(),
        tier: MvcTier::Mvc1DualRegion,
        synthetic: false,
        sources: vec![datasource_t1(), datasource_t2_masked()],
        licences: licence_set_t1_t2(),
        notice_bundle_sha256: Some(sha(b"bd090:notice_bundle:p8")),
        compiled_landbase_digests: vec![dig("FMT-LANDBASE-1", 1), dig("FMT-LANDBASE-1", 2)],
        analog_mill_universe: Some(dig("FMT-MILLUNIV-1", 2)),
        terrain_thresholds: Some(TerrainThresholds {
            region: "US-SE".into(),
            edition: "FS2-2026".into(),
            max_slope_permille: [100, 300, 500],
        }),
        pair_corpora: vec![dig("FMT-FIAPAIR-1", 1), dig("FMT-BCCORPUS-1", 1)],
    }
}

fn corpus_synthetic() -> ValidationCorpusManifest {
    ValidationCorpusManifest {
        corpus_id: "mvc0-2026-01-01-syn".into(),
        tier: MvcTier::Mvc0Wedge,
        synthetic: true,
        sources: Vec::new(),
        licences: LicenceSet::empty(),
        notice_bundle_sha256: None,
        compiled_landbase_digests: vec![dig("FMT-LANDBASE-1", 99)],
        analog_mill_universe: None,
        terrain_thresholds: None,
        pair_corpora: Vec::new(),
    }
}

fn resolver_spec_first_pub() -> ResolverSourceSpec {
    ResolverSourceSpec {
        stream_id: "tx.ttpt.pine_saw".into(),
        source_key: "tx.tfs.ttpt".into(),
        region_domain: "us-south-tx-east".into(),
        cluster_unit: "release_epoch".into(),
        unit_basis: "USD/green_short_ton".into(),
        outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
        expected_lag_days: (46, 72),
        cadence: Cadence::Bimonthly,
        prior_rho: Some((0.05, 0.25)),
    }
}

fn resolver_spec_final_rev() -> ResolverSourceSpec {
    ResolverSourceSpec {
        stream_id: "wa.dnr.auction".into(),
        source_key: "wa.dnr.sales".into(),
        region_domain: "us-pnw-wa-west".into(),
        cluster_unit: "business_area_quarter".into(),
        unit_basis: "USD/MBF_Scribner".into(),
        outcome_vintage_rule: OutcomeVintageRule::FinalRevisionAtHorizon { lag_days: 90 },
        expected_lag_days: (15, 45),
        cadence: Cadence::Quarterly,
        prior_rho: None,
    }
}

fn provenance_mixed() -> DataLaneProvenance {
    DataLaneProvenance {
        synthetic: true,
        mvc_tier: Some(MvcTier::Mvc1DualRegion),
        license_ceiling: Some(LicenceTierKey::T2),
        confidentiality_join: label_with(LabelTier::Public, &[StatutoryFlag::FiaTpoProtected]),
        notice_digest: Some(sha(b"bd090:notice_bundle:p8")),
        coverage_gaps: vec![dig("FMT-COVMASK-1", 1), dig("FMT-COVMASK-1", 2)],
    }
}

fn notice_bundle() -> NoticeBundle {
    NoticeBundle {
        entries: vec![
            NoticeLine {
                entry: NoticeEntry {
                    source_id: "ca.bc.vri.2026".into(),
                    licence_id: "OGL-BC".into(),
                    text: "Contains synthetic BC OGL test fixture data.".into(),
                    change_note: None,
                },
                licence_url: "https://example.invalid/ogl-bc".into(),
                terms_sha256: sha(b"bd090:ogl-bc:terms"),
            },
            NoticeLine {
                entry: NoticeEntry {
                    source_id: "usgs.gedi.l4a.2026q1".into(),
                    licence_id: "CC-BY-4.0".into(),
                    text: "Contains synthetic GEDI L4A test fixture data.".into(),
                    change_note: Some("Aggregated to stand polygon support.".into()),
                },
                licence_url: "https://example.invalid/cc-by-4.0".into(),
                terms_sha256: sha(b"bd090:usgs.gedi.l4a.2026q1:terms"),
            },
        ],
        notice_txt: sha(b"bd090:NOTICE.txt"),
    }
}

fn entitlement_open_ended() -> Entitlement {
    Entitlement {
        tenant: "tenant-alpha".into(),
        contract_sha256: sha(b"bd090:contract:alpha"),
        from: CivilDate::new(2026, 1, 1).expect("date"),
        until: None,
        uses: BTreeSet::from([AllowedUse::Ingest, AllowedUse::Fit, AllowedUse::Derive]),
    }
}

fn ingest_leaf_result() -> IngestLeafResult {
    IngestLeafResult {
        leaf: "quarantine".into(),
        staged: vec![
            ("FMT-DATASRC-1".into(), dig("BD090-STAGED", 1)),
            ("FMT-COVMASK-1".into(), dig("BD090-STAGED", 2)),
        ],
        refusal: None,
    }
}

fn ingest_leaf_result_refused() -> IngestLeafResult {
    IngestLeafResult {
        leaf: "quarantine".into(),
        staged: Vec::new(),
        refusal: Some(Refusal::at(REF_275, "quarantine.revoked_source").expect("refusal 275")),
    }
}

fn quarantine_reports() -> Vec<QuarantineReport> {
    vec![
        QuarantineReport {
            source_id: "ldaf.quarterly.2026q1".into(),
            dialect_id: "ldaf-pdf-v1".into(),
            vendor: "ldaf".into(),
            version: "1".into(),
            input_sha256: sha(b"bd090:quar:input1"),
            max_bytes: 16_777_216,
            max_rows: 100_000,
            rows_read: 42,
            rows_emitted: 38,
            rows_redacted: 3,
            rows_not_observable: 1,
            rows_dropped: 0,
            notices: Vec::new(),
            pii_tokens_detected: 0,
            cas_digest: dig("FMT-DATASRC-1", 10),
            stderr_digest: None,
            transferred: false,
        },
        QuarantineReport {
            source_id: "usfs.fia.tx.2026q1".into(),
            dialect_id: "fiadb-sqlite-v1".into(),
            vendor: "usfs".into(),
            version: "2".into(),
            input_sha256: sha(b"bd090:quar:input2"),
            max_bytes: 536_870_912,
            max_rows: 2_000_000,
            rows_read: 1000,
            rows_emitted: 995,
            rows_redacted: 0,
            rows_not_observable: 5,
            rows_dropped: 0,
            notices: vec![NoticeEntry {
                source_id: "usfs.fia.tx.2026q1".into(),
                licence_id: "CC0-1.0".into(),
                text: "Synthetic FIA fallback test notice.".into(),
                change_note: None,
            }],
            pii_tokens_detected: 0,
            cas_digest: dig("FMT-DATASRC-1", 11),
            stderr_digest: Some(dig("BD090-STDERR", 1)),
            transferred: true,
        },
    ]
}

fn emitted_rows() -> Vec<EmittedRow> {
    vec![
        EmittedRow {
            row: 1,
            state: RowState::Emitted,
            cells: vec![
                EmittedCell::Id("PLOT-001".into()),
                EmittedCell::Time("2026-01-15T00:00:00Z".into()),
                EmittedCell::Qty(Some(ExactQty {
                    mantissa: i128::MAX,
                    scale: 2,
                    unit: MeasUnit(7),
                })),
                EmittedCell::Text(Untrusted("Loblolly pine".into())),
                EmittedCell::Real(0.1_f64.to_bits()),
                EmittedCell::Bytes(vec![0x00, 0xde, 0xad, 0xbe, 0xef]),
            ],
        },
        EmittedRow {
            row: 2,
            state: RowState::Redacted,
            cells: vec![EmittedCell::Id("DIST-02".into()), EmittedCell::Qty(None)],
        },
        EmittedRow {
            row: 3,
            state: RowState::NotObservable,
            cells: vec![EmittedCell::Id("CELL-99".into()), EmittedCell::Qty(None)],
        },
    ]
}

fn all_goldens() -> Vec<(&'static str, &'static str, Vec<u8>)> {
    vec![
        (
            "datasource_record_t1.json",
            "DataSourceRecord",
            encode(&datasource_t1()).unwrap(),
        ),
        (
            "datasource_record_t2_masked.json",
            "DataSourceRecord",
            encode(&datasource_t2_masked()).unwrap(),
        ),
        (
            "datasource_record_t3_t4.json",
            "VecDataSourceRecord",
            encode(&datasource_t3_t4()).unwrap(),
        ),
        (
            "mirror_receipt.json",
            "MirrorReceipt",
            encode(&mirror_receipt_zip()).unwrap(),
        ),
        (
            "week1_receipt.json",
            "MirrorReceipt",
            encode(&week1_receipt()).unwrap(),
        ),
        (
            "source_row_ldaf.json",
            "SourceRow",
            encode(&source_row_ldaf()).unwrap(),
        ),
        (
            "source_row_sk_sfvi.json",
            "SourceRow",
            encode(&source_row_sk_sfvi()).unwrap(),
        ),
        (
            "covmask_gedi.json",
            "CoverageMask",
            encode(&covmask_gedi()).unwrap(),
        ),
        (
            "covmask_ssurgo_forprod.json",
            "CoverageMask",
            encode(&covmask_ssurgo_forprod()).unwrap(),
        ),
        (
            "covmask_ids_extent.json",
            "CoverageMask",
            encode(&covmask_ids_extent()).unwrap(),
        ),
        (
            "corpus_mvc0.json",
            "ValidationCorpusManifest",
            encode(&corpus_mvc0()).unwrap(),
        ),
        (
            "corpus_fs2.json",
            "ValidationCorpusManifest",
            encode(&corpus_fs2()).unwrap(),
        ),
        (
            "corpus_synthetic.json",
            "ValidationCorpusManifest",
            encode(&corpus_synthetic()).unwrap(),
        ),
        (
            "resolver_spec_first_pub.json",
            "ResolverSourceSpec",
            encode(&resolver_spec_first_pub()).unwrap(),
        ),
        (
            "resolver_spec_final_rev.json",
            "ResolverSourceSpec",
            encode(&resolver_spec_final_rev()).unwrap(),
        ),
        (
            "provenance_empty.json",
            "DataLaneProvenance",
            encode(&DataLaneProvenance::empty()).unwrap(),
        ),
        (
            "provenance_mixed.json",
            "DataLaneProvenance",
            encode(&provenance_mixed()).unwrap(),
        ),
        (
            "notice_bundle.json",
            "NoticeBundle",
            encode(&notice_bundle()).unwrap(),
        ),
        (
            "entitlement_open_ended.json",
            "Entitlement",
            encode(&entitlement_open_ended()).unwrap(),
        ),
        (
            "ingest_leaf_result.json",
            "IngestLeafResult",
            encode(&ingest_leaf_result()).unwrap(),
        ),
        (
            "ingest_leaf_result_refused.json",
            "IngestLeafResult",
            encode(&ingest_leaf_result_refused()).unwrap(),
        ),
        (
            "quarantine_report.json",
            "VecQuarantineReport",
            encode(&quarantine_reports()).unwrap(),
        ),
        (
            "emitted_rows.json",
            "VecEmittedRow",
            encode(&emitted_rows()).unwrap(),
        ),
    ]
}

fn roundtrip_kind(kind: &str, bytes: &[u8]) -> Result<Vec<u8>, Refusal> {
    fn rt<T: Canonical>(bytes: &[u8]) -> Result<Vec<u8>, Refusal> {
        let v: T = decode(bytes)?;
        encode(&v)
    }
    match kind {
        "DataSourceRecord" => rt::<DataSourceRecord>(bytes),
        "VecDataSourceRecord" => rt::<Vec<DataSourceRecord>>(bytes),
        "MirrorReceipt" => rt::<MirrorReceipt>(bytes),
        "SourceRow" => rt::<SourceRow>(bytes),
        "CoverageMask" => rt::<CoverageMask>(bytes),
        "ValidationCorpusManifest" => rt::<ValidationCorpusManifest>(bytes),
        "ResolverSourceSpec" => rt::<ResolverSourceSpec>(bytes),
        "DataLaneProvenance" => rt::<DataLaneProvenance>(bytes),
        "NoticeBundle" => rt::<NoticeBundle>(bytes),
        "Entitlement" => rt::<Entitlement>(bytes),
        "IngestLeafResult" => rt::<IngestLeafResult>(bytes),
        "VecQuarantineReport" => rt::<Vec<QuarantineReport>>(bytes),
        "VecEmittedRow" => rt::<Vec<EmittedRow>>(bytes),
        "TerrainThresholds" => rt::<TerrainThresholds>(bytes),
        _ => Err(Refusal::at(fforest_core::refusal::REF_218, "probe.unknown_kind").unwrap()),
    }
}

fn dump_all(out: &mut impl Write) {
    for (name, kind, bytes) in all_goldens() {
        let p8 = String::from_utf8(bytes).expect("utf8");
        let rec = Value::object([
            ("kind", Value::str(kind)),
            ("name", Value::str(name)),
            ("p8", Value::str(p8)),
        ]);
        let line = canonical::encode(&rec).expect("encode");
        out.write_all(&line).unwrap();
        out.write_all(b"\n").unwrap();
    }
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    let mut saw_any = false;
    for line in stdin.lock().lines() {
        let line = line.expect("read stdin");
        if line.trim().is_empty() {
            continue;
        }
        saw_any = true;
        let val = canonical::decode(line.as_bytes()).expect("canonical request line");
        match val.get("op").and_then(Value::as_str) {
            Some("dump_goldens") => dump_all(&mut stdout),
            Some("roundtrip") => {
                let kind = val.get("kind").and_then(Value::as_str).unwrap_or("");
                let p8 = val.get("p8").and_then(Value::as_str).unwrap_or("");
                let resp = match roundtrip_kind(kind, p8.as_bytes()) {
                    Ok(reencoded) => Value::object([
                        ("exit", Value::Int(0)),
                        ("ok", Value::Bool(reencoded == p8.as_bytes())),
                        (
                            "sha256",
                            Value::str(sha256(&reencoded).to_hex()),
                        ),
                    ]),
                    Err(r) => Value::object([
                        ("code", Value::str(r.code().to_string())),
                        ("exit", Value::Int(i128::from(r.exit().0))),
                        ("ok", Value::Bool(false)),
                    ]),
                };
                let encoded = canonical::encode(&resp).expect("encode resp");
                stdout.write_all(&encoded).unwrap();
                stdout.write_all(b"\n").unwrap();
            }
            _ => {
                let resp = Value::object([
                    ("code", Value::str("FFOREST-REF-218")),
                    ("exit", Value::Int(8)),
                    ("ok", Value::Bool(false)),
                ]);
                let encoded = canonical::encode(&resp).expect("encode resp");
                stdout.write_all(&encoded).unwrap();
                stdout.write_all(b"\n").unwrap();
            }
        }
    }
    if !saw_any {
        dump_all(&mut stdout);
    }
}
