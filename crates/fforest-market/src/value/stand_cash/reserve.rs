//! Funding for the same hypothetical settlements as the stand DCF.
//! Never spend the terminal mark. Receipts can fund later dates but a
//! removal and a treatment on one date have no known intraday order.
use super::*;
use crate::regime::compile::PosteriorRegimeProjection;
use fforest_core::money::{fa_laws::FA_PIN_REVISION, wide::WideInt};
use posterior::{distribution, rounded};

#[derive(Clone, Copy, Debug)]
pub struct CashReserve {
    pub cents_per_acre: u64,
}

struct Funding {
    required: i128,
    netted: i128,
    first_gap: Option<ForestTime>,
    ending: i128,
    rows: Option<Vec<Value>>,
}

impl Funding {
    fn report(self, opening: i128) -> Value {
        obj([
            ("required_cents", self.required.to_value()),
            ("required_if_netted_cents", self.netted.to_value()),
            (
                "shortfall_cents",
                (self.required - opening).max(0).to_value(),
            ),
            ("first_shortfall_at", self.first_gap.to_value()),
            ("ending_cents", self.ending.to_value()),
        ]
        .into_iter()
        .chain(self.rows.map(|rows| ("settlements", Value::Array(rows)))))
    }
}

impl CashReserve {
    fn report(self, a: Value, b: Value, joint: Option<Value>) -> Value {
        obj([
            ("unit", Value::str("USD cents/ac")),
            ("fa_unit", Value::str("USD@v0")),
            ("fa_revision", Value::str(FA_PIN_REVISION)),
            ("status", Value::str("Sim, not booked")),
            ("timing", Value::str("costs before receipts on each date")),
            ("opening_cents", i128::from(self.cents_per_acre).to_value()),
            ("a", a),
            ("b", b),
        ]
        .into_iter()
        .chain(joint.map(|v| ("joint", v))))
    }

    /// Reconcile the two alternatives on their original cash lines, before
    /// discounting. Detailed rows have positive outlays and positive inflows.
    pub fn value_pair(
        self,
        a: &StandPath,
        b: &StandPath,
        terms: &StandTerms,
        stock: Option<&StockMarks>,
    ) -> Result<([StandValue; 2], Value), DcfError> {
        let [(left, x), (right, y)] =
            evaluate_pair(a, b, terms, stock, |value, cash, book, units| {
                Ok((value, self.measure(cash, book, units, true)?))
            })?;
        let opening = i128::from(self.cents_per_acre);
        Ok((
            [left, right],
            self.report(x.report(opening), y.report(opening), None),
        ))
    }

    /// Apply the same opening reserve to every matched positive-mass draw.
    pub fn compare_posterior(
        self,
        a: &PosteriorRegimeProjection,
        b: &PosteriorRegimeProjection,
        prices: &StockTerms,
    ) -> Result<Value, DcfError> {
        comparison::compare(
            a,
            b,
            prices,
            comparison::Analysis::Reserve(&mut Risk::new(self), None),
        )
    }

    fn measure(
        self,
        cash: &CashSet,
        book: &MoneyBasisBook,
        units: &FaUnitScales,
        detail: bool,
    ) -> Result<Funding, DcfError> {
        let basis = cash.basis();
        let zero = Money::from_minor_units(0, basis.unit.clone(), basis.money, book, units)?;
        let mut balance = zero.clone();
        let mut low = 0;
        let mut net_low = 0;
        let mut first_gap = None;
        let mut rows = detail.then(Vec::new);
        let opening = i128::from(self.cents_per_acre);
        let available = |amount: i128| {
            opening
                .checked_add(amount)
                .ok_or_else(|| invalid(111, "cash balance overflow"))
        };
        // settlements() orders the signed amounts by date before pricing.
        for group in cash
            .lines()
            .chunk_by(|a, b| a.cash.settlement_at == b.cash.settlement_at)
        {
            let at = group[0].cash.settlement_at;
            let mut costs = zero.clone();
            let mut receipts = zero.clone();
            for line in group {
                let amount = &line.cash.amount;
                if amount.mantissa < 0 {
                    costs = costs.checked_sub(amount, book, units)?;
                } else {
                    receipts = receipts.checked_add(amount, book, units)?;
                }
            }
            let before = balance.checked_sub(&costs, book, units)?;
            low = low.min(before.mantissa);
            if before.mantissa < -opening {
                first_gap.get_or_insert(at);
            }
            balance = before.checked_add(&receipts, book, units)?;
            net_low = net_low.min(balance.mantissa);
            if let Some(rows) = &mut rows {
                rows.push(obj([
                    ("at", at.to_value()),
                    ("outflow_cents", costs.mantissa.to_value()),
                    ("inflow_cents", receipts.mantissa.to_value()),
                    (
                        "before_receipts_cents",
                        available(before.mantissa)?.to_value(),
                    ),
                    ("closing_cents", available(balance.mantissa)?.to_value()),
                ]));
            }
        }
        let need = |n: i128| {
            n.checked_neg()
                .ok_or_else(|| invalid(111, "cash requirement overflow"))
        };
        Ok(Funding {
            required: need(low)?,
            netted: need(net_low)?,
            first_gap,
            ending: available(balance.mantissa)?,
            rows,
        })
    }
}

type Atoms = Vec<(i128, WideInt)>;

pub(super) struct Risk {
    pub reserve: CashReserve,
    arms: [Atoms; 2],
    gaps: [WideInt; 4],
}

pub(super) struct AssessedPair {
    pub values: [StandValue; 2],
    pub required: [u128; 2],
    pub report: Value,
}

impl Risk {
    pub(super) fn new(reserve: CashReserve) -> Self {
        Self {
            reserve,
            arms: [vec![], vec![]],
            gaps: std::array::from_fn(|_| WideInt::from_u128(0)),
        }
    }

    fn record(
        &mut self,
        needs: [i128; 2],
        weight: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<(), DcfError> {
        let [a, b] = needs.map(|n| usize::from(n > i128::from(self.reserve.cents_per_acre)));
        let mass = &mut self.gaps[a + 2 * b];
        *mass = mass.add(weight, work)?;
        for (arm, n) in self.arms.iter_mut().zip(needs) {
            arm.push((n, weight.clone()));
        }
        Ok(())
    }

    pub(super) fn pair(
        &mut self,
        a: &StandPath,
        b: &StandPath,
        terms: &StandTerms,
        marks: &StockMarks,
        weight: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<AssessedPair, DcfError> {
        let [(left, x), (right, y)] =
            evaluate_pair(a, b, terms, Some(marks), |value, cash, book, units| {
                Ok((value, self.reserve.measure(cash, book, units, false)?))
            })?;
        self.record([x.required, y.required], weight, work)?;
        let opening = i128::from(self.reserve.cents_per_acre);
        Ok(AssessedPair {
            values: [left, right],
            required: [x.required.unsigned_abs(), y.required.unsigned_abs()],
            report: obj([("a", x.report(opening)), ("b", y.report(opening))]),
        })
    }

    pub(super) fn result(
        &mut self,
        total: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<Value, DcfError> {
        let ppm = |n: &WideInt, w: &mut WorkBudget| -> Result<Value, DcfError> {
            Ok(Value::Int(rounded(
                &n.mul(&WideInt::from_u128(1_000_000), w)?,
                total,
                w,
            )?))
        };
        let mut summarize = |rows: &mut Atoms, only: usize| -> Result<Value, DcfError> {
            let risk = self.gaps[only].add(&self.gaps[3], work)?;
            // distribution sorts the atoms by increasing required cash.
            let (_, [_, _, p95]) = distribution(rows, total, work)?;
            let worst = rows
                .last()
                .ok_or_else(|| invalid(218, "empty reserve distribution"))?
                .0;
            let mut sum = WideInt::from_u128(0);
            for (need, weight) in rows.iter().rev() {
                let gap = need - i128::from(self.reserve.cents_per_acre);
                if gap <= 0 {
                    break;
                }
                sum = sum.add(&weight.mul(&WideInt::from_i128(gap), work)?, work)?;
            }
            Ok(obj([
                ("any_shortfall", (!risk.is_zero()).to_value()),
                ("shortfall_ppm", ppm(&risk, work)?),
                (
                    "mean_shortfall_cents",
                    rounded(&sum, total, work)?.to_value(),
                ),
                ("p95_required_cents", p95.to_value()),
                ("worst_required_cents", worst.to_value()),
            ]))
        };
        let a = summarize(&mut self.arms[0], 1)?;
        let b = summarize(&mut self.arms[1], 2)?;
        let joint = obj([
            ("neither_short_ppm", ppm(&self.gaps[0], work)?),
            ("only_a_short_ppm", ppm(&self.gaps[1], work)?),
            ("only_b_short_ppm", ppm(&self.gaps[2], work)?),
            ("both_short_ppm", ppm(&self.gaps[3], work)?),
        ]);
        Ok(self.reserve.report(a, b, Some(joint)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cash_reserve_joint_risk_preserves_weights_and_sub_ppm_shortfalls() {
        let mut risk = Risk::new(CashReserve {
            cents_per_acre: 100,
        });
        let mut work = WorkBudget::default();
        for (needs, mass) in [
            ([100, 0], 4_000_000),
            ([200, 1], 1_000_000),
            ([0, 101], 1),
            ([500, 102], 1),
        ] {
            risk.record(needs, &WideInt::from_u128(mass), &mut work)
                .unwrap();
        }
        let report = risk
            .result(&WideInt::from_u128(5_000_002), &mut work)
            .unwrap();
        let a = report.get("a").unwrap();
        let b = report.get("b").unwrap();
        let joint = report.get("joint").unwrap();
        assert_eq!(joint.get("only_a_short_ppm"), Some(&Value::Int(200_000)));
        assert_eq!(joint.get("neither_short_ppm"), Some(&Value::Int(800_000)));
        assert_eq!(a.get("p95_required_cents"), Some(&Value::str("200")));
        assert_eq!(a.get("worst_required_cents"), Some(&Value::str("500")));
        assert_eq!(a.get("mean_shortfall_cents"), Some(&Value::str("20")));
        assert_eq!(b.get("shortfall_ppm"), Some(&Value::Int(0)));
        assert_eq!(b.get("any_shortfall"), Some(&Value::Bool(true)));
        assert_eq!(b.get("worst_required_cents"), Some(&Value::str("102")));
    }
}
