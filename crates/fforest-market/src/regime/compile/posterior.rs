//! Supplied Sim regimes on every conditional inventory list. World draws and
//! stand particles retain their original identities and probabilities. The
//! common supplied rates do not model uncertainty in the growth mechanism.

use super::inventory::{InventoryBand, InventoryStock, Sum, weighted_band};
use super::{
    Action, CompileContext, LegalityReceipt, RegimeColumn, RegimeSpec, SimulatedObservation,
    StandBeliefRef, StandCompileInput, compile_regime_columns, ref_218, slab_product_vec,
};
use crate::regime::{RegimeCurrency, legality};
use fforest_core::ids::{Digest32, LandbaseId, RealizationIdx, RegimeId, WorldKind};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop, WorkBudget};
use fforest_core::refusal::{REF_108, REF_146, REF_217, REF_703, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::QtyValue;
use fforest_growth::families::FluxAxis;
use fforest_growth::inventory::{
    RealizationSet, assimilate::R8Posterior, contrast::PhysicalCurrency,
};
use fforest_growth::state::{PRODUCTS, StandMeta, TreeListKey, WorldTreeSlab};
use fforest_landbase::LandbaseView;

/// Common management and site assumptions, applied to every original list.
/// There is no replacement opening tree list and no new realization roster.
pub struct PosteriorRegimeRequest<'a> {
    pub spec: &'a RegimeSpec,
    pub legality: &'a LegalityReceipt,
    pub meta: &'a StandMeta,
    pub class_key: &'a str,
    pub climate_class: &'a str,
    pub observations: &'a [SimulatedObservation],
    pub thinning_endogenous_release: Option<&'a QtyValue>,
}

/// Physical quantities per acre on one complete path, or their marginal
/// posterior bands. Production is terminal stock plus all committed removals.
/// The arrays use the existing six-product `PRODUCTS` order.
#[derive(Clone, Debug, PartialEq)]
pub struct RegimeProduction<T> {
    pub terminal: InventoryStock<T>,
    pub removed_ft3_ac: T,
    pub removed_by_product_ft3_ac: [T; PRODUCTS.len()],
    pub production_ft3_ac: T,
    pub production_by_product_ft3_ac: [T; PRODUCTS.len()],
}

impl<T> RegimeProduction<T> {
    fn reduce(mut field: impl FnMut(&dyn Fn(&RegimeProduction<f64>) -> f64) -> T) -> Self {
        Self {
            terminal: InventoryStock::reduce(|stock| field(&|p| stock(&p.terminal))),
            removed_ft3_ac: field(&|p| p.removed_ft3_ac),
            removed_by_product_ft3_ac: std::array::from_fn(|i| {
                field(&|p| p.removed_by_product_ft3_ac[i])
            }),
            production_ft3_ac: field(&|p| p.production_ft3_ac),
            production_by_product_ft3_ac: std::array::from_fn(|i| {
                field(&|p| p.production_by_product_ft3_ac[i])
            }),
        }
    }
}

/// Keep zero-mass paths for audit. Their quantities never contribute to a
/// weighted mean or percentile. The column retains its original r and list j.
#[derive(Clone, Debug, PartialEq)]
pub struct WeightedRegimeColumn {
    pub particle: u8,
    pub weight: f64,
    pub column: RegimeColumn,
    pub quantities: RegimeProduction<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PosteriorRegimeDraw {
    pub realization: RealizationIdx,
    pub particles: Vec<WeightedRegimeColumn>,
    pub mean: RegimeProduction<f64>,
}

/// Unpriced inventory uncertainty under one common supplied growth scenario.
/// Each world has equal mass; its eight lists retain the posterior masses.
#[derive(Clone, Debug, PartialEq)]
pub struct PosteriorRegimeProjection {
    pub world: WorldKind,
    pub landbase: LandbaseId,
    pub as_of: ForestTime,
    pub belief: StandBeliefRef,
    pub projection: Digest32,
    pub regime: RegimeId,
    pub horizon_years: u16,
    pub draws: Vec<PosteriorRegimeDraw>,
    pub pooled: RegimeProduction<InventoryBand>,
    pub charged_stand_years: u64,
    pub charged_solver_iters: u64,
}

fn quantities(column: &RegimeColumn) -> Result<RegimeProduction<f64>, Refusal> {
    let [key] = column.terminal_slab.keys() else {
        return Err(ref_218("regime.posterior.terminal_list_count"));
    };
    let view = column
        .terminal_slab
        .stand(key)
        .ok_or_else(|| ref_218("regime.posterior.terminal_list"))?;
    let density = view.density();
    let by_product_ft3_ac = slab_product_vec(&column.terminal_slab, key)?.0;
    let removed_by_product_ft3_ac =
        std::array::from_fn(|i| Sum::of(column.step_witnesses.iter().map(|w| w.removals.0[i])));
    let production_by_product_ft3_ac =
        std::array::from_fn(|i| by_product_ft3_ac[i] + removed_by_product_ft3_ac[i]);
    let measured = RegimeProduction {
        terminal: InventoryStock {
            trees_per_acre: density.trees_per_acre,
            basal_area_ft2_ac: density.basal_area_ft2_ac,
            volume_ft3_ac: Sum::of(by_product_ft3_ac.iter().copied()),
            by_product_ft3_ac,
        },
        removed_ft3_ac: Sum::of(removed_by_product_ft3_ac.iter().copied()),
        removed_by_product_ft3_ac,
        production_ft3_ac: Sum::of(production_by_product_ft3_ac.iter().copied()),
        production_by_product_ft3_ac,
    };
    let valid = RegimeProduction::reduce(|field| {
        let value = field(&measured);
        value.is_finite() && value >= 0.0
    });
    if !valid.terminal.trees_per_acre
        || !valid.terminal.basal_area_ft2_ac
        || !valid.terminal.volume_ft3_ac
        || valid.terminal.by_product_ft3_ac.contains(&false)
        || !valid.removed_ft3_ac
        || valid.removed_by_product_ft3_ac.contains(&false)
        || !valid.production_ft3_ac
        || valid.production_by_product_ft3_ac.contains(&false)
    {
        return Err(ref_218("regime.posterior.nonfinite_production"));
    }
    Ok(measured)
}

fn charge_for_path(
    opening_records: usize,
    spec: &RegimeSpec,
    horizon: u16,
) -> Result<WorkBudget, Refusal> {
    let planting = spec
        .steps
        .iter()
        .filter(|(_, action)| matches!(action, Action::Plant { .. }))
        .count();
    // Every action fires at most once. Reserve for all possible new cohorts
    // at each boundary, plus action evaluation and 23 terminal/path metrics.
    let per_boundary = opening_records
        .checked_add(planting)
        .and_then(|n| n.checked_add(spec.steps.len()))
        .and_then(|n| n.checked_add(1))
        .and_then(|n| u64::try_from(n).ok())
        .ok_or_else(|| ref_218("regime.posterior.work_overflow"))?;
    let solver_iters = per_boundary
        .checked_mul(u64::from(horizon) + 1)
        .and_then(|n| n.checked_add(23))
        .ok_or_else(|| ref_218("regime.posterior.work_overflow"))?;
    Ok(WorkBudget {
        stand_years: u64::from(horizon),
        solver_iters,
    })
}

/// Project all eight posterior lists of every frozen world through the
/// existing regime compiler. Isolating each list prevents its first-list
/// convenience API from substituting one opening for another particle.
///
/// The scope is one Sim stand, cubic physical output, and common supplied
/// growth rates and site assumptions. Draw parameter vectors are not read as
/// calibrated growth laws. A missing or refused path withholds the result.
///
/// Opening reconstruction and compilation share a meter. Charge each path's
/// complete horizon before running it and poll between paths and immediately
/// before return. Work is one stand-year per projected list-year, and the
/// documented record/action reserve per boundary plus 23 summary metrics.
#[allow(clippy::result_large_err)]
pub fn project_posterior_regime<L: LandbaseView + ?Sized>(
    ctl: &KernelCtl<'_>,
    set: &RealizationSet,
    posterior: &R8Posterior,
    request: &PosteriorRegimeRequest<'_>,
    ctx: &CompileContext<'_, L>,
) -> Result<PosteriorRegimeProjection, KernelStop> {
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    let receipt = posterior.receipt();
    if ctl.now < receipt.cut.as_of {
        return Err(Refusal::at(REF_108, "regime.posterior.future_cut")
            .expect("registered REF_108")
            .into());
    }
    if !DeterminismClass::DeterministicPerIsa.satisfies(ctl.determinism) {
        return Err(ref_218("regime.posterior.determinism").into());
    }
    if !matches!(ctx.world, WorldKind::Sim { .. }) {
        return Err(Refusal::at(REF_146, "regime.posterior.sim_only")
            .expect("registered REF_146")
            .into());
    }
    if posterior.world() != &ctx.world
        || ctx.landbase_id != receipt.cut.landbase
        || ctx.landbase.landbase_id() != ctx.landbase_id
        || request.meta.stand != *posterior.stand()
        || request.meta.at != receipt.cut.as_of
        || super::boundary_time(&ctx.calendar, ctx.start_year)?.1 != receipt.cut.as_of
        || !(1..=200).contains(&ctx.horizon_years)
        || request.class_key.trim().is_empty()
        || request.climate_class.trim().is_empty()
        || request.spec.currency != RegimeCurrency::Physical(PhysicalCurrency::Cubic)
    {
        return Err(ref_218("regime.posterior.context").into());
    }
    request.meta.validate()?;
    if ctx.realizations.len() != set.len()
        || !ctx
            .realizations
            .iter()
            .copied()
            .eq(set.draws().iter().map(|d| d.r))
    {
        return Err(Refusal::at(REF_703, "regime.posterior.roster")
            .expect("registered REF_703")
            .into());
    }
    if set
        .draws()
        .iter()
        .any(|d| d.members.get(FluxAxis::DiameterGrowth) != Some(&ctx.active_member))
    {
        return Err(ref_218("regime.posterior.common_member").into());
    }
    let expected = legality::check(request.spec, &ctx.world, ctx.editions)?;
    if &expected != request.legality {
        return Err(ref_218("regime.posterior.legality").into());
    }
    let rates = ctx.growth_rates;
    if !rates.dds_in2_5y.is_finite()
        || rates.dds_in2_5y < 0.0
        || !rates.height_increment_ft_5y.is_finite()
        || rates.height_increment_ft_5y < 0.0
        || !rates.bark_ratio.is_finite()
        || rates.bark_ratio <= 0.0
        || rates.bark_ratio > 1.0
        || !rates.mortality_probability_5y.is_finite()
        || !(0.0..=1.0).contains(&rates.mortality_probability_5y)
    {
        return Err(ref_218("regime.posterior.rates").into());
    }
    let slab = posterior.opening_slab(set, &mut meter)?;
    let belief = StandBeliefRef {
        stand: posterior.stand().clone(),
        cut: receipt.cut.id,
        spec: set.spec,
        set: set.id,
    };
    let mut draws = Vec::with_capacity(set.len());
    for (draw, update) in set.draws().iter().zip(posterior.draws()) {
        let mut particles = Vec::with_capacity(8);
        for (j, weight) in update.weights_after.iter().copied().enumerate() {
            let key = TreeListKey {
                realization: draw.r.0,
                particle: j as u8,
                stand: posterior.stand().clone(),
            };
            let view = slab
                .stand(&key)
                .ok_or_else(|| ref_218("regime.posterior.opening_list"))?;
            let records: Vec<_> = view.records().collect();
            meter.charge(charge_for_path(
                records.len(),
                request.spec,
                ctx.horizon_years,
            )?)?;
            let input = StandCompileInput {
                stand: posterior.stand().clone(),
                class_key: request.class_key.to_owned(),
                climate_class: request.climate_class.to_owned(),
                opening_slab: WorldTreeSlab::new(vec![(key.clone(), records)])
                    .map_err(|_| ref_218("regime.posterior.slab"))?,
                opening_meta: request.meta.clone(),
                belief: belief.clone(),
                observations: request.observations.to_vec(),
                thinning_endogenous_release: request.thinning_endogenous_release.cloned(),
                external_final_yield_claim: None,
            };
            let one = [draw.r];
            let single = CompileContext {
                world: ctx.world.clone(),
                landbase_id: ctx.landbase_id,
                landbase: ctx.landbase,
                calendar: ctx.calendar.clone(),
                start_year: ctx.start_year,
                horizon_years: ctx.horizon_years,
                realizations: &one,
                active_member: ctx.active_member.clone(),
                supports_counterfactual_covariates: ctx.supports_counterfactual_covariates,
                member_validity: ctx.member_validity,
                growth_rates: ctx.growth_rates,
                editions: ctx.editions,
                cards: ctx.cards,
                survival: ctx.survival,
            };
            let mut compiled =
                compile_regime_columns(request.spec, request.legality, &[input], &single)?;
            if !compiled.unknown_footprint_stands.is_empty() || compiled.columns.len() != 1 {
                return Err(Refusal::at(REF_217, "regime.posterior.incomplete_path")
                    .expect("registered REF_217")
                    .into());
            }
            let column = compiled.columns.pop().expect("one checked column");
            if column.r != draw.r || column.terminal_slab.keys() != std::slice::from_ref(&key) {
                return Err(ref_218("regime.posterior.path_identity").into());
            }
            let quantities = quantities(&column)?;
            particles.push(WeightedRegimeColumn {
                particle: j as u8,
                weight,
                column,
                quantities,
            });
        }
        let mean = RegimeProduction::reduce(|field| {
            Sum::of(particles.iter().map(|p| p.weight * field(&p.quantities)))
        });
        draws.push(PosteriorRegimeDraw {
            realization: draw.r,
            particles,
            mean,
        });
    }
    meter.checkpoint()?;
    let mut atoms = Vec::with_capacity(slab.list_count());
    let pooled = RegimeProduction::reduce(|field| {
        atoms.clear();
        for draw in &draws {
            for particle in &draw.particles {
                if particle.weight > 0.0 {
                    atoms.push((field(&particle.quantities), particle.weight));
                }
            }
        }
        weighted_band(
            &mut atoms,
            Sum::of(draws.iter().map(|d| field(&d.mean))) / draws.len() as f64,
        )
    });
    meter.checkpoint()?;
    Ok(PosteriorRegimeProjection {
        world: ctx.world.clone(),
        landbase: ctx.landbase_id,
        as_of: receipt.cut.as_of,
        belief,
        projection: receipt.projections[0].1,
        regime: request.spec.id,
        horizon_years: ctx.horizon_years,
        draws,
        pooled,
        charged_stand_years: ctl.budget.stand_years - meter.remaining().stand_years,
        charged_solver_iters: ctl.budget.solver_iters - meter.remaining().solver_iters,
    })
}
