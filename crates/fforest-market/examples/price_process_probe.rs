//! Supplied four-family scenarios, not calibrated forecasts or sealed receipts.
//! cargo run -p fforest-market --example price_process_probe

use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, EvidenceRef, MethodEditionId, RoundingSiteId, SupportRef},
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, PriceLevel,
        Rounding, RoundingRule, TaxBasis, wide::DEFAULT_WORK_LIMIT,
    },
    time::{CivilDate, ForestTime, YearFraction},
    units::{
        Basis, EvidenceClass, ExactQty, MassGreen, MeasUnit, MeasurandId, QuantityKind, Ratio,
        UnitRegistry,
    },
};
use fforest_market::market::{
    MarketContext, PriceBasis, WorldConditionId,
    process::{
        OuAnchor, PriceProcess, PriceProcessSpec, PriceRelease, ProcessEvidence, ProcessPosition,
        SuppliedDrawKey, require_martingale_control,
    },
};

fn emit(value: Value) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", String::from_utf8(canonical::encode(&value)?)?);
    Ok(())
}
fn digest(bytes: &[u8]) -> Digest32 {
    Digest32::derive("price-process-probe", bytes)
}
fn ratio(n: i64, d: u64) -> Ratio {
    Ratio::from_parts(n, d).expect("fixture ratio")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let quantities = UnitRegistry::embedded()?;
    let usd = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let currencies = FaUnitScales::from_rows([(usd.clone(), 2)])?;
    let mut bases = MoneyBasisBook::default();
    let basis = bases.intern(MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    })?;
    let context = MarketContext {
        quantities: &quantities,
        money_bases: &bases,
        currency_units: &currencies,
    };
    let money = |cents| Money::from_minor_units(cents, usd.clone(), basis, &bases, &currencies);
    let per = PriceBasis::new(
        SupportRef(digest(b"synthetic-basket")),
        ExactQty::new(1, 0, MeasUnit(4)),
        MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("fixture-green-tonnes-v1")?,
            MassGreen::tags(),
        )?,
        &quantities,
        DEFAULT_WORK_LIMIT,
    )?;
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("price-process-probe.cents")?,
    };
    let key = SuppliedDrawKey {
        seed: 0x0123_4567_89ab_cdef,
        tile: 0x3141_5926,
        kernel: 0x2718_2818,
    };
    let specs = [
        (
            "ou_log_median",
            PriceProcessSpec::MeanReverting {
                anchor: OuAnchor::LongRunLogMedian(money(2150)?),
                half_life: YearFraction::new_checked(2, 1)?,
                sigma: ratio(1, 5),
                step: YearFraction::ONE,
            },
            ProcessPosition::Scalar,
        ),
        (
            "ou_arithmetic_mean",
            PriceProcessSpec::MeanReverting {
                anchor: OuAnchor::LongRunArithmeticMean(money(2150)?),
                half_life: YearFraction::new_checked(2, 1)?,
                sigma: ratio(1, 5),
                step: YearFraction::ONE,
            },
            ProcessPosition::Scalar,
        ),
        (
            "price_martingale",
            PriceProcessSpec::NearRandomWalk {
                sigma: ratio(1, 5),
                step: YearFraction::ONE,
            },
            ProcessPosition::Scalar,
        ),
        (
            "regime_shift",
            PriceProcessSpec::RegimeShift {
                levels: [money(1800)?, money(2800)?],
                p_stay: [ratio(4, 5), ratio(3, 5)],
                sigma: ratio(1, 5),
                step: YearFraction::ONE,
            },
            ProcessPosition::Regime(0),
        ),
        (
            "seasonal",
            PriceProcessSpec::Seasonal {
                base: money(2000)?,
                quarterly_mult: [ratio(4, 5), ratio(6, 5), ratio(9, 10), ratio(11, 10)],
                sigma: ratio(1, 5),
            },
            ProcessPosition::Quarter(1),
        ),
    ];
    let mut models = Vec::new();
    for (name, spec, position) in specs {
        let model = PriceProcess::new(
            spec,
            per.clone(),
            money(2150)?,
            WorldConditionId(digest(name.as_bytes())),
            ProcessEvidence {
                source: EvidenceRef {
                    digest: digest(b"explicit-synthetic-assumptions"),
                },
                class: EvidenceClass::Assumed,
            },
            &context,
            DEFAULT_WORK_LIMIT,
        )?;
        let start = model.start(key, position, 0)?;
        let releases = (0..8)
            .map(|i| {
                let date = if name == "seasonal" {
                    CivilDate::new(
                        2027 + i / 4,
                        (3 * (i % 4 + 1)) as u8,
                        [31, 30, 30, 31][(i % 4) as usize],
                    )
                    .expect("fixture quarter")
                } else {
                    CivilDate::new(2027 + i, 12, 31).expect("fixture annual end")
                };
                let effective_at = ForestTime::from_civil(date, 0).expect("fixture timestamp");
                PriceRelease {
                    effective_at,
                    available_at: effective_at.checked_add_days(20).expect("fixture release"),
                    source: EvidenceRef {
                        digest: digest(b"explicit-release-schedule"),
                    },
                }
            })
            .collect::<Vec<_>>();
        let path = model.path(&start, &releases, &context, 8)?;
        let observations = path
            .observations()
            .iter()
            .map(|row| {
                let exported =
                    model.export(row.price(), &rounding, &context, DEFAULT_WORK_LIMIT)?;
                Ok(obj([
                    (
                        "effective_at",
                        Value::str(row.release().effective_at.to_string()),
                    ),
                    (
                        "available_at",
                        Value::str(row.release().available_at.to_string()),
                    ),
                    (
                        "unrounded_usd_per_green_tonne",
                        Value::Float(row.price().major_units()),
                    ),
                    (
                        "rounded_cents_per_green_tonne",
                        exported.amount().mantissa.to_value(),
                    ),
                ]))
            })
            .collect::<Result<Vec<_>, fforest_market::market::process::ProcessError>>()?;
        let moment = |value: Option<fforest_market::market::process::ProcessPrice>| {
            value.map_or(Value::Null, |p| Value::Float(p.major_units()))
        };
        emit(obj([
            ("model", Value::str(name)),
            ("world_condition", model.world_condition().0.to_value()),
            ("calibration", Value::str("none")),
            ("evidence", model.evidence().to_value()),
            ("step_years", Value::str(model.step_years().to_string())),
            ("process_digest", model.id().to_value()),
            ("path_digest", path.digest()?.to_value()),
            (
                "stationary_arithmetic_mean",
                moment(model.stationary_mean()?),
            ),
            (
                "stationary_log_median",
                moment(model.stationary_log_median()?),
            ),
            ("observations", Value::Array(observations)),
            (
                "visible_before_first_release",
                (path
                    .as_known_at(releases[0].available_at.checked_sub_micros(1).unwrap())
                    .count() as u64)
                    .to_value(),
            ),
            (
                "visible_at_first_release",
                (path.as_known_at(releases[0].available_at).count() as u64).to_value(),
            ),
        ]))?;
        models.push(model);
    }
    require_martingale_control(true, &models, Some("value timing"))?;
    let refusal = require_martingale_control(true, &models[..2], Some("value timing")).unwrap_err();
    emit(obj([
        ("check", Value::str("timing_without_martingale")),
        ("code", Value::str(refusal.code().unwrap().to_string())),
        ("role", Value::str(refusal.required_role().unwrap())),
    ]))?;
    let mut pairs = Vec::new();
    for i in 0..1000 {
        let draw = key.draw(i);
        pairs.extend_from_slice(&draw.uniform().to_bits().to_le_bytes());
        pairs.extend_from_slice(&draw.normal().to_bits().to_le_bytes());
    }
    emit(obj([
        ("check", Value::str("1000_normal_draw_pairs")),
        (
            "digest",
            Digest32::derive("FFOREST-PRICE-DRAW-REGRESSION-1", &pairs).to_value(),
        ),
    ]))?;
    Ok(())
}
