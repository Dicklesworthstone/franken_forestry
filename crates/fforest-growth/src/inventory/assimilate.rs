//! Pure K1 `R_s = 1` tally regeneration and `R_s = 8` per-realization particle reweight,
//! systematic resampling, and lognormal jitter assimilation (`BD-161`, §14.7, `ADR-GROW-01`,
//! `ADR-GROW-03`, `ADR-GROW-05`, `INV-GROW-7`, `B3D-WP-05a-64`, `-65`, `-68`, `-69`, `-100`,
//! `-102`, `B3D-LEAD-21e`).
//!
//! Zero filesystem or ledger I/O (`INV-CX-1`). Every forward/likelihood step calls through the
//! five [`ObservationOperator`] implementations in [`super::obs`]. Every transcendental executes
//! via `fforest_core::lift::det` (`BitwisePortable`).

use super::belief::{BeliefScope, BeliefSpec, Evidence, EvidenceCut, RealizationSet, reject_projection_as_evidence};
use super::draws::{SiteIndexClaim, identity_key, standard_normal, standard_normal_pair};
use super::measurements::{
    CruiseTally, Measurements, ObsLawSpec, StemFile, exact_qty_to_f64, validate_design,
};
use super::obs::{
    CruiserBias, DbhIn, DbhSdIn, GreenDensityTonsPerFt3, HarvesterStemsOperator, HeightFt,
    K_BA_FT2_PER_IN2, LogSd, LotVolumes, ObservationOperator, RelativeTolerance, RemovalsFt3Ac,
    ScaleMcBias, ScaleTicketOperator, StandAreaAc, StandLevelRatios, apply_observed_treatment,
    CruiseOperator,
};
use super::site::{
    TreeMapMixture, admit_treemap_claim, dbh_class_midpoint_in, decode_treemap_prior,
    refuse_absence_coerced_to_zero, site_draw_from_landbase,
};
use crate::cards::ResponseCard;
use crate::state::{
    ContentHash, Design, ListKey, PackedDefect, PackedOrigin, RecordStage, StagedRecord,
    TreatmentHistory, TreeListKey, TreeOrigin, WorldTreeSlab, rec_id_for_index,
};
use fforest_core::canonical;
use fforest_core::data_contract::{PackedDamage, ProductRecord, SpeciesCode};
use fforest_core::ids::{
    AoaId, ClaimRef, CoverageRef, Digest32, RealizationIdx, RealizationSetId, SpecHash, StandId, TallyRef, WorldKind,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop, WorkMeter};
use fforest_core::lift::det;
use fforest_core::lift::hash::hash_bytes;
use fforest_core::rand;
use fforest_core::refusal::{REF_119, REF_218, REF_709, REF_714, REF_718, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{Known, MeasurandId};
use fforest_landbase::{EcoCrosswalk, LandbaseView};
use std::collections::BTreeSet;

const TWO_POW_32_F64: f64 = 4_294_967_296.0;
const R8_PARTICLES: usize = 8;
const R8_RESAMPLE_THRESHOLD: f64 = 4.0;
const MAX_LATENT_DBH_ATTEMPTS: u64 = 256;
const DEFAULT_CROWN_RATIO_PCT: u8 = 50;

/// Per-particle log-likelihood vector for `R_s = 8` sequential Monte Carlo updating (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleLogLiks(pub [f64; R8_PARTICLES]);

/// Caller-supplied content-addressed evidence payload lookup plus oracle/projection provenance
/// guards (`INV-CX-1`: zero disk or ledger I/O in K1).
pub trait EvidenceBodies {
    fn tally_bytes(&self, r: &TallyRef) -> Option<&[u8]>;
    fn stem_bytes(&self, r: &ContentHash) -> Option<&[u8]>;
    fn treemap_bytes(&self, r: &CoverageRef) -> Option<&[u8]>;

    /// Return `true` when `digest` originated from an oracle / synthetic reference run that must
    /// never enter real-world evidence assimilation (`FFOREST-REF-709`, exit 3).
    fn is_oracle_source(&self, digest: &Digest32) -> bool {
        let _ = digest;
        false
    }

    /// Return `true` when `digest` refers to a cached growth projection, which is never evidence
    /// (`FFOREST-REF-706`, exit 3, `ADR-GROW-01`).
    fn is_projection_digest(&self, digest: &Digest32) -> bool {
        let _ = digest;
        false
    }
}

fn ref_119(locator: &str) -> Refusal {
    Refusal::at(REF_119, locator).expect("registered REF_119")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_709(locator: &str) -> Refusal {
    Refusal::at(REF_709, locator).expect("registered REF_709")
}

fn ref_714(locator: &str) -> Refusal {
    Refusal::at(REF_714, locator).expect("registered REF_714")
}

fn ref_718(locator: &str) -> Refusal {
    Refusal::at(REF_718, locator).expect("registered REF_718")
}

/// Parameters for regenerating a single stand tree list (`R_s = 1`) directly from a decoded
/// canonical [`CruiseTally`] (`B3D-WP-05a-64`).
pub struct R1RegenConfig<'a> {
    pub stand: &'a StandId,
    pub design: Design,
    pub tally: &'a CruiseTally,
    pub spec: SpecHash,
    pub r: RealizationIdx,
    pub cruiser_bias: CruiserBias,
    pub dbh_sd_in: DbhSdIn,
    pub kernel_word: u32,
    pub entry_year: u16,
}

/// Regenerate one stand's [`RecordStage`] from a canonical [`CruiseTally`] (`B3D-WP-05a-64`).
///
/// - Latent DBH is inverted as `(d_obs - dbh_sd_in * z) / (1 + cruiser_bias)`, drawing `z` keyed
///   on `(spec, r, "growth.assimilate", "latent-dbh", stand.as_str())` in cruise point order and
///   canonical per-point tree order, redrawing non-positive values up to 256 times (`REF_218`).
/// - Expansion factor per tallied tree is `baf / (K_BA * d_lat^2 * n_visited)` for prism points
///   and `1 / (plot_ac * n_visited)` for fixed-area plots. Unvisited `None` points are never
///   counted inside `n_visited`.
/// - Tallied heights are preserved verbatim; untallied heights invoke `impute_ht`.
#[allow(clippy::result_large_err)]
pub fn regenerate_r1_from_tally<F>(
    cfg: &R1RegenConfig<'_>,
    mut impute_ht: F,
) -> Result<RecordStage, Refusal>
where
    F: FnMut(SpeciesCode, DbhIn) -> Result<HeightFt, Refusal>,
{
    validate_design(&cfg.design)?;
    let Design::Cruise {
        prism_baf, plot_ac, ..
    } = cfg.design
    else {
        return Err(ref_218("growth.assimilate.r1.expected_cruise_design"));
    };
    if !cfg.dbh_sd_in.0.is_finite() || cfg.dbh_sd_in.0 < 0.0 {
        return Err(ref_218("growth.assimilate.r1.invalid_dbh_sd"));
    }
    let scale = 1.0 + f64::from(cfg.cruiser_bias.0);
    if !scale.is_finite() || scale <= 0.0 {
        return Err(ref_218("growth.assimilate.r1.nonpositive_bias_scale"));
    }
    let n_visited = cfg.tally.points.iter().filter(|p| p.is_some()).count();
    if n_visited == 0 {
        return Ok(RecordStage::new());
    }
    let total_trees: usize = cfg.tally.points.iter().flatten().map(Vec::len).sum();
    let origin = PackedOrigin::from_year(TreeOrigin::Natural, cfg.entry_year)?;
    let key = identity_key(
        cfg.spec,
        cfg.r,
        "growth.assimilate",
        "latent-dbh",
        cfg.stand.as_str(),
        cfg.kernel_word,
    )?;

    let mut stage = RecordStage::with_capacity(total_trees);
    let mut draw_slot = 0u64;
    let n_vis_f = n_visited as f64;
    for trees in cfg.tally.points.iter().flatten() {
        for tree in trees {
            let d_obs = exact_qty_to_f64(tree.dbh_in, "r1_tally.dbh_in")?;
            if !d_obs.is_finite() || d_obs <= 0.0 {
                return Err(ref_218("growth.assimilate.r1.nonpositive_obs_dbh"));
            }
            let base = draw_slot
                .checked_mul(MAX_LATENT_DBH_ATTEMPTS)
                .ok_or_else(|| ref_218("growth.assimilate.r1.slot_overflow"))?;
            draw_slot += 1;
            let mut d_lat = None;
            for attempt in 0..MAX_LATENT_DBH_ATTEMPTS {
                let z = if cfg.dbh_sd_in.0 == 0.0 {
                    0.0
                } else {
                    standard_normal(&key, base + attempt)
                };
                let candidate = (d_obs - cfg.dbh_sd_in.0 * z) / scale;
                if candidate.is_finite() && candidate > 0.0 && (candidate as f32) > 0.0 {
                    d_lat = Some(candidate);
                    break;
                }
            }
            let d_lat =
                d_lat.ok_or_else(|| ref_218("growth.assimilate.r1.latent_dbh_redraw_exhausted"))?;
            let tpa_f64 = match (prism_baf, plot_ac) {
                (Some(baf), None) => {
                    let b_k = K_BA_FT2_PER_IN2 * d_lat * d_lat;
                    f64::from(baf) / (b_k * n_vis_f)
                }
                (None, Some(area)) => 1.0 / (f64::from(area) * n_vis_f),
                _ => return Err(ref_218("growth.assimilate.r1.invalid_cruise_design")),
            };
            let tpa = tpa_f64 as f32;
            if !tpa.is_finite() || tpa <= 0.0 {
                return Err(ref_218("growth.assimilate.r1.invalid_expansion_tpa"));
            }
            let ht_ft = match tree.ht_ft {
                Some(h_qty) => {
                    let h = exact_qty_to_f64(h_qty, "r1_tally.ht_ft")? as f32;
                    if !h.is_finite() || h <= 0.0 {
                        return Err(ref_218("growth.assimilate.r1.nonpositive_obs_height"));
                    }
                    h
                }
                None => {
                    let h = impute_ht(tree.species, DbhIn(d_lat))?.0;
                    if !h.is_finite() || h <= 0.0 {
                        return Err(ref_218("growth.assimilate.r1.nonpositive_imputed_height"));
                    }
                    h
                }
            };
            let rec_id = rec_id_for_index(cfg.entry_year, stage.len())
                .map_err(|_| ref_218("growth.assimilate.r1.rec_id_overflow"))?;
            stage.push(StagedRecord {
                rec_id,
                species: tree.species,
                origin,
                dbh_in: d_lat as f32,
                ht_ft,
                tpa,
                cr_pct: DEFAULT_CROWN_RATIO_PCT,
                defect: PackedDefect(0),
                damage: PackedDamage(0),
            });
        }
    }
    Ok(stage)
}

/// Parameters controlling keyed systematic resampling and lognormal jitter for `R_s = 8`
/// (`B3D-WP-05a-64`).
pub struct R8UpdateConfig<'a> {
    pub stand: &'a StandId,
    pub spec: SpecHash,
    pub r: RealizationIdx,
    pub dbh_sd_in: DbhSdIn,
    pub ht_log_sd: LogSd,
    pub kernel_word: u32,
}

/// Result of one per-realization `R_s = 8` particle reweight (and optional resample + jitter).
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleUpdate {
    pub weights_before: [f64; R8_PARTICLES],
    pub weights_after: [f64; R8_PARTICLES],
    pub ess_before: f64,
    pub ess_after: f64,
    pub resampled: bool,
    pub ancestors: [u8; R8_PARTICLES],
    pub particles: Vec<RecordStage>,
}

/// Normalize eight per-particle log-likelihoods using log-sum-exp (`lift::det::exp`); when
/// `ess_before = 1 / sum(w_v^2) < 4.0` (`R_s / 2`), systematically resample at `(u + i) / 8` and
/// apply multiplicative lognormal jitter to `dbh_in` (`sigma_d / dbh_in`) and `ht_ft`
/// (`ht_log_sd`) using keyed `Philox4x32-10` streams (`B3D-WP-05a-64`).
#[allow(clippy::result_large_err)]
pub fn reweight_resample_r8(
    particles: &[RecordStage; R8_PARTICLES],
    log_liks: ParticleLogLiks,
    cfg: &R8UpdateConfig<'_>,
) -> Result<ParticleUpdate, Refusal> {
    reweight_from_prior(particles, log_liks, None, cfg)
}

// Prior weights are private outputs of this same kernel. Only the initial
// ensemble and a post-resampling ensemble start with equal mass.
#[allow(clippy::result_large_err)]
fn reweight_from_prior(
    particles: &[RecordStage; R8_PARTICLES],
    mut log_liks: ParticleLogLiks,
    prior: Option<&[f64; R8_PARTICLES]>,
    cfg: &R8UpdateConfig<'_>,
) -> Result<ParticleUpdate, Refusal> {
    if !cfg.dbh_sd_in.0.is_finite()
        || cfg.dbh_sd_in.0 < 0.0
        || !cfg.ht_log_sd.0.is_finite()
        || cfg.ht_log_sd.0 < 0.0
    {
        return Err(ref_218("growth.assimilate.r8.invalid_jitter_scale"));
    }
    for stage in particles {
        if !stage.columns_aligned() {
            return Err(ref_218("growth.assimilate.r8.unaligned_particle"));
        }
    }
    let mut max_ll = f64::NEG_INFINITY;
    for (i, ll) in log_liks.0.iter_mut().enumerate() {
        if ll.is_nan() || *ll == f64::INFINITY {
            return Err(ref_218("growth.assimilate.r8.invalid_log_lik"));
        }
        if prior.is_some_and(|p| p[i] == 0.0) {
            *ll = f64::NEG_INFINITY;
        }
        max_ll = max_ll.max(*ll);
    }
    if !max_ll.is_finite() {
        return Err(ref_218("growth.assimilate.r8.all_particles_impossible"));
    }
    if let Some(weights) = prior {
        // Remove even a huge common log-likelihood before adding the prior.
        // A second centering protects tiny but positive surviving mass.
        let shift = max_ll;
        max_ll = f64::NEG_INFINITY;
        for (ll, &weight) in log_liks.0.iter_mut().zip(weights) {
            if ll.is_finite() {
                *ll = (*ll - shift) + det::ln(weight);
                max_ll = max_ll.max(*ll);
            }
        }
    }
    let mut unnorm = [0.0_f64; R8_PARTICLES];
    let mut sum = 0.0_f64;
    for (i, &ll) in log_liks.0.iter().enumerate() {
        let w = if ll == f64::NEG_INFINITY {
            0.0
        } else {
            det::exp(ll - max_ll)
        };
        unnorm[i] = w;
        sum += w;
    }
    if !sum.is_finite() || sum <= 0.0 {
        return Err(ref_218("growth.assimilate.r8.weight_sum_degenerate"));
    }
    let mut weights_before = [0.0_f64; R8_PARTICLES];
    let mut sq_sum = 0.0_f64;
    for i in 0..R8_PARTICLES {
        let w = unnorm[i] / sum;
        weights_before[i] = w;
        sq_sum += w * w;
    }
    let ess_before = 1.0 / sq_sum;
    if ess_before >= R8_RESAMPLE_THRESHOLD {
        return Ok(ParticleUpdate {
            weights_before,
            weights_after: weights_before,
            ess_before,
            ess_after: ess_before,
            resampled: false,
            ancestors: [0, 1, 2, 3, 4, 5, 6, 7],
            particles: particles.to_vec(),
        });
    }

    let resamp_key = identity_key(
        cfg.spec,
        cfg.r,
        "growth.assimilate",
        "resample",
        cfg.stand.as_str(),
        cfg.kernel_word,
    )?;
    let u0 = (f64::from(rand::draw(&resamp_key, 0)[0]) + 0.5) / TWO_POW_32_F64;
    let mut ancestors = [0u8; R8_PARTICLES];
    let mut cdf = weights_before[0];
    let mut src = 0usize;
    for (i, anc) in ancestors.iter_mut().enumerate() {
        let target = (u0 + (i as f64)) / (R8_PARTICLES as f64);
        while target > cdf && src + 1 < R8_PARTICLES {
            src += 1;
            cdf += weights_before[src];
        }
        *anc = src as u8;
    }

    let jitter_key = identity_key(
        cfg.spec,
        cfg.r,
        "growth.assimilate",
        "jitter",
        cfg.stand.as_str(),
        cfg.kernel_word,
    )?;
    let mut out_particles = Vec::with_capacity(R8_PARTICLES);
    for (v, &anc) in ancestors.iter().enumerate() {
        let mut copy = particles[usize::from(anc)].clone();
        for idx in 0..copy.len() {
            let d_old = f64::from(copy.dbh_in[idx]);
            let h_old = f64::from(copy.ht_ft[idx]);
            if !d_old.is_finite() || d_old <= 0.0 || !h_old.is_finite() || h_old <= 0.0 {
                return Err(ref_218("growth.assimilate.r8.nonpositive_tree_size"));
            }
            let block = (v as u64)
                .checked_mul(1_048_576)
                .and_then(|b| b.checked_add(idx as u64))
                .ok_or_else(|| ref_218("growth.assimilate.r8.jitter_block_overflow"))?;
            let (zd, zh) = standard_normal_pair(&jitter_key, block);
            let d_new = if cfg.dbh_sd_in.0 == 0.0 {
                copy.dbh_in[idx]
            } else {
                (d_old * det::exp((cfg.dbh_sd_in.0 / d_old) * zd)) as f32
            };
            let h_new = if cfg.ht_log_sd.0 == 0.0 {
                copy.ht_ft[idx]
            } else {
                (h_old * det::exp(cfg.ht_log_sd.0 * zh)) as f32
            };
            if !d_new.is_finite() || d_new <= 0.0 || !h_new.is_finite() || h_new <= 0.0 {
                return Err(ref_218("growth.assimilate.r8.jitter_overflow"));
            }
            copy.dbh_in[idx] = d_new;
            copy.ht_ft[idx] = h_new;
        }
        out_particles.push(copy);
    }
    let uniform = 1.0 / (R8_PARTICLES as f64);
    Ok(ParticleUpdate {
        weights_before,
        weights_after: [uniform; R8_PARTICLES],
        ess_before,
        ess_after: R8_PARTICLES as f64,
        resampled: true,
        ancestors,
        particles: out_particles,
    })
}

/// Stand-level removal and identifiability context required when assimilating
/// [`Evidence::ScaleTicket`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScaleAssimContext {
    pub removals_ft3_ac: RemovalsFt3Ac,
    pub area_ac: StandAreaAc,
    pub green_density: GreenDensityTonsPerFt3,
    pub stand_count: u16,
    pub treated_arm: bool,
    pub updates_population_bias: bool,
    pub has_separating_measurement: bool,
}

/// G-DATA-OBS admission context required when assimilating [`Evidence::TreeMapPrior`].
pub struct TreeMapAssimContext<'a> {
    pub product: &'a ProductRecord,
    pub field: &'a str,
    pub measurand: &'a MeasurandId,
    pub aoa: AoaId,
    pub single_pixel: bool,
    pub as_measured: bool,
}

/// Response-card and history context required when assimilating [`Evidence::Treatment`].
pub struct TreatmentAssimContext<'a> {
    pub card: Option<&'a ResponseCard>,
    pub stand_level_ratios: Option<&'a StandLevelRatios>,
    pub max_rel_err: RelativeTolerance,
    pub history: &'a TreatmentHistory,
}

/// One stand's incoming evidence payload and operator context for [`assimilate`].
pub struct StandAssimItem<'a> {
    pub stand: StandId,
    pub evidence: Evidence,
    pub obs_law: ObsLawSpec,
    pub site_index_ref: ClaimRef,
    pub site_index_claim: Known<SiteIndexClaim>,
    pub entry_year: u16,
    /// Prior `R_s = 8` particle ensemble (one `[RecordStage; 8]` per draw in `set`).
    pub r8_particles: Option<&'a [[RecordStage; R8_PARTICLES]]>,
    pub scale_context: Option<ScaleAssimContext>,
    pub lot_volumes: Option<LotVolumes>,
    pub treemap_context: Option<TreeMapAssimContext<'a>>,
    pub treatment_context: Option<TreatmentAssimContext<'a>>,
    pub crew_id: Option<u16>,
    pub treated_arm: bool,
}

/// Borrowed input bundle for [`assimilate`].
pub struct AssimilateInputs<'a, F> {
    pub cut: &'a EvidenceCut,
    pub prior_event_digests: &'a [Digest32],
    pub as_of: ForestTime,
    pub spec: &'a BeliefSpec,
    pub set: &'a RealizationSet,
    pub registry: &'a Measurements,
    pub landbase: &'a dyn LandbaseView,
    pub crosswalk: &'a EcoCrosswalk,
    pub world: &'a WorldKind,
    pub bodies: &'a dyn EvidenceBodies,
    pub items: &'a [StandAssimItem<'a>],
    pub ctl: &'a KernelCtl<'a>,
    pub impute_ht: F,
}

/// Result returned by [`assimilate`] (§14.7, `BD-161`).
///
/// Entries in `ess`, `per_r_ess_before`, `resampled_draws`, and `projections` are emitted in
/// canonical raw UTF-8 `StandId` byte order regardless of input slice order. For `R_s = 1`, `ess`
/// equals `set.len() as f64` (`64.0` at `W = 64`). For `R_s = 8`, `ess` reports the arithmetic
/// mean of per-`r` pre-resample ESS (`ess_before`) across the realization roster.
#[derive(Clone, Debug, PartialEq)]
pub struct Assimilated {
    pub cut: EvidenceCut,
    pub ess: Vec<(StandId, f64)>,
    pub per_r_ess_before: Vec<(StandId, Vec<f64>)>,
    pub resampled_draws: Vec<(StandId, usize)>,
    pub projections: Vec<(StandId, Digest32)>,
}

/// One stand's posterior after a cruise, scale ticket or harvester file.
/// Arrays follow the immutable realization roster, then particle index. The
/// projection digest in the receipt identifies trees alone, not their weights.
#[derive(Clone, Debug, PartialEq)]
pub struct R8Posterior {
    receipt: Assimilated,
    roster: RealizationSetId,
    world: WorldKind,
    stand: StandId,
    kernel: u32,
    draws: Vec<ParticleUpdate>,
}

impl R8Posterior {
    pub fn receipt(&self) -> &Assimilated {
        &self.receipt
    }

    pub fn stand(&self) -> &StandId {
        &self.stand
    }

    pub fn roster(&self) -> RealizationSetId {
        self.roster
    }

    pub fn world(&self) -> &WorldKind {
        &self.world
    }

    /// Restore the physical opening in original (r, particle) order. The
    /// slab alone carries no probabilities. Pair each list with the matching
    /// `weights_after` entry from `draws()`, including after resampling.
    ///
    /// Costs one solver iteration per list plus one per live record on the
    /// caller's meter. A failed reconstruction never mutates the posterior.
    #[allow(clippy::result_large_err)]
    pub fn opening_slab(
        &self,
        set: &RealizationSet,
        meter: &mut WorkMeter<'_>,
    ) -> Result<WorldTreeSlab, KernelStop> {
        meter.checkpoint()?;
        if set.id != self.roster || set.len() != self.draws.len() {
            return Err(super::contrast::ref_703("growth.assimilate.r8.roster").into());
        }
        meter.step_solver_iters((set.len() * R8_PARTICLES) as u64)?;
        set.validate()?;
        let mut lists = Vec::with_capacity(set.len() * R8_PARTICLES);
        for (draw, update) in set.draws().iter().zip(&self.draws) {
            for (v, stage) in update.particles.iter().enumerate() {
                meter.step_solver_iters(stage.len() as u64)?;
                let key = ListKey {
                    r: draw.r,
                    j: v as u8,
                    stand: self.stand.clone(),
                };
                lists.push((key, stage.clone()));
            }
        }
        meter.checkpoint()?;
        let slab = WorldTreeSlab::from_lists_with_slack(lists, 0).map_err(|e| e.to_refusal())?;
        if slab.digest_v1()? != self.receipt.projections[0].1 {
            return Err(ref_218("growth.assimilate.r8.projection_mismatch").into());
        }
        meter.checkpoint()?;
        Ok(slab)
    }

    /// Use each draw's `particles` with its `weights_after`. Before-resampling
    /// weights and ancestry are included for audit only.
    pub fn draws(&self) -> &[ParticleUpdate] {
        &self.draws
    }
}

/// Advance a single studied stand without losing its particle weights between
/// observations. Start with `item.r8_particles` and the spec's original cut.
/// Continue with the returned cut, its complete event digest set, the same
/// frozen spec and draw roster, and no replacement particles. Failed updates
/// leave the previous posterior reusable. No projection enters the evidence cut.
#[allow(clippy::result_large_err)]
pub fn assimilate_r8<F>(
    inputs: AssimilateInputs<'_, F>,
    previous: Option<&R8Posterior>,
) -> Result<R8Posterior, Refusal>
where
    F: FnMut(SpeciesCode, DbhIn) -> Result<HeightFt, Refusal>,
{
    let [item] = inputs.items else {
        return Err(ref_218("growth.assimilate.r8.expected_one_stand"));
    };
    if inputs.spec.r_stand != R8_PARTICLES as u8 {
        return Err(ref_718("growth.assimilate.r8.expected_eight_particles"));
    }
    if !matches!(
        item.evidence,
        Evidence::CruisePlot { .. } | Evidence::ScaleTicket { .. } | Evidence::HarvesterStems { .. }
    ) {
        return Err(ref_714("growth.assimilate.r8.expected_observation"));
    }
    let stand = item.stand.clone();
    let roster = inputs.set.id;
    let world = inputs.world.clone();
    let kernel = inputs.ctl.seed.kernel;
    if let Some(prior) = previous {
        if &prior.receipt.cut != inputs.cut || prior.roster != roster || prior.world != world
            || prior.stand != stand || prior.kernel != kernel || item.r8_particles.is_some()
        {
            return Err(ref_218("growth.assimilate.r8.posterior_mismatch"));
        }
    } else if inputs.cut != &inputs.spec.cut {
        return Err(ref_218("growth.assimilate.r8.initial_cut_mismatch"));
    }
    let mut draws = Vec::with_capacity(inputs.set.len());
    let receipt = assimilate_inner(inputs, previous, Some(&mut draws))?;
    Ok(R8Posterior { receipt, roster, world, stand, kernel, draws })
}

fn inner_payload_digest(ev: &Evidence) -> Option<Digest32> {
    match ev {
        Evidence::CruisePlot { tally, .. } => Some(tally.0),
        Evidence::ScaleTicket { ticket, .. } => {
            Some(Digest32(hash_bytes(ticket.as_str().as_bytes()).0))
        }
        Evidence::HarvesterStems { file } => Some(*file),
        Evidence::TreeMapPrior { cells, .. } => Some(cells.0),
        _ => None,
    }
}

#[allow(clippy::result_large_err, clippy::too_many_arguments)]
fn score_single_stage(
    op: &dyn ObservationOperator,
    stand: &StandId,
    r: RealizationIdx,
    particle: u8,
    stage: &RecordStage,
    evidence: &Evidence,
    world: &crate::families::WorldDraw,
    spec: &ObsLawSpec,
) -> Result<f64, Refusal> {
    let key = ListKey {
        r,
        j: particle,
        stand: stand.clone(),
    };
    let slab = WorldTreeSlab::from_lists_with_slack(vec![(key, stage.clone())], 0)
        .map_err(|e| e.to_refusal())?;
    let view = slab
        .stand(&TreeListKey {
            realization: r.0,
            particle,
            stand: stand.clone(),
        })
        .ok_or_else(|| ref_218("growth.assimilate.slab_lookup_failed"))?;
    op.log_lik(&view, evidence, world, spec)
}

#[allow(clippy::result_large_err, clippy::too_many_arguments)]
fn score_r8_stand(
    op: &dyn ObservationOperator,
    stand: &StandId,
    evidence: &Evidence,
    obs_law: &ObsLawSpec,
    set: &RealizationSet,
    spec_hash: SpecHash,
    dbh_sd_in: DbhSdIn,
    ht_log_sd: LogSd,
    kernel_word: u32,
    initial: Option<&[[RecordStage; R8_PARTICLES]]>,
    previous: Option<&R8Posterior>,
    mut retained: Option<&mut Vec<ParticleUpdate>>,
) -> Result<(f64, Vec<f64>, usize, Digest32), Refusal> {
    if initial.is_some_and(|p| p.len() != set.len()) {
        return Err(ref_218("growth.assimilate.r8.particle_roster_len_mismatch"));
    }
    // Keep the frozen roster for scoring, but give successive observations
    // independent resampling and jitter streams. The first update retains
    // the original one-shot bitstream.
    let resampling_space = match previous {
        None => spec_hash,
        Some(p) => {
            let mut key = [0u8; 64];
            key[..32].copy_from_slice(&spec_hash.0.0);
            key[32..].copy_from_slice(&p.receipt.cut.events.0);
            SpecHash(Digest32::derive("FFOREST-GROWTH-R8-STEP-1", &key))
        }
    };
    let mut lists = Vec::with_capacity(set.len() * R8_PARTICLES);
    let mut per_r = Vec::with_capacity(set.len());
    let mut resampled_count = 0usize;
    for (draw_idx, draw) in set.draws().iter().enumerate() {
        let prior = previous.map(|p| &p.draws[draw_idx]);
        let ensemble: &[RecordStage; R8_PARTICLES] = match prior {
            Some(p) => p.particles.as_slice().try_into()
                .map_err(|_| ref_218("growth.assimilate.r8.particle_count"))?,
            None => &initial.ok_or_else(|| ref_218("growth.assimilate.r8.missing_particles"))?[draw_idx],
        };
        let mut lls = [0.0_f64; R8_PARTICLES];
        for (v, stage) in ensemble.iter().enumerate() {
            lls[v] = score_single_stage(op, stand, draw.r, v as u8, stage, evidence, draw, obs_law)?;
        }
        let cfg = R8UpdateConfig {
            stand,
            spec: resampling_space,
            r: draw.r,
            dbh_sd_in,
            ht_log_sd,
            kernel_word,
        };
        let upd = reweight_from_prior(
            ensemble, ParticleLogLiks(lls), prior.map(|p| &p.weights_after), &cfg
        )?;
        per_r.push(upd.ess_before);
        if upd.resampled {
            resampled_count += 1;
        }
        let particles = if let Some(out) = retained.as_deref_mut() {
            let copy = upd.particles.clone();
            out.push(upd);
            copy
        } else {
            upd.particles
        };
        for (v, stage) in particles.into_iter().enumerate() {
            lists.push((
                ListKey {
                    r: draw.r,
                    j: v as u8,
                    stand: stand.clone(),
                },
                stage,
            ));
        }
    }
    let slab = WorldTreeSlab::from_lists(lists).map_err(|e| e.to_refusal())?;
    let digest = slab.digest_v1()?;
    let mean_ess = per_r.iter().sum::<f64>() / (per_r.len() as f64);
    Ok((mean_ess, per_r, resampled_count, digest))
}

/// Assimilate one batch of stand evidence items against `(cut, spec, set)` (`BitwisePortable`).
///
/// Refuses:
/// - `FFOREST-REF-119` if `cut.landbase != landbase.landbase_id()`.
/// - `FFOREST-REF-706` if any evidence or inner handle digest is marked as a cached projection.
/// - `FFOREST-REF-709` if any evidence or inner handle digest is marked as an oracle output.
/// - `FFOREST-REF-714` for evidence kinds lacking an M0 operator (`LidarAba`, `FiaPair`,
///   `OwnerPsp`, `Disturbance`) or rows missing owner-filed error-scale parameters.
/// - `FFOREST-REF-704` when a `ScaleTicket` requests a population-bias update without a separating
///   measurement (naming the row's `separating_measurement`).
/// - `FFOREST-REF-718` when `spec.r_stand` is neither `1` nor `8`.
/// - `FFOREST-REF-218` on determinism violation, digest mismatch, missing content body, duplicate
///   stand within one call, or invalid operator inputs.
#[allow(clippy::result_large_err)]
pub fn assimilate<F>(inputs: AssimilateInputs<'_, F>) -> Result<Assimilated, Refusal>
where
    F: FnMut(SpeciesCode, DbhIn) -> Result<HeightFt, Refusal>,
{
    assimilate_inner(inputs, None, None)
}

#[allow(clippy::result_large_err)]
fn assimilate_inner<F>(
    mut inputs: AssimilateInputs<'_, F>,
    previous: Option<&R8Posterior>,
    mut retained: Option<&mut Vec<ParticleUpdate>>,
) -> Result<Assimilated, Refusal>
where
    F: FnMut(SpeciesCode, DbhIn) -> Result<HeightFt, Refusal>,
{
    if !DeterminismClass::BitwisePortable.satisfies(inputs.ctl.determinism) {
        return Err(ref_218("growth.assimilate.determinism_unsupported"));
    }
    let mut meter = inputs.ctl.meter();
    meter
        .checkpoint()
        .map_err(|_| ref_218("growth.assimilate.stopped"))?;
    inputs.cut.validate()?;
    if inputs.cut.events != EvidenceCut::events_digest(inputs.prior_event_digests) {
        return Err(ref_218("growth.assimilate.prior_events_mismatch"));
    }
    if inputs.as_of < inputs.cut.as_of || inputs.as_of > inputs.ctl.now || inputs.cut.as_of < inputs.spec.cut.as_of {
        return Err(ref_218("growth.assimilate.invalid_cut_time"));
    }
    inputs.spec.validate()?;
    inputs.set.validate()?;
    let spec_hash = inputs.spec.spec_hash();
    if inputs.set.spec != spec_hash {
        return Err(ref_218("growth.assimilate.realization_set_spec_mismatch"));
    }
    if inputs.cut.landbase != inputs.landbase.landbase_id() || inputs.cut.landbase != inputs.spec.cut.landbase {
        return Err(ref_119("growth.assimilate.landbase_mismatch"));
    }
    let r_stand = inputs.spec.r_stand;
    if r_stand != 1 && r_stand != R8_PARTICLES as u8 {
        return Err(ref_718("growth.assimilate.r_stand_unsupported"));
    }
    if inputs.set.is_empty() {
        return Err(ref_218("growth.assimilate.empty_realization_set"));
    }

    let mut order: Vec<usize> = (0..inputs.items.len()).collect();
    order.sort_by(|&a, &b| {
        inputs.items[a]
            .stand
            .as_str()
            .as_bytes()
            .cmp(inputs.items[b].stand.as_str().as_bytes())
    });
    let mut seen_stands = BTreeSet::new();
    for &idx in &order {
        if !seen_stands.insert(inputs.items[idx].stand.as_str()) {
            return Err(ref_218("growth.assimilate.duplicate_stand"));
        }
    }

    let kernel_word = inputs.ctl.seed.kernel;
    let w_f64 = inputs.set.len() as f64;
    let mut all_event_digests = inputs.prior_event_digests.to_vec();
    let mut ess = Vec::with_capacity(order.len());
    let mut per_r_ess_before = Vec::with_capacity(order.len());
    let mut resampled_draws = Vec::with_capacity(order.len());
    let mut projections = Vec::with_capacity(order.len());
    let empty_stage = RecordStage::new();

    for idx in order {
        meter
            .checkpoint()
            .map_err(|_| ref_218("growth.assimilate.stopped"))?;
        let item = &inputs.items[idx];
        let in_scope = match &inputs.spec.scope {
            BeliefScope::World => true,
            BeliefScope::SingleStand(stand) => stand == &item.stand,
            BeliefScope::BoundaryConvergence(stands) => stands.binary_search_by(|s|
                s.as_str().cmp(item.stand.as_str())).is_ok(),
        };
        if !in_scope {
            return Err(ref_218("growth.assimilate.stand_outside_scope"));
        }
        let ev_bytes = canonical::to_bytes(&item.evidence)
            .map_err(|_| ref_218("growth.assimilate.evidence_encode"))?;
        let ev_digest = Digest32(hash_bytes(&ev_bytes).0);
        if retained.is_some() && inputs.prior_event_digests.contains(&ev_digest) {
            return Err(ref_218("growth.assimilate.r8.observation_already_applied"));
        }
        if inputs.bodies.is_oracle_source(&ev_digest) {
            return Err(ref_709("growth.assimilate.oracle_evidence"));
        }
        if inputs.bodies.is_projection_digest(&ev_digest) {
            return Err(reject_projection_as_evidence(
                "growth.assimilate.projection_evidence",
            ));
        }
        if let Some(inner) = inner_payload_digest(&item.evidence) {
            if inputs.bodies.is_oracle_source(&inner) {
                return Err(ref_709("growth.assimilate.oracle_payload"));
            }
            if inputs.bodies.is_projection_digest(&inner) {
                return Err(reject_projection_as_evidence(
                    "growth.assimilate.projection_payload",
                ));
            }
        }
        if matches!(
            item.evidence,
            Evidence::LidarAba { .. }
                | Evidence::FiaPair { .. }
                | Evidence::OwnerPsp { .. }
                | Evidence::Disturbance { .. }
        ) {
            return Err(ref_714("growth.assimilate.unregistered_evidence_kind"));
        }
        item.evidence.validate()?;
        let row = inputs.registry.resolve_complete(&item.obs_law)?;

        // Bind Landbase site read for every realization draw without zero-filling `Unknown`.
        for draw in inputs.set.draws() {
            let _site = site_draw_from_landbase(&super::site::SiteLoadInputs {
                landbase: inputs.landbase,
                crosswalk: inputs.crosswalk,
                world: inputs.world,
                stand: &item.stand,
                site_index_ref: item.site_index_ref,
                site_index_claim: &item.site_index_claim,
                spec: spec_hash,
                r: draw.r,
                kernel_word,
            })?;
        }

        let (stand_ess, stand_per_r, stand_resamp, stand_digest) = match &item.evidence {
            Evidence::CruisePlot { design, tally } => {
                let raw = inputs
                    .bodies
                    .tally_bytes(tally)
                    .ok_or_else(|| ref_218("growth.assimilate.cruise.missing_tally_body"))?;
                let decoded = CruiseTally::decode_checked(*tally, raw)?;
                let dbh_sd_in = row
                    .param_f64("dbh_sd_in")?
                    .ok_or_else(|| ref_714("growth.assimilate.cruise.missing_dbh_sd_in"))?;
                let ht_log_sd = row
                    .param_f64("ht_log_sd")?
                    .ok_or_else(|| ref_714("growth.assimilate.cruise.missing_ht_log_sd"))?;
                if r_stand == 1 {
                    let mut lists = Vec::with_capacity(inputs.set.len());
                    for draw in inputs.set.draws() {
                        let cfg = R1RegenConfig {
                            stand: &item.stand,
                            design: *design,
                            tally: &decoded,
                            spec: spec_hash,
                            r: draw.r,
                            cruiser_bias: CruiserBias(draw.biases.cruiser),
                            dbh_sd_in: DbhSdIn(dbh_sd_in),
                            kernel_word,
                            entry_year: item.entry_year,
                        };
                        let stage = regenerate_r1_from_tally(&cfg, &mut inputs.impute_ht)?;
                        lists.push((
                            ListKey {
                                r: draw.r,
                                j: 0,
                                stand: item.stand.clone(),
                            },
                            stage,
                        ));
                    }
                    let slab = WorldTreeSlab::from_lists(lists).map_err(|e| e.to_refusal())?;
                    (w_f64, vec![1.0; inputs.set.len()], 0, slab.digest_v1()?)
                } else {
                    let mut op = CruiseOperator::new(inputs.registry);
                    op.crew_id = item.crew_id;
                    op.treated_arm = item.treated_arm;
                    op.tally_override = Some(&decoded);
                    score_r8_stand(
                        &op,
                        &item.stand,
                        &item.evidence,
                        &item.obs_law,
                        inputs.set,
                        spec_hash,
                        DbhSdIn(dbh_sd_in),
                        LogSd(ht_log_sd),
                        kernel_word,
                        item.r8_particles,
                        previous,
                        retained.as_deref_mut(),
                    )?
                }
            }
            Evidence::ScaleTicket {
                ticket,
                product,
                mc_basis,
                ..
            } => {
                let ctx = item
                    .scale_context
                    .ok_or_else(|| ref_218("growth.assimilate.scale.missing_context"))?;
                let op = ScaleTicketOperator {
                    registry: inputs.registry,
                    ticket_ref: ticket.clone(),
                    product: *product,
                    mc_basis: *mc_basis,
                    removals_ft3_ac: ctx.removals_ft3_ac,
                    area_ac: ctx.area_ac,
                    green_density: ctx.green_density,
                    scale_mc_bias: ScaleMcBias(0.0),
                    stand_count: ctx.stand_count,
                    treated_arm: ctx.treated_arm,
                    updates_population_bias: ctx.updates_population_bias,
                    has_separating_measurement: ctx.has_separating_measurement,
                };
                if r_stand == 8 {
                    score_r8_stand(
                        &op,
                        &item.stand,
                        &item.evidence,
                        &item.obs_law,
                        inputs.set,
                        spec_hash,
                        DbhSdIn(0.0),
                        LogSd(0.0),
                        kernel_word,
                        item.r8_particles,
                        previous,
                        retained.as_deref_mut(),
                    )?
                } else {
                    for draw in inputs.set.draws() {
                        let _ll = score_single_stage(
                            &op,
                            &item.stand,
                            draw.r,
                            0,
                            &empty_stage,
                            &item.evidence,
                            draw,
                            &item.obs_law,
                        )?;
                    }
                    let digest = WorldTreeSlab::empty().digest_v1()?;
                    (w_f64, vec![1.0; inputs.set.len()], 0, digest)
                }
            }
            Evidence::HarvesterStems { file } => {
                let raw = inputs
                    .bodies
                    .stem_bytes(file)
                    .ok_or_else(|| ref_218("growth.assimilate.stems.missing_body"))?;
                let decoded = StemFile::decode_checked(*file, raw)?;
                let dbh_sd_in = row
                    .param_f64("dbh_sd_in")?
                    .ok_or_else(|| ref_714("growth.assimilate.stems.missing_dbh_sd_in"))?;
                let op = HarvesterStemsOperator {
                    registry: inputs.registry,
                    stems_override: Some(&decoded),
                    lot_volumes: item.lot_volumes,
                };
                if r_stand == 8 {
                    score_r8_stand(
                        &op,
                        &item.stand,
                        &item.evidence,
                        &item.obs_law,
                        inputs.set,
                        spec_hash,
                        DbhSdIn(dbh_sd_in),
                        LogSd(0.0),
                        kernel_word,
                        item.r8_particles,
                        previous,
                        retained.as_deref_mut(),
                    )?
                } else {
                    let digest = WorldTreeSlab::empty().digest_v1()?;
                    (w_f64, vec![1.0; inputs.set.len()], 0, digest)
                }
            }
            Evidence::TreeMapPrior { cells, .. } => {
                if row.design != Design::TreeMapPrior {
                    return Err(ref_218("growth.assimilate.treemap.row_design_mismatch"));
                }
                let raw = inputs
                    .bodies
                    .treemap_bytes(cells)
                    .ok_or_else(|| ref_218("growth.assimilate.treemap.missing_body"))?;
                let ctx = item
                    .treemap_context
                    .as_ref()
                    .ok_or_else(|| ref_218("growth.assimilate.treemap.missing_context"))?;
                let _ev_class = admit_treemap_claim(
                    ctx.product,
                    ctx.as_measured,
                    ctx.single_pixel,
                    ctx.field,
                    ctx.measurand,
                    ctx.aoa,
                )?;
                let prior = decode_treemap_prior(*cells, raw)?;
                if prior.stand != item.stand {
                    return Err(ref_218("growth.assimilate.treemap.stand_mismatch"));
                }
                let mixture = TreeMapMixture::new(&prior)?;
                let origin = PackedOrigin::from_year(TreeOrigin::Natural, item.entry_year)?;
                let mut lists = Vec::with_capacity(inputs.set.len() * usize::from(r_stand));
                for draw in inputs.set.draws() {
                    for v in 0..r_stand {
                        let mut stage = RecordStage::new();
                        let Known::Is((_, rows)) =
                            mixture.draw(spec_hash, draw.r, v, kernel_word)?
                        else {
                            return Err(refuse_absence_coerced_to_zero("treemap.coverage"));
                        };
                        for &(species, cls, tpa) in rows {
                            if tpa == 0.0 {
                                continue;
                            }
                            let dbh = dbh_class_midpoint_in(cls);
                            let ht = (inputs.impute_ht)(species, DbhIn(f64::from(dbh)))?.0;
                            if !ht.is_finite() || ht <= 0.0 {
                                return Err(ref_218(
                                    "growth.assimilate.treemap.nonpositive_imputed_height",
                                ));
                            }
                            let rec_id = rec_id_for_index(item.entry_year, stage.len())
                                .map_err(|_| ref_218("growth.assimilate.treemap.rec_id"))?;
                            stage.push(StagedRecord {
                                rec_id,
                                species,
                                origin,
                                dbh_in: dbh,
                                ht_ft: ht,
                                tpa,
                                cr_pct: DEFAULT_CROWN_RATIO_PCT,
                                defect: PackedDefect(0),
                                damage: PackedDamage(0),
                            });
                        }
                        lists.push((
                            ListKey {
                                r: draw.r,
                                j: v,
                                stand: item.stand.clone(),
                            },
                            stage,
                        ));
                    }
                }
                let slab = WorldTreeSlab::from_lists(lists).map_err(|e| e.to_refusal())?;
                let per_r_val = if r_stand == 1 {
                    1.0
                } else {
                    R8_PARTICLES as f64
                };
                let top_ess = if r_stand == 1 {
                    w_f64
                } else {
                    R8_PARTICLES as f64
                };
                (
                    top_ess,
                    vec![per_r_val; inputs.set.len()],
                    0,
                    slab.digest_v1()?,
                )
            }
            Evidence::Treatment { kind, dose, at } => {
                let ctx = item
                    .treatment_context
                    .as_ref()
                    .ok_or_else(|| ref_218("growth.assimilate.treatment.missing_context"))?;
                let mut scratch = ctx.history.clone();
                let _ev_class = apply_observed_treatment(
                    &mut scratch,
                    *at,
                    *kind,
                    dose.clone(),
                    ctx.card,
                    ctx.stand_level_ratios,
                    ctx.max_rel_err,
                )?;
                let digest = WorldTreeSlab::empty().digest_v1()?;
                (w_f64, vec![1.0; inputs.set.len()], 0, digest)
            }
            Evidence::LidarAba { .. }
            | Evidence::FiaPair { .. }
            | Evidence::OwnerPsp { .. }
            | Evidence::Disturbance { .. } => {
                return Err(ref_714("growth.assimilate.unregistered_evidence_kind"));
            }
        };

        all_event_digests.push(ev_digest);
        ess.push((item.stand.clone(), stand_ess));
        per_r_ess_before.push((item.stand.clone(), stand_per_r));
        resampled_draws.push((item.stand.clone(), stand_resamp));
        projections.push((item.stand.clone(), stand_digest));
    }

    let cut = EvidenceCut::from_event_digests(
        inputs.as_of,
        inputs.landbase.landbase_id(),
        &all_event_digests,
    );
    Ok(Assimilated {
        cut,
        ess,
        per_r_ess_before,
        resampled_draws,
        projections,
    })
}
