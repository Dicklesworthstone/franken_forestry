//! Fixed-n raw paired-mean bounds (§27.9, partial BD-730).
//!
//! The trusted caller reviews the whole eligible scorer domain and conditional
//! independent cluster law before constructing ReviewedSupport. This kernel
//! checks that exact statement binding, not the contents or authenticity of
//! the external proof. It recomputes alpha and outward Hoeffding arithmetic,
//! retains approximation enclosures, and never estimates support from samples.

use super::record;
use fforest_core::{
    ids::Digest32,
    kernelctl::{KernelCtl, KernelStop, WorkBudget as LogicalBudget},
    math::{self, RationalBounds},
    money::{
        FaUnitRef, FaUnitScales, Money, MoneyBasisBook, MoneyBasisId, MoneyError,
        wide::{WideError, WideFrac, WideInt, WorkBudget},
    },
    refusal::RefusalCode,
    time::ForestTime,
    units::Ratio,
};
use std::{cmp::Ordering, collections::BTreeSet, fmt};

pub const MAX_COMPARISON_CLUSTERS: usize = 100_000;
pub const MAX_COMPARISON_RECORD_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_REQUIRED_COMPARISONS: usize = 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScoreNormalization {
    PortfolioTotal,
    PerAcre,
    PerFullyDilutedShare,
}

/// Every score and threshold uses these same monetary and physical meanings.
/// No currency, tax, area, share-count or valuation-date conversion is inferred.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScoreCoordinate {
    pub unit: FaUnitRef,
    pub scale: u8,
    pub basis: MoneyBasisId,
    pub normalization: ScoreNormalization,
    pub support: Digest32,
    pub valuation_at: ForestTime,
    /// Frozen discount/day-count/settlement and endpoint definition.
    pub valuation_rule: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScoreEnclosure {
    pub lower: Money,
    pub upper: Money,
}

/// Keep each arm's approximation error before forming a paired contrast.
/// For candidate 105±4 and comparator 100±4 this returns [-3,13], not +5.
pub fn pair_enclosures(
    candidate: &ScoreEnclosure,
    comparator: &ScoreEnclosure,
    book: &MoneyBasisBook,
    scales: &FaUnitScales,
) -> Result<ScoreEnclosure, BoundedError> {
    for arm in [candidate, comparator] {
        for endpoint in [&arm.lower, &arm.upper] {
            if endpoint.unit.code.len() > 32 {
                return Err(invalid(
                    628,
                    "score.coordinate",
                    "accounting unit name exceeds bound",
                ));
            }
            scales.scale(&endpoint.unit)?;
            book.get(endpoint.basis)?;
        }
        if arm.lower.unit != arm.upper.unit || arm.lower.basis != arm.upper.basis {
            return Err(invalid(
                115,
                "score.enclosure",
                "arm endpoints use different coordinates",
            ));
        }
        if arm.upper.mantissa < arm.lower.mantissa {
            return Err(invalid(612, "score.enclosure", "reversed arm enclosure"));
        }
    }
    Ok(ScoreEnclosure {
        lower: candidate
            .lower
            .checked_sub(&comparator.upper, book, scales)?,
        upper: candidate
            .upper
            .checked_sub(&comparator.lower, book, scales)?,
    })
}

/// Supplied controller allocation. This pure value neither spends nor refunds
/// an index. The durable confirmation controller owns the single task ledger.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AlphaSpending {
    pub ledger: Digest32,
    pub total: Ratio,
    pub index: u64,
}

impl AlphaSpending {
    /// alpha_i = alpha / (i(i+1)), including u64::MAX without a wrapped index.
    pub fn allowance(&self, work: &mut WorkBudget) -> Result<WideFrac, BoundedError> {
        if self.index == 0 || self.total <= Ratio::ZERO || self.total >= Ratio::ONE {
            return Err(invalid(
                628,
                "score.alpha",
                "positive index and 0 < alpha < 1 required",
            ));
        }
        let i = u128::from(self.index);
        let denominator = WideInt::from_u128(i).mul(&WideInt::from_u128(i + 1), work)?;
        let multiplier = WideFrac::new(WideInt::from_u128(1), denominator, work)?;
        Ok(WideFrac::from_ratio(self.total).mul(&multiplier, work)?)
    }
}

/// A frozen comparison of raw cluster scores. Support covers the complete
/// eligible scorer, including every liability and approximation enclosure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundedMeanSpec {
    pub task: Digest32,
    pub candidate: Digest32,
    pub condition: Digest32,
    pub comparator: Digest32,
    pub scorer: Digest32,
    pub generator: Digest32,
    pub pre_admission_history: Digest32,
    pub frozen_at: ForestTime,
    pub coordinate: ScoreCoordinate,
    pub support: ScoreEnclosure,
    pub threshold: Money,
    pub clusters: u32,
}

impl BoundedMeanSpec {
    /// Statement reviewed by the trusted controller: fixed scorer/domain,
    /// inclusive support and independent frozen-law clusters conditional on
    /// the named history. It is not an authentication token.
    pub fn statement_digest(&self) -> Result<Digest32, BoundedError> {
        record::statement_digest(self)
    }
}

/// Explicit external proof-review admission, not an unchecked document link.
/// Only a trusted driver that checked the statement and artifact should supply
/// this. The pure kernel cannot inspect a CAS artifact or establish freshness.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewedSupport {
    pub statement: Digest32,
    pub artifact: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum RadiusProof {
    ProvedSingleton,
    Outward {
        precision_bits: u16,
        log_inverse_alpha: RationalBounds,
        square_root: RationalBounds,
    },
}

/// Immutable checked numerical design; editing its input DTO cannot change it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundedMean {
    pub(super) spec: BoundedMeanSpec,
    pub(super) allocation: AlphaSpending,
    pub(super) review: ReviewedSupport,
    pub(super) alpha: WideFrac,
    pub(super) radius: WideFrac,
    pub(super) proof: RadiusProof,
    pub(super) digest: Digest32,
    pub(super) bytes: Vec<u8>,
    pub(super) admission_work: u64,
}

/// No production test may substitute an empirical range or a normality fit for
/// the support/independence witness. Missing or mismatched review refuses 628.
pub fn check_bounded_mean(
    spec: &BoundedMeanSpec,
    allocation: &AlphaSpending,
    review: Option<&ReviewedSupport>,
    book: &MoneyBasisBook,
    scales: &FaUnitScales,
    precision_bits: u16,
    work_limit: u64,
) -> Result<BoundedMean, BoundedError> {
    if spec.clusters == 0 || spec.clusters as usize > MAX_COMPARISON_CLUSTERS {
        return Err(invalid(
            628,
            "score.clusters",
            "fixed cluster count outside supported bound",
        ));
    }
    if !(16..=256).contains(&precision_bits) {
        return Err(invalid(
            628,
            "score.precision",
            "precision must be between 16 and 256 bits",
        ));
    }
    if spec.coordinate.unit.code.len() > 32 {
        return Err(invalid(
            628,
            "score.coordinate",
            "accounting unit name exceeds bound",
        ));
    }
    if scales.scale(&spec.coordinate.unit)? != spec.coordinate.scale {
        return Err(invalid(
            115,
            "score.coordinate",
            "immutable accounting scale differs",
        ));
    }
    book.get(spec.coordinate.basis)?;
    for amount in [&spec.support.lower, &spec.support.upper, &spec.threshold] {
        if !same_money(amount, &spec.coordinate) {
            return Err(invalid(115, "score.coordinate", "money coordinate differs"));
        }
    }
    if spec.support.lower.mantissa > spec.support.upper.mantissa {
        return Err(invalid(
            628,
            "score.support",
            "inclusive support is reversed",
        ));
    }
    let review = review.ok_or_else(|| {
        invalid(
            628,
            "score.witness",
            "support and conditional-independence review required",
        )
    })?;
    if review.statement != spec.statement_digest()? {
        return Err(invalid(
            628,
            "score.witness",
            "review covers a different frozen statement",
        ));
    }
    let mut work = WorkBudget::new(work_limit)?;
    let alpha = allocation.allowance(&mut work)?;
    let range = WideFrac::integer(spec.support.upper.mantissa)
        .sub(&WideFrac::integer(spec.support.lower.mantissa), &mut work)?;
    let (radius, proof) = if range.is_zero() {
        (WideFrac::integer(0), RadiusProof::ProvedSingleton)
    } else {
        let inverse = WideFrac::integer(1).div(&alpha, &mut work)?;
        let logarithm = math::ln_bounds(&inverse, precision_bits, &mut work)?;
        let radicand = logarithm
            .upper
            .div(&WideFrac::integer(2 * i128::from(spec.clusters)), &mut work)?;
        let root = math::sqrt_bounds(&radicand, precision_bits, &mut work)?;
        let radius = range.mul(&root.upper, &mut work)?;
        (
            radius,
            RadiusProof::Outward {
                precision_bits,
                log_inverse_alpha: logarithm,
                square_root: root,
            },
        )
    };
    let mut result = BoundedMean {
        spec: spec.clone(),
        allocation: allocation.clone(),
        review: review.clone(),
        alpha,
        radius,
        proof,
        digest: Digest32([0; 32]),
        bytes: Vec::new(),
        admission_work: work.used(),
    };
    result.bytes = record::design(&result)?;
    result.digest = Digest32::derive("FFOREST-BOUNDED-MEAN-1/design", &result.bytes);
    Ok(result)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PairedCluster {
    pub ordinal: u32,
    /// Identifies one independent paired cluster, never an individual tree or arm.
    pub cluster: Digest32,
    pub design: Digest32,
    pub available_at: ForestTime,
    pub score: ScoreEnclosure,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PremiseBreach {
    WrongSampleCount,
    NonDenseOrdinals,
    DuplicateCluster,
    WrongDesign,
    UnavailableObservation,
    WrongMoneyCoordinate,
    ReversedEnclosure,
    OutsideProvedSupport,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MeanBounds {
    /// All fractions are in the retained coordinate's minor units.
    pub mean_lower: WideFrac,
    pub mean_upper: WideFrac,
    pub lower: WideFrac,
    pub upper: WideFrac,
}

/// Conditional numerical result only. Each wrong bound side has error at most
/// alpha_i under the reviewed premises; this is not a (1-alpha_i) two-sided CI.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BoundedDecision {
    ClearsThreshold,
    BelowThreshold,
    Inconclusive,
    PremiseBreach {
        kind: PremiseBreach,
        ordinal: Option<u32>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundedMeanReport {
    pub(super) design: BoundedMean,
    pub(super) bounds: Option<MeanBounds>,
    pub(super) decision: BoundedDecision,
    pub(super) observed: usize,
    pub(super) at: ForestTime,
    pub(super) work_used: u64,
    pub(super) digest: Digest32,
    pub(super) bytes: Vec<u8>,
}

impl BoundedMean {
    pub(super) fn same_family(&self, other: &Self) -> bool {
        self.spec.task == other.spec.task
            && self.spec.candidate == other.spec.candidate
            && self.spec.pre_admission_history == other.spec.pre_admission_history
            && self.spec.frozen_at == other.spec.frozen_at
            && self.allocation == other.allocation
            && self.spec.coordinate == other.spec.coordinate
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn spec(&self) -> &BoundedMeanSpec {
        &self.spec
    }
    pub fn allowance(&self) -> &WideFrac {
        &self.alpha
    }
    pub fn radius(&self) -> &WideFrac {
        &self.radius
    }
    pub fn radius_proof(&self) -> &RadiusProof {
        &self.proof
    }
    pub fn admission_work(&self) -> u64 {
        self.admission_work
    }

    /// One solver iteration per supplied cluster, reserved before sorting;
    /// bounded exact arithmetic has its own limb-operation ceiling. No row is
    /// dropped, clipped or reweighted. Every failed premise is inconclusive,
    /// and the report retains the already-opened allocation index.
    pub fn evaluate(
        &self,
        ctl: &KernelCtl<'_>,
        clusters: &[PairedCluster],
        work_limit: u64,
    ) -> Result<BoundedMeanReport, BoundedError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if clusters.len() > MAX_COMPARISON_CLUSTERS {
            return Err(invalid(
                624,
                "score.clusters",
                "cluster input exceeds resource ceiling",
            ));
        }
        if ctl.now < self.spec.frozen_at {
            return Err(invalid(
                108,
                "score.now",
                "comparison predates its frozen design",
            ));
        }
        let mut work = WorkBudget::new(work_limit)?;
        meter.charge(LogicalBudget {
            stand_years: 0,
            solver_iters: clusters.len() as u64,
        })?;
        let mut ordered: Vec<_> = clusters.iter().collect();
        ordered.sort_by_key(|row| row.ordinal);
        let mut breach = (ordered.len() != self.spec.clusters as usize)
            .then_some((PremiseBreach::WrongSampleCount, None));
        let mut seen = BTreeSet::new();
        let mut sum_lo = WideFrac::integer(0);
        let mut sum_hi = WideFrac::integer(0);
        for (index, row) in ordered.iter().enumerate() {
            meter.checkpoint()?;
            let fault = if row.ordinal as usize != index {
                Some(PremiseBreach::NonDenseOrdinals)
            } else if !seen.insert(row.cluster) {
                Some(PremiseBreach::DuplicateCluster)
            } else if row.design != self.digest {
                Some(PremiseBreach::WrongDesign)
            } else if row.available_at > ctl.now || row.available_at < self.spec.frozen_at {
                Some(PremiseBreach::UnavailableObservation)
            } else if !same_money(&row.score.lower, &self.spec.coordinate)
                || !same_money(&row.score.upper, &self.spec.coordinate)
            {
                Some(PremiseBreach::WrongMoneyCoordinate)
            } else if row.score.lower.mantissa > row.score.upper.mantissa {
                Some(PremiseBreach::ReversedEnclosure)
            } else if row.score.lower.mantissa < self.spec.support.lower.mantissa
                || row.score.upper.mantissa > self.spec.support.upper.mantissa
            {
                Some(PremiseBreach::OutsideProvedSupport)
            } else {
                None
            };
            if let Some(fault) = fault
                && breach.is_none()
            {
                breach = Some((fault, Some(row.ordinal)));
            }
            if breach.is_none() {
                sum_lo = sum_lo.add(&WideFrac::integer(row.score.lower.mantissa), &mut work)?;
                sum_hi = sum_hi.add(&WideFrac::integer(row.score.upper.mantissa), &mut work)?;
            }
        }
        let (bounds, decision) = if let Some((kind, ordinal)) = breach {
            (None, BoundedDecision::PremiseBreach { kind, ordinal })
        } else {
            let n = WideFrac::integer(i128::from(self.spec.clusters));
            let mean_lower = sum_lo.div(&n, &mut work)?;
            let mean_upper = sum_hi.div(&n, &mut work)?;
            let lower = mean_lower.sub(&self.radius, &mut work)?;
            let upper = mean_upper.add(&self.radius, &mut work)?;
            let threshold = WideFrac::integer(self.spec.threshold.mantissa);
            let decision = if lower.cmp(&threshold, &mut work)? == Ordering::Greater {
                BoundedDecision::ClearsThreshold
            } else if upper.cmp(&threshold, &mut work)? == Ordering::Less {
                BoundedDecision::BelowThreshold
            } else {
                BoundedDecision::Inconclusive
            };
            (
                Some(MeanBounds {
                    mean_lower,
                    mean_upper,
                    lower,
                    upper,
                }),
                decision,
            )
        };
        let mut result = BoundedMeanReport {
            design: self.clone(),
            bounds,
            decision,
            observed: clusters.len(),
            at: ctl.now,
            work_used: work.used(),
            digest: Digest32([0; 32]),
            bytes: Vec::new(),
        };
        result.bytes = record::report(
            &result,
            if breach.is_none() {
                Some(&ordered)
            } else {
                None
            },
        )?;
        result.digest = Digest32::derive("FFOREST-BOUNDED-MEAN-1/report", &result.bytes);
        meter.checkpoint()?;
        Ok(result)
    }
}

impl BoundedMeanReport {
    pub fn design(&self) -> &BoundedMean {
        &self.design
    }
    pub fn bounds(&self) -> Option<&MeanBounds> {
        self.bounds.as_ref()
    }
    pub fn decision(&self) -> &BoundedDecision {
        &self.decision
    }
    pub fn allocation(&self) -> &AlphaSpending {
        &self.design.allocation
    }
    pub fn allowance(&self) -> &WideFrac {
        &self.design.alpha
    }
    pub fn observed_clusters(&self) -> usize {
        self.observed
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RequiredComparisons {
    AllCleared,
    NotCleared { designs: Vec<Digest32> },
}

/// Intersection-union numerical rule: every frozen required comparison must
/// clear its own threshold. Never average away a failing condition. The roster
/// and its completeness/applicability are supplied by the frozen task driver.
pub fn assess_required_comparisons(
    required: &[Digest32],
    reports: &[&BoundedMeanReport],
) -> Result<RequiredComparisons, BoundedError> {
    if required.is_empty()
        || required.len() > MAX_REQUIRED_COMPARISONS
        || reports.len() != required.len()
    {
        return Err(invalid(
            628,
            "score.required",
            "complete nonempty frozen comparison roster required",
        ));
    }
    let expected: BTreeSet<_> = required.iter().copied().collect();
    if expected.len() != required.len() {
        return Err(invalid(
            628,
            "score.required",
            "duplicate required comparison",
        ));
    }
    let reference = &reports[0].design;
    let mut found = BTreeSet::new();
    let mut failed = Vec::new();
    for report in reports {
        if !expected.contains(&report.design.digest)
            || !found.insert(report.design.digest)
            || !report.design.same_family(reference)
        {
            return Err(invalid(
                628,
                "score.required",
                "comparison, candidate, frozen history, allocation or coordinate mismatch",
            ));
        }
        if report.decision != BoundedDecision::ClearsThreshold {
            failed.push(report.design.digest);
        }
    }
    failed.sort();
    Ok(if failed.is_empty() {
        RequiredComparisons::AllCleared
    } else {
        RequiredComparisons::NotCleared { designs: failed }
    })
}

fn same_money(value: &Money, coordinate: &ScoreCoordinate) -> bool {
    value.unit == coordinate.unit && value.basis == coordinate.basis
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BoundedError {
    Invalid {
        code: RefusalCode,
        field: &'static str,
        detail: &'static str,
    },
    Money(MoneyError),
    Arithmetic(WideError),
    Stopped(KernelStop),
}
pub(super) fn invalid(code: u16, field: &'static str, detail: &'static str) -> BoundedError {
    BoundedError::Invalid {
        code: RefusalCode(code),
        field,
        detail,
    }
}
impl BoundedError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Invalid { code, .. } => *code,
            Self::Money(error) => error.code(),
            Self::Arithmetic(error) => error.code(),
            Self::Stopped(KernelStop::Refused(error)) => error.code(),
            Self::Stopped(_) => RefusalCode(624),
        }
    }
}
impl fmt::Display for BoundedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.code())
    }
}
impl std::error::Error for BoundedError {}
impl From<MoneyError> for BoundedError {
    fn from(value: MoneyError) -> Self {
        Self::Money(value)
    }
}
impl From<WideError> for BoundedError {
    fn from(value: WideError) -> Self {
        Self::Arithmetic(value)
    }
}
impl From<KernelStop> for BoundedError {
    fn from(value: KernelStop) -> Self {
        Self::Stopped(value)
    }
}
