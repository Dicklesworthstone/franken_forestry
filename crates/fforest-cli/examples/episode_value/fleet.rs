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
    CustodyState, DegradeIndeterminate, DegradeValuation, HaulCycleMinutes, HaulEvidence,
    PayloadRule, TruckCapacity, TruckSchedule, truck_capacity,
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
    pub pine_degrade: bool,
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

    pub(super) fn capacity(self, run: &fixture::Run) -> Result<TruckCapacity, Box<dyn Error>> {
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
        pine: Option<&guarded::PinePricing>,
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
        let eligible = if pine.is_some_and(|p| p.cents_per_tonne.is_none()) {
            0
        } else {
            opening
        };
        if opening != delivered + unsold || delivered != limit.min(eligible) {
            return Err("commercial harvest, fleet and custody disagree".into());
        }
        let trips = u32::try_from(capacity.trips_per_truck_day().to_i128()?)?;
        let minimum = if opening == 0 {
            Value::Int(0)
        } else if trips == 0 || eligible == 0 {
            Value::Null
        } else {
            u32::try_from(opening)?.div_ceil(trips * PAYLOAD).to_value()
        };
        let mut fields = vec![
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
        if let Some(pricing) = pine {
            fields.push(("eligible_tonnes", Value::Int(eligible)));
            fields.push(("degradation", degradation(run, pricing)?));
        }
        Ok(ShiftReport {
            fields,
            opening,
            unsold,
            minimum,
            day: self.day,
        })
    }
}

fn degradation(run: &fixture::Run, pine: &guarded::PinePricing) -> Result<Value, Box<dyn Error>> {
    let mut projections = Vec::new();
    for report in &pine.reports {
        let [cohort] = report.cohorts() else {
            return Err("expected one stored cohort".into());
        };
        projections.push(obj([
            ("report", report.digest().to_value()),
            ("rule", cohort.rule().ok_or("missing pine rule")?.to_value()),
            ("lot", report.lot().to_value()),
            ("origin", cohort.origin().to_value()),
            ("cut_at", cohort.cut_at().to_value()),
            ("at", report.at().to_value()),
            (
                "tonnes",
                Value::Int(guarded::tonnes(&run.market, cohort.quantity())?),
            ),
        ]));
    }
    // Settlement has already checked that every projection agrees.
    let valuation = pine
        .reports
        .first()
        .and_then(|r| r.cohorts().first())
        .map(|c| c.valuation());
    let (status, factor) = match valuation {
        None => ("no_stock", Value::Null),
        Some(DegradeValuation::OriginalProduct { factor }) => {
            let status = if pine.cents_per_tonne.is_some() {
                "original_product"
            } else {
                "no_positive_quote"
            };
            (
                status,
                Value::str(format!(
                    "{}/{}",
                    factor.numerator().to_i128()?,
                    factor.denominator().to_i128()?
                )),
            )
        }
        Some(DegradeValuation::Indeterminate(DegradeIndeterminate::MissingSalvageProduct)) => {
            ("missing_salvage_product", Value::Null)
        }
        Some(DegradeValuation::Expired) => ("expired", Value::Null),
        _ => return Err("unexpected pine valuation".into()),
    };
    Ok(obj([
        ("status", Value::str(status)),
        ("factor", factor),
        ("rounding", Value::str("HalfEven cents per tonne")),
        (
            "cents_per_tonne",
            pine.cents_per_tonne.map_or(Value::Null, |n| n.to_value()),
        ),
        ("projections", Value::Array(projections)),
    ]))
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
        pine_degrade: p.pine_degrade,
    });
    let intermediate = guarded::sell_up_to(
        run,
        price,
        days,
        guarded::DeliveryLimit::Fleet(&capacity),
        next,
    )?;
    let [ingress] = run.ingresses.as_slice() else {
        return Err("expected one harvest".into());
    };
    let cut = guarded::tonnes(&run.market, ingress.commercial_quantity())?;
    let mut start = first.report(
        run,
        intermediate.as_ref().map_or(&run.custody, |s| &s.first),
        &capacity,
        cut,
        None,
    )?;
    if let Some((p, c)) = later {
        let stock = intermediate
            .as_ref()
            .ok_or("missing first closing custody")?;
        let end = p
            .shift
            .report(run, &run.custody, &c, start.unsold, stock.pine.as_ref())?;
        let scope = if stock.pine.is_some() {
            "synthetic two-shift pickup, assumed southern pine degradation, fixed costs, no dispatch authority"
        } else {
            "synthetic two-shift pickup, unchanged wood condition and costs, no dispatch authority"
        };
        return Ok(obj([
            ("scope", Value::str(scope)),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compare, parse};

    fn scenario(args: &str) -> Value {
        let argv = args
            .split_whitespace()
            .map(String::from)
            .collect::<Vec<_>>();
        compare(parse(&argv).unwrap()).unwrap()
    }

    fn shifts(out: &Value) -> &[Value] {
        out.get("haul")
            .unwrap()
            .get("shifts")
            .unwrap()
            .as_array()
            .unwrap()
    }

    fn sales(out: &Value) -> &[Value] {
        out.get("comparison")
            .unwrap()
            .get("sales")
            .unwrap()
            .as_array()
            .unwrap()
    }

    fn price(out: &Value) -> &Value {
        shifts(out)[1].get("degradation").unwrap()
    }

    #[test]
    fn pine_price_uses_the_cut_clock_and_rounds_before_billing() {
        for (day, factor, cents, winner, low, high) in [
            (45, "1/1", 300, "harvest", 33462, 87017),
            (46, "199/200", 298, "harvest", 27145, 80700),
            (48, "197/200", 296, "harvest", 20596, 74150),
            (52, "193/200", 290, "harvest", 1447, 55002),
            (53, "24/25", 288, "overlap", -4851, 48704),
            (63, "91/100", 273, "overlap", -52523, 1032),
            (64, "181/200", 272, "hold", -55764, -2209),
            (90, "31/40", 232, "hold", -181531, -127976),
        ] {
            let args = format!(
                "--fleet 300 1 10 1000 61 open --return {day} 42 10 {}",
                day + 60
            );
            let fixed = scenario(&args);
            let out = scenario(&format!("{args} --pine-degrade"));
            assert_eq!(
                out.get("haul").unwrap().get("custody"),
                fixed.get("haul").unwrap().get("custody")
            );
            let pair = out.get("comparison").unwrap();
            assert_eq!(pair.get("outcome"), Some(&Value::str(winner)));
            assert_eq!(
                pair.get("guarded_difference_cents"),
                Some(&obj([
                    ("lower", Value::Int(low)),
                    ("upper", Value::Int(high))
                ]))
            );
            assert_eq!(price(&out).get("factor"), Some(&Value::str(factor)));
            assert_eq!(price(&out).get("cents_per_tonne"), Some(&Value::Int(cents)));
            let rows = sales(&out);
            assert_eq!(rows.len(), 3);
            assert_eq!(rows[0], sales(&fixed)[0]);
            for (row, qty) in rows[1..].iter().zip([1525, 1600]) {
                assert_eq!(row.get("invoiced_cents"), Some(&Value::Int(qty * cents)));
                assert_eq!(row.get("received_cents"), row.get("invoiced_cents"));
            }
        }
    }

    #[test]
    fn downgrade_and_expiry_leave_physical_stock_and_no_return_sale() {
        for (day, status) in [
            (91, "missing_salvage_product"),
            (180, "missing_salvage_product"),
            (181, "expired"),
            (729, "expired"),
        ] {
            let out = scenario(&format!(
                "--fleet 300 43 11 0 61 61 --return {day} 14 10 730 --pine-degrade"
            ));
            let shifts = shifts(&out);
            let later = &shifts[1];
            assert_eq!(price(&out).get("status"), Some(&Value::str(status)));
            assert_eq!(price(&out).get("cents_per_tonne"), Some(&Value::Null));
            assert_eq!(later.get("eligible_tonnes"), Some(&Value::Int(0)));
            assert_eq!(later.get("unused_tonnes"), Some(&Value::Int(1050)));
            assert_eq!(later.get("on_hand"), shifts[0].get("on_hand"));
            assert_eq!(later.get("minimum_trucks_for_balance"), Some(&Value::Null));
            assert_eq!(sales(&out).len(), 2);
            let pair = out.get("comparison").unwrap();
            assert_eq!(pair.get("outcome"), Some(&Value::str("value_incomplete")));
            assert_eq!(pair.get("guarded_difference_cents"), Some(&Value::Null));
        }
    }

    #[test]
    fn partial_pickup_prices_only_delivered_tonnes_and_preserves_cut_identity() {
        let args = "--fleet 300 43 11 0 61 61 --return 60 1 11 open --pine-degrade";
        let out = scenario(args);
        assert_eq!(out, scenario(args));
        let shifts = shifts(&out);
        let stored = &shifts[0].get("on_hand").unwrap().as_array().unwrap()[0];
        let projected = &price(&out).get("projections").unwrap().as_array().unwrap()[0];
        let rest = &shifts[1].get("on_hand").unwrap().as_array().unwrap()[0];
        assert_eq!(projected.get("lot"), stored.get("lot"));
        assert_eq!(projected.get("origin"), rest.get("origin"));
        assert_eq!(projected.get("cut_at"), Some(&fixture::day(0).to_value()));
        assert_eq!(rest.get("tonnes"), Some(&Value::Int(1000)));
        assert_eq!(price(&out).get("cents_per_tonne"), Some(&Value::Int(278)));
        assert_eq!(sales(&out)[2].get("open_cents"), Some(&Value::Int(13900)));
        assert_eq!(sales(&out)[2].get("received_cents"), Some(&Value::Int(0)));
    }

    #[test]
    fn wood_already_sold_is_never_revalued() {
        let fixed = scenario("--fleet 300 43 10 1000 61 61");
        let out = scenario("--fleet 300 43 10 1000 61 61 --return 181 10 10 open --pine-degrade");
        assert_eq!(price(&out).get("status"), Some(&Value::str("no_stock")));
        assert_eq!(out.get("comparison"), fixed.get("comparison"));
    }
}
