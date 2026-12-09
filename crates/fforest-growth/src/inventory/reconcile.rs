//! §14.4 / §14.7 reconciliation of cruise, scale-ticket, and conversion bias (`BD-176`,
//! `ADR-GROW-05`, `B3D-WP-05b-09`, `B3D-WP-05a-69`, `OPEN-GROW-15`).
//!
//! Pure `BitwisePortable` K1 kernel: zero I/O, zero clocks, zero WP-06 imports, zero `HashMap`
//! iteration, and exact rational (`WideFrac`) rank checking over the per-lot log-ratio bias model:
//!
//! - `ln(cruise_tons / ticket_tons) = β_c + β_conv + ε` (or `+ β_g` under [`BiasScope::CruiseConversionGrowth`])
//! - `ln(cruise_vol / stem_vol) = β_c + ε′`
//! - `ln(card_density / sample_density) = β_conv + ε″`
//!
//! Rank-deficient designs fail closed with `FFOREST-REF-704` (`NonIdentifiable`, exit 3), naming
//! the registered `FMT-MEAS-1` row (`registries/measurements.toml`) whose added sample restores
//! exact rank. Under the [`ConversionPolicy::RefusalOnlyDefault`] (`OPEN-GROW-15`), scale tickets
//! stay descriptive and never move `β_conv`'s estimate or variance.

use super::belief::{Evidence, EvidenceLog};
use super::contrast::{canon_f64, map_kernel_stop, ref_218};
use super::measurements::{MeasurementRow, Measurements, clean_segment, exact_qty_to_f64};

/// `BD-176` alias for the parsed `FMT-MEAS-1` registry (`inventory::measurements::Measurements`).
pub type MeasurementRegistry = Measurements;
use crate::state::Design;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, ScaleTicketRef, StandId, UnitId};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl};
use fforest_core::lift::det;
use fforest_core::money::wide::{WideFrac, WorkBudget};
use fforest_core::refusal::{REF_110, REF_704, Refusal};
use fforest_core::units::{ExactQty, Ratio};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

/// P-8 domain separation label for [`JointBias`] canonical digests (`FMT-BELIEF-1`).
pub const RECONCILE_DIGEST_DOMAIN: &str = "FMT-BELIEF-1/reconcile";

/// Default `WorkBudget` for exact rational (`WideFrac`) rank elimination.
pub const DEFAULT_RANK_WORK_LIMIT: u64 = 1_000_000;

/// Locator prefix used by `FFOREST-REF-704` when naming a separating `FMT-MEAS-1` row.
pub const NONIDENTIFIABLE_LOCATOR_PREFIX: &str = "growth.reconcile.non_identifiable.needs.";

fn ref_110(locator: &str) -> Refusal {
    Refusal::at(REF_110, locator).expect("registered REF_110")
}

fn ref_704(locator: &str) -> Refusal {
    Refusal::at(REF_704, locator).expect("registered REF_704")
}

/// Extract the sanitized separating `MeasurementRow.id` named by a `reconcile` `FFOREST-REF-704`
/// refusal locator, if present.
pub fn separating_measurement_from_refusal(refusal: &Refusal) -> Option<&str> {
    if refusal.code() != REF_704 {
        return None;
    }
    refusal
        .where_()
        .as_str()
        .strip_prefix(NONIDENTIFIABLE_LOCATOR_PREFIX)
        .filter(|s| !s.is_empty())
}

/// Positive finite physical quantity input (volume, mass, or density) for log-ratio construction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositiveValue(f64);

impl PositiveValue {
    #[allow(clippy::result_large_err)]
    fn from_f64_checked(value: f64) -> Result<Self, Refusal> {
        if !value.is_finite() || value <= 0.0 {
            return Err(ref_218("growth.reconcile.nonpositive_value"));
        }
        Ok(Self(value))
    }

    /// Construct a strictly positive finite measurement from an exact decimal [`ExactQty`],
    /// refusing `FFOREST-REF-218` otherwise.
    #[allow(clippy::result_large_err)]
    pub fn from_exact(qty: ExactQty) -> Result<Self, Refusal> {
        Self::from_f64_checked(exact_qty_to_f64(qty, "reconcile_positive_value")?)
    }

    /// Construct a strictly positive finite measurement from an exact rational [`Ratio`],
    /// refusing `FFOREST-REF-218` otherwise.
    #[allow(clippy::result_large_err)]
    pub fn from_ratio(ratio: Ratio) -> Result<Self, Refusal> {
        Self::from_f64_checked(ratio.as_f64())
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

/// Strictly positive finite per-observation log-ratio residual standard deviation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResidualSd(f64);

impl ResidualSd {
    #[allow(clippy::result_large_err)]
    fn from_f64_checked(value: f64) -> Result<Self, Refusal> {
        if !value.is_finite() || value <= 0.0 {
            return Err(ref_218("growth.reconcile.nonpositive_sd"));
        }
        Ok(Self(value))
    }

    /// Construct a strictly positive finite standard deviation from an exact decimal [`ExactQty`],
    /// refusing `FFOREST-REF-218` otherwise.
    #[allow(clippy::result_large_err)]
    pub fn from_exact(qty: ExactQty) -> Result<Self, Refusal> {
        Self::from_f64_checked(exact_qty_to_f64(qty, "reconcile_residual_sd")?)
    }

    /// Construct a strictly positive finite standard deviation from an exact rational [`Ratio`],
    /// refusing `FFOREST-REF-218` otherwise.
    #[allow(clippy::result_large_err)]
    pub fn from_ratio(ratio: Ratio) -> Result<Self, Refusal> {
        Self::from_f64_checked(ratio.as_f64())
    }

    pub const fn get(self) -> f64 {
        self.0
    }

    /// Precision weight `1 / sd^2`, refusing `FFOREST-REF-218` on underflow/overflow.
    #[allow(clippy::result_large_err)]
    pub fn precision_weight(self) -> Result<f64, Refusal> {
        let var = self.0 * self.0;
        let w = 1.0 / var;
        if !var.is_finite() || var <= 0.0 || !w.is_finite() || w <= 0.0 {
            return Err(ref_218("growth.reconcile.nonfinite_weight"));
        }
        Ok(w)
    }
}

/// Finite log-ratio observation `y = ln(numerator / denominator)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogRatio(f64);

impl LogRatio {
    #[allow(clippy::result_large_err)]
    fn from_f64_checked(value: f64) -> Result<Self, Refusal> {
        if !value.is_finite() {
            return Err(ref_218("growth.reconcile.nonfinite_log_ratio"));
        }
        Ok(Self(canon_f64(value)))
    }

    /// Construct a finite log-ratio from an exact decimal [`ExactQty`], refusing `FFOREST-REF-218`
    /// on overflow/non-finite widening.
    #[allow(clippy::result_large_err)]
    pub fn from_exact(qty: ExactQty) -> Result<Self, Refusal> {
        Self::from_f64_checked(exact_qty_to_f64(qty, "reconcile_log_ratio")?)
    }

    /// Construct a finite log-ratio from an exact rational [`Ratio`].
    #[allow(clippy::result_large_err)]
    pub fn from_ratio(ratio: Ratio) -> Result<Self, Refusal> {
        Self::from_f64_checked(ratio.as_f64())
    }

    /// Deterministically compute `ln(numerator / denominator)` via `lift::det::ln`.
    #[allow(clippy::result_large_err)]
    pub fn from_positive_ratio(
        numerator: PositiveValue,
        denominator: PositiveValue,
    ) -> Result<Self, Refusal> {
        let ratio = numerator.get() / denominator.get();
        if !ratio.is_finite() || ratio <= 0.0 {
            return Err(ref_218("growth.reconcile.nonfinite_ratio"));
        }
        let logged = det::ln(ratio);
        Self::from_f64_checked(logged)
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

/// Valid `--chain` links for `fforest forest inventory reconcile` (`B3D-WP-05b-09`).
///
/// Strictly two values exist: `Cruise` and `Scale`. `mill` is an unknown link value here
/// (mill reconciliation lives in §24.3 / M3, and §17 hop reconciliation refuses 166).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChainLink {
    Cruise,
    Scale,
}

impl ChainLink {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cruise => "cruise",
            Self::Scale => "scale",
        }
    }

    /// Parse one link token (`"cruise"` or `"scale"`), refusing `FFOREST-REF-110` (exit 2)
    /// for `"mill"` or any other unknown token.
    #[allow(clippy::result_large_err)]
    pub fn parse(raw: &str) -> Result<Self, Refusal> {
        match raw {
            "cruise" => Ok(Self::Cruise),
            "scale" => Ok(Self::Scale),
            other => Err(ref_110(&format!(
                "growth.reconcile.unknown_chain_link.{}",
                clean_segment(other)
            ))),
        }
    }
}

impl fmt::Display for ChainLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ChainLink {
    type Err = Refusal;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// Parse a comma-separated `--chain` argument (e.g. `"cruise,scale"`), refusing `FFOREST-REF-110`
/// (exit 2) on empty input, blank segments, duplicates, or unknown links including `"mill"`.
#[allow(clippy::result_large_err)]
pub fn parse_chain(csv: &str) -> Result<Vec<ChainLink>, Refusal> {
    if csv.is_empty() {
        return Err(ref_110("growth.reconcile.empty_chain"));
    }
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in csv.split(',') {
        let link = ChainLink::parse(raw)?;
        if !seen.insert(link) {
            return Err(ref_110(&format!(
                "growth.reconcile.duplicate_chain_link.{}",
                link.as_str()
            )));
        }
        out.push(link);
    }
    Ok(out)
}

/// Caller-supplied per-lot stand list (`B3D-WP-05a-69`; zero WP-06 imports).
///
/// A lot spanning one stand (`stands.len() == 1`) may also file its ticket as stand-level
/// `Evidence::ScaleTicket`. A mixed lot (`stands.len() > 1`) is never stand evidence and enters
/// only per-lot reconciliation over its listed stands.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LotStands {
    pub unit: UnitId,
    pub lot_key: String,
    pub stands: Vec<StandId>,
}

impl LotStands {
    /// True iff this lot traces cleanly to a single stand.
    pub fn is_single_stand(&self) -> bool {
        self.stands.len() == 1
    }

    /// True iff this lot mixes multiple stands and therefore must never appear as stand evidence.
    pub fn is_mixed_stand(&self) -> bool {
        self.stands.len() > 1
    }
}

/// Dimensional scope of the §14.4 linear-Gaussian log-ratio bias vector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum BiasScope {
    /// 2-parameter model: `θ = (β_c, β_conv)`.
    #[default]
    CruiseAndConversion,
    /// 3-parameter model: `θ = (β_c, β_conv, β_g)` (adds pre-harvest growth bias `β_g` for
    /// `GATE-GROW-RECON-01` probes 2 and 3).
    CruiseConversionGrowth,
}

impl BiasScope {
    pub const fn dim(self) -> usize {
        match self {
            Self::CruiseAndConversion => 2,
            Self::CruiseConversionGrowth => 3,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CruiseAndConversion => "CruiseAndConversion",
            Self::CruiseConversionGrowth => "CruiseConversionGrowth",
        }
    }
}

/// Which §14.4 log-ratio observation equation a per-lot measurement realizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BiasEquation {
    /// `ln(cruise_tons / ticket_tons) = β_c + β_conv (+ β_g in 3D) + ε`.
    CruiseToTicket,
    /// `ln(harvest_recruise_tons / ticket_tons) = β_c + β_conv + ε` (`β_g` eliminated by re-cruise).
    HarvestRecruiseToTicket,
    /// `ln(initial_cruise_vol / harvest_recruise_vol) = β_g + ε_g` (3D only).
    CruiseToRecruise,
    /// `ln(cruise_vol / stem_vol) = β_c + ε′` (harvester stems or harvest check-cruise).
    CruiseToStem,
    /// `ln(card_density / sample_density) = β_conv + ε″` (stem-volume / moisture-basis sample).
    CardToSampleDensity,
}

impl BiasEquation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CruiseToTicket => "CruiseToTicket",
            Self::HarvestRecruiseToTicket => "HarvestRecruiseToTicket",
            Self::CruiseToRecruise => "CruiseToRecruise",
            Self::CruiseToStem => "CruiseToStem",
            Self::CardToSampleDensity => "CardToSampleDensity",
        }
    }

    /// True iff this equation consumes scale-ticket measurements.
    pub const fn uses_scale_ticket(self) -> bool {
        matches!(self, Self::CruiseToTicket | Self::HarvestRecruiseToTicket)
    }

    /// True iff this equation consumes cruise measurements.
    pub const fn uses_cruise(self) -> bool {
        matches!(
            self,
            Self::CruiseToTicket
                | Self::HarvestRecruiseToTicket
                | Self::CruiseToRecruise
                | Self::CruiseToStem
        )
    }

    /// Exact rational design-matrix row under `scope`, refusing `FFOREST-REF-218` when a 3D-only
    /// equation (`CruiseToRecruise`) is paired with [`BiasScope::CruiseAndConversion`].
    #[allow(clippy::result_large_err)]
    pub fn exact_coefficients(self, scope: BiasScope) -> Result<Vec<Ratio>, Refusal> {
        let zero = Ratio::new(0, 1).expect("0/1");
        let one = Ratio::new(1, 1).expect("1/1");
        match (scope, self) {
            (BiasScope::CruiseAndConversion, Self::CruiseToTicket)
            | (BiasScope::CruiseAndConversion, Self::HarvestRecruiseToTicket) => Ok(vec![one, one]),
            (BiasScope::CruiseAndConversion, Self::CruiseToStem) => Ok(vec![one, zero]),
            (BiasScope::CruiseAndConversion, Self::CardToSampleDensity) => Ok(vec![zero, one]),
            (BiasScope::CruiseAndConversion, Self::CruiseToRecruise) => {
                Err(ref_218("growth.reconcile.growth_bias_equation_in_2d_scope"))
            }
            (BiasScope::CruiseConversionGrowth, Self::CruiseToTicket) => Ok(vec![one, one, one]),
            (BiasScope::CruiseConversionGrowth, Self::HarvestRecruiseToTicket) => {
                Ok(vec![one, one, zero])
            }
            (BiasScope::CruiseConversionGrowth, Self::CruiseToRecruise) => {
                Ok(vec![zero, zero, one])
            }
            (BiasScope::CruiseConversionGrowth, Self::CruiseToStem) => Ok(vec![one, zero, zero]),
            (BiasScope::CruiseConversionGrowth, Self::CardToSampleDensity) => {
                Ok(vec![zero, one, zero])
            }
        }
    }

    #[allow(clippy::result_large_err)]
    pub fn f64_coefficients(self, scope: BiasScope) -> Result<Vec<f64>, Refusal> {
        let exact = self.exact_coefficients(scope)?;
        Ok(exact.into_iter().map(|r| r.as_f64()).collect())
    }
}

/// Policy governing whether scale tickets may update conversion bias `β_conv` (`OPEN-GROW-15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum ConversionPolicy {
    /// `OPEN-GROW-15` M1 default: refusal half only. Design rank is checked strictly (failing
    /// closed with `FFOREST-REF-704` when rank-deficient), while scale-ticket equations never
    /// update `β_conv` (its estimate and variance remain bit-identical with and without tickets).
    #[default]
    RefusalOnlyDefault,
    /// Full joint linear-Gaussian update using all equations once `OPEN-GROW-15` resolves.
    JointResolved,
}

impl ConversionPolicy {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RefusalOnlyDefault => "RefusalOnlyDefault",
            Self::JointResolved => "JointResolved",
        }
    }
}

/// One per-lot log-ratio observation feeding [`reconcile`].
#[derive(Clone, Debug, PartialEq)]
pub struct LotObservation {
    pub lot_key: String,
    pub row_id: String,
    pub equation: BiasEquation,
    pub log_ratio: LogRatio,
    pub residual_sd: ResidualSd,
    /// Optional `ScaleTicketRef` bound to this lot observation (checked against stand `EvidenceLog`s
    /// for mixed lots per `B3D-WP-05a-69`).
    pub ticket: Option<ScaleTicketRef>,
}

impl LotObservation {
    /// Construct a `LotObservation` from positive numerator/denominator measurements via `det::ln`.
    #[allow(clippy::result_large_err)]
    pub fn from_measurements(
        lot_key: impl Into<String>,
        row_id: impl Into<String>,
        equation: BiasEquation,
        numerator: PositiveValue,
        denominator: PositiveValue,
        residual_sd: ResidualSd,
        ticket: Option<ScaleTicketRef>,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            lot_key: lot_key.into(),
            row_id: row_id.into(),
            equation,
            log_ratio: LogRatio::from_positive_ratio(numerator, denominator)?,
            residual_sd,
            ticket,
        })
    }

    /// Construct a `LotObservation` directly from a validated [`LogRatio`].
    pub fn from_log_ratio(
        lot_key: impl Into<String>,
        row_id: impl Into<String>,
        equation: BiasEquation,
        log_ratio: LogRatio,
        residual_sd: ResidualSd,
        ticket: Option<ScaleTicketRef>,
    ) -> Self {
        Self {
            lot_key: lot_key.into(),
            row_id: row_id.into(),
            equation,
            log_ratio,
            residual_sd,
            ticket,
        }
    }

    fn canonical_cmp(&self, other: &Self) -> Ordering {
        self.lot_key
            .as_bytes()
            .cmp(other.lot_key.as_bytes())
            .then_with(|| self.row_id.as_bytes().cmp(other.row_id.as_bytes()))
            .then_with(|| self.equation.cmp(&other.equation))
            .then_with(|| self.ticket.cmp(&other.ticket))
            .then_with(|| self.log_ratio.get().to_bits().cmp(&other.log_ratio.get().to_bits()))
            .then_with(|| {
                self.residual_sd
                    .get()
                    .to_bits()
                    .cmp(&other.residual_sd.get().to_bits())
            })
    }
}

/// One exact rational design row tagged with its `FMT-MEAS-1` row id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactDesignRow {
    pub row_id: String,
    pub coefficients: Vec<Ratio>,
}

/// Exact design-matrix specification inspected by [`nonidentifiable`].
#[derive(Clone, Debug)]
pub struct DesignSpec<'a> {
    pub cols: usize,
    pub present: Vec<ExactDesignRow>,
    /// Exact design row vector produced by each registered `FMT-MEAS-1` row id if sampled.
    pub candidate_rows: BTreeMap<String, Vec<Ratio>>,
    pub registry: &'a MeasurementRegistry,
}

/// Compute the exact mathematical rank of an exact rational matrix over `ℚ` using `WideFrac`
/// Gauss–Jordan elimination (zero floating-point tolerances or rounding drift).
#[allow(clippy::result_large_err)]
pub fn exact_rank(rows: &[Vec<Ratio>], cols: usize, work_limit: u64) -> Result<usize, Refusal> {
    if cols == 0 || rows.is_empty() {
        return Ok(0);
    }
    let mut work = WorkBudget::new(work_limit).map_err(|e| e.refusal())?;
    let mut matrix: Vec<Vec<WideFrac>> = Vec::with_capacity(rows.len());
    for row in rows {
        if row.len() != cols {
            return Err(ref_218("growth.reconcile.design_width_mismatch"));
        }
        matrix.push(row.iter().copied().map(WideFrac::from_ratio).collect());
    }

    let mut rank = 0usize;
    for col in 0..cols {
        if rank >= matrix.len() {
            break;
        }
        let Some(pivot_rel) = matrix[rank..].iter().position(|r| !r[col].is_zero()) else {
            continue;
        };
        let pivot_row = rank + pivot_rel;
        if pivot_row != rank {
            matrix.swap(rank, pivot_row);
        }
        let pivot = matrix[rank][col].clone();
        for cell in &mut matrix[rank][col..cols] {
            let scaled = cell.div(&pivot, &mut work).map_err(|e| e.refusal())?;
            *cell = scaled;
        }
        let (upper, lower) = matrix.split_at_mut(rank + 1);
        let pivot_slice = &upper[rank];
        for row in lower {
            if row[col].is_zero() {
                continue;
            }
            let factor = row[col].clone();
            row[col] = WideFrac::integer(0);
            for (cell, piv) in row[(col + 1)..cols]
                .iter_mut()
                .zip(&pivot_slice[(col + 1)..cols])
            {
                let prod = factor.mul(piv, &mut work).map_err(|e| e.refusal())?;
                let diff = cell.sub(&prod, &mut work).map_err(|e| e.refusal())?;
                *cell = diff;
            }
        }
        rank += 1;
    }
    Ok(rank)
}

/// Return `true` iff appending `candidate` to `existing` strictly increases exact rank over `ℚ`.
#[allow(clippy::result_large_err)]
pub fn row_increases_rank(
    existing: &[Vec<Ratio>],
    candidate: &[Ratio],
    cols: usize,
    work_limit: u64,
) -> Result<bool, Refusal> {
    if candidate.len() != cols {
        return Err(ref_218("growth.reconcile.candidate_width_mismatch"));
    }
    let base_rank = exact_rank(existing, cols, work_limit)?;
    if base_rank >= cols {
        return Ok(false);
    }
    let mut extended = Vec::with_capacity(existing.len() + 1);
    extended.extend_from_slice(existing);
    extended.push(candidate.to_vec());
    let next_rank = exact_rank(&extended, cols, work_limit)?;
    Ok(next_rank > base_rank)
}

/// Infer the default exact design-matrix row vector for a registered [`MeasurementRow`] under
/// `scope` when the caller has not provided an explicit override.
pub fn default_row_coefficients(scope: BiasScope, row: &MeasurementRow) -> Option<Vec<Ratio>> {
    let eq = match row.design {
        Design::Stems => BiasEquation::CruiseToStem,
        Design::Scale => {
            if row.id.contains("density")
                || row.id.contains("moisture")
                || row.id.contains("conversion")
            {
                BiasEquation::CardToSampleDensity
            } else {
                BiasEquation::CruiseToTicket
            }
        }
        Design::Cruise { .. } => {
            if row.id.contains("recruise") || row.id.contains("check") {
                match scope {
                    BiasScope::CruiseAndConversion => BiasEquation::CruiseToStem,
                    BiasScope::CruiseConversionGrowth => BiasEquation::CruiseToRecruise,
                }
            } else if row.id.contains("density") || row.id.contains("moisture") {
                BiasEquation::CardToSampleDensity
            } else {
                BiasEquation::CruiseToTicket
            }
        }
        Design::Lidar | Design::TreeMapPrior | Design::TreatmentRecord => {
            if row.id.contains("density") || row.id.contains("moisture") {
                BiasEquation::CardToSampleDensity
            } else {
                return None;
            }
        }
    };
    eq.exact_coefficients(scope).ok()
}

/// Build the canonical `row_id -> exact coefficients` map for a [`MeasurementRegistry`], merging
/// caller-provided overrides cleanly on top of [`default_row_coefficients`].
#[allow(clippy::result_large_err)]
pub fn build_candidate_rows(
    scope: BiasScope,
    registry: &MeasurementRegistry,
    overrides: &BTreeMap<String, BiasEquation>,
) -> Result<BTreeMap<String, Vec<Ratio>>, Refusal> {
    let mut map = BTreeMap::new();
    for row in registry.rows() {
        if let Some(eq) = overrides.get(&row.id) {
            map.insert(row.id.clone(), eq.exact_coefficients(scope)?);
        } else if let Some(coeffs) = default_row_coefficients(scope, row) {
            map.insert(row.id.clone(), coeffs);
        }
    }
    Ok(map)
}

/// Check exact identifiability over `ℚ`.
///
/// Returns `Ok(None)` when the design has full exact rank (`>= design.cols`). When rank-deficient,
/// returns `Ok(Some(row_id))` naming the registered `FMT-MEAS-1` row whose added sample strictly
/// increases exact rank, preferring:
/// 1. `row.separating_measurement` on observed rows (canonical ascending `row_id` order),
/// 2. `row.confounds_with` partners on observed rows (listed order),
/// 3. any remaining registered row in canonical ascending `id` order.
#[allow(clippy::result_large_err)]
pub fn nonidentifiable(
    design: &DesignSpec<'_>,
    work_limit: u64,
) -> Result<Option<String>, Refusal> {
    if design.cols == 0 {
        return Err(ref_218("growth.reconcile.zero_columns"));
    }
    let existing: Vec<Vec<Ratio>> = design
        .present
        .iter()
        .map(|r| r.coefficients.clone())
        .collect();
    if exact_rank(&existing, design.cols, work_limit)? >= design.cols {
        return Ok(None);
    }

    let observed_ids: BTreeSet<&str> = design.present.iter().map(|r| r.row_id.as_str()).collect();

    // Priority 1: declared `separating_measurement` on observed rows.
    for row_id in &observed_ids {
        let Some(row) = design.registry.get(row_id) else {
            continue;
        };
        if let Some(sep) = &row.separating_measurement
            && design.registry.get(sep).is_some()
            && let Some(cand) = design.candidate_rows.get(sep)
            && row_increases_rank(&existing, cand, design.cols, work_limit)?
        {
            return Ok(Some(sep.clone()));
        }
    }

    // Priority 2: `confounds_with` partner that adds an independent row.
    for row_id in &observed_ids {
        let Some(row) = design.registry.get(row_id) else {
            continue;
        };
        for partner in &row.confounds_with {
            if design.registry.get(partner).is_some()
                && let Some(cand) = design.candidate_rows.get(partner)
                && row_increases_rank(&existing, cand, design.cols, work_limit)?
            {
                return Ok(Some(partner.clone()));
            }
        }
    }

    // Priority 3: first registered row (canonical ascending id order) that restores rank.
    for row in design.registry.rows() {
        if let Some(cand) = design.candidate_rows.get(&row.id)
            && row_increases_rank(&existing, cand, design.cols, work_limit)?
        {
            return Ok(Some(row.id.clone()));
        }
    }

    Err(ref_704(
        "growth.reconcile.non_identifiable.no_registered_separator",
    ))
}

/// Linear-Gaussian prior over `θ` (`dim = 2` or `3`): either proper SPD Gaussian or improper flat
/// (`precision = 0`, `info = 0`, matching weighted least squares once full rank is reached).
#[derive(Clone, Debug, PartialEq)]
pub struct GaussianPrior {
    scope: BiasScope,
    /// `None` encodes an uninformative flat prior (`Λ_0 = 0`, `η_0 = 0`).
    mean: Option<Vec<f64>>,
    covariance: Option<Vec<Vec<f64>>>,
    precision: Vec<Vec<f64>>,
    info: Vec<f64>,
}

impl GaussianPrior {
    /// Improper flat prior (`Λ_0 = 0`, `η_0 = 0`) for exact WLS / rank-gated estimation.
    pub fn flat(scope: BiasScope) -> Self {
        let d = scope.dim();
        Self {
            scope,
            mean: None,
            covariance: None,
            precision: vec![vec![0.0; d]; d],
            info: vec![0.0; d],
        }
    }

    /// Proper zero-mean diagonal Gaussian prior with independent prior SDs per parameter.
    #[allow(clippy::result_large_err)]
    pub fn diagonal_zero(scope: BiasScope, sds: &[ResidualSd]) -> Result<Self, Refusal> {
        let d = scope.dim();
        if sds.len() != d {
            return Err(ref_218("growth.reconcile.prior_dim_mismatch"));
        }
        let mut cov = vec![vec![0.0; d]; d];
        for (i, sd) in sds.iter().enumerate() {
            let v = sd.get() * sd.get();
            if !v.is_finite() || v <= 0.0 {
                return Err(ref_218("growth.reconcile.prior_nonpositive_var"));
            }
            cov[i][i] = v;
        }
        Self::proper_f64(scope, vec![0.0; d], cov)
    }

    /// Proper Gaussian prior `N(mean, covariance)` over typed [`LogRatio`] means and exact
    /// rational [`Ratio`] covariance entries, verifying symmetry and strict positive definiteness.
    #[allow(clippy::result_large_err)]
    pub fn proper(
        scope: BiasScope,
        mean: &[LogRatio],
        covariance: &[Vec<Ratio>],
    ) -> Result<Self, Refusal> {
        let mean_f64: Vec<f64> = mean.iter().map(|m| m.get()).collect();
        let cov_f64: Vec<Vec<f64>> = covariance
            .iter()
            .map(|row| row.iter().map(|r| r.as_f64()).collect())
            .collect();
        Self::proper_f64(scope, mean_f64, cov_f64)
    }

    #[allow(clippy::result_large_err)]
    fn proper_f64(
        scope: BiasScope,
        mean: Vec<f64>,
        covariance: Vec<Vec<f64>>,
    ) -> Result<Self, Refusal> {
        let d = scope.dim();
        if mean.len() != d || covariance.len() != d || covariance.iter().any(|r| r.len() != d) {
            return Err(ref_218("growth.reconcile.prior_dim_mismatch"));
        }
        if mean.iter().any(|v| !v.is_finite()) {
            return Err(ref_218("growth.reconcile.prior_nonfinite_mean"));
        }
        for i in 0..d {
            for j in 0..d {
                let v = covariance[i][j];
                if !v.is_finite() {
                    return Err(ref_218("growth.reconcile.prior_nonfinite_cov"));
                }
                if (v - covariance[j][i]).abs() > 1e-12 * (1.0 + v.abs()) {
                    return Err(ref_218("growth.reconcile.prior_asymmetric_cov"));
                }
            }
        }
        let precision = invert_spd(&covariance)?;
        let mut info = Vec::with_capacity(d);
        for prec_row in &precision {
            let mut acc = 0.0;
            for (p_ij, m_j) in prec_row.iter().zip(&mean) {
                acc += p_ij * m_j;
            }
            if !acc.is_finite() {
                return Err(ref_218("growth.reconcile.prior_nonfinite_info"));
            }
            info.push(canon_f64(acc));
        }
        Ok(Self {
            scope,
            mean: Some(mean.into_iter().map(canon_f64).collect()),
            covariance: Some(
                covariance
                    .into_iter()
                    .map(|r| r.into_iter().map(canon_f64).collect())
                    .collect(),
            ),
            precision,
            info,
        })
    }

    pub const fn scope(&self) -> BiasScope {
        self.scope
    }

    pub const fn is_flat(&self) -> bool {
        self.mean.is_none()
    }

    pub fn mean(&self) -> Option<&[f64]> {
        self.mean.as_deref()
    }

    pub fn covariance(&self) -> Option<&[Vec<f64>]> {
        self.covariance.as_deref()
    }
}

/// One weighted scalar linear-Gaussian observation for [`staged_update`].
#[derive(Clone, Debug, PartialEq)]
pub struct WeightedEquation {
    pub equation: BiasEquation,
    pub log_ratio: LogRatio,
    pub residual_sd: ResidualSd,
}

impl WeightedEquation {
    pub const fn new(
        equation: BiasEquation,
        log_ratio: LogRatio,
        residual_sd: ResidualSd,
    ) -> Self {
        Self {
            equation,
            log_ratio,
            residual_sd,
        }
    }
}

/// Resolved moment-form Gaussian estimate `(mean, covariance)` over `θ`.
#[derive(Clone, Debug, PartialEq)]
pub struct MomentEstimate {
    pub scope: BiasScope,
    pub mean: Vec<f64>,
    pub covariance: Vec<Vec<f64>>,
}

impl MomentEstimate {
    /// Cruise volume log-bias estimate `β̂_c`.
    pub fn beta_c(&self) -> f64 {
        self.mean[0]
    }

    /// Conversion (moisture / SG) log-bias estimate `β̂_conv`.
    pub fn beta_conv(&self) -> f64 {
        self.mean[1]
    }

    /// Optional growth log-bias estimate `β̂_g` under [`BiasScope::CruiseConversionGrowth`].
    pub fn beta_g(&self) -> Option<f64> {
        (self.scope == BiasScope::CruiseConversionGrowth).then(|| self.mean[2])
    }

    /// Posterior variance of `β_c`.
    pub fn var_c(&self) -> f64 {
        self.covariance[0][0]
    }

    /// Posterior variance of `β_conv`.
    pub fn var_conv(&self) -> f64 {
        self.covariance[1][1]
    }

    /// Posterior covariance `Cov(β_c, β_conv)`.
    pub fn cov_c_conv(&self) -> f64 {
        self.covariance[0][1]
    }

    /// Posterior standard error of `β_c` via `lift::det::sqrt`.
    pub fn se_c(&self) -> f64 {
        canon_f64(det::sqrt(self.covariance[0][0]))
    }

    /// Posterior standard error of `β_conv` via `lift::det::sqrt`.
    pub fn se_conv(&self) -> f64 {
        canon_f64(det::sqrt(self.covariance[1][1]))
    }
}

/// Information-form Gaussian posterior produced by [`staged_update`].
#[derive(Clone, Debug, PartialEq)]
pub struct BiasPosterior {
    pub scope: BiasScope,
    pub policy: ConversionPolicy,
    pub precision: Vec<Vec<f64>>,
    pub info: Vec<f64>,
    pub observation_count: usize,
    pub applied_equation_count: usize,
    pub exact_observation_rank: usize,
}

impl BiasPosterior {
    /// Invert the precision matrix to obtain `(mean, covariance)` moments.
    ///
    /// Returns `Err(FFOREST-REF-218)` if the accumulated precision matrix is still singular
    /// (for instance, a flat prior updated with fewer than `scope.dim()` independent rows).
    #[allow(clippy::result_large_err)]
    pub fn to_moments(&self) -> Result<MomentEstimate, Refusal> {
        let d = self.scope.dim();
        let covariance = invert_spd(&self.precision)?;
        let mut mean = Vec::with_capacity(d);
        for cov_row in &covariance {
            let mut acc = 0.0;
            for (c_ij, eta_j) in cov_row.iter().zip(&self.info) {
                acc += c_ij * eta_j;
            }
            if !acc.is_finite() {
                return Err(ref_218("growth.reconcile.nonfinite_posterior_mean"));
            }
            mean.push(canon_f64(acc));
        }
        Ok(MomentEstimate {
            scope: self.scope,
            mean,
            covariance,
        })
    }
}

/// Sequential linear-Gaussian information-form updates over batches of [`WeightedEquation`]s
/// (`B3D-WP-05b-09`).
///
/// At full rank over the same observation set, [`staged_update`] matches [`reconcile`]'s joint
/// posterior (means and full covariance matrix) to `< 1e-14` relative error (well within the
/// `1e-9` `BD-176` requirement).
#[allow(clippy::result_large_err)]
pub fn staged_update(
    prior: &GaussianPrior,
    batches: &[&[WeightedEquation]],
    policy: ConversionPolicy,
) -> Result<BiasPosterior, Refusal> {
    let scope = prior.scope();
    let d = scope.dim();
    let mut precision = prior.precision.clone();
    let mut info = prior.info.clone();
    let mut obs_count = 0usize;
    let mut applied_count = 0usize;
    let mut exact_rows: Vec<Vec<Ratio>> = Vec::new();

    for batch in batches {
        for eq in *batch {
            let exact = eq.equation.exact_coefficients(scope)?;
            let a = eq.equation.f64_coefficients(scope)?;
            let w = eq.residual_sd.precision_weight()?;
            let y = eq.log_ratio.get();
            obs_count += 1;
            exact_rows.push(exact);

            // Under OPEN-GROW-15 default, scale-ticket equations do not move conversion or bias
            // posteriors; they remain descriptive and rank-checked.
            if policy == ConversionPolicy::RefusalOnlyDefault && eq.equation.uses_scale_ticket() {
                continue;
            }
            applied_count += 1;
            for ((info_i, prec_row), &a_i) in
                info.iter_mut().zip(precision.iter_mut()).zip(a.iter())
            {
                let wi_ai = w * a_i;
                *info_i = canon_f64(*info_i + wi_ai * y);
                for (p_ij, &a_j) in prec_row.iter_mut().zip(a.iter()) {
                    *p_ij = canon_f64(*p_ij + wi_ai * a_j);
                }
            }
        }
    }

    // Symmetrize precision explicitly against any asymmetric floating-point addition order.
    for i in 0..d {
        for j in (i + 1)..d {
            let avg = canon_f64(0.5 * (precision[i][j] + precision[j][i]));
            precision[i][j] = avg;
            precision[j][i] = avg;
        }
    }

    let exact_observation_rank = exact_rank(&exact_rows, d, DEFAULT_RANK_WORK_LIMIT)?;
    Ok(BiasPosterior {
        scope,
        policy,
        precision,
        info,
        observation_count: obs_count,
        applied_equation_count: applied_count,
        exact_observation_rank,
    })
}

/// Per-lot residual emitted by [`reconcile`].
#[derive(Clone, Debug, PartialEq)]
pub struct LotResidual {
    pub unit: UnitId,
    pub lot_key: String,
    pub stands: Vec<StandId>,
    /// True iff `stands.len() == 1` (`B3D-WP-05a-69`). False for mixed lots.
    pub stand_level_ticket_eligible: bool,
    pub row_id: String,
    pub equation: BiasEquation,
    pub observed: f64,
    pub predicted: f64,
    pub residual: f64,
}

impl LotResidual {
    fn canonical_value(&self) -> Value {
        obj([
            ("equation", Value::str(self.equation.as_str())),
            ("lot_key", Value::str(&self.lot_key)),
            ("observed", canon_f64(self.observed).to_value()),
            ("predicted", canon_f64(self.predicted).to_value()),
            ("residual", canon_f64(self.residual).to_value()),
            ("row_id", Value::str(&self.row_id)),
            (
                "stand_level_ticket_eligible",
                self.stand_level_ticket_eligible.to_value(),
            ),
            (
                "stands",
                Value::Array(self.stands.iter().map(Canonical::to_value).collect()),
            ),
            ("unit", self.unit.0.to_value()),
        ])
    }
}

/// Joint reconciliation output returned by [`reconcile`] at full exact design rank.
#[derive(Clone, Debug, PartialEq)]
pub struct JointBias {
    pub scope: BiasScope,
    pub policy: ConversionPolicy,
    pub units: Vec<UnitId>,
    pub chain: Vec<ChainLink>,
    pub exact_design_rank: usize,
    pub beta_c: f64,
    pub beta_conv: f64,
    pub beta_g: Option<f64>,
    pub covariance: Vec<Vec<f64>>,
    pub se_c: f64,
    pub se_conv: f64,
    pub residuals: Vec<LotResidual>,
    pub digest: Digest32,
}

impl JointBias {
    /// Posterior estimate vector `θ̂` matching [`MomentEstimate::mean`].
    pub fn mean_vec(&self) -> Vec<f64> {
        match self.beta_g {
            Some(bg) => vec![self.beta_c, self.beta_conv, bg],
            None => vec![self.beta_c, self.beta_conv],
        }
    }

    /// Posterior variance `Var(β_c)`.
    pub fn var_c(&self) -> f64 {
        self.covariance[0][0]
    }

    /// Posterior variance `Var(β_conv)`.
    pub fn var_conv(&self) -> f64 {
        self.covariance[1][1]
    }

    /// Posterior covariance `Cov(β_c, β_conv)`.
    pub fn cov_c_conv(&self) -> f64 {
        self.covariance[0][1]
    }

    /// Canonical P-8 JSON value covering all estimates, covariance entries, and sorted residuals.
    pub fn canonical_value(&self) -> Value {
        let cov_val = Value::Array(
            self.covariance
                .iter()
                .map(|row| Value::Array(row.iter().map(|&v| canon_f64(v).to_value()).collect()))
                .collect(),
        );
        obj([
            ("beta_c", canon_f64(self.beta_c).to_value()),
            ("beta_conv", canon_f64(self.beta_conv).to_value()),
            (
                "beta_g",
                match self.beta_g {
                    Some(v) => canon_f64(v).to_value(),
                    None => Value::Null,
                },
            ),
            (
                "chain",
                Value::Array(self.chain.iter().map(|c| Value::str(c.as_str())).collect()),
            ),
            ("covariance", cov_val),
            (
                "exact_design_rank",
                (self.exact_design_rank as u64).to_value(),
            ),
            ("policy", Value::str(self.policy.as_str())),
            (
                "residuals",
                Value::Array(self.residuals.iter().map(LotResidual::canonical_value).collect()),
            ),
            ("scope", Value::str(self.scope.as_str())),
            ("se_c", canon_f64(self.se_c).to_value()),
            ("se_conv", canon_f64(self.se_conv).to_value()),
            (
                "units",
                Value::Array(self.units.iter().map(|u| u.0.to_value()).collect()),
            ),
        ])
    }

    /// Encode canonical P-8 bytes for hashing/audit.
    #[allow(clippy::result_large_err)]
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.canonical_value())
            .map_err(|_| ref_218("growth.reconcile.canonical_encode"))
    }
}

/// Pure input bundle for [`reconcile`].
pub struct ReconcileRequest<'a> {
    pub units: &'a [UnitId],
    pub chain: &'a [ChainLink],
    pub lots: &'a [LotStands],
    pub observations: &'a [LotObservation],
    pub rows: &'a MeasurementRegistry,
    pub prior: &'a GaussianPrior,
    pub policy: ConversionPolicy,
    /// Optional explicit mapping from registered `MeasurementRow.id` to [`BiasEquation`] for
    /// custom/fixture rows whose id naming differs from [`default_row_coefficients`].
    pub row_equations: &'a BTreeMap<String, BiasEquation>,
    /// Optional stand-level `EvidenceLog`s checked to enforce `B3D-WP-05a-69`: a ticket belonging
    /// to a mixed lot (`stands.len() > 1`) must never be filed as stand evidence.
    pub stand_logs: &'a BTreeMap<StandId, EvidenceLog>,
}

/// Reconcile cruise, scale-ticket, and conversion log-ratio bias jointly at full exact design rank
/// (`BD-176`, §14.4 / §14.7, `OPEN-GROW-15`).
///
/// Refuses:
/// - `FFOREST-REF-110` (exit 2) for empty/duplicate `chain` or observations outside the requested `chain`;
/// - `FFOREST-REF-218` (exit 8) for non-`BitwisePortable` control, empty/duplicate `units` or `lots`,
///   invalid stand lists, unknown `lot_key` or unregistered `row_id`, mixed-lot tickets filed in a
///   stand `EvidenceLog` (`B3D-WP-05a-69`), or non-SPD prior/posterior;
/// - `FFOREST-REF-242` (exit 4) on cancellation or work-budget exhaustion;
/// - `FFOREST-REF-704` (exit 3) when exact design rank `< dim`, naming the registered separating
///   `FMT-MEAS-1` row in the locator (`growth.reconcile.non_identifiable.needs.<row_id>`).
#[allow(clippy::result_large_err)]
pub fn reconcile(ctl: &KernelCtl<'_>, req: &ReconcileRequest<'_>) -> Result<JointBias, Refusal> {
    if !DeterminismClass::BitwisePortable.satisfies(ctl.determinism) {
        return Err(ref_218("growth.reconcile.determinism_class"));
    }
    let mut meter = ctl.meter();
    meter.checkpoint().map_err(map_kernel_stop)?;
    meter.step_solver_iters(1).map_err(map_kernel_stop)?;

    // Validate units (non-empty, unique, canonical ascending order).
    if req.units.is_empty() {
        return Err(ref_218("growth.reconcile.empty_units"));
    }
    let mut unit_set = BTreeSet::new();
    for &u in req.units {
        if !unit_set.insert(u) {
            return Err(ref_218("growth.reconcile.duplicate_unit"));
        }
    }
    let canonical_units: Vec<UnitId> = unit_set.iter().copied().collect();

    // Validate chain (non-empty, unique, only Cruise/Scale by type).
    if req.chain.is_empty() {
        return Err(ref_110("growth.reconcile.empty_chain"));
    }
    let mut chain_set = BTreeSet::new();
    for &c in req.chain {
        if !chain_set.insert(c) {
            return Err(ref_110(&format!(
                "growth.reconcile.duplicate_chain_link.{}",
                c.as_str()
            )));
        }
    }
    let canonical_chain: Vec<ChainLink> = chain_set.iter().copied().collect();

    // Validate lots (non-empty, unique lot_key, non-empty unique stands, unit in units).
    if req.lots.is_empty() {
        return Err(ref_218("growth.reconcile.empty_lots"));
    }
    let mut lot_map: BTreeMap<&str, (UnitId, Vec<StandId>)> = BTreeMap::new();
    for lot in req.lots {
        meter.step_solver_iters(1).map_err(map_kernel_stop)?;
        if lot.lot_key.is_empty() {
            return Err(ref_218("growth.reconcile.empty_lot_key"));
        }
        if !unit_set.contains(&lot.unit) {
            return Err(ref_218(&format!(
                "growth.reconcile.lot_unit_outside_request.{}",
                clean_segment(&lot.lot_key)
            )));
        }
        if lot.stands.is_empty() {
            return Err(ref_218(&format!(
                "growth.reconcile.empty_lot_stands.{}",
                clean_segment(&lot.lot_key)
            )));
        }
        let mut stand_set = BTreeSet::new();
        for s in &lot.stands {
            if !stand_set.insert(s.clone()) {
                return Err(ref_218(&format!(
                    "growth.reconcile.duplicate_lot_stand.{}",
                    clean_segment(&lot.lot_key)
                )));
            }
        }
        let canon_stands: Vec<StandId> = stand_set.into_iter().collect();
        if lot_map
            .insert(lot.lot_key.as_str(), (lot.unit, canon_stands))
            .is_some()
        {
            return Err(ref_218(&format!(
                "growth.reconcile.duplicate_lot.{}",
                clean_segment(&lot.lot_key)
            )));
        }
    }

    // Collect every ScaleTicketRef filed in any stand EvidenceLog for mixed-lot checking
    // (B3D-WP-05a-69).
    let mut stand_filed_tickets: BTreeSet<&str> = BTreeSet::new();
    for log in req.stand_logs.values() {
        for entry in log.entries() {
            if let Evidence::ScaleTicket { ticket, .. } = &entry.event {
                stand_filed_tickets.insert(ticket.as_str());
            }
        }
    }

    let scope = req.prior.scope();
    let d = scope.dim();

    // Canonicalize observations and validate against lots, chain, registry, and B3D-WP-05a-69.
    let mut sorted_obs: Vec<&LotObservation> = req.observations.iter().collect();
    sorted_obs.sort_by(|a, b| a.canonical_cmp(b));

    let mut present_rows: Vec<ExactDesignRow> = Vec::with_capacity(sorted_obs.len());
    let mut weighted_eqs: Vec<WeightedEquation> = Vec::with_capacity(sorted_obs.len());

    for obs in &sorted_obs {
        meter.step_solver_iters(1).map_err(map_kernel_stop)?;
        let Some((_, lot_stands)) = lot_map.get(obs.lot_key.as_str()) else {
            return Err(ref_218(&format!(
                "growth.reconcile.unknown_lot.{}",
                clean_segment(&obs.lot_key)
            )));
        };
        if req.rows.get(&obs.row_id).is_none() {
            return Err(ref_218(&format!(
                "growth.reconcile.unknown_measurement_row.{}",
                clean_segment(&obs.row_id)
            )));
        }
        if obs.equation.uses_scale_ticket() && !chain_set.contains(&ChainLink::Scale) {
            return Err(ref_110("growth.reconcile.chain_missing_scale"));
        }
        if obs.equation.uses_cruise() && !chain_set.contains(&ChainLink::Cruise) {
            return Err(ref_110("growth.reconcile.chain_missing_cruise"));
        }
        if lot_stands.len() > 1
            && let Some(ticket) = &obs.ticket
            && stand_filed_tickets.contains(ticket.as_str())
        {
            return Err(ref_218(&format!(
                "growth.reconcile.mixed_lot_ticket_in_stand_log.{}",
                clean_segment(&obs.lot_key)
            )));
        }
        let coeffs = obs.equation.exact_coefficients(scope)?;
        present_rows.push(ExactDesignRow {
            row_id: obs.row_id.clone(),
            coefficients: coeffs,
        });
        weighted_eqs.push(WeightedEquation::new(
            obs.equation,
            obs.log_ratio,
            obs.residual_sd,
        ));
    }

    // Exact rational rank check over ℚ; refuse FFOREST-REF-704 naming the separating row on rank < d.
    let candidate_rows = build_candidate_rows(scope, req.rows, req.row_equations)?;
    let design_spec = DesignSpec {
        cols: d,
        present: present_rows,
        candidate_rows,
        registry: req.rows,
    };
    if let Some(sep_id) = nonidentifiable(&design_spec, DEFAULT_RANK_WORK_LIMIT)? {
        return Err(ref_704(&format!(
            "{NONIDENTIFIABLE_LOCATOR_PREFIX}{}",
            clean_segment(&sep_id)
        )));
    }

    // Full exact rank confirmed: run canonical information-form posterior update.
    let batch_slice: &[WeightedEquation] = &weighted_eqs;
    let posterior = staged_update(req.prior, &[batch_slice], req.policy)?;

    // Under OPEN-GROW-15 RefusalOnlyDefault with a flat prior, if excluding tickets left the
    // non-ticket precision matrix singular, fail closed with FFOREST-REF-704 naming a conversion row.
    let moments = match posterior.to_moments() {
        Ok(m) => m,
        Err(_)
            if req.policy == ConversionPolicy::RefusalOnlyDefault && req.prior.is_flat() =>
        {
            let non_ticket_present: Vec<ExactDesignRow> = sorted_obs
                .iter()
                .filter(|o| !o.equation.uses_scale_ticket())
                .map(|o| {
                    Ok(ExactDesignRow {
                        row_id: o.row_id.clone(),
                        coefficients: o.equation.exact_coefficients(scope)?,
                    })
                })
                .collect::<Result<_, Refusal>>()?;
            let non_ticket_spec = DesignSpec {
                cols: d,
                present: non_ticket_present,
                candidate_rows: design_spec.candidate_rows,
                registry: req.rows,
            };
            if let Some(sep_id) = nonidentifiable(&non_ticket_spec, DEFAULT_RANK_WORK_LIMIT)? {
                return Err(ref_704(&format!(
                    "{NONIDENTIFIABLE_LOCATOR_PREFIX}{}",
                    clean_segment(&sep_id)
                )));
            }
            return Err(ref_704(
                "growth.reconcile.non_identifiable.no_registered_separator",
            ));
        }
        Err(e) => return Err(e),
    };

    // Compute per-lot residuals in canonical sorted observation order.
    let mut residuals = Vec::with_capacity(sorted_obs.len());
    for obs in &sorted_obs {
        meter.step_solver_iters(1).map_err(map_kernel_stop)?;
        let (unit, stands) = lot_map
            .get(obs.lot_key.as_str())
            .expect("validated lot_key");
        let a = obs.equation.f64_coefficients(scope)?;
        let mut pred = 0.0;
        for (ai, mi) in a.iter().zip(moments.mean.iter()) {
            pred += ai * mi;
        }
        let observed = canon_f64(obs.log_ratio.get());
        let predicted = canon_f64(pred);
        let residual = canon_f64(observed - predicted);
        residuals.push(LotResidual {
            unit: *unit,
            lot_key: obs.lot_key.clone(),
            stands: stands.clone(),
            stand_level_ticket_eligible: stands.len() == 1,
            row_id: obs.row_id.clone(),
            equation: obs.equation,
            observed,
            predicted,
            residual,
        });
    }

    let mut out = JointBias {
        scope,
        policy: req.policy,
        units: canonical_units,
        chain: canonical_chain,
        exact_design_rank: posterior.exact_observation_rank,
        beta_c: moments.beta_c(),
        beta_conv: moments.beta_conv(),
        beta_g: moments.beta_g(),
        se_c: moments.se_c(),
        se_conv: moments.se_conv(),
        covariance: moments.covariance,
        residuals,
        digest: Digest32([0u8; 32]),
    };
    let bytes = out.to_p8_bytes()?;
    out.digest = Digest32::derive(RECONCILE_DIGEST_DOMAIN, &bytes);
    Ok(out)
}

/// Deterministic closed-form inversion of a symmetric positive-definite 2x2 or 3x3 matrix.
///
/// Checks Sylvester's leading principal minors (`m1 > 0`, `m2 > 0`, `m3 > 0`) and finiteness so
/// singular or indefinite matrices fail closed with `FFOREST-REF-218`.
#[allow(clippy::result_large_err)]
fn invert_spd(m: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, Refusal> {
    match m.len() {
        2 => {
            let a = m[0][0];
            let b = 0.5 * (m[0][1] + m[1][0]);
            let d = m[1][1];
            let det = a * d - b * b;
            if !(a.is_finite() && b.is_finite() && d.is_finite() && det.is_finite())
                || a <= 0.0
                || det <= 0.0
            {
                return Err(ref_218("growth.reconcile.singular_or_non_spd_2x2"));
            }
            let inv = [
                [canon_f64(d / det), canon_f64(-b / det)],
                [canon_f64(-b / det), canon_f64(a / det)],
            ];
            if inv.iter().flatten().any(|v| !v.is_finite())
                || inv[0][0] <= 0.0
                || inv[1][1] <= 0.0
            {
                return Err(ref_218("growth.reconcile.nonfinite_inverse_2x2"));
            }
            Ok(vec![inv[0].to_vec(), inv[1].to_vec()])
        }
        3 => {
            let a00 = m[0][0];
            let a01 = 0.5 * (m[0][1] + m[1][0]);
            let a02 = 0.5 * (m[0][2] + m[2][0]);
            let a11 = m[1][1];
            let a12 = 0.5 * (m[1][2] + m[2][1]);
            let a22 = m[2][2];

            // Sylvester leading principal minors: m1 = a00, m2 = a00*a11 - a01^2, m3 = det.
            let m2 = a00 * a11 - a01 * a01;
            let c00 = a11 * a22 - a12 * a12;
            let c01 = -(a01 * a22 - a12 * a02);
            let c02 = a01 * a12 - a11 * a02;
            let c11 = a00 * a22 - a02 * a02;
            let c12 = -(a00 * a12 - a01 * a02);
            let c22 = m2;
            let det = a00 * c00 + a01 * c01 + a02 * c02;

            if !(a00.is_finite() && m2.is_finite() && det.is_finite())
                || a00 <= 0.0
                || m2 <= 0.0
                || det <= 0.0
            {
                return Err(ref_218("growth.reconcile.singular_or_non_spd_3x3"));
            }
            let inv = [
                [
                    canon_f64(c00 / det),
                    canon_f64(c01 / det),
                    canon_f64(c02 / det),
                ],
                [
                    canon_f64(c01 / det),
                    canon_f64(c11 / det),
                    canon_f64(c12 / det),
                ],
                [
                    canon_f64(c02 / det),
                    canon_f64(c12 / det),
                    canon_f64(c22 / det),
                ],
            ];
            if inv.iter().flatten().any(|v| !v.is_finite())
                || inv[0][0] <= 0.0
                || inv[1][1] <= 0.0
                || inv[2][2] <= 0.0
            {
                return Err(ref_218("growth.reconcile.nonfinite_inverse_3x3"));
            }
            Ok(vec![inv[0].to_vec(), inv[1].to_vec(), inv[2].to_vec()])
        }
        _ => Err(ref_218("growth.reconcile.unsupported_matrix_dim")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::belief::{Evidence, EvidenceLog, UNIT_SHORT_TON};
    use crate::inventory::draws::{identity_key, standard_normal};
    use fforest_core::ids::{Digest32, RealizationIdx, SpecHash};
    use fforest_core::kernelctl::{
        CancelProbe, NeverCancel, WorkBudget as KernelWorkBudget,
    };
    use fforest_core::lift::det;
    use fforest_core::rand::{self, PhiloxKey};
    use fforest_core::time::ForestTime;
    use fforest_core::units::{BasisSet, BasisTag, MoistureBasis, ProductClass, QtyValue};
    use std::str::FromStr;
    use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

    const REAL_MEASUREMENTS_TOML: &[u8] = include_bytes!("../../../../registries/measurements.toml");

    const FIXTURE_MEASUREMENTS_TOML: &str = r#"
[[measurement]]
id = "cruise-plot"
design = "Cruise"
plot_ac = 0.05
points = 1
cost_mantissa = "0"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "0000000000000000000000000000000000000000000000000000000000000000"
lead_days = 0
confounds_with = ["scale-ticket"]
separating_measurement = "recruise-harvest"

[[measurement]]
id = "harvester-stems"
design = "Stems"
cost_mantissa = "0"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "0000000000000000000000000000000000000000000000000000000000000000"
lead_days = 0
confounds_with = []

[[measurement]]
id = "moisture-basis"
design = "Scale"
cost_mantissa = "0"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "0000000000000000000000000000000000000000000000000000000000000000"
lead_days = 0
confounds_with = []

[[measurement]]
id = "recruise-harvest"
design = "Cruise"
plot_ac = 0.05
points = 1
cost_mantissa = "0"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "0000000000000000000000000000000000000000000000000000000000000000"
lead_days = 0
confounds_with = ["scale-ticket"]
separating_measurement = "harvester-stems"

[[measurement]]
id = "scale-ticket"
design = "Scale"
cost_mantissa = "0"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "0000000000000000000000000000000000000000000000000000000000000000"
lead_days = 0
confounds_with = ["cruise-plot", "recruise-harvest"]
separating_measurement = "recruise-harvest"
"#;

    fn fixture_registry() -> MeasurementRegistry {
        MeasurementRegistry::parse("fixture.toml", FIXTURE_MEASUREMENTS_TOML.as_bytes())
            .expect("valid fixture measurements registry")
    }

    fn test_ctl(cancel: &dyn CancelProbe, solver_iters: u64) -> KernelCtl<'_> {
        let mut budget = KernelWorkBudget::ZERO;
        budget.solver_iters = solver_iters;
        KernelCtl {
            seed: rand::seed_root("bd176/test", 1).1,
            now: ForestTime::from_str("2027-01-01T00:00:00.000000Z").unwrap(),
            budget,
            determinism: DeterminismClass::BitwisePortable,
            cancel,
        }
    }

    fn test_key(member: &str) -> PhiloxKey {
        let spec = SpecHash(Digest32::derive("test/bd176", b"spec"));
        identity_key(spec, RealizationIdx(0), "bd176", member, "lot", 1).unwrap()
    }

    fn stand(s: &str) -> StandId {
        StandId::new(s).expect("valid stand id")
    }

    fn make_lots(n: usize) -> Vec<LotStands> {
        (0..n)
            .map(|i| LotStands {
                unit: UnitId(1),
                lot_key: format!("lot-{i:03}"),
                stands: vec![stand(&format!("S-{i:03}"))],
            })
            .collect()
    }

    fn rel_err(a: f64, b: f64) -> f64 {
        let scale = a.abs().max(b.abs()).max(1e-15);
        (a - b).abs() / scale
    }

    #[test]
    fn joint_bias_with_recruise() {
        // 40 harvested stands with σ = 0.0918 (GATE-GROW-RECON-01 probe 1) plus planted β_c and
        // β_conv: cruise + tickets (row 1) and re-cruise at harvest (row 2) recover both within 3 SE.
        let reg = fixture_registry();
        let lots = make_lots(40);
        let true_bc = det::ln(1.08); // +8% cruise bias
        let true_bconv = det::ln(0.95); // -5% conversion bias
        let sd = ResidualSd::from_f64_checked(0.0918).unwrap();
        let key_t = test_key("joint_bias_tickets");
        let key_r = test_key("joint_bias_recruise");

        let mut obs = Vec::with_capacity(80);
        for (i, lot) in lots.iter().enumerate() {
            let eps_t = sd.get() * standard_normal(&key_t, i as u64);
            let eps_r = sd.get() * standard_normal(&key_r, i as u64);
            // Row 1: ln(cruise_tons / tickets) = β_c + β_conv + ε
            obs.push(LotObservation::from_measurements(
                lot.lot_key.clone(),
                "scale-ticket",
                BiasEquation::CruiseToTicket,
                PositiveValue::from_f64_checked(100.0 * det::exp(true_bc + true_bconv + eps_t)).unwrap(),
                PositiveValue::from_f64_checked(100.0).unwrap(),
                sd,
                Some(ScaleTicketRef::new(format!("T-{i:03}")).unwrap()),
            ).unwrap());
            // Row 2: ln(cruise / harvest stem volume) = β_c + ε′
            obs.push(LotObservation::from_measurements(
                lot.lot_key.clone(),
                "recruise-harvest",
                BiasEquation::CruiseToStem,
                PositiveValue::from_f64_checked(100.0 * det::exp(true_bc + eps_r)).unwrap(),
                PositiveValue::from_f64_checked(100.0).unwrap(),
                sd,
                None,
            ).unwrap());
        }

        let prior = GaussianPrior::flat(BiasScope::CruiseAndConversion);
        let row_eqs = BTreeMap::new();
        let stand_logs = BTreeMap::new();
        let req = ReconcileRequest {
            units: &[UnitId(1)],
            chain: &[ChainLink::Cruise, ChainLink::Scale],
            lots: &lots,
            observations: &obs,
            rows: &reg,
            prior: &prior,
            policy: ConversionPolicy::JointResolved,
            row_equations: &row_eqs,
            stand_logs: &stand_logs,
        };
        let out = reconcile(&test_ctl(&NeverCancel, 100_000), &req).expect("full-rank reconcile");
        assert_eq!(out.exact_design_rank, 2);
        assert_eq!(out.residuals.len(), 80);
        assert!(
            (out.beta_c - true_bc).abs() <= 3.0 * out.se_c,
            "beta_c={} true={} se={}",
            out.beta_c,
            true_bc,
            out.se_c
        );
        assert!(
            (out.beta_conv - true_bconv).abs() <= 3.0 * out.se_conv,
            "beta_conv={} true={} se={}",
            out.beta_conv,
            true_bconv,
            out.se_conv
        );
        // Probe 1 recovery tolerance: planted +8% cruise bias within ±3% in log space.
        assert!((out.beta_c - true_bc).abs() <= 0.03);
    }

    #[test]
    fn nonidentifiable_names_measurement_tickets_only() {
        let reg = fixture_registry();
        let lots = make_lots(5);
        let sd = ResidualSd::from_f64_checked(0.0918).unwrap();
        let obs: Vec<LotObservation> = lots
            .iter()
            .map(|lot| {
                LotObservation::from_log_ratio(
                    lot.lot_key.clone(),
                    "scale-ticket",
                    BiasEquation::CruiseToTicket,
                    LogRatio::from_f64_checked(0.04).unwrap(),
                    sd,
                    None,
                )
            })
            .collect();
        let prior = GaussianPrior::flat(BiasScope::CruiseAndConversion);
        let row_eqs = BTreeMap::new();
        let stand_logs = BTreeMap::new();
        let req = ReconcileRequest {
            units: &[UnitId(1)],
            chain: &[ChainLink::Cruise, ChainLink::Scale],
            lots: &lots,
            observations: &obs,
            rows: &reg,
            prior: &prior,
            policy: ConversionPolicy::RefusalOnlyDefault,
            row_equations: &row_eqs,
            stand_logs: &stand_logs,
        };
        let err = reconcile(&test_ctl(&NeverCancel, 100_000), &req).unwrap_err();
        assert_eq!(err.code(), REF_704);
        assert_eq!(err.exit().0, 3);
        let named = separating_measurement_from_refusal(&err).expect("named separating row");
        assert_eq!(named, "recruise-harvest");
        assert!(reg.get(named).is_some());
    }

    #[test]
    fn nonidentifiable_names_measurement_growth_bias() {
        // 3D scope (β_c, β_conv, β_g): pre-harvest cruise-vs-tickets ([1,1,1]) + cruise-vs-stems
        // ([1,0,0]) has exact rank 2 < 3 -> refuses 704 naming the re-cruise row.
        let reg = fixture_registry();
        let lots = make_lots(4);
        let sd = ResidualSd::from_f64_checked(0.08).unwrap();
        let mut obs = Vec::new();
        for lot in &lots {
            obs.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "scale-ticket",
                BiasEquation::CruiseToTicket,
                LogRatio::from_f64_checked(0.11).unwrap(),
                sd,
                None,
            ));
            obs.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "harvester-stems",
                BiasEquation::CruiseToStem,
                LogRatio::from_f64_checked(0.05).unwrap(),
                sd,
                None,
            ));
        }
        let prior = GaussianPrior::flat(BiasScope::CruiseConversionGrowth);
        let row_eqs = BTreeMap::new();
        let stand_logs = BTreeMap::new();
        let req = ReconcileRequest {
            units: &[UnitId(1)],
            chain: &[ChainLink::Cruise, ChainLink::Scale],
            lots: &lots,
            observations: &obs,
            rows: &reg,
            prior: &prior,
            policy: ConversionPolicy::JointResolved,
            row_equations: &row_eqs,
            stand_logs: &stand_logs,
        };
        let err = reconcile(&test_ctl(&NeverCancel, 100_000), &req).unwrap_err();
        assert_eq!(err.code(), REF_704);
        assert_eq!(err.exit().0, 3);
        let named = separating_measurement_from_refusal(&err).expect("named separating row");
        assert_eq!(named, "recruise-harvest");
        assert!(reg.get(named).is_some());
    }

    #[test]
    fn nonidentifiable_names_measurement_conversion() {
        // 3D scope (β_c, β_conv, β_g): pre-harvest cruise-vs-tickets ([1,1,1]) + harvest re-cruise
        // vs tickets ([1,1,0]) still leaves β_c and β_conv confounded (rank 2 < 3). Refuses 704
        // naming a stem-volume or moisture-basis row.
        let reg = fixture_registry();
        let lots = make_lots(4);
        let sd = ResidualSd::from_f64_checked(0.08).unwrap();
        let mut obs = Vec::new();
        for lot in &lots {
            obs.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "scale-ticket",
                BiasEquation::CruiseToTicket,
                LogRatio::from_f64_checked(0.09).unwrap(),
                sd,
                None,
            ));
            obs.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "recruise-harvest",
                BiasEquation::HarvestRecruiseToTicket,
                LogRatio::from_f64_checked(0.03).unwrap(),
                sd,
                None,
            ));
        }
        let prior = GaussianPrior::flat(BiasScope::CruiseConversionGrowth);
        let mut row_eqs = BTreeMap::new();
        row_eqs.insert(
            "recruise-harvest".to_owned(),
            BiasEquation::HarvestRecruiseToTicket,
        );
        let stand_logs = BTreeMap::new();
        let req = ReconcileRequest {
            units: &[UnitId(1)],
            chain: &[ChainLink::Cruise, ChainLink::Scale],
            lots: &lots,
            observations: &obs,
            rows: &reg,
            prior: &prior,
            policy: ConversionPolicy::JointResolved,
            row_equations: &row_eqs,
            stand_logs: &stand_logs,
        };
        let err = reconcile(&test_ctl(&NeverCancel, 100_000), &req).unwrap_err();
        assert_eq!(err.code(), REF_704);
        assert_eq!(err.exit().0, 3);
        let named = separating_measurement_from_refusal(&err).expect("named separating row");
        assert!(
            named == "harvester-stems" || named == "moisture-basis",
            "expected stem-volume or moisture-basis row, got {named}"
        );
        assert!(reg.get(named).is_some());
    }

    #[test]
    fn nonidentifiable_added_sample_restores_rank() {
        let reg = fixture_registry();
        let lots = make_lots(4);
        let sd = ResidualSd::from_f64_checked(0.08).unwrap();
        let stand_logs = BTreeMap::new();

        // Case 1: tickets only (2D) -> add named separating row.
        let mut obs1: Vec<LotObservation> = lots
            .iter()
            .map(|lot| {
                LotObservation::from_log_ratio(
                    lot.lot_key.clone(),
                    "scale-ticket",
                    BiasEquation::CruiseToTicket,
                    LogRatio::from_f64_checked(0.05).unwrap(),
                    sd,
                    None,
                )
            })
            .collect();
        let prior2 = GaussianPrior::flat(BiasScope::CruiseAndConversion);
        let row_eqs2 = BTreeMap::new();
        let err1 = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &obs1,
                rows: &reg,
                prior: &prior2,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs2,
                stand_logs: &stand_logs,
            },
        )
        .unwrap_err();
        let sep1 = separating_measurement_from_refusal(&err1).unwrap().to_owned();
        obs1.push(LotObservation::from_log_ratio(
            lots[0].lot_key.clone(),
            sep1,
            BiasEquation::CruiseToStem,
            LogRatio::from_f64_checked(0.02).unwrap(),
            sd,
            None,
        ));
        let ok1 = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &obs1,
                rows: &reg,
                prior: &prior2,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs2,
                stand_logs: &stand_logs,
            },
        )
        .expect("adding named row restores rank in 2D tickets-only fixture");
        assert_eq!(ok1.exact_design_rank, 2);

        // Case 2: growth bias (3D) -> add named separating row.
        let mut obs2 = Vec::new();
        for lot in &lots {
            obs2.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "scale-ticket",
                BiasEquation::CruiseToTicket,
                LogRatio::from_f64_checked(0.10).unwrap(),
                sd,
                None,
            ));
            obs2.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "harvester-stems",
                BiasEquation::CruiseToStem,
                LogRatio::from_f64_checked(0.04).unwrap(),
                sd,
                None,
            ));
        }
        let prior3 = GaussianPrior::flat(BiasScope::CruiseConversionGrowth);
        let row_eqs3 = BTreeMap::new();
        let err2 = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &obs2,
                rows: &reg,
                prior: &prior3,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs3,
                stand_logs: &stand_logs,
            },
        )
        .unwrap_err();
        let sep2 = separating_measurement_from_refusal(&err2).unwrap().to_owned();
        obs2.push(LotObservation::from_log_ratio(
            lots[0].lot_key.clone(),
            sep2,
            BiasEquation::CruiseToRecruise,
            LogRatio::from_f64_checked(0.03).unwrap(),
            sd,
            None,
        ));
        let ok2 = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &obs2,
                rows: &reg,
                prior: &prior3,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs3,
                stand_logs: &stand_logs,
            },
        )
        .expect("adding named row restores rank in 3D growth-bias fixture");
        assert_eq!(ok2.exact_design_rank, 3);

        // Case 3: conversion confounding (3D) -> add named separating row.
        let mut obs3 = Vec::new();
        for lot in &lots {
            obs3.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "scale-ticket",
                BiasEquation::CruiseToTicket,
                LogRatio::from_f64_checked(0.09).unwrap(),
                sd,
                None,
            ));
            obs3.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "recruise-harvest",
                BiasEquation::HarvestRecruiseToTicket,
                LogRatio::from_f64_checked(0.03).unwrap(),
                sd,
                None,
            ));
        }
        let mut row_eqs3c = BTreeMap::new();
        row_eqs3c.insert(
            "recruise-harvest".to_owned(),
            BiasEquation::HarvestRecruiseToTicket,
        );
        let err3 = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &obs3,
                rows: &reg,
                prior: &prior3,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs3c,
                stand_logs: &stand_logs,
            },
        )
        .unwrap_err();
        let sep3 = separating_measurement_from_refusal(&err3).unwrap().to_owned();
        let added_eq = if sep3 == "moisture-basis" {
            BiasEquation::CardToSampleDensity
        } else {
            BiasEquation::CruiseToStem
        };
        obs3.push(LotObservation::from_log_ratio(
            lots[0].lot_key.clone(),
            sep3,
            added_eq,
            LogRatio::from_f64_checked(0.01).unwrap(),
            sd,
            None,
        ));
        let ok3 = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &obs3,
                rows: &reg,
                prior: &prior3,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs3c,
                stand_logs: &stand_logs,
            },
        )
        .expect("adding named row restores rank in 3D conversion fixture");
        assert_eq!(ok3.exact_design_rank, 3);
    }

    #[test]
    fn scale_tickets_do_not_move_conversion() {
        // OPEN-GROW-15 default: β_conv's estimate and variance are bit-identical with and without
        // scale tickets, even when full rank is present and tickets have extreme log-ratios.
        let reg = fixture_registry();
        let lots = make_lots(6);
        let sd = ResidualSd::from_f64_checked(0.09).unwrap();
        let prior = GaussianPrior::diagonal_zero(
            BiasScope::CruiseAndConversion,
            &[ResidualSd::from_f64_checked(0.25).unwrap(), ResidualSd::from_f64_checked(0.15).unwrap()],
        )
        .unwrap();
        let row_eqs = BTreeMap::new();
        let stand_logs = BTreeMap::new();

        let mut base_obs = Vec::new();
        for (i, lot) in lots.iter().enumerate() {
            base_obs.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "harvester-stems",
                BiasEquation::CruiseToStem,
                LogRatio::from_f64_checked(0.06 + 0.005 * (i as f64)).unwrap(),
                sd,
                None,
            ));
            base_obs.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "moisture-basis",
                BiasEquation::CardToSampleDensity,
                LogRatio::from_f64_checked(-0.04 + 0.003 * (i as f64)).unwrap(),
                sd,
                None,
            ));
        }

        let mut with_tickets = base_obs.clone();
        for (i, lot) in lots.iter().enumerate() {
            with_tickets.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "scale-ticket",
                BiasEquation::CruiseToTicket,
                LogRatio::from_f64_checked(0.85 - 0.1 * (i as f64)).unwrap(),
                ResidualSd::from_f64_checked(0.02).unwrap(),
                Some(ScaleTicketRef::new(format!("TK-{i}")).unwrap()),
            ));
        }

        let without = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &base_obs,
                rows: &reg,
                prior: &prior,
                policy: ConversionPolicy::default(),
                row_equations: &row_eqs,
                stand_logs: &stand_logs,
            },
        )
        .unwrap();

        let with = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &with_tickets,
                rows: &reg,
                prior: &prior,
                policy: ConversionPolicy::default(),
                row_equations: &row_eqs,
                stand_logs: &stand_logs,
            },
        )
        .unwrap();

        assert_eq!(with.policy, ConversionPolicy::RefusalOnlyDefault);
        assert_eq!(without.beta_conv.to_bits(), with.beta_conv.to_bits());
        assert_eq!(without.var_conv().to_bits(), with.var_conv().to_bits());
        assert_eq!(without.se_conv.to_bits(), with.se_conv.to_bits());
        // Tickets remain descriptively audited in residuals.
        assert_eq!(with.residuals.len(), base_obs.len() + lots.len());
    }

    #[test]
    fn staged_matches_joint_full_rank() {
        let reg = fixture_registry();
        let lots = make_lots(8);
        let row_eqs = BTreeMap::new();
        let stand_logs = BTreeMap::new();

        // Check both 2D proper prior and 3D flat prior across sequential batches (including
        // intermediate rank-deficient batches and reversed batch order).
        let sd1 = ResidualSd::from_f64_checked(0.0918).unwrap();
        let sd2 = ResidualSd::from_f64_checked(0.065).unwrap();
        let sd3 = ResidualSd::from_f64_checked(0.05).unwrap();

        let prior2 = GaussianPrior::proper(
            BiasScope::CruiseAndConversion,
            &[
                LogRatio::from_ratio(Ratio::new(2, 100).unwrap()).unwrap(),
                LogRatio::from_ratio(Ratio::new(-1, 100).unwrap()).unwrap(),
            ],
            &[
                vec![
                    Ratio::new(4, 100).unwrap(),
                    Ratio::new(5, 1000).unwrap(),
                ],
                vec![
                    Ratio::new(5, 1000).unwrap(),
                    Ratio::new(3, 100).unwrap(),
                ],
            ],
        )
        .unwrap();
        // Exercise exact typed quantity constructors too (zero bare f64 in public API).
        let _ = PositiveValue::from_exact(ExactQty::new(1000, 1, fforest_core::units::MeasUnit(21)))
            .unwrap();
        let _ = PositiveValue::from_ratio(Ratio::new(100, 1).unwrap()).unwrap();
        let _ = ResidualSd::from_exact(ExactQty::new(918, 4, fforest_core::units::MeasUnit(21)))
            .unwrap();
        let _ = ResidualSd::from_ratio(Ratio::new(918, 10_000).unwrap()).unwrap();
        let _ = LogRatio::from_exact(ExactQty::new(-5, 2, fforest_core::units::MeasUnit(21)))
            .unwrap();

        let mut obs2 = Vec::new();
        let mut b_tickets = Vec::new();
        let mut b_stems = Vec::new();
        let mut b_density = Vec::new();
        for (i, lot) in lots.iter().enumerate() {
            let y1 = LogRatio::from_f64_checked(0.03 + 0.01 * (i as f64)).unwrap();
            let y2 = LogRatio::from_f64_checked(0.07 - 0.004 * (i as f64)).unwrap();
            let y3 = LogRatio::from_f64_checked(-0.04 + 0.006 * (i as f64)).unwrap();
            obs2.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "scale-ticket",
                BiasEquation::CruiseToTicket,
                y1,
                sd1,
                None,
            ));
            obs2.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "harvester-stems",
                BiasEquation::CruiseToStem,
                y2,
                sd2,
                None,
            ));
            obs2.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "moisture-basis",
                BiasEquation::CardToSampleDensity,
                y3,
                sd3,
                None,
            ));
            b_tickets.push(WeightedEquation::new(BiasEquation::CruiseToTicket, y1, sd1));
            b_stems.push(WeightedEquation::new(BiasEquation::CruiseToStem, y2, sd2));
            b_density.push(WeightedEquation::new(
                BiasEquation::CardToSampleDensity,
                y3,
                sd3,
            ));
        }

        let joint2 = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &obs2,
                rows: &reg,
                prior: &prior2,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs,
                stand_logs: &stand_logs,
            },
        )
        .unwrap();

        let staged2_fwd = staged_update(
            &prior2,
            &[&b_tickets, &b_stems, &b_density],
            ConversionPolicy::JointResolved,
        )
        .unwrap()
        .to_moments()
        .unwrap();
        let staged2_rev = staged_update(
            &prior2,
            &[&b_density, &b_stems, &b_tickets],
            ConversionPolicy::JointResolved,
        )
        .unwrap()
        .to_moments()
        .unwrap();

        for staged in [&staged2_fwd, &staged2_rev] {
            for (m_s, m_j) in staged.mean.iter().zip(joint2.mean_vec().iter()) {
                assert!(rel_err(*m_s, *m_j) < 1e-9, "mean mismatch: {m_s} vs {m_j}");
            }
            for (i, (s_row, g_row)) in staged
                .covariance
                .iter()
                .zip(joint2.covariance.iter())
                .enumerate()
            {
                for (j, (&s, &g)) in s_row.iter().zip(g_row.iter()).enumerate() {
                    assert!(rel_err(s, g) < 1e-9, "cov[{i}][{j}] mismatch: {s} vs {g}");
                }
            }
        }

        // 3D flat prior: staged batches start rank-1, then rank-2, then full rank-3.
        let prior3 = GaussianPrior::flat(BiasScope::CruiseConversionGrowth);
        let mut obs3 = Vec::new();
        let mut b3_t = Vec::new();
        let mut b3_s = Vec::new();
        let mut b3_g = Vec::new();
        for (i, lot) in lots.iter().enumerate() {
            let y1 = LogRatio::from_f64_checked(0.11 + 0.008 * (i as f64)).unwrap();
            let y2 = LogRatio::from_f64_checked(0.05 - 0.003 * (i as f64)).unwrap();
            let y3 = LogRatio::from_f64_checked(0.04 + 0.002 * (i as f64)).unwrap();
            obs3.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "scale-ticket",
                BiasEquation::CruiseToTicket,
                y1,
                sd1,
                None,
            ));
            obs3.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "harvester-stems",
                BiasEquation::CruiseToStem,
                y2,
                sd2,
                None,
            ));
            obs3.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "recruise-harvest",
                BiasEquation::CruiseToRecruise,
                y3,
                sd3,
                None,
            ));
            b3_t.push(WeightedEquation::new(BiasEquation::CruiseToTicket, y1, sd1));
            b3_s.push(WeightedEquation::new(BiasEquation::CruiseToStem, y2, sd2));
            b3_g.push(WeightedEquation::new(BiasEquation::CruiseToRecruise, y3, sd3));
        }
        let partial = staged_update(&prior3, &[&b3_t, &b3_s], ConversionPolicy::JointResolved)
            .unwrap();
        assert_eq!(partial.exact_observation_rank, 2);
        assert!(partial.to_moments().is_err());

        let joint3 = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &obs3,
                rows: &reg,
                prior: &prior3,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs,
                stand_logs: &stand_logs,
            },
        )
        .unwrap();
        let staged3 = staged_update(
            &prior3,
            &[&b3_t, &b3_s, &b3_g],
            ConversionPolicy::JointResolved,
        )
        .unwrap()
        .to_moments()
        .unwrap();
        for (m_s, m_j) in staged3.mean.iter().zip(joint3.mean_vec().iter()) {
            assert!(rel_err(*m_s, *m_j) < 1e-9, "3D mean mismatch: {m_s} vs {m_j}");
        }
        for (i, (s_row, g_row)) in staged3
            .covariance
            .iter()
            .zip(joint3.covariance.iter())
            .enumerate()
        {
            for (j, (&s, &g)) in s_row.iter().zip(g_row.iter()).enumerate() {
                assert!(rel_err(s, g) < 1e-9, "3D cov[{i}][{j}] mismatch: {s} vs {g}");
            }
        }
    }

    #[test]
    fn chain_link_mill_unknown() {
        assert_eq!(ChainLink::parse("cruise").unwrap(), ChainLink::Cruise);
        assert_eq!(ChainLink::parse("scale").unwrap(), ChainLink::Scale);
        assert_eq!(
            parse_chain("cruise,scale").unwrap(),
            vec![ChainLink::Cruise, ChainLink::Scale]
        );
        let err_mill = ChainLink::parse("mill").unwrap_err();
        assert_eq!(err_mill.code(), REF_110);
        assert_eq!(err_mill.exit().0, 2);
        let err_csv = parse_chain("cruise,scale,mill").unwrap_err();
        assert_eq!(err_csv.code(), REF_110);
        assert_eq!(err_csv.exit().0, 2);
        assert_eq!(parse_chain("").unwrap_err().code(), REF_110);
        assert_eq!(parse_chain("cruise,cruise").unwrap_err().code(), REF_110);
    }

    #[test]
    fn mixed_lot_uses_caller_stand_list() {
        let reg = fixture_registry();
        let mixed = LotStands {
            unit: UnitId(7),
            lot_key: "lot-mixed-ab".to_owned(),
            stands: vec![stand("S-B"), stand("S-A")],
        };
        assert!(mixed.is_mixed_stand());
        assert!(!mixed.is_single_stand());

        let ticket_ref = ScaleTicketRef::new("TICKET-MIX-1").unwrap();
        let sd = ResidualSd::from_f64_checked(0.08).unwrap();
        let obs = vec![
            LotObservation::from_log_ratio(
                "lot-mixed-ab",
                "scale-ticket",
                BiasEquation::CruiseToTicket,
                LogRatio::from_f64_checked(0.05).unwrap(),
                sd,
                Some(ticket_ref.clone()),
            ),
            LotObservation::from_log_ratio(
                "lot-mixed-ab",
                "harvester-stems",
                BiasEquation::CruiseToStem,
                LogRatio::from_f64_checked(0.02).unwrap(),
                sd,
                None,
            ),
        ];
        let prior = GaussianPrior::flat(BiasScope::CruiseAndConversion);
        let row_eqs = BTreeMap::new();
        let empty_logs = BTreeMap::new();

        // Reconciles per lot over caller's stand list (sorted canonically) and marks ticket
        // ineligible for stand-level EvidenceLog admission.
        let out = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(7)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: std::slice::from_ref(&mixed),
                observations: &obs,
                rows: &reg,
                prior: &prior,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs,
                stand_logs: &empty_logs,
            },
        )
        .unwrap();
        assert_eq!(out.residuals.len(), 2);
        for res in &out.residuals {
            assert_eq!(res.lot_key, "lot-mixed-ab");
            assert_eq!(res.stands, vec![stand("S-A"), stand("S-B")]);
            assert!(!res.stand_level_ticket_eligible);
        }

        // Filing that mixed lot's ticket inside an individual stand's EvidenceLog is refused.
        let mut bases = BasisSet::new();
        bases.insert(BasisTag::Green);
        let qty = QtyValue {
            v: 25.0,
            unit: UNIT_SHORT_TON,
            bases,
        };
        let mut s_log = EvidenceLog::new();
        s_log.push(
            Evidence::scale_ticket(
                ticket_ref,
                ProductClass::Sawlog,
                qty,
                MoistureBasis::WetBasis,
            )
            .unwrap(),
        );
        let mut bad_logs = BTreeMap::new();
        bad_logs.insert(stand("S-A"), s_log);
        let err = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(7)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: std::slice::from_ref(&mixed),
                observations: &obs,
                rows: &reg,
                prior: &prior,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs,
                stand_logs: &bad_logs,
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), fforest_core::refusal::REF_218);
    }

    #[test]
    fn exact_rank_rejects_near_singular_collinear_rational_design() {
        // Property test over exact rational rows where f64 arithmetic would either introduce
        // spurious non-zero determinants on collinear rows or underflow genuine rank-2 rows.
        let key = test_key("exact_rank_prop");
        for idx in 0..64u64 {
            let z = standard_normal(&key, idx);
            let p = ((z.abs() * 1_000_000.0) as i64).clamp(3, 9_999_991);
            let q = p + 2;
            let r1 = Ratio::new(1, p).unwrap();
            let r2 = Ratio::new(1, q).unwrap();
            let scale = Ratio::new(q * 13 + 7, p * 17 + 11).unwrap();
            // Exact scaled duplicate: row_b = scale * row_a, strictly collinear over ℚ even when
            // f64 multiplication rounds differently on each coordinate.
            let num1 = i128::from(r1.num()) * i128::from(scale.num());
            let den1 = i128::from(r1.den()) * i128::from(scale.den());
            let num2 = i128::from(r2.num()) * i128::from(scale.num());
            let den2 = i128::from(r2.den()) * i128::from(scale.den());
            let g1 = gcd_u128(num1.unsigned_abs(), den1.unsigned_abs());
            let g2 = gcd_u128(num2.unsigned_abs(), den2.unsigned_abs());
            let row_a = vec![r1, r2];
            let row_b = vec![
                Ratio::new((num1 / (g1 as i128)) as i64, (den1 / (g1 as i128)) as i64).unwrap(),
                Ratio::new((num2 / (g2 as i128)) as i64, (den2 / (g2 as i128)) as i64).unwrap(),
            ];
            assert_eq!(
                exact_rank(&[row_a.clone(), row_b], 2, DEFAULT_RANK_WORK_LIMIT).unwrap(),
                1,
                "collinear pair idx={idx} must have exact rank 1"
            );

            // Perturbing the second coordinate by an exact tiny 1/(q*(q+1)) breaks collinearity
            // strictly over ℚ even when the f64 determinant is tiny (~1e-18).
            let row_c = vec![r1, Ratio::new(1, q + 1).unwrap()];
            assert_eq!(
                exact_rank(&[row_a, row_c], 2, DEFAULT_RANK_WORK_LIMIT).unwrap(),
                2,
                "independent pair idx={idx} must have exact rank 2"
            );
        }

        // Exact 3x3 rank-2 matrix (row 3 = 3*row 1 - 2*row 2).
        let r1 = vec![
            Ratio::new(1, 3).unwrap(),
            Ratio::new(1, 7).unwrap(),
            Ratio::new(1, 11).unwrap(),
        ];
        let r2 = vec![
            Ratio::new(1, 5).unwrap(),
            Ratio::new(1, 13).unwrap(),
            Ratio::new(1, 17).unwrap(),
        ];
        let r3 = vec![
            Ratio::new(3, 5).unwrap(), // 3*(1/3) - 2*(1/5) = 3/5
            Ratio::new(25, 91).unwrap(), // 3*(1/7) - 2*(1/13) = 25/91
            Ratio::new(29, 187).unwrap(), // 3*(1/11) - 2*(1/17) = 29/187
        ];
        assert_eq!(
            exact_rank(&[r1, r2, r3], 3, DEFAULT_RANK_WORK_LIMIT).unwrap(),
            2
        );
    }

    #[test]
    fn reconcile_parses_real_measurements_toml_canonical_order_and_controls() {
        let real_reg =
            MeasurementRegistry::parse("registries/measurements.toml", REAL_MEASUREMENTS_TOML)
                .expect("checked-in measurements.toml parses");
        let lots = make_lots(3);
        let sd = ResidualSd::from_f64_checked(0.09).unwrap();
        let prior = GaussianPrior::flat(BiasScope::CruiseAndConversion);
        let row_eqs = BTreeMap::new();
        let stand_logs = BTreeMap::new();

        // Checked-in measurements.toml: cruise-plot + scale-ticket alone refuses 704 naming
        // "harvester-stems".
        let tickets_only: Vec<LotObservation> = lots
            .iter()
            .map(|lot| {
                LotObservation::from_log_ratio(
                    lot.lot_key.clone(),
                    "scale-ticket",
                    BiasEquation::CruiseToTicket,
                    LogRatio::from_f64_checked(0.04).unwrap(),
                    sd,
                    None,
                )
            })
            .collect();
        let err = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &tickets_only,
                rows: &real_reg,
                prior: &prior,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs,
                stand_logs: &stand_logs,
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_704);
        assert_eq!(
            separating_measurement_from_refusal(&err),
            Some("harvester-stems")
        );

        // Order invariance: reversing lots and observations produces bit-identical JointBias & digest.
        let mut full_obs = tickets_only;
        for (i, lot) in lots.iter().enumerate() {
            full_obs.push(LotObservation::from_log_ratio(
                lot.lot_key.clone(),
                "harvester-stems",
                BiasEquation::CruiseToStem,
                LogRatio::from_f64_checked(0.01 + 0.01 * (i as f64)).unwrap(),
                sd,
                None,
            ));
        }
        let mut rev_lots = lots.clone();
        rev_lots.reverse();
        let mut rev_obs = full_obs.clone();
        rev_obs.reverse();

        let fwd = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &full_obs,
                rows: &real_reg,
                prior: &prior,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs,
                stand_logs: &stand_logs,
            },
        )
        .unwrap();
        let rev = reconcile(
            &test_ctl(&NeverCancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Scale, ChainLink::Cruise],
                lots: &rev_lots,
                observations: &rev_obs,
                rows: &real_reg,
                prior: &prior,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs,
                stand_logs: &stand_logs,
            },
        )
        .unwrap();
        assert_eq!(fwd.digest, rev.digest);
        assert_ne!(fwd.digest, Digest32([0u8; 32]));
        assert_eq!(fwd.beta_c.to_bits(), rev.beta_c.to_bits());
        assert_eq!(fwd.beta_conv.to_bits(), rev.beta_conv.to_bits());

        // Cancellation refuses REF_242.
        struct FlagCancel(AtomicBool);
        impl CancelProbe for FlagCancel {
            fn requested(&self) -> bool {
                self.0.load(AtomicOrdering::Relaxed)
            }
        }
        let cancel = FlagCancel(AtomicBool::new(true));
        let c_err = reconcile(
            &test_ctl(&cancel, 100_000),
            &ReconcileRequest {
                units: &[UnitId(1)],
                chain: &[ChainLink::Cruise, ChainLink::Scale],
                lots: &lots,
                observations: &full_obs,
                rows: &real_reg,
                prior: &prior,
                policy: ConversionPolicy::JointResolved,
                row_equations: &row_eqs,
                stand_logs: &stand_logs,
            },
        )
        .unwrap_err();
        assert_eq!(c_err.code(), fforest_core::refusal::REF_242);
    }

    #[test]
    fn no_wp06_import() {
        let cargo_toml = include_str!("../../Cargo.toml");
        for forbidden in [
            "fforest-market",
            "fforest-woodflow",
            "fforest-contracts",
            "fforest-custody",
            "fforest-gym",
            "fforest-runtime",
        ] {
            assert!(
                !cargo_toml.contains(forbidden),
                "fforest-growth Cargo.toml must not depend on {forbidden}"
            );
        }
    }

    fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        a.max(1)
    }
}
