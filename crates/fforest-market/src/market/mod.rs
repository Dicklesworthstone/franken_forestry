//! Exact, supplied market scenarios (§19.3, the numeric part of BD-200).
//!
//! A price retains its explicit support, physical denominator, complete unit
//! admission, money basis, and caller-selected world condition. These kernels
//! do not fit curves, admit quotes, or establish calibrated market responses.

pub mod basket;
pub mod clearing;
pub mod kpis;
pub mod process;
pub mod products;
pub mod products_toml;
pub mod response;
pub mod stress_library;
pub mod supply_filters;

pub use clearing::{
    ClearExport, ClearOutcome, ClearResult, CurveKnot, MAX_CURVE_KNOTS, PiecewiseCurve,
    RoundedClearOutcome, partial_eq, partial_eq_with_capacity,
};
pub use response::{
    ImpactElasticityFamily, ImpactPrice, ImpactResult, MAX_IMPACT_MEMBERS, OwnImpact, own_impact,
};

use fforest_core::{
    ids::{Digest32, SupportRef},
    money::{
        FaUnitRef, FaUnitScales, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId, MoneyError,
        MoneyRoundingRecord, Rounding, RoundingRule,
        wide::{WideError, WideFrac, WideInt, WorkBudget},
    },
    refusal::{self, Refusal, RefusalCode},
    units::{CardApplyError, ExactQty, MeasurandId, MeasuredQty, UnitRegistry},
};
use std::fmt;

/// Physical logging-system family shared by operations and scheduling (§17.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemKind {
    FellerBuncherSkidder,
    HarvesterForwarder,
    Cable,
    Tethered,
    InWoodsChipping,
}

/// Caller-admitted definitions. No embedded currency, quantity, or economic
/// default is substituted for one of these inputs.
#[derive(Clone, Copy, Debug)]
pub struct MarketContext<'a> {
    pub quantities: &'a UnitRegistry,
    pub money_bases: &'a MoneyBasisBook,
    pub currency_units: &'a FaUnitScales,
}

/// The supplied scenario's identity, not a forecast or a fitted-parameter id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorldConditionId(pub Digest32);

/// The only calibration state of a Layer-2 result. There is deliberately no
/// generic calibration parameter or constructor accepting a fitted state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotCalibrated;

/// Support and the exact amount for which a price is quoted (for example,
/// one green tonne). The quantity coordinate includes the method edition and
/// all admitted unit, log-rule, and merchandising definitions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriceBasis {
    support: SupportRef,
    per: MeasuredQty,
    // A common exact zero compares complete MeasuredQty admissions without
    // depending on the quantities' values. Checking only UnitRow would omit
    // the retained log-rule and merchandising rows.
    coordinate: MeasuredQty,
}

impl PriceBasis {
    pub fn new(
        support: SupportRef,
        per: ExactQty,
        measurand: MeasurandId,
        registry: &UnitRegistry,
        work_limit: u64,
    ) -> Result<Self, MarketError> {
        if per.mantissa <= 0 {
            return Err(MarketError::at(
                refusal::code(210),
                "market.price.per",
                "the explicit price denominator must be positive",
            ));
        }
        let mut work = WorkBudget::new(work_limit)?;
        let quantity = MeasuredQty::from_exact(per, measurand.clone(), registry, &mut work)?;
        let coordinate =
            MeasuredQty::from_fraction(WideFrac::integer(0), per.unit, measurand, registry)?;
        Ok(Self {
            support,
            per: quantity,
            coordinate,
        })
    }

    pub fn support(&self) -> SupportRef {
        self.support
    }
    pub fn per(&self) -> &MeasuredQty {
        &self.per
    }
    pub fn measurand(&self) -> &MeasurandId {
        self.per.measurand()
    }

    fn check_registry(&self, registry: &UnitRegistry) -> Result<(), MarketError> {
        let current = MeasuredQty::from_fraction(
            WideFrac::integer(0),
            self.per.unit(),
            self.measurand().clone(),
            registry,
        )?;
        if current != self.coordinate {
            return Err(MarketError::at(
                refusal::code(109),
                "market.quantity.definition",
                "the complete admitted quantity definition changed",
            ));
        }
        Ok(())
    }

    fn compatible(&self, other: &Self) -> Result<(), MarketError> {
        if self.support != other.support {
            return Err(MarketError::at(
                refusal::code(102),
                "market.support",
                "supply and demand must describe the same explicit support",
            ));
        }
        if self.measurand().kind != other.measurand().kind
            || self.measurand().bases != other.measurand().bases
        {
            return Err(MarketError::at(
                refusal::code(105),
                "market.quantity.bases",
                "quantity dimensions and complete measurement bases must agree",
            ));
        }
        if self.measurand().method != other.measurand().method {
            return Err(MarketError::at(
                refusal::code(113),
                "market.quantity.method",
                "different measurement editions require an explicit conversion",
            ));
        }
        if self.coordinate != other.coordinate {
            return Err(MarketError::at(
                refusal::code(109),
                "market.quantity.definition",
                "quantity coordinates or admitted rule definitions differ",
            ));
        }
        if self.per.fraction() != other.per.fraction() {
            return Err(MarketError::at(
                refusal::code(105),
                "market.price.per",
                "prices per different quantities require an explicit conversion",
            ));
        }
        Ok(())
    }

    fn quantity(
        &self,
        value: ExactQty,
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<MeasuredQty, MarketError> {
        if value.unit != self.per.unit() {
            return Err(MarketError::at(
                refusal::code(109),
                "market.quantity.unit",
                "quantities must use the admitted price denominator's coordinate",
            ));
        }
        Ok(MeasuredQty::from_exact(
            value,
            self.measurand().clone(),
            registry,
            work,
        )?)
    }

    fn fraction_quantity(
        &self,
        value: WideFrac,
        registry: &UnitRegistry,
    ) -> Result<MeasuredQty, MarketError> {
        self.check_registry(registry)?;
        Ok(MeasuredQty::from_fraction(
            value,
            self.per.unit(),
            self.measurand().clone(),
            registry,
        )?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MonetaryContext {
    unit: FaUnitRef,
    basis: MoneyBasisId,
    definition: MoneyBasis,
    scale: u8,
}

impl MonetaryContext {
    fn new(money: &Money, context: &MarketContext<'_>) -> Result<Self, MarketError> {
        // Money is an input DTO: even a zero must be admitted before use.
        money.cmp_value(money, context.money_bases, context.currency_units)?;
        Ok(Self {
            unit: money.unit.clone(),
            basis: money.basis,
            definition: context.money_bases.get(money.basis)?.clone(),
            scale: money.scale(context.currency_units)?,
        })
    }

    fn check_current(&self, context: &MarketContext<'_>) -> Result<(), MarketError> {
        if context.currency_units.scale(&self.unit)? != self.scale
            || context.money_bases.get(self.basis)? != &self.definition
        {
            return Err(MarketError::at(
                refusal::code(115),
                "market.money.definition",
                "the admitted accounting scale or economic basis changed",
            ));
        }
        Ok(())
    }

    fn compatible(&self, other: &Self) -> Result<(), MarketError> {
        if self.unit.code != other.unit.code {
            return Err(MarketError::at(
                refusal::code(116),
                "market.money.currency",
                "different currencies require an explicit FX conversion",
            ));
        }
        if self != other {
            return Err(MarketError::at(
                refusal::code(115),
                "market.money.basis",
                "prices require one accounting version, scale and economic basis",
            ));
        }
        Ok(())
    }

    fn major_units(&self, money: &Money, work: &mut WorkBudget) -> Result<WideFrac, MarketError> {
        Ok(WideFrac::new(
            WideInt::from_i128(money.mantissa),
            WideInt::from_u128(10).pow(u128::from(self.scale), work)?,
            work,
        )?)
    }
}

/// An exact price in major currency units per the retained PriceBasis. It is
/// always a supplied world condition; it is never an actionable offer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactPrice {
    condition: WorldConditionId,
    calibration: NotCalibrated,
    price_basis: PriceBasis,
    money: MonetaryContext,
    value: WideFrac,
}

impl ExactPrice {
    pub fn fraction(&self) -> &WideFrac {
        &self.value
    }
    pub fn price_basis(&self) -> &PriceBasis {
        &self.price_basis
    }
    pub fn world_condition(&self) -> WorldConditionId {
        self.condition
    }
    pub fn calibration(&self) -> &NotCalibrated {
        &self.calibration
    }
    pub fn unit(&self) -> &FaUnitRef {
        &self.money.unit
    }
    pub fn money_basis(&self) -> MoneyBasisId {
        self.money.basis
    }
    pub fn accounting_scale(&self) -> u8 {
        self.money.scale
    }

    /// One explicit HalfEven monetary export. The returned object keeps the
    /// exact scenario price and physical denominator beside the Money DTO.
    pub fn to_money(
        &self,
        rounding: &Rounding,
        context: &MarketContext<'_>,
        work_limit: u64,
    ) -> Result<PriceExport, MarketError> {
        let mut work = WorkBudget::new(work_limit)?;
        let (amount, record) = self.round_with(rounding, context, &mut work)?;
        Ok(PriceExport {
            unrounded: self.clone(),
            amount,
            record,
        })
    }

    fn round_with(
        &self,
        rounding: &Rounding,
        context: &MarketContext<'_>,
        work: &mut WorkBudget,
    ) -> Result<(Money, MoneyRoundingRecord), MarketError> {
        half_even(rounding, "market.price.rounding")?;
        self.price_basis.check_registry(context.quantities)?;
        self.money.check_current(context)?;
        Ok(Money::from_fraction(
            &self.value,
            self.money.unit.clone(),
            self.money.basis,
            Some(rounding),
            context.money_bases,
            context.currency_units,
            work,
        )?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriceExport {
    unrounded: ExactPrice,
    amount: Money,
    record: MoneyRoundingRecord,
}

impl PriceExport {
    pub fn unrounded(&self) -> &ExactPrice {
        &self.unrounded
    }
    /// Retain unrounded().price_basis(): this Money is per that denominator,
    /// not total cash authorized for settlement.
    pub fn amount(&self) -> &Money {
        &self.amount
    }
    pub fn rounding(&self) -> &MoneyRoundingRecord {
        &self.record
    }
}

fn half_even(rounding: &Rounding, field: &'static str) -> Result<(), MarketError> {
    if rounding.rule != RoundingRule::HalfEven || rounding.validate().is_err() {
        return Err(MarketError::at(
            refusal::code(121),
            field,
            "market exports require an explicit valid HalfEven policy",
        ));
    }
    Ok(())
}

/// Core failures remain typed, including physical arithmetic failures that do
/// not have a monetary refusal mapping. No failure returns a partial price.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarketError {
    Refused { refusal: Refusal, detail: String },
    Money(MoneyError),
    Quantity(CardApplyError),
    Arithmetic(WideError),
}

impl MarketError {
    fn at(code: RefusalCode, field: &str, detail: impl Into<String>) -> Self {
        Self::Refused {
            refusal: Refusal::at(code, field).expect("completed refusal and static locator"),
            detail: detail.into(),
        }
    }

    pub fn code(&self) -> Option<RefusalCode> {
        match self {
            Self::Refused { refusal, .. } => Some(refusal.code()),
            Self::Money(error) => Some(error.code()),
            Self::Quantity(error) => error.refusal().map(Refusal::code),
            Self::Arithmetic(error) => Some(error.code()),
        }
    }
}

impl From<MoneyError> for MarketError {
    fn from(value: MoneyError) -> Self {
        Self::Money(value)
    }
}
impl From<CardApplyError> for MarketError {
    fn from(value: CardApplyError) -> Self {
        Self::Quantity(value)
    }
}
impl From<WideError> for MarketError {
    fn from(value: WideError) -> Self {
        Self::Arithmetic(value)
    }
}
impl fmt::Display for MarketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused { refusal, detail } => write!(f, "{}: {detail}", refusal.code()),
            Self::Money(error) => error.fmt(f),
            Self::Quantity(error) => error.fmt(f),
            Self::Arithmetic(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for MarketError {}
