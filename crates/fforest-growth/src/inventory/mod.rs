//! Exact biological-capital roll-forward (ADR-GROW-08, BD-164).
//!
//! Every cell is a stand, five-year age class and product class. Complete
//! opening stocks and independently supplied closing stocks reconcile against
//! explicit growth, mortality, realized harvest, signed remeasurement and
//! paired reclassification. No residual is used as a plug.
//!
//! This is a pure evaluation of caller-admitted inputs, not ledger authority.
//! The caller owns source authentication, availability and the mapping from a
//! site's civil calendar to the explicit ForestTime boundaries. Audit exports
//! are local derived records, not the complete FMT-BELIEF-1 persisted schema.

pub mod assimilate;
mod audit;
pub mod belief;
pub mod contrast;
pub mod contrast_flip;
pub mod draws;
pub mod fia_pair;
pub mod measurements;
pub mod obs;
pub mod posterior;
pub mod production;
pub mod reconcile;
pub mod rollforward;
pub mod sbc;
pub mod score;
pub mod site;
pub mod skill;
mod transition;
pub mod voi;

pub use belief::{
    BeliefScope, BeliefSpec, CUSTOM_GROWTH_EVIDENCE, Evidence, EvidenceCut, EvidenceEntry,
    EvidenceLog, FamilyUpdate, ModelCandidateId, NullCellCounts, PairedBound, RealizationSet,
    RollForwardRecord, Score, SkillTest, UNIT_ACRE, UNIT_METRE, UNIT_SHORT_TON, fmt_belief,
    reject_projection_as_evidence,
};

pub use crate::state::PRODUCTS;
use crate::state::product_index;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{
    Digest32, EvidenceCutId, LandbaseId, RealizationSetId, SpecHash, StandId, WorldKind,
};
use fforest_core::money::wide::{WideError, WideFrac};
use fforest_core::refusal::{
    REF_107, REF_110, REF_111, REF_118, REF_214, REF_218, REF_711, Refusal, RefusalCode,
    RefusalError,
};
use fforest_core::time::{ForestTime, GrowthCalendar, TimeError, TimeInterval};
use fforest_core::units::{CardApplyError, MeasuredQty, ProductClass, QuantityKind, UnitRegistry};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;

pub use transition::advance_inventory;

/// Handle referencing a regenerable stand belief (`(EvidenceCut, SpecHash, RealizationSet)`;
/// §14.4, §15 `RegimeColumn` input, BD-150).
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct StandBeliefRef {
    pub stand: StandId,
    pub cut: EvidenceCutId,
    pub spec: SpecHash,
    pub set: RealizationSetId,
}

impl Canonical for StandBeliefRef {
    fn to_value(&self) -> Value {
        obj([
            ("cut", self.cut.to_value()),
            ("set", self.set.to_value()),
            ("spec", self.spec.to_value()),
            ("stand", self.stand.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["cut", "set", "spec", "stand"])?;
        Ok(Self {
            stand: StandId::from_value(value.get("stand").expect("required"))?,
            cut: EvidenceCutId::from_value(value.get("cut").expect("required"))?,
            spec: SpecHash::from_value(value.get("spec").expect("required"))?,
            set: RealizationSetId::from_value(value.get("set").expect("required"))?,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct AgeProductCell {
    pub stand: StandId,
    /// Class 0 is ages [0, 5), class 1 is [5, 10), and so on.
    pub age_class: u8,
    pub product: ProductClass,
}
impl AgeProductCell {
    pub fn new(
        stand: StandId,
        age_class: u8,
        product: ProductClass,
    ) -> Result<Self, InventoryError> {
        let result = Self {
            stand,
            age_class,
            product,
        };
        result.validate()?;
        Ok(result)
    }
    pub fn age_years(&self) -> (u16, u16) {
        let start = u16::from(self.age_class) * 5;
        (start, start + 5)
    }
    pub(crate) fn validate(&self) -> Result<(), InventoryError> {
        StandId::new(self.stand.as_str()).map_err(|_| InventoryError::InvalidStand)?;
        Ok(())
    }
}
impl Ord for AgeProductCell {
    fn cmp(&self, other: &Self) -> Ordering {
        (&self.stand, self.age_class, product_index(self.product)).cmp(&(
            &other.stand,
            other.age_class,
            product_index(other.product),
        ))
    }
}
impl PartialOrd for AgeProductCell {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// One explicit world and Landbase version; no cross-world pooling is implied.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InventoryContext {
    pub world: WorldKind,
    pub landbase: LandbaseId,
    pub calendar: GrowthCalendar,
}
impl InventoryContext {
    pub(crate) fn validate(&self) -> Result<(), InventoryError> {
        WorldKind::from_value(&self.world.to_value())?;
        GrowthCalendar::from_value(&self.calendar.to_value())?;
        Ok(())
    }
}

/// An explicit nonempty half-open instant interval in a named growth calendar.
/// Endpoints are not guessed from a year count or an assumed UTC site zone.
/// This does not assert that the span consists of complete growth years.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InventoryPeriod {
    calendar: GrowthCalendar,
    interval: TimeInterval,
}
impl InventoryPeriod {
    pub fn new(
        calendar: GrowthCalendar,
        start: ForestTime,
        end: ForestTime,
    ) -> Result<Self, InventoryError> {
        canonical::to_bytes(&calendar)?;
        Ok(Self {
            calendar,
            interval: TimeInterval::new(start, end)?,
        })
    }
    pub fn calendar(&self) -> &GrowthCalendar {
        &self.calendar
    }
    pub fn start(&self) -> ForestTime {
        self.interval.start()
    }
    pub fn end(&self) -> ForestTime {
        self.interval.end()
    }
    pub fn contains(&self, at: ForestTime) -> bool {
        self.interval.contains(at)
    }
}

/// Bounds are checked before graph construction or arithmetic. WorkBudget
/// separately bounds exact multiword operations; neither limit is a forecast.
#[derive(Clone, Copy, Debug)]
pub struct InventoryLimits {
    pub max_cells: usize,
    pub max_harvest_bookings: usize,
    pub max_reclassifications: usize,
}
impl Default for InventoryLimits {
    fn default() -> Self {
        Self {
            max_cells: 100_000,
            max_harvest_bookings: 1_000_000,
            max_reclassifications: 1_000_000,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InventoryStock {
    pub cell: AgeProductCell,
    pub quantity: MeasuredQty,
}

/// Immutable, complete roster of stocks at one explicit boundary. Include
/// zero-valued destination cells before an age/product reclassification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InventoryState {
    context: InventoryContext,
    at: ForestTime,
    stocks: BTreeMap<AgeProductCell, MeasuredQty>,
    digest: Digest32,
}
impl InventoryState {
    pub fn new(
        context: InventoryContext,
        at: ForestTime,
        stocks: &[InventoryStock],
        registry: &UnitRegistry,
        limits: InventoryLimits,
    ) -> Result<Self, InventoryError> {
        check_limit("cells", stocks.len(), limits.max_cells)?;
        context.validate()?;
        let mut ordered = BTreeMap::new();
        for stock in stocks {
            stock.cell.validate()?;
            validate_quantity(&stock.quantity, registry, false, "opening")?;
            if ordered
                .insert(stock.cell.clone(), stock.quantity.clone())
                .is_some()
            {
                return Err(InventoryError::DuplicateCell(stock.cell.clone()));
            }
        }
        Self::from_checked(context, at, ordered)
    }
    pub fn context(&self) -> &InventoryContext {
        &self.context
    }
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn stocks(&self) -> &BTreeMap<AgeProductCell, MeasuredQty> {
        &self.stocks
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn audit_bytes(&self) -> Result<Vec<u8>, InventoryError> {
        Ok(canonical::encode(&audit::state_value(self))?)
    }
    pub(crate) fn from_checked(
        context: InventoryContext,
        at: ForestTime,
        stocks: BTreeMap<AgeProductCell, MeasuredQty>,
    ) -> Result<Self, InventoryError> {
        let mut result = Self {
            context,
            at,
            stocks,
            digest: Digest32::default(),
        };
        result.digest =
            Digest32::derive("FFOREST-GROWTH-INVENTORY-STATE-1", &result.audit_bytes()?);
        Ok(result)
    }
}

/// A correction based on an explicit caller-supplied observation or model.
/// Its source reference is retained, not authenticated by this pure kernel.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Remeasurement {
    pub at: ForestTime,
    pub quantity: MeasuredQty,
    pub source: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CellChange {
    pub cell: AgeProductCell,
    pub growth: MeasuredQty,
    pub mortality: MeasuredQty,
    pub remeasurement: Option<Remeasurement>,
    /// Independently supplied; never synthesized from the flow sum.
    pub closing: MeasuredQty,
}

/// A realized cut, not planned yield. IDs identify booking records; source IDs
/// may be shared by allocations to several cells. Supersedes names a booking
/// ID, never a source ID. A zero-valued replacement explicitly cancels a cut.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestBooking {
    pub id: Digest32,
    pub cell: AgeProductCell,
    pub at: ForestTime,
    pub quantity: MeasuredQty,
    pub source: Digest32,
    pub supersedes: Option<Digest32>,
}

/// A single transfer creates both legs. Different units, methods or bases
/// require an explicit conversion before entering this inventory operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reclassification {
    pub id: Digest32,
    pub from: AgeProductCell,
    pub to: AgeProductCell,
    pub at: ForestTime,
    pub quantity: MeasuredQty,
    pub source: Digest32,
}

/// All records are explicitly in this context and interval. Harvest history
/// may extend outside the interval, but every supplied record is validated.
/// Corrections affecting an earlier opening require a caller-owned rebuild.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InventoryBatch {
    pub context: InventoryContext,
    pub period: InventoryPeriod,
    /// Exactly one change for every opening cell, including unchanged cells.
    pub cells: Vec<CellChange>,
    pub harvest: Vec<HarvestBooking>,
    pub reclassifications: Vec<Reclassification>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RollForward {
    pub cell: AgeProductCell,
    pub period: InventoryPeriod,
    pub opening: MeasuredQty,
    pub growth: MeasuredQty,
    pub mortality: MeasuredQty,
    pub harvest: MeasuredQty,
    pub remeasurement: MeasuredQty,
    pub reclass_in: MeasuredQty,
    pub reclass_out: MeasuredQty,
    pub closing: MeasuredQty,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GrowthToDrain {
    /// Growth divided by realized harvest. Mortality is reported separately.
    Ratio(WideFrac),
    /// The report still retains growth; no infinity or undefined float occurs.
    NoDrain,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DrainReport {
    pub cell: AgeProductCell,
    pub period: InventoryPeriod,
    pub opening: MeasuredQty,
    pub growth: MeasuredQty,
    pub mortality: MeasuredQty,
    pub harvest: MeasuredQty,
    /// Realized harvest only; it never includes mortality or planned yield.
    pub total_drain: MeasuredQty,
    pub closing: MeasuredQty,
    pub growth_to_drain: GrowthToDrain,
}

/// Returned only after all cells reconcile. Taking next_state cannot mutate
/// the original state; failed evaluation never returns a partially checked
/// state or partially successful reports.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InventoryTransition {
    context: InventoryContext,
    period: InventoryPeriod,
    opening_digest: Digest32,
    input_digest: Digest32,
    next_state: InventoryState,
    rows: Vec<RollForward>,
    drain: Vec<DrainReport>,
    live_harvest: Vec<HarvestBooking>,
    digest: Digest32,
}
impl InventoryTransition {
    pub fn context(&self) -> &InventoryContext {
        &self.context
    }
    pub fn period(&self) -> &InventoryPeriod {
        &self.period
    }
    pub fn opening_digest(&self) -> Digest32 {
        self.opening_digest
    }
    pub fn input_digest(&self) -> Digest32 {
        self.input_digest
    }
    pub fn next_state(&self) -> &InventoryState {
        &self.next_state
    }
    pub fn into_next_state(self) -> InventoryState {
        self.next_state
    }
    pub fn rows(&self) -> &[RollForward] {
        &self.rows
    }
    pub fn drain_by_age_product(&self) -> &[DrainReport] {
        &self.drain
    }
    pub fn live_harvest(&self) -> &[HarvestBooking] {
        &self.live_harvest
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn audit_bytes(&self) -> Result<Vec<u8>, InventoryError> {
        Ok(canonical::encode(&audit::transition_value(self))?)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InventoryError {
    Refused(Refusal),
    Balance {
        cell: AgeProductCell,
        refusal: Refusal,
    },
    InvalidStand,
    MissingCell(AgeProductCell),
    DuplicateCell(AgeProductCell),
    MissingChange(AgeProductCell),
    UnsupportedQuantity(QuantityKind),
    /// Binary engine values require the caller's explicit logged decimal
    /// quantization before admission to this exact accounting slice.
    UnquantizedBinary64 {
        field: &'static str,
    },
    NegativeQuantity {
        field: &'static str,
        refusal: Refusal,
    },
    QuantityContext {
        cell: AgeProductCell,
        field: &'static str,
    },
    RegistryDefinitionChanged,
    Limit {
        resource: &'static str,
        requested: usize,
        limit: usize,
    },
    Arithmetic(WideError),
    Quantity(CardApplyError),
    Time(TimeError),
    Canonical(canonical::Error),
    Configuration(RefusalError),
}
impl InventoryError {
    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Refused(refusal)
            | Self::Balance { refusal, .. }
            | Self::NegativeQuantity { refusal, .. } => Some(refusal),
            Self::Quantity(error) => error.refusal(),
            _ => None,
        }
    }

    /// Convert any inventory failure into a deterministic, catalogue-backed
    /// S0 [`Refusal`] with its exact spine exit code (never exit 1).
    pub fn to_refusal(&self) -> Refusal {
        if let Some(existing) = self.refusal() {
            return existing.clone();
        }
        match self {
            Self::Refused(r)
            | Self::Balance { refusal: r, .. }
            | Self::NegativeQuantity { refusal: r, .. } => r.clone(),
            Self::InvalidStand => {
                Refusal::at(REF_110, "growth.inventory.invalid_stand").expect("owned refusal")
            }
            Self::MissingCell(_) => {
                Refusal::at(REF_110, "growth.inventory.missing_cell").expect("owned refusal")
            }
            Self::DuplicateCell(_) => {
                Refusal::at(REF_110, "growth.inventory.duplicate_cell").expect("owned refusal")
            }
            Self::MissingChange(_) => {
                Refusal::at(REF_110, "growth.inventory.missing_change").expect("owned refusal")
            }
            Self::UnsupportedQuantity(_) => {
                Refusal::at(REF_107, "growth.inventory.unsupported_quantity")
                    .expect("owned refusal")
            }
            Self::UnquantizedBinary64 { .. } => {
                Refusal::at(REF_107, "growth.inventory.unquantized_binary64")
                    .expect("owned refusal")
            }
            Self::QuantityContext { .. } => {
                Refusal::at(REF_107, "growth.inventory.quantity_context").expect("owned refusal")
            }
            Self::RegistryDefinitionChanged => {
                Refusal::at(REF_214, "growth.inventory.registry_changed").expect("owned refusal")
            }
            Self::Limit { .. } => {
                Refusal::at(REF_111, "growth.inventory.limit").expect("owned refusal")
            }
            Self::Arithmetic(err) => err.refusal(),
            Self::Quantity(err) => match err {
                CardApplyError::Refused(r) => r.clone(),
                CardApplyError::Arithmetic(w) => w.refusal(),
                CardApplyError::Quantity(u) => {
                    Refusal::at(u.code().unwrap_or(REF_107), "growth.inventory.quantity")
                        .expect("owned refusal")
                }
            },
            Self::Time(_) => {
                Refusal::at(REF_118, "growth.inventory.time").expect("owned refusal")
            }
            Self::Canonical(_) => {
                Refusal::at(REF_218, "growth.inventory.canonical").expect("owned refusal")
            }
            Self::Configuration(_) => {
                Refusal::at(REF_218, "growth.inventory.configuration").expect("owned refusal")
            }
        }
    }
}
impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(error) => error.fmt(f),
            Self::Balance { cell, refusal } => write!(f, "{cell:?}: {refusal}"),
            Self::Arithmetic(error) => write!(f, "inventory arithmetic: {error:?}"),
            Self::Quantity(error) => error.fmt(f),
            Self::Time(error) => error.fmt(f),
            Self::Canonical(error) => error.fmt(f),
            Self::Configuration(error) => error.fmt(f),
            error => write!(f, "inventory input: {error:?}"),
        }
    }
}
impl std::error::Error for InventoryError {}
impl From<WideError> for InventoryError {
    fn from(value: WideError) -> Self {
        Self::Arithmetic(value)
    }
}
impl From<CardApplyError> for InventoryError {
    fn from(value: CardApplyError) -> Self {
        Self::Quantity(value)
    }
}
impl From<TimeError> for InventoryError {
    fn from(value: TimeError) -> Self {
        Self::Time(value)
    }
}
impl From<canonical::Error> for InventoryError {
    fn from(value: canonical::Error) -> Self {
        Self::Canonical(value)
    }
}
impl From<RefusalError> for InventoryError {
    fn from(value: RefusalError) -> Self {
        Self::Configuration(value)
    }
}

pub(crate) fn check_limit(
    resource: &'static str,
    requested: usize,
    limit: usize,
) -> Result<(), InventoryError> {
    if requested > limit {
        Err(InventoryError::Limit {
            resource,
            requested,
            limit,
        })
    } else {
        Ok(())
    }
}
pub(crate) fn refuse(code: RefusalCode, location: impl Into<String>) -> InventoryError {
    match Refusal::at(code, location) {
        Ok(value) => InventoryError::Refused(value),
        Err(error) => InventoryError::Configuration(error),
    }
}
pub(crate) fn booking_error(kind: &str, id: Digest32) -> InventoryError {
    refuse(REF_711, format!("growth.inventory.harvest.{kind}.{id}"))
}
pub(crate) fn validate_quantity(
    quantity: &MeasuredQty,
    registry: &UnitRegistry,
    signed: bool,
    field: &'static str,
) -> Result<(), InventoryError> {
    if quantity.has_binary64_origin() {
        return Err(InventoryError::UnquantizedBinary64 { field });
    }
    let kind = quantity.measurand().kind;
    // These kinds carry all their admission in UnitRow and MeasurandId.
    // Log-scale/nominal values require additional rule metadata and are
    // deliberately excluded, as are rates, density and per-area quantities.
    if !matches!(
        kind,
        QuantityKind::Mass | QuantityKind::Volume | QuantityKind::Carbon
    ) || !quantity
        .unit_definition()
        .si
        .is_some_and(|factor| factor.num() > 0)
    {
        return Err(InventoryError::UnsupportedQuantity(kind));
    }
    if registry.row(quantity.unit()) != Some(quantity.unit_definition()) {
        return Err(InventoryError::RegistryDefinitionChanged);
    }
    if !signed && quantity.fraction().is_negative() {
        return Err(InventoryError::NegativeQuantity {
            field,
            refusal: Refusal::at(
                REF_711,
                format!("growth.inventory.quantity.{field}.negative"),
            )?,
        });
    }
    Ok(())
}
pub(crate) fn check_context(
    reference: &MeasuredQty,
    quantity: &MeasuredQty,
    cell: &AgeProductCell,
    field: &'static str,
) -> Result<(), InventoryError> {
    if reference.measurand() != quantity.measurand()
        || reference.unit_definition() != quantity.unit_definition()
    {
        Err(InventoryError::QuantityContext {
            cell: cell.clone(),
            field,
        })
    } else {
        Ok(())
    }
}
pub(crate) fn quantity_like(
    reference: &MeasuredQty,
    value: WideFrac,
    registry: &UnitRegistry,
) -> Result<MeasuredQty, InventoryError> {
    Ok(MeasuredQty::from_fraction(
        value,
        reference.unit(),
        reference.measurand().clone(),
        registry,
    )?)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod refusal_adapter_tests {
    use super::*;
    use fforest_core::refusal::row;
    use fforest_core::units::UnitsError;

    #[test]
    fn every_inventory_error_variant_maps_to_owned_refusal() {
        let cell = AgeProductCell {
            stand: StandId::new("S-1").unwrap(),
            age_class: 1,
            product: ProductClass::Sawlog,
        };
        let r711 = Refusal::at(REF_711, "growth.inventory.test").unwrap();
        let cases = [
            InventoryError::Refused(r711.clone()),
            InventoryError::Balance {
                cell: cell.clone(),
                refusal: r711.clone(),
            },
            InventoryError::InvalidStand,
            InventoryError::MissingCell(cell.clone()),
            InventoryError::DuplicateCell(cell.clone()),
            InventoryError::MissingChange(cell.clone()),
            InventoryError::UnsupportedQuantity(QuantityKind::Length),
            InventoryError::UnquantizedBinary64 { field: "opening" },
            InventoryError::NegativeQuantity {
                field: "growth",
                refusal: r711.clone(),
            },
            InventoryError::QuantityContext {
                cell,
                field: "closing",
            },
            InventoryError::RegistryDefinitionChanged,
            InventoryError::Limit {
                resource: "cells",
                requested: 2,
                limit: 1,
            },
            InventoryError::Arithmetic(WideError::DivisionByZero),
            InventoryError::Quantity(CardApplyError::Refused(r711)),
            InventoryError::Quantity(CardApplyError::Arithmetic(WideError::DivisionByZero)),
            InventoryError::Quantity(CardApplyError::Quantity(UnitsError::UndeclaredUnitOrBasis)),
            InventoryError::Time(TimeError::EmptyInterval),
            InventoryError::Canonical(canonical::Error::new(0, "bad")),
            InventoryError::Configuration(RefusalError {
                field: "code".into(),
                message: "bad".into(),
            }),
        ];
        for err in cases {
            let refusal = err.to_refusal();
            let entry = row(refusal.code()).expect("catalogue row exists");
            assert_eq!(refusal.exit(), entry.exit);
            assert_ne!(refusal.exit().0, 1);
            assert!(!refusal.code().is_retired());
        }
    }
}
