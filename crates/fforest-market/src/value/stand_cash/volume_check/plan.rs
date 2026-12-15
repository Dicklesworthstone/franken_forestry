//! Exact two-check decision on one matched Sim inventory. Conditional on
//! a complete opening the measurement errors are independent. The observed
//! signals are generally dependent once the opening is marginalized.
use super::*;

/// Each of the two distinct measurements can be ordered once, with no
/// delay. The budget is a hard per-acre limit on every reachable outcome.
#[derive(Clone, Copy, Debug)]
pub struct VolumePlan {
    pub checks: [VolumeCheck; 2],
    pub budget_cents_per_acre: u64,
}

impl VolumePlan {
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

struct Survey {
    plan: VolumePlan,
    index: [usize; 2],
    // Indexed by the two observed bits. Units are posterior mass × 10^12.
    joint: [[Losses; 2]; 2],
}

impl Survey {
    fn new(plan: VolumePlan) -> Result<Self, DcfError> {
        Ok(Self {
            plan,
            index: [plan.checks[0].index()?, plan.checks[1].index()?],
            joint: std::array::from_fn(|_| std::array::from_fn(|_| Losses::empty())),
        })
    }

    fn pool(&self, leaf: Leaf, work: &mut WorkBudget) -> Result<Losses, DcfError> {
        let mut sum = Losses::empty();
        for (i, row) in self.joint.iter().enumerate() {
            for (j, cell) in row.iter().enumerate() {
                if leaf[0].is_some_and(|bit| usize::from(bit) != i)
                    || leaf[1].is_some_and(|bit| usize::from(bit) != j)
                {
                    continue;
                }
                sum.mass = sum.mass.add(&cell.mass, work)?;
                sum.a = sum.a.add(&cell.a, work)?;
                sum.b = sum.b.add(&cell.b, work)?;
            }
        }
        Ok(sum)
    }

    fn report(&self, total: &WideInt, work: &mut WorkBudget) -> Result<Value, DcfError> {
        let prior = self.pool([None, None], work)?;
        let ppm = WideInt::from_u128(PPM.into());
        let per_ppm = total.mul(&ppm, work)?;
        if prior.mass != per_ppm.mul(&ppm, work)? || prior.mass.is_zero() {
            return Err(invalid(703, "incomplete joint observation mass"));
        }
        let (choice, ceiling) = prior.best(work)?;
        let mut best = WideInt::from_u128(0);
        let mut winners = Vec::new();
        let mut rows = Vec::new();
        for (name, leaves) in POLICIES {
            let mut fees = WideInt::from_u128(0);
            let mut remaining = WideInt::from_u128(0);
            let mut max_cost = 0;
            let mut outcomes = Vec::new();
            for &leaf in leaves {
                let losses = self.pool(leaf, work)?;
                let cost: u128 = leaf
                    .iter()
                    .zip(self.plan.checks)
                    .filter(|(signal, _)| signal.is_some())
                    .map(|(_, test)| u128::from(test.cost_cents_per_acre))
                    .sum();
                if !losses.mass.is_zero() {
                    max_cost = max_cost.max(cost);
                }
                fees = fees.add(&losses.mass.mul(&WideInt::from_u128(cost), work)?, work)?;
                // Minimize regret only after pooling all unobserved bits.
                remaining = remaining.add(losses.best(work)?.1, work)?;
                let bit = |b: Option<bool>| match b {
                    Some(true) => Value::str("positive"),
                    Some(false) => Value::str("negative"),
                    None => Value::Null,
                };
                outcomes.push(obj([
                    ("one", bit(leaf[0])),
                    ("two", bit(leaf[1])),
                    ("fee_cents", cost.to_value()),
                    ("decision", losses.outcome(&per_ppm, work)?),
                ]));
            }
            let gross = ceiling.sub(&remaining, work)?;
            let net = gross.sub(&fees, work)?;
            let feasible = max_cost <= u128::from(self.plan.budget_cents_per_acre);
            if feasible {
                let order = net.cmp(&best, work)?;
                if order.is_gt() {
                    winners.clear();
                    best = net.clone();
                }
                if !order.is_lt() {
                    winners.push(Value::str(name));
                }
            }
            let mut cents = |amount| rounded(amount, &prior.mass, work).map(|n| n.to_value());
            rows.push(obj([
                ("policy", Value::str(name)),
                ("within_budget", Value::Bool(feasible)),
                ("maximum_fee_cents", max_cost.to_value()),
                ("expected_fee_cents", cents(&fees)?),
                ("gross_cents", cents(&gross)?),
                ("net_cents", cents(&net)?),
                ("outcomes", Value::Array(outcomes)),
            ]));
        }
        let checks = self.plan.checks.map(|c| obj(c.fields()));
        Ok(obj([
            ("checks", Value::Array(checks.into())),
            (
                "budget_cents_per_acre",
                self.plan.budget_cents_per_acre.to_value(),
            ),
            ("without_check", Value::str(choice)),
            (
                "perfect_information_cents",
                rounded(ceiling, &prior.mass, work)?.to_value(),
            ),
            ("best_policies", Value::Array(winners)),
            (
                "best_net_cents",
                rounded(&best, &prior.mass, work)?.to_value(),
            ),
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
        let volumes = self.index.map(|i| opening.0[i]);
        let likelihoods = |i: usize| {
            let p = self.plan.checks[i].positive_ppm(volumes[i]);
            [u64::from(PPM - p), u64::from(p)]
        };
        let (left, right) = (likelihoods(0), likelihoods(1));
        for (row, p) in self.joint.iter_mut().zip(left) {
            for (cell, q) in row.iter_mut().zip(right) {
                cell.record(p * q, diff, weight, work)?;
            }
        }
        Ok(Value::Array(
            volumes.into_iter().map(|v| v.to_value()).collect(),
        ))
    }

    fn result(
        &self,
        total: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<(&'static str, Value), DcfError> {
        Ok(("volume_plan", self.report(total, work)?))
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
            for (i, high) in survey.index.into_iter().zip([x, y]) {
                volumes.0[i] = if high { 1. } else { 0. };
            }
            survey
                .observe(volumes, delta, &WideInt::from_u128(1), &mut work)
                .unwrap();
        }
        survey
            .report(&WideInt::from_u128(states.len() as u128), &mut work)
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
