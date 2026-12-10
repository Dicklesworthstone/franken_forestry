//! §14.8 `GATE-GROW-SBC-01` simulation-based calibration (SBC) of stand assimilation and M20
//! deliberate-mismatch exposure harness (`BD-162`, `ADR-GROW-05`, `INV-GROW-1`, `INV-GROW-7`,
//! `INV-GYM-8`, `B3D-WP-05a-61..64`, `-68`, `-70..72`, `-108`, `-114`).
//!
//! Pure K1 (`INV-CX-1`): zero filesystem/network/env/thread I/O, `BitwisePortable` arithmetic
//! via `fforest_core::lift::det`, and all public numeric inputs wrapped in typed domain structs
//! (`INV-UNIT-1`). Never defines a second observation simulator: every forward draw and likelihood
//! evaluation delegates to `BD-161`'s single [`CruiseOperator`] and [`apply_observed_treatment`].

use super::assimilate::{ParticleLogLiks, R8UpdateConfig, reweight_resample_r8};
use super::belief::{BeliefScope, BeliefSpec, EvidenceCut};
use super::draws::standard_normal;
use super::measurements::{
    CruiseTally, MeasurementRow, Measurements, ObsLawSpec, ObservationStressKind,
    parse_decimal_exact,
};
use super::obs::{
    CruiserBias, CruiseOperator, DbhSdIn, K_BA_FT2_PER_IN2, LogSd, ObservationOperator,
    RelativeTolerance, apply_observed_treatment,
};
use crate::cards::{
    ClimateClassSet, GrowthValidity, InteractionRule, RegimeClassSet, ReleaseSupport, ResponseCard,
    ResponseForm, ResponseTarget, TreatmentKind,
};
use crate::families::{AxisSelection, CoherenceMode, WorldDraw};
use crate::state::{
    Design, ListKey, ObsBiasDraw, PackedDefect, PackedOrigin, RecordStage, SeedRoot, StagedRecord,
    TreatmentHistory, TreeListKey, TreeOrigin, WorldTreeSlab, rec_id_for_index,
};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{PackedDamage, SpeciesCode};
use fforest_core::ids::{
    Digest32, GrowthFamilyId, LandbaseId, MemberId, ObsModelRef, ParamVecRef, PriorSetRef,
    RealizationIdx, RealizationSpaceId, SourceRef, StandId, SupportRef,
};
use fforest_core::lift::det;
use fforest_core::rand::{self, DrawIdentity, DrawLink, PhiloxKey, draw_u64};
use fforest_core::refusal::{REF_218, REF_714, Refusal, RefusalCode};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, Interval, MeasUnit};
use std::collections::BTreeSet;

/// Base `SeedRoot` domain string for `GATE-GROW-SBC-01` (`B3D-WP-05a-70`).
pub const SBC_DOMAIN: &str = "GATE-GROW-SBC-01/v1";
/// Default `BitwisePortable` kernel word (`toy-bitwise-kernel` in `registries/kernels.toml`).
pub const SBC_KERNEL_WORD: u32 = 1001;
/// Pinned §14.8 planted-stand count for matched-law SBC (`BD-162`).
pub const SBC_STANDS: usize = 1000;
/// Single-stand study world-draw count (`W = 64`, `B3D-WP-05a-71`).
pub const SBC_W_WORLD: u16 = 64;
/// Single-stand study per-world particle count (`R_s = 8`, `64 × 8 = 512` particles).
pub const SBC_R_STAND: u8 = 8;
/// Total weighted particles per stand (`64 × 8 = 512`).
pub const SBC_PARTICLES: usize = (SBC_W_WORLD as usize) * (SBC_R_STAND as usize);
/// Systematic-resampled posterior draw count per stand (`L = 64`, giving `65` rank values `0..=64`).
pub const SBC_DRAWS: usize = 64;
/// Number of rank bins (`13` bins of `5` ranks each: `bin = rank / 5`).
pub const SBC_BINS: usize = 13;
/// Degrees of freedom for Pearson's χ² uniformity test (`13 - 1 = 12`).
pub const SBC_DF: usize = 12;
/// Per-quantity Bonferroni α numerator/denominator (`α = 0.01 / 10 = 1/1000`).
pub const SBC_ALPHA_NUM: u64 = 1;
pub const SBC_ALPHA_DEN: u64 = 1000;
/// Exact `χ²₁₂` upper-tail critical value at `p = 1/1000` (`32.9094904...`, `B3D-WP-05a-71`).
pub const SBC_CHI2_DF12_CRIT: f64 = 32.909_490_407_354_55;

/// M-FVS-SN `GrowthValidity` box bounds for planted loblolly (`B3D-WP-05a-70`).
pub const SBC_AGE_MIN_Y: f64 = 5.0;
pub const SBC_AGE_MAX_Y: f64 = 25.0;
pub const SBC_TPA_MIN: f64 = 300.0;
pub const SBC_TPA_MAX: f64 = 700.0;
pub const SBC_SI_MIN_FT: f64 = 55.0;
pub const SBC_SI_MAX_FT: f64 = 85.0;
/// Pinned BAF-10 prism × 10-point cruise observation design (`B3D-WP-05a-70`).
pub const SBC_PRISM_BAF: f32 = 10.0;
pub const SBC_CRUISE_POINTS: u16 = 10;

const TWO_POW_53_F64: f64 = 9_007_199_254_740_992.0;
const LOBLOLLY_SPECIES: SpeciesCode = SpeciesCode(131);
const GREEN_TONS_PER_FT3: f64 = 0.032;
const CYLINDRICAL_FORM_FACTOR: f64 = 0.40;
const PRIOR_BETA_D_SD: f64 = 0.002;
const PRIOR_BETA_MC_SD: f64 = 0.03;
const PRIOR_TPA_LOG_SD: f64 = 0.18;
const MAX_BOX_REDRAWS: u64 = 256;

const REF_620: RefusalCode = RefusalCode(620);

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_620(locator: &str) -> Refusal {
    Refusal::at(REF_620, locator).expect("registered REF_620")
}

fn ref_714(locator: &str) -> Refusal {
    Refusal::at(REF_714, locator).expect("registered REF_714")
}

/// Typed `χ²` statistic value (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chi2Stat(pub f64);

/// Typed tail probability target (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TailAlpha(pub f64);

/// Typed uniform draw in `[0, 1)` (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitUniform(pub f64);

/// Typed scalar quantity sample for rank computation (`INV-UNIT-1`).
#[derive(Clone, Debug, PartialEq)]
pub struct RankSample {
    pub truth: f64,
    pub draws: Vec<f64>,
}

/// Typed normalized particle weights for systematic resampling (`INV-UNIT-1`).
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleWeights(pub Vec<f64>);

/// The 10 named SBC calibration quantities (`B3D-WP-05a-70`) plus the paired-arm effect quantity
/// added by the zero-effect `TreatmentDependent` mismatch fixture (`B3D-WP-05a-72`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SbcQuantity {
    Tpa,
    BaFt2Ac,
    QmdIn,
    TopHeightFt,
    MerchFt3Ac,
    GreenTonsAc,
    Sdi,
    TpaGe6In,
    BetaD,
    BetaMc,
    TreatedMinusControlEffect,
}

impl SbcQuantity {
    /// The 10 base SBC quantities evaluated on every stand (`B3D-WP-05a-70`).
    pub const BASE_TEN: [Self; 10] = [
        Self::Tpa,
        Self::BaFt2Ac,
        Self::QmdIn,
        Self::TopHeightFt,
        Self::MerchFt3Ac,
        Self::GreenTonsAc,
        Self::Sdi,
        Self::TpaGe6In,
        Self::BetaD,
        Self::BetaMc,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tpa => "tpa",
            Self::BaFt2Ac => "ba_ft2_ac",
            Self::QmdIn => "qmd_in",
            Self::TopHeightFt => "top_height_ft",
            Self::MerchFt3Ac => "merch_ft3_ac",
            Self::GreenTonsAc => "green_tons_ac",
            Self::Sdi => "sdi",
            Self::TpaGe6In => "tpa_ge_6in",
            Self::BetaD => "beta_d",
            Self::BetaMc => "beta_mc",
            Self::TreatedMinusControlEffect => "treated_minus_control_effect",
        }
    }
}

/// Exact std-only `χ²₁₂` survival function `P(X >= x) = exp(-x/2) * sum_{i=0..6} (x/2)^i / i!`
/// evaluated through `lift::det::exp` (`B3D-WP-05a-71`).
#[allow(clippy::result_large_err)]
pub fn chi2_df12_survival(stat: Chi2Stat) -> Result<f64, Refusal> {
    let x = stat.0;
    if !x.is_finite() || x < 0.0 {
        return Err(ref_218("growth.sbc.chi2.invalid_stat"));
    }
    let half = 0.5 * x;
    let mut term = 1.0_f64;
    let mut sum = 1.0_f64;
    for i in 1..6u32 {
        term *= half / f64::from(i);
        sum += term;
    }
    let p = det::exp(-half) * sum;
    Ok(p.clamp(0.0, 1.0))
}

/// Compute the `χ²₁₂` upper-tail critical value for `alpha` via deterministic bisection over
/// [`chi2_df12_survival`] (`B3D-WP-05a-71`: `alpha = 1/1000 -> 32.90949...`).
#[allow(clippy::result_large_err)]
pub fn chi2_df12_critical(alpha: TailAlpha) -> Result<f64, Refusal> {
    if !alpha.0.is_finite() || alpha.0 <= 0.0 || alpha.0 >= 1.0 {
        return Err(ref_218("growth.sbc.chi2.invalid_alpha"));
    }
    let mut lo = 0.0_f64;
    let mut hi = 256.0_f64;
    while chi2_df12_survival(Chi2Stat(hi))? > alpha.0 {
        hi *= 2.0;
        if !hi.is_finite() {
            return Err(ref_218("growth.sbc.chi2.bisect_overflow"));
        }
    }
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if chi2_df12_survival(Chi2Stat(mid))? > alpha.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(0.5 * (lo + hi))
}

/// Derive the `SeedRoot` domain string: `"GATE-GROW-SBC-01/v1"` for the matched half, or
/// `"GATE-GROW-SBC-01/v1/<fixture>"` for a mismatch fixture (`B3D-WP-05a-70`).
pub fn sbc_seed_domain(fixture: Option<&str>) -> String {
    match fixture {
        None | Some("") => SBC_DOMAIN.to_owned(),
        Some(name) => format!("{SBC_DOMAIN}/{name}"),
    }
}

/// Derived 32-byte `SeedRoot` digest for the matched half or a named mismatch fixture.
pub fn sbc_seed_root(fixture: Option<&str>) -> Digest32 {
    let domain = sbc_seed_domain(fixture);
    rand::seed_root(&domain, SBC_KERNEL_WORD).0
}

fn sbc_stream_key(space: RealizationSpaceId, stand_idx: u32, member: &str) -> PhiloxKey {
    let id = DrawIdentity {
        space,
        r: RealizationIdx(stand_idx),
        family: "sbc".to_owned(),
        member: member.to_owned(),
        entity: String::new(),
        link: DrawLink::None,
    };
    PhiloxKey::derive(&id, SBC_KERNEL_WORD).expect("short sbc stream name")
}

#[inline]
fn draw_unit(key: &PhiloxKey, idx: u64) -> f64 {
    let bits = draw_u64(key, idx) >> 11;
    ((bits as f64) + 0.5) / TWO_POW_53_F64
}

/// Randomized tie-breaking SBC rank:
/// `rank = #{d < t} + floor(v * (#{d == t} + 1))` (`B3D-WP-05a-71`), yielding `0..=draws.len()`.
#[allow(clippy::result_large_err)]
pub fn randomized_rank(sample: &RankSample, tie_u: UnitUniform) -> Result<usize, Refusal> {
    if !sample.truth.is_finite()
        || !sample.draws.iter().all(|d| d.is_finite())
        || !tie_u.0.is_finite()
        || tie_u.0 < 0.0
        || tie_u.0 >= 1.0
    {
        return Err(ref_218("growth.sbc.rank.invalid_input"));
    }
    let mut less = 0usize;
    let mut equal = 0usize;
    for &d in &sample.draws {
        if d < sample.truth {
            less += 1;
        } else if d == sample.truth {
            equal += 1;
        }
    }
    let tie_offset = ((tie_u.0 * ((equal + 1) as f64)).floor() as usize).min(equal);
    Ok(less + tie_offset)
}

/// Map a rank in `0..=64` onto one of `13` equal bins of width `5` (`bin = rank / 5`, `B3D-WP-05a-71`).
#[allow(clippy::result_large_err)]
pub fn rank_bin(rank: usize) -> Result<usize, Refusal> {
    if rank > SBC_DRAWS {
        return Err(ref_218("growth.sbc.rank.out_of_range"));
    }
    Ok(rank / 5)
}

/// Systematic resample `out_len` indices from normalized `weights` using single offset `u ∈ [0, 1)`
/// from keyed Philox stream `/sbc-resample` (`B3D-WP-05a-71`).
#[allow(clippy::result_large_err)]
pub fn systematic_resample_indices(
    weights: &ParticleWeights,
    out_len: usize,
    u: UnitUniform,
) -> Result<Vec<usize>, Refusal> {
    if weights.0.is_empty() || out_len == 0 || !u.0.is_finite() || u.0 < 0.0 || u.0 >= 1.0 {
        return Err(ref_218("growth.sbc.resample.invalid_input"));
    }
    let mut sum = 0.0_f64;
    for &w in &weights.0 {
        if !w.is_finite() || w < 0.0 {
            return Err(ref_218("growth.sbc.resample.invalid_weight"));
        }
        sum += w;
    }
    if !sum.is_finite() || sum <= 0.0 {
        return Err(ref_218("growth.sbc.resample.degenerate_weights"));
    }
    let inv_sum = 1.0 / sum;
    let mut out = Vec::with_capacity(out_len);
    let mut cdf = weights.0[0] * inv_sum;
    let mut idx = 0usize;
    let n_f = out_len as f64;
    for i in 0..out_len {
        let target = (u.0 + (i as f64)) / n_f;
        while target > cdf && idx + 1 < weights.0.len() {
            idx += 1;
            cdf += weights.0[idx] * inv_sum;
        }
        out.push(idx);
    }
    Ok(out)
}

/// Pearson `χ²₁₂` uniformity summary over `13` rank bins (`B3D-WP-05a-71`).
#[derive(Clone, Debug, PartialEq)]
pub struct QuantityCalibration {
    pub quantity: SbcQuantity,
    pub bin_counts: [u64; SBC_BINS],
    pub total: u64,
    pub expected_per_bin: f64,
    pub chi2: f64,
    pub p_value: f64,
    pub rejected: bool,
}

/// Evaluate Pearson `χ²₁₂` against uniform `total / 13` per bin (`rejected = chi2 > 32.90949...`).
#[allow(clippy::result_large_err)]
pub fn evaluate_bin_counts(
    quantity: SbcQuantity,
    bin_counts: [u64; SBC_BINS],
) -> Result<QuantityCalibration, Refusal> {
    let total: u64 = bin_counts.iter().sum();
    if total == 0 {
        return Err(ref_218("growth.sbc.chi2.empty_counts"));
    }
    let expected = (total as f64) / (SBC_BINS as f64);
    let mut chi2 = 0.0_f64;
    for &c in &bin_counts {
        let diff = (c as f64) - expected;
        chi2 += (diff * diff) / expected;
    }
    let p_value = chi2_df12_survival(Chi2Stat(chi2))?;
    Ok(QuantityCalibration {
        quantity,
        bin_counts,
        total,
        expected_per_bin: expected,
        chi2,
        p_value,
        rejected: chi2 > SBC_CHI2_DF12_CRIT,
    })
}

impl QuantityCalibration {
    fn to_p8_value(&self) -> Value {
        let bins = Value::Array(self.bin_counts.iter().map(|&c| c.to_value()).collect());
        obj([
            ("bin_counts", bins),
            ("chi2", self.chi2.to_value()),
            ("expected_per_bin", self.expected_per_bin.to_value()),
            ("p_value", self.p_value.to_value()),
            ("quantity", Value::str(self.quantity.as_str())),
            ("rejected", self.rejected.to_value()),
            ("total", self.total.to_value()),
        ])
    }
}

/// One planted loblolly stand's frozen fixture specification inside the M-FVS-SN box (`B3D-WP-05a-70`).
#[derive(Clone, Debug, PartialEq)]
pub struct PlantedStandFixture {
    pub index: u32,
    pub stand_id: StandId,
    pub age_y: f64,
    pub tpa_center: f64,
    pub si_ft: f64,
    pub dbh_mean_in: f64,
    pub ht_mean_ft: f64,
    pub dbh_prior_sd_in: f64,
    pub ht_prior_log_sd: f64,
    pub tpa_prior_log_sd: f64,
    pub member_id: MemberId,
    pub stand_seed_root: Digest32,
}

impl PlantedStandFixture {
    pub fn in_validity_box(&self) -> bool {
        self.age_y >= SBC_AGE_MIN_Y
            && self.age_y <= SBC_AGE_MAX_Y
            && self.tpa_center >= SBC_TPA_MIN
            && self.tpa_center <= SBC_TPA_MAX
            && self.si_ft >= SBC_SI_MIN_FT
            && self.si_ft <= SBC_SI_MAX_FT
    }

    fn to_p8_value(&self) -> Value {
        obj([
            ("age_y", self.age_y.to_value()),
            ("dbh_mean_in", self.dbh_mean_in.to_value()),
            ("dbh_prior_sd_in", self.dbh_prior_sd_in.to_value()),
            ("ht_mean_ft", self.ht_mean_ft.to_value()),
            ("ht_prior_log_sd", self.ht_prior_log_sd.to_value()),
            ("index", self.index.to_value()),
            ("member_id", Value::str(self.member_id.as_str())),
            ("si_ft", self.si_ft.to_value()),
            ("stand_id", Value::str(self.stand_id.as_str())),
            ("stand_seed_root", self.stand_seed_root.to_value()),
            ("tpa_center", self.tpa_center.to_value()),
            ("tpa_prior_log_sd", self.tpa_prior_log_sd.to_value()),
        ])
    }
}

/// Complete frozen SBC fixture specification hashed as P-8 JSON (`B3D-WP-05a-70`).
#[derive(Clone, Debug, PartialEq)]
pub struct SbcFixture {
    pub domain: String,
    pub seed_root: Digest32,
    pub stands: Vec<PlantedStandFixture>,
    pub fixture_digest: Digest32,
}

/// Linear proposal `lo + span * u` over `u ∈ [0, 1)` for box-rejection sampling (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearProposal {
    pub lo: f64,
    pub span: f64,
}

/// Draw a scalar inside `[lo, hi]` from a candidate stream, redrawing from subsequent slots when a
/// proposal falls outside the box (`B3D-WP-05a-70`).
#[allow(clippy::result_large_err)]
pub fn redraw_in_box(
    key: &PhiloxKey,
    base_slot: u64,
    bounds: Interval,
    proposal: LinearProposal,
) -> Result<(f64, u64), Refusal> {
    let lo = *bounds.lo();
    let hi = *bounds.hi();
    for attempt in 0..MAX_BOX_REDRAWS {
        let u = draw_unit(key, base_slot + attempt);
        let candidate = proposal.lo + proposal.span * u;
        if candidate.is_finite() && candidate >= lo && candidate <= hi {
            return Ok((candidate, attempt));
        }
    }
    Err(ref_218("growth.sbc.box_redraw_exhausted"))
}

/// Generate one deterministic planted loblolly stand fixture at `stand_idx` (1-based `1..=n`)
/// inside the M-FVS-SN box (`age U[5,25]`, `TPA U[300,700]`, `SI U[55,85]`).
pub fn generate_planted_stand(domain: &str, stand_idx: u32) -> PlantedStandFixture {
    let (root, _) = rand::seed_root(domain, SBC_KERNEL_WORD);
    let space = RealizationSpaceId(root);
    let key = sbc_stream_key(space, stand_idx, "stand-box");

    // Draw slightly wider than the box and redraw out-of-box proposals from the same stream so
    // rejection-redrawn box enforcement is exercised directly on the production generator path.
    let age_bounds = Interval::new(SBC_AGE_MIN_Y, SBC_AGE_MAX_Y).expect("valid age box");
    let tpa_bounds = Interval::new(SBC_TPA_MIN, SBC_TPA_MAX).expect("valid tpa box");
    let si_bounds = Interval::new(SBC_SI_MIN_FT, SBC_SI_MAX_FT).expect("valid si box");

    let (age_y, _) = redraw_in_box(
        &key,
        0,
        age_bounds,
        LinearProposal {
            lo: 3.0,
            span: 24.0,
        },
    )
    .expect("age in box");
    let (tpa_center, _) = redraw_in_box(
        &key,
        512,
        tpa_bounds,
        LinearProposal {
            lo: 260.0,
            span: 480.0,
        },
    )
    .expect("tpa in box");
    let (si_ft, _) = redraw_in_box(
        &key,
        1024,
        si_bounds,
        LinearProposal {
            lo: 50.0,
            span: 40.0,
        },
    )
    .expect("si in box");

    let member_idx = (draw_u64(&key, 1536) % 2) as usize;
    let member_name = if member_idx == 0 {
        "m-fvs-sn-loblolly-a"
    } else {
        "m-fvs-sn-loblolly-b"
    };
    let member_id = MemberId::new(member_name).expect("valid member id");

    // Planted loblolly allometric mean at (age_y, tpa_center, si_ft):
    // DBH spans ~[3.4, 11.8] in across age 5..25 so young stands straddle the 6 in threshold.
    let ht_mean_ft = si_ft * det::exp(0.75 * det::ln(age_y / 25.0));
    let dbh_mean_in =
        (2.0 + 0.36 * age_y + 0.035 * (si_ft - 55.0) - 0.0022 * (tpa_center - 300.0)).max(2.5);

    // Pre-cruise stand prior SD calibrated to the stand's declared box coordinates so a 10-point
    // BAF-10 cruise yields substantial Bayesian variance shrinkage while keeping 512-particle
    // importance sampling ESS well above 64 draws.
    let ba_mean = K_BA_FT2_PER_IN2 * dbh_mean_in * dbh_mean_in * tpa_center;
    let expected_trees = (f64::from(SBC_CRUISE_POINTS) * ba_mean / f64::from(SBC_PRISM_BAF)).max(10.0);
    let sqrt_n = det::sqrt(expected_trees);
    let dbh_prior_sd_in = 1.2 * (0.15 / sqrt_n);
    let ht_prior_log_sd = 1.2 * (0.06 / sqrt_n);

    let stand_tag = format!("{domain}/stand-{stand_idx:04}");
    let stand_seed_root = rand::seed_root(&stand_tag, SBC_KERNEL_WORD).0;
    let stand_id = StandId::new(format!("SBC-S{stand_idx:04}")).expect("valid stand id");

    PlantedStandFixture {
        index: stand_idx,
        stand_id,
        age_y,
        tpa_center,
        si_ft,
        dbh_mean_in,
        ht_mean_ft,
        dbh_prior_sd_in,
        ht_prior_log_sd,
        tpa_prior_log_sd: PRIOR_TPA_LOG_SD,
        member_id,
        stand_seed_root,
    }
}

/// Freeze an `n_stands` planted-loblolly SBC fixture under `domain` and compute its canonical P-8
/// digest (`B3D-WP-05a-70`).
#[allow(clippy::result_large_err)]
pub fn freeze_fixture(fixture_name: Option<&str>, n_stands: usize) -> Result<SbcFixture, Refusal> {
    if n_stands == 0 {
        return Err(ref_218("growth.sbc.fixture.zero_stands"));
    }
    let domain = sbc_seed_domain(fixture_name);
    let seed_root = sbc_seed_root(fixture_name);
    let stands: Vec<PlantedStandFixture> = (1..=(n_stands as u32))
        .map(|i| generate_planted_stand(&domain, i))
        .collect();
    freeze_fixture_from_stands(domain, seed_root, stands)
}

/// Canonicalize and hash a caller-assembled vector of stands (sorts by `index` so any chunk
/// schedule produces the exact bitwise-equal `fixture_digest`).
#[allow(clippy::result_large_err)]
pub fn freeze_fixture_from_stands(
    domain: String,
    seed_root: Digest32,
    mut stands: Vec<PlantedStandFixture>,
) -> Result<SbcFixture, Refusal> {
    stands.sort_by_key(|s| s.index);
    let stand_vals = Value::Array(stands.iter().map(PlantedStandFixture::to_p8_value).collect());
    let doc = obj([
        ("domain", Value::str(&domain)),
        ("n_stands", (stands.len() as u64).to_value()),
        ("prism_baf", f64::from(SBC_PRISM_BAF).to_value()),
        ("points", u64::from(SBC_CRUISE_POINTS).to_value()),
        ("seed_root", seed_root.to_value()),
        ("stands", stand_vals),
    ]);
    let bytes = canonical::encode(&doc).map_err(|_| ref_218("growth.sbc.fixture.encode"))?;
    let fixture_digest = Digest32::derive(SBC_DOMAIN, &bytes);
    Ok(SbcFixture {
        domain,
        seed_root,
        stands,
        fixture_digest,
    })
}

/// Construct the single-stand `BeliefSpec` (`scope = SingleStand`, `w_world = 64`, `r_stand = 8`)
/// for stand `stand` (`B3D-WP-05a-71`).
#[allow(clippy::result_large_err)]
pub fn sbc_single_stand_belief_spec(
    stand: &PlantedStandFixture,
    obs_law: &ObsLawSpec,
) -> Result<BeliefSpec, Refusal> {
    let lb_id = LandbaseId(Digest32::derive(SBC_DOMAIN, b"landbase/m-fvs-sn-box"));
    let cut = EvidenceCut::from_event_digests(
        ForestTime::from_micros(1_780_272_000_000_000),
        lb_id,
        &[],
    );
    BeliefSpec::new(
        cut,
        GrowthFamilyId(Digest32::derive(SBC_DOMAIN, b"family/m-fvs-sn")),
        PriorSetRef(Digest32::derive(SBC_DOMAIN, stand.stand_id.as_str().as_bytes())),
        vec![ObsModelRef(obs_law.id)],
        SeedRoot(stand.stand_seed_root.0),
        SBC_W_WORLD,
        BeliefScope::SingleStand(stand.stand_id.clone()),
        SBC_R_STAND,
        Vec::new(),
        CoherenceMode::CoherentJoint,
    )
}

/// Complete single-particle state `(stage, world_draw)` drawn from stand `stand`'s prior.
#[derive(Clone, Debug)]
struct PriorParticle {
    stage: RecordStage,
    world: WorldDraw,
    dbh_in: f64,
    ht_ft: f64,
    tpa: f64,
}

impl PriorParticle {
    /// Evaluate all 10 named SBC quantities on this particle (`B3D-WP-05a-70`).
    fn quantities(&self) -> [f64; 10] {
        let tpa = self.tpa;
        let ba = K_BA_FT2_PER_IN2 * self.dbh_in * self.dbh_in * tpa;
        let qmd = self.dbh_in;
        let top_ht = self.ht_ft;
        let merch_ft3_ac = if self.dbh_in >= 5.0 {
            tpa * CYLINDRICAL_FORM_FACTOR * K_BA_FT2_PER_IN2 * self.dbh_in * self.dbh_in * top_ht
        } else {
            0.0
        };
        let green_tons_ac = merch_ft3_ac * GREEN_TONS_PER_FT3;
        let sdi = tpa * det::exp(1.605 * det::ln(qmd / 10.0));
        let tpa_ge_6 = if self.dbh_in >= 6.0 { tpa } else { 0.0 };
        let beta_d = f64::from(self.world.biases.cruiser);
        let beta_mc = f64::from(self.world.biases.scale_mc);
        [
            tpa,
            ba,
            qmd,
            top_ht,
            merch_ft3_ac,
            green_tons_ac,
            sdi,
            tpa_ge_6,
            beta_d,
            beta_mc,
        ]
    }
}

fn build_single_cohort_stage(dbh_in: f64, ht_ft: f64, tpa: f64) -> Result<RecordStage, Refusal> {
    let origin = PackedOrigin::from_year(TreeOrigin::Planted, 2015)?;
    let rec_id = rec_id_for_index(2015, 0).map_err(|_| ref_218("growth.sbc.rec_id"))?;
    let mut stage = RecordStage::with_capacity(1);
    stage.push(StagedRecord {
        rec_id,
        species: LOBLOLLY_SPECIES,
        origin,
        dbh_in: dbh_in as f32,
        ht_ft: ht_ft as f32,
        tpa: tpa as f32,
        cr_pct: 50,
        defect: PackedDefect(0),
        damage: PackedDamage(0),
    });
    Ok(stage)
}

fn draw_world_bias(
    space: RealizationSpaceId,
    stand_idx: u32,
    stream_tag: &str,
    r: u32,
    member: &MemberId,
) -> WorldDraw {
    let key = sbc_stream_key(space, stand_idx, stream_tag);
    let slot_base = u64::from(r) * 16;
    let beta_d = (PRIOR_BETA_D_SD * standard_normal(&key, slot_base)) as f32;
    let beta_mc = (PRIOR_BETA_MC_SD * standard_normal(&key, slot_base + 1)) as f32;
    let param_slot = draw_u64(&key, slot_base + 2);
    let mut param_bytes = Vec::with_capacity(member.as_str().len() + 9);
    param_bytes.extend_from_slice(member.as_str().as_bytes());
    param_bytes.push(b'/');
    param_bytes.extend_from_slice(&param_slot.to_le_bytes());
    WorldDraw {
        r: RealizationIdx(r),
        members: AxisSelection::new(Vec::new()).expect("empty axis selection"),
        coherence: CoherenceMode::CoherentJoint,
        params: ParamVecRef(Digest32::derive(SBC_DOMAIN, &param_bytes)),
        biases: ObsBiasDraw {
            cruiser: beta_d,
            scale_mc: beta_mc,
            lidar: 0.0,
        },
        spatial: None,
    }
}

fn draw_prior_state(
    stand: &PlantedStandFixture,
    key: &PhiloxKey,
    slot_base: u64,
    world: WorldDraw,
) -> Result<PriorParticle, Refusal> {
    // Draw TPA inside [SBC_TPA_MIN, SBC_TPA_MAX] via identical rejection sampling for BOTH truth
    // and prior particles so the prior law is 100% identical between generator and analyst.
    let mut tpa = stand.tpa_center;
    for attempt in 0..MAX_BOX_REDRAWS {
        let z_t = standard_normal(key, slot_base + attempt);
        let cand = stand.tpa_center * det::exp(stand.tpa_prior_log_sd * z_t);
        if cand.is_finite() && (SBC_TPA_MIN..=SBC_TPA_MAX).contains(&cand) {
            tpa = cand;
            break;
        }
    }
    let mut dbh_in = stand.dbh_mean_in;
    for attempt in 0..MAX_BOX_REDRAWS {
        let z_d = standard_normal(key, slot_base + 512 + attempt);
        let cand = stand.dbh_mean_in + stand.dbh_prior_sd_in * z_d;
        if cand.is_finite() && cand > 1.0 && cand < 24.0 {
            dbh_in = cand;
            break;
        }
    }
    let z_h = standard_normal(key, slot_base + 1024);
    let ht_ft = (stand.ht_mean_ft * det::exp(stand.ht_prior_log_sd * z_h)).clamp(5.0, 150.0);
    let stage = build_single_cohort_stage(dbh_in, ht_ft, tpa)?;
    Ok(PriorParticle {
        stage,
        world,
        dbh_in: f64::from(dbh_in as f32),
        ht_ft: f64::from(ht_ft as f32),
        tpa: f64::from(tpa as f32),
    })
}

/// Evaluate one stand's `ObsBiasDraw` & member stream identity for independence checks
/// (`sbc_stands_independent`).
pub fn stand_truth_world_draw(stand: &PlantedStandFixture) -> WorldDraw {
    let space = RealizationSpaceId(stand.stand_seed_root);
    draw_world_bias(space, stand.index, "truth-world", 0, &stand.member_id)
}

/// Build the zero-effect `BD-171` [`ResponseCard`] applied through `BD-161`'s
/// [`apply_observed_treatment`] on the treated arm of the `TreatmentDependent` mismatch fixture
/// (`B3D-WP-05a-68`, `-72`, `KA-OBS-LAW`).
pub fn zero_effect_response_card() -> ResponseCard {
    let mut regimes = BTreeSet::new();
    regimes.insert("fs1:loblolly-planted-coastal-plain".to_owned());
    let mut climate = BTreeSet::new();
    climate.insert("gulf-south-humid".to_owned());
    let validity = GrowthValidity {
        site_index: Interval::new(50.0, 90.0).expect("si"),
        age_y: Interval::new(0.0, 45.0).expect("age"),
        dbh_in_max: 24.0,
        ba_ft2_ac: Interval::new(0.0, 350.0).expect("ba"),
        sdi_max: 500.0,
        release: ReleaseSupport::new(
            vec![(20, 10), (50, 25)],
            Digest32::derive(SBC_DOMAIN, b"zero-effect-release"),
        )
        .expect("release"),
        regimes: RegimeClassSet(regimes),
        climate: ClimateClassSet(climate),
        support: SupportRef(Digest32::derive(SBC_DOMAIN, b"zero-effect-support")),
    };
    ResponseCard::new(
        TreatmentKind::FertilizeNP,
        ResponseTarget::TotalEffect,
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(1, 1.0)]),
        Interval::new(1.0, 1.0).expect("unit zero-effect band"),
        5,
        None,
        validity,
        SourceRef(Digest32::derive(SBC_DOMAIN, b"zero-effect-card-src")),
        EvidenceClass::ModelledCalibrated,
        None,
    )
    .expect("valid zero-effect BD-171 ResponseCard")
}

/// Validate a truth/analyst `(spec_t, spec_a)` pair against `registry`:
/// - resolves both rows with full digest & stress verification (`FFOREST-REF-218` exit 8),
/// - checks all required operator parameters are populated (`FFOREST-REF-714` exit 3),
/// - when `expect_mismatch` is `true`, verifies `spec_t.id != spec_a.id` AND
///   `registry.law_changed(spec_t, spec_a)? == true` (`FFOREST-REF-620` on digest-only mutation).
#[allow(clippy::result_large_err)]
pub fn validate_sbc_law_pair(
    registry: &Measurements,
    spec_t: &ObsLawSpec,
    spec_a: &ObsLawSpec,
    expect_mismatch: bool,
) -> Result<(MeasurementRow, MeasurementRow), Refusal> {
    let row_t = registry.resolve_complete(spec_t)?.clone();
    let row_a = registry.resolve_complete(spec_a)?.clone();
    if expect_mismatch {
        if spec_t.id == spec_a.id || !registry.law_changed(spec_t, spec_a)? {
            return Err(ref_620("growth.sbc.mismatch.no_law_change"));
        }
    } else if spec_t.id != spec_a.id {
        return Err(ref_218("growth.sbc.matched.law_id_mismatch"));
    }
    Ok((row_t, row_a))
}

/// Build an in-memory Sim-only `Measurements` registry combining the complete base `cruise-prism`
/// row (`BAF-10 × 10 points`) with all seven §27.4 `ObservationStressKind` BAF-10 prism rows
/// (`B3D-WP-05a-63`) for M20 mismatch fixtures and `BD-162` calibration checks.
#[allow(clippy::result_large_err)]
pub fn build_sbc_stress_registry(base_measurements: &Measurements) -> Result<Measurements, Refusal> {
    let base_prism = base_measurements
        .get("cruise-prism")
        .ok_or_else(|| ref_714("growth.sbc.missing_cruise_prism"))?
        .clone();
    base_prism.check_complete()?;

    let mut rows = base_measurements.rows().to_vec();
    let make_stress_row = |id: &str,
                           stress: ObservationStressKind,
                           extra: &[(&str, &str, MeasUnit)]|
     -> Result<MeasurementRow, Refusal> {
        let mut r = base_prism.clone();
        r.id = id.to_owned();
        r.design = Design::Cruise {
            prism_baf: Some(SBC_PRISM_BAF),
            plot_ac: None,
            points: SBC_CRUISE_POINTS,
        };
        r.stress = Some(stress);
        r.confounds_with.clear();
        r.separating_measurement = None;
        for &(k, v, unit) in extra {
            let q = parse_decimal_exact(v, unit)
                .map_err(|_| ref_218("growth.sbc.stress_param_parse"))?;
            r.operator_params.push((k.to_owned(), q));
        }
        r.operator_params.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(r)
    };

    use super::measurements::{UNIT_DIMENSIONLESS, UNIT_INCH};
    type StressParam<'a> = (&'a str, &'a str, MeasUnit);
    type StressRowSpec<'a> = (&'a str, ObservationStressKind, &'a [StressParam<'a>]);
    let stress_specs: [StressRowSpec<'_>; 7] = [
        (
            "sbc-prism-additive-bias",
            ObservationStressKind::AdditiveBias,
            &[("bias_add", "0.5", UNIT_INCH)],
        ),
        (
            "sbc-prism-censoring",
            ObservationStressKind::Censoring,
            &[("dbh_min_in", "6.0", UNIT_INCH)],
        ),
        (
            "sbc-prism-clustered-observer",
            ObservationStressKind::ClusteredObserver,
            &[
                ("crews", "4", UNIT_DIMENSIONLESS),
                ("observer_sd", "0.05", UNIT_DIMENSIONLESS),
            ],
        ),
        (
            "sbc-prism-heavy-tail",
            ObservationStressKind::HeavyTail,
            &[("t_nu", "2", UNIT_DIMENSIONLESS)],
        ),
        (
            "sbc-prism-mnar",
            ObservationStressKind::MissingNotAtRandom,
            &[
                ("visit_logit_intercept", "-3.5", UNIT_DIMENSIONLESS),
                ("visit_logit_slope", "0.025", UNIT_DIMENSIONLESS),
            ],
        ),
        (
            "sbc-prism-treatment-dependent",
            ObservationStressKind::TreatmentDependent,
            &[("bias_treated_add", "1.0", UNIT_INCH)],
        ),
        (
            "sbc-prism-wrong-support",
            ObservationStressKind::WrongSpatialSupport,
            &[("support_factor", "1.5", UNIT_DIMENSIONLESS)],
        ),
    ];

    for (id, stress, extra) in stress_specs {
        if !rows.iter().any(|r| r.id == id) {
            rows.push(make_stress_row(id, stress, extra)?);
        }
    }
    rows.sort_by(|a, b| a.id.as_bytes().cmp(b.id.as_bytes()));
    Measurements::from_rows(rows)
}

/// Row id of the BAF-10 prism stress row for `mode` inside [`build_sbc_stress_registry`].
pub const fn stress_row_id(mode: ObservationStressKind) -> &'static str {
    match mode {
        ObservationStressKind::AdditiveBias => "sbc-prism-additive-bias",
        ObservationStressKind::MissingNotAtRandom => "sbc-prism-mnar",
        ObservationStressKind::ClusteredObserver => "sbc-prism-clustered-observer",
        ObservationStressKind::HeavyTail => "sbc-prism-heavy-tail",
        ObservationStressKind::Censoring => "sbc-prism-censoring",
        ObservationStressKind::TreatmentDependent => "sbc-prism-treatment-dependent",
        ObservationStressKind::WrongSpatialSupport => "sbc-prism-wrong-support",
    }
}

/// Stand-level assimilation output for one stand (64 resampled posterior draws + `R_s = 8` diagnostics).
struct StandPosterior {
    draws: Vec<PriorParticle>,
    mean_r8_ess: f64,
    r8_resampled_worlds: usize,
    joint_ess: f64,
}

#[allow(clippy::result_large_err, clippy::too_many_arguments)]
fn assimilate_single_stand_512(
    stand: &PlantedStandFixture,
    truth: &PriorParticle,
    registry: &Measurements,
    spec_t: &ObsLawSpec,
    spec_a: &ObsLawSpec,
    row_a: &MeasurementRow,
    crew_id: Option<u16>,
    treated_arm_truth: bool,
    treated_arm_analyst: bool,
    arm_salt: &str,
) -> Result<StandPosterior, Refusal> {
    let design = Design::Cruise {
        prism_baf: Some(SBC_PRISM_BAF),
        plot_ac: None,
        points: SBC_CRUISE_POINTS,
    };
    let belief_spec = sbc_single_stand_belief_spec(stand, spec_a)?;
    let spec_hash = belief_spec.spec_hash();
    let space = RealizationSpaceId(stand.stand_seed_root);

    // 1. Forward observation through BD-161's single CruiseOperator under spec_T.
    let truth_slab = WorldTreeSlab::from_lists_with_slack(
        vec![(
            ListKey {
                r: RealizationIdx(0),
                j: 0,
                stand: stand.stand_id.clone(),
            },
            truth.stage.clone(),
        )],
        0,
    )
    .map_err(|e| e.to_refusal())?;
    let truth_view = truth_slab
        .stand(&TreeListKey {
            realization: 0,
            particle: 0,
            stand: stand.stand_id.clone(),
        })
        .ok_or_else(|| ref_218("growth.sbc.truth_view_missing"))?;

    let obs_key = sbc_stream_key(space, stand.index, &format!("obs-{arm_salt}"));
    let crew_key = sbc_stream_key(
        RealizationSpaceId(sbc_seed_root(Some("clustered-crew"))),
        0,
        "crew",
    );
    let mut sim_op = CruiseOperator::new(registry);
    sim_op.cruiser_bias = CruiserBias(truth.world.biases.cruiser);
    sim_op.crew_id = crew_id;
    sim_op.crew_key = Some(crew_key);
    sim_op.treated_arm = treated_arm_truth;
    sim_op.height_fraction_permille = 1000;

    let sim_obs = sim_op.simulate(&truth_view, &design, spec_t, obs_key)?;
    let tally_bytes = sim_obs
        .body
        .as_deref()
        .ok_or_else(|| ref_218("growth.sbc.missing_tally_body"))?;
    let tally = CruiseTally::from_p8_bytes(tally_bytes)?;

    // 2. Score all 64 × 8 = 512 prior particles through BD-161's CruiseOperator::log_lik under
    //    spec_A and exercise BD-161's R_s = 8 within-world reweight/resample law.
    let dbh_sd_in = row_a
        .param_f64("dbh_sd_in")?
        .ok_or_else(|| ref_714("growth.sbc.missing_dbh_sd_in"))?;
    let ht_log_sd = row_a
        .param_f64("ht_log_sd")?
        .ok_or_else(|| ref_714("growth.sbc.missing_ht_log_sd"))?;

    let mut scorer = CruiseOperator::new(registry);
    scorer.crew_id = crew_id;
    scorer.crew_key = Some(crew_key);
    scorer.treated_arm = treated_arm_analyst;
    scorer.tally_override = Some(&tally);

    let particle_key = sbc_stream_key(space, stand.index, &format!("prior-{arm_salt}"));
    let mut particles = Vec::with_capacity(SBC_PARTICLES);
    let mut log_liks = Vec::with_capacity(SBC_PARTICLES);
    let mut max_ll = f64::NEG_INFINITY;
    let mut r8_ess_sum = 0.0_f64;
    let mut r8_resampled_worlds = 0usize;

    for r in 0..u32::from(SBC_W_WORLD) {
        let world = draw_world_bias(
            space,
            stand.index,
            &format!("world-{arm_salt}"),
            r,
            &stand.member_id,
        );
        let mut r_stages: Vec<RecordStage> = Vec::with_capacity(usize::from(SBC_R_STAND));
        let mut r_lls = [0.0_f64; SBC_R_STAND as usize];
        for v in 0..u32::from(SBC_R_STAND) {
            let p_idx = u64::from(r) * u64::from(SBC_R_STAND) + u64::from(v);
            let p = draw_prior_state(stand, &particle_key, p_idx * 2048, world.clone())?;
            let slab = WorldTreeSlab::from_lists_with_slack(
                vec![(
                    ListKey {
                        r: RealizationIdx(r),
                        j: v as u8,
                        stand: stand.stand_id.clone(),
                    },
                    p.stage.clone(),
                )],
                0,
            )
            .map_err(|e| e.to_refusal())?;
            let view = slab
                .stand(&TreeListKey {
                    realization: r,
                    particle: v as u8,
                    stand: stand.stand_id.clone(),
                })
                .ok_or_else(|| ref_218("growth.sbc.particle_view_missing"))?;
            let ll = scorer.log_lik(&view, &sim_obs.evidence, &world, spec_a)?;
            if ll > max_ll {
                max_ll = ll;
            }
            r_stages.push(p.stage.clone());
            r_lls[v as usize] = ll;
            particles.push(p);
            log_liks.push(ll);
        }

        // Exercise BD-161's R_s = 8 law when at least one particle in world r has finite support.
        if r_lls.iter().any(|x| x.is_finite()) {
            let arr: [RecordStage; 8] = r_stages
                .try_into()
                .map_err(|_| ref_218("growth.sbc.r8_len"))?;
            let cfg = R8UpdateConfig {
                stand: &stand.stand_id,
                spec: spec_hash,
                r: RealizationIdx(r),
                dbh_sd_in: DbhSdIn(dbh_sd_in),
                ht_log_sd: LogSd(ht_log_sd),
                kernel_word: SBC_KERNEL_WORD,
            };
            let upd = reweight_resample_r8(&arr, ParticleLogLiks(r_lls), &cfg)?;
            r8_ess_sum += upd.ess_before;
            if upd.resampled {
                r8_resampled_worlds += 1;
            }
        }
    }

    // 3. Joint weights across all 512 particles; fall back to uniform only if all 512 have -inf
    //    (e.g. extreme out-of-support censoring mismatch, where uniform prior still exposes bias).
    let mut weights = Vec::with_capacity(SBC_PARTICLES);
    let mut sum_w = 0.0_f64;
    if max_ll.is_finite() {
        for &ll in &log_liks {
            let w = if ll.is_finite() {
                det::exp(ll - max_ll)
            } else {
                0.0
            };
            weights.push(w);
            sum_w += w;
        }
    }
    if !sum_w.is_finite() || sum_w <= 0.0 {
        weights.clear();
        weights.resize(SBC_PARTICLES, 1.0 / (SBC_PARTICLES as f64));
        sum_w = 1.0;
    }
    let mut sq_sum = 0.0_f64;
    for w in &mut weights {
        *w /= sum_w;
        sq_sum += *w * *w;
    }
    let joint_ess = if sq_sum > 0.0 { 1.0 / sq_sum } else { 0.0 };

    // 4. Systematic resample of 64 posterior draws keyed on `/sbc-resample` (`B3D-WP-05a-71`).
    let resamp_key = sbc_stream_key(space, stand.index, &format!("sbc-resample-{arm_salt}"));
    let u = UnitUniform(draw_unit(&resamp_key, 0));
    let indices = systematic_resample_indices(&ParticleWeights(weights), SBC_DRAWS, u)?;
    let draws = indices.into_iter().map(|idx| particles[idx].clone()).collect();

    Ok(StandPosterior {
        draws,
        mean_r8_ess: r8_ess_sum / f64::from(SBC_W_WORLD),
        r8_resampled_worlds,
        joint_ess,
    })
}

/// Complete matched-law SBC report (`10` quantities × `13` bins, `B3D-WP-05a-70`, `-71`).
#[derive(Clone, Debug, PartialEq)]
pub struct MatchedSbcReport {
    pub fixture_digest: Digest32,
    pub seed_root: Digest32,
    pub spec_id: Digest32,
    pub n_stands: usize,
    pub mean_joint_ess: f64,
    pub mean_r8_ess: f64,
    pub total_r8_resampled_worlds: usize,
    pub quantities: Vec<QuantityCalibration>,
    pub rejected_count: usize,
    pub passed: bool,
}

impl MatchedSbcReport {
    fn to_p8_value(&self) -> Value {
        let qs = Value::Array(
            self.quantities
                .iter()
                .map(QuantityCalibration::to_p8_value)
                .collect(),
        );
        obj([
            ("fixture_digest", self.fixture_digest.to_value()),
            ("mean_joint_ess", self.mean_joint_ess.to_value()),
            ("mean_r8_ess", self.mean_r8_ess.to_value()),
            ("n_stands", (self.n_stands as u64).to_value()),
            ("passed", self.passed.to_value()),
            ("quantities", qs),
            ("rejected_count", (self.rejected_count as u64).to_value()),
            ("seed_root", self.seed_root.to_value()),
            ("spec_id", self.spec_id.to_value()),
            (
                "total_r8_resampled_worlds",
                (self.total_r8_resampled_worlds as u64).to_value(),
            ),
        ])
    }
}

/// Run the matched-law SBC calibration (`sealed_truth == analyst`) over `fixture` (`B3D-WP-05a-70`,
/// `-71`). Refuses `FFOREST-REF-714` if required parameters are unfilled and `FFOREST-REF-218` on
/// bad `ObsLawSpec` digests.
#[allow(clippy::result_large_err)]
pub fn run_matched_sbc(
    fixture: &SbcFixture,
    registry: &Measurements,
    spec_t: &ObsLawSpec,
    spec_a: &ObsLawSpec,
) -> Result<MatchedSbcReport, Refusal> {
    let (_row_t, row_a) = validate_sbc_law_pair(registry, spec_t, spec_a, false)?;
    let mut bins = [[0u64; SBC_BINS]; 10];
    let mut joint_ess_sum = 0.0_f64;
    let mut r8_ess_sum = 0.0_f64;
    let mut total_r8_resamp = 0usize;

    for stand in &fixture.stands {
        let space = RealizationSpaceId(stand.stand_seed_root);
        let truth_world = stand_truth_world_draw(stand);
        let truth_key = sbc_stream_key(space, stand.index, "truth-state");
        let truth = draw_prior_state(stand, &truth_key, 0, truth_world)?;

        let post = assimilate_single_stand_512(
            stand, &truth, registry, spec_t, spec_a, &row_a, None, false, false, "matched",
        )?;
        joint_ess_sum += post.joint_ess;
        r8_ess_sum += post.mean_r8_ess;
        total_r8_resamp += post.r8_resampled_worlds;

        let truth_q = truth.quantities();
        let tie_key = sbc_stream_key(space, stand.index, "sbc-tie");
        for q_idx in 0..10 {
            let draw_vals: Vec<f64> = post.draws.iter().map(|p| p.quantities()[q_idx]).collect();
            let v = UnitUniform(draw_unit(&tie_key, q_idx as u64));
            let r = randomized_rank(
                &RankSample {
                    truth: truth_q[q_idx],
                    draws: draw_vals,
                },
                v,
            )?;
            let b = rank_bin(r)?;
            bins[q_idx][b] += 1;
        }
    }

    let mut quantities = Vec::with_capacity(10);
    let mut rejected_count = 0usize;
    for (q_idx, &q) in SbcQuantity::BASE_TEN.iter().enumerate() {
        let cal = evaluate_bin_counts(q, bins[q_idx])?;
        if cal.rejected {
            rejected_count += 1;
        }
        quantities.push(cal);
    }
    let n_f = fixture.stands.len() as f64;
    Ok(MatchedSbcReport {
        fixture_digest: fixture.fixture_digest,
        seed_root: fixture.seed_root,
        spec_id: spec_a.id,
        n_stands: fixture.stands.len(),
        mean_joint_ess: joint_ess_sum / n_f,
        mean_r8_ess: r8_ess_sum / n_f,
        total_r8_resampled_worlds: total_r8_resamp,
        quantities,
        rejected_count,
        passed: rejected_count == 0,
    })
}

/// Miscalibration finding filed when the zero-effect `TreatmentDependent` fixture detects phantom
/// treatment-arm instrument bias (`KA-OBS-LAW`, `B3D-WP-05a-72`).
#[derive(Clone, Debug, PartialEq)]
pub struct MiscalibrationFinding {
    pub fixture_name: String,
    pub mean_estimated_effect_in: f64,
    pub effect_chi2: f64,
    pub effect_rejected: bool,
    pub supported_treatment_benefit_claim: bool,
    pub treatment_events_recorded: usize,
}

impl MiscalibrationFinding {
    fn to_p8_value(&self) -> Value {
        obj([
            ("effect_chi2", self.effect_chi2.to_value()),
            ("effect_rejected", self.effect_rejected.to_value()),
            ("fixture_name", Value::str(&self.fixture_name)),
            (
                "mean_estimated_effect_in",
                self.mean_estimated_effect_in.to_value(),
            ),
            (
                "supported_treatment_benefit_claim",
                self.supported_treatment_benefit_claim.to_value(),
            ),
            (
                "treatment_events_recorded",
                (self.treatment_events_recorded as u64).to_value(),
            ),
        ])
    }
}

/// Outcome of one §27.4 M20 deliberate-mismatch fixture (`B3D-WP-05a-63`, `-72`).
#[derive(Clone, Debug, PartialEq)]
pub struct MismatchFixtureReport {
    pub mode: ObservationStressKind,
    pub fixture_name: String,
    pub fixture_digest: Digest32,
    pub seed_root: Digest32,
    pub truth_spec: ObsLawSpec,
    pub analyst_spec: ObsLawSpec,
    pub law_changed: bool,
    pub n_stands: usize,
    pub quantities: Vec<QuantityCalibration>,
    pub rejected_quantities: Vec<SbcQuantity>,
    pub exposed: bool,
    pub miscalibration_finding: Option<MiscalibrationFinding>,
}

impl MismatchFixtureReport {
    fn to_p8_value(&self) -> Value {
        let qs = Value::Array(
            self.quantities
                .iter()
                .map(QuantityCalibration::to_p8_value)
                .collect(),
        );
        let rejs = Value::Array(
            self.rejected_quantities
                .iter()
                .map(|q| Value::str(q.as_str()))
                .collect(),
        );
        obj([
            ("analyst_spec_id", self.analyst_spec.id.to_value()),
            ("exposed", self.exposed.to_value()),
            ("fixture_digest", self.fixture_digest.to_value()),
            ("fixture_name", Value::str(&self.fixture_name)),
            ("law_changed", self.law_changed.to_value()),
            (
                "miscalibration_finding",
                self.miscalibration_finding
                    .as_ref()
                    .map_or(Value::Null, MiscalibrationFinding::to_p8_value),
            ),
            ("mode", Value::str(self.mode.as_str())),
            ("n_stands", (self.n_stands as u64).to_value()),
            ("quantities", qs),
            ("rejected_quantities", rejs),
            ("seed_root", self.seed_root.to_value()),
            ("truth_spec_id", self.truth_spec.id.to_value()),
        ])
    }
}

/// Run one §27.4 M20 deliberate-mismatch fixture (`sealed_truth != analyst`, `law_changed == true`).
///
/// For `ObservationStressKind::TreatmentDependent`, runs paired `(treated, untreated)` arms with
/// zero physical treatment effect (applying [`zero_effect_response_card`] via `BD-161`'s
/// [`apply_observed_treatment`]), ranks `true_effect = 0.0` against posterior `d_treated - d_control`,
/// files the effect as a [`MiscalibrationFinding`], and emits `supported_treatment_benefit_claim = false`.
#[allow(clippy::result_large_err)]
pub fn run_mismatch_fixture(
    mode: ObservationStressKind,
    n_stands: usize,
    registry: &Measurements,
    spec_t: &ObsLawSpec,
    spec_a: &ObsLawSpec,
) -> Result<MismatchFixtureReport, Refusal> {
    let (_row_t, row_a) = validate_sbc_law_pair(registry, spec_t, spec_a, true)?;
    let fixture_name = format!("mismatch-{}", mode.as_str().to_ascii_lowercase());
    let fixture = freeze_fixture(Some(&fixture_name), n_stands)?;
    let is_treatment = mode == ObservationStressKind::TreatmentDependent;
    let is_clustered = mode == ObservationStressKind::ClusteredObserver;
    let zero_card = if is_treatment {
        Some(zero_effect_response_card())
    } else {
        None
    };

    let mut bins = [[0u64; SBC_BINS]; 10];
    let mut effect_bins = [0u64; SBC_BINS];
    let mut effect_est_sum = 0.0_f64;
    let mut treatment_events_recorded = 0usize;

    for stand in &fixture.stands {
        let space = RealizationSpaceId(stand.stand_seed_root);
        let truth_world = stand_truth_world_draw(stand);
        let truth_key = sbc_stream_key(space, stand.index, "truth-state");
        let truth = draw_prior_state(stand, &truth_key, 0, truth_world)?;
        let crew_id = if is_clustered {
            let ck = sbc_stream_key(space, stand.index, "crew-assign");
            Some((draw_u64(&ck, 0) % 4) as u16)
        } else {
            None
        };

        let post = assimilate_single_stand_512(
            stand,
            &truth,
            registry,
            spec_t,
            spec_a,
            &row_a,
            crew_id,
            is_treatment,
            false,
            if is_treatment { "treated" } else { "stress" },
        )?;

        let truth_q = truth.quantities();
        let tie_key = sbc_stream_key(space, stand.index, "sbc-tie");
        for q_idx in 0..10 {
            let draw_vals: Vec<f64> = post.draws.iter().map(|p| p.quantities()[q_idx]).collect();
            let v = UnitUniform(draw_unit(&tie_key, q_idx as u64));
            let r = randomized_rank(
                &RankSample {
                    truth: truth_q[q_idx],
                    draws: draw_vals,
                },
                v,
            )?;
            bins[q_idx][rank_bin(r)?] += 1;
        }

        if is_treatment {
            // Apply BD-171 zero-effect response card through BD-161's treatment operator.
            let mut history = TreatmentHistory::default();
            let _ev = apply_observed_treatment(
                &mut history,
                ForestTime::from_micros(1_780_272_000_000_000),
                TreatmentKind::FertilizeNP,
                None,
                zero_card.as_ref(),
                None,
                RelativeTolerance(0.05),
            )?;
            treatment_events_recorded += history.0.len();

            // Paired untreated arm: identical physical truth, `treated_arm_truth = false`.
            let post_ctrl = assimilate_single_stand_512(
                stand, &truth, registry, spec_t, spec_a, &row_a, None, false, false, "control",
            )?;
            let effect_draws: Vec<f64> = post
                .draws
                .iter()
                .zip(post_ctrl.draws.iter())
                .map(|(tr, ct)| tr.dbh_in - ct.dbh_in)
                .collect();
            let stand_mean_eff: f64 =
                effect_draws.iter().sum::<f64>() / (effect_draws.len() as f64);
            effect_est_sum += stand_mean_eff;

            let v_eff = UnitUniform(draw_unit(&tie_key, 10));
            let r_eff = randomized_rank(
                &RankSample {
                    truth: 0.0,
                    draws: effect_draws,
                },
                v_eff,
            )?;
            effect_bins[rank_bin(r_eff)?] += 1;
        }
    }

    let mut quantities = Vec::with_capacity(if is_treatment { 11 } else { 10 });
    let mut rejected_quantities = Vec::new();
    for (q_idx, &q) in SbcQuantity::BASE_TEN.iter().enumerate() {
        let cal = evaluate_bin_counts(q, bins[q_idx])?;
        if cal.rejected {
            rejected_quantities.push(q);
        }
        quantities.push(cal);
    }

    let mut miscalibration_finding = None;
    let exposed = if is_treatment {
        let eff_cal = evaluate_bin_counts(SbcQuantity::TreatedMinusControlEffect, effect_bins)?;
        let effect_rejected = eff_cal.rejected;
        if effect_rejected {
            rejected_quantities.push(SbcQuantity::TreatedMinusControlEffect);
        }
        miscalibration_finding = Some(MiscalibrationFinding {
            fixture_name: fixture_name.clone(),
            mean_estimated_effect_in: effect_est_sum / (fixture.stands.len() as f64),
            effect_chi2: eff_cal.chi2,
            effect_rejected,
            supported_treatment_benefit_claim: false,
            treatment_events_recorded,
        });
        quantities.push(eff_cal);
        effect_rejected
    } else {
        !rejected_quantities.is_empty()
    };

    Ok(MismatchFixtureReport {
        mode,
        fixture_name,
        fixture_digest: fixture.fixture_digest,
        seed_root: fixture.seed_root,
        truth_spec: spec_t.clone(),
        analyst_spec: spec_a.clone(),
        law_changed: true,
        n_stands: fixture.stands.len(),
        quantities,
        rejected_quantities,
        exposed,
        miscalibration_finding,
    })
}

/// Gate verdict for `GATE-GROW-SBC-01` (`BD-162`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SbcVerdict {
    Pass,
    Fail,
}

impl SbcVerdict {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
        }
    }
}

/// Full `GATE-GROW-SBC-01` suite report combining matched SBC and all 7 §27.4 mismatch fixtures.
#[derive(Clone, Debug, PartialEq)]
pub struct SbcGateReport {
    pub measurements_registry_digest: Digest32,
    pub matched: MatchedSbcReport,
    pub mismatches: Vec<MismatchFixtureReport>,
    pub verdict: SbcVerdict,
}

/// Evaluate the `GATE-GROW-SBC-01` PASS rule (`B3D-WP-05a-71`, `-72`):
/// - Matched half rejects `0/10` quantities,
/// - Every §27.4 deliberate-mismatch fixture has `law_changed == true` and `exposed == true`
///   (`>= 1` rejected quantity),
/// - Zero-effect `TreatmentDependent` fixture rejects `TreatedMinusControlEffect` AND emits
///   `supported_treatment_benefit_claim == false`.
pub fn evaluate_sbc_gate(
    matched: &MatchedSbcReport,
    mismatches: &[MismatchFixtureReport],
) -> SbcVerdict {
    if !matched.passed || matched.rejected_count != 0 {
        return SbcVerdict::Fail;
    }
    if mismatches.is_empty() {
        return SbcVerdict::Fail;
    }
    for m in mismatches {
        if !m.law_changed || !m.exposed || m.rejected_quantities.is_empty() {
            return SbcVerdict::Fail;
        }
        if m.mode == ObservationStressKind::TreatmentDependent {
            let Some(finding) = &m.miscalibration_finding else {
                return SbcVerdict::Fail;
            };
            if !finding.effect_rejected || finding.supported_treatment_benefit_claim {
                return SbcVerdict::Fail;
            }
        }
    }
    SbcVerdict::Pass
}

/// Run the full `GATE-GROW-SBC-01` gate (`matched_stands` matched stands + `mismatch_stands` per
/// §27.4 stress mode) against `base_measurements`.
#[allow(clippy::result_large_err)]
pub fn run_sbc_gate(
    base_measurements: &Measurements,
    matched_stands: usize,
    mismatch_stands: usize,
) -> Result<SbcGateReport, Refusal> {
    let reg = build_sbc_stress_registry(base_measurements)?;
    let spec_base = reg.spec_for("cruise-prism")?;
    let matched_fixture = freeze_fixture(None, matched_stands)?;
    let matched = run_matched_sbc(&matched_fixture, &reg, &spec_base, &spec_base)?;

    let mut mismatches = Vec::with_capacity(ObservationStressKind::ALL.len());
    for mode in ObservationStressKind::ALL {
        let spec_t = reg.spec_for(stress_row_id(mode))?;
        let rep = run_mismatch_fixture(mode, mismatch_stands, &reg, &spec_t, &spec_base)?;
        mismatches.push(rep);
    }
    let verdict = evaluate_sbc_gate(&matched, &mismatches);
    Ok(SbcGateReport {
        measurements_registry_digest: base_measurements.digest(),
        matched,
        mismatches,
        verdict,
    })
}

/// Canonical P-8 JSON measurements block for `GATE-GROW-SBC-01` (`BD-162`).
#[allow(clippy::result_large_err)]
pub fn sbc_measurement_block_p8(report: &SbcGateReport) -> Result<String, Refusal> {
    let thresholds = obj([
        ("alpha_per_quantity", Value::str("1/1000")),
        ("bins", (SBC_BINS as u64).to_value()),
        ("chi2_critical", Value::str("32.909")),
        ("df", (SBC_DF as u64).to_value()),
        ("draws", (SBC_DRAWS as u64).to_value()),
        (
            "measurements_registry_digest",
            report.measurements_registry_digest.to_value(),
        ),
        ("seed_root_domain", Value::str(SBC_DOMAIN)),
        ("seed_root_hex", Value::str(report.matched.seed_root.to_hex())),
    ]);
    let controls = Value::Array(
        report
            .mismatches
            .iter()
            .map(|m| {
                obj([
                    ("analyst_spec_id", m.analyst_spec.id.to_value()),
                    ("exposed", m.exposed.to_value()),
                    ("fixture", Value::str(&m.fixture_name)),
                    ("mode", Value::str(m.mode.as_str())),
                    ("truth_spec_id", m.truth_spec.id.to_value()),
                ])
            })
            .collect(),
    );
    let results = obj([
        ("matched", report.matched.to_p8_value()),
        (
            "mismatches",
            Value::Array(
                report
                    .mismatches
                    .iter()
                    .map(MismatchFixtureReport::to_p8_value)
                    .collect(),
            ),
        ),
        ("verdict", Value::str(report.verdict.as_str())),
    ]);
    let doc = obj([
        ("controls", controls),
        ("results", results),
        ("thresholds", thresholds),
    ]);
    let bytes = canonical::encode(&doc).map_err(|_| ref_218("growth.sbc.measure_p8"))?;
    String::from_utf8(bytes).map_err(|_| ref_218("growth.sbc.measure_utf8"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROD_MEASUREMENTS_TOML: &str = include_str!("../../../../registries/measurements.toml");
    const ASSUMED_FIXTURE_TOML: &str =
        include_str!("../../tests/fixtures/assim/measurements.toml");

    fn assumed_measurements() -> Measurements {
        Measurements::parse("fixtures/assim/measurements.toml", ASSUMED_FIXTURE_TOML.as_bytes())
            .expect("valid Assumed Sim-only fixture measurements")
    }

    fn build_xtask_measure_doc_json(report: &SbcGateReport) -> String {
        // Planted negative control: unfilled production measurements.toml refuses FFOREST-REF-714 (exit 3).
        let prod = Measurements::parse(
            "registries/measurements.toml",
            PROD_MEASUREMENTS_TOML.as_bytes(),
        )
        .expect("prod measurements parse");
        let (obs_code, obs_exit, ctrl_msg) = match prod.spec_for("cruise-prism").and_then(|s| {
            let f = freeze_fixture(None, 1)?;
            run_matched_sbc(&f, &prod, &s, &s)
        }) {
            Err(r) => (
                Some(i64::from(r.code().0)),
                i64::from(r.exit().0),
                format!("{} {}", r.code(), r.where_().as_str()).into_bytes(),
            ),
            Ok(_) => (None, 0i64, b"unexpected-ok".to_vec()),
        };
        let ctrl_dig = Digest32::derive("GATE-GROW-SBC-01/control", &ctrl_msg);
        let controls = Value::Array(vec![Value::Array(vec![
            Value::str("unfilled_measurements_row_refuses_714"),
            Value::Int(714),
            obs_code.map_or(Value::Null, |c| Value::Int(i128::from(c))),
            Value::Int(i128::from(obs_exit)),
            Value::str(ctrl_dig.to_hex()),
        ])]);

        let inputs = Value::Array(vec![
            Value::str("crates/fforest-growth/src/inventory/assimilate.rs"),
            Value::str("crates/fforest-growth/src/inventory/measurements.rs"),
            Value::str("crates/fforest-growth/src/inventory/obs.rs"),
            Value::str("crates/fforest-growth/src/inventory/sbc.rs"),
            Value::str("registries/measurements.toml"),
        ]);

        let thresholds = Value::Array(vec![
            Value::Array(vec![
                Value::str("matched_sbc_chi2_df12"),
                Value::str("0/10 quantities reject chi2_12 > 32.909 at alpha=1/1000"),
            ]),
            Value::Array(vec![
                Value::str("m20_mismatch_exposure"),
                Value::str("all 7 ObservationStress modes expose >=1 rejected quantity"),
            ]),
            Value::Array(vec![
                Value::str("ka_obs_law_zero_effect"),
                Value::str("treated_minus_control_effect rejects and supported_treatment_benefit_claim=false"),
            ]),
        ]);

        let mut results = vec![
            Value::Array(vec![
                Value::str("fixture_and_seed"),
                Value::str(format!(
                    "fixture={} seed_root={} measurements_registry={} spec_id={}",
                    report.matched.fixture_digest.to_hex(),
                    report.matched.seed_root.to_hex(),
                    report.measurements_registry_digest.to_hex(),
                    report.matched.spec_id.to_hex()
                )),
                Value::Bool(true),
            ]),
            Value::Array(vec![
                Value::str("matched_sbc_10_quantities"),
                Value::str(format!(
                    "n={} rejected={}/10 mean_joint_ess={:.2} mean_r8_ess={:.2}",
                    report.matched.n_stands,
                    report.matched.rejected_count,
                    report.matched.mean_joint_ess,
                    report.matched.mean_r8_ess
                )),
                Value::Bool(report.matched.passed),
            ]),
        ];
        for m in &report.mismatches {
            let eff_note = match &m.miscalibration_finding {
                Some(f) => format!(
                    " effect_est_in={:.4} effect_chi2={:.2} supported_benefit_claim={}",
                    f.mean_estimated_effect_in,
                    f.effect_chi2,
                    f.supported_treatment_benefit_claim
                ),
                None => String::new(),
            };
            results.push(Value::Array(vec![
                Value::str(format!("mismatch_{}", m.mode.as_str())),
                Value::str(format!(
                    "n={} exposed={} rejected_count={} truth={} analyst={}{}",
                    m.n_stands,
                    m.exposed,
                    m.rejected_quantities.len(),
                    m.truth_spec.id.to_hex(),
                    m.analyst_spec.id.to_hex(),
                    eff_note
                )),
                Value::Bool(m.exposed),
            ]));
        }

        let doc = obj([
            ("alpha_run", Value::str("1/1000")),
            ("controls", controls),
            ("inputs", inputs),
            ("n", Value::Int(i128::from(report.matched.n_stands as u64))),
            ("n_eff", Value::Null),
            ("results", Value::Array(results)),
            ("synthetic", Value::Bool(true)),
            ("thresholds", thresholds),
        ]);
        let bytes = canonical::encode(&doc).expect("MeasureDoc P-8");
        String::from_utf8(bytes).expect("UTF-8")
    }

    #[test]
    fn sbc_rank_has_65_values() {
        let draws: Vec<f64> = (1..=SBC_DRAWS).map(|i| i as f64).collect();
        let u = UnitUniform(0.0);
        assert_eq!(
            randomized_rank(
                &RankSample {
                    truth: 0.5,
                    draws: draws.clone(),
                },
                u,
            )
            .unwrap(),
            0
        );
        assert_eq!(
            randomized_rank(
                &RankSample {
                    truth: 65.5,
                    draws: draws.clone(),
                },
                u,
            )
            .unwrap(),
            64
        );
        for k in 0..=SBC_DRAWS {
            let t = (k as f64) + 0.5;
            let r = randomized_rank(
                &RankSample {
                    truth: t,
                    draws: draws.clone(),
                },
                u,
            )
            .unwrap();
            assert_eq!(r, k);
        }
    }

    #[test]
    fn sbc_bins_13_of_5() {
        let mut counts = [0usize; SBC_BINS];
        for r in 0..=SBC_DRAWS {
            let b = rank_bin(r).unwrap();
            assert!(b < SBC_BINS);
            counts[b] += 1;
        }
        assert_eq!(counts, [5usize; SBC_BINS]);
        assert!(rank_bin(SBC_DRAWS + 1).is_err());
    }

    #[test]
    fn sbc_chi2_df12_critical() {
        let crit = chi2_df12_critical(TailAlpha(1.0 / 1000.0)).unwrap();
        assert!(
            (crit - 32.9095).abs() < 1e-4,
            "chi2_12(0.001)={crit}, expected 32.9095 ± 1e-4"
        );
        let p_at_crit = chi2_df12_survival(Chi2Stat(crit)).unwrap();
        assert!((p_at_crit - 0.001).abs() < 1e-9, "p={p_at_crit}");
        let expected = (SBC_STANDS as f64) / (SBC_BINS as f64);
        assert!((expected - 76.923_076_9).abs() < 1e-4);
    }

    #[test]
    fn sbc_uniform_ranks_pass() {
        let mut bins = [77u64; SBC_BINS];
        bins[12] = 76; // 12*77 + 76 = 1000
        for q in SbcQuantity::BASE_TEN {
            let cal = evaluate_bin_counts(q, bins).unwrap();
            assert!(!cal.rejected, "{q:?} chi2={}", cal.chi2);
            assert!(cal.chi2 < 0.1);
        }
    }

    #[test]
    fn sbc_skewed_ranks_reject() {
        // Posterior with half the true spread -> truth falls in extreme bins 0 and 12 (U-shaped).
        let (root, _) = rand::seed_root("GATE-GROW-SBC-01/v1/skew-test", SBC_KERNEL_WORD);
        let key = sbc_stream_key(RealizationSpaceId(root), 1, "skew");
        let mut bins = [0u64; SBC_BINS];
        for i in 0..SBC_STANDS as u64 {
            let truth = standard_normal(&key, i * 128);
            let draws: Vec<f64> = (0..SBC_DRAWS as u64)
                .map(|j| 0.5 * standard_normal(&key, i * 128 + 1 + j))
                .collect();
            let u = UnitUniform(draw_unit(&key, i * 128 + 100));
            let r = randomized_rank(&RankSample { truth, draws }, u).unwrap();
            bins[rank_bin(r).unwrap()] += 1;
        }
        let cal = evaluate_bin_counts(SbcQuantity::QmdIn, bins).unwrap();
        assert!(
            cal.rejected && cal.chi2 > SBC_CHI2_DF12_CRIT,
            "half-spread posterior must reject: chi2={}, bins={:?}",
            cal.chi2,
            cal.bin_counts
        );
    }

    #[test]
    fn sbc_tie_rank_randomized() {
        let (root, _) = rand::seed_root(SBC_DOMAIN, SBC_KERNEL_WORD);
        let tie_key = sbc_stream_key(RealizationSpaceId(root), 7, "sbc-tie");
        let tied_draws = vec![0.0_f64; SBC_DRAWS];
        let mut rand_bins = [0u64; SBC_BINS];
        let mut strict_bins = [0u64; SBC_BINS];
        let mut first_ranks = Vec::with_capacity(SBC_STANDS);
        for i in 0..SBC_STANDS as u64 {
            let v = UnitUniform(draw_unit(&tie_key, i));
            let r = randomized_rank(
                &RankSample {
                    truth: 0.0,
                    draws: tied_draws.clone(),
                },
                v,
            )
            .unwrap();
            first_ranks.push(r);
            rand_bins[rank_bin(r).unwrap()] += 1;
            strict_bins[rank_bin(0).unwrap()] += 1;
        }
        let rand_cal = evaluate_bin_counts(SbcQuantity::TpaGe6In, rand_bins).unwrap();
        assert!(
            !rand_cal.rejected,
            "randomized tie ranks must be uniform: chi2={} bins={:?}",
            rand_cal.chi2,
            rand_cal.bin_counts
        );
        let strict_cal = evaluate_bin_counts(SbcQuantity::TpaGe6In, strict_bins).unwrap();
        assert!(strict_cal.rejected, "strict-less ranks on all-tied case must reject");

        // Same seed gives bit-identical ranks.
        for (i, &want) in first_ranks.iter().enumerate() {
            let v = UnitUniform(draw_unit(&tie_key, i as u64));
            let got = randomized_rank(
                &RankSample {
                    truth: 0.0,
                    draws: tied_draws.clone(),
                },
                v,
            )
            .unwrap();
            assert_eq!(got, want);
        }
    }

    #[test]
    fn sbc_resample_systematic_keyed() {
        let (root, _) = rand::seed_root(SBC_DOMAIN, SBC_KERNEL_WORD);
        let key = sbc_stream_key(RealizationSpaceId(root), 3, "sbc-resample");
        let raw: Vec<f64> = (0..SBC_PARTICLES)
            .map(|i| 0.1 + ((i * 37) % 19) as f64)
            .collect();
        let sum: f64 = raw.iter().sum();
        let weights: Vec<f64> = raw.iter().map(|w| w / sum).collect();

        let u = UnitUniform(draw_unit(&key, 0));
        let idx_a = systematic_resample_indices(&ParticleWeights(weights.clone()), SBC_DRAWS, u)
            .unwrap();
        let idx_b = systematic_resample_indices(&ParticleWeights(weights.clone()), SBC_DRAWS, u)
            .unwrap();
        assert_eq!(idx_a, idx_b, "same seed must produce identical draws");
        assert_eq!(idx_a.len(), SBC_DRAWS);

        let mut counts = vec![0usize; SBC_PARTICLES];
        for &k in &idx_a {
            counts[k] += 1;
        }
        for (k, &w) in weights.iter().enumerate() {
            let expected = (SBC_DRAWS as f64) * w;
            let lo = expected.floor() as usize;
            let hi = expected.ceil() as usize;
            assert!(
                counts[k] >= lo && counts[k] <= hi,
                "particle {k}: count={} outside [{lo}, {hi}] (64*w={expected})",
                counts[k]
            );
        }
    }

    #[test]
    fn sbc_single_stand_belief_spec() {
        let reg = assumed_measurements();
        let spec_law = reg.spec_for("cruise-prism").unwrap();
        let fixture = freeze_fixture(None, 8).unwrap();
        for stand in &fixture.stands {
            let bs = super::sbc_single_stand_belief_spec(stand, &spec_law).unwrap();
            assert_eq!(bs.scope, BeliefScope::SingleStand(stand.stand_id.clone()));
            assert_eq!(bs.w_world, 64);
            assert_eq!(bs.r_stand, 8);
        }
    }

    #[test]
    fn sbc_population_in_box() {
        let fixture = freeze_fixture(None, 200).unwrap();
        for stand in &fixture.stands {
            assert!(stand.in_validity_box(), "stand {:?} outside box", stand);
            assert!((SBC_AGE_MIN_Y..=SBC_AGE_MAX_Y).contains(&stand.age_y));
            assert!((SBC_TPA_MIN..=SBC_TPA_MAX).contains(&stand.tpa_center));
            assert!((SBC_SI_MIN_FT..=SBC_SI_MAX_FT).contains(&stand.si_ft));
        }
        // Explicitly verify redraw_in_box redraws from the same stream when slot 0 falls outside.
        let (root, _) = rand::seed_root(SBC_DOMAIN, SBC_KERNEL_WORD);
        let key = sbc_stream_key(RealizationSpaceId(root), 1, "box-redraw-check");
        let narrow = Interval::new(0.45, 0.55).unwrap();
        let (val, attempts) = redraw_in_box(
            &key,
            0,
            narrow,
            LinearProposal { lo: 0.0, span: 1.0 },
        )
        .unwrap();
        assert!((0.45..=0.55).contains(&val));
        let u0 = draw_unit(&key, 0);
        if !(0.45..=0.55).contains(&u0) {
            assert!(attempts >= 1, "out-of-box slot 0 must trigger redraw");
        }
    }

    #[test]
    fn sbc_stands_independent() {
        let fixture = freeze_fixture(None, 32).unwrap();
        let mut seen_roots = BTreeSet::new();
        let mut seen_biases = BTreeSet::new();
        let mut seen_param_vecs = BTreeSet::new();
        for stand in &fixture.stands {
            assert!(seen_roots.insert(stand.stand_seed_root));
            let wd = stand_truth_world_draw(stand);
            let bias_key = (wd.biases.cruiser.to_bits(), wd.biases.scale_mc.to_bits());
            assert!(seen_biases.insert(bias_key), "duplicate ObsBiasDraw across stands");
            assert!(
                seen_param_vecs.insert(wd.params),
                "shared member parameter draw across stands"
            );
        }
    }

    #[test]
    fn sbc_seed_domain() {
        assert_eq!(super::sbc_seed_domain(None), "GATE-GROW-SBC-01/v1");
        assert_eq!(
            super::sbc_seed_domain(Some("mismatch-additivebias")),
            "GATE-GROW-SBC-01/v1/mismatch-additivebias"
        );
        let base_root = sbc_seed_root(None);
        let expected = rand::seed_root("GATE-GROW-SBC-01/v1", SBC_KERNEL_WORD).0;
        assert_eq!(base_root, expected);
        let mis_root = sbc_seed_root(Some("mismatch-additivebias"));
        assert_ne!(base_root, mis_root);
        assert_eq!(
            mis_root,
            rand::seed_root("GATE-GROW-SBC-01/v1/mismatch-additivebias", SBC_KERNEL_WORD).0
        );
    }

    /// Schedule/chunk invariance (1 sequential stream vs 4 independent out-of-order chunks;
    /// INV-CX-1 reserves OS thread spawning to fforest-runtime).
    #[test]
    fn sbc_fixture_digest_stable() {
        let seq = freeze_fixture(None, 64).unwrap();
        let domain = super::sbc_seed_domain(None);
        let seed_root = sbc_seed_root(None);

        let mut chunked = Vec::with_capacity(64);
        for chunk in (0..4u32).rev() {
            let start = chunk * 16 + 1;
            for idx in start..start + 16 {
                chunked.push(generate_planted_stand(&domain, idx));
            }
        }
        let from_4 = freeze_fixture_from_stands(domain.clone(), seed_root, chunked).unwrap();
        assert_eq!(seq.fixture_digest, from_4.fixture_digest);
        assert_eq!(seq.stands, from_4.stands);

        let mut strided = Vec::with_capacity(64);
        for lane in (0..4u32).rev() {
            for k in 0..16u32 {
                strided.push(generate_planted_stand(&domain, k * 4 + lane + 1));
            }
        }
        let from_stride = freeze_fixture_from_stands(domain, seed_root, strided).unwrap();
        assert_eq!(seq.fixture_digest, from_stride.fixture_digest);
    }

    #[test]
    fn sbc_unfilled_row_refuses_714() {
        let prod = Measurements::parse(
            "registries/measurements.toml",
            PROD_MEASUREMENTS_TOML.as_bytes(),
        )
        .expect("committed measurements.toml parses");
        let spec = prod.spec_for("cruise-prism").unwrap();
        let fixture = freeze_fixture(None, 2).unwrap();
        let err = run_matched_sbc(&fixture, &prod, &spec, &spec).unwrap_err();
        assert_eq!(err.code(), REF_714);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn sbc_bad_law_digest_refuses_218() {
        let reg = assumed_measurements();
        let base = reg.spec_for("cruise-prism").unwrap();
        let fixture = freeze_fixture(None, 1).unwrap();

        let mut bad_id = base.clone();
        bad_id.id.0[0] ^= 0xFF;
        let err = run_matched_sbc(&fixture, &reg, &bad_id, &bad_id).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);

        let mut bad_params = base.clone();
        bad_params.params.0[0] ^= 0x01;
        let err = run_matched_sbc(&fixture, &reg, &bad_params, &bad_params).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);

        let mut bad_stress = base.clone();
        bad_stress.stress = Some("NotAValidStressMode".to_owned());
        let err = run_matched_sbc(&fixture, &reg, &bad_stress, &bad_stress).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn sbc_mismatch_rows_have_law_change() {
        let base = assumed_measurements();
        let reg = build_sbc_stress_registry(&base).unwrap();
        let spec_a = reg.spec_for("cruise-prism").unwrap();
        for mode in ObservationStressKind::ALL {
            let spec_t = reg.spec_for(stress_row_id(mode)).unwrap();
            assert_ne!(spec_t.id, spec_a.id, "{mode:?}");
            assert!(reg.law_changed(&spec_t, &spec_a).unwrap(), "{mode:?}");
        }

        // Metadata-only clone (different id, identical design/params/stress) has law_changed == false
        // and must be refused with FFOREST-REF-620.
        let mut meta_clone = reg.get("cruise-prism").unwrap().clone();
        meta_clone.id = "cruise-prism-meta-only".to_owned();
        meta_clone.lead_days = 99;
        let mut rows = reg.rows().to_vec();
        rows.push(meta_clone);
        rows.sort_by(|a, b| a.id.as_bytes().cmp(b.id.as_bytes()));
        let reg2 = Measurements::from_rows(rows).unwrap();
        let spec_meta = reg2.spec_for("cruise-prism-meta-only").unwrap();
        assert_ne!(spec_meta.id, spec_a.id);
        assert!(!reg2.law_changed(&spec_meta, &spec_a).unwrap());
        let err = validate_sbc_law_pair(&reg2, &spec_meta, &spec_a, true).unwrap_err();
        assert_eq!(err.code(), REF_620);
    }

    #[test]
    fn sbc_unexposed_fixture_fails_gate() {
        let mut bins = [77u64; SBC_BINS];
        bins[12] = 76;
        let ok_qs: Vec<QuantityCalibration> = SbcQuantity::BASE_TEN
            .iter()
            .map(|&q| evaluate_bin_counts(q, bins).unwrap())
            .collect();
        let matched_ok = MatchedSbcReport {
            fixture_digest: Digest32([1u8; 32]),
            seed_root: sbc_seed_root(None),
            spec_id: Digest32([2u8; 32]),
            n_stands: SBC_STANDS,
            mean_joint_ess: 250.0,
            mean_r8_ess: 5.5,
            total_r8_resampled_worlds: 100,
            quantities: ok_qs.clone(),
            rejected_count: 0,
            passed: true,
        };
        let dummy_spec = ObsLawSpec {
            id: Digest32([3u8; 32]),
            params: Digest32([4u8; 32]),
            stress: Some("AdditiveBias".to_owned()),
        };
        let analyst_spec = ObsLawSpec {
            id: Digest32([2u8; 32]),
            params: Digest32([4u8; 32]),
            stress: None,
        };

        // Case 1: unexposed mismatch fixture -> Fail.
        let unexposed = MismatchFixtureReport {
            mode: ObservationStressKind::AdditiveBias,
            fixture_name: "mismatch-additivebias".to_owned(),
            fixture_digest: Digest32([5u8; 32]),
            seed_root: sbc_seed_root(Some("mismatch-additivebias")),
            truth_spec: dummy_spec.clone(),
            analyst_spec: analyst_spec.clone(),
            law_changed: true,
            n_stands: 200,
            quantities: ok_qs.clone(),
            rejected_quantities: Vec::new(),
            exposed: false,
            miscalibration_finding: None,
        };
        assert_eq!(evaluate_sbc_gate(&matched_ok, &[unexposed]), SbcVerdict::Fail);

        // Case 2: zero-effect fixture whose effect quantity does NOT reject -> Fail.
        let zero_eff_unexposed = MismatchFixtureReport {
            mode: ObservationStressKind::TreatmentDependent,
            fixture_name: "mismatch-treatmentdependent".to_owned(),
            fixture_digest: Digest32([6u8; 32]),
            seed_root: sbc_seed_root(Some("mismatch-treatmentdependent")),
            truth_spec: dummy_spec.clone(),
            analyst_spec: analyst_spec.clone(),
            law_changed: true,
            n_stands: 200,
            quantities: ok_qs.clone(),
            rejected_quantities: vec![SbcQuantity::QmdIn],
            exposed: true,
            miscalibration_finding: Some(MiscalibrationFinding {
                fixture_name: "mismatch-treatmentdependent".to_owned(),
                mean_estimated_effect_in: 0.01,
                effect_chi2: 5.0,
                effect_rejected: false,
                supported_treatment_benefit_claim: false,
                treatment_events_recorded: 200,
            }),
        };
        assert_eq!(
            evaluate_sbc_gate(&matched_ok, &[zero_eff_unexposed]),
            SbcVerdict::Fail
        );

        // Case 3: zero-effect fixture emitting a supported treatment-benefit claim -> Fail.
        let phantom_claim = MismatchFixtureReport {
            mode: ObservationStressKind::TreatmentDependent,
            fixture_name: "mismatch-treatmentdependent".to_owned(),
            fixture_digest: Digest32([7u8; 32]),
            seed_root: sbc_seed_root(Some("mismatch-treatmentdependent")),
            truth_spec: dummy_spec,
            analyst_spec,
            law_changed: true,
            n_stands: 200,
            quantities: ok_qs,
            rejected_quantities: vec![SbcQuantity::TreatedMinusControlEffect],
            exposed: true,
            miscalibration_finding: Some(MiscalibrationFinding {
                fixture_name: "mismatch-treatmentdependent".to_owned(),
                mean_estimated_effect_in: 1.0,
                effect_chi2: 400.0,
                effect_rejected: true,
                supported_treatment_benefit_claim: true,
                treatment_events_recorded: 200,
            }),
        };
        assert_eq!(
            evaluate_sbc_gate(&matched_ok, &[phantom_claim]),
            SbcVerdict::Fail
        );
    }

    #[test]
    fn sbc_zero_effect_no_phantom_gain() {
        let base = assumed_measurements();
        let reg = build_sbc_stress_registry(&base).unwrap();
        let spec_t = reg
            .spec_for(stress_row_id(ObservationStressKind::TreatmentDependent))
            .unwrap();
        let spec_a = reg.spec_for("cruise-prism").unwrap();

        let report = run_mismatch_fixture(
            ObservationStressKind::TreatmentDependent,
            25,
            &reg,
            &spec_t,
            &spec_a,
        )
        .unwrap();
        assert!(report.exposed, "zero-effect TreatmentDependent must expose miscalibration");
        assert!(
            report
                .rejected_quantities
                .contains(&SbcQuantity::TreatedMinusControlEffect),
            "treated_minus_control_effect must reject: {:?}",
            report.rejected_quantities
        );
        let finding = report
            .miscalibration_finding
            .as_ref()
            .expect("miscalibration finding must be filed");
        assert!(finding.effect_rejected);
        assert!(
            !finding.supported_treatment_benefit_claim,
            "zero-effect fixture must never emit a supported treatment-benefit claim"
        );
        assert!(
            finding.mean_estimated_effect_in > 0.01,
            "unmatched analyst must show positive phantom shift: {}",
            finding.mean_estimated_effect_in
        );
        assert_eq!(finding.treatment_events_recorded, 25);
    }

    /// §14.8 `GATE-GROW-SBC-01` production gate entry (`#[ignore]`, `--release`, `BD-162`).
    /// Loads committed `registries/measurements.toml` and refuses `FFOREST-REF-714` until the
    /// growth maintainer populates the owner-filed error scales (`B3D-WP-05a-61`).
    #[test]
    #[ignore]
    fn gate_grow_sbc_01() {
        let prod = Measurements::parse(
            "registries/measurements.toml",
            PROD_MEASUREMENTS_TOML.as_bytes(),
        )
        .expect("committed registries/measurements.toml must parse");
        let report = run_sbc_gate(&prod, SBC_STANDS, 500)
            .expect("GATE-GROW-SBC-01 requires owner-filled registries/measurements.toml (REF-714 until filled)");
        let measure_doc = build_xtask_measure_doc_json(&report);
        let block = sbc_measurement_block_p8(&report).expect("SBC measurement block P-8");
        println!("GATE_MEASURE_JSON:{measure_doc}");
        println!("{block}");
        assert_eq!(
            report.verdict,
            SbcVerdict::Pass,
            "GATE-GROW-SBC-01 FAILED: matched_rejected={}/10 mismatches={:?}",
            report.matched.rejected_count,
            report
                .mismatches
                .iter()
                .map(|m| (m.mode, m.exposed, m.rejected_quantities.len()))
                .collect::<Vec<_>>()
        );
    }

    /// Full 1,000-stand matched SBC + all 7 §27.4 M20 deliberate-mismatch fixtures (`500` stands
    /// each) run against the explicit Assumed Sim-only fixture registry (`measurements.toml`) to
    /// empirically verify calibration and mismatch exposure prior to owner filing of
    /// `registries/measurements.toml`.
    #[test]
    #[ignore]
    fn gate_grow_sbc_01_assumed_fixture() {
        let reg = assumed_measurements();
        let report = run_sbc_gate(&reg, SBC_STANDS, 500).expect("assumed fixture SBC suite");
        let measure_doc = build_xtask_measure_doc_json(&report);
        let block = sbc_measurement_block_p8(&report).expect("SBC measurement block P-8");
        println!("GATE_MEASURE_JSON:{measure_doc}");
        println!("{block}");
        assert_eq!(
            report.verdict,
            SbcVerdict::Pass,
            "GATE-GROW-SBC-01 (Assumed fixture) FAILED: matched_rejected={}/10 (quantities={:?}), mismatches={:?}",
            report.matched.rejected_count,
            report
                .matched
                .quantities
                .iter()
                .map(|q| (q.quantity, q.chi2, q.rejected))
                .collect::<Vec<_>>(),
            report
                .mismatches
                .iter()
                .map(|m| (
                    m.mode,
                    m.exposed,
                    m.quantities.iter().map(|q| (q.quantity, q.chi2, q.rejected)).collect::<Vec<_>>()
                ))
                .collect::<Vec<_>>()
        );
    }
}
