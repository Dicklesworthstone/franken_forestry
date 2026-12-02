use fforest_claim::EvidenceClass;
use fforest_core::{
    canonical,
    ids::{Digest32, EvidenceRef, MethodEditionId, RoundingSiteId, SourceId, SupportRef},
    money::{
        Compounding, DayCount, FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis,
        MoneyBasisBook, PriceLevel, RateClaim, RateSource, Rounding, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    time::ForestTime,
    units::{
        Basis, BasisSet, ExactQty, MassGreen, MassOvenDry, MeasUnit, MeasurandId,
        MeasuredQty, QuantityKind, Ratio, UnitRegistry,
    },
};
use fforest_market::{
    market::{MarketContext, NotCalibrated, WorldConditionId},
    value::{
        BareContinuation, Carry, CashBasis, CashDenominator, FiniteHarvestTiming,
        FiniteHarvestTimingRequest, OneStepTiming, OneStepTimingRequest, PriceTransition,
        RotationCash, RotationSchedule, TimingBasis, TimingDecision, TimingPriceState,
        TimingYear, ValuationEvidence, finite_harvest_timing, land_expectation_value,
        one_step_timing,
    },
};

struct Fixture {
    quantities: UnitRegistry,
    currencies: FaUnitScales,
    bases: MoneyBasisBook,
    usd: FaUnitRef,
    rate: RateClaim,
    evidence: ValuationEvidence,
    per: MeasuredQty,
    carry: Carry,
    bare: Money,
}

fn id(n: u8) -> Digest32 { Digest32::derive("timing-test-state", &[n]) }
fn frac(n: i64, d: u64) -> WideFrac {
    WideFrac::from_ratio(Ratio::from_parts(n, d).unwrap())
}

impl Fixture {
    fn new() -> Self {
        let quantities = UnitRegistry::embedded().unwrap();
        let usd = FaUnitRef { code: "USD".into(), version: 0 };
        let currencies = FaUnitScales::from_rows([
            (usd.clone(), 2),
            (FaUnitRef { code: "USD".into(), version: 1 }, 2),
            (FaUnitRef { code: "CAD".into(), version: 0 }, 2),
        ]).unwrap();
        let mut bases = MoneyBasisBook::default();
        let basis = bases.intern(MoneyBasis {
            level: PriceLevel::Real { base: ForestTime::EPOCH, deflator: SourceId::new("timing-deflator").unwrap() },
            tax: TaxBasis::PreTax, financing: Financing::Unlevered,
        }).unwrap();
        let cash_per = CashDenominator::new(
            MeasurandId::new(QuantityKind::Area, MethodEditionId::new("timing-area-v1").unwrap(), BasisSet::new()).unwrap(),
            quantities.bind_exact(ExactQty::new(1, 0, MeasUnit(9)), BasisSet::new()).unwrap(),
        ).unwrap();
        let per = MeasuredQty::from_exact(
            ExactQty::new(1, 0, MeasUnit(4)),
            MeasurandId::new(QuantityKind::Mass, MethodEditionId::new("timing-green-tonnes-v1").unwrap(), MassGreen::tags()).unwrap(),
            &quantities, &mut WorkBudget::default(),
        ).unwrap();
        let bare = Money::from_minor_units(-26_315, usd.clone(), basis, &bases, &currencies).unwrap();
        let carry = Carry::Included { annual: Money::from_minor_units(3500, usd.clone(), basis, &bases, &currencies).unwrap() };
        Self {
            quantities, currencies, bases, usd, per, bare, carry,
            rate: RateClaim {
                value: Ratio::new(1, 20).unwrap(), basis, valuation_at: ForestTime::EPOCH,
                compounding: Compounding::Annual, day_count: DayCount::Act365Fixed, source: RateSource::Assumed,
            },
            evidence: ValuationEvidence {
                cash_basis: CashBasis { support: SupportRef(id(99)), per: Some(cash_per) },
                cash: EvidenceRef { digest: id(98) }, cash_class: EvidenceClass::Assumed,
                rate: EvidenceRef { digest: id(97) }, rate_class: EvidenceClass::Assumed,
            },
        }
    }
    fn context(&self) -> MarketContext<'_> {
        MarketContext { quantities: &self.quantities, money_bases: &self.bases, currency_units: &self.currencies }
    }
    fn basis(&self) -> TimingBasis<'_> {
        TimingBasis { condition: WorldConditionId(id(96)), price_per: &self.per,
            bare: BareContinuation::Supplied(&self.bare), carry: &self.carry,
            rate: &self.rate, provenance: &self.evidence }
    }
    fn money(&self, cents: i128) -> Money {
        Money::from_minor_units(cents, self.usd.clone(), self.rate.basis, &self.bases, &self.currencies).unwrap()
    }
    fn quantity(&self, amount: i128) -> MeasuredQty {
        MeasuredQty::from_exact(ExactQty::new(amount, 0, MeasUnit(4)), self.per.measurand().clone(),
            &self.quantities, &mut WorkBudget::default()).unwrap()
    }
    fn rounding(&self) -> Rounding {
        Rounding { site: RoundingSiteId::new("timing.cents").unwrap(), rule: RoundingRule::HalfEven, scale: 2 }
    }
    fn one_step(&self, price_cents: i128, persistence: Ratio) -> OneStepTiming {
        one_step_timing(&OneStepTimingRequest {
            basis: self.basis(), yield_now: &self.quantity(100), yield_next: &self.quantity(104),
            current_price: &self.money(price_cents), mean_anchor: &self.money(2150), persistence,
        }, &self.context(), DEFAULT_WORK_LIMIT).unwrap()
    }
    fn states(&self, cents: &[i128]) -> Vec<TimingPriceState> {
        cents.iter().enumerate().map(|(index, &price)| TimingPriceState { id: id(index as u8), price: self.money(price) }).collect()
    }
    fn years(&self, yields: &[i128]) -> Vec<TimingYear> {
        yields.iter().enumerate().map(|(index, &amount)| TimingYear { age: 25 + index as u16, yield_quantity: self.quantity(amount) }).collect()
    }
    fn solve(&self, states: &[TimingPriceState], arcs: &[PriceTransition], years: &[TimingYear]) -> FiniteHarvestTiming {
        finite_harvest_timing(&FiniteHarvestTimingRequest { basis: self.basis(), states, transitions: arcs, years },
            &self.context(), DEFAULT_WORK_LIMIT).unwrap()
    }
}

fn arc(from: u8, to: u8, n: i64, d: u64) -> PriceTransition {
    PriceTransition { from: id(from), to: id(to), probability: Ratio::from_parts(n, d).unwrap() }
}
fn kat_arcs() -> Vec<PriceTransition> {
    vec![arc(0, 0, 13, 20), arc(0, 1, 7, 20), arc(1, 0, 7, 20), arc(1, 1, 13, 20)]
}

#[test]
fn one_step_plan_known_answers_and_exact_break_even() {
    let f = Fixture::new();
    let low = f.one_step(1800, Ratio::new(3, 10).unwrap());
    let high = f.one_step(2500, Ratio::new(3, 10).unwrap());
    let control = f.one_step(1800, Ratio::new(1, 1).unwrap());
    assert_eq!(low.cut().fraction(), &frac(30_737, 20));
    assert_eq!(low.wait().fraction(), &frac(12_191, 7));
    assert_eq!(control.wait().fraction(), &frac(31_477, 21));
    assert_eq!(high.cut().fraction(), &frac(44_737, 20));
    assert_eq!(high.wait().fraction(), &frac(13_647, 7));
    assert_eq!(low.threshold().unwrap().fraction(), &frac(205_781, 9_840));
    assert!(low.threshold().unwrap().cut_above());
    assert_eq!(low.threshold().unwrap().world_condition(), low.world_condition());
    assert_eq!(low.threshold().unwrap().cash_basis(), &f.evidence.cash_basis);
    assert_eq!(low.threshold(), high.threshold());
    assert_eq!(low.decision(), TimingDecision::Hold);
    assert_eq!(high.decision(), TimingDecision::Cut);
    assert_eq!(control.decision(), TimingDecision::Cut);
    let amount = |value: &fforest_market::value::ExactCashValue| value.round(&f.rounding(), &f.bases, &f.currencies, DEFAULT_WORK_LIMIT).unwrap().0.mantissa;
    assert_eq!((amount(low.cut()), amount(low.wait()), amount(low.wait_gain())), (153685, 174157, 20472));
    assert_eq!(low.threshold().unwrap().round(&f.rounding(), &f.context(), DEFAULT_WORK_LIMIT).unwrap().0.mantissa, 2091);
    assert_eq!(low.calibration(), NotCalibrated);
    assert_eq!(low.evidence(), &EvidenceClass::Assumed);
}

#[test]
fn carry_shift_preserves_exact_one_step_gain() {
    let mut f = Fixture::new();
    let with = f.one_step(1800, Ratio::new(3, 10).unwrap());
    f.carry = Carry::Excluded;
    f.bare = f.money(43_685);
    let without = f.one_step(1800, Ratio::new(3, 10).unwrap());
    assert_eq!(with.wait_gain().fraction(), without.wait_gain().fraction());
    assert_eq!(with.threshold(), without.threshold());
    assert_eq!(without.cut().fraction().sub(with.cut().fraction(), &mut WorkBudget::default()).unwrap(), WideFrac::integer(700));
}

#[test]
fn finite_law_reproduces_the_plan_one_step_values_without_peeking() {
    let f = Fixture::new();
    let states = f.states(&[1800, 2500]);
    let years = f.years(&[100, 104]);
    let result = f.solve(&states, &kat_arcs(), &years);
    for (state, price) in [(id(0), 1800), (id(1), 2500)] {
        let point = f.one_step(price, Ratio::new(3, 10).unwrap());
        let cell = result.cell(25, state).unwrap();
        assert_eq!(cell.cut(), point.cut());
        assert_eq!(cell.wait().unwrap(), point.wait());
        assert_eq!(cell.decision(), point.decision());
        assert_eq!(result.cell(26, state).unwrap().decision(), TimingDecision::ForcedCut);
        assert!(result.cell(26, state).unwrap().wait().is_none());
    }
    assert!(!result.is_price_level_martingale());
    assert!(result.fixed_age_choices().iter().all(|choice| choice.timing_gain().fraction().is_zero()));
}

#[test]
fn contingent_policy_beats_best_fixed_age_only_after_observing_the_current_state() {
    let mut f = Fixture::new();
    f.rate.value = Ratio::new(0, 1).unwrap();
    f.carry = Carry::Excluded;
    f.bare = f.money(0);
    let states = f.states(&[1000, 2000]);
    let years = f.years(&[1, 1, 1]);
    let arcs = vec![arc(0, 0, 1, 2), arc(0, 1, 1, 2), arc(1, 0, 1, 2), arc(1, 1, 1, 2)];
    let result = f.solve(&states, &arcs, &years);
    assert_eq!(result.cell(25, id(0)).unwrap().value().fraction(), &frac(35, 2));
    assert_eq!(result.cell(25, id(1)).unwrap().value().fraction(), &WideFrac::integer(20));
    assert_eq!(result.cell(26, id(0)).unwrap().decision(), TimingDecision::Hold);
    assert_eq!(result.cell(26, id(1)).unwrap().decision(), TimingDecision::Cut);
    let low = result.fixed_age_choices().iter().find(|choice| choice.state() == id(0)).unwrap();
    assert_eq!(low.best_ages(), [26, 27]);
    assert_eq!(low.value().fraction(), &WideFrac::integer(15));
    assert_eq!(low.timing_gain().fraction(), &frac(5, 2));
    let high = result.fixed_age_choices().iter().find(|choice| choice.state() == id(1)).unwrap();
    assert_eq!(high.best_ages(), [25]);
    assert!(high.timing_gain().fraction().is_zero());
}

#[test]
fn bounded_price_martingale_has_no_invented_timing_gain() {
    let mut f = Fixture::new();
    f.rate.value = Ratio::new(0, 1).unwrap();
    f.carry = Carry::Excluded;
    f.bare = f.money(0);
    let states = f.states(&[0, 1000, 2000]);
    let years = f.years(&[1, 1, 1, 1, 1]);
    let arcs = vec![arc(0, 0, 1, 1), arc(1, 0, 1, 2), arc(1, 2, 1, 2), arc(2, 2, 1, 1)];
    let result = f.solve(&states, &arcs, &years);
    assert!(result.is_price_level_martingale());
    for cell in result.cells() {
        assert_eq!(cell.decision(), if cell.age() == 29 { TimingDecision::ForcedCut } else { TimingDecision::Either });
    }
    for fixed in result.fixed_age_choices() {
        assert_eq!(fixed.best_ages(), [25, 26, 27, 28, 29]);
        assert!(fixed.timing_gain().fraction().is_zero());
    }
}

#[test]
fn finite_policy_and_fixed_comparator_share_the_end_year_carry_shift() {
    let mut f = Fixture::new();
    let states = f.states(&[1800, 2500]);
    let years = f.years(&[100, 104, 107, 109]);
    let with = f.solve(&states, &kat_arcs(), &years);
    f.carry = Carry::Excluded;
    f.bare = f.money(43_685);
    let without = f.solve(&states, &kat_arcs(), &years);
    for (a, b) in with.cells().iter().zip(without.cells()) {
        assert_eq!(a.decision(), b.decision());
        assert_eq!(b.value().fraction().sub(a.value().fraction(), &mut WorkBudget::default()).unwrap(), WideFrac::integer(700));
    }
    for (a, b) in with.fixed_age_choices().iter().zip(without.fixed_age_choices()) {
        assert_eq!(a.best_ages(), b.best_ages());
        assert_eq!(a.timing_gain().fraction(), b.timing_gain().fraction());
    }
}

// Independent small Fraction oracle: enumerate complete price paths under
// every possible nonanticipating Markov policy. It uses no Bellman recursion,
// no expected-price matrix propagation and no production timing internals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rat(i128, i128);
impl Rat {
    fn new(n: i128, d: i128) -> Self {
        fn gcd(mut a: i128, mut b: i128) -> i128 { while b != 0 { (a, b) = (b, a % b); } a }
        let g = gcd(n.abs(), d.abs());
        let sign = if d < 0 { -1 } else { 1 };
        Self(n / g * sign, d / g * sign)
    }
    fn add(self, other: Self) -> Self { Self::new(self.0 * other.1 + other.0 * self.1, self.1 * other.1) }
    fn mul(self, other: Self) -> Self { Self::new(self.0 * other.0, self.1 * other.1) }
    fn greater(self, other: Self) -> bool { self.0 * other.1 > other.0 * self.1 }
    fn wide(self) -> WideFrac { frac(self.0 as i64, self.1 as u64) }
}

struct Oracle {
    prices: [i128; 2], yields: [i128; 3], low_probability: [Rat; 2],
    beta: Rat, bare: i128, carry: i128,
}
impl Oracle {
    fn enumerate(&self, opening: usize, age: usize, policy: u8) -> Rat {
        fn path(o: &Oracle, state: usize, age: usize, policy: u8, discount: Rat, probability: Rat, paid: Rat) -> Rat {
            if age == 2 || policy & (1 << (age * 2 + state)) != 0 {
                let cut = Rat::new(o.yields[age] * o.prices[state] + o.bare, 1);
                return probability.mul(paid.add(discount.mul(cut)));
            }
            let next_discount = discount.mul(o.beta);
            let paid = paid.add(next_discount.mul(Rat::new(-o.carry, 1)));
            let low = o.low_probability[state];
            let high = Rat::new(low.1 - low.0, low.1);
            path(o, 0, age + 1, policy, next_discount, probability.mul(low), paid)
                .add(path(o, 1, age + 1, policy, next_discount, probability.mul(high), paid))
        }
        path(self, opening, age, policy, Rat::new(1, 1), Rat::new(1, 1), Rat::new(0, 1))
    }
}

#[test]
fn dynamic_policy_matches_all_policies_and_paths_on_24_independent_worlds() {
    for world in 0..24 {
        let mut f = Fixture::new();
        f.bare = f.money((-7 + world % 5) * 100);
        f.carry = Carry::Included { annual: f.money((world % 3) * 100) };
        let oracle = Oracle {
            prices: [4 + world % 5, 17 + world % 3],
            yields: [10 + world % 7, 11 + world % 4, 13 + world % 3],
            low_probability: [Rat::new(1 + world % 3, 4), Rat::new(1 + (world * 2) % 3, 4)],
            beta: Rat::new(20, 21), bare: -7 + world % 5, carry: world % 3,
        };
        let states = f.states(&oracle.prices.map(|p| p * 100));
        let years = f.years(&oracle.yields);
        let mut arcs = Vec::new();
        for from in 0..2 {
            let p = oracle.low_probability[from];
            arcs.extend([arc(from as u8, 0, p.0 as i64, p.1 as u64), arc(from as u8, 1, (p.1 - p.0) as i64, p.1 as u64)]);
        }
        let result = f.solve(&states, &arcs, &years);
        for age in 0..3 {
            for state in 0..2 {
                let optimum = (0..16).map(|policy| oracle.enumerate(state, age, policy))
                    .reduce(|a, b| if b.greater(a) { b } else { a }).unwrap();
                assert_eq!(result.cell(25 + age as u16, id(state as u8)).unwrap().value().fraction(), &optimum.wide(), "world {world}, age {age}, state {state}");
            }
        }
        for state in 0..2 {
            let fixed: Vec<_> = [0b0011, 0b1100, 0b0000].map(|policy| oracle.enumerate(state, 0, policy)).to_vec();
            let optimum = fixed.iter().copied().reduce(|a, b| if b.greater(a) { b } else { a }).unwrap();
            let best_ages: Vec<_> = fixed.iter().enumerate().filter_map(|(index, value)| (*value == optimum).then_some(25 + index as u16)).collect();
            let choice = result.fixed_age_choices().iter().find(|choice| choice.state() == id(state as u8)).unwrap();
            assert_eq!(choice.value().fraction(), &optimum.wide());
            assert_eq!(choice.best_ages(), best_ages);
        }
    }
}

#[test]
fn canonical_records_ignore_input_permutations_and_preserve_evidence() {
    let mut f = Fixture::new();
    let mut states = f.states(&[1800, 2500]);
    let mut years = f.years(&[100, 104, 108]);
    let mut arcs = kat_arcs();
    let a = f.solve(&states, &arcs, &years);
    states.reverse(); years.reverse(); arcs.reverse();
    let b = f.solve(&states, &arcs, &years);
    assert_eq!(a.inputs_p8(), b.inputs_p8());
    assert_eq!(a.p8_bytes().unwrap(), b.p8_bytes().unwrap());
    assert_eq!(a.digest().unwrap(), b.digest().unwrap());
    let record = canonical::decode(&a.p8_bytes().unwrap()).unwrap();
    assert_eq!(record.get("calibration").unwrap().as_str(), Some("NotCalibrated"));
    assert_eq!(record.get("cells").unwrap().as_array().unwrap().len(), 6);
    f.evidence.cash = EvidenceRef { digest: id(81) };
    f.evidence.cash_class = EvidenceClass::Assertion;
    let c = f.solve(&states, &arcs, &years);
    assert_ne!(a.inputs(), c.inputs());
    assert_eq!(c.evidence(), &EvidenceClass::Assertion);
}

#[test]
fn every_transition_row_is_admitted_without_renormalizing_or_dropping_bad_rows() {
    let f = Fixture::new();
    let states = f.states(&[1800, 2500]);
    let years = f.years(&[100, 104]);
    let check = |arcs: &[PriceTransition]| finite_harvest_timing(&FiniteHarvestTimingRequest {
        basis: f.basis(), states: &states, transitions: arcs, years: &years,
    }, &f.context(), DEFAULT_WORK_LIMIT).unwrap_err().code().0;
    assert_eq!(check(&[arc(0, 0, 1, 2), arc(1, 1, 1, 1)]), 210);
    assert_eq!(check(&[arc(0, 0, 3, 2), arc(1, 1, 1, 1)]), 210);
    assert_eq!(check(&[arc(0, 0, 1, 1)]), 210);
    assert_eq!(check(&[arc(0, 0, 1, 1), arc(1, 1, 1, 1), arc(0, 1, 0, 1)]), 210);
    assert_eq!(check(&[arc(0, 0, 1, 1), arc(1, 1, 1, 1), arc(0, 0, 1, 1)]), 218);
    assert_eq!(check(&[arc(0, 0, 1, 1), arc(1, 7, 1, 1)]), 218);
}

#[test]
fn mismatched_units_money_origins_and_years_refuse_before_solving() {
    let f = Fixture::new();
    let states = f.states(&[1800, 2500]);
    let years = f.years(&[100, 104]);
    let arcs = kat_arcs();
    let check = |states: &[TimingPriceState], years: &[TimingYear], basis: TimingBasis<'_>| finite_harvest_timing(
        &FiniteHarvestTimingRequest { basis, states, transitions: &arcs, years },
        &f.context(), DEFAULT_WORK_LIMIT).unwrap_err().code().0;
    let mut changed = states.clone();
    changed[1].price.unit.code = "CAD".into();
    assert_eq!(check(&changed, &years, f.basis()), 116);
    changed = states.clone(); changed[1].price.unit.version = 1;
    assert_eq!(check(&changed, &years, f.basis()), 115);
    changed = states.clone(); changed[1].id = changed[0].id;
    assert_eq!(check(&changed, &years, f.basis()), 218);
    let mut changed_years = years.clone(); changed_years[1].age = 27;
    assert_eq!(check(&states, &changed_years, f.basis()), 218);
    changed_years = years.clone();
    changed_years[1].yield_quantity = MeasuredQty::from_exact(
        ExactQty::new(104, 0, MeasUnit(4)),
        MeasurandId::new(QuantityKind::Mass, MethodEditionId::new("different-edition").unwrap(), MassGreen::tags()).unwrap(),
        &f.quantities, &mut WorkBudget::default()).unwrap();
    assert_eq!(check(&states, &changed_years, f.basis()), 113);
    changed_years[1].yield_quantity = MeasuredQty::from_exact(
        ExactQty::new(104, 0, MeasUnit(4)),
        MeasurandId::new(QuantityKind::Mass, f.per.measurand().method.clone(), MassOvenDry::tags()).unwrap(),
        &f.quantities, &mut WorkBudget::default()).unwrap();
    assert_eq!(check(&states, &changed_years, f.basis()), 105);
    changed_years[1].yield_quantity = MeasuredQty::from_f64(104.0, MeasUnit(4), f.per.measurand().clone(), &f.quantities, &mut WorkBudget::default()).unwrap();
    assert_eq!(check(&states, &changed_years, f.basis()), 121);
    let zero = f.quantity(0); let mut basis = f.basis(); basis.price_per = &zero;
    assert_eq!(check(&states, &years, basis), 107);
    let mut nominal = f.rate.clone(); nominal.value = Ratio::new(-1, 1).unwrap();
    let mut basis = f.basis(); basis.rate = &nominal;
    assert_eq!(check(&states, &years, basis), 210);
    assert_eq!(finite_harvest_timing(&FiniteHarvestTimingRequest { basis: f.basis(), states: &states, transitions: &arcs, years: &years },
        &f.context(), 0).unwrap_err().code().0, 242);
}

#[test]
fn exact_lev_continuation_is_used_once_without_display_rounding() {
    let f = Fixture::new();
    let rotation = RotationSchedule { years: 28, cash: vec![
        RotationCash { year: 0, amount: f.money(-30_000) },
        RotationCash { year: 15, amount: f.money(16_000) },
        RotationCash { year: 28, amount: f.money(215_000) },
    ], carry: f.carry.clone() };
    let lev = land_expectation_value(&rotation, &f.rate, &f.bases, &f.currencies, &f.evidence, DEFAULT_WORK_LIMIT).unwrap();
    let states = f.states(&[1800]);
    let years = f.years(&[100]);
    let arcs = [arc(0, 0, 1, 1)];
    let mut basis = f.basis(); basis.bare = BareContinuation::Rotation(&lev);
    let request = FiniteHarvestTimingRequest { basis, states: &states, transitions: &arcs, years: &years };
    let result = finite_harvest_timing(&request, &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    let expected = WideFrac::integer(1800).add(lev.value().fraction(), &mut WorkBudget::default()).unwrap();
    assert_eq!(result.cell(25, id(0)).unwrap().value().fraction(), &expected);
    assert_ne!(result.cell(25, id(0)).unwrap().value().fraction(), &frac(30_737, 20));
    let excluded = Carry::Excluded;
    let mut mismatch = request; mismatch.basis.carry = &excluded;
    assert_eq!(finite_harvest_timing(&mismatch, &f.context(), DEFAULT_WORK_LIMIT).unwrap_err().code().0, 117);
}

#[test]
fn zero_slope_and_negative_algebraic_crossings_are_not_fake_thresholds() {
    let mut f = Fixture::new();
    f.carry = Carry::Excluded;
    f.bare = f.money(0);
    f.rate.value = Ratio::new(0, 1).unwrap();
    let quantity = f.quantity(100);
    let price = f.money(1800);
    let anchor = f.money(2150);
    let request = OneStepTimingRequest { basis: f.basis(), yield_now: &quantity, yield_next: &quantity,
        current_price: &price, mean_anchor: &anchor, persistence: Ratio::new(1, 1).unwrap() };
    let tied = one_step_timing(&request, &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(tied.decision(), TimingDecision::Either);
    assert!(tied.threshold().is_none());
    f.rate.value = Ratio::new(1, 20).unwrap();
    f.carry = Carry::Included { annual: f.money(3500) };
    let request = OneStepTimingRequest { basis: f.basis(), yield_now: &quantity, yield_next: &quantity,
        current_price: &price, mean_anchor: &anchor, persistence: Ratio::new(1, 1).unwrap() };
    let always_cut = one_step_timing(&request, &f.context(), DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(always_cut.decision(), TimingDecision::Cut);
    assert!(always_cut.threshold().is_none());
}

#[test]
fn a_martingale_can_have_option_value_from_fixed_continuation() {
    let mut f = Fixture::new();
    f.rate.value = Ratio::new(1, 1).unwrap();
    f.carry = Carry::Excluded;
    f.bare = f.money(200);
    let states = f.states(&[0, 100, 200]);
    let years = f.years(&[0, 2, 6]);
    let arcs = vec![arc(0, 0, 1, 1), arc(1, 0, 1, 2), arc(1, 2, 1, 2), arc(2, 2, 1, 1)];
    let result = f.solve(&states, &arcs, &years);
    assert!(result.is_price_level_martingale());
    assert_eq!(result.cell(25, id(1)).unwrap().value().fraction(), &frac(9, 4));
    let choice = result.fixed_age_choices().iter().find(|choice| choice.state() == id(1)).unwrap();
    assert_eq!(choice.best_ages(), [25, 26, 27]);
    assert_eq!(choice.value().fraction(), &WideFrac::integer(2));
    assert_eq!(choice.timing_gain().fraction(), &frac(1, 4));
    // Removing the fixed continuation removes this option premium; the
    // martingale property alone does not justify suppressing every premium.
    f.bare = f.money(0);
    let homogeneous = f.solve(&states, &arcs, &years);
    let choice = homogeneous.fixed_age_choices().iter().find(|choice| choice.state() == id(1)).unwrap();
    assert_eq!(choice.value().fraction(), &frac(3, 2));
    assert!(choice.timing_gain().fraction().is_zero());
}
