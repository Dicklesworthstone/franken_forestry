//! One mill, one shift, original cut and bid curves. A binding quantity
//! leaves a band of possible transaction prices. Replay each endpoint
//! separately from the same original stock, never as two cumulative sales.
use super::{FrozenEpisodeValuation, GuardedRun, Quote, fleet, guarded, impact::fraction, report};
use fforest_core::{
    canonical::{Canonical, Value, encode, obj},
    ids::{Digest32, RoundingSiteId, SupportRef},
    money::{
        Rounding, RoundingRule,
        wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    },
    units::{ExactQty, MeasuredQty},
};
use fforest_market::market::{
    ClearOutcome, MarketContext, PiecewiseCurve, PriceBasis, RoundedClearOutcome, WorldConditionId,
    partial_eq_with_capacity,
};
use std::{error::Error, num::NonZeroU32};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Offer {
    ask: [NonZeroU32; 2],
    bid: [NonZeroU32; 2],
    mill: NonZeroU32,
    shift: fleet::Shift,
}

impl Offer {
    pub(super) fn parse(start: NonZeroU32, args: &[String]) -> Option<Self> {
        let [end, high, low, mill, trucks, queue] = args else {
            return None;
        };
        let ask = [start, end.parse().ok()?];
        let bid = [high.parse().ok()?, low.parse().ok()?];
        if ask[0] > ask[1] || bid[0] < bid[1] {
            return None;
        }
        Some(Self {
            ask,
            bid,
            mill: mill.parse().ok()?,
            shift: fleet::Shift::parse(1, trucks, queue)?,
        })
    }

    pub(super) fn evaluate(
        self,
        mut harvest: GuardedRun,
        hold: &GuardedRun,
        frozen: &FrozenEpisodeValuation,
        bps: u16,
        days: [Option<u16>; 2],
    ) -> Result<Value, Box<dyn Error>> {
        let [ingress] = harvest.cash.ingresses.as_slice() else {
            return Err("expected one commercial harvest".into());
        };
        let market = &harvest.cash.market;
        let saw = market
            .products
            .named("saw")
            .ok_or("missing sawlog product")?;
        if !hold.cash.ingresses.is_empty()
            || ingress
                .lots()
                .iter()
                .any(|l| l.destination().product != saw.id())
        {
            return Err("expected sawlog supply against zero hold supply".into());
        }
        let commercial = ingress.commercial_quantity();
        let cut = guarded::tonnes(market, commercial)?;
        let mill = i128::from(self.mill.get());
        let fleet = self.shift.capacity(&harvest.cash)?;
        let trucks = guarded::tonnes(market, fleet.total_capacity())?;
        let context = MarketContext {
            quantities: &market.units,
            money_bases: &market.bases,
            currency_units: &market.currencies,
        };
        let tonnes = |n| ExactQty::new(n, 0, commercial.unit());
        let basis = PriceBasis::new(
            SupportRef(Digest32::derive("episode-value/basket", b"green-sawlogs")),
            tonnes(1),
            commercial.measurand().clone(),
            &market.units,
            DEFAULT_WORK_LIMIT,
        )?;
        let curve = |end, prices: [NonZeroU32; 2]| {
            let [a, b] = prices.map(|n| market.money(i128::from(n.get())));
            PiecewiseCurve::new(
                basis.clone(),
                vec![(tonnes(0), a), (tonnes(end), b)],
                &context,
                DEFAULT_WORK_LIMIT,
            )
        };
        let input_prices =
            |pair: [NonZeroU32; 2]| Value::Array(pair.map(|n| n.get().to_value()).to_vec());
        let inputs = obj([
            ("ingress", ingress.digest().to_value()),
            ("commercial_tonnes", Value::Int(cut)),
            ("mill_tonnes", Value::Int(mill)),
            ("fleet_tonnes", Value::Int(trucks)),
            ("shift", fleet.digest()?.to_value()),
            ("ask_cents_per_tonne", input_prices(self.ask)),
            ("bid_cents_per_tonne", input_prices(self.bid)),
        ]);
        let condition = WorldConditionId(Digest32::derive(
            "episode-value/clearing",
            &encode(&inputs)?,
        ));
        let result = partial_eq_with_capacity(
            &curve(cut, self.ask)?,
            &curve(mill, self.bid)?,
            fleet.total_capacity(),
            condition,
            &context,
            DEFAULT_WORK_LIMIT,
        )?;
        let exported = result.to_exact(
            &Rounding {
                site: RoundingSiteId::new("episode-value.delivered-quantity")?,
                rule: RoundingRule::HalfEven,
                scale: 3,
            },
            &Rounding {
                site: RoundingSiteId::new("episode-value.delivered-price")?,
                rule: RoundingRule::HalfEven,
                scale: 2,
            },
            &context,
            DEFAULT_WORK_LIMIT,
        )?;
        let (status, exact_tonnes, prices) = match result.outcome() {
            ClearOutcome::Cleared { q, p } => (
                "cleared",
                fraction(q.fraction())?,
                vec![fraction(p.fraction())?],
            ),
            ClearOutcome::CapacityBound {
                q_max,
                band: (lo, hi),
            } => (
                "capacity_bound",
                fraction(q_max.fraction())?,
                vec![fraction(lo.fraction())?, fraction(hi.fraction())?],
            ),
            ClearOutcome::NoTrade { band: (lo, hi) } => (
                "no_trade",
                Value::str("0/1"),
                vec![fraction(lo.fraction())?, fraction(hi.fraction())?],
            ),
        };
        let (kg, mut quotes) = match exported.outcome() {
            RoundedClearOutcome::Cleared { q, p } => (
                q.value().mantissa,
                vec![("crossing", Some(u32::try_from(p.mantissa)?))],
            ),
            RoundedClearOutcome::CapacityBound {
                q_max,
                band: (lo, hi),
            } => (
                q_max.value().mantissa,
                vec![
                    ("lower", Some(u32::try_from(lo.mantissa)?)),
                    ("upper", Some(u32::try_from(hi.mantissa)?)),
                ],
            ),
            RoundedClearOutcome::NoTrade { .. } => (0, vec![]),
        };
        // Equality at zero, a sub-kilogram export and a zero fleet also
        // leave the entire cut at the landing. No quote becomes an invoice.
        if kg == 0 {
            quotes = vec![("no_sale", None)];
        }
        let mut rows = Vec::new();
        let mut outcomes = Vec::new();
        for (point, quote) in quotes {
            guarded::sell_up_to(
                &mut harvest.cash,
                quote.unwrap_or(0),
                days,
                guarded::DeliveryLimit::Cleared { fleet: &fleet, kg },
                None,
            )?;
            let state = &harvest.cash.custody;
            let mass = |q: &MeasuredQty| -> Result<i128, Box<dyn Error>> {
                Ok(q.to_exact(
                    3,
                    None,
                    &harvest.cash.market.units,
                    &mut WorkBudget::default(),
                )?
                .0
                .value()
                .mantissa)
            };
            let mut delivered = 0;
            for exit in state.exits() {
                delivered += mass(exit.lot().quantity())?;
            }
            let mut unsold = 0;
            for lot in state.active_lots().values() {
                unsold += mass(lot.quantity())?;
            }
            if delivered != kg
                || delivered + unsold != cut * 1000
                || state.exits().len() != harvest.cash.cash.len()
            {
                return Err("clearing, custody and invoicing disagree".into());
            }
            let (comparison, outcome) =
                report(&harvest, hold, frozen, Quote::Clearing(quote), Some(bps))?;
            outcomes.push(outcome);
            rows.push(obj([
                ("point", Value::str(point)),
                ("delivered_kg", Value::Int(delivered)),
                ("unsold_kg", Value::Int(unsold)),
                ("custody", state.digest()?.to_value()),
                ("comparison", comparison),
            ]));
        }
        let ranking_reversal = if outcomes
            .iter()
            .all(|o| matches!(*o, "hold" | "harvest" | "overlap"))
        {
            Value::Bool(outcomes.contains(&"hold") && outcomes.contains(&"harvest"))
        } else {
            Value::Null
        };
        Ok(obj([
            (
                "scope",
                Value::str("synthetic single mill, one shift, fixed costs, no dispatch authority"),
            ),
            ("calibration", Value::str("none")),
            ("world_condition_id", result.world_condition().0.to_value()),
            ("inputs", inputs),
            ("status", Value::str(status)),
            ("exact_tonnes", exact_tonnes),
            ("exact_usd_per_tonne", Value::Array(prices)),
            (
                "rounding",
                Value::str("HalfEven kg and cents per green tonne"),
            ),
            ("scenarios", Value::Array(rows)),
            ("ranking_reversal", ranking_reversal),
        ]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compare, parse};

    fn run(args: &str) -> Value {
        let args = args
            .split_whitespace()
            .map(String::from)
            .collect::<Vec<_>>();
        compare(parse(&args).unwrap()).unwrap()
    }

    fn rows(out: &Value) -> &[Value] {
        out.get("scenarios").unwrap().as_array().unwrap()
    }

    fn comparison(row: &Value) -> &Value {
        row.get("comparison").unwrap()
    }

    #[test]
    fn both_capacity_prices_use_the_same_stock_and_can_reverse_the_decision() {
        let out = run("--clear 100 200 400 300 3200 43 10 0 61 61");
        assert_eq!(out.get("status"), Some(&Value::str("capacity_bound")));
        assert_eq!(out.get("ranking_reversal"), Some(&Value::Bool(true)));
        let [lo, hi] = rows(&out) else {
            panic!("two endpoint prices")
        };
        assert_eq!(lo.get("custody"), hi.get("custody"));
        for (row, price, winner) in [(lo, 200, "hold"), (hi, 300, "harvest")] {
            let fixed = run(&format!("--schedule {price} 0 61 61"));
            let c = comparison(row);
            assert_eq!(row.get("delivered_kg"), Some(&Value::Int(3_200_000)));
            assert_eq!(row.get("unsold_kg"), Some(&Value::Int(0)));
            assert_eq!(c.get("outcome"), Some(&Value::str(winner)));
            for key in [
                "paired_report",
                "harvest",
                "hold",
                "guarded_difference_cents",
            ] {
                assert_eq!(c.get(key).unwrap(), fixed.get(key).unwrap());
            }
        }
    }

    #[test]
    fn fractional_crossing_bills_only_the_accepted_split_at_the_exported_price() {
        let out = run("--clear 100 200 300 100 3200 43 11 0 61 open");
        assert_eq!(out.get("exact_tonnes"), Some(&Value::str("6400/3")));
        assert_eq!(
            out.get("exact_usd_per_tonne"),
            Some(&Value::Array(vec![Value::str("5/3")]))
        );
        let [row] = rows(&out) else {
            panic!("one crossing")
        };
        assert_eq!(row.get("delivered_kg"), Some(&Value::Int(2_133_333)));
        assert_eq!(row.get("unsold_kg"), Some(&Value::Int(1_066_667)));
        let c = comparison(row);
        assert_eq!(c.get("cents_per_tonne"), Some(&Value::Int(167)));
        assert_eq!(c.get("outcome"), Some(&Value::str("value_incomplete")));
        let [a, b] = c.get("sales").unwrap().as_array().unwrap() else {
            panic!("two invoices")
        };
        assert_eq!(a.get("received_cents"), Some(&Value::Int(267_200)));
        assert_eq!(b.get("kg"), Some(&Value::Int(533_333)));
        assert_eq!(b.get("received_cents"), Some(&Value::Int(0)));
        assert_eq!(b.get("open_cents"), Some(&Value::Int(89_067)));
        assert_eq!(out.get("ranking_reversal"), Some(&Value::Null));
    }

    #[test]
    fn no_trade_zero_trucks_and_zero_crossings_issue_nothing() {
        for (args, status) in [
            ("400 410 390 300 3200 43", "no_trade"),
            ("200 210 400 300 3200 0", "capacity_bound"),
            ("300 310 300 280 3200 43", "cleared"),
            ("1 4294967295 2 2 3200 43", "cleared"),
        ] {
            let out = run(&format!("--clear {args} 10 0 61 61"));
            assert_eq!(out.get("status"), Some(&Value::str(status)));
            let [row] = rows(&out) else {
                panic!("one unsold scenario")
            };
            let c = comparison(row);
            assert_eq!(row.get("unsold_kg"), Some(&Value::Int(3_200_000)));
            assert_eq!(c.get("cents_per_tonne"), Some(&Value::Null));
            assert_eq!(c.get("sales"), Some(&Value::Array(vec![])));
            assert_eq!(c.get("guarded_difference_cents"), Some(&Value::Null));
        }
    }

    #[test]
    fn mill_and_fleet_limit_both_evaluate_the_original_curves() {
        for (mill, queue, kg, prices) in [
            (1600, 10, 1_600_000, [150, 300]),
            (3200, 11, 2_150_000, [167, 333]),
        ] {
            let out = run(&format!(
                "--clear 100 200 400 300 {mill} 43 {queue} 1000 61 61"
            ));
            assert_eq!(rows(&out).len(), 2);
            for (row, price) in rows(&out).iter().zip(prices) {
                assert_eq!(row.get("delivered_kg"), Some(&Value::Int(kg)));
                assert_eq!(
                    comparison(row).get("cents_per_tonne"),
                    Some(&Value::Int(price))
                );
                assert_eq!(
                    comparison(row).get("guarded_difference_cents"),
                    Some(&Value::Null)
                );
            }
        }
    }

    #[test]
    fn malformed_offers_are_not_simulated() {
        for bad in [
            "200 100 500 300 3200",
            "100 200 300 400 3200",
            "100 200 400 300 0",
            "1 1 2 0 1",
            "1 1 2 1",
            "1 1 2 1 1 1",
        ] {
            let args = format!("--clear {bad} 43 10 0 61 61")
                .split_whitespace()
                .map(String::from)
                .collect::<Vec<_>>();
            assert!(parse(&args).is_none());
        }
    }
}
