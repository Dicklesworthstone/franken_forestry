//! Supplied §19.3/§19.7 mathematical scenarios, not price forecasts or quotes.
//! cargo run -p fforest-market --example market_clearing_probe

use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, MethodEditionId, RoundingSiteId, SupportRef},
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, PriceLevel,
        Rounding, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac},
    },
    units::{Basis, ExactQty, MassGreen, MeasUnit, MeasurandId, QuantityKind, Ratio, UnitRegistry},
};
use fforest_market::market::{
    ClearOutcome, ImpactElasticityFamily, MarketContext, OwnImpact, PiecewiseCurve, PriceBasis,
    RoundedClearOutcome, WorldConditionId, own_impact, partial_eq,
};

fn fraction(value: &WideFrac) -> Result<String, Box<dyn std::error::Error>> {
    Ok(format!(
        "{}/{}",
        value.numerator().to_i128()?,
        value.denominator().to_i128()?
    ))
}

fn emit(value: Value) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", String::from_utf8(canonical::encode(&value)?)?);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let quantities = UnitRegistry::embedded()?;
    let usd = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let currencies = FaUnitScales::from_rows([(usd.clone(), 2)])?;
    let mut bases = MoneyBasisBook::default();
    let economic_basis = bases.intern(MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    })?;
    let context = MarketContext {
        quantities: &quantities,
        money_bases: &bases,
        currency_units: &currencies,
    };
    let per = PriceBasis::new(
        SupportRef(Digest32::derive(
            "market-clearing-probe",
            b"synthetic-basket",
        )),
        ExactQty::new(1, 0, MeasUnit(4)),
        MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("fixture-green-tonnes-v1")?,
            MassGreen::tags(),
        )?,
        &quantities,
        DEFAULT_WORK_LIMIT,
    )?;
    let quantity_rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 3,
        site: RoundingSiteId::new("market-probe.quantity")?,
    };
    let price_rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("market-probe.price")?,
    };
    let money =
        |cents| Money::from_minor_units(cents, usd.clone(), economic_basis, &bases, &currencies);
    let curve = |points: &[(i128, i128)]| -> Result<PiecewiseCurve, Box<dyn std::error::Error>> {
        let knots = points
            .iter()
            .map(|&(q, p)| Ok((ExactQty::new(q, 0, MeasUnit(4)), money(p)?)))
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
        Ok(PiecewiseCurve::new(
            per.clone(),
            knots,
            &context,
            DEFAULT_WORK_LIMIT,
        )?)
    };
    let s1 = curve(&[(0, 1000), (150, 2500)])?;
    let s2 = curve(&[(0, 1900), (150, 2050)])?;
    let demand = curve(&[(0, 4000), (150, 1000)])?;
    let shifted = curve(&[(0, 3600), (150, 600)])?;
    let short = curve(&[(0, 4000), (50, 3000)])?;
    let expensive = curve(&[(0, 5000), (150, 6500)])?;
    for (name, supply, demand) in [
        ("baseline_supply_a", &s1, &demand),
        ("baseline_supply_b", &s2, &demand),
        ("demand_down_4_supply_a", &s1, &shifted),
        ("demand_down_4_supply_b", &s2, &shifted),
        ("short_demand_capacity", &s1, &short),
        ("no_trade", &expensive, &demand),
    ] {
        let condition = WorldConditionId(Digest32::derive(
            "market-clearing-probe/scenario",
            name.as_bytes(),
        ));
        let result = partial_eq(supply, demand, condition, &context, DEFAULT_WORK_LIMIT)?;
        let exported = result.to_exact(
            &quantity_rounding,
            &price_rounding,
            &context,
            DEFAULT_WORK_LIMIT,
        )?;
        let exact = match result.outcome() {
            ClearOutcome::Cleared { q, p } => obj([
                ("kind", Value::str("Cleared")),
                ("quantity_tonnes", Value::str(fraction(q.fraction())?)),
                ("price_usd_per_tonne", Value::str(fraction(p.fraction())?)),
            ]),
            ClearOutcome::NoTrade { band: (lo, hi) } => obj([
                ("kind", Value::str("NoTrade")),
                ("lower_usd_per_tonne", Value::str(fraction(lo.fraction())?)),
                ("upper_usd_per_tonne", Value::str(fraction(hi.fraction())?)),
            ]),
            ClearOutcome::CapacityBound {
                q_max,
                band: (lo, hi),
            } => obj([
                ("kind", Value::str("CapacityBound")),
                ("quantity_tonnes", Value::str(fraction(q_max.fraction())?)),
                ("lower_usd_per_tonne", Value::str(fraction(lo.fraction())?)),
                ("upper_usd_per_tonne", Value::str(fraction(hi.fraction())?)),
            ]),
        };
        let rounded = match exported.outcome() {
            RoundedClearOutcome::Cleared { q, p } => {
                obj([("quantity", q.value().to_value()), ("price", p.to_value())])
            }
            RoundedClearOutcome::NoTrade { band: (lo, hi) } => obj([
                ("lower_price", lo.to_value()),
                ("upper_price", hi.to_value()),
            ]),
            RoundedClearOutcome::CapacityBound {
                q_max,
                band: (lo, hi),
            } => obj([
                ("quantity", q_max.value().to_value()),
                ("lower_price", lo.to_value()),
                ("upper_price", hi.to_value()),
            ]),
        };
        emit(obj([
            ("scenario", Value::str(name)),
            ("pricing_layer", 2_u8.to_value()),
            ("world_condition_id", condition.0.to_value()),
            ("calibration", Value::str("none")),
            ("label", Value::str("uncalibrated world condition")),
            ("exact", exact),
            ("rounded_half_even", rounded),
        ]))?;
    }
    let family = ImpactElasticityFamily::assumed(vec![
        Ratio::ZERO,
        Ratio::new(1, 10)?,
        Ratio::new(1, 4)?,
        Ratio::new(1, 2)?,
        Ratio::ONE,
    ])?;
    let impact = OwnImpact::new(
        per,
        money(2000)?,
        family,
        ExactQty::new(100, 0, MeasUnit(4)),
        ExactQty::new(100, 0, MeasUnit(4)),
        &context,
        DEFAULT_WORK_LIMIT,
    )?;
    let condition = WorldConditionId(Digest32::derive(
        "market-clearing-probe/scenario",
        b"own-impact",
    ));
    let result = own_impact(
        &impact,
        ExactQty::new(106, 0, MeasUnit(4)),
        condition,
        &context,
        DEFAULT_WORK_LIMIT,
    )?;
    for member in result.members() {
        let exported = member
            .price()
            .to_money(&price_rounding, &context, DEFAULT_WORK_LIMIT)?;
        emit(obj([
            ("scenario", Value::str("own_impact_six_percent_extra_share")),
            ("pricing_layer", 2_u8.to_value()),
            ("world_condition_id", condition.0.to_value()),
            ("calibration", Value::str("none")),
            ("label", Value::str("uncalibrated world condition")),
            ("eta", member.eta().to_value()),
            ("delta_share", Value::str(fraction(result.delta_share())?)),
            (
                "exact_usd_per_tonne",
                Value::str(fraction(member.price().fraction())?),
            ),
            ("rounded_half_even", exported.amount().to_value()),
        ]))?;
    }
    Ok(())
}
