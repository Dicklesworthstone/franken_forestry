//! Exact whole-trip throughput from an explicitly supplied payload rule.
//!
//! The caller supplies trafficable days and every cycle component. No duration
//! comes from a road distance, no legal payload is assumed, and this numerical
//! capacity does not authorize dispatch or promise outlet/crew availability.

use super::{HaulError, HaulEvidence};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::Digest32,
    money::wide::{WideFrac, WideInt, WorkBudget},
    time::SeasonMask,
    units::{
        EvidenceClass, ExactValue, MeasurandId, MeasuredQty, QuantityKind, Ratio, UnitRegistry,
    },
};
use std::cmp::Ordering;

/// A caller-supplied jurisdiction/season rule, not a built-in statement of law.
/// Its exact positive payload retains mass basis, method and unit definition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PayloadRule {
    jurisdiction: String,
    season: SeasonMask,
    payload: ExactValue,
    measurand: MeasurandId,
    evidence: HaulEvidence,
}

impl PayloadRule {
    pub fn new(
        jurisdiction: String,
        season: SeasonMask,
        payload: ExactValue,
        measurand: MeasurandId,
        evidence: HaulEvidence,
    ) -> Result<Self, HaulError> {
        if jurisdiction.is_empty()
            || jurisdiction.len() > 128
            || jurisdiction.trim() != jurisdiction
            || jurisdiction.chars().any(char::is_control)
        {
            return Err(HaulError::new(
                110,
                "haul.payload.jurisdiction",
                "supply an explicit jurisdiction label of 1..=128 bytes",
            ));
        }
        valid_season(season, "haul.payload.season")?;
        measurand.validate()?;
        canonical::to_bytes(&evidence.class)?;
        if measurand.kind != QuantityKind::Mass
            || payload.unit_definition().dimension != QuantityKind::Mass
            || &measurand.bases != payload.bases()
            || !payload
                .unit_definition()
                .si
                .is_some_and(|factor| factor.num() > 0)
        {
            return Err(HaulError::new(
                107,
                "haul.payload.quantity",
                "payload requires a fully admitted physical mass and matching measurement basis",
            ));
        }
        if payload.value().mantissa <= 0 {
            return Err(HaulError::new(
                110,
                "haul.payload.quantity",
                "payload must be strictly positive",
            ));
        }
        Ok(Self {
            jurisdiction,
            season,
            payload,
            measurand,
            evidence,
        })
    }

    pub fn jurisdiction(&self) -> &str {
        &self.jurisdiction
    }
    pub fn season(&self) -> SeasonMask {
        self.season
    }
    pub fn payload(&self) -> &ExactValue {
        &self.payload
    }
    pub fn measurand(&self) -> &MeasurandId {
        &self.measurand
    }
    pub fn evidence(&self) -> &HaulEvidence {
        &self.evidence
    }

    pub fn digest(&self) -> Result<Digest32, canonical::Error> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/payload-rule-v1",
            &canonical::encode(&self.value())?,
        ))
    }

    fn value(&self) -> Value {
        let unit = self.payload.unit_definition();
        obj([
            ("jurisdiction", Value::str(&self.jurisdiction)),
            ("season", self.season.0.to_value()),
            ("payload", self.payload.value().to_value()),
            ("measurand", self.measurand.to_value()),
            (
                "unit_definition",
                obj([
                    ("id", unit.id.to_value()),
                    ("dimension", unit.dimension.to_value()),
                    ("si", unit.si.to_value()),
                    ("bases", unit.bases.to_value()),
                ]),
            ),
            ("source", self.evidence.source.digest.to_value()),
            ("evidence", self.evidence.class.to_value()),
        ])
    }
}

/// Minutes per complete truck turn. Driving includes all supplied travel legs;
/// the mill and woods components include their corresponding service time.
/// Every component is explicit; zero is allowed, omission is not.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HaulCycleMinutes {
    pub drive: Ratio,
    pub mill_queue: Ratio,
    pub woods_load: Ratio,
}

/// A caller-declared operating window. `trafficable_days` is an admitted input,
/// not a weather forecast or a count inferred from the season mask. An empty
/// fleet or zero operating days is allowed and produces exact zero throughput.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TruckSchedule {
    pub trucks: u32,
    pub working_hours_per_day: Ratio,
    pub trafficable_days: u32,
    pub season: SeasonMask,
    pub cycle: HaulCycleMinutes,
    /// One retained source/class declaration for the complete operating input.
    pub evidence: HaulEvidence,
}

impl TruckSchedule {
    fn value(&self) -> Value {
        obj([
            ("trucks", self.trucks.to_value()),
            (
                "working_hours_per_day",
                self.working_hours_per_day.to_value(),
            ),
            ("trafficable_days", self.trafficable_days.to_value()),
            ("season", self.season.0.to_value()),
            ("drive_minutes", self.cycle.drive.to_value()),
            ("mill_queue_minutes", self.cycle.mill_queue.to_value()),
            ("woods_load_minutes", self.cycle.woods_load.to_value()),
            ("source", self.evidence.source.digest.to_value()),
            ("evidence", self.evidence.class.to_value()),
        ])
    }
}

/// Immutable throughput and exact unused time; partial trips never carry wood.
/// Both quantity outputs retain the payload's full measurement identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TruckCapacity {
    payload_rule: PayloadRule,
    schedule: TruckSchedule,
    cycle_minutes: WideFrac,
    unused_minutes_per_truck_day: WideFrac,
    trips_per_truck_day: WideInt,
    fleet_trips_per_day: WideInt,
    total_trips: WideInt,
    daily_capacity: MeasuredQty,
    total_capacity: MeasuredQty,
    evidence: EvidenceClass,
    work_used: u64,
}

impl TruckCapacity {
    pub fn payload_rule(&self) -> &PayloadRule {
        &self.payload_rule
    }
    pub fn schedule(&self) -> &TruckSchedule {
        &self.schedule
    }
    pub fn cycle_minutes(&self) -> &WideFrac {
        &self.cycle_minutes
    }
    pub fn unused_minutes_per_truck_day(&self) -> &WideFrac {
        &self.unused_minutes_per_truck_day
    }
    pub fn trips_per_truck_day(&self) -> &WideInt {
        &self.trips_per_truck_day
    }
    pub fn fleet_trips_per_day(&self) -> &WideInt {
        &self.fleet_trips_per_day
    }
    pub fn total_trips(&self) -> &WideInt {
        &self.total_trips
    }
    pub fn daily_capacity(&self) -> &MeasuredQty {
        &self.daily_capacity
    }
    pub fn total_capacity(&self) -> &MeasuredQty {
        &self.total_capacity
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::encode(&obj([
            ("version", 1_u8.to_value()),
            ("method", Value::str("whole-trip-truck-capacity-v1")),
            (
                "label",
                Value::str("supplied capacity inputs; no dispatch authority"),
            ),
            ("payload_rule", self.payload_rule.value()),
            ("schedule", self.schedule.value()),
            (
                "cycle_minutes",
                canonical::hex_bytes(&self.cycle_minutes.to_bytes()),
            ),
            (
                "unused_minutes_per_truck_day",
                canonical::hex_bytes(&self.unused_minutes_per_truck_day.to_bytes()),
            ),
            (
                "trips_per_truck_day",
                canonical::hex_bytes(&self.trips_per_truck_day.to_bytes()),
            ),
            (
                "fleet_trips_per_day",
                canonical::hex_bytes(&self.fleet_trips_per_day.to_bytes()),
            ),
            (
                "total_trips",
                canonical::hex_bytes(&self.total_trips.to_bytes()),
            ),
            (
                "daily_capacity",
                canonical::hex_bytes(&self.daily_capacity.fraction().to_bytes()),
            ),
            (
                "total_capacity",
                canonical::hex_bytes(&self.total_capacity.fraction().to_bytes()),
            ),
            ("evidence", self.evidence.to_value()),
        ]))
    }

    pub fn digest(&self) -> Result<Digest32, canonical::Error> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/truck-capacity-v1",
            &self.p8_bytes()?,
        ))
    }
}

/// Floor completed trips per truck per day, then multiply by the explicit fleet,
/// payload and day count. Rounding never combines partial trips across trucks
/// or days. All input contexts are checked even when fleet/day counts are zero.
pub fn truck_capacity(
    payload_rule: &PayloadRule,
    schedule: &TruckSchedule,
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<TruckCapacity, HaulError> {
    valid_season(schedule.season, "haul.trucks.season")?;
    canonical::to_bytes(&schedule.evidence.class)?;
    if schedule.season.0 & !payload_rule.season.0 != 0 {
        return Err(HaulError::new(
            210,
            "haul.payload.season",
            "the supplied payload rule does not cover every requested month",
        ));
    }
    let quantity = payload_rule.payload.value();
    if registry.row(quantity.unit) != Some(payload_rule.payload.unit_definition()) {
        return Err(HaulError::new(
            109,
            "haul.payload.unit",
            "the admitted payload unit definition changed",
        ));
    }
    let mut work = WorkBudget::new(work_limit)?;
    let payload = MeasuredQty::from_exact(
        quantity,
        payload_rule.measurand.clone(),
        registry,
        &mut work,
    )?;
    let hours = WideFrac::from_ratio(schedule.working_hours_per_day);
    if hours.is_negative() || hours.cmp(&WideFrac::integer(24), &mut work)? == Ordering::Greater {
        return Err(HaulError::new(
            110,
            "haul.trucks.working_hours",
            "working hours per day must be between zero and 24",
        ));
    }
    let mut cycle = WideFrac::integer(0);
    for (component, value) in [
        ("haul.trucks.drive", schedule.cycle.drive),
        ("haul.trucks.mill_queue", schedule.cycle.mill_queue),
        ("haul.trucks.woods_load", schedule.cycle.woods_load),
    ] {
        let value = WideFrac::from_ratio(value);
        if value.is_negative() {
            return Err(HaulError::new(
                110,
                component,
                "cycle minutes cannot be negative",
            ));
        }
        cycle = cycle.add(&value, &mut work)?;
    }
    if cycle.is_zero() {
        return Err(HaulError::new(
            110,
            "haul.trucks.cycle",
            "a complete cycle must take positive time",
        ));
    }
    let available = hours.mul(&WideFrac::integer(60), &mut work)?;
    let fractional_trips = available.div(&cycle, &mut work)?;
    let (trips, _) = fractional_trips
        .numerator()
        .div_rem(fractional_trips.denominator(), &mut work)?;
    let trips_fraction = WideFrac::new(trips.clone(), WideInt::from_u128(1), &mut work)?;
    let unused = available.sub(&trips_fraction.mul(&cycle, &mut work)?, &mut work)?;
    let fleet = trips.mul(&WideInt::from_u128(u128::from(schedule.trucks)), &mut work)?;
    let total = fleet.mul(
        &WideInt::from_u128(u128::from(schedule.trafficable_days)),
        &mut work,
    )?;
    let daily_quantity = payload.fraction().mul(
        &WideFrac::new(fleet.clone(), WideInt::from_u128(1), &mut work)?,
        &mut work,
    )?;
    let total_quantity = payload.fraction().mul(
        &WideFrac::new(total.clone(), WideInt::from_u128(1), &mut work)?,
        &mut work,
    )?;
    let daily_capacity = MeasuredQty::from_fraction(
        daily_quantity,
        quantity.unit,
        payload_rule.measurand.clone(),
        registry,
    )?;
    let total_capacity = MeasuredQty::from_fraction(
        total_quantity,
        quantity.unit,
        payload_rule.measurand.clone(),
        registry,
    )?;
    Ok(TruckCapacity {
        payload_rule: payload_rule.clone(),
        schedule: schedule.clone(),
        cycle_minutes: cycle,
        unused_minutes_per_truck_day: unused,
        trips_per_truck_day: trips,
        fleet_trips_per_day: fleet,
        total_trips: total,
        daily_capacity,
        total_capacity,
        evidence: evidence::meet(
            &evidence::meet(&EvidenceClass::Derived, &payload_rule.evidence.class),
            &schedule.evidence.class,
        ),
        work_used: work.used(),
    })
}

fn valid_season(season: SeasonMask, field: &str) -> Result<(), HaulError> {
    if !season.is_valid() || season.0 == 0 {
        return Err(HaulError::new(
            110,
            field,
            "supply a nonempty twelve-month season mask",
        ));
    }
    Ok(())
}
