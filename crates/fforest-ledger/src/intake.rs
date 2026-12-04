//! §36.1 verified gate export intake into `CELL-EVID` (BD-540; B3D-WP-02a-23, B3D-WP-02b-14,
//! B3D-WP-00-12, B3D-WP-00-15, B3D-WP-00-30, B3D-WP-00F-b, B3D-WP-08-10).
//!
//! Independently re-validates `FMT-GATEREC-1` gate exports and `FMT-GATEADD-1` addenda using S0
//! `fforest_core::canonical` (P-8), S0 `fforest_core::lift::hash` / `Digest32::derive`, S0
//! `fforest_core::sha256`, and S0 `fforest_core::registry` (§30.6 TOML subset), then imports
//! each verified export idempotently as one `CELL-EVID` record of `RecordKind::Custom(1001)`
//! (`GateRecord`) or `RecordKind::Custom(1002)` (`GateAddendum`).
//!
//! Every rejection refuses `FFOREST-REF-240 GateRecordRejected` (exit 8) before mutating CAS or
//! ledger bytes.

use crate::cas::CasStore;
use crate::ledger::store::{CellJournal, StoreOptions};
use crate::ledger::{
    CommittedHead, LedgerRecord, RecordKind, encode_frame, encode_head, encode_segment_header,
    record_digest,
};
use fforest_core::canonical::{self, Value};
use fforest_core::ids::{CELL_EVID, Digest32, GateRecordId, Sha256, WorldKind};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{Refusal, RefusalCode, RefusalError, row};
use fforest_core::registry::{self, Table, Value as TomlValue};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// `CELL-EVID` `RecordKind::Custom` number for imported `FMT-GATEREC-1` gate records (listed
/// once in `crates/fforest-ledger/CONTRACT.md`, never reused).
pub const CUSTOM_GATE_RECORD: u16 = 1001;
/// `CELL-EVID` `RecordKind::Custom` number for imported `FMT-GATEADD-1` gate addenda (listed
/// once in `crates/fforest-ledger/CONTRACT.md`, never reused).
pub const CUSTOM_GATE_ADDENDUM: u16 = 1002;

pub const GATE_DOMAIN: &str = "FMT-GATE-1";
pub const RECORD_DOMAIN: &str = "FMT-GATEREC-1";
pub const KILL_ASSESSMENT_DOMAIN: &str = "FMT-GATEREC-1/kill-assessment";
pub const LAYERGRAPH_DOMAIN: &str = "FMT-LAYERGRAPH-1";
pub const ADDENDUM_DOMAIN: &str = "FMT-GATEADD-1";
pub const EXPORT_REL_DIR: &str = "docs/delivery/gates";

/// Typed refusal returned by gate export and addendum intake (`FFOREST-REF-240`, exit 8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntakeError {
    pub code: RefusalCode,
    pub exit: u8,
    pub locator: String,
    pub message: String,
}

impl IntakeError {
    pub fn rejected(locator: impl Into<String>, message: impl Into<String>) -> Self {
        let rc = RefusalCode(240);
        Self {
            code: rc,
            exit: row(rc).map_or(8, |r| r.exit.0),
            locator: locator.into(),
            message: message.into(),
        }
    }

    pub fn as_refusal(&self) -> Result<Refusal, RefusalError> {
        Refusal::at(self.code, &self.locator)
    }
}

impl fmt::Display for IntakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for IntakeError {}

// ------------------------------------------------------------------------------------------------ TreeSource (B3D-WP-00F-b)

/// Read-only access to `registries/gates.toml` and `registries/hosts.toml` as they stood at a
/// gate record's `commit` (B3D-WP-00F-b), without spawning subprocesses in S1.
pub trait TreeSource {
    fn read_at_commit(&self, commit: &str, rel_path: &str) -> Option<Vec<u8>>;
}

/// Filesystem tree source rooted at `root`. Checks `<root>/commits/<commit>/<rel_path>` first
/// (when a caller stages historical commit snapshots), falling back to `<root>/<rel_path>`.
#[derive(Clone, Debug)]
pub struct FsTreeSource {
    root: PathBuf,
}

impl FsTreeSource {
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_owned(),
        }
    }
}

impl TreeSource for FsTreeSource {
    fn read_at_commit(&self, commit: &str, rel_path: &str) -> Option<Vec<u8>> {
        let pinned = self.root.join("commits").join(commit).join(rel_path);
        if pinned.is_file() {
            return fs::read(pinned).ok();
        }
        fs::read(self.root.join(rel_path)).ok()
    }
}

/// In-memory commit-pinned tree source for historical commit tests (`B3D-WP-00F-b`).
#[derive(Clone, Debug, Default)]
pub struct MemoryTreeSource {
    files: BTreeMap<(String, String), Vec<u8>>,
    fallback: BTreeMap<String, Vec<u8>>,
}

impl MemoryTreeSource {
    pub fn insert_at(
        &mut self,
        commit: impl Into<String>,
        rel_path: impl Into<String>,
        bytes: Vec<u8>,
    ) {
        self.files.insert((commit.into(), rel_path.into()), bytes);
    }

    pub fn insert_fallback(&mut self, rel_path: impl Into<String>, bytes: Vec<u8>) {
        self.fallback.insert(rel_path.into(), bytes);
    }
}

impl TreeSource for MemoryTreeSource {
    fn read_at_commit(&self, commit: &str, rel_path: &str) -> Option<Vec<u8>> {
        self.files
            .get(&(commit.to_owned(), rel_path.to_owned()))
            .or_else(|| self.fallback.get(rel_path))
            .cloned()
    }
}

// ------------------------------------------------------------------------------------------------ FMT-GATE-1 & hosts.toml (S0)

#[derive(Clone, Debug)]
struct GateRunSlot {
    milestone: String,
    scope: String,
    applicability: Option<String>,
}

#[derive(Clone, Debug)]
struct GateRowDef {
    id: String,
    claim: String,
    owner: String,
    threshold: String,
    alias_of: Option<String>,
    arms: Vec<String>,
    alpha: Option<String>,
    operating_curve: Vec<(String, String)>,
    runs: Vec<GateRunSlot>,
}

impl GateRowDef {
    fn row_json(&self) -> Value {
        let opt_str = |o: &Option<String>| match o {
            Some(s) => Value::str(s.as_str()),
            None => Value::Null,
        };
        Value::object([
            ("alias_of", opt_str(&self.alias_of)),
            ("alpha", opt_str(&self.alpha)),
            (
                "arms",
                Value::Array(self.arms.iter().map(|s| Value::str(s.as_str())).collect()),
            ),
            ("claim", Value::str(self.claim.as_str())),
            ("id", Value::str(self.id.as_str())),
            (
                "operating_curve",
                Value::Array(
                    self.operating_curve
                        .iter()
                        .map(|(s, r)| {
                            Value::Array(vec![Value::str(s.as_str()), Value::str(r.as_str())])
                        })
                        .collect(),
                ),
            ),
            ("owner", Value::str(self.owner.as_str())),
            (
                "runs",
                Value::Array(
                    self.runs
                        .iter()
                        .map(|run| {
                            Value::object([
                                ("applicability", opt_str(&run.applicability)),
                                ("milestone", Value::str(run.milestone.as_str())),
                                ("scope", Value::str(run.scope.as_str())),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("threshold", Value::str(self.threshold.as_str())),
        ])
    }

    fn definition_digest(&self) -> Result<Digest32, IntakeError> {
        let p8 = canonical::encode(&self.row_json())
            .map_err(|e| IntakeError::rejected("intake.definition", e.to_string()))?;
        Ok(Digest32::derive(GATE_DOMAIN, &p8))
    }
}

fn parse_gates_toml(bytes: &[u8]) -> Result<Vec<GateRowDef>, IntakeError> {
    let doc = registry::parse("registries/gates.toml", bytes)
        .map_err(|e| IntakeError::rejected("intake.gates", format!("gates.toml: {e}")))?;
    let Some(TomlValue::Array(items)) = doc.root.get("gate") else {
        return Ok(Vec::new());
    };
    let mut rows = Vec::with_capacity(items.len());
    for item in items {
        let TomlValue::Table(tbl) = item else {
            return Err(IntakeError::rejected(
                "intake.gates",
                "[[gate]] item must be a table",
            ));
        };
        let get_str = |k: &str| match tbl.get(k) {
            Some(TomlValue::Str(s)) => Ok(s.clone()),
            _ => Err(IntakeError::rejected(
                "intake.gates",
                format!("gate row missing string `{k}`"),
            )),
        };
        let opt_str = |t: &Table, k: &str| match t.get(k) {
            None => Ok(None),
            Some(TomlValue::Str(s)) => Ok(Some(s.clone())),
            Some(_) => Err(IntakeError::rejected(
                "intake.gates",
                format!("field `{k}` must be a string"),
            )),
        };
        let arms = match tbl.get("arms") {
            None => Vec::new(),
            Some(TomlValue::Array(arr)) => arr
                .iter()
                .map(|v| match v {
                    TomlValue::Str(s) => Ok(s.clone()),
                    _ => Err(IntakeError::rejected(
                        "intake.gates",
                        "arms entries must be strings",
                    )),
                })
                .collect::<Result<Vec<_>, _>>()?,
            Some(_) => return Err(IntakeError::rejected("intake.gates", "arms must be array")),
        };
        let operating_curve = match tbl.get("operating_curve") {
            None => Vec::new(),
            Some(TomlValue::Array(arr)) => arr
                .iter()
                .map(|v| match v {
                    TomlValue::Array(pair) if pair.len() == 2 => match (&pair[0], &pair[1]) {
                        (TomlValue::Str(a), TomlValue::Str(b)) => Ok((a.clone(), b.clone())),
                        _ => Err(IntakeError::rejected(
                            "intake.gates",
                            "operating_curve pair must be strings",
                        )),
                    },
                    _ => Err(IntakeError::rejected(
                        "intake.gates",
                        "operating_curve item must be a 2-element array",
                    )),
                })
                .collect::<Result<Vec<_>, _>>()?,
            Some(_) => {
                return Err(IntakeError::rejected(
                    "intake.gates",
                    "operating_curve must be array",
                ));
            }
        };
        let runs = match tbl.get("runs") {
            None => Vec::new(),
            Some(TomlValue::Array(arr)) => arr
                .iter()
                .map(|v| match v {
                    TomlValue::Table(rt) => {
                        let milestone = match rt.get("milestone") {
                            Some(TomlValue::Str(s)) => s.clone(),
                            _ => {
                                return Err(IntakeError::rejected(
                                    "intake.gates",
                                    "run missing milestone",
                                ));
                            }
                        };
                        let scope = match rt.get("scope") {
                            Some(TomlValue::Str(s)) => s.clone(),
                            _ => {
                                return Err(IntakeError::rejected(
                                    "intake.gates",
                                    "run missing scope",
                                ));
                            }
                        };
                        let applicability = opt_str(rt, "applicability")?;
                        Ok(GateRunSlot {
                            milestone,
                            scope,
                            applicability,
                        })
                    }
                    _ => Err(IntakeError::rejected("intake.gates", "run must be a table")),
                })
                .collect::<Result<Vec<_>, _>>()?,
            Some(_) => return Err(IntakeError::rejected("intake.gates", "runs must be array")),
        };
        rows.push(GateRowDef {
            id: get_str("id")?,
            claim: get_str("claim")?,
            owner: get_str("owner")?,
            threshold: get_str("threshold")?,
            alias_of: opt_str(tbl, "alias_of")?,
            arms,
            alpha: opt_str(tbl, "alpha")?,
            operating_curve,
            runs,
        });
    }
    Ok(rows)
}

fn parse_hosts_toml(bytes: &[u8]) -> Result<BTreeSet<String>, IntakeError> {
    let doc = registry::parse("registries/hosts.toml", bytes)
        .map_err(|e| IntakeError::rejected("intake.hosts", format!("hosts.toml: {e}")))?;
    let mut ids = BTreeSet::new();
    if let Some(TomlValue::Array(items)) = doc.root.get("host") {
        for item in items {
            if let TomlValue::Table(tbl) = item
                && let Some(TomlValue::Str(id)) = tbl.get("id")
            {
                ids.insert(id.clone());
            }
        }
    }
    Ok(ids)
}

// ------------------------------------------------------------------------------------------------ P-8 JSON helpers

fn decode_canonical_p8(bytes: &[u8], what: &str) -> Result<Value, IntakeError> {
    let val = canonical::decode(bytes).map_err(|e| {
        IntakeError::rejected("intake.p8", format!("{what}: invalid P-8 JSON: {e}"))
    })?;
    let reencoded = canonical::encode(&val).map_err(|e| {
        IntakeError::rejected("intake.p8", format!("{what}: P-8 encode failed: {e}"))
    })?;
    if reencoded != bytes {
        return Err(IntakeError::rejected(
            "intake.p8",
            format!("{what}: bytes are not canonical §30.6 P-8 JSON"),
        ));
    }
    Ok(val)
}

fn obj_get<'a>(
    entries: &'a [(String, Value)],
    key: &str,
    what: &str,
) -> Result<&'a Value, IntakeError> {
    entries
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or_else(|| {
            IntakeError::rejected("intake.schema", format!("{what}: missing field `{key}`"))
        })
}

fn as_str<'a>(v: &'a Value, field: &str) -> Result<&'a str, IntakeError> {
    match v {
        Value::Str(s) => Ok(s.as_str()),
        _ => Err(IntakeError::rejected(
            "intake.schema",
            format!("`{field}` must be string"),
        )),
    }
}

fn as_hex32(v: &Value, field: &str) -> Result<Digest32, IntakeError> {
    parse_hex32(as_str(v, field)?, field).map(Digest32)
}

fn parse_hex32(s: &str, field: &str) -> Result<[u8; 32], IntakeError> {
    if s.len() != 64 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(IntakeError::rejected(
            "intake.hex",
            format!("`{field}` must be 64 lowercase hex digits, got `{s}`"),
        ));
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).map_err(|_| {
            IntakeError::rejected("intake.hex", format!("invalid hex in `{field}`"))
        })?;
    }
    Ok(out)
}

fn is_git_oid(s: &str) -> bool {
    matches!(s.len(), 40 | 64) && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_plan_bead_id(s: &str) -> bool {
    s.strip_prefix("BD-").is_some_and(|rest| {
        (3..=4).contains(&rest.len()) && rest.bytes().all(|b| b.is_ascii_digit())
    })
}

const VALID_MILESTONES: [&str; 5] = ["M0", "M1", "M2", "M3", "M4"];
const VALID_VERDICTS: [&str; 5] = ["Pass", "Fail", "Indeterminate", "Pending", "NotApplicable"];

// ------------------------------------------------------------------------------------------------ Validation

/// Validated gate export ready to store in CAS and append to `CELL-EVID`.
struct ValidatedExport {
    record_id: GateRecordId,
    record_bytes: Vec<u8>,
    blobs_to_store: Vec<Vec<u8>>,
}

fn read_blob_strict(blobs_dir: &Path, name: &str, what: &str) -> Result<Vec<u8>, IntakeError> {
    let path = blobs_dir.join(name);
    if !path.is_file() {
        return Err(IntakeError::rejected(
            "intake.blob",
            format!("missing {what} blob `{name}` under {}", blobs_dir.display()),
        ));
    }
    fs::read(&path).map_err(|e| {
        IntakeError::rejected("intake.blob", format!("read {what} blob `{name}`: {e}"))
    })
}

fn validate_export(
    root: &Path,
    gate: &str,
    id_hex: &str,
    tree: &dyn TreeSource,
) -> Result<ValidatedExport, IntakeError> {
    let expected_id = Digest32(parse_hex32(id_hex, "filename digest")?);
    let gate_dir = root.join(EXPORT_REL_DIR).join(gate);
    let record_path = gate_dir.join(format!("{id_hex}.json"));
    let blobs_dir = gate_dir.join("blobs");

    let record_bytes = fs::read(&record_path).map_err(|e| {
        IntakeError::rejected(
            "intake.record",
            format!("cannot read gate export {}: {e}", record_path.display()),
        )
    })?;

    // 2. Canonical P-8 decode & re-encode byte identity.
    let val = decode_canonical_p8(&record_bytes, "gate record")?;
    let Value::Object(entries) = &val else {
        return Err(IntakeError::rejected(
            "intake.schema",
            "gate record must be a P-8 object",
        ));
    };

    // 3. Identity: GateRecordId = derive_key("FMT-GATEREC-1") == filename <digest>, gate == <GATE>.
    let actual_id = Digest32::derive(RECORD_DOMAIN, &record_bytes);
    if actual_id != expected_id {
        return Err(IntakeError::rejected(
            "intake.id",
            format!("GateRecordId {actual_id} differs from filename `{id_hex}`"),
        ));
    }
    let rec_gate = as_str(obj_get(entries, "gate", "record")?, "gate")?;
    if rec_gate != gate {
        return Err(IntakeError::rejected(
            "intake.gate",
            format!("record gate `{rec_gate}` differs from directory `{gate}`"),
        ));
    }

    // Field validation (B3D-WP-00-15 bead id, P-10 commit/tree, enum spellings, host).
    let bead = as_str(obj_get(entries, "bead", "record")?, "bead")?;
    if !is_plan_bead_id(bead) {
        return Err(IntakeError::rejected(
            "intake.bead",
            format!("bead `{bead}` is not a plan bead id BD-nnn (B3D-WP-00-15)"),
        ));
    }
    let commit = as_str(obj_get(entries, "commit", "record")?, "commit")?;
    let tree_oid = as_str(obj_get(entries, "tree", "record")?, "tree")?;
    if !is_git_oid(commit) || !is_git_oid(tree_oid) {
        return Err(IntakeError::rejected(
            "intake.oid",
            "commit and tree must be full P-10 lowercase hex object ids",
        ));
    }
    let milestone = as_str(obj_get(entries, "milestone", "record")?, "milestone")?;
    if !VALID_MILESTONES.contains(&milestone) {
        return Err(IntakeError::rejected(
            "intake.milestone",
            format!("unknown milestone `{milestone}`"),
        ));
    }
    let verdict = as_str(obj_get(entries, "verdict", "record")?, "verdict")?;
    if !VALID_VERDICTS.contains(&verdict) {
        return Err(IntakeError::rejected(
            "intake.verdict",
            format!("unknown verdict `{verdict}`"),
        ));
    }
    let scope = as_str(obj_get(entries, "scope", "record")?, "scope")?;
    let host = as_str(obj_get(entries, "host", "record")?, "host")?;
    let definition = as_hex32(obj_get(entries, "definition", "record")?, "definition")?;
    let outputs = as_hex32(obj_get(entries, "outputs", "record")?, "outputs")?;
    let measurements = as_hex32(obj_get(entries, "measurements", "record")?, "measurements")?;
    let cargo_lock_sha256 = Sha256(parse_hex32(
        as_str(
            obj_get(entries, "cargo_lock_sha256", "record")?,
            "cargo_lock_sha256",
        )?,
        "cargo_lock_sha256",
    )?);
    let _xtask_sha256 = parse_hex32(
        as_str(obj_get(entries, "xtask_sha256", "record")?, "xtask_sha256")?,
        "xtask_sha256",
    )?;
    let exit_code = match obj_get(entries, "exit_code", "record")? {
        Value::Int(n) => i32::try_from(*n)
            .map_err(|_| IntakeError::rejected("intake.exit_code", "exit_code out of i32 range"))?,
        _ => {
            return Err(IntakeError::rejected(
                "intake.exit_code",
                "exit_code must be int",
            ));
        }
    };
    let command: Vec<String> = match obj_get(entries, "command", "record")? {
        Value::Array(arr) => arr
            .iter()
            .map(|v| as_str(v, "command").map(str::to_owned))
            .collect::<Result<Vec<_>, _>>()?,
        _ => {
            return Err(IntakeError::rejected(
                "intake.command",
                "command must be string array",
            ));
        }
    };
    let inputs: Vec<Digest32> = match obj_get(entries, "inputs", "record")? {
        Value::Array(arr) => arr
            .iter()
            .map(|v| as_hex32(v, "inputs"))
            .collect::<Result<Vec<_>, _>>()?,
        _ => {
            return Err(IntakeError::rejected(
                "intake.inputs",
                "inputs must be hex32 array",
            ));
        }
    };
    let applicability_evidence = match obj_get(entries, "applicability_evidence", "record")? {
        Value::Null => None,
        v => Some(as_hex32(v, "applicability_evidence")?),
    };
    let dispositions: Vec<(String, Digest32)> = match obj_get(entries, "dispositions", "record")? {
        Value::Array(arr) => arr
            .iter()
            .map(|v| match v {
                Value::Array(pair) if pair.len() == 2 => Ok((
                    as_str(&pair[0], "disposition.kill")?.to_owned(),
                    as_hex32(&pair[1], "disposition.digest")?,
                )),
                _ => Err(IntakeError::rejected(
                    "intake.dispositions",
                    "disposition must be [KillId, Digest32]",
                )),
            })
            .collect::<Result<Vec<_>, _>>()?,
        _ => {
            return Err(IntakeError::rejected(
                "intake.dispositions",
                "dispositions must be array",
            ));
        }
    };

    // Host lookup in registries/hosts.toml at the record's commit (B3D-WP-00-12).
    let hosts_bytes = tree
        .read_at_commit(commit, "registries/hosts.toml")
        .ok_or_else(|| {
            IntakeError::rejected(
                "intake.hosts",
                format!("registries/hosts.toml absent at {commit}"),
            )
        })?;
    let hosts = parse_hosts_toml(&hosts_bytes)?;
    if !hosts.contains(host) {
        return Err(IntakeError::rejected(
            "intake.hosts",
            format!("host `{host}` has no row in registries/hosts.toml at {commit}"),
        ));
    }

    // 6. Definition and scope against registries/gates.toml at the record's commit (B3D-WP-00F-b).
    let gates_bytes = tree
        .read_at_commit(commit, "registries/gates.toml")
        .ok_or_else(|| {
            IntakeError::rejected(
                "intake.gates",
                format!("registries/gates.toml absent at {commit}"),
            )
        })?;
    let gate_rows = parse_gates_toml(&gates_bytes)?;
    let gate_row = gate_rows.iter().find(|r| r.id == rec_gate).ok_or_else(|| {
        IntakeError::rejected(
            "intake.gates",
            format!("gate `{rec_gate}` has no row in registries/gates.toml at {commit}"),
        )
    })?;
    let recomputed_def = gate_row.definition_digest()?;
    if recomputed_def != definition {
        return Err(IntakeError::rejected(
            "intake.definition",
            format!(
                "definition {definition} differs from FMT-GATE-1 digest {recomputed_def} at {commit}"
            ),
        ));
    }
    if !gate_row
        .runs
        .iter()
        .any(|r| r.milestone == milestone && r.scope == scope)
    {
        return Err(IntakeError::rejected(
            "intake.scope",
            format!(
                "({milestone}, {scope}) is not a registered [[gate.runs]] slot of {rec_gate} at {commit}"
            ),
        ));
    }

    let mut blobs_to_store = Vec::new();

    // 4. Execution blob: P-8 ["execution", argv, exit, stdout_hex, stderr_hex] under FMT-GATEREC-1.
    let exec_bytes = read_blob_strict(&blobs_dir, &outputs.to_hex(), "execution")?;
    if Digest32::derive(RECORD_DOMAIN, &exec_bytes) != outputs {
        return Err(IntakeError::rejected(
            "intake.execution",
            "execution blob derive_key(\"FMT-GATEREC-1\") differs from record.outputs",
        ));
    }
    let exec_val = decode_canonical_p8(&exec_bytes, "execution blob")?;
    let Value::Array(exec_arr) = &exec_val else {
        return Err(IntakeError::rejected(
            "intake.execution",
            "execution blob must be array",
        ));
    };
    if exec_arr.len() != 5 || as_str(&exec_arr[0], "execution[0]")? != "execution" {
        return Err(IntakeError::rejected(
            "intake.execution",
            "execution blob must be [\"execution\", argv, exit, stdout_hex, stderr_hex]",
        ));
    }
    let exec_argv: Vec<String> = match &exec_arr[1] {
        Value::Array(arr) => arr
            .iter()
            .map(|v| as_str(v, "execution.argv").map(str::to_owned))
            .collect::<Result<Vec<_>, _>>()?,
        _ => {
            return Err(IntakeError::rejected(
                "intake.execution",
                "execution argv must be array",
            ));
        }
    };
    let exec_exit = match &exec_arr[2] {
        Value::Int(n) => i32::try_from(*n).map_err(|_| {
            IntakeError::rejected("intake.execution", "execution exit out of range")
        })?,
        _ => {
            return Err(IntakeError::rejected(
                "intake.execution",
                "execution exit must be int",
            ));
        }
    };
    let _stdout_hex = as_str(&exec_arr[3], "stdout_hex")?;
    let _stderr_hex = as_str(&exec_arr[4], "stderr_hex")?;
    if exec_argv != command || exec_exit != exit_code {
        return Err(IntakeError::rejected(
            "intake.execution",
            "forged execution: blob argv or exit differs from record command/exit_code",
        ));
    }
    blobs_to_store.push(exec_bytes);

    // 5. Measurements blob: P-8 ["measurements", inputs, thresholds, controls, results] under FMT-GATEREC-1.
    let meas_bytes = read_blob_strict(&blobs_dir, &measurements.to_hex(), "measurements")?;
    if Digest32::derive(RECORD_DOMAIN, &meas_bytes) != measurements {
        return Err(IntakeError::rejected(
            "intake.measurements",
            "measurements blob derive_key(\"FMT-GATEREC-1\") differs from record.measurements",
        ));
    }
    let meas_val = decode_canonical_p8(&meas_bytes, "measurements blob")?;
    let Value::Array(meas_arr) = &meas_val else {
        return Err(IntakeError::rejected(
            "intake.measurements",
            "measurements blob must be array",
        ));
    };
    if meas_arr.len() != 5 || as_str(&meas_arr[0], "measurements[0]")? != "measurements" {
        return Err(IntakeError::rejected(
            "intake.measurements",
            "measurements blob must be [\"measurements\", inputs, thresholds, controls, results]",
        ));
    }
    // Extract named inputs from measurements[1] and check exact alignment with record.inputs.
    let mut meas_input_pairs: Vec<(String, Digest32)> = Vec::new();
    match &meas_arr[1] {
        Value::Array(arr) => {
            for item in arr {
                match item {
                    Value::Array(pair) if pair.len() == 2 => {
                        let p = as_str(&pair[0], "measurements.inputs.path")?.to_owned();
                        let d = as_hex32(&pair[1], "measurements.inputs.digest")?;
                        meas_input_pairs.push((p, d));
                    }
                    _ => {
                        return Err(IntakeError::rejected(
                            "intake.measurements",
                            "measurements input entry must be [path, digest]",
                        ));
                    }
                }
            }
        }
        _ => {
            return Err(IntakeError::rejected(
                "intake.measurements",
                "measurements.inputs must be array",
            ));
        }
    }
    let meas_input_digests: Vec<Digest32> = meas_input_pairs.iter().map(|(_, d)| *d).collect();
    if meas_input_digests != inputs {
        return Err(IntakeError::rejected(
            "intake.measurements",
            "measurements blob inputs differ from record.inputs",
        ));
    }
    blobs_to_store.push(meas_bytes);

    // 9. Every `inputs` blob named by plain BLAKE3 in blobs/ (and rehashed).
    let mut input_blob_map: BTreeMap<Digest32, Vec<u8>> = BTreeMap::new();
    for &inp in &inputs {
        let b = read_blob_strict(&blobs_dir, &inp.to_hex(), "input")?;
        let plain = Digest32(hash_bytes(&b).0);
        if plain != inp {
            return Err(IntakeError::rejected(
                "intake.input",
                format!("input blob {} hashes to plain BLAKE3 {plain}", inp.to_hex()),
            ));
        }
        input_blob_map.insert(inp, b.clone());
        blobs_to_store.push(b);
    }

    // Optional applicability_evidence blob (plain BLAKE3).
    if let Some(app_dig) = applicability_evidence {
        let b = read_blob_strict(&blobs_dir, &app_dig.to_hex(), "applicability_evidence")?;
        if Digest32(hash_bytes(&b).0) != app_dig {
            return Err(IntakeError::rejected(
                "intake.applicability",
                "applicability_evidence blob plain BLAKE3 mismatch",
            ));
        }
        blobs_to_store.push(b);
    }

    // 7. Cargo.lock blob in blobs/ (named by plain BLAKE3, SHA-256 == cargo_lock_sha256).
    let mut found_lock: Option<Vec<u8>> = None;
    let rd = fs::read_dir(&blobs_dir).map_err(|e| {
        IntakeError::rejected(
            "intake.blobs",
            format!("cannot read blobs dir {}: {e}", blobs_dir.display()),
        )
    })?;
    let mut blob_names: Vec<String> = rd
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    blob_names.sort();
    for name in &blob_names {
        let Ok(expected_b3) = parse_hex32(name, "blob") else {
            continue;
        };
        let Ok(bytes) = fs::read(blobs_dir.join(name)) else {
            continue;
        };
        if hash_bytes(&bytes).0 == expected_b3 && sha256(&bytes) == cargo_lock_sha256 {
            found_lock = Some(bytes);
            break;
        }
    }
    let lock_bytes = found_lock.ok_or_else(|| {
        IntakeError::rejected(
            "intake.cargo_lock",
            format!(
                "no plain-BLAKE3 Cargo.lock blob in {} matches cargo_lock_sha256 {}",
                blobs_dir.display(),
                cargo_lock_sha256
            ),
        )
    })?;
    blobs_to_store.push(lock_bytes);

    // 8. Kill assessments: derive_key("FMT-GATEREC-1/kill-assessment") == digest and `kill` == KillId.
    for (kill_id, kdig) in &dispositions {
        let b = read_blob_strict(&blobs_dir, &kdig.to_hex(), "kill assessment")?;
        let actual_kdig = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &b);
        if actual_kdig != *kdig {
            return Err(IntakeError::rejected(
                "intake.kill_assessment",
                format!(
                    "kill assessment blob {} has derive_key(\"{KILL_ASSESSMENT_DOMAIN}\") = {actual_kdig}",
                    kdig.to_hex()
                ),
            ));
        }
        let kval = decode_canonical_p8(&b, "kill assessment")?;
        let Value::Object(kentries) = &kval else {
            return Err(IntakeError::rejected(
                "intake.kill_assessment",
                "kill assessment must be a P-8 object",
            ));
        };
        let kfield = as_str(obj_get(kentries, "kill", "kill assessment")?, "kill")?;
        if kfield != kill_id {
            return Err(IntakeError::rejected(
                "intake.kill_assessment",
                format!("kill assessment `kill` `{kfield}` differs from disposition `{kill_id}`"),
            ));
        }
        blobs_to_store.push(b);
    }

    // 8a. GATE-LAYER-01 FMT-LAYERGRAPH-1 blob revalidation (B3D-WP-00-30).
    if rec_gate == "GATE-LAYER-01" {
        let mut expected_graph_digest: Option<Digest32> = None;
        if let Value::Array(results) = &meas_arr[4] {
            for item in results {
                if let Value::Array(row_arr) = item
                    && row_arr.len() >= 2
                    && matches!(&row_arr[0], Value::Str(k) if k == "layer_graph")
                {
                    expected_graph_digest = Some(as_hex32(&row_arr[1], "results.layer_graph")?);
                }
            }
        }
        let expected_graph = expected_graph_digest.ok_or_else(|| {
            IntakeError::rejected(
                "intake.layer_graph",
                "GATE-LAYER-01 measurements missing `layer_graph` result digest",
            )
        })?;
        // Locate the layergraph blob (named in inputs as `*layergraph.json` or by FMT-LAYERGRAPH-1 digest).
        let graph_bytes = meas_input_pairs
            .iter()
            .find(|(p, _)| p.ends_with("layergraph.json"))
            .and_then(|(_, d)| input_blob_map.get(d).cloned())
            .or_else(|| fs::read(blobs_dir.join(expected_graph.to_hex())).ok())
            .ok_or_else(|| {
                IntakeError::rejected(
                    "intake.layer_graph",
                    "GATE-LAYER-01 missing FMT-LAYERGRAPH-1 evidence blob",
                )
            })?;
        let gval = decode_canonical_p8(&graph_bytes, "FMT-LAYERGRAPH-1")?;
        let Value::Object(gentries) = &gval else {
            return Err(IntakeError::rejected(
                "intake.layer_graph",
                "FMT-LAYERGRAPH-1 must be a P-8 object",
            ));
        };
        if !matches!(
            obj_get(gentries, "edges", "FMT-LAYERGRAPH-1")?,
            Value::Array(_)
        ) || !matches!(
            obj_get(gentries, "targets", "FMT-LAYERGRAPH-1")?,
            Value::Array(_)
        ) {
            return Err(IntakeError::rejected(
                "intake.layer_graph",
                "FMT-LAYERGRAPH-1 must have array `edges` and `targets`",
            ));
        }
        let actual_graph = Digest32::derive(LAYERGRAPH_DOMAIN, &graph_bytes);
        if actual_graph != expected_graph {
            return Err(IntakeError::rejected(
                "intake.layer_graph",
                format!(
                    "FMT-LAYERGRAPH-1 digest {actual_graph} differs from measurements layer_graph {expected_graph}"
                ),
            ));
        }
    }

    Ok(ValidatedExport {
        record_id: actual_id,
        record_bytes,
        blobs_to_store,
    })
}

// ------------------------------------------------------------------------------------------------ CELL-EVID storage helpers

fn load_cell_evid_records(
    ledger_dir: &Path,
    world: &WorldKind,
) -> Result<Vec<LedgerRecord>, IntakeError> {
    let head_path = ledger_dir
        .join("ledger")
        .join(CELL_EVID.get().to_string())
        .join("head");
    if !head_path.exists() {
        return Ok(Vec::new());
    }
    let journal = CellJournal::open(
        ledger_dir,
        CELL_EVID,
        world.clone(),
        StoreOptions::default(),
    )
    .map_err(|e| IntakeError::rejected("intake.ledger", e.to_string()))?;
    journal
        .records()
        .map_err(|e| IntakeError::rejected("intake.ledger", e.to_string()))
}

fn append_cell_evid_record(
    ledger_dir: &Path,
    world: &WorldKind,
    existing: &[LedgerRecord],
    body_root: Digest32,
    cites: Vec<Digest32>,
    kind: RecordKind,
) -> Result<LedgerRecord, IntakeError> {
    let seq = (existing.len() as u64) + 1;
    let prev = match existing.last() {
        Some(r) => {
            record_digest(r).map_err(|e| IntakeError::rejected("intake.ledger", e.to_string()))?
        }
        None => Digest32([0; 32]),
    };
    let mut sorted_cites = cites;
    sorted_cites.sort();
    sorted_cites.dedup();
    let rec = LedgerRecord {
        cell: CELL_EVID,
        epoch: 1,
        seq,
        prev,
        body: body_root,
        cites: sorted_cites,
        kind,
        author: None,
        recorded: TimeBounds::new(
            ForestTime::from_micros(0),
            ForestTime::from_micros(0),
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .expect("valid zero time bounds"),
    };

    let cell_dir = ledger_dir.join("ledger").join(CELL_EVID.get().to_string());
    let seg_dir = cell_dir.join("segments");
    fs::create_dir_all(&seg_dir)
        .map_err(|e| IntakeError::rejected("intake.ledger", format!("mkdir segments: {e}")))?;

    let mut seg = encode_segment_header(world)
        .map_err(|e| IntakeError::rejected("intake.ledger", e.to_string()))?;
    for r in existing {
        seg.extend_from_slice(
            &encode_frame(r).map_err(|e| IntakeError::rejected("intake.ledger", e.to_string()))?,
        );
    }
    seg.extend_from_slice(
        &encode_frame(&rec).map_err(|e| IntakeError::rejected("intake.ledger", e.to_string()))?,
    );
    let seg_path = seg_dir.join("00000000000000000001.seg");
    fs::write(&seg_path, &seg)
        .map_err(|e| IntakeError::rejected("intake.ledger", format!("write segment: {e}")))?;

    let dig =
        record_digest(&rec).map_err(|e| IntakeError::rejected("intake.ledger", e.to_string()))?;
    let head = CommittedHead::new(CELL_EVID, 1, seq, dig)
        .map_err(|e| IntakeError::rejected("intake.ledger", e.to_string()))?;
    fs::write(cell_dir.join("head"), encode_head(&head))
        .map_err(|e| IntakeError::rejected("intake.ledger", format!("write head: {e}")))?;

    Ok(rec)
}

// ------------------------------------------------------------------------------------------------ Public Intake Surface

/// Validate and idempotently import one `FMT-GATEREC-1` export (`docs/delivery/gates/<gate>/<id>.json`)
/// into `CELL-EVID` using [`FsTreeSource`].
pub fn import_gate_export(
    root: &Path,
    ledger_dir: &Path,
    world: &WorldKind,
    gate: &str,
    id: &str,
) -> Result<GateRecordId, IntakeError> {
    let tree = FsTreeSource::new(root);
    import_gate_export_with(root, ledger_dir, world, gate, id, &tree)
}

/// Validate and idempotently import one `FMT-GATEREC-1` export using an explicit [`TreeSource`].
pub fn import_gate_export_with(
    root: &Path,
    ledger_dir: &Path,
    world: &WorldKind,
    gate: &str,
    id: &str,
    tree: &dyn TreeSource,
) -> Result<GateRecordId, IntakeError> {
    // 1..9: Full validation BEFORE touching CAS or ledger.
    let validated = validate_export(root, gate, id, tree)?;

    // 10: Check if already imported with identical bytes (idempotency by GateRecordId).
    let existing = load_cell_evid_records(ledger_dir, world)?;
    let mut cas = CasStore::open(ledger_dir)
        .map_err(|e| IntakeError::rejected("intake.cas", e.to_string()))?;
    for rec in &existing {
        if rec.kind == RecordKind::Custom(CUSTOM_GATE_RECORD)
            && let Ok(bytes) = cas.get(rec.body, 64 * 1024 * 1024)
            && Digest32::derive(RECORD_DOMAIN, &bytes) == validated.record_id
        {
            if bytes == validated.record_bytes {
                return Ok(validated.record_id);
            }
            return Err(IntakeError::rejected(
                "intake.conflict",
                format!(
                    "GateRecordId {} already imported with differing bytes",
                    validated.record_id
                ),
            ));
        }
    }

    // Store all evidence blobs and the record bytes in CAS, then append ONE CELL-EVID Custom(1001) record.
    for blob in &validated.blobs_to_store {
        cas.put_bytes(blob)
            .map_err(|e| IntakeError::rejected("intake.cas", e.to_string()))?;
    }
    let rec_obj = cas
        .put_bytes(&validated.record_bytes)
        .map_err(|e| IntakeError::rejected("intake.cas", e.to_string()))?;
    append_cell_evid_record(
        ledger_dir,
        world,
        &existing,
        rec_obj.root,
        Vec::new(),
        RecordKind::Custom(CUSTOM_GATE_RECORD),
    )?;
    Ok(validated.record_id)
}

/// Validate and idempotently import one `FMT-GATEADD-1` addendum export
/// (`docs/delivery/gates/<gate>/addenda/<id>.json`) as a `CELL-EVID` `Custom(CUSTOM_GATE_ADDENDUM)`
/// record (B3D-WP-08-10).
pub fn import_gate_addendum(
    root: &Path,
    ledger_dir: &Path,
    world: &WorldKind,
    gate: &str,
    id: &str,
) -> Result<Digest32, IntakeError> {
    let expected_id = Digest32(parse_hex32(id, "addendum digest")?);
    let path = root
        .join(EXPORT_REL_DIR)
        .join(gate)
        .join("addenda")
        .join(format!("{id}.json"));
    let bytes = fs::read(&path).map_err(|e| {
        IntakeError::rejected(
            "intake.addendum",
            format!("cannot read addendum {}: {e}", path.display()),
        )
    })?;

    // Canonical P-8 and exact FMT-GATEADD-1 context check.
    let val = decode_canonical_p8(&bytes, "GateAddendum")?;
    let actual_id = Digest32::derive(ADDENDUM_DOMAIN, &bytes);
    if actual_id != expected_id {
        return Err(IntakeError::rejected(
            "intake.addendum",
            format!(
                "GateAddendum derive_key(\"{ADDENDUM_DOMAIN}\") = {actual_id} differs from filename `{id}`"
            ),
        ));
    }
    let Value::Object(entries) = &val else {
        return Err(IntakeError::rejected(
            "intake.addendum",
            "GateAddendum must be a P-8 object",
        ));
    };
    let prior_id = as_hex32(obj_get(entries, "prior", "GateAddendum")?, "prior")?;
    let _study = as_hex32(obj_get(entries, "study", "GateAddendum")?, "study")?;
    let _new_ev = as_hex32(
        obj_get(entries, "new_evidence", "GateAddendum")?,
        "new_evidence",
    )?;
    let _assessment = as_hex32(
        obj_get(entries, "assessment", "GateAddendum")?,
        "assessment",
    )?;
    let verdict = as_str(obj_get(entries, "verdict", "GateAddendum")?, "verdict")?;
    if !VALID_VERDICTS.contains(&verdict) {
        return Err(IntakeError::rejected(
            "intake.addendum",
            format!("unknown addendum verdict `{verdict}`"),
        ));
    }
    let _ = obj_get(entries, "checked_at", "GateAddendum")?;
    let _ = obj_get(entries, "approved_by", "GateAddendum")?;

    // Check prior record exists in CELL-EVID with matching gate, and check idempotence.
    let existing = load_cell_evid_records(ledger_dir, world)?;
    let mut cas = CasStore::open(ledger_dir)
        .map_err(|e| IntakeError::rejected("intake.cas", e.to_string()))?;

    let mut prior_rec_digest: Option<Digest32> = None;
    for rec in &existing {
        if rec.kind == RecordKind::Custom(CUSTOM_GATE_ADDENDUM)
            && let Ok(prev_bytes) = cas.get(rec.body, 64 * 1024 * 1024)
            && Digest32::derive(ADDENDUM_DOMAIN, &prev_bytes) == actual_id
        {
            if prev_bytes == bytes {
                return Ok(actual_id);
            }
            return Err(IntakeError::rejected(
                "intake.addendum",
                format!("GateAddendum {actual_id} already imported with differing bytes"),
            ));
        }
        if rec.kind == RecordKind::Custom(CUSTOM_GATE_RECORD)
            && let Ok(prev_bytes) = cas.get(rec.body, 64 * 1024 * 1024)
            && Digest32::derive(RECORD_DOMAIN, &prev_bytes) == prior_id
            && let Ok(Value::Object(pentries)) = canonical::decode(&prev_bytes)
            && pentries
                .iter()
                .any(|(k, v)| k == "gate" && matches!(v, Value::Str(g) if g == gate))
        {
            prior_rec_digest = Some(
                record_digest(rec)
                    .map_err(|e| IntakeError::rejected("intake.ledger", e.to_string()))?,
            );
        }
    }

    let prior_digest = prior_rec_digest.ok_or_else(|| {
        IntakeError::rejected(
            "intake.addendum",
            format!(
                "detached GateAddendum: prior GateRecordId {prior_id} for gate `{gate}` is not imported in CELL-EVID"
            ),
        )
    })?;

    let obj = cas
        .put_bytes(&bytes)
        .map_err(|e| IntakeError::rejected("intake.cas", e.to_string()))?;
    append_cell_evid_record(
        ledger_dir,
        world,
        &existing,
        obj.root,
        vec![prior_digest],
        RecordKind::Custom(CUSTOM_GATE_ADDENDUM),
    )?;
    Ok(actual_id)
}

/// Import every exported `FMT-GATEREC-1` record under `root/docs/delivery/gates/` in sorted
/// `(gate, id)` order using [`FsTreeSource`].
pub fn import_all(
    root: &Path,
    ledger_dir: &Path,
    world: &WorldKind,
) -> Result<Vec<GateRecordId>, IntakeError> {
    let tree = FsTreeSource::new(root);
    import_all_with(root, ledger_dir, world, &tree)
}

/// Import every exported `FMT-GATEREC-1` record (and any `addenda/*.json`) under
/// `root/docs/delivery/gates/` in sorted `(gate, id)` order using an explicit [`TreeSource`].
pub fn import_all_with(
    root: &Path,
    ledger_dir: &Path,
    world: &WorldKind,
    tree: &dyn TreeSource,
) -> Result<Vec<GateRecordId>, IntakeError> {
    let base = root.join(EXPORT_REL_DIR);
    if !base.is_dir() {
        return Ok(Vec::new());
    }
    let mut gates: Vec<String> = fs::read_dir(&base)
        .map_err(|e| IntakeError::rejected("intake.dir", e.to_string()))?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    gates.sort();

    let mut imported = Vec::new();
    for gate in &gates {
        let gdir = base.join(gate);
        let mut ids: Vec<String> = fs::read_dir(&gdir)
            .map_err(|e| IntakeError::rejected("intake.dir", e.to_string()))?
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                name.strip_suffix(".json").map(str::to_owned)
            })
            .collect();
        ids.sort();
        for id in ids {
            imported.push(import_gate_export_with(
                root, ledger_dir, world, gate, &id, tree,
            )?);
        }
        // Import any addenda under <gate>/addenda/ after parent gate records.
        let adir = gdir.join("addenda");
        if adir.is_dir() {
            let mut aids: Vec<String> = fs::read_dir(&adir)
                .map_err(|e| IntakeError::rejected("intake.dir", e.to_string()))?
                .flatten()
                .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    name.strip_suffix(".json").map(str::to_owned)
                })
                .collect();
            aids.sort();
            for aid in aids {
                import_gate_addendum(root, ledger_dir, world, gate, &aid)?;
            }
        }
    }
    Ok(imported)
}

#[cfg(test)]
#[path = "intake/tests.rs"]
mod tests;
