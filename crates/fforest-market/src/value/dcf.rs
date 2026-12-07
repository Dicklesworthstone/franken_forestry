//! Dated cash plus explicit continuation, rounded once after signed aggregation.
//!
//! Rights are caller-declared disjoint accounting scopes, not a legal title
//! opinion. Covering them does not admit a continuation for gym confirmation.

use super::{CashBasis, ValuationError};
use crate::contracts::{CashReport, ContractError};
use fforest_claim::{EvidenceClass, claim::evidence};
use fforest_core::money::discount::DiscountError;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{ContinuationDigest, Digest32, EvidenceRef, RightsBundleRef, ScenarioDrawId, WorldKind},
    money::{
        DatedCash, DiscountOutcome, FaUnitRef, FaUnitScales, Money, MoneyBasisBook, MoneyBasisId,
        MoneyError, RateClaim, RateSource, Rounding,
        discount::discount,
        wide::{WideError, WorkBudget},
    },
    refusal::{self, RefusalCode},
    time::ForestTime,
};
use std::{collections::BTreeSet, fmt};

mod merge;
pub use merge::{CashAdmission, CashAdmissionKind, CashMergeProof, MAX_CASH_MERGE_PARENTS};
mod extension;
pub use extension::ContractCashExtension;

pub const MAX_DCF_ROWS: usize = 65_536;
pub const MAX_DCF_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueSource {
    pub reference: EvidenceRef,
    pub class: EvidenceClass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CashTag {
    /// An occurrence, not a documentary source: counted at most once.
    Realized { occurrence: Digest32 },
    /// Repeated scenario rows are separate cash, even on the same draw.
    Scenario { draw: ScenarioDrawId },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CashPurpose {
    Operating,
    Carry,
    /// These scopes have no remaining terminal value after this disposal.
    Disposal {
        rights: Vec<RightsBundleRef>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashLine {
    pub cash: DatedCash,
    pub available_at: ForestTime,
    pub source: ValueSource,
    pub tag: CashTag,
    pub purpose: CashPurpose,
}

/// Context shared by cash and marks. A CashBasis denominator is retained;
/// per-acre money never silently becomes total money on the support.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DcfBasis {
    pub world: WorldKind,
    pub cash: CashBasis,
    pub unit: FaUnitRef,
    pub money: MoneyBasisId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashSet {
    basis: DcfBasis,
    lines: Vec<CashLine>,
    replay: Option<Digest32>,
    replay_available_at: Option<ForestTime>,
    replay_evidence: Option<EvidenceClass>,
    scenario_projection: Option<ScenarioAdmission>,
    admitted_scale: Option<u8>,
    replay_contract: Option<fforest_core::ids::ContractId>,
    replay_extension: Option<ContractCashExtension>,
    merged: Option<CashMergeProof>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ScenarioAdmission {
    projection: Digest32,
    available_at: ForestTime,
    evidence: EvidenceClass,
    draw: ScenarioDrawId,
    kind: CashAdmissionKind,
    exclusive_sources: Vec<Digest32>,
    declaration: Option<ValueSource>,
}
impl CashSet {
    /// Inputs are validated at valuation, not authenticated by this constructor.
    pub fn supplied(basis: DcfBasis, lines: Vec<CashLine>) -> Self {
        Self {
            basis,
            lines,
            replay: None,
            replay_available_at: None,
            replay_evidence: None,
            scenario_projection: None,
            admitted_scale: None,
            replay_contract: None,
            replay_extension: None,
            merged: None,
        }
    }
    /// Only actual Advance/Payment receipts become cash. Invoices, recognized
    /// revenue, due dates and unpaid receivables do not. Replay as-of is a
    /// conservative availability bound; its evidence applies even when no cash
    /// was received, and its admitted currency scale is frozen.
    pub fn from_contract(
        report: &CashReport,
        cash_basis: CashBasis,
        bases: &MoneyBasisBook,
        units: &FaUnitScales,
    ) -> Result<Self, DcfError> {
        if cash_basis.per.is_some() {
            return Err(invalid(
                refusal::code(102),
                "value.dcf.contract_cash_basis",
                "contract receipts are total cash; an explicit conversion is required before expressing them per area or quantity",
            ));
        }
        report.check_money_context(bases, units)?;
        let lines = report
            .receipts()
            .iter()
            .map(|receipt| CashLine {
                cash: receipt.cash().clone(),
                available_at: report.as_of(),
                source: ValueSource {
                    reference: receipt.evidence().source,
                    class: evidence::meet(report.evidence(), &receipt.evidence().class),
                },
                tag: CashTag::Realized {
                    occurrence: receipt.source_id(),
                },
                purpose: CashPurpose::Operating,
            })
            .collect();
        Ok(Self {
            basis: DcfBasis {
                world: report.world().clone(),
                cash: cash_basis,
                unit: report.unit().clone(),
                money: report.money_basis(),
            },
            lines,
            replay: Some(report.digest()),
            replay_available_at: Some(report.as_of()),
            replay_evidence: Some(report.evidence().clone()),
            scenario_projection: None,
            admitted_scale: Some(report.currency_scale()),
            replay_contract: Some(report.contract().clone()),
            replay_extension: None,
            merged: None,
        })
    }
    /// Internal checked bridges freeze the monetary scale and retain overall
    /// projection provenance independently of individual cash rows. The bridge
    /// admits its Sim world, scenario tags, sources and amounts before calling.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn admitted_scenario(
        basis: DcfBasis,
        lines: Vec<CashLine>,
        projection: Digest32,
        available_at: ForestTime,
        evidence: EvidenceClass,
        currency_scale: u8,
        draw: ScenarioDrawId,
        exclusive_sources: Vec<Digest32>,
    ) -> Self {
        Self {
            basis,
            lines,
            replay: None,
            replay_available_at: None,
            replay_evidence: None,
            scenario_projection: Some(ScenarioAdmission {
                projection,
                available_at,
                evidence,
                draw,
                kind: CashAdmissionKind::ScenarioProjection,
                exclusive_sources,
                declaration: None,
            }),
            admitted_scale: Some(currency_scale),
            replay_contract: None,
            replay_extension: None,
            merged: None,
        }
    }
    pub fn basis(&self) -> &DcfBasis {
        &self.basis
    }
    pub fn lines(&self) -> &[CashLine] {
        &self.lines
    }
    pub fn replay(&self) -> Option<Digest32> {
        self.replay
    }
    /// A checked scenario projection, kept distinct from actual contract replay.
    pub fn scenario_projection(&self) -> Option<Digest32> {
        self.scenario_projection.as_ref().map(|p| p.projection)
    }
}

/// Included means explicit nonpositive Carry rows (at least one, possibly
/// zero), and carry included in terminal marks. No annual expense is inferred.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarryTreatment {
    Included,
    Excluded,
}

/// Signed mark at the horizon on the CashSet's complete money/support basis.
/// The continuation digest identifies a supplied model, not its admission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalMark {
    pub rights: Vec<RightsBundleRef>,
    pub at: ForestTime,
    pub amount: Money,
    pub continuation: ContinuationDigest,
    /// None is an explicitly deterministic mark. Scenario marks must share
    /// the cash path's draw; alternative outcomes are never additive cash.
    pub draw: Option<ScenarioDrawId>,
    pub carry: CarryTreatment,
    pub available_at: ForestTime,
    pub source: ValueSource,
}

pub struct DcfRequest<'a> {
    pub cash: &'a CashSet,
    /// Nonempty roster of caller-declared disjoint scopes.
    pub rights: &'a [RightsBundleRef],
    pub terminal: &'a [TerminalMark],
    pub carry: CarryTreatment,
    pub rate: &'a RateClaim,
    pub rate_source: &'a ValueSource,
    pub rate_available_at: ForestTime,
    pub horizon_end: ForestTime,
    pub as_known_at: ForestTime,
    pub require_complete: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueCoverage {
    DeclaredRightsCovered,
    PartialValue {
        unvalued_rights: Vec<RightsBundleRef>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DcfError {
    Invalid(ValuationError),
    Discount(DiscountError),
    /// Registered 185 is not yet a completed S0 Refusal DTO.
    TerminalValueDoubleCounted {
        right: RightsBundleRef,
    },
    /// Registered 190 is not yet a completed S0 Refusal DTO.
    PartialValueAsTotal {
        unvalued_rights: Vec<RightsBundleRef>,
    },
}
impl DcfError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Invalid(e) => e.code(),
            Self::Discount(e) => e.code(),
            Self::TerminalValueDoubleCounted { .. } => RefusalCode(185),
            Self::PartialValueAsTotal { .. } => RefusalCode(190),
        }
    }
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Invalid(e) => e.refusal.exit().0,
            Self::Discount(e) => e.error.refusal.exit().0,
            Self::TerminalValueDoubleCounted { .. } | Self::PartialValueAsTotal { .. } => 3,
        }
    }
}
impl fmt::Display for DcfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(e) => fmt::Display::fmt(e, f),
            Self::Discount(e) => fmt::Display::fmt(e, f),
            Self::TerminalValueDoubleCounted { right } => write!(
                f,
                "FFOREST-REF-185: overlapping disposal/terminal scope {}",
                right.0
            ),
            Self::PartialValueAsTotal { unvalued_rights } => write!(
                f,
                "FFOREST-REF-190: {} scopes lack a disposal or continuation",
                unvalued_rights.len()
            ),
        }
    }
}
impl std::error::Error for DcfError {}
impl From<ValuationError> for DcfError {
    fn from(e: ValuationError) -> Self {
        Self::Invalid(e)
    }
}
impl From<MoneyError> for DcfError {
    fn from(e: MoneyError) -> Self {
        Self::Invalid(e.into())
    }
}
impl From<WideError> for DcfError {
    fn from(e: WideError) -> Self {
        Self::Invalid(e.into())
    }
}
impl From<canonical::Error> for DcfError {
    fn from(e: canonical::Error) -> Self {
        Self::Invalid(e.into())
    }
}
impl From<DiscountError> for DcfError {
    fn from(e: DiscountError) -> Self {
        Self::Discount(e)
    }
}
impl From<ContractError> for DcfError {
    fn from(e: ContractError) -> Self {
        Self::Invalid(ValuationError {
            refusal: e.refusal,
            detail: e.detail,
        })
    }
}
fn invalid(code: RefusalCode, field: &str, detail: &str) -> DcfError {
    ValuationError::new(code, field, detail).into()
}

/// Component displays can differ by a cent from their sum: total discounts
/// the original combined signed legs and rounds once. All fields are immutable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DcfValuation {
    basis: DcfBasis,
    scale: u8,
    coverage: ValueCoverage,
    evidence: EvidenceClass,
    operating: DiscountOutcome,
    continuation: DiscountOutcome,
    total: DiscountOutcome,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}
impl DcfValuation {
    pub fn basis(&self) -> &DcfBasis {
        &self.basis
    }
    pub fn currency_scale(&self) -> u8 {
        self.scale
    }
    pub fn coverage(&self) -> &ValueCoverage {
        &self.coverage
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn operating(&self) -> &DiscountOutcome {
        &self.operating
    }
    pub fn continuation(&self) -> &DiscountOutcome {
        &self.continuation
    }
    pub fn total(&self) -> &DiscountOutcome {
        &self.total
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

/// Value cash settling in [valuation_at, horizon_end] plus marks at the horizon.
/// All sources must be available by as_known_at. Retrospective valuation is
/// explicit: both dates are retained, without claiming prospective knowledge.
/// Discount failures retain proof bounds and return no partial monetary result.
pub fn discounted_cash_flow(
    request: &DcfRequest<'_>,
    bases: &MoneyBasisBook,
    units: &FaUnitScales,
    rounding: &Rounding,
    work_limit: u64,
) -> Result<DcfValuation, DcfError> {
    WorkBudget::new(work_limit)?;
    let cash = request.cash;
    let basis = &cash.basis;
    let mut rows = cash
        .lines
        .len()
        .saturating_add(request.terminal.len())
        .saturating_add(request.rights.len());
    if rows > MAX_DCF_ROWS {
        return Err(limit_error());
    }
    for line in &cash.lines {
        if let CashPurpose::Disposal { rights } = &line.purpose {
            rows = rows.saturating_add(rights.len());
        }
    }
    for mark in request.terminal {
        rows = rows.saturating_add(mark.rights.len());
    }
    if rows > MAX_DCF_ROWS || rows as u128 > u128::from(work_limit) {
        return Err(limit_error());
    }
    if request.rights.is_empty() || request.horizon_end < request.rate.valuation_at {
        return Err(invalid(
            refusal::code(110),
            "value.dcf.horizon",
            "supply scopes and a horizon at or after valuation",
        ));
    }
    WorldKind::from_value(&basis.world.to_value())?;
    canonical::to_bytes(request.rate)?;
    check_available(request.rate_available_at, request.as_known_at)?;
    if let Some(available_at) = cash.replay_available_at {
        check_available(available_at, request.as_known_at)?;
    }
    if let Some(projection) = &cash.scenario_projection {
        check_available(projection.available_at, request.as_known_at)?;
    }
    if let Some(merged) = &cash.merged {
        check_available(merged.available_at(), request.as_known_at)?;
    }
    if request.rate.basis != basis.money {
        return Err(invalid(
            refusal::code(117),
            "value.dcf.rate",
            "rate and cash economic bases differ",
        ));
    }
    if basis.unit.code.len() > 1024 {
        return Err(limit_error());
    }
    let zero = Money::from_minor_units(0, basis.unit.clone(), basis.money, bases, units)?;
    let scale = units.scale(&basis.unit)?;
    if cash.admitted_scale.is_some_and(|old| old != scale) {
        return Err(invalid(
            refusal::code(115),
            "value.dcf.currency",
            "admitted cash's immutable currency scale changed",
        ));
    }
    let expected: BTreeSet<_> = request.rights.iter().copied().collect();
    if expected.len() != request.rights.len() {
        return Err(invalid(
            refusal::code(218),
            "value.dcf.rights",
            "duplicate declared scope",
        ));
    }
    let mut consumed = BTreeSet::new();
    let mut realized = BTreeSet::new();
    let mut scenario = cash.admitted_scenario_draw();
    let mut carry_rows = 0;
    let mut class = evidence::meet(&EvidenceClass::Derived, &request.rate_source.class);
    if let Some(replay_evidence) = &cash.replay_evidence {
        class = evidence::meet(&class, replay_evidence);
    }
    if let Some(projection) = &cash.scenario_projection {
        class = evidence::meet(&class, &projection.evidence);
    }
    if let Some(merged) = &cash.merged {
        class = evidence::meet(&class, merged.evidence());
    }
    if request.rate.source == RateSource::Assumed {
        class = evidence::meet(&class, &EvidenceClass::Assumed);
    }
    let mut operating_rows = Vec::with_capacity(cash.lines.len());
    for line in &cash.lines {
        let at = line.cash.settlement_at;
        if at < request.rate.valuation_at || at > request.horizon_end {
            return Err(invalid(
                refusal::code(110),
                "value.dcf.cash.at",
                "cash falls outside the declared horizon",
            ));
        }
        check_available(line.available_at, request.as_known_at)?;
        if let CashTag::Realized { occurrence } = line.tag {
            if line.available_at < at {
                return Err(invalid(
                    refusal::code(108),
                    "value.dcf.cash.available_at",
                    "realized cash cannot be known before settlement",
                ));
            }
            if !realized.insert(occurrence) {
                return Err(invalid(
                    refusal::code(218),
                    "value.dcf.cash.occurrence",
                    "realized occurrence supplied twice",
                ));
            }
        }
        if let CashTag::Scenario { draw } = line.tag {
            check_draw(&mut scenario, draw)?;
        }
        check_amount(&line.cash.amount, &zero, bases, units)?;
        match &line.purpose {
            CashPurpose::Carry => {
                carry_rows += 1;
                if request.carry == CarryTreatment::Excluded || line.cash.amount.mantissa > 0 {
                    return Err(invalid(
                        refusal::code(110),
                        "value.dcf.carry",
                        "included carry rows must be nonpositive costs",
                    ));
                }
            }
            CashPurpose::Disposal { rights } => consume_rights(rights, &expected, &mut consumed)?,
            CashPurpose::Operating => (),
        }
        class = evidence::meet(&class, &line.source.class);
        operating_rows.push((canonical::encode(&line_value(line))?, line.cash.clone()));
    }
    if request.carry == CarryTreatment::Included && carry_rows == 0 {
        return Err(invalid(
            refusal::code(110),
            "value.dcf.carry",
            "included carry needs a cost row, including an explicit zero when appropriate",
        ));
    }
    let mut terminal_rows = Vec::with_capacity(request.terminal.len());
    for mark in request.terminal {
        if let Some(draw) = mark.draw {
            check_draw(&mut scenario, draw)?;
        }
        if mark.at != request.horizon_end || mark.carry != request.carry {
            return Err(invalid(
                refusal::code(110),
                "value.dcf.terminal",
                "continuation date and carry treatment must match the request",
            ));
        }
        check_available(mark.available_at, request.as_known_at)?;
        check_amount(&mark.amount, &zero, bases, units)?;
        consume_rights(&mark.rights, &expected, &mut consumed)?;
        class = evidence::meet(&class, &mark.source.class);
        terminal_rows.push((
            canonical::encode(&terminal_value(mark))?,
            DatedCash {
                amount: mark.amount.clone(),
                settlement_at: mark.at,
            },
        ));
    }
    let unvalued_rights: Vec<_> = expected.difference(&consumed).copied().collect();
    if request.require_complete && !unvalued_rights.is_empty() {
        return Err(DcfError::PartialValueAsTotal { unvalued_rights });
    }
    let coverage = if unvalued_rights.is_empty() {
        ValueCoverage::DeclaredRightsCovered
    } else {
        ValueCoverage::PartialValue { unvalued_rights }
    };
    // Keep duplicate scenario rows. S0 groups signed same-date legs in wide
    // integers, so large cancellation is handled before scaling/rounding.
    operating_rows.sort_by(|a, b| a.0.cmp(&b.0));
    terminal_rows.sort_by(|a, b| a.0.cmp(&b.0));
    // Keep existing supplied/contract v1 records byte-compatible. Projected
    // cash uses explicit v2 diagnostics and never occupies contract-replay slots.
    let (method, input_domain, result_domain) = if cash.merged.is_some()
        || cash.replay_extension.is_some()
        || cash
            .scenario_projection
            .as_ref()
            .is_some_and(|p| p.kind == CashAdmissionKind::ScenarioCosts)
    {
        (
            "dated-cash-dcf-v3",
            "fforest-market/value/dated-cash-inputs-v3",
            "fforest-market/value/dated-cash-result-v3",
        )
    } else if cash.scenario_projection.is_some() {
        (
            "dated-cash-dcf-v2",
            "fforest-market/value/dated-cash-inputs-v2",
            "fforest-market/value/dated-cash-result-v2",
        )
    } else {
        (
            "dated-cash-dcf-v1",
            "fforest-market/value/dated-cash-inputs-v1",
            "fforest-market/value/dated-cash-result-v1",
        )
    };
    let mut input_value = obj([
        ("method", Value::str(method)),
        ("world", basis.world.to_value()),
        ("cash_basis", cash_basis_value(&basis.cash)),
        ("currency", basis.unit.to_value()),
        ("currency_scale", scale.to_value()),
        ("money_basis", bases.get(basis.money)?.to_value()),
        ("contract_replay", cash.replay.to_value()),
        (
            "contract_replay_available_at",
            cash.replay_available_at.to_value(),
        ),
        ("contract_replay_evidence", cash.replay_evidence.to_value()),
        (
            "rights",
            expected.iter().copied().collect::<Vec<_>>().to_value(),
        ),
        ("cash", decoded_rows(&operating_rows)?),
        ("terminal", decoded_rows(&terminal_rows)?),
        ("carry", carry_value(request.carry)),
        ("rate", request.rate.to_value()),
        ("rate_source", source_value(request.rate_source)),
        ("rate_available_at", request.rate_available_at.to_value()),
        ("horizon_end", request.horizon_end.to_value()),
        ("as_known_at", request.as_known_at.to_value()),
        ("require_complete", request.require_complete.to_value()),
        ("rounding", rounding.to_value()),
    ]);
    if let Some(projection) = &cash.scenario_projection {
        let Value::Object(fields) = &mut input_value else {
            unreachable!("DCF input is constructed as an object")
        };
        fields.push((
            "scenario_projection".into(),
            obj([
                ("projection", projection.projection.to_value()),
                ("available_at", projection.available_at.to_value()),
                ("evidence", projection.evidence.to_value()),
                ("currency_scale", cash.admitted_scale.to_value()),
            ]),
        ));
        if projection.kind == CashAdmissionKind::ScenarioCosts {
            fields.push((
                "scenario_cost_source".into(),
                obj([
                    ("draw", projection.draw.to_value()),
                    (
                        "declaration",
                        projection
                            .declaration
                            .as_ref()
                            .map_or(Value::Null, source_value),
                    ),
                    ("exclusive_sources", projection.exclusive_sources.to_value()),
                ]),
            ));
        }
    }
    if let Some(merged) = &cash.merged {
        let Value::Object(fields) = &mut input_value else {
            unreachable!("DCF input is constructed as an object")
        };
        fields.push(("cash_merge".into(), merge::admission_value(merged)));
    }
    if let Some(extension) = &cash.replay_extension {
        let Value::Object(fields) = &mut input_value else {
            unreachable!("DCF input is constructed as an object")
        };
        fields.push((
            "contract_cash_extension".into(),
            extension::admission_value(extension),
        ));
    }
    let input_bytes = bounded_encode(&input_value)?;
    let inputs = Digest32::derive(input_domain, &input_bytes);
    let operating: Vec<_> = operating_rows.into_iter().map(|(_, flow)| flow).collect();
    let terminal: Vec<_> = terminal_rows.into_iter().map(|(_, flow)| flow).collect();
    let combined: Vec<_> = operating.iter().chain(&terminal).cloned().collect();
    let mut work_used = 0;
    let mut evaluate = |flows: &[DatedCash]| -> Result<DiscountOutcome, DcfError> {
        // Numerical zero on an explicit coordinate, never an invented receipt.
        let empty = [DatedCash {
            amount: zero.clone(),
            settlement_at: request.rate.valuation_at,
        }];
        let flows = if flows.is_empty() { &empty[..] } else { flows };
        let result = discount(
            flows,
            request.rate,
            bases,
            units,
            Some(rounding),
            work_limit - work_used,
        )?;
        work_used += result.record.work_used;
        Ok(result)
    };
    let total = evaluate(&combined)?;
    let operating = evaluate(&operating)?;
    let continuation = evaluate(&terminal)?;
    let bytes = bounded_encode(&obj([
        ("method", Value::str(method)),
        (
            "label",
            Value::str("conditional cash valuation; not an appraisal"),
        ),
        ("inputs", inputs.to_value()),
        ("input_data", input_value),
        ("coverage", coverage_value(&coverage)),
        ("evidence", class.to_value()),
        ("operating", outcome_value(&operating)),
        ("continuation", outcome_value(&continuation)),
        ("total", outcome_value(&total)),
        ("work_limit", work_limit.to_value()),
        ("work_used", work_used.to_value()),
    ]))?;
    let digest = Digest32::derive(result_domain, &bytes);
    Ok(DcfValuation {
        basis: basis.clone(),
        scale,
        coverage,
        evidence: class,
        operating,
        continuation,
        total,
        inputs,
        input_bytes,
        bytes,
        digest,
        work_used,
    })
}

fn limit_error() -> DcfError {
    invalid(
        refusal::code(242),
        "value.dcf.limits",
        "input exceeds the work, row or byte limit",
    )
}
fn check_draw(scenario: &mut Option<ScenarioDrawId>, draw: ScenarioDrawId) -> Result<(), DcfError> {
    if scenario.is_some_and(|previous| previous != draw) {
        return Err(invalid(
            refusal::code(123),
            "value.dcf.scenario",
            "alternative scenario draws cannot be added as cash; value each draw separately",
        ));
    }
    *scenario = Some(draw);
    Ok(())
}
fn check_amount(
    amount: &Money,
    zero: &Money,
    bases: &MoneyBasisBook,
    units: &FaUnitScales,
) -> Result<(), DcfError> {
    if amount.basis != zero.basis {
        return Err(invalid(
            refusal::code(117),
            "value.dcf.money",
            "cash/mark and rate bases differ",
        ));
    }
    zero.cmp_value(amount, bases, units)?;
    Ok(())
}
fn check_available(available: ForestTime, as_known_at: ForestTime) -> Result<(), DcfError> {
    if available > as_known_at {
        Err(invalid(
            refusal::code(108),
            "value.dcf.available_at",
            "source unavailable at knowledge time",
        ))
    } else {
        Ok(())
    }
}
fn consume_rights(
    rights: &[RightsBundleRef],
    expected: &BTreeSet<RightsBundleRef>,
    consumed: &mut BTreeSet<RightsBundleRef>,
) -> Result<(), DcfError> {
    if rights.is_empty() || rights.iter().any(|r| !expected.contains(r)) {
        return Err(invalid(
            refusal::code(218),
            "value.dcf.rights",
            "disposal/continuation needs nonempty scopes from the roster",
        ));
    }
    for right in rights {
        if !consumed.insert(*right) {
            return Err(DcfError::TerminalValueDoubleCounted { right: *right });
        }
    }
    Ok(())
}
fn bounded_encode(value: &Value) -> Result<Vec<u8>, DcfError> {
    let bytes = canonical::encode(value)?;
    if bytes.len() > MAX_DCF_BYTES {
        return Err(limit_error());
    }
    Ok(bytes)
}
fn decoded_rows(rows: &[(Vec<u8>, DatedCash)]) -> Result<Value, canonical::Error> {
    Ok(Value::Array(
        rows.iter()
            .map(|(b, _)| canonical::decode(b))
            .collect::<Result<_, _>>()?,
    ))
}
fn source_value(source: &ValueSource) -> Value {
    obj([
        ("reference", source.reference.digest.to_value()),
        ("class", source.class.to_value()),
    ])
}
fn carry_value(carry: CarryTreatment) -> Value {
    Value::str(match carry {
        CarryTreatment::Included => "Included",
        CarryTreatment::Excluded => "Excluded",
    })
}
fn sorted_rights(rights: &[RightsBundleRef]) -> Value {
    let mut rows = rights.to_vec();
    rows.sort_unstable();
    rows.to_value()
}
fn line_value(line: &CashLine) -> Value {
    let tag = match line.tag {
        CashTag::Realized { occurrence } => obj([("Realized", occurrence.to_value())]),
        CashTag::Scenario { draw } => obj([("Scenario", draw.to_value())]),
    };
    let purpose = match &line.purpose {
        CashPurpose::Operating => Value::str("Operating"),
        CashPurpose::Carry => Value::str("Carry"),
        CashPurpose::Disposal { rights } => obj([("Disposal", sorted_rights(rights))]),
    };
    obj([
        ("amount", line.cash.amount.to_value()),
        ("at", line.cash.settlement_at.to_value()),
        ("available_at", line.available_at.to_value()),
        ("source", source_value(&line.source)),
        ("tag", tag),
        ("purpose", purpose),
    ])
}
fn terminal_value(mark: &TerminalMark) -> Value {
    obj([
        ("rights", sorted_rights(&mark.rights)),
        ("at", mark.at.to_value()),
        ("amount", mark.amount.to_value()),
        ("continuation", mark.continuation.to_value()),
        ("draw", mark.draw.to_value()),
        ("carry", carry_value(mark.carry)),
        ("available_at", mark.available_at.to_value()),
        ("source", source_value(&mark.source)),
    ])
}
fn cash_basis_value(basis: &CashBasis) -> Value {
    let per = basis.per.as_ref().map_or(Value::Null, |per| {
        let q = per.quantity();
        let unit = q.unit_definition();
        obj([
            ("measurand", per.measurand().to_value()),
            ("quantity", q.value().to_value()),
            ("bases", q.bases().to_value()),
            (
                "unit_definition",
                obj([
                    ("id", unit.id.to_value()),
                    ("dimension", unit.dimension.to_value()),
                    ("si", unit.si.to_value()),
                    ("bases", unit.bases.to_value()),
                ]),
            ),
        ])
    });
    obj([("support", basis.support.to_value()), ("per", per)])
}
fn coverage_value(coverage: &ValueCoverage) -> Value {
    match coverage {
        ValueCoverage::DeclaredRightsCovered => Value::str("DeclaredRightsCovered"),
        ValueCoverage::PartialValue { unvalued_rights } => {
            obj([("PartialValue", unvalued_rights.to_value())])
        }
    }
}
fn outcome_value(outcome: &DiscountOutcome) -> Value {
    obj([
        ("amount", outcome.amount.to_value()),
        ("discount_proof", outcome.record.to_value()),
    ])
}
