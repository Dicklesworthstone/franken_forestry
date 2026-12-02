//! Run: cargo run -p fforest-market --example timing_probe
//! Supplied mathematical scenarios only; no fitted prices or growth.

use fforest_claim::EvidenceClass;
use fforest_core::{
    ids::{Digest32, EvidenceRef, MethodEditionId, RoundingSiteId, SupportRef},
    money::{
        Compounding, DayCount, FaUnitRef, FaUnitScales, Financing, Money,
        MoneyBasis, MoneyBasisBook, PriceLevel, RateClaim, RateSource, Rounding,
        RoundingRule, TaxBasis, wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    },
    time::ForestTime,
    units::{
        Basis, BasisSet, ExactQty, MassGreen, MeasUnit, MeasurandId,
        MeasuredQty, QuantityKind, Ratio, UnitRegistry,
    },
};
use fforest_market::{
    market::{MarketContext, WorldConditionId},
    value::{
        BareContinuation, Carry, CashBasis, CashDenominator, FiniteHarvestTimingRequest,
        OneStepTimingRequest, PriceTransition, TimingBasis, TimingPriceState, TimingYear,
        ValuationEvidence, finite_harvest_timing, one_step_timing,
    },
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let id = |n: u8| Digest32::derive("timing-probe", &[n]);
    let quantities = UnitRegistry::embedded()?;
    let usd = FaUnitRef { code: "USD".into(), version: 0 };
    let currencies = FaUnitScales::from_rows([(usd.clone(), 2)])?;
    let mut bases = MoneyBasisBook::default();
    let basis = bases.intern(MoneyBasis {
        level: PriceLevel::Nominal, tax: TaxBasis::PreTax, financing: Financing::Unlevered,
    })?;
    let context = MarketContext {
        quantities: &quantities, money_bases: &bases, currency_units: &currencies,
    };
    let money = |cents| Money::from_minor_units(cents, usd.clone(), basis, &bases, &currencies).unwrap();
    let measurand = MeasurandId::new(
        QuantityKind::Mass, MethodEditionId::new("supplied-green-tonnes-v1")?, MassGreen::tags(),
    )?;
    let quantity = |tonnes| MeasuredQty::from_exact(
        ExactQty::new(tonnes, 0, MeasUnit(4)), measurand.clone(), &quantities,
        &mut WorkBudget::default(),
    ).unwrap();
    let per = quantity(1);
    let cash_per = CashDenominator::new(
        MeasurandId::new(QuantityKind::Area, MethodEditionId::new("supplied-acre-v1")?, BasisSet::new())?,
        quantities.bind_exact(ExactQty::new(1, 0, MeasUnit(9)), BasisSet::new())?,
    )?;
    let evidence = ValuationEvidence {
        cash_basis: CashBasis { support: SupportRef(id(1)), per: Some(cash_per) },
        cash: EvidenceRef { digest: id(2) }, cash_class: EvidenceClass::Assumed,
        rate: EvidenceRef { digest: id(3) }, rate_class: EvidenceClass::Assumed,
    };
    let mut rate = RateClaim {
        value: Ratio::new(1, 20)?, basis, valuation_at: ForestTime::EPOCH,
        compounding: Compounding::Annual, day_count: DayCount::Act365Fixed,
        source: RateSource::Assumed,
    };
    let rounding = Rounding {
        site: RoundingSiteId::new("timing-probe.cents")?,
        rule: RoundingRule::HalfEven, scale: 2,
    };
    let carry = Carry::Included { annual: money(3500) };
    let bare = money(-26_315);
    for price in [1800, 2500] {
        let result = one_step_timing(&OneStepTimingRequest {
            basis: TimingBasis {
                condition: WorldConditionId(id(4)), price_per: &per,
                bare: BareContinuation::Supplied(&bare), carry: &carry,
                rate: &rate, provenance: &evidence,
            },
            yield_now: &quantity(100), yield_next: &quantity(104),
            current_price: &money(price), mean_anchor: &money(2150),
            persistence: Ratio::new(3, 10)?,
        }, &context, DEFAULT_WORK_LIMIT)?;
        let cut = result.cut().round(&rounding, &bases, &currencies, DEFAULT_WORK_LIMIT)?.0.mantissa;
        let wait = result.wait().round(&rounding, &bases, &currencies, DEFAULT_WORK_LIMIT)?.0.mantissa;
        let threshold = result.threshold().unwrap()
            .round(&rounding, &context, DEFAULT_WORK_LIMIT)?.0.mantissa;
        println!("{{\"case\":\"plan-one-step\",\"price_usd_cents_per_tonne\":{price},\"cut_usd_cents_per_acre\":{cut},\"wait_usd_cents_per_acre\":{wait},\"break_even_usd_cents_per_tonne\":{threshold},\"decision\":\"{:?}\",\"calibration\":\"NotCalibrated\"}}", result.decision());
    }

    // Finite, fully observed scenario: holding at low prices and cutting at
    // high prices can beat committing to an age at the opening observation.
    rate.value = Ratio::new(0, 1)?;
    let bare = money(0);
    let carry = Carry::Excluded;
    let states = [
        TimingPriceState { id: id(10), price: money(1000) },
        TimingPriceState { id: id(11), price: money(2000) },
    ];
    let transitions: Vec<_> = [10, 11].into_iter().flat_map(|from| {
        [10, 11].into_iter().map(move |to| PriceTransition {
            from: id(from), to: id(to), probability: Ratio::new(1, 2).unwrap(),
        })
    }).collect();
    let years: Vec<_> = [25, 26, 27].into_iter().map(|age| TimingYear {
        age, yield_quantity: quantity(1),
    }).collect();
    let result = finite_harvest_timing(&FiniteHarvestTimingRequest {
        basis: TimingBasis {
            condition: WorldConditionId(id(5)), price_per: &per,
            bare: BareContinuation::Supplied(&bare), carry: &carry,
            rate: &rate, provenance: &evidence,
        },
        states: &states, transitions: &transitions, years: &years,
    }, &context, DEFAULT_WORK_LIMIT)?;
    let opening = result.cell(25, id(10)).unwrap();
    let fixed = result.fixed_age_choices().iter().find(|choice| choice.state() == id(10)).unwrap();
    let adaptive = opening.value().round(&rounding, &bases, &currencies, DEFAULT_WORK_LIMIT)?.0.mantissa;
    let fixed_value = fixed.value().round(&rounding, &bases, &currencies, DEFAULT_WORK_LIMIT)?.0.mantissa;
    let gain = fixed.timing_gain().round(&rounding, &bases, &currencies, DEFAULT_WORK_LIMIT)?.0.mantissa;
    println!("{{\"case\":\"finite-three-age-policy\",\"adaptive_usd_cents_per_acre\":{adaptive},\"best_fixed_usd_cents_per_acre\":{fixed_value},\"timing_gain_usd_cents_per_acre\":{gain},\"calibration\":\"NotCalibrated\",\"record\":\"{}\"}}", result.digest()?);
    Ok(())
}
