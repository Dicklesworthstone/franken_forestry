//! §11.4 envelope `epistemic` summary (`EpistemicFold`, `NoClaimFlags`) and
//! §11.5 guards G-ENV-1 (`FFOREST-REF-233`, exit 8, quarantined) and
//! G-NOCLAIM-1 (`FFOREST-REF-491`, exit 3) (BD-052).
//!
//! `fforest-claim::envelope_summary` is the sole definition of `NoClaimFlags`
//! (`fforest-cli::envelope` re-exports it in WP-09 / BD-303 and composes
//! `Epistemic = EpistemicFold + DataLaneProvenance`).
//!
//! `NoClaimFlags` is zero-sized with no fields and no setters:
//!
//! ```compile_fail
//! use fforest_claim::envelope_summary::NoClaimFlags;
//! let _ = NoClaimFlags { execution_authorized: true };
//! ```
//!
//! ```compile_fail
//! use fforest_claim::envelope_summary::NoClaimFlags;
//! let mut f = NoClaimFlags;
//! f.execution_authorized = true;
//! ```
//!
//! ```compile_fail
//! use fforest_claim::envelope_summary::NoClaimFlags;
//! let mut f = NoClaimFlags;
//! f.set_execution_authorized(true);
//! ```
//!
//! `FoldInputs` requires an explicit `active_ceiling` (no `Default`):
//!
//! ```compile_fail
//! use fforest_claim::envelope_summary::FoldInputs;
//! let _ = FoldInputs::default();
//! ```

pub mod noclaim;
pub use noclaim::{
    AllowlistLoadError, BANNED_ENTRIES, NOCLAIM_TEMPLATE_DIGEST_DOMAIN, NoClaimAllowlist,
    NoClaimPhrase, NoClaimTemplate, SystemText, TextSegment, lint_template, lint_text,
    nfc_case_fold, normalize_nfc,
};

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, WorldKind};
use fforest_core::refusal::{REF_233, Refusal};
use fforest_core::time::{ForestTime, TimeInterval};
use fforest_core::units::{Color, EvidenceClass, Interval, Ratio};

pub use fforest_core::refusal::CeilingId;
pub use fforest_core::units::FamilyKind;

use crate::claim::assess::{ClaimAssessment, claim_scope};
use crate::claim::calibration::CalibrationFlag;
use crate::claim::color::{self, TransformColor};
use crate::claim::evidence;
use crate::claim::representation::Representation;
use crate::claim::state::{AbsenceClass, KnowledgeState};
use crate::claim::Claim;
use crate::guards::uu::{DecisionUse, check_uu};
use crate::measurand::MeasurandFamily;
use crate::uu::{FloorTable, RefClassRegistry, UuTerm, default_h_min};

/// Frozen §11.4 disclaimer text printed by every report.
pub const DISCLAIMER: &str = "This output makes no execution authorization, regulatory compliance, certification conformance, carbon verification, consultation adequacy or inventory disclosure claim.";

/// The six frozen §11.4 / ADR-GUARD-04 no-claim flag keys in exact FMT-ENV-1
/// declaration order.
pub const FLAG_KEYS: [&str; 6] = [
    "execution_authorized",
    "regulatory_compliance_claim",
    "certification_conformance_claim",
    "carbon_verification_claim",
    "consultation_adequacy_claim",
    "inventory_disclosure_claim",
];

/// Domain-separated BLAKE3 context for [`CalCertScope`] (B3D-WP-08-48).
pub const CALCERT_SCOPE_DOMAIN: &str = "FMT-CALCERT-1/scope";

/// Sealer separation probe input (B3D-WP-01b-12; `None` or `Absent` reports
/// `NonDecisionReason::Unsealed`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SealerState {
    Separated,
    Absent,
}

/// Distinct UU-term kinds in §11.4 declaration order.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum UuKind {
    RefClass,
    CatchAll,
    FlipMargin,
    NotDecisionRelevant,
}

impl UuKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RefClass => "RefClass",
            Self::CatchAll => "CatchAll",
            Self::FlipMargin => "FlipMargin",
            Self::NotDecisionRelevant => "NotDecisionRelevant",
        }
    }

    pub fn of_term(term: &UuTerm) -> Self {
        match term {
            UuTerm::RefClass { .. } => Self::RefClass,
            UuTerm::CatchAll { .. } => Self::CatchAll,
            UuTerm::FlipMargin(_) => Self::FlipMargin,
            UuTerm::NotDecisionRelevant { .. } => Self::NotDecisionRelevant,
        }
    }
}

/// Distinct calibration-flag kinds in §11.4 declaration order.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CalibKind {
    ProspectivelyEvaluated,
    NoDetectedDrift,
    WithinTolerance,
    SkillDemonstrated,
    Uncalibrated,
    DriftAlarm,
    HindcastOnly,
    NotCalibratable,
}

impl CalibKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ProspectivelyEvaluated => "ProspectivelyEvaluated",
            Self::NoDetectedDrift => "NoDetectedDrift",
            Self::WithinTolerance => "WithinTolerance",
            Self::SkillDemonstrated => "SkillDemonstrated",
            Self::Uncalibrated => "Uncalibrated",
            Self::DriftAlarm => "DriftAlarm",
            Self::HindcastOnly => "HindcastOnly",
            Self::NotCalibratable => "NotCalibratable",
        }
    }

    pub fn of_flag(flag: &CalibrationFlag) -> Self {
        match flag {
            CalibrationFlag::ProspectivelyEvaluated(_) => Self::ProspectivelyEvaluated,
            CalibrationFlag::NoDetectedDrift(_) => Self::NoDetectedDrift,
            CalibrationFlag::WithinTolerance(_) => Self::WithinTolerance,
            CalibrationFlag::SkillDemonstrated { .. } => Self::SkillDemonstrated,
            CalibrationFlag::Uncalibrated => Self::Uncalibrated,
            CalibrationFlag::DriftAlarm(_) => Self::DriftAlarm,
            CalibrationFlag::HindcastOnly { .. } => Self::HindcastOnly,
            CalibrationFlag::NotCalibratable { .. } => Self::NotCalibratable,
        }
    }
}

/// Every condition that prevents `decision_grade = true` (§11.4 declaration
/// order; snake_case in FMT-ENV-1).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum NonDecisionReason {
    WorldNotReal,
    EmptyData,
    StateNotUsable,
    UuMissing,
    ClassTooWeak,
    CalibrationInadmissible,
    AboveCeiling,
    Unsealed,
}

impl NonDecisionReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WorldNotReal => "world_not_real",
            Self::EmptyData => "empty_data",
            Self::StateNotUsable => "state_not_usable",
            Self::UuMissing => "uu_missing",
            Self::ClassTooWeak => "class_too_weak",
            Self::CalibrationInadmissible => "calibration_inadmissible",
            Self::AboveCeiling => "above_ceiling",
            Self::Unsealed => "unsealed",
        }
    }
}

/// Content-addressed FMT-CALCERT-1 calibration scope digest (B3D-WP-08-48):
/// `BLAKE3 derive_key("FMT-CALCERT-1/scope")` over canonical P-8
/// `{"horizon": [lo, hi], "metrics": [ascending digests], "population": ..., "segment": ...}`.
///
/// Exact digest equality only; never matches a subset of metrics.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CalCertScope(pub Digest32);

impl CalCertScope {
    /// Compute the canonical scope digest for `(horizon, metrics, population, segment)`.
    /// Metrics are sorted ascending and deduplicated before hashing so
    /// reordering metrics produces an identical digest, while changing any
    /// field or omitting a metric produces a different digest.
    pub fn compute(
        horizon: Interval<ForestTime>,
        metrics: &[Digest32],
        population: Digest32,
        segment: Digest32,
    ) -> Self {
        let sorted_metrics: Vec<Value> = metrics
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|m| m.to_value())
            .collect();
        let preimage = canonical::encode(&obj([
            ("horizon", horizon.to_value()),
            ("metrics", Value::Array(sorted_metrics)),
            ("population", population.to_value()),
            ("segment", segment.to_value()),
        ]))
        .expect("CalCertScope P-8 preimage always encodes");
        Self(Digest32::derive(CALCERT_SCOPE_DOMAIN, &preimage))
    }

    /// Convenience constructor accepting a half-open [`TimeInterval`] horizon.
    pub fn compute_interval(
        horizon: TimeInterval,
        metrics: &[Digest32],
        population: Digest32,
        segment: Digest32,
    ) -> Self {
        let closed = Interval::new(horizon.start(), horizon.end())
            .expect("valid TimeInterval has start < end");
        Self::compute(closed, metrics, population, segment)
    }

    pub const fn digest(self) -> Digest32 {
        self.0
    }
}

/// Deterministic required [`CalCertScope`] derived from a claim's valid
/// horizon, calibration metric (`claim_scope`), population, and support
/// segment.
pub fn claim_required_cal_scope(claim: &Claim) -> CalCertScope {
    let population = match &claim.repr {
        Representation::Interval(iv) => iv.metadata().population,
        _ => claim.subject.0,
    };
    let segment = Digest32::derive(
        "FMT-CALCERT-1/segment",
        &canonical::to_bytes(&claim.support).expect("validated support encodes"),
    );
    CalCertScope::compute(claim.time.valid, &[claim_scope(claim)], population, segment)
}

/// Typed fold inputs (B3D-WP-01b-12). Deliberately has no `Default` because
/// `active_ceiling` is required. Each `None` folds fail-closed to its most
/// restrictive value:
/// - `ceiling_allows: None | Some(false)` -> `AboveCeiling`
/// - `within_tolerance: None` -> strips `WithinTolerance` from `calibration`
///   and adds `CalibrationInadmissible`
/// - `sealer: None | Some(SealerState::Absent)` -> `Unsealed`
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FoldInputs {
    pub active_ceiling: CeilingId,
    pub ceiling_allows: Option<bool>,
    pub within_tolerance: Option<CalCertScope>,
    pub sealer: Option<SealerState>,
}

/// §11.4 envelope epistemic fold (every `Epistemic` field except trailing
/// `provenance`, which BD-303 appends in `fforest-cli::envelope`; B3D-WP-01b-11).
#[derive(Clone, Debug, PartialEq)]
pub struct EpistemicFold {
    pub decision_grade: bool,
    pub active_claim_ceiling: CeilingId,
    pub non_decision_reasons: Vec<NonDecisionReason>,
    pub weakest_class: EvidenceClass,
    pub weakest_color: Option<Color>,
    pub states: Vec<KnowledgeState>,
    pub uu: Vec<UuKind>,
    pub calibration: Vec<CalibKind>,
    pub families: Vec<FamilyKind>,
    pub absence: Vec<AbsenceClass>,
}

fn family_kind_of(family: &MeasurandFamily) -> FamilyKind {
    match family {
        MeasurandFamily::World => FamilyKind::World,
        MeasurandFamily::Contract { .. } => FamilyKind::Contract,
        MeasurandFamily::Counterfactual { .. } => FamilyKind::Counterfactual,
        MeasurandFamily::PopulationEffect { .. } => FamilyKind::PopulationEffect,
        MeasurandFamily::ModelContrast { .. } => FamilyKind::ModelContrast,
    }
}

fn state_decl_order(s: KnowledgeState) -> u8 {
    match s {
        KnowledgeState::Known => 0,
        KnowledgeState::Estimated => 1,
        KnowledgeState::Unknown => 2,
        KnowledgeState::Conflicted => 3,
        KnowledgeState::Stale => 4,
        KnowledgeState::NotObservable => 5,
        KnowledgeState::Redacted => 6,
        KnowledgeState::Indeterminate => 7,
        KnowledgeState::NotApplicable => 8,
    }
}

fn absence_decl_order(a: AbsenceClass) -> u8 {
    match a {
        AbsenceClass::A0 => 0,
        AbsenceClass::A1 => 1,
        AbsenceClass::A2 => 2,
        AbsenceClass::A3 => 3,
        AbsenceClass::A4 => 4,
    }
}

fn evidence_variant_name(c: &EvidenceClass) -> &'static str {
    match c {
        EvidenceClass::Measured => "Measured",
        EvidenceClass::Derived => "Derived",
        EvidenceClass::ModelledCalibrated => "ModelledCalibrated",
        EvidenceClass::ModelledUncalibrated => "ModelledUncalibrated",
        EvidenceClass::Transferred { .. } => "Transferred",
        EvidenceClass::Elicited => "Elicited",
        EvidenceClass::Assumed => "Assumed",
        EvidenceClass::Assertion => "Assertion",
    }
}

fn color_variant_name(c: &Color) -> &'static str {
    match c {
        Color::Verified { .. } => "Verified",
        Color::Validated { .. } => "Validated",
        Color::Estimated { .. } => "Estimated",
    }
}

fn push_json_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn push_str_array(out: &mut String, items: impl IntoIterator<Item = &'static str>) {
    out.push('[');
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_json_str(out, item);
    }
    out.push(']');
}

impl EpistemicFold {
    /// Encode in exact FMT-ENV-1 (§11.4 / §29.6) declaration key order,
    /// without a `provenance` key (BD-303 adds `provenance`).
    pub fn to_env_json(&self) -> Vec<u8> {
        let mut out = String::with_capacity(256);
        out.push_str("{\"decision_grade\":");
        out.push_str(if self.decision_grade { "true" } else { "false" });
        out.push_str(",\"active_claim_ceiling\":");
        push_json_str(&mut out, self.active_claim_ceiling.as_str());
        out.push_str(",\"non_decision_reasons\":");
        push_str_array(
            &mut out,
            self.non_decision_reasons.iter().map(|r| r.as_str()),
        );
        out.push_str(",\"weakest_class\":");
        push_json_str(&mut out, evidence_variant_name(&self.weakest_class));
        out.push_str(",\"weakest_color\":");
        match &self.weakest_color {
            Some(c) => push_json_str(&mut out, color_variant_name(c)),
            None => out.push_str("null"),
        }
        out.push_str(",\"states\":");
        push_str_array(&mut out, self.states.iter().map(|s| s.as_str()));
        out.push_str(",\"uu\":");
        push_str_array(&mut out, self.uu.iter().map(|u| u.as_str()));
        out.push_str(",\"calibration\":");
        push_str_array(&mut out, self.calibration.iter().map(|c| c.as_str()));
        out.push_str(",\"families\":");
        push_str_array(&mut out, self.families.iter().map(|f| f.as_str()));
        out.push_str(",\"absence\":");
        push_str_array(
            &mut out,
            self.absence.iter().map(|a| match a {
                AbsenceClass::A0 => "A0",
                AbsenceClass::A1 => "A1",
                AbsenceClass::A2 => "A2",
                AbsenceClass::A3 => "A3",
                AbsenceClass::A4 => "A4",
            }),
        );
        out.push('}');
        out.into_bytes()
    }
}

fn uu_admissible_basic(claim: &Claim) -> bool {
    let Some(term) = claim.uu.as_ref() else {
        return false;
    };
    match term {
        UuTerm::RefClass { eps, .. } => *eps > Ratio::ZERO && *eps < Ratio::ONE,
        UuTerm::CatchAll { h0 } => *h0 >= default_h_min() && *h0 < Ratio::ONE,
        UuTerm::FlipMargin(_) | UuTerm::NotDecisionRelevant { .. } => true,
    }
}

fn is_above_assumed(class: &EvidenceClass) -> bool {
    !matches!(class, EvidenceClass::Assertion | EvidenceClass::Assumed)
}

fn compose_weakest_color(colors: &[&Color]) -> Option<Color> {
    if colors.is_empty() {
        return None;
    }
    if colors.len() == 1 {
        return Some(colors[0].clone());
    }
    // If every claim is Verified, preserve a Verified enclosure (or fold cleanly
    // through NL-1 compose_all). Using the weakest Verified enclosure keeps
    // permutation invariance and never ranks above any operand.
    let certified_enclosure = colors
        .iter()
        .filter_map(|c| match c {
            Color::Verified { enclosure } => Some(*enclosure),
            _ => None,
        })
        .next();
    let tf = TransformColor {
        estimator: None,
        certified_enclosure,
    };
    match color::compose_all(colors, &tf) {
        Ok(comp) => Some(comp.into_color()),
        Err(_) => Some(Color::Estimated {
            estimator: fforest_core::ids::EstimatorId::new("composed")
                .expect("fixed estimator key"),
            dispersion: None,
        }),
    }
}

/// Compute the §11.4 / INV-ENV-2 epistemic fold over `data` in `world` under
/// `inputs` (B3D-WP-01b-11, B3D-WP-01b-12).
///
/// The summary never overstates `data`, is invariant to permutations of `data`,
/// and fails closed on every `None` fold input.
pub fn summarize(
    data: &[(&Claim, &ClaimAssessment)],
    world: &WorldKind,
    inputs: &FoldInputs,
) -> EpistemicFold {
    summarize_internal(data, world, inputs, None, None)
}

/// Same as [`summarize`], matching `inputs.within_tolerance` against an
/// explicit required [`CalCertScope`] (B3D-WP-08-48 exact digest equality; no
/// subset match).
pub fn summarize_for_scope(
    data: &[(&Claim, &ClaimAssessment)],
    world: &WorldKind,
    inputs: &FoldInputs,
    required_scope: CalCertScope,
) -> EpistemicFold {
    summarize_internal(data, world, inputs, Some(required_scope), None)
}

/// Full checked fold also running BD-048's G-UU guard against a supplied
/// `(RefClassRegistry, FloorTable, DecisionUse)`.
pub fn summarize_checked(
    data: &[(&Claim, &ClaimAssessment)],
    world: &WorldKind,
    inputs: &FoldInputs,
    required_scope: Option<CalCertScope>,
    uu_check: (&RefClassRegistry, &FloorTable, &DecisionUse),
) -> EpistemicFold {
    summarize_internal(data, world, inputs, required_scope, Some(uu_check))
}

fn summarize_internal(
    data: &[(&Claim, &ClaimAssessment)],
    world: &WorldKind,
    inputs: &FoldInputs,
    explicit_scope: Option<CalCertScope>,
    uu_check: Option<(&RefClassRegistry, &FloorTable, &DecisionUse)>,
) -> EpistemicFold {
    let mut reasons = BTreeSet::new();

    if !matches!(world, WorldKind::Real { .. }) {
        reasons.insert(NonDecisionReason::WorldNotReal);
    }
    if inputs.ceiling_allows != Some(true) {
        reasons.insert(NonDecisionReason::AboveCeiling);
    }
    if inputs.sealer != Some(SealerState::Separated) {
        reasons.insert(NonDecisionReason::Unsealed);
    }

    if data.is_empty() {
        reasons.insert(NonDecisionReason::EmptyData);
        return EpistemicFold {
            decision_grade: false,
            active_claim_ceiling: inputs.active_ceiling.clone(),
            non_decision_reasons: reasons.into_iter().collect(),
            weakest_class: EvidenceClass::Assertion,
            weakest_color: None,
            states: Vec::new(),
            uu: Vec::new(),
            calibration: Vec::new(),
            families: Vec::new(),
            absence: Vec::new(),
        };
    }

    let weakest_class = evidence::meet_all(data.iter().map(|(c, _)| c.evidence()))
        .expect("non-empty data has evidence meet");

    let mut colors: Vec<&Color> = data.iter().map(|(_, a)| a.color()).collect();
    // Sort input colour references by canonical P-8 bytes so Verified enclosure
    // selection is strictly invariant under permutations of `data`.
    colors.sort_by_key(|c| canonical::to_bytes(*c).unwrap_or_default());
    let weakest_color = compose_weakest_color(&colors);

    let mut state_set: BTreeMap<u8, KnowledgeState> = BTreeMap::new();
    let mut uu_set: BTreeSet<UuKind> = BTreeSet::new();
    let mut calib_set: BTreeSet<CalibKind> = BTreeSet::new();
    let mut family_set: BTreeSet<FamilyKind> = BTreeSet::new();
    let mut absence_set: BTreeMap<u8, AbsenceClass> = BTreeMap::new();

    for (claim, assessment) in data {
        assert_eq!(
            assessment.claim(),
            claim.id,
            "summarize requires each ClaimAssessment to match its Claim.id"
        );

        let st = assessment.state();
        state_set.insert(state_decl_order(st), st);
        if !st.permits_number() {
            reasons.insert(NonDecisionReason::StateNotUsable);
        }

        if !is_above_assumed(claim.evidence()) {
            reasons.insert(NonDecisionReason::ClassTooWeak);
        }

        if let Some(term) = claim.uu.as_ref() {
            uu_set.insert(UuKind::of_term(term));
        }
        let uu_ok = match uu_check {
            Some((reg, floors, use_)) => check_uu(claim, &[], use_, reg, floors).is_ok(),
            None => uu_admissible_basic(claim),
        };
        if !uu_ok {
            reasons.insert(NonDecisionReason::UuMissing);
        }

        // Calibration scope matching (B3D-WP-01b-12, B3D-WP-08-48):
        // FlipMargin NEVER substitutes for a scope-matching WithinTolerance certificate.
        let required = explicit_scope.unwrap_or_else(|| claim_required_cal_scope(claim));
        let cert_matches = inputs.within_tolerance == Some(required);
        let has_disqualifying_flag = assessment.calibration().iter().any(|f| {
            matches!(
                f,
                CalibrationFlag::DriftAlarm(_)
                    | CalibrationFlag::HindcastOnly { .. }
                    | CalibrationFlag::NotCalibratable { .. }
            )
        });
        if !cert_matches || has_disqualifying_flag {
            reasons.insert(NonDecisionReason::CalibrationInadmissible);
        }

        let mut claim_calibs = Vec::new();
        for flag in assessment.calibration() {
            let kind = CalibKind::of_flag(flag);
            // B3D-WP-01b-12: no matching certificate -> no WithinTolerance in calibration.
            if kind == CalibKind::WithinTolerance && !cert_matches {
                continue;
            }
            claim_calibs.push(kind);
        }
        if claim_calibs.is_empty() {
            calib_set.insert(CalibKind::Uncalibrated);
        } else {
            for k in claim_calibs {
                calib_set.insert(k);
            }
        }

        family_set.insert(family_kind_of(&claim.family));

        if let Some(abs) = claim.absence {
            absence_set.insert(absence_decl_order(abs), abs);
        }
    }

    let non_decision_reasons: Vec<NonDecisionReason> = reasons.into_iter().collect();
    let decision_grade = non_decision_reasons.is_empty();

    EpistemicFold {
        decision_grade,
        active_claim_ceiling: inputs.active_ceiling.clone(),
        non_decision_reasons,
        weakest_class,
        weakest_color,
        states: state_set.into_values().collect(),
        uu: uu_set.into_iter().collect(),
        calibration: calib_set.into_iter().collect(),
        families: family_set.into_iter().collect(),
        absence: absence_set.into_values().collect(),
    }
}

// ---------------------------------------------------------------------------
// Zero-sized NoClaimFlags & G-ENV-1 (FFOREST-REF-233, exit 8, quarantined)
// ---------------------------------------------------------------------------

/// Zero-sized unit struct representing the six frozen §11.4 no-claim flags
/// (INV-ENV-1, ADR-GUARD-04).
///
/// Sole owner: `fforest-claim::envelope_summary`. Has no fields, no
/// constructor arguments, and no setters; always encodes all six keys as
/// `false` in §11.4 / §29.6 declaration order.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct NoClaimFlags;

impl NoClaimFlags {
    /// Encode all six flags as `false` in exact §11.4 / §29.6 declaration order.
    pub fn encode_json(&self) -> Vec<u8> {
        let mut out = String::with_capacity(220);
        out.push('{');
        for (i, key) in FLAG_KEYS.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            push_json_str(&mut out, key);
            out.push_str(":false");
        }
        out.push('}');
        out.into_bytes()
    }
}

/// Quarantined G-ENV-1 refusal carrying `FFOREST-REF-233` (exit 8) and
/// `quarantined = true` so callers never forward received `data`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuarantinedFlagViolation {
    pub refusal: Refusal,
    pub quarantined: bool,
}

fn refuse_233(detail: &str) -> Refusal {
    Refusal::at(REF_233, format!("envelope.flags.{detail}")).expect("registered 233 refusal")
}

/// Minimal strict std-only JSON parser for the `flags` object (accepts
/// FMT-ENV-1 declaration key order as well as arbitrary whitespace/order,
/// rejecting duplicate keys, unknown keys, missing keys, non-boolean values,
/// any `true` value, or trailing bytes with `FFOREST-REF-233`, exit 8).
struct FlagParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> FlagParser<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\r' | b'\n')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn consume(&mut self, expected: u8) -> bool {
        if self.peek() == Some(expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn parse_string(&mut self) -> Result<String, Refusal> {
        if !self.consume(b'"') {
            return Err(refuse_233("expected_string"));
        }
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => return Err(refuse_233("unexpected_escape")),
                c if c < 0x20 || !c.is_ascii() => return Err(refuse_233("invalid_key_char")),
                c => out.push(char::from(c)),
            }
        }
        Err(refuse_233("unterminated_string"))
    }

    fn parse_false(&mut self) -> Result<(), Refusal> {
        self.skip_ws();
        if self.bytes[self.pos..].starts_with(b"false") {
            self.pos += 5;
            Ok(())
        } else if self.bytes[self.pos..].starts_with(b"true") {
            Err(refuse_233("true_flag"))
        } else {
            Err(refuse_233("non_boolean"))
        }
    }
}

/// G-ENV-1 (§11.5): decode and verify a received envelope's `flags` JSON
/// object.
///
/// Requires all six frozen [`FLAG_KEYS`], zero unknown or duplicate keys, and
/// every value strictly `false`. Any violation returns `FFOREST-REF-233`
/// (exit 8) indicating the received output must be quarantined.
pub fn check_received_flags(bytes: &[u8]) -> Result<NoClaimFlags, Refusal> {
    let mut p = FlagParser::new(bytes);
    p.skip_ws();
    if !p.consume(b'{') {
        return Err(refuse_233("expected_object"));
    }
    let mut seen = BTreeSet::new();
    p.skip_ws();
    if !p.consume(b'}') {
        loop {
            p.skip_ws();
            let key = p.parse_string()?;
            if !FLAG_KEYS.contains(&key.as_str()) {
                return Err(refuse_233("unknown_key"));
            }
            if !seen.insert(key) {
                return Err(refuse_233("duplicate_key"));
            }
            p.skip_ws();
            if !p.consume(b':') {
                return Err(refuse_233("expected_colon"));
            }
            p.parse_false()?;
            p.skip_ws();
            if p.consume(b',') {
                continue;
            }
            if p.consume(b'}') {
                break;
            }
            return Err(refuse_233("malformed_object"));
        }
    }
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return Err(refuse_233("trailing_bytes"));
    }
    if seen.len() != FLAG_KEYS.len() {
        return Err(refuse_233("missing_key"));
    }
    Ok(NoClaimFlags)
}

/// Same as [`check_received_flags`], returning an explicit
/// [`QuarantinedFlagViolation`] (`quarantined: true`, exit 8) on failure.
pub fn check_received_flags_quarantined(
    bytes: &[u8],
) -> Result<NoClaimFlags, QuarantinedFlagViolation> {
    check_received_flags(bytes).map_err(|refusal| QuarantinedFlagViolation {
        refusal,
        quarantined: true,
    })
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub mod fold_props;
