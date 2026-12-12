//! Certified paired growth regime contrast (`BD-163`, §14.4–§14.5, `ADR-GROW-02`,
//! `ADR-GROW-04`, `ADR-GROW-07`, `ADR-GROW-13`, `INV-GROW-1`, `-3`, `-4`, `-5`, `-10`, `-16`,
//! `G-LINEAGE`, `G-HCAL`, `G-VBOX`, §27.11 growth detectors, `B3D-WP-05a-17`, `-18`, `-32`,
//! `-80`, `-83`, `-86..95`, `-106`, `-107`).
//!
//! Strictly pure K1 (`INV-CX-1`, `INV-GROW-16`): names no price or carbon-protocol type and adds
//! no edge onto `fforest-market`, `fforest-carbon`, or higher crates. Valued contrasts supply an
//! opaque [`ContrastEvaluator`] whose [`EvaluatorId`] digest enters [`RegimeContrast`] and its
//! [`RegimeContrastRef`]. Physical flux decomposition, mechanism axes, and `out_of_box_value`
//! remain physical (canonical `Cubic` when currency is `Evaluated` or `ProductEnvelope`).
//!
//! All reductions run in strictly ascending `r` order, canonical raw UTF-8 `StandId` byte order,
//! and fixed discriminant/product order with zero `HashMap` iteration (`BitwisePortable`). All
//! `pub fn` bare-float inputs are wrapped in typed newtypes (`INV-UNIT-1`).

use super::belief::RealizationSet;
pub use super::draws::{ContrastVerdict, ConvergenceAxis};
use super::draws::{evaluate_boundary_convergence, identity_key};
use crate::cards::{GrowthValidity, TreatmentKind};
use crate::families::{
    AxisMember, CoherenceMode, DataLineage, FluxAxis, FormLineage, GrowthModel, StepOverride,
    StepRefusal, ValidityReport, WorldDraw, paired_validity,
};
use crate::state::{
    ContentHash, EnvPeriod, PRODUCTS, ProductVec, StandView, StepWitness, TreatmentHistory, Weight,
    WorldTreeSlab, binary64,
};
use fforest_claim::claim::{CalibrationFlag, NotCalibReason};
use fforest_core::canonical::{self, Canonical, Value, obj, unit_variant, variant};
use fforest_core::data_contract::StateCode;
use fforest_core::ids::{
    Digest32, EvaluatorId, MemberId, ProductEnvelopeRef, RealizationIdx, RealizationSetId,
    RegimeContrastRef, RegimeId, RoundingSiteId, SpecHash, StandId, VintageSplitId,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop, WorkMeter};
use fforest_core::money::wide::{WideFrac, WideInt, WorkBudget as WideWorkBudget};
use fforest_core::money::{RoundingInput, RoundingRecord, RoundingRule};
use fforest_core::rand;
use fforest_core::refusal::{REF_109, REF_218, REF_242, REF_700, REF_703, REF_708, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{
    CardBinding, CardBook, ConversionCard, ExactQty, FlipBound, Known, MeasUnit, MeasurandId,
    MeasuredQty, NotStated, ProductClass, Ratio, UnitRegistry, UnknownWhy, apply_card,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// BLAKE3 `derive_key` context for [`RegimeContrast::by_r`] (`B3D-WP-05a-92`).
pub const CONTRAST_BY_R_DOMAIN: &str = "FMT-BELIEF-1/contrast-by-r";
/// BLAKE3 `derive_key` context for [`RegimeContrastRef`] (`B3D-WP-05a-92`).
pub const CONTRAST_DOMAIN: &str = "FMT-BELIEF-1/contrast";
/// `RoundingSiteId` grammar tag for [`RegimeContrast::out_of_box_value`] (`B3D-WP-05a-80`).
pub const OOB_ROUNDING_SITE: &str = "growth.contrast.oob";
/// Fixed decimal scale for `out_of_box_value` (`B3D-WP-05a-80`, HalfEven).
pub const OOB_ROUNDING_SCALE: u8 = 6;
/// Fixed denominator for quantized 14-axis physical flux shares (`INV-GROW-10`).
pub const FLUX_DENOMINATOR: u64 = 10_000;
/// Minimum quantized flux share numerator (`500 / 10_000 = 1/20`) for mechanism-axis admission.
pub const FLUX_ADMIT_TICKS: i64 = 500;
/// Maximum response-card bands evaluated simultaneously by [`rule4_enclosure`] (`ADR-GROW-04`).
pub const MAX_RULE4_BANDS: usize = 8;

const WIDE_BUDGET_LIMIT: u64 = 2_000_000;
const TWO_POW_64_U128: u128 = 1_u128 << 64;

/// Non-negative physical flux magnitude `F_alpha` for [`quantize_flux_shares`] (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FluxMagnitude(pub f64);

/// Physical out-of-box paired delta passed to [`quantize_oob_half_even_scale6`] (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OobPhysicalValue(pub f64);

pub(super) fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

pub(super) fn ref_700(locator: &str) -> Refusal {
    Refusal::at(REF_700, locator).expect("registered REF_700")
}

pub(super) fn ref_703(locator: &str) -> Refusal {
    Refusal::at(REF_703, locator).expect("registered REF_703")
}

pub(super) fn ref_708(locator: &str) -> Refusal {
    Refusal::at(REF_708, locator).expect("registered REF_708")
}

pub(super) fn map_kernel_stop(stop: KernelStop) -> Refusal {
    match stop {
        KernelStop::Refused(r) => r,
        KernelStop::Cancelled { .. } => {
            Refusal::at(REF_242, "growth.contrast.cancelled").expect("registered REF_242")
        }
        KernelStop::BudgetExhausted { .. } => {
            Refusal::at(REF_242, "growth.contrast.budget_exhausted").expect("registered REF_242")
        }
    }
}

pub(super) fn canon_f64(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

fn wide_budget() -> Result<WideWorkBudget, Refusal> {
    WideWorkBudget::new(WIDE_BUDGET_LIMIT)
        .map_err(|_| ref_218("growth.contrast.wide_budget_init"))
}

#[allow(clippy::result_large_err)]
fn signed_binary64(value: f64, work: &mut WideWorkBudget) -> Result<(bool, WideFrac), Refusal> {
    if !value.is_finite() {
        return Err(ref_218("growth.contrast.nonfinite_f64"));
    }
    if value == 0.0 {
        return Ok((false, WideFrac::integer(0)));
    }
    let neg = value.is_sign_negative();
    let mag = binary64(value.abs(), work).map_err(|_| ref_218("growth.contrast.binary64"))?;
    Ok((neg, mag))
}

#[allow(clippy::result_large_err)]
fn signed_wide_frac(value: f64, work: &mut WideWorkBudget) -> Result<WideFrac, Refusal> {
    let (neg, mag) = signed_binary64(value, work)?;
    if neg {
        WideFrac::integer(0)
            .sub(&mag, work)
            .map_err(|_| ref_218("growth.contrast.wide_neg"))
    } else {
        Ok(mag)
    }
}

/// Convert a finite `WideFrac` deterministically into `f64` using decimal-free exact scaling
/// (power-of-two shift into 53-bit significand range).
#[allow(clippy::result_large_err)]
fn wide_frac_to_f64(frac: &WideFrac, work: &mut WideWorkBudget) -> Result<f64, Refusal> {
    let neg = frac.is_negative();
    let abs = if neg {
        WideFrac::integer(0)
            .sub(frac, work)
            .map_err(|_| ref_218("growth.contrast.wide_to_f64_neg"))?
    } else {
        frac.clone()
    };
    if abs.numerator().is_zero() {
        return Ok(0.0);
    }
    // Scale to 10^12 integer mantissa using HalfEven when exact value fits i128; handles
    // conversion-card outputs cleanly across all forestry physical magnitudes.
    let scale10 = WideInt::from_u128(10)
        .pow(12, work)
        .map_err(|_| ref_218("growth.contrast.wide_to_f64_pow"))?;
    let scaled = abs
        .mul(
            &WideFrac::new(scale10, WideInt::from_u128(1), work)
                .map_err(|_| ref_218("growth.contrast.wide_to_f64_frac"))?,
            work,
        )
        .map_err(|_| ref_218("growth.contrast.wide_to_f64_mul"))?;
    let (q, r) = scaled
        .numerator()
        .div_rem(scaled.denominator(), work)
        .map_err(|_| ref_218("growth.contrast.wide_to_f64_div"))?;
    let mut m = q
        .to_i128()
        .map_err(|_| ref_218("growth.contrast.wide_to_f64_overflow"))?;
    let twice_r = r
        .shl(1, work)
        .map_err(|_| ref_218("growth.contrast.wide_to_f64_shl"))?;
    match twice_r
        .cmp(scaled.denominator(), work)
        .map_err(|_| ref_218("growth.contrast.wide_to_f64_cmp"))?
    {
        Ordering::Greater => m = m.checked_add(1).ok_or_else(|| ref_218("growth.contrast.wide_to_f64_inc"))?,
        Ordering::Equal if m % 2 != 0 => {
            m = m.checked_add(1).ok_or_else(|| ref_218("growth.contrast.wide_to_f64_inc"))?;
        }
        _ => {}
    }
    let val = (m as f64) / 1.0e12_f64;
    if !val.is_finite() {
        return Err(ref_218("growth.contrast.wide_to_f64_nonfinite"));
    }
    Ok(if neg { -val } else { val })
}

/// Physical contrast output currency (`ADR-GROW-13`, `BD-163`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhysicalCurrency {
    Cubic,
    GreenTons,
    ProductEnvelope,
    BiomassCarbonStock,
}

impl PhysicalCurrency {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cubic => "Cubic",
            Self::GreenTons => "GreenTons",
            Self::ProductEnvelope => "ProductEnvelope",
            Self::BiomassCarbonStock => "BiomassCarbonStock",
        }
    }
}

impl Canonical for PhysicalCurrency {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        match value.as_str() {
            Some("Cubic") => Ok(Self::Cubic),
            Some("GreenTons") => Ok(Self::GreenTons),
            Some("ProductEnvelope") => Ok(Self::ProductEnvelope),
            Some("BiomassCarbonStock") => Ok(Self::BiomassCarbonStock),
            _ => Err(canonical::Error::new(0, "unknown PhysicalCurrency")),
        }
    }
}

/// Caller-supplied opaque value evaluator for [`ContrastCurrency::Evaluated`] (`ADR-GROW-13`,
/// `B3D-WP-05a-91`). Growth never inspects `V` or names any monetary or carbon-protocol type.
pub trait ContrastEvaluator<V> {
    fn id(&self) -> EvaluatorId;
    fn eval(
        &self,
        r: RealizationIdx,
        witnesses: &[StepWitness],
        envelope: &ProductEnvelopeRef,
    ) -> V;
    #[allow(clippy::result_large_err)]
    fn sub(&self, b: &V, a: &V) -> Result<V, Refusal>;
    #[allow(clippy::result_large_err)]
    fn add(&self, x: &V, y: &V) -> Result<V, Refusal>;
    fn signum(&self, v: &V) -> i8;
    fn digest(&self, v: &V) -> Digest32;
}

/// Currency carried by a [`RegimeContrast`] (`ADR-GROW-13`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContrastCurrency {
    Physical(PhysicalCurrency),
    Evaluated { evaluator: EvaluatorId },
}

impl Canonical for ContrastCurrency {
    fn to_value(&self) -> Value {
        match self {
            Self::Physical(p) => variant("Physical", p.to_value()),
            Self::Evaluated { evaluator } => {
                variant("Evaluated", obj([("evaluator", evaluator.to_value())]))
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| canonical::Error::new(0, "ContrastCurrency needs one variant"))?;
        match fields[0].0.as_str() {
            "Physical" => Ok(Self::Physical(PhysicalCurrency::from_value(&fields[0].1)?)),
            "Evaluated" => {
                canonical::require_fields(&fields[0].1, &["evaluator"])?;
                Ok(Self::Evaluated {
                    evaluator: EvaluatorId::from_value(
                        fields[0].1.get("evaluator").expect("checked"),
                    )?,
                })
            }
            _ => Err(canonical::Error::new(0, "unknown ContrastCurrency variant")),
        }
    }
}

/// One registered §8.4 conversion card bound to a [`ProductClass`] (`B3D-WP-05a-83`).
pub struct PhysicalCardEntry<'a> {
    pub product: ProductClass,
    pub card: &'a ConversionCard,
    pub binding: &'a CardBinding,
}

/// Caller-supplied card book and unit context for `GreenTons` and `BiomassCarbonStock` physical
/// production conversion. `fforest-growth` hardcodes zero mass or carbon conversion factors.
pub struct ConversionContext<'a> {
    pub book: &'a dyn CardBook,
    pub registry: &'a UnitRegistry,
    pub input_unit: MeasUnit,
    pub input_measurand: &'a MeasurandId,
    pub cards: &'a [PhysicalCardEntry<'a>],
}

/// FMT-UNITS-1 elemental carbon, distinct from accounting tonnes CO2e.
pub const UNIT_TONNE_CARBON: MeasUnit = MeasUnit(19);

fn unregistered(locator: &str) -> Refusal {
    Refusal::at(REF_109, locator).expect("registered REF_109")
}

impl ConversionContext<'_> {
    // Registration verifies the card itself. The caller still has to bind
    // each product once and ask for what those cards actually measure.
    fn check_output(&self, currency: PhysicalCurrency) -> Result<(), Refusal> {
        use fforest_core::units::{BasisTag, QuantityKind};
        let mut seen = [false; PRODUCTS.len()];
        if self.input_measurand.kind != QuantityKind::Volume
            || !self.input_measurand.bases.contains(&BasisTag::Solid)
        {
            return Err(unregistered("growth.contrast.input_volume"));
        }
        for entry in self.cards {
            let i = crate::state::product_index(entry.product);
            if seen[i]
                || entry
                    .card
                    .support()
                    .product
                    .is_some_and(|p| p != entry.product)
            {
                return Err(unregistered("growth.contrast.product_binding"));
            }
            seen[i] = true;
            let output = entry.card.to();
            let unit = entry.binding.output().id;
            let valid = match currency {
                PhysicalCurrency::GreenTons => {
                    unit == super::UNIT_SHORT_TON
                        && output.kind == QuantityKind::Mass
                        && output.bases.contains(&BasisTag::Green)
                }
                PhysicalCurrency::BiomassCarbonStock => {
                    unit == UNIT_TONNE_CARBON && output.kind == QuantityKind::Carbon
                }
                _ => false,
            };
            if !valid
                || output != self.cards[0].card.to()
                || entry.card.from() != self.input_measurand
                || entry.binding.input().id != self.input_unit
            {
                return Err(unregistered("growth.contrast.conversion_currency"));
            }
        }
        Ok(())
    }
}

/// A single stock or flow in the requested coordinate. The total is rounded
/// once after summing the exact card results, independent of row rounding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhysicalProduction {
    pub by_product: [f64; PRODUCTS.len()],
    pub total: f64,
}

/// Convert one flow, retaining the per-product split in canonical order.
pub fn physical_production(
    pv: ProductVec,
    currency: PhysicalCurrency,
    conversions: Option<&ConversionContext<'_>>,
) -> Result<PhysicalProduction, Refusal> {
    let mut by_product = pv.0;
    let total = reduce_products(pv, currency, conversions, Some(&mut by_product))?;
    Ok(PhysicalProduction { by_product, total })
}

/// Reduce a six-product [`ProductVec`] to a scalar in `currency` (`B3D-WP-05a-83`).
///
/// - `Cubic` and `ProductEnvelope` sum all six components in canonical [`PRODUCTS`] order.
/// - `GreenTons` and `BiomassCarbonStock` convert every product via caller-supplied registered
///   `ConversionCard` entries through `fforest_core::units::apply_card`.
#[allow(clippy::result_large_err)]
pub fn scalar_production(
    pv: ProductVec,
    currency: PhysicalCurrency,
    conversions: Option<&ConversionContext<'_>>,
) -> Result<f64, Refusal> {
    reduce_products(pv, currency, conversions, None)
}

fn reduce_products(
    pv: ProductVec,
    currency: PhysicalCurrency,
    conversions: Option<&ConversionContext<'_>>,
    mut rows: Option<&mut [f64; PRODUCTS.len()]>,
) -> Result<f64, Refusal> {
    for val in pv.0 {
        if !val.is_finite() {
            return Err(ref_218("growth.contrast.product_vec.nonfinite"));
        }
    }
    match currency {
        PhysicalCurrency::Cubic | PhysicalCurrency::ProductEnvelope => {
            let mut sum = 0.0_f64;
            for val in pv.0 {
                sum += val;
            }
            if sum.is_finite() {
                Ok(canon_f64(sum))
            } else {
                Err(ref_218("growth.contrast.product_vec.overflow"))
            }
        }
        PhysicalCurrency::GreenTons | PhysicalCurrency::BiomassCarbonStock => {
            let ctx = conversions
                .ok_or_else(|| ref_218("growth.contrast.missing_conversion_context"))?;
            ctx.check_output(currency)?;
            let mut work = wide_budget()?;
            let mut acc = WideFrac::integer(0);
            for (idx, product) in PRODUCTS.iter().copied().enumerate() {
                let raw = pv.0[idx];
                if raw == 0.0 {
                    continue;
                }
                if raw < 0.0 {
                    return Err(ref_218("growth.contrast.product_vec.negative_for_card"));
                }
                let entry = ctx
                    .cards
                    .iter()
                    .find(|e| e.product == product)
                    .ok_or_else(|| unregistered("growth.contrast.missing_product_conversion_card"))?;
                let qty = MeasuredQty::from_f64(
                    raw,
                    ctx.input_unit,
                    ctx.input_measurand.clone(),
                    ctx.registry,
                    &mut work,
                )
                .map_err(|e| {
                    e.refusal()
                        .cloned()
                        .unwrap_or_else(|| ref_218("growth.contrast.conversion_input"))
                })?;
                let eval = apply_card(entry.card, &qty, entry.binding, ctx.book, &mut work)
                    .map_err(|e| {
                        e.refusal()
                            .cloned()
                            .unwrap_or_else(|| ref_218("growth.contrast.conversion_apply"))
                    })?;
                let value = eval.quantity().fraction();
                if value.is_negative() {
                    return Err(unregistered("growth.contrast.negative_card_output"));
                }
                if let Some(out) = &mut rows {
                    out[idx] = wide_frac_to_f64(value, &mut work)?;
                }
                acc = acc
                    .add(value, &mut work)
                    .map_err(|_| ref_218("growth.contrast.conversion_sum_overflow"))?;
            }
            wide_frac_to_f64(&acc, &mut work)
        }
    }
}

/// Cumulative physical production `Y(r) = scalar(closing_T) + sum_t scalar(removals_t)`
/// (`INV-GROW-10`). Returns `0.0` when `witnesses` is empty.
#[allow(clippy::result_large_err)]
pub fn arm_production(
    witnesses: &[StepWitness],
    currency: PhysicalCurrency,
    conversions: Option<&ConversionContext<'_>>,
) -> Result<f64, Refusal> {
    let Some(last) = witnesses.last() else {
        return Ok(0.0);
    };
    let mut total = scalar_production(last.closing, currency, conversions)?;
    for w in witnesses {
        total += scalar_production(w.removals, currency, conversions)?;
    }
    if total.is_finite() {
        Ok(canon_f64(total))
    } else {
        Err(ref_218("growth.contrast.arm_production.overflow"))
    }
}

#[allow(clippy::result_large_err)]
fn period_production(
    w: &StepWitness,
    currency: PhysicalCurrency,
    conversions: Option<&ConversionContext<'_>>,
) -> Result<f64, Refusal> {
    let rem = scalar_production(w.removals, currency, conversions)?;
    let close = scalar_production(w.closing, currency, conversions)?;
    let open = scalar_production(w.opening, currency, conversions)?;
    let val = rem + close - open;
    if val.is_finite() {
        Ok(canon_f64(val))
    } else {
        Err(ref_218("growth.contrast.period_production.overflow"))
    }
}

/// Exact HalfEven quantization of `value` at scale `6` under `RoundingSiteId("growth.contrast.oob")`
/// returning both the [`ExactQty`] and its logged [`RoundingRecord`] (`B3D-WP-05a-80`, `-90`).
#[allow(clippy::result_large_err)]
pub fn quantize_oob_half_even_scale6(
    value: OobPhysicalValue,
    unit: MeasUnit,
) -> Result<(ExactQty, RoundingRecord), Refusal> {
    let mut work = wide_budget()?;
    let (neg, mag) = signed_binary64(value.0, &mut work)?;
    let scale_pow = WideInt::from_u128(10)
        .pow(u128::from(OOB_ROUNDING_SCALE), &mut work)
        .map_err(|_| ref_218("growth.contrast.oob.pow"))?;
    let scale_frac = WideFrac::new(scale_pow, WideInt::from_u128(1), &mut work)
        .map_err(|_| ref_218("growth.contrast.oob.scale_frac"))?;
    let scaled = mag
        .mul(&scale_frac, &mut work)
        .map_err(|_| ref_218("growth.contrast.oob.mul"))?;
    let (whole, rem) = scaled
        .numerator()
        .div_rem(scaled.denominator(), &mut work)
        .map_err(|_| ref_218("growth.contrast.oob.div_rem"))?;
    let mut abs_mantissa = whole
        .to_i128()
        .map_err(|_| ref_218("growth.contrast.oob.mantissa_overflow"))?;
    let twice_rem = rem
        .shl(1, &mut work)
        .map_err(|_| ref_218("growth.contrast.oob.shl"))?;
    let round_up = match twice_rem
        .cmp(scaled.denominator(), &mut work)
        .map_err(|_| ref_218("growth.contrast.oob.cmp"))?
    {
        Ordering::Greater => true,
        Ordering::Equal => abs_mantissa % 2 != 0,
        Ordering::Less => false,
    };
    if round_up {
        abs_mantissa = abs_mantissa
            .checked_add(1)
            .ok_or_else(|| ref_218("growth.contrast.oob.round_overflow"))?;
    }
    let mantissa = if abs_mantissa == 0 {
        0
    } else if neg {
        abs_mantissa
            .checked_neg()
            .ok_or_else(|| ref_218("growth.contrast.oob.neg_overflow"))?
    } else {
        abs_mantissa
    };
    let output = ExactQty::new(mantissa, OOB_ROUNDING_SCALE, unit);
    let site = RoundingSiteId::new(OOB_ROUNDING_SITE)
        .map_err(|_| ref_218("growth.contrast.oob.site_id"))?;
    let record = RoundingRecord {
        site,
        rule: RoundingRule::HalfEven,
        scale: OOB_ROUNDING_SCALE,
        input: RoundingInput::F64Bits(value.0.to_bits()),
        output,
    };
    Ok((output, record))
}

/// 14-axis physical flux decomposition (`INV-GROW-10`, `BD-163`).
#[derive(Clone, Debug, PartialEq)]
pub struct FluxDecomposition {
    pub shares: Vec<(FluxAxis, Ratio)>,
    pub total_abs_flux: f64,
}

impl Canonical for FluxDecomposition {
    fn to_value(&self) -> Value {
        let shares = Value::Array(
            self.shares
                .iter()
                .map(|(axis, r)| Value::Array(vec![axis.to_value(), r.to_value()]))
                .collect(),
        );
        obj([
            ("shares", shares),
            ("total_abs_flux", canon_f64(self.total_abs_flux).to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        canonical::require_fields(value, &["shares", "total_abs_flux"])?;
        let arr = value
            .get("shares")
            .and_then(Value::as_array)
            .ok_or_else(|| canonical::Error::new(0, "shares must be an array"))?;
        let mut shares = Vec::with_capacity(arr.len());
        for entry in arr {
            let pair = entry
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| canonical::Error::new(0, "share row must be [axis, ratio]"))?;
            shares.push((FluxAxis::from_value(&pair[0])?, Ratio::from_value(&pair[1])?));
        }
        let total_abs_flux = f64::from_value(value.get("total_abs_flux").expect("checked"))?;
        if !total_abs_flux.is_finite() || total_abs_flux < 0.0 {
            return Err(canonical::Error::new(0, "invalid total_abs_flux"));
        }
        Ok(Self {
            shares,
            total_abs_flux: canon_f64(total_abs_flux),
        })
    }
}

/// Quantize the 14 canonical-order mean absolute neutralized flux magnitudes `F_alpha` to exact
/// `Ratio` shares with denominator `10_000` via exact `WideFrac` largest-remainder allocation
/// (ties broken by ascending [`FluxAxis::ALL`] discriminant index, guaranteeing `sum == 1/1` when
/// `total_abs_flux > 0`). Keeps nonzero rows and returns every axis with `ticks >= 500` (`>= 1/20`).
#[allow(clippy::result_large_err)]
pub fn quantize_flux_shares(
    abs_fluxes: &[FluxMagnitude; 14],
) -> Result<(FluxDecomposition, Vec<FluxAxis>), Refusal> {
    let mut total_f64 = 0.0_f64;
    let mut work = wide_budget()?;
    let mut exact = Vec::with_capacity(14);
    let mut total_wide = WideFrac::integer(0);
    for mag in abs_fluxes {
        if !mag.0.is_finite() || mag.0 < 0.0 {
            return Err(ref_218("growth.contrast.flux.invalid_magnitude"));
        }
        total_f64 += mag.0;
        let wf = binary64(mag.0, &mut work).map_err(|_| ref_218("growth.contrast.flux.bin64"))?;
        total_wide = total_wide
            .add(&wf, &mut work)
            .map_err(|_| ref_218("growth.contrast.flux.sum"))?;
        exact.push(wf);
    }
    if !total_f64.is_finite() {
        return Err(ref_218("growth.contrast.flux.total_overflow"));
    }
    if total_wide.numerator().is_zero() {
        return Ok((
            FluxDecomposition {
                shares: Vec::new(),
                total_abs_flux: 0.0,
            },
            Vec::new(),
        ));
    }
    let denom_wf = WideFrac::new(
        WideInt::from_u128(u128::from(FLUX_DENOMINATOR)),
        WideInt::from_u128(1),
        &mut work,
    )
    .map_err(|_| ref_218("growth.contrast.flux.denom"))?;
    let mut floors = [0i64; 14];
    let mut remainders: Vec<(usize, WideFrac)> = Vec::with_capacity(14);
    let mut used: i64 = 0;
    for (idx, wf) in exact.iter().enumerate() {
        let scaled = wf
            .mul(&denom_wf, &mut work)
            .and_then(|num| num.div(&total_wide, &mut work))
            .map_err(|_| ref_218("growth.contrast.flux.scale"))?;
        let (q_int, r_int) = scaled
            .numerator()
            .div_rem(scaled.denominator(), &mut work)
            .map_err(|_| ref_218("growth.contrast.flux.div_rem"))?;
        let q = q_int
            .to_i128()
            .ok()
            .and_then(|v| i64::try_from(v).ok())
            .ok_or_else(|| ref_218("growth.contrast.flux.tick_overflow"))?;
        let rem = WideFrac::new(r_int, scaled.denominator().clone(), &mut work)
            .map_err(|_| ref_218("growth.contrast.flux.rem"))?;
        floors[idx] = q;
        used += q;
        remainders.push((idx, rem));
    }
    let leftover = (FLUX_DENOMINATOR as i64) - used;
    if !(0..=14).contains(&leftover) {
        return Err(ref_218("growth.contrast.flux.remainder_invariant"));
    }
    // Descending exact remainder; ties break by ascending FluxAxis::ALL index.
    let mut cmp_err = false;
    remainders.sort_by(|(ia, ra), (ib, rb)| {
        match rb.cmp(ra, &mut work) {
            Ok(Ordering::Equal) => ia.cmp(ib),
            Ok(ord) => ord,
            Err(_) => {
                cmp_err = true;
                ia.cmp(ib)
            }
        }
    });
    if cmp_err {
        return Err(ref_218("growth.contrast.flux.remainder_cmp"));
    }
    for (idx, _) in remainders.into_iter().take(leftover as usize) {
        floors[idx] += 1;
    }

    let mut shares = Vec::new();
    let mut mechanism_axes = Vec::new();
    for (idx, &ticks) in floors.iter().enumerate() {
        if ticks > 0 {
            let ratio = Ratio::from_parts(ticks, FLUX_DENOMINATOR)
                .map_err(|_| ref_218("growth.contrast.flux.ratio"))?;
            let axis = FluxAxis::ALL[idx];
            shares.push((axis, ratio));
            if ticks >= FLUX_ADMIT_TICKS {
                mechanism_axes.push(axis);
            }
        }
    }
    Ok((
        FluxDecomposition {
            shares,
            total_abs_flux: canon_f64(total_f64),
        },
        mechanism_axes,
    ))
}

/// Perturbation axis for [`ContrastFlip`] (§14.4; grids populated by `BD-885`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FlipAxis {
    MortalityScale,
    ResponseEdge,
    AccretionShift,
}

impl FlipAxis {
    /// Canonical emission order for `RegimeContrast.flip_margin` (§14.4, `BD-885`).
    pub const ALL: [Self; 3] = [
        Self::MortalityScale,
        Self::ResponseEdge,
        Self::AccretionShift,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MortalityScale => "MortalityScale",
            Self::ResponseEdge => "ResponseEdge",
            Self::AccretionShift => "AccretionShift",
        }
    }
}

impl Canonical for FlipAxis {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        match value.as_str() {
            Some("MortalityScale") => Ok(Self::MortalityScale),
            Some("ResponseEdge") => Ok(Self::ResponseEdge),
            Some("AccretionShift") => Ok(Self::AccretionShift),
            _ => Err(canonical::Error::new(0, "unknown FlipAxis")),
        }
    }
}

/// Flip-margin summary DTO attached to Indeterminate contrasts (§14.4; returned empty by `BD-163`
/// and populated by `BD-885`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContrastFlip {
    pub axis: FlipAxis,
    pub margin: ExactQty,
    pub bound: FlipBound,
    pub p: NotStated,
}

impl Canonical for ContrastFlip {
    fn to_value(&self) -> Value {
        obj([
            ("axis", self.axis.to_value()),
            ("bound", self.bound.to_value()),
            ("margin", self.margin.to_value()),
            ("p", unit_variant("NotStated")),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        canonical::require_fields(value, &["axis", "bound", "margin", "p"])?;
        if value.get("p").and_then(Value::as_str) != Some("NotStated") {
            return Err(canonical::Error::new(0, "ContrastFlip.p must be NotStated"));
        }
        Ok(Self {
            axis: FlipAxis::from_value(value.get("axis").expect("checked"))?,
            margin: ExactQty::from_value(value.get("margin").expect("checked"))?,
            bound: FlipBound::from_value(value.get("bound").expect("checked"))?,
            p: NotStated,
        })
    }
}

/// The six growth diagnostic detector tags consumed by §27.11 (`BD-163`, `BD-242`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GrowthDetectorKind {
    MortalityCapture,
    ValidityEdge,
    TreatmentResponseSensitive,
    PartialCycleSensitive,
    FormLineageMonoculture,
    DataLineageMonoculture,
}

impl GrowthDetectorKind {
    pub const ALL: [Self; 6] = [
        Self::MortalityCapture,
        Self::ValidityEdge,
        Self::TreatmentResponseSensitive,
        Self::PartialCycleSensitive,
        Self::FormLineageMonoculture,
        Self::DataLineageMonoculture,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MortalityCapture => "MortalityCapture",
            Self::ValidityEdge => "ValidityEdge",
            Self::TreatmentResponseSensitive => "TreatmentResponseSensitive",
            Self::PartialCycleSensitive => "PartialCycleSensitive",
            Self::FormLineageMonoculture => "FormLineageMonoculture",
            Self::DataLineageMonoculture => "DataLineageMonoculture",
        }
    }
}

impl Canonical for GrowthDetectorKind {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        match value.as_str() {
            Some("MortalityCapture") => Ok(Self::MortalityCapture),
            Some("ValidityEdge") => Ok(Self::ValidityEdge),
            Some("TreatmentResponseSensitive") => Ok(Self::TreatmentResponseSensitive),
            Some("PartialCycleSensitive") => Ok(Self::PartialCycleSensitive),
            Some("FormLineageMonoculture") => Ok(Self::FormLineageMonoculture),
            Some("DataLineageMonoculture") => Ok(Self::DataLineageMonoculture),
            _ => Err(canonical::Error::new(0, "unknown GrowthDetectorKind")),
        }
    }
}

/// One emitted growth detector finding (`§14.5`, `§27.11`, `B3D-WP-05a-93`, `-106`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrowthDetectorFinding {
    pub kind: GrowthDetectorKind,
    pub fired: bool,
    pub blocking: bool,
    pub metric: Ratio,
    pub threshold: Ratio,
    pub overlap: Option<Known<Ratio>>,
}

impl Canonical for GrowthDetectorFinding {
    fn to_value(&self) -> Value {
        obj([
            ("blocking", self.blocking.to_value()),
            ("fired", self.fired.to_value()),
            ("kind", self.kind.to_value()),
            ("metric", self.metric.to_value()),
            (
                "overlap",
                self.overlap.as_ref().map_or(Value::Null, Canonical::to_value),
            ),
            ("threshold", self.threshold.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        canonical::require_fields(
            value,
            &["blocking", "fired", "kind", "metric", "overlap", "threshold"],
        )?;
        let overlap_v = value.get("overlap").expect("checked");
        let overlap = if matches!(overlap_v, Value::Null) {
            None
        } else {
            Some(Known::<Ratio>::from_value(overlap_v)?)
        };
        Ok(Self {
            kind: GrowthDetectorKind::from_value(value.get("kind").expect("checked"))?,
            fired: bool::from_value(value.get("fired").expect("checked"))?,
            blocking: bool::from_value(value.get("blocking").expect("checked"))?,
            metric: Ratio::from_value(value.get("metric").expect("checked"))?,
            threshold: Ratio::from_value(value.get("threshold").expect("checked"))?,
            overlap,
        })
    }
}

fn validity_report_to_value(report: &ValidityReport) -> Value {
    let out = Value::Array(
        report
            .out
            .iter()
            .map(|(m, c)| Value::Array(vec![m.to_value(), c.to_value()]))
            .collect(),
    );
    obj([("out", out), ("out_share", report.out_share.to_value())])
}

fn rounding_record_to_value(rec: &RoundingRecord) -> Value {
    let input = match &rec.input {
        RoundingInput::F64Bits(bits) => variant("F64Bits", Value::str(format!("{bits:016x}"))),
        RoundingInput::Exact(q) => variant("Exact", q.to_value()),
        RoundingInput::Fraction(bytes) => {
            let mut hex = String::with_capacity(bytes.len() * 2);
            for b in bytes {
                use std::fmt::Write as _;
                let _ = write!(hex, "{b:02x}");
            }
            variant("Fraction", Value::str(hex))
        }
    };
    obj([
        ("input", input),
        ("output", rec.output.to_value()),
        ("rule", (rec.rule as u8).to_value()),
        ("scale", rec.scale.to_value()),
        ("site", Value::str(rec.site.as_str())),
    ])
}

/// Canonical certified (or Indeterminate) paired regime contrast (§14.4, `ADR-GROW-04`, `BD-163`).
#[derive(Clone, Debug, PartialEq)]
pub struct RegimeContrast {
    pub a: RegimeId,
    pub b: RegimeId,
    pub currency: ContrastCurrency,
    pub by_r: ContentHash,
    pub sign_mass: f32,
    pub flux: FluxDecomposition,
    pub mechanism_axes: Vec<FluxAxis>,
    pub forms_spanned: Vec<FormLineage>,
    pub data_spanned: Vec<DataLineage>,
    pub data_overlap: Known<Ratio>,
    pub calibration: CalibrationFlag,
    pub h_cal_y: u16,
    pub validity: ValidityReport,
    pub out_of_box_value: ExactQty,
    pub out_of_box_rounding: RoundingRecord,
    pub excluded_mass: Ratio,
    pub detectors: Vec<GrowthDetectorFinding>,
    pub flip_margin: Vec<ContrastFlip>,
    pub certified: bool,
    pub convergence: Option<Vec<ConvergenceAxis>>,
}

impl RegimeContrast {
    /// Canonical P-8 JSON representation covering every single field (`B3D-WP-05a-92`).
    pub fn canonical_value(&self) -> Value {
        let sign_mass_f64 = f64::from(if self.sign_mass == 0.0 {
            0.0
        } else {
            self.sign_mass
        });
        obj([
            ("a", self.a.to_value()),
            ("b", self.b.to_value()),
            ("by_r", self.by_r.to_value()),
            ("calibration", self.calibration.to_value()),
            ("certified", self.certified.to_value()),
            (
                "convergence",
                match &self.convergence {
                    None => Value::Null,
                    Some(axes) => Value::Array(axes.iter().map(Canonical::to_value).collect()),
                },
            ),
            ("currency", self.currency.to_value()),
            ("data_overlap", self.data_overlap.to_value()),
            (
                "data_spanned",
                Value::Array(self.data_spanned.iter().map(Canonical::to_value).collect()),
            ),
            (
                "detectors",
                Value::Array(self.detectors.iter().map(Canonical::to_value).collect()),
            ),
            ("excluded_mass", self.excluded_mass.to_value()),
            (
                "flip_margin",
                Value::Array(self.flip_margin.iter().map(Canonical::to_value).collect()),
            ),
            ("flux", self.flux.to_value()),
            (
                "forms_spanned",
                Value::Array(self.forms_spanned.iter().map(Canonical::to_value).collect()),
            ),
            ("h_cal_y", self.h_cal_y.to_value()),
            (
                "mechanism_axes",
                Value::Array(self.mechanism_axes.iter().map(Canonical::to_value).collect()),
            ),
            (
                "out_of_box_rounding",
                rounding_record_to_value(&self.out_of_box_rounding),
            ),
            ("out_of_box_value", self.out_of_box_value.to_value()),
            ("sign_mass", sign_mass_f64.to_value()),
            ("validity", validity_report_to_value(&self.validity)),
        ])
    }

    /// Encode canonical P-8 JSON bytes for hashing and persistence.
    #[allow(clippy::result_large_err)]
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.canonical_value())
            .map_err(|_| ref_218("growth.contrast.canonical_encode"))
    }

    /// Content address `BLAKE3 derive_key("FMT-BELIEF-1/contrast")` over [`Self::to_p8_bytes`]
    /// (`B3D-WP-05a-92`).
    #[allow(clippy::result_large_err)]
    pub fn contrast_ref(&self) -> Result<RegimeContrastRef, Refusal> {
        let bytes = self.to_p8_bytes()?;
        Ok(RegimeContrastRef(Digest32::derive(CONTRAST_DOMAIN, &bytes)))
    }
}

/// Build the canonical P-8 JSON preimage `{excluded: [...], valid: [[r, value], ...]}` and its
/// `BLAKE3 derive_key("FMT-BELIEF-1/contrast-by-r")` digest for physical contrasts (`B3D-WP-05a-92`).
#[allow(clippy::result_large_err)]
pub fn physical_by_r_digest(
    valid: &[(RealizationIdx, FluxMagnitudeSigned)],
    excluded: &[RealizationIdx],
) -> Result<(Vec<u8>, ContentHash), Refusal> {
    let mut valid_arr = Vec::with_capacity(valid.len());
    for (r, v) in valid {
        if !v.0.is_finite() {
            return Err(ref_218("growth.contrast.by_r.nonfinite"));
        }
        valid_arr.push(Value::Array(vec![r.to_value(), canon_f64(v.0).to_value()]));
    }
    let excl_arr: Vec<Value> = excluded.iter().map(Canonical::to_value).collect();
    let bytes = canonical::encode(&obj([
        ("excluded", Value::Array(excl_arr)),
        ("valid", Value::Array(valid_arr)),
    ]))
    .map_err(|_| ref_218("growth.contrast.by_r.encode"))?;
    let digest = Digest32::derive(CONTRAST_BY_R_DOMAIN, &bytes);
    Ok((bytes, digest))
}

/// Signed per-realization physical paired delta `Delta_full(r) = Y_b(r) - Y_a(r)` (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FluxMagnitudeSigned(pub f64);

/// Build the canonical P-8 JSON preimage and `BLAKE3 derive_key("FMT-BELIEF-1/contrast-by-r")`
/// digest for `Evaluated` contrasts (`value` = lowercase hex `evaluator.digest(V_b - V_a)`).
#[allow(clippy::result_large_err)]
pub fn evaluated_by_r_digest(
    valid: &[(RealizationIdx, Digest32)],
    excluded: &[RealizationIdx],
) -> Result<(Vec<u8>, ContentHash), Refusal> {
    let valid_arr: Vec<Value> = valid
        .iter()
        .map(|(r, d)| Value::Array(vec![r.to_value(), Value::str(d.to_string())]))
        .collect();
    let excl_arr: Vec<Value> = excluded.iter().map(Canonical::to_value).collect();
    let bytes = canonical::encode(&obj([
        ("excluded", Value::Array(excl_arr)),
        ("valid", Value::Array(valid_arr)),
    ]))
    .map_err(|_| ref_218("growth.contrast.by_r.encode"))?;
    let digest = Digest32::derive(CONTRAST_BY_R_DOMAIN, &bytes);
    Ok((bytes, digest))
}

/// Canonical variant discriminant of [`FormLineage`], ignoring variant payloads (`B3D-WP-05a-88`).
/// Two `FvsLift` variants (`SN` and `PN`) or two `FiaRefitForm` specs share one discriminant.
#[must_use]
pub const fn form_lineage_variant_tag(lineage: &FormLineage) -> u8 {
    match lineage {
        FormLineage::FvsLift { .. } => 0,
        FormLineage::FiaRefitForm { .. } => 1,
        FormLineage::TrialPublished { .. } => 2,
        FormLineage::ProcessPhysiology => 3,
        FormLineage::Elicited { .. } => 4,
    }
}

/// Exact full-value equality check for two [`DataLineage`] sources (`B3D-WP-05a-88`).
#[must_use]
pub fn same_data_source(a: &DataLineage, b: &DataLineage) -> bool {
    a == b
}

/// Compute G-LINEAGE `data_overlap` across a slice of selected [`DataLineage`] sources
/// (`B3D-WP-05a-88`, `BD-163` §9):
/// - Empty, or any `UsfsCalibration` or `None` entry → `Known::Unknown(UnknownWhy::Unrecorded)`.
/// - Two or more `Fia` entries → worst-case pairwise Jaccard `max_{i<j} |S_i ∩ S_j| / |S_i ∪ S_j|`
///   as exact `Ratio` (`0/1` if disjoint).
/// - Fewer than two `Fia` entries → `1/1` iff there is only a single member (`len == 1`) or any
///   two members share an equal full-value `DataLineage`; otherwise `0/1`.
#[allow(clippy::result_large_err)]
pub fn compute_data_overlap(sources: &[&DataLineage]) -> Result<Known<Ratio>, Refusal> {
    if sources.is_empty() {
        return Ok(Known::Unknown(UnknownWhy::Unrecorded));
    }
    let mut fia_sets: Vec<BTreeSet<(StateCode, u32)>> = Vec::new();
    for src in sources {
        match src {
            DataLineage::UsfsCalibration { .. } | DataLineage::None => {
                return Ok(Known::Unknown(UnknownWhy::Unrecorded));
            }
            DataLineage::Fia { evalids, .. } => {
                fia_sets.push(evalids.iter().copied().collect());
            }
            DataLineage::Trial { .. } | DataLineage::OwnerPlots { .. } => {}
        }
    }
    if fia_sets.len() >= 2 {
        let mut worst = Ratio::ZERO;
        for i in 0..fia_sets.len() {
            for j in (i + 1)..fia_sets.len() {
                let inter = fia_sets[i].intersection(&fia_sets[j]).count() as i64;
                let union = fia_sets[i].union(&fia_sets[j]).count() as u64;
                let jaccard = if union == 0 {
                    Ratio::ZERO
                } else {
                    Ratio::from_parts(inter, union)
                        .map_err(|_| ref_218("growth.contrast.lineage.jaccard_ratio"))?
                };
                if jaccard > worst {
                    worst = jaccard;
                }
            }
        }
        return Ok(Known::Is(worst));
    }
    if sources.len() == 1 {
        return Ok(Known::Is(Ratio::ONE));
    }
    for i in 0..sources.len() {
        for j in (i + 1)..sources.len() {
            if same_data_source(sources[i], sources[j]) {
                return Ok(Known::Is(Ratio::ONE));
            }
        }
    }
    Ok(Known::Is(Ratio::ZERO))
}

/// Evaluate one stand-year cell against [`GrowthValidity`]'s outer `1/10` bands (`BD-163` §12):
/// - Two-sided `Interval` axes (`site_index`, `age_y`, `ba_ft2_ac`): `x <= lo + (hi - lo)/10` or
///   `x >= hi - (hi - lo)/10`.
/// - One-sided upper ceilings (`dbh_in_max`, `sdi_max` with lower bound `0`): `x >= 9/10 * cap`.
///
/// Performed in exact `WideFrac` arithmetic to eliminate binary64 tenth rounding artifacts.
#[derive(Clone, Copy, Debug)]
pub struct ValidityCellCheck<'a> {
    pub site_index_ft: Option<f64>,
    pub age_y: Option<f64>,
    pub ba_ft2_ac: Option<f64>,
    pub dbh_in_max: Option<f64>,
    pub sdi: Option<f64>,
    pub box_spec: &'a GrowthValidity,
}

fn hits_two_sided_tenth(x: f64, lo: f64, hi: f64, work: &mut WideWorkBudget) -> Result<bool, Refusal> {
    let xw = signed_wide_frac(x, work)?;
    let low = signed_wide_frac(lo, work)?;
    let hiw = signed_wide_frac(hi, work)?;
    let ten = WideFrac::integer(10);
    let span = hiw
        .sub(&low, work)
        .map_err(|_| ref_218("growth.contrast.validity_edge.span"))?;
    let from_lo = xw
        .sub(&low, work)
        .and_then(|d| d.mul(&ten, work))
        .map_err(|_| ref_218("growth.contrast.validity_edge.lo"))?;
    let from_hi = hiw
        .sub(&xw, work)
        .and_then(|d| d.mul(&ten, work))
        .map_err(|_| ref_218("growth.contrast.validity_edge.hi"))?;
    let hit_lo = from_lo
        .cmp(&span, work)
        .map_err(|_| ref_218("growth.contrast.validity_edge.cmp_lo"))?
        != Ordering::Greater;
    let hit_hi = from_hi
        .cmp(&span, work)
        .map_err(|_| ref_218("growth.contrast.validity_edge.cmp_hi"))?
        != Ordering::Greater;
    Ok(hit_lo || hit_hi)
}

fn hits_upper_nine_tenths(x: f64, cap: f64, work: &mut WideWorkBudget) -> Result<bool, Refusal> {
    let xw = signed_wide_frac(x, work)?;
    let cw = signed_wide_frac(cap, work)?;
    let lhs = xw
        .mul(&WideFrac::integer(10), work)
        .map_err(|_| ref_218("growth.contrast.validity_edge.lhs"))?;
    let rhs = cw
        .mul(&WideFrac::integer(9), work)
        .map_err(|_| ref_218("growth.contrast.validity_edge.rhs"))?;
    Ok(lhs
        .cmp(&rhs, work)
        .map_err(|_| ref_218("growth.contrast.validity_edge.cmp_cap"))?
        != Ordering::Less)
}

/// Return `true` iff any supplied axis value in `cell` falls in the outer `1/10` (or outside) of
/// its validity interval or at/above `9/10` of a one-sided ceiling (`ValidityEdge`, §14.5).
#[allow(clippy::result_large_err)]
pub fn hits_validity_outer_tenth(cell: &ValidityCellCheck<'_>) -> Result<bool, Refusal> {
    cell.box_spec.validate()?;
    let mut work = wide_budget()?;
    if let Some(si) = cell.site_index_ft
        && hits_two_sided_tenth(
            si,
            *cell.box_spec.site_index.lo(),
            *cell.box_spec.site_index.hi(),
            &mut work,
        )?
    {
        return Ok(true);
    }
    if let Some(age) = cell.age_y
        && hits_two_sided_tenth(
            age,
            *cell.box_spec.age_y.lo(),
            *cell.box_spec.age_y.hi(),
            &mut work,
        )?
    {
        return Ok(true);
    }
    if let Some(ba) = cell.ba_ft2_ac
        && hits_two_sided_tenth(
            ba,
            *cell.box_spec.ba_ft2_ac.lo(),
            *cell.box_spec.ba_ft2_ac.hi(),
            &mut work,
        )?
    {
        return Ok(true);
    }
    if let Some(d) = cell.dbh_in_max
        && hits_upper_nine_tenths(d, f64::from(cell.box_spec.dbh_in_max), &mut work)?
    {
        return Ok(true);
    }
    if let Some(sdi) = cell.sdi
        && hits_upper_nine_tenths(sdi, f64::from(cell.box_spec.sdi_max), &mut work)?
    {
        return Ok(true);
    }
    Ok(false)
}

/// Pure helper returning treatment entries whose timestamp lies strictly inside an explicit
/// half-open growth period `(start, end)` (`B3D-WP-05a-32`, `B3D-WP-05a-106`). Callers supply
/// calendar-resolved period bounds rather than inferring 365-day year lengths.
#[must_use]
pub fn interior_events(
    history: &TreatmentHistory,
    period_bounds: &[(ForestTime, ForestTime)],
) -> Vec<(ForestTime, TreatmentKind)> {
    let mut out = Vec::new();
    for &(at, kind, _, _) in &history.0 {
        if period_bounds
            .iter()
            .any(|&(start, end)| at > start && at < end)
        {
            out.push((at, kind));
        }
    }
    out
}

/// Keyed exact-`WideFrac` systematic resampling of a weighted belief roster so both contrast arms
/// evaluate on the exact same resampled draws (`B3D-WP-05a-87`).
#[allow(clippy::result_large_err)]
pub fn resample_paired_draws(
    draws: &[WorldDraw],
    weights: &[Weight],
    spec: SpecHash,
    kernel_word: u32,
) -> Result<Vec<WorldDraw>, Refusal> {
    if draws.is_empty() || draws.len() != weights.len() {
        return Err(ref_218("growth.contrast.resample.length_mismatch"));
    }
    let mut work = wide_budget()?;
    let mut cums = Vec::with_capacity(weights.len());
    let mut total = WideFrac::integer(0);
    for &w in weights {
        if w < Ratio::ZERO {
            return Err(ref_218("growth.contrast.resample.negative_weight"));
        }
        total = total
            .add(&WideFrac::from_ratio(w), &mut work)
            .map_err(|_| ref_218("growth.contrast.resample.sum"))?;
        cums.push(total.clone());
    }
    if total.numerator().is_zero() {
        return Err(ref_218("growth.contrast.resample.zero_total"));
    }
    let key = identity_key(spec, RealizationIdx(0), "growth.contrast", "resample", "", kernel_word)?;
    let u0_raw = rand::draw_u64(&key, 0);
    let n = draws.len() as u128;
    let denom = TWO_POW_64_U128
        .checked_mul(n)
        .ok_or_else(|| ref_218("growth.contrast.resample.denom_overflow"))?;
    let mut out = Vec::with_capacity(draws.len());
    let mut src = 0usize;
    for i in 0..n {
        let num = u128::from(u0_raw)
            .checked_add(i.checked_mul(TWO_POW_64_U128).ok_or_else(|| ref_218("growth.contrast.resample.num"))?)
            .ok_or_else(|| ref_218("growth.contrast.resample.num"))?;
        let u_frac = WideFrac::new(WideInt::from_u128(num), WideInt::from_u128(denom), &mut work)
            .and_then(|u| u.mul(&total, &mut work))
            .map_err(|_| ref_218("growth.contrast.resample.target"))?;
        while src + 1 < cums.len()
            && u_frac
                .cmp(&cums[src], &mut work)
                .map_err(|_| ref_218("growth.contrast.resample.cmp"))?
                == Ordering::Greater
        {
            src += 1;
        }
        out.push(draws[src].clone());
    }
    Ok(out)
}

/// Grid coordinates and per-axis 5-point line indices for ADR-GROW-04 rule (4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule4Grid {
    pub bands: Vec<TreatmentKind>,
    pub points: Vec<Vec<(TreatmentKind, Ratio)>>,
    pub centre_index: usize,
    pub lines: Vec<[usize; 5]>,
}

/// Construct the canonical deduplicated ADR-GROW-04 rule-4 sensitivity grid over `bands`
/// (`<= 8` distinct [`TreatmentKind`]s): all `2^K` corners (`lambda in {0, 1}`), the centre
/// (`lambda = 1/2`), and for each axis `k`, the five-point line `lambda_k in {0, 1/4, 1/2, 3/4, 1}`
/// through the centre. Produces `5` points for `K = 1`, `13` for `K = 2`, and `289` for `K = 8`.
#[allow(clippy::result_large_err)]
pub fn rule4_grid(bands: &[TreatmentKind]) -> Result<Rule4Grid, Refusal> {
    if bands.len() > MAX_RULE4_BANDS {
        return Err(ref_218("growth.contrast.rule4.too_many_bands"));
    }
    let mut ordered: Vec<(usize, TreatmentKind)> = bands
        .iter()
        .map(|&k| {
            let pos = FluxAxis::ALL
                .iter()
                .position(|a| *a == FluxAxis::Response(k))
                .expect("every TreatmentKind appears in FluxAxis::ALL");
            (pos, k)
        })
        .collect();
    ordered.sort_by_key(|&(pos, _)| pos);
    if ordered.windows(2).any(|w| w[0].1 == w[1].1) {
        return Err(ref_218("growth.contrast.rule4.duplicate_band"));
    }
    let sorted_bands: Vec<TreatmentKind> = ordered.into_iter().map(|(_, k)| k).collect();
    let k = sorted_bands.len();
    if k == 0 {
        return Ok(Rule4Grid {
            bands: Vec::new(),
            points: Vec::new(),
            centre_index: 0,
            lines: Vec::new(),
        });
    }
    let zero = Ratio::ZERO;
    let quarter = Ratio::from_parts(1, 4).expect("1/4");
    let half = Ratio::from_parts(1, 2).expect("1/2");
    let three_quarters = Ratio::from_parts(3, 4).expect("3/4");
    let one = Ratio::ONE;
    let line_lambdas = [zero, quarter, half, three_quarters, one];

    let mut points: Vec<Vec<(TreatmentKind, Ratio)>> = Vec::new();
    let mut index_map: BTreeMap<Vec<(i64, u64)>, usize> = BTreeMap::new();
    let mut intern = |coords: Vec<Ratio>| -> usize {
        let key: Vec<(i64, u64)> = coords.iter().map(|r| (r.num(), r.den())).collect();
        if let Some(&idx) = index_map.get(&key) {
            return idx;
        }
        let idx = points.len();
        let labeled = sorted_bands
            .iter()
            .copied()
            .zip(coords)
            .collect();
        points.push(labeled);
        index_map.insert(key, idx);
        idx
    };

    // 2^K corners.
    let corners = 1usize << k;
    for mask in 0..corners {
        let coords: Vec<Ratio> = (0..k)
            .map(|bit| if (mask >> bit) & 1 == 0 { zero } else { one })
            .collect();
        intern(coords);
    }
    // Centre (1/2, ..., 1/2).
    let centre_coords = vec![half; k];
    let centre_index = intern(centre_coords.clone());
    // Axis lines through centre at {0, 1/4, 1/2, 3/4, 1}.
    let mut lines = Vec::with_capacity(k);
    for axis in 0..k {
        let mut line_idx = [0usize; 5];
        for (s, &lam) in line_lambdas.iter().enumerate() {
            let mut coords = centre_coords.clone();
            coords[axis] = lam;
            line_idx[s] = intern(coords);
        }
        lines.push(line_idx);
    }
    Ok(Rule4Grid {
        bands: sorted_bands,
        points,
        centre_index,
        lines,
    })
}

/// Single evaluated grid point passed back to [`rule4_enclosure`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule4Point {
    pub sign: i8,
    pub scalar: Option<f64>,
    pub out_of_box: bool,
}

/// First failure reason diagnosed by [`rule4_enclosure`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule4Failure {
    OutOfBox,
    ZeroOrSignFlip,
    NonMonotoneLine(TreatmentKind),
}

/// Outcome of the ADR-GROW-04 rule (4) joint response-band enclosure test.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule4Outcome {
    pub passed: bool,
    pub any_zero_or_flip: bool,
    pub evaluated_points: usize,
    pub hull: Option<(f64, f64)>,
    pub failure: Option<Rule4Failure>,
}

/// Point evaluation callback for [`rule4_enclosure`].
pub type Rule4PointEval<'a> = &'a mut dyn FnMut(&[(TreatmentKind, Ratio)]) -> Result<Rule4Point, Refusal>;

/// Evaluate ADR-GROW-04 rule (4) over `bands` using a callback yielding [`Rule4Point`] (`BD-163`).
/// When `bands` is empty, returns a vacuous pass with `evaluated_points = 0`.
#[allow(clippy::result_large_err)]
pub fn rule4_enclosure(
    bands: &[TreatmentKind],
    eval: Rule4PointEval<'_>,
) -> Result<Rule4Outcome, Refusal> {
    let grid = rule4_grid(bands)?;
    if grid.points.is_empty() {
        return Ok(Rule4Outcome {
            passed: true,
            any_zero_or_flip: false,
            evaluated_points: 0,
            hull: None,
            failure: None,
        });
    }
    let mut results = Vec::with_capacity(grid.points.len());
    let mut any_oob = false;
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut all_scalars = true;
    for pt in &grid.points {
        let r = eval(pt)?;
        if r.out_of_box {
            any_oob = true;
        }
        if let Some(s) = r.scalar {
            if !s.is_finite() {
                return Err(ref_218("growth.contrast.rule4.nonfinite_scalar"));
            }
            if s < lo {
                lo = s;
            }
            if s > hi {
                hi = s;
            }
        } else {
            all_scalars = false;
        }
        results.push(r);
    }
    let centre_sign = results[grid.centre_index].sign.signum();
    let any_zero_or_flip = centre_sign == 0
        || results
            .iter()
            .any(|r| r.sign.signum() == 0 || r.sign.signum() != centre_sign);

    let mut non_monotone = None;
    for (axis_idx, line) in grid.lines.iter().enumerate() {
        let mut dir = 0i8;
        for pair in line.windows(2) {
            let (Some(a), Some(b)) = (results[pair[0]].scalar, results[pair[1]].scalar) else {
                break;
            };
            let step_dir = if b > a {
                1
            } else if b < a {
                -1
            } else {
                0
            };
            if step_dir != 0 {
                if dir == 0 {
                    dir = step_dir;
                } else if dir != step_dir {
                    non_monotone = Some(grid.bands[axis_idx]);
                    break;
                }
            }
        }
        if non_monotone.is_some() {
            break;
        }
    }

    let failure = if any_oob {
        Some(Rule4Failure::OutOfBox)
    } else if any_zero_or_flip {
        Some(Rule4Failure::ZeroOrSignFlip)
    } else {
        non_monotone.map(Rule4Failure::NonMonotoneLine)
    };
    Ok(Rule4Outcome {
        passed: failure.is_none(),
        any_zero_or_flip,
        evaluated_points: results.len(),
        hull: all_scalars.then_some((canon_f64(lo), canon_f64(hi))),
        failure,
    })
}

#[allow(clippy::result_large_err)]
fn rule4_enclosure_opaque<V, F>(
    bands: &[TreatmentKind],
    evaluator: &dyn ContrastEvaluator<V>,
    mut eval: F,
) -> Result<Rule4Outcome, Refusal>
where
    F: FnMut(&[(TreatmentKind, Ratio)]) -> Result<(V, bool), Refusal>,
{
    let grid = rule4_grid(bands)?;
    if grid.points.is_empty() {
        return Ok(Rule4Outcome {
            passed: true,
            any_zero_or_flip: false,
            evaluated_points: 0,
            hull: None,
            failure: None,
        });
    }
    let mut vals: Vec<(V, i8, bool)> = Vec::with_capacity(grid.points.len());
    let mut any_oob = false;
    for pt in &grid.points {
        let (v, oob) = eval(pt)?;
        let s = evaluator.signum(&v).signum();
        if oob {
            any_oob = true;
        }
        vals.push((v, s, oob));
    }
    let centre_sign = vals[grid.centre_index].1;
    let any_zero_or_flip = centre_sign == 0 || vals.iter().any(|(_, s, _)| *s == 0 || *s != centre_sign);
    let mut non_monotone = None;
    for (axis_idx, line) in grid.lines.iter().enumerate() {
        let mut dir = 0i8;
        for pair in line.windows(2) {
            let diff = evaluator.sub(&vals[pair[1]].0, &vals[pair[0]].0)?;
            let step_dir = evaluator.signum(&diff).signum();
            if step_dir != 0 {
                if dir == 0 {
                    dir = step_dir;
                } else if dir != step_dir {
                    non_monotone = Some(grid.bands[axis_idx]);
                    break;
                }
            }
        }
        if non_monotone.is_some() {
            break;
        }
    }
    let failure = if any_oob {
        Some(Rule4Failure::OutOfBox)
    } else if any_zero_or_flip {
        Some(Rule4Failure::ZeroOrSignFlip)
    } else {
        non_monotone.map(Rule4Failure::NonMonotoneLine)
    };
    Ok(Rule4Outcome {
        passed: failure.is_none(),
        any_zero_or_flip,
        evaluated_points: vals.len(),
        hull: None,
        failure,
    })
}

/// Output emitted by one arm execution for one `(draw, stand)` pair (`B3D-WP-05a-86`).
#[derive(Clone, Debug, PartialEq)]
pub struct ArmRun {
    pub witnesses: Vec<StepWitness>,
    /// One entry per period/stand-year (`true` iff inside validity box and release support).
    pub in_box: Vec<bool>,
    /// One entry per period/stand-year (`true` iff stepped using a `partial_cycle()` law).
    pub partial_cycle: Vec<bool>,
    /// Optional one entry per period/stand-year (`true` iff hitting outer `1/10` or `>= 9/10` cap
    /// per [`hits_validity_outer_tenth`]). Empty means all `false`.
    pub outer_tenth: Vec<bool>,
    /// Optional explicit treatment-interior-event markers per period (derived via
    /// [`interior_events`]; `B3D-WP-05a-106`). Empty means all `false`.
    pub interior_event_periods: Vec<bool>,
    pub envelope: ProductEnvelopeRef,
}

impl ArmRun {
    /// Construct an [`ArmRun`] with default empty `outer_tenth` and `interior_event_periods`.
    #[must_use]
    pub fn new(
        witnesses: Vec<StepWitness>,
        in_box: Vec<bool>,
        partial_cycle: Vec<bool>,
        envelope: ProductEnvelopeRef,
    ) -> Self {
        Self {
            witnesses,
            in_box,
            partial_cycle,
            outer_tenth: Vec::new(),
            interior_event_periods: Vec::new(),
            envelope,
        }
    }

    #[allow(clippy::result_large_err)]
    fn validate(&self) -> Result<(), Refusal> {
        let n = self.witnesses.len();
        if self.in_box.len() != n || self.partial_cycle.len() != n {
            return Err(ref_218("growth.contrast.arm_run.length_mismatch"));
        }
        if !self.outer_tenth.is_empty() && self.outer_tenth.len() != n {
            return Err(ref_218("growth.contrast.arm_run.outer_tenth_length_mismatch"));
        }
        if !self.interior_event_periods.is_empty() && self.interior_event_periods.len() != n {
            return Err(ref_218("growth.contrast.arm_run.interior_events_length_mismatch"));
        }
        Ok(())
    }
}

/// Borrowed context passed to [`ContrastArm::run`].
pub struct ArmStepContext<'a> {
    pub stand: &'a StandId,
    pub model: Option<&'a dyn GrowthModel>,
    pub view: &'a StandView<'a>,
    pub draw: &'a WorldDraw,
    pub ov: &'a StepOverride,
    pub env: &'a [EnvPeriod],
}

/// Regime arm stepped identically on every shared world draw (`B3D-WP-05a-86`).
/// `BD-184` implements this for compiled regimes; `BD-885` reuses it for flip margins.
pub trait ContrastArm {
    fn regime(&self) -> RegimeId;

    /// Distinct [`TreatmentKind`] response cards applied by this arm (used to short-circuit unused
    /// `FluxAxis::Response(k)` neutralization runs and form the rule-4 joint sensitivity grid).
    fn applied_treatments(&self) -> &[TreatmentKind] {
        &[]
    }

    #[allow(clippy::result_large_err)]
    fn run(&self, ctl: &KernelCtl<'_>, step: &ArmStepContext<'_>) -> Result<ArmRun, StepRefusal>;
}

/// Input request for [`regime_contrast`] (`B3D-WP-05a-86`, `-89`, `-107`).
pub struct ContrastRequest<'a, V> {
    pub arm_a: &'a dyn ContrastArm,
    pub arm_b: &'a dyn ContrastArm,
    pub spec_hash: SpecHash,
    pub set: RealizationSetId,
    /// Shared world draws for `set` in strictly ascending `r` order (`INV-GROW-3`).
    pub draws: &'a [WorldDraw],
    pub members: &'a [AxisMember],
    pub stands: &'a [StandId],
    /// Optional initial slab looked up by `(draw.r.0, 0, stand)`; empty `StandView` is passed when
    /// absent (e.g., algebraic fixture arms).
    pub slab: Option<&'a WorldTreeSlab>,
    pub model: Option<&'a dyn GrowthModel>,
    pub env: &'a [EnvPeriod],
    pub currency: ContrastCurrency,
    /// Caller's physical unit recorded on [`RegimeContrast::out_of_box_value`].
    pub physical_unit: MeasUnit,
    pub evaluator: Option<&'a dyn ContrastEvaluator<V>>,
    pub conversions: Option<&'a ConversionContext<'a>>,
    pub horizon_y: u16,
    pub h_cal_y: u16,
    pub h_cal_record: Option<VintageSplitId>,
    /// Must be `None`; supplying `Some(_)` always refuses `FFOREST-REF-708` (exit 3).
    pub mechanism_axes: Option<Vec<FluxAxis>>,
    /// Optional `[BoundaryConvergence(128, 1), BoundaryConvergence(64, 8)]` sets checked for
    /// action-facing contrasts (`B3D-WP-05a-17`, `-107`).
    pub convergence: Option<[&'a RealizationSet; 2]>,
}

pub(super) struct RosterSlice<'a> {
    pub(super) spec_hash: SpecHash,
    pub(super) set_id: RealizationSetId,
    pub(super) draws: &'a [WorldDraw],
}

pub(super) fn check_roster(roster: &RosterSlice<'_>) -> Result<(), Refusal> {
    if roster.draws.is_empty() {
        return Err(ref_703("growth.contrast.empty_roster"));
    }
    let mut prev: Option<u32> = None;
    for d in roster.draws {
        d.validate()?;
        if let Some(p) = prev
            && d.r.0 <= p
        {
            return Err(ref_703("growth.contrast.unsorted_or_duplicate_draw"));
        }
        prev = Some(d.r.0);
    }
    if RealizationSet::compute_id(roster.spec_hash, roster.draws) != roster.set_id {
        return Err(ref_703("growth.contrast.realization_set_mismatch"));
    }
    Ok(())
}

pub(super) fn canonical_stands(stands: &[StandId]) -> Result<Vec<StandId>, Refusal> {
    if stands.is_empty() {
        return Err(ref_218("growth.contrast.empty_stands"));
    }
    let mut ordered = stands.to_vec();
    ordered.sort_by(|a, b| a.as_str().as_bytes().cmp(b.as_str().as_bytes()));
    if ordered.windows(2).any(|w| w[0] == w[1]) {
        return Err(ref_218("growth.contrast.duplicate_stand"));
    }
    Ok(ordered)
}

pub(super) fn applied_band_union(
    arm_a: &dyn ContrastArm,
    arm_b: &dyn ContrastArm,
) -> Vec<TreatmentKind> {
    let mut set = BTreeSet::new();
    for &k in arm_a.applied_treatments().iter().chain(arm_b.applied_treatments()) {
        if let Some(pos) = FluxAxis::ALL.iter().position(|a| *a == FluxAxis::Response(k)) {
            set.insert(pos);
        }
    }
    set.into_iter()
        .filter_map(|pos| match FluxAxis::ALL[pos] {
            FluxAxis::Response(k) => Some(k),
            _ => None,
        })
        .collect()
}

pub(super) struct StepRunner<'a, V> {
    pub(super) ctl: &'a KernelCtl<'a>,
    pub(super) req: &'a ContrastRequest<'a, V>,
    pub(super) stands: &'a [StandId],
    pub(super) empty_slab: &'a WorldTreeSlab,
    pub(super) charge_years: u64,
    pub(super) phys_currency: PhysicalCurrency,
    pub(super) oob_currency: PhysicalCurrency,
}

impl<V> StepRunner<'_, V> {
    #[allow(clippy::result_large_err)]
    fn step_one(
        &self,
        meter: &mut WorkMeter<'_>,
        arm: &dyn ContrastArm,
        stand: &StandId,
        draw: &WorldDraw,
        ov: &StepOverride,
    ) -> Result<Result<ArmRun, (FluxAxis, MemberId)>, Refusal> {
        meter.checkpoint().map_err(map_kernel_stop)?;
        if self.charge_years > 0 {
            meter
                .step_stand_years(self.charge_years)
                .map_err(map_kernel_stop)?;
        }
        let key = crate::state::TreeListKey {
            realization: draw.r.0,
            particle: 0,
            stand: stand.clone(),
        };
        let view = self.req.slab.and_then(|s| s.stand(&key)).unwrap_or_else(|| {
            self.empty_slab
                .stand(&crate::state::TreeListKey {
                    realization: 0,
                    particle: 0,
                    stand: self.empty_slab.keys()[0].stand.clone(),
                })
                .expect("sentinel empty stand exists")
        });
        let ctx = ArmStepContext {
            stand,
            model: self.req.model,
            view: &view,
            draw,
            ov,
            env: self.req.env,
        };
        match arm.run(self.ctl, &ctx) {
            Ok(run) => {
                run.validate()?;
                Ok(Ok(run))
            }
            Err(StepRefusal::OutsideValidity { axis, member }) => Ok(Err((axis, member))),
            Err(other) => Err(other.to_refusal()),
        }
    }

    #[allow(clippy::result_large_err)]
    pub(super) fn eval_draw_physical(
        &self,
        meter: &mut WorkMeter<'_>,
        draw: &WorldDraw,
        ov: &StepOverride,
        currency: PhysicalCurrency,
    ) -> Result<(f64, bool), Refusal> {
        let mut delta = 0.0_f64;
        let mut oob = false;
        for stand in self.stands {
            let ra = match self.step_one(meter, self.req.arm_a, stand, draw, ov)? {
                Ok(r) => r,
                Err(_) => return Ok((0.0, true)),
            };
            let rb = match self.step_one(meter, self.req.arm_b, stand, draw, ov)? {
                Ok(r) => r,
                Err(_) => return Ok((0.0, true)),
            };
            if ra.in_box.iter().any(|&ok| !ok) || rb.in_box.iter().any(|&ok| !ok) {
                oob = true;
            }
            let ya = arm_production(&ra.witnesses, currency, self.req.conversions)?;
            let yb = arm_production(&rb.witnesses, currency, self.req.conversions)?;
            delta += yb - ya;
        }
        if !delta.is_finite() {
            return Err(ref_218("growth.contrast.delta.nonfinite"));
        }
        Ok((canon_f64(delta), oob))
    }

    #[allow(clippy::result_large_err)]
    fn eval_draw_valued(
        &self,
        meter: &mut WorkMeter<'_>,
        evaluator: &dyn ContrastEvaluator<V>,
        draw: &WorldDraw,
        ov: &StepOverride,
    ) -> Result<Option<(V, bool)>, Refusal> {
        let mut acc: Option<V> = None;
        let mut oob = false;
        for stand in self.stands {
            let ra = match self.step_one(meter, self.req.arm_a, stand, draw, ov)? {
                Ok(r) => r,
                Err(_) => return Ok(None),
            };
            let rb = match self.step_one(meter, self.req.arm_b, stand, draw, ov)? {
                Ok(r) => r,
                Err(_) => return Ok(None),
            };
            if ra.in_box.iter().any(|&ok| !ok) || rb.in_box.iter().any(|&ok| !ok) {
                oob = true;
            }
            let va = evaluator.eval(draw.r, &ra.witnesses, &ra.envelope);
            let vb = evaluator.eval(draw.r, &rb.witnesses, &rb.envelope);
            let diff = evaluator.sub(&vb, &va)?;
            acc = Some(match acc {
                None => diff,
                Some(prev) => evaluator.add(&prev, &diff)?,
            });
        }
        Ok(acc.map(|v| (v, oob)))
    }
}

pub(super) fn make_sentinel_empty_slab() -> WorldTreeSlab {
    let lk = crate::state::ListKey {
        r: RealizationIdx(0),
        j: 0,
        stand: StandId::new("sentinel-empty").expect("valid sentinel stand id"),
    };
    WorldTreeSlab::from_lists_with_slack(vec![(lk, crate::state::RecordStage::new())], 0)
        .expect("empty sentinel slab constructs")
}

fn quantize_ratio_10k(num: f64, den: f64) -> Result<Ratio, Refusal> {
    if !num.is_finite() || !den.is_finite() || den <= 0.0 || num <= 0.0 {
        return Ok(Ratio::ZERO);
    }
    let mut work = wide_budget()?;
    let nw = binary64(num, &mut work).map_err(|_| ref_218("growth.contrast.ratio10k.num"))?;
    let dw = binary64(den, &mut work).map_err(|_| ref_218("growth.contrast.ratio10k.den"))?;
    let scale = WideFrac::integer(i128::from(FLUX_DENOMINATOR));
    let scaled = nw
        .mul(&scale, &mut work)
        .and_then(|x| x.div(&dw, &mut work))
        .map_err(|_| ref_218("growth.contrast.ratio10k.div"))?;
    let (q, r) = scaled
        .numerator()
        .div_rem(scaled.denominator(), &mut work)
        .map_err(|_| ref_218("growth.contrast.ratio10k.div_rem"))?;
    let mut ticks = q
        .to_i128()
        .ok()
        .and_then(|v| i64::try_from(v).ok())
        .ok_or_else(|| ref_218("growth.contrast.ratio10k.overflow"))?;
    let twice_r = r
        .shl(1, &mut work)
        .map_err(|_| ref_218("growth.contrast.ratio10k.shl"))?;
    match twice_r
        .cmp(scaled.denominator(), &mut work)
        .map_err(|_| ref_218("growth.contrast.ratio10k.cmp"))?
    {
        Ordering::Greater => ticks = ticks.saturating_add(1),
        Ordering::Equal if ticks % 2 != 0 => ticks = ticks.saturating_add(1),
        _ => {}
    }
    Ratio::from_parts(ticks, FLUX_DENOMINATOR).map_err(|_| ref_218("growth.contrast.ratio10k.ratio"))
}

struct RosterEvaluation {
    contrast: RegimeContrast,
    ref_sign: i8,
    valid_indices: Vec<usize>,
    default_phys_mean: Option<f64>,
}

fn evaluate_single_roster<V>(
    runner: &StepRunner<'_, V>,
    meter: &mut WorkMeter<'_>,
    roster: &RosterSlice<'_>,
    evaluator: Option<&dyn ContrastEvaluator<V>>,
) -> Result<RosterEvaluation, Refusal> {
    check_roster(roster)?;
    let w_count = roster.draws.len();
    let has_incoherent = roster
        .draws
        .iter()
        .any(|d| d.coherence == CoherenceMode::AdversarialIncoherent);

    let default_ov = StepOverride::default();
    let mut out_a = BTreeSet::new();
    let mut out_b = BTreeSet::new();
    let mut axis_out_draws: BTreeMap<FluxAxis, BTreeSet<RealizationIdx>> = BTreeMap::new();
    let mut member_oob_counts: BTreeMap<MemberId, u32> = BTreeMap::new();
    let mut evaluated_cells: u32 = 0;
    let mut oob_cells: u32 = 0;
    let mut edge_or_oob_cells: u32 = 0;
    let mut partial_cycle_cells: u32 = 0;
    let mut oob_delta_sum = 0.0_f64;

    let mut full_phys_cubic: Vec<Option<f64>> = vec![None; w_count];
    let mut full_phys_curr: Vec<Option<f64>> = vec![None; w_count];
    let mut full_valued: Vec<Option<V>> = (0..w_count).map(|_| None).collect();

    for (d_idx, draw) in roster.draws.iter().enumerate() {
        let mut draw_cubic = 0.0_f64;
        let mut draw_curr = 0.0_f64;
        let mut draw_val: Option<V> = None;
        let mut draw_refused_oob = false;
        let primary_member = draw.members.as_slice().first().map(|(_, m)| m.clone());

        for stand in runner.stands {
            let ra = match runner.step_one(meter, runner.req.arm_a, stand, draw, &default_ov)? {
                Ok(r) => r,
                Err((axis, member)) => {
                    out_a.insert(draw.r);
                    axis_out_draws.entry(axis).or_default().insert(draw.r);
                    *member_oob_counts.entry(member).or_insert(0) += 1;
                    evaluated_cells = evaluated_cells.saturating_add(1);
                    oob_cells = oob_cells.saturating_add(1);
                    edge_or_oob_cells = edge_or_oob_cells.saturating_add(1);
                    draw_refused_oob = true;
                    continue;
                }
            };
            let rb = match runner.step_one(meter, runner.req.arm_b, stand, draw, &default_ov)? {
                Ok(r) => r,
                Err((axis, member)) => {
                    out_b.insert(draw.r);
                    axis_out_draws.entry(axis).or_default().insert(draw.r);
                    *member_oob_counts.entry(member).or_insert(0) += 1;
                    evaluated_cells = evaluated_cells.saturating_add(1);
                    oob_cells = oob_cells.saturating_add(1);
                    edge_or_oob_cells = edge_or_oob_cells.saturating_add(1);
                    draw_refused_oob = true;
                    continue;
                }
            };
            let n_p = ra.witnesses.len().max(rb.witnesses.len());
            if ra.witnesses.len() != rb.witnesses.len() {
                return Err(ref_218("growth.contrast.paired_period_count_mismatch"));
            }
            for t in 0..n_p {
                meter.checkpoint().map_err(map_kernel_stop)?;
                evaluated_cells = evaluated_cells.saturating_add(1);
                let a_in = ra.in_box[t];
                let b_in = rb.in_box[t];
                if !a_in {
                    out_a.insert(draw.r);
                }
                if !b_in {
                    out_b.insert(draw.r);
                }
                let cell_oob = !a_in || !b_in;
                if cell_oob {
                    oob_cells = oob_cells.saturating_add(1);
                    if let Some(ref m) = primary_member {
                        *member_oob_counts.entry(m.clone()).or_insert(0) += 1;
                    }
                    let pa = period_production(&ra.witnesses[t], runner.oob_currency, runner.req.conversions)?;
                    let pb = period_production(&rb.witnesses[t], runner.oob_currency, runner.req.conversions)?;
                    oob_delta_sum += pb - pa;
                }
                let a_edge = ra.outer_tenth.get(t).copied().unwrap_or(false);
                let b_edge = rb.outer_tenth.get(t).copied().unwrap_or(false);
                if cell_oob || a_edge || b_edge {
                    edge_or_oob_cells = edge_or_oob_cells.saturating_add(1);
                }
                let a_pc = ra.partial_cycle[t]
                    || ra.interior_event_periods.get(t).copied().unwrap_or(false);
                let b_pc = rb.partial_cycle[t]
                    || rb.interior_event_periods.get(t).copied().unwrap_or(false);
                if a_pc || b_pc {
                    partial_cycle_cells = partial_cycle_cells.saturating_add(1);
                }
            }
            let ya_c = arm_production(&ra.witnesses, PhysicalCurrency::Cubic, None)?;
            let yb_c = arm_production(&rb.witnesses, PhysicalCurrency::Cubic, None)?;
            draw_cubic += yb_c - ya_c;

            let ya_p = if runner.phys_currency == PhysicalCurrency::Cubic {
                ya_c
            } else {
                arm_production(&ra.witnesses, runner.phys_currency, runner.req.conversions)?
            };
            let yb_p = if runner.phys_currency == PhysicalCurrency::Cubic {
                yb_c
            } else {
                arm_production(&rb.witnesses, runner.phys_currency, runner.req.conversions)?
            };
            draw_curr += yb_p - ya_p;

            if let Some(ev) = evaluator {
                let va = ev.eval(draw.r, &ra.witnesses, &ra.envelope);
                let vb = ev.eval(draw.r, &rb.witnesses, &rb.envelope);
                let diff = ev.sub(&vb, &va)?;
                draw_val = Some(match draw_val {
                    None => diff,
                    Some(prev) => ev.add(&prev, &diff)?,
                });
            }
        }
        if !draw_refused_oob {
            full_phys_cubic[d_idx] = Some(canon_f64(draw_cubic));
            full_phys_curr[d_idx] = Some(canon_f64(draw_curr));
            full_valued[d_idx] = draw_val;
        }
    }

    // INV-GROW-4: an all-out axis refuses FFOREST-REF-700 (exit 3).
    for (axis, rs) in &axis_out_draws {
        if rs.len() == w_count {
            return Err(ref_700(&format!(
                "growth.contrast.all_out_axis.{}",
                axis.axis_text().replace(['(', ')'], "_")
            )));
        }
    }

    let equal_weights: Vec<(RealizationIdx, Weight)> =
        roster.draws.iter().map(|d| (d.r, Ratio::ONE)).collect();
    let pv = paired_validity(&equal_weights, &out_a, &out_b)?;
    let valid_set: BTreeSet<RealizationIdx> = pv.valid.iter().copied().collect();
    let excluded_rs: Vec<RealizationIdx> = roster
        .draws
        .iter()
        .map(|d| d.r)
        .filter(|r| !valid_set.contains(r))
        .collect();
    let valid_indices: Vec<usize> = roster
        .draws
        .iter()
        .enumerate()
        .filter_map(|(i, d)| valid_set.contains(&d.r).then_some(i))
        .collect();

    // Validity report (G-VBOX).
    let mut validity = ValidityReport::from_counts(member_oob_counts, evaluated_cells)?;
    validity.out_share = if evaluated_cells == 0 {
        Ratio::ZERO
    } else {
        Ratio::from_parts(i64::from(oob_cells), u64::from(evaluated_cells))
            .map_err(|_| ref_218("growth.contrast.validity.out_share"))?
    };
    let oob_mean = if w_count == 0 {
        0.0
    } else {
        canon_f64(oob_delta_sum / (w_count as f64))
    };
    let (out_of_box_value, out_of_box_rounding) =
        quantize_oob_half_even_scale6(OobPhysicalValue(oob_mean), runner.req.physical_unit)?;

    // Reference sign, sign_mass (÷ W original roster; B3D-WP-05a-87), and by_r hash (B3D-WP-05a-92).
    let mut draw_signs: Vec<(usize, i8)> = Vec::with_capacity(valid_indices.len());
    let (ref_sign, by_r) = if let Some(ev) = evaluator {
        let mut sum_v: Option<V> = None;
        let mut valid_digests = Vec::with_capacity(valid_indices.len());
        for &idx in &valid_indices {
            let v = full_valued[idx]
                .take()
                .ok_or_else(|| ref_218("growth.contrast.missing_valued_delta"))?;
            draw_signs.push((idx, ev.signum(&v).signum()));
            valid_digests.push((roster.draws[idx].r, ev.digest(&v)));
            sum_v = Some(match sum_v {
                None => v,
                Some(prev) => ev.add(&prev, &v)?,
            });
        }
        let rsign = sum_v.as_ref().map_or(0, |s| ev.signum(s).signum());
        let (_, hash) = evaluated_by_r_digest(&valid_digests, &excluded_rs)?;
        (rsign, hash)
    } else {
        let mut sum_p = 0.0_f64;
        let mut valid_pairs = Vec::with_capacity(valid_indices.len());
        for &idx in &valid_indices {
            let d = full_phys_curr[idx].unwrap_or(0.0);
            let s = if d > 0.0 {
                1
            } else if d < 0.0 {
                -1
            } else {
                0
            };
            draw_signs.push((idx, s));
            valid_pairs.push((roster.draws[idx].r, FluxMagnitudeSigned(d)));
            sum_p += d;
        }
        let rsign = if sum_p > 0.0 {
            1
        } else if sum_p < 0.0 {
            -1
        } else {
            0
        };
        let (_, hash) = physical_by_r_digest(&valid_pairs, &excluded_rs)?;
        (rsign, hash)
    };

    let matching_draws = if ref_sign == 0 {
        0i64
    } else {
        draw_signs.iter().filter(|&&(_, s)| s == ref_sign).count() as i64
    };
    let sign_mass_ratio = Ratio::from_parts(matching_draws, w_count as u64)
        .map_err(|_| ref_218("growth.contrast.sign_mass.ratio"))?;
    let sign_mass_f32 = (matching_draws as f64 / w_count as f64) as f32;
    let four_fifths = Ratio::from_parts(4, 5).expect("4/5");
    let rule1_pass = ref_sign != 0 && sign_mass_ratio >= four_fifths;

    // 14-axis physical Cubic flux decomposition (INV-GROW-10).
    let applied_bands = applied_band_union(runner.req.arm_a, runner.req.arm_b);
    let applied_set: BTreeSet<TreatmentKind> = applied_bands.iter().copied().collect();
    let mut abs_fluxes = [FluxMagnitude(0.0); 14];
    let mut signed_mort_diff_sum = 0.0_f64;
    let mut mean_full_cubic = 0.0_f64;
    if !valid_indices.is_empty() {
        let denom_valid = valid_indices.len() as f64;
        mean_full_cubic = valid_indices
            .iter()
            .map(|&i| full_phys_cubic[i].unwrap_or(0.0))
            .sum::<f64>()
            / denom_valid;
        for (axis_idx, &axis) in FluxAxis::ALL.iter().enumerate() {
            if let FluxAxis::Response(kind) = axis
                && !applied_set.contains(&kind)
            {
                continue;
            }
            let ov = StepOverride {
                neutralize: Some(axis),
                ..StepOverride::default()
            };
            let mut abs_sum = 0.0_f64;
            let mut signed_sum = 0.0_f64;
            for &d_idx in &valid_indices {
                let draw = &roster.draws[d_idx];
                let full_d = full_phys_cubic[d_idx].unwrap_or(0.0);
                let (neut_d, _) =
                    runner.eval_draw_physical(meter, draw, &ov, PhysicalCurrency::Cubic)?;
                let diff = full_d - neut_d;
                abs_sum += diff.abs();
                signed_sum += diff;
            }
            abs_fluxes[axis_idx] = FluxMagnitude(abs_sum / denom_valid);
            if matches!(
                axis,
                FluxAxis::BackgroundMortality | FluxAxis::MaxDensity
            ) {
                signed_mort_diff_sum += signed_sum / denom_valid;
            }
        }
    }
    let (flux, mechanism_axes) = quantize_flux_shares(&abs_fluxes)?;

    // Rules (2) & (3) and G-LINEAGE over members selected by valid draws on mechanism_axes.
    let member_by_key: BTreeMap<(FluxAxis, &str), &AxisMember> = runner
        .req
        .members
        .iter()
        .map(|m| ((m.axis, m.id.as_str()), m))
        .collect();
    let mut rule2_pass = !mechanism_axes.is_empty();
    let mut rule3_pass = !mechanism_axes.is_empty();
    let mut forms_set: BTreeSet<FormLineage> = BTreeSet::new();
    let mut data_set: BTreeSet<DataLineage> = BTreeSet::new();
    let mut selected_members_unique: BTreeMap<&str, &AxisMember> = BTreeMap::new();
    let mut min_form_variants = usize::MAX;

    for &axis in &mechanism_axes {
        let mut selected_ids: BTreeSet<&str> = BTreeSet::new();
        let mut form_tags: BTreeSet<u8> = BTreeSet::new();
        for &d_idx in &valid_indices {
            if let Some(mid) = roster.draws[d_idx].members.get(axis) {
                selected_ids.insert(mid.as_str());
                if let Some(&member) = member_by_key.get(&(axis, mid.as_str())) {
                    form_tags.insert(form_lineage_variant_tag(&member.form));
                    forms_set.insert(member.form.clone());
                    data_set.insert(member.data.clone());
                    selected_members_unique.insert(member.id.as_str(), member);
                }
            }
        }
        if selected_ids.len() < 2 {
            rule2_pass = false;
        }
        if form_tags.len() < 2 {
            rule3_pass = false;
        }
        if form_tags.len() < min_form_variants {
            min_form_variants = form_tags.len();
        }
    }
    let forms_spanned: Vec<FormLineage> = forms_set.into_iter().collect();
    let data_spanned: Vec<DataLineage> = data_set.into_iter().collect();
    let source_refs: Vec<&DataLineage> = selected_members_unique.values().map(|m| &m.data).collect();
    let data_overlap = compute_data_overlap(&source_refs)?;

    // Rule (4): joint response-band enclosure across all applied TreatmentKind cards.
    let rule4 = if applied_bands.is_empty() {
        Rule4Outcome {
            passed: true,
            any_zero_or_flip: false,
            evaluated_points: 0,
            hull: None,
            failure: None,
        }
    } else if valid_indices.is_empty() {
        Rule4Outcome {
            passed: false,
            any_zero_or_flip: true,
            evaluated_points: 0,
            hull: None,
            failure: Some(Rule4Failure::OutOfBox),
        }
    } else if let Some(ev) = evaluator {
        rule4_enclosure_opaque(&applied_bands, ev, |pt| {
            let ov = StepOverride {
                response_at: pt.to_vec(),
                ..StepOverride::default()
            };
            let mut sum: Option<V> = None;
            let mut oob = false;
            for &d_idx in &valid_indices {
                match runner.eval_draw_valued(meter, ev, &roster.draws[d_idx], &ov)? {
                    None => oob = true,
                    Some((dv, draw_oob)) => {
                        if draw_oob {
                            oob = true;
                        }
                        sum = Some(match sum {
                            None => dv,
                            Some(prev) => ev.add(&prev, &dv)?,
                        });
                    }
                }
            }
            let total = match sum {
                Some(v) => v,
                None => {
                    return Err(ref_700("growth.contrast.rule4.no_valid_draws"));
                }
            };
            Ok((total, oob))
        })?
    } else {
        rule4_enclosure(&applied_bands, &mut |pt| {
            let ov = StepOverride {
                response_at: pt.to_vec(),
                ..StepOverride::default()
            };
            if valid_indices.is_empty() {
                return Ok(Rule4Point {
                    sign: 0,
                    scalar: Some(0.0),
                    out_of_box: true,
                });
            }
            let mut sum = 0.0_f64;
            let mut oob = false;
            for &d_idx in &valid_indices {
                let (d, draw_oob) =
                    runner.eval_draw_physical(meter, &roster.draws[d_idx], &ov, runner.phys_currency)?;
                if draw_oob {
                    oob = true;
                }
                sum += d;
            }
            let mean = canon_f64(sum / (valid_indices.len() as f64));
            let sign = if mean > 0.0 {
                1
            } else if mean < 0.0 {
                -1
            } else {
                0
            };
            Ok(Rule4Point {
                sign,
                scalar: Some(mean),
                out_of_box: oob,
            })
        })?
    };

    // Calibration flag (G-HCAL, B3D-WP-05a-89, B3D-WP-05a-94).
    let calibration = if has_incoherent {
        CalibrationFlag::Uncalibrated
    } else if runner.req.h_cal_y > 0 && runner.req.horizon_y <= runner.req.h_cal_y {
        match runner.req.h_cal_record {
            Some(split) => CalibrationFlag::HindcastOnly { split },
            None => CalibrationFlag::NotCalibratable {
                reason: NotCalibReason::HorizonBeyondRecord,
            },
        }
    } else {
        CalibrationFlag::NotCalibratable {
            reason: NotCalibReason::HorizonBeyondRecord,
        }
    };

    // Emit all six §27.11 detectors in canonical GrowthDetectorKind order.
    let mort_metric = if mean_full_cubic > 0.0 {
        quantize_ratio_10k(signed_mort_diff_sum, mean_full_cubic)?
    } else {
        Ratio::ZERO
    };
    let three_fifths = Ratio::from_parts(3, 5).expect("3/5");
    let f_mort = GrowthDetectorFinding {
        kind: GrowthDetectorKind::MortalityCapture,
        fired: mort_metric > three_fifths,
        blocking: false,
        metric: mort_metric,
        threshold: three_fifths,
        overlap: None,
    };

    let edge_metric = if evaluated_cells == 0 {
        Ratio::ZERO
    } else {
        Ratio::from_parts(i64::from(edge_or_oob_cells), u64::from(evaluated_cells))
            .map_err(|_| ref_218("growth.contrast.detector.validity_edge"))?
    };
    let mut member_sign_disagreement = false;
    'disagree: for i in 0..draw_signs.len() {
        let (idx_i, si) = draw_signs[i];
        if si == 0 {
            continue;
        }
        for &(idx_j, sj) in draw_signs.iter().skip(i + 1) {
            if sj == 0 || si == sj {
                continue;
            }
            if mechanism_axes.iter().any(|&ax| {
                roster.draws[idx_i].members.get(ax) != roster.draws[idx_j].members.get(ax)
            }) {
                member_sign_disagreement = true;
                break 'disagree;
            }
        }
    }
    let one_tenth = Ratio::from_parts(1, 10).expect("1/10");
    let f_edge = GrowthDetectorFinding {
        kind: GrowthDetectorKind::ValidityEdge,
        fired: validity.out_share > Ratio::ZERO
            || (edge_metric > Ratio::ZERO && member_sign_disagreement),
        blocking: false,
        metric: edge_metric,
        threshold: one_tenth,
        overlap: None,
    };

    let tr_metric = if rule4.any_zero_or_flip {
        Ratio::ONE
    } else {
        Ratio::ZERO
    };
    let f_tr = GrowthDetectorFinding {
        kind: GrowthDetectorKind::TreatmentResponseSensitive,
        fired: rule4.any_zero_or_flip,
        blocking: false,
        metric: tr_metric,
        threshold: Ratio::ONE,
        overlap: None,
    };

    let pc_metric = if evaluated_cells == 0 {
        Ratio::ZERO
    } else {
        Ratio::from_parts(i64::from(partial_cycle_cells), u64::from(evaluated_cells))
            .map_err(|_| ref_218("growth.contrast.detector.partial_cycle"))?
    };
    let f_pc = GrowthDetectorFinding {
        kind: GrowthDetectorKind::PartialCycleSensitive,
        fired: pc_metric > Ratio::ZERO,
        blocking: false,
        metric: pc_metric,
        threshold: Ratio::ZERO,
        overlap: None,
    };

    let form_mono_fired = !mechanism_axes.is_empty() && min_form_variants < 2;
    let form_metric = if mechanism_axes.is_empty() {
        Ratio::ZERO
    } else {
        Ratio::from_parts(min_form_variants as i64, 1).expect("small integer ratio")
    };
    let f_form = GrowthDetectorFinding {
        kind: GrowthDetectorKind::FormLineageMonoculture,
        fired: form_mono_fired,
        blocking: true,
        metric: form_metric,
        threshold: Ratio::from_parts(2, 1).expect("2/1"),
        overlap: None,
    };

    let half = Ratio::from_parts(1, 2).expect("1/2");
    let (data_metric, data_fired) = match data_overlap {
        Known::Is(v) => (v, v >= half),
        Known::Unknown(_) => (Ratio::ONE, true),
    };
    let f_data = GrowthDetectorFinding {
        kind: GrowthDetectorKind::DataLineageMonoculture,
        fired: data_fired,
        blocking: false,
        metric: data_metric,
        threshold: half,
        overlap: Some(data_overlap.clone()),
    };

    let detectors = vec![f_mort, f_edge, f_tr, f_pc, f_form, f_data];
    let any_blocking = detectors.iter().any(|d| d.blocking && d.fired);
    let certified = rule1_pass
        && rule2_pass
        && rule3_pass
        && rule4.passed
        && pv.excluded_mass == Ratio::ZERO
        && !any_blocking
        && !has_incoherent;

    let contrast = RegimeContrast {
        a: runner.req.arm_a.regime(),
        b: runner.req.arm_b.regime(),
        currency: runner.req.currency,
        by_r,
        sign_mass: if sign_mass_f32 == 0.0 {
            0.0
        } else {
            sign_mass_f32
        },
        flux,
        mechanism_axes,
        forms_spanned,
        data_spanned,
        data_overlap,
        calibration,
        h_cal_y: runner.req.h_cal_y,
        validity,
        out_of_box_value,
        out_of_box_rounding,
        excluded_mass: pv.excluded_mass,
        detectors,
        flip_margin: Vec::new(),
        certified,
        convergence: None,
    };
    let default_phys_mean = if valid_indices.is_empty() {
        None
    } else {
        let sum = valid_indices
            .iter()
            .fold(0.0_f64, |acc, &idx| acc + full_phys_curr[idx].unwrap_or(0.0));
        if !sum.is_finite() {
            return Err(ref_218("growth.contrast.default_phys_mean.nonfinite"));
        }
        Some(canon_f64(sum / (valid_indices.len() as f64)))
    };

    Ok(RosterEvaluation {
        contrast,
        ref_sign,
        valid_indices,
        default_phys_mean,
    })
}

fn verdict_of(certified: bool, ref_sign: i8) -> ContrastVerdict {
    if !certified {
        ContrastVerdict::Indeterminate
    } else if ref_sign > 0 {
        ContrastVerdict::CertifiedPositive
    } else if ref_sign < 0 {
        ContrastVerdict::CertifiedNegative
    } else {
        ContrastVerdict::Indeterminate
    }
}

/// Evaluate and certify a paired growth regime contrast (`ADR-GROW-04`, `BD-163`,
/// `BitwisePortable`).
///
/// Refuses:
/// - `FFOREST-REF-708` (exit 3) when `req.mechanism_axes` is `Some(_)`.
/// - `FFOREST-REF-703` (exit 3) when `req.draws` (or any convergence roster) is empty, unsorted,
///   duplicated, or does not hash to its declared `RealizationSetId`.
/// - `FFOREST-REF-700` (exit 3) when every realization is rejected outside validity on an axis.
/// - `FFOREST-REF-242` on cooperative cancellation or `stand_years` budget exhaustion.
/// - `FFOREST-REF-218` on unsupported determinism class, missing/mismatched `ContrastEvaluator`,
///   empty/duplicate stands, or invalid `ArmRun` shapes.
/// - Any `Refusal` emitted by `ContrastEvaluator::{sub, add}` or `apply_card`.
#[allow(clippy::result_large_err)]
pub fn regime_contrast<V>(
    ctl: &KernelCtl<'_>,
    req: &ContrastRequest<'_, V>,
) -> Result<RegimeContrast, Refusal> {
    if !DeterminismClass::BitwisePortable.satisfies(ctl.determinism) {
        return Err(ref_218("growth.contrast.determinism_unsupported"));
    }
    if req.mechanism_axes.is_some() {
        return Err(ref_708("growth.contrast.mechanism_axes_declared"));
    }
    let (phys_currency, oob_currency, evaluator) = match req.currency {
        ContrastCurrency::Physical(p) => {
            let eff = match p {
                PhysicalCurrency::ProductEnvelope => PhysicalCurrency::Cubic,
                other => other,
            };
            (eff, eff, None)
        }
        ContrastCurrency::Evaluated { evaluator: id } => {
            let ev = req
                .evaluator
                .ok_or_else(|| ref_218("growth.contrast.missing_evaluator"))?;
            if ev.id() != id {
                return Err(ref_218("growth.contrast.evaluator_id_mismatch"));
            }
            (PhysicalCurrency::Cubic, PhysicalCurrency::Cubic, Some(ev))
        }
    };
    let stands = canonical_stands(req.stands)?;
    let empty_slab = make_sentinel_empty_slab();
    let charge_years = u64::from(req.horizon_y);
    let runner = StepRunner {
        ctl,
        req,
        stands: &stands,
        empty_slab: &empty_slab,
        charge_years,
        phys_currency,
        oob_currency,
    };
    let mut meter = ctl.meter();
    meter.checkpoint().map_err(map_kernel_stop)?;

    let main_roster = RosterSlice {
        spec_hash: req.spec_hash,
        set_id: req.set,
        draws: req.draws,
    };
    let main_eval = evaluate_single_roster(&runner, &mut meter, &main_roster, evaluator)?;
    let mut result = main_eval.contrast;
    let main_sign = main_eval.ref_sign;

    if let Some([set_w128, set_rs8]) = req.convergence {
        set_w128
            .validate()
            .map_err(|_| ref_703("growth.contrast.convergence.w128_invalid"))?;
        set_rs8
            .validate()
            .map_err(|_| ref_703("growth.contrast.convergence.rs8_invalid"))?;
        let r_w = RosterSlice {
            spec_hash: set_w128.spec,
            set_id: set_w128.id,
            draws: set_w128.draws(),
        };
        let r_rs = RosterSlice {
            spec_hash: set_rs8.spec,
            set_id: set_rs8.id,
            draws: set_rs8.draws(),
        };
        let cw = evaluate_single_roster(&runner, &mut meter, &r_w, evaluator)?;
        let cr = evaluate_single_roster(&runner, &mut meter, &r_rs, evaluator)?;
        let summary = evaluate_boundary_convergence(
            verdict_of(result.certified, main_sign),
            Some(verdict_of(cw.contrast.certified, cw.ref_sign)),
            Some(verdict_of(cr.contrast.certified, cr.ref_sign)),
        );
        result.certified = summary.certified;
        result.convergence = summary.convergence;
    }

    if !result.certified && !main_eval.valid_indices.is_empty() {
        let valid_draws: Vec<&WorldDraw> = main_eval
            .valid_indices
            .iter()
            .map(|&idx| &req.draws[idx])
            .collect();
        let flips = super::contrast_flip::compute_flips_with_runner(
            &runner,
            &mut meter,
            &valid_draws,
            main_eval.default_phys_mean,
        )?;
        result.flip_margin = flips.into_iter().map(|(flip, _)| flip).collect();
    }

    Ok(result)
}
