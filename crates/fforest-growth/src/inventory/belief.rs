//! Persisted §14.4 inventory-belief types, append-only [`EvidenceLog`], frozen [`RealizationSet`],
//! and strict P-8 canonical JSON v1 `FMT-BELIEF-1` codec (`BD-159`, `ADR-GROW-01`, `ADR-GROW-03`,
//! `ADR-GROW-08`, `ADR-GROW-09`, `INV-GROW-1`, `INV-GROW-15`, `INV-LB-9`, `B3D-WP-04-31`,
//! `B3D-WP-05a-02`, `-03`, `-04`, `-12`, `-14`, `-15`, `-18`).
//!
//! This module stays pure K1 (`INV-CX-1`): it never imports `fforest-ledger` or performs I/O.
//! Callers in S1/T append encoded [`Evidence`] payloads to `CELL-EVID` using
//! `RecordKind::Custom(CUSTOM_GROWTH_EVIDENCE)` (`Custom(501)`, no author requirement).

use super::{AgeProductCell, InventoryError};
use crate::cards::{ResponseCard, TreatmentKind};
use crate::families::{AxisMember, CoherenceMode, FluxAxis, GrowthFamily, WorldDraw};
use crate::state::{ContentHash, Design, Period, SeedRoot};
use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields, unit_variant, variant,
};
use fforest_core::ids::{
    CardRef, CorpusId, Digest32, EventRef, EvidenceCutId, GrowthFamilyId, LandbaseId, MetricsRef,
    ObsModelRef, PlotId, PriorSetRef, RealizationSetId, ScaleTicketRef, SnapshotDigest, SpecHash,
    StandId, TallyRef,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::lift::qmc::MAX_SOBOL_DIM;
use fforest_core::refusal::{REF_218, REF_706, REF_715, REF_718, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{
    BasisSet, BasisTag, ExactQty, MeasUnit, MoistureBasis, ProductClass, QtyValue,
};
use fforest_landbase::{BindsLandbase, Vintage};
use std::collections::BTreeSet;

/// Reserved `CELL-EVID` `RecordKind::Custom(u16)` tag for `FMT-BELIEF-1` [`Evidence`] payloads
/// (`B3D-WP-05a-04`, `B3D-WP-02b-14`). Listed in `crates/fforest-growth/src/inventory/CONTRACT.md`
/// with no author requirement (`author_required = false`). Never reuse for another payload kind.
pub const CUSTOM_GROWTH_EVIDENCE: u16 = 501;

/// `registries/units.toml` identifier for short tons (`45359237/50000` kg = 2,000 lb).
pub const UNIT_SHORT_TON: MeasUnit = MeasUnit(3);
/// `registries/units.toml` identifier for metres (`1/1` m).
pub const UNIT_METRE: MeasUnit = MeasUnit(5);
/// `registries/units.toml` identifier for acres (`316160658/78125` m²).
pub const UNIT_ACRE: MeasUnit = MeasUnit(9);

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_715(locator: &str) -> Refusal {
    Refusal::at(REF_715, locator).expect("registered REF_715")
}

fn ref_718(locator: &str) -> Refusal {
    Refusal::at(REF_718, locator).expect("registered REF_718")
}

/// Refuse any attempt to edit or submit a cached projection (tree list, stand table, yield table)
/// as evidence (`FFOREST-REF-706`, exit 3, `ADR-GROW-01`).
pub fn reject_projection_as_evidence(locator: &str) -> Refusal {
    Refusal::at(REF_706, locator).expect("registered REF_706")
}

fn canon_f32(v: f32) -> f32 {
    if v == 0.0 { 0.0 } else { v }
}

fn canon_f64(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

fn read_field<T: Canonical>(value: &Value, key: &str) -> Result<T, CanonicalError> {
    let field = value
        .get(key)
        .ok_or_else(|| CanonicalError::new(0, format!("missing field `{key}`")))?;
    T::from_value(field)
}

fn read_finite_f64(value: &Value, label: &str) -> Result<f64, CanonicalError> {
    let v = f64::from_value(value)?;
    if !v.is_finite() {
        return Err(CanonicalError::new(0, format!("{label} must be finite")));
    }
    Ok(canon_f64(v))
}

fn read_finite_f32(value: &Value, label: &str) -> Result<f32, CanonicalError> {
    let v = f64::from_value(value)?;
    if !v.is_finite() {
        return Err(CanonicalError::new(0, format!("{label} must be finite")));
    }
    let narrowed = v as f32;
    if !narrowed.is_finite() {
        return Err(CanonicalError::new(0, format!("{label} overflows f32")));
    }
    Ok(canon_f32(narrowed))
}

fn check_scale_ticket_qty(qty: &QtyValue) -> Result<(), Refusal> {
    if !qty.v.is_finite() || qty.v < 0.0 {
        return Err(ref_218("growth.inventory.evidence.scale_ticket.quantity"));
    }
    let mut expected = BasisSet::new();
    expected.insert(BasisTag::Green);
    if qty.unit != UNIT_SHORT_TON || qty.bases != expected {
        return Err(ref_218(
            "growth.inventory.evidence.scale_ticket.unit_or_basis",
        ));
    }
    Ok(())
}

impl Canonical for AgeProductCell {
    fn to_value(&self) -> Value {
        obj([
            ("age_class", self.age_class.to_value()),
            ("product", self.product.to_value()),
            ("stand", self.stand.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["age_class", "product", "stand"])?;
        let cell = Self {
            stand: read_field(value, "stand")?,
            age_class: read_field(value, "age_class")?,
            product: read_field(value, "product")?,
        };
        cell.validate()
            .map_err(|_| CanonicalError::new(0, "invalid AgeProductCell.stand"))?;
        Ok(cell)
    }
}

/// Content-addressed cut over the growth `CELL-EVID` ledger records visible at `as_of`
/// (§14.4, `ADR-GROW-01`, `INV-LB-9`, `B3D-WP-04-31`, `B3D-WP-05a-12`).
///
/// `events` is the plain BLAKE3 digest of the concatenated, ascending, duplicate-free 32-byte
/// `FMT-LEDGER-1` record digests available at `as_of`. `id` is BLAKE3 `derive_key("EvidenceCutId")`
/// over this record's canonical P-8 JSON v1 bytes with `id` omitted.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EvidenceCut {
    pub id: EvidenceCutId,
    pub as_of: ForestTime,
    pub landbase: LandbaseId,
    pub events: Digest32,
}

impl EvidenceCut {
    /// Compute the plain BLAKE3 digest over the sorted, duplicate-free 32-byte record digests
    /// (`B3D-WP-05a-12`). Independent of input append order and repeated digests.
    pub fn events_digest(record_digests: &[Digest32]) -> Digest32 {
        let unique: BTreeSet<[u8; 32]> = record_digests.iter().map(|d| d.0).collect();
        let mut buf = Vec::with_capacity(unique.len() * 32);
        for digest in unique {
            buf.extend_from_slice(&digest);
        }
        Digest32(hash_bytes(&buf).0)
    }

    /// Construct an [`EvidenceCut`] from the raw `FMT-LEDGER-1` record digests visible at `as_of`.
    pub fn from_event_digests(
        as_of: ForestTime,
        landbase: LandbaseId,
        record_digests: &[Digest32],
    ) -> Self {
        Self::with_events(as_of, landbase, Self::events_digest(record_digests))
    }

    /// Construct an [`EvidenceCut`] from an already-computed `events` root and derive `id`.
    pub fn with_events(as_of: ForestTime, landbase: LandbaseId, events: Digest32) -> Self {
        let mut cut = Self {
            id: EvidenceCutId(Digest32([0u8; 32])),
            as_of,
            landbase,
            events,
        };
        cut.id = cut.compute_id();
        cut
    }

    /// Canonical P-8 value with `id` omitted (`B3D-WP-05a-12`).
    pub fn body_value(&self) -> Value {
        obj([
            ("as_of", self.as_of.to_value()),
            ("events", self.events.to_value()),
            ("landbase", self.landbase.to_value()),
        ])
    }

    /// BLAKE3 `derive_key("EvidenceCutId")` over the canonical P-8 bytes without `id`.
    pub fn compute_id(&self) -> EvidenceCutId {
        let bytes = canonical::encode(&self.body_value()).expect("canonical EvidenceCut body");
        EvidenceCutId(Digest32::derive("EvidenceCutId", &bytes))
    }

    /// Validate that `self.id` agrees with `self.compute_id()`.
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.id != self.compute_id() {
            return Err(ref_218("growth.inventory.evidence_cut.id_mismatch"));
        }
        Ok(())
    }
}

impl BindsLandbase for EvidenceCut {
    fn landbase(&self) -> &LandbaseId {
        &self.landbase
    }
}

impl Canonical for EvidenceCut {
    fn to_value(&self) -> Value {
        obj([
            ("as_of", self.as_of.to_value()),
            ("events", self.events.to_value()),
            ("id", self.id.to_value()),
            ("landbase", self.landbase.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["as_of", "events", "id", "landbase"])?;
        Ok(Self {
            id: read_field(value, "id")?,
            as_of: read_field(value, "as_of")?,
            landbase: read_field(value, "landbase")?,
            events: read_field(value, "events")?,
        })
    }
}

/// Study scale bound into `SpecHash` governing legal `(w_world, r_stand)` pairs
/// (`ADR-GROW-03`, `B3D-WP-05a-15`, `B3D-WP-05a-17`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum BeliefScope {
    World,
    SingleStand(StandId),
    BoundaryConvergence(Vec<StandId>),
}

impl BeliefScope {
    /// Return `true` iff `BoundaryConvergence` carries a non-empty, strictly ascending, unique
    /// roster of stand identifiers (always `true` for `World` and `SingleStand`).
    pub fn has_valid_roster(&self) -> bool {
        match self {
            Self::World | Self::SingleStand(_) => true,
            Self::BoundaryConvergence(stands) => {
                !stands.is_empty() && stands.windows(2).all(|w| w[0].as_str() < w[1].as_str())
            }
        }
    }

    /// Check the `B3D-WP-05a-15` legal `(scope, w_world, r_stand)` matrix:
    /// - `World`: `(64, 1)`
    /// - `SingleStand`: `(64, 1)` or `(64, 8)`
    /// - `BoundaryConvergence` (non-empty sorted stands): `(128, 1)` or `(64, 8)`
    #[allow(clippy::result_large_err)]
    pub fn check_scale(&self, w_world: u16, r_stand: u8) -> Result<(), Refusal> {
        if !self.has_valid_roster() {
            return Err(ref_718("growth.inventory.belief_spec.scope_roster"));
        }
        let ok = match self {
            Self::World => (w_world, r_stand) == (64, 1),
            Self::SingleStand(_) => matches!((w_world, r_stand), (64, 1) | (64, 8)),
            Self::BoundaryConvergence(_) => matches!((w_world, r_stand), (128, 1) | (64, 8)),
        };
        if ok {
            Ok(())
        } else {
            Err(ref_718("growth.inventory.belief_spec.scale_unsupported"))
        }
    }
}

impl Canonical for BeliefScope {
    fn to_value(&self) -> Value {
        match self {
            Self::World => unit_variant("World"),
            Self::SingleStand(stand) => variant("SingleStand", stand.to_value()),
            Self::BoundaryConvergence(stands) => variant(
                "BoundaryConvergence",
                Value::Array(stands.iter().map(Canonical::to_value).collect()),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if let Some(s) = value.as_str() {
            return if s == "World" {
                Ok(Self::World)
            } else {
                Err(CanonicalError::new(0, "unknown BeliefScope variant"))
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid BeliefScope variant"))?;
        match fields[0].0.as_str() {
            "SingleStand" => Ok(Self::SingleStand(StandId::from_value(&fields[0].1)?)),
            "BoundaryConvergence" => {
                let arr = fields[0].1.as_array().ok_or_else(|| {
                    CanonicalError::new(0, "BeliefScope::BoundaryConvergence must be an array")
                })?;
                let stands = arr
                    .iter()
                    .map(StandId::from_value)
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Self::BoundaryConvergence(stands))
            }
            _ => Err(CanonicalError::new(0, "unknown BeliefScope variant")),
        }
    }
}

/// Hash-addressed specification of a regenerable forest belief (§14.4, `ADR-GROW-01`,
/// `ADR-GROW-03`, `INV-GROW-1`, `INV-GROW-15`, `B3D-WP-05a-12`, `-15`, `-18`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeliefSpec {
    pub cut: EvidenceCut,
    pub family: GrowthFamilyId,
    pub priors: PriorSetRef,
    pub obs_models: Vec<ObsModelRef>,
    pub seed_root: SeedRoot,
    pub w_world: u16,
    pub scope: BeliefScope,
    pub r_stand: u8,
    pub qmc_axes: Vec<FluxAxis>,
    pub coherence: CoherenceMode,
}

impl BeliefSpec {
    /// Construct and validate a [`BeliefSpec`], enforcing `MAX_SOBOL_DIM` (`FFOREST-REF-715`,
    /// exit 3), distinct `qmc_axes` (`FFOREST-REF-218`, exit 8), `EvidenceCut` digest integrity
    /// (`FFOREST-REF-218`, exit 8), and the `B3D-WP-05a-15` `(scope, w_world, r_stand)` matrix
    /// (`FFOREST-REF-718`, exit 3).
    #[allow(clippy::too_many_arguments, clippy::result_large_err)]
    pub fn new(
        cut: EvidenceCut,
        family: GrowthFamilyId,
        priors: PriorSetRef,
        obs_models: Vec<ObsModelRef>,
        seed_root: SeedRoot,
        w_world: u16,
        scope: BeliefScope,
        r_stand: u8,
        qmc_axes: Vec<FluxAxis>,
        coherence: CoherenceMode,
    ) -> Result<Self, Refusal> {
        let spec = Self {
            cut,
            family,
            priors,
            obs_models,
            seed_root,
            w_world,
            scope,
            r_stand,
            qmc_axes,
            coherence,
        };
        spec.validate()?;
        Ok(spec)
    }

    /// Re-validate every persisted [`BeliefSpec`] invariant (called at construction, at
    /// `FMT-BELIEF-1` decode, and independently in [`super::draws::draw_plan`]).
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        self.cut.validate()?;
        if self.qmc_axes.len() > MAX_SOBOL_DIM {
            return Err(ref_715("growth.inventory.belief_spec.qmc_axes"));
        }
        let mut seen = BTreeSet::new();
        for axis in &self.qmc_axes {
            if !seen.insert(*axis) {
                return Err(ref_218("growth.inventory.belief_spec.duplicate_qmc_axis"));
            }
        }
        self.scope.check_scale(self.w_world, self.r_stand)?;
        Ok(())
    }

    /// BLAKE3 `derive_key("SpecHash")` over the canonical P-8 JSON v1 bytes of this spec
    /// (`B3D-WP-05a-12`). Preserves `qmc_axes` priority order and covers `scope` and `coherence`.
    pub fn spec_hash(&self) -> SpecHash {
        let bytes = canonical::encode(&self.to_value()).expect("canonical BeliefSpec");
        SpecHash(Digest32::derive("SpecHash", &bytes))
    }
}

impl Canonical for BeliefSpec {
    fn to_value(&self) -> Value {
        obj([
            ("coherence", self.coherence.to_value()),
            ("cut", self.cut.to_value()),
            ("family", self.family.to_value()),
            (
                "obs_models",
                Value::Array(self.obs_models.iter().map(Canonical::to_value).collect()),
            ),
            ("priors", self.priors.to_value()),
            (
                "qmc_axes",
                Value::Array(self.qmc_axes.iter().map(Canonical::to_value).collect()),
            ),
            ("r_stand", self.r_stand.to_value()),
            ("scope", self.scope.to_value()),
            ("seed_root", self.seed_root.to_value()),
            ("w_world", self.w_world.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "coherence",
                "cut",
                "family",
                "obs_models",
                "priors",
                "qmc_axes",
                "r_stand",
                "scope",
                "seed_root",
                "w_world",
            ],
        )?;
        let raw_obs = value
            .get("obs_models")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "BeliefSpec.obs_models must be an array"))?;
        let obs_models = raw_obs
            .iter()
            .map(ObsModelRef::from_value)
            .collect::<Result<Vec<_>, _>>()?;
        let raw_qmc = value
            .get("qmc_axes")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "BeliefSpec.qmc_axes must be an array"))?;
        let qmc_axes = raw_qmc
            .iter()
            .map(FluxAxis::from_value)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            cut: read_field(value, "cut")?,
            family: read_field(value, "family")?,
            priors: read_field(value, "priors")?,
            obs_models,
            seed_root: read_field(value, "seed_root")?,
            w_world: read_field(value, "w_world")?,
            scope: read_field(value, "scope")?,
            r_stand: read_field(value, "r_stand")?,
            qmc_axes,
            coherence: read_field(value, "coherence")?,
        })
    }
}

/// Frozen, ordered roster of shared world draws bound to a [`SpecHash`] under the S0
/// [`RealizationSetId`] newtype (§14.4, `ADR-GROW-03`, `B3D-WP-05a-12`).
///
/// The `draws` vector is intentionally private with read-only slice access (`draws(&self)`) so no
/// caller can mutate a frozen roster in place. Prefixes keep their original `r` indices verbatim.
#[derive(Clone, Debug, PartialEq)]
pub struct RealizationSet {
    pub id: RealizationSetId,
    pub spec: SpecHash,
    draws: Vec<WorldDraw>,
}

impl RealizationSet {
    /// Compute canonical `RealizationSetId = derive_key("RealizationSetId")` over the P-8 bytes
    /// of `{draws, spec}` (`B3D-WP-05a-12`).
    pub fn compute_id(spec: SpecHash, draws: &[WorldDraw]) -> RealizationSetId {
        let body = obj([
            (
                "draws",
                Value::Array(draws.iter().map(Canonical::to_value).collect()),
            ),
            ("spec", spec.to_value()),
        ]);
        let bytes = canonical::encode(&body).expect("canonical RealizationSet body");
        RealizationSetId(Digest32::derive("RealizationSetId", &bytes))
    }

    fn validate_draws(draws: &[WorldDraw]) -> Result<(), Refusal> {
        let mut prev: Option<u32> = None;
        for draw in draws {
            if let Some(p) = prev
                && draw.r.0 <= p
            {
                return Err(ref_218("growth.inventory.realization_set.order_or_dup"));
            }
            prev = Some(draw.r.0);
            draw.validate()?;
        }
        Ok(())
    }

    /// Freeze an ordered draw roster (`r` strictly ascending, no duplicates, finite parameters).
    pub fn freeze(spec: SpecHash, draws: Vec<WorldDraw>) -> Result<Self, InventoryError> {
        Self::validate_draws(&draws).map_err(InventoryError::Refused)?;
        let id = Self::compute_id(spec, &draws);
        Ok(Self { id, spec, draws })
    }

    /// Freeze an ordered draw roster bound to `spec`, additionally verifying that every draw
    /// carries `spec.coherence` (`B3D-WP-05a-18`, `FFOREST-REF-218` otherwise).
    #[allow(clippy::result_large_err)]
    pub fn freeze_for_spec(spec: &BeliefSpec, draws: Vec<WorldDraw>) -> Result<Self, Refusal> {
        Self::validate_draws(&draws)?;
        for draw in &draws {
            if draw.coherence != spec.coherence {
                return Err(ref_218(
                    "growth.inventory.realization_set.coherence_mismatch",
                ));
            }
        }
        let spec_hash = spec.spec_hash();
        let id = Self::compute_id(spec_hash, &draws);
        Ok(Self {
            id,
            spec: spec_hash,
            draws,
        })
    }

    /// Read-only view of the frozen ordered world draws (no `&mut` exposure).
    pub fn draws(&self) -> &[WorldDraw] {
        &self.draws
    }

    pub fn len(&self) -> usize {
        self.draws.len()
    }

    pub fn is_empty(&self) -> bool {
        self.draws.is_empty()
    }

    /// Return the first `k` draws (clamped to `self.len()`) keeping every original `r` index
    /// unchanged (never renumbered), under its own freshly derived [`RealizationSetId`].
    pub fn prefix(&self, k: usize) -> Self {
        let kept = self.draws[..k.min(self.draws.len())].to_vec();
        let id = Self::compute_id(self.spec, &kept);
        Self {
            id,
            spec: self.spec,
            draws: kept,
        }
    }

    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        Self::validate_draws(&self.draws)?;
        if self.id != Self::compute_id(self.spec, &self.draws) {
            return Err(ref_218("growth.inventory.realization_set.id_mismatch"));
        }
        Ok(())
    }
}

impl Canonical for RealizationSet {
    fn to_value(&self) -> Value {
        obj([
            (
                "draws",
                Value::Array(self.draws.iter().map(Canonical::to_value).collect()),
            ),
            ("id", self.id.to_value()),
            ("spec", self.spec.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["draws", "id", "spec"])?;
        let raw_draws = value
            .get("draws")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "RealizationSet.draws must be an array"))?;
        let draws = raw_draws
            .iter()
            .map(WorldDraw::from_value)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            id: read_field(value, "id")?,
            spec: read_field(value, "spec")?,
            draws,
        })
    }
}

/// Append-only observation, prior, treatment, or disturbance event body stored in `FMT-BELIEF-1`
/// (§14.4, `ADR-GROW-01`, `B3D-WP-05a-03`, `B3D-WP-05a-04`).
#[derive(Clone, Debug, PartialEq)]
pub enum Evidence {
    CruisePlot {
        design: Design,
        tally: TallyRef,
    },
    LidarAba {
        metrics: MetricsRef,
        model: CardRef,
    },
    ScaleTicket {
        ticket: ScaleTicketRef,
        product: ProductClass,
        green_tons: QtyValue,
        mc_basis: MoistureBasis,
    },
    HarvesterStems {
        file: ContentHash,
    },
    TreeMapPrior {
        cells: fforest_core::ids::CoverageRef,
        vintage: Vintage,
    },
    FiaPair {
        corpus: CorpusId,
        row: u32,
    },
    OwnerPsp {
        plot: PlotId,
    },
    Treatment {
        kind: TreatmentKind,
        dose: Option<QtyValue>,
        at: ForestTime,
    },
    Disturbance {
        event: EventRef,
    },
}

impl Evidence {
    /// Checked constructor for [`Evidence::ScaleTicket`], refusing `FFOREST-REF-218` unless
    /// `green_tons` is finite, non-negative, declared in short tons (`MeasUnit(3)`), and carries
    /// the exact `Green` mass basis (`B3D-WP-05a-03`).
    #[allow(clippy::result_large_err)]
    pub fn scale_ticket(
        ticket: ScaleTicketRef,
        product: ProductClass,
        green_tons: QtyValue,
        mc_basis: MoistureBasis,
    ) -> Result<Self, Refusal> {
        check_scale_ticket_qty(&green_tons)?;
        Ok(Self::ScaleTicket {
            ticket,
            product,
            green_tons,
            mc_basis,
        })
    }

    /// Validate unit, basis, and finiteness invariants for this [`Evidence`] payload.
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        match self {
            Self::CruisePlot {
                design:
                    Design::Cruise {
                        prism_baf, plot_ac, ..
                    },
                ..
            } => {
                if prism_baf.is_some_and(|v| !v.is_finite())
                    || plot_ac.is_some_and(|v| !v.is_finite())
                {
                    return Err(ref_218("growth.inventory.evidence.cruise_design_nonfinite"));
                }
                Ok(())
            }
            Self::ScaleTicket { green_tons, .. } => check_scale_ticket_qty(green_tons),
            Self::Treatment { dose: Some(q), .. } => {
                if !q.v.is_finite() {
                    return Err(ref_218("growth.inventory.evidence.treatment_dose_nonfinite"));
                }
                Ok(())
            }
            Self::CruisePlot { .. }
            | Self::LidarAba { .. }
            | Self::HarvesterStems { .. }
            | Self::TreeMapPrior { .. }
            | Self::FiaPair { .. }
            | Self::OwnerPsp { .. }
            | Self::Treatment { dose: None, .. }
            | Self::Disturbance { .. } => Ok(()),
        }
    }
}

impl Canonical for Evidence {
    fn to_value(&self) -> Value {
        match self {
            Self::CruisePlot { design, tally } => variant(
                "CruisePlot",
                obj([("design", design.to_value()), ("tally", tally.to_value())]),
            ),
            Self::LidarAba { metrics, model } => variant(
                "LidarAba",
                obj([("metrics", metrics.to_value()), ("model", model.to_value())]),
            ),
            Self::ScaleTicket {
                ticket,
                product,
                green_tons,
                mc_basis,
            } => variant(
                "ScaleTicket",
                obj([
                    ("green_tons", green_tons.to_value()),
                    ("mc_basis", mc_basis.to_value()),
                    ("product", product.to_value()),
                    ("ticket", ticket.to_value()),
                ]),
            ),
            Self::HarvesterStems { file } => {
                variant("HarvesterStems", obj([("file", file.to_value())]))
            }
            Self::TreeMapPrior { cells, vintage } => variant(
                "TreeMapPrior",
                obj([
                    ("cells", cells.to_value()),
                    ("vintage", vintage.to_value()),
                ]),
            ),
            Self::FiaPair { corpus, row } => variant(
                "FiaPair",
                obj([("corpus", corpus.to_value()), ("row", row.to_value())]),
            ),
            Self::OwnerPsp { plot } => variant("OwnerPsp", obj([("plot", plot.to_value())])),
            Self::Treatment { kind, dose, at } => variant(
                "Treatment",
                obj([
                    ("at", at.to_value()),
                    ("dose", dose.as_ref().map_or(Value::Null, Canonical::to_value)),
                    ("kind", kind.to_value()),
                ]),
            ),
            Self::Disturbance { event } => {
                variant("Disturbance", obj([("event", event.to_value())]))
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "Evidence requires a single variant tag"))?;
        let (tag, payload) = (&fields[0].0, &fields[0].1);
        match tag.as_str() {
            "CruisePlot" => {
                require_fields(payload, &["design", "tally"])?;
                Ok(Self::CruisePlot {
                    design: read_field(payload, "design")?,
                    tally: read_field(payload, "tally")?,
                })
            }
            "LidarAba" => {
                require_fields(payload, &["metrics", "model"])?;
                Ok(Self::LidarAba {
                    metrics: read_field(payload, "metrics")?,
                    model: read_field(payload, "model")?,
                })
            }
            "ScaleTicket" => {
                require_fields(payload, &["green_tons", "mc_basis", "product", "ticket"])?;
                Ok(Self::ScaleTicket {
                    ticket: read_field(payload, "ticket")?,
                    product: read_field(payload, "product")?,
                    green_tons: read_field(payload, "green_tons")?,
                    mc_basis: read_field(payload, "mc_basis")?,
                })
            }
            "HarvesterStems" => {
                require_fields(payload, &["file"])?;
                Ok(Self::HarvesterStems {
                    file: read_field(payload, "file")?,
                })
            }
            "TreeMapPrior" => {
                require_fields(payload, &["cells", "vintage"])?;
                Ok(Self::TreeMapPrior {
                    cells: read_field(payload, "cells")?,
                    vintage: read_field(payload, "vintage")?,
                })
            }
            "FiaPair" => {
                require_fields(payload, &["corpus", "row"])?;
                Ok(Self::FiaPair {
                    corpus: read_field(payload, "corpus")?,
                    row: read_field(payload, "row")?,
                })
            }
            "OwnerPsp" => {
                require_fields(payload, &["plot"])?;
                Ok(Self::OwnerPsp {
                    plot: read_field(payload, "plot")?,
                })
            }
            "Treatment" => {
                require_fields(payload, &["at", "dose", "kind"])?;
                let dose_val = payload.get("dose").expect("required");
                let dose = if matches!(dose_val, Value::Null) {
                    None
                } else {
                    Some(QtyValue::from_value(dose_val)?)
                };
                Ok(Self::Treatment {
                    kind: read_field(payload, "kind")?,
                    dose,
                    at: read_field(payload, "at")?,
                })
            }
            "Disturbance" => {
                require_fields(payload, &["event"])?;
                Ok(Self::Disturbance {
                    event: read_field(payload, "event")?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown Evidence variant")),
        }
    }
}

/// One immutable record stored inside [`EvidenceLog`].
#[derive(Clone, Debug, PartialEq)]
pub struct EvidenceEntry {
    pub id: u32,
    pub supersedes: Option<u32>,
    pub event: Evidence,
}

/// Pure, append-only growth-evidence log (`B3D-WP-05a-04`).
///
/// Corrections append a superseding entry via [`EvidenceLog::supersede`], leaving the original
/// entry untouched. No `edit`, `remove`, or `replace` API exists:
///
/// ```compile_fail
/// use fforest_core::ids::{Digest32, EventRef};
/// use fforest_growth::inventory::{Evidence, EvidenceLog};
/// let mut log = EvidenceLog::new();
/// let id = log.push(Evidence::Disturbance { event: EventRef(Digest32([1; 32])) });
/// log.edit(id, Evidence::Disturbance { event: EventRef(Digest32([2; 32])) });
/// ```
///
/// ```compile_fail
/// use fforest_core::ids::{Digest32, EventRef};
/// use fforest_growth::inventory::{Evidence, EvidenceLog};
/// let mut log = EvidenceLog::new();
/// let id = log.push(Evidence::Disturbance { event: EventRef(Digest32([1; 32])) });
/// log.remove(id);
/// ```
///
/// ```compile_fail
/// use fforest_core::ids::{Digest32, EventRef};
/// use fforest_growth::inventory::{Evidence, EvidenceLog};
/// let mut log = EvidenceLog::new();
/// let id = log.push(Evidence::Disturbance { event: EventRef(Digest32([1; 32])) });
/// log.replace(id, Evidence::Disturbance { event: EventRef(Digest32([2; 32])) });
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EvidenceLog {
    entries: Vec<EvidenceEntry>,
}

impl EvidenceLog {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Append a new evidence event and return its dense 0-based entry index.
    pub fn push(&mut self, ev: Evidence) -> u32 {
        let id = u32::try_from(self.entries.len()).expect("EvidenceLog length fits u32");
        self.entries.push(EvidenceEntry {
            id,
            supersedes: None,
            event: ev,
        });
        id
    }

    /// Append a superseding entry naming `old` while leaving entry `old` intact in place.
    /// Panics if `old` does not refer to an already-appended entry.
    pub fn supersede(&mut self, old: u32, ev: Evidence) -> u32 {
        assert!(
            (old as usize) < self.entries.len(),
            "EvidenceLog::supersede target {old} does not exist"
        );
        let id = u32::try_from(self.entries.len()).expect("EvidenceLog length fits u32");
        self.entries.push(EvidenceEntry {
            id,
            supersedes: Some(old),
            event: ev,
        });
        id
    }

    pub fn entries(&self) -> &[EvidenceEntry] {
        &self.entries
    }

    pub fn get(&self, id: u32) -> Option<&EvidenceEntry> {
        self.entries.get(id as usize)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Content digest identifying a candidate model `(form + fit + inflation)` (§14.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModelCandidateId(pub Digest32);

impl Canonical for ModelCandidateId {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        Ok(Self(Digest32::from_value(value)?))
    }
}

/// Proper scoring rule carried by one [`SkillTest`] (`B3D-WP-05a-14`, `B3D-WP-05b-01`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Score {
    Crps,
    Mae,
}

impl Canonical for Score {
    fn to_value(&self) -> Value {
        unit_variant(match self {
            Self::Crps => "Crps",
            Self::Mae => "Mae",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("Crps") => Ok(Self::Crps),
            Some("Mae") => Ok(Self::Mae),
            _ => Err(CanonicalError::new(0, "unknown Score variant")),
        }
    }
}

/// One-sided paired loss-reduction summary (`ADR-GROW-09`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairedBound {
    pub mean_reduction: f64,
    pub lower_95_holm: f64,
}

impl PairedBound {
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        if !self.mean_reduction.is_finite() || !self.lower_95_holm.is_finite() {
            return Err(ref_218("growth.inventory.paired_bound.nonfinite"));
        }
        Ok(())
    }
}

impl Canonical for PairedBound {
    fn to_value(&self) -> Value {
        obj([
            ("lower_95_holm", canon_f64(self.lower_95_holm).to_value()),
            ("mean_reduction", canon_f64(self.mean_reduction).to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["lower_95_holm", "mean_reduction"])?;
        Ok(Self {
            mean_reduction: read_finite_f64(
                value.get("mean_reduction").expect("required"),
                "PairedBound.mean_reduction",
            )?,
            lower_95_holm: read_finite_f64(
                value.get("lower_95_holm").expect("required"),
                "PairedBound.lower_95_holm",
            )?,
        })
    }
}

/// Pair counts across the §14.4 null-cell fallback hierarchy (`B3D-WP-05b-02`, `B3D-LEAD-12`,
/// `B3D-LEAD-13b`). `stdage_unknown` pairs leave the [`SkillTest`] panel for both `vs_null` and
/// `vs_inflated_single` and are never imputed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NullCellCounts {
    pub exact: u32,
    pub pooled_origin: u32,
    pub age_only: u32,
    pub stdage_unknown: u32,
}

impl NullCellCounts {
    /// Total included panel pairs (every pair with a known previous-visit age class).
    pub const fn included(self) -> u32 {
        self.exact
            .saturating_add(self.pooled_origin)
            .saturating_add(self.age_only)
    }

    /// Total pairs evaluated across included + excluded `stdage_unknown` pairs.
    pub const fn total(self) -> u32 {
        self.included().saturating_add(self.stdage_unknown)
    }
}

impl Canonical for NullCellCounts {
    fn to_value(&self) -> Value {
        obj([
            ("age_only", self.age_only.to_value()),
            ("exact", self.exact.to_value()),
            ("pooled_origin", self.pooled_origin.to_value()),
            ("stdage_unknown", self.stdage_unknown.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["age_only", "exact", "pooled_origin", "stdage_unknown"])?;
        Ok(Self {
            exact: read_field(value, "exact")?,
            pooled_origin: read_field(value, "pooled_origin")?,
            age_only: read_field(value, "age_only")?,
            stdage_unknown: read_field(value, "stdage_unknown")?,
        })
    }
}

/// Held-out paired skill test per `(candidate, axis, score)` (`ADR-GROW-09`, `B3D-WP-05a-14`,
/// `B3D-LEAD-13b`).
#[derive(Clone, Debug, PartialEq)]
pub struct SkillTest {
    pub panel: SnapshotDigest,
    pub clusters: u32,
    pub score: Score,
    pub vs_null: PairedBound,
    pub vs_inflated_single: PairedBound,
    pub null_cells: NullCellCounts,
}

impl SkillTest {
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        self.vs_null.validate()?;
        self.vs_inflated_single.validate()?;
        Ok(())
    }
}

impl Canonical for SkillTest {
    fn to_value(&self) -> Value {
        obj([
            ("clusters", self.clusters.to_value()),
            ("null_cells", self.null_cells.to_value()),
            ("panel", self.panel.to_value()),
            ("score", self.score.to_value()),
            ("vs_inflated_single", self.vs_inflated_single.to_value()),
            ("vs_null", self.vs_null.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "clusters",
                "null_cells",
                "panel",
                "score",
                "vs_inflated_single",
                "vs_null",
            ],
        )?;
        Ok(Self {
            panel: read_field(value, "panel")?,
            clusters: read_field(value, "clusters")?,
            score: read_field(value, "score")?,
            vs_null: read_field(value, "vs_null")?,
            vs_inflated_single: read_field(value, "vs_inflated_single")?,
            null_cells: read_field(value, "null_cells")?,
        })
    }
}

/// Persisted per-axis diagnostics and held-out skill records (`ADR-GROW-09`, `INV-GROW-14`,
/// `B3D-WP-05a-14`). `preferred` promotion policy (`FFOREST-REF-712`) belongs to `BD-172`.
#[derive(Clone, Debug, PartialEq)]
pub struct FamilyUpdate {
    pub axis: FluxAxis,
    pub corpus: CorpusId,
    pub ess_over_n: f32,
    pub log_bf: Vec<(ModelCandidateId, f64)>,
    pub skill: Vec<(ModelCandidateId, SkillTest)>,
    pub preferred: Option<ModelCandidateId>,
}

impl FamilyUpdate {
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        if !self.ess_over_n.is_finite() {
            return Err(ref_218("growth.inventory.family_update.ess_over_n"));
        }
        for (_, bf) in &self.log_bf {
            if !bf.is_finite() {
                return Err(ref_218("growth.inventory.family_update.log_bf"));
            }
        }
        for (_, st) in &self.skill {
            st.validate()?;
        }
        Ok(())
    }
}

impl Canonical for FamilyUpdate {
    fn to_value(&self) -> Value {
        let log_bf = Value::Array(
            self.log_bf
                .iter()
                .map(|(id, bf)| Value::Array(vec![id.to_value(), canon_f64(*bf).to_value()]))
                .collect(),
        );
        let skill = Value::Array(
            self.skill
                .iter()
                .map(|(id, st)| Value::Array(vec![id.to_value(), st.to_value()]))
                .collect(),
        );
        obj([
            ("axis", self.axis.to_value()),
            ("corpus", self.corpus.to_value()),
            ("ess_over_n", f64::from(canon_f32(self.ess_over_n)).to_value()),
            ("log_bf", log_bf),
            (
                "preferred",
                self.preferred.map_or(Value::Null, |id| id.to_value()),
            ),
            ("skill", skill),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["axis", "corpus", "ess_over_n", "log_bf", "preferred", "skill"],
        )?;
        let ess_over_n = read_finite_f32(
            value.get("ess_over_n").expect("required"),
            "FamilyUpdate.ess_over_n",
        )?;
        let raw_bf = value
            .get("log_bf")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "FamilyUpdate.log_bf must be an array"))?;
        let mut log_bf = Vec::with_capacity(raw_bf.len());
        for item in raw_bf {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "log_bf entry must be [id, f64]"))?;
            log_bf.push((
                ModelCandidateId::from_value(&pair[0])?,
                read_finite_f64(&pair[1], "FamilyUpdate.log_bf")?,
            ));
        }
        let raw_skill = value
            .get("skill")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "FamilyUpdate.skill must be an array"))?;
        let mut skill = Vec::with_capacity(raw_skill.len());
        for item in raw_skill {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "skill entry must be [id, SkillTest]"))?;
            skill.push((
                ModelCandidateId::from_value(&pair[0])?,
                SkillTest::from_value(&pair[1])?,
            ));
        }
        let pref_val = value.get("preferred").expect("required");
        let preferred = if matches!(pref_val, Value::Null) {
            None
        } else {
            Some(ModelCandidateId::from_value(pref_val)?)
        };
        Ok(Self {
            axis: read_field(value, "axis")?,
            corpus: read_field(value, "corpus")?,
            ess_over_n,
            log_bf,
            skill,
            preferred,
        })
    }
}

/// Persisted `FMT-BELIEF-1` biological-capital roll-forward DTO carrying [`ExactQty`] flows over
/// an [`AgeProductCell`] and [`Period`] (§14.4, `ADR-GROW-08`, `BD-159`).
///
/// Kept additive beside [`super::RollForward`] (which retains `InventoryPeriod` and admitted
/// `MeasuredQty` values for `advance_inventory`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RollForwardRecord {
    pub cell: AgeProductCell,
    pub period: Period,
    pub opening: ExactQty,
    pub growth: ExactQty,
    pub mortality: ExactQty,
    pub harvest: ExactQty,
    pub remeasure: ExactQty,
    pub reclass_in: ExactQty,
    pub reclass_out: ExactQty,
    pub closing: ExactQty,
}

impl Canonical for RollForwardRecord {
    fn to_value(&self) -> Value {
        obj([
            ("cell", self.cell.to_value()),
            ("closing", self.closing.to_value()),
            ("growth", self.growth.to_value()),
            ("harvest", self.harvest.to_value()),
            ("mortality", self.mortality.to_value()),
            ("opening", self.opening.to_value()),
            ("period", self.period.to_value()),
            ("reclass_in", self.reclass_in.to_value()),
            ("reclass_out", self.reclass_out.to_value()),
            ("remeasure", self.remeasure.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "cell",
                "closing",
                "growth",
                "harvest",
                "mortality",
                "opening",
                "period",
                "reclass_in",
                "reclass_out",
                "remeasure",
            ],
        )?;
        Ok(Self {
            cell: read_field(value, "cell")?,
            period: read_field(value, "period")?,
            opening: read_field(value, "opening")?,
            growth: read_field(value, "growth")?,
            mortality: read_field(value, "mortality")?,
            harvest: read_field(value, "harvest")?,
            remeasure: read_field(value, "remeasure")?,
            reclass_in: read_field(value, "reclass_in")?,
            reclass_out: read_field(value, "reclass_out")?,
            closing: read_field(value, "closing")?,
        })
    }
}

/// Strict P-8 canonical JSON v1 codec for `FMT-BELIEF-1` records (`BD-159`, `B3D-WP-05a-12`).
///
/// Rejects non-canonical key order, unknown keys, duplicate keys, non-minimal numbers, trailing
/// bytes, truncated input, and non-finite floats with `FFOREST-REF-218` (exit 8). Domain
/// validation runs on both directions so `BeliefSpec` preserves `FFOREST-REF-715` (exit 3) when
/// `qmc_axes.len() > MAX_SOBOL_DIM` and `FFOREST-REF-718` (exit 3) on unsupported scale tuples.
pub mod fmt_belief {
    use super::*;

    /// Marker trait for persisted `FMT-BELIEF-1` records (projections are deliberately excluded).
    pub trait BeliefRecord: Canonical + Sized {
        #[allow(clippy::result_large_err)]
        fn validate_record(&self) -> Result<(), Refusal> {
            Ok(())
        }
    }

    impl BeliefRecord for BeliefSpec {
        fn validate_record(&self) -> Result<(), Refusal> {
            self.validate()
        }
    }

    impl BeliefRecord for EvidenceCut {
        fn validate_record(&self) -> Result<(), Refusal> {
            self.validate()
        }
    }

    impl BeliefRecord for GrowthFamily {
        fn validate_record(&self) -> Result<(), Refusal> {
            if self.id != self.compute_id() {
                return Err(ref_218("growth.inventory.fmt_belief.family_id_mismatch"));
            }
            for bundle in &self.bundles {
                if bundle.id != bundle.compute_id() {
                    return Err(ref_218("growth.inventory.fmt_belief.bundle_id_mismatch"));
                }
            }
            Ok(())
        }
    }

    impl BeliefRecord for AxisMember {
        fn validate_record(&self) -> Result<(), Refusal> {
            self.validity.validate()
        }
    }

    impl BeliefRecord for ResponseCard {
        fn validate_record(&self) -> Result<(), Refusal> {
            self.validate()
        }
    }

    impl BeliefRecord for FamilyUpdate {
        fn validate_record(&self) -> Result<(), Refusal> {
            self.validate()
        }
    }

    impl BeliefRecord for RollForwardRecord {}

    impl BeliefRecord for Evidence {
        fn validate_record(&self) -> Result<(), Refusal> {
            self.validate()
        }
    }

    impl BeliefRecord for RealizationSet {
        fn validate_record(&self) -> Result<(), Refusal> {
            self.validate()
        }
    }

    /// Validate and encode a `FMT-BELIEF-1` record as canonical P-8 JSON v1 bytes.
    #[allow(clippy::result_large_err)]
    pub fn encode<T: BeliefRecord>(record: &T) -> Result<Vec<u8>, Refusal> {
        record.validate_record()?;
        canonical::to_bytes(record)
            .map_err(|_| ref_218("growth.inventory.fmt_belief.encode"))
    }

    /// Decode and validate a `FMT-BELIEF-1` record from canonical P-8 JSON v1 bytes.
    #[allow(clippy::result_large_err)]
    pub fn decode<T: BeliefRecord>(bytes: &[u8]) -> Result<T, Refusal> {
        let record: T = canonical::from_bytes(bytes)
            .map_err(|_| ref_218("growth.inventory.fmt_belief.decode"))?;
        record.validate_record()?;
        let reencoded = canonical::to_bytes(&record)
            .map_err(|_| ref_218("growth.inventory.fmt_belief.reencode"))?;
        if reencoded != bytes {
            return Err(ref_218("growth.inventory.fmt_belief.noncanonical"));
        }
        Ok(record)
    }
}
