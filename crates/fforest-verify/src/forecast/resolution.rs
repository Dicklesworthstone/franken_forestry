//! §10.3 ADR-FCST-03 `Resolution` (`FMT-RESOLVE-1`) codec and pure snapshot selection
//! (`ResolutionKind`, `Resolution`, `SnapshotView`, `resolution_id`, `encode_resolution`,
//! `decode_resolution`, `order_release`, `scoring_choice`, `void_for_status`; BD-281,
//! B3D-WP-08-43/-44/-45).
//!
//! Pure K4 kernel: zero I/O, zero ledger reads, zero clocks.

use crate::scores::{AuctionStatus, StatusSet};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant};
use fforest_core::data_contract::OutcomeVintageRule;
use fforest_core::ids::{ClaimId, Digest32, QuestionId, ReleaseId, RoleId, Sha256, SnapshotId, SourceId, VerbId};
use fforest_core::refusal::{REF_218, REF_258, Refusal};
use fforest_core::time::{MICROS_PER_DAY, TimeBounds};
use std::collections::BTreeSet;

/// BLAKE3 derive_key context for `FMT-RESOLVE-1` (B3D-WP-08-44).
pub const FORMAT_RESOLVE: &str = "FMT-RESOLVE-1";

/// §10.6 resolution classification.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ResolutionKind {
    First,
    Restated(u32),
    Void,
}

impl Canonical for ResolutionKind {
    fn to_value(&self) -> Value {
        match *self {
            Self::First => Value::str("First"),
            Self::Restated(k) => variant("Restated", k.to_value()),
            Self::Void => Value::str("Void"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if let Some(s) = value.as_str() {
            return match s {
                "First" => Ok(Self::First),
                "Void" => Ok(Self::Void),
                _ => Err(CanonicalError::new(0, "unknown ResolutionKind unit variant")),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid ResolutionKind"))?;
        match fields[0].0.as_str() {
            "Restated" => {
                let k = u32::from_value(&fields[0].1)?;
                if k == 0 {
                    return Err(CanonicalError::new(
                        0,
                        "ResolutionKind::Restated(k) requires k >= 1",
                    ));
                }
                Ok(Self::Restated(k))
            }
            _ => Err(CanonicalError::new(0, "unknown ResolutionKind variant")),
        }
    }
}

/// §10.6 `FMT-RESOLVE-1` resolution record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Resolution {
    pub question: QuestionId,
    pub snapshot: SnapshotId,
    pub outcome: ClaimId,
    /// `Some` only for an `AwardPriced` auction price claim.
    pub conditional: Option<ClaimId>,
    pub kind: ResolutionKind,
}

impl Canonical for Resolution {
    fn to_value(&self) -> Value {
        obj([
            ("conditional", self.conditional.to_value()),
            ("kind", self.kind.to_value()),
            ("outcome", self.outcome.to_value()),
            ("question", self.question.to_value()),
            ("snapshot", self.snapshot.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["conditional", "kind", "outcome", "question", "snapshot"],
        )?;
        Ok(Self {
            question: QuestionId::from_value(value.get("question").expect("checked"))?,
            snapshot: SnapshotId::from_value(value.get("snapshot").expect("checked"))?,
            outcome: ClaimId::from_value(value.get("outcome").expect("checked"))?,
            conditional: Option::<ClaimId>::from_value(value.get("conditional").expect("checked"))?,
            kind: ResolutionKind::from_value(value.get("kind").expect("checked"))?,
        })
    }
}

/// Encode a [`Resolution`] to canonical P-8 `FMT-RESOLVE-1` bytes.
pub fn encode_resolution(r: &Resolution) -> Result<Vec<u8>, Refusal> {
    if matches!(r.kind, ResolutionKind::Restated(0)) {
        return Err(
            Refusal::at(REF_218, "forecast.resolution.restated_zero").expect("owned refusal 218")
        );
    }
    canonical::encode(&r.to_value()).map_err(|_| {
        Refusal::at(REF_218, "forecast.resolution.encode").expect("owned refusal 218")
    })
}

/// Strictly decode `FMT-RESOLVE-1` P-8 bytes, refusing `FFOREST-REF-218` on any noncanonical byte.
pub fn decode_resolution(bytes: &[u8]) -> Result<Resolution, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| {
        Refusal::at(REF_218, "forecast.resolution.decode").expect("owned refusal 218")
    })?;
    let res = Resolution::from_value(&val).map_err(|_| {
        Refusal::at(REF_218, "forecast.resolution.schema").expect("owned refusal 218")
    })?;
    let reencoded = encode_resolution(&res)?;
    if reencoded != bytes {
        return Err(
            Refusal::at(REF_218, "forecast.resolution.noncanonical").expect("owned refusal 218")
        );
    }
    Ok(res)
}

/// Compute `ResolutionId = BLAKE3 derive_key("FMT-RESOLVE-1")` over the canonical P-8 bytes.
pub fn resolution_id(r: &Resolution) -> Digest32 {
    let bytes = encode_resolution(r).expect("valid Resolution encodes canonically");
    Digest32::derive(FORMAT_RESOLVE, &bytes)
}

/// Projected view of an imported `FMT-SNAP-1` snapshot used by pure K4 selection functions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnapshotView {
    pub id: SnapshotId,
    pub source: SourceId,
    pub release: ReleaseId,
    pub sha256: Sha256,
    pub published: TimeBounds,
}

/// Order a release group starting from BD-278's `first` publication (B3D-WP-08-43/-44):
///
/// - Repeated `sha256` values deduplicate to their earliest representative (`first` wins for
///   `first.sha256`, and otherwise earliest `(published.lo, id)`).
/// - `first` receives [`ResolutionKind::First`].
/// - Every later distinct `sha256` of the same `(source, release)` receives
///   [`ResolutionKind::Restated(k)`] for `k = 1, 2, ...` in ascending `(published.lo, id)` order.
/// - Snapshots with a different `(source, release)` or earlier than `first` are ignored if not
///   matching `(source, release)`.
pub fn order_release(
    first: &SnapshotView,
    group: &[SnapshotView],
) -> Vec<(SnapshotView, ResolutionKind)> {
    let mut out = vec![(first.clone(), ResolutionKind::First)];
    let mut seen_sha: BTreeSet<Sha256> = BTreeSet::new();
    seen_sha.insert(first.sha256);

    let mut rest: Vec<SnapshotView> = group
        .iter()
        .filter(|s| s.source == first.source && s.release == first.release)
        .filter(|s| s.sha256 != first.sha256)
        .cloned()
        .collect();
    rest.sort_by(|a, b| a.published.lo.cmp(&b.published.lo).then_with(|| a.id.cmp(&b.id)));

    let mut k: u32 = 1;
    for snap in rest {
        if seen_sha.insert(snap.sha256) {
            out.push((snap, ResolutionKind::Restated(k)));
            k = k.saturating_add(1);
        }
    }
    out
}

/// Choose the scoring snapshot under a record's frozen [`OutcomeVintageRule`] (B3D-WP-08-44):
///
/// - Empty `ordered` or missing `First` refuses `FFOREST-REF-258` (`SnapshotUnpinned`, exit 6)
///   with mirror-role `requires_input`.
/// - Under `FirstPublicationHashed`, selects `First`.
/// - Under `FinalRevisionAtHorizon { lag_days }`, selects the latest snapshot in `ordered` whose
///   `published.hi <= First.published.lo + lag_days * 86_400_000_000` (inclusive), else `First`.
pub fn scoring_choice(
    rule: OutcomeVintageRule,
    ordered: &[(SnapshotView, ResolutionKind)],
) -> Result<(SnapshotId, ResolutionKind), Refusal> {
    let Some((first_snap, _)) = ordered
        .iter()
        .find(|(_, kind)| *kind == ResolutionKind::First)
    else {
        return Err(unpinned_snapshot_refusal("forecast.resolution.unpinned"));
    };

    match rule {
        OutcomeVintageRule::FirstPublicationHashed => Ok((first_snap.id, ResolutionKind::First)),
        OutcomeVintageRule::FinalRevisionAtHorizon { lag_days } => {
            let cutoff_micros = i128::from(first_snap.published.lo.as_micros())
                + i128::from(lag_days) * i128::from(MICROS_PER_DAY);
            let mut chosen = (first_snap.id, ResolutionKind::First, first_snap.published.hi);
            for (snap, kind) in ordered {
                if i128::from(snap.published.hi.as_micros()) <= cutoff_micros
                    && (*kind == ResolutionKind::First || snap.published.hi >= chosen.2)
                {
                    chosen = (snap.id, *kind, snap.published.hi);
                }
            }
            Ok((chosen.0, chosen.1))
        }
    }
}

/// True iff an auction lot's status settles as [`ResolutionKind::Void`] under the frozen
/// [`StatusSet`]: specifically, an out-of-set `Withdrawn` status (ADR-FCST-03 / §10.6).
pub fn void_for_status(status: AuctionStatus, frozen: &StatusSet) -> bool {
    status == AuctionStatus::Withdrawn && !frozen.contains(AuctionStatus::Withdrawn)
}

/// Construct `FFOREST-REF-258 SnapshotUnpinned` (exit 6) carrying mirror-role `requires_input`
/// (`fforest-mirror` runs `data resolver snapshot`).
pub fn unpinned_snapshot_refusal(where_: &str) -> Refusal {
    Refusal::builder_at(REF_258, where_)
        .expect("owned refusal 258")
        .role_required(
            RoleId("fforest-mirror".into()),
            VerbId("data resolver snapshot".into()),
        )
        .expect("valid mirror role requirement")
        .build()
        .expect("valid 258 refusal")
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::time::{CivilDate, ForestTime, TimeEvidence, TimeSource};

    fn ts(year: i32, month: u8, day: u8) -> ForestTime {
        ForestTime::from_civil(CivilDate::new(year, month, day).unwrap(), 0).unwrap()
    }

    fn snap(id_byte: u8, sha_byte: u8, lo: ForestTime, hi: ForestTime) -> SnapshotView {
        SnapshotView {
            id: SnapshotId(Digest32([id_byte; 32])),
            source: SourceId("usfs.fia".into()),
            release: ReleaseId("GA-2023".into()),
            sha256: Sha256([sha_byte; 32]),
            published: TimeBounds::new(
                lo,
                hi,
                TimeEvidence {
                    source: TimeSource::Publisher,
                    receipt: None,
                },
            )
            .unwrap(),
        }
    }

    fn georgia_fixture() -> (SnapshotView, Vec<SnapshotView>) {
        // S0: first issue (2023-03-01), S1: re-modified 2023-11-03 (C055),
        // S2: re-modified 2025-02-12 (C056).
        let s0 = snap(0x10, 0xA0, ts(2023, 3, 1), ts(2023, 3, 1));
        let s1 = snap(0x20, 0xA1, ts(2023, 11, 3), ts(2023, 11, 3));
        let s2 = snap(0x30, 0xA2, ts(2025, 2, 12), ts(2025, 2, 12));
        (s0.clone(), vec![s2, s0, s1])
    }

    #[test]
    fn georgia_fia_first_restated_1_2() {
        let (s0, group) = georgia_fixture();
        let ordered = order_release(&s0, &group);
        assert_eq!(ordered.len(), 3);
        assert_eq!(ordered[0].0.id, SnapshotId(Digest32([0x10; 32])));
        assert_eq!(ordered[0].1, ResolutionKind::First);
        assert_eq!(ordered[1].0.id, SnapshotId(Digest32([0x20; 32])));
        assert_eq!(ordered[1].1, ResolutionKind::Restated(1));
        assert_eq!(ordered[2].0.id, SnapshotId(Digest32([0x30; 32])));
        assert_eq!(ordered[2].1, ResolutionKind::Restated(2));

        let (chosen_id, chosen_kind) =
            scoring_choice(OutcomeVintageRule::FirstPublicationHashed, &ordered).unwrap();
        assert_eq!(chosen_id, s0.id);
        assert_eq!(chosen_kind, ResolutionKind::First);
    }

    #[test]
    fn repeated_hash_dedupes() {
        let s0 = snap(0x10, 0xAA, ts(2023, 3, 1), ts(2023, 3, 1));
        let s0_dup = snap(0x11, 0xAA, ts(2023, 3, 5), ts(2023, 3, 5));
        let ordered = order_release(&s0, &[s0.clone(), s0_dup]);
        assert_eq!(ordered.len(), 1);
        assert_eq!(ordered[0].1, ResolutionKind::First);
    }

    #[test]
    fn late_fetch_after_missed_issue_stays_missing() {
        // Without a First publication, scoring_choice refuses 258 with mirror-role requires_input.
        let late_only = vec![(
            snap(0x20, 0xBB, ts(2024, 1, 1), ts(2024, 1, 1)),
            ResolutionKind::Restated(1),
        )];
        let err = scoring_choice(OutcomeVintageRule::FirstPublicationHashed, &late_only)
            .unwrap_err();
        assert_eq!(err.code(), REF_258);
        assert_eq!(err.exit().0, 6);
        assert!(!err.requires_input().is_empty());

        let err_empty = scoring_choice(OutcomeVintageRule::FirstPublicationHashed, &[]).unwrap_err();
        assert_eq!(err_empty.code(), REF_258);
        assert_eq!(err_empty.exit().0, 6);
    }

    #[test]
    fn final_revision_at_horizon_choice() {
        let t0 = ts(2025, 1, 1);
        let d = |days: i64| t0.checked_add_days(days).unwrap();
        let s0 = snap(0x10, 0xA0, t0, t0);
        let s29 = snap(0x20, 0xA1, d(29), d(29));
        let s30 = snap(0x30, 0xA2, d(30), d(30));
        let s31 = snap(0x40, 0xA3, d(31), d(31));
        let ordered = order_release(&s0, &[s0.clone(), s29, s30.clone(), s31]);

        let (chosen_id, chosen_kind) = scoring_choice(
            OutcomeVintageRule::FinalRevisionAtHorizon { lag_days: 30 },
            &ordered,
        )
        .unwrap();
        assert_eq!(chosen_id, s30.id);
        assert_eq!(chosen_kind, ResolutionKind::Restated(2));
    }

    #[test]
    fn final_revision_none_in_lag_selects_first() {
        let t0 = ts(2025, 1, 1);
        let d = |days: i64| t0.checked_add_days(days).unwrap();
        let s0 = snap(0x10, 0xA0, t0, t0);
        let s31 = snap(0x20, 0xA1, d(31), d(31));
        let ordered = order_release(&s0, &[s0.clone(), s31]);
        let (chosen_id, chosen_kind) = scoring_choice(
            OutcomeVintageRule::FinalRevisionAtHorizon { lag_days: 30 },
            &ordered,
        )
        .unwrap();
        assert_eq!(chosen_id, s0.id);
        assert_eq!(chosen_kind, ResolutionKind::First);
    }

    #[test]
    fn restated_k_tiebreak_by_snapshot_id() {
        let t0 = ts(2025, 1, 1);
        let t1 = ts(2025, 2, 1);
        let s0 = snap(0x10, 0xA0, t0, t0);
        let sa = snap(0x22, 0xB1, t1, t1);
        let sb = snap(0x21, 0xB2, t1, t1);
        let ordered = order_release(&s0, &[s0.clone(), sa.clone(), sb.clone()]);
        assert_eq!(ordered[1].0.id, sb.id);
        assert_eq!(ordered[1].1, ResolutionKind::Restated(1));
        assert_eq!(ordered[2].0.id, sa.id);
        assert_eq!(ordered[2].1, ResolutionKind::Restated(2));
    }

    #[test]
    fn first_is_bd278_first_publication() {
        let (s0, group) = georgia_fixture();
        // BD-278's first_publication returns the earliest covering snapshot by published.lo.
        let earliest = group
            .iter()
            .min_by(|a, b| a.published.lo.cmp(&b.published.lo).then_with(|| a.id.cmp(&b.id)))
            .unwrap();
        let ordered = order_release(earliest, &group);
        assert_eq!(ordered[0].0.id, s0.id);
        assert_eq!(ordered[0].1, ResolutionKind::First);
    }

    #[test]
    fn void_for_out_of_set_withdrawal() {
        let without_withdrawn = StatusSet::new([
            AuctionStatus::AwardPriced,
            AuctionStatus::AwardUnpriced,
            AuctionStatus::NoAward,
        ])
        .unwrap();
        assert!(void_for_status(AuctionStatus::Withdrawn, &without_withdrawn));
        assert!(!void_for_status(AuctionStatus::NoAward, &without_withdrawn));

        let with_withdrawn = StatusSet::new([
            AuctionStatus::AwardPriced,
            AuctionStatus::AwardUnpriced,
            AuctionStatus::NoAward,
            AuctionStatus::Withdrawn,
        ])
        .unwrap();
        assert!(!void_for_status(AuctionStatus::Withdrawn, &with_withdrawn));
    }

    #[test]
    fn resolution_p8_golden() {
        let r = Resolution {
            question: QuestionId(Digest32([0x11; 32])),
            snapshot: SnapshotId(Digest32([0x22; 32])),
            outcome: ClaimId(Digest32([0x33; 32])),
            conditional: Some(ClaimId(Digest32([0x44; 32]))),
            kind: ResolutionKind::Restated(2),
        };
        let bytes = encode_resolution(&r).unwrap();
        let golden = include_bytes!("../../tests/golden/resolution/resolution_v1.json");
        assert_eq!(bytes.as_slice(), golden);
        assert_eq!(decode_resolution(&bytes).unwrap(), r);

        let id = resolution_id(&r);
        assert_eq!(id, Digest32::derive("FMT-RESOLVE-1", &bytes));
        assert_eq!(
            id.to_hex(),
            include_str!("../../tests/golden/resolution/resolution_v1.id").trim()
        );

        // Non-canonical whitespace must refuse 218.
        let mut bad = b" ".to_vec();
        bad.extend_from_slice(&bytes);
        let err = decode_resolution(&bad).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn prop_first_is_kept() {
        let key = [281u32, 0x5245_534f];
        for case in 0u64..10_000 {
            let w0 = philox4x32_10([case as u32, (case >> 32) as u32, 0, 0], key);
            let n = 1 + (w0[0] as usize % 6);
            let mut group = Vec::with_capacity(n);
            for i in 0..n {
                let wi = philox4x32_10([case as u32, (case >> 32) as u32, (i as u32) + 1, 0], key);
                let sha_tag = (wi[0] % 4) as u8; // induces hash repeats
                let t_lo = i64::from(wi[1] % 10_000) * 1_000_000;
                let t_hi = t_lo + i64::from(wi[2] % 500) * 1_000_000;
                let mut id_bytes = [0u8; 32];
                id_bytes[0] = (case & 0xff) as u8;
                id_bytes[1] = i as u8;
                id_bytes[2..6].copy_from_slice(&wi[3].to_le_bytes());
                let mut sha_bytes = [0u8; 32];
                sha_bytes[0] = sha_tag;
                group.push(SnapshotView {
                    id: SnapshotId(Digest32(id_bytes)),
                    source: SourceId("usfs.fia".into()),
                    release: ReleaseId("GA-PROP".into()),
                    sha256: Sha256(sha_bytes),
                    published: TimeBounds::new(
                        ForestTime::from_micros(t_lo),
                        ForestTime::from_micros(t_hi),
                        TimeEvidence {
                            source: TimeSource::Publisher,
                            receipt: None,
                        },
                    )
                    .unwrap(),
                });
            }
            let first = group
                .iter()
                .min_by(|a, b| a.published.lo.cmp(&b.published.lo).then_with(|| a.id.cmp(&b.id)))
                .unwrap()
                .clone();
            let ordered = order_release(&first, &group);
            assert_eq!(ordered[0].0.id, first.id);
            assert_eq!(ordered[0].1, ResolutionKind::First);

            let distinct_shas: BTreeSet<Sha256> = group.iter().map(|s| s.sha256).collect();
            assert_eq!(ordered.len(), distinct_shas.len());
            for (idx, (_, kind)) in ordered.iter().enumerate().skip(1) {
                assert_eq!(*kind, ResolutionKind::Restated(idx as u32));
            }

            let (chosen_id, chosen_kind) =
                scoring_choice(OutcomeVintageRule::FirstPublicationHashed, &ordered).unwrap();
            assert_eq!(chosen_id, first.id);
            assert_eq!(chosen_kind, ResolutionKind::First);
        }
    }
}
