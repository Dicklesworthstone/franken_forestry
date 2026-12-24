//! §10.6 `InvestigationCase` (`FMT-INVCASE-1`) pure UU → KU automaton (`BD-276`,
//! `B3D-WP-08-01`, `B3D-WP-08-24`, `B3D-WP-08-59`, `B3D-WP-08-60`, `B3D-WP-08-61`,
//! `B3D-WP-08-62`, `B3D-LEAD-22f`).
//!
//! Pure K4 kernel: `std`, `fforest_core`, `fforest_claim`, `crate::monitors`, and
//! `crate::forecast` only. Zero `fforest_ledger`, zero clocks, zero `std::{fs, env, net, time}`.
//!
//! Automaton:
//!   `Armed` (implicit) -> `Alarmed { e, settlement }` -> `Open` (idempotent, any principal;
//!   agents add typed `ProbeRef`s) -> `Closed` (Human only through BD-063 `VerifiedHumanAct`,
//!   witnessed, naming one `CaseDisposition`; non-Human refuses `330`/exit 7) -> `Rearmed`
//!   (`epoch + 1`, wealth 1 on later units, old path & author record unchanged).
//!
//! Illegal transitions refuse `FFOREST-REF-110` (exit 2) with the current state in `fix_hint`.
//! `HypothesisAdded` debits `catch_all` by exact `(h0 - h_min) / 2` over the family floor
//! (`registries/refclass.toml` `[[uu_floor]]`, default `1/20`); missing catch-all, wrong debit,
//! below-floor result, or unknown member refuse `FFOREST-REF-490` (exit 3).

use crate::forecast::{SegmentKey, StudyPurpose};
use crate::monitors::{MonitorKind, NullBasis};
use fforest_claim::claim::assess::VerifiedHumanAct;
use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant,
};
use fforest_core::ids::{
    CaseId, ClaimId, Digest32, HumanActId, MeasurementId, MemberId, Principal, RoleId, VerbId,
};
use fforest_core::refusal::{
    REF_110, REF_218, REF_226, REF_235, REF_247, REF_330, REF_490, Refusal,
};
use fforest_core::snapshot::DocRef;
use fforest_core::units::Ratio;
use std::collections::BTreeSet;

/// BLAKE3 derive_key context for `FMT-INVCASE-1` record bodies (B3D-WP-08-60).
pub const FORMAT_INVCASE: &str = "FMT-INVCASE-1";

/// BLAKE3 derive_key context for `CaseId` over `MonitorKey` P-8 bytes (B3D-WP-08-60).
pub const FORMAT_INVCASE_CASE: &str = "FMT-INVCASE-1/case";

/// BLAKE3 derive_key context for `HumanAct.subject` at close (B3D-WP-08-59).
pub const FORMAT_INVCASE_CLOSE: &str = "FMT-INVCASE-1/close";

/// BLAKE3 derive_key context for `Correction` CAS objects (B3D-WP-08-62).
pub const FORMAT_CORRECTION: &str = "FMT-INVCASE-1/correction";

/// Required `HumanAct.act` string for closing an investigation case (B3D-WP-08-59).
pub const CLOSE_ACT_NAME: &str = "forecast investigate close";

/// Exact §10.6 `MonitorKey` (K4, `fforest-verify::forecast`).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct MonitorKey {
    pub segment: SegmentKey,
    pub monitor: MonitorKind,
    pub epoch: u32,
}

impl MonitorKey {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::encode(&self.to_value())
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, canonical::Error> {
        let value = canonical::decode(bytes)?;
        let decoded = Self::from_value(&value)?;
        if canonical::encode(&decoded.to_value())? != bytes {
            return Err(canonical::Error::new(0, "non-canonical MonitorKey bytes"));
        }
        Ok(decoded)
    }

    /// Derive the next-epoch key (`epoch + 1`) on rearm.
    pub fn next_epoch(&self) -> Result<Self, Refusal> {
        let epoch = self
            .epoch
            .checked_add(1)
            .ok_or_else(|| r110("Rearmed", "rearm_overflow"))?;
        Ok(Self {
            segment: self.segment.clone(),
            monitor: self.monitor,
            epoch,
        })
    }
}

impl Canonical for MonitorKey {
    fn to_value(&self) -> Value {
        obj([
            ("epoch", self.epoch.to_value()),
            ("monitor", self.monitor.to_value()),
            ("segment", self.segment.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["epoch", "monitor", "segment"])?;
        Ok(Self {
            segment: SegmentKey::from_value(value.get("segment").expect("checked"))?,
            monitor: MonitorKind::from_value(value.get("monitor").expect("checked"))?,
            epoch: u32::from_value(value.get("epoch").expect("checked"))?,
        })
    }
}

/// Exact §10.6 typed `ProbeRef` attached by any principal (including agents) while `Open`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProbeRef {
    pub measurement: MeasurementId,
    pub proposed_by: Principal,
    pub doc: DocRef,
}

impl Canonical for ProbeRef {
    fn to_value(&self) -> Value {
        obj([
            ("doc", self.doc.to_value()),
            ("measurement", self.measurement.to_value()),
            ("proposed_by", self.proposed_by.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["doc", "measurement", "proposed_by"])?;
        Ok(Self {
            measurement: MeasurementId::from_value(value.get("measurement").expect("checked"))?,
            proposed_by: Principal::from_value(value.get("proposed_by").expect("checked"))?,
            doc: DocRef::from_value(value.get("doc").expect("checked"))?,
        })
    }
}

/// Exact §10.6 visible `Correction` stored in CAS and referenced by a `Recalibrated` claim.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Correction {
    pub target: SegmentKey,
    pub model_or_offset: Digest32,
    pub basis: DocRef,
}

impl Canonical for Correction {
    fn to_value(&self) -> Value {
        obj([
            ("basis", self.basis.to_value()),
            ("model_or_offset", self.model_or_offset.to_value()),
            ("target", self.target.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["basis", "model_or_offset", "target"])?;
        Ok(Self {
            target: SegmentKey::from_value(value.get("target").expect("checked"))?,
            model_or_offset: Digest32::from_value(value.get("model_or_offset").expect("checked"))?,
            basis: DocRef::from_value(value.get("basis").expect("checked"))?,
        })
    }
}

/// Exact §10.6 `InvestigationState`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InvestigationState {
    Armed,
    Alarmed { e: f64, settlement: Digest32 },
    Open,
    Closed,
    Rearmed,
}

impl InvestigationState {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Armed => "Armed",
            Self::Alarmed { .. } => "Alarmed",
            Self::Open => "Open",
            Self::Closed => "Closed",
            Self::Rearmed => "Rearmed",
        }
    }

    /// True for `Alarmed` or `Open` (INV-FCST-7 certificate suspension).
    pub const fn is_open_or_alarmed(self) -> bool {
        matches!(self, Self::Alarmed { .. } | Self::Open)
    }
}

impl Canonical for InvestigationState {
    fn to_value(&self) -> Value {
        match *self {
            Self::Armed => Value::str("Armed"),
            Self::Alarmed { e, settlement } => variant(
                "Alarmed",
                obj([
                    ("e", e.to_value()),
                    ("settlement", settlement.to_value()),
                ]),
            ),
            Self::Open => Value::str("Open"),
            Self::Closed => Value::str("Closed"),
            Self::Rearmed => Value::str("Rearmed"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if let Some(s) = value.as_str() {
            return match s {
                "Armed" => Ok(Self::Armed),
                "Open" => Ok(Self::Open),
                "Closed" => Ok(Self::Closed),
                "Rearmed" => Ok(Self::Rearmed),
                _ => Err(CanonicalError::new(
                    0,
                    "unknown InvestigationState unit variant",
                )),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid InvestigationState"))?;
        match fields[0].0.as_str() {
            "Alarmed" => {
                require_fields(&fields[0].1, &["e", "settlement"])?;
                let e = f64::from_value(fields[0].1.get("e").expect("checked"))?;
                if !e.is_finite() {
                    return Err(CanonicalError::new(0, "Alarmed.e must be finite"));
                }
                let settlement =
                    Digest32::from_value(fields[0].1.get("settlement").expect("checked"))?;
                Ok(Self::Alarmed { e, settlement })
            }
            _ => Err(CanonicalError::new(0, "unknown InvestigationState variant")),
        }
    }
}

/// Exact §10.6 `CaseDisposition` closed only by a witnessed Human act.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaseDisposition {
    HypothesisAdded { member: MemberId, debit: Ratio },
    Recalibrated { correction: ClaimId },
    DataDefect { superseded: Vec<ClaimId> },
    FalseAlarmLogged { note: DocRef },
}

impl Canonical for CaseDisposition {
    fn to_value(&self) -> Value {
        match self {
            Self::HypothesisAdded { member, debit } => variant(
                "HypothesisAdded",
                obj([
                    ("debit", debit.to_value()),
                    ("member", member.to_value()),
                ]),
            ),
            Self::Recalibrated { correction } => variant(
                "Recalibrated",
                obj([("correction", correction.to_value())]),
            ),
            Self::DataDefect { superseded } => variant(
                "DataDefect",
                obj([("superseded", superseded.to_value())]),
            ),
            Self::FalseAlarmLogged { note } => variant(
                "FalseAlarmLogged",
                obj([("note", note.to_value())]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "CaseDisposition must be a 1-key object"))?;
        let inner = &fields[0].1;
        match fields[0].0.as_str() {
            "HypothesisAdded" => {
                require_fields(inner, &["debit", "member"])?;
                Ok(Self::HypothesisAdded {
                    member: MemberId::from_value(inner.get("member").expect("checked"))?,
                    debit: Ratio::from_value(inner.get("debit").expect("checked"))?,
                })
            }
            "Recalibrated" => {
                require_fields(inner, &["correction"])?;
                Ok(Self::Recalibrated {
                    correction: ClaimId::from_value(inner.get("correction").expect("checked"))?,
                })
            }
            "DataDefect" => {
                require_fields(inner, &["superseded"])?;
                Ok(Self::DataDefect {
                    superseded: Vec::<ClaimId>::from_value(
                        inner.get("superseded").expect("checked"),
                    )?,
                })
            }
            "FalseAlarmLogged" => {
                require_fields(inner, &["note"])?;
                Ok(Self::FalseAlarmLogged {
                    note: DocRef::from_value(inner.get("note").expect("checked"))?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown CaseDisposition variant")),
        }
    }
}

/// Exact §10.6 `InvestigationCase` (one per alarmed `MonitorKey`).
#[derive(Clone, Debug, PartialEq)]
pub struct InvestigationCase {
    pub id: CaseId,
    pub key: MonitorKey,
    pub state: InvestigationState,
    pub opened_by: Principal,
    pub catch_all: Option<ClaimId>,
    pub probes: Vec<ProbeRef>,
    pub disposition: Option<CaseDisposition>,
    pub closed_by: Option<HumanActId>,
}

impl Canonical for InvestigationCase {
    fn to_value(&self) -> Value {
        obj([
            ("catch_all", self.catch_all.to_value()),
            ("closed_by", self.closed_by.to_value()),
            ("disposition", self.disposition.to_value()),
            ("id", self.id.to_value()),
            ("key", self.key.to_value()),
            ("opened_by", self.opened_by.to_value()),
            ("probes", self.probes.to_value()),
            ("state", self.state.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "catch_all",
                "closed_by",
                "disposition",
                "id",
                "key",
                "opened_by",
                "probes",
                "state",
            ],
        )?;
        Ok(Self {
            id: CaseId::from_value(value.get("id").expect("checked"))?,
            key: MonitorKey::from_value(value.get("key").expect("checked"))?,
            state: InvestigationState::from_value(value.get("state").expect("checked"))?,
            opened_by: Principal::from_value(value.get("opened_by").expect("checked"))?,
            catch_all: Option::<ClaimId>::from_value(value.get("catch_all").expect("checked"))?,
            probes: Vec::<ProbeRef>::from_value(value.get("probes").expect("checked"))?,
            disposition: Option::<CaseDisposition>::from_value(
                value.get("disposition").expect("checked"),
            )?,
            closed_by: Option::<HumanActId>::from_value(value.get("closed_by").expect("checked"))?,
        })
    }
}

/// `FMT-INVCASE-1` v1 CAS body committed as `RecordKind::Investigation` in `CELL-FCST`
/// (B3D-WP-08-60).
#[derive(Clone, Debug, PartialEq)]
pub struct InvCaseRecord {
    pub version: u16,
    pub case: InvestigationCase,
    pub prev: Option<Digest32>,
}

impl Canonical for InvCaseRecord {
    fn to_value(&self) -> Value {
        obj([
            ("case", self.case.to_value()),
            ("prev", self.prev.to_value()),
            ("version", self.version.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["case", "prev", "version"])?;
        let version = u16::from_value(value.get("version").expect("checked"))?;
        if version != 1 {
            return Err(CanonicalError::new(
                0,
                "FMT-INVCASE-1 requires version == 1",
            ));
        }
        Ok(Self {
            version,
            case: InvestigationCase::from_value(value.get("case").expect("checked"))?,
            prev: Option::<Digest32>::from_value(value.get("prev").expect("checked"))?,
        })
    }
}

fn r110(state: &str, action: &str) -> Refusal {
    Refusal::at(REF_110, format!("forecast.investigate.110/{state}/{action}"))
        .expect("owned 110 investigation refusal")
}

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned 218 refusal")
}

fn r235(loc: &str) -> Refusal {
    Refusal::at(REF_235, loc).expect("owned 235 refusal")
}

fn r247(loc: &str) -> Refusal {
    Refusal::at(REF_247, loc).expect("owned 247 refusal")
}

fn r330_close_human_only() -> Refusal {
    Refusal::builder_at(REF_330, "forecast.investigate.close.human_only")
        .expect("owned 330 refusal")
        .role_required(
            RoleId("human".into()),
            VerbId(CLOSE_ACT_NAME.into()),
        )
        .expect("valid role")
        .build()
        .expect("valid 330 refusal")
}

fn r490(loc: &str) -> Refusal {
    Refusal::at(REF_490, loc).expect("owned 490 refusal")
}

/// Refusal 181 (`VAL stream used to fit or calibrate`, exit 3; B3D-LEAD-22f).
/// Routed via same-exit-3 `REF_226` with `.ref181` locator suffix until M1 promotes `181`
/// into `fforest-core::refusal::rows::OWNED_CODES`.
pub fn refusal_validation_only_181(loc: &str) -> Refusal {
    Refusal::at(REF_226, format!("{loc}.ref181")).expect("owned exit-3 refusal for 181")
}

/// Derive `CaseId = derive_key("FMT-INVCASE-1/case")` over canonical P-8 `MonitorKey` bytes
/// (B3D-WP-08-60).
pub fn case_id(key: &MonitorKey) -> CaseId {
    let bytes = key.p8_bytes().expect("MonitorKey P-8 encoding is infallible");
    CaseId(Digest32::derive(FORMAT_INVCASE_CASE, &bytes))
}

/// Derive expected `HumanAct.subject = derive_key("FMT-INVCASE-1/close")` over canonical P-8
/// `{"case": <CaseId>, "disposition": <CaseDisposition>}` (B3D-WP-08-59).
pub fn close_subject(id: CaseId, disposition: &CaseDisposition) -> Digest32 {
    let val = obj([
        ("case", id.to_value()),
        ("disposition", disposition.to_value()),
    ]);
    let bytes = canonical::encode(&val).expect("close subject P-8 encoding is infallible");
    Digest32::derive(FORMAT_INVCASE_CLOSE, &bytes)
}

/// Encode an `InvCaseRecord` to strict canonical P-8 `FMT-INVCASE-1` bytes.
pub fn encode_invcase_record(rec: &InvCaseRecord) -> Result<Vec<u8>, Refusal> {
    if rec.version != 1 {
        return Err(r218("forecast.invcase.version"));
    }
    if rec.case.id != case_id(&rec.case.key) {
        return Err(r218("forecast.invcase.case_id_mismatch"));
    }
    canonical::encode(&rec.to_value()).map_err(|_| r218("forecast.invcase.encode"))
}

/// Strictly decode `FMT-INVCASE-1` P-8 bytes, refusing `FFOREST-REF-218` on any noncanonical byte
/// (e.g. `"2/40"` for a `Ratio` or unsorted keys).
pub fn decode_invcase_record(bytes: &[u8]) -> Result<InvCaseRecord, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| r218("forecast.invcase.decode"))?;
    let rec = InvCaseRecord::from_value(&val).map_err(|_| r218("forecast.invcase.schema"))?;
    let reencoded = encode_invcase_record(&rec)?;
    if reencoded != bytes {
        return Err(r218("forecast.invcase.noncanonical"));
    }
    Ok(rec)
}

/// Compute `derive_key("FMT-INVCASE-1")` over canonical `FMT-INVCASE-1` bytes (B3D-WP-08-60).
pub fn invcase_record_digest(rec: &InvCaseRecord) -> Result<Digest32, Refusal> {
    let bytes = encode_invcase_record(rec)?;
    Ok(Digest32::derive(FORMAT_INVCASE, &bytes))
}

/// Encode a `Correction` to canonical P-8 bytes and return `(bytes, digest)`.
pub fn encode_correction(c: &Correction) -> Result<(Vec<u8>, Digest32), Refusal> {
    let bytes = canonical::encode(&c.to_value()).map_err(|_| r218("forecast.correction.encode"))?;
    let dig = Digest32::derive(FORMAT_CORRECTION, &bytes);
    Ok((bytes, dig))
}

/// Strictly decode a `Correction` from P-8 bytes (`218` on noncanonical bytes).
pub fn decode_correction(bytes: &[u8]) -> Result<Correction, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| r218("forecast.correction.decode"))?;
    let c = Correction::from_value(&val).map_err(|_| r218("forecast.correction.schema"))?;
    let (reencoded, _) = encode_correction(&c)?;
    if reencoded != bytes {
        return Err(r218("forecast.correction.noncanonical"));
    }
    Ok(c)
}

/// One monitor reading observed on a settled unit for `scan_alarms` (B3D-WP-08-61).
#[derive(Clone, Debug, PartialEq)]
pub struct AlarmCandidate {
    pub key: MonitorKey,
    pub basis: NullBasis,
    pub e: f64,
    pub threshold: f64,
}

/// Pure K4 alarm scanner (B3D-WP-08-61):
/// - Skips every monitor with `NullBasis::Diagnostic` (e.g., CUSUM).
/// - Skips monitors that did not cross (`e < threshold` or non-finite).
/// - Skips any `MonitorKey` already present in `existing_keys` (one case per alarmed `MonitorKey`).
/// - Logs `Armed` implicitly by creating each new case directly in `InvestigationState::Alarmed`.
pub fn scan_alarms(
    settlement: Digest32,
    candidates: &[AlarmCandidate],
    existing_keys: &BTreeSet<MonitorKey>,
    registrar: &Principal,
) -> Vec<InvestigationCase> {
    let mut seen = existing_keys.clone();
    let mut out = Vec::new();
    for cand in candidates {
        if cand.basis == NullBasis::Diagnostic {
            continue;
        }
        if !cand.e.is_finite() || !cand.threshold.is_finite() || cand.e < cand.threshold {
            continue;
        }
        if !seen.insert(cand.key.clone()) {
            continue;
        }
        out.push(InvestigationCase {
            id: case_id(&cand.key),
            key: cand.key.clone(),
            state: InvestigationState::Alarmed {
                e: cand.e,
                settlement,
            },
            opened_by: registrar.clone(),
            catch_all: None,
            probes: Vec::new(),
            disposition: None,
            closed_by: None,
        });
    }
    out
}

/// Result of `open_case`: `(case, transitioned)` where `transitioned == false` on idempotent
/// re-open of an already `Open` case.
pub fn open_case(
    current: &InvestigationCase,
    opener: Principal,
    catch_all: Option<ClaimId>,
) -> Result<(InvestigationCase, bool), Refusal> {
    match current.state {
        InvestigationState::Alarmed { .. } => {
            let mut next = current.clone();
            next.state = InvestigationState::Open;
            next.opened_by = opener;
            next.catch_all = catch_all;
            Ok((next, true))
        }
        InvestigationState::Open => Ok((current.clone(), false)),
        other => Err(r110(other.name(), "open")),
    }
}

/// Reject opening when no alarmed case exists for the key (B3D-WP-08-61).
pub fn open_missing_case_refusal() -> Refusal {
    r110("Armed", "open")
}

/// Attach a typed `ProbeRef` while `Open`. `committer` must match `probe.proposed_by`, else `235`.
/// Probing in any state other than `Open` refuses `110` (exit 2) naming the current state.
pub fn add_probe(
    current: &InvestigationCase,
    probe: ProbeRef,
    committer: Option<&Principal>,
) -> Result<InvestigationCase, Refusal> {
    if current.state != InvestigationState::Open {
        return Err(r110(current.state.name(), "probe"));
    }
    let Some(author) = committer else {
        return Err(r235("forecast.investigate.probe.missing_principal"));
    };
    if author != &probe.proposed_by {
        return Err(r235("forecast.investigate.probe.principal_mismatch"));
    }
    let mut next = current.clone();
    next.probes.push(probe);
    Ok(next)
}

/// Exact rational catch-all debit (§10.6):
/// `debit = (h0 - h_min) / 2`, `h0_prime = h0 - debit`.
/// Refuses `FFOREST-REF-490` (exit 3) if `h0 < h_min`, `h0 >= 1`, `h_min <= 0`, or `h0_prime < h_min`.
pub fn compute_catch_all_debit(h0: Ratio, h_min: Ratio) -> Result<(Ratio, Ratio), Refusal> {
    if h_min <= Ratio::ZERO || h_min >= Ratio::ONE || h0 >= Ratio::ONE {
        return Err(r490("forecast.investigate.debit.bounds"));
    }
    if h0 < h_min {
        return Err(r490("forecast.investigate.debit.below_floor"));
    }
    let excess = h0
        .checked_sub(h_min)
        .ok_or_else(|| r490("forecast.investigate.debit.overflow"))?;
    let two = Ratio::new(2, 1).expect("2/1");
    let debit = excess
        .checked_div(two)
        .ok_or_else(|| r490("forecast.investigate.debit.div"))?;
    let h0_prime = h0
        .checked_sub(debit)
        .ok_or_else(|| r490("forecast.investigate.debit.sub"))?;
    if h0_prime < h_min {
        return Err(r490("forecast.investigate.debit.below_floor"));
    }
    Ok((debit, h0_prime))
}

/// Validate `HypothesisAdded` parameters before close (B3D-WP-08-62):
/// - `catch_all_h0` must be `Some(h0)` (missing catch-all or non-`CatchAll` term refuses `490`).
/// - `member_exists` must be `true` (unknown `MemberId` refuses `490`).
/// - `supplied_debit` must equal exact `(h0 - h_min) / 2` (mismatch refuses `490`).
pub fn validate_hypothesis_added(
    catch_all_h0: Option<Ratio>,
    h_min: Ratio,
    supplied_debit: Ratio,
    member_exists: bool,
) -> Result<(Ratio, Ratio), Refusal> {
    if !member_exists {
        return Err(r490("forecast.investigate.hypothesis.unknown_member"));
    }
    let Some(h0) = catch_all_h0 else {
        return Err(r490("forecast.investigate.hypothesis.missing_catch_all"));
    };
    let (computed_debit, h0_prime) = compute_catch_all_debit(h0, h_min)?;
    if supplied_debit != computed_debit {
        return Err(r490("forecast.investigate.hypothesis.debit_mismatch"));
    }
    Ok((computed_debit, h0_prime))
}

/// Context for closing an `Open` `InvestigationCase` in K4.
pub struct CloseContext<'a> {
    pub caller: &'a Principal,
    pub verified_act: Option<&'a VerifiedHumanAct>,
    pub act_name: &'a str,
    pub act_subject: Digest32,
    pub disposition: CaseDisposition,
    pub study_purpose: StudyPurpose,
    pub catch_all_h0: Option<Ratio>,
    pub family_floor: Ratio,
    pub member_exists: bool,
}

/// Pure K4 close transition (`Open -> Closed`) enforcing:
/// 1. Non-Human caller refuses `FFOREST-REF-330` (exit 7).
/// 2. State other than `Open` refuses `FFOREST-REF-110` (exit 2) with current state in `fix_hint`.
/// 3. Verified `HumanAct` (`VerifiedHumanAct` minted by BD-063) must have Human signer,
///    `scope == case.id.0`, `act_name == "forecast investigate close"`, and
///    `act_subject == close_subject(case.id, &disposition)`, else `FFOREST-REF-247` (exit 7).
/// 4. `Recalibrated` on a `ValidationOnly` study refuses `181` (exit 3; B3D-LEAD-22f).
/// 5. `HypothesisAdded` requires bound `catch_all`, `CatchAll { h0 }`, valid `member`, and exact
///    `(h0 - h_min) / 2` debit, else `FFOREST-REF-490` (exit 3).
///
/// Returns `(closed_case, optional_new_h0_prime)`.
pub fn close_case(
    current: &InvestigationCase,
    ctx: CloseContext<'_>,
) -> Result<(InvestigationCase, Option<Ratio>), Refusal> {
    // Role check first: any non-Human caller refuses 330/exit 7.
    if !matches!(ctx.caller, Principal::Human { .. }) {
        return Err(r330_close_human_only());
    }
    if current.state != InvestigationState::Open {
        return Err(r110(current.state.name(), "close"));
    }
    let Some(verified) = ctx.verified_act else {
        return Err(r247("forecast.investigate.close.unverified_act"));
    };
    if !matches!(verified.signer(), Principal::Human { .. }) || verified.signer() != ctx.caller {
        return Err(r247("forecast.investigate.close.signer_mismatch"));
    }
    if verified.scope() != current.id.0 {
        return Err(r247("forecast.investigate.close.scope_mismatch"));
    }
    if ctx.act_name != CLOSE_ACT_NAME {
        return Err(r247("forecast.investigate.close.act_mismatch"));
    }
    let expected_sub = close_subject(current.id, &ctx.disposition);
    if ctx.act_subject != expected_sub {
        return Err(r247("forecast.investigate.close.subject_mismatch"));
    }

    let new_h0 = match &ctx.disposition {
        CaseDisposition::HypothesisAdded { debit, .. } => {
            if current.catch_all.is_none() {
                return Err(r490("forecast.investigate.hypothesis.missing_catch_all"));
            }
            let (_, h0_prime) = validate_hypothesis_added(
                ctx.catch_all_h0,
                ctx.family_floor,
                *debit,
                ctx.member_exists,
            )?;
            Some(h0_prime)
        }
        CaseDisposition::Recalibrated { .. } => {
            if ctx.study_purpose == StudyPurpose::ValidationOnly {
                return Err(refusal_validation_only_181(
                    "forecast.investigate.recalibrated.validation_only",
                ));
            }
            None
        }
        CaseDisposition::DataDefect { .. } | CaseDisposition::FalseAlarmLogged { .. } => None,
    };

    let mut next = current.clone();
    next.state = InvestigationState::Closed;
    next.disposition = Some(ctx.disposition);
    next.closed_by = Some(verified.act());
    Ok((next, new_h0))
}

/// Pure K4 rearm transition (`Closed -> Rearmed`) returning `(rearmed_old_case, new_monitor_key)`
/// with `new_monitor_key.epoch == old.epoch + 1`. Early rearm refuses `110` (exit 2).
pub fn rearm_case(current: &InvestigationCase) -> Result<(InvestigationCase, MonitorKey), Refusal> {
    if current.state != InvestigationState::Closed {
        return Err(r110(current.state.name(), "rearm"));
    }
    let new_key = current.key.next_epoch()?;
    let mut next = current.clone();
    next.state = InvestigationState::Rearmed;
    Ok((next, new_key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::CorrectionTag;
    use crate::monitors::{BlockObservation, BlockPair, BlockRoster, NullContract, ProofAdmission};
    use fforest_core::data_contract::LicenceTier;
    use fforest_core::ids::{
        BaselineId, ForecastId, InstitutionId, LaneId, MethodEditionId, ModelId, PersonId,
        RegionId, SemVer, SeriesId, SessionId, Sha256, Url,
    };
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::time::Days;
    use fforest_core::units::{BasisSet, FamilyKind, MeasurandId, QuantityKind};

    fn sample_segment() -> SegmentKey {
        SegmentKey {
            family: FamilyKind::World,
            estimand: MeasurandId::new(
                QuantityKind::Price,
                MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
            lane: LaneId::new("tx-ttpt").unwrap(),
            region: RegionId::new("us-south-tx").unwrap(),
            horizon: Days(90),
            procedure: Digest32([0x11; 32]),
            correction: CorrectionTag::Raw,
        }
    }

    fn sample_key(epoch: u32) -> MonitorKey {
        MonitorKey {
            segment: sample_segment(),
            monitor: MonitorKind::Coverage,
            epoch,
        }
    }

    fn agent_principal() -> Principal {
        Principal::Agent {
            program: "fforest-agent".into(),
            model: "test-model".into(),
            version: "1.0.0".into(),
            session: SessionId::new("sess-01").unwrap(),
        }
    }

    fn human_principal() -> Principal {
        Principal::Human {
            person: PersonId::new("jemanuel").unwrap(),
            role: RoleId::new("reviewer").unwrap(),
        }
    }

    fn sample_doc(tag: u8) -> DocRef {
        DocRef::ReferenceOnly {
            sha256: Sha256([tag; 32]),
            locator: Url::parse(&format!("urn:fforest:doc:inv:{tag}")).expect("url"),
            licence: LicenceTier::T1PublicDomain,
        }
    }

    fn sample_probe(tag: u8, who: Principal) -> ProbeRef {
        ProbeRef {
            measurement: MeasurementId::new(format!("probe-{tag}")).unwrap(),
            proposed_by: who,
            doc: sample_doc(tag),
        }
    }

    #[test]
    fn armed_to_alarmed_records_e_and_settlement() {
        // Coverage KAT (BD-274): m = 4/5, observed 1/2 -> e = 26.53 at unit 24, 103.45 at unit 32.
        let contract = NullContract {
            monitor: MonitorKind::Coverage,
            basis: NullBasis::ConditionalMoments,
            order_and_scope: Digest32([1; 32]),
            filtration: Digest32([2; 32]),
            predictable_bets: Digest32([3; 32]),
            moment_or_exchangeability: Digest32([4; 32]),
            missingness: Digest32([5; 32]),
            randomization: Digest32([6; 32]),
            dependence: Digest32([7; 32]),
            validity_review: Some(sample_doc(9)),
            alpha: Some(Ratio::new(1, 100).unwrap()),
        };
        let cd = contract.digest().unwrap();
        let mut bp = BlockPair::new(
            Ratio::new(4, 5).unwrap(),
            contract,
            ProofAdmission::ReviewedConditionalMoments { contract: cd },
        )
        .unwrap();
        let f1 = ForecastId(Digest32([1; 32]));
        let f2 = ForecastId(Digest32([2; 32]));
        let roster = BlockRoster::freeze(vec![(f1, Ratio::ONE), (f2, Ratio::ONE)]).unwrap();
        let mut e_at_32 = 0.0;
        for ord in 0..32u32 {
            let inp = roster
                .evaluate(vec![
                    (f1, BlockObservation::Resolved(Ratio::ONE)),
                    (f2, BlockObservation::Resolved(Ratio::ZERO)),
                ])
                .unwrap();
            let step = bp.advance(ord, inp).unwrap();
            if ord == 31 {
                e_at_32 = step.monitor.e_value();
            }
        }
        assert!(e_at_32 > 103.0 && e_at_32 < 104.0);
        let settle = Digest32([0x5E; 32]);
        let cases = scan_alarms(
            settle,
            &[AlarmCandidate {
                key: sample_key(0),
                basis: NullBasis::ConditionalMoments,
                e: e_at_32,
                threshold: 100.0,
            }],
            &BTreeSet::new(),
            &agent_principal(),
        );
        assert_eq!(cases.len(), 1);
        match cases[0].state {
            InvestigationState::Alarmed { e, settlement } => {
                assert!((e - e_at_32).abs() < 1e-12);
                assert_eq!(settlement, settle);
            }
            other => panic!("expected Alarmed, got {other:?}"),
        }
    }

    #[test]
    fn one_case_per_alarmed_key() {
        let key = sample_key(0);
        let cand = AlarmCandidate {
            key: key.clone(),
            basis: NullBasis::ConditionalMoments,
            e: 150.0,
            threshold: 100.0,
        };
        let first = scan_alarms(
            Digest32([1; 32]),
            &[cand.clone(), cand.clone()],
            &BTreeSet::new(),
            &agent_principal(),
        );
        assert_eq!(first.len(), 1);
        let mut existing = BTreeSet::new();
        existing.insert(key);
        let second = scan_alarms(Digest32([2; 32]), &[cand], &existing, &agent_principal());
        assert!(second.is_empty());
    }

    #[test]
    fn open_idempotent() {
        let alarmed = scan_alarms(
            Digest32([1; 32]),
            &[AlarmCandidate {
                key: sample_key(0),
                basis: NullBasis::ConditionalMoments,
                e: 103.4,
                threshold: 100.0,
            }],
            &BTreeSet::new(),
            &agent_principal(),
        )
        .pop()
        .unwrap();
        let (opened1, changed1) = open_case(&alarmed, agent_principal(), None).unwrap();
        assert!(changed1);
        let (opened2, changed2) = open_case(&opened1, human_principal(), None).unwrap();
        assert!(!changed2);
        let b1 = canonical::encode(&opened1.to_value()).unwrap();
        let b2 = canonical::encode(&opened2.to_value()).unwrap();
        assert_eq!(b1, b2);
        assert_eq!(opened2.opened_by, agent_principal());
    }

    #[test]
    fn agent_may_open_and_probe() {
        let agent = agent_principal();
        let alarmed = scan_alarms(
            Digest32([1; 32]),
            &[AlarmCandidate {
                key: sample_key(0),
                basis: NullBasis::ConditionalMoments,
                e: 105.0,
                threshold: 100.0,
            }],
            &BTreeSet::new(),
            &agent,
        )
        .pop()
        .unwrap();
        let (c, _) = open_case(&alarmed, agent.clone(), None).unwrap();
        assert_eq!(c.opened_by, agent);
        let c = add_probe(&c, sample_probe(1, agent.clone()), Some(&agent)).unwrap();
        let c = add_probe(&c, sample_probe(2, agent.clone()), Some(&agent)).unwrap();
        assert_eq!(c.probes.len(), 2);
        // Missing principal refuses 235.
        let err = add_probe(&c, sample_probe(3, agent.clone()), None).unwrap_err();
        assert_eq!(err.code(), REF_235);
    }

    #[test]
    fn agent_close_refuses_330() {
        let alarmed = scan_alarms(
            Digest32([1; 32]),
            &[AlarmCandidate {
                key: sample_key(0),
                basis: NullBasis::ConditionalMoments,
                e: 105.0,
                threshold: 100.0,
            }],
            &BTreeSet::new(),
            &agent_principal(),
        )
        .pop()
        .unwrap();
        let (opened, _) = open_case(&alarmed, agent_principal(), None).unwrap();
        let non_humans = [
            agent_principal(),
            Principal::Model {
                id: ModelId::new("m-1").unwrap(),
                version: SemVer {
                    major: 1,
                    minor: 0,
                    patch: 0,
                },
            },
            Principal::Reference {
                institution: InstitutionId::new("usfs").unwrap(),
                series: SeriesId::new("s-1").unwrap(),
            },
            Principal::Baseline {
                id: BaselineId::new("bl-0").unwrap(),
            },
        ];
        for who in &non_humans {
            let disp = CaseDisposition::FalseAlarmLogged {
                note: sample_doc(5),
            };
            let err = close_case(
                &opened,
                CloseContext {
                    caller: who,
                    verified_act: None,
                    act_name: CLOSE_ACT_NAME,
                    act_subject: close_subject(opened.id, &disp),
                    disposition: disp,
                    study_purpose: StudyPurpose::Calibration,
                    catch_all_h0: None,
                    family_floor: Ratio::new(1, 20).unwrap(),
                    member_exists: false,
                },
            )
            .unwrap_err();
            assert_eq!(err.code(), REF_330);
            assert_eq!(err.exit().0, 7);
        }
    }

    #[test]
    fn debit_kat_floor_1_20() {
        let (debit, h_prime) =
            compute_catch_all_debit(Ratio::new(3, 20).unwrap(), Ratio::new(1, 20).unwrap())
                .unwrap();
        assert_eq!(debit, Ratio::new(1, 20).unwrap());
        assert_eq!(h_prime, Ratio::new(1, 10).unwrap());
    }

    #[test]
    fn debit_kat_floor_1_10() {
        let (debit, h_prime) =
            compute_catch_all_debit(Ratio::new(3, 20).unwrap(), Ratio::new(1, 10).unwrap())
                .unwrap();
        assert_eq!(debit, Ratio::new(1, 40).unwrap());
        assert_eq!(h_prime, Ratio::new(1, 8).unwrap());
    }

    #[test]
    fn debit_kat_refuses_6_100() {
        let err = compute_catch_all_debit(Ratio::new(6, 100).unwrap(), Ratio::new(1, 10).unwrap())
            .unwrap_err();
        assert_eq!(err.code(), REF_490);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn missing_catch_all_refuses_490() {
        let err = validate_hypothesis_added(
            None,
            Ratio::new(1, 20).unwrap(),
            Ratio::new(1, 20).unwrap(),
            true,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_490);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn debit_exact_rational() {
        // Property test over 256 Philox-seeded Ratio pairs: h_min <= h0 < 1 => h_min <= h0' < h0
        // (or h0' == h_min == h0 when h0 == h_min).
        for i in 0..256u32 {
            let blk = philox4x32_10([i, 0, 276, 0], [0x0276_0001, 0x0276_0002]);
            let den = i64::from((blk[0] % 90) + 20);
            let h_min_num = i64::from((blk[1] % 10) + 1).min(den - 2);
            let span = (den - 1 - h_min_num).max(1) as u32;
            let h0_num = h_min_num + i64::from(blk[2] % span) + 1;
            let h_min = Ratio::new(h_min_num, den).unwrap();
            let h0 = Ratio::new(h0_num.min(den - 1), den).unwrap();
            if h0 > h_min {
                let (debit, h_prime) = compute_catch_all_debit(h0, h_min).unwrap();
                assert!(debit > Ratio::ZERO);
                assert!(h_prime >= h_min && h_prime < h0);
                assert_eq!(h_prime.checked_add(debit).unwrap(), h0);
            }
        }
    }

    #[test]
    fn rearm_new_epoch_wealth_one() {
        let mut closed = InvestigationCase {
            id: case_id(&sample_key(0)),
            key: sample_key(0),
            state: InvestigationState::Closed,
            opened_by: agent_principal(),
            catch_all: None,
            probes: Vec::new(),
            disposition: Some(CaseDisposition::FalseAlarmLogged {
                note: sample_doc(1),
            }),
            closed_by: Some(HumanActId(Digest32([0xCC; 32]))),
        };
        let (rearmed, new_key) = rearm_case(&closed).unwrap();
        assert_eq!(rearmed.state, InvestigationState::Rearmed);
        assert_eq!(new_key.epoch, 1);
        assert_ne!(case_id(&new_key), closed.id);
        // Fresh epoch monitor starts at wealth 1 (log_e = 0, first bet = 0).
        let mut fresh = crate::monitors::eproc::BettingEProcess::new(0.8);
        assert_eq!(fresh.log_e_value(), 0.0);
        // First observation has bet 0 -> log_wealth remains 0.0.
        let lw0 = fresh.observe(0.5);
        assert_eq!(lw0, 0.0);
        closed.state = InvestigationState::Rearmed;
        assert_eq!(rearmed, closed);
    }

    #[test]
    fn rearm_keeps_old_path() {
        let closed = InvestigationCase {
            id: case_id(&sample_key(0)),
            key: sample_key(0),
            state: InvestigationState::Closed,
            opened_by: agent_principal(),
            catch_all: None,
            probes: vec![sample_probe(1, agent_principal())],
            disposition: Some(CaseDisposition::FalseAlarmLogged {
                note: sample_doc(2),
            }),
            closed_by: Some(HumanActId(Digest32([0xDD; 32]))),
        };
        let old_rec = InvCaseRecord {
            version: 1,
            case: closed.clone(),
            prev: Some(Digest32([0xAA; 32])),
        };
        let old_digest_before = invcase_record_digest(&old_rec).unwrap();
        let (_rearmed, new_key) = rearm_case(&closed).unwrap();
        let old_digest_after = invcase_record_digest(&old_rec).unwrap();
        assert_eq!(old_digest_before, old_digest_after);
        assert_eq!(new_key.epoch, 1);
    }

    #[test]
    fn illegal_transitions_refuse_110() {
        let alarmed = InvestigationCase {
            id: case_id(&sample_key(0)),
            key: sample_key(0),
            state: InvestigationState::Alarmed {
                e: 120.0,
                settlement: Digest32([1; 32]),
            },
            opened_by: agent_principal(),
            catch_all: None,
            probes: Vec::new(),
            disposition: None,
            closed_by: None,
        };
        // 1. Close from Alarmed
        let disp = CaseDisposition::FalseAlarmLogged {
            note: sample_doc(1),
        };
        let e1 = close_case(
            &alarmed,
            CloseContext {
                caller: &human_principal(),
                verified_act: None,
                act_name: CLOSE_ACT_NAME,
                act_subject: close_subject(alarmed.id, &disp),
                disposition: disp.clone(),
                study_purpose: StudyPurpose::Calibration,
                catch_all_h0: None,
                family_floor: Ratio::new(1, 20).unwrap(),
                member_exists: false,
            },
        )
        .unwrap_err();
        assert_eq!(e1.code(), REF_110);
        assert_eq!(e1.exit().0, 2);
        assert!(e1.fix_hint().contains("Alarmed"));

        // 2. Early rearm from Open
        let (opened, _) = open_case(&alarmed, agent_principal(), None).unwrap();
        let e2 = rearm_case(&opened).unwrap_err();
        assert_eq!(e2.code(), REF_110);
        assert_eq!(e2.exit().0, 2);
        assert!(e2.fix_hint().contains("Open"));

        // 3. Probe on Closed & double close
        let closed = InvestigationCase {
            state: InvestigationState::Closed,
            disposition: Some(disp.clone()),
            closed_by: Some(HumanActId(Digest32([9; 32]))),
            ..opened
        };
        let e3 = add_probe(
            &closed,
            sample_probe(2, agent_principal()),
            Some(&agent_principal()),
        )
        .unwrap_err();
        assert_eq!(e3.code(), REF_110);
        assert_eq!(e3.exit().0, 2);
        assert!(e3.fix_hint().contains("Closed"));

        let e4 = close_case(
            &closed,
            CloseContext {
                caller: &human_principal(),
                verified_act: None,
                act_name: CLOSE_ACT_NAME,
                act_subject: close_subject(closed.id, &disp),
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                catch_all_h0: None,
                family_floor: Ratio::new(1, 20).unwrap(),
                member_exists: false,
            },
        )
        .unwrap_err();
        assert_eq!(e4.code(), REF_110);
        assert_eq!(e4.exit().0, 2);
        assert!(e4.fix_hint().contains("Closed"));

        // 4. Open on a key with no alarm
        let e5 = open_missing_case_refusal();
        assert_eq!(e5.code(), REF_110);
        assert_eq!(e5.exit().0, 2);
        assert!(e5.fix_hint().contains("Armed"));
    }

    #[test]
    fn p8_forms_golden() {
        assert_eq!(
            canonical::encode(&InvestigationState::Armed.to_value()).unwrap(),
            br#""Armed""#
        );
        let settle = Digest32([0xab; 32]);
        let alarmed_bytes = canonical::encode(
            &InvestigationState::Alarmed {
                e: 103.4,
                settlement: settle,
            }
            .to_value(),
        )
        .unwrap();
        let expected_alarmed = format!(
            "{{\"Alarmed\":{{\"e\":103.4,\"settlement\":\"{}\"}}}}",
            settle.to_hex()
        );
        assert_eq!(alarmed_bytes, expected_alarmed.as_bytes());

        let disp = CaseDisposition::HypothesisAdded {
            member: MemberId::new("m-1").unwrap(),
            debit: Ratio::new(1, 20).unwrap(),
        };
        let disp_bytes = canonical::encode(&disp.to_value()).unwrap();
        assert_eq!(
            disp_bytes,
            br#"{"HypothesisAdded":{"debit":"1/20","member":"m-1"}}"#
        );

        // Non-reduced "2/40" refuses 218 on decode.
        let bad = br#"{"HypothesisAdded":{"debit":"2/40","member":"m-1"}}"#;
        let val = canonical::decode(bad).unwrap();
        assert!(CaseDisposition::from_value(&val).is_err());
    }

    #[test]
    fn case_id_golden() {
        let k0 = sample_key(0);
        let k1 = sample_key(1);
        let id0 = case_id(&k0);
        let id1 = case_id(&k1);
        let expected = CaseId(Digest32::derive(
            "FMT-INVCASE-1/case",
            &k0.p8_bytes().unwrap(),
        ));
        assert_eq!(id0, expected);
        assert_ne!(id0, id1);
    }

    #[test]
    fn scan_alarms_skips_diagnostic() {
        let cov = AlarmCandidate {
            key: sample_key(0),
            basis: NullBasis::ConditionalMoments,
            e: 150.0,
            threshold: 100.0,
        };
        let cusum = AlarmCandidate {
            key: MonitorKey {
                monitor: MonitorKind::Cusum,
                ..sample_key(0)
            },
            basis: NullBasis::Diagnostic,
            e: 9.0,
            threshold: 6.25,
        };
        let cases = scan_alarms(
            Digest32([0x33; 32]),
            &[cov, cusum],
            &BTreeSet::new(),
            &agent_principal(),
        );
        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].key.monitor, MonitorKind::Coverage);
    }

    #[test]
    fn scan_alarms_armed_implicit() {
        let cases = scan_alarms(
            Digest32([0x44; 32]),
            &[AlarmCandidate {
                key: sample_key(0),
                basis: NullBasis::ConditionalMoments,
                e: 100.5,
                threshold: 100.0,
            }],
            &BTreeSet::new(),
            &agent_principal(),
        );
        assert_eq!(cases.len(), 1);
        assert!(matches!(cases[0].state, InvestigationState::Alarmed { .. }));
    }

    #[test]
    fn supplied_debit_mismatch_490() {
        let err = validate_hypothesis_added(
            Some(Ratio::new(3, 20).unwrap()),
            Ratio::new(1, 20).unwrap(),
            Ratio::new(1, 10).unwrap(), // wrong; exact debit is 1/20
            true,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_490);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn unknown_member_490() {
        let err = validate_hypothesis_added(
            Some(Ratio::new(3, 20).unwrap()),
            Ratio::new(1, 20).unwrap(),
            Ratio::new(1, 20).unwrap(),
            false,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_490);
        assert_eq!(err.exit().0, 3);
    }
}
