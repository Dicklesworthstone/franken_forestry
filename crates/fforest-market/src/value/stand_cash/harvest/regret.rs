//! Two operating-rate cases, one capacity commitment. No scenario weights.
use super::*;

/// Both choices pay the same fee. In a fixed plan they also name the
/// same columns. All arrays are ordered [original rates, revised rates].
#[derive(Clone, Debug, PartialEq)]
pub struct RegretPlan {
    pub choices: [CapacityChoice; 2],
    pub regret_cents: [WideFrac; 2],
    pub worst_cents: WideFrac,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HarvestRegret {
    /// Each benchmark is free to choose its own offer and stands.
    pub benchmarks: [Option<CapacityChoice>; 2],
    pub fixed: Option<RegretPlan>,
    pub flexible: Option<RegretPlan>,
    /// Difference of the two worst losses. Missing if either plan is infeasible.
    pub flexibility_cents: Option<WideFrac>,
    pub search_nodes: u64,
}

fn larger(a: &WideFrac, b: &WideFrac, work: &mut WorkBudget) -> Result<WideFrac, DcfError> {
    Ok(if a.cmp(b, work)?.is_gt() { a } else { b }.clone())
}

// Keep only column IDs and exact values during the search. Rebuild
// dated traces for the reported choices, never for every losing offer.
#[derive(Clone)]
struct Pick {
    offer: CapacityOffer,
    ids: Vec<Digest32>,
    net: WideFrac,
}

struct Case<'a> {
    pairs: &'a [MappedPair<'a>],
    matrix: Matrix,
}

impl Case<'_> {
    fn bands(
        &self,
        offer: CapacityOffer,
        work: &mut WorkBudget,
    ) -> Result<Option<Vec<Band>>, DcfError> {
        let m = &self.matrix;
        if m.impossible_at.is_some() {
            return Ok(None);
        }
        let mut bands = m.bands.clone();
        for row in &mut bands[..m.years] {
            row.maximum = WideFrac::integer(offer.annual_capacity_ft3.into());
        }
        let fee = WideFrac::integer(pooled::Scale::new(work)?.units(offer.upfront_cents)?);
        for row in &mut bands[m.physical..] {
            row.maximum = row.maximum.sub(&fee, work)?;
            if row.maximum.is_negative() {
                return Ok(None);
            }
        }
        Ok(Some(bands))
    }

    fn best(
        &self,
        offer: CapacityOffer,
        left: &mut u64,
        work: &mut WorkBudget,
    ) -> Result<Option<Pick>, DcfError> {
        let Some(bands) = self.bands(offer, work)? else {
            return Ok(None);
        };
        let result = Selection::from_menus(&self.matrix.choices, &bands, work)
            .and_then(|p| p.solve(*left, work))
            .map_err(search_error)?;
        *left -= result.visited;
        let Some(plan) = result.optimum else {
            return Ok(None);
        };
        Ok(Some(Pick {
            offer,
            ids: plan.selected,
            net: offers::net_value(&plan.checked.value, offer.upfront_cents, work)?,
        }))
    }

    fn replay(
        &self,
        pick: &Pick,
        limits: &HarvestLimits,
        funding: PropertyFunding,
        work: &mut WorkBudget,
    ) -> Result<CapacityChoice, DcfError> {
        let offer = pick.offer;
        let mismatch = || invalid(218, "scenario plan disagrees with replay");
        let bands = self.bands(offer, work)?.ok_or_else(mismatch)?;
        let checked = Selection::from_menus(&self.matrix.choices, &bands, work)
            .and_then(|p| p.check(&pick.ids, work))
            .map_err(search_error)?;
        if !checked.violations.is_empty()
            || offers::net_value(&checked.value, offer.upfront_cents, work)? != pick.net
        {
            return Err(mismatch());
        }
        separation::verify(self.pairs, &self.matrix.rules, &pick.ids)?;
        let assignments = assignments(self.pairs, &pick.ids);
        let mut limits = limits.clone();
        limits.annual_capacity_ft3 = offer.annual_capacity_ft3;
        let paid = PropertyFunding {
            opening_cents: funding
                .opening_cents
                .checked_sub(offer.upfront_cents)
                .ok_or_else(mismatch)?,
            ..funding
        };
        let cash = funded::verify(
            self.pairs,
            &assignments,
            paid,
            &bands[self.matrix.physical..],
            &checked,
            &limits,
        )?;
        Ok(CapacityChoice {
            offer,
            assignments,
            cash,
            net_pv_cents: pick.net.clone(),
        })
    }
}

// A column's loss in one case is the difference from the best
// unconstrained column on that stand. Adding the losses back to the
// benchmark minus the relaxed total gives the exact regret. The shift
// can be negative because the relaxed plan may violate shared rows.
struct Joint {
    choices: Vec<StandMenu>,
    relaxed: [WideFrac; 2],
    loss_caps: [WideFrac; 2],
}

impl Joint {
    fn new(cases: &[Case<'_>; 2], work: &mut WorkBudget) -> Result<Self, DcfError> {
        let a = &cases[0].matrix;
        let b = &cases[1].matrix;
        let mut choices = a.choices.clone();
        let mut relaxed = [WideFrac::integer(0), WideFrac::integer(0)];
        let mut loss_caps = relaxed.clone();
        for (i, menu) in choices.iter_mut().enumerate() {
            let other = &b.choices[i];
            for (column, revised) in menu.alternatives.iter_mut().zip(&other.alternatives) {
                if column.id != revised.id
                    || column.uses[..a.physical] != revised.uses[..b.physical]
                {
                    return Err(invalid(703, "operating rates changed physical choices"));
                }
                column.uses.extend_from_slice(&revised.uses[b.physical..]);
            }
            for (j, source) in [&a.choices[i], other].into_iter().enumerate() {
                let mut top = source.alternatives[0].value.clone();
                for col in &source.alternatives[1..] {
                    top = larger(&top, &col.value, work)?;
                }
                relaxed[j] = relaxed[j].add(&top, work)?;
                for (column, arm) in menu.alternatives.iter_mut().zip(&source.alternatives) {
                    let loss = top
                        .sub(&arm.value, work)?
                        .mul(&WideFrac::integer(100), work)?;
                    // Summing every offered loss is a safe upper limit.
                    loss_caps[j] = loss_caps[j].add(&loss, work)?;
                    column.uses.push(loss);
                }
            }
        }
        Ok(Self {
            choices,
            relaxed,
            loss_caps,
        })
    }

    fn solve(
        &self,
        cases: &[Case<'_>; 2],
        benchmarks: &[&Pick; 2],
        offer: CapacityOffer,
        left: &mut u64,
        work: &mut WorkBudget,
    ) -> Result<Option<[Pick; 2]>, DcfError> {
        let mismatch = || invalid(218, "missing scenario funding rows");
        let mut bands = cases[0].bands(offer, work)?.ok_or_else(mismatch)?;
        let revised = cases[1].bands(offer, work)?.ok_or_else(mismatch)?;
        bands.extend_from_slice(&revised[cases[1].matrix.physical..]);
        bands.extend(self.loss_caps.iter().map(|v| Band {
            minimum: WideFrac::integer(0),
            maximum: v.clone(),
        }));
        let net = [
            offers::net_value(&self.relaxed[0], offer.upfront_cents, work)?,
            offers::net_value(&self.relaxed[1], offer.upfront_cents, work)?,
        ];
        let offsets = [
            benchmarks[0].net.sub(&net[0], work)?,
            benchmarks[1].net.sub(&net[1], work)?,
        ];
        let result = Selection::from_menus(&self.choices, &bands, work)
            .and_then(|p| p.minimize_peak(offsets, *left, work))
            .map_err(search_error)?;
        *left -= result.visited;
        let Some(solution) = result.optimum else {
            return Ok(None);
        };
        let losses = &solution.checked.totals[bands.len() - 2..];
        let mut pick = |i: usize| -> Result<Pick, DcfError> {
            Ok(Pick {
                offer,
                ids: solution.selected.clone(),
                net: net[i].sub(&losses[i], work)?,
            })
        };
        Ok(Some([pick(0)?, pick(1)?]))
    }
}

struct Candidate {
    picks: [Pick; 2],
    losses: [WideFrac; 2],
    worst: WideFrac,
}

impl Candidate {
    fn new(picks: [Pick; 2], best: &[&Pick; 2], work: &mut WorkBudget) -> Result<Self, DcfError> {
        let losses = [
            best[0].net.sub(&picks[0].net, work)?,
            best[1].net.sub(&picks[1].net, work)?,
        ];
        if losses.iter().any(WideFrac::is_negative) {
            return Err(invalid(218, "scenario plan exceeds its benchmark"));
        }
        let worst = larger(&losses[0], &losses[1], work)?;
        Ok(Self {
            picks,
            losses,
            worst,
        })
    }

    fn improves(&self, prior: Option<&Self>, work: &mut WorkBudget) -> Result<bool, DcfError> {
        Ok(match prior {
            Some(old) => self.worst.cmp(&old.worst, work)?.is_lt(),
            None => true,
        })
    }
}

/// Commit before learning which of two sets of operating rates applies.
/// Keep the inventory, closing marks, obligations and discount rate fixed.
/// The flexible alternative may change assignments only after rates are
/// known. All benchmark and joint searches share one node budget. No
/// partial solution is returned on exhaustion.
pub fn harvest_regret(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    funding: PropertyFunding,
    revised: &StockTerms,
    bids: &[CapacityOffer],
    max_nodes: u64,
) -> Result<HarvestRegret, DcfError> {
    let mut work = WorkBudget::default();
    let base = CapacityOffer {
        annual_capacity_ft3: limits.annual_capacity_ft3,
        upfront_cents: 0,
    };
    let menu = if bids.is_empty() {
        vec![]
    } else {
        offers::ordered(base.annual_capacity_ft3, bids)?
    };
    let original = compile_rows(pairs, limits, Some(funding), &mut work)?;
    let rates = operating_rates(pairs, revised);
    let updated = repriced(pairs, &rates);
    let cases = [
        Case {
            pairs,
            matrix: original,
        },
        Case {
            pairs: &updated,
            matrix: compile_rows(&updated, limits, Some(funding), &mut work)?,
        },
    ];
    let mut left = max_nodes;
    let mut best: [Option<Pick>; 2] = [None, None];
    let mut common = Vec::new();
    for offer in std::iter::once(base).chain(menu) {
        if funding
            .opening_cents
            .checked_sub(offer.upfront_cents)
            .is_none_or(|n| n < funding.floor_cents)
        {
            break;
        }
        let winners = [
            cases[0].best(offer, &mut left, &mut work)?,
            cases[1].best(offer, &mut left, &mut work)?,
        ];
        for (prior, choice) in best.iter_mut().zip(&winners) {
            if let Some(p) = choice {
                if let Some(old) = prior
                    && !p.net.cmp(&old.net, &mut work)?.is_gt()
                {
                    continue;
                }
                *prior = Some(p.clone());
            }
        }
        if let [Some(a), Some(b)] = winners {
            common.push([a, b]);
        }
    }
    let mut flexible = None;
    let mut fixed = None;
    let mut joint = None;
    if let [Some(a), Some(b)] = &best {
        let benchmarks = [a, b];
        for winners in common {
            let offer = winners[0].offer;
            let bound = Candidate::new(winners, &benchmarks, &mut work)?;
            // Even adapting the schedule cannot improve the incumbent.
            // Earlier offers win exact ties by fee, then capacity.
            if !bound.improves(fixed.as_ref(), &mut work)? {
                continue;
            }
            let pick = if bound.picks[0].ids == bound.picks[1].ids {
                Some(bound.picks.clone())
            } else {
                if joint.is_none() {
                    joint = Some(Joint::new(&cases, &mut work)?);
                }
                let solver = joint
                    .as_ref()
                    .ok_or_else(|| invalid(218, "missing joint matrix"))?;
                solver.solve(&cases, &benchmarks, offer, &mut left, &mut work)?
            };
            if let Some(picks) = pick {
                let candidate = Candidate::new(picks, &benchmarks, &mut work)?;
                if candidate.improves(fixed.as_ref(), &mut work)? {
                    fixed = Some(candidate);
                }
            }
            if bound.improves(flexible.as_ref(), &mut work)? {
                flexible = Some(bound);
            }
        }
    }
    let flexibility_cents = match (&fixed, &flexible) {
        (Some(a), Some(b)) => Some(a.worst.sub(&b.worst, &mut work)?),
        _ => None,
    };
    let mut replay = |i: usize, p: &Pick| cases[i].replay(p, limits, funding, &mut work);
    let benchmarks = [
        best[0].as_ref().map(|p| replay(0, p)).transpose()?,
        best[1].as_ref().map(|p| replay(1, p)).transpose()?,
    ];
    let mut plan = |c: Candidate| -> Result<RegretPlan, DcfError> {
        Ok(RegretPlan {
            choices: [replay(0, &c.picks[0])?, replay(1, &c.picks[1])?],
            regret_cents: c.losses,
            worst_cents: c.worst,
        })
    };
    Ok(HarvestRegret {
        benchmarks,
        fixed: fixed.map(&mut plan).transpose()?,
        flexible: flexible.map(plan).transpose()?,
        flexibility_cents,
        search_nodes: max_nodes - left,
    })
}
