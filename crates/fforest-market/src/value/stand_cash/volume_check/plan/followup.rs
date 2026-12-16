//! Reconsider a measurement after an actual result. The observed cells
//! already contain the matched posterior, so no projections need rerunning.
use super::*;

impl Cell {
    fn arms(&self) -> [(u128, &WideInt); 2] {
        [
            (self.required[0], &self.losses.a),
            (self.required[1], &self.losses.b),
        ]
    }

    // For each fixed prescription pair, the fee must fit both cash paths
    // and cannot exceed the conditional improvement over stopping. Taking
    // the maximum across all four pairs lets prescriptions change with price.
    fn ceiling(
        &self,
        branches: &[Cell; 2],
        cash: u128,
        budget: u128,
        stop: Option<&WideInt>,
        work: &mut WorkBudget,
    ) -> Result<Option<u128>, DcfError> {
        let mut best = None;
        for (a, left) in branches[0].arms() {
            for (b, right) in branches[1].arms() {
                // An unreachable branch has zero requirement and zero loss.
                let Some(free) = cash.checked_sub(a.max(b)) else {
                    continue;
                };
                let mut cap = free.min(budget);
                if let Some(base) = stop {
                    let saving = base.sub(&left.add(right, work)?, work)?;
                    if saving.is_negative() {
                        continue;
                    }
                    let cost = self.losses.mass.mul(&WideInt::from_u128(cap), work)?;
                    if saving.cmp(&cost, work)?.is_lt() {
                        // Below a u64 budget, conversion is exact.
                        let (whole, _) = saving.div_rem(&self.losses.mass, work)?;
                        cap = whole.to_i128()?.unsigned_abs();
                    }
                }
                best = best.max(Some(cap));
            }
        }
        Ok(best)
    }

    fn outcome(
        &self,
        cash: u128,
        mass: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<(Value, Option<&WideInt>), DcfError> {
        let (choice, loss) = self.choose(Some(cash), work)?;
        let scaled = self
            .losses
            .mass
            .mul(&WideInt::from_u128(PPM.into()), work)?;
        let ppm = rounded(&scaled, mass, work)?;
        let report = obj([
            ("decision", self.losses.at_probability(choice, ppm, work)?),
            ("required_cents", self.requirements()),
        ]);
        Ok((report, loss))
    }
}

impl Survey {
    pub(in crate::value::stand_cash) fn followup(
        &self,
        reserve: CashReserve,
        work: &mut WorkBudget,
    ) -> Result<Option<Value>, DcfError> {
        if self.observed == [None, None] {
            return Ok(None);
        }
        let history = self.pool(self.observed, work)?;
        if history.losses.mass.is_zero() {
            return Err(invalid(218, "observed results have zero probability"));
        }
        let paid = self.paid(self.observed);
        let cash = u128::from(reserve.cents_per_acre)
            .checked_sub(paid)
            .ok_or_else(|| invalid(218, "paid checks exceed opening cash"))?;
        let budget = self
            .budget
            .map(|cap| {
                u128::from(cap)
                    .checked_sub(paid)
                    .ok_or_else(|| invalid(218, "paid checks exceed survey budget"))
            })
            .transpose()?;
        let prior = self.pool([None, None], work)?;
        let (stop, base) = history.outcome(cash, &prior.losses.mass, work)?;
        let mut action = if base.is_some() { "stop" } else { "unfunded" };
        let mut next = Value::Null;
        if let (Some(limit), Some(i)) = (budget, self.observed.iter().position(Option::is_none)) {
            let mut leaf = self.observed;
            leaf[i] = P;
            let positive = self.pool(leaf, work)?;
            leaf[i] = N;
            let negative = self.pool(leaf, work)?;
            let mut branches = [positive, negative];
            let ceiling = history.ceiling(&branches, cash, limit, base, work)?;
            let fee = u128::from(self.checks[i].0.cost_cents_per_acre);
            for cell in &mut branches {
                cell.charge(fee);
            }
            let mass = &history.losses.mass;
            let (positive, left) = branches[0].outcome(cash, mass, work)?;
            let (negative, right) = branches[1].outcome(cash, mass, work)?;
            let funded = left.is_some() && right.is_some();
            let mut net = Value::Null;
            if let (Some(x), Some(y)) = (left, right) {
                let order = if let Some(base) = base {
                    let fee_loss = mass.mul(&WideInt::from_u128(fee), work)?;
                    let loss = x.add(y, work)?.add(&fee_loss, work)?;
                    let gain = base.sub(&loss, work)?;
                    net = rounded(&gain, mass, work)?.to_value();
                    loss.cmp(base, work)?
                } else {
                    Ordering::Less
                };
                if fee <= limit {
                    action = match order {
                        Ordering::Less => "buy",
                        Ordering::Equal => "tie",
                        Ordering::Greater => "stop",
                    };
                }
            }
            next = obj([
                ("check", Value::str(["one", "two"][i])),
                ("fee_cents", fee.to_value()),
                ("within_budget", Value::Bool(fee <= limit)),
                ("funded", Value::Bool(funded)),
                ("maximum_fee_cents", ceiling.to_value()),
                ("net_cents", net),
                ("positive", positive),
                ("negative", negative),
            ]);
        }
        Ok(Some(obj([
            ("one", bit(self.observed[0])),
            ("two", bit(self.observed[1])),
            ("paid_cents", paid.to_value()),
            ("remaining_cash_cents", cash.to_value()),
            ("remaining_budget_cents", budget.to_value()),
            ("action", Value::str(action)),
            ("stop", stop),
            ("next_check", next),
        ])))
    }
}
