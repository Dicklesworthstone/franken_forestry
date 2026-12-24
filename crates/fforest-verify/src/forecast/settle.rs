//! §10.6 cohort scorer, frozen `UpdateUnit` partitioner, `FMT-SETTLE-2` writer/decoder,
//! and `FMT-SETTLE-1` v1 legacy decoder (`BD-285`, `B3D-WP-08-01`, `B3D-WP-08-21`,
//! `B3D-WP-08-22`, `B3D-WP-08-23`, `B3D-WP-08-24`, `B3D-WP-08-29`, `B3D-WP-08-34`,
//! `B3D-WP-08-36`, `B3D-WP-08-38`, `B3D-WP-08-51`, `B3D-WP-08-52`, `B3D-WP-08-53`).
//!
//! Pure K4 kernel: `std`, `fforest_core`, `fforest_claim`, `crate::scores`, `crate::monitors`,
//! and `crate::forecast` only. Zero ledger, zero clocks, zero I/O, and zero bare `f64`
//! parameters in `pub fn` (`INV-CX-1`, `INV-UNIT-1`).
//!
//! Calls BD-273 `RaceRoster` and BD-274 `PairwiseRace`/`BlockRoster`/`BlockPair` directly —
//! never re-implements the `-1` race missing rule or `0/0` `BlockPair` missing rule.

use crate::forecast::investigation::MonitorKey;
use crate::forecast::record::{RegistrationRule, V1AuthorSegmentBody};
use crate::forecast::resolution::SnapshotView;
use crate::forecast::rules::{RuleWording, rule_wording};
use crate::forecast::study::{StudyRecord, UpdateDesign};
use crate::forecast::{
    LegacyAuthorSegment, PoolingMember, SegmentKey, StoredSegment, check_homogeneous_segment_pool,
};
use crate::monitors::forestry::{
    BlockObservation, BlockPair, BlockRoster, MonitorError, NullBasis, PairwiseRace, PathValidity,
};
use crate::monitors::seqpit::{
    DiagnosticCusum, PitObs, PitSlot, PitValue, ResolutionOrder, SequentialPit, UpdateUnit,
};
use crate::scores::{
    AuctionForecast, AuctionObservation, AuctionStatus, FiniteLaw, IntervalForecast, PriceNorm,
    PriceObservation, RaceEstimand, RaceObservation, RaceRoster, ScoreDomain, ScoreOutcome,
    ScoringRule, Span, StatusLaw, brier,
};
use fforest_claim::claim::representation::Representation;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{ClaimId, Digest32, ForecastId, LaneId, QuestionId, StudyId};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_110, REF_218, REF_226, REF_231, REF_239, Refusal};
use fforest_core::time::{ForestTime, TimeBounds};
use fforest_core::units::{DistSpec, Interval, Ratio};
use std::collections::{BTreeMap, BTreeSet};

/// BLAKE3 derive_key context for `FMT-SETTLE-2` v2 settlement receipts (§10.6).
pub const FORMAT_SETTLE_V2: &str = "FMT-SETTLE-2";
/// BLAKE3 derive_key context for `FMT-SETTLE-1` v1 legacy receipts (§10.6, decode-only).
pub const FORMAT_SETTLE_V1: &str = "FMT-SETTLE-1";
/// BLAKE3 derive_key context for the raw-ID roster digest (`B3D-WP-08-52`).
pub const FORMAT_SETTLE_ROSTER: &str = "FMT-SETTLE-1/roster";
/// BLAKE3 derive_key context for `RankAudit.monitor` (`B3D-WP-08-29`).
pub const FORMAT_RANKAUDIT_MONITOR: &str = "FMT-RANKAUDIT-1/monitor";

const RATIO_SCALE: i64 = 1_000_000_000;

fn r110(loc: &str) -> Refusal {
    Refusal::at(REF_110, loc).expect("owned refusal 110")
}

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn r226(loc: &str) -> Refusal {
    Refusal::at(REF_226, loc).expect("owned refusal 226")
}

fn r231(loc: &str) -> Refusal {
    Refusal::at(REF_231, loc).expect("owned refusal 231")
}

fn r239(loc: &str) -> Refusal {
    Refusal::at(REF_239, loc).expect("owned refusal 239")
}

/// §10.6 explicit due-slot outcome state preserved on every `SettlementReceipt`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SlotState {
    Resolved { resolution: ClaimId },
    Missing,
    Void,
    Redacted,
}

/// §10.6 `FMT-SETTLE-2` v2 settlement receipt (`B3D-WP-08-52`).
///
/// Writers emit ONLY v2 (`version == 2`); `FMT-SETTLE-1` is decode-only (`B3D-WP-08-53`).
#[derive(Clone, Debug, PartialEq)]
pub struct SettlementReceipt {
    pub version: u16,
    pub study: StudyId,
    pub lane: LaneId,
    pub segment: SegmentKey,
    pub unit: UpdateUnit,
    pub roster: Digest32,
    pub slots: Vec<(ForecastId, SlotState)>,
    pub missing: u32,
    /// Descriptive weighted mean of raw `d_i = S(B_i, y) - S(F_i, y)` (missing = `-s_i`).
    pub d_mean: f64,
    /// Normalized race observation `x = (1 + weighted_mean(d_i / s_i)) / 2` in `[0, 1]`.
    pub x: f64,
    /// Predictable stake `lambda` used by the Race e-process on this unit (`0.0` on unit 0).
    pub lambda: f64,
    /// Race e-process cumulative `log_e` after this unit (`0.0` on unit 0).
    pub log_e: f64,
    /// Per-monitor `(MonitorKey, log_e)` sorted by canonical P-8 bytes of `MonitorKey`.
    pub monitors: Vec<(MonitorKey, f64)>,
}

/// Decoded `FMT-SETTLE-1` v1 legacy receipt preserved for historical verification without
/// rewriting (`ADR-LEDGER-03`, `B3D-WP-08-36`, `B3D-WP-08-52`, `B3D-WP-08-53`).
#[derive(Clone, Debug, PartialEq)]
pub struct LegacySettlementReceipt {
    pub version: u16,
    pub study: StudyId,
    pub lane: LaneId,
    pub legacy_segment: LegacyAuthorSegment,
    pub raw_v1_segment: V1AuthorSegmentBody,
    pub unit: UpdateUnit,
    pub roster: Digest32,
    pub slots: Vec<(ForecastId, SlotState)>,
    pub missing: u32,
    pub d_mean: f64,
    pub x: f64,
    pub lambda: f64,
    pub log_e: f64,
    pub monitors: Vec<(Value, f64)>,
}

/// Version-discriminated settlement decoded from wire bytes (`FMT-SETTLE-2` or `FMT-SETTLE-1`).
#[derive(Clone, Debug, PartialEq)]
pub enum DecodedSettlement {
    V2(SettlementReceipt),
    V1(LegacySettlementReceipt),
}

impl DecodedSettlement {
    /// Convert to [`StoredSegment`] for BD-280 `check_homogeneous_segment_pool` (`229` on v1).
    pub fn stored_segment(&self) -> StoredSegment {
        match self {
            Self::V2(r) => StoredSegment::V2(r.segment.clone()),
            Self::V1(r) => StoredSegment::LegacyV1(r.legacy_segment),
        }
    }

    /// Recompute the exact version-matched digest (`FMT-SETTLE-2` for v2, `FMT-SETTLE-1` for v1).
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        match self {
            Self::V2(r) => receipt_digest(r),
            Self::V1(r) => legacy_v1_digest(r),
        }
    }
}

/// Check that a pool of decoded settlements contains ONLY homogeneous v2 segments (any v1
/// `LegacyAuthorSegment` or mixed segment refuses `FFOREST-REF-229`, exit 3).
pub fn check_settlement_pool(items: &[(Digest32, &DecodedSettlement)]) -> Result<Option<SegmentKey>, Refusal> {
    let members: Vec<PoolingMember> = items
        .iter()
        .map(|(rec, s)| PoolingMember {
            record: *rec,
            segment: s.stored_segment(),
        })
        .collect();
    check_homogeneous_segment_pool(&members).map(|v| v.into_iter().next())
}

/// Compute `roster = BLAKE3 derive_key("FMT-SETTLE-1/roster")` over concatenated raw 32-byte
/// `ForecastId`s in slot order (`B3D-WP-08-52`).
pub fn roster_digest(ids: &[ForecastId]) -> Digest32 {
    let mut buf = Vec::with_capacity(ids.len() * 32);
    for id in ids {
        buf.extend_from_slice(&id.0.0);
    }
    Digest32::derive(FORMAT_SETTLE_ROSTER, &buf)
}

/// Compute `RankAudit.monitor = BLAKE3 derive_key("FMT-RANKAUDIT-1/monitor")` over the
/// canonical P-8 bytes of a `MonitorKey` (`B3D-WP-08-29`).
pub fn rank_audit_monitor(key: &MonitorKey) -> Result<Digest32, Refusal> {
    let bytes = canonical::encode(&key.to_value()).map_err(|_| r218("forecast.settle.rank_monitor"))?;
    Ok(Digest32::derive(FORMAT_RANKAUDIT_MONITOR, &bytes))
}

fn slot_to_value(fid: ForecastId, state: SlotState) -> Value {
    match state {
        SlotState::Resolved { resolution } => obj([
            ("forecast", fid.to_value()),
            ("kind", Value::str("resolved")),
            ("resolution", resolution.to_value()),
        ]),
        SlotState::Missing => obj([
            ("forecast", fid.to_value()),
            ("kind", Value::str("missing")),
        ]),
        SlotState::Void => obj([
            ("forecast", fid.to_value()),
            ("kind", Value::str("void")),
        ]),
        SlotState::Redacted => obj([
            ("forecast", fid.to_value()),
            ("kind", Value::str("redacted")),
        ]),
    }
}

fn slot_from_value(v: &Value) -> Result<(ForecastId, SlotState), CanonicalError> {
    let kind = v
        .get("kind")
        .and_then(Value::as_str)
        .ok_or_else(|| CanonicalError::new(0, "slot requires kind"))?;
    match kind {
        "resolved" => {
            require_fields(v, &["forecast", "kind", "resolution"])?;
            Ok((
                ForecastId::from_value(v.get("forecast").expect("checked"))?,
                SlotState::Resolved {
                    resolution: ClaimId::from_value(v.get("resolution").expect("checked"))?,
                },
            ))
        }
        "missing" => {
            require_fields(v, &["forecast", "kind"])?;
            Ok((
                ForecastId::from_value(v.get("forecast").expect("checked"))?,
                SlotState::Missing,
            ))
        }
        "void" => {
            require_fields(v, &["forecast", "kind"])?;
            Ok((
                ForecastId::from_value(v.get("forecast").expect("checked"))?,
                SlotState::Void,
            ))
        }
        "redacted" => {
            require_fields(v, &["forecast", "kind"])?;
            Ok((
                ForecastId::from_value(v.get("forecast").expect("checked"))?,
                SlotState::Redacted,
            ))
        }
        _ => Err(CanonicalError::new(0, "unknown slot kind")),
    }
}

fn sort_and_dedup_monitors(
    monitors: &[(MonitorKey, f64)],
) -> Result<Vec<(Vec<u8>, MonitorKey, f64)>, Refusal> {
    let mut keyed = Vec::with_capacity(monitors.len());
    for (mk, log_e) in monitors {
        if !log_e.is_finite() {
            return Err(r218("forecast.settle.monitor_nonfinite"));
        }
        let kb = canonical::encode(&mk.to_value()).map_err(|_| r218("forecast.settle.mk_enc"))?;
        keyed.push((kb, mk.clone(), *log_e));
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    if keyed.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(r218("forecast.settle.duplicate_monitor_key"));
    }
    Ok(keyed)
}

fn canonical_v2_value(r: &SettlementReceipt) -> Result<Value, Refusal> {
    if r.version != 2 {
        return Err(r218("forecast.settle.v2_version"));
    }
    if r.slots.is_empty() {
        return Err(r218("forecast.settle.empty_slots"));
    }
    if r.slots.windows(2).any(|w| w[0].0 >= w[1].0) {
        return Err(r218("forecast.settle.slots_not_sorted_unique"));
    }
    let ids: Vec<ForecastId> = r.slots.iter().map(|(id, _)| *id).collect();
    if r.roster != roster_digest(&ids) {
        return Err(r218("forecast.settle.roster_mismatch"));
    }
    let missing_count = r
        .slots
        .iter()
        .filter(|(_, s)| *s == SlotState::Missing)
        .count() as u32;
    if r.missing != missing_count {
        return Err(r218("forecast.settle.missing_count_mismatch"));
    }
    if !r.d_mean.is_finite() || !r.x.is_finite() || !r.lambda.is_finite() || !r.log_e.is_finite() {
        return Err(r218("forecast.settle.nonfinite_scalar"));
    }
    let sorted_mons = sort_and_dedup_monitors(&r.monitors)?;
    let mons_val = Value::Array(
        sorted_mons
            .into_iter()
            .map(|(_, mk, le)| Value::Array(vec![mk.to_value(), le.to_value()]))
            .collect(),
    );
    let slots_val = Value::Array(
        r.slots
            .iter()
            .map(|(fid, st)| slot_to_value(*fid, *st))
            .collect(),
    );
    Ok(obj([
        ("d_mean", r.d_mean.to_value()),
        ("lambda", r.lambda.to_value()),
        ("lane", r.lane.to_value()),
        ("log_e", r.log_e.to_value()),
        ("missing", r.missing.to_value()),
        ("monitors", mons_val),
        ("roster", r.roster.to_value()),
        ("segment", r.segment.to_value()),
        ("slots", slots_val),
        ("study", r.study.to_value()),
        ("unit", r.unit.to_value()),
        ("version", r.version.to_value()),
        ("x", r.x.to_value()),
    ]))
}

/// Encode a `FMT-SETTLE-2` v2 receipt into canonical P-8 bytes (`B3D-WP-08-52`).
/// Refuses `218` on duplicate `MonitorKey`, unsorted slots, roster mismatch, or non-finite values.
pub fn encode_v2(r: &SettlementReceipt) -> Result<Vec<u8>, Refusal> {
    let val = canonical_v2_value(r)?;
    canonical::encode(&val).map_err(|_| r218("forecast.settle.encode_v2"))
}

/// Compute the `FMT-SETTLE-2` digest (`derive_key("FMT-SETTLE-2")`) over canonical P-8 bytes.
pub fn receipt_digest(r: &SettlementReceipt) -> Result<Digest32, Refusal> {
    let bytes = encode_v2(r)?;
    Ok(Digest32::derive(FORMAT_SETTLE_V2, &bytes))
}

/// Re-encode a decoded `FMT-SETTLE-1` v1 legacy receipt to its exact v1 bytes (never upgrades to v2).
pub fn encode_v1_preserved(r: &LegacySettlementReceipt) -> Result<Vec<u8>, Refusal> {
    if r.version != 1 {
        return Err(r218("forecast.settle.v1_version"));
    }
    let mut keyed: Vec<(Vec<u8>, Value, f64)> = Vec::with_capacity(r.monitors.len());
    for (mk, le) in &r.monitors {
        if !le.is_finite() {
            return Err(r218("forecast.settle.v1_nonfinite"));
        }
        let kb = canonical::encode(mk).map_err(|_| r218("forecast.settle.v1_mk_enc"))?;
        keyed.push((kb, mk.clone(), *le));
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    if keyed.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(r218("forecast.settle.v1_duplicate_monitor_key"));
    }
    let mons_val = Value::Array(
        keyed
            .into_iter()
            .map(|(_, mk, le)| Value::Array(vec![mk, le.to_value()]))
            .collect(),
    );
    let slots_val = Value::Array(
        r.slots
            .iter()
            .map(|(fid, st)| slot_to_value(*fid, *st))
            .collect(),
    );
    let val = obj([
        ("d_mean", r.d_mean.to_value()),
        ("lambda", r.lambda.to_value()),
        ("lane", r.lane.to_value()),
        ("log_e", r.log_e.to_value()),
        ("missing", r.missing.to_value()),
        ("monitors", mons_val),
        ("roster", r.roster.to_value()),
        ("segment", r.raw_v1_segment.to_value()),
        ("slots", slots_val),
        ("study", r.study.to_value()),
        ("unit", r.unit.to_value()),
        ("version", 1u16.to_value()),
        ("x", r.x.to_value()),
    ]);
    canonical::encode(&val).map_err(|_| r218("forecast.settle.encode_v1"))
}

/// Recompute the `FMT-SETTLE-1` v1 receipt digest (`derive_key("FMT-SETTLE-1")`).
pub fn legacy_v1_digest(r: &LegacySettlementReceipt) -> Result<Digest32, Refusal> {
    let bytes = encode_v1_preserved(r)?;
    Ok(Digest32::derive(FORMAT_SETTLE_V1, &bytes))
}

/// Decode a `FMT-SETTLE-2` (v2) or `FMT-SETTLE-1` (v1) receipt from P-8 bytes (`B3D-WP-08-52`).
///
/// - Shuffled `monitors` entries are accepted on decode and canonically sorted by `MonitorKey`
///   P-8 bytes so permutations hash identically; duplicate `MonitorKey`s refuse `218` (exit 8).
/// - Noncanonical JSON syntax or field ordering refuses `218` (exit 8).
pub fn decode(bytes: &[u8]) -> Result<DecodedSettlement, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| r218("forecast.settle.decode_json"))?;
    let canon_input = canonical::encode(&val).map_err(|_| r218("forecast.settle.recanon"))?;
    if canon_input != bytes {
        return Err(r218("forecast.settle.noncanonical"));
    }
    require_fields(
        &val,
        &[
            "d_mean", "lambda", "lane", "log_e", "missing", "monitors", "roster", "segment",
            "slots", "study", "unit", "version", "x",
        ],
    )
    .map_err(|_| r218("forecast.settle.fields"))?;

    let version = u16::from_value(val.get("version").expect("checked"))
        .map_err(|_| r218("forecast.settle.version"))?;
    let study = StudyId::from_value(val.get("study").expect("checked"))
        .map_err(|_| r218("forecast.settle.study"))?;
    let lane = LaneId::from_value(val.get("lane").expect("checked"))
        .map_err(|_| r218("forecast.settle.lane"))?;
    let unit = UpdateUnit::from_value(val.get("unit").expect("checked"))
        .map_err(|_| r218("forecast.settle.unit"))?;
    let roster = Digest32::from_value(val.get("roster").expect("checked"))
        .map_err(|_| r218("forecast.settle.roster"))?;
    let missing = u32::from_value(val.get("missing").expect("checked"))
        .map_err(|_| r218("forecast.settle.missing"))?;
    let d_mean = f64::from_value(val.get("d_mean").expect("checked"))
        .map_err(|_| r218("forecast.settle.d_mean"))?;
    let x = f64::from_value(val.get("x").expect("checked"))
        .map_err(|_| r218("forecast.settle.x"))?;
    let lambda = f64::from_value(val.get("lambda").expect("checked"))
        .map_err(|_| r218("forecast.settle.lambda"))?;
    let log_e = f64::from_value(val.get("log_e").expect("checked"))
        .map_err(|_| r218("forecast.settle.log_e"))?;

    let slots_arr = val
        .get("slots")
        .and_then(Value::as_array)
        .ok_or_else(|| r218("forecast.settle.slots_arr"))?;
    let mut slots = Vec::with_capacity(slots_arr.len());
    for item in slots_arr {
        slots.push(slot_from_value(item).map_err(|_| r218("forecast.settle.slot_item"))?);
    }

    let mons_arr = val
        .get("monitors")
        .and_then(Value::as_array)
        .ok_or_else(|| r218("forecast.settle.monitors_arr"))?;

    match version {
        2 => {
            let segment = SegmentKey::from_value(val.get("segment").expect("checked"))
                .map_err(|_| r218("forecast.settle.segment_v2"))?;
            let mut raw_mons = Vec::with_capacity(mons_arr.len());
            for item in mons_arr {
                let pair = item
                    .as_array()
                    .filter(|p| p.len() == 2)
                    .ok_or_else(|| r218("forecast.settle.monitor_pair"))?;
                let mk = MonitorKey::from_value(&pair[0])
                    .map_err(|_| r218("forecast.settle.monitor_key"))?;
                let le = f64::from_value(&pair[1])
                    .map_err(|_| r218("forecast.settle.monitor_loge"))?;
                raw_mons.push((mk, le));
            }
            let sorted = sort_and_dedup_monitors(&raw_mons)?;
            let monitors = sorted.into_iter().map(|(_, mk, le)| (mk, le)).collect();
            let rec = SettlementReceipt {
                version: 2,
                study,
                lane,
                segment,
                unit,
                roster,
                slots,
                missing,
                d_mean,
                x,
                lambda,
                log_e,
                monitors,
            };
            // Validate roster/slots/missing invariants via encode_v2.
            let _ = encode_v2(&rec)?;
            Ok(DecodedSettlement::V2(rec))
        }
        1 => {
            let v1_seg_val = val.get("segment").expect("checked");
            let raw_v1_segment = V1AuthorSegmentBody::from_value(v1_seg_val)
                .map_err(|_| r218("forecast.settle.segment_v1"))?;
            let legacy_segment = raw_v1_segment
                .to_legacy_segment()
                .map_err(|_| r218("forecast.settle.legacy_segment"))?;
            let mut keyed = Vec::with_capacity(mons_arr.len());
            for item in mons_arr {
                let pair = item
                    .as_array()
                    .filter(|p| p.len() == 2)
                    .ok_or_else(|| r218("forecast.settle.v1_monitor_pair"))?;
                let le = f64::from_value(&pair[1])
                    .map_err(|_| r218("forecast.settle.v1_monitor_loge"))?;
                if !le.is_finite() {
                    return Err(r218("forecast.settle.v1_monitor_nonfinite"));
                }
                let kb = canonical::encode(&pair[0])
                    .map_err(|_| r218("forecast.settle.v1_monitor_key"))?;
                keyed.push((kb, pair[0].clone(), le));
            }
            keyed.sort_by(|a, b| a.0.cmp(&b.0));
            if keyed.windows(2).any(|w| w[0].0 == w[1].0) {
                return Err(r218("forecast.settle.v1_duplicate_monitor_key"));
            }
            let monitors = keyed.into_iter().map(|(_, mk, le)| (mk, le)).collect();
            let rec = LegacySettlementReceipt {
                version: 1,
                study,
                lane,
                legacy_segment,
                raw_v1_segment,
                unit,
                roster,
                slots,
                missing,
                d_mean,
                x,
                lambda,
                log_e,
                monitors,
            };
            let _ = encode_v1_preserved(&rec)?;
            Ok(DecodedSettlement::V1(rec))
        }
        _ => Err(r218("forecast.settle.unknown_version")),
    }
}

// ------------------------------------------------------------------------------------------------
// Pure K4 Unit Partitioner (`partition`)
// ------------------------------------------------------------------------------------------------

/// Frozen K4 view of a committed `FMT-STUDY-1` study ready for partitioning and settlement.
#[derive(Clone, Debug, PartialEq)]
pub struct StudyView {
    pub record: StudyRecord,
    pub record_digest: Digest32,
    pub segment: SegmentKey,
    /// `(QuestionId, scored_candidate ForecastId, reference_baseline ForecastId)` in roster order.
    pub slots: Vec<(QuestionId, ForecastId, ForecastId)>,
    pub null: Digest32,
    pub null_basis: NullBasis,
    /// Width of `StudyRecord.domain`, or `None` when unbounded (`B3D-WP-08-23`).
    pub width: Option<f64>,
}

impl StudyView {
    /// True if this study's `SubQuarterSlice` design lacks a reviewed conditional-null basis
    /// and must remain diagnostic (any gate use refuses `226`).
    pub fn is_diagnostic_only(&self) -> bool {
        matches!(self.record.design, UpdateDesign::SubQuarterSlice { .. })
            && !matches!(
                self.null_basis,
                NullBasis::ConditionalMoments | NullBasis::RankExchangeability
            )
    }

    /// Enforce G-FCST-3 (`226`) if a diagnostic-only `SubQuarterSlice` study is offered to a gate.
    pub fn require_gate_admissible(&self) -> Result<(), Refusal> {
        if self.is_diagnostic_only() {
            return Err(r226("forecast.settle.subquarter_diagnostic_only"));
        }
        Ok(())
    }
}

/// Resolution snapshot binding used by [`partition`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuestionSnapshotLink {
    pub question: QuestionId,
    pub snapshot: SnapshotView,
}

/// Partition a frozen study's roster and eligible snapshots into dense zero-based [`UpdateUnit`]s
/// (`BD-285` Scope item 2, `B3D-WP-08-22`, `B3D-WP-08-51`).
///
/// - A snapshot is conclusively available by a cut iff `snapshot.published.hi < cut`.
/// - Eligible snapshots inside each unit are ordered by `(published.lo, SnapshotId)` and deduplicated.
/// - Any empty unit refuses `FFOREST-REF-218` (exit 8).
pub fn partition(
    def: &StudyView,
    snaps: &[QuestionSnapshotLink],
) -> Result<ResolutionOrder, Refusal> {
    def.record.validate()?;
    if def.record.roster.is_empty() {
        return Err(r218("forecast.settle.empty_roster"));
    }

    // Index earliest eligible snapshot per question (published.hi < roster_cut).
    let mut best_snap: BTreeMap<QuestionId, SnapshotView> = BTreeMap::new();
    for &(cut, qid) in &def.record.roster {
        let mut eligible: Vec<&SnapshotView> = snaps
            .iter()
            .filter(|s| s.question == qid && s.snapshot.published.hi < cut)
            .map(|s| &s.snapshot)
            .collect();
        eligible.sort_by(|a, b| a.published.lo.cmp(&b.published.lo).then_with(|| a.id.cmp(&b.id)));
        if let Some(first) = eligible.first() {
            best_snap.insert(qid, (*first).clone());
        }
    }

    // Build ordered items `(place_time, cut, QuestionId, Option<SnapshotView>)`.
    let mut items: Vec<(ForestTime, ForestTime, QuestionId, Option<SnapshotView>)> = def
        .record
        .roster
        .iter()
        .map(|&(cut, qid)| {
            let snap = best_snap.get(&qid).cloned();
            let place = snap.as_ref().map_or(cut, |s| s.published.lo);
            (place, cut, qid, snap)
        })
        .collect();
    items.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.2.cmp(&b.2)));

    let mut groups: Vec<(ForestTime, Vec<SnapshotView>)> = Vec::new();
    match def.record.design {
        UpdateDesign::QuarterMerge => {
            let mut by_q: BTreeMap<(i32, u8), (ForestTime, Vec<SnapshotView>)> = BTreeMap::new();
            for (place, cut, _, snap) in items {
                let (civil, _) = place.to_civil();
                let q = (civil.month() - 1) / 3 + 1;
                let entry = by_q.entry((civil.year(), q)).or_insert_with(|| (cut, Vec::new()));
                if cut > entry.0 {
                    entry.0 = cut;
                }
                if let Some(s) = snap {
                    entry.1.push(s);
                }
            }
            for (_, (cut, svec)) in by_q {
                groups.push((cut, svec));
            }
        }
        UpdateDesign::SubQuarterSlice { m_b } => {
            let chunk = usize::from(m_b);
            if chunk == 0 {
                return Err(r218("forecast.settle.zero_slice"));
            }
            for slice in items.chunks(chunk) {
                let cut = slice.iter().map(|it| it.1).max().expect("nonempty chunk");
                let svec: Vec<SnapshotView> = slice.iter().filter_map(|it| it.3.clone()).collect();
                groups.push((cut, svec));
            }
        }
        UpdateDesign::FixedEpisodePeriods => {
            let mut by_cut: BTreeMap<ForestTime, (usize, Vec<SnapshotView>)> = BTreeMap::new();
            for &cal_cut in &def.record.calendar {
                by_cut.insert(cal_cut, (0, Vec::new()));
            }
            for (_, cut, _, snap) in items {
                let target_cut = def
                    .record
                    .calendar
                    .iter()
                    .copied()
                    .find(|&c| c >= cut)
                    .unwrap_or(cut);
                let entry = by_cut.entry(target_cut).or_insert_with(|| (0, Vec::new()));
                entry.0 += 1;
                if let Some(s) = snap {
                    entry.1.push(s);
                }
            }
            for (cut, (count, svec)) in by_cut {
                if count == 0 {
                    return Err(r218("forecast.settle.empty_unit"));
                }
                groups.push((cut, svec));
            }
        }
    }

    if groups.is_empty() {
        return Err(r218("forecast.settle.empty_units"));
    }

    let mut units = Vec::with_capacity(groups.len());
    for (idx, (cut, mut svec)) in groups.into_iter().enumerate() {
        svec.sort_by(|a, b| a.published.lo.cmp(&b.published.lo).then_with(|| a.id.cmp(&b.id)));
        let mut seen = BTreeSet::new();
        let mut snapshots = Vec::new();
        for s in svec {
            if seen.insert(s.id) {
                snapshots.push(s.id);
            }
        }
        units.push(UpdateUnit {
            ordinal: idx as u32,
            cut,
            snapshots,
        });
    }

    Ok(ResolutionOrder {
        lane: def.record.lane.clone(),
        units,
    })
}

/// Derive the §10.6 wording class for a settled slot (`B3D-WP-08-38`).
pub fn slot_wording_class(
    rule: RegistrationRule,
    valid: Interval<ForestTime>,
    recorded: TimeBounds,
) -> RuleWording {
    rule_wording(rule, valid, recorded)
}

// ------------------------------------------------------------------------------------------------
// Supported Law/Rule Projection (`B3D-WP-08-21`)
// ------------------------------------------------------------------------------------------------

/// Realized scalar or auction outcome projected by S1 into pure K4 scoring.
#[derive(Clone, Debug, PartialEq)]
pub enum ProjectedOutcome {
    Scalar(f64),
    Binary(bool),
    Auction {
        status: AuctionStatus,
        price: Option<f64>,
        normalizer: Option<f64>,
        norm: PriceNorm,
    },
}

/// Driver-projected predictive law (`B3D-WP-08-21`) consumed by pure K4 [`score_projected`].
///
/// Mirrors `Representation` while carrying already-resolved empirical ensemble atoms so K4
/// never touches CAS or the ledger.
#[derive(Clone, Debug, PartialEq)]
pub enum ProjectedLaw {
    Representation(Box<Representation>),
    EnsemblePoints(Vec<f64>),
}

/// Compute a proper score for any `B3D-WP-08-21` supported `(ProjectedLaw, ScoringRule)` pair.
///
/// Closed-form Normal / LogNormal / Uniform / Dirac / Bernoulli CRPS, PIT and coverage use L-02
/// `det`; Ensemble uses exact empirical CRPS (`FiniteLaw`); Interval & exact-level Quantiles use
/// `IntervalForecast`; Bernoulli and `AuctionOutcome` use exact `brier` / `AuctionScore`;
/// `LogDiagnostic` applies `-ln(max(q_y, 1/100))` to Bernoulli/discrete laws.
pub fn score_projected(
    rule: &ScoringRule,
    law: &ProjectedLaw,
    outcome: &ProjectedOutcome,
    status_p: Option<&[(AuctionStatus, Ratio)]>,
    domain: Option<ScoreDomain>,
) -> Result<f64, Refusal> {
    match law {
        ProjectedLaw::Representation(rep) => match (rule, rep.as_ref(), outcome) {
            (
                ScoringRule::Brier { .. },
                Representation::Closed(DistSpec::Bernoulli { p }),
                ProjectedOutcome::Binary(y),
            ) => {
                let b = brier(*p, *y).map_err(|e| e.to_refusal())?;
                Ok(b.as_f64())
            }
            (
                ScoringRule::LogDiagnostic,
                Representation::Closed(DistSpec::Bernoulli { p }),
                ProjectedOutcome::Binary(y),
            ) => {
                let pf = p.as_f64();
                let q = if *y { pf } else { 1.0 - pf };
                Ok(-det::ln(q.max(0.01)))
            }
            (
                ScoringRule::Interval { level },
                Representation::Interval(ci),
                ProjectedOutcome::Scalar(y),
            ) => {
                let fforest_claim::claim::interval::IntervalEnds::Closed { lo, hi } = ci.ends()
                else {
                    return Err(r239("forecast.settle.interval_unclosed"));
                };
                let iv = IntervalForecast::new(exact_to_f64(lo), exact_to_f64(hi), *level)
                    .map_err(|e| e.to_refusal())?;
                iv.score(*y).map_err(|e| e.to_refusal())
            }
            (
                ScoringRule::Interval { level },
                Representation::Quantiles(pairs),
                ProjectedOutcome::Scalar(y),
            ) => {
                let half_alpha = (1.0 - level.as_f64()) * 0.5;
                let p_lo = half_alpha;
                let p_hi = 1.0 - half_alpha;
                let lo = pairs
                    .iter()
                    .find(|(p, _)| (*p - p_lo).abs() <= 1e-12)
                    .map(|(_, v)| *v)
                    .ok_or_else(|| r239("forecast.settle.quantiles_missing_lo"))?;
                let hi = pairs
                    .iter()
                    .find(|(p, _)| (*p - p_hi).abs() <= 1e-12)
                    .map(|(_, v)| *v)
                    .ok_or_else(|| r239("forecast.settle.quantiles_missing_hi"))?;
                let iv = IntervalForecast::new(lo, hi, *level).map_err(|e| e.to_refusal())?;
                iv.score(*y).map_err(|e| e.to_refusal())
            }
            (
                ScoringRule::Crps { .. },
                Representation::Closed(spec),
                ProjectedOutcome::Scalar(y),
            ) => match spec {
                DistSpec::Normal { mu, sd } => {
                    if *sd <= 0.0 || !sd.is_finite() || !mu.is_finite() {
                        return Err(r239("forecast.settle.normal_sd"));
                    }
                    let z = (*y - *mu) / *sd;
                    let phi = det::exp(-0.5 * z * z) / det::sqrt(core::f64::consts::TAU);
                    let cdf = 0.5 * det::erfc(-z / core::f64::consts::SQRT_2);
                    let inv_sqrt_pi = 1.0 / det::sqrt(core::f64::consts::PI);
                    Ok((*sd * (z * (2.0 * cdf - 1.0) + 2.0 * phi - inv_sqrt_pi)).max(0.0))
                }
                DistSpec::Uniform { lo, hi } => {
                    let w = *hi - *lo;
                    if w <= 0.0 || !w.is_finite() {
                        return Err(r239("forecast.settle.uniform_width"));
                    }
                    let t = ((*y - *lo) / w).clamp(0.0, 1.0);
                    let extra = if *y < *lo {
                        *lo - *y
                    } else if *y > *hi {
                        *y - *hi
                    } else {
                        0.0
                    };
                    Ok((extra + w * (t * t - t + 1.0 / 3.0)).max(0.0))
                }
                DistSpec::Dirac { at, .. } => Ok((*y - exact_to_f64(*at)).abs()),
                DistSpec::LogNormal { mu, sigma } => {
                    if *sigma <= 0.0 || !sigma.is_finite() || *y <= 0.0 {
                        return Err(r239("forecast.settle.lognormal"));
                    }
                    let z = (det::ln(*y) - *mu) / *sigma;
                    let c1 = 0.5 * det::erfc(-z / core::f64::consts::SQRT_2);
                    let c2 = 0.5 * det::erfc(-(z - *sigma) / core::f64::consts::SQRT_2);
                    let c3 = 0.5
                        * det::erfc(
                            -(*sigma / core::f64::consts::SQRT_2) / core::f64::consts::SQRT_2,
                        );
                    let e_x = det::exp(*mu + 0.5 * *sigma * *sigma);
                    Ok((*y * (2.0 * c1 - 1.0) - 2.0 * e_x * (c2 + c3 - 1.0)).max(0.0))
                }
                DistSpec::Bernoulli { p } => {
                    let pf = p.as_f64();
                    let b = if (*y - 1.0).abs() < 1e-12 {
                        (1.0 - pf) * (1.0 - pf)
                    } else if y.abs() < 1e-12 {
                        pf * pf
                    } else {
                        return Err(r110("forecast.settle.bernoulli_outcome"));
                    };
                    Ok(b)
                }
                _ => Err(r239("forecast.settle.unsupported_dist")),
            },
            _ => Err(r239("forecast.settle.unsupported_pair")),
        },
        ProjectedLaw::EnsemblePoints(pts) => match (rule, outcome) {
            (ScoringRule::Crps { .. }, ProjectedOutcome::Scalar(y)) => {
                let law = FiniteLaw::ensemble(pts).map_err(|e| e.to_refusal())?;
                match domain {
                    Some(dom) => law.crps_normalized(*y, dom).map_err(|e| e.to_refusal()),
                    None => law.crps(*y).map_err(|e| e.to_refusal()),
                }
            }
            (
                ScoringRule::AuctionOutcome {
                    statuses,
                    norm,
                    w,
                    ..
                },
                ProjectedOutcome::Auction {
                    status,
                    price,
                    normalizer,
                    norm: obs_norm,
                },
            ) => {
                let sp = status_p.ok_or_else(|| r239("forecast.settle.auction_status_p"))?;
                let status_law =
                    StatusLaw::new(statuses.clone(), sp.to_vec()).map_err(|e| e.to_refusal())?;
                let price_law = FiniteLaw::ensemble(pts).map_err(|e| e.to_refusal())?;
                let fcst = AuctionForecast::new(status_law, price_law, *norm, *w)
                    .map_err(|e| e.to_refusal())?;
                if let Some(dom) = domain {
                    let _ = fcst.score_bounds(Some(dom)).map_err(|e| e.to_refusal())?;
                }
                let price_obs = match status {
                    AuctionStatus::AwardPriced => {
                        let p = price.ok_or_else(|| r110("forecast.settle.auction_price"))?;
                        let n = normalizer.ok_or_else(|| r110("forecast.settle.auction_norm"))?;
                        Some(PriceObservation::new(p, n, *obs_norm).map_err(|e| e.to_refusal())?)
                    }
                    AuctionStatus::AwardUnpriced
                    | AuctionStatus::NoAward
                    | AuctionStatus::Withdrawn => None,
                };
                let obs = AuctionObservation::Published {
                    status: *status,
                    price: price_obs,
                };
                match fcst.score(obs).map_err(|e| e.to_refusal())? {
                    ScoreOutcome::Scored(val) => Ok(val.total),
                    ScoreOutcome::Void | ScoreOutcome::Missing => {
                        Err(r110("forecast.settle.auction_non_scored"))
                    }
                }
            }
            _ => Err(r239("forecast.settle.unsupported_pair")),
        },
    }
}

fn exact_to_f64(q: fforest_core::units::ExactQty) -> f64 {
    let mut denom = 1.0_f64;
    for _ in 0..q.scale {
        denom *= 10.0;
    }
    (q.mantissa as f64) / denom
}

fn f64_to_ratio(x: f64) -> Result<Ratio, Refusal> {
    if !x.is_finite() {
        return Err(r218("forecast.settle.nonfinite_ratio"));
    }
    let num = (x * (RATIO_SCALE as f64)).round();
    if !num.is_finite() || num < (i64::MIN as f64) || num > (i64::MAX as f64) {
        return Err(r218("forecast.settle.ratio_overflow"));
    }
    Ratio::new(num as i64, RATIO_SCALE).map_err(|_| r218("forecast.settle.ratio_build"))
}

// ------------------------------------------------------------------------------------------------
// Pure K4 Cohort Settlement (`SlotInput`, `MonitorSet`, `settle_unit`)
// ------------------------------------------------------------------------------------------------

/// Per-slot projected inputs for [`settle_unit`] (`BD-285`).
#[derive(Clone, Debug, PartialEq)]
pub struct SlotInput {
    pub forecast: ForecastId,
    pub state: SlotState,
    /// Candidate proper-score loss `S(F_i, y)` when `Resolved`.
    pub cand_loss: Option<Ratio>,
    /// Reference baseline proper-score loss `S(B_i, y)` when `Resolved`.
    pub base_loss: Option<Ratio>,
    /// Pre-outcome frozen loss span `s_i` (`Constant(s)` or `PerSlot` `sup_y |S(B_i,y)-S(F_i,y)|`).
    pub span: Ratio,
    /// Slot weight (`Ratio::ONE` for `SlotWeights::Equal`, positive frozen volume for `Volume`).
    pub weight: Ratio,
    /// Optional binary coverage indicator `[0, 1]` for `BlockPair` coverage monitor.
    pub coverage_obs: Option<Ratio>,
    /// Optional randomized PIT observation `(f_minus, f_at)` for `SequentialPit` / `Cusum`.
    pub pit: Option<(f64, f64)>,
}

/// Active K4 monitors advanced once per settled ordinal and refolded on resume (`B3D-WP-08-24`).
#[derive(Clone, Debug)]
pub struct MonitorSet {
    pub race_key: MonitorKey,
    pub race: PairwiseRace,
    pub coverage: Option<(MonitorKey, BlockPair)>,
    pub seqpit: Option<(MonitorKey, SequentialPit)>,
    pub cusum: Option<(MonitorKey, DiagnosticCusum)>,
}

impl MonitorSet {
    pub fn new(race_key: MonitorKey, race: PairwiseRace) -> Self {
        Self {
            race_key,
            race,
            coverage: None,
            seqpit: None,
            cusum: None,
        }
    }
}

/// Prior race observation `x_b in [0, 1]` from earlier settled ordinals used to compute
/// the predictable `BettingEProcess` stake `lambda` (`B3D-WP-08-52`, `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriorRaceX(pub f64);

/// Recompute the predictable `BettingEProcess` stake `lambda` at `m = 0.5` from prior `(total,
/// squares, count)` matching §10.6 verbatim (first unit has `count = 1, total = 0.5 => lambda = 0`).
pub(crate) fn predictable_race_lambda(prior_xs: &[PriorRaceX]) -> f64 {
    let mut total = 0.5_f64;
    let mut squares = 0.25_f64;
    let mut count = 1.0_f64;
    for &PriorRaceX(x) in prior_xs {
        total += x;
        squares += x * x;
        count += 1.0;
    }
    let mean = total / count;
    let var = (squares / count - mean * mean).max(1.0e-4);
    ((mean - 0.5) / var).clamp(0.0, 1.0)
}

/// Settle one closed `UpdateUnit` over its frozen due roster (`BD-285` Scope items 3–6).
///
/// Delegates race reduction directly to BD-273 `RaceRoster` (`231` on breach, `-1` on unresolved,
/// `0` on resolved zero-span) and advances every registered monitor in `monitors` exactly once
/// for `unit.ordinal` (delegating coverage missingness `0/0` directly to BD-274 `BlockRoster` +
/// `BlockPair`). Returns a canonical `FMT-SETTLE-2` [`SettlementReceipt`].
pub fn settle_unit(
    def: &StudyView,
    unit: &UpdateUnit,
    slots: &[SlotInput],
    monitors: &mut MonitorSet,
    prior_race_xs: &[PriorRaceX],
) -> Result<SettlementReceipt, Refusal> {
    if slots.is_empty() {
        return Err(r218("forecast.settle.empty_unit_slots"));
    }
    let mut ordered = slots.to_vec();
    ordered.sort_by_key(|s| s.forecast);
    if ordered.windows(2).any(|w| w[0].forecast == w[1].forecast) {
        return Err(r218("forecast.settle.duplicate_forecast_id"));
    }

    // 1. Build BD-273 RaceRoster directly (never re-implementing the -1 or 231 rules).
    let uses_per_slot = def.record.scoring.uses_per_slot_span();
    if uses_per_slot && def.width.is_none() {
        return Err(r239("forecast.settle.perslot_without_domain"));
    }
    let race_roster = if uses_per_slot {
        RaceRoster::with_slot_spans(
            ordered
                .iter()
                .map(|s| (s.forecast, s.weight, s.span))
                .collect(),
        )
        .map_err(|e| e.to_refusal())?
    } else {
        let common_span = match def.record.scoring {
            ScoringRule::Crps {
                span: Span::Constant(s),
                ..
            }
            | ScoringRule::Brier {
                span: Span::Constant(s),
                ..
            }
            | ScoringRule::AuctionOutcome {
                span: Span::Constant(s),
                ..
            } => f64_to_ratio(s.value())?,
            _ => ordered[0].span,
        };
        RaceRoster::with_common_span(
            common_span,
            ordered.iter().map(|s| (s.forecast, s.weight)).collect(),
        )
        .map_err(|e| e.to_refusal())?
    };

    let mut race_obs = Vec::with_capacity(ordered.len());
    let mut slot_states = Vec::with_capacity(ordered.len());
    let mut missing_count = 0u32;
    for s in &ordered {
        slot_states.push((s.forecast, s.state));
        match s.state {
            SlotState::Resolved { .. } => {
                let b = s
                    .base_loss
                    .ok_or_else(|| r110("forecast.settle.missing_base_loss"))?;
                let c = s
                    .cand_loss
                    .ok_or_else(|| r110("forecast.settle.missing_cand_loss"))?;
                race_obs.push((
                    s.forecast,
                    RaceObservation::Resolved {
                        baseline_loss: b,
                        candidate_loss: c,
                    },
                ));
            }
            SlotState::Missing => {
                missing_count += 1;
                race_obs.push((s.forecast, RaceObservation::Missing));
            }
            SlotState::Void => race_obs.push((s.forecast, RaceObservation::Void)),
            SlotState::Redacted => race_obs.push((s.forecast, RaceObservation::Redacted)),
        }
    }

    let race_input = race_roster.evaluate(race_obs).map_err(|e| {
        if matches!(e, crate::scores::ScoreError::LossSpanExceeded) {
            r231("forecast.settle.loss_span_exceeded")
        } else {
            e.to_refusal()
        }
    })?;

    // Compute predictable lambda BEFORE advancing the Race monitor (unit 0 => lambda = 0).
    let lambda = predictable_race_lambda(prior_race_xs);

    // 2. Advance every registered monitor exactly once on a cloned shadow first for atomicity.
    let mut next_monitors = monitors.clone();
    let race_step = next_monitors
        .race
        .advance(unit.ordinal, race_input)
        .map_err(map_monitor_err)?;
    let mut mon_entries: Vec<(MonitorKey, f64)> =
        vec![(next_monitors.race_key.clone(), race_step.monitor.log_e)];

    if let Some((ref cov_key, ref mut cov_bp)) = next_monitors.coverage {
        let block_roster =
            BlockRoster::freeze(ordered.iter().map(|s| (s.forecast, s.weight)).collect())
                .map_err(map_monitor_err)?;
        let block_obs: Vec<(ForecastId, BlockObservation)> = ordered
            .iter()
            .map(|s| {
                let obs = match s.state {
                    SlotState::Resolved { .. } => {
                        BlockObservation::Resolved(s.coverage_obs.unwrap_or(Ratio::ONE))
                    }
                    SlotState::Missing => BlockObservation::Missing,
                    SlotState::Void => BlockObservation::Void,
                    SlotState::Redacted => BlockObservation::Redacted,
                };
                (s.forecast, obs)
            })
            .collect();
        let b_in = block_roster.evaluate(block_obs).map_err(map_monitor_err)?;
        let b_step = cov_bp.advance(unit.ordinal, b_in).map_err(map_monitor_err)?;
        mon_entries.push((cov_key.clone(), b_step.monitor.log_e));
    }

    if let Some((ref sp_key, ref mut sp)) = next_monitors.seqpit {
        let pit_slots: Vec<PitSlot> = ordered
            .iter()
            .map(|s| PitSlot {
                question: QuestionId(s.forecast.0),
                obs: match (s.state, s.pit) {
                    (SlotState::Resolved { .. }, Some((f_minus, f_at))) => {
                        PitObs::Resolved { f_minus, f_at }
                    }
                    _ => PitObs::Unresolved,
                },
            })
            .collect();
        let sp_step = sp
            .advance(unit, &pit_slots, &mut crate::monitors::seqpit::fixture_v)
            .map_err(map_monitor_err)?;
        mon_entries.push((sp_key.clone(), sp_step.loc_log_e.max(sp_step.disp_log_e)));
    }

    if let Some((ref cu_key, ref mut cusum)) = next_monitors.cusum {
        // B3D-WP-08-22: Cusum (diagnostic) uses resolved slots only and leaves stat unchanged on an unresolved unit.
        let resolved_pits: Vec<PitValue> = ordered
            .iter()
            .filter_map(|s| match (s.state, s.pit) {
                (SlotState::Resolved { .. }, Some((f_minus, f_at))) => {
                    Some(PitValue(0.5 * (f_minus + f_at)))
                }
                _ => None,
            })
            .collect();
        let stat = cusum
            .advance(unit.ordinal, &resolved_pits)
            .map_err(map_monitor_err)?;
        mon_entries.push((cu_key.clone(), stat));
    }

    // Commit shadow monitor mutations only after all monitors succeed.
    *monitors = next_monitors;

    let sorted_mons = sort_and_dedup_monitors(&mon_entries)?;
    let monitors_vec = sorted_mons.into_iter().map(|(_, mk, le)| (mk, le)).collect();
    let ids: Vec<ForecastId> = ordered.iter().map(|s| s.forecast).collect();
    let roster = roster_digest(&ids);

    Ok(SettlementReceipt {
        version: 2,
        study: def.record.id()?,
        lane: def.record.lane.clone(),
        segment: def.segment.clone(),
        unit: unit.clone(),
        roster,
        slots: slot_states,
        missing: missing_count,
        d_mean: race_input.d_mean.as_f64(),
        x: race_input.x.as_f64(),
        lambda,
        log_e: race_step.monitor.log_e,
        monitors: monitors_vec,
    })
}

fn map_monitor_err(e: MonitorError) -> Refusal {
    match e {
        MonitorError::Score(se) => se.to_refusal(),
        MonitorError::Ordinal { .. } => r110("forecast.settle.ordinal_mismatch"),
        _ => r218("forecast.settle.monitor_error"),
    }
}

/// Check that a `PairwiseRace` monitor is proof-backed or diagnostic (helper for tests & S1).
pub fn race_validity_from_study(def: &StudyView) -> PathValidity {
    if def.is_diagnostic_only() {
        PathValidity::Diagnostic
    } else if matches!(
        def.null_basis,
        NullBasis::ConditionalMoments | NullBasis::RankExchangeability
    ) {
        PathValidity::ProofBacked
    } else {
        PathValidity::Diagnostic
    }
}

/// Check exact `RaceEstimand` implied by a study's `ScoringRule` (`PerSlot` =>
/// `WeightedSlotNormalized`, `Constant` => `WeightedRawScore`).
pub const fn study_race_estimand(scoring: &ScoringRule) -> RaceEstimand {
    if scoring.uses_per_slot_span() {
        RaceEstimand::WeightedSlotNormalized
    } else {
        RaceEstimand::WeightedRawScore
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::{CorrectionTag, study_id};
    use crate::monitors::forestry::{MonitorKind, NullContract, ProofAdmission};
    use crate::scores::{LossSpan, SlotWeights, StatusSet};
    use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
    use fforest_core::data_contract::{LicenceTier, OutcomeVintageRule};
    use fforest_core::ids::{
        BaselineId, MethodEditionId, Principal, RegionId, ReleaseId, ResolverId, Sha256,
        SnapshotId, SourceId, Url,
    };
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::snapshot::DocRef;
    use fforest_core::time::{Days, TimeEvidence, TimeSource};
    use fforest_core::units::{BasisSet, ExactQty, FamilyKind, MeasUnit, MeasurandId, QuantityKind};

    fn ts_days(d: i64) -> ForestTime {
        ForestTime::from_micros(d * 86_400_000_000)
    }

    fn bounds(lo_d: i64, hi_d: i64) -> TimeBounds {
        TimeBounds::new(
            ts_days(lo_d),
            ts_days(hi_d),
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap()
    }

    fn fid(b: u8) -> ForecastId {
        ForecastId(Digest32([b; 32]))
    }

    fn qid(b: u8) -> QuestionId {
        QuestionId(Digest32([b; 32]))
    }

    fn cid(b: u8) -> ClaimId {
        ClaimId(Digest32([b; 32]))
    }

    fn sid(b: u8) -> SnapshotId {
        SnapshotId(Digest32([b; 32]))
    }

    fn seg() -> SegmentKey {
        SegmentKey {
            family: FamilyKind::World,
            estimand: MeasurandId::new(
                QuantityKind::Price,
                MethodEditionId::new("ttpt-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
            lane: LaneId::new("auction.wa_dnr").unwrap(),
            region: RegionId::new("us-pnw").unwrap(),
            horizon: Days(90),
            procedure: Digest32([0x55; 32]),
            correction: CorrectionTag::Raw,
        }
    }

    fn sample_study(design: UpdateDesign, scoring: ScoringRule, domain: Option<Interval<f64>>) -> StudyRecord {
        let cal = vec![ts_days(90), ts_days(180), ts_days(270)];
        let roster = vec![(ts_days(90), qid(1)), (ts_days(180), qid(2)), (ts_days(270), qid(3))];
        StudyRecord {
            version: 1,
            lane: LaneId::new("auction.wa_dnr").unwrap(),
            calendar: cal,
            roster,
            design,
            estimand: seg().estimand,
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(RegionId::new("us-pnw").unwrap()),
                time: TemporalSupport::Span(Interval::new(ts_days(0), ts_days(365)).unwrap()),
                cluster: None,
            },
            family: FamilyKind::World,
            region: RegionId::new("us-pnw").unwrap(),
            horizon: Days(90),
            resolver: ResolverId::new("wa-dnr-v1").unwrap(),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            scoring,
            domain,
            regime: crate::forecast::TestRegime::AnytimeValid,
            clusters: vec![("c-west".to_owned(), 4)],
            hindcast_weight: Ratio::new(1, 2).unwrap(),
            tolerances: vec![],
            power: None,
            purpose: crate::forecast::StudyPurpose::Calibration,
        }
    }

    fn null_contract(kind: MonitorKind, basis: NullBasis, alpha: Option<Ratio>) -> NullContract {
        NullContract {
            monitor: kind,
            basis,
            order_and_scope: Digest32([0x10; 32]),
            filtration: Digest32([0x11; 32]),
            predictable_bets: Digest32([0x12; 32]),
            moment_or_exchangeability: Digest32([0x13; 32]),
            missingness: Digest32([0x14; 32]),
            randomization: Digest32([0x15; 32]),
            dependence: Digest32([0x16; 32]),
            validity_review: if basis == NullBasis::Diagnostic {
                None
            } else {
                Some(DocRef::ReferenceOnly {
                    locator: Url::parse("urn:fforest:review:bd285").unwrap(),
                    sha256: Sha256([0x77; 32]),
                    licence: LicenceTier::T1PublicDomain,
                })
            },
            alpha,
        }
    }

    fn race_monitor_set(estimand: RaceEstimand, basis: NullBasis) -> MonitorSet {
        let alpha = if basis == NullBasis::Diagnostic {
            None
        } else {
            Some(Ratio::new(1, 40).unwrap())
        };
        let c = null_contract(MonitorKind::Race, basis, alpha);
        let adm = if basis == NullBasis::Diagnostic {
            ProofAdmission::DiagnosticOnly
        } else {
            ProofAdmission::ReviewedConditionalMoments {
                contract: c.digest().unwrap(),
            }
        };
        let race = PairwiseRace::new(c, estimand, adm).unwrap();
        let rk = MonitorKey {
            segment: seg(),
            monitor: MonitorKind::Race,
            epoch: 0,
        };
        MonitorSet::new(rk, race)
    }

    fn make_view(study: StudyRecord, basis: NullBasis) -> StudyView {
        let width = study.domain.map(|d| *d.hi() - *d.lo());
        StudyView {
            record: study,
            record_digest: Digest32([0x99; 32]),
            segment: seg(),
            slots: vec![],
            null: Digest32([0x88; 32]),
            null_basis: basis,
            width,
        }
    }

    fn snap(q: u8, s: u8, pub_lo_d: i64, pub_hi_d: i64) -> QuestionSnapshotLink {
        QuestionSnapshotLink {
            question: qid(q),
            snapshot: SnapshotView {
                id: sid(s),
                source: SourceId::new("wa-dnr").unwrap(),
                release: ReleaseId::new(format!("r-{s}")).unwrap(),
                sha256: Sha256([s; 32]),
                published: bounds(pub_lo_d, pub_hi_d),
            },
        }
    }

    #[test]
    fn study_id_binds_roster_order_calendar() {
        let cal = vec![ts_days(90), ts_days(180)];
        let r1 = vec![(ts_days(90), qid(1)), (ts_days(90), qid(2))];
        let id1 = study_id(&cal, &r1).unwrap();
        let r_more = vec![
            (ts_days(90), qid(1)),
            (ts_days(90), qid(2)),
            (ts_days(180), qid(3)),
        ];
        assert_ne!(id1, study_id(&cal, &r_more).unwrap());
        let cal_moved = vec![ts_days(91), ts_days(180)];
        assert_ne!(id1, study_id(&cal_moved, &r1).unwrap());
        // Out-of-order equal-cut roster is refused (218).
        let r_swapped = vec![(ts_days(90), qid(2)), (ts_days(90), qid(1))];
        assert_eq!(study_id(&cal, &r_swapped).unwrap_err().code(), REF_218);
    }

    #[test]
    fn partition_quarter_merge() {
        let mut st = sample_study(
            UpdateDesign::QuarterMerge,
            ScoringRule::Crps {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            Some(Interval::new(0.0, 10.0).unwrap()),
        );
        // 3 UTC quarters starting 2025-01-01 (day 20089..), 3 sales per quarter = 9 sales.
        let q1 = 20_089i64; // 2025-01-01
        let q2 = 20_179i64; // 2025-04-01
        let q3 = 20_270i64; // 2025-07-01
        st.calendar = vec![ts_days(q2), ts_days(q3), ts_days(q3 + 92)];
        st.roster = (0..9u8)
            .map(|i| {
                let c = match i / 3 {
                    0 => ts_days(q2),
                    1 => ts_days(q3),
                    _ => ts_days(q3 + 92),
                };
                (c, qid(i + 1))
            })
            .collect();
        let snaps: Vec<_> = (0..9u8)
            .map(|i| {
                let base = match i / 3 {
                    0 => q1 + 10 + i64::from(i),
                    1 => q2 + 10 + i64::from(i),
                    _ => q3 + 10 + i64::from(i),
                };
                snap(i + 1, i + 1, base, base + 1)
            })
            .collect();
        let view = make_view(st, NullBasis::ConditionalMoments);
        let order = partition(&view, &snaps).unwrap();
        assert_eq!(order.units.len(), 3);
        for (i, u) in order.units.iter().enumerate() {
            assert_eq!(u.ordinal, i as u32);
            assert_eq!(u.snapshots.len(), 3);
        }
    }

    #[test]
    fn partition_sub_quarter_slice() {
        let mut st = sample_study(
            UpdateDesign::SubQuarterSlice { m_b: 2 },
            ScoringRule::Crps {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            Some(Interval::new(0.0, 10.0).unwrap()),
        );
        st.calendar = vec![ts_days(200)];
        st.roster = (1..=7u8).map(|i| (ts_days(200), qid(i))).collect();
        let snaps: Vec<_> = (1..=7u8)
            .map(|i| snap(i, i, 10 + i64::from(i), 11 + i64::from(i)))
            .collect();
        let view = make_view(st, NullBasis::ConditionalMoments);
        let order = partition(&view, &snaps).unwrap();
        assert_eq!(order.units.len(), 4);
        assert_eq!(
            order.units.iter().map(|u| u.snapshots.len()).collect::<Vec<_>>(),
            vec![2, 2, 2, 1]
        );
        assert!(view.require_gate_admissible().is_ok());
    }

    #[test]
    fn partition_fixed_episode_periods() {
        let mut st = sample_study(
            UpdateDesign::FixedEpisodePeriods,
            ScoringRule::Brier {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            None,
        );
        st.calendar = vec![ts_days(30), ts_days(60), ts_days(90), ts_days(120)];
        st.roster = vec![
            (ts_days(30), qid(1)),
            (ts_days(60), qid(2)),
            (ts_days(90), qid(3)),
            (ts_days(120), qid(4)),
        ];
        let snaps = vec![
            snap(1, 1, 20, 25),
            snap(2, 2, 50, 55),
            snap(3, 3, 80, 85),
            snap(4, 4, 110, 115),
        ];
        let view = make_view(st, NullBasis::ConditionalMoments);
        let order = partition(&view, &snaps).unwrap();
        assert_eq!(order.units.len(), 4);
        assert_eq!(order.units[0].cut, ts_days(30));
        assert_eq!(order.units[3].cut, ts_days(120));
    }

    #[test]
    fn partition_cut_rules_and_empty_unit_refuses_218() {
        // FixedEpisodePeriods with a calendar period that has zero due slots refuses 218.
        let mut st = sample_study(
            UpdateDesign::FixedEpisodePeriods,
            ScoringRule::Brier {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            None,
        );
        st.calendar = vec![ts_days(30), ts_days(60)];
        st.roster = vec![(ts_days(30), qid(1))]; // period 60 has 0 due slots!
        let view = make_view(st, NullBasis::ConditionalMoments);
        let err = partition(&view, &[snap(1, 1, 10, 15)]).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn sub_quarter_slice_without_conditional_null_is_diagnostic() {
        let st = sample_study(
            UpdateDesign::SubQuarterSlice { m_b: 2 },
            ScoringRule::Crps {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            Some(Interval::new(0.0, 10.0).unwrap()),
        );
        let view = make_view(st, NullBasis::Diagnostic);
        assert!(view.is_diagnostic_only());
        assert_eq!(race_validity_from_study(&view), PathValidity::Diagnostic);
        let err = view.require_gate_admissible().unwrap_err();
        assert_eq!(err.code(), REF_226);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn snapshot_after_cut_is_missing() {
        let mut st = sample_study(
            UpdateDesign::FixedEpisodePeriods,
            ScoringRule::Brier {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            None,
        );
        st.calendar = vec![ts_days(30)];
        st.roster = vec![(ts_days(30), qid(1))];
        // Snapshot published.hi == cut (30) is NOT strictly < cut => ineligible (Missing).
        let view = make_view(st, NullBasis::ConditionalMoments);
        let order = partition(&view, &[snap(1, 1, 25, 30)]).unwrap();
        assert!(order.units[0].snapshots.is_empty());
    }

    #[test]
    fn race_missing_kat_and_blockpair_missing_zero_both_arms() {
        let st = sample_study(
            UpdateDesign::QuarterMerge,
            ScoringRule::Crps {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            Some(Interval::new(0.0, 10.0).unwrap()),
        );
        let view = make_view(st, NullBasis::ConditionalMoments);
        let mut mons = race_monitor_set(RaceEstimand::WeightedRawScore, NullBasis::ConditionalMoments);
        let cov_c = null_contract(
            MonitorKind::Coverage,
            NullBasis::ConditionalMoments,
            Some(Ratio::new(1, 100).unwrap()),
        );
        let cov_adm = ProofAdmission::ReviewedConditionalMoments {
            contract: cov_c.digest().unwrap(),
        };
        let cov_bp = BlockPair::new(Ratio::new(4, 5).unwrap(), cov_c, cov_adm).unwrap();
        mons.coverage = Some((
            MonitorKey {
                segment: seg(),
                monitor: MonitorKind::Coverage,
                epoch: 0,
            },
            cov_bp,
        ));

        let unit = UpdateUnit {
            ordinal: 0,
            cut: ts_days(90),
            snapshots: vec![sid(1)],
        };
        // s = 1, d = (0.2, 0.1, -0.1, missing) => d_mean = -0.2, x = 0.4, unit 0 lambda = 0, log_e = 0!
        let slots = vec![
            SlotInput {
                forecast: fid(1),
                state: SlotState::Resolved { resolution: cid(1) },
                base_loss: Some(Ratio::new(2, 10).unwrap()),
                cand_loss: Some(Ratio::ZERO),
                span: Ratio::ONE,
                weight: Ratio::ONE,
                coverage_obs: Some(Ratio::ONE),
                pit: None,
            },
            SlotInput {
                forecast: fid(2),
                state: SlotState::Resolved { resolution: cid(2) },
                base_loss: Some(Ratio::new(1, 10).unwrap()),
                cand_loss: Some(Ratio::ZERO),
                span: Ratio::ONE,
                weight: Ratio::ONE,
                coverage_obs: Some(Ratio::ONE),
                pit: None,
            },
            SlotInput {
                forecast: fid(3),
                state: SlotState::Resolved { resolution: cid(3) },
                base_loss: Some(Ratio::ZERO),
                cand_loss: Some(Ratio::new(1, 10).unwrap()),
                span: Ratio::ONE,
                weight: Ratio::ONE,
                coverage_obs: Some(Ratio::ZERO),
                pit: None,
            },
            SlotInput {
                forecast: fid(4),
                state: SlotState::Missing,
                base_loss: None,
                cand_loss: None,
                span: Ratio::ONE,
                weight: Ratio::ONE,
                coverage_obs: None,
                pit: None,
            },
        ];
        let rec = settle_unit(&view, &unit, &slots, &mut mons, &[]).unwrap();
        assert!((rec.d_mean - (-0.2)).abs() <= 1e-15, "d_mean={}", rec.d_mean);
        assert!((rec.x - 0.4).abs() <= 1e-15, "x={}", rec.x);
        assert_eq!(rec.lambda, 0.0);
        assert_eq!(rec.log_e, 0.0);
        assert_eq!(rec.missing, 1);

        // Verify BlockPair missing rule: 2 resolved=1, 1 resolved=0, 1 missing => x_up=2/4=0.5, x_down=1/4=0.25!
        let br = BlockRoster::freeze(vec![
            (fid(1), Ratio::ONE),
            (fid(2), Ratio::ONE),
            (fid(3), Ratio::ONE),
            (fid(4), Ratio::ONE),
        ])
        .unwrap();
        let bi = br
            .evaluate(vec![
                (fid(1), BlockObservation::Resolved(Ratio::ONE)),
                (fid(2), BlockObservation::Resolved(Ratio::ONE)),
                (fid(3), BlockObservation::Resolved(Ratio::ZERO)),
                (fid(4), BlockObservation::Missing),
            ])
            .unwrap();
        assert_eq!(bi.x_up(), Ratio::new(1, 2).unwrap());
        assert_eq!(bi.x_down(), Ratio::new(1, 4).unwrap());
    }

    #[test]
    fn unresolved_unit_advances_at_zero() {
        let st = sample_study(
            UpdateDesign::QuarterMerge,
            ScoringRule::Brier {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            None,
        );
        let view = make_view(st, NullBasis::ConditionalMoments);
        let mut mons = race_monitor_set(RaceEstimand::WeightedRawScore, NullBasis::ConditionalMoments);
        mons.cusum = Some((
            MonitorKey {
                segment: seg(),
                monitor: MonitorKind::Cusum,
                epoch: 0,
            },
            DiagnosticCusum::default_calibration(),
        ));
        let unit = UpdateUnit {
            ordinal: 0,
            cut: ts_days(90),
            snapshots: vec![],
        };
        let slots = vec![
            SlotInput {
                forecast: fid(1),
                state: SlotState::Missing,
                base_loss: None,
                cand_loss: None,
                span: Ratio::ONE,
                weight: Ratio::ONE,
                coverage_obs: None,
                pit: None,
            },
            SlotInput {
                forecast: fid(2),
                state: SlotState::Void,
                base_loss: None,
                cand_loss: None,
                span: Ratio::ONE,
                weight: Ratio::ONE,
                coverage_obs: None,
                pit: None,
            },
        ];
        let rec = settle_unit(&view, &unit, &slots, &mut mons, &[]).unwrap();
        assert_eq!(rec.x, 0.0);
        // Cusum stays at 0.0 on an entirely unresolved unit while tracking ordinal lockstep.
        let cu = &mons.cusum.as_ref().unwrap().1;
        assert_eq!(cu.next_ordinal(), 1);
        assert_eq!(cu.stat(), 0.0);
        assert_eq!(cu.max_stat(), 0.0);
    }

    #[test]
    fn per_slot_span_kat_and_span_breach_231() {
        // Two equal slot types with spans 1 and 1,000 -> expected raw -4.005, normalized +0.495495!
        // Realized: slot 1 (span 1) d = +1 (actually +0.99? Wait: (1 - 9.01)/2 = -4.005 when
        // slot1 has d = +1, span = 1 and slot2 has d = -9.01, span = 1000 =>
        // raw mean = (1 - 9.01)/2 = -4.005; norm mean = (1/1 - 9.01/1000)/2 = 0.495495 ->
        // x = (1 + 0.495495)/2 = 0.7477475!)
        let st = sample_study(
            UpdateDesign::QuarterMerge,
            ScoringRule::Crps {
                span: Span::PerSlot,
                weights: SlotWeights::Equal,
            },
            Some(Interval::new(0.0, 1000.0).unwrap()),
        );
        assert_eq!(study_race_estimand(&st.scoring), RaceEstimand::WeightedSlotNormalized);
        let view = make_view(st, NullBasis::ConditionalMoments);
        let mut mons = race_monitor_set(
            RaceEstimand::WeightedSlotNormalized,
            NullBasis::ConditionalMoments,
        );
        let unit = UpdateUnit {
            ordinal: 0,
            cut: ts_days(90),
            snapshots: vec![sid(1)],
        };
        let slots = vec![
            SlotInput {
                forecast: fid(1),
                state: SlotState::Resolved { resolution: cid(1) },
                base_loss: Some(Ratio::ONE),
                cand_loss: Some(Ratio::ZERO),
                span: Ratio::ONE,
                weight: Ratio::ONE,
                coverage_obs: None,
                pit: None,
            },
            SlotInput {
                forecast: fid(2),
                state: SlotState::Resolved { resolution: cid(2) },
                base_loss: Some(Ratio::ZERO),
                cand_loss: Some(Ratio::new(901, 100).unwrap()),
                span: Ratio::new(1000, 1).unwrap(),
                weight: Ratio::ONE,
                coverage_obs: None,
                pit: None,
            },
        ];
        let rec = settle_unit(&view, &unit, &slots, &mut mons, &[]).unwrap();
        assert!((rec.d_mean - (-4.005)).abs() < 1e-12, "d_mean={}", rec.d_mean);
        let norm_mean = 2.0 * rec.x - 1.0;
        assert!(
            (norm_mean - 0.495_495).abs() < 1e-12,
            "norm_mean={norm_mean}"
        );

        // Span breach |d_i| > s_i refuses 231 (exit 3) without advancing monitor!
        let bad_unit = UpdateUnit {
            ordinal: 1,
            cut: ts_days(180),
            snapshots: vec![sid(2)],
        };
        let bad_slots = vec![SlotInput {
            forecast: fid(1),
            state: SlotState::Resolved { resolution: cid(1) },
            base_loss: Some(Ratio::new(1_000_001, 1_000_000).unwrap()),
            cand_loss: Some(Ratio::ZERO),
            span: Ratio::ONE,
            weight: Ratio::ONE,
            coverage_obs: None,
            pit: None,
        }];
        let err = settle_unit(
            &view,
            &bad_unit,
            &bad_slots,
            &mut mons,
            &[PriorRaceX(rec.x)],
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_231);
        assert_eq!(err.exit().0, 3);
        assert_eq!(mons.race.next_ordinal(), 1, "breach leaves monitor unadvanced");
    }

    #[test]
    fn zero_span_resolved_contributes_zero_and_campaign_two_blocks() {
        let st = sample_study(
            UpdateDesign::FixedEpisodePeriods,
            ScoringRule::Brier {
                span: Span::PerSlot,
                weights: SlotWeights::Equal,
            },
            Some(Interval::new(0.0, 1.0).unwrap()),
        );
        let view = make_view(st, NullBasis::ConditionalMoments);
        let mut mons = race_monitor_set(
            RaceEstimand::WeightedSlotNormalized,
            NullBasis::ConditionalMoments,
        );
        // Zero-span resolved tie contributes 0.
        let r0 = settle_unit(
            &view,
            &UpdateUnit {
                ordinal: 0,
                cut: ts_days(30),
                snapshots: vec![sid(1)],
            },
            &[SlotInput {
                forecast: fid(1),
                state: SlotState::Resolved { resolution: cid(1) },
                base_loss: Some(Ratio::new(1, 4).unwrap()),
                cand_loss: Some(Ratio::new(1, 4).unwrap()),
                span: Ratio::ZERO,
                weight: Ratio::ONE,
                coverage_obs: None,
                pit: None,
            }],
            &mut mons,
            &[],
        )
        .unwrap();
        assert_eq!(r0.d_mean, 0.0);
        assert_eq!(r0.x, 0.5);

        // §33.9 campaign_two_blocks: Brier (1, 0) + missing -> d_mean 0, x 0.5; single (1, 0) -> d_mean 1, x 1.
        let st2 = sample_study(
            UpdateDesign::FixedEpisodePeriods,
            ScoringRule::Brier {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            None,
        );
        let view2 = make_view(st2, NullBasis::ConditionalMoments);
        let mut mons2 = race_monitor_set(RaceEstimand::WeightedRawScore, NullBasis::ConditionalMoments);
        let u0 = settle_unit(
            &view2,
            &UpdateUnit {
                ordinal: 0,
                cut: ts_days(30),
                snapshots: vec![sid(1)],
            },
            &[
                SlotInput {
                    forecast: fid(1),
                    state: SlotState::Resolved { resolution: cid(1) },
                    base_loss: Some(Ratio::ONE),
                    cand_loss: Some(Ratio::ZERO),
                    span: Ratio::ONE,
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                },
                SlotInput {
                    forecast: fid(2),
                    state: SlotState::Missing,
                    base_loss: None,
                    cand_loss: None,
                    span: Ratio::ONE,
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                },
            ],
            &mut mons2,
            &[],
        )
        .unwrap();
        assert_eq!(u0.d_mean, 0.0);
        assert_eq!(u0.x, 0.5);

        let u1 = settle_unit(
            &view2,
            &UpdateUnit {
                ordinal: 1,
                cut: ts_days(60),
                snapshots: vec![sid(2)],
            },
            &[SlotInput {
                forecast: fid(3),
                state: SlotState::Resolved { resolution: cid(3) },
                base_loss: Some(Ratio::ONE),
                cand_loss: Some(Ratio::ZERO),
                span: Ratio::ONE,
                weight: Ratio::ONE,
                coverage_obs: None,
                pit: None,
            }],
            &mut mons2,
            &[PriorRaceX(u0.x)],
        )
        .unwrap();
        assert_eq!(u1.d_mean, 1.0);
        assert_eq!(u1.x, 1.0);
    }

    #[test]
    fn slot_states_preserved_and_wording_class() {
        let st = sample_study(
            UpdateDesign::QuarterMerge,
            ScoringRule::Brier {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            None,
        );
        let view = make_view(st, NullBasis::ConditionalMoments);
        let mut mons = race_monitor_set(RaceEstimand::WeightedRawScore, NullBasis::ConditionalMoments);
        let rec = settle_unit(
            &view,
            &UpdateUnit {
                ordinal: 0,
                cut: ts_days(90),
                snapshots: vec![sid(1)],
            },
            &[
                SlotInput {
                    forecast: fid(4),
                    state: SlotState::Redacted,
                    base_loss: None,
                    cand_loss: None,
                    span: Ratio::ONE,
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                },
                SlotInput {
                    forecast: fid(2),
                    state: SlotState::Missing,
                    base_loss: None,
                    cand_loss: None,
                    span: Ratio::ONE,
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                },
                SlotInput {
                    forecast: fid(1),
                    state: SlotState::Resolved { resolution: cid(1) },
                    base_loss: Some(Ratio::ONE),
                    cand_loss: Some(Ratio::ZERO),
                    span: Ratio::ONE,
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                },
                SlotInput {
                    forecast: fid(3),
                    state: SlotState::Void,
                    base_loss: None,
                    cand_loss: None,
                    span: Ratio::ONE,
                    weight: Ratio::ONE,
                    coverage_obs: None,
                    pit: None,
                },
            ],
            &mut mons,
            &[],
        )
        .unwrap();
        assert_eq!(
            rec.slots,
            vec![
                (fid(1), SlotState::Resolved { resolution: cid(1) }),
                (fid(2), SlotState::Missing),
                (fid(3), SlotState::Void),
                (fid(4), SlotState::Redacted),
            ]
        );
        assert_eq!(view.record.clusters, vec![("c-west".to_owned(), 4)]);

        // Wording class checks (B3D-WP-08-38).
        let valid = Interval::new(ts_days(50), ts_days(100)).unwrap();
        assert_eq!(
            slot_wording_class(RegistrationRule::Strict, valid, bounds(10, 20)),
            RuleWording::Foresight
        );
        assert_eq!(
            slot_wording_class(RegistrationRule::Availability, valid, bounds(40, 60)),
            RuleWording::Nowcast
        );
        assert_eq!(
            slot_wording_class(RegistrationRule::Availability, valid, bounds(10, 20)),
            RuleWording::Projection
        );
    }

    #[test]
    fn projection_supported_pairs_and_unbounded_domain() {
        let crps_rule = ScoringRule::Crps {
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(10, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        };
        let norm = ProjectedLaw::Representation(Box::new(Representation::Closed(
            DistSpec::Normal { mu: 10.0, sd: 2.0 },
        )));
        assert!(
            score_projected(&crps_rule, &norm, &ProjectedOutcome::Scalar(10.0), None, None)
                .unwrap()
                > 0.0
        );
        let dirac = ProjectedLaw::Representation(Box::new(Representation::Closed(
            DistSpec::Dirac {
                at: ExactQty::new(100, 1, MeasUnit(0)),
                basis: Digest32([1; 32]),
            },
        )));
        assert_eq!(
            score_projected(&crps_rule, &dirac, &ProjectedOutcome::Scalar(12.5), None, None)
                .unwrap(),
            2.5
        );
        let bern = ProjectedLaw::Representation(Box::new(Representation::Closed(
            DistSpec::Bernoulli {
                p: Ratio::new(7, 10).unwrap(),
            },
        )));
        let brier_rule = ScoringRule::Brier {
            span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
            weights: SlotWeights::Equal,
        };
        assert!(
            (score_projected(&brier_rule, &bern, &ProjectedOutcome::Binary(true), None, None)
                .unwrap()
                - 0.09)
                .abs()
                < 1e-9
        );
        assert!(
            (score_projected(
                &ScoringRule::LogDiagnostic,
                &bern,
                &ProjectedOutcome::Binary(true),
                None,
                None,
            )
            .unwrap()
                - (-det::ln(0.7)))
                .abs()
                < 1e-12
        );
        let iv_rule = ScoringRule::Interval {
            level: Ratio::new(4, 5).unwrap(),
        };
        let quant = ProjectedLaw::Representation(Box::new(Representation::Quantiles(vec![
            (0.1, 8.0),
            (0.9, 12.0),
        ])));
        assert!(
            score_projected(&iv_rule, &quant, &ProjectedOutcome::Scalar(10.0), None, None)
                .unwrap()
                > 0.0
        );
        let bad_quant = ProjectedLaw::Representation(Box::new(Representation::Quantiles(vec![
            (0.25, 8.0),
            (0.75, 12.0),
        ])));
        assert_eq!(
            score_projected(&iv_rule, &bad_quant, &ProjectedOutcome::Scalar(10.0), None, None)
                .unwrap_err()
                .code(),
            REF_239
        );

        let ens = ProjectedLaw::EnsemblePoints(vec![9.0, 11.0]);
        let statuses = StatusSet::new([
            AuctionStatus::AwardPriced,
            AuctionStatus::NoAward,
            AuctionStatus::Withdrawn,
        ])
        .unwrap();
        let auc_rule = ScoringRule::AuctionOutcome {
            statuses,
            norm: PriceNorm::UpsetRate,
            w: Ratio::ONE,
            span: Span::Constant(LossSpan::from_ratio(Ratio::new(10, 1).unwrap()).unwrap()),
            weights: SlotWeights::Equal,
        };
        let sp = [
            (AuctionStatus::AwardPriced, Ratio::new(7, 10).unwrap()),
            (AuctionStatus::NoAward, Ratio::new(2, 10).unwrap()),
            (AuctionStatus::Withdrawn, Ratio::new(1, 10).unwrap()),
        ];
        assert!(
            score_projected(
                &auc_rule,
                &ens,
                &ProjectedOutcome::Auction {
                    status: AuctionStatus::AwardPriced,
                    price: Some(100.0),
                    normalizer: Some(10.0),
                    norm: PriceNorm::UpsetRate,
                },
                Some(&sp),
                Some(ScoreDomain::new(0.0, 20.0).unwrap()),
            )
            .unwrap()
                >= 0.0
        );
    }

    #[test]
    fn settle2_golden_rank_audit_and_shuffled_monitors() {
        let mk_r = MonitorKey {
            segment: seg(),
            monitor: MonitorKind::Race,
            epoch: 0,
        };
        let mk_c = MonitorKey {
            segment: seg(),
            monitor: MonitorKind::Coverage,
            epoch: 0,
        };
        let mk_d = MonitorKey {
            segment: seg(),
            monitor: MonitorKind::Drift,
            epoch: 0,
        };
        let rm = rank_audit_monitor(&mk_d).unwrap();
        assert_eq!(
            rm,
            Digest32::derive(
                FORMAT_RANKAUDIT_MONITOR,
                &canonical::encode(&mk_d.to_value()).unwrap()
            )
        );

        let ids = vec![fid(1), fid(2)];
        let base_rec = SettlementReceipt {
            version: 2,
            study: StudyId(Digest32([0x31; 32])),
            lane: LaneId::new("auction.wa_dnr").unwrap(),
            segment: seg(),
            unit: UpdateUnit {
                ordinal: 0,
                cut: ts_days(90),
                snapshots: vec![sid(1)],
            },
            roster: roster_digest(&ids),
            slots: vec![
                (fid(1), SlotState::Resolved { resolution: cid(1) }),
                (fid(2), SlotState::Missing),
            ],
            missing: 1,
            d_mean: -0.2,
            x: 0.4,
            lambda: 0.0,
            log_e: 0.0,
            monitors: vec![(mk_r.clone(), 0.0), (mk_c.clone(), 0.25), (mk_d.clone(), -0.1)],
        };
        let golden_bytes = encode_v2(&base_rec).unwrap();
        let golden_digest = receipt_digest(&base_rec).unwrap();
        assert_eq!(
            golden_digest,
            Digest32::derive(FORMAT_SETTLE_V2, &golden_bytes)
        );

        // 1,000 Philox-seeded permutations of monitors decode & hash identically!
        let mut perms = [
            vec![(mk_r.clone(), 0.0), (mk_c.clone(), 0.25), (mk_d.clone(), -0.1)],
            vec![(mk_r.clone(), 0.0), (mk_d.clone(), -0.1), (mk_c.clone(), 0.25)],
            vec![(mk_c.clone(), 0.25), (mk_r.clone(), 0.0), (mk_d.clone(), -0.1)],
            vec![(mk_c.clone(), 0.25), (mk_d.clone(), -0.1), (mk_r.clone(), 0.0)],
            vec![(mk_d.clone(), -0.1), (mk_r.clone(), 0.0), (mk_c.clone(), 0.25)],
            vec![(mk_d.clone(), -0.1), (mk_c.clone(), 0.25), (mk_r.clone(), 0.0)],
        ];
        for step in 0..1000u32 {
            let w = philox4x32_10([step, 0, 285, 0], [285, 0]);
            let perm = &mut perms[(w[0] as usize) % 6];
            let mut r = base_rec.clone();
            r.monitors = perm.clone();
            assert_eq!(receipt_digest(&r).unwrap(), golden_digest);
            // Build raw JSON with shuffled monitor array and verify decode() sorts & hashes identically!
            let mons_val = Value::Array(
                perm.iter()
                    .map(|(mk, le)| Value::Array(vec![mk.to_value(), le.to_value()]))
                    .collect(),
            );
            let mut v = canonical::decode(&golden_bytes).unwrap();
            let Value::Object(ref mut map) = v else {
                unreachable!();
            };
            for (k, val) in map.iter_mut() {
                if k == "monitors" {
                    *val = mons_val.clone();
                }
            }
            let shuffled_bytes = canonical::encode(&v).unwrap();
            let DecodedSettlement::V2(dec) = decode(&shuffled_bytes).unwrap() else {
                panic!("must decode as v2");
            };
            assert_eq!(receipt_digest(&dec).unwrap(), golden_digest);
        }

        // Duplicate MonitorKey refuses 218 on encode and decode.
        let mut dup = base_rec.clone();
        dup.monitors = vec![(mk_r.clone(), 0.0), (mk_r.clone(), 0.1)];
        assert_eq!(encode_v2(&dup).unwrap_err().code(), REF_218);

        // Noncanonical whitespace refuses 218.
        let mut noncanon = golden_bytes.clone();
        noncanon.push(b'\n');
        assert_eq!(decode(&noncanon).unwrap_err().code(), REF_218);
    }

    #[test]
    fn settle1_v1_decodes_keeps_ids_and_pool_refuses_229() {
        let v1_seg = V1AuthorSegmentBody {
            family: FamilyKind::World,
            estimand: seg().estimand,
            lane: LaneId::new("auction.wa_dnr").unwrap(),
            region: RegionId::new("us-pnw").unwrap(),
            horizon: Days(90),
            author: Principal::Baseline {
                id: BaselineId::new("legacy-v1").unwrap(),
            },
            correction: CorrectionTag::Raw,
        };
        let legacy_seg = v1_seg.to_legacy_segment().unwrap();
        let ids = vec![fid(1)];
        let v1 = LegacySettlementReceipt {
            version: 1,
            study: StudyId(Digest32([0x41; 32])),
            lane: LaneId::new("auction.wa_dnr").unwrap(),
            legacy_segment: legacy_seg,
            raw_v1_segment: v1_seg,
            unit: UpdateUnit {
                ordinal: 0,
                cut: ts_days(90),
                snapshots: vec![sid(1)],
            },
            roster: roster_digest(&ids),
            slots: vec![(fid(1), SlotState::Resolved { resolution: cid(1) })],
            missing: 0,
            d_mean: 0.25,
            x: 0.625,
            lambda: 0.0,
            log_e: 0.0,
            monitors: vec![],
        };
        let v1_bytes = encode_v1_preserved(&v1).unwrap();
        let v1_dig = legacy_v1_digest(&v1).unwrap();
        assert_eq!(v1_dig, Digest32::derive(FORMAT_SETTLE_V1, &v1_bytes));

        let dec_v1 = decode(&v1_bytes).unwrap();
        match &dec_v1 {
            DecodedSettlement::V1(r) => {
                assert_eq!(r.legacy_segment, legacy_seg);
                assert_eq!(encode_v1_preserved(r).unwrap(), v1_bytes);
                assert_eq!(dec_v1.digest().unwrap(), v1_dig);
            }
            DecodedSettlement::V2(_) => panic!("v1 must never upgrade to v2"),
        }

        // Pooling a v1 LegacyAuthorSegment with v2 refuses 229 (exit 3)!
        let v2_rec = SettlementReceipt {
            version: 2,
            study: StudyId(Digest32([0x41; 32])),
            lane: LaneId::new("auction.wa_dnr").unwrap(),
            segment: seg(),
            unit: UpdateUnit {
                ordinal: 0,
                cut: ts_days(90),
                snapshots: vec![sid(1)],
            },
            roster: roster_digest(&ids),
            slots: vec![(fid(1), SlotState::Resolved { resolution: cid(1) })],
            missing: 0,
            d_mean: 0.25,
            x: 0.625,
            lambda: 0.0,
            log_e: 0.0,
            monitors: vec![],
        };
        let dec_v2 = DecodedSettlement::V2(v2_rec);
        let pool_err = check_settlement_pool(&[
            (Digest32([1; 32]), &dec_v1),
            (Digest32([2; 32]), &dec_v2),
        ])
        .unwrap_err();
        assert_eq!(pool_err.code(), fforest_core::refusal::REF_229);
        assert_eq!(pool_err.exit().0, 3);
    }
}
