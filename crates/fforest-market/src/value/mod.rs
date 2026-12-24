//! Exact recurring-rotation cash identities (§15.1, §20.3, part of BD-202).
//!
//! Cash enters in admitted integer money units and years. Positive cash is
//! received by the owner; negative cash is paid. Every schedule explicitly
//! includes or excludes end-of-year annual carry. Results retain exact
//! fractions, input identities and caller-declared evidence, and are rounded
//! only when requested. This module does not predict yields or admit a
//! continuation policy for confirmation.

pub mod capture;
pub mod cards;
pub mod company;
pub mod company_review;
pub mod dcf;
pub mod physical_cash;
pub mod price_replay;
pub mod reconcile;
mod lev;
mod record;
pub mod stand_cash;
mod standing;
pub mod timing;

pub use standing::{StandingProjection, StandingRotation};
pub use timing::{
    BareContinuation, FiniteHarvestTiming, FiniteHarvestTimingRequest, FixedAgeChoice,
    OneStepTiming, OneStepTimingRequest, PriceTransition, TimingBasis, TimingCell,
    TimingDecision, TimingPriceState, TimingThreshold, TimingYear, finite_harvest_timing,
    one_step_timing,
};

pub use lev::{compare_rotations, land_expectation_value, terminal_cash_to_match};

use fforest_claim::{EvidenceClass, claim::evidence};
use fforest_core::{
    ids::{Digest32, EvidenceRef, SupportRef},
    money::{
        FaUnitRef, FaUnitScales, Money, MoneyBasisBook, MoneyBasisId, MoneyError,
        MoneyRoundingRecord, RateClaim, RateSource, Rounding,
        wide::{WideError, WideFrac, WorkBudget},
    },
    refusal::{self, Refusal, RefusalCode},
    units::{ExactValue, MeasurandId},
};
use std::fmt;

/// One recurring cash leg, in integer annual periods from establishment.
/// Legs at year zero recur at the beginning of every rotation; legs at the
/// rotation's end recur at every harvest. Duplicate rows remain separate cash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RotationCash {
    pub year: u16,
    pub amount: Money,
}

/// Mandatory carry choice. The included amount is a nonnegative cost paid at
/// every year end, forever. It must not also be included in `cash`.
/// There is deliberately no `Default` or implicit missing-carry case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Carry {
    Included { annual: Money },
    Excluded,
}

/// Require an explicit `--carry included|excluded` choice on a LEV request (`§15.6`, `§20.11`,
/// `ADR-REG-06`, `BD-185`). Refuses `FFOREST-REF-147` (`CarryUnstated`, exit 2) when absent.
pub fn require_carry_stated(carry: Option<Carry>) -> Result<Carry, Refusal> {
    carry.ok_or_else(|| {
        Refusal::at(refusal::REF_147, "value.lev.carry_unstated").expect("registered REF_147")
    })
}

/// Repeating cash schedule. All legs and carry have the same admitted currency
/// version and economic basis as the annual discount rate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RotationSchedule {
    pub years: u16,
    pub cash: Vec<RotationCash>,
    pub carry: Carry,
}

/// A positive admitted quantity of an edition-aware measurand. Both the
/// numeric denominator (for example 1 acre or 1000 board feet) and its immutable
/// unit definition are retained, so unlike units cannot silently compare.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashDenominator {
    measurand: MeasurandId,
    quantity: ExactValue,
}
impl CashDenominator {
    pub fn new(measurand: MeasurandId, quantity: ExactValue) -> Result<Self, ValuationError> {
        measurand.validate()?;
        if quantity.value().mantissa <= 0 {
            return Err(ValuationError::new(
                refusal::code(110),
                "value.denominator",
                "cash denominator must be positive",
            ));
        }
        if measurand.kind != quantity.unit_definition().dimension
            || &measurand.bases != quantity.bases()
        {
            return Err(ValuationError::new(
                refusal::code(107),
                "value.denominator",
                "cash denominator kind and bases differ from its admitted measurand",
            ));
        }
        Ok(Self {
            measurand,
            quantity,
        })
    }
    pub fn measurand(&self) -> &MeasurandId {
        &self.measurand
    }
    pub fn quantity(&self) -> &ExactValue {
        &self.quantity
    }
}

/// Explicit spatial/support and denominator identity. None means total cash
/// on the support; Some means cash per the admitted denominator. No spatial
/// aggregation or total/per-area conversion is inferred.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashBasis {
    pub support: SupportRef,
    pub per: Option<CashDenominator>,
}

/// Caller-owned provenance for all cash/rotation/carry assumptions and the
/// discount rate. These references are retained, not authenticated here; the
/// future claim admission layer must check their source bytes and authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValuationEvidence {
    pub cash_basis: CashBasis,
    pub cash: EvidenceRef,
    pub cash_class: EvidenceClass,
    pub rate: EvidenceRef,
    pub rate_class: EvidenceClass,
}
impl ValuationEvidence {
    fn derived_class(&self, rate: &RateClaim) -> EvidenceClass {
        let class = evidence::meet(
            &evidence::meet(&EvidenceClass::Derived, &self.cash_class),
            &self.rate_class,
        );
        if rate.source == RateSource::Assumed {
            evidence::meet(&class, &EvidenceClass::Assumed)
        } else {
            class
        }
    }
}

/// Exact major-currency value. Private fields prevent substituting another
/// unit or scale after the numerical result has been checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactCashValue {
    cash_basis: CashBasis,
    unit: FaUnitRef,
    basis: MoneyBasisId,
    scale: u8,
    value: WideFrac,
}
impl ExactCashValue {
    pub fn cash_basis(&self) -> &CashBasis {
        &self.cash_basis
    }
    pub fn fraction(&self) -> &WideFrac {
        &self.value
    }
    pub fn unit(&self) -> &FaUnitRef {
        &self.unit
    }
    pub fn basis(&self) -> MoneyBasisId {
        self.basis
    }
    pub fn scale(&self) -> u8 {
        self.scale
    }

    /// Explicit monetary export with the S0 rounding record, including the
    /// exact fraction. No intermediate leg was rounded. The returned Money
    /// retains currency/economic basis but not this value's support or cash
    /// denominator: a per-denominator export remains a cash density, not total
    /// cash authorized for posting. Preserve cash_basis and explicitly convert
    /// or aggregate that density before a caller's ledger admission.
    pub fn round(
        &self,
        rounding: &Rounding,
        bases: &MoneyBasisBook,
        units: &FaUnitScales,
        work_limit: u64,
    ) -> Result<(Money, MoneyRoundingRecord), ValuationError> {
        if units.scale(&self.unit)? != self.scale {
            return Err(ValuationError::new(
                refusal::code(115),
                "value.unit.scale",
                "the admitted immutable accounting-unit scale changed",
            ));
        }
        Ok(Money::from_fraction(
            &self.value,
            self.unit.clone(),
            self.basis,
            Some(rounding),
            bases,
            units,
            &mut WorkBudget::new(work_limit)?,
        )?)
    }

    fn compatible(&self, other: &Self) -> Result<(), ValuationError> {
        if self.cash_basis != other.cash_basis {
            return Err(ValuationError::new(
                refusal::code(102),
                "value.support",
                "cash support or total/per-denominator basis differs; an explicit conversion is required",
            ));
        }
        if self.unit.code != other.unit.code {
            return Err(ValuationError::new(
                refusal::code(116),
                "value.unit",
                "cross-currency comparison needs an explicit FX conversion",
            ));
        }
        if self.unit != other.unit || self.basis != other.basis || self.scale != other.scale {
            return Err(ValuationError::new(
                refusal::code(115),
                "value.basis",
                "value comparison requires one accounting-unit version, scale and economic basis",
            ));
        }
        Ok(())
    }
}

/// An exact recurring-cash identity, not an appraisal or a growth forecast.
/// The encoded inputs include every cash row, explicit carry, rate, admitted
/// scale and provenance. `p8_bytes` records the computed result alongside them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevValue {
    inputs: Digest32,
    input_bytes: Vec<u8>,
    years: u16,
    rate: RateClaim,
    carry: Carry,
    evidence: EvidenceClass,
    cash_by_year: std::collections::BTreeMap<u16, fforest_core::money::wide::WideInt>,
    terminal_cash: WideFrac,
    cycle_denominator: WideFrac,
    capitalized_carry: WideFrac,
    value: ExactCashValue,
    work_limit: u64,
    work_used: u64,
}
impl LevValue {
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn years(&self) -> u16 {
        self.years
    }
    pub fn rate(&self) -> &RateClaim {
        &self.rate
    }
    pub fn carry(&self) -> &Carry {
        &self.carry
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn value(&self) -> &ExactCashValue {
        &self.value
    }
    /// Future value at harvest of one cycle's cash, excluding annual carry.
    pub fn terminal_cash(&self) -> &WideFrac {
        &self.terminal_cash
    }
    pub fn capitalized_carry(&self) -> &WideFrac {
        &self.capitalized_carry
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
    fn compatible(&self, other: &Self) -> Result<(), ValuationError> {
        self.value.compatible(&other.value)?;
        if self.rate != other.rate {
            return Err(ValuationError::new(
                refusal::code(117),
                "value.rate",
                "rotation comparison requires the same annual rate, valuation date, day count and source",
            ));
        }
        Ok(())
    }
}

/// Indices of every exactly tied optimum in the supplied list. A one-cent
/// display tie never erases a genuine difference in underlying rational value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RotationComparison {
    pub best: Vec<usize>,
    pub work_used: u64,
}

/// Signed cash to add at the candidate's terminal year on every rotation to
/// match the target's LEV. If the candidate omits terminal harvest proceeds,
/// this is their full break-even amount; otherwise it is the required change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalCash {
    candidate: Digest32,
    target: Digest32,
    years: u16,
    evidence: EvidenceClass,
    amount: ExactCashValue,
    work_limit: u64,
    work_used: u64,
}
impl TerminalCash {
    pub fn amount(&self) -> &ExactCashValue {
        &self.amount
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn years(&self) -> u16 {
        self.years
    }
    pub fn candidate(&self) -> Digest32 {
        self.candidate
    }
    pub fn target(&self) -> Digest32 {
        self.target
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValuationError {
    pub refusal: Refusal,
    pub detail: String,
}
impl ValuationError {
    fn new(code: RefusalCode, field: &str, detail: impl Into<String>) -> Self {
        Self {
            refusal: Refusal::at(code, field).expect("completed refusal and static locator"),
            detail: detail.into(),
        }
    }
    pub fn code(&self) -> RefusalCode {
        self.refusal.code()
    }
    /// Return the catalogue-backed S0 [`Refusal`] carried by this valuation error.
    pub fn to_refusal(&self) -> Refusal {
        self.refusal.clone()
    }
}
impl From<MoneyError> for ValuationError {
    fn from(error: MoneyError) -> Self {
        Self {
            refusal: error.refusal,
            detail: error.detail,
        }
    }
}
impl From<WideError> for ValuationError {
    fn from(error: WideError) -> Self {
        Self {
            refusal: error.refusal(),
            detail: error.to_string(),
        }
    }
}
impl From<fforest_core::canonical::Error> for ValuationError {
    fn from(error: fforest_core::canonical::Error) -> Self {
        Self::new(refusal::code(218), "value.inputs", error.to_string())
    }
}
impl fmt::Display for ValuationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code(), self.detail)
    }
}
impl std::error::Error for ValuationError {}

#[cfg(test)]
mod refusal_adapter_tests {
    use super::*;

    #[test]
    fn valuation_error_maps_to_owned_refusal() {
        let cases = [
            ValuationError::new(refusal::code(107), "value.denominator", "bad unit"),
            ValuationError::new(refusal::code(110), "value.denominator", "non-positive"),
            ValuationError::new(refusal::code(117), "value.rate", "rate mismatch"),
            ValuationError::from(WideError::DivisionByZero),
            ValuationError::from(fforest_core::canonical::Error::new(0, "bad p8")),
        ];
        for err in cases {
            let refusal = err.to_refusal();
            let entry = refusal::row(refusal.code()).expect("catalogue row exists");
            assert_eq!(refusal.exit(), entry.exit);
            assert_ne!(refusal.exit().0, 1);
            assert!(!refusal.code().is_retired());
        }
    }
}
