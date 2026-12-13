//! One synthetic truck shift on the day of delivery. The cut and the two
//! original payment positions stay fixed as queue time changes.
use super::{fixture, guarded};
use fforest_core::{
    canonical::{Canonical, Value, obj},
    ids::EvidenceRef,
    money::wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    time::SeasonMask,
    units::{EvidenceClass, Ratio},
};
use fforest_market::woodflow::{
    HaulCycleMinutes, HaulEvidence, PayloadRule, TruckSchedule, truck_capacity,
};
use std::error::Error;

pub(super) fn deliver(
    run: &mut fixture::Run,
    price: u32,
    days: [Option<u16>; 2],
    trucks: u32,
    queue_minutes: u32,
) -> Result<Value, Box<dyn Error>> {
    const PAYLOAD: u32 = 25;
    const HOURS: u32 = 8;
    const DRIVE: u32 = 120;
    const LOAD: u32 = 30;
    let assumed = |n| HaulEvidence {
        source: EvidenceRef {
            digest: fixture::id(n),
        },
        class: EvidenceClass::Assumed,
    };
    let units = &run.market.units;
    let payload = run.market.quantity(i128::from(PAYLOAD));
    let january = SeasonMask(1);
    let rule = PayloadRule::new(
        "synthetic episode".into(),
        january,
        payload
            .to_exact(0, None, units, &mut WorkBudget::default())?
            .0,
        run.market.measure.clone(),
        assumed(221),
    )?;
    let schedule = TruckSchedule {
        trucks,
        working_hours_per_day: Ratio::new(i64::from(HOURS), 1)?,
        trafficable_days: 1,
        season: january,
        cycle: HaulCycleMinutes {
            drive: Ratio::new(i64::from(DRIVE), 1)?,
            mill_queue: Ratio::new(i64::from(queue_minutes), 1)?,
            woods_load: Ratio::new(i64::from(LOAD), 1)?,
        },
        evidence: assumed(222),
    };
    let capacity = truck_capacity(&rule, &schedule, units, DEFAULT_WORK_LIMIT)?;
    guarded::sell_up_to(run, price, days, Some(&capacity))?;

    // Read actual exits and surviving cohorts. Capacity alone is neither a
    // delivery receipt nor a measure of what is still at the landing.
    let [ingress] = run.ingresses.as_slice() else {
        return Err("expected one harvest".into());
    };
    let tonnes = |q| guarded::tonnes(&run.market, q);
    let cut = tonnes(ingress.commercial_quantity())?;
    let limit = tonnes(capacity.total_capacity())?;
    let mut delivered = 0;
    for exit in run.custody.exits() {
        delivered += tonnes(exit.lot().quantity())?;
    }
    let mut unsold = 0;
    let mut stock = Vec::new();
    for lot in run.custody.active_lots().values() {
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
    if cut != delivered + unsold || delivered != limit.min(cut) {
        return Err("commercial harvest, fleet and custody disagree".into());
    }
    let trips = u32::try_from(capacity.trips_per_truck_day().to_i128()?)?;
    let minimum = if trips == 0 {
        Value::Null
    } else {
        u32::try_from(cut)?.div_ceil(trips * PAYLOAD).to_value()
    };
    Ok(obj([
        (
            "scope",
            Value::str(
                "synthetic one-day capacity, no dispatch authority or incremental freight charge",
            ),
        ),
        ("ingress", ingress.digest().to_value()),
        ("capacity", capacity.digest()?.to_value()),
        ("custody", run.custody.digest()?.to_value()),
        ("trucks", trucks.to_value()),
        ("shift_hours", HOURS.to_value()),
        ("payload_tonnes", PAYLOAD.to_value()),
        ("drive_minutes", DRIVE.to_value()),
        ("load_minutes", LOAD.to_value()),
        ("queue_minutes", queue_minutes.to_value()),
        ("trips_per_truck", trips.to_value()),
        ("minimum_trucks_for_cut", minimum),
        ("capacity_tonnes", Value::Int(limit)),
        ("unused_tonnes", Value::Int(limit - delivered)),
        ("commercial_tonnes", Value::Int(cut)),
        ("delivered_tonnes", Value::Int(delivered)),
        ("unsold_tonnes", Value::Int(unsold)),
        ("on_hand", Value::Array(stock)),
    ]))
}
