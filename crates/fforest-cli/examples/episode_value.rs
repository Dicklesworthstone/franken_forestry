//! Reprice the two measured deliveries while keeping the physical decisions,
//! requirements and exogenous continuation table fixed across quotes.
#[path = "../../fforest-gym/examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../../fforest-gym/examples/episode_cash/guarded.rs"]
mod guarded;
use fforest_core::canonical::{Canonical, Value, obj};
use fforest_gym::score::{
    ScoreEnclosure, pair_enclosures,
    terminal::{DiscountedInterval, EpisodeValueReport},
};
use fforest_market::contracts::InvoiceBasis;
use guarded::{GuardedRun, guarded_pair};
use std::{error::Error, num::NonZeroU32};

const USAGE: &str = "episode_value MODE CENTS_PER_TONNE
For both deliveries, give a price from 1 to 4294967295 cents per tonne.
--settled pays both invoices and plants on time.
--unpaid leaves both invoices open.
--pending-planting pays both invoices and leaves planting due after handoff.
Output uses synthetic whole-property USD cents at zero discount.
Differences are harvest minus hold. Dates are Unix microseconds.";

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args == ["--help"] {
        println!("{USAGE}");
        return Ok(());
    }
    let Some(request) = parse(&args) else {
        eprintln!("{USAGE}");
        std::process::exit(2);
    };
    let result = compare(request)?;
    println!(
        "{}",
        String::from_utf8(fforest_core::canonical::encode(&result)?)?
    );
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Case {
    Settled,
    Unpaid,
    PendingPlanting,
}

struct Request {
    case: Case,
    price: NonZeroU32,
}

fn parse(args: &[String]) -> Option<Request> {
    let [mode, price] = args else { return None };
    let case = match mode.as_str() {
        "--settled" => Case::Settled,
        "--unpaid" => Case::Unpaid,
        "--pending-planting" => Case::PendingPlanting,
        _ => return None,
    };
    Some(Request {
        case,
        price: price.parse().ok()?,
    })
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

// Report the accepted quantity and actual settlement from the contract replay.
// A due date is never a substitute for payment.
fn sales(run: &GuardedRun) -> Result<Value, Box<dyn Error>> {
    let mut rows = Vec::new();
    for contract in &run.cash.cash {
        let [invoice] = contract.invoices() else {
            return Err("expected one invoice per delivery".into());
        };
        let InvoiceBasis::Measured { quantity, .. } = invoice.basis() else {
            return Err("expected a measured delivery".into());
        };
        if quantity.fraction().denominator().to_i128()? != 1 {
            return Err("the example requires whole tonnes".into());
        }
        let paid_at = match contract.receipts() {
            [] => Value::Null,
            [payment] => payment.cash().settlement_at.to_value(),
            _ => return Err("expected at most one payment per delivery".into()),
        };
        rows.push(obj([
            ("invoice", invoice.invoice().to_value()),
            (
                "tonnes",
                Value::Int(quantity.fraction().numerator().to_i128()?),
            ),
            ("invoiced_cents", Value::Int(invoice.gross().mantissa)),
            (
                "received_cents",
                Value::Int(contract.totals().actual_cash.mantissa),
            ),
            ("open_cents", Value::Int(invoice.open_principal().mantissa)),
            ("issued_at", invoice.issued_at().to_value()),
            ("due_at", invoice.due_at().to_value()),
            ("paid_at", paid_at),
        ]));
    }
    Ok(Value::Array(rows))
}

fn compare(request: Request) -> Result<Value, Box<dyn Error>> {
    let pending = request.case == Case::PendingPlanting;
    // The pair must share its opening setup, including the planting deadline.
    let deadline = if pending { 2_000 } else { 366 };
    let hold = GuardedRun::new(false, false, deadline);
    let frozen = hold.frozen(true);
    let harvest = GuardedRun::with_sale(
        true,
        !pending,
        deadline,
        request.price.get(),
        request.case != Case::Unpaid,
    );
    let pair = guarded_pair(&harvest, &hold, &frozen)?;
    let operating = pair_enclosures(
        pair.candidate().operating().operating_enclosure(),
        pair.comparator().operating().operating_enclosure(),
        &harvest.cash.market.bases,
        &harvest.cash.market.currencies,
    )?;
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
    Ok(obj([
        (
            "scope",
            Value::str("synthetic 20-acre property, USD cents, zero discount"),
        ),
        (
            "cents_per_tonne",
            Value::Int(i128::from(request.price.get())),
        ),
        ("sales", sales(&harvest)?),
        ("harvest", arm(pair.candidate(), a.is_compliant())),
        ("hold", arm(pair.comparator(), b.is_compliant())),
        ("operating_difference_cents", bounds(&operating)),
        ("guarded_difference_cents", present(qualified)),
        ("outcome", Value::str(outcome)),
        ("valuation", frozen.digest().to_value()),
        ("paired_report", pair.digest().to_value()),
    ]))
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
        ] {
            let args = input
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            assert!(parse(&args).is_none(), "{input}");
        }
    }
}
