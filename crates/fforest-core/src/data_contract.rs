//! Licence metadata shared by source and document references (§33.4).
//!
//! These are data-only tags and canonical codecs. They grant no permission
//! to ingest, retain or export a document; admission belongs to the data lane.

use std::collections::{BTreeMap, BTreeSet};

use crate::canonical::{Canonical, Error, Value, obj, require_fields, variant};
use crate::ids::{Digest32, Sha256};
use crate::refusal::{REF_218, REF_276, Refusal, RefusalCode};
use crate::time::Days;
use crate::units::Ratio;

mod capture;
pub mod exchange;
mod fia;
pub mod fia_baseline;
pub mod fia_due;
mod lane;
pub mod licence_check;
mod notice;
pub mod notice_bundle;
mod objective;
pub mod obs_guard;
pub mod provenance;
mod qoe;
pub mod resolver;
mod rights;
mod treemap;

pub use capture::{CaptureCosts, CaptureMechanism, CaptureParty, ValueBridge, ValueBridgeInput};
pub use exchange::{
    AnalogFringe, AnalogMillEvent, AnalogMillNode, AnalogMillUniverse, FMT_DATATOMB_1_DOMAIN,
    MillEventKind, MillEventRevision, MillJurisdiction, PROMOTE_CHECKS, PresaleManifest,
    PromoteReceipt, TombstoneCause, TombstoneLine, TombstoneTarget, format_utc_second,
    is_valid_utc_second, is_valid_ymd_date, verify_tombstone_journal,
};
pub use fia::{
    CauseProtocol, CensoringRecord, DbhProtocol, EvalType, FIA_UNIT_FEET, FIA_UNIT_INCHES,
    FIA_UNIT_METRES, FIA_UNIT_MM_PER_YEAR, FIA_UNIT_SQFT_PER_ACRE, FIA_UNIT_TREES_PER_ACRE,
    FMT_FIAPAIR_1_DOMAIN, FiaEpochEntry, FiaHoldoutManifest, FiaPairCond, FiaPairCorpus,
    FiaPairRow, FiaPairTree, FiaSiteTree, FiaSnapshotRef, FiaTreeStatus, SpeciesCode, StateCode,
    StemMeasurementProtocol,
};
pub use fia_due::{
    FiaRotationPin, FiaSlot, FiaSlotOutcome, decode_fia_outcomes, decode_fia_roster,
    encode_fia_outcomes, encode_fia_roster,
};
pub use lane::{
    CoverageMask, DataLaneProvenance, DataSourceRecord, EmittedCell, EmittedRow, Entitlement,
    IngestLeafResult, MirrorReceipt, MvcTier, NoticeBundle, NoticeLine, ProductPolicy,
    QuarantineReport, SourceRow, ValidationCorpusManifest, decode, decode_sources_toml,
    decode_terrain_thresholds_toml, encode,
};
pub use licence_check::{
    ExportBundle, ExportKind, ExportMember, ExportReceipt, admit, admit_with_change_note,
    check_source_rows, check_use, entitlement_digest, entitlement_valid, join_manifest_provenance,
    join_sets, verbatim_scan, verify_export,
};
pub use notice::PlanLineStaleNotice;
pub use notice_bundle::{
    TermsEntry, TermsIndex, build_notice, check_notice, notice_digest, render_notice_txt,
};
pub use objective::{
    CvarLimit, MandateKind, ObjectiveAmount, ObjectiveDenominator, ObjectiveUnit, ObjectiveValue,
    RiskBudget, RiskPreference,
};
pub use obs_guard::{
    LandbaseProvenance, ObservationClaim, admits_measured_field, admits_stand_prior,
    check_independent_confirmations, independent_groups, require_real,
};
pub use provenance::{
    AdmittedInput, CallerClearance, GapMaskRef, fold as fold_provenance, is_decision_grade,
    mvc_tier_rank,
};
pub use qoe::{QoeCheckReport, QoeFindingKind, QoeFlag, ValuationBasis};
pub use resolver::{
    Cadence, EvidenceMethod, NativeSupport, OutcomeProductRecord, OutcomeVintageRule,
    ProductRecord, ResolverSourceSpec, admits_measured, admits_measured_outcome,
    admits_measured_product, decode_resolvers_toml, encode_resolvers_toml,
};
pub use rights::{IncomeClass, IncomeStream, RightKind, RightsBundle};
pub use treemap::TreeMapStandPrior;

/// S0 material passed from the sealer to ingest for FMT-MILLKEY-1 (BD-041).
/// This data type grants no access to sealed worlds. Its file codec and OS
/// permissions belong to the sealer/ingest boundary, not this pure module.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MillRankKey {
    pub rank_key: crate::rand::PhiloxKey,
    pub haul_cells: Vec<crate::ids::CellId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LicenceTier {
    T1PublicDomain,
    T2OpenAttribution {
        licence_id: String,
        required_notice: String,
        change_note_required: bool,
    },
    T3IsolatedOrFactsOnly {
        boundary: IsolationBoundary,
        max_verbatim_bytes: usize,
    },
    T4Banned {
        reason: BanReason,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LicenceTierKey {
    T1,
    T2,
    T3,
    T4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsolationBoundary {
    SubprocessOnly,
    FactsOnlyNoRawExport,
    OracleLaneTransferred,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BanReason {
    PaidProprietarySeries,
    TmsRepublishedExtension,
    ExchangeMarketDataNoLic,
    ShareAlikeDatabaseTaint,
    NonCommercialPlatformTos,
    RestrictedProvincialLicence,
}

impl LicenceTier {
    pub const fn key(&self) -> LicenceTierKey {
        match self {
            Self::T1PublicDomain => LicenceTierKey::T1,
            Self::T2OpenAttribution { .. } => LicenceTierKey::T2,
            Self::T3IsolatedOrFactsOnly { .. } => LicenceTierKey::T3,
            Self::T4Banned { .. } => LicenceTierKey::T4,
        }
    }
}

macro_rules! tags {
    ($kind:ident { $($tag:ident),+ $(,)? }) => {
        impl Canonical for $kind {
            fn to_value(&self) -> Value {
                Value::str(match self { $(Self::$tag => stringify!($tag)),+ })
            }
            fn from_value(value: &Value) -> Result<Self, Error> {
                match value.as_str() {
                    $(Some(stringify!($tag)) => Ok(Self::$tag)),+,
                    _ => Err(Error::new(0, concat!("invalid ", stringify!($kind)))),
                }
            }
        }
    };
}

/// §33.4 source-row availability partition; K0 maps it to §7.4 `KnowledgeState`
/// (`Redacted > NotObservable > Emitted`, BD-045 / B3D-WP-01a-71).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowState {
    Emitted,
    Redacted,
    NotObservable,
}

tags!(RowState {
    Emitted,
    Redacted,
    NotObservable,
});

tags!(LicenceTierKey { T1, T2, T3, T4 });
tags!(IsolationBoundary {
    SubprocessOnly,
    FactsOnlyNoRawExport,
    OracleLaneTransferred
});
tags!(BanReason {
    PaidProprietarySeries,
    TmsRepublishedExtension,
    ExchangeMarketDataNoLic,
    ShareAlikeDatabaseTaint,
    NonCommercialPlatformTos,
    RestrictedProvincialLicence,
});

fn read<T: Canonical>(value: &Value, field: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(field)
            .ok_or_else(|| Error::new(0, format!("missing licence field {field}")))?,
    )
}

impl Canonical for LicenceTier {
    fn to_value(&self) -> Value {
        match self {
            Self::T1PublicDomain => Value::str("T1PublicDomain"),
            Self::T2OpenAttribution {
                licence_id,
                required_notice,
                change_note_required,
            } => variant(
                "T2OpenAttribution",
                obj([
                    ("licence_id", licence_id.to_value()),
                    ("required_notice", required_notice.to_value()),
                    ("change_note_required", change_note_required.to_value()),
                ]),
            ),
            Self::T3IsolatedOrFactsOnly {
                boundary,
                max_verbatim_bytes,
            } => variant(
                "T3IsolatedOrFactsOnly",
                obj([
                    ("boundary", boundary.to_value()),
                    (
                        "max_verbatim_bytes",
                        (*max_verbatim_bytes as u64).to_value(),
                    ),
                ]),
            ),
            Self::T4Banned { reason } => variant("T4Banned", obj([("reason", reason.to_value())])),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.as_str() == Some("T1PublicDomain") {
            return Ok(Self::T1PublicDomain);
        }
        let fields = value
            .as_object()
            .filter(|fields| fields.len() == 1)
            .ok_or_else(|| Error::new(0, "expected a licence tier variant"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "T2OpenAttribution" => {
                require_fields(
                    payload,
                    &["licence_id", "required_notice", "change_note_required"],
                )?;
                Ok(Self::T2OpenAttribution {
                    licence_id: read(payload, "licence_id")?,
                    required_notice: read(payload, "required_notice")?,
                    change_note_required: read(payload, "change_note_required")?,
                })
            }
            "T3IsolatedOrFactsOnly" => {
                require_fields(payload, &["boundary", "max_verbatim_bytes"])?;
                let max_verbatim_bytes =
                    usize::try_from(read::<u64>(payload, "max_verbatim_bytes")?)
                        .map_err(|_| Error::new(0, "max_verbatim_bytes exceeds platform range"))?;
                Ok(Self::T3IsolatedOrFactsOnly {
                    boundary: read(payload, "boundary")?,
                    max_verbatim_bytes,
                })
            }
            "T4Banned" => {
                require_fields(payload, &["reason"])?;
                Ok(Self::T4Banned {
                    reason: read(payload, "reason")?,
                })
            }
            _ => Err(Error::new(0, "unknown licence tier")),
        }
    }
}

/// Permitted downstream operations for a source obligation (§33.4, BD-030).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AllowedUse {
    Ingest,
    Fit,
    Derive,
    PublicRelease,
    RawRedistribute,
}

impl AllowedUse {
    pub const ALL: [Self; 5] = [
        Self::Ingest,
        Self::Fit,
        Self::Derive,
        Self::PublicRelease,
        Self::RawRedistribute,
    ];
}

tags!(AllowedUse {
    Ingest,
    Fit,
    Derive,
    PublicRelease,
    RawRedistribute
});

/// Attribution notice attached to an open-licence source (§33.4, BD-030).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoticeEntry {
    pub source_id: String,
    pub licence_id: String,
    pub text: String,
    pub change_note: Option<String>,
}

impl Canonical for NoticeEntry {
    fn to_value(&self) -> Value {
        obj([
            ("change_note", self.change_note.to_value()),
            ("licence_id", self.licence_id.to_value()),
            ("source_id", self.source_id.to_value()),
            ("text", self.text.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["change_note", "licence_id", "source_id", "text"])?;
        Ok(Self {
            change_note: read(value, "change_note")?,
            licence_id: read(value, "licence_id")?,
            source_id: read(value, "source_id")?,
            text: read(value, "text")?,
        })
    }
}

/// Per-source licence terms and obligations (§33.4, BD-030).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceObligation {
    pub terms_sha256: Sha256,
    pub terms_version: String,
    pub tier: LicenceTierKey,
    pub uses: BTreeSet<AllowedUse>,
    pub isolation: Option<(IsolationBoundary, usize)>,
    pub notice: Option<NoticeEntry>,
    pub entitlement: Option<Digest32>,
    pub lineage: Vec<String>,
}

impl Canonical for SourceObligation {
    fn to_value(&self) -> Value {
        let isolation = match self.isolation {
            None => Value::Null,
            Some((boundary, max_bytes)) => {
                Value::Array(vec![boundary.to_value(), (max_bytes as u64).to_value()])
            }
        };
        obj([
            ("entitlement", self.entitlement.to_value()),
            ("isolation", isolation),
            ("lineage", self.lineage.to_value()),
            ("notice", self.notice.to_value()),
            ("terms_sha256", self.terms_sha256.to_value()),
            ("terms_version", self.terms_version.to_value()),
            ("tier", self.tier.to_value()),
            ("uses", self.uses.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "entitlement",
                "isolation",
                "lineage",
                "notice",
                "terms_sha256",
                "terms_version",
                "tier",
                "uses",
            ],
        )?;
        let isolation = match value.get("isolation").expect("validated") {
            Value::Null => None,
            Value::Array(items) if items.len() == 2 => {
                let boundary = IsolationBoundary::from_value(&items[0])?;
                let max_bytes = usize::try_from(u64::from_value(&items[1])?)
                    .map_err(|_| Error::new(0, "isolation max_verbatim_bytes exceeds usize"))?;
                Some((boundary, max_bytes))
            }
            _ => return Err(Error::new(0, "isolation must be null or [boundary, bytes]")),
        };
        Ok(Self {
            terms_sha256: read(value, "terms_sha256")?,
            terms_version: read(value, "terms_version")?,
            tier: read(value, "tier")?,
            uses: read(value, "uses")?,
            isolation,
            notice: read(value, "notice")?,
            entitlement: read(value, "entitlement")?,
            lineage: read(value, "lineage")?,
        })
    }
}

/// Error returned when two `SourceObligation` entries for the same source disagree on immutable terms
/// (§33.4, B3D-WP-03-66; callers surface this as FFOREST-REF-276).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LicenceJoinError {
    ConflictingObligation { source_id: String },
}

impl LicenceJoinError {
    /// S0 refusal code carried by `ConflictingObligation` (`FFOREST-REF-276`, B3D-WP-03-61).
    pub const fn code(&self) -> RefusalCode {
        REF_276
    }
}

impl std::fmt::Display for LicenceJoinError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConflictingObligation { source_id } => {
                write!(f, "conflicting source obligation for `{source_id}`")
            }
        }
    }
}

impl std::error::Error for LicenceJoinError {}

/// Join-semilattice of licence tiers and per-source obligations (§33.4, BD-030; INV-DATA-1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LicenceSet {
    pub tiers: BTreeSet<LicenceTierKey>,
    pub sources: BTreeMap<String, SourceObligation>,
}

impl Canonical for LicenceSet {
    fn to_value(&self) -> Value {
        let sources = Value::Object(
            self.sources
                .iter()
                .map(|(k, v)| (k.clone(), v.to_value()))
                .collect(),
        );
        obj([("sources", sources), ("tiers", self.tiers.to_value())])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["sources", "tiers"])?;
        let tiers = BTreeSet::<LicenceTierKey>::from_value(value.get("tiers").expect("validated"))?;
        let raw_sources = value
            .get("sources")
            .expect("validated")
            .as_object()
            .ok_or_else(|| Error::new(0, "LicenceSet.sources must be an object"))?;
        let mut sources = BTreeMap::new();
        for (k, v) in raw_sources {
            if !crate::ids::valid_key(k) {
                return Err(Error::new(0, "invalid source id in LicenceSet.sources"));
            }
            let ob = SourceObligation::from_value(v)?;
            if sources.insert(k.clone(), ob).is_some() {
                return Err(Error::new(0, "duplicate source id in LicenceSet.sources"));
            }
        }
        Ok(Self { tiers, sources })
    }
}

impl LicenceSet {
    pub fn empty() -> Self {
        Self::default()
    }

    /// Join two licence sets: union tiers, union sources by source id, intersecting `uses` and
    /// unioning sorted `lineage` when a source id appears in both with identical immutable terms.
    /// Returns `ConflictingObligation` if any immutable term differs.
    pub fn join(&self, other: &Self) -> Result<Self, LicenceJoinError> {
        let mut tiers: BTreeSet<LicenceTierKey> = self.tiers.union(&other.tiers).copied().collect();
        let mut sources = self.sources.clone();
        for (source_id, rhs) in &other.sources {
            tiers.insert(rhs.tier);
            match sources.get_mut(source_id) {
                None => {
                    sources.insert(source_id.clone(), rhs.clone());
                }
                Some(lhs) => {
                    if lhs.terms_sha256 != rhs.terms_sha256
                        || lhs.terms_version != rhs.terms_version
                        || lhs.tier != rhs.tier
                        || lhs.isolation != rhs.isolation
                        || lhs.notice != rhs.notice
                        || lhs.entitlement != rhs.entitlement
                    {
                        return Err(LicenceJoinError::ConflictingObligation {
                            source_id: source_id.clone(),
                        });
                    }
                    lhs.uses = lhs.uses.intersection(&rhs.uses).copied().collect();
                    let mut merged: BTreeSet<String> = lhs.lineage.iter().cloned().collect();
                    merged.extend(rhs.lineage.iter().cloned());
                    lhs.lineage = merged.into_iter().collect();
                }
            }
        }
        for s in sources.values() {
            tiers.insert(s.tier);
        }
        Ok(Self { tiers, sources })
    }

    /// Intersection of `uses` over all sources (or all uses when no source constrains it and not T4-banned).
    pub fn allowed_uses(&self) -> BTreeSet<AllowedUse> {
        if self.has_t4_banned() {
            return BTreeSet::new();
        }
        let mut it = self.sources.values();
        let Some(first) = it.next() else {
            return AllowedUse::ALL.into_iter().collect();
        };
        let mut acc = first.uses.clone();
        for s in it {
            acc = acc.intersection(&s.uses).copied().collect();
        }
        acc
    }

    /// INV-DATA-1: T4Banned is absorbing for PublicCore.
    pub fn has_t4_banned(&self) -> bool {
        self.tiers.contains(&LicenceTierKey::T4)
            || self.sources.values().any(|s| s.tier == LicenceTierKey::T4)
    }
}

/// Wrapper marking imported untrusted payloads (INV-AUTH-8; data only, BD-030).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Untrusted<T>(pub T);

impl<T: Canonical> Canonical for Untrusted<T> {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        T::from_value(value).map(Self)
    }
}

/// ECOMAP07 MAP_UNIT_SYMBOL, e.g. `"232Fb"` (B3D-WP-04-02, BD-030).
///
/// ```compile_fail
/// use fforest_core::data_contract::{EcoUnitCode, FvsSnEcoUnit};
/// fn take_fvs(_: FvsSnEcoUnit) {}
/// take_fvs(EcoUnitCode("232Fb".into()));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EcoUnitCode(pub String);

impl Canonical for EcoUnitCode {
    fn to_value(&self) -> Value {
        Value::str(self.0.as_str())
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        let s = value
            .as_str()
            .ok_or_else(|| Error::new(0, "EcoUnitCode must be a string"))?;
        if !crate::ids::valid_key(s) {
            return Err(Error::new(0, "invalid EcoUnitCode key"));
        }
        Ok(Self(s.to_owned()))
    }
}

/// Checked FVS-SN ecological unit key (B3D-WP-04-03, BD-030).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FvsSnEcoUnit(pub String);

/// Regional slope thresholds in permille (§33.4, B3D-WP-04-102, BD-030).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerrainThresholds {
    pub region: String,
    pub edition: String,
    pub max_slope_permille: [u16; 3],
}

impl TerrainThresholds {
    /// Enforce strictly ascending `[ground, steep, cable]` slope thresholds (`ground < steep < cable`),
    /// refusing `FFOREST-REF-218` (exit 8) otherwise (BD-090, B3D-WP-03-20, B3D-WP-04-102).
    pub fn validate(&self) -> Result<(), Refusal> {
        let ok_str = |s: &str| !s.is_empty() && s.trim() == s && !s.chars().any(char::is_control);
        if !ok_str(&self.region) || !ok_str(&self.edition) {
            return Err(
                Refusal::at(REF_218, "data_contract.terrain_thresholds.label")
                    .expect("owned refusal 218"),
            );
        }
        let [ground, steep, cable] = self.max_slope_permille;
        if !(ground < steep && steep < cable) {
            return Err(
                Refusal::at(REF_218, "data_contract.terrain_thresholds.slope_order")
                    .expect("owned refusal 218"),
            );
        }
        Ok(())
    }
}

impl Canonical for TerrainThresholds {
    fn to_value(&self) -> Value {
        obj([
            ("edition", self.edition.to_value()),
            (
                "max_slope_permille",
                Value::Array(
                    self.max_slope_permille
                        .iter()
                        .map(Canonical::to_value)
                        .collect(),
                ),
            ),
            ("region", self.region.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["edition", "max_slope_permille", "region"])?;
        let raw = value
            .get("max_slope_permille")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 3)
            .ok_or_else(|| Error::new(0, "max_slope_permille must be a 3-element array"))?;
        let out = Self {
            region: read(value, "region")?,
            edition: read(value, "edition")?,
            max_slope_permille: [
                u16::from_value(&raw[0])?,
                u16::from_value(&raw[1])?,
                u16::from_value(&raw[2])?,
            ],
        };
        out.validate()
            .map_err(|_| Error::new(0, "TerrainThresholds must satisfy ground < steep < cable"))?;
        Ok(out)
    }
}

/// Low-bits-first packed damage tag: bits 0–7 hazard, 8–15 severity, 16–31 flags (BD-030).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackedDamage(pub u32);

impl PackedDamage {
    pub const fn pack(hazard: u8, severity: u8, flags: u16) -> Self {
        Self((hazard as u32) | ((severity as u32) << 8) | ((flags as u32) << 16))
    }

    pub const fn hazard(self) -> u8 {
        (self.0 & 0xff) as u8
    }

    pub const fn severity(self) -> u8 {
        ((self.0 >> 8) & 0xff) as u8
    }

    pub const fn flags(self) -> u16 {
        ((self.0 >> 16) & 0xffff) as u16
    }
}

/// Parametric stress shift over exact S0 `Ratio` and `Days` (BD-030, B3D-WP-01a-03).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HazardShift {
    HeavierFireSizeTail { xi_delta: Ratio },
    TrendFamily { k: Ratio },
    CrossRegionCorrelation { rho: Ratio },
    SalvageMarketShock { price_drop: Ratio, lag: Days },
    SurveyCollapse { q_scale: Ratio },
    IndependentDraws,
}

#[cfg(test)]
mod bd090_tests;
#[cfg(test)]
mod bd700_tests;
#[cfg(test)]
pub mod props;

#[cfg(test)]
mod tests {
    use super::*;

    fn ob(tier: LicenceTierKey, uses: &[AllowedUse], lineage: &[&str]) -> SourceObligation {
        SourceObligation {
            terms_sha256: Sha256([0x11; 32]),
            terms_version: "2026-01".into(),
            tier,
            uses: uses.iter().copied().collect(),
            isolation: None,
            notice: None,
            entitlement: None,
            lineage: lineage.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    #[test]
    fn licence_join_union_by_source() {
        let mut a = LicenceSet::empty();
        a.sources.insert(
            "fia".into(),
            ob(LicenceTierKey::T1, &[AllowedUse::Ingest, AllowedUse::Fit], &["a"]),
        );
        let mut b = LicenceSet::empty();
        b.sources.insert(
            "usfs".into(),
            ob(LicenceTierKey::T2, &[AllowedUse::Ingest, AllowedUse::Derive], &["b"]),
        );
        let j = a.join(&b).unwrap();
        assert_eq!(j.sources.len(), 2);
        assert!(j.tiers.contains(&LicenceTierKey::T1));
        assert!(j.tiers.contains(&LicenceTierKey::T2));
    }

    #[test]
    fn allowed_uses_intersection() {
        let mut a = LicenceSet::empty();
        a.sources.insert(
            "s1".into(),
            ob(
                LicenceTierKey::T1,
                &[AllowedUse::Ingest, AllowedUse::Fit, AllowedUse::Derive],
                &[],
            ),
        );
        a.sources.insert(
            "s2".into(),
            ob(
                LicenceTierKey::T2,
                &[AllowedUse::Ingest, AllowedUse::Derive, AllowedUse::PublicRelease],
                &[],
            ),
        );
        assert_eq!(
            a.allowed_uses(),
            BTreeSet::from([AllowedUse::Ingest, AllowedUse::Derive])
        );
    }

    #[test]
    fn same_source_merge_intersects_uses_unions_lineage() {
        let mut a = LicenceSet::empty();
        a.sources.insert(
            "s1".into(),
            ob(
                LicenceTierKey::T2,
                &[AllowedUse::Ingest, AllowedUse::Fit],
                &["z", "a"],
            ),
        );
        let mut b = LicenceSet::empty();
        b.sources.insert(
            "s1".into(),
            ob(
                LicenceTierKey::T2,
                &[AllowedUse::Ingest, AllowedUse::Derive],
                &["m", "a"],
            ),
        );
        let j = a.join(&b).unwrap();
        let merged = &j.sources["s1"];
        assert_eq!(merged.uses, BTreeSet::from([AllowedUse::Ingest]));
        assert_eq!(merged.lineage, vec!["a", "m", "z"]);
    }

    #[test]
    fn same_source_conflict_each_field() {
        let base = ob(LicenceTierKey::T2, &[AllowedUse::Ingest], &[]);
        let mut diffs = Vec::new();
        let mut d1 = base.clone();
        d1.terms_sha256 = Sha256([0x22; 32]);
        diffs.push(d1);
        let mut d2 = base.clone();
        d2.terms_version = "2026-02".into();
        diffs.push(d2);
        let mut d3 = base.clone();
        d3.tier = LicenceTierKey::T3;
        diffs.push(d3);
        let mut d4 = base.clone();
        d4.isolation = Some((IsolationBoundary::SubprocessOnly, 128));
        diffs.push(d4);
        let mut d5 = base.clone();
        d5.notice = Some(NoticeEntry {
            source_id: "s1".into(),
            licence_id: "CC-BY-4.0".into(),
            text: "attr".into(),
            change_note: None,
        });
        diffs.push(d5);
        let mut d6 = base.clone();
        d6.entitlement = Some(Digest32([0xaa; 32]));
        diffs.push(d6);

        let mut left = LicenceSet::empty();
        left.sources.insert("s1".into(), base);
        for d in diffs {
            let mut right = LicenceSet::empty();
            right.sources.insert("s1".into(), d);
            assert_eq!(
                left.join(&right).unwrap_err(),
                LicenceJoinError::ConflictingObligation {
                    source_id: "s1".into(),
                }
            );
        }
    }

    #[test]
    fn t4_survives_join() {
        let mut a = LicenceSet::empty();
        a.tiers.insert(LicenceTierKey::T1);
        let mut b = LicenceSet::empty();
        b.tiers.insert(LicenceTierKey::T4);
        let j = a.join(&b).unwrap();
        assert!(j.has_t4_banned());
        assert!(j.allowed_uses().is_empty());
    }

    #[test]
    fn authz_reexports_licence_set_and_untrusted() {
        let _: crate::authz::LicenceSet = LicenceSet::empty();
        let u: crate::authz::Untrusted<u8> = Untrusted(7);
        assert_eq!(u.0, 7);
    }

    #[test]
    fn packed_damage_low_bits_first() {
        let p = PackedDamage::pack(0x12, 0x34, 0x5678);
        assert_eq!(p.0, 0x5678_3412);
        assert_eq!((p.hazard(), p.severity(), p.flags()), (0x12, 0x34, 0x5678));
    }

    #[test]
    fn hazard_shift_over_ratio() {
        let r = Ratio::new(1, 4).unwrap();
        let s = HazardShift::SalvageMarketShock {
            price_drop: r,
            lag: Days(30),
        };
        assert_eq!(
            s,
            HazardShift::SalvageMarketShock {
                price_drop: Ratio::new(2, 8).unwrap(),
                lag: Days(30),
            }
        );
    }

    #[test]
    fn ban_reason_six_variants_golden() {
        let golden = include_str!("../tests/golden/data_contract/ban_reason.txt");
        let names: Vec<&str> = [
            BanReason::PaidProprietarySeries,
            BanReason::TmsRepublishedExtension,
            BanReason::ExchangeMarketDataNoLic,
            BanReason::ShareAlikeDatabaseTaint,
            BanReason::NonCommercialPlatformTos,
            BanReason::RestrictedProvincialLicence,
        ]
        .iter()
        .map(|b| match b.to_value() {
            Value::Str(s) => match s.as_str() {
                "PaidProprietarySeries" => "PaidProprietarySeries",
                "TmsRepublishedExtension" => "TmsRepublishedExtension",
                "ExchangeMarketDataNoLic" => "ExchangeMarketDataNoLic",
                "ShareAlikeDatabaseTaint" => "ShareAlikeDatabaseTaint",
                "NonCommercialPlatformTos" => "NonCommercialPlatformTos",
                "RestrictedProvincialLicence" => "RestrictedProvincialLicence",
                _ => unreachable!(),
            },
            _ => unreachable!(),
        })
        .collect();
        let want: Vec<&str> = golden.lines().collect();
        assert_eq!(names, want);
    }

    #[test]
    fn row_state_roundtrips_all_three() {
        for state in [
            RowState::Emitted,
            RowState::Redacted,
            RowState::NotObservable,
        ] {
            let bytes = crate::canonical::to_bytes(&state).unwrap();
            assert_eq!(crate::canonical::from_bytes::<RowState>(&bytes).unwrap(), state);
        }
        assert!(crate::canonical::from_bytes::<RowState>(br#""Unknown""#).is_err());
    }

    #[test]
    fn terrain_thresholds_construct() {
        let t = TerrainThresholds {
            region: "PNW".into(),
            edition: "2026".into(),
            max_slope_permille: [300, 500, 800],
        };
        assert_eq!(t.max_slope_permille, [300, 500, 800]);
    }
}

#[cfg(test)]
mod mill {
    mod tests {
        use crate::authz::{Label, StatutoryFlag};
        use crate::canonical;
        use crate::data_contract::{
            AnalogFringe, AnalogMillEvent, AnalogMillNode, AnalogMillUniverse, LicenceSet,
            MillEventKind, MillEventRevision, MillJurisdiction, decode, encode,
        };
        use crate::ids::{CellId, Digest32, TileId};
        use crate::refusal::REF_218;
        use crate::time::{CivilDate, ForestTime};
        use crate::units::{EvidenceClass, ExactQty, MeasUnit, ProductClass};

        fn sample_cell() -> CellId {
            CellId {
                tile: TileId { y: 31, x: -94 },
                row: 4,
                col: 9,
            }
        }

        #[test]
        fn millu_roundtrip() {
            let mut label = Label::public();
            label.statutory.insert(StatutoryFlag::RealEntityAnalog);
            label.statutory.insert(StatutoryFlag::FiaTpoProtected);

            let node_a = AnalogMillNode {
                id: "Analog-Mill-01".into(),
                kind: ProductClass::Sawlog,
                haul_cell: sample_cell(),
                facility_group: "Analog-Mill-01".into(),
                receipts: ExactQty::new(500_000, 0, MeasUnit(21)),
                receipt_year: 2025,
                receipt_class: EvidenceClass::Derived,
                capacity: Some(ExactQty::new(750_000, 0, MeasUnit(21))),
                capacity_class: EvidenceClass::Measured,
                opened_at: None,
                residue_outlets: vec!["Analog-Mill-02".into()],
            };
            let node_b = AnalogMillNode {
                id: "Analog-Mill-02".into(),
                kind: ProductClass::Pulpwood,
                haul_cell: sample_cell(),
                facility_group: "Analog-Mill-02".into(),
                receipts: ExactQty::new(600_000, 0, MeasUnit(21)),
                receipt_year: 2025,
                receipt_class: EvidenceClass::Assumed,
                capacity: None,
                capacity_class: EvidenceClass::Assumed,
                opened_at: None,
                residue_outlets: Vec::new(),
            };
            let fringe = AnalogFringe {
                kind: ProductClass::Sawlog,
                haul_cell: sample_cell(),
                remainder: ExactQty::new(150_000, 0, MeasUnit(21)),
                facilities: 3,
                cap: ExactQty::new(100_000, 0, MeasUnit(21)),
            };
            let ev1 = AnalogMillEvent {
                node: "Analog-Mill-01".into(),
                kind: MillEventKind::Curtail,
                at: ForestTime::from_micros(1_767_225_600_000_000),
                document: CivilDate::new(2025, 12, 15).unwrap(),
                available: ForestTime::from_micros(1_765_843_200_000_000),
                revision: MillEventRevision::Announced,
                supersedes: None,
                shifts: Some(1),
                end: Some(ForestTime::from_micros(1_769_904_000_000_000)),
                evidence: Digest32([0x11; 32]),
            };
            let ev2 = AnalogMillEvent {
                node: "Analog-Mill-01".into(),
                kind: MillEventKind::Resume,
                at: ForestTime::from_micros(1_769_904_000_000_000),
                document: CivilDate::new(2026, 1, 20).unwrap(),
                available: ForestTime::from_micros(1_768_953_600_000_000),
                revision: MillEventRevision::Revised,
                supersedes: Some(Digest32([0x11; 32])),
                shifts: None,
                end: None,
                evidence: Digest32([0x22; 32]),
            };

            let univ = AnalogMillUniverse {
                version: 1,
                id: "millu-tx-la-2026".into(),
                wedge: "Analog-SabinePine-01".into(),
                as_of: ForestTime::from_micros(1_772_323_200_000_000),
                nodes: vec![node_a, node_b],
                fringe: vec![fringe],
                out_of_radius: vec![(
                    ProductClass::Sawlog,
                    ExactQty::new(40_000, 0, MeasUnit(21)),
                )],
                events: vec![ev1, ev2],
                sources: LicenceSet::empty(),
                label,
            };
            univ.validate().unwrap();

            let bytes = encode(&univ).unwrap();
            let back: AnalogMillUniverse = decode(&bytes).unwrap();
            assert_eq!(back, univ);
            assert_eq!(encode(&back).unwrap(), bytes);

            // Non-canonical JSON (extra whitespace / reordered keys) refuses 218.
            let mut spaced = bytes.clone();
            spaced.push(b' ');
            assert_eq!(
                decode::<AnalogMillUniverse>(&spaced).unwrap_err().code(),
                REF_218
            );
            let reordered = br#"{"wedge":"x","version":1}"#;
            assert_eq!(
                decode::<AnalogMillUniverse>(reordered).unwrap_err().code(),
                REF_218
            );

            // Unsorted nodes and unsorted events refuse 218 on validate.
            let mut bad_nodes = univ.clone();
            bad_nodes.nodes.reverse();
            assert_eq!(bad_nodes.validate().unwrap_err().code(), REF_218);

            let mut bad_events = univ;
            bad_events.events.reverse();
            assert_eq!(bad_events.validate().unwrap_err().code(), REF_218);
        }

        #[test]
        fn millu_capacity_none_is_null() {
            let node = AnalogMillNode {
                id: "Analog-Mill-01".into(),
                kind: ProductClass::Sawlog,
                haul_cell: sample_cell(),
                facility_group: "Analog-Mill-01".into(),
                receipts: ExactQty::new(100_000, 0, MeasUnit(21)),
                receipt_year: 2025,
                receipt_class: EvidenceClass::Assumed,
                capacity: None,
                capacity_class: EvidenceClass::Assumed,
                opened_at: None,
                residue_outlets: Vec::new(),
            };
            let bytes = encode(&node).unwrap();
            let text = std::str::from_utf8(&bytes).unwrap();
            assert!(text.contains(r#""capacity":null"#), "got: {text}");
            let back: AnalogMillNode = decode(&bytes).unwrap();
            assert_eq!(back.capacity, None);
            assert_eq!(back.receipts.mantissa, 100_000);
        }

        #[test]
        fn jurisdiction_hex() {
            // B3D-WP-03-45: lowercase hex of the two uppercase ASCII postal bytes.
            let tx = MillJurisdiction::Us(*b"TX");
            let tx_bytes = canonical::to_bytes(&tx).unwrap();
            assert_eq!(std::str::from_utf8(&tx_bytes).unwrap(), r#"{"Us":"5458"}"#);
            assert_eq!(decode::<MillJurisdiction>(&tx_bytes).unwrap(), tx);

            let bc = MillJurisdiction::Canada(*b"BC");
            let bc_bytes = canonical::to_bytes(&bc).unwrap();
            assert_eq!(
                std::str::from_utf8(&bc_bytes).unwrap(),
                r#"{"Canada":"4243"}"#
            );
            assert_eq!(decode::<MillJurisdiction>(&bc_bytes).unwrap(), bc);

            // Reject array, uppercase hex, raw ASCII postal string, and lowercase decoded letters with 218.
            for bad in [
                br#"{"Us":[84,88]}"#.as_slice(),
                br#"{"Us":"545A"}"#.as_slice(),
                br#"{"Us":"TX"}"#.as_slice(),
                br#"{"Us":"7478"}"#.as_slice(),
                br#"{"Us":"54"}"#.as_slice(),
                br#"{"Us":"545859"}"#.as_slice(),
            ] {
                assert_eq!(
                    decode::<MillJurisdiction>(bad).unwrap_err().code(),
                    REF_218,
                    "expected 218 for {}",
                    String::from_utf8_lossy(bad)
                );
            }
        }

        #[test]
        fn fia_slot_p8_golden() {
            use crate::data_contract::FiaSlot;
            let golden = include_bytes!("../tests/golden/fia_due/fia_slot.json");
            let slot = FiaSlot::from_p8(golden).expect("golden FiaSlot must decode");
            assert_eq!(slot.statecd, 13);
            assert_eq!(slot.prev_invyr, 2020);
            assert_eq!(slot.prev_cycle, 10);
            assert_eq!(slot.prev_subcycle, 1);
            assert_eq!(
                slot.slot.to_hex(),
                "f6f206420691fca5a958719e104de0585cde2ae94b8cdf0a7b680c307b50aaac"
            );
            assert_eq!(slot.p8_bytes(), golden);
            // Verify exact key order: prev_cycle, prev_invyr, prev_subcycle, slot, statecd.
            let text = std::str::from_utf8(golden).unwrap();
            let i_pc = text.find("\"prev_cycle\"").unwrap();
            let i_pi = text.find("\"prev_invyr\"").unwrap();
            let i_ps = text.find("\"prev_subcycle\"").unwrap();
            let i_sl = text.find("\"slot\"").unwrap();
            let i_st = text.find("\"statecd\"").unwrap();
            assert!(i_pc < i_pi && i_pi < i_ps && i_ps < i_sl && i_sl < i_st);

            // Non-canonical bytes (whitespace, wrong key order, uppercase hex) refuse 218 / exit 8.
            let ws = format!(" {}", text);
            let bad_order = r#"{"statecd":13,"prev_cycle":10,"prev_invyr":2020,"prev_subcycle":1,"slot":"f6f206420691fca5a958719e104de0585cde2ae94b8cdf0a7b680c307b50aaac"}"#;
            let upper = text.replace(
                "f6f206420691fca5a958719e104de0585cde2ae94b8cdf0a7b680c307b50aaac",
                "F6F206420691FCA5A958719E104DE0585CDE2AE94B8CDF0A7B680C307B50AAAC",
            );
            for bad in [ws.as_bytes(), bad_order.as_bytes(), upper.as_bytes()] {
                let err = FiaSlot::from_p8(bad).unwrap_err();
                assert_eq!(err.code(), REF_218);
                assert_eq!(err.exit().0, 8);
            }
        }

        #[test]
        fn fia_rotation_pin_p8_golden() {
            use crate::data_contract::FiaRotationPin;
            let golden = include_bytes!("../tests/golden/fia_due/fia_rotation_pin.json");
            let pin = FiaRotationPin::from_p8(golden).expect("golden FiaRotationPin must decode");
            assert_eq!(pin.statecd, 13);
            assert_eq!(pin.target_y, 2025);
            assert_eq!(pin.prev, (2020, 10, 1));
            assert_eq!(pin.target, (11, 1));
            assert_eq!(pin.field_day_lo.as_micros(), 1_735_689_600_000_000);
            assert_eq!(pin.frame, crate::ids::SnapshotId(Digest32([0x22; 32])));
            assert_eq!(pin.evidence.len(), 1);
            assert_eq!(pin.p8_bytes(), golden);

            // Non-canonical whitespace or missing field refuses 218 / exit 8.
            let ws = format!("{} ", std::str::from_utf8(golden).unwrap());
            let err = FiaRotationPin::from_p8(ws.as_bytes()).unwrap_err();
            assert_eq!(err.code(), REF_218);
            assert_eq!(err.exit().0, 8);
            let err2 = FiaRotationPin::from_p8(b"{\"statecd\":13}").unwrap_err();
            assert_eq!(err2.code(), REF_218);
            assert_eq!(err2.exit().0, 8);
        }

        #[test]
        fn fia_slot_outcome_p8_golden() {
            use crate::data_contract::FiaSlotOutcome;
            let golden = include_bytes!("../tests/golden/fia_due/fia_slot_outcome.json");
            let out = FiaSlotOutcome::from_p8(golden).expect("golden FiaSlotOutcome must decode");
            assert_eq!(
                out.slot.to_hex(),
                "f6f206420691fca5a958719e104de0585cde2ae94b8cdf0a7b680c307b50aaac"
            );
            assert_eq!(out.status, Some(1));
            assert_eq!(out.measured.map(|t| t.as_micros()), Some(1_749_945_600_000_000));
            assert!(!out.ambiguous);
            assert!(!out.duplicate);
            assert_eq!(out.p8_bytes(), golden);

            // Non-canonical whitespace or reordered keys refuse 218 / exit 8.
            let ws = format!(" {}", std::str::from_utf8(golden).unwrap());
            let reordered = r#"{"status":1,"ambiguous":false,"duplicate":false,"measured":1749945600000000,"slot":"f6f206420691fca5a958719e104de0585cde2ae94b8cdf0a7b680c307b50aaac"}"#;
            for bad in [ws.as_bytes(), reordered.as_bytes()] {
                let err = FiaSlotOutcome::from_p8(bad).unwrap_err();
                assert_eq!(err.code(), REF_218);
                assert_eq!(err.exit().0, 8);
            }
        }
    }
}
