//! FMT-NOTICE-1 attribution file writer and `terms_sha256` guard (`BD-094`, §33.4–§33.5,
//! INV-DATA-3, B3D-WP-03-18).

use std::fs;
use std::path::Path;

use fforest_core::data_contract::{ValidationCorpusManifest, encode};
use fforest_core::ids::Sha256;
use fforest_core::refusal::{REF_253, REF_553, Refusal};

pub use fforest_core::data_contract::notice_bundle::{
    TermsEntry, TermsIndex, build_notice, check_notice, notice_digest, render_notice_txt,
};

/// Library entry point backing `fforest data notice --corpus <id> --out <dir>` (`BD-094`).
///
/// Generates the deterministic FMT-NOTICE-1 bundle for all T2 inputs in `corpus.licences`,
/// verifies completeness before writing any output byte, writes `<out>/NOTICE.txt` and
/// `<out>/attribution.json`, and returns `notice_digest(&bundle)` (SHA-256 of the P-8 JSON).
pub fn notice_leaf(
    corpus: &ValidationCorpusManifest,
    terms: &TermsIndex,
    out: &Path,
) -> Result<Sha256, Refusal> {
    corpus.validate()?;
    let (bundle, txt) = build_notice(&corpus.licences, terms)?;
    let json = encode(&bundle).map_err(|_| {
        Refusal::at(REF_253, "data.notice.encode_failed").expect("owned refusal 253")
    })?;
    let digest = notice_digest(&bundle)?;

    fs::create_dir_all(out).map_err(|_| {
        Refusal::at(REF_553, "data.notice.create_out_dir").expect("owned refusal 553")
    })?;
    fs::write(out.join("NOTICE.txt"), &txt).map_err(|_| {
        Refusal::at(REF_553, "data.notice.write_notice_txt").expect("owned refusal 553")
    })?;
    fs::write(out.join("attribution.json"), &json).map_err(|_| {
        Refusal::at(REF_553, "data.notice.write_attribution_json").expect("owned refusal 553")
    })?;
    Ok(digest)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use fforest_core::authz::Label;
    use fforest_core::data_contract::{
        AllowedUse, DataSourceRecord, IsolationBoundary, LicenceSet, LicenceTier, LicenceTierKey,
        MvcTier, NoticeBundle, NoticeEntry, ProductPolicy, SourceObligation,
        ValidationCorpusManifest, decode, encode,
    };
    use fforest_core::ids::Sha256;
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::refusal::REF_253;
    use fforest_core::sha256::sha256;
    use fforest_core::time::{CivilDate, ForestTime, RecordTime, TimeEvidence, TimeSource};

    use super::*;
    use crate::licence::{admit, admit_with_change_note, join_sets};

    const PROP_SEED: u64 = 0x5eed_0094_a77b_0001;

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

    fn positive_fixture() -> (Vec<DataSourceRecord>, LicenceSet, TermsIndex) {
        let on = CivilDate::new(2026, 4, 1).unwrap();
        let rec_ccby = DataSourceRecord {
            source_id: "fx.ccby.a.2026".into(),
            canonical_url: "https://example.org/ccby-a".into(),
            retrieved: stamp(),
            content_sha256: Sha256([0x11; 32]),
            terms_url: "https://creativecommons.org/licenses/by/4.0/".into(),
            terms_sha256: Sha256([0xaa; 32]),
            vintage_tag: "2026".into(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T2OpenAttribution {
                licence_id: "CC-BY-4.0".into(),
                required_notice: "Synthetic Dataset A contributors.".into(),
                change_note_required: true,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fx.a.v1".into(),
        };
        let rec_ogl = DataSourceRecord {
            source_id: "fx.oglbc.b.2025".into(),
            canonical_url: "https://example.ca/ogl-bc".into(),
            retrieved: stamp(),
            content_sha256: Sha256([0x22; 32]),
            terms_url: "https://www2.gov.bc.ca/gov/content/data/open-data/open-government-licence-bc".into(),
            terms_sha256: Sha256([0xbb; 32]),
            vintage_tag: "2025".into(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T2OpenAttribution {
                licence_id: "OGL-BC".into(),
                required_notice: "Contains information licensed under the Open Government Licence - British Columbia.".into(),
                change_note_required: false,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fx.b.v1".into(),
        };
        let rec_cop = DataSourceRecord {
            source_id: "fx.copernicus.s2.2026".into(),
            canonical_url: "https://example.eu/sentinel-2".into(),
            retrieved: stamp(),
            content_sha256: Sha256([0x33; 32]),
            terms_url: "https://dataspace.copernicus.eu/terms".into(),
            terms_sha256: Sha256([0xcc; 32]),
            vintage_tag: "2026".into(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T2OpenAttribution {
                licence_id: "Copernicus".into(),
                required_notice: "contains modified Copernicus Sentinel data 2026".into(),
                change_note_required: false,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fx.c.v1".into(),
        };

        let s1 = admit_with_change_note(
            &rec_ccby,
            &ProductPolicy::PublicCore,
            &[],
            on,
            Some("resampled to 30 m".into()),
        )
        .unwrap();
        let s2 = admit(&rec_ogl, &ProductPolicy::PublicCore, &[], on).unwrap();
        let s3 = admit(&rec_cop, &ProductPolicy::PublicCore, &[], on).unwrap();
        let joined = join_sets(&join_sets(&s1, &s2).unwrap(), &s3).unwrap();

        let mut terms = TermsIndex::new();
        terms.insert(
            "fx.ccby.a.2026",
            TermsEntry {
                licence_url: rec_ccby.terms_url.clone(),
                terms_sha256: Some(rec_ccby.terms_sha256),
                change_note_required: true,
            },
        );
        terms.insert(
            "fx.oglbc.b.2025",
            TermsEntry {
                licence_url: rec_ogl.terms_url.clone(),
                terms_sha256: Some(rec_ogl.terms_sha256),
                change_note_required: false,
            },
        );
        terms.insert(
            "fx.copernicus.s2.2026",
            TermsEntry {
                licence_url: rec_cop.terms_url.clone(),
                terms_sha256: Some(rec_cop.terms_sha256),
                change_note_required: false,
            },
        );
        (vec![rec_ccby, rec_ogl, rec_cop], joined, terms)
    }

    #[test]
    fn notice_positive() {
        let (_recs, set, terms) = positive_fixture();
        let (bundle, txt) = build_notice(&set, &terms).unwrap();
        assert_eq!(bundle.entries.len(), 3);
        let ids: Vec<&str> = bundle.entries.iter().map(|l| l.entry.source_id.as_str()).collect();
        assert_eq!(ids, vec!["fx.ccby.a.2026", "fx.copernicus.s2.2026", "fx.oglbc.b.2025"]);
        assert_eq!(bundle.notice_txt, sha256(&txt));
        let txt_s = std::str::from_utf8(&txt).unwrap();
        assert!(txt_s.contains("Changes: resampled to 30 m\n"));
        assert!(txt_s.contains("contains modified Copernicus Sentinel data 2026\n"));
        assert!(txt_s.contains("Licence: OGL-BC "));
    }

    #[test]
    fn notice_byte_identical() {
        let (_recs, set, terms) = positive_fixture();
        let (b1, t1) = build_notice(&set, &terms).unwrap();
        let mut rev_sources = BTreeMap::new();
        for (k, v) in set.sources.iter().rev() {
            rev_sources.insert(k.clone(), v.clone());
        }
        let rev_set = LicenceSet {
            tiers: set.tiers.clone(),
            sources: rev_sources,
        };
        let (b2, t2) = build_notice(&rev_set, &terms).unwrap();
        assert_eq!(t1, t2);
        assert_eq!(encode(&b1).unwrap(), encode(&b2).unwrap());
    }

    #[test]
    fn notice_layout_golden() {
        let (recs, set, terms) = positive_fixture();
        let (bundle, txt) = build_notice(&set, &terms).unwrap();
        let golden_txt = include_bytes!("../../tests/golden/notice/notice_positive.NOTICE.txt");
        let golden_json =
            include_bytes!("../../tests/golden/notice/notice_positive.attribution.json");
        assert_eq!(txt.as_slice(), golden_txt.as_slice());
        assert_eq!(encode(&bundle).unwrap().as_slice(), golden_json.as_slice());

        // Also exercise `notice_leaf` file writer in a unique temp directory.
        let out = std::env::temp_dir().join(format!(
            "fforest-ingest-notice-test-{}",
            std::process::id()
        ));
        let manifest = ValidationCorpusManifest {
            corpus_id: "fx-notice-pos".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: recs,
            licences: set,
            notice_bundle_sha256: Some(notice_digest(&bundle).unwrap()),
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        let leaf_sha = notice_leaf(&manifest, &terms, &out).unwrap();
        assert_eq!(leaf_sha, sha256(golden_json));
        assert_eq!(fs::read(out.join("NOTICE.txt")).unwrap(), golden_txt);
        assert_eq!(fs::read(out.join("attribution.json")).unwrap(), golden_json);
        let _ = fs::remove_dir_all(&out);
    }

    #[test]
    fn notice_digest_is_json_sha() {
        let golden_json =
            include_bytes!("../../tests/golden/notice/notice_positive.attribution.json");
        let golden_txt = include_bytes!("../../tests/golden/notice/notice_positive.NOTICE.txt");
        let bundle: NoticeBundle = decode(golden_json).unwrap();
        let d = notice_digest(&bundle).unwrap();
        assert_eq!(d, sha256(golden_json));
        assert_ne!(d, sha256(golden_txt));
        assert_eq!(bundle.notice_txt, sha256(golden_txt));
    }

    #[test]
    fn notice_sort_dedup() {
        let on = CivilDate::new(2026, 4, 1).unwrap();
        let rec = DataSourceRecord {
            source_id: "fx.dup.a.2026".into(),
            canonical_url: "https://example.org/dup".into(),
            retrieved: stamp(),
            content_sha256: Sha256([0x10; 32]),
            terms_url: "https://example.org/terms".into(),
            terms_sha256: Sha256([0x20; 32]),
            vintage_tag: "2026".into(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T2OpenAttribution {
                licence_id: "CC-BY-4.0".into(),
                required_notice: "Same notice reached twice.".into(),
                change_note_required: false,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fx.v1".into(),
        };
        let s1 = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap();
        let s2 = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap();
        let joined = join_sets(&s1, &s2).unwrap();
        let mut terms = TermsIndex::new();
        terms.insert(
            "fx.dup.a.2026",
            TermsEntry {
                licence_url: rec.terms_url.clone(),
                terms_sha256: Some(rec.terms_sha256),
                change_note_required: false,
            },
        );
        let (bundle, _) = build_notice(&joined, &terms).unwrap();
        assert_eq!(bundle.entries.len(), 1);
    }

    #[test]
    fn notice_mixed_t2_t3() {
        let mut sources = BTreeMap::new();
        sources.insert(
            "fx.t2open.a.2026".into(),
            SourceObligation {
                terms_sha256: Sha256([0xa1; 32]),
                terms_version: "2026".into(),
                tier: LicenceTierKey::T2,
                uses: AllowedUse::ALL.into_iter().collect(),
                isolation: None,
                notice: Some(NoticeEntry {
                    source_id: "fx.t2open.a.2026".into(),
                    licence_id: "CC-BY-4.0".into(),
                    text: "Open A".into(),
                    change_note: None,
                }),
                entitlement: None,
                lineage: Vec::new(),
            },
        );
        sources.insert(
            "fx.t3sub.b.2026".into(),
            SourceObligation {
                terms_sha256: Sha256([0xb2; 32]),
                terms_version: "2026".into(),
                tier: LicenceTierKey::T3,
                uses: [AllowedUse::Ingest, AllowedUse::Fit, AllowedUse::Derive]
                    .into_iter()
                    .collect(),
                isolation: Some((IsolationBoundary::SubprocessOnly, 0)),
                notice: None,
                entitlement: None,
                lineage: Vec::new(),
            },
        );
        let set = LicenceSet {
            tiers: [LicenceTierKey::T2, LicenceTierKey::T3].into_iter().collect(),
            sources,
        };
        let mut terms = TermsIndex::new();
        terms.insert(
            "fx.t2open.a.2026",
            TermsEntry {
                licence_url: "https://example.org/ccby".into(),
                terms_sha256: Some(Sha256([0xa1; 32])),
                change_note_required: false,
            },
        );
        let (bundle, txt) = build_notice(&set, &terms).unwrap();
        assert_eq!(bundle.entries.len(), 1);
        assert_eq!(bundle.entries[0].entry.source_id, "fx.t2open.a.2026");

        let manifest = ValidationCorpusManifest {
            corpus_id: "fx-mixed".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: Vec::new(),
            licences: set,
            notice_bundle_sha256: Some(notice_digest(&bundle).unwrap()),
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        check_notice(&manifest, Some(&bundle), Some(&txt)).unwrap();
        let err = check_notice(&manifest, None, None).unwrap_err();
        assert_eq!(err.code(), REF_253);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn notice_stale_terms() {
        let (_recs, mut set, terms) = positive_fixture();
        let (bundle, txt) = build_notice(&set, &terms).unwrap();
        let digest = notice_digest(&bundle).unwrap();
        // Update obligation's terms_sha256 after bundle was built -> 253.
        set.sources.get_mut("fx.ccby.a.2026").unwrap().terms_sha256 = Sha256([0xfe; 32]);
        let manifest = ValidationCorpusManifest {
            corpus_id: "fx-stale".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: Vec::new(),
            licences: set,
            notice_bundle_sha256: Some(digest),
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        assert_eq!(
            check_notice(&manifest, Some(&bundle), Some(&txt))
                .unwrap_err()
                .code(),
            REF_253
        );
    }

    #[test]
    fn notice_stale_txt() {
        let (_recs, set, terms) = positive_fixture();
        let (bundle, mut txt) = build_notice(&set, &terms).unwrap();
        let manifest = ValidationCorpusManifest {
            corpus_id: "fx-stale-txt".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: Vec::new(),
            licences: set,
            notice_bundle_sha256: Some(notice_digest(&bundle).unwrap()),
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        txt.extend_from_slice(b"extra");
        assert_eq!(
            check_notice(&manifest, Some(&bundle), Some(&txt))
                .unwrap_err()
                .code(),
            REF_253
        );
    }

    #[test]
    fn notice_missing_terms() {
        let (_recs, set, mut terms) = positive_fixture();
        terms.insert(
            "fx.oglbc.b.2025",
            TermsEntry {
                licence_url: "https://example.ca/ogl".into(),
                terms_sha256: None,
                change_note_required: false,
            },
        );
        let err = build_notice(&set, &terms).unwrap_err();
        assert_eq!(err.code(), REF_253);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn change_note_required() {
        let (_recs, mut set, terms) = positive_fixture();
        set.sources
            .get_mut("fx.ccby.a.2026")
            .unwrap()
            .notice
            .as_mut()
            .unwrap()
            .change_note = None;
        let err = build_notice(&set, &terms).unwrap_err();
        assert_eq!(err.code(), REF_253);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn no_logo_no_pii() {
        let (_recs, set, terms) = positive_fixture();
        let (_bundle, txt) = build_notice(&set, &terms).unwrap();
        assert!(!txt.starts_with(&[0xef, 0xbb, 0xbf]));
        assert!(!txt.contains(&b'\r'));
        let s = std::str::from_utf8(&txt).unwrap();
        assert!(s.ends_with('\n'));
        assert!(!s.ends_with("\n\n"));
        assert!(!s.contains("data:image/"));
        assert!(!s.contains("<svg"));
    }

    #[test]
    fn notice_determinism_prop_10k() {
        let key = [PROP_SEED as u32, (PROP_SEED >> 32) as u32];
        for case in 0u64..10_000 {
            let blk = philox4x32_10([case as u32, (case >> 32) as u32, 0, 0], key);
            let mask = blk[0] & 0x0f;
            let mut set = LicenceSet::empty();
            let mut terms = TermsIndex::new();
            for i in 0..4u8 {
                if (mask >> i) & 1 == 0 {
                    continue;
                }
                let sid = format!("fx.p.{i}.2026");
                let sha = Sha256([0x40 + i; 32]);
                set.tiers.insert(LicenceTierKey::T2);
                set.sources.insert(
                    sid.clone(),
                    SourceObligation {
                        terms_sha256: sha,
                        terms_version: "2026".into(),
                        tier: LicenceTierKey::T2,
                        uses: BTreeSet::from([AllowedUse::Ingest, AllowedUse::PublicRelease]),
                        isolation: None,
                        notice: Some(NoticeEntry {
                            source_id: sid.clone(),
                            licence_id: "CC-BY-4.0".into(),
                            text: format!("Synthetic attribution {i}"),
                            change_note: ((blk[1] >> i) & 1 == 1)
                                .then(|| format!("modified step {i}")),
                        }),
                        entitlement: None,
                        lineage: Vec::new(),
                    },
                );
                terms.insert(
                    sid,
                    TermsEntry {
                        licence_url: format!("https://example.org/lic/{i}"),
                        terms_sha256: Some(sha),
                        change_note_required: false,
                    },
                );
            }
            let (b1, t1) = build_notice(&set, &terms).unwrap();
            let (b2, t2) = build_notice(&set, &terms).unwrap();
            assert_eq!(b1, b2, "seed={PROP_SEED:#x} case={case}");
            assert_eq!(t1, t2, "seed={PROP_SEED:#x} case={case}");
            assert!(!t1.contains(&b'\r'));
        }
    }
}
