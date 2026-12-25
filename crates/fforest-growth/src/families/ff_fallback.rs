//! Contingent `KILL-FF-GROWTH` fallback: interval-bounded empirical FIA yield-table family
//! (`BD-847`, §14.8, `B3D-WP-10-47`, `B3D-LEAD-19c`, `B3D-FINAL-20`).
//!
//! Pure K1 module (zero I/O, zero `fforest-ingest`, zero `fforest-ledger`). Fits one empirical
//! per-cell table `AxisMember` for each untreated `FluxAxis` (`DiameterGrowth`, `HeightGrowth`,
//! `BackgroundMortality`, `Ingrowth`) on a frozen Gulf South `FiaPairCorpus` training cut only,
//! enforcing `BD-167`'s `check_holdout_lineage` (`FFOREST-REF-717`, exit 3) before any cell fit.
//!
//! Every member's colour is strictly `Color::Estimated` with recorded 80% training-coverage
//! `[lo, hi]` interval bounds and `EvidenceClass::ModelledCalibrated` (§14.4 L3 cap). No member
//! may carry `Verified` or `Validated` colour. `ff_growth_fallback_select` returns the fallback
//! family only when a `KILL-FF-GROWTH` assessment has fired.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::data_contract::{
    CauseProtocol, CensoringRecord, DbhProtocol, EcoUnitCode, EvalType, FIA_UNIT_FEET,
    FIA_UNIT_INCHES, FIA_UNIT_MM_PER_YEAR, FIA_UNIT_SQFT_PER_ACRE, FIA_UNIT_TREES_PER_ACRE,
    FMT_FIAPAIR_1_DOMAIN, FiaEpochEntry, FiaHoldoutManifest, FiaPairCond, FiaPairCorpus,
    FiaPairRow, FiaPairTree, FiaSnapshotRef, FiaTreeStatus, SpeciesCode, StateCode,
    StemMeasurementProtocol,
};
use fforest_core::ids::{
    CardRef, Digest32, EstimatorId, Fips, GrowthFamilyId, MemberId, Sha256, SourceId, SourceRef,
    SupportRef,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{
    BasisSet, Color, DistSpec, EvidenceClass, Interval, Known, QtyValue, Ratio, UnknownWhy,
};

use crate::cards::GROWTH_CARD_DOMAIN;
use crate::cards::growth::{ClimateClassSet, GrowthValidity, RegimeClassSet, ReleaseSupport};
use crate::families::{
    AxisMember, AxisSelection, CoherenceBundle, CoherenceMode, DataLineage, FluxAxis, FormLineage,
    GrowthFamily,
};
use crate::fit::candidate::FormSpecHash;
use crate::fit::cluster::Cr1Covariance;
use crate::fit::contract::FitReceipt;
use crate::fit::design::check_holdout_lineage;
use crate::fit::{
    GrowthEstimand, GrowthEstimatorKind, GrowthFitContract, HeightChangeRule, MortalityEstimand,
};
use crate::state::SealedMemberHash;

/// The four untreated axes fitted by the `KILL-FF-GROWTH` fallback family (`BD-847`).
pub const FF_FALLBACK_AXES: [FluxAxis; 4] = [
    FluxAxis::DiameterGrowth,
    FluxAxis::HeightGrowth,
    FluxAxis::BackgroundMortality,
    FluxAxis::Ingrowth,
];

/// Declared training-coverage level for per-cell empirical `[lo, hi]` intervals (`BD-847` B3
/// reading: 80% coverage, matching `GATE-GROW-HOLDOUT-01`).
pub const FF_FALLBACK_DECLARED_COVERAGE: f64 = 0.80;

/// Management-mixture regime tag recorded in `GrowthValidity.regimes` (`FACT X-B2-7`, `BD-847`).
pub const FF_FALLBACK_MANAGEMENT_REGIME: &str = "fia-observed-management-mixture";

/// Estimator identifier for `Color::Estimated`.
pub const FF_FALLBACK_ESTIMATOR_ID: &str = "fia-empirical-yield-table-v1";

/// Card kind tag inside canonical P-8 `FMT-BELIEF-1` fallback yield cards.
pub const FF_FALLBACK_CARD_KIND: &str = "fia-empirical-yield-table-v1";

/// Domain label for `FormSpecHash` of the empirical yield-table form and cell key.
pub const FF_FALLBACK_FORM_DOMAIN: &str = "FMT-BELIEF-1/ff_fallback_form";

/// Domain label for deterministic sealed hashes of fallback members.
pub const FF_FALLBACK_SEALED_DOMAIN: &str = "FMT-BELIEF-1/ff_fallback_sealed";

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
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

// ----------------------------------------------------------------------------- Cell key & bounds

/// Cell key on S0 `FiaPairCond` fields at the previous visit (`BD-847` Scope §2):
/// 5-year age class `⌊stdage_y / 5⌋ × siteclcd × stdorgcd`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YieldCellKey {
    pub age_class: u16,
    pub siteclcd: u8,
    pub stdorgcd: u8,
}

impl YieldCellKey {
    /// Extract cell key from a condition; returns `None` when `stdage_y` or `siteclcd` is `Unknown`.
    pub fn from_cond(cond: &FiaPairCond) -> Option<Self> {
        let age = match cond.stdage_y {
            Known::Is(y) => y / 5,
            Known::Unknown(_) => return None,
        };
        let site = match cond.siteclcd {
            Known::Is(s) => s,
            Known::Unknown(_) => return None,
        };
        Some(Self {
            age_class: age,
            siteclcd: site,
            stdorgcd: cond.stdorgcd,
        })
    }
}

impl Canonical for YieldCellKey {
    fn to_value(&self) -> Value {
        obj([
            ("age_class", self.age_class.to_value()),
            ("siteclcd", self.siteclcd.to_value()),
            ("stdorgcd", self.stdorgcd.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["age_class", "siteclcd", "stdorgcd"])?;
        Ok(Self {
            age_class: read_field(value, "age_class")?,
            siteclcd: read_field(value, "siteclcd")?,
            stdorgcd: read_field(value, "stdorgcd")?,
        })
    }
}

/// Empirical 5-year cell estimate with an 80%-coverage interval `[lo, hi]` (`lo <= point <= hi`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct YieldCellBound {
    pub lo: f64,
    pub point: f64,
    pub hi: f64,
    pub n: u64,
}

impl YieldCellBound {
    /// Fit one cell bound from a non-empty slice of finite observations (order-independent).
    pub(crate) fn from_samples(samples: &[f64]) -> Result<Self, Refusal> {
        if samples.is_empty() || !samples.iter().all(|v| v.is_finite()) {
            return Err(ref_218("growth.families.ff_fallback.cell_samples"));
        }
        let mut sorted: Vec<f64> = samples.iter().copied().map(canon_f64).collect();
        sorted.sort_by(f64::total_cmp);
        let n = sorted.len();
        let sum: f64 = sorted.iter().copied().sum();
        let mean = canon_f64(sum / (n as f64));
        // Empirical 80% central interval [p10, p90]: choose inclusive indices so at least 80% of
        // training observations satisfy lo <= x <= hi and lo <= mean <= hi always holds.
        let tail_drop = n / 10; // drops at most 10% on each side -> >= 80% inside
        let lo_idx = tail_drop.min(n - 1);
        let hi_idx = (n - 1).saturating_sub(tail_drop).max(lo_idx);
        let lo = canon_f64(sorted[lo_idx].min(mean));
        let hi = canon_f64(sorted[hi_idx].max(mean));
        if !(lo.is_finite() && mean.is_finite() && hi.is_finite() && lo <= mean && mean <= hi) {
            return Err(ref_218("growth.families.ff_fallback.cell_bound_invariant"));
        }
        Ok(Self {
            lo,
            point: mean,
            hi,
            n: n as u64,
        })
    }

    pub fn is_valid(&self) -> bool {
        self.n > 0
            && self.lo.is_finite()
            && self.point.is_finite()
            && self.hi.is_finite()
            && self.lo <= self.point
            && self.point <= self.hi
    }
}

impl Canonical for YieldCellBound {
    fn to_value(&self) -> Value {
        obj([
            ("hi", self.hi.to_value()),
            ("lo", self.lo.to_value()),
            ("n", self.n.to_value()),
            ("point", self.point.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["hi", "lo", "n", "point"])?;
        let bound = Self {
            lo: read_field(value, "lo")?,
            point: read_field(value, "point")?,
            hi: read_field(value, "hi")?,
            n: read_field(value, "n")?,
        };
        if !bound.is_valid() {
            return Err(CanonicalError::new(0, "invalid YieldCellBound"));
        }
        Ok(bound)
    }
}

/// Which pooling tier resolved an empty cell lookup (`BD-847` Scope §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellLookupTier {
    Exact,
    PooledOrigin,
    PooledAgeOnly,
    Global,
}

/// Counters tracking Unknown-key exclusions and empty-cell pooling fallbacks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FallbackCounters {
    pub unknown_key_conds: u64,
    pub pooled_origin_fallbacks: u64,
    pub pooled_age_only_fallbacks: u64,
    pub global_fallbacks: u64,
}

impl Canonical for FallbackCounters {
    fn to_value(&self) -> Value {
        obj([
            (
                "global_fallbacks",
                self.global_fallbacks.to_value(),
            ),
            (
                "pooled_age_only_fallbacks",
                self.pooled_age_only_fallbacks.to_value(),
            ),
            (
                "pooled_origin_fallbacks",
                self.pooled_origin_fallbacks.to_value(),
            ),
            ("unknown_key_conds", self.unknown_key_conds.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "global_fallbacks",
                "pooled_age_only_fallbacks",
                "pooled_origin_fallbacks",
                "unknown_key_conds",
            ],
        )?;
        Ok(Self {
            unknown_key_conds: read_field(value, "unknown_key_conds")?,
            pooled_origin_fallbacks: read_field(value, "pooled_origin_fallbacks")?,
            pooled_age_only_fallbacks: read_field(value, "pooled_age_only_fallbacks")?,
            global_fallbacks: read_field(value, "global_fallbacks")?,
        })
    }
}

/// Hierarchical empirical per-cell yield table for one untreated axis (`BD-847` Scope §2–§3).
#[derive(Clone, Debug, PartialEq)]
pub struct FallbackYieldTable {
    pub exact_cells: Vec<(YieldCellKey, YieldCellBound)>,
    pub age_site_cells: Vec<((u16, u8), YieldCellBound)>,
    pub age_only_cells: Vec<(u16, YieldCellBound)>,
    pub global_bound: YieldCellBound,
}

impl FallbackYieldTable {
    /// Look up a cell key with the §2 fallback cascade:
    /// exact `(age_class, siteclcd, stdorgcd)` → pooled `(age_class, siteclcd)` over origin →
    /// pooled `age_class` alone → global training bound.
    pub fn lookup(&self, key: YieldCellKey) -> (YieldCellBound, CellLookupTier) {
        if let Some((_, b)) = self.exact_cells.iter().find(|(k, _)| *k == key) {
            return (*b, CellLookupTier::Exact);
        }
        if let Some((_, b)) = self
            .age_site_cells
            .iter()
            .find(|((a, s), _)| *a == key.age_class && *s == key.siteclcd)
        {
            return (*b, CellLookupTier::PooledOrigin);
        }
        if let Some((_, b)) = self.age_only_cells.iter().find(|(a, _)| *a == key.age_class) {
            return (*b, CellLookupTier::PooledAgeOnly);
        }
        (self.global_bound, CellLookupTier::Global)
    }

    /// Lookup while recording any empty-cell fallback into `counters`.
    pub fn lookup_counted(
        &self,
        key: YieldCellKey,
        counters: &mut FallbackCounters,
    ) -> (YieldCellBound, CellLookupTier) {
        let (bound, tier) = self.lookup(key);
        match tier {
            CellLookupTier::Exact => {}
            CellLookupTier::PooledOrigin => counters.pooled_origin_fallbacks += 1,
            CellLookupTier::PooledAgeOnly => counters.pooled_age_only_fallbacks += 1,
            CellLookupTier::Global => counters.global_fallbacks += 1,
        }
        (bound, tier)
    }

    /// Global envelope `[min lo, max hi]` across all exact cells.
    pub fn envelope(&self) -> (f64, f64) {
        let mut lo = self.global_bound.lo;
        let mut hi = self.global_bound.hi;
        for (_, b) in &self.exact_cells {
            if b.lo < lo {
                lo = b.lo;
            }
            if b.hi > hi {
                hi = b.hi;
            }
        }
        (canon_f64(lo), canon_f64(hi))
    }
}

impl Canonical for FallbackYieldTable {
    fn to_value(&self) -> Value {
        let exact = Value::Array(
            self.exact_cells
                .iter()
                .map(|(k, b)| Value::Array(vec![k.to_value(), b.to_value()]))
                .collect(),
        );
        let age_site = Value::Array(
            self.age_site_cells
                .iter()
                .map(|((a, s), b)| {
                    Value::Array(vec![
                        Value::Array(vec![a.to_value(), s.to_value()]),
                        b.to_value(),
                    ])
                })
                .collect(),
        );
        let age_only = Value::Array(
            self.age_only_cells
                .iter()
                .map(|(a, b)| Value::Array(vec![a.to_value(), b.to_value()]))
                .collect(),
        );
        obj([
            ("age_only_cells", age_only),
            ("age_site_cells", age_site),
            ("exact_cells", exact),
            ("global_bound", self.global_bound.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["age_only_cells", "age_site_cells", "exact_cells", "global_bound"],
        )?;
        let exact_arr = value
            .get("exact_cells")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "exact_cells array"))?;
        let mut exact_cells = Vec::with_capacity(exact_arr.len());
        for item in exact_arr {
            let pair = item
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "exact_cells pair"))?;
            exact_cells.push((
                YieldCellKey::from_value(&pair[0])?,
                YieldCellBound::from_value(&pair[1])?,
            ));
        }

        let as_arr = value
            .get("age_site_cells")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "age_site_cells array"))?;
        let mut age_site_cells = Vec::with_capacity(as_arr.len());
        for item in as_arr {
            let pair = item
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "age_site_cells pair"))?;
            let kpair = pair[0]
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "age_site key"))?;
            age_site_cells.push((
                (u16::from_value(&kpair[0])?, u8::from_value(&kpair[1])?),
                YieldCellBound::from_value(&pair[1])?,
            ));
        }

        let ao_arr = value
            .get("age_only_cells")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "age_only_cells array"))?;
        let mut age_only_cells = Vec::with_capacity(ao_arr.len());
        for item in ao_arr {
            let pair = item
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "age_only_cells pair"))?;
            age_only_cells.push((
                u16::from_value(&pair[0])?,
                YieldCellBound::from_value(&pair[1])?,
            ));
        }

        Ok(Self {
            exact_cells,
            age_site_cells,
            age_only_cells,
            global_bound: read_field(value, "global_bound")?,
        })
    }
}

// ----------------------------------------------------------------------------- Card & family types

/// Canonical P-8 `GrowthCard` emitted for each `KILL-FF-GROWTH` empirical yield-table member.
/// Cites its `FitReceipt` (`FMT-FITREC-1`) by digest, records its `GrowthValidity` box (with
/// `RegimeClassSet` declaring `fia-observed-management-mixture`), records `Color::Estimated`, and
/// stores the per-cell empirical `[lo, hi]` bounds and fallback counts.
#[derive(Clone, Debug, PartialEq)]
pub struct FallbackYieldCard {
    pub kind: String,
    pub axis: FluxAxis,
    pub form: FormSpecHash,
    pub receipt_digest: Digest32,
    pub validity: GrowthValidity,
    pub source: SourceRef,
    pub evidence: EvidenceClass,
    pub color: Color,
    pub declared_coverage: f64,
    pub realized_training_coverage: f64,
    pub counters: FallbackCounters,
    pub table: FallbackYieldTable,
}

impl FallbackYieldCard {
    /// Encode as canonical P-8 JSON bytes and derive `CardRef = derive_key("GrowthCard")`.
    pub fn to_p8_and_ref(&self) -> Result<(Vec<u8>, CardRef), Refusal> {
        if self.kind != FF_FALLBACK_CARD_KIND {
            return Err(ref_218("growth.families.ff_fallback.card.kind"));
        }
        ensure_estimated_only(&self.color)?;
        if self.evidence != EvidenceClass::ModelledCalibrated {
            return Err(ref_218("growth.families.ff_fallback.card.evidence_cap"));
        }
        self.validity.validate()?;
        let bytes =
            canonical::to_bytes(self).map_err(|_| ref_218("growth.families.ff_fallback.card.p8"))?;
        let card_ref = CardRef(Digest32::derive(GROWTH_CARD_DOMAIN, &bytes));
        Ok((bytes, card_ref))
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let card: Self = canonical::from_bytes(bytes)
            .map_err(|_| ref_218("growth.families.ff_fallback.card.decode"))?;
        ensure_estimated_only(&card.color)?;
        Ok(card)
    }
}

impl Canonical for FallbackYieldCard {
    fn to_value(&self) -> Value {
        obj([
            ("axis", self.axis.to_value()),
            ("color", self.color.to_value()),
            ("counters", self.counters.to_value()),
            ("declared_coverage", self.declared_coverage.to_value()),
            ("evidence", self.evidence.to_value()),
            ("form", self.form.0.to_value()),
            ("kind", self.kind.to_value()),
            (
                "realized_training_coverage",
                self.realized_training_coverage.to_value(),
            ),
            ("receipt_digest", self.receipt_digest.to_value()),
            ("source", self.source.to_value()),
            ("table", self.table.to_value()),
            ("validity", self.validity.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "axis",
                "color",
                "counters",
                "declared_coverage",
                "evidence",
                "form",
                "kind",
                "realized_training_coverage",
                "receipt_digest",
                "source",
                "table",
                "validity",
            ],
        )?;
        Ok(Self {
            kind: read_field(value, "kind")?,
            axis: read_field(value, "axis")?,
            form: FormSpecHash(read_field(value, "form")?),
            receipt_digest: read_field(value, "receipt_digest")?,
            validity: read_field(value, "validity")?,
            source: read_field(value, "source")?,
            evidence: read_field(value, "evidence")?,
            color: read_field(value, "color")?,
            declared_coverage: read_field(value, "declared_coverage")?,
            realized_training_coverage: read_field(value, "realized_training_coverage")?,
            counters: read_field(value, "counters")?,
            table: read_field(value, "table")?,
        })
    }
}

/// Complete per-axis artifact bundle for one fallback member.
#[derive(Clone, Debug, PartialEq)]
pub struct FallbackMemberArtifact {
    pub member: AxisMember,
    pub color: Color,
    pub card: FallbackYieldCard,
    pub receipt: FitReceipt,
    pub receipt_digest: Digest32,
}

impl Canonical for FallbackMemberArtifact {
    fn to_value(&self) -> Value {
        obj([
            ("card", self.card.to_value()),
            ("color", self.color.to_value()),
            ("member", self.member.to_value()),
            ("receipt", self.receipt.to_value()),
            ("receipt_digest", self.receipt_digest.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["card", "color", "member", "receipt", "receipt_digest"],
        )?;
        Ok(Self {
            member: read_field(value, "member")?,
            color: read_field(value, "color")?,
            card: read_field(value, "card")?,
            receipt: read_field(value, "receipt")?,
            receipt_digest: read_field(value, "receipt_digest")?,
        })
    }
}

/// Persisted `FMT-BELIEF-1` P-8 bundle of the `KILL-FF-GROWTH` fallback `GrowthFamily` together
/// with its four `AxisMember`s, cards, colours, and `FitReceipt`s.
#[derive(Clone, Debug, PartialEq)]
pub struct FallbackFamilyBundle {
    pub family: GrowthFamily,
    pub members: Vec<FallbackMemberArtifact>,
}

impl FallbackFamilyBundle {
    pub fn to_p8(&self) -> Result<Vec<u8>, Refusal> {
        self.verify()?;
        canonical::to_bytes(self).map_err(|_| ref_218("growth.families.ff_fallback.bundle.p8"))
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let bundle: Self = canonical::from_bytes(bytes)
            .map_err(|_| ref_218("growth.families.ff_fallback.bundle.decode"))?;
        bundle.verify()?;
        Ok(bundle)
    }

    /// Re-check all `BD-847` invariants: exact `GrowthFamilyId`, all 4 untreated axes, every
    /// member strictly `Color::Estimated` + `EvidenceClass::ModelledCalibrated`, valid card &
    /// receipt digests, and valid finite cell bounds (`lo <= point <= hi`).
    pub fn verify(&self) -> Result<(), Refusal> {
        if self.family.compute_id() != self.family.id {
            return Err(ref_218("growth.families.ff_fallback.family_id_mismatch"));
        }
        if self.members.len() != FF_FALLBACK_AXES.len() {
            return Err(ref_218("growth.families.ff_fallback.axis_count"));
        }
        for (expected_axis, artifact) in FF_FALLBACK_AXES.iter().zip(&self.members) {
            if artifact.member.axis != *expected_axis {
                return Err(ref_218("growth.families.ff_fallback.axis_order"));
            }
            ensure_estimated_only(&artifact.color)?;
            ensure_estimated_only(&artifact.card.color)?;
            if artifact.member.evidence != EvidenceClass::ModelledCalibrated {
                return Err(ref_218("growth.families.ff_fallback.evidence_not_l3"));
            }
            let (_, card_ref) = artifact.card.to_p8_and_ref()?;
            if card_ref != artifact.member.card {
                return Err(ref_218("growth.families.ff_fallback.card_ref_mismatch"));
            }
            let r_dig = artifact.receipt.digest()?;
            if r_dig != artifact.receipt_digest || r_dig != artifact.card.receipt_digest {
                return Err(ref_218("growth.families.ff_fallback.receipt_digest_mismatch"));
            }
            if !artifact.receipt.converged {
                return Err(ref_218("growth.families.ff_fallback.unconverged_member"));
            }
            for (_, b) in &artifact.card.table.exact_cells {
                if !b.is_valid() {
                    return Err(ref_218("growth.families.ff_fallback.invalid_cell_bound"));
                }
            }
        }
        Ok(())
    }
}

impl Canonical for FallbackFamilyBundle {
    fn to_value(&self) -> Value {
        obj([
            ("family", self.family.to_value()),
            ("members", self.members.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["family", "members"])?;
        Ok(Self {
            family: read_field(value, "family")?,
            members: read_field(value, "members")?,
        })
    }
}

/// Outcome of fitting the `KILL-FF-GROWTH` fallback family.
/// When any axis fit fails to converge (e.g. zero usable observations), `bundle` is `None` while
/// per-axis receipts record `converged = false` (`BD-847` Scope §3).
#[derive(Clone, Debug, PartialEq)]
pub struct FallbackFitOutcome {
    pub bundle: Option<FallbackFamilyBundle>,
    pub receipts: Vec<(FluxAxis, FitReceipt)>,
}

/// Refuse any non-`Estimated` colour (`Verified` or `Validated`) on a `KILL-FF-GROWTH` fallback
/// member (`BD-847`: "Estimated only", never Certified).
pub fn ensure_estimated_only(color: &Color) -> Result<(), Refusal> {
    match color {
        Color::Estimated { .. } => Ok(()),
        Color::Verified { .. } | Color::Validated { .. } => {
            Err(ref_218("growth.families.ff_fallback.color_must_be_estimated"))
        }
    }
}

/// Pure selection rule (`BD-847` Scope §5, `B3D-WP-10-47`): returns `fallback` iff a
/// `KILL-FF-GROWTH` assessment has fired; otherwise keeps `current`.
pub const fn ff_growth_fallback_select(
    fired: bool,
    current: GrowthFamilyId,
    fallback: GrowthFamilyId,
) -> GrowthFamilyId {
    if fired { fallback } else { current }
}

/// Assemble a `KILL-FF-GROWTH` [`FallbackFamilyBundle`] from four per-axis members, refusing any
/// member whose colour is `Verified` or `Validated` (`FFOREST-REF-218`).
pub fn assemble_fallback_family(
    members: Vec<FallbackMemberArtifact>,
) -> Result<FallbackFamilyBundle, Refusal> {
    if members.len() != FF_FALLBACK_AXES.len() {
        return Err(ref_218("growth.families.ff_fallback.assemble.axis_count"));
    }
    let mut axes = Vec::with_capacity(members.len());
    let mut selection_entries = Vec::with_capacity(members.len());
    let mut sealed: Vec<SealedMemberHash> = Vec::with_capacity(members.len());

    for (expected_axis, artifact) in FF_FALLBACK_AXES.iter().zip(&members) {
        if artifact.member.axis != *expected_axis {
            return Err(ref_218("growth.families.ff_fallback.assemble.axis_order"));
        }
        ensure_estimated_only(&artifact.color)?;
        ensure_estimated_only(&artifact.card.color)?;
        if artifact.member.evidence != EvidenceClass::ModelledCalibrated {
            return Err(ref_218("growth.families.ff_fallback.assemble.evidence_cap"));
        }
        let unit_weight =
            Ratio::new(1, 1).map_err(|_| ref_218("growth.families.ff_fallback.weight"))?;
        axes.push((*expected_axis, vec![(artifact.member.id.clone(), unit_weight)]));
        selection_entries.push((*expected_axis, artifact.member.id.clone()));
        let mut sealed_payload = Vec::new();
        sealed_payload.extend_from_slice(artifact.member.id.as_str().as_bytes());
        sealed_payload.extend_from_slice(&artifact.member.card.0.0);
        sealed.push(Digest32::derive(FF_FALLBACK_SEALED_DOMAIN, &sealed_payload));
    }

    let selection = AxisSelection::new(selection_entries)
        .map_err(|_| ref_218("growth.families.ff_fallback.assemble.selection"))?;
    let param_cov = Digest32::derive(FF_FALLBACK_SEALED_DOMAIN, b"param_cov:empirical_table_v1");
    let cross_invariants =
        Digest32::derive(FF_FALLBACK_SEALED_DOMAIN, b"cross_invariants:empirical_table_v1");
    let bundle_row = CoherenceBundle::new(
        CoherenceMode::CoherentJoint,
        selection,
        param_cov,
        cross_invariants,
        None,
    );
    let family = GrowthFamily::new(axes, vec![bundle_row], sealed);
    let out = FallbackFamilyBundle { family, members };
    out.verify()?;
    Ok(out)
}

// ----------------------------------------------------------------------------- Training-cut fitter

fn data_lineage_from_corpus(corpus: &FiaPairCorpus) -> Result<DataLineage, Refusal> {
    if corpus.evalids.is_empty() {
        return Err(ref_218("growth.families.ff_fallback.no_evalids"));
    }
    let triples = Value::Array(
        corpus
            .evalids
            .iter()
            .map(|(state, kind, id)| {
                Value::Array(vec![state.to_value(), kind.to_value(), id.to_value()])
            })
            .collect(),
    );
    let bytes = canonical::encode(&triples)
        .map_err(|_| ref_218("growth.families.ff_fallback.eval_set_encode"))?;
    let distinct: BTreeSet<(StateCode, u32)> = corpus
        .evalids
        .iter()
        .map(|&(state, _, eval)| (state, eval))
        .collect();
    Ok(DataLineage::Fia {
        snapshot: Digest32::derive(FMT_FIAPAIR_1_DOMAIN, &corpus.snapshot_sha256.0),
        evalids: distinct.into_iter().collect(),
        evalids_hash: Digest32::derive("EvalSetHash", &bytes),
    })
}

fn percentile_1_99(values: &[f64]) -> Result<(f64, f64), Refusal> {
    if values.is_empty() || !values.iter().all(|v| v.is_finite()) {
        return Err(ref_218("growth.families.ff_fallback.validity_empty"));
    }
    let mut s: Vec<f64> = values.iter().copied().map(canon_f64).collect();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    let lo_idx = ((n - 1) / 100).min(n - 1);
    let hi_idx = (((n - 1) * 99) / 100).clamp(lo_idx, n - 1);
    Ok((canon_f64(s[lo_idx]), canon_f64(s[hi_idx])))
}

fn compute_training_validity(
    sorted_pairs: &[&FiaPairRow],
    fit_digest: Digest32,
    support: SupportRef,
) -> Result<GrowthValidity, Refusal> {
    let mut site_indices = Vec::new();
    let mut ages = Vec::new();
    let mut bas = Vec::new();
    let mut dbhs = Vec::new();
    let mut climates = BTreeSet::new();

    for row in sorted_pairs {
        if let Known::Is(ref eco) = row.eco_unit {
            climates.insert(eco.0.clone());
        }
        for cond in &row.conds {
            if let Known::Is(ref si) = cond.si_ft {
                site_indices.push(si.v);
            }
            if let Known::Is(age) = cond.stdage_y {
                ages.push(f64::from(age));
            }
        }
        for stem in &row.stems {
            bas.push(stem.condition_ba.v);
            if let Some(ref prev) = stem.prev_dbh {
                dbhs.push(prev.v);
            }
            if let Known::Is(ref d) = stem.dbh {
                dbhs.push(d.v);
            }
        }
    }

    if site_indices.is_empty() || ages.is_empty() || bas.is_empty() || dbhs.is_empty() {
        return Err(ref_218("growth.families.ff_fallback.validity_incomplete"));
    }
    let (si_lo, si_hi) = percentile_1_99(&site_indices)?;
    let (age_lo, age_hi) = percentile_1_99(&ages)?;
    let (ba_lo, ba_hi) = percentile_1_99(&bas)?;
    let (_, dbh_p99) = percentile_1_99(&dbhs)?;

    let mut regimes = BTreeSet::new();
    regimes.insert(FF_FALLBACK_MANAGEMENT_REGIME.to_owned());

    let validity = GrowthValidity {
        site_index: Interval::new(si_lo, si_hi)
            .map_err(|_| ref_218("growth.families.ff_fallback.validity.si"))?,
        age_y: Interval::new(age_lo, age_hi)
            .map_err(|_| ref_218("growth.families.ff_fallback.validity.age"))?,
        dbh_in_max: dbh_p99 as f32,
        ba_ft2_ac: Interval::new(ba_lo, ba_hi)
            .map_err(|_| ref_218("growth.families.ff_fallback.validity.ba"))?,
        sdi_max: 450.0,
        release: ReleaseSupport::empty(fit_digest),
        regimes: RegimeClassSet(regimes),
        climate: ClimateClassSet(climates),
        support,
    };
    validity.validate()?;
    Ok(validity)
}

fn fallback_contract() -> GrowthFitContract {
    GrowthFitContract {
        estimand: GrowthEstimand::SurvivorConditional,
        mortality_estimand: MortalityEstimand::CompetingRiskHarvest,
        estimator: GrowthEstimatorKind::LatentEndpointEiv {
            meas_sd: QtyValue {
                v: 0.05,
                unit: FIA_UNIT_INCHES,
                bases: BasisSet::new(),
            },
            rounding: QtyValue {
                v: 0.1,
                unit: FIA_UNIT_INCHES,
                bases: BasisSet::new(),
            },
        },
        includes_nonpositive: true,
        height_change_rule: HeightChangeRule::ExcludeAndCount,
    }
}

fn form_spec_hash(axis: FluxAxis) -> FormSpecHash {
    let descriptor = format!(
        "ff_fallback_v1|axis={}|key=floor(stdage_y/5)xsiteclcdxstdorgcd|coverage=0.80",
        axis.axis_text()
    );
    FormSpecHash(Digest32::derive(FF_FALLBACK_FORM_DOMAIN, descriptor.as_bytes()))
}

fn axis_member_id(axis: FluxAxis) -> Result<MemberId, Refusal> {
    let key = match axis {
        FluxAxis::DiameterGrowth => "ff-fallback-diameter-v1",
        FluxAxis::HeightGrowth => "ff-fallback-height-v1",
        FluxAxis::BackgroundMortality => "ff-fallback-mortality-v1",
        FluxAxis::Ingrowth => "ff-fallback-ingrowth-v1",
        _ => return Err(ref_218("growth.families.ff_fallback.unsupported_axis")),
    };
    MemberId::new(key).map_err(|_| ref_218("growth.families.ff_fallback.member_id"))
}

fn ratio_to_f64(r: Ratio) -> f64 {
    (r.num() as f64) / (r.den() as f64)
}

fn fit_single_axis(
    axis: FluxAxis,
    sorted_pairs: &[&FiaPairRow],
    lineage: &DataLineage,
    counties: u32,
    validity: &GrowthValidity,
    source: SourceRef,
) -> Result<(Option<FallbackMemberArtifact>, FitReceipt), Refusal> {
    let mut by_exact: BTreeMap<YieldCellKey, Vec<f64>> = BTreeMap::new();
    let mut by_age_site: BTreeMap<(u16, u8), Vec<f64>> = BTreeMap::new();
    let mut by_age: BTreeMap<u16, Vec<f64>> = BTreeMap::new();
    let mut all_samples: Vec<(YieldCellKey, f64)> = Vec::new();
    let mut unknown_key_conds = 0u64;
    let mut stem_obs = 0u64;

    for row in sorted_pairs {
        let remper = ratio_to_f64(row.remper_y);
        if !remper.is_finite() || remper <= 0.0 {
            continue;
        }
        let scale_5y = 5.0 / remper;
        let mut cond_keys: BTreeMap<u8, Option<YieldCellKey>> = BTreeMap::new();
        for cond in &row.conds {
            let key = YieldCellKey::from_cond(cond);
            if key.is_none() {
                unknown_key_conds += 1;
            }
            cond_keys.insert(cond.cond_id, key);
        }

        match axis {
            FluxAxis::DiameterGrowth => {
                for stem in &row.stems {
                    if stem.status != FiaTreeStatus::Survivor {
                        continue;
                    }
                    let Some(Some(key)) = cond_keys.get(&stem.cond_id).copied() else {
                        continue;
                    };
                    if let (Some(prev), Known::Is(curr)) = (&stem.prev_dbh, &stem.dbh) {
                        let inc_5y = canon_f64((curr.v - prev.v) * scale_5y);
                        if inc_5y.is_finite() {
                            stem_obs += 1;
                            by_exact.entry(key).or_default().push(inc_5y);
                            by_age_site
                                .entry((key.age_class, key.siteclcd))
                                .or_default()
                                .push(inc_5y);
                            by_age.entry(key.age_class).or_default().push(inc_5y);
                            all_samples.push((key, inc_5y));
                        }
                    }
                }
            }
            FluxAxis::HeightGrowth => {
                for stem in &row.stems {
                    if stem.status != FiaTreeStatus::Survivor {
                        continue;
                    }
                    let Some(Some(key)) = cond_keys.get(&stem.cond_id).copied() else {
                        continue;
                    };
                    if let (Known::Is(prev), Known::Is(curr)) = (&stem.prev_ht, &stem.ht) {
                        let inc_5y = canon_f64((curr.v - prev.v) * scale_5y);
                        if inc_5y.is_finite() {
                            stem_obs += 1;
                            by_exact.entry(key).or_default().push(inc_5y);
                            by_age_site
                                .entry((key.age_class, key.siteclcd))
                                .or_default()
                                .push(inc_5y);
                            by_age.entry(key.age_class).or_default().push(inc_5y);
                            all_samples.push((key, inc_5y));
                        }
                    }
                }
            }
            FluxAxis::BackgroundMortality => {
                // Condition-level 5-year natural mortality rate among non-removed initially-live stems.
                let mut cond_live: BTreeMap<u8, (f64, f64)> = BTreeMap::new();
                for stem in &row.stems {
                    if !matches!(stem.status, FiaTreeStatus::Survivor | FiaTreeStatus::Dead) {
                        continue;
                    }
                    let w = stem.tpa.v.max(0.0);
                    let entry = cond_live.entry(stem.cond_id).or_insert((0.0, 0.0));
                    entry.0 += w;
                    if stem.status == FiaTreeStatus::Dead {
                        entry.1 += w;
                    }
                    stem_obs += 1;
                }
                for (cond_id, (total_w, dead_w)) in cond_live {
                    if total_w <= 0.0 {
                        continue;
                    }
                    let Some(Some(key)) = cond_keys.get(&cond_id).copied() else {
                        continue;
                    };
                    let raw_rate = (dead_w / total_w).clamp(0.0, 1.0);
                    let rate_5y = canon_f64((raw_rate * scale_5y).clamp(0.0, 1.0));
                    by_exact.entry(key).or_default().push(rate_5y);
                    by_age_site
                        .entry((key.age_class, key.siteclcd))
                        .or_default()
                        .push(rate_5y);
                    by_age.entry(key.age_class).or_default().push(rate_5y);
                    all_samples.push((key, rate_5y));
                }
            }
            FluxAxis::Ingrowth => {
                // Condition-level 5-year ingrowth stems per acre (including zero-ingrowth conditions).
                for cond in &row.conds {
                    let Some(key) = cond_keys.get(&cond.cond_id).copied().flatten() else {
                        continue;
                    };
                    let mut ingrowth_tpa = 0.0;
                    for stem in &row.stems {
                        if stem.cond_id == cond.cond_id && stem.status == FiaTreeStatus::Ingrowth {
                            ingrowth_tpa += stem.tpa.v.max(0.0);
                            stem_obs += 1;
                        }
                    }
                    let rate_5y = canon_f64(ingrowth_tpa * scale_5y);
                    by_exact.entry(key).or_default().push(rate_5y);
                    by_age_site
                        .entry((key.age_class, key.siteclcd))
                        .or_default()
                        .push(rate_5y);
                    by_age.entry(key.age_class).or_default().push(rate_5y);
                    all_samples.push((key, rate_5y));
                }
            }
            _ => return Err(ref_218("growth.families.ff_fallback.unsupported_axis")),
        }
    }

    let form = form_spec_hash(axis);
    let contract = fallback_contract();
    let clusters = counties.max(2);

    if all_samples.is_empty() {
        let receipt = FitReceipt {
            contract,
            lineage: lineage.clone(),
            form: form.0,
            stems: 0,
            pairs: sorted_pairs.len() as u64,
            counties: clusters,
            cv_nll_path: vec![0.0],
            params: vec![unknown_key_conds as f64],
            cr1_cov: Cr1Covariance {
                dim: 1,
                clusters,
                entries: vec![0.0],
            },
            recovery: None,
            determinism: DeterminismClass::BitwisePortable,
            converged: false,
        };
        return Ok((None, receipt));
    }

    let mut exact_cells = Vec::with_capacity(by_exact.len());
    for (k, vals) in &by_exact {
        exact_cells.push((*k, YieldCellBound::from_samples(vals)?));
    }
    let mut age_site_cells = Vec::with_capacity(by_age_site.len());
    for (k, vals) in &by_age_site {
        age_site_cells.push((*k, YieldCellBound::from_samples(vals)?));
    }
    let mut age_only_cells = Vec::with_capacity(by_age.len());
    for (k, vals) in &by_age {
        age_only_cells.push((*k, YieldCellBound::from_samples(vals)?));
    }
    let flat: Vec<f64> = all_samples.iter().map(|(_, v)| *v).collect();
    let global_bound = YieldCellBound::from_samples(&flat)?;

    let table = FallbackYieldTable {
        exact_cells,
        age_site_cells,
        age_only_cells,
        global_bound,
    };

    let mut counters = FallbackCounters {
        unknown_key_conds,
        pooled_origin_fallbacks: 0,
        pooled_age_only_fallbacks: 0,
        global_fallbacks: 0,
    };
    let mut covered = 0usize;
    for &(key, val) in &all_samples {
        let (bound, _) = table.lookup_counted(key, &mut counters);
        if val >= bound.lo && val <= bound.hi {
            covered += 1;
        }
    }
    let realized_coverage = canon_f64((covered as f64) / (all_samples.len() as f64));

    // Summary params in FitReceipt: [global_point, global_lo, global_hi, unknown_key_conds,
    // pooled_origin_fallbacks, pooled_age_only_fallbacks].
    let params = vec![
        global_bound.point,
        global_bound.lo,
        global_bound.hi,
        counters.unknown_key_conds as f64,
        counters.pooled_origin_fallbacks as f64,
        counters.pooled_age_only_fallbacks as f64,
    ];
    let dim = params.len();
    let receipt = FitReceipt {
        contract,
        lineage: lineage.clone(),
        form: form.0,
        stems: stem_obs.max(all_samples.len() as u64),
        pairs: sorted_pairs.len() as u64,
        counties: clusters,
        cv_nll_path: vec![canon_f64(1.0 - realized_coverage)],
        params,
        cr1_cov: Cr1Covariance {
            dim,
            clusters,
            entries: vec![0.0; dim * dim],
        },
        recovery: None,
        determinism: DeterminismClass::BitwisePortable,
        converged: true,
    };
    let receipt_digest = receipt.digest()?;

    let (env_lo, env_hi) = table.envelope();
    let estimator = EstimatorId::new(FF_FALLBACK_ESTIMATOR_ID)
        .map_err(|_| ref_218("growth.families.ff_fallback.estimator_id"))?;
    let color = Color::Estimated {
        estimator,
        dispersion: Some(DistSpec::Uniform {
            lo: env_lo,
            hi: env_hi,
        }),
    };

    let card = FallbackYieldCard {
        kind: FF_FALLBACK_CARD_KIND.to_owned(),
        axis,
        form,
        receipt_digest,
        validity: validity.clone(),
        source,
        evidence: EvidenceClass::ModelledCalibrated,
        color: color.clone(),
        declared_coverage: FF_FALLBACK_DECLARED_COVERAGE,
        realized_training_coverage: realized_coverage,
        counters,
        table,
    };
    let (_, card_ref) = card.to_p8_and_ref()?;

    let member = AxisMember {
        axis,
        id: axis_member_id(axis)?,
        form: FormLineage::FiaRefitForm { spec: form.0 },
        data: lineage.clone(),
        validity: validity.clone(),
        card: card_ref,
        evidence: EvidenceClass::ModelledCalibrated,
        reads_site_index: true,
        reads_eco_unit: false,
    };

    Ok((
        Some(FallbackMemberArtifact {
            member,
            color,
            card,
            receipt: receipt.clone(),
            receipt_digest,
        }),
        receipt,
    ))
}

/// Fit the `KILL-FF-GROWTH` empirical FIA yield-table fallback family on a frozen Gulf South
/// `FiaPairCorpus` training cut (`BD-847`).
///
/// Enforces `BD-167`'s [`check_holdout_lineage`] FIRST: any training pair whose `lineage` meets
/// `manifest` refuses `FFOREST-REF-717` (exit 3) and emits no family.
///
/// Order-independent: sorting pairs by `(county, id)` guarantees identical P-8 bytes and
/// `GrowthFamilyId` under any permutation of `corpus.pairs`.
pub fn fit_ff_growth_fallback(
    corpus: &FiaPairCorpus,
    manifest: &FiaHoldoutManifest,
    source: SourceRef,
    support: SupportRef,
) -> Result<FallbackFitOutcome, Refusal> {
    // 1. Holdout lineage exclusion guard BEFORE any fit (FFOREST-REF-717, exit 3).
    check_holdout_lineage(corpus, manifest)?;

    // 2. Canonical (county, id) ordering for strict permutation invariance.
    let mut sorted_pairs: Vec<&FiaPairRow> = corpus.pairs.iter().collect();
    sorted_pairs.sort_by(|a, b| a.county.cmp(&b.county).then_with(|| a.id.cmp(&b.id)));

    let lineage = data_lineage_from_corpus(corpus)?;
    let counties = sorted_pairs
        .iter()
        .map(|r| &r.county)
        .collect::<BTreeSet<_>>()
        .len() as u32;
    let mut canonical_corpus = corpus.clone();
    canonical_corpus
        .pairs
        .sort_by(|a, b| a.county.cmp(&b.county).then_with(|| a.id.cmp(&b.id)));
    let corpus_digest = canonical_corpus.digest()?;
    let validity = compute_training_validity(&sorted_pairs, corpus_digest, support)?;

    let mut members = Vec::with_capacity(FF_FALLBACK_AXES.len());
    let mut receipts = Vec::with_capacity(FF_FALLBACK_AXES.len());
    let mut all_converged = true;

    for axis in FF_FALLBACK_AXES {
        let (maybe_member, receipt) =
            fit_single_axis(axis, &sorted_pairs, &lineage, counties, &validity, source)?;
        receipts.push((axis, receipt));
        match maybe_member {
            Some(m) => members.push(m),
            None => all_converged = false,
        }
    }

    if !all_converged {
        return Ok(FallbackFitOutcome {
            bundle: None,
            receipts,
        });
    }

    let bundle = assemble_fallback_family(members)?;
    Ok(FallbackFitOutcome {
        bundle: Some(bundle),
        receipts,
    })
}

// ----------------------------------------------------------------------------- Planted Gulf South fixture

/// Build the deterministic planted Gulf South `FiaPairCorpus` training cut and its disjoint
/// `FiaHoldoutManifest` (`BD-847` unit tests & `e2e/ff_growth_fallback.sh`).
pub fn planted_gulf_south_training_fixture() -> (FiaPairCorpus, FiaHoldoutManifest) {
    let as_of = ForestTime::from_micros(1_767_225_600_000_000); // 2026-01-01T00:00:00Z
    let snapshots = vec![
        FiaSnapshotRef {
            state: StateCode::new("GA").expect("GA"),
            source: SourceId::new("usfs.fiadb.ga").expect("source"),
            release: "FIADB-2025-GA".to_owned(),
            content_sha256: Sha256([0xA1; 32]),
        },
        FiaSnapshotRef {
            state: StateCode::new("TX").expect("TX"),
            source: SourceId::new("usfs.fiadb.tx").expect("source"),
            release: "FIADB-2025-TX".to_owned(),
            content_sha256: Sha256([0xB2; 32]),
        },
    ];
    let holdout_evalids = vec![(StateCode::new("GA").expect("GA"), EvalType::ExpCurr, 132501)];
    let train_evalids = vec![
        (StateCode::new("GA").expect("GA"), EvalType::ExpGrow, 132402),
        (StateCode::new("TX").expect("TX"), EvalType::ExpGrow, 482402),
    ];

    let holdout_entries = vec![
        FiaEpochEntry {
            id: Digest32::derive("bd847/holdout/id", b"h0"),
            lineage: Digest32::derive("bd847/holdout/lineage", b"hl0"),
            county: Fips::new("13001").expect("fips"),
            prev_meas_year: 2019,
            meas_year: 2024,
            water_mm_y: Known::Is(QtyValue {
                v: 1250.0,
                unit: FIA_UNIT_MM_PER_YEAR,
                bases: BasisSet::new(),
            }),
        },
        FiaEpochEntry {
            id: Digest32::derive("bd847/holdout/id", b"h1"),
            lineage: Digest32::derive("bd847/holdout/lineage", b"hl1"),
            county: Fips::new("48403").expect("fips"),
            prev_meas_year: 2019,
            meas_year: 2024,
            water_mm_y: Known::Is(QtyValue {
                v: 1180.0,
                unit: FIA_UNIT_MM_PER_YEAR,
                bases: BasisSet::new(),
            }),
        },
    ];
    let manifest = FiaHoldoutManifest::new(
        snapshots.clone(),
        as_of,
        "NSVB-2025".to_owned(),
        holdout_evalids,
        holdout_entries,
    )
    .expect("valid holdout manifest");

    let proto = StemMeasurementProtocol {
        dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
        uphill_leaning_rule: "fia-uphill".to_owned(),
        bark_basis: "outside-bark".to_owned(),
        age_ref: "total-age".to_owned(),
        measured: true,
    };
    let cause_none = CauseProtocol {
        cause_code: Known::Unknown(UnknownWhy::Unrecorded),
        status_edition: "FIA-9.2".to_owned(),
    };
    let at_risk = Interval::new(Ratio::new(0, 1).expect("0"), Ratio::new(5, 1).expect("5"))
        .expect("at_risk");
    let q_in = |v: f64| QtyValue {
        v,
        unit: FIA_UNIT_INCHES,
        bases: BasisSet::new(),
    };
    let q_ft = |v: f64| QtyValue {
        v,
        unit: FIA_UNIT_FEET,
        bases: BasisSet::new(),
    };
    let q_tpa = |v: f64| QtyValue {
        v,
        unit: FIA_UNIT_TREES_PER_ACRE,
        bases: BasisSet::new(),
    };
    let q_ba = |v: f64| QtyValue {
        v,
        unit: FIA_UNIT_SQFT_PER_ACRE,
        bases: BasisSet::new(),
    };

    // 12 deterministic training pairs across 3 counties (2 age classes x 2 site classes x origin)
    // plus 1 condition with Unknown stdage_y to exercise Unknown-key exclusion counting.
    let mut pairs = Vec::new();
    let counties = ["13005", "48403", "48405"];
    for idx in 0u32..12 {
        let county = Fips::new(counties[(idx as usize) % counties.len()]).expect("fips");
        let age_y = if idx < 6 { 22u16 } else { 37u16 }; // age classes 4 and 7
        let sitecl = if idx % 2 == 0 { 3u8 } else { 4u8 };
        let origin = if idx < 8 { 1u8 } else { 0u8 };
        let si_v = if sitecl == 3 { 78.0 } else { 66.0 } + f64::from(idx % 3);
        let ba_v = 85.0 + 4.0 * f64::from(idx % 5);
        let prev_d = 7.0 + 0.5 * f64::from(idx % 6);
        let d_inc = 1.0 + 0.12 * f64::from(idx % 5);
        let prev_h = 46.0 + 2.0 * f64::from(idx % 5);
        let h_inc = 5.5 + 0.4 * f64::from(idx % 4);
        let dead_stem = idx % 3 == 0;

        let mut conds = vec![FiaPairCond {
            cond_id: 1,
            condprop: Ratio::new(1, 1).expect("1"),
            slope_pct: Known::Is(4),
            aspect_deg: Known::Is(180),
            si_ft: Known::Is(q_ft(si_v)),
            stdage_y: Known::Is(age_y),
            siteclcd: Known::Is(sitecl),
            fortypcd: 161,
            stdorgcd: origin,
            trtcd: [0, 0, 0],
            site_trees: Vec::new(),
        }];
        if idx == 11 {
            // Condition with Unknown stdage_y -> counted in unknown_key_conds and skipped.
            conds.push(FiaPairCond {
                cond_id: 2,
                condprop: Ratio::new(0, 1).expect("0"),
                slope_pct: Known::Is(4),
                aspect_deg: Known::Is(180),
                si_ft: Known::Is(q_ft(70.0)),
                stdage_y: Known::Unknown(UnknownWhy::Unrecorded),
                siteclcd: Known::Is(3),
                fortypcd: 161,
                stdorgcd: 1,
                trtcd: [0, 0, 0],
                site_trees: Vec::new(),
            });
        }

        let mut stems = vec![
            FiaPairTree {
                species: SpeciesCode(131),
                cond_id: 1,
                prev_dbh: Some(q_in(prev_d)),
                dbh: Known::Is(q_in(prev_d + d_inc)),
                prev_ht: Known::Is(q_ft(prev_h)),
                ht: Known::Is(q_ft(prev_h + h_inc)),
                prev_cr_pct: Known::Is(40),
                tpa: q_tpa(6.0),
                condition_ba: q_ba(ba_v),
                status: FiaTreeStatus::Survivor,
                at_risk_y: at_risk,
                censoring: CensoringRecord::Uncensored,
                cause: cause_none.clone(),
                meas_protocol: proto.clone(),
            },
            FiaPairTree {
                species: SpeciesCode(131),
                cond_id: 1,
                prev_dbh: Some(q_in(prev_d + 1.0)),
                dbh: Known::Is(q_in(prev_d + 1.0 + d_inc * 0.85)),
                prev_ht: Known::Is(q_ft(prev_h + 3.0)),
                ht: Known::Is(q_ft(prev_h + 3.0 + h_inc * 0.9)),
                prev_cr_pct: Known::Is(38),
                tpa: q_tpa(6.0),
                condition_ba: q_ba(ba_v),
                status: if dead_stem {
                    FiaTreeStatus::Dead
                } else {
                    FiaTreeStatus::Survivor
                },
                at_risk_y: at_risk,
                censoring: CensoringRecord::Uncensored,
                cause: cause_none.clone(),
                meas_protocol: proto.clone(),
            },
        ];
        if idx % 2 == 0 {
            stems.push(FiaPairTree {
                species: SpeciesCode(131),
                cond_id: 1,
                prev_dbh: None,
                dbh: Known::Is(q_in(5.2)),
                prev_ht: Known::Unknown(UnknownWhy::Unrecorded),
                ht: Known::Is(q_ft(34.0)),
                prev_cr_pct: Known::Unknown(UnknownWhy::Unrecorded),
                tpa: q_tpa(6.0 + f64::from(idx % 4)),
                condition_ba: q_ba(ba_v),
                status: FiaTreeStatus::Ingrowth,
                at_risk_y: at_risk,
                censoring: CensoringRecord::Uncensored,
                cause: cause_none.clone(),
                meas_protocol: proto.clone(),
            });
        }

        pairs.push(FiaPairRow {
            id: Digest32::derive("bd847/train/id", &idx.to_le_bytes()),
            lineage: Digest32::derive("bd847/train/lineage", &idx.to_le_bytes()),
            county,
            prev_meas_year: 2019,
            meas_year: 2024,
            remper_y: Ratio::new(5, 1).expect("5y"),
            water_mm_y: Known::Is(QtyValue {
                v: 1240.0,
                unit: FIA_UNIT_MM_PER_YEAR,
                bases: BasisSet::new(),
            }),
            site: Known::Unknown(UnknownWhy::Unrecorded),
            eco_unit: Known::Is(EcoUnitCode("231Ec".to_owned())),
            conds,
            stems,
        });
    }

    let corpus = FiaPairCorpus::new(
        snapshots,
        as_of,
        "NSVB-2025".to_owned(),
        train_evalids,
        manifest.manifest_digest,
        pairs,
    )
    .expect("valid training corpus");

    (corpus, manifest)
}

// ----------------------------------------------------------------------------- Unit tests (BD-847)

#[cfg(test)]
pub mod tests {
    use super::*;
    use fforest_core::refusal::REF_717;
    use fforest_core::units::{ExactQty, MeasUnit, ValidityBox};

    fn fixture_refs() -> (SourceRef, SupportRef) {
        (
            SourceRef(Digest32::derive("bd847/source", b"usfs-fiadb-gulf-south")),
            SupportRef(Digest32::derive("bd847/support", b"gulf-south-2025")),
        )
    }

    #[test]
    fn ff_fallback_golden_round_trip() {
        let (corpus, manifest) = planted_gulf_south_training_fixture();
        let (source, support) = fixture_refs();
        let outcome = fit_ff_growth_fallback(&corpus, &manifest, source, support).expect("fit");
        let bundle = outcome.bundle.expect("converged family");
        let bytes = bundle.to_p8().expect("encode P-8");
        let decoded = FallbackFamilyBundle::from_p8(&bytes).expect("decode P-8");
        assert_eq!(decoded, bundle);
        let re_encoded = decoded.to_p8().expect("re-encode P-8");
        assert_eq!(bytes, re_encoded, "FMT-BELIEF-1 round-trip must be byte-identical");
        assert_eq!(decoded.family.compute_id(), decoded.family.id);
        assert_eq!(decoded.family.axes.len(), 4);
        assert_eq!(decoded.family.bundles.len(), 1);
        assert_eq!(decoded.family.bundles[0].mode, CoherenceMode::CoherentJoint);
        assert_eq!(decoded.family.sealed.len(), 4);
    }

    #[test]
    fn ff_fallback_holdout_pair_refuses_717() {
        let (mut corpus, manifest) = planted_gulf_south_training_fixture();
        // Plant one holdout lineage inside the training cut.
        corpus.pairs[0].lineage = manifest.entries[0].lineage;
        let (source, support) = fixture_refs();
        let err = fit_ff_growth_fallback(&corpus, &manifest, source, support)
            .expect_err("holdout lineage in training cut must refuse 717");
        assert_eq!(err.code(), REF_717);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn ff_fallback_no_member_certified() {
        let (corpus, manifest) = planted_gulf_south_training_fixture();
        let (source, support) = fixture_refs();
        let bundle = fit_ff_growth_fallback(&corpus, &manifest, source, support)
            .expect("fit")
            .bundle
            .expect("bundle");
        for m in &bundle.members {
            assert!(
                matches!(m.color, Color::Estimated { .. }),
                "every member must be Estimated"
            );
            assert_eq!(m.member.evidence, EvidenceClass::ModelledCalibrated);
        }

        // Reject Verified colour at family assembly.
        let mut with_verified = bundle.members.clone();
        let zero_q = ExactQty::new(0, 0, MeasUnit(1));
        let one_q = ExactQty::new(1, 0, MeasUnit(1));
        with_verified[0].color = Color::Verified {
            enclosure: Interval::new_exact(zero_q, one_q).expect("enc"),
        };
        let err_v = assemble_fallback_family(with_verified).expect_err("Verified must refuse");
        assert_eq!(err_v.code(), REF_218);

        // Reject Validated colour at family assembly.
        let mut with_validated = bundle.members.clone();
        with_validated[0].color = Color::Validated {
            regime: ValidityBox::new(vec![]).expect("vb"),
            dataset: Digest32([0x55; 32]),
        };
        let err_val = assemble_fallback_family(with_validated).expect_err("Validated must refuse");
        assert_eq!(err_val.code(), REF_218);
    }

    #[test]
    fn ff_fallback_unfired_keeps_family() {
        let current = GrowthFamilyId(Digest32([0x11; 32]));
        let fallback = GrowthFamilyId(Digest32([0x22; 32]));
        assert_eq!(ff_growth_fallback_select(false, current, fallback), current);
        assert_eq!(ff_growth_fallback_select(true, current, fallback), fallback);
    }

    #[test]
    fn ff_fallback_bounds_recorded() {
        let (corpus, manifest) = planted_gulf_south_training_fixture();
        let (source, support) = fixture_refs();
        let bundle = fit_ff_growth_fallback(&corpus, &manifest, source, support)
            .expect("fit")
            .bundle
            .expect("bundle");

        for m in &bundle.members {
            assert!(!m.card.table.exact_cells.is_empty());
            for (_, b) in &m.card.table.exact_cells {
                assert!(b.is_valid(), "lo <= point <= hi must hold: {b:?}");
            }
            assert!(
                m.card.realized_training_coverage >= m.card.declared_coverage,
                "training coverage {} < declared {} for {:?}",
                m.card.realized_training_coverage,
                m.card.declared_coverage,
                m.member.axis
            );
            // Unknown stdage_y condition from pair 11 must be counted in counters and FitReceipt.
            assert_eq!(m.card.counters.unknown_key_conds, 1);
            assert_eq!(m.receipt.params[3], 1.0);
            assert!(m.card.validity.regimes.contains(FF_FALLBACK_MANAGEMENT_REGIME));
        }

        // Empty-cell pooling cascade: unseen origin falls back to age x site, unseen site falls
        // back to age alone.
        let tbl = &bundle.members[0].card.table;
        let mut counters = FallbackCounters::default();
        let (_, tier1) = tbl.lookup_counted(
            YieldCellKey {
                age_class: 4,
                siteclcd: 3,
                stdorgcd: 9, // unseen origin -> pooled origin
            },
            &mut counters,
        );
        assert_eq!(tier1, CellLookupTier::PooledOrigin);
        assert_eq!(counters.pooled_origin_fallbacks, 1);

        let (_, tier2) = tbl.lookup_counted(
            YieldCellKey {
                age_class: 4,
                siteclcd: 7, // unseen site -> pooled age only
                stdorgcd: 9,
            },
            &mut counters,
        );
        assert_eq!(tier2, CellLookupTier::PooledAgeOnly);
        assert_eq!(counters.pooled_age_only_fallbacks, 1);
    }

    #[test]
    fn ff_fallback_lineage_tags() {
        let (corpus, manifest) = planted_gulf_south_training_fixture();
        let (source, support) = fixture_refs();
        let bundle = fit_ff_growth_fallback(&corpus, &manifest, source, support)
            .expect("fit")
            .bundle
            .expect("bundle");
        let expected_snap = Digest32::derive(FMT_FIAPAIR_1_DOMAIN, &corpus.snapshot_sha256.0);
        let expected_evalids: Vec<(StateCode, u32)> = vec![
            (StateCode::new("GA").expect("GA"), 132402),
            (StateCode::new("TX").expect("TX"), 482402),
        ];
        for m in &bundle.members {
            assert!(
                matches!(m.member.form, FormLineage::FiaRefitForm { spec } if spec == m.card.form.0),
                "form must be FiaRefitForm with card FormSpecHash"
            );
            match &m.member.data {
                DataLineage::Fia {
                    snapshot, evalids, ..
                } => {
                    assert_eq!(*snapshot, expected_snap);
                    assert_eq!(*evalids, expected_evalids);
                }
                other => panic!("expected DataLineage::Fia, got {other:?}"),
            }
        }
    }

    #[test]
    fn prop_ff_fallback_order_independent_and_bounded() {
        let (corpus_a, manifest) = planted_gulf_south_training_fixture();
        let (source, support) = fixture_refs();
        let mut corpus_b = corpus_a.clone();
        corpus_b.pairs.reverse();
        let mut corpus_c = corpus_a.clone();
        corpus_c.pairs.rotate_left(5);

        let a = fit_ff_growth_fallback(&corpus_a, &manifest, source, support)
            .expect("a")
            .bundle
            .expect("a");
        let b = fit_ff_growth_fallback(&corpus_b, &manifest, source, support)
            .expect("b")
            .bundle
            .expect("b");
        let c = fit_ff_growth_fallback(&corpus_c, &manifest, source, support)
            .expect("c")
            .bundle
            .expect("c");

        let bytes_a = a.to_p8().expect("p8 a");
        let bytes_b = b.to_p8().expect("p8 b");
        let bytes_c = c.to_p8().expect("p8 c");
        assert_eq!(bytes_a, bytes_b, "reversed pairs must yield identical P-8 bytes");
        assert_eq!(bytes_a, bytes_c, "rotated pairs must yield identical P-8 bytes");
        assert_eq!(a.family.id, b.family.id);
        assert_eq!(a.family.id, c.family.id);

        for m in &a.members {
            for (_, cell) in &m.card.table.exact_cells {
                assert!(cell.lo <= cell.point && cell.point <= cell.hi);
            }
        }
    }
}
