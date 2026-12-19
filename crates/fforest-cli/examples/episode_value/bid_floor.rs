//! Invert the guarded two-invoice comparison, then the five market quotes.
//! No scenario weights. A common bid has to cover every supplied case.
use super::{
    FrozenEpisodeValuation, GuardedRun, Quote, guarded, guarded_pair, impact, payment_day,
};
use fforest_core::{
    canonical::{Canonical, Value, obj},
    units::Ratio,
};
use fforest_gym::score::terminal::PairedEpisodeValue;
use std::{
    error::Error,
    num::{NonZeroU32, NonZeroU64},
};

type Days = [Option<u16>; 2];
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn payment_days(days: Days) -> Value {
    Value::Array(days.into_iter().map(|d| d.to_value()).collect())
}

pub(super) struct Terms {
    base: NonZeroU32,
    volume: NonZeroU32,
    bps: u16,
    gain: NonZeroU64,
    schedules: Vec<Days>,
}

// Zero is outside the contract domain. Keep a separate sentinel above the
// largest quote so an attainable u32::MAX remains a valid answer.
fn least(mut meets: impl FnMut(u32) -> Result<bool>) -> Result<Option<u32>> {
    let (mut lo, mut hi) = (0_u64, u64::from(u32::MAX) + 1);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if meets(mid as u32)? {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Ok(u32::try_from(hi).ok())
}

impl Terms {
    pub(super) fn parse(args: &[String]) -> Option<Self> {
        let [base, volume, bps, gain, dates @ ..] = args else {
            return None;
        };
        if !(1..=8).contains(&dates.len()) {
            return None;
        }
        let mut schedules = Vec::new();
        for pair in dates {
            let (a, b) = pair.split_once(':')?;
            let days = [payment_day(a)?, payment_day(b)?];
            if schedules.contains(&days) {
                return None;
            }
            schedules.push(days);
        }
        Some(Self {
            base: base.parse().ok()?,
            volume: volume.parse().ok()?,
            bps: bps.parse().ok().filter(|r| *r <= 10_000)?,
            gain: gain.parse().ok()?,
            schedules,
        })
    }

    pub(super) fn evaluate(self) -> Result<Value> {
        let rate = Ratio::new(i64::from(self.bps), 10_000)?;
        let hold = GuardedRun::before_sale(false, false, 366, rate);
        let mut study = Study {
            harvest: GuardedRun::before_sale(true, true, 366, rate),
            frozen: hold.frozen(true),
            hold,
            gain: i128::from(self.gain.get()),
        };
        let mut schedules = Vec::new();
        let mut required = Some(1_u32);
        let mut incomplete = false;
        for &days in &self.schedules {
            let open = days.contains(&None);
            incomplete |= open;
            // Both lots have fixed positive weight. A higher delivered rate
            // only increases their payments. Carry and the ending forest are
            // unchanged, so the conservative gain is monotone on paid dates.
            let floor = if open {
                None
            } else {
                least(|cents| study.meets(cents, days))?
            };
            required = required.zip(floor).map(|(a, b)| a.max(b));
            let mut fields = vec![
                ("payment_days", payment_days(days)),
                ("minimum_delivered_cents_per_tonne", floor.to_value()),
            ];
            if let Some(price) = floor {
                fields.push(("at_minimum", study.check(price, days, true)?));
                if price > 1 {
                    fields.push(("one_cent_less", study.check(price - 1, days, false)?));
                }
            } else if open {
                fields.push(("reason", Value::str("open_invoice")));
            } else {
                fields.push(("reason", Value::str("price_limit")));
                fields.push(("at_limit", study.check(u32::MAX, days, false)?));
            }
            schedules.push(obj(fields));
        }

        // Every market member is a fixed nonnegative multiplier followed
        // by HalfEven contract rounding. Invert the exported *integer* prices
        // jointly, including the plateaus at rounding ties and model floors.
        let minimum = match required {
            Some(cents) => least(|base| {
                let quotes = impact::quotes(&study.harvest, &study.hold, base, self.volume)?;
                Ok(quotes.cents.iter().all(|&p| p >= cents))
            })?,
            None => None,
        };
        let (offered, works) = study.grid(&self, self.base.get())?;
        if works != minimum.is_some_and(|p| self.base.get() >= p) {
            return Err("offered bid disagrees with the common minimum".into());
        }
        let mut fields = vec![
            (
                "scope",
                Value::str("synthetic 20-acre property, harvest minus hold, USD cents"),
            ),
            ("calibration", Value::str("none")),
            ("annual_bps", self.bps.to_value()),
            ("minimum_gain_cents", Value::Int(study.gain)),
            ("valuation", study.frozen.digest().to_value()),
            ("schedules", Value::Array(schedules)),
            ("minimum_delivered_cents_per_tonne", required.to_value()),
            ("minimum_base_cents_per_tonne", minimum.to_value()),
            ("offered", offered),
        ];
        let status = if let Some(price) = minimum {
            fields.push((
                "increase_cents_per_tonne",
                price.saturating_sub(self.base.get()).to_value(),
            ));
            fields.push(("at_minimum", study.replay(&self, price, true)?));
            if price > 1 {
                fields.push(("one_cent_less", study.replay(&self, price - 1, false)?));
            }
            if works { "meets_target" } else { "raise_bid" }
        } else if incomplete {
            "incomplete"
        } else {
            if required.is_some() {
                fields.push(("at_limit", study.replay(&self, u32::MAX, false)?));
            }
            "unreachable"
        };
        fields.push(("status", Value::str(status)));
        Ok(obj(fields))
    }
}

struct Study {
    harvest: GuardedRun,
    hold: GuardedRun,
    frozen: FrozenEpisodeValuation,
    gain: i128,
}

impl Study {
    fn settle(&mut self, cents: u32, days: Days) -> Result<PairedEpisodeValue> {
        guarded::sell_up_to(
            &mut self.harvest.cash,
            cents,
            days,
            guarded::DeliveryLimit::All,
            None,
        )?;
        Ok(guarded_pair(&self.harvest, &self.hold, &self.frozen)?)
    }

    fn meets(&mut self, cents: u32, days: Days) -> Result<bool> {
        let pair = self.settle(cents, days)?;
        let difference = pair
            .compliant_contrast()
            .ok_or("paid schedule lacks a guarded contrast")?;
        Ok(difference.enclosure().lower.mantissa >= self.gain)
    }

    fn comparison(&mut self, cents: u32, days: Days) -> Result<(Value, bool)> {
        if cents == 0 {
            return Ok((obj([("status", Value::str("no_positive_quote"))]), false));
        }
        let pair = self.settle(cents, days)?;
        let difference = pair.compliant_contrast();
        let status = match difference {
            None if days.contains(&None) => "open_invoice",
            None => return Err("paid schedule lacks a guarded contrast".into()),
            Some(d) if d.enclosure().lower.mantissa >= self.gain => "meets_target",
            Some(_) => "short",
        };
        Ok((
            obj([
                ("status", Value::str(status)),
                ("cents_per_tonne", cents.to_value()),
                ("sales", super::sales(&self.harvest, &Quote::Fixed(cents))?),
                ("guarded_difference_cents", super::present(difference)),
                ("paired_report", pair.digest().to_value()),
            ]),
            status == "meets_target",
        ))
    }

    fn check(&mut self, cents: u32, days: Days, expected: bool) -> Result<Value> {
        let (row, meets) = self.comparison(cents, days)?;
        if meets != expected {
            return Err("delivered quote failed boundary replay".into());
        }
        Ok(row)
    }

    fn grid(&mut self, terms: &Terms, base: u32) -> Result<(Value, bool)> {
        let quotes = impact::quotes(&self.harvest, &self.hold, base, terms.volume)?;
        let mut members = Vec::new();
        let mut misses = Vec::new();
        for (member, cents) in quotes.impact.members().iter().zip(quotes.cents) {
            let mut cases = Vec::new();
            for &days in &terms.schedules {
                let (row, meets) = self.comparison(cents, days)?;
                cases.push(row);
                if !meets {
                    misses.push(obj([
                        ("eta", member.eta().to_value()),
                        ("payment_days", payment_days(days)),
                    ]));
                }
            }
            members.push(obj([
                ("eta", member.eta().to_value()),
                (
                    "exact_usd_per_tonne",
                    impact::fraction(member.price().fraction())?,
                ),
                ("cents_per_tonne", cents.to_value()),
                ("schedules", Value::Array(cases)),
            ]));
        }
        let all = misses.is_empty();
        Ok((
            obj([
                ("inputs", quotes.inputs),
                ("misses", Value::Array(misses)),
                (
                    "world_condition_id",
                    quotes.impact.world_condition().0.to_value(),
                ),
                (
                    "delta_share",
                    impact::fraction(quotes.impact.delta_share())?,
                ),
                ("members", Value::Array(members)),
            ]),
            all,
        ))
    }

    fn replay(&mut self, terms: &Terms, base: u32, expected: bool) -> Result<Value> {
        let (grid, meets) = self.grid(terms, base)?;
        if meets != expected {
            return Err("base bid failed full market and payment replay".into());
        }
        Ok(grid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compare, parse};

    fn run(line: &str) -> Value {
        let args = line
            .split_whitespace()
            .map(String::from)
            .collect::<Vec<_>>();
        compare(parse(&args).unwrap()).unwrap()
    }

    fn rows<'a>(v: &'a Value, key: &str) -> &'a [Value] {
        v.get(key).unwrap().as_array().unwrap()
    }

    fn cents(v: &Value, key: &str) -> i128 {
        v.get(key).unwrap().as_int().unwrap()
    }

    #[test]
    fn search_includes_both_ends_and_preserves_failures() {
        for bound in [1, 2, u32::MAX - 1, u32::MAX] {
            assert_eq!(least(|p| Ok(p >= bound)).unwrap(), Some(bound));
        }
        assert_eq!(least(|_| Ok(false)).unwrap(), None);
        assert!(least(|_| Err("failed valuation".into())).is_err());
    }

    #[test]
    fn reject_empty_repeated_overlong_or_invalid_schedules_and_terms() {
        for terms in [
            "1 1 0 1",
            "0 1 0 1 1:1",
            "1 0 0 1 1:1",
            "1 1 10001 1 1:1",
            "1 1 0 0 1:1",
            "1 1 0 -1 1:1",
            "1 1 0 1 0:2",
            "1 1 0 1 1:731",
            "1 1 0 1 61:open 061:open",
            "1 1 0 1 open",
            "1 1 0 1 1:2:3",
            "1 1 0 1 1:1 1:2 1:3 1:4 1:5 1:6 1:7 1:8 1:9",
        ] {
            let args = format!("--bid-floor {terms}")
                .split_whitespace()
                .map(String::from)
                .collect::<Vec<_>>();
            assert!(parse(&args).is_none(), "{terms}");
        }
    }

    #[test]
    fn delayed_settlement_and_impact_both_raise_the_required_bid() {
        let v = run("--bid-floor 300 25600 1000 10000 61:61 61:730 730:61 730:730");
        assert_eq!(v.get("status"), Some(&Value::str("raise_bid")));
        assert_eq!(cents(&v, "increase_cents_per_tonne"), 94);
        assert_eq!(cents(&v, "minimum_base_cents_per_tonne"), 394);
        assert_eq!(cents(&v, "minimum_delivered_cents_per_tonne"), 345);
        let schedules = rows(&v, "schedules");
        assert_eq!(schedules.len(), 4);
        for (row, (price, lower, below)) in schedules.iter().zip([
            (290, 12508, 9359),
            (315, 11738, 8841),
            (315, 11738, 8841),
            (345, 11570, 8925),
        ]) {
            assert_eq!(cents(row, "minimum_delivered_cents_per_tonne"), price);
            for (k, expected) in [("at_minimum", lower), ("one_cent_less", below)] {
                assert_eq!(
                    cents(
                        row.get(k).unwrap().get("guarded_difference_cents").unwrap(),
                        "lower"
                    ),
                    expected
                );
            }
        }
        let at = v.get("at_minimum").unwrap();
        assert!(rows(at, "misses").is_empty());
        let missed = rows(v.get("one_cent_less").unwrap(), "misses");
        assert_eq!(missed.len(), 1);
        assert_eq!(
            missed[0].get("payment_days"),
            schedules[3].get("payment_days")
        );
        assert_eq!(missed[0].get("eta"), Some(&Ratio::ONE.to_value()));

        // Exact old market response, sales and paired history for the mixed dates.
        let direct = run("--impact 300 25600 1000 61 730");
        let offer = v.get("offered").unwrap();
        assert_eq!(
            offer.get("world_condition_id"),
            direct.get("world_condition_id")
        );
        assert_eq!(rows(offer, "members").len(), 5);
        for (member, old) in rows(offer, "members").iter().zip(rows(&direct, "members")) {
            for k in ["eta", "exact_usd_per_tonne", "cents_per_tonne"] {
                assert_eq!(member.get(k), old.get(k));
            }
            let issued = &rows(member, "schedules")[1];
            for k in ["sales", "paired_report", "guarded_difference_cents"] {
                assert_eq!(issued.get(k), old.get("comparison").unwrap().get(k));
            }
        }
    }

    #[test]
    fn whole_property_minimum_is_inclusive_and_half_even_ties_go_both_ways() {
        // 3200 * 295 - 700000 - (259200 - 16200) = 1000.
        // At half price 589 rounds down to 294 and 591 rounds up to 296.
        for (gain, price, bid) in [(1000, 295, 590), (1001, 296, 591)] {
            let v = run(&format!("--bid-floor {bid} 6400 0 {gain} 61:61 1:730"));
            assert_eq!(v.get("status"), Some(&Value::str("meets_target")));
            assert_eq!(cents(&v, "increase_cents_per_tonne"), 0);
            assert_eq!(cents(&v, "minimum_delivered_cents_per_tonne"), price);
            assert_eq!(cents(&v, "minimum_base_cents_per_tonne"), bid);
            assert_eq!(v.get("offered"), v.get("at_minimum"));
            assert_eq!(rows(v.get("one_cent_less").unwrap(), "misses").len(), 2);
        }
    }

    #[test]
    fn missing_payment_never_becomes_a_usable_minimum() {
        let v = run("--bid-floor 10000 25600 0 1 61:open 61:61");
        assert_eq!(v.get("status"), Some(&Value::str("incomplete")));
        assert_eq!(v.get("minimum_base_cents_per_tonne"), Some(&Value::Null));
        assert!(v.get("at_minimum").is_none());
        let paid = &rows(&v, "schedules")[1];
        assert_eq!(cents(paid, "minimum_delivered_cents_per_tonne"), 295);
        let offer = v.get("offered").unwrap();
        assert_eq!(rows(offer, "misses").len(), 5);
        let unpaid = &rows(&rows(offer, "members")[0], "schedules")[0];
        assert_eq!(unpaid.get("guarded_difference_cents"), Some(&Value::Null));
        assert_eq!(cents(&rows(unpaid, "sales")[1], "open_cents"), 16_000_000);
    }

    #[test]
    fn market_floor_is_distinct_from_a_delivery_price_limit() {
        let zero = run("--bid-floor 300 3200 0 1 61:61");
        assert_eq!(zero.get("status"), Some(&Value::str("unreachable")));
        assert_eq!(zero.get("minimum_base_cents_per_tonne"), Some(&Value::Null));
        let last = &rows(zero.get("at_limit").unwrap(), "members")[4];
        assert_eq!(cents(last, "cents_per_tonne"), 0);
        let case = &rows(last, "schedules")[0];
        assert_eq!(case.get("status"), Some(&Value::str("no_positive_quote")));
        assert!(case.get("sales").is_none());
        let limit = run("--bid-floor 300 25600 0 13743894401001 61:61");
        assert_eq!(limit.get("status"), Some(&Value::str("unreachable")));
        let schedule = &rows(&limit, "schedules")[0];
        assert_eq!(schedule.get("reason"), Some(&Value::str("price_limit")));
        assert_eq!(
            cents(schedule.get("at_limit").unwrap(), "cents_per_tonne"),
            i128::from(u32::MAX)
        );
    }
}
