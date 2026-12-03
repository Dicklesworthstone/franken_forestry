//! Canonical binary codecs for `FMT-CLAIM-2` and `FMT-CLAIM-1` (§7.4, §12.4,
//! ADR-CLAIM-08, ADR-LEDGER-03, BD-044; B3D-WP-01a-46, -47, -70).
//!
//! Layout rules (frozen once goldens land):
//! - 8-byte format header: `b"FFCLM\0\x02\x00"` (FMT-CLAIM-2) or
//!   `b"FFCLM\0\x01\x00"` (FMT-CLAIM-1), followed by all non-`id` DTO fields in
//!   exact §7.4 declaration order.
//! - `ClaimId` is BLAKE3 derive-key `"FMT-CLAIM-2"` (v1: `"FMT-CLAIM-1"`) over
//!   those exact encoded bytes (with `id` excluded).
//! - Integers are fixed-width little-endian (`i128` 16-byte LE two's
//!   complement); `bool` is `u8` 0/1; `Vec`, `String` and byte slices carry a
//!   `u32le` count checked against remaining bytes before allocation; enum and
//!   `Option` tags are `u8` in declaration order (`Option`: 0 = None, 1 = Some).
//! - `f64` uses IEEE-754 binary64 LE bits; NaN and ±inf refuse 218; `-0.0` is
//!   written as `+0.0` and decoding the `-0.0` bit pattern refuses 218.
//! - `ExactQty` is `i128` LE mantissa + `u8` scale + `u32le` `MeasUnit`.
//! - `enclosure_certified` is `u8` 0/1 immediately after `evidence` in
//!   FMT-CLAIM-2, and absent in FMT-CLAIM-1 / `LegacyClaimV1`.
//! - FMT-CLAIM-1 carries an untyped `DescriptiveInterval` (`lo`, `hi` in claim
//!   unit) with no kind, level, target or scope and no conversion to
//!   `ClaimInterval`.

use super::calibration::{CalibrationFlag, NotCalibReason};
use super::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope, compare_decimal,
};
use super::provenance::{
    EDGE_BYTES, INLINE_EDGE_LIMIT, ProvenanceEdge, ProvenanceNode, cas_edges_root as prov_cas_root,
};
use super::representation::{ClaimShapeError, CodeClass, CodeClassTable, Representation};
use super::state::{AbsenceClass, KnowledgeState};
use super::support::{
    Additivity, CoarseSupport, ExtBy, FuzzedPoint, GridSpec, SpatialSupport, Support,
    TemporalSupport, WeightKind,
};
use super::{Claim, EpistemicStatus, EvidenceClass};
use crate::measurand::MeasurandFamily;
use crate::uu::UuTerm;
use fforest_core::authz::{
    AllowedUse, BanReason, BasketSide, IsolationBoundary, Label, LabelTier, LicenceSet,
    LicenceTier, LicenceTierKey, NoticeEntry, OcapEntry, PossessionMode, SourceObligation,
    StatutoryFlag, SubjectScope,
};
use fforest_core::canonical;
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, AoaId, BaselineId, BasketId, BranchRef, CalibRecordId, CellId,
    ClaimId, ClassCommitment, ClusterId, CodeClassId, CodeId, Digest32, DocRef, DrawId, EvalId,
    FamilyDigest, Fips, ForecastId, ForecastRef, FundId, GridId, HostId, HumanActId, InstitutionId,
    JustificationId, LandbaseId, LedgerCell, MethodEditionId, MixRuleId, ModelId, NationId, NdaId,
    OwnershipId, ParcelId, PersonId, Principal, ProjectionPolicyId, RealizationSpaceId, RefClassId,
    RegionId, RoleId, SemVer, SeriesId, SessionId, Sha256, SmzId, SourceId, StandId, SubjectRef,
    TenantId, TileId, TractId, TruthCommitment, UnitId, Url, VintageSplitId, WallId, WorldId,
    WorldKind, valid_key, valid_slug,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::{
    ForestTime, PeriodId, PeriodKind, RecordRef, TemporalStamp, TimeBounds, TimeEvidence,
    TimeInterval, TimeSource, VintageRef,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, DistSpec, ExactQty, FlipBound, FlipMargin, Interval,
    MeasUnit, MeasurandId, MerchSpecId, QtySpec, QuantityKind, Ratio, RuleEditionId, ValidityBox,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// 8-byte header for FMT-CLAIM-2 canonical binary bodies.
pub const MAGIC_V2: [u8; 8] = *b"FFCLM\0\x02\x00";
/// 8-byte header for FMT-CLAIM-1 legacy binary bodies.
pub const MAGIC_V1: [u8; 8] = *b"FFCLM\0\x01\x00";

const NEGATIVE_ZERO_BITS: u64 = 0x8000_0000_0000_0000;

fn refusal_218(locator: &'static str) -> Refusal {
    Refusal::at(REF_218, locator).expect("fixed canonical-data refusal")
}

// ------------------------------------------------------------------------------------------------
// Legacy FMT-CLAIM-1 read-only types (ADR-CLAIM-08, ADR-LEDGER-03)
// ------------------------------------------------------------------------------------------------

/// Untyped legacy interval from FMT-CLAIM-1.
///
/// Kept strictly descriptive; there is deliberately no conversion to a typed
/// [`ClaimInterval`] (ADR-CLAIM-08):
///
/// ```compile_fail
/// use fforest_claim::claim::ClaimInterval;
/// use fforest_claim::claim::codec::DescriptiveInterval;
/// fn qualify(legacy: DescriptiveInterval) -> ClaimInterval {
///     legacy.into()
/// }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DescriptiveInterval {
    lo: ExactQty,
    hi: ExactQty,
}

impl DescriptiveInterval {
    pub fn new(lo: ExactQty, hi: ExactQty, unit: MeasUnit) -> Result<Self, ClaimShapeError> {
        if lo.unit != unit {
            return Err(ClaimShapeError::WrongUnit {
                expected: unit,
                actual: lo.unit,
            });
        }
        if hi.unit != unit {
            return Err(ClaimShapeError::WrongUnit {
                expected: unit,
                actual: hi.unit,
            });
        }
        if compare_decimal(lo, hi) == Ordering::Greater {
            return Err(super::interval::IntervalError::Inverted.into());
        }
        Ok(Self { lo, hi })
    }

    pub const fn lo(&self) -> ExactQty {
        self.lo
    }

    pub const fn hi(&self) -> ExactQty {
        self.hi
    }

    pub const fn unit(&self) -> MeasUnit {
        self.lo.unit
    }
}

/// Representation union for read-only FMT-CLAIM-1 records. Variant 3 holds a
/// [`DescriptiveInterval`] rather than a typed [`ClaimInterval`].
#[derive(Clone, Debug, PartialEq)]
pub enum LegacyRepresentationV1 {
    Closed(DistSpec),
    Ensemble {
        space: RealizationSpaceId,
        artifact: Digest32,
    },
    Quantiles(Vec<(f64, f64)>),
    Interval(DescriptiveInterval),
    Category(CodeClass),
    Projected {
        value: ExactQty,
        policy: ProjectionPolicyId,
    },
    Refused(Refusal),
}

/// Read-only decoded FMT-CLAIM-1 claim (no `enclosure_certified` field, untyped
/// intervals stay descriptive, v1 id and bytes preserved verbatim).
#[derive(Clone, Debug, PartialEq)]
pub struct LegacyClaimV1 {
    id: ClaimId,
    world: WorldKind,
    subject: SubjectRef,
    measurand: MeasurandId,
    family: MeasurandFamily,
    qty: QtySpec,
    support: Support,
    additivity: Additivity,
    repr: LegacyRepresentationV1,
    epistemic: EpistemicStatus,
    evidence: EvidenceClass,
    absence: Option<AbsenceClass>,
    uu: Option<UuTerm>,
    validity: ValidityBox,
    provenance: ProvenanceNode,
    confidentiality: Label,
    origin: Principal,
    forecast: Option<ForecastRef>,
    time: TemporalStamp,
    determinism: DeterminismClass,
    supersedes: Option<ClaimId>,
    raw_bytes: Vec<u8>,
}

impl LegacyClaimV1 {
    pub const fn id(&self) -> ClaimId {
        self.id
    }
    pub fn world(&self) -> &WorldKind {
        &self.world
    }
    pub const fn subject(&self) -> SubjectRef {
        self.subject
    }
    pub fn measurand(&self) -> &MeasurandId {
        &self.measurand
    }
    pub fn family(&self) -> &MeasurandFamily {
        &self.family
    }
    pub fn qty(&self) -> &QtySpec {
        &self.qty
    }
    pub fn support(&self) -> &Support {
        &self.support
    }
    pub fn additivity(&self) -> &Additivity {
        &self.additivity
    }
    pub fn repr(&self) -> &LegacyRepresentationV1 {
        &self.repr
    }
    pub const fn epistemic(&self) -> EpistemicStatus {
        self.epistemic
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub const fn absence(&self) -> Option<AbsenceClass> {
        self.absence
    }
    pub fn uu(&self) -> Option<&UuTerm> {
        self.uu.as_ref()
    }
    pub fn validity(&self) -> &ValidityBox {
        &self.validity
    }
    pub fn provenance(&self) -> &ProvenanceNode {
        &self.provenance
    }
    pub fn confidentiality(&self) -> &Label {
        &self.confidentiality
    }
    pub fn origin(&self) -> &Principal {
        &self.origin
    }
    pub const fn forecast(&self) -> Option<ForecastRef> {
        self.forecast
    }
    pub fn time(&self) -> &TemporalStamp {
        &self.time
    }
    pub const fn determinism(&self) -> DeterminismClass {
        self.determinism
    }
    pub const fn supersedes(&self) -> Option<ClaimId> {
        self.supersedes
    }
}

/// Output of [`decode`] / [`decode_with_table`]: live readers accept N (v2) and
/// N−1 (v1) without silently converting legacy claims into v2.
#[derive(Clone, Debug, PartialEq)]
pub enum DecodedClaim {
    V2(Claim),
    V1(LegacyClaimV1),
}

impl DecodedClaim {
    pub fn id(&self) -> ClaimId {
        match self {
            Self::V2(c) => c.id,
            Self::V1(c) => c.id,
        }
    }
}

// ------------------------------------------------------------------------------------------------
// Public codec entrypoints
// ------------------------------------------------------------------------------------------------

/// Derive a FMT-CLAIM-2 `ClaimId` over canonical body bytes (with `id` excluded).
pub fn claim_id_v2(body_without_id: &[u8]) -> ClaimId {
    ClaimId(Digest32::derive("FMT-CLAIM-2", body_without_id))
}

/// Derive a FMT-CLAIM-1 `ClaimId` over canonical v1 body bytes (with `id` excluded).
pub fn claim_id_v1(body_without_id: &[u8]) -> ClaimId {
    ClaimId(Digest32::derive("FMT-CLAIM-1", body_without_id))
}

/// FMT-CAS-1 root over the concatenation of sorted unique 33-byte provenance
/// edge records (B3D-WP-01a-47, B3D-LEAD-21b).
pub fn cas_edges_root(sorted_edges: &[ProvenanceEdge]) -> Result<Digest32, Refusal> {
    prov_cas_root(sorted_edges).map_err(|e| e.to_refusal())
}

/// Encode a `Claim` to canonical FMT-CLAIM-2 bytes, re-validating every field
/// and re-deriving `ClaimId` so any locally mutated claim refuses 218.
pub fn encode_v2(c: &Claim) -> Result<Vec<u8>, Refusal> {
    let bytes = encode_v2_body(c)?;
    let derived = claim_id_v2(&bytes);
    if derived != c.id {
        return Err(refusal_218("claim.codec.id_mismatch"));
    }
    Ok(bytes)
}

/// Re-emit the exact canonical FMT-CLAIM-1 bytes of a decoded legacy claim.
pub fn encode_v1(c: &LegacyClaimV1) -> Vec<u8> {
    c.raw_bytes.clone()
}

/// Decode FMT-CLAIM-2 or FMT-CLAIM-1 bytes with an empty [`CodeClassTable`].
/// Claims carrying `Representation::Category` require [`decode_with_table`].
pub fn decode(bytes: &[u8]) -> Result<DecodedClaim, Refusal> {
    decode_with_table(bytes, &CodeClassTable::default())
}

/// Decode FMT-CLAIM-2 or FMT-CLAIM-1 bytes, validating any `Category` code
/// against the caller-supplied [`CodeClassTable`].
pub fn decode_with_table(
    bytes: &[u8],
    table: &CodeClassTable,
) -> Result<DecodedClaim, Refusal> {
    let mut r = Reader::new(bytes);
    let magic = r.read_fixed::<8>()?;
    if magic == MAGIC_V2 {
        let claim = decode_v2_fields(&mut r, bytes, table)?;
        r.finish()?;
        Ok(DecodedClaim::V2(claim))
    } else if magic == MAGIC_V1 {
        let legacy = decode_v1_fields(&mut r, bytes, table)?;
        r.finish()?;
        Ok(DecodedClaim::V1(legacy))
    } else {
        Err(refusal_218("claim.codec.magic"))
    }
}

/// Decode FMT-CLAIM-2 or FMT-CLAIM-1 bytes and verify the recomputed `ClaimId`
/// matches `expected`, refusing 218 on any mismatch.
pub fn decode_verified(
    expected: ClaimId,
    bytes: &[u8],
    table: &CodeClassTable,
) -> Result<DecodedClaim, Refusal> {
    let decoded = decode_with_table(bytes, table)?;
    if decoded.id() != expected {
        return Err(refusal_218("claim.codec.expected_id_mismatch"));
    }
    Ok(decoded)
}

// ------------------------------------------------------------------------------------------------
// Standalone sub-DTO binary codecs (for goldens and callers)
// ------------------------------------------------------------------------------------------------

pub fn encode_qty_spec(spec: &QtySpec) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    write_qty_spec(&mut out, spec)?;
    Ok(out)
}

pub fn decode_qty_spec(bytes: &[u8]) -> Result<QtySpec, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_qty_spec(&mut r)?;
    r.finish()?;
    Ok(v)
}

pub fn encode_validity_box(v: &ValidityBox) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    write_validity_box(&mut out, v)?;
    Ok(out)
}

pub fn decode_validity_box(bytes: &[u8]) -> Result<ValidityBox, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_validity_box(&mut r)?;
    r.finish()?;
    Ok(v)
}

pub fn encode_principal(v: &Principal) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    write_principal(&mut out, v)?;
    Ok(out)
}

pub fn decode_principal(bytes: &[u8]) -> Result<Principal, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_principal(&mut r)?;
    r.finish()?;
    Ok(v)
}

pub fn encode_dist_spec(v: &DistSpec) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    write_dist_spec(&mut out, v)?;
    Ok(out)
}

pub fn decode_dist_spec(bytes: &[u8]) -> Result<DistSpec, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_dist_spec(&mut r)?;
    r.finish()?;
    Ok(v)
}

pub fn encode_world_kind(v: &WorldKind) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    write_world_kind(&mut out, v)?;
    Ok(out)
}

pub fn decode_world_kind(bytes: &[u8]) -> Result<WorldKind, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_world_kind(&mut r)?;
    r.finish()?;
    Ok(v)
}

pub fn encode_provenance_node(v: &ProvenanceNode) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    write_provenance_node(&mut out, v)?;
    Ok(out)
}

pub fn decode_provenance_node(bytes: &[u8]) -> Result<ProvenanceNode, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_provenance_node(&mut r)?;
    r.finish()?;
    Ok(v)
}

pub fn encode_claim_interval(v: &ClaimInterval) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    write_claim_interval(&mut out, v)?;
    Ok(out)
}

pub fn decode_claim_interval(bytes: &[u8], unit: MeasUnit) -> Result<ClaimInterval, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_claim_interval(&mut r, unit)?;
    r.finish()?;
    Ok(v)
}

pub fn encode_measurand_family(v: &MeasurandFamily) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    write_measurand_family(&mut out, v)?;
    Ok(out)
}

pub fn decode_measurand_family(bytes: &[u8]) -> Result<MeasurandFamily, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_measurand_family(&mut r)?;
    r.finish()?;
    Ok(v)
}

pub fn encode_absence_class(v: AbsenceClass) -> [u8; 1] {
    [absence_class_tag(v)]
}

pub fn decode_absence_class(bytes: &[u8]) -> Result<AbsenceClass, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_absence_class(&mut r)?;
    r.finish()?;
    Ok(v)
}

pub fn encode_knowledge_state(v: KnowledgeState) -> [u8; 1] {
    [match v {
        KnowledgeState::Known => 0,
        KnowledgeState::Estimated => 1,
        KnowledgeState::Unknown => 2,
        KnowledgeState::Conflicted => 3,
        KnowledgeState::Stale => 4,
        KnowledgeState::NotObservable => 5,
        KnowledgeState::Redacted => 6,
        KnowledgeState::Indeterminate => 7,
        KnowledgeState::NotApplicable => 8,
    }]
}

pub fn decode_knowledge_state(bytes: &[u8]) -> Result<KnowledgeState, Refusal> {
    let mut r = Reader::new(bytes);
    let v = match r.read_u8()? {
        0 => KnowledgeState::Known,
        1 => KnowledgeState::Estimated,
        2 => KnowledgeState::Unknown,
        3 => KnowledgeState::Conflicted,
        4 => KnowledgeState::Stale,
        5 => KnowledgeState::NotObservable,
        6 => KnowledgeState::Redacted,
        7 => KnowledgeState::Indeterminate,
        8 => KnowledgeState::NotApplicable,
        _ => return Err(refusal_218("claim.codec.knowledge_state")),
    };
    r.finish()?;
    Ok(v)
}

pub fn encode_not_calib_reason(v: NotCalibReason) -> [u8; 1] {
    [match v {
        NotCalibReason::HorizonBeyondRecord => 0,
        NotCalibReason::NeverObserved => 1,
        NotCalibReason::UniqueEvent => 2,
    }]
}

pub fn decode_not_calib_reason(bytes: &[u8]) -> Result<NotCalibReason, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_not_calib_reason(&mut r)?;
    r.finish()?;
    Ok(v)
}

pub fn encode_calibration_flag(v: &CalibrationFlag) -> Vec<u8> {
    let mut out = Vec::new();
    match v {
        CalibrationFlag::ProspectivelyEvaluated(id) => {
            out.push(0);
            out.extend_from_slice(&id.0.0);
        }
        CalibrationFlag::NoDetectedDrift(id) => {
            out.push(1);
            out.extend_from_slice(&id.0.0);
        }
        CalibrationFlag::WithinTolerance(id) => {
            out.push(2);
            out.extend_from_slice(&id.0.0);
        }
        CalibrationFlag::SkillDemonstrated { record, baseline } => {
            out.push(3);
            out.extend_from_slice(&record.0.0);
            out.extend_from_slice(&baseline.0.0);
        }
        CalibrationFlag::Uncalibrated => out.push(4),
        CalibrationFlag::DriftAlarm(id) => {
            out.push(5);
            out.extend_from_slice(&id.0.0);
        }
        CalibrationFlag::HindcastOnly { split } => {
            out.push(6);
            out.extend_from_slice(&split.0.0);
        }
        CalibrationFlag::NotCalibratable { reason } => {
            out.push(7);
            out.extend_from_slice(&encode_not_calib_reason(*reason));
        }
    }
    out
}

pub fn decode_calibration_flag(bytes: &[u8]) -> Result<CalibrationFlag, Refusal> {
    let mut r = Reader::new(bytes);
    let v = match r.read_u8()? {
        0 => CalibrationFlag::ProspectivelyEvaluated(CalibRecordId(r.read_digest()?)),
        1 => CalibrationFlag::NoDetectedDrift(CalibRecordId(r.read_digest()?)),
        2 => CalibrationFlag::WithinTolerance(CalibRecordId(r.read_digest()?)),
        3 => CalibrationFlag::SkillDemonstrated {
            record: CalibRecordId(r.read_digest()?),
            baseline: ForecastId(r.read_digest()?),
        },
        4 => CalibrationFlag::Uncalibrated,
        5 => CalibrationFlag::DriftAlarm(CalibRecordId(r.read_digest()?)),
        6 => CalibrationFlag::HindcastOnly {
            split: VintageSplitId(r.read_digest()?),
        },
        7 => CalibrationFlag::NotCalibratable {
            reason: read_not_calib_reason(&mut r)?,
        },
        _ => return Err(refusal_218("claim.codec.calibration_flag")),
    };
    r.finish()?;
    Ok(v)
}

pub fn encode_uu_term(v: &UuTerm) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    write_uu_term(&mut out, v)?;
    Ok(out)
}

pub fn decode_uu_term(bytes: &[u8]) -> Result<UuTerm, Refusal> {
    let mut r = Reader::new(bytes);
    let v = read_uu_term(&mut r)?;
    r.finish()?;
    Ok(v)
}

// ------------------------------------------------------------------------------------------------
// Internal Claim v2 / v1 encoding & decoding
// ------------------------------------------------------------------------------------------------

pub(crate) fn encode_v2_body(c: &Claim) -> Result<Vec<u8>, Refusal> {
    c.repr.check_unit(c.qty.unit).map_err(|e| e.data_refusal())?;
    let mut out = Vec::with_capacity(512);
    out.extend_from_slice(&MAGIC_V2);
    write_world_kind(&mut out, &c.world)?;
    write_digest(&mut out, c.subject.0);
    write_measurand_id(&mut out, &c.measurand)?;
    write_measurand_family(&mut out, &c.family)?;
    write_qty_spec(&mut out, &c.qty)?;
    write_support(&mut out, &c.support)?;
    write_additivity(&mut out, &c.additivity)?;
    write_representation_v2(&mut out, &c.repr)?;
    write_epistemic(&mut out, c.epistemic);
    write_evidence_class(&mut out, c.evidence());
    write_bool(&mut out, c.enclosure_certified());
    write_option(&mut out, c.absence.as_ref(), |o, a| {
        o.push(absence_class_tag(*a));
        Ok(())
    })?;
    write_option(&mut out, c.uu.as_ref(), write_uu_term)?;
    write_validity_box(&mut out, &c.validity)?;
    write_provenance_node(&mut out, &c.provenance)?;
    write_label(&mut out, &c.confidentiality)?;
    write_principal(&mut out, &c.origin)?;
    write_option(&mut out, c.forecast.as_ref(), |o, f| {
        write_digest(o, f.0);
        Ok(())
    })?;
    write_temporal_stamp(&mut out, &c.time)?;
    write_determinism(&mut out, c.determinism);
    write_option(&mut out, c.supersedes.as_ref(), |o, s| {
        write_digest(o, s.0);
        Ok(())
    })?;
    Ok(out)
}

#[cfg(test)]
pub(crate) fn build_v1_bytes_from_claim(
    c: &Claim,
    repr: &LegacyRepresentationV1,
) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::with_capacity(512);
    out.extend_from_slice(&MAGIC_V1);
    write_world_kind(&mut out, &c.world)?;
    write_digest(&mut out, c.subject.0);
    write_measurand_id(&mut out, &c.measurand)?;
    write_measurand_family(&mut out, &c.family)?;
    write_qty_spec(&mut out, &c.qty)?;
    write_support(&mut out, &c.support)?;
    write_additivity(&mut out, &c.additivity)?;
    write_representation_v1(&mut out, repr)?;
    write_epistemic(&mut out, c.epistemic);
    write_evidence_class(&mut out, c.evidence());
    // FMT-CLAIM-1 omits `enclosure_certified` (B3D-WP-01a-70).
    write_option(&mut out, c.absence.as_ref(), |o, a| {
        o.push(absence_class_tag(*a));
        Ok(())
    })?;
    write_option(&mut out, c.uu.as_ref(), write_uu_term)?;
    write_validity_box(&mut out, &c.validity)?;
    write_provenance_node(&mut out, &c.provenance)?;
    write_label(&mut out, &c.confidentiality)?;
    write_principal(&mut out, &c.origin)?;
    write_option(&mut out, c.forecast.as_ref(), |o, f| {
        write_digest(o, f.0);
        Ok(())
    })?;
    write_temporal_stamp(&mut out, &c.time)?;
    write_determinism(&mut out, c.determinism);
    write_option(&mut out, c.supersedes.as_ref(), |o, s| {
        write_digest(o, s.0);
        Ok(())
    })?;
    Ok(out)
}

fn decode_v2_fields(
    r: &mut Reader<'_>,
    full_bytes: &[u8],
    table: &CodeClassTable,
) -> Result<Claim, Refusal> {
    let world = read_world_kind(r)?;
    let subject = SubjectRef(r.read_digest()?);
    let measurand = read_measurand_id(r)?;
    let family = read_measurand_family(r)?;
    let qty = read_qty_spec(r)?;
    let support = read_support(r)?;
    let additivity = read_additivity(r)?;
    let repr = read_representation_v2(r, qty.unit, table)?;
    let epistemic = read_epistemic(r)?;
    let evidence = read_evidence_class(r)?;
    let enclosure_certified = r.read_bool()?;
    let absence = read_option(r, read_absence_class)?;
    let uu = read_option(r, read_uu_term)?;
    let validity = read_validity_box(r)?;
    let provenance = read_provenance_node(r)?;
    let confidentiality = read_label(r)?;
    let origin = read_principal(r)?;
    let forecast = read_option(r, |rd| Ok(ForecastRef(rd.read_digest()?)))?;
    let time = read_temporal_stamp(r)?;
    let determinism = read_determinism(r)?;
    let supersedes = read_option(r, |rd| Ok(ClaimId(rd.read_digest()?)))?;

    repr.check_unit(qty.unit).map_err(|e| e.data_refusal())?;
    let id = claim_id_v2(full_bytes);
    Ok(Claim::from_decoded(
        id,
        world,
        subject,
        measurand,
        family,
        qty,
        support,
        additivity,
        repr,
        epistemic,
        evidence,
        enclosure_certified,
        absence,
        uu,
        validity,
        provenance,
        confidentiality,
        origin,
        forecast,
        time,
        determinism,
        supersedes,
    ))
}

fn decode_v1_fields(
    r: &mut Reader<'_>,
    full_bytes: &[u8],
    table: &CodeClassTable,
) -> Result<LegacyClaimV1, Refusal> {
    let world = read_world_kind(r)?;
    let subject = SubjectRef(r.read_digest()?);
    let measurand = read_measurand_id(r)?;
    let family = read_measurand_family(r)?;
    let qty = read_qty_spec(r)?;
    let support = read_support(r)?;
    let additivity = read_additivity(r)?;
    let repr = read_representation_v1(r, qty.unit, table)?;
    let epistemic = read_epistemic(r)?;
    let evidence = read_evidence_class(r)?;
    // FMT-CLAIM-1 has no `enclosure_certified` byte.
    let absence = read_option(r, read_absence_class)?;
    let uu = read_option(r, read_uu_term)?;
    let validity = read_validity_box(r)?;
    let provenance = read_provenance_node(r)?;
    let confidentiality = read_label(r)?;
    let origin = read_principal(r)?;
    let forecast = read_option(r, |rd| Ok(ForecastRef(rd.read_digest()?)))?;
    let time = read_temporal_stamp(r)?;
    let determinism = read_determinism(r)?;
    let supersedes = read_option(r, |rd| Ok(ClaimId(rd.read_digest()?)))?;

    let id = claim_id_v1(full_bytes);
    let legacy = LegacyClaimV1 {
        id,
        world,
        subject,
        measurand,
        family,
        qty,
        support,
        additivity,
        repr,
        epistemic,
        evidence,
        absence,
        uu,
        validity,
        provenance,
        confidentiality,
        origin,
        forecast,
        time,
        determinism,
        supersedes,
        raw_bytes: full_bytes.to_vec(),
    };
    Ok(legacy)
}

// ------------------------------------------------------------------------------------------------
// Bounded zero-panic binary Reader & primitive encoders
// ------------------------------------------------------------------------------------------------

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    fn finish(&self) -> Result<(), Refusal> {
        if self.pos == self.bytes.len() {
            Ok(())
        } else {
            Err(refusal_218("claim.codec.trailing_bytes"))
        }
    }

    fn read_slice(&mut self, len: usize) -> Result<&'a [u8], Refusal> {
        if len > self.remaining() {
            return Err(refusal_218("claim.codec.truncated"));
        }
        let start = self.pos;
        self.pos += len;
        Ok(&self.bytes[start..self.pos])
    }

    fn read_fixed<const N: usize>(&mut self) -> Result<[u8; N], Refusal> {
        let s = self.read_slice(N)?;
        let mut out = [0u8; N];
        out.copy_from_slice(s);
        Ok(out)
    }

    fn read_u8(&mut self) -> Result<u8, Refusal> {
        Ok(self.read_fixed::<1>()?[0])
    }

    fn read_bool(&mut self) -> Result<bool, Refusal> {
        match self.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(refusal_218("claim.codec.bool")),
        }
    }

    fn read_u16(&mut self) -> Result<u16, Refusal> {
        Ok(u16::from_le_bytes(self.read_fixed::<2>()?))
    }

    fn read_i32(&mut self) -> Result<i32, Refusal> {
        Ok(i32::from_le_bytes(self.read_fixed::<4>()?))
    }

    fn read_u32(&mut self) -> Result<u32, Refusal> {
        Ok(u32::from_le_bytes(self.read_fixed::<4>()?))
    }

    fn read_i64(&mut self) -> Result<i64, Refusal> {
        Ok(i64::from_le_bytes(self.read_fixed::<8>()?))
    }

    fn read_u64(&mut self) -> Result<u64, Refusal> {
        Ok(u64::from_le_bytes(self.read_fixed::<8>()?))
    }

    fn read_i128(&mut self) -> Result<i128, Refusal> {
        Ok(i128::from_le_bytes(self.read_fixed::<16>()?))
    }

    fn read_f64(&mut self) -> Result<f64, Refusal> {
        let bits = self.read_u64()?;
        if bits == NEGATIVE_ZERO_BITS {
            return Err(refusal_218("claim.codec.negative_zero"));
        }
        let v = f64::from_bits(bits);
        if !v.is_finite() {
            return Err(refusal_218("claim.codec.nonfinite_float"));
        }
        Ok(v)
    }

    fn read_digest(&mut self) -> Result<Digest32, Refusal> {
        Ok(Digest32(self.read_fixed::<32>()?))
    }

    fn read_sha256(&mut self) -> Result<Sha256, Refusal> {
        Ok(Sha256(self.read_fixed::<32>()?))
    }

    /// Read a `u32le` count and ensure `count * min_elem_bytes <= remaining()`
    /// before any allocation occurs (count-bomb guard).
    fn read_count(&mut self, min_elem_bytes: usize) -> Result<usize, Refusal> {
        let count = usize::try_from(self.read_u32()?)
            .map_err(|_| refusal_218("claim.codec.count_overflow"))?;
        let needed = count
            .checked_mul(min_elem_bytes)
            .ok_or_else(|| refusal_218("claim.codec.count_overflow"))?;
        if needed > self.remaining() {
            return Err(refusal_218("claim.codec.count_exceeds_input"));
        }
        Ok(count)
    }

    fn read_bytes_vec(&mut self) -> Result<Vec<u8>, Refusal> {
        let len = self.read_count(1)?;
        Ok(self.read_slice(len)?.to_vec())
    }

    fn read_string(&mut self) -> Result<String, Refusal> {
        let len = self.read_count(1)?;
        let raw = self.read_slice(len)?;
        let s = std::str::from_utf8(raw).map_err(|_| refusal_218("claim.codec.utf8"))?;
        Ok(s.to_owned())
    }

    fn read_key_string(&mut self) -> Result<String, Refusal> {
        let s = self.read_string()?;
        if !valid_key(&s) {
            return Err(refusal_218("claim.codec.key_grammar"));
        }
        Ok(s)
    }

    fn read_slug_string(&mut self) -> Result<String, Refusal> {
        let s = self.read_string()?;
        if !valid_slug(&s) {
            return Err(refusal_218("claim.codec.slug_grammar"));
        }
        Ok(s)
    }
}

fn write_bool(out: &mut Vec<u8>, v: bool) {
    out.push(u8::from(v));
}

fn write_len(out: &mut Vec<u8>, len: usize) -> Result<(), Refusal> {
    let n = u32::try_from(len).map_err(|_| refusal_218("claim.codec.length_overflow"))?;
    out.extend_from_slice(&n.to_le_bytes());
    Ok(())
}

fn write_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), Refusal> {
    write_len(out, bytes.len())?;
    out.extend_from_slice(bytes);
    Ok(())
}

fn write_str(out: &mut Vec<u8>, s: &str) -> Result<(), Refusal> {
    write_bytes(out, s.as_bytes())
}

fn write_key_str(out: &mut Vec<u8>, s: &str) -> Result<(), Refusal> {
    if !valid_key(s) {
        return Err(refusal_218("claim.codec.key_grammar"));
    }
    write_str(out, s)
}

fn write_slug_str(out: &mut Vec<u8>, s: &str) -> Result<(), Refusal> {
    if !valid_slug(s) {
        return Err(refusal_218("claim.codec.slug_grammar"));
    }
    write_str(out, s)
}

fn write_digest(out: &mut Vec<u8>, d: Digest32) {
    out.extend_from_slice(&d.0);
}

fn write_f64(out: &mut Vec<u8>, v: f64) -> Result<(), Refusal> {
    if !v.is_finite() {
        return Err(refusal_218("claim.codec.nonfinite_float"));
    }
    let canon = if v == 0.0 { 0.0_f64 } else { v };
    out.extend_from_slice(&canon.to_bits().to_le_bytes());
    Ok(())
}

fn write_option<T>(
    out: &mut Vec<u8>,
    opt: Option<&T>,
    f: impl FnOnce(&mut Vec<u8>, &T) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    match opt {
        None => {
            out.push(0);
            Ok(())
        }
        Some(v) => {
            out.push(1);
            f(out, v)
        }
    }
}

fn read_option<'a, T>(
    r: &mut Reader<'a>,
    f: impl FnOnce(&mut Reader<'a>) -> Result<T, Refusal>,
) -> Result<Option<T>, Refusal> {
    match r.read_u8()? {
        0 => Ok(None),
        1 => Ok(Some(f(r)?)),
        _ => Err(refusal_218("claim.codec.option_tag")),
    }
}

fn write_set<T>(
    out: &mut Vec<u8>,
    set: &BTreeSet<T>,
    mut f: impl FnMut(&mut Vec<u8>, &T) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    write_len(out, set.len())?;
    for elem in set {
        f(out, elem)?;
    }
    Ok(())
}

/// Strictly-ascending set reader using `BTreeSet::last()` with zero extra clones.
fn read_ordered_set<'a, T: Ord>(
    r: &mut Reader<'a>,
    min_elem_bytes: usize,
    mut f: impl FnMut(&mut Reader<'a>) -> Result<T, Refusal>,
) -> Result<BTreeSet<T>, Refusal> {
    let count = r.read_count(min_elem_bytes)?;
    let mut set = BTreeSet::new();
    for _ in 0..count {
        let item = f(r)?;
        if let Some(last) = set.last()
            && *last >= item
        {
            return Err(refusal_218("claim.codec.unsorted_set"));
        }
        set.insert(item);
    }
    Ok(set)
}

// ------------------------------------------------------------------------------------------------
// Core value codecs (Ratio, ExactQty, ForestTime, TimeInterval, Interval, Anchor, WorldKind)
// ------------------------------------------------------------------------------------------------

fn write_ratio(out: &mut Vec<u8>, r: Ratio) {
    out.extend_from_slice(&r.num().to_le_bytes());
    out.extend_from_slice(&r.den().to_le_bytes());
}

fn read_ratio(r: &mut Reader<'_>) -> Result<Ratio, Refusal> {
    let num = r.read_i64()?;
    let den = r.read_u64()?;
    let ratio = Ratio::from_parts(num, den).map_err(|_| refusal_218("claim.codec.ratio"))?;
    if ratio.num() != num || ratio.den() != den {
        return Err(refusal_218("claim.codec.ratio_noncanonical"));
    }
    Ok(ratio)
}

fn write_exact_qty(out: &mut Vec<u8>, q: ExactQty) {
    out.extend_from_slice(&q.mantissa.to_le_bytes());
    out.push(q.scale);
    out.extend_from_slice(&q.unit.0.to_le_bytes());
}

fn read_exact_qty(r: &mut Reader<'_>) -> Result<ExactQty, Refusal> {
    let mantissa = r.read_i128()?;
    let scale = r.read_u8()?;
    let unit = MeasUnit(r.read_u32()?);
    Ok(ExactQty::new(mantissa, scale, unit))
}

fn write_forest_time(out: &mut Vec<u8>, t: ForestTime) {
    out.extend_from_slice(&t.as_micros().to_le_bytes());
}

fn read_forest_time(r: &mut Reader<'_>) -> Result<ForestTime, Refusal> {
    Ok(ForestTime::from_micros(r.read_i64()?))
}

fn write_time_interval(out: &mut Vec<u8>, ti: TimeInterval) {
    write_forest_time(out, ti.start());
    write_forest_time(out, ti.end());
}

fn read_time_interval(r: &mut Reader<'_>) -> Result<TimeInterval, Refusal> {
    let start = read_forest_time(r)?;
    let end = read_forest_time(r)?;
    TimeInterval::new(start, end).map_err(|_| refusal_218("claim.codec.time_interval"))
}

fn write_anchor(out: &mut Vec<u8>, a: &Anchor) {
    out.extend_from_slice(&a.encode());
}

fn read_anchor(r: &mut Reader<'_>) -> Result<Anchor, Refusal> {
    let start = r.pos;
    let count = r.read_u32()? as usize;
    if count > 8 {
        return Err(refusal_218("claim.codec.anchor_count"));
    }
    let body_len = count * 42;
    let _ = r.read_slice(body_len)?;
    let full = &r.bytes[start..r.pos];
    Anchor::decode(full).map_err(|_| refusal_218("claim.codec.anchor"))
}

fn write_world_kind(out: &mut Vec<u8>, w: &WorldKind) -> Result<(), Refusal> {
    match w {
        WorldKind::Sim { world, truth } => {
            out.push(0);
            write_digest(out, world.0);
            write_digest(out, truth.family().0);
            write_digest(out, truth.seed_commit());
            write_len(out, truth.sealed_classes().len())?;
            for cc in truth.sealed_classes() {
                write_str(out, cc.id())?;
                write_digest(out, cc.digest());
            }
            write_key_str(out, truth.sealer().as_str())?;
        }
        WorldKind::Replay { as_of } => {
            out.push(1);
            write_forest_time(out, as_of.at());
            write_anchor(out, as_of.anchor());
            write_option(out, as_of.witness().as_ref(), |o, d| {
                write_digest(o, *d);
                Ok(())
            })?;
        }
        WorldKind::Shadow { tenant } => {
            out.push(2);
            write_slug_str(out, tenant.as_str())?;
        }
        WorldKind::Real { tenant } => {
            out.push(3);
            write_slug_str(out, tenant.as_str())?;
        }
    }
    Ok(())
}

fn read_world_kind(r: &mut Reader<'_>) -> Result<WorldKind, Refusal> {
    match r.read_u8()? {
        0 => {
            let world = WorldId(r.read_digest()?);
            let family = FamilyDigest(r.read_digest()?);
            let seed_commit = r.read_digest()?;
            let count = r.read_count(36)?;
            let mut sealed_classes = Vec::with_capacity(count);
            for _ in 0..count {
                let id = r.read_string()?;
                let digest = r.read_digest()?;
                sealed_classes.push(ClassCommitment::new(id, digest));
            }
            let sealer = HostId(r.read_key_string()?);
            let truth = TruthCommitment::new(family, seed_commit, sealed_classes, sealer)
                .map_err(|_| refusal_218("claim.codec.truth_commitment"))?;
            Ok(WorldKind::Sim { world, truth })
        }
        1 => {
            let at = read_forest_time(r)?;
            let anchor = read_anchor(r)?;
            let witness = read_option(r, Reader::read_digest)?;
            Ok(WorldKind::Replay {
                as_of: AnchorRef::new(AnchorPoint::new(at, anchor, witness)),
            })
        }
        2 => Ok(WorldKind::Shadow {
            tenant: TenantId(r.read_slug_string()?),
        }),
        3 => Ok(WorldKind::Real {
            tenant: TenantId(r.read_slug_string()?),
        }),
        _ => Err(refusal_218("claim.codec.world_kind")),
    }
}

// ------------------------------------------------------------------------------------------------
// Measurand, QtySpec, BasisTag, Support, Additivity
// ------------------------------------------------------------------------------------------------

fn quantity_kind_tag(k: QuantityKind) -> u8 {
    match k {
        QuantityKind::Mass => 0,
        QuantityKind::Volume => 1,
        QuantityKind::Area => 2,
        QuantityKind::Length => 3,
        QuantityKind::Density => 4,
        QuantityKind::Moisture => 5,
        QuantityKind::Energy => 6,
        QuantityKind::Price => 7,
        QuantityKind::Rate => 8,
        QuantityKind::Count => 9,
        QuantityKind::LogScaleBoardFeet => 10,
        QuantityKind::LumberBoardFeet => 11,
        QuantityKind::Carbon => 12,
        QuantityKind::Stress => 13,
        QuantityKind::Force => 14,
        QuantityKind::EnergyDensity => 15,
        QuantityKind::SpecificHeat => 16,
        QuantityKind::ThermalConductivity => 17,
        QuantityKind::Temperature => 18,
        QuantityKind::InvTemp => 19,
        QuantityKind::InvTemp2 => 20,
        QuantityKind::Time => 21,
        QuantityKind::HeatFlux => 22,
        QuantityKind::Diffusivity => 23,
        QuantityKind::SpecificEnergy => 24,
        QuantityKind::MolarEnergy => 25,
        QuantityKind::InvTime => 26,
        QuantityKind::Speed => 27,
        QuantityKind::Dimensionless => 28,
    }
}

fn read_quantity_kind(r: &mut Reader<'_>) -> Result<QuantityKind, Refusal> {
    let tag = r.read_u8()?;
    QuantityKind::ALL
        .get(usize::from(tag))
        .copied()
        .ok_or_else(|| refusal_218("claim.codec.quantity_kind"))
}

fn write_basis_tag(out: &mut Vec<u8>, tag: &BasisTag) -> Result<(), Refusal> {
    match tag {
        BasisTag::Green => out.push(0),
        BasisTag::OvenDry => out.push(1),
        BasisTag::AtMoisture => out.push(2),
        BasisTag::WetBasis => out.push(3),
        BasisTag::DryBasis => out.push(4),
        BasisTag::SgBasic => out.push(5),
        BasisTag::SgAtMoisture => out.push(6),
        BasisTag::SgOvenDryVolume => out.push(7),
        BasisTag::InsideBark => out.push(8),
        BasisTag::OutsideBark => out.push(9),
        BasisTag::Solid => out.push(10),
        BasisTag::Stacked => out.push(11),
        BasisTag::Merch(id) => {
            out.push(12);
            write_key_str(out, &id.0)?;
        }
        BasisTag::Rule(id) => {
            out.push(13);
            write_key_str(out, &id.0)?;
        }
    }
    Ok(())
}

fn read_basis_tag(r: &mut Reader<'_>) -> Result<BasisTag, Refusal> {
    match r.read_u8()? {
        0 => Ok(BasisTag::Green),
        1 => Ok(BasisTag::OvenDry),
        2 => Ok(BasisTag::AtMoisture),
        3 => Ok(BasisTag::WetBasis),
        4 => Ok(BasisTag::DryBasis),
        5 => Ok(BasisTag::SgBasic),
        6 => Ok(BasisTag::SgAtMoisture),
        7 => Ok(BasisTag::SgOvenDryVolume),
        8 => Ok(BasisTag::InsideBark),
        9 => Ok(BasisTag::OutsideBark),
        10 => Ok(BasisTag::Solid),
        11 => Ok(BasisTag::Stacked),
        12 => Ok(BasisTag::Merch(MerchSpecId(r.read_key_string()?))),
        13 => Ok(BasisTag::Rule(RuleEditionId(r.read_key_string()?))),
        _ => Err(refusal_218("claim.codec.basis_tag")),
    }
}

fn write_basis_set(out: &mut Vec<u8>, bases: &BasisSet) -> Result<(), Refusal> {
    write_set(out, bases, write_basis_tag)
}

fn read_basis_set(r: &mut Reader<'_>) -> Result<BasisSet, Refusal> {
    read_ordered_set(r, 1, read_basis_tag)
}

fn write_measurand_id(out: &mut Vec<u8>, m: &MeasurandId) -> Result<(), Refusal> {
    out.push(quantity_kind_tag(m.kind));
    write_key_str(out, m.method.as_str())?;
    write_basis_set(out, &m.bases)
}

fn read_measurand_id(r: &mut Reader<'_>) -> Result<MeasurandId, Refusal> {
    let kind = read_quantity_kind(r)?;
    let method = MethodEditionId(r.read_key_string()?);
    let bases = read_basis_set(r)?;
    MeasurandId::new(kind, method, bases).map_err(|_| refusal_218("claim.codec.measurand_id"))
}

fn write_measurand_family(out: &mut Vec<u8>, f: &MeasurandFamily) -> Result<(), Refusal> {
    match f {
        MeasurandFamily::World => out.push(0),
        MeasurandFamily::Contract { rule } => {
            out.push(1);
            write_key_str(out, &rule.0)?;
        }
        MeasurandFamily::Counterfactual { branch } => {
            out.push(2);
            write_digest(out, branch.0);
        }
        MeasurandFamily::PopulationEffect { evidence } => {
            out.push(3);
            write_digest(out, *evidence);
        }
        MeasurandFamily::ModelContrast { branch } => {
            out.push(4);
            write_digest(out, branch.0);
        }
    }
    Ok(())
}

fn read_measurand_family(r: &mut Reader<'_>) -> Result<MeasurandFamily, Refusal> {
    match r.read_u8()? {
        0 => Ok(MeasurandFamily::World),
        1 => Ok(MeasurandFamily::Contract {
            rule: RuleEditionId(r.read_key_string()?),
        }),
        2 => Ok(MeasurandFamily::Counterfactual {
            branch: BranchRef(r.read_digest()?),
        }),
        3 => Ok(MeasurandFamily::PopulationEffect {
            evidence: r.read_digest()?,
        }),
        4 => Ok(MeasurandFamily::ModelContrast {
            branch: BranchRef(r.read_digest()?),
        }),
        _ => Err(refusal_218("claim.codec.measurand_family")),
    }
}

fn write_qty_spec(out: &mut Vec<u8>, q: &QtySpec) -> Result<(), Refusal> {
    out.extend_from_slice(&q.unit.0.to_le_bytes());
    write_basis_set(out, &q.bases)?;
    write_option(out, q.scale.as_ref(), |o, s| {
        o.push(*s);
        Ok(())
    })
}

fn read_qty_spec(r: &mut Reader<'_>) -> Result<QtySpec, Refusal> {
    let unit = MeasUnit(r.read_u32()?);
    let bases = read_basis_set(r)?;
    let scale = read_option(r, Reader::read_u8)?;
    Ok(QtySpec { unit, bases, scale })
}

fn write_fips(out: &mut Vec<u8>, fips: Fips) {
    out.extend_from_slice(fips.as_str().as_bytes());
}

fn read_fips(r: &mut Reader<'_>) -> Result<Fips, Refusal> {
    let raw = r.read_fixed::<5>()?;
    let s = std::str::from_utf8(&raw).map_err(|_| refusal_218("claim.codec.fips"))?;
    Fips::new(s).map_err(|_| refusal_218("claim.codec.fips"))
}

fn write_support(out: &mut Vec<u8>, s: &Support) -> Result<(), Refusal> {
    write_option(out, s.landbase.as_ref(), |o, lb| {
        write_digest(o, lb.0);
        Ok(())
    })?;
    match &s.space {
        SpatialSupport::Cell(c) => {
            out.push(0);
            out.extend_from_slice(&c.tile.y.to_le_bytes());
            out.extend_from_slice(&c.tile.x.to_le_bytes());
            out.extend_from_slice(&c.row.to_le_bytes());
            out.extend_from_slice(&c.col.to_le_bytes());
        }
        SpatialSupport::Stand(id) => {
            out.push(1);
            write_key_str(out, id.as_str())?;
        }
        SpatialSupport::Unit(id) => {
            out.push(2);
            out.extend_from_slice(&id.0.to_le_bytes());
        }
        SpatialSupport::Parcel(id) => {
            out.push(3);
            write_key_str(out, id.as_str())?;
        }
        SpatialSupport::Smz(id) => {
            out.push(4);
            write_key_str(out, id.as_str())?;
        }
        SpatialSupport::Ownership(id) => {
            out.push(5);
            write_key_str(out, id.as_str())?;
        }
        SpatialSupport::Basket(id) => {
            out.push(6);
            write_key_str(out, id.as_str())?;
        }
        SpatialSupport::County(fips) => {
            out.push(7);
            write_fips(out, *fips);
        }
        SpatialSupport::Region(id) => {
            out.push(8);
            write_key_str(out, id.as_str())?;
        }
        SpatialSupport::NonSpatial => out.push(9),
        SpatialSupport::FuzzedPoint(fp) => {
            out.push(10);
            match fp.coarse() {
                CoarseSupport::Grid { grid, cell } => {
                    out.push(0);
                    write_key_str(out, grid.as_str())?;
                    out.extend_from_slice(&cell.to_le_bytes());
                }
                CoarseSupport::County(fips) => {
                    out.push(1);
                    write_fips(out, *fips);
                }
            }
            out.extend_from_slice(&fp.radius_m().to_le_bytes());
            out.extend_from_slice(&fp.swap_probability_ppm().to_le_bytes());
            write_option(out, fp.grid(), |o, g| {
                write_key_str(o, g.id.as_str())?;
                o.extend_from_slice(&g.side_m.to_le_bytes());
                Ok(())
            })?;
        }
        SpatialSupport::SealedWorld { family, draw } => {
            out.push(11);
            write_digest(out, family.0);
            write_digest(out, draw.0);
        }
    }
    match &s.time {
        TemporalSupport::Instant(t) => {
            out.push(0);
            write_forest_time(out, *t);
        }
        TemporalSupport::Span(iv) => {
            out.push(1);
            write_forest_time(out, *iv.lo());
            write_forest_time(out, *iv.hi());
        }
        TemporalSupport::Period(p) => {
            p.validate().map_err(|_| refusal_218("claim.codec.period"))?;
            out.push(2);
            out.extend_from_slice(&p.year.to_le_bytes());
            match p.kind {
                PeriodKind::Month(m) => {
                    out.push(0);
                    out.push(m);
                }
                PeriodKind::Quarter(q) => {
                    out.push(1);
                    out.push(q);
                }
                PeriodKind::Year => out.push(2),
            }
        }
        TemporalSupport::Atemporal => out.push(3),
    }
    write_option(out, s.cluster.as_ref(), |o, cl| {
        write_key_str(o, cl.as_str())
    })
}

fn read_support(r: &mut Reader<'_>) -> Result<Support, Refusal> {
    let landbase = read_option(r, |rd| Ok(LandbaseId(rd.read_digest()?)))?;
    let space = match r.read_u8()? {
        0 => {
            let y = r.read_i32()?;
            let x = r.read_i32()?;
            let row = r.read_u16()?;
            let col = r.read_u16()?;
            SpatialSupport::Cell(CellId {
                tile: TileId { y, x },
                row,
                col,
            })
        }
        1 => SpatialSupport::Stand(StandId(r.read_key_string()?)),
        2 => SpatialSupport::Unit(UnitId(r.read_u32()?)),
        3 => SpatialSupport::Parcel(ParcelId(r.read_key_string()?)),
        4 => SpatialSupport::Smz(SmzId(r.read_key_string()?)),
        5 => SpatialSupport::Ownership(OwnershipId(r.read_key_string()?)),
        6 => SpatialSupport::Basket(BasketId(r.read_key_string()?)),
        7 => SpatialSupport::County(read_fips(r)?),
        8 => SpatialSupport::Region(RegionId(r.read_key_string()?)),
        9 => SpatialSupport::NonSpatial,
        10 => {
            let coarse = match r.read_u8()? {
                0 => CoarseSupport::Grid {
                    grid: GridId(r.read_key_string()?),
                    cell: r.read_u32()?,
                },
                1 => CoarseSupport::County(read_fips(r)?),
                _ => return Err(refusal_218("claim.codec.coarse_support")),
            };
            let radius_m = r.read_u32()?;
            let swap_probability_ppm = r.read_u32()?;
            let grid = read_option(r, |rd| {
                let id = GridId(rd.read_key_string()?);
                let side_m = rd.read_u32()?;
                Ok(GridSpec { id, side_m })
            })?;
            let fp = FuzzedPoint::new(coarse, grid.as_ref(), radius_m, swap_probability_ppm)
                .map_err(|_| refusal_218("claim.codec.fuzzed_point"))?;
            // Reject non-canonical wire forms where County carried a dropped GridSpec.
            if fp.grid() != grid.as_ref() {
                return Err(refusal_218("claim.codec.fuzzed_point_grid"));
            }
            SpatialSupport::FuzzedPoint(fp)
        }
        11 => SpatialSupport::SealedWorld {
            family: FamilyDigest(r.read_digest()?),
            draw: DrawId(r.read_digest()?),
        },
        _ => return Err(refusal_218("claim.codec.spatial_support")),
    };
    let time = match r.read_u8()? {
        0 => TemporalSupport::Instant(read_forest_time(r)?),
        1 => {
            let lo = read_forest_time(r)?;
            let hi = read_forest_time(r)?;
            TemporalSupport::Span(
                Interval::new(lo, hi).map_err(|_| refusal_218("claim.codec.temporal_span"))?,
            )
        }
        2 => {
            let year = r.read_u16()?;
            let kind = match r.read_u8()? {
                0 => PeriodKind::Month(r.read_u8()?),
                1 => PeriodKind::Quarter(r.read_u8()?),
                2 => PeriodKind::Year,
                _ => return Err(refusal_218("claim.codec.period_kind")),
            };
            let p = PeriodId { year, kind };
            p.validate().map_err(|_| refusal_218("claim.codec.period"))?;
            TemporalSupport::Period(p)
        }
        3 => TemporalSupport::Atemporal,
        _ => return Err(refusal_218("claim.codec.temporal_support")),
    };
    let cluster = read_option(r, |rd| Ok(ClusterId(rd.read_key_string()?)))?;
    Ok(Support {
        landbase,
        space,
        time,
        cluster,
    })
}

fn write_additivity(out: &mut Vec<u8>, a: &Additivity) -> Result<(), Refusal> {
    match a {
        Additivity::Extensive { by } => {
            out.push(0);
            out.push(match by {
                ExtBy::Area => 0,
                ExtBy::Mass => 1,
                ExtBy::Volume => 2,
                ExtBy::Count => 3,
                ExtBy::Money => 4,
            });
        }
        Additivity::Intensive { weight } => {
            out.push(1);
            out.push(match weight {
                WeightKind::Area => 0,
                WeightKind::Mass => 1,
                WeightKind::Volume => 2,
                WeightKind::Count => 3,
                WeightKind::Revenue => 4,
            });
        }
        Additivity::NonAdditive { rule } => {
            out.push(2);
            write_option(out, rule.as_ref(), |o, id| write_key_str(o, id.as_str()))?;
        }
        Additivity::Population { evalid } => {
            out.push(3);
            write_key_str(out, evalid.as_str())?;
        }
        Additivity::Quantile => out.push(4),
    }
    Ok(())
}

fn read_additivity(r: &mut Reader<'_>) -> Result<Additivity, Refusal> {
    match r.read_u8()? {
        0 => {
            let by = match r.read_u8()? {
                0 => ExtBy::Area,
                1 => ExtBy::Mass,
                2 => ExtBy::Volume,
                3 => ExtBy::Count,
                4 => ExtBy::Money,
                _ => return Err(refusal_218("claim.codec.ext_by")),
            };
            Ok(Additivity::Extensive { by })
        }
        1 => {
            let weight = match r.read_u8()? {
                0 => WeightKind::Area,
                1 => WeightKind::Mass,
                2 => WeightKind::Volume,
                3 => WeightKind::Count,
                4 => WeightKind::Revenue,
                _ => return Err(refusal_218("claim.codec.weight_kind")),
            };
            Ok(Additivity::Intensive { weight })
        }
        2 => Ok(Additivity::NonAdditive {
            rule: read_option(r, |rd| Ok(MixRuleId(rd.read_key_string()?)))?,
        }),
        3 => Ok(Additivity::Population {
            evalid: EvalId(r.read_key_string()?),
        }),
        4 => Ok(Additivity::Quantile),
        _ => Err(refusal_218("claim.codec.additivity")),
    }
}

// ------------------------------------------------------------------------------------------------
// Representation, DistSpec, ClaimInterval, EpistemicStatus, EvidenceClass, AbsenceClass, UuTerm
// ------------------------------------------------------------------------------------------------

fn write_dist_spec(out: &mut Vec<u8>, d: &DistSpec) -> Result<(), Refusal> {
    d.check().map_err(|_| refusal_218("claim.codec.dist_spec"))?;
    match *d {
        DistSpec::Normal { mu, sd } => {
            out.push(0);
            write_f64(out, mu)?;
            write_f64(out, sd)?;
        }
        DistSpec::LogNormal { mu, sigma } => {
            out.push(1);
            write_f64(out, mu)?;
            write_f64(out, sigma)?;
        }
        DistSpec::Gamma { k, theta } => {
            out.push(2);
            write_f64(out, k)?;
            write_f64(out, theta)?;
        }
        DistSpec::Beta { a, b } => {
            out.push(3);
            write_f64(out, a)?;
            write_f64(out, b)?;
        }
        DistSpec::StudentT { mu, s, nu } => {
            out.push(4);
            write_f64(out, mu)?;
            write_f64(out, s)?;
            write_f64(out, nu)?;
        }
        DistSpec::Uniform { lo, hi } => {
            out.push(5);
            write_f64(out, lo)?;
            write_f64(out, hi)?;
        }
        DistSpec::Dirac { at, basis } => {
            out.push(6);
            write_exact_qty(out, at);
            write_digest(out, basis);
        }
        DistSpec::Bernoulli { p } => {
            out.push(7);
            write_ratio(out, p);
        }
    }
    Ok(())
}

fn read_dist_spec(r: &mut Reader<'_>) -> Result<DistSpec, Refusal> {
    let d = match r.read_u8()? {
        0 => DistSpec::Normal {
            mu: r.read_f64()?,
            sd: r.read_f64()?,
        },
        1 => DistSpec::LogNormal {
            mu: r.read_f64()?,
            sigma: r.read_f64()?,
        },
        2 => DistSpec::Gamma {
            k: r.read_f64()?,
            theta: r.read_f64()?,
        },
        3 => DistSpec::Beta {
            a: r.read_f64()?,
            b: r.read_f64()?,
        },
        4 => DistSpec::StudentT {
            mu: r.read_f64()?,
            s: r.read_f64()?,
            nu: r.read_f64()?,
        },
        5 => DistSpec::Uniform {
            lo: r.read_f64()?,
            hi: r.read_f64()?,
        },
        6 => DistSpec::Dirac {
            at: read_exact_qty(r)?,
            basis: r.read_digest()?,
        },
        7 => DistSpec::Bernoulli { p: read_ratio(r)? },
        _ => return Err(refusal_218("claim.codec.dist_spec")),
    };
    d.check().map_err(|_| refusal_218("claim.codec.dist_spec"))?;
    Ok(d)
}

fn write_claim_interval(out: &mut Vec<u8>, iv: &ClaimInterval) -> Result<(), Refusal> {
    match iv.ends() {
        IntervalEnds::Closed { lo, hi } => {
            out.push(0);
            write_exact_qty(out, lo);
            write_exact_qty(out, hi);
        }
        IntervalEnds::Lower(q) => {
            out.push(1);
            write_exact_qty(out, q);
        }
        IntervalEnds::Upper(q) => {
            out.push(2);
            write_exact_qty(out, q);
        }
    }
    out.push(match iv.kind() {
        IntervalKind::Enclosure => 0,
        IntervalKind::PartialIdentification => 1,
        IntervalKind::Confidence => 2,
        IntervalKind::Prediction => 3,
        IntervalKind::Credible => 4,
        IntervalKind::JointRegion => 5,
    });
    // Explicit presence tag for `level` (ADR-CLAIM-08).
    write_option(out, iv.level().as_ref(), |o, lvl| {
        write_ratio(o, *lvl);
        Ok(())
    })?;
    let meta = iv.metadata();
    write_digest(out, meta.target);
    write_digest(out, meta.population);
    write_time_interval(out, meta.horizon);
    write_digest(out, meta.conditioning);
    write_digest(out, meta.method);
    match meta.scope {
        IntervalScope::Marginal => out.push(0),
        IntervalScope::Simultaneous { family } => {
            out.push(1);
            write_digest(out, family);
        }
    }
    Ok(())
}

fn read_claim_interval(r: &mut Reader<'_>, unit: MeasUnit) -> Result<ClaimInterval, Refusal> {
    let ends = match r.read_u8()? {
        0 => IntervalEnds::Closed {
            lo: read_exact_qty(r)?,
            hi: read_exact_qty(r)?,
        },
        1 => IntervalEnds::Lower(read_exact_qty(r)?),
        2 => IntervalEnds::Upper(read_exact_qty(r)?),
        _ => return Err(refusal_218("claim.codec.interval_ends")),
    };
    let kind = match r.read_u8()? {
        0 => IntervalKind::Enclosure,
        1 => IntervalKind::PartialIdentification,
        2 => IntervalKind::Confidence,
        3 => IntervalKind::Prediction,
        4 => IntervalKind::Credible,
        5 => IntervalKind::JointRegion,
        _ => return Err(refusal_218("claim.codec.interval_kind")),
    };
    let level = read_option(r, read_ratio)?;
    let target = r.read_digest()?;
    let population = r.read_digest()?;
    let horizon = read_time_interval(r)?;
    let conditioning = r.read_digest()?;
    let method = r.read_digest()?;
    let scope = match r.read_u8()? {
        0 => IntervalScope::Marginal,
        1 => IntervalScope::Simultaneous {
            family: r.read_digest()?,
        },
        _ => return Err(refusal_218("claim.codec.interval_scope")),
    };
    ClaimInterval::new(
        ends,
        kind,
        level,
        IntervalMetadata {
            target,
            population,
            horizon,
            conditioning,
            method,
            scope,
        },
        unit,
    )
    .map_err(|e| e.data_refusal())
}

fn write_representation_v2(out: &mut Vec<u8>, repr: &Representation) -> Result<(), Refusal> {
    repr.check().map_err(|e| e.data_refusal())?;
    match repr {
        Representation::Closed(spec) => {
            out.push(0);
            write_dist_spec(out, spec)?;
        }
        Representation::Ensemble { space, artifact } => {
            out.push(1);
            write_digest(out, space.0);
            write_digest(out, *artifact);
        }
        Representation::Quantiles(points) => {
            out.push(2);
            write_len(out, points.len())?;
            for &(p, v) in points {
                write_f64(out, p)?;
                write_f64(out, v)?;
            }
        }
        Representation::Interval(iv) => {
            out.push(3);
            write_claim_interval(out, iv)?;
        }
        Representation::Category(cc) => {
            out.push(4);
            write_key_str(out, cc.class().as_str())?;
            write_key_str(out, cc.code().as_str())?;
        }
        Representation::Projected { value, policy } => {
            out.push(5);
            write_exact_qty(out, *value);
            write_digest(out, policy.0);
        }
        Representation::Refused(refusal) => {
            out.push(6);
            let p8 = canonical::to_bytes(refusal).map_err(|_| refusal_218("claim.codec.refusal"))?;
            write_bytes(out, &p8)?;
        }
    }
    Ok(())
}

fn read_representation_v2(
    r: &mut Reader<'_>,
    unit: MeasUnit,
    table: &CodeClassTable,
) -> Result<Representation, Refusal> {
    let repr = match r.read_u8()? {
        0 => Representation::Closed(read_dist_spec(r)?),
        1 => Representation::Ensemble {
            space: RealizationSpaceId(r.read_digest()?),
            artifact: r.read_digest()?,
        },
        2 => {
            let count = r.read_count(16)?;
            let mut pts = Vec::with_capacity(count);
            for _ in 0..count {
                let p = r.read_f64()?;
                let v = r.read_f64()?;
                pts.push((p, v));
            }
            Representation::Quantiles(pts)
        }
        3 => Representation::Interval(read_claim_interval(r, unit)?),
        4 => {
            let class = CodeClassId(r.read_key_string()?);
            let code = CodeId(r.read_key_string()?);
            Representation::Category(
                CodeClass::new(class, code, table).map_err(|e| e.data_refusal())?,
            )
        }
        5 => Representation::Projected {
            value: read_exact_qty(r)?,
            policy: ProjectionPolicyId(r.read_digest()?),
        },
        6 => {
            let p8 = r.read_bytes_vec()?;
            let refusal = canonical::from_bytes::<Refusal>(&p8)
                .map_err(|_| refusal_218("claim.codec.refusal"))?;
            Representation::Refused(refusal)
        }
        _ => return Err(refusal_218("claim.codec.representation")),
    };
    repr.check_unit(unit).map_err(|e| e.data_refusal())?;
    Ok(repr)
}

#[cfg(test)]
fn write_representation_v1(
    out: &mut Vec<u8>,
    repr: &LegacyRepresentationV1,
) -> Result<(), Refusal> {
    match repr {
        LegacyRepresentationV1::Closed(spec) => {
            out.push(0);
            write_dist_spec(out, spec)?;
        }
        LegacyRepresentationV1::Ensemble { space, artifact } => {
            out.push(1);
            write_digest(out, space.0);
            write_digest(out, *artifact);
        }
        LegacyRepresentationV1::Quantiles(points) => {
            Representation::Quantiles(points.clone())
                .check()
                .map_err(|e| e.data_refusal())?;
            out.push(2);
            write_len(out, points.len())?;
            for &(p, v) in points {
                write_f64(out, p)?;
                write_f64(out, v)?;
            }
        }
        LegacyRepresentationV1::Interval(desc) => {
            out.push(3);
            write_exact_qty(out, desc.lo());
            write_exact_qty(out, desc.hi());
        }
        LegacyRepresentationV1::Category(cc) => {
            out.push(4);
            write_key_str(out, cc.class().as_str())?;
            write_key_str(out, cc.code().as_str())?;
        }
        LegacyRepresentationV1::Projected { value, policy } => {
            out.push(5);
            write_exact_qty(out, *value);
            write_digest(out, policy.0);
        }
        LegacyRepresentationV1::Refused(refusal) => {
            out.push(6);
            let p8 = canonical::to_bytes(refusal).map_err(|_| refusal_218("claim.codec.refusal"))?;
            write_bytes(out, &p8)?;
        }
    }
    Ok(())
}

fn read_representation_v1(
    r: &mut Reader<'_>,
    unit: MeasUnit,
    table: &CodeClassTable,
) -> Result<LegacyRepresentationV1, Refusal> {
    match r.read_u8()? {
        0 => {
            let spec = read_dist_spec(r)?;
            if let DistSpec::Dirac { at, .. } = spec
                && at.unit != unit
            {
                return Err(refusal_218("claim.codec.v1.dirac_unit"));
            }
            Ok(LegacyRepresentationV1::Closed(spec))
        }
        1 => Ok(LegacyRepresentationV1::Ensemble {
            space: RealizationSpaceId(r.read_digest()?),
            artifact: r.read_digest()?,
        }),
        2 => {
            let count = r.read_count(16)?;
            let mut pts = Vec::with_capacity(count);
            for _ in 0..count {
                let p = r.read_f64()?;
                let v = r.read_f64()?;
                pts.push((p, v));
            }
            Representation::Quantiles(pts.clone())
                .check()
                .map_err(|e| e.data_refusal())?;
            Ok(LegacyRepresentationV1::Quantiles(pts))
        }
        3 => {
            let lo = read_exact_qty(r)?;
            let hi = read_exact_qty(r)?;
            let desc = DescriptiveInterval::new(lo, hi, unit).map_err(|e| e.data_refusal())?;
            Ok(LegacyRepresentationV1::Interval(desc))
        }
        4 => {
            let class = CodeClassId(r.read_key_string()?);
            let code = CodeId(r.read_key_string()?);
            Ok(LegacyRepresentationV1::Category(
                CodeClass::new(class, code, table).map_err(|e| e.data_refusal())?,
            ))
        }
        5 => {
            let value = read_exact_qty(r)?;
            if value.unit != unit {
                return Err(refusal_218("claim.codec.v1.projected_unit"));
            }
            let policy = ProjectionPolicyId(r.read_digest()?);
            Ok(LegacyRepresentationV1::Projected { value, policy })
        }
        6 => {
            let p8 = r.read_bytes_vec()?;
            let refusal = canonical::from_bytes::<Refusal>(&p8)
                .map_err(|_| refusal_218("claim.codec.refusal"))?;
            Ok(LegacyRepresentationV1::Refused(refusal))
        }
        // Any other tag (including ambiguous or unknown v1 tags) refuses 218.
        _ => Err(refusal_218("claim.codec.v1.representation_tag")),
    }
}

fn write_epistemic(out: &mut Vec<u8>, e: EpistemicStatus) {
    out.push(match e {
        EpistemicStatus::KnownKnown => 0,
        EpistemicStatus::KnownUnknown => 1,
        EpistemicStatus::Unmodelled => 2,
    });
}

fn read_epistemic(r: &mut Reader<'_>) -> Result<EpistemicStatus, Refusal> {
    match r.read_u8()? {
        0 => Ok(EpistemicStatus::KnownKnown),
        1 => Ok(EpistemicStatus::KnownUnknown),
        2 => Ok(EpistemicStatus::Unmodelled),
        _ => Err(refusal_218("claim.codec.epistemic")),
    }
}

fn write_evidence_class(out: &mut Vec<u8>, e: &EvidenceClass) {
    match e {
        EvidenceClass::Measured => out.push(0),
        EvidenceClass::Derived => out.push(1),
        EvidenceClass::ModelledCalibrated => out.push(2),
        EvidenceClass::ModelledUncalibrated => out.push(3),
        EvidenceClass::Transferred { aoa } => {
            out.push(4);
            write_digest(out, aoa.0);
        }
        EvidenceClass::Elicited => out.push(5),
        EvidenceClass::Assumed => out.push(6),
        EvidenceClass::Assertion => out.push(7),
    }
}

fn read_evidence_class(r: &mut Reader<'_>) -> Result<EvidenceClass, Refusal> {
    match r.read_u8()? {
        0 => Ok(EvidenceClass::Measured),
        1 => Ok(EvidenceClass::Derived),
        2 => Ok(EvidenceClass::ModelledCalibrated),
        3 => Ok(EvidenceClass::ModelledUncalibrated),
        4 => Ok(EvidenceClass::Transferred {
            aoa: AoaId(r.read_digest()?),
        }),
        5 => Ok(EvidenceClass::Elicited),
        6 => Ok(EvidenceClass::Assumed),
        7 => Ok(EvidenceClass::Assertion),
        _ => Err(refusal_218("claim.codec.evidence_class")),
    }
}

fn absence_class_tag(a: AbsenceClass) -> u8 {
    match a {
        AbsenceClass::A0 => 0,
        AbsenceClass::A1 => 1,
        AbsenceClass::A2 => 2,
        AbsenceClass::A3 => 3,
        AbsenceClass::A4 => 4,
    }
}

fn read_absence_class(r: &mut Reader<'_>) -> Result<AbsenceClass, Refusal> {
    match r.read_u8()? {
        0 => Ok(AbsenceClass::A0),
        1 => Ok(AbsenceClass::A1),
        2 => Ok(AbsenceClass::A2),
        3 => Ok(AbsenceClass::A3),
        4 => Ok(AbsenceClass::A4),
        _ => Err(refusal_218("claim.codec.absence_class")),
    }
}

fn read_not_calib_reason(r: &mut Reader<'_>) -> Result<NotCalibReason, Refusal> {
    match r.read_u8()? {
        0 => Ok(NotCalibReason::HorizonBeyondRecord),
        1 => Ok(NotCalibReason::NeverObserved),
        2 => Ok(NotCalibReason::UniqueEvent),
        _ => Err(refusal_218("claim.codec.not_calib_reason")),
    }
}

fn write_licence_tier(out: &mut Vec<u8>, lt: &LicenceTier) -> Result<(), Refusal> {
    match lt {
        LicenceTier::T1PublicDomain => out.push(0),
        LicenceTier::T2OpenAttribution {
            licence_id,
            required_notice,
            change_note_required,
        } => {
            out.push(1);
            write_str(out, licence_id)?;
            write_str(out, required_notice)?;
            write_bool(out, *change_note_required);
        }
        LicenceTier::T3IsolatedOrFactsOnly {
            boundary,
            max_verbatim_bytes,
        } => {
            out.push(2);
            write_isolation_boundary(out, *boundary);
            out.extend_from_slice(&(*max_verbatim_bytes as u64).to_le_bytes());
        }
        LicenceTier::T4Banned { reason } => {
            out.push(3);
            out.push(match reason {
                BanReason::PaidProprietarySeries => 0,
                BanReason::TmsRepublishedExtension => 1,
                BanReason::ExchangeMarketDataNoLic => 2,
                BanReason::ShareAlikeDatabaseTaint => 3,
                BanReason::NonCommercialPlatformTos => 4,
                BanReason::RestrictedProvincialLicence => 5,
            });
        }
    }
    Ok(())
}

fn read_licence_tier(r: &mut Reader<'_>) -> Result<LicenceTier, Refusal> {
    match r.read_u8()? {
        0 => Ok(LicenceTier::T1PublicDomain),
        1 => Ok(LicenceTier::T2OpenAttribution {
            licence_id: r.read_string()?,
            required_notice: r.read_string()?,
            change_note_required: r.read_bool()?,
        }),
        2 => {
            let boundary = read_isolation_boundary(r)?;
            let max_verbatim_bytes = usize::try_from(r.read_u64()?)
                .map_err(|_| refusal_218("claim.codec.max_verbatim_bytes"))?;
            Ok(LicenceTier::T3IsolatedOrFactsOnly {
                boundary,
                max_verbatim_bytes,
            })
        }
        3 => {
            let reason = match r.read_u8()? {
                0 => BanReason::PaidProprietarySeries,
                1 => BanReason::TmsRepublishedExtension,
                2 => BanReason::ExchangeMarketDataNoLic,
                3 => BanReason::ShareAlikeDatabaseTaint,
                4 => BanReason::NonCommercialPlatformTos,
                5 => BanReason::RestrictedProvincialLicence,
                _ => return Err(refusal_218("claim.codec.ban_reason")),
            };
            Ok(LicenceTier::T4Banned { reason })
        }
        _ => Err(refusal_218("claim.codec.licence_tier")),
    }
}

fn write_isolation_boundary(out: &mut Vec<u8>, b: IsolationBoundary) {
    out.push(match b {
        IsolationBoundary::SubprocessOnly => 0,
        IsolationBoundary::FactsOnlyNoRawExport => 1,
        IsolationBoundary::OracleLaneTransferred => 2,
    });
}

fn read_isolation_boundary(r: &mut Reader<'_>) -> Result<IsolationBoundary, Refusal> {
    match r.read_u8()? {
        0 => Ok(IsolationBoundary::SubprocessOnly),
        1 => Ok(IsolationBoundary::FactsOnlyNoRawExport),
        2 => Ok(IsolationBoundary::OracleLaneTransferred),
        _ => Err(refusal_218("claim.codec.isolation_boundary")),
    }
}

fn write_doc_ref(out: &mut Vec<u8>, d: &DocRef) -> Result<(), Refusal> {
    match d {
        DocRef::Stored {
            cas,
            locator,
            licence,
        } => {
            out.push(0);
            write_digest(out, *cas);
            write_str(out, locator.as_str())?;
            write_licence_tier(out, licence)?;
        }
        DocRef::ReferenceOnly {
            sha256,
            locator,
            licence,
        } => {
            out.push(1);
            out.extend_from_slice(&sha256.0);
            write_str(out, locator.as_str())?;
            write_licence_tier(out, licence)?;
        }
    }
    Ok(())
}

fn read_doc_ref(r: &mut Reader<'_>) -> Result<DocRef, Refusal> {
    match r.read_u8()? {
        0 => {
            let cas = r.read_digest()?;
            let locator = Url::parse(&r.read_string()?)
                .map_err(|_| refusal_218("claim.codec.doc_locator"))?;
            let licence = read_licence_tier(r)?;
            Ok(DocRef::Stored {
                cas,
                locator,
                licence,
            })
        }
        1 => {
            let sha256 = r.read_sha256()?;
            let locator = Url::parse(&r.read_string()?)
                .map_err(|_| refusal_218("claim.codec.doc_locator"))?;
            let licence = read_licence_tier(r)?;
            Ok(DocRef::ReferenceOnly {
                sha256,
                locator,
                licence,
            })
        }
        _ => Err(refusal_218("claim.codec.doc_ref")),
    }
}

fn write_uu_term(out: &mut Vec<u8>, uu: &UuTerm) -> Result<(), Refusal> {
    match uu {
        UuTerm::RefClass { class, eps } => {
            out.push(0);
            write_key_str(out, class.as_str())?;
            write_ratio(out, *eps);
        }
        UuTerm::CatchAll { h0 } => {
            out.push(1);
            write_ratio(out, *h0);
        }
        UuTerm::FlipMargin(fm) => {
            out.push(2);
            write_digest(out, fm.decision());
            write_exact_qty(out, fm.margin());
            match fm.bound() {
                FlipBound::Unbounded => out.push(0),
                FlipBound::Bounded { ceiling, source } => {
                    out.push(1);
                    write_exact_qty(out, *ceiling);
                    write_doc_ref(out, source)?;
                }
                FlipBound::Joint { proof } => {
                    out.push(2);
                    write_digest(out, *proof);
                }
            }
        }
        UuTerm::NotDecisionRelevant { why } => {
            out.push(3);
            write_digest(out, why.0);
        }
    }
    Ok(())
}

fn read_uu_term(r: &mut Reader<'_>) -> Result<UuTerm, Refusal> {
    match r.read_u8()? {
        0 => Ok(UuTerm::RefClass {
            class: RefClassId(r.read_key_string()?),
            eps: read_ratio(r)?,
        }),
        1 => Ok(UuTerm::CatchAll { h0: read_ratio(r)? }),
        2 => {
            let decision = r.read_digest()?;
            let margin = read_exact_qty(r)?;
            let bound = match r.read_u8()? {
                0 => FlipBound::Unbounded,
                1 => FlipBound::Bounded {
                    ceiling: read_exact_qty(r)?,
                    source: read_doc_ref(r)?,
                },
                2 => FlipBound::Joint {
                    proof: r.read_digest()?,
                },
                _ => return Err(refusal_218("claim.codec.flip_bound")),
            };
            Ok(UuTerm::FlipMargin(FlipMargin::new(decision, margin, bound)))
        }
        3 => Ok(UuTerm::NotDecisionRelevant {
            why: JustificationId(r.read_digest()?),
        }),
        _ => Err(refusal_218("claim.codec.uu_term")),
    }
}

// ------------------------------------------------------------------------------------------------
// ValidityBox, ProvenanceNode, Label, Principal, TemporalStamp, DeterminismClass
// ------------------------------------------------------------------------------------------------

fn write_validity_box(out: &mut Vec<u8>, v: &ValidityBox) -> Result<(), Refusal> {
    write_len(out, v.axes().len())?;
    for (axis, bound) in v.axes() {
        match axis {
            AxisKey::Measurand(m) => {
                out.push(0);
                write_measurand_id(out, m)?;
            }
            AxisKey::Code(c) => {
                out.push(1);
                write_key_str(out, c.as_str())?;
            }
        }
        match bound {
            AxisBound::Range { lo, hi } => {
                out.push(0);
                write_exact_qty(out, *lo);
                write_exact_qty(out, *hi);
            }
            AxisBound::Codes(codes) => {
                out.push(1);
                write_set(out, codes, |o, c| write_key_str(o, c.as_str()))?;
            }
        }
    }
    Ok(())
}

fn read_validity_box(r: &mut Reader<'_>) -> Result<ValidityBox, Refusal> {
    let count = r.read_count(10)?;
    let mut axes = Vec::with_capacity(count);
    for _ in 0..count {
        let axis = match r.read_u8()? {
            0 => AxisKey::Measurand(read_measurand_id(r)?),
            1 => AxisKey::Code(CodeClassId(r.read_key_string()?)),
            _ => return Err(refusal_218("claim.codec.axis_key")),
        };
        if let Some((prev, _)) = axes.last()
            && *prev >= axis
        {
            return Err(refusal_218("claim.codec.validity_box_order"));
        }
        let bound = match r.read_u8()? {
            0 => AxisBound::Range {
                lo: read_exact_qty(r)?,
                hi: read_exact_qty(r)?,
            },
            1 => AxisBound::Codes(read_ordered_set(r, 4, |rd| {
                Ok(CodeId(rd.read_key_string()?))
            })?),
            _ => return Err(refusal_218("claim.codec.axis_bound")),
        };
        axes.push((axis, bound));
    }
    ValidityBox::new(axes).map_err(|_| refusal_218("claim.codec.validity_box"))
}

fn write_provenance_node(out: &mut Vec<u8>, p: &ProvenanceNode) -> Result<(), Refusal> {
    let edges = p.inline_edges();
    if edges.len() > INLINE_EDGE_LIMIT || (p.cas_edges().is_some() && !edges.is_empty()) {
        return Err(refusal_218("claim.codec.provenance_shape"));
    }
    write_len(out, edges.len())?;
    for (i, e) in edges.iter().enumerate() {
        let raw = e.encode();
        if i > 0 && edges[i - 1].encode() >= raw {
            return Err(refusal_218("claim.codec.provenance_edge_order"));
        }
        out.extend_from_slice(&raw);
    }
    write_option(out, p.cas_edges().as_ref(), |o, d| {
        write_digest(o, *d);
        Ok(())
    })?;
    write_digest(out, p.transform());
    write_len(out, p.human_acts().len())?;
    for h in p.human_acts() {
        write_digest(out, h.0);
    }
    write_len(out, p.docs().len())?;
    for doc in p.docs() {
        write_doc_ref(out, doc)?;
    }
    Ok(())
}

fn read_provenance_node(r: &mut Reader<'_>) -> Result<ProvenanceNode, Refusal> {
    let edge_count = r.read_count(EDGE_BYTES)?;
    if edge_count > INLINE_EDGE_LIMIT {
        return Err(refusal_218("claim.codec.provenance_inline_limit"));
    }
    let mut edges = Vec::with_capacity(edge_count);
    let mut prev_raw: Option<[u8; EDGE_BYTES]> = None;
    for _ in 0..edge_count {
        let raw = r.read_fixed::<EDGE_BYTES>()?;
        let edge = ProvenanceEdge::decode(&raw).map_err(|e| e.to_refusal())?;
        if let Some(prev) = prev_raw
            && prev >= raw
        {
            return Err(refusal_218("claim.codec.provenance_edge_order"));
        }
        prev_raw = Some(raw);
        edges.push(edge);
    }
    let cas_edges = read_option(r, Reader::read_digest)?;
    let transform = r.read_digest()?;
    let ha_count = r.read_count(32)?;
    let mut human_acts = Vec::with_capacity(ha_count);
    for _ in 0..ha_count {
        human_acts.push(HumanActId(r.read_digest()?));
    }
    let doc_count = r.read_count(38)?;
    let mut docs = Vec::with_capacity(doc_count);
    for _ in 0..doc_count {
        docs.push(read_doc_ref(r)?);
    }
    ProvenanceNode::from_decoded_parts(edges, cas_edges, transform, human_acts, docs)
        .map_err(|e| e.to_refusal())
}

fn write_licence_tier_key(out: &mut Vec<u8>, k: LicenceTierKey) {
    out.push(match k {
        LicenceTierKey::T1 => 0,
        LicenceTierKey::T2 => 1,
        LicenceTierKey::T3 => 2,
        LicenceTierKey::T4 => 3,
    });
}

fn read_licence_tier_key(r: &mut Reader<'_>) -> Result<LicenceTierKey, Refusal> {
    match r.read_u8()? {
        0 => Ok(LicenceTierKey::T1),
        1 => Ok(LicenceTierKey::T2),
        2 => Ok(LicenceTierKey::T3),
        3 => Ok(LicenceTierKey::T4),
        _ => Err(refusal_218("claim.codec.licence_tier_key")),
    }
}

fn write_allowed_use(out: &mut Vec<u8>, u: AllowedUse) {
    out.push(match u {
        AllowedUse::Ingest => 0,
        AllowedUse::Fit => 1,
        AllowedUse::Derive => 2,
        AllowedUse::PublicRelease => 3,
        AllowedUse::RawRedistribute => 4,
    });
}

fn read_allowed_use(r: &mut Reader<'_>) -> Result<AllowedUse, Refusal> {
    match r.read_u8()? {
        0 => Ok(AllowedUse::Ingest),
        1 => Ok(AllowedUse::Fit),
        2 => Ok(AllowedUse::Derive),
        3 => Ok(AllowedUse::PublicRelease),
        4 => Ok(AllowedUse::RawRedistribute),
        _ => Err(refusal_218("claim.codec.allowed_use")),
    }
}

fn write_label(out: &mut Vec<u8>, l: &Label) -> Result<(), Refusal> {
    out.push(match l.tier {
        LabelTier::Public => 0,
        LabelTier::Internal => 1,
        LabelTier::Venture => 2,
        LabelTier::Mnpi => 3,
    });
    write_set(out, &l.tenants, |o, t| write_slug_str(o, t.as_str()))?;
    write_set(out, &l.funds, |o, f| write_key_str(o, f.as_str()))?;
    write_set(out, &l.walls, |o, w| write_key_str(o, w.as_str()))?;
    write_set(out, &l.ndas, |o, n| {
        write_digest(o, n.0);
        Ok(())
    })?;
    // LicenceSet
    write_set(out, &l.licences.tiers, |o, k| {
        write_licence_tier_key(o, *k);
        Ok(())
    })?;
    write_len(out, l.licences.sources.len())?;
    for (k, ob) in &l.licences.sources {
        write_str(out, k)?;
        out.extend_from_slice(&ob.terms_sha256.0);
        write_str(out, &ob.terms_version)?;
        write_licence_tier_key(out, ob.tier);
        write_set(out, &ob.uses, |o, u| {
            write_allowed_use(o, *u);
            Ok(())
        })?;
        write_option(out, ob.isolation.as_ref(), |o, (b, max)| {
            write_isolation_boundary(o, *b);
            o.extend_from_slice(&(*max as u64).to_le_bytes());
            Ok(())
        })?;
        write_option(out, ob.notice.as_ref(), |o, n| {
            write_str(o, &n.source_id)?;
            write_str(o, &n.licence_id)?;
            write_str(o, &n.text)?;
            write_option(o, n.change_note.as_ref(), |o2, cn| write_str(o2, cn))
        })?;
        write_option(out, ob.entitlement.as_ref(), |o, d| {
            write_digest(o, *d);
            Ok(())
        })?;
        write_len(out, ob.lineage.len())?;
        for s in &ob.lineage {
            write_str(out, s)?;
        }
    }
    // OcapEntry set
    write_set(out, &l.ocap, |o, entry| {
        write_key_str(o, entry.nation.as_str())?;
        write_option(o, entry.agreement.as_ref(), |o2, d| {
            write_digest(o2, *d);
            Ok(())
        })?;
        match &entry.mode {
            PossessionMode::Custodial => o.push(0),
            PossessionMode::ReferenceOnly { hash, locator } => {
                o.push(1);
                write_digest(o, *hash);
                write_str(o, locator)?;
            }
        }
        write_len(o, entry.scope.units.len())?;
        for u in &entry.scope.units {
            o.extend_from_slice(&u.0.to_le_bytes());
        }
        write_len(o, entry.scope.tracts.len())?;
        for t in &entry.scope.tracts {
            write_key_str(o, t.as_str())?;
        }
        write_option(o, entry.scope.basket.as_ref(), |o2, b| {
            write_key_str(o2, b.as_str())
        })?;
        write_set(o, &entry.rights, |o2, r| write_str(o2, r))
    })?;
    // basket_sides set
    write_set(out, &l.basket_sides, |o, (b, side)| {
        write_key_str(o, b.as_str())?;
        o.push(match side {
            BasketSide::Buy => 0,
            BasketSide::Sell => 1,
        });
        Ok(())
    })?;
    // statutory set
    write_set(out, &l.statutory, |o, flag| {
        o.push(match flag {
            StatutoryFlag::FiaTpoProtected => 0,
            StatutoryFlag::ParcelPiiStripped => 1,
            StatutoryFlag::RealEntityAnalog => 2,
        });
        Ok(())
    })
}

fn read_label(r: &mut Reader<'_>) -> Result<Label, Refusal> {
    let tier = match r.read_u8()? {
        0 => LabelTier::Public,
        1 => LabelTier::Internal,
        2 => LabelTier::Venture,
        3 => LabelTier::Mnpi,
        _ => return Err(refusal_218("claim.codec.label_tier")),
    };
    let tenants = read_ordered_set(r, 4, |rd| Ok(TenantId(rd.read_slug_string()?)))?;
    let funds = read_ordered_set(r, 4, |rd| Ok(FundId(rd.read_key_string()?)))?;
    let walls = read_ordered_set(r, 4, |rd| Ok(WallId(rd.read_key_string()?)))?;
    let ndas = read_ordered_set(r, 32, |rd| Ok(NdaId(rd.read_digest()?)))?;
    let licence_tiers = read_ordered_set(r, 1, read_licence_tier_key)?;
    let source_count = r.read_count(52)?;
    let mut sources = BTreeMap::new();
    for _ in 0..source_count {
        let key = r.read_string()?;
        if let Some((last_key, _)) = sources.last_key_value()
            && *last_key >= key
        {
            return Err(refusal_218("claim.codec.licence_sources_order"));
        }
        let terms_sha256 = r.read_sha256()?;
        let terms_version = r.read_string()?;
        let ob_tier = read_licence_tier_key(r)?;
        let uses = read_ordered_set(r, 1, read_allowed_use)?;
        let isolation = read_option(r, |rd| {
            let b = read_isolation_boundary(rd)?;
            let max = usize::try_from(rd.read_u64()?)
                .map_err(|_| refusal_218("claim.codec.isolation_max"))?;
            Ok((b, max))
        })?;
        let notice = read_option(r, |rd| {
            Ok(NoticeEntry {
                source_id: rd.read_string()?,
                licence_id: rd.read_string()?,
                text: rd.read_string()?,
                change_note: read_option(rd, Reader::read_string)?,
            })
        })?;
        let entitlement = read_option(r, Reader::read_digest)?;
        let lin_count = r.read_count(4)?;
        let mut lineage = Vec::with_capacity(lin_count);
        for _ in 0..lin_count {
            lineage.push(r.read_string()?);
        }
        sources.insert(
            key,
            SourceObligation {
                terms_sha256,
                terms_version,
                tier: ob_tier,
                uses,
                isolation,
                notice,
                entitlement,
                lineage,
            },
        );
    }
    let ocap = read_ordered_set(r, 19, |rd| {
        let nation = NationId(rd.read_key_string()?);
        let agreement = read_option(rd, Reader::read_digest)?;
        let mode = match rd.read_u8()? {
            0 => PossessionMode::Custodial,
            1 => PossessionMode::ReferenceOnly {
                hash: rd.read_digest()?,
                locator: rd.read_string()?,
            },
            _ => return Err(refusal_218("claim.codec.possession_mode")),
        };
        let u_count = rd.read_count(4)?;
        let mut units = Vec::with_capacity(u_count);
        for _ in 0..u_count {
            units.push(UnitId(rd.read_u32()?));
        }
        let t_count = rd.read_count(4)?;
        let mut tracts = Vec::with_capacity(t_count);
        for _ in 0..t_count {
            tracts.push(TractId(rd.read_key_string()?));
        }
        let basket = read_option(rd, |rd2| Ok(BasketId(rd2.read_key_string()?)))?;
        let rights = read_ordered_set(rd, 4, Reader::read_string)?;
        Ok(OcapEntry {
            nation,
            agreement,
            mode,
            scope: SubjectScope {
                units,
                tracts,
                basket,
            },
            rights,
        })
    })?;
    let basket_sides = read_ordered_set(r, 5, |rd| {
        let b = BasketId(rd.read_key_string()?);
        let side = match rd.read_u8()? {
            0 => BasketSide::Buy,
            1 => BasketSide::Sell,
            _ => return Err(refusal_218("claim.codec.basket_side")),
        };
        Ok((b, side))
    })?;
    let statutory = read_ordered_set(r, 1, |rd| match rd.read_u8()? {
        0 => Ok(StatutoryFlag::FiaTpoProtected),
        1 => Ok(StatutoryFlag::ParcelPiiStripped),
        2 => Ok(StatutoryFlag::RealEntityAnalog),
        _ => Err(refusal_218("claim.codec.statutory_flag")),
    })?;
    Ok(Label {
        tier,
        tenants,
        funds,
        walls,
        ndas,
        licences: LicenceSet {
            tiers: licence_tiers,
            sources,
        },
        ocap,
        basket_sides,
        statutory,
    })
}

fn write_principal(out: &mut Vec<u8>, p: &Principal) -> Result<(), Refusal> {
    match p {
        Principal::Model { id, version } => {
            out.push(0);
            write_key_str(out, id.as_str())?;
            out.extend_from_slice(&version.major.to_le_bytes());
            out.extend_from_slice(&version.minor.to_le_bytes());
            out.extend_from_slice(&version.patch.to_le_bytes());
        }
        Principal::Agent {
            program,
            model,
            version,
            session,
        } => {
            out.push(1);
            write_str(out, program)?;
            write_str(out, model)?;
            write_str(out, version)?;
            write_key_str(out, session.as_str())?;
        }
        Principal::Human { person, role } => {
            out.push(2);
            write_key_str(out, person.as_str())?;
            write_key_str(out, role.as_str())?;
        }
        Principal::Reference {
            institution,
            series,
        } => {
            out.push(3);
            write_key_str(out, institution.as_str())?;
            write_key_str(out, series.as_str())?;
        }
        Principal::Baseline { id } => {
            out.push(4);
            write_key_str(out, id.as_str())?;
        }
    }
    Ok(())
}

fn read_principal(r: &mut Reader<'_>) -> Result<Principal, Refusal> {
    match r.read_u8()? {
        0 => Ok(Principal::Model {
            id: ModelId(r.read_key_string()?),
            version: SemVer {
                major: r.read_u16()?,
                minor: r.read_u16()?,
                patch: r.read_u16()?,
            },
        }),
        1 => Ok(Principal::Agent {
            program: r.read_string()?,
            model: r.read_string()?,
            version: r.read_string()?,
            session: SessionId(r.read_key_string()?),
        }),
        2 => Ok(Principal::Human {
            person: PersonId(r.read_key_string()?),
            role: RoleId(r.read_key_string()?),
        }),
        3 => Ok(Principal::Reference {
            institution: InstitutionId(r.read_key_string()?),
            series: SeriesId(r.read_key_string()?),
        }),
        4 => Ok(Principal::Baseline {
            id: BaselineId(r.read_key_string()?),
        }),
        _ => Err(refusal_218("claim.codec.principal")),
    }
}

fn write_time_bounds(out: &mut Vec<u8>, b: &TimeBounds) -> Result<(), Refusal> {
    if b.lo > b.hi {
        return Err(refusal_218("claim.codec.time_bounds"));
    }
    write_forest_time(out, b.lo);
    write_forest_time(out, b.hi);
    out.push(match b.evidence.source {
        TimeSource::HostClock => 0,
        TimeSource::Witness => 1,
        TimeSource::Publisher => 2,
        TimeSource::Mirror => 3,
    });
    write_option(out, b.evidence.receipt.as_ref(), |o, d| {
        write_digest(o, *d);
        Ok(())
    })
}

fn read_time_bounds(r: &mut Reader<'_>) -> Result<TimeBounds, Refusal> {
    let lo = read_forest_time(r)?;
    let hi = read_forest_time(r)?;
    let source = match r.read_u8()? {
        0 => TimeSource::HostClock,
        1 => TimeSource::Witness,
        2 => TimeSource::Publisher,
        3 => TimeSource::Mirror,
        _ => return Err(refusal_218("claim.codec.time_source")),
    };
    let receipt = read_option(r, Reader::read_digest)?;
    TimeBounds::new(lo, hi, TimeEvidence { source, receipt })
        .map_err(|_| refusal_218("claim.codec.time_bounds"))
}

fn write_temporal_stamp(out: &mut Vec<u8>, ts: &TemporalStamp) -> Result<(), Refusal> {
    write_forest_time(out, *ts.valid.lo());
    write_forest_time(out, *ts.valid.hi());
    write_option(out, ts.collected.as_ref(), |o, t| {
        write_forest_time(o, *t);
        Ok(())
    })?;
    write_time_bounds(out, &ts.available)?;
    out.extend_from_slice(&ts.recorded.cell.get().to_le_bytes());
    out.extend_from_slice(&ts.recorded.seq.to_le_bytes());
    write_time_bounds(out, &ts.recorded.at)?;
    write_option(out, ts.vintage.as_ref(), |o, v| {
        write_key_str(o, v.source.as_str())?;
        write_key_str(o, &v.tag)
    })
}

fn read_temporal_stamp(r: &mut Reader<'_>) -> Result<TemporalStamp, Refusal> {
    let valid_lo = read_forest_time(r)?;
    let valid_hi = read_forest_time(r)?;
    let valid = Interval::new(valid_lo, valid_hi)
        .map_err(|_| refusal_218("claim.codec.valid_interval"))?;
    let collected = read_option(r, read_forest_time)?;
    let available = read_time_bounds(r)?;
    let cell = LedgerCell::new(r.read_u16()?).map_err(|_| refusal_218("claim.codec.ledger_cell"))?;
    let seq = r.read_u64()?;
    let at = read_time_bounds(r)?;
    let vintage = read_option(r, |rd| {
        Ok(VintageRef {
            source: SourceId(rd.read_key_string()?),
            tag: rd.read_key_string()?,
        })
    })?;
    Ok(TemporalStamp {
        valid,
        collected,
        available,
        recorded: RecordRef { cell, seq, at },
        vintage,
    })
}

fn write_determinism(out: &mut Vec<u8>, d: DeterminismClass) {
    out.push(match d {
        DeterminismClass::Exact => 0,
        DeterminismClass::BitwisePortable => 1,
        DeterminismClass::DeterministicPerIsa => 2,
        DeterminismClass::ThreadVariant => 3,
    });
}

fn read_determinism(r: &mut Reader<'_>) -> Result<DeterminismClass, Refusal> {
    match r.read_u8()? {
        0 => Ok(DeterminismClass::Exact),
        1 => Ok(DeterminismClass::BitwisePortable),
        2 => Ok(DeterminismClass::DeterministicPerIsa),
        3 => Ok(DeterminismClass::ThreadVariant),
        _ => Err(refusal_218("claim.codec.determinism")),
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod props;

#[cfg(test)]
mod fuzzish;
