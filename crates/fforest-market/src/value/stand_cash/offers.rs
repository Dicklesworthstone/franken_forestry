//! Choose at most one capacity upgrade, paid before all dated operations.
use super::*;
use crate::regime::rows::Solution;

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

#[derive(Debug, PartialEq)]
pub struct CapacityChoice {
    pub offer: CapacityOffer,
    pub assignments: Vec<(StandId, RegimeId, Digest32)>,
    /// Dated operations beginning with the post-fee balance.
    pub cash: PooledCash,
}

#[derive(Debug, PartialEq)]
pub struct CapacityMenu {
    /// The no-fee base comes first, then offers by fee and annual limit.
    pub alternatives: Vec<(CapacityOffer, OfferOutcome)>,
    pub selected: Option<CapacityChoice>,
}

impl funded::UpgradeSearch<'_> {
    pub(super) fn compare(
        mut self,
        offers: &[CapacityOffer],
        base: Option<&Solution>,
        mut cash_blocked: bool,
        work: &mut WorkBudget,
    ) -> Result<CapacityMenu, DcfError> {
        let current = self.limits.annual_capacity_ft3;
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
        let keep = CapacityOffer {
            annual_capacity_ft3: current,
            upfront_cents: 0,
        };
        let years = self.pairs[0].a.removals.len();
        let physical = years + self.limits.products.len();
        let scale = pooled::Scale::new(work)?;
        let mut alternatives = Vec::with_capacity(1 + menu.len());
        let mut previous_fee = 0;
        let mut best: Option<WideFrac> = None;
        let mut selected = None;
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
            let net = winner
                .checked
                .value
                .mul(&WideFrac::integer(100), work)?
                .sub(&WideFrac::integer(fee.into()), work)?;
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
            // Sorted order settles exact ties, including a free upgrade
            // that adds no value. Never compare the displayed cents.
            if let Some(old) = &best
                && !net.cmp(old, work)?.is_gt()
            {
                continue;
            }
            best = Some(net);
            selected = Some(CapacityChoice {
                offer,
                assignments,
                cash,
            });
        }
        Ok(CapacityMenu {
            alternatives,
            selected,
        })
    }
}
