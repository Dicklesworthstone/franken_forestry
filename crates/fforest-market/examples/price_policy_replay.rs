//! Run: cargo run -p fforest-market --example price_policy_replay
//! Two frozen policies on the same path in each of four supplied price laws.
//! These are author diagnostics, not fitted forecasts or a policy certificate.

use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{
        ContinuationDigest, Digest32, EvidenceRef, FamilyDigest, HostId, MethodEditionId,
        RealizationIdx, RealizationSpaceId, RightsBundleRef, RoundingSiteId, SupportRef,
        TruthCommitment, WorldId, WorldKind,
    },
    kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget as ControlBudget},
    money::{
        Compounding, DayCount, FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis,
        MoneyBasisBook, PriceLevel, RateClaim, RateSource, Rounding, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WorkBudget},
    },
    rand::{DrawIdentity, DrawLink, PhiloxKey},
    time::{CivilDate, ForestTime, YearFraction},
    units::{
        Basis, BasisSet, EvidenceClass, ExactQty, MassGreen, MeasUnit, MeasurandId, MeasuredQty,
        QuantityKind, Ratio, UnitRegistry,
    },
};
use fforest_market::{
    market::{
        MarketContext, PriceBasis, WorldConditionId,
        process::{
            OuAnchor, PriceProcess, PriceProcessSpec, PriceRelease, ProcessEvidence,
            ProcessPosition,
        },
    },
    value::{
        CashBasis, CashDenominator,
        dcf::{CarryTreatment, DcfBasis, ValueSource},
        price_replay::{
            DatedHarvestRule, DeclaredHarvestPolicy, HarvestEconomics, HarvestOpportunity,
            HarvestRule, PriceReplayRequest, ResidualValue, replay_price_policies,
        },
    },
};

fn id(name: &str) -> Digest32 {
    Digest32::derive("price-policy-example", name.as_bytes())
}
fn time(year: i32, month: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, month, 1).unwrap(), 0).unwrap()
}
fn ratio(n: i64, d: u64) -> Ratio {
    Ratio::from_parts(n, d).unwrap()
}
fn source(name: &str) -> ValueSource {
    ValueSource {
        reference: EvidenceRef { digest: id(name) },
        class: EvidenceClass::Assumed,
    }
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
    let money =
        |cents| Money::from_minor_units(cents, usd.clone(), basis, &bases, &currencies).unwrap();
    let per = PriceBasis::new(
        SupportRef(id("stand")),
        ExactQty::new(1, 0, MeasUnit(4)),
        MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("supplied-green-tonne-v1")?,
            MassGreen::tags(),
        )?,
        &quantities,
        DEFAULT_WORK_LIMIT,
    )?;
    let cash_basis = CashBasis {
        support: per.support(),
        per: Some(CashDenominator::new(
            MeasurandId::new(
                QuantityKind::Area,
                MethodEditionId::new("supplied-acre-v1")?,
                BasisSet::new(),
            )?,
            quantities.bind_exact(ExactQty::new(1, 0, MeasUnit(9)), BasisSet::new())?,
        )?),
    };
    let quantity = |n| {
        MeasuredQty::from_exact(
            ExactQty::new(n, 0, MeasUnit(4)),
            per.measurand().clone(),
            &quantities,
            &mut WorkBudget::default(),
        )
        .unwrap()
    };
    let origin = time(2027, 1);
    let rounding = Rounding {
        site: RoundingSiteId::new("price-policy-example.cash")?,
        rule: RoundingRule::HalfEven,
        scale: 2,
    };
    let scenarios = [
        (
            "mean_reverting",
            PriceProcessSpec::MeanReverting {
                anchor: OuAnchor::LongRunArithmeticMean(money(2150)),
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
                levels: [money(1800), money(2800)],
                p_stay: [ratio(4, 5), ratio(3, 5)],
                sigma: ratio(1, 5),
                step: YearFraction::ONE,
            },
            ProcessPosition::Regime(0),
        ),
        (
            "seasonal",
            PriceProcessSpec::Seasonal {
                base: money(2150),
                quarterly_mult: [ratio(4, 5), ratio(6, 5), ratio(9, 10), ratio(11, 10)],
                sigma: ratio(1, 5),
            },
            ProcessPosition::Quarter(1),
        ),
    ];
    for (name, spec, position) in scenarios {
        let seasonal = matches!(spec, PriceProcessSpec::Seasonal { .. });
        let process = PriceProcess::new(
            spec,
            per.clone(),
            money(1800),
            WorldConditionId(id(name)),
            ProcessEvidence {
                source: EvidenceRef {
                    digest: id("supplied-price-law"),
                },
                class: EvidenceClass::Assumed,
            },
            &context,
            DEFAULT_WORK_LIMIT,
        )?;
        let dates = if seasonal {
            vec![origin, time(2027, 4), time(2027, 7)]
        } else {
            vec![origin, time(2028, 1), time(2029, 1)]
        };
        let releases: Vec<_> = dates
            .iter()
            .skip(1)
            .map(|&at| PriceRelease {
                effective_at: at,
                available_at: at.checked_add_days(20).unwrap(),
                source: EvidenceRef {
                    digest: id("dated-market-release"),
                },
            })
            .collect();
        let opportunities: Vec<_> = dates
            .iter()
            .enumerate()
            .map(|(i, &at)| HarvestOpportunity {
                at,
                settlement_at: at.checked_add_days(30).unwrap(),
                yield_quantity: quantity(100 + 4 * i as i128),
                cut_cost: money(2500),
                // Supplied interval expense, explicit for quarterly/annual dates.
                hold_cost: money(if i == 2 {
                    0
                } else if seasonal {
                    875
                } else {
                    3500
                }),
            })
            .collect();
        let economics = HarvestEconomics {
            basis: DcfBasis {
                world: WorldKind::Sim {
                    world: WorldId(id(name)),
                    truth: TruthCommitment::new(
                        FamilyDigest(id("four-price-family")),
                        id("fixture-seed"),
                        vec![],
                        HostId::new("price-policy-example")?,
                    )?,
                },
                cash: cash_basis.clone(),
                unit: usd.clone(),
                money: basis,
            },
            timber_rights: vec![RightsBundleRef(id("standing-timber"))],
            residual: Some(ResidualValue {
                rights: vec![RightsBundleRef(id("post-cut-land"))],
                amount: money(-26_315),
                continuation: ContinuationDigest(id("supplied-bare-land-with-carry")),
            }),
            carry: CarryTreatment::Included,
            source: source("yield-cost-and-bare-assumptions"),
            available_at: origin,
            rate: RateClaim {
                value: ratio(1, 20),
                basis,
                valuation_at: origin,
                compounding: Compounding::Annual,
                day_count: DayCount::Thirty360,
                source: RateSource::Assumed,
            },
            rate_source: source("supplied-discount-rate"),
            rate_available_at: origin,
        };
        let policies: Vec<_> = [
            ("cut_at_opening", true),
            ("released_price_reservation", false),
        ]
        .into_iter()
        .map(|(label, fixed)| DeclaredHarvestPolicy {
            id: id(label),
            declared_at: origin,
            source: source("frozen-policy"),
            source_available_at: origin,
            rules: dates
                .iter()
                .enumerate()
                .map(|(i, &at)| DatedHarvestRule {
                    at,
                    rule: if i == 2 || (fixed && i == 0) {
                        HarvestRule::Cut
                    } else if fixed {
                        HarvestRule::Hold
                    } else {
                        HarvestRule::PriceAtLeast(money(2100))
                    },
                })
                .collect(),
        })
        .collect();
        let identity = DrawIdentity {
            space: RealizationSpaceId(id("realization-space")),
            r: RealizationIdx(0),
            family: "stumpage".into(),
            member: name.into(),
            entity: "stand".into(),
            link: DrawLink::None,
        };
        let ctl = KernelCtl {
            seed: PhiloxKey {
                seed: 0x0123_4567_89ab_cdef,
                tile: 0x3141_5926,
                kernel: 0,
            },
            now: origin,
            budget: ControlBudget {
                stand_years: 0,
                solver_iters: 100_000,
            },
            determinism: DeterminismClass::BitwisePortable,
            cancel: &NeverCancel,
        };
        let result = replay_price_policies(
            &PriceReplayRequest {
                process: &process,
                identity: &identity,
                kernel_word: 0x4550_0041,
                initial_position: position,
                first_counter: 0,
                opening: PriceRelease {
                    effective_at: origin,
                    available_at: origin,
                    source: EvidenceRef {
                        digest: id("opening-quote"),
                    },
                },
                releases: &releases,
                process_day_count: DayCount::Thirty360,
                opportunities: &opportunities,
                economics: &economics,
                policies: &policies,
                report_at: time(2030, 1),
            },
            &ctl,
            &context,
            &rounding,
            DEFAULT_WORK_LIMIT,
        )?;
        for policy in result.policies() {
            let label = if policy.policy() == id("cut_at_opening") {
                "cut_at_opening"
            } else {
                "released_price_reservation"
            };
            let last = policy.decisions().last().unwrap();
            let row = obj([
                ("model", Value::str(name)),
                ("policy", Value::str(label)),
                ("decision_at", policy.settlement().decision_at().to_value()),
                (
                    "settlement_at",
                    policy.settlement().settlement_at().to_value(),
                ),
                (
                    "visible_quote",
                    last.quote()
                        .map_or(Value::Null, |q| Value::Float(q.price().major_units())),
                ),
                (
                    "visible_quote_effective_at",
                    last.quote()
                        .map_or(Value::Null, |q| q.release().effective_at.to_value()),
                ),
                (
                    "gross_usd_cents_per_acre",
                    policy.settlement().gross().mantissa.to_value(),
                ),
                (
                    "pv_usd_cents_per_acre",
                    policy.valuation().total().amount.mantissa.to_value(),
                ),
                ("common_scenario_draw", result.draw().to_value()),
                ("replay_record", result.digest().to_value()),
                ("calibration", Value::str("NotCalibrated")),
            ]);
            println!("{}", String::from_utf8(canonical::encode(&row)?)?);
        }
    }
    Ok(())
}
