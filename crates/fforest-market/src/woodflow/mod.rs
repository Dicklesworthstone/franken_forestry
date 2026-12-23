//! Exact supplied-input bucking, haul, allocation and timber-custody kernels.
//!
//! This is a numerical slice of BD-193, not a booking service. Prices, cost
//! evidence, product identity and applicability are supplied by the caller.
//! Graph reachability and a positive margin establish no access permission,
//! axle suitability, outlet acceptance, contract or dispatch capacity.

mod allocation;
mod allocation_custody;
pub mod bucking;
pub mod crew;
pub mod custody;
mod degrade;
mod delivery_invoicing;
mod fleet_allocation;
pub mod harvest_bucking;
mod harvest_custody;
mod haul;
pub mod logging;
pub mod mill_lot;
mod record;
pub mod sort_compliance;
mod truck;

pub use allocation::*;
pub use allocation_custody::*;
pub use bucking::*;
pub use custody::*;
pub use degrade::*;
pub use delivery_invoicing::*;
pub use fleet_allocation::*;
pub use harvest_custody::*;
pub use haul::{assess_routes, evaluate_haul};
pub use truck::{HaulCycleMinutes, PayloadRule, TruckCapacity, TruckSchedule, truck_capacity};

use fforest_core::{
    ids::{Digest32, EvidenceRef, MarketNodeId, UnitId},
    money::{
        FaUnitRef, FaUnitScales, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId, MoneyError,
        MoneyRoundingRecord, Rounding, RoundingRecord,
        wide::{WideError, WideFrac, WorkBudget},
    },
    refusal::{self, Refusal, RefusalCode},
    time::SeasonMask,
    units::{
        BoxPoint, CardApplyError, EvidenceClass, ExactValue, MeasurandId, MeasuredQty,
        QuantityKind, UnitsError, ValidityBox,
    },
};
use fforest_landbase::{DistanceBasis, RouteClaim, RouteGap, RouteProvenance};
use std::fmt;

/// A strictly positive denominator retaining its full unit and method identity.
/// Two different quantities of the same admitted unit may normalize to the
/// same price. A short ton, tonne, green basis or dry basis is never inferred.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HaulDenominator {
    measurand: MeasurandId,
    quantity: ExactValue,
}

impl HaulDenominator {
    pub fn new(measurand: MeasurandId, quantity: ExactValue) -> Result<Self, HaulError> {
        measurand.validate()?;
        if !matches!(
            measurand.kind,
            QuantityKind::Mass | QuantityKind::Volume | QuantityKind::Length
        ) {
            return Err(HaulError::new(
                107,
                "haul.denominator",
                "haul supports mass, physical volume and length denominators; log-scale and nominal lumber need their full admission context",
            ));
        }
        if quantity.value().mantissa <= 0 {
            return Err(HaulError::new(
                110,
                "haul.denominator",
                "denominator must be positive",
            ));
        }
        if !quantity
            .unit_definition()
            .si
            .is_some_and(|factor| factor.num() > 0)
        {
            return Err(HaulError::new(
                107,
                "haul.denominator.unit",
                "physical denominators require a positive admitted SI factor",
            ));
        }
        if measurand.kind != quantity.unit_definition().dimension
            || &measurand.bases != quantity.bases()
        {
            return Err(HaulError::new(
                107,
                "haul.denominator",
                "measurand and admitted quantity disagree",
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

/// Retained input declarations, not authenticated evidence or admitted Claims.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HaulEvidence {
    pub source: EvidenceRef,
    pub class: EvidenceClass,
}

/// A nonnegative money amount per an explicit quantity of wood. Every field,
/// including zero amounts, is checked when the calculation is admitted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuantityRate {
    pub amount: Money,
    pub per: HaulDenominator,
    pub evidence: HaulEvidence,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum HaulLegKind {
    Loaded,
    EmptyReturn,
    Backhaul,
    LoadDelay,
    Queue,
    Unload,
}

/// A missing distance denominator means a charge per quantity. A present one
/// means a charge per quantity AND that distance; kind does not choose units.
/// Backhaul is a credit, so its supplied nonnegative magnitude is subtracted.
/// Duplicate legs remain separate real charges, not silently deduplicated.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HaulLeg {
    pub kind: HaulLegKind,
    pub rate: QuantityRate,
    pub distance: Option<HaulDenominator>,
}

/// All inputs to one product/node/season calculation. `product` identifies the
/// caller's immutable specification; this kernel neither invents ProductSpec
/// nor verifies product qualification. Length denominators must use the exact
/// supplied distance method and the stated graph distance basis.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HaulScope {
    pub node: MarketNodeId,
    pub product: Digest32,
    pub season: SeasonMask,
    pub per: HaulDenominator,
    pub distance_method: MeasurandId,
    pub distance_basis: DistanceBasis,
    pub domain: ValidityBox,
    pub applicability: BoxPoint,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NetbackInputs {
    pub scope: HaulScope,
    pub mill: QuantityRate,
    pub stumpage: QuantityRate,
    pub logging: QuantityRate,
    pub handling: QuantityRate,
    /// Required margin is explicit, including a deliberately supplied zero.
    pub margin: QuantityRate,
    pub legs: Vec<HaulLeg>,
}

/// A money amount per the report's explicit quantity, not total posting cash.
/// Intermediate results remain exact major-currency fractions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExactHaulAmount {
    per: HaulDenominator,
    unit: FaUnitRef,
    basis: MoneyBasisId,
    basis_definition: MoneyBasis,
    scale: u8,
    value: WideFrac,
}

impl ExactHaulAmount {
    pub fn per(&self) -> &HaulDenominator {
        &self.per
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
    pub fn fraction(&self) -> &WideFrac {
        &self.value
    }

    /// Explicit export retains currency and economic basis. The returned Money
    /// is still per `self.per()`; no conversion to a total or ledger admission
    /// occurs. Keep that denominator alongside the monetary export.
    pub fn round(
        &self,
        rounding: &Rounding,
        bases: &MoneyBasisBook,
        currencies: &FaUnitScales,
        work_limit: u64,
    ) -> Result<(Money, MoneyRoundingRecord), HaulError> {
        if currencies.scale(&self.unit)? != self.scale
            || bases.get(self.basis)? != &self.basis_definition
        {
            return Err(HaulError::new(
                115,
                "haul.money.context",
                "immutable monetary context changed",
            ));
        }
        Ok(Money::from_fraction(
            &self.value,
            self.unit.clone(),
            self.basis,
            Some(rounding),
            bases,
            currencies,
            &mut WorkBudget::new(work_limit)?,
        )?)
    }

    fn with_value(&self, value: WideFrac) -> Self {
        Self {
            value,
            ..self.clone()
        }
    }
}

/// Each input leg normalized to the report's quantity denominator. Distance
/// rates are per metre; other rates are fixed. Credits carry a negative sign.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PricedHaulLeg {
    input: HaulLeg,
    per_metre: bool,
    signed_rate: WideFrac,
}

impl PricedHaulLeg {
    pub fn input(&self) -> &HaulLeg {
        &self.input
    }
    pub fn per_metre(&self) -> bool {
        self.per_metre
    }
    pub fn signed_rate(&self) -> &WideFrac {
        &self.signed_rate
    }
}

/// Immutable economics for precisely one supplied product/node/season scope.
/// Radius is exact in metres with a separate once-rounded millimetre display.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HaulEconomics {
    scope: HaulScope,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    before_distance: ExactHaulAmount,
    fixed_freight: WideFrac,
    per_metre: WideFrac,
    legs: Vec<PricedHaulLeg>,
    radius: Option<MeasuredQty>,
    radius_mm: Option<ExactValue>,
    radius_rounding: Option<RoundingRecord>,
    evidence: EvidenceClass,
    work_used: u64,
}

impl HaulEconomics {
    pub fn scope(&self) -> &HaulScope {
        &self.scope
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn before_distance(&self) -> &ExactHaulAmount {
        &self.before_distance
    }
    pub fn fixed_freight(&self) -> &WideFrac {
        &self.fixed_freight
    }
    /// Major currency per metre, per `scope().per`; not a stand total.
    pub fn freight_per_metre(&self) -> &WideFrac {
        &self.per_metre
    }
    pub fn legs(&self) -> &[PricedHaulLeg] {
        &self.legs
    }
    pub fn radius(&self) -> Option<&MeasuredQty> {
        self.radius.as_ref()
    }
    pub fn radius_mm(&self) -> Option<&ExactValue> {
        self.radius_mm.as_ref()
    }
    pub fn radius_rounding(&self) -> Option<&RoundingRecord> {
        self.radius_rounding.as_ref()
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

/// Economic classification at the bead's once-rounded millimetre threshold.
/// The exact remaining margin is also retained, including sub-mm roundoff.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EconomicReach {
    WithinRadius,
    BeyondRadius,
    NoPositiveMargin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteCost {
    freight: ExactHaulAmount,
    remaining: ExactHaulAmount,
    legs: Vec<ExactHaulAmount>,
    reach: EconomicReach,
    evidence: EvidenceClass,
}

impl RouteCost {
    pub fn freight(&self) -> &ExactHaulAmount {
        &self.freight
    }
    /// Mill less all supplied costs and the required margin, per quantity.
    pub fn remaining_margin(&self) -> &ExactHaulAmount {
        &self.remaining
    }
    /// Signed costs correspond to `HaulEconomics::legs()` in canonical order.
    pub fn legs(&self) -> &[ExactHaulAmount] {
        &self.legs
    }
    pub fn reach(&self) -> EconomicReach {
        self.reach
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum MonthlyHaul {
    Priced {
        month: u8,
        route: RouteClaim,
        provenance: RouteProvenance,
        cost: RouteCost,
    },
    Gap {
        month: u8,
        gap: RouteGap,
    },
    /// Outside the explicitly supplied unit/market rosters; not a known gap.
    OutsideRoster {
        month: u8,
    },
}

impl MonthlyHaul {
    pub fn month(&self) -> u8 {
        match self {
            Self::Priced { month, .. }
            | Self::Gap { month, .. }
            | Self::OutsideRoster { month } => *month,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EconomicAvailability {
    AllRequestedMonths,
    SomeRequestedMonths,
    None,
}

/// Read-only diagnostic joined to exact graph and compilation identities.
/// Each month retains its own path, distance, class mix and provenance.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteAssessment {
    unit: UnitId,
    node: MarketNodeId,
    product: Digest32,
    requested: SeasonMask,
    feasible: SeasonMask,
    network: Digest32,
    route_inputs: Digest32,
    economics: Digest32,
    radius: Option<MeasuredQty>,
    radius_mm: Option<ExactValue>,
    radius_rounding: Option<RoundingRecord>,
    months: Vec<MonthlyHaul>,
    work_used: u64,
}

impl RouteAssessment {
    pub fn unit(&self) -> UnitId {
        self.unit
    }
    pub fn node(&self) -> &MarketNodeId {
        &self.node
    }
    pub fn product(&self) -> Digest32 {
        self.product
    }
    pub fn requested(&self) -> SeasonMask {
        self.requested
    }
    pub fn feasible_months(&self) -> SeasonMask {
        self.feasible
    }
    pub fn network(&self) -> Digest32 {
        self.network
    }
    pub fn route_inputs(&self) -> Digest32 {
        self.route_inputs
    }
    pub fn economics(&self) -> Digest32 {
        self.economics
    }
    pub fn radius(&self) -> Option<&MeasuredQty> {
        self.radius.as_ref()
    }
    pub fn radius_mm(&self) -> Option<&ExactValue> {
        self.radius_mm.as_ref()
    }
    pub fn radius_rounding(&self) -> Option<&RoundingRecord> {
        self.radius_rounding.as_ref()
    }
    pub fn months(&self) -> &[MonthlyHaul] {
        &self.months
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
    pub fn availability(&self) -> EconomicAvailability {
        if self.feasible.0 == 0 {
            EconomicAvailability::None
        } else if self.feasible == self.requested {
            EconomicAvailability::AllRequestedMonths
        } else {
            EconomicAvailability::SomeRequestedMonths
        }
    }
}

/// Uses completed core refusals; route gaps are data, never construction errors.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HaulError {
    pub refusal: Refusal,
    pub detail: String,
}

impl HaulError {
    fn new(code: u16, field: &str, detail: impl Into<String>) -> Self {
        Self {
            refusal: Refusal::at(refusal::code(code), field).expect("completed core refusal"),
            detail: detail.into(),
        }
    }
    pub fn code(&self) -> RefusalCode {
        self.refusal.code()
    }
    /// Return the catalogue-backed S0 [`Refusal`] carried by this woodflow error.
    pub fn to_refusal(&self) -> Refusal {
        self.refusal.clone()
    }
}
impl fmt::Display for HaulError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code(), self.detail)
    }
}
impl std::error::Error for HaulError {}
impl From<MoneyError> for HaulError {
    fn from(e: MoneyError) -> Self {
        Self {
            refusal: e.refusal,
            detail: e.detail,
        }
    }
}
impl From<WideError> for HaulError {
    fn from(e: WideError) -> Self {
        Self::new(e.code().0, "haul.arithmetic", e.to_string())
    }
}
impl From<fforest_core::canonical::Error> for HaulError {
    fn from(e: fforest_core::canonical::Error) -> Self {
        Self::new(218, "haul.canonical", e.to_string())
    }
}
impl From<UnitsError> for HaulError {
    fn from(e: UnitsError) -> Self {
        Self::new(
            e.code().map_or(111, |c| c.0),
            "haul.quantity",
            e.to_string(),
        )
    }
}
impl From<CardApplyError> for HaulError {
    fn from(e: CardApplyError) -> Self {
        match e {
            CardApplyError::Refused(refusal) => Self {
                detail: refusal.to_string(),
                refusal,
            },
            CardApplyError::Arithmetic(e) => e.into(),
            CardApplyError::Quantity(e) => e.into(),
        }
    }
}

// Implementation bounds, not forestry assumptions or limits on lawful haul.
pub const MAX_HAUL_LEGS: usize = 256;
pub const MAX_HAUL_INPUT_BYTES: usize = 1_048_576;

#[cfg(test)]
mod refusal_adapter_tests {
    use super::*;

    #[test]
    fn haul_error_maps_to_owned_refusal() {
        let cases = [
            HaulError::new(107, "haul.denominator", "bad unit"),
            HaulError::new(110, "haul.denominator", "non-positive"),
            HaulError::new(115, "haul.money.context", "basis mismatch"),
            HaulError::from(WideError::DivisionByZero),
            HaulError::from(fforest_core::canonical::Error::new(0, "bad p8")),
            HaulError::from(UnitsError::UndeclaredUnitOrBasis),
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
