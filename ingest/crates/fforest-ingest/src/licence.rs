//! Licence-tier admission, join-semilattice propagation, entitlement boundary checks,
//! and export/verbatim verification (`BD-093`, §33.4–§33.6, G-DATA-LIC, INV-DATA-1).
//!
//! Pure predicates live in `fforest_core::data_contract::licence_check` so `main` runs the
//! identical detached verifier without linking `ingest/`.

pub mod notice;
pub mod oralic;

pub use fforest_core::data_contract::licence_check::{
    ExportBundle, ExportKind, ExportMember, ExportReceipt, admit, admit_with_change_note,
    check_source_rows, check_use, entitlement_digest, entitlement_valid, join_manifest_provenance,
    join_sets, verbatim_scan, verify_export,
};
pub use notice::{
    TermsEntry, TermsIndex, build_notice, check_notice, notice_digest, notice_leaf,
    render_notice_txt,
};
pub use oralic::{
    BuildReceiptRow, ComponentDisposition, DecisionBlock, OpenDecisionState, OpenDefaults,
    OralicReport, SbomComponent, check_oralic, check_oralic_bytes, classify_oralic_export,
};

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use fforest_core::authz::Label;
    use fforest_core::data_contract::{
        AllowedUse, BanReason, DataSourceRecord, Entitlement, IsolationBoundary, LicenceSet,
        LicenceTier, LicenceTierKey, MvcTier, NoticeBundle, NoticeEntry, ProductPolicy,
        SourceObligation, SourceRow, ValidationCorpusManifest, decode, encode,
    };
    use fforest_core::ids::Sha256;
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::refusal::{REF_218, REF_251, REF_253, REF_264, REF_274, REF_276};
    use fforest_core::registry::{self, Value as TomlValue};
    use fforest_core::sha256::sha256;
    use fforest_core::time::{CivilDate, ForestTime, RecordTime, TimeEvidence, TimeSource};

    use super::*;

    const PROP_SEED: u64 = 0x5eed_0093_11ce_0001;

    fn stamp() -> RecordTime {
        RecordTime {
            lo: ForestTime::from_micros(1_772_323_200_000_000),
            hi: ForestTime::from_micros(1_772_323_200_000_000),
            evidence: TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        }
    }

    fn mk_record(id: &str, licence: LicenceTier, content_seed: u8, terms_seed: u8) -> DataSourceRecord {
        DataSourceRecord {
            source_id: id.into(),
            canonical_url: format!("https://example.org/{id}"),
            retrieved: stamp(),
            content_sha256: Sha256([content_seed; 32]),
            terms_url: format!("https://example.org/{id}/terms"),
            terms_sha256: Sha256([terms_seed; 32]),
            vintage_tag: "2026".into(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence,
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fx.generic.v1".into(),
        }
    }

    fn t2_t3x2_fixture() -> (
        Vec<DataSourceRecord>,
        LicenceSet,
        TermsIndex,
        NoticeBundle,
        Vec<u8>,
        Sha256,
    ) {
        let on = CivilDate::new(2026, 3, 15).unwrap();
        let rec_a = mk_record(
            "fx.t2open.a.2026",
            LicenceTier::T2OpenAttribution {
                licence_id: "CC-BY-4.0".into(),
                required_notice: "Contains synthetic open dataset A.".into(),
                change_note_required: false,
            },
            0x11,
            0xa1,
        );
        let rec_b = mk_record(
            "fx.t3sub.b.2026",
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::SubprocessOnly,
                max_verbatim_bytes: 0,
            },
            0x22,
            0xb2,
        );
        let rec_c = mk_record(
            "fx.t3facts.c.2026",
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 280,
            },
            0x33,
            0xc3,
        );
        let sa = admit(&rec_a, &ProductPolicy::PublicCore, &[], on).unwrap();
        let sb = admit(&rec_b, &ProductPolicy::PublicCore, &[], on).unwrap();
        let sc = admit(&rec_c, &ProductPolicy::PublicCore, &[], on).unwrap();
        let joined = join_sets(&join_sets(&sa, &sb).unwrap(), &sc).unwrap();
        let mut terms = TermsIndex::new();
        terms.insert(
            "fx.t2open.a.2026",
            TermsEntry {
                licence_url: rec_a.terms_url.clone(),
                terms_sha256: Some(rec_a.terms_sha256),
                change_note_required: false,
            },
        );
        let (bundle, txt) = build_notice(&joined, &terms).unwrap();
        let digest = notice_digest(&bundle).unwrap();
        (vec![rec_a, rec_b, rec_c], joined, terms, bundle, txt, digest)
    }

    #[test]
    fn licence_join_t2_t3x2() {
        let (sources, joined, _terms, bundle, txt, digest) = t2_t3x2_fixture();
        // Round-trip through P-8 canonical JSON (simulating cache reload).
        let wire = encode(&joined).unwrap();
        let reloaded: LicenceSet = decode(&wire).unwrap();
        assert_eq!(reloaded, joined);
        assert!(reloaded.sources["fx.t2open.a.2026"].notice.is_some());
        assert_eq!(
            reloaded.sources["fx.t3sub.b.2026"].isolation,
            Some((IsolationBoundary::SubprocessOnly, 0))
        );
        assert_eq!(
            reloaded.sources["fx.t3facts.c.2026"].isolation,
            Some((IsolationBoundary::FactsOnlyNoRawExport, 280))
        );

        // Dropping an obligation changes the canonical digest.
        let mut dropped = reloaded.clone();
        dropped.sources.remove("fx.t3sub.b.2026");
        assert_ne!(sha256(&encode(&dropped).unwrap()), sha256(&wire));

        let manifest = ValidationCorpusManifest {
            corpus_id: "fx-t2-t3x2".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources,
            licences: reloaded,
            notice_bundle_sha256: Some(digest),
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        let as_of = ForestTime::from_civil(CivilDate::new(2026, 3, 15).unwrap(), 0).unwrap();
        let facts = ExportBundle {
            policy: ProductPolicy::PublicCore,
            as_of,
            members: vec![ExportMember {
                name: "facts.json".into(),
                kind: ExportKind::Facts,
                source_ids: vec![
                    "fx.t2open.a.2026".into(),
                    "fx.t3sub.b.2026".into(),
                    "fx.t3facts.c.2026".into(),
                ],
                bytes: br#"{"derived":true}"#.to_vec(),
            }],
            raw_source_digests: BTreeMap::new(),
        };
        verify_export(&manifest, &facts, Some(&bundle), Some(&txt), &[]).unwrap();

        let raw = ExportBundle {
            policy: ProductPolicy::PublicCore,
            as_of,
            members: vec![ExportMember {
                name: "raw.bin".into(),
                kind: ExportKind::RawBytes,
                source_ids: vec!["fx.t3facts.c.2026".into()],
                bytes: b"raw payload".to_vec(),
            }],
            raw_source_digests: BTreeMap::new(),
        };
        let err = verify_export(&manifest, &raw, Some(&bundle), Some(&txt), &[]).unwrap_err();
        assert_eq!(err.code(), REF_264);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn entitlement_states() {
        let on = CivilDate::new(2026, 3, 15).unwrap();
        let paid = mk_record(
            "fx.paid.series.2026",
            LicenceTier::T4Banned {
                reason: BanReason::PaidProprietarySeries,
            },
            0x55,
            0x66,
        );

        // (a) PublicCore, no entitlement -> 251 (exit 7).
        let e_a = admit(&paid, &ProductPolicy::PublicCore, &[], on).unwrap_err();
        assert_eq!(e_a.code(), REF_251);
        assert_eq!(e_a.exit().0, 7);

        // (b) TenantOverlay with valid {Ingest, Fit} entitlement -> Fit ok, PublicRelease -> 274.
        let policy = ProductPolicy::TenantOverlay {
            tenant: "tenant-a".into(),
        };
        let valid_ent = Entitlement {
            tenant: "tenant-a".into(),
            contract_sha256: Sha256([0x77; 32]),
            from: CivilDate::new(2026, 1, 1).unwrap(),
            until: Some(CivilDate::new(2026, 12, 31).unwrap()),
            uses: [AllowedUse::Ingest, AllowedUse::Fit].into_iter().collect(),
        };
        let set_b = admit(&paid, &policy, std::slice::from_ref(&valid_ent), on).unwrap();
        check_use(
            &set_b,
            &policy,
            std::slice::from_ref(&valid_ent),
            on,
            AllowedUse::Fit,
        )
        .unwrap();
        let e_pub = check_use(
            &set_b,
            &policy,
            std::slice::from_ref(&valid_ent),
            on,
            AllowedUse::PublicRelease,
        )
        .unwrap_err();
        assert_eq!(e_pub.code(), REF_274);
        assert_eq!(e_pub.exit().0, 7);

        // (c) Public redistributable T2 source with verified notice -> PublicRelease passes.
        let t2 = mk_record(
            "fx.open.series.2026",
            LicenceTier::T2OpenAttribution {
                licence_id: "CC-BY-4.0".into(),
                required_notice: "Open attribution.".into(),
                change_note_required: false,
            },
            0x88,
            0x99,
        );
        let set_c = admit(&t2, &ProductPolicy::PublicCore, &[], on).unwrap();
        check_use(&set_c, &ProductPolicy::PublicCore, &[], on, AllowedUse::PublicRelease).unwrap();

        // (d) Expired entitlement (`until` before evaluation date) -> 274 (exit 7).
        let expired_ent = Entitlement {
            until: Some(CivilDate::new(2026, 3, 14).unwrap()),
            ..valid_ent
        };
        let e_d = admit(&paid, &policy, std::slice::from_ref(&expired_ent), on).unwrap_err();
        assert_eq!(e_d.code(), REF_274);
        assert_eq!(e_d.exit().0, 7);
        let e_use = check_use(&set_b, &policy, &[expired_ent], on, AllowedUse::Fit).unwrap_err();
        assert_eq!(e_use.code(), REF_274);
        assert_eq!(e_use.exit().0, 7);
    }

    #[test]
    fn t4_public_core_table() {
        let raw = include_bytes!("../tests/fixtures/licence/t4_public_core.toml");
        let doc = registry::parse("t4_public_core.toml", raw).unwrap();
        let Some(TomlValue::Array(rows)) = doc.root.get("family") else {
            panic!("expected [[family]] rows");
        };
        assert_eq!(rows.len(), 15);
        let on = CivilDate::new(2026, 3, 15).unwrap();
        for (i, item) in rows.iter().enumerate() {
            let TomlValue::Table(t) = item else {
                panic!("expected table");
            };
            let Some(TomlValue::Str(sid)) = t.get("source_id") else {
                panic!("missing source_id");
            };
            let Some(TomlValue::Str(reason_s)) = t.get("ban_reason") else {
                panic!("missing ban_reason");
            };
            let reason = match reason_s.as_str() {
                "PaidProprietarySeries" => BanReason::PaidProprietarySeries,
                "TmsRepublishedExtension" => BanReason::TmsRepublishedExtension,
                "ExchangeMarketDataNoLic" => BanReason::ExchangeMarketDataNoLic,
                "ShareAlikeDatabaseTaint" => BanReason::ShareAlikeDatabaseTaint,
                "NonCommercialPlatformTos" => BanReason::NonCommercialPlatformTos,
                "RestrictedProvincialLicence" => BanReason::RestrictedProvincialLicence,
                other => panic!("unexpected ban_reason {other}"),
            };
            let rec = mk_record(sid, LicenceTier::T4Banned { reason }, i as u8, 0xf0);
            let err = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap_err();
            assert_eq!(err.code(), REF_251, "row {sid}");
            assert_eq!(err.exit().0, 7, "row {sid}");
        }
    }

    #[test]
    fn t2_t3_needs_notice() {
        let (sources, joined, _terms, bundle, txt, digest) = t2_t3x2_fixture();
        let as_of = ForestTime::from_civil(CivilDate::new(2026, 3, 15).unwrap(), 0).unwrap();
        let export = ExportBundle {
            policy: ProductPolicy::PublicCore,
            as_of,
            members: vec![ExportMember {
                name: "summary.json".into(),
                kind: ExportKind::Facts,
                source_ids: vec!["fx.t2open.a.2026".into()],
                bytes: b"{}".to_vec(),
            }],
            raw_source_digests: BTreeMap::new(),
        };
        let manifest_no_notice = ValidationCorpusManifest {
            corpus_id: "fx-no-notice".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: sources.clone(),
            licences: joined.clone(),
            notice_bundle_sha256: None,
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        let e1 = verify_export(&manifest_no_notice, &export, None, None, &[]).unwrap_err();
        assert_eq!(e1.code(), REF_253);
        assert_eq!(e1.exit().0, 7);

        let stale_sha = Sha256([digest.0[0] ^ 0xff; 32]);
        let manifest_stale = ValidationCorpusManifest {
            notice_bundle_sha256: Some(stale_sha),
            ..manifest_no_notice
        };
        let e2 =
            verify_export(&manifest_stale, &export, Some(&bundle), Some(&txt), &[]).unwrap_err();
        assert_eq!(e2.code(), REF_253);
        assert_eq!(e2.exit().0, 7);
    }

    #[test]
    fn t3_raw_export() {
        let on = CivilDate::new(2026, 3, 15).unwrap();
        let as_of = ForestTime::from_civil(on, 0).unwrap();
        let pdf_bytes = b"%PDF-1.7 T3 facts-only exact source bytes".to_vec();
        let mut rec = mk_record(
            "fx.t3facts.pdf.2026",
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 280,
            },
            0,
            0xc3,
        );
        rec.content_sha256 = sha256(&pdf_bytes);
        let set = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap();
        let manifest = ValidationCorpusManifest {
            corpus_id: "fx-t3-pdf".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: vec![rec],
            licences: set,
            notice_bundle_sha256: None,
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        let raw_export = ExportBundle {
            policy: ProductPolicy::PublicCore,
            as_of,
            members: vec![ExportMember {
                name: "report.pdf".into(),
                kind: ExportKind::RawBytes,
                source_ids: vec!["fx.t3facts.pdf.2026".into()],
                bytes: pdf_bytes.clone(),
            }],
            raw_source_digests: BTreeMap::new(),
        };
        assert_eq!(
            verify_export(&manifest, &raw_export, None, None, &[])
                .unwrap_err()
                .code(),
            REF_264
        );
        // Same bytes tagged `Facts` still caught via SHA-256.
        let copy_as_facts = ExportBundle {
            policy: ProductPolicy::PublicCore,
            as_of,
            members: vec![ExportMember {
                name: "report.pdf".into(),
                kind: ExportKind::Facts,
                source_ids: vec!["fx.t3facts.pdf.2026".into()],
                bytes: pdf_bytes,
            }],
            raw_source_digests: BTreeMap::new(),
        };
        assert_eq!(
            verify_export(&manifest, &copy_as_facts, None, None, &[])
                .unwrap_err()
                .code(),
            REF_264
        );
        // Derived facts from same source pass.
        let ok_facts = ExportBundle {
            policy: ProductPolicy::PublicCore,
            as_of,
            members: vec![ExportMember {
                name: "facts.json".into(),
                kind: ExportKind::Facts,
                source_ids: vec!["fx.t3facts.pdf.2026".into()],
                bytes: br#"{"price_usd":32.50}"#.to_vec(),
            }],
            raw_source_digests: BTreeMap::new(),
        };
        verify_export(&manifest, &ok_facts, None, None, &[]).unwrap();
    }

    #[test]
    fn overlay_bytes_in_public_build() {
        let on = CivilDate::new(2026, 3, 15).unwrap();
        let paid = mk_record(
            "fx.tms.overlay.2026",
            LicenceTier::T4Banned {
                reason: BanReason::PaidProprietarySeries,
            },
            0x01,
            0x02,
        );
        let ent = Entitlement {
            tenant: "tenant-x".into(),
            contract_sha256: Sha256([0x42; 32]),
            from: CivilDate::new(2026, 1, 1).unwrap(),
            until: None,
            uses: [AllowedUse::Ingest, AllowedUse::Fit, AllowedUse::Derive]
                .into_iter()
                .collect(),
        };
        let overlay = admit(
            &paid,
            &ProductPolicy::TenantOverlay {
                tenant: "tenant-x".into(),
            },
            std::slice::from_ref(&ent),
            on,
        )
        .unwrap();
        assert!(overlay.sources["fx.tms.overlay.2026"].entitlement.is_some());

        let err = check_use(
            &overlay,
            &ProductPolicy::PublicCore,
            &[ent],
            on,
            AllowedUse::PublicRelease,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_251);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn verbatim_over_cap() {
        let custody: String = (0..600).map(|i| (b'a' + (i % 26) as u8) as char).collect();
        let quote_280 = format!("PREFIX: {} :SUFFIX", &custody[100..380]);
        verbatim_scan(quote_280.as_bytes(), custody.as_bytes(), 280).unwrap();

        let quote_281 = format!("PREFIX: {} :SUFFIX", &custody[100..381]);
        let err = verbatim_scan(quote_281.as_bytes(), custody.as_bytes(), 280).unwrap_err();
        assert_eq!(err.code(), REF_264);
        assert_eq!(err.exit().0, 7);

        // Non-UTF-8 member is not scanned as text.
        let mut binary = vec![0xff, 0xfe, 0xfd];
        binary.extend_from_slice(&custody.as_bytes()[100..500]);
        verbatim_scan(&binary, custody.as_bytes(), 280).unwrap();
    }

    #[test]
    fn join_conflict_276() {
        let on = CivilDate::new(2026, 3, 15).unwrap();
        let rec_a = mk_record(
            "fx.t2open.a.2026",
            LicenceTier::T2OpenAttribution {
                licence_id: "CC-BY-4.0".into(),
                required_notice: "Notice A".into(),
                change_note_required: false,
            },
            0x11,
            0xaa,
        );
        let mut rec_b = rec_a.clone();
        rec_b.terms_sha256 = Sha256([0xbb; 32]);
        let sa = admit(&rec_a, &ProductPolicy::PublicCore, &[], on).unwrap();
        let sb = admit(&rec_b, &ProductPolicy::PublicCore, &[], on).unwrap();

        let err = join_sets(&sa, &sb).unwrap_err();
        assert_eq!(err.code(), REF_276);
        assert_eq!(err.exit().0, 7);
        assert!(
            err.where_().as_str().contains("fx.t2open.a.2026"),
            "where_ was {}",
            err.where_().as_str()
        );

        // Equal immutable terms with different `uses` merge to the intersection.
        let mut s1 = sa.clone();
        s1.sources.get_mut("fx.t2open.a.2026").unwrap().uses =
            [AllowedUse::Ingest, AllowedUse::Fit, AllowedUse::Derive]
                .into_iter()
                .collect();
        let mut s2 = sa;
        s2.sources.get_mut("fx.t2open.a.2026").unwrap().uses =
            [AllowedUse::Fit, AllowedUse::Derive, AllowedUse::PublicRelease]
                .into_iter()
                .collect();
        let merged = join_sets(&s1, &s2).unwrap();
        assert_eq!(
            merged.sources["fx.t2open.a.2026"].uses,
            [AllowedUse::Fit, AllowedUse::Derive].into_iter().collect()
        );
    }

    #[test]
    fn entitlement_boundaries() {
        let ent = Entitlement {
            tenant: "t".into(),
            contract_sha256: Sha256([1; 32]),
            from: CivilDate::new(2026, 3, 1).unwrap(),
            until: Some(CivilDate::new(2026, 3, 31).unwrap()),
            uses: [AllowedUse::Ingest].into_iter().collect(),
        };
        assert!(!entitlement_valid(&ent, "t", CivilDate::new(2026, 2, 28).unwrap()));
        assert!(entitlement_valid(&ent, "t", CivilDate::new(2026, 3, 1).unwrap()));
        assert!(entitlement_valid(&ent, "t", CivilDate::new(2026, 3, 31).unwrap()));
        assert!(!entitlement_valid(&ent, "t", CivilDate::new(2026, 4, 1).unwrap()));
        assert!(!entitlement_valid(&ent, "other", CivilDate::new(2026, 3, 15).unwrap()));

        let open = Entitlement { until: None, ..ent };
        assert!(entitlement_valid(&open, "t", CivilDate::new(2099, 12, 31).unwrap()));
    }

    #[test]
    fn source_rows_e1() {
        let mk_row = |key: &str, url: &str, licence: LicenceTier| SourceRow {
            key: key.into(),
            publisher: "Synthetic Agency".into(),
            canonical_url: url.into(),
            terms_url: format!("{url}/terms"),
            licence,
            confidentiality: Label::public(),
            products: Vec::new(),
            mvc_tier: None,
            dialect_id: None,
            proxy_for: Vec::new(),
            gotchas: Vec::new(),
        };

        let mut status = BTreeMap::new();
        status.insert("fx.banned".into(), 'B');
        status.insert("fx.unverified".into(), 'U');

        // Status B with T1PublicDomain -> 218 (exit 8).
        let bad_b = vec![mk_row(
            "fx.banned",
            "https://agency.gov/banned",
            LicenceTier::T1PublicDomain,
        )];
        let eb = check_source_rows(&bad_b, &status).unwrap_err();
        assert_eq!(eb.code(), REF_218);
        assert_eq!(eb.exit().0, 8);

        // Status U on `.gov` host with T2OpenAttribution (or T1) -> 218 (no `.gov` inference!).
        let bad_u = vec![mk_row(
            "fx.unverified",
            "https://agency.gov/data",
            LicenceTier::T2OpenAttribution {
                licence_id: "CC-BY-4.0".into(),
                required_notice: "Notice".into(),
                change_note_required: false,
            },
        )];
        assert_eq!(check_source_rows(&bad_u, &status).unwrap_err().code(), REF_218);

        // Valid B -> T4Banned and U -> T3 FactsOnlyNoRawExport.
        let good = vec![
            mk_row(
                "fx.banned",
                "https://agency.gov/banned",
                LicenceTier::T4Banned {
                    reason: BanReason::PaidProprietarySeries,
                },
            ),
            mk_row(
                "fx.unverified",
                "https://agency.gov/data",
                LicenceTier::T3IsolatedOrFactsOnly {
                    boundary: IsolationBoundary::FactsOnlyNoRawExport,
                    max_verbatim_bytes: 0,
                },
            ),
        ];
        check_source_rows(&good, &status).unwrap();
    }

    #[test]
    fn synthetic_or() {
        let s = LicenceSet::empty();
        let l = Label::public();
        assert!(!join_manifest_provenance(&[(&s, &l, false), (&s, &l, false)]).unwrap().2);
        assert!(join_manifest_provenance(&[(&s, &l, false), (&s, &l, true)]).unwrap().2);
        assert!(join_manifest_provenance(&[(&s, &l, true), (&s, &l, false)]).unwrap().2);
    }

    #[test]
    fn licence_semilattice_prop_10k() {
        let key = [PROP_SEED as u32, (PROP_SEED >> 32) as u32];
        let pool: Vec<(String, SourceObligation)> = (0..6)
            .map(|i| {
                let tier = match i % 4 {
                    0 => LicenceTierKey::T1,
                    1 => LicenceTierKey::T2,
                    2 => LicenceTierKey::T3,
                    _ => LicenceTierKey::T4,
                };
                let sid = format!("fx.src.{i}.2026");
                let ob = SourceObligation {
                    terms_sha256: Sha256([i as u8 + 1; 32]),
                    terms_version: "2026".into(),
                    tier,
                    uses: AllowedUse::ALL.into_iter().collect(),
                    isolation: (tier == LicenceTierKey::T3)
                        .then_some((IsolationBoundary::FactsOnlyNoRawExport, 128)),
                    notice: (tier == LicenceTierKey::T2).then(|| NoticeEntry {
                        source_id: sid.clone(),
                        licence_id: "CC-BY-4.0".into(),
                        text: format!("Notice {i}"),
                        change_note: None,
                    }),
                    entitlement: None,
                    lineage: vec![format!("lin-{i}")],
                };
                (sid, ob)
            })
            .collect();

        let mk_set = |mask: u32| -> LicenceSet {
            let mut tiers = BTreeSet::new();
            let mut sources = BTreeMap::new();
            for (i, (sid, ob)) in pool.iter().enumerate() {
                if (mask >> i) & 1 == 1 {
                    tiers.insert(ob.tier);
                    sources.insert(sid.clone(), ob.clone());
                }
            }
            LicenceSet { tiers, sources }
        };

        for case in 0u64..10_000 {
            let blk = philox4x32_10([case as u32, (case >> 32) as u32, 0, 0], key);
            let a = mk_set(blk[0] & 0x3f);
            let b = mk_set(blk[1] & 0x3f);
            let c = mk_set(blk[2] & 0x3f);
            // Idempotent
            assert_eq!(join_sets(&a, &a).unwrap(), a, "seed={PROP_SEED:#x} case={case}");
            // Commutative
            assert_eq!(
                join_sets(&a, &b).unwrap(),
                join_sets(&b, &a).unwrap(),
                "seed={PROP_SEED:#x} case={case}"
            );
            // Associative
            assert_eq!(
                join_sets(&join_sets(&a, &b).unwrap(), &c).unwrap(),
                join_sets(&a, &join_sets(&b, &c).unwrap()).unwrap(),
                "seed={PROP_SEED:#x} case={case}"
            );
        }
    }
}
