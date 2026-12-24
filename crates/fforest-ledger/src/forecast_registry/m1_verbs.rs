//! §10.9 S1 M1 forecast verb library functions (`BD-285` `score`; `BD-770` `lanes`,
//! `monitor_show`, `investigate_open`, `investigate_show`, `investigate_close`;
//! `B3D-WP-08-46`, `B3D-WP-08-54`, `B3D-WP-08-58`, `B3D-WP-08-59`, `B3D-WP-08-60`,
//! `B3D-WP-08-61`, `B3D-WP-08-66`, `B3D-WP-08-68`, `B3D-WP-09-26`).
//!
//! Every leaf takes typed arguments plus the calling `Principal` (where applicable), states its
//! `Anchor` (`BD-064`), and returns canonical P-8 JSON bytes (`fforest_core::canonical`, zero
//! serde) or a typed `Refusal`.

use super::investigation::{InvestigationStore, S1CloseRequest};
use super::settle::{
    CommittedSettlement, ExecutionManifestCheck, ScoreLaneRequest, list_settlements, score_lane,
};
use super::{FcstRegistry, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::humanact::{HumanActBody, HumanKeys};
use crate::ledger::store::CellJournal;
use crate::ledger::{ExpectedHead, RecordKind};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{
    CELL_FCST, CaseId, Digest32, ForecastId, LaneId, MemberId, Principal, RoleId, StudyId, VerbId,
};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_110, REF_218, REF_235, REF_330, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::Ratio;
pub use super::settle::ScoreMode;
pub use fforest_verify::forecast::SegmentKey;
pub use fforest_verify::forecast::investigation::{
    AlarmCandidate, CLOSE_ACT_NAME, CaseDisposition, Correction, InvCaseRecord, InvestigationCase,
    MonitorKey, ProbeRef, close_subject, decode_invcase_record, invcase_record_digest,
    open_missing_case_refusal,
};
use fforest_verify::forecast::live_report::projected_date_string;
pub use fforest_verify::forecast::settle::{
    DecodedSettlement, SettlementReceipt, SlotState, decode as decode_settlement,
    encode_v2 as encode_v2_settlement, roster_digest,
};
pub use fforest_verify::forecast::study::{
    LanePower, StudyPurpose, StudyRecord, TestRegime, UpdateDesign,
};
use fforest_verify::monitors::drift::RankAudit;
pub use fforest_verify::monitors::seqpit::UpdateUnit;
pub use fforest_verify::monitors::{MonitorKind, NullBasis};
pub use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use std::collections::{BTreeMap, BTreeSet};

/// BLAKE3 derive_key context for `forecast investigate close --dry-run` / `--confirm` digests
/// (`B3D-WP-08-68`).
pub const FORMAT_INVESTIGATE_CLOSE_PLAN: &str = "FMT-INVCASE-1/close-plan";

fn r110(loc: &str) -> Refusal {
    Refusal::at(REF_110, loc).expect("owned refusal 110")
}

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn r235(loc: &str) -> Refusal {
    Refusal::at(REF_235, loc).expect("owned refusal 235")
}

fn r330_close_human_only() -> Refusal {
    Refusal::builder_at(REF_330, "forecast.investigate.close.human_only")
        .expect("owned refusal 330")
        .role_required(
            RoleId("human".into()),
            VerbId("forecast investigate close".into()),
        )
        .expect("valid role")
        .build()
        .expect("valid 330")
}

fn verify_strict_p8(raw: &str, loc: &str) -> Result<Value, Refusal> {
    let bytes = raw.as_bytes();
    let val = canonical::decode(bytes).map_err(|_| r218(loc))?;
    let canon = canonical::encode(&val).map_err(|_| r218(loc))?;
    if canon != bytes {
        return Err(r218(loc));
    }
    Ok(val)
}

fn monitor_kind_str(kind: MonitorKind) -> &'static str {
    match kind {
        MonitorKind::Coverage => "Coverage",
        MonitorKind::Race => "Race",
        MonitorKind::Drift => "Drift",
        MonitorKind::Cusum => "Cusum",
        MonitorKind::Aoa => "Aoa",
        MonitorKind::Staleness => "Staleness",
        MonitorKind::Conformal => "Conformal",
        MonitorKind::SequentialPit => "SequentialPit",
    }
}

fn parse_monitor_kind(raw: &str) -> Result<MonitorKind, Refusal> {
    match raw {
        "Coverage" | "coverage" => Ok(MonitorKind::Coverage),
        "Race" | "race" => Ok(MonitorKind::Race),
        "Drift" | "drift" => Ok(MonitorKind::Drift),
        "Cusum" | "cusum" => Ok(MonitorKind::Cusum),
        "Aoa" | "aoa" => Ok(MonitorKind::Aoa),
        "Staleness" | "staleness" => Ok(MonitorKind::Staleness),
        "Conformal" | "conformal" => Ok(MonitorKind::Conformal),
        "SequentialPit" | "SeqPit" | "seqpit" | "sequential_pit" => Ok(MonitorKind::SequentialPit),
        _ => Err(r110("forecast.monitor.unknown_kind")),
    }
}

fn null_basis_str(basis: NullBasis) -> &'static str {
    match basis {
        NullBasis::ConditionalMoments => "ConditionalMoments",
        NullBasis::RankExchangeability => "RankExchangeability",
        NullBasis::Diagnostic => "Diagnostic",
    }
}

fn design_value(design: UpdateDesign) -> Value {
    match design {
        UpdateDesign::QuarterMerge => Value::str("QuarterMerge"),
        UpdateDesign::SubQuarterSlice { m_b } => {
            obj([("SubQuarterSlice", obj([("m_b", m_b.to_value())]))])
        }
        UpdateDesign::FixedEpisodePeriods => Value::str("FixedEpisodePeriods"),
    }
}

fn span_label(rule: &ScoringRule) -> &'static str {
    match rule {
        ScoringRule::Crps { span, .. }
        | ScoringRule::Brier { span, .. }
        | ScoringRule::AuctionOutcome { span, .. } => match span {
            Span::Constant(_) => "Constant",
            Span::PerSlot => "PerSlot",
        },
        ScoringRule::Interval { .. } => "Interval",
        ScoringRule::LogDiagnostic => "LogDiagnostic",
    }
}

fn constant_span_value(rule: &ScoringRule) -> Option<f64> {
    match rule {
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
        } => Some(s.value()),
        _ => None,
    }
}

// ------------------------------------------------------------------------------------------------
// 1. M1 `forecast score --lane <l>` (BD-285)
// ------------------------------------------------------------------------------------------------

/// Request for S1 `forecast_registry::verbs::score` (`BD-285`, `B3D-WP-08-54`, `B3D-WP-08-58`).
#[derive(Clone, Debug)]
pub struct ScoreRequest<'a> {
    pub lane: &'a LaneId,
    pub receipt: &'a SettlementReceipt,
    pub audits: &'a [RankAudit],
    pub manifest: Option<&'a ExecutionManifestCheck<'a>>,
    pub mode: ScoreMode,
    pub wording_by_slot: &'a BTreeMap<ForecastId, &'static str>,
}

/// M1 `forecast score --lane <l>` library function returning canonical P-8 JSON bytes with its
/// committed `Anchor` (`BD-285`, `B3D-WP-08-54`, `B3D-WP-08-58`).
pub fn score(
    reg: &mut FcstRegistry,
    req: &ScoreRequest<'_>,
    caller: &Principal,
) -> Result<Vec<u8>, Refusal> {
    let raw = score_lane(
        reg,
        &ScoreLaneRequest {
            lane: req.lane,
            receipt: req.receipt,
            audits: req.audits,
            manifest: req.manifest,
            mode: req.mode,
            caller,
            wording_by_slot: req.wording_by_slot,
        },
    )?;
    let inner = canonical::decode(&raw).map_err(|_| r218("forecast.score.decode_inner"))?;
    let anchor = reg
        .open_fcst_journal()?
        .anchor()
        .map_err(map_store_err_to_refusal)?;
    let out = obj([
        ("anchor", anchor.to_value()),
        ("result", inner),
        ("world", reg.world().to_value()),
    ]);
    canonical::encode(&out).map_err(|_| r218("forecast.score.encode"))
}

/// CLI-adapter entry point decoding a canonical P-8 `score_unit` payload (either a raw
/// `FMT-SETTLE-2` `SettlementReceipt` or `{"audits": [...], "receipt": <FMT-SETTLE-2>}`)
/// and delegating directly to [`score`].
pub fn score_from_p8(
    reg: &mut FcstRegistry,
    lane: &LaneId,
    unit_p8: &[u8],
    mode: ScoreMode,
    caller: &Principal,
) -> Result<Vec<u8>, Refusal> {
    let val = canonical::decode(unit_p8).map_err(|_| r218("forecast.score.unit_p8"))?;
    let canon = canonical::encode(&val).map_err(|_| r218("forecast.score.unit_p8_canon"))?;
    if canon != unit_p8 {
        return Err(r218("forecast.score.unit_p8_noncanonical"));
    }
    let (receipt_bytes, audits) = if let Some(rec_val) = val.get("receipt") {
        let rbytes =
            canonical::encode(rec_val).map_err(|_| r218("forecast.score.receipt_encode"))?;
        let mut parsed_audits = Vec::new();
        if let Some(arr) = val.get("audits").and_then(Value::as_array) {
            for item in arr {
                let abytes = canonical::encode(item)
                    .map_err(|_| r218("forecast.score.audit_encode"))?;
                parsed_audits.push(RankAudit::from_p8(&abytes).map_err(|_| {
                    r218("forecast.score.audit_decode")
                })?);
            }
        }
        (rbytes, parsed_audits)
    } else {
        (unit_p8.to_vec(), Vec::new())
    };
    let receipt = match decode_settlement(&receipt_bytes)? {
        DecodedSettlement::V2(r) => r,
        DecodedSettlement::V1(_) => {
            return Err(
                Refusal::at(fforest_core::refusal::REF_229, "forecast.score.v1_receipt")
                    .expect("owned refusal 229"),
            );
        }
    };
    let empty_wording = BTreeMap::new();
    score(
        reg,
        &ScoreRequest {
            lane,
            receipt: &receipt,
            audits: &audits,
            manifest: None,
            mode,
            wording_by_slot: &empty_wording,
        },
        caller,
    )
}

// ------------------------------------------------------------------------------------------------
// 2. M1 `forecast lanes` (BD-770)
// ------------------------------------------------------------------------------------------------

/// Optional diagnostic planning metrics per lane supplied alongside committed `StudyRecord`s
/// for `forecast lanes` (`§10.9`, `BD-770`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaneDiagnostics {
    /// Diagnostic Kish `n_eff` (never used for admission; labelled `diagnostic`).
    pub n_eff: f64,
    /// Historical archive `FFOREST-REF-231` span-breach rate (0.0 when none observed).
    pub archive_231_rate: f64,
    /// For `Span::PerSlot` lanes, `max(s_i) / median_positive(s_i)` (`None` for constant-span lanes).
    pub per_slot_span_ratio: Option<f64>,
    /// Optional explicit anchor cut timestamp overriding the latest settlement / study calendar cut.
    pub last_cut_override: Option<ForestTime>,
}

/// Request for S1 `forecast_registry::verbs::lanes` (`BD-770`).
#[derive(Clone, Debug, Default)]
pub struct LanesRequest {
    pub lane: Option<LaneId>,
    pub diagnostics: BTreeMap<LaneId, LaneDiagnostics>,
}

fn lane_row_value(
    study_id: StudyId,
    study: &StudyRecord,
    settlements: &[CommittedSettlement],
    diag: Option<&LaneDiagnostics>,
) -> Value {
    let lane_settlements: Vec<&CommittedSettlement> = settlements
        .iter()
        .filter(|s| s.receipt.study == study_id && s.receipt.lane == study.lane)
        .collect();
    let raw_n: u64 = lane_settlements
        .iter()
        .map(|s| {
            s.receipt
                .slots
                .iter()
                .filter(|(_, st)| matches!(st, SlotState::Resolved { .. }))
                .count() as u64
        })
        .sum();
    let last_cut = diag
        .and_then(|d| d.last_cut_override)
        .or_else(|| lane_settlements.iter().map(|s| s.receipt.unit.cut).max())
        .or_else(|| study.calendar.first().copied())
        .unwrap_or(ForestTime::EPOCH);

    let diag_n_eff = diag.map_or(raw_n as f64, |d| d.n_eff);
    let archive_231_rate = diag.map_or(0.0, |d| d.archive_231_rate);
    let per_slot_ratio = diag.and_then(|d| d.per_slot_span_ratio);

    let (descriptive, power_val, n_req_val, projected_val, s_over_sd_val, rho_val) =
        match &study.power {
            None => (
                true,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
            ),
            Some(p) => {
                let raw_u32 = u32::try_from(raw_n).unwrap_or(u32::MAX);
                let proj = if p.rate_per_year == Ratio::ZERO {
                    "projected unknown".to_owned()
                } else {
                    format!(
                        "projected {}",
                        projected_date_string(raw_u32, p.n_req, last_cut, Some(p.rate_per_year))
                    )
                };
                let s_over_sd = constant_span_value(&study.scoring).and_then(|s| {
                    let sd = p.sd_d.as_f64();
                    (sd > 0.0 && sd.is_finite()).then_some(s / sd)
                });
                let p_obj = obj([
                    ("delta", p.delta.to_value()),
                    ("missing", p.missing.to_value()),
                    ("n_req", p.n_req.to_value()),
                    ("rate_per_year", p.rate_per_year.to_value()),
                    ("refused", p.refused.to_value()),
                    ("rho_upper", p.rho_upper.to_value()),
                    ("sd_d", p.sd_d.to_value()),
                ]);
                (
                    false,
                    p_obj,
                    p.n_req.to_value(),
                    Value::str(proj),
                    s_over_sd.map_or(Value::Null, |v| v.to_value()),
                    p.rho_upper.to_value(),
                )
            }
        };

    obj([
        ("admission_count_basis", Value::str("raw_n")),
        ("archive_231_rate", archive_231_rate.to_value()),
        ("descriptive", Value::Bool(descriptive)),
        ("design", design_value(study.design)),
        ("lane", study.lane.to_value()),
        (
            "n_eff",
            obj([
                ("diagnostic", Value::Bool(true)),
                ("value", diag_n_eff.to_value()),
            ]),
        ),
        ("n_req", n_req_val),
        (
            "per_slot_span_ratio",
            per_slot_ratio.map_or(Value::Null, |v| v.to_value()),
        ),
        ("power", power_val),
        ("projected_date", projected_val),
        ("raw_n", raw_n.to_value()),
        ("rho_limit", rho_val),
        ("s_over_sd", s_over_sd_val),
        ("span", Value::str(span_label(&study.scoring))),
        ("study", study_id.to_value()),
    ])
}

/// M1 `forecast lanes` library function (`BD-770`, `B3D-WP-08-46`, `B3D-WP-08-66`).
///
/// Reports each committed `StudyRecord`'s lane design, raw settled `n` (admission basis),
/// diagnostic `n_eff`, `n_req`, projected date (`"projected unknown"` at zero rate), `s/SD`,
/// `rho_limit`, archive 231 rate, and `PerSlot` `max(s_i)/median_positive(s_i)`. Never emits
/// a skill verdict. Unknown `--lane` refuses `FFOREST-REF-110` (exit 2).
pub fn lanes(
    reg: &FcstRegistry,
    req: &LanesRequest,
    _caller: Option<&Principal>,
) -> Result<Vec<u8>, Refusal> {
    let proj = reg.build_index()?;
    let anchor = proj.anchor().clone();
    let studies: BTreeMap<StudyId, StudyRecord> = proj
        .query(|states| {
            states
                .get(&CELL_FCST)
                .map(|s| s.studies.clone())
                .unwrap_or_default()
        })
        .value;
    let settlements = list_settlements(reg)?;

    let mut rows: Vec<(LaneId, StudyId, Value)> = Vec::new();
    for (sid, st) in &studies {
        if let Some(ref want_lane) = req.lane
            && &st.lane != want_lane
        {
            continue;
        }
        let diag = req.diagnostics.get(&st.lane);
        rows.push((
            st.lane.clone(),
            *sid,
            lane_row_value(*sid, st, &settlements, diag),
        ));
    }
    if req.lane.is_some() && rows.is_empty() {
        return Err(r110("forecast.lanes.unknown_lane"));
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let out = obj([
        ("anchor", anchor.to_value()),
        (
            "lanes",
            Value::Array(rows.into_iter().map(|(_, _, v)| v).collect()),
        ),
        ("world", reg.world().to_value()),
    ]);
    canonical::encode(&out).map_err(|_| r218("forecast.lanes.encode"))
}

// ------------------------------------------------------------------------------------------------
// 3. M1 `forecast monitor show` (BD-770)
// ------------------------------------------------------------------------------------------------

/// Request for S1 `forecast_registry::verbs::monitor_show` (`BD-770`, `B3D-WP-08-68`).
#[derive(Clone, Debug, Default)]
pub struct MonitorShowRequest {
    pub lane: Option<LaneId>,
    pub monitor: Option<String>,
    pub epoch: Option<u32>,
    /// Optional explicit `NullBasis` labels keyed by `MonitorKey`; defaults to `Diagnostic`
    /// for `Cusum` and `ConditionalMoments` for proof-backed monitors unless overridden.
    pub null_bases: BTreeMap<MonitorKey, NullBasis>,
    pub cursor: usize,
    pub limit: Option<usize>,
}

/// M1 `forecast monitor show` library function (`BD-770`, `B3D-WP-08-68`).
///
/// Returns every `MonitorKey` path across all epochs (keeping past epochs after rearm) with
/// ordered per-unit `ordinal`, `log_e`, `e_value`, and explicit `null_basis` / `diagnostic`
/// labels. Supports `--lane`, `--monitor`, `--epoch` filters and cursor/limit pagination.
pub fn monitor_show(
    reg: &FcstRegistry,
    req: &MonitorShowRequest,
    _caller: Option<&Principal>,
) -> Result<Vec<u8>, Refusal> {
    let want_kind = match &req.monitor {
        Some(raw) => Some(parse_monitor_kind(raw)?),
        None => None,
    };
    let anchor = reg
        .open_fcst_journal()?
        .anchor()
        .map_err(map_store_err_to_refusal)?;
    let settlements = list_settlements(reg)?;

    let mut paths: BTreeMap<MonitorKey, Vec<(u32, f64)>> = BTreeMap::new();
    for item in &settlements {
        if let Some(ref lane) = req.lane
            && &item.receipt.lane != lane
        {
            continue;
        }
        for (mk, log_e) in &item.receipt.monitors {
            if let Some(kind) = want_kind
                && mk.monitor != kind
            {
                continue;
            }
            if let Some(ep) = req.epoch
                && mk.epoch != ep
            {
                continue;
            }
            paths
                .entry(mk.clone())
                .or_default()
                .push((item.receipt.unit.ordinal, *log_e));
        }
    }

    let mut all_rows: Vec<Value> = Vec::with_capacity(paths.len());
    for (mk, mut pts) in paths {
        pts.sort_by_key(|(ord, _)| *ord);
        let basis = req.null_bases.get(&mk).copied().unwrap_or_else(|| {
            if mk.monitor == MonitorKind::Cusum {
                NullBasis::Diagnostic
            } else {
                NullBasis::ConditionalMoments
            }
        });
        let is_diag = matches!(basis, NullBasis::Diagnostic) || mk.monitor == MonitorKind::Cusum;
        let step_vals: Vec<Value> = pts
            .into_iter()
            .map(|(ord, log_e)| {
                let e_val = if log_e.is_finite() {
                    det::exp(log_e.clamp(-700.0, 700.0))
                } else {
                    0.0
                };
                obj([
                    ("e_value", e_val.to_value()),
                    ("log_e", log_e.to_value()),
                    ("ordinal", ord.to_value()),
                ])
            })
            .collect();
        all_rows.push(obj([
            ("diagnostic", Value::Bool(is_diag)),
            ("epoch", mk.epoch.to_value()),
            ("key", mk.to_value()),
            ("lane", mk.segment.lane.to_value()),
            ("monitor", Value::str(monitor_kind_str(mk.monitor))),
            ("null_basis", Value::str(null_basis_str(basis))),
            ("steps", Value::Array(step_vals)),
        ]));
    }

    let total = all_rows.len();
    let start = req.cursor.min(total);
    let end = match req.limit {
        Some(lim) => start.saturating_add(lim).min(total),
        None => total,
    };
    let next_cursor = if end < total {
        Value::Int(end as i128)
    } else {
        Value::Null
    };
    let page: Vec<Value> = all_rows.into_iter().skip(start).take(end - start).collect();

    let out = obj([
        ("anchor", anchor.to_value()),
        ("next_cursor", next_cursor),
        ("paths", Value::Array(page)),
        ("total", (total as u64).to_value()),
        ("world", reg.world().to_value()),
    ]);
    canonical::encode(&out).map_err(|_| r218("forecast.monitor.show.encode"))
}

// ------------------------------------------------------------------------------------------------
// 4. M1 `forecast investigate open|show|close` (BD-770)
// ------------------------------------------------------------------------------------------------

/// Lookup selector for `forecast investigate show` (`BD-770`, `B3D-WP-08-68`).
#[derive(Clone, Debug)]
pub enum CaseLookup {
    ById(CaseId),
    ByMonitorKeyJson(String),
}

/// Request for S1 `forecast_registry::verbs::investigate_open` (`BD-770`, `B3D-WP-08-68`).
#[derive(Clone, Debug)]
pub struct InvestigateOpenRequest {
    pub target: CaseLookup,
    pub probe_p8: Option<String>,
    pub dry_run: bool,
    pub expected_head: Option<ExpectedHead>,
    pub recorded_at: ForestTime,
}

/// Request for S1 `forecast_registry::verbs::investigate_show` (`BD-770`).
#[derive(Clone, Debug)]
pub struct InvestigateShowRequest {
    pub target: CaseLookup,
}

/// Mode for S1 `forecast_registry::verbs::investigate_close` (`B3D-WP-08-68`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InvestigateCloseMode {
    DryRun,
    Confirm(Digest32),
}

/// Request for S1 `forecast_registry::verbs::investigate_close` (`BD-770`, `B3D-WP-08-59`,
/// `B3D-WP-08-68`, `B3D-WP-09-26`).
pub struct InvestigateCloseRequest<'a> {
    pub case_id_hex: &'a str,
    pub disposition_p8: &'a str,
    pub mode: InvestigateCloseMode,
    pub human_act_body: Option<&'a HumanActBody>,
    pub human_keys: &'a HumanKeys,
    pub study_purpose: StudyPurpose,
    pub registered_members: &'a BTreeSet<MemberId>,
    pub correction_detail: Option<&'a Correction>,
    pub expected_head: Option<ExpectedHead>,
    pub recorded_at: ForestTime,
}

/// Parse a bare 64-lowercase-hex `CaseId` (`B3D-WP-01a-05`: `CaseId` has no prefix).
pub fn parse_case_id_hex(raw: &str) -> Result<CaseId, Refusal> {
    let trimmed = raw.trim();
    let dig = Digest32::from_hex_full(trimmed)
        .map_err(|_| r110("forecast.investigate.invalid_case_id"))?;
    Ok(CaseId(dig))
}

fn load_invcase_records(
    store: &InvestigationStore,
) -> Result<Vec<(u64, Digest32, InvCaseRecord)>, Refusal> {
    let fcst = CellJournal::open(
        store.base(),
        CELL_FCST,
        store.world().clone(),
        store.options().clone(),
    )
    .map_err(|_| r218("forecast.investigate.journal_open"))?;
    let cas = CasStore::open(store.base()).map_err(|_| r218("forecast.investigate.cas_open"))?;
    let records = fcst
        .records()
        .map_err(|_| r218("forecast.investigate.records"))?;
    let mut out = Vec::new();
    for rec in &records {
        if rec.kind != RecordKind::Investigation {
            continue;
        }
        let bytes = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| r218("forecast.investigate.cas_body"))?;
        let parsed = decode_invcase_record(&bytes)?;
        let dig = invcase_record_digest(&parsed)?;
        out.push((rec.seq, dig, parsed));
    }
    Ok(out)
}

fn resolve_target_case_id(
    store: &InvestigationStore,
    target: &CaseLookup,
) -> Result<CaseId, Refusal> {
    match target {
        CaseLookup::ById(id) => Ok(*id),
        CaseLookup::ByMonitorKeyJson(raw) => {
            let val = verify_strict_p8(raw, "forecast.investigate.monitor_key_p8")?;
            let mk =
                MonitorKey::from_value(&val).map_err(|_| r218("forecast.investigate.monitor_key"))?;
            let records = load_invcase_records(store)?;
            for (_, _, rec) in records.iter().rev() {
                if rec.case.key == mk {
                    return Ok(rec.case.id);
                }
            }
            Err(open_missing_case_refusal())
        }
    }
}

fn case_to_value(case: &InvestigationCase) -> Value {
    case.to_value()
}

/// Compute the deterministic confirmation digest for `forecast investigate close --dry-run` /
/// `--confirm <digest>` (`B3D-WP-08-68`).
pub fn investigate_close_plan_digest(
    case_id: CaseId,
    disposition: &CaseDisposition,
    head: &ExpectedHead,
) -> Result<Digest32, Refusal> {
    let val = obj([
        ("case", case_id.to_value()),
        ("disposition", disposition.to_value()),
        ("head_digest", head.digest.to_value()),
        ("head_epoch", head.epoch.to_value()),
        ("head_seq", head.seq.to_value()),
    ]);
    let bytes = canonical::encode(&val).map_err(|_| r218("forecast.investigate.close_plan"))?;
    Ok(Digest32::derive(FORMAT_INVESTIGATE_CLOSE_PLAN, &bytes))
}

/// M1 `forecast investigate open` library function (`BD-770`, `B3D-WP-08-61`, `B3D-WP-08-68`).
///
/// Opens an `Alarmed` case idempotently (repeat returns byte-identical JSON and 1 transition
/// record) and optionally appends a `ProbeRef` when `probe_p8` is provided.
pub fn investigate_open(
    store: &mut InvestigationStore,
    req: &InvestigateOpenRequest,
    caller: Option<&Principal>,
) -> Result<Vec<u8>, Refusal> {
    let Some(principal) = caller else {
        return Err(r235("forecast.investigate.open.missing_principal"));
    };

    let cid = resolve_target_case_id(store, &req.target)?;
    let probe = match &req.probe_p8 {
        Some(raw) => {
            let val = verify_strict_p8(raw, "forecast.investigate.probe_p8")?;
            Some(ProbeRef::from_value(&val).map_err(|_| r218("forecast.investigate.probe"))?)
        }
        None => None,
    };

    let expected = match req.expected_head {
        Some(h) => h,
        None => store.fcst_expected_head()?,
    };

    if req.dry_run {
        let cur = store.case(cid)?;
        let Some(case) = cur.value else {
            return Err(open_missing_case_refusal());
        };
        let out = obj([
            ("anchor", cur.anchor.to_value()),
            ("case", case_to_value(&case)),
            ("committed", Value::Bool(false)),
            ("mode", Value::str("dry_run")),
            ("world", cur.world.to_value()),
        ]);
        return canonical::encode(&out).map_err(|_| r218("forecast.investigate.open_dry"));
    }

    let (case, rec_digest) = if let Some(p) = probe {
        store.add_probe(cid, p, Some(principal), expected, req.recorded_at)?
    } else {
        store.open_case(cid, principal.clone(), expected, req.recorded_at)?
    };

    let anchor = store.current_anchor()?;
    let out = obj([
        ("anchor", anchor.to_value()),
        ("case", case_to_value(&case)),
        ("committed", Value::Bool(true)),
        ("record_digest", rec_digest.to_value()),
        ("world", store.world().to_value()),
    ]);
    canonical::encode(&out).map_err(|_| r218("forecast.investigate.open_encode"))
}

/// M1 `forecast investigate show` library function (`BD-770`, `B3D-WP-08-60`).
///
/// Looks up by `CaseId` (64 lowercase hex) or `MonitorKey` (P-8 JSON), reads the latest
/// `FMT-INVCASE-1` record, and follows its `prev` chain to return the complete transition history.
pub fn investigate_show(
    store: &InvestigationStore,
    req: &InvestigateShowRequest,
    _caller: Option<&Principal>,
) -> Result<Vec<u8>, Refusal> {
    let cid = resolve_target_case_id(store, &req.target)?;
    let anchored = store.case(cid)?;
    let Some(case) = anchored.value else {
        return Err(open_missing_case_refusal());
    };

    let all = load_invcase_records(store)?;
    let by_dig: BTreeMap<Digest32, (u64, InvCaseRecord)> = all
        .iter()
        .map(|(seq, dig, rec)| (*dig, (*seq, rec.clone())))
        .collect();
    let latest_dig = all
        .iter()
        .rev()
        .find(|(_, _, rec)| rec.case.id == cid)
        .map(|(_, dig, _)| *dig);

    let mut chain: Vec<(u64, Digest32, InvCaseRecord)> = Vec::new();
    let mut cur = latest_dig;
    let mut visited = BTreeSet::new();
    while let Some(d) = cur {
        if !visited.insert(d) {
            break;
        }
        if let Some((seq, rec)) = by_dig.get(&d) {
            cur = rec.prev;
            chain.push((*seq, d, rec.clone()));
        } else {
            break;
        }
    }
    chain.reverse();

    let history_vals: Vec<Value> = chain
        .into_iter()
        .map(|(seq, dig, rec)| {
            obj([
                ("prev", rec.prev.map_or(Value::Null, |p| p.to_value())),
                ("record_digest", dig.to_value()),
                ("seq", seq.to_value()),
                ("state", rec.case.state.to_value()),
            ])
        })
        .collect();

    let out = obj([
        ("anchor", anchored.anchor.to_value()),
        ("case", case_to_value(&case)),
        ("history", Value::Array(history_vals)),
        ("world", anchored.world.to_value()),
    ]);
    canonical::encode(&out).map_err(|_| r218("forecast.investigate.show_encode"))
}

/// M1 `forecast investigate close` library function (`BD-770`, `B3D-WP-08-59`, `B3D-WP-08-68`,
/// `B3D-WP-09-26`).
///
/// Enforces Human-only (`FFOREST-REF-330`, exit 7) BEFORE any other check with zero writes.
/// Consumes only a BD-063 `VerifiedHumanAct` (`247`/`325`), enforces catch-all floor (`490`),
/// illegal transition (`110`), stale head (`238`), and canonical P-8 input (`218`).
pub fn investigate_close(
    store: &mut InvestigationStore,
    req: &InvestigateCloseRequest<'_>,
    caller: Option<&Principal>,
) -> Result<Vec<u8>, Refusal> {
    let Some(principal) = caller else {
        return Err(r235("forecast.investigate.close.missing_principal"));
    };
    if !matches!(principal, Principal::Human { .. }) {
        return Err(r330_close_human_only());
    }

    let cid = parse_case_id_hex(req.case_id_hex)?;
    let disp_val = verify_strict_p8(req.disposition_p8, "forecast.investigate.disposition_p8")?;
    let disposition = CaseDisposition::from_value(&disp_val)
        .map_err(|_| r218("forecast.investigate.disposition"))?;

    let expected = match req.expected_head {
        Some(h) => h,
        None => store.fcst_expected_head()?,
    };
    let plan_dig = investigate_close_plan_digest(cid, &disposition, &expected)?;

    match req.mode {
        InvestigateCloseMode::DryRun => {
            let cur = store.case(cid)?;
            let Some(case) = cur.value else {
                return Err(open_missing_case_refusal());
            };
            let out = obj([
                ("anchor", cur.anchor.to_value()),
                ("case", case_to_value(&case)),
                ("committed", Value::Bool(false)),
                ("confirm_digest", plan_dig.to_value()),
                ("disposition", disposition.to_value()),
                ("mode", Value::str("dry_run")),
                ("world", cur.world.to_value()),
            ]);
            canonical::encode(&out).map_err(|_| r218("forecast.investigate.close_dry"))
        }
        InvestigateCloseMode::Confirm(supplied) => {
            if supplied != plan_dig {
                return Err(r218("forecast.investigate.confirm_digest_mismatch"));
            }
            let outcome = store.close(S1CloseRequest {
                case_id: cid,
                caller: principal,
                human_act_body: req.human_act_body,
                human_keys: req.human_keys,
                disposition,
                study_purpose: req.study_purpose,
                registered_members: req.registered_members,
                correction_detail: req.correction_detail,
                expected_fcst_head: expected,
                recorded_at: req.recorded_at,
            })?;
            let h0_prime = outcome
                .derived_catch_all
                .as_ref()
                .and_then(|(c, _)| c.uu.as_ref())
                .and_then(|u| match u {
                    fforest_claim::uu::UuTerm::CatchAll { h0 } => Some(*h0),
                    _ => None,
                });
            let anchor = store.current_anchor()?;
            let out = obj([
                ("anchor", anchor.to_value()),
                ("case_id", cid.to_value()),
                ("case_record_digest", outcome.case_record_digest.to_value()),
                ("committed", Value::Bool(true)),
                ("confirm_digest", plan_dig.to_value()),
                (
                    "h0_prime",
                    h0_prime.map_or(Value::Null, |h| h.to_value()),
                ),
                ("human_act_id", outcome.human_act_id.to_value()),
                ("mode", Value::str("confirm")),
                (
                    "superseded_claims",
                    Value::Array(
                        outcome
                            .superseded_claims
                            .iter()
                            .map(|c| c.to_value())
                            .collect(),
                    ),
                ),
                ("world", store.world().to_value()),
            ]);
            canonical::encode(&out).map_err(|_| r218("forecast.investigate.close_encode"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast_registry::settle::commit_settlement;
    use crate::humanact::{HumanKeyRow, synthetic_keypair};
    use crate::ledger::store::{StorageModel, StoreOptions};
    use crate::witness::{WitnessKind, WitnessReceipt, head_manifest};
    use fforest_claim::claim::provenance::ProvenanceNode;
    use fforest_claim::claim::representation::Representation;
    use fforest_claim::claim::support::{Additivity, SpatialSupport, Support, TemporalSupport};
    use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
    use fforest_claim::measurand::MeasurandFamily;
    use fforest_claim::uu::UuTerm;
    use fforest_core::authz::Label;
    use fforest_core::data_contract::{LicenceTier, OutcomeVintageRule};
    use fforest_core::ids::{
        CELL_CLAIM, ClaimId, FamilyDigest, HostId, MeasurementId, MethodEditionId, PersonId,
        QuestionId, RegionId, ResolverId, SessionId, Sha256, SnapshotId, SubjectRef, TenantId,
        TruthCommitment, Url, WorldId, WorldKind,
    };
    use fforest_core::kernelctl::DeterminismClass;
    use fforest_core::refusal::{REF_247, REF_325, REF_490};
    use fforest_core::snapshot::DocRef;
    use fforest_core::time::{Days, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource};
    use fforest_core::units::{
        BasisSet, DistSpec, EvidenceClass, ExactQty, FamilyKind, Interval, MeasUnit, MeasurandId,
        QtySpec, QuantityKind, ValidityBox,
    };
    use fforest_verify::forecast::investigation::{AlarmCandidate, CLOSE_ACT_NAME, close_subject};
    use fforest_verify::forecast::settle::{
        MonitorSet, SlotInput, StudyView, settle_unit,
    };
    use fforest_verify::forecast::study::{LanePower, TestRegime};
    use fforest_verify::forecast::{CorrectionTag, ForecasterIdentity, SegmentKey};
    use fforest_verify::monitors::forestry::{NullContract, PairwiseRace, ProofAdmission};
    use fforest_verify::monitors::seqpit::UpdateUnit;
    use fforest_verify::scores::{LossSpan, RaceEstimand, SlotWeights};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/wp08-tests")
            .join(format!("ff-m1v-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn writable_opts() -> StoreOptions {
        let evidence = Digest32::derive("BD-770/test/storage", b"ext4-or-apfs");
        let storage_model = if cfg!(target_os = "macos") {
            StorageModel::RecordedApfsDarwinAarch64 { evidence }
        } else {
            StorageModel::RecordedExt4LinuxX86_64 { evidence }
        };
        StoreOptions {
            storage_model,
            ..StoreOptions::default()
        }
    }

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32([0x70; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x71; 32])),
                Digest32([0x72; 32]),
                Vec::new(),
                HostId::new("m1-verbs-sealer").unwrap(),
            )
            .unwrap(),
        }
    }

    fn real_world() -> WorldKind {
        WorldKind::Real {
            tenant: TenantId::new("public").unwrap(),
        }
    }

    fn human() -> Principal {
        Principal::Human {
            person: PersonId::new("alice").unwrap(),
            role: RoleId::new("steward").unwrap(),
        }
    }

    fn agent() -> Principal {
        Principal::Agent {
            program: "agent-cli".into(),
            model: "m1".into(),
            version: "1".into(),
            session: SessionId::new("s-770").unwrap(),
        }
    }

    fn ts_days(d: i64) -> ForestTime {
        ForestTime::from_micros(d * 86_400_000_000)
    }

    fn fc() -> ForecasterIdentity {
        ForecasterIdentity::new(
            Digest32([1; 32]),
            Digest32([2; 32]),
            Digest32([3; 32]),
            Digest32([4; 32]),
            Digest32([5; 32]),
            Digest32([6; 32]),
        )
    }

    fn seg(lane: &str) -> SegmentKey {
        SegmentKey::for_forecaster(
            FamilyKind::World,
            MeasurandId::new(
                QuantityKind::Price,
                MethodEditionId::new("ttpt-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
            LaneId::new(lane).unwrap(),
            RegionId::new("us-south").unwrap(),
            Days(90),
            &fc(),
            CorrectionTag::Raw,
        )
    }

    fn make_study(lane: &str, power: Option<LanePower>) -> StudyRecord {
        let s = seg(lane);
        let q1 = QuestionId(Digest32::derive("BD-770/test/q1", lane.as_bytes()));
        let q2 = QuestionId(Digest32::derive("BD-770/test/q2", lane.as_bytes()));
        StudyRecord {
            version: 1,
            lane: s.lane.clone(),
            calendar: vec![ts_days(14), ts_days(104)],
            roster: vec![(ts_days(14), q1), (ts_days(104), q2)],
            design: UpdateDesign::SubQuarterSlice { m_b: 2 },
            estimand: s.estimand,
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(s.region.clone()),
                time: TemporalSupport::Span(Interval::new(ts_days(0), ts_days(365)).unwrap()),
                cluster: None,
            },
            family: FamilyKind::World,
            region: s.region,
            horizon: Days(90),
            resolver: ResolverId::new("wa-dnr-v1").unwrap(),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            scoring: ScoringRule::Crps {
                span: Span::Constant(LossSpan::from_ratio(Ratio::new(5, 1).unwrap()).unwrap()),
                weights: SlotWeights::Equal,
            },
            domain: Some(Interval::new(0.0, 100.0).unwrap()),
            regime: TestRegime::AnytimeValid,
            clusters: vec![("c1".into(), 2)],
            hindcast_weight: Ratio::new(1, 2).unwrap(),
            tolerances: vec![],
            power,
            purpose: StudyPurpose::Calibration,
        }
    }

    fn fresh_monitors(s: &SegmentKey, epoch: u32) -> MonitorSet {
        let c = NullContract {
            monitor: MonitorKind::Race,
            basis: NullBasis::ConditionalMoments,
            order_and_scope: Digest32([0x10; 32]),
            filtration: Digest32([0x11; 32]),
            predictable_bets: Digest32([0x12; 32]),
            moment_or_exchangeability: Digest32([0x13; 32]),
            missingness: Digest32([0x14; 32]),
            randomization: Digest32([0x15; 32]),
            dependence: Digest32([0x16; 32]),
            validity_review: Some(DocRef::ReferenceOnly {
                locator: Url::parse("urn:fforest:review:m1v").unwrap(),
                sha256: Sha256([0x77; 32]),
                licence: LicenceTier::T1PublicDomain,
            }),
            alpha: Some(Ratio::new(1, 40).unwrap()),
        };
        let adm = ProofAdmission::ReviewedConditionalMoments {
            contract: c.digest().unwrap(),
        };
        let race = PairwiseRace::new(c, RaceEstimand::WeightedRawScore, adm).unwrap();
        MonitorSet::new(
            MonitorKey {
                segment: s.clone(),
                monitor: MonitorKind::Race,
                epoch,
            },
            race,
        )
    }

    fn refclass_toml(floor_num: i64, floor_den: u64) -> String {
        format!("[[uu_floor]]\nfamily = \"World\"\nh_min = \"{floor_num}/{floor_den}\"\n")
    }

    fn make_catch_all_claim(world: &WorldKind, h0: Ratio, at: ForestTime) -> Claim {
        let valid = Interval::new(at, ForestTime::from_micros(at.as_micros() + 86_400_000_000)).unwrap();
        let rb = TimeBounds::new(
            at,
            at,
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap();
        let doc = DocRef::ReferenceOnly {
            locator: Url::parse("urn:fforest:doc:m1v").unwrap(),
            sha256: Sha256([0x55; 32]),
            licence: LicenceTier::T1PublicDomain,
        };
        let (prov, spill) =
            ProvenanceNode::from_edges(vec![], Digest32([0xCA; 32]), vec![], vec![doc])
                .unwrap()
                .into_parts();
        let draft = ClaimDraft {
            world: world.clone(),
            subject: SubjectRef(Digest32([0xCB; 32])),
            measurand: MeasurandId::new(
                QuantityKind::Price,
                MethodEditionId::new("ttpt-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: MeasUnit(21),
                bases: BasisSet::new(),
                scale: Some(2),
            },
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(RegionId::new("us-south").unwrap()),
                time: TemporalSupport::Span(valid),
                cluster: None,
            },
            additivity: Additivity::NonAdditive { rule: None },
            repr: Representation::Closed(DistSpec::Dirac {
                at: ExactQty::new(100, 2, MeasUnit(21)),
                basis: Digest32([0xCA; 32]),
            }),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: Some(UuTerm::CatchAll { h0 }),
            validity: ValidityBox::new(vec![]).unwrap(),
            provenance: prov,
            provenance_spill: spill,
            confidentiality: Label::public(),
            origin: human(),
            forecast: None,
            time: TemporalStamp {
                valid,
                collected: None,
                available: rb,
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: 1,
                    at: rb,
                },
                vintage: None,
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        };
        Claim::new(
            draft,
            &[],
            TransformCap::leaf(Digest32([0xCA; 32]), EvidenceClass::Elicited, false),
        )
        .unwrap()
    }

    fn setup_alarmed(
        tag: &str,
        world: WorldKind,
        with_catch_all: bool,
    ) -> (InvestigationStore, CaseId, MonitorKey, [u8; 32], HumanKeys) {
        let dir = temp_dir(tag);
        let mut store = InvestigationStore::open(&dir, world.clone(), writable_opts()).unwrap();
        store.set_floors(refclass_toml(1, 20).as_bytes()).unwrap();
        let s = seg("auction.wa_dnr");
        if with_catch_all {
            let cl = make_catch_all_claim(&world, Ratio::new(3, 20).unwrap(), ts_days(1));
            let cid = store.commit_claim(&cl, human(), ts_days(1)).unwrap();
            store.register_segment_catch_all(s.clone(), cid);
        }
        let mk = MonitorKey {
            segment: s,
            monitor: MonitorKind::Coverage,
            epoch: 0,
        };
        let h0 = store.fcst_expected_head().unwrap();
        let ids = store
            .commit_alarms(
                Digest32([0x51; 32]),
                &[AlarmCandidate {
                    key: mk.clone(),
                    basis: NullBasis::ConditionalMoments,
                    e: 103.45,
                    threshold: 100.0,
                }],
                &agent(),
                h0,
                ts_days(10),
            )
            .unwrap();
        let seed = [0x77u8; 32];
        let (pubk, kid) = synthetic_keypair(&seed);
        let world_name = match &world {
            WorldKind::Sim { .. } => "Sim",
            WorldKind::Replay { .. } => "Replay",
            WorldKind::Shadow { .. } => "Shadow",
            WorldKind::Real { .. } => "Real",
        };
        let hkeys = HumanKeys::from_rows(vec![HumanKeyRow {
            person: PersonId::new("alice").unwrap(),
            key_id: kid,
            public_key: pubk,
            worlds: vec![world_name.to_owned()],
            not_before: ts_days(0),
            not_after: ts_days(1000),
        }])
        .unwrap();
        (store, ids[0], mk, seed, hkeys)
    }

    fn sign_close(
        seed: &[u8; 32],
        cid: CaseId,
        disp: &CaseDisposition,
        effective: ForestTime,
    ) -> HumanActBody {
        let subj = close_subject(cid, disp);
        HumanActBody::sign_with_seed(seed, human(), cid.0, subj, effective, CLOSE_ACT_NAME).unwrap()
    }

    fn record_sim_witness(store: &mut InvestigationStore, at: ForestTime) {
        let anchor = store.current_anchor().unwrap();
        let manifest = head_manifest(&anchor);
        let rec = WitnessReceipt {
            head: anchor,
            manifest,
            witness: WitnessKind::HarnessVirtual,
            token: b"sim-witness".to_vec(),
            at: TimeBounds::new(
                at,
                at,
                TimeEvidence {
                    source: TimeSource::HostClock,
                    receipt: None,
                },
            )
            .unwrap(),
        };
        store.record_witness_receipt(&rec, at).unwrap();
    }

    #[test]
    fn lanes_reports_required_fields_and_neff_is_diagnostic_and_date_matches_fixture() {
        let dir = temp_dir("lanes_all");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).unwrap();
        // rate = 872 / 3 ~= 290.67 sales/yr, n_req = 394 from week 2 -> ~16.7 months.
        let p = LanePower {
            delta: Ratio::new(1, 5).unwrap(),
            sd_d: Ratio::ONE,
            rho_upper: Ratio::new(68, 10_000).unwrap(),
            missing: Ratio::ZERO,
            refused: Ratio::ZERO,
            rate_per_year: Ratio::new(872, 3).unwrap(),
            n_req: 394,
        };
        let st = make_study("auction.wa_dnr", Some(p));
        let h0 = reg.expected_head().unwrap();
        let _ = reg.commit_study(&st, human(), h0).unwrap();

        // Add descriptive study (power = None) and zero-rate study.
        let st_desc = make_study("ttpt.pine_saw", None);
        let h1 = reg.expected_head().unwrap();
        let _ = reg.commit_study(&st_desc, human(), h1).unwrap();

        let p0 = LanePower {
            rate_per_year: Ratio::ZERO,
            ..p
        };
        let st_zero = make_study("wpu0811.ppi", Some(p0));
        let h2 = reg.expected_head().unwrap();
        let _ = reg.commit_study(&st_zero, human(), h2).unwrap();

        let mut diags = BTreeMap::new();
        diags.insert(
            LaneId::new("auction.wa_dnr").unwrap(),
            LaneDiagnostics {
                n_eff: 14.5,
                archive_231_rate: 0.002,
                per_slot_span_ratio: Some(3.25),
                last_cut_override: Some(ForestTime::from_micros(1_767_225_600_000_000)),
            },
        );
        let bytes = lanes(
            &reg,
            &LanesRequest {
                lane: None,
                diagnostics: diags,
            },
            Some(&agent()),
        )
        .unwrap();
        // Canonical P-8 byte-identical re-encode.
        let val = canonical::decode(&bytes).unwrap();
        assert_eq!(canonical::encode(&val).unwrap(), bytes);

        let arr = val.get("lanes").unwrap().as_array().unwrap();
        assert_eq!(arr.len(), 3);
        let wa = &arr[0];
        assert_eq!(wa.get("lane").unwrap().as_str(), Some("auction.wa_dnr"));
        assert_eq!(wa.get("admission_count_basis").unwrap().as_str(), Some("raw_n"));
        assert_eq!(wa.get("n_eff").unwrap().get("diagnostic"), Some(&Value::Bool(true)));
        assert_eq!(wa.get("n_req"), Some(&Value::Int(394)));
        assert!(wa.get("projected_date").unwrap().as_str().unwrap().starts_with("projected 2027-05-"));
        assert_eq!(wa.get("s_over_sd"), Some(&Value::Int(5)));
        assert_eq!(wa.get("archive_231_rate"), Some(&Value::Float(0.002)));
        assert_eq!(wa.get("per_slot_span_ratio"), Some(&Value::Float(3.25)));

        let desc = &arr[1];
        assert_eq!(desc.get("descriptive"), Some(&Value::Bool(true)));
        assert_eq!(desc.get("n_req"), Some(&Value::Null));
        assert_eq!(desc.get("projected_date"), Some(&Value::Null));

        let zero = &arr[2];
        assert_eq!(zero.get("projected_date").unwrap().as_str(), Some("projected unknown"));

        // Unknown lane refuses 110 (exit 2).
        let e110 = lanes(
            &reg,
            &LanesRequest {
                lane: Some(LaneId::new("missing.lane").unwrap()),
                diagnostics: BTreeMap::new(),
            },
            Some(&agent()),
        )
        .unwrap_err();
        assert_eq!(e110.code(), REF_110);
        assert_eq!(e110.exit().0, 2);

        // Lane id from `lanes` feeds directly into `score`!
        let lane_id = LaneId::new(wa.get("lane").unwrap().as_str().unwrap()).unwrap();
        let s = seg(lane_id.as_str());
        let mut mons = fresh_monitors(&s, 0);
        let view = StudyView {
            record: st,
            record_digest: Digest32([0x90; 32]),
            segment: s,
            slots: vec![],
            null: Digest32([0x91; 32]),
            null_basis: NullBasis::ConditionalMoments,
            width: Some(100.0),
        };
        let r0 = settle_unit(
            &view,
            &UpdateUnit {
                ordinal: 0,
                cut: ts_days(14),
                snapshots: vec![SnapshotId(Digest32([1; 32]))],
            },
            &[SlotInput {
                forecast: ForecastId(Digest32([1; 32])),
                state: SlotState::Resolved {
                    resolution: ClaimId(Digest32([1; 32])),
                },
                base_loss: Some(Ratio::new(4, 5).unwrap()),
                cand_loss: Some(Ratio::new(1, 5).unwrap()),
                span: Ratio::new(5, 1).unwrap(),
                weight: Ratio::ONE,
                coverage_obs: None,
                pit: None,
            }],
            &mut mons,
            &[],
        )
        .unwrap();
        let wmap = BTreeMap::new();
        let dry = score(
            &mut reg,
            &ScoreRequest {
                lane: &lane_id,
                receipt: &r0,
                audits: &[],
                manifest: None,
                mode: ScoreMode::DryRun,
                wording_by_slot: &wmap,
            },
            &agent(),
        )
        .unwrap();
        let dry_v = canonical::decode(&dry).unwrap();
        assert_eq!(canonical::encode(&dry_v).unwrap(), dry);
        assert!(dry_v.get("anchor").is_some());
    }

    #[test]
    fn monitor_show_selectors_pagination_and_keeps_old_epoch() {
        let dir = temp_dir("mon_show");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).unwrap();
        let s = seg("auction.wa_dnr");
        let st = make_study("auction.wa_dnr", None);
        let view = StudyView {
            record: st,
            record_digest: Digest32([0x90; 32]),
            segment: s.clone(),
            slots: vec![],
            null: Digest32([0x91; 32]),
            null_basis: NullBasis::ConditionalMoments,
            width: Some(100.0),
        };
        let slot = |b: u8| SlotInput {
            forecast: ForecastId(Digest32([b; 32])),
            state: SlotState::Resolved {
                resolution: ClaimId(Digest32([b; 32])),
            },
            base_loss: Some(Ratio::new(4, 5).unwrap()),
            cand_loss: Some(Ratio::new(1, 5).unwrap()),
            span: Ratio::new(5, 1).unwrap(),
            weight: Ratio::ONE,
            coverage_obs: None,
            pit: None,
        };
        let mut m0 = fresh_monitors(&s, 0);
        let r0 = settle_unit(
            &view,
            &UpdateUnit {
                ordinal: 0,
                cut: ts_days(14),
                snapshots: vec![SnapshotId(Digest32([1; 32]))],
            },
            &[slot(1)],
            &mut m0,
            &[],
        )
        .unwrap();
        let h0 = reg.expected_head().unwrap();
        commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h0).unwrap();

        // Rearm: epoch 1 settled at ordinal 1; epoch 0 path MUST remain intact!
        let mut m1 = fresh_monitors(&s, 1);
        let mut r1 = settle_unit(
            &view,
            &UpdateUnit {
                ordinal: 0,
                cut: ts_days(104),
                snapshots: vec![SnapshotId(Digest32([2; 32]))],
            },
            &[slot(2)],
            &mut m1,
            &[],
        )
        .unwrap();
        r1.unit.ordinal = 1;
        let h1 = reg.expected_head().unwrap();
        commit_settlement(&mut reg, &r1, &[], None, Some(agent()), h1).unwrap();

        let all = monitor_show(&reg, &MonitorShowRequest::default(), Some(&agent())).unwrap();
        let all_v = canonical::decode(&all).unwrap();
        assert_eq!(canonical::encode(&all_v).unwrap(), all);
        assert_eq!(all_v.get("total"), Some(&Value::Int(2)));

        // Paginate 1 item at a time.
        let p0 = monitor_show(
            &reg,
            &MonitorShowRequest {
                limit: Some(1),
                ..MonitorShowRequest::default()
            },
            Some(&agent()),
        )
        .unwrap();
        let p0_v = canonical::decode(&p0).unwrap();
        assert_eq!(p0_v.get("next_cursor"), Some(&Value::Int(1)));

        // Filter by epoch = 0.
        let ep0 = monitor_show(
            &reg,
            &MonitorShowRequest {
                epoch: Some(0),
                monitor: Some("Race".into()),
                lane: Some(LaneId::new("auction.wa_dnr").unwrap()),
                ..MonitorShowRequest::default()
            },
            Some(&agent()),
        )
        .unwrap();
        let ep0_v = canonical::decode(&ep0).unwrap();
        assert_eq!(ep0_v.get("paths").unwrap().as_array().unwrap().len(), 1);
    }

    #[test]
    fn investigate_open_show_probe_and_close_guards() {
        let (mut store, cid, mk, seed, hkeys) = setup_alarmed("inv_verbs", sim_world(), true);
        let mk_json = String::from_utf8(canonical::encode(&mk.to_value()).unwrap()).unwrap();

        // Missing principal refuses 235.
        let e235 = investigate_open(
            &mut store,
            &InvestigateOpenRequest {
                target: CaseLookup::ByMonitorKeyJson(mk_json.clone()),
                probe_p8: None,
                dry_run: false,
                expected_head: None,
                recorded_at: ts_days(20),
            },
            None,
        )
        .unwrap_err();
        assert_eq!(e235.code(), REF_235);

        // Open by MonitorKey (idempotent on repeat!).
        let open1 = investigate_open(
            &mut store,
            &InvestigateOpenRequest {
                target: CaseLookup::ByMonitorKeyJson(mk_json.clone()),
                probe_p8: None,
                dry_run: false,
                expected_head: None,
                recorded_at: ts_days(20),
            },
            Some(&agent()),
        )
        .unwrap();
        let open2 = investigate_open(
            &mut store,
            &InvestigateOpenRequest {
                target: CaseLookup::ById(cid),
                probe_p8: None,
                dry_run: false,
                expected_head: None,
                recorded_at: ts_days(21),
            },
            Some(&agent()),
        )
        .unwrap();
        assert_eq!(open1, open2, "idempotent open is byte-identical");

        // Open on unalarmed MonitorKey refuses 110 (exit 2) with state in fix_hint.
        let mut other_mk = mk.clone();
        other_mk.epoch = 99;
        let other_json = String::from_utf8(canonical::encode(&other_mk.to_value()).unwrap()).unwrap();
        let e110 = investigate_open(
            &mut store,
            &InvestigateOpenRequest {
                target: CaseLookup::ByMonitorKeyJson(other_json),
                probe_p8: None,
                dry_run: false,
                expected_head: None,
                recorded_at: ts_days(22),
            },
            Some(&agent()),
        )
        .unwrap_err();
        assert_eq!(e110.code(), REF_110);
        assert_eq!(e110.exit().0, 2);

        // Append ProbeRef via open --probe.
        let probe = ProbeRef {
            measurement: MeasurementId::new("probe-residual").unwrap(),
            proposed_by: agent(),
            doc: DocRef::ReferenceOnly {
                locator: Url::parse("urn:fforest:doc:probe-m1").unwrap(),
                sha256: Sha256([0x44; 32]),
                licence: LicenceTier::T1PublicDomain,
            },
        };
        let probe_json = String::from_utf8(canonical::encode(&probe.to_value()).unwrap()).unwrap();
        let _ = investigate_open(
            &mut store,
            &InvestigateOpenRequest {
                target: CaseLookup::ById(cid),
                probe_p8: Some(probe_json),
                dry_run: false,
                expected_head: None,
                recorded_at: ts_days(23),
            },
            Some(&agent()),
        )
        .unwrap();

        // Show by CaseId and by MonitorKey return identical canonical P-8 bytes!
        let show_id = investigate_show(
            &store,
            &InvestigateShowRequest {
                target: CaseLookup::ById(cid),
            },
            Some(&agent()),
        )
        .unwrap();
        let show_mk = investigate_show(
            &store,
            &InvestigateShowRequest {
                target: CaseLookup::ByMonitorKeyJson(mk_json),
            },
            Some(&agent()),
        )
        .unwrap();
        assert_eq!(show_id, show_mk);
        let sv = canonical::decode(&show_id).unwrap();
        assert_eq!(canonical::encode(&sv).unwrap(), show_id);
        assert_eq!(sv.get("history").unwrap().as_array().unwrap().len(), 3);

        // Agent close refuses 330 (exit 7) BEFORE any other check, head unchanged!
        let head_before = store.fcst_expected_head().unwrap();
        let member = MemberId::new("m-new").unwrap();
        let members: BTreeSet<MemberId> = [member.clone()].into_iter().collect();
        let disp = CaseDisposition::HypothesisAdded {
            member,
            debit: Ratio::new(1, 20).unwrap(),
        };
        let disp_json = String::from_utf8(canonical::encode(&disp.to_value()).unwrap()).unwrap();
        let cid_hex = cid.0.to_hex();
        let e330 = investigate_close(
            &mut store,
            &InvestigateCloseRequest {
                case_id_hex: &cid_hex,
                disposition_p8: &disp_json,
                mode: InvestigateCloseMode::DryRun,
                human_act_body: None,
                human_keys: &hkeys,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &members,
                correction_detail: None,
                expected_head: None,
                recorded_at: ts_days(30),
            },
            Some(&agent()),
        )
        .unwrap_err();
        assert_eq!(e330.code(), REF_330);
        assert_eq!(e330.exit().0, 7);
        assert_eq!(store.fcst_expected_head().unwrap(), head_before);

        // Dry run gives confirm digest.
        let dry = investigate_close(
            &mut store,
            &InvestigateCloseRequest {
                case_id_hex: &cid_hex,
                disposition_p8: &disp_json,
                mode: InvestigateCloseMode::DryRun,
                human_act_body: None,
                human_keys: &hkeys,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &members,
                correction_detail: None,
                expected_head: None,
                recorded_at: ts_days(30),
            },
            Some(&human()),
        )
        .unwrap();
        let dry_v = canonical::decode(&dry).unwrap();
        let confirm_dig =
            Digest32::from_value(dry_v.get("confirm_digest").unwrap()).unwrap();

        // Bad signature, missing key, outside window, wrong subject all refuse 247 (exit 7).
        let mut bad_sig = sign_close(&seed, cid, &disp, ts_days(30));
        bad_sig.signature[0] ^= 0xFF;
        let e247_sig = investigate_close(
            &mut store,
            &InvestigateCloseRequest {
                case_id_hex: &cid_hex,
                disposition_p8: &disp_json,
                mode: InvestigateCloseMode::Confirm(confirm_dig),
                human_act_body: Some(&bad_sig),
                human_keys: &hkeys,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &members,
                correction_detail: None,
                expected_head: None,
                recorded_at: ts_days(30),
            },
            Some(&human()),
        )
        .unwrap_err();
        assert_eq!(e247_sig.code(), REF_247);
        assert_eq!(e247_sig.exit().0, 7);

        let empty_keys = HumanKeys::from_rows(vec![]).unwrap();
        let good_act = sign_close(&seed, cid, &disp, ts_days(30));
        assert_eq!(
            investigate_close(
                &mut store,
                &InvestigateCloseRequest {
                    case_id_hex: &cid_hex,
                    disposition_p8: &disp_json,
                    mode: InvestigateCloseMode::Confirm(confirm_dig),
                    human_act_body: Some(&good_act),
                    human_keys: &empty_keys,
                    study_purpose: StudyPurpose::Calibration,
                    registered_members: &members,
                    correction_detail: None,
                    expected_head: None,
                    recorded_at: ts_days(30),
                },
                Some(&human()),
            )
            .unwrap_err()
            .code(),
            REF_247
        );

        let late_act = sign_close(&seed, cid, &disp, ts_days(2000));
        assert_eq!(
            investigate_close(
                &mut store,
                &InvestigateCloseRequest {
                    case_id_hex: &cid_hex,
                    disposition_p8: &disp_json,
                    mode: InvestigateCloseMode::Confirm(confirm_dig),
                    human_act_body: Some(&late_act),
                    human_keys: &hkeys,
                    study_purpose: StudyPurpose::Calibration,
                    registered_members: &members,
                    correction_detail: None,
                    expected_head: None,
                    recorded_at: ts_days(30),
                },
                Some(&human()),
            )
            .unwrap_err()
            .code(),
            REF_247
        );

        let wrong_subj = sign_close(&seed, CaseId(Digest32([0xEE; 32])), &disp, ts_days(30));
        assert_eq!(
            investigate_close(
                &mut store,
                &InvestigateCloseRequest {
                    case_id_hex: &cid_hex,
                    disposition_p8: &disp_json,
                    mode: InvestigateCloseMode::Confirm(confirm_dig),
                    human_act_body: Some(&wrong_subj),
                    human_keys: &hkeys,
                    study_purpose: StudyPurpose::Calibration,
                    registered_members: &members,
                    correction_detail: None,
                    expected_head: None,
                    recorded_at: ts_days(30),
                },
                Some(&human()),
            )
            .unwrap_err()
            .code(),
            REF_247
        );

        // Verified Human close succeeds with h0_prime = 1/10 (3/20 -> 1/10 at floor 1/20)!
        let closed_bytes = investigate_close(
            &mut store,
            &InvestigateCloseRequest {
                case_id_hex: &cid_hex,
                disposition_p8: &disp_json,
                mode: InvestigateCloseMode::Confirm(confirm_dig),
                human_act_body: Some(&good_act),
                human_keys: &hkeys,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &members,
                correction_detail: None,
                expected_head: None,
                recorded_at: ts_days(30),
            },
            Some(&human()),
        )
        .unwrap();
        let closed_v = canonical::decode(&closed_bytes).unwrap();
        assert_eq!(canonical::encode(&closed_v).unwrap(), closed_bytes);
        assert_eq!(closed_v.get("h0_prime").unwrap().as_str(), Some("1/10"));

        // Witness the close batch so case reads Closed, then second close refuses 110 (exit 2)!
        record_sim_witness(&mut store, ts_days(31));
        let h_after = store.fcst_expected_head().unwrap();
        let plan2 = investigate_close_plan_digest(cid, &disp, &h_after).unwrap();
        let e_twice = investigate_close(
            &mut store,
            &InvestigateCloseRequest {
                case_id_hex: &cid_hex,
                disposition_p8: &disp_json,
                mode: InvestigateCloseMode::Confirm(plan2),
                human_act_body: Some(&good_act),
                human_keys: &hkeys,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &members,
                correction_detail: None,
                expected_head: None,
                recorded_at: ts_days(32),
            },
            Some(&human()),
        )
        .unwrap_err();
        assert_eq!(e_twice.code(), REF_110);
        assert_eq!(e_twice.exit().0, 2);
    }

    #[test]
    fn investigate_close_490_and_real_world_325() {
        // Missing catch-all refuses 490.
        let (mut store, cid, _, seed, hkeys) = setup_alarmed("inv_490", sim_world(), false);
        let h1 = store.fcst_expected_head().unwrap();
        store.open_case(cid, agent(), h1, ts_days(20)).unwrap();
        let member = MemberId::new("m-new").unwrap();
        let members: BTreeSet<MemberId> = [member.clone()].into_iter().collect();
        let disp = CaseDisposition::HypothesisAdded {
            member,
            debit: Ratio::new(1, 20).unwrap(),
        };
        let disp_json = String::from_utf8(canonical::encode(&disp.to_value()).unwrap()).unwrap();
        let cid_hex = cid.0.to_hex();
        let h2 = store.fcst_expected_head().unwrap();
        let plan = investigate_close_plan_digest(cid, &disp, &h2).unwrap();
        let act = sign_close(&seed, cid, &disp, ts_days(30));
        let e490 = investigate_close(
            &mut store,
            &InvestigateCloseRequest {
                case_id_hex: &cid_hex,
                disposition_p8: &disp_json,
                mode: InvestigateCloseMode::Confirm(plan),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &members,
                correction_detail: None,
                expected_head: None,
                recorded_at: ts_days(30),
            },
            Some(&human()),
        )
        .unwrap_err();
        assert_eq!(e490.code(), REF_490);

        // Real-world close refuses 325!
        let (mut rstore, rcid, _, rseed, rhkeys) = setup_alarmed("inv_325", real_world(), true);
        let rh1 = rstore.fcst_expected_head().unwrap();
        rstore.open_case(rcid, agent(), rh1, ts_days(20)).unwrap();
        let rcid_hex = rcid.0.to_hex();
        let rh2 = rstore.fcst_expected_head().unwrap();
        let rplan = investigate_close_plan_digest(rcid, &disp, &rh2).unwrap();
        let ract = sign_close(&rseed, rcid, &disp, ts_days(30));
        let e325 = investigate_close(
            &mut rstore,
            &InvestigateCloseRequest {
                case_id_hex: &rcid_hex,
                disposition_p8: &disp_json,
                mode: InvestigateCloseMode::Confirm(rplan),
                human_act_body: Some(&ract),
                human_keys: &rhkeys,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &members,
                correction_detail: None,
                expected_head: None,
                recorded_at: ts_days(30),
            },
            Some(&human()),
        )
        .unwrap_err();
        assert_eq!(e325.code(), REF_325);
    }
}
