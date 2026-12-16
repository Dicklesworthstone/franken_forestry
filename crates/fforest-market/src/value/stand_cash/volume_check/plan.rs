//! Exact two-check decision on one matched Sim inventory. Conditional on
//! a complete opening the measurement errors are independent. The observed
//! signals are generally dependent once the opening is marginalized.
use super::*;

mod followup;

/// Each of the two distinct measurements can be ordered once, with no
/// delay. The budget is a hard per-acre limit on every reachable outcome.
#[derive(Clone, Copy, Debug)]
pub struct VolumePlan {
    pub checks: [VolumeCheck; 2],
    pub budget_cents_per_acre: u64,
}

impl VolumeCheck {
    /// Compare buying this check with going straight to treatment.
    pub fn compare_funded(
        self,
        a: &PosteriorRegimeProjection,
        b: &PosteriorRegimeProjection,
        prices: &StockTerms,
        reserve: CashReserve,
    ) -> Result<Value, DcfError> {
        self.compare_after(a, b, prices, reserve, None)
    }

    /// A reported result means the check has already been paid for.
    pub fn compare_after(
        self,
        a: &PosteriorRegimeProjection,
        b: &PosteriorRegimeProjection,
        prices: &StockTerms,
        reserve: CashReserve,
        observed: Option<bool>,
    ) -> Result<Value, DcfError> {
        let mut survey = Survey::from_checks(&[self], None)?;
        survey.observed[0] = observed;
        comparison::compare(
            a,
            b,
            prices,
            comparison::Analysis::Reserve(&mut reserve::Risk::new(reserve), Some(&mut survey)),
        )
    }
}

impl VolumePlan {
    /// Apply both the measurement cap and the shared opening reserve.
    pub fn compare_funded(
        self,
        a: &PosteriorRegimeProjection,
        b: &PosteriorRegimeProjection,
        prices: &StockTerms,
        reserve: CashReserve,
    ) -> Result<Value, DcfError> {
        self.compare_after(a, b, prices, reserve, [None, None])
    }

    /// Supply results in check order. None means unpurchased, Some(true)
    /// means positive. Both limits are measured before any purchase.
    pub fn compare_after(
        self,
        a: &PosteriorRegimeProjection,
        b: &PosteriorRegimeProjection,
        prices: &StockTerms,
        reserve: CashReserve,
        observed: [Option<bool>; 2],
    ) -> Result<Value, DcfError> {
        let mut survey = Survey::new(self)?;
        survey.observed = observed;
        comparison::compare(
            a,
            b,
            prices,
            comparison::Analysis::Reserve(&mut reserve::Risk::new(reserve), Some(&mut survey)),
        )
    }

    pub fn compare(
        self,
        a: &PosteriorRegimeProjection,
        b: &PosteriorRegimeProjection,
        prices: &StockTerms,
    ) -> Result<Value, DcfError> {
        comparison::compare(
            a,
            b,
            prices,
            comparison::Analysis::Observe(&mut Survey::new(self)?),
        )
    }
}

// A leaf records exactly the information visible when choosing a prescription.
// The two orders of unconditional purchase are the same policy here.
type Leaf = [Option<bool>; 2];
const P: Option<bool> = Some(true);
const N: Option<bool> = Some(false);

fn bit(b: Option<bool>) -> Value {
    match b {
        Some(true) => Value::str("positive"),
        Some(false) => Value::str("negative"),
        None => Value::Null,
    }
}

const POLICIES: [(&str, &[Leaf]); 8] = [
    ("none", &[[None, None]]),
    ("one", &[[P, None], [N, None]]),
    ("two", &[[None, P], [None, N]]),
    ("both", &[[P, P], [P, N], [N, P], [N, N]]),
    ("one_then_two_if_positive", &[[P, P], [P, N], [N, None]]),
    ("one_then_two_if_negative", &[[P, None], [N, P], [N, N]]),
    ("two_then_one_if_positive", &[[P, P], [N, P], [None, N]]),
    ("two_then_one_if_negative", &[[None, P], [P, N], [N, N]]),
];

// A decision can use the observed bits only. For each arm the largest
// cash need across the remaining support is both necessary and sufficient.
struct Cell {
    losses: Losses,
    required: [u128; 2],
}

impl Cell {
    fn empty() -> Self {
        Self {
            losses: Losses::empty(),
            required: [0; 2],
        }
    }

    fn cover(&mut self, required: [u128; 2]) {
        for (worst, amount) in self.required.iter_mut().zip(required) {
            *worst = (*worst).max(amount);
        }
    }

    fn charge(&mut self, fee: u128) {
        // One nonnegative i128 requirement and at most two u64 fees fit u128.
        if !self.losses.mass.is_zero() {
            self.required = self.required.map(|n| n + fee);
        }
    }

    fn requirements(&self) -> Value {
        if self.losses.mass.is_zero() {
            Value::Null
        } else {
            obj([
                ("a", self.required[0].to_value()),
                ("b", self.required[1].to_value()),
            ])
        }
    }

    fn choose(
        &self,
        opening: Option<u128>,
        work: &mut WorkBudget,
    ) -> Result<(&'static str, Option<&WideInt>), DcfError> {
        let losses = &self.losses;
        if !losses.mass.is_zero()
            && let Some(cash) = opening
        {
            match self.required.map(|n| n <= cash) {
                [false, false] => return Ok(("unfunded", None)),
                [true, false] => return Ok(("a", Some(&losses.a))),
                [false, true] => return Ok(("b", Some(&losses.b))),
                [true, true] => {}
            }
        }
        let (arm, loss) = losses.best(work)?;
        Ok((arm, Some(loss)))
    }
}

pub(in crate::value::stand_cash) struct Survey {
    checks: Vec<(VolumeCheck, usize)>,
    budget: Option<u64>,
    observed: Leaf,
    // Indexed by the observed bits. Units are posterior mass × 10^12.
    joint: [[Cell; 2]; 2],
}

impl Survey {
    fn new(plan: VolumePlan) -> Result<Self, DcfError> {
        Self::from_checks(&plan.checks, Some(plan.budget_cents_per_acre))
    }

    fn from_checks(checks: &[VolumeCheck], budget: Option<u64>) -> Result<Self, DcfError> {
        Ok(Self {
            checks: checks
                .iter()
                .map(|&c| Ok((c, c.index()?)))
                .collect::<Result<_, DcfError>>()?,
            budget,
            observed: [None, None],
            joint: std::array::from_fn(|_| std::array::from_fn(|_| Cell::empty())),
        })
    }

    pub(in crate::value::stand_cash) fn record(
        &mut self,
        opening: ProductVec,
        diff: i128,
        required: [u128; 2],
        weight: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<Value, DcfError> {
        // A missing second check has one certain outcome and contributes
        // no information. Only "none" and "one" can then be purchased.
        let mut chances = [[u64::from(PPM), 0]; 2];
        let mut volumes = Vec::new();
        for ((check, index), pair) in self.checks.iter().zip(&mut chances) {
            let v = opening.0[*index];
            let p = check.positive_ppm(v);
            *pair = [u64::from(PPM - p), u64::from(p)];
            volumes.push(v.to_value());
        }
        for (row, p) in self.joint.iter_mut().zip(chances[0]) {
            for (cell, q) in row.iter_mut().zip(chances[1]) {
                if p * q != 0 && !weight.is_zero() {
                    cell.losses.record(p * q, diff, weight, work)?;
                    cell.cover(required);
                }
            }
        }
        Ok(Value::Array(volumes))
    }

    fn pool(&self, leaf: Leaf, work: &mut WorkBudget) -> Result<Cell, DcfError> {
        let mut sum = Cell::empty();
        for (i, row) in self.joint.iter().enumerate() {
            for (j, cell) in row.iter().enumerate() {
                if leaf[0].is_some_and(|bit| usize::from(bit) != i)
                    || leaf[1].is_some_and(|bit| usize::from(bit) != j)
                {
                    continue;
                }
                sum.cover(cell.required);
                sum.losses.mass = sum.losses.mass.add(&cell.losses.mass, work)?;
                sum.losses.a = sum.losses.a.add(&cell.losses.a, work)?;
                sum.losses.b = sum.losses.b.add(&cell.losses.b, work)?;
            }
        }
        Ok(sum)
    }

    fn paid(&self, leaf: Leaf) -> u128 {
        leaf.iter()
            .zip(&self.checks)
            .filter(|(signal, _)| signal.is_some())
            .map(|(_, (test, _))| u128::from(test.cost_cents_per_acre))
            .sum()
    }

    pub(in crate::value::stand_cash) fn report(
        &self,
        total: &WideInt,
        reserve: Option<CashReserve>,
        work: &mut WorkBudget,
    ) -> Result<Value, DcfError> {
        let prior = self.pool([None, None], work)?;
        let ppm = WideInt::from_u128(PPM.into());
        let per_ppm = total.mul(&ppm, work)?;
        let mass = &prior.losses.mass;
        if *mass != per_ppm.mul(&ppm, work)? || mass.is_zero() {
            return Err(invalid(703, "incomplete joint observation mass"));
        }
        let opening = reserve.map(|r| u128::from(r.cents_per_acre));
        let (choice, baseline) = prior.choose(opening, work)?;
        let mut best: Option<WideInt> = None;
        let mut winners = Vec::new();
        let mut rows = Vec::new();
        let policies = if self.checks.len() == 1 {
            &POLICIES[..2]
        } else {
            &POLICIES[..]
        };
        for &(name, leaves) in policies {
            let mut fees = WideInt::from_u128(0);
            let mut remaining = WideInt::from_u128(0);
            let mut max_cost = 0;
            let mut minimum = 0;
            let mut outcomes = Vec::new();
            for &leaf in leaves {
                let mut cell = self.pool(leaf, work)?;
                let cost = self.paid(leaf);
                cell.charge(cost);
                if !cell.losses.mass.is_zero() {
                    max_cost = max_cost.max(cost);
                    minimum = minimum.max(cell.required[0].min(cell.required[1]));
                }
                fees = fees.add(
                    &cell.losses.mass.mul(&WideInt::from_u128(cost), work)?,
                    work,
                )?;
                let (arm, loss) = cell.choose(opening, work)?;
                if let Some(loss) = loss {
                    remaining = remaining.add(loss, work)?;
                }
                let needs = opening.map(|_| ("required_opening_cents", cell.requirements()));
                outcomes.push(obj([
                    ("one", bit(leaf[0])),
                    ("two", bit(leaf[1])),
                    ("fee_cents", cost.to_value()),
                    ("decision", cell.losses.decision(arm, &per_ppm, work)?),
                ]
                .into_iter()
                .chain(needs)));
            }
            let within_budget = self
                .budget
                .is_none_or(|limit| max_cost <= u128::from(limit));
            let funded = opening.is_none_or(|n| minimum <= n);
            // Minimize total loss even when only a measurement can make a
            // prescription possible. In that case there is no baseline gain.
            let loss = remaining.add(&fees, work)?;
            if within_budget && funded {
                let order = match &best {
                    Some(value) => loss.cmp(value, work)?,
                    None => Ordering::Less,
                };
                if order.is_lt() {
                    winners.clear();
                    best = Some(loss.clone());
                }
                if !order.is_gt() {
                    winners.push(Value::str(name));
                }
            }
            let mut gain = |amount: &WideInt| match baseline {
                Some(base) if funded => {
                    Ok::<_, DcfError>(rounded(&base.sub(amount, work)?, mass, work)?.to_value())
                }
                _ => Ok(Value::Null),
            };
            let gross = gain(&remaining)?;
            let net = gain(&loss)?;
            let total_loss = if opening.is_some() && funded {
                rounded(&loss, mass, work)?.to_value()
            } else {
                Value::Null
            };
            let funding = opening.map(|_| {
                [
                    ("funded", Value::Bool(funded)),
                    ("minimum_opening_cents", minimum.to_value()),
                    ("loss_with_fees_cents", total_loss),
                ]
            });
            rows.push(obj([
                ("policy", Value::str(name)),
                ("within_budget", Value::Bool(within_budget)),
                ("maximum_fee_cents", max_cost.to_value()),
                ("expected_fee_cents", rounded(&fees, mass, work)?.to_value()),
                ("gross_cents", gross),
                ("net_cents", net),
                ("outcomes", Value::Array(outcomes)),
            ]
            .into_iter()
            .chain(funding.into_iter().flatten())));
        }
        let net = match (baseline, &best) {
            (Some(base), Some(loss)) => rounded(&base.sub(loss, work)?, mass, work)?.to_value(),
            _ => Value::Null,
        };
        let checks = self.checks.iter().map(|(c, _)| obj(c.fields())).collect();
        let context = if let Some(cash) = opening {
            ("opening_cents", cash.to_value())
        } else {
            (
                "perfect_information_cents",
                rounded(prior.losses.best(work)?.1, mass, work)?.to_value(),
            )
        };
        Ok(obj([
            ("checks", Value::Array(checks)),
            ("budget_cents_per_acre", self.budget.to_value()),
            ("without_check", Value::str(choice)),
            context,
            ("best_policies", Value::Array(winners)),
            ("best_net_cents", net),
            ("policies", Value::Array(rows)),
        ]))
    }
}

impl Observation for Survey {
    fn observe(
        &mut self,
        opening: ProductVec,
        diff: i128,
        weight: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<Value, DcfError> {
        self.record(opening, diff, [0; 2], weight, work)
    }

    fn result(
        &self,
        total: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<(&'static str, Value), DcfError> {
        Ok(("volume_plan", self.report(total, None, work)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(product: ProductClass, accuracy: u32, cost: u64) -> VolumeCheck {
        VolumeCheck {
            product,
            min_ft3_ac: 1,
            sensitivity_ppm: accuracy,
            specificity_ppm: accuracy,
            cost_cents_per_acre: cost,
        }
    }

    fn calculate(checks: [VolumeCheck; 2], budget: u64, states: &[(bool, bool, i128)]) -> Value {
        let mut survey = Survey::new(VolumePlan {
            checks,
            budget_cents_per_acre: budget,
        })
        .unwrap();
        let mut work = WorkBudget::default();
        for &(x, y, delta) in states {
            let mut volumes = ProductVec::ZERO;
            for ((_, i), high) in survey.checks.iter().zip([x, y]) {
                volumes.0[*i] = if high { 1. } else { 0. };
            }
            survey
                .observe(volumes, delta, &WideInt::from_u128(1), &mut work)
                .unwrap();
        }
        survey
            .report(&WideInt::from_u128(states.len() as u128), None, &mut work)
            .unwrap()
    }

    fn row<'a>(plan: &'a Value, name: &str) -> &'a Value {
        plan.get("policies")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v.get("policy").unwrap().as_str() == Some(name))
            .unwrap()
    }

    #[test]
    fn a_check_can_enable_action_without_a_funded_baseline() {
        let perfect = check(ProductClass::Sawlog, PPM, 5);
        let mut survey = Survey::from_checks(&[perfect], None).unwrap();
        let mut work = WorkBudget::default();
        // The profitable prescription in each state costs too much. Only the
        // check distinguishes which alternative can actually be executed.
        for (high, diff, needs) in [(true, 100, [21, 15]), (false, -40, [14, 22])] {
            let mut opening = ProductVec::ZERO;
            opening.0[perfect.index().unwrap()] = if high { 1. } else { 0. };
            survey
                .record(opening, diff, needs, &WideInt::from_u128(1), &mut work)
                .unwrap();
        }
        let mut evaluate = |n| {
            survey
                .report(
                    &WideInt::from_u128(2),
                    Some(CashReserve { cents_per_acre: n }),
                    &mut work,
                )
                .unwrap()
        };
        let plan = evaluate(20);
        assert_eq!(plan.get("without_check"), Some(&Value::str("unfunded")));
        assert_eq!(plan.get("best_net_cents"), Some(&Value::Null));
        assert_eq!(
            plan.get("best_policies"),
            Some(&Value::Array(vec![Value::str("one")]))
        );
        let check = row(&plan, "one");
        assert_eq!(check.get("minimum_opening_cents"), Some(&Value::str("20")));
        assert_eq!(check.get("loss_with_fees_cents"), Some(&Value::str("75")));
        for (leaf, arm) in check
            .get("outcomes")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .zip(["b", "a"])
        {
            assert_eq!(
                leaf.get("decision").unwrap().get("choice"),
                Some(&Value::str(arm))
            );
        }
        let short = evaluate(19);
        assert_eq!(short.get("best_policies"), Some(&Value::Array(vec![])));
        assert_eq!(
            row(&short, "one").get("loss_with_fees_cents"),
            Some(&Value::Null)
        );
        let fallback = evaluate(21);
        assert_eq!(fallback.get("without_check"), Some(&Value::str("a")));
        assert_eq!(
            row(&fallback, "one").get("net_cents"),
            Some(&Value::str("-55"))
        );
        assert_eq!(
            fallback.get("best_policies"),
            Some(&Value::Array(vec![Value::str("none")]))
        );
    }

    #[test]
    fn a_rare_possible_stand_limits_cash_even_when_its_displayed_probability_is_zero() {
        let mut work = WorkBudget::default();
        let mut survey = Survey::new(VolumePlan {
            checks: [
                check(ProductClass::Sawlog, PPM, 0),
                check(ProductClass::ChipNSaw, PPM, u64::MAX),
            ],
            budget_cents_per_acre: u64::MAX,
        })
        .unwrap();
        let mut high = ProductVec::ZERO;
        high.0[survey.checks[0].1] = 1.;
        for (v, n, needs) in [
            (high, 1, [12, 13]),
            (ProductVec::ZERO, 4_000_000, [2, 3]),
            (high, 0, [999, 999]),
        ] {
            survey
                .record(v, 1, needs, &WideInt::from_u128(n), &mut work)
                .unwrap();
        }
        let mut evaluate = |n| {
            survey
                .report(
                    &WideInt::from_u128(4_000_001),
                    Some(CashReserve { cents_per_acre: n }),
                    &mut work,
                )
                .unwrap()
        };
        let short = evaluate(11);
        let positive = &row(&short, "one")
            .get("outcomes")
            .unwrap()
            .as_array()
            .unwrap()[0];
        let decision = positive.get("decision").unwrap();
        assert_eq!(decision.get("probability_ppm"), Some(&Value::Int(0)));
        assert_eq!(decision.get("choice"), Some(&Value::str("unfunded")));
        assert_eq!(short.get("best_policies"), Some(&Value::Array(vec![])));
        let exact = evaluate(12);
        assert_eq!(
            exact.get("best_policies"),
            Some(&Value::Array(vec![Value::str("none"), Value::str("one")]))
        );
        let both = row(&exact, "both");
        assert_eq!(
            both.get("minimum_opening_cents"),
            Some(&(12 + u128::from(u64::MAX)).to_value())
        );
        let unreachable = &both.get("outcomes").unwrap().as_array().unwrap()[0];
        assert_eq!(
            unreachable.get("required_opening_cents"),
            Some(&Value::Null)
        );
        assert_eq!(
            unreachable.get("decision").unwrap().get("choice"),
            Some(&Value::str("unreachable"))
        );
        survey.observed = [P, None];
        let cash = CashReserve { cents_per_acre: 12 };
        let result = survey.followup(cash, &mut work).unwrap().unwrap();
        let stop = result.get("stop").unwrap().get("decision").unwrap();
        assert_eq!(stop.get("probability_ppm"), Some(&Value::Int(0)));
        assert_eq!(stop.get("choice"), Some(&Value::str("a")));
        let next = result.get("next_check").unwrap();
        assert_eq!(next.get("maximum_fee_cents"), Some(&Value::str("0")));
        assert_eq!(
            next.get("positive").unwrap().get("required_cents"),
            Some(&Value::Null)
        );
        survey.observed = [P, P];
        assert!(
            survey
                .followup(cash, &mut work)
                .unwrap_err()
                .to_string()
                .contains("zero probability")
        );
    }

    #[test]
    fn confirmation_limit_matches_every_quote_in_small_cash_and_loss_examples() {
        // Observe a certain positive on check two. Check one splits the
        // remaining stands in the ratio 2:1. Enumerate affordable arms at
        // each whole-cent price independently of the analytic ceiling.
        let mut work = WorkBudget::default();
        let cash = CashReserve { cents_per_acre: 15 };
        for (up, down, high, low) in [
            (45, -20, [0, 0], [0, 0]),   // saving 6 2/3, displayed as 7
            (45, -18, [0, 0], [0, 0]),   // exact tie at 6
            (45, -20, [10, 0], [0, 0]),  // best high arm unaffordable above 2
            (-45, 20, [20, 7], [5, 30]), // only a check enables action
            (45, -20, [20, 18], [5, 0]), // nothing works even at zero
            (0, 0, [0, 0], [0, 0]),
            (80, -90, [1, 0], [1, 0]), // hard budget binds
        ] {
            let mut survey = Survey::new(VolumePlan {
                checks: [
                    check(ProductClass::Sawlog, PPM, 0),
                    check(ProductClass::ChipNSaw, PPM, 3),
                ],
                budget_cents_per_acre: 12,
            })
            .unwrap();
            survey.observed = [None, P];
            for (v, weight, diff, needs) in [(1., 2, up, high), (0., 1, down, low)] {
                let mut opening = ProductVec::ZERO;
                opening.0[survey.checks[0].1] = v;
                opening.0[survey.checks[1].1] = 1.;
                survey
                    .record(opening, diff, needs, &WideInt::from_u128(weight), &mut work)
                    .unwrap();
            }
            let best = |needs: [u128; 2], diff: i128, price: u128| {
                [diff, 0]
                    .into_iter()
                    .zip(needs)
                    .filter(|(_, cost)| cost + price <= 12)
                    .map(|(value, _)| value)
                    .max()
            };
            let stop = best([high[0].max(low[0]), high[1].max(low[1])], 2 * up + down, 0);
            let mut ceiling = None;
            for fee in (0_u64..=13).rev() {
                survey.checks[0].0.cost_cents_per_acre = fee;
                let report = survey.followup(cash, &mut work).unwrap().unwrap();
                let next = report.get("next_check").unwrap();
                let buy = best(high, up, u128::from(fee))
                    .zip(best(low, down, u128::from(fee)))
                    .map(|(x, y)| 2 * x + y - 3 * i128::from(fee));
                let allowed = buy.filter(|_| fee <= 9);
                let action = if allowed > stop {
                    "buy"
                } else if stop.is_none() {
                    "unfunded"
                } else if allowed == stop {
                    "tie"
                } else {
                    "stop"
                };
                if allowed.is_some() && allowed >= stop {
                    ceiling.get_or_insert(u128::from(fee));
                }
                assert_eq!(report.get("action"), Some(&Value::str(action)));
                assert_eq!(next.get("funded"), Some(&Value::Bool(buy.is_some())));
                assert_eq!(next.get("within_budget"), Some(&Value::Bool(fee <= 9)));
                assert_eq!(
                    next.get("net_cents").unwrap() == &Value::Null,
                    stop.is_none() || buy.is_none()
                );
                if fee == 0 {
                    assert_eq!(next.get("maximum_fee_cents"), Some(&ceiling.to_value()));
                }
            }
        }
    }

    #[test]
    fn paid_fees_cannot_wrap_or_be_charged_twice() {
        let test = check(ProductClass::Sawlog, PPM, u64::MAX);
        let mut survey = Survey::new(VolumePlan {
            checks: [test, test],
            budget_cents_per_acre: u64::MAX,
        })
        .unwrap();
        let mut work = WorkBudget::default();
        let cash = CashReserve {
            cents_per_acre: u64::MAX,
        };
        survey
            .record(
                ProductVec::ZERO,
                1,
                [0, 0],
                &WideInt::from_u128(1),
                &mut work,
            )
            .unwrap();
        survey.observed = [N, None];
        let first = survey.followup(cash, &mut work).unwrap().unwrap();
        assert_eq!(first.get("remaining_cash_cents"), Some(&Value::str("0")));
        assert_eq!(first.get("remaining_budget_cents"), Some(&Value::str("0")));
        assert_eq!(first.get("action"), Some(&Value::str("stop")));
        survey.observed = [N, N];
        assert!(
            survey
                .followup(cash, &mut work)
                .unwrap_err()
                .to_string()
                .contains("opening cash")
        );
    }

    #[test]
    fn volume_plan_does_not_buy_a_redundant_measurement() {
        // §14.8 P1. Both cruises observe the same latent state. They have
        // independent errors conditional on it, not independent outcomes.
        let states = [(true, true, 100), (false, false, -100)];
        let plan = calculate(
            [
                check(ProductClass::Sawlog, 900_000, 10),
                check(ProductClass::ChipNSaw, 900_000, 20),
            ],
            30,
            &states,
        );
        assert_eq!(
            plan.get("best_policies"),
            Some(&Value::Array(vec![Value::str("one")]))
        );
        assert_eq!(plan.get("best_net_cents"), Some(&Value::str("30")));
        let both = row(&plan, "both");
        assert_eq!(both.get("net_cents"), Some(&Value::str("10")));
        let arms = both.get("outcomes").unwrap().as_array().unwrap();
        assert_eq!(
            arms[0].get("decision").unwrap().get("probability_ppm"),
            Some(&Value::Int(410000))
        );
        assert_eq!(
            arms[1].get("decision").unwrap().get("choice"),
            Some(&Value::str("tie"))
        );
    }

    #[test]
    fn volume_plan_matches_joint_and_adaptive_known_answers_with_hard_budget() {
        // §14.8 P2 and P3 payoff table. Two product indicators stand in for
        // the two hidden binary states, each equally likely.
        let states = [
            (true, true, 120),
            (true, false, -80),
            (false, true, -80),
            (false, false, -80),
        ];
        let checks = [
            check(ProductClass::Sawlog, PPM, 8),
            check(ProductClass::ChipNSaw, PPM, 16),
        ];
        let plan = calculate(checks, 24, &states);
        assert_eq!(row(&plan, "both").get("net_cents"), Some(&Value::str("6")));
        let best = "one_then_two_if_positive";
        assert_eq!(
            plan.get("best_policies"),
            Some(&Value::Array(vec![Value::str(best)]))
        );
        let first = row(&plan, best);
        assert_eq!(first.get("net_cents"), Some(&Value::str("14")));
        assert_eq!(first.get("expected_fee_cents"), Some(&Value::str("16")));
        assert_eq!(first.get("maximum_fee_cents"), Some(&Value::str("24")));
        let limited = calculate(checks, 23, &states);
        assert_eq!(
            row(&limited, best).get("within_budget"),
            Some(&Value::Bool(false))
        );
        assert_eq!(
            limited.get("best_policies"),
            Some(&Value::Array(vec![Value::str("one")]))
        );
        assert_eq!(limited.get("best_net_cents"), Some(&Value::str("2")));
    }

    #[test]
    fn volume_plan_preserves_tiny_gains_ties_and_impossible_branches() {
        let states = [(true, true, 1), (false, false, -1), (false, false, -1)];
        let a = check(ProductClass::Sawlog, PPM, 0);
        let b = check(ProductClass::ChipNSaw, 500_000, 0);
        let plan = calculate([a, b], 0, &states);
        assert_eq!(plan.get("best_net_cents"), Some(&Value::str("0")));
        let best = plan.get("best_policies").unwrap().as_array().unwrap();
        assert!(best.contains(&Value::str("one")) && best.contains(&Value::str("both")));
        assert!(!best.contains(&Value::str("none")) && !best.contains(&Value::str("two")));
        let never = VolumeCheck {
            sensitivity_ppm: 0,
            ..a
        };
        let huge = VolumeCheck {
            cost_cents_per_acre: u64::MAX,
            ..b
        };
        let plan = calculate([never, huge], 0, &states);
        let contingent = row(&plan, "one_then_two_if_positive");
        assert_eq!(contingent.get("within_budget"), Some(&Value::Bool(true)));
        assert_eq!(contingent.get("maximum_fee_cents"), Some(&Value::str("0")));
        let unreachable = &contingent.get("outcomes").unwrap().as_array().unwrap()[0];
        assert_eq!(
            unreachable.get("decision").unwrap().get("choice"),
            Some(&Value::str("unreachable"))
        );
        let plan = calculate([huge, huge], u64::MAX, &states);
        assert_eq!(
            row(&plan, "both").get("within_budget"),
            Some(&Value::Bool(false))
        );
        assert_eq!(
            row(&plan, "both").get("maximum_fee_cents"),
            Some(&(2 * u128::from(u64::MAX)).to_value())
        );
        assert_eq!(
            plan.get("best_policies"),
            Some(&Value::Array(vec![Value::str("none")]))
        );
    }
}
