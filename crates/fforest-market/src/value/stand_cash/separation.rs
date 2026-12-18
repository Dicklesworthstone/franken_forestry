//! Pairwise restrictions on realized Sim removal dates.
use super::*;
use crate::regime::rows::{Band, StandChoice};

/// Every positive removal on one stand must be at least this many
/// annual boundaries from every positive removal on the other stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestSeparation {
    pub first: StandId,
    pub second: StandId,
    pub minimum_years: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeparationCheck {
    pub rule: HarvestSeparation,
    pub within_limits: bool,
}

pub(super) struct Rule {
    pub limit: HarvestSeparation,
    left: usize,
    right: usize,
}

// compare_mapped has checked the common calendar and strict stand order.
pub(super) fn ordered(
    pairs: &[MappedPair<'_>],
    limits: &[HarvestSeparation],
) -> Result<Vec<Rule>, DcfError> {
    let index = |id: &StandId| {
        pairs
            .binary_search_by(|p| p.a.belief.stand.cmp(id))
            .map_err(|_| invalid(110, format!("unknown harvest separation stand {id:?}")))
    };
    let mut rules = Vec::with_capacity(limits.len());
    for mut limit in limits.iter().cloned() {
        if limit.minimum_years == 0 || limit.first == limit.second {
            return Err(invalid(
                110,
                "harvest separation requires distinct stands and positive years",
            ));
        }
        if limit.first > limit.second {
            std::mem::swap(&mut limit.first, &mut limit.second);
        }
        rules.push(Rule {
            left: index(&limit.first)?,
            right: index(&limit.second)?,
            limit,
        });
    }
    let key = |rule: &Rule| (rule.left, rule.right);
    rules.sort_unstable_by_key(key);
    if rules.windows(2).any(|w| key(&w[0]) == key(&w[1])) {
        return Err(invalid(110, "duplicate harvest separation pair"));
    }
    Ok(rules)
}

fn cuts(v: &ProductVec) -> bool {
    v.0.iter().any(|&qty| qty > 0.)
}

fn conflicts(a: &StandPath, b: &StandPath, minimum: u16) -> bool {
    // The nearest earlier cut on either stand suffices. Update both
    // before testing so a simultaneous cut also has distance zero.
    let (mut left, mut right) = (None, None);
    for (year, (x, y)) in a.removals.iter().zip(&b.removals).enumerate() {
        if cuts(x) {
            left = Some(year);
        }
        if cuts(y) {
            right = Some(year);
        }
        if let (Some(i), Some(j)) = (left, right)
            && i.abs_diff(j) < usize::from(minimum)
        {
            return true;
        }
    }
    false
}

pub(super) fn append(
    pairs: &[MappedPair<'_>],
    rules: &[Rule],
    choices: &mut [StandChoice],
    bands: &mut Vec<Band>,
) {
    // For each left arm: choosing it plus a conflicting right arm costs
    // two in a row capped at one. Only one right arm can ever be chosen.
    for rule in rules {
        let left = &pairs[rule.left];
        let right = &pairs[rule.right];
        for (i, a) in [left.a, left.b].into_iter().enumerate() {
            let row = bands.len();
            bands.push(Band {
                minimum: WideFrac::integer(0),
                maximum: WideFrac::integer(1),
            });
            choices[rule.left].alternatives[i].uses[row] = WideFrac::integer(1);
            for (j, b) in [right.a, right.b].into_iter().enumerate() {
                if conflicts(a, b, rule.limit.minimum_years) {
                    choices[rule.right].alternatives[j].uses[row] = WideFrac::integer(1);
                }
            }
        }
    }
}

/// Replay the winning paths directly, without trusting the exclusion rows.
pub(super) fn verify(
    pairs: &[MappedPair<'_>],
    rules: &[Rule],
    selected: &[Digest32],
) -> Result<(), DcfError> {
    let path = |i: usize| {
        let pair = &pairs[i];
        if selected[i] == pair.a.column {
            pair.a
        } else {
            pair.b
        }
    };
    for rule in rules {
        if conflicts(path(rule.left), path(rule.right), rule.limit.minimum_years) {
            return Err(invalid(218, "selected harvests violate stand separation"));
        }
    }
    Ok(())
}
