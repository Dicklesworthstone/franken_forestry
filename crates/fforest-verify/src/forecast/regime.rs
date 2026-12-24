//! §10.8 G-FCST-4 hindcast guard (`FFOREST-REF-228`, `NL-12`) and G-FCST-5 mixed-regime guard
//! (`FFOREST-REF-230`, `ADR-FCST-04`) pure K4 predicates (`BD-284`, `B3D-WP-08-01`,
//! `B3D-WP-08-50`, `B3D-WP-08-51`).
//!
//! Pure K4 kernel: zero ledger, zero clocks, zero filesystem/network/environment I/O, zero
//! bare `f64` parameters in `pub fn` (`INV-CX-1`, `INV-UNIT-1`).

use crate::forecast::record::RegistrationRule;
use crate::forecast::rules::counts;
use crate::forecast::study::TestRegime;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, ForecastId, SnapshotId, VintageSplitId, WorldKind};
use fforest_core::refusal::{REF_228, REF_230, Refusal};
use fforest_core::time::{ForestTime, TimeBounds, TimeInterval};
use fforest_core::units::Interval;
use std::collections::BTreeSet;

/// BLAKE3 derive_key context for `VintageSplitId` (`B3D-WP-08-50`, `B3D-WP-02a-02`).
pub const FORMAT_VINTAGE_SPLIT: &str = "FMT-STUDY-1/vintage-split";

/// Pure K4 G-FCST-4 hindcast predicate (`B3D-WP-08-50 (1)`).
///
/// Returns `true` when EITHER:
/// 1. `world` is [`WorldKind::Replay`], OR
/// 2. `INV-FCST-1` fails (registration receipt `receipt_at.hi >= available.lo`, or under
///    `RegistrationRule::Strict`, `receipt_at.hi >= window.lo`).
///
/// Either condition alone makes the forecast a hindcast: offering it as prospective calibration
/// must refuse `FFOREST-REF-228` (`NL-12`).
pub fn is_hindcast(
    world: &WorldKind,
    rule: RegistrationRule,
    window: Interval<ForestTime>,
    receipt_at: TimeBounds,
    available: TimeBounds,
) -> bool {
    if matches!(world, WorldKind::Replay { .. }) {
        return true;
    }
    !counts(rule, window, available, receipt_at)
}

/// Convenience `is_hindcast` overload for availability-rule checks where only `(world, receipt_at,
/// available)` are supplied (`receipt_at.hi >= available.lo`).
pub fn is_hindcast_bounds(
    world: &WorldKind,
    receipt_at: TimeBounds,
    available: TimeBounds,
) -> bool {
    if matches!(world, WorldKind::Replay { .. }) {
        return true;
    }
    receipt_at.hi >= available.lo
}

/// Pure K4 G-FCST-5 mixed-regime predicate (`ADR-FCST-04`: "never both in one study").
///
/// Returns `true` whenever the attached inference regime differs from the study's frozen
/// `StudyRecord.regime`.
pub const fn regime_conflict(study: TestRegime, attached: TestRegime) -> bool {
    !matches!(
        (study, attached),
        (TestRegime::AnytimeValid, TestRegime::AnytimeValid)
            | (TestRegime::FixedN, TestRegime::FixedN)
    )
}

/// Compute `VintageSplitId = BLAKE3 derive_key("FMT-STUDY-1/vintage-split")` over canonical P-8
/// `{"test": TimeInterval, "train_cut": ForestTime, "vintages": [SnapshotId...] ascending}`
/// (`B3D-WP-08-50 (2)`).
///
/// Input `vintages` are deduplicated and sorted ascending by raw 32-byte digest so permutation
/// of the caller's slice preserves the exact split identity.
pub fn vintage_split_id(
    test: TimeInterval,
    train_cut: ForestTime,
    vintages: &[SnapshotId],
) -> VintageSplitId {
    let sorted: BTreeSet<SnapshotId> = vintages.iter().copied().collect();
    let val = obj([
        ("test", test.to_value()),
        ("train_cut", train_cut.to_value()),
        (
            "vintages",
            Value::Array(sorted.into_iter().map(|s| s.to_value()).collect()),
        ),
    ]);
    let bytes = canonical::encode(&val).expect("VintageSplitId P-8 preimage always encodes");
    VintageSplitId(Digest32::derive(FORMAT_VINTAGE_SPLIT, &bytes))
}

/// Pure K4 G-FCST-4 refusal builder (`FFOREST-REF-228 HindcastAsProspective`, exit 3) naming
/// every offending `ForecastId` and citing `NL-12`.
pub fn refuse_hindcast_as_prospective(offending: &[ForecastId]) -> Refusal {
    let mut ids: Vec<String> = offending.iter().map(|f| f.0.to_hex()).collect();
    ids.sort();
    ids.dedup();
    let list = if ids.is_empty() {
        "none".to_owned()
    } else {
        ids.join(",")
    };
    Refusal::at(REF_228, format!("forecast.228/nl12/{list}")).expect("owned refusal 228")
}

/// Pure K4 G-FCST-5 refusal check (`FFOREST-REF-230 MixedTestRegime`, exit 3).
pub fn check_single_regime(
    study: TestRegime,
    attached: TestRegime,
    where_: &str,
) -> Result<(), Refusal> {
    if regime_conflict(study, attached) {
        return Err(
            Refusal::at(REF_230, format!("forecast.230/{where_}")).expect("owned refusal 230"),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::ids::{Anchor, AnchorPoint, AnchorRef, TenantId};
    use fforest_core::time::{TimeEvidence, TimeSource};
    use fforest_core::units::Ratio;

    fn ts(secs: i64) -> ForestTime {
        ForestTime::from_micros(secs * 1_000_000)
    }

    fn bounds(lo: i64, hi: i64) -> TimeBounds {
        TimeBounds::new(
            ts(lo),
            ts(hi),
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn real_world() -> WorldKind {
        WorldKind::Real {
            tenant: TenantId::new("public").unwrap(),
        }
    }

    fn replay_world() -> WorldKind {
        WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::EPOCH,
                Anchor::new(vec![]).unwrap(),
                None,
            )),
        }
    }

    #[test]
    fn replay_world_is_hindcast() {
        let win = Interval::new(ts(100), ts(200)).unwrap();
        assert!(is_hindcast(
            &replay_world(),
            RegistrationRule::Strict,
            win,
            bounds(10, 20),
            bounds(250, 260),
        ));
        assert!(is_hindcast_bounds(
            &replay_world(),
            bounds(10, 20),
            bounds(250, 260),
        ));
    }

    #[test]
    fn late_receipt_is_hindcast() {
        let win = Interval::new(ts(100), ts(200)).unwrap();
        // receipt_at.hi == available.lo fails INV-FCST-1 -> hindcast!
        assert!(is_hindcast(
            &real_world(),
            RegistrationRule::Availability,
            win,
            bounds(200, 250),
            bounds(250, 260),
        ));
        assert!(is_hindcast_bounds(
            &real_world(),
            bounds(200, 250),
            bounds(250, 260),
        ));
        // Strict rule with receipt_at.hi >= window.lo is also a hindcast.
        assert!(is_hindcast(
            &real_world(),
            RegistrationRule::Strict,
            win,
            bounds(90, 100),
            bounds(250, 260),
        ));
    }

    #[test]
    fn prospective_is_not_hindcast() {
        let win = Interval::new(ts(100), ts(200)).unwrap();
        assert!(!is_hindcast(
            &real_world(),
            RegistrationRule::Strict,
            win,
            bounds(10, 50),
            bounds(250, 260),
        ));
        assert!(!is_hindcast(
            &real_world(),
            RegistrationRule::Availability,
            win,
            bounds(150, 200),
            bounds(250, 260),
        ));
        assert!(!is_hindcast_bounds(
            &real_world(),
            bounds(150, 200),
            bounds(250, 260),
        ));
    }

    #[test]
    fn vintage_split_id_golden() {
        // Fixture split: train cut 2024-12-31T00:00:00Z, test 2025-Q1..Q4 (2025-01-01..2026-01-01).
        let train_cut = ForestTime::from_micros(1_735_603_200_000_000);
        let test = TimeInterval::new(
            ForestTime::from_micros(1_735_689_600_000_000),
            ForestTime::from_micros(1_767_225_600_000_000),
        )
        .unwrap();
        let s1 = SnapshotId(Digest32([0x11; 32]));
        let s2 = SnapshotId(Digest32([0x22; 32]));
        let s3 = SnapshotId(Digest32([0x33; 32]));

        let id_ab = vintage_split_id(test, train_cut, &[s1, s2]);
        let id_ba = vintage_split_id(test, train_cut, &[s2, s1]);
        let id_dup = vintage_split_id(test, train_cut, &[s2, s1, s2]);
        assert_eq!(id_ab, id_ba, "vintages sort ascending");
        assert_eq!(id_ab, id_dup, "vintages deduplicate");

        let id_abc = vintage_split_id(test, train_cut, &[s1, s2, s3]);
        assert_ne!(id_ab, id_abc, "adding a vintage changes VintageSplitId");

        // Recompute directly from the canonical P-8 bytes under derive_key("FMT-STUDY-1/vintage-split").
        let raw = canonical::encode(&obj([
            ("test", test.to_value()),
            ("train_cut", train_cut.to_value()),
            ("vintages", Value::Array(vec![s1.to_value(), s2.to_value()])),
        ]))
        .unwrap();
        let expected = VintageSplitId(Digest32::derive("FMT-STUDY-1/vintage-split", &raw));
        assert_eq!(id_ab, expected);
    }

    #[test]
    fn regime_conflict_matrix() {
        assert!(!regime_conflict(
            TestRegime::AnytimeValid,
            TestRegime::AnytimeValid
        ));
        assert!(!regime_conflict(TestRegime::FixedN, TestRegime::FixedN));
        assert!(regime_conflict(
            TestRegime::AnytimeValid,
            TestRegime::FixedN
        ));
        assert!(regime_conflict(
            TestRegime::FixedN,
            TestRegime::AnytimeValid
        ));

        let err = check_single_regime(
            TestRegime::AnytimeValid,
            TestRegime::FixedN,
            "fixed_on_anytime",
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_230);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn product_of_dependent_factors_kat() {
        // ADR-FCST-04 KAT: two identical {0, 2} factors each have mean 1, yet E[F1 * F2] = (0 + 4)/2 = 2 > 1.
        let half = Ratio::new(1, 2).unwrap();
        let mean_single = half
            .checked_mul(Ratio::ZERO)
            .unwrap()
            .checked_add(half.checked_mul(Ratio::new(2, 1).unwrap()).unwrap())
            .unwrap();
        assert_eq!(mean_single, Ratio::ONE);

        let mean_product = half
            .checked_mul(Ratio::ZERO)
            .unwrap()
            .checked_add(half.checked_mul(Ratio::new(4, 1).unwrap()).unwrap())
            .unwrap();
        assert_eq!(mean_product, Ratio::new(2, 1).unwrap());
    }
}
