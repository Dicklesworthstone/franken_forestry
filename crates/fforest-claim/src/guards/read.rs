//! §7.5 claim-read guards G-EXEC, G-AOA, G-WORLD, ADR-CLAIM-05 source
//! independence (236) and ADR-CLAIM-09 joint difference (215) (BD-051).
//!
//! No I/O, no ambient clocks, no world fallback. All refusal codes and exit
//! codes come from `fforest-core::refusal` (`registries/refusals.toml`).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{
    AnchorRef, AoaId, ClaimId, Digest32, DocRef, IdRow, Sha256, SourceId, TenantId,
    TruthCommitment, WorldId, WorldKind, expect_kind, parse_typed, resolve_digest_prefix,
};
use fforest_core::money::wide::{WideFrac, WideInt, WorkBudget};
use fforest_core::refusal::{
    REF_102, REF_105, REF_109, REF_110, REF_113, REF_212, REF_236, Refusal,
};
use fforest_core::units::{
    DistSpec, EvidenceClass, ExactQty, MeasUnit, QuantityKind, Ratio, RuleEditionId,
};

use crate::claim::assess::ClaimAssessment;
use crate::claim::card::ClaimCard;
use crate::claim::interval::{IntervalEnds, IntervalKind};
use crate::claim::representation::Representation;
use crate::claim::state::KnowledgeState;
use crate::claim::{Claim, EdgeKind};
use crate::derive::check_world_join;
use crate::measurand::MeasurandFamily;

/// Dimensionless unit `1` in `registries/units.toml`.
const DIMENSIONLESS_UNIT: MeasUnit = MeasUnit(21);

/// Default work budget for exact interval difference comparisons.
const DIFF_WORK_BUDGET: u64 = 10_000;

/// Two-sided 95% normal quantile (`Phi^{-1}(0.975)`).
pub const NORMAL_Z_95: f64 = 1.959_963_984_540_054;

// ---------------------------------------------------------------------------
// G-EXEC (§7.5) and 211 NotObservable (number-demanding read)
// ---------------------------------------------------------------------------

/// Result of G-EXEC claim rendering (§7.5, B3D-WP-01a-48).
///
/// Non-usable states (`Unknown`, `Conflicted`, `Stale`, `NotObservable`,
/// `Redacted`, `Indeterminate`, `NotApplicable`) render strictly as
/// [`Rendered::State`] with no numeric field. G-EXEC raises no refusal of its
/// own; a `Refused` representation carries its existing [`Refusal`].
#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Rendered {
    Value(ClaimCard),
    State(KnowledgeState),
    Refused(Refusal),
}

impl Rendered {
    /// Canonical §10.6 P-8 `Value` projection of a G-EXEC render result.
    ///
    /// [`Rendered::State`] emits `{"state":"<snake_case>"}` with zero numeric
    /// fields so callers never accidentally parse a bare figure.
    pub fn to_value(&self) -> Value {
        match self {
            Self::Value(card) => canonical::from_bytes::<Value>(&card.p8_bytes())
                .expect("ClaimCard P-8 bytes decode as canonical Value"),
            Self::State(state) => obj([("state", Value::str(state.as_str()))]),
            Self::Refused(refusal) => obj([("refusal", refusal.to_value())]),
        }
    }

    /// True iff this render carries a numeric/usable [`ClaimCard`].
    pub const fn is_value(&self) -> bool {
        matches!(self, Self::Value(_))
    }
}

/// G-EXEC (§7.5): render a claim using its pre-computed BD-045
/// [`ClaimAssessment`]. Never recomputes state precedence.
///
/// - `Representation::Refused(r)` -> `Rendered::Refused(r.clone())`.
/// - `Known` or `Estimated` -> `Rendered::Value(ClaimCard::render(claim, assessment))`.
/// - Any of the seven non-usable states -> `Rendered::State(assessment.state())`.
pub fn render_value(claim: &Claim, assessment: &ClaimAssessment) -> Rendered {
    assert_eq!(
        assessment.claim(),
        claim.id,
        "render_value requires assessment matching claim.id"
    );
    if let Representation::Refused(refusal) = &claim.repr {
        return Rendered::Refused(refusal.clone());
    }
    if assessment.state().permits_number() {
        Rendered::Value(ClaimCard::render(claim, assessment))
    } else {
        Rendered::State(assessment.state())
    }
}

/// Number-demanding read (`--require number` semantics, §7.5).
///
/// Unlike ordinary G-EXEC rendering, demanding a number on a `NotObservable`
/// claim refuses `FFOREST-REF-211` (exit 3) with `observing_effort` in
/// `fix_hint`. A `Redacted` claim refuses `FFOREST-REF-216` (exit 3), a
/// `Refused` representation returns its carried refusal, and any other
/// non-usable state refuses `FFOREST-REF-104` (exit 3).
pub fn require_number(
    claim: &Claim,
    assessment: &ClaimAssessment,
    observing_effort: &str,
    coarser_aggregate: &str,
    separating_measurement: &str,
) -> Result<ClaimCard, Refusal> {
    if assessment.claim() != claim.id {
        return Err(
            Refusal::at(REF_110, "guard.require_number.assessment_mismatch")
                .expect("registered 110 refusal"),
        );
    }
    if let Representation::Refused(refusal) = &claim.repr {
        return Err(refusal.clone());
    }
    match assessment.state() {
        KnowledgeState::Known | KnowledgeState::Estimated => {
            Ok(ClaimCard::render(claim, assessment))
        }
        KnowledgeState::NotObservable => {
            Refusal::not_observable(observing_effort).map_err(|_| {
                Refusal::at(REF_110, "guard.require_number.effort").expect("registered 110")
            })?;
            Err(Refusal::not_observable(observing_effort).expect("validated effort token"))
        }
        KnowledgeState::Redacted => Err(Refusal::redacted_input(coarser_aggregate).map_err(
            |_| Refusal::at(REF_110, "guard.require_number.aggregate").expect("registered 110"),
        )?),
        KnowledgeState::Unknown
        | KnowledgeState::Conflicted
        | KnowledgeState::Stale
        | KnowledgeState::Indeterminate
        | KnowledgeState::NotApplicable => {
            Err(Refusal::non_identifiable(separating_measurement).map_err(|_| {
                Refusal::at(REF_110, "guard.require_number.measurement").expect("registered 110")
            })?)
        }
    }
}

// ---------------------------------------------------------------------------
// G-AOA (§7.5, B3D-WP-01b-08; FFOREST-REF-212, exit 3)
// ---------------------------------------------------------------------------

/// Area-of-applicability verdict returned by an [`AoaSource`] (§7.5, §10.6,
/// B3D-WP-01b-08).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AoaVerdict {
    Inside,
    Outside,
    NoTrain,
}

/// Hook implemented by WP-08's §10.6 `Aoa` monitor (BD-274; B3D-WP-01b-08).
///
/// G-AOA fails closed: `None`, `Outside`, or `NoTrain` refuses `FFOREST-REF-212`
/// (exit 3); only `Inside` passes.
pub trait AoaSource {
    fn verdict(&self, aoa: AoaId) -> AoaVerdict;
}

fn exact_in_unit_interval(q: ExactQty) -> bool {
    if q.mantissa < 0 {
        return false;
    }
    let Some(pow10) = 10_i128.checked_pow(u32::from(q.scale)) else {
        return false;
    };
    q.mantissa <= pow10
}

/// True iff `claim` represents an absolute probability (rather than a contrast,
/// categorical label, refused payload, or physical unit such as mass/volume).
pub fn is_absolute_probability(claim: &Claim) -> bool {
    if matches!(claim.family, MeasurandFamily::ModelContrast { .. }) {
        return false;
    }
    match &claim.repr {
        Representation::Category(_) | Representation::Refused(_) => false,
        Representation::Closed(DistSpec::Bernoulli { .. } | DistSpec::Beta { .. }) => true,
        Representation::Closed(DistSpec::Uniform { lo, hi }) => {
            claim.measurand.kind == QuantityKind::Dimensionless
                && claim.qty.unit == DIMENSIONLESS_UNIT
                && *lo >= 0.0
                && *hi <= 1.0
        }
        Representation::Closed(DistSpec::Dirac { at, .. }) => {
            claim.measurand.kind == QuantityKind::Dimensionless
                && claim.qty.unit == DIMENSIONLESS_UNIT
                && exact_in_unit_interval(*at)
        }
        Representation::Closed(_) => {
            claim.measurand.kind == QuantityKind::Dimensionless
                && claim.qty.unit == DIMENSIONLESS_UNIT
        }
        Representation::Projected { value, .. } => {
            claim.measurand.kind == QuantityKind::Dimensionless
                && claim.qty.unit == DIMENSIONLESS_UNIT
                && exact_in_unit_interval(*value)
        }
        Representation::Interval(iv) => {
            if claim.measurand.kind != QuantityKind::Dimensionless
                || claim.qty.unit != DIMENSIONLESS_UNIT
            {
                return false;
            }
            match iv.ends() {
                IntervalEnds::Closed { lo, hi } => {
                    exact_in_unit_interval(lo) && exact_in_unit_interval(hi)
                }
                IntervalEnds::Lower(lo) => exact_in_unit_interval(lo),
                IntervalEnds::Upper(hi) => exact_in_unit_interval(hi),
            }
        }
        Representation::Quantiles(qs) => {
            claim.measurand.kind == QuantityKind::Dimensionless
                && claim.qty.unit == DIMENSIONLESS_UNIT
                && qs.iter().all(|(_, v)| *v >= 0.0 && *v <= 1.0)
        }
        Representation::Ensemble { .. } => {
            claim.measurand.kind == QuantityKind::Dimensionless
                && claim.qty.unit == DIMENSIONLESS_UNIT
        }
    }
}

/// G-AOA (§7.5, B3D-WP-01b-08): check a `Transferred { aoa }` absolute
/// probability against a caller-supplied [`AoaSource`].
///
/// Non-`Transferred` claims and non-probability transferred claims pass
/// unchecked. For a transferred absolute probability, missing source (`None`),
/// `Outside`, and `NoTrain` refuse `FFOREST-REF-212` (exit 3); only `Inside`
/// passes.
pub fn check_aoa(claim: &Claim, source: Option<&dyn AoaSource>) -> Result<(), Refusal> {
    let EvidenceClass::Transferred { aoa } = claim.evidence() else {
        return Ok(());
    };
    if !is_absolute_probability(claim) {
        return Ok(());
    }
    let Some(src) = source else {
        return Err(Refusal::at(REF_212, "aoa.no_source").expect("registered 212 refusal"));
    };
    match src.verdict(*aoa) {
        AoaVerdict::Inside => Ok(()),
        AoaVerdict::Outside => {
            Err(Refusal::at(REF_212, "aoa.outside").expect("registered 212 refusal"))
        }
        AoaVerdict::NoTrain => {
            Err(Refusal::at(REF_212, "aoa.no_train").expect("registered 212 refusal"))
        }
    }
}

// ---------------------------------------------------------------------------
// G-WORLD (§7.5, NL-10, B3D-FINAL-02; FFOREST-REF-114 exit 3, 110 exit 2)
// ---------------------------------------------------------------------------

/// How a consuming verb uses a claim (B3D-FINAL-02).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaimUse {
    /// Claim value is read/combined into the verb's quantities (G-WORLD fires).
    Combined,
    /// ClaimRef is cited only (e.g. `certify`'s `forecast_error` citation);
    /// not a G-WORLD join, so 114 never fires.
    CitedOnly,
}

/// G-WORLD (§7.5, B3D-FINAL-02): check `claim.world` against the consuming
/// verb's resolved world using BD-050's shared NL-10 table.
///
/// Returns `Ok(())` immediately for `ClaimUse::CitedOnly`. For `Combined`,
/// refuses `FFOREST-REF-114` (exit 3) with `where_` naming `world.kind`,
/// `world.instance`, or `world.tenant`.
pub fn check_world(
    claim: &Claim,
    verb_world: &WorldKind,
    use_: ClaimUse,
) -> Result<(), Refusal> {
    match use_ {
        ClaimUse::CitedOnly => Ok(()),
        ClaimUse::Combined => {
            check_world_join(&claim.world, verb_world)?;
            Ok(())
        }
    }
}

/// Known `Sim` world commitments and `Replay` anchors used to resolve
/// §28.4 CLI world identifiers without I/O.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WorldRoster {
    pub sim: Vec<(WorldId, TruthCommitment)>,
    pub replay: Vec<AnchorRef>,
}

/// Parse a §28.4 CLI world identifier (`sim:<W-…>`, `real:<TEN-…>`,
/// `shadow:<TEN-…>`, `shadow:syn-<W-…>`, `replay:<anchor>`) using BD-030's
/// typed-ID grammar (`parse_typed`, `expect_kind`, `resolve_digest_prefix`).
///
/// Any malformed scheme, unknown prefix, wrong typed-ID kind (e.g. `TEN-`
/// where `W-` is expected), ambiguous prefix, or unknown digest refuses
/// `FFOREST-REF-110` (exit 2).
pub fn parse_world_id(
    raw: &str,
    id_rows: &[IdRow],
    roster: &WorldRoster,
) -> Result<WorldKind, Refusal> {
    let usage = |loc: &str| Refusal::at(REF_110, loc).expect("registered 110 refusal");
    let Some((scheme, rest)) = raw.split_once(':') else {
        return Err(usage("world.id.scheme"));
    };
    if rest.is_empty() {
        return Err(usage("world.id.body"));
    }
    match scheme {
        "sim" => {
            let parsed = parse_typed(rest, id_rows).map_err(|_| usage("world.id.sim"))?;
            expect_kind(&parsed, "WorldId").map_err(|_| usage("world.id.kind"))?;
            let known: Vec<Digest32> = roster.sim.iter().map(|(w, _)| w.0).collect();
            let resolved = resolve_digest_prefix(&parsed.body, &known)
                .map_err(|_| usage("world.id.sim_unknown"))?;
            let (world, truth) = roster
                .sim
                .iter()
                .find(|(w, _)| w.0 == resolved)
                .ok_or_else(|| usage("world.id.sim_unknown"))?;
            Ok(WorldKind::Sim {
                world: *world,
                truth: truth.clone(),
            })
        }
        "real" => {
            let parsed = parse_typed(rest, id_rows).map_err(|_| usage("world.id.real"))?;
            expect_kind(&parsed, "TenantId").map_err(|_| usage("world.id.kind"))?;
            let tenant = TenantId::new(parsed.body).map_err(|_| usage("world.id.tenant"))?;
            Ok(WorldKind::Real { tenant })
        }
        "shadow" => {
            if let Some(world_token) = rest.strip_prefix("syn-") {
                let parsed =
                    parse_typed(world_token, id_rows).map_err(|_| usage("world.id.shadow_syn"))?;
                expect_kind(&parsed, "WorldId").map_err(|_| usage("world.id.kind"))?;
                let tenant = TenantId::new(format!("syn-{}", parsed.body))
                    .map_err(|_| usage("world.id.tenant"))?;
                Ok(WorldKind::Shadow { tenant })
            } else {
                let parsed = parse_typed(rest, id_rows).map_err(|_| usage("world.id.shadow"))?;
                expect_kind(&parsed, "TenantId").map_err(|_| usage("world.id.kind"))?;
                let tenant = TenantId::new(parsed.body).map_err(|_| usage("world.id.tenant"))?;
                Ok(WorldKind::Shadow { tenant })
            }
        }
        "replay" => {
            let known: Vec<Digest32> = roster
                .replay
                .iter()
                .map(|a| a.anchor().digest())
                .collect();
            let resolved = resolve_digest_prefix(rest, &known)
                .map_err(|_| usage("world.id.replay_unknown"))?;
            let as_of = roster
                .replay
                .iter()
                .find(|a| a.anchor().digest() == resolved)
                .ok_or_else(|| usage("world.id.replay_unknown"))?;
            Ok(WorldKind::Replay {
                as_of: as_of.clone(),
            })
        }
        _ => Err(usage("world.id.scheme")),
    }
}

// ---------------------------------------------------------------------------
// ADR-CLAIM-05 source independence guard (FFOREST-REF-236, exit 3; B3D-WP-01b-09)
// ---------------------------------------------------------------------------

/// Content-addressed external or CAS document root digest extracted from
/// `DocRef`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum DocDigest {
    Cas(Digest32),
    Sha256(Sha256),
}

/// Transitive `Value` and `Selection` ancestor roots of a claim (ADR-CLAIM-05).
/// `Audit`-only ancestors are excluded.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AncestorRoots {
    pub claims: BTreeSet<ClaimId>,
    pub docs: BTreeSet<DocDigest>,
    pub sources: BTreeSet<SourceId>,
}

impl AncestorRoots {
    pub fn extend_from(&mut self, other: &Self) {
        self.claims.extend(other.claims.iter().copied());
        self.docs.extend(other.docs.iter().copied());
        self.sources.extend(other.sources.iter().cloned());
    }
}

/// How the verification source `S` was selected (ADR-CLAIM-05).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SourceSelection {
    /// Chosen by a registered source-independence rule.
    RegisteredRule { rule: RuleEditionId },
    /// Chosen by the assertion's own session — always refused 236.
    AssertionSession { session: Digest32 },
}

/// Collect transitive `Value` and `Selection` ancestor roots (`ClaimId`s,
/// `DocRef` digests, and `Published` `SourceId`s) of `claim` from `graph`.
/// `Audit`-only edges are intentionally skipped (ADR-CLAIM-05).
pub fn collect_value_selection_roots(
    claim: &Claim,
    graph: &BTreeMap<ClaimId, &Claim>,
) -> AncestorRoots {
    let mut roots = AncestorRoots::default();
    let mut stack: Vec<&Claim> = vec![claim];
    while let Some(node) = stack.pop() {
        if !roots.claims.insert(node.id) {
            continue;
        }
        for doc in node.provenance.docs() {
            match doc {
                DocRef::Stored { cas, .. } => {
                    roots.docs.insert(DocDigest::Cas(*cas));
                }
                DocRef::ReferenceOnly { sha256, .. } => {
                    roots.docs.insert(DocDigest::Sha256(*sha256));
                }
            }
        }
        if let Some(vintage) = &node.time.vintage {
            roots.sources.insert(vintage.source.clone());
        }
        for edge in node.provenance.inline_edges() {
            if edge.kind == EdgeKind::Audit {
                continue;
            }
            if let Some(parent) = graph.get(&edge.input) {
                stack.push(parent);
            }
        }
    }
    roots
}

/// ADR-CLAIM-05 independence check (`FFOREST-REF-236`, exit 3; B3D-WP-01b-09).
///
/// Verification source `source` must:
/// 1. be selected by a registered rule (never by the assertion's session);
/// 2. have `Value` and `Selection` ancestor roots (`ClaimId`s, `DocRef`
///    digests, `SourceId`s) strictly disjoint from `assertion`'s roots.
pub fn check_independence(
    assertion: &Claim,
    source: &Claim,
    graph: &BTreeMap<ClaimId, &Claim>,
    selection: &SourceSelection,
    extra_assertion_roots: Option<&AncestorRoots>,
    extra_source_roots: Option<&AncestorRoots>,
) -> Result<(), Refusal> {
    match selection {
        SourceSelection::AssertionSession { .. } => {
            return Err(
                Refusal::at(REF_236, "independence.session_selected")
                    .expect("registered 236 refusal"),
            );
        }
        SourceSelection::RegisteredRule { rule } => {
            if rule.0.trim().is_empty() {
                return Err(
                    Refusal::at(REF_236, "independence.unregistered_rule")
                        .expect("registered 236 refusal"),
                );
            }
        }
    }

    if assertion.id == source.id {
        return Err(
            Refusal::at(REF_236, "independence.own_source").expect("registered 236 refusal"),
        );
    }

    let mut roots_a = collect_value_selection_roots(assertion, graph);
    if let Some(extra) = extra_assertion_roots {
        roots_a.extend_from(extra);
    }
    let mut roots_s = collect_value_selection_roots(source, graph);
    if let Some(extra) = extra_source_roots {
        roots_s.extend_from(extra);
    }

    if !roots_a.claims.is_disjoint(&roots_s.claims) {
        return Err(
            Refusal::at(REF_236, "independence.shared_claim").expect("registered 236 refusal"),
        );
    }
    if !roots_a.docs.is_disjoint(&roots_s.docs) {
        return Err(
            Refusal::at(REF_236, "independence.shared_doc").expect("registered 236 refusal"),
        );
    }
    if !roots_a.sources.is_disjoint(&roots_s.sources) {
        return Err(
            Refusal::at(REF_236, "independence.shared_source").expect("registered 236 refusal"),
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// ADR-CLAIM-09 joint difference guard (FFOREST-REF-215, exit 3; B3D-WP-01b-09)
// ---------------------------------------------------------------------------

/// Registered common-target error law for [`joint_difference`] (ADR-CLAIM-09).
#[derive(Clone, Debug, PartialEq)]
pub enum JointErrorLaw {
    /// Outward-rounded enclosure / deterministic interval difference only.
    EnclosureOnly,
    /// Exact determination with declared outward rounding tolerance `>= 0`.
    ExactDeclaredRounding { rounding_tolerance: f64 },
    /// Joint Gaussian common-target error law with variance
    /// `sigma_a^2 + sigma_b^2 - 2 * cov_ab` and two-sided critical value
    /// `z_alpha` (e.g. [`NORMAL_Z_95`] for 95% acceptance region).
    JointGaussian {
        sigma_a: f64,
        sigma_b: f64,
        cov_ab: f64,
        z_alpha: f64,
    },
    /// Paired common-target error draws `(e_a[r] - e_b[r])` preserving shared
    /// errors, skew, and heteroscedasticity, with two-sided false-conflict rate
    /// `alpha` in `(0, 1)`.
    PairedDraws { error_diffs: Vec<f64>, alpha: f64 },
    /// Explicit registered asymmetric acceptance region `[lo, hi]` for `a - b`.
    RegisteredRegion { lo: f64, hi: f64 },
    /// No error law or enclosure is quantified (e.g. unquantified assertion).
    Unquantified,
}

/// Outcome of [`joint_difference`] (ADR-CLAIM-09, B3D-WP-01b-09).
#[derive(Clone, Debug, PartialEq)]
pub enum ConflictVerdict {
    /// Difference is compatible with zero under the enclosure / acceptance law.
    Consistent {
        diff_lo: f64,
        diff_hi: f64,
        acceptance_region: Option<(f64, f64)>,
        false_conflict_rate: Option<f64>,
    },
    /// Conflict detected; carries `FFOREST-REF-215` naming both claim digests
    /// and opening a §24 reconciliation.
    Conflict(Refusal),
    /// Unquantified assertion or unresolved partial-identification range:
    /// stays unvalidated (never promoted to `Consistent`).
    Unvalidated { reason: &'static str },
}

/// Complementary error function `erfc(x)` for `x >= 0` (Abramowitz & Stegun
/// 7.1.26, max absolute error `< 1.5e-7`, std-only).
fn erfc_nonneg(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    poly * (-x * x).exp()
}

/// Internal binary64 helper for two-sided standard-normal tail probability.
fn normal_two_sided_p_f64(z_abs: f64) -> f64 {
    if !z_abs.is_finite() || z_abs <= 0.0 {
        return 1.0;
    }
    erfc_nonneg(z_abs / std::f64::consts::SQRT_2)
}

/// Two-sided standard-normal tail probability `P(|Z| >= z_abs) = erfc(z_abs / sqrt(2))`
/// taking a typed dimensionless [`Ratio`] (INV-UNIT-1).
pub fn normal_two_sided_p(z_abs: Ratio) -> f64 {
    normal_two_sided_p_f64(z_abs.as_f64())
}

fn gaussian_false_conflict_rate_f64(
    diff_threshold: f64,
    sigma_a: f64,
    sigma_b: f64,
    cov_ab: f64,
) -> Option<f64> {
    if !diff_threshold.is_finite()
        || diff_threshold < 0.0
        || !sigma_a.is_finite()
        || !sigma_b.is_finite()
        || !cov_ab.is_finite()
        || sigma_a < 0.0
        || sigma_b < 0.0
    {
        return None;
    }
    let var = sigma_a * sigma_a + sigma_b * sigma_b - 2.0 * cov_ab;
    if var < -1e-12 {
        return None;
    }
    let sd = var.max(0.0).sqrt();
    if sd == 0.0 {
        return Some(if diff_threshold > 0.0 { 0.0 } else { 1.0 });
    }
    Some(normal_two_sided_p_f64(diff_threshold / sd))
}

/// Exact two-sided Gaussian false-conflict rate at typed `diff_threshold`
/// under a [`JointErrorLaw::JointGaussian`] (`Var(a - b) = sigma_a^2 + sigma_b^2 - 2 * cov_ab`,
/// INV-UNIT-1).
pub fn gaussian_false_conflict_rate(
    diff_threshold: ExactQty,
    law: &JointErrorLaw,
) -> Option<f64> {
    match law {
        JointErrorLaw::JointGaussian {
            sigma_a,
            sigma_b,
            cov_ab,
            ..
        } => gaussian_false_conflict_rate_f64(
            exact_qty_to_f64(diff_threshold),
            *sigma_a,
            *sigma_b,
            *cov_ab,
        ),
        _ => None,
    }
}

fn exact_qty_to_wide(q: ExactQty, work: &mut WorkBudget) -> Result<WideFrac, Refusal> {
    let den = WideInt::from_u128(10)
        .pow(u128::from(q.scale), work)
        .map_err(|_| Refusal::at(REF_110, "reconcile.arithmetic").expect("registered 110"))?;
    WideFrac::new(WideInt::from_i128(q.mantissa), den, work)
        .map_err(|_| Refusal::at(REF_110, "reconcile.arithmetic").expect("registered 110"))
}

fn exact_qty_to_f64(q: ExactQty) -> f64 {
    (q.mantissa as f64) / 10_f64.powi(i32::from(q.scale))
}

/// Extract an exact closed interval `(lo, hi)` (as `ExactQty` when available)
/// and a point estimate for common-target comparison.
enum ClaimValueExtract {
    ExactInterval {
        lo: ExactQty,
        hi: ExactQty,
        partial_id: bool,
    },
    ExactPoint(ExactQty),
    FloatPoint(f64),
    Unresolved,
}

fn extract_value(claim: &Claim) -> ClaimValueExtract {
    match &claim.repr {
        Representation::Interval(iv) => match iv.ends() {
            IntervalEnds::Closed { lo, hi } => ClaimValueExtract::ExactInterval {
                lo,
                hi,
                partial_id: iv.kind() == IntervalKind::PartialIdentification,
            },
            IntervalEnds::Lower(_) | IntervalEnds::Upper(_) => ClaimValueExtract::Unresolved,
        },
        Representation::Projected { value, .. } => ClaimValueExtract::ExactPoint(*value),
        Representation::Closed(DistSpec::Dirac { at, .. }) => ClaimValueExtract::ExactPoint(*at),
        Representation::Closed(DistSpec::Normal { mu, .. }) => ClaimValueExtract::FloatPoint(*mu),
        Representation::Closed(DistSpec::StudentT { mu, .. }) => ClaimValueExtract::FloatPoint(*mu),
        Representation::Closed(DistSpec::Uniform { lo, hi }) => {
            ClaimValueExtract::FloatPoint(0.5 * (*lo + *hi))
        }
        Representation::Closed(DistSpec::Bernoulli { p }) => {
            ClaimValueExtract::FloatPoint((p.num() as f64) / (p.den() as f64))
        }
        Representation::Closed(DistSpec::Beta { a, b }) => {
            ClaimValueExtract::FloatPoint(*a / (*a + *b))
        }
        Representation::Closed(DistSpec::Gamma { k, theta }) => {
            ClaimValueExtract::FloatPoint(*k * *theta)
        }
        Representation::Closed(DistSpec::LogNormal { mu, sigma }) => {
            ClaimValueExtract::FloatPoint((*mu + 0.5 * *sigma * *sigma).exp())
        }
        Representation::Quantiles(qs) => {
            // Use the median (closest quantile to 0.5) if available.
            if let Some((_, v)) = qs
                .iter()
                .min_by(|(p1, _), (p2, _)| (p1 - 0.5).abs().total_cmp(&(p2 - 0.5).abs()))
            {
                ClaimValueExtract::FloatPoint(*v)
            } else {
                ClaimValueExtract::Unresolved
            }
        }
        Representation::Ensemble { .. }
        | Representation::Category(_)
        | Representation::Refused(_) => ClaimValueExtract::Unresolved,
    }
}

fn point_f64(ext: &ClaimValueExtract) -> Option<f64> {
    match ext {
        ClaimValueExtract::ExactInterval { lo, hi, .. } => {
            Some(0.5 * (exact_qty_to_f64(*lo) + exact_qty_to_f64(*hi)))
        }
        ClaimValueExtract::ExactPoint(q) => Some(exact_qty_to_f64(*q)),
        ClaimValueExtract::FloatPoint(v) => Some(*v),
        ClaimValueExtract::Unresolved => None,
    }
}

/// ADR-CLAIM-09 joint difference check (`FFOREST-REF-215`, exit 3; B3D-WP-01b-09).
///
/// Enforces matching world, subject/scope, unit, basis, measurand kind,
/// method edition, support, and valid time first. Then:
/// - If `law` is [`JointErrorLaw::Unquantified`], returns
///   [`ConflictVerdict::Unvalidated`].
/// - For [`JointErrorLaw::EnclosureOnly`], computes the exact interval
///   difference `[a_lo - b_hi, a_hi - b_lo]` using `WideFrac`: if zero is
///   strictly excluded (`diff_lo > 0` or `diff_hi < 0`), returns
///   `Conflict(Refusal::conflicted_sources(a.id.0, b.id.0))` (215, exit 3).
/// - For [`JointErrorLaw::ExactDeclaredRounding`], conflicts iff
///   `|a - b| > rounding_tolerance`.
/// - For [`JointErrorLaw::JointGaussian`], computes
///   `var = sigma_a^2 + sigma_b^2 - 2 * cov_ab`, threshold
///   `z_alpha * sqrt(var)`, and two-sided false-conflict rate at `|a - b|`;
///   conflicts iff `|a - b| > threshold`.
/// - For [`JointErrorLaw::PairedDraws`], computes the empirical two-sided
///   acceptance region `[q_{alpha/2}, q_{1 - alpha/2}]` from the paired error
///   draws (preserving shared errors, skew, and heteroscedasticity); conflicts
///   iff `a - b` lies outside `[q_lo, q_hi]`.
/// - For [`JointErrorLaw::RegisteredRegion`], conflicts iff `a - b` lies
///   outside `[lo, hi]`.
pub fn joint_difference(
    a: &Claim,
    b: &Claim,
    law: &JointErrorLaw,
) -> Result<ConflictVerdict, Refusal> {
    // 1. Match world, scope, unit, basis, measurand, edition, support, time.
    check_world_join(&a.world, &b.world)?;
    if a.subject != b.subject {
        return Err(
            Refusal::at(REF_110, "reconcile.scope_mismatch").expect("registered 110 refusal"),
        );
    }
    if a.measurand.bases != b.measurand.bases {
        return Err(
            Refusal::at(REF_105, "reconcile.basis_mismatch").expect("registered 105 refusal"),
        );
    }
    if a.qty.unit != b.qty.unit {
        return Err(
            Refusal::at(REF_109, "reconcile.unit_mismatch").expect("registered 109 refusal"),
        );
    }
    if a.measurand.kind != b.measurand.kind {
        return Err(
            Refusal::at(REF_102, "reconcile.measurand_mismatch").expect("registered 102 refusal"),
        );
    }
    if a.measurand.method != b.measurand.method {
        return Err(
            Refusal::at(REF_113, "reconcile.edition_mismatch").expect("registered 113 refusal"),
        );
    }
    if a.support != b.support {
        return Err(
            Refusal::at(REF_102, "reconcile.support_mismatch").expect("registered 102 refusal"),
        );
    }
    if a.time.valid != b.time.valid {
        return Err(
            Refusal::at(REF_102, "reconcile.time_mismatch").expect("registered 102 refusal"),
        );
    }

    let conflict_refusal = || {
        Refusal::conflicted_sources(a.id.0, b.id.0).expect("valid ClaimId digests produce 215")
    };

    if matches!(law, JointErrorLaw::Unquantified) {
        return Ok(ConflictVerdict::Unvalidated {
            reason: "unquantified_assertion",
        });
    }

    let ea = extract_value(a);
    let eb = extract_value(b);

    match law {
        JointErrorLaw::Unquantified => unreachable!(),
        JointErrorLaw::EnclosureOnly => {
            let ((a_lo, a_hi, a_pi), (b_lo, b_hi, b_pi)) = match (&ea, &eb) {
                (
                    ClaimValueExtract::ExactInterval {
                        lo: al,
                        hi: ah,
                        partial_id: api,
                    },
                    ClaimValueExtract::ExactInterval {
                        lo: bl,
                        hi: bh,
                        partial_id: bpi,
                    },
                ) => ((*al, *ah, *api), (*bl, *bh, *bpi)),
                (
                    ClaimValueExtract::ExactInterval {
                        lo: al,
                        hi: ah,
                        partial_id: api,
                    },
                    ClaimValueExtract::ExactPoint(bp),
                ) => ((*al, *ah, *api), (*bp, *bp, false)),
                (
                    ClaimValueExtract::ExactPoint(ap),
                    ClaimValueExtract::ExactInterval {
                        lo: bl,
                        hi: bh,
                        partial_id: bpi,
                    },
                ) => ((*ap, *ap, false), (*bl, *bh, *bpi)),
                (ClaimValueExtract::ExactPoint(ap), ClaimValueExtract::ExactPoint(bp)) => {
                    if *a.evidence() == EvidenceClass::Assertion
                        || *b.evidence() == EvidenceClass::Assertion
                    {
                        return Ok(ConflictVerdict::Unvalidated {
                            reason: "unquantified_point_assertion",
                        });
                    }
                    ((*ap, *ap, false), (*bp, *bp, false))
                }
                _ => {
                    return Ok(ConflictVerdict::Unvalidated {
                        reason: "unresolved_enclosure",
                    });
                }
            };

            let mut work = WorkBudget::new(DIFF_WORK_BUDGET).expect("valid fixed work budget");
            let a_lo_w = exact_qty_to_wide(a_lo, &mut work)?;
            let a_hi_w = exact_qty_to_wide(a_hi, &mut work)?;
            let b_lo_w = exact_qty_to_wide(b_lo, &mut work)?;
            let b_hi_w = exact_qty_to_wide(b_hi, &mut work)?;
            let diff_lo_w = a_lo_w
                .sub(&b_hi_w, &mut work)
                .map_err(|_| Refusal::at(REF_110, "reconcile.arithmetic").expect("110"))?;
            let diff_hi_w = a_hi_w
                .sub(&b_lo_w, &mut work)
                .map_err(|_| Refusal::at(REF_110, "reconcile.arithmetic").expect("110"))?;
            let zero = WideFrac::integer(0);
            let lo_gt_zero = diff_lo_w
                .cmp(&zero, &mut work)
                .map_err(|_| Refusal::at(REF_110, "reconcile.arithmetic").expect("110"))?
                .is_gt();
            let hi_lt_zero = diff_hi_w
                .cmp(&zero, &mut work)
                .map_err(|_| Refusal::at(REF_110, "reconcile.arithmetic").expect("110"))?
                .is_lt();
            if lo_gt_zero || hi_lt_zero {
                return Ok(ConflictVerdict::Conflict(conflict_refusal()));
            }
            if a_pi || b_pi {
                return Ok(ConflictVerdict::Unvalidated {
                    reason: "unresolved_partial_identification",
                });
            }
            let diff_lo = exact_qty_to_f64(a_lo) - exact_qty_to_f64(b_hi);
            let diff_hi = exact_qty_to_f64(a_hi) - exact_qty_to_f64(b_lo);
            Ok(ConflictVerdict::Consistent {
                diff_lo,
                diff_hi,
                acceptance_region: None,
                false_conflict_rate: None,
            })
        }
        JointErrorLaw::ExactDeclaredRounding { rounding_tolerance } => {
            if !rounding_tolerance.is_finite() || *rounding_tolerance < 0.0 {
                return Err(
                    Refusal::at(REF_110, "reconcile.rounding_tolerance")
                        .expect("registered 110 refusal"),
                );
            }
            let (Some(pa), Some(pb)) = (point_f64(&ea), point_f64(&eb)) else {
                return Ok(ConflictVerdict::Unvalidated {
                    reason: "missing_point_estimate",
                });
            };
            let diff = pa - pb;
            if diff.abs() > *rounding_tolerance {
                Ok(ConflictVerdict::Conflict(conflict_refusal()))
            } else {
                Ok(ConflictVerdict::Consistent {
                    diff_lo: diff,
                    diff_hi: diff,
                    acceptance_region: Some((-*rounding_tolerance, *rounding_tolerance)),
                    false_conflict_rate: None,
                })
            }
        }
        JointErrorLaw::JointGaussian {
            sigma_a,
            sigma_b,
            cov_ab,
            z_alpha,
        } => {
            if !sigma_a.is_finite()
                || !sigma_b.is_finite()
                || !cov_ab.is_finite()
                || !z_alpha.is_finite()
                || *sigma_a < 0.0
                || *sigma_b < 0.0
                || *z_alpha <= 0.0
                || cov_ab.abs() > (*sigma_a) * (*sigma_b) + 1e-12
            {
                return Err(
                    Refusal::at(REF_110, "reconcile.gaussian_params")
                        .expect("registered 110 refusal"),
                );
            }
            let (Some(pa), Some(pb)) = (point_f64(&ea), point_f64(&eb)) else {
                return Ok(ConflictVerdict::Unvalidated {
                    reason: "missing_point_estimate",
                });
            };
            let var = (*sigma_a) * (*sigma_a) + (*sigma_b) * (*sigma_b) - 2.0 * (*cov_ab);
            let sd = var.max(0.0).sqrt();
            let threshold = (*z_alpha) * sd;
            let diff = pa - pb;
            let p_val = gaussian_false_conflict_rate_f64(diff.abs(), *sigma_a, *sigma_b, *cov_ab);
            if diff.abs() > threshold {
                Ok(ConflictVerdict::Conflict(conflict_refusal()))
            } else {
                Ok(ConflictVerdict::Consistent {
                    diff_lo: diff,
                    diff_hi: diff,
                    acceptance_region: Some((-threshold, threshold)),
                    false_conflict_rate: p_val,
                })
            }
        }
        JointErrorLaw::PairedDraws { error_diffs, alpha } => {
            if error_diffs.is_empty()
                || !alpha.is_finite()
                || *alpha <= 0.0
                || *alpha >= 1.0
                || error_diffs.iter().any(|x| !x.is_finite())
            {
                return Err(
                    Refusal::at(REF_110, "reconcile.paired_draws").expect("registered 110 refusal"),
                );
            }
            let (Some(pa), Some(pb)) = (point_f64(&ea), point_f64(&eb)) else {
                return Ok(ConflictVerdict::Unvalidated {
                    reason: "missing_point_estimate",
                });
            };
            let mut sorted = error_diffs.clone();
            sorted.sort_by(f64::total_cmp);
            let n = sorted.len();
            let lo_idx = (((*alpha / 2.0) * ((n - 1) as f64)).floor() as usize).min(n - 1);
            let hi_idx = (((1.0 - *alpha / 2.0) * ((n - 1) as f64)).ceil() as usize).min(n - 1);
            let q_lo = sorted[lo_idx];
            let q_hi = sorted[hi_idx];
            let diff = pa - pb;
            if diff < q_lo || diff > q_hi {
                Ok(ConflictVerdict::Conflict(conflict_refusal()))
            } else {
                Ok(ConflictVerdict::Consistent {
                    diff_lo: diff,
                    diff_hi: diff,
                    acceptance_region: Some((q_lo, q_hi)),
                    false_conflict_rate: Some(*alpha),
                })
            }
        }
        JointErrorLaw::RegisteredRegion { lo, hi } => {
            if !lo.is_finite() || !hi.is_finite() || lo > hi {
                return Err(
                    Refusal::at(REF_110, "reconcile.registered_region")
                        .expect("registered 110 refusal"),
                );
            }
            let (Some(pa), Some(pb)) = (point_f64(&ea), point_f64(&eb)) else {
                return Ok(ConflictVerdict::Unvalidated {
                    reason: "missing_point_estimate",
                });
            };
            let diff = pa - pb;
            if diff < *lo || diff > *hi {
                Ok(ConflictVerdict::Conflict(conflict_refusal()))
            } else {
                Ok(ConflictVerdict::Consistent {
                    diff_lo: diff,
                    diff_hi: diff,
                    acceptance_region: Some((*lo, *hi)),
                    false_conflict_rate: None,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests;
