//! Exact biological-capital roll-forward and `INV-GROW-2` / `INV-GROW-13` conservation guards
//! (`BD-164`, `ADR-GROW-08`, §14.3–§14.6, `B3D-WP-05a-04`, `-11`, `-12`, `-31`, `-80`, `-81`,
//! `-82`, `-83`, `-84`, `-85`, `-96`, `-97`, `-98`).
//!
//! Pure `BitwisePortable` K1 module: zero ledger imports (`INV-CX-1`), zero I/O, zero clocks,
//! zero `HashMap` iteration, and exact rational/decimal arithmetic throughout:
//!
//! 1. [`conservation_check`] runs `INV-GROW-2` on raw `f64` [`CellWitness`] inputs before any
//!    rounding, refusing `FFOREST-REF-701` (`GrowthStepResidual`, exit 8) on non-finite terms,
//!    negative terms, non-zero residual under all-zero flows (`B3D-WP-05a-84`), or relative
//!    residual `> 10^-6`.
//! 2. [`quantize_rollforward_term`] delegates every `f64 -> ExactQty` conversion to S0's
//!    `UnitRegistry::exact_from_f64` (`HalfEven`, scale `6`, site `growth.rollforward`), returning
//!    its [`RoundingRecord`] (`RoundingInput::F64Bits`) and refusing `FFOREST-REF-121` (exit 3)
//!    on missing rounding or `FFOREST-REF-218` (exit 8) on non-finite inputs.
//! 3. [`roll_forward`] closes only model flows (`growth`, background `mortality`) by proportional
//!    largest-remainder allocation (`B3D-WP-05a-81`), never adjusting booked `harvest`,
//!    `remeasure`, damage mortality/degrade, or independently supplied `closing`.
//! 4. [`verify_commit`] enforces `INV-GROW-13` (`closing == opening + growth - mortality - harvest
//!    + remeasure + reclass_in - reclass_out`) on exact `ExactQty` mantissas in canonical
//!    `(stand, age_class, product, period.from)` order, refusing `FFOREST-REF-711`
//!    (`RollForwardResidual`, exit 3) without plugging or mutating any row.
//! 5. [`drain_by_age_product`] reports growth-to-drain strictly per `(age_class, product, period)`
//!    in [`DrainTable`], deliberately providing no single cross-row ratio (`E212`).

pub mod gate;

use super::belief::RollForwardRecord;
use super::AgeProductCell;
use crate::state::{Period, StandMeta, StandView, TreeOrigin, product_index};
use fforest_claim::claim::support::{Additivity, WeightKind};
use fforest_core::canonical::{Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{Digest32, EvidenceCutId, LandbaseId, RealizationIdx, RoundingSiteId, StandId};
use fforest_core::money::wide::{WideFrac, WideInt, WorkBudget};
use fforest_core::money::{Rounding, RoundingRecord, RoundingRule};
use fforest_core::refusal::{REF_121, REF_218, REF_701, REF_711, Refusal};
use fforest_core::time::{CivilDate, ForestTime};
use fforest_core::units::{
    BasisSet, BasisTag, ExactQty, MeasUnit, ProductClass, QuantityKind, Ratio, UnitRegistry,
    UnitsError,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// Persisted `FMT-BELIEF-1` biological-capital roll-forward row (`ADR-GROW-08`, `BD-159`, `BD-164`).
pub type RollForward = RollForwardRecord;

/// Canonical rounding site identifier covering all `RollForward` `f64 -> ExactQty` conversions
/// (`B3D-WP-05a-80`).
pub const ROLLFORWARD_SITE_ID: &str = "growth.rollforward";

/// Decimal scale (`10^-6`) for every quantized `RollForward` quantity (`B3D-WP-05a-80`).
pub const ROLLFORWARD_SCALE: u8 = 6;

/// `10^ROLLFORWARD_SCALE`.
pub const ROLLFORWARD_SCALE_FACTOR: i128 = 1_000_000;

/// Maximum positive flow mantissa tested at scale 6 (`10^15` = `10^9` volume units; `B3D-WP-05a-80`).
pub const MAX_FLOW_MANTISSA: i128 = 1_000_000_000_000_000;

/// Default registered imperial cubic-foot volume unit in `FMT-UNITS-1` (`registries/units.toml`
/// row `13`, `Volume`, `bases = [Solid]`; callers using `MeasUnit(11)` cubic metres are equally
/// supported with strict unit equality and zero implicit conversion).
pub const UNIT_ROLLFORWARD_VOLUME: MeasUnit = MeasUnit(13);

/// Registered acre unit in `FMT-UNITS-1` (`registries/units.toml` row `9`).
pub const UNIT_ACRE: MeasUnit = MeasUnit(9);

fn ref_121(locator: &str) -> Refusal {
    Refusal::at(REF_121, locator).expect("registered REF_121")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_701(locator: &str) -> Refusal {
    Refusal::at(REF_701, locator).expect("registered REF_701")
}

fn ref_711(locator: &str) -> Refusal {
    Refusal::at(REF_711, locator).expect("registered REF_711")
}

/// Sanitize an arbitrary label segment so it conforms strictly to the S0 `Locator` grammar
/// (`[A-Za-z0-9._-]+`).
fn clean_loc(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "empty".to_owned()
    } else {
        out
    }
}

fn product_tag(product: ProductClass) -> &'static str {
    match product {
        ProductClass::Sawlog => "sawlog",
        ProductClass::ChipNSaw => "chip-n-saw",
        ProductClass::Panelwood => "panelwood",
        ProductClass::Pulpwood => "pulpwood",
        ProductClass::Pelletwood => "pelletwood",
        ProductClass::Biomass => "biomass",
    }
}

/// Typed `f64` witness scalar wrapper (`INV-UNIT-1`: no bare `f64` parameters in `pub fn`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WitnessScalar(pub f64);

/// Construct the canonical `BD-164` rounding policy (`HalfEven`, scale `6`, site
/// `growth.rollforward`; `B3D-WP-05a-80`).
pub fn default_rollforward_rounding() -> Rounding {
    Rounding {
        site: RoundingSiteId::new(ROLLFORWARD_SITE_ID).expect("valid rounding site id"),
        rule: RoundingRule::HalfEven,
        scale: ROLLFORWARD_SCALE,
    }
}

/// Realized harvest cut booking (`K1`, `B3D-WP-05a-82`, §14.4).
///
/// `RollForward.harvest` is the sum of live bookings dated inside `[period.from, period.from + years)`.
/// A booking whose `supersedes` names an earlier booking's `source` replaces it; bookings are
/// **never** silently deduplicated, so a repeated booking counts twice and triggers `FFOREST-REF-711`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestBooking {
    pub cell: AgeProductCell,
    pub at: ForestTime,
    pub quantity: ExactQty,
    pub source: Digest32,
    pub supersedes: Option<Digest32>,
}

impl Canonical for HarvestBooking {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("cell", self.cell.to_value()),
            ("quantity", self.quantity.to_value()),
            ("source", self.source.to_value()),
            ("supersedes", self.supersedes.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["at", "cell", "quantity", "source", "supersedes"])?;
        Ok(Self {
            cell: AgeProductCell::from_value(value.get("cell").expect("required"))?,
            at: ForestTime::from_value(value.get("at").expect("required"))?,
            quantity: ExactQty::from_value(value.get("quantity").expect("required"))?,
            source: Digest32::from_value(value.get("source").expect("required"))?,
            supersedes: Option::<Digest32>::from_value(value.get("supersedes").expect("required"))?,
        })
    }
}

/// Per-cell model step witness summed over the cell's tree records in canonical order (`BD-164`).
///
/// `w` carries `[opening, accretion, mortality, removals, reclass_in, reclass_out, closing]` in
/// merchantable volume per acre (`ft³/ac` under the record's product spec).
#[derive(Clone, Debug, PartialEq)]
pub struct CellWitness {
    pub cell: AgeProductCell,
    pub period: Period,
    pub w: [f64; 7],
}

impl CellWitness {
    pub const IDX_OPENING: usize = 0;
    pub const IDX_ACCRETION: usize = 1;
    pub const IDX_MORTALITY: usize = 2;
    pub const IDX_REMOVALS: usize = 3;
    pub const IDX_RECLASS_IN: usize = 4;
    pub const IDX_RECLASS_OUT: usize = 5;
    pub const IDX_CLOSING: usize = 6;
}

impl Canonical for CellWitness {
    fn to_value(&self) -> Value {
        let w_vals = Value::Array(self.w.iter().map(|&v| v.to_value()).collect());
        obj([
            ("cell", self.cell.to_value()),
            ("period", self.period.to_value()),
            ("w", w_vals),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["cell", "period", "w"])?;
        let cell = AgeProductCell::from_value(value.get("cell").expect("required"))?;
        let period = Period::from_value(value.get("period").expect("required"))?;
        let arr = match value.get("w").expect("required") {
            Value::Array(items) if items.len() == 7 => items,
            _ => return Err(CanonicalError::new(0, "CellWitness.w must have length 7")),
        };
        let mut w = [0.0_f64; 7];
        for (slot, item) in w.iter_mut().zip(arr.iter()) {
            *slot = f64::from_value(item)?;
        }
        Ok(Self { cell, period, w })
    }
}

/// Signed remeasurement input when an `Evidence` event changes the `EvidenceCut` (`B3D-WP-05a-97`).
///
/// Books `remeasure = new_closing - prior_closing` once in the period containing `at` and updates
/// the cell's closing stock to `new_closing`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemeasureInput {
    pub cell: AgeProductCell,
    pub at: ForestTime,
    pub prior_cut: EvidenceCutId,
    pub new_cut: EvidenceCutId,
    pub prior_closing: ExactQty,
    pub new_closing: ExactQty,
}

impl Canonical for RemeasureInput {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("cell", self.cell.to_value()),
            ("new_closing", self.new_closing.to_value()),
            ("new_cut", self.new_cut.to_value()),
            ("prior_closing", self.prior_closing.to_value()),
            ("prior_cut", self.prior_cut.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "at",
                "cell",
                "new_closing",
                "new_cut",
                "prior_closing",
                "prior_cut",
            ],
        )?;
        Ok(Self {
            cell: AgeProductCell::from_value(value.get("cell").expect("required"))?,
            at: ForestTime::from_value(value.get("at").expect("required"))?,
            prior_cut: EvidenceCutId::from_value(value.get("prior_cut").expect("required"))?,
            new_cut: EvidenceCutId::from_value(value.get("new_cut").expect("required"))?,
            prior_closing: ExactQty::from_value(value.get("prior_closing").expect("required"))?,
            new_closing: ExactQty::from_value(value.get("new_closing").expect("required"))?,
        })
    }
}

/// Booked §21 disturbance damage mortality (`to = None`) or salvage degrade (`to = Some(target)`)
/// flow (`BD-164`, `INV-RISK-5`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookedFlow {
    pub cell: AgeProductCell,
    pub at: ForestTime,
    pub quantity: ExactQty,
    pub source: Digest32,
    pub to: Option<ProductClass>,
}

impl Canonical for BookedFlow {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("cell", self.cell.to_value()),
            ("quantity", self.quantity.to_value()),
            ("source", self.source.to_value()),
            ("to", self.to.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["at", "cell", "quantity", "source", "to"])?;
        Ok(Self {
            cell: AgeProductCell::from_value(value.get("cell").expect("required"))?,
            at: ForestTime::from_value(value.get("at").expect("required"))?,
            quantity: ExactQty::from_value(value.get("quantity").expect("required"))?,
            source: Digest32::from_value(value.get("source").expect("required"))?,
            to: Option::<ProductClass>::from_value(value.get("to").expect("required"))?,
        })
    }
}

/// Per-`(age_class, product, period)` growth-to-drain row (`E212`, `B3D-WP-05a-96`).
///
/// `drain` is realized harvest; `mortality` stays in its own column; `growth` is gross accretion;
/// `growth_to_drain` is `Some(Ratio)` (`growth / drain`) iff `drain > 0`, else `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrainRow {
    pub age_class: u8,
    pub product: ProductClass,
    pub period: Period,
    pub growth: ExactQty,
    pub drain: ExactQty,
    pub mortality: ExactQty,
    pub opening: ExactQty,
    pub closing: ExactQty,
    pub growth_to_drain: Option<Ratio>,
}

/// Growth-to-drain table keyed strictly by `(age_class, product, period)` (`ADR-GROW-08`, `E212`).
///
/// By architectural invariant (`B3D-WP-05a-96`), `DrainTable` **never** computes or exposes a
/// single aggregate growth-to-drain ratio across rows, because a pooled ratio can conceal
/// liquidation of one age or product class (`IW-03`):
///
/// ```compile_fail
/// use fforest_core::units::Ratio;
/// use fforest_growth::inventory::rollforward::DrainTable;
///
/// fn drain_table_has_no_single_ratio(table: &DrainTable) -> Option<Ratio> {
///     table.single_ratio()
/// }
/// ```
///
/// ```compile_fail
/// use fforest_core::units::Ratio;
/// use fforest_growth::inventory::rollforward::DrainTable;
///
/// fn drain_table_has_no_overall_ratio(table: &DrainTable) -> Option<Ratio> {
///     table.overall_growth_to_drain()
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrainTable {
    rows: Vec<DrainRow>,
}

impl DrainTable {
    pub fn rows(&self) -> &[DrainRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Intensive per-acre view of extensive [`RollForward`] rows (`B3D-WP-05a-83`).
///
/// Carries `Additivity::Intensive { weight: WeightKind::Area }` and the exact area-weighted
/// rational volume per acre (`Σ extensive_volume / Σ acres`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PerAcreView {
    pub additivity: Additivity,
    pub total_volume: ExactQty,
    pub total_acres: ExactQty,
    pub per_acre_exact: WideFrac,
}

/// Diagnostic description of one row failing [`verify_commit`] (`FFOREST-REF-711`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitResidual {
    pub cell: AgeProductCell,
    pub period: Period,
    pub residual_mantissa: i128,
    pub scale: u8,
    pub unit: MeasUnit,
    pub invalid_field: Option<&'static str>,
}

/// Landbase-version amendment boundary handoff (`B3D-WP-05a-97`): closing rows under `old_landbase`
/// and opening baseline rows under `new_landbase` with zero reclassification terms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LandbaseAreaAmendment {
    pub old_landbase: LandbaseId,
    pub new_landbase: LandbaseId,
    pub closed_under_old: Vec<RollForward>,
    pub opened_under_new: Vec<RollForward>,
}

/// Summary projection across multiple realizations `r` (`B3D-WP-05a-98`): explicitly distinct from
/// [`RollForward`], because a cross-draw summary is a projection, never a biological roll-forward.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrossDrawRollForwardSummary {
    pub cell: AgeProductCell,
    pub period: Period,
    pub draw_count: usize,
    pub mean_closing_exact: WideFrac,
}

/// One tree cohort record for [`stand_age_class`] (`B3D-WP-05a-11`, `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CohortRecord {
    pub origin: TreeOrigin,
    pub cohort_year: u16,
    pub tpa_ac: super::obs::TpaAc,
}

/// Compute stand age class at `meta.at` from live tree records (`B3D-WP-05a-11`, `-85`):
///
/// `stand_age_y = calendar_year(meta.at) - min_cohort_year(live Planted or Natural records)`
/// (ingrowth excluded), `age_class = min(floor(age_y / 5), 255)`.
///
/// A list with no live `Planted` or `Natural` record books in age class `0` (`BD-164` reading).
pub fn stand_age_class(meta: &StandMeta, records: &[CohortRecord]) -> u8 {
    let earliest = records
        .iter()
        .filter(|rec| {
            rec.tpa_ac.0 > 0.0
                && matches!(rec.origin, TreeOrigin::Planted | TreeOrigin::Natural)
        })
        .map(|rec| i32::from(rec.cohort_year))
        .min();
    let Some(cohort_year) = earliest else {
        return 0;
    };
    let (civil, _) = meta.at.to_civil();
    let age_y = civil.year().saturating_sub(cohort_year).max(0);
    let cls = age_y / 5;
    u8::try_from(cls).unwrap_or(u8::MAX)
}

/// Convenience overload of [`stand_age_class`] reading live records directly from a [`StandView`].
pub fn stand_age_class_from_view(meta: &StandMeta, view: &StandView<'_>) -> u8 {
    let earliest = view
        .records()
        .filter(|rec| {
            rec.tpa > 0.0
                && matches!(
                    rec.origin.origin(),
                    TreeOrigin::Planted | TreeOrigin::Natural
                )
        })
        .map(|rec| i32::from(rec.origin.calendar_year()))
        .min();
    let Some(cohort_year) = earliest else {
        return 0;
    };
    let (civil, _) = meta.at.to_civil();
    let age_y = civil.year().saturating_sub(cohort_year).max(0);
    let cls = age_y / 5;
    u8::try_from(cls).unwrap_or(u8::MAX)
}

/// Exact `ForestTime` half-open period end `period.from + period.years` in UTC civil years.
#[allow(clippy::result_large_err)]
pub fn period_end_time(period: Period) -> Result<ForestTime, Refusal> {
    if !(1..=5).contains(&period.years) {
        return Err(ref_218("growth.rollforward.period.invalid_years"));
    }
    let (cd, micros) = period.from.to_civil();
    let end_year = cd
        .year()
        .checked_add(i32::from(period.years))
        .ok_or_else(|| ref_218("growth.rollforward.period.year_overflow"))?;
    let end_date = CivilDate::new(end_year, cd.month(), cd.day())
        .or_else(|_| {
            // Feb 29 -> Feb 28 on non-leap target year.
            if cd.month() == 2 && cd.day() == 29 {
                CivilDate::new(end_year, 2, 28)
            } else {
                Err(fforest_core::time::TimeError::InvalidDate {
                    year: end_year,
                    month: cd.month(),
                    day: cd.day(),
                })
            }
        })
        .map_err(|_| ref_218("growth.rollforward.period.invalid_end_date"))?;
    ForestTime::from_civil(end_date, micros)
        .ok_or_else(|| ref_218("growth.rollforward.period.end_unrepresentable"))
}

fn in_period(at: ForestTime, start: ForestTime, end: ForestTime) -> bool {
    at >= start && at < end
}

/// Convert a finite `f64` into an exact rational `WideFrac` without decimal rounding.
#[allow(clippy::result_large_err)]
fn f64_to_wide_frac(value: f64, work: &mut WorkBudget) -> Result<WideFrac, Refusal> {
    if !value.is_finite() {
        return Err(ref_701("growth.rollforward.conservation.nonfinite"));
    }
    let bits = value.to_bits();
    let neg = (bits >> 63) != 0;
    let raw_exp = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1_u64 << 52) - 1);
    if raw_exp == 0 && frac == 0 {
        return Ok(WideFrac::integer(0));
    }
    let (sig, exp) = if raw_exp == 0 {
        (frac, -1074)
    } else {
        (frac | (1_u64 << 52), raw_exp - 1023 - 52)
    };
    let mut num = WideInt::from_u128(u128::from(sig));
    let mut den = WideInt::from_u128(1);
    if exp >= 0 {
        num = num
            .shl(exp as usize, work)
            .map_err(|_| ref_701("growth.rollforward.conservation.arithmetic"))?;
    } else {
        den = den
            .shl((-exp) as usize, work)
            .map_err(|_| ref_701("growth.rollforward.conservation.arithmetic"))?;
    }
    if neg {
        num = num.negated();
    }
    WideFrac::new(num, den, work).map_err(|_| ref_701("growth.rollforward.conservation.arithmetic"))
}

/// `INV-GROW-2` pre-commit floating-point conservation check (`BD-164`, `B3D-WP-05a-84`).
///
/// Runs on every [`CellWitness`] in exact binary64 interpretation (`WideFrac`) before any rounding
/// or row construction:
/// - Any non-finite or negative term refuses `FFOREST-REF-701` (exit 8).
/// - When all five flow terms (`accretion`, `mortality`, `removals`, `reclass_in`, `reclass_out`)
///   are exactly `0.0`, `closing` must equal `opening` with exact zero residual (zero tolerance;
///   KAT: `opening = 1000.0`, zero flows, `closing = 1000.0 * (1.0 + 1e-9)` refuses `701`).
/// - Otherwise `|closing - opening - net_flows| / max(|terms|) <= 10^-6`, else `FFOREST-REF-701`.
/// - Fires strictly `701` in place of generic `101`, never beside `101`.
#[allow(clippy::result_large_err)]
pub fn conservation_check(cells: &[CellWitness]) -> Result<(), Refusal> {
    let mut work = WorkBudget::default();
    let million = WideFrac::integer(1_000_000);
    for cw in cells {
        let loc_prefix = format!(
            "growth.rollforward.conservation.{}.{}.{}",
            clean_loc(cw.cell.stand.as_str()),
            cw.cell.age_class,
            product_tag(cw.cell.product)
        );
        for (idx, &val) in cw.w.iter().enumerate() {
            if !val.is_finite() {
                return Err(ref_701(&format!("{loc_prefix}.term-{idx}.nonfinite")));
            }
            if val < 0.0 {
                return Err(ref_701(&format!("{loc_prefix}.term-{idx}.negative")));
            }
        }
        let mut exact = Vec::with_capacity(7);
        let mut max_abs = WideFrac::integer(0);
        for &val in &cw.w {
            let wf = f64_to_wide_frac(val, &mut work)?;
            if wf
                .cmp(&max_abs, &mut work)
                .map_err(|_| ref_701(&format!("{loc_prefix}.cmp")))?
                == Ordering::Greater
            {
                max_abs = wf.clone();
            }
            exact.push(wf);
        }
        // residual = closing - opening - accretion + mortality + removals - reclass_in + reclass_out
        let residual = exact[6]
            .sub(&exact[0], &mut work)
            .and_then(|r| r.sub(&exact[1], &mut work))
            .and_then(|r| r.add(&exact[2], &mut work))
            .and_then(|r| r.add(&exact[3], &mut work))
            .and_then(|r| r.sub(&exact[4], &mut work))
            .and_then(|r| r.add(&exact[5], &mut work))
            .map_err(|_| ref_701(&format!("{loc_prefix}.residual")))?;
        let mag = residual.abs();
        let all_flows_zero = exact[1..6].iter().all(WideFrac::is_zero);
        if all_flows_zero {
            if !mag.is_zero() {
                return Err(ref_701(&format!("{loc_prefix}.zero_flow_nonzero_residual")));
            }
            continue;
        }
        if max_abs.is_zero() {
            if !mag.is_zero() {
                return Err(ref_701(&format!("{loc_prefix}.all_zero_nonzero_residual")));
            }
            continue;
        }
        let scaled = mag
            .mul(&million, &mut work)
            .map_err(|_| ref_701(&format!("{loc_prefix}.scale")))?;
        if scaled
            .cmp(&max_abs, &mut work)
            .map_err(|_| ref_701(&format!("{loc_prefix}.threshold")))?
            == Ordering::Greater
        {
            return Err(ref_701(&format!("{loc_prefix}.relative_residual_exceeded")));
        }
    }
    Ok(())
}

fn minimal_bases_for_unit(reg: &UnitRegistry, unit: MeasUnit) -> Result<BasisSet, Refusal> {
    let row = reg
        .row(unit)
        .ok_or_else(|| ref_218("growth.rollforward.unknown_unit"))?;
    let mut bases = row.bases.clone();
    match row.dimension {
        QuantityKind::Volume => {
            if !bases.contains(&BasisTag::Stacked) {
                bases.insert(BasisTag::Solid);
            }
        }
        QuantityKind::Mass => {
            bases.insert(BasisTag::Green);
        }
        QuantityKind::Moisture => {
            bases.insert(BasisTag::WetBasis);
        }
        _ => {}
    }
    Ok(bases)
}

fn embedded_unit_registry() -> Result<&'static UnitRegistry, Refusal> {
    static REG: OnceLock<Option<UnitRegistry>> = OnceLock::new();
    REG.get_or_init(|| UnitRegistry::embedded().ok())
        .as_ref()
        .ok_or_else(|| ref_218("growth.rollforward.quantize.unit_registry"))
}

/// Quantize one finite `f64` witness value through S0 `UnitRegistry::exact_from_f64`
/// (`ExactQty::from_f64`, `HalfEven`, scale `6`, site `growth.rollforward`; `B3D-WP-05a-80`,
/// `B3D-WP-01a-27`/`-66`).
///
/// Refuses:
/// - `FFOREST-REF-218` (exit 8) on NaN, `±∞`, unknown unit, or `i128` overflow;
/// - `FFOREST-REF-121` (exit 3) when `rounding` is `None`.
#[allow(clippy::result_large_err)]
pub fn quantize_rollforward_term(
    value: WitnessScalar,
    unit: MeasUnit,
    rounding: Option<&Rounding>,
) -> Result<(ExactQty, RoundingRecord), Refusal> {
    if !value.0.is_finite() {
        return Err(ref_218("growth.rollforward.quantize.nonfinite"));
    }
    let Some(rounding) = rounding else {
        return Err(ref_121("growth.rollforward.quantize.missing_rounding"));
    };
    let reg = embedded_unit_registry()?;
    let bases = minimal_bases_for_unit(reg, unit)?;
    let (exact_val, record) = reg
        .exact_from_f64(value.0, unit, bases, Some(rounding))
        .map_err(|err| match err {
            UnitsError::UndeclaredRounding => {
                ref_121("growth.rollforward.quantize.undeclared_rounding")
            }
            UnitsError::NonFinite => ref_218("growth.rollforward.quantize.nonfinite"),
            UnitsError::Overflow => ref_218("growth.rollforward.quantize.overflow"),
            _ => ref_218("growth.rollforward.quantize.unit_error"),
        })?;
    Ok((exact_val.value(), record))
}

fn exact_qty_to_f64(qty: ExactQty, locator: &str) -> Result<f64, Refusal> {
    let mut denom = 1.0_f64;
    for _ in 0..qty.scale {
        denom *= 10.0;
    }
    let v = (qty.mantissa as f64) / denom;
    if v.is_finite() {
        Ok(v)
    } else {
        Err(ref_218(locator))
    }
}

/// Checked addition of two `ExactQty` values that must share unit and scale.
#[allow(clippy::result_large_err)]
fn checked_add_same(a: ExactQty, b: ExactQty, locator: &str) -> Result<ExactQty, Refusal> {
    if a.unit != b.unit || a.scale != b.scale {
        return Err(ref_711(locator));
    }
    let mantissa = a
        .mantissa
        .checked_add(b.mantissa)
        .ok_or_else(|| ref_218(locator))?;
    Ok(ExactQty::new(mantissa, a.scale, a.unit))
}

/// Checked subtraction of two `ExactQty` values that must share unit and scale.
#[allow(clippy::result_large_err)]
fn checked_sub_same(a: ExactQty, b: ExactQty, locator: &str) -> Result<ExactQty, Refusal> {
    if a.unit != b.unit || a.scale != b.scale {
        return Err(ref_711(locator));
    }
    let mantissa = a
        .mantissa
        .checked_sub(b.mantissa)
        .ok_or_else(|| ref_218(locator))?;
    Ok(ExactQty::new(mantissa, a.scale, a.unit))
}

/// Rescale an `ExactQty` to `target_scale` without lossy rounding (refusing `FFOREST-REF-121` if
/// non-zero fractional digits would be discarded).
#[allow(clippy::result_large_err)]
fn rescale_exact_same_unit(qty: ExactQty, target_scale: u8, expected_unit: MeasUnit) -> Result<ExactQty, Refusal> {
    if qty.unit != expected_unit {
        return Err(ref_711("growth.rollforward.unit_mismatch"));
    }
    if qty.scale == target_scale {
        return Ok(qty);
    }
    if target_scale > qty.scale {
        let diff = u32::from(target_scale - qty.scale);
        let factor = 10_i128
            .checked_pow(diff)
            .ok_or_else(|| ref_218("growth.rollforward.scale_pow_overflow"))?;
        let mantissa = qty
            .mantissa
            .checked_mul(factor)
            .ok_or_else(|| ref_218("growth.rollforward.scale_mul_overflow"))?;
        Ok(ExactQty::new(mantissa, target_scale, expected_unit))
    } else {
        let diff = u32::from(qty.scale - target_scale);
        let factor = 10_i128
            .checked_pow(diff)
            .ok_or_else(|| ref_218("growth.rollforward.scale_pow_overflow"))?;
        if qty.mantissa % factor != 0 {
            return Err(ref_121("growth.rollforward.lossy_rescale"));
        }
        Ok(ExactQty::new(qty.mantissa / factor, target_scale, expected_unit))
    }
}

/// Spread rounding gap `T - (q_acc - q_mort)` across model flows `(growth, bg_mortality)` in
/// proportion to `(|q_acc|, |q_mort|)` by exact largest-remainder allocation (`B3D-WP-05a-81`),
/// breaking ties by `RollForward` field order (`growth` before `mortality`).
///
/// Guarantees:
/// - `out_acc - out_mort == target_net` exactly on `i128` mantissas;
/// - `out_acc >= 0` and `out_mort >= 0`.
#[allow(clippy::result_large_err)]
pub fn close_model_flows_largest_remainder(
    q_acc: i128,
    q_mort: i128,
    target_net: i128,
) -> Result<(i128, i128), Refusal> {
    if q_acc < 0 || q_mort < 0 {
        return Err(ref_218("growth.rollforward.close_model.negative_input"));
    }
    let current_net = q_acc
        .checked_sub(q_mort)
        .ok_or_else(|| ref_218("growth.rollforward.close_model.net_overflow"))?;
    let gap = target_net
        .checked_sub(current_net)
        .ok_or_else(|| ref_218("growth.rollforward.close_model.gap_overflow"))?;
    if gap == 0 {
        return Ok((q_acc, q_mort));
    }

    let abs_gap = gap.unsigned_abs();
    let sign = gap.signum();
    let w0 = q_acc as u128;
    let w1 = q_mort as u128;
    let denom = w0
        .checked_add(w1)
        .ok_or_else(|| ref_218("growth.rollforward.close_model.denom_overflow"))?;

    let (share0, share1) = if denom == 0 {
        if sign > 0 {
            (abs_gap, 0u128)
        } else {
            (0u128, abs_gap)
        }
    } else {
        let mut work = WorkBudget::default();
        let d_wi = WideInt::from_u128(denom);
        let g_wi = WideInt::from_u128(abs_gap);
        let n0 = g_wi
            .mul(&WideInt::from_u128(w0), &mut work)
            .map_err(|_| ref_218("growth.rollforward.close_model.mul0"))?;
        let n1 = g_wi
            .mul(&WideInt::from_u128(w1), &mut work)
            .map_err(|_| ref_218("growth.rollforward.close_model.mul1"))?;
        let (q0, r0) = n0
            .div_rem(&d_wi, &mut work)
            .map_err(|_| ref_218("growth.rollforward.close_model.div0"))?;
        let (q1, r1) = n1
            .div_rem(&d_wi, &mut work)
            .map_err(|_| ref_218("growth.rollforward.close_model.div1"))?;
        let mut s0 = u128::try_from(
            q0.to_i128()
                .map_err(|_| ref_218("growth.rollforward.close_model.q0_overflow"))?,
        )
        .map_err(|_| ref_218("growth.rollforward.close_model.q0_sign"))?;
        let mut s1 = u128::try_from(
            q1.to_i128()
                .map_err(|_| ref_218("growth.rollforward.close_model.q1_overflow"))?,
        )
        .map_err(|_| ref_218("growth.rollforward.close_model.q1_sign"))?;
        let leftover = abs_gap - (s0 + s1);
        if leftover > 0 {
            // Ties break by RollForward field order: growth (index 0) before mortality (index 1).
            let ord = r0
                .cmp(&r1, &mut work)
                .map_err(|_| ref_218("growth.rollforward.close_model.rem_cmp"))?;
            if ord != Ordering::Less {
                s0 += leftover;
            } else {
                s1 += leftover;
            }
        }
        (s0, s1)
    };

    let d0_abs = i128::try_from(share0)
        .map_err(|_| ref_218("growth.rollforward.close_model.d0_overflow"))?;
    let d1_abs = i128::try_from(share1)
        .map_err(|_| ref_218("growth.rollforward.close_model.d1_overflow"))?;

    // Increasing growth by +d0 shifts (growth - mortality) by +d0;
    // decreasing mortality by -d1 shifts (growth - mortality) by +d1.
    let mut new_acc = q_acc
        .checked_add(sign * d0_abs)
        .ok_or_else(|| ref_218("growth.rollforward.close_model.acc_overflow"))?;
    let mut new_mort = q_mort
        .checked_sub(sign * d1_abs)
        .ok_or_else(|| ref_218("growth.rollforward.close_model.mort_overflow"))?;

    if new_acc < 0 {
        let deficit = -new_acc;
        new_acc = 0;
        new_mort = new_mort
            .checked_add(deficit)
            .ok_or_else(|| ref_218("growth.rollforward.close_model.clamp_mort_overflow"))?;
    }
    if new_mort < 0 {
        let deficit = -new_mort;
        new_mort = 0;
        new_acc = new_acc
            .checked_add(deficit)
            .ok_or_else(|| ref_218("growth.rollforward.close_model.clamp_acc_overflow"))?;
    }

    debug_assert_eq!(new_acc - new_mort, target_net);
    debug_assert!(new_acc >= 0 && new_mort >= 0);
    Ok((new_acc, new_mort))
}

fn canonical_row_cmp(a: &RollForward, b: &RollForward) -> Ordering {
    (
        &a.cell.stand,
        a.cell.age_class,
        product_index(a.cell.product),
        a.period.from,
        a.period.years,
    )
        .cmp(&(
            &b.cell.stand,
            b.cell.age_class,
            product_index(b.cell.product),
            b.period.from,
            b.period.years,
        ))
}

/// Build biological-capital [`RollForward`] rows and their [`RoundingRecord`]s from model step
/// witnesses and booked flows (`BD-164`, `ADR-GROW-08`, `B3D-WP-05a-80`, `-81`, `-82`, `-85`, `-97`).
///
/// Steps executed strictly in order:
/// 1. [`conservation_check`] runs `INV-GROW-2` (`FFOREST-REF-701`, exit 8) on every [`CellWitness`]
///    before any quantization or row construction.
/// 2. Age-class moves at period start emit two rows per `(stand, product)`: the old cell clears
///    via `reclass_out = last_closing, closing = 0` and the new cell receives `reclass_in = moved`
///    plus the period's flows (`B3D-WP-05a-85`).
/// 3. Each witness term `× acres` is quantized once via [`quantize_rollforward_term`] (`HalfEven`,
///    scale `6`, site `growth.rollforward`) with every [`RoundingRecord`] returned for persistence.
/// 4. Only model flows (`growth`, background `mortality`) close the witness rounding gap via
///    [`close_model_flows_largest_remainder`] (`B3D-WP-05a-81`).
/// 5. Booked terms (`harvest`, `remeasure`, `damage`) are applied verbatim and **never** adjusted
///    or deduplicated; callers verify the exact commit identity with [`verify_commit`] (`711`).
#[allow(clippy::result_large_err)]
pub fn roll_forward(
    prior: &[RollForward],
    cells: &[CellWitness],
    acres: ExactQty,
    harvest: &[HarvestBooking],
    remeasure: &[RemeasureInput],
    damage: &[BookedFlow],
) -> Result<(Vec<RollForward>, Vec<RoundingRecord>), Refusal> {
    // 1. INV-GROW-2 pre-commit check (701) before any rounding or allocation.
    conservation_check(cells)?;

    if acres.unit != UNIT_ACRE {
        return Err(ref_711("growth.rollforward.acres.unit_mismatch"));
    }
    if acres.mantissa < 0 {
        return Err(ref_218("growth.rollforward.negative_acres"));
    }
    let acres_f64 = exact_qty_to_f64(acres, "growth.rollforward.acres_f64")?;
    if !acres_f64.is_finite() || acres_f64 < 0.0 {
        return Err(ref_218("growth.rollforward.invalid_acres"));
    }

    // Determine the common volume unit from prior rows / bookings, defaulting to UNIT_ROLLFORWARD_VOLUME.
    let unit = prior
        .first()
        .map(|r| r.opening.unit)
        .or_else(|| harvest.first().map(|h| h.quantity.unit))
        .or_else(|| remeasure.first().map(|r| r.new_closing.unit))
        .or_else(|| damage.first().map(|d| d.quantity.unit))
        .unwrap_or(UNIT_ROLLFORWARD_VOLUME);
    let rounding = default_rollforward_rounding();
    let zero_qty = ExactQty::new(0, ROLLFORWARD_SCALE, unit);

    // Index latest prior closing per exact cell and per (stand, product_idx) for age-class move detection.
    let mut prior_by_cell: BTreeMap<AgeProductCell, (ForestTime, ExactQty)> = BTreeMap::new();
    let mut prior_by_sp: BTreeMap<(StandId, usize), (u8, ForestTime, ExactQty)> =
        BTreeMap::new();
    for row in prior {
        let closing = rescale_exact_same_unit(row.closing, ROLLFORWARD_SCALE, unit)?;
        let replace_cell = prior_by_cell
            .get(&row.cell)
            .is_none_or(|(t, _)| row.period.from >= *t);
        if replace_cell {
            prior_by_cell.insert(row.cell.clone(), (row.period.from, closing));
        }
        let sp = (row.cell.stand.clone(), product_index(row.cell.product));
        if closing.mantissa != 0 {
            let replace_sp = prior_by_sp
                .get(&sp)
                .is_none_or(|(_, t, _)| row.period.from >= *t);
            if replace_sp {
                prior_by_sp.insert(sp, (row.cell.age_class, row.period.from, closing));
            }
        }
    }

    // Sort incoming witnesses chronologically by period, then canonical (stand, age_class, product),
    // so multi-period calls chain period boundaries deterministically and BitwisePortably.
    let mut ordered_cells: Vec<&CellWitness> = cells.iter().collect();
    ordered_cells.sort_by(|a, b| {
        (
            a.period.from,
            a.period.years,
            &a.cell.stand,
            a.cell.age_class,
            product_index(a.cell.product),
        )
            .cmp(&(
                b.period.from,
                b.period.years,
                &b.cell.stand,
                b.cell.age_class,
                product_index(b.cell.product),
            ))
    });

    // Check for duplicate (cell, period) entries in witnesses and record active cells per period
    // so multi-cohort uneven-aged stands never trigger a false age-class move out of an age class
    // that remains active in the same period.
    let mut seen_keys: BTreeSet<(AgeProductCell, ForestTime, u8)> = BTreeSet::new();
    let mut active_in_period: BTreeSet<(StandId, u8, usize, ForestTime, u8)> = BTreeSet::new();
    for cw in &ordered_cells {
        if !seen_keys.insert((cw.cell.clone(), cw.period.from, cw.period.years)) {
            return Err(ref_218("growth.rollforward.duplicate_cell_witness"));
        }
        active_in_period.insert((
            cw.cell.stand.clone(),
            cw.cell.age_class,
            product_index(cw.cell.product),
            cw.period.from,
            cw.period.years,
        ));
    }

    let mut records: Vec<RoundingRecord> = Vec::with_capacity(ordered_cells.len() * 7);
    let mut rows_by_key: BTreeMap<(AgeProductCell, ForestTime, u8), RollForward> = BTreeMap::new();
    let mut moved_from_old: BTreeSet<(StandId, u8, usize, ForestTime, u8)> = BTreeSet::new();
    let mut active_period: Option<(ForestTime, u8)> = None;
    let mut pending_period_rows: Vec<RollForward> = Vec::new();

    let flush_period_priors =
        |pending: &mut Vec<RollForward>,
         p_cell: &mut BTreeMap<AgeProductCell, (ForestTime, ExactQty)>,
         p_sp: &mut BTreeMap<(StandId, usize), (u8, ForestTime, ExactQty)>| {
            for r in pending.drain(..) {
                let replace_cell = p_cell
                    .get(&r.cell)
                    .is_none_or(|(t, _)| r.period.from >= *t);
                if replace_cell {
                    p_cell.insert(r.cell.clone(), (r.period.from, r.closing));
                }
                let sp_k = (r.cell.stand.clone(), product_index(r.cell.product));
                if r.closing.mantissa != 0 {
                    let replace_sp = p_sp
                        .get(&sp_k)
                        .is_none_or(|(_, t, _)| r.period.from >= *t);
                    if replace_sp {
                        p_sp.insert(sp_k, (r.cell.age_class, r.period.from, r.closing));
                    }
                } else if p_sp
                    .get(&sp_k)
                    .is_some_and(|(cls, _, _)| *cls == r.cell.age_class)
                {
                    p_sp.remove(&sp_k);
                }
            }
        };

    for cw in &ordered_cells {
        let period_key = (cw.period.from, cw.period.years);
        if active_period.is_some_and(|prev| prev != period_key) {
            flush_period_priors(&mut pending_period_rows, &mut prior_by_cell, &mut prior_by_sp);
        }
        active_period = Some(period_key);

        let period_start = cw.period.from;
        let period_end = period_end_time(cw.period)?;

        // Quantize all 7 witness terms (ft³/ac * acres) once at `growth.rollforward`.
        let mut q_terms = [zero_qty; 7];
        for (idx, slot) in q_terms.iter_mut().enumerate() {
            let ext_val = cw.w[idx] * acres_f64;
            let (q, rec) = quantize_rollforward_term(WitnessScalar(ext_val), unit, Some(&rounding))?;
            *slot = q;
            records.push(rec);
        }

        // Detect age-class transition at period start (`B3D-WP-05a-85`): only when the prior age
        // class is genuinely absent from this period's witnesses (preventing false moves in
        // uneven-aged multi-cohort stands where both age classes stay active).
        let sp = (cw.cell.stand.clone(), product_index(cw.cell.product));
        let mut age_move_in = zero_qty;
        if let Some((old_age_class, _, old_closing)) = prior_by_sp.get(&sp).cloned()
            && old_age_class != cw.cell.age_class
            && old_closing.mantissa > 0
            && !active_in_period.contains(&(
                cw.cell.stand.clone(),
                old_age_class,
                product_index(cw.cell.product),
                cw.period.from,
                cw.period.years,
            ))
        {
            let move_key = (
                cw.cell.stand.clone(),
                old_age_class,
                product_index(cw.cell.product),
                cw.period.from,
                cw.period.years,
            );
            if moved_from_old.insert(move_key) {
                let old_cell = AgeProductCell::new(cw.cell.stand.clone(), old_age_class, cw.cell.product)
                    .map_err(|_| ref_218("growth.rollforward.invalid_old_cell"))?;
                let old_row = RollForward {
                    cell: old_cell.clone(),
                    period: cw.period,
                    opening: old_closing,
                    growth: zero_qty,
                    mortality: zero_qty,
                    harvest: zero_qty,
                    remeasure: zero_qty,
                    reclass_in: zero_qty,
                    reclass_out: old_closing,
                    closing: zero_qty,
                };
                pending_period_rows.push(old_row.clone());
                rows_by_key.insert((old_cell, cw.period.from, cw.period.years), old_row);
                age_move_in = old_closing;
            }
        }

        // Period opening: previous exact closing of this cell (0 if newly entered via class move,
        // or quantized witness opening for a cell's first period with no prior history).
        let opening = if age_move_in.mantissa > 0 {
            prior_by_cell
                .get(&cw.cell)
                .map(|(_, q)| *q)
                .unwrap_or(zero_qty)
        } else if let Some((_, prev_closing)) = prior_by_cell.get(&cw.cell) {
            *prev_closing
        } else {
            q_terms[CellWitness::IDX_OPENING]
        };

        // Close ONLY model flows (accretion, background mortality) strictly on the witness's own
        // quantized terms (`B3D-WP-05a-81`):
        // T = Q(closing) - Q(opening) + Q(removals) + Q(reclass_out) - Q(reclass_in).
        // Subtracting Q(opening) (never prior.closing) guarantees an opening discontinuity between
        // prior.closing and Q(w[0] * acres) is never absorbed into growth/mortality and instead
        // surfaces as an exact FFOREST-REF-711 residual at verify_commit.
        let target_net = q_terms[CellWitness::IDX_CLOSING]
            .mantissa
            .checked_sub(q_terms[CellWitness::IDX_OPENING].mantissa)
            .and_then(|v| v.checked_add(q_terms[CellWitness::IDX_REMOVALS].mantissa))
            .and_then(|v| v.checked_add(q_terms[CellWitness::IDX_RECLASS_OUT].mantissa))
            .and_then(|v| v.checked_sub(q_terms[CellWitness::IDX_RECLASS_IN].mantissa))
            .ok_or_else(|| ref_218("growth.rollforward.target_net_overflow"))?;

        let (closed_acc, closed_mort) = close_model_flows_largest_remainder(
            q_terms[CellWitness::IDX_ACCRETION].mantissa,
            q_terms[CellWitness::IDX_MORTALITY].mantissa,
            target_net,
        )?;

        let growth_qty = ExactQty::new(closed_acc, ROLLFORWARD_SCALE, unit);
        let bg_mort_qty = ExactQty::new(closed_mort, ROLLFORWARD_SCALE, unit);

        // Live HarvestBookings in [period_start, period_end) (supersedes replaces; NEVER dedup!).
        // Validate non-negativity, missing predecessors, forks, and cycles -> FFOREST-REF-711.
        let cell_harvests: Vec<&HarvestBooking> = harvest
            .iter()
            .filter(|h| h.cell == cw.cell && in_period(h.at, period_start, period_end))
            .collect();
        let mut all_sources: BTreeSet<Digest32> = BTreeSet::new();
        for h in &cell_harvests {
            if h.quantity.mantissa < 0 {
                return Err(ref_711("growth.rollforward.harvest.negative_quantity"));
            }
            all_sources.insert(h.source);
        }
        let mut superseded_sources: BTreeSet<Digest32> = BTreeSet::new();
        let mut supersedes_map: BTreeMap<Digest32, Digest32> = BTreeMap::new();
        for h in &cell_harvests {
            if let Some(sup) = h.supersedes {
                if sup == h.source {
                    return Err(ref_711("growth.rollforward.harvest.self_supersede"));
                }
                if !all_sources.contains(&sup) {
                    return Err(ref_711("growth.rollforward.harvest.missing_predecessor"));
                }
                if !superseded_sources.insert(sup) {
                    return Err(ref_711("growth.rollforward.harvest.supersedes_fork"));
                }
                if supersedes_map.insert(h.source, sup).is_some() {
                    return Err(ref_711("growth.rollforward.harvest.duplicate_superseding_source"));
                }
            }
        }
        // Detect cycles in the supersedes chain (e.g. A -> B -> A).
        for &start in supersedes_map.keys() {
            let mut cur = start;
            let mut visited: BTreeSet<Digest32> = BTreeSet::new();
            visited.insert(cur);
            while let Some(&next) = supersedes_map.get(&cur) {
                if !visited.insert(next) {
                    return Err(ref_711("growth.rollforward.harvest.supersedes_cycle"));
                }
                cur = next;
            }
        }
        let mut harvest_qty = zero_qty;
        for h in &cell_harvests {
            if superseded_sources.contains(&h.source) {
                continue;
            }
            let h_q = rescale_exact_same_unit(h.quantity, ROLLFORWARD_SCALE, unit)?;
            harvest_qty = checked_add_same(harvest_qty, h_q, "growth.rollforward.harvest_sum")?;
        }

        // RemeasureInput in [period_start, period_end) (`B3D-WP-05a-97`), ordered canonically.
        let mut cell_remeasures: Vec<&RemeasureInput> = remeasure
            .iter()
            .filter(|rm| rm.cell == cw.cell && in_period(rm.at, period_start, period_end))
            .collect();
        cell_remeasures.sort_by_key(|rm| (rm.at, rm.prior_cut, rm.new_cut));
        let mut remeasure_qty = zero_qty;
        let mut closing_qty = q_terms[CellWitness::IDX_CLOSING];
        for rm in cell_remeasures {
            if rm.prior_cut == rm.new_cut {
                return Err(ref_218("growth.rollforward.remeasure.same_cut"));
            }
            if rm.prior_closing.mantissa < 0 || rm.new_closing.mantissa < 0 {
                return Err(ref_711("growth.rollforward.remeasure.negative_stock"));
            }
            let p_c = rescale_exact_same_unit(rm.prior_closing, ROLLFORWARD_SCALE, unit)?;
            let n_c = rescale_exact_same_unit(rm.new_closing, ROLLFORWARD_SCALE, unit)?;
            let delta = checked_sub_same(n_c, p_c, "growth.rollforward.remeasure_delta")?;
            remeasure_qty =
                checked_add_same(remeasure_qty, delta, "growth.rollforward.remeasure_sum")?;
            closing_qty = n_c;
        }

        let reclass_in_qty = checked_add_same(
            q_terms[CellWitness::IDX_RECLASS_IN],
            age_move_in,
            "growth.rollforward.reclass_in_sum",
        )?;
        let reclass_out_qty = q_terms[CellWitness::IDX_RECLASS_OUT];

        let built_row = RollForward {
            cell: cw.cell.clone(),
            period: cw.period,
            opening,
            growth: growth_qty,
            mortality: bg_mort_qty,
            harvest: harvest_qty,
            remeasure: remeasure_qty,
            reclass_in: reclass_in_qty,
            reclass_out: reclass_out_qty,
            closing: closing_qty,
        };
        pending_period_rows.push(built_row.clone());
        rows_by_key.insert((cw.cell.clone(), cw.period.from, cw.period.years), built_row);
    }

    // Apply §21 damage mortality (`to = None`) and salvage degrade (`to = Some(target)`) bookings.
    // Booked flows are never adjusted or silently dropped.
    for df in damage {
        if df.quantity.mantissa < 0 {
            return Err(ref_711("growth.rollforward.damage.negative_quantity"));
        }
        if df.to == Some(df.cell.product) {
            return Err(ref_711("growth.rollforward.damage.self_reclass"));
        }
        let df_q = rescale_exact_same_unit(df.quantity, ROLLFORWARD_SCALE, unit)?;
        // Locate the matching period row for `df.cell` containing `df.at`.
        let matching_key = rows_by_key
            .keys()
            .find(|(cell, from, years)| {
                if cell != &df.cell {
                    return false;
                }
                let Ok(p) = Period::new(*from, *years) else {
                    return false;
                };
                let Ok(end) = period_end_time(p) else {
                    return false;
                };
                in_period(df.at, *from, end)
            })
            .cloned();

        let Some(src_key) = matching_key else {
            continue;
        };
        let period = Period::new(src_key.1, src_key.2)
            .map_err(|_| ref_218("growth.rollforward.damage.period"))?;

        match df.to {
            None => {
                let row = rows_by_key
                    .get_mut(&src_key)
                    .expect("src_key present in rows_by_key");
                row.mortality =
                    checked_add_same(row.mortality, df_q, "growth.rollforward.damage_mortality")?;
            }
            Some(target_product) => {
                {
                    let src_row = rows_by_key
                        .get_mut(&src_key)
                        .expect("src_key present in rows_by_key");
                    src_row.reclass_out = checked_add_same(
                        src_row.reclass_out,
                        df_q,
                        "growth.rollforward.damage_degrade_out",
                    )?;
                }
                let dst_cell = AgeProductCell::new(
                    df.cell.stand.clone(),
                    df.cell.age_class,
                    target_product,
                )
                .map_err(|_| ref_218("growth.rollforward.damage.invalid_target"))?;
                let dst_key = (dst_cell.clone(), period.from, period.years);
                let dst_row = rows_by_key.entry(dst_key).or_insert_with(|| {
                    let prev_open = prior_by_cell
                        .get(&dst_cell)
                        .map(|(_, q)| *q)
                        .unwrap_or(zero_qty);
                    RollForward {
                        cell: dst_cell,
                        period,
                        opening: prev_open,
                        growth: zero_qty,
                        mortality: zero_qty,
                        harvest: zero_qty,
                        remeasure: zero_qty,
                        reclass_in: zero_qty,
                        reclass_out: zero_qty,
                        closing: prev_open,
                    }
                });
                dst_row.reclass_in = checked_add_same(
                    dst_row.reclass_in,
                    df_q,
                    "growth.rollforward.damage_degrade_in",
                )?;
            }
        }
    }

    let mut rows: Vec<RollForward> = rows_by_key.into_values().collect();
    rows.sort_by(canonical_row_cmp);
    Ok((rows, records))
}

/// Inspect every [`RollForward`] row in canonical order and return all rows violating `INV-GROW-13`
/// or non-negativity constraints (`BD-164`, `BD-165`).
pub fn inspect_commit_residuals(rows: &[RollForward]) -> Vec<CommitResidual> {
    let mut ordered: Vec<&RollForward> = rows.iter().collect();
    ordered.sort_by(|a, b| canonical_row_cmp(a, b));

    let mut failures = Vec::new();
    for row in ordered {
        let unit = row.opening.unit;
        let scale = row.opening.scale;
        let all_fields: [(&'static str, ExactQty, bool); 8] = [
            ("opening", row.opening, true),
            ("growth", row.growth, true),
            ("mortality", row.mortality, true),
            ("harvest", row.harvest, true),
            ("remeasure", row.remeasure, false),
            ("reclass_in", row.reclass_in, true),
            ("reclass_out", row.reclass_out, true),
            ("closing", row.closing, true),
        ];

        let mut field_err: Option<&'static str> = None;
        for (name, qty, must_be_nonneg) in all_fields {
            if qty.unit != unit || qty.scale != scale {
                field_err = Some(name);
                break;
            }
            if must_be_nonneg && qty.mantissa < 0 {
                field_err = Some(name);
                break;
            }
        }
        if let Some(bad_field) = field_err {
            let bad_m = all_fields
                .iter()
                .find(|(n, _, _)| *n == bad_field)
                .map(|(_, q, _)| q.mantissa)
                .unwrap_or(0);
            failures.push(CommitResidual {
                cell: row.cell.clone(),
                period: row.period,
                residual_mantissa: bad_m,
                scale,
                unit,
                invalid_field: Some(bad_field),
            });
            continue;
        }

        // expected_closing = opening + growth - mortality - harvest + remeasure + reclass_in - reclass_out
        let expected = row
            .opening
            .mantissa
            .checked_add(row.growth.mantissa)
            .and_then(|v| v.checked_sub(row.mortality.mantissa))
            .and_then(|v| v.checked_sub(row.harvest.mantissa))
            .and_then(|v| v.checked_add(row.remeasure.mantissa))
            .and_then(|v| v.checked_add(row.reclass_in.mantissa))
            .and_then(|v| v.checked_sub(row.reclass_out.mantissa));

        match expected {
            Some(exp_m) => {
                let Some(res_m) = row.closing.mantissa.checked_sub(exp_m) else {
                    failures.push(CommitResidual {
                        cell: row.cell.clone(),
                        period: row.period,
                        residual_mantissa: i128::MAX,
                        scale,
                        unit,
                        invalid_field: Some("closing"),
                    });
                    continue;
                };
                if res_m != 0 {
                    failures.push(CommitResidual {
                        cell: row.cell.clone(),
                        period: row.period,
                        residual_mantissa: res_m,
                        scale,
                        unit,
                        invalid_field: None,
                    });
                }
            }
            None => {
                failures.push(CommitResidual {
                    cell: row.cell.clone(),
                    period: row.period,
                    residual_mantissa: i128::MAX,
                    scale,
                    unit,
                    invalid_field: Some("overflow"),
                });
            }
        }
    }
    failures
}

/// Enforce `INV-GROW-13` (`ADR-GROW-08`) exact commit identity on every [`RollForward`] row
/// (`BD-164`).
///
/// Refuses `FFOREST-REF-711` (`RollForwardResidual`, exit 3) naming the first failing cell in
/// canonical order, its period, the failing field (if negative/mismatched) or signed residual
/// mantissa, and never modifies any row or plugs a residual. Never emits `FFOREST-REF-101`.
#[allow(clippy::result_large_err)]
pub fn verify_commit(rows: &[RollForward]) -> Result<(), Refusal> {
    let failures = inspect_commit_residuals(rows);
    if let Some(first) = failures.first() {
        let stand = clean_loc(first.cell.stand.as_str());
        let prod = product_tag(first.cell.product);
        let locator = if let Some(field) = first.invalid_field {
            format!(
                "growth.rollforward.commit.invalid_{field}.{stand}.age{}.{prod}.t{}.y{}.m{}",
                first.cell.age_class,
                first.period.from.as_micros(),
                first.period.years,
                first.residual_mantissa,
            )
        } else {
            format!(
                "growth.rollforward.commit.residual.{stand}.age{}.{prod}.t{}.y{}.res_{}",
                first.cell.age_class,
                first.period.from.as_micros(),
                first.period.years,
                first.residual_mantissa,
            )
        };
        return Err(ref_711(&locator));
    }

    // Enforce stand-period reclassification conservation: Σ reclass_in == Σ reclass_out per
    // (stand, period, unit) so volume can never be created or destroyed across products/age classes.
    let mut reclass_balance: BTreeMap<(StandId, ForestTime, u8, MeasUnit), (u8, i128)> =
        BTreeMap::new();
    for row in rows {
        let key = (
            row.cell.stand.clone(),
            row.period.from,
            row.period.years,
            row.opening.unit,
        );
        let diff = row
            .reclass_in
            .mantissa
            .checked_sub(row.reclass_out.mantissa)
            .ok_or_else(|| ref_711("growth.rollforward.commit.reclass_diff_overflow"))?;
        match reclass_balance.get_mut(&key) {
            None => {
                reclass_balance.insert(key, (row.opening.scale, diff));
            }
            Some((scale, acc)) => {
                if *scale != row.opening.scale {
                    let target_scale = (*scale).max(row.opening.scale);
                    let a_q = rescale_exact_same_unit(
                        ExactQty::new(*acc, *scale, row.opening.unit),
                        target_scale,
                        row.opening.unit,
                    )?;
                    let d_q = rescale_exact_same_unit(
                        ExactQty::new(diff, row.opening.scale, row.opening.unit),
                        target_scale,
                        row.opening.unit,
                    )?;
                    *scale = target_scale;
                    *acc = a_q
                        .mantissa
                        .checked_add(d_q.mantissa)
                        .ok_or_else(|| ref_711("growth.rollforward.commit.reclass_sum_overflow"))?;
                } else {
                    *acc = acc
                        .checked_add(diff)
                        .ok_or_else(|| ref_711("growth.rollforward.commit.reclass_sum_overflow"))?;
                }
            }
        }
    }
    for ((stand, from, years, _), (_, net_diff)) in reclass_balance {
        if net_diff != 0 {
            let locator = format!(
                "growth.rollforward.commit.reclass_imbalance.{}.t{}.y{years}.diff_{net_diff}",
                clean_loc(stand.as_str()),
                from.as_micros(),
            );
            return Err(ref_711(&locator));
        }
    }
    Ok(())
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn exact_ratio_from_u128(num: u128, den: u128) -> Result<Ratio, Refusal> {
    if den == 0 {
        return Err(ref_218("growth.rollforward.drain.zero_denominator"));
    }
    let g = gcd_u128(num, den);
    let rn = i64::try_from(num / g)
        .map_err(|_| ref_218("growth.rollforward.drain.ratio_num_overflow"))?;
    let rd = u64::try_from(den / g)
        .map_err(|_| ref_218("growth.rollforward.drain.ratio_den_overflow"))?;
    Ratio::from_parts(rn, rd).map_err(|_| ref_218("growth.rollforward.drain.ratio_invalid"))
}

/// Aggregate [`RollForward`] rows into per-`(age_class, product, period)` growth-to-drain rows
/// (`ADR-GROW-08`, `E212`, `B3D-WP-05a-96`).
///
/// `drain` is realized harvest; `mortality` stays in its own column; `growth` is gross accretion;
/// `growth_to_drain` is `Some(Ratio)` iff `drain > 0`, else `None`. Never produces a single
/// pooled growth-to-drain ratio across rows.
#[allow(clippy::result_large_err)]
pub fn drain_by_age_product(rows: &[RollForward]) -> Result<DrainTable, Refusal> {
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    struct DrainKey {
        age_class: u8,
        product_idx: usize,
        from: ForestTime,
        years: u8,
    }

    struct DrainAcc {
        product: ProductClass,
        period: Period,
        growth: ExactQty,
        drain: ExactQty,
        mortality: ExactQty,
        opening: ExactQty,
        closing: ExactQty,
    }

    let mut groups: BTreeMap<DrainKey, DrainAcc> = BTreeMap::new();

    for row in rows {
        let key = DrainKey {
            age_class: row.cell.age_class,
            product_idx: product_index(row.cell.product),
            from: row.period.from,
            years: row.period.years,
        };
        match groups.get_mut(&key) {
            None => {
                groups.insert(
                    key,
                    DrainAcc {
                        product: row.cell.product,
                        period: row.period,
                        growth: row.growth,
                        drain: row.harvest,
                        mortality: row.mortality,
                        opening: row.opening,
                        closing: row.closing,
                    },
                );
            }
            Some(acc) => {
                acc.growth = checked_add_same(acc.growth, row.growth, "growth.rollforward.drain.growth")?;
                acc.drain = checked_add_same(acc.drain, row.harvest, "growth.rollforward.drain.harvest")?;
                acc.mortality =
                    checked_add_same(acc.mortality, row.mortality, "growth.rollforward.drain.mortality")?;
                acc.opening = checked_add_same(acc.opening, row.opening, "growth.rollforward.drain.opening")?;
                acc.closing = checked_add_same(acc.closing, row.closing, "growth.rollforward.drain.closing")?;
            }
        }
    }

    let mut out = Vec::with_capacity(groups.len());
    for (key, acc) in groups {
        let DrainAcc {
            product,
            period,
            growth,
            drain,
            mortality,
            opening,
            closing,
        } = acc;
        if growth.mantissa < 0 || drain.mantissa < 0 {
            return Err(ref_711("growth.rollforward.drain.negative_flow"));
        }
        let growth_to_drain = if drain.mantissa > 0 {
            Some(exact_ratio_from_u128(
                growth.mantissa as u128,
                drain.mantissa as u128,
            )?)
        } else {
            None
        };
        out.push(DrainRow {
            age_class: key.age_class,
            product,
            period,
            growth,
            drain,
            mortality,
            opening,
            closing,
            growth_to_drain,
        });
    }
    Ok(DrainTable { rows: out })
}

/// Compute an area-weighted intensive per-acre view of extensive [`RollForward`] closing stocks
/// (`ADR-GROW-08`, `B3D-WP-05a-83`), tagged `Additivity::Intensive { weight: WeightKind::Area }`.
#[allow(clippy::result_large_err)]
pub fn per_acre_area_weighted(rows_and_acres: &[(&RollForward, ExactQty)]) -> Result<PerAcreView, Refusal> {
    if rows_and_acres.is_empty() {
        return Err(ref_218("growth.rollforward.per_acre.empty"));
    }
    let vol_unit = rows_and_acres[0].0.closing.unit;
    let mut vol_scale = rows_and_acres[0].0.closing.scale;
    let mut area_scale = rows_and_acres[0].1.scale;
    for &(row, acres) in rows_and_acres {
        if row.closing.unit != vol_unit {
            return Err(ref_711("growth.rollforward.per_acre.vol_unit_mismatch"));
        }
        if acres.unit != UNIT_ACRE {
            return Err(ref_711("growth.rollforward.per_acre.acres_unit_mismatch"));
        }
        if acres.mantissa <= 0 {
            return Err(ref_218("growth.rollforward.per_acre.nonpositive_acres"));
        }
        vol_scale = vol_scale.max(row.closing.scale);
        area_scale = area_scale.max(acres.scale);
    }

    let mut total_vol = ExactQty::new(0, vol_scale, vol_unit);
    let mut total_area = ExactQty::new(0, area_scale, UNIT_ACRE);
    for &(row, acres) in rows_and_acres {
        let v_scaled = rescale_exact_same_unit(row.closing, vol_scale, vol_unit)?;
        let a_scaled = rescale_exact_same_unit(acres, area_scale, UNIT_ACRE)?;
        total_vol = checked_add_same(total_vol, v_scaled, "growth.rollforward.per_acre.vol")?;
        total_area = checked_add_same(total_area, a_scaled, "growth.rollforward.per_acre.area")?;
    }

    let mut work = WorkBudget::default();
    let vol_num = WideInt::from_i128(total_vol.mantissa);
    let vol_den = WideInt::from_u128(10)
        .pow(u128::from(total_vol.scale), &mut work)
        .map_err(|_| ref_218("growth.rollforward.per_acre.vol_pow"))?;
    let vol_wf = WideFrac::new(vol_num, vol_den, &mut work)
        .map_err(|_| ref_218("growth.rollforward.per_acre.vol_frac"))?;

    let area_num = WideInt::from_i128(total_area.mantissa);
    let area_den = WideInt::from_u128(10)
        .pow(u128::from(total_area.scale), &mut work)
        .map_err(|_| ref_218("growth.rollforward.per_acre.area_pow"))?;
    let area_wf = WideFrac::new(area_num, area_den, &mut work)
        .map_err(|_| ref_218("growth.rollforward.per_acre.area_frac"))?;

    let per_acre_exact = vol_wf
        .div(&area_wf, &mut work)
        .map_err(|_| ref_218("growth.rollforward.per_acre.div"))?;

    Ok(PerAcreView {
        additivity: Additivity::Intensive {
            weight: WeightKind::Area,
        },
        total_volume: total_vol,
        total_acres: total_area,
        per_acre_exact,
    })
}

/// Handle a Landbase area-version amendment at a period start (`B3D-WP-05a-97`):
/// closes the stand's cells under `old_landbase` and reopens them under `new_landbase` with
/// **zero** `reclass_in`/`reclass_out` terms (the area difference belongs to §25 acquisition,
/// disposition, or transfer — never biological reclassification).
#[allow(clippy::result_large_err)]
pub fn close_and_reopen_landbase_amendment(
    old_landbase: LandbaseId,
    new_landbase: LandbaseId,
    old_closing_rows: &[RollForward],
    new_opening_stocks: &[(AgeProductCell, ExactQty)],
    next_period: Period,
) -> Result<LandbaseAreaAmendment, Refusal> {
    if old_landbase == new_landbase {
        return Err(ref_218("growth.rollforward.area_amendment.same_landbase"));
    }
    verify_commit(old_closing_rows)?;
    let mut opened = Vec::with_capacity(new_opening_stocks.len());
    for (cell, stock) in new_opening_stocks {
        if stock.mantissa < 0 {
            return Err(ref_711("growth.rollforward.area_amendment.negative_opening"));
        }
        let zero = ExactQty::new(0, stock.scale, stock.unit);
        opened.push(RollForward {
            cell: cell.clone(),
            period: next_period,
            opening: *stock,
            growth: zero,
            mortality: zero,
            harvest: zero,
            remeasure: zero,
            reclass_in: zero,
            reclass_out: zero,
            closing: *stock,
        });
    }
    opened.sort_by(canonical_row_cmp);
    verify_commit(&opened)?;
    Ok(LandbaseAreaAmendment {
        old_landbase,
        new_landbase,
        closed_under_old: old_closing_rows.to_vec(),
        opened_under_new: opened,
    })
}

/// Verify per-draw biological-capital roll-forward sets independently for every realization `r`
/// (`B3D-WP-05a-98`), refusing `FFOREST-REF-711` if any draw violates `INV-GROW-13`.
#[allow(clippy::result_large_err)]
pub fn verify_per_draw_commit(per_draw: &[(RealizationIdx, RollForward)]) -> Result<(), Refusal> {
    let mut by_draw: BTreeMap<RealizationIdx, Vec<RollForward>> = BTreeMap::new();
    for (r, row) in per_draw {
        by_draw.entry(*r).or_default().push(row.clone());
    }
    for rows in by_draw.values() {
        verify_commit(rows)?;
    }
    Ok(())
}

/// Compute a cross-draw projection summary across verified per-draw [`RollForward`] rows
/// (`B3D-WP-05a-98`). Explicitly returns [`CrossDrawRollForwardSummary`], never a [`RollForward`].
#[allow(clippy::result_large_err)]
pub fn summarize_across_draws(
    per_draw: &[(RealizationIdx, RollForward)],
) -> Result<Vec<CrossDrawRollForwardSummary>, Refusal> {
    verify_per_draw_commit(per_draw)?;
    let mut grouped: BTreeMap<(AgeProductCell, ForestTime, u8), (Period, Vec<ExactQty>)> =
        BTreeMap::new();
    for (_, row) in per_draw {
        let key = (row.cell.clone(), row.period.from, row.period.years);
        grouped
            .entry(key)
            .or_insert_with(|| (row.period, Vec::new()))
            .1
            .push(row.closing);
    }
    let mut work = WorkBudget::default();
    let mut out = Vec::with_capacity(grouped.len());
    for ((cell, _, _), (period, closings)) in grouped {
        let n = closings.len();
        let unit = closings[0].unit;
        let scale = closings[0].scale;
        let mut sum = ExactQty::new(0, scale, unit);
        for c in closings {
            sum = checked_add_same(sum, c, "growth.rollforward.cross_draw.sum")?;
        }
        let scale_pow = WideInt::from_u128(10)
            .pow(u128::from(scale), &mut work)
            .map_err(|_| ref_218("growth.rollforward.cross_draw.pow"))?;
        let denom = scale_pow
            .mul(&WideInt::from_u128(n as u128), &mut work)
            .map_err(|_| ref_218("growth.rollforward.cross_draw.denom"))?;
        let mean_closing_exact = WideFrac::new(WideInt::from_i128(sum.mantissa), denom, &mut work)
            .map_err(|_| ref_218("growth.rollforward.cross_draw.frac"))?;
        out.push(CrossDrawRollForwardSummary {
            cell,
            period,
            draw_count: n,
            mean_closing_exact,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::PRODUCTS;
    use crate::inventory::belief::fmt_belief;
    use crate::state::{SiteDraw, TreatmentHistory};
    use fforest_core::data_contract::DbhProtocol;
    use fforest_core::ids::{ClaimId, ClaimRef};
    use fforest_core::money::RoundingInput;
    use fforest_core::rand::{self, PhiloxKey};
    use fforest_core::refusal::REF_101;
    use fforest_core::units::{Known, UnknownWhy};

    fn ts(year: i32, month: u8, day: u8) -> ForestTime {
        ForestTime::from_civil(CivilDate::new(year, month, day).expect("date"), 0)
            .expect("representable time")
    }

    fn cell(stand: &str, age_class: u8, product: ProductClass) -> AgeProductCell {
        AgeProductCell::new(StandId::new(stand).expect("stand"), age_class, product).expect("cell")
    }

    fn q6(mantissa: i128) -> ExactQty {
        ExactQty::new(mantissa, ROLLFORWARD_SCALE, UNIT_ROLLFORWARD_VOLUME)
    }

    fn q_units(units: i128) -> ExactQty {
        ExactQty::new(
            units * ROLLFORWARD_SCALE_FACTOR,
            ROLLFORWARD_SCALE,
            UNIT_ROLLFORWARD_VOLUME,
        )
    }

    fn acres_q(mantissa: i128, scale: u8) -> ExactQty {
        ExactQty::new(mantissa, scale, UNIT_ACRE)
    }

    fn digest(tag: &str) -> Digest32 {
        Digest32::derive("BD-164/test", tag.as_bytes())
    }

    fn sample_meta(stand: &str, at: ForestTime) -> StandMeta {
        StandMeta {
            stand: StandId::new(stand).expect("stand"),
            at,
            site: SiteDraw {
                site_index: ClaimRef {
                    id: ClaimId(digest("si")),
                    assessment: None,
                },
                site_index_ft: Known::Is(70.0),
                slope_permille: 0,
                slope_cos_aspect_permille: 0,
                slope_sin_aspect_permille: 0,
                eco_unit: Known::Unknown(UnknownWhy::Unrecorded),
                fvs_sn_eco_unit: Known::Unknown(UnknownWhy::Unrecorded),
            },
            dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
            history: TreatmentHistory::default(),
        }
    }

    fn next_u64(key: &PhiloxKey, ctr: &mut u64) -> u64 {
        let w = rand::draw(key, *ctr);
        *ctr += 1;
        u64::from(w[0]) | (u64::from(w[1]) << 32)
    }

    #[test]
    fn rollforward_identity_exact() {
        // 1,024 deterministic cases seeded from a fixed PhiloxKey through lift::philox (`BD-164`).
        let (base_seed, _) = rand::seed_root("BD-164/rollforward_identity_exact/v1", 0x00BD_0164);
        let mut reclass_cases = 0usize;
        let mut age_move_cases = 0usize;
        let mut remeasure_cases = 0usize;
        let mut supersede_cases = 0usize;

        for case_idx in 0..1024u32 {
            let key = PhiloxKey {
                seed: u64::from_le_bytes(base_seed.0[0..8].try_into().unwrap())
                    ^ u64::from(case_idx),
                kernel: 0x00BD_0164,
                tile: case_idx,
            };
            let mut ctr = 0u64;

            let n_stands = 1 + (next_u64(&key, &mut ctr) % 8) as usize;
            let n_periods = 1 + (next_u64(&key, &mut ctr) % 4) as usize;
            let do_reclass = case_idx.is_multiple_of(2) || next_u64(&key, &mut ctr).is_multiple_of(2);
            let do_age_move = case_idx.is_multiple_of(3);
            let do_remeasure = case_idx.is_multiple_of(4);
            let do_supersede = case_idx.is_multiple_of(5);
            let draws_n: u32 = if case_idx == 0 { 64 } else { 1 };

            if do_reclass {
                reclass_cases += 1;
            }
            if do_age_move {
                age_move_cases += 1;
            }
            if do_remeasure {
                remeasure_cases += 1;
            }
            if do_supersede {
                supersede_cases += 1;
            }

            let run_case = |seed_key: &PhiloxKey| -> (Vec<(RealizationIdx, RollForward)>, Vec<RoundingRecord>) {
                let mut local_ctr = 100u64;
                let mut all_per_draw = Vec::new();
                let mut all_recs = Vec::new();

                for r_idx in 0..draws_n {
                    let r = RealizationIdx(r_idx);
                    let mut prior_rows: Vec<RollForward> = Vec::new();
                    let mut year_cursor = 2025i32;

                    // Choose starting age in 0..=200y per stand.
                    let mut stand_ages: Vec<u16> = (0..n_stands)
                        .map(|_| (next_u64(seed_key, &mut local_ctr) % 201) as u16)
                        .collect();

                    for p_idx in 0..n_periods {
                        let years = 1 + (next_u64(seed_key, &mut local_ctr) % 5) as u8;
                        let p_from = ts(year_cursor, 1, 1);
                        let period = Period::new(p_from, years).expect("period");
                        let mid_at = ts(year_cursor, 6, 15);
                        year_cursor += i32::from(years);

                        // Advance age at period start when testing age-class moves.
                        if p_idx > 0 && do_age_move {
                            for age in &mut stand_ages {
                                *age = age.saturating_add(5);
                            }
                        }

                        // Use 1.0 acre so large exact mantissas up to 10^15 stay cleanly representable
                        // in f64-derived witness terms and exact integer closures.
                        let acres = acres_q(1_000_000, 6);
                        let mut witnesses = Vec::new();
                        let mut harvests = Vec::new();
                        let mut remeasures = Vec::new();

                        // Map previous closing per (stand, product_idx) so opening matches exact prior closing.
                        let mut prior_sp: BTreeMap<(String, usize), i128> = BTreeMap::new();
                        for pr in &prior_rows {
                            if pr.closing.mantissa > 0 {
                                prior_sp.insert(
                                    (pr.cell.stand.as_str().to_owned(), product_index(pr.cell.product)),
                                    pr.closing.mantissa,
                                );
                            }
                        }

                        for (s_i, &age_y) in stand_ages.iter().enumerate() {
                            let s_name = format!("S{case_idx}-{s_i}");
                            let age_cls = u8::try_from(age_y / 5).unwrap_or(u8::MAX);

                            // Compute opening stock for all 6 products first so paired Pulpwood -> Sawlog
                            // reclass satisfies Σ reclass_in == Σ reclass_out identically.
                            let mut stand_open = [0i128; 6];
                            for (prod_i, &_prod) in PRODUCTS.iter().enumerate() {
                                stand_open[prod_i] = if p_idx == 0 {
                                    let scale_cap: u64 = if case_idx.is_multiple_of(16) && prod_i == 0 {
                                        500_000_000_000_000 // 5e14 at scale 6
                                    } else {
                                        5_000_000_000 // 5,000 ft^3
                                    };
                                    100_000_000 + (next_u64(seed_key, &mut local_ctr) % scale_cap) as i128
                                } else {
                                    *prior_sp.get(&(s_name.clone(), prod_i)).unwrap_or(&0)
                                };
                            }

                            let paired_rc: i128 = if do_reclass && stand_open[3] > 2_000_000 {
                                let raw = (next_u64(seed_key, &mut local_ctr) % 50_000_000) as i128;
                                raw.min(stand_open[3] / 4)
                            } else {
                                0
                            };

                            for (prod_i, &prod) in PRODUCTS.iter().enumerate() {
                                let c = cell(&s_name, age_cls, prod);
                                let open_m = stand_open[prod_i];
                                let acc_m = (next_u64(seed_key, &mut local_ctr) % 500_000_000) as i128;
                                let max_out = open_m + acc_m;
                                let mort_m = ((next_u64(seed_key, &mut local_ctr) % 100_000_000) as i128)
                                    .min(max_out / 4);
                                let (rin_m, rout_m) = if prod == ProductClass::Sawlog {
                                    (paired_rc, 0)
                                } else if prod == ProductClass::Pulpwood {
                                    (0, paired_rc)
                                } else {
                                    (0, 0)
                                };
                                let rem_cap = (max_out - mort_m - rout_m) / 3;
                                let rem_m = if rem_cap > 0 {
                                    ((next_u64(seed_key, &mut local_ctr) % 200_000_000) as i128)
                                        .min(rem_cap)
                                } else {
                                    0
                                };
                                let close_m = open_m + acc_m - mort_m - rem_m + rin_m - rout_m;
                                assert!((0..=MAX_FLOW_MANTISSA).contains(&close_m));

                                let to_f = |m: i128| (m as f64) / (ROLLFORWARD_SCALE_FACTOR as f64);
                                // Recompute exact quantized values through the same f64 path to match
                                // how a real growth kernel emits witness + harvest bookings.
                                let w = [
                                    to_f(open_m),
                                    to_f(acc_m),
                                    to_f(mort_m),
                                    to_f(rem_m),
                                    to_f(rin_m),
                                    to_f(rout_m),
                                    to_f(close_m),
                                ];
                                let (q_rem, _) = quantize_rollforward_term(
                                    WitnessScalar(w[3]),
                                    UNIT_ROLLFORWARD_VOLUME,
                                    Some(&default_rollforward_rounding()),
                                )
                                .expect("q_rem");
                                let (q_close, _) = quantize_rollforward_term(
                                    WitnessScalar(w[6]),
                                    UNIT_ROLLFORWARD_VOLUME,
                                    Some(&default_rollforward_rounding()),
                                )
                                .expect("q_close");

                                witnesses.push(CellWitness {
                                    cell: c.clone(),
                                    period,
                                    w,
                                });

                                if q_rem.mantissa > 0 {
                                    let s1 = digest(&format!("h-{case_idx}-{r_idx}-{p_idx}-{s_i}-{prod_i}-1"));
                                    if do_supersede && prod == ProductClass::Sawlog {
                                        let s2 = digest(&format!("h-{case_idx}-{r_idx}-{p_idx}-{s_i}-{prod_i}-2"));
                                        harvests.push(HarvestBooking {
                                            cell: c.clone(),
                                            at: mid_at,
                                            quantity: q6(q_rem.mantissa + 1_000_000),
                                            source: s1,
                                            supersedes: None,
                                        });
                                        harvests.push(HarvestBooking {
                                            cell: c.clone(),
                                            at: mid_at,
                                            quantity: q_rem,
                                            source: s2,
                                            supersedes: Some(s1),
                                        });
                                    } else {
                                        harvests.push(HarvestBooking {
                                            cell: c.clone(),
                                            at: mid_at,
                                            quantity: q_rem,
                                            source: s1,
                                            supersedes: None,
                                        });
                                    }
                                }

                                if do_remeasure && p_idx == 0 && prod == ProductClass::Sawlog && q_close.mantissa > 10_000_000 {
                                    let signed_delta = if case_idx.is_multiple_of(8) { -5_000_000 } else { 5_000_000 };
                                    remeasures.push(RemeasureInput {
                                        cell: c,
                                        at: mid_at,
                                        prior_cut: EvidenceCutId(digest("cut-0")),
                                        new_cut: EvidenceCutId(digest("cut-1")),
                                        prior_closing: q_close,
                                        new_closing: q6(q_close.mantissa + signed_delta),
                                    });
                                }
                            }
                        }

                        conservation_check(&witnesses).expect("conservation passes");
                        let (rows, recs) =
                            roll_forward(&prior_rows, &witnesses, acres, &harvests, &remeasures, &[])
                                .expect("roll_forward succeeds");
                        verify_commit(&rows).expect("verify_commit passes");

                        // Check each row's opening matches prior closing (or 0 on new cell).
                        let prior_map: BTreeMap<AgeProductCell, ExactQty> = prior_rows
                            .iter()
                            .map(|pr| (pr.cell.clone(), pr.closing))
                            .collect();
                        if p_idx > 0 {
                            for row in &rows {
                                if let Some(&prev_c) = prior_map.get(&row.cell) {
                                    assert_eq!(row.opening, prev_c, "chained opening mismatch");
                                }
                            }
                        }

                        for row in &rows {
                            // Verify exact FMT-BELIEF-1 P-8 canonical round-trip on first case.
                            if case_idx == 0 && r_idx == 0 && p_idx == 0 {
                                let encoded = fmt_belief::encode(row).expect("fmt_belief encode");
                                let decoded: RollForward =
                                    fmt_belief::decode(&encoded).expect("fmt_belief decode");
                                assert_eq!(&decoded, row);
                            }
                            all_per_draw.push((r, row.clone()));
                        }
                        all_recs.extend(recs);
                        prior_rows = rows;
                    }
                }
                (all_per_draw, all_recs)
            };

            let (rows1, recs1) = run_case(&key);
            verify_per_draw_commit(&rows1).expect("per-draw commit valid");

            // Check bitwise determinism (double run gives identical rows and RoundingRecords).
            if case_idx < 32 || case_idx == 1023 {
                let (rows2, recs2) = run_case(&key);
                assert_eq!(rows1, rows2);
                assert_eq!(recs1, recs2);
            }
        }

        assert!(reclass_cases >= 512, "reclass_cases={reclass_cases}");
        assert!(age_move_cases > 0);
        assert!(remeasure_cases > 0);
        assert!(supersede_cases > 0);
    }

    #[test]
    fn unexplained_residual_refused() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let row = RollForward {
            cell: cell("STAND-A", 4, ProductClass::Sawlog),
            period: p,
            opening: q_units(1000),
            growth: q_units(120),
            mortality: q_units(20),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(1000),
        };
        let snapshot = row.clone();
        let err = verify_commit(std::slice::from_ref(&row)).unwrap_err();
        assert_eq!(err.code(), REF_711);
        assert_eq!(err.exit().0, 3);
        let loc = err.where_().as_str();
        assert!(loc.contains("STAND-A"), "locator={loc}");
        assert!(loc.contains("age4"), "locator={loc}");
        assert!(loc.contains("sawlog"), "locator={loc}");
        assert!(loc.contains(&format!("res_{}", -100 * ROLLFORWARD_SCALE_FACTOR)), "locator={loc}");
        assert_eq!(row, snapshot, "row must never be modified or plugged");
    }

    #[test]
    fn drain_by_age_product() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let make_row = |stand: &str, age: u8, prod: ProductClass, g: i128, h: i128, m: i128| {
            let open = 1000;
            let close = open + g - m - h;
            RollForward {
                cell: cell(stand, age, prod),
                period: p,
                opening: q_units(open),
                growth: q_units(g),
                mortality: q_units(m),
                harvest: q_units(h),
                remeasure: q_units(0),
                reclass_in: q_units(0),
                reclass_out: q_units(0),
                closing: q_units(close),
            }
        };
        let rows = vec![
            make_row("S2", 7, ProductClass::Pulpwood, 40, 0, 5),
            make_row("S1", 3, ProductClass::Sawlog, 30, 20, 4),
            make_row("S1", 3, ProductClass::Pulpwood, 15, 5, 2),
            make_row("S2", 7, ProductClass::Sawlog, 50, 25, 6),
        ];
        verify_commit(&rows).unwrap();
        let table = super::drain_by_age_product(&rows).unwrap();
        assert_eq!(table.len(), 4);
        let r = table.rows();
        assert_eq!((r[0].age_class, r[0].product), (3, ProductClass::Sawlog));
        assert_eq!(r[0].growth_to_drain, Some(Ratio::new(3, 2).unwrap()));
        assert_eq!(r[0].mortality, q_units(4));
        assert_eq!((r[1].age_class, r[1].product), (3, ProductClass::Pulpwood));
        assert_eq!(r[1].growth_to_drain, Some(Ratio::new(3, 1).unwrap()));
        assert_eq!((r[2].age_class, r[2].product), (7, ProductClass::Sawlog));
        assert_eq!(r[2].growth_to_drain, Some(Ratio::new(2, 1).unwrap()));
        assert_eq!((r[3].age_class, r[3].product), (7, ProductClass::Pulpwood));
        assert_eq!(r[3].growth_to_drain, None);
    }

    #[test]
    fn conservation_residual_701_before_commit() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-701", 3, ProductClass::Sawlog);
        // 1.1e-6 off relative -> refuses 701 exit 8 before any rows are built.
        let bad = CellWitness {
            cell: c.clone(),
            period: p,
            w: [1000.0, 100.0, 0.0, 0.0, 0.0, 0.0, 1100.0 + 1100.0 * 1.1e-6],
        };
        let err = conservation_check(std::slice::from_ref(&bad)).unwrap_err();
        assert_eq!(err.code(), REF_701);
        assert_eq!(err.exit().0, 8);
        let rf_err = roll_forward(&[], &[bad], acres_q(1, 0), &[], &[], &[]).unwrap_err();
        assert_eq!(rf_err.code(), REF_701);
        assert_eq!(rf_err.exit().0, 8);

        // 0.9e-6 off relative -> passes conservation_check and proceeds to exact commit identity.
        let ok = CellWitness {
            cell: c,
            period: p,
            w: [1000.0, 100.0, 0.0, 0.0, 0.0, 0.0, 1100.0 + 1100.0 * 0.9e-6],
        };
        conservation_check(std::slice::from_ref(&ok)).unwrap();
        let (rows, recs) = roll_forward(&[], &[ok], acres_q(1, 0), &[], &[], &[]).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(recs.len(), 7);
        verify_commit(&rows).unwrap();
    }

    #[test]
    fn conservation_all_zero_exact_zero() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-ZERO", 0, ProductClass::Sawlog);
        let all_zero = CellWitness {
            cell: c.clone(),
            period: p,
            w: [0.0; 7],
        };
        conservation_check(&[all_zero]).unwrap();

        // KAT (B3D-WP-05a-84): opening 1000, zero flows, closing 1000 * (1 + 1e-9) refuses 701.
        let kat = CellWitness {
            cell: c,
            period: p,
            w: [1000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1000.0 * (1.0 + 1e-9)],
        };
        let err = conservation_check(&[kat]).unwrap_err();
        assert_eq!(err.code(), REF_701);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn conservation_nonfinite_refused() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        for bad_val in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let cw = CellWitness {
                cell: cell("S-NF", 1, ProductClass::Pulpwood),
                period: p,
                w: [100.0, bad_val, 0.0, 0.0, 0.0, 0.0, 100.0],
            };
            let err = conservation_check(&[cw]).unwrap_err();
            assert_eq!(err.code(), REF_701);
            assert_eq!(err.exit().0, 8);
        }
    }

    #[test]
    fn refusal_701_distinct_from_711() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-SEP", 2, ProductClass::Sawlog);
        // 701 input never reaches commit identity.
        let bad_701 = CellWitness {
            cell: c.clone(),
            period: p,
            w: [1000.0, 50.0, 0.0, 0.0, 0.0, 0.0, 1050.05],
        };
        let e701 = roll_forward(&[], &[bad_701], acres_q(1, 0), &[], &[], &[]).unwrap_err();
        assert_eq!(e701.code(), REF_701);
        assert_eq!(e701.exit().0, 8);

        // f64-clean input with a missing harvest booking returns 711 from verify_commit, never 701.
        let clean_w = CellWitness {
            cell: c,
            period: p,
            w: [1000.0, 100.0, 20.0, 250.0, 0.0, 0.0, 830.0],
        };
        conservation_check(std::slice::from_ref(&clean_w)).unwrap();
        let (rows, _) = roll_forward(&[], &[clean_w], acres_q(1, 0), &[], &[], &[]).unwrap();
        let e711 = verify_commit(&rows).unwrap_err();
        assert_eq!(e711.code(), REF_711);
        assert_eq!(e711.exit().0, 3);
        assert_ne!(e711.code(), REF_701);
    }

    #[test]
    fn refusal_replaces_101() {
        assert_eq!(Refusal::check_conservation_code(Some(REF_701)).unwrap(), REF_701);
        assert_eq!(Refusal::check_conservation_code(Some(REF_711)).unwrap(), REF_711);
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let e701 = conservation_check(&[CellWitness {
            cell: cell("S-CONS", 1, ProductClass::Sawlog),
            period: p,
            w: [1000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1000.0 * (1.0 + 1e-9)],
        }])
        .unwrap_err();
        assert_eq!(e701.code(), REF_701);
        assert_ne!(e701.code(), REF_101);
        assert!(!e701.where_().as_str().contains("101"));
        assert!(!e701.to_string().contains("FFOREST-REF-101"));

        let e711 = verify_commit(&[RollForward {
            cell: cell("S-CONS", 1, ProductClass::Sawlog),
            period: p,
            opening: q_units(100),
            growth: q_units(10),
            mortality: q_units(0),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(100),
        }])
        .unwrap_err();
        assert_eq!(e711.code(), REF_711);
        assert_ne!(e711.code(), REF_101);
        assert!(!e711.where_().as_str().contains("101"));
        assert!(!e711.to_string().contains("FFOREST-REF-101"));
    }

    #[test]
    fn quantize_half_even_scale6_logged() {
        let rounding = default_rollforward_rounding();
        let x = 12.345_678_5_f64;
        let (q, rec) =
            quantize_rollforward_term(WitnessScalar(x), UNIT_ROLLFORWARD_VOLUME, Some(&rounding))
                .unwrap();
        assert_eq!(q.scale, 6);
        assert_eq!(q.unit, UNIT_ROLLFORWARD_VOLUME);
        assert_eq!(rec.site.as_str(), ROLLFORWARD_SITE_ID);
        assert_eq!(rec.rule, RoundingRule::HalfEven);
        assert_eq!(rec.scale, 6);
        assert_eq!(rec.input, RoundingInput::F64Bits(x.to_bits()));
        assert_eq!(rec.output, q);

        // Missing Rounding refuses FFOREST-REF-121 (exit 3).
        let e121 = quantize_rollforward_term(WitnessScalar(1.0), UNIT_ROLLFORWARD_VOLUME, None)
            .unwrap_err();
        assert_eq!(e121.code(), REF_121);
        assert_eq!(e121.exit().0, 3);

        // NaN refuses FFOREST-REF-218 (exit 8).
        let e218 = quantize_rollforward_term(
            WitnessScalar(f64::NAN),
            UNIT_ROLLFORWARD_VOLUME,
            Some(&rounding),
        )
        .unwrap_err();
        assert_eq!(e218.code(), REF_218);
        assert_eq!(e218.exit().0, 8);
    }

    #[test]
    fn model_flows_close_by_largest_remainder() {
        // 1) Direct largest-remainder check: 249-unit gap at scale 6 across (600, 400) ->
        // 249 * 0.6 = 149.4, 249 * 0.4 = 99.6 => leftover 1 unit goes to mortality (rem 0.6 > 0.4).
        let (acc, mort) =
            close_model_flows_largest_remainder(600_000_000, 400_000_000, 200_000_249).unwrap();
        assert_eq!(acc, 600_000_149);
        assert_eq!(mort, 399_999_900);
        assert_eq!(acc - mort, 200_000_249);

        // Exact 50/50 tie on 249 units: tie goes to growth (field 0 before mortality field 1).
        let (acc_t, mort_t) =
            close_model_flows_largest_remainder(500_000_000, 500_000_000, 249).unwrap();
        assert_eq!(acc_t, 500_000_125);
        assert_eq!(mort_t, 499_999_876);
        assert_eq!(acc_t - mort_t, 249);

        // 2) Full roll_forward path: witness 249e-6 off on 500 -> relative 4.98e-7 <= 1e-6 (passes 701),
        // closes exactly while leaving booked harvest untouched.
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-LR", 3, ProductClass::Sawlog);
        let cw = CellWitness {
            cell: c.clone(),
            period: p,
            w: [500.0, 60.0, 40.0, 25.0, 0.0, 0.0, 495.0 + 0.000_249],
        };
        let hb = HarvestBooking {
            cell: c,
            at: ts(2026, 5, 1),
            quantity: q_units(25),
            source: digest("lr-harvest"),
            supersedes: None,
        };
        conservation_check(std::slice::from_ref(&cw)).unwrap();
        let (rows, _) = roll_forward(&[], &[cw], acres_q(1, 0), &[hb], &[], &[]).unwrap();
        assert_eq!(rows[0].harvest, q_units(25), "harvest booking untouched");
        assert_eq!(rows[0].growth.mantissa, 60_000_149);
        assert_eq!(rows[0].mortality.mantissa, 39_999_900);
        verify_commit(&rows).unwrap();
    }

    #[test]
    fn extensive_cells_from_acres() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-405", 4, ProductClass::Sawlog);
        // 100 ft³/ac * 40.5 ac = 4,050 ft³ extensive.
        let cw = CellWitness {
            cell: c,
            period: p,
            w: [100.0, 10.0, 2.0, 0.0, 0.0, 0.0, 108.0],
        };
        let (rows, _) = roll_forward(&[], &[cw], acres_q(405, 1), &[], &[], &[]).unwrap();
        assert_eq!(rows[0].opening, q_units(4_050));
        assert_eq!(rows[0].closing, q_units(4_374));
        verify_commit(&rows).unwrap();

        // Area-weighted per-acre view: 10 ac @ 100 ft³/ac (1000) + 30 ac @ 200 ft³/ac (6000)
        // = 7000 / 40 = 175 ft³/ac, Additivity::Intensive { weight: WeightKind::Area }.
        let r1 = RollForward {
            cell: cell("S-A", 4, ProductClass::Sawlog),
            period: p,
            opening: q_units(1000),
            growth: q_units(0),
            mortality: q_units(0),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(1000),
        };
        let r2 = RollForward {
            cell: cell("S-B", 4, ProductClass::Sawlog),
            period: p,
            opening: q_units(6000),
            growth: q_units(0),
            mortality: q_units(0),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(6000),
        };
        let view =
            per_acre_area_weighted(&[(&r1, acres_q(10, 0)), (&r2, acres_q(30, 0))]).unwrap();
        assert_eq!(
            view.additivity,
            Additivity::Intensive {
                weight: WeightKind::Area
            }
        );
        assert_eq!(view.per_acre_exact, WideFrac::integer(175));
    }

    #[test]
    fn age_class_from_cohort_year() {
        let meta = sample_meta("S-AGE", ts(2026, 1, 1));
        // Earliest live Planted is 2011 -> age 15 -> class 3; earlier Ingrowth (1990) is ignored.
        let rec = |origin, cohort_year, tpa| CohortRecord {
            origin,
            cohort_year,
            tpa_ac: crate::inventory::obs::TpaAc(tpa),
        };
        let cls = stand_age_class(
            &meta,
            &[
                rec(TreeOrigin::Ingrowth, 1990, 50.0),
                rec(TreeOrigin::Planted, 2011, 300.0),
                rec(TreeOrigin::Natural, 2018, 40.0),
            ],
        );
        assert_eq!(cls, 3);

        // Age 1,300 y caps at 255.
        let meta_old = sample_meta("S-OLD", ts(3200, 1, 1));
        assert_eq!(
            stand_age_class(&meta_old, &[rec(TreeOrigin::Natural, 1900, 10.0)]),
            255
        );

        // Ingrowth-only list books in age class 0 (`BD-164` reading).
        assert_eq!(
            stand_age_class(&meta, &[rec(TreeOrigin::Ingrowth, 2000, 100.0)]),
            0
        );
    }

    #[test]
    fn age_class_transition_booked() {
        let p1 = Period::new(ts(2025, 1, 1), 1).unwrap();
        let p2 = Period::new(ts(2026, 1, 1), 1).unwrap();
        let old_cell = cell("S-MOVE", 2, ProductClass::Sawlog);
        let new_cell = cell("S-MOVE", 3, ProductClass::Sawlog);

        let prior = vec![RollForward {
            cell: old_cell.clone(),
            period: p1,
            opening: q_units(500),
            growth: q_units(50),
            mortality: q_units(10),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(540),
        }];
        let cw = CellWitness {
            cell: new_cell.clone(),
            period: p2,
            w: [540.0, 60.0, 15.0, 0.0, 0.0, 0.0, 585.0],
        };
        let (rows, _) = roll_forward(&prior, &[cw], acres_q(1, 0), &[], &[], &[]).unwrap();
        assert_eq!(rows.len(), 2);
        // Old cell: opening 540, reclass_out 540, closing 0, all other flows 0.
        assert_eq!(rows[0].cell, old_cell);
        assert_eq!(rows[0].opening, q_units(540));
        assert_eq!(rows[0].reclass_out, q_units(540));
        assert_eq!(rows[0].closing, q_units(0));
        assert_eq!(rows[0].growth, q_units(0));
        // New cell: opening 0, reclass_in 540, growth 60, mortality 15, closing 585.
        assert_eq!(rows[1].cell, new_cell);
        assert_eq!(rows[1].opening, q_units(0));
        assert_eq!(rows[1].reclass_in, q_units(540));
        assert_eq!(rows[1].growth, q_units(60));
        assert_eq!(rows[1].mortality, q_units(15));
        assert_eq!(rows[1].closing, q_units(585));
        // Move nets to zero per stand x product and both rows pass verify_commit.
        assert_eq!(rows[0].reclass_out, rows[1].reclass_in);
        verify_commit(&rows).unwrap();
    }

    #[test]
    fn reclass_in_out_carried() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let pulp = RollForward {
            cell: cell("S-RC", 3, ProductClass::Pulpwood),
            period: p,
            opening: q_units(200),
            growth: q_units(20),
            mortality: q_units(0),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(40),
            closing: q_units(180),
        };
        let cns = RollForward {
            cell: cell("S-RC", 3, ProductClass::ChipNSaw),
            period: p,
            opening: q_units(100),
            growth: q_units(10),
            mortality: q_units(0),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(40),
            reclass_out: q_units(0),
            closing: q_units(150),
        };
        verify_commit(&[pulp.clone(), cns.clone()]).unwrap();

        // Removing reclass_out returns 711.
        let mut drop_out = pulp.clone();
        drop_out.reclass_out = q_units(0);
        assert_eq!(verify_commit(&[drop_out, cns.clone()]).unwrap_err().code(), REF_711);

        // Removing reclass_in returns 711.
        let mut drop_in = cns;
        drop_in.reclass_in = q_units(0);
        assert_eq!(verify_commit(&[pulp, drop_in]).unwrap_err().code(), REF_711);
    }

    #[test]
    fn harvest_is_realized_cut_only() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-HARV", 4, ProductClass::Sawlog);
        // No realized cut occurred -> harvest must be 0 even if another booking lies outside period.
        let cw_no_cut = CellWitness {
            cell: c.clone(),
            period: p,
            w: [1000.0, 50.0, 10.0, 0.0, 0.0, 0.0, 1040.0],
        };
        let out_of_period = HarvestBooking {
            cell: c.clone(),
            at: ts(2027, 1, 1), // exactly at half-open end -> excluded!
            quantity: q_units(200),
            source: digest("h-next-year"),
            supersedes: None,
        };
        let (rows0, _) =
            roll_forward(&[], &[cw_no_cut], acres_q(1, 0), &[out_of_period], &[], &[]).unwrap();
        assert_eq!(rows0[0].harvest, q_units(0));
        verify_commit(&rows0).unwrap();

        // Superseding booking replaces original.
        let cw_cut = CellWitness {
            cell: c.clone(),
            period: p,
            w: [1000.0, 50.0, 10.0, 180.0, 0.0, 0.0, 860.0],
        };
        let s1 = digest("h-orig");
        let s2 = digest("h-rev");
        let h1 = HarvestBooking {
            cell: c.clone(),
            at: ts(2026, 4, 1),
            quantity: q_units(200),
            source: s1,
            supersedes: None,
        };
        let h2 = HarvestBooking {
            cell: c,
            at: ts(2026, 4, 15),
            quantity: q_units(180),
            source: s2,
            supersedes: Some(s1),
        };
        let (rows1, _) = roll_forward(&[], &[cw_cut], acres_q(1, 0), &[h1, h2], &[], &[]).unwrap();
        assert_eq!(rows1[0].harvest, q_units(180));
        verify_commit(&rows1).unwrap();
    }

    #[test]
    fn duplicate_booking_refuses_711() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-DUP", 4, ProductClass::Sawlog);
        let cw = CellWitness {
            cell: c.clone(),
            period: p,
            w: [1000.0, 80.0, 20.0, 250.0, 0.0, 0.0, 810.0],
        };
        let hb = HarvestBooking {
            cell: c,
            at: ts(2026, 6, 1),
            quantity: q_units(250),
            source: digest("h-dup"),
            supersedes: None,
        };
        let (rows, _) =
            roll_forward(&[], &[cw], acres_q(1, 0), &[hb.clone(), hb], &[], &[]).unwrap();
        assert_eq!(rows[0].harvest, q_units(500), "bookings must never deduplicate");
        let err = verify_commit(&rows).unwrap_err();
        assert_eq!(err.code(), REF_711);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn remeasure_from_cut_change() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-RM", 5, ProductClass::Sawlog);
        let cw = CellWitness {
            cell: c.clone(),
            period: p,
            w: [1000.0, 100.0, 20.0, 0.0, 0.0, 0.0, 1080.0],
        };
        let rm = RemeasureInput {
            cell: c,
            at: ts(2026, 9, 1),
            prior_cut: EvidenceCutId(digest("cut-old")),
            new_cut: EvidenceCutId(digest("cut-new")),
            prior_closing: q_units(1080),
            new_closing: q_units(1065),
        };
        let (rows, _) = roll_forward(&[], &[cw], acres_q(1, 0), &[], &[rm], &[]).unwrap();
        assert_eq!(rows[0].remeasure, q_units(-15));
        assert_eq!(rows[0].closing, q_units(1065));
        verify_commit(&rows).unwrap();

        // +15 in place of -15 breaks identity -> 711.
        let mut wrong = rows[0].clone();
        wrong.remeasure = q_units(15);
        assert_eq!(verify_commit(&[wrong]).unwrap_err().code(), REF_711);
    }

    #[test]
    fn area_change_not_reclass() {
        let p1 = Period::new(ts(2025, 1, 1), 1).unwrap();
        let p2 = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-AREA", 4, ProductClass::Sawlog);
        let old_rows = vec![RollForward {
            cell: c.clone(),
            period: p1,
            opening: q_units(4000),
            growth: q_units(200),
            mortality: q_units(50),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(4150),
        }];
        let amended = close_and_reopen_landbase_amendment(
            LandbaseId(digest("lb-v1")),
            LandbaseId(digest("lb-v2")),
            &old_rows,
            &[(c, q_units(4800))],
            p2,
        )
        .unwrap();
        assert_eq!(amended.closed_under_old[0].closing, q_units(4150));
        assert_eq!(amended.opened_under_new[0].opening, q_units(4800));
        assert_eq!(amended.opened_under_new[0].reclass_in, q_units(0));
        assert_eq!(amended.opened_under_new[0].reclass_out, q_units(0));
    }

    #[test]
    fn per_draw_rows() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-DRAW", 3, ProductClass::Sawlog);
        let mut per_draw = Vec::with_capacity(64);
        for r in 0..64u32 {
            let g = 50 + i128::from(r);
            per_draw.push((
                RealizationIdx(r),
                RollForward {
                    cell: c.clone(),
                    period: p,
                    opening: q_units(1000),
                    growth: q_units(g),
                    mortality: q_units(10),
                    harvest: q_units(0),
                    remeasure: q_units(0),
                    reclass_in: q_units(0),
                    reclass_out: q_units(0),
                    closing: q_units(990 + g),
                },
            ));
        }
        verify_per_draw_commit(&per_draw).unwrap();
        let summaries = summarize_across_draws(&per_draw).unwrap();
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].draw_count, 64);
        // Mean closing = 990 + mean(50..=113) = 990 + 81.5 = 1071.5 = 2143/2.
        let mut work = WorkBudget::default();
        let expected = WideFrac::new(WideInt::from_i128(2143), WideInt::from_u128(2), &mut work)
            .unwrap();
        assert_eq!(summaries[0].mean_closing_exact, expected);
    }

    #[test]
    fn negative_flow_refused() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let row = RollForward {
            cell: cell("S-NEG", 2, ProductClass::Sawlog),
            period: p,
            opening: q_units(100),
            growth: q_units(10),
            mortality: q_units(-5),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(115),
        };
        let err = verify_commit(&[row]).unwrap_err();
        assert_eq!(err.code(), REF_711);
        assert_eq!(err.exit().0, 3);
        assert!(
            err.where_().as_str().contains("mortality"),
            "locator={}",
            err.where_().as_str()
        );
    }

    #[test]
    fn opening_discontinuity_refuses_711_without_corrupting_growth() {
        let p1 = Period::new(ts(2025, 1, 1), 1).unwrap();
        let p2 = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-GAP", 4, ProductClass::Sawlog);
        let prior = vec![RollForward {
            cell: c.clone(),
            period: p1,
            opening: q_units(450),
            growth: q_units(60),
            mortality: q_units(10),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(500),
        }];
        // Witness claims opening 600 (+100 unexplained jump from prior.closing 500).
        let cw = CellWitness {
            cell: c,
            period: p2,
            w: [600.0, 50.0, 10.0, 0.0, 0.0, 0.0, 640.0],
        };
        let (rows, _) = roll_forward(&prior, &[cw], acres_q(1, 0), &[], &[], &[]).unwrap();
        // Model flows must remain true to the witness (50, 10), never absorbing the +100 gap!
        assert_eq!(rows[0].opening, q_units(500));
        assert_eq!(rows[0].growth, q_units(50));
        assert_eq!(rows[0].mortality, q_units(10));
        assert_eq!(rows[0].closing, q_units(640));
        let err = verify_commit(&rows).unwrap_err();
        assert_eq!(err.code(), REF_711);
        assert_eq!(err.exit().0, 3);
        let residuals = inspect_commit_residuals(&rows);
        assert_eq!(residuals.len(), 1);
        assert_eq!(residuals[0].residual_mantissa, 100 * ROLLFORWARD_SCALE_FACTOR);
    }

    #[test]
    fn acres_unit_mismatch_refused_711() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-UNIT", 3, ProductClass::Sawlog);
        let cw = CellWitness {
            cell: c.clone(),
            period: p,
            w: [100.0, 10.0, 2.0, 0.0, 0.0, 0.0, 108.0],
        };
        let bad_acres = ExactQty::new(10, 0, UNIT_ROLLFORWARD_VOLUME);
        let err = roll_forward(&[], &[cw], bad_acres, &[], &[], &[]).unwrap_err();
        assert_eq!(err.code(), REF_711);
        assert_eq!(err.exit().0, 3);

        let row = RollForward {
            cell: c,
            period: p,
            opening: q_units(100),
            growth: q_units(10),
            mortality: q_units(2),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(108),
        };
        let pa_err = per_acre_area_weighted(&[(&row, bad_acres)]).unwrap_err();
        assert_eq!(pa_err.code(), REF_711);
    }

    #[test]
    fn per_acre_mixed_exact_scales() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let r1 = RollForward {
            cell: cell("S-M1", 3, ProductClass::Sawlog),
            period: p,
            opening: q_units(1000),
            growth: q_units(0),
            mortality: q_units(0),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(1000),
        };
        let r2 = RollForward {
            cell: cell("S-M2", 3, ProductClass::Sawlog),
            period: p,
            opening: q_units(3050),
            growth: q_units(0),
            mortality: q_units(0),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(0),
            closing: q_units(3050),
        };
        // 10 acres (scale 0) + 30.5 acres (scale 1) = 40.5 acres; total vol = 4050 -> 100 ft³/ac.
        let view =
            per_acre_area_weighted(&[(&r1, acres_q(10, 0)), (&r2, acres_q(305, 1))]).unwrap();
        assert_eq!(view.per_acre_exact, WideFrac::integer(100));
    }

    #[test]
    fn harvest_supersedes_graph_validation() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-SUPG", 4, ProductClass::Sawlog);
        let cw = CellWitness {
            cell: c.clone(),
            period: p,
            w: [1000.0, 80.0, 20.0, 200.0, 0.0, 0.0, 860.0],
        };
        let s1 = digest("supg-1");
        let s2 = digest("supg-2");
        let s3 = digest("supg-3");

        // Negative harvest booking -> 711.
        let neg = HarvestBooking {
            cell: c.clone(),
            at: ts(2026, 6, 1),
            quantity: q_units(-10),
            source: s1,
            supersedes: None,
        };
        assert_eq!(
            roll_forward(&[], std::slice::from_ref(&cw), acres_q(1, 0), &[neg], &[], &[])
                .unwrap_err()
                .code(),
            REF_711
        );

        // Missing predecessor -> 711.
        let dangling = HarvestBooking {
            cell: c.clone(),
            at: ts(2026, 6, 1),
            quantity: q_units(200),
            source: s2,
            supersedes: Some(s1),
        };
        assert_eq!(
            roll_forward(&[], std::slice::from_ref(&cw), acres_q(1, 0), &[dangling], &[], &[])
                .unwrap_err()
                .code(),
            REF_711
        );

        // Supersedes fork (s2 and s3 both supersede s1) -> 711.
        let h1 = HarvestBooking {
            cell: c.clone(),
            at: ts(2026, 5, 1),
            quantity: q_units(150),
            source: s1,
            supersedes: None,
        };
        let h2 = HarvestBooking {
            cell: c.clone(),
            at: ts(2026, 5, 10),
            quantity: q_units(200),
            source: s2,
            supersedes: Some(s1),
        };
        let h3 = HarvestBooking {
            cell: c.clone(),
            at: ts(2026, 5, 12),
            quantity: q_units(200),
            source: s3,
            supersedes: Some(s1),
        };
        assert_eq!(
            roll_forward(
                &[],
                std::slice::from_ref(&cw),
                acres_q(1, 0),
                &[h1, h2, h3],
                &[],
                &[]
            )
            .unwrap_err()
            .code(),
            REF_711
        );

        // 2-cycle (s1 -> s2 -> s1) -> 711.
        let cyc1 = HarvestBooking {
            cell: c.clone(),
            at: ts(2026, 5, 1),
            quantity: q_units(200),
            source: s1,
            supersedes: Some(s2),
        };
        let cyc2 = HarvestBooking {
            cell: c,
            at: ts(2026, 5, 2),
            quantity: q_units(200),
            source: s2,
            supersedes: Some(s1),
        };
        assert_eq!(
            roll_forward(&[], &[cw], acres_q(1, 0), &[cyc1, cyc2], &[], &[])
                .unwrap_err()
                .code(),
            REF_711
        );
    }

    #[test]
    fn damage_self_reclass_and_negative_refused_711() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c = cell("S-DMG", 4, ProductClass::Sawlog);
        let cw = CellWitness {
            cell: c.clone(),
            period: p,
            w: [1000.0, 50.0, 10.0, 0.0, 0.0, 0.0, 1040.0],
        };
        let self_rc = BookedFlow {
            cell: c.clone(),
            at: ts(2026, 7, 1),
            quantity: q_units(20),
            source: digest("dmg-self"),
            to: Some(ProductClass::Sawlog),
        };
        assert_eq!(
            roll_forward(&[], std::slice::from_ref(&cw), acres_q(1, 0), &[], &[], &[self_rc])
                .unwrap_err()
                .code(),
            REF_711
        );
        let neg_dmg = BookedFlow {
            cell: c,
            at: ts(2026, 7, 1),
            quantity: q_units(-5),
            source: digest("dmg-neg"),
            to: None,
        };
        assert_eq!(
            roll_forward(&[], &[cw], acres_q(1, 0), &[], &[], &[neg_dmg])
                .unwrap_err()
                .code(),
            REF_711
        );
    }

    #[test]
    fn unbalanced_stand_reclass_refuses_711() {
        let p = Period::new(ts(2026, 1, 1), 1).unwrap();
        // Both rows individually satisfy row identity, but stand invents +50 ft³ via reclass_in!
        let pulp = RollForward {
            cell: cell("S-CHEAT", 3, ProductClass::Pulpwood),
            period: p,
            opening: q_units(200),
            growth: q_units(20),
            mortality: q_units(0),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(0),
            reclass_out: q_units(40),
            closing: q_units(180),
        };
        let cns = RollForward {
            cell: cell("S-CHEAT", 3, ProductClass::ChipNSaw),
            period: p,
            opening: q_units(100),
            growth: q_units(10),
            mortality: q_units(0),
            harvest: q_units(0),
            remeasure: q_units(0),
            reclass_in: q_units(90),
            reclass_out: q_units(0),
            closing: q_units(200),
        };
        let err = verify_commit(&[pulp, cns]).unwrap_err();
        assert_eq!(err.code(), REF_711);
        assert_eq!(err.exit().0, 3);
        assert!(
            err.where_().as_str().contains("reclass_imbalance"),
            "locator={}",
            err.where_().as_str()
        );
    }

    #[test]
    fn multi_period_single_call_chaining() {
        let p1 = Period::new(ts(2025, 1, 1), 1).unwrap();
        let p2 = Period::new(ts(2026, 1, 1), 1).unwrap();
        let c1 = cell("S-MP", 2, ProductClass::Sawlog);
        let c2 = cell("S-MP", 3, ProductClass::Sawlog);
        // Pass p2 BEFORE p1 to prove chronological ordering & age-class move chaining in one call.
        let w2 = CellWitness {
            cell: c2,
            period: p2,
            w: [540.0, 60.0, 15.0, 0.0, 0.0, 0.0, 585.0],
        };
        let w1 = CellWitness {
            cell: c1,
            period: p1,
            w: [500.0, 50.0, 10.0, 0.0, 0.0, 0.0, 540.0],
        };
        let (rows, _) = roll_forward(&[], &[w2, w1], acres_q(1, 0), &[], &[], &[]).unwrap();
        assert_eq!(rows.len(), 3);
        verify_commit(&rows).unwrap();
    }

    #[test]
    fn uneven_aged_two_cohorts_no_false_class_move() {
        let p0 = Period::new(ts(2026, 1, 1), 1).unwrap();
        let p1 = Period::new(ts(2027, 1, 1), 1).unwrap();
        let young = cell("S-UA", 2, ProductClass::Sawlog);
        let mature = cell("S-UA", 5, ProductClass::Sawlog);

        let w0_young = CellWitness {
            cell: young.clone(),
            period: p0,
            w: [100.0, 20.0, 5.0, 0.0, 0.0, 0.0, 115.0],
        };
        let w0_mature = CellWitness {
            cell: mature.clone(),
            period: p0,
            w: [400.0, 30.0, 10.0, 0.0, 0.0, 0.0, 420.0],
        };
        let w1_young = CellWitness {
            cell: young,
            period: p1,
            w: [115.0, 25.0, 5.0, 0.0, 0.0, 0.0, 135.0],
        };
        let w1_mature = CellWitness {
            cell: mature,
            period: p1,
            w: [420.0, 35.0, 10.0, 0.0, 0.0, 0.0, 445.0],
        };

        let (rows, _) = roll_forward(
            &[],
            &[w0_young, w0_mature, w1_young, w1_mature],
            acres_q(1, 0),
            &[],
            &[],
            &[],
        )
        .unwrap();
        assert_eq!(rows.len(), 4);
        for row in &rows {
            assert_eq!(row.reclass_in.mantissa, 0, "no false class move in uneven-aged stand");
            assert_eq!(row.reclass_out.mantissa, 0, "no false class move in uneven-aged stand");
        }
        verify_commit(&rows).unwrap();
    }
}
