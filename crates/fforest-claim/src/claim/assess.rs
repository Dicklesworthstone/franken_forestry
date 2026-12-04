//! §7.4 dated `ClaimAssessment`, capability-minted `CalibrationEvidence` and
//! `VerifiedHumanAct`, leaf/composed NL-1 `Color`, nine-state `KnowledgeState`
//! derivation and precedence, §10.8 `CalibrationFlag` derivation, NL-3
//! `Authority`, and `FMT-ASSESS-1` P-8 JSON v1 + digest (BD-045; INV-CLAIM-3,
//! NL-1, NL-3, NL-4, NL-5, NL-8, NL-12).
//!
//! `assess` is the sole public constructor of `ClaimAssessment`. Neither colour,
//! knowledge state nor calibration flags can be typed in by callers.

use std::collections::BTreeSet;

use fforest_core::authz::LabelTier;
use fforest_core::canonical::{self, Canonical, Error as CanonError, Value, obj, require_fields};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, CalibRecordId, ClaimId, Digest32, EstimatorId, ForecastId, ForecastRef, HumanActId,
    LandbaseId, PolicyDigest, Principal, SubjectRef, VintageSplitId,
};
use fforest_core::lift::hash::DomainHasher;
use fforest_core::refusal::{REF_110, REF_232, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{Color, DistSpec, ExactQty, FlipBound, Interval, MeasurandId};

use super::calibration::{self, CalibrationFlag};
use super::color::{self, TransformColor};
use super::interval::{IntervalEnds, IntervalKind};
use super::representation::Representation;
use super::state::{AbsenceClass, KnowledgeState};
use super::support::SpatialSupport;
use super::{Claim, codec};
use crate::measurand::MeasurandFamily;
use crate::uu::UuTerm;

pub use super::state::AssessAt;

/// BLAKE3 derive_key domain for FMT-ASSESS-1 (`ClaimRef.assessment`, B3D-WP-01a-57).
pub const FMT_ASSESS_1_DOMAIN: &str = "FMT-ASSESS-1";

/// BLAKE3 derive_key domain for deriving a claim's canonical scope digest when
/// no explicit `ForecastRef` is attached.
pub const CLAIM_SCOPE_DOMAIN: &str = "FMT-ASSESS-1/claim-scope";

/// Computed human-attestation summary (NL-3; §7.4).
///
/// Attestations record authority without ever raising evidence class or colour.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Authority {
    pub attestations: Vec<HumanActId>,
    pub attested: bool,
}

impl Canonical for Authority {
    fn to_value(&self) -> Value {
        obj([
            ("attestations", self.attestations.to_value()),
            ("attested", self.attested.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonError> {
        require_fields(value, &["attestations", "attested"])?;
        let attestations = Vec::<HumanActId>::from_value(
            value.get("attestations").expect("validated field set"),
        )?;
        let attested = bool::from_value(value.get("attested").expect("validated field set"))?;
        Ok(Self {
            attestations,
            attested,
        })
    }
}

/// Verified calibration-evidence kind (B3D-WP-01a-49, B3D-WP-01a-71 (1)).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum CalibEvidenceKind {
    ProspectiveReceipt,
    QuietMonitor,
    Crossing,
    WithinToleranceCert,
    DriftAlarm,
    Hindcast,
}

/// Capability-minted calibration input DTO (B3D-WP-01a-49).
///
/// Fields are private and the sole public constructor [`Self::verified`] is
/// restricted by `xtask check-caps` to `fforest-ledger` and `fforest-verify`.
///
/// Struct literals cannot construct `CalibrationEvidence`:
///
/// ```compile_fail
/// use fforest_claim::claim::assess::{CalibEvidenceKind, CalibrationEvidence};
/// use fforest_core::ids::{CalibRecordId, Digest32};
/// let _ = CalibrationEvidence {
///     record: CalibRecordId(Digest32([1; 32])),
///     kind: CalibEvidenceKind::ProspectiveReceipt,
///     scope: Digest32([2; 32]),
///     segment: Digest32([3; 32]),
///     baseline: None,
///     split: None,
///     certificate: None,
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalibrationEvidence {
    record: CalibRecordId,
    kind: CalibEvidenceKind,
    scope: Digest32,
    segment: Digest32,
    baseline: Option<ForecastId>,
    split: Option<VintageSplitId>,
    certificate: Option<Digest32>,
}

impl CalibrationEvidence {
    /// Capability-gated constructor permitted by `xtask check-caps` only in
    /// `fforest-ledger` and `fforest-verify` (B3D-WP-01a-49).
    pub fn verified(
        record: CalibRecordId,
        kind: CalibEvidenceKind,
        scope: Digest32,
        segment: Digest32,
        baseline: Option<ForecastId>,
        split: Option<VintageSplitId>,
        certificate: Option<Digest32>,
    ) -> Self {
        Self {
            record,
            kind,
            scope,
            segment,
            baseline,
            split,
            certificate,
        }
    }

    #[cfg(test)]
    pub(crate) fn for_test(
        record: CalibRecordId,
        kind: CalibEvidenceKind,
        scope: Digest32,
        segment: Digest32,
        baseline: Option<ForecastId>,
        split: Option<VintageSplitId>,
        certificate: Option<Digest32>,
    ) -> Self {
        Self {
            record,
            kind,
            scope,
            segment,
            baseline,
            split,
            certificate,
        }
    }

    pub const fn record(&self) -> CalibRecordId {
        self.record
    }

    pub const fn kind(&self) -> CalibEvidenceKind {
        self.kind
    }

    pub const fn scope(&self) -> Digest32 {
        self.scope
    }

    pub const fn segment(&self) -> Digest32 {
        self.segment
    }

    pub const fn baseline(&self) -> Option<ForecastId> {
        self.baseline
    }

    pub const fn split(&self) -> Option<VintageSplitId> {
        self.split
    }

    pub const fn certificate(&self) -> Option<Digest32> {
        self.certificate
    }
}

/// Capability-minted human attestation DTO (B3D-WP-01a-49; NL-3).
///
/// Fields are private and the sole public constructor [`Self::verified`] is
/// restricted by `xtask check-caps` to `fforest-ledger::humanact`.
///
/// Struct literals cannot construct `VerifiedHumanAct`:
///
/// ```compile_fail
/// use fforest_claim::claim::assess::VerifiedHumanAct;
/// use fforest_core::ids::{BaselineId, Digest32, HumanActId, Principal};
/// let _ = VerifiedHumanAct {
///     act: HumanActId(Digest32([1; 32])),
///     signer: Principal::Baseline { id: BaselineId::new("b").unwrap() },
///     scope: Digest32([2; 32]),
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedHumanAct {
    act: HumanActId,
    signer: Principal,
    scope: Digest32,
}

impl VerifiedHumanAct {
    /// Capability-gated constructor permitted by `xtask check-caps` only in
    /// `fforest-ledger::humanact` (B3D-WP-01a-49).
    pub fn verified(act: HumanActId, signer: Principal, scope: Digest32) -> Self {
        Self { act, signer, scope }
    }

    #[cfg(test)]
    pub(crate) fn for_test(act: HumanActId, signer: Principal, scope: Digest32) -> Self {
        Self { act, signer, scope }
    }

    pub const fn act(&self) -> HumanActId {
        self.act
    }

    pub fn signer(&self) -> &Principal {
        &self.signer
    }

    pub const fn scope(&self) -> Digest32 {
        self.scope
    }
}

/// Caller-supplied non-calibration state facts read at `(as_of, anchor, policy)`
/// (B3D-WP-01a-71 (2)). Deliberately has no `Default`: callers must state every
/// fact explicitly.
///
/// `StateFacts::default()` fails to compile (`state_facts_no_default`):
///
/// ```compile_fail
/// use fforest_claim::claim::assess::StateFacts;
/// let _ = StateFacts::default();
/// ```
///
/// Omitting any field fails to compile:
///
/// ```compile_fail
/// use fforest_claim::claim::assess::StateFacts;
/// use fforest_core::data_contract::RowState;
/// let _ = StateFacts {
///     rows: RowState::Emitted,
///     applicable: true,
///     expires: None,
///     landbase: None,
///     source_revised: false,
///     conflicted: false,
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateFacts {
    pub rows: RowState,
    pub applicable: bool,
    pub expires: Option<ForestTime>,
    pub landbase: Option<LandbaseId>,
    pub source_revised: bool,
    pub conflicted: bool,
    pub straddles: bool,
}

/// Verified evidence and state facts supplied to [`assess`].
#[derive(Clone, Copy, Debug)]
pub struct AssessEvidence<'a> {
    pub calibration: &'a [CalibrationEvidence],
    pub acts: &'a [VerifiedHumanAct],
    pub facts: &'a StateFacts,
}

/// Immutable dated assessment of a `Claim` (ADR-CLAIM-07, INV-CLAIM-3; FMT-ASSESS-1).
///
/// [`assess`] is the sole public constructor. Fields are private with getters
/// only, and no decoder or builder permits typing in colour, state or
/// calibration flags.
///
/// Struct literals fail to compile:
///
/// ```compile_fail
/// use fforest_claim::claim::assess::ClaimAssessment;
/// fn forge(a: ClaimAssessment) -> ClaimAssessment {
///     ClaimAssessment { ..a }
/// }
/// ```
///
/// No `ClaimAssessment::new` accepting `Color`, `KnowledgeState` or
/// `Vec<CalibrationFlag>` exists:
///
/// ```compile_fail
/// use fforest_claim::claim::assess::{Authority, ClaimAssessment};
/// use fforest_claim::claim::calibration::CalibrationFlag;
/// use fforest_claim::claim::KnowledgeState;
/// use fforest_core::ids::{Anchor, ClaimId, Digest32, EstimatorId, PolicyDigest};
/// use fforest_core::time::ForestTime;
/// use fforest_core::units::Color;
/// let _ = ClaimAssessment::new(
///     ClaimId(Digest32([0; 32])),
///     ForestTime::from_micros(0),
///     Anchor::new(vec![]).unwrap(),
///     PolicyDigest(Digest32([0; 32])),
///     Color::Estimated { estimator: EstimatorId::new("x").unwrap(), dispersion: None },
///     KnowledgeState::Known,
///     vec![CalibrationFlag::Uncalibrated],
///     Authority { attestations: vec![], attested: false },
/// );
/// ```
///
/// No `Claim::new` overload accepts `Color`, `KnowledgeState` or `CalibrationFlag`:
///
/// ```compile_fail
/// use fforest_claim::claim::{Claim, ClaimDraft, KnowledgeState, TransformCap};
/// fn forge(d: ClaimDraft, cap: TransformCap) {
///     let _ = Claim::new(d, &[], cap, KnowledgeState::Known);
/// }
/// ```
///
/// Fields cannot be mutated after construction:
///
/// ```compile_fail
/// use fforest_claim::claim::assess::ClaimAssessment;
/// use fforest_claim::claim::KnowledgeState;
/// fn rewrite(a: &mut ClaimAssessment) {
///     a.state = KnowledgeState::Known;
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ClaimAssessment {
    claim: ClaimId,
    as_of: ForestTime,
    anchor: Anchor,
    policy: PolicyDigest,
    color: Color,
    state: KnowledgeState,
    calibration: Vec<CalibrationFlag>,
    authority: Authority,
}

impl ClaimAssessment {
    pub const fn claim(&self) -> ClaimId {
        self.claim
    }

    pub const fn as_of(&self) -> ForestTime {
        self.as_of
    }

    pub fn anchor(&self) -> &Anchor {
        &self.anchor
    }

    pub const fn policy(&self) -> PolicyDigest {
        self.policy
    }

    pub fn color(&self) -> &Color {
        &self.color
    }

    pub const fn state(&self) -> KnowledgeState {
        self.state
    }

    pub fn calibration(&self) -> &[CalibrationFlag] {
        &self.calibration
    }

    pub fn authority(&self) -> &Authority {
        &self.authority
    }

    /// Canonical §10.6 P-8 JSON v1 bytes (`FMT-ASSESS-1`, B3D-WP-01a-57).
    pub fn p8_bytes(&self) -> Vec<u8> {
        let value = obj([
            ("anchor", self.anchor.to_value()),
            ("as_of", self.as_of.to_value()),
            ("authority", self.authority.to_value()),
            ("calibration", self.calibration.to_value()),
            ("claim", self.claim.to_value()),
            ("color", self.color.to_value()),
            ("policy", self.policy.to_value()),
            ("state", self.state.to_value()),
        ]);
        canonical::encode(&value).expect("ClaimAssessment FMT-ASSESS-1 encoding always succeeds")
    }

    /// Content digest (`ClaimRef.assessment`): `BLAKE3 derive_key("FMT-ASSESS-1")`
    /// over [`Self::p8_bytes`] (B3D-WP-01a-57).
    pub fn digest(&self) -> Digest32 {
        Digest32::derive(FMT_ASSESS_1_DOMAIN, &self.p8_bytes())
    }
}

/// Deterministic calibration scope digest for `(forecast, family, measurand, subject)`.
pub(crate) fn claim_scope_parts(
    forecast: Option<ForecastRef>,
    family: &MeasurandFamily,
    measurand: &MeasurandId,
    subject: SubjectRef,
) -> Digest32 {
    if let Some(fcst) = forecast {
        return fcst.0;
    }
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let fam = codec::encode_measurand_family(family)
        .expect("validated claim family always encodes");
    let mut fam_hex = String::with_capacity(fam.len() * 2);
    for &b in &fam {
        fam_hex.push(HEX[usize::from(b >> 4)] as char);
        fam_hex.push(HEX[usize::from(b & 0x0f)] as char);
    }
    let preimage = canonical::encode(&obj([
        ("family", Value::str(fam_hex)),
        ("measurand", measurand.to_value()),
        ("subject", subject.to_value()),
    ]))
    .expect("claim scope preimage encodes");
    Digest32::derive(CLAIM_SCOPE_DOMAIN, &preimage)
}

/// Deterministic calibration scope digest for `claim`.
///
/// When a `ForecastRef` is bound on the claim, its digest is the scope;
/// otherwise a domain-separated `FMT-ASSESS-1/claim-scope` digest over the
/// claim's `(family, measurand, subject)` identifies the scope deterministically.
pub fn claim_scope(claim: &Claim) -> Digest32 {
    claim_scope_parts(
        claim.forecast,
        &claim.family,
        &claim.measurand,
        claim.subject,
    )
}

fn exact_certified_enclosure(claim: &Claim) -> Option<Interval<ExactQty>> {
    if !claim.enclosure_certified() {
        return None;
    }
    match &claim.repr {
        Representation::Projected { value, .. } => Interval::new_exact(*value, *value).ok(),
        Representation::Closed(DistSpec::Dirac { at, .. }) => Interval::new_exact(*at, *at).ok(),
        Representation::Interval(iv) if iv.kind() == IntervalKind::Enclosure => match iv.ends() {
            IntervalEnds::Closed { lo, hi } => Interval::new_exact(lo, hi).ok(),
            IntervalEnds::Lower(_) | IntervalEnds::Upper(_) => None,
        },
        _ => None,
    }
}

fn combine_datasets(datasets: &BTreeSet<Digest32>) -> Digest32 {
    if datasets.len() == 1 {
        return *datasets.iter().next().expect("non-empty set");
    }
    let mut hasher = DomainHasher::new("FMT-ASSESS-1/color-dataset");
    for d in datasets {
        hasher.update(&d.0);
    }
    Digest32(*hasher.finalize().as_bytes())
}

/// Compute a dated `ClaimAssessment` at `(as_of, anchor, policy)` from the
/// claim, its direct inputs' assessments, and verified evidence (INV-CLAIM-3).
///
/// This is the sole public way to obtain a [`ClaimAssessment`].
pub fn assess(
    claim: &Claim,
    at: AssessAt,
    inputs: &[&ClaimAssessment],
    ev: &AssessEvidence<'_>,
) -> Result<ClaimAssessment, Refusal> {
    claim.verify()?;

    for inp in inputs {
        if inp.as_of != at.as_of || inp.anchor != at.anchor || inp.policy != at.policy {
            return Err(
                Refusal::at(REF_110, "claim.assess.context_mismatch")
                    .expect("fixed usage refusal"),
            );
        }
    }

    // NL-8: reject any unbound/zero-digest calibration receipt with 232.
    let zero_rec = CalibRecordId(Digest32([0; 32]));
    for item in ev.calibration {
        if item.record == zero_rec {
            return Err(
                Refusal::at(REF_232, "claim.calibration.unbound_receipt")
                    .expect("fixed 232 refusal"),
            );
        }
    }

    let target_scope = claim_scope(claim);

    // NL-12 & INV-FCST-7 pre-scans:
    // - A record marked Hindcast never yields WithinTolerance / ProspectivelyEvaluated / SkillDemonstrated.
    // - A DriftAlarm suspends every WithinTolerance flag and Validated colour of the same scope.
    let mut hindcast_records: BTreeSet<CalibRecordId> = BTreeSet::new();
    let mut alarmed_scopes: BTreeSet<Digest32> = BTreeSet::new();
    for item in ev.calibration {
        match item.kind {
            CalibEvidenceKind::Hindcast => {
                hindcast_records.insert(item.record);
            }
            CalibEvidenceKind::DriftAlarm => {
                alarmed_scopes.insert(item.scope);
            }
            _ => {}
        }
    }

    let mut flag_set: BTreeSet<CalibrationFlag> = BTreeSet::new();
    let mut validated_datasets: BTreeSet<Digest32> = BTreeSet::new();

    for item in ev.calibration {
        let is_hindcast = hindcast_records.contains(&item.record);
        match item.kind {
            CalibEvidenceKind::ProspectiveReceipt => {
                if !is_hindcast {
                    flag_set.insert(CalibrationFlag::ProspectivelyEvaluated(item.record));
                }
            }
            CalibEvidenceKind::QuietMonitor => {
                flag_set.insert(CalibrationFlag::NoDetectedDrift(item.record));
            }
            CalibEvidenceKind::Crossing => {
                if !is_hindcast && let Some(baseline) = item.baseline {
                    flag_set.insert(CalibrationFlag::SkillDemonstrated {
                        record: item.record,
                        baseline,
                    });
                }
            }
            CalibEvidenceKind::WithinToleranceCert => {
                if !is_hindcast
                    && item.scope == target_scope
                    && !alarmed_scopes.contains(&item.scope)
                    && let Some(cert_digest) = item.certificate
                {
                    flag_set.insert(CalibrationFlag::WithinTolerance(item.record));
                    validated_datasets.insert(cert_digest);
                }
            }
            CalibEvidenceKind::DriftAlarm => {
                flag_set.insert(CalibrationFlag::DriftAlarm(item.record));
            }
            CalibEvidenceKind::Hindcast => {
                if let Some(split) = item.split {
                    flag_set.insert(CalibrationFlag::HindcastOnly { split });
                }
            }
        }
    }

    // NL-4: only Contract inherits calibration when no own calibration evidence is present.
    let calibration: Vec<CalibrationFlag> =
        if flag_set.is_empty() && matches!(claim.family, MeasurandFamily::Contract { .. }) && !inputs.is_empty() {
            let slices: Vec<&[CalibrationFlag]> = inputs.iter().map(|i| i.calibration()).collect();
            calibration::meet(&slices)
        } else if flag_set.is_empty() {
            vec![CalibrationFlag::Uncalibrated]
        } else {
            flag_set.into_iter().collect()
        };

    // NL-1 Colour (B3D-WP-01a-50, B3D-WP-01a-70):
    let color = if inputs.is_empty() {
        // Leaf colour, first match wins:
        // 1. Validated when a scope-matched unsuspended WithinToleranceCert applies.
        // 2. Verified when representation is exact or closed Enclosure AND claim.enclosure_certified().
        // 3. Estimated with measurand's MethodEditionId and Closed dispersion (else None).
        if !validated_datasets.is_empty() {
            Color::Validated {
                regime: claim.validity.clone(),
                dataset: combine_datasets(&validated_datasets),
            }
        } else if let Some(enclosure) = exact_certified_enclosure(claim) {
            Color::Verified { enclosure }
        } else {
            let estimator = EstimatorId::new(claim.measurand.method.as_str())
                .unwrap_or_else(|_| EstimatorId::new("estimated").expect("fixed estimator key"));
            let dispersion = match &claim.repr {
                Representation::Closed(d) => Some(d.clone()),
                _ => None,
            };
            Color::Estimated {
                estimator,
                dispersion,
            }
        }
    } else {
        // Composed colour: never ranks above the weakest input operand (NL-1).
        let input_colors: Vec<&Color> = inputs.iter().map(|a| a.color()).collect();
        let certified_enclosure = exact_certified_enclosure(claim);
        let all_verified = input_colors
            .iter()
            .all(|c| matches!(c, Color::Verified { .. }));
        if all_verified && certified_enclosure.is_none() && !validated_datasets.is_empty() {
            Color::Validated {
                regime: claim.validity.clone(),
                dataset: combine_datasets(&validated_datasets),
            }
        } else {
            let transform = TransformColor {
                estimator: None,
                certified_enclosure,
            };
            match color::compose_all(&input_colors, &transform) {
                Ok(comp) => comp.into_color(),
                Err(_) => Color::Estimated {
                    estimator: EstimatorId::new("composed").expect("fixed estimator key"),
                    dispersion: None,
                },
            }
        }
    };

    // Nine-state derivation and precedence (B3D-WP-01a-48, B3D-WP-01a-71 (2), NL-5):
    // Redacted > NotApplicable > NotObservable > Stale > Conflicted > Indeterminate > Unknown > Estimated > Known
    let mut state = match &claim.repr {
        Representation::Refused(_) => KnowledgeState::Unknown,
        Representation::Interval(iv) if iv.kind() == IntervalKind::PartialIdentification => {
            KnowledgeState::Unknown
        }
        _ => match color {
            Color::Verified { .. } => KnowledgeState::Known,
            Color::Validated { .. } | Color::Estimated { .. } => KnowledgeState::Estimated,
        },
    };

    if let Some(absence) = claim.absence {
        if absence == AbsenceClass::A3 && state.permits_number() {
            state = KnowledgeState::Known;
        } else {
            state = state.join(absence.state());
        }
    }

    if ev.facts.straddles
        || matches!(
            &claim.uu,
            Some(UuTerm::FlipMargin(fm)) if matches!(fm.bound(), FlipBound::Unbounded)
        )
    {
        state = state.join(KnowledgeState::Indeterminate);
    }

    if ev.facts.conflicted {
        state = state.join(KnowledgeState::Conflicted);
    }

    let landbase_superseded = ev
        .facts
        .landbase
        .is_some_and(|current| claim.support.landbase != Some(current));
    if ev.facts.expires.is_some_and(|exp| exp <= at.as_of)
        || landbase_superseded
        || ev.facts.source_revised
    {
        state = state.join(KnowledgeState::Stale);
    }

    if ev.facts.rows == RowState::NotObservable
        || matches!(claim.absence, Some(AbsenceClass::A0 | AbsenceClass::A1))
        || matches!(claim.support.space, SpatialSupport::FuzzedPoint(_))
    {
        state = state.join(KnowledgeState::NotObservable);
    }

    if !ev.facts.applicable {
        state = state.join(KnowledgeState::NotApplicable);
    }

    if ev.facts.rows == RowState::Redacted || claim.confidentiality.tier == LabelTier::Mnpi {
        state = KnowledgeState::Redacted;
    }

    // NL-5: conjunction never yields a state of lower precedence than any input.
    for inp in inputs {
        state = state.join(inp.state());
    }

    // NL-3: Authority derives solely from VerifiedHumanAct; never raises class or colour.
    let attestations: Vec<HumanActId> = ev
        .acts
        .iter()
        .map(|a| a.act)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let authority = Authority {
        attested: !attestations.is_empty(),
        attestations,
    };

    Ok(ClaimAssessment {
        claim: claim.id,
        as_of: at.as_of,
        anchor: at.anchor,
        policy: at.policy,
        color,
        state,
        calibration,
        authority,
    })
}

/// Crate-private assessment path used exclusively by [`crate::derive::derive`]
/// (BD-050; INV-CLAIM-3). Separates Value/Selection inputs (NL-1 colour and
/// NL-4 Contract calibration meet) from all inputs (NL-5 state conjunction),
/// honours the transform's `EstimatorId` and `certified_enclosure`, and forces
/// `Estimated` for unstated-uncertainty conversion cards (§8.4).
#[allow(clippy::too_many_arguments)]
pub(crate) fn assess_derived(
    claim: &Claim,
    at: AssessAt,
    vs_inputs: &[&ClaimAssessment],
    all_inputs: &[&ClaimAssessment],
    ev: &AssessEvidence<'_>,
    transform_estimator: Option<EstimatorId>,
    certified_enclosure: Option<Interval<ExactQty>>,
    force_estimated_unstated: bool,
) -> Result<ClaimAssessment, Refusal> {
    claim.verify()?;

    for inp in all_inputs {
        if inp.as_of != at.as_of || inp.anchor != at.anchor || inp.policy != at.policy {
            return Err(
                Refusal::at(REF_110, "claim.assess.context_mismatch")
                    .expect("fixed usage refusal"),
            );
        }
    }

    // NL-8: reject any unbound/zero-digest calibration receipt with 232.
    let zero_rec = CalibRecordId(Digest32([0; 32]));
    for item in ev.calibration {
        if item.record == zero_rec {
            return Err(
                Refusal::at(REF_232, "claim.calibration.unbound_receipt")
                    .expect("fixed 232 refusal"),
            );
        }
    }

    let target_scope = claim_scope(claim);
    let mut hindcast_records: BTreeSet<CalibRecordId> = BTreeSet::new();
    let mut alarmed_scopes: BTreeSet<Digest32> = BTreeSet::new();
    for item in ev.calibration {
        match item.kind {
            CalibEvidenceKind::Hindcast => {
                hindcast_records.insert(item.record);
            }
            CalibEvidenceKind::DriftAlarm => {
                alarmed_scopes.insert(item.scope);
            }
            _ => {}
        }
    }

    let mut flag_set: BTreeSet<CalibrationFlag> = BTreeSet::new();
    let mut validated_datasets: BTreeSet<Digest32> = BTreeSet::new();
    for item in ev.calibration {
        let is_hindcast = hindcast_records.contains(&item.record);
        match item.kind {
            CalibEvidenceKind::ProspectiveReceipt => {
                if !is_hindcast {
                    flag_set.insert(CalibrationFlag::ProspectivelyEvaluated(item.record));
                }
            }
            CalibEvidenceKind::QuietMonitor => {
                flag_set.insert(CalibrationFlag::NoDetectedDrift(item.record));
            }
            CalibEvidenceKind::Crossing => {
                if !is_hindcast && let Some(baseline) = item.baseline {
                    flag_set.insert(CalibrationFlag::SkillDemonstrated {
                        record: item.record,
                        baseline,
                    });
                }
            }
            CalibEvidenceKind::WithinToleranceCert => {
                if !is_hindcast
                    && item.scope == target_scope
                    && !alarmed_scopes.contains(&item.scope)
                    && let Some(cert_digest) = item.certificate
                {
                    flag_set.insert(CalibrationFlag::WithinTolerance(item.record));
                    validated_datasets.insert(cert_digest);
                }
            }
            CalibEvidenceKind::DriftAlarm => {
                flag_set.insert(CalibrationFlag::DriftAlarm(item.record));
            }
            CalibEvidenceKind::Hindcast => {
                if let Some(split) = item.split {
                    flag_set.insert(CalibrationFlag::HindcastOnly { split });
                }
            }
        }
    }

    // NL-4: only Contract inherits calibration meet over Value/Selection inputs.
    let calibration: Vec<CalibrationFlag> =
        if flag_set.is_empty() && matches!(claim.family, MeasurandFamily::Contract { .. }) && !vs_inputs.is_empty() {
            let slices: Vec<&[CalibrationFlag]> =
                vs_inputs.iter().map(|i| i.calibration()).collect();
            calibration::meet(&slices)
        } else if flag_set.is_empty() {
            vec![CalibrationFlag::Uncalibrated]
        } else {
            flag_set.into_iter().collect()
        };

    // NL-1 Colour composition over Value/Selection inputs:
    let color = if force_estimated_unstated {
        Color::Estimated {
            estimator: transform_estimator
                .unwrap_or_else(|| EstimatorId::new("composed").expect("fixed estimator key")),
            dispersion: None,
        }
    } else if vs_inputs.is_empty() {
        Color::Estimated {
            estimator: transform_estimator
                .unwrap_or_else(|| EstimatorId::new("composed").expect("fixed estimator key")),
            dispersion: None,
        }
    } else {
        let input_colors: Vec<&Color> = vs_inputs.iter().map(|a| a.color()).collect();
        let all_verified = input_colors
            .iter()
            .all(|c| matches!(c, Color::Verified { .. }));
        let effective_enclosure = if claim.enclosure_certified() {
            certified_enclosure
        } else {
            None
        };
        if all_verified && effective_enclosure.is_none() && !validated_datasets.is_empty() {
            Color::Validated {
                regime: claim.validity.clone(),
                dataset: combine_datasets(&validated_datasets),
            }
        } else {
            let transform = TransformColor {
                estimator: transform_estimator,
                certified_enclosure: effective_enclosure,
            };
            match color::compose_all(&input_colors, &transform) {
                Ok(comp) => comp.into_color(),
                Err(_) => Color::Estimated {
                    estimator: EstimatorId::new("composed").expect("fixed estimator key"),
                    dispersion: None,
                },
            }
        }
    };

    // Nine-state derivation and NL-5 conjunction across ALL inputs (Audit included).
    let mut state = match &claim.repr {
        Representation::Refused(_) => KnowledgeState::Unknown,
        Representation::Interval(iv) if iv.kind() == IntervalKind::PartialIdentification => {
            KnowledgeState::Unknown
        }
        _ => match color {
            Color::Verified { .. } => KnowledgeState::Known,
            Color::Validated { .. } | Color::Estimated { .. } => KnowledgeState::Estimated,
        },
    };

    if let Some(absence) = claim.absence {
        if absence == AbsenceClass::A3 && state.permits_number() {
            state = KnowledgeState::Known;
        } else {
            state = state.join(absence.state());
        }
    }

    if ev.facts.straddles
        || matches!(
            &claim.uu,
            Some(UuTerm::FlipMargin(fm)) if matches!(fm.bound(), FlipBound::Unbounded)
        )
    {
        state = state.join(KnowledgeState::Indeterminate);
    }

    if ev.facts.conflicted {
        state = state.join(KnowledgeState::Conflicted);
    }

    let landbase_superseded = ev
        .facts
        .landbase
        .is_some_and(|current| claim.support.landbase != Some(current));
    if ev.facts.expires.is_some_and(|exp| exp <= at.as_of)
        || landbase_superseded
        || ev.facts.source_revised
    {
        state = state.join(KnowledgeState::Stale);
    }

    if ev.facts.rows == RowState::NotObservable
        || matches!(claim.absence, Some(AbsenceClass::A0 | AbsenceClass::A1))
        || matches!(claim.support.space, SpatialSupport::FuzzedPoint(_))
    {
        state = state.join(KnowledgeState::NotObservable);
    }

    if !ev.facts.applicable {
        state = state.join(KnowledgeState::NotApplicable);
    }

    if ev.facts.rows == RowState::Redacted || claim.confidentiality.tier == LabelTier::Mnpi {
        state = KnowledgeState::Redacted;
    }

    for inp in all_inputs {
        state = state.join(inp.state());
    }

    // NL-3: Authority derives solely from VerifiedHumanAct; never raises class or colour.
    let attestations: Vec<HumanActId> = ev
        .acts
        .iter()
        .map(|a| a.act)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let authority = Authority {
        attested: !attestations.is_empty(),
        attestations,
    };

    Ok(ClaimAssessment {
        claim: claim.id,
        as_of: at.as_of,
        anchor: at.anchor,
        policy: at.policy,
        color,
        state,
        calibration,
        authority,
    })
}

#[cfg(test)]
mod props;
#[cfg(test)]
mod tests;
