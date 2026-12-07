//! Bind scored expenses and funding to the immutable commercial step history.

use super::*;
use crate::env::commerce::CommercialCarryCharge;
use fforest_core::kernelctl::WorkMeter;
use fforest_market::contracts::CashReceipt;

/// Expenses reconstructed from successful commercial steps. This is a bounded
/// convenience view, not a substitute for the evaluator's complete trace and
/// custody checks. The opening cash endowment is never operating revenue.
#[derive(Clone, Debug)]
pub struct RecordedCommercialCosts {
    action_expenses: Vec<ActionExpense>,
    carry: RecordedCarry,
    remaining: LogicalBudget,
}

#[derive(Clone, Debug)]
enum RecordedCarry {
    Excluded {
        source: ValueSource,
        available_at: ForestTime,
    },
    Included(Vec<EpisodeCarryCost>),
}

impl RecordedCommercialCosts {
    pub fn action_expenses(&self) -> &[ActionExpense] {
        &self.action_expenses
    }

    pub fn carry(&self) -> EpisodeCarry<'_> {
        match &self.carry {
            RecordedCarry::Excluded {
                source,
                available_at,
            } => EpisodeCarry::Excluded {
                source,
                available_at: *available_at,
            },
            RecordedCarry::Included(costs) => EpisodeCarry::Included(costs),
        }
    }

    pub fn remaining_budget(&self) -> LogicalBudget {
        self.remaining
    }
}

/// Reconstruct exactly the costs committed by commercial annual transitions.
/// Every supplied step must carry a commercial receipt. The caller can pass
/// these views directly to OperatingCashRequest; evaluation independently
/// checks them against its complete episode and credits.
pub fn recorded_commercial_costs(
    ctl: &KernelCtl<'_>,
    steps: &[&StepReceipt],
) -> Result<RecordedCommercialCosts, EpisodeCashError> {
    let mut meter = ctl.meter();
    let costs = collect_costs(steps, &mut meter)?;
    meter.checkpoint()?;
    Ok(costs)
}

fn collect_costs(
    steps: &[&StepReceipt],
    meter: &mut WorkMeter<'_>,
) -> Result<RecordedCommercialCosts, EpisodeCashError> {
    meter.checkpoint()?;
    if steps.is_empty() || steps.len() > MAX_EPISODE_STEPS {
        return Err(invalid(
            624,
            "episode.commerce.steps",
            "commercial expense extraction requires a bounded nonempty step history",
        ));
    }
    let mut rows = steps.len();
    for step in steps {
        let receipt = step.commerce().ok_or_else(|| {
            invalid(
                612,
                "episode.commerce.history",
                "commercial history cannot omit a step's committed account receipt",
            )
        })?;
        rows = rows.saturating_add(receipt.charges().len());
    }
    if rows > MAX_EPISODE_ROWS {
        return Err(invalid(
            624,
            "episode.commerce.costs",
            "commercial expense history exceeds its row bound",
        ));
    }
    meter.step_solver_iters(rows as u64)?;
    let mut action_expenses = Vec::new();
    let mut carry = None;
    let mut previous_book = None;
    let mut action_keys = BTreeSet::new();
    for step in steps {
        meter.checkpoint()?;
        let receipt = step.commerce().expect("whole history admitted");
        if previous_book.is_some_and(|book| book != receipt.opening_book()) {
            return Err(invalid(
                612,
                "episode.commerce.history",
                "commercial account history is omitted, repeated or reordered",
            ));
        }
        previous_book = Some(receipt.closing_book());
        for charge in receipt.charges() {
            meter.checkpoint()?;
            let action = ActionExpenseKey {
                step: step.digest(),
                tier: charge.tier,
                ordinal: charge.ordinal,
            };
            if !action_keys.insert(action.clone()) {
                return Err(invalid(
                    218,
                    "episode.commerce.costs",
                    "a committed action charge occurs more than once",
                ));
            }
            action_expenses.push(ActionExpense {
                action,
                at: charge.at,
                amount: charge.amount.clone(),
                source: charge.source.clone(),
                available_at: charge.available_at,
            });
        }
        match receipt.carry() {
            CommercialCarryCharge::Excluded {
                source,
                available_at,
            } => match &carry {
                None => {
                    carry = Some(RecordedCarry::Excluded {
                        source: source.clone(),
                        available_at: *available_at,
                    });
                }
                Some(RecordedCarry::Excluded {
                    source: previous_source,
                    available_at: previous_available,
                }) if previous_source == source && previous_available == available_at => {}
                _ => {
                    return Err(invalid(
                        218,
                        "episode.commerce.carry",
                        "commercial carry convention or its frozen evidence changed",
                    ));
                }
            },
            CommercialCarryCharge::Paid {
                from,
                to,
                amount,
                source,
                available_at,
            } => {
                let row = EpisodeCarryCost {
                    from: *from,
                    to: *to,
                    amount: amount.clone(),
                    source: source.clone(),
                    available_at: *available_at,
                };
                match &mut carry {
                    None => carry = Some(RecordedCarry::Included(vec![row])),
                    Some(RecordedCarry::Included(costs)) => costs.push(row),
                    Some(RecordedCarry::Excluded { .. }) => {
                        return Err(invalid(
                            218,
                            "episode.commerce.carry",
                            "commercial carry treatment changed during the episode",
                        ));
                    }
                }
            }
        }
    }
    action_expenses.sort_by(|a, b| a.action.cmp(&b.action));
    if let Some(RecordedCarry::Included(costs)) = &mut carry {
        costs.sort_by_key(|c| (c.from, c.to));
    }
    Ok(RecordedCommercialCosts {
        action_expenses,
        carry: carry.expect("nonempty commercial steps"),
        remaining: meter.remaining(),
    })
}

pub(super) fn validate<S: Clone>(
    request: &OperatingCashRequest<'_, S>,
    continuation: Option<&ContinuationCashContext<'_>>,
    meter: &mut WorkMeter<'_>,
    work_limit: u64,
) -> Result<(), EpisodeCashError> {
    let present = request.steps.iter().any(|step| step.commerce().is_some());
    let book = match (request.environment.commerce(), present) {
        (None, false) => return Ok(()),
        (Some(book), true) => book,
        _ => {
            return Err(invalid(
                612,
                "episode.commerce.history",
                "commercial receipts and ending environment must describe the same account",
            ));
        }
    };
    let expected = collect_costs(request.steps, meter)?;
    let last = request.steps.last().expect("nonempty commercial history");
    if last
        .commerce()
        .expect("whole history admitted")
        .closing_book()
        != book.digest()
    {
        return Err(invalid(
            612,
            "episode.commerce.account",
            "commercial account does not close at the supplied environment",
        ));
    }

    let mut actual: Vec<_> = request.action_expenses.iter().collect();
    actual.sort_by(|a, b| a.action.cmp(&b.action));
    let expected_rows: Vec<_> = expected.action_expenses.iter().collect();
    if actual != expected_rows {
        return Err(invalid(
            218,
            "episode.commerce.expenses",
            "scored action costs must exactly match committed amounts, dates and evidence",
        ));
    }
    let carry_matches = match (&expected.carry, &request.carry) {
        (
            RecordedCarry::Excluded {
                source: expected_source,
                available_at: expected_available,
            },
            EpisodeCarry::Excluded {
                source,
                available_at,
            },
        ) => expected_source == *source && expected_available == available_at,
        (RecordedCarry::Included(expected_costs), EpisodeCarry::Included(costs)) => {
            let mut actual: Vec<_> = costs.iter().collect();
            actual.sort_by_key(|c| (c.from, c.to));
            let expected: Vec<_> = expected_costs.iter().collect();
            actual == expected
        }
        _ => false,
    };
    if !carry_matches {
        return Err(invalid(
            218,
            "episode.commerce.carry",
            "scored carry must exactly match the committed commercial treatment and charges",
        ));
    }

    let receipt_rows = request.contracts.iter().fold(0usize, |rows, contract| {
        rows.saturating_add(contract.cash.receipts().len())
    });
    let credit_rows = request.steps.iter().fold(0usize, |rows, step| {
        rows.saturating_add(
            step.commerce()
                .expect("whole history admitted")
                .credits()
                .len(),
        )
    });
    if receipt_rows.saturating_add(credit_rows) > MAX_EPISODE_ROWS {
        return Err(invalid(
            624,
            "episode.commerce.credits",
            "commercial receipt join exceeds its row bound",
        ));
    }
    meter.step_solver_iters(receipt_rows.saturating_add(credit_rows) as u64)?;
    let mut payments: BTreeMap<(ContractId, Digest32), &CashReceipt> = BTreeMap::new();
    for contract in request.contracts {
        for receipt in contract.cash.receipts() {
            meter.checkpoint()?;
            if payments
                .insert((contract.cash.contract().clone(), receipt.event()), receipt)
                .is_some()
            {
                return Err(invalid(
                    218,
                    "episode.commerce.credits",
                    "the scored contract cash repeats an occurrence",
                ));
            }
        }
    }
    let mut credited = BTreeSet::new();
    for step in request.steps {
        for credit in step.commerce().expect("whole history admitted").credits() {
            meter.checkpoint()?;
            let key = (credit.contract.clone(), credit.receipt.event());
            if !credited.insert(key.clone()) {
                return Err(invalid(
                    218,
                    "episode.commerce.credits",
                    "a settled receipt funded the commercial account more than once",
                ));
            }
            let actual = payments.get(&key).copied().or_else(|| {
                continuation.and_then(|context| context.parent_receipts.get(&key).copied())
            });
            if actual != Some(&credit.receipt) {
                return Err(invalid(
                    218,
                    "episode.commerce.credits",
                    "every credited payment must occur unchanged in checked episode or parent cash",
                ));
            }
        }
    }
    if book.funded_reports().next().is_some() {
        meter.step_solver_iters(request.contracts.len() as u64)?;
        let current: BTreeMap<_, _> = request
            .contracts
            .iter()
            .map(|contract| (contract.cash.contract(), contract.cash))
            .collect();
        for funded in book.funded_reports() {
            meter.checkpoint()?;
            let later = current
                .get(funded.contract())
                .copied()
                .or_else(|| {
                    continuation
                        .and_then(|parent| parent.parent_contracts.get(funded.contract()))
                        .map(|contract| contract.cash)
                })
                .ok_or_else(|| {
                    invalid(
                        218,
                        "episode.commerce.funding_history",
                        "every funded contract needs a checked final financial replay",
                    )
                })?;
            // A parent can cover an unchanged inherited funding report. A new
            // tail report cannot fall back to an older parent: complete prefix
            // and monotone through/as-of admission refuse that substitution.
            let used = record::check_replay_extension(
                funded,
                later,
                work_limit.min(meter.remaining().solver_iters),
            )?;
            meter.step_solver_iters(used)?;
        }
    }

    meter.checkpoint()?;
    Ok(())
}
