//! Provenance: clean room from Landsberg–Waring descriptions [U]; no r3PG code read or copied; sources in PROVENANCE.md
//!
//! Clean-room **3-PG-lite** climate and water modifier (`FluxAxis::Climate`,
//! `FormLineage::ProcessPhysiology`) and stationary climate identity member
//! (`Climate/stationary`, `FormLineage::FvsLift { variant: SN }`) for FS-1 (`BD-170`, §14.4,
//! `ADR-GROW-02`, `INV-GROW-10`, `OPEN-GROW-3`, `B3D-WP-05a-28/-37/-38/-39/-109/-117`).
//!
//! All non-rational powers use [`fforest_core::lift::det::pow`] (`L-02`, `BitwisePortable`).
//! Pure K1 kernel: zero filesystem, environment, clock, or network access (`INV-CX-1`).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{
    CardRef, ClimateDrawRef, Digest32, MemberId, SourceRef, SupportRef, WorldKind,
};
use fforest_core::kernelctl::KernelCtl;
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, REF_700, Refusal};
use fforest_core::units::{EvidenceClass, Interval};

use crate::cards::{
    ClimateClassSet, GROWTH_CARD_DOMAIN, GrowthValidity, RegimeClassSet, ReleaseSupport,
    StandMetrics,
};
pub use crate::cards::TempCelsius;
use crate::families::{
    AxisMember, DataLineage, FluxAxis, FormLineage, GrowthModel, PartialCycleLaw, StepOverride,
    StepRefusal, WorldDraw,
};
use crate::state::{EnvPeriod, Period, ProductVec, StandViewMut, StepWitness, Variant};

/// Required line-1 provenance header (`B3D-WP-05a-28`).
pub const PROVENANCE_HEADER: &str = "//! Provenance: clean room from Landsberg–Waring descriptions [U]; no r3PG code read or copied; sources in PROVENANCE.md";

/// FS-1 registered `MemberId` slug for the 3-PG-lite Climate axis member (`3PG-LITE/Climate`,
/// `B3D-WP-05a-39`; lowercase-hyphen slug per `fforest_core::ids::valid_slug`).
pub const THREE_PG_LITE_MEMBER_ID: &str = "3pg-lite-climate";

/// FS-1 registered `MemberId` slug for the stationary Climate identity member (`Climate/stationary`,
/// `B3D-WP-05a-39`; lowercase-hyphen slug per `fforest_core::ids::valid_slug`).
pub const STATIONARY_CLIMATE_MEMBER_ID: &str = "climate-stationary";

/// BLAKE3 derive-key domain binding resolved [`ClimateYear`] slices to [`ClimateDrawRef`].
pub const CLIMATE_YEAR_SLICE_DOMAIN: &str = "FFOREST-CLIMATE-YEAR-SLICE-1";

/// Card kind tag for Sim-only Assumed 3-PG-lite parameter cards (`OPEN-GROW-3`).
pub const THREE_PG_LITE_CARD_KIND: &str = "three-pg-lite-assumed-v1";

/// BLAKE3 derive-key domain for the 1,000-point `BitwisePortable` grid digest (`BD-170`).
pub const THREE_PG_LITE_GRID_DOMAIN: &str = "BD-170/grid-v1";

/// Typed relative available soil water `r_θ ∈ [0, 1]` (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct RelSoilWater(pub f64);

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_700(locator: &str) -> Refusal {
    Refusal::at(REF_700, locator).expect("registered REF_700")
}

fn canon_f64(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

fn canon_f32_to_f64(v: f32) -> f64 {
    canon_f64(f64::from(v))
}

fn read_field<T: Canonical>(value: &Value, key: &str) -> Result<T, CanonicalError> {
    let field = value
        .get(key)
        .ok_or_else(|| CanonicalError::new(0, format!("missing field `{key}`")))?;
    T::from_value(field)
}

fn read_f64_field(value: &Value, key: &str) -> Result<f64, CanonicalError> {
    let v = read_field::<f64>(value, key)?;
    if !v.is_finite() {
        return Err(CanonicalError::new(0, format!("non-finite `{key}`")));
    }
    Ok(canon_f64(v))
}

fn read_f32_field(value: &Value, key: &str) -> Result<f32, CanonicalError> {
    let v = read_f64_field(value, key)?;
    let out = v as f32;
    if !out.is_finite() {
        return Err(CanonicalError::new(0, format!("f32 overflow on `{key}`")));
    }
    Ok(if out == 0.0 { 0.0 } else { out })
}

// ----------------------------------------------------------------------------- Core data types

/// Growth-internal resolved per-year climate observation (`B3D-WP-05a-39`):
/// `t_mean_c` is mean daily air temperature (°C); `r_theta` is relative available soil water
/// in `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClimateYear {
    pub t_mean_c: f32,
    pub r_theta: f32,
}

impl ClimateYear {
    /// Validate finite temperature (no temperature clamp!) and soil water `r_theta ∈ [0, 1]`.
    pub fn validate(&self) -> Result<(), Refusal> {
        if !self.t_mean_c.is_finite() {
            return Err(ref_218("growth.families.three_pg_lite.climate_year.t_nonfinite"));
        }
        if !self.r_theta.is_finite() || !(0.0..=1.0).contains(&self.r_theta) {
            return Err(ref_218("growth.families.three_pg_lite.climate_year.r_out_of_range"));
        }
        Ok(())
    }
}

impl Canonical for ClimateYear {
    fn to_value(&self) -> Value {
        obj([
            ("r_theta", canon_f32_to_f64(self.r_theta).to_value()),
            ("t_mean_c", canon_f32_to_f64(self.t_mean_c).to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["r_theta", "t_mean_c"])?;
        Ok(Self {
            t_mean_c: read_f32_field(value, "t_mean_c")?,
            r_theta: read_f32_field(value, "r_theta")?,
        })
    }
}

/// Derive the canonical [`ClimateDrawRef`] digest binding a resolved [`ClimateYear`] slice
/// (`B3D-WP-05a-39`, `B3D-WP-05a-117`). Refuses `FFOREST-REF-218` on empty or invalid slices.
pub fn climate_slice_digest(years: &[ClimateYear]) -> Result<ClimateDrawRef, Refusal> {
    if years.is_empty() {
        return Err(ref_218("growth.families.three_pg_lite.slice.empty"));
    }
    for y in years {
        y.validate()?;
    }
    let arr = Value::Array(years.iter().map(Canonical::to_value).collect());
    let bytes = canonical::encode(&arr)
        .map_err(|_| ref_218("growth.families.three_pg_lite.slice.encode"))?;
    Ok(ClimateDrawRef(Digest32::derive(
        CLIMATE_YEAR_SLICE_DOMAIN,
        &bytes,
    )))
}

/// Clean-room Landsberg–Waring 3-PG-lite parameter set (§14.4, `BD-170`).
///
/// Calibration-period means `(T_fit °C, r_fit)` normalize `m = (f_T · f_θ) / (f_T · f_θ)_fit`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThreePgLiteParams {
    pub t_min_c: f64,
    pub t_opt_c: f64,
    pub t_max_c: f64,
    pub c_theta: f64,
    pub n_theta: f64,
    /// `(T_fit °C, r_fit)` calibration-period means stored in the card.
    pub fit: (f64, f64),
}

impl ThreePgLiteParams {
    /// Validate parameter ordering (`t_min_c < t_opt_c < t_max_c`), soil-water positivity
    /// (`c_theta > 0`, `n_theta > 0`), `r_fit ∈ [0, 1]`, and a finite positive calibration
    /// denominator `(f_T · f_θ)_fit = f_T(T_fit) · f_θ(r_fit)` (no `1e-9` floor).
    ///
    /// Refuses `FFOREST-REF-700` (exit 3) on any invalid calibration parameter or denominator.
    pub fn validate(&self) -> Result<f64, Refusal> {
        let all_finite = self.t_min_c.is_finite()
            && self.t_opt_c.is_finite()
            && self.t_max_c.is_finite()
            && self.c_theta.is_finite()
            && self.n_theta.is_finite()
            && self.fit.0.is_finite()
            && self.fit.1.is_finite();
        if !all_finite {
            return Err(ref_700("growth.families.three_pg_lite.params.nonfinite"));
        }
        if !(self.t_min_c < self.t_opt_c && self.t_opt_c < self.t_max_c) {
            return Err(ref_700("growth.families.three_pg_lite.params.temp_order"));
        }
        if !(self.c_theta > 0.0 && self.n_theta > 0.0) {
            return Err(ref_700("growth.families.three_pg_lite.params.water_nonpositive"));
        }
        if !(0.0..=1.0).contains(&self.fit.1) {
            return Err(ref_700("growth.families.three_pg_lite.params.r_fit_range"));
        }
        let denom = raw_product(self, TempCelsius(self.fit.0), RelSoilWater(self.fit.1));
        if !denom.is_finite() || denom <= 0.0 {
            return Err(ref_700("growth.families.three_pg_lite.params.invalid_fit_denom"));
        }
        Ok(denom)
    }
}

impl Canonical for ThreePgLiteParams {
    fn to_value(&self) -> Value {
        obj([
            ("c_theta", canon_f64(self.c_theta).to_value()),
            (
                "fit",
                Value::Array(vec![
                    canon_f64(self.fit.0).to_value(),
                    canon_f64(self.fit.1).to_value(),
                ]),
            ),
            ("n_theta", canon_f64(self.n_theta).to_value()),
            ("t_max_c", canon_f64(self.t_max_c).to_value()),
            ("t_min_c", canon_f64(self.t_min_c).to_value()),
            ("t_opt_c", canon_f64(self.t_opt_c).to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["c_theta", "fit", "n_theta", "t_max_c", "t_min_c", "t_opt_c"],
        )?;
        let fit_arr = value
            .get("fit")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 2)
            .ok_or_else(|| CanonicalError::new(0, "ThreePgLiteParams.fit must be [t_fit, r_fit]"))?;
        let t_fit = f64::from_value(&fit_arr[0])?;
        let r_fit = f64::from_value(&fit_arr[1])?;
        if !t_fit.is_finite() || !r_fit.is_finite() {
            return Err(CanonicalError::new(0, "ThreePgLiteParams.fit must be finite"));
        }
        Ok(Self {
            t_min_c: read_f64_field(value, "t_min_c")?,
            t_opt_c: read_f64_field(value, "t_opt_c")?,
            t_max_c: read_f64_field(value, "t_max_c")?,
            c_theta: read_f64_field(value, "c_theta")?,
            n_theta: read_f64_field(value, "n_theta")?,
            fit: (canon_f64(t_fit), canon_f64(r_fit)),
        })
    }
}

/// Sim-only Assumed 3-PG-lite parameter card (`OPEN-GROW-3`, `B3D-WP-05a-39`).
///
/// May be loaded only in `WorldKind::Sim` worlds with `EvidenceClass::Assumed`; carries a
/// [`GrowthValidity`] box copied from M-FVS-SN's frozen box (with its `ClimateClassSet`).
#[derive(Clone, Debug, PartialEq)]
pub struct ThreePgLiteAssumedCard {
    pub kind: String,
    pub params: ThreePgLiteParams,
    pub validity: GrowthValidity,
    pub source: SourceRef,
    pub evidence: EvidenceClass,
}

impl ThreePgLiteAssumedCard {
    /// Decode a canonical P-8 Assumed parameter card, validating card structure (`218`),
    /// `EvidenceClass::Assumed` (`218`), validity bounds (`218`), and 3-PG-lite calibration
    /// parameters + denominator (`700`, exit 3).
    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let card: Self = canonical::from_bytes(bytes)
            .map_err(|_| ref_218("growth.families.three_pg_lite.card.decode"))?;
        card.validate()?;
        Ok(card)
    }

    /// Validate all card invariants and return the precomputed calibration denominator
    /// `(f_T · f_θ)_fit`. Invalid parameters or zero/non-finite denominator refuse `700`.
    pub fn validate(&self) -> Result<f64, Refusal> {
        if self.kind != THREE_PG_LITE_CARD_KIND {
            return Err(ref_218("growth.families.three_pg_lite.card.kind"));
        }
        if self.evidence != EvidenceClass::Assumed {
            return Err(ref_218("growth.families.three_pg_lite.card.evidence_must_be_assumed"));
        }
        self.validity.validate()?;
        self.params.validate()
    }

    /// Enforce `OPEN-GROW-3`: an Assumed 3-PG-lite parameter card may load only in
    /// `WorldKind::Sim`, returning its validated calibration denominator `(f_T · f_θ)_fit`.
    pub fn validate_for_world(&self, world: &WorldKind) -> Result<f64, Refusal> {
        if !matches!(world, WorldKind::Sim { .. }) {
            return Err(ref_700("growth.families.three_pg_lite.card.sim_world_only"));
        }
        self.validate()
    }

    /// Encode to canonical P-8 bytes and derive its `CardRef = derive_key("GrowthCard")`.
    pub fn to_p8_and_ref(&self) -> Result<(Vec<u8>, CardRef), Refusal> {
        let _ = self.validate()?;
        let bytes = canonical::to_bytes(self)
            .map_err(|_| ref_218("growth.families.three_pg_lite.card.encode"))?;
        let card_ref = CardRef(Digest32::derive(GROWTH_CARD_DOMAIN, &bytes));
        Ok((bytes, card_ref))
    }
}

impl Canonical for ThreePgLiteAssumedCard {
    fn to_value(&self) -> Value {
        obj([
            ("evidence", self.evidence.to_value()),
            ("kind", self.kind.to_value()),
            ("params", self.params.to_value()),
            ("source", self.source.to_value()),
            ("validity", self.validity.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["evidence", "kind", "params", "source", "validity"])?;
        Ok(Self {
            kind: read_field(value, "kind")?,
            params: read_field(value, "params")?,
            validity: read_field(value, "validity")?,
            source: read_field(value, "source")?,
            evidence: read_field(value, "evidence")?,
        })
    }
}

// ----------------------------------------------------------------------------- Pure equations

/// Temperature modifier `f_T` (§14.4, Landsberg–Waring lineage `[U]`, `BitwisePortable`):
///
/// `f_T = ((T − T_min)/(T_opt − T_min)) · ((T_max − T)/(T_max − T_opt))^((T_max − T_opt)/(T_opt − T_min))`
///
/// Returns `0.0` outside `[T_min, T_max]` (and at `T_min` / `T_max`); no other temperature clamp
/// is applied (`B3D-WP-05a-38`). Uses [`det::pow`] exclusively (`L-02`).
pub fn f_t(p: &ThreePgLiteParams, t_c: TempCelsius) -> f64 {
    let t = t_c.0;
    if !t.is_finite()
        || !p.t_min_c.is_finite()
        || !p.t_opt_c.is_finite()
        || !p.t_max_c.is_finite()
        || !(p.t_min_c < p.t_opt_c && p.t_opt_c < p.t_max_c)
    {
        return f64::NAN;
    }
    if t <= p.t_min_c || t >= p.t_max_c {
        return 0.0;
    }
    let left = (t - p.t_min_c) / (p.t_opt_c - p.t_min_c);
    let right_base = (p.t_max_c - t) / (p.t_max_c - p.t_opt_c);
    let exp = (p.t_max_c - p.t_opt_c) / (p.t_opt_c - p.t_min_c);
    canon_f64(left * det::pow(right_base, exp))
}

/// Soil-water modifier `f_θ` (§14.4, Landsberg–Waring lineage `[U]`, `BitwisePortable`):
///
/// `f_θ = 1 / [1 + ((1 − r_θ)/c_θ)^n_θ]`, `r_θ ∈ [0, 1]`.
///
/// Uses [`det::pow`] exclusively (`L-02`). Non-decreasing in `r_θ` on `[0, 1]` with `f_θ(1) = 1.0`.
pub fn f_theta(p: &ThreePgLiteParams, r: RelSoilWater) -> f64 {
    let rv = r.0;
    if !rv.is_finite()
        || !(0.0..=1.0).contains(&rv)
        || !p.c_theta.is_finite()
        || !p.n_theta.is_finite()
        || !(p.c_theta > 0.0 && p.n_theta > 0.0)
    {
        return f64::NAN;
    }
    let deficit = 1.0 - rv;
    if deficit == 0.0 {
        return 1.0;
    }
    let term = det::pow(deficit / p.c_theta, p.n_theta);
    canon_f64(1.0 / (1.0 + term))
}

fn raw_product(p: &ThreePgLiteParams, t_c: TempCelsius, r: RelSoilWater) -> f64 {
    canon_f64(f_t(p, t_c) * f_theta(p, r))
}

fn multiplier_with_denom(
    p: &ThreePgLiteParams,
    fit_denom: f64,
    years: &[ClimateYear],
    ov: &StepOverride,
) -> f64 {
    if ov.neutralize == Some(FluxAxis::Climate) {
        return 1.0;
    }
    if years.is_empty() {
        return f64::NAN;
    }
    if years.len() == 1 {
        let y = years[0];
        let num = raw_product(
            p,
            TempCelsius(f64::from(y.t_mean_c)),
            RelSoilWater(f64::from(y.r_theta)),
        );
        return canon_f64(num / fit_denom);
    }
    let mut sum = 0.0_f64;
    for y in years {
        let num = raw_product(
            p,
            TempCelsius(f64::from(y.t_mean_c)),
            RelSoilWater(f64::from(y.r_theta)),
        );
        sum += num / fit_denom;
    }
    canon_f64(sum / (years.len() as f64))
}

/// Normalized DDS multiplier `m = (f_T · f_θ) / (f_T · f_θ)_fit` averaged across `years` in year
/// order (§14.4, `B3D-WP-05a-39`).
///
/// Returns exactly `1.0` when `ov.neutralize == Some(FluxAxis::Climate)`. Ignores
/// `ov.accretion_shift`, `ov.mortality_scale`, `ov.response_at`, and neutralization of any other
/// axis (`B3D-WP-05a-37`).
pub fn multiplier(p: &ThreePgLiteParams, years: &[ClimateYear], ov: &StepOverride) -> f64 {
    if ov.neutralize == Some(FluxAxis::Climate) {
        return 1.0;
    }
    let fit_denom = raw_product(p, TempCelsius(p.fit.0), RelSoilWater(p.fit.1));
    if !fit_denom.is_finite() || fit_denom <= 0.0 {
        return f64::NAN;
    }
    multiplier_with_denom(p, fit_denom, years, ov)
}

/// Fallible counterpart to [`multiplier`] that validates `p` (refusing `FFOREST-REF-700` on
/// invalid parameters or zero/non-finite calibration denominator) and `years` (`FFOREST-REF-218`
/// on empty or invalid climate years).
pub fn try_multiplier(
    p: &ThreePgLiteParams,
    years: &[ClimateYear],
    ov: &StepOverride,
) -> Result<f64, Refusal> {
    let fit_denom = p.validate()?;
    if years.is_empty() {
        return Err(ref_218("growth.families.three_pg_lite.multiplier.empty_years"));
    }
    for y in years {
        y.validate()?;
    }
    let m = multiplier_with_denom(p, fit_denom, years, ov);
    if !m.is_finite() {
        return Err(ref_700("growth.families.three_pg_lite.multiplier.nonfinite"));
    }
    Ok(m)
}

/// Evaluate `multiplier` across the canonical 1,000-point grid (`25` temperatures spanning
/// `[t_min_c - 2, t_max_c + 2]` × `40` relative soil-water levels spanning `[0, 1]`) and return
/// its `BitwisePortable` BLAKE3 digest (`BD-170` `bitwise_portable`).
pub fn grid_digest_v1(p: &ThreePgLiteParams) -> Result<Digest32, Refusal> {
    let fit_denom = p.validate()?;
    let ov = StepOverride::default();
    let t_lo = p.t_min_c - 2.0;
    let t_hi = p.t_max_c + 2.0;
    let mut payload = Vec::with_capacity(25 * 40 * 8);
    for ti in 0u32..25 {
        let t = (t_lo + (t_hi - t_lo) * (f64::from(ti) / 24.0)) as f32;
        for ri in 0u32..40 {
            let r = (f64::from(ri) / 39.0) as f32;
            let yr = [ClimateYear {
                t_mean_c: t,
                r_theta: r,
            }];
            let m = multiplier_with_denom(p, fit_denom, &yr, &ov);
            if !m.is_finite() {
                return Err(ref_700("growth.families.three_pg_lite.grid.nonfinite"));
            }
            payload.extend_from_slice(&canon_f64(m).to_le_bytes());
        }
    }
    Ok(Digest32::derive(THREE_PG_LITE_GRID_DOMAIN, &payload))
}

// ----------------------------------------------------------------------------- Climate resolvers

/// Growth-internal resolver translating `EnvPeriod.climate` into one [`ClimateYear`] per year of
/// `Period` (`B3D-WP-05a-39`, `B3D-WP-05a-117`). Pure in-memory resolution (no I/O, `INV-CX-1`).
pub trait ClimateResolver {
    fn resolve(&self, r: &ClimateDrawRef, p: Period) -> Result<Vec<ClimateYear>, Refusal>;
}

/// Stationary fixture resolver returning the calibration-period `(T_fit, r_fit)` for every year
/// of `Period` until §21 `fforest-hazard` supplies climate draws (`B3D-WP-05a-39`, `-117`).
///
/// Verifies that the resolved slice's canonical digest equals `r`; any mismatch refuses `218`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StationaryClimateResolver {
    pub fit_year: ClimateYear,
}

impl StationaryClimateResolver {
    pub fn new(fit_year: ClimateYear) -> Result<Self, Refusal> {
        fit_year.validate()?;
        Ok(Self { fit_year })
    }

    pub fn from_params(params: &ThreePgLiteParams) -> Result<Self, Refusal> {
        let _ = params.validate()?;
        Self::new(ClimateYear {
            t_mean_c: params.fit.0 as f32,
            r_theta: params.fit.1 as f32,
        })
    }

    /// Compute the [`ClimateDrawRef`] that matches `p.years` copies of `self.fit_year`.
    pub fn expected_ref(&self, p: Period) -> Result<ClimateDrawRef, Refusal> {
        let years = vec![self.fit_year; usize::from(p.years)];
        climate_slice_digest(&years)
    }
}

impl ClimateResolver for StationaryClimateResolver {
    fn resolve(&self, r: &ClimateDrawRef, p: Period) -> Result<Vec<ClimateYear>, Refusal> {
        if !(1..=5).contains(&p.years) {
            return Err(ref_218("growth.families.three_pg_lite.resolver.period_years"));
        }
        let years = vec![self.fit_year; usize::from(p.years)];
        let actual = climate_slice_digest(&years)?;
        if actual != *r {
            return Err(ref_218("growth.families.three_pg_lite.resolver.digest_mismatch"));
        }
        Ok(years)
    }
}

/// In-memory keyed map resolver binding [`ClimateDrawRef`] keys to pre-resolved [`ClimateYear`]
/// slices (`INV-CX-1`). Used for multi-year grids, Sim contrasts, and tests.
#[derive(Clone, Debug, Default)]
pub struct MapClimateResolver {
    entries: BTreeMap<ClimateDrawRef, Vec<ClimateYear>>,
}

impl MapClimateResolver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a validated [`ClimateYear`] slice under its canonical [`ClimateDrawRef`] digest and
    /// return that reference.
    pub fn insert(&mut self, years: Vec<ClimateYear>) -> Result<ClimateDrawRef, Refusal> {
        let digest = climate_slice_digest(&years)?;
        self.entries.insert(digest, years);
        Ok(digest)
    }
}

impl ClimateResolver for MapClimateResolver {
    fn resolve(&self, r: &ClimateDrawRef, p: Period) -> Result<Vec<ClimateYear>, Refusal> {
        let slice = self
            .entries
            .get(r)
            .ok_or_else(|| ref_218("growth.families.three_pg_lite.map_resolver.missing_ref"))?;
        if slice.len() != usize::from(p.years) {
            return Err(ref_218("growth.families.three_pg_lite.map_resolver.period_len"));
        }
        Ok(slice.clone())
    }
}

// ----------------------------------------------------------------------------- GrowthModel impls

/// Clean-room 3-PG-lite `FluxAxis::Climate` member (`BD-170`, §14.4).
///
/// With `params = None` (default until `OPEN-GROW-3` parameters are sourced), returns exact
/// `m = 1.0` for every valid resolved climate slice.
pub struct ThreePgLite {
    params: Option<ThreePgLiteParams>,
    fit_denom: f64,
    validity: Option<GrowthValidity>,
    resolver: Box<dyn ClimateResolver>,
}

impl ThreePgLite {
    /// Construct an unset 3-PG-lite member (`params = None`, returning `m = 1.0` for every input;
    /// `OPEN-GROW-3`, `B3D-WP-05a-39`).
    pub fn unset(resolver: Box<dyn ClimateResolver>) -> Self {
        Self {
            params: None,
            fit_denom: 1.0,
            validity: None,
            resolver,
        }
    }

    /// Construct a parameterized 3-PG-lite member from an Assumed card in a `WorldKind::Sim`
    /// world (`OPEN-GROW-3`). Refuses `FFOREST-REF-700` (exit 3) outside `WorldKind::Sim` or when
    /// the calibration denominator `(f_T · f_θ)_fit` is invalid.
    pub fn from_assumed_card(
        card: &ThreePgLiteAssumedCard,
        world: &WorldKind,
        resolver: Box<dyn ClimateResolver>,
    ) -> Result<Self, Refusal> {
        let fit_denom = card.validate_for_world(world)?;
        Ok(Self {
            params: Some(card.params),
            fit_denom,
            validity: Some(card.validity.clone()),
            resolver,
        })
    }

    /// Construct a parameterized 3-PG-lite member directly from validated [`ThreePgLiteParams`]
    /// (evaluates and stores `(f_T · f_θ)_fit` once at load; refuses `FFOREST-REF-700` on invalid
    /// parameters or denominator).
    pub fn with_params(
        params: ThreePgLiteParams,
        resolver: Box<dyn ClimateResolver>,
    ) -> Result<Self, Refusal> {
        let fit_denom = params.validate()?;
        Ok(Self {
            params: Some(params),
            fit_denom,
            validity: None,
            resolver,
        })
    }

    /// Attach or replace the member's [`GrowthValidity`] box (for `G-VBOX` checks).
    pub fn with_validity(mut self, validity: GrowthValidity) -> Result<Self, Refusal> {
        validity.validate()?;
        self.validity = Some(validity);
        Ok(self)
    }

    /// Stored calibration denominator `(f_T · f_θ)_fit` (`1.0` when unset).
    pub const fn fit_denom(&self) -> f64 {
        self.fit_denom
    }

    /// Attached Assumed parameters, or `None` when unset (`m = 1.0`).
    pub const fn params(&self) -> Option<&ThreePgLiteParams> {
        self.params.as_ref()
    }

    /// Attached [`GrowthValidity`] box, if any.
    pub const fn validity(&self) -> Option<&GrowthValidity> {
        self.validity.as_ref()
    }

    /// Check `metrics` against this member's [`GrowthValidity`] box (including `ClimateClassSet`,
    /// `INV-GROW-4` / `G-VBOX`). When `box_enabled` is `false`, returns `Ok(())` without clamping
    /// temperature (`B3D-WP-05a-38`).
    pub fn check_validity_box(
        &self,
        metrics: &StandMetrics,
        box_enabled: bool,
    ) -> Result<(), StepRefusal> {
        if !box_enabled {
            return Ok(());
        }
        if let Some(ref validity) = self.validity
            && validity.state_in_box(metrics).is_err()
        {
            return Err(StepRefusal::OutsideValidity {
                axis: FluxAxis::Climate,
                member: three_pg_lite_member_id(),
            });
        }
        Ok(())
    }

    /// Evaluate the climate multiplier with optional `G-VBOX` enforcement on `metrics`:
    /// refuses [`StepRefusal::OutsideValidity`] when `box_enabled` is `true` and `metrics` falls
    /// outside the member's `GrowthValidity` (including `ClimateClassSet`), and steps without
    /// clamping temperature when `box_enabled` is `false`.
    pub fn evaluate_checked(
        &self,
        ctl: &KernelCtl<'_>,
        s: &StandViewMut<'_>,
        w: &WorldDraw,
        ov: &StepOverride,
        env: &EnvPeriod,
        metrics_if_boxed: Option<&StandMetrics>,
    ) -> Result<Result<f64, Refusal>, StepRefusal> {
        if let Some(metrics) = metrics_if_boxed {
            self.check_validity_box(metrics, true)?;
        }
        Ok(self
            .climate_multiplier(ctl, s, w, ov, env, env.period)
            .expect("ThreePgLite always implements climate_multiplier"))
    }
}

impl GrowthModel for ThreePgLite {
    fn step(
        &self,
        _ctl: &KernelCtl<'_>,
        _s: &mut StandViewMut<'_>,
        _w: &WorldDraw,
        _ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
    ) -> Result<StepWitness, StepRefusal> {
        Ok(StepWitness {
            opening: ProductVec::ZERO,
            accretion: ProductVec::ZERO,
            mortality: ProductVec::ZERO,
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec::ZERO,
        })
    }

    fn partial_cycle(&self) -> Option<PartialCycleLaw> {
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements)
    }

    fn climate_multiplier(
        &self,
        _ctl: &KernelCtl<'_>,
        _s: &StandViewMut<'_>,
        _w: &WorldDraw,
        ov: &StepOverride,
        env: &EnvPeriod,
        dt: Period,
    ) -> Option<Result<f64, Refusal>> {
        if ov.neutralize == Some(FluxAxis::Climate) {
            return Some(Ok(1.0));
        }
        if !(1..=5).contains(&dt.years) {
            return Some(Err(ref_218(
                "growth.families.three_pg_lite.period_years",
            )));
        }
        let years = match self.resolver.resolve(&env.climate, dt) {
            Ok(v) => v,
            Err(r) => return Some(Err(r)),
        };
        if years.len() != usize::from(dt.years) {
            return Some(Err(ref_218(
                "growth.families.three_pg_lite.resolved_len_mismatch",
            )));
        }
        let digest = match climate_slice_digest(&years) {
            Ok(d) => d,
            Err(r) => return Some(Err(r)),
        };
        if digest != env.climate {
            return Some(Err(ref_218(
                "growth.families.three_pg_lite.climate_digest_mismatch",
            )));
        }
        let Some(ref params) = self.params else {
            return Some(Ok(1.0));
        };
        let m = multiplier_with_denom(params, self.fit_denom, &years, ov);
        if !m.is_finite() {
            return Some(Err(ref_700(
                "growth.families.three_pg_lite.multiplier_nonfinite",
            )));
        }
        Some(Ok(m))
    }
}

/// Stationary Climate axis member (`Climate/stationary`, `m ≡ 1.0`, `FormLineage::FvsLift { SN }`,
/// `DataLineage::None`; `B3D-WP-05a-39`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StationaryClimate;

impl GrowthModel for StationaryClimate {
    fn step(
        &self,
        _ctl: &KernelCtl<'_>,
        _s: &mut StandViewMut<'_>,
        _w: &WorldDraw,
        _ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
    ) -> Result<StepWitness, StepRefusal> {
        Ok(StepWitness {
            opening: ProductVec::ZERO,
            accretion: ProductVec::ZERO,
            mortality: ProductVec::ZERO,
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec::ZERO,
        })
    }

    fn partial_cycle(&self) -> Option<PartialCycleLaw> {
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements)
    }

    fn climate_multiplier(
        &self,
        _ctl: &KernelCtl<'_>,
        _s: &StandViewMut<'_>,
        _w: &WorldDraw,
        _ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
    ) -> Option<Result<f64, Refusal>> {
        Some(Ok(1.0))
    }
}

// ----------------------------------------------------------------------------- FS-1 registration

/// Canonical `MemberId` for the 3-PG-lite Climate axis member (`"3PG-LITE/Climate"`).
pub fn three_pg_lite_member_id() -> MemberId {
    MemberId::new(THREE_PG_LITE_MEMBER_ID).expect("valid static MemberId")
}

/// Canonical `MemberId` for the stationary Climate axis member (`"Climate/stationary"`).
pub fn stationary_climate_member_id() -> MemberId {
    MemberId::new(STATIONARY_CLIMATE_MEMBER_ID).expect("valid static MemberId")
}

/// Reference M-FVS-SN planted-loblolly `GrowthValidity` box used for FS-1 Climate Assumed cards
/// until `BD-154`'s signed ceiling card lands (`B3D-WP-05a-39`, `B3D-WP-05a-70`).
pub fn m_fvs_sn_reference_validity() -> GrowthValidity {
    let mut regimes = BTreeSet::new();
    regimes.insert("fs1:loblolly-planted-coastal-plain".to_owned());
    let mut climate = BTreeSet::new();
    climate.insert("gulf-south-humid".to_owned());
    GrowthValidity {
        site_index: Interval::new(55.0, 85.0).expect("si"),
        age_y: Interval::new(5.0, 25.0).expect("age"),
        dbh_in_max: 24.0,
        ba_ft2_ac: Interval::new(0.0, 220.0).expect("ba"),
        sdi_max: 450.0,
        release: ReleaseSupport::new(
            vec![(20, 10), (50, 25)],
            Digest32::derive("BD-170/m-fvs-sn-ref-release", b"fs1-loblolly"),
        )
        .expect("release"),
        regimes: RegimeClassSet(regimes),
        climate: ClimateClassSet(climate),
        support: SupportRef(Digest32::derive("BD-170/m-fvs-sn-ref-support", b"fs1-loblolly")),
    }
}

/// Build the FS-1 `AxisMember` descriptor for `"3PG-LITE/Climate"` (`B3D-WP-05a-39`):
/// `FluxAxis::Climate`, `FormLineage::ProcessPhysiology`, `DataLineage::None`,
/// `EvidenceClass::Assumed`, copying M-FVS-SN's frozen `GrowthValidity` (with its
/// `ClimateClassSet`).
pub fn three_pg_lite_axis_member(m_fvs_sn_validity: GrowthValidity, card: CardRef) -> AxisMember {
    AxisMember {
        axis: FluxAxis::Climate,
        id: three_pg_lite_member_id(),
        form: FormLineage::ProcessPhysiology,
        data: DataLineage::None,
        validity: m_fvs_sn_validity,
        card,
        evidence: EvidenceClass::Assumed,
        reads_site_index: false,
        reads_eco_unit: false,
    }
}

/// Build the FS-1 `AxisMember` descriptor for `"Climate/stationary"` (`B3D-WP-05a-39`):
/// `FluxAxis::Climate`, `FormLineage::FvsLift { variant: Variant("SN") }`, `DataLineage::None`,
/// sharing the 3-PG-lite member's validity box, card, and `EvidenceClass::Assumed`.
pub fn stationary_climate_axis_member(
    m_fvs_sn_validity: GrowthValidity,
    card: CardRef,
) -> AxisMember {
    AxisMember {
        axis: FluxAxis::Climate,
        id: stationary_climate_member_id(),
        form: FormLineage::FvsLift {
            variant: Variant("SN".to_owned()),
        },
        data: DataLineage::None,
        validity: m_fvs_sn_validity,
        card,
        evidence: EvidenceClass::Assumed,
        reads_site_index: false,
        reads_eco_unit: false,
    }
}

/// Return both FS-1 `FluxAxis::Climate` axis members (`"3PG-LITE/Climate"` and
/// `"Climate/stationary"`), satisfying `ADR-GROW-04` (`>= 2` members per axis).
pub fn fs1_climate_members(m_fvs_sn_validity: &GrowthValidity, card: CardRef) -> [AxisMember; 2] {
    [
        three_pg_lite_axis_member(m_fvs_sn_validity.clone(), card),
        stationary_climate_axis_member(m_fvs_sn_validity.clone(), card),
    ]
}

/// Register both FS-1 Climate members (`"3PG-LITE/Climate"` and `"Climate/stationary"`) into an
/// axis registry vector if not already present.
pub fn register_fs1_climate_axis(
    registry: &mut Vec<AxisMember>,
    m_fvs_sn_validity: &GrowthValidity,
    card: CardRef,
) {
    for member in fs1_climate_members(m_fvs_sn_validity, card) {
        if !registry
            .iter()
            .any(|existing| existing.axis == member.axis && existing.id == member.id)
        {
            registry.push(member);
        }
    }
}

// ----------------------------------------------------------------------------- Unit tests

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    use fforest_core::data_contract::{
        DbhProtocol, EcoUnitCode, FvsSnEcoUnit, PackedDamage, SpeciesCode,
    };
    use fforest_core::ids::{
        ClaimId, ClaimRef, FamilyDigest, HostId, ParamVecRef, RealizationIdx, StandId,
        TenantId, TruthCommitment, WorldId,
    };
    use fforest_core::kernelctl::{DeterminismClass, NeverCancel, WorkBudget};
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::rand::seed_root;
    use fforest_core::time::ForestTime;
    use fforest_core::units::{Known, Ratio};

    use crate::cards::TreatmentKind;
    use crate::families::{
        AxisSelection, CoherenceMode, DdsChain, DdsIn2, MortalityProb, SelectionContext,
        ValidityReport, axis_support, stand_metrics_from_view, step_selection,
    };
    use crate::state::{
        ListKey, ObsBiasDraw, PackedDefect, PackedOrigin, RecordStage, SiteDraw, StagedRecord,
        StandMeta, TreatmentHistory, TreeOrigin, WorldTreeSlab,
    };

    const ASSUMED_CARD_JSON: &[u8] =
        include_bytes!("../../../tests/fixtures/three_pg_lite/assumed.json");
    const BAD_FIT_CARD_JSON: &[u8] =
        include_bytes!("../../../tests/fixtures/three_pg_lite/bad_fit.json");
    const GOLDEN_GRID_DIGEST: &str =
        include_str!("../../../tests/golden/three_pg_lite/grid.digest");
    const MOD_SOURCE: &str = include_str!("mod.rs");
    const PROVENANCE_MD: &str = include_str!("PROVENANCE.md");
    const MAIN_CARGO_LOCK: &str = include_str!("../../../../../Cargo.lock");
    const INGEST_CARGO_LOCK: &str = include_str!("../../../../../ingest/Cargo.lock");
    const ALLOWLIST_TOML: &str = include_str!("../../../../../registries/allowlist.toml");

    fn test_params() -> ThreePgLiteParams {
        ThreePgLiteParams {
            t_min_c: 0.0,
            t_opt_c: 20.0,
            t_max_c: 40.0,
            c_theta: 0.7,
            n_theta: 9.0,
            fit: (18.0, 0.75),
        }
    }

    fn ts(s: &str) -> ForestTime {
        ForestTime::from_str(s).unwrap()
    }

    fn mid(s: &str) -> MemberId {
        MemberId::new(s).unwrap()
    }

    fn ctl_bitwise<'a>(cancel: &'a NeverCancel) -> KernelCtl<'a> {
        let (_, seed) = seed_root("test/bd170", 170);
        KernelCtl {
            seed,
            now: ts("2027-01-01T00:00:00.000000Z"),
            budget: WorkBudget::ZERO,
            determinism: DeterminismClass::BitwisePortable,
            cancel,
        }
    }

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32::derive("test/bd170", b"sim-world")),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32::derive("test/bd170", b"family")),
                Digest32::derive("test/bd170", b"truth"),
                Vec::new(),
                HostId::new("sim-sealer").unwrap(),
            )
            .unwrap(),
        }
    }

    fn sample_stand() -> (WorldTreeSlab, StandMeta, RecordStage) {
        let mut stage = RecordStage::with_capacity(1);
        stage.push(StagedRecord {
            rec_id: 1,
            species: SpeciesCode(131),
            origin: PackedOrigin::from_year(TreeOrigin::Planted, 2012).unwrap(),
            dbh_in: 8.5,
            ht_ft: 48.0,
            tpa: 320.0,
            cr_pct: 55,
            defect: PackedDefect(0),
            damage: PackedDamage::pack(0, 0, 0),
        });
        let slab = WorldTreeSlab::from_lists(vec![(
            ListKey {
                r: RealizationIdx(0),
                j: 0,
                stand: StandId::new("sabine-01").unwrap(),
            },
            stage,
        )])
        .unwrap();
        let meta = StandMeta {
            stand: StandId::new("sabine-01").unwrap(),
            at: ts("2027-01-01T00:00:00.000000Z"),
            site: SiteDraw {
                site_index: ClaimRef {
                    id: ClaimId(Digest32::derive("test/bd170/si", b"1")),
                    assessment: None,
                },
                site_index_ft: Known::Is(70.0),
                slope_permille: 20,
                slope_cos_aspect_permille: 10,
                slope_sin_aspect_permille: -5,
                eco_unit: Known::Is(EcoUnitCode("232Fa".to_owned())),
                fvs_sn_eco_unit: Known::Is(FvsSnEcoUnit("232".to_owned())),
            },
            dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
            history: TreatmentHistory::default(),
        };
        (slab, meta, RecordStage::new())
    }

    fn world_draw(sel: AxisSelection) -> WorldDraw {
        WorldDraw {
            r: RealizationIdx(0),
            members: sel,
            coherence: CoherenceMode::CoherentJoint,
            params: ParamVecRef(Digest32::derive("test/bd170", b"params")),
            biases: ObsBiasDraw::default(),
            spatial: None,
        }
    }

    struct DdsProbeModel<'a> {
        base_dds: f64,
        stock0: Option<&'a std::sync::atomic::AtomicU64>,
    }

    impl GrowthModel for DdsProbeModel<'_> {
        fn step(
            &self,
            ctl: &KernelCtl<'_>,
            s: &mut StandViewMut<'_>,
            w: &WorldDraw,
            ov: &StepOverride,
            env: &EnvPeriod,
            dt: Period,
        ) -> Result<StepWitness, StepRefusal> {
            self.step_with_dds(ctl, s, w, ov, env, dt, DdsChain::default())
        }

        fn partial_cycle(&self) -> Option<PartialCycleLaw> {
            Some(PartialCycleLaw::CompoundSurvivalLinearIncrements)
        }

        fn step_with_dds(
            &self,
            _ctl: &KernelCtl<'_>,
            s: &mut StandViewMut<'_>,
            _w: &WorldDraw,
            ov: &StepOverride,
            _env: &EnvPeriod,
            _dt: Period,
            dds: DdsChain,
        ) -> Result<StepWitness, StepRefusal> {
            let eff = if ov.neutralize == Some(FluxAxis::DiameterGrowth) {
                0.0
            } else {
                dds.apply(DdsIn2(self.base_dds), ov.accretion_shift).0
            };
            s.dbh_in[0] = eff as f32;
            let opening = 100.0_f64;
            let closing = opening + eff;
            if let Some(cell) = self.stock0 {
                cell.store(closing.to_bits(), std::sync::atomic::Ordering::SeqCst);
            }
            Ok(StepWitness {
                opening: ProductVec([opening, 0.0, 0.0, 0.0, 0.0, 0.0]),
                accretion: ProductVec([eff, 0.0, 0.0, 0.0, 0.0, 0.0]),
                mortality: ProductVec::ZERO,
                removals: ProductVec::ZERO,
                reclass_in: ProductVec::ZERO,
                reclass_out: ProductVec::ZERO,
                closing: ProductVec([closing, 0.0, 0.0, 0.0, 0.0, 0.0]),
            })
        }
    }

    struct MortProbeModel<'a> {
        base_mort: f64,
        stock0: &'a std::sync::atomic::AtomicU64,
    }

    impl GrowthModel for MortProbeModel<'_> {
        fn step(
            &self,
            _ctl: &KernelCtl<'_>,
            _s: &mut StandViewMut<'_>,
            _w: &WorldDraw,
            ov: &StepOverride,
            _env: &EnvPeriod,
            _dt: Period,
        ) -> Result<StepWitness, StepRefusal> {
            let mort = if ov.neutralize == Some(FluxAxis::BackgroundMortality) {
                0.0
            } else {
                StepOverride::scale_mortality(MortalityProb(self.base_mort), ov.mortality_scale).0
            };
            let opening = f64::from_bits(self.stock0.load(std::sync::atomic::Ordering::SeqCst));
            let closing = opening - mort;
            self.stock0
                .store(closing.to_bits(), std::sync::atomic::Ordering::SeqCst);
            Ok(StepWitness {
                opening: ProductVec([opening, 0.0, 0.0, 0.0, 0.0, 0.0]),
                accretion: ProductVec::ZERO,
                mortality: ProductVec([mort, 0.0, 0.0, 0.0, 0.0, 0.0]),
                removals: ProductVec::ZERO,
                reclass_in: ProductVec::ZERO,
                reclass_out: ProductVec::ZERO,
                closing: ProductVec([closing, 0.0, 0.0, 0.0, 0.0, 0.0]),
            })
        }

        fn partial_cycle(&self) -> Option<PartialCycleLaw> {
            Some(PartialCycleLaw::CompoundSurvivalLinearIncrements)
        }
    }

    #[test]
    fn stationary_climate_identity() {
        let cancel = NeverCancel;
        let ctl = ctl_bitwise(&cancel);
        let dt1 = Period::new(ts("2027-01-01T00:00:00.000000Z"), 1).unwrap();
        let card = ThreePgLiteAssumedCard::from_p8(ASSUMED_CARD_JSON).unwrap();
        let p = card.params;

        let temps = [-2.0_f32, 5.0, 18.0, 25.0, 42.0];
        let waters = [0.0_f32, 0.25, 0.5, 0.75, 1.0];

        // Build 25-point grid in a MapClimateResolver.
        let mut map = MapClimateResolver::new();
        let mut grid_refs = Vec::with_capacity(25);
        for &t in &temps {
            for &r in &waters {
                let yr = vec![ClimateYear {
                    t_mean_c: t,
                    r_theta: r,
                }];
                let cref = map.insert(yr).unwrap();
                grid_refs.push((t, r, cref));
            }
        }

        // (i) With params = None, m = 1.0 for every (T, r_theta) on the 25-point grid.
        let unset = ThreePgLite::unset(Box::new(map.clone()));
        let dg = DdsProbeModel {
            base_dds: 14.375,
            stock0: None,
        };
        let sel_with_clim = AxisSelection::new(vec![
            (FluxAxis::DiameterGrowth, mid("dg")),
            (FluxAxis::Climate, three_pg_lite_member_id()),
        ])
        .unwrap();
        let sel_no_clim = AxisSelection::new(vec![(FluxAxis::DiameterGrowth, mid("dg"))]).unwrap();
        let w_with = world_draw(sel_with_clim);
        let w_none = world_draw(sel_no_clim);

        let mut models_unset: BTreeMap<MemberId, &dyn GrowthModel> = BTreeMap::new();
        models_unset.insert(mid("dg"), &dg);
        models_unset.insert(three_pg_lite_member_id(), &unset);

        for &(_, _, cref) in &grid_refs {
            let env = EnvPeriod {
                period: dt1,
                climate: cref,
            };
            let (mut slab_a, mut meta_a, mut st_a) = sample_stand();
            let (mut slab_b, mut meta_b, mut st_b) = sample_stand();
            let m_val = {
                let v = slab_a.stand_view_mut(0, &mut meta_a, &mut st_a).unwrap();
                unset
                    .climate_multiplier(&ctl, &v, &w_with, &StepOverride::default(), &env, dt1)
                    .unwrap()
                    .unwrap()
            };
            assert_eq!(m_val.to_bits(), 1.0_f64.to_bits());

            // (iv) Full step DDS equals DDS without a Climate member, bit-for-bit, in (i).
            let wit_with = {
                let mut v = slab_a.stand_view_mut(0, &mut meta_a, &mut st_a).unwrap();
                step_selection(
                    &models_unset,
                    &ctl,
                    &mut v,
                    &w_with,
                    &StepOverride::default(),
                    &env,
                    dt1,
                    SelectionContext::default(),
                )
                .unwrap()
            };
            let wit_none = {
                let mut v = slab_b.stand_view_mut(0, &mut meta_b, &mut st_b).unwrap();
                step_selection(
                    &models_unset,
                    &ctl,
                    &mut v,
                    &w_none,
                    &StepOverride::default(),
                    &env,
                    dt1,
                    SelectionContext::default(),
                )
                .unwrap()
            };
            assert_eq!(
                wit_with.accretion.0[0].to_bits(),
                wit_none.accretion.0[0].to_bits()
            );
        }

        // (ii) With Assumed test card, m at the calibration climate (T_fit, r_fit) is bit-exact 1.0.
        let stat_res = StationaryClimateResolver::from_params(&p).unwrap();
        for years_n in 1u8..=5 {
            let dt = Period::new(ts("2027-01-01T00:00:00.000000Z"), years_n).unwrap();
            let cref = stat_res.expected_ref(dt).unwrap();
            let env = EnvPeriod {
                period: dt,
                climate: cref,
            };
            let model =
                ThreePgLite::from_assumed_card(&card, &sim_world(), Box::new(stat_res)).unwrap();
            let (mut slab, mut meta, mut st) = sample_stand();
            let v = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
            let m_fit = model
                .climate_multiplier(&ctl, &v, &w_with, &StepOverride::default(), &env, dt)
                .unwrap()
                .unwrap();
            assert_eq!(m_fit.to_bits(), 1.0_f64.to_bits());
        }

        // (iii) With neutralize = Some(FluxAxis::Climate), m = 1.0 for every grid point and
        // (iv) DDS equals DDS without a Climate member bit-for-bit.
        let active =
            ThreePgLite::from_assumed_card(&card, &sim_world(), Box::new(map)).unwrap();
        let mut models_active: BTreeMap<MemberId, &dyn GrowthModel> = BTreeMap::new();
        models_active.insert(mid("dg"), &dg);
        models_active.insert(three_pg_lite_member_id(), &active);

        let ov_neut = StepOverride {
            neutralize: Some(FluxAxis::Climate),
            ..StepOverride::default()
        };
        for &(t, r, cref) in &grid_refs {
            let yr = [ClimateYear {
                t_mean_c: t,
                r_theta: r,
            }];
            assert_eq!(multiplier(&p, &yr, &ov_neut).to_bits(), 1.0_f64.to_bits());
            let env = EnvPeriod {
                period: dt1,
                climate: cref,
            };
            let (mut slab_a, mut meta_a, mut st_a) = sample_stand();
            let (mut slab_b, mut meta_b, mut st_b) = sample_stand();
            let wit_with = {
                let mut v = slab_a.stand_view_mut(0, &mut meta_a, &mut st_a).unwrap();
                step_selection(
                    &models_active,
                    &ctl,
                    &mut v,
                    &w_with,
                    &ov_neut,
                    &env,
                    dt1,
                    SelectionContext::default(),
                )
                .unwrap()
            };
            let wit_none = {
                let mut v = slab_b.stand_view_mut(0, &mut meta_b, &mut st_b).unwrap();
                step_selection(
                    &models_active,
                    &ctl,
                    &mut v,
                    &w_none,
                    &StepOverride::default(),
                    &env,
                    dt1,
                    SelectionContext::default(),
                )
                .unwrap()
            };
            assert_eq!(
                wit_with.accretion.0[0].to_bits(),
                wit_none.accretion.0[0].to_bits()
            );
        }
    }

    #[test]
    fn monotone_water_stress_response() {
        let p = test_params();
        let ov = StepOverride::default();

        // 1,001 points of [0, 1]: f_theta non-decreasing, f_theta(1) == 1.0, m non-decreasing,
        // and drier year never raises DDS.
        let mut prev_f = -1.0_f64;
        let mut prev_m = -1.0_f64;
        let base_dds = 16.5_f64;
        let mut prev_dds = -1.0_f64;

        for i in 0u32..=1000 {
            let r = f64::from(i) / 1000.0;
            let ft = f_theta(&p, RelSoilWater(r));
            assert!(ft.is_finite() && (0.0..=1.0).contains(&ft));
            assert!(ft >= prev_f, "f_theta dropped at i={i}: {ft} < {prev_f}");
            prev_f = ft;

            let yr = [ClimateYear {
                t_mean_c: 18.0,
                r_theta: r as f32,
            }];
            let m = multiplier(&p, &yr, &ov);
            assert!(m.is_finite() && m >= 0.0);
            assert!(m >= prev_m, "m dropped at i={i}: {m} < {prev_m}");
            prev_m = m;

            let dds = DdsChain { f: 1.0, m }
                .apply(DdsIn2(base_dds), Ratio::ONE)
                .0;
            assert!(dds >= prev_dds, "drier year raised DDS at i={i}");
            prev_dds = dds;
        }
        assert_eq!(f_theta(&p, RelSoilWater(1.0)).to_bits(), 1.0_f64.to_bits());

        // Property variant: 256 Philox cases drawing c_theta in (0, 2], n_theta in (0, 10],
        // and ordered pairs r_1 <= r_2 in [0, 1].
        let (_, key) = seed_root("test/bd170/monotone-water", 170_256);
        let to_unit = |w: u32| (f64::from(w) + 0.5) / 4_294_967_296.0;
        let key2 = [key.seed as u32, (key.seed >> 32) as u32];
        for case in 0u32..256 {
            let words = philox4x32_10([case, 0, key.kernel, key.tile], key2);
            let c_theta = 1.0e-3 + to_unit(words[0]) * (2.0 - 1.0e-3);
            let n_theta = 1.0e-3 + to_unit(words[1]) * (10.0 - 1.0e-3);
            let u1 = to_unit(words[2]);
            let u2 = to_unit(words[3]);
            let (r_lo, r_hi) = if u1 <= u2 { (u1, u2) } else { (u2, u1) };
            let pp = ThreePgLiteParams {
                c_theta,
                n_theta,
                ..p
            };
            let v_lo = f_theta(&pp, RelSoilWater(r_lo));
            let v_hi = f_theta(&pp, RelSoilWater(r_hi));
            assert!(
                v_lo <= v_hi,
                "case {case}: f_theta({r_lo})={v_lo} > f_theta({r_hi})={v_hi} (c={c_theta}, n={n_theta})"
            );
            assert_eq!(f_theta(&pp, RelSoilWater(1.0)).to_bits(), 1.0_f64.to_bits());
        }
    }

    #[test]
    fn climate_flip_hook() {
        let cancel = NeverCancel;
        let ctl = ctl_bitwise(&cancel);
        let dt1 = Period::new(ts("2027-01-01T00:00:00.000000Z"), 1).unwrap();
        let card = ThreePgLiteAssumedCard::from_p8(ASSUMED_CARD_JSON).unwrap();

        // Pick a climate draw with m != 1.0 (drier + warmer than fit (18.0, 0.75)).
        let stressed = vec![ClimateYear {
            t_mean_c: 26.0,
            r_theta: 0.35,
        }];
        let mut map = MapClimateResolver::new();
        let cref = map.insert(stressed.clone()).unwrap();
        let env = EnvPeriod {
            period: dt1,
            climate: cref,
        };
        let clim = ThreePgLite::from_assumed_card(&card, &sim_world(), Box::new(map)).unwrap();
        let base_dds = 13.75_f64;
        let stock0 = std::sync::atomic::AtomicU64::new(100.0_f64.to_bits());
        let dg = DdsProbeModel {
            base_dds,
            stock0: Some(&stock0),
        };
        let bm = MortProbeModel {
            base_mort: 0.12,
            stock0: &stock0,
        };

        let m_expected = multiplier(&card.params, &stressed, &StepOverride::default());
        assert_ne!(m_expected.to_bits(), 1.0_f64.to_bits());

        let mut models: BTreeMap<MemberId, &dyn GrowthModel> = BTreeMap::new();
        models.insert(mid("dg"), &dg);
        models.insert(mid("bm"), &bm);
        models.insert(three_pg_lite_member_id(), &clim);

        let sel = AxisSelection::new(vec![
            (FluxAxis::DiameterGrowth, mid("dg")),
            (FluxAxis::BackgroundMortality, mid("bm")),
            (FluxAxis::Climate, three_pg_lite_member_id()),
        ])
        .unwrap();
        let w = world_draw(sel);

        // With active Climate member at m != 1 and a = 1.5, final DDS == 1.5 * (m * DDS_0)
        // bit-for-bit, and climate_multiplier's own m does not change with a.
        let a_15 = Ratio::new(3, 2).unwrap();
        let ov_a = StepOverride {
            accretion_shift: a_15,
            ..StepOverride::default()
        };
        let (mut slab_a, mut meta_a, mut st_a) = sample_stand();
        let m_under_a = {
            let v = slab_a.stand_view_mut(0, &mut meta_a, &mut st_a).unwrap();
            clim.climate_multiplier(&ctl, &v, &w, &ov_a, &env, dt1)
                .unwrap()
                .unwrap()
        };
        assert_eq!(m_under_a.to_bits(), m_expected.to_bits());

        let wit_a = {
            let mut v = slab_a.stand_view_mut(0, &mut meta_a, &mut st_a).unwrap();
            step_selection(
                &models,
                &ctl,
                &mut v,
                &w,
                &ov_a,
                &env,
                dt1,
                SelectionContext::default(),
            )
            .unwrap()
        };
        let expected_dds = 1.5_f64 * (m_expected * base_dds);
        assert_eq!(wit_a.accretion.0[0].to_bits(), expected_dds.to_bits());

        // Under neutralize(Climate) and a = 1.5, final DDS == 1.5 * DDS_0 (a stays in force).
        let ov_neut_a = StepOverride {
            neutralize: Some(FluxAxis::Climate),
            accretion_shift: a_15,
            ..StepOverride::default()
        };
        let (mut slab_n, mut meta_n, mut st_n) = sample_stand();
        let wit_neut = {
            let mut v = slab_n.stand_view_mut(0, &mut meta_n, &mut st_n).unwrap();
            step_selection(
                &models,
                &ctl,
                &mut v,
                &w,
                &ov_neut_a,
                &env,
                dt1,
                SelectionContext::default(),
            )
            .unwrap()
        };
        assert_eq!(
            wit_neut.accretion.0[0].to_bits(),
            (1.5_f64 * base_dds).to_bits()
        );

        // With mortality_scale k = 2, the Climate member changes no mortality value.
        let k_2 = Ratio::new(2, 1).unwrap();
        let ov_k = StepOverride {
            mortality_scale: k_2,
            ..StepOverride::default()
        };
        let (mut slab_k1, mut meta_k1, mut st_k1) = sample_stand();
        let wit_k_with_clim = {
            let mut v = slab_k1.stand_view_mut(0, &mut meta_k1, &mut st_k1).unwrap();
            step_selection(
                &models,
                &ctl,
                &mut v,
                &w,
                &ov_k,
                &env,
                dt1,
                SelectionContext::default(),
            )
            .unwrap()
        };
        let sel_no_clim = AxisSelection::new(vec![
            (FluxAxis::DiameterGrowth, mid("dg")),
            (FluxAxis::BackgroundMortality, mid("bm")),
        ])
        .unwrap();
        let (mut slab_k2, mut meta_k2, mut st_k2) = sample_stand();
        let wit_k_no_clim = {
            let mut v = slab_k2.stand_view_mut(0, &mut meta_k2, &mut st_k2).unwrap();
            step_selection(
                &models,
                &ctl,
                &mut v,
                &world_draw(sel_no_clim),
                &ov_k,
                &env,
                dt1,
                SelectionContext::default(),
            )
            .unwrap()
        };
        assert_eq!(
            wit_k_with_clim.mortality.0[0].to_bits(),
            wit_k_no_clim.mortality.0[0].to_bits()
        );

        // a = k = 1/1 is bit-identical to StepOverride::default().
        let ov_one = StepOverride {
            neutralize: None,
            response_at: Vec::new(),
            mortality_scale: Ratio::new(1, 1).unwrap(),
            accretion_shift: Ratio::new(1, 1).unwrap(),
        };
        let (mut s1, mut m1, mut r1) = sample_stand();
        let (mut s2, mut m2, mut r2) = sample_stand();
        let w1 = {
            let mut v = s1.stand_view_mut(0, &mut m1, &mut r1).unwrap();
            step_selection(
                &models,
                &ctl,
                &mut v,
                &w,
                &ov_one,
                &env,
                dt1,
                SelectionContext::default(),
            )
            .unwrap()
        };
        let w2 = {
            let mut v = s2.stand_view_mut(0, &mut m2, &mut r2).unwrap();
            step_selection(
                &models,
                &ctl,
                &mut v,
                &w,
                &StepOverride::default(),
                &env,
                dt1,
                SelectionContext::default(),
            )
            .unwrap()
        };
        assert_eq!(w1.accretion.0[0].to_bits(), w2.accretion.0[0].to_bits());
        assert_eq!(w1.mortality.0[0].to_bits(), w2.mortality.0[0].to_bits());
        assert_eq!(w1.closing.0[0].to_bits(), w2.closing.0[0].to_bits());
    }

    #[test]
    fn f_t_zero_outside_range() {
        let p = test_params();
        assert_eq!(f_t(&p, TempCelsius(p.t_min_c - 1.0)).to_bits(), 0.0_f64.to_bits());
        assert_eq!(f_t(&p, TempCelsius(p.t_max_c + 1.0)).to_bits(), 0.0_f64.to_bits());
        assert_eq!(f_t(&p, TempCelsius(p.t_min_c - 0.1)).to_bits(), 0.0_f64.to_bits());
        assert_eq!(f_t(&p, TempCelsius(p.t_max_c + 0.1)).to_bits(), 0.0_f64.to_bits());
        assert_eq!(f_t(&p, TempCelsius(p.t_min_c)).to_bits(), 0.0_f64.to_bits());
        assert_eq!(f_t(&p, TempCelsius(p.t_max_c)).to_bits(), 0.0_f64.to_bits());
        assert_eq!(f_t(&p, TempCelsius(p.t_opt_c)).to_bits(), 1.0_f64.to_bits());

        // Inside (T_min, T_max): exact unclamped Landsberg-Waring formula.
        for t in [2.5_f64, 10.0, 18.0, 27.5, 38.0] {
            let expected = ((t - p.t_min_c) / (p.t_opt_c - p.t_min_c))
                * det::pow(
                    (p.t_max_c - t) / (p.t_max_c - p.t_opt_c),
                    (p.t_max_c - p.t_opt_c) / (p.t_opt_c - p.t_min_c),
                );
            assert_eq!(f_t(&p, TempCelsius(t)).to_bits(), expected.to_bits());
        }
    }

    #[test]
    fn climate_out_of_box_g_vbox() {
        let cancel = NeverCancel;
        let ctl = ctl_bitwise(&cancel);
        let dt1 = Period::new(ts("2027-01-01T00:00:00.000000Z"), 1).unwrap();
        let card = ThreePgLiteAssumedCard::from_p8(ASSUMED_CARD_JSON).unwrap();

        // Extreme temperature inside (T_min, T_max) + outside-range temperature, paired with a
        // climate class outside M-FVS-SN's ClimateClassSet ("gulf-south-humid").
        let years = vec![ClimateYear {
            t_mean_c: 35.0,
            r_theta: 0.6,
        }];
        let mut map = MapClimateResolver::new();
        let cref = map.insert(years.clone()).unwrap();
        let env = EnvPeriod {
            period: dt1,
            climate: cref,
        };
        let model = ThreePgLite::from_assumed_card(&card, &sim_world(), Box::new(map)).unwrap();
        let (mut slab, mut meta, mut st) = sample_stand();
        let v = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
        let out_metrics = stand_metrics_from_view(
            &v,
            "fs1:loblolly-planted-coastal-plain",
            "boreal-subarctic",
        );

        // With box enabled: refuses OutsideValidity { axis: Climate, member } and counts out of box.
        let sel = AxisSelection::new(vec![(FluxAxis::Climate, three_pg_lite_member_id())]).unwrap();
        let w = world_draw(sel);
        let err = model
            .evaluate_checked(
                &ctl,
                &v,
                &w,
                &StepOverride::default(),
                &env,
                Some(&out_metrics),
            )
            .unwrap_err();
        assert_eq!(
            err,
            StepRefusal::OutsideValidity {
                axis: FluxAxis::Climate,
                member: three_pg_lite_member_id(),
            }
        );

        let mut counts = BTreeMap::new();
        counts.insert(three_pg_lite_member_id(), 1);
        let report = ValidityReport::from_counts(counts, 1).unwrap();
        assert_eq!(report.out, vec![(three_pg_lite_member_id(), 1)]);
        assert_eq!(report.out_share, Ratio::ONE);

        // axis_support also refuses FFOREST-REF-700 when climate class is out of box.
        let (_, card_ref) = card.to_p8_and_ref().unwrap();
        let members = fs1_climate_members(&card.validity, card_ref);
        let sup_err = axis_support(FluxAxis::Climate, &members, &v.meta.site, &out_metrics)
            .expect_err("out-of-box climate class refuses 700");
        assert_eq!(sup_err.code(), REF_700);

        // With box disabled: steps and T is never clamped.
        let m_unclamped = model
            .evaluate_checked(&ctl, &v, &w, &StepOverride::default(), &env, None)
            .unwrap()
            .unwrap();
        let expected = multiplier(&card.params, &years, &StepOverride::default());
        assert_eq!(m_unclamped.to_bits(), expected.to_bits());
        assert!(m_unclamped > 0.0 && m_unclamped != 1.0);
    }

    #[test]
    fn invalid_fit_denominator_refused_700() {
        // Fixture bad_fit.json has T_fit = -5 outside [0, 40] -> (f_T * f_theta)_fit = 0 -> 700.
        let err = ThreePgLiteAssumedCard::from_p8(BAD_FIT_CARD_JSON)
            .expect_err("bad_fit.json must refuse 700");
        assert_eq!(err.code(), REF_700);
        assert_eq!(err.exit().0, 3);

        // Direct parameter cases: T_fit outside [T_min, T_max], T_opt <= T_min, T_max <= T_opt,
        // non-positive c_theta/n_theta, non-finite fit, and out-of-range r_fit.
        let base = test_params();
        let bad_cases = [
            ThreePgLiteParams {
                fit: (-1.0, 0.75),
                ..base
            },
            ThreePgLiteParams {
                fit: (40.0, 0.75),
                ..base
            },
            ThreePgLiteParams {
                t_opt_c: 0.0,
                ..base
            },
            ThreePgLiteParams {
                t_opt_c: -5.0,
                ..base
            },
            ThreePgLiteParams {
                t_max_c: 20.0,
                ..base
            },
            ThreePgLiteParams {
                c_theta: 0.0,
                ..base
            },
            ThreePgLiteParams {
                n_theta: -1.0,
                ..base
            },
            ThreePgLiteParams {
                fit: (f64::NAN, 0.75),
                ..base
            },
            ThreePgLiteParams {
                fit: (18.0, 1.25),
                ..base
            },
        ];
        for (idx, bad) in bad_cases.iter().enumerate() {
            let r = bad
                .validate()
                .expect_err(&format!("case {idx} must refuse 700"));
            assert_eq!(r.code(), REF_700, "case {idx} code");
            assert_eq!(r.exit().0, 3, "case {idx} exit");
            let r2 = ThreePgLite::with_params(
                *bad,
                Box::new(StationaryClimateResolver::new(ClimateYear {
                    t_mean_c: 18.0,
                    r_theta: 0.75,
                }).unwrap()),
            )
            .err()
            .expect("with_params must refuse 700 before any step runs");
            assert_eq!(r2.code(), REF_700);
        }

        // Assumed card outside WorldKind::Sim also refuses 700 (OPEN-GROW-3).
        let card = ThreePgLiteAssumedCard::from_p8(ASSUMED_CARD_JSON).unwrap();
        let real_world = WorldKind::Real {
            tenant: TenantId::new("owner-a").unwrap(),
        };
        let stat = StationaryClimateResolver::from_params(&card.params).unwrap();
        let r_real = ThreePgLite::from_assumed_card(&card, &real_world, Box::new(stat))
            .err()
            .expect("Assumed card in Real world must refuse 700");
        assert_eq!(r_real.code(), REF_700);
        assert_eq!(r_real.exit().0, 3);
    }

    #[test]
    fn unset_params_m_one() {
        let cancel = NeverCancel;
        let ctl = ctl_bitwise(&cancel);
        let mut map = MapClimateResolver::new();
        let slices = vec![
            vec![ClimateYear {
                t_mean_c: -10.0,
                r_theta: 0.0,
            }],
            vec![
                ClimateYear {
                    t_mean_c: 12.0,
                    r_theta: 0.2,
                },
                ClimateYear {
                    t_mean_c: 35.0,
                    r_theta: 0.9,
                },
                ClimateYear {
                    t_mean_c: 45.0,
                    r_theta: 0.1,
                },
            ],
            vec![
                ClimateYear {
                    t_mean_c: 20.0,
                    r_theta: 1.0,
                };
                5
            ],
        ];
        let mut refs = Vec::new();
        for s in slices {
            let len = u8::try_from(s.len()).unwrap();
            refs.push((len, map.insert(s).unwrap()));
        }
        let model = ThreePgLite::unset(Box::new(map));
        assert!(model.params().is_none());

        let sel = AxisSelection::new(vec![(FluxAxis::Climate, three_pg_lite_member_id())]).unwrap();
        let w = world_draw(sel);
        let (mut slab, mut meta, mut st) = sample_stand();
        let v = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
        for (years, cref) in refs {
            let dt = Period::new(ts("2027-01-01T00:00:00.000000Z"), years).unwrap();
            let env = EnvPeriod {
                period: dt,
                climate: cref,
            };
            let m = model
                .climate_multiplier(&ctl, &v, &w, &StepOverride::default(), &env, dt)
                .unwrap()
                .unwrap();
            assert_eq!(m.to_bits(), 1.0_f64.to_bits());
        }
    }

    #[test]
    fn climate_year_slice_resolution() {
        let cancel = NeverCancel;
        let ctl = ctl_bitwise(&cancel);
        let card = ThreePgLiteAssumedCard::from_p8(ASSUMED_CARD_JSON).unwrap();
        let stat = StationaryClimateResolver::from_params(&card.params).unwrap();
        let dt5 = Period::new(ts("2027-01-01T00:00:00.000000Z"), 5).unwrap();
        let good_ref = stat.expected_ref(dt5).unwrap();

        // Matching digest returns one ClimateYear per year with calibration-period values.
        let resolved = stat.resolve(&good_ref, dt5).unwrap();
        assert_eq!(resolved.len(), 5);
        for y in &resolved {
            assert_eq!(y.t_mean_c, card.params.fit.0 as f32);
            assert_eq!(y.r_theta, card.params.fit.1 as f32);
        }

        // Digest mismatch returns Some(Err(218)) from climate_multiplier AND step_selection
        // returns that 218 Refusal unchanged, leaving slab byte-identical.
        let bad_ref = ClimateDrawRef(Digest32::derive("test/bd170/wrong", b"mismatch"));
        assert_ne!(bad_ref, good_ref);
        let env_bad = EnvPeriod {
            period: dt5,
            climate: bad_ref,
        };
        let clim = ThreePgLite::from_assumed_card(&card, &sim_world(), Box::new(stat)).unwrap();
        let dg = DdsProbeModel {
            base_dds: 10.0,
            stock0: None,
        };
        let mut models: BTreeMap<MemberId, &dyn GrowthModel> = BTreeMap::new();
        models.insert(mid("dg"), &dg);
        models.insert(three_pg_lite_member_id(), &clim);
        let sel = AxisSelection::new(vec![
            (FluxAxis::DiameterGrowth, mid("dg")),
            (FluxAxis::Climate, three_pg_lite_member_id()),
        ])
        .unwrap();
        let w = world_draw(sel);

        let (mut slab, mut meta, mut st) = sample_stand();
        let digest_before = slab.digest_v1().unwrap();
        {
            let v = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
            let res = clim
                .climate_multiplier(&ctl, &v, &w, &StepOverride::default(), &env_bad, dt5)
                .expect("climate_multiplier returns Some");
            let err = res.expect_err("digest mismatch refuses 218");
            assert_eq!(err.code(), REF_218);
            assert_eq!(err.exit().0, 8);
        }
        {
            let mut v = slab.stand_view_mut(0, &mut meta, &mut st).unwrap();
            let err = step_selection(
                &models,
                &ctl,
                &mut v,
                &w,
                &StepOverride::default(),
                &env_bad,
                dt5,
                SelectionContext::default(),
            )
            .expect_err("step_selection propagates 218 unchanged");
            assert_eq!(err.code(), REF_218);
            assert_eq!(err.exit().0, 8);
        }
        assert_eq!(slab.digest_v1().unwrap(), digest_before);
    }

    #[test]
    fn registered_as_fs1_climate_member() {
        let card = ThreePgLiteAssumedCard::from_p8(ASSUMED_CARD_JSON).unwrap();
        let (_, card_ref) = card.to_p8_and_ref().unwrap();
        let m_fvs_sn_box = m_fvs_sn_reference_validity();
        assert_eq!(card.validity, m_fvs_sn_box);

        let mut registry = Vec::new();
        register_fs1_climate_axis(&mut registry, &m_fvs_sn_box, card_ref);

        let climate_members: Vec<&AxisMember> = registry
            .iter()
            .filter(|m| m.axis == FluxAxis::Climate)
            .collect();
        assert_eq!(climate_members.len(), 2);

        let pg = climate_members
            .iter()
            .find(|m| m.id == three_pg_lite_member_id())
            .expect("3PG-LITE/Climate registered");
        assert_eq!(pg.axis, FluxAxis::Climate);
        assert_eq!(pg.form, FormLineage::ProcessPhysiology);
        assert_eq!(pg.data, DataLineage::None);
        assert_eq!(pg.evidence, EvidenceClass::Assumed);
        assert_eq!(pg.validity, m_fvs_sn_box);
        assert_eq!(pg.validity.climate, m_fvs_sn_box.climate);
        assert_eq!(pg.card, card_ref);
    }

    #[test]
    fn stationary_member_registered() {
        let cancel = NeverCancel;
        let ctl = ctl_bitwise(&cancel);
        let card = ThreePgLiteAssumedCard::from_p8(ASSUMED_CARD_JSON).unwrap();
        let (_, card_ref) = card.to_p8_and_ref().unwrap();
        let m_fvs_sn_box = m_fvs_sn_reference_validity();

        let mut registry = Vec::new();
        register_fs1_climate_axis(&mut registry, &m_fvs_sn_box, card_ref);

        let stat_meta = registry
            .iter()
            .find(|m| m.axis == FluxAxis::Climate && m.id == stationary_climate_member_id())
            .expect("Climate/stationary registered");
        assert_eq!(
            stat_meta.form,
            FormLineage::FvsLift {
                variant: Variant("SN".to_owned()),
            }
        );
        assert_eq!(stat_meta.data, DataLineage::None);
        assert_eq!(stat_meta.validity, m_fvs_sn_box);
        assert_eq!(stat_meta.card, card_ref);
        assert_eq!(stat_meta.evidence, EvidenceClass::Assumed);

        // climate_multiplier returns exactly 1.0 for every slice, and DDS under it equals DDS
        // with no Climate member bit-for-bit.
        let stat_model = StationaryClimate;
        let dg = DdsProbeModel {
            base_dds: 11.25,
            stock0: None,
        };
        let mut models: BTreeMap<MemberId, &dyn GrowthModel> = BTreeMap::new();
        models.insert(mid("dg"), &dg);
        models.insert(stationary_climate_member_id(), &stat_model);

        let dt = Period::new(ts("2027-01-01T00:00:00.000000Z"), 3).unwrap();
        let env = EnvPeriod {
            period: dt,
            climate: ClimateDrawRef(Digest32::derive("test/bd170/any", b"arbitrary-draw")),
        };
        let sel_stat = AxisSelection::new(vec![
            (FluxAxis::DiameterGrowth, mid("dg")),
            (FluxAxis::Climate, stationary_climate_member_id()),
        ])
        .unwrap();
        let sel_none = AxisSelection::new(vec![(FluxAxis::DiameterGrowth, mid("dg"))]).unwrap();
        let w_stat = world_draw(sel_stat);
        let w_none = world_draw(sel_none);

        let (mut slab_s, mut meta_s, mut st_s) = sample_stand();
        let (mut slab_n, mut meta_n, mut st_n) = sample_stand();
        {
            let v = slab_s.stand_view_mut(0, &mut meta_s, &mut st_s).unwrap();
            let m = stat_model
                .climate_multiplier(&ctl, &v, &w_stat, &StepOverride::default(), &env, dt)
                .unwrap()
                .unwrap();
            assert_eq!(m.to_bits(), 1.0_f64.to_bits());
        }
        let wit_stat = {
            let mut v = slab_s.stand_view_mut(0, &mut meta_s, &mut st_s).unwrap();
            step_selection(
                &models,
                &ctl,
                &mut v,
                &w_stat,
                &StepOverride::default(),
                &env,
                dt,
                SelectionContext {
                    stationary_climate: Some(&stationary_climate_member_id()),
                    ..SelectionContext::default()
                },
            )
            .unwrap()
        };
        let wit_none = {
            let mut v = slab_n.stand_view_mut(0, &mut meta_n, &mut st_n).unwrap();
            step_selection(
                &models,
                &ctl,
                &mut v,
                &w_none,
                &StepOverride::default(),
                &env,
                dt,
                SelectionContext::default(),
            )
            .unwrap()
        };
        assert_eq!(
            wit_stat.accretion.0[0].to_bits(),
            wit_none.accretion.0[0].to_bits()
        );
    }

    #[test]
    fn provenance_header_line() {
        let first_line = MOD_SOURCE.lines().next().expect("non-empty mod.rs");
        assert_eq!(first_line, PROVENANCE_HEADER);
        assert!(first_line.contains("PROVENANCE.md"));
    }

    #[test]
    fn owned_axes_only() {
        let p = test_params();
        let yr = [ClimateYear {
            t_mean_c: 24.0,
            r_theta: 0.45,
        }];
        let base_m = multiplier(&p, &yr, &StepOverride::default());
        assert_ne!(base_m.to_bits(), 1.0_f64.to_bits());

        for axis in FluxAxis::ALL {
            if axis == FluxAxis::Climate {
                continue;
            }
            let ov = StepOverride {
                neutralize: Some(axis),
                response_at: vec![
                    (TreatmentKind::FertilizeNP, Ratio::new(3, 4).unwrap()),
                    (TreatmentKind::Thin, Ratio::new(1, 4).unwrap()),
                ],
                mortality_scale: Ratio::new(5, 2).unwrap(),
                accretion_shift: Ratio::new(7, 4).unwrap(),
            };
            let m = multiplier(&p, &yr, &ov);
            assert_eq!(
                m.to_bits(),
                base_m.to_bits(),
                "non-Climate override on {axis:?} changed m"
            );
        }
    }

    #[test]
    fn no_r3pg_provenance() {
        assert!(PROVENANCE_MD.contains("no r3PG code read or copied"));
        assert!(PROVENANCE_MD.contains("Landsberg"));
        assert!(PROVENANCE_MD.contains("Author:"));
        assert_eq!(MOD_SOURCE.lines().next().unwrap(), PROVENANCE_HEADER);

        for (name, content) in [
            ("Cargo.lock", MAIN_CARGO_LOCK),
            ("ingest/Cargo.lock", INGEST_CARGO_LOCK),
            ("registries/allowlist.toml", ALLOWLIST_TOML),
        ] {
            let lower = content.to_ascii_lowercase();
            assert!(
                !lower.contains("\"r3pg\"") && !lower.contains("name = \"r3pg"),
                "GPL package r3PG found in {name}"
            );
        }
    }

    #[test]
    fn bitwise_portable() {
        let card = ThreePgLiteAssumedCard::from_p8(ASSUMED_CARD_JSON).unwrap();
        let observed = grid_digest_v1(&card.params).unwrap().to_hex();
        let expected = GOLDEN_GRID_DIGEST.trim();
        assert_eq!(
            observed, expected,
            "3-PG-lite 1,000-point grid digest drifted from committed golden"
        );
    }
}
