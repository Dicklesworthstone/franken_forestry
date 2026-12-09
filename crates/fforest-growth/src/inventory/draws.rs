//! Shared world-draw plan, L-06 Sobol/Owen + L-03 keyed Philox realization, optional
//! equicorrelated spatial residuals, site-index draws, area-weighted ownership totals, and FS-09
//! common-mode share calculation (`BD-160`, `ADR-GROW-03`, `ADR-DET-02`, `INV-GROW-1`,
//! `INV-GROW-15`, `B3D-WP-05a-03`, `-09`, `-12`, `-15`, `-16`, `-17`, `-18`, `-66`, `-107`,
//! `B3D-WP-14-05`, `B3D-LEAD-10`).
//!
//! At most `fforest_core::lift::qmc::MAX_SOBOL_DIM` (10) axes draw from the lifted Joe–Kuo Sobol
//! net with Owen scrambling; excess axes and all parameter, bias, spatial, and site-index
//! dimensions use keyed `Philox4x32-10` (`FFOREST-PHILOX-1`). Raising the 10-axis cap is tracked
//! for M2 under §34.4 row `UA-FSIM-13` (entered solely by `BD-454`).

use super::belief::{BeliefSpec, RealizationSet};
use crate::families::{
    AxisSelection, FluxAxis, GrowthFamily, SpatialLogResidual, SpatialResidualSpec, WorldDraw,
};
use crate::state::{ObsBiasDraw, Weight};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, unit_variant};
use fforest_core::ids::{
    Digest32, MemberId, ParamVecRef, RealizationIdx, RealizationSpaceId, SpecHash, StandId,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, WorkBudget};
use fforest_core::lift::det;
use fforest_core::lift::qmc::{MAX_SOBOL_DIM, Sobol};
use fforest_core::money::wide::{WideFrac, WideInt, WorkBudget as WideWorkBudget};
use fforest_core::rand::{self, DrawIdentity, DrawLink, PhiloxKey};
use fforest_core::refusal::{REF_218, REF_703, REF_715, Refusal};
use fforest_core::units::{DistSpec, ExactQty, Known, Ratio};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

const TWO_POW_32_F64: f64 = 4_294_967_296.0;
const TWO_POW_32_U128: u128 = 1_u128 << 32;
const TWO_POW_33_U128: u128 = 1_u128 << 33;
const WIDE_BUDGET_LIMIT: u64 = 1_000_000;
const TAU: f64 = std::f64::consts::TAU;

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_703(locator: &str) -> Refusal {
    Refusal::at(REF_703, locator).expect("registered REF_703")
}

fn ref_715(locator: &str) -> Refusal {
    Refusal::at(REF_715, locator).expect("registered REF_715")
}

/// Stand area in acres (`INV-UNIT-1`; matches `registries/units.toml` `MeasUnit(9)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AreaAc(pub f64);

/// Intensive per-acre stand quantity supplied to [`ownership_total`] (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PerAcreValue(pub f64);

/// Prior site-index distribution carried by a `BeliefSpec`'s registered priors at `base_age_years`
/// (`B3D-WP-05a-66`). A [`DistSpec::Dirac`] point claim returns its exact point value.
#[derive(Clone, Debug, PartialEq)]
pub struct SiteIndexClaim {
    pub base_age_years: u16,
    pub dist: DistSpec,
}

/// Pure, caller-supplied distribution registry backing `BeliefSpec.priors` during [`realize`].
#[derive(Clone, Debug, PartialEq)]
pub struct PriorRegistry {
    pub member_params: BTreeMap<MemberId, Vec<DistSpec>>,
    pub bias_cruiser: DistSpec,
    pub bias_scale_mc: DistSpec,
    pub bias_lidar: DistSpec,
}

impl Default for PriorRegistry {
    fn default() -> Self {
        let unit = DistSpec::Normal { mu: 1.0, sd: 0.0 };
        Self {
            member_params: BTreeMap::new(),
            bias_cruiser: unit.clone(),
            bias_scale_mc: unit.clone(),
            bias_lidar: unit,
        }
    }
}

/// Convergence check axis naming which boundary-refinement run disagreed with `World (64, 1)`
/// (§14.4 `RegimeContrast.convergence`, `B3D-WP-05a-107`). Sorted `W` before `Rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConvergenceAxis {
    W,
    Rs,
}

impl Canonical for ConvergenceAxis {
    fn to_value(&self) -> Value {
        unit_variant(match self {
            Self::W => "W",
            Self::Rs => "Rs",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("W") => Ok(Self::W),
            Some("Rs") => Ok(Self::Rs),
            _ => Err(CanonicalError::new(0, "unknown ConvergenceAxis variant")),
        }
    }
}

/// Verdict sign produced by a regime-contrast evaluation for action-boundary convergence comparison
/// (`B3D-WP-05a-17`, `B3D-WP-05a-107`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContrastVerdict {
    CertifiedPositive,
    CertifiedNegative,
    Indeterminate,
}

/// Outcome of checking `World (64, 1)` against `BoundaryConvergence (128, 1)` and `(64, 8)`
/// (`B3D-WP-05a-17`, `B3D-WP-05a-107`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryConvergenceSummary {
    pub certified: bool,
    pub verdict: ContrastVerdict,
    pub convergence: Option<Vec<ConvergenceAxis>>,
}

/// Evaluate `RegimeContrast.convergence` (`B3D-WP-05a-17`, `B3D-WP-05a-107`):
/// - When both `at_w128` and `at_rs8` are `None` (no action choice reads the contrast), returns
///   `convergence = None` preserving `world`.
/// - When checks are supplied, compares each against `world`; returns `Some([])` when both match,
///   otherwise returns the differing axes sorted `W` before `Rs` with `certified = false` and
///   `verdict = ContrastVerdict::Indeterminate`.
pub fn evaluate_boundary_convergence(
    world: ContrastVerdict,
    at_w128: Option<ContrastVerdict>,
    at_rs8: Option<ContrastVerdict>,
) -> BoundaryConvergenceSummary {
    if at_w128.is_none() && at_rs8.is_none() {
        return BoundaryConvergenceSummary {
            certified: world != ContrastVerdict::Indeterminate,
            verdict: world,
            convergence: None,
        };
    }
    let mut failed = Vec::new();
    match at_w128 {
        Some(v) if v == world => {}
        _ => failed.push(ConvergenceAxis::W),
    }
    match at_rs8 {
        Some(v) if v == world => {}
        _ => failed.push(ConvergenceAxis::Rs),
    }
    if failed.is_empty() {
        BoundaryConvergenceSummary {
            certified: world != ContrastVerdict::Indeterminate,
            verdict: world,
            convergence: Some(Vec::new()),
        }
    } else {
        BoundaryConvergenceSummary {
            certified: false,
            verdict: ContrastVerdict::Indeterminate,
            convergence: Some(failed),
        }
    }
}

/// Partition of a [`GrowthFamily`]'s active axes into priority-ordered L-06 Sobol/Owen axes
/// (`<= MAX_SOBOL_DIM`) and canonical-order keyed Philox axes (`BD-160`, `ADR-GROW-03`).
#[derive(Clone, Debug, PartialEq)]
pub struct DrawPlan {
    pub spec: SpecHash,
    pub qmc_axes: Vec<FluxAxis>,
    pub philox_axes: Vec<FluxAxis>,
    pub spatial: Option<SpatialResidualSpec>,
}

/// Closed-form FS-09 ownership-level stand residual SD and common-mode variance share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fs09Share {
    pub ownership_stand_sd: f64,
    pub common_mode_share: f64,
}

/// Derive the canonical ADR-DET-02 [`PhiloxKey`] (`FFOREST-PHILOX-1`, `B3D-WP-01a-16`,
/// `B3D-WP-05a-16`) with `space = RealizationSpaceId(spec.0)` and `link = DrawLink::None`.
#[allow(clippy::result_large_err)]
pub fn identity_key(
    spec: SpecHash,
    r: RealizationIdx,
    family: &str,
    member: &str,
    entity: &str,
    kernel_word: u32,
) -> Result<PhiloxKey, Refusal> {
    let identity = DrawIdentity {
        space: RealizationSpaceId(spec.0),
        r,
        family: family.to_owned(),
        member: member.to_owned(),
        entity: entity.to_owned(),
        link: DrawLink::None,
    };
    PhiloxKey::derive(&identity, kernel_word)
        .map_err(|_| ref_218("growth.inventory.draws.identity_too_long"))
}

/// Derive the per-axis Owen scrambling seed (`B3D-WP-05a-16`, `B3D-WP-14-05`):
/// `(SpecHash, r = 0, "growth.qmc", axis.axis_text(), "owen").seed`.
#[allow(clippy::result_large_err)]
pub fn owen_axis_seed(spec: SpecHash, axis: FluxAxis, kernel_word: u32) -> Result<u64, Refusal> {
    Ok(identity_key(spec, RealizationIdx(0), "growth.qmc", &axis.axis_text(), "owen", kernel_word)?.seed)
}

/// Draw a pair of independent standard normals via Box–Muller strictly through lifted
/// `fforest_core::lift::det::{ln, sqrt, sin_cos}` using midpoint uniforms in `(0, 1)`.
pub fn standard_normal_pair(key: &PhiloxKey, block_index: u64) -> (f64, f64) {
    let words = rand::draw(key, block_index);
    let u1 = (f64::from(words[0]) + 0.5) / TWO_POW_32_F64;
    let u2 = (f64::from(words[1]) + 0.5) / TWO_POW_32_F64;
    let radius = det::sqrt(-2.0 * det::ln(u1));
    let (s, c) = det::sin_cos(TAU * u2);
    (radius * c, radius * s)
}

/// Draw one standard normal scalar from `key` at counter block `block_index` (`BitwisePortable`).
pub fn standard_normal(key: &PhiloxKey, block_index: u64) -> f64 {
    standard_normal_pair(key, block_index).0
}

fn exact_qty_to_f64(q: ExactQty) -> Result<f64, Refusal> {
    let scale_pow = det::powi(10.0, i32::from(q.scale));
    let value = (q.mantissa as f64) / scale_pow;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ref_218("growth.inventory.draws.dirac_nonfinite"))
    }
}

fn sample_gamma_unit(key: &PhiloxKey, shape: f64, base: u64) -> Result<f64, Refusal> {
    if shape < 1.0 {
        let g = sample_gamma_unit(key, shape + 1.0, base + 1024)?;
        let w = rand::draw(key, base)[0];
        let u = (f64::from(w) + 0.5) / TWO_POW_32_F64;
        return Ok(g * det::pow(u, 1.0 / shape));
    }
    let d = shape - 1.0 / 3.0;
    let c = 1.0 / det::sqrt(9.0 * d);
    for attempt in 0..512u64 {
        let z = standard_normal(key, base + attempt * 2);
        let v_root = 1.0 + c * z;
        if v_root <= 0.0 {
            continue;
        }
        let v = v_root * v_root * v_root;
        let w = rand::draw(key, base + attempt * 2 + 1)[0];
        let u = (f64::from(w) + 0.5) / TWO_POW_32_F64;
        let z2 = z * z;
        if u < 1.0 - 0.0331 * (z2 * z2) || det::ln(u) < 0.5 * z2 + d * (1.0 - v + det::ln(v)) {
            return Ok(d * v);
        }
    }
    Err(ref_218("growth.inventory.draws.gamma_max_attempts"))
}

/// Sample deterministically from a registered [`DistSpec`] using `rand::draw` and `lift::det`
/// only (`BitwisePortable`). A [`DistSpec::Dirac`] yields its point value directly.
#[allow(clippy::result_large_err)]
pub fn sample_dist(key: &PhiloxKey, dist: &DistSpec, slot: u64) -> Result<f64, Refusal> {
    dist.check()
        .map_err(|_| ref_218("growth.inventory.draws.invalid_dist"))?;
    let base = slot.saturating_mul(4096);
    let value = match *dist {
        DistSpec::Normal { mu, sd } => {
            if sd == 0.0 {
                mu
            } else {
                mu + sd * standard_normal(key, base)
            }
        }
        DistSpec::LogNormal { mu, sigma } => {
            if sigma == 0.0 {
                det::exp(mu)
            } else {
                det::exp(mu + sigma * standard_normal(key, base))
            }
        }
        DistSpec::Uniform { lo, hi } => {
            if lo == hi {
                lo
            } else {
                let w = rand::draw(key, base)[0];
                let u = (f64::from(w) + 0.5) / TWO_POW_32_F64;
                lo + (hi - lo) * u
            }
        }
        DistSpec::Dirac { at, .. } => exact_qty_to_f64(at)?,
        DistSpec::Bernoulli { p } => {
            let mut work = WideWorkBudget::new(WIDE_BUDGET_LIMIT)
                .map_err(|_| ref_218("growth.inventory.draws.wide_budget"))?;
            let x = rand::draw(key, base)[0];
            let u = WideFrac::new(
                WideInt::from_u128(2 * u128::from(x) + 1),
                WideInt::from_u128(TWO_POW_33_U128),
                &mut work,
            )
            .map_err(|_| ref_218("growth.inventory.draws.wide_frac"))?;
            let pr = ratio_to_wide_nonneg(p, &mut work)?;
            let ord = pr
                .cmp(&u, &mut work)
                .map_err(|_| ref_218("growth.inventory.draws.wide_cmp"))?;
            if ord == Ordering::Greater { 1.0 } else { 0.0 }
        }
        DistSpec::Gamma { k, theta } => {
            if theta == 0.0 {
                0.0
            } else {
                theta * sample_gamma_unit(key, k, base)?
            }
        }
        DistSpec::Beta { a, b } => {
            let ga = sample_gamma_unit(key, a, base)?;
            let gb = sample_gamma_unit(key, b, base + 2048)?;
            let sum = ga + gb;
            if sum <= 0.0 || !sum.is_finite() {
                return Err(ref_218("growth.inventory.draws.beta_degenerate"));
            }
            ga / sum
        }
        DistSpec::StudentT { mu, s, nu } => {
            if s == 0.0 {
                mu
            } else {
                let z = standard_normal(key, base);
                let g = sample_gamma_unit(key, nu * 0.5, base + 1)?;
                let chi2 = 2.0 * g;
                mu + s * z / det::sqrt(chi2 / nu)
            }
        }
    };
    if value.is_finite() {
        Ok(if value == 0.0 { 0.0 } else { value })
    } else {
        Err(ref_218("growth.inventory.draws.sample_nonfinite"))
    }
}

fn ratio_to_wide_nonneg(r: Ratio, work: &mut WideWorkBudget) -> Result<WideFrac, Refusal> {
    let num = u128::try_from(r.num())
        .map_err(|_| ref_218("growth.inventory.draws.negative_weight"))?;
    let den = u128::from(r.den());
    WideFrac::new(WideInt::from_u128(num), WideInt::from_u128(den), work)
        .map_err(|_| ref_218("growth.inventory.draws.weight_wide"))
}

/// Select the first member (in ascending `MemberId` UTF-8 byte order) whose exact rational
/// cumulative weight strictly exceeds `u` (`B3D-WP-05a-16`):
/// - When `midpoint_offset` is `true` (Philox streams), `u = (x + 1/2) · 2⁻³² = (2x + 1) / 2³³`.
/// - When `midpoint_offset` is `false` (L-06 Sobol ladder `x / 2³²`), `u = x / 2³²`.
///
/// Refuses `FFOREST-REF-218` if `members` is empty, has duplicate ids, contains negative weights,
/// or does not sum strictly to `1`.
#[allow(clippy::result_large_err)]
pub fn pick_member_exact_u32(
    members: &[(MemberId, Weight)],
    x: u32,
    midpoint_offset: bool,
) -> Result<MemberId, Refusal> {
    if members.is_empty() {
        return Err(ref_218("growth.inventory.draws.empty_axis_members"));
    }
    let mut work = WideWorkBudget::new(WIDE_BUDGET_LIMIT)
        .map_err(|_| ref_218("growth.inventory.draws.wide_budget"))?;
    let mut ordered: Vec<(&MemberId, Weight)> = members.iter().map(|(m, w)| (m, *w)).collect();
    ordered.sort_by(|a, b| a.0.as_str().as_bytes().cmp(b.0.as_str().as_bytes()));
    let mut total = WideFrac::integer(0);
    for (idx, (id, weight)) in ordered.iter().enumerate() {
        if idx > 0 && ordered[idx - 1].0 == *id {
            return Err(ref_218("growth.inventory.draws.duplicate_axis_member"));
        }
        if *weight < Ratio::ZERO {
            return Err(ref_218("growth.inventory.draws.negative_weight"));
        }
        let w = ratio_to_wide_nonneg(*weight, &mut work)?;
        total = total
            .add(&w, &mut work)
            .map_err(|_| ref_218("growth.inventory.draws.weight_sum_overflow"))?;
    }
    let one = WideFrac::integer(1);
    if total
        .cmp(&one, &mut work)
        .map_err(|_| ref_218("growth.inventory.draws.wide_cmp"))?
        != Ordering::Equal
    {
        return Err(ref_218("growth.inventory.draws.weights_must_sum_to_one"));
    }
    let u = if midpoint_offset {
        WideFrac::new(
            WideInt::from_u128(2 * u128::from(x) + 1),
            WideInt::from_u128(TWO_POW_33_U128),
            &mut work,
        )
    } else {
        WideFrac::new(
            WideInt::from_u128(u128::from(x)),
            WideInt::from_u128(TWO_POW_32_U128),
            &mut work,
        )
    }
    .map_err(|_| ref_218("growth.inventory.draws.uniform_wide"))?;
    let mut cum = WideFrac::integer(0);
    for (id, weight) in &ordered {
        let w = ratio_to_wide_nonneg(*weight, &mut work)?;
        cum = cum
            .add(&w, &mut work)
            .map_err(|_| ref_218("growth.inventory.draws.weight_cum_overflow"))?;
        if cum
            .cmp(&u, &mut work)
            .map_err(|_| ref_218("growth.inventory.draws.wide_cmp"))?
            == Ordering::Greater
        {
            return Ok((*id).clone());
        }
    }
    // Unreachable because u < 1 and total == 1.
    Ok(ordered.last().expect("non-empty").0.clone())
}

/// Build the QMC/Philox [`DrawPlan`] for `spec` and `family` (`BD-160`, `INV-GROW-15`).
///
/// Independently refuses `FFOREST-REF-715` (exit 3) when `spec.qmc_axes.len() > MAX_SOBOL_DIM`,
/// `FFOREST-REF-718` (exit 3) on an unsupported `(scope, w_world, r_stand)` tuple, and
/// `FFOREST-REF-218` (exit 8) on family id mismatch, duplicate/unknown axes, or an invalid
/// [`SpatialResidualSpec`] (including nonzero or non-metre `range_m`).
#[allow(clippy::result_large_err)]
pub fn draw_plan(
    spec: &BeliefSpec,
    family: &GrowthFamily,
    spatial: Option<SpatialResidualSpec>,
) -> Result<DrawPlan, Refusal> {
    if spec.qmc_axes.len() > MAX_SOBOL_DIM {
        return Err(ref_715("growth.inventory.draws.qmc_axes"));
    }
    spec.validate()?;
    if spec.family != family.id {
        return Err(ref_218("growth.inventory.draws.family_id_mismatch"));
    }
    if let Some(s) = &spatial {
        s.validate()?;
    }
    let mut active = BTreeSet::new();
    for (axis, _) in &family.axes {
        if !active.insert(*axis) {
            return Err(ref_218("growth.inventory.draws.duplicate_family_axis"));
        }
    }
    for axis in &spec.qmc_axes {
        if !active.contains(axis) {
            return Err(ref_218("growth.inventory.draws.qmc_axis_not_in_family"));
        }
    }
    let qmc_set: BTreeSet<FluxAxis> = spec.qmc_axes.iter().copied().collect();
    let philox_axes = FluxAxis::ALL
        .iter()
        .copied()
        .filter(|axis| active.contains(axis) && !qmc_set.contains(axis))
        .collect();
    Ok(DrawPlan {
        spec: spec.spec_hash(),
        qmc_axes: spec.qmc_axes.clone(),
        philox_axes,
        spatial,
    })
}

/// Realize the `r`-th shared [`WorldDraw`] deterministically without cross-replicate state.
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
fn realize_one(
    r: u32,
    spec_hash: SpecHash,
    plan: &DrawPlan,
    spec: &BeliefSpec,
    family: &GrowthFamily,
    axis_map: &BTreeMap<FluxAxis, &[(MemberId, Weight)]>,
    sobol: Option<&Sobol>,
    owen_seeds: &[u64],
    priors: &PriorRegistry,
    kernel_word: u32,
) -> Result<WorldDraw, Refusal> {
    let r_idx = RealizationIdx(r);
    let mut chosen = Vec::with_capacity(plan.qmc_axes.len() + plan.philox_axes.len());

    if let Some(net) = sobol {
        let mut point = vec![0.0_f64; net.dim()];
        for (d, (&axis, &owen_seed)) in plan.qmc_axes.iter().zip(owen_seeds).enumerate() {
            net.point_with_owen_scramble(r, &mut point, owen_seed);
            // `Sobol` produces `f64::from(x) / 2^32`, exact in IEEE-754 binary64.
            let x = (point[d] * TWO_POW_32_F64) as u32;
            let members = axis_map
                .get(&axis)
                .ok_or_else(|| ref_218("growth.inventory.draws.missing_axis"))?;
            let member = pick_member_exact_u32(members, x, false)?;
            chosen.push((axis, member));
        }
    }

    for &axis in &plan.philox_axes {
        let key = identity_key(
            spec_hash,
            r_idx,
            "growth.member",
            &axis.axis_text(),
            "",
            kernel_word,
        )?;
        let x = rand::draw(&key, 0)[0];
        let members = axis_map
            .get(&axis)
            .ok_or_else(|| ref_218("growth.inventory.draws.missing_axis"))?;
        let member = pick_member_exact_u32(members, x, true)?;
        chosen.push((axis, member));
    }

    let selection =
        AxisSelection::new(chosen).map_err(|_| ref_218("growth.inventory.draws.selection"))?;

    // Draw parameter vector per unique selected member in ascending MemberId order and bind its
    // canonical P-8 digest into `ParamVecRef`.
    let unique_members: BTreeSet<&MemberId> =
        selection.as_slice().iter().map(|(_, m)| m).collect();
    let mut drawn_params = Vec::with_capacity(unique_members.len());
    for member in unique_members {
        let specs = priors
            .member_params
            .get(member)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let key = identity_key(
            spec_hash,
            r_idx,
            "growth.param",
            member.as_str(),
            "",
            kernel_word,
        )?;
        let mut vals = Vec::with_capacity(specs.len());
        for (slot, dist) in specs.iter().enumerate() {
            let v = sample_dist(&key, dist, slot as u64)?;
            vals.push(v.to_value());
        }
        drawn_params.push(Value::Array(vec![member.to_value(), Value::Array(vals)]));
    }
    let param_bytes = canonical::encode(&Value::Array(drawn_params))
        .map_err(|_| ref_218("growth.inventory.draws.param_encode"))?;
    let params = ParamVecRef(Digest32::derive("ParamVecRef", &param_bytes));

    let draw_bias = |name: &str, dist: &DistSpec| -> Result<f32, Refusal> {
        let key = identity_key(spec_hash, r_idx, "growth.bias", name, "", kernel_word)?;
        let v = sample_dist(&key, dist, 0)?;
        let f = v as f32;
        if f.is_finite() {
            Ok(if f == 0.0 { 0.0 } else { f })
        } else {
            Err(ref_218("growth.inventory.draws.bias_overflow_f32"))
        }
    };
    let biases = ObsBiasDraw {
        cruiser: draw_bias("cruiser", &priors.bias_cruiser)?,
        scale_mc: draw_bias("scale_mc", &priors.bias_scale_mc)?,
        lidar: draw_bias("lidar", &priors.bias_lidar)?,
    };

    let draw = WorldDraw {
        r: r_idx,
        members: selection,
        coherence: spec.coherence,
        params,
        biases,
        spatial: plan.spatial.clone(),
    };
    family
        .check_draw(&draw)
        .map_err(|_| ref_218("growth.inventory.draws.coherence_violation"))?;
    Ok(draw)
}

/// Realize `spec.w_world` frozen shared world draws (`r = 0..spec.w_world`) obeying `plan`,
/// `spec`, and `family` (`BD-160`, `ADR-GROW-03`, `BitwisePortable`).
///
/// The kernel word is read from `ctl.seed.kernel`. Each draw is validated via
/// `GrowthFamily::check_draw` and frozen via [`RealizationSet::freeze_for_spec`].
#[allow(clippy::result_large_err)]
pub fn realize(
    plan: &DrawPlan,
    spec: &BeliefSpec,
    family: &GrowthFamily,
    priors: &PriorRegistry,
    ctl: &KernelCtl<'_>,
) -> Result<RealizationSet, Refusal> {
    if !DeterminismClass::BitwisePortable.satisfies(ctl.determinism) {
        return Err(ref_218("growth.inventory.draws.determinism_unsupported"));
    }
    if plan.qmc_axes.len() > MAX_SOBOL_DIM || spec.qmc_axes.len() > MAX_SOBOL_DIM {
        return Err(ref_715("growth.inventory.draws.qmc_axes"));
    }
    let expected_plan = draw_plan(spec, family, plan.spatial.clone())?;
    if expected_plan != *plan {
        return Err(ref_218("growth.inventory.draws.plan_mismatch"));
    }
    let mut meter = ctl.meter();
    meter
        .checkpoint()
        .map_err(|_| ref_218("growth.inventory.draws.stopped"))?;
    let spec_hash = plan.spec;
    let kernel_word = ctl.seed.kernel;
    let axis_map: BTreeMap<FluxAxis, &[(MemberId, Weight)]> = family
        .axes
        .iter()
        .map(|(a, ms)| (*a, ms.as_slice()))
        .collect();
    let sobol = (!plan.qmc_axes.is_empty()).then(|| Sobol::new(plan.qmc_axes.len()));
    let mut owen_seeds = Vec::with_capacity(plan.qmc_axes.len());
    for &axis in &plan.qmc_axes {
        owen_seeds.push(owen_axis_seed(spec_hash, axis, kernel_word)?);
    }
    let mut draws = Vec::with_capacity(usize::from(spec.w_world));
    for r in 0..u32::from(spec.w_world) {
        meter
            .charge(WorkBudget {
                stand_years: 0,
                solver_iters: 1,
            })
            .map_err(|_| ref_218("growth.inventory.draws.budget_or_cancel"))?;
        draws.push(realize_one(
            r,
            spec_hash,
            plan,
            spec,
            family,
            &axis_map,
            sobol.as_ref(),
            &owen_seeds,
            priors,
            kernel_word,
        )?);
    }
    RealizationSet::freeze_for_spec(spec, draws)
}

/// Realize a single draw index `r` independently (useful for deterministic worker-thread fan-out
/// before sorting and freezing via [`RealizationSet::freeze_for_spec`]).
#[allow(clippy::result_large_err)]
pub fn realize_draw(
    plan: &DrawPlan,
    spec: &BeliefSpec,
    family: &GrowthFamily,
    priors: &PriorRegistry,
    r: RealizationIdx,
    kernel_word: u32,
) -> Result<WorldDraw, Refusal> {
    if plan.qmc_axes.len() > MAX_SOBOL_DIM || spec.qmc_axes.len() > MAX_SOBOL_DIM {
        return Err(ref_715("growth.inventory.draws.qmc_axes"));
    }
    let expected_plan = draw_plan(spec, family, plan.spatial.clone())?;
    if expected_plan != *plan {
        return Err(ref_218("growth.inventory.draws.plan_mismatch"));
    }
    let axis_map: BTreeMap<FluxAxis, &[(MemberId, Weight)]> = family
        .axes
        .iter()
        .map(|(a, ms)| (*a, ms.as_slice()))
        .collect();
    let sobol = (!plan.qmc_axes.is_empty()).then(|| Sobol::new(plan.qmc_axes.len()));
    let mut owen_seeds = Vec::with_capacity(plan.qmc_axes.len());
    for &axis in &plan.qmc_axes {
        owen_seeds.push(owen_axis_seed(plan.spec, axis, kernel_word)?);
    }
    realize_one(
        r.0,
        plan.spec,
        plan,
        spec,
        family,
        &axis_map,
        sobol.as_ref(),
        &owen_seeds,
        priors,
        kernel_word,
    )
}

/// Draw the equicorrelated stand log-residual (`B3D-WP-05a-17`, FS-09):
/// `residual_s = stand_sd · (√rho · z_c + √(1 − rho) · z_s)`, with `z_c` keyed on
/// `(spec, r, "growth.spatial", "common", "")` and `z_s` keyed on
/// `(spec, r, "growth.spatial", "stand", stand.as_str())`.
///
/// Feed the returned [`SpatialLogResidual`] directly into `crate::families::spatial_factor` to
/// obtain the mean-one DDS multiplier `exp(residual_s − stand_sd² / 2)`.
/// Refuses `FFOREST-REF-218` when `s` is invalid (including `range_m != 0 m` or non-metre unit).
#[allow(clippy::result_large_err)]
pub fn stand_residual(
    spec: SpecHash,
    r: RealizationIdx,
    stand: &StandId,
    s: &SpatialResidualSpec,
    kernel_word: u32,
) -> Result<SpatialLogResidual, Refusal> {
    s.validate()?;
    let rho = s.rho.as_f64();
    let stand_sd = s.stand_sd.as_f64();
    let common_key = identity_key(spec, r, "growth.spatial", "common", "", kernel_word)?;
    let stand_key = identity_key(spec, r, "growth.spatial", "stand", stand.as_str(), kernel_word)?;
    let z_c = standard_normal(&common_key, 0);
    let z_s = standard_normal(&stand_key, 0);
    let value = stand_sd * (det::sqrt(rho) * z_c + det::sqrt(1.0 - rho) * z_s);
    if !value.is_finite() {
        return Err(ref_218("growth.inventory.draws.spatial_residual_nonfinite"));
    }
    Ok(SpatialLogResidual(if value == 0.0 { 0.0 } else { value }))
}

/// Draw `SiteDraw.site_index_ft` per `(r, stand)` keyed on
/// `(spec, r, "growth.site", "site_index", stand.as_str())` (`B3D-WP-05a-66`).
/// `Known::Unknown` propagates unchanged so members reading it refuse `FFOREST-REF-700`.
#[allow(clippy::result_large_err)]
pub fn draw_site_index(
    spec: SpecHash,
    r: RealizationIdx,
    stand: &StandId,
    claim: &Known<SiteIndexClaim>,
    kernel_word: u32,
) -> Result<Known<f32>, Refusal> {
    match claim {
        Known::Unknown(why) => Ok(Known::Unknown(*why)),
        Known::Is(site_claim) => {
            let key = identity_key(
                spec,
                r,
                "growth.site",
                "site_index",
                stand.as_str(),
                kernel_word,
            )?;
            let val = sample_dist(&key, &site_claim.dist, 0)?;
            let f = val as f32;
            if !f.is_finite() {
                return Err(ref_218("growth.inventory.draws.site_index_nonfinite"));
            }
            Ok(Known::Is(if f == 0.0 { 0.0 } else { f }))
        }
    }
}

/// Accumulate area-weighted ownership totals per draw `r` (in ascending `r` order, accumulating
/// stands in canonical UTF-8 `StandId` byte order in `f64`; `ADR-GROW-03`, §8.4/§9.4).
pub fn ownership_total(
    set: &RealizationSet,
    stands: &[(StandId, AreaAc)],
    per_acre: impl Fn(RealizationIdx, &StandId) -> PerAcreValue,
) -> Vec<(RealizationIdx, f64)> {
    let mut ordered: Vec<&(StandId, AreaAc)> = stands.iter().collect();
    ordered.sort_by(|a, b| a.0.as_str().as_bytes().cmp(b.0.as_str().as_bytes()));
    set.draws()
        .iter()
        .map(|draw| {
            let mut sum = 0.0_f64;
            for (stand, area) in &ordered {
                sum += per_acre(draw.r, stand).0 * area.0;
            }
            (draw.r, sum)
        })
        .collect()
}

/// Join two per-`r` series strictly within one [`RealizationSetId`], refusing `FFOREST-REF-703`
/// (`UnpairedContrast`, exit 3) if the sets differ or their `r` indices do not align (`ADR-GROW-03`).
#[allow(clippy::result_large_err)]
pub fn join_on_r<A, B, T>(
    left_set: &RealizationSet,
    left: &[(RealizationIdx, A)],
    right_set: &RealizationSet,
    right: &[(RealizationIdx, B)],
    combine: impl Fn(RealizationIdx, &A, &B) -> T,
) -> Result<Vec<(RealizationIdx, T)>, Refusal> {
    if left_set.id != right_set.id || left.len() != right.len() {
        return Err(ref_703("growth.inventory.draws.unpaired_realization_set"));
    }
    let mut out = Vec::with_capacity(left.len());
    for ((rl, a), (rr, b)) in left.iter().zip(right.iter()) {
        if rl != rr {
            return Err(ref_703("growth.inventory.draws.unpaired_index"));
        }
        out.push((*rl, combine(*rl, a, b)));
    }
    Ok(out)
}

/// Closed-form FS-09 ownership stand-error SD and common-mode variance share computed via lifted
/// `fforest_core::lift::det::sqrt` (X-B2-5 §5).
#[allow(clippy::result_large_err)]
pub fn fs09_closed_form(
    stand_sd: Ratio,
    rho: Ratio,
    common_mode_sd: Ratio,
    stand_count: u32,
) -> Result<Fs09Share, Refusal> {
    if stand_count == 0
        || stand_sd < Ratio::ZERO
        || common_mode_sd < Ratio::ZERO
        || rho < Ratio::ZERO
        || rho > Ratio::ONE
    {
        return Err(ref_218("growth.inventory.draws.fs09_params"));
    }
    let sigma = stand_sd.as_f64();
    let r = rho.as_f64();
    let cm = common_mode_sd.as_f64();
    let n = f64::from(stand_count);
    let stand_var = (sigma * sigma) * (r + (1.0 - r) / n);
    let cm_var = cm * cm;
    let total_var = cm_var + stand_var;
    if total_var <= 0.0 || !total_var.is_finite() {
        return Err(ref_218("growth.inventory.draws.fs09_degenerate"));
    }
    Ok(Fs09Share {
        ownership_stand_sd: det::sqrt(stand_var),
        common_mode_share: cm_var / total_var,
    })
}
