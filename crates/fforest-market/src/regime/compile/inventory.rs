//! Stand stock under an assimilated eight-particle posterior (§14.7).
//! The same list classification is used for compiler opening balances.
use super::{StandBeliefRef, ref_218, slab_product_vec};
use fforest_core::ids::{Digest32, LandbaseId, RealizationIdx, WorldKind};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop};
use fforest_core::refusal::{REF_108, Refusal};
use fforest_core::time::ForestTime;
use fforest_growth::inventory::{RealizationSet, assimilate::R8Posterior};
use fforest_growth::state::{PRODUCTS, TreeListKey};

/// The six components follow `fforest_growth::state::PRODUCTS`. Total volume
/// is measured on each complete tree list before computing quantiles.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InventoryStock<T> {
    pub trees_per_acre: T,
    pub basal_area_ft2_ac: T,
    pub volume_ft3_ac: T,
    pub by_product_ft3_ac: [T; PRODUCTS.len()],
}

impl<T> InventoryStock<T> {
    pub(super) fn reduce(mut field: impl FnMut(&dyn Fn(&InventoryStock<f64>) -> f64) -> T) -> Self {
        Self {
            trees_per_acre: field(&|s| s.trees_per_acre),
            basal_area_ft2_ac: field(&|s| s.basal_area_ft2_ac),
            volume_ft3_ac: field(&|s| s.volume_ft3_ac),
            by_product_ft3_ac: std::array::from_fn(|i| field(&|s| s.by_product_ft3_ac[i])),
        }
    }
}

/// A particle's conditional probability within one realization, after any
/// resampling. Zero-mass particles are retained for audit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeightedStock {
    pub weight: f64,
    pub stock: InventoryStock<f64>,
}

/// Keep the original realization id for joins with other quantities on r.
#[derive(Clone, Debug, PartialEq)]
pub struct InventoryDraw {
    pub realization: RealizationIdx,
    pub particles: [WeightedStock; 8],
    pub mean: InventoryStock<f64>,
}

/// Marginal inverse empirical CDF, without interpolation or calibration.
/// Quantiles of individual products generally do not add to a total quantile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InventoryBand {
    pub mean: f64,
    pub p05: f64,
    pub p50: f64,
    pub p95: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PosteriorInventory {
    pub world: WorldKind,
    pub landbase: LandbaseId,
    pub as_of: ForestTime,
    pub belief: StandBeliefRef,
    /// Physical tree lists only. Different posterior weights can share this digest.
    pub projection: Digest32,
    pub draws: Vec<InventoryDraw>,
    pub pooled: InventoryStock<InventoryBand>,
    pub charged_solver_iters: u64,
}

// Stable probability accumulation matters at an exact CDF boundary such as
// two equally likely world outcomes on opposite sides of a DBH threshold.
#[derive(Default)]
pub(super) struct Sum {
    total: f64,
    correction: f64,
}

impl Sum {
    pub(super) fn add(&mut self, term: f64) {
        let y = term - self.correction;
        let next = self.total + y;
        self.correction = (next - self.total) - y;
        self.total = next;
    }

    pub(super) fn of(terms: impl Iterator<Item = f64>) -> f64 {
        let mut sum = Self::default();
        for term in terms {
            sum.add(term);
        }
        sum.total
    }
}

fn band(
    draws: &[InventoryDraw],
    field: &dyn Fn(&InventoryStock<f64>) -> f64,
    atoms: &mut Vec<(f64, f64)>,
) -> InventoryBand {
    atoms.clear();
    for draw in draws {
        for p in &draw.particles {
            if p.weight > 0.0 {
                atoms.push((field(&p.stock), p.weight));
            }
        }
    }
    weighted_band(
        atoms,
        Sum::of(draws.iter().map(|draw| field(&draw.mean))) / draws.len() as f64,
    )
}

/// Each caller supplies the positive-mass atoms of complete lists or paths.
/// Pool the measured total directly, never the marginal product percentiles.
pub(super) fn weighted_band(atoms: &mut [(f64, f64)], mean: f64) -> InventoryBand {
    atoms.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mass = Sum::of(atoms.iter().map(|&(_, weight)| weight));
    let mut cdf = Sum::default();
    let mut next = 0;
    let [p05, p50, p95] = [1.0, 10.0, 19.0].map(|n| {
        while next < atoms.len() && cdf.total * 20.0 < mass * n {
            cdf.add(atoms[next].1);
            next += 1;
        }
        atoms[next - 1].0
    });
    InventoryBand {
        mean,
        p05,
        p50,
        p95,
    }
}

/// Measure every particle of the original frozen roster. Each realization
/// contributes equal mass. Its eight lists retain their conditional weights.
/// This is a physical stock diagnostic, with no sale or calibration claim.
///
/// Besides reconstructing the opening, charge one iteration per metric per
/// list. Cancellation or a missing list withholds the complete result.
#[allow(clippy::result_large_err)]
pub fn posterior_inventory(
    ctl: &KernelCtl<'_>,
    set: &RealizationSet,
    posterior: &R8Posterior,
) -> Result<PosteriorInventory, KernelStop> {
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    let receipt = posterior.receipt();
    if ctl.now < receipt.cut.as_of {
        return Err(Refusal::at(REF_108, "regime.inventory.future_cut")
            .expect("registered REF_108")
            .into());
    }
    if !DeterminismClass::BitwisePortable.satisfies(ctl.determinism) {
        return Err(ref_218("regime.inventory.determinism").into());
    }
    let slab = posterior.opening_slab(set, &mut meter)?;
    meter.step_solver_iters((slab.list_count() * (3 + PRODUCTS.len())) as u64)?;
    let mut draws = Vec::with_capacity(set.len());
    for (draw, update) in set.draws().iter().zip(posterior.draws()) {
        let mut particles = [WeightedStock::default(); 8];
        for (v, particle) in particles.iter_mut().enumerate() {
            meter.checkpoint()?;
            let key = TreeListKey {
                realization: draw.r.0,
                particle: v as u8,
                stand: posterior.stand().clone(),
            };
            let density = slab
                .stand(&key)
                .ok_or_else(|| ref_218("regime.inventory.missing_list"))?
                .density();
            let by_product_ft3_ac = slab_product_vec(&slab, &key)?.0;
            particle.weight = update.weights_after[v];
            particle.stock = InventoryStock {
                trees_per_acre: density.trees_per_acre,
                basal_area_ft2_ac: density.basal_area_ft2_ac,
                volume_ft3_ac: by_product_ft3_ac.iter().sum(),
                by_product_ft3_ac,
            };
        }
        let mean = InventoryStock::reduce(|field| {
            Sum::of(particles.iter().map(|p| p.weight * field(&p.stock)))
        });
        draws.push(InventoryDraw {
            realization: draw.r,
            particles,
            mean,
        });
    }
    meter.checkpoint()?;
    let mut atoms = Vec::with_capacity(slab.list_count());
    let pooled = InventoryStock::reduce(|field| band(&draws, field, &mut atoms));
    meter.checkpoint()?;
    Ok(PosteriorInventory {
        world: posterior.world().clone(),
        landbase: receipt.cut.landbase,
        as_of: receipt.cut.as_of,
        belief: StandBeliefRef {
            stand: posterior.stand().clone(),
            cut: receipt.cut.id,
            spec: set.spec,
            set: set.id,
        },
        projection: receipt.projections[0].1,
        draws,
        pooled,
        charged_solver_iters: ctl.budget.solver_iters - meter.remaining().solver_iters,
    })
}
