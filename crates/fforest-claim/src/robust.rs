//! §7.4 ADR-CLAIM-10 decision-specific contrast proof (`DecisionRobustness`,
//! `FMT-ROBUST-1`) and joint flip margin (BD-654; B3D-WP-01b-20, -31).
//!
//! Produces a verifiable `DecisionRobustness` certificate showing that the
//! contrast `a - b` between two alternatives `a` and `b` is either:
//! - exact because shared, provenance-bound uncertain terms cancel symbolically; or
//! - strictly clears the decision threshold across the whole registered joint
//!   domain, proved by exact outward rational bounds.
//!
//! When neither holds (including when any retained dependency lacks a finite
//! enclosure or when either alternative is infeasible on a domain member/box),
//! it returns [`RobustnessOutcome::Indeterminate`] with concrete bounding cases.
//!
//! **No probability, no confidence level, no calibration:**
//! `DecisionRobustness` carries no probability, confidence level, or calibration
//! field; its `contrast` interval is always `IntervalKind::Enclosure` with
//! `level: None`.
//!
//! ```compile_fail
//! use fforest_claim::robust::DecisionRobustness;
//! fn bad_prob(cert: &DecisionRobustness) { let _ = cert.probability; }
//! ```
//!
//! ```compile_fail
//! use fforest_claim::robust::DecisionRobustness;
//! fn bad_level(cert: &DecisionRobustness) { let _ = cert.level; }
//! ```
//!
//! ```compile_fail
//! use fforest_claim::robust::DecisionRobustness;
//! fn bad_calib(cert: &DecisionRobustness) { let _ = cert.calibration; }
//! ```
//!
//! ```compile_fail
//! use fforest_claim::robust::DecisionRobustness;
//! use fforest_core::ids::{ClaimId, ClaimRef, Digest32};
//! fn bad_literal(c: fforest_claim::claim::ClaimInterval) {
//!     let _ = DecisionRobustness {
//!         decision: Digest32([0; 32]),
//!         a: ClaimRef { id: ClaimId(Digest32([1; 32])), assessment: None },
//!         b: ClaimRef { id: ClaimId(Digest32([2; 32])), assessment: None },
//!         expression: Digest32([3; 32]),
//!         joint_domain: Digest32([4; 32]),
//!         checked_proof: Digest32([5; 32]),
//!         contrast: c,
//!     };
//! }
//! ```

use std::cmp::Ordering;
use std::collections::BTreeMap;

use fforest_core::canonical::{self, Canonical, Error as CanonError, Value, obj, require_fields};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{ClaimId, ClaimRef, Digest32, WorldKind};
use fforest_core::money::RoundingRule;
use fforest_core::money::wide::{WideFrac, WideInt, WorkBudget};
use fforest_core::refusal::{REF_110, REF_218, Refusal};
use fforest_core::time::TimeInterval;
use fforest_core::units::{BasisSet, ExactQty, Interval, MeasUnit, Ratio};

use crate::claim::assess::{AssessAt, ClaimAssessment, StateFacts};
use crate::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope, compare_decimal,
};
use crate::claim::representation::Representation;
use crate::claim::support::Support;
use crate::claim::{Claim, EdgeKind, EpistemicStatus};
use crate::derive::{
    AssessmentContext, DeriveInput, DeriveSpec, Derived, Transform, TransformKind, VerbScope,
    derive,
};

/// BLAKE3 `derive_key` context for `DecisionRobustness` (`FMT-ROBUST-1`).
pub const FMT_ROBUST_1_DOMAIN: &str = "FMT-ROBUST-1";
/// BLAKE3 `derive_key` context for normalized expression CAS objects.
pub const FMT_ROBUST_1_EXPRESSION_DOMAIN: &str = "FMT-ROBUST-1/expression";
/// BLAKE3 `derive_key` context for joint-domain box CAS objects.
pub const FMT_ROBUST_1_JOINT_DOMAIN: &str = "FMT-ROBUST-1/joint-domain";
/// BLAKE3 `derive_key` context for checked affine proof CAS objects.
pub const FMT_ROBUST_1_PROOF_DOMAIN: &str = "FMT-ROBUST-1/proof";

const UNMERGED_DEP_DOMAIN: &str = "FMT-ROBUST-1/unmerged-term";
const DEFAULT_OUTWARD_SCALE: u8 = 12;

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("registered 218 refusal")
}

// ---------------------------------------------------------------------------
// Exact rational <-> ExactQty helpers (std-only, zero float)
// ---------------------------------------------------------------------------

fn pow10_u128(scale: u8) -> Option<u128> {
    10_u128.checked_pow(u32::from(scale))
}

fn exact_qty_to_wide(q: ExactQty, work: &mut WorkBudget) -> Result<WideFrac, Refusal> {
    let den = WideInt::from_u128(10)
        .pow(u128::from(q.scale), work)
        .map_err(|_| ref218("robust.arithmetic"))?;
    WideFrac::new(WideInt::from_i128(q.mantissa), den, work)
        .map_err(|_| ref218("robust.arithmetic"))
}

fn wide_to_ratio(w: &WideFrac) -> Result<Ratio, Refusal> {
    let n_i128 = w
        .numerator()
        .to_i128()
        .map_err(|_| ref218("robust.ratio_overflow"))?;
    let d_i128 = w
        .denominator()
        .to_i128()
        .map_err(|_| ref218("robust.ratio_overflow"))?;
    let n = i64::try_from(n_i128).map_err(|_| ref218("robust.ratio_overflow"))?;
    let d = u64::try_from(d_i128).map_err(|_| ref218("robust.ratio_overflow"))?;
    Ratio::from_parts(n, d).map_err(|_| ref218("robust.ratio_overflow"))
}

/// Exact terminating decimal representation of a `Ratio` if its denominator has
/// only factors 2 and 5 (up to `max_scale`), else outward-rounded at `fallback_scale`.
pub fn ratio_to_exact_qty_outward(
    r: Ratio,
    unit: MeasUnit,
    rule: RoundingRule,
    fallback_scale: u8,
) -> Result<ExactQty, Refusal> {
    if r == Ratio::ZERO {
        return Ok(ExactQty::new(0, 0, unit));
    }
    // Check if denominator is 2^a * 5^b with max(a, b) <= fallback_scale.
    let mut d = r.den();
    let mut twos = 0_u8;
    let mut fives = 0_u8;
    while d.is_multiple_of(2) {
        d /= 2;
        twos = twos.saturating_add(1);
    }
    while d.is_multiple_of(5) {
        d /= 5;
        fives = fives.saturating_add(1);
    }
    if d == 1 {
        let scale = twos.max(fives);
        if scale <= 38
            && let Some(p10) = pow10_u128(scale)
        {
            let factor = p10 / u128::from(r.den());
            if let Some(m) = i128::from(r.num()).checked_mul(factor as i128) {
                return Ok(ExactQty::new(m, scale, unit));
            }
        }
    }
    // Non-terminating rational (e.g. 1/3): round strictly outward using WideFrac.
    let mut work = WorkBudget::default();
    let ten_pow = WideInt::from_u128(10)
        .pow(u128::from(fallback_scale), &mut work)
        .map_err(|_| ref218("robust.outward_scale"))?;
    let scaled = WideFrac::from_ratio(r)
        .mul(&WideFrac::new(ten_pow, WideInt::from_u128(1), &mut work).map_err(|_| ref218("robust.outward_scale"))?, &mut work)
        .map_err(|_| ref218("robust.outward_scale"))?;
    let mantissa = scaled
        .round(rule, &mut work)
        .map_err(|_| ref218("robust.outward_round"))?;
    Ok(ExactQty::new(mantissa, fallback_scale, unit))
}

fn eval_exact_qty_diff(a: ExactQty, b: ExactQty) -> Result<ExactQty, Refusal> {
    if a.unit != b.unit {
        return Err(Refusal::at(REF_110, "robust.constant.unit").expect("fixed 110"));
    }
    let scale = a.scale.max(b.scale);
    let ma = a
        .mantissa
        .checked_mul(pow10_u128(scale - a.scale).ok_or_else(|| ref218("robust.scale"))? as i128)
        .ok_or_else(|| ref218("robust.constant_overflow"))?;
    let mb = b
        .mantissa
        .checked_mul(pow10_u128(scale - b.scale).ok_or_else(|| ref218("robust.scale"))? as i128)
        .ok_or_else(|| ref218("robust.constant_overflow"))?;
    let diff = ma
        .checked_sub(mb)
        .ok_or_else(|| ref218("robust.constant_overflow"))?;
    Ok(ExactQty::new(diff, scale, a.unit))
}

fn eval_exact_qty_add(a: ExactQty, b: ExactQty) -> Result<ExactQty, Refusal> {
    if a.unit != b.unit {
        return Err(Refusal::at(REF_110, "robust.constant.unit").expect("fixed 110"));
    }
    let scale = a.scale.max(b.scale);
    let ma = a
        .mantissa
        .checked_mul(pow10_u128(scale - a.scale).ok_or_else(|| ref218("robust.scale"))? as i128)
        .ok_or_else(|| ref218("robust.constant_overflow"))?;
    let mb = b
        .mantissa
        .checked_mul(pow10_u128(scale - b.scale).ok_or_else(|| ref218("robust.scale"))? as i128)
        .ok_or_else(|| ref218("robust.constant_overflow"))?;
    let sum = ma
        .checked_add(mb)
        .ok_or_else(|| ref218("robust.constant_overflow"))?;
    Ok(ExactQty::new(sum, scale, a.unit))
}

fn decode_claim_ref(v: &Value) -> Result<ClaimRef, CanonError> {
    require_fields(v, &["assessment", "id"])?;
    let id = ClaimId::from_value(v.get("id").expect("checked"))?;
    let assessment = Option::<Digest32>::from_value(v.get("assessment").expect("checked"))?;
    Ok(ClaimRef { id, assessment })
}

fn encode_claim_ref(r: ClaimRef) -> Value {
    obj([
        ("assessment", r.assessment.to_value()),
        ("id", r.id.to_value()),
    ])
}

// ---------------------------------------------------------------------------
// Provenance-bound affine terms and totals (ADR-CLAIM-10 normalization)
// ---------------------------------------------------------------------------

/// One provenance-bound linear dependency inside an alternative's total.
///
/// Matching numeric values alone NEVER identify a dependency (ADR-CLAIM-10).
/// Cancellation requires matching provenance root (`dep`, `claim_id`,
/// `realization`) AND matching `unit`, `bases`, `world`, `support`, `timing`,
/// and `expression_id`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AffineTerm {
    /// Provenance node digest (unique canonical dependency identifier).
    pub dep: Digest32,
    /// Root `ClaimId` reached via a `Value` edge.
    pub claim_id: ClaimId,
    /// Realization identity binding the latent term.
    pub realization: Digest32,
    /// Exact rational coefficient multiplying this dependency.
    pub coef: Ratio,
    /// Unit of the dependency value.
    pub unit: MeasUnit,
    /// Measurement basis set of the dependency value.
    pub bases: BasisSet,
    /// World of the dependency (checked for NL-10 equality before cancellation).
    pub world: WorldKind,
    /// Spatial/temporal/landbase support of the dependency.
    pub support: Support,
    /// Valid timing interval of the dependency.
    pub timing: TimeInterval,
    /// Expression identity (e.g. transform/formula digest) of the dependency.
    pub expression_id: Digest32,
}

impl AffineTerm {
    /// Construct an [`AffineTerm`] directly from a dependency [`Claim`] and its
    /// realization/expression identity.
    pub fn from_claim(
        claim: &Claim,
        realization: Digest32,
        expression_id: Digest32,
        coef: Ratio,
    ) -> Self {
        Self {
            dep: claim.id.0,
            claim_id: claim.id,
            realization,
            coef,
            unit: claim.qty.unit,
            bases: claim.qty.bases.clone(),
            world: claim.world.clone(),
            support: claim.support.clone(),
            timing: TimeInterval::new(*claim.time.valid.lo(), *claim.time.valid.hi())
                .expect("claim valid interval has lo < hi"),
            expression_id,
        }
    }

    /// True iff `self` and `other` share the exact same provenance-bound
    /// dependency AND pass all five ADR-CLAIM-10 identity checks (units/bases,
    /// world, support, timing, expression identity).
    pub fn identical_dependency(&self, other: &Self) -> bool {
        self.dep == other.dep
            && self.claim_id == other.claim_id
            && self.realization == other.realization
            && self.unit == other.unit
            && self.bases == other.bases
            && self.world == other.world
            && self.support == other.support
            && self.timing == other.timing
            && self.expression_id == other.expression_id
    }

    fn identity_key(&self) -> Result<Digest32, Refusal> {
        let bytes = canonical::encode(&obj([
            ("bases", self.bases.to_value()),
            ("claim_id", self.claim_id.to_value()),
            ("dep", self.dep.to_value()),
            ("expression_id", self.expression_id.to_value()),
            ("realization", self.realization.to_value()),
            ("support", self.support.to_value()),
            ("timing", self.timing.to_value()),
            ("unit", self.unit.to_value()),
            ("world", self.world.to_value()),
        ]))
        .map_err(|_| ref218("robust.term_identity"))?;
        Ok(Digest32::derive(UNMERGED_DEP_DOMAIN, &bytes))
    }
}

/// Affine representation of one alternative's total: `constant + Σ coef_i * dep_i`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AffineTotal {
    pub constant: ExactQty,
    pub terms: Vec<AffineTerm>,
}

impl AffineTotal {
    pub fn new(constant: ExactQty, terms: Vec<AffineTerm>) -> Self {
        Self { constant, terms }
    }
}

// ---------------------------------------------------------------------------
// CAS Object 1: NormalizedExpression (`FMT-ROBUST-1/expression`)
// ---------------------------------------------------------------------------

/// One term in a canonical [`NormalizedExpression`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExpressionTerm {
    pub coef: Ratio,
    pub dep: Digest32,
}

impl Canonical for ExpressionTerm {
    fn to_value(&self) -> Value {
        obj([
            ("coef", self.coef.to_value()),
            ("dep", self.dep.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonError> {
        require_fields(v, &["coef", "dep"])?;
        let coef = Ratio::from_value(v.get("coef").expect("checked"))?;
        let dep = Digest32::from_value(v.get("dep").expect("checked"))?;
        Ok(Self { coef, dep })
    }
}

/// Canonical normalized affine contrast `constant + Σ coef_i * dep_i`
/// (B3D-WP-01b-20).
///
/// P-8 JSON: `{"constant": ExactQty, "terms": [{"coef": ratio, "dep": Digest32}, ...]}`.
/// Terms are strictly ascending by `dep` (unique `dep` per term).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NormalizedExpression {
    pub constant: ExactQty,
    pub terms: Vec<ExpressionTerm>,
}

impl NormalizedExpression {
    pub fn validate(&self) -> Result<(), Refusal> {
        for pair in self.terms.windows(2) {
            if pair[0].dep >= pair[1].dep {
                return Err(ref218("robust.expression.terms_order"));
            }
        }
        Ok(())
    }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        self.validate()?;
        canonical::encode(&self.to_value()).map_err(|_| ref218("robust.expression.encode"))
    }

    pub fn digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(
            FMT_ROBUST_1_EXPRESSION_DOMAIN,
            &self.p8_bytes()?,
        ))
    }

    /// Strict P-8 decoder refusing `FFOREST-REF-218` (exit 8) on non-canonical
    /// JSON, unsorted terms, or duplicate `dep`.
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| ref218("robust.expression.canonical"))?;
        let expr = Self::from_value(&val).map_err(|_| ref218("robust.expression.schema"))?;
        expr.validate()?;
        let reencoded = expr.p8_bytes()?;
        if reencoded.as_slice() != bytes {
            return Err(ref218("robust.expression.noncanonical"));
        }
        Ok(expr)
    }

    /// Exact rational evaluation at a concrete point mapping `dep -> ExactQty`.
    pub fn eval_point_exact(
        &self,
        point: &BTreeMap<Digest32, ExactQty>,
    ) -> Result<Ratio, Refusal> {
        let mut work = WorkBudget::default();
        let mut acc = exact_qty_to_wide(self.constant, &mut work)?;
        for term in &self.terms {
            let x = point
                .get(&term.dep)
                .ok_or_else(|| ref218("robust.point.missing_dep"))?;
            let prod = WideFrac::from_ratio(term.coef)
                .mul(&exact_qty_to_wide(*x, &mut work)?, &mut work)
                .map_err(|_| ref218("robust.arithmetic"))?;
            acc = acc
                .add(&prod, &mut work)
                .map_err(|_| ref218("robust.arithmetic"))?;
        }
        wide_to_ratio(&acc)
    }
}

impl Canonical for NormalizedExpression {
    fn to_value(&self) -> Value {
        obj([
            ("constant", self.constant.to_value()),
            ("terms", self.terms.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonError> {
        require_fields(v, &["constant", "terms"])?;
        let constant = ExactQty::from_value(v.get("constant").expect("checked"))?;
        let terms = Vec::<ExpressionTerm>::from_value(v.get("terms").expect("checked"))?;
        for pair in terms.windows(2) {
            if pair[0].dep >= pair[1].dep {
                return Err(CanonError::new(
                    0,
                    "NormalizedExpression terms must be strictly sorted with unique dep",
                ));
            }
        }
        Ok(Self { constant, terms })
    }
}

/// Output of [`normalize_contrast`], tracking both the canonical
/// [`NormalizedExpression`] and provenance retention sets (retained Value roots
/// vs cancelled Audit roots, plus any unmerged facet-key mapping).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NormalizedContrast {
    pub expression: NormalizedExpression,
    /// Root `ClaimId`s that remain active (non-cancelled) `Value` dependencies.
    pub retained_roots: Vec<ClaimId>,
    /// Root `ClaimId`s whose coefficients summed to zero after passing all
    /// five ADR-CLAIM-10 identity checks; these MUST remain `Audit` inputs.
    pub cancelled_roots: Vec<ClaimId>,
    /// Maps each active `expression.terms[i].dep` back to its source `ClaimId`
    /// (identity for standard terms; maps qualified dep back to root `ClaimId`
    /// when incompatible facets prevented cancellation).
    pub dep_to_claim: BTreeMap<Digest32, ClaimId>,
    /// Maps each active `expression.terms[i].dep` to its `AffineTerm` metadata.
    pub term_meta: BTreeMap<Digest32, AffineTerm>,
}

/// Normalize the affine contrast `a - b` per ADR-CLAIM-10:
/// - adds exact rational coefficients of the same provenance-bound dependency;
/// - drops a zero coefficient ONLY when provenance (`dep`, `claim_id`,
///   `realization`) AND units/bases, world, support, timing, and expression
///   identity all match;
/// - keeps non-cancelling terms with distinct `dep` keys sorted ascending;
/// - records cancelled roots so `derive` retains them as `Audit` edges.
pub fn normalize_contrast(a: &AffineTotal, b: &AffineTotal) -> Result<NormalizedContrast, Refusal> {
    let constant = eval_exact_qty_diff(a.constant, b.constant)?;

    // Group occurrences by exact full identity key (provenance + 5 checks).
    // Two terms with identical full identity merge coefficients; terms sharing
    // a raw `dep` with DIFFERENT identity checks stay separate and never cancel!
    let mut grouped: BTreeMap<Digest32, (AffineTerm, Ratio)> = BTreeMap::new();
    let mut raw_dep_counts: BTreeMap<Digest32, Vec<Digest32>> = BTreeMap::new();

    for (sign, term) in a
        .terms
        .iter()
        .map(|t| (Ratio::ONE, t))
        .chain(b.terms.iter().map(|t| (Ratio::new(-1, 1).unwrap(), t)))
    {
        let signed_coef = term
            .coef
            .checked_mul(sign)
            .ok_or_else(|| ref218("robust.coef_overflow"))?;
        let ikey = term.identity_key()?;
        if let Some((_, existing_coef)) = grouped.get_mut(&ikey) {
            *existing_coef = existing_coef
                .checked_add(signed_coef)
                .ok_or_else(|| ref218("robust.coef_overflow"))?;
        } else {
            raw_dep_counts.entry(term.dep).or_default().push(ikey);
            grouped.insert(ikey, (term.clone(), signed_coef));
        }
    }

    let mut terms = Vec::new();
    let mut retained_roots = Vec::new();
    let mut cancelled_roots = Vec::new();
    let mut dep_to_claim = BTreeMap::new();
    let mut term_meta = BTreeMap::new();

    for (ikey, (term, net_coef)) in grouped {
        let same_raw_dep_variants = raw_dep_counts
            .get(&term.dep)
            .map_or(1, Vec::len);
        if net_coef == Ratio::ZERO {
            // Only cancels because every term merged into `ikey` passed ALL
            // provenance + 5 identity checks!
            if !cancelled_roots.contains(&term.claim_id) {
                cancelled_roots.push(term.claim_id);
            }
            continue;
        }
        // If two incompatible facets shared the same raw `dep` (so they did NOT
        // pass the 5 identity checks and did not merge), key each retained term
        // by its unique qualified `ikey` so neither is dropped or collides.
        let effective_dep = if same_raw_dep_variants > 1 {
            ikey
        } else {
            term.dep
        };
        terms.push(ExpressionTerm {
            coef: net_coef,
            dep: effective_dep,
        });
        if !retained_roots.contains(&term.claim_id) {
            retained_roots.push(term.claim_id);
        }
        dep_to_claim.insert(effective_dep, term.claim_id);
        term_meta.insert(effective_dep, term);
    }

    // If a root was both cancelled on one facet and retained on another, keep
    // it in retained_roots (Value edge) rather than demoting it to Audit only.
    cancelled_roots.retain(|cid| !retained_roots.contains(cid));
    retained_roots.sort_by_key(|c| c.0.0);
    cancelled_roots.sort_by_key(|c| c.0.0);
    terms.sort_by_key(|t| t.dep.0);

    let expression = NormalizedExpression { constant, terms };
    expression.validate()?;

    Ok(NormalizedContrast {
        expression,
        retained_roots,
        cancelled_roots,
        dep_to_claim,
        term_meta,
    })
}

// ---------------------------------------------------------------------------
// CAS Object 2: JointBoxDomain (`FMT-ROBUST-1/joint-domain`)
// ---------------------------------------------------------------------------

/// Closed outward `ExactQty` interval `[lo, hi]` for one retained dependency.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExactBoxInterval {
    pub lo: ExactQty,
    pub hi: ExactQty,
}

impl ExactBoxInterval {
    pub fn new(lo: ExactQty, hi: ExactQty) -> Result<Self, Refusal> {
        if lo.unit != hi.unit {
            return Err(ref218("robust.joint_domain.unit_mismatch"));
        }
        if compare_decimal(lo, hi) == Ordering::Greater {
            return Err(ref218("robust.joint_domain.inverted"));
        }
        Ok(Self { lo, hi })
    }
}

impl Canonical for ExactBoxInterval {
    fn to_value(&self) -> Value {
        obj([("hi", self.hi.to_value()), ("lo", self.lo.to_value())])
    }

    fn from_value(v: &Value) -> Result<Self, CanonError> {
        require_fields(v, &["hi", "lo"])?;
        let hi = ExactQty::from_value(v.get("hi").expect("checked"))?;
        let lo = ExactQty::from_value(v.get("lo").expect("checked"))?;
        if lo.unit != hi.unit || compare_decimal(lo, hi) == Ordering::Greater {
            return Err(CanonError::new(
                0,
                "ExactBoxInterval requires same unit and lo <= hi",
            ));
        }
        Ok(Self { lo, hi })
    }
}

/// Registered M0 joint box domain `{dep -> [lo, hi]}` (B3D-WP-01b-20, -31).
///
/// P-8 JSON: object keyed by lowercase hex `dep` digests (UTF-8 sorted).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct JointBoxDomain {
    pub bounds: BTreeMap<Digest32, ExactBoxInterval>,
}

impl JointBoxDomain {
    pub fn new(bounds: BTreeMap<Digest32, ExactBoxInterval>) -> Result<Self, Refusal> {
        for iv in bounds.values() {
            ExactBoxInterval::new(iv.lo, iv.hi)?;
        }
        Ok(Self { bounds })
    }

    /// Build a [`JointBoxDomain`] directly from retained dependency claims' own
    /// closed enclosures (B3D-WP-01b-20). Returns `None` if ANY retained
    /// dependency lacks a finite closed enclosure (leading to `Indeterminate`,
    /// never a refusal).
    pub fn from_claims(
        normalized: &NormalizedContrast,
        claims_by_id: &BTreeMap<ClaimId, &Claim>,
    ) -> Option<Self> {
        let mut bounds = BTreeMap::new();
        for term in &normalized.expression.terms {
            let cid = normalized.dep_to_claim.get(&term.dep)?;
            let claim = claims_by_id.get(cid)?;
            let iv = claim_finite_enclosure(claim)?;
            bounds.insert(term.dep, iv);
        }
        Some(Self { bounds })
    }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value()).map_err(|_| ref218("robust.joint_domain.encode"))
    }

    pub fn digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(FMT_ROBUST_1_JOINT_DOMAIN, &self.p8_bytes()?))
    }

    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| ref218("robust.joint_domain.canonical"))?;
        let dom = Self::from_value(&val).map_err(|_| ref218("robust.joint_domain.schema"))?;
        let reencoded = dom.p8_bytes()?;
        if reencoded.as_slice() != bytes {
            return Err(ref218("robust.joint_domain.noncanonical"));
        }
        Ok(dom)
    }
}

impl Canonical for JointBoxDomain {
    fn to_value(&self) -> Value {
        let mut entries = Vec::with_capacity(self.bounds.len());
        for (dep, iv) in &self.bounds {
            entries.push((dep.to_hex(), iv.to_value()));
        }
        Value::Object(entries)
    }

    fn from_value(v: &Value) -> Result<Self, CanonError> {
        let Some(entries) = v.as_object() else {
            return Err(CanonError::new(0, "JointBoxDomain must be a JSON object"));
        };
        let mut bounds = BTreeMap::new();
        for (k, iv_val) in entries {
            let dep = Digest32::from_hex_full(k)
                .map_err(|_| CanonError::new(0, "JointBoxDomain key must be 64-hex Digest32"))?;
            let iv = ExactBoxInterval::from_value(iv_val)?;
            if bounds.insert(dep, iv).is_some() {
                return Err(CanonError::new(0, "duplicate dep key in JointBoxDomain"));
            }
        }
        Ok(Self { bounds })
    }
}

/// Extract a finite closed outward enclosure from a dependency claim, if one
/// exists. One-sided intervals, `Refused`, `Category`, or unenclosed claims
/// return `None` (so the caller renders `Indeterminate`, not a refusal).
pub fn claim_finite_enclosure(claim: &Claim) -> Option<ExactBoxInterval> {
    match &claim.repr {
        Representation::Interval(ci) => match ci.ends() {
            IntervalEnds::Closed { lo, hi } => ExactBoxInterval::new(lo, hi).ok(),
            IntervalEnds::Lower(_) | IntervalEnds::Upper(_) => None,
        },
        Representation::Projected { value, .. } => ExactBoxInterval::new(*value, *value).ok(),
        Representation::Closed { .. }
        | Representation::Ensemble { .. }
        | Representation::Quantiles { .. }
        | Representation::Category(_)
        | Representation::Refused { .. } => None,
    }
}

// ---------------------------------------------------------------------------
// CAS Object 3: CheckedProof (`FMT-ROBUST-1/proof`)
// ---------------------------------------------------------------------------

/// Endpoint chosen for one dependency in an affine box proof.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EndpointChoice {
    Lo,
    Hi,
}

impl EndpointChoice {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lo => "lo",
            Self::Hi => "hi",
        }
    }
}

impl Canonical for EndpointChoice {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(v: &Value) -> Result<Self, CanonError> {
        match v.as_str() {
            Some("lo") => Ok(Self::Lo),
            Some("hi") => Ok(Self::Hi),
            _ => Err(CanonError::new(0, "EndpointChoice must be `lo` or `hi`")),
        }
    }
}

fn encode_endpoint_map(map: &BTreeMap<Digest32, EndpointChoice>) -> Value {
    let mut entries = Vec::with_capacity(map.len());
    for (dep, choice) in map {
        entries.push((dep.to_hex(), choice.to_value()));
    }
    Value::Object(entries)
}

fn decode_endpoint_map(v: &Value) -> Result<BTreeMap<Digest32, EndpointChoice>, CanonError> {
    let Some(entries) = v.as_object() else {
        return Err(CanonError::new(0, "endpoint map must be a JSON object"));
    };
    let mut out = BTreeMap::new();
    for (k, cv) in entries {
        let dep = Digest32::from_hex_full(k)
            .map_err(|_| CanonError::new(0, "endpoint map key must be 64-hex Digest32"))?;
        let choice = EndpointChoice::from_value(cv)?;
        if out.insert(dep, choice).is_some() {
            return Err(CanonError::new(0, "duplicate dep key in endpoint map"));
        }
    }
    Ok(out)
}

/// Checked exact affine box proof (B3D-WP-01b-20).
///
/// P-8 JSON: `{"argmax": {dep -> "lo"|"hi"}, "argmin": {dep -> "lo"|"hi"}, "lower": ratio, "upper": ratio}`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedProof {
    pub argmax: BTreeMap<Digest32, EndpointChoice>,
    pub argmin: BTreeMap<Digest32, EndpointChoice>,
    pub lower: Ratio,
    pub upper: Ratio,
}

impl CheckedProof {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value()).map_err(|_| ref218("robust.proof.encode"))
    }

    pub fn digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(FMT_ROBUST_1_PROOF_DOMAIN, &self.p8_bytes()?))
    }

    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| ref218("robust.proof.canonical"))?;
        let proof = Self::from_value(&val).map_err(|_| ref218("robust.proof.schema"))?;
        let reencoded = proof.p8_bytes()?;
        if reencoded.as_slice() != bytes {
            return Err(ref218("robust.proof.noncanonical"));
        }
        Ok(proof)
    }
}

impl Canonical for CheckedProof {
    fn to_value(&self) -> Value {
        obj([
            ("argmax", encode_endpoint_map(&self.argmax)),
            ("argmin", encode_endpoint_map(&self.argmin)),
            ("lower", self.lower.to_value()),
            ("upper", self.upper.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonError> {
        require_fields(v, &["argmax", "argmin", "lower", "upper"])?;
        let argmax = decode_endpoint_map(v.get("argmax").expect("checked"))?;
        let argmin = decode_endpoint_map(v.get("argmin").expect("checked"))?;
        let lower = Ratio::from_value(v.get("lower").expect("checked"))?;
        let upper = Ratio::from_value(v.get("upper").expect("checked"))?;
        if lower > upper {
            return Err(CanonError::new(0, "CheckedProof requires lower <= upper"));
        }
        Ok(Self {
            argmax,
            argmin,
            lower,
            upper,
        })
    }
}

// ---------------------------------------------------------------------------
// DecisionRobustness (`FMT-ROBUST-1`)
// ---------------------------------------------------------------------------

/// §7.4 ADR-CLAIM-10 decision-specific contrast certificate (`FMT-ROBUST-1`).
///
/// Fields are private and read-only; no probability, confidence level, or
/// calibration field exists on this type. `contrast` is always
/// `IntervalKind::Enclosure` with `level: None`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecisionRobustness {
    decision: Digest32,
    a: ClaimRef,
    b: ClaimRef,
    expression: Digest32,
    joint_domain: Digest32,
    checked_proof: Digest32,
    contrast: ClaimInterval,
}

impl DecisionRobustness {
    pub const fn decision(&self) -> Digest32 {
        self.decision
    }
    pub const fn a(&self) -> ClaimRef {
        self.a
    }
    pub const fn b(&self) -> ClaimRef {
        self.b
    }
    pub const fn expression(&self) -> Digest32 {
        self.expression
    }
    pub const fn joint_domain(&self) -> Digest32 {
        self.joint_domain
    }
    pub const fn checked_proof(&self) -> Digest32 {
        self.checked_proof
    }
    pub fn contrast(&self) -> &ClaimInterval {
        &self.contrast
    }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value()).map_err(|_| ref218("robust.cert.encode"))
    }

    /// Content address of this certificate under `BLAKE3 derive_key("FMT-ROBUST-1")`.
    /// This digest is what `FlipBound::Joint { proof }` carries.
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(FMT_ROBUST_1_DOMAIN, &self.p8_bytes()?))
    }

    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| ref218("robust.cert.canonical"))?;
        let cert = Self::from_value(&val).map_err(|_| ref218("robust.cert.schema"))?;
        let reencoded = cert.p8_bytes()?;
        if reencoded.as_slice() != bytes {
            return Err(ref218("robust.cert.noncanonical"));
        }
        Ok(cert)
    }
}

impl Canonical for DecisionRobustness {
    fn to_value(&self) -> Value {
        obj([
            ("a", encode_claim_ref(self.a)),
            ("b", encode_claim_ref(self.b)),
            ("checked_proof", self.checked_proof.to_value()),
            ("contrast", self.contrast.to_value()),
            ("decision", self.decision.to_value()),
            ("expression", self.expression.to_value()),
            ("joint_domain", self.joint_domain.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonError> {
        require_fields(
            v,
            &[
                "a",
                "b",
                "checked_proof",
                "contrast",
                "decision",
                "expression",
                "joint_domain",
            ],
        )?;
        let a = decode_claim_ref(v.get("a").expect("checked"))?;
        let b = decode_claim_ref(v.get("b").expect("checked"))?;
        let checked_proof = Digest32::from_value(v.get("checked_proof").expect("checked"))?;
        let contrast = ClaimInterval::from_value(v.get("contrast").expect("checked"))?;
        if contrast.kind() != IntervalKind::Enclosure || contrast.level().is_some() {
            return Err(CanonError::new(
                0,
                "DecisionRobustness contrast must be an Enclosure with level=None",
            ));
        }
        let decision = Digest32::from_value(v.get("decision").expect("checked"))?;
        let expression = Digest32::from_value(v.get("expression").expect("checked"))?;
        let joint_domain = Digest32::from_value(v.get("joint_domain").expect("checked"))?;
        Ok(Self {
            decision,
            a,
            b,
            expression,
            joint_domain,
            checked_proof,
            contrast,
        })
    }
}

// ---------------------------------------------------------------------------
// Bounding outcomes, preferences, box covers & finite enumeration
// ---------------------------------------------------------------------------

/// Which alternative is strictly preferred across the entire joint domain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Preferred {
    /// `a - b > threshold` everywhere on the joint domain.
    A,
    /// `a - b < -threshold` (equivalently `b - a > threshold`) everywhere.
    B,
}

/// Concrete witness for why a contrast is [`RobustnessOutcome::Indeterminate`].
/// Returned as data for `next_actions`, never as a probability.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BoundingCase {
    /// A retained dependency lacks a finite closed enclosure in the domain.
    UnboundedDependency { dep: Digest32 },
    /// A box corner or box cover straddles/flips sign relative to the threshold.
    BoxWitness {
        box_index: usize,
        argmin: BTreeMap<Digest32, EndpointChoice>,
        argmax: BTreeMap<Digest32, EndpointChoice>,
        lower: Ratio,
        upper: Ratio,
    },
    /// A member of an enumerated finite joint domain fails sign or feasibility.
    FiniteMemberWitness {
        member_index: usize,
        value: Option<Ratio>,
        a_feasible: bool,
        b_feasible: bool,
    },
    /// Alternative `a` or `b` is infeasible on a covering box.
    InfeasibleBox {
        box_index: usize,
        a_feasible: bool,
        b_feasible: bool,
    },
}

/// Result of bounding a contrast over a registered joint domain.
#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum RobustnessOutcome {
    Certified {
        preferred: Preferred,
        exact_cancellation: bool,
        certificate: DecisionRobustness,
        expression: NormalizedExpression,
        joint_domain: JointBoxDomain,
        checked_proof: CheckedProof,
    },
    Indeterminate {
        /// Exact rational enclosure `[lower, upper]` when all retained deps are bounded.
        enclosure: Option<(Ratio, Ratio)>,
        bounding_cases: Vec<BoundingCase>,
        expression: NormalizedExpression,
        joint_domain: Option<JointBoxDomain>,
        checked_proof: Option<CheckedProof>,
    },
}

/// One member of a finite joint domain evaluated inside the enclosing box
/// (B3D-WP-01b-31: evaluated directly, not a separate M0 stored domain object).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FiniteMember {
    pub values: BTreeMap<Digest32, ExactQty>,
    pub a_feasible: bool,
    pub b_feasible: bool,
}

/// One box inside a box cover of the feasible region.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoverBox {
    pub domain: JointBoxDomain,
    pub a_feasible: bool,
    pub b_feasible: bool,
}

/// Request parameters for building a [`DecisionRobustness`] certificate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContrastRequest {
    pub decision: Digest32,
    pub a: ClaimRef,
    pub b: ClaimRef,
    /// Non-negative decision threshold (usually `Ratio::ZERO` for strict sign).
    pub threshold: Ratio,
    pub interval_metadata: IntervalMetadata,
}

/// Compute the exact affine proof over one [`JointBoxDomain`].
///
/// Returns `Ok(None)` with missing dep list when any retained dependency is
/// missing from `domain` (which produces `Indeterminate`, not a refusal).
pub fn compute_box_proof(
    expr: &NormalizedExpression,
    domain: &JointBoxDomain,
) -> Result<Result<CheckedProof, Vec<Digest32>>, Refusal> {
    expr.validate()?;
    let mut missing = Vec::new();
    for term in &expr.terms {
        if !domain.bounds.contains_key(&term.dep) {
            missing.push(term.dep);
        }
    }
    if !missing.is_empty() {
        return Ok(Err(missing));
    }

    let mut work = WorkBudget::default();
    let mut lower = exact_qty_to_wide(expr.constant, &mut work)?;
    let mut upper = lower.clone();
    let mut argmin = BTreeMap::new();
    let mut argmax = BTreeMap::new();

    for term in &expr.terms {
        let iv = domain.bounds.get(&term.dep).expect("checked present");
        let (min_choice, max_choice, min_qty, max_qty) = if term.coef >= Ratio::ZERO {
            (EndpointChoice::Lo, EndpointChoice::Hi, iv.lo, iv.hi)
        } else {
            (EndpointChoice::Hi, EndpointChoice::Lo, iv.hi, iv.lo)
        };
        argmin.insert(term.dep, min_choice);
        argmax.insert(term.dep, max_choice);

        let c = WideFrac::from_ratio(term.coef);
        let lo_term = c
            .mul(&exact_qty_to_wide(min_qty, &mut work)?, &mut work)
            .map_err(|_| ref218("robust.arithmetic"))?;
        let hi_term = c
            .mul(&exact_qty_to_wide(max_qty, &mut work)?, &mut work)
            .map_err(|_| ref218("robust.arithmetic"))?;
        lower = lower
            .add(&lo_term, &mut work)
            .map_err(|_| ref218("robust.arithmetic"))?;
        upper = upper
            .add(&hi_term, &mut work)
            .map_err(|_| ref218("robust.arithmetic"))?;
    }

    Ok(Ok(CheckedProof {
        argmax,
        argmin,
        lower: wide_to_ratio(&lower)?,
        upper: wide_to_ratio(&upper)?,
    }))
}

fn build_enclosure_interval(
    lower: Ratio,
    upper: Ratio,
    unit: MeasUnit,
    metadata: IntervalMetadata,
) -> Result<ClaimInterval, Refusal> {
    let lo = ratio_to_exact_qty_outward(lower, unit, RoundingRule::Floor, DEFAULT_OUTWARD_SCALE)?;
    let hi = ratio_to_exact_qty_outward(upper, unit, RoundingRule::Ceiling, DEFAULT_OUTWARD_SCALE)?;
    ClaimInterval::new(
        IntervalEnds::Closed { lo, hi },
        IntervalKind::Enclosure,
        None,
        metadata,
        unit,
    )
    .map_err(|_| ref218("robust.contrast_interval"))
}

fn check_threshold(lower: Ratio, upper: Ratio, threshold: Ratio) -> Option<Preferred> {
    if threshold < Ratio::ZERO {
        return None;
    }
    if lower > threshold {
        Some(Preferred::A)
    } else if let Some(neg_t) = threshold.checked_neg()
        && upper < neg_t
    {
        Some(Preferred::B)
    } else {
        None
    }
}

/// Bound a normalized affine contrast over a single [`JointBoxDomain`]
/// (M0 stored box domain format, B3D-WP-01b-20/-31).
pub fn bound_contrast(
    req: &ContrastRequest,
    expr: &NormalizedExpression,
    domain: &JointBoxDomain,
    a_feasible: bool,
    b_feasible: bool,
) -> Result<RobustnessOutcome, Refusal> {
    if req.threshold < Ratio::ZERO {
        return Err(Refusal::at(REF_110, "robust.threshold").expect("fixed 110"));
    }
    if !a_feasible || !b_feasible {
        return Ok(RobustnessOutcome::Indeterminate {
            enclosure: None,
            bounding_cases: vec![BoundingCase::InfeasibleBox {
                box_index: 0,
                a_feasible,
                b_feasible,
            }],
            expression: expr.clone(),
            joint_domain: Some(domain.clone()),
            checked_proof: None,
        });
    }

    // Restrict domain strictly to retained expression dependencies (registered
    // box over retained provenance deps).
    let mut restricted_bounds = BTreeMap::new();
    let mut unbounded = Vec::new();
    for term in &expr.terms {
        match domain.bounds.get(&term.dep) {
            Some(iv) => {
                restricted_bounds.insert(term.dep, *iv);
            }
            None => unbounded.push(BoundingCase::UnboundedDependency { dep: term.dep }),
        }
    }
    if !unbounded.is_empty() {
        return Ok(RobustnessOutcome::Indeterminate {
            enclosure: None,
            bounding_cases: unbounded,
            expression: expr.clone(),
            joint_domain: None,
            checked_proof: None,
        });
    }

    let restricted = JointBoxDomain::new(restricted_bounds)?;
    let proof = match compute_box_proof(expr, &restricted)? {
        Ok(p) => p,
        Err(missing) => {
            return Ok(RobustnessOutcome::Indeterminate {
                enclosure: None,
                bounding_cases: missing
                    .into_iter()
                    .map(|dep| BoundingCase::UnboundedDependency { dep })
                    .collect(),
                expression: expr.clone(),
                joint_domain: None,
                checked_proof: None,
            });
        }
    };

    if let Some(preferred) = check_threshold(proof.lower, proof.upper, req.threshold) {
        let contrast = build_enclosure_interval(
            proof.lower,
            proof.upper,
            expr.constant.unit,
            req.interval_metadata.clone(),
        )?;
        let cert = DecisionRobustness {
            decision: req.decision,
            a: req.a,
            b: req.b,
            expression: expr.digest()?,
            joint_domain: restricted.digest()?,
            checked_proof: proof.digest()?,
            contrast,
        };
        Ok(RobustnessOutcome::Certified {
            preferred,
            exact_cancellation: expr.terms.is_empty(),
            certificate: cert,
            expression: expr.clone(),
            joint_domain: restricted,
            checked_proof: proof,
        })
    } else {
        let witness = BoundingCase::BoxWitness {
            box_index: 0,
            argmin: proof.argmin.clone(),
            argmax: proof.argmax.clone(),
            lower: proof.lower,
            upper: proof.upper,
        };
        Ok(RobustnessOutcome::Indeterminate {
            enclosure: Some((proof.lower, proof.upper)),
            bounding_cases: vec![witness],
            expression: expr.clone(),
            joint_domain: Some(restricted),
            checked_proof: Some(proof),
        })
    }
}

/// Evaluate a box cover `{B_0, ..., B_{k-1}}` whose union covers the feasible
/// region. Computes conservative outward bounds over every box and certifies
/// preference ONLY if every box is feasible and clears the threshold on the
/// same side.
pub fn bound_contrast_over_boxes(
    req: &ContrastRequest,
    expr: &NormalizedExpression,
    cover: &[CoverBox],
) -> Result<RobustnessOutcome, Refusal> {
    if cover.is_empty() {
        return Err(Refusal::at(REF_110, "robust.cover.empty").expect("fixed 110"));
    }
    if req.threshold < Ratio::ZERO {
        return Err(Refusal::at(REF_110, "robust.threshold").expect("fixed 110"));
    }

    let mut hull_bounds: BTreeMap<Digest32, ExactBoxInterval> = BTreeMap::new();
    let mut global_lo: Option<Ratio> = None;
    let mut global_hi: Option<Ratio> = None;
    let mut bad_cases: Vec<BoundingCase> = Vec::new();

    for (idx, cbox) in cover.iter().enumerate() {
        if !cbox.a_feasible || !cbox.b_feasible {
            bad_cases.push(BoundingCase::InfeasibleBox {
                box_index: idx,
                a_feasible: cbox.a_feasible,
                b_feasible: cbox.b_feasible,
            });
            continue;
        }
        match compute_box_proof(expr, &cbox.domain)? {
            Err(missing) => {
                for dep in missing {
                    bad_cases.push(BoundingCase::UnboundedDependency { dep });
                }
            }
            Ok(proof) => {
                for term in &expr.terms {
                    let iv = cbox.domain.bounds[&term.dep];
                    hull_bounds
                        .entry(term.dep)
                        .and_modify(|h| {
                            if compare_decimal(iv.lo, h.lo) == Ordering::Less {
                                h.lo = iv.lo;
                            }
                            if compare_decimal(iv.hi, h.hi) == Ordering::Greater {
                                h.hi = iv.hi;
                            }
                        })
                        .or_insert(iv);
                }
                global_lo = Some(match global_lo {
                    Some(prev) => prev.min(proof.lower),
                    None => proof.lower,
                });
                global_hi = Some(match global_hi {
                    Some(prev) => prev.max(proof.upper),
                    None => proof.upper,
                });
                if check_threshold(proof.lower, proof.upper, req.threshold).is_none() {
                    bad_cases.push(BoundingCase::BoxWitness {
                        box_index: idx,
                        argmin: proof.argmin,
                        argmax: proof.argmax,
                        lower: proof.lower,
                        upper: proof.upper,
                    });
                }
            }
        }
    }

    if !bad_cases.is_empty() {
        return Ok(RobustnessOutcome::Indeterminate {
            enclosure: global_lo.zip(global_hi),
            bounding_cases: bad_cases,
            expression: expr.clone(),
            joint_domain: None,
            checked_proof: None,
        });
    }

    let (lo, hi) = (global_lo.expect("nonempty"), global_hi.expect("nonempty"));
    // Check that all boxes agree on the SAME preferred side (not one box A and another box B!).
    let Some(preferred) = check_threshold(lo, hi, req.threshold) else {
        let hull = JointBoxDomain::new(hull_bounds)?;
        let hull_proof = compute_box_proof(expr, &hull)?
            .map_err(|_| ref218("robust.cover.hull"))?;
        return Ok(RobustnessOutcome::Indeterminate {
            enclosure: Some((lo, hi)),
            bounding_cases: vec![BoundingCase::BoxWitness {
                box_index: 0,
                argmin: hull_proof.argmin,
                argmax: hull_proof.argmax,
                lower: lo,
                upper: hi,
            }],
            expression: expr.clone(),
            joint_domain: Some(hull),
            checked_proof: None,
        });
    };

    // Certify against the enclosing hull box proof (so the M0 stored box
    // verifier recomputes the certificate cleanly!).
    let hull = JointBoxDomain::new(hull_bounds)?;
    let hull_proof = compute_box_proof(expr, &hull)?
        .map_err(|_| ref218("robust.cover.hull"))?;
    if check_threshold(hull_proof.lower, hull_proof.upper, req.threshold) != Some(preferred) {
        return Ok(RobustnessOutcome::Indeterminate {
            enclosure: Some((hull_proof.lower, hull_proof.upper)),
            bounding_cases: vec![BoundingCase::BoxWitness {
                box_index: 0,
                argmin: hull_proof.argmin.clone(),
                argmax: hull_proof.argmax.clone(),
                lower: hull_proof.lower,
                upper: hull_proof.upper,
            }],
            expression: expr.clone(),
            joint_domain: Some(hull),
            checked_proof: Some(hull_proof),
        });
    }

    let contrast = build_enclosure_interval(
        hull_proof.lower,
        hull_proof.upper,
        expr.constant.unit,
        req.interval_metadata.clone(),
    )?;
    let cert = DecisionRobustness {
        decision: req.decision,
        a: req.a,
        b: req.b,
        expression: expr.digest()?,
        joint_domain: hull.digest()?,
        checked_proof: hull_proof.digest()?,
        contrast,
    };
    Ok(RobustnessOutcome::Certified {
        preferred,
        exact_cancellation: expr.terms.is_empty(),
        certificate: cert,
        expression: expr.clone(),
        joint_domain: hull,
        checked_proof: hull_proof,
    })
}

/// Evaluate an enumerated finite joint domain inside the enclosing box
/// (B3D-WP-01b-31: finite enumeration is evaluated directly without defining a
/// separate M0 stored domain format).
pub fn bound_contrast_finite(
    req: &ContrastRequest,
    expr: &NormalizedExpression,
    members: &[FiniteMember],
) -> Result<RobustnessOutcome, Refusal> {
    if members.is_empty() {
        return Err(Refusal::at(REF_110, "robust.finite.empty").expect("fixed 110"));
    }
    if req.threshold < Ratio::ZERO {
        return Err(Refusal::at(REF_110, "robust.threshold").expect("fixed 110"));
    }

    let mut min_val: Option<Ratio> = None;
    let mut max_val: Option<Ratio> = None;
    let mut hull_bounds: BTreeMap<Digest32, ExactBoxInterval> = BTreeMap::new();
    let mut bad_cases: Vec<BoundingCase> = Vec::new();
    let mut member_vals: Vec<(usize, Ratio)> = Vec::new();

    for (idx, m) in members.iter().enumerate() {
        if !m.a_feasible || !m.b_feasible {
            bad_cases.push(BoundingCase::FiniteMemberWitness {
                member_index: idx,
                value: None,
                a_feasible: m.a_feasible,
                b_feasible: m.b_feasible,
            });
            continue;
        }
        let mut missing_dep = false;
        for term in &expr.terms {
            if let Some(&q) = m.values.get(&term.dep) {
                hull_bounds
                    .entry(term.dep)
                    .and_modify(|h| {
                        if compare_decimal(q, h.lo) == Ordering::Less {
                            h.lo = q;
                        }
                        if compare_decimal(q, h.hi) == Ordering::Greater {
                            h.hi = q;
                        }
                    })
                    .or_insert(ExactBoxInterval { lo: q, hi: q });
            } else {
                bad_cases.push(BoundingCase::UnboundedDependency { dep: term.dep });
                missing_dep = true;
            }
        }
        if missing_dep {
            continue;
        }
        let val = expr.eval_point_exact(&m.values)?;
        member_vals.push((idx, val));
        min_val = Some(match min_val {
            Some(prev) => prev.min(val),
            None => val,
        });
        max_val = Some(match max_val {
            Some(prev) => prev.max(val),
            None => val,
        });
    }

    if !bad_cases.is_empty() {
        return Ok(RobustnessOutcome::Indeterminate {
            enclosure: min_val.zip(max_val),
            bounding_cases: bad_cases,
            expression: expr.clone(),
            joint_domain: None,
            checked_proof: None,
        });
    }

    let (lo, hi) = (min_val.expect("nonempty"), max_val.expect("nonempty"));
    if let Some(preferred) = check_threshold(lo, hi, req.threshold) {
        let hull = JointBoxDomain::new(hull_bounds)?;
        let mut argmin = BTreeMap::new();
        let mut argmax = BTreeMap::new();
        for term in &expr.terms {
            let (mn, mx) = if term.coef >= Ratio::ZERO {
                (EndpointChoice::Lo, EndpointChoice::Hi)
            } else {
                (EndpointChoice::Hi, EndpointChoice::Lo)
            };
            argmin.insert(term.dep, mn);
            argmax.insert(term.dep, mx);
        }
        let proof = CheckedProof {
            argmax,
            argmin,
            lower: lo,
            upper: hi,
        };
        let contrast = build_enclosure_interval(
            lo,
            hi,
            expr.constant.unit,
            req.interval_metadata.clone(),
        )?;
        let cert = DecisionRobustness {
            decision: req.decision,
            a: req.a,
            b: req.b,
            expression: expr.digest()?,
            joint_domain: hull.digest()?,
            checked_proof: proof.digest()?,
            contrast,
        };
        Ok(RobustnessOutcome::Certified {
            preferred,
            exact_cancellation: expr.terms.is_empty(),
            certificate: cert,
            expression: expr.clone(),
            joint_domain: hull,
            checked_proof: proof,
        })
    } else {
        let neg_t = req.threshold.checked_neg().unwrap_or(Ratio::ZERO);
        let witnesses: Vec<BoundingCase> = member_vals
            .into_iter()
            .filter(|(_, v)| *v <= req.threshold && *v >= neg_t || *v == lo || *v == hi)
            .map(|(member_index, v)| BoundingCase::FiniteMemberWitness {
                member_index,
                value: Some(v),
                a_feasible: true,
                b_feasible: true,
            })
            .collect();
        Ok(RobustnessOutcome::Indeterminate {
            enclosure: Some((lo, hi)),
            bounding_cases: witnesses,
            expression: expr.clone(),
            joint_domain: None,
            checked_proof: None,
        })
    }
}

// ---------------------------------------------------------------------------
// Provenance-preserving contrast derivation via BD-050's `derive`
// ---------------------------------------------------------------------------

/// Input bundle for [`derive_contrast_claim`]: both assessed totals (never
/// modified), all root claims referenced by the affine terms, and all
/// `Selection` claims of both totals.
pub struct ContrastProvenanceInputs<'a> {
    pub a_claim: &'a Claim,
    pub a_assessment: &'a ClaimAssessment,
    pub b_claim: &'a Claim,
    pub b_assessment: &'a ClaimAssessment,
    /// All root dependency claims (both retained and cancelled) with their assessments.
    pub dep_roots: &'a [(&'a Claim, &'a ClaimAssessment)],
    /// Every `Selection` input of both totals, retained unconditionally.
    pub selection_inputs: &'a [(&'a Claim, &'a ClaimAssessment)],
    pub verb: VerbScope,
    pub at: AssessAt,
    pub base_facts: StateFacts,
    pub transform_id: Digest32,
}

/// Derive the contrast `Claim` and its computed `ClaimAssessment` exclusively
/// through BD-050's [`derive`]:
/// - non-cancelled roots enter as `EdgeKind::Value`;
/// - cancelled roots remain `EdgeKind::Audit` inputs (preserving NL-7 confidentiality join);
/// - every `Selection` input of both totals is retained as `EdgeKind::Selection`;
/// - totals `a` and `b` are never mutated;
/// - an indeterminate contrast sets `straddles = true` so `derive` computes
///   `KnowledgeState::Indeterminate`.
pub fn derive_contrast_claim(
    normalized: &NormalizedContrast,
    outcome: &RobustnessOutcome,
    prov: &ContrastProvenanceInputs<'_>,
) -> Result<Derived, Refusal> {
    let mut dep_map: BTreeMap<ClaimId, (&Claim, &ClaimAssessment)> = BTreeMap::new();
    for &(c, a) in prov.dep_roots {
        dep_map.insert(c.id, (c, a));
    }

    let mut inputs: Vec<DeriveInput<'_>> = Vec::new();
    let mut seen: BTreeMap<ClaimId, EdgeKind> = BTreeMap::new();

    // Retained roots -> Value edges.
    for cid in &normalized.retained_roots {
        if let Some(&(c, a)) = dep_map.get(cid) {
            seen.insert(*cid, EdgeKind::Value);
            inputs.push(DeriveInput::new(c, a, EdgeKind::Value));
        }
    }
    // Cancelled roots -> Audit edges (keeps NL-7 confidentiality, does not downgrade evidence class).
    for cid in &normalized.cancelled_roots {
        if !seen.contains_key(cid)
            && let Some(&(c, a)) = dep_map.get(cid)
        {
            seen.insert(*cid, EdgeKind::Audit);
            inputs.push(DeriveInput::new(c, a, EdgeKind::Audit));
        }
    }
    // Selection inputs of both totals -> Selection edges (retained unconditionally).
    for &(c, a) in prov.selection_inputs {
        if let std::collections::btree_map::Entry::Vacant(e) = seen.entry(c.id) {
            e.insert(EdgeKind::Selection);
            inputs.push(DeriveInput::new(c, a, EdgeKind::Selection));
        }
    }
    // Both totals carry the deterministic base constants being subtracted;
    // attach them as Value edges when no retained uncertain Value/Selection
    // edges exist (exact cancellation), or as Audit edges otherwise, so
    // provenance and confidentiality from both totals are never lost.
    let has_value_or_selection = inputs
        .iter()
        .any(|i| matches!(i.edge, EdgeKind::Value | EdgeKind::Selection));
    let total_edge = if has_value_or_selection {
        EdgeKind::Audit
    } else {
        EdgeKind::Value
    };
    for &(c, a) in [(prov.a_claim, prov.a_assessment), (prov.b_claim, prov.b_assessment)].iter() {
        if let std::collections::btree_map::Entry::Vacant(e) = seen.entry(c.id) {
            e.insert(total_edge);
            inputs.push(DeriveInput::new(c, a, total_edge));
        }
    }

    let (repr, is_indeterminate, certified_enclosure) = match outcome {
        RobustnessOutcome::Certified { certificate, .. } => {
            let enc = match certificate.contrast().ends() {
                IntervalEnds::Closed { lo, hi } => Interval::new_exact(lo, hi).ok(),
                _ => None,
            };
            (
                Representation::Interval(certificate.contrast().clone()),
                false,
                enc,
            )
        }
        RobustnessOutcome::Indeterminate { enclosure, .. } => {
            let horizon = TimeInterval::new(
                *prov.a_claim.time.valid.lo(),
                *prov.a_claim.time.valid.hi(),
            )
            .map_err(|_| ref218("robust.contrast.horizon"))?;
            let meta = IntervalMetadata {
                target: prov.a_claim.id.0,
                population: prov.a_claim.subject.0,
                horizon,
                conditioning: prov.b_claim.id.0,
                method: prov.transform_id,
                scope: IntervalScope::Marginal,
            };
            let repr = match enclosure {
                Some((lo, hi)) => Representation::Interval(build_enclosure_interval(
                    *lo,
                    *hi,
                    normalized.expression.constant.unit,
                    meta,
                )?),
                None => Representation::Refused(
                    Refusal::at(REF_110, "robust.indeterminate").expect("fixed 110"),
                ),
            };
            (repr, true, None)
        }
    };

    let mut facts = prov.base_facts.clone();
    if is_indeterminate {
        facts.straddles = true;
    }
    if facts.rows == RowState::NotObservable {
        // preserve caller fact verbatim
    }

    let spec = DeriveSpec {
        subject: prov.a_claim.subject,
        measurand: prov.a_claim.measurand.clone(),
        family: prov.a_claim.family.clone(),
        qty: prov.a_claim.qty.clone(),
        support: prov.a_claim.support.clone(),
        additivity: prov.a_claim.additivity.clone(),
        repr,
        epistemic: if is_indeterminate {
            EpistemicStatus::KnownUnknown
        } else {
            EpistemicStatus::KnownKnown
        },
        absence: None,
        uu: None,
        validity: prov.a_claim.validity.clone(),
        docs: vec![],
        origin: prov.a_claim.origin.clone(),
        forecast: None,
        time: prov.a_claim.time.clone(),
        determinism: prov.a_claim.determinism,
        supersedes: None,
    };

    let transform = Transform {
        digest: prov.transform_id,
        kind: TransformKind::DesignEstimator,
        fallback: None,
        certified_enclosure,
        estimator: None,
    };

    let ctx = AssessmentContext {
        at: prov.at.clone(),
        facts: &facts,
        own_calibration: &[],
    };

    derive(spec, &inputs, &transform, &prov.verb, &[], &ctx)
}

// ---------------------------------------------------------------------------
// Independent Verifier (`verify_robustness` & `verify_robustness_bytes`)
// ---------------------------------------------------------------------------

/// Verified result of [`verify_robustness`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VerifiedRobustness {
    pub preferred: Preferred,
    pub exact_cancellation: bool,
    pub lower: Ratio,
    pub upper: Ratio,
    pub certificate_digest: Digest32,
}

/// Independently verify a [`DecisionRobustness`] certificate and its three
/// P-8 CAS object byte payloads (`expression_bytes`, `domain_bytes`,
/// `proof_bytes`) against the two alternatives' affine totals and claims.
///
/// Refuses `FFOREST-REF-218` (exit 8) on ANY of:
/// - non-canonical P-8 encoding (including unsorted terms or duplicate `dep`);
/// - digest mismatch on `expression`, `joint_domain`, or `checked_proof`;
/// - re-normalized expression differing from `expression_bytes`;
/// - `argmin`/`argmax` choosing an endpoint that is not the minimizing/maximizing
///   end for the term's coefficient sign, or missing/extra dependency keys;
/// - recomputed exact rational `lower`/`upper` not matching `checked_proof`;
/// - tampered `contrast` interval or non-Enclosure/probability-bearing contrast;
/// - certificate not strictly clearing `threshold`.
#[allow(clippy::too_many_arguments)]
pub fn verify_robustness_bytes(
    cert_bytes: &[u8],
    a_claim: &Claim,
    a_total: &AffineTotal,
    b_claim: &Claim,
    b_total: &AffineTotal,
    expression_bytes: &[u8],
    domain_bytes: &[u8],
    proof_bytes: &[u8],
    threshold: Ratio,
) -> Result<VerifiedRobustness, Refusal> {
    if threshold < Ratio::ZERO {
        return Err(ref218("robust.verify.threshold"));
    }

    // 1. Strict canonical P-8 decoding of all four objects (refuses 218 on non-P-8/unsorted/dup).
    let cert = DecisionRobustness::from_p8_bytes(cert_bytes)?;
    let expr = NormalizedExpression::from_p8_bytes(expression_bytes)?;
    let domain = JointBoxDomain::from_p8_bytes(domain_bytes)?;
    let proof = CheckedProof::from_p8_bytes(proof_bytes)?;

    // 2. ClaimRef identity checks.
    if cert.a().id != a_claim.id || cert.b().id != b_claim.id {
        return Err(ref218("robust.verify.claim_ref"));
    }

    // 3. Recompute all three CAS object digests under their FMT-ROBUST-1/* contexts.
    if Digest32::derive(FMT_ROBUST_1_EXPRESSION_DOMAIN, expression_bytes) != cert.expression() {
        return Err(ref218("robust.verify.expression_digest"));
    }
    if Digest32::derive(FMT_ROBUST_1_JOINT_DOMAIN, domain_bytes) != cert.joint_domain() {
        return Err(ref218("robust.verify.joint_domain_digest"));
    }
    if Digest32::derive(FMT_ROBUST_1_PROOF_DOMAIN, proof_bytes) != cert.checked_proof() {
        return Err(ref218("robust.verify.proof_digest"));
    }

    // 4. Independently re-normalize `a_total - b_total` and assert exact match.
    let re_normalized = normalize_contrast(a_total, b_total)?;
    if re_normalized.expression != expr {
        return Err(ref218("robust.verify.expression_mismatch"));
    }

    // 5. Verify exact key-set alignment across expression, domain, argmin, argmax.
    if domain.bounds.len() != expr.terms.len()
        || proof.argmin.len() != expr.terms.len()
        || proof.argmax.len() != expr.terms.len()
    {
        return Err(ref218("robust.verify.key_set"));
    }

    // 6. Independently check each argmin/argmax endpoint against its coefficient sign
    //    and recompute lower and upper in exact rationals.
    let mut work = WorkBudget::default();
    let mut lower = exact_qty_to_wide(expr.constant, &mut work)?;
    let mut upper = lower.clone();

    for term in &expr.terms {
        let iv = domain
            .bounds
            .get(&term.dep)
            .ok_or_else(|| ref218("robust.verify.missing_domain_dep"))?;
        let chosen_min = *proof
            .argmin
            .get(&term.dep)
            .ok_or_else(|| ref218("robust.verify.missing_argmin_dep"))?;
        let chosen_max = *proof
            .argmax
            .get(&term.dep)
            .ok_or_else(|| ref218("robust.verify.missing_argmax_dep"))?;

        let (expected_min, expected_max) = if term.coef > Ratio::ZERO {
            (EndpointChoice::Lo, EndpointChoice::Hi)
        } else if term.coef < Ratio::ZERO {
            (EndpointChoice::Hi, EndpointChoice::Lo)
        } else {
            return Err(ref218("robust.verify.zero_coef_in_expression"));
        };
        if chosen_min != expected_min {
            return Err(ref218("robust.verify.wrong_argmin"));
        }
        if chosen_max != expected_max {
            return Err(ref218("robust.verify.wrong_argmax"));
        }

        let min_qty = match chosen_min {
            EndpointChoice::Lo => iv.lo,
            EndpointChoice::Hi => iv.hi,
        };
        let max_qty = match chosen_max {
            EndpointChoice::Lo => iv.lo,
            EndpointChoice::Hi => iv.hi,
        };

        let c = WideFrac::from_ratio(term.coef);
        let lo_term = c
            .mul(&exact_qty_to_wide(min_qty, &mut work)?, &mut work)
            .map_err(|_| ref218("robust.verify.arithmetic"))?;
        let hi_term = c
            .mul(&exact_qty_to_wide(max_qty, &mut work)?, &mut work)
            .map_err(|_| ref218("robust.verify.arithmetic"))?;
        lower = lower
            .add(&lo_term, &mut work)
            .map_err(|_| ref218("robust.verify.arithmetic"))?;
        upper = upper
            .add(&hi_term, &mut work)
            .map_err(|_| ref218("robust.verify.arithmetic"))?;
    }

    let recomputed_lower = wide_to_ratio(&lower)?;
    let recomputed_upper = wide_to_ratio(&upper)?;
    if recomputed_lower != proof.lower || recomputed_upper != proof.upper {
        return Err(ref218("robust.verify.bound_mismatch"));
    }

    // 7. Recompute contrast outward enclosure interval and assert exact match.
    let expected_contrast = build_enclosure_interval(
        recomputed_lower,
        recomputed_upper,
        expr.constant.unit,
        cert.contrast().metadata().clone(),
    )?;
    if cert.contrast().kind() != IntervalKind::Enclosure
        || cert.contrast().level().is_some()
        || cert.contrast().ends() != expected_contrast.ends()
    {
        return Err(ref218("robust.verify.contrast_mismatch"));
    }

    // 8. Check strict threshold clearance.
    let Some(preferred) = check_threshold(recomputed_lower, recomputed_upper, threshold) else {
        return Err(ref218("robust.verify.does_not_clear_threshold"));
    };

    Ok(VerifiedRobustness {
        preferred,
        exact_cancellation: expr.terms.is_empty(),
        lower: recomputed_lower,
        upper: recomputed_upper,
        certificate_digest: Digest32::derive(FMT_ROBUST_1_DOMAIN, cert_bytes),
    })
}

/// Typed convenience wrapper over [`verify_robustness_bytes`].
#[allow(clippy::too_many_arguments)]
pub fn verify_robustness(
    cert: &DecisionRobustness,
    a_claim: &Claim,
    a_total: &AffineTotal,
    b_claim: &Claim,
    b_total: &AffineTotal,
    expression: &NormalizedExpression,
    domain: &JointBoxDomain,
    proof: &CheckedProof,
    threshold: Ratio,
) -> Result<VerifiedRobustness, Refusal> {
    verify_robustness_bytes(
        &cert.p8_bytes()?,
        a_claim,
        a_total,
        b_claim,
        b_total,
        &expression.p8_bytes()?,
        &domain.p8_bytes()?,
        &proof.p8_bytes()?,
        threshold,
    )
}

/// Helper to add a shared [`AffineTerm`] to an [`AffineTotal`] (useful for
/// metamorphic tests and contrast construction).
pub fn add_term_to_total(total: &AffineTotal, constant_delta: ExactQty, term: AffineTerm) -> Result<AffineTotal, Refusal> {
    let constant = eval_exact_qty_add(total.constant, constant_delta)?;
    let mut terms = total.terms.clone();
    terms.push(term);
    Ok(AffineTotal { constant, terms })
}

#[cfg(test)]
mod tests;

#[cfg(test)]
pub mod robust_props;
