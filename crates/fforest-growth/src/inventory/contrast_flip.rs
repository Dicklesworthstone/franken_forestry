//! K1 [`ContrastFlip`] margins on each [`FlipAxis`] for ADR-GROW-04 Indeterminate contrasts
//! (§14.4, `BD-885`, `B3D-WP-05b-17`, `B3D-WP-05a-27`, `B3D-WP-05a-37`, `B3D-WP-05a-86`).
//!
//! For each axis in canonical [`FlipAxis::ALL`] order (`MortalityScale`, `ResponseEdge`,
//! `AccretionShift`), both regime arms are re-stepped via [`ContrastArm::run`] over the baseline
//! valid draws `r` of the contrast's `RealizationSetId` with strictly one [`StepOverride`] hook
//! moved off its neutral default and every other hook held at default. The paired mean contrast
//! `g(x)` uses `INV-GROW-10`'s physical production `Y(r)` in the contrast's [`PhysicalCurrency`]
//! (`PhysicalCurrency::Cubic` when `ContrastCurrency::ProductEnvelope` or `Evaluated`), with
//! `Δ(r) = Y_b(r) - Y_a(r)` (`INV-GROW-3` pairing).
//!
//! Matching `planning/repro/r9_P3A_checks.py` (`contrast_flip`), each axis scans its pinned
//! 9-point grid, selects the adjacent sign-change bracket `(lo, hi)` (where `(g(lo) > 0) !=
//! (g(hi) > 0)`) minimizing `min(|lo - x0|, |hi - x0|)` with ties keeping the first pair in grid
//! order, and refines it with 40 exact [`Ratio`] halvings. With no sign change, the margin is
//! `edge - x0` for the grid endpoint nearer `x0` (ties keeping the lower endpoint). Every margin
//! is quantized to [`ExactQty`] at scale `14` using exact integer `RoundingRule::TowardZero` at
//! rounding site `growth.contrast.flip` (unit `MeasUnit(21)`, Dimensionless `"1"`), so margins are
//! never overstated toward flipping further from `x0`. Each ceiling `|edge - x0|` is stored
//! exactly at scale `14` paired with the single constant §14.4 `DocRef::ReferenceOnly`.
//!
//! Pure, `BitwisePortable`, zero `HashMap` iteration, and zero embedded conversion factors.

use super::contrast::{
    ContrastCurrency, ContrastFlip, ContrastRequest, FlipAxis, PhysicalCurrency, RosterSlice,
    StepRunner, applied_band_union, canon_f64, canonical_stands, check_roster,
    make_sentinel_empty_slab, map_kernel_stop, ref_218, ref_700, ref_708,
};
use crate::cards::TreatmentKind;
use crate::families::{FluxAxis, StepOverride, WorldDraw};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{RoundingSiteId, Sha256, Url};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, WorkMeter};
use fforest_core::money::wide::WideFrac;
use fforest_core::money::{RoundingInput, RoundingRecord, RoundingRule};
use fforest_core::refusal::Refusal;
use fforest_core::snapshot::DocRef;
use fforest_core::units::{ExactQty, FlipBound, MeasUnit, NotStated, Ratio};
use std::collections::{BTreeMap, BTreeSet};

/// Declared rounding site for `ContrastFlip.margin` (`B3D-WP-05b-17`).
pub const FLIP_ROUNDING_SITE: &str = "growth.contrast.flip";

/// Fixed decimal scale for stored `ContrastFlip` margins and exact grid ceilings (`B3D-WP-05b-17`).
pub const FLIP_SCALE: u8 = 14;

/// `10^FLIP_SCALE` exact scaling factor (`10^14`).
const FLIP_SCALE_FACTOR: u128 = 100_000_000_000_000;

/// Number of exact rational bisection halvings applied to the nearest sign-change bracket (§14.4).
pub const FLIP_HALVINGS: u32 = 40;

/// Existing `registries/units.toml` Dimensionless `"1"` unit identifier (`id = 21`).
pub const UNIT_DIMENSIONLESS: MeasUnit = MeasUnit(21);

/// SHA-256 digest of `planning/snapshots/plan_final.md` pinned by `BD-885` provenance.
pub const PLAN_FINAL_SHA256: [u8; 32] = [
    0x80, 0xd7, 0x4c, 0xff, 0xea, 0xd2, 0xd7, 0x21, 0x32, 0xe3, 0xb0, 0x23, 0x2f, 0x2f, 0x38, 0x86,
    0x31, 0x61, 0xf8, 0x04, 0xb4, 0xb7, 0xab, 0x44, 0x5b, 0xe6, 0xdf, 0x52, 0x18, 0xb7, 0x65, 0x23,
];

/// Stable locator pointing to the §14.4 `ContrastFlip` grid lines in the pinned plan snapshot.
pub const PLAN_FLIP_GRID_LOCATOR: &str =
    "urn:franken-forestry:plan:snapshots/plan_final.md#section-14.4-L3136-L3141";

/// Return the single constant §14.4 `DocRef::ReferenceOnly` attached to every `ContrastFlip`
/// ceiling (`B3D-WP-05b-17`).
pub fn flip_grid_source() -> DocRef {
    DocRef::ReferenceOnly {
        sha256: Sha256(PLAN_FINAL_SHA256),
        locator: Url::parse(PLAN_FLIP_GRID_LOCATOR).expect("static valid plan §14.4 locator URN"),
        licence: LicenceTier::T2OpenAttribution {
            licence_id: "MIT-with-OpenAI-Anthropic-Rider".to_owned(),
            required_notice: "Copyright (c) 2026 Jeffrey Emanuel; see LICENSE".to_owned(),
            change_note_required: false,
        },
    }
}

fn r(num: i64, den: u64) -> Ratio {
    Ratio::from_parts(num, den).expect("static non-zero §14.4 grid ratio")
}

/// Return the pinned 9-point strictly ascending rational grid for `axis` (§14.4, `r9_P3A_checks.py`).
pub fn flip_grid(axis: FlipAxis) -> [Ratio; 9] {
    match axis {
        FlipAxis::MortalityScale => [
            r(1, 10),
            r(1, 5),
            r(1, 3),
            r(1, 2),
            r(1, 1),
            r(2, 1),
            r(3, 1),
            r(5, 1),
            r(10, 1),
        ],
        FlipAxis::ResponseEdge => [
            r(0, 1),
            r(1, 8),
            r(1, 4),
            r(3, 8),
            r(1, 2),
            r(5, 8),
            r(3, 4),
            r(7, 8),
            r(1, 1),
        ],
        FlipAxis::AccretionShift => [
            r(1, 2),
            r(2, 3),
            r(3, 4),
            r(7, 8),
            r(1, 1),
            r(8, 7),
            r(4, 3),
            r(3, 2),
            r(2, 1),
        ],
    }
}

/// Return the default (unperturbed) grid point `x0` for `axis` (§14.4): `1` for
/// `MortalityScale` and `AccretionShift`, `1/2` for `ResponseEdge`.
pub fn flip_default(axis: FlipAxis) -> Ratio {
    match axis {
        FlipAxis::MortalityScale | FlipAxis::AccretionShift => Ratio::ONE,
        FlipAxis::ResponseEdge => r(1, 2),
    }
}

fn canonical_bands(bands: &[TreatmentKind]) -> Vec<TreatmentKind> {
    let mut positions = BTreeSet::new();
    for &kind in bands {
        if let Some(pos) = FluxAxis::ALL
            .iter()
            .position(|ax| *ax == FluxAxis::Response(kind))
        {
            positions.insert(pos);
        }
    }
    positions
        .into_iter()
        .filter_map(|pos| match FluxAxis::ALL[pos] {
            FluxAxis::Response(kind) => Some(kind),
            _ => None,
        })
        .collect()
}

/// Build the single-axis [`StepOverride`] placing `axis` at `value` while keeping all other hooks
/// at their exact neutral defaults `(neutralize = None, response_at = [], mortality_scale = 1,
/// accretion_shift = 1)`. Applied treatment bands for [`FlipAxis::ResponseEdge`] are sorted and
/// deduplicated in canonical `FluxAxis::ALL` order.
pub fn flip_override_for(
    axis: FlipAxis,
    value: Ratio,
    applied_bands: &[TreatmentKind],
) -> StepOverride {
    match axis {
        FlipAxis::MortalityScale => StepOverride {
            neutralize: None,
            response_at: Vec::new(),
            mortality_scale: value,
            accretion_shift: Ratio::ONE,
        },
        FlipAxis::ResponseEdge => StepOverride {
            neutralize: None,
            response_at: canonical_bands(applied_bands)
                .into_iter()
                .map(|kind| (kind, value))
                .collect(),
            mortality_scale: Ratio::ONE,
            accretion_shift: Ratio::ONE,
        },
        FlipAxis::AccretionShift => StepOverride {
            neutralize: None,
            response_at: Vec::new(),
            mortality_scale: Ratio::ONE,
            accretion_shift: value,
        },
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let rem = a % b;
        a = b;
        b = rem;
    }
    a
}

#[allow(clippy::result_large_err)]
fn ratio_from_i128(num: i128, den: u128) -> Result<Ratio, Refusal> {
    if den == 0 {
        return Err(ref_218("growth.contrast.flip.zero_denominator"));
    }
    if num == 0 {
        return Ok(Ratio::ZERO);
    }
    let g = gcd_u128(num.unsigned_abs(), den);
    let rn = num / (g as i128);
    let rd = den / g;
    let n64 = i64::try_from(rn).map_err(|_| ref_218("growth.contrast.flip.ratio_num_overflow"))?;
    let d64 = u64::try_from(rd).map_err(|_| ref_218("growth.contrast.flip.ratio_den_overflow"))?;
    Ratio::from_parts(n64, d64).map_err(|_| ref_218("growth.contrast.flip.ratio_construct"))
}

#[allow(clippy::result_large_err)]
fn ratio_sub(a: Ratio, b: Ratio) -> Result<Ratio, Refusal> {
    let da = u128::from(a.den());
    let db = u128::from(b.den());
    let g = gcd_u128(da, db);
    let sa = (da / g) as i128;
    let sb = (db / g) as i128;
    let num = i128::from(a.num())
        .checked_mul(sb)
        .and_then(|lhs| {
            i128::from(b.num())
                .checked_mul(sa)
                .and_then(|rhs| lhs.checked_sub(rhs))
        })
        .ok_or_else(|| ref_218("growth.contrast.flip.sub_overflow"))?;
    let den = (da / g)
        .checked_mul(db)
        .ok_or_else(|| ref_218("growth.contrast.flip.sub_den_overflow"))?;
    ratio_from_i128(num, den)
}

#[allow(clippy::result_large_err)]
fn ratio_abs_diff(a: Ratio, b: Ratio) -> Result<Ratio, Refusal> {
    let d = ratio_sub(a, b)?;
    ratio_from_i128(i128::from(d.num()).abs(), u128::from(d.den()))
}

#[allow(clippy::result_large_err)]
fn ratio_midpoint(lo: Ratio, hi: Ratio) -> Result<Ratio, Refusal> {
    let da = u128::from(lo.den());
    let db = u128::from(hi.den());
    let g = gcd_u128(da, db);
    let sa = (da / g) as i128;
    let sb = (db / g) as i128;
    let num = i128::from(lo.num())
        .checked_mul(sb)
        .and_then(|lhs| {
            i128::from(hi.num())
                .checked_mul(sa)
                .and_then(|rhs| lhs.checked_add(rhs))
        })
        .ok_or_else(|| ref_218("growth.contrast.flip.mid_overflow"))?;
    let den = (da / g)
        .checked_mul(db)
        .and_then(|d| d.checked_mul(2))
        .ok_or_else(|| ref_218("growth.contrast.flip.mid_den_overflow"))?;
    ratio_from_i128(num, den)
}

/// Quantize an exact rational flip margin `end - x0` (or `edge - x0`) at scale `14` using exact
/// integer truncation [`RoundingRule::TowardZero`] at site `growth.contrast.flip` and unit
/// [`UNIT_DIMENSIONLESS`] (`MeasUnit(21)`), ensuring margins are never overstated (`B3D-WP-05b-17`).
#[allow(clippy::result_large_err)]
pub fn quantize_flip_margin(diff: Ratio) -> Result<(ExactQty, RoundingRecord), Refusal> {
    let abs_num = u128::from(diff.num().unsigned_abs());
    let den = u128::from(diff.den());
    let scaled_num = abs_num
        .checked_mul(FLIP_SCALE_FACTOR)
        .ok_or_else(|| ref_218("growth.contrast.flip.scale_overflow"))?;
    let q_abs = scaled_num / den;
    let mantissa_abs =
        i128::try_from(q_abs).map_err(|_| ref_218("growth.contrast.flip.mantissa_overflow"))?;
    let mantissa = if diff.num() < 0 && mantissa_abs != 0 {
        mantissa_abs
            .checked_neg()
            .ok_or_else(|| ref_218("growth.contrast.flip.mantissa_neg_overflow"))?
    } else {
        mantissa_abs
    };
    let output = ExactQty::new(mantissa, FLIP_SCALE, UNIT_DIMENSIONLESS);
    let site = RoundingSiteId::new(FLIP_ROUNDING_SITE)
        .map_err(|_| ref_218("growth.contrast.flip.site_id"))?;
    let record = RoundingRecord {
        site,
        rule: RoundingRule::TowardZero,
        scale: FLIP_SCALE,
        input: RoundingInput::Fraction(WideFrac::from_ratio(diff).to_bytes()),
        output,
    };
    Ok((output, record))
}

/// Encode the exact grid-side ceiling `|edge - x0|` at scale `14` with zero rounding in unit
/// [`UNIT_DIMENSIONLESS`] (`MeasUnit(21)`). Refuses `FFOREST-REF-218` if `|edge - x0|` is not an
/// exact scale-14 decimal (`B3D-WP-05b-17`).
#[allow(clippy::result_large_err)]
pub fn exact_flip_ceiling(edge: Ratio, x0: Ratio) -> Result<ExactQty, Refusal> {
    let diff = ratio_abs_diff(edge, x0)?;
    let abs_num = u128::from(diff.num().unsigned_abs());
    let den = u128::from(diff.den());
    let scaled = abs_num
        .checked_mul(FLIP_SCALE_FACTOR)
        .ok_or_else(|| ref_218("growth.contrast.flip.ceiling_overflow"))?;
    if !scaled.is_multiple_of(den) {
        return Err(ref_218("growth.contrast.flip.ceiling_not_exact_decimal"));
    }
    let mantissa = i128::try_from(scaled / den)
        .map_err(|_| ref_218("growth.contrast.flip.ceiling_mantissa_overflow"))?;
    Ok(ExactQty::new(mantissa, FLIP_SCALE, UNIT_DIMENSIONLESS))
}

/// Scan `flip_grid(axis)` using `eval`, pick the adjacent sign change nearest `flip_default(axis)`
/// (ties keep the first pair in grid order), refine with 40 exact `Ratio` halvings, and return the
/// encoded [`ContrastFlip`] together with its scale-14 `TowardZero` [`RoundingRecord`].
///
/// Evaluated grid and midpoint ratios are memoized so `eval` is invoked at most `9 + 40 = 49`
/// times per axis. Refuses `FFOREST-REF-218` if `eval` yields a non-finite `f64`.
#[allow(clippy::result_large_err)]
pub fn bisect_flip_axis<F>(
    axis: FlipAxis,
    mut eval: F,
) -> Result<(ContrastFlip, RoundingRecord), Refusal>
where
    F: FnMut(Ratio) -> Result<f64, Refusal>,
{
    let grid = flip_grid(axis);
    let x0 = flip_default(axis);
    let mut seen: BTreeMap<Ratio, bool> = BTreeMap::new();
    let mut eval_pos = |x: Ratio| -> Result<bool, Refusal> {
        if let Some(&cached) = seen.get(&x) {
            return Ok(cached);
        }
        let val = eval(x)?;
        if !val.is_finite() {
            return Err(ref_218("growth.contrast.flip.nonfinite_mean"));
        }
        let is_pos = val > 0.0;
        seen.insert(x, is_pos);
        Ok(is_pos)
    };

    let s0 = eval_pos(x0)?;
    let mut pos = [false; 9];
    for (idx, &pt) in grid.iter().enumerate() {
        pos[idx] = eval_pos(pt)?;
    }

    let mut best: Option<(Ratio, Ratio, Ratio, bool)> = None;
    for i in 0..8 {
        if pos[i] != pos[i + 1] {
            let d_lo = ratio_abs_diff(grid[i], x0)?;
            let d_hi = ratio_abs_diff(grid[i + 1], x0)?;
            let d = if d_lo <= d_hi { d_lo } else { d_hi };
            if best.is_none_or(|(best_d, _, _, _)| d < best_d) {
                best = Some((d, grid[i], grid[i + 1], pos[i]));
            }
        }
    }

    let (end, edge) = match best {
        None => {
            let d0 = ratio_abs_diff(grid[0], x0)?;
            let d8 = ratio_abs_diff(grid[8], x0)?;
            let nearest = if d0 <= d8 { grid[0] } else { grid[8] };
            (nearest, nearest)
        }
        Some((_, mut lo, mut hi, mut lo_pos)) => {
            for _ in 0..FLIP_HALVINGS {
                let mid = ratio_midpoint(lo, hi)?;
                let mid_pos = eval_pos(mid)?;
                if mid_pos == lo_pos {
                    lo = mid;
                    lo_pos = mid_pos;
                } else {
                    hi = mid;
                }
            }
            let default_side = if lo_pos == s0 { lo } else { hi };
            let side_edge = if default_side < x0 { grid[0] } else { grid[8] };
            (default_side, side_edge)
        }
    };

    let diff = ratio_sub(end, x0)?;
    let (margin, record) = quantize_flip_margin(diff)?;
    let ceiling = exact_flip_ceiling(edge, x0)?;
    let flip = ContrastFlip {
        axis,
        margin,
        bound: FlipBound::Bounded {
            ceiling,
            source: flip_grid_source(),
        },
        p: NotStated,
    };
    Ok((flip, record))
}

#[allow(clippy::result_large_err)]
fn eval_paired_mean_physical<V>(
    runner: &StepRunner<'_, V>,
    meter: &mut WorkMeter<'_>,
    valid_draws: &[&WorldDraw],
    ov: &StepOverride,
) -> Result<f64, Refusal> {
    if valid_draws.is_empty() {
        return Err(ref_700("growth.contrast.flip.no_valid_draws"));
    }
    let mut sum = 0.0_f64;
    let mut count = 0_usize;
    for &draw in valid_draws {
        let (delta, oob) = runner.eval_draw_physical(meter, draw, ov, runner.phys_currency)?;
        if !oob {
            sum += delta;
            count += 1;
        }
    }
    if count == 0 {
        return Err(ref_700("growth.contrast.flip.all_draws_out_of_box"));
    }
    if !sum.is_finite() {
        return Err(ref_218("growth.contrast.flip.mean_sum_nonfinite"));
    }
    let mean = canon_f64(sum / (count as f64));
    if !mean.is_finite() {
        return Err(ref_218("growth.contrast.flip.mean_nonfinite"));
    }
    Ok(mean)
}

/// Internal driver shared by [`contrast_flips_with_records`] and [`super::contrast::regime_contrast`].
/// Caches the unperturbed `StepOverride::default()` physical mean across axes so the neutral
/// baseline is evaluated at most once across all three axes (`<= 146` paired evaluations total).
#[allow(clippy::result_large_err)]
pub(super) fn compute_flips_with_runner<V>(
    runner: &StepRunner<'_, V>,
    meter: &mut WorkMeter<'_>,
    valid_draws: &[&WorldDraw],
    initial_default_mean: Option<f64>,
) -> Result<Vec<(ContrastFlip, RoundingRecord)>, Refusal> {
    if valid_draws.is_empty() {
        return Err(ref_700("growth.contrast.flip.no_valid_draws"));
    }
    let bands = applied_band_union(runner.req.arm_a, runner.req.arm_b);
    let mut default_mean = initial_default_mean;
    let mut out = Vec::with_capacity(FlipAxis::ALL.len());
    for axis in FlipAxis::ALL {
        let item = bisect_flip_axis(axis, |x| {
            let ov = flip_override_for(axis, x, &bands);
            if ov.is_default() {
                if let Some(cached) = default_mean {
                    return Ok(cached);
                }
                let mean = eval_paired_mean_physical(runner, meter, valid_draws, &ov)?;
                default_mean = Some(mean);
                return Ok(mean);
            }
            eval_paired_mean_physical(runner, meter, valid_draws, &ov)
        })?;
        out.push(item);
    }
    Ok(out)
}

/// Compute one K1 [`ContrastFlip`] and its companion scale-14 `TowardZero` [`RoundingRecord`] for
/// each [`FlipAxis`] (`MortalityScale`, `ResponseEdge`, `AccretionShift`) by re-stepping both
/// arms of `req` through [`super::contrast::ContrastArm::run`] over all baseline valid draws.
///
/// Uses [`Refusal`] (matching [`super::contrast::regime_contrast`]) so `FFOREST-REF-218`,
/// `FFOREST-REF-242`, `FFOREST-REF-700`, `FFOREST-REF-703`, and `FFOREST-REF-708` surface with
/// their registered exit codes.
#[allow(clippy::result_large_err)]
pub fn contrast_flips_with_records<V>(
    ctl: &KernelCtl<'_>,
    req: &ContrastRequest<'_, V>,
) -> Result<Vec<(ContrastFlip, RoundingRecord)>, Refusal> {
    if !DeterminismClass::BitwisePortable.satisfies(ctl.determinism) {
        return Err(ref_218("growth.contrast.flip.determinism_unsupported"));
    }
    if req.mechanism_axes.is_some() {
        return Err(ref_708("growth.contrast.flip.mechanism_axes_declared"));
    }
    let phys_currency = match req.currency {
        ContrastCurrency::Physical(PhysicalCurrency::ProductEnvelope)
        | ContrastCurrency::Evaluated { .. } => PhysicalCurrency::Cubic,
        ContrastCurrency::Physical(other) => other,
    };
    let roster = RosterSlice {
        spec_hash: req.spec_hash,
        set_id: req.set,
        draws: req.draws,
    };
    check_roster(&roster)?;
    let stands = canonical_stands(req.stands)?;
    let empty_slab = make_sentinel_empty_slab();
    let runner = StepRunner {
        ctl,
        req,
        stands: &stands,
        empty_slab: &empty_slab,
        charge_years: u64::from(req.horizon_y),
        phys_currency,
        oob_currency: phys_currency,
    };
    let mut meter = ctl.meter();
    meter.checkpoint().map_err(map_kernel_stop)?;

    let default_ov = StepOverride::default();
    let mut valid_draws: Vec<&WorldDraw> = Vec::with_capacity(req.draws.len());
    let mut baseline_sum = 0.0_f64;
    for draw in req.draws {
        let (delta, oob) = runner.eval_draw_physical(&mut meter, draw, &default_ov, phys_currency)?;
        if !oob {
            valid_draws.push(draw);
            baseline_sum += delta;
        }
    }
    if valid_draws.is_empty() {
        return Err(ref_700("growth.contrast.flip.no_valid_draws"));
    }
    if !baseline_sum.is_finite() {
        return Err(ref_218("growth.contrast.flip.baseline_sum_nonfinite"));
    }
    let baseline_mean = canon_f64(baseline_sum / (valid_draws.len() as f64));
    compute_flips_with_runner(&runner, &mut meter, &valid_draws, Some(baseline_mean))
}

/// Compute one K1 [`ContrastFlip`] on each [`FlipAxis`] (`MortalityScale`, `ResponseEdge`,
/// `AccretionShift`) for `req` (§14.4, `BD-885`).
#[allow(clippy::result_large_err)]
pub fn contrast_flips<V>(
    ctl: &KernelCtl<'_>,
    req: &ContrastRequest<'_, V>,
) -> Result<Vec<ContrastFlip>, Refusal> {
    Ok(contrast_flips_with_records(ctl, req)?
        .into_iter()
        .map(|(flip, _)| flip)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{
        ClimateClassSet, GrowthValidity, RegimeClassSet, ReleaseSupport, TreatmentKind,
    };
    use crate::families::{
        AxisMember, AxisSelection, CoherenceMode, DataLineage, DdsChain, DdsIn2, FluxAxis,
        FormLineage, GrowthModel, MortalityProb, PartialCycleLaw, SelectionContext, StepOverride,
        StepRefusal, WorldDraw, step_selection,
    };
    use crate::inventory::RealizationSet;
    use crate::inventory::contrast::{
        ArmRun, ArmStepContext, ContrastArm, ContrastEvaluator, RegimeContrast, regime_contrast,
    };
    use crate::state::{
        EnvPeriod, ListKey, ObsBiasDraw, PackedDefect, PackedOrigin, Period, ProductVec,
        RecordStage, SiteDraw, StagedRecord, StandMeta, StandViewMut, StepWitness,
        TreatmentHistory, TreeOrigin, Variant, WorldTreeSlab,
    };
    use fforest_claim::EvidenceClass;
    use fforest_core::canonical::{Canonical, decode, encode};
    use fforest_core::data_contract::{
        DbhProtocol, EcoUnitCode, FvsSnEcoUnit, PackedDamage, SpeciesCode,
    };
    use fforest_core::ids::{
        CardRef, ClaimId, ClaimRef, ClimateDrawRef, Digest32, EvaluatorId, MemberId, ParamVecRef,
        ProductEnvelopeRef, RealizationIdx, RealizationSetId, RegimeId, SpecHash, StandId,
        SupportRef,
    };
    use fforest_core::kernelctl::{CancelProbe, KernelCtl, NeverCancel, WorkBudget};
    use fforest_core::rand;
    use fforest_core::refusal::{REF_218, REF_242, REF_700, REF_703, REF_708};
    use fforest_core::time::ForestTime;
    use fforest_core::units::{Interval, Known};
    use std::cell::RefCell;
    use std::str::FromStr;
    use std::sync::atomic::{AtomicBool, Ordering};

    fn d32(tag: &str) -> Digest32 {
        Digest32::derive("test/bd885", tag.as_bytes())
    }

    fn mid(name: &str) -> MemberId {
        MemberId::new(name).unwrap()
    }

    fn sid(name: &str) -> StandId {
        StandId::new(name).unwrap()
    }

    fn ts(s: &str) -> ForestTime {
        ForestTime::from_str(s).unwrap()
    }

    fn test_ctl<'a>(cancel: &'a dyn CancelProbe, stand_years: u64) -> KernelCtl<'a> {
        let mut budget = WorkBudget::ZERO;
        budget.stand_years = stand_years;
        KernelCtl {
            seed: rand::seed_root("bd885/test", 1).1,
            now: ts("2027-01-01T00:00:00.000000Z"),
            budget,
            determinism: DeterminismClass::BitwisePortable,
            cancel,
        }
    }

    fn witness_closing(open: f64, close: f64) -> StepWitness {
        StepWitness {
            opening: ProductVec([open, 0.0, 0.0, 0.0, 0.0, 0.0]),
            accretion: ProductVec([(close - open).max(0.0), 0.0, 0.0, 0.0, 0.0, 0.0]),
            mortality: ProductVec([(open - close).max(0.0), 0.0, 0.0, 0.0, 0.0, 0.0]),
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec([close, 0.0, 0.0, 0.0, 0.0, 0.0]),
        }
    }

    struct FnArm<F> {
        id: RegimeId,
        treatments: Vec<TreatmentKind>,
        func: F,
    }

    impl<F> ContrastArm for FnArm<F>
    where
        F: Fn(&ArmStepContext<'_>) -> Result<ArmRun, StepRefusal>,
    {
        fn regime(&self) -> RegimeId {
            self.id
        }

        fn applied_treatments(&self) -> &[TreatmentKind] {
            &self.treatments
        }

        fn run(&self, _ctl: &KernelCtl<'_>, step: &ArmStepContext<'_>) -> Result<ArmRun, StepRefusal> {
            (self.func)(step)
        }
    }

    fn make_member(axis: FluxAxis, name: &str, form: FormLineage) -> AxisMember {
        AxisMember {
            id: mid(name),
            axis,
            form,
            data: DataLineage::None,
            validity: GrowthValidity {
                site_index: Interval::new(40.0, 100.0).unwrap(),
                age_y: Interval::new(0.0, 80.0).unwrap(),
                dbh_in_max: 30.0,
                ba_ft2_ac: Interval::new(0.0, 300.0).unwrap(),
                sdi_max: 500.0,
                release: ReleaseSupport::new(vec![(10, 0)], d32("rel")).unwrap(),
                regimes: RegimeClassSet(BTreeSet::from(["planted-pine".to_owned()])),
                climate: ClimateClassSet(BTreeSet::from(["gulf-plain".to_owned()])),
                support: SupportRef(d32("sup")),
            },
            card: CardRef(d32(name)),
            evidence: EvidenceClass::ModelledCalibrated,
            reads_site_index: false,
            reads_eco_unit: false,
        }
    }

    fn make_roster(tag: &str, n: u32, axis: FluxAxis) -> (SpecHash, RealizationSet) {
        let spec = SpecHash(d32(tag));
        let draws: Vec<WorldDraw> = (0..n)
            .map(|i| {
                let m = if i.is_multiple_of(2) {
                    mid("m-fvs")
                } else {
                    mid("m-fia")
                };
                WorldDraw {
                    r: RealizationIdx(i),
                    members: AxisSelection::new(vec![(axis, m)]).unwrap(),
                    coherence: CoherenceMode::CoherentJoint,
                    params: ParamVecRef(d32(&format!("{tag}-p-{i}"))),
                    biases: ObsBiasDraw::default(),
                    spatial: None,
                }
            })
            .collect();
        let set = RealizationSet::freeze(spec, draws).unwrap();
        (spec, set)
    }

    fn make_req<'a, V>(
        arm_a: &'a dyn ContrastArm,
        arm_b: &'a dyn ContrastArm,
        spec_hash: SpecHash,
        set: &'a RealizationSet,
        members: &'a [AxisMember],
        stands: &'a [StandId],
    ) -> ContrastRequest<'a, V> {
        ContrastRequest {
            arm_a,
            arm_b,
            currency: ContrastCurrency::Physical(PhysicalCurrency::Cubic),
            physical_unit: MeasUnit(11),
            evaluator: None,
            conversions: None,
            spec_hash,
            set: set.id,
            draws: set.draws(),
            members,
            stands,
            slab: None,
            model: None,
            env: &[],
            horizon_y: 10,
            h_cal_y: 15,
            h_cal_record: None,
            mechanism_axes: None,
            convergence: None,
        }
    }

    fn exact_qty_to_f64(q: ExactQty) -> f64 {
        (q.mantissa as f64) / (FLIP_SCALE_FACTOR as f64)
    }

    fn expected_bounded_ceiling(flip: &ContrastFlip) -> ExactQty {
        assert_eq!(flip.p, NotStated);
        match &flip.bound {
            FlipBound::Bounded { ceiling, source } => {
                assert_eq!(*source, flip_grid_source());
                *ceiling
            }
            other => panic!("expected FlipBound::Bounded, got {other:?}"),
        }
    }

    fn exact_rational_bisect_margin(axis: FlipAxis, root: Ratio) -> (Ratio, Ratio) {
        let grid = flip_grid(axis);
        let x0 = flip_default(axis);
        let s0 = x0 > root;
        let mut best: Option<(Ratio, Ratio, Ratio)> = None;
        for i in 0..8 {
            if (grid[i] > root) != (grid[i + 1] > root) {
                let d_lo = ratio_abs_diff(grid[i], x0).unwrap();
                let d_hi = ratio_abs_diff(grid[i + 1], x0).unwrap();
                let d = d_lo.min(d_hi);
                if best.is_none_or(|(bd, _, _)| d < bd) {
                    best = Some((d, grid[i], grid[i + 1]));
                }
            }
        }
        let (_, mut lo, mut hi) = best.expect("root lies inside grid");
        for _ in 0..FLIP_HALVINGS {
            let mid = ratio_midpoint(lo, hi).unwrap();
            if (mid > root) == (lo > root) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let end = if (lo > root) == s0 { lo } else { hi };
        let edge = if end < x0 { grid[0] } else { grid[8] };
        (ratio_sub(end, x0).unwrap(), ratio_abs_diff(edge, x0).unwrap())
    }

    fn single_tree_slab() -> (WorldTreeSlab, StandMeta, RecordStage, EnvPeriod, Period) {
        let mut stage = RecordStage::with_capacity(1);
        stage.push(StagedRecord {
            rec_id: 1,
            species: SpeciesCode(131),
            origin: PackedOrigin::from_year(TreeOrigin::Planted, 2010).unwrap(),
            dbh_in: 8.0,
            ht_ft: 50.0,
            tpa: 200.0,
            cr_pct: 50,
            defect: PackedDefect(0),
            damage: PackedDamage::pack(0, 0, 0),
        });
        let slab = WorldTreeSlab::from_lists(vec![(
            ListKey {
                r: RealizationIdx(0),
                j: 0,
                stand: sid("sabine-01"),
            },
            stage,
        )])
        .unwrap();
        let meta = StandMeta {
            stand: sid("sabine-01"),
            at: ts("2027-01-01T00:00:00.000000Z"),
            site: SiteDraw {
                site_index: ClaimRef {
                    id: ClaimId(d32("si")),
                    assessment: None,
                },
                site_index_ft: Known::Is(72.0),
                slope_permille: 40,
                slope_cos_aspect_permille: 20,
                slope_sin_aspect_permille: -15,
                eco_unit: Known::Is(EcoUnitCode("232Fa".to_owned())),
                fvs_sn_eco_unit: Known::Is(FvsSnEcoUnit("232".to_owned())),
            },
            dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
            history: TreatmentHistory::default(),
        };
        let dt = Period::new(ts("2027-01-01T00:00:00.000000Z"), 5).unwrap();
        let env = EnvPeriod {
            period: dt,
            climate: ClimateDrawRef(d32("clim-1")),
        };
        (slab, meta, RecordStage::new(), env, dt)
    }

    #[test]
    fn contrast_flip_mortality_kat() {
        let root = r(452, 1000);
        let (exp_diff, exp_ceil) = exact_rational_bisect_margin(FlipAxis::MortalityScale, root);
        let (exp_qty, _) = quantize_flip_margin(exp_diff).unwrap();
        let (flip, rec) = bisect_flip_axis(FlipAxis::MortalityScale, |k| Ok(k.as_f64() - 0.452)).unwrap();
        assert_eq!(flip.axis, FlipAxis::MortalityScale);
        assert_eq!(flip.margin, exp_qty);
        assert_eq!(flip.margin.scale, FLIP_SCALE);
        assert_eq!(flip.margin.unit, UNIT_DIMENSIONLESS);
        assert!((exact_qty_to_f64(flip.margin) - (-0.548)).abs() <= 1.0e-12);
        assert!(exact_qty_to_f64(flip.margin).abs() <= 0.548);
        assert_eq!(expected_bounded_ceiling(&flip), ExactQty::new(90_000_000_000_000, 14, UNIT_DIMENSIONLESS));
        assert_eq!(exp_ceil, r(9, 10));
        assert_eq!(rec.site.as_str(), FLIP_ROUNDING_SITE);
        assert_eq!(rec.rule, RoundingRule::TowardZero);
        assert_eq!(rec.scale, 14);
        assert_eq!(rec.output, flip.margin);

        // Same KAT routed end-to-end through contrast_flips and ContrastArm.
        let ax = FluxAxis::BackgroundMortality;
        let (spec, set) = make_roster("mort-kat", 4, ax);
        let members = [
            make_member(ax, "m-fvs", FormLineage::FvsLift { variant: Variant("SN".into()) }),
            make_member(ax, "m-fia", FormLineage::FvsLift { variant: Variant("SN".into()) }),
        ];
        let stands = [sid("S-1")];
        let env_a = ProductEnvelopeRef(d32("ea"));
        let env_b = ProductEnvelopeRef(d32("eb"));
        let arm_a = FnArm {
            id: RegimeId(d32("a")),
            treatments: Vec::new(),
            func: move |_: &ArmStepContext<'_>| Ok(ArmRun::new(vec![witness_closing(100.0, 100.0)], vec![true], vec![false], env_a)),
        };
        let arm_b = FnArm {
            id: RegimeId(d32("b")),
            treatments: Vec::new(),
            func: move |s: &ArmStepContext<'_>| {
                let d = s.ov.mortality_scale.as_f64() - 0.452;
                Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d)], vec![true], vec![false], env_b))
            },
        };
        let flips = contrast_flips(&test_ctl(&NeverCancel, 1_000_000), &make_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands)).unwrap();
        assert_eq!(flips.len(), 3);
        assert_eq!(flips[0], flip);
    }

    #[test]
    fn contrast_flip_accretion_kat() {
        let root = r(17, 10);
        let (exp_diff, exp_ceil) = exact_rational_bisect_margin(FlipAxis::AccretionShift, root);
        let (exp_qty, _) = quantize_flip_margin(exp_diff).unwrap();
        let (flip, _) = bisect_flip_axis(FlipAxis::AccretionShift, |a| Ok(a.as_f64() - 1.7)).unwrap();
        assert_eq!(flip.axis, FlipAxis::AccretionShift);
        assert_eq!(flip.margin, exp_qty);
        assert!((exact_qty_to_f64(flip.margin) - 0.7).abs() <= 1.0e-12);
        assert!(exact_qty_to_f64(flip.margin).abs() <= 0.7);
        assert_eq!(expected_bounded_ceiling(&flip), ExactQty::new(100_000_000_000_000, 14, UNIT_DIMENSIONLESS));
        assert_eq!(exp_ceil, r(1, 1));
    }

    #[test]
    fn contrast_flip_none() {
        let (flip, _) = bisect_flip_axis(FlipAxis::MortalityScale, |_| Ok(1.0)).unwrap();
        assert_eq!(flip.margin, ExactQty::new(-90_000_000_000_000, 14, UNIT_DIMENSIONLESS));
        assert_eq!(expected_bounded_ceiling(&flip), ExactQty::new(90_000_000_000_000, 14, UNIT_DIMENSIONLESS));
        assert_eq!(flip.margin.mantissa.abs(), expected_bounded_ceiling(&flip).mantissa);
    }

    #[test]
    fn flip_hooks_owned_axes_only() {
        // Driver-level ownership test using trait doubles (BD-154 M-FVS-SN, BD-169 M-FIA, and
        // BD-170 Climate member crates are not yet landed): step_selection must scope each axis's
        // StepOverride strictly to its owned hook.
        struct RecordingMember<'a> {
            axis: FluxAxis,
            base_mort: f64,
            stock: &'a std::cell::Cell<f64>,
            seen: RefCell<Vec<StepOverride>>,
        }
        impl GrowthModel for RecordingMember<'_> {
            fn step(
                &self,
                _ctl: &KernelCtl<'_>,
                _s: &mut StandViewMut<'_>,
                _w: &WorldDraw,
                ov: &StepOverride,
                _env: &EnvPeriod,
                _dt: Period,
            ) -> Result<StepWitness, StepRefusal> {
                self.seen.borrow_mut().push(ov.clone());
                let open = self.stock.get();
                let mort = if self.axis == FluxAxis::BackgroundMortality {
                    StepOverride::scale_mortality(MortalityProb(self.base_mort), ov.mortality_scale).0
                } else {
                    0.0
                };
                let close = open - mort;
                self.stock.set(close);
                Ok(StepWitness {
                    opening: ProductVec([open, 0.0, 0.0, 0.0, 0.0, 0.0]),
                    accretion: ProductVec::ZERO,
                    mortality: ProductVec([mort, 0.0, 0.0, 0.0, 0.0, 0.0]),
                    removals: ProductVec::ZERO,
                    reclass_in: ProductVec::ZERO,
                    reclass_out: ProductVec::ZERO,
                    closing: ProductVec([close, 0.0, 0.0, 0.0, 0.0, 0.0]),
                })
            }
            fn partial_cycle(&self) -> Option<PartialCycleLaw> {
                None
            }
            fn climate_multiplier(
                &self,
                _ctl: &KernelCtl<'_>,
                _s: &StandViewMut<'_>,
                _w: &WorldDraw,
                ov: &StepOverride,
                _env: &EnvPeriod,
                _dt: Period,
            ) -> Option<Result<f64, Refusal>> {
                self.seen.borrow_mut().push(ov.clone());
                Some(Ok(1.12))
            }
        }

        let stock = std::cell::Cell::new(100.0);
        let dg = RecordingMember { axis: FluxAxis::DiameterGrowth, base_mort: 0.0, stock: &stock, seen: RefCell::new(Vec::new()) };
        let ht = RecordingMember { axis: FluxAxis::HeightGrowth, base_mort: 0.0, stock: &stock, seen: RefCell::new(Vec::new()) };
        let bm = RecordingMember { axis: FluxAxis::BackgroundMortality, base_mort: 0.15, stock: &stock, seen: RefCell::new(Vec::new()) };
        let sdi = RecordingMember { axis: FluxAxis::MaxDensity, base_mort: 0.0, stock: &stock, seen: RefCell::new(Vec::new()) };
        let clim = RecordingMember { axis: FluxAxis::Climate, base_mort: 0.0, stock: &stock, seen: RefCell::new(Vec::new()) };
        let thin = RecordingMember { axis: FluxAxis::Response(TreatmentKind::Thin), base_mort: 0.0, stock: &stock, seen: RefCell::new(Vec::new()) };

        let mut models: BTreeMap<MemberId, &dyn GrowthModel> = BTreeMap::new();
        models.insert(mid("m-fvs-sn-diameter-growth"), &dg);
        models.insert(mid("m-fvs-sn-height-growth"), &ht);
        models.insert(mid("m-fvs-sn-background-mortality"), &bm);
        models.insert(mid("m-fvs-sn-max-density"), &sdi);
        models.insert(mid("climate-clean-room"), &clim);
        models.insert(mid("response-thin"), &thin);

        let w = WorldDraw {
            r: RealizationIdx(0),
            members: AxisSelection::new(vec![
                (FluxAxis::DiameterGrowth, mid("m-fvs-sn-diameter-growth")),
                (FluxAxis::HeightGrowth, mid("m-fvs-sn-height-growth")),
                (FluxAxis::BackgroundMortality, mid("m-fvs-sn-background-mortality")),
                (FluxAxis::MaxDensity, mid("m-fvs-sn-max-density")),
                (FluxAxis::Climate, mid("climate-clean-room")),
                (FluxAxis::Response(TreatmentKind::Thin), mid("response-thin")),
            ])
            .unwrap(),
            coherence: CoherenceMode::CoherentJoint,
            params: ParamVecRef(d32("p0")),
            biases: ObsBiasDraw::default(),
            spatial: None,
        };
        let ov_k = StepOverride {
            neutralize: None,
            response_at: vec![(TreatmentKind::Thin, r(3, 4)), (TreatmentKind::FertilizeNP, r(1, 4))],
            mortality_scale: r(2, 1),
            accretion_shift: r(3, 2),
        };
        let (mut slab_base, mut meta_base, mut st_base, env, dt) = single_tree_slab();
        let (mut slab_k, mut meta_k, mut st_k, _, _) = single_tree_slab();
        let ctl = test_ctl(&NeverCancel, 100);
        let ctx = SelectionContext::default();
        let w_base = {
            let mut v = slab_base.stand_view_mut(0, &mut meta_base, &mut st_base).unwrap();
            step_selection(&models, &ctl, &mut v, &w, &StepOverride::default(), &env, dt, ctx).unwrap()
        };
        let w_pert = {
            let mut v = slab_k.stand_view_mut(0, &mut meta_k, &mut st_k).unwrap();
            step_selection(&models, &ctl, &mut v, &w, &ov_k, &env, dt, ctx).unwrap()
        };

        let expected_mort = StepOverride::scale_mortality(MortalityProb(0.15), r(2, 1)).0;
        assert_eq!(w_base.mortality.0[0].to_bits(), 0.15_f64.to_bits());
        assert_eq!(w_pert.mortality.0[0].to_bits(), expected_mort.to_bits());

        // Each member observes strictly its own perturbation hook on the second step.
        assert_eq!(dg.seen.borrow()[1].accretion_shift, r(3, 2));
        assert_eq!(dg.seen.borrow()[1].mortality_scale, Ratio::ONE);
        assert!(dg.seen.borrow()[1].response_at.is_empty());

        assert_eq!(bm.seen.borrow()[1].mortality_scale, r(2, 1));
        assert_eq!(bm.seen.borrow()[1].accretion_shift, Ratio::ONE);
        assert!(bm.seen.borrow()[1].response_at.is_empty());

        for non_hook in [&ht, &sdi, &clim] {
            let seen = &non_hook.seen.borrow()[1];
            assert!(seen.is_default(), "axis {:?} saw unowned hook: {seen:?}", non_hook.axis);
        }
        let thin_seen = &thin.seen.borrow()[1];
        assert_eq!(thin_seen.mortality_scale, Ratio::ONE);
        assert_eq!(thin_seen.accretion_shift, Ratio::ONE);
        assert_eq!(thin_seen.response_at, vec![(TreatmentKind::Thin, r(3, 4))]);
    }

    #[test]
    fn flip_accretion_applied_once() {
        struct ClimOnly {
            m: f64,
            seen_a: RefCell<Vec<Ratio>>,
        }
        impl GrowthModel for ClimOnly {
            fn step(&self, _: &KernelCtl<'_>, _: &mut StandViewMut<'_>, _: &WorldDraw, _: &StepOverride, _: &EnvPeriod, _: Period) -> Result<StepWitness, StepRefusal> {
                unreachable!("climate uses climate_multiplier")
            }
            fn partial_cycle(&self) -> Option<PartialCycleLaw> {
                None
            }
            fn climate_multiplier(&self, _: &KernelCtl<'_>, _: &StandViewMut<'_>, _: &WorldDraw, ov: &StepOverride, _: &EnvPeriod, _: Period) -> Option<Result<f64, Refusal>> {
                self.seen_a.borrow_mut().push(ov.accretion_shift);
                Some(Ok(self.m))
            }
        }
        struct DgOnly(f64);
        impl GrowthModel for DgOnly {
            fn step(&self, _: &KernelCtl<'_>, _: &mut StandViewMut<'_>, _: &WorldDraw, _: &StepOverride, _: &EnvPeriod, _: Period) -> Result<StepWitness, StepRefusal> {
                unreachable!("DiameterGrowth uses step_with_dds")
            }
            fn partial_cycle(&self) -> Option<PartialCycleLaw> {
                None
            }
            fn step_with_dds(&self, _: &KernelCtl<'_>, _: &mut StandViewMut<'_>, _: &WorldDraw, ov: &StepOverride, _: &EnvPeriod, _: Period, dds: DdsChain) -> Result<StepWitness, StepRefusal> {
                let eff = dds.apply(DdsIn2(self.0), ov.accretion_shift).0;
                Ok(StepWitness {
                    opening: ProductVec([100.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                    accretion: ProductVec([eff, 0.0, 0.0, 0.0, 0.0, 0.0]),
                    mortality: ProductVec::ZERO,
                    removals: ProductVec::ZERO,
                    reclass_in: ProductVec::ZERO,
                    reclass_out: ProductVec::ZERO,
                    closing: ProductVec([100.0 + eff, 0.0, 0.0, 0.0, 0.0, 0.0]),
                })
            }
        }

        let base_dds = 12.37_f64;
        let m = 1.15_f64;
        let f = 0.93_f64;
        let a = r(3, 2);
        let clim = ClimOnly { m, seen_a: RefCell::new(Vec::new()) };
        let dg = DgOnly(base_dds);
        let mut models: BTreeMap<MemberId, &dyn GrowthModel> = BTreeMap::new();
        models.insert(mid("dg"), &dg);
        models.insert(mid("clim"), &clim);
        let w = WorldDraw {
            r: RealizationIdx(0),
            members: AxisSelection::new(vec![
                (FluxAxis::DiameterGrowth, mid("dg")),
                (FluxAxis::Climate, mid("clim")),
            ])
            .unwrap(),
            coherence: CoherenceMode::CoherentJoint,
            params: ParamVecRef(d32("p-acc")),
            biases: ObsBiasDraw::default(),
            spatial: None,
        };
        let ctl = test_ctl(&NeverCancel, 100);
        let ctx = SelectionContext {
            stationary_climate: None,
            spatial_residual: None,
            spatial_factor_override: Some(f),
        };
        let (mut slab1, mut meta1, mut st1, env, dt) = single_tree_slab();
        let ov_active = flip_override_for(FlipAxis::AccretionShift, a, &[]);
        let w1 = {
            let mut v = slab1.stand_view_mut(0, &mut meta1, &mut st1).unwrap();
            step_selection(&models, &ctl, &mut v, &w, &ov_active, &env, dt, ctx).unwrap()
        };
        assert_eq!(w1.accretion.0[0].to_bits(), (1.5_f64 * (m * (f * base_dds))).to_bits());
        assert_eq!(*clim.seen_a.borrow(), vec![Ratio::ONE]);

        // Neutralizing Climate sets m = 1.0 while keeping accretion_shift a active.
        let (mut slab2, mut meta2, mut st2, _, _) = single_tree_slab();
        let mut ov_neut = ov_active;
        ov_neut.neutralize = Some(FluxAxis::Climate);
        let w2 = {
            let mut v = slab2.stand_view_mut(0, &mut meta2, &mut st2).unwrap();
            step_selection(&models, &ctl, &mut v, &w, &ov_neut, &env, dt, ctx).unwrap()
        };
        assert_eq!(w2.accretion.0[0].to_bits(), (1.5_f64 * (1.0_f64 * (f * base_dds))).to_bits());
    }

    fn count_moved_hooks(ov: &StepOverride) -> usize {
        usize::from(ov.neutralize.is_some())
            + usize::from(!ov.response_at.is_empty())
            + usize::from(ov.mortality_scale != Ratio::ONE)
            + usize::from(ov.accretion_shift != Ratio::ONE)
    }

    #[test]
    fn flip_restep_through_contrast_arm() {
        let ax = FluxAxis::BackgroundMortality;
        let (spec, set) = make_roster("restep", 4, ax);
        let members = [
            make_member(ax, "m-fvs", FormLineage::FvsLift { variant: Variant("SN".into()) }),
            make_member(ax, "m-fia", FormLineage::FvsLift { variant: Variant("SN".into()) }),
        ];
        let stands = [sid("S-1")];
        let seen_a: RefCell<Vec<(RealizationIdx, StepOverride)>> = RefCell::new(Vec::new());
        let seen_b: RefCell<Vec<(RealizationIdx, StepOverride)>> = RefCell::new(Vec::new());
        let env_a = ProductEnvelopeRef(d32("ra"));
        let env_b = ProductEnvelopeRef(d32("rb"));
        let bands = vec![TreatmentKind::Thin, TreatmentKind::FertilizeNP];
        let arm_a = FnArm {
            id: RegimeId(d32("a")),
            treatments: vec![TreatmentKind::Thin],
            func: |s: &ArmStepContext<'_>| {
                seen_a.borrow_mut().push((s.draw.r, s.ov.clone()));
                Ok(ArmRun::new(vec![witness_closing(100.0, 100.0)], vec![true], vec![false], env_a))
            },
        };
        let arm_b = FnArm {
            id: RegimeId(d32("b")),
            treatments: bands.clone(),
            func: |s: &ArmStepContext<'_>| {
                seen_b.borrow_mut().push((s.draw.r, s.ov.clone()));
                let d_k = s.ov.mortality_scale.as_f64() - 0.452;
                let d_a = 1.7 - s.ov.accretion_shift.as_f64();
                let d_l = s.ov.response_lambda(TreatmentKind::Thin).map_or(0.5, Ratio::as_f64) - 0.25;
                let delta = if s.ov.mortality_scale != Ratio::ONE {
                    d_k
                } else if s.ov.accretion_shift != Ratio::ONE {
                    d_a
                } else if !s.ov.response_at.is_empty() {
                    d_l
                } else {
                    0.5
                };
                Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + delta)], vec![true], vec![false], env_b))
            },
        };
        let req = make_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
        let ctl = test_ctl(&NeverCancel, 5_000_000);
        let flips = contrast_flips(&ctl, &req).unwrap();
        assert_eq!(*seen_a.borrow(), *seen_b.borrow());
        let total_paired_evals = seen_a.borrow().len() / 4;
        assert!(total_paired_evals <= 147, "paired evals={total_paired_evals}");
        for (_, ov) in seen_a.borrow().iter() {
            assert!(count_moved_hooks(ov) <= 1, "multiple hooks moved: {ov:?}");
        }

        // regime_contrast wires the exact same 3 flips on Indeterminate contrasts (single form lineage).
        let rc = regime_contrast(&ctl, &req).unwrap();
        assert!(!rc.certified);
        assert_eq!(rc.flip_margin, flips);
        assert_eq!(flips[0].axis, FlipAxis::MortalityScale);
        assert_eq!(flips[1].axis, FlipAxis::ResponseEdge);
        assert_eq!(flips[2].axis, FlipAxis::AccretionShift);
        assert!((exact_qty_to_f64(flips[0].margin) - (-0.548)).abs() <= 1.0e-12);
        assert!((exact_qty_to_f64(flips[1].margin) - (-0.25)).abs() <= 1.0e-12);
        assert!((exact_qty_to_f64(flips[2].margin) - 0.7).abs() <= 1.0e-12);
    }

    #[test]
    fn flip_margin_scale14_toward_zero() {
        let third = r(1, 3);
        let (exp_diff, _) = exact_rational_bisect_margin(FlipAxis::MortalityScale, third);
        let (flip, rec) = bisect_flip_axis(FlipAxis::MortalityScale, |k| {
            Ok(if k > third { 1.0 } else { -1.0 })
        })
        .unwrap();
        let abs_exact_scaled = u128::from(exp_diff.num().unsigned_abs()) * FLIP_SCALE_FACTOR;
        let den = u128::from(exp_diff.den());
        let stored_abs = flip.margin.mantissa.unsigned_abs();
        assert_eq!(flip.margin.scale, 14);
        assert_eq!(flip.margin.unit, UNIT_DIMENSIONLESS);
        assert!(flip.margin.mantissa < 0);
        // Truncated strictly toward zero: stored_abs <= exact < stored_abs + 1 in 10^-14 ulps.
        assert!(stored_abs * den <= abs_exact_scaled);
        assert!((stored_abs + 1) * den > abs_exact_scaled);
        assert_eq!(rec.site.as_str(), "growth.contrast.flip");
        assert_eq!(rec.rule, RoundingRule::TowardZero);
        assert_eq!(rec.scale, 14);
        assert_eq!(rec.input, RoundingInput::Fraction(WideFrac::from_ratio(exp_diff).to_bytes()));

        // Direct positive and negative non-decimal TowardZero checks.
        let (q_pos, _) = quantize_flip_margin(r(2, 3)).unwrap();
        let (q_neg, _) = quantize_flip_margin(r(-2, 3)).unwrap();
        assert_eq!(q_pos, ExactQty::new(66_666_666_666_666, 14, UNIT_DIMENSIONLESS));
        assert_eq!(q_neg, ExactQty::new(-66_666_666_666_666, 14, UNIT_DIMENSIONLESS));
    }

    #[test]
    fn flip_ceiling_exact_scale14() {
        let src = flip_grid_source();
        let (k_lo, _) = bisect_flip_axis(FlipAxis::MortalityScale, |k| Ok(k.as_f64() - 0.452)).unwrap();
        let (k_hi, _) = bisect_flip_axis(FlipAxis::MortalityScale, |k| Ok(k.as_f64() - 4.0)).unwrap();
        let (a_lo, _) = bisect_flip_axis(FlipAxis::AccretionShift, |a| Ok(a.as_f64() - 0.6)).unwrap();
        let (a_hi, _) = bisect_flip_axis(FlipAxis::AccretionShift, |a| Ok(a.as_f64() - 1.7)).unwrap();
        let (l_lo, _) = bisect_flip_axis(FlipAxis::ResponseEdge, |l| Ok(l.as_f64() - 0.2)).unwrap();
        let (l_hi, _) = bisect_flip_axis(FlipAxis::ResponseEdge, |l| Ok(l.as_f64() - 0.8)).unwrap();
        for (flip, expected_mantissa) in [
            (&k_lo, 90_000_000_000_000_i128),  // 9/10
            (&k_hi, 900_000_000_000_000_i128), // 9
            (&a_lo, 50_000_000_000_000_i128),  // 1/2
            (&a_hi, 100_000_000_000_000_i128), // 1
            (&l_lo, 50_000_000_000_000_i128),  // 1/2
            (&l_hi, 50_000_000_000_000_i128),  // 1/2
        ] {
            let ceil = expected_bounded_ceiling(flip);
            assert_eq!(ceil, ExactQty::new(expected_mantissa, 14, UNIT_DIMENSIONLESS));
            assert!(matches!(&flip.bound, FlipBound::Bounded { source, .. } if *source == src));
        }
        assert_eq!(exact_flip_ceiling(r(1, 3), Ratio::ZERO).unwrap_err().code(), REF_218);
    }

    #[test]
    fn flip_one_hook_moved_others_default() {
        let bands = [TreatmentKind::Thin, TreatmentKind::Thin, TreatmentKind::FertilizeNP];
        for axis in FlipAxis::ALL {
            for pt in flip_grid(axis) {
                let ov = flip_override_for(axis, pt, &bands);
                assert!(ov.neutralize.is_none());
                match axis {
                    FlipAxis::MortalityScale => {
                        assert_eq!(ov.mortality_scale, pt);
                        assert_eq!(ov.accretion_shift, Ratio::ONE);
                        assert!(ov.response_at.is_empty());
                    }
                    FlipAxis::AccretionShift => {
                        assert_eq!(ov.accretion_shift, pt);
                        assert_eq!(ov.mortality_scale, Ratio::ONE);
                        assert!(ov.response_at.is_empty());
                    }
                    FlipAxis::ResponseEdge => {
                        assert_eq!(ov.mortality_scale, Ratio::ONE);
                        assert_eq!(ov.accretion_shift, Ratio::ONE);
                        assert_eq!(ov.response_at.len(), 2);
                        assert!(ov.response_at.iter().all(|&(_, v)| v == pt));
                    }
                }
            }
        }
    }

    #[test]
    fn flip_grid_shapes() {
        for axis in FlipAxis::ALL {
            let g = flip_grid(axis);
            assert_eq!(g.len(), 9);
            assert!(g.windows(2).all(|w| w[0] < w[1]));
            assert_eq!(g[4], flip_default(axis));
        }
        for axis in [FlipAxis::MortalityScale, FlipAxis::AccretionShift] {
            let g = flip_grid(axis);
            for i in 0..9 {
                let prod = g[i].checked_mul(g[8 - i]).unwrap();
                assert_eq!(prod, Ratio::ONE, "{axis:?} index {i} not reciprocal");
            }
        }
        let lg = flip_grid(FlipAxis::ResponseEdge);
        for (i, &pt) in lg.iter().enumerate() {
            assert_eq!(pt, r(i as i64, 8));
        }
    }

    #[test]
    fn flip_lambda_tie_takes_lower_edge() {
        let (flip, _) = bisect_flip_axis(FlipAxis::ResponseEdge, |_| Ok(1.0)).unwrap();
        assert_eq!(flip.margin, ExactQty::new(-50_000_000_000_000, 14, UNIT_DIMENSIONLESS));
        assert_eq!(expected_bounded_ceiling(&flip), ExactQty::new(50_000_000_000_000, 14, UNIT_DIMENSIONLESS));

        // Symmetric sign-change tie across [3/8, 1/2] and [1/2, 5/8] keeps the lower bracket first.
        let (sym, _) = bisect_flip_axis(FlipAxis::ResponseEdge, |l| {
            let d = (l.as_f64() - 0.5).abs();
            Ok(0.05 - d)
        })
        .unwrap();
        assert!(sym.margin.mantissa < 0);
        assert!((exact_qty_to_f64(sym.margin) - (-0.05)).abs() <= 1.0e-12);
    }

    #[test]
    fn flip_negation_metamorphic() {
        let key = rand::seed_root("bd885/neg-meta", 7).1;
        for case in 0..64_u64 {
            let w = rand::draw(&key, case);
            let axis = FlipAxis::ALL[(w[0] as usize) % 3];
            let g = flip_grid(axis);
            let lo = g[0].as_f64();
            let hi = g[8].as_f64();
            // Odd denominator 997 keeps every root strictly off dyadic grid/bisection midpoints.
            let frac = f64::from(w[1] % 996 + 1) / 997.0;
            let root = if case.is_multiple_of(8) {
                hi + 5.0
            } else {
                lo + frac * (hi - lo)
            };
            let pos = bisect_flip_axis(axis, |x| Ok(x.as_f64() - root)).unwrap().0;
            let neg = bisect_flip_axis(axis, |x| Ok(-(x.as_f64() - root))).unwrap().0;
            assert_eq!(pos, neg, "case {case} axis {axis:?} root {root}");
        }
    }

    #[test]
    fn flip_refusals_703_708_700_242_evaluated_cubic_and_canonical_roundtrip() {
        struct FlagCancel(AtomicBool);
        impl CancelProbe for FlagCancel {
            fn requested(&self) -> bool {
                self.0.load(Ordering::Relaxed)
            }
        }
        struct DummyEval;
        impl ContrastEvaluator<f64> for DummyEval {
            fn id(&self) -> EvaluatorId {
                EvaluatorId(d32("ev"))
            }
            fn eval(&self, _: RealizationIdx, _: &[StepWitness], _: &ProductEnvelopeRef) -> f64 {
                0.0
            }
            fn sub(&self, b: &f64, a: &f64) -> Result<f64, Refusal> {
                Ok(b - a)
            }
            fn add(&self, a: &f64, b: &f64) -> Result<f64, Refusal> {
                Ok(a + b)
            }
            fn signum(&self, v: &f64) -> i8 {
                if *v > 0.0 { 1 } else if *v < 0.0 { -1 } else { 0 }
            }
            fn digest(&self, v: &f64) -> Digest32 {
                Digest32::derive("test/ev", &v.to_bits().to_le_bytes())
            }
        }

        let ax = FluxAxis::BackgroundMortality;
        let (spec, set) = make_roster("refs", 2, ax);
        let members = [
            make_member(ax, "m-fvs", FormLineage::FvsLift { variant: Variant("SN".into()) }),
            make_member(ax, "m-fia", FormLineage::FvsLift { variant: Variant("SN".into()) }),
        ];
        let stands = [sid("S-1")];
        let env = ProductEnvelopeRef(d32("e"));
        let arm_a = FnArm {
            id: RegimeId(d32("a")),
            treatments: Vec::new(),
            func: move |_: &ArmStepContext<'_>| Ok(ArmRun::new(vec![witness_closing(100.0, 100.0)], vec![true], vec![false], env)),
        };
        let arm_b = FnArm {
            id: RegimeId(d32("b")),
            treatments: Vec::new(),
            func: move |s: &ArmStepContext<'_>| {
                let d = s.ov.mortality_scale.as_f64() - 0.452;
                Ok(ArmRun::new(vec![witness_closing(100.0, 100.0 + d)], vec![true], vec![false], env))
            },
        };
        let ctl = test_ctl(&NeverCancel, 1_000_000);

        let mut r708 = make_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
        r708.mechanism_axes = Some(vec![ax]);
        assert_eq!(contrast_flips(&ctl, &r708).unwrap_err().code(), REF_708);

        let mut r703 = make_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
        r703.set = RealizationSetId(d32("wrong"));
        assert_eq!(contrast_flips(&ctl, &r703).unwrap_err().code(), REF_703);

        let arm_oob = FnArm {
            id: RegimeId(d32("oob")),
            treatments: Vec::new(),
            func: move |s: &ArmStepContext<'_>| {
                let ok = s.ov.is_default();
                Ok(ArmRun::new(vec![witness_closing(100.0, 101.0)], vec![ok], vec![false], env))
            },
        };
        let r700 = make_req::<()>(&arm_a, &arm_oob, spec, &set, &members, &stands);
        assert_eq!(contrast_flips(&ctl, &r700).unwrap_err().code(), REF_700);

        let cancel = FlagCancel(AtomicBool::new(true));
        let r_base = make_req::<()>(&arm_a, &arm_b, spec, &set, &members, &stands);
        assert_eq!(contrast_flips(&test_ctl(&cancel, 1_000_000), &r_base).unwrap_err().code(), REF_242);
        assert_eq!(contrast_flips(&test_ctl(&NeverCancel, 1), &r_base).unwrap_err().code(), REF_242);

        // Evaluated currency computes physical flips in Cubic (INV-GROW-10).
        let ev = DummyEval;
        let mut r_ev = make_req::<f64>(&arm_a, &arm_b, spec, &set, &members, &stands);
        r_ev.currency = ContrastCurrency::Evaluated { evaluator: ev.id() };
        r_ev.evaluator = Some(&ev);
        let ev_flips = contrast_flips(&ctl, &r_ev).unwrap();
        let phys_flips = contrast_flips(&ctl, &r_base).unwrap();
        assert_eq!(ev_flips, phys_flips);

        // Canonical P-8 round-trip of RegimeContrast with populated flip_margin.
        let rc = regime_contrast(&ctl, &r_base).unwrap();
        assert_eq!(rc.flip_margin.len(), 3);
        let bytes = rc.to_p8_bytes().unwrap();
        let val = decode(&bytes).unwrap();
        assert_eq!(encode(&val).unwrap(), bytes);
        for f in &rc.flip_margin {
            assert_eq!(ContrastFlip::from_value(&f.to_value()).unwrap(), *f);
        }
        let _: RegimeContrast = rc;
    }
}
