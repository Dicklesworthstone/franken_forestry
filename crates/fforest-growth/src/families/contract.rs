//! 14-axis mechanism-flux growth family data types, lineage tags, sealed-member opacity,
//! `GrowthModel` trait, `StepOverride` certification hooks, validity/paired-roster checks, and
//! staged guarded stepping (`BD-151`, §14.3–§14.4, ADR-GROW-02, -07, -11, INV-GROW-2, -4, -10,
//! INV-P1, B3D-WP-05a-11, -12, -37, -66, -73, -84, -101, -109).

use crate::cards::{
    BoxEdge, CardLineage, EffectiveDensity, GrowthValidity, StandMetrics, TreatmentKind,
};
pub use crate::projection::PartialCycleLaw;
pub use crate::state::SiteDraw;
use crate::state::{
    EnvPeriod, EvalSetHash, FormSpecHash, ObsBiasDraw, PackedDefect, PackedOrigin, Period,
    PopEvalHash, ProductVec, RecordStage, SealedMemberHash, StandMeta, StandView, StandViewMut,
    StepWitness, TreeOrigin, Variant, Weight,
};
use fforest_core::canonical::{
    self, Canonical, Error, Value, obj, require_fields, unit_variant, variant,
};
use fforest_core::data_contract::{PackedDamage, StateCode};
use fforest_core::ids::{
    CardRef, CorpusId, Digest32, GrowthFamilyId, MemberId, ParamVecRef, RealizationIdx, RuleId,
    SourceRef,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, REF_220, REF_700, REF_701, REF_702, Refusal};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::units::{EvidenceClass, Interval, Known, QtyValue, Ratio};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Exact App. D.11 basal-area constant `k_BA = π / 576` (ft² per in²-stem; `0.0054541539...`).
pub const K_BA: f64 = std::f64::consts::PI / 576.0;

fn read_field<T: Canonical>(value: &Value, key: &str) -> Result<T, Error> {
    let field = value
        .get(key)
        .ok_or_else(|| Error::new(0, format!("missing field `{key}`")))?;
    T::from_value(field)
}

fn read_opt<T: Canonical>(value: &Value, key: &str) -> Result<Option<T>, Error> {
    let field = value
        .get(key)
        .ok_or_else(|| Error::new(0, format!("missing field `{key}`")))?;
    if matches!(field, Value::Null) {
        Ok(None)
    } else {
        Ok(Some(T::from_value(field)?))
    }
}

/// The 14 mechanism-flux axes of a growth family (`ADR-GROW-02`, `INV-GROW-10`, `BD-151`).
/// Declaration order defines canonical discriminant order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FluxAxis {
    DiameterGrowth,
    HeightGrowth,
    BackgroundMortality,
    MaxDensity,
    Ingrowth,
    Response(TreatmentKind),
    Climate,
}

impl FluxAxis {
    /// All 14 mechanism-flux axes in canonical discriminant order (`INV-GROW-10`).
    pub const ALL: [Self; 14] = [
        Self::DiameterGrowth,
        Self::HeightGrowth,
        Self::BackgroundMortality,
        Self::MaxDensity,
        Self::Ingrowth,
        Self::Response(TreatmentKind::SitePrep),
        Self::Response(TreatmentKind::Herbicide),
        Self::Response(TreatmentKind::FertilizeNP),
        Self::Response(TreatmentKind::Genetics),
        Self::Response(TreatmentKind::PlantingDensity),
        Self::Response(TreatmentKind::Thin),
        Self::Response(TreatmentKind::Prune),
        Self::Response(TreatmentKind::FuelTreat),
        Self::Climate,
    ];
    /// Canonical §14.4 spelling for ADR-DET-02 identity tuples (`B3D-WP-05a-16`), with
    /// `Response(k)` formatted as `"Response(<TreatmentKind>)"`.
    pub fn axis_text(self) -> String {
        match self {
            Self::DiameterGrowth => "DiameterGrowth".to_owned(),
            Self::HeightGrowth => "HeightGrowth".to_owned(),
            Self::BackgroundMortality => "BackgroundMortality".to_owned(),
            Self::MaxDensity => "MaxDensity".to_owned(),
            Self::Ingrowth => "Ingrowth".to_owned(),
            Self::Response(kind) => format!("Response({})", kind.as_str()),
            Self::Climate => "Climate".to_owned(),
        }
    }
}

impl Canonical for FluxAxis {
    fn to_value(&self) -> Value {
        match self {
            Self::DiameterGrowth => unit_variant("DiameterGrowth"),
            Self::HeightGrowth => unit_variant("HeightGrowth"),
            Self::BackgroundMortality => unit_variant("BackgroundMortality"),
            Self::MaxDensity => unit_variant("MaxDensity"),
            Self::Ingrowth => unit_variant("Ingrowth"),
            Self::Response(kind) => variant("Response", kind.to_value()),
            Self::Climate => unit_variant("Climate"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if let Some(s) = value.as_str() {
            return match s {
                "DiameterGrowth" => Ok(Self::DiameterGrowth),
                "HeightGrowth" => Ok(Self::HeightGrowth),
                "BackgroundMortality" => Ok(Self::BackgroundMortality),
                "MaxDensity" => Ok(Self::MaxDensity),
                "Ingrowth" => Ok(Self::Ingrowth),
                "Climate" => Ok(Self::Climate),
                _ => Err(Error::new(0, "unknown FluxAxis variant")),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid FluxAxis variant"))?;
        match fields[0].0.as_str() {
            "DiameterGrowth" => Ok(Self::DiameterGrowth),
            "HeightGrowth" => Ok(Self::HeightGrowth),
            "BackgroundMortality" => Ok(Self::BackgroundMortality),
            "MaxDensity" => Ok(Self::MaxDensity),
            "Ingrowth" => Ok(Self::Ingrowth),
            "Response" => Ok(Self::Response(TreatmentKind::from_value(&fields[0].1)?)),
            "Climate" => Ok(Self::Climate),
            _ => Err(Error::new(0, "unknown FluxAxis variant")),
        }
    }
}

/// Model-form lineage tag carried by every [`AxisMember`] (`ADR-GROW-02`, `ADR-GROW-04`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FormLineage {
    FvsLift { variant: Variant },
    FiaRefitForm { spec: FormSpecHash },
    TrialPublished { source: SourceRef },
    ProcessPhysiology,
    Elicited { protocol: RuleId },
}

impl FormLineage {
    /// Lift a K0 [`CardLineage`] into a K1 [`FormLineage`] (`BD-171`). Returns `None` for
    /// `Assumed` / quarantined `Assertion` drafts which carry no calibrated or elicited form
    /// lineage.
    pub fn from_card_lineage(lineage: &CardLineage) -> Option<Self> {
        match lineage {
            CardLineage::Elicited { protocol } => Some(Self::Elicited {
                protocol: protocol.clone(),
            }),
            CardLineage::TrialPublished { source } => Some(Self::TrialPublished { source: *source }),
            CardLineage::Assumed | CardLineage::Assertion => None,
        }
    }
}

impl Canonical for FormLineage {
    fn to_value(&self) -> Value {
        match self {
            Self::FvsLift { variant: v } => variant("FvsLift", obj([("variant", v.to_value())])),
            Self::FiaRefitForm { spec } => {
                variant("FiaRefitForm", obj([("spec", spec.to_value())]))
            }
            Self::TrialPublished { source } => {
                variant("TrialPublished", obj([("source", source.to_value())]))
            }
            Self::ProcessPhysiology => unit_variant("ProcessPhysiology"),
            Self::Elicited { protocol } => {
                variant("Elicited", obj([("protocol", protocol.to_value())]))
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if let Some("ProcessPhysiology") = value.as_str() {
            return Ok(Self::ProcessPhysiology);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid FormLineage variant"))?;
        match fields[0].0.as_str() {
            "FvsLift" => {
                require_fields(&fields[0].1, &["variant"])?;
                Ok(Self::FvsLift {
                    variant: read_field(&fields[0].1, "variant")?,
                })
            }
            "FiaRefitForm" => {
                require_fields(&fields[0].1, &["spec"])?;
                Ok(Self::FiaRefitForm {
                    spec: read_field(&fields[0].1, "spec")?,
                })
            }
            "TrialPublished" => {
                require_fields(&fields[0].1, &["source"])?;
                Ok(Self::TrialPublished {
                    source: read_field(&fields[0].1, "source")?,
                })
            }
            "ProcessPhysiology" => Ok(Self::ProcessPhysiology),
            "Elicited" => {
                require_fields(&fields[0].1, &["protocol"])?;
                Ok(Self::Elicited {
                    protocol: read_field(&fields[0].1, "protocol")?,
                })
            }
            _ => Err(Error::new(0, "unknown FormLineage variant")),
        }
    }
}

/// Fitting-data lineage tag carried by every [`AxisMember`] (`ADR-GROW-02`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DataLineage {
    UsfsCalibration {
        variant: Variant,
    },
    Fia {
        snapshot: PopEvalHash,
        evalids: Vec<(StateCode, u32)>,
        evalids_hash: EvalSetHash,
    },
    Trial {
        source: SourceRef,
    },
    OwnerPlots {
        set: CorpusId,
    },
    None,
}

impl DataLineage {
    /// Lift a K0 [`CardLineage`] into a K1 [`DataLineage`] (`BD-171`): trial-published cards map
    /// to `DataLineage::Trial { source }`, while `Elicited`, `Assumed`, and `Assertion` cards carry
    /// `DataLineage::None`.
    pub fn from_card_lineage(lineage: &CardLineage) -> Self {
        match lineage {
            CardLineage::TrialPublished { source } => Self::Trial { source: *source },
            CardLineage::Elicited { .. } | CardLineage::Assumed | CardLineage::Assertion => {
                Self::None
            }
        }
    }
}

impl Canonical for DataLineage {
    fn to_value(&self) -> Value {
        match self {
            Self::UsfsCalibration { variant: v } => {
                variant("UsfsCalibration", obj([("variant", v.to_value())]))
            }
            Self::Fia {
                snapshot,
                evalids,
                evalids_hash,
            } => variant(
                "Fia",
                obj([
                    (
                        "evalids",
                        Value::Array(
                            evalids
                                .iter()
                                .map(|(st, ev)| Value::Array(vec![st.to_value(), ev.to_value()]))
                                .collect(),
                        ),
                    ),
                    ("evalids_hash", evalids_hash.to_value()),
                    ("snapshot", snapshot.to_value()),
                ]),
            ),
            Self::Trial { source } => variant("Trial", obj([("source", source.to_value())])),
            Self::OwnerPlots { set } => variant("OwnerPlots", obj([("set", set.to_value())])),
            Self::None => unit_variant("None"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if let Some("None") = value.as_str() {
            return Ok(Self::None);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid DataLineage variant"))?;
        match fields[0].0.as_str() {
            "UsfsCalibration" => {
                require_fields(&fields[0].1, &["variant"])?;
                Ok(Self::UsfsCalibration {
                    variant: read_field(&fields[0].1, "variant")?,
                })
            }
            "Fia" => {
                require_fields(&fields[0].1, &["evalids", "evalids_hash", "snapshot"])?;
                let raw = fields[0]
                    .1
                    .get("evalids")
                    .and_then(Value::as_array)
                    .ok_or_else(|| Error::new(0, "evalids must be an array"))?;
                let mut evalids = Vec::with_capacity(raw.len());
                for item in raw {
                    let pair = item
                        .as_array()
                        .filter(|p| p.len() == 2)
                        .ok_or_else(|| Error::new(0, "evalid entry must be [state, u32]"))?;
                    evalids.push((StateCode::from_value(&pair[0])?, u32::from_value(&pair[1])?));
                }
                Ok(Self::Fia {
                    snapshot: read_field(&fields[0].1, "snapshot")?,
                    evalids,
                    evalids_hash: read_field(&fields[0].1, "evalids_hash")?,
                })
            }
            "Trial" => {
                require_fields(&fields[0].1, &["source"])?;
                Ok(Self::Trial {
                    source: read_field(&fields[0].1, "source")?,
                })
            }
            "OwnerPlots" => {
                require_fields(&fields[0].1, &["set"])?;
                Ok(Self::OwnerPlots {
                    set: read_field(&fields[0].1, "set")?,
                })
            }
            "None" => Ok(Self::None),
            _ => Err(Error::new(0, "unknown DataLineage variant")),
        }
    }
}

/// Published member registered on one [`FluxAxis`] (§14.4, `B3D-WP-05a-66`, `BD-151`).
#[derive(Clone, Debug, PartialEq)]
pub struct AxisMember {
    pub axis: FluxAxis,
    pub id: MemberId,
    pub form: FormLineage,
    pub data: DataLineage,
    pub validity: GrowthValidity,
    pub card: CardRef,
    pub evidence: EvidenceClass,
    pub reads_site_index: bool,
    pub reads_eco_unit: bool,
}

impl AxisMember {
    /// Enforce `B3D-WP-05a-66`: a member that reads an `Unknown` input refuses `FFOREST-REF-700`
    /// (exit 3); members that do not read the unknown input pass.
    #[allow(clippy::result_large_err)]
    pub fn inputs_known(&self, site: &SiteDraw) -> Result<(), Refusal> {
        if self.reads_site_index && matches!(site.site_index_ft, Known::Unknown(_)) {
            return Err(
                Refusal::at(REF_700, "growth.families.input.site_index_unknown")
                    .expect("registered REF_700"),
            );
        }
        if self.reads_eco_unit && matches!(site.eco_unit, Known::Unknown(_)) {
            return Err(
                Refusal::at(REF_700, "growth.families.input.eco_unit_unknown")
                    .expect("registered REF_700"),
            );
        }
        Ok(())
    }

    /// Check both required input knownness (`B3D-WP-05a-66`) and [`GrowthValidity::state_in_box`].
    /// If `self.reads_site_index` is `false` and `m.site_index_ft` is `Unknown`, site index does
    /// not exclude the member; all remaining box bounds still apply.
    pub fn state_supported(&self, site: &SiteDraw, m: &StandMetrics) -> Result<(), BoxEdge> {
        if self.reads_site_index && matches!(site.site_index_ft, Known::Unknown(_)) {
            return Err(BoxEdge::SiteIndexUnknown);
        }
        if self.reads_eco_unit && matches!(site.eco_unit, Known::Unknown(_)) {
            return Err(BoxEdge::ClimateClass);
        }
        match self.validity.state_in_box(m) {
            Ok(()) => Ok(()),
            Err(BoxEdge::SiteIndexUnknown) if !self.reads_site_index => {
                // Re-evaluate all non-site-index dimensions using an in-range sentinel.
                let mut probe = m.clone();
                probe.site_index_ft = Known::Is(*self.validity.site_index.lo() as f32);
                self.validity.state_in_box(&probe)
            }
            Err(edge) => Err(edge),
        }
    }
}

impl Canonical for AxisMember {
    fn to_value(&self) -> Value {
        obj([
            ("axis", self.axis.to_value()),
            ("card", self.card.to_value()),
            ("data", self.data.to_value()),
            ("evidence", self.evidence.to_value()),
            ("form", self.form.to_value()),
            ("id", self.id.to_value()),
            ("reads_eco_unit", self.reads_eco_unit.to_value()),
            ("reads_site_index", self.reads_site_index.to_value()),
            ("validity", self.validity.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "axis",
                "card",
                "data",
                "evidence",
                "form",
                "id",
                "reads_eco_unit",
                "reads_site_index",
                "validity",
            ],
        )?;
        Ok(Self {
            axis: read_field(value, "axis")?,
            id: read_field(value, "id")?,
            form: read_field(value, "form")?,
            data: read_field(value, "data")?,
            validity: read_field(value, "validity")?,
            card: read_field(value, "card")?,
            evidence: read_field(value, "evidence")?,
            reads_site_index: read_field(value, "reads_site_index")?,
            reads_eco_unit: read_field(value, "reads_eco_unit")?,
        })
    }
}

/// Stand-year out-of-box count per member (`G-VBOX`, §14.4, `BD-151`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidityReport {
    pub out: Vec<(MemberId, u32)>,
    pub out_share: Ratio,
}

impl ValidityReport {
    /// Construct a report sorted by `MemberId` with exact rational `out_share = out / evaluated`.
    #[allow(clippy::result_large_err)]
    pub fn from_counts(
        counts: BTreeMap<MemberId, u32>,
        evaluated_stand_years: u32,
    ) -> Result<Self, Refusal> {
        let total_out: u64 = counts.values().map(|&c| u64::from(c)).sum();
        let out_share = if evaluated_stand_years == 0 {
            if total_out != 0 {
                return Err(
                    Refusal::at(REF_218, "growth.families.validity_report.zero_denom")
                        .expect("registered REF_218"),
                );
            }
            Ratio::ZERO
        } else {
            let num = i64::try_from(total_out).map_err(|_| {
                Refusal::at(REF_218, "growth.families.validity_report.overflow")
                    .expect("registered REF_218")
            })?;
            Ratio::from_parts(num, u64::from(evaluated_stand_years)).map_err(|_| {
                Refusal::at(REF_218, "growth.families.validity_report.ratio")
                    .expect("registered REF_218")
            })?
        };
        let out = counts.into_iter().filter(|&(_, c)| c > 0).collect();
        Ok(Self { out, out_share })
    }
}

/// Errors constructing or validating [`AxisSelection`] / [`GrowthFamily`] draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FamilyError {
    DuplicateAxis(FluxAxis),
    UnsortedSelection,
    UnknownMember { axis: FluxAxis, member: MemberId },
    UnregisteredCoherentMix,
}

impl fmt::Display for FamilyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for FamilyError {}

/// Sorted selection of at most one member per active [`FluxAxis`] (§14.4, `BD-151`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AxisSelection(pub Vec<(FluxAxis, MemberId)>);

impl AxisSelection {
    /// Sort `entries` by canonical [`FluxAxis`] order and refuse duplicate axes.
    pub fn new(mut entries: Vec<(FluxAxis, MemberId)>) -> Result<Self, FamilyError> {
        entries.sort_by_key(|a| a.0);
        if let Some(pair) = entries.windows(2).find(|w| w[0].0 == w[1].0) {
            return Err(FamilyError::DuplicateAxis(pair[0].0));
        }
        Ok(Self(entries))
    }

    pub fn is_canonical(&self) -> bool {
        self.0.windows(2).all(|w| w[0].0 < w[1].0)
    }

    pub fn get(&self, axis: FluxAxis) -> Option<&MemberId> {
        self.0
            .iter()
            .find_map(|(a, m)| (*a == axis).then_some(m))
    }

    pub fn as_slice(&self) -> &[(FluxAxis, MemberId)] {
        &self.0
    }
}

impl Canonical for AxisSelection {
    fn to_value(&self) -> Value {
        Value::Array(
            self.0
                .iter()
                .map(|(axis, member)| Value::Array(vec![axis.to_value(), member.to_value()]))
                .collect(),
        )
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let arr = value
            .as_array()
            .ok_or_else(|| Error::new(0, "AxisSelection must be an array"))?;
        let mut entries = Vec::with_capacity(arr.len());
        let mut prev: Option<FluxAxis> = None;
        for item in arr {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| Error::new(0, "AxisSelection entry must be [axis, member]"))?;
            let axis = FluxAxis::from_value(&pair[0])?;
            if let Some(p) = prev
                && axis <= p
            {
                return Err(Error::new(
                    0,
                    "AxisSelection entries must be strictly sorted with unique axes",
                ));
            }
            prev = Some(axis);
            entries.push((axis, MemberId::from_value(&pair[1])?));
        }
        Ok(Self(entries))
    }
}

/// Whether a cross-axis draw comes from a registered joint bundle or an explicit adversarial
/// stress mix (`ADR-GROW-02`, FS-09, `BD-151`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CoherenceMode {
    CoherentJoint,
    AdversarialIncoherent,
}

impl CoherenceMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CoherentJoint => "CoherentJoint",
            Self::AdversarialIncoherent => "AdversarialIncoherent",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "CoherentJoint" => Some(Self::CoherentJoint),
            "AdversarialIncoherent" => Some(Self::AdversarialIncoherent),
            _ => None,
        }
    }
}

impl Canonical for CoherenceMode {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| Error::new(0, "unknown CoherenceMode"))
    }
}

/// Compatible cross-axis combination carrying joint covariance and cross-axis invariants
/// (§14.4, `ADR-GROW-02`, `B3D-WP-05a-12`, `BD-151`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoherenceBundle {
    pub id: Digest32,
    pub mode: CoherenceMode,
    pub members: AxisSelection,
    pub param_cov: Digest32,
    pub cross_invariants: Digest32,
    pub hierarchy_bias: Option<Digest32>,
}

impl CoherenceBundle {
    /// Construct a bundle and populate `id = compute_id()`.
    pub fn new(
        mode: CoherenceMode,
        members: AxisSelection,
        param_cov: Digest32,
        cross_invariants: Digest32,
        hierarchy_bias: Option<Digest32>,
    ) -> Self {
        let mut bundle = Self {
            id: Digest32([0u8; 32]),
            mode,
            members,
            param_cov,
            cross_invariants,
            hierarchy_bias,
        };
        bundle.id = bundle.compute_id();
        bundle
    }

    /// Canonical P-8 JSON v1 value of this bundle with `id` omitted (`B3D-WP-05a-12`).
    pub fn body_value(&self) -> Value {
        obj([
            ("cross_invariants", self.cross_invariants.to_value()),
            (
                "hierarchy_bias",
                self.hierarchy_bias
                    .map_or(Value::Null, |d| d.to_value()),
            ),
            ("members", self.members.to_value()),
            ("mode", self.mode.to_value()),
            ("param_cov", self.param_cov.to_value()),
        ])
    }

    /// BLAKE3 `derive_key("CoherenceBundle")` over the canonical P-8 bytes without `id`
    /// (`B3D-WP-05a-12`). Independent of whatever value sits in `self.id`.
    pub fn compute_id(&self) -> Digest32 {
        let bytes = canonical::encode(&self.body_value()).expect("canonical CoherenceBundle body");
        Digest32::derive("CoherenceBundle", &bytes)
    }
}

impl Canonical for CoherenceBundle {
    fn to_value(&self) -> Value {
        obj([
            ("cross_invariants", self.cross_invariants.to_value()),
            (
                "hierarchy_bias",
                self.hierarchy_bias
                    .map_or(Value::Null, |d| d.to_value()),
            ),
            ("id", self.id.to_value()),
            ("members", self.members.to_value()),
            ("mode", self.mode.to_value()),
            ("param_cov", self.param_cov.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "cross_invariants",
                "hierarchy_bias",
                "id",
                "members",
                "mode",
                "param_cov",
            ],
        )?;
        Ok(Self {
            id: read_field(value, "id")?,
            mode: read_field(value, "mode")?,
            members: read_field(value, "members")?,
            param_cov: read_field(value, "param_cov")?,
            cross_invariants: read_field(value, "cross_invariants")?,
            hierarchy_bias: read_opt(value, "hierarchy_bias")?,
        })
    }
}

/// Optional spatial stand-residual specification (FS-09; `range_m` in metres per
/// `B3D-WP-05a-03`).
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialResidualSpec {
    pub rho: Ratio,
    pub range_m: QtyValue,
    pub stand_sd: Ratio,
}

impl SpatialResidualSpec {
    /// Validate equicorrelation bounds (`0 <= rho <= 1`, `stand_sd >= 0`) and the reserved metre
    /// distance field (`range_m` must be finite, unit `MeasUnit(5)` = metres in
    /// `registries/units.toml`, empty basis set, and equal to `0 m` until a distance-decay law is
    /// admitted; `B3D-WP-05a-03`, `B3D-WP-05a-17`).
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        use fforest_core::units::MeasUnit;
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        if self.rho < Ratio::ZERO || self.rho > Ratio::ONE {
            return Err(bad("growth.spatial.rho_out_of_range"));
        }
        if self.stand_sd < Ratio::ZERO {
            return Err(bad("growth.spatial.stand_sd_negative"));
        }
        if !self.range_m.v.is_finite() {
            return Err(bad("growth.spatial.range_m_nonfinite"));
        }
        if self.range_m.unit != MeasUnit(5) || !self.range_m.bases.is_empty() {
            return Err(bad("growth.spatial.range_m_unit_must_be_metres"));
        }
        if self.range_m.v != 0.0 {
            return Err(bad("growth.spatial.range_m_nonzero_unsupported"));
        }
        Ok(())
    }
}

impl Canonical for SpatialResidualSpec {
    fn to_value(&self) -> Value {
        obj([
            ("range_m", self.range_m.to_value()),
            ("rho", self.rho.to_value()),
            ("stand_sd", self.stand_sd.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["range_m", "rho", "stand_sd"])?;
        Ok(Self {
            rho: read_field(value, "rho")?,
            range_m: read_field(value, "range_m")?,
            stand_sd: read_field(value, "stand_sd")?,
        })
    }
}

/// Multi-axis growth family combining published weighted members, coherence bundles, and opaque
/// sealed-member hashes (`INV-P1`, `ADR-GROW-02`, `B3D-WP-05a-12`, `BD-151`).
///
/// Sealed member contents live strictly inside `fforest-sealer` (`BD-080`); `GrowthFamily` exposes
/// only their digests and provides no method to decode or retrieve an [`AxisMember`] from a
/// [`SealedMemberHash`]:
///
/// ```compile_fail
/// use fforest_growth::families::{AxisMember, GrowthFamily};
/// use fforest_growth::state::SealedMemberHash;
///
/// fn try_read_sealed(family: &GrowthFamily, h: SealedMemberHash) -> Option<AxisMember> {
///     family.sealed_member(&h)
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrowthFamily {
    pub id: GrowthFamilyId,
    pub axes: Vec<(FluxAxis, Vec<(MemberId, Weight)>)>,
    pub bundles: Vec<CoherenceBundle>,
    pub sealed: Vec<SealedMemberHash>,
}

impl GrowthFamily {
    /// Construct a family and populate `id = compute_id()`.
    pub fn new(
        axes: Vec<(FluxAxis, Vec<(MemberId, Weight)>)>,
        bundles: Vec<CoherenceBundle>,
        sealed: Vec<SealedMemberHash>,
    ) -> Self {
        let mut family = Self {
            id: GrowthFamilyId(Digest32([0u8; 32])),
            axes,
            bundles,
            sealed,
        };
        family.id = family.compute_id();
        family
    }

    /// Canonical P-8 JSON v1 value of this family with `id` omitted (`B3D-WP-05a-12`).
    pub fn body_value(&self) -> Value {
        let axes = Value::Array(
            self.axes
                .iter()
                .map(|(axis, members)| {
                    let row = Value::Array(
                        members
                            .iter()
                            .map(|(id, w)| Value::Array(vec![id.to_value(), w.to_value()]))
                            .collect(),
                    );
                    Value::Array(vec![axis.to_value(), row])
                })
                .collect(),
        );
        let bundles = Value::Array(self.bundles.iter().map(Canonical::to_value).collect());
        let sealed = Value::Array(self.sealed.iter().map(Canonical::to_value).collect());
        obj([("axes", axes), ("bundles", bundles), ("sealed", sealed)])
    }

    /// BLAKE3 `derive_key("GrowthFamilyId")` over canonical P-8 bytes without `id`
    /// (`B3D-WP-05a-12`). Covers `axes`, weights, `bundles`, and `sealed` hashes, and ignores
    /// whatever value currently sits in `self.id`.
    pub fn compute_id(&self) -> GrowthFamilyId {
        let bytes = canonical::encode(&self.body_value()).expect("canonical GrowthFamily body");
        GrowthFamilyId(Digest32::derive("GrowthFamilyId", &bytes))
    }

    /// Iterate only published `(axis, member_id, weight)` triples; sealed hashes are never
    /// yielded or decoded (`INV-P1`).
    pub fn published_members(&self) -> impl Iterator<Item = (FluxAxis, &MemberId, Weight)> {
        self.axes.iter().flat_map(|(axis, members)| {
            members.iter().map(move |(id, weight)| (*axis, id, *weight))
        })
    }

    /// Opaque digests of sealed truth members held by `fforest-sealer` (`INV-P1`).
    pub fn sealed_hashes(&self) -> &[SealedMemberHash] {
        &self.sealed
    }

    /// Verify that `draw` selects only published members and satisfies `CoherenceMode`
    /// (`ADR-GROW-02`, FS-09): a `CoherentJoint` draw must match some `CoherentJoint` bundle's
    /// `members` exactly; any unregistered combination requires `AdversarialIncoherent`.
    pub fn check_draw(&self, draw: &WorldDraw) -> Result<(), FamilyError> {
        if !draw.members.is_canonical() {
            return Err(FamilyError::UnsortedSelection);
        }
        for (axis, member) in draw.members.as_slice() {
            let found = self
                .axes
                .iter()
                .filter(|(a, _)| a == axis)
                .flat_map(|(_, ms)| ms.iter())
                .any(|(id, _)| id == member);
            if !found {
                return Err(FamilyError::UnknownMember {
                    axis: *axis,
                    member: member.clone(),
                });
            }
        }
        if draw.coherence == CoherenceMode::CoherentJoint {
            let matched = self
                .bundles
                .iter()
                .any(|b| b.mode == CoherenceMode::CoherentJoint && b.members == draw.members);
            if !matched {
                return Err(FamilyError::UnregisteredCoherentMix);
            }
        }
        Ok(())
    }
}

impl Canonical for GrowthFamily {
    fn to_value(&self) -> Value {
        let axes = Value::Array(
            self.axes
                .iter()
                .map(|(axis, members)| {
                    let row = Value::Array(
                        members
                            .iter()
                            .map(|(id, w)| Value::Array(vec![id.to_value(), w.to_value()]))
                            .collect(),
                    );
                    Value::Array(vec![axis.to_value(), row])
                })
                .collect(),
        );
        let bundles = Value::Array(self.bundles.iter().map(Canonical::to_value).collect());
        let sealed = Value::Array(self.sealed.iter().map(Canonical::to_value).collect());
        obj([
            ("axes", axes),
            ("bundles", bundles),
            ("id", self.id.to_value()),
            ("sealed", sealed),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["axes", "bundles", "id", "sealed"])?;
        let raw_axes = value
            .get("axes")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "GrowthFamily.axes must be an array"))?;
        let mut axes = Vec::with_capacity(raw_axes.len());
        for entry in raw_axes {
            let pair = entry
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| Error::new(0, "axes entry must be [axis, members]"))?;
            let axis = FluxAxis::from_value(&pair[0])?;
            let raw_ms = pair[1]
                .as_array()
                .ok_or_else(|| Error::new(0, "axis members must be an array"))?;
            let mut members = Vec::with_capacity(raw_ms.len());
            for m in raw_ms {
                let mp = m
                    .as_array()
                    .filter(|p| p.len() == 2)
                    .ok_or_else(|| Error::new(0, "member entry must be [id, weight]"))?;
                members.push((MemberId::from_value(&mp[0])?, Weight::from_value(&mp[1])?));
            }
            axes.push((axis, members));
        }
        let raw_bundles = value
            .get("bundles")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "GrowthFamily.bundles must be an array"))?;
        let bundles = raw_bundles
            .iter()
            .map(CoherenceBundle::from_value)
            .collect::<Result<Vec<_>, _>>()?;
        let raw_sealed = value
            .get("sealed")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "GrowthFamily.sealed must be an array"))?;
        let sealed = raw_sealed
            .iter()
            .map(SealedMemberHash::from_value)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            id: read_field(value, "id")?,
            axes,
            bundles,
            sealed,
        })
    }
}

/// One shared world draw `r` applied coherently across all stands (§14.4, `ADR-GROW-03`).
#[derive(Clone, Debug, PartialEq)]
pub struct WorldDraw {
    pub r: RealizationIdx,
    pub members: AxisSelection,
    pub coherence: CoherenceMode,
    pub params: ParamVecRef,
    pub biases: ObsBiasDraw,
    pub spatial: Option<SpatialResidualSpec>,
}

impl WorldDraw {
    /// Validate finite observation bias draws and (if present) [`SpatialResidualSpec`].
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        if !self.biases.cruiser.is_finite()
            || !self.biases.scale_mc.is_finite()
            || !self.biases.lidar.is_finite()
        {
            return Err(Refusal::at(REF_218, "growth.world_draw.bias_nonfinite")
                .expect("registered REF_218"));
        }
        if let Some(spatial) = &self.spatial {
            spatial.validate()?;
        }
        Ok(())
    }
}

impl Canonical for WorldDraw {
    fn to_value(&self) -> Value {
        obj([
            ("biases", self.biases.to_value()),
            ("coherence", self.coherence.to_value()),
            ("members", self.members.to_value()),
            ("params", self.params.to_value()),
            ("r", self.r.to_value()),
            (
                "spatial",
                self.spatial.as_ref().map_or(Value::Null, Canonical::to_value),
            ),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &["biases", "coherence", "members", "params", "r", "spatial"],
        )?;
        Ok(Self {
            r: read_field(value, "r")?,
            members: read_field(value, "members")?,
            coherence: read_field(value, "coherence")?,
            params: read_field(value, "params")?,
            biases: read_field(value, "biases")?,
            spatial: read_opt(value, "spatial")?,
        })
    }
}

/// Certification and flip-margin perturbation hooks (`INV-GROW-10`, `ADR-GROW-04`, `BD-151`).
///
/// Intentionally implements **neither** [`std::hash::Hash`] **nor** [`Canonical`] — an override is
/// never persisted in a spec or hashed:
///
/// ```compile_fail
/// use fforest_growth::families::StepOverride;
/// fn require_hash<T: std::hash::Hash>(_: &T) {}
/// fn check(ov: &StepOverride) { require_hash(ov); }
/// ```
///
/// ```compile_fail
/// use fforest_core::canonical::Canonical;
/// use fforest_growth::families::StepOverride;
/// fn require_canonical<T: Canonical>(_: &T) {}
/// fn check(ov: &StepOverride) { require_canonical(ov); }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepOverride {
    pub neutralize: Option<FluxAxis>,
    pub response_at: Vec<(TreatmentKind, Ratio)>,
    pub mortality_scale: Ratio,
    pub accretion_shift: Ratio,
}

impl Default for StepOverride {
    fn default() -> Self {
        Self {
            neutralize: None,
            response_at: Vec::new(),
            mortality_scale: Ratio::ONE,
            accretion_shift: Ratio::ONE,
        }
    }
}

/// Step mortality probability on `[0, 1]` (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MortalityProb(pub f64);

/// Change in squared diameter inside bark (`in²`; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DdsIn2(pub f64);

/// Stand-level log-normal spatial residual (dimensionless log-scale deviation; `B3D-WP-05a-17`,
/// `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpatialLogResidual(pub f64);

impl StepOverride {
    /// True iff all four override fields sit at their exact neutral defaults.
    pub fn is_default(&self) -> bool {
        self.neutralize.is_none()
            && self.response_at.is_empty()
            && self.mortality_scale == Ratio::ONE
            && self.accretion_shift == Ratio::ONE
    }

    /// Return a copy of `self` retaining only the perturbation hook owned by `axis`
    /// (`B3D-WP-05a-27`, `B3D-WP-05a-37`, `BD-885`), leaving `neutralize` intact so members can
    /// neutralize their own axis while never observing unowned `mortality_scale`,
    /// `accretion_shift`, or `response_at` entries.
    pub fn scoped_to_axis(&self, axis: FluxAxis) -> Self {
        match axis {
            FluxAxis::DiameterGrowth => Self {
                neutralize: self.neutralize,
                response_at: Vec::new(),
                mortality_scale: Ratio::ONE,
                accretion_shift: self.accretion_shift,
            },
            FluxAxis::BackgroundMortality => Self {
                neutralize: self.neutralize,
                response_at: Vec::new(),
                mortality_scale: self.mortality_scale,
                accretion_shift: Ratio::ONE,
            },
            FluxAxis::Response(kind) => Self {
                neutralize: self.neutralize,
                response_at: self
                    .response_lambda(kind)
                    .map_or_else(Vec::new, |lam| vec![(kind, lam)]),
                mortality_scale: Ratio::ONE,
                accretion_shift: Ratio::ONE,
            },
            FluxAxis::HeightGrowth
            | FluxAxis::MaxDensity
            | FluxAxis::Ingrowth
            | FluxAxis::Climate => Self {
                neutralize: self.neutralize,
                response_at: Vec::new(),
                mortality_scale: Ratio::ONE,
                accretion_shift: Ratio::ONE,
            },
        }
    }

    /// Look up an explicit `lambda` override for `treatment` (`ADR-GROW-04`).
    pub fn response_lambda(&self, treatment: TreatmentKind) -> Option<Ratio> {
        self.response_at
            .iter()
            .find_map(|&(k, lam)| (k == treatment).then_some(lam))
    }

    /// Apply `p_mort -> 1 - (1 - p_mort)^k`, short-circuiting exact `Ratio::ONE` so `p_mort` is
    /// bitwise unchanged (`1.0 - (1.0 - 0.1).powf(1.0) != 0.1` in IEEE-754!).
    pub fn scale_mortality(p_mort: MortalityProb, k: Ratio) -> MortalityProb {
        if k == Ratio::ONE {
            return p_mort;
        }
        MortalityProb(1.0 - det::pow(1.0 - p_mort.0, k.as_f64()))
    }

    /// Apply `DDS -> a * DDS`, short-circuiting exact `Ratio::ONE` for bitwise identity.
    pub fn shift_accretion(dds: DdsIn2, a: Ratio) -> DdsIn2 {
        if a == Ratio::ONE {
            return dds;
        }
        DdsIn2(a.as_f64() * dds.0)
    }

    /// Evaluate band point `lo + lambda * (hi - lo)` for `lambda in [0, 1]`.
    pub fn response_point(band: Interval, lambda: Ratio) -> f64 {
        let lo = *band.lo();
        let hi = *band.hi();
        lo + lambda.as_f64() * (hi - lo)
    }
}

/// Composed spatial and climate multipliers passed into the `DiameterGrowth` owner
/// (`B3D-WP-05a-37`, `B3D-WP-05a-109`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DdsChain {
    /// Spatial residual factor `f = exp(residual_s - stand_sd^2 / 2)` (`1.0` when absent).
    pub f: f64,
    /// Climate member multiplier `m` (`1.0` when absent, stationary, or neutralized).
    pub m: f64,
}

impl Default for DdsChain {
    fn default() -> Self {
        Self { f: 1.0, m: 1.0 }
    }
}

impl DdsChain {
    /// Multiply in exact canonical parenthesization `a * (m * (f * dds))` (`B3D-WP-05a-37`),
    /// short-circuiting the un-overridden identity `(f == 1, m == 1, a == 1/1)` for bitwise
    /// equality with `step`.
    pub fn apply(self, dds: DdsIn2, accretion_shift: Ratio) -> DdsIn2 {
        if self.f == 1.0 && self.m == 1.0 && accretion_shift == Ratio::ONE {
            return dds;
        }
        let inner = self.m * (self.f * dds.0);
        if accretion_shift == Ratio::ONE {
            DdsIn2(inner)
        } else {
            DdsIn2(accretion_shift.as_f64() * inner)
        }
    }
}

/// Typed step failure returned by [`GrowthModel::step`] (`§14.4`, `BD-151`).
#[derive(Clone, Debug, PartialEq)]
pub enum StepRefusal {
    OutsideValidity { axis: FluxAxis, member: MemberId },
    GrowthStepResidual(f64),
    PartialCycleUnsupported { member: MemberId },
}

impl StepRefusal {
    /// Map to the owner catalogue-backed [`Refusal`] (`700` exit 3, `701` exit 8, `702` exit 3).
    pub fn to_refusal(&self) -> Refusal {
        match self {
            Self::OutsideValidity { axis, member } => Refusal::at(
                REF_700,
                format!("growth.step.outside_validity.{axis:?}.{}", member.as_str()),
            )
            .expect("registered REF_700"),
            Self::GrowthStepResidual(_) => {
                Refusal::at(REF_701, "growth.step.residual").expect("registered REF_701")
            }
            Self::PartialCycleUnsupported { member } => Refusal::at(
                REF_702,
                format!("growth.step.partial_cycle_unsupported.{}", member.as_str()),
            )
            .expect("registered REF_702"),
        }
    }
}

/// Pure growth-member kernel contract (`§14.4`, `INV-P5`, `B3D-WP-05a-109`, `BD-151`).
pub trait GrowthModel {
    fn step(
        &self,
        ctl: &KernelCtl<'_>,
        s: &mut StandViewMut<'_>,
        w: &WorldDraw,
        ov: &StepOverride,
        env: &EnvPeriod,
        dt: Period,
    ) -> Result<StepWitness, StepRefusal>;

    fn partial_cycle(&self) -> Option<PartialCycleLaw>;

    /// Implemented by `Climate` axis members to supply multiplier `m` (`B3D-WP-05a-109`).
    /// Never receives `accretion_shift` when invoked via [`step_selection`].
    fn climate_multiplier(
        &self,
        _ctl: &KernelCtl<'_>,
        _s: &StandViewMut<'_>,
        _w: &WorldDraw,
        _ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
    ) -> Option<Result<f64, Refusal>> {
        None
    }

    /// Overridden by the `DiameterGrowth` axis owner to compute `DDS' = a * (m * (f * DDS))`
    /// (`B3D-WP-05a-37`, `B3D-WP-05a-109`).
    #[allow(clippy::too_many_arguments)]
    fn step_with_dds(
        &self,
        ctl: &KernelCtl<'_>,
        s: &mut StandViewMut<'_>,
        w: &WorldDraw,
        ov: &StepOverride,
        env: &EnvPeriod,
        dt: Period,
        _dds: DdsChain,
    ) -> Result<StepWitness, StepRefusal> {
        self.step(ctl, s, w, ov, env, dt)
    }
}

/// Compute App. D.11 stand metrics (`BA`, Reineke `SDI = TPA * (QMD/10)^1.605`, max live `dbh_in`,
/// and cohort age excluding `Ingrowth`; `B3D-WP-05a-11`) in fixed ascending record order using
/// `f64` accumulation and `lift::det::{sqrt, pow}`.
pub(crate) fn stand_metrics_from_columns(
    meta: &StandMeta,
    origin: &[PackedOrigin],
    dbh_in: &[f32],
    tpa: &[f32],
    regime_class: impl Into<String>,
    climate_class: impl Into<String>,
) -> StandMetrics {
    stand_metrics_from_rows(
        meta,
        (0..dbh_in.len()).map(|i| (origin[i], dbh_in[i], tpa[i])),
        regime_class,
        climate_class,
    )
}

fn stand_metrics_from_rows(
    meta: &StandMeta,
    rows: impl Iterator<Item = (PackedOrigin, f32, f32)>,
    regime_class: impl Into<String>,
    climate_class: impl Into<String>,
) -> StandMetrics {
    let mut tpa_sum = 0.0_f64;
    let mut ba_sum = 0.0_f64;
    let mut max_dbh = 0.0_f32;
    let mut earliest_year: Option<i32> = None;

    for (origin, d, t) in rows {
        if t <= 0.0 || !t.is_finite() {
            continue;
        }
        if d > max_dbh {
            max_dbh = d;
        }
        let d64 = f64::from(d);
        let t64 = f64::from(t);
        tpa_sum += t64;
        ba_sum += K_BA * d64 * d64 * t64;
        match origin.origin() {
            TreeOrigin::Planted | TreeOrigin::Natural => {
                let yr = i32::from(origin.calendar_year());
                earliest_year = Some(match earliest_year {
                    Some(prev) => prev.min(yr),
                    None => yr,
                });
            }
            TreeOrigin::Ingrowth => {}
        }
    }

    let at_year = meta.at.to_civil().0.year();
    let age_y = earliest_year.and_then(|yr| {
        let diff = at_year.checked_sub(yr)?;
        u16::try_from(diff).ok()
    });
    let sdi = if tpa_sum > 0.0 && ba_sum > 0.0 {
        let qmd = det::sqrt(ba_sum / (K_BA * tpa_sum));
        if qmd > 0.0 {
            tpa_sum * det::pow(qmd / 10.0, 1.605)
        } else {
            0.0
        }
    } else {
        0.0
    };

    StandMetrics {
        site_index_ft: meta.site.site_index_ft.clone(),
        age_y,
        max_dbh_in: max_dbh,
        ba_ft2_ac: ba_sum,
        sdi,
        regime_class: regime_class.into(),
        climate_class: climate_class.into(),
    }
}

/// Compute [`StandMetrics`] directly from a mutable [`StandViewMut`] (`B3D-WP-05a-11`).
pub fn stand_metrics_from_view(
    view: &StandViewMut<'_>,
    regime_class: impl Into<String>,
    climate_class: impl Into<String>,
) -> StandMetrics {
    stand_metrics_from_columns(
        view.meta,
        view.origin,
        view.dbh_in,
        view.tpa,
        regime_class,
        climate_class,
    )
}

/// Compute [`StandMetrics`] from an immutable [`StandView`] and its [`StandMeta`].
pub fn stand_metrics_from_stand(
    stand: &StandView<'_>,
    meta: &StandMeta,
    regime_class: impl Into<String>,
    climate_class: impl Into<String>,
) -> StandMetrics {
    stand_metrics_from_columns(
        meta,
        stand.origins(),
        stand.diameters_in(),
        stand.trees_per_acre(),
        regime_class,
        climate_class,
    )
}

/// Return the ids of members on `axis` whose required inputs are known (`B3D-WP-05a-66`) and whose
/// [`GrowthValidity`] box covers `m` (`INV-GROW-4`). Refuses `FFOREST-REF-700` (exit 3) when no
/// member remains.
#[allow(clippy::result_large_err)]
pub fn axis_support(
    axis: FluxAxis,
    members: &[AxisMember],
    site: &SiteDraw,
    m: &StandMetrics,
) -> Result<Vec<MemberId>, Refusal> {
    let mut supported = Vec::new();
    for mem in members.iter().filter(|mem| mem.axis == axis) {
        if mem.state_supported(site, m).is_ok() {
            supported.push(mem.id.clone());
        }
    }
    if supported.is_empty() {
        return Err(Refusal::at(REF_700, format!("growth.families.axis_empty.{axis:?}"))
            .expect("registered REF_700"));
    }
    Ok(supported)
}

/// Paired arm validity summary computed against the **original** joint roster without silent
/// renormalization (`INV-GROW-4`, `BD-151`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedValidity {
    pub valid: Vec<RealizationIdx>,
    pub excluded_mass: Ratio,
    pub indeterminate: bool,
}

/// Exclude any realization out of box in either `out_a` or `out_b` and compute exact
/// `excluded_mass = sum(out weights) / sum(all weights)` over the original joint roster.
#[allow(clippy::result_large_err)]
pub fn paired_validity(
    weights: &[(RealizationIdx, Weight)],
    out_a: &BTreeSet<RealizationIdx>,
    out_b: &BTreeSet<RealizationIdx>,
) -> Result<PairedValidity, Refusal> {
    let mut total = Ratio::ZERO;
    let mut excluded = Ratio::ZERO;
    let mut valid = Vec::with_capacity(weights.len());
    for &(r, w) in weights {
        if w < Ratio::ZERO {
            return Err(
                Refusal::at(REF_218, "growth.families.paired_validity.negative_weight")
                    .expect("registered REF_218"),
            );
        }
        total = total.checked_add(w).ok_or_else(|| {
            Refusal::at(REF_218, "growth.families.paired_validity.weight_overflow")
                .expect("registered REF_218")
        })?;
        if out_a.contains(&r) || out_b.contains(&r) {
            excluded = excluded.checked_add(w).ok_or_else(|| {
                Refusal::at(REF_218, "growth.families.paired_validity.excluded_overflow")
                    .expect("registered REF_218")
            })?;
        } else {
            valid.push(r);
        }
    }
    if total == Ratio::ZERO {
        return Err(
            Refusal::at(REF_218, "growth.families.paired_validity.zero_total_weight")
                .expect("registered REF_218"),
        );
    }
    let excluded_mass = excluded.checked_div(total).ok_or_else(|| {
        Refusal::at(REF_218, "growth.families.paired_validity.ratio_div")
            .expect("registered REF_218")
    })?;
    let indeterminate = excluded_mass > Ratio::ZERO;
    Ok(PairedValidity {
        valid,
        excluded_mass,
        indeterminate,
    })
}

/// One row from `registries/kernels.toml` (§12.4, `B3D-WP-05a-101`, `BD-066`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrowthKernelRow {
    pub id: String,
    pub philox: u64,
    pub class: DeterminismClass,
    pub isa_math: bool,
    pub simd: bool,
    pub parallel_reduction: bool,
    pub cost_ns_per_unit: u64,
}

/// Parse `registries/kernels.toml` rows using the §30.6 TOML subset without importing `fforest-ledger`.
#[allow(clippy::result_large_err)]
pub fn parse_kernel_rows(source: &str) -> Result<Vec<GrowthKernelRow>, Refusal> {
    let doc = registry::parse("registries/kernels.toml", source.as_bytes()).map_err(|_| {
        Refusal::at(REF_218, "growth.families.kernels.toml").expect("registered REF_218")
    })?;
    let Some(TomlValue::Array(items)) = doc.root.get("kernel") else {
        return Err(
            Refusal::at(REF_218, "growth.families.kernels.missing_array")
                .expect("registered REF_218"),
        );
    };
    let mut rows = Vec::with_capacity(items.len());
    for item in items {
        let TomlValue::Table(t) = item else {
            return Err(
                Refusal::at(REF_218, "growth.families.kernels.row_type")
                    .expect("registered REF_218"),
            );
        };
        let get_str = |k: &str| -> Result<String, Refusal> {
            match t.get(k) {
                Some(TomlValue::Str(s)) => Ok(s.clone()),
                _ => Err(
                    Refusal::at(REF_218, format!("growth.families.kernels.{k}"))
                        .expect("registered REF_218"),
                ),
            }
        };
        let get_bool = |k: &str| -> Result<bool, Refusal> {
            match t.get(k) {
                Some(TomlValue::Bool(b)) => Ok(*b),
                _ => Err(
                    Refusal::at(REF_218, format!("growth.families.kernels.{k}"))
                        .expect("registered REF_218"),
                ),
            }
        };
        let get_u64 = |k: &str| -> Result<u64, Refusal> {
            match t.get(k) {
                Some(TomlValue::Int(i)) if *i >= 0 => Ok(*i as u64),
                _ => Err(
                    Refusal::at(REF_218, format!("growth.families.kernels.{k}"))
                        .expect("registered REF_218"),
                ),
            }
        };
        let class_name = get_str("class")?;
        let class = DeterminismClass::from_name(&class_name).ok_or_else(|| {
            Refusal::at(REF_218, "growth.families.kernels.class").expect("registered REF_218")
        })?;
        rows.push(GrowthKernelRow {
            id: get_str("id")?,
            philox: get_u64("philox")?,
            class,
            isa_math: get_bool("isa_math")?,
            simd: get_bool("simd")?,
            parallel_reduction: get_bool("parallel_reduction")?,
            cost_ns_per_unit: get_u64("cost_ns_per_unit")?,
        });
    }
    Ok(rows)
}

/// Validate `B3D-WP-05a-101` invariants across growth kernel rows: `BitwisePortable`, scalar
/// (`isa_math`, `simd`, `parallel_reduction` all `false`), unique `id` and unique `philox` word
/// across all rows, and `cost_ns_per_unit == 100` for member step kernels.
#[allow(clippy::result_large_err)]
pub fn validate_growth_kernel_rows(
    all_rows: &[GrowthKernelRow],
    growth_member_step_ids: &BTreeSet<&str>,
) -> Result<(), Refusal> {
    let mut seen_ids = BTreeSet::new();
    let mut seen_philox = BTreeSet::new();
    for row in all_rows {
        if !seen_ids.insert(row.id.as_str()) {
            return Err(
                Refusal::at(REF_218, "growth.families.kernels.duplicate_id")
                    .expect("registered REF_218"),
            );
        }
        if !seen_philox.insert(row.philox) {
            return Err(
                Refusal::at(REF_218, "growth.families.kernels.duplicate_philox")
                    .expect("registered REF_218"),
            );
        }
        if row.cost_ns_per_unit == 0 {
            return Err(
                Refusal::at(REF_218, "growth.families.kernels.zero_cost")
                    .expect("registered REF_218"),
            );
        }
        if growth_member_step_ids.contains(row.id.as_str())
            && (row.class != DeterminismClass::BitwisePortable
                || row.isa_math
                || row.simd
                || row.parallel_reduction
                || row.cost_ns_per_unit != 100)
        {
            return Err(
                Refusal::at(REF_220, format!("growth.families.kernels.{}", row.id))
                    .expect("registered REF_220"),
            );
        }
    }
    Ok(())
}

/// Enforce `G-DET` (§12.4): requesting a determinism class stronger than the member's declared
/// `registries/kernels.toml` class refuses `FFOREST-REF-220`.
#[allow(clippy::result_large_err)]
pub fn check_kernel_determinism(
    requested: DeterminismClass,
    declared: DeterminismClass,
) -> Result<(), Refusal> {
    if declared.satisfies(requested) {
        Ok(())
    } else {
        Err(
            Refusal::at(REF_220, "growth.families.determinism.stronger_requested")
                .expect("registered REF_220"),
        )
    }
}

/// Optional post-step validity check specification passed to [`step_checked_with_box`].
pub struct StepBoxCheck<'a> {
    pub validity: &'a GrowthValidity,
    pub regime_class: &'a str,
    pub climate_class: &'a str,
    /// When the step applies a removal, `(pre_effective, post_effective)` `(BA, PBAL)` checked
    /// against `validity.release` (`ADR-GROW-11`).
    pub removal_release: Option<(EffectiveDensity, EffectiveDensity)>,
}

struct StagedSlice {
    meta: StandMeta,
    dbh_in: Vec<f32>,
    ht_ft: Vec<f32>,
    tpa: Vec<f32>,
    cr_pct: Vec<u8>,
    defect: Vec<PackedDefect>,
    damage: Vec<PackedDamage>,
    staged: RecordStage,
}

impl StagedSlice {
    fn clone_from(view: &StandViewMut<'_>) -> Self {
        Self {
            meta: view.meta.clone(),
            dbh_in: view.dbh_in.to_vec(),
            ht_ft: view.ht_ft.to_vec(),
            tpa: view.tpa.to_vec(),
            cr_pct: view.cr_pct.to_vec(),
            defect: view.defect.to_vec(),
            damage: view.damage.to_vec(),
            staged: view.staged.clone(),
        }
    }

    fn as_view<'a>(
        &'a mut self,
        rec_id: &'a [u32],
        species: &'a [fforest_core::data_contract::SpeciesCode],
        origin: &'a [PackedOrigin],
    ) -> StandViewMut<'a> {
        StandViewMut {
            meta: &mut self.meta,
            rec_id,
            species,
            origin,
            dbh_in: &mut self.dbh_in,
            ht_ft: &mut self.ht_ft,
            tpa: &mut self.tpa,
            cr_pct: &mut self.cr_pct,
            defect: &mut self.defect,
            damage: &mut self.damage,
            staged: &mut self.staged,
        }
    }

    fn commit_into(self, view: &mut StandViewMut<'_>) {
        *view.meta = self.meta;
        view.dbh_in.copy_from_slice(&self.dbh_in);
        view.ht_ft.copy_from_slice(&self.ht_ft);
        view.tpa.copy_from_slice(&self.tpa);
        view.cr_pct.copy_from_slice(&self.cr_pct);
        view.defect.copy_from_slice(&self.defect);
        view.damage.copy_from_slice(&self.damage);
        *view.staged = self.staged;
    }
}

/// Staged, conservation- and partial-cycle-guarded step (`INV-GROW-2`, `ADR-GROW-07`, `BD-151`).
///
/// Runs `model` on a staged copy of `view`. Any refusal (`700` validity, `701` residual / zero-flow
/// drift / non-finite, `702` unsupported partial cycle) leaves `view` and its slab digest
/// completely unchanged.
#[allow(clippy::result_large_err)]
pub fn step_checked<M: GrowthModel + ?Sized>(
    model: &M,
    ctl: &KernelCtl<'_>,
    view: &mut StandViewMut<'_>,
    w: &WorldDraw,
    ov: &StepOverride,
    env: &EnvPeriod,
    dt: Period,
) -> Result<StepWitness, Refusal> {
    step_checked_with_box(model, ctl, view, w, ov, env, dt, None, None)
}

/// Like [`step_checked`], also allowing a [`StepBoxCheck`] (next-state + joint removal release
/// cell; `ADR-GROW-11`) and an optional [`DdsChain`] (`B3D-WP-05a-37`).
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn step_checked_with_box<M: GrowthModel + ?Sized>(
    model: &M,
    ctl: &KernelCtl<'_>,
    view: &mut StandViewMut<'_>,
    w: &WorldDraw,
    ov: &StepOverride,
    env: &EnvPeriod,
    dt: Period,
    box_check: Option<&StepBoxCheck<'_>>,
    dds_chain: Option<DdsChain>,
) -> Result<StepWitness, Refusal> {
    if !(1..=5).contains(&dt.years) {
        return Err(
            Refusal::at(REF_218, "growth.step.period_years").expect("registered REF_218"),
        );
    }
    if dt.years < 5 && model.partial_cycle().is_none() {
        return Err(
            Refusal::at(REF_702, "growth.step.partial_cycle_unsupported")
                .expect("registered REF_702"),
        );
    }
    let mut staged = StagedSlice::clone_from(view);
    let witness = {
        let mut s_view = staged.as_view(view.rec_id, view.species, view.origin);
        let res = match dds_chain {
            Some(chain) => model.step_with_dds(ctl, &mut s_view, w, ov, env, dt, chain),
            None => model.step(ctl, &mut s_view, w, ov, env, dt),
        };
        res.map_err(|e| e.to_refusal())?
    };
    if let Some(bc) = box_check {
        // Include new cohorts awaiting rebuild, in exactly the same order
        // as the rebuilt slab. Refuse malformed additions before commit.
        let closing = staged
            .as_view(view.rec_id, view.species, view.origin)
            .closing_records()
            .map_err(|e| e.to_refusal())?;
        let next_metrics = stand_metrics_from_rows(
            &staged.meta,
            closing.iter().map(|r| (r.origin, r.dbh_in, r.tpa)),
            bc.regime_class,
            bc.climate_class,
        );
        if let Err(edge) = bc.validity.state_in_box(&next_metrics) {
            return Err(
                Refusal::at(REF_700, format!("growth.step.next_state.{edge:?}"))
                    .expect("registered REF_700"),
            );
        }
        if let Some((pre, post)) = bc.removal_release
            && bc.validity.removal_in_box(pre, post).is_err()
        {
            return Err(Refusal::at(REF_700, "growth.step.release_cell")
                .expect("registered REF_700"));
        }
    }
    // Enforce INV-GROW-2 and B3D-WP-05a-84 (exact zero-flow equality, <= 1e-6 relative residual,
    // balanced reclassification, finite non-negative terms) BEFORE committing to `view`.
    let mut work = fforest_core::money::wide::WorkBudget::default();
    witness.validate(&mut work).map_err(|e| e.to_refusal())?;
    staged.commit_into(view);
    Ok(witness)
}

/// Optional drivers for [`step_selection`] (`B3D-WP-05a-17`, `-37`, `-39`).
#[derive(Clone, Copy, Debug, Default)]
pub struct SelectionContext<'a> {
    /// Member id of the stationary climate member (returns `m = 1.0` without altering DDS).
    pub stationary_climate: Option<&'a MemberId>,
    /// Stand-level log-normal spatial residual `residual_s`; when `w.spatial` is `Some(spec)`,
    /// computes `f = exp(residual_s - stand_sd^2 / 2)`. Ignored (`f = 1.0`) when `w.spatial` is
    /// `None` unless `spatial_factor_override` is explicitly supplied by a caller/test.
    pub spatial_residual: Option<f64>,
    /// Explicit pre-computed spatial factor `f` (defaults to `1.0` when `w.spatial` is `None`).
    pub spatial_factor_override: Option<f64>,
}

/// Compute the log-normal spatial factor `f = exp(residual_s - stand_sd^2 / 2)` (`B3D-WP-05a-17`).
pub fn spatial_factor(residual_s: SpatialLogResidual, spec: &SpatialResidualSpec) -> f64 {
    let sd = spec.stand_sd.as_f64();
    det::exp(residual_s.0 - 0.5 * sd * sd)
}

/// Compose and execute all selected members of `w.members` in canonical order (`B3D-WP-05a-37`,
/// `B3D-WP-05a-109`):
/// 1. `Climate` member's `climate_multiplier` supplies `m` (skipped -> `m = 1.0` when absent,
///    when `stationary_climate` is selected, or when `ov.neutralize == Some(FluxAxis::Climate)`).
///    `accretion_shift` is scrubbed to `Ratio::ONE` so `Climate` never observes or applies `a`.
///    `Some(Err(r))` returns `Err(r)` unchanged before any member steps, leaving `view` intact.
/// 2. Spatial factor `f` (`1.0` when `w.spatial` is `None` unless overridden in `ctx`).
/// 3. `DiameterGrowth` owner via `step_with_dds(.., DdsChain { f, m })`.
/// 4. Remaining selected axes (other than `DiameterGrowth` and `Climate`) in `FluxAxis::ALL` order.
///
/// The entire multi-axis step runs on one staged copy of `view`; any refusal leaves `view` and
/// its slab digest byte-identical.
#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn step_selection(
    models: &BTreeMap<MemberId, &dyn GrowthModel>,
    ctl: &KernelCtl<'_>,
    view: &mut StandViewMut<'_>,
    w: &WorldDraw,
    ov: &StepOverride,
    env: &EnvPeriod,
    dt: Period,
    ctx: SelectionContext<'_>,
) -> Result<StepWitness, Refusal> {
    if !w.members.is_canonical() {
        return Err(
            Refusal::at(REF_218, "growth.step_selection.unsorted").expect("registered REF_218"),
        );
    }
    let mut staged = StagedSlice::clone_from(view);

    // 1. Climate multiplier (without passing accretion_shift `a`).
    let m = if ov.neutralize == Some(FluxAxis::Climate) {
        1.0
    } else if let Some(clim_id) = w.members.get(FluxAxis::Climate) {
        if ctx.stationary_climate.is_some_and(|st| st == clim_id) {
            1.0
        } else {
            let model = *models.get(clim_id).ok_or_else(|| {
                Refusal::at(REF_218, "growth.step_selection.missing_climate_model")
                    .expect("registered REF_218")
            })?;
            let climate_ov = ov.scoped_to_axis(FluxAxis::Climate);
            let s_view = staged.as_view(view.rec_id, view.species, view.origin);
            match model.climate_multiplier(ctl, &s_view, w, &climate_ov, env, dt) {
                None => 1.0,
                Some(Ok(val)) if val.is_finite() => val,
                Some(Ok(_)) => {
                    return Err(
                        Refusal::at(REF_218, "growth.step_selection.climate_nonfinite")
                            .expect("registered REF_218"),
                    );
                }
                Some(Err(refusal)) => return Err(refusal),
            }
        }
    } else {
        1.0
    };

    // 2. Spatial factor `f`.
    let f = if let Some(explicit) = ctx.spatial_factor_override {
        if !explicit.is_finite() {
            return Err(
                Refusal::at(REF_218, "growth.step_selection.spatial_nonfinite")
                    .expect("registered REF_218"),
            );
        }
        explicit
    } else if let Some(ref spec) = w.spatial {
        let res = ctx.spatial_residual.unwrap_or(0.0);
        if !res.is_finite() {
            return Err(
                Refusal::at(REF_218, "growth.step_selection.spatial_residual_nonfinite")
                    .expect("registered REF_218"),
            );
        }
        spatial_factor(SpatialLogResidual(res), spec)
    } else {
        1.0
    };

    let dds = DdsChain { f, m };
    let mut combined: Option<StepWitness> = None;

    // 3. DiameterGrowth owner first with `DdsChain { f, m }`.
    if let Some(dg_id) = w.members.get(FluxAxis::DiameterGrowth) {
        let model = *models.get(dg_id).ok_or_else(|| {
            Refusal::at(REF_218, "growth.step_selection.missing_diameter_model")
                .expect("registered REF_218")
        })?;
        let dg_ov = ov.scoped_to_axis(FluxAxis::DiameterGrowth);
        let mut s_view = staged.as_view(view.rec_id, view.species, view.origin);
        let wit =
            step_checked_with_box(model, ctl, &mut s_view, w, &dg_ov, env, dt, None, Some(dds))?;
        combined = Some(wit);
    }

    // 4. All remaining active axes in `FluxAxis::ALL` order (skipping DiameterGrowth and Climate).
    for axis in FluxAxis::ALL {
        if matches!(axis, FluxAxis::DiameterGrowth | FluxAxis::Climate) {
            continue;
        }
        let Some(mid) = w.members.get(axis) else {
            continue;
        };
        let model = *models.get(mid).ok_or_else(|| {
            Refusal::at(REF_218, format!("growth.step_selection.missing.{axis:?}"))
                .expect("registered REF_218")
        })?;
        let axis_ov = ov.scoped_to_axis(axis);
        let mut s_view = staged.as_view(view.rec_id, view.species, view.origin);
        let wit = step_checked(model, ctl, &mut s_view, w, &axis_ov, env, dt)?;
        combined = Some(match combined {
            None => wit,
            Some(prev) => merge_witnesses(prev, wit),
        });
    }

    let final_witness = combined.unwrap_or(StepWitness {
        opening: ProductVec::ZERO,
        accretion: ProductVec::ZERO,
        mortality: ProductVec::ZERO,
        removals: ProductVec::ZERO,
        reclass_in: ProductVec::ZERO,
        reclass_out: ProductVec::ZERO,
        closing: ProductVec::ZERO,
    });
    let mut work = fforest_core::money::wide::WorkBudget::default();
    final_witness
        .validate(&mut work)
        .map_err(|e| e.to_refusal())?;

    staged.commit_into(view);
    Ok(final_witness)
}

fn merge_witnesses(a: StepWitness, b: StepWitness) -> StepWitness {
    let add = |x: ProductVec, y: ProductVec| {
        ProductVec(std::array::from_fn(|i| x.0[i] + y.0[i]))
    };
    StepWitness {
        opening: a.opening,
        accretion: add(a.accretion, b.accretion),
        mortality: add(a.mortality, b.mortality),
        removals: add(a.removals, b.removals),
        reclass_in: add(a.reclass_in, b.reclass_in),
        reclass_out: add(a.reclass_out, b.reclass_out),
        closing: b.closing,
    }
}
