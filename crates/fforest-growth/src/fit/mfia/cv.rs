//! Greedy selection over a fixed roster. Rows are weighted equally in the
//! objective, while paired differences for uncertainty are county means.
use super::{ConditionId, Term, bad};
use fforest_core::ids::{Digest32, Fips};
use fforest_core::kernelctl::{KernelStop, WorkMeter};
use fforest_core::lift::det;
use std::collections::{BTreeMap, BTreeSet};

pub const FOLDS: usize = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct PathStep {
    /// The intercept is always present.
    pub added: Option<Term>,
    pub mean_nll: f64,
    pub paired_county_se: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeldPrediction {
    pub id: ConditionId,
    pub fold: usize,
    pub prediction: f64,
    pub nll: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    pub path: Vec<PathStep>,
    pub minimum: usize,
    pub selected: usize,
    /// Selected model in the original observation order. Each prediction
    /// was made by a fit excluding the entire county.
    pub held: Vec<HeldPrediction>,
}

impl Selection {
    pub fn terms(&self) -> Vec<Term> {
        self.path
            .iter()
            .take(self.selected + 1)
            .filter_map(|s| s.added)
            .collect()
    }
}

pub(super) struct Fold {
    pub train: Vec<usize>,
    pub test: Vec<usize>,
}

fn invalid() -> KernelStop {
    bad("growth.mfia.cv").into()
}

/// Sort distinct counties on all five ASCII FIPS digits, including any
/// leading zero. A repeated county is assigned only once.
pub fn county_folds(counties: impl IntoIterator<Item = Fips>) -> BTreeMap<Fips, usize> {
    let mut order: Vec<_> = counties
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|county| {
            (
                Digest32::derive("FFOREST-MFIA-FOLD-1", county.as_str().as_bytes()),
                county,
            )
        })
        .collect();
    order.sort_unstable();
    order
        .into_iter()
        .enumerate()
        .map(|(i, (_, county))| (county, i % FOLDS))
        .collect()
}

pub(super) fn paired_se(a: &[HeldPrediction], b: &[HeldPrediction]) -> Result<f64, KernelStop> {
    if a.len() != b.len() {
        return Err(invalid());
    }
    let mut counties = BTreeMap::new();
    for (x, y) in a.iter().zip(b) {
        if x.id != y.id || x.fold != y.fold {
            return Err(invalid());
        }
        let pair = counties.entry(x.id.county).or_insert((0., 0_usize));
        pair.0 += x.nll - y.nll;
        pair.1 += 1;
    }
    if counties.len() < 2 {
        return Err(invalid());
    }
    let n = counties.len() as f64;
    let means = county_means(&counties);
    let avg = means.clone().sum::<f64>() / n;
    let ss = means.map(|d| (d - avg) * (d - avg)).sum::<f64>();
    let se = det::sqrt(ss / (n * (n - 1.)));
    se.is_finite().then_some(se).ok_or_else(invalid)
}

fn county_means(counties: &BTreeMap<Fips, (f64, usize)>) -> impl Iterator<Item = f64> + Clone {
    counties.values().map(|&(sum, n)| sum / n as f64)
}

struct Step {
    added: Option<Term>,
    loss: f64,
    held: Vec<HeldPrediction>,
}

fn choose(mut steps: Vec<Step>) -> Result<Selection, KernelStop> {
    let minimum = (0..steps.len())
        .min_by(|&i, &j| steps[i].loss.total_cmp(&steps[j].loss))
        .ok_or_else(invalid)?;
    let mut path = Vec::with_capacity(steps.len());
    let mut selected = None;
    for (i, step) in steps.iter().enumerate() {
        let se = paired_se(&step.held, &steps[minimum].held)?;
        if selected.is_none() && step.loss - steps[minimum].loss <= se {
            selected = Some(i);
        }
        path.push(PathStep {
            added: step.added,
            mean_nll: step.loss,
            paired_county_se: se,
        });
    }
    let selected = selected.ok_or_else(invalid)?;
    Ok(Selection {
        path,
        minimum,
        selected,
        held: steps.swap_remove(selected).held,
    })
}

/// Every trial fits only train indices and returns one (prediction, NLL)
/// per test index, in order. No invalid trial can shrink the denominator.
pub(super) fn forward(
    ids: &[ConditionId],
    candidates: &[Term],
    meter: &mut WorkMeter<'_>,
    mut predict: impl FnMut(&[Term], &Fold, &mut WorkMeter<'_>) -> Result<Vec<(f64, f64)>, KernelStop>,
) -> Result<Selection, KernelStop> {
    meter.checkpoint()?;
    let assignment = county_folds(ids.iter().map(|id| id.county));
    if assignment.len() < FOLDS {
        return Err(invalid());
    }
    let folds: Vec<Fold> = (0..FOLDS)
        .map(|f| {
            let (test, train) = (0..ids.len()).partition(|&i| assignment[&ids[i].county] == f);
            Fold { train, test }
        })
        .collect();
    let mut trial = |terms: &[Term]| -> Result<Step, KernelStop> {
        let mut held = vec![None; ids.len()];
        for (f, fold) in folds.iter().enumerate() {
            meter.checkpoint()?;
            let results = predict(terms, fold, meter)?;
            if results.len() != fold.test.len() {
                return Err(invalid());
            }
            for (&i, (prediction, nll)) in fold.test.iter().zip(results) {
                if !nll.is_finite() || !prediction.is_finite() {
                    return Err(invalid());
                }
                held[i] = Some(HeldPrediction {
                    id: ids[i],
                    fold: f,
                    prediction,
                    nll,
                });
            }
        }
        let held: Vec<_> = held
            .into_iter()
            .collect::<Option<_>>()
            .ok_or_else(invalid)?;
        let loss = held.iter().map(|h| h.nll).sum::<f64>() / ids.len() as f64;
        if !loss.is_finite() {
            return Err(invalid());
        }
        Ok(Step {
            added: terms.last().copied(),
            loss,
            held,
        })
    };
    let mut terms = Vec::new();
    let mut steps = vec![trial(&terms)?];
    while terms.len() < candidates.len() {
        let mut winner: Option<Step> = None;
        for &term in candidates {
            if terms.contains(&term) {
                continue;
            }
            terms.push(term);
            let model = trial(&terms)?;
            terms.pop();
            // Strict comparison retains the first candidate on ties.
            if winner.as_ref().is_none_or(|w| model.loss < w.loss) {
                winner = Some(model);
            }
        }
        let winner = winner.ok_or_else(invalid)?;
        terms.push(winner.added.ok_or_else(invalid)?);
        steps.push(winner);
    }
    meter.checkpoint()?;
    choose(steps)
}
