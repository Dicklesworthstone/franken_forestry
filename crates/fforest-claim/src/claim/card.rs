//! Read-only claim card projection (§7.4, ADR-CLAIM-08, BD-044; B3D-WP-01a-56).
//!
//! `ClaimCard` carries private fields and only a crate-private assembler here;
//! BD-045 exposes the public `ClaimCard::render(&Claim, &ClaimAssessment)`
//! builder once assessments exist. `range` is `Some` exclusively for
//! `Representation::Interval` and preserves target, kind, scope, one-sided ends
//! and level byte-for-byte without widening, narrowing or inventing a level.

use super::assess::ClaimAssessment;
use super::interval::ClaimInterval;
use super::representation::Representation;
use super::state::KnowledgeState;
use super::{Claim, EvidenceClass};
use crate::uu::UuTerm;
use fforest_core::canonical::{self, Canonical, obj};
use fforest_core::ids::ClaimId;
use fforest_core::units::MeasUnit;

/// Agent-facing summary card (`--view card`, §7.4).
///
/// Private fields and a single public builder ([`ClaimCard::render`]) prevent
/// forging card state or interval purpose:
///
/// ```compile_fail
/// use fforest_claim::claim::ClaimCard;
/// fn edit(card: &mut ClaimCard) {
///     card.range = None;
/// }
/// ```
///
/// ```compile_fail
/// use fforest_claim::claim::{Claim, ClaimCard, KnowledgeState};
/// fn forge(claim: &Claim) -> ClaimCard {
///     ClaimCard::assemble(claim, KnowledgeState::Known)
/// }
/// ```
///
/// ```compile_fail
/// use fforest_claim::claim::{Claim, ClaimCard, KnowledgeState};
/// fn forge_new(claim: &Claim) -> ClaimCard {
///     ClaimCard::new(claim, KnowledgeState::Known)
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimCard {
    id: ClaimId,
    range: Option<ClaimInterval>,
    unit: MeasUnit,
    class: EvidenceClass,
    state: KnowledgeState,
    uu: Option<UuTerm>,
}

impl ClaimCard {
    /// The sole public `ClaimCard` builder (BD-045; B3D-WP-01a-56).
    ///
    /// Takes `state` from `assessment` (never from a caller-supplied value) and
    /// retains `range` exclusively for `Representation::Interval`.
    pub fn render(claim: &Claim, assessment: &ClaimAssessment) -> Self {
        assert_eq!(
            assessment.claim(),
            claim.id,
            "ClaimCard::render requires assessment matching claim.id"
        );
        Self::assemble(claim, assessment.state())
    }

    /// Crate-private assembler (B3D-WP-01a-56).
    pub(crate) fn assemble(claim: &Claim, state: KnowledgeState) -> Self {
        let range = match &claim.repr {
            Representation::Interval(interval) => Some(interval.clone()),
            Representation::Closed(_)
            | Representation::Ensemble { .. }
            | Representation::Quantiles(_)
            | Representation::Category(_)
            | Representation::Projected { .. }
            | Representation::Refused(_) => None,
        };
        Self {
            id: claim.id,
            range,
            unit: claim.qty.unit,
            class: claim.evidence().clone(),
            state,
            uu: claim.uu.clone(),
        }
    }

    pub const fn id(&self) -> ClaimId {
        self.id
    }

    pub fn range(&self) -> Option<&ClaimInterval> {
        self.range.as_ref()
    }

    pub const fn unit(&self) -> MeasUnit {
        self.unit
    }

    pub fn class(&self) -> &EvidenceClass {
        &self.class
    }

    pub const fn state(&self) -> KnowledgeState {
        self.state
    }

    pub fn uu(&self) -> Option<&UuTerm> {
        self.uu.as_ref()
    }

    /// Canonical §10.6 P-8 JSON bytes of this rendered card (encode-only;
    /// `ClaimCard` exposes no public decoder so [`ClaimCard::render`] remains
    /// the sole public constructor).
    pub fn p8_bytes(&self) -> Vec<u8> {
        let value = obj([
            ("class", self.class.to_value()),
            ("id", self.id.to_value()),
            ("range", self.range.to_value()),
            ("state", self.state.to_value()),
            ("unit", self.unit.to_value()),
            ("uu", self.uu.to_value()),
        ]);
        canonical::encode(&value).expect("ClaimCard P-8 encoding always succeeds")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::calibration::{CalibrationFlag, NotCalibReason};
    use crate::claim::codec::{self, DecodedClaim};
    use crate::claim::interval::{IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope};
    use crate::claim::representation::{CodeClass, CodeClassTable, Representation};
    use crate::claim::state::AbsenceClass;
    use crate::claim::tests::sample_draft;
    use crate::claim::{Claim, TransformCap};
    use crate::measurand::MeasurandFamily;
    use fforest_core::ids::{
        BranchRef, CalibRecordId, CodeClassId, CodeId, Digest32, ForecastId, JustificationId,
        ProjectionPolicyId, RealizationSpaceId, RefClassId, Sha256, Url, VintageSplitId,
    };
    use fforest_core::refusal::{REF_105, Refusal};
    use fforest_core::snapshot::DocRef;
    use fforest_core::time::{ForestTime, TimeInterval};
    use fforest_core::units::{
        DistSpec, ExactQty, FlipBound, FlipMargin, MeasUnit, Ratio, RuleEditionId,
    };
    use std::collections::BTreeSet;

    fn interval_meta(scope: IntervalScope) -> IntervalMetadata {
        IntervalMetadata {
            target: Digest32([0x11; 32]),
            population: Digest32([0x22; 32]),
            horizon: TimeInterval::new(
                ForestTime::from_micros(1_000),
                ForestTime::from_micros(2_000),
            )
            .unwrap(),
            conditioning: Digest32([0x33; 32]),
            method: Digest32([0x44; 32]),
            scope,
        }
    }

    #[test]
    fn card_preserves_interval_semantics() {
        let unit = MeasUnit(11);
        let kinds = [
            (IntervalKind::Enclosure, None),
            (IntervalKind::PartialIdentification, None),
            (IntervalKind::Confidence, Some(Ratio::new(4, 5).unwrap())),
            (IntervalKind::Prediction, Some(Ratio::new(9, 10).unwrap())),
            (IntervalKind::Credible, Some(Ratio::new(19, 20).unwrap())),
            (IntervalKind::JointRegion, Some(Ratio::new(99, 100).unwrap())),
        ];
        let ends_list = [
            IntervalEnds::Closed {
                lo: ExactQty::new(1180, 0, unit),
                hi: ExactQty::new(1240, 0, unit),
            },
            IntervalEnds::Lower(ExactQty::new(500, 1, unit)),
            IntervalEnds::Upper(ExactQty::new(2500, 2, unit)),
        ];
        let scopes = [
            IntervalScope::Marginal,
            IntervalScope::Simultaneous {
                family: Digest32([0xAB; 32]),
            },
        ];

        let mut count = 0usize;
        for (kind, level) in kinds {
            for ends in ends_list {
                for scope in scopes {
                    let iv = ClaimInterval::new(ends, kind, level, interval_meta(scope), unit)
                        .unwrap();
                    let mut draft = sample_draft(unit);
                    draft.repr = Representation::Interval(iv.clone());
                    let cap = TransformCap::assertion(draft.provenance.transform());
                    let claim = Claim::new(draft, &[], cap).unwrap();

                    let wire = codec::encode_v2(&claim).unwrap();
                    let DecodedClaim::V2(decoded) = codec::decode(&wire).unwrap() else {
                        panic!("expected v2 claim");
                    };
                    let card = ClaimCard::assemble(&decoded, KnowledgeState::Estimated);
                    assert_eq!(card.id(), claim.id);
                    assert_eq!(card.unit(), unit);
                    assert_eq!(card.class(), claim.evidence());
                    assert_eq!(card.state(), KnowledgeState::Estimated);
                    let card_iv = card.range().expect("interval claim must populate card.range");
                    assert_eq!(card_iv, &iv);
                    assert_eq!(
                        codec::encode_claim_interval(card_iv).unwrap(),
                        codec::encode_claim_interval(&iv).unwrap()
                    );
                    count += 1;
                }
            }
        }
        assert_eq!(count, 36);
    }

    #[test]
    fn card_never_adds_level() {
        let unit = MeasUnit(11);
        for kind in [IntervalKind::Enclosure, IntervalKind::PartialIdentification] {
            let iv = ClaimInterval::new(
                IntervalEnds::Closed {
                    lo: ExactQty::new(100, 0, unit),
                    hi: ExactQty::new(200, 0, unit),
                },
                kind,
                None,
                interval_meta(IntervalScope::Marginal),
                unit,
            )
            .unwrap();
            let mut draft = sample_draft(unit);
            draft.repr = Representation::Interval(iv);
            let cap = TransformCap::assertion(draft.provenance.transform());
            let claim = Claim::new(draft, &[], cap).unwrap();
            let card = ClaimCard::assemble(&claim, KnowledgeState::Known);
            assert_eq!(card.range().unwrap().level(), None);
            assert_eq!(card.range().unwrap().kind(), kind);
        }
    }

    #[test]
    fn card_range_none_for_non_interval() {
        let unit = MeasUnit(11);
        let cls = CodeClassId::new("site_class").unwrap();
        let code = CodeId::new("II").unwrap();
        let table = CodeClassTable::new(vec![(cls.clone(), BTreeSet::from([code.clone()]))]).unwrap();
        let non_intervals = [
            Representation::Closed(DistSpec::Normal { mu: 10.0, sd: 2.0 }),
            Representation::Ensemble {
                space: RealizationSpaceId(Digest32([0x55; 32])),
                artifact: Digest32([0x66; 32]),
            },
            Representation::Quantiles(vec![(0.1, 1.0), (0.5, 2.0), (0.9, 3.0)]),
            Representation::Category(CodeClass::new(cls, code, &table).unwrap()),
            Representation::Projected {
                value: ExactQty::new(1200, 0, unit),
                policy: ProjectionPolicyId(Digest32([0x77; 32])),
            },
            Representation::Refused(Refusal::at(REF_105, "card.fixture").unwrap()),
        ];

        for repr in non_intervals {
            let mut draft = sample_draft(unit);
            draft.repr = repr;
            let cap = TransformCap::assertion(draft.provenance.transform());
            let claim = Claim::new(draft, &[], cap).unwrap();
            let card = ClaimCard::assemble(&claim, KnowledgeState::Unknown);
            assert_eq!(card.range(), None);
            assert_eq!(card.id(), claim.id);
            assert_eq!(card.unit(), unit);
        }
    }

    #[test]
    fn data_only_tags() {
        // 1. MeasurandFamily (5 variants, tags 0..=4)
        let families = [
            MeasurandFamily::World,
            MeasurandFamily::Contract {
                rule: RuleEditionId("doyle.v1".into()),
            },
            MeasurandFamily::Counterfactual {
                branch: BranchRef(Digest32([1; 32])),
            },
            MeasurandFamily::PopulationEffect {
                evidence: Digest32([2; 32]),
            },
            MeasurandFamily::ModelContrast {
                branch: BranchRef(Digest32([3; 32])),
            },
        ];
        for (expected_tag, fam) in families.iter().enumerate() {
            let bytes = codec::encode_measurand_family(fam).unwrap();
            assert_eq!(bytes[0], expected_tag as u8);
            assert_eq!(&codec::decode_measurand_family(&bytes).unwrap(), fam);
        }

        // 2. AbsenceClass (5 variants, tags 0..=4)
        let absences = [
            AbsenceClass::A0,
            AbsenceClass::A1,
            AbsenceClass::A2,
            AbsenceClass::A3,
            AbsenceClass::A4,
        ];
        for (expected_tag, a) in absences.iter().enumerate() {
            let bytes = codec::encode_absence_class(*a);
            assert_eq!(bytes, [expected_tag as u8]);
            assert_eq!(codec::decode_absence_class(&bytes).unwrap(), *a);
        }

        // 3. KnowledgeState (9 variants, tags 0..=8)
        let states = [
            KnowledgeState::Known,
            KnowledgeState::Estimated,
            KnowledgeState::Unknown,
            KnowledgeState::Conflicted,
            KnowledgeState::Stale,
            KnowledgeState::NotObservable,
            KnowledgeState::Redacted,
            KnowledgeState::Indeterminate,
            KnowledgeState::NotApplicable,
        ];
        for (expected_tag, st) in states.iter().enumerate() {
            let bytes = codec::encode_knowledge_state(*st);
            assert_eq!(bytes, [expected_tag as u8]);
            assert_eq!(codec::decode_knowledge_state(&bytes).unwrap(), *st);
        }

        // 4. NotCalibReason (3 variants, tags 0..=2)
        let reasons = [
            NotCalibReason::HorizonBeyondRecord,
            NotCalibReason::NeverObserved,
            NotCalibReason::UniqueEvent,
        ];
        for (expected_tag, r) in reasons.iter().enumerate() {
            let bytes = codec::encode_not_calib_reason(*r);
            assert_eq!(bytes, [expected_tag as u8]);
            assert_eq!(codec::decode_not_calib_reason(&bytes).unwrap(), *r);
        }

        // 5. CalibrationFlag (8 variants, tags 0..=7)
        let flags = [
            CalibrationFlag::ProspectivelyEvaluated(CalibRecordId(Digest32([1; 32]))),
            CalibrationFlag::NoDetectedDrift(CalibRecordId(Digest32([2; 32]))),
            CalibrationFlag::WithinTolerance(CalibRecordId(Digest32([3; 32]))),
            CalibrationFlag::SkillDemonstrated {
                record: CalibRecordId(Digest32([4; 32])),
                baseline: ForecastId(Digest32([5; 32])),
            },
            CalibrationFlag::Uncalibrated,
            CalibrationFlag::DriftAlarm(CalibRecordId(Digest32([6; 32]))),
            CalibrationFlag::HindcastOnly {
                split: VintageSplitId(Digest32([7; 32])),
            },
            CalibrationFlag::NotCalibratable {
                reason: NotCalibReason::UniqueEvent,
            },
        ];
        for (expected_tag, fl) in flags.iter().enumerate() {
            let bytes = codec::encode_calibration_flag(fl);
            assert_eq!(bytes[0], expected_tag as u8);
            assert_eq!(&codec::decode_calibration_flag(&bytes).unwrap(), fl);
        }

        // 6. UuTerm (4 variants, tags 0..=3, including negative/arbitrary values: data-only!)
        let uu_terms = [
            UuTerm::RefClass {
                class: RefClassId::new("pine-yield-rc").unwrap(),
                eps: Ratio::new(1, 20).unwrap(),
            },
            UuTerm::CatchAll {
                h0: Ratio::new(1, 100).unwrap(), // deliberately below 0.05 floor: data-only!
            },
            UuTerm::FlipMargin(FlipMargin::new(
                Digest32([0x99; 32]),
                ExactQty::new(-50, 1, MeasUnit(11)),
                FlipBound::Bounded {
                    ceiling: ExactQty::new(100, 0, MeasUnit(11)),
                    source: DocRef::ReferenceOnly {
                        sha256: Sha256([0x44; 32]),
                        locator: Url::parse("urn:fixture:uu-flip").unwrap(),
                        licence: fforest_core::data_contract::LicenceTier::T1PublicDomain,
                    },
                },
            )),
            UuTerm::NotDecisionRelevant {
                why: JustificationId(Digest32([0x88; 32])),
            },
        ];
        for (expected_tag, uu) in uu_terms.iter().enumerate() {
            let bytes = codec::encode_uu_term(uu).unwrap();
            assert_eq!(bytes[0], expected_tag as u8);
            assert_eq!(&codec::decode_uu_term(&bytes).unwrap(), uu);
        }
    }
}
