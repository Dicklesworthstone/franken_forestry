//! §19.7 discovery stress. Only the delivered price responds to commercial
//! flow. The cutting pattern and the ending forest model stay fixed.
use super::{FrozenEpisodeValuation, GuardedRun, guarded, report};
use fforest_core::{
    canonical::{Canonical, Value, encode, obj},
    ids::{Digest32, RoundingSiteId, SupportRef},
    money::{
        Rounding, RoundingRule,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    units::{ExactQty, MeasUnit, Ratio},
};
use fforest_market::market::{
    ImpactElasticityFamily, ImpactResult, MarketContext, OwnImpact, PriceBasis, WorldConditionId,
    own_impact,
};
use std::{error::Error, num::NonZeroU32};

pub(super) fn fraction(value: &WideFrac) -> Result<Value, Box<dyn Error>> {
    Ok(Value::str(format!(
        "{}/{}",
        value.numerator().to_i128()?,
        value.denominator().to_i128()?
    )))
}

pub(super) struct Quotes {
    pub inputs: Value,
    pub impact: ImpactResult,
    pub cents: Vec<u32>,
}

/// Use the same measured ingress and the same contract rounding for a
/// forward quotation and for every trial in the inverse bid calculation.
pub(super) fn quotes(
    harvest: &GuardedRun,
    hold: &GuardedRun,
    base: u32,
    volume: NonZeroU32,
) -> Result<Quotes, Box<dyn Error>> {
    let [ingress] = harvest.cash.ingresses.as_slice() else {
        return Err("expected a single cut".into());
    };
    if !hold.cash.ingresses.is_empty() {
        return Err("holding must have zero commercial flow".into());
    }
    // The ingress is already expanded to the property. It excludes waste
    // and counts both lots, even if an invoice will still be outstanding.
    let market = &harvest.cash.market;
    let saw = market
        .products
        .named("saw")
        .ok_or("missing sawlog product")?;
    let commercial = ingress.commercial_quantity();
    if commercial.unit() != MeasUnit(4)
        || commercial.measurand() != &market.measure
        || ingress
            .lots()
            .iter()
            .any(|lot| lot.destination().product != saw.id())
    {
        return Err("impact requires sawlogs in the fixture's green tonnes".into());
    }
    let mut work = WorkBudget::default();
    let flow = commercial
        .to_exact(0, None, &market.units, &mut work)?
        .0
        .value();
    let tonnes = |n| ExactQty::new(n, 0, flow.unit);
    let context = MarketContext {
        quantities: &market.units,
        money_bases: &market.bases,
        currency_units: &market.currencies,
    };
    let basis = PriceBasis::new(
        SupportRef(Digest32::derive("episode-value/basket", b"green-sawlogs")),
        tonnes(1),
        commercial.measurand().clone(),
        &market.units,
        DEFAULT_WORK_LIMIT,
    )?;
    let family = ImpactElasticityFamily::assumed(vec![
        Ratio::ZERO,
        Ratio::new(1, 10)?,
        Ratio::new(1, 4)?,
        Ratio::new(1, 2)?,
        Ratio::ONE,
    ])?;
    let inputs = obj([
        ("ingress", ingress.digest().to_value()),
        ("base_cents_per_tonne", base.to_value()),
        ("commercial_tonnes", Value::Int(flow.mantissa)),
        ("baseline_tonnes", Value::Int(0)),
        ("basket_tonnes", volume.get().to_value()),
        (
            "eta",
            Value::Array(family.members().iter().map(Canonical::to_value).collect()),
        ),
    ]);
    let condition = WorldConditionId(Digest32::derive(
        "episode-value/own-impact",
        &encode(&inputs)?,
    ));
    let model = OwnImpact::new(
        basis,
        market.money(i128::from(base)),
        family,
        tonnes(0),
        tonnes(i128::from(volume.get())),
        &context,
        DEFAULT_WORK_LIMIT,
    )?;
    let impact = own_impact(&model, flow, condition, &context, DEFAULT_WORK_LIMIT)?;
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("episode-value.delivered-price")?,
    };
    // Export the contract rate once, before invoicing either delivery.
    let cents = impact
        .members()
        .iter()
        .map(|member| {
            let quote = member
                .price()
                .to_money(&rounding, &context, DEFAULT_WORK_LIMIT)?;
            Ok(u32::try_from(quote.amount().mantissa)?)
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
    Ok(Quotes {
        inputs,
        impact,
        cents,
    })
}

pub(super) fn evaluate(
    mut harvest: GuardedRun,
    hold: &GuardedRun,
    frozen: &FrozenEpisodeValuation,
    base: u32,
    volume: NonZeroU32,
    bps: u16,
    days: [Option<u16>; 2],
) -> Result<Value, Box<dyn Error>> {
    let Quotes {
        inputs,
        impact,
        cents,
    } = quotes(&harvest, hold, base, volume)?;
    let mut work = WorkBudget::default();
    let mut rows = Vec::new();
    let mut outcomes = Vec::new();
    for (member, cents) in impact.members().iter().zip(cents) {
        let effect = WideFrac::from_ratio(member.eta()).mul(impact.delta_share(), &mut work)?;
        let (comparison, outcome) = if cents == 0 {
            // The example requires a positive delivered quote. Do not turn
            // the model floor or a sub-cent export into a paid sale.
            (Value::Null, "no_positive_quote")
        } else {
            guarded::sell_lots(&mut harvest.cash, cents, days);
            report(
                &harvest,
                hold,
                frozen,
                super::Quote::Fixed(cents),
                Some(bps),
            )?
        };
        outcomes.push(outcome);
        rows.push(obj([
            ("eta", member.eta().to_value()),
            ("eta_times_share", fraction(&effect)?),
            ("exact_usd_per_tonne", fraction(member.price().fraction())?),
            ("cents_per_tonne", cents.to_value()),
            ("outcome", Value::str(outcome)),
            ("comparison", comparison),
        ]));
    }
    let reversal = if outcomes.contains(&"harvest") && outcomes.contains(&"hold") {
        Value::Bool(true)
    } else if outcomes
        .iter()
        .all(|s| matches!(*s, "harvest" | "hold" | "overlap"))
    {
        Value::Bool(false)
    } else {
        Value::Null
    };
    Ok(obj([
        (
            "scope",
            Value::str("synthetic 20-acre property, fixed harvest and continuation"),
        ),
        ("calibration", Value::str("none")),
        ("world_condition_id", impact.world_condition().0.to_value()),
        ("inputs", inputs),
        ("delta_share", fraction(impact.delta_share())?),
        ("rounding", Value::str("HalfEven cents per tonne")),
        ("ranking_reversal", reversal),
        ("members", Value::Array(rows)),
    ]))
}
