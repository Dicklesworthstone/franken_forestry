//! Plan §15.1 cash identities, not physical thinning-response forecasts.
//! cargo run -p fforest-market --example lev_probe
#[path = "lev_probe/fs1.rs"]
mod fs1;

use fforest_claim::EvidenceClass;
use fforest_core::{
    ids::{Digest32, EvidenceRef, MethodEditionId, RoundingSiteId, SourceId, SupportRef},
    money::{
        Compounding, DayCount, FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis,
        MoneyBasisBook, PriceLevel, RateClaim, RateSource, Rounding, RoundingRule, TaxBasis,
        wide::DEFAULT_WORK_LIMIT,
    },
    time::ForestTime,
    units::{BasisSet, ExactQty, MeasUnit, MeasurandId, QuantityKind, Ratio, UnitRegistry},
};
use fforest_market::value::{
    Carry, CashBasis, CashDenominator, RotationCash, RotationSchedule, ValuationEvidence,
    compare_rotations, land_expectation_value, terminal_cash_to_match,
};

fn dollars(amount: &Money) -> String {
    let n = amount.mantissa.unsigned_abs();
    format!(
        "{}{}.{:02}",
        if amount.mantissa < 0 { "-" } else { "" },
        n / 100,
        n % 100
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let usd = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let units = FaUnitScales::from_rows([(usd.clone(), 2)])?;
    let mut bases = MoneyBasisBook::default();
    let basis = bases.intern(MoneyBasis {
        level: PriceLevel::Real {
            base: ForestTime::EPOCH,
            deflator: SourceId::new("fixture-deflator")?,
        },
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    })?;
    let rate = RateClaim {
        value: Ratio::new(1, 20)?,
        basis,
        valuation_at: ForestTime::EPOCH,
        compounding: Compounding::Annual,
        day_count: DayCount::Act365Fixed,
        source: RateSource::Assumed,
    };
    let evidence = ValuationEvidence {
        cash_basis: CashBasis {
            support: SupportRef(Digest32::derive("lev-probe", b"one-acre-fixture")),
            per: Some(CashDenominator::new(
                MeasurandId::new(
                    QuantityKind::Area,
                    MethodEditionId::new("fixture-area-v1")?,
                    BasisSet::new(),
                )?,
                UnitRegistry::embedded()?
                    .bind_exact(ExactQty::new(1, 0, MeasUnit(9)), BasisSet::new())?,
            )?),
        },
        cash: EvidenceRef {
            digest: Digest32::derive("lev-probe", b"plan-15.1-KA1-KA1b"),
        },
        cash_class: EvidenceClass::Assumed,
        rate: EvidenceRef {
            digest: Digest32::derive("lev-probe", b"assumed-5-percent-real"),
        },
        rate_class: EvidenceClass::Assumed,
    };
    let rounding = Rounding {
        site: RoundingSiteId::new("lev-probe.cents")?,
        rule: RoundingRule::HalfEven,
        scale: 2,
    };
    let cash = |year, cents| -> Result<RotationCash, Box<dyn std::error::Error>> {
        Ok(RotationCash {
            year,
            amount: Money::from_minor_units(cents, usd.clone(), basis, &bases, &units)?,
        })
    };
    let schedule = |years: u16,
                    thin: bool,
                    carry: bool|
     -> Result<RotationSchedule, Box<dyn std::error::Error>> {
        let offset = i128::from(years) - 28;
        let terminal = 2150 + 125 * offset - 6 * offset * offset;
        let mut rows = vec![cash(0, -30_000)?, cash(years, terminal * 100)?];
        if thin {
            rows.push(cash(15, 16_000)?);
        }
        Ok(RotationSchedule {
            years,
            cash: rows,
            carry: if carry {
                Carry::Included {
                    annual: Money::from_minor_units(3_500, usd.clone(), basis, &bases, &units)?,
                }
            } else {
                Carry::Excluded
            },
        })
    };
    println!("Assumed §15.1 cash fixtures: USD/acre, real, pre-tax, unlevered, annual rate 5%.");
    println!("Replant $300 at year 0; G(T)=2150+125(T-28)-6(T-28)^2 at harvest.");
    println!(
        "KA-1b adds $160 at year 15 without debiting final yield: a cash identity, not a thinning forecast."
    );
    println!("Included carry is $35/acre at each year end. All output is not an appraisal.");
    for thin in [false, true] {
        for carry in [false, true] {
            let mut values = Vec::new();
            for years in 16..=40 {
                values.push(land_expectation_value(
                    &schedule(years, thin, carry)?,
                    &rate,
                    &bases,
                    &units,
                    &evidence,
                    DEFAULT_WORK_LIMIT,
                )?);
            }
            for index in compare_rotations(&values, DEFAULT_WORK_LIMIT)?.best {
                let value = &values[index];
                let (amount, _) =
                    value
                        .value()
                        .round(&rounding, &bases, &units, DEFAULT_WORK_LIMIT)?;
                println!(
                    "thin={thin}, carry={carry}: exact optimum T={} years; LEV=USD {}/acre; evidence={:?}",
                    value.years(),
                    dollars(&amount),
                    value.evidence()
                );
            }
        }
    }
    let target = land_expectation_value(
        &schedule(28, true, false)?,
        &rate,
        &bases,
        &units,
        &evidence,
        DEFAULT_WORK_LIMIT,
    )?;
    let mut candidate = schedule(28, false, false)?;
    candidate.cash.retain(|row| row.year != 28);
    let candidate = land_expectation_value(
        &candidate,
        &rate,
        &bases,
        &units,
        &evidence,
        DEFAULT_WORK_LIMIT,
    )?;
    let threshold = terminal_cash_to_match(&candidate, &target, DEFAULT_WORK_LIMIT)?;
    let (amount, _) = threshold
        .amount()
        .round(&rounding, &bases, &units, DEFAULT_WORK_LIMIT)?;
    println!(
        "Unthinned age-28 terminal proceeds tying KA-1b: USD {}/acre.",
        dollars(&amount)
    );
    println!("KA-1b input digest: {}", target.inputs());
    println!("KA-1b result digest: {}", target.digest()?);
    println!("{}", String::from_utf8(target.p8_bytes()?)?);
    let mut fs1_evidence = evidence;
    fs1_evidence.cash.digest = Digest32::derive("lev-probe", b"plan-20.3-FS1-PAC");
    let pac = land_expectation_value(
        &schedule(28, true, true)?,
        &rate,
        &bases,
        &units,
        &fs1_evidence,
        DEFAULT_WORK_LIMIT,
    )?;
    fs1::compare(&pac)?;
    Ok(())
}
