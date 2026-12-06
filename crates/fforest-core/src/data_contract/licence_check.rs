//! Pure S0 licence admission, join, entitlement, and detached export-verification
//! predicates (`BD-093`, §33.4–§33.6, G-DATA-LIC, INV-DATA-1).
//!
//! Kept in `fforest-core` (std-only, zero I/O) so `main` can run detached export
//! verification over persisted FMT-CORPUS-1 / FMT-NOTICE-1 bytes without linking
//! `ingest/`. Export decisions read ONLY `LicenceSet.sources` (never `tiers`).

use std::collections::{BTreeMap, BTreeSet};

use crate::authz::Label;
use crate::canonical::{
    Canonical, Error, Value, hex_bytes, obj, read_hex_bytes, require_fields,
};
use crate::ids::{Digest32, Sha256};
use crate::refusal::{REF_218, REF_251, REF_253, REF_264, REF_274, Refusal, RefusalCode};
use crate::sha256::sha256;
use crate::time::{CivilDate, ForestTime};

use super::notice_bundle::check_notice;
use super::{
    AllowedUse, DataSourceRecord, Entitlement, IsolationBoundary, LicenceSet, LicenceTier,
    LicenceTierKey, NoticeBundle, NoticeEntry, ProductPolicy, SourceObligation, SourceRow,
    ValidationCorpusManifest,
};

const ENTITLEMENT_DOMAIN: &str = "FMT-ENTITLEMENT-1";

pub(crate) fn locator_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dot = true;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-') {
            out.push(ch);
            prev_dot = false;
        } else if ch == '.' && !prev_dot {
            out.push('.');
            prev_dot = true;
        } else {
            out.push('_');
            prev_dot = false;
        }
    }
    while out.ends_with('.') {
        out.pop();
    }
    if out.is_empty() {
        "item".to_owned()
    } else {
        out
    }
}

fn refusal(code: RefusalCode, where_: String) -> Refusal {
    Refusal::at(code, where_).expect("owned data-lane refusal code with valid locator")
}

/// Derive the internal `Digest32` tag referencing an [`Entitlement`]'s contract checksum.
///
/// External `Sha256` and internal `Digest32` never convert directly; this domain-separated
/// derivation binds `SourceObligation.entitlement` without erasing the type split.
pub fn entitlement_digest(contract_sha256: &Sha256) -> Digest32 {
    Digest32::derive(ENTITLEMENT_DOMAIN, &contract_sha256.0)
}

/// Kind of payload carried by an [`ExportMember`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExportKind {
    RawBytes,
    Facts,
}

impl Canonical for ExportKind {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::RawBytes => "RawBytes",
            Self::Facts => "Facts",
        })
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("RawBytes") => Ok(Self::RawBytes),
            Some("Facts") => Ok(Self::Facts),
            _ => Err(Error::new(0, "invalid ExportKind")),
        }
    }
}

/// One member file/payload proposed for an export bundle (§33.5, BD-093).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportMember {
    pub name: String,
    pub kind: ExportKind,
    /// Contributing `source_id`s; when empty, all sources in `manifest.licences.sources` apply.
    pub source_ids: Vec<String>,
    pub bytes: Vec<u8>,
}

impl Canonical for ExportMember {
    fn to_value(&self) -> Value {
        obj([
            ("bytes", hex_bytes(&self.bytes)),
            ("kind", self.kind.to_value()),
            ("name", self.name.to_value()),
            ("source_ids", self.source_ids.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["bytes", "kind", "name", "source_ids"])?;
        Ok(Self {
            name: String::from_value(value.get("name").expect("checked"))?,
            kind: ExportKind::from_value(value.get("kind").expect("checked"))?,
            source_ids: Vec::<String>::from_value(value.get("source_ids").expect("checked"))?,
            bytes: read_hex_bytes(value.get("bytes").expect("checked"))?,
        })
    }
}

/// Detached export bundle verified before any output bytes are emitted (§33.5, BD-093).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportBundle {
    pub policy: ProductPolicy,
    pub as_of: ForestTime,
    pub members: Vec<ExportMember>,
    /// Optional raw `content_sha256` values keyed by `source_id` (detects raw T3 copies even if tagged `Facts`).
    pub raw_source_digests: BTreeMap<String, Sha256>,
}

/// Receipt emitted by [`verify_export`] when all G-DATA-LIC and FMT-NOTICE-1 checks pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportReceipt {
    pub corpus_id: String,
    pub as_of: ForestTime,
    pub notice_digest: Option<Sha256>,
    pub member_digests: Vec<(String, Sha256)>,
}

impl Canonical for ExportReceipt {
    fn to_value(&self) -> Value {
        let member_digests = Value::Array(
            self.member_digests
                .iter()
                .map(|(name, sha)| Value::Array(vec![name.to_value(), sha.to_value()]))
                .collect(),
        );
        obj([
            ("as_of", self.as_of.to_value()),
            ("corpus_id", self.corpus_id.to_value()),
            ("member_digests", member_digests),
            ("notice_digest", self.notice_digest.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["as_of", "corpus_id", "member_digests", "notice_digest"])?;
        let raw_members = value
            .get("member_digests")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "ExportReceipt.member_digests must be an array"))?;
        let mut member_digests = Vec::with_capacity(raw_members.len());
        for item in raw_members {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| Error::new(0, "ExportReceipt member_digests entry must be [name, sha]"))?;
            member_digests.push((String::from_value(&pair[0])?, Sha256::from_value(&pair[1])?));
        }
        Ok(Self {
            corpus_id: String::from_value(value.get("corpus_id").expect("checked"))?,
            as_of: ForestTime::from_value(value.get("as_of").expect("checked"))?,
            notice_digest: Option::<Sha256>::from_value(value.get("notice_digest").expect("checked"))?,
            member_digests,
        })
    }
}

/// True iff `entitlement` names `tenant` and is inclusively valid on UTC civil date `d`
/// (`from <= d` and `until` is `None` or `d <= until`).
pub fn entitlement_valid(entitlement: &Entitlement, tenant: &str, d: CivilDate) -> bool {
    entitlement.tenant == tenant && entitlement.is_valid_on(d)
}

/// Admit a single mirrored [`DataSourceRecord`] under `policy`, returning its singleton
/// [`LicenceSet`] or refusing `251` (`PublicCore` T4 ban) / `274` (missing/expired/out-of-scope
/// `TenantOverlay` entitlement).
pub fn admit(
    rec: &DataSourceRecord,
    policy: &ProductPolicy,
    ents: &[Entitlement],
    on: CivilDate,
) -> Result<LicenceSet, Refusal> {
    admit_with_change_note(rec, policy, ents, on, None)
}

/// Variant of [`admit`] attaching an explicit `change_note` for a T2 open-attribution record.
pub fn admit_with_change_note(
    rec: &DataSourceRecord,
    policy: &ProductPolicy,
    ents: &[Entitlement],
    on: CivilDate,
    change_note: Option<String>,
) -> Result<LicenceSet, Refusal> {
    rec.validate()?;
    policy.validate()?;
    let sid_seg = locator_segment(&rec.source_id);
    let mut lineage = BTreeSet::new();
    for p in &rec.products {
        lineage.extend(p.lineage.iter().cloned());
    }
    let lineage: Vec<String> = lineage.into_iter().collect();

    let ob = match &rec.licence {
        LicenceTier::T1PublicDomain => SourceObligation {
            terms_sha256: rec.terms_sha256,
            terms_version: rec.vintage_tag.clone(),
            tier: LicenceTierKey::T1,
            uses: AllowedUse::ALL.into_iter().collect(),
            isolation: None,
            notice: None,
            entitlement: None,
            lineage,
        },
        LicenceTier::T2OpenAttribution {
            licence_id,
            required_notice,
            ..
        } => SourceObligation {
            terms_sha256: rec.terms_sha256,
            terms_version: rec.vintage_tag.clone(),
            tier: LicenceTierKey::T2,
            uses: AllowedUse::ALL.into_iter().collect(),
            isolation: None,
            notice: Some(NoticeEntry {
                source_id: rec.source_id.clone(),
                licence_id: licence_id.clone(),
                text: required_notice.clone(),
                change_note,
            }),
            entitlement: None,
            lineage,
        },
        LicenceTier::T3IsolatedOrFactsOnly {
            boundary,
            max_verbatim_bytes,
        } => SourceObligation {
            terms_sha256: rec.terms_sha256,
            terms_version: rec.vintage_tag.clone(),
            tier: LicenceTierKey::T3,
            uses: [
                AllowedUse::Ingest,
                AllowedUse::Fit,
                AllowedUse::Derive,
                AllowedUse::PublicRelease,
            ]
            .into_iter()
            .collect(),
            isolation: Some((*boundary, *max_verbatim_bytes)),
            notice: None,
            entitlement: None,
            lineage,
        },
        LicenceTier::T4Banned { .. } => match policy {
            ProductPolicy::PublicCore => {
                return Err(refusal(
                    REF_251,
                    format!("data.licence.admit.t4_banned.{sid_seg}"),
                ));
            }
            ProductPolicy::TenantOverlay { tenant } => {
                let matched = ents
                    .iter()
                    .find(|e| entitlement_valid(e, tenant, on) && e.uses.contains(&AllowedUse::Ingest))
                    .ok_or_else(|| {
                        refusal(
                            REF_274,
                            format!("data.licence.admit.entitlement.{sid_seg}"),
                        )
                    })?;
                let uses: BTreeSet<AllowedUse> = matched
                    .uses
                    .iter()
                    .copied()
                    .filter(|u| !matches!(u, AllowedUse::PublicRelease | AllowedUse::RawRedistribute))
                    .collect();
                SourceObligation {
                    terms_sha256: rec.terms_sha256,
                    terms_version: rec.vintage_tag.clone(),
                    tier: LicenceTierKey::T4,
                    uses,
                    isolation: None,
                    notice: None,
                    entitlement: Some(entitlement_digest(&matched.contract_sha256)),
                    lineage,
                }
            }
        },
    };

    let mut tiers = BTreeSet::new();
    tiers.insert(ob.tier);
    let mut sources = BTreeMap::new();
    sources.insert(rec.source_id.clone(), ob);
    Ok(LicenceSet { tiers, sources })
}

/// Join two [`LicenceSet`] values, refusing `FFOREST-REF-276` (exit 7, naming `source_id`)
/// when the same source appears with conflicting immutable obligations (B3D-WP-03-61, -66).
pub fn join_sets(a: &LicenceSet, b: &LicenceSet) -> Result<LicenceSet, Refusal> {
    a.join(b).map_err(|err| {
        let code = err.code();
        let super::LicenceJoinError::ConflictingObligation { source_id } = err;
        refusal(
            code,
            format!(
                "data.licence.join_conflict.{}",
                locator_segment(&source_id)
            ),
        )
    })
}

/// Join `(LicenceSet, Label, synthetic)` across derivation inputs.
///
/// `synthetic` is monotone logical OR (`true` is unremovable; no API clears it).
pub fn join_manifest_provenance(
    inputs: &[(&LicenceSet, &Label, bool)],
) -> Result<(LicenceSet, Label, bool), Refusal> {
    let mut acc_lic = LicenceSet::empty();
    let mut acc_label = Label::public();
    let mut acc_synth = false;
    for (lic, label, synth) in inputs {
        acc_lic = join_sets(&acc_lic, lic)?;
        acc_label = acc_label.join(label).map_err(|err| {
            let code = err.code();
            let super::LicenceJoinError::ConflictingObligation { source_id } = err;
            refusal(
                code,
                format!(
                    "data.licence.label_join_conflict.{}",
                    locator_segment(&source_id)
                ),
            )
        })?;
        acc_synth |= *synth;
    }
    Ok((acc_lic, acc_label, acc_synth))
}

/// Check whether `use_kind` is admitted across `set.sources` under `policy` on UTC date `on`.
///
/// **Never reads `set.tiers`**: every decision inspects per-source obligations in `set.sources`.
pub fn check_use(
    set: &LicenceSet,
    policy: &ProductPolicy,
    ents: &[Entitlement],
    on: CivilDate,
    use_kind: AllowedUse,
) -> Result<(), Refusal> {
    policy.validate()?;
    for (source_id, ob) in &set.sources {
        let sid_seg = locator_segment(source_id);
        if ob.tier == LicenceTierKey::T4 || ob.entitlement.is_some() {
            match policy {
                ProductPolicy::PublicCore => {
                    return Err(refusal(
                        REF_251,
                        format!("data.licence.public_core_banned.{sid_seg}"),
                    ));
                }
                ProductPolicy::TenantOverlay { tenant } => {
                    if matches!(use_kind, AllowedUse::PublicRelease | AllowedUse::RawRedistribute) {
                        return Err(refusal(
                            REF_274,
                            format!("data.licence.overlay_no_public_release.{sid_seg}"),
                        ));
                    }
                    let ok = ob.uses.contains(&use_kind)
                        && ents.iter().any(|e| {
                            entitlement_valid(e, tenant, on)
                                && e.uses.contains(&use_kind)
                                && ob
                                    .entitlement
                                    .is_none_or(|tag| entitlement_digest(&e.contract_sha256) == tag)
                        });
                    if !ok {
                        return Err(refusal(
                            REF_274,
                            format!("data.licence.entitlement_scope.{sid_seg}"),
                        ));
                    }
                }
            }
            continue;
        }
        if ob.tier == LicenceTierKey::T3 || ob.isolation.is_some() {
            if use_kind == AllowedUse::RawRedistribute || !ob.uses.contains(&use_kind) {
                return Err(refusal(
                    REF_264,
                    format!("data.licence.t3_boundary.{sid_seg}"),
                ));
            }
            continue;
        }
        if !ob.uses.contains(&use_kind) {
            return Err(refusal(
                REF_251,
                format!("data.licence.use_forbidden.{sid_seg}"),
            ));
        }
    }
    Ok(())
}

/// Detached export verifier usable from both `fforest-ingest` and `main` (without linking ingest).
///
/// Checks `manifest.licences.sources` (never `tiers`), verifies every `DataSourceRecord` is
/// represented with matching `terms_sha256`, checks tenant entitlements against the UTC civil date
/// of `export.as_of`, enforces T2 FMT-NOTICE-1 completeness (`253`), and blocks T3 raw bytes (`264`).
/// Does NOT read custody bytes (verbatim scanning is [`verbatim_scan`], run under `fforest-mirror`).
pub fn verify_export(
    manifest: &ValidationCorpusManifest,
    export: &ExportBundle,
    notice: Option<&NoticeBundle>,
    notice_txt: Option<&[u8]>,
    ents: &[Entitlement],
) -> Result<ExportReceipt, Refusal> {
    manifest.validate()?;
    export.policy.validate()?;

    let mut t3_raw_digests: BTreeMap<String, Sha256> = export.raw_source_digests.clone();
    for src in &manifest.sources {
        let Some(ob) = manifest.licences.sources.get(&src.source_id) else {
            return Err(refusal(
                REF_253,
                format!(
                    "data.licence.missing_obligation.{}",
                    locator_segment(&src.source_id)
                ),
            ));
        };
        if ob.terms_sha256 != src.terms_sha256 {
            return Err(refusal(
                REF_253,
                format!(
                    "data.licence.stale_terms.{}",
                    locator_segment(&src.source_id)
                ),
            ));
        }
        if src.licence.key() == LicenceTierKey::T3 || ob.tier == LicenceTierKey::T3 {
            t3_raw_digests
                .entry(src.source_id.clone())
                .or_insert(src.content_sha256);
        }
    }

    let (on, _) = export.as_of.to_civil();
    let required_use = match &export.policy {
        ProductPolicy::PublicCore => AllowedUse::PublicRelease,
        ProductPolicy::TenantOverlay { .. } => AllowedUse::Derive,
    };
    check_use(&manifest.licences, &export.policy, ents, on, required_use)?;
    check_notice(manifest, notice, notice_txt)?;

    let mut member_digests = Vec::with_capacity(export.members.len());
    for member in &export.members {
        let digest = sha256(&member.bytes);
        let applicable: Vec<&str> = if member.source_ids.is_empty() {
            manifest.licences.sources.keys().map(String::as_str).collect()
        } else {
            member.source_ids.iter().map(String::as_str).collect()
        };
        for sid in applicable {
            let Some(ob) = manifest.licences.sources.get(sid) else {
                return Err(refusal(
                    REF_253,
                    format!(
                        "data.licence.unknown_member_source.{}",
                        locator_segment(sid)
                    ),
                ));
            };
            let is_t3 = ob.tier == LicenceTierKey::T3 || ob.isolation.is_some();
            if is_t3 {
                if member.kind == ExportKind::RawBytes {
                    return Err(refusal(
                        REF_264,
                        format!(
                            "data.licence.t3_raw_export.{}",
                            locator_segment(&member.name)
                        ),
                    ));
                }
                if t3_raw_digests.get(sid) == Some(&digest) {
                    return Err(refusal(
                        REF_264,
                        format!(
                            "data.licence.t3_raw_digest.{}",
                            locator_segment(&member.name)
                        ),
                    ));
                }
            }
            if member.kind == ExportKind::RawBytes
                && (ob.tier == LicenceTierKey::T4 || ob.entitlement.is_some())
            {
                let code = match &export.policy {
                    ProductPolicy::PublicCore => REF_251,
                    ProductPolicy::TenantOverlay { .. } => REF_274,
                };
                return Err(refusal(
                    code,
                    format!("data.licence.raw_export.{}", locator_segment(&member.name)),
                ));
            }
        }
        member_digests.push((member.name.clone(), digest));
    }

    Ok(ExportReceipt {
        corpus_id: manifest.corpus_id.clone(),
        as_of: export.as_of,
        notice_digest: manifest.notice_bundle_sha256,
        member_digests,
    })
}

/// Rolling-hash + exact byte-compare verbatim substring scanner for T3 custody texts (B3D-WP-03-60).
///
/// Refuses `FFOREST-REF-264` (exit 7) if UTF-8 `member_bytes` shares any contiguous byte run
/// strictly longer than `max_verbatim_bytes` (`max_verbatim_bytes + 1` bytes) with UTF-8
/// `custody_text`. Non-UTF-8 inputs are skipped (not text). Never emits false positives because
/// every rolling-hash hit is confirmed by exact slice equality.
pub fn verbatim_scan(
    member_bytes: &[u8],
    custody_text: &[u8],
    max_verbatim_bytes: usize,
) -> Result<(), Refusal> {
    if std::str::from_utf8(member_bytes).is_err() || std::str::from_utf8(custody_text).is_err() {
        return Ok(());
    }
    let Some(window) = max_verbatim_bytes.checked_add(1) else {
        return Ok(());
    };
    if window == 0 || member_bytes.len() < window || custody_text.len() < window {
        return Ok(());
    }

    const BASE: u64 = 911_382_323;
    let mut high_pow = 1u64;
    for _ in 1..window {
        high_pow = high_pow.wrapping_mul(BASE);
    }

    let mut index: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
    let mut h = 0u64;
    for &b in &custody_text[..window] {
        h = h.wrapping_mul(BASE).wrapping_add(u64::from(b).wrapping_add(1));
    }
    index.entry(h).or_default().push(0);
    for i in 1..=custody_text.len() - window {
        let out_b = u64::from(custody_text[i - 1]).wrapping_add(1);
        let in_b = u64::from(custody_text[i + window - 1]).wrapping_add(1);
        h = h
            .wrapping_sub(out_b.wrapping_mul(high_pow))
            .wrapping_mul(BASE)
            .wrapping_add(in_b);
        index.entry(h).or_default().push(i);
    }

    let mut mh = 0u64;
    for &b in &member_bytes[..window] {
        mh = mh.wrapping_mul(BASE).wrapping_add(u64::from(b).wrapping_add(1));
    }
    if let Some(positions) = index.get(&mh)
        && positions
            .iter()
            .any(|&pos| custody_text[pos..pos + window] == member_bytes[..window])
    {
        return Err(refusal(
            REF_264,
            "data.licence.verbatim_over_cap.offset_0".to_owned(),
        ));
    }
    for i in 1..=member_bytes.len() - window {
        let out_b = u64::from(member_bytes[i - 1]).wrapping_add(1);
        let in_b = u64::from(member_bytes[i + window - 1]).wrapping_add(1);
        mh = mh
            .wrapping_sub(out_b.wrapping_mul(high_pow))
            .wrapping_mul(BASE)
            .wrapping_add(in_b);
        if let Some(positions) = index.get(&mh)
            && positions
                .iter()
                .any(|&pos| custody_text[pos..pos + window] == member_bytes[i..i + window])
        {
            return Err(refusal(
                REF_264,
                format!("data.licence.verbatim_over_cap.offset_{i}"),
            ));
        }
    }
    Ok(())
}

/// Enforce Appendix E.1 binding tier rules across `registries/sources.toml` rows:
/// 1. Each unversioned `key` appears once (one `source_id`, one `LicenceTier`).
/// 2. Status `'B'` implies `T4Banned`.
/// 3. Status `'U'` implies `T3IsolatedOrFactsOnly { boundary: FactsOnlyNoRawExport, .. }`.
/// 4. Host name (e.g. `.gov`) never upgrades a `'U'` or `'B'` row to `T1PublicDomain`.
///
/// Refuses `FFOREST-REF-218` (exit 8) on any violation.
pub fn check_source_rows(
    rows: &[SourceRow],
    status: &BTreeMap<String, char>,
) -> Result<(), Refusal> {
    let mut seen = BTreeSet::new();
    for row in rows {
        row.validate()?;
        let seg = locator_segment(&row.key);
        if !seen.insert(row.key.as_str()) {
            return Err(refusal(REF_218, format!("data.sources.duplicate_key.{seg}")));
        }
        match status.get(&row.key).copied() {
            Some('B') => {
                if !matches!(row.licence, LicenceTier::T4Banned { .. }) {
                    return Err(refusal(
                        REF_218,
                        format!("data.sources.status_b_requires_t4.{seg}"),
                    ));
                }
            }
            Some('U') => {
                if !matches!(
                    row.licence,
                    LicenceTier::T3IsolatedOrFactsOnly {
                        boundary: IsolationBoundary::FactsOnlyNoRawExport,
                        ..
                    }
                ) {
                    return Err(refusal(
                        REF_218,
                        format!("data.sources.status_u_requires_t3_facts.{seg}"),
                    ));
                }
            }
            Some('A' | 'V') | None => {}
            Some(_) => {
                return Err(refusal(
                    REF_218,
                    format!("data.sources.unknown_status.{seg}"),
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_contract::MvcTier;
    use crate::time::{RecordTime, TimeEvidence, TimeSource};

    fn t1_record(id: &str, fill: u8) -> DataSourceRecord {
        DataSourceRecord {
            source_id: id.into(),
            canonical_url: "https://example.gov/data".into(),
            retrieved: RecordTime {
                lo: ForestTime::from_micros(1_700_000_000_000_000),
                hi: ForestTime::from_micros(1_700_000_000_000_000),
                evidence: TimeEvidence {
                    source: TimeSource::HostClock,
                    receipt: None,
                },
            },
            content_sha256: Sha256([fill; 32]),
            terms_url: "https://example.gov/terms".into(),
            terms_sha256: Sha256([fill.wrapping_add(1); 32]),
            vintage_tag: "2026".into(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T1PublicDomain,
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fx.t1.v1".into(),
        }
    }

    #[test]
    fn clean_lower_tier() {
        let on = CivilDate::new(2026, 3, 15).unwrap();
        let rec = t1_record("fx.t1.clean.2026", 0x11);
        let s0 = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap();
        let l0 = Label::public();
        let (s1, l1, syn1) = join_manifest_provenance(&[(&s0, &l0, false)]).unwrap();
        let (s2, l2, syn2) = join_manifest_provenance(&[(&s1, &l1, syn1)]).unwrap();
        let (s3, l3, syn3) = join_manifest_provenance(&[(&s2, &l2, syn2)]).unwrap();
        assert_eq!(s3, s0);
        assert_eq!(l3, l0);
        assert!(!syn3);
        check_use(&s3, &ProductPolicy::PublicCore, &[], on, AllowedUse::PublicRelease).unwrap();
        check_use(&s3, &ProductPolicy::PublicCore, &[], on, AllowedUse::RawRedistribute).unwrap();
    }

    #[test]
    fn tiers_never_decide_export() {
        let on = CivilDate::new(2026, 3, 15).unwrap();
        let mut rec = t1_record("fx.t3.hidden.2026", 0x33);
        rec.licence = LicenceTier::T3IsolatedOrFactsOnly {
            boundary: IsolationBoundary::FactsOnlyNoRawExport,
            max_verbatim_bytes: 280,
        };
        let mut set = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap();
        // Hand-edit `tiers` down to `{T1}` while keeping the T3 obligation in `sources`.
        set.tiers = [LicenceTierKey::T1].into_iter().collect();
        let err = check_use(
            &set,
            &ProductPolicy::PublicCore,
            &[],
            on,
            AllowedUse::RawRedistribute,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_264);
        assert_eq!(err.exit().0, 7);

        // Same test for a T4 obligation disguised with `tiers = {T1}`.
        let mut t4 = set.clone();
        t4.sources.get_mut("fx.t3.hidden.2026").unwrap().tier = LicenceTierKey::T4;
        let err4 = check_use(
            &t4,
            &ProductPolicy::PublicCore,
            &[],
            on,
            AllowedUse::PublicRelease,
        )
        .unwrap_err();
        assert_eq!(err4.code(), REF_251);
        assert_eq!(err4.exit().0, 7);
    }

    #[test]
    fn detached_export_verify() {
        let on = CivilDate::new(2026, 3, 15).unwrap();
        let as_of = ForestTime::from_civil(on, 0).unwrap();
        let raw_pdf = b"%PDF-1.7 synthetic T3 document bytes".to_vec();
        let mut rec = t1_record("fx.t3facts.c.2026", 0x44);
        rec.content_sha256 = sha256(&raw_pdf);
        rec.licence = LicenceTier::T3IsolatedOrFactsOnly {
            boundary: IsolationBoundary::FactsOnlyNoRawExport,
            max_verbatim_bytes: 280,
        };
        let set = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap();
        let manifest = ValidationCorpusManifest {
            corpus_id: "fx-corpus".into(),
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
        let facts_bundle = ExportBundle {
            policy: ProductPolicy::PublicCore,
            as_of,
            members: vec![ExportMember {
                name: "summary.json".into(),
                kind: ExportKind::Facts,
                source_ids: vec!["fx.t3facts.c.2026".into()],
                bytes: br#"{"mean":42}"#.to_vec(),
            }],
            raw_source_digests: BTreeMap::new(),
        };
        let receipt = verify_export(&manifest, &facts_bundle, None, None, &[]).unwrap();
        assert_eq!(receipt.member_digests.len(), 1);

        // Disguising exact raw T3 bytes as `Facts` still refuses 264.
        let disguised = ExportBundle {
            policy: ProductPolicy::PublicCore,
            as_of,
            members: vec![ExportMember {
                name: "leak.bin".into(),
                kind: ExportKind::Facts,
                source_ids: vec!["fx.t3facts.c.2026".into()],
                bytes: raw_pdf,
            }],
            raw_source_digests: BTreeMap::new(),
        };
        let err = verify_export(&manifest, &disguised, None, None, &[]).unwrap_err();
        assert_eq!(err.code(), REF_264);
        assert_eq!(err.exit().0, 7);
    }
}
