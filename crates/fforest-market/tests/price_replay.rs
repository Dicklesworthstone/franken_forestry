use fforest_claim::EvidenceClass;
use fforest_core::{
    canonical,
    ids::{
        ContinuationDigest, Digest32, EvidenceRef, FamilyDigest, HostId, MethodEditionId,
        RealizationIdx, RealizationSpaceId, RightsBundleRef, RoundingSiteId, SupportRef, TenantId,
        TruthCommitment, WorldId, WorldKind,
    },
    kernelctl::{
        self, CancelProbe, DeterminismClass, KernelCtl, KernelStop, NeverCancel,
        WorkBudget as ControlBudget,
    },
    money::{
        Compounding, DayCount, DiscountBounds, FaUnitRef, FaUnitScales, Financing, Money,
        MoneyBasis, MoneyBasisBook, PriceLevel, RateClaim, RateSource, Rounding, RoundingRule,
        TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    rand::{DrawIdentity, DrawLink, PhiloxKey},
    time::{CivilDate, ForestTime, YearFraction},
    units::{
        Basis, ExactQty, MassGreen, MeasUnit, MeasurandId, MeasuredQty, QuantityKind, Ratio,
        UnitRegistry,
    },
};
use fforest_market::{
    market::{
        MarketContext, PriceBasis, WorldConditionId,
        process::{
            OuAnchor, PriceProcess, PriceProcessSpec, PriceRelease, ProcessEvidence,
            ProcessPosition, SuppliedDrawKey,
        },
    },
    value::{
        BareContinuation, Carry, CashBasis, OneStepTimingRequest, TimingBasis, ValuationEvidence,
        dcf::{CarryTreatment, CashPurpose, DcfBasis, ValueSource},
        one_step_timing,
        price_replay::*,
    },
};
use std::cell::Cell;

fn id(n: u8) -> Digest32 {
    Digest32::derive("price-policy-replay-test", &[n])
}
fn year(n: i64) -> ForestTime {
    ForestTime::EPOCH.checked_add_days(365 * n).unwrap()
}
fn quarter(q: u8) -> ForestTime {
    let (y, m) = if q == 4 { (1971, 1) } else { (1970, 1 + 3 * q) };
    ForestTime::from_civil(CivilDate::new(y, m, 1).unwrap(), 0).unwrap()
}
fn ratio(n: i64, d: u64) -> Ratio {
    Ratio::from_parts(n, d).unwrap()
}
fn source(n: u8) -> ValueSource {
    ValueSource {
        reference: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
fn release(at: ForestTime, delay: i64, source: u8) -> PriceRelease {
    PriceRelease {
        effective_at: at,
        available_at: at.checked_add_days(delay).unwrap(),
        source: EvidenceRef { digest: id(source) },
    }
}
fn fraction(n: i64, d: u64) -> WideFrac {
    WideFrac::from_ratio(ratio(n, d))
}

struct Fixture {
    quantities: UnitRegistry,
    units: FaUnitScales,
    bases: MoneyBasisBook,
    per: PriceBasis,
    usd: FaUnitRef,
    money_basis: fforest_core::money::MoneyBasisId,
}
impl Fixture {
    fn new() -> Self {
        let quantities = UnitRegistry::embedded().unwrap();
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let units = FaUnitScales::from_rows([(usd.clone(), 2)]).unwrap();
        let mut bases = MoneyBasisBook::default();
        let money_basis = bases
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let per = PriceBasis::new(
            SupportRef(id(1)),
            ExactQty::new(1, 0, MeasUnit(4)),
            MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId::new("replay-green-tonne-v1").unwrap(),
                MassGreen::tags(),
            )
            .unwrap(),
            &quantities,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        Self {
            quantities,
            units,
            bases,
            per,
            usd,
            money_basis,
        }
    }
    fn context(&self) -> MarketContext<'_> {
        MarketContext {
            quantities: &self.quantities,
            money_bases: &self.bases,
            currency_units: &self.units,
        }
    }
    fn money(&self, cents: i128) -> Money {
        Money::from_minor_units(
            cents,
            self.usd.clone(),
            self.money_basis,
            &self.bases,
            &self.units,
        )
        .unwrap()
    }
    fn quantity(&self, n: i128) -> MeasuredQty {
        MeasuredQty::from_exact(
            ExactQty::new(n, 0, MeasUnit(4)),
            self.per.measurand().clone(),
            &self.quantities,
            &mut WorkBudget::default(),
        )
        .unwrap()
    }
    fn rounding(&self) -> Rounding {
        Rounding {
            site: RoundingSiteId::new("price-replay-test.cash").unwrap(),
            rule: RoundingRule::HalfEven,
            scale: 2,
        }
    }
    fn process(&self, spec: PriceProcessSpec, opening: i128) -> PriceProcess {
        PriceProcess::new(
            spec,
            self.per.clone(),
            self.money(opening),
            WorldConditionId(id(2)),
            ProcessEvidence {
                source: EvidenceRef { digest: id(3) },
                class: EvidenceClass::Assumed,
            },
            &self.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
    fn scenario(&self) -> Scenario {
        let process = self.process(
            PriceProcessSpec::NearRandomWalk {
                sigma: Ratio::ZERO,
                step: YearFraction::ONE,
            },
            2150,
        );
        let economics = HarvestEconomics {
            basis: DcfBasis {
                world: WorldKind::Sim {
                    world: WorldId(id(4)),
                    truth: TruthCommitment::new(
                        FamilyDigest(id(5)),
                        id(6),
                        vec![],
                        HostId::new("replay-fixture").unwrap(),
                    )
                    .unwrap(),
                },
                cash: CashBasis {
                    support: self.per.support(),
                    per: None,
                },
                unit: self.usd.clone(),
                money: self.money_basis,
            },
            timber_rights: vec![RightsBundleRef(id(7))],
            residual: Some(ResidualValue {
                rights: vec![RightsBundleRef(id(8))],
                amount: self.money(50_000),
                continuation: ContinuationDigest(id(9)),
            }),
            carry: CarryTreatment::Included,
            source: source(10),
            available_at: year(0),
            rate: RateClaim {
                value: ratio(1, 20),
                basis: self.money_basis,
                valuation_at: year(0),
                compounding: Compounding::Annual,
                day_count: DayCount::Act365Fixed,
                source: RateSource::Assumed,
            },
            rate_source: source(11),
            rate_available_at: year(0),
        };
        let opportunities = (0..=2)
            .map(|n| HarvestOpportunity {
                at: year(n),
                settlement_at: year(n),
                yield_quantity: self.quantity(10),
                cut_cost: self.money(1000),
                hold_cost: self.money(if n == 2 { 0 } else { 3500 }),
            })
            .collect::<Vec<_>>();
        let policies = vec![
            policy(
                20,
                &opportunities,
                vec![HarvestRule::Cut, HarvestRule::Hold, HarvestRule::Cut],
            ),
            policy(
                21,
                &opportunities,
                vec![HarvestRule::Hold, HarvestRule::Hold, HarvestRule::Cut],
            ),
        ];
        Scenario {
            process,
            economics,
            opportunities,
            policies,
            identity: DrawIdentity {
                space: RealizationSpaceId(id(12)),
                r: RealizationIdx(3),
                family: "stumpage".into(),
                member: "martingale".into(),
                entity: "stand-1".into(),
                link: DrawLink::None,
            },
            opening: release(year(0), 0, 13),
            releases: vec![release(year(1), 0, 14), release(year(2), 0, 15)],
            day_count: DayCount::Act365Fixed,
            position: ProcessPosition::Scalar,
            report_at: year(3),
            first_counter: 0,
        }
    }
    fn run(&self, s: &Scenario) -> PricePolicyReplay {
        replay_price_policies(
            &s.request(),
            &control(&NeverCancel),
            &self.context(),
            &self.rounding(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
}
struct Scenario {
    process: PriceProcess,
    economics: HarvestEconomics,
    opportunities: Vec<HarvestOpportunity>,
    policies: Vec<DeclaredHarvestPolicy>,
    identity: DrawIdentity,
    opening: PriceRelease,
    releases: Vec<PriceRelease>,
    day_count: DayCount,
    position: ProcessPosition,
    report_at: ForestTime,
    first_counter: u64,
}
impl Scenario {
    fn request(&self) -> PriceReplayRequest<'_> {
        PriceReplayRequest {
            process: &self.process,
            identity: &self.identity,
            kernel_word: 0x4550_0041,
            initial_position: self.position,
            first_counter: self.first_counter,
            opening: self.opening,
            releases: &self.releases,
            process_day_count: self.day_count,
            opportunities: &self.opportunities,
            economics: &self.economics,
            policies: &self.policies,
            report_at: self.report_at,
        }
    }
}
fn control(cancel: &dyn CancelProbe) -> KernelCtl<'_> {
    KernelCtl {
        seed: PhiloxKey {
            seed: 0x1122_3344_5566_7788,
            tile: 0x9911_2233,
            kernel: 42,
        },
        now: ForestTime::EPOCH,
        budget: ControlBudget {
            stand_years: 0,
            solver_iters: 100_000,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel,
    }
}
fn policy(n: u8, dates: &[HarvestOpportunity], rules: Vec<HarvestRule>) -> DeclaredHarvestPolicy {
    DeclaredHarvestPolicy {
        id: id(n),
        declared_at: ForestTime::EPOCH,
        source: source(22),
        source_available_at: ForestTime::EPOCH,
        rules: dates
            .iter()
            .zip(rules)
            .map(|(o, rule)| DatedHarvestRule { at: o.at, rule })
            .collect(),
    }
}
fn assert_code(f: &Fixture, s: &Scenario, code: u16) {
    let e = replay_price_policies(
        &s.request(),
        &control(&NeverCancel),
        &f.context(),
        &f.rounding(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    assert_eq!(
        e.code(),
        Some(fforest_core::refusal::RefusalCode(code)),
        "{e}"
    );
}

#[test]
fn fixed_age_replay_prices_once_and_matches_independent_dated_cash_identity() {
    let f = Fixture::new();
    let s = f.scenario();
    let result = f.run(&s);
    let early = result.policy(id(20)).unwrap();
    let late = result.policy(id(21)).unwrap();
    assert_eq!(early.valuation().total().amount.mantissa, 70_500);
    assert_eq!(early.settlement().gross().mantissa, 21_500);
    assert_eq!(late.valuation().total().amount.mantissa, 57_438);
    let expected = WideFrac::integer(670)
        .mul(&fraction(400, 441), &mut WorkBudget::default())
        .unwrap()
        .sub(&fraction(100, 3), &mut WorkBudget::default())
        .unwrap();
    match &late.valuation().total().record.bounds {
        DiscountBounds::Exact(bytes) => assert_eq!(
            WideFrac::from_bytes(bytes, &mut WorkBudget::default()).unwrap(),
            expected
        ),
        other => panic!("integer annual dates should be exact: {other:?}"),
    }
    for p in result.policies() {
        assert_eq!(
            p.cash()
                .lines()
                .iter()
                .filter(|line| matches!(line.purpose, CashPurpose::Disposal { .. }))
                .count(),
            1
        );
        assert_eq!(p.terminal().len(), 1);
        assert!(p.decisions().last().unwrap().action() == HarvestAction::Cut);
        assert_eq!(
            p.cash().lines()[0].source.reference.digest,
            Digest32::derive(
                "fforest-market/value/generated-harvest-cash-source-v1",
                p.cash_source_p8(),
            )
        );
    }
    assert_eq!(result.evidence(), &EvidenceClass::Assumed);
    assert_eq!(
        canonical::encode(&canonical::decode(result.p8_bytes()).unwrap()).unwrap(),
        result.p8_bytes()
    );
}

#[test]
fn settlement_lag_is_discounted_and_never_adds_an_implicit_holding_cost() {
    let f = Fixture::new();
    let mut s = f.scenario();
    s.opportunities[0].settlement_at = year(1);
    let result = f.run(&s);
    let early = result.policy(id(20)).unwrap();
    assert_eq!(early.settlement().decision_at(), year(0));
    assert_eq!(early.settlement().settlement_at(), year(1));
    assert_eq!(early.valuation().total().amount.mantissa, 67_143);
    assert!(
        early
            .cash()
            .lines()
            .iter()
            .filter(|l| l.purpose == CashPurpose::Carry)
            .all(|l| l.cash.amount.mantissa == 0)
    );
}

#[test]
fn included_carry_cannot_skip_the_origin_to_first_harvest_interval() {
    let f = Fixture::new();
    let mut s = f.scenario();
    s.opportunities = vec![s.opportunities[1].clone()];
    s.opportunities[0].hold_cost = f.money(0);
    s.policies = vec![policy(20, &s.opportunities, vec![HarvestRule::Cut])];
    // Without an origin opportunity there is no declaration of the first
    // year's carry. A fabricated zero leg cannot make that omission complete.
    assert_code(&f, &s, 108);

    // A caller may still explicitly exclude carry and begin decisions later.
    s.economics.carry = CarryTreatment::Excluded;
    let result = f.run(&s);
    let outcome = result.policy(id(20)).unwrap();
    assert_eq!(outcome.settlement().decision_at(), year(1));
    assert!(
        outcome
            .cash()
            .lines()
            .iter()
            .all(|line| line.purpose != CashPurpose::Carry)
    );
}

fn seasonal_fixture(f: &Fixture) -> Scenario {
    let mut s = f.scenario();
    s.process = f.process(
        PriceProcessSpec::Seasonal {
            base: f.money(100),
            quarterly_mult: [ratio(2, 1), Ratio::ONE, ratio(1, 2), ratio(1, 2)],
            sigma: Ratio::ZERO,
        },
        100,
    );
    s.position = ProcessPosition::Quarter(1);
    s.day_count = DayCount::Thirty360;
    s.releases = (1..=3).map(|q| release(quarter(q), 20, 30 + q)).collect();
    s.opportunities = (1..=3)
        .map(|q| HarvestOpportunity {
            at: quarter(q),
            settlement_at: quarter(q),
            yield_quantity: f.quantity(100),
            cut_cost: f.money(0),
            hold_cost: f.money(0),
        })
        .collect();
    s.economics.rate.value = Ratio::ZERO;
    s.economics.carry = CarryTreatment::Excluded;
    s.economics.residual = None;
    s.policies = vec![policy(
        20,
        &s.opportunities,
        vec![
            HarvestRule::PriceAtLeast(f.money(150)),
            HarvestRule::PriceAtLeast(f.money(150)),
            HarvestRule::Cut,
        ],
    )];
    s
}

#[test]
fn delayed_quote_drives_action_but_hidden_current_price_settles_sale() {
    let f = Fixture::new();
    let s = seasonal_fixture(&f);
    let result = f.run(&s);
    let p = result.policy(id(20)).unwrap();
    assert_eq!(p.decisions().len(), 2);
    assert_eq!(p.decisions()[0].action(), HarvestAction::Hold);
    assert_eq!(p.decisions()[0].quote().unwrap().release(), s.opening);
    assert_eq!(p.decisions()[1].action(), HarvestAction::Cut);
    assert_eq!(p.decisions()[1].quote().unwrap().release(), s.releases[0]);
    assert!((p.decisions()[1].quote().unwrap().price().major_units() - 2.0).abs() < 1e-12);
    assert_eq!(p.settlement().price().fraction(), &WideFrac::integer(1));
    assert_eq!(p.settlement().gross().mantissa, 10_000);
    assert_eq!(p.settlement().price_release(), s.releases[1]);
    assert_eq!(p.cash().lines()[0].available_at, s.releases[1].available_at);
    let observations = format!("{:?}", p.decisions());
    for hidden in ["seed", "counter", "regime", "innovation", "tile"] {
        assert!(!observations.contains(hidden));
    }
}

#[test]
fn future_prices_and_release_clock_changes_cannot_change_past_actions() {
    let f = Fixture::new();
    let mut s = seasonal_fixture(&f);
    let original = f.run(&s);
    s.process = f.process(
        PriceProcessSpec::Seasonal {
            base: f.money(100),
            quarterly_mult: [ratio(2, 1), Ratio::ONE, ratio(1, 4), ratio(3, 4)],
            sigma: Ratio::ZERO,
        },
        100,
    );
    s.releases[2].available_at = quarter(3).checked_add_days(70).unwrap();
    let changed = f.run(&s);
    let a = original.policy(id(20)).unwrap();
    let b = changed.policy(id(20)).unwrap();
    assert_eq!(a.settlement().gross(), b.settlement().gross());
    assert_eq!(
        a.decisions()
            .iter()
            .map(|d| (d.at(), d.action(), d.reason()))
            .collect::<Vec<_>>(),
        b.decisions()
            .iter()
            .map(|d| (d.at(), d.action(), d.reason()))
            .collect::<Vec<_>>()
    );
    assert_ne!(original.inputs(), changed.inputs());
    assert_ne!(
        original.path().digest().unwrap(),
        changed.path().digest().unwrap()
    );
}

#[test]
fn newest_effective_visible_quote_wins_over_late_arriving_older_price() {
    let f = Fixture::new();
    let mut s = seasonal_fixture(&f);
    s.releases[0].available_at = quarter(2);
    s.releases[1].available_at = quarter(2);
    let result = f.run(&s);
    let p = result.policy(id(20)).unwrap();
    assert_eq!(p.decisions()[1].quote().unwrap().release(), s.releases[1]);
    assert_eq!(p.decisions()[1].action(), HarvestAction::Hold);
    assert_eq!(p.decisions()[2].reason(), DecisionReason::DeclaredCut);
}

#[test]
fn absent_quote_holds_until_a_declared_terminal_cut() {
    let f = Fixture::new();
    let mut s = seasonal_fixture(&f);
    s.opening.available_at = quarter(3);
    s.releases[0].available_at = quarter(3);
    s.releases[1].available_at = quarter(3);
    let result = f.run(&s);
    let p = result.policy(id(20)).unwrap();
    assert_eq!(p.decisions()[0].reason(), DecisionReason::NoVisibleQuote);
    assert_eq!(p.decisions()[1].reason(), DecisionReason::NoVisibleQuote);
    assert!(p.decisions()[0].quote().is_none());
    assert_eq!(p.decisions()[2].reason(), DecisionReason::DeclaredCut);
}

#[test]
fn hidden_regime_cannot_change_controls_before_its_price_release() {
    let f = Fixture::new();
    let mut s = f.scenario();
    s.process = f.process(
        PriceProcessSpec::RegimeShift {
            levels: [f.money(10_000), f.money(1000)],
            p_stay: [Ratio::ONE, Ratio::ONE],
            sigma: Ratio::ZERO,
            step: YearFraction::ONE,
        },
        2150,
    );
    s.position = ProcessPosition::Regime(0);
    s.releases[0].available_at = year(2).checked_add_days(1).unwrap();
    s.releases[1].available_at = year(3);
    s.policies = vec![policy(
        20,
        &s.opportunities,
        vec![
            HarvestRule::PriceAtLeast(f.money(2500)),
            HarvestRule::PriceAtLeast(f.money(2500)),
            HarvestRule::Cut,
        ],
    )];
    let high = f.run(&s);
    s.position = ProcessPosition::Regime(1);
    let low = f.run(&s);
    assert_eq!(
        high.policy(id(20)).unwrap().decisions(),
        low.policy(id(20)).unwrap().decisions()
    );
    assert_ne!(
        high.policy(id(20)).unwrap().settlement().gross(),
        low.policy(id(20)).unwrap().settlement().gross()
    );
}

#[test]
fn unit_price_is_not_rounded_before_multiplying_harvest_quantity() {
    let f = Fixture::new();
    let mut s = seasonal_fixture(&f);
    s.process = f.process(
        PriceProcessSpec::Seasonal {
            base: f.money(100),
            quarterly_mult: [
                ratio(10049, 10000),
                ratio(9951, 10000),
                Ratio::ONE,
                Ratio::ONE,
            ],
            sigma: Ratio::ZERO,
        },
        100,
    );
    s.policies[0].rules[0].rule = HarvestRule::Cut;
    let result = f.run(&s);
    let p = result.policy(id(20)).unwrap();
    assert_eq!(p.settlement().gross().mantissa, 10_049);
    let unit_export = s
        .process
        .export(
            result.path().observations()[0].price(),
            &f.rounding(),
            &f.context(),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    assert_eq!(unit_export.amount().mantissa * 100, 10_000);
}

#[test]
fn exact_opening_money_threshold_ties_cut_in_both_directions() {
    let f = Fixture::new();
    for cents in [1, 3] {
        let mut s = f.scenario();
        s.process = f.process(
            PriceProcessSpec::NearRandomWalk {
                sigma: Ratio::ZERO,
                step: YearFraction::ONE,
            },
            cents,
        );
        let threshold = if cents == 3 {
            HarvestRule::PriceAtLeast(f.money(cents))
        } else {
            HarvestRule::PriceAtMost(f.money(cents))
        };
        s.policies = vec![policy(
            20,
            &s.opportunities,
            vec![threshold, HarvestRule::Hold, HarvestRule::Cut],
        )];
        let result = f.run(&s);
        let first = &result.policy(id(20)).unwrap().decisions()[0];
        assert_eq!(first.action(), HarvestAction::Cut);
        assert_eq!(first.reason(), DecisionReason::ThresholdMet);
        assert_eq!(
            first.quote().unwrap().price().exact_opening_money(),
            Some(&f.money(cents))
        );
        assert!(String::from_utf8_lossy(result.p8_bytes()).contains("\"exact_opening_money\":"));
    }
}

#[test]
fn zero_volatility_continuations_preserve_monetary_threshold_ties() {
    let f = Fixture::new();
    for cents in [1, 3] {
        let mut s = f.scenario();
        s.process = f.process(
            PriceProcessSpec::NearRandomWalk {
                sigma: Ratio::ZERO,
                step: YearFraction::ONE,
            },
            cents,
        );
        let threshold = if cents == 3 {
            HarvestRule::PriceAtLeast(f.money(cents))
        } else {
            HarvestRule::PriceAtMost(f.money(cents))
        };
        s.policies = vec![policy(
            20,
            &s.opportunities,
            vec![HarvestRule::Hold, threshold, HarvestRule::Cut],
        )];
        let result = f.run(&s);
        let outcome = result.policy(id(20)).unwrap();
        assert_eq!(outcome.settlement().decision_at(), year(1));
        assert_eq!(
            outcome.decisions()[1].reason(),
            DecisionReason::ThresholdMet
        );
        assert_eq!(
            outcome.decisions()[1]
                .quote()
                .unwrap()
                .release()
                .effective_at,
            year(1)
        );
        assert_eq!(
            outcome.decisions()[1]
                .quote()
                .unwrap()
                .price()
                .exact_opening_money(),
            Some(&f.money(cents))
        );
    }
}

#[test]
fn exact_opening_price_times_fractional_yield_rounds_only_the_true_half_cent() {
    let f = Fixture::new();
    for (cents, expected_minor) in [(1, 0), (3, 2)] {
        let mut s = f.scenario();
        s.process = f.process(
            PriceProcessSpec::NearRandomWalk {
                sigma: Ratio::ZERO,
                step: YearFraction::ONE,
            },
            cents,
        );
        for opportunity in &mut s.opportunities {
            opportunity.yield_quantity = MeasuredQty::from_ratio(
                ratio(1, 2),
                MeasUnit(4),
                f.per.measurand().clone(),
                &f.quantities,
            )
            .unwrap();
        }
        let result = f.run(&s);
        let first = result.policy(id(20)).unwrap();
        assert_eq!(
            first.settlement().price().fraction(),
            &fraction(cents as i64, 100)
        );
        assert_eq!(first.settlement().gross().mantissa, expected_minor);
        let continued = result.policy(id(21)).unwrap();
        assert_eq!(continued.settlement().gross().mantissa, expected_minor);
    }
}

#[test]
fn identity_composition_matches_core_and_policy_order_does_not_change_draws() {
    let f = Fixture::new();
    let mut s = f.scenario();
    s.process = f.process(
        PriceProcessSpec::NearRandomWalk {
            sigma: ratio(1, 5),
            step: YearFraction::ONE,
        },
        2150,
    );
    s.first_counter = (1u64 << 35) + 19;
    let result = f.run(&s);
    let identity = PhiloxKey::derive(&s.identity, s.request().kernel_word).unwrap();
    let key = kernelctl::draw_key(&control(&NeverCancel).seed, &identity);
    let opening = s
        .process
        .start(
            SuppliedDrawKey {
                seed: key.seed,
                tile: key.tile,
                kernel: key.kernel,
            },
            s.position,
            s.first_counter,
        )
        .unwrap();
    let expected = s
        .process
        .path(&opening, &s.releases, &f.context(), MAX_REPLAY_STEPS)
        .unwrap();
    assert_eq!(
        expected.p8_bytes().unwrap(),
        result.path().p8_bytes().unwrap()
    );
    s.policies.reverse();
    s.opportunities.reverse();
    s.policies.iter_mut().for_each(|p| p.rules.reverse());
    let permuted = f.run(&s);
    assert_eq!(result.p8_bytes(), permuted.p8_bytes());
    s.identity.entity.push_str("-other");
    let changed = f.run(&s);
    assert_ne!(result.draw(), changed.draw());
    assert_ne!(
        result.path().observations()[0].price(),
        changed.path().observations()[0].price()
    );
}

#[test]
fn a_second_policy_cannot_steal_or_advance_the_first_policys_draws() {
    let f = Fixture::new();
    let mut s = f.scenario();
    s.process = f.process(
        PriceProcessSpec::MeanReverting {
            anchor: OuAnchor::LongRunLogMedian(f.money(2150)),
            half_life: YearFraction::new_checked(2, 1).unwrap(),
            sigma: ratio(1, 5),
            step: YearFraction::ONE,
        },
        1800,
    );
    let both = f.run(&s);
    s.policies.retain(|p| p.id == id(21));
    let only = f.run(&s);
    assert_eq!(both.draw(), only.draw());
    assert_eq!(
        both.path().p8_bytes().unwrap(),
        only.path().p8_bytes().unwrap()
    );
    assert_eq!(
        both.policy(id(21)).unwrap().decisions(),
        only.policy(id(21)).unwrap().decisions()
    );
    assert_eq!(
        both.policy(id(21)).unwrap().valuation().total().amount,
        only.policy(id(21)).unwrap().valuation().total().amount
    );
}

#[test]
fn exact_timing_threshold_is_executed_without_rounding_the_crossing() {
    let f = Fixture::new();
    let mut s = seasonal_fixture(&f);
    s.process = f.process(
        PriceProcessSpec::Seasonal {
            base: f.money(2000),
            quarterly_mult: [
                ratio(20_911, 20_000),
                ratio(19_089, 20_000),
                Ratio::ONE,
                Ratio::ONE,
            ],
            sigma: Ratio::ZERO,
        },
        2091,
    );
    s.releases
        .iter_mut()
        .for_each(|r| r.available_at = r.effective_at);
    let provenance = ValuationEvidence {
        cash_basis: s.economics.basis.cash.clone(),
        cash: EvidenceRef { digest: id(40) },
        cash_class: EvidenceClass::Assumed,
        rate: EvidenceRef { digest: id(41) },
        rate_class: EvidenceClass::Assumed,
    };
    let bare = f.money(-26_315);
    let carry = Carry::Included {
        annual: f.money(3500),
    };
    let mut rate = s.economics.rate.clone();
    rate.value = ratio(1, 20);
    let timing = one_step_timing(
        &OneStepTimingRequest {
            basis: TimingBasis {
                condition: s.process.world_condition(),
                price_per: f.per.per(),
                bare: BareContinuation::Supplied(&bare),
                carry: &carry,
                rate: &rate,
                provenance: &provenance,
            },
            yield_now: &f.quantity(100),
            yield_next: &f.quantity(104),
            current_price: &f.money(1800),
            mean_anchor: &f.money(2150),
            persistence: ratio(3, 10),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(
        timing.threshold().unwrap().fraction(),
        &fraction(205_781, 9840)
    );
    s.policies = vec![
        policy(
            20,
            &s.opportunities,
            vec![
                HarvestRule::OneStep(timing.clone()),
                HarvestRule::OneStep(timing),
                HarvestRule::Cut,
            ],
        ),
        policy(
            21,
            &s.opportunities,
            vec![
                HarvestRule::PriceAtLeast(f.money(2091)),
                HarvestRule::Hold,
                HarvestRule::Cut,
            ],
        ),
    ];
    let result = f.run(&s);
    assert_eq!(
        result.policy(id(20)).unwrap().decisions()[0].action(),
        HarvestAction::Hold
    );
    assert_eq!(
        result.policy(id(21)).unwrap().decisions()[0].action(),
        HarvestAction::Cut
    );
    assert!(
        String::from_utf8_lossy(result.inputs_p8()).contains("exact-one-step-harvest-timing-v1")
    );
    // A different world condition must not silently consume the timing policy.
    let other = PriceProcess::new(
        s.process.spec().clone(),
        f.per.clone(),
        f.money(2091),
        WorldConditionId(id(99)),
        ProcessEvidence {
            source: EvidenceRef { digest: id(3) },
            class: EvidenceClass::Assumed,
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    s.process = other;
    assert_code(&f, &s, 102);
}

#[test]
fn availability_date_and_step_mismatches_refuse_before_outcomes() {
    let f = Fixture::new();
    for mutation in 0..6 {
        let mut s = f.scenario();
        match mutation {
            0 => s.policies[0].declared_at = year(1),
            1 => s.policies[0].source_available_at = year(1),
            2 => s.economics.available_at = year(1),
            3 => s.economics.rate_available_at = year(1),
            4 => s.releases[0].effective_at = year(1).checked_add_days(1).unwrap(),
            _ => s.opportunities[0].settlement_at = year(0).checked_add_days(-1).unwrap(),
        }
        assert_code(&f, &s, 108);
    }
}

#[test]
fn world_rights_carry_and_money_contexts_remain_bound() {
    let f = Fixture::new();
    let mut s = f.scenario();
    s.economics.basis.world = WorldKind::Real {
        tenant: TenantId::new("owner").unwrap(),
    };
    assert_code(&f, &s, 114);
    let mut s = f.scenario();
    s.economics.residual.as_mut().unwrap().rights = s.economics.timber_rights.clone();
    assert_code(&f, &s, 218);
    let mut s = f.scenario();
    s.economics.carry = CarryTreatment::Excluded;
    assert_code(&f, &s, 110);
    let mut s = f.scenario();
    s.economics.basis.cash.support = SupportRef(id(100));
    assert_code(&f, &s, 102);
    let mut s = f.scenario();
    s.opportunities[0].cut_cost.mantissa = -1;
    assert_code(&f, &s, 110);
    let mut s = f.scenario();
    s.opportunities[0].yield_quantity = f.quantity(-1);
    assert_code(&f, &s, 218);
    let mut s = f.scenario();
    s.policies[0].rules[2].rule = HarvestRule::Hold;
    assert_code(&f, &s, 110);
}

#[test]
fn evidence_and_release_source_mutations_change_canonical_inputs() {
    let f = Fixture::new();
    let mut s = f.scenario();
    let original = f.run(&s);
    s.economics.source.reference.digest = id(101);
    let source_changed = f.run(&s);
    assert_ne!(original.inputs(), source_changed.inputs());
    assert_eq!(original.draw(), source_changed.draw());
    s.releases[0].source.digest = id(102);
    let release_changed = f.run(&s);
    assert_ne!(source_changed.inputs(), release_changed.inputs());
    assert_ne!(source_changed.draw(), release_changed.draw());
    assert_eq!(
        source_changed
            .policy(id(21))
            .unwrap()
            .valuation()
            .total()
            .amount,
        release_changed
            .policy(id(21))
            .unwrap()
            .valuation()
            .total()
            .amount
    );
}

struct CancelAfter {
    polls: Cell<u64>,
    limit: u64,
}
impl CancelProbe for CancelAfter {
    fn requested(&self) -> bool {
        let n = self.polls.get();
        self.polls.set(n + 1);
        n >= self.limit
    }
}

#[test]
fn cancellation_and_shared_budgets_never_return_partial_policy_results() {
    let f = Fixture::new();
    let s = f.scenario();
    let cancel = CancelAfter {
        polls: Cell::new(0),
        limit: 10,
    };
    let error = replay_price_policies(
        &s.request(),
        &control(&cancel),
        &f.context(),
        &f.rounding(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    assert!(matches!(
        error,
        PriceReplayError::Control(KernelStop::Cancelled { .. })
    ));
    let mut ctl = control(&NeverCancel);
    ctl.budget.solver_iters = 1;
    assert!(matches!(
        replay_price_policies(
            &s.request(),
            &ctl,
            &f.context(),
            &f.rounding(),
            DEFAULT_WORK_LIMIT
        ),
        Err(PriceReplayError::Control(
            KernelStop::BudgetExhausted { .. }
        ))
    ));
    let mut single = f.scenario();
    single.policies.truncate(1);
    let one_used = f.run(&single).exact_work_used();
    assert!(f.run(&s).exact_work_used() > one_used);
    let error = replay_price_policies(
        &s.request(),
        &control(&NeverCancel),
        &f.context(),
        &f.rounding(),
        one_used,
    )
    .unwrap_err();
    assert_eq!(error.code(), Some(fforest_core::refusal::RefusalCode(242)));
    ctl.budget.solver_iters = 100_000;
    ctl.determinism = DeterminismClass::Exact;
    assert_eq!(
        replay_price_policies(
            &s.request(),
            &ctl,
            &f.context(),
            &f.rounding(),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code(),
        Some(fforest_core::refusal::RefusalCode(210))
    );
}
