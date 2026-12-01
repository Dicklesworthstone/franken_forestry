//! Explicitly dated, shared fleet throughput for fixed-price allocation.
//!
//! This is a period capacity bound. A dated truck-day roster does not establish
//! that trucks and outlets are available on the same days, that one supplied
//! cycle fits every route, or that a load schedule passes physical replay.

use super::{
    AllocationReport, AllocationRequest, AllocationScope, HaulError, HaulEvidence, TruckCapacity,
    allocation::allocate_fixed_inner,
};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, RoundingSiteId},
    money::{
        FaUnitScales, MoneyBasisBook, Rounding, RoundingInput, RoundingRecord, RoundingRule,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    time::{CivilDate, ForestTime},
    units::{EvidenceClass, ExactValue, MeasuredQty, UnitRegistry},
};
use std::collections::BTreeSet;

pub const MAX_FLEET_ROWS: usize = 64;
pub const MAX_FLEET_OPERATING_DAYS: usize = 31;
const MAX_FLEET_INPUT_BYTES: usize = 2 * 1024 * 1024;

const OMITTED_CONSTRAINTS: &[&str] = &[
    "daily outlet and fleet availability overlap",
    "route-specific cycles and payload limits",
    "crew, loader, landing and gate constraints",
    "fleet commitments outside this supplied scenario",
    "load scheduling and independent physical replay",
];

/// An explicit assignment of an already calculated fleet capacity to civil
/// dates in this allocation's product/period scenario. Distinct fleet IDs are
/// the caller's assertion of distinct equipment. A fleet ID cannot own the
/// same date twice, even through different capacity calculations.
///
/// The complete `trafficable_days` count must be mapped: omitted dates are not
/// guessed from a month or season mask. The mapping has its own evidence and
/// known-at time. This is not a capacity booking or an external-calendar check.
#[derive(Clone, Debug)]
pub struct DatedFleetInput<'a> {
    pub fleet: Digest32,
    pub capacity: &'a TruckCapacity,
    pub operating_days: &'a [CivilDate],
    pub available_at: ForestTime,
    pub evidence: HaulEvidence,
}

/// Checked, immutable dated input retained by the allocation receipt.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FleetCapacityRow {
    fleet: Digest32,
    capacity: TruckCapacity,
    operating_days: Vec<CivilDate>,
    available_at: ForestTime,
    evidence: HaulEvidence,
}

impl FleetCapacityRow {
    pub fn fleet(&self) -> Digest32 {
        self.fleet
    }
    pub fn capacity(&self) -> &TruckCapacity {
        &self.capacity
    }
    pub fn operating_days(&self) -> &[CivilDate] {
        &self.operating_days
    }
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn evidence(&self) -> &HaulEvidence {
        &self.evidence
    }
}

/// One shared period bucket, debited across all units and outlets. Capacity is
/// floored once at the declared stock scale, never rounded above its physical
/// quantity. The exact discarded fraction remains visible.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FleetCapacityUse {
    rows: Vec<FleetCapacityRow>,
    input_bytes: Vec<u8>,
    raw_capacity: MeasuredQty,
    usable_capacity: ExactValue,
    rounding: Option<RoundingRecord>,
    quantization_remainder: MeasuredQty,
    allocated: ExactValue,
    remaining: ExactValue,
    evidence: EvidenceClass,
}

impl FleetCapacityUse {
    pub fn rows(&self) -> &[FleetCapacityRow] {
        &self.rows
    }
    pub fn raw_capacity(&self) -> &MeasuredQty {
        &self.raw_capacity
    }
    pub fn usable_capacity(&self) -> &ExactValue {
        &self.usable_capacity
    }
    pub fn rounding(&self) -> Option<&RoundingRecord> {
        self.rounding.as_ref()
    }
    pub fn quantization_remainder(&self) -> &MeasuredQty {
        &self.quantization_remainder
    }
    pub fn allocated(&self) -> &ExactValue {
        &self.allocated
    }
    pub fn remaining(&self) -> &ExactValue {
        &self.remaining
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn omitted_constraints(&self) -> &'static [&'static str] {
        OMITTED_CONSTRAINTS
    }

    pub(super) fn new(
        inputs: &[DatedFleetInput<'_>],
        scope: &AllocationScope,
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<Self, HaulError> {
        if inputs.len() > MAX_FLEET_ROWS
            || inputs
                .iter()
                .any(|input| input.operating_days.len() > MAX_FLEET_OPERATING_DAYS)
        {
            return Err(HaulError::new(
                242,
                "allocation.fleet.inputs",
                "dated fleet roster exceeds 64 rows or 31 dates per row",
            ));
        }
        let mut owned_days = BTreeSet::new();
        let mut total = WideFrac::integer(0);
        let mut class = EvidenceClass::Derived;
        let mut keyed = Vec::with_capacity(inputs.len());
        let mut encoded_size = 0usize;
        for input in inputs {
            let capacity = input.capacity;
            coordinate(capacity.total_capacity(), scope, registry)?;
            canonical::to_bytes(&input.evidence.class)?;
            if input.available_at > scope.as_of {
                return Err(HaulError::new(
                    108,
                    "allocation.fleet.available_at",
                    "the dated fleet evidence was not available as of the check",
                ));
            }
            if usize::try_from(capacity.schedule().trafficable_days).ok()
                != Some(input.operating_days.len())
            {
                return Err(HaulError::new(
                    210,
                    "allocation.fleet.operating_days",
                    "map every supplied trafficable day to exactly one civil date",
                ));
            }
            let mut days = input.operating_days.to_vec();
            days.sort();
            for day in &days {
                if *day < scope.period.start() || *day >= scope.period.end_exclusive() {
                    return Err(HaulError::new(
                        210,
                        "allocation.fleet.operating_days",
                        "every fleet operating date must lie within the allocation period",
                    ));
                }
                let month = 1_u16 << (day.month() - 1);
                if capacity.schedule().season.0 & month == 0
                    || capacity.payload_rule().season().0 & month == 0
                {
                    return Err(HaulError::new(
                        210,
                        "allocation.fleet.season",
                        "fleet dates must be covered by both the operating and payload seasons",
                    ));
                }
                if !owned_days.insert((input.fleet, *day)) {
                    return Err(HaulError::new(
                        218,
                        "allocation.fleet.ownership",
                        "a supplied fleet owns the same operating date more than once",
                    ));
                }
            }
            let capacity_bytes = capacity.p8_bytes()?;
            encoded_size = byte_budget(encoded_size, capacity_bytes.len())?;
            let value = obj([
                ("fleet", input.fleet.to_value()),
                ("capacity", canonical::decode(&capacity_bytes)?),
                (
                    "operating_days",
                    Value::Array(days.iter().map(|day| Value::str(day.to_string())).collect()),
                ),
                ("available_at", input.available_at.to_value()),
                ("source", input.evidence.source.digest.to_value()),
                ("evidence", input.evidence.class.to_value()),
            ]);
            let key = canonical::encode(&value)?;
            // Capacity bytes were counted before decoding. Add only this row's
            // wrapper; a repeated borrowed capacity still consumes its budget.
            encoded_size = byte_budget(encoded_size, key.len() - capacity_bytes.len())?;
            total = total.add(capacity.total_capacity().fraction(), work)?;
            class = evidence::meet(
                &class,
                &evidence::meet(capacity.evidence(), &input.evidence.class),
            );
            keyed.push((
                key,
                value,
                FleetCapacityRow {
                    fleet: input.fleet,
                    capacity: capacity.clone(),
                    operating_days: days,
                    available_at: input.available_at,
                    evidence: input.evidence.clone(),
                },
            ));
        }
        keyed.sort_by(|left, right| left.0.cmp(&right.0));
        let (values, rows): (Vec<_>, Vec<_>) = keyed
            .into_iter()
            .map(|(_, value, row)| (value, row))
            .unzip();
        let input_bytes = canonical::encode(&obj([
            ("method", Value::str("dated-fleet-period-throughput-v1")),
            ("rows", Value::Array(values)),
        ]))?;
        byte_budget(0, input_bytes.len())?;
        let raw_capacity = measured(total, scope, registry)?;
        let rounding_policy = Rounding {
            rule: RoundingRule::Floor,
            scale: scope.quantity_rounding.scale,
            site: RoundingSiteId::new("allocation.fleet.capacity.floor")
                .expect("fixed valid rounding site"),
        };
        let (usable_capacity, rounding) = raw_capacity.to_exact(
            scope.quantity_rounding.scale,
            Some(&rounding_policy),
            registry,
            work,
        )?;
        let usable = decimal(&usable_capacity, work)?;
        let quantization_remainder =
            measured(raw_capacity.fraction().sub(&usable, work)?, scope, registry)?;
        let allocated = measured(WideFrac::integer(0), scope, registry)?
            .to_exact(scope.quantity_rounding.scale, None, registry, work)?
            .0;
        Ok(Self {
            rows,
            input_bytes,
            raw_capacity,
            remaining: usable_capacity.clone(),
            usable_capacity,
            rounding,
            quantization_remainder,
            allocated,
            evidence: class,
        })
    }

    pub(super) fn check_admission(
        &self,
        scope: &AllocationScope,
        registry: &UnitRegistry,
    ) -> Result<(), HaulError> {
        coordinate(&self.raw_capacity, scope, registry)?;
        for row in &self.rows {
            coordinate(row.capacity.total_capacity(), scope, registry)?;
        }
        Ok(())
    }

    pub(super) fn record_usage(
        &mut self,
        allocated: &WideFrac,
        remaining: &WideFrac,
        scope: &AllocationScope,
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<(), HaulError> {
        if allocated.is_negative()
            || remaining.is_negative()
            || allocated.add(remaining, work)? != decimal(&self.usable_capacity, work)?
        {
            return Err(HaulError::new(
                101,
                "allocation.fleet.conservation",
                "allocated plus remaining must equal the single shared fleet capacity",
            ));
        }
        self.allocated = measured(allocated.clone(), scope, registry)?
            .to_exact(scope.quantity_rounding.scale, None, registry, work)?
            .0;
        self.remaining = measured(remaining.clone(), scope, registry)?
            .to_exact(scope.quantity_rounding.scale, None, registry, work)?
            .0;
        Ok(())
    }

    pub(super) fn input_value(&self) -> Result<Value, canonical::Error> {
        canonical::decode(&self.input_bytes)
    }

    pub(super) fn value(&self) -> Value {
        obj([
            ("method", Value::str("dated-fleet-period-throughput-v1")),
            ("scope", Value::str("shared period throughput bound")),
            (
                "omitted_constraints",
                Value::Array(
                    OMITTED_CONSTRAINTS
                        .iter()
                        .copied()
                        .map(Value::str)
                        .collect(),
                ),
            ),
            ("raw_capacity", measured_value(&self.raw_capacity)),
            ("usable_capacity", self.usable_capacity.value().to_value()),
            ("rounding", rounding_value(&self.rounding)),
            (
                "quantization_remainder",
                measured_value(&self.quantization_remainder),
            ),
            ("allocated", self.allocated.value().to_value()),
            ("remaining", self.remaining.value().to_value()),
            ("evidence", self.evidence.to_value()),
        ])
    }
}

/// Apply one shared finite fleet bound in addition to the allocator's outlet
/// buckets. Existing UnitId/netback priorities, stock conservation and custody
/// attribution remain unchanged. An explicitly empty fleet roster supplies
/// zero capacity; `allocate_fixed` without this argument remains unrestricted
/// by fleet. Every row is validated even when no route can take any stock.
pub fn allocate_fixed_with_fleet(
    request: &AllocationRequest<'_>,
    fleet: &[DatedFleetInput<'_>],
    registry: &UnitRegistry,
    bases: &MoneyBasisBook,
    currencies: &FaUnitScales,
    work_limit: u64,
) -> Result<AllocationReport, HaulError> {
    allocate_fixed_inner(
        request,
        Some(fleet),
        registry,
        bases,
        currencies,
        work_limit,
    )
}

fn coordinate(
    quantity: &MeasuredQty,
    scope: &AllocationScope,
    registry: &UnitRegistry,
) -> Result<(), HaulError> {
    if quantity.measurand() != scope.per.measurand()
        || quantity.unit_definition() != scope.per.quantity().unit_definition()
    {
        return Err(HaulError::new(
            107,
            "allocation.fleet.quantity",
            "fleet capacity must retain the allocation's complete unit, method and basis",
        ));
    }
    if registry.row(quantity.unit()) != Some(quantity.unit_definition()) {
        return Err(HaulError::new(
            109,
            "allocation.fleet.quantity",
            "the admitted fleet quantity definition changed",
        ));
    }
    if quantity.has_binary64_origin() || quantity.fraction().is_negative() {
        return Err(HaulError::new(
            121,
            "allocation.fleet.quantity",
            "fleet capacity requires an exact nonnegative admitted quantity",
        ));
    }
    Ok(())
}

fn measured(
    value: WideFrac,
    scope: &AllocationScope,
    registry: &UnitRegistry,
) -> Result<MeasuredQty, HaulError> {
    Ok(MeasuredQty::from_fraction(
        value,
        scope.per.quantity().value().unit,
        scope.per.measurand().clone(),
        registry,
    )?)
}

fn decimal(value: &ExactValue, work: &mut WorkBudget) -> Result<WideFrac, HaulError> {
    let value = value.value();
    Ok(WideFrac::new(
        WideInt::from_i128(value.mantissa),
        WideInt::from_u128(10).pow(u128::from(value.scale), work)?,
        work,
    )?)
}

fn byte_budget(used: usize, additional: usize) -> Result<usize, HaulError> {
    used.checked_add(additional)
        .filter(|size| *size <= MAX_FLEET_INPUT_BYTES)
        .ok_or_else(|| {
            HaulError::new(
                242,
                "allocation.fleet.inputs",
                "dated fleet inputs exceed their 2 MiB byte bound",
            )
        })
}

fn measured_value(quantity: &MeasuredQty) -> Value {
    let unit = quantity.unit_definition();
    obj([
        (
            "fraction",
            canonical::hex_bytes(&quantity.fraction().to_bytes()),
        ),
        ("measurand", quantity.measurand().to_value()),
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
}

fn rounding_value(rounding: &Option<RoundingRecord>) -> Value {
    rounding.as_ref().map_or(Value::Null, |record| {
        let input = match &record.input {
            RoundingInput::Fraction(bytes) => {
                canonical::variant("Fraction", canonical::hex_bytes(bytes))
            }
            RoundingInput::Exact(quantity) => canonical::variant("Exact", quantity.to_value()),
            RoundingInput::F64Bits(bits) => canonical::variant("F64Bits", bits.to_value()),
        };
        obj([
            ("site", record.site.to_value()),
            ("rule", (record.rule as u8).to_value()),
            ("scale", record.scale.to_value()),
            ("input", input),
            ("output", record.output.to_value()),
        ])
    })
}
