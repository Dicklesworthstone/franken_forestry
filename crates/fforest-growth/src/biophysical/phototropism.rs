//! 3D canopy light interception, phototropism, asymmetric crown plasticity, and dynamic
//! live-crown recession.
//!
//! Models vertical Beer–Lambert PAR attenuation through multi-species canopy strata PLUS
//! 8-sector azimuthal shadow cones cast by neighbor crowns and stand edges, combined with
//! terrain-modulated directional sky PAR from [`crate::biophysical::topography`].
//!
//! Each tree evolves a persistent [`TreePhototropism`] architectural state:
//! - Phototropic stem lean (`lean_rad`, `lean_azimuth_rad`) balancing auxin light-seeking toward
//!   canopy gaps/sun against gravitropic righting and stem flexural stiffness (reaction wood);
//! - Asymmetric 8-sector branch elongation (`sector_reach_ratio: [f64; 8]`) extending shoots
//!   toward sunlit gaps while self-pruning shaded sides;
//! - Lateral crown centroid displacement (`crown_offset_x_m`, `crown_offset_y_m`);
//! - Dynamic crown recession (`cr_pct`) driven by lower-whorl PAR relative to species
//!   [`SpeciesBiology::crown_prune_par_frac`] (`cr_prune`).
//!
//! Pure K1 kernel: 100% `BitwisePortable` via [`fforest_core::lift::det`].

use std::f64::consts::PI;

use fforest_core::lift::det;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::{REF_218, Refusal};

use crate::biophysical::quantities::{LightFraction, ParMjM2Yr, PlotM, StepYears};
use crate::biophysical::species::SpeciesBiology;
use crate::biophysical::topography::{SECTOR_AZIMUTH_DEG, TopographicMicroclimate};

const DEG_TO_RAD: f64 = PI / 180.0;
const SQ_M_PER_ACRE: f64 = 4_046.856_422_4;
const FT_TO_M: f64 = 0.3048;
const IN_TO_CM: f64 = 2.54;
/// Number of vertical canopy height strata for Beer–Lambert light integration.
const VERTICAL_LAYERS: usize = 20;

/// Persistent 3D phototropic architectural state for one tree cohort or stem (`rec_id`).
///
/// Consumed both by the biological light-capture & wind-moment solver and directly by the
/// 3D forest renderer (crown lean angle/azimuth, crown centroid offset, and 8-sector branch
/// reach profile).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreePhototropism {
    /// Horizontal stem coordinates in local stand metres (`+x` = East, `+y` = North).
    pub x_m: f64,
    pub y_m: f64,
    /// Persistent stem lean from vertical (radians, `[0, 0.35]` ≈ `0..20°`).
    pub stem_lean_rad: f64,
    /// Azimuth toward which the upper stem leans (radians clockwise from true north, `[0, 2π)`).
    pub stem_lean_azimuth_rad: f64,
    /// Lateral displacement of the live crown centroid relative to stem base (m, `+x` E, `+y` N).
    pub crown_offset_x_m: f64,
    pub crown_offset_y_m: f64,
    /// Asymmetric branch-length multipliers for the 8 compass sectors `[N, NE, E, SE, S, SW, W, NW]`.
    /// Values > 1 extend branches into sunlit canopy gaps; values < 1 reflect shaded self-pruning.
    pub sector_reach_ratio: [f64; 8],
    /// Cumulative phototropic light-gradient memory (smooths multi-year directional wood growth).
    pub light_grad_x: f64,
    pub light_grad_y: f64,
    /// Cumulative reaction-wood fraction (`[0, 0.85]`): compression wood (conifers) / tension wood
    /// (hardwoods) formed during asymmetric phototropic bending, driving log sweep defect & stiffness.
    pub compression_wood_frac: f64,
    /// Thigmomorphogenesis mechanical wind-sway acclimation (`[0, 1]`): shifts allocation toward
    /// root-flare radial buttressing and lower H/D slenderness on exposed ridges and forest edges.
    pub wind_taper_acclimation: f64,
}

impl TreePhototropism {
    /// Upright symmetric stem at `(x_m, y_m)` before phototropic foraging develops.
    pub const fn upright(x_m: PlotM, y_m: PlotM) -> Self {
        Self {
            x_m: x_m.0,
            y_m: y_m.0,
            stem_lean_rad: 0.0,
            stem_lean_azimuth_rad: PI, // Neutral south default when lean is zero
            crown_offset_x_m: 0.0,
            crown_offset_y_m: 0.0,
            sector_reach_ratio: [1.0; 8],
            light_grad_x: 0.0,
            light_grad_y: 0.0,
            compression_wood_frac: 0.0,
            wind_taper_acclimation: 0.0,
        }
    }

    pub fn validate(&self) -> Result<(), Refusal> {
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        let vals = [
            self.x_m,
            self.y_m,
            self.stem_lean_rad,
            self.stem_lean_azimuth_rad,
            self.crown_offset_x_m,
            self.crown_offset_y_m,
            self.light_grad_x,
            self.light_grad_y,
            self.compression_wood_frac,
            self.wind_taper_acclimation,
        ];
        if vals.iter().any(|v| !v.is_finite()) {
            return Err(bad("growth.biophysical.phototropism.nonfinite"));
        }
        if !(0.0..=0.55).contains(&self.stem_lean_rad) {
            return Err(bad("growth.biophysical.phototropism.lean_range"));
        }
        if !(0.0..=1.0).contains(&self.compression_wood_frac)
            || !(0.0..=1.0).contains(&self.wind_taper_acclimation)
        {
            return Err(bad("growth.biophysical.phototropism.reaction_wood_range"));
        }
        if self
            .sector_reach_ratio
            .iter()
            .any(|&r| !r.is_finite() || !(0.25..=2.2).contains(&r))
        {
            return Err(bad("growth.biophysical.phototropism.sector_reach_range"));
        }
        Ok(())
    }

    /// Mechanical leverage multiplier `(>= 1.0)` imposed by asymmetric crown lean on overturning wind
    /// torque (eccentric crown mass + reaction-wood offset increases static + dynamic base moment).
    pub(crate) fn wind_moment_leverage(&self, height_m: f64) -> f64 {
        let offset = det::hypot(self.crown_offset_x_m, self.crown_offset_y_m);
        let rel_offset = offset / height_m.max(2.0);
        (1.0 + 1.15 * det::sin(self.stem_lean_rad) + 0.65 * rel_offset).clamp(1.0, 1.65)
    }
}

/// Optional canopy edge/gap geometry for a stand (e.g., adjacent clearcut, road corridor, or
/// recent windthrow/beetle gap).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanopyGapBoundary {
    /// Compass azimuth (degrees clockwise from true north) facing an open canopy edge.
    pub open_azimuth_deg: f64,
    /// Openness intensity `[0, 1]` (`0` = closed interior stand, `1` = sharp clearcut edge).
    pub edge_openness: f64,
    /// Distance of this stand / tree from the canopy edge (m).
    pub distance_m: f64,
}

/// Lightweight immutable per-tree input snapshot for the canopy light & phototropism solver.
#[derive(Clone, Copy, Debug)]
pub struct TreeLightInput<'a> {
    pub rec_id: u32,
    pub species: &'a SpeciesBiology,
    pub dbh_in: f64,
    pub ht_ft: f64,
    pub tpa: f64,
    pub cr_pct: u8,
}

/// Per-tree output from one annual canopy light & phototropism step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeLightOutcome {
    pub rec_id: u32,
    /// Mean fractional PAR received across the tree's live crown (`0..=1.4`, relative to flat open sky).
    pub crown_par_frac: f64,
    /// Fractional PAR reaching the bottom of the live crown (drives dynamic crown recession).
    pub lower_crown_par_frac: f64,
    /// Estimated annual absorbed PAR for one representative tree of this cohort (MJ / tree / yr).
    pub absorbed_par_mj_tree_yr: f64,
    /// Species-specific photosynthetic light response multiplier (`0..=1.35`).
    pub light_growth_modifier: f64,
    /// Directional fractional PAR arriving across the 8 compass sectors `[N, NE, E, SE, S, SW, W, NW]`.
    pub sector_par: [f64; 8],
    /// Normalized horizontal light-gradient vector `(east, north)` driving phototropic growth.
    pub light_gradient_en: (f64, f64),
    /// Extra fractional light capture gained by phototropic crown/branch foraging vs a rigid vertical tree.
    pub foraging_light_gain: f64,
    /// Updated live crown ratio (`5..=95`, %) after lower-crown self-pruning / gap retention.
    pub updated_cr_pct: u8,
    /// Thigmomorphogenesis radial allocation factor (`1.0..=1.18`): wind-exposed stems thicken
    /// radially and grow shorter/stockier for mechanical stability.
    pub thigmomorphogenesis_radial_boost: f64,
    /// Updated 3D phototropic stem/crown architectural state.
    pub phototropism: TreePhototropism,
}

/// Stand-level canopy optics summary emitted alongside per-tree light outcomes.
#[derive(Clone, Debug, PartialEq)]
pub struct CanopyLightSummary {
    /// Total stand Leaf Area Index (m² foliage / m² ground).
    pub stand_lai: f64,
    /// Mean dominant canopy top height (m).
    pub top_height_m: f64,
    /// Fractional PAR transmitted to the forest floor (drives natural regeneration & understory fuels).
    pub understory_par_frac: f64,
    /// Mean phototropic stem lean across live trees weighted by TPA (degrees).
    pub mean_stem_lean_deg: f64,
    /// Per-tree light & phototropism results in input record order.
    pub trees: Vec<TreeLightOutcome>,
}

/// Deterministically initialize quasi-uniform 2D stem coordinates (`x_m, y_m`) on a 1-acre
/// (`63.61 m × 63.61 m`) representative plot for records lacking explicit coordinates, using
/// keyed Philox4x32-10 (`BitwisePortable`).
pub fn deterministic_plot_positions(rec_ids: &[u32], seed_word: u32) -> Vec<TreePhototropism> {
    const PLOT_SIDE_M: f64 = 63.614_907; // sqrt(4046.8564)
    let n = rec_ids.len().max(1);
    let cols = (det::sqrt(n as f64).ceil() as usize).max(1);
    let cell = PLOT_SIDE_M / (cols as f64);

    rec_ids
        .iter()
        .enumerate()
        .map(|(idx, &rec_id)| {
            let block = philox4x32_10([rec_id, idx as u32, seed_word, 0x5048_4F54], [0xA11C, 0x7BEE]);
            let jx = (f64::from(block[0]) / f64::from(u32::MAX)) * 0.72 + 0.14;
            let jy = (f64::from(block[1]) / f64::from(u32::MAX)) * 0.72 + 0.14;
            let col = idx % cols;
            let row = idx / cols;
            let x = ((col as f64 + jx) * cell).clamp(0.5, PLOT_SIDE_M - 0.5);
            let y = ((row as f64 + jy) * cell).clamp(0.5, PLOT_SIDE_M - 0.5);
            TreePhototropism::upright(PlotM(x), PlotM(y))
        })
        .collect()
}

/// Solve 3D vertical Beer–Lambert PAR attenuation + 8-sector directional neighbor/terrain/gap
/// shading and update each tree's phototropic stem lean, asymmetric branch elongation, crown
/// centroid offset, and live crown ratio for one growth year (`dt_years`).
pub fn solve_canopy_phototropism(
    trees: &[TreeLightInput<'_>],
    prev_state: &[TreePhototropism],
    topo: &TopographicMicroclimate,
    annual_incident_par_mj_m2_yr: ParMjM2Yr,
    gap: Option<CanopyGapBoundary>,
    dt_years: StepYears,
) -> Result<CanopyLightSummary, Refusal> {
    let annual_incident_par_mj_m2_yr = annual_incident_par_mj_m2_yr.0;
    let dt_years = dt_years.0;
    let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
    if trees.len() != prev_state.len() {
        return Err(bad("growth.biophysical.phototropism.state_len_mismatch"));
    }
    if !annual_incident_par_mj_m2_yr.is_finite() || annual_incident_par_mj_m2_yr < 0.0 {
        return Err(bad("growth.biophysical.phototropism.incident_par"));
    }
    if !dt_years.is_finite() || dt_years <= 0.0 {
        return Err(bad("growth.biophysical.phototropism.dt"));
    }
    for st in prev_state {
        st.validate()?;
    }

    let n = trees.len();
    if n == 0 {
        return Ok(CanopyLightSummary {
            stand_lai: 0.0,
            top_height_m: 0.0,
            understory_par_frac: topo.sky_view_factor,
            mean_stem_lean_deg: 0.0,
            trees: Vec::new(),
        });
    }

    // 1. Precompute geometry & foliage area per tree, plus canopy top height.
    let mut heights_m = vec![0.0_f64; n];
    let mut crown_bases_m = vec![0.0_f64; n];
    let mut crown_radii_m = vec![0.0_f64; n];
    let mut leaf_areas_m2 = vec![0.0_f64; n];
    let mut top_height_m = 0.0_f64;

    for (i, t) in trees.iter().enumerate() {
        if t.tpa <= 0.0 || !t.tpa.is_finite() {
            continue;
        }
        let h_m = (t.ht_ft * FT_TO_M).max(0.5);
        let d_cm = (t.dbh_in * IN_TO_CM).max(0.5);
        let cr_f = (f64::from(t.cr_pct) / 100.0).clamp(0.05, 0.98);
        heights_m[i] = h_m;
        crown_bases_m[i] = h_m * (1.0 - cr_f);
        crown_radii_m[i] = t.species.crown_radius_m(d_cm, cr_f);
        leaf_areas_m2[i] = t.species.leaf_area_m2(d_cm, cr_f);
        if h_m > top_height_m {
            top_height_m = h_m;
        }
    }

    if top_height_m <= 0.0 {
        let out = trees
            .iter()
            .zip(prev_state)
            .map(|(t, &st)| TreeLightOutcome {
                rec_id: t.rec_id,
                crown_par_frac: 0.0,
                lower_crown_par_frac: 0.0,
                absorbed_par_mj_tree_yr: 0.0,
                light_growth_modifier: 0.0,
                sector_par: [0.0; 8],
                light_gradient_en: (0.0, 0.0),
                foraging_light_gain: 0.0,
                updated_cr_pct: t.cr_pct,
                thigmomorphogenesis_radial_boost: 1.0,
                phototropism: st,
            })
            .collect();
        return Ok(CanopyLightSummary {
            stand_lai: 0.0,
            top_height_m: 0.0,
            understory_par_frac: topo.sky_view_factor,
            mean_stem_lean_deg: 0.0,
            trees: out,
        });
    }

    // 2. Vertical Beer–Lambert optical depth profile across VERTICAL_LAYERS height bins.
    // Layer 0 = forest floor [0, dz], Layer VERTICAL_LAYERS-1 = top of canopy.
    let dz = (top_height_m / (VERTICAL_LAYERS as f64)).max(0.1);
    let mut layer_optical_depth = [0.0_f64; VERTICAL_LAYERS];
    let mut stand_lai = 0.0_f64;

    for (i, t) in trees.iter().enumerate() {
        if t.tpa <= 0.0 {
            continue;
        }
        let lai_contrib = leaf_areas_m2[i] * t.tpa / SQ_M_PER_ACRE;
        stand_lai += lai_contrib;
        let k_ext = t.species.light_extinction_k;
        let z_bot = crown_bases_m[i];
        let z_top = heights_m[i];
        let crown_len = (z_top - z_bot).max(0.2);

        // Beta-like crown foliage distribution peaking at ~60% up the live crown (matches pine & hardwood profiles).
        let mut weights = [0.0_f64; VERTICAL_LAYERS];
        let mut w_sum = 0.0_f64;
        for (l, w_slot) in weights.iter_mut().enumerate() {
            let bin_lo = (l as f64) * dz;
            let bin_hi = bin_lo + dz;
            let overlap = (bin_hi.min(z_top) - bin_lo.max(z_bot)).max(0.0);
            if overlap > 0.0 {
                let z_mid = 0.5 * (bin_lo.max(z_bot) + bin_hi.min(z_top));
                let rel = ((z_mid - z_bot) / crown_len).clamp(0.01, 0.99);
                // Asymmetric bell peaking at rel ~ 0.60: rel^1.5 * (1 - rel)^1.0.
                let profile = rel * det::sqrt(rel) * (1.0 - rel);
                let w = overlap * profile;
                *w_slot = w;
                w_sum += w;
            }
        }
        if w_sum > 0.0 {
            for (l, &w) in weights.iter().enumerate() {
                if w > 0.0 {
                    layer_optical_depth[l] += k_ext * lai_contrib * (w / w_sum);
                }
            }
        }
    }

    // Cumulative optical depth from top of canopy down to the top/mid of each layer.
    let mut cum_tau_above = [0.0_f64; VERTICAL_LAYERS];
    let mut running_tau = 0.0_f64;
    for l in (0..VERTICAL_LAYERS).rev() {
        cum_tau_above[l] = running_tau + 0.5 * layer_optical_depth[l];
        running_tau += layer_optical_depth[l];
    }
    let total_tau = running_tau;

    // Mean annual terrain insolation ratio relative to flat horizontal sky.
    let mean_terrain_insol = topo.monthly_insolation_ratio.iter().sum::<f64>() / 12.0;
    let understory_par_frac = (mean_terrain_insol * det::exp(-total_tau)).clamp(0.0, 1.5);

    // Precompute compass unit vectors (east = sin(az), north = cos(az)) for the 8 sectors.
    let sector_en: [(f64, f64); 8] = std::array::from_fn(|s| {
        let az = SECTOR_AZIMUTH_DEG[s] * DEG_TO_RAD;
        det::sin_cos(az)
    });

    // 3. Per-tree vertical + 8-sector directional light & phototropism update.
    let mut outcomes = Vec::with_capacity(n);
    let mut lean_deg_weighted_sum = 0.0_f64;
    let mut total_live_tpa = 0.0_f64;

    for (i, t) in trees.iter().enumerate() {
        let prev = prev_state[i];
        if t.tpa <= 0.0 {
            outcomes.push(TreeLightOutcome {
                rec_id: t.rec_id,
                crown_par_frac: 0.0,
                lower_crown_par_frac: 0.0,
                absorbed_par_mj_tree_yr: 0.0,
                light_growth_modifier: 0.0,
                sector_par: [0.0; 8],
                light_gradient_en: (0.0, 0.0),
                foraging_light_gain: 0.0,
                updated_cr_pct: t.cr_pct,
                thigmomorphogenesis_radial_boost: 1.0,
                phototropism: prev,
            });
            continue;
        }

        let z_top = heights_m[i];
        let z_bot = crown_bases_m[i];
        let z_mid = 0.5 * (z_bot + z_top);
        let r_i = crown_radii_m[i];
        let k_ext_i = t.species.light_extinction_k;

        // Vertical Beer–Lambert transmittance across the tree's live crown layers.
        let mut vert_par_num = 0.0_f64;
        let mut vert_par_den = 0.0_f64;
        for (l, &tau_above) in cum_tau_above.iter().enumerate() {
            let bin_lo = (l as f64) * dz;
            let bin_hi = bin_lo + dz;
            let overlap = (bin_hi.min(z_top) - bin_lo.max(z_bot)).max(0.0);
            if overlap > 0.0 {
                // Subtract half of self-shading within own crown layer so solitary open-grown trees get ~1.0.
                let self_tau = (k_ext_i * leaf_areas_m2[i] * t.tpa / SQ_M_PER_ACRE) * (overlap / (z_top - z_bot).max(0.2));
                let eff_tau = (tau_above - 0.5 * self_tau).max(0.0);
                vert_par_num += overlap * det::exp(-eff_tau);
                vert_par_den += overlap;
            }
        }
        let vertical_transmittance = if vert_par_den > 0.0 {
            (vert_par_num / vert_par_den).clamp(0.02, 1.0)
        } else {
            1.0
        };

        // Lower-crown PAR (at bottom 15% of live crown) for dynamic self-pruning/recession.
        let bot_layer = ((z_bot / dz).floor() as usize).min(VERTICAL_LAYERS - 1);
        let lower_transmittance = det::exp(-cum_tau_above[bot_layer]).clamp(0.01, 1.0);

        // 8-sector neighbor shadow occlusion from explicit spatial positions + crown offsets.
        let cx_i = prev.x_m + prev.crown_offset_x_m;
        let cy_i = prev.y_m + prev.crown_offset_y_m;
        let mut sector_occlusion = [0.0_f64; 8];

        for (j, other) in trees.iter().enumerate() {
            if i == j || other.tpa <= 0.0 {
                continue;
            }
            // Only neighbors whose crown rises meaningfully above the lower-mid crown cast directional shade.
            let h_diff = heights_m[j] - z_mid;
            if h_diff <= 0.25 {
                continue;
            }
            let cx_j = prev_state[j].x_m + prev_state[j].crown_offset_x_m;
            let cy_j = prev_state[j].y_m + prev_state[j].crown_offset_y_m;
            let dx = cx_j - cx_i;
            let dy = cy_j - cy_i;
            let dist = det::hypot(dx, dy).max(0.35);
            // Ignore distant neighbors beyond 2.5x height difference (below ~22° shade angle).
            if dist > 2.5 * h_diff + crown_radii_m[j] + r_i {
                continue;
            }
            // Shadow elevation angle subtended by neighbor j from tree i's mid-crown.
            let elev_angle = det::atan2(h_diff, dist); // rad in (0, pi/2)
            let angular_width = det::atan2(crown_radii_m[j], dist);
            let mut az_rad = det::atan2(dx, dy);
            if az_rad < 0.0 {
                az_rad += 2.0 * PI;
            }
            let shade_strength = (elev_angle / (0.5 * PI))
                * (other.species.light_extinction_k / 0.55)
                * ((other.tpa / 60.0).clamp(0.35, 1.8));

            for s in 0..8 {
                let s_az = SECTOR_AZIMUTH_DEG[s] * DEG_TO_RAD;
                let mut diff = (s_az - az_rad).abs();
                if diff > PI {
                    diff = 2.0 * PI - diff;
                }
                let half_cone = (angular_width + 0.35).max(0.40);
                if diff < half_cone {
                    let angular_weight = det::cos((diff / half_cone) * (0.5 * PI));
                    sector_occlusion[s] += shade_strength * angular_weight;
                }
            }
        }

        // Apply optional external canopy edge / gap illumination boost.
        let mut sector_gap_boost = [0.0_f64; 8];
        if let Some(g) = gap
            && g.edge_openness > 0.0
        {
            let edge_atten = det::exp(-g.distance_m.max(0.0) / (1.4 * top_height_m.max(5.0)));
            let g_az = g.open_azimuth_deg * DEG_TO_RAD;
            for s in 0..8 {
                let s_az = SECTOR_AZIMUTH_DEG[s] * DEG_TO_RAD;
                let cos_d = det::cos(s_az - g_az).max(0.0);
                sector_gap_boost[s] = 0.55 * g.edge_openness * edge_atten * cos_d * cos_d;
            }
        }

        // Combine terrain directional sky PAR, vertical canopy transmittance, neighbor shadow cones,
        // and external gap illumination for each of the 8 compass sectors.
        let mut sector_par = [0.0_f64; 8];
        let mut baseline_par_sum = 0.0_f64;
        let mut foraging_par_num = 0.0_f64;
        let mut foraging_par_den = 0.0_f64;

        for s in 0..8 {
            let neighbor_trans = det::exp(-0.95 * sector_occlusion[s]).clamp(0.08, 1.0);
            let combined_trans = (vertical_transmittance * (0.45 + 0.55 * neighbor_trans)
                + sector_gap_boost[s] * (1.0 - 0.5 * vertical_transmittance))
                .clamp(0.02, 1.25);
            let s_par = (mean_terrain_insol * topo.directional_sky_par[s] * combined_trans)
                .clamp(0.01, 1.60);
            sector_par[s] = s_par;
            baseline_par_sum += s_par;

            // Asymmetric branch reach places more leaf area in brighter sectors -> phototropic light gain!
            let w_reach = prev.sector_reach_ratio[s] * prev.sector_reach_ratio[s];
            foraging_par_num += s_par * w_reach;
            foraging_par_den += w_reach;
        }

        let baseline_par = baseline_par_sum / 8.0;
        let foraging_par = if foraging_par_den > 0.0 {
            foraging_par_num / foraging_par_den
        } else {
            baseline_par
        };
        let foraging_light_gain = if baseline_par > 1e-6 {
            ((foraging_par - baseline_par) / baseline_par).clamp(-0.15, 0.35)
        } else {
            0.0
        };

        // Horizontal directional light gradient vector (east, north), normalized by mean PAR.
        let mut gx = 0.0_f64;
        let mut gy = 0.0_f64;
        for s in 0..8 {
            let (e_u, n_u) = sector_en[s];
            gx += sector_par[s] * e_u;
            gy += sector_par[s] * n_u;
        }
        let norm_denom = (4.0 * baseline_par).max(0.05);
        let grad_e = (gx / norm_denom).clamp(-1.0, 1.0);
        let grad_n = (gy / norm_denom).clamp(-1.0, 1.0);
        let grad_mag = det::hypot(grad_e, grad_n).min(1.0);

        // Evolve persistent phototropic architecture:
        // - Younger/more slender stems and high-plasticity species bend/forage faster.
        // - Thick mature stems carry high flexural stiffness (EI ~ DBH^4) and gravitropic wood locks in existing lean.
        let plasticity = t.species.phototropic_plasticity;
        let flexibility = (1.0 / (1.0 + det::pow((t.dbh_in * IN_TO_CM) / 28.0, 1.6))).clamp(0.12, 1.0);
        let mem_alpha = (0.35 * dt_years).clamp(0.05, 0.85);
        let next_grad_x = prev.light_grad_x * (1.0 - mem_alpha) + grad_e * mem_alpha;
        let next_grad_y = prev.light_grad_y * (1.0 - mem_alpha) + grad_n * mem_alpha;
        let next_grad_mag = det::hypot(next_grad_x, next_grad_y).min(1.0);

        // Equilibrium stem lean balances phototropic auxin bend against negative gravitropic righting.
        let target_lean_rad = (0.28 * plasticity * flexibility * next_grad_mag).clamp(0.0, 0.34);
        let lean_rate = (0.22 * dt_years * (0.4 + 0.6 * flexibility)).clamp(0.02, 0.65);
        // Existing lean converts into permanent woody sweep; stem can adjust slowly toward target.
        let next_lean_rad = (prev.stem_lean_rad * (1.0 - lean_rate) + target_lean_rad * lean_rate)
            .clamp(0.0, 0.35);

        let next_lean_az = if next_grad_mag > 1e-4 {
            let mut az = det::atan2(next_grad_x, next_grad_y);
            if az < 0.0 {
                az += 2.0 * PI;
            }
            az
        } else {
            prev.stem_lean_azimuth_rad
        };

        // Update 8-sector branch reach ratios: sunlit sectors elongate, shaded sectors self-prune.
        let branch_rate = (0.25 * dt_years * plasticity).clamp(0.02, 0.60);
        let mut next_sector_reach = [1.0_f64; 8];
        for s in 0..8 {
            let rel_light = if baseline_par > 1e-5 {
                sector_par[s] / baseline_par
            } else {
                1.0
            };
            let target_reach = (1.0 + 0.45 * plasticity * (rel_light - 1.0)).clamp(0.45, 1.65);
            next_sector_reach[s] =
                (prev.sector_reach_ratio[s] * (1.0 - branch_rate) + target_reach * branch_rate)
                    .clamp(0.40, 1.75);
        }

        // Compute new lateral crown centroid offset (stem lean displacement + asymmetric branch centroid).
        let (lean_e, lean_n) = det::sin_cos(next_lean_az);
        let stem_shift_m = z_mid * det::sin(next_lean_rad);
        let mut branch_off_e = 0.0_f64;
        let mut branch_off_n = 0.0_f64;
        for s in 0..8 {
            let (e_u, n_u) = sector_en[s];
            branch_off_e += (next_sector_reach[s] - 1.0) * e_u;
            branch_off_n += (next_sector_reach[s] - 1.0) * n_u;
        }
        let max_offset = (0.35 * z_top).min(r_i * 1.4 + 2.5);
        let raw_off_x = stem_shift_m * lean_e + 0.32 * r_i * branch_off_e;
        let raw_off_y = stem_shift_m * lean_n + 0.32 * r_i * branch_off_n;
        let off_mag = det::hypot(raw_off_x, raw_off_y);
        let (crown_offset_x_m, crown_offset_y_m) = if off_mag > max_offset && off_mag > 1e-9 {
            let sc = max_offset / off_mag;
            (raw_off_x * sc, raw_off_y * sc)
        } else {
            (raw_off_x, raw_off_y)
        };

        // Accumulate reaction wood (compression/tension wood) proportional to sustained stem lean,
        // and thigmomorphogenesis taper acclimation proportional to ridge/edge wind exposure.
        let reaction_target = (2.6 * next_lean_rad).clamp(0.0, 0.85);
        let reaction_rate = (0.18 * dt_years).clamp(0.02, 0.50);
        let next_compression_wood = (prev.compression_wood_frac * (1.0 - reaction_rate)
            + reaction_target * reaction_rate)
            .clamp(0.0, 0.85);

        let gap_wind = gap.map_or(0.0, |g| {
            g.edge_openness * det::exp(-g.distance_m.max(0.0) / (2.0 * top_height_m.max(6.0)))
        });
        let rel_canopy_h = (z_top / top_height_m.max(1.0)).clamp(0.15, 1.0);
        let wind_exp_target = (((topo.wind_exposure_multiplier - 0.72) / 0.55)
            * rel_canopy_h
            + 0.45 * gap_wind)
            .clamp(0.0, 1.0);
        let thigmo_rate = (0.20 * dt_years).clamp(0.02, 0.55);
        let next_wind_taper = (prev.wind_taper_acclimation * (1.0 - thigmo_rate)
            + wind_exp_target * thigmo_rate)
            .clamp(0.0, 1.0);
        let thigmomorphogenesis_radial_boost = (1.0 + 0.16 * next_wind_taper).clamp(1.0, 1.18);

        let next_photo = TreePhototropism {
            x_m: prev.x_m,
            y_m: prev.y_m,
            stem_lean_rad: next_lean_rad,
            stem_lean_azimuth_rad: next_lean_az,
            crown_offset_x_m,
            crown_offset_y_m,
            sector_reach_ratio: next_sector_reach,
            light_grad_x: next_grad_x,
            light_grad_y: next_grad_y,
            compression_wood_frac: next_compression_wood,
            wind_taper_acclimation: next_wind_taper,
        };

        // Dynamic live-crown ratio update:
        // If lower crown receives less PAR than species prune threshold, lower branches die & recede;
        // if sunlit (open stand / post-thinning / gap edge), crown retains or slowly deepens.
        let lower_crown_par_frac =
            (mean_terrain_insol * lower_transmittance * (1.0 + 0.5 * grad_mag * plasticity))
                .clamp(0.005, 1.40);
        let prune_thresh = t.species.crown_prune_par_frac;
        let cr_f = f64::from(t.cr_pct);
        let delta_cr = if lower_crown_par_frac < prune_thresh {
            let deficit = (prune_thresh - lower_crown_par_frac) / prune_thresh;
            // Shade-intolerant pines prune up to ~4-6%/yr under deep closure; shade-tolerant species prune slowly.
            let max_recession = 6.5 * (1.15 - 0.65 * t.species.shade_tolerance);
            -max_recession * deficit * dt_years
        } else {
            let surplus = ((lower_crown_par_frac - prune_thresh) / (1.0 - prune_thresh).max(0.1))
                .min(1.0);
            // Crown deepens slowly via apical height growth outpacing lower-branch death.
            2.8 * surplus * dt_years
        };
        let updated_cr_pct = (cr_f + delta_cr).round().clamp(10.0, 92.0) as u8;

        // Effective crown PAR & photosynthetic light-growth response.
        let crown_par_frac = foraging_par.clamp(0.01, 1.50);
        let light_growth_modifier = t.species.light_response(LightFraction(crown_par_frac));
        // Absorbed PAR per tree (MJ/tree/yr) using Beer–Lambert absorption by own foliage.
        let crown_proj_area = PI * r_i * r_i;
        let own_lai_local = (leaf_areas_m2[i] / crown_proj_area.max(0.5)).min(10.0);
        let f_abs = 1.0 - det::exp(-k_ext_i * own_lai_local);
        let absorbed_par_mj_tree_yr =
            annual_incident_par_mj_m2_yr * crown_par_frac * crown_proj_area * f_abs;

        lean_deg_weighted_sum += (next_lean_rad * (180.0 / PI)) * t.tpa;
        total_live_tpa += t.tpa;

        outcomes.push(TreeLightOutcome {
            rec_id: t.rec_id,
            crown_par_frac,
            lower_crown_par_frac,
            absorbed_par_mj_tree_yr,
            light_growth_modifier,
            sector_par,
            light_gradient_en: (grad_e, grad_n),
            foraging_light_gain,
            updated_cr_pct,
            thigmomorphogenesis_radial_boost,
            phototropism: next_photo,
        });
    }

    let mean_stem_lean_deg = if total_live_tpa > 0.0 {
        lean_deg_weighted_sum / total_live_tpa
    } else {
        0.0
    };

    Ok(CanopyLightSummary {
        stand_lai,
        top_height_m,
        understory_par_frac,
        mean_stem_lean_deg,
        trees: outcomes,
    })
}
