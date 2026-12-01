//! Run with: cargo run -p fforest-core --example money_probe
//! The USD scale is an explicit fixture, not production FA registry admission.
use fforest_core::{
    canonical,
    ids::RoundingSiteId,
    money::{
        Compounding, DatedCash, DayCount, DiscountBounds, FaUnitRef, FaUnitScales, Financing,
        Money, MoneyBasis, MoneyBasisBook, PriceLevel, RateClaim, RateSource, Rounding,
        RoundingRule, TaxBasis,
        discount::discount,
        post::{LegId, post},
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    time::ForestTime,
    units::Ratio,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let usd = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let units = FaUnitScales::from_rows([(usd.clone(), 2)])?;
    let mut bases = MoneyBasisBook::default();
    let basis = bases.intern(MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    })?;
    let rounding = Rounding {
        site: RoundingSiteId::new("money-probe.cents")?,
        rule: RoundingRule::HalfEven,
        scale: 2,
    };
    let valuation_at = ForestTime::EPOCH;
    // Act365Fixed makes this exactly 35 years, independently of leap days.
    let flows = [DatedCash {
        amount: Money::from_minor_units(100_000, usd.clone(), basis, &bases, &units)?,
        settlement_at: valuation_at
            .checked_add_days(35 * 365)
            .ok_or("fixture settlement time overflow")?,
    }];
    println!("Fixture: USD 1,000.00 at 35 years, nominal/pre-tax/unlevered, rate 1/20.");
    for (compounding, expected_cents) in [
        (Compounding::Annual, 18_129),
        (Compounding::Continuous, 17_377),
    ] {
        let rate = RateClaim {
            value: Ratio::new(1, 20)?,
            basis,
            valuation_at,
            compounding,
            day_count: DayCount::Act365Fixed,
            source: RateSource::Assumed,
        };
        let result = discount(
            &flows,
            &rate,
            &bases,
            &units,
            Some(&rounding),
            DEFAULT_WORK_LIMIT,
        )?;
        assert_eq!(result.amount.mantissa, expected_cents);
        let proof = match &result.record.bounds {
            DiscountBounds::Exact(_) => "exact rational",
            DiscountBounds::Outward { .. } => "outward enclosure",
        };
        println!(
            "{compounding:?}: USD {}.{:02}; {proof}; work {}/{}",
            result.amount.mantissa / 100,
            result.amount.mantissa % 100,
            result.record.work_used,
            result.record.work_limit,
        );
        println!("record digest: {}", result.record.digest()?);
        println!(
            "{}",
            String::from_utf8(canonical::to_bytes(&result.record)?)?
        );
    }

    // Allocate the single posted cent by exact remainder, breaking the tie by leg id.
    let half_cent = WideFrac::from_ratio(Ratio::new(1, 200)?);
    let allocation = post(
        &[(LegId(2), half_cent.clone()), (LegId(1), half_cent)],
        &usd,
        basis,
        RoundingSiteId::new("money-probe.post")?,
        &bases,
        &units,
        &mut WorkBudget::default(),
    )?;
    assert_eq!(allocation.rounding.output.mantissa, 1);
    assert_eq!(allocation.legs[&LegId(1)].mantissa, 1);
    assert_eq!(allocation.legs[&LegId(2)].mantissa, 0);
    println!("Two half-cent legs settle to one cent, assigned to leg 1.");

    // Exactly USD 1.005 is a tie; HalfEven produces 100 cents, once.
    let exact = WideFrac::from_ratio(Ratio::new(201, 200)?);
    let (amount, record) = Money::from_fraction(
        &exact,
        usd,
        basis,
        Some(&rounding),
        &bases,
        &units,
        &mut WorkBudget::default(),
    )?;
    assert_eq!(amount.mantissa, 100);
    assert_eq!(record.output, amount);
    println!(
        "Exact rounding: 201/200 USD -> {} cents (HalfEven).",
        amount.mantissa
    );
    println!("{}", String::from_utf8(canonical::to_bytes(&record)?)?);
    Ok(())
}
