//! Pure S0 FMT-NOTICE-1 deterministic attribution generator and `terms_sha256` guard
//! (`BD-094`, §33.4–§33.5, INV-DATA-3, B3D-WP-03-18).
//!
//! Pure std-only core shared by `fforest-ingest::licence::notice` and `main`'s detached
//! export verifier. `notice_digest` is the SHA-256 of the P-8 canonical JSON of
//! `NoticeBundle` (never of `NOTICE.txt`, whose digest lives in `NoticeBundle.notice_txt`).

use std::collections::{BTreeMap, BTreeSet};

use crate::ids::Sha256;
use crate::refusal::{REF_253, Refusal};
use crate::sha256::sha256;

use super::licence_check::locator_segment;
use super::{LicenceSet, LicenceTierKey, NoticeBundle, NoticeLine, ValidationCorpusManifest, encode};

fn ref253(where_: String) -> Refusal {
    Refusal::at(REF_253, where_).expect("owned refusal 253 with valid locator")
}

fn contains_forbidden_text_chars(s: &str) -> bool {
    s.contains('\r') || s.contains('\u{feff}')
}

/// Terms metadata indexed by `source_id` for FMT-NOTICE-1 generation (`BD-094`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TermsEntry {
    pub licence_url: String,
    /// `None` represents a mirror entry lacking a pinned `terms_sha256` (refuses `253`).
    pub terms_sha256: Option<Sha256>,
    /// True when the open licence requires a non-empty `Changes:` note (e.g. modified CC BY 4.0).
    pub change_note_required: bool,
}

/// Map from versioned `source_id` to pinned licence URL and terms checksum.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TermsIndex {
    pub entries: BTreeMap<String, TermsEntry>,
}

impl TermsIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, source_id: impl Into<String>, entry: TermsEntry) -> Option<TermsEntry> {
        self.entries.insert(source_id.into(), entry)
    }

    pub fn get(&self, source_id: &str) -> Option<&TermsEntry> {
        self.entries.get(source_id)
    }
}

/// Build the deterministic FMT-NOTICE-1 [`NoticeBundle`] and `NOTICE.txt` UTF-8 bytes
/// (LF-only, no BOM, one empty line between blocks, single trailing LF) per B3D-WP-03-18.
///
/// Only T2 (`LicenceTierKey::T2`) obligations emit notice blocks. Any entry in `terms` for a
/// source in `set.sources` with `terms_sha256: None`, any T2 obligation missing a notice/terms
/// entry or disagreeing on `terms_sha256`, or any `change_note_required` obligation with
/// `change_note: None` refuses `FFOREST-REF-253` (exit 7).
pub fn build_notice(
    set: &LicenceSet,
    terms: &TermsIndex,
) -> Result<(NoticeBundle, Vec<u8>), Refusal> {
    let mut lines: BTreeSet<NoticeLine> = BTreeSet::new();

    for (source_id, ob) in &set.sources {
        let seg = locator_segment(source_id);
        if let Some(term) = terms.get(source_id)
            && term.terms_sha256.is_none()
        {
            return Err(ref253(format!("data.notice.missing_terms_sha256.{seg}")));
        }
        if ob.tier != LicenceTierKey::T2 {
            continue;
        }
        let Some(entry) = &ob.notice else {
            return Err(ref253(format!("data.notice.missing_entry.{seg}")));
        };
        let Some(term) = terms.get(source_id) else {
            return Err(ref253(format!("data.notice.missing_terms.{seg}")));
        };
        let Some(pinned_sha) = term.terms_sha256 else {
            return Err(ref253(format!("data.notice.missing_terms_sha256.{seg}")));
        };
        if pinned_sha != ob.terms_sha256 {
            return Err(ref253(format!("data.notice.stale_terms.{seg}")));
        }
        if term.change_note_required
            && entry
                .change_note
                .as_deref()
                .is_none_or(|note| note.trim().is_empty())
        {
            return Err(ref253(format!("data.notice.change_note_required.{seg}")));
        }
        if contains_forbidden_text_chars(&entry.source_id)
            || contains_forbidden_text_chars(&entry.licence_id)
            || contains_forbidden_text_chars(&entry.text)
            || contains_forbidden_text_chars(&term.licence_url)
            || entry
                .change_note
                .as_deref()
                .is_some_and(contains_forbidden_text_chars)
        {
            return Err(ref253(format!("data.notice.invalid_text.{seg}")));
        }
        let line = NoticeLine {
            entry: entry.clone(),
            licence_url: term.licence_url.clone(),
            terms_sha256: ob.terms_sha256,
        };
        line.validate()
            .map_err(|_| ref253(format!("data.notice.invalid_line.{seg}")))?;
        lines.insert(line);
    }

    let entries: Vec<NoticeLine> = lines.into_iter().collect();
    let txt_bytes = render_notice_txt(&entries);
    let bundle = NoticeBundle {
        entries,
        notice_txt: sha256(&txt_bytes),
    };
    bundle
        .validate()
        .map_err(|_| ref253("data.notice.bundle_invalid".to_owned()))?;
    Ok((bundle, txt_bytes))
}

/// Format sorted unique [`NoticeLine`] records into canonical B3D-WP-03-18 `NOTICE.txt` bytes.
pub fn render_notice_txt(entries: &[NoticeLine]) -> Vec<u8> {
    if entries.is_empty() {
        return Vec::new();
    }
    let mut out = String::new();
    for (idx, line) in entries.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        out.push_str("Source: ");
        out.push_str(&line.entry.source_id);
        out.push('\n');
        out.push_str("Licence: ");
        out.push_str(&line.entry.licence_id);
        out.push(' ');
        out.push_str(&line.licence_url);
        out.push('\n');
        out.push_str("Terms-SHA256: ");
        out.push_str(&line.terms_sha256.to_string());
        out.push('\n');
        out.push_str(&line.entry.text);
        out.push('\n');
        if let Some(note) = &line.entry.change_note {
            out.push_str("Changes: ");
            out.push_str(note);
            out.push('\n');
        }
    }
    out.into_bytes()
}

/// SHA-256 of the P-8 canonical JSON of `bundle` (`NoticeBundle`, NOT `NOTICE.txt`).
pub fn notice_digest(bundle: &NoticeBundle) -> Result<Sha256, Refusal> {
    let json = encode(bundle).map_err(|_| ref253("data.notice.encode_failed".to_owned()))?;
    Ok(sha256(&json))
}

/// Pure FMT-NOTICE-1 export guard (`BD-094`, B3D-WP-03-18).
///
/// Refuses `FFOREST-REF-253` (exit 7) when:
/// - any `DataSourceRecord` disagrees with its `LicenceSet` obligation's `terms_sha256`;
/// - any T2 obligation exists in `manifest.licences.sources` (ignoring `tiers`) without a
///   matching verified `NoticeBundle` and `manifest.notice_bundle_sha256`;
/// - `notice_digest(bundle)` != `manifest.notice_bundle_sha256`;
/// - supplied `notice_txt` bytes do not hash to `bundle.notice_txt`;
/// - any T2 obligation lacks a `NoticeLine` with matching `entry` and `terms_sha256`.
pub fn check_notice(
    manifest: &ValidationCorpusManifest,
    bundle: Option<&NoticeBundle>,
    notice_txt: Option<&[u8]>,
) -> Result<(), Refusal> {
    for src in &manifest.sources {
        if let Some(ob) = manifest.licences.sources.get(&src.source_id)
            && ob.terms_sha256 != src.terms_sha256
        {
            return Err(ref253(format!(
                "data.notice.source_terms_mismatch.{}",
                locator_segment(&src.source_id)
            )));
        }
    }

    let t2_obs: Vec<(&String, &super::SourceObligation)> = manifest
        .licences
        .sources
        .iter()
        .filter(|(_, ob)| ob.tier == LicenceTierKey::T2)
        .collect();

    if t2_obs.is_empty() {
        if let (Some(expected), Some(b)) = (manifest.notice_bundle_sha256, bundle) {
            if notice_digest(b)? != expected {
                return Err(ref253("data.notice.stale_bundle_digest".to_owned()));
            }
            if let Some(txt) = notice_txt
                && sha256(txt) != b.notice_txt
            {
                return Err(ref253("data.notice.stale_notice_txt".to_owned()));
            }
        }
        return Ok(());
    }

    let Some(expected_sha) = manifest.notice_bundle_sha256 else {
        return Err(ref253("data.notice.missing_manifest_digest".to_owned()));
    };
    let Some(b) = bundle else {
        return Err(ref253("data.notice.missing_bundle".to_owned()));
    };
    b.validate()
        .map_err(|_| ref253("data.notice.invalid_bundle".to_owned()))?;
    if notice_digest(b)? != expected_sha {
        return Err(ref253("data.notice.stale_bundle_digest".to_owned()));
    }
    if let Some(txt) = notice_txt
        && sha256(txt) != b.notice_txt
    {
        return Err(ref253("data.notice.stale_notice_txt".to_owned()));
    }

    for (sid, ob) in t2_obs {
        let seg = locator_segment(sid);
        let matched = b.entries.iter().find(|line| {
            line.entry.source_id == *sid
                && line.terms_sha256 == ob.terms_sha256
                && ob.notice.as_ref().is_none_or(|exp| &line.entry == exp)
        });
        if matched.is_none() {
            return Err(ref253(format!("data.notice.missing_or_stale_line.{seg}")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authz::Label;
    use crate::data_contract::licence_check::admit_with_change_note;
    use crate::data_contract::{DataSourceRecord, LicenceTier, MvcTier, ProductPolicy};
    use crate::time::{CivilDate, ForestTime, RecordTime, TimeEvidence, TimeSource};

    #[test]
    fn detached_notice_check() {
        let on = CivilDate::new(2026, 4, 1).unwrap();
        let terms_sha = Sha256([0xaa; 32]);
        let rec = DataSourceRecord {
            source_id: "fx.ccby.a.2026".into(),
            canonical_url: "https://example.org/a".into(),
            retrieved: RecordTime {
                lo: ForestTime::from_micros(1_700_000_000_000_000),
                hi: ForestTime::from_micros(1_700_000_000_000_000),
                evidence: TimeEvidence {
                    source: TimeSource::HostClock,
                    receipt: None,
                },
            },
            content_sha256: Sha256([0x10; 32]),
            terms_url: "https://creativecommons.org/licenses/by/4.0/".into(),
            terms_sha256: terms_sha,
            vintage_tag: "2026".into(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T2OpenAttribution {
                licence_id: "CC-BY-4.0".into(),
                required_notice: "Data provided by Synthetic A.".into(),
                change_note_required: true,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fx.a.v1".into(),
        };
        let set = admit_with_change_note(
            &rec,
            &ProductPolicy::PublicCore,
            &[],
            on,
            Some("resampled to 30 m".into()),
        )
        .unwrap();
        let mut terms = TermsIndex::new();
        terms.insert(
            "fx.ccby.a.2026",
            TermsEntry {
                licence_url: rec.terms_url.clone(),
                terms_sha256: Some(terms_sha),
                change_note_required: true,
            },
        );
        let (bundle, txt) = build_notice(&set, &terms).unwrap();
        let digest = notice_digest(&bundle).unwrap();
        let manifest = ValidationCorpusManifest {
            corpus_id: "fx-notice".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: vec![rec],
            licences: set,
            notice_bundle_sha256: Some(digest),
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        check_notice(&manifest, Some(&bundle), Some(&txt)).unwrap();

        let mut tampered_txt = txt.clone();
        tampered_txt.push(b' ');
        assert_eq!(
            check_notice(&manifest, Some(&bundle), Some(&tampered_txt))
                .unwrap_err()
                .code(),
            REF_253
        );
        assert_eq!(
            check_notice(&manifest, None, None).unwrap_err().code(),
            REF_253
        );
    }
}
