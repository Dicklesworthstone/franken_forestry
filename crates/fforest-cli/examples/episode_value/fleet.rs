//! Synthetic truck shifts on one cut. The optional return starts from
//! the wood still on hand after the first shift.
use super::{fixture, guarded};
use fforest_core::{
    canonical::{Canonical, Value, obj},
    ids::EvidenceRef,
    money::wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    time::SeasonMask,
    units::{EvidenceClass, Ratio},
};
use fforest_market::woodflow::{
    CustodyState, HaulCycleMinutes, HaulEvidence, PayloadRule, TruckCapacity, TruckSchedule,
    truck_capacity,
};
use std::error::Error;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Shift {
    day: u16,
    trucks: u32,
    queue_minutes: u32,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Return {
    pub shift: Shift,
    pub paid: Option<u16>,
}

const PAYLOAD: u32 = 25;
const HOURS: u32 = 8;
const DRIVE: u32 = 120;
const LOAD: u32 = 30;

impl Shift {
    pub(super) fn parse(day: u16, count: &str, queue: &str) -> Option<Self> {
        Some(Self {
            day,
            trucks: count.parse().ok()?,
            queue_minutes: queue.parse().ok()?,
        })
    }

    fn capacity(self, run: &fixture::Run) -> Result<TruckCapacity, Box<dyn Error>> {
        let assumed = |n| HaulEvidence {
            source: EvidenceRef {
                digest: fixture::id(n),
            },
            class: EvidenceClass::Assumed,
        };
        let units = &run.market.units;
        let payload = run.market.quantity(i128::from(PAYLOAD));
        let month = fixture::day(i64::from(self.day)).to_civil().0.month();
        let season = SeasonMask(1 << (month - 1));
        let rule = PayloadRule::new(
            "synthetic episode".into(),
            season,
            payload
                .to_exact(0, None, units, &mut WorkBudget::default())?
                .0,
            run.market.measure.clone(),
            assumed(221),
        )?;
        let schedule = TruckSchedule {
            trucks: self.trucks,
            working_hours_per_day: Ratio::new(i64::from(HOURS), 1)?,
            trafficable_days: 1,
            season,
            cycle: HaulCycleMinutes {
                drive: Ratio::new(i64::from(DRIVE), 1)?,
                mill_queue: Ratio::new(i64::from(self.queue_minutes), 1)?,
                woods_load: Ratio::new(i64::from(LOAD), 1)?,
            },
            evidence: assumed(222),
        };
        Ok(truck_capacity(&rule, &schedule, units, DEFAULT_WORK_LIMIT)?)
    }

    // Only exits on this day draw on this shift. Stock comes from the
    // closing custody snapshot, independently of the capacity calculation.
    fn report(
        self,
        run: &fixture::Run,
        state: &CustodyState,
        capacity: &TruckCapacity,
        opening: i128,
    ) -> Result<ShiftReport, Box<dyn Error>> {
        let tonnes = |q| guarded::tonnes(&run.market, q);
        let limit = tonnes(capacity.total_capacity())?;
        let mut delivered = 0;
        for exit in state
            .exits()
            .iter()
            .filter(|e| e.at() == fixture::day(i64::from(self.day)))
        {
            delivered += tonnes(exit.lot().quantity())?;
        }
        let mut unsold = 0;
        let mut stock = Vec::new();
        for lot in state.active_lots().values() {
            for cohort in lot.cohorts() {
                let amount = tonnes(cohort.quantity())?;
                unsold += amount;
                stock.push(obj([
                    ("lot", lot.id().to_value()),
                    ("origin", cohort.origin().to_value()),
                    ("cut_at", cohort.cut_at().to_value()),
                    ("tonnes", Value::Int(amount)),
                ]));
            }
        }
        if opening != delivered + unsold || delivered != limit.min(opening) {
            return Err("commercial harvest, fleet and custody disagree".into());
        }
        let trips = u32::try_from(capacity.trips_per_truck_day().to_i128()?)?;
        let minimum = if opening == 0 {
            Value::Int(0)
        } else if trips == 0 {
            Value::Null
        } else {
            u32::try_from(opening)?.div_ceil(trips * PAYLOAD).to_value()
        };
        let fields = vec![
            ("capacity", capacity.digest()?.to_value()),
            ("custody", state.digest()?.to_value()),
            ("trucks", self.trucks.to_value()),
            ("shift_hours", HOURS.to_value()),
            ("payload_tonnes", PAYLOAD.to_value()),
            ("drive_minutes", DRIVE.to_value()),
            ("load_minutes", LOAD.to_value()),
            ("queue_minutes", self.queue_minutes.to_value()),
            ("trips_per_truck", trips.to_value()),
            ("capacity_tonnes", Value::Int(limit)),
            ("unused_tonnes", Value::Int(limit - delivered)),
            ("delivered_tonnes", Value::Int(delivered)),
            ("unsold_tonnes", Value::Int(unsold)),
            ("on_hand", Value::Array(stock)),
        ];
        Ok(ShiftReport {
            fields,
            opening,
            unsold,
            minimum,
            day: self.day,
        })
    }
}

struct ShiftReport {
    fields: Vec<(&'static str, Value)>,
    opening: i128,
    unsold: i128,
    minimum: Value,
    day: u16,
}

impl ShiftReport {
    fn dated(mut self) -> Value {
        self.fields.extend([
            ("day", self.day.to_value()),
            ("opening_tonnes", Value::Int(self.opening)),
            ("minimum_trucks_for_balance", self.minimum),
        ]);
        obj(self.fields)
    }
}

pub(super) fn deliver(
    run: &mut fixture::Run,
    price: u32,
    days: [Option<u16>; 2],
    first: Shift,
    pickup: Option<Return>,
) -> Result<Value, Box<dyn Error>> {
    let capacity = first.capacity(run)?;
    let later = pickup
        .map(|p| p.shift.capacity(run).map(|c| (p, c)))
        .transpose()?;
    let next = later.as_ref().map(|(p, c)| guarded::Pickup {
        day: p.shift.day,
        capacity: c,
        paid: p.paid,
    });
    let intermediate = guarded::sell_up_to(run, price, days, Some(&capacity), next)?;
    let [ingress] = run.ingresses.as_slice() else {
        return Err("expected one harvest".into());
    };
    let cut = guarded::tonnes(&run.market, ingress.commercial_quantity())?;
    let mut start = first.report(
        run,
        intermediate.as_ref().unwrap_or(&run.custody),
        &capacity,
        cut,
    )?;
    if let Some((p, c)) = later {
        let end = p.shift.report(run, &run.custody, &c, start.unsold)?;
        return Ok(obj([
            (
                "scope",
                Value::str(
                    "synthetic two-shift pickup, unchanged wood condition and costs, no dispatch authority",
                ),
            ),
            ("ingress", ingress.digest().to_value()),
            ("custody", run.custody.digest()?.to_value()),
            ("commercial_tonnes", Value::Int(cut)),
            ("delivered_tonnes", Value::Int(cut - end.unsold)),
            ("unsold_tonnes", Value::Int(end.unsold)),
            ("shifts", Value::Array(vec![start.dated(), end.dated()])),
        ]));
    }
    start.fields.extend([
        (
            "scope",
            Value::str(
                "synthetic one-day capacity, no dispatch authority or incremental freight charge",
            ),
        ),
        ("ingress", ingress.digest().to_value()),
        ("commercial_tonnes", Value::Int(cut)),
        ("minimum_trucks_for_cut", start.minimum),
    ]);
    Ok(obj(start.fields))
}
