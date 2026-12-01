//! NL-4's one inheritance exception: a Contract rendering meets its inputs'
//! already checked calibration flags. No function here mints evidence,
//! validates a forecast, or makes an ordinary derived claim calibrated.
use fforest_core::ids::{CalibRecordId, ForecastId, VintageSplitId};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum NotCalibReason {
    HorizonBeyondRecord,
    NeverObserved,
    UniqueEvent,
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
}
