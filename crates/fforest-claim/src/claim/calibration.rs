//! NL-4's one inheritance exception: a Contract rendering meets its inputs'
//! already checked calibration flags. No function here mints evidence,
//! validates a forecast, or makes an ordinary derived claim calibrated.
use fforest_core::canonical::{Canonical, Error as CanonError, Value, obj, require_fields, variant};
use fforest_core::ids::{CalibRecordId, ForecastId, VintageSplitId};
use fforest_core::refusal::{REF_232, Refusal};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum NotCalibReason {
    HorizonBeyondRecord,
    NeverObserved,
    UniqueEvent,
}

impl Canonical for NotCalibReason {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::HorizonBeyondRecord => "HorizonBeyondRecord",
            Self::NeverObserved => "NeverObserved",
            Self::UniqueEvent => "UniqueEvent",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonError> {
        match value.as_str() {
            Some("HorizonBeyondRecord") => Ok(Self::HorizonBeyondRecord),
            Some("NeverObserved") => Ok(Self::NeverObserved),
            Some("UniqueEvent") => Ok(Self::UniqueEvent),
            _ => Err(CanonError::new(0, "invalid NotCalibReason")),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum CalibrationFlag {
    ProspectivelyEvaluated(CalibRecordId),
    NoDetectedDrift(CalibRecordId),
    WithinTolerance(CalibRecordId),
    SkillDemonstrated {
        record: CalibRecordId,
        baseline: ForecastId,
    },
    Uncalibrated,
    DriftAlarm(CalibRecordId),
    HindcastOnly {
        split: VintageSplitId,
    },
    NotCalibratable {
        reason: NotCalibReason,
    },
}

impl Canonical for CalibrationFlag {
    fn to_value(&self) -> Value {
        match self {
            Self::ProspectivelyEvaluated(record) => {
                variant("ProspectivelyEvaluated", record.to_value())
            }
            Self::NoDetectedDrift(record) => variant("NoDetectedDrift", record.to_value()),
            Self::WithinTolerance(record) => variant("WithinTolerance", record.to_value()),
            Self::SkillDemonstrated { record, baseline } => variant(
                "SkillDemonstrated",
                obj([
                    ("baseline", baseline.to_value()),
                    ("record", record.to_value()),
                ]),
            ),
            Self::Uncalibrated => Value::str("Uncalibrated"),
            Self::DriftAlarm(record) => variant("DriftAlarm", record.to_value()),
            Self::HindcastOnly { split } => {
                variant("HindcastOnly", obj([("split", split.to_value())]))
            }
            Self::NotCalibratable { reason } => {
                variant("NotCalibratable", obj([("reason", reason.to_value())]))
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonError> {
        if value.as_str() == Some("Uncalibrated") {
            return Ok(Self::Uncalibrated);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonError::new(0, "CalibrationFlag needs one variant"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "ProspectivelyEvaluated" => {
                Ok(Self::ProspectivelyEvaluated(CalibRecordId::from_value(payload)?))
            }
            "NoDetectedDrift" => Ok(Self::NoDetectedDrift(CalibRecordId::from_value(payload)?)),
            "WithinTolerance" => Ok(Self::WithinTolerance(CalibRecordId::from_value(payload)?)),
            "SkillDemonstrated" => {
                require_fields(payload, &["baseline", "record"])?;
                Ok(Self::SkillDemonstrated {
                    record: CalibRecordId::from_value(
                        payload.get("record").expect("validated field set"),
                    )?,
                    baseline: ForecastId::from_value(
                        payload.get("baseline").expect("validated field set"),
                    )?,
                })
            }
            "DriftAlarm" => Ok(Self::DriftAlarm(CalibRecordId::from_value(payload)?)),
            "HindcastOnly" => {
                require_fields(payload, &["split"])?;
                Ok(Self::HindcastOnly {
                    split: VintageSplitId::from_value(
                        payload.get("split").expect("validated field set"),
                    )?,
                })
            }
            "NotCalibratable" => {
                require_fields(payload, &["reason"])?;
                Ok(Self::NotCalibratable {
                    reason: NotCalibReason::from_value(
                        payload.get("reason").expect("validated field set"),
                    )?,
                })
            }
            _ => Err(CanonError::new(0, "unknown CalibrationFlag variant")),
        }
    }
}

/// NL-8 refusal for any path attempting to turn an unverified / hand-entered
/// score (not bound to a `ForecastRecord` receipt) into a calibration flag.
/// Always emits `FFOREST-REF-232 HandEnteredCalibration` (exit 3).
pub fn hand_entered_score_refusal(locator: &str) -> Refusal {
    Refusal::at(REF_232, locator).expect("fixed 232 refusal")
}

/// Fail-closed entry point rejecting any score not bound to a verified receipt
/// with `FFOREST-REF-232 HandEnteredCalibration` (exit 3; NL-8).
pub fn flag_from_unverified_score(locator: &str) -> Result<CalibrationFlag, Refusal> {
    Err(hand_entered_score_refusal(locator))
}
impl CalibrationFlag {
    fn kind(&self) -> u8 {
        match self {
            Self::ProspectivelyEvaluated(_) => 0,
            Self::NoDetectedDrift(_) => 1,
            Self::WithinTolerance(_) => 2,
            Self::SkillDemonstrated { .. } => 3,
            Self::Uncalibrated => 4,
            Self::DriftAlarm(_) => 5,
            Self::HindcastOnly { .. } => 6,
            Self::NotCalibratable { .. } => 7,
        }
    }
}

/// Contract-only set meet in the canonical declaration order. Every matching
/// record is retained, even when different inputs name different baselines.
/// An empty input flag set is Uncalibrated, and an empty input roster provides
/// no evidence. An alarm on any input suspends all inherited positive flags.
pub fn meet(inputs: &[&[CalibrationFlag]]) -> Vec<CalibrationFlag> {
    let all: BTreeSet<_> = inputs
        .iter()
        .flat_map(|flags| flags.iter().cloned())
        .collect();
    for priority in [5, 7] {
        let adverse: Vec<_> = all
            .iter()
            .filter(|f| f.kind() == priority)
            .cloned()
            .collect();
        if !adverse.is_empty() {
            return adverse;
        }
    }
    if inputs.is_empty() || inputs.iter().any(|f| f.is_empty()) {
        return vec![CalibrationFlag::Uncalibrated];
    }
    let shared: Vec<_> = all
        .into_iter()
        .filter(|flag| {
            inputs
                .iter()
                .all(|set| set.iter().any(|other| other.kind() == flag.kind()))
        })
        .collect();
    if shared.is_empty() {
        vec![CalibrationFlag::Uncalibrated]
    } else {
        shared
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::ids::Digest32;
    fn r(n: u8) -> CalibRecordId {
        CalibRecordId(Digest32([n; 32]))
    }
    #[test]
    fn inheritance_keeps_all_records_of_shared_kinds() {
        let a = [
            CalibrationFlag::WithinTolerance(r(1)),
            CalibrationFlag::ProspectivelyEvaluated(r(4)),
        ];
        let b = [CalibrationFlag::WithinTolerance(r(2))];
        assert_eq!(
            meet(&[&a, &b]),
            vec![
                CalibrationFlag::WithinTolerance(r(1)),
                CalibrationFlag::WithinTolerance(r(2))
            ]
        );
    }
    #[test]
    fn all_alarms_dominate_even_missing_or_not_calibratable_inputs() {
        let a = [
            CalibrationFlag::WithinTolerance(r(1)),
            CalibrationFlag::DriftAlarm(r(2)),
        ];
        let b = [
            CalibrationFlag::NotCalibratable {
                reason: NotCalibReason::UniqueEvent,
            },
            CalibrationFlag::DriftAlarm(r(3)),
        ];
        assert_eq!(
            meet(&[&a, &b, &[]]),
            vec![
                CalibrationFlag::DriftAlarm(r(2)),
                CalibrationFlag::DriftAlarm(r(3))
            ]
        );
    }
    #[test]
    fn hindcast_does_not_become_prospective() {
        let a = [CalibrationFlag::HindcastOnly {
            split: VintageSplitId(Digest32([1; 32])),
        }];
        let b = [CalibrationFlag::ProspectivelyEvaluated(r(2))];
        assert_eq!(meet(&[&a, &b]), vec![CalibrationFlag::Uncalibrated]);
        assert_eq!(meet(&[]), vec![CalibrationFlag::Uncalibrated]);
        assert_eq!(meet(&[&a, &[]]), vec![CalibrationFlag::Uncalibrated]);
        assert_eq!(meet(&[&a, &a]), a);
    }

    fn neutral_facts() -> crate::claim::assess::StateFacts {
        crate::claim::assess::StateFacts {
            rows: fforest_core::data_contract::RowState::Emitted,
            applicable: true,
            expires: None,
            landbase: None,
            source_revised: false,
            conflicted: false,
            straddles: false,
        }
    }

    fn sample_at() -> crate::claim::assess::AssessAt {
        crate::claim::assess::AssessAt {
            as_of: fforest_core::time::ForestTime::from_micros(1_700_000_000_000_000),
            anchor: fforest_core::ids::Anchor::new(vec![]).unwrap(),
            policy: fforest_core::ids::PolicyDigest(Digest32([0x01; 32])),
        }
    }

    fn sample_leaf_claim() -> crate::claim::Claim {
        let draft = crate::claim::tests::sample_draft(fforest_core::units::MeasUnit(11));
        let cap = crate::claim::TransformCap::derived(
            draft.provenance.transform(),
            fforest_core::units::EvidenceClass::ModelledUncalibrated,
            false,
        );
        crate::claim::Claim::new(draft, &[], cap).unwrap()
    }

    #[test]
    fn prospective_receipt_gives_prospectively_evaluated() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let ev_item = CalibrationEvidence::for_test(
            r(10),
            CalibEvidenceKind::ProspectiveReceipt,
            claim_scope(&claim),
            Digest32([0x21; 32]),
            None,
            None,
            None,
        );
        let facts = neutral_facts();
        let out = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[ev_item],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(
            out.calibration(),
            &[CalibrationFlag::ProspectivelyEvaluated(r(10))]
        );
    }

    #[test]
    fn valid_monitor_no_alarm_gives_no_detected_drift() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let ev_item = CalibrationEvidence::for_test(
            r(11),
            CalibEvidenceKind::QuietMonitor,
            claim_scope(&claim),
            Digest32([0x22; 32]),
            None,
            None,
            None,
        );
        let facts = neutral_facts();
        let out = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[ev_item],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(out.calibration(), &[CalibrationFlag::NoDetectedDrift(r(11))]);
    }

    #[test]
    fn crossing_vs_named_baseline_gives_skill_demonstrated() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let base = ForecastId(Digest32([0xB1; 32]));
        let ev_item = CalibrationEvidence::for_test(
            r(12),
            CalibEvidenceKind::Crossing,
            claim_scope(&claim),
            Digest32([0x23; 32]),
            Some(base),
            None,
            None,
        );
        let facts = neutral_facts();
        let out = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[ev_item],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(
            out.calibration(),
            &[CalibrationFlag::SkillDemonstrated {
                record: r(12),
                baseline: base,
            }]
        );
    }

    #[test]
    fn within_tolerance_needs_scoped_certificate() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let other_scope = Digest32([0xEE; 32]);
        assert_ne!(other_scope, claim_scope(&claim));
        let facts = neutral_facts();

        // Wrong scope -> no flag -> Uncalibrated + Estimated colour.
        let wrong_scope = CalibrationEvidence::for_test(
            r(13),
            CalibEvidenceKind::WithinToleranceCert,
            other_scope,
            Digest32([0x24; 32]),
            None,
            None,
            Some(Digest32([0xC1; 32])),
        );
        let out_wrong = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[wrong_scope],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(out_wrong.calibration(), &[CalibrationFlag::Uncalibrated]);
        assert!(matches!(
            out_wrong.color(),
            fforest_core::units::Color::Estimated { .. }
        ));

        // Right scope but certificate: None -> no flag -> Uncalibrated + Estimated colour.
        let no_cert = CalibrationEvidence::for_test(
            r(14),
            CalibEvidenceKind::WithinToleranceCert,
            claim_scope(&claim),
            Digest32([0x24; 32]),
            None,
            None,
            None,
        );
        let out_no_cert = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[no_cert],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(out_no_cert.calibration(), &[CalibrationFlag::Uncalibrated]);
        assert!(matches!(
            out_no_cert.color(),
            fforest_core::units::Color::Estimated { .. }
        ));

        // Right scope + certificate: Some(_) -> WithinTolerance + Validated.
        let cert_digest = Digest32([0xC2; 32]);
        let valid_cert = CalibrationEvidence::for_test(
            r(15),
            CalibEvidenceKind::WithinToleranceCert,
            claim_scope(&claim),
            Digest32([0x24; 32]),
            None,
            None,
            Some(cert_digest),
        );
        let out_ok = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[valid_cert],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(
            out_ok.calibration(),
            &[CalibrationFlag::WithinTolerance(r(15))]
        );
        assert_eq!(
            out_ok.color(),
            &fforest_core::units::Color::Validated {
                regime: claim.validity.clone(),
                dataset: cert_digest,
            }
        );
    }

    #[test]
    fn hindcast_gives_hindcast_only_never_within_tolerance() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let split = VintageSplitId(Digest32([0x55; 32]));
        let rec = r(16);
        let scope = claim_scope(&claim);
        let hind = CalibrationEvidence::for_test(
            rec,
            CalibEvidenceKind::Hindcast,
            scope,
            Digest32([0x25; 32]),
            None,
            Some(split),
            None,
        );
        // Even alongside the same record id offered as a WithinToleranceCert,
        // NL-12 permits only HindcastOnly and never Validated or WithinTolerance.
        let spoofed_cert = CalibrationEvidence::for_test(
            rec,
            CalibEvidenceKind::WithinToleranceCert,
            scope,
            Digest32([0x25; 32]),
            None,
            None,
            Some(Digest32([0xCC; 32])),
        );
        let facts = neutral_facts();
        let out = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[hind, spoofed_cert],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(out.calibration(), &[CalibrationFlag::HindcastOnly { split }]);
        assert!(matches!(
            out.color(),
            fforest_core::units::Color::Estimated { .. }
        ));
    }

    #[test]
    fn in_scope_alarm_suspends_certificate() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let scope = claim_scope(&claim);
        let cert_digest = Digest32([0xD1; 32]);
        let cert = CalibrationEvidence::for_test(
            r(20),
            CalibEvidenceKind::WithinToleranceCert,
            scope,
            Digest32([0x26; 32]),
            None,
            None,
            Some(cert_digest),
        );
        let same_alarm = CalibrationEvidence::for_test(
            r(21),
            CalibEvidenceKind::DriftAlarm,
            scope,
            Digest32([0x26; 32]),
            None,
            None,
            None,
        );
        let other_alarm = CalibrationEvidence::for_test(
            r(22),
            CalibEvidenceKind::DriftAlarm,
            Digest32([0xFE; 32]),
            Digest32([0x26; 32]),
            None,
            None,
            None,
        );
        let facts = neutral_facts();

        // Same-scope alarm suspends WithinTolerance and Validated colour (falls to next colour).
        let suspended = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[cert.clone(), same_alarm],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(
            suspended.calibration(),
            &[CalibrationFlag::DriftAlarm(r(21))]
        );
        assert!(matches!(
            suspended.color(),
            fforest_core::units::Color::Estimated { .. }
        ));

        // Other-scope alarm leaves BOTH WithinTolerance and Validated colour intact.
        let unaffected = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[cert, other_alarm],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert!(
            unaffected
                .calibration()
                .contains(&CalibrationFlag::WithinTolerance(r(20)))
        );
        assert_eq!(
            unaffected.color(),
            &fforest_core::units::Color::Validated {
                regime: claim.validity.clone(),
                dataset: cert_digest,
            }
        );
    }

    #[test]
    fn no_evidence_gives_uncalibrated() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let facts = neutral_facts();
        let out = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(out.calibration(), &[CalibrationFlag::Uncalibrated]);
    }

    #[test]
    fn crossing_without_baseline_no_flag() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let ev_item = CalibrationEvidence::for_test(
            r(30),
            CalibEvidenceKind::Crossing,
            claim_scope(&claim),
            Digest32([0x27; 32]),
            None,
            None,
            None,
        );
        let facts = neutral_facts();
        let out = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[ev_item],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(out.calibration(), &[CalibrationFlag::Uncalibrated]);
    }

    #[test]
    fn hindcast_without_split_no_flag() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let ev_item = CalibrationEvidence::for_test(
            r(31),
            CalibEvidenceKind::Hindcast,
            claim_scope(&claim),
            Digest32([0x28; 32]),
            None,
            None,
            None,
        );
        let facts = neutral_facts();
        let out = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[ev_item],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(out.calibration(), &[CalibrationFlag::Uncalibrated]);
    }

    #[test]
    fn unscoped_certificate_no_flag() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let ev_item = CalibrationEvidence::for_test(
            r(32),
            CalibEvidenceKind::WithinToleranceCert,
            Digest32([0x99; 32]),
            Digest32([0x29; 32]),
            None,
            None,
            Some(Digest32([0xC9; 32])),
        );
        let facts = neutral_facts();
        let out = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[ev_item],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(out.calibration(), &[CalibrationFlag::Uncalibrated]);
        assert!(matches!(
            out.color(),
            fforest_core::units::Color::Estimated { .. }
        ));
    }

    #[test]
    fn renewed_certificate_without_alarm() {
        use crate::claim::assess::*;
        let claim = sample_leaf_claim();
        let cert_digest = Digest32([0xD5; 32]);
        let renewed = CalibrationEvidence::for_test(
            r(33),
            CalibEvidenceKind::WithinToleranceCert,
            claim_scope(&claim),
            Digest32([0x2A; 32]),
            None,
            None,
            Some(cert_digest),
        );
        let facts = neutral_facts();
        let out = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[renewed],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(
            out.calibration(),
            &[CalibrationFlag::WithinTolerance(r(33))]
        );
        assert_eq!(
            out.color(),
            &fforest_core::units::Color::Validated {
                regime: claim.validity.clone(),
                dataset: cert_digest,
            }
        );
    }

    #[test]
    fn flags_only_from_dtos() {
        use crate::claim::assess::*;
        // Compile-time check of exact assess signature (no flag/score/colour parameters).
        let _sig: fn(
            &crate::claim::Claim,
            AssessAt,
            &[&ClaimAssessment],
            &AssessEvidence<'_>,
        ) -> Result<ClaimAssessment, Refusal> = assess;

        let claim = sample_leaf_claim();
        let scope = claim_scope(&claim);
        let facts = neutral_facts();
        let fixtures = [
            CalibrationEvidence::for_test(
                r(41),
                CalibEvidenceKind::ProspectiveReceipt,
                scope,
                Digest32([1; 32]),
                None,
                None,
                None,
            ),
            CalibrationEvidence::for_test(
                r(42),
                CalibEvidenceKind::QuietMonitor,
                scope,
                Digest32([1; 32]),
                None,
                None,
                None,
            ),
            CalibrationEvidence::for_test(
                r(43),
                CalibEvidenceKind::Crossing,
                scope,
                Digest32([1; 32]),
                Some(ForecastId(Digest32([2; 32]))),
                None,
                None,
            ),
            CalibrationEvidence::for_test(
                r(44),
                CalibEvidenceKind::WithinToleranceCert,
                scope,
                Digest32([1; 32]),
                None,
                None,
                Some(Digest32([3; 32])),
            ),
            CalibrationEvidence::for_test(
                r(45),
                CalibEvidenceKind::DriftAlarm,
                Digest32([0xAA; 32]),
                Digest32([1; 32]),
                None,
                None,
                None,
            ),
            CalibrationEvidence::for_test(
                r(46),
                CalibEvidenceKind::Hindcast,
                scope,
                Digest32([1; 32]),
                None,
                Some(VintageSplitId(Digest32([4; 32]))),
                None,
            ),
        ];
        let out = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &fixtures,
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert_eq!(out.calibration().len(), 6);
    }

    #[test]
    fn authority_from_verified_acts() {
        use crate::claim::assess::*;
        use fforest_core::ids::{BaselineId, HumanActId, Principal};
        let claim = sample_leaf_claim();
        let facts = neutral_facts();
        let act_hi = HumanActId(Digest32([0x99; 32]));
        let act_lo = HumanActId(Digest32([0x11; 32]));
        let signer = Principal::Baseline {
            id: BaselineId::new("steward-1").unwrap(),
        };

        let unattested = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap();
        assert!(!unattested.authority().attested);
        assert!(unattested.authority().attestations.is_empty());

        let v_hi = VerifiedHumanAct::for_test(act_hi, signer.clone(), claim_scope(&claim));
        let v_lo = VerifiedHumanAct::for_test(act_lo, signer, claim_scope(&claim));
        let attested = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[],
                acts: &[v_hi, v_lo],
                facts: &facts,
            },
        )
        .unwrap();
        assert!(attested.authority().attested);
        assert_eq!(attested.authority().attestations, vec![act_lo, act_hi]);
        // NL-3: attestation never changes evidence class or colour.
        assert_eq!(attested.color(), unattested.color());
        assert_eq!(claim.evidence(), &fforest_core::units::EvidenceClass::ModelledUncalibrated);
    }

    #[test]
    fn hand_entered_score_refuses_232() {
        use crate::claim::assess::*;
        let err = flag_from_unverified_score("calibration.hand_score").unwrap_err();
        assert_eq!(err.code().0, 232);
        assert_eq!(err.exit().0, 3);

        // Also unbound/zero-digest receipt in assess refuses 232 exit 3.
        let claim = sample_leaf_claim();
        let unbound = CalibrationEvidence::for_test(
            CalibRecordId(Digest32([0; 32])),
            CalibEvidenceKind::ProspectiveReceipt,
            claim_scope(&claim),
            Digest32([1; 32]),
            None,
            None,
            None,
        );
        let facts = neutral_facts();
        let err2 = assess(
            &claim,
            sample_at(),
            &[],
            &AssessEvidence {
                calibration: &[unbound],
                acts: &[],
                facts: &facts,
            },
        )
        .unwrap_err();
        assert_eq!(err2.code().0, 232);
        assert_eq!(err2.exit().0, 3);
    }
}
