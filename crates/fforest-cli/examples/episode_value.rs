//! Reprice the two measured deliveries while keeping the physical decisions,
//! requirements and exogenous continuation table fixed across quotes.
#[path = "episode_value/bid_floor.rs"]
mod bid_floor;
#[path = "episode_value/clearing.rs"]
mod clearing;
#[path = "episode_value/coverage.rs"]
mod coverage;
#[path = "../../fforest-gym/examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "episode_value/fleet.rs"]
mod fleet;
#[path = "../../fforest-gym/examples/episode_cash/guarded.rs"]
mod guarded;
#[path = "episode_value/impact.rs"]
mod impact;
#[path = "episode_value/mills.rs"]
mod mills;
#[path = "../../fforest-landbase/examples/support/oracle_roads.rs"]
mod oracle_roads;
use fforest_core::{
    canonical::{Canonical, Value, obj},
    money::{
        discount::discount,
        wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    },
    units::Ratio,
};
use fforest_gym::score::{
    ScoreEnclosure, discounted_enclosure,
    terminal::{
        DiscountedInterval, EpisodeValueReport, FrozenEpisodeValuation, PairedEpisodeValue,
    },
};
use fforest_market::contracts::InvoiceBasis;
use guarded::{GuardedRun, guarded_pair};
use std::{error::Error, io::Read, num::NonZeroU32};

const USAGE: &str = "episode_value MODE CENTS_PER_TONNE
episode_value --check-mill-terms < SALE.json
Read one canonical --mills report from stdin. Check only that inputs hash to terms.
episode_value --source-coverage HAUL.json [REPORT.json]
Without REPORT, freeze the two Sim custody exits and supplied haul obligations before invoicing.
With REPORT, reconcile summary and detail before testing the proposed job. No ledger writes.
episode_value --schedule CENTS_PER_TONNE ANNUAL_BPS FIRST_DAY SECOND_DAY
episode_value --impact BASE_CENTS_PER_TONNE BASKET_TONNES ANNUAL_BPS FIRST_DAY SECOND_DAY
episode_value --bid-floor BASE_CENTS_PER_TONNE BASKET_TONNES ANNUAL_BPS MIN_GAIN_CENTS FIRST:SECOND ...
episode_value --clear ASK_START ASK_END BID_START BID_END MILL_TONNES TRUCKS QUEUE_MINUTES ANNUAL_BPS FIRST_DAY SECOND_DAY
episode_value --mills [--funds OPENING_CENTS FLOOR_CENTS] TRUCKS QUEUE_MINUTES ANNUAL_BPS FREIGHT_CENTS_PER_TONNE_KM NAME:BID:KM:TONNES:PAID_DAY ...
                      [--receipt-pv | --full-cut]
                      [--capture LOWER_FREIGHT IMPLEMENTATION_CENTS LUMP_SUM_CENTS SCALE_CENTS_PER_TONNE STUMPAGE_PAID_DAY]
                      [--debtors NAME:LIMIT:PRINCIPAL:HELD:PAID:RELEASED:DAY:MILL+MILL ...]
                      [--collectible PRIOR_OUTLAYS PRIOR_RECEIPTS NAME:OPEN_TIMBER_CENTS ...]
                      [--roads FILE ROOT UNIT BASIS ONE_WAY OFF_PROPERTY MARKET=Y,X,ROW,COL ...]
episode_value --fleet CENTS_PER_TONNE TRUCKS QUEUE_MINUTES ANNUAL_BPS FIRST_DAY SECOND_DAY
                      [--return DAY TRUCKS QUEUE_MINUTES PAID_DAY [--pine-degrade]]
For both deliveries, give a price from 1 to 4294967295 cents per tonne.
--settled pays both invoices and plants on time.
--unpaid leaves both invoices open.
--pending-planting pays both invoices and leaves planting due after handoff.
These three modes use zero discount. Paid invoices settle on day 61.
--schedule plants on time and discounts at 0 to 10000 annual basis points (ACT/365 fixed).
--impact applies the same schedule at five assumed market responses to the cut.
Supply a basket of 1 to 4294967295 green tonnes. The response is uncalibrated.
--bid-floor finds the least base bid meeting a positive whole-property gain over hold
across all five responses and 1 to 8 distinct payment schedules (days 1..730 or open).
Use the lower value bound. An unpaid invoice withholds the common minimum.
--clear offers the cut on a linear nondecreasing ask against a linear nonincreasing mill bid.
Give positive endpoint prices in cents/tonne and positive mill tonnes. Truck terms match --fleet.
Both capacity-bound prices are scenarios. Sales and landing balances in this mode use green kg.
--mills compares one to five fixed bids and each single closure on the same cut and fleet.
--funds checks both policies against the owner's nominal USD cash and minimum reserve.
Charge costs before receipts. Count only the new sale, excluding prior buyer collections.
Use distinct alphanumeric names, positive whole bids (cents/tonne), road km and freight,
nonnegative whole green tonnes and a payment day or open. Allocate by bid less freight
then name, before discounting. Each route assumes the same truck cycle as --fleet.
With --roads use NAME:BID:TONNES:PAID_DAY and supply every market cell last.
FILE is the sealed oracle landbase. Give the expected root, mapped unit, distance basis
and comma-separated edge IDs (- for none). January routes price the assumed Sim cut.
Exact netback controls eligibility. Invoices use half-even cents per tonne.
--receipt-pv also allocates by discounted receipts. Put it after bids and before optional
--debtors. Every bid needs a payment day. Run --capture separately.
--full-cut includes --receipt-pv and requires --debtors. Find the least extra day-zero
principal for a complete sale and the highest-value complete sale if principal arrives early.
Show the least collection that makes harvest win and the best plan one cent below it.
Held funds cannot be accelerated. Conditional collections never fund the original plan.
--collectible requires --full-cut and --funds. Reserve the prior outlays, add only prior
receipts and allow a new early payment from each named debtor's open timber principal.
Give cents for every debtor and zero PAID, RELEASED and DAY. Assume no past cash breach.
Find the least payment that funds the full harvest and strictly beats holding.
--debtors instead of --capture groups up to three mills by supplied debtor. Cover each mill
exactly once. Use USD cents for the limit, prior principal, held, paid and released amounts.
Day 0 collections free room before delivery. Days 1 to 730 follow day 1 invoicing.
Old payments affect room only. These are assumed Sim terms, never booked balances.
--capture holds the original loads fixed. Give a lower positive freight rate, one nonnegative
day-zero cost for delivered sales, a positive standing total and a positive pay-as-cut price.
The two fixed contracts share one payment day or open. Only delivered sales pass on freight savings.
--fleet shares one 8-hour shift across the two lots in order. Give a nonnegative whole
truck count and mill queue minutes per trip (both up to 4294967295). Each trip carries
25 green tonnes, with 120 minutes driving and 30 loading. Unshipped wood stays in custody.
The first two payment days follow the original lot order on day 1. Only deliveries earn invoices.
--return collects remaining stock on day 2 to 729. PAID_DAY applies only to return invoices.
Payment days are absolute days since the cut, from issue through day 730, or open.
Each invoice is due 60 days after delivery. Costs stay fixed.
--pine-degrade applies assumed southern pine value loss from the original cut to the
return only. Wood without a saleable sawlog price stays at the landing.
Without this option the example holds wood condition fixed.
Sales show nominal cents. Policy values are synthetic whole-property present values in USD cents.
Differences are harvest minus hold. Dates are Unix microseconds.";

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args == ["--help"] {
        println!("{USAGE}");
        return Ok(());
    }
    let result = if args == ["--check-mill-terms"] {
        const MAX_BYTES: u64 = 16 * 1024 * 1024;
        let mut bytes = Vec::new();
        std::io::stdin()
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err("mill report exceeds 16 MiB".into());
        }
        mills::check_terms(&bytes)?
    } else if let [flag, policy, rest @ ..] = args.as_slice()
        && flag == "--source-coverage"
        && rest.len() <= 1
    {
        coverage::run(policy, rest.first().map(String::as_str))?
    } else {
        let Some(request) = parse(&args) else {
            eprintln!("{USAGE}");
            std::process::exit(2);
        };
        compare(request)?
    };
    println!(
        "{}",
        String::from_utf8(fforest_core::canonical::encode(&result)?)?
    );
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Sale {
    Fixed,
    Impact(NonZeroU32),
    Clearing(clearing::Offer),
    Fleet {
        first: fleet::Shift,
        pickup: Option<fleet::Return>,
    },
}

#[derive(Clone, Copy, PartialEq)]
enum Case {
    Settled,
    Unpaid,
    PendingPlanting,
    Schedule {
        annual_bps: u16,
        days: [Option<u16>; 2],
        sale: Sale,
    },
}

enum Request {
    Single { case: Case, price: NonZeroU32 },
    Mills(mills::Market),
    BidFloor(bid_floor::Terms),
}

fn payment_day(s: &str) -> Option<Option<u16>> {
    match s {
        "open" => Some(None),
        _ => s.parse().ok().filter(|d| (1..=730).contains(d)).map(Some),
    }
}

fn parse(args: &[String]) -> Option<Request> {
    let [mode, price, rest @ ..] = args else {
        return None;
    };
    match mode.as_str() {
        "--mills" => return mills::Market::parse(&args[1..]).map(Request::Mills),
        "--bid-floor" => return bid_floor::Terms::parse(&args[1..]).map(Request::BidFloor),
        _ => {}
    }
    let price = price.parse::<NonZeroU32>().ok()?;
    let case = match (mode.as_str(), rest) {
        ("--settled", []) => Case::Settled,
        ("--unpaid", []) => Case::Unpaid,
        ("--pending-planting", []) => Case::PendingPlanting,
        _ => {
            let (sale, terms) = match (mode.as_str(), rest) {
                ("--schedule", _) => (Sale::Fixed, rest),
                ("--impact", [volume, terms @ ..]) => (Sale::Impact(volume.parse().ok()?), terms),
                ("--clear", _) => {
                    let (offer, terms) = rest.split_at_checked(6)?;
                    (Sale::Clearing(clearing::Offer::parse(price, offer)?), terms)
                }
                ("--fleet", [trucks, queue, terms @ ..]) => {
                    let first = fleet::Shift::parse(1, trucks, queue)?;
                    let (terms, extra) = terms.split_at_checked(3)?;
                    let pickup = match extra {
                        [] => None,
                        [flag, day, count, wait, paid, options @ ..] if flag == "--return" => {
                            let pine_degrade = match options {
                                [] => false,
                                [option] if option == "--pine-degrade" => true,
                                _ => return None,
                            };
                            let day = day.parse().ok().filter(|d| (2..730).contains(d))?;
                            let paid = payment_day(paid)?;
                            if paid.is_some_and(|d| d < day) {
                                return None;
                            }
                            Some(fleet::Return {
                                shift: fleet::Shift::parse(day, count, wait)?,
                                paid,
                                pine_degrade,
                            })
                        }
                        _ => return None,
                    };
                    (Sale::Fleet { first, pickup }, terms)
                }
                _ => return None,
            };
            let [bps, first, second] = terms else {
                return None;
            };
            Case::Schedule {
                annual_bps: bps.parse().ok().filter(|r| *r <= 10_000)?,
                days: [payment_day(first)?, payment_day(second)?],
                sale,
            }
        }
    };
    Some(Request::Single { case, price })
}

fn bounds(interval: &ScoreEnclosure) -> Value {
    obj([
        ("lower", Value::Int(interval.lower.mantissa)),
        ("upper", Value::Int(interval.upper.mantissa)),
    ])
}

fn present(interval: Option<&DiscountedInterval>) -> Value {
    interval.map_or(Value::Null, |v| bounds(v.enclosure()))
}

fn arm(value: &EpisodeValueReport, compliant: bool) -> Value {
    let operating = value.operating();
    let inventory = operating.terminal_inventory();
    let stand = &inventory.stands[0];
    obj([
        ("policy", operating.policy().to_value()),
        ("report", value.digest().to_value()),
        ("operating_cents", bounds(operating.operating_enclosure())),
        ("forest_cents", present(value.mark_pv())),
        ("provision_cents", bounds(value.known_liability_pv())),
        ("total_cents", present(value.total())),
        ("ending_trees_per_acre", stand.trees_per_acre.to_value()),
        (
            "management_age_years",
            Value::Int(i128::from(stand.management_age_y)),
        ),
        (
            "unsold_lots",
            Value::Int(inventory.unsold_wood.len() as i128),
        ),
        (
            "open_invoices",
            Value::Int(inventory.receivables.len() as i128),
        ),
        (
            "planting_pending",
            Value::Bool(value.obligations().iter().any(|d| d.outstanding)),
        ),
        ("supplied_requirements_met", Value::Bool(compliant)),
    ])
}

enum Quote {
    Fixed(u32),
    Clearing(Option<u32>),
    Mills(Option<fforest_market::value::stand_cash::PropertyFunding>),
}

// Report the accepted quantity and actual settlement from the contract replay.
// A due date is never a substitute for payment.
fn sales(run: &GuardedRun, quote: &Quote) -> Result<Value, Box<dyn Error>> {
    let mut rows = Vec::new();
    for contract in &run.cash.cash {
        let [invoice] = contract.invoices() else {
            return Err("expected one invoice per delivery".into());
        };
        let InvoiceBasis::Measured { quantity, .. } = invoice.basis() else {
            return Err("expected a measured delivery".into());
        };
        let (label, scale) = match quote {
            Quote::Fixed(_) | Quote::Mills(_) => ("tonnes", 0),
            Quote::Clearing(_) => ("kg", 3),
        };
        let amount = quantity
            .to_exact(
                scale,
                None,
                &run.cash.market.units,
                &mut WorkBudget::default(),
            )?
            .0
            .value();
        let paid_at = match contract.receipts() {
            [] => Value::Null,
            [payment] => payment.cash().settlement_at.to_value(),
            _ => return Err("expected at most one payment per delivery".into()),
        };
        let mut fields = vec![
            ("invoice", invoice.invoice().to_value()),
            (label, Value::Int(amount.mantissa)),
            ("invoiced_cents", Value::Int(invoice.gross().mantissa)),
            (
                "received_cents",
                Value::Int(contract.totals().actual_cash.mantissa),
            ),
            ("open_cents", Value::Int(invoice.open_principal().mantissa)),
            ("issued_at", invoice.issued_at().to_value()),
            ("due_at", invoice.due_at().to_value()),
            ("paid_at", paid_at),
        ];
        if matches!(quote, Quote::Mills(_)) {
            let exit = run
                .cash
                .custody
                .exits()
                .iter()
                .find(|e| e.event() == invoice.operational_source())
                .ok_or("sale lacks a custody exit")?;
            let [source] = exit.lot().cohorts() else {
                return Err("expected a single harvest origin".into());
            };
            fields.extend([
                ("mill", Value::str(exit.route().to.as_str())),
                ("route", exit.route().digest.to_value()),
                ("origin", source.origin().to_value()),
                (
                    "cents_per_tonne",
                    Value::Int(invoice.gross().mantissa / amount.mantissa),
                ),
            ]);
        }
        rows.push(obj(fields));
    }
    Ok(Value::Array(rows))
}

// Net the admitted cash lines before discounting so common carry cancels
// exactly. Subtracting the two outward-rounded arm enclosures loses cents.
fn operating_difference(
    pair: &PairedEpisodeValue,
    frozen: &FrozenEpisodeValuation,
    market: &fixture::market::Fixture,
) -> Result<ScoreEnclosure, Box<dyn Error>> {
    let mut flows: Vec<_> = pair
        .candidate()
        .operating()
        .cash()
        .lines()
        .iter()
        .map(|line| line.cash.clone())
        .collect();
    for line in pair.comparator().operating().cash().lines() {
        let mut flow = line.cash.clone();
        flow.amount = flow.amount.checked_neg(&market.bases, &market.currencies)?;
        flows.push(flow);
    }
    let endpoint = frozen.endpoint();
    let pv = discount(
        &flows,
        &endpoint.rate,
        &market.bases,
        &market.currencies,
        Some(&endpoint.rounding),
        DEFAULT_WORK_LIMIT,
    )?;
    Ok(discounted_enclosure(
        &pv,
        &market.bases,
        &market.currencies,
        &mut WorkBudget::default(),
    )?)
}

fn compare(request: Request) -> Result<Value, Box<dyn Error>> {
    let (case, price) = match request {
        Request::Mills(market) => return market.evaluate(),
        Request::BidFloor(terms) => return terms.evaluate(),
        Request::Single { case, price } => (case, price.get()),
    };
    let pending = case == Case::PendingPlanting;
    // The pair must share its opening setup, including the planting deadline.
    let deadline = if pending { 2_000 } else { 366 };
    let (annual_bps, days, sale) = match case {
        Case::Schedule {
            annual_bps,
            days,
            sale,
        } => (Some(annual_bps), days, sale),
        Case::Unpaid => (None, [None; 2], Sale::Fixed),
        Case::Settled | Case::PendingPlanting => (None, [Some(61); 2], Sale::Fixed),
    };
    let rate = Ratio::new(i64::from(annual_bps.unwrap_or(0)), 10_000)?;
    let hold = GuardedRun::with_sale(false, false, deadline, price, [None; 2], rate);
    let frozen = hold.frozen(true);
    let mut harvest = GuardedRun::before_sale(true, !pending, deadline, rate);
    if let (Sale::Clearing(offer), Some(bps)) = (sale, annual_bps) {
        return offer.evaluate(harvest, &hold, &frozen, bps, days);
    }
    if let Sale::Fleet { first, pickup } = sale {
        let haul = fleet::deliver(&mut harvest.cash, price, days, first, pickup)?;
        let (comparison, _) = report(&harvest, &hold, &frozen, Quote::Fixed(price), annual_bps)?;
        return Ok(obj([("haul", haul), ("comparison", comparison)]));
    }
    guarded::sell_lots(&mut harvest.cash, price, days);
    if let (Sale::Impact(volume), Some(bps)) = (sale, annual_bps) {
        return impact::evaluate(harvest, &hold, &frozen, price, volume, bps, days);
    }
    Ok(report(&harvest, &hold, &frozen, Quote::Fixed(price), annual_bps)?.0)
}

fn report(
    harvest: &GuardedRun,
    hold: &GuardedRun,
    frozen: &FrozenEpisodeValuation,
    quote: Quote,
    annual_bps: Option<u16>,
) -> Result<(Value, &'static str), Box<dyn Error>> {
    let pair = guarded_pair(harvest, hold, frozen)?;
    let operating = operating_difference(&pair, frozen, &harvest.cash.market)?;
    let a = pair
        .candidate_requirements()
        .ok_or("missing harvest audit")?;
    let b = pair.comparator_requirements().ok_or("missing hold audit")?;
    // The paired kernel accounts for common handoffs and rounds only once.
    // Neither an invoice nor a priced planting provision qualifies a result.
    let qualified = pair.compliant_contrast();
    let outcome = match qualified.map(DiscountedInterval::enclosure) {
        Some(v) if v.lower.mantissa > 0 => "harvest",
        Some(v) if v.upper.mantissa < 0 => "hold",
        Some(_) => "overlap",
        None if !a.is_compliant() || !b.is_compliant() => "requirements_unresolved",
        None => "value_incomplete",
    };
    let price = match quote {
        Quote::Fixed(n) | Quote::Clearing(Some(n)) => Value::Int(i128::from(n)),
        Quote::Clearing(None) | Quote::Mills(_) => Value::Null,
    };
    let mut fields = vec![
        ("cents_per_tonne", price),
        ("sales", sales(harvest, &quote)?),
        ("harvest", arm(pair.candidate(), a.is_compliant())),
        ("hold", arm(pair.comparator(), b.is_compliant())),
        ("operating_difference_cents", bounds(&operating)),
        ("guarded_difference_cents", present(qualified)),
        ("outcome", Value::str(outcome)),
        ("valuation", frozen.digest().to_value()),
        ("paired_report", pair.digest().to_value()),
    ];
    if let Quote::Mills(Some(funds)) = quote {
        fields.push(("funding", mills::funding(&pair, funds, outcome)?));
    }
    if let Some(annual_bps) = annual_bps {
        fields.extend([
            ("scope", Value::str("synthetic 20-acre property, USD cents")),
            ("annual_bps", Value::Int(i128::from(annual_bps))),
            ("discount", frozen.endpoint().rate.to_value()),
        ]);
    } else {
        fields.push((
            "scope",
            Value::str("synthetic 20-acre property, USD cents, zero discount"),
        ));
    }
    Ok((obj(fields), outcome))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::canonical::encode;

    fn run(mode: &str, price: u32) -> Value {
        compare(parse(&[mode.to_owned(), price.to_string()]).unwrap()).unwrap()
    }

    fn interval(lo: i128, hi: i128) -> Value {
        obj([("lower", Value::Int(lo)), ("upper", Value::Int(hi))])
    }

    fn schedule(rate: &str, first: &str, second: &str) -> Value {
        let args = ["--schedule", "300", rate, first, second].map(String::from);
        compare(parse(&args).unwrap()).unwrap()
    }

    fn scenario(args: &str) -> Value {
        let args = args
            .split_whitespace()
            .map(String::from)
            .collect::<Vec<_>>();
        compare(parse(&args).unwrap()).unwrap()
    }

    #[test]
    fn one_more_queue_minute_can_strand_part_of_the_second_lot() {
        let full = scenario("--fleet 300 43 10 1000 61 61");
        let limited = scenario("--fleet 300 43 11 1000 61 61");
        assert_eq!(full.get("comparison"), Some(&schedule("1000", "61", "61")));
        let a = full.get("haul").unwrap();
        let b = limited.get("haul").unwrap();
        assert_eq!(a.get("ingress"), b.get("ingress"));
        assert_ne!(a.get("custody"), b.get("custody"));
        for (h, trips, min, cap, sent) in [(a, 3, 43, 3225, 3200), (b, 2, 64, 2150, 2150)] {
            for (k, v) in [
                ("trips_per_truck", trips),
                ("minimum_trucks_for_cut", min),
                ("capacity_tonnes", cap),
                ("unused_tonnes", cap - sent),
                ("delivered_tonnes", sent),
                ("unsold_tonnes", 3200 - sent),
            ] {
                assert_eq!(h.get(k), Some(&Value::Int(v)), "{k}");
            }
        }
        let remaining = b.get("on_hand").unwrap().as_array().unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].get("tonnes"), Some(&Value::Int(1050)));
        assert_ne!(remaining[0].get("origin"), remaining[0].get("lot"));
        assert_eq!(
            remaining[0].get("cut_at"),
            Some(&fixture::day(0).to_value())
        );
        let comparison = limited.get("comparison").unwrap();
        let sold = comparison.get("sales").unwrap().as_array().unwrap();
        assert_eq!(sold.len(), 2);
        assert_eq!(sold[0].get("received_cents"), Some(&Value::Int(480000)));
        assert_eq!(sold[1].get("received_cents"), Some(&Value::Int(165000)));
        assert_eq!(
            comparison.get("outcome"),
            Some(&Value::str("value_incomplete"))
        );
        assert_eq!(
            comparison.get("guarded_difference_cents"),
            Some(&Value::Null)
        );
    }

    #[test]
    fn a_truck_slot_never_creates_an_invoice_for_undelivered_wood() {
        for (trucks, queue, tonnes, unsold, bills) in [
            (0, 0, 0, 2, 0),
            (43, 331, 0, 2, 0),
            (1, 330, 25, 2, 1),
            (32, 11, 1600, 1, 1),
            (33, 11, 1650, 1, 2),
        ] {
            let args = format!("--fleet 300 {trucks} {queue} 0 open 730");
            let out = scenario(&args);
            let haul = out.get("haul").unwrap();
            assert_eq!(haul.get("delivered_tonnes"), Some(&Value::Int(tonnes)));
            if queue == 331 {
                assert_eq!(haul.get("minimum_trucks_for_cut"), Some(&Value::Null));
            }
            let pair = out.get("comparison").unwrap();
            let cut = pair.get("harvest").unwrap();
            assert_eq!(cut.get("unsold_lots"), Some(&Value::Int(unsold)));
            assert_eq!(cut.get("total_cents"), Some(&Value::Null));
            let sales = pair.get("sales").unwrap().as_array().unwrap();
            assert_eq!(sales.len(), bills);
            let paid = (tonnes - 1600).max(0) * 300;
            assert_eq!(
                pair.get("operating_difference_cents"),
                Some(&interval(paid - 700000, paid - 700000))
            );
            if let Some(first) = sales.first() {
                assert_eq!(
                    first.get("open_cents"),
                    Some(&Value::Int(tonnes.min(1600) * 300))
                );
            }
            if let Some(second) = sales.get(1) {
                assert_eq!(second.get("paid_at"), Some(&fixture::day(730).to_value()));
            }
        }
    }

    #[test]
    fn changing_payment_time_keeps_the_same_physical_replay() {
        let first = scenario("--fleet 300 33 11 1000 61 open");
        let second = scenario("--fleet 300 33 11 1000 730 61");
        assert_eq!(first.get("haul"), second.get("haul"));
        assert_ne!(first.get("comparison"), second.get("comparison"));
        assert_eq!(first, scenario("--fleet 300 33 11 1000 61 open"));
        let huge = scenario("--fleet 300 4294967295 0 1000 61 open");
        assert_eq!(
            huge.get("comparison"),
            Some(&schedule("1000", "61", "open"))
        );
    }

    #[test]
    fn return_collects_exact_remainder_without_rewriting_the_first_invoices() {
        let args = "--fleet 300 43 11 1000 61 61";
        let one = scenario(args);
        let both = format!("{args} --return 2 14 10 62");
        let two = scenario(&both);
        assert_eq!(two, scenario(&both));
        let haul = two.get("haul").unwrap();
        let shifts = haul.get("shifts").unwrap().as_array().unwrap();
        assert_eq!(shifts.len(), 2);
        assert_eq!(
            shifts[0].get("on_hand"),
            one.get("haul").unwrap().get("on_hand")
        );
        for (k, expected) in [
            ("opening_tonnes", 1050),
            ("minimum_trucks_for_balance", 14),
            ("unused_tonnes", 0),
        ] {
            assert_eq!(shifts[1].get(k), Some(&Value::Int(expected)));
        }
        assert_eq!(haul.get("delivered_tonnes"), Some(&Value::Int(3200)));
        assert_eq!(haul.get("unsold_tonnes"), Some(&Value::Int(0)));
        let pair = two.get("comparison").unwrap();
        let sales = pair.get("sales").unwrap().as_array().unwrap();
        assert_eq!(sales.len(), 3);
        assert_eq!(
            &sales[..2],
            one.get("comparison")
                .unwrap()
                .get("sales")
                .unwrap()
                .as_array()
                .unwrap()
        );
        assert_eq!(sales[2].get("tonnes"), Some(&Value::Int(1050)));
        assert_eq!(sales[2].get("issued_at"), Some(&fixture::day(2).to_value()));
        assert_eq!(sales[2].get("due_at"), Some(&fixture::day(62).to_value()));
        assert_eq!(sales[2].get("received_cents"), Some(&Value::Int(315000)));
        assert_eq!(
            pair.get("guarded_difference_cents"),
            Some(&interval(43922, 97477))
        );
    }

    #[test]
    fn a_second_split_keeps_the_original_cohort_and_cut_date() {
        let result = scenario("--fleet 300 1 10 0 61 61 --return 31 1 11 91");
        let haul = result.get("haul").unwrap();
        let shifts = haul.get("shifts").unwrap().as_array().unwrap();
        let mut remainders = Vec::new();
        for (shift, remaining) in shifts.iter().zip([1525, 1475]) {
            let stock = shift.get("on_hand").unwrap().as_array().unwrap();
            assert_eq!(stock.len(), 2);
            let rest = stock
                .iter()
                .find(|l| l.get("tonnes") == Some(&Value::Int(remaining)))
                .unwrap();
            assert_eq!(rest.get("cut_at"), Some(&fixture::day(0).to_value()));
            remainders.push(rest);
        }
        assert_eq!(remainders[0].get("origin"), remainders[1].get("origin"));
        assert_ne!(remainders[0].get("lot"), remainders[1].get("lot"));
        let pair = result.get("comparison").unwrap();
        assert_eq!(
            pair.get("operating_difference_cents"),
            Some(&interval(-662500, -662500))
        );
        assert_eq!(pair.get("guarded_difference_cents"), Some(&Value::Null));
    }

    #[test]
    fn return_cash_is_separate_even_when_collection_crosses_both_origins() {
        let args = "--fleet 300 1 10 1000 61 open --return";
        for (when, paid, outcome, bounds) in [
            (2, 62, "harvest", interval(43762, 97317)),
            (188, 248, "harvest", interval(30, 53585)),
            (189, 249, "overlap", interval(-199, 53356)),
            (250, 310, "overlap", interval(-14081, 39473)),
            (428, 488, "overlap", interval(-53348, 206)),
            (429, 489, "hold", interval(-53564, -9)),
            (500, 560, "hold", interval(-68720, -15166)),
        ] {
            let result = scenario(&format!("{args} {when} 42 10 {paid}"));
            let pair = result.get("comparison").unwrap();
            let sales = pair.get("sales").unwrap().as_array().unwrap();
            assert_eq!(sales.len(), 3);
            for (sale, amount) in sales.iter().zip([75, 1525, 1600]) {
                assert_eq!(sale.get("tonnes"), Some(&Value::Int(amount)));
            }
            assert_eq!(pair.get("guarded_difference_cents"), Some(&bounds));
            assert_eq!(pair.get("outcome"), Some(&Value::str(outcome)));
        }
        let unpaid = scenario(&format!("{args} 2 42 10 open"));
        let pair = unpaid.get("comparison").unwrap();
        assert_eq!(
            pair.get("harvest").unwrap().get("open_invoices"),
            Some(&Value::Int(2))
        );
        assert_eq!(pair.get("outcome"), Some(&Value::str("value_incomplete")));
    }

    #[test]
    fn an_empty_shift_neither_duplicates_nor_settles_sales() {
        for (first, later) in [
            ("43 11", "2 0 10 62"),
            ("43 11", "2 100 331 62"),
            ("43 10", "729 100 10 open"),
        ] {
            let args = format!("--fleet 300 {first} 1000 open 61");
            let one = scenario(&args);
            let two = scenario(&format!("{args} --return {later}"));
            assert_eq!(one.get("comparison"), two.get("comparison"));
        }
        let delayed = scenario("--fleet 300 0 0 0 open open --return 729 43 0 730");
        let pair = delayed.get("comparison").unwrap();
        assert_eq!(
            pair.get("operating_difference_cents"),
            Some(&interval(260000, 260000))
        );
        let sales = pair.get("sales").unwrap().as_array().unwrap();
        assert_eq!(sales.len(), 2);
        for row in sales {
            assert_eq!(row.get("due_at"), Some(&fixture::day(789).to_value()));
            assert_eq!(row.get("paid_at"), Some(&fixture::day(730).to_value()));
        }
    }

    #[test]
    fn impact_reverses_the_decision_through_both_actual_invoices() {
        let result = scenario("--impact 300 25600 1000 61 61");
        assert_eq!(result.get("ranking_reversal"), Some(&Value::Bool(true)));
        assert_eq!(result.get("delta_share"), Some(&Value::str("1/8")));
        let rows = result.get("members").unwrap().as_array().unwrap();
        assert_eq!(rows.len(), 5);
        // 3,200 tonnes over a 25,600 tonne basket. The last price is
        // exactly 262.5 cents, rounded once at contract entry to 262.
        for (row, (cents, winner)) in rows.iter().zip([
            (300, "harvest"),
            (296, "harvest"),
            (291, "harvest"),
            (281, "overlap"),
            (262, "hold"),
        ]) {
            assert_eq!(row.get("cents_per_tonne"), Some(&Value::Int(cents)));
            assert_eq!(row.get("outcome"), Some(&Value::str(winner)));
            let direct = scenario(&format!("--schedule {cents} 1000 61 61"));
            assert_eq!(row.get("comparison"), Some(&direct));
        }
        assert_eq!(
            rows[4].get("exact_usd_per_tonne"),
            Some(&Value::str("21/8"))
        );
    }

    #[test]
    fn late_and_open_payments_do_not_remove_wood_from_the_basket() {
        let settled = scenario("--impact 300 25600 1000 730 730");
        let unpaid = scenario("--impact 300 25600 1000 open 730");
        assert_eq!(settled.get("ranking_reversal"), Some(&Value::Bool(false)));
        assert_eq!(unpaid.get("ranking_reversal"), Some(&Value::Null));
        assert_eq!(
            settled.get("world_condition_id"),
            unpaid.get("world_condition_id")
        );
        assert_eq!(settled.get("inputs"), unpaid.get("inputs"));
        for row in unpaid.get("members").unwrap().as_array().unwrap() {
            assert_eq!(row.get("outcome"), Some(&Value::str("value_incomplete")));
            let result = row.get("comparison").unwrap();
            assert_eq!(result.get("guarded_difference_cents"), Some(&Value::Null));
            let sales = result.get("sales").unwrap().as_array().unwrap();
            assert_eq!(sales[0].get("paid_at"), Some(&Value::Null));
            assert_eq!(sales[1].get("paid_at"), Some(&fixture::day(730).to_value()));
        }
    }

    #[test]
    fn price_floor_and_half_cent_do_not_create_a_paid_sale() {
        let result = scenario("--impact 1 3200 0 1 1");
        assert_eq!(result.get("ranking_reversal"), Some(&Value::Null));
        let rows = result.get("members").unwrap().as_array().unwrap();
        assert_eq!(
            rows[3].get("exact_usd_per_tonne"),
            Some(&Value::str("1/200"))
        );
        assert_eq!(rows[4].get("exact_usd_per_tonne"), Some(&Value::str("0/1")));
        for row in &rows[3..] {
            assert_eq!(row.get("outcome"), Some(&Value::str("no_positive_quote")));
            assert_eq!(row.get("comparison"), Some(&Value::Null));
        }
    }

    #[test]
    fn settlement_dates_alone_can_reverse_the_guarded_decision() {
        // Independent whole-property cents at 10%. For days d and e, operating
        // difference = 480000 * (1.1^(-d/365) + 1.1^(-e/365)) - 700000.
        // Add [-243000, -178200] / 1.1^2 before rounding outwards once.
        let early = schedule("1000", "61", "61");
        let split = schedule("1000", "61", "730");
        let late = schedule("1000", "730", "730");
        for (result, cash, total, outcome) in [
            (
                &early,
                interval(244_829, 244_830),
                interval(44_003, 97_558),
                "harvest",
            ),
            (
                &split,
                interval(169_109, 169_110),
                interval(-31_718, 21_837),
                "overlap",
            ),
            (
                &late,
                interval(93_388, 93_389),
                interval(-107_439, -53_884),
                "hold",
            ),
        ] {
            assert_eq!(result.get("operating_difference_cents"), Some(&cash));
            assert_eq!(result.get("guarded_difference_cents"), Some(&total));
            assert_eq!(result.get("outcome"), Some(&Value::str(outcome)));
            assert_eq!(result.get("valuation"), early.get("valuation"));
            for (sale, original) in result
                .get("sales")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .zip(early.get("sales").unwrap().as_array().unwrap())
            {
                assert_eq!(sale.get("due_at"), Some(&fixture::day(61).to_value()));
                assert_eq!(sale.get("received_cents"), Some(&Value::Int(480_000)));
                assert_eq!(sale.get("invoice"), original.get("invoice"));
            }
        }
        assert_ne!(early.get("paired_report"), late.get("paired_report"));
        let sales = split.get("sales").unwrap().as_array().unwrap();
        assert_eq!(sales[0].get("paid_at"), Some(&fixture::day(61).to_value()));
        assert_eq!(sales[1].get("paid_at"), Some(&fixture::day(730).to_value()));
    }

    #[test]
    fn one_open_invoice_withholds_the_pair_in_either_position() {
        for (first, second, open) in [("open", "1", 0), ("1", "open", 1)] {
            let report = schedule("0", first, second);
            let sales = report.get("sales").unwrap().as_array().unwrap();
            assert_eq!(sales[open].get("paid_at"), Some(&Value::Null));
            assert_eq!(sales[open].get("open_cents"), Some(&Value::Int(480_000)));
            assert_eq!(
                sales[1 - open].get("paid_at"),
                Some(&fixture::day(1).to_value())
            );
            let cut = report.get("harvest").unwrap();
            assert_eq!(cut.get("open_invoices"), Some(&Value::Int(1)));
            assert_eq!(
                cut.get("operating_cents"),
                Some(&interval(-290_000, -290_000))
            );
            assert_eq!(cut.get("total_cents"), Some(&Value::Null));
            assert_eq!(report.get("guarded_difference_cents"), Some(&Value::Null));
            assert_eq!(report.get("outcome"), Some(&Value::str("value_incomplete")));
        }
    }

    #[test]
    fn explicit_zero_rate_reproduces_each_original_report() {
        for (mode, day) in [("--settled", "61"), ("--unpaid", "open")] {
            let original = run(mode, 300);
            let explicit = schedule("0", day, day);
            for key in [
                "paired_report",
                "valuation",
                "sales",
                "harvest",
                "hold",
                "outcome",
            ] {
                assert_eq!(explicit.get(key), original.get(key), "{key}");
            }
        }
    }

    #[test]
    fn both_sales_settle_but_retained_forest_reverses_the_cash_ranking() {
        let result = run("--settled", 230);
        let sales = result.get("sales").unwrap().as_array().unwrap();
        assert_eq!(sales.len(), 2);
        assert_ne!(sales[0].get("invoice"), sales[1].get("invoice"));
        for sale in sales {
            assert_eq!(sale.get("tonnes"), Some(&Value::Int(1_600)));
            assert_eq!(sale.get("received_cents"), Some(&Value::Int(368_000)));
            assert_eq!(sale.get("open_cents"), Some(&Value::Int(0)));
            assert_eq!(sale.get("paid_at"), sale.get("due_at"));
        }
        let cut = result.get("harvest").unwrap();
        assert_eq!(cut.get("unsold_lots"), Some(&Value::Int(0)));
        assert_eq!(cut.get("forest_cents"), Some(&interval(16_200, 81_000)));
        assert_eq!(cut.get("total_cents"), Some(&interval(-17_800, 47_000)));
        assert_eq!(
            result.get("hold").unwrap().get("total_cents"),
            Some(&interval(189_200, 189_200))
        );
        assert_eq!(
            result.get("operating_difference_cents"),
            Some(&interval(36_000, 36_000))
        );
        assert_eq!(
            result.get("guarded_difference_cents"),
            Some(&interval(-207_000, -142_200))
        );
        assert_eq!(result.get("outcome"), Some(&Value::str("hold")));
        assert_eq!(
            encode(&result).unwrap(),
            encode(&run("--settled", 230)).unwrap()
        );
    }

    #[test]
    fn price_changes_the_ranking_with_fixed_policies_stock_and_hold_value() {
        let base = run("--settled", 1);
        for (price, outcome) in [
            (274, "hold"),
            (275, "overlap"),
            (294, "overlap"),
            (295, "harvest"),
            (u32::MAX, "harvest"),
        ] {
            let result = run("--settled", price);
            assert_eq!(result.get("valuation"), base.get("valuation"));
            // Report digests include remaining work. The two arms share a
            // budget, and a larger invoice can cost more to encode.
            for arm in ["harvest", "hold"] {
                let expected = base.get(arm).unwrap();
                let actual = result.get(arm).unwrap();
                for (key, value) in expected.as_object().unwrap() {
                    if key == "report"
                        || (arm == "harvest"
                            && matches!(key.as_str(), "operating_cents" | "total_cents"))
                    {
                        continue;
                    }
                    assert_eq!(actual.get(key), Some(value), "{arm}.{key} at {price}");
                }
            }
            let receipts = i128::from(price) * 3_200;
            assert_eq!(
                result.get("guarded_difference_cents"),
                Some(&interval(receipts - 943_000, receipts - 878_200))
            );
            assert_eq!(result.get("outcome"), Some(&Value::str(outcome)));
        }
    }

    #[test]
    fn overdue_invoices_do_not_become_cash() {
        let result = run("--unpaid", 10_000);
        let cut = result.get("harvest").unwrap();
        assert_eq!(cut.get("open_invoices"), Some(&Value::Int(2)));
        assert_eq!(
            cut.get("operating_cents"),
            Some(&interval(-770_000, -770_000))
        );
        assert_eq!(cut.get("total_cents"), Some(&Value::Null));
        assert_eq!(result.get("guarded_difference_cents"), Some(&Value::Null));
        assert_eq!(result.get("outcome"), Some(&Value::str("value_incomplete")));
        for sale in result.get("sales").unwrap().as_array().unwrap() {
            assert_eq!(sale.get("received_cents"), Some(&Value::Int(0)));
            assert_eq!(sale.get("open_cents"), Some(&Value::Int(16_000_000)));
            assert_eq!(sale.get("paid_at"), Some(&Value::Null));
        }
    }

    #[test]
    fn providing_for_an_open_duty_does_not_satisfy_it() {
        let result = run("--pending-planting", 10_000);
        let cut = result.get("harvest").unwrap();
        assert_eq!(cut.get("planting_pending"), Some(&Value::Bool(true)));
        assert_eq!(
            cut.get("provision_cents"),
            Some(&interval(200_000, 200_000))
        );
        assert_eq!(
            cut.get("total_cents"),
            Some(&interval(31_230_000, 31_489_200))
        );
        assert_eq!(
            cut.get("supplied_requirements_met"),
            Some(&Value::Bool(false))
        );
        assert_eq!(result.get("guarded_difference_cents"), Some(&Value::Null));
        assert_eq!(
            result.get("outcome"),
            Some(&Value::str("requirements_unresolved"))
        );
    }

    #[test]
    fn require_one_mode_and_one_positive_whole_cent_quote() {
        assert!(parse(&[]).is_none());
        for input in [
            "--settled",
            "--settled 0",
            "--unpaid -1",
            "--settled 0.5",
            "--settled 4294967296",
            "--paid 100",
            "--settled 1 2",
            "--schedule 300 1000 61",
            "--schedule 300 1000 61 730 61",
            "--schedule 300 1000 0 61",
            "--schedule 300 1000 61 731",
            "--schedule 300 1000 61 missing",
            "--schedule 300 -1 61 61",
            "--schedule 300 10001 61 61",
            "--schedule 300 5.5 61 61",
            "--impact 300 0 1000 61 61",
            "--impact 300 25600.5 1000 61 61",
            "--impact 300 4294967296 1000 61 61",
            "--impact 300 1000 61 61",
            "--impact 300 25600 10001 61 61",
            "--impact 300 25600 1000 open 731",
            "--fleet 300 43 10 1000 61",
            "--fleet 300 43 10 1000 61 61 61",
            "--fleet 300 -1 10 1000 61 61",
            "--fleet 300 43 10.5 1000 61 61",
            "--fleet 300 4294967296 10 1000 61 61",
            "--fleet 300 43 4294967296 1000 61 61",
            "--fleet 300 1 1 0 1 1 --return 1 1 10 61",
            "--fleet 300 1 1 0 1 1 --return 730 1 10 open",
            "--fleet 300 1 1 0 1 1 --return 2 1 10 1",
            "--fleet 300 1 1 0 1 1 --return 2 1 10 731",
            "--fleet 300 1 1 0 1 1 --return 2 1 10",
            "--fleet 300 1 1 0 1 1 --return 2 -1 10 open",
            "--fleet 300 1 1 0 1 1 --return 2 1 1.5 open",
            "--schedule 300 0 61 61 --return 2 1 10 62",
            "--fleet 300 1 10 1000 61 open --pine-degrade",
            "--fleet 300 1 10 1000 61 open --return 46 42 10 106 --pine-degrade --pine-degrade",
            "--fleet 300 1 10 1000 61 open --return 46 42 10 106 --pine-degrade 1",
            "--fleet 300 1 10 1000 61 open --return 46 42 10 45 --pine-degrade",
            "--fleet 300 1 10 1000 61 open --return 46 42 10 106 --unknown",
            "--schedule 300 1000 61 61 --pine-degrade",
            "--impact 300 25600 1000 61 61 --pine-degrade",
            "--fleet 300 1 10 1000 61 open --return 730 42 10 730 --pine-degrade",
            "--fleet 300 1 1 0 1 1 --return 2 1 10 open --return 3 1 10 63",
            "--fleet 300 1 1 0 1 1 --return 2 4294967296 1 open",
            "--fleet 300 1 1 0 1 1 --return 2 1 4294967296 3",
        ] {
            let args = input
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            assert!(parse(&args).is_none(), "{input}");
        }
    }
}
