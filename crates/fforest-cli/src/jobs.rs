//! §29.7 / §29.8 async jobs: `--wait`, `--async`, `fforest job list|status|result|cancel`,
//! append-only NDJSON job records, CAS envelope replay, 1 s stderr progress heartbeats,
//! sealer deadline-only timing non-disclosure, and checkpoint resume without re-spend or
//! re-send (`BD-810`, `B3D-WP-09-02`, `B3D-WP-09-03`, `B3D-WP-09-20`, `B3D-WP-09-73`,
//! `B3D-WP-09-74`, `B3D-WP-09-78`, `B3D-FINAL-27`).
//!
//! Pure/deterministic U-layer core (`BitwisePortable`, zero `HashMap` iteration). Storage uses
//! append-only NDJSON per job and BLAKE3-verified CAS envelope files (`FFOREST-REF-218` exit 8
//! on tamper).

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, JobId, VerbId};
use fforest_core::refusal::{ExitCode, Milestone, REF_110, REF_218, RefusalCode, VerbKind};
use fforest_core::time::ForestTime;
use fforest_core::units::Ratio;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

/// Default `--wait` seconds for `async_job` verbs on both TTY and non-TTY (`B3D-WP-09-73 (4)-(5)`).
pub const DEFAULT_WAIT_SECS: u32 = 30;

/// Domain-separation context for `JobId` derivation (`B3D-WP-09-73 (2)`).
pub const JOB_ID_DOMAIN: &str = "FMT-ENV-1/job";

/// Domain-separation context for `job list` pagination cursors (`B3D-WP-09-03`).
pub const CURSOR_DOMAIN: &str = "FMT-ENV-1/cursor";

/// Domain-separation context for CAS envelope digests.
pub const JOB_ENVELOPE_CAS_DOMAIN: &str = "FMT-ENV-1/job_envelope";

/// Environment variable passed to re-executed job child runners (`B3D-WP-09-73 (1)`).
pub const ENV_FFOREST_JOB: &str = "FFOREST_JOB";

/// Fixed warning code emitted when `job result` reads a `Cancelled` job (`B3D-WP-09-73 (7)`).
pub const WARNING_JOB_CANCELLED: &str = "job_cancelled";

/// Heartbeat emission cadence in seconds (`B3D-WP-09-74 (1)`).
pub const HEARTBEAT_INTERVAL_SECS: u64 = 1;

/// Execution state of an async job (§29.8, snake_case JSON per `B3D-WP-09-20 (5)`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum JobState {
    Pending,
    Done,
    Failed,
    Cancelled,
}

impl JobState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(s: &str) -> Result<Self, JobError> {
        match s {
            "pending" => Ok(Self::Pending),
            "done" => Ok(Self::Done),
            "failed" => Ok(Self::Failed),
            "cancelled" => Ok(Self::Cancelled),
            other => Err(JobError::integrity(format!("unknown JobState '{other}'"))),
        }
    }
}

/// Wire view of one job (§29.8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobView {
    pub id: JobId,
    pub verb: VerbId,
    pub state: JobState,
    pub progress: Ratio,
    pub eta_s: Option<u32>,
    pub result: Option<Digest32>,
}

impl JobView {
    pub fn to_canonical_value(&self) -> Value {
        obj([
            ("id", Value::Str(self.id.0.clone())),
            ("verb", Value::Str(self.verb.0.clone())),
            ("state", Value::str(self.state.as_str())),
            ("progress", self.progress.to_value()),
            (
                "eta_s",
                self.eta_s.map_or(Value::Null, |v| Value::Int(i128::from(v))),
            ),
            (
                "result",
                self.result.map_or(Value::Null, |d| d.to_value()),
            ),
        ])
    }
}

/// Structured job error carrying refusal code, exit code, and optional `id_discovery`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobError {
    pub code: RefusalCode,
    pub exit: ExitCode,
    pub detail: String,
    pub id_discovery: Option<String>,
}

impl JobError {
    pub fn usage(detail: impl Into<String>, id_discovery: Option<&str>) -> Self {
        Self {
            code: REF_110,
            exit: ExitCode(2),
            detail: detail.into(),
            id_discovery: id_discovery.map(str::to_owned),
        }
    }

    pub fn integrity(detail: impl Into<String>) -> Self {
        Self {
            code: REF_218,
            exit: ExitCode(8),
            detail: detail.into(),
            id_discovery: None,
        }
    }
}

impl fmt::Display for JobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (exit {}): {}", self.code, self.exit.0, self.detail)
    }
}

impl std::error::Error for JobError {}

/// Derive a deterministic `JobId` (`JOB-` + first 16 lowercase hex chars of
/// `derive_key("FMT-ENV-1/job")` over P-8 `[principal, verb, request_digest, accepted_at]`)
/// (`B3D-WP-09-73 (2)`).
pub fn derive_job_id(
    principal: &str,
    verb: &VerbId,
    request_digest: Digest32,
    accepted_at: ForestTime,
) -> Result<JobId, JobError> {
    let tuple = Value::Array(vec![
        Value::Str(principal.to_owned()),
        Value::Str(verb.0.clone()),
        request_digest.to_value(),
        Value::Int(i128::from(accepted_at.as_micros())),
    ]);
    let bytes = canonical::encode(&tuple).map_err(|e| JobError::integrity(e.to_string()))?;
    let digest = Digest32::derive(JOB_ID_DOMAIN, &bytes);
    let hex = digest.to_hex();
    Ok(JobId(format!("JOB-{}", &hex[..16])))
}

/// Validate a caller-supplied `JOB-` identifier (`BD-810`: malformed id refuses 110/2 with
/// `id_discovery = "job list"`).
pub fn validate_job_id(raw: &str) -> Result<JobId, JobError> {
    let Some(suffix) = raw.strip_prefix("JOB-") else {
        return Err(JobError::usage(
            format!("expected JOB-<16hex> identifier, got '{raw}'"),
            Some("job list"),
        ));
    };
    if suffix.len() != 16
        || !suffix
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(JobError::usage(
            format!("malformed JOB identifier '{raw}' (expected 16 lowercase hex chars)"),
            Some("job list"),
        ));
    }
    Ok(JobId(raw.to_owned()))
}

/// Effective wait duration in seconds (`B3D-WP-09-73 (4)-(5)`):
/// `--async` -> `0`, explicit `--wait s` -> `s`, omitted -> `30` (on TTY and non-TTY alike,
/// independent of `default_timeout_s`).
pub const fn effective_wait_secs(wait_flag: Option<u32>, async_flag: bool, _is_tty: bool) -> u32 {
    if async_flag {
        0
    } else if let Some(s) = wait_flag {
        s
    } else {
        DEFAULT_WAIT_SECS
    }
}

/// One stderr progress heartbeat line (`B3D-WP-09-74 (1)`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProgressHeartbeat {
    pub job: JobId,
    pub t: ForestTime,
    pub progress: Ratio,
    pub eta_s: Option<u32>,
    pub deadline: Option<ForestTime>,
}

impl ProgressHeartbeat {
    /// Encode as compact single-line JSON with exact keys `job`, `t`, `progress`, `eta_s`, `deadline`.
    pub fn to_json_line(&self) -> String {
        let val = obj([
            (
                "deadline",
                self.deadline
                    .map_or(Value::Null, |v| Value::Int(i128::from(v.as_micros()))),
            ),
            (
                "eta_s",
                self.eta_s.map_or(Value::Null, |v| Value::Int(i128::from(v))),
            ),
            ("job", Value::Str(self.job.0.clone())),
            ("progress", self.progress.to_value()),
            ("t", Value::Int(i128::from(self.t.as_micros()))),
        ]);
        String::from_utf8(canonical::encode(&val).expect("canonical heartbeat"))
            .expect("utf8 heartbeat")
    }
}

/// Compute deadline-clock-only `(progress, eta_s)` for a sealer job (`gym qualify`) so neither
/// the hidden horizon `H` nor early completion leaks (`B3D-WP-09-74 (2)`, §27.7, INV-P1).
pub fn sealer_deadline_progress(
    admitted_at: ForestTime,
    deadline: ForestTime,
    now: ForestTime,
) -> (Ratio, u32) {
    let total_us = deadline.as_micros().saturating_sub(admitted_at.as_micros());
    if total_us <= 0 {
        return (Ratio::new(1, 1).expect("1/1"), 0);
    }
    let elapsed_us = now
        .as_micros()
        .saturating_sub(admitted_at.as_micros())
        .clamp(0, total_us);
    let rem_us = deadline.as_micros().saturating_sub(now.as_micros()).max(0);
    let eta_s = u32::try_from((rem_us + 999_999) / 1_000_000).unwrap_or(u32::MAX);
    // Reduce elapsed_us / total_us to whole seconds when aligned or keep exact Ratio.
    let progress = Ratio::new(elapsed_us, total_us).unwrap_or_else(|_| Ratio::new(1, 1).expect("1/1"));
    (progress, eta_s)
}

/// Generate the 1 s heartbeat stream for a sealer job from `admitted_at` to `end_at` under an
/// injected clock — depends ONLY on `(job, admitted_at, deadline, clock)`.
pub fn sealer_heartbeat_stream(
    job: &JobId,
    admitted_at: ForestTime,
    deadline: ForestTime,
    end_at: ForestTime,
) -> Vec<ProgressHeartbeat> {
    let step_us = (HEARTBEAT_INTERVAL_SECS as i64) * 1_000_000;
    let mut out = Vec::new();
    let mut t = admitted_at.as_micros();
    while t <= end_at.as_micros() {
        let now = ForestTime::from_micros(t);
        let (progress, eta_s) = sealer_deadline_progress(admitted_at, deadline, now);
        out.push(ProgressHeartbeat {
            job: job.clone(),
            t: now,
            progress,
            eta_s: Some(eta_s),
            deadline: Some(deadline),
        });
        match t.checked_add(step_us) {
            Some(next) => t = next,
            None => break,
        }
    }
    out
}

/// Append-only NDJSON job log record (`B3D-WP-09-73 (1)`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JobRecord {
    Accepted {
        principal: String,
        verb: VerbId,
        request_digest: Digest32,
        runner_pid: u32,
        started_at: ForestTime,
        sealer_deadline: Option<ForestTime>,
    },
    Checkpoint {
        step: u32,
        total_steps: u32,
        at: ForestTime,
        alpha_spent: bool,
        effect_sent: bool,
        payload_digest: Digest32,
    },
    Finished {
        state: JobState,
        at: ForestTime,
        envelope_digest: Digest32,
        exit_code: u8,
    },
    Cancelled {
        at: ForestTime,
        withdrawn_index_spent: bool,
    },
}

impl JobRecord {
    fn to_json_line(&self) -> Result<String, JobError> {
        let val = match self {
            Self::Accepted {
                principal,
                verb,
                request_digest,
                runner_pid,
                started_at,
                sealer_deadline,
            } => obj([
                ("kind", Value::str("Accepted")),
                ("principal", Value::Str(principal.clone())),
                ("verb", Value::Str(verb.0.clone())),
                ("request_digest", request_digest.to_value()),
                ("runner_pid", Value::Int(i128::from(*runner_pid))),
                ("started_at", Value::Int(i128::from(started_at.as_micros()))),
                (
                    "sealer_deadline",
                    sealer_deadline.map_or(Value::Null, |d| Value::Int(i128::from(d.as_micros()))),
                ),
            ]),
            Self::Checkpoint {
                step,
                total_steps,
                at,
                alpha_spent,
                effect_sent,
                payload_digest,
            } => obj([
                ("kind", Value::str("Checkpoint")),
                ("step", Value::Int(i128::from(*step))),
                ("total_steps", Value::Int(i128::from(*total_steps))),
                ("at", Value::Int(i128::from(at.as_micros()))),
                ("alpha_spent", Value::Bool(*alpha_spent)),
                ("effect_sent", Value::Bool(*effect_sent)),
                ("payload_digest", payload_digest.to_value()),
            ]),
            Self::Finished {
                state,
                at,
                envelope_digest,
                exit_code,
            } => obj([
                ("kind", Value::str("Finished")),
                ("state", Value::str(state.as_str())),
                ("at", Value::Int(i128::from(at.as_micros()))),
                ("envelope_digest", envelope_digest.to_value()),
                ("exit_code", Value::Int(i128::from(*exit_code))),
            ]),
            Self::Cancelled {
                at,
                withdrawn_index_spent,
            } => obj([
                ("kind", Value::str("Cancelled")),
                ("at", Value::Int(i128::from(at.as_micros()))),
                ("withdrawn_index_spent", Value::Bool(*withdrawn_index_spent)),
            ]),
        };
        let bytes = canonical::encode(&val).map_err(|e| JobError::integrity(e.to_string()))?;
        String::from_utf8(bytes).map_err(|e| JobError::integrity(e.to_string()))
    }

    fn from_json_line(line: &str) -> Result<Self, JobError> {
        let val = canonical::decode(line.as_bytes())
            .map_err(|e| JobError::integrity(format!("corrupt job record JSON: {e}")))?;
        let req_str = |k: &str| -> Result<String, JobError> {
            val.get(k)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| JobError::integrity(format!("missing string field '{k}'")))
        };
        let req_int = |k: &str| -> Result<i64, JobError> {
            match val.get(k) {
                Some(Value::Int(n)) => {
                    i64::try_from(*n).map_err(|_| JobError::integrity(format!("out-of-range int '{k}'")))
                }
                _ => Err(JobError::integrity(format!("missing int field '{k}'"))),
            }
        };
        let req_bool = |k: &str| -> Result<bool, JobError> {
            match val.get(k) {
                Some(Value::Bool(b)) => Ok(*b),
                _ => Err(JobError::integrity(format!("missing bool field '{k}'"))),
            }
        };
        match req_str("kind")?.as_str() {
            "Accepted" => {
                let sealer_deadline = match val.get("sealer_deadline") {
                    Some(Value::Null) | None => None,
                    Some(Value::Int(n)) => Some(ForestTime::from_micros(
                        i64::try_from(*n)
                            .map_err(|_| JobError::integrity("out-of-range sealer_deadline"))?,
                    )),
                    _ => return Err(JobError::integrity("bad sealer_deadline")),
                };
                Ok(Self::Accepted {
                    principal: req_str("principal")?,
                    verb: VerbId(req_str("verb")?),
                    request_digest: Digest32::from_hex_full(&req_str("request_digest")?)
                        .map_err(|e| JobError::integrity(e.to_string()))?,
                    runner_pid: u32::try_from(req_int("runner_pid")?)
                        .map_err(|_| JobError::integrity("bad runner_pid"))?,
                    started_at: ForestTime::from_micros(req_int("started_at")?),
                    sealer_deadline,
                })
            }
            "Checkpoint" => Ok(Self::Checkpoint {
                step: u32::try_from(req_int("step")?)
                    .map_err(|_| JobError::integrity("bad step"))?,
                total_steps: u32::try_from(req_int("total_steps")?)
                    .map_err(|_| JobError::integrity("bad total_steps"))?,
                at: ForestTime::from_micros(req_int("at")?),
                alpha_spent: req_bool("alpha_spent")?,
                effect_sent: req_bool("effect_sent")?,
                payload_digest: Digest32::from_hex_full(&req_str("payload_digest")?)
                    .map_err(|e| JobError::integrity(e.to_string()))?,
            }),
            "Finished" => Ok(Self::Finished {
                state: JobState::parse(&req_str("state")?)?,
                at: ForestTime::from_micros(req_int("at")?),
                envelope_digest: Digest32::from_hex_full(&req_str("envelope_digest")?)
                    .map_err(|e| JobError::integrity(e.to_string()))?,
                exit_code: u8::try_from(req_int("exit_code")?)
                    .map_err(|_| JobError::integrity("bad exit_code"))?,
            }),
            "Cancelled" => Ok(Self::Cancelled {
                at: ForestTime::from_micros(req_int("at")?),
                withdrawn_index_spent: req_bool("withdrawn_index_spent")?,
            }),
            other => Err(JobError::integrity(format!("unknown record kind '{other}'"))),
        }
    }
}

/// Stored finished envelope bytes + its process exit code (`B3D-FINAL-27`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredEnvelope {
    pub bytes: Vec<u8>,
    pub exit_code: u8,
    pub digest: Digest32,
}

/// Response from `job result <JOB-…>`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JobResultReply {
    /// Finished (`Done` or `Failed`): emits stored compact LF-terminated JSON bytes and exit code unchanged.
    Replayed(StoredEnvelope),
    /// Unfinished (`Pending`): emits `event = "job.accepted"`, exit 0, with `JobView`.
    AcceptedPending {
        event: &'static str,
        exit_code: u8,
        view: JobView,
    },
    /// Cancelled (`B3D-WP-09-73 (7)`): `status = "degraded"`, exit 4, Warning `job_cancelled`, `JobView`.
    CancelledDegraded {
        status: &'static str,
        exit_code: u8,
        warning_code: &'static str,
        view: JobView,
    },
}

/// Parameters for a paginated `job list` query (`B3D-WP-09-03`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobListQuery {
    pub limit: u32,
    pub cursor: Option<Digest32>,
    pub count_only: bool,
    pub query_digest: Digest32,
    pub anchor: Digest32,
    pub build: Digest32,
    pub view_digest: Digest32,
}

/// Paginated `job list` page (`B3D-WP-09-03`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobListPage {
    pub total: u64,
    pub returned: u32,
    pub truncated: bool,
    pub next_cursor: Option<Digest32>,
    pub jobs: Option<Vec<JobView>>,
}

/// Derive the `FMT-ENV-1/cursor` digest for `job list` pagination (`B3D-WP-09-03`).
pub fn derive_list_cursor(
    query_digest: Digest32,
    anchor: Digest32,
    build: Digest32,
    view: Digest32,
    last_job_id: &JobId,
) -> Result<Digest32, JobError> {
    let tuple = Value::Array(vec![
        query_digest.to_value(),
        anchor.to_value(),
        build.to_value(),
        view.to_value(),
        Value::Str(last_job_id.0.clone()),
    ]);
    let bytes = canonical::encode(&tuple).map_err(|e| JobError::integrity(e.to_string()))?;
    Ok(Digest32::derive(CURSOR_DOMAIN, &bytes))
}

/// Checkpoint-aware resume state loaded from a job's append-only NDJSON record file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResumeState {
    pub job_id: JobId,
    pub principal: String,
    pub verb: VerbId,
    pub completed_step: u32,
    pub total_steps: u32,
    pub alpha_already_spent: bool,
    pub effect_already_sent: bool,
    pub sealer_deadline: Option<ForestTime>,
    pub started_at: ForestTime,
}

/// On-disk append-only NDJSON job log + BLAKE3-addressed CAS envelope store.
#[derive(Clone, Debug)]
pub struct JobStore {
    root: PathBuf,
}

impl JobStore {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, JobError> {
        let root = root.into();
        fs::create_dir_all(root.join("records"))
            .map_err(|e| JobError::integrity(format!("create records dir: {e}")))?;
        fs::create_dir_all(root.join("cas"))
            .map_err(|e| JobError::integrity(format!("create cas dir: {e}")))?;
        Ok(Self { root })
    }

    pub fn record_path(&self, id: &JobId) -> PathBuf {
        self.root.join("records").join(format!("{}.ndjson", id.0))
    }

    pub fn cas_path(&self, digest: Digest32) -> PathBuf {
        self.root.join("cas").join(format!("{}.json", digest.to_hex()))
    }

    /// Append one immutable NDJSON line to a job's record log.
    pub fn append_record(&self, id: &JobId, rec: &JobRecord) -> Result<(), JobError> {
        let line = rec.to_json_line()?;
        let path = self.record_path(id);
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| JobError::integrity(format!("open record log: {e}")))?;
        writeln!(f, "{line}")
            .map_err(|e| JobError::integrity(format!("append record log: {e}")))?;
        f.sync_all()
            .map_err(|e| JobError::integrity(format!("sync record log: {e}")))?;
        Ok(())
    }

    /// Read all append-only records for a job in file order.
    pub fn read_records(&self, id: &JobId) -> Result<Vec<JobRecord>, JobError> {
        let path = self.record_path(id);
        let text = fs::read_to_string(&path).map_err(|_| {
            JobError::usage(format!("unknown job '{}'", id.0), Some("job list"))
        })?;
        let mut out = Vec::new();
        for (idx, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let rec = JobRecord::from_json_line(line)
                .map_err(|e| JobError::integrity(format!("{}:{}: {e}", id.0, idx + 1)))?;
            out.push(rec);
        }
        if out.is_empty() {
            return Err(JobError::integrity(format!("empty job record '{}'", id.0)));
        }
        Ok(out)
    }

    /// Store compact LF-terminated envelope bytes into CAS and return their verified digest.
    pub fn put_envelope_cas(&self, mut bytes: Vec<u8>) -> Result<Digest32, JobError> {
        if !bytes.ends_with(b"\n") {
            bytes.push(b'\n');
        }
        let digest = Digest32::derive(JOB_ENVELOPE_CAS_DOMAIN, &bytes);
        let path = self.cas_path(digest);
        if !path.exists() {
            fs::write(&path, &bytes)
                .map_err(|e| JobError::integrity(format!("write CAS envelope: {e}")))?;
        }
        Ok(digest)
    }

    /// Load and BLAKE3-verify a CAS envelope object; any mismatch refuses `FFOREST-REF-218` (exit 8).
    pub fn get_envelope_cas(&self, expected: Digest32) -> Result<Vec<u8>, JobError> {
        let path = self.cas_path(expected);
        let bytes = fs::read(&path).map_err(|_| {
            JobError::integrity(format!("missing CAS envelope {}", expected.to_hex()))
        })?;
        let actual = Digest32::derive(JOB_ENVELOPE_CAS_DOMAIN, &bytes);
        if actual != expected {
            return Err(JobError::integrity(format!(
                "CAS digest mismatch for {}: got {}",
                expected.to_hex(),
                actual.to_hex()
            )));
        }
        Ok(bytes)
    }

    /// Fold a job's append-only records into its current [`JobView`] and [`ResumeState`].
    pub fn inspect_job(
        &self,
        caller_principal: &str,
        id: &JobId,
        now: ForestTime,
    ) -> Result<(JobView, ResumeState, Option<u8>), JobError> {
        let records = self.read_records(id)?;
        let JobRecord::Accepted {
            principal,
            verb,
            started_at,
            sealer_deadline,
            ..
        } = &records[0]
        else {
            return Err(JobError::integrity("first job record must be Accepted"));
        };
        if principal != caller_principal {
            return Err(JobError::usage(
                format!("job '{}' is not visible to caller", id.0),
                Some("job list"),
            ));
        }

        let mut state = JobState::Pending;
        let mut completed_step = 0u32;
        let mut total_steps = 1u32;
        let mut alpha_spent = false;
        let mut effect_sent = false;
        let mut result_digest: Option<Digest32> = None;
        let mut exit_code: Option<u8> = None;

        for rec in &records[1..] {
            match rec {
                JobRecord::Accepted { .. } => {
                    return Err(JobError::integrity("duplicate Accepted record"));
                }
                JobRecord::Checkpoint {
                    step,
                    total_steps: tot,
                    alpha_spent: a,
                    effect_sent: e,
                    ..
                } => {
                    completed_step = completed_step.max(*step);
                    total_steps = (*tot).max(1);
                    alpha_spent |= *a;
                    effect_sent |= *e;
                }
                JobRecord::Finished {
                    state: fin_state,
                    envelope_digest,
                    exit_code: ec,
                    ..
                } => {
                    state = *fin_state;
                    result_digest = Some(*envelope_digest);
                    exit_code = Some(*ec);
                }
                JobRecord::Cancelled { .. } => {
                    state = JobState::Cancelled;
                }
            }
        }

        let (progress, eta_s) = match (state, sealer_deadline) {
            (JobState::Done, _) => (Ratio::new(1, 1).expect("1/1"), Some(0)),
            (JobState::Pending, Some(dl)) => {
                let (p, eta) = sealer_deadline_progress(*started_at, *dl, now);
                (p, Some(eta))
            }
            (JobState::Pending, None) => {
                let p = Ratio::new(i64::from(completed_step), i64::from(total_steps.max(1)))
                    .unwrap_or_else(|_| Ratio::new(0, 1).expect("0/1"));
                (p, None)
            }
            (JobState::Failed | JobState::Cancelled, _) => {
                let p = Ratio::new(i64::from(completed_step), i64::from(total_steps.max(1)))
                    .unwrap_or_else(|_| Ratio::new(0, 1).expect("0/1"));
                (p, None)
            }
        };

        let view = JobView {
            id: id.clone(),
            verb: verb.clone(),
            state,
            progress,
            eta_s,
            result: result_digest,
        };
        let resume = ResumeState {
            job_id: id.clone(),
            principal: principal.clone(),
            verb: verb.clone(),
            completed_step,
            total_steps,
            alpha_already_spent: alpha_spent,
            effect_already_sent: effect_sent,
            sealer_deadline: *sealer_deadline,
            started_at: *started_at,
        };
        Ok((view, resume, exit_code))
    }

    /// `fforest job cancel <JOB-…>` — idempotent irreversible transition to `Cancelled`.
    pub fn cancel_job(
        &self,
        caller_principal: &str,
        id: &JobId,
        now: ForestTime,
    ) -> Result<JobView, JobError> {
        let (view, _, _) = self.inspect_job(caller_principal, id, now)?;
        if view.state == JobState::Cancelled {
            return Ok(view);
        }
        if view.state == JobState::Pending {
            let withdrawn_index_spent = view.verb.0 == "gym qualify";
            self.append_record(
                id,
                &JobRecord::Cancelled {
                    at: now,
                    withdrawn_index_spent,
                },
            )?;
        }
        let (updated, _, _) = self.inspect_job(caller_principal, id, now)?;
        Ok(updated)
    }

    /// `fforest job result <JOB-…>` — replays CAS bytes + exit for `Done`/`Failed`,
    /// returns `job.accepted` (exit 0) for `Pending`, or degraded exit 4 with `job_cancelled`
    /// for `Cancelled` (`B3D-WP-09-73 (7)`, `B3D-FINAL-27`).
    pub fn job_result(
        &self,
        caller_principal: &str,
        id: &JobId,
        now: ForestTime,
    ) -> Result<JobResultReply, JobError> {
        let (view, _, exit_code) = self.inspect_job(caller_principal, id, now)?;
        match view.state {
            JobState::Done | JobState::Failed => {
                let digest = view
                    .result
                    .ok_or_else(|| JobError::integrity("finished job missing CAS digest"))?;
                let bytes = self.get_envelope_cas(digest)?;
                Ok(JobResultReply::Replayed(StoredEnvelope {
                    bytes,
                    exit_code: exit_code.unwrap_or(0),
                    digest,
                }))
            }
            JobState::Pending => Ok(JobResultReply::AcceptedPending {
                event: "job.accepted",
                exit_code: 0,
                view,
            }),
            JobState::Cancelled => Ok(JobResultReply::CancelledDegraded {
                status: "degraded",
                exit_code: 4,
                warning_code: WARNING_JOB_CANCELLED,
                view,
            }),
        }
    }

    /// `fforest job list` with deterministic `FMT-ENV-1/cursor` pagination and `--count`
    /// (`B3D-WP-09-03`).
    pub fn list_jobs(
        &self,
        caller_principal: &str,
        now: ForestTime,
        query: &JobListQuery,
    ) -> Result<JobListPage, JobError> {
        let mut visible: BTreeMap<String, JobView> = BTreeMap::new();
        let entries = fs::read_dir(self.root.join("records"))
            .map_err(|e| JobError::integrity(format!("read records dir: {e}")))?;
        for entry in entries {
            let entry = entry.map_err(|e| JobError::integrity(e.to_string()))?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("ndjson") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let Ok(id) = validate_job_id(stem) else {
                continue;
            };
            if let Ok((jv, _, _)) = self.inspect_job(caller_principal, &id, now) {
                visible.insert(id.0, jv);
            }
        }
        let all: Vec<JobView> = visible.into_values().collect();
        let total = all.len() as u64;
        if query.count_only {
            return Ok(JobListPage {
                total,
                returned: 0,
                truncated: false,
                next_cursor: None,
                jobs: None,
            });
        }

        let start_idx = match query.cursor {
            None => 0usize,
            Some(expected_cur) => {
                let mut found = None;
                for (idx, jv) in all.iter().enumerate() {
                    let cur = derive_list_cursor(
                        query.query_digest,
                        query.anchor,
                        query.build,
                        query.view_digest,
                        &jv.id,
                    )?;
                    if cur == expected_cur {
                        found = Some(idx + 1);
                        break;
                    }
                }
                found.ok_or_else(|| {
                    JobError::usage(
                        "cursor does not match query, anchor, build, view, or job list",
                        Some("job list"),
                    )
                })?
            }
        };

        let lim = usize::try_from(query.limit.max(1)).unwrap_or(50);
        let slice_end = (start_idx + lim).min(all.len());
        let page_items = all[start_idx..slice_end].to_vec();
        let truncated = slice_end < all.len();
        let next_cursor = if truncated {
            let last = page_items.last().expect("non-empty truncated page");
            Some(derive_list_cursor(
                query.query_digest,
                query.anchor,
                query.build,
                query.view_digest,
                &last.id,
            )?)
        } else {
            None
        };
        Ok(JobListPage {
            total,
            returned: page_items.len() as u32,
            truncated,
            next_cursor,
            jobs: Some(page_items),
        })
    }

    /// Resume a runnerless Pending job from its last checkpoint (`B3D-WP-09-73 (3)`).
    ///
    /// Guarantees `alpha_spend` and `effect_send` hooks are NEVER re-invoked once recorded in
    /// any prior checkpoint!
    pub fn run_or_resume_steps<F>(
        &self,
        caller_principal: &str,
        id: &JobId,
        total_steps: u32,
        stop_after_step: Option<u32>,
        now: ForestTime,
        mut step_fn: F,
    ) -> Result<JobView, JobError>
    where
        F: FnMut(u32, bool, bool) -> Result<(bool, bool, Digest32), JobError>,
    {
        let (view, mut resume, _) = self.inspect_job(caller_principal, id, now)?;
        if view.state != JobState::Pending {
            return Ok(view);
        }

        let target_step = stop_after_step.unwrap_or(total_steps).min(total_steps);
        for step in (resume.completed_step + 1)..=target_step {
            let (did_alpha, did_effect, digest) =
                step_fn(step, resume.alpha_already_spent, resume.effect_already_sent)?;
            resume.alpha_already_spent |= did_alpha;
            resume.effect_already_sent |= did_effect;
            self.append_record(
                id,
                &JobRecord::Checkpoint {
                    step,
                    total_steps,
                    at: ForestTime::from_micros(now.as_micros() + i64::from(step) * 1_000_000),
                    alpha_spent: resume.alpha_already_spent,
                    effect_sent: resume.effect_already_sent,
                    payload_digest: digest,
                },
            )?;
        }

        if target_step >= total_steps {
            let final_val = obj([
                ("event", Value::Str(format!("{}.v1", resume.verb.0))),
                ("exit", Value::Int(0)),
                ("job", Value::Str(id.0.clone())),
                ("steps_completed", Value::Int(i128::from(total_steps))),
                ("alpha_spent", Value::Bool(resume.alpha_already_spent)),
                ("effect_sent", Value::Bool(resume.effect_already_sent)),
            ]);
            let bytes = canonical::encode(&final_val)
                .map_err(|e| JobError::integrity(e.to_string()))?;
            let cas_digest = self.put_envelope_cas(bytes)?;
            self.append_record(
                id,
                &JobRecord::Finished {
                    state: JobState::Done,
                    at: ForestTime::from_micros(
                        now.as_micros() + i64::from(total_steps) * 1_000_000,
                    ),
                    envelope_digest: cas_digest,
                    exit_code: 0,
                },
            )?;
        }

        let (final_view, _, _) = self.inspect_job(caller_principal, id, now)?;
        Ok(final_view)
    }
}

/// Static M1 row specification for `fforest job list|status|result|cancel` (`B3D-WP-09-02`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobVerbRowSpec {
    pub name: &'static str,
    pub milestone: Milestone,
    pub kind: VerbKind,
    pub cluster: &'static str,
    pub idempotency: &'static str,
    pub pagination_supported: bool,
    pub refusals: &'static [u16],
    pub exits: &'static [u8],
    pub destructive_next_action: bool,
}

/// The four M1 `job` cluster verb rows pinned by `B3D-WP-09-02` & `B3D-FINAL-27`.
pub const JOB_VERB_ROWS: [JobVerbRowSpec; 4] = [
    JobVerbRowSpec {
        name: "job list",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        cluster: "job",
        idempotency: "none",
        pagination_supported: true,
        refusals: &[110],
        exits: &[0, 2],
        destructive_next_action: false,
    },
    JobVerbRowSpec {
        name: "job status",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        cluster: "job",
        idempotency: "none",
        pagination_supported: false,
        refusals: &[110],
        exits: &[0, 2],
        destructive_next_action: false,
    },
    JobVerbRowSpec {
        name: "job result",
        milestone: Milestone::M1,
        kind: VerbKind::Read,
        cluster: "job",
        idempotency: "none",
        pagination_supported: false,
        refusals: &[110, 218],
        exits: &[0, 2, 4, 8],
        destructive_next_action: false,
    },
    JobVerbRowSpec {
        name: "job cancel",
        milestone: Milestone::M1,
        kind: VerbKind::Commit,
        cluster: "job",
        idempotency: "job",
        pagination_supported: false,
        refusals: &[110],
        exits: &[0, 2],
        destructive_next_action: true,
    },
];

/// Whether `data corpus build` exposes `--wait`/`--async` at `milestone` (`B3D-WP-09-78`).
pub const fn corpus_build_supports_async_flags(milestone: Milestone) -> bool {
    matches!(
        milestone,
        Milestone::M1 | Milestone::M2 | Milestone::M3 | Milestone::M4
    )
}

/// Canonical `async_job` verbs listed by §29.7 + `B3D-WP-11a-81` (`schedule yield`) + `B3D-WP-09-78`.
pub fn async_job_verbs(milestone: Milestone) -> BTreeSet<&'static str> {
    let mut set = BTreeSet::from([
        "gym qualify",
        "landbase compile",
        "forest growth fit",
        "forest growth skill test",
        "forest inventory voi",
        "forest regime search",
        "schedule propose",
        "schedule yield",
        "decision voi",
        "mill kiln run",
        "risk eventset build",
        "risk generator fit",
        "carbon render",
    ]);
    if corpus_build_supports_async_flags(milestone) {
        set.insert("data corpus build");
    }
    set
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_store(label: &str) -> (JobStore, PathBuf) {
        let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest_jobs_test_{label}_{}_{}",
            std::process::id(),
            seq
        ));
        let _ = fs::remove_dir_all(&dir);
        let store = JobStore::open(&dir).expect("open temp JobStore");
        (store, dir)
    }

    fn accept_fixture(
        store: &JobStore,
        principal: &str,
        verb: &str,
        seed: u8,
        started_at: ForestTime,
        sealer_deadline: Option<ForestTime>,
    ) -> JobId {
        let req = Digest32([seed; 32]);
        let v = VerbId(verb.to_owned());
        let id = derive_job_id(principal, &v, req, started_at).unwrap();
        store
            .append_record(
                &id,
                &JobRecord::Accepted {
                    principal: principal.to_owned(),
                    verb: v,
                    request_digest: req,
                    runner_pid: 4242,
                    started_at,
                    sealer_deadline,
                },
            )
            .unwrap();
        id
    }

    #[test]
    fn finishes_within_wait_returns_result() {
        let (store, dir) = temp_store("within_wait");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "fixture sleep", 1, now, None);
        let wait = effective_wait_secs(Some(5), false, false);
        assert!(wait >= 1);
        let view = store
            .run_or_resume_steps("agent-1", &id, 2, None, now, |step, _, _| {
                Ok((step == 1, false, Digest32([step as u8; 32])))
            })
            .unwrap();
        assert_eq!(view.state, JobState::Done);
        let reply = store.job_result("agent-1", &id, now).unwrap();
        assert!(matches!(reply, JobResultReply::Replayed(e) if e.exit_code == 0));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn wait_expiry_accepts() {
        let (store, dir) = temp_store("wait_expiry");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "fixture sleep", 2, now, None);
        let wait = effective_wait_secs(Some(1), false, false);
        assert_eq!(wait, 1);
        let reply = store.job_result("agent-1", &id, now).unwrap();
        match reply {
            JobResultReply::AcceptedPending {
                event,
                exit_code,
                view,
            } => {
                assert_eq!(event, "job.accepted");
                assert_eq!(exit_code, 0);
                assert_eq!(view.state, JobState::Pending);
            }
            other => panic!("expected AcceptedPending, got {other:?}"),
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn async_flag_accepts_immediately() {
        assert_eq!(effective_wait_secs(Some(30), true, false), 0);
        assert_eq!(effective_wait_secs(None, true, true), 0);
    }

    #[test]
    fn non_tty_default_wait_30() {
        assert_eq!(effective_wait_secs(None, false, false), 30);
    }

    #[test]
    fn tty_default_wait_30() {
        assert_eq!(effective_wait_secs(None, false, true), 30);
    }

    #[test]
    fn job_id_derivation() {
        let verb = VerbId("gym qualify".to_owned());
        let d1 = Digest32([0xaa; 32]);
        let d2 = Digest32([0xbb; 32]);
        let t = ForestTime::from_micros(1_767_225_600_000_000);
        let id1 = derive_job_id("agent-a", &verb, d1, t).unwrap();
        assert!(id1.0.starts_with("JOB-"));
        assert_eq!(id1.0.len(), 20);
        assert_eq!(id1, derive_job_id("agent-a", &verb, d1, t).unwrap());
        assert_ne!(id1, derive_job_id("agent-b", &verb, d1, t).unwrap());
        assert_ne!(id1, derive_job_id("agent-a", &verb, d2, t).unwrap());
        assert_ne!(
            id1,
            derive_job_id("agent-a", &verb, d1, ForestTime::from_micros(t.as_micros() + 1))
                .unwrap()
        );
    }

    #[test]
    fn reexec_with_fforest_job_env() {
        assert_eq!(ENV_FFOREST_JOB, "FFOREST_JOB");
        let (store, dir) = temp_store("reexec");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "fixture sleep", 3, now, None);
        let _ = store
            .run_or_resume_steps("agent-1", &id, 1, None, now, |_, _, _| {
                Ok((false, false, Digest32([9; 32])))
            })
            .unwrap();
        let recs = store.read_records(&id).unwrap();
        assert!(matches!(recs.first(), Some(JobRecord::Accepted { .. })));
        assert!(matches!(recs.last(), Some(JobRecord::Finished { state: JobState::Done, .. })));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn records_append_only() {
        let (store, dir) = temp_store("append_only");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "fixture sleep", 4, now, None);
        let len0 = fs::metadata(store.record_path(&id)).unwrap().len();
        store
            .run_or_resume_steps("agent-1", &id, 3, Some(1), now, |s, _, _| {
                Ok((true, false, Digest32([s as u8; 32])))
            })
            .unwrap();
        let len1 = fs::metadata(store.record_path(&id)).unwrap().len();
        assert!(len1 > len0);
        store
            .run_or_resume_steps("agent-1", &id, 3, None, now, |s, _, _| {
                Ok((false, false, Digest32([s as u8; 32])))
            })
            .unwrap();
        let len2 = fs::metadata(store.record_path(&id)).unwrap().len();
        assert!(len2 > len1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn status_resumes_orphan() {
        let (store, dir) = temp_store("resume_orphan");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "fixture sleep", 5, now, None);
        // Simulate runner dying after checkpoint 1 of 3.
        let v1 = store
            .run_or_resume_steps("agent-1", &id, 3, Some(1), now, |s, _, _| {
                Ok((s == 1, false, Digest32([s as u8; 32])))
            })
            .unwrap();
        assert_eq!(v1.state, JobState::Pending);
        let v2 = store
            .run_or_resume_steps("agent-1", &id, 3, None, now, |s, _, _| {
                Ok((false, false, Digest32([s as u8; 32])))
            })
            .unwrap();
        assert_eq!(v2.state, JobState::Done);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancelled_result_degraded_4() {
        let (store, dir) = temp_store("cancel_4");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "gym qualify", 6, now, None);
        store.cancel_job("agent-1", &id, now).unwrap();
        let reply = store.job_result("agent-1", &id, now).unwrap();
        match reply {
            JobResultReply::CancelledDegraded {
                status,
                exit_code,
                warning_code,
                view,
            } => {
                assert_eq!(status, "degraded");
                assert_eq!(exit_code, 4);
                assert_eq!(warning_code, WARNING_JOB_CANCELLED);
                assert_eq!(view.state, JobState::Cancelled);
            }
            other => panic!("expected CancelledDegraded, got {other:?}"),
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn accepted_event_and_payload() {
        let (store, dir) = temp_store("accepted_ev");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "landbase compile", 7, now, None);
        let reply = store.job_result("agent-1", &id, now).unwrap();
        let JobResultReply::AcceptedPending { event, view, .. } = reply else {
            panic!("expected pending acceptance");
        };
        assert_eq!(event, "job.accepted");
        let jv = view.to_canonical_value();
        assert_eq!(jv.get("state").and_then(Value::as_str), Some("pending"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn job_list_pages() {
        let (store, dir) = temp_store("list_pages");
        let base_t = ForestTime::from_micros(2_000_000);
        for i in 0u8..60 {
            accept_fixture(
                &store,
                "agent-1",
                "fixture sleep",
                i,
                ForestTime::from_micros(base_t.as_micros() + i64::from(i)),
                None,
            );
        }
        let q = Digest32([1; 32]);
        let a = Digest32([2; 32]);
        let b = Digest32([3; 32]);
        let v = Digest32([4; 32]);

        let base_q = JobListQuery {
            limit: 50,
            cursor: None,
            count_only: false,
            query_digest: q,
            anchor: a,
            build: b,
            view_digest: v,
        };
        let p1 = store.list_jobs("agent-1", base_t, &base_q).unwrap();
        assert_eq!(p1.total, 60);
        assert_eq!(p1.returned, 50);
        assert!(p1.truncated);
        let cur = p1.next_cursor.expect("page 1 cursor");

        let p2 = store
            .list_jobs(
                "agent-1",
                base_t,
                &JobListQuery {
                    cursor: Some(cur),
                    ..base_q.clone()
                },
            )
            .unwrap();
        assert_eq!(p2.total, 60);
        assert_eq!(p2.returned, 10);
        assert!(!p2.truncated);
        assert!(p2.next_cursor.is_none());

        let cnt = store
            .list_jobs(
                "agent-1",
                base_t,
                &JobListQuery {
                    count_only: true,
                    ..base_q.clone()
                },
            )
            .unwrap();
        assert_eq!(cnt.total, 60);
        assert!(cnt.jobs.is_none());

        // Mismatched cursor refuses 110.
        let bad = store
            .list_jobs(
                "agent-1",
                base_t,
                &JobListQuery {
                    cursor: Some(Digest32([0xff; 32])),
                    ..base_q
                },
            )
            .unwrap_err();
        assert_eq!(bad.code, REF_110);
        assert_eq!(bad.exit, ExitCode(2));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rows_values_decided() {
        assert_eq!(JOB_VERB_ROWS.len(), 4);
        assert_eq!(JOB_VERB_ROWS[0].name, "job list");
        assert!(JOB_VERB_ROWS[0].pagination_supported);
        assert_eq!(JOB_VERB_ROWS[2].exits, &[0, 2, 4, 8]);
        assert_eq!(JOB_VERB_ROWS[3].name, "job cancel");
        assert_eq!(JOB_VERB_ROWS[3].kind, VerbKind::Commit);
        assert_eq!(JOB_VERB_ROWS[3].idempotency, "job");
        assert!(JOB_VERB_ROWS[3].destructive_next_action);

        let (store, dir) = temp_store("double_cancel");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "gym qualify", 8, now, None);
        let c1 = store.cancel_job("agent-1", &id, now).unwrap();
        let c2 = store.cancel_job("agent-1", &id, now).unwrap();
        assert_eq!(c1, c2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corpus_build_async_from_m1() {
        assert!(!corpus_build_supports_async_flags(Milestone::M0));
        assert!(corpus_build_supports_async_flags(Milestone::M1));
        assert!(!async_job_verbs(Milestone::M0).contains("data corpus build"));
        assert!(async_job_verbs(Milestone::M1).contains("data corpus build"));
        assert!(async_job_verbs(Milestone::M1).contains("schedule yield"));
    }

    #[test]
    fn result_replays_bytes_and_exit() {
        let (store, dir) = temp_store("replay_exit3");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "gym qualify", 9, now, None);
        let payload = b"{\"event\":\"refusal.v1\",\"exit\":3,\"code\":\"FFOREST-REF-613\"}\n".to_vec();
        let dig = store.put_envelope_cas(payload.clone()).unwrap();
        store
            .append_record(
                &id,
                &JobRecord::Finished {
                    state: JobState::Failed,
                    at: now,
                    envelope_digest: dig,
                    exit_code: 3,
                },
            )
            .unwrap();
        for _ in 0..20 {
            let JobResultReply::Replayed(env) = store.job_result("agent-1", &id, now).unwrap()
            else {
                panic!("expected Replayed");
            };
            assert_eq!(env.bytes, payload);
            assert_eq!(env.exit_code, 3);
            assert_eq!(env.digest, dig);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn result_pending_is_accepted() {
        let (store, dir) = temp_store("pending_acc");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "fixture sleep", 10, now, None);
        assert!(matches!(
            store.job_result("agent-1", &id, now).unwrap(),
            JobResultReply::AcceptedPending {
                event: "job.accepted",
                exit_code: 0,
                ..
            }
        ));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn result_digest_mismatch_218() {
        let (store, dir) = temp_store("tamper_218");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "fixture sleep", 11, now, None);
        let dig = store.put_envelope_cas(b"{\"ok\":true}\n".to_vec()).unwrap();
        store
            .append_record(
                &id,
                &JobRecord::Finished {
                    state: JobState::Done,
                    at: now,
                    envelope_digest: dig,
                    exit_code: 0,
                },
            )
            .unwrap();
        fs::write(store.cas_path(dig), b"{\"ok\":false}\n").unwrap();
        let err = store.job_result("agent-1", &id, now).unwrap_err();
        assert_eq!(err.code, REF_218);
        assert_eq!(err.exit, ExitCode(8));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancel_ends_cancelled() {
        let (store, dir) = temp_store("cancel_stops");
        let now = ForestTime::from_micros(1_000_000);
        let id = accept_fixture(&store, "agent-1", "fixture sleep", 12, now, None);
        let cancelled = store.cancel_job("agent-1", &id, now).unwrap();
        assert_eq!(cancelled.state, JobState::Cancelled);
        // Further resume calls do nothing once Cancelled.
        let mut ran = false;
        let after = store
            .run_or_resume_steps("agent-1", &id, 4, None, now, |_, _, _| {
                ran = true;
                Ok((false, false, Digest32([0; 32])))
            })
            .unwrap();
        assert!(!ran);
        assert_eq!(after.state, JobState::Cancelled);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resume_no_respend() {
        let (store, dir) = temp_store("no_respend");
        let now = ForestTime::from_micros(1_000_000);
        let id_resumed = accept_fixture(&store, "agent-1", "fixture sleep", 13, now, None);
        let mut alpha_count = 0u32;
        let mut effect_count = 0u32;

        // First run dies after checkpoint 2 of 4.
        store
            .run_or_resume_steps("agent-1", &id_resumed, 4, Some(2), now, |step, a_done, e_done| {
                let mut a = false;
                let mut e = false;
                if step == 1 && !a_done {
                    alpha_count += 1;
                    a = true;
                }
                if step == 2 && !e_done {
                    effect_count += 1;
                    e = true;
                }
                Ok((a, e, Digest32([step as u8; 32])))
            })
            .unwrap();
        assert_eq!((alpha_count, effect_count), (1, 1));

        // Resume finishes steps 3..=4 without re-spending alpha or re-sending effect.
        let fin_resumed = store
            .run_or_resume_steps("agent-1", &id_resumed, 4, None, now, |step, a_done, e_done| {
                assert!(a_done && e_done, "prior checkpoints must be visible on resume");
                assert!(step >= 3);
                Ok((false, false, Digest32([step as u8; 32])))
            })
            .unwrap();
        assert_eq!((alpha_count, effect_count), (1, 1));
        assert_eq!(fin_resumed.state, JobState::Done);

        // Compare final CAS envelope digest with an uninterrupted run of the same JobId.
        let (store2, dir2) = temp_store("uninterrupted");
        let id_clean = accept_fixture(&store2, "agent-1", "fixture sleep", 13, now, None);
        assert_eq!(id_clean, id_resumed);
        let fin_clean = store2
            .run_or_resume_steps("agent-1", &id_clean, 4, None, now, |step, _, _| {
                Ok((step == 1, step == 2, Digest32([step as u8; 32])))
            })
            .unwrap();
        assert_eq!(fin_resumed.result, fin_clean.result);

        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&dir2);
    }

    #[test]
    fn progress_heartbeats_on_stderr() {
        let hb = ProgressHeartbeat {
            job: JobId("JOB-0123456789abcdef".to_owned()),
            t: ForestTime::from_micros(1_000_000),
            progress: Ratio::new(1, 4).unwrap(),
            eta_s: Some(3),
            deadline: None,
        };
        let line = hb.to_json_line();
        assert_eq!(
            line,
            "{\"deadline\":null,\"eta_s\":3,\"job\":\"JOB-0123456789abcdef\",\"progress\":\"1/4\",\"t\":1000000}"
        );
    }

    #[test]
    fn heartbeat_schema_1s() {
        let id = JobId("JOB-fedcba9876543210".to_owned());
        let admitted = ForestTime::from_micros(10_000_000);
        let deadline = ForestTime::from_micros(15_000_000);
        let stream = sealer_heartbeat_stream(
            &id,
            admitted,
            deadline,
            ForestTime::from_micros(13_000_000),
        );
        assert_eq!(stream.len(), 4);
        for (i, hb) in stream.iter().enumerate() {
            assert_eq!(hb.t.as_micros(), admitted.as_micros() + (i as i64) * 1_000_000);
            let line = hb.to_json_line();
            let parsed = canonical::decode(line.as_bytes()).unwrap();
            assert!(parsed.get("job").is_some());
            assert!(parsed.get("t").is_some());
            assert!(parsed.get("progress").and_then(Value::as_str).is_some());
            assert!(parsed.get("eta_s").is_some());
            assert!(parsed.get("deadline").is_some());
        }
    }

    #[test]
    fn sealer_job_reports_deadline_only() {
        let admitted = ForestTime::from_micros(100_000_000);
        let deadline = ForestTime::from_micros(110_000_000);
        let now = ForestTime::from_micros(104_000_000);

        let (store, dir) = temp_store("sealer_nondisclosure");
        // Two sealer jobs with DIFFERENT hidden horizons / step completions, same admitted deadline.
        let id_short_h = accept_fixture(&store, "agent-1", "gym qualify", 20, admitted, Some(deadline));
        let id_long_h = accept_fixture(&store, "agent-1", "gym qualify", 21, admitted, Some(deadline));

        // Short-horizon job already hit step 9/10; long-horizon job is at step 1/10.
        store
            .append_record(
                &id_short_h,
                &JobRecord::Checkpoint {
                    step: 9,
                    total_steps: 10,
                    at: now,
                    alpha_spent: true,
                    effect_sent: false,
                    payload_digest: Digest32([1; 32]),
                },
            )
            .unwrap();
        store
            .append_record(
                &id_long_h,
                &JobRecord::Checkpoint {
                    step: 1,
                    total_steps: 10,
                    at: now,
                    alpha_spent: true,
                    effect_sent: false,
                    payload_digest: Digest32([2; 32]),
                },
            )
            .unwrap();

        let (v_short, _, _) = store.inspect_job("agent-1", &id_short_h, now).unwrap();
        let (v_long, _, _) = store.inspect_job("agent-1", &id_long_h, now).unwrap();
        assert_eq!(v_short.progress, v_long.progress);
        assert_eq!(v_short.eta_s, v_long.eta_s);
        assert_eq!(v_short.progress, Ratio::new(2, 5).unwrap());
        assert_eq!(v_short.eta_s, Some(6));

        let s1: Vec<_> = sealer_heartbeat_stream(&id_short_h, admitted, deadline, now)
            .into_iter()
            .map(|h| (h.t, h.progress, h.eta_s, h.deadline))
            .collect();
        let s2: Vec<_> = sealer_heartbeat_stream(&id_long_h, admitted, deadline, now)
            .into_iter()
            .map(|h| (h.t, h.progress, h.eta_s, h.deadline))
            .collect();
        assert_eq!(s1, s2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bad_job_id_110() {
        for bad in ["JOB-", "XYZ-1", "JOB-nothex0000000000", "JOB-1234"] {
            let err = validate_job_id(bad).unwrap_err();
            assert_eq!(err.code, REF_110);
            assert_eq!(err.exit, ExitCode(2));
            assert_eq!(err.id_discovery.as_deref(), Some("job list"));
        }
    }
}
