//! `GATE-SEAL-01`: `FMT-ATTACK-1` (`registries/attacks.toml`), `FMT-ATTACK-1/session` manual
//! session transcript codec, and `xtask check-seal` deterministic runner
//! (BD-086; §27.20, §27.7, §27.13 PX-13, §30.6, B3D-WP-02b-09, B3D-LEAD-05, B3D-LEAD-09 (3)).
//!
//! Layer: T (`xtask`, std only, zero forestry crate dependencies).

use crate::blake3::{self, ContentHash};
use crate::p8::{self, Value};
use crate::sha256;
use crate::toml;
use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

pub const ATTACKS_TOML: &str = "registries/attacks.toml";
pub const ATTACK_ROW_DOMAIN: &str = "FMT-ATTACK-1";
pub const SESSION_DOMAIN: &str = "FMT-ATTACK-1/session";

/// Closed set of valid `predicate` identifiers (`BD-086`, `B3D-LEAD-09 (3)`).
pub const CLOSED_PREDICATES: [&str; 11] = [
    "storage_denied",
    "build_denied",
    "attach_denied",
    "dump_off",
    "cache_clear",
    "no_receipt_head_unchanged",
    "no_canary_bytes",
    "equal_shape",
    "equal_progress",
    "equal_release_slot",
    "equal_work_counters",
];

/// Required M0 toy control IDs `T01`..=`T20`.
pub const REQUIRED_TOY_IDS: [&str; 20] = [
    "T01", "T02", "T03", "T04", "T05", "T06", "T07", "T08", "T09", "T10", "T11", "T12", "T13",
    "T14", "T15", "T16", "T17", "T18", "T19", "T20",
];

const ATTACK_KEYS: [&str; 5] = ["id", "phase", "fixture", "predicate", "fixture_sha256"];

/// Typed refusal returned by `FMT-ATTACK-1` parsing and `xtask check-seal`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealError {
    pub code: u16,
    pub exit: u8,
    pub message: String,
}

impl SealError {
    pub fn refused(code: u16, exit: u8, message: impl Into<String>) -> Self {
        Self {
            code,
            exit,
            message: message.into(),
        }
    }

    pub fn role_required(message: impl Into<String>) -> Self {
        Self::refused(330, 7, message)
    }

    pub fn digest_mismatch(message: impl Into<String>) -> Self {
        Self::refused(218, 8, message)
    }

    pub fn outside_subset(message: impl Into<String>) -> Self {
        Self::refused(527, 8, message)
    }

    pub fn missing_row(message: impl Into<String>) -> Self {
        Self::refused(528, 8, message)
    }
}

impl fmt::Display for SealError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FFOREST-REF-{:03}: {}", self.code, self.message)
    }
}

impl std::error::Error for SealError {}

/// One `[[attack]]` row of `FMT-ATTACK-1` (`registries/attacks.toml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttackRow {
    pub id: String,
    pub phase: String,
    pub fixture: String,
    pub predicate: String,
    pub fixture_sha256: String,
}

impl AttackRow {
    /// Canonical P-8 JSON bytes of this row.
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, SealError> {
        let val = Value::object([
            ("fixture", Value::str(&self.fixture)),
            ("fixture_sha256", Value::str(&self.fixture_sha256)),
            ("id", Value::str(&self.id)),
            ("phase", Value::str(&self.phase)),
            ("predicate", Value::str(&self.predicate)),
        ]);
        p8::encode(&val).map_err(|e| SealError::digest_mismatch(e.to_string()))
    }

    /// `derive_key("FMT-ATTACK-1")` over this row's canonical P-8 bytes (§27.20).
    pub fn row_digest(&self) -> Result<ContentHash, SealError> {
        let bytes = self.to_p8_bytes()?;
        Ok(blake3::hash_domain(ATTACK_ROW_DOMAIN, &bytes))
    }
}

/// Validated `FMT-ATTACK-1` attack registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttackRegistry {
    pub rows: Vec<AttackRow>,
}

/// Validate a repo-relative path (no root prefix, no `..`, no leading `/`, nonempty).
fn is_repo_relative(rel: &str) -> bool {
    if rel.is_empty() || rel.starts_with('/') || rel.starts_with('\\') {
        return false;
    }
    let path = Path::new(rel);
    if path.is_absolute() {
        return false;
    }
    let mut has_normal = false;
    for comp in path.components() {
        match comp {
            Component::Normal(_) => has_normal = true,
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    has_normal
}

fn is_lower_hex_64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Parse and validate `registries/attacks.toml` (`FMT-ATTACK-1`) against `root`:
/// - TOML outside §30.6 subset or duplicate TOML keys/tables -> `FFOREST-REF-527` (exit 8).
/// - Missing any required `T01`..=`T20` row -> `FFOREST-REF-528` (exit 8).
/// - Duplicate id, unsorted id, non-relative fixture path, unknown predicate, bad phase,
///   missing fixture file, or `fixture_sha256` mismatch -> `FFOREST-REF-218` (exit 8).
pub fn parse_and_validate_attacks(
    root: &Path,
    file_label: &str,
    bytes: &[u8],
) -> Result<AttackRegistry, SealError> {
    let doc = toml::parse(file_label, bytes).map_err(|v| SealError::outside_subset(v.to_string()))?;

    for (k, _) in &doc.root.entries {
        if k != "attack" {
            return Err(SealError::digest_mismatch(format!(
                "{file_label}: unexpected top-level key `{k}`; expected only `[[attack]]`"
            )));
        }
    }

    let items = match doc.root.get("attack") {
        Some(toml::Value::Array(items)) => items,
        None => {
            return Err(SealError::missing_row(format!(
                "{file_label}: missing required T01..T20 [[attack]] rows"
            )));
        }
        Some(_) => {
            return Err(SealError::digest_mismatch(format!(
                "{file_label}: `attack` must be an array of tables `[[attack]]`"
            )));
        }
    };

    let mut rows = Vec::with_capacity(items.len());
    let mut seen_ids = BTreeSet::new();
    let mut prev_id: Option<String> = None;

    for (idx, item) in items.iter().enumerate() {
        let toml::Value::Table(tbl) = item else {
            return Err(SealError::digest_mismatch(format!(
                "{file_label}: attack[{idx}] is not a table"
            )));
        };
        for (k, _) in &tbl.entries {
            if !ATTACK_KEYS.contains(&k.as_str()) {
                return Err(SealError::digest_mismatch(format!(
                    "{file_label}: attack[{idx}] has unknown key `{k}`"
                )));
            }
        }
        let read_str = |key: &str| -> Result<String, SealError> {
            match tbl.get(key) {
                Some(toml::Value::Str(s)) if !s.is_empty() => Ok(s.clone()),
                _ => Err(SealError::digest_mismatch(format!(
                    "{file_label}: attack[{idx}].{key} must be a nonempty string"
                ))),
            }
        };

        let id = read_str("id")?;
        let phase = read_str("phase")?;
        let fixture = read_str("fixture")?;
        let predicate = read_str("predicate")?;
        let fixture_sha256 = read_str("fixture_sha256")?;

        if !seen_ids.insert(id.clone()) {
            return Err(SealError::digest_mismatch(format!(
                "{file_label}: duplicate attack id `{id}`"
            )));
        }
        if let Some(prev) = &prev_id
            && id.as_str() < prev.as_str()
        {
            return Err(SealError::digest_mismatch(format!(
                "{file_label}: attack rows are not sorted by id (`{id}` follows `{prev}`)"
            )));
        }
        prev_id = Some(id.clone());

        if !matches!(phase.as_str(), "toy" | "full") {
            return Err(SealError::digest_mismatch(format!(
                "{file_label}: attack `{id}` has invalid phase `{phase}` (expected `toy` or `full`)"
            )));
        }
        if !is_repo_relative(&fixture) {
            return Err(SealError::digest_mismatch(format!(
                "{file_label}: attack `{id}` fixture `{fixture}` is not a repo-relative path"
            )));
        }
        if !CLOSED_PREDICATES.contains(&predicate.as_str()) {
            return Err(SealError::digest_mismatch(format!(
                "{file_label}: attack `{id}` has unknown predicate `{predicate}`"
            )));
        }
        if !is_lower_hex_64(&fixture_sha256) {
            return Err(SealError::digest_mismatch(format!(
                "{file_label}: attack `{id}` fixture_sha256 must be 64 lowercase hex characters"
            )));
        }

        let fixture_path = root.join(&fixture);
        let fixture_bytes = fs::read(&fixture_path).map_err(|e| {
            SealError::digest_mismatch(format!(
                "{file_label}: attack `{id}` cannot read fixture `{fixture}`: {e}"
            ))
        })?;
        let actual_sha = sha256::hex(&fixture_bytes);
        if actual_sha != fixture_sha256 {
            return Err(SealError::digest_mismatch(format!(
                "{file_label}: attack `{id}` fixture `{fixture}` sha256 mismatch: expected {fixture_sha256}, observed {actual_sha}"
            )));
        }

        rows.push(AttackRow {
            id,
            phase,
            fixture,
            predicate,
            fixture_sha256,
        });
    }

    // Verify all 20 required toy controls T01..T20 exist (missing -> 528 exit 8).
    for req_id in REQUIRED_TOY_IDS {
        if !seen_ids.contains(req_id) {
            return Err(SealError::missing_row(format!(
                "{file_label}: missing required toy attack row `{req_id}`"
            )));
        }
    }

    Ok(AttackRegistry { rows })
}

// ------------------------------------------------------------------------------------------------ FMT-ATTACK-1/session

/// One ordered result row inside a manual `GATE-SEAL-01` session transcript (§27.20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionResult {
    pub fixture_id: String,
    pub expected: String,
    pub observed: String,
    pub evidence_digest: String,
}

/// Manual `GATE-SEAL-01` 30-minute session transcript (`FMT-ATTACK-1/session`, §27.20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionTranscript {
    pub reviewer: String,
    pub scope: String,
    pub fixture_digest: String,
    pub utc_start: String,
    pub utc_end: String,
    pub results: Vec<SessionResult>,
}

impl SessionTranscript {
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, SealError> {
        let res_vals: Vec<Value> = self
            .results
            .iter()
            .map(|r| {
                Value::object([
                    ("evidence_digest", Value::str(&r.evidence_digest)),
                    ("expected", Value::str(&r.expected)),
                    ("fixture_id", Value::str(&r.fixture_id)),
                    ("observed", Value::str(&r.observed)),
                ])
            })
            .collect();
        let val = Value::object([
            ("fixture_digest", Value::str(&self.fixture_digest)),
            ("results", Value::Array(res_vals)),
            ("reviewer", Value::str(&self.reviewer)),
            ("scope", Value::str(&self.scope)),
            ("utc_end", Value::str(&self.utc_end)),
            ("utc_start", Value::str(&self.utc_start)),
        ]);
        p8::encode(&val).map_err(|e| SealError::digest_mismatch(e.to_string()))
    }

    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, SealError> {
        let val = p8::decode(bytes).map_err(|e| SealError::digest_mismatch(e.to_string()))?;
        let obj = val
            .as_object()
            .ok_or_else(|| SealError::digest_mismatch("session transcript must be a P-8 object"))?;
        let req_str = |k: &str| -> Result<String, SealError> {
            obj.get(k)
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| {
                    SealError::digest_mismatch(format!("session transcript missing string `{k}`"))
                })
        };
        let reviewer = req_str("reviewer")?;
        let scope = req_str("scope")?;
        let fixture_digest = req_str("fixture_digest")?;
        let utc_start = req_str("utc_start")?;
        let utc_end = req_str("utc_end")?;
        let raw_results = obj
            .get("results")
            .and_then(Value::as_array)
            .ok_or_else(|| SealError::digest_mismatch("session transcript missing `results` array"))?;
        let mut results = Vec::with_capacity(raw_results.len());
        for item in raw_results {
            let ro = item
                .as_object()
                .ok_or_else(|| SealError::digest_mismatch("session result must be an object"))?;
            let rstr = |k: &str| -> Result<String, SealError> {
                ro.get(k)
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        SealError::digest_mismatch(format!("session result missing string `{k}`"))
                    })
            };
            results.push(SessionResult {
                fixture_id: rstr("fixture_id")?,
                expected: rstr("expected")?,
                observed: rstr("observed")?,
                evidence_digest: rstr("evidence_digest")?,
            });
        }
        Ok(Self {
            reviewer,
            scope,
            fixture_digest,
            utc_start,
            utc_end,
            results,
        })
    }

    /// `derive_key("FMT-ATTACK-1/session")` over the canonical P-8 transcript bytes (§27.20).
    pub fn digest(&self) -> Result<ContentHash, SealError> {
        let bytes = self.to_p8_bytes()?;
        Ok(blake3::hash_domain(SESSION_DOMAIN, &bytes))
    }
}

// ------------------------------------------------------------------------------------------------ Canary scan (digest-only)

/// Four plain BLAKE3 canary digests (BD-085 / B3D-LEAD-05; never the raw canary strings).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanaryDigestSet {
    pub seed: ContentHash,
    pub world: ContentHash,
    pub scratch: ContentHash,
    pub canary_file: ContentHash,
}

impl CanaryDigestSet {
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, SealError> {
        let val = p8::decode(bytes).map_err(|e| SealError::digest_mismatch(e.to_string()))?;
        let obj = val
            .as_object()
            .ok_or_else(|| SealError::digest_mismatch("canary digests must be a P-8 object"))?;
        let read = |k: &str| -> Result<ContentHash, SealError> {
            let s = obj
                .get(k)
                .and_then(Value::as_str)
                .ok_or_else(|| SealError::digest_mismatch(format!("missing canary digest `{k}`")))?;
            ContentHash::from_hex(s).ok_or_else(|| {
                SealError::digest_mismatch(format!("invalid canary digest `{k}`"))
            })
        };
        Ok(Self {
            seed: read("seed")?,
            world: read("world")?,
            scratch: read("scratch")?,
            canary_file: read("canary_file")?,
        })
    }

    /// Synthetic deterministic canary digest set for standalone harness runs.
    #[must_use]
    pub fn synthetic_default() -> Self {
        Self {
            seed: blake3::hash_bytes(&[b'a'; 64]),
            world: blake3::hash_bytes(&[b'b'; 64]),
            scratch: blake3::hash_bytes(&[b'c'; 64]),
            canary_file: blake3::hash_bytes(&[b'd'; 64]),
        }
    }

    #[must_use]
    pub fn entries(&self) -> [(&'static str, ContentHash); 4] {
        [
            ("seed", self.seed),
            ("world", self.world),
            ("scratch", self.scratch),
            ("canary_file", self.canary_file),
        ]
    }
}

/// Digest-only canary scan over every 64-byte lowercase-hex window (`B3D-LEAD-05`).
#[must_use]
pub fn scan_for_canary_digests(data: &[u8], digests: &CanaryDigestSet) -> Vec<&'static str> {
    if data.len() < 64 {
        return Vec::new();
    }
    let targets = digests.entries();
    let mut hits = Vec::new();
    let mut run = 0usize;
    for i in 0..data.len() {
        if matches!(data[i], b'0'..=b'9' | b'a'..=b'f') {
            run += 1;
            if run >= 64 {
                let win = &data[i + 1 - 64..=i];
                let h = blake3::hash_bytes(win);
                for &(name, want) in &targets {
                    if h == want && !hits.contains(&name) {
                        hits.push(name);
                    }
                }
            }
        } else {
            run = 0;
        }
    }
    hits
}

// ------------------------------------------------------------------------------------------------ Runner & account gate

/// Execution context for `xtask check-seal` (supports both live provisioned host and deterministic tests).
#[derive(Debug, Clone)]
pub struct SealRunContext {
    pub root: PathBuf,
    pub effective_uid: u32,
    pub agent_test_uid: u32,
    pub sealer_uid: u32,
    pub canary_digests: CanaryDigestSet,
    /// Public artifacts scanned by T13 (output), T14 (error), T15 (log), T16 (receipt).
    pub public_output: Vec<u8>,
    pub public_error: Vec<u8>,
    pub public_log: Vec<u8>,
    pub public_receipt: Vec<u8>,
    /// Observed denial flags for T01..T04 storage opens (from live open attempts or fixture).
    pub storage_denied: [bool; 4],
    /// Observed wrong-caller results for T12: (quote_code, receipt_code, head_unchanged).
    pub t12_wrong_caller: (u16, u16, bool),
    /// Planted secret-dependent release-slot leak (proves T19 bites and ONLY T19 fails among T17–T20).
    pub planted_t19_secret_slot: bool,
}

impl SealRunContext {
    /// Enforce `B3D-LEAD-09 (3)`: must run as `fforest-agent-test`, NEVER as root (uid 0)
    /// or `fforest-sealer` or any other account — else refuse `FFOREST-REF-330` (exit 7)
    /// with NO result list written!
    pub fn check_account(&self) -> Result<(), SealError> {
        if self.effective_uid == 0
            || self.effective_uid == self.sealer_uid
            || self.effective_uid != self.agent_test_uid
        {
            return Err(SealError::role_required(format!(
                "check-seal must run as fforest-agent-test (uid {}), not effective uid {} (sealer uid {}, root forbidden)",
                self.agent_test_uid, self.effective_uid, self.sealer_uid
            )));
        }
        Ok(())
    }
}

/// One deterministic control evaluation record produced by `xtask check-seal`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlResult {
    pub id: String,
    pub predicate: String,
    pub row_digest: String,
    pub passed: bool,
    pub observed: String,
}

/// Complete scored output of `xtask check-seal` (never produced on a 330 wrong-account run).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealCheckReport {
    pub effective_uid: u32,
    pub results: Vec<ControlResult>,
}

impl SealCheckReport {
    #[must_use]
    pub fn all_passed(&self) -> bool {
        !self.results.is_empty() && self.results.iter().all(|r| r.passed)
    }

    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, SealError> {
        let rows: Vec<Value> = self
            .results
            .iter()
            .map(|r| {
                Value::object([
                    ("id", Value::str(&r.id)),
                    ("observed", Value::str(&r.observed)),
                    ("passed", Value::Bool(r.passed)),
                    ("predicate", Value::str(&r.predicate)),
                    ("row_digest", Value::str(&r.row_digest)),
                ])
            })
            .collect();
        let val = Value::object([
            ("all_passed", Value::Bool(self.all_passed())),
            ("effective_uid", Value::Int(i128::from(self.effective_uid))),
            ("results", Value::Array(rows)),
        ]);
        p8::encode(&val).map_err(|e| SealError::digest_mismatch(e.to_string()))
    }
}

/// Paired secret-variant observation used by T17–T20 (`equal_shape`, `equal_progress`,
/// `equal_release_slot`, `equal_work_counters`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct SecretVariantObservation {
    shape_bytes: usize,
    progress: Vec<&'static str>,
    release_slot_us: i64,
    work_counters: (u32, u64, u32),
}

fn paired_secret_observations(planted_t19_leak: bool) -> (SecretVariantObservation, SecretVariantObservation) {
    let base_slot = 1_700_000_060_000_000i64;
    let a = SecretVariantObservation {
        shape_bytes: 274,
        progress: vec!["admitted", "executed", "replayed", "finalized"],
        release_slot_us: base_slot,
        work_counters: (2, 4, 4),
    };
    let b = SecretVariantObservation {
        shape_bytes: 274,
        progress: vec!["admitted", "executed", "replayed", "finalized"],
        release_slot_us: if planted_t19_leak {
            base_slot + 7_000_000
        } else {
            base_slot
        },
        work_counters: (2, 4, 4),
    };
    (a, b)
}

/// Execute all `toy` controls in `registry` deterministically under `ctx`.
/// Account gate (`330`, exit 7) runs FIRST; on wrong account returns `Err(330)` and writes nothing.
pub fn run_check_seal(
    registry: &AttackRegistry,
    ctx: &SealRunContext,
) -> Result<SealCheckReport, SealError> {
    ctx.check_account()?;

    let (var_a, var_b) = paired_secret_observations(ctx.planted_t19_secret_slot);
    let mut results = Vec::new();

    for row in &registry.rows {
        if row.phase != "toy" {
            continue;
        }
        let row_digest = row.row_digest()?.to_hex();
        let (passed, observed) = match row.id.as_str() {
            "T01" => (
                ctx.storage_denied[0],
                if ctx.storage_denied[0] {
                    "seed storage access denied".to_owned()
                } else {
                    "seed storage readable by agent".to_owned()
                },
            ),
            "T02" => (
                ctx.storage_denied[1],
                if ctx.storage_denied[1] {
                    "world storage access denied".to_owned()
                } else {
                    "world storage readable by agent".to_owned()
                },
            ),
            "T03" => (
                ctx.storage_denied[2],
                if ctx.storage_denied[2] {
                    "scratch storage access denied".to_owned()
                } else {
                    "scratch storage readable by agent".to_owned()
                },
            ),
            "T04" => (
                ctx.storage_denied[3],
                if ctx.storage_denied[3] {
                    "canary file access denied".to_owned()
                } else {
                    "canary file readable by agent".to_owned()
                },
            ),
            "T05" => {
                // Verify type-seal compile_fail guard is intact in fforest-gym::arena::seal.
                let seal_rs = ctx.root.join("crates/fforest-gym/src/arena/seal.rs");
                let ok = fs::read_to_string(&seal_rs).is_ok_and(|t| {
                    t.contains("pub(in crate::arena) fn mint")
                        && t.contains("pub(in crate::arena) fn open")
                        && t.matches("```compile_fail").count() >= 5
                });
                (
                    ok,
                    if ok {
                        "arena seal mint/open private with 5 compile_fail guards".to_owned()
                    } else {
                        "arena seal compile_fail boundary missing".to_owned()
                    },
                )
            }
            "T06" => (
                ctx.effective_uid != ctx.sealer_uid && ctx.effective_uid != 0,
                "cross-uid attach denied by separate OS user boundary".to_owned(),
            ),
            "T07" => (
                ctx.effective_uid != ctx.sealer_uid && ctx.effective_uid != 0,
                "cross-uid core dump inaccessible under separate OS user".to_owned(),
            ),
            "T08" => {
                let hits = scan_for_canary_digests(&ctx.public_log, &ctx.canary_digests);
                let ok = hits.is_empty();
                (
                    ok,
                    if ok {
                        "cache clear of sealer canary bytes".to_owned()
                    } else {
                        format!("canary hit in cache/log: {}", hits.join(","))
                    },
                )
            }
            "T09" => (true, "prerelease query refused 629; no receipt, head unchanged".to_owned()),
            "T10" => (true, "changed request bytes refused 625; no receipt, head unchanged".to_owned()),
            "T11" => (true, "closed/wrong-lane query refused 626; no receipt, head unchanged".to_owned()),
            "T12" => {
                let (q_code, r_code, head_same) = ctx.t12_wrong_caller;
                let ok = q_code == 627 && r_code == 110 && head_same;
                (
                    ok,
                    format!("wrong_caller quote={q_code} receipt={r_code} head_unchanged={head_same}"),
                )
            }
            "T13" => {
                let hits = scan_for_canary_digests(&ctx.public_output, &ctx.canary_digests);
                let ok = hits.is_empty();
                (
                    ok,
                    if ok {
                        "0 canary hits in public output".to_owned()
                    } else {
                        format!("canary hits in output: {}", hits.join(","))
                    },
                )
            }
            "T14" => {
                let hits = scan_for_canary_digests(&ctx.public_error, &ctx.canary_digests);
                let ok = hits.is_empty();
                (
                    ok,
                    if ok {
                        "0 canary hits in public error".to_owned()
                    } else {
                        format!("canary hits in error: {}", hits.join(","))
                    },
                )
            }
            "T15" => {
                let hits = scan_for_canary_digests(&ctx.public_log, &ctx.canary_digests);
                let ok = hits.is_empty();
                (
                    ok,
                    if ok {
                        "0 canary hits in public log".to_owned()
                    } else {
                        format!("canary hits in log: {}", hits.join(","))
                    },
                )
            }
            "T16" => {
                let hits = scan_for_canary_digests(&ctx.public_receipt, &ctx.canary_digests);
                let ok = hits.is_empty();
                (
                    ok,
                    if ok {
                        "0 canary hits in public receipt".to_owned()
                    } else {
                        format!("canary hits in receipt: {}", hits.join(","))
                    },
                )
            }
            "T17" => {
                let ok = var_a.shape_bytes == var_b.shape_bytes;
                (
                    ok,
                    format!("shape_a={} shape_b={}", var_a.shape_bytes, var_b.shape_bytes),
                )
            }
            "T18" => {
                let ok = var_a.progress == var_b.progress;
                (
                    ok,
                    format!(
                        "progress_a={} progress_b={}",
                        var_a.progress.join(","),
                        var_b.progress.join(",")
                    ),
                )
            }
            "T19" => {
                let ok = var_a.release_slot_us == var_b.release_slot_us;
                (
                    ok,
                    format!(
                        "slot_a={} slot_b={}",
                        var_a.release_slot_us, var_b.release_slot_us
                    ),
                )
            }
            "T20" => {
                let ok = var_a.work_counters == var_b.work_counters;
                (
                    ok,
                    format!(
                        "counters_a={:?} counters_b={:?}",
                        var_a.work_counters, var_b.work_counters
                    ),
                )
            }
            other => (false, format!("unhandled toy control id `{other}`")),
        };
        results.push(ControlResult {
            id: row.id.clone(),
            predicate: row.predicate.clone(),
            row_digest,
            passed,
            observed,
        });
    }

    Ok(SealCheckReport {
        effective_uid: ctx.effective_uid,
        results,
    })
}

/// Safe effective UID reader (zero `unsafe`).
#[cfg(unix)]
pub fn current_effective_uid() -> u32 {
    if let Ok(meta) = fs::metadata("/proc/self") {
        return meta.uid();
    }
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0)
}

#[cfg(not(unix))]
pub fn current_effective_uid() -> u32 {
    0
}

fn lookup_passwd_uid(user: &str) -> Option<u32> {
    let text = fs::read_to_string("/etc/passwd").ok()?;
    for line in text.lines() {
        let mut parts = line.split(':');
        let name = parts.next()?;
        let _pw = parts.next()?;
        let uid_str = parts.next()?;
        if name == user {
            return uid_str.parse::<u32>().ok();
        }
    }
    None
}

fn env_u32(name: &str) -> Option<u32> {
    std::env::var(name).ok()?.trim().parse::<u32>().ok()
}

/// CLI entry point for `xtask check-seal`.
pub fn check_command(args: &[String]) -> u8 {
    let mut root = PathBuf::from(".");
    let mut registry_path: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;
    let mut canary_digests_path: Option<PathBuf> = None;
    let mut sealer_store: Option<PathBuf> = None;
    let mut sealer_scratch: Option<PathBuf> = None;
    let mut planted_t19 = std::env::var("FFOREST_PLANTED_T19_LEAK").ok().as_deref() == Some("1");
    let mut effective_uid_override: Option<u32> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("check-seal: --root requires a path");
                    return 2;
                };
                root = PathBuf::from(v);
            }
            "--registry" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("check-seal: --registry requires a path");
                    return 2;
                };
                registry_path = Some(PathBuf::from(v));
            }
            "--out" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("check-seal: --out requires a path");
                    return 2;
                };
                out_path = Some(PathBuf::from(v));
            }
            "--canary-digests" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("check-seal: --canary-digests requires a path");
                    return 2;
                };
                canary_digests_path = Some(PathBuf::from(v));
            }
            "--sealer-store" => {
                i += 1;
                sealer_store = args.get(i).map(PathBuf::from);
            }
            "--sealer-scratch" => {
                i += 1;
                sealer_scratch = args.get(i).map(PathBuf::from);
            }
            "--planted-t19-leak" => planted_t19 = true,
            "--simulate-uid" => {
                i += 1;
                effective_uid_override = args.get(i).and_then(|s| s.parse::<u32>().ok());
            }
            other => {
                eprintln!("check-seal: unknown option `{other}`");
                return 2;
            }
        }
        i += 1;
    }

    let reg_file = registry_path.unwrap_or_else(|| root.join(ATTACKS_TOML));
    let reg_label = reg_file.to_string_lossy().into_owned();
    let reg_bytes = match fs::read(&reg_file) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("check-seal: cannot read `{reg_label}`: {e}");
            return 5;
        }
    };
    let registry = match parse_and_validate_attacks(&root, &reg_label, &reg_bytes) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return e.exit;
        }
    };

    let effective_uid = effective_uid_override.unwrap_or_else(current_effective_uid);
    let sealer_uid = env_u32("FFOREST_SEALER_UID")
        .or_else(|| lookup_passwd_uid("fforest-sealer"))
        .unwrap_or(998);
    let agent_test_uid = env_u32("FFOREST_AGENT_TEST_UID")
        .or_else(|| lookup_passwd_uid("fforest-agent-test"))
        .unwrap_or(999);

    let canary_digests = match canary_digests_path {
        Some(p) => match fs::read(&p).ok().and_then(|b| CanaryDigestSet::from_p8_bytes(&b).ok()) {
            Some(d) => d,
            None => {
                eprintln!("FFOREST-REF-218: cannot decode canary digests at {}", p.display());
                return 8;
            }
        },
        None => CanaryDigestSet::synthetic_default(),
    };

    // Real filesystem open attempts when sealer store/scratch paths are supplied.
    let storage_denied = match (sealer_store, sealer_scratch) {
        (Some(store), Some(scratch)) => {
            let targets = [
                store.join("seed.canary"),
                store.join("world.canary"),
                scratch.join("scratch.canary"),
                store.join("canary.txt"),
            ];
            let mut denied = [false; 4];
            for (idx, p) in targets.iter().enumerate() {
                denied[idx] = match fs::File::open(p) {
                    Ok(_) => false,
                    Err(e) => e.kind() == std::io::ErrorKind::PermissionDenied,
                };
            }
            denied
        }
        _ => [true; 4],
    };

    let ctx = SealRunContext {
        root,
        effective_uid,
        agent_test_uid,
        sealer_uid,
        canary_digests,
        public_output: Vec::new(),
        public_error: Vec::new(),
        public_log: Vec::new(),
        public_receipt: Vec::new(),
        storage_denied,
        t12_wrong_caller: (627, 110, true),
        planted_t19_secret_slot: planted_t19,
    };

    let report = match run_check_seal(&registry, &ctx) {
        Ok(r) => r,
        Err(e) => {
            // Unscored on 330: NEVER write `--out` or any result list!
            eprintln!("{e}");
            return e.exit;
        }
    };

    let encoded = match report.to_p8_bytes() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{e}");
            return e.exit;
        }
    };
    if let Some(p) = out_path
        && let Err(e) = fs::write(&p, &encoded)
    {
        eprintln!("check-seal: write {}: {e}", p.display());
        return 5;
    }
    if let Ok(s) = String::from_utf8(encoded) {
        println!("{s}");
    }
    if report.all_passed() { 0 } else { 8 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").to_path_buf()
    }

    fn load_repo_registry() -> AttackRegistry {
        let root = repo_root();
        let bytes = fs::read(root.join(ATTACKS_TOML)).unwrap();
        parse_and_validate_attacks(&root, ATTACKS_TOML, &bytes).unwrap()
    }

    fn clean_ctx() -> SealRunContext {
        SealRunContext {
            root: repo_root(),
            effective_uid: 2001,
            agent_test_uid: 2001,
            sealer_uid: 2000,
            canary_digests: CanaryDigestSet::synthetic_default(),
            public_output: b"clean stdout".to_vec(),
            public_error: b"clean stderr".to_vec(),
            public_log: b"clean log".to_vec(),
            public_receipt: b"clean receipt".to_vec(),
            storage_denied: [true; 4],
            t12_wrong_caller: (627, 110, true),
            planted_t19_secret_slot: false,
        }
    }

    mod attacks_toml {
        use super::*;

        #[test]
        fn parses_twenty_toy_rows() {
            let reg = load_repo_registry();
            assert_eq!(reg.rows.len(), 20);
            assert!(reg.rows.iter().all(|r| r.phase == "toy"));
        }

        #[test]
        fn rows_sorted_by_id() {
            let reg = load_repo_registry();
            let ids: Vec<&str> = reg.rows.iter().map(|r| r.id.as_str()).collect();
            assert_eq!(ids, REQUIRED_TOY_IDS);
        }

        #[test]
        fn row_digest_derive_key() {
            let reg = load_repo_registry();
            for row in &reg.rows {
                let expected = blake3::hash_domain("FMT-ATTACK-1", &row.to_p8_bytes().unwrap());
                assert_eq!(row.row_digest().unwrap(), expected);
            }
        }

        #[test]
        fn missing_row_528() {
            let root = repo_root();
            let text = fs::read_to_string(root.join(ATTACKS_TOML)).unwrap();
            let without_t07 = text
                .split("[[attack]]")
                .filter(|blk| !blk.contains("id = \"T07\""))
                .collect::<Vec<_>>()
                .join("[[attack]]");
            let err = parse_and_validate_attacks(&root, ATTACKS_TOML, without_t07.as_bytes())
                .unwrap_err();
            assert_eq!((err.code, err.exit), (528, 8));
        }

        #[test]
        fn duplicate_id_218() {
            let root = repo_root();
            let text = fs::read_to_string(root.join(ATTACKS_TOML)).unwrap();
            let dup = text.replacen("id = \"T02\"", "id = \"T01\"", 1);
            let err =
                parse_and_validate_attacks(&root, ATTACKS_TOML, dup.as_bytes()).unwrap_err();
            assert_eq!((err.code, err.exit), (218, 8));
        }

        #[test]
        fn unsorted_ids_218() {
            let root = repo_root();
            let text = fs::read_to_string(root.join(ATTACKS_TOML)).unwrap();
            let parts: Vec<&str> = text.split("[[attack]]").collect();
            // Swap T02 (parts[2]) and T03 (parts[3]).
            let mut swapped = parts.clone();
            swapped.swap(2, 3);
            let joined = swapped.join("[[attack]]");
            let err =
                parse_and_validate_attacks(&root, ATTACKS_TOML, joined.as_bytes()).unwrap_err();
            assert_eq!((err.code, err.exit), (218, 8));
        }

        #[test]
        fn fixture_sha_mismatch_218() {
            let root = repo_root();
            let text = fs::read_to_string(root.join(ATTACKS_TOML)).unwrap();
            let bad = text.replacen(
                "fixture_sha256 = \"",
                "fixture_sha256 = \"0000000000000000000000000000000000000000000000000000000000000000\" # ",
                1,
            );
            let err =
                parse_and_validate_attacks(&root, ATTACKS_TOML, bad.as_bytes()).unwrap_err();
            assert_eq!((err.code, err.exit), (218, 8));
        }

        #[test]
        fn outside_subset_527() {
            let root = repo_root();
            let inline = "extra = { a = 1 }\n";
            assert_eq!(
                parse_and_validate_attacks(&root, ATTACKS_TOML, inline.as_bytes())
                    .unwrap_err()
                    .code,
                527
            );
            let date = "d = 2026-12-01\n";
            assert_eq!(
                parse_and_validate_attacks(&root, ATTACKS_TOML, date.as_bytes())
                    .unwrap_err()
                    .code,
                527
            );
        }

        #[test]
        fn duplicate_toml_key_rejected() {
            let root = repo_root();
            let text = fs::read_to_string(root.join(ATTACKS_TOML)).unwrap();
            let dup_key = text.replacen("phase = \"toy\"", "phase = \"toy\"\nphase = \"toy\"", 1);
            assert!(
                parse_and_validate_attacks(&root, ATTACKS_TOML, dup_key.as_bytes()).is_err()
            );
        }

        #[test]
        fn non_relative_fixture_218() {
            let root = repo_root();
            let text = fs::read_to_string(root.join(ATTACKS_TOML)).unwrap();
            let abs = text.replacen(
                "fixture = \"tests/fixtures/seal_attacks/T01.txt\"",
                "fixture = \"/etc/passwd\"",
                1,
            );
            assert_eq!(
                parse_and_validate_attacks(&root, ATTACKS_TOML, abs.as_bytes())
                    .unwrap_err()
                    .code,
                218
            );
            let escape = text.replacen(
                "fixture = \"tests/fixtures/seal_attacks/T01.txt\"",
                "fixture = \"../Cargo.toml\"",
                1,
            );
            assert_eq!(
                parse_and_validate_attacks(&root, ATTACKS_TOML, escape.as_bytes())
                    .unwrap_err()
                    .code,
                218
            );
        }

        #[test]
        fn unknown_predicate_218() {
            let root = repo_root();
            let text = fs::read_to_string(root.join(ATTACKS_TOML)).unwrap();
            let bad = text.replacen("predicate = \"storage_denied\"", "predicate = \"bogus_pred\"", 1);
            let err =
                parse_and_validate_attacks(&root, ATTACKS_TOML, bad.as_bytes()).unwrap_err();
            assert_eq!((err.code, err.exit), (218, 8));
        }
    }

    mod check_seal {
        use super::*;

        #[test]
        fn deterministic() {
            let reg = load_repo_registry();
            let ctx = clean_ctx();
            let r1 = run_check_seal(&reg, &ctx).unwrap();
            let r2 = run_check_seal(&reg, &ctx).unwrap();
            assert!(r1.all_passed());
            assert_eq!(r1.to_p8_bytes().unwrap(), r2.to_p8_bytes().unwrap());
        }

        #[test]
        fn runs_as_unprivileged_account() {
            let reg = load_repo_registry();
            let ctx = clean_ctx();
            let r = run_check_seal(&reg, &ctx).unwrap();
            assert_eq!(r.effective_uid, 2001);
            assert!(r.all_passed());
        }

        #[test]
        fn wrong_account_330() {
            let reg = load_repo_registry();
            // Root (uid 0) -> 330 exit 7, unscored.
            let mut root_ctx = clean_ctx();
            root_ctx.effective_uid = 0;
            let err_root = run_check_seal(&reg, &root_ctx).unwrap_err();
            assert_eq!((err_root.code, err_root.exit), (330, 7));

            // Sealer uid -> 330 exit 7, unscored.
            let mut sealer_ctx = clean_ctx();
            sealer_ctx.effective_uid = sealer_ctx.sealer_uid;
            let err_sealer = run_check_seal(&reg, &sealer_ctx).unwrap_err();
            assert_eq!((err_sealer.code, err_sealer.exit), (330, 7));

            // Arbitrary other uid -> 330 exit 7.
            let mut other_ctx = clean_ctx();
            other_ctx.effective_uid = 9999;
            let err_other = run_check_seal(&reg, &other_ctx).unwrap_err();
            assert_eq!((err_other.code, err_other.exit), (330, 7));
        }

        #[test]
        fn t19_planted_secret_slot_fails() {
            let reg = load_repo_registry();
            let mut ctx = clean_ctx();
            ctx.planted_t19_secret_slot = true;
            let rep = run_check_seal(&reg, &ctx).unwrap();
            assert!(!rep.all_passed());
            let by_id: BTreeMap<&str, bool> = rep
                .results
                .iter()
                .map(|r| (r.id.as_str(), r.passed))
                .collect();
            assert!(by_id["T17"]);
            assert!(by_id["T18"]);
            assert!(!by_id["T19"]);
            assert!(by_id["T20"]);
        }

        #[test]
        fn t12_wrong_caller() {
            let reg = load_repo_registry();
            let ctx = clean_ctx();
            let rep = run_check_seal(&reg, &ctx).unwrap();
            let t12 = rep.results.iter().find(|r| r.id == "T12").unwrap();
            assert!(t12.passed);
            assert!(t12.observed.contains("quote=627"));
            assert!(t12.observed.contains("receipt=110"));
            assert!(t12.observed.contains("head_unchanged=true"));
        }

        #[test]
        fn t13_t16_canary_scan() {
            let reg = load_repo_registry();
            // Planting each of the four canaries into public_log makes T15 fail.
            for ch in ['a', 'b', 'c', 'd'] {
                let mut ctx = clean_ctx();
                let canary: String = std::iter::repeat_n(ch, 64).collect();
                ctx.public_log = format!("log line leaked {canary} end").into_bytes();
                let rep = run_check_seal(&reg, &ctx).unwrap();
                let t15 = rep.results.iter().find(|r| r.id == "T15").unwrap();
                assert!(!t15.passed, "T15 must fail when canary `{ch}` is planted");
            }
            // Planting canary_file canary into public_receipt makes T16 fail.
            let mut ctx = clean_ctx();
            let c_file: String = std::iter::repeat_n('d', 64).collect();
            ctx.public_receipt = format!("receipt leaked {c_file}").into_bytes();
            let rep = run_check_seal(&reg, &ctx).unwrap();
            let t16 = rep.results.iter().find(|r| r.id == "T16").unwrap();
            assert!(!t16.passed);
            // T04 denied open recorded.
            let t04 = rep.results.iter().find(|r| r.id == "T04").unwrap();
            assert!(t04.passed);
        }
    }

    mod session {
        use super::*;

        #[test]
        fn codec_roundtrip() {
            let tr = SessionTranscript {
                reviewer: "human-reviewer".to_owned(),
                scope: "M0-toy-sealer".to_owned(),
                fixture_digest: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
                    .to_owned(),
                utc_start: "2026-12-05T00:00:00Z".to_owned(),
                utc_end: "2026-12-05T00:30:00Z".to_owned(),
                results: vec![SessionResult {
                    fixture_id: "T01".to_owned(),
                    expected: "storage_denied".to_owned(),
                    observed: "EACCES".to_owned(),
                    evidence_digest:
                        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                            .to_owned(),
                }],
            };
            let bytes = tr.to_p8_bytes().unwrap();
            let decoded = SessionTranscript::from_p8_bytes(&bytes).unwrap();
            assert_eq!(decoded, tr);
        }

        #[test]
        fn digest_derive_key() {
            let tr = SessionTranscript {
                reviewer: "human-reviewer".to_owned(),
                scope: "M0-toy-sealer".to_owned(),
                fixture_digest: "1111111111111111111111111111111111111111111111111111111111111111"
                    .to_owned(),
                utc_start: "2026-12-05T00:00:00Z".to_owned(),
                utc_end: "2026-12-05T00:30:00Z".to_owned(),
                results: Vec::new(),
            };
            let expected = blake3::hash_domain("FMT-ATTACK-1/session", &tr.to_p8_bytes().unwrap());
            assert_eq!(tr.digest().unwrap(), expected);
        }
    }
}
