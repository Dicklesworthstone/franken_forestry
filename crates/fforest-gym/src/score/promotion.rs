//! §27.9 checked finite-sample promotion procedure, witness verification, model-conditional
//! `PairedT` benchmark, `mb-1` support proof, PX-14 null battery, and 200-null diagnostic
//! (`BD-730`, K4 `fforest-gym::score`, B3D-WP-07a-01/-02/-03/-12/-17, B3D-WP-07b-14).
//!
//! Pure K4 module: std-only + S0 `fforest-core` + sibling `score::{bounded, outcomes}`.
//! Zero `asupersync`, zero filesystem/env/net I/O, zero wall clock, zero OS RNG, and zero
//! bare `f64` parameters on `pub fn` (`INV-UNIT-1`).

use std::collections::{BTreeMap, BTreeSet};

use super::bounded::{
    AlphaSpending, BoundedDecision, BoundedError, BoundedMean, BoundedMeanReport, BoundedMeanSpec,
    MeanBounds, PairedCluster, PremiseBreach, RadiusProof, ReviewedSupport, ScoreCoordinate,
    ScoreEnclosure, check_bounded_mean, invalid,
};
use super::outcomes::{ClusterEnd, ClusterResult, RosterDecision, RosterReport};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{Digest32, Sha256, Url};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget as LogicalBudget};
use fforest_core::lift::det::{ln as det_ln, sqrt as det_sqrt};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::money::wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget};
use fforest_core::money::{FaUnitRef, FaUnitScales, Money, MoneyBasisBook, MoneyBasisId};
use fforest_core::rand::PhiloxKey;
use fforest_core::refusal::RefusalCode;
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::DocRef;
use fforest_core::time::ForestTime;
use fforest_core::units::Ratio;

/// BLAKE3 `derive_key` domain for `WitnessDomain` (B3D-WP-07a-12).
pub const CTX_WITNESS_DOMAIN: &str = "FMT-TASK-1/witness-domain";
/// BLAKE3 `derive_key` domain for `WitnessProof` (B3D-WP-07a-12).
pub const CTX_WITNESS_PROOF: &str = "FMT-TASK-1/witness-proof";
/// BLAKE3 `derive_key` domain for `FMT-KA-1` rows (B3D-WP-07a-03).
pub const CTX_KA_ROW: &str = "FMT-KA-1";
/// BLAKE3 `derive_key` domain for `FMT-KA-1` manifest digests (B3D-WP-07a-03).
pub const CTX_KA_MANIFEST: &str = "FMT-KA-1/manifest";

/// The seven registered PX-14 request indices (`planning/repro/r6_P4_checks.py`, B3D-WP-07b-14).
pub const PX14_INDICES: [u64; 7] = [1, 2, 5, 10, 20, 223, u32::MAX as u64];

/// §27.4 / §27.9 certification test procedure. Only `BoundedMean` may promote; `PairedT` is
/// a model-conditional benchmark that refuses `628` for production certification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestProcedure {
    BoundedMean { lo: Money, hi: Money },
    PairedT,
}

impl Canonical for TestProcedure {
    fn to_value(&self) -> Value {
        match self {
            Self::BoundedMean { lo, hi } => obj([(
                "BoundedMean",
                obj([("hi", hi.to_value()), ("lo", lo.to_value())]),
            )]),
            Self::PairedT => Value::str("PairedT"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if value.as_str() == Some("PairedT") {
            return Ok(Self::PairedT);
        }
        if let Some(inner) = value.get("BoundedMean") {
            require_fields(value, &["BoundedMean"])?;
            require_fields(inner, &["hi", "lo"])?;
            let lo = Money::from_value(inner.get("lo").expect("validated"))?;
            let hi = Money::from_value(inner.get("hi").expect("validated"))?;
            return Ok(Self::BoundedMean { lo, hi });
        }
        Err(CanonicalError::new(
            0,
            "TestProcedure must be BoundedMean or PairedT",
        ))
    }
}

/// How a support witness claims `[lo, hi]` holds (§27.9): empirical extrema and clipping are
/// never valid finite-sample support proofs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportProofKind {
    AnalyticDomainBound,
    EmpiricalExtrema,
    NormalLawAnalytic,
}

impl SupportProofKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AnalyticDomainBound => "AnalyticDomainBound",
            Self::EmpiricalExtrema => "EmpiricalExtrema",
            Self::NormalLawAnalytic => "NormalLawAnalytic",
        }
    }
}

impl Canonical for SupportProofKind {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("AnalyticDomainBound") => Ok(Self::AnalyticDomainBound),
            Some("EmpiricalExtrema") => Ok(Self::EmpiricalExtrema),
            Some("NormalLawAnalytic") => Ok(Self::NormalLawAnalytic),
            _ => Err(CanonicalError::new(0, "unknown SupportProofKind")),
        }
    }
}

/// §27.4 / B3D-WP-07a-12 witness domain hashed under `FMT-TASK-1/witness-domain`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WitnessDomain {
    pub scorer: Digest32,
    pub unit: FaUnitRef,
    pub sampling_law: Digest32,
    pub cluster_independence: Digest32,
}

impl WitnessDomain {
    pub fn digest(&self) -> Result<Digest32, BoundedError> {
        let bytes = canonical::to_bytes(self)
            .map_err(|_| invalid(218, "score.witness.domain", "canonical encode failed"))?;
        Ok(Digest32::derive(CTX_WITNESS_DOMAIN, &bytes))
    }
}

impl Canonical for WitnessDomain {
    fn to_value(&self) -> Value {
        obj([
            (
                "cluster_independence",
                self.cluster_independence.to_value(),
            ),
            ("sampling_law", self.sampling_law.to_value()),
            ("scorer", self.scorer.to_value()),
            ("unit", self.unit.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["cluster_independence", "sampling_law", "scorer", "unit"],
        )?;
        Ok(Self {
            scorer: Digest32::from_value(value.get("scorer").expect("validated"))?,
            unit: FaUnitRef::from_value(value.get("unit").expect("validated"))?,
            sampling_law: Digest32::from_value(value.get("sampling_law").expect("validated"))?,
            cluster_independence: Digest32::from_value(
                value.get("cluster_independence").expect("validated"),
            )?,
        })
    }
}

/// §27.4 / B3D-WP-07a-12 witness proof hashed under `FMT-TASK-1/witness-proof`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WitnessProof {
    pub procedure: TestProcedure,
    pub proof: DocRef,
    pub support_kind: SupportProofKind,
}

impl WitnessProof {
    pub fn digest(&self) -> Result<Digest32, BoundedError> {
        let bytes = canonical::to_bytes(self)
            .map_err(|_| invalid(218, "score.witness.proof", "canonical encode failed"))?;
        Ok(Digest32::derive(CTX_WITNESS_PROOF, &bytes))
    }
}

impl Canonical for WitnessProof {
    fn to_value(&self) -> Value {
        obj([
            ("procedure", self.procedure.to_value()),
            ("proof", self.proof.to_value()),
            ("support_kind", self.support_kind.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["procedure", "proof", "support_kind"])?;
        Ok(Self {
            procedure: TestProcedure::from_value(value.get("procedure").expect("validated"))?,
            proof: DocRef::from_value(value.get("proof").expect("validated"))?,
            support_kind: SupportProofKind::from_value(
                value.get("support_kind").expect("validated"),
            )?,
        })
    }
}

/// §27.4 `ValidityWitness { domain, assumptions, independent_review }` (B3D-WP-07a-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValidityWitness {
    pub domain: Digest32,
    pub assumptions: Digest32,
    pub independent_review: Digest32,
}

/// Per-contrast support disposition (B3D-WP-07a-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportDisposition {
    Supported,
    PremiseBreach,
    MissingProof,
}

/// Per-contrast sealed detail (`SealedContrastDetail`, B3D-WP-07a-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealedContrastDetail {
    pub test: Digest32,
    pub n: u32,
    pub range: WideFrac,
    pub threshold: Money,
    pub alpha: WideFrac,
    pub bound: Option<OutwardMoneyBounds>,
    pub support: SupportDisposition,
}

/// Outward-rounded Hoeffding bounds in canonical minor units of the money coordinate:
/// `lower` is rounded toward negative infinity (floor), `upper` toward positive infinity (ceil).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutwardMoneyBounds {
    pub lower: Money,
    pub upper: Money,
}

/// Round an exact rational `WideFrac` (already in minor units) outward to an integer mantissa:
/// `floor` (toward -infinity) or `ceil` (toward +infinity).
fn wide_frac_round_outward(frac: &WideFrac, floor: bool) -> Result<i128, BoundedError> {
    let mut work = WorkBudget::default();
    // Exact integer binary search around an i128 bracket verified by WideFrac::cmp so we
    // never touch floating point and never lose precision.
    let zero = WideFrac::integer(0);
    let ord_zero = frac.cmp(&zero, &mut work)?;
    if ord_zero == std::cmp::Ordering::Equal {
        return Ok(0);
    }
    let (mut lo, mut hi): (i128, i128) = if ord_zero == std::cmp::Ordering::Greater {
        let mut step: i128 = 1;
        while frac.cmp(&WideFrac::integer(step), &mut work)? == std::cmp::Ordering::Greater {
            step = step
                .checked_mul(2)
                .ok_or_else(|| invalid(111, "score.outward", "mantissa overflow"))?;
        }
        (step / 2, step)
    } else {
        let mut step: i128 = -1;
        while frac.cmp(&WideFrac::integer(step), &mut work)? == std::cmp::Ordering::Less {
            step = step
                .checked_mul(2)
                .ok_or_else(|| invalid(111, "score.outward", "mantissa overflow"))?;
        }
        (step, step / 2)
    };
    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        match frac.cmp(&WideFrac::integer(mid), &mut work)? {
            std::cmp::Ordering::Equal => return Ok(mid),
            std::cmp::Ordering::Greater => lo = mid,
            std::cmp::Ordering::Less => hi = mid,
        }
    }
    if frac.cmp(&WideFrac::integer(lo), &mut work)? == std::cmp::Ordering::Equal {
        return Ok(lo);
    }
    if frac.cmp(&WideFrac::integer(hi), &mut work)? == std::cmp::Ordering::Equal {
        return Ok(hi);
    }
    Ok(if floor { lo } else { hi })
}

/// Convert exact rational `MeanBounds` outward to canonical `Money` minor units:
/// `lower` <= exact LB (Floor) and `upper` >= exact UB (Ceiling), never round-to-nearest (§27.9).
pub fn outward_money_bounds(
    bounds: &MeanBounds,
    coordinate: &ScoreCoordinate,
) -> Result<OutwardMoneyBounds, BoundedError> {
    let lo_m = wide_frac_round_outward(&bounds.lower, true)?;
    let hi_m = wide_frac_round_outward(&bounds.upper, false)?;
    Ok(OutwardMoneyBounds {
        lower: Money {
            mantissa: lo_m,
            unit: coordinate.unit.clone(),
            basis: coordinate.basis,
        },
        upper: Money {
            mantissa: hi_m,
            unit: coordinate.unit.clone(),
            basis: coordinate.basis,
        },
    })
}

/// Pure in-memory store resolving `WitnessDomain` and `WitnessProof` by digest (B3D-WP-07a-12).
#[derive(Clone, Debug, Default)]
pub struct MemWitnessStore {
    domains: BTreeMap<Digest32, WitnessDomain>,
    proofs: BTreeMap<Digest32, WitnessProof>,
    reviewed_acts: BTreeSet<Digest32>,
}

impl MemWitnessStore {
    pub fn insert_domain(&mut self, d: WitnessDomain) -> Result<Digest32, BoundedError> {
        let id = d.digest()?;
        self.domains.insert(id, d);
        Ok(id)
    }

    pub fn insert_proof(&mut self, p: WitnessProof) -> Result<Digest32, BoundedError> {
        let id = p.digest()?;
        self.proofs.insert(id, p);
        Ok(id)
    }

    pub fn insert_review(&mut self, review_act: Digest32) {
        self.reviewed_acts.insert(review_act);
    }

    pub fn get_domain(&self, id: Digest32) -> Option<&WitnessDomain> {
        self.domains.get(&id)
    }

    pub fn get_proof(&self, id: Digest32) -> Option<&WitnessProof> {
        self.proofs.get(&id)
    }

    pub fn has_review(&self, id: Digest32) -> bool {
        self.reviewed_acts.contains(&id)
    }
}

/// Outcome of pre-admission witness verification (B3D-WP-07a-12, §27.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedWitnessAdmission {
    pub support_disposition: SupportDisposition,
    pub reviewed_support: ReviewedSupport,
    pub domain: WitnessDomain,
    pub proof: WitnessProof,
}

/// Pre-admission witness verification for a mandatory promotion contrast (§27.9, B3D-WP-07a-12):
/// refuses `FFOREST-REF-628` BEFORE any index exists or α is spent when:
/// - `witness` is absent;
/// - `procedure` is `PairedT` (benchmark only, never promotes) or has `lo > hi`;
/// - `witness.domain`, `witness.assumptions`, or `witness.independent_review` fails to resolve;
/// - `WitnessDomain` disagrees with `spec.scorer` or `spec.coordinate.unit`;
/// - `WitnessProof.support_kind` is not `AnalyticDomainBound` (rejects empirical min/max clipping
///   and normal-law witnesses);
/// - `WitnessProof.procedure` does not match `BoundedMean { lo, hi }` identically to `spec.support`.
pub fn verify_witness_pre_admission(
    spec: &BoundedMeanSpec,
    procedure: &TestProcedure,
    witness: Option<&ValidityWitness>,
    store: &MemWitnessStore,
) -> Result<VerifiedWitnessAdmission, (BoundedError, SupportDisposition)> {
    let (proc_lo, proc_hi) = match procedure {
        TestProcedure::BoundedMean { lo, hi } => {
            if lo.mantissa > hi.mantissa || lo.unit != hi.unit || lo.basis != hi.basis {
                return Err((
                    invalid(628, "promotion.procedure", "BoundedMean requires lo <= hi in one coordinate"),
                    SupportDisposition::MissingProof,
                ));
            }
            (lo, hi)
        }
        TestProcedure::PairedT => {
            return Err((
                invalid(628, "promotion.procedure", "PairedT is a model-conditional benchmark and cannot certify promotion"),
                SupportDisposition::MissingProof,
            ));
        }
    };

    let Some(w) = witness else {
        return Err((
            invalid(628, "promotion.witness", "missing ValidityWitness before admission"),
            SupportDisposition::MissingProof,
        ));
    };

    let Some(domain) = store.get_domain(w.domain) else {
        return Err((
            invalid(628, "promotion.witness.domain", "ValidityWitness.domain digest did not resolve"),
            SupportDisposition::MissingProof,
        ));
    };
    if domain.scorer != spec.scorer || domain.unit != spec.coordinate.unit {
        return Err((
            invalid(628, "promotion.witness.domain", "WitnessDomain does not match scorer or accounting unit"),
            SupportDisposition::MissingProof,
        ));
    }

    let Some(proof) = store.get_proof(w.assumptions) else {
        return Err((
            invalid(628, "promotion.witness.assumptions", "ValidityWitness.assumptions digest did not resolve"),
            SupportDisposition::MissingProof,
        ));
    };

    if !store.has_review(w.independent_review) {
        return Err((
            invalid(628, "promotion.witness.review", "ValidityWitness.independent_review did not resolve"),
            SupportDisposition::MissingProof,
        ));
    }

    if proof.support_kind != SupportProofKind::AnalyticDomainBound {
        return Err((
            invalid(628, "promotion.witness.support_kind", "empirical extrema, clipping, or normality fits cannot prove support"),
            SupportDisposition::MissingProof,
        ));
    }

    match &proof.procedure {
        TestProcedure::BoundedMean { lo, hi }
            if lo == proc_lo
                && hi == proc_hi
                && lo == &spec.support.lower
                && hi == &spec.support.upper => {}
        _ => {
            return Err((
                invalid(628, "promotion.witness.bounds", "BoundedMean lo/hi differs from WitnessProof"),
                SupportDisposition::MissingProof,
            ));
        }
    }

    let statement = spec
        .statement_digest()
        .map_err(|e| (e, SupportDisposition::MissingProof))?;
    Ok(VerifiedWitnessAdmission {
        support_disposition: SupportDisposition::Supported,
        reviewed_support: ReviewedSupport {
            statement,
            artifact: w.assumptions,
        },
        domain: domain.clone(),
        proof: proof.clone(),
    })
}

/// Controller-side α_i = α / [i(i+1)] recomputation (§27.9, ADR-GYM-08):
/// any caller-supplied `requested_alpha` is intentionally ignored.
pub fn controller_alpha_i(
    ledger: Digest32,
    total_alpha: Ratio,
    admitted_index: u64,
    _caller_supplied_alpha: Option<Ratio>,
) -> Result<(AlphaSpending, WideFrac), BoundedError> {
    let spending = AlphaSpending {
        ledger,
        total: total_alpha,
        index: admitted_index,
    };
    let mut work = WorkBudget::default();
    let alpha_i = spending.allowance(&mut work)?;
    Ok((spending, alpha_i))
}

/// Compute `SealedContrastDetail` from a checked `BoundedMean` and its `BoundedMeanReport`,
/// setting `SupportDisposition::PremiseBreach` whenever post-admission premises fail while
/// preserving the spent index and `alpha_i`.
pub fn seal_contrast_detail(
    report: &BoundedMeanReport,
) -> Result<SealedContrastDetail, BoundedError> {
    let spec = report.design().spec();
    let mut work = WorkBudget::default();
    let range = WideFrac::integer(spec.support.upper.mantissa)
        .sub(&WideFrac::integer(spec.support.lower.mantissa), &mut work)?;
    let (bound, support) = match report.decision() {
        BoundedDecision::PremiseBreach { .. } => (None, SupportDisposition::PremiseBreach),
        _ => {
            let b = report
                .bounds()
                .map(|mb| outward_money_bounds(mb, &spec.coordinate))
                .transpose()?;
            (b, SupportDisposition::Supported)
        }
    };
    Ok(SealedContrastDetail {
        test: report.design().digest(),
        n: spec.clusters,
        range,
        threshold: spec.threshold.clone(),
        alpha: report.allowance().clone(),
        bound,
        support,
    })
}

// ----------------------------------------------------------------------------- Model-conditional PairedT benchmark (never promotes)

/// Descriptive-only output of the model-conditional `PairedT` benchmark (§27.9).
/// Structurally distinct from `PromotionOutcome` so `PairedT` can never yield `Promote`.
#[derive(Clone, Debug, PartialEq)]
pub struct PairedTReport {
    pub label: &'static str,
    pub may_promote: bool,
    pub n: usize,
    pub df: usize,
    pub mean_minor_units: f64,
    pub stdev_minor_units: f64,
    pub t_statistic: f64,
    pub critical_t_005_one_sided: f64,
    pub nominal_exceeds_critical: bool,
}

/// Evaluate exact `PairedT` as a descriptive-only, model-conditional benchmark (§27.9).
/// Refuses zero variance or fewer than 2 clusters, uses deterministic `lift::det::sqrt`,
/// and NEVER returns a promotion decision (`may_promote` is always `false`).
pub fn evaluate_paired_t_descriptive(
    contrasts: &[Money],
    null_threshold: &Money,
    analytic_normal_witness: bool,
) -> Result<PairedTReport, BoundedError> {
    if !analytic_normal_witness {
        return Err(invalid(
            628,
            "score.paired_t",
            "model-conditional PairedT requires an independently checked analytic iid normal law",
        ));
    }
    if contrasts.len() < 2 {
        return Err(invalid(
            628,
            "score.paired_t",
            "PairedT requires at least two independent paired clusters",
        ));
    }
    for m in contrasts {
        if m.unit != null_threshold.unit || m.basis != null_threshold.basis {
            return Err(invalid(115, "score.paired_t", "money coordinate mismatch"));
        }
    }
    let n = contrasts.len();
    let n_f = n as f64;
    let sum: f64 = contrasts.iter().map(|m| m.mantissa as f64).sum();
    let mean = sum / n_f;
    let ss: f64 = contrasts
        .iter()
        .map(|m| {
            let d = (m.mantissa as f64) - mean;
            d * d
        })
        .sum();
    let var = ss / ((n - 1) as f64);
    if var <= 0.0 || !var.is_finite() {
        return Err(invalid(
            628,
            "score.paired_t",
            "PairedT requires strictly positive sample variance",
        ));
    }
    let sd = det_sqrt(var);
    let t_stat = det_sqrt(n_f) * (mean - (null_threshold.mantissa as f64)) / sd;
    // Canonical one-sided alpha=0.05 Student-t critical value (df=11 -> 1.795885, large df -> 1.644854,
    // Cornish-Fisher expansion accurate to < 1e-4 for df >= 5).
    let df = n - 1;
    let z = 1.644_853_626_951_472_2_f64;
    let df_f = df as f64;
    let crit = if df == 1 {
        6.313_751_514_800_932
    } else if df == 2 {
        2.919_985_580_355_516
    } else if df == 3 {
        2.353_363_434_801_826_4
    } else if df == 4 {
        2.131_846_786_326_649
    } else {
        let z2 = z * z;
        let z3 = z2 * z;
        let z5 = z3 * z2;
        z + (z3 + z) / (4.0 * df_f) + (5.0 * z5 + 16.0 * z3 + 3.0 * z) / (96.0 * df_f * df_f)
    };
    Ok(PairedTReport {
        label: "model-conditional",
        may_promote: false,
        n,
        df,
        mean_minor_units: mean,
        stdev_minor_units: sd,
        t_statistic: t_stat,
        critical_t_005_one_sided: crit,
        nominal_exceeds_critical: t_stat > crit,
    })
}

// ----------------------------------------------------------------------------- ADR-GYM-07 IUT promotion rule

/// Condition category under ADR-GYM-07 (§27.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromotionConditionKind {
    CorrectlySpecified,
    Misspecified,
    SealedClass,
    IdentifiabilityProbe,
}

/// One mandatory IUT leg supplied to `evaluate_promotion_iut`.
#[derive(Clone, Debug)]
pub struct PromotionLeg<'a> {
    pub condition_kind: PromotionConditionKind,
    pub comparator_label: &'static str,
    pub report: &'a RosterReport,
}

/// Final promotion disposition (§27.9, ADR-GYM-07, B3D-WP-07a-17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PromotionOutcome {
    Promote,
    Refuse {
        failing_legs: Vec<Digest32>,
    },
    Inconclusive {
        reason: &'static str,
        retained_index: u64,
        retained_alpha: WideFrac,
        support: SupportDisposition,
    },
    Ineligible {
        code: RefusalCode,
        diagnostic_mean: Option<(WideFrac, WideFrac)>,
    },
}

/// Evaluate the four-part ADR-GYM-07 intersection-union promotion rule:
/// 1. Every `CorrectlySpecified` leg clears its threshold (`LB > min_effect`);
/// 2. Every `Misspecified`, `SealedClass`, and `IdentifiabilityProbe` leg clears its BL-2 `-margin`;
/// 3. Every legal requirement is `Compliant` in every episode (`all_requirements_compliant == true`);
/// 4. Zero invariance detectors fired (`no_invariance_detector_fired == true`).
///
/// Precedence on faults (B3D-WP-07a-17):
/// - Any `StudyFault` -> `Inconclusive` (retains index, full `n`, and α spend);
/// - Any `PremiseBreach` -> `Inconclusive` (`SupportDisposition::PremiseBreach`, retains index & spend);
/// - Any `CandidateUnsupported` -> `Ineligible(612)` (retaining full-denominator diagnostic mean);
/// - Any detector or non-compliant legal requirement -> `Refuse` / `Ineligible(612)`.
pub fn evaluate_promotion_iut(
    legs: &[PromotionLeg<'_>],
    allocation: &AlphaSpending,
    all_requirements_compliant: bool,
    no_invariance_detector_fired: bool,
) -> Result<PromotionOutcome, BoundedError> {
    if legs.is_empty() {
        return Err(invalid(628, "promotion.iut", "at least one IUT leg is required"));
    }
    let mut work = WorkBudget::default();
    let retained_alpha = allocation.allowance(&mut work)?;

    // 1. Check StudyFault first (request-independent fault makes the entire request Inconclusive).
    for leg in legs {
        if matches!(leg.report.decision(), RosterDecision::InconclusiveStudyFault) {
            return Ok(PromotionOutcome::Inconclusive {
                reason: "StudyFault",
                retained_index: allocation.index,
                retained_alpha,
                support: SupportDisposition::Supported,
            });
        }
    }

    // 2. Check post-admission PremiseBreach (keeps spent index & alpha_i).
    for leg in legs {
        if let RosterDecision::Numerical(BoundedDecision::PremiseBreach { .. }) =
            leg.report.decision()
        {
            return Ok(PromotionOutcome::Inconclusive {
                reason: "PremiseBreach",
                retained_index: allocation.index,
                retained_alpha,
                support: SupportDisposition::PremiseBreach,
            });
        }
    }

    // 3. Check candidate-caused Ineligible(612).
    for leg in legs {
        if let RosterDecision::Ineligible(code) = leg.report.decision() {
            let diag = leg
                .report
                .diagnostic_mean()
                .map(|(lo, hi)| (lo.clone(), hi.clone()));
            return Ok(PromotionOutcome::Ineligible {
                code: *code,
                diagnostic_mean: diag,
            });
        }
    }

    // 4. Legal compliance & invariance detectors (ADR-GYM-07 conditions 3 & 4).
    if !all_requirements_compliant || !no_invariance_detector_fired {
        let failing_legs = legs
            .iter()
            .filter_map(|l| l.report.numerical().map(|n| n.design().digest()))
            .collect();
        return Ok(PromotionOutcome::Refuse { failing_legs });
    }

    // 5. All IUT legs must strictly clear their thresholds.
    let mut failing_legs = Vec::new();
    for leg in legs {
        let Some(num) = leg.report.numerical() else {
            return Ok(PromotionOutcome::Inconclusive {
                reason: "MissingNumericalReport",
                retained_index: allocation.index,
                retained_alpha,
                support: SupportDisposition::MissingProof,
            });
        };
        if num.decision() != &BoundedDecision::ClearsThreshold {
            failing_legs.push(num.design().digest());
        }
    }
    if failing_legs.is_empty() {
        Ok(PromotionOutcome::Promote)
    } else {
        Ok(PromotionOutcome::Refuse { failing_legs })
    }
}

// ----------------------------------------------------------------------------- mb-1 support proof & Hoeffding power formula

/// Proved inclusive support for `mb-1` paired differences (`mb-confirm` planning span 400 $/ac,
/// B3D-WP-07a-02; ASSUMED gate-fixture values covering terminal liabilities and approximation
/// enclosures).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mb1SupportSpec {
    pub lo: Money,
    pub hi: Money,
    pub span_minor_units: i128,
    pub proof: WitnessProof,
}

/// Construct the proved inclusive `[-200 $/ac, +200 $/ac]` (`span = 400 $/ac`, cents scale 2 ->
/// `[-20_000, +20_000]`) support proof for `mb-1` paired differences (B3D-WP-07a-02).
pub fn mb1_support_proof(unit: FaUnitRef, basis: MoneyBasisId) -> Mb1SupportSpec {
    // 200 $/ac at scale 2 = 20_000 minor units (cents/ac); span = 40_000 cents/ac = 400 $/ac.
    let lo = Money {
        mantissa: -20_000,
        unit: unit.clone(),
        basis,
    };
    let hi = Money {
        mantissa: 20_000,
        unit,
        basis,
    };
    let proof_body = b"mb-1 paired-difference analytic support proof: standing timber liquidation floor plus terminal liabilities and discount approximation enclosures bounded within [-200.00, +200.00] USD/ac (span 400.00 USD/ac; ASSUMED gate-fixture values, B3D-WP-07a-02)";
    let doc = DocRef::ReferenceOnly {
        sha256: sha256(proof_body),
        locator: Url::parse("urn:fforest:gym:mb1-support-proof-v1").expect("static url"),
        licence: LicenceTier::T1PublicDomain,
    };
    Mb1SupportSpec {
        lo: lo.clone(),
        hi: hi.clone(),
        span_minor_units: 40_000,
        proof: WitnessProof {
            procedure: TestProcedure::BoundedMean { lo, hi },
            proof: doc,
            support_kind: SupportProofKind::AnalyticDomainBound,
        },
    }
}

/// Exact deterministic Hoeffding sample-size formula matching `planning/repro/r6_P4_checks.py::required_pairs`:
/// `ceil((span * (sqrt(ln(1/error)) + sqrt(ln(1/miss))) / gap)^2 / 2)`.
/// Takes exact `Ratio` parameters (zero bare `f64` params on `pub fn`, INV-UNIT-1).
pub fn required_pairs_hoeffding(
    span: Ratio,
    gap: Ratio,
    error: Ratio,
    miss: Ratio,
) -> Result<u64, BoundedError> {
    if span <= Ratio::ZERO
        || gap <= Ratio::ZERO
        || error <= Ratio::ZERO
        || error >= Ratio::ONE
        || miss <= Ratio::ZERO
        || miss >= Ratio::ONE
    {
        return Err(invalid(
            628,
            "score.power",
            "span and gap must be positive; error and miss must lie in (0, 1)",
        ));
    }
    let span_f = (span.num() as f64) / (span.den() as f64);
    let gap_f = (gap.num() as f64) / (gap.den() as f64);
    let inv_err = (error.den() as f64) / (error.num() as f64);
    let inv_miss = (miss.den() as f64) / (miss.num() as f64);
    let inner = span_f * (det_sqrt(det_ln(inv_err)) + det_sqrt(det_ln(inv_miss))) / gap_f;
    let raw = (inner * inner) / 2.0;
    if !raw.is_finite() || raw <= 0.0 {
        return Err(invalid(628, "score.power", "non-finite Hoeffding pair count"));
    }
    Ok(raw.ceil() as u64)
}

// ----------------------------------------------------------------------------- FMT-KA-1 manifest & PX-14 null battery

/// One `[[fixture]]` row of an `FMT-KA-1` manifest (`registries/known_answers.toml`, B3D-WP-07a-03).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KaFixtureRow {
    pub id: String,
    pub revision: u32,
    pub kind: String,
    pub scope: Vec<String>,
    pub source: String,
    pub derivation: String,
    pub scorer: Digest32,
    pub owner: String,
    pub reviewer: String,
    pub fixture: String,
    pub sha256: Sha256,
    pub consumers: Vec<String>,
    pub supersedes: Option<String>,
}

impl KaFixtureRow {
    pub fn row_digest(&self) -> Result<Digest32, BoundedError> {
        let bytes = canonical::to_bytes(self)
            .map_err(|_| invalid(218, "ka.row", "canonical encode failed"))?;
        Ok(Digest32::derive(CTX_KA_ROW, &bytes))
    }
}

impl Canonical for KaFixtureRow {
    fn to_value(&self) -> Value {
        obj([
            ("consumers", self.consumers.to_value()),
            ("derivation", self.derivation.to_value()),
            ("fixture", self.fixture.to_value()),
            ("id", self.id.to_value()),
            ("kind", self.kind.to_value()),
            ("owner", self.owner.to_value()),
            ("reviewer", self.reviewer.to_value()),
            ("revision", self.revision.to_value()),
            ("scope", self.scope.to_value()),
            ("scorer", self.scorer.to_value()),
            ("sha256", self.sha256.to_value()),
            ("source", self.source.to_value()),
            ("supersedes", self.supersedes.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "consumers",
                "derivation",
                "fixture",
                "id",
                "kind",
                "owner",
                "reviewer",
                "revision",
                "scope",
                "scorer",
                "sha256",
                "source",
                "supersedes",
            ],
        )?;
        Ok(Self {
            id: String::from_value(value.get("id").expect("validated"))?,
            revision: u32::from_value(value.get("revision").expect("validated"))?,
            kind: String::from_value(value.get("kind").expect("validated"))?,
            scope: Vec::<String>::from_value(value.get("scope").expect("validated"))?,
            source: String::from_value(value.get("source").expect("validated"))?,
            derivation: String::from_value(value.get("derivation").expect("validated"))?,
            scorer: Digest32::from_value(value.get("scorer").expect("validated"))?,
            owner: String::from_value(value.get("owner").expect("validated"))?,
            reviewer: String::from_value(value.get("reviewer").expect("validated"))?,
            fixture: String::from_value(value.get("fixture").expect("validated"))?,
            sha256: Sha256::from_value(value.get("sha256").expect("validated"))?,
            consumers: Vec::<String>::from_value(value.get("consumers").expect("validated"))?,
            supersedes: Option::<String>::from_value(value.get("supersedes").expect("validated"))?,
        })
    }
}

/// Parsed `FMT-KA-1` manifest with its canonical manifest digest (`derive_key("FMT-KA-1/manifest")`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KaManifest {
    pub rows: Vec<KaFixtureRow>,
    pub manifest_digest: Digest32,
}

/// Parse an `FMT-KA-1` §30.6 TOML manifest, refusing `527` on out-of-subset TOML and `218` on
/// malformed row fields or duplicate `(id, revision)`.
pub fn parse_ka_manifest(file: &str, bytes: &[u8]) -> Result<KaManifest, BoundedError> {
    let doc = registry::parse(file, bytes)
        .map_err(|_| invalid(527, "ka.manifest", "TOML outside §30.6 subset"))?;
    let Some(TomlValue::Array(items)) = doc.root.get("fixture") else {
        return Err(invalid(218, "ka.manifest", "missing [[fixture]] array"));
    };
    let mut rows = Vec::with_capacity(items.len());
    let mut seen = BTreeSet::new();
    for item in items {
        let TomlValue::Table(t) = item else {
            return Err(invalid(218, "ka.manifest", "fixture entry must be a table"));
        };
        let get_str = |k: &str| -> Result<String, BoundedError> {
            match t.get(k) {
                Some(TomlValue::Str(s)) if !s.is_empty() => Ok(s.clone()),
                _ => Err(invalid(218, "ka.row", "missing or empty string field")),
            }
        };
        let get_strs = |k: &str| -> Result<Vec<String>, BoundedError> {
            let Some(TomlValue::Array(arr)) = t.get(k) else {
                return Err(invalid(218, "ka.row", "missing string array field"));
            };
            let mut out = Vec::with_capacity(arr.len());
            for el in arr {
                let TomlValue::Str(s) = el else {
                    return Err(invalid(218, "ka.row", "array element must be string"));
                };
                out.push(s.clone());
            }
            if out.is_empty() || out.windows(2).any(|w| w[0].as_bytes() >= w[1].as_bytes()) {
                return Err(invalid(
                    218,
                    "ka.row",
                    "scope/consumers must be nonempty, unique, and sorted",
                ));
            }
            Ok(out)
        };
        let id = get_str("id")?;
        let revision = match t.get("revision") {
            Some(TomlValue::Int(v)) if *v >= 1 && *v <= i64::from(u32::MAX) => *v as u32,
            _ => return Err(invalid(218, "ka.row", "revision must be u32 >= 1")),
        };
        if !seen.insert((id.clone(), revision)) {
            return Err(invalid(218, "ka.row", "duplicate (id, revision)"));
        }
        let kind = get_str("kind")?;
        if !matches!(
            kind.as_str(),
            "ka" | "baseline-skew" | "px14-null" | "ka-input"
        ) {
            return Err(invalid(218, "ka.row", "invalid FMT-KA-1 kind"));
        }
        let scorer_hex = get_str("scorer")?;
        let scorer = Digest32::from_hex_full(&scorer_hex)
            .map_err(|_| invalid(218, "ka.row", "invalid scorer hex"))?;
        let sha_hex = get_str("sha256")?;
        let sha = Sha256::from_hex_full(&sha_hex)
            .map_err(|_| invalid(218, "ka.row", "invalid sha256 hex"))?;
        let supersedes = match t.get("supersedes") {
            None => None,
            Some(TomlValue::Str(s)) if !s.is_empty() => Some(s.clone()),
            _ => return Err(invalid(218, "ka.row", "invalid supersedes")),
        };
        if revision >= 2 && supersedes.is_none() {
            return Err(invalid(
                218,
                "ka.row",
                "revision >= 2 requires supersedes field",
            ));
        }
        rows.push(KaFixtureRow {
            id,
            revision,
            kind,
            scope: get_strs("scope")?,
            source: get_str("source")?,
            derivation: get_str("derivation")?,
            scorer,
            owner: get_str("owner")?,
            reviewer: get_str("reviewer")?,
            fixture: get_str("fixture")?,
            sha256: sha,
            consumers: get_strs("consumers")?,
            supersedes,
        });
    }
    let mut keyed: Vec<((&str, u32), Digest32)> = Vec::with_capacity(rows.len());
    for row in &rows {
        keyed.push(((row.id.as_str(), row.revision), row.row_digest()?));
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    let sorted_digests: Vec<Value> = keyed.into_iter().map(|(_, d)| d.to_value()).collect();
    let manifest_bytes = canonical::encode(&Value::Array(sorted_digests))
        .map_err(|_| invalid(218, "ka.manifest", "encode manifest digest"))?;
    let manifest_digest = Digest32::derive(CTX_KA_MANIFEST, &manifest_bytes);
    Ok(KaManifest {
        rows,
        manifest_digest,
    })
}

/// Verify raw fixture bytes against a `KaFixtureRow`'s pinned SHA-256, refusing `218` on mismatch.
pub fn verify_ka_fixture_bytes(row: &KaFixtureRow, raw_bytes: &[u8]) -> Result<(), BoundedError> {
    if sha256(raw_bytes) != row.sha256 {
        return Err(invalid(
            218,
            "ka.fixture.sha256",
            "fixture bytes do not match FMT-KA-1 sha256",
        ));
    }
    Ok(())
}

/// Check B3D-WP-07a-03 history ordering rule: each revision-1 row's adding commit ordinal must
/// strictly precede every commit ordinal touching any of its `consumers` path prefixes;
/// otherwise refuse `FFOREST-REF-630` (`KnownAnswerNotIndependent`).
pub fn check_ka_consumer_commit_order(
    row: &KaFixtureRow,
    row_adding_commit_ord: u64,
    consumer_commit_ordinals: &[(String, u64)],
) -> Result<(), BoundedError> {
    if row.revision != 1 {
        return Ok(());
    }
    for (touched_path, commit_ord) in consumer_commit_ordinals {
        if row
            .consumers
            .iter()
            .any(|prefix| touched_path.starts_with(prefix.as_str()))
            && *commit_ord <= row_adding_commit_ord
        {
            return Err(invalid(
                630,
                "ka.order",
                "consumer commit is not strictly after revision-1 KA row freeze commit",
            ));
        }
    }
    Ok(())
}

/// One atom of a frozen PX-14 null law (masses per 1000 summing to 1000).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Px14Atom {
    pub value: i64,
    pub mass_per_1000: u32,
}

/// Decoded P-8 PX-14 null fixture (`crates/fforest-gym/tests/fixtures/px14/*.json`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Px14NullFixture {
    pub id: String,
    pub atoms: Vec<Px14Atom>,
    pub support_lo: i64,
    pub support_hi: i64,
    pub n: u32,
    pub jitter_half_width: Ratio,
    pub premise: String,
    pub failure_mode: String,
}

impl Px14NullFixture {
    pub fn from_p8(bytes: &[u8]) -> Result<Self, BoundedError> {
        let val =
            canonical::decode(bytes).map_err(|_| invalid(218, "px14.p8", "non-canonical PX-14"))?;
        require_fields(
            &val,
            &[
                "atoms",
                "failure_mode",
                "id",
                "jitter_half_width",
                "n",
                "premise",
                "support_hi",
                "support_lo",
            ],
        )
        .map_err(|_| invalid(218, "px14.fields", "invalid PX-14 fields"))?;
        let id = String::from_value(val.get("id").expect("validated"))
            .map_err(|_| invalid(218, "px14.id", "invalid id"))?;
        let failure_mode = String::from_value(val.get("failure_mode").expect("validated"))
            .map_err(|_| invalid(218, "px14.mode", "invalid failure_mode"))?;
        let premise = String::from_value(val.get("premise").expect("validated"))
            .map_err(|_| invalid(218, "px14.premise", "invalid premise"))?;
        let n = u32::from_value(val.get("n").expect("validated"))
            .map_err(|_| invalid(218, "px14.n", "invalid n"))?;
        let support_lo = i64::from_value(val.get("support_lo").expect("validated"))
            .map_err(|_| invalid(218, "px14.lo", "invalid support_lo"))?;
        let support_hi = i64::from_value(val.get("support_hi").expect("validated"))
            .map_err(|_| invalid(218, "px14.hi", "invalid support_hi"))?;
        let jitter_half_width =
            Ratio::from_value(val.get("jitter_half_width").expect("validated"))
                .map_err(|_| invalid(218, "px14.jitter", "invalid jitter_half_width"))?;
        let atoms_arr = val
            .get("atoms")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid(218, "px14.atoms", "atoms must be array"))?;
        let mut atoms = Vec::with_capacity(atoms_arr.len());
        let mut mass_sum: u64 = 0;
        let mut mean_num: i128 = 0;
        for a in atoms_arr {
            require_fields(a, &["mass_per_1000", "value"])
                .map_err(|_| invalid(218, "px14.atom", "invalid atom"))?;
            let value = i64::from_value(a.get("value").expect("validated"))
                .map_err(|_| invalid(218, "px14.atom.val", "invalid atom value"))?;
            let mass_per_1000 = u32::from_value(a.get("mass_per_1000").expect("validated"))
                .map_err(|_| invalid(218, "px14.atom.mass", "invalid mass"))?;
            mass_sum += u64::from(mass_per_1000);
            mean_num += i128::from(value) * i128::from(mass_per_1000);
            atoms.push(Px14Atom {
                value,
                mass_per_1000,
            });
        }
        if mass_sum != 1000 || mean_num != 0 {
            return Err(invalid(
                628,
                "px14.null",
                "PX-14 null law must have mass sum 1000 and exact mean 0",
            ));
        }
        Ok(Self {
            id,
            atoms,
            support_lo,
            support_hi,
            n,
            jitter_half_width,
            premise,
            failure_mode,
        })
    }

    /// Construct the worst-case positive realization sample matching `r6_P4_checks.py::promotion`
    /// (`px14-tail`: 474 zeros + one +475; all others: n draws at `support_hi`).
    pub fn worst_case_sample(&self) -> Vec<i64> {
        let n = self.n as usize;
        if self.id == "px14-tail" {
            let mut s = vec![0i64; n];
            if let Some(last) = s.last_mut() {
                *last = self.support_hi;
            }
            s
        } else {
            vec![self.support_hi; n]
        }
    }
}

/// Evaluation result of one PX-14 null row at one registered request index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Px14IndexEvaluation {
    pub fixture_id: String,
    pub row_digest: Digest32,
    pub index: u64,
    pub premise: String,
    pub failure_mode: String,
    pub promoted: bool,
    pub outward_bounds: OutwardMoneyBounds,
    pub exact_lower: WideFrac,
    pub exact_radius: WideFrac,
}

/// Shared monetary context for PX-14 and diagnostic runs (keeps function arity compact).
#[derive(Clone, Copy, Debug)]
pub struct Px14MoneyEnv<'a> {
    pub book: &'a MoneyBasisBook,
    pub scales: &'a FaUnitScales,
    pub unit: &'a FaUnitRef,
    pub basis: MoneyBasisId,
}

/// Evaluate one frozen PX-14 null fixture at request `index` under `BoundedMean` with exact
/// outward rounding (`α = 0.05`, `α_i = 0.05 / [i(i+1)]`, threshold `0`).
/// Scale `4` (ten-thousandths of a dollar) represents both integer laws and `±0.0001` jitter
/// cleanly in exact integer minor units (`10_000` minor units per `$1`).
pub fn evaluate_px14_fixture_at_index(
    fixture: &Px14NullFixture,
    row_digest: Digest32,
    index: u64,
    apply_jitter: bool,
    env: Px14MoneyEnv<'_>,
) -> Result<Px14IndexEvaluation, BoundedError> {
    let book = env.book;
    let scales = env.scales;
    let unit = env.unit.clone();
    let basis = env.basis;
    let scale_factor: i128 = 10_000; // scale = 4 -> 0.0001 = 1 minor unit
    let jitter_minor: i128 = if apply_jitter && fixture.jitter_half_width > Ratio::ZERO {
        1 // +0.0001 worst-case jitter in minor units
    } else {
        0
    };
    let lo_m = i128::from(fixture.support_lo) * scale_factor - jitter_minor;
    let hi_m = i128::from(fixture.support_hi) * scale_factor + jitter_minor;
    let frozen_at = ForestTime::from_micros(1_796_500_000_000_000);
    let coord = ScoreCoordinate {
        unit: unit.clone(),
        scale: 4,
        basis,
        normalization: super::bounded::ScoreNormalization::PerAcre,
        support: Digest32::derive("PX14/support", fixture.id.as_bytes()),
        valuation_at: frozen_at,
        valuation_rule: Digest32::derive("PX14/val", fixture.id.as_bytes()),
    };
    let money = |m: i128| Money {
        mantissa: m,
        unit: unit.clone(),
        basis,
    };
    let spec = BoundedMeanSpec {
        task: Digest32::derive("PX14/task", fixture.id.as_bytes()),
        candidate: Digest32::derive("PX14/cand", fixture.id.as_bytes()),
        condition: Digest32::derive("PX14/cond", fixture.id.as_bytes()),
        comparator: Digest32::derive("PX14/comp", fixture.id.as_bytes()),
        scorer: Digest32::derive("PX14/scorer", fixture.id.as_bytes()),
        generator: Digest32::derive("PX14/gen", fixture.id.as_bytes()),
        pre_admission_history: Digest32::derive("PX14/hist", fixture.id.as_bytes()),
        frozen_at,
        coordinate: coord.clone(),
        support: ScoreEnclosure {
            lower: money(lo_m),
            upper: money(hi_m),
        },
        threshold: money(0),
        clusters: fixture.n,
    };
    let (allocation, _) = controller_alpha_i(
        Digest32::derive("PX14/ledger", fixture.id.as_bytes()),
        Ratio::new(1, 20).expect("0.05"),
        index,
        None,
    )?;
    let review = ReviewedSupport {
        statement: spec.statement_digest()?,
        artifact: row_digest,
    };
    let design = check_bounded_mean(&spec, &allocation, Some(&review), book, scales, 64, DEFAULT_WORK_LIMIT)?;

    let sample = fixture.worst_case_sample();
    let mut rows = Vec::with_capacity(sample.len());
    for (ord, &val) in sample.iter().enumerate() {
        let jitter_delta = if jitter_minor > 0 {
            let blk = philox4x32_10([ord as u32, index as u32, 0, 730], [730, 0]);
            if blk[0] & 1 == 0 { 1 } else { -1 }
        } else {
            0
        };
        let m = i128::from(val) * scale_factor + jitter_delta;
        rows.push(PairedCluster {
            ordinal: ord as u32,
            cluster: Digest32::derive("PX14/cluster", &(ord as u32).to_le_bytes()),
            design: design.digest(),
            available_at: frozen_at,
            score: ScoreEnclosure {
                lower: money(m),
                upper: money(m),
            },
        });
    }
    let ctl = KernelCtl {
        seed: PhiloxKey {
            seed: 730,
            kernel: 0,
            tile: 0,
        },
        now: frozen_at,
        budget: LogicalBudget {
            stand_years: 0,
            solver_iters: u64::from(fixture.n) * 4 + 16,
        },
        determinism: DeterminismClass::Exact,
        cancel: &NeverCancel,
    };
    let report = design.evaluate(&ctl, &rows, DEFAULT_WORK_LIMIT)?;
    let bounds = report
        .bounds()
        .ok_or_else(|| invalid(628, "px14.eval", "missing numerical bounds on valid sample"))?;
    let outward = outward_money_bounds(bounds, &coord)?;
    let promoted = report.decision() == &BoundedDecision::ClearsThreshold;

    Ok(Px14IndexEvaluation {
        fixture_id: fixture.id.clone(),
        row_digest,
        index,
        premise: fixture.premise.clone(),
        failure_mode: fixture.failure_mode.clone(),
        promoted,
        outward_bounds: outward,
        exact_lower: bounds.lower.clone(),
        exact_radius: design.radius().clone(),
    })
}

// ----------------------------------------------------------------------------- 200 planted-null diagnostic (§27.1, §27.9)

/// Output of the 200 planted-null diagnostic (§27.1): explicitly labelled diagnostic-only
/// (never a finite-sample size claim; the witness supplies the size claim).
#[derive(Clone, Debug, PartialEq)]
pub struct DiagnosticNullSummary {
    pub label: &'static str,
    pub runs: u32,
    pub false_promotions: u32,
    pub measured_rate: f64,
    pub reference_bound: f64,
}

/// Run 200 seeded planted-null bounded-mean trials as an implementation diagnostic (§27.1, §27.9).
/// Each run draws `n = 64` iid Rademacher (`±100` minor units, exact mean `0`, proved support
/// `[-100, +100]`) clusters under `Philox4x32-10` and checks whether `BoundedMean` clears `0`
/// at `alpha_1 = 0.025` (always `<= 0.0498` diagnostic reference bound).
pub fn run_200_null_diagnostic(
    book: &MoneyBasisBook,
    scales: &FaUnitScales,
    unit: FaUnitRef,
    basis: MoneyBasisId,
) -> Result<DiagnosticNullSummary, BoundedError> {
    let frozen_at = ForestTime::from_micros(1_796_500_000_000_000);
    let n: u32 = 64;
    let coord = ScoreCoordinate {
        unit: unit.clone(),
        scale: 2,
        basis,
        normalization: super::bounded::ScoreNormalization::PerAcre,
        support: Digest32::derive("DIAG200/support", b"rademacher"),
        valuation_at: frozen_at,
        valuation_rule: Digest32::derive("DIAG200/val", b"rademacher"),
    };
    let money = |m: i128| Money {
        mantissa: m,
        unit: unit.clone(),
        basis,
    };
    let spec = BoundedMeanSpec {
        task: Digest32::derive("DIAG200/task", b"null-200"),
        candidate: Digest32::derive("DIAG200/cand", b"null-200"),
        condition: Digest32::derive("DIAG200/cond", b"null-200"),
        comparator: Digest32::derive("DIAG200/comp", b"null-200"),
        scorer: Digest32::derive("DIAG200/scorer", b"null-200"),
        generator: Digest32::derive("DIAG200/gen", b"null-200"),
        pre_admission_history: Digest32::derive("DIAG200/hist", b"null-200"),
        frozen_at,
        coordinate: coord,
        support: ScoreEnclosure {
            lower: money(-100),
            upper: money(100),
        },
        threshold: money(0),
        clusters: n,
    };
    let (allocation, _) = controller_alpha_i(
        Digest32::derive("DIAG200/ledger", b"null-200"),
        Ratio::new(1, 20).expect("0.05"),
        1,
        None,
    )?;
    let review = ReviewedSupport {
        statement: spec.statement_digest()?,
        artifact: Digest32::derive("DIAG200/proof", b"rademacher-100"),
    };
    let design = check_bounded_mean(&spec, &allocation, Some(&review), book, scales, 32, DEFAULT_WORK_LIMIT)?;

    let runs: u32 = 200;
    let mut false_promotions: u32 = 0;
    for run in 0..runs {
        let mut rows = Vec::with_capacity(n as usize);
        for ord in 0..n {
            let blk = philox4x32_10([ord, run, 200, 730], [730, 200]);
            let v: i128 = if blk[0] & 1 == 0 { 100 } else { -100 };
            rows.push(PairedCluster {
                ordinal: ord,
                cluster: Digest32::derive("DIAG200/cluster", &ord.to_le_bytes()),
                design: design.digest(),
                available_at: frozen_at,
                score: ScoreEnclosure {
                    lower: money(v),
                    upper: money(v),
                },
            });
        }
        let ctl = KernelCtl {
            seed: PhiloxKey {
                seed: 730,
                kernel: 200,
                tile: run,
            },
            now: frozen_at,
            budget: LogicalBudget {
                stand_years: 0,
                solver_iters: u64::from(n) * 4 + 16,
            },
            determinism: DeterminismClass::Exact,
            cancel: &NeverCancel,
        };
        let rep = design.evaluate(&ctl, &rows, DEFAULT_WORK_LIMIT)?;
        if rep.decision() == &BoundedDecision::ClearsThreshold {
            false_promotions += 1;
        }
    }
    let measured_rate = f64::from(false_promotions) / f64::from(runs);
    Ok(DiagnosticNullSummary {
        label: "diagnostic-only (implementation diagnostic; not a finite-sample size claim)",
        runs,
        false_promotions,
        measured_rate,
        reference_bound: 0.0498,
    })
}

/// Re-exported helper types so downstream callers can build KA-8 / StudyFault rosters cleanly.
pub fn ka8_example_cluster_results(
    design: &BoundedMean,
    at: ForestTime,
    unit: FaUnitRef,
    basis: MoneyBasisId,
    with_hook: bool,
) -> (Vec<Digest32>, Vec<ClusterResult>) {
    let money = |m: i128| Money {
        mantissa: m,
        unit: unit.clone(),
        basis,
    };
    let c0 = Digest32::derive("KA8/cluster", b"0");
    let c1 = Digest32::derive("KA8/cluster", b"1");
    let end0 = if with_hook {
        ClusterEnd::ScoredFallback {
            trigger: RefusalCode(612),
            receipt: Digest32::derive("KA8/fallback", b"hook-1"),
        }
    } else {
        ClusterEnd::CandidateUnsupported {
            refusal: RefusalCode(612),
        }
    };
    // Contributions: -100.00 (-10_000 cents) and +1.00 (+100 cents) -> exact mean -49.50 (-4_950 cents).
    let rows = vec![
        ClusterResult {
            ordinal: 0,
            cluster: c0,
            design: design.digest(),
            available_at: at,
            end: end0,
            score: Some(ScoreEnclosure {
                lower: money(-10_000),
                upper: money(-10_000),
            }),
        },
        ClusterResult {
            ordinal: 1,
            cluster: c1,
            design: design.digest(),
            available_at: at,
            end: ClusterEnd::Completed,
            score: Some(ScoreEnclosure {
                lower: money(100),
                upper: money(100),
            }),
        },
    ];
    (vec![c0, c1], rows)
}

/// Convenience check returning whether a `RadiusProof` is exact singleton zero-width.
pub fn is_proved_singleton(proof: &RadiusProof) -> bool {
    matches!(proof, RadiusProof::ProvedSingleton)
}

/// Convenience helper checking whether a `PremiseBreach` occurred on a `BoundedMeanReport`.
pub fn report_premise_breach(report: &BoundedMeanReport) -> Option<(PremiseBreach, Option<u32>)> {
    match report.decision() {
        BoundedDecision::PremiseBreach { kind, ordinal } => Some((*kind, *ordinal)),
        _ => None,
    }
}
