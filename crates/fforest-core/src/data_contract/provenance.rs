//! Pure S0 data-lane provenance fold (`BD-108`, §33.4, §29.6, FMT-ENV-1, B3D-WP-03-62).
//!
//! Folds admitted input ancestry into [`DataLaneProvenance`] deterministically:
//! - `synthetic`: monotone logical OR (never cleared);
//! - `mvc_tier`: highest MVC tier present via explicit rank (`Mvc0Wedge < Mvc1DualRegion < Mvc2PrivateMetrology`);
//! - `license_ceiling`: max `LicenceTierKey` across `sources` (display only; `LicenceSet` remains the export proof);
//! - `confidentiality_join`: §28.11 monotone `Label::join`;
//! - `notice_digest`: SHA-256 of the P-8 canonical JSON of the verified merged `NoticeBundle` whenever
//!   any T2 obligation is present (even in a T2+T3 join), else `None`; missing/stale T2 notice refuses `253`;
//! - `coverage_gaps`: sorted unique authorized `Digest32` gap-mask roots (restricted masks withheld without
//!   exposing their digests).

use std::collections::BTreeSet;

use crate::authz::{Label, LabelTier};
use crate::ids::{Digest32, FundId, NdaId, Sha256, TenantId, WallId};
use crate::refusal::{REF_253, REF_276, Refusal};
use crate::sha256::sha256;

use super::licence_check::{join_sets, locator_segment};
use super::notice_bundle::{notice_digest, render_notice_txt};
use super::{DataLaneProvenance, LicenceSet, LicenceTierKey, MvcTier, NoticeBundle, NoticeLine};

/// Explicit numeric rank for [`MvcTier`] (`Mvc0Wedge < Mvc1DualRegion < Mvc2PrivateMetrology`).
pub const fn mvc_tier_rank(tier: MvcTier) -> u8 {
    match tier {
        MvcTier::Mvc0Wedge => 0,
        MvcTier::Mvc1DualRegion => 1,
        MvcTier::Mvc2PrivateMetrology => 2,
    }
}

/// Caller clearance evaluated against a gap mask's §28.11 [`Label`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CallerClearance {
    pub max_tier: LabelTier,
    pub tenants: BTreeSet<TenantId>,
    pub funds: BTreeSet<FundId>,
    pub walls: BTreeSet<WallId>,
    pub ndas: BTreeSet<NdaId>,
}

impl CallerClearance {
    /// Bottom public-only clearance (`LabelTier::Public`, empty compartment sets).
    pub fn public() -> Self {
        Self::default()
    }

    /// True iff this caller may observe an artifact bearing `label`.
    pub fn permits(&self, label: &Label) -> bool {
        label.tier <= self.max_tier
            && label.tenants.is_subset(&self.tenants)
            && label.funds.is_subset(&self.funds)
            && label.walls.is_subset(&self.walls)
            && label.ndas.is_subset(&self.ndas)
    }
}

/// Coverage gap mask root tagged with its §28.11 confidentiality label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GapMaskRef {
    pub digest: Digest32,
    pub label: Label,
}

/// One admitted input passed to [`fold`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmittedInput {
    pub synthetic: bool,
    pub mvc_tier: Option<MvcTier>,
    pub licences: LicenceSet,
    pub confidentiality: Label,
    /// Verified FMT-NOTICE-1 bundle backing any T2 obligation in `licences`.
    pub notice_bundle: Option<NoticeBundle>,
    /// Optional pinned SHA-256 of `notice_bundle`'s P-8 JSON; verified when supplied.
    pub notice_digest: Option<Sha256>,
    pub coverage_gaps: Vec<GapMaskRef>,
}

/// True iff folded provenance may represent a decision-grade run (`false` for empty or synthetic inputs).
pub fn is_decision_grade(provenance: &DataLaneProvenance, has_inputs: bool) -> bool {
    has_inputs && !provenance.synthetic && provenance.mvc_tier.is_some()
}

/// Fold admitted input ancestry into [`DataLaneProvenance`] under `clearance` (`BD-108`).
///
/// - Empty `inputs` returns `DataLaneProvenance::empty()` (`mvc_tier: None`, `license_ceiling: None`,
///   `notice_digest: None`, `coverage_gaps: []`, `decision_grade = false`).
/// - Conflicting `SourceObligation` joins refuse `FFOREST-REF-276` (exit 7).
/// - Any T2 obligation lacking a verified matching `NoticeLine` (including in a T2+T3 join), or any
///   supplied `notice_digest` disagreeing with `notice_digest(bundle)`, refuses `FFOREST-REF-253` (exit 7).
/// - Any `GapMaskRef` failing `clearance.permits(&gap.label)` is withheld and its digest never emitted.
pub fn fold(
    inputs: &[AdmittedInput],
    clearance: &CallerClearance,
) -> Result<DataLaneProvenance, Refusal> {
    if inputs.is_empty() {
        return Ok(DataLaneProvenance::empty());
    }

    let mut synthetic = false;
    let mut mvc_tier: Option<MvcTier> = None;
    let mut joined_lic = LicenceSet::empty();
    let mut confidentiality_join = Label::public();
    let mut notice_lines: BTreeSet<NoticeLine> = BTreeSet::new();
    let mut gaps: BTreeSet<Digest32> = BTreeSet::new();

    for input in inputs {
        synthetic |= input.synthetic;
        if let Some(t) = input.mvc_tier {
            mvc_tier = Some(match mvc_tier {
                None => t,
                Some(cur) if mvc_tier_rank(t) > mvc_tier_rank(cur) => t,
                Some(cur) => cur,
            });
        }
        joined_lic = join_sets(&joined_lic, &input.licences)?;
        confidentiality_join = confidentiality_join
            .join(&input.confidentiality)
            .map_err(|err| {
                let super::LicenceJoinError::ConflictingObligation { source_id } = err;
                Refusal::at(
                    REF_276,
                    format!(
                        "data.provenance.label_join_conflict.{}",
                        locator_segment(&source_id)
                    ),
                )
                .expect("owned refusal 276")
            })?;

        if let Some(bundle) = &input.notice_bundle {
            bundle.validate().map_err(|_| {
                Refusal::at(REF_253, "data.provenance.invalid_notice_bundle")
                    .expect("owned refusal 253")
            })?;
            let actual = notice_digest(bundle)?;
            if let Some(expected) = input.notice_digest
                && actual != expected
            {
                return Err(
                    Refusal::at(REF_253, "data.provenance.stale_notice_digest")
                        .expect("owned refusal 253"),
                );
            }
            notice_lines.extend(bundle.entries.iter().cloned());
        } else if input.notice_digest.is_some()
            && input
                .licences
                .sources
                .values()
                .any(|ob| ob.tier == LicenceTierKey::T2)
        {
            return Err(
                Refusal::at(REF_253, "data.provenance.missing_notice_bundle")
                    .expect("owned refusal 253"),
            );
        }

        for gap in &input.coverage_gaps {
            if clearance.permits(&gap.label) {
                gaps.insert(gap.digest);
            }
        }
    }

    // Carry the joined licence obligations inside confidentiality_join.licences as well so callers
    // holding the folded provenance retain every T2/T3 obligation (display ceiling never substitutes).
    confidentiality_join.licences = join_sets(&confidentiality_join.licences, &joined_lic)?;

    let license_ceiling = joined_lic.sources.values().map(|ob| ob.tier).max();

    let t2_sources: Vec<(&String, &super::SourceObligation)> = joined_lic
        .sources
        .iter()
        .filter(|(_, ob)| ob.tier == LicenceTierKey::T2)
        .collect();

    let folded_notice_digest = if t2_sources.is_empty() {
        None
    } else {
        for (sid, ob) in &t2_sources {
            let matched = notice_lines.iter().any(|line| {
                line.entry.source_id == **sid
                    && line.terms_sha256 == ob.terms_sha256
                    && ob.notice.as_ref().is_none_or(|exp| &line.entry == exp)
            });
            if !matched {
                return Err(Refusal::at(
                    REF_253,
                    format!(
                        "data.provenance.missing_t2_notice.{}",
                        locator_segment(sid)
                    ),
                )
                .expect("owned refusal 253"));
            }
        }
        let entries: Vec<NoticeLine> = notice_lines.into_iter().collect();
        let txt = render_notice_txt(&entries);
        let merged = NoticeBundle {
            entries,
            notice_txt: sha256(&txt),
        };
        Some(notice_digest(&merged)?)
    };

    Ok(DataLaneProvenance {
        synthetic,
        mvc_tier,
        license_ceiling,
        confidentiality_join,
        notice_digest: folded_notice_digest,
        coverage_gaps: gaps.into_iter().collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_contract::licence_check::admit;
    use crate::data_contract::notice_bundle::{TermsEntry, TermsIndex, build_notice};
    use crate::data_contract::{
        DataSourceRecord, IsolationBoundary, LicenceTier, ProductPolicy, encode,
    };
    use crate::ids::{Principal, ReleaseId, RoleId, SourceId, WitnessDigest};
    use crate::lift::philox::philox4x32_10;
    use crate::snapshot::Snapshot;
    use crate::time::{CivilDate, ForestTime, RecordTime, TimeEvidence, TimeSource, VintageRef};

    const PROP_SEED: u64 = 0x5eed_0108_a110_0001;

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

    fn t2_input() -> (AdmittedInput, NoticeBundle, Vec<u8>) {
        let on = CivilDate::new(2026, 4, 1).unwrap();
        let rec = DataSourceRecord {
            source_id: "fx.t2open.a.2026".into(),
            canonical_url: "https://example.org/a".into(),
            retrieved: stamp(),
            content_sha256: Sha256([0x11; 32]),
            terms_url: "https://creativecommons.org/licenses/by/4.0/".into(),
            terms_sha256: Sha256([0xaa; 32]),
            vintage_tag: "2026".into(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T2OpenAttribution {
                licence_id: "CC-BY-4.0".into(),
                required_notice: "Synthetic T2 Dataset A.".into(),
                change_note_required: false,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fx.a.v1".into(),
        };
        let lic = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap();
        let mut terms = TermsIndex::new();
        terms.insert(
            "fx.t2open.a.2026",
            TermsEntry {
                licence_url: rec.terms_url.clone(),
                terms_sha256: Some(rec.terms_sha256),
                change_note_required: false,
            },
        );
        let (bundle, txt) = build_notice(&lic, &terms).unwrap();
        let d = notice_digest(&bundle).unwrap();
        let input = AdmittedInput {
            synthetic: false,
            mvc_tier: Some(MvcTier::Mvc0Wedge),
            licences: lic,
            confidentiality: Label::public(),
            notice_bundle: Some(bundle.clone()),
            notice_digest: Some(d),
            coverage_gaps: vec![GapMaskRef {
                digest: Digest32([0x22; 32]),
                label: Label::public(),
            }],
        };
        (input, bundle, txt)
    }

    fn t3_input() -> AdmittedInput {
        let on = CivilDate::new(2026, 4, 1).unwrap();
        let rec = DataSourceRecord {
            source_id: "fx.t3facts.b.2026".into(),
            canonical_url: "https://example.org/b".into(),
            retrieved: stamp(),
            content_sha256: Sha256([0x33; 32]),
            terms_url: "https://example.org/b/terms".into(),
            terms_sha256: Sha256([0xbb; 32]),
            vintage_tag: "2026".into(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 280,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc1DualRegion,
            dialect_id: "fx.b.v1".into(),
        };
        let lic = admit(&rec, &ProductPolicy::PublicCore, &[], on).unwrap();
        let mut restricted_label = Label::public();
        restricted_label.tier = LabelTier::Internal;
        restricted_label.tenants.insert(TenantId("tenant-secret".into()));
        AdmittedInput {
            synthetic: false,
            mvc_tier: Some(MvcTier::Mvc1DualRegion),
            licences: lic,
            confidentiality: Label::public(),
            notice_bundle: None,
            notice_digest: None,
            coverage_gaps: vec![
                GapMaskRef {
                    digest: Digest32([0x11; 32]),
                    label: Label::public(),
                },
                GapMaskRef {
                    digest: Digest32([0xee; 32]),
                    label: restricted_label,
                },
            ],
        }
    }

    #[test]
    fn fold_synthetic_or() {
        let (mut a, _, _) = t2_input();
        let b = t3_input();
        assert!(!fold(&[a.clone(), b.clone()], &CallerClearance::public()).unwrap().synthetic);
        a.synthetic = true;
        let out = fold(&[a, b], &CallerClearance::public()).unwrap();
        assert!(out.synthetic);
        assert!(!is_decision_grade(&out, true));
    }

    #[test]
    fn fold_highest_tier() {
        let (a, _, _) = t2_input();
        let mut b = t3_input();
        assert_eq!(
            fold(&[a.clone(), b.clone()], &CallerClearance::public())
                .unwrap()
                .mvc_tier,
            Some(MvcTier::Mvc1DualRegion)
        );
        b.mvc_tier = Some(MvcTier::Mvc2PrivateMetrology);
        assert_eq!(
            fold(&[a, b], &CallerClearance::public()).unwrap().mvc_tier,
            Some(MvcTier::Mvc2PrivateMetrology)
        );
    }

    #[test]
    fn fold_max_licence_display() {
        let (a, _, _) = t2_input();
        let b = t3_input();
        let out = fold(&[a, b], &CallerClearance::public()).unwrap();
        assert_eq!(out.license_ceiling, Some(LicenceTierKey::T3));
        assert!(out.confidentiality_join.licences.sources.contains_key("fx.t2open.a.2026"));
        assert!(out.confidentiality_join.licences.sources.contains_key("fx.t3facts.b.2026"));
    }

    #[test]
    fn fold_label_join() {
        let (mut a, _, _) = t2_input();
        let mut b = t3_input();
        a.confidentiality.tier = LabelTier::Internal;
        b.confidentiality.tenants.insert(TenantId("t-a".into()));
        let out = fold(&[a, b], &CallerClearance::public()).unwrap();
        assert_eq!(out.confidentiality_join.tier, LabelTier::Internal);
        assert!(out.confidentiality_join.tenants.contains(&TenantId("t-a".into())));
    }

    #[test]
    fn fold_gaps_sorted_unique() {
        let (mut a, _, _) = t2_input();
        let b = t3_input();
        a.coverage_gaps.push(GapMaskRef {
            digest: Digest32([0x11; 32]),
            label: Label::public(),
        });
        let out = fold(&[a, b], &CallerClearance::public()).unwrap();
        assert_eq!(
            out.coverage_gaps,
            vec![Digest32([0x11; 32]), Digest32([0x22; 32])]
        );
    }

    #[test]
    fn fold_t2_t3_keeps_notice() {
        let (a, bundle, _) = t2_input();
        let b = t3_input();
        let out = fold(&[a, b], &CallerClearance::public()).unwrap();
        assert_eq!(out.notice_digest, Some(notice_digest(&bundle).unwrap()));
        assert_eq!(out.license_ceiling, Some(LicenceTierKey::T3));
        assert!(is_decision_grade(&out, true));
    }

    #[test]
    fn fold_t2_missing_notice_253() {
        let (mut a, _, _) = t2_input();
        a.notice_bundle = None;
        let b = t3_input();
        let err = fold(&[a, b], &CallerClearance::public()).unwrap_err();
        assert_eq!(err.code(), REF_253);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn fold_restricted_mask_withheld() {
        let (a, _, _) = t2_input();
        let b = t3_input();
        let restricted = Digest32([0xee; 32]);
        let pub_out = fold(&[a.clone(), b.clone()], &CallerClearance::public()).unwrap();
        assert!(!pub_out.coverage_gaps.contains(&restricted));
        let wire = String::from_utf8(encode(&pub_out).unwrap()).unwrap();
        assert!(!wire.contains(&restricted.to_string()));

        let mut cleared = CallerClearance::public();
        cleared.max_tier = LabelTier::Internal;
        cleared.tenants.insert(TenantId("tenant-secret".into()));
        let priv_out = fold(&[a, b], &cleared).unwrap();
        assert!(priv_out.coverage_gaps.contains(&restricted));
    }

    #[test]
    fn fold_empty_null_no_grade() {
        let out = fold(&[], &CallerClearance::public()).unwrap();
        assert_eq!(out, DataLaneProvenance::empty());
        assert!(!is_decision_grade(&out, false));
        assert!(out.mvc_tier.is_none());
        assert!(out.license_ceiling.is_none());
        assert!(out.notice_digest.is_none());
        assert!(out.coverage_gaps.is_empty());
    }

    #[test]
    fn fold_notice_digest_bundle_json() {
        let (a, bundle, txt) = t2_input();
        let out = fold(&[a], &CallerClearance::public()).unwrap();
        let json_sha = sha256(&encode(&bundle).unwrap());
        let txt_sha = sha256(&txt);
        assert_eq!(out.notice_digest, Some(json_sha));
        assert_ne!(out.notice_digest, Some(txt_sha));
    }

    #[test]
    fn fold_golden_bytes() {
        let (a, _, _) = t2_input();
        let b = t3_input();
        let out = fold(&[a, b], &CallerClearance::public()).unwrap();
        let actual = encode(&out).unwrap();
        let golden = include_bytes!("../../tests/golden/provenance_fold/t2_t3_withheld.json");
        assert_eq!(actual.as_slice(), golden.as_slice());
        // Declaration-order FMT-ENV-1 projection matches key order.
        let env = String::from_utf8(out.to_envelope_json().unwrap()).unwrap();
        assert!(env.starts_with(r#"{"synthetic":false,"mvc_tier":"Mvc1DualRegion","license_ceiling":"T3""#));
    }

    #[test]
    fn prop_fold_order_independent() {
        let (a, _, _) = t2_input();
        let b = t3_input();
        let mut c = t3_input();
        c.mvc_tier = Some(MvcTier::Mvc2PrivateMetrology);
        c.coverage_gaps = vec![GapMaskRef {
            digest: Digest32([0x05; 32]),
            label: Label::public(),
        }];
        let perms = [
            [&a, &b, &c],
            [&a, &c, &b],
            [&b, &a, &c],
            [&b, &c, &a],
            [&c, &a, &b],
            [&c, &b, &a],
        ];
        let base = encode(&fold(&[a.clone(), b.clone(), c.clone()], &CallerClearance::public()).unwrap()).unwrap();
        for p in perms {
            let owned: Vec<AdmittedInput> = p.into_iter().cloned().collect();
            let got = encode(&fold(&owned, &CallerClearance::public()).unwrap()).unwrap();
            assert_eq!(got, base);
        }
    }

    #[test]
    fn prop_fold_idempotent() {
        let (a, _, _) = t2_input();
        let b = t3_input();
        let once = fold(&[a.clone(), b.clone()], &CallerClearance::public()).unwrap();
        let twice = fold(&[a.clone(), b.clone(), a, b], &CallerClearance::public()).unwrap();
        assert_eq!(encode(&once).unwrap(), encode(&twice).unwrap());
    }

    #[test]
    fn prop_fold_monotone() {
        let key = [PROP_SEED as u32, (PROP_SEED >> 32) as u32];
        let (base_t2, _, _) = t2_input();
        let base_t3 = t3_input();
        for case in 0u64..1000 {
            let blk = philox4x32_10([case as u32, (case >> 32) as u32, 0, 0], key);
            let mut x = base_t2.clone();
            x.synthetic = (blk[0] & 1) == 1;
            let mut y = base_t3.clone();
            y.synthetic = (blk[1] & 1) == 1;
            y.coverage_gaps.push(GapMaskRef {
                digest: Digest32([(blk[2] & 0xff) as u8; 32]),
                label: Label::public(),
            });
            let fx = fold(std::slice::from_ref(&x), &CallerClearance::public()).unwrap();
            let fxy = fold(&[x, y], &CallerClearance::public()).unwrap();
            if fx.synthetic {
                assert!(fxy.synthetic);
            }
            if let Some(tx) = fx.mvc_tier {
                assert!(mvc_tier_rank(fxy.mvc_tier.unwrap()) >= mvc_tier_rank(tx));
            }
            assert!(fxy.license_ceiling >= fx.license_ceiling);
            for g in &fx.coverage_gaps {
                assert!(fxy.coverage_gaps.contains(g));
            }
        }
    }

    #[test]
    fn prop_snapshot_id_ignores_witness() {
        let key = [PROP_SEED as u32, (PROP_SEED >> 32) as u32];
        for case in 0u64..256 {
            let blk = philox4x32_10([case as u32, 7, 0, 0], key);
            let sha = Sha256([(blk[0] & 0xff) as u8; 32]);
            let tsha = Sha256([(blk[1] & 0xff) as u8; 32]);
            let snap = Snapshot::new(
                SourceId::new("tx.tfs.ttpt").unwrap(),
                VintageRef {
                    source: SourceId::new("tx.tfs.ttpt").unwrap(),
                    tag: "2026-01".to_owned(),
                },
                ReleaseId::new(format!("2026-r{case}")).unwrap(),
                stamp(),
                sha,
                ForestTime::from_micros(1_772_323_200_000_000),
                tsha,
                Principal::Human {
                    person: crate::ids::PersonId::new("op-mirror").unwrap(),
                    role: RoleId::new("fforest-mirror").unwrap(),
                },
            )
            .unwrap();
            let id_unwitnessed = snap.id();
            let witnessed = snap.with_witness(WitnessDigest(Digest32([(blk[2] & 0xff) as u8; 32])));
            assert_eq!(witnessed.id(), id_unwitnessed);
        }
    }
}
