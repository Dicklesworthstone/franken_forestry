//! NL-5 state precedence. This projection deliberately does not manufacture a
//! full `ClaimAssessment`, a Color, a calibration certificate or FMT-ASSESS-1.
//! The driver supplies facts read at one anchor; this kernel freezes the result.

use fforest_core::canonical::{Canonical, Error as CanonError, Value};
use fforest_core::ids::{Anchor, ClaimId, PolicyDigest};
use fforest_core::time::ForestTime;
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AbsenceClass {
    A0,
    A1,
    A2,
    A3,
    A4,
}
impl AbsenceClass {
    pub fn state(self) -> KnowledgeState {
        match self {
            Self::A0 | Self::A1 => KnowledgeState::NotObservable,
            Self::A2 => KnowledgeState::Estimated,
            Self::A3 => KnowledgeState::Known,
            Self::A4 => KnowledgeState::Unknown,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KnowledgeState {
    Known,
    Estimated,
    Unknown,
    Conflicted,
    Stale,
    NotObservable,
    Redacted,
    Indeterminate,
    NotApplicable,
}
impl KnowledgeState {
    fn precedence(self) -> u8 {
        match self {
            Self::Known => 0,
            Self::Estimated => 1,
            Self::Unknown => 2,
            Self::Indeterminate => 3,
            Self::Conflicted => 4,
            Self::Stale => 5,
            Self::NotObservable => 6,
            Self::NotApplicable => 7,
            Self::Redacted => 8,
        }
    }
    /// The more restrictive state wins; a conjunction cannot restore a number.
    pub fn join(self, other: Self) -> Self {
        if self.precedence() >= other.precedence() {
            self
        } else {
            other
        }
    }
    pub const fn permits_number(self) -> bool {
        matches!(self, Self::Known | Self::Estimated)
    }
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Known => "known",
            Self::Estimated => "estimated",
            Self::Unknown => "unknown",
            Self::Conflicted => "conflicted",
            Self::Stale => "stale",
            Self::NotObservable => "not_observable",
            Self::Redacted => "redacted",
            Self::Indeterminate => "indeterminate",
            Self::NotApplicable => "not_applicable",
        }
    }
}

impl Canonical for KnowledgeState {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::Known => "Known",
            Self::Estimated => "Estimated",
            Self::Unknown => "Unknown",
            Self::Conflicted => "Conflicted",
            Self::Stale => "Stale",
            Self::NotObservable => "NotObservable",
            Self::Redacted => "Redacted",
            Self::Indeterminate => "Indeterminate",
            Self::NotApplicable => "NotApplicable",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonError> {
        match value.as_str() {
            Some("Known") => Ok(Self::Known),
            Some("Estimated") => Ok(Self::Estimated),
            Some("Unknown") => Ok(Self::Unknown),
            Some("Conflicted") => Ok(Self::Conflicted),
            Some("Stale") => Ok(Self::Stale),
            Some("NotObservable") => Ok(Self::NotObservable),
            Some("Redacted") => Ok(Self::Redacted),
            Some("Indeterminate") => Ok(Self::Indeterminate),
            Some("NotApplicable") => Ok(Self::NotApplicable),
            _ => Err(CanonError::new(0, "invalid KnowledgeState")),
        }
    }
}

/// Caller-projected source-row availability; not an ingest admission token.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceState {
    Emitted,
    NotObservable,
    Redacted,
}

/// Result of a caller's representation check. `CertifiedEnclosure` may be
/// supplied only after checking the source/transform's enclosure certificate.
/// It does not make a claim Measured, Verified, or decision-grade.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueState {
    CertifiedEnclosure,
    Estimated,
    PartialIdentification,
    Refused,
    Unmodelled,
}

/// Every fact must be stated explicitly. There is intentionally no Default.
#[derive(Clone, Debug)]
pub struct StateFacts {
    pub rows: SourceState,
    pub mnpi: bool,
    pub applicable: bool,
    pub sub_support: bool,
    pub expires: Option<ForestTime>,
    pub landbase_current: bool,
    pub source_revised: bool,
    pub conflicted: bool,
    pub straddles: bool,
    pub absence: Option<AbsenceClass>,
    pub value: ValueState,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssessAt {
    pub as_of: ForestTime,
    pub anchor: Anchor,
    pub policy: PolicyDigest,
}

/// Immutable dated state projection. It cannot be decoded as a trusted full
/// assessment or used as a replacement for a checked Claim/Color/calibration.
///
/// ```compile_fail
/// use fforest_claim::claim::state::{StateAssessment, KnowledgeState};
/// fn rewrite(assessment: &mut StateAssessment) {
///     assessment.state = KnowledgeState::Known;
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateAssessment {
    claim: ClaimId,
    at: AssessAt,
    state: KnowledgeState,
}
impl StateAssessment {
    pub fn claim(&self) -> ClaimId {
        self.claim
    }
    pub fn at(&self) -> &AssessAt {
        &self.at
    }
    pub fn state(&self) -> KnowledgeState {
        self.state
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssessmentContextMismatch;
impl fmt::Display for AssessmentContextMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("input state assessments must use the same time, anchor and policy")
    }
}
impl std::error::Error for AssessmentContextMismatch {}

pub fn assess_state(
    claim: ClaimId,
    at: AssessAt,
    facts: &StateFacts,
    inputs: &[&StateAssessment],
) -> Result<StateAssessment, AssessmentContextMismatch> {
    if inputs.iter().any(|x| x.at != at) {
        return Err(AssessmentContextMismatch);
    }
    let mut state = match facts.value {
        ValueState::CertifiedEnclosure => KnowledgeState::Known,
        ValueState::Estimated => KnowledgeState::Estimated,
        ValueState::PartialIdentification | ValueState::Refused | ValueState::Unmodelled => {
            KnowledgeState::Unknown
        }
    };
    if let Some(absence) = facts.absence {
        // A3 records an observed positive point even when its magnitude has
        // uncertainty. A refused/partially identified representation still
        // cannot be upgraded to a usable number by adding that label.
        if absence == AbsenceClass::A3 && state.permits_number() {
            state = KnowledgeState::Known;
        } else {
            state = state.join(absence.state());
        }
    }
    if facts.straddles {
        state = state.join(KnowledgeState::Indeterminate);
    }
    if facts.conflicted {
        state = state.join(KnowledgeState::Conflicted);
    }
    if facts.expires.is_some_and(|expires| expires <= at.as_of)
        || !facts.landbase_current
        || facts.source_revised
    {
        state = state.join(KnowledgeState::Stale);
    }
    if facts.rows == SourceState::NotObservable || facts.sub_support {
        state = state.join(KnowledgeState::NotObservable);
    }
    if !facts.applicable {
        state = state.join(KnowledgeState::NotApplicable);
    }
    if facts.rows == SourceState::Redacted || facts.mnpi {
        state = KnowledgeState::Redacted;
    }
    for input in inputs {
        state = state.join(input.state);
    }
    Ok(StateAssessment { claim, at, state })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::ids::Digest32;
    fn facts() -> StateFacts {
        StateFacts {
            rows: SourceState::Emitted,
            mnpi: false,
            applicable: true,
            sub_support: false,
            expires: None,
            landbase_current: true,
            source_revised: false,
            conflicted: false,
            straddles: false,
            absence: None,
            value: ValueState::CertifiedEnclosure,
        }
    }
    fn at(n: i64) -> AssessAt {
        AssessAt {
            as_of: ForestTime::from_micros(n),
            anchor: Anchor::new(vec![]).unwrap(),
            policy: PolicyDigest(Digest32([0; 32])),
        }
    }
    fn assess(f: &StateFacts) -> StateAssessment {
        assess_state(ClaimId(Digest32([1; 32])), at(10), f, &[]).unwrap()
    }
    #[test]
    fn precedence_is_not_enum_declaration_order() {
        let ordered = [
            KnowledgeState::Known,
            KnowledgeState::Estimated,
            KnowledgeState::Unknown,
            KnowledgeState::Indeterminate,
            KnowledgeState::Conflicted,
            KnowledgeState::Stale,
            KnowledgeState::NotObservable,
            KnowledgeState::NotApplicable,
            KnowledgeState::Redacted,
        ];
        for (i, a) in ordered.iter().enumerate() {
            for (j, b) in ordered.iter().enumerate() {
                assert_eq!(a.join(*b), ordered[i.max(j)]);
            }
        }
    }
    #[test]
    fn expiry_is_inclusive_and_does_not_rewrite_earlier_assessment() {
        let mut f = facts();
        f.expires = Some(ForestTime::from_micros(11));
        let old = assess(&f);
        assert_eq!(old.state(), KnowledgeState::Known);
        let new = assess_state(old.claim(), at(11), &f, &[]).unwrap();
        assert_eq!(new.state(), KnowledgeState::Stale);
        assert_eq!(old.state(), KnowledgeState::Known);
        assert_eq!(new.claim(), old.claim());
    }
    #[test]
    fn absent_or_withheld_values_never_reappear_in_conjunction() {
        let mut f = facts();
        f.rows = SourceState::Redacted;
        let hidden = assess(&f);
        assert_eq!(
            assess_state(hidden.claim(), at(10), &facts(), &[&hidden])
                .unwrap()
                .state(),
            KnowledgeState::Redacted
        );
        f = facts();
        f.absence = Some(AbsenceClass::A0);
        assert!(!assess(&f).state().permits_number());
        f.absence = Some(AbsenceClass::A4);
        assert_eq!(assess(&f).state(), KnowledgeState::Unknown);
        f.absence = Some(AbsenceClass::A2);
        assert_eq!(assess(&f).state(), KnowledgeState::Estimated);
        f.absence = Some(AbsenceClass::A3);
        f.value = ValueState::Estimated;
        assert_eq!(assess(&f).state(), KnowledgeState::Known);
        f.value = ValueState::Refused;
        assert_eq!(assess(&f).state(), KnowledgeState::Unknown);
    }
    #[test]
    fn stale_assessment_cannot_be_reused_at_a_new_anchor() {
        let old = assess(&facts());
        assert_eq!(
            assess_state(old.claim(), at(11), &facts(), &[&old]),
            Err(AssessmentContextMismatch)
        );
    }
}
