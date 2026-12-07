//! Frozen, stock-sensitive continuation tables (partial §27.9 / BD-239).
//!
//! This pure supplied-model kernel verifies grid shape, all directed edges and
//! the binding of an externally reviewed error statement. It does not verify
//! that review, calibrate biology, authenticate a freeze, or admit a feasible
//! continuation for sealed confirmation. Corner ordering bounds a multilinear
//! interpolant; the separate error premise is needed to bound the continuation.

mod codec;
mod record;

use super::ScoreEnclosure;
use fforest_core::{
    canonical::{self, Canonical},
    ids::Digest32,
    kernelctl::{KernelCtl, KernelStop, WorkBudget as LogicalBudget},
    money::{
        FaUnitRef, FaUnitScales, Money, MoneyBasisBook, MoneyBasisId, MoneyError, RateClaim,
        wide::{WideError, WorkBudget},
    },
    refusal::RefusalCode,
    time::ForestTime,
    units::Ratio,
};
use fforest_market::value::dcf::{CarryTreatment, ValueSource};
use std::{collections::BTreeSet, fmt};

/// Registered §20.8 value/continuation family. Record kinds distinguish the
/// table resource, error premise, checked freeze and conditional evaluation.
pub const FORMAT_ID: &str = "FMT-CAPPROG-1";

pub const MAX_CONTINUATION_AXES: usize = 3;
pub const MAX_CONTINUATION_KNOTS: usize = 2048;
pub const MAX_CONTINUATION_CORNERS: usize = 65_536;
pub const MAX_CONTINUATION_RECORD_BYTES: usize = 32 * 1024 * 1024;

/// Physical coordinates have fixed meanings; no caller-selected units or
/// per-episode reference price can change a frozen table's conditioning.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum AxisKind {
    ManagementAgeYears,
    TreesPerAcre,
    BasalAreaFt2PerAcre,
}
impl AxisKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::ManagementAgeYears => "ManagementAgeYears",
            Self::TreesPerAcre => "TreesPerAcre",
            Self::BasalAreaFt2PerAcre => "BasalAreaFt2PerAcre",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AxisDirection {
    Increasing,
    Decreasing,
    None,
}
impl AxisDirection {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Increasing => "Increasing",
            Self::Decreasing => "Decreasing",
            Self::None => "None",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContinuationAxis {
    pub kind: AxisKind,
    /// Strictly increasing nonnegative physical coordinates, in exact units.
    pub knots: Vec<Ratio>,
    pub direction: AxisDirection,
}

/// Total stand money at handoff, on this exact frozen context. `context` must
/// identify the admitted stand/model/species/site/reference-price conditioning.
/// Its applicability is a supplied premise, not established by this module.
///
/// Marks EXCLUDE costs of obligations already outstanding at handoff. Their
/// owner must assign them once to settled cash, continuation costs or separate
/// liabilities. This table's fixed convention is separate liabilities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContinuationHeader {
    pub source: ValueSource,
    pub context: Digest32,
    pub known_at: ForestTime,
    pub rate: RateClaim,
    pub unit: FaUnitRef,
    pub scale: u8,
    pub basis: MoneyBasisId,
    pub carry: CarryTreatment,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CornerKind {
    Exact,
    MonteCarlo,
}

/// FMT-CAPPROG-1 `ContinuationTable`: the table resource referenced by a
/// §20.8 tabulated continuation, not an admitted policy or a full ValueOpinion.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContinuationSpec {
    pub header: ContinuationHeader,
    /// Axis declaration order is canonical enum order. The last axis varies
    /// fastest in `corners`. There must be at least one varying stock axis.
    pub axes: Vec<ContinuationAxis>,
    pub corners: Vec<Money>,
    pub corner_kind: CornerKind,
    /// A caller-declared model premise. False requires a feasible rollout;
    /// this kernel never infers separability from the grid.
    pub separable: bool,
}

/// The trusted caller has reviewed an absolute uniform error bound between
/// the table interpolant and its declared continuation over the WHOLE grid.
/// The review's contents/authenticity are not checked here. A zero margin is
/// still a substantive premise and requires a review artifact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewedContinuationError {
    /// Must equal `ContinuationSpec::error_statement(&max_abs_error)`.
    pub statement: Digest32,
    pub artifact: Digest32,
    pub max_abs_error: Money,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FallbackReason {
    MissingErrorWitness,
    MonteCarloCorners,
    CoupledState,
    UncertifiedDirection {
        axis: AxisKind,
    },
    NonMonotoneEdge {
        axis: AxisKind,
        lower_corner: usize,
        upper_corner: usize,
    },
    OutsideSupport {
        axis: AxisKind,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContinuationQuery {
    pub context: Digest32,
    /// Digest of the actual immutable forest/clock/custody handoff supplied by
    /// the driver. This kernel binds it; the episode adapter derives it.
    pub handoff: Digest32,
    pub at: ForestTime,
    /// Exactly one value per declared axis. Input order is immaterial.
    pub values: Vec<(AxisKind, Ratio)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AxisBracket {
    pub kind: AxisKind,
    pub lower_index: usize,
    pub upper_index: usize,
    pub lower: Ratio,
    pub upper: Ratio,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContinuationCorner {
    pub index: usize,
    pub amount: Money,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContinuationOutcome {
    Bounded(ScoreEnclosure),
    FallbackRequired(FallbackReason),
}

#[derive(Clone, Debug)]
pub struct FrozenContinuation {
    spec: ContinuationSpec,
    review: Option<ReviewedContinuationError>,
    strides: Vec<usize>,
    checked_edges: usize,
    certification_failure: Option<FallbackReason>,
    statement: Digest32,
    bytes: Vec<u8>,
    digest: Digest32,
    remaining: LogicalBudget,
}

#[derive(Clone, Debug)]
pub struct ContinuationReport {
    table: Digest32,
    query: ContinuationQuery,
    cell: Vec<AxisBracket>,
    corners: Vec<ContinuationCorner>,
    outcome: ContinuationOutcome,
    bytes: Vec<u8>,
    digest: Digest32,
    remaining: LogicalBudget,
}

#[derive(Debug)]
pub enum ContinuationError {
    Invalid {
        code: RefusalCode,
        field: &'static str,
        detail: &'static str,
    },
    Money(MoneyError),
    Arithmetic(WideError),
    Stopped(KernelStop),
}
impl ContinuationError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Invalid { code, .. } => *code,
            Self::Money(error) => error.code(),
            Self::Arithmetic(error) => error.code(),
            Self::Stopped(KernelStop::Refused(refusal)) => refusal.code(),
            Self::Stopped(_) => RefusalCode(242),
        }
    }
}
impl fmt::Display for ContinuationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "continuation table: {self:?}")
    }
}
impl std::error::Error for ContinuationError {}
impl From<MoneyError> for ContinuationError {
    fn from(value: MoneyError) -> Self {
        Self::Money(value)
    }
}
impl From<WideError> for ContinuationError {
    fn from(value: WideError) -> Self {
        Self::Arithmetic(value)
    }
}
impl From<KernelStop> for ContinuationError {
    fn from(value: KernelStop) -> Self {
        Self::Stopped(value)
    }
}
fn invalid(code: u16, field: &'static str, detail: &'static str) -> ContinuationError {
    ContinuationError::Invalid {
        code: RefusalCode(code),
        field,
        detail,
    }
}
fn limited() -> ContinuationError {
    invalid(
        624,
        "continuation.limit",
        "table or record exceeds its declared resource ceiling",
    )
}
fn reserve_arithmetic(work_limit: u64, operations: u64) -> Result<(), ContinuationError> {
    WorkBudget::new(work_limit)?;
    if operations > work_limit {
        return Err(WideError::WorkLimit {
            limit: work_limit,
            used: operations,
        }
        .into());
    }
    Ok(())
}

struct Shape {
    strides: Vec<usize>,
    edges: usize,
}
impl ContinuationSpec {
    /// Persist the typed table resource. This validates the complete wire
    /// representation; money-book admission and proof checks remain at freeze.
    pub fn p8_bytes(&self) -> Result<Vec<u8>, ContinuationError> {
        let bytes = canonical::to_bytes(self).map_err(codec::error)?;
        if bytes.len() > MAX_CONTINUATION_RECORD_BYTES {
            return Err(limited());
        }
        Ok(bytes)
    }

    /// Decode only the table specification. No cached edge certification or
    /// numerical result is admitted by decoding it.
    pub fn from_p8(bytes: &[u8]) -> Result<Self, ContinuationError> {
        if bytes.len() > MAX_CONTINUATION_RECORD_BYTES {
            return Err(limited());
        }
        canonical::from_bytes(bytes).map_err(codec::error)
    }

    fn shape(&self) -> Result<Shape, ContinuationError> {
        if self.axes.is_empty()
            || self.axes.len() > MAX_CONTINUATION_AXES
            || self.corners.len() > MAX_CONTINUATION_CORNERS
            || self.header.unit.code.len() > 32
        {
            return Err(limited());
        }
        if self.header.context == Digest32::default()
            || self.header.source.reference.digest == Digest32::default()
        {
            return Err(invalid(
                218,
                "continuation.context",
                "source and conditioning identities are required",
            ));
        }
        if self
            .axes
            .windows(2)
            .any(|pair| pair[0].kind >= pair[1].kind)
        {
            return Err(invalid(
                218,
                "continuation.axes",
                "axes must be unique and in canonical declaration order",
            ));
        }
        if !self
            .axes
            .iter()
            .any(|axis| axis.kind != AxisKind::ManagementAgeYears && axis.knots.len() >= 2)
        {
            return Err(invalid(
                609,
                "continuation.stock",
                "an age-only or constant-stock table cannot appraise terminal forest stock",
            ));
        }
        let mut count = 1usize;
        let mut strides = vec![0; self.axes.len()];
        for (axis, stride) in self.axes.iter().zip(&mut strides).rev() {
            if axis.knots.is_empty() || axis.knots.len() > MAX_CONTINUATION_KNOTS {
                return Err(limited());
            }
            if axis.knots.iter().any(|v| *v < Ratio::ZERO)
                || axis.knots.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(invalid(
                    218,
                    "continuation.knots",
                    "physical knots must be nonnegative and strictly increasing",
                ));
            }
            *stride = count;
            count = count.checked_mul(axis.knots.len()).ok_or_else(limited)?;
            if count > MAX_CONTINUATION_CORNERS {
                return Err(limited());
            }
        }
        if self.corners.len() != count {
            return Err(invalid(
                218,
                "continuation.corners",
                "exactly one corner is required for every grid coordinate",
            ));
        }
        let edges = self
            .axes
            .iter()
            .map(|axis| count / axis.knots.len() * (axis.knots.len() - 1))
            .sum();
        for corner in &self.corners {
            self.check_money(corner)?;
        }
        if self.header.rate.basis != self.header.basis {
            return Err(invalid(
                117,
                "continuation.rate",
                "discount and continuation money bases differ",
            ));
        }
        canonical::to_bytes(&self.header.rate)
            .map_err(|_| invalid(218, "continuation.rate", "invalid canonical rate"))?;
        Ok(Shape { strides, edges })
    }
    fn check_money(&self, amount: &Money) -> Result<(), ContinuationError> {
        if amount.unit != self.header.unit || amount.basis != self.header.basis {
            return Err(invalid(
                115,
                "continuation.money",
                "all amounts must share the complete frozen currency and money basis",
            ));
        }
        Ok(())
    }
    /// Bind all input bytes, including row-major order, directions, provenance,
    /// carry, rate and the exclusion of handoff-obligation costs.
    pub fn statement_digest(&self) -> Result<Digest32, ContinuationError> {
        self.shape()?;
        self.validated_statement_digest()
    }
    fn validated_statement_digest(&self) -> Result<Digest32, ContinuationError> {
        Ok(Digest32::derive(
            FORMAT_ID,
            &record::encode(record::spec(self))?,
        ))
    }
    /// Bind the error magnitude too: a proof for a wider bound cannot be
    /// silently attached to a narrower numerical statement.
    pub fn error_statement(&self, max_abs_error: &Money) -> Result<Digest32, ContinuationError> {
        self.bound_error_statement(self.statement_digest()?, max_abs_error)
    }
    fn bound_error_statement(
        &self,
        statement: Digest32,
        max_abs_error: &Money,
    ) -> Result<Digest32, ContinuationError> {
        self.check_money(max_abs_error)?;
        if max_abs_error.mantissa < 0 {
            return Err(invalid(
                111,
                "continuation.error",
                "absolute error margin must be nonnegative",
            ));
        }
        Ok(Digest32::derive(
            FORMAT_ID,
            &record::encode(record::error_statement(statement, max_abs_error))?,
        ))
    }
}

impl FrozenContinuation {
    /// Freeze supplied premises. No invalid or partially checked table is
    /// returned on cancellation, malformed input, money mismatch or exhaustion.
    /// Well-formed but uncertified tables return a fallback-required result.
    pub fn new(
        ctl: &KernelCtl<'_>,
        spec: ContinuationSpec,
        review: Option<ReviewedContinuationError>,
        bases: &MoneyBasisBook,
        scales: &FaUnitScales,
        work_limit: u64,
    ) -> Result<Self, ContinuationError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        let shape = spec.shape()?;
        if spec.header.known_at > ctl.now {
            return Err(invalid(
                108,
                "continuation.known_at",
                "table was unavailable at its declared freeze",
            ));
        }
        Money::from_minor_units(
            0,
            spec.header.unit.clone(),
            spec.header.basis,
            bases,
            scales,
        )?;
        if scales.scale(&spec.header.unit)? != spec.header.scale {
            return Err(invalid(
                115,
                "continuation.scale",
                "currency scale differs from its immutable declaration",
            ));
        }
        let operations = (spec.corners.len() + shape.edges) as u64;
        reserve_arithmetic(work_limit, operations)?;
        meter.charge(LogicalBudget {
            stand_years: 0,
            solver_iters: operations,
        })?;
        let statement = spec.validated_statement_digest()?;
        if let Some(proof) = &review {
            if proof.artifact == Digest32::default()
                || proof.statement != spec.bound_error_statement(statement, &proof.max_abs_error)?
            {
                return Err(invalid(
                    218,
                    "continuation.review",
                    "review must bind this entire table and exact error magnitude",
                ));
            }
        }
        let mut failure = match (spec.corner_kind, spec.separable) {
            (CornerKind::MonteCarlo, _) => Some(FallbackReason::MonteCarloCorners),
            (_, false) => Some(FallbackReason::CoupledState),
            _ => None,
        };
        for (axis, stride) in spec.axes.iter().zip(&shape.strides) {
            if axis.direction == AxisDirection::None {
                failure.get_or_insert(FallbackReason::UncertifiedDirection { axis: axis.kind });
            }
            // Check all parallel edges, including the ones away from the main
            // diagonal. A favorable pair of opposite corners is insufficient.
            for lower in 0..spec.corners.len() {
                if lower % 256 == 0 {
                    meter.checkpoint()?;
                }
                let coordinate = (lower / stride) % axis.knots.len();
                if coordinate + 1 == axis.knots.len() {
                    continue;
                }
                let upper = lower + stride;
                let left = spec.corners[lower].mantissa;
                let right = spec.corners[upper].mantissa;
                let wrong = match axis.direction {
                    AxisDirection::Increasing => right < left,
                    AxisDirection::Decreasing => right > left,
                    AxisDirection::None => false,
                };
                if wrong {
                    failure.get_or_insert(FallbackReason::NonMonotoneEdge {
                        axis: axis.kind,
                        lower_corner: lower,
                        upper_corner: upper,
                    });
                }
            }
        }
        if review.is_none() {
            failure.get_or_insert(FallbackReason::MissingErrorWitness);
        }
        let bytes = record::encode(record::frozen(
            &spec,
            review.as_ref(),
            statement,
            shape.edges,
            failure.as_ref(),
        ))?;
        let digest = Digest32::derive(FORMAT_ID, &bytes);
        meter.checkpoint()?;
        Ok(Self {
            spec,
            review,
            strides: shape.strides,
            checked_edges: shape.edges,
            certification_failure: failure,
            statement,
            bytes,
            digest,
            remaining: meter.remaining(),
        })
    }
    /// Restore a frozen record by rechecking all inputs, edges, review binding
    /// and monetary declarations. Cached results never bypass construction.
    pub fn from_p8(
        ctl: &KernelCtl<'_>,
        bytes: &[u8],
        bases: &MoneyBasisBook,
        scales: &FaUnitScales,
        work_limit: u64,
    ) -> Result<Self, ContinuationError> {
        ctl.meter().checkpoint()?;
        let (spec, review) = codec::frozen_inputs(bytes)?;
        let restored = Self::new(ctl, spec, review, bases, scales, work_limit)?;
        if restored.p8_bytes() != bytes {
            return Err(invalid(
                218,
                "continuation.record",
                "frozen record differs from its fully recomputed checks",
            ));
        }
        Ok(restored)
    }

    pub fn header(&self) -> &ContinuationHeader {
        &self.spec.header
    }
    pub fn axes(&self) -> &[ContinuationAxis] {
        &self.spec.axes
    }
    pub fn spec(&self) -> &ContinuationSpec {
        &self.spec
    }
    pub fn review(&self) -> Option<&ReviewedContinuationError> {
        self.review.as_ref()
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn statement(&self) -> Digest32 {
        self.statement
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn checked_edges(&self) -> usize {
        self.checked_edges
    }
    pub fn certification_failure(&self) -> Option<&FallbackReason> {
        self.certification_failure.as_ref()
    }
    /// Unspent logical work from the construction or restoration that produced
    /// this object. An outer restorer can debit one shared multi-table meter.
    pub fn remaining_budget(&self) -> LogicalBudget {
        self.remaining
    }

    pub fn evaluate(
        &self,
        ctl: &KernelCtl<'_>,
        query: &ContinuationQuery,
        work_limit: u64,
    ) -> Result<ContinuationReport, ContinuationError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if query.context != self.spec.header.context || query.handoff == Digest32::default() {
            return Err(invalid(
                218,
                "continuation.query",
                "query conditioning or handoff identity does not match",
            ));
        }
        if self.spec.header.known_at > query.at
            || query.at > ctl.now
            || query.at < self.spec.header.rate.valuation_at
        {
            return Err(invalid(
                108,
                "continuation.query.at",
                "query predates its frozen inputs or is unavailable at evaluation",
            ));
        }
        if query.values.len() != self.spec.axes.len() {
            return Err(invalid(
                218,
                "continuation.query.axes",
                "one physical value is required for each frozen axis",
            ));
        }
        let mut query = query.clone();
        query.values.sort_by_key(|(axis, _)| *axis);
        if query.values.iter().map(|(axis, _)| *axis).ne(self
            .spec
            .axes
            .iter()
            .map(|axis| axis.kind))
        {
            return Err(invalid(
                218,
                "continuation.query.axes",
                "duplicate, missing or foreign physical coordinate",
            ));
        }
        // A bounded search plus at most eight selected corners. No work is
        // scaled by an untrusted requested horizon or interpolated rollout.
        let operations = (16 * self.spec.axes.len() + (1 << self.spec.axes.len())) as u64;
        reserve_arithmetic(work_limit, operations)?;
        meter.charge(LogicalBudget {
            stand_years: 0,
            solver_iters: operations,
        })?;
        let mut cell = Vec::with_capacity(self.spec.axes.len());
        let mut failure = self.certification_failure.clone();
        for (axis, (_, value)) in self.spec.axes.iter().zip(&query.values) {
            meter.checkpoint()?;
            let bracket = match axis.knots.binary_search(value) {
                Ok(index) => Some((index, index)),
                Err(index) if index > 0 && index < axis.knots.len() => Some((index - 1, index)),
                Err(_) => None,
            };
            if let Some((lower, upper)) = bracket {
                cell.push(AxisBracket {
                    kind: axis.kind,
                    lower_index: lower,
                    upper_index: upper,
                    lower: axis.knots[lower],
                    upper: axis.knots[upper],
                });
            } else {
                failure = Some(FallbackReason::OutsideSupport { axis: axis.kind });
            }
        }
        let mut corners = Vec::new();
        if cell.len() == self.spec.axes.len() {
            let mut indexes = BTreeSet::new();
            for bits in 0..(1 << cell.len()) {
                let index = cell
                    .iter()
                    .zip(&self.strides)
                    .enumerate()
                    .map(|(axis, (bracket, stride))| {
                        let coordinate = if bits & (1 << axis) == 0 {
                            bracket.lower_index
                        } else {
                            bracket.upper_index
                        };
                        coordinate * stride
                    })
                    .sum::<usize>();
                indexes.insert(index);
            }
            for index in indexes {
                meter.checkpoint()?;
                corners.push(ContinuationCorner {
                    index,
                    amount: self.spec.corners[index].clone(),
                });
            }
        }
        let outcome = if let Some(reason) = failure {
            ContinuationOutcome::FallbackRequired(reason)
        } else {
            let margin = self
                .review
                .as_ref()
                .expect("certification checks error witness")
                .max_abs_error
                .mantissa;
            let lo = corners
                .iter()
                .map(|c| c.amount.mantissa)
                .min()
                .expect("nonempty checked grid");
            let hi = corners
                .iter()
                .map(|c| c.amount.mantissa)
                .max()
                .expect("nonempty checked grid");
            let lower = lo.checked_sub(margin).ok_or(WideError::OutOfRange)?;
            let upper = hi.checked_add(margin).ok_or(WideError::OutOfRange)?;
            // Integer-money corners and margins are exact. Taking the outward
            // extrema preserves enclosure without any intermediate rounding.
            let amount = |mantissa| Money {
                mantissa,
                unit: self.spec.header.unit.clone(),
                basis: self.spec.header.basis,
            };
            ContinuationOutcome::Bounded(ScoreEnclosure {
                lower: amount(lower),
                upper: amount(upper),
            })
        };
        let mut report = ContinuationReport {
            table: self.digest,
            query,
            cell,
            corners,
            outcome,
            bytes: Vec::new(),
            digest: Digest32::default(),
            remaining: meter.remaining(),
        };
        report.bytes = record::encode(record::report(self, &report))?;
        report.digest = Digest32::derive(FORMAT_ID, &report.bytes);
        meter.checkpoint()?;
        Ok(report)
    }
}

impl ContinuationReport {
    pub fn table(&self) -> Digest32 {
        self.table
    }
    pub fn query(&self) -> &ContinuationQuery {
        &self.query
    }
    pub fn handoff(&self) -> Digest32 {
        self.query.handoff
    }
    pub fn at(&self) -> ForestTime {
        self.query.at
    }
    pub fn cell(&self) -> &[AxisBracket] {
        &self.cell
    }
    pub fn corners(&self) -> &[ContinuationCorner] {
        &self.corners
    }
    pub fn outcome(&self) -> &ContinuationOutcome {
        &self.outcome
    }
    pub fn bounds(&self) -> Option<&ScoreEnclosure> {
        match &self.outcome {
            ContinuationOutcome::Bounded(bounds) => Some(bounds),
            _ => None,
        }
    }
    pub fn fallback(&self) -> Option<&FallbackReason> {
        match &self.outcome {
            ContinuationOutcome::FallbackRequired(reason) => Some(reason),
            _ => None,
        }
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn remaining_budget(&self) -> LogicalBudget {
        self.remaining
    }
}
