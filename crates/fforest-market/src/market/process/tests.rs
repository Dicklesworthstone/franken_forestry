use super::*;
use fforest_core::{
    canonical,
    ids::{MethodEditionId, RoundingSiteId, SupportRef},
    money::{
        FaUnitRef, FaUnitScales, Financing, MoneyBasis, MoneyBasisBook, MoneyBasisId, PriceLevel,
        RoundingRule, TaxBasis, wide::DEFAULT_WORK_LIMIT,
    },
    units::{Basis, ExactQty, MassGreen, MeasUnit, MeasurandId, QuantityKind, UnitRegistry},
};

struct Fixture {
    quantities: UnitRegistry,
    currencies: FaUnitScales,
    bases: MoneyBasisBook,
    usd: FaUnitRef,
    money_basis: MoneyBasisId,
}
impl Fixture {
    fn new() -> Self {
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let currencies = FaUnitScales::from_rows([(usd.clone(), 2)]).unwrap();
        let mut bases = MoneyBasisBook::default();
        let money_basis = bases
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        Self {
            quantities: UnitRegistry::embedded().unwrap(),
            currencies,
            bases,
            usd,
            money_basis,
        }
    }
    fn context(&self) -> MarketContext<'_> {
        MarketContext {
            quantities: &self.quantities,
            money_bases: &self.bases,
            currency_units: &self.currencies,
        }
    }
    fn money(&self, cents: i128) -> Money {
        Money::from_minor_units(
            cents,
            self.usd.clone(),
            self.money_basis,
            &self.bases,
            &self.currencies,
        )
        .unwrap()
    }
    fn basis(&self) -> PriceBasis {
        PriceBasis::new(
            SupportRef(digest(b"basket")),
            ExactQty::new(1, 0, MeasUnit(4)),
            MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId::new("fixture-green-tonnes-v1").unwrap(),
                MassGreen::tags(),
            )
            .unwrap(),
            &self.quantities,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
    fn model(&self, spec: PriceProcessSpec) -> PriceProcess {
        PriceProcess::new(
            spec,
            self.basis(),
            self.money(2150),
            WorldConditionId(digest(b"condition")),
            ProcessEvidence {
                source: EvidenceRef {
                    digest: digest(b"source"),
                },
                class: EvidenceClass::Derived,
            },
            &self.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
    fn ou(&self, arithmetic: bool, sigma: Ratio) -> PriceProcess {
        self.model(PriceProcessSpec::MeanReverting {
            anchor: if arithmetic {
                OuAnchor::LongRunArithmeticMean(self.money(2150))
            } else {
                OuAnchor::LongRunLogMedian(self.money(2150))
            },
            half_life: years_n(2),
            sigma,
            step: YearFraction::ONE,
        })
    }
    fn walk(&self, sigma: Ratio) -> PriceProcess {
        self.model(PriceProcessSpec::NearRandomWalk {
            sigma,
            step: YearFraction::ONE,
        })
    }
    fn regime(&self, sigma: Ratio, stay: [Ratio; 2]) -> PriceProcess {
        self.model(PriceProcessSpec::RegimeShift {
            levels: [self.money(1800), self.money(2800)],
            p_stay: stay,
            sigma,
            step: YearFraction::ONE,
        })
    }
    fn seasonal(&self, sigma: Ratio) -> PriceProcess {
        self.model(PriceProcessSpec::Seasonal {
            base: self.money(2000),
            quarterly_mult: [ratio(4, 5), ratio(6, 5), ratio(9, 10), ratio(11, 10)],
            sigma,
        })
    }
}
fn digest(bytes: &[u8]) -> Digest32 {
    Digest32::derive("price-process-test", bytes)
}
fn ratio(n: i64, d: u64) -> Ratio {
    Ratio::from_parts(n, d).unwrap()
}
fn years_n(n: i128) -> YearFraction {
    YearFraction::new_checked(n, 1).unwrap()
}
fn key() -> SuppliedDrawKey {
    SuppliedDrawKey {
        seed: 0x0123_4567_89ab_cdef,
        tile: 0x3141_5926,
        kernel: 0x2718_2818,
    }
}
fn release(n: i64) -> PriceRelease {
    PriceRelease {
        effective_at: ForestTime::from_micros(n * 100),
        available_at: ForestTime::from_micros(n * 100 + 70),
        source: EvidenceRef {
            digest: digest(b"release-schedule"),
        },
    }
}
fn rounding() -> Rounding {
    Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("process.cents").unwrap(),
    }
}
fn code(error: ProcessError) -> u16 {
    error.code().unwrap().0
}
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:.17} != {expected:.17} (tol {tolerance})"
    );
}

#[test]
fn ou_anchor_mean_and_median_match_the_plan_and_export_once() {
    let f = Fixture::new();
    let log = f.ou(false, ratio(1, 5));
    let arithmetic = f.ou(true, ratio(1, 5));
    let mean = log.stationary_mean().unwrap().unwrap();
    let median = arithmetic.stationary_log_median().unwrap().unwrap();
    near(mean.major_units(), 22.12939546, 1e-8);
    near(median.major_units(), 20.88850556, 1e-8);
    assert_eq!(
        log.stationary_log_median().unwrap().unwrap().major_units(),
        21.5
    );
    assert_eq!(
        arithmetic.stationary_mean().unwrap().unwrap().major_units(),
        21.5
    );
    let export = log
        .export(&mean, &rounding(), &f.context(), DEFAULT_WORK_LIMIT)
        .unwrap();
    assert_eq!(export.amount().mantissa, 2213);
    assert_eq!(export.unrounded().world_condition(), log.world_condition());
    assert_eq!(export.unrounded().price_basis(), log.price_basis());
    assert_eq!(
        arithmetic
            .export(&median, &rounding(), &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap()
            .amount()
            .mantissa,
        2089
    );
    assert_eq!(log.evidence(), &EvidenceClass::Assumed);
    assert_eq!(log.calibration(), NotCalibrated);
}

#[test]
fn four_variants_replay_and_resume_without_rounding_or_key_reuse() {
    let f = Fixture::new();
    let cases = [
        (f.ou(false, ratio(1, 5)), ProcessPosition::Scalar),
        (f.walk(ratio(1, 5)), ProcessPosition::Scalar),
        (
            f.regime(ratio(1, 5), [ratio(4, 5), ratio(3, 5)]),
            ProcessPosition::Regime(0),
        ),
        (f.seasonal(ratio(1, 5)), ProcessPosition::Quarter(3)),
    ];
    let releases: Vec<_> = (1..=1000).map(release).collect();
    for (model, position) in cases {
        let start = model.start(key(), position, 17).unwrap();
        let whole = model.path(&start, &releases, &f.context(), 1000).unwrap();
        let first = model
            .path(&start, &releases[..417], &f.context(), 417)
            .unwrap();
        let last = model
            .path(first.final_state(), &releases[417..], &f.context(), 583)
            .unwrap();
        assert_eq!(whole.final_state(), last.final_state());
        assert_eq!(&whole.observations()[..417], first.observations());
        assert_eq!(&whole.observations()[417..], last.observations());
        assert_eq!(
            whole,
            model.path(&start, &releases, &f.context(), 1000).unwrap()
        );
        assert_eq!(start.next_counter(), 17);
        assert_eq!(whole.final_state().next_counter(), 1017);
        let bytes = whole.p8_bytes().unwrap();
        assert_eq!(
            canonical::encode(&canonical::decode(&bytes).unwrap()).unwrap(),
            bytes
        );
        let changed = model
            .start(
                SuppliedDrawKey {
                    seed: key().seed + 1,
                    ..key()
                },
                position,
                17,
            )
            .unwrap();
        assert_ne!(
            whole.digest().unwrap(),
            model
                .path(&changed, &releases, &f.context(), 1000)
                .unwrap()
                .digest()
                .unwrap()
        );
        let first_price = whole.observations()[0].price();
        let export = model
            .export(first_price, &rounding(), &f.context(), DEFAULT_WORK_LIMIT)
            .unwrap();
        assert_ne!(
            first_price.major_units(),
            export.amount().mantissa as f64 / 100.0
        );
        assert_eq!(whole.final_state(), last.final_state());
    }
}

#[test]
fn philox_uses_one_block_with_the_declared_word_layout() {
    assert_eq!(
        SuppliedDrawKey {
            seed: 0,
            tile: 0,
            kernel: 0
        }
        .draw(0)
        .words(),
        [0x6627_e8d5, 0xe169_c58d, 0xbc57_ac4c, 0x9b00_dbd8]
    );
    for counter in [0, 1, 17, u32::MAX as u64, 1_u64 << 32, u64::MAX] {
        let expected = philox4x32_10(
            [
                counter as u32,
                (counter >> 32) as u32,
                key().tile,
                key().kernel,
            ],
            [key().seed as u32, (key().seed >> 32) as u32],
        );
        let draw = key().draw(counter);
        assert_eq!(draw.words(), expected);
        assert_eq!(
            draw.uniform(),
            (f64::from(expected[0]) + 0.5) / 4_294_967_296.0
        );
        assert_eq!(
            draw.switch_uniform(),
            (f64::from(expected[1]) + 0.5) / 4_294_967_296.0
        );
        assert!(draw.normal().is_finite());
    }
}

#[test]
fn normal_transform_endpoints_and_center_remain_finite_and_monotone() {
    let words = [
        0,
        1,
        1024,
        100_000,
        10_000_000,
        100_000_000,
        1_000_000_000,
        u32::MAX / 2,
        u32::MAX / 2 + 1,
        3_000_000_000,
        u32::MAX - 1024,
        u32::MAX - 1,
        u32::MAX,
    ];
    let mut previous = f64::NEG_INFINITY;
    for word in words {
        let z = normal::normal(word);
        assert!(z.is_finite() && z > previous);
        let u = normal::uniform(word);
        assert!(u > 0.0 && u < 1.0);
        near(
            0.5 * det::erfc(-z * std::f64::consts::FRAC_1_SQRT_2),
            u,
            3e-16,
        );
        previous = z;
    }
    // Independent NormalDist inverse-CDF endpoint from Python's statistics.
    near(normal::normal(0), -6.3379577545537895, 1e-7);
    near(normal::normal(u32::MAX), 6.3379577545537895, 1e-7);
}

#[test]
fn zero_volatility_keeps_walk_constant_and_ou_reverts_deterministically() {
    let f = Fixture::new();
    let walk = f.walk(Ratio::ZERO);
    let start = walk.start(key(), ProcessPosition::Scalar, 0).unwrap();
    let releases: Vec<_> = (1..=100).map(release).collect();
    let path = walk.path(&start, &releases, &f.context(), 100).unwrap();
    assert!(path.observations().iter().all(|row| row.price().major_units().to_bits() == start.price().major_units().to_bits()));
    let ou = f.model(PriceProcessSpec::MeanReverting {
        anchor: OuAnchor::LongRunLogMedian(f.money(2800)),
        half_life: years_n(2),
        sigma: Ratio::ZERO,
        step: years_n(2),
    });
    let a = ou
        .advance(
            &ou.start(key(), ProcessPosition::Scalar, 0).unwrap(),
            release(1),
            &f.context(),
        )
        .unwrap();
    let b = ou
        .advance(
            &ou.start(
                SuppliedDrawKey { seed: 0, ..key() },
                ProcessPosition::Scalar,
                9,
            )
            .unwrap(),
            release(1),
            &f.context(),
        )
        .unwrap();
    assert_eq!(a.price(), b.price());
    near(a.price().major_units(), (21.5_f64 * 28.0).sqrt(), 1e-12);
}

#[test]
fn exact_opening_money_survives_identity_transitions_and_resumed_paths() {
    let f = Fixture::new();
    for cents in [1, 3, 29, 1999] {
        let amount = f.money(cents);
        let model = PriceProcess::new(
            PriceProcessSpec::NearRandomWalk {
                sigma: Ratio::ZERO,
                step: YearFraction::ONE,
            },
            f.basis(),
            amount.clone(),
            WorldConditionId(digest(b"exact-opening")),
            ProcessEvidence {
                source: EvidenceRef {
                    digest: digest(b"source"),
                },
                class: EvidenceClass::Assumed,
            },
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let start = model.start(key(), ProcessPosition::Scalar, 0).unwrap();
        let first = model.path(&start, &[release(1)], &f.context(), 1).unwrap();
        let resumed = model
            .path(
                first.final_state(),
                &[release(2), release(3)],
                &f.context(),
                2,
            )
            .unwrap();
        let expected = WideFrac::from_ratio(Ratio::from_parts(cents as i64, 100).unwrap());
        for price in std::iter::once(start.price())
            .chain(first.observations().iter().map(DatedPrice::price))
            .chain(resumed.observations().iter().map(DatedPrice::price))
        {
            assert_eq!(price.exact_opening_money(), Some(&amount));
            assert_eq!(
                model
                    .exact_price(price, &f.context(), &mut WorkBudget::default())
                    .unwrap()
                    .fraction(),
                &expected
            );
        }
        let bytes = resumed.p8_bytes().unwrap();
        assert!(
            String::from_utf8_lossy(&bytes)
                .contains("\"format\":\"FFOREST-SUPPLIED-PRICE-PATH-2\"")
        );
        assert!(String::from_utf8_lossy(&bytes).contains("\"exact_opening_money\":"));
        assert_eq!(
            canonical::encode(&canonical::decode(&bytes).unwrap()).unwrap(),
            bytes
        );
        // The input specification did not change; only state/path diagnostics
        // acquire the explicit precision provenance and a new path version.
        assert_eq!(
            model.id(),
            Digest32::derive("FFOREST-SUPPLIED-PRICE-PROCESS-1", model.inputs_p8())
        );
    }
}

#[test]
fn generated_prices_do_not_infer_opening_provenance_from_equal_bits() {
    let f = Fixture::new();
    let model = PriceProcess::new(
        PriceProcessSpec::Seasonal {
            base: f.money(100),
            quarterly_mult: [Ratio::ONE; 4],
            sigma: Ratio::ZERO,
        },
        f.basis(),
        f.money(100),
        WorldConditionId(digest(b"equal-generated")),
        ProcessEvidence {
            source: EvidenceRef {
                digest: digest(b"source"),
            },
            class: EvidenceClass::Assumed,
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let start = model.start(key(), ProcessPosition::Quarter(1), 0).unwrap();
    let generated = model.advance(&start, release(1), &f.context()).unwrap();
    assert_eq!(
        generated.price().major_units().to_bits(),
        start.price().major_units().to_bits()
    );
    assert!(start.price().exact_opening_money().is_some());
    assert_eq!(generated.price().exact_opening_money(), None);

    let noisy = f.walk(ratio(1, 5));
    let start = noisy.start(key(), ProcessPosition::Scalar, 0).unwrap();
    let generated = noisy.advance(&start, release(1), &f.context()).unwrap();
    assert_eq!(generated.price().exact_opening_money(), None);
    assert_eq!(
        noisy
            .exact_price(generated.price(), &f.context(), &mut WorkBudget::default())
            .unwrap()
            .fraction(),
        &binary_fraction(generated.price().major_units(), &mut WorkBudget::default()).unwrap()
    );
}

#[test]
fn ou_monte_carlo_moment_matches_its_declared_anchor() {
    let f = Fixture::new();
    let model = f.model(PriceProcessSpec::MeanReverting {
        anchor: OuAnchor::LongRunLogMedian(f.money(2150)),
        half_life: years_n(2),
        sigma: ratio(1, 5),
        step: years_n(50),
    });
    let mut total = 0.0;
    for counter in 0..20_000 {
        let state = model
            .start(key(), ProcessPosition::Scalar, counter)
            .unwrap();
        total += model
            .advance_inner(&state, release(1))
            .unwrap()
            .price()
            .major_units();
    }
    near(total / 20_000.0, 22.12939546, 0.20);
}

#[test]
fn price_martingale_correction_prevents_log_martingale_drift() {
    let f = Fixture::new();
    let model = f.walk(ratio(1, 5));
    let start = model.start(key(), ProcessPosition::Scalar, 0).unwrap();
    let mut total = 0.0;
    // Midpoint integration of the full finite-Uniform support, independent of
    // a fortunate Monte Carlo seed. No clipping or renormalizing paths.
    for i in 0..16_384_u32 {
        let draw = PriceDraw::from_words([i * 262_144 + 131_072, 0, 0, 0]);
        total += model
            .transition(&start, release(1), draw, 1)
            .unwrap()
            .price()
            .major_units();
    }
    near(total / 16_384.0, 21.5, 0.001);
    assert!(21.5 * (0.02_f64).exp() - total / 16_384.0 > 0.4);
    assert!(model.is_martingale_control());
    assert!(model.stationary_mean().unwrap().is_none());
}

#[test]
fn regime_switch_uses_out1_and_the_level_normal_uses_only_out0() {
    let f = Fixture::new();
    let model = f.regime(ratio(1, 5), [ratio(1, 2), ratio(1, 2)]);
    let start = model.start(key(), ProcessPosition::Regime(0), 0).unwrap();
    let a = model
        .transition(
            &start,
            release(1),
            PriceDraw::from_words([1_234_567_890, 0, 0, 0]),
            1,
        )
        .unwrap();
    let b = model
        .transition(
            &start,
            release(1),
            PriceDraw::from_words([1_234_567_890, u32::MAX, 0, 0]),
            1,
        )
        .unwrap();
    assert_eq!(a.draw.normal().to_bits(), b.draw.normal().to_bits());
    assert_eq!(a.sampled_position(), ProcessPosition::Regime(0));
    assert_eq!(b.sampled_position(), ProcessPosition::Regime(1));
    near(
        b.price().major_units() / a.price().major_units(),
        28.0 / 18.0,
        1e-14,
    );
    let c = model
        .transition(
            &start,
            release(1),
            PriceDraw::from_words([2_234_567_890, 0, 0, 0]),
            1,
        )
        .unwrap();
    assert_eq!(a.sampled_position(), c.sampled_position());
    assert_ne!(a.price().major_units(), c.price().major_units());
    let tiny = f.regime(Ratio::ZERO, [ratio(1, 1_u64 << 33), Ratio::ONE]);
    let s = tiny.start(key(), ProcessPosition::Regime(0), 0).unwrap();
    let at_boundary = tiny
        .transition(&s, release(1), PriceDraw::from_words([0; 4]), 1)
        .unwrap();
    assert_eq!(at_boundary.sampled_position(), ProcessPosition::Regime(1));
}

#[test]
fn regimes_and_seasons_use_mean_corrected_levels_not_annual_diffusion() {
    let f = Fixture::new();
    let regimes = f.regime(ratio(1, 5), [Ratio::ONE, Ratio::ONE]);
    let seasons = f.seasonal(ratio(1, 5));
    for (model, position, expected) in [
        (&regimes, ProcessPosition::Regime(0), 18.0),
        (&regimes, ProcessPosition::Regime(1), 28.0),
        (&seasons, ProcessPosition::Quarter(2), 24.0),
    ] {
        let state = model.start(key(), position, 0).unwrap();
        let mut total = 0.0;
        for i in 0..16_384_u32 {
            let draw = PriceDraw::from_words([i * 262_144 + 131_072, 0, 0, 0]);
            total += model
                .transition(&state, release(1), draw, 1)
                .unwrap()
                .price()
                .major_units();
        }
        near(total / 16_384.0, expected, 0.002);
    }
    assert_eq!(
        seasons.step_years(),
        YearFraction::new_checked(1, 4).unwrap()
    );
    let zero = f.seasonal(Ratio::ZERO);
    let start = zero.start(key(), ProcessPosition::Quarter(1), 0).unwrap();
    let path = zero
        .path(
            &start,
            &(1..=8).map(release).collect::<Vec<_>>(),
            &f.context(),
            8,
        )
        .unwrap();
    for (row, expected) in path
        .observations()
        .iter()
        .zip([16.0, 24.0, 18.0, 22.0, 16.0, 24.0, 18.0, 22.0])
    {
        near(row.price().major_units(), expected, 1e-12);
    }
}

#[test]
fn invalid_parameters_refuse_before_a_state_or_price_is_created() {
    let f = Fixture::new();
    let specs = [
        PriceProcessSpec::NearRandomWalk {
            sigma: ratio(-1, 5),
            step: YearFraction::ONE,
        },
        PriceProcessSpec::NearRandomWalk {
            sigma: ratio(1, 5),
            step: YearFraction::ZERO,
        },
        PriceProcessSpec::MeanReverting {
            anchor: OuAnchor::LongRunLogMedian(f.money(0)),
            half_life: years_n(2),
            sigma: ratio(1, 5),
            step: YearFraction::ONE,
        },
        PriceProcessSpec::MeanReverting {
            anchor: OuAnchor::LongRunLogMedian(f.money(1)),
            half_life: years_n(-2),
            sigma: ratio(1, 5),
            step: YearFraction::ONE,
        },
        PriceProcessSpec::RegimeShift {
            levels: [f.money(100), f.money(200)],
            p_stay: [ratio(11, 10), Ratio::ONE],
            sigma: ratio(1, 5),
            step: YearFraction::ONE,
        },
        PriceProcessSpec::Seasonal {
            base: f.money(2000),
            quarterly_mult: [Ratio::ONE, Ratio::ONE, Ratio::ONE, ratio(1001, 1000)],
            sigma: ratio(1, 5),
        },
        PriceProcessSpec::Seasonal {
            base: f.money(2000),
            quarterly_mult: [Ratio::ZERO, Ratio::ONE, Ratio::ONE, ratio(2, 1)],
            sigma: ratio(1, 5),
        },
    ];
    for spec in specs {
        assert_eq!(
            code(
                PriceProcess::new(
                    spec,
                    f.basis(),
                    f.money(2150),
                    WorldConditionId(digest(b"condition")),
                    ProcessEvidence {
                        source: EvidenceRef {
                            digest: digest(b"source")
                        },
                        class: EvidenceClass::Assumed
                    },
                    &f.context(),
                    DEFAULT_WORK_LIMIT
                )
                .unwrap_err()
            ),
            210
        );
    }
    assert!(YearFraction::new_checked(1, 7).is_err());
    assert!(
        f.walk(Ratio::ZERO)
            .start(key(), ProcessPosition::Quarter(1), 0)
            .is_err()
    );
    assert!(
        f.seasonal(Ratio::ZERO)
            .start(key(), ProcessPosition::Quarter(0), 0)
            .is_err()
    );
    assert!(
        f.regime(Ratio::ZERO, [Ratio::ONE; 2])
            .start(key(), ProcessPosition::Regime(2), 0)
            .is_err()
    );
}

#[test]
fn nonrepresentable_draws_and_counter_exhaustion_do_not_clip_or_mutate() {
    let f = Fixture::new();
    let model = f.walk(ratio(100, 1));
    let start = model.start(key(), ProcessPosition::Scalar, 0).unwrap();
    assert_eq!(
        code(model.advance(&start, release(1), &f.context()).unwrap_err()),
        210
    );
    assert_eq!(start.next_counter(), 0);
    assert_eq!(start.price().major_units(), 21.5);
    let exhausted = f.walk(Ratio::ZERO);
    let state = exhausted
        .start(key(), ProcessPosition::Scalar, u64::MAX)
        .unwrap();
    assert_eq!(
        code(
            exhausted
                .advance(&state, release(1), &f.context())
                .unwrap_err()
        ),
        242
    );
}

#[test]
fn late_releases_never_leak_through_effective_time_or_path_order() {
    let f = Fixture::new();
    let model = f.walk(ratio(1, 5));
    let start = model.start(key(), ProcessPosition::Scalar, 0).unwrap();
    let releases = [
        PriceRelease {
            available_at: ForestTime::from_micros(500),
            ..release(1)
        },
        release(2),
    ];
    let path = model.path(&start, &releases, &f.context(), 2).unwrap();
    assert_eq!(path.as_known_at(ForestTime::from_micros(269)).count(), 0);
    assert_eq!(
        path.as_known_at(ForestTime::from_micros(499))
            .map(|p| p.release().effective_at)
            .collect::<Vec<_>>(),
        vec![ForestTime::from_micros(200)]
    );
    assert_eq!(path.as_known_at(ForestTime::from_micros(500)).count(), 2);
    let released = path
        .as_known_at(ForestTime::from_micros(500))
        .next()
        .unwrap();
    let debug = format!("{released:?}");
    for hidden in ["seed", "key", "counter", "normal", "position", "log_price"] {
        assert!(!debug.contains(hidden), "released Debug leaked {hidden}");
    }
    assert!(
        model
            .advance(path.final_state(), release(2), &f.context())
            .is_err()
    );
    assert!(
        model
            .path(&start, &[release(2), release(1)], &f.context(), 2)
            .is_err()
    );
    assert!(
        model
            .advance(
                &start,
                PriceRelease {
                    available_at: ForestTime::from_micros(99),
                    ..release(1)
                },
                &f.context()
            )
            .is_err()
    );
}

#[test]
fn context_source_clock_and_key_are_bound_and_budgets_are_enforced() {
    let f = Fixture::new();
    let model = f.walk(ratio(1, 5));
    let start = model.start(key(), ProcessPosition::Scalar, 0).unwrap();
    let other = f.walk(ratio(2, 5));
    assert_eq!(
        code(other.advance(&start, release(1), &f.context()).unwrap_err()),
        218
    );
    let changed = FaUnitScales::from_rows([(f.usd.clone(), 3)]).unwrap();
    let context = MarketContext {
        currency_units: &changed,
        ..f.context()
    };
    assert_eq!(
        code(model.advance(&start, release(1), &context).unwrap_err()),
        115
    );
    assert_eq!(
        code(
            model
                .export(start.price(), &rounding(), &context, DEFAULT_WORK_LIMIT)
                .unwrap_err()
        ),
        115
    );
    assert_eq!(
        code(
            model
                .path(&start, &[release(1)], &f.context(), 0)
                .unwrap_err()
        ),
        242
    );
    assert_eq!(
        code(
            model
                .path(&start, &[], &f.context(), MAX_PROCESS_STEPS + 1)
                .unwrap_err()
        ),
        242
    );
    assert_eq!(
        code(
            model
                .export(start.price(), &rounding(), &f.context(), 0)
                .unwrap_err()
        ),
        242
    );
    let path = model.path(&start, &[release(1)], &f.context(), 1).unwrap();
    let changed_clock = model
        .path(
            &start,
            &[PriceRelease {
                available_at: ForestTime::from_micros(171),
                ..release(1)
            }],
            &f.context(),
            1,
        )
        .unwrap();
    assert_eq!(path.final_state(), changed_clock.final_state());
    assert_ne!(path.digest().unwrap(), changed_clock.digest().unwrap());
    let changed_source = model
        .path(
            &start,
            &[PriceRelease {
                source: EvidenceRef {
                    digest: digest(b"other-release"),
                },
                ..release(1)
            }],
            &f.context(),
            1,
        )
        .unwrap();
    assert_ne!(path.digest().unwrap(), changed_source.digest().unwrap());
}

#[test]
fn timing_control_is_explicit_and_returns_the_registered_code_and_role() {
    let f = Fixture::new();
    let ou = f.ou(false, ratio(1, 5));
    let error = require_martingale_control(true, std::slice::from_ref(&ou), Some("value timing")).unwrap_err();
    assert_eq!(error.code(), Some(RefusalCode(178)));
    assert_eq!(error.required_role(), Some("qual:admin"));
    assert!(
        matches!(error,ProcessError::MissingMartingaleControl { verb: Some(v) } if v == "value timing")
    );
    require_martingale_control(false, &[], None).unwrap();
    require_martingale_control(true, &[ou, f.walk(ratio(1, 5))], None).unwrap();
    assert!(require_martingale_control(true, &[], None).is_err());
}
