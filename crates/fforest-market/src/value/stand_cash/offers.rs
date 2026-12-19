//! Choose at most one capacity upgrade, paid before all dated operations.
use super::*;
use crate::regime::rows::{Selection, Solution};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CapacityOffer {
    pub annual_capacity_ft3: u64,
    pub upfront_cents: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum OfferOutcome {
    BelowFloorAfterFee,
    NoFundedSchedule,
    Funded {
        /// Minimum opening still needed after paying the upfront fee.
        required_cents: i128,
        net_pv_cents: i128,
        /// Absent if the original annual limit admits no funded schedule.
        gain_vs_base_cents: Option<i128>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct CapacityChoice {
    pub offer: CapacityOffer,
    pub assignments: Vec<(StandId, RegimeId, Digest32)>,
    /// Discounted operating and terminal value less the opening fee.
    pub net_pv_cents: WideFrac,
    /// Dated operations beginning with the post-fee balance.
    pub cash: PooledCash,
}

#[derive(Debug, PartialEq)]
pub struct CapacityCommitment {
    /// Original assignments at revised rates, even if now unaffordable.
    pub held: CapacityChoice,
    pub rate_change_cents: i128,
    pub additional_opening_cents: i128,
    /// Best affordable assignments at the same capacity and payment.
    pub replanned: Option<CapacityChoice>,
    /// Absent if keeping the original assignments would break the reserve.
    pub replanning_gain_cents: Option<i128>,
    /// Revised free choice of offer versus the best locked schedule.
    /// Absent if no schedule works under the original commitment.
    pub flexibility_value_cents: Option<i128>,
}

pub(super) fn net_value(
    value: &WideFrac,
    fee: u64,
    work: &mut WorkBudget,
) -> Result<WideFrac, DcfError> {
    Ok(value
        .mul(&WideFrac::integer(100), work)?
        .sub(&WideFrac::integer(fee.into()), work)?)
}

pub(super) fn ordered(
    current: u64,
    offers: &[CapacityOffer],
) -> Result<Vec<CapacityOffer>, DcfError> {
    if !(1..=16).contains(&offers.len()) {
        return Err(invalid(110, "expected 1 to 16 capacity offers"));
    }
    let mut menu = offers.to_vec();
    menu.sort_by_key(|o| (o.upfront_cents, o.annual_capacity_ft3));
    if menu.iter().any(|o| o.annual_capacity_ft3 <= current)
        || menu.windows(2).any(|w| w[0] == w[1])
    {
        return Err(invalid(110, "expected distinct offers above base capacity"));
    }
    Ok(menu)
}

fn improvement(
    best: Option<&CapacityChoice>,
    prior: &CapacityChoice,
    work: &mut WorkBudget,
) -> Result<i128, DcfError> {
    let best = best.ok_or_else(|| invalid(218, "lost feasible capacity choice"))?;
    let delta = best.net_pv_cents.sub(&prior.net_pv_cents, work)?;
    if delta.is_negative() {
        return Err(invalid(
            218,
            "capacity choice underperforms feasible alternative",
        ));
    }
    Ok(delta.round(RoundingRule::HalfEven, work)?)
}

#[derive(Debug, PartialEq)]
pub struct CapacityMenu {
    /// Additional nodes visited for upgrades, excluding the base plan.
    pub upgrade_nodes: u64,
    /// The no-fee base comes first, then offers by fee and annual limit.
    pub alternatives: Vec<(CapacityOffer, OfferOutcome)>,
    pub selected: Option<CapacityChoice>,
}

impl funded::UpgradeSearch<'_> {
    // Check the original identities and physical rows before tightening
    // any cash bound. The original schedule may fail the new cash rows.
    fn hold(
        &mut self,
        old: &CapacityChoice,
        work: &mut WorkBudget,
    ) -> Result<CapacityCommitment, DcfError> {
        let years = self.pairs[0].a.removals.len();
        let physical = self.limits.physical_rows(years);
        for row in &mut self.bands[..years] {
            row.maximum = WideFrac::integer(old.offer.annual_capacity_ft3.into());
        }
        let ids: Vec<_> = old.assignments.iter().map(|a| a.2).collect();
        let check = Selection::from_menus(self.choices, &self.bands, work)
            .and_then(|p| p.check(&ids, work))
            .map_err(harvest::search_error)?;
        if check.violations.iter().any(|&i| i < physical) {
            return Err(invalid(
                703,
                "repricing changed committed physical feasibility",
            ));
        }
        let opening_cents = self
            .budget
            .opening_cents
            .checked_sub(old.offer.upfront_cents)
            .ok_or_else(|| invalid(218, "committed fee exceeds opening cash"))?;
        let paid = PropertyFunding {
            opening_cents,
            ..self.budget
        };
        let cash = pooled::replay(self.pairs, &old.assignments, paid)?;
        let net_pv_cents = net_value(&check.value, old.offer.upfront_cents, work)?;
        let rate_change_cents = net_pv_cents
            .sub(&old.net_pv_cents, work)?
            .round(RoundingRule::HalfEven, work)?;
        let additional_opening_cents = (cash.required_cents - i128::from(opening_cents)).max(0);
        Ok(CapacityCommitment {
            held: CapacityChoice {
                offer: old.offer,
                assignments: old.assignments.clone(),
                net_pv_cents,
                cash,
            },
            rate_change_cents,
            additional_opening_cents,
            replanned: None,
            replanning_gain_cents: None,
            flexibility_value_cents: None,
        })
    }

    pub(super) fn compare(
        mut self,
        offers: &[CapacityOffer],
        base: Option<&Solution>,
        mut cash_blocked: bool,
        prior: Option<&CapacityChoice>,
        work: &mut WorkBudget,
    ) -> Result<(CapacityMenu, Option<CapacityCommitment>), DcfError> {
        let current = self.limits.annual_capacity_ft3;
        let initial_nodes = self.nodes;
        let menu = ordered(current, offers)?;
        let keep = CapacityOffer {
            annual_capacity_ft3: current,
            upfront_cents: 0,
        };
        let mut commitment = prior.map(|old| self.hold(old, work)).transpose()?;
        let years = self.pairs[0].a.removals.len();
        let physical = self.limits.physical_rows(years);
        let scale = pooled::Scale::new(work)?;
        let mut alternatives = Vec::with_capacity(1 + menu.len());
        let mut previous_fee = 0;
        let mut selected: Option<CapacityChoice> = None;
        let mut baseline = None;
        for offer in std::iter::once(keep).chain(menu) {
            let fee = offer.upfront_cents;
            let Some(opening_cents) = self
                .budget
                .opening_cents
                .checked_sub(fee)
                .filter(|&n| n >= self.budget.floor_cents)
            else {
                alternatives.push((offer, OfferOutcome::BelowFloorAfterFee));
                continue;
            };
            let mut limits = self.limits.clone();
            limits.annual_capacity_ft3 = offer.annual_capacity_ft3;
            let solution;
            let winner = if offer == keep {
                base
            } else {
                // Cash failure independent of any assignment persists at
                // higher fees. Failure to meet a flow row does not.
                if !cash_blocked && fee > previous_fee {
                    cash_blocked = !self.reduce_cash(fee - previous_fee, scale, work)?;
                }
                previous_fee = fee;
                if cash_blocked {
                    None
                } else {
                    for row in &mut self.bands[..years] {
                        row.maximum = WideFrac::integer(limits.annual_capacity_ft3.into());
                    }
                    solution = self.select(work)?;
                    solution.as_ref()
                }
            };
            let Some(winner) = winner else {
                alternatives.push((offer, OfferOutcome::NoFundedSchedule));
                continue;
            };
            let assignments = harvest::assignments(self.pairs, &winner.selected);
            let cash = funded::verify(
                self.pairs,
                &assignments,
                PropertyFunding {
                    opening_cents,
                    ..self.budget
                },
                &self.bands[physical..],
                &winner.checked,
                &limits,
            )?;
            let net = net_value(&winner.checked.value, fee, work)?;
            if offer == keep {
                baseline = Some(net.clone());
            }
            let gain_vs_base_cents = match &baseline {
                Some(value) => Some(net.sub(value, work)?.round(RoundingRule::HalfEven, work)?),
                None => None,
            };
            alternatives.push((
                offer,
                OfferOutcome::Funded {
                    required_cents: cash.required_cents,
                    net_pv_cents: net.round(RoundingRule::HalfEven, work)?,
                    gain_vs_base_cents,
                },
            ));
            let choice = CapacityChoice {
                offer,
                assignments,
                net_pv_cents: net,
                cash,
            };
            if let Some(paid) = &mut commitment
                && paid.held.offer == offer
            {
                paid.replanned = Some(choice.clone());
            }
            // Sorted order settles exact ties, including a free upgrade
            // that adds no value. Never compare the displayed cents.
            if let Some(old) = &selected
                && !choice.net_pv_cents.cmp(&old.net_pv_cents, work)?.is_gt()
            {
                continue;
            }
            selected = Some(choice);
        }
        if let Some(paid) = &mut commitment {
            if paid.held.cash.minimum_headroom_units >= 0 {
                paid.replanning_gain_cents =
                    Some(improvement(paid.replanned.as_ref(), &paid.held, work)?);
            }
            if let Some(locked) = paid.replanned.as_ref() {
                paid.flexibility_value_cents = Some(improvement(selected.as_ref(), locked, work)?);
            }
        }
        Ok((
            CapacityMenu {
                upgrade_nodes: initial_nodes - self.nodes,
                alternatives,
                selected,
            },
            commitment,
        ))
    }
}
