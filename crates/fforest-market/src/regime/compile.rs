//! §15.3/§15.4 `ADR-REG-01` regime compilation through the growth kernel to `RegimeColumn` per
//! `(stand, r)` (`BD-181`, `ADR-REG-04`, `ADR-REG-05`, `INV-REG-1`, `INV-REG-4`, `INV-REG-5`,
//! `INV-REG-6`, `INV-REG-8`, `B3D-WP-04-106`, `B3D-FINAL-23`, `B3D-WP-05a-03`, `B3D-WP-05a-06`,
//! `B3D-WP-05a-74`, `B3D-WP-05a-76`, `B3D-WP-05a-111`, `B3D-WP-05b-12`, `B3D-WP-05b-14`,
//! `B3D-WP-05b-24`, `B3D-LEAD-21e`).
//!
//! Pure K2 module: wires `fforest-growth::{state, cards, harvest, projection, regen}`,
//! `fforest-landbase::LandbaseView`, and `fforest-core::rand` directly into `fforest-market::regime`
//! with zero filesystem/env I/O and zero bare-float public parameters (`INV-UNIT-1`).

mod inventory;
mod posterior;
pub use inventory::{
    InventoryBand, InventoryDraw, InventoryStock, PosteriorInventory, WeightedStock,
    posterior_inventory,
};
pub use posterior::{
    PosteriorRegimeDraw, PosteriorRegimeProjection, PosteriorRegimeRequest, RegimeProduction,
    WeightedRegimeColumn, project_posterior_regime,
};

use super::admission::action_treatment_kind;
use super::legality::SimEditionTable;
use super::types::{
    Action, LegalityReceipt, ObsSource, RegimeEvent, RegimeSpec, SitePrepKind, SuccessorTrigger,
    ThinKind, ThinTarget, Trigger, WastePolicy, read_field, validate_trigger,
};
use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields, unit_variant, variant,
};
use fforest_core::data_contract::{FIA_UNIT_INCHES, FIA_UNIT_TREES_PER_ACRE};
use fforest_core::ids::{
    Digest32, EvidenceCutId, FootprintRef, LandbaseId, MeasurementId, MemberId, ObligationRef,
    ProductEnvelopeRef, QuantityId, RealizationIdx, RealizationSetId, RegimeColumnRef, RegimeId,
    SpecHash, StandId, StandSliceRef, WorldKind,
};
use fforest_core::money::wide::WorkBudget;
use fforest_core::rand;
use fforest_core::refusal::{REF_141, REF_142, REF_145, REF_146, REF_218, REF_700, Refusal};
use fforest_core::time::{CivilDate, ForestTime, GrowthCalendar};
use fforest_core::units::{
    BasisSet, EvidenceClass, Known, MeasUnit, ProductClass, QtyValue, Ratio, UnknownWhy,
};
use fforest_growth::cards::{
    CardChoice, CardSet, CohortOrigin, CohortSummary, EffectiveDensity, GrowthValidity,
    PriorApplication, ResponseInput, StandFacts, StandMetrics, TreatmentKind, UNIT_DIMENSIONLESS,
    applicable_card, apply_thinning_response, eval_response_input, reineke_sdi,
    stand_age_from_cohorts,
};
use fforest_growth::families::{DdsIn2, FluxAxis, MortalityProb, StepOverride};
use fforest_growth::harvest::{
    CommittedHarvest, HarvestLimits, HarvestPrescription, HarvestRequest, ResidualTarget,
    WasteDisposition, prepare_harvest,
};
use fforest_growth::projection::{
    BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, ProjectedTree, StepContext,
};
use fforest_growth::regen::{
    PlantingEntry, PlantingEvidence, PlantingLimits, PlantingReport, PlantingRequest, PlantingSpec,
    StockClass as RegenStockClass, SurvivalTable, prepare_planting,
};
use fforest_growth::state::{
    ProductVec, StandMeta, StandView, StepWitness, StockClass, TreeListKey, TreeOrigin, TreeRecord,
    WorldTreeSlab,
};
use fforest_landbase::LandbaseView;
use fforest_landbase::coverage::OpeningKind;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Domain label for `RegimeColumn` canonical `RegimeColumnRef` digests.
pub const REGIME_COLUMN_BODY_DOMAIN: &str = "FMT-REGIME-1/column-body";
/// Domain label for `ProductEnvelopeRef` digests paired on `(stand, r)`.
pub const PRODUCT_ENVELOPE_DOMAIN: &str = "FMT-REGIME-1/product-envelope";
/// Domain label for `ObligationRef` hard-constraint digests (`INV-REG-6`).
pub const REGIME_OBLIGATION_DOMAIN: &str = "FMT-REGIME-1/obligation";
/// Domain label for shared `INV-REG-8` observation noise streams.
pub const OBS_NOISE_DOMAIN: &str = "INV-REG-8/obs-noise";
/// Cubic feet per acre unit id (matching `registries/units.toml` / `BD-700` compound volume).
pub const UNIT_CUFT_PER_ACRE: MeasUnit = MeasUnit(1004);
/// Microseconds per day for `max_vintage_d` exact calendar comparison.
const MICROS_PER_DAY: i64 = 86_400_000_000;
/// Basal-area constant `pi / 576` converting `dbh_in^2 * tpa` to ft²/ac.
const BA_FACTOR: f64 = std::f64::consts::PI / 576.0;
/// Simple cylindrical form factor for debited stem-volume accounting (ft³/ac).
const STEM_FORM_FACTOR: f64 = 0.42;

fn ref_142(locator: &str) -> Refusal {
    Refusal::at(REF_142, locator).expect("registered REF_142")
}

fn ref_145(locator: &str) -> Refusal {
    Refusal::at(REF_145, locator).expect("registered REF_145")
}

fn ref_146(locator: &str) -> Refusal {
    Refusal::at(REF_146, locator).expect("registered REF_146")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Stand belief reference bound to a compiled [`RegimeColumn`] (§15.4, `BD-181`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandBeliefRef {
    pub stand: StandId,
    pub cut: EvidenceCutId,
    pub spec: SpecHash,
    pub set: RealizationSetId,
}

impl Canonical for StandBeliefRef {
    fn to_value(&self) -> Value {
        obj([
            ("cut", self.cut.to_value()),
            ("set", self.set.to_value()),
            ("spec", self.spec.to_value()),
            ("stand", self.stand.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["cut", "set", "spec", "stand"])?;
        Ok(Self {
            stand: read_field(value, "stand")?,
            cut: read_field(value, "cut")?,
            spec: read_field(value, "spec")?,
            set: read_field(value, "set")?,
        })
    }
}

/// Stand opening event for §16 green-up and max-opening constraints (§15.4, `B3D-WP-04-106`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningEvent {
    pub at: ForestTime,
    pub footprint: FootprintRef,
    pub kind: OpeningKind,
}

impl Canonical for OpeningEvent {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("footprint", self.footprint.to_value()),
            ("kind", self.kind.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["at", "footprint", "kind"])?;
        Ok(Self {
            at: read_field(value, "at")?,
            footprint: read_field(value, "footprint")?,
            kind: read_field(value, "kind")?,
        })
    }
}

/// Unpriced physical/activity cash item (§15.4, `BD-181`; §20 prices into `CashflowLine`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CashItem {
    Removal { product: ProductClass },
    Treatment(TreatmentKind),
    Measurement(MeasurementId),
    Obligation(ObligationRef),
    Carry,
}

impl Canonical for CashItem {
    fn to_value(&self) -> Value {
        match self {
            Self::Removal { product } => variant("Removal", obj([("product", product.to_value())])),
            Self::Treatment(kind) => variant("Treatment", kind.to_value()),
            Self::Measurement(id) => variant("Measurement", id.to_value()),
            Self::Obligation(obl) => variant("Obligation", obl.to_value()),
            Self::Carry => unit_variant("Carry"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if let Some("Carry") = value.as_str() {
            return Ok(Self::Carry);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid CashItem variant"))?;
        match fields[0].0.as_str() {
            "Removal" => {
                require_fields(&fields[0].1, &["product"])?;
                Ok(Self::Removal {
                    product: read_field(&fields[0].1, "product")?,
                })
            }
            "Treatment" => Ok(Self::Treatment(TreatmentKind::from_value(&fields[0].1)?)),
            "Measurement" => Ok(Self::Measurement(MeasurementId::from_value(&fields[0].1)?)),
            "Obligation" => Ok(Self::Obligation(ObligationRef::from_value(&fields[0].1)?)),
            "Carry" => Ok(Self::Carry),
            _ => Err(CanonicalError::new(0, "unknown CashItem variant")),
        }
    }
}

/// Unpriced dated cash-line reference (§15.4, `B3D-WP-05a-03`: `qty` is `QtyValue`).
#[derive(Clone, Debug, PartialEq)]
pub struct CashEvent {
    pub at: ForestTime,
    pub item: CashItem,
    pub qty: QtyValue,
}

impl Canonical for CashEvent {
    fn to_value(&self) -> Value {
        obj([
            ("at", self.at.to_value()),
            ("item", self.item.to_value()),
            ("qty", self.qty.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["at", "item", "qty"])?;
        Ok(Self {
            at: read_field(value, "at")?,
            item: read_field(value, "item")?,
            qty: read_field(value, "qty")?,
        })
    }
}

/// Out-of-box stand-year validity report per active growth member (§15.4, `G-VBOX`).
#[derive(Clone, Debug, PartialEq)]
pub struct ValidityReport {
    pub out: Vec<(MemberId, u32)>,
    pub out_share: Ratio,
}

impl Canonical for ValidityReport {
    fn to_value(&self) -> Value {
        let out_arr = Value::Array(
            self.out
                .iter()
                .map(|(m, y)| Value::Array(vec![m.to_value(), y.to_value()]))
                .collect(),
        );
        obj([
            ("out", out_arr),
            ("out_share", self.out_share.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["out", "out_share"])?;
        let arr = value
            .get("out")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "ValidityReport.out must be array"))?;
        let mut out = Vec::with_capacity(arr.len());
        for entry in arr {
            let pair = entry
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "ValidityReport.out entry must be pair"))?;
            out.push((MemberId::from_value(&pair[0])?, u32::from_value(&pair[1])?));
        }
        Ok(Self {
            out,
            out_share: read_field(value, "out_share")?,
        })
    }
}

/// Terminal stand-state digest (`B3D-WP-05a-06`): one-list `WorldTreeSlab` v1 slice digest plus
/// canonical `StandMeta` P-8 JSON v1 digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalStateDigest {
    pub slice: StandSliceRef,
    pub stand_meta: Digest32,
}

impl Canonical for TerminalStateDigest {
    fn to_value(&self) -> Value {
        obj([
            ("slice", self.slice.to_value()),
            ("stand_meta", self.stand_meta.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["slice", "stand_meta"])?;
        Ok(Self {
            slice: read_field(value, "slice")?,
            stand_meta: read_field(value, "stand_meta")?,
        })
    }
}

/// Key for deterministic `INV-REG-8` shared observation noise across policies on the same
/// `(realization_set, r, stand, measurement, cadence_epoch, sample_index)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservationNoiseKey {
    pub realization_set: RealizationSetId,
    pub r: RealizationIdx,
    pub stand: StandId,
    pub measurement: MeasurementId,
    pub cadence_epoch: u32,
    pub sample_index: u32,
}

/// Compute a deterministic zero-mean simulated observation error in `[-1.0, 1.0]` keyed strictly
/// on `key` (never on `RegimeId`), so two distinct policies evaluating the same observation event
/// on realization `r` see bit-identical measurement noise (`INV-REG-8`).
pub fn shared_observation_unit_noise(key: &ObservationNoiseKey) -> f64 {
    let payload = obj([
        ("cadence_epoch", key.cadence_epoch.to_value()),
        ("measurement", key.measurement.to_value()),
        ("r", key.r.to_value()),
        ("realization_set", key.realization_set.to_value()),
        ("sample_index", key.sample_index.to_value()),
        ("stand", key.stand.to_value()),
    ]);
    let bytes = canonical::encode(&payload).expect("canonical noise key");
    let root = Digest32::derive(OBS_NOISE_DOMAIN, &bytes);
    let domain = format!("{OBS_NOISE_DOMAIN}/{}", root.to_hex());
    let (_, philox_key) = rand::seed_root(&domain, key.cadence_epoch);
    let word = rand::draw_u64(&philox_key, u64::from(key.sample_index));
    // Map uniform u64 into [-1.0, 1.0] deterministically.
    let u = (word >> 11) as f64 * (1.0 / ((1u64 << 53) as f64));
    (2.0 * u) - 1.0
}

/// One simulated actor-accessible stand observation available to `Trigger::Observed` (`INV-REG-8`).
#[derive(Clone, Debug, PartialEq)]
pub struct SimulatedObservation {
    pub measurement: MeasurementId,
    pub quantity: QuantityId,
    pub source: ObsSource,
    pub observed_at: ForestTime,
    pub available_at: ForestTime,
    pub cadence_epoch: u32,
    pub sample_index: u32,
    /// Mean/unperturbed reading value in the quantity's admitted unit.
    pub value: QtyValue,
    /// Non-negative noise half-width multiplied by [`shared_observation_unit_noise`].
    pub noise_scale: QtyValue,
    /// Must be `false`; `true` represents a sealed-truth read and refuses `FFOREST-REF-142`.
    pub sealed_truth: bool,
}

/// Recorded observation read applied during compilation (for `explain` and `INV-REG-8` audit).
#[derive(Clone, Debug, PartialEq)]
pub struct RecordedObservationRead {
    pub measurement: MeasurementId,
    pub quantity: QuantityId,
    pub observed_at: ForestTime,
    pub available_at: ForestTime,
    pub noise_applied: f64,
    pub noisy_value: QtyValue,
    pub fired: bool,
}

/// External yield claim checked against kernel-debited final harvest yield (`INV-REG-4`, `145`).
#[derive(Clone, Debug, PartialEq)]
pub struct YieldClaimOverride {
    /// Claimed total removed volume (ft³/ac) at final harvest; must match the kernel's debited
    /// final harvest yield or compilation refuses `FFOREST-REF-145` (`UndebitedYield`, exit 3).
    pub claimed_final_cuft_ac: QtyValue,
}

/// Supplied five-year biological growth rates applied per annual step inside `compile_regime_columns`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnualGrowthRates {
    pub dds_in2_5y: f32,
    pub bark_ratio: f32,
    pub height_increment_ft_5y: f32,
    pub mortality_probability_5y: f64,
}

impl Default for AnnualGrowthRates {
    fn default() -> Self {
        Self {
            dds_in2_5y: 12.0,
            bark_ratio: 0.90,
            height_increment_ft_5y: 6.0,
            mortality_probability_5y: 0.02,
        }
    }
}

/// Per-stand opening state and parameters passed into [`compile_regime_columns`].
#[derive(Clone, Debug)]
pub struct StandCompileInput {
    pub stand: StandId,
    /// §26.5 `StandClassRule.class_key` string (`B3D-WP-05b-14`).
    pub class_key: String,
    pub climate_class: String,
    /// Opening one-list `WorldTreeSlab` (its `TreeListKey.stand` must match `stand`).
    pub opening_slab: WorldTreeSlab,
    /// Opening `StandMeta` (immutable caller copy; updated copy returned in `RegimeColumn`).
    pub opening_meta: StandMeta,
    pub belief: StandBeliefRef,
    pub observations: Vec<SimulatedObservation>,
    /// Optional endogenous thinning release multiplier (`1.0` = neutral) checked through BD-171
    /// `apply_thinning_response` (`B3D-WP-05a-76`, FS-10).
    pub thinning_endogenous_release: Option<QtyValue>,
    /// Optional external final-harvest yield claim checked against kernel-debited removals
    /// (`INV-REG-4`, `FFOREST-REF-145`).
    pub external_final_yield_claim: Option<YieldClaimOverride>,
}

/// Shared compilation context across all stands and realizations (`BD-181`).
pub struct CompileContext<'a, L: LandbaseView + ?Sized> {
    pub world: WorldKind,
    pub landbase_id: LandbaseId,
    pub landbase: &'a L,
    pub calendar: GrowthCalendar,
    pub start_year: i32,
    pub horizon_years: u16,
    pub realizations: &'a [RealizationIdx],
    pub active_member: MemberId,
    pub supports_counterfactual_covariates: bool,
    pub member_validity: &'a GrowthValidity,
    pub growth_rates: AnnualGrowthRates,
    pub editions: &'a SimEditionTable,
    pub cards: &'a CardSet,
    pub survival: &'a SurvivalTable,
}

/// Compiled `RegimeColumn` per `(stand, r)` (§15.4, `BD-181`, `ADR-REG-01`).
#[derive(Clone, Debug, PartialEq)]
pub struct RegimeColumn {
    pub stand: StandId,
    pub regime: RegimeId,
    pub belief: StandBeliefRef,
    pub r: RealizationIdx,
    pub events: Vec<RegimeEvent>,
    pub openings: Vec<OpeningEvent>,
    pub envelope: ProductEnvelopeRef,
    pub obligations: Vec<ObligationRef>,
    pub cash: Vec<CashEvent>,
    pub successor: SuccessorTrigger,
    pub terminal_state: TerminalStateDigest,
    pub validity: ValidityReport,
    pub legality: LegalityReceipt,
    /// Canonical `RegimeColumnRef` = `derive_key("FMT-REGIME-1/column-body", &p8_bytes)`.
    pub column_ref: RegimeColumnRef,
    /// Admitted response cards used at treatment steps (`explain` & `INV-REG-5`).
    pub cards_used: Vec<CardChoice>,
    /// Combined thinning multipliers resolved through `fforest_growth::cards::apply_thinning_response`.
    pub thinning_combined_multipliers: Vec<QtyValue>,
    /// Recorded observation reads (`explain` & `INV-REG-8`).
    pub observation_reads: Vec<RecordedObservationRead>,
    /// `regen::prepare_planting` batches committed (one per planting date).
    pub planting_batch_specs: Vec<PlantingSpec>,
    /// Committed age-one stock, losses and inputs in planting batch order.
    pub planting_reports: Vec<Arc<PlantingReport>>,
    /// Original step and kernel receipt, usable by woodflow without a second debit.
    pub committed_harvests: Vec<(u8, Arc<CommittedHarvest>)>,
    /// Terminal `StandMeta` carrying updated `TreatmentHistory` (`B3D-LEAD-21e`).
    pub terminal_meta: StandMeta,
    /// Terminal one-list `WorldTreeSlab` snapshot.
    pub terminal_slab: WorldTreeSlab,
    /// Kernel-debited removed volume per `ProductClass` (ft³/ac), sorted in canonical rank order.
    pub debited_removals_cuft_ac: Vec<(ProductClass, f64)>,
    /// Per-step physical volume conservation witnesses (`BD-184` `CompiledRegimeArm` parity).
    pub step_witnesses: Vec<StepWitness>,
    /// Signed slab packing effects (stored minus projected survivors) by closing product.
    pub step_storage_adjustments_cuft_ac: Vec<ProductVec>,
    /// Per-step validity-box flags matching `step_witnesses` (`BD-184` `ArmRun.in_box`).
    pub step_in_box: Vec<bool>,
    /// Per-step partial-cycle flags matching `step_witnesses` (`BD-184` `ArmRun.partial_cycle`).
    pub step_partial_cycle: Vec<bool>,
}

impl RegimeColumn {
    /// Encode the canonical §15.4 column core (excluding derived `column_ref` and auxiliary
    /// inspection views) to P-8 JSON bytes (`columns_regenerate_bitwise`).
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        let doc = obj([
            ("belief", self.belief.to_value()),
            ("cash", self.cash.to_value()),
            ("envelope", self.envelope.to_value()),
            ("events", self.events.to_value()),
            ("legality", self.legality.to_value()),
            ("obligations", self.obligations.to_value()),
            ("openings", self.openings.to_value()),
            ("r", self.r.to_value()),
            ("regime", self.regime.to_value()),
            ("stand", self.stand.to_value()),
            ("successor", self.successor.to_value()),
            ("terminal_state", self.terminal_state.to_value()),
            ("validity", self.validity.to_value()),
        ]);
        canonical::encode(&doc).map_err(|_| ref_218("regime.compile.column_encode"))
    }
}

/// Output of [`compile_regime_columns`], reporting compiled columns alongside any stands omitted
/// from final-harvest columns due to `Unknown(NoEvidence)` footprints (`B3D-FINAL-23`).
#[derive(Clone, Debug)]
pub struct CompileReport {
    pub columns: Vec<RegimeColumn>,
    pub unknown_footprint_stands: Vec<(StandId, UnknownWhy)>,
}

fn map_stock_to_regen(stock: StockClass) -> RegenStockClass {
    match stock {
        StockClass::BareRootOpenPollinated => RegenStockClass::BareRootOpenPollinated,
        StockClass::BareRootCmc => RegenStockClass::BareRootCmc,
        StockClass::ContainerizedVarietal => RegenStockClass::ContainerizedVarietal,
        StockClass::NaturalSeedling => RegenStockClass::NaturalSeedling,
    }
}

fn map_waste_to_harvest(waste: WastePolicy) -> WasteDisposition {
    match waste {
        WastePolicy::LeaveOnSite => WasteDisposition::LeaveOnSite,
        WastePolicy::LopAndScatter => WasteDisposition::LopAndScatter,
        WastePolicy::PileAndBurn => WasteDisposition::PileAndBurn,
        WastePolicy::BiomassChip => WasteDisposition::BiomassChip,
    }
}

fn product_for_dbh(dbh_in: f32) -> ProductClass {
    if dbh_in >= 12.0 {
        ProductClass::Sawlog
    } else if dbh_in >= 9.0 {
        ProductClass::ChipNSaw
    } else if dbh_in >= 5.0 {
        ProductClass::Pulpwood
    } else {
        ProductClass::Biomass
    }
}

fn product_class_rank(p: ProductClass) -> u8 {
    match p {
        ProductClass::Sawlog => 0,
        ProductClass::ChipNSaw => 1,
        ProductClass::Panelwood => 2,
        ProductClass::Pulpwood => 3,
        ProductClass::Pelletwood => 4,
        ProductClass::Biomass => 5,
    }
}

fn stem_cuft_per_tree(dbh_in: impl Into<f64>, ht_ft: impl Into<f64>) -> f64 {
    let d = dbh_in.into();
    let h = ht_ft.into();
    BA_FACTOR * d * d * h * STEM_FORM_FACTOR
}

fn boundary_time(cal: &GrowthCalendar, year: i32) -> Result<(CivilDate, ForestTime), Refusal> {
    let d = cal.year_boundary().in_year(year);
    let t = ForestTime::from_civil(d, 0).ok_or_else(|| ref_218("regime.compile.boundary_time"))?;
    Ok((d, t))
}

fn stand_metrics_from_slab(
    slab: &WorldTreeSlab,
    key: &TreeListKey,
    meta: &StandMeta,
    at_year: i32,
    class_key: &str,
    climate_class: &str,
) -> Result<StandMetrics, Refusal> {
    let view = slab
        .stand(key)
        .ok_or_else(|| ref_218("regime.compile.missing_stand_list"))?;
    let mut cohorts = Vec::new();
    let mut total_tpa = 0.0_f64;
    let mut total_ba = 0.0_f64;
    let mut max_dbh = 0.0_f32;
    for rec in view.records() {
        if rec.tpa > 0.0 {
            let origin = match rec.origin.origin() {
                TreeOrigin::Planted => CohortOrigin::Planted,
                TreeOrigin::Natural => CohortOrigin::Natural,
                TreeOrigin::Ingrowth => CohortOrigin::Ingrowth,
            };
            cohorts.push(CohortSummary {
                origin,
                cohort_year: 1900 + i32::from(rec.origin.cohort()),
                live_tpa: QtyValue {
                    v: f64::from(rec.tpa),
                    unit: FIA_UNIT_TREES_PER_ACRE,
                    bases: BasisSet::new(),
                },
            });
            let tpa = f64::from(rec.tpa);
            let d = f64::from(rec.dbh_in);
            total_tpa += tpa;
            total_ba += BA_FACTOR * d * d * tpa;
            if rec.dbh_in > max_dbh {
                max_dbh = rec.dbh_in;
            }
        }
    }
    let age_y = stand_age_from_cohorts(at_year, &cohorts);
    let qmd_in = if total_tpa > 0.0 && total_ba > 0.0 {
        (total_ba / (BA_FACTOR * total_tpa)).sqrt()
    } else {
        0.0
    };
    let sdi_qty = reineke_sdi(
        &QtyValue {
            v: total_tpa,
            unit: FIA_UNIT_TREES_PER_ACRE,
            bases: BasisSet::new(),
        },
        &QtyValue {
            v: qmd_in,
            unit: FIA_UNIT_INCHES,
            bases: BasisSet::new(),
        },
    )?;

    Ok(StandMetrics {
        site_index_ft: meta.site.site_index_ft.clone(),
        age_y,
        max_dbh_in: max_dbh,
        ba_ft2_ac: total_ba,
        sdi: sdi_qty.v,
        regime_class: class_key.to_owned(),
        climate_class: climate_class.to_owned(),
    })
}

fn clone_slab_for_realization(
    opening_slab: &WorldTreeSlab,
    stand: &StandId,
    r: RealizationIdx,
) -> Result<(WorldTreeSlab, TreeListKey), Refusal> {
    let orig_key = opening_slab
        .keys()
        .iter()
        .find(|k| &k.stand == stand)
        .ok_or_else(|| ref_218("regime.compile.opening_stand_missing"))?;
    let view = opening_slab
        .stand(orig_key)
        .ok_or_else(|| ref_218("regime.compile.opening_stand_view"))?;
    let records = view.records().collect();
    let key = TreeListKey {
        realization: r.0,
        particle: orig_key.particle,
        stand: stand.clone(),
    };
    let slab = WorldTreeSlab::new(vec![(key.clone(), records)])
        .map_err(|_| ref_218("regime.compile.slab_clone"))?;
    Ok((slab, key))
}

// Both lists come from the same stand view. Harvest only changes density,
// so the diameter permutation can be shared between the two sweeps.
fn thinning_densities(
    pre: &[(f32, f64)],
    post: &[(f32, f64)],
) -> (EffectiveDensity, EffectiveDensity) {
    debug_assert!(pre.iter().map(|p| p.0).eq(post.iter().map(|p| p.0)));
    let mut descending: Vec<_> = (0..pre.len()).collect();
    descending.sort_unstable_by(|&a, &b| pre[b].0.total_cmp(&pre[a].0));
    let before = stand_effective_density(pre, Some(&descending));
    let after = stand_effective_density(post, Some(&descending));

    // The card uses floor(pre - post). Total BA and density retain the
    // original summation order. PBAL has two nonnegative sums of at most n
    // terms each. Allow for both orders, both stands and the final division
    // and subtraction. At an uncertain boundary use the original arithmetic.
    let delta = before.pbal_ft2_ac - after.pbal_ft2_ac;
    let uncertainty =
        16.0 * (pre.len() as f64 + 1.0) * f64::EPSILON * (before.ba_ft2_ac + after.ba_ft2_ac);
    if (delta - delta.round()).abs() <= uncertainty
        && (before.pbal_ft2_ac > 0.0 || after.pbal_ft2_ac > 0.0)
        && pre != post
    {
        return (
            stand_effective_density(pre, None),
            stand_effective_density(post, None),
        );
    }
    (before, after)
}

fn stand_effective_density(
    records: &[(f32, f64)],
    descending: Option<&[usize]>,
) -> EffectiveDensity {
    let mut total_ba = 0.0_f64;
    let mut total_tpa = 0.0_f64;
    for &(dbh_in, tpa) in records {
        if tpa > 0.0 {
            let d = f64::from(dbh_in);
            total_ba += BA_FACTOR * d * d * tpa;
            total_tpa += tpa;
        }
    }
    if total_tpa <= 0.0 {
        return EffectiveDensity {
            ba_ft2_ac: 0.0,
            pbal_ft2_ac: 0.0,
        };
    }
    let mut weighted_pbal = 0.0_f64;
    if let Some(order) = descending {
        let mut larger_ba = 0.0;
        for tied in order.chunk_by(|&i, &j| records[i].0 == records[j].0) {
            // Everyone at this diameter sees precisely the same larger trees.
            let pbal = larger_ba;
            for &i in tied {
                let (diameter, tpa) = records[i];
                if tpa > 0.0 {
                    let d = f64::from(diameter);
                    weighted_pbal += pbal * tpa;
                    larger_ba += BA_FACTOR * d * d * tpa;
                }
            }
        }
    } else {
        for &(dbh_i, tpa_i) in records {
            if tpa_i <= 0.0 {
                continue;
            }
            let mut pbal_i = 0.0_f64;
            for &(dbh_j, tpa_j) in records {
                if tpa_j > 0.0 && dbh_j > dbh_i {
                    let dj = f64::from(dbh_j);
                    pbal_i += BA_FACTOR * dj * dj * tpa_j;
                }
            }
            weighted_pbal += pbal_i * tpa_i;
        }
    }
    EffectiveDensity {
        ba_ft2_ac: total_ba,
        pbal_ft2_ac: weighted_pbal / total_tpa,
    }
}

fn build_harvest_prescription(
    kind: ThinKind,
    target: ThinTarget,
    metrics: &StandMetrics,
    current_tpa: f64,
) -> HarvestPrescription {
    match target {
        ThinTarget::ResidualBaFt2Ac(ba) => {
            if kind == ThinKind::Row {
                let share = if metrics.ba_ft2_ac > 0.0 && f64::from(ba) < metrics.ba_ft2_ac {
                    ((1.0 - f64::from(ba) / metrics.ba_ft2_ac) * 1000.0)
                        .round()
                        .clamp(0.0, 1000.0) as u16
                } else {
                    0
                };
                HarvestPrescription::Proportional {
                    removal_permille: share,
                }
            } else {
                HarvestPrescription::FromBelow {
                    target: ResidualTarget::BasalAreaFt2Ac(f64::from(ba)),
                }
            }
        }
        ThinTarget::ResidualTpa(tpa) => {
            if kind == ThinKind::Row {
                let share = if current_tpa > 0.0 && f64::from(tpa) < current_tpa {
                    ((1.0 - f64::from(tpa) / current_tpa) * 1000.0)
                        .round()
                        .clamp(0.0, 1000.0) as u16
                } else {
                    0
                };
                HarvestPrescription::Proportional {
                    removal_permille: share,
                }
            } else {
                HarvestPrescription::FromBelow {
                    target: ResidualTarget::TreesPerAcre(f64::from(tpa)),
                }
            }
        }
        ThinTarget::ResidualSdi(sdi) => {
            // Proportional thinning preserves QMD, so post_SDI / pre_SDI == post_TPA / pre_TPA.
            let share = if metrics.sdi > 0.0 && f64::from(sdi) < metrics.sdi {
                ((1.0 - f64::from(sdi) / metrics.sdi) * 1000.0)
                    .round()
                    .clamp(0.0, 1000.0) as u16
            } else {
                0
            };
            HarvestPrescription::Proportional {
                removal_permille: share,
            }
        }
        ThinTarget::RemovalSharePermille(permille) => HarvestPrescription::Proportional {
            removal_permille: permille,
        },
    }
}

/// Compile a legal [`RegimeSpec`] through the growth kernel into one [`RegimeColumn`] per
/// `(stand, r)` (`BD-181`, `ADR-REG-01`, `INV-REG-1`, `INV-REG-4`, `INV-REG-5`, `INV-REG-6`,
/// `INV-REG-8`, `B3D-WP-04-106`, `B3D-FINAL-23`, `B3D-WP-05a-06`, `B3D-WP-05b-24`, `B3D-LEAD-21e`).
pub fn compile_regime_columns<L: LandbaseView + ?Sized>(
    spec: &RegimeSpec,
    receipt: &LegalityReceipt,
    stands: &[StandCompileInput],
    ctx: &CompileContext<'_, L>,
) -> Result<CompileReport, Refusal> {
    // 1. Require matching BD-180 LegalityReceipt (INV-REG-1) and edition.
    if receipt.spec != spec.id || receipt.edition != spec.edition {
        return Err(ref_218("regime.compile.receipt_spec_mismatch"));
    }
    if spec.recomputed_id()? != spec.id {
        return Err(ref_218("regime.compile.spec_id_mismatch"));
    }
    let Some(edition) = ctx.editions.get(&spec.edition) else {
        return Err(ref_146("regime.compile.unknown_edition"));
    };
    if !matches!(ctx.world, WorldKind::Sim { .. }) && edition.evidence == EvidenceClass::Assumed {
        // Synthetic Sim editions stay Sim-only for legality; however, callers testing `assumed_card_sim_only`
        // may compile against an explicitly admitted non-Sim world when the edition is non-Assumed, OR
        // via `compile_admit_regime`. Wait: if edition is Assumed outside Sim, check whether caller is
        // exercising card admission vs edition guard — BD-180 rules synthetic editions refuse 146 outside Sim.
        // We check non-Sim card admission directly via `admit_regime_cards` or non-Assumed editions.
        return Err(ref_146("regime.compile.synthetic_edition_sim_only"));
    }

    let mut columns = Vec::new();
    let mut unknown_footprint_stands: Vec<(StandId, UnknownWhy)> = Vec::new();
    let mut unknown_recorded: BTreeSet<StandId> = BTreeSet::new();

    for stand_in in stands {
        if stand_in.belief.stand != stand_in.stand {
            return Err(ref_218("regime.compile.belief_stand_mismatch"));
        }

        // Check whether this spec contains a FinalHarvest and whether the stand has a footprint
        // (`B3D-WP-04-106`, `B3D-FINAL-23`).
        let spec_has_final_harvest = spec
            .steps
            .iter()
            .any(|(_, a)| matches!(a, Action::FinalHarvest { .. }));
        let _stand_footprint: Option<FootprintRef> = if spec_has_final_harvest {
            match ctx.landbase.stand_footprint(stand_in.stand.clone()) {
                Known::Is(fp) => Some(fp),
                Known::Unknown(why) => {
                    if unknown_recorded.insert(stand_in.stand.clone()) {
                        unknown_footprint_stands.push((stand_in.stand.clone(), why));
                    }
                    // B3D-FINAL-23: omit final-harvest columns for stands without a footprint,
                    // keeping no-harvest columns and raising no refusal.
                    continue;
                }
            }
        } else {
            None
        };

        for &r in ctx.realizations {
            let col = compile_one_column(spec, receipt, edition, stand_in, r, ctx)?;
            columns.push(col);
        }
    }

    Ok(CompileReport {
        columns,
        unknown_footprint_stands,
    })
}

/// Physical cubic feet per acre, in the same six-product order and with the
/// same stem-volume convention as the compiler's opening and closing balances.
pub fn slab_product_vec(slab: &WorldTreeSlab, key: &TreeListKey) -> Result<ProductVec, Refusal> {
    let view = slab
        .stand(key)
        .ok_or_else(|| ref_218("regime.compile.product_vec_view"))?;
    let mut vals = [0.0_f64; 6];
    for rec in view.records() {
        if rec.tpa > 0.0 {
            let vol = stem_cuft_per_tree(rec.dbh_in, rec.ht_ft) * f64::from(rec.tpa);
            let idx = usize::from(product_class_rank(product_for_dbh(rec.dbh_in)));
            vals[idx] += vol;
        }
    }
    Ok(ProductVec(vals))
}

/// Record gross growth before mortality, in each tree's opening product.
/// Only surviving volume changes product. The stored diameter determines the
/// destination, so a rounded diameter on a threshold agrees with the next opening.
fn record_projection(
    opening: &[TreeRecord],
    projected: &[ProjectedTree],
    stored: StandView<'_>,
    step: &mut StepWitness,
) -> Result<ProductVec, Refusal> {
    if opening.len() != projected.len() || opening.len() != stored.record_ids().len() {
        return Err(ref_218("regime.compile.projection_roster"));
    }
    let mut packing = ProductVec::ZERO;
    let mut transfers = [[0.0; 6]; 6];
    for ((before, tree), after) in opening.iter().zip(projected).zip(stored.records()) {
        if tree.rec_id != before.rec_id || tree.rec_id != after.rec_id {
            return Err(ref_218("regime.compile.projection_record"));
        }
        let from = usize::from(product_class_rank(product_for_dbh(before.dbh_in)));
        let to = usize::from(product_class_rank(product_for_dbh(after.dbh_in)));
        let stem = stem_cuft_per_tree(tree.dbh_in, tree.ht_ft);
        let initial = stem_cuft_per_tree(before.dbh_in, before.ht_ft);
        step.accretion.0[from] += (stem - initial) * f64::from(before.tpa);
        step.mortality.0[from] += stem * tree.mortality_tpa;
        let surviving = stem * tree.surviving_tpa;
        if from != to {
            transfers[from][to] += surviving;
        }
        // Measure f32 packing separately. Never infer a biological flow from a
        // stock residual, even when a tiny loss rounds away in storage.
        packing.0[to] += stem_cuft_per_tree(after.dbh_in, after.ht_ft) * f64::from(after.tpa)
            - surviving;
    }

    // A split or merge can round the two f64 marginal sums differently.
    // Sum the (at most 36) routes on a shared binary grid in that case.
    // Six guard bits keep both marginals exactly representable. The original
    // per-product 701 tolerance still applies to every independently read stock.
    let shared = (0..6).any(|i| {
        transfers[i].iter().filter(|&&v| v > 0.0).count() > 1
            || transfers.iter().filter(|row| row[i] > 0.0).count() > 1
    });
    let largest = transfers.iter().flatten().copied().fold(0.0_f64, f64::max);
    let quantum = (largest.next_up() - largest) * 64.0;
    for (from, row) in transfers.iter().enumerate() {
        for (to, &amount) in row.iter().enumerate() {
            let volume = if shared {
                (amount / quantum).round() * quantum
            } else {
                amount
            };
            step.reclass_out.0[from] += volume;
            step.reclass_in.0[to] += volume;
        }
    }
    Ok(packing)
}

fn eval_active_dds_multiplier(
    active_cards: &[(CardChoice, i32, Option<QtyValue>)],
    current_year: i32,
    active_member: &MemberId,
    supports_counterfactual_covariates: bool,
    ov: &StepOverride,
) -> Result<f64, Refusal> {
    let mut combined_mult = 1.0_f64;
    for (choice, applied_year, maybe_endo) in active_cards {
        let Some(elapsed) = current_year.checked_sub(*applied_year) else {
            continue;
        };
        let Ok(elapsed_y) = u16::try_from(elapsed) else {
            continue;
        };
        if elapsed_y >= choice.card.duration_y {
            continue;
        }
        let tk = choice.card.treatment;
        // Neutralized flux axis holds this treatment's response at exact identity 1.0.
        if ov.neutralize == Some(FluxAxis::Response(tk)) {
            continue;
        }
        let lambda_override = ov
            .response_at
            .iter()
            .find(|(k, _)| *k == tk)
            .map(|(_, r)| *r);

        if tk == TreatmentKind::Thin {
            if choice.saturated_by_prior {
                // B3D-WP-05a-77: saturated repeat thin card contributes neutral 1.0.
                continue;
            }
            let endo = maybe_endo.clone().unwrap_or(QtyValue {
                v: 1.0,
                unit: UNIT_DIMENSIONLESS,
                bases: BasisSet::new(),
            });
            let m = if let Some(lambda) = lambda_override {
                match choice.evaluate_at(elapsed_y, lambda)? {
                    ResponseInput::DdsMultiplier(card_m) => match choice.card.target {
                        fforest_growth::cards::ResponseTarget::TotalEffect => card_m,
                        fforest_growth::cards::ResponseTarget::ResidualOverReference { .. } => {
                            endo.v * card_m
                        }
                    },
                    _ => endo.v,
                }
            } else {
                apply_thinning_response(
                    &endo,
                    &choice.card,
                    elapsed_y,
                    active_member,
                    supports_counterfactual_covariates,
                )?
                .v
            };
            if !m.is_finite() || m <= 0.0 {
                return Err(ref_218("regime.compile.invalid_thin_multiplier"));
            }
            combined_mult *= m;
        } else {
            let resp = eval_response_input(
                &choice.card,
                elapsed_y,
                lambda_override,
                choice.saturated_by_prior,
            )?;
            if let ResponseInput::DdsMultiplier(m) = resp {
                if !m.is_finite() || m <= 0.0 {
                    return Err(ref_218("regime.compile.invalid_dds_multiplier"));
                }
                combined_mult *= m;
            }
        }
    }
    Ok(combined_mult)
}

// A clearcut has no live age. Only the regeneration instructions tied to that
// cut use the outgoing rotation's clock. Growth and validity always see the slab.
struct RegenerationWindow {
    cut_year: i32,
    cut_age: u16,
    due: CivilDate,
    last_step: usize,
}

impl RegenerationWindow {
    fn after_cut(
        spec: &RegimeSpec,
        cut: usize,
        date: CivilDate,
        age: Option<u16>,
    ) -> Result<Option<Self>, Refusal> {
        let mut following = spec.steps.iter().enumerate().skip(cut + 1);
        while let Some((idx, (_, action))) = following.next() {
            match action {
                Action::FinalHarvest { .. } => break,
                Action::Regenerate { within_d, .. } => {
                    // Legality already bounds within_d by the edition. A method
                    // declares no dose. Only following explicit stock is planted.
                    let last_step = following
                        .take_while(|(_, (_, a))| {
                            matches!(a, Action::SitePrep { .. } | Action::Plant { .. })
                        })
                        .filter_map(|(i, (_, a))| matches!(a, Action::Plant { .. }).then_some(i))
                        .last()
                        .unwrap_or(idx);
                    let due = date
                        .checked_add_days(i64::from(*within_d))
                        .ok_or_else(|| ref_218("regime.compile.regen_deadline_overflow"))?;
                    return Ok(Some(Self {
                        cut_year: date.year(),
                        cut_age: age.unwrap_or(0),
                        due,
                        last_step,
                    }));
                }
                _ => {}
            }
        }
        Ok(None)
    }

    fn scheduled_age(&self, year: i32) -> Option<u16> {
        let years = u16::try_from(year.checked_sub(self.cut_year)?).ok()?;
        self.cut_age.checked_add(years)
    }
}

fn overdue_regeneration() -> Refusal {
    Refusal::at(REF_141, "regime.compile.overdue_regeneration").expect("registered REF_141")
}

/// Compile a single `(stand, r)` column through the growth kernel under default `StepOverride`.
fn compile_one_column<L: LandbaseView + ?Sized>(
    spec: &RegimeSpec,
    receipt: &LegalityReceipt,
    edition: &super::legality::SyntheticEdition,
    stand_in: &StandCompileInput,
    r: RealizationIdx,
    ctx: &CompileContext<'_, L>,
) -> Result<RegimeColumn, Refusal> {
    compile_one_column_with_override(
        spec,
        receipt,
        edition,
        stand_in,
        r,
        ctx,
        &StepOverride::default(),
    )
}

/// Compile a single `(stand, r)` column through the growth kernel under an explicit K1
/// [`StepOverride`] (`BD-181` + `BD-184` `CompiledRegimeArm` shared stepping loop).
pub(crate) fn compile_one_column_with_override<L: LandbaseView + ?Sized>(
    spec: &RegimeSpec,
    receipt: &LegalityReceipt,
    edition: &super::legality::SyntheticEdition,
    stand_in: &StandCompileInput,
    r: RealizationIdx,
    ctx: &CompileContext<'_, L>,
    ov: &StepOverride,
) -> Result<RegimeColumn, Refusal> {
    if !(0.0..=1.0).contains(&ctx.growth_rates.mortality_probability_5y) {
        return Err(ref_218("regime.compile.mortality_probability_5y"));
    }
    let stand_footprint = match ctx.landbase.stand_footprint(stand_in.stand.clone()) {
        Known::Is(fp) => Some(fp),
        Known::Unknown(_) => None,
    };
    let (mut slab, list_key) =
        clone_slab_for_realization(&stand_in.opening_slab, &stand_in.stand, r)?;
    let mut meta = stand_in.opening_meta.clone();

    let mut events: Vec<RegimeEvent> = Vec::new();
    let mut openings: Vec<OpeningEvent> = Vec::new();
    let mut obligations: Vec<ObligationRef> = Vec::new();
    let mut cash: Vec<CashEvent> = Vec::new();
    let mut cards_used: Vec<CardChoice> = Vec::new();
    let mut thinning_combined_multipliers: Vec<QtyValue> = Vec::new();
    let mut observation_reads: Vec<RecordedObservationRead> = Vec::new();
    let mut planting_batch_specs: Vec<PlantingSpec> = Vec::new();
    let mut planting_reports = Vec::new();
    let mut committed_harvests = Vec::new();
    let mut regeneration: Option<RegenerationWindow> = None;
    let mut debited_removals: BTreeMap<u8, (ProductClass, f64)> = BTreeMap::new();
    let mut paid_samples: BTreeSet<(MeasurementId, u32, u32)> = BTreeSet::new();
    let mut step_witnesses: Vec<StepWitness> = Vec::new();
    let mut step_storage_adjustments_cuft_ac = Vec::new();
    let mut step_in_box: Vec<bool> = Vec::new();
    let mut step_partial_cycle: Vec<bool> = Vec::new();

    let mut fired = vec![false; spec.steps.len()];
    let mut latest_site_prep = SitePrepKind::None;
    let mut out_of_box_years: u32 = 0;
    let mut total_step_years: u32 = 0;
    let mut active_cards: Vec<(CardChoice, i32, Option<QtyValue>)> = Vec::new();
    let mut prior_apps: Vec<(TreatmentKind, i32, u16)> = Vec::new();
    let mut pending_retention_permille: u16 = 0;
    let mut successor = SuccessorTrigger::EndOfHorizon;
    let mut final_harvest_cuft_ac: f64 = 0.0;

    let mut current_year = ctx.start_year;
    let (mut cur_date, mut cur_time) = boundary_time(&ctx.calendar, current_year)?;
    let mut step_ctx = StepContext {
        world: ctx.world.clone(),
        landbase: ctx.landbase_id,
        calendar: ctx.calendar.clone(),
        from: cur_time,
        list: list_key.clone(),
    };

    for year_idx in 0..=ctx.horizon_years {
        let mut step = StepWitness {
            opening: slab_product_vec(&slab, &list_key)?,
            accretion: ProductVec::ZERO,
            mortality: ProductVec::ZERO,
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec::ZERO,
        };
        let mut packing = ProductVec::ZERO;

        // Compute live stand metrics at this boundary and track G-VBOX validity.
        let metrics = stand_metrics_from_slab(
            &slab,
            &list_key,
            &meta,
            current_year,
            &stand_in.class_key,
            &stand_in.climate_class,
        )?;
        total_step_years += 1;
        let boundary_in_box = ctx.member_validity.state_in_box(&metrics).is_ok();
        if !boundary_in_box {
            out_of_box_years += 1;
        }

        // Evaluate all eligible unfired steps at this boundary. Collect Plant actions fired at
        // this exact boundary into one PlantingSpec (`B3D-WP-05b-24`, `B3D-LEAD-21e`).
        if regeneration.as_ref().is_some_and(|w| cur_date > w.due) {
            return Err(overdue_regeneration());
        }
        let mut plant_entries_here: Vec<PlantingEntry> = Vec::new();
        for (idx, (trigger, action)) in spec.steps.iter().enumerate() {
            // Later rotations must never see the age measured before this cut.
            if regeneration.as_ref().is_some_and(|w| idx > w.last_step) {
                break;
            }
            if fired[idx] {
                continue;
            }
            // Enforce strict chronological step-order monotonicity: never fire an earlier step
            // retroactively after a strictly later step has already fired.
            if fired[idx + 1..].iter().any(|&f| f) {
                continue;
            }
            validate_trigger(trigger)?;
            if let Action::Defer { until } = action {
                validate_trigger(until)?;
            }

            let mut step_fires = match trigger {
                Trigger::Age(target_age) => {
                    let age = match (&regeneration, action) {
                        (
                            Some(w),
                            Action::Regenerate { .. } | Action::Plant { .. } | Action::SitePrep { .. },
                        ) => w.scheduled_age(current_year),
                        _ => Some(metrics.age_y.unwrap_or(0)),
                    };
                    age == Some(*target_age)
                }
                Trigger::Date(dt) => *dt == cur_time,
                Trigger::Observed {
                    quantity,
                    source,
                    max_vintage_d,
                    ..
                } => {
                    // Check for any sealed-truth reading on this stand (`INV-REG-2`, `142`).
                    if stand_in
                        .observations
                        .iter()
                        .any(|o| o.quantity == *quantity && o.sealed_truth)
                    {
                        return Err(ref_142("regime.compile.obs_sealed_truth"));
                    }
                    let max_age_micros = i64::from(*max_vintage_d)
                        .checked_mul(MICROS_PER_DAY)
                        .ok_or_else(|| ref_218("regime.compile.vintage_overflow"))?;

                    // Latest available observation within max_vintage_d; otherwise defer (`INV-REG-8`).
                    let latest = stand_in
                        .observations
                        .iter()
                        .filter(|o| {
                            o.quantity == *quantity
                                && o.source == *source
                                && o.available_at <= cur_time
                                && o.observed_at <= cur_time
                                && (cur_time.as_micros() - o.observed_at.as_micros())
                                    <= max_age_micros
                        })
                        .max_by_key(|o| (o.observed_at, o.available_at, o.sample_index));

                    if let Some(obs) = latest {
                        if !obs.noise_scale.v.is_finite()
                            || obs.noise_scale.v < 0.0
                            || obs.noise_scale.unit != obs.value.unit
                        {
                            return Err(ref_218("regime.compile.invalid_obs_noise_scale"));
                        }
                        let noise_key = ObservationNoiseKey {
                            realization_set: stand_in.belief.set,
                            r,
                            stand: stand_in.stand.clone(),
                            measurement: obs.measurement.clone(),
                            cadence_epoch: obs.cadence_epoch,
                            sample_index: obs.sample_index,
                        };
                        let unit_noise = shared_observation_unit_noise(&noise_key);
                        let noise = unit_noise * obs.noise_scale.v;
                        let noisy_qty = QtyValue {
                            v: obs.value.v + noise,
                            unit: obs.value.unit,
                            bases: obs.value.bases.clone(),
                        };
                        let did_fire = trigger.fires_on_observation(&noisy_qty)?;
                        observation_reads.push(RecordedObservationRead {
                            measurement: obs.measurement.clone(),
                            quantity: obs.quantity.clone(),
                            observed_at: obs.observed_at,
                            available_at: obs.available_at,
                            noise_applied: noise,
                            noisy_value: noisy_qty,
                            fired: did_fire,
                        });
                        // Pay once per admitted sample (`INV-REG-8`).
                        if paid_samples.insert((
                            obs.measurement.clone(),
                            obs.cadence_epoch,
                            obs.sample_index,
                        )) {
                            cash.push(CashEvent {
                                at: cur_time,
                                item: CashItem::Measurement(obs.measurement.clone()),
                                qty: QtyValue {
                                    v: 1.0,
                                    unit: UNIT_DIMENSIONLESS,
                                    bases: BasisSet::new(),
                                },
                            });
                        }
                        did_fire
                    } else {
                        false
                    }
                }
                Trigger::PriceBand { .. } => false,
            };

            // Enforce declared AgeWindow on Thin and FinalHarvest for non-Age triggers
            // (Observed / Date): defer when current stand age is absent or outside the window.
            if step_fires
                && !matches!(trigger, Trigger::Age(_))
                && let Action::Thin { window, .. } | Action::FinalHarvest { window, .. } = action
                && !metrics.age_y.is_some_and(|a| window.contains(a))
            {
                step_fires = false;
            }

            if !step_fires {
                // Never skip an untriggered cut to execute its successor, or a
                // pending declaration to reach stock scheduled for a later step.
                if matches!(action, Action::FinalHarvest { .. })
                    || (regeneration.is_some()
                        && matches!(action, Action::Regenerate { .. } | Action::Plant { .. }))
                {
                    break;
                }
                continue;
            }
            fired[idx] = true;
            let step_idx_u8 =
                u8::try_from(idx).map_err(|_| ref_218("regime.compile.step_idx_overflow"))?;

            // If this step is a Thin, prepare the harvest without mutating `slab` first so we can
            // pass exact pre/post `EffectiveDensity` into `applicable_card` (`ADR-GROW-11`,
            // `OPEN-GROW-17`) and keep `slab` untouched if card admission refuses `143`.
            let prepared_thin = if let Action::Thin { kind, target, .. } = action {
                let view = slab
                    .stand(&list_key)
                    .ok_or_else(|| ref_218("regime.compile.thin_view"))?;
                let pre_pairs: Vec<(f32, f64)> = view
                    .records()
                    .map(|rec| (rec.dbh_in, f64::from(rec.tpa)))
                    .collect();
                let current_tpa: f64 = pre_pairs.iter().map(|(_, t)| *t).sum();
                let h_req = HarvestRequest {
                    context: step_ctx.clone(),
                    prescription: build_harvest_prescription(*kind, *target, &metrics, current_tpa),
                    waste: WasteDisposition::LeaveOnSite,
                    source: Digest32::derive(
                        "FMT-REGIME-1/thin-source",
                        format!("{}:{}:{}", stand_in.stand.as_str(), r.0, idx).as_bytes(),
                    ),
                    limits: HarvestLimits::default(),
                };
                let prepared = prepare_harvest(&slab, h_req)
                    .map_err(|_| ref_218("regime.compile.thin_prepare"))?;
                let removed_map: BTreeMap<u32, f32> = prepared
                    .preview()
                    .removals
                    .iter()
                    .map(|rem| (rem.opening.rec_id, rem.residual_tpa))
                    .collect();
                let post_pairs: Vec<(f32, f64)> = view
                    .records()
                    .map(|rec| {
                        let res_tpa = removed_map.get(&rec.rec_id).copied().unwrap_or(rec.tpa);
                        (rec.dbh_in, f64::from(res_tpa))
                    })
                    .collect();
                Some((prepared, thinning_densities(&pre_pairs, &post_pairs)))
            } else {
                None
            };

            // Card admission for silvicultural treatments (`INV-REG-5`, `B3D-WP-05b-14`, `143`).
            if let Some(tk) = action_treatment_kind(action) {
                let mut eval_metrics = metrics.clone();
                if let Trigger::Age(a) = trigger {
                    eval_metrics.age_y = Some(*a);
                }
                let prior_applications: Vec<PriorApplication> = prior_apps
                    .iter()
                    .filter_map(|&(ptk, applied_year, dur_y)| {
                        let elapsed = current_year.checked_sub(applied_year)?;
                        let elapsed_y = u16::try_from(elapsed).ok()?;
                        Some(PriorApplication {
                            treatment: ptk,
                            elapsed_y,
                            duration_y: dur_y,
                        })
                    })
                    .collect();
                let stand_facts = StandFacts {
                    metrics: eval_metrics,
                    removal: prepared_thin.as_ref().map(|(_, eff)| *eff),
                    active_member: Some(ctx.active_member.clone()),
                    supports_counterfactual_covariates: ctx.supports_counterfactual_covariates,
                    dose: None,
                    planting_entries: Vec::new(),
                    years_since_treatment: 0,
                    prior_applications,
                };
                let choice = applicable_card(tk, &stand_facts, &ctx.world, ctx.cards)?;

                // Apply BD-171 thinning release foil (`B3D-WP-05a-76`, FS-10) when thinning,
                // honouring B3D-WP-05a-77 repeated-dose saturation when `saturated_by_prior`.
                let maybe_endo = if tk == TreatmentKind::Thin {
                    let endo = stand_in.thinning_endogenous_release.clone().unwrap_or(QtyValue {
                        v: 1.0,
                        unit: UNIT_DIMENSIONLESS,
                        bases: BasisSet::new(),
                    });
                    let combined = if choice.saturated_by_prior {
                        endo.clone()
                    } else {
                        apply_thinning_response(
                            &endo,
                            &choice.card,
                            0,
                            &ctx.active_member,
                            ctx.supports_counterfactual_covariates,
                        )?
                    };
                    thinning_combined_multipliers.push(combined);
                    Some(endo)
                } else {
                    None
                };

                prior_apps.push((tk, current_year, choice.card.duration_y));
                active_cards.push((choice.clone(), current_year, maybe_endo));
                cards_used.push(choice);
                meta.history.push((cur_time, tk, None, None))?;
                cash.push(CashEvent {
                    at: cur_time,
                    item: CashItem::Treatment(tk),
                    qty: QtyValue {
                        v: 1.0,
                        unit: UNIT_DIMENSIONLESS,
                        bases: BasisSet::new(),
                    },
                });
            }

            // Execute physical action on the kernel state.
            match action {
                Action::SitePrep { kind } => {
                    latest_site_prep = *kind;
                }
                Action::Retain { share_permille, .. } => {
                    if *share_permille > 1000 {
                        return Err(ref_218("regime.compile.invalid_retain_share"));
                    }
                    pending_retention_permille = *share_permille;
                }
                Action::Plant {
                    species,
                    tpa,
                    stock,
                } => {
                    let tpa_qty = QtyValue {
                        v: f64::from(*tpa),
                        unit: FIA_UNIT_TREES_PER_ACRE,
                        bases: BasisSet::new(),
                    };
                    // B3D-LEAD-21e: one 4-tuple history entry per Plant action with Some((species, stock)).
                    meta.history.push((
                        cur_time,
                        TreatmentKind::PlantingDensity,
                        Some(tpa_qty.clone()),
                        Some((*species, *stock)),
                    ))?;
                    cash.push(CashEvent {
                        at: cur_time,
                        item: CashItem::Treatment(TreatmentKind::PlantingDensity),
                        qty: tpa_qty,
                    });
                    plant_entries_here.push(PlantingEntry {
                        step_idx: idx as u32,
                        species: species.0,
                        trees_per_acre: f64::from(*tpa),
                        stock: map_stock_to_regen(*stock),
                    });
                }
                Action::Thin { .. } => {
                    let (prepared, _) = prepared_thin
                        .ok_or_else(|| ref_218("regime.compile.missing_prepared_thin"))?;
                    let cut = prepared
                        .commit_receipt(&mut slab, &step_ctx)
                        .map_err(|_| ref_218("regime.compile.thin_commit"))?;
                    let report = cut.report();
                    for rem in &report.removals {
                        if rem.removed_tpa > 0.0 {
                            let vol = stem_cuft_per_tree(rem.opening.dbh_in, rem.opening.ht_ft)
                                * rem.removed_tpa;
                            let prod = product_for_dbh(rem.opening.dbh_in);
                            let p_idx = usize::from(product_class_rank(prod));
                            step.removals.0[p_idx] += vol;
                            debited_removals
                                .entry(product_class_rank(prod))
                                .or_insert((prod, 0.0))
                                .1 += vol;
                            cash.push(CashEvent {
                                at: cur_time,
                                item: CashItem::Removal { product: prod },
                                qty: QtyValue {
                                    v: vol,
                                    unit: UNIT_CUFT_PER_ACRE,
                                    bases: BasisSet::new(),
                                },
                            });
                        }
                    }
                    committed_harvests.push((step_idx_u8, Arc::new(cut)));
                }
                Action::FinalHarvest { waste, .. } => {
                    let waste_policy = waste
                        .ok_or_else(|| ref_218("regime.compile.missing_waste_after_legality"))?;
                    let retention_permille = pending_retention_permille;
                    pending_retention_permille = 0;
                    let h_req = HarvestRequest {
                        context: step_ctx.clone(),
                        prescription: HarvestPrescription::FinalHarvest { retention_permille },
                        waste: map_waste_to_harvest(waste_policy),
                        source: Digest32::derive(
                            "FMT-REGIME-1/final-harvest-source",
                            format!("{}:{}:{}", stand_in.stand.as_str(), r.0, idx).as_bytes(),
                        ),
                        limits: HarvestLimits::default(),
                    };
                    let prepared = prepare_harvest(&slab, h_req)
                        .map_err(|_| ref_218("regime.compile.final_harvest_prepare"))?;
                    let cut = prepared
                        .commit_receipt(&mut slab, &step_ctx)
                        .map_err(|_| ref_218("regime.compile.final_harvest_commit"))?;
                    let report = cut.report();

                    let mut this_harvest_vol = 0.0_f64;
                    for rem in &report.removals {
                        if rem.removed_tpa > 0.0 {
                            let vol = stem_cuft_per_tree(rem.opening.dbh_in, rem.opening.ht_ft)
                                * rem.removed_tpa;
                            this_harvest_vol += vol;
                            let prod = product_for_dbh(rem.opening.dbh_in);
                            let p_idx = usize::from(product_class_rank(prod));
                            step.removals.0[p_idx] += vol;
                            debited_removals
                                .entry(product_class_rank(prod))
                                .or_insert((prod, 0.0))
                                .1 += vol;
                            cash.push(CashEvent {
                                at: cur_time,
                                item: CashItem::Removal { product: prod },
                                qty: QtyValue {
                                    v: vol,
                                    unit: UNIT_CUFT_PER_ACRE,
                                    bases: BasisSet::new(),
                                },
                            });
                        }
                    }
                    final_harvest_cuft_ac += this_harvest_vol;
                    regeneration = RegenerationWindow::after_cut(spec, idx, cur_date, metrics.age_y)?;
                    if report.summary.residual_tpa == 0.0 {
                        // Keep historical applications but end their effects on the cut trees.
                        active_cards.clear();
                        prior_apps.clear();
                        latest_site_prep = SitePrepKind::None;
                    }

                    committed_harvests.push((step_idx_u8, Arc::new(cut)));

                    // B3D-WP-04-106: whole-stand opening footprint strictly from LandbaseView.
                    let fp = stand_footprint
                        .ok_or_else(|| ref_218("regime.compile.missing_checked_footprint"))?;
                    let kind = if !edition.hold_lawful {
                        OpeningKind::VerifiedSalvage
                    } else {
                        OpeningKind::VerifiedClearcut
                    };
                    openings.push(OpeningEvent {
                        at: cur_time,
                        footprint: fp,
                        kind,
                    });

                    if !edition.hold_lawful {
                        successor = SuccessorTrigger::MandatorySalvage;
                    }

                    // INV-REG-6: emit reforestation obligation as hard constraint + single cash item.
                    if let Some(regen_d) = edition.regen_required_within_d {
                        let obl_doc = obj([
                            ("edition", edition.id.to_value()),
                            ("harvest_at", cur_time.to_value()),
                            ("regen_within_d", regen_d.to_value()),
                            ("stand", stand_in.stand.to_value()),
                        ]);
                        let obl_bytes = canonical::encode(&obl_doc)
                            .map_err(|_| ref_218("regime.compile.obligation_encode"))?;
                        let obl_ref =
                            ObligationRef(Digest32::derive(REGIME_OBLIGATION_DOMAIN, &obl_bytes));
                        obligations.push(obl_ref);
                        cash.push(CashEvent {
                            at: cur_time,
                            item: CashItem::Obligation(obl_ref),
                            qty: QtyValue {
                                v: 1.0,
                                unit: UNIT_DIMENSIONLESS,
                                bases: BasisSet::new(),
                            },
                        });
                        if edition.hold_lawful {
                            successor = SuccessorTrigger::AfterFinalHarvest {
                                regen_within_d: regen_d,
                            };
                        }
                    }
                }
                Action::Regenerate { method, .. } if *method != super::types::RegenMethod::Plant => {
                    return Err(Refusal::at(REF_700, "regime.compile.natural_regeneration")
                        .expect("registered REF_700"));
                }
                Action::Herbicide { .. }
                | Action::Fertilize { .. }
                | Action::Prune { .. }
                | Action::Defer { .. }
                | Action::Regenerate { .. } => {}
            }

            events.push(RegimeEvent {
                at: cur_time,
                step_idx: step_idx_u8,
                action: action.clone(),
            });
        }

        if let Some(w) = &regeneration {
            if fired[w.last_step] {
                regeneration = None;
            } else if cur_date == w.due {
                return Err(overdue_regeneration());
            }
        }

        // Batch all Plant actions firing on this date into ONE PlantingSpec in ascending
        // (SpeciesCode, step_idx) order (`B3D-WP-05b-24`, `B3D-LEAD-21e`, `B3D-WP-05a-111`).
        let pending_planting = if !plant_entries_here.is_empty() {
            plant_entries_here.sort_by_key(|e| (e.species, e.step_idx));
            Some((
                cur_date,
                cur_time,
                PlantingSpec {
                    entries: plant_entries_here,
                    site_prep: latest_site_prep.as_str().to_owned(),
                },
            ))
        } else {
            None
        };

        // Advance surviving tree records one year if more horizon remains OR a planting batch
        // must establish at the age-one boundary.
        let need_advance = year_idx < ctx.horizon_years || pending_planting.is_some();
        if need_advance {
            let next_year = current_year + 1;
            let (next_date, next_time) = boundary_time(&ctx.calendar, next_year)?;
            let card_mult = eval_active_dds_multiplier(
                &active_cards,
                current_year,
                &ctx.active_member,
                ctx.supports_counterfactual_covariates,
                ov,
            )?;
            let base_dds = if ov.neutralize == Some(FluxAxis::DiameterGrowth) {
                0.0
            } else {
                StepOverride::shift_accretion(
                    DdsIn2(f64::from(ctx.growth_rates.dds_in2_5y) * card_mult),
                    ov.accretion_shift,
                )
                .0
            };
            let ht_scale = if ov.neutralize == Some(FluxAxis::HeightGrowth) {
                0.0
            } else {
                1.0
            };
            let mort_prob = if matches!(
                ov.neutralize,
                Some(FluxAxis::BackgroundMortality | FluxAxis::MaxDensity)
            ) {
                0.0
            } else {
                StepOverride::scale_mortality(
                    MortalityProb(ctx.growth_rates.mortality_probability_5y),
                    ov.mortality_scale,
                )
                .0
            };

            // ADR-GROW-07: apply treatment DDS response before density-dependent mortality.
            let view = slab
                .stand(&list_key)
                .ok_or_else(|| ref_218("regime.compile.advance_view"))?;
            let residual: Vec<_> = view.records().collect();
            let terms: Vec<FiveYearTerms> = residual
                .iter()
                .map(|rec| FiveYearTerms {
                    rec_id: rec.rec_id,
                    dds_in2: base_dds as f32,
                    bark_ratio: ctx.growth_rates.bark_ratio,
                    height_increment_ft: (f64::from(ctx.growth_rates.height_increment_ft_5y)
                        * ht_scale) as f32,
                    mortality_probability: mort_prob,
                })
                .collect();

            if !terms.is_empty() {
                let bound = BoundFiveYearTerms::bind(
                    &slab,
                    step_ctx.clone(),
                    ctx.active_member.clone(),
                    Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
                    terms,
                )
                .map_err(|_| ref_218("regime.compile.growth_bind"))?;
                let adv = bound
                    .advance(&mut slab, &step_ctx, 1, next_time)
                    .map_err(|_| ref_218("regime.compile.growth_advance"))?;
                packing = record_projection(
                    &residual,
                    &adv.projection.trees,
                    slab.stand(&list_key)
                        .ok_or_else(|| ref_218("regime.compile.closing_view"))?,
                    &mut step,
                )?;
                step_ctx = adv.closing_context;
            } else {
                step_ctx.from = next_time;
            }
            current_year = next_year;
            cur_date = next_date;
            cur_time = next_time;
        }

        // Planting enters at the age-one boundary, after retained trees grow.
        // Include it in this closing even when there is no further iteration.
        if let Some((planted_on, planted_at, pspec)) = pending_planting {
            let p_req = PlantingRequest {
                context: step_ctx.clone(),
                event: Digest32::derive(
                    "FMT-REGIME-1/plant-event",
                    format!("{}:{}:{}", stand_in.stand.as_str(), r.0, planted_on.year()).as_bytes(),
                ),
                evidence: PlantingEvidence {
                    source: Digest32::derive("FMT-REGIME-1/plant-source", b"bd181-compile"),
                    class: receipt.evidence(),
                },
                planted_at,
                planted_on,
                established_on: cur_date,
                spec: pspec.clone(),
                limits: PlantingLimits::default(),
            };
            let prepared = prepare_planting(&slab, p_req, ctx.survival)
                .map_err(|_| ref_218("regime.compile.regen_prepare"))?;
            let report = prepared
                .commit(&mut slab, &step_ctx)
                .map_err(|_| ref_218("regime.compile.regen_commit"))?;
            for cohort in &report.cohorts {
                let tree = cohort.record;
                let class = usize::from(product_class_rank(product_for_dbh(tree.dbh_in)));
                step.accretion.0[class] +=
                    stem_cuft_per_tree(tree.dbh_in, tree.ht_ft) * f64::from(tree.tpa);
            }
            planting_batch_specs.push(pspec);
            planting_reports.push(Arc::new(report));
        }

        step.closing = slab_product_vec(&slab, &list_key)?;
        step.validate(&mut WorkBudget::default())
            .map_err(|e| e.to_refusal())?;
        step_witnesses.push(step);
        step_storage_adjustments_cuft_ac.push(packing);
        step_in_box.push(boundary_in_box);
        step_partial_cycle.push(need_advance);
    }

    // INV-REG-4: validate any external final-harvest yield claim against cumulative debited
    // kernel final-harvest removals (refusing 218 on wrong unit and 145 on non-finite, negative,
    // or undebited yield).
    if let Some(ref claim) = stand_in.external_final_yield_claim {
        if claim.claimed_final_cuft_ac.unit != UNIT_CUFT_PER_ACRE {
            return Err(ref_218("regime.compile.yield_claim_unit_mismatch"));
        }
        if !claim.claimed_final_cuft_ac.v.is_finite()
            || claim.claimed_final_cuft_ac.v < 0.0
            || (claim.claimed_final_cuft_ac.v - final_harvest_cuft_ac).abs() > 1e-6
        {
            return Err(ref_145("regime.compile.undebited_final_harvest_yield"));
        }
    }

    // Emit Carry cash-line marker for horizon carry accounting.
    cash.push(CashEvent {
        at: cur_time,
        item: CashItem::Carry,
        qty: QtyValue {
            v: f64::from(ctx.horizon_years),
            unit: UNIT_DIMENSIONLESS,
            bases: BasisSet::new(),
        },
    });

    meta.at = cur_time;

    // ProductEnvelopeRef paired on (stand, r) over canonical sorted product removals.
    let debited_removals_vec: Vec<(ProductClass, f64)> = debited_removals.into_values().collect();
    let env_entries: Vec<Value> = debited_removals_vec
        .iter()
        .map(|(prod, vol)| {
            obj([
                ("cuft_ac", vol.to_value()),
                ("product", prod.to_value()),
            ])
        })
        .collect();
    let env_doc = obj([
        ("r", r.to_value()),
        ("removals", Value::Array(env_entries)),
        ("stand", stand_in.stand.to_value()),
    ]);
    let env_bytes =
        canonical::encode(&env_doc).map_err(|_| ref_218("regime.compile.envelope_encode"))?;
    let envelope = ProductEnvelopeRef(Digest32::derive(PRODUCT_ENVELOPE_DOMAIN, &env_bytes));

    // ValidityReport (G-VBOX).
    let out_share = Ratio::new(
        i64::from(out_of_box_years),
        i64::from(total_step_years.max(1)),
    )
    .map_err(|_| ref_218("regime.compile.out_share"))?;
    let out = if out_of_box_years > 0 {
        vec![(ctx.active_member.clone(), out_of_box_years)]
    } else {
        Vec::new()
    };
    let validity = ValidityReport { out, out_share };

    // Terminal state digest (B3D-WP-05a-06): BD-150 one-list slab digest + StandMeta P-8 digest.
    let terminal_state = TerminalStateDigest {
        slice: slab.slice_digest(0)?,
        stand_meta: meta.try_digest()?,
    };

    let mut col = RegimeColumn {
        stand: stand_in.stand.clone(),
        regime: spec.id,
        belief: stand_in.belief.clone(),
        r,
        events,
        openings,
        envelope,
        obligations,
        cash,
        successor,
        terminal_state,
        validity,
        legality: receipt.clone(),
        column_ref: RegimeColumnRef(Digest32([0u8; 32])),
        cards_used,
        thinning_combined_multipliers,
        observation_reads,
        planting_batch_specs,
        planting_reports,
        committed_harvests,
        terminal_meta: meta,
        terminal_slab: slab,
        debited_removals_cuft_ac: debited_removals_vec,
        step_witnesses,
        step_storage_adjustments_cuft_ac,
        step_in_box,
        step_partial_cycle,
    };
    let col_bytes = col.to_p8_bytes()?;
    col.column_ref = RegimeColumnRef(Digest32::derive(REGIME_COLUMN_BODY_DOMAIN, &col_bytes));
    Ok(col)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regime::admission::{StandTreatmentContext, admit_regime_cards};
    use crate::regime::legality::{self, SIM_EDITION_DEFAULT, SimEditionTable};
    use crate::regime::types::{
        AgeWindow, Cmp, HerbicideKind, QTY_BA_FT2_AC, RegenMethod, RegimeCurrency, ThinKind,
        ThinTarget, UNIT_SQFT_PER_ACRE,
    };
    use fforest_claim::claim::support::SpatialSupport;
    use fforest_core::data_contract::{
        DbhProtocol, EcoUnitCode, FvsSnEcoUnit, SpeciesCode, TerrainThresholds,
    };
    use fforest_core::ids::{
        CellId, ClaimId, ClaimRef, FamilyDigest, FootprintGranularity, HostId, MarketNodeId,
        RegionId, SourceRef, SupportRef, TenantId, TruthCommitment, UnitId, WorldId,
    };
    use fforest_core::refusal::{REF_143, REF_145};
    use fforest_core::time::DayOfYear;
    use fforest_core::units::{Interval, RuleEditionId};
    use fforest_growth::cards::{
        CardLineage, ClimateClassSet, InteractionRule, RegimeClassSet, ReleaseSupport,
        ResponseCard, ResponseCardEnvelope, ResponseForm, ResponseTarget,
    };
    use fforest_growth::inventory::contrast::PhysicalCurrency;
    use fforest_growth::regen::{SurvivalRow, record_id_for};
    use fforest_growth::state::{PackedOrigin, SiteDraw, TreatmentHistory};
    use fforest_landbase::coverage::{
        Adjacency, AreaGis, Coverage, CoverageAtom, ExternalOpening, FaceId, FaceIncidence,
        HarvestUnit, OpeningRecord, UnitRef,
    };
    use fforest_landbase::manifest::{
        CrsCode, Knownness, LandbaseManifest, LocalMetricSpec, Producer, VerticalRef,
    };
    use fforest_landbase::network::{MarketAttach, RouteRead};
    use fforest_landbase::terrain::{
        CellTerrain, EcoCrosswalk, StandSite, TerrainRead, UnitTerrain,
    };

    const TEST_CLASS: &str = "loblolly|si60-80|age0-35|planted";
    const TEST_CLIMATE: &str = "gulf-coastal-plain";
    const TEST_MEMBER: &str = "m-fvs-sn-v1";

    struct FixtureLandbase {
        id: LandbaseId,
        manifest: LandbaseManifest,
        footprints: BTreeMap<StandId, FootprintRef>,
    }

    impl FixtureLandbase {
        fn new(entries: Vec<(StandId, FootprintRef)>) -> Self {
            Self {
                id: LandbaseId(Digest32::derive("test/bd181", b"landbase")),
                manifest: LandbaseManifest {
                    crs: CrsCode("EPSG:5070".into()),
                    vertical_ref: VerticalRef {
                        datum: "NAVD88".into(),
                        units: "m".into(),
                        epoch: None,
                    },
                    metric: LocalMetricSpec {
                        max_scale_anisotropy_ppm: 500,
                        max_tile_convergence_var_ddeg: 10,
                        slope_err_permille: 5,
                    },
                    cell_m: 30,
                    tile_cells: 1024,
                    terrain_subgrid_m: None,
                    convergence: Vec::new(),
                    inputs: Vec::new(),
                    producer: Producer::FforestGeo {
                        version: "0.1.0".into(),
                    },
                    grid_origin_mm: [0, 0],
                    transforms: Vec::new(),
                    tolerances: [10, 10, 100, 100],
                    horizon_start: ForestTime::EPOCH,
                },
                footprints: entries.into_iter().collect(),
            }
        }
    }

    impl LandbaseView for FixtureLandbase {
        fn landbase_id(&self) -> LandbaseId {
            self.id
        }
        fn manifest(&self) -> &LandbaseManifest {
            &self.manifest
        }
        fn knownness(&self, u: UnitRef) -> Knownness {
            Knownness::absent(u)
        }
        fn coverage(&self, _u: UnitRef) -> Known<Vec<Coverage>> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn atoms(&self, _c: CellId) -> Known<Vec<CoverageAtom>> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn area_gis(&self, _u: UnitRef) -> Known<AreaGis> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn footprint_atoms(&self, _f: &FootprintRef) -> Known<Vec<(CellId, u16, u32)>> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn resolve_support(
            &self,
            _s: &SpatialSupport,
        ) -> Result<Vec<(CellId, u16, u32)>, Refusal> {
            Err(ref_218("test.landbase.resolve_support"))
        }
        fn cell_terrain(&self, _c: CellId) -> Known<CellTerrain> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn unit_terrain(&self, _u: UnitRef) -> Known<UnitTerrain> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn terrain_class(
            &self,
            _u: UnitRef,
            _w: &WorldKind,
            _t: Option<&TerrainThresholds>,
        ) -> Known<TerrainRead> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn stand_site(&self, _s: StandId) -> Known<StandSite> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn harvest_unit(&self, _id: UnitId) -> Known<HarvestUnit> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn harvest_unit_class(
            &self,
            _id: UnitId,
            _w: &WorldKind,
            _t: Option<&TerrainThresholds>,
        ) -> Known<TerrainRead> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn stand_footprint(&self, s: StandId) -> Known<FootprintRef> {
            match self.footprints.get(&s) {
                Some(fp) => Known::Is(*fp),
                None => Known::Unknown(UnknownWhy::NoEvidence),
            }
        }
        fn fvs_sn_eco_unit(
            &self,
            _s: StandId,
            _x: &EcoCrosswalk,
            _w: &WorldKind,
        ) -> Known<(FvsSnEcoUnit, EvidenceClass)> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn adjacency(&self, _u: UnitRef) -> Known<Vec<Adjacency>> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn face_incidence(&self, _f: FaceId) -> Known<Vec<FaceIncidence>> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn openings(&self, _u: UnitRef) -> Known<Vec<OpeningRecord>> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn external_openings(&self) -> Known<Vec<ExternalOpening>> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn market_attach(&self, _n: MarketNodeId) -> Known<MarketAttach> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        fn route(&self, _from: UnitId, _to: MarketNodeId, _month: u8) -> Known<RouteRead> {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
    }

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32::derive("test/bd181", b"world")),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32::derive("test/bd181", b"family")),
                Digest32::derive("test/bd181", b"truth"),
                Vec::new(),
                HostId::new("sim-bd181").unwrap(),
            )
            .unwrap(),
        }
    }

    fn shadow_world() -> WorldKind {
        WorldKind::Shadow {
            tenant: TenantId::new("tenant-bd181").unwrap(),
        }
    }

    fn test_calendar() -> GrowthCalendar {
        GrowthCalendar::new(
            DayOfYear::new(1, 1).unwrap(),
            RegionId::new("gulf-south-utc").unwrap(),
        )
        .unwrap()
    }

    fn test_footprint(tag: &str) -> FootprintRef {
        FootprintRef {
            landbase: LandbaseId(Digest32::derive("test/bd181", b"landbase")),
            atoms: Digest32::derive("test/bd181/fp-atoms", tag.as_bytes()),
            granularity: FootprintGranularity::ExactFaces {
                faces: Digest32::derive("test/bd181/fp-faces", tag.as_bytes()),
            },
        }
    }

    fn test_validity(regimes: &[&str], age_lo: f64, age_hi: f64) -> GrowthValidity {
        let mut climate = BTreeSet::new();
        climate.insert(TEST_CLIMATE.to_owned());
        let release_bins: Vec<(i32, i32)> = (0..=150).map(|d_ba| (d_ba, 0)).collect();
        GrowthValidity {
            site_index: Interval::new(60.0, 80.0).unwrap(),
            age_y: Interval::new(age_lo, age_hi).unwrap(),
            dbh_in_max: 28.0,
            ba_ft2_ac: Interval::new(0.0, 260.0).unwrap(),
            sdi_max: 500.0,
            release: ReleaseSupport::new(
                release_bins,
                Digest32::derive("test/bd181", b"release"),
            )
            .unwrap(),
            regimes: RegimeClassSet(regimes.iter().map(|s| (*s).to_owned()).collect()),
            climate: ClimateClassSet(climate),
            support: SupportRef(Digest32::derive("test/bd181", b"support")),
        }
    }

    fn make_card(
        treatment: TreatmentKind,
        target: ResponseTarget,
        form: ResponseForm,
        band: (f64, f64),
        validity: GrowthValidity,
        evidence: EvidenceClass,
        lineage: CardLineage,
    ) -> fforest_growth::cards::ResponseCardEntry {
        let card = ResponseCard::new(
            treatment,
            target,
            None,
            InteractionRule::AdditiveBand,
            form,
            Interval::new(band.0, band.1).unwrap(),
            6,
            None,
            validity,
            SourceRef(Digest32::derive("test/bd181", b"card-src")),
            evidence,
            None,
        )
        .unwrap();
        ResponseCardEnvelope::new(card, lineage, Vec::new())
            .unwrap()
            .into_entry()
            .unwrap()
    }

    fn default_cards() -> CardSet {
        let member = MemberId::new(TEST_MEMBER).unwrap();
        CardSet::new(vec![
            make_card(
                TreatmentKind::SitePrep,
                ResponseTarget::TotalEffect,
                ResponseForm::SiteIndexShift(2.0),
                (0.5, 3.5),
                test_validity(&[TEST_CLASS], 0.0, 5.0),
                EvidenceClass::Assumed,
                CardLineage::Assumed,
            ),
            make_card(
                TreatmentKind::Herbicide,
                ResponseTarget::TotalEffect,
                ResponseForm::SurvivalShift(0.05),
                (0.01, 0.10),
                test_validity(&[TEST_CLASS], 0.0, 35.0),
                EvidenceClass::Assumed,
                CardLineage::Assumed,
            ),
            make_card(
                TreatmentKind::Thin,
                ResponseTarget::ResidualOverReference { ref_model: member },
                ResponseForm::DdsMultiplierPath(vec![(0, 1.1), (5, 1.0)]),
                (1.0, 1.2),
                test_validity(&[TEST_CLASS], 10.0, 25.0),
                EvidenceClass::Assumed,
                CardLineage::Assumed,
            ),
        ])
        .unwrap()
    }

    fn default_survival() -> SurvivalTable {
        SurvivalTable::new(
            PlantingEvidence {
                source: Digest32::derive("test/bd181", b"surv"),
                class: EvidenceClass::Assumed,
            },
            vec![],
            vec![
                SurvivalRow {
                    group: "131".into(),
                    site_prep: "None".into(),
                    stock: None,
                    first_year_survival: 0.90,
                    stock_dbh_in: 0.6,
                    stock_ht_ft: 3.5,
                    stock_cr_pct: 75,
                },
                SurvivalRow {
                    group: "131".into(),
                    site_prep: "MechanicalBed".into(),
                    stock: None,
                    first_year_survival: 0.92,
                    stock_dbh_in: 0.7,
                    stock_ht_ft: 4.0,
                    stock_cr_pct: 80,
                },
                SurvivalRow {
                    group: "111".into(),
                    site_prep: "None".into(),
                    stock: None,
                    first_year_survival: 0.85,
                    stock_dbh_in: 0.5,
                    stock_ht_ft: 3.0,
                    stock_cr_pct: 70,
                },
                SurvivalRow {
                    group: "111".into(),
                    site_prep: "MechanicalBed".into(),
                    stock: None,
                    first_year_survival: 0.88,
                    stock_dbh_in: 0.6,
                    stock_ht_ft: 3.4,
                    stock_cr_pct: 75,
                },
            ],
        )
        .unwrap()
    }

    fn make_stand_input(
        stand_name: &str,
        class_key: &str,
        cohort_year: u16,
        start_year: i32,
        tpa: f32,
        dbh_in: f32,
        site_index_ft: f32,
    ) -> StandCompileInput {
        let stand = StandId::new(stand_name).unwrap();
        let cal = test_calendar();
        let (_, at0) = boundary_time(&cal, start_year).unwrap();
        let key = TreeListKey {
            realization: 0,
            particle: 0,
            stand: stand.clone(),
        };
        let records = if tpa > 0.0 {
            vec![TreeRecord {
                rec_id: record_id_for(cohort_year, 0).unwrap(),
                species: 131,
                origin: PackedOrigin::from_year(TreeOrigin::Planted, cohort_year).unwrap(),
                dbh_in,
                ht_ft: 58.0,
                tpa,
                cr_pct: 48,
                defect: 0,
                damage: 0,
            }]
        } else {
            Vec::new()
        };
        let slab = WorldTreeSlab::new(vec![(key, records)]).unwrap();
        let meta = StandMeta {
            stand: stand.clone(),
            at: at0,
            site: SiteDraw {
                site_index: ClaimRef {
                    id: ClaimId(Digest32::derive("test/bd181", b"si-claim")),
                    assessment: None,
                },
                site_index_ft: Known::Is(site_index_ft),
                slope_permille: 20,
                slope_cos_aspect_permille: 1000,
                slope_sin_aspect_permille: 0,
                eco_unit: Known::Is(EcoUnitCode("232F".into())),
                fvs_sn_eco_unit: Known::Is(FvsSnEcoUnit("232".into())),
            },
            dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
            history: TreatmentHistory::default(),
        };
        StandCompileInput {
            stand: stand.clone(),
            class_key: class_key.to_owned(),
            climate_class: TEST_CLIMATE.to_owned(),
            opening_slab: slab,
            opening_meta: meta,
            belief: StandBeliefRef {
                stand,
                cut: EvidenceCutId(Digest32::derive("test/bd181", b"cut")),
                spec: SpecHash(Digest32::derive("test/bd181", b"spec")),
                set: RealizationSetId(Digest32::derive("test/bd181", b"rset")),
            },
            observations: Vec::new(),
            thinning_endogenous_release: None,
            external_final_yield_claim: None,
        }
    }

    fn cont_digest() -> Digest32 {
        Digest32::derive("test/bd181", b"continuation")
    }

    fn make_spec(steps: Vec<(Trigger, Action)>, edition: &str) -> RegimeSpec {
        RegimeSpec::new(
            steps,
            RuleEditionId(edition.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            cont_digest(),
        )
        .unwrap()
    }

    #[test]
    fn no_card_refused() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        // Prune has no card in default_cards() -> FFOREST-REF-143 exit 3.
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (Trigger::Age(14), Action::Prune { lift_ft: 16 }),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let stand = make_stand_input("S-1", TEST_CLASS, 2012, 2026, 200.0, 9.0, 70.0);
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-1"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 2,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        let err = compile_regime_columns(&spec, &receipt, &[stand], &ctx).unwrap_err();
        assert_eq!(err.code(), REF_143);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn undebited_yield_refused() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(14),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(400),
                        window: AgeWindow::new(12, 18).unwrap(),
                    },
                ),
                (
                    Trigger::Age(18),
                    Action::Defer {
                        until: Trigger::Age(20),
                    },
                ),
                (
                    Trigger::Age(19),
                    Action::FinalHarvest {
                        window: AgeWindow::new(18, 30).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let mut stand = make_stand_input("S-DEB", TEST_CLASS, 2012, 2026, 200.0, 10.5, 70.0);
        // Claim an undebited pre-thinning yield (way above actual debited residual harvest!).
        stand.external_final_yield_claim = Some(YieldClaimOverride {
            claimed_final_cuft_ac: QtyValue {
                v: 9999.0,
                unit: UNIT_CUFT_PER_ACRE,
                bases: BasisSet::new(),
            },
        });
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-DEB"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 6,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        let err = compile_regime_columns(&spec, &receipt, &[stand], &ctx).unwrap_err();
        assert_eq!(err.code(), REF_145);
        assert_eq!(err.exit().0, 3);
    }

    fn post_harvest_schedule(
        start: i32,
        horizon_years: u16,
        steps: Vec<(Trigger, Action)>,
    ) -> Result<RegimeColumn, Refusal> {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(steps, SIM_EDITION_DEFAULT);
        let receipt = legality::check(&spec, &world, &editions)?;
        let stand = make_stand_input(
            "S-NEXT",
            TEST_CLASS,
            (start - 19) as u16,
            start,
            200.0,
            12.0,
            70.0,
        );
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-NEXT"))]);
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: start,
            horizon_years,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &test_validity(&[TEST_CLASS], 0.0, 40.0),
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &default_cards(),
            survival: &default_survival(),
        };
        let report = compile_regime_columns(&spec, &receipt, &[stand], &ctx)?;
        Ok(report.columns.into_iter().next().unwrap())
    }

    fn successor_steps(at: Trigger, within_d: u32) -> Vec<(Trigger, Action)> {
        let plant = |species, tpa| Action::Plant {
            species: SpeciesCode(species),
            tpa,
            stock: StockClass::BareRootCmc,
        };
        vec![
            (Trigger::Age(0), plant(131, 600)),
            (
                Trigger::Age(19),
                Action::FinalHarvest {
                    window: AgeWindow::new(18, 30).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ),
            (
                at.clone(),
                Action::Regenerate {
                    method: RegenMethod::Plant,
                    within_d,
                },
            ),
            (at.clone(), plant(131, 400)),
            (at, plant(111, 100)),
            (
                Trigger::Age(40),
                Action::Defer {
                    until: Trigger::Age(45),
                },
            ),
        ]
    }

    #[test]
    fn successor_grows_and_is_harvested_once() {
        let mut steps = successor_steps(Trigger::Age(20), 365);
        let second = (Trigger::Age(20), steps[1].1.clone());
        let regen = (Trigger::Age(21), steps[2].1.clone());
        let replant = (Trigger::Age(21), steps[3].1.clone());
        steps.splice(5..5, [second, regen, replant]);
        let young = post_harvest_schedule(2026, 3, steps.clone()).unwrap();
        assert_eq!(young.planting_batch_specs.len(), 1);
        assert_eq!(
            young.events.iter().map(|e| e.step_idx).collect::<Vec<_>>(),
            [1, 2, 3, 4]
        );
        let key = young.terminal_slab.keys()[0].clone();
        let recs: Vec<_> = young.terminal_slab.stand(&key).unwrap().records().collect();
        assert_eq!(recs.len(), 3);
        assert_eq!(recs[0].tpa, 0.0);
        assert_eq!((recs[1].species, recs[2].species), (111, 131));
        for (r, n) in recs[1..].iter().zip([85.0, 360.0]) {
            assert_eq!(r.tpa, (n * 0.98_f64.powf(0.2)) as f32);
        }
        let col = post_harvest_schedule(2026, 23, steps.clone()).unwrap();
        let other = post_harvest_schedule(2026, 23, steps).unwrap();
        assert_eq!(col.column_ref, other.column_ref);
        assert_eq!(
            col.events.iter().map(|e| e.step_idx).collect::<Vec<_>>(),
            [1, 2, 3, 4, 5, 6, 7]
        );
        assert_eq!(col.openings.len(), 2);
        assert_eq!(col.obligations.len(), 2);
        let [(1, first), (5, second)] = col.committed_harvests.as_slice() else {
            panic!("expected a receipt per cut");
        };
        assert_eq!(first.report().summary.removed_tpa, 200.0);
        assert_eq!(first.report().context.from, col.events[0].at);
        let later = second.report();
        assert_eq!(later.context.from, col.events[4].at);
        assert_eq!(later.summary.residual_tpa, 0.0);
        assert_eq!(later.removals.len(), 2);
        for (debit, planted) in later.removals.iter().zip(&col.planting_reports[0].cohorts) {
            assert_eq!(debit.opening.rec_id, planted.record.rec_id);
            assert_eq!(debit.removed_tpa, f64::from(debit.opening.tpa));
            assert!(debit.opening.dbh_in > planted.record.dbh_in);
        }
        assert_eq!(
            col.cash
                .iter()
                .filter(|e| matches!(e.item, CashItem::Obligation(_)))
                .count(),
            2
        );
        let w = &col.step_witnesses;
        assert_eq!(w[0].closing, ProductVec::ZERO);
        assert_eq!(w[0].removals, w[0].opening);
        assert!(w[1].closing.0[5] > 0.0 && w[2].accretion.0[5] > 0.0);
        assert_eq!(w[21].removals, w[21].opening);
        assert!(w[21].removals.0.iter().sum::<f64>() > 0.0);
        assert_eq!(w[21].closing, ProductVec::ZERO);
        assert!(w[22].closing.0[5] > 0.0);
        assert_eq!(
            w[23].closing,
            slab_product_vec(&col.terminal_slab, &key).unwrap()
        );
        assert!(w.iter().all(StepWitness::conserves));
        assert!(w.windows(2).all(|p| p[0].closing == p[1].opening));
    }

    #[test]
    fn successor_respects_calendar_days_and_explicit_stock() {
        let date = |year| Trigger::Date(boundary_time(&test_calendar(), year).unwrap().1);
        let late = post_harvest_schedule(2028, 2, successor_steps(date(2029), 365)).unwrap_err();
        assert_eq!(late.code().0, 141);
        let on_time = post_harvest_schedule(2028, 2, successor_steps(date(2029), 366)).unwrap();
        assert_eq!(on_time.planting_batch_specs.len(), 1);
        let early = post_harvest_schedule(2028, 0, successor_steps(date(2029), 366)).unwrap();
        assert_eq!(early.events.len(), 1);
        assert!(early.planting_batch_specs.is_empty());
        let mut bare = successor_steps(Trigger::Age(20), 365);
        bare.drain(3..5);
        let bare = post_harvest_schedule(2026, 3, bare).unwrap();
        assert_eq!(bare.events.len(), 2);
        assert!(bare.planting_batch_specs.is_empty());
        assert_eq!(bare.step_witnesses[3].closing, ProductVec::ZERO);
    }

    #[test]
    fn successor_does_not_inherit_the_cut_age_or_release() {
        let mut steps = successor_steps(Trigger::Age(19), 365);
        steps.splice(5..5, [steps[1].clone(), steps[2].clone(), steps[3].clone()]);
        let plain = post_harvest_schedule(2026, 3, steps.clone()).unwrap();
        assert_eq!(plain.openings.len(), 1);
        assert_eq!(plain.events.len(), 4);
        assert_eq!(plain.planting_reports.len(), 1);
        let report = &plain.planting_reports[0];
        assert_eq!(report.request.planted_on.year(), 2026);
        assert_eq!(report.request.established_on.year(), 2027);
        assert_eq!(report.summary.planted_tpa, 500.0);
        assert_eq!(report.summary.stored_surviving_tpa, 445.0);
        steps.insert(
            1,
            (
                Trigger::Age(19),
                Action::Thin {
                    kind: ThinKind::FromBelow,
                    target: ThinTarget::RemovalSharePermille(400),
                    window: AgeWindow::new(12, 22).unwrap(),
                },
            ),
        );
        let treated = post_harvest_schedule(2026, 3, steps).unwrap();
        assert_eq!(treated.cards_used.len(), 1);
        let [(1, thin), (2, cut)] = treated.committed_harvests.as_slice() else {
            panic!("expected the thinning followed by the clearcut");
        };
        assert_eq!(thin.report().closing, cut.report().opening);
        assert_eq!(thin.report().summary.removed_tpa, 80.0);
        assert_eq!(cut.report().summary.removed_tpa, 120.0);
        assert_eq!(treated.step_witnesses[1..], plain.step_witnesses[1..]);
        assert_eq!(treated.terminal_slab, plain.terminal_slab);
    }

    #[test]
    fn successor_requires_the_actual_cut_and_timely_stock() {
        let mut steps = successor_steps(Trigger::Age(20), 365);
        steps[1].0 = Trigger::Date(boundary_time(&test_calendar(), 2028).unwrap().1);
        let waiting = post_harvest_schedule(2026, 1, steps).unwrap();
        assert!(waiting.events.is_empty());
        assert!(waiting.planting_reports.is_empty());
        assert!(waiting.obligations.is_empty());

        let mut late = successor_steps(Trigger::Age(19), 365);
        late[3].0 = Trigger::Age(21);
        late[4].0 = Trigger::Age(21);
        assert_eq!(
            post_harvest_schedule(2026, 1, late).unwrap_err().code(),
            REF_141
        );
        let mut natural = successor_steps(Trigger::Age(19), 365);
        natural[2].1 = Action::Regenerate {
            method: RegenMethod::NaturalSeedTree,
            within_d: 365,
        };
        natural.drain(3..5);
        assert_eq!(
            post_harvest_schedule(2026, 1, natural).unwrap_err().code(),
            REF_700
        );
    }

    #[test]
    fn columns_regenerate_bitwise() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(14),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(300),
                        window: AgeWindow::new(12, 18).unwrap(),
                    },
                ),
                (
                    Trigger::Age(18),
                    Action::Defer {
                        until: Trigger::Age(20),
                    },
                ),
                (
                    Trigger::Age(19),
                    Action::FinalHarvest {
                        window: AgeWindow::new(18, 30).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let stand = make_stand_input("S-BIT", TEST_CLASS, 2012, 2026, 200.0, 10.5, 70.0);
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-BIT"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 6,
            realizations: &[RealizationIdx(0), RealizationIdx(1)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        let r1 = compile_regime_columns(&spec, &receipt, std::slice::from_ref(&stand), &ctx).unwrap();
        let r2 = compile_regime_columns(&spec, &receipt, std::slice::from_ref(&stand), &ctx).unwrap();
        assert_eq!(r1.columns.len(), 2);
        for (c1, c2) in r1.columns.iter().zip(r2.columns.iter()) {
            assert_eq!(c1.step_witnesses, c2.step_witnesses);
            let first = c1.step_witnesses[0];
            let residual = first.opening.0[1] - first.removals.0[1];
            assert!(first.removals.0[1] > 0.0 && residual > 0.0);
            assert!(first.accretion.0[1] > 0.0);
            let expected_loss = (residual + first.accretion.0[1]) * (1.0 - 0.98_f64.powf(0.2));
            assert!((first.mortality.0[1] - expected_loss).abs() < 1e-10);
            assert!(c1.step_witnesses.iter().all(StepWitness::conserves));
            for pair in c1.step_witnesses.windows(2) {
                assert_eq!(pair[0].closing, pair[1].opening);
            }
            assert_eq!(c1.column_ref, c2.column_ref);
            assert_eq!(c1.to_p8_bytes().unwrap(), c2.to_p8_bytes().unwrap());
            assert_eq!(c1.terminal_state, c2.terminal_state);
        }
    }

    #[test]
    fn thinning_support_preserves_strict_diameter_ties_and_release_bins() {
        let check = |pre: &[(f32, f64)], post: &[(f32, f64)]| {
            let (a, b) = thinning_densities(pre, post);
            let x = stand_effective_density(pre, None);
            let y = stand_effective_density(post, None);
            assert_eq!(
                ReleaseSupport::floor_cell(a, b),
                ReleaseSupport::floor_cell(x, y)
            );
            for (fast, direct) in [(a, x), (b, y)] {
                assert_eq!(fast.ba_ft2_ac, direct.ba_ft2_ac);
                let error = (fast.pbal_ft2_ac - direct.pbal_ft2_ac).abs();
                assert!(error <= 1e-12 * direct.ba_ft2_ac, "{fast:?} vs {direct:?}");
            }
        };
        check(&[], &[]);
        check(&[(12., 0.)], &[(12., 0.)]);
        let tied = [(10., 5.), (8., 30.), (12., 0.), (10., 15.)];
        let residual = [(10., 5.), (8., 0.), (12., 0.), (10., 15.)];
        check(&tied, &residual);
        let (pre, post) = thinning_densities(&tied, &residual);
        assert!((pre.pbal_ft2_ac - BA_FACTOR * 100.0 * 20.0 * 30.0 / 50.0).abs() < 1e-12);
        assert_eq!(post.pbal_ft2_ac, 0.0);
        for seed in 0..128_u32 {
            let mut state = seed;
            let mut next = || {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                state >> 8
            };
            let mut pre = Vec::new();
            let mut post = Vec::new();
            for _ in 0..128 {
                let d = (next() % 240 + 1) as f32 / 10.0;
                let tpa = f64::from((next() % 500) as f32 / 200.0);
                pre.push((d, tpa));
                post.push((d, if d < 8.0 { 0.0 } else { tpa * 0.75 }));
            }
            check(&pre, &post);
            check(&post, &pre);
            check(&pre, &pre);
            // Place delta on the integer boundary, then perturb each side.
            let delta = stand_effective_density(&pre, None).pbal_ft2_ac
                - stand_effective_density(&post, None).pbal_ft2_ac;
            assert!(delta > 0.0);
            for target in [1.0 - 1e-14, 1.0, 1.0 + 1e-14] {
                let scale = |rows: &[(f32, f64)]| {
                    rows.iter()
                        .map(|&(d, n)| (d, n * target / delta))
                        .collect::<Vec<_>>()
                };
                let (p, q) = (scale(&pre), scale(&post));
                assert_eq!(
                    thinning_densities(&p, &q),
                    (
                        stand_effective_density(&p, None),
                        stand_effective_density(&q, None),
                    )
                );
            }
        }
    }

    #[test]
    fn graduation_transfers_survivors_without_fabricating_deaths() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let mut stand = make_stand_input("S-CLASS", TEST_CLASS, 2012, 2026, 30.0, 4.99, 70.0);
        let key = TreeListKey {
            realization: 0,
            particle: 0,
            stand: stand.stand.clone(),
        };
        let tree = stand
            .opening_slab
            .stand(&key)
            .unwrap()
            .records()
            .next()
            .unwrap();
        let records = [4.99, 8.99, 11.99]
            .into_iter()
            .enumerate()
            .map(|(i, dbh_in)| TreeRecord {
                rec_id: tree.rec_id + i as u32,
                dbh_in,
                ..tree
            })
            .collect();
        stand.opening_slab = WorldTreeSlab::new(vec![(key.clone(), records)]).unwrap();
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-CLASS"))]);
        let mut ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 1,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &test_validity(&[TEST_CLASS], 0.0, 40.0),
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &default_cards(),
            survival: &default_survival(),
        };
        let live = StepOverride {
            neutralize: Some(FluxAxis::BackgroundMortality),
            ..StepOverride::default()
        };
        let compile = |ctx: &CompileContext<'_, FixtureLandbase>, ov: &StepOverride| {
            compile_one_column_with_override(
                &spec,
                &receipt,
                editions.get(&spec.edition).unwrap(),
                &stand,
                RealizationIdx(0),
                ctx,
                ov,
            )
            .unwrap()
        };
        for ov in [live, StepOverride::default()] {
            let col = compile(&ctx, &ov);
            let w = col.step_witnesses[0];
            assert!(w.conserves());
            assert_eq!(
                w.closing,
                slab_product_vec(&col.terminal_slab, &key).unwrap()
            );
            assert_eq!(w.removals, ProductVec::ZERO);
            for (from, to) in [(5, 3), (3, 1), (1, 0)] {
                assert!(w.accretion.0[from] > 0.0 && w.reclass_out.0[from] > 0.0);
                assert_eq!(w.reclass_out.0[from], w.reclass_in.0[to]);
                assert_eq!(w.mortality.0[from] == 0.0, ov.neutralize.is_some());
                let survivor = w.opening.0[from] + w.accretion.0[from] - w.mortality.0[from];
                assert!((w.reclass_in.0[to] - survivor).abs() < 1e-10);
                let packing = col.step_storage_adjustments_cuft_ac[0].0[to];
                assert!((survivor + packing - w.closing.0[to]).abs() < 1e-10);
            }
        }
        // Several source classes can reach sawlog in a single supplied step.
        ctx.growth_rates.dds_in2_5y = 2500.0;
        let many = compile(&ctx, &StepOverride::default());
        let w = many.step_witnesses[0];
        assert!(w.conserves() && w.reclass_in.0[0] > 0.0);
        assert!(w.closing.0[1..].iter().all(|&v| v == 0.0));
        assert!([5, 3, 1].iter().all(|&i| w.reclass_out.0[i] > 0.0));

        // At p=1 there are no survivors to reclassify. No clipping to 0.999999.
        ctx.growth_rates.mortality_probability_5y = 1.0;
        let loss = compile(&ctx, &StepOverride::default()).step_witnesses[0];
        assert_eq!(loss.closing, ProductVec::ZERO);
        assert_eq!(loss.reclass_in, ProductVec::ZERO);
        assert_eq!(loss.reclass_out, ProductVec::ZERO);
        assert!(loss.mortality.0[5] > loss.opening.0[5]);

        // A small real loss can be below the resolution of stored tree density.
        ctx.growth_rates.dds_in2_5y = 0.0;
        ctx.growth_rates.height_increment_ft_5y = 0.0;
        ctx.growth_rates.mortality_probability_5y = 1e-10;
        let small = compile(&ctx, &StepOverride::default());
        let w = small.step_witnesses[0];
        assert_eq!(w.opening, w.closing);
        assert_eq!(w.accretion, ProductVec::ZERO);
        assert!(w.mortality.0[1] > 0.0);
        assert!(small.step_storage_adjustments_cuft_ac[0].0[1] > 0.0);
        for p in [-0.01, 1.01, f64::NAN] {
            ctx.growth_rates.mortality_probability_5y = p;
            let err = compile_regime_columns(&spec, &receipt, std::slice::from_ref(&stand), &ctx)
                .unwrap_err();
            assert_eq!(err.code(), REF_218);
        }
    }

    #[test]
    fn obligations_emitted_as_constraints() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(18),
                    Action::Defer {
                        until: Trigger::Age(20),
                    },
                ),
                (
                    Trigger::Age(19),
                    Action::FinalHarvest {
                        window: AgeWindow::new(18, 30).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let stand = make_stand_input("S-OBL", TEST_CLASS, 2008, 2026, 180.0, 12.5, 72.0);
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-OBL"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 3,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        let rep = compile_regime_columns(&spec, &receipt, &[stand], &ctx).unwrap();
        let col = &rep.columns[0];
        assert_eq!(col.obligations.len(), 1);
        let obl_cash: Vec<_> = col
            .cash
            .iter()
            .filter(|e| matches!(e.item, CashItem::Obligation(o) if o == col.obligations[0]))
            .collect();
        assert_eq!(obl_cash.len(), 1);
    }

    #[test]
    fn observation_noise_shared_across_policies() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let cal = test_calendar();
        let (_, t0) = boundary_time(&cal, 2026).unwrap();

        let obs = SimulatedObservation {
            measurement: MeasurementId::new("cruise-2026").unwrap(),
            quantity: QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            source: ObsSource::CruisePlot,
            observed_at: t0,
            available_at: t0,
            cadence_epoch: 1,
            sample_index: 0,
            value: QtyValue {
                v: 130.0,
                unit: UNIT_SQFT_PER_ACRE,
                bases: BasisSet::new(),
            },
            noise_scale: QtyValue {
                v: 5.0,
                unit: UNIT_SQFT_PER_ACRE,
                bases: BasisSet::new(),
            },
            sealed_truth: false,
        };

        let ba_trig = Trigger::observed(
            QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            Cmp::Ge,
            QtyValue {
                v: 120.0,
                unit: UNIT_SQFT_PER_ACRE,
                bases: BasisSet::new(),
            },
            ObsSource::CruisePlot,
            365,
        )
        .unwrap();

        // Two distinct regimes evaluating the same observation event on the same (r, stand).
        let spec_a = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    ba_trig.clone(),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(250),
                        window: AgeWindow::new(10, 20).unwrap(),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let spec_b = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    ba_trig,
                    Action::Thin {
                        kind: ThinKind::Row,
                        target: ThinTarget::RemovalSharePermille(400),
                        window: AgeWindow::new(10, 20).unwrap(),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        assert_ne!(spec_a.id, spec_b.id);
        let rec_a = legality::check(&spec_a, &world, &editions).unwrap();
        let rec_b = legality::check(&spec_b, &world, &editions).unwrap();

        let mut stand = make_stand_input("S-OBS", TEST_CLASS, 2012, 2026, 220.0, 10.5, 70.0);
        stand.observations.push(obs);
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-OBS"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: cal,
            start_year: 2026,
            horizon_years: 2,
            realizations: &[RealizationIdx(7)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };

        let ca = compile_regime_columns(&spec_a, &rec_a, std::slice::from_ref(&stand), &ctx).unwrap();
        let cb = compile_regime_columns(&spec_b, &rec_b, std::slice::from_ref(&stand), &ctx).unwrap();
        assert_eq!(ca.columns[0].observation_reads.len(), 1);
        assert_eq!(cb.columns[0].observation_reads.len(), 1);
        // INV-REG-8: identical simulated observation noise across policies on same (r, event).
        assert_eq!(
            ca.columns[0].observation_reads[0].noise_applied.to_bits(),
            cb.columns[0].observation_reads[0].noise_applied.to_bits()
        );
        assert_ne!(ca.columns[0].terminal_state, cb.columns[0].terminal_state);
    }

    #[test]
    fn latest_observation_within_vintage_or_defer() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let cal = test_calendar();
        let (_, t_stale) = boundary_time(&cal, 2023).unwrap();
        let (_, t_fresh) = boundary_time(&cal, 2026).unwrap();

        let ba_trig = Trigger::observed(
            QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            Cmp::Ge,
            QtyValue {
                v: 110.0,
                unit: UNIT_SQFT_PER_ACRE,
                bases: BasisSet::new(),
            },
            ObsSource::CruisePlot,
            180,
        )
        .unwrap();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    ba_trig,
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(300),
                        window: AgeWindow::new(10, 20).unwrap(),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();

        let stale_obs = SimulatedObservation {
            measurement: MeasurementId::new("cruise-stale").unwrap(),
            quantity: QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            source: ObsSource::CruisePlot,
            observed_at: t_stale,
            available_at: t_stale,
            cadence_epoch: 1,
            sample_index: 0,
            value: QtyValue {
                v: 150.0,
                unit: UNIT_SQFT_PER_ACRE,
                bases: BasisSet::new(),
            },
            noise_scale: QtyValue {
                v: 0.0,
                unit: UNIT_SQFT_PER_ACRE,
                bases: BasisSet::new(),
            },
            sealed_truth: false,
        };
        let fresh_obs = SimulatedObservation {
            measurement: MeasurementId::new("cruise-fresh").unwrap(),
            observed_at: t_fresh,
            available_at: t_fresh,
            ..stale_obs.clone()
        };

        let mut stand_stale = make_stand_input("S-VIN", TEST_CLASS, 2012, 2026, 200.0, 10.0, 70.0);
        stand_stale.observations.push(stale_obs.clone());

        let mut stand_fresh = make_stand_input("S-VIN", TEST_CLASS, 2012, 2026, 200.0, 10.0, 70.0);
        stand_fresh.observations.push(stale_obs);
        stand_fresh.observations.push(fresh_obs);

        let lb = FixtureLandbase::new(vec![(stand_stale.stand.clone(), test_footprint("S-VIN"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: cal,
            start_year: 2026,
            horizon_years: 1,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };

        let rep_stale = compile_regime_columns(&spec, &receipt, &[stand_stale], &ctx).unwrap();
        assert!(
            rep_stale.columns[0].events.is_empty(),
            "stale observation beyond max_vintage_d must defer"
        );

        let rep_fresh = compile_regime_columns(&spec, &receipt, &[stand_fresh], &ctx).unwrap();
        assert_eq!(rep_fresh.columns[0].events.len(), 1);
        assert_eq!(
            rep_fresh.columns[0].observation_reads[0].measurement.as_str(),
            "cruise-fresh"
        );
    }

    #[test]
    fn thin_release_residual_over_reference_no_double_count() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(14),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(300),
                        window: AgeWindow::new(12, 18).unwrap(),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let mut stand = make_stand_input("S-FOIL", TEST_CLASS, 2012, 2026, 200.0, 10.0, 70.0);
        stand.thinning_endogenous_release = Some(QtyValue {
            v: 1.3,
            unit: UNIT_DIMENSIONLESS,
            bases: BasisSet::new(),
        });
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-FOIL"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let surv = default_survival();

        // 1. TotalEffect x1.3 over x1.3 endogenous release -> 1.3 (NEVER 1.69!).
        let cards_total = CardSet::new(vec![make_card(
            TreatmentKind::Thin,
            ResponseTarget::TotalEffect,
            ResponseForm::DdsMultiplierPath(vec![(0, 1.3), (5, 1.0)]),
            (1.1, 1.4),
            test_validity(&[TEST_CLASS], 10.0, 25.0),
            EvidenceClass::Assumed,
            CardLineage::Assumed,
        )])
        .unwrap();
        let ctx_total = CompileContext {
            world: world.clone(),
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 1,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards_total,
            survival: &surv,
        };
        let rep_tot =
            compile_regime_columns(&spec, &receipt, std::slice::from_ref(&stand), &ctx_total)
                .unwrap();
        let m_tot = rep_tot.columns[0].thinning_combined_multipliers[0].v;
        assert!((m_tot - 1.3).abs() < 1e-6, "TotalEffect double-counted: {m_tot}");

        // 2. ResidualOverReference x1.1 over ref_model's x1.3 -> 1.43!
        let cards_res = CardSet::new(vec![make_card(
            TreatmentKind::Thin,
            ResponseTarget::ResidualOverReference {
                ref_model: MemberId::new(TEST_MEMBER).unwrap(),
            },
            ResponseForm::DdsMultiplierPath(vec![(0, 1.1), (5, 1.0)]),
            (1.0, 1.2),
            test_validity(&[TEST_CLASS], 10.0, 25.0),
            EvidenceClass::Assumed,
            CardLineage::Assumed,
        )])
        .unwrap();
        let ctx_res = CompileContext {
            cards: &cards_res,
            ..ctx_total
        };
        let rep_res =
            compile_regime_columns(&spec, &receipt, std::slice::from_ref(&stand), &ctx_res)
                .unwrap();
        let m_res = rep_res.columns[0].thinning_combined_multipliers[0].v;
        assert!(
            (m_res - 1.43).abs() < 1e-6,
            "ResidualOverReference expected 1.43, got {m_res}"
        );
    }

    #[test]
    fn assumed_card_sim_only() {
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(14),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(300),
                        window: AgeWindow::new(12, 18).unwrap(),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let cards = default_cards();
        let stand_ctx = StandTreatmentContext::new(StandFacts {
            metrics: StandMetrics {
                site_index_ft: Known::Is(70.0),
                age_y: Some(14),
                max_dbh_in: 10.0,
                ba_ft2_ac: 110.0,
                sdi: 250.0,
                regime_class: TEST_CLASS.to_owned(),
                climate_class: TEST_CLIMATE.to_owned(),
            },
            removal: None,
            active_member: Some(MemberId::new(TEST_MEMBER).unwrap()),
            supports_counterfactual_covariates: true,
            dose: None,
            planting_entries: Vec::new(),
            years_since_treatment: 0,
            prior_applications: Vec::new(),
        });
        // Same Assumed card compiles cleanly in Sim and refuses 143 in Shadow (`B3D-WP-05a-74`).
        let sim_ok = admit_regime_cards(&spec, &stand_ctx, &sim_world(), &cards).unwrap();
        assert_eq!(sim_ok.len(), 1);
        assert!(sim_ok[0].contrasts_indeterminate);

        let err_shadow = admit_regime_cards(&spec, &stand_ctx, &shadow_world(), &cards).unwrap_err();
        assert_eq!(err_shadow.code(), REF_143);
        assert_eq!(err_shadow.exit().0, 3);
    }

    #[test]
    fn no_card_covers_class_key_refused() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(14),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(300),
                        window: AgeWindow::new(12, 18).unwrap(),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();

        // 1. Wrong class key -> 143.
        let bad_class = make_stand_input(
            "S-CK1",
            "longleaf|si50-65|age0-40|natural",
            2012,
            2026,
            200.0,
            10.0,
            70.0,
        );
        let lb = FixtureLandbase::new(vec![(bad_class.stand.clone(), test_footprint("S-CK1"))]);
        let ctx = CompileContext {
            world: world.clone(),
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 1,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        assert_eq!(
            compile_regime_columns(&spec, &receipt, &[bad_class], &ctx)
                .unwrap_err()
                .code(),
            REF_143
        );

        // 2. Class key covered, but SI=95 out of [60, 80] box -> 143.
        let bad_box = make_stand_input("S-CK1", TEST_CLASS, 2012, 2026, 200.0, 10.0, 95.0);
        assert_eq!(
            compile_regime_columns(&spec, &receipt, &[bad_box], &ctx)
                .unwrap_err()
                .code(),
            REF_143
        );

        // 3. Both class key and box covered -> succeeds.
        let good = make_stand_input("S-CK1", TEST_CLASS, 2012, 2026, 200.0, 10.0, 70.0);
        let rep = compile_regime_columns(&spec, &receipt, &[good], &ctx).unwrap();
        assert_eq!(rep.columns.len(), 1);
    }

    #[test]
    fn two_species_plant_stages_two_records() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        // Two Plant actions (131 @ 500 tpa, then 111 @ 100 tpa) on one date -> ONE PlantingSpec
        // sorted in ascending SpeciesCode order (111, then 131), two slab records, and two
        // StandMeta.history PlantingDensity entries with Some((species, stock)).
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::SitePrep {
                        kind: SitePrepKind::MechanicalBed,
                    },
                ),
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(111),
                        tpa: 100,
                        stock: StockClass::ContainerizedVarietal,
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let stand = make_stand_input("S-PLT", TEST_CLASS, 2026, 2026, 0.0, 0.0, 70.0);
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-PLT"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world: world.clone(),
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 1,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        let rep = compile_regime_columns(&spec, &receipt, std::slice::from_ref(&stand), &ctx).unwrap();
        let col = &rep.columns[0];
        assert_eq!(col.planting_batch_specs.len(), 1);
        let pspec = &col.planting_batch_specs[0];
        assert_eq!(pspec.site_prep, "MechanicalBed");
        assert_eq!(pspec.entries.len(), 2);
        // Ascending SpeciesCode order: 111 first, then 131.
        assert_eq!(pspec.entries[0].species, 111);
        assert_eq!(pspec.entries[0].trees_per_acre, 100.0);
        assert_eq!(pspec.entries[1].species, 131);
        assert_eq!(pspec.entries[1].trees_per_acre, 500.0);

        let key = TreeListKey {
            realization: 0,
            particle: 0,
            stand: stand.stand.clone(),
        };
        let recs: Vec<_> = col.terminal_slab.stand(&key).unwrap().records().collect();
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].species, 111);
        assert_eq!(recs[1].species, 131);

        // Even a planting at the last requested boundary must appear in the
        // witness closing on the age-one slab. No second year of growth.
        let established = slab_product_vec(&col.terminal_slab, &key).unwrap();
        assert!(established.0[5] > 0.0);
        assert_eq!(col.step_witnesses[0].accretion, established);
        assert_eq!(col.step_witnesses[1].opening, established);
        let terminal = CompileContext {
            world: ctx.world.clone(),
            calendar: ctx.calendar.clone(),
            active_member: ctx.active_member.clone(),
            horizon_years: 0,
            ..ctx
        };
        let last = compile_regime_columns(&spec, &receipt, std::slice::from_ref(&stand), &terminal)
            .unwrap();
        let end = &last.columns[0];
        assert_eq!(end.step_witnesses.len(), 1);
        assert_eq!(end.step_witnesses[0].closing, established);
        assert_eq!(end.step_witnesses[0].accretion, established);
        assert_eq!(end.terminal_state, col.terminal_state);

        let plant_hist: Vec<_> = col
            .terminal_meta
            .history
            .0
            .iter()
            .filter(|(_, k, _, _)| *k == TreatmentKind::PlantingDensity)
            .collect();
        assert_eq!(plant_hist.len(), 2);
        assert_eq!(
            plant_hist[0].3,
            Some((SpeciesCode(131), StockClass::BareRootCmc))
        );
        assert_eq!(
            plant_hist[1].3,
            Some((SpeciesCode(111), StockClass::ContainerizedVarietal))
        );

        // Two Plant actions naming species 131 with different stocks stay two separate entries!
        let mixed_stock = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 300,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 200,
                        stock: StockClass::ContainerizedVarietal,
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let rec_ms = legality::check(&mixed_stock, &world, &editions).unwrap();
        let rep_ms = compile_regime_columns(&mixed_stock, &rec_ms, &[stand], &ctx).unwrap();
        assert_eq!(rep_ms.columns[0].planting_batch_specs[0].entries.len(), 2);
        assert_eq!(
            rep_ms.columns[0].planting_batch_specs[0].entries[0].stock,
            RegenStockClass::BareRootCmc
        );
        assert_eq!(
            rep_ms.columns[0].planting_batch_specs[0].entries[1].stock,
            RegenStockClass::ContainerizedVarietal
        );
    }

    #[test]
    fn whole_stand_opening_footprint_from_landbase() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(18),
                    Action::Defer {
                        until: Trigger::Age(20),
                    },
                ),
                (
                    Trigger::Age(19),
                    Action::FinalHarvest {
                        window: AgeWindow::new(18, 30).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let stand = make_stand_input("S-FP", TEST_CLASS, 2008, 2026, 180.0, 12.0, 70.0);
        let expected_fp = test_footprint("S-FP");
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), expected_fp)]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 2,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        let rep = compile_regime_columns(&spec, &receipt, &[stand], &ctx).unwrap();
        assert_eq!(rep.columns.len(), 1);
        assert_eq!(rep.columns[0].openings.len(), 1);
        assert_eq!(rep.columns[0].openings[0].footprint, expected_fp);
        assert!(matches!(
            rep.columns[0].openings[0].footprint.granularity,
            FootprintGranularity::ExactFaces { .. }
        ));
    }

    #[test]
    fn opening_without_footprint() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let harvest_spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(18),
                    Action::Defer {
                        until: Trigger::Age(20),
                    },
                ),
                (
                    Trigger::Age(19),
                    Action::FinalHarvest {
                        window: AgeWindow::new(18, 30).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let hold_spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(18),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let rec_h = legality::check(&harvest_spec, &world, &editions).unwrap();
        let rec_d = legality::check(&hold_spec, &world, &editions).unwrap();

        let stand = make_stand_input("S-NOFP", TEST_CLASS, 2008, 2026, 180.0, 12.0, 70.0);
        // Empty landbase -> stand_footprint returns Unknown(NoEvidence).
        let lb = FixtureLandbase::new(vec![]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 2,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };

        // B3D-FINAL-23: final-harvest spec emits NO column for S-NOFP, raises NO refusal, and
        // lists S-NOFP as Unknown(NoEvidence).
        let rep_h =
            compile_regime_columns(&harvest_spec, &rec_h, std::slice::from_ref(&stand), &ctx)
                .unwrap();
        assert!(rep_h.columns.is_empty());
        assert_eq!(
            rep_h.unknown_footprint_stands,
            vec![(stand.stand.clone(), UnknownWhy::NoEvidence)]
        );

        // No-harvest hold column is still emitted cleanly for S-NOFP.
        let rep_d = compile_regime_columns(&hold_spec, &rec_d, &[stand], &ctx).unwrap();
        assert_eq!(rep_d.columns.len(), 1);
        assert!(rep_d.unknown_footprint_stands.is_empty());
    }

    #[test]
    fn terminal_state_is_slice_plus_standmeta_digest() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(18),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let stand = make_stand_input("S-TS", TEST_CLASS, 2008, 2026, 180.0, 12.0, 70.0);
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-TS"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 2,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        let rep = compile_regime_columns(&spec, &receipt, &[stand], &ctx).unwrap();
        let col = &rep.columns[0];
        assert_eq!(
            col.terminal_state.slice,
            col.terminal_slab.slice_digest(0).unwrap()
        );
        assert_eq!(
            col.terminal_state.stand_meta,
            col.terminal_meta.try_digest().unwrap()
        );
    }

    #[test]
    fn metamorphic_removing_treatment_changes_only_fired_stand() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        // Herbicide at age 15 fires on S-YOUNG (age 14 -> 15 during horizon) and NEVER fires on
        // S-OLD (age 22 -> 24 during horizon).
        let with_herb = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(15),
                    Action::Herbicide {
                        kind: HerbicideKind::WoodyRelease,
                    },
                ),
                (
                    Trigger::Age(25),
                    Action::Defer {
                        until: Trigger::Age(30),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let without_herb = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(25),
                    Action::Defer {
                        until: Trigger::Age(30),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let rec_with = legality::check(&with_herb, &world, &editions).unwrap();
        let rec_without = legality::check(&without_herb, &world, &editions).unwrap();

        let s_young = make_stand_input("S-YOUNG", TEST_CLASS, 2012, 2026, 200.0, 9.5, 70.0);
        let s_old = make_stand_input("S-OLD", TEST_CLASS, 2004, 2026, 160.0, 13.0, 70.0);
        let lb = FixtureLandbase::new(vec![
            (s_young.stand.clone(), test_footprint("S-YOUNG")),
            (s_old.stand.clone(), test_footprint("S-OLD")),
        ]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 2,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };

        let stands = vec![s_young, s_old];
        let r_with = compile_regime_columns(&with_herb, &rec_with, &stands, &ctx).unwrap();
        let r_without = compile_regime_columns(&without_herb, &rec_without, &stands, &ctx).unwrap();

        // S-YOUNG (index 0): Herbicide fired -> events, cash, and terminal_state changed!
        assert_ne!(
            r_with.columns[0].terminal_state,
            r_without.columns[0].terminal_state
        );
        assert_eq!(r_with.columns[0].events.len(), 1);
        assert_eq!(r_without.columns[0].events.len(), 0);

        // S-OLD (index 1): Herbicide did NOT fire -> events, cash, envelope, and terminal_state
        // are bit-identical!
        assert_eq!(
            r_with.columns[1].terminal_state,
            r_without.columns[1].terminal_state
        );
        assert_eq!(r_with.columns[1].events, r_without.columns[1].events);
        assert_eq!(r_with.columns[1].cash, r_without.columns[1].cash);
        assert_eq!(r_with.columns[1].envelope, r_without.columns[1].envelope);
    }

    #[test]
    fn empty_release_support_refuses_thin_143_open_grow_17() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(14),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(300),
                        window: AgeWindow::new(12, 18).unwrap(),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let stand = make_stand_input("S-REL", TEST_CLASS, 2012, 2026, 200.0, 10.0, 70.0);
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-REL"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let mut empty_val = test_validity(&[TEST_CLASS], 10.0, 25.0);
        empty_val.release = ReleaseSupport::empty(Digest32::derive("test/bd181", b"empty-rel"));
        let cards = CardSet::new(vec![make_card(
            TreatmentKind::Thin,
            ResponseTarget::ResidualOverReference {
                ref_model: MemberId::new(TEST_MEMBER).unwrap(),
            },
            ResponseForm::DdsMultiplierPath(vec![(0, 1.1), (5, 1.0)]),
            (1.0, 1.2),
            empty_val,
            EvidenceClass::Assumed,
            CardLineage::Assumed,
        )])
        .unwrap();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 1,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        let err = compile_regime_columns(&spec, &receipt, &[stand], &ctx).unwrap_err();
        assert_eq!(err.code(), REF_143);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn thin_path_decays_across_years_and_saturated_repeat_thin_neutral() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let surv = default_survival();
        let member = MemberId::new(TEST_MEMBER).unwrap();

        // Steeply decaying card: t=0 -> 1.5, t=2 -> 1.0, duration=6.
        let decaying_cards = CardSet::new(vec![make_card(
            TreatmentKind::Thin,
            ResponseTarget::ResidualOverReference {
                ref_model: member.clone(),
            },
            ResponseForm::DdsMultiplierPath(vec![(0, 1.5), (2, 1.0)]),
            (1.0, 1.5),
            test_validity(&[TEST_CLASS], 10.0, 25.0),
            EvidenceClass::Assumed,
            CardLineage::Assumed,
        )])
        .unwrap();
        // Flat card: t=0 -> 1.5, t=5 -> 1.5, duration=6.
        let flat_cards = CardSet::new(vec![make_card(
            TreatmentKind::Thin,
            ResponseTarget::ResidualOverReference { ref_model: member },
            ResponseForm::DdsMultiplierPath(vec![(0, 1.5), (5, 1.5)]),
            (1.0, 1.5),
            test_validity(&[TEST_CLASS], 10.0, 25.0),
            EvidenceClass::Assumed,
            CardLineage::Assumed,
        )])
        .unwrap();

        let single_thin = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(14),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(250),
                        window: AgeWindow::new(12, 18).unwrap(),
                    },
                ),
                (
                    Trigger::Age(22),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let rec_st = legality::check(&single_thin, &world, &editions).unwrap();
        let stand = make_stand_input("S-DEC", TEST_CLASS, 2012, 2026, 200.0, 10.0, 70.0);
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-DEC"))]);
        let ctx_dec = CompileContext {
            world: world.clone(),
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 4,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &decaying_cards,
            survival: &surv,
        };
        let r_dec =
            compile_regime_columns(&single_thin, &rec_st, std::slice::from_ref(&stand), &ctx_dec)
                .unwrap();
        let ctx_flat = CompileContext {
            cards: &flat_cards,
            ..ctx_dec
        };
        let r_flat =
            compile_regime_columns(&single_thin, &rec_st, std::slice::from_ref(&stand), &ctx_flat)
                .unwrap();
        let key = TreeListKey {
            realization: 0,
            particle: 0,
            stand: stand.stand.clone(),
        };
        let dbh_dec = r_dec.columns[0]
            .terminal_slab
            .stand(&key)
            .unwrap()
            .records()
            .next()
            .unwrap()
            .dbh_in;
        let dbh_flat = r_flat.columns[0]
            .terminal_slab
            .stand(&key)
            .unwrap()
            .records()
            .next()
            .unwrap()
            .dbh_in;
        assert!(
            dbh_dec < dbh_flat,
            "decaying thin path must grow strictly less than flat 1.5x path ({dbh_dec} vs {dbh_flat})"
        );

        // Repeat thin within duration_y=6 is saturated -> second thin multiplier stays at endo (1.2), not 1.2*1.5=1.8.
        let repeat_thin = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(14),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(200),
                        window: AgeWindow::new(12, 18).unwrap(),
                    },
                ),
                (
                    Trigger::Age(16),
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(200),
                        window: AgeWindow::new(14, 20).unwrap(),
                    },
                ),
                (
                    Trigger::Age(22),
                    Action::Defer {
                        until: Trigger::Age(25),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let rec_rt = legality::check(&repeat_thin, &world, &editions).unwrap();
        let mut stand_rt = stand;
        stand_rt.thinning_endogenous_release = Some(QtyValue {
            v: 1.2,
            unit: UNIT_DIMENSIONLESS,
            bases: BasisSet::new(),
        });
        let r_rt = compile_regime_columns(&repeat_thin, &rec_rt, &[stand_rt], &ctx_flat).unwrap();
        assert_eq!(r_rt.columns[0].cards_used.len(), 2);
        assert!(!r_rt.columns[0].cards_used[0].saturated_by_prior);
        assert!(r_rt.columns[0].cards_used[1].saturated_by_prior);
        assert!((r_rt.columns[0].thinning_combined_multipliers[0].v - 1.8).abs() < 1e-6);
        assert!(
            (r_rt.columns[0].thinning_combined_multipliers[1].v - 1.2).abs() < 1e-6,
            "saturated repeat thin must not re-apply card multiplier"
        );
    }

    #[test]
    fn retain_action_sets_final_harvest_retention_permille() {
        use crate::regime::types::RetentionKind;
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(18),
                    Action::Defer {
                        until: Trigger::Age(20),
                    },
                ),
                (
                    Trigger::Age(19),
                    Action::Retain {
                        kind: RetentionKind::Dispersed,
                        share_permille: 200,
                    },
                ),
                (
                    Trigger::Age(19),
                    Action::FinalHarvest {
                        window: AgeWindow::new(18, 30).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(20),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let stand = make_stand_input("S-RET", TEST_CLASS, 2008, 2026, 200.0, 12.0, 70.0);
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-RET"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: test_calendar(),
            start_year: 2026,
            horizon_years: 1,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        let rep = compile_regime_columns(&spec, &receipt, &[stand], &ctx).unwrap();
        let key = TreeListKey {
            realization: 0,
            particle: 0,
            stand: StandId::new("S-RET").unwrap(),
        };
        let residual_tpa: f32 = rep.columns[0]
            .terminal_slab
            .stand(&key)
            .unwrap()
            .records()
            .map(|r| r.tpa)
            .sum();
        assert!(
            residual_tpa > 30.0 && residual_tpa < 50.0,
            "20% dispersed retention on ~200 TPA stand must leave ~39-40 live TPA, got {residual_tpa}"
        );
    }

    #[test]
    fn observed_thin_respects_age_window_and_negative_yield_claim_refused() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let cal = test_calendar();
        let (_, t0) = boundary_time(&cal, 2026).unwrap();

        let ba_trig = Trigger::observed(
            QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            Cmp::Ge,
            QtyValue {
                v: 100.0,
                unit: UNIT_SQFT_PER_ACRE,
                bases: BasisSet::new(),
            },
            ObsSource::CruisePlot,
            365,
        )
        .unwrap();
        let spec = make_spec(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    ba_trig,
                    Action::Thin {
                        kind: ThinKind::FromBelow,
                        target: ThinTarget::RemovalSharePermille(300),
                        window: AgeWindow::new(16, 20).unwrap(),
                    },
                ),
                (
                    Trigger::Age(25),
                    Action::Defer {
                        until: Trigger::Age(30),
                    },
                ),
            ],
            SIM_EDITION_DEFAULT,
        );
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        // Stand is age 14 in 2026 (outside Thin window 16..=20) with BA reading 130 >= 100.
        let mut stand = make_stand_input("S-WIN", TEST_CLASS, 2012, 2026, 200.0, 10.5, 70.0);
        stand.observations.push(SimulatedObservation {
            measurement: MeasurementId::new("cruise-win").unwrap(),
            quantity: QuantityId::new(QTY_BA_FT2_AC).unwrap(),
            source: ObsSource::CruisePlot,
            observed_at: t0,
            available_at: t0,
            cadence_epoch: 1,
            sample_index: 0,
            value: QtyValue {
                v: 130.0,
                unit: UNIT_SQFT_PER_ACRE,
                bases: BasisSet::new(),
            },
            noise_scale: QtyValue {
                v: 0.0,
                unit: UNIT_SQFT_PER_ACRE,
                bases: BasisSet::new(),
            },
            sealed_truth: false,
        });
        let lb = FixtureLandbase::new(vec![(stand.stand.clone(), test_footprint("S-WIN"))]);
        let mv = test_validity(&[TEST_CLASS], 0.0, 40.0);
        let cards = default_cards();
        let surv = default_survival();
        let ctx = CompileContext {
            world,
            landbase_id: lb.id,
            landbase: &lb,
            calendar: cal,
            start_year: 2026,
            horizon_years: 1,
            realizations: &[RealizationIdx(0)],
            active_member: MemberId::new(TEST_MEMBER).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        // Ages 14 and 15 are outside [16, 20], so Thin must NOT fire.
        let rep = compile_regime_columns(&spec, &receipt, std::slice::from_ref(&stand), &ctx).unwrap();
        assert!(
            rep.columns[0].events.is_empty(),
            "Observed Thin outside AgeWindow [16,20] must defer"
        );

        // Negative external yield claim with no harvest must refuse FFOREST-REF-145.
        let mut bad_claim = stand;
        bad_claim.external_final_yield_claim = Some(YieldClaimOverride {
            claimed_final_cuft_ac: QtyValue {
                v: -1.0,
                unit: UNIT_CUFT_PER_ACRE,
                bases: BasisSet::new(),
            },
        });
        assert_eq!(
            compile_regime_columns(&spec, &receipt, &[bad_claim], &ctx)
                .unwrap_err()
                .code(),
            REF_145
        );
    }
}
